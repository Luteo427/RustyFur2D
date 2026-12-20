# Записи 1164001–1165000

[По модулям](README.md) · [Предыдущий том](symbols-1164.md) · [Следующий том](symbols-1166.md)

<a id="sym-1164001"></a>

## FTelemetryRouter::UnregisterTelemetrySink

Source/Runtime/Analytics/TelemetryUtils/Public/TelemetryRouter.h, строка 128 · function

```
void FTelemetryRouter::UnregisterTelemetrySink(FDelegateHandle Handle)
```

AST · строки 128–131

```
130 Вызывает UnregisterTelemetrySinkInternal(UE::Telemetry::Private::GetDataKey<DATA_TYPE>(), Handle)
```

<a id="sym-1164002"></a>

## FTelemetryRouter::RegisterTelemetrySinkInternal

Source/Runtime/Analytics/TelemetryUtils/Public/TelemetryRouter.h, строка 137 · prototype

```
void FTelemetryRouter::RegisterTelemetrySinkInternal(FGuid Key,SIZE_T ExpectedSize,FDelegateHandle InHandle,TFunction<bool (FMemoryView)> Sink)
```

[Разбор связанной реализации](symbols-1164.md#sym-1163984)

Комментарий исходника

```
Register a callback to receive telemetry. The callback should return false if the sink is stale and should be removed from future consideration.
```

<a id="sym-1164003"></a>

## FTelemetryRouter::UnregisterTelemetrySinkInternal

Source/Runtime/Analytics/TelemetryUtils/Public/TelemetryRouter.h, строка 138 · prototype

```
void FTelemetryRouter::UnregisterTelemetrySinkInternal(FGuid Key,FDelegateHandle InHandle)
```

[Разбор связанной реализации](symbols-1164.md#sym-1163985)

<a id="sym-1164004"></a>

## FTelemetryRouter::ProvideTelemetryInternal

Source/Runtime/Analytics/TelemetryUtils/Public/TelemetryRouter.h, строка 139 · prototype

```
void FTelemetryRouter::ProvideTelemetryInternal(FGuid Key,FMemoryView Data)
```

[Разбор связанной реализации](symbols-1164.md#sym-1163983)

<a id="sym-1164005"></a>

## FTelemetryRouter::CheckNotReentrant

Source/Runtime/Analytics/TelemetryUtils/Public/TelemetryRouter.h, строка 140 · prototype

```
void FTelemetryRouter::CheckNotReentrant()
```

[Разбор связанной реализации](symbols-1164.md#sym-1163979)

<a id="sym-1164006"></a>

## FTelemetryRouter::FSinkSet::FSinkSet

Source/Runtime/Analytics/TelemetryUtils/Public/TelemetryRouter.h, строка 149 · function

```
FTelemetryRouter::FSinkSet::FSinkSet(SIZE_T InDataSize)
```

AST · строки 149–152

```
150 Инициализирует — : DataSize(InDataSize)
151 Пустое тело функции.
```

<a id="sym-1164007"></a>

## FTelemetryUtils::FTelemetryUtils

Source/Runtime/Analytics/TelemetryUtils/Public/TelemetryUtils.h, строка 17 · prototype

```
FTelemetryUtils::FTelemetryUtils()
```

[Разбор связанной реализации](symbols-1164.md#sym-1163987)

<a id="sym-1164008"></a>

## FTelemetryUtils::~FTelemetryUtils

Source/Runtime/Analytics/TelemetryUtils/Public/TelemetryUtils.h, строка 18 · prototype

```
FTelemetryUtils::~FTelemetryUtils()
```

[Разбор связанной реализации](symbols-1164.md#sym-1163988)

<a id="sym-1164009"></a>

## FTelemetryUtils::Get

Source/Runtime/Analytics/TelemetryUtils/Public/TelemetryUtils.h, строка 20 · function

```
FTelemetryUtils & FTelemetryUtils::Get()
```

Границы Ctags · строки 20–23

```
22 Возвращает FModuleManager::LoadModuleChecked<FTelemetryUtils>("TelemetryUtils")
```

<a id="sym-1164010"></a>

## FTelemetryUtils::IsAvailable

Source/Runtime/Analytics/TelemetryUtils/Public/TelemetryUtils.h, строка 25 · function

```
bool FTelemetryUtils::IsAvailable()
```

AST · строки 25–28

```
27 Возвращает FModuleManager::Get().IsModuleLoaded("TelemetryUtils")
```

<a id="sym-1164011"></a>

## FTelemetryUtils::GetRouter

Source/Runtime/Analytics/TelemetryUtils/Public/TelemetryUtils.h, строка 33 · function

```
FTelemetryRouter & FTelemetryUtils::GetRouter()
```

Границы Ctags · строки 33–36

```
35 Возвращает *FTelemetryUtils::Get().Router.Get()
```

<a id="sym-1164012"></a>

## FTelemetryUtils::StartupModule

Source/Runtime/Analytics/TelemetryUtils/Public/TelemetryUtils.h, строка 39 · prototype

```
void FTelemetryUtils::StartupModule()
```

[Разбор связанной реализации](symbols-1164.md#sym-1163989)

<a id="sym-1164013"></a>

## FTelemetryUtils::ShutdownModule

Source/Runtime/Analytics/TelemetryUtils/Public/TelemetryUtils.h, строка 40 · prototype

```
void FTelemetryUtils::ShutdownModule()
```

[Разбор связанной реализации](symbols-1164.md#sym-1163990)

<a id="sym-1164014"></a>

## __anon11a9d6ec0102

Source/Runtime/Analytics/TelemetryUtils/Tests/TelemetryRouterTests.cpp, строка 22 · function

```
__anon11a9d6ec0102(const FTestTelemetryData& In)
```

Лямбда AST · строки 22–24

```
22 Захват лямбды — [&DataReceived]
23 Обновляет DataReceived.Count операцией += с In.Count
```

<a id="sym-1164015"></a>

## __anon11a9d6ec0202

Source/Runtime/Analytics/TelemetryUtils/Tests/TelemetryRouterTests.cpp, строка 45 · function

```
__anon11a9d6ec0202(const FTestTelemetryData& In)
```

Лямбда AST · строки 45–47

```
45 Захват лямбды — [&ReceivedA]
46 Обновляет ReceivedA.Count операцией += с In.Count
```

<a id="sym-1164016"></a>

## __anon11a9d6ec0302

Source/Runtime/Analytics/TelemetryUtils/Tests/TelemetryRouterTests.cpp, строка 49 · function

```
__anon11a9d6ec0302(const FTestTelemetryData& In)
```

Лямбда AST · строки 49–51

```
49 Захват лямбды — [&ReceivedB]
50 Обновляет ReceivedB.Count операцией += с In.Count
```

<a id="sym-1164017"></a>

## FCallee::FCallee

Source/Runtime/Analytics/TelemetryUtils/Tests/TelemetryRouterTests.cpp, строка 72 · function

```
FCallee::FCallee()
```

AST · строки 72–74

```
73 Пустое тело функции.
```

<a id="sym-1164018"></a>

## FCallee::~FCallee

Source/Runtime/Analytics/TelemetryUtils/Tests/TelemetryRouterTests.cpp, строка 75 · function

```
FCallee::~FCallee()
```

AST · строки 75–77

```
76 Пустое тело функции.
```

<a id="sym-1164019"></a>

## FCallee::ReceiveTelemetry

Source/Runtime/Analytics/TelemetryUtils/Tests/TelemetryRouterTests.cpp, строка 79 · function

```
void FCallee::ReceiveTelemetry(const FTestTelemetryData & In)
```

AST · строки 79–82

```
81 Обновляет ReceivedData.Count операцией += с In.Count
```

<a id="sym-1164020"></a>

## UE::Jni::FLocalNotification::nativeAppOpenedWithLocalNotification

Source/Runtime/Android/AndroidLocalNotification/Private/AndroidJniLocalNotification.h, строка 15 · prototype

```
void JNICALL UE::Jni::FLocalNotification::nativeAppOpenedWithLocalNotification(JNIEnv * env,jobject thiz,jstring jactivationEvent,int32 jFireDate)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164023)

<a id="sym-1164021"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Android/AndroidLocalNotification/Private/AndroidLocalNotification.cpp, строка 16 · prototype

```
DEFINE_LOG_CATEGORY(LogAndroidLocalNotification)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1164022"></a>

## FAndroidLocalNotificationModule::GetLocalNotificationService

Source/Runtime/Android/AndroidLocalNotification/Private/AndroidLocalNotification.cpp, строка 22 · function

```
ILocalNotificationService * FAndroidLocalNotificationModule::GetLocalNotificationService()
```

AST · строки 22–32

```
24 Объявляет — static ILocalNotificationService* oneTrueLocalNotificationService = nullptr;
26 Если (oneTrueLocalNotificationService == nullptr)
28   Записывает в oneTrueLocalNotificationService значение new FAndroidLocalNotificationService
31 Возвращает oneTrueLocalNotificationService
```

<a id="sym-1164023"></a>

## UE::Jni::FLocalNotification::nativeAppOpenedWithLocalNotification

Source/Runtime/Android/AndroidLocalNotification/Private/AndroidLocalNotification.cpp, строка 37 · function

```
void JNICALL UE::Jni::FLocalNotification::nativeAppOpenedWithLocalNotification(JNIEnv * jenv,jobject thiz,jstring jactivationEvent,int32 jFireDate)
```

Границы Ctags · строки 37–64

```
39 Объявляет — auto ActivationEvent = FJavaHelper::FStringFromParam(jenv, jactivationEvent);
41 Объявляет — int32 FireDate = (int32)jFireDate;
43 Вызывает DECLARE_CYCLE_STAT(TEXT("FSimpleDelegateGraphTask.ProcessAppOpenedWithLocalNotification"), STAT_FSimpleDelegateGraphTask_ProcessAppOpenedWithLocalNotification, STATGROUP_TaskGraphTasks)
45 Вызывает FSimpleDelegateGraphTask::CreateAndDispatchWhenReady( FSimpleDelegateGraphTask::FDelegate::CreateLambda([=]() { ILocalNotificationService* AndroidLocalNotificationService = NULL; FString ModuleName = "AndroidLocalNotification"; // load the module by name ILocalNotificationModule* module = FModuleManager::LoadModulePtr<ILocalNotificationModule>(*ModuleName); // did the module exist? if (module != nullptr) { AndroidLocalNotificationService = module->GetLocalNotificationService(); AndroidLocalNotificationService->SetLaunchNotification(ActivationEvent, FireDate); } }), GET_STATID(STAT_FSimpleDelegateGraphTask_ProcessAppOpenedWithLocalNotification), nullptr, ENamedThreads::GameThread )
```

<a id="sym-1164024"></a>

## UE::Jni::FLocalNotification::nativeAppOpenedWithLocalNotification::__anon7e4268580102

Source/Runtime/Android/AndroidLocalNotification/Private/AndroidLocalNotification.cpp, строка 47 · function

```
UE::Jni::FLocalNotification::nativeAppOpenedWithLocalNotification::__anon7e4268580102()
```

Лямбда AST · строки 47–59

```
46 Захват лямбды — [=]
48 Объявляет — ILocalNotificationService* AndroidLocalNotificationService = NULL;
50 Объявляет — FString ModuleName = "AndroidLocalNotification";
52 Объявляет — ILocalNotificationModule* module = FModuleManager::LoadModulePtr<ILocalNotificationModule>(*ModuleName);
54 Если (module != nullptr)
56   Записывает в AndroidLocalNotificationService значение module->GetLocalNotificationService()
57   Вызывает AndroidLocalNotificationService->SetLaunchNotification(ActivationEvent, FireDate)
```

<a id="sym-1164025"></a>

## IMPLEMENT_MODULE

Source/Runtime/Android/AndroidLocalNotification/Private/AndroidLocalNotification.cpp, строка 68 · prototype

```
IMPLEMENT_MODULE(FAndroidLocalNotificationModule,AndroidLocalNotification)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1164026"></a>

## FAndroidLocalNotificationService::FAndroidLocalNotificationService

Source/Runtime/Android/AndroidLocalNotification/Private/AndroidLocalNotification.cpp, строка 73 · function

```
FAndroidLocalNotificationService::FAndroidLocalNotificationService()
```

AST · строки 73–77

```
74 Записывает в AppLaunchedWithNotification значение false
75 Записывает в LaunchNotificationActivationEvent значение "None"
76 Записывает в LaunchNotificationFireDate значение 0
```

<a id="sym-1164027"></a>

## FAndroidLocalNotificationService::ClearAllLocalNotifications

Source/Runtime/Android/AndroidLocalNotification/Private/AndroidLocalNotification.cpp, строка 79 · function

```
void FAndroidLocalNotificationService::ClearAllLocalNotifications()
```

AST · строки 79–85

```
81 Ветка препроцессора — #if USE_ANDROID_JNI
82   Объявляет — extern void AndroidThunkCpp_ClearAllLocalNotifications();
83   Вызывает AndroidThunkCpp_ClearAllLocalNotifications()
```

<a id="sym-1164028"></a>

## FAndroidLocalNotificationService::ScheduleLocalNotificationAtTime

Source/Runtime/Android/AndroidLocalNotification/Private/AndroidLocalNotification.cpp, строка 87 · function

```
int32 FAndroidLocalNotificationService::ScheduleLocalNotificationAtTime(const FDateTime & FireDateTime,bool LocalTime,const FText & Title,const FText & Body,const FText & Action,const FString & ActivationEvent)
```

AST · строки 87–95

```
89 Ветка препроцессора — #if USE_ANDROID_JNI
90   Объявляет — extern int32 AndroidThunkCpp_ScheduleLocalNotificationAtTime(const FDateTime & FireDateTime, bool LocalTime, const FText & Title, const FText & Body, const FText & Action, const FString & ActivationEvent, int32 IdOverride);
91   Возвращает AndroidThunkCpp_ScheduleLocalNotificationAtTime(FireDateTime, LocalTime, Title, Body, Action, ActivationEvent, -1)
92   Ветка препроцессора — #else
93     Возвращает -1
```

<a id="sym-1164029"></a>

## FAndroidLocalNotificationService::ScheduleLocalNotificationAtTimeOverrideId

Source/Runtime/Android/AndroidLocalNotification/Private/AndroidLocalNotification.cpp, строка 97 · function

```
int32 FAndroidLocalNotificationService::ScheduleLocalNotificationAtTimeOverrideId(const FDateTime & FireDateTime,bool LocalTime,const FText & Title,const FText & Body,const FText & Action,const FString & ActivationEvent,int32 IdOverride)
```

AST · строки 97–105

```
99 Ветка препроцессора — #if USE_ANDROID_JNI
100   Объявляет — extern int32 AndroidThunkCpp_ScheduleLocalNotificationAtTime(const FDateTime & FireDateTime, bool LocalTime, const FText & Title, const FText & Body, const FText & Action, const FString & ActivationEvent, int32 IdOverride);
101   Возвращает AndroidThunkCpp_ScheduleLocalNotificationAtTime(FireDateTime, LocalTime, Title, Body, Action, ActivationEvent, IdOverride)
102   Ветка препроцессора — #else
103     Возвращает -1
```

<a id="sym-1164030"></a>

## FAndroidLocalNotificationService::ScheduleLocalNotificationBadgeAtTime

Source/Runtime/Android/AndroidLocalNotification/Private/AndroidLocalNotification.cpp, строка 107 · function

```
int32 FAndroidLocalNotificationService::ScheduleLocalNotificationBadgeAtTime(const FDateTime & FireDateTime,bool LocalTime,const FString & ActivationEvent)
```

AST · строки 107–111

```
110 Возвращает -1
```

<a id="sym-1164031"></a>

## FAndroidLocalNotificationService::GetLaunchNotification

Source/Runtime/Android/AndroidLocalNotification/Private/AndroidLocalNotification.cpp, строка 113 · function

```
void FAndroidLocalNotificationService::GetLaunchNotification(bool & NotificationLaunchedApp,FString & ActivationEvent,int32 & FireDate)
```

AST · строки 113–119

```
115 Ветка препроцессора — #if USE_ANDROID_JNI
116   Объявляет — extern void AndroidThunkCpp_GetLaunchNotification(bool& NotificationLaunchedApp, FString& ActivationEvent, int32& FireDate);
117   Вызывает AndroidThunkCpp_GetLaunchNotification(NotificationLaunchedApp, ActivationEvent, FireDate)
```

<a id="sym-1164032"></a>

## FAndroidLocalNotificationService::SetLaunchNotification

Source/Runtime/Android/AndroidLocalNotification/Private/AndroidLocalNotification.cpp, строка 121 · function

```
void FAndroidLocalNotificationService::SetLaunchNotification(FString const & ActivationEvent,int32 FireDate)
```

AST · строки 121–124

```
122 Пустое тело функции.
```

<a id="sym-1164033"></a>

## FAndroidLocalNotificationService::CancelLocalNotification

Source/Runtime/Android/AndroidLocalNotification/Private/AndroidLocalNotification.cpp, строка 126 · function

```
void FAndroidLocalNotificationService::CancelLocalNotification(const FString & ActivationEvent)
```

AST · строки 126–129

```
127 Пустое тело функции.
```

<a id="sym-1164034"></a>

## FAndroidLocalNotificationService::CancelLocalNotification

Source/Runtime/Android/AndroidLocalNotification/Private/AndroidLocalNotification.cpp, строка 131 · function

```
void FAndroidLocalNotificationService::CancelLocalNotification(int32 NotificationId)
```

AST · строки 131–142

```
133 Если (NotificationId < 0)
135   Завершает вызов без значения
138 Ветка препроцессора — #if USE_ANDROID_JNI
139   Объявляет — extern bool AndroidThunkCpp_DestroyScheduledNotificationIfExists(int32 NotificationId);
140   Вызывает AndroidThunkCpp_DestroyScheduledNotificationIfExists(NotificationId)
```

<a id="sym-1164035"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Android/AndroidLocalNotification/Public/AndroidLocalNotification.h, строка 18 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogAndroidLocalNotification,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1164036"></a>

## FAndroidLocalNotificationService::FAndroidLocalNotificationService

Source/Runtime/Android/AndroidLocalNotification/Public/AndroidLocalNotification.h, строка 26 · prototype

```
FAndroidLocalNotificationService::FAndroidLocalNotificationService()
```

[Разбор связанной реализации](symbols-1165.md#sym-1164026)

<a id="sym-1164037"></a>

## FAndroidLocalNotificationService::ClearAllLocalNotifications

Source/Runtime/Android/AndroidLocalNotification/Public/AndroidLocalNotification.h, строка 28 · prototype

```
void FAndroidLocalNotificationService::ClearAllLocalNotifications()
```

[Разбор связанной реализации](symbols-1165.md#sym-1164027)

<a id="sym-1164038"></a>

## FAndroidLocalNotificationService::ScheduleLocalNotificationAtTime

Source/Runtime/Android/AndroidLocalNotification/Public/AndroidLocalNotification.h, строка 29 · prototype

```
int32 FAndroidLocalNotificationService::ScheduleLocalNotificationAtTime(const FDateTime & FireDateTime,bool LocalTime,const FText & Title,const FText & Body,const FText & Action,const FString & ActivationEvent)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164028)

<a id="sym-1164039"></a>

## FAndroidLocalNotificationService::ScheduleLocalNotificationAtTimeOverrideId

Source/Runtime/Android/AndroidLocalNotification/Public/AndroidLocalNotification.h, строка 30 · prototype

```
int32 FAndroidLocalNotificationService::ScheduleLocalNotificationAtTimeOverrideId(const FDateTime & FireDateTime,bool LocalTime,const FText & Title,const FText & Body,const FText & Action,const FString & ActivationEvent,int32 IdOverride)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164029)

<a id="sym-1164040"></a>

## FAndroidLocalNotificationService::ScheduleLocalNotificationBadgeAtTime

Source/Runtime/Android/AndroidLocalNotification/Public/AndroidLocalNotification.h, строка 31 · prototype

```
int32 FAndroidLocalNotificationService::ScheduleLocalNotificationBadgeAtTime(const FDateTime & FireDateTime,bool LocalTime,const FString & ActivationEvent)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164030)

<a id="sym-1164041"></a>

## FAndroidLocalNotificationService::GetLaunchNotification

Source/Runtime/Android/AndroidLocalNotification/Public/AndroidLocalNotification.h, строка 32 · prototype

```
void FAndroidLocalNotificationService::GetLaunchNotification(bool & NotificationLaunchedApp,FString & ActivationEvent,int32 & FireDate)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164031)

<a id="sym-1164042"></a>

## FAndroidLocalNotificationService::SetLaunchNotification

Source/Runtime/Android/AndroidLocalNotification/Public/AndroidLocalNotification.h, строка 33 · prototype

```
void FAndroidLocalNotificationService::SetLaunchNotification(FString const & ActivationEvent,int32 FireDate)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164032)

<a id="sym-1164043"></a>

## FAndroidLocalNotificationService::CancelLocalNotification

Source/Runtime/Android/AndroidLocalNotification/Public/AndroidLocalNotification.h, строка 34 · prototype

```
void FAndroidLocalNotificationService::CancelLocalNotification(const FString & ActivationEvent)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164033)

<a id="sym-1164044"></a>

## FAndroidLocalNotificationService::CancelLocalNotification

Source/Runtime/Android/AndroidLocalNotification/Public/AndroidLocalNotification.h, строка 35 · prototype

```
void FAndroidLocalNotificationService::CancelLocalNotification(int NotificationId)
```

Реализация для этой записи пока не установлена.

<a id="sym-1164045"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Android/AndroidRuntimeSettings/Classes/AndroidRuntimeSettings.h, строка 15 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogAndroidRuntimeSettings,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1164046"></a>

## FGooglePlayAchievementMapping::GENERATED_USTRUCT_BODY

Source/Runtime/Android/AndroidRuntimeSettings/Classes/AndroidRuntimeSettings.h, строка 152 · prototype

```
FGooglePlayAchievementMapping::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1164047"></a>

## FGooglePlayLeaderboardMapping::GENERATED_USTRUCT_BODY

Source/Runtime/Android/AndroidRuntimeSettings/Classes/AndroidRuntimeSettings.h, строка 169 · prototype

```
FGooglePlayLeaderboardMapping::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1164048"></a>

## UAndroidRuntimeSettings::PostReloadConfig

Source/Runtime/Android/AndroidRuntimeSettings/Classes/AndroidRuntimeSettings.h, строка 753 · prototype

```
UE_API void UAndroidRuntimeSettings::PostReloadConfig(class FProperty * PropertyThatWasLoaded)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164059)

<a id="sym-1164049"></a>

## UAndroidRuntimeSettings::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/Android/AndroidRuntimeSettings/Classes/AndroidRuntimeSettings.h, строка 758 · prototype

```
UAndroidRuntimeSettings::DECLARE_MULTICAST_DELEGATE_OneParam(FPropertyChanged,struct FPropertyChangedEvent &)
```

Явное объявление · строки 758–758

```
Объявляет многоадресный делегат. Аргументы объявления — (FPropertyChanged,struct FPropertyChangedEvent &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1164050"></a>

## UAndroidRuntimeSettings::PostEditChangeProperty

Source/Runtime/Android/AndroidRuntimeSettings/Classes/AndroidRuntimeSettings.h, строка 763 · prototype

```
UE_API void UAndroidRuntimeSettings::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164064)

Комментарий исходника

```
UObject interface
```

<a id="sym-1164051"></a>

## UAndroidRuntimeSettings::PostInitProperties

Source/Runtime/Android/AndroidRuntimeSettings/Classes/AndroidRuntimeSettings.h, строка 764 · prototype

```
UE_API void UAndroidRuntimeSettings::PostInitProperties()
```

[Разбор связанной реализации](symbols-1165.md#sym-1164065)

<a id="sym-1164052"></a>

## UAndroidRuntimeSettings::HandlesRGBHWSupport

Source/Runtime/Android/AndroidRuntimeSettings/Classes/AndroidRuntimeSettings.h, строка 765 · prototype

```
UE_API void UAndroidRuntimeSettings::HandlesRGBHWSupport()
```

[Разбор связанной реализации](symbols-1165.md#sym-1164060)

<a id="sym-1164053"></a>

## UAndroidRuntimeSettings::HandleMetaQuestSupport

Source/Runtime/Android/AndroidRuntimeSettings/Classes/AndroidRuntimeSettings.h, строка 767 · function

```
UE_API void UAndroidRuntimeSettings::HandleMetaQuestSupport()
```

Передаёт управление HandleXRSupport без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 767–767

```
767 Вызывает HandleXRSupport()
```

<a id="sym-1164054"></a>

## UAndroidRuntimeSettings::HandleXRSupport

Source/Runtime/Android/AndroidRuntimeSettings/Classes/AndroidRuntimeSettings.h, строка 768 · prototype

```
UE_API void UAndroidRuntimeSettings::HandleXRSupport()
```

[Разбор связанной реализации](symbols-1165.md#sym-1164061)

<a id="sym-1164055"></a>

## UAndroidRuntimeSettings::RemoveExtraApplicationTag

Source/Runtime/Android/AndroidRuntimeSettings/Classes/AndroidRuntimeSettings.h, строка 769 · prototype

```
UE_API void UAndroidRuntimeSettings::RemoveExtraApplicationTag(FString TagToRemove)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164062)

<a id="sym-1164056"></a>

## UAndroidRuntimeSettings::EnsureValidGPUArch

Source/Runtime/Android/AndroidRuntimeSettings/Classes/AndroidRuntimeSettings.h, строка 772 · prototype

```
UE_API void UAndroidRuntimeSettings::EnsureValidGPUArch()
```

[Разбор связанной реализации](symbols-1165.md#sym-1164066)

Комментарий исходника

```
End of UObject interface
```

<a id="sym-1164057"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Android/AndroidRuntimeSettings/Private/AndroidRuntimeSettings.cpp, строка 19 · prototype

```
DEFINE_LOG_CATEGORY(LogAndroidRuntimeSettings)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1164058"></a>

## UAndroidRuntimeSettings::UAndroidRuntimeSettings

Source/Runtime/Android/AndroidRuntimeSettings/Private/AndroidRuntimeSettings.cpp, строка 21 · function

```
UAndroidRuntimeSettings::UAndroidRuntimeSettings(const FObjectInitializer & ObjectInitializer)
```

AST · строки 21–54

```
22 Инициализирует — : Super(ObjectInitializer) , Orientation(EAndroidScreenOrientation::Landscape) , MinAspectRatio(0.0f) , MaxAspectRatio(2.4f) , bAndroidVoiceEnabled(false) , bPackageForOpenXRImmersive(false) , bPackageForMetaQuest(false) , bEnableGooglePlaySupport(false) , RequestCodeForPlayGamesActivities(80002) , bForceRefreshToken(false) , bSupportAdMob(true) , bBlockAndroidKeysOnControllers(false) , AudioSampleRate(44100) , AudioCallbackBufferFrameSize(1024) , AudioNumBuffersToEnqueue(4) , CacheSizeKB(65536) , MaxSampleRate(48000) , HighSampleRate(32000) , MedSampleRate(24000) , LowSampleRate(12000) , MinSampleRate(8000) , CompressionQualityModifier(1) , bMultiTargetFormat_ETC2(true) , bMultiTargetFormat_DXT(true) , bMultiTargetFormat_ASTC(true) , TextureFormatPriority_ETC2(0.2f) , TextureFormatPriority_DXT(0.6f) , TextureFormatPriority_ASTC(0.9f) , bASTCUseRDO(false) , bStreamLandscapeMeshLODs(false)
53 Записывает в bBuildForES31 значение bBuildForES31 || !bSupportsVulkan
```

<a id="sym-1164059"></a>

## UAndroidRuntimeSettings::PostReloadConfig

Source/Runtime/Android/AndroidRuntimeSettings/Private/AndroidRuntimeSettings.cpp, строка 56 · function

```
void UAndroidRuntimeSettings::PostReloadConfig(FProperty * PropertyThatWasLoaded)
```

AST · строки 56–65

```
58 Вызывает Super::PostReloadConfig(PropertyThatWasLoaded)
60 Ветка препроцессора — #if PLATFORM_ANDROID
62   Вызывает FPlatformApplicationMisc::SetGamepadsAllowed(bAllowControllers)
```

<a id="sym-1164060"></a>

## UAndroidRuntimeSettings::HandlesRGBHWSupport

Source/Runtime/Android/AndroidRuntimeSettings/Private/AndroidRuntimeSettings.cpp, строка 69 · function

```
void UAndroidRuntimeSettings::HandlesRGBHWSupport()
```

AST · строки 69–86

```
71 Объявляет — const bool SupportssRGB = bPackageForMetaQuest || bPackageForOpenXRImmersive;
72 Объявляет — URendererSettings* const Settings = GetMutableDefault<URendererSettings>();
73 Объявляет — static auto* MobileUseHWsRGBEncodingCVAR = IConsoleManager::Get().FindConsoleVariable(TEXT("r.Mobile.UseHWsRGBEncoding"));
75 Если (SupportssRGB != Settings->bMobileUseHWsRGBEncoding)
77   Записывает в Settings->bMobileUseHWsRGBEncoding значение SupportssRGB
78   Вызывает Settings->UpdateSinglePropertyInConfigFile(Settings->GetClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(URendererSettings, bMobileUseHWsRGBEncoding)), GetDefaultConfigFilename())
81 Если (MobileUseHWsRGBEncodingCVAR && MobileUseHWsRGBEncodingCVAR->GetInt() != (int)SupportssRGB)
83   Вызывает MobileUseHWsRGBEncodingCVAR->Set((int)SupportssRGB)
```

<a id="sym-1164061"></a>

## UAndroidRuntimeSettings::HandleXRSupport

Source/Runtime/Android/AndroidRuntimeSettings/Private/AndroidRuntimeSettings.cpp, строка 88 · function

```
void UAndroidRuntimeSettings::HandleXRSupport()
```

AST · строки 88–125

```
90 Объявляет — const FString SupportedDevicesTag("<meta-data android:name=\"com.oculus.supportedDevices\"");
92 Если (bPackageForMetaQuest)
94   Если (!bBuildForArm64)
96     Записывает в bBuildForArm64 значение true
97     Вызывает UpdateSinglePropertyInConfigFile(GetClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UAndroidRuntimeSettings, bBuildForArm64)), GetDefaultConfigFilename())
98     Вызывает UE_LOGF(LogAndroidRuntimeSettings, Warning, "Enabled Package for Meta Quest devices. Support arm64 has been changed to true.\n")
101   Объявляет — int32 SupportedDevicesTagIndex = ExtraApplicationSettings.Find("com.oculus.supportedDevices");
102   Объявляет — FString SupportedDevicesValue("quest2|questpro|quest3|quest3s");
103   Объявляет — int32 SupportedDevicesIndex = ExtraApplicationSettings.Find(SupportedDevicesValue);
106   Объявляет — bool bNeedtoUpdateDevices = (SupportedDevicesTagIndex != INDEX_NONE) && (SupportedDevicesIndex == INDEX_NONE);
109   Если (bNeedtoUpdateDevices)
111     Вызывает RemoveExtraApplicationTag(SupportedDevicesTag)
114   Если (SupportedDevicesTagIndex == INDEX_NONE || bNeedtoUpdateDevices)
116     Вызывает ExtraApplicationSettings.Append("<meta-data android:name=\"com.oculus.supportedDevices\" android:value=\"" + SupportedDevicesValue + "\" />")
117     Вызывает UpdateSinglePropertyInConfigFile(GetClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UAndroidRuntimeSettings, ExtraApplicationSettings)), GetDefaultConfigFilename())
120 Иначе
123   Вызывает RemoveExtraApplicationTag(SupportedDevicesTag)
```

<a id="sym-1164062"></a>

## UAndroidRuntimeSettings::RemoveExtraApplicationTag

Source/Runtime/Android/AndroidRuntimeSettings/Private/AndroidRuntimeSettings.cpp, строка 127 · function

```
void UAndroidRuntimeSettings::RemoveExtraApplicationTag(FString TagToRemove)
```

AST · строки 127–143

```
129 Объявляет — int32 StartIndex = ExtraApplicationSettings.Find(TagToRemove);
130 Если (StartIndex != INDEX_NONE)
132   Объявляет — int32 EndIndex = ExtraApplicationSettings.Find(">", ESearchCase::IgnoreCase, ESearchDir::FromStart, StartIndex);
133   Если (EndIndex == INDEX_NONE)
135     Вызывает UE_LOGF(LogAndroidRuntimeSettings, Warning, "RemoveExtraApplicationTag found what looks like corrupt xml, cannot remove tag.\n")
137   Иначе
139     Вызывает ExtraApplicationSettings.RemoveAt(StartIndex, EndIndex - StartIndex + 1)
140     Вызывает UpdateSinglePropertyInConfigFile(GetClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UAndroidRuntimeSettings, ExtraApplicationSettings)), GetDefaultConfigFilename())
```

<a id="sym-1164063"></a>

## InvalidateAllAndroidPlatforms

Source/Runtime/Android/AndroidRuntimeSettings/Private/AndroidRuntimeSettings.cpp, строка 145 · function

```
void InvalidateAllAndroidPlatforms()
```

AST · строки 145–154

```
147 Объявляет — ITargetPlatformModule* Module = FModuleManager::GetModulePtr<IAndroidTargetPlatformModule>("AndroidTargetPlatform");
150 Перебор — for (ITargetPlatform* TargetPlatform : Module->GetTargetPlatforms())
152   Вызывает FCoreDelegates::OnTargetPlatformChangedSupportedFormats.Broadcast(TargetPlatform)
```

<a id="sym-1164064"></a>

## UAndroidRuntimeSettings::PostEditChangeProperty

Source/Runtime/Android/AndroidRuntimeSettings/Private/AndroidRuntimeSettings.cpp, строка 156 · function

```
void UAndroidRuntimeSettings::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 156–219

```
158 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
161 Если (!bBuildForX8664 && !bBuildForArm64)
163   Записывает в bBuildForArm64 значение true
164   Вызывает UpdateSinglePropertyInConfigFile(GetClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UAndroidRuntimeSettings, bBuildForArm64)), GetDefaultConfigFilename())
167 Если (PropertyChangedEvent.Property != nullptr)
169   Если (PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(UAndroidRuntimeSettings, bSupportsVulkan) || PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(UAndroidRuntimeSettings, bBuildForES31))
173     Вызывает InvalidateAllAndroidPlatforms()
175     Вызывает OnPropertyChanged.Broadcast(PropertyChangedEvent)
179 Вызывает EnsureValidGPUArch()
181 Если (PropertyChangedEvent.Property != nullptr && PropertyChangedEvent.Property->GetName().StartsWith(TEXT("bMultiTargetFormat")))
183   Вызывает UpdateSinglePropertyInConfigFile(PropertyChangedEvent.Property, GetDefaultConfigFilename())
186   Если (!bMultiTargetFormat_ETC2 && !bMultiTargetFormat_DXT && !bMultiTargetFormat_ASTC)
188     Записывает в bMultiTargetFormat_ETC2 значение true
189     Вызывает UpdateSinglePropertyInConfigFile(GetClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UAndroidRuntimeSettings, bMultiTargetFormat_ETC2)), GetDefaultConfigFilename())
193   Объявляет — IAndroidTargetPlatformControlsModule* Module = FModuleManager::GetModulePtr<IAndroidTargetPlatformControlsModule>("AndroidTargetPlatformControls");
194   Если (Module)
196     Вызывает Module->NotifyMultiSelectedFormatsChanged()
200 Если (PropertyChangedEvent.Property != nullptr && PropertyChangedEvent.Property->GetName().StartsWith(TEXT("TextureFormatPriority")))
202   Вызывает UpdateSinglePropertyInConfigFile(PropertyChangedEvent.Property, GetDefaultConfigFilename())
205   Объявляет — IAndroidTargetPlatformControlsModule* Module = FModuleManager::GetModulePtr<IAndroidTargetPlatformControlsModule>("AndroidTargetPlatformControls");
206   Если (Module)
208     Вызывает Module->NotifyMultiSelectedFormatsChanged()
212 Если (PropertyChangedEvent.Property != nullptr && (PropertyChangedEvent.Property->GetName().StartsWith(TEXT("bPackageForMetaQuest")) || PropertyChangedEvent.Property->GetName().StartsWith(TEXT("bPackageForOpenXRImmersive"))))
215   Вызывает HandleXRSupport()
218 Вызывает HandlesRGBHWSupport()
```

<a id="sym-1164065"></a>

## UAndroidRuntimeSettings::PostInitProperties

Source/Runtime/Android/AndroidRuntimeSettings/Private/AndroidRuntimeSettings.cpp, строка 221 · function

```
void UAndroidRuntimeSettings::PostInitProperties()
```

AST · строки 221–236

```
223 Вызывает Super::PostInitProperties()
226 Если (!AdMobAdUnitID.IsEmpty())
228   Вызывает AdMobAdUnitIDs.Add(AdMobAdUnitID)
229   Вызывает AdMobAdUnitID.Empty()
230   Вызывает TryUpdateDefaultConfigFile()
233 Вызывает EnsureValidGPUArch()
234 Вызывает HandlesRGBHWSupport()
235 Вызывает HandleXRSupport()
```

<a id="sym-1164066"></a>

## UAndroidRuntimeSettings::EnsureValidGPUArch

Source/Runtime/Android/AndroidRuntimeSettings/Private/AndroidRuntimeSettings.cpp, строка 238 · function

```
void UAndroidRuntimeSettings::EnsureValidGPUArch()
```

AST · строки 238–261

```
241 Если (!bSupportsVulkan && !bBuildForES31 && !bSupportsVulkanSM5)
243   Вызывает UE_LOGF(LogAndroidRuntimeSettings, Warning, "No GPU architecture is selected.\n")
245   Если (bPackageForMetaQuest || bPackageForOpenXRImmersive)
247     Записывает в bSupportsVulkan значение true
248     Вызывает UpdateSinglePropertyInConfigFile(GetClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UAndroidRuntimeSettings, bSupportsVulkan)), GetDefaultConfigFilename())
249     Вызывает UE_LOGF(LogAndroidRuntimeSettings, Warning, "Support Vulkan has been changed to true.\n")
251   Иначе
253     Записывает в bBuildForES31 значение true
254     Вызывает UpdateSinglePropertyInConfigFile(GetClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UAndroidRuntimeSettings, bBuildForES31)), GetDefaultConfigFilename())
255     Вызывает UE_LOGF(LogAndroidRuntimeSettings, Warning, "Support OpenGL ES3.2 has been changed to true.\n")
259   Вызывает InvalidateAllAndroidPlatforms()
```

<a id="sym-1164067"></a>

## IMPLEMENT_MODULE

Source/Runtime/Android/AndroidRuntimeSettings/Private/AndroidRuntimeSettingsModule.cpp, строка 6 · prototype

```
IMPLEMENT_MODULE(FDefaultModuleImpl,AndroidRuntimeSettings)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1164068"></a>

## FAudioMixerModuleAndroid::StartupModule

Source/Runtime/Android/AudioMixerAndroid/Private/AudioMixerAndroid.cpp, строка 11 · function

```
void FAudioMixerModuleAndroid::StartupModule()
```

AST · строки 11–16

```
13 Вызывает IAudioDeviceModule::StartupModule()
15 Вызывает FModuleManager::Get().LoadModuleChecked(TEXT("AudioMixerCore"))
```

<a id="sym-1164069"></a>

## FAudioMixerModuleAndroid::IsAudioMixerModule

Source/Runtime/Android/AudioMixerAndroid/Private/AudioMixerAndroid.cpp, строка 18 · function

```
bool FAudioMixerModuleAndroid::IsAudioMixerModule() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 18–18

```
18 Возвращает true
```

<a id="sym-1164070"></a>

## FAudioMixerModuleAndroid::CreateAudioMixerPlatformInterface

Source/Runtime/Android/AudioMixerAndroid/Private/AudioMixerAndroid.cpp, строка 20 · function

```
Audio::IAudioMixerPlatformInterface * FAudioMixerModuleAndroid::CreateAudioMixerPlatformInterface()
```

AST · строки 20–23

```
22 Возвращает new Audio::FMixerPlatformAndroid()
```

<a id="sym-1164071"></a>

## IMPLEMENT_MODULE

Source/Runtime/Android/AudioMixerAndroid/Private/AudioMixerAndroid.cpp, строка 26 · prototype

```
IMPLEMENT_MODULE(FAudioMixerModuleAndroid,AudioMixerAndroid)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1164072"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Android/AudioMixerAndroid/Private/AudioMixerPlatformAndroid.cpp, строка 19 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogAudioMixerAndroid,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1164073"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Android/AudioMixerAndroid/Private/AudioMixerPlatformAndroid.cpp, строка 20 · prototype

```
DEFINE_LOG_CATEGORY(LogAudioMixerAndroid)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1164074"></a>

## AndroidThunkCpp_GetMetaDataInt

Source/Runtime/Android/AudioMixerAndroid/Private/AudioMixerPlatformAndroid.cpp, строка 49 · prototype

```
int32 AndroidThunkCpp_GetMetaDataInt(const FString & Key)
```

Реализация для этой записи пока не установлена.

<a id="sym-1164075"></a>

## Audio::FMixerPlatformAndroid::FMixerPlatformAndroid

Source/Runtime/Android/AudioMixerAndroid/Private/AudioMixerPlatformAndroid.cpp, строка 54 · function

```
Audio::FMixerPlatformAndroid::FMixerPlatformAndroid()
```

AST · строки 54–61

```
55 Инициализирует — : bSuspended(false) , bInitialized(false) , bInCallback(false) , NumSamplesPerRenderCallback(0) , NumSamplesPerDeviceCallback(0)
60 Пустое тело функции.
```

<a id="sym-1164076"></a>

## Audio::FMixerPlatformAndroid::~FMixerPlatformAndroid

Source/Runtime/Android/AudioMixerAndroid/Private/AudioMixerPlatformAndroid.cpp, строка 63 · function

```
Audio::FMixerPlatformAndroid::~FMixerPlatformAndroid()
```

AST · строки 63–69

```
65 Если (bInitialized)
67   Вызывает TeardownHardware()
```

<a id="sym-1164077"></a>

## Audio::FMixerPlatformAndroid::GetErrorString

Source/Runtime/Android/AudioMixerAndroid/Private/AudioMixerPlatformAndroid.cpp, строка 71 · function

```
const TCHAR * Audio::FMixerPlatformAndroid::GetErrorString(SLresult Result)
```

AST · строки 71–94

```
73 Выбор ветви — switch (Result)
75   Ветка SL_RESULT_PRECONDITIONS_VIOLATED
75     Возвращает TEXT("SL_RESULT_PRECONDITIONS_VIOLATED")
76   Ветка SL_RESULT_PARAMETER_INVALID
76     Возвращает TEXT("SL_RESULT_PARAMETER_INVALID")
77   Ветка SL_RESULT_MEMORY_FAILURE
77     Возвращает TEXT("SL_RESULT_MEMORY_FAILURE")
78   Ветка SL_RESULT_RESOURCE_ERROR
78     Возвращает TEXT("SL_RESULT_RESOURCE_ERROR")
79   Ветка SL_RESULT_RESOURCE_LOST
79     Возвращает TEXT("SL_RESULT_RESOURCE_LOST")
80   Ветка SL_RESULT_IO_ERROR
80     Возвращает TEXT("SL_RESULT_IO_ERROR")
81   Ветка SL_RESULT_BUFFER_INSUFFICIENT
81     Возвращает TEXT("SL_RESULT_BUFFER_INSUFFICIENT")
82   Ветка SL_RESULT_CONTENT_CORRUPTED
82     Возвращает TEXT("SL_RESULT_CONTENT_CORRUPTED")
83   Ветка SL_RESULT_CONTENT_UNSUPPORTED
83     Возвращает TEXT("SL_RESULT_CONTENT_UNSUPPORTED")
84   Ветка SL_RESULT_CONTENT_NOT_FOUND
84     Возвращает TEXT("SL_RESULT_CONTENT_NOT_FOUND")
85   Ветка SL_RESULT_PERMISSION_DENIED
85     Возвращает TEXT("SL_RESULT_PERMISSION_DENIED")
86   Ветка SL_RESULT_FEATURE_UNSUPPORTED
86     Возвращает TEXT("SL_RESULT_FEATURE_UNSUPPORTED")
87   Ветка SL_RESULT_INTERNAL_ERROR
87     Возвращает TEXT("SL_RESULT_INTERNAL_ERROR")
88   Ветка SL_RESULT_OPERATION_ABORTED
88     Возвращает TEXT("SL_RESULT_OPERATION_ABORTED")
89   Ветка SL_RESULT_CONTROL_LOST
89     Возвращает TEXT("SL_RESULT_CONTROL_LOST")
91   Ветка default
92   Ветка SL_RESULT_UNKNOWN_ERROR
92     Возвращает TEXT("SL_RESULT_UNKNOWN_ERROR")
```

<a id="sym-1164078"></a>

## Audio::FMixerPlatformAndroid::GetDeviceBufferSize

Source/Runtime/Android/AudioMixerAndroid/Private/AudioMixerPlatformAndroid.cpp, строка 96 · function

```
int32 Audio::FMixerPlatformAndroid::GetDeviceBufferSize(int32 RenderCallbackSize) const
```

AST · строки 96–113

```
98 Ветка препроцессора — #if USE_ANDROID_JNI
100   Объявляет — int32 MinFramesPerBuffer = AndroidThunkCpp_GetMetaDataInt(TEXT("audiomanager.framesPerBuffer"));
102   Объявляет — int32 BufferSizeToUse = MinFramesPerBuffer;
103   Цикл с условием — while (BufferSizeToUse < RenderCallbackSize)
105     Обновляет BufferSizeToUse операцией += с MinFramesPerBuffer
108   Возвращает BufferSizeToUse
109   Ветка препроцессора — #else
110     Вызывает ensureMsgf(false, TEXT("JNI not supported on this platform. Audio output may be broken."))
111     Возвращает 1024
```

<a id="sym-1164079"></a>

## Audio::FMixerPlatformAndroid::InitializeHardware

Source/Runtime/Android/AudioMixerAndroid/Private/AudioMixerPlatformAndroid.cpp, строка 115 · function

```
bool Audio::FMixerPlatformAndroid::InitializeHardware()
```

AST · строки 115–148

```
117 Если (bInitialized)
119   Возвращает false
122 Объявляет — SLresult Result;
123 Объявляет — SLEngineOption EngineOption[] = { {(SLuint32) SL_ENGINEOPTION_THREADSAFE, (SLuint32) SL_BOOLEAN_TRUE} };
126 Записывает в Result значение slCreateEngine( &SL_EngineObject, 1, EngineOption, 0, NULL, NULL)
127 Вызывает OPENSLES_CHECK_ON_FAIL(Result)
130 Записывает в Result значение (*SL_EngineObject)->Realize(SL_EngineObject, SL_BOOLEAN_FALSE)
131 Вызывает OPENSLES_CHECK_ON_FAIL(Result)
134 Записывает в Result значение (*SL_EngineObject)->GetInterface(SL_EngineObject, SL_IID_ENGINE, &SL_EngineEngine)
135 Вызывает OPENSLES_CHECK_ON_FAIL(Result)
138 Записывает в Result значение (*SL_EngineEngine)->CreateOutputMix(SL_EngineEngine, &SL_OutputMixObject, 0, NULL, NULL )
139 Вызывает OPENSLES_CHECK_ON_FAIL(Result)
142 Записывает в Result значение (*SL_OutputMixObject)->Realize(SL_OutputMixObject, SL_BOOLEAN_FALSE)
143 Вызывает OPENSLES_CHECK_ON_FAIL(Result)
145 Записывает в bInitialized значение true
147 Возвращает true
```

<a id="sym-1164080"></a>

## Audio::FMixerPlatformAndroid::TeardownHardware

Source/Runtime/Android/AudioMixerAndroid/Private/AudioMixerPlatformAndroid.cpp, строка 150 · function

```
bool Audio::FMixerPlatformAndroid::TeardownHardware()
```

AST · строки 150–176

```
152 Если (!bInitialized)
154   Возвращает true
159 Если (SL_OutputMixObject)
161   Вызывает (*SL_OutputMixObject)->Destroy(SL_OutputMixObject)
162   Записывает в SL_OutputMixObject значение nullptr
165 Если (SL_EngineObject)
167   Вызывает (*SL_EngineObject)->Destroy(SL_EngineObject)
169   Записывает в SL_EngineObject значение nullptr
170   Записывает в SL_EngineEngine значение nullptr
173 Записывает в bInitialized значение false
175 Возвращает true
```

<a id="sym-1164081"></a>

## Audio::FMixerPlatformAndroid::IsInitialized

Source/Runtime/Android/AudioMixerAndroid/Private/AudioMixerPlatformAndroid.cpp, строка 178 · function

```
bool Audio::FMixerPlatformAndroid::IsInitialized() const
```

AST · строки 178–181

```
180 Возвращает bInitialized
```

<a id="sym-1164082"></a>

## Audio::FMixerPlatformAndroid::GetNumOutputDevices

Source/Runtime/Android/AudioMixerAndroid/Private/AudioMixerPlatformAndroid.cpp, строка 183 · function

```
bool Audio::FMixerPlatformAndroid::GetNumOutputDevices(uint32 & OutNumOutputDevices)
```

AST · строки 183–187

```
185 Записывает в OutNumOutputDevices значение 1
186 Возвращает true
```

<a id="sym-1164083"></a>

## Audio::FMixerPlatformAndroid::GetOutputDeviceInfo

Source/Runtime/Android/AudioMixerAndroid/Private/AudioMixerPlatformAndroid.cpp, строка 189 · function

```
bool Audio::FMixerPlatformAndroid::GetOutputDeviceInfo(const uint32 InDeviceIndex,FAudioPlatformDeviceInfo & OutInfo)
```

AST · строки 189–205

```
191 Ветка препроцессора — #if USE_ANDROID_JNI
192   Записывает в OutInfo.Name значение TEXT("Android Audio Device")
193   Записывает в OutInfo.DeviceId значение 0
194   Записывает в OutInfo.bIsSystemDefault значение true
195   Записывает в OutInfo.SampleRate значение AndroidThunkCpp_GetMetaDataInt(TEXT("audiomanager.optimalSampleRate"))
196   Записывает в OutInfo.NumChannels значение 2
197   Записывает в OutInfo.Format значение EAudioMixerStreamDataFormat::Int16
198   Вызывает OutInfo.OutputChannelArray.SetNum(2)
199   Записывает в OutInfo.OutputChannelArray[0] значение EAudioMixerChannel::FrontLeft
200   Записывает в OutInfo.OutputChannelArray[1] значение EAudioMixerChannel::FrontRight
201   Возвращает true
202   Ветка препроцессора — #else
203     Возвращает false
```

<a id="sym-1164084"></a>

## Audio::FMixerPlatformAndroid::GetDefaultOutputDeviceIndex

Source/Runtime/Android/AudioMixerAndroid/Private/AudioMixerPlatformAndroid.cpp, строка 207 · function

```
bool Audio::FMixerPlatformAndroid::GetDefaultOutputDeviceIndex(uint32 & OutDefaultDeviceIndex) const
```

AST · строки 207–211

```
209 Записывает в OutDefaultDeviceIndex значение 0
210 Возвращает true
```

<a id="sym-1164085"></a>

## Audio::FMixerPlatformAndroid::OpenAudioStream

Source/Runtime/Android/AudioMixerAndroid/Private/AudioMixerPlatformAndroid.cpp, строка 213 · function

```
bool Audio::FMixerPlatformAndroid::OpenAudioStream(const FAudioMixerOpenStreamParams & Params)
```

AST · строки 213–295

```
215 Если (!bInitialized || AudioStreamInfo.StreamState != EAudioOutputStreamState::Closed)
217   Возвращает false
220 Записывает в OpenStreamParams значение Params
222 Вызывает AudioStreamInfo.Reset()
224 Записывает в AudioStreamInfo.OutputDeviceIndex значение 0
225 Записывает в AudioStreamInfo.NumOutputFrames значение OpenStreamParams.NumFrames
226 Записывает в AudioStreamInfo.NumBuffers значение FMath::Max(OpenStreamParams.NumBuffers, 4)
227 Записывает в AudioStreamInfo.AudioMixer значение OpenStreamParams.AudioMixer
229 Если (!GetOutputDeviceInfo(AudioStreamInfo.OutputDeviceIndex, AudioStreamInfo.DeviceInfo))
231   Возвращает false
234 Записывает в AudioStreamInfo.DeviceInfo.SampleRate значение OpenStreamParams.SampleRate
236 Объявляет — SLresult Result;
238 Объявляет — FAudioPlatformSettings PlatformSettings = GetPlatformSettings();
242 Записывает в NumSamplesPerRenderCallback значение OpenStreamParams.NumFrames * AudioStreamInfo.DeviceInfo.NumChannels
243 Записывает в NumSamplesPerDeviceCallback значение PlatformSettings.CallbackBufferFrameSize * AudioStreamInfo.DeviceInfo.NumChannels
244 Объявляет — const int32 MaxCircularBufferCapacity = FMath::Max<int32>(NumSamplesPerRenderCallback, NumSamplesPerDeviceCallback) * 2;
245 Вызывает CircularOutputBuffer.SetCapacity(MaxCircularBufferCapacity)
247 Вызывает DeviceBuffer.Reset()
248 Вызывает DeviceBuffer.AddUninitialized(NumSamplesPerDeviceCallback)
251 Объявляет — SLDataLocator_AndroidSimpleBufferQueue LocationBuffer = { SL_DATALOCATOR_ANDROIDSIMPLEBUFFERQUEUE, 1};
254 Объявляет — SLDataFormat_PCM PCM_Format = { SL_DATAFORMAT_PCM, (SLuint32)AudioStreamInfo.DeviceInfo.NumChannels, (SLuint32)(AudioStreamInfo.DeviceInfo.SampleRate * 1000), // NOTE: OpenSLES has sample rates specified in millihertz. SL_PCMSAMPLEFORMAT_FIXED_16, SL_PCMSAMPLEFORMAT_FIXED_16, SL_SPEAKER_FRONT_LEFT | SL_SPEAKER_FRONT_RIGHT, SL_BYTEORDER_LITTLEENDIAN };
264 Объявляет — SLDataSource SoundDataSource = { &LocationBuffer, &PCM_Format };
267 Объявляет — SLDataLocator_OutputMix OutputMix = { SL_DATALOCATOR_OUTPUTMIX, SL_OutputMixObject };
268 Объявляет — SLDataSink AudioSink = { &OutputMix, nullptr };
271 Объявляет — const SLInterfaceID InterfaceIds[] = {SL_IID_BUFFERQUEUE, SL_IID_VOLUME};
272 Объявляет — const SLboolean Req[] = {SL_BOOLEAN_TRUE, SL_BOOLEAN_TRUE};
274 Записывает в Result значение (*SL_EngineEngine)->CreateAudioPlayer(SL_EngineEngine, &SL_PlayerObject, &SoundDataSource, &AudioSink, sizeof(InterfaceIds) / sizeof(SLInterfaceID), InterfaceIds, Req)
275 Вызывает OPENSLES_RETURN_ON_FAIL(Result)
278 Записывает в Result значение (*SL_PlayerObject)->Realize(SL_PlayerObject, SL_BOOLEAN_FALSE)
279 Вызывает OPENSLES_RETURN_ON_FAIL(Result)
282 Записывает в Result значение (*SL_PlayerObject)->GetInterface(SL_PlayerObject, SL_IID_PLAY, &SL_PlayerPlayInterface)
283 Вызывает OPENSLES_RETURN_ON_FAIL(Result)
286 Записывает в Result значение (*SL_PlayerObject)->GetInterface(SL_PlayerObject, SL_IID_BUFFERQUEUE, &SL_PlayerBufferQueue)
287 Вызывает OPENSLES_RETURN_ON_FAIL(Result)
289 Записывает в Result значение (*SL_PlayerBufferQueue)->RegisterCallback(SL_PlayerBufferQueue, OpenSLBufferQueueCallback, (void*)this)
290 Вызывает OPENSLES_RETURN_ON_FAIL(Result)
292 Записывает в AudioStreamInfo.StreamState значение EAudioOutputStreamState::Open
294 Возвращает true
```

<a id="sym-1164086"></a>

## Audio::FMixerPlatformAndroid::CloseAudioStream

Source/Runtime/Android/AudioMixerAndroid/Private/AudioMixerPlatformAndroid.cpp, строка 297 · function

```
bool Audio::FMixerPlatformAndroid::CloseAudioStream()
```

AST · строки 297–315

```
299 Если (!bInitialized || (AudioStreamInfo.StreamState != EAudioOutputStreamState::Open && AudioStreamInfo.StreamState != EAudioOutputStreamState::Stopped))
301   Возвращает false
304 Объявляет — SLresult Result =(*SL_PlayerBufferQueue)->RegisterCallback(SL_PlayerBufferQueue, nullptr, nullptr);
306 Вызывает (*SL_PlayerObject)->Destroy(SL_PlayerObject)
308 Записывает в SL_PlayerObject значение nullptr
309 Записывает в SL_PlayerPlayInterface значение nullptr
310 Записывает в SL_PlayerBufferQueue значение nullptr
312 Записывает в AudioStreamInfo.StreamState значение EAudioOutputStreamState::Closed
314 Возвращает true
```

<a id="sym-1164087"></a>

## Audio::FMixerPlatformAndroid::StartAudioStream

Source/Runtime/Android/AudioMixerAndroid/Private/AudioMixerPlatformAndroid.cpp, строка 317 · function

```
bool Audio::FMixerPlatformAndroid::StartAudioStream()
```

AST · строки 317–326

```
319 Вызывает BeginGeneratingAudio()
322 Объявляет — SLresult Result = (*SL_PlayerPlayInterface)->SetPlayState(SL_PlayerPlayInterface, SL_PLAYSTATE_PLAYING);
323 Вызывает OPENSLES_CHECK_ON_FAIL(Result)
325 Возвращает true
```

<a id="sym-1164088"></a>

## Audio::FMixerPlatformAndroid::StopAudioStream

Source/Runtime/Android/AudioMixerAndroid/Private/AudioMixerPlatformAndroid.cpp, строка 328 · function

```
bool Audio::FMixerPlatformAndroid::StopAudioStream()
```

AST · строки 328–350

```
330 Если (!bInitialized || AudioStreamInfo.StreamState != EAudioOutputStreamState::Running)
332   Возвращает false
335 Если (AudioStreamInfo.StreamState != EAudioOutputStreamState::Stopped)
338   Объявляет — SLresult Result = (*SL_PlayerPlayInterface)->SetPlayState(SL_PlayerPlayInterface, SL_PLAYSTATE_STOPPED);
339   Вызывает OPENSLES_CHECK_ON_FAIL(Result)
341   Если (AudioStreamInfo.StreamState == EAudioOutputStreamState::Running)
343     Вызывает StopGeneratingAudio()
346   Вызывает check(AudioStreamInfo.StreamState == EAudioOutputStreamState::Stopped)
349 Возвращает true
```

<a id="sym-1164089"></a>

## Audio::FMixerPlatformAndroid::GetPlatformDeviceInfo

Source/Runtime/Android/AudioMixerAndroid/Private/AudioMixerPlatformAndroid.cpp, строка 352 · function

```
FAudioPlatformDeviceInfo Audio::FMixerPlatformAndroid::GetPlatformDeviceInfo() const
```

AST · строки 352–355

```
354 Возвращает AudioStreamInfo.DeviceInfo
```

<a id="sym-1164090"></a>

## Audio::FMixerPlatformAndroid::GetPlatformSettings

Source/Runtime/Android/AudioMixerAndroid/Private/AudioMixerPlatformAndroid.cpp, строка 357 · function

```
FAudioPlatformSettings Audio::FMixerPlatformAndroid::GetPlatformSettings() const
```

AST · строки 357–367

```
359 Ветка препроцессора — #if WITH_ENGINE
360   Объявляет — FAudioPlatformSettings PlatformSettings = FAudioPlatformSettings::GetPlatformSettings(FPlatformProperties::GetRuntimeSettingsClassName());
361   Ветка препроцессора — #else
362     Объявляет — FAudioPlatformSettings PlatformSettings = FAudioPlatformSettings();
365 Записывает в PlatformSettings.CallbackBufferFrameSize значение GetDeviceBufferSize(PlatformSettings.CallbackBufferFrameSize)
366 Возвращает PlatformSettings
```

<a id="sym-1164091"></a>

## Audio::FMixerPlatformAndroid::SuspendContext

Source/Runtime/Android/AudioMixerAndroid/Private/AudioMixerPlatformAndroid.cpp, строка 369 · function

```
void Audio::FMixerPlatformAndroid::SuspendContext()
```

AST · строки 369–383

```
371 Объявляет — FScopeLock ScopeLock(&SuspendedCriticalSection);
373 Если (!bSuspended)
375   Вызывает UE_LOGF(LogAudioMixerAndroid, Display, "Suspending android audio renderer")
378   Объявляет — SLresult result = (*SL_PlayerPlayInterface)->SetPlayState(SL_PlayerPlayInterface, SL_PLAYSTATE_PAUSED);
379   Вызывает check(SL_RESULT_SUCCESS == result)
381   Записывает в bSuspended значение true
```

<a id="sym-1164092"></a>

## Audio::FMixerPlatformAndroid::ResumeContext

Source/Runtime/Android/AudioMixerAndroid/Private/AudioMixerPlatformAndroid.cpp, строка 385 · function

```
void Audio::FMixerPlatformAndroid::ResumeContext()
```

AST · строки 385–399

```
387 Объявляет — FScopeLock ScopeLock(&SuspendedCriticalSection);
390 Если (bSuspended)
392   Вызывает UE_LOGF(LogAudioMixerAndroid, Display, "Resuming android audio renderer")
394   Объявляет — SLresult result = (*SL_PlayerPlayInterface)->SetPlayState(SL_PlayerPlayInterface, SL_PLAYSTATE_PLAYING);
395   Вызывает check(SL_RESULT_SUCCESS == result)
397   Записывает в bSuspended значение false
```

<a id="sym-1164093"></a>

## Audio::FMixerPlatformAndroid::SubmitBuffer

Source/Runtime/Android/AudioMixerAndroid/Private/AudioMixerPlatformAndroid.cpp, строка 401 · function

```
void Audio::FMixerPlatformAndroid::SubmitBuffer(const uint8 * Buffer)
```

AST с фрагментами · строки 401–417

```
403 Вызывает check(DeviceBuffer.Num() == NumSamplesPerDeviceCallback)
405 Объявляет — int32 PushResult = CircularOutputBuffer.Push((const int16*)Buffer, NumSamplesPerRenderCallback);
406 Вызывает check(PushResult == NumSamplesPerRenderCallback)
408 Цикл с условием — while (CircularOutputBuffer.Num() >= NumSamplesPerDeviceCallback)
410   Объявляет — int32 PopResult = CircularOutputBuffer.Pop(DeviceBuffer.GetData(), NumSamplesPerDeviceCallback);
411   Вызывает check(PopResult == NumSamplesPerDeviceCallback)
413   Объявляет — const auto BufferSize = NumSamplesPerDeviceCallback * sizeof(int16);
414   Объявляет — SLresult Result = (*SL_PlayerBufferQueue)->Enqueue(SL_PlayerBufferQueue, Buffer, BufferSize);
415   Вызывает OPENSLES_LOG_ON_FAIL(Result)
```

<a id="sym-1164094"></a>

## Audio::FMixerPlatformAndroid::GetDefaultDeviceName

Source/Runtime/Android/AudioMixerAndroid/Private/AudioMixerPlatformAndroid.cpp, строка 419 · function

```
FString Audio::FMixerPlatformAndroid::GetDefaultDeviceName()
```

Возвращает результат FString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 419–422

```
421 Возвращает FString()
```

<a id="sym-1164095"></a>

## Audio::FMixerPlatformAndroid::OpenSLBufferQueueCallback

Source/Runtime/Android/AudioMixerAndroid/Private/AudioMixerPlatformAndroid.cpp, строка 424 · function

```
void Audio::FMixerPlatformAndroid::OpenSLBufferQueueCallback(SLAndroidSimpleBufferQueueItf InQueueInterface,void * pContext)
```

AST · строки 424–431

```
426 Объявляет — FMixerPlatformAndroid* MixerPlatformAndroid = (FMixerPlatformAndroid*)pContext;
427 Если (MixerPlatformAndroid != nullptr)
429   Вызывает MixerPlatformAndroid->ReadNextBuffer()
```

<a id="sym-1164096"></a>

## Audio::FMixerPlatformAndroid::FMixerPlatformAndroid

Source/Runtime/Android/AudioMixerAndroid/Private/AudioMixerPlatformAndroid.h, строка 19 · prototype

```
Audio::FMixerPlatformAndroid::FMixerPlatformAndroid()
```

[Разбор связанной реализации](symbols-1165.md#sym-1164075)

<a id="sym-1164097"></a>

## Audio::FMixerPlatformAndroid::~FMixerPlatformAndroid

Source/Runtime/Android/AudioMixerAndroid/Private/AudioMixerPlatformAndroid.h, строка 20 · prototype

```
Audio::FMixerPlatformAndroid::~FMixerPlatformAndroid()
```

[Разбор связанной реализации](symbols-1165.md#sym-1164076)

<a id="sym-1164098"></a>

## Audio::FMixerPlatformAndroid::GetPlatformApi

Source/Runtime/Android/AudioMixerAndroid/Private/AudioMixerPlatformAndroid.h, строка 23 · function

```
FString Audio::FMixerPlatformAndroid::GetPlatformApi() const
```

Возвращает результат TEXT с аргументами "OpenSLES". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–23

```
23 Возвращает TEXT("OpenSLES")
```

<a id="sym-1164099"></a>

## Audio::FMixerPlatformAndroid::InitializeHardware

Source/Runtime/Android/AudioMixerAndroid/Private/AudioMixerPlatformAndroid.h, строка 24 · prototype

```
bool Audio::FMixerPlatformAndroid::InitializeHardware()
```

[Разбор связанной реализации](symbols-1165.md#sym-1164079)

<a id="sym-1164100"></a>

## Audio::FMixerPlatformAndroid::TeardownHardware

Source/Runtime/Android/AudioMixerAndroid/Private/AudioMixerPlatformAndroid.h, строка 25 · prototype

```
bool Audio::FMixerPlatformAndroid::TeardownHardware()
```

[Разбор связанной реализации](symbols-1165.md#sym-1164080)

<a id="sym-1164101"></a>

## Audio::FMixerPlatformAndroid::IsInitialized

Source/Runtime/Android/AudioMixerAndroid/Private/AudioMixerPlatformAndroid.h, строка 26 · prototype

```
bool Audio::FMixerPlatformAndroid::IsInitialized() const
```

[Разбор связанной реализации](symbols-1165.md#sym-1164081)

<a id="sym-1164102"></a>

## Audio::FMixerPlatformAndroid::GetNumOutputDevices

Source/Runtime/Android/AudioMixerAndroid/Private/AudioMixerPlatformAndroid.h, строка 27 · prototype

```
bool Audio::FMixerPlatformAndroid::GetNumOutputDevices(uint32 & OutNumOutputDevices)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164082)

<a id="sym-1164103"></a>

## Audio::FMixerPlatformAndroid::GetOutputDeviceInfo

Source/Runtime/Android/AudioMixerAndroid/Private/AudioMixerPlatformAndroid.h, строка 28 · prototype

```
bool Audio::FMixerPlatformAndroid::GetOutputDeviceInfo(const uint32 InDeviceIndex,FAudioPlatformDeviceInfo & OutInfo)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164083)

<a id="sym-1164104"></a>

## Audio::FMixerPlatformAndroid::GetDefaultOutputDeviceIndex

Source/Runtime/Android/AudioMixerAndroid/Private/AudioMixerPlatformAndroid.h, строка 29 · prototype

```
bool Audio::FMixerPlatformAndroid::GetDefaultOutputDeviceIndex(uint32 & OutDefaultDeviceIndex) const
```

[Разбор связанной реализации](symbols-1165.md#sym-1164084)

<a id="sym-1164105"></a>

## Audio::FMixerPlatformAndroid::OpenAudioStream

Source/Runtime/Android/AudioMixerAndroid/Private/AudioMixerPlatformAndroid.h, строка 30 · prototype

```
bool Audio::FMixerPlatformAndroid::OpenAudioStream(const FAudioMixerOpenStreamParams & Params)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164085)

<a id="sym-1164106"></a>

## Audio::FMixerPlatformAndroid::CloseAudioStream

Source/Runtime/Android/AudioMixerAndroid/Private/AudioMixerPlatformAndroid.h, строка 31 · prototype

```
bool Audio::FMixerPlatformAndroid::CloseAudioStream()
```

[Разбор связанной реализации](symbols-1165.md#sym-1164086)

<a id="sym-1164107"></a>

## Audio::FMixerPlatformAndroid::StartAudioStream

Source/Runtime/Android/AudioMixerAndroid/Private/AudioMixerPlatformAndroid.h, строка 32 · prototype

```
bool Audio::FMixerPlatformAndroid::StartAudioStream()
```

[Разбор связанной реализации](symbols-1165.md#sym-1164087)

<a id="sym-1164108"></a>

## Audio::FMixerPlatformAndroid::StopAudioStream

Source/Runtime/Android/AudioMixerAndroid/Private/AudioMixerPlatformAndroid.h, строка 33 · prototype

```
bool Audio::FMixerPlatformAndroid::StopAudioStream()
```

[Разбор связанной реализации](symbols-1165.md#sym-1164088)

<a id="sym-1164109"></a>

## Audio::FMixerPlatformAndroid::GetPlatformDeviceInfo

Source/Runtime/Android/AudioMixerAndroid/Private/AudioMixerPlatformAndroid.h, строка 34 · prototype

```
FAudioPlatformDeviceInfo Audio::FMixerPlatformAndroid::GetPlatformDeviceInfo() const
```

[Разбор связанной реализации](symbols-1165.md#sym-1164089)

<a id="sym-1164110"></a>

## Audio::FMixerPlatformAndroid::SubmitBuffer

Source/Runtime/Android/AudioMixerAndroid/Private/AudioMixerPlatformAndroid.h, строка 35 · prototype

```
void Audio::FMixerPlatformAndroid::SubmitBuffer(const uint8 * Buffer)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164093)

<a id="sym-1164111"></a>

## Audio::FMixerPlatformAndroid::GetDefaultDeviceName

Source/Runtime/Android/AudioMixerAndroid/Private/AudioMixerPlatformAndroid.h, строка 36 · prototype

```
FString Audio::FMixerPlatformAndroid::GetDefaultDeviceName()
```

[Разбор связанной реализации](symbols-1165.md#sym-1164094)

<a id="sym-1164112"></a>

## Audio::FMixerPlatformAndroid::GetPlatformSettings

Source/Runtime/Android/AudioMixerAndroid/Private/AudioMixerPlatformAndroid.h, строка 37 · prototype

```
FAudioPlatformSettings Audio::FMixerPlatformAndroid::GetPlatformSettings() const
```

[Разбор связанной реализации](symbols-1165.md#sym-1164090)

<a id="sym-1164113"></a>

## Audio::FMixerPlatformAndroid::SuspendContext

Source/Runtime/Android/AudioMixerAndroid/Private/AudioMixerPlatformAndroid.h, строка 38 · prototype

```
void Audio::FMixerPlatformAndroid::SuspendContext()
```

[Разбор связанной реализации](symbols-1165.md#sym-1164091)

<a id="sym-1164114"></a>

## Audio::FMixerPlatformAndroid::ResumeContext

Source/Runtime/Android/AudioMixerAndroid/Private/AudioMixerPlatformAndroid.h, строка 39 · prototype

```
void Audio::FMixerPlatformAndroid::ResumeContext()
```

[Разбор связанной реализации](symbols-1165.md#sym-1164092)

<a id="sym-1164115"></a>

## Audio::FMixerPlatformAndroid::GetErrorString

Source/Runtime/Android/AudioMixerAndroid/Private/AudioMixerPlatformAndroid.h, строка 44 · prototype

```
const TCHAR * Audio::FMixerPlatformAndroid::GetErrorString(SLresult Result)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164077)

<a id="sym-1164116"></a>

## Audio::FMixerPlatformAndroid::GetDeviceBufferSize

Source/Runtime/Android/AudioMixerAndroid/Private/AudioMixerPlatformAndroid.h, строка 46 · prototype

```
int32 Audio::FMixerPlatformAndroid::GetDeviceBufferSize(int32 RenderCallbackSize) const
```

[Разбор связанной реализации](symbols-1165.md#sym-1164078)

<a id="sym-1164117"></a>

## Audio::FMixerPlatformAndroid::OpenSLBufferQueueCallback

Source/Runtime/Android/AudioMixerAndroid/Private/AudioMixerPlatformAndroid.h, строка 71 · prototype

```
void Audio::FMixerPlatformAndroid::OpenSLBufferQueueCallback(SLAndroidSimpleBufferQueueItf InQueueInterface,void * pContext)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164095)

<a id="sym-1164118"></a>

## FAnimCustomInstanceHelper::ShouldCreateCustomInstancePlayer

Source/Runtime/AnimGraphRuntime/Private/AnimCustomInstanceHelper.cpp, строка 13 · function

```
bool FAnimCustomInstanceHelper::ShouldCreateCustomInstancePlayer(const USkeletalMeshComponent * SkeletalMeshComponent)
```

AST · строки 13–23

```
15 Объявляет — const USkeletalMesh* SkeletalMesh = SkeletalMeshComponent->GetSkeletalMeshAsset();
16 Объявляет — const USkeleton* Skeleton = SkeletalMesh ? SkeletalMesh->GetSkeleton() : nullptr;
19 Объявляет — UAnimInstance* AnimInstance = SkeletalMeshComponent->GetAnimInstance();
21 Возвращает (AnimInstance == nullptr || SkeletalMeshComponent->GetAnimationMode() != EAnimationMode::AnimationBlueprint || AnimInstance->GetClass() != SkeletalMeshComponent->AnimClass || !Skeleton || !AnimInstance->CurrentSkeleton)
```

<a id="sym-1164119"></a>

## UAnimExecutionContextLibrary::GetAnimInstance

Source/Runtime/AnimGraphRuntime/Private/AnimExecutionContextLibrary.cpp, строка 12 · function

```
UAnimInstance * UAnimExecutionContextLibrary::GetAnimInstance(const FAnimExecutionContext & Context)
```

AST · строки 12–15

```
14 Возвращает CastChecked<UAnimInstance>(Context.GetBaseContext()->GetAnimInstanceObject())
```

<a id="sym-1164120"></a>

## UAnimExecutionContextLibrary::GetAnimNodeReference

Source/Runtime/AnimGraphRuntime/Private/AnimExecutionContextLibrary.cpp, строка 17 · function

```
FAnimNodeReference UAnimExecutionContextLibrary::GetAnimNodeReference(UAnimInstance * Instance,int32 Index)
```

AST · строки 17–25

```
19 Объявляет — IAnimClassInterface* AnimClassInterface = IAnimClassInterface::GetFromClass(Instance->GetClass());
20 Объявляет — const TArray<FStructProperty*>& AnimNodeProperties = AnimClassInterface->GetAnimNodeProperties();
23 Объявляет — int32 ReverseIndex = AnimNodeProperties.Num() - 1 - Index;
24 Возвращает FAnimNodeReference(Instance, ReverseIndex)
```

<a id="sym-1164121"></a>

## UAnimExecutionContextLibrary::ConvertToInitializationContext

Source/Runtime/AnimGraphRuntime/Private/AnimExecutionContextLibrary.cpp, строка 27 · function

```
FAnimInitializationContext UAnimExecutionContextLibrary::ConvertToInitializationContext(const FAnimExecutionContext & Context,EAnimExecutionContextConversionResult & Result)
```

AST · строки 27–30

```
29 Возвращает FAnimExecutionContext::ConvertToType<FAnimInitializationContext>(Context, Result)
```

<a id="sym-1164122"></a>

## UAnimExecutionContextLibrary::ConvertToUpdateContext

Source/Runtime/AnimGraphRuntime/Private/AnimExecutionContextLibrary.cpp, строка 32 · function

```
FAnimUpdateContext UAnimExecutionContextLibrary::ConvertToUpdateContext(const FAnimExecutionContext & Context,EAnimExecutionContextConversionResult & Result)
```

AST · строки 32–35

```
34 Возвращает FAnimExecutionContext::ConvertToType<FAnimUpdateContext>(Context, Result)
```

<a id="sym-1164123"></a>

## UAnimExecutionContextLibrary::GetDeltaTime

Source/Runtime/AnimGraphRuntime/Private/AnimExecutionContextLibrary.cpp, строка 37 · function

```
float UAnimExecutionContextLibrary::GetDeltaTime(const FAnimUpdateContext & UpdateContext)
```

AST · строки 37–45

```
39 Если (FAnimationUpdateContext* Context = UpdateContext.GetContext())
41   Возвращает Context->GetDeltaTime()
44 Возвращает 0.0f
```

<a id="sym-1164124"></a>

## UAnimExecutionContextLibrary::GetCurrentWeight

Source/Runtime/AnimGraphRuntime/Private/AnimExecutionContextLibrary.cpp, строка 47 · function

```
float UAnimExecutionContextLibrary::GetCurrentWeight(const FAnimUpdateContext & UpdateContext)
```

AST · строки 47–55

```
49 Если (FAnimationUpdateContext* Context = UpdateContext.GetContext())
51   Возвращает Context->GetFinalBlendWeight()
54 Возвращает 0.0f
```

<a id="sym-1164125"></a>

## UAnimExecutionContextLibrary::IsActive

Source/Runtime/AnimGraphRuntime/Private/AnimExecutionContextLibrary.cpp, строка 57 · function

```
bool UAnimExecutionContextLibrary::IsActive(const FAnimExecutionContext & Context)
```

AST · строки 57–62

```
59 Объявляет — FAnimationBaseContext* BaseContext = Context.GetBaseContext();
60 Вызывает check(BaseContext)
61 Возвращает BaseContext->IsActive()
```

<a id="sym-1164126"></a>

## UAnimExecutionContextLibrary::ConvertToPoseContext

Source/Runtime/AnimGraphRuntime/Private/AnimExecutionContextLibrary.cpp, строка 64 · function

```
FAnimPoseContext UAnimExecutionContextLibrary::ConvertToPoseContext(const FAnimExecutionContext & Context,EAnimExecutionContextConversionResult & Result)
```

AST · строки 64–67

```
66 Возвращает FAnimExecutionContext::ConvertToType<FAnimPoseContext>(Context, Result)
```

<a id="sym-1164127"></a>

## UAnimExecutionContextLibrary::ConvertToComponentSpacePoseContext

Source/Runtime/AnimGraphRuntime/Private/AnimExecutionContextLibrary.cpp, строка 69 · function

```
FAnimComponentSpacePoseContext UAnimExecutionContextLibrary::ConvertToComponentSpacePoseContext(const FAnimExecutionContext & Context,EAnimExecutionContextConversionResult & Result)
```

AST · строки 69–72

```
71 Возвращает FAnimExecutionContext::ConvertToType<FAnimComponentSpacePoseContext>(Context, Result)
```

<a id="sym-1164128"></a>

## FAnimGraphRuntimeModule::StartupModule

Source/Runtime/AnimGraphRuntime/Private/AnimGraphRuntimeModule.cpp, строка 19 · function

```
void FAnimGraphRuntimeModule::StartupModule()
```

AST · строки 19–21

```
20 Пустое тело функции.
```

<a id="sym-1164129"></a>

## FAnimGraphRuntimeModule::ShutdownModule

Source/Runtime/AnimGraphRuntime/Private/AnimGraphRuntimeModule.cpp, строка 23 · function

```
void FAnimGraphRuntimeModule::ShutdownModule()
```

AST · строки 23–25

```
24 Пустое тело функции.
```

<a id="sym-1164130"></a>

## __anona348393e0102

Source/Runtime/AnimGraphRuntime/Private/AnimGraphRuntimeModule.cpp, строка 32 · function

```
__anona348393e0102()
```

Лямбда AST · строки 32–96

```
31 Захват лямбды — []
33 Вызывает UE_LOGF(LogAnimation, Display, "--- BEGIN audit all loaded anim graphs ---")
34 Вызывает UE_LOGF(LogAnimation, Display, "NodeType, Size (B), Count, TotalSize (B)")
36 Объявляет — TMap<UScriptStruct*, uint64> PerNodeTypeCounts;
37 Объявляет — TSet<UAnimBlueprintGeneratedClass*> Classes;
39 Объявляет — int32 NumAnimInstances = 0;
41 Цикл — for(TObjectIterator<UAnimInstance> It; It; ++It)
43   Операция — NumAnimInstances++
45   Объявляет — UAnimInstance* AnimInstance = *It;
46   Если (UAnimBlueprintGeneratedClass* Class = Cast<UAnimBlueprintGeneratedClass>(AnimInstance->GetClass()))
48     Вызывает Classes.Add(Class)
50     Перебор — for(FStructProperty* NodeStructProperty : Class->AnimNodeProperties)
52       Если (uint64* CountPtr = PerNodeTypeCounts.Find(NodeStructProperty->Struct))
54         Операция — (*CountPtr)++
56       Иначе
58         Вызывает PerNodeTypeCounts.Add(NodeStructProperty->Struct, 1)
65 Объявляет — uint64 TotalAnimGraphMemory = 0;
67 Объявляет — TArray<TPair<UScriptStruct*, uint64>> SortedPerNodeTypeCounts;
68 Вызывает SortedPerNodeTypeCounts.Reserve(PerNodeTypeCounts.Num())
69 Перебор — for(const TPair<UScriptStruct*, uint64> NodeTypeCountPair : PerNodeTypeCounts)
71   Вызывает SortedPerNodeTypeCounts.Add(NodeTypeCountPair)
73 Вызывает Algo::Sort(SortedPerNodeTypeCounts, [](const TPair<UScriptStruct*, uint64>& InEntry0, const TPair<UScriptStruct*, uint64>& InEntry1) { const UScriptStruct* NodeStruct0 = InEntry0.Key; const UScriptStruct* NodeStruct1 = InEntry1.Key; return NodeStruct0->GetName() < NodeStruct1->GetName(); })
80 Перебор — for(const TPair<UScriptStruct*, uint64> NodeTypeCountPair : SortedPerNodeTypeCounts)
82   Объявляет — const UScriptStruct* NodeStruct = NodeTypeCountPair.Key;
83   Объявляет — const uint64 Count = NodeTypeCountPair.Value;
84   Объявляет — const uint64 Size = NodeStruct->GetStructureSize();
86   Обновляет TotalAnimGraphMemory операцией += с Count * Size
88   Вызывает UE_LOGF(LogAnimation, Display, "%ls, %llu, %llu, %llu", *NodeStruct->GetName(), Size, Count, Size * Count)
91 Вызывает UE_LOGF(LogAnimation, Display, "Total anim graph mem, %llu Bytes, (%llu KB)", TotalAnimGraphMemory, TotalAnimGraphMemory / 1024ull)
92 Вызывает UE_LOGF(LogAnimation, Display, "UAnimInstance count, %d", NumAnimInstances)
93 Вызывает UE_LOGF(LogAnimation, Display, "Unique UAnimInstance classes, %d", Classes.Num())
95 Вызывает UE_LOGF(LogAnimation, Display, "--- END audit all loaded anim graphs ---")
```

<a id="sym-1164131"></a>

## __anona348393e0102::__anona348393e0202

Source/Runtime/AnimGraphRuntime/Private/AnimGraphRuntimeModule.cpp, строка 74 · function

```
__anona348393e0102::__anona348393e0202(const TPair<UScriptStruct*, uint64>& InEntry0, const TPair<UScriptStruct*, uint64>& InEntry1)
```

Лямбда AST · строки 74–78

```
73 Захват лямбды — []
75 Объявляет — const UScriptStruct* NodeStruct0 = InEntry0.Key;
76 Объявляет — const UScriptStruct* NodeStruct1 = InEntry1.Key;
77 Возвращает NodeStruct0->GetName() < NodeStruct1->GetName()
```

<a id="sym-1164132"></a>

## IMPLEMENT_MODULE

Source/Runtime/AnimGraphRuntime/Private/AnimGraphRuntimeModule.cpp, строка 101 · prototype

```
IMPLEMENT_MODULE(FAnimGraphRuntimeModule,AnimGraphRuntime)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1164133"></a>

## UE_TRACE_EVENT_BEGIN

Source/Runtime/AnimGraphRuntime/Private/AnimGraphRuntimeTrace.cpp, строка 14 · function

```
UE_TRACE_EVENT_BEGIN(Animation,BlendSpacePlayer)
```

Границы Ctags · строки 14–54

```
29 Объявляет — bool bEventEnabled = UE_TRACE_CHANNELEXPR_IS_ENABLED(AnimationChannel);
30 Если (!bEventEnabled)
32   Завершает вызов без значения
35 Вызывает check(InContext.AnimInstanceProxy)
37 Вызывает TRACE_OBJECT(InContext.AnimInstanceProxy->GetAnimInstanceObject())
38 Вызывает TRACE_OBJECT(InNode.GetBlendSpace())
40 Объявляет — FVector SampleCoordinates = InNode.GetPosition();
41 Объявляет — FVector FilteredPosition = InNode.GetFilteredPosition();
43 Операция — UE_TRACE_LOG(Animation, BlendSpacePlayer, AnimationChannel) << BlendSpacePlayer.Cycle(FPlatformTime::Cycles64()) << BlendSpacePlayer.AnimInstanceId(FObjectTrace::GetObjectId(InContext.AnimInstanceProxy->GetAnimInstanceObject())) << BlendSpacePlayer.BlendSpaceId(FObjectTrace::GetObjectId(InNode.GetBlendSpace())) << BlendSpacePlayer.NodeId(InContext.GetCurrentNodeId()) << BlendSpacePlayer.PositionX(static_cast<float>(SampleCoordinates.X)) << BlendSpacePlayer.PositionY(static_cast<float>(SampleCoordinates.Y)) << BlendSpacePlayer.PositionZ(static_cast<float>(SampleCoordinates.Z)) << BlendSpacePlayer.FilteredPositionX(static_cast<float>(FilteredPosition.X)) << BlendSpacePlayer.FilteredPositionY(static_cast<float>(FilteredPosition.Y)) << BlendSpacePlayer.FilteredPositionZ(static_cast<float>(FilteredPosition.Z))
```

<a id="sym-1164134"></a>

## FAnimGraphRuntimeTrace::OutputBlendSpacePlayerValues

Source/Runtime/AnimGraphRuntime/Private/AnimGraphRuntimeTrace.cpp, строка 56 · function

```
void FAnimGraphRuntimeTrace::OutputBlendSpacePlayerValues(const FAnimationBaseContext & InContext,int32 InNodeId,const UBlendSpace * InBlendSpace,FVector InPosition,FVector InFilteredPosition)
```

AST · строки 56–84

```
63 Если (!UE_TRACE_CHANNELEXPR_IS_ENABLED(AnimationChannel))
65   Завершает вызов без значения
68 Вызывает check(InContext.AnimInstanceProxy)
70 Вызывает TRACE_OBJECT(InContext.AnimInstanceProxy->GetAnimInstanceObject())
71 Вызывает TRACE_OBJECT(InBlendSpace)
73 Операция — UE_TRACE_LOG(Animation, BlendSpacePlayer, AnimationChannel) << BlendSpacePlayer.Cycle(FPlatformTime::Cycles64()) << BlendSpacePlayer.AnimInstanceId(FObjectTrace::GetObjectId(InContext.AnimInstanceProxy->GetAnimInstanceObject())) << BlendSpacePlayer.BlendSpaceId(FObjectTrace::GetObjectId(InBlendSpace)) << BlendSpacePlayer.NodeId(InNodeId) << BlendSpacePlayer.PositionX(static_cast<float>(InPosition.X)) << BlendSpacePlayer.PositionY(static_cast<float>(InPosition.Y)) << BlendSpacePlayer.PositionZ(static_cast<float>(InPosition.Z)) << BlendSpacePlayer.FilteredPositionX(static_cast<float>(InFilteredPosition.X)) << BlendSpacePlayer.FilteredPositionY(static_cast<float>(InFilteredPosition.Y)) << BlendSpacePlayer.FilteredPositionZ(static_cast<float>(InFilteredPosition.Z))
```

<a id="sym-1164135"></a>

## FAnimGraphRuntimeTrace::OutputBlendSpace

Source/Runtime/AnimGraphRuntime/Private/AnimGraphRuntimeTrace.cpp, строка 86 · function

```
void FAnimGraphRuntimeTrace::OutputBlendSpace(const FAnimationBaseContext & InContext,const FAnimNode_BlendSpaceGraphBase & InNode)
```

AST · строки 86–113

```
88 Объявляет — bool bEventEnabled = UE_TRACE_CHANNELEXPR_IS_ENABLED(AnimationChannel);
89 Если (!bEventEnabled)
91   Завершает вызов без значения
94 Вызывает check(InContext.AnimInstanceProxy)
96 Вызывает TRACE_OBJECT(InContext.AnimInstanceProxy->GetAnimInstanceObject())
97 Вызывает TRACE_OBJECT(InNode.GetBlendSpace())
99 Объявляет — FVector Coordinates = InNode.GetPosition();
100 Объявляет — FVector FilteredCoordinates = InNode.GetFilteredPosition();
102 Операция — UE_TRACE_LOG(Animation, BlendSpacePlayer, AnimationChannel) << BlendSpacePlayer.Cycle(FPlatformTime::Cycles64()) << BlendSpacePlayer.AnimInstanceId(FObjectTrace::GetObjectId(InContext.AnimInstanceProxy->GetAnimInstanceObject())) << BlendSpacePlayer.BlendSpaceId(FObjectTrace::GetObjectId(InNode.GetBlendSpace())) << BlendSpacePlayer.NodeId(InContext.GetCurrentNodeId()) << BlendSpacePlayer.PositionX(static_cast<float>(Coordinates.X)) << BlendSpacePlayer.PositionY(static_cast<float>(Coordinates.Y)) << BlendSpacePlayer.PositionZ(static_cast<float>(Coordinates.Z)) << BlendSpacePlayer.FilteredPositionX(static_cast<float>(FilteredCoordinates.X)) << BlendSpacePlayer.FilteredPositionY(static_cast<float>(FilteredCoordinates.Y)) << BlendSpacePlayer.FilteredPositionZ(static_cast<float>(FilteredCoordinates.Z))
```

<a id="sym-1164136"></a>

## FAnimNode_AimOffsetLookAt::Initialize_AnyThread

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_AimOffsetLookAt.cpp, строка 23 · function

```
void FAnimNode_AimOffsetLookAt::Initialize_AnyThread(const FAnimationInitializeContext & Context)
```

AST с фрагментами · строки 23–28

```
25 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(Initialize_AnyThread)
26 Вызывает FAnimNode_BlendSpacePlayer::Initialize_AnyThread(Context)
27 Вызывает BasePose.Initialize(Context)
```

<a id="sym-1164137"></a>

## FAnimNode_AimOffsetLookAt::OnInitializeAnimInstance

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_AimOffsetLookAt.cpp, строка 30 · function

```
void FAnimNode_AimOffsetLookAt::OnInitializeAnimInstance(const FAnimInstanceProxy * InProxy,const UAnimInstance * InAnimInstance)
```

AST · строки 30–62

```
32 Вызывает FAnimNode_BlendSpacePlayer::OnInitializeAnimInstance(InProxy, InAnimInstance)
34 Записывает в SocketBoneReference.BoneName значение NAME_None
35 Если (USkeletalMeshComponent* SkelMeshComp = InAnimInstance->GetSkelMeshComponent())
37   Если (USkeletalMesh* SkelMesh = SkelMeshComp->GetSkeletalMeshAsset())
39     Если (const USkeletalMeshSocket* Socket = SkelMesh->FindSocket(SourceSocketName))
41       Записывает в SocketLocalTransform значение Socket->GetSocketLocalTransform()
42       Записывает в SocketBoneReference.BoneName значение Socket->BoneName
44     Иначе
44       Если (SkelMeshComp->GetBoneIndex(SourceSocketName) != INDEX_NONE)
46         Вызывает SocketLocalTransform.SetIdentity()
47         Записывает в SocketBoneReference.BoneName значение SourceSocketName
50     Если (const USkeletalMeshSocket* Socket = SkelMesh->FindSocket(PivotSocketName))
52       Записывает в PivotSocketLocalTransform значение Socket->GetSocketLocalTransform()
53       Записывает в PivotSocketBoneReference.BoneName значение Socket->BoneName
55     Иначе
55       Если (SkelMeshComp->GetBoneIndex(PivotSocketName) != INDEX_NONE)
57         Вызывает PivotSocketLocalTransform.SetIdentity()
58         Записывает в PivotSocketBoneReference.BoneName значение PivotSocketName
```

<a id="sym-1164138"></a>

## FAnimNode_AimOffsetLookAt::UpdateAssetPlayer

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_AimOffsetLookAt.cpp, строка 64 · function

```
void FAnimNode_AimOffsetLookAt::UpdateAssetPlayer(const FAnimationUpdateContext & Context)
```

AST · строки 64–75

```
66 Записывает в bIsLODEnabled значение IsLODEnabled(Context.AnimInstanceProxy)
67 Если (bIsLODEnabled)
69   Вызывает FAnimNode_BlendSpacePlayer::UpdateAssetPlayer(Context)
72 Вызывает BasePose.Update(Context)
74 Вызывает TRACE_ANIM_NODE_VALUE(Context, TEXT("Playback Time"), InternalTimeAccumulator)
```

<a id="sym-1164139"></a>

## FAnimNode_AimOffsetLookAt::CacheBones_AnyThread

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_AimOffsetLookAt.cpp, строка 77 · function

```
void FAnimNode_AimOffsetLookAt::CacheBones_AnyThread(const FAnimationCacheBonesContext & Context)
```

AST с фрагментами · строки 77–85

```
79 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(CacheBones_AnyThread)
80 Вызывает FAnimNode_BlendSpacePlayer::CacheBones_AnyThread(Context)
81 Вызывает BasePose.CacheBones(Context)
83 Вызывает SocketBoneReference.Initialize(Context.AnimInstanceProxy->GetRequiredBones())
84 Вызывает PivotSocketBoneReference.Initialize(Context.AnimInstanceProxy->GetRequiredBones())
```

<a id="sym-1164140"></a>

## FAnimNode_AimOffsetLookAt::Evaluate_AnyThread

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_AimOffsetLookAt.cpp, строка 87 · function

```
void FAnimNode_AimOffsetLookAt::Evaluate_AnyThread(FPoseContext & Context)
```

AST · строки 87–110

```
89 Вызывает ANIM_MT_SCOPE_CYCLE_COUNTER_VERBOSE(AimOffsetLookAt, !IsInGameThread())
92 Вызывает BasePose.Evaluate(Context)
94 Если (bIsLODEnabled && FAnimWeight::IsRelevant(Alpha) && (CVarAimOffsetLookAtEnable.GetValueOnAnyThread() == 1))
96   Вызывает UpdateFromLookAtTarget(Context)
99   Объявляет — FPoseContext MeshSpaceRotationAdditivePoseContext(Context);
100   Вызывает FAnimNode_BlendSpacePlayer::Evaluate_AnyThread(MeshSpaceRotationAdditivePoseContext)
103   Объявляет — FAnimationPoseData BaseAnimationPoseData(Context);
104   Объявляет — const FAnimationPoseData AdditiveAnimationPoseData(MeshSpaceRotationAdditivePoseContext);
105   Вызывает FAnimationRuntime::AccumulateMeshSpaceRotationAdditiveToLocalPose(BaseAnimationPoseData, AdditiveAnimationPoseData, Alpha)
108   Вызывает Context.Pose.NormalizeRotations()
```

<a id="sym-1164141"></a>

## FAnimNode_AimOffsetLookAt::UpdateFromLookAtTarget

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_AimOffsetLookAt.cpp, строка 112 · function

```
void FAnimNode_AimOffsetLookAt::UpdateFromLookAtTarget(FPoseContext & LocalPoseContext)
```

AST · строки 112–183

```
114 Объявляет — UBlendSpace* CurrentBlendSpace = GetBlendSpace();
116 Объявляет — const FBoneContainer& RequiredBones = LocalPoseContext.Pose.GetBoneContainer();
117 Если (CurrentBlendSpace && SocketBoneReference.IsValidToEvaluate(RequiredBones))
119   Объявляет — FCSPose<FCompactPose> GlobalPose;
120   Вызывает GlobalPose.InitPose(LocalPoseContext.Pose)
122   Объявляет — const FCompactPoseBoneIndex SocketBoneIndex = SocketBoneReference.GetCompactPoseIndex(RequiredBones);
123   Объявляет — const FTransform BoneTransform = GlobalPose.GetComponentSpaceTransform(SocketBoneIndex);
125   Объявляет — FTransform SourceComponentTransform = SocketLocalTransform * BoneTransform;
126   Если (PivotSocketBoneReference.IsValidToEvaluate(RequiredBones))
128     Объявляет — const FCompactPoseBoneIndex PivotSocketBoneIndex = PivotSocketBoneReference.GetCompactPoseIndex(RequiredBones);
129     Объявляет — const FTransform PivotBoneComponentTransform = PivotSocketLocalTransform * GlobalPose.GetComponentSpaceTransform(PivotSocketBoneIndex);
131     Вызывает SourceComponentTransform.SetTranslation(PivotBoneComponentTransform.GetTranslation())
134   Объявляет — FAnimInstanceProxy* AnimProxy = LocalPoseContext.AnimInstanceProxy;
135   Вызывает check(AnimProxy)
136   Объявляет — const FTransform SourceWorldTransform = SourceComponentTransform * AnimProxy->GetComponentTransform();
137   Объявляет — const FTransform ActorTransform = AnimProxy->GetActorTransform();
140   Объявляет — const FTransform TargetWorldTransform(LookAtLocation);
142   Объявляет — const FVector DirectionToTarget = ActorTransform.InverseTransformVectorNoScale(TargetWorldTransform.GetLocation() - SourceWorldTransform.GetLocation()).GetSafeNormal();
143   Объявляет — const FVector CurrentDirection = ActorTransform.InverseTransformVectorNoScale(SourceWorldTransform.TransformVector(SocketAxis).GetSafeNormal());
145   Объявляет — const FVector AxisX = FVector::ForwardVector;
146   Объявляет — const FVector AxisY = FVector::RightVector;
147   Объявляет — const FVector AxisZ = FVector::UpVector;
149   Объявляет — const FVector2D CurrentCoords = FMath::GetAzimuthAndElevation(CurrentDirection, AxisX, AxisY, AxisZ);
150   Объявляет — const FVector2D TargetCoords = FMath::GetAzimuthAndElevation(DirectionToTarget, AxisX, AxisY, AxisZ);
151   Записывает в CurrentBlendInput.X значение FRotator::NormalizeAxis(FMath::RadiansToDegrees(TargetCoords.X - CurrentCoords.X))
152   Записывает в CurrentBlendInput.Y значение FRotator::NormalizeAxis(FMath::RadiansToDegrees(TargetCoords.Y - CurrentCoords.Y))
154   Ветка препроцессора — #if ENABLE_DRAW_DEBUG
155     Если (CVarAimOffsetLookAtDebug.GetValueOnAnyThread() == 1)
157       Вызывает AnimProxy->AnimDrawDebugLine(SourceWorldTransform.GetLocation(), TargetWorldTransform.GetLocation(), FColor::Green)
158       Вызывает AnimProxy->AnimDrawDebugLine(SourceWorldTransform.GetLocation(), SourceWorldTransform.GetLocation() + SourceWorldTransform.TransformVector(SocketAxis).GetSafeNormal() * (TargetWorldTransform.GetLocation() - SourceWorldTransform.GetLocation()).Size(), FColor::Red)
159       Вызывает AnimProxy->AnimDrawDebugCoordinateSystem(ActorTransform.GetLocation(), ActorTransform.GetRotation().Rotator(), 100.f)
161       Объявляет — FString DebugString = FString::Printf(TEXT("Socket (X:%f, Y:%f), Target (X:%f, Y:%f), Result (X:%f, Y:%f)") , FMath::RadiansToDegrees(CurrentCoords.X) , FMath::RadiansToDegrees(CurrentCoords.Y) , FMath::RadiansToDegrees(TargetCoords.X) , FMath::RadiansToDegrees(TargetCoords.Y) , CurrentBlendInput.X , CurrentBlendInput.Y);
168       Вызывает AnimProxy->AnimDrawDebugOnScreenMessage(DebugString, FColor::Red)
174 Если (CurrentBlendSpace)
176   Объявляет — const FVector BlendSpacePosition(CurrentBlendInput.X, CurrentBlendInput.Y, 0.f);
177   Объявляет — const FVector FilteredBlendInput = CurrentBlendSpace->FilterInput( &BlendFilter, BlendSpacePosition, DeltaTimeRecord.Delta);
180   Вызывает CurrentBlendSpace->UpdateBlendSamples( FilteredBlendInput, DeltaTimeRecord.Delta, BlendSampleDataCache, CachedTriangulationIndex)
```

<a id="sym-1164142"></a>

## FAnimNode_AimOffsetLookAt::GatherDebugData

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_AimOffsetLookAt.cpp, строка 185 · function

```
void FAnimNode_AimOffsetLookAt::GatherDebugData(FNodeDebugData & DebugData)
```

AST с фрагментами · строки 185–194

```
187 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(GatherDebugData)
188 Объявляет — FString DebugLine = DebugData.GetNodeName(this);
190 Обновляет DebugLine операцией += с FString::Printf(TEXT("(Play Time: %.3f)"), InternalTimeAccumulator)
191 Вызывает DebugData.AddDebugItem(DebugLine)
193 Вызывает BasePose.GatherDebugData(DebugData)
```

<a id="sym-1164143"></a>

## FAnimNode_AimOffsetLookAt::GetPosition

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_AimOffsetLookAt.cpp, строка 196 · function

```
FVector FAnimNode_AimOffsetLookAt::GetPosition() const
```

AST · строки 196–200

```
199 Возвращает CurrentBlendInput
```

<a id="sym-1164144"></a>

## FAnimNode_AimOffsetLookAt::FAnimNode_AimOffsetLookAt

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_AimOffsetLookAt.cpp, строка 202 · function

```
FAnimNode_AimOffsetLookAt::FAnimNode_AimOffsetLookAt()
```

AST · строки 202–214

```
203 Инициализирует — : SocketLocalTransform(FTransform::Identity) , PivotSocketLocalTransform(FTransform::Identity) , LODThreshold(INDEX_NONE) , SourceSocketName(NAME_None) , PivotSocketName(NAME_None) , LookAtLocation(ForceInitToZero) , SocketAxis(1.0f, 0.0f, 0.0f) , Alpha(1.f) , CurrentBlendInput(FVector::ZeroVector) , bIsLODEnabled(false)
213 Пустое тело функции.
```

<a id="sym-1164145"></a>

## FAnimNode_ApplyAdditive::Initialize_AnyThread

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_ApplyAdditive.cpp, строка 15 · function

```
void FAnimNode_ApplyAdditive::Initialize_AnyThread(const FAnimationInitializeContext & Context)
```

AST с фрагментами · строки 15–25

```
17 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(Initialize_AnyThread)
18 Вызывает FAnimNode_Base::Initialize_AnyThread(Context)
20 Вызывает Base.Initialize(Context)
21 Вызывает Additive.Initialize(Context)
23 Вызывает AlphaBoolBlend.Reinitialize()
24 Вызывает AlphaScaleBiasClamp.Reinitialize()
```

<a id="sym-1164146"></a>

## FAnimNode_ApplyAdditive::CacheBones_AnyThread

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_ApplyAdditive.cpp, строка 27 · function

```
void FAnimNode_ApplyAdditive::CacheBones_AnyThread(const FAnimationCacheBonesContext & Context)
```

AST с фрагментами · строки 27–32

```
29 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(CacheBones_AnyThread) Base.CacheBones(Context)
31 Вызывает Additive.CacheBones(Context)
```

<a id="sym-1164147"></a>

## FAnimNode_ApplyAdditive::Update_AnyThread

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_ApplyAdditive.cpp, строка 34 · function

```
void FAnimNode_ApplyAdditive::Update_AnyThread(const FAnimationUpdateContext & Context)
```

AST с фрагментами · строки 34–69

```
36 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(Update_AnyThread) Base.Update(Context)
39 Записывает в ActualAlpha значение 0.f
40 Если (IsLODEnabled(Context.AnimInstanceProxy))
44   Вызывает GetEvaluateGraphExposedInputs().Execute(Context)
46   Выбор ветви — switch (AlphaInputType)
48     Ветка EAnimAlphaInputType::Float
49       Записывает в ActualAlpha значение AlphaScaleBias.ApplyTo(AlphaScaleBiasClamp.ApplyTo(Alpha, Context.GetDeltaTime()))
50       Выходит из ближайшего цикла или switch — break;
51     Ветка EAnimAlphaInputType::Bool
52       Записывает в ActualAlpha значение AlphaBoolBlend.ApplyTo(bAlphaBoolEnabled, Context.GetDeltaTime())
53       Выходит из ближайшего цикла или switch — break;
54     Ветка EAnimAlphaInputType::Curve
55       Если (UAnimInstance* AnimInstance = Cast<UAnimInstance>(Context.AnimInstanceProxy->GetAnimInstanceObject()))
57         Записывает в ActualAlpha значение AlphaScaleBiasClamp.ApplyTo(AnimInstance->GetCurveValue(AlphaCurveName), Context.GetDeltaTime())
59       Выходит из ближайшего цикла или switch — break;
60   Операция — ;
62   Если (FAnimWeight::IsRelevant(ActualAlpha))
64     Вызывает Additive.Update(Context.FractionalWeight(ActualAlpha))
68 Вызывает TRACE_ANIM_NODE_VALUE(Context, TEXT("Alpha"), ActualAlpha)
```

<a id="sym-1164148"></a>

## FAnimNode_ApplyAdditive::Evaluate_AnyThread

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_ApplyAdditive.cpp, строка 71 · function

```
void FAnimNode_ApplyAdditive::Evaluate_AnyThread(FPoseContext & Output)
```

AST с фрагментами · строки 71–95

```
73 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(Evaluate_AnyThread)
74 Вызывает ANIM_MT_SCOPE_CYCLE_COUNTER_VERBOSE(ApplyAdditive, !IsInGameThread())
77 Если (FAnimWeight::IsRelevant(ActualAlpha))
79   Объявляет — const bool bExpectsAdditivePose = true;
80   Объявляет — FPoseContext AdditiveEvalContext(Output, bExpectsAdditivePose);
82   Вызывает Base.Evaluate(Output)
83   Вызывает Additive.Evaluate(AdditiveEvalContext)
85   Объявляет — FAnimationPoseData OutAnimationPoseData(Output);
86   Объявляет — const FAnimationPoseData AdditiveAnimationPoseData(AdditiveEvalContext);
88   Вызывает FAnimationRuntime::AccumulateAdditivePose(OutAnimationPoseData, AdditiveAnimationPoseData, ActualAlpha, AAT_LocalSpaceBase)
89   Вызывает Output.Pose.NormalizeRotations()
91 Иначе
93   Вызывает Base.Evaluate(Output)
```

<a id="sym-1164149"></a>

## FAnimNode_ApplyAdditive::FAnimNode_ApplyAdditive

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_ApplyAdditive.cpp, строка 97 · function

```
FAnimNode_ApplyAdditive::FAnimNode_ApplyAdditive()
```

AST · строки 97–105

```
98 Инициализирует — : Alpha(1.0f) , LODThreshold(INDEX_NONE) , AlphaCurveName(NAME_None) , ActualAlpha(0.f) , AlphaInputType(EAnimAlphaInputType::Float) , bAlphaBoolEnabled(true)
104 Пустое тело функции.
```

<a id="sym-1164150"></a>

## FAnimNode_ApplyAdditive::GatherDebugData

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_ApplyAdditive.cpp, строка 107 · function

```
void FAnimNode_ApplyAdditive::GatherDebugData(FNodeDebugData & DebugData)
```

AST с фрагментами · строки 107–116

```
109 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(GatherDebugData)
110 Объявляет — FString DebugLine = DebugData.GetNodeName(this);
111 Обновляет DebugLine операцией += с FString::Printf(TEXT("(Alpha: %.1f%%)"), ActualAlpha*100.f)
113 Вызывает DebugData.AddDebugItem(DebugLine)
114 Вызывает Base.GatherDebugData(DebugData.BranchFlow(1.f))
115 Вызывает Additive.GatherDebugData(DebugData.BranchFlow(ActualAlpha))
```

<a id="sym-1164151"></a>

## FAnimNode_BlendBoneByChannel::Initialize_AnyThread

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_BlendBoneByChannel.cpp, строка 14 · function

```
void FAnimNode_BlendBoneByChannel::Initialize_AnyThread(const FAnimationInitializeContext & Context)
```

AST с фрагментами · строки 14–21

```
16 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(Initialize_AnyThread)
17 Вызывает FAnimNode_Base::Initialize_AnyThread(Context)
19 Вызывает A.Initialize(Context)
20 Вызывает B.Initialize(Context)
```

<a id="sym-1164152"></a>

## FAnimNode_BlendBoneByChannel::CacheBones_AnyThread

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_BlendBoneByChannel.cpp, строка 23 · function

```
void FAnimNode_BlendBoneByChannel::CacheBones_AnyThread(const FAnimationCacheBonesContext & Context)
```

AST с фрагментами · строки 23–43

```
25 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(CacheBones_AnyThread) A.CacheBones(Context)
27 Вызывает B.CacheBones(Context)
30 Вызывает ValidBoneEntries.Reset()
31 Объявляет — const FBoneContainer& BoneContainer = Context.AnimInstanceProxy->GetRequiredBones();
32 Перебор — for (FBlendBoneByChannelEntry& Entry : BoneDefinitions)
34   Вызывает Entry.SourceBone.Initialize(BoneContainer)
35   Вызывает Entry.TargetBone.Initialize(BoneContainer)
37   Если (Entry.SourceBone.IsValidToEvaluate(BoneContainer) && Entry.TargetBone.IsValidToEvaluate(BoneContainer) && (Entry.bBlendTranslation || Entry.bBlendRotation || Entry.bBlendScale))
40     Вызывает ValidBoneEntries.Add(Entry)
```

<a id="sym-1164153"></a>

## FAnimNode_BlendBoneByChannel::Update_AnyThread

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_BlendBoneByChannel.cpp, строка 45 · function

```
void FAnimNode_BlendBoneByChannel::Update_AnyThread(const FAnimationUpdateContext & Context)
```

AST с фрагментами · строки 45–61

```
47 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(Update_AnyThread)
48 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FAnimNode_BlendBoneByChannel_Update)
49 Вызывает GetEvaluateGraphExposedInputs().Execute(Context)
51 Записывает в InternalBlendAlpha значение AlphaScaleBias.ApplyTo(Alpha)
52 Записывает в bBIsRelevant значение FAnimWeight::IsRelevant(InternalBlendAlpha) && (ValidBoneEntries.Num() > 0)
54 Вызывает A.Update(Context)
55 Если (bBIsRelevant)
57   Вызывает B.Update(Context.FractionalWeight(InternalBlendAlpha))
60 Вызывает TRACE_ANIM_NODE_VALUE(Context, TEXT("Alpha"), InternalBlendAlpha)
```

<a id="sym-1164154"></a>

## FAnimNode_BlendBoneByChannel::Evaluate_AnyThread

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_BlendBoneByChannel.cpp, строка 63 · function

```
void FAnimNode_BlendBoneByChannel::Evaluate_AnyThread(FPoseContext & Output)
```

AST с фрагментами · строки 63–182

```
65 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(Evaluate_AnyThread)
66 Вызывает ANIM_MT_SCOPE_CYCLE_COUNTER_VERBOSE(BlendBoneByChannel, !IsInGameThread())
68 Вызывает A.Evaluate(Output)
70 Если (bBIsRelevant)
72   Объявляет — const FBoneContainer& BoneContainer = Output.AnimInstanceProxy->GetRequiredBones();
74   Объявляет — FPoseContext PoseB(Output);
75   Вызывает B.Evaluate(PoseB)
78   Если (TransformsSpace == EBoneControlSpace::BCS_BoneSpace)
80     Объявляет — const FCompactPose& SourcePose = PoseB.Pose;
81     Объявляет — FCompactPose& TargetPose = Output.Pose;
83     Перебор — for (const FBlendBoneByChannelEntry& Entry : ValidBoneEntries)
85       Объявляет — const FCompactPoseBoneIndex SourceBoneIndex = Entry.SourceBone.GetCompactPoseIndex(BoneContainer);
86       Объявляет — const FCompactPoseBoneIndex TargetBoneIndex = Entry.TargetBone.GetCompactPoseIndex(BoneContainer);
88       Объявляет — const FTransform SourceTransform = SourcePose[SourceBoneIndex];
89       Объявляет — FTransform& TargetTransform = TargetPose[TargetBoneIndex];
92       Объявляет — FTransform BlendedTransform;
93       Вызывает BlendedTransform.Blend(TargetTransform, SourceTransform, InternalBlendAlpha)
97       Если (Entry.bBlendTranslation)
99         Вызывает TargetTransform.SetTranslation(BlendedTransform.GetTranslation())
102       Если (Entry.bBlendRotation)
104         Вызывает TargetTransform.SetRotation(BlendedTransform.GetRotation())
107       Если (Entry.bBlendScale)
109         Вызывает TargetTransform.SetScale3D(BlendedTransform.GetScale3D())
115   Иначе
117     Объявляет — FCSPose<FCompactPose> TargetPoseCmpntSpace;
118     Вызывает TargetPoseCmpntSpace.InitPose(Output.Pose)
120     Объявляет — FCSPose<FCompactPose> SourcePoseCmpntSpace;
121     Вызывает SourcePoseCmpntSpace.InitPose(PoseB.Pose)
123     Объявляет — TArray<FBoneTransform> QueuedModifiedBoneTransforms;
125     Объявляет — const FTransform ComponentTransform = Output.AnimInstanceProxy->GetComponentTransform();
127     Перебор — for (const FBlendBoneByChannelEntry& Entry : ValidBoneEntries)
129       Объявляет — const FCompactPoseBoneIndex SourceBoneIndex = Entry.SourceBone.GetCompactPoseIndex(BoneContainer);
130       Объявляет — const FCompactPoseBoneIndex TargetBoneIndex = Entry.TargetBone.GetCompactPoseIndex(BoneContainer);
132       Объявляет — FTransform SourceTransform = SourcePoseCmpntSpace.GetComponentSpaceTransform(SourceBoneIndex);
133       Объявляет — FTransform TargetTransform = TargetPoseCmpntSpace.GetComponentSpaceTransform(TargetBoneIndex);
136       Вызывает FAnimationRuntime::ConvertCSTransformToBoneSpace(ComponentTransform, SourcePoseCmpntSpace, SourceTransform, SourceBoneIndex, TransformsSpace)
137       Вызывает FAnimationRuntime::ConvertCSTransformToBoneSpace(ComponentTransform, TargetPoseCmpntSpace, TargetTransform, TargetBoneIndex, TransformsSpace)
140       Объявляет — FTransform BlendedTransform;
141       Вызывает BlendedTransform.Blend(TargetTransform, SourceTransform, InternalBlendAlpha)
145       Если (Entry.bBlendTranslation)
147         Вызывает TargetTransform.SetTranslation(BlendedTransform.GetTranslation())
150       Если (Entry.bBlendRotation)
152         Вызывает TargetTransform.SetRotation(BlendedTransform.GetRotation())
155       Если (Entry.bBlendScale)
157         Вызывает TargetTransform.SetScale3D(BlendedTransform.GetScale3D())
162       Вызывает FAnimationRuntime::ConvertBoneSpaceTransformToCS(ComponentTransform, TargetPoseCmpntSpace, TargetTransform, TargetBoneIndex, TransformsSpace)
166       Вызывает QueuedModifiedBoneTransforms.Add(FBoneTransform(TargetBoneIndex, TargetTransform))
169     Если (QueuedModifiedBoneTransforms.Num() > 0)
172       Вызывает QueuedModifiedBoneTransforms.Sort(FCompareBoneTransformIndex())
175       Вызывает TargetPoseCmpntSpace.SafeSetCSBoneTransforms(QueuedModifiedBoneTransforms)
178       Вызывает FCSPose<FCompactPose>::ConvertComponentPosesToLocalPoses(MoveTemp(TargetPoseCmpntSpace), Output.Pose)
```

<a id="sym-1164155"></a>

## FAnimNode_BlendBoneByChannel::GatherDebugData

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_BlendBoneByChannel.cpp, строка 184 · function

```
void FAnimNode_BlendBoneByChannel::GatherDebugData(FNodeDebugData & DebugData)
```

AST с фрагментами · строки 184–193

```
186 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(GatherDebugData)
187 Объявляет — FString DebugLine = DebugData.GetNodeName(this);
188 Обновляет DebugLine операцией += с FString::Printf(TEXT("(Alpha: %.1f%%)"), InternalBlendAlpha * 100)
189 Вызывает DebugData.AddDebugItem(DebugLine)
191 Вызывает A.GatherDebugData(DebugData.BranchFlow(1.f))
192 Вызывает B.GatherDebugData(DebugData.BranchFlow(InternalBlendAlpha))
```

<a id="sym-1164156"></a>

## FAnimNode_BlendListBase::Initialize_AnyThread

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_BlendListBase.cpp, строка 18 · function

```
void FAnimNode_BlendListBase::Initialize_AnyThread(const FAnimationInitializeContext & Context)
```

AST с фрагментами · строки 18–41

```
20 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(Initialize_AnyThread)
21 Вызывает FAnimNode_Base::Initialize_AnyThread(Context)
22 Объявляет — const int32 NumPoses = BlendPose.Num();
23 Объявляет — const TArray<float>& CurrentBlendTimes = GetBlendTimes();
24 Вызывает checkSlow(CurrentBlendTimes.Num() == NumPoses)
26 Вызывает PerBlendData.Reset(NumPoses)
27 Если (NumPoses > 0)
31   Вызывает PerBlendData.AddZeroed(NumPoses)
32   Записывает в PerBlendData[0].Weight значение 1.0f
34   Цикл — for (int32 ChildIndex = 0; ChildIndex < NumPoses; ++ChildIndex)
36     Вызывает BlendPose[ChildIndex].Initialize(Context)
40 Вызывает Initialize()
```

<a id="sym-1164157"></a>

## FAnimNode_BlendListBase::Initialize

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_BlendListBase.cpp, строка 43 · function

```
void FAnimNode_BlendListBase::Initialize()
```

AST · строки 43–69

```
45 Вызывает SetCurrentBlendProfile(GetBlendProfile())
47 Объявляет — const int32 NumPoses = BlendPose.Num();
49 Записывает в LastActiveChildIndex значение INDEX_NONE
51 Объявляет — EAlphaBlendOption CurrentBlendType = GetBlendType();
52 Объявляет — UCurveFloat* CurrentCustomBlendCurve = GetCustomBlendCurve();
53 Цикл — for (int32 i = 0; i < PerBlendData.Num(); ++i)
55   Объявляет — FAlphaBlend& Blend = PerBlendData[i].Blend;
57   Вызывает Blend.SetBlendTime(0.0f)
58   Вызывает Blend.SetBlendOption(CurrentBlendType)
59   Вызывает Blend.SetCustomCurve(CurrentCustomBlendCurve)
61   Если (CurrentBlendProfile)
63     Записывает в PerBlendData[i].StartAlpha значение 0.0f
67 Вызывает PerBlendData[0].Blend.SetAlpha(1.0f)
68 Записывает в PerBlendData[0].StartAlpha значение 1.0f
```

<a id="sym-1164158"></a>

## FAnimNode_BlendListBase::SetCurrentBlendProfile

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_BlendListBase.cpp, строка 71 · function

```
void FAnimNode_BlendListBase::SetCurrentBlendProfile(UBlendProfile * NewBlendProfile)
```

AST · строки 71–78

```
73 Записывает в CurrentBlendProfile значение NewBlendProfile
74 Если (CurrentBlendProfile && PerBoneSampleData.IsEmpty())
76   Вызывает InitializePerBoneData()
```

<a id="sym-1164159"></a>

## FAnimNode_BlendListBase::InitializePerBoneData

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_BlendListBase.cpp, строка 80 · function

```
void FAnimNode_BlendListBase::InitializePerBoneData()
```

AST · строки 80–97

```
82 Если (CurrentBlendProfile)
84   Объявляет — const int32 NumPoses = BlendPose.Num();
87   Вызывает PerBoneSampleData.Empty(NumPoses)
88   Вызывает PerBoneSampleData.AddZeroed(NumPoses)
90   Цикл — for (int32 Idx = 0; Idx < NumPoses; ++Idx)
92     Объявляет — FBlendSampleData& SampleData = PerBoneSampleData[Idx];
93     Записывает в SampleData.SampleDataIndex значение Idx
94     Вызывает SampleData.PerBoneBlendData.AddZeroed(CurrentBlendProfile->GetNumBlendEntries())
```

<a id="sym-1164160"></a>

## FAnimNode_BlendListBase::CacheBones_AnyThread

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_BlendListBase.cpp, строка 99 · function

```
void FAnimNode_BlendListBase::CacheBones_AnyThread(const FAnimationCacheBonesContext & Context)
```

AST с фрагментами · строки 99–106

```
101 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(CacheBones_AnyThread)
102 Цикл — for(int32 ChildIndex=0; ChildIndex<BlendPose.Num(); ChildIndex++)
104   Вызывает BlendPose[ChildIndex].CacheBones(Context)
```

<a id="sym-1164161"></a>

## FAnimNode_BlendListBase::Update_AnyThread

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_BlendListBase.cpp, строка 108 · function

```
void FAnimNode_BlendListBase::Update_AnyThread(const FAnimationUpdateContext & Context)
```

AST с фрагментами · строки 108–289

```
110 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(Update_AnyThread)
111 Вызывает GetEvaluateGraphExposedInputs().Execute(Context)
113 Объявляет — const int32 NumPoses = BlendPose.Num();
114 Объявляет — const TArray<float>& CurrentBlendTimes = GetBlendTimes();
115 Вызывает checkSlow(PerBlendData.Num() == NumPoses)
116 Объявляет — bool bRequestedInertializationOnActiveChildIndexChange = false;
118 Если (NumPoses > 0)
121   Объявляет — const int32 ChildIndex = GetActiveChildIndex();
123   Если (ChildIndex != LastActiveChildIndex)
125     Вызывает SetCurrentBlendProfile(GetBlendProfile())
127     Объявляет — bool LastChildIndexIsInvalid = (LastActiveChildIndex == INDEX_NONE);
129     Объявляет — const float CurrentWeight = PerBlendData[ChildIndex].Weight;
130     Объявляет — const float DesiredWeight = 1.0f;
131     Объявляет — const float WeightDifference = FMath::Clamp<float>(FMath::Abs<float>(DesiredWeight - CurrentWeight), 0.0f, 1.0f);
136     Объявляет — float RemainingBlendTime;
137     Если (LastChildIndexIsInvalid)
139       Записывает в RemainingBlendTime значение 0.0f
141     Иначе
141       Если (GetTransitionType() == EBlendListTransitionType::Inertialization)
143         Объявляет — UE::Anim::IInertializationRequester* InertializationRequester = Context.GetMessage<UE::Anim::IInertializationRequester>();
144         Если (InertializationRequester)
146           Объявляет — FInertializationRequest Request;
147           Записывает в Request.Duration значение CurrentBlendTimes[ChildIndex]
148           Записывает в Request.BlendProfile значение CurrentBlendProfile
149           Записывает в Request.bUseBlendMode значение true
150           Записывает в Request.BlendMode значение GetBlendType()
151           Записывает в Request.CustomBlendCurve значение GetCustomBlendCurve()
152           Ветка препроцессора — #if ANIM_TRACE_ENABLED
153             Записывает в Request.NodeId значение Context.GetCurrentNodeId()
154             Записывает в Request.AnimInstance значение Context.AnimInstanceProxy->GetAnimInstanceObject()
157           Вызывает InertializationRequester->RequestInertialization(Request)
158           Вызывает InertializationRequester->AddDebugRecord(*Context.AnimInstanceProxy, Context.GetCurrentNodeId())
159           Записывает в bRequestedInertializationOnActiveChildIndexChange значение true
161         Иначе
163           Вызывает FAnimNode_Inertialization::LogRequestError(Context, BlendPose[ChildIndex])
166         Записывает в RemainingBlendTime значение 0.0f
168       Иначе
170         Записывает в RemainingBlendTime значение CurrentBlendTimes[ChildIndex] * WeightDifference
173     Цикл — for (int32 i = 0; i < PerBlendData.Num(); ++i)
175       Записывает в PerBlendData[i].RemainingTime значение RemainingBlendTime
179     Если (RemainingBlendTime == 0.0f && !LastChildIndexIsInvalid)
181       Вызывает BlendPose[LastActiveChildIndex].Update(Context.FractionalWeight(0.0f))
184     Цикл — for(int32 i = 0; i < PerBlendData.Num(); ++i)
186       Объявляет — FAlphaBlend& Blend = PerBlendData[i].Blend;
188       Вызывает Blend.SetBlendTime(RemainingBlendTime)
190       Если (i == ChildIndex)
192         Вызывает Blend.SetValueRange(PerBlendData[i].Weight, 1.0f)
194         Если (CurrentBlendProfile)
196           Вызывает Blend.ResetAlpha()
197           Записывает в PerBlendData[i].StartAlpha значение Blend.GetAlpha()
200       Иначе
202         Вызывает Blend.SetValueRange(PerBlendData[i].Weight, 0.0f)
205       Если (CurrentBlendProfile)
207         Записывает в PerBlendData[i].StartAlpha значение Blend.GetAlpha()
212     Если (GetChildUpdateMode() == EBlendListChildUpdateMode::ResetChildOnActivate && CurrentWeight <= ZERO_ANIMWEIGHT_THRESH)
214       Объявляет — FAnimationInitializeContext ReinitializeContext(Context.AnimInstanceProxy, Context.SharedContext);
217       Вызывает BlendPose[ChildIndex].Initialize(ReinitializeContext)
220     Записывает в LastActiveChildIndex значение ChildIndex
225   Объявляет — float SumWeight = 0.0f;
226   Цикл — for (int32 i = 0; i < PerBlendData.Num(); ++i)
228     Объявляет — float& BlendWeight = PerBlendData[i].Weight;
230     Объявляет — FAlphaBlend& Blend = PerBlendData[i].Blend;
231     Вызывает Blend.Update(Context.GetDeltaTime())
232     Записывает в BlendWeight значение Blend.GetBlendedValue()
234     Обновляет SumWeight операцией += с BlendWeight
238   Если ((SumWeight > ZERO_ANIMWEIGHT_THRESH) && (FMath::Abs<float>(SumWeight - 1.0f) > ZERO_ANIMWEIGHT_THRESH))
240     Объявляет — float ReciprocalSum = 1.0f / SumWeight;
241     Цикл — for (int32 i = 0; i < PerBlendData.Num(); ++i)
243       Обновляет PerBlendData[i].Weight операцией *= с ReciprocalSum
248   Цикл — for (int32 i = 0; i < BlendPose.Num(); ++i)
250     Объявляет — const float BlendWeight = PerBlendData[i].Weight;
251     Если (BlendWeight > ZERO_ANIMWEIGHT_THRESH)
253       Объявляет — FAnimationUpdateContext ChildContext = Context.FractionalWeight(BlendWeight);
255       Объявляет — UE::Anim::TOptionalScopedGraphMessage<UE::Anim::FAnimInertializationSyncScope> InertializationSync(bRequestedInertializationOnActiveChildIndexChange, ChildContext);
256       Вызывает BlendPose[i].Update((i == ChildIndex) ? ChildContext : ChildContext.AsInactive())
258     Иначе
258       Если (GetChildUpdateMode() == EBlendListChildUpdateMode::AlwaysTickChildren)
261         Объявляет — FAnimationUpdateContext ChildContext = Context.FractionalWeight(FAnimWeight::GetSmallestRelevantWeight());
262         Объявляет — UE::Anim::TOptionalScopedGraphMessage<UE::Anim::FAnimInertializationSyncScope> InertializationSync(bRequestedInertializationOnActiveChildIndexChange, ChildContext);
263         Вызывает BlendPose[i].Update((i == ChildIndex) ? ChildContext : ChildContext.AsInactive())
268   Если (CurrentBlendProfile)
270     Цикл — for(int32 i = 0; i < BlendPose.Num(); ++i)
272       Объявляет — FBlendSampleData& PoseSampleData = PerBoneSampleData[i];
273       Объявляет — const FBlendData& BlendData = PerBlendData[i];
274       Записывает в PoseSampleData.TotalWeight значение BlendData.Weight
275       Объявляет — const bool bInverse = (CurrentBlendProfile->Mode == EBlendProfileMode::WeightFactor) ? (ChildIndex != i) : false;
276       Вызывает CurrentBlendProfile->UpdateBoneWeights(PoseSampleData, BlendData.Blend, BlendData.StartAlpha, BlendData.Weight, bInverse)
279     Вызывает FBlendSampleData::NormalizeDataWeight(PerBoneSampleData)
283 Ветка препроцессора — #if ANIM_TRACE_ENABLED
284   Объявляет — const int32 ChildIndex = GetActiveChildIndex();
285   Вызывает TRACE_ANIM_NODE_VALUE(Context, TEXT("Active Index"), ChildIndex)
286   Вызывает TRACE_ANIM_NODE_VALUE(Context, TEXT("Active Weight"), PerBlendData[ChildIndex].Weight)
287   Вызывает TRACE_ANIM_NODE_VALUE(Context, TEXT("Active Blend Time"), CurrentBlendTimes[ChildIndex])
```

<a id="sym-1164162"></a>

## FAnimNode_BlendListBase::Evaluate_AnyThread

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_BlendListBase.cpp, строка 291 · function

```
void FAnimNode_BlendListBase::Evaluate_AnyThread(FPoseContext & Output)
```

AST с фрагментами · строки 291–388

```
293 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(Evaluate_AnyThread)
294 Вызывает ANIM_MT_SCOPE_CYCLE_COUNTER(BlendPosesInGraph, !IsInGameThread())
297 Объявляет — TArray<int32, TInlineAllocator<8>> PosesToEvaluate;
298 Объявляет — TArray<float, TInlineAllocator<8>> BlendWeights;
299 Объявляет — const int32 PerBlendDataCount = PerBlendData.Num();
300 Цикл — for(int32 BlendIndex = 0; BlendIndex < PerBlendDataCount; ++BlendIndex)
302   Объявляет — const FBlendData& BlendData = PerBlendData[BlendIndex];
303   Вызывает BlendWeights.Add(BlendData.Weight)
304   Если (BlendData.Weight > ZERO_ANIMWEIGHT_THRESH)
306     Вызывает PosesToEvaluate.Add(BlendIndex)
310 Объявляет — const int32 NumPoses = PosesToEvaluate.Num();
312 Если ((NumPoses > 0) && (BlendPose.Num() == BlendWeights.Num()))
314   Если (NumPoses == 1 && FAnimWeight::IsFullWeight(BlendWeights[PosesToEvaluate[0]]) && CurrentBlendProfile == nullptr)
317     Вызывает BlendPose[PosesToEvaluate[0]].Evaluate(Output)
319   Иначе
319     Если (NumPoses == 2 && CurrentBlendProfile == nullptr && FMath::IsNearlyEqual(BlendWeights[PosesToEvaluate[0]] + BlendWeights[PosesToEvaluate[1]], 1.f))
323       Объявляет — const int32 FirstPoseIndex = PosesToEvaluate[0];
324       Объявляет — const int32 SecondPoseIndex = PosesToEvaluate[1];
326       Вызывает BlendPose[FirstPoseIndex].Evaluate(Output)
328       Объявляет — FPoseContext Pose2(Output);
329       Вызывает BlendPose[SecondPoseIndex].Evaluate(Pose2)
331       Объявляет — FAnimationPoseData InOutPoseData(Output);
332       Объявляет — const FAnimationPoseData PoseTwoData(Pose2);
333       Вызывает FAnimationRuntime::BlendTwoPosesTogetherInPlace(InOutPoseData, PoseTwoData, BlendWeights[FirstPoseIndex])
335     Иначе
338       Объявляет — TArray<FCompactPose, TInlineAllocator<8>> FilteredPoses;
339       Объявляет — TArray<FBlendedCurve, TInlineAllocator<8>> FilteredCurve;
340       Объявляет — TArray<UE::Anim::FStackAttributeContainer, TInlineAllocator<8>> FilteredAttributes;
342       Вызывает FilteredPoses.SetNum(NumPoses, EAllowShrinking::No)
343       Вызывает FilteredCurve.SetNum(NumPoses, EAllowShrinking::No)
344       Вызывает FilteredAttributes.SetNum(NumPoses, EAllowShrinking::No)
346       Объявляет — int32 NumActivePoses = 0;
347       Цикл — for (int32 i = 0; i < PosesToEvaluate.Num(); ++i)
349         Объявляет — int32 PoseIndex = PosesToEvaluate[i];
351         Объявляет — FPoseContext EvaluateContext(Output);
353         Объявляет — FPoseLink& CurrentPose = BlendPose[PoseIndex];
354         Вызывает CurrentPose.Evaluate(EvaluateContext)
356         Вызывает FilteredPoses[i].MoveBonesFrom(EvaluateContext.Pose)
357         Вызывает FilteredCurve[i].MoveFrom(EvaluateContext.Curve)
358         Вызывает FilteredAttributes[i].MoveFrom(EvaluateContext.CustomAttributes)
361       Объявляет — FAnimationPoseData OutAnimationPoseData(Output);
364       Если (CurrentBlendProfile)
366         Объявляет — const USkeleton* TargetSkeleton = Output.Pose.GetBoneContainer().GetSkeletonAsset();
367         Объявляет — const USkeleton* SourceSkeleton = CurrentBlendProfile->OwningSkeleton;
368         Объявляет — const FSkeletonRemapping& SkeletonRemapping = UE::Anim::FSkeletonRemappingRegistry::Get().GetRemapping(SourceSkeleton, TargetSkeleton);
369         Если (SkeletonRemapping.IsValid())
371           Вызывает FAnimationRuntime::BlendPosesTogetherPerBoneRemapped(FilteredPoses, FilteredCurve, FilteredAttributes, CurrentBlendProfile, PerBoneSampleData, PosesToEvaluate, SkeletonRemapping, OutAnimationPoseData)
373         Иначе
375           Вызывает FAnimationRuntime::BlendPosesTogetherPerBone(FilteredPoses, FilteredCurve, FilteredAttributes, CurrentBlendProfile, PerBoneSampleData, PosesToEvaluate, OutAnimationPoseData)
378       Иначе
380         Вызывает FAnimationRuntime::BlendPosesTogether(FilteredPoses, FilteredCurve, FilteredAttributes, BlendWeights, PosesToEvaluate, OutAnimationPoseData)
384 Иначе
386   Вызывает Output.ResetToRefPose()
```

<a id="sym-1164163"></a>

## FAnimNode_BlendListBase::GatherDebugData

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_BlendListBase.cpp, строка 390 · function

```
void FAnimNode_BlendListBase::GatherDebugData(FNodeDebugData & DebugData)
```

AST с фрагментами · строки 390–406

```
392 Фрагмент с неоднозначным синтаксисом — DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(GatherDebugData) const
393 Объявляет — int32 NumPoses = BlendPose.Num();
394 Объявляет — const int32 ChildIndex = GetActiveChildIndex();
396 Объявляет — FString DebugLine = GetNodeName(DebugData);
397 Объявляет — const TArray<float>& CurrentBlendTimes = GetBlendTimes();
398 Обновляет DebugLine операцией += с FString::Printf(TEXT("(Active: (%i/%i) Weight: %.1f%% Time %.3f)"), ChildIndex+1, NumPoses, PerBlendData[ChildIndex].Weight*100.f, CurrentBlendTimes[ChildIndex])
400 Вызывает DebugData.AddDebugItem(DebugLine)
402 Цикл — for(int32 Pose = 0; Pose < NumPoses; ++Pose)
404   Вызывает BlendPose[Pose].GatherDebugData(DebugData.BranchFlow(PerBlendData[Pose].Weight))
```

<a id="sym-1164164"></a>

## FAnimNode_BlendListBase::GetBlendTimes

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_BlendListBase.cpp, строка 408 · function

```
const TArray<float> & FAnimNode_BlendListBase::GetBlendTimes() const
```

Возвращает результат GET_ANIM_NODE_DATA с аргументами TArray<float>, BlendTime. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 408–411

```
410 Возвращает GET_ANIM_NODE_DATA(TArray<float>, BlendTime)
```

<a id="sym-1164165"></a>

## FAnimNode_BlendListBase::GetTransitionType

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_BlendListBase.cpp, строка 413 · function

```
EBlendListTransitionType FAnimNode_BlendListBase::GetTransitionType() const
```

Возвращает результат GET_ANIM_NODE_DATA с аргументами EBlendListTransitionType, TransitionType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 413–416

```
415 Возвращает GET_ANIM_NODE_DATA(EBlendListTransitionType, TransitionType)
```

<a id="sym-1164166"></a>

## FAnimNode_BlendListBase::GetBlendType

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_BlendListBase.cpp, строка 418 · function

```
EAlphaBlendOption FAnimNode_BlendListBase::GetBlendType() const
```

Возвращает результат GET_ANIM_NODE_DATA с аргументами EAlphaBlendOption, BlendType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 418–421

```
420 Возвращает GET_ANIM_NODE_DATA(EAlphaBlendOption, BlendType)
```

<a id="sym-1164167"></a>

## FAnimNode_BlendListBase::GetChildUpdateMode

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_BlendListBase.cpp, строка 423 · function

```
EBlendListChildUpdateMode FAnimNode_BlendListBase::GetChildUpdateMode() const
```

Возвращает результат GET_ANIM_NODE_DATA с аргументами EBlendListChildUpdateMode, ChildUpateMode. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 423–426

```
425 Возвращает GET_ANIM_NODE_DATA(EBlendListChildUpdateMode, ChildUpateMode)
```

<a id="sym-1164168"></a>

## FAnimNode_BlendListBase::GetCustomBlendCurve

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_BlendListBase.cpp, строка 428 · function

```
UCurveFloat * FAnimNode_BlendListBase::GetCustomBlendCurve() const
```

Возвращает результат GET_ANIM_NODE_DATA с аргументами TObjectPtr<UCurveFloat>, CustomBlendCurve. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 428–431

```
430 Возвращает GET_ANIM_NODE_DATA(TObjectPtr<UCurveFloat>, CustomBlendCurve)
```

<a id="sym-1164169"></a>

## FAnimNode_BlendListBase::GetBlendProfile

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_BlendListBase.cpp, строка 433 · function

```
UBlendProfile * FAnimNode_BlendListBase::GetBlendProfile() const
```

Возвращает результат GET_ANIM_NODE_DATA с аргументами TObjectPtr<UBlendProfile>, BlendProfile. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 433–436

```
435 Возвращает GET_ANIM_NODE_DATA(TObjectPtr<UBlendProfile>, BlendProfile)
```

<a id="sym-1164170"></a>

## FAnimNode_BlendListByBool::GetActiveChildIndex

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_BlendListByBool.cpp, строка 10 · function

```
int32 FAnimNode_BlendListByBool::GetActiveChildIndex()
```

AST · строки 10–14

```
13 Возвращает GetActiveValue() ? 0 : 1
```

<a id="sym-1164171"></a>

## FAnimNode_BlendListByBool::GetActiveValue

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_BlendListByBool.cpp, строка 16 · function

```
bool FAnimNode_BlendListByBool::GetActiveValue() const
```

Возвращает результат GET_ANIM_NODE_DATA с аргументами bool, bActiveValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST с фрагментами · строки 16–19

```
18 Возвращает GET_ANIM_NODE_DATA(bool, bActiveValue)
```

<a id="sym-1164172"></a>

## FAnimNode_BlendListByBool::GetUseSeperateBlendProfiles

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_BlendListByBool.cpp, строка 21 · function

```
bool FAnimNode_BlendListByBool::GetUseSeperateBlendProfiles() const
```

Возвращает результат GET_ANIM_NODE_DATA с аргументами bool, bUseSeperateBlendProfileForFalse. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST с фрагментами · строки 21–24

```
23 Возвращает GET_ANIM_NODE_DATA(bool, bUseSeperateBlendProfileForFalse)
```

<a id="sym-1164173"></a>

## FAnimNode_BlendListByBool::GetBlendProfileForFalse

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_BlendListByBool.cpp, строка 26 · function

```
UBlendProfile * FAnimNode_BlendListByBool::GetBlendProfileForFalse() const
```

Возвращает результат GET_ANIM_NODE_DATA с аргументами TObjectPtr<UBlendProfile>, BlendProfileForFalse. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–29

```
28 Возвращает GET_ANIM_NODE_DATA(TObjectPtr<UBlendProfile>, BlendProfileForFalse)
```

<a id="sym-1164174"></a>

## FAnimNode_BlendListByBool::GetBlendProfile

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_BlendListByBool.cpp, строка 31 · function

```
UBlendProfile * FAnimNode_BlendListByBool::GetBlendProfile() const
```

AST · строки 31–40

```
34 Если (GetUseSeperateBlendProfiles() && GetActiveValue() == false)
36   Возвращает GetBlendProfileForFalse()
39 Возвращает Super::GetBlendProfile()
```

<a id="sym-1164175"></a>

## FAnimNode_BlendListByEnum::GetActiveChildIndex

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_BlendListByEnum.cpp, строка 10 · function

```
int32 FAnimNode_BlendListByEnum::GetActiveChildIndex()
```

AST · строки 10–22

```
12 Объявляет — uint8 CurrentActiveEnumValue = GetActiveEnumValue();
13 Объявляет — const TArray<int32>& CurrentEnumToPoseIndex = GetEnumToPoseIndex();
14 Если (CurrentEnumToPoseIndex.IsValidIndex(CurrentActiveEnumValue))
16   Возвращает CurrentEnumToPoseIndex[CurrentActiveEnumValue]
18 Иначе
20   Возвращает 0
```

<a id="sym-1164176"></a>

## FAnimNode_BlendListByEnum::SetEnumToPoseIndex

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_BlendListByEnum.cpp, строка 25 · function

```
void FAnimNode_BlendListByEnum::SetEnumToPoseIndex(const TArray<int32> & InEnumToPoseIndex)
```

Выполняет присваивание EnumToPoseIndex из InEnumToPoseIndex. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 25–28

```
27 Записывает в EnumToPoseIndex значение InEnumToPoseIndex
```

<a id="sym-1164177"></a>

## FAnimNode_BlendListByEnum::GetEnumToPoseIndex

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_BlendListByEnum.cpp, строка 31 · function

```
const TArray<int32> & FAnimNode_BlendListByEnum::GetEnumToPoseIndex() const
```

Возвращает результат GET_ANIM_NODE_DATA с аргументами TArray<int32>, EnumToPoseIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 31–34

```
33 Возвращает GET_ANIM_NODE_DATA(TArray<int32>, EnumToPoseIndex)
```

<a id="sym-1164178"></a>

## FAnimNode_BlendListByEnum::GetActiveEnumValue

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_BlendListByEnum.cpp, строка 36 · function

```
uint8 FAnimNode_BlendListByEnum::GetActiveEnumValue() const
```

Возвращает результат GET_ANIM_NODE_DATA с аргументами uint8, ActiveEnumValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–39

```
38 Возвращает GET_ANIM_NODE_DATA(uint8, ActiveEnumValue)
```

<a id="sym-1164179"></a>

## FAnimNode_BlendListByInt::GetActiveChildIndex

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_BlendListByInt.cpp, строка 10 · function

```
int32 FAnimNode_BlendListByInt::GetActiveChildIndex()
```

AST · строки 10–15

```
12 Объявляет — const int32 NumPoses = BlendPose.Num();
13 Объявляет — int32 CurrentActiveChildIndex = GET_ANIM_NODE_DATA(int32, ActiveChildIndex);
14 Возвращает FMath::Clamp<int32>(CurrentActiveChildIndex, 0, NumPoses - 1)
```

<a id="sym-1164180"></a>

## FAnimNode_BlendSpaceEvaluator::FAnimNode_BlendSpaceEvaluator

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_BlendSpaceEvaluator.cpp, строка 12 · function

```
FAnimNode_BlendSpaceEvaluator::FAnimNode_BlendSpaceEvaluator()
```

AST · строки 12–16

```
13 Инициализирует — : FAnimNode_BlendSpacePlayer() , NormalizedTime(0.f)
15 Пустое тело функции.
```

<a id="sym-1164181"></a>

## FAnimNode_BlendSpaceEvaluator::UpdateAssetPlayer

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_BlendSpaceEvaluator.cpp, строка 18 · function

```
void FAnimNode_BlendSpaceEvaluator::UpdateAssetPlayer(const FAnimationUpdateContext & Context)
```

AST · строки 18–28

```
20 Вызывает GetEvaluateGraphExposedInputs().Execute(Context)
21 Записывает в InternalTimeAccumulator значение FMath::Clamp(NormalizedTime, 0.f, 1.f)
23 Вызывает UpdateInternal(Context)
25 Вызывает TRACE_ANIM_NODE_VALUE(Context, TEXT("Name"), GetBlendSpace() ? *GetBlendSpace()->GetName() : TEXT("None"))
26 Вызывает TRACE_ANIM_NODE_VALUE(Context, TEXT("Asset"), GetBlendSpace())
27 Вызывает TRACE_ANIM_NODE_VALUE(Context, TEXT("Playback Time"), InternalTimeAccumulator)
```

<a id="sym-1164182"></a>

## FAnimNode_BlendSpaceEvaluator::GatherDebugData

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_BlendSpaceEvaluator.cpp, строка 30 · function

```
void FAnimNode_BlendSpaceEvaluator::GatherDebugData(FNodeDebugData & DebugData)
```

AST с фрагментами · строки 30–41

```
32 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(GatherDebugData)
33 Объявляет — FString DebugLine = DebugData.GetNodeName(this);
35 Объявляет — UBlendSpace* CurrentBlendSpace = GetBlendSpace();
36 Если (CurrentBlendSpace)
38   Обновляет DebugLine операцией += с FString::Printf(TEXT("('%s' Play Time: %.3f)"), *CurrentBlendSpace->GetName(), InternalTimeAccumulator)
39   Вызывает DebugData.AddDebugItem(DebugLine, true)
```

<a id="sym-1164183"></a>

## FAnimNode_BlendSpaceEvaluator::GetPlayRate

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_BlendSpaceEvaluator.cpp, строка 43 · function

```
float FAnimNode_BlendSpaceEvaluator::GetPlayRate() const
```

AST · строки 43–46

```
45 Возвращает bTeleportToNormalizedTime ? 0.0f : 1.0f
45 Операция — ;
```

<a id="sym-1164184"></a>

## FAnimNode_BlendSpaceGraphBase::Initialize_AnyThread

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_BlendSpaceGraphBase.cpp, строка 15 · function

```
void FAnimNode_BlendSpaceGraphBase::Initialize_AnyThread(const FAnimationInitializeContext & Context)
```

AST с фрагментами · строки 15–29

```
17 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(Initialize_AnyThread)
19 Вызывает check(BlendSpace != nullptr)
21 Вызывает BlendSampleDataCache.Empty()
22 Вызывает BlendSpace->InitializeFilter(&BlendFilter)
25 Перебор — for(FPoseLink& SamplePose : SamplePoseLinks)
27   Вызывает SamplePose.Initialize(Context)
```

<a id="sym-1164185"></a>

## FAnimNode_BlendSpaceGraphBase::CacheBones_AnyThread

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_BlendSpaceGraphBase.cpp, строка 31 · function

```
void FAnimNode_BlendSpaceGraphBase::CacheBones_AnyThread(const FAnimationCacheBonesContext & Context)
```

AST с фрагментами · строки 31–40

```
33 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(CacheBones_AnyThread)
36 Перебор — for(FPoseLink& SamplePose : SamplePoseLinks)
38   Вызывает SamplePose.CacheBones(Context)
```

<a id="sym-1164186"></a>

## FAnimNode_BlendSpaceGraphBase::UpdateInternal

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_BlendSpaceGraphBase.cpp, строка 42 · function

```
void FAnimNode_BlendSpaceGraphBase::UpdateInternal(const FAnimationUpdateContext & Context)
```

AST · строки 42–78

```
44 Вызывает check(BlendSpace != nullptr)
47 Объявляет — FVector BlendParams = GetPosition();
48 Ветка препроцессора — #if WITH_EDITORONLY_DATA
49   Если (bUsePreviewPosition)
52     Записывает в BlendParams значение PreviewPosition
53     Записывает в bUsePreviewPosition значение false
56 Объявляет — const float DeltaTime = Context.GetDeltaTime();
57 Объявляет — const FVector FilteredBlendParams = BlendSpace->FilterInput(&BlendFilter, BlendParams, DeltaTime);
58 Вызывает BlendSpace->UpdateBlendSamples(FilteredBlendParams, DeltaTime, BlendSampleDataCache, CachedTriangulationIndex)
60 Цикл — for(int32 SampleIndex = 0; SampleIndex < BlendSampleDataCache.Num(); ++SampleIndex)
62   Вызывает check(SamplePoseLinks.IsValidIndex(BlendSampleDataCache[SampleIndex].SampleDataIndex))
63   Объявляет — FPoseLink& SamplePoseLink = SamplePoseLinks[BlendSampleDataCache[SampleIndex].SampleDataIndex];
64   Объявляет — FAnimationUpdateContext LinkContext = Context.FractionalWeight(BlendSampleDataCache[SampleIndex].TotalWeight);
65   Вызывает SamplePoseLink.Update(LinkContext)
68 Ветка препроцессора — #if WITH_EDITORONLY_DATA
69   Если (FAnimBlueprintDebugData* DebugData = Context.AnimInstanceProxy->GetAnimBlueprintDebugData())
71     Вызывает DebugData->RecordBlendSpacePlayer(Context.GetCurrentNodeId(), BlendSpace, BlendParams, FilteredBlendParams)
75 Вызывает TRACE_BLENDSPACE(Context, *this)
76 Вызывает TRACE_ANIM_NODE_VALUE(Context, TEXT("Name"), *BlendSpace->GetName())
77 Вызывает TRACE_ANIM_NODE_VALUE(Context, TEXT("Asset"), BlendSpace)
```

<a id="sym-1164187"></a>

## FAnimNode_BlendSpaceGraphBase::Update_AnyThread

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_BlendSpaceGraphBase.cpp, строка 80 · function

```
void FAnimNode_BlendSpaceGraphBase::Update_AnyThread(const FAnimationUpdateContext & Context)
```

AST с фрагментами · строки 80–89

```
82 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(Update_AnyThread)
83 Вызывает GetEvaluateGraphExposedInputs().Execute(Context)
85 Объявляет — const bool bApplySyncing = GroupName != NAME_None;
86 Объявляет — UE::Anim::TOptionalScopedGraphMessage<UE::Anim::FAnimSyncGroupScope> Message(bApplySyncing, Context, Context, GroupName, GroupRole);
88 Вызывает UpdateInternal(Context)
```

<a id="sym-1164188"></a>

## FAnimNode_BlendSpaceGraphBase::Evaluate_AnyThread

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_BlendSpaceGraphBase.cpp, строка 91 · function

```
void FAnimNode_BlendSpaceGraphBase::Evaluate_AnyThread(FPoseContext & Output)
```

AST с фрагментами · строки 91–98

```
93 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(Evaluate_AnyThread)
95 Вызывает check(BlendSpace != nullptr)
97 Вызывает BlendSpace->GetAnimationPose(BlendSampleDataCache, SamplePoseLinks, FAnimExtractContext(), Output)
```

<a id="sym-1164189"></a>

## FAnimNode_BlendSpaceGraphBase::GatherDebugData

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_BlendSpaceGraphBase.cpp, строка 100 · function

```
void FAnimNode_BlendSpaceGraphBase::GatherDebugData(FNodeDebugData & DebugData)
```

AST с фрагментами · строки 100–110

```
102 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(GatherDebugData)
103 Объявляет — FString DebugLine = DebugData.GetNodeName(this);
104 Если (BlendSpace)
106   Обновляет DebugLine операцией += с FString::Printf(TEXT("('%s')"), *BlendSpace->GetName())
108   Вызывает DebugData.AddDebugItem(DebugLine, true)
```

<a id="sym-1164190"></a>

## FAnimNode_BlendSpaceGraphBase::SetPreviewPosition

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_BlendSpaceGraphBase.cpp, строка 113 · function

```
void FAnimNode_BlendSpaceGraphBase::SetPreviewPosition(FVector InVector)
```

AST · строки 113–117

```
115 Записывает в bUsePreviewPosition значение true
116 Записывает в PreviewPosition значение InVector
```

<a id="sym-1164191"></a>

## FAnimNode_BlendSpaceGraphBase::SnapToPosition

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_BlendSpaceGraphBase.cpp, строка 120 · function

```
void FAnimNode_BlendSpaceGraphBase::SnapToPosition(const FVector & NewPosition)
```

AST · строки 120–127

```
122 Объявляет — const int32 NumAxis = FMath::Min(BlendFilter.FilterPerAxis.Num(), 3);
123 Цикл — for (int32 Idx = 0; Idx < NumAxis; Idx++)
125   Вызывает BlendFilter.FilterPerAxis[Idx].SetToValue(static_cast<float>(NewPosition[Idx]))
```

<a id="sym-1164192"></a>

## FAnimNode_BlendSpacePlayerBase::GetCurrentAssetTime

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_BlendSpacePlayer.cpp, строка 22 · function

```
float FAnimNode_BlendSpacePlayerBase::GetCurrentAssetTime() const
```

AST · строки 22–31

```
24 Если (const FBlendSampleData* HighestWeightedSample = GetHighestWeightedSample())
26   Возвращает HighestWeightedSample->Time
30 Возвращает 0.0f
```

<a id="sym-1164193"></a>

## FAnimNode_BlendSpacePlayerBase::GetCurrentAssetTimePlayRateAdjusted

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_BlendSpacePlayer.cpp, строка 33 · function

```
float FAnimNode_BlendSpacePlayerBase::GetCurrentAssetTimePlayRateAdjusted() const
```

AST · строки 33–37

```
35 Объявляет — float Length = GetCurrentAssetLength();
36 Возвращает GetPlayRate() < 0.0f ? Length - InternalTimeAccumulator * Length : Length * InternalTimeAccumulator
```

<a id="sym-1164194"></a>

## FAnimNode_BlendSpacePlayerBase::GetCurrentAssetLength

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_BlendSpacePlayer.cpp, строка 39 · function

```
float FAnimNode_BlendSpacePlayerBase::GetCurrentAssetLength() const
```

AST · строки 39–53

```
41 Если (const FBlendSampleData* HighestWeightedSample = GetHighestWeightedSample())
43   Объявляет — UBlendSpace* CurrentBlendSpace = GetBlendSpace();
44   Если (CurrentBlendSpace != nullptr)
46     Объявляет — const FBlendSample& Sample = CurrentBlendSpace->GetBlendSample(HighestWeightedSample->SampleDataIndex);
47     Возвращает Sample.GetSamplePlayLength()
52 Возвращает 0.0f
```

<a id="sym-1164195"></a>

## FAnimNode_BlendSpacePlayerBase::Initialize_AnyThread

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_BlendSpacePlayer.cpp, строка 55 · function

```
void FAnimNode_BlendSpacePlayerBase::Initialize_AnyThread(const FAnimationInitializeContext & Context)
```

AST с фрагментами · строки 55–65

```
57 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(Initialize_AnyThread)
58 Вызывает FAnimNode_AssetPlayerBase::Initialize_AnyThread(Context)
60 Вызывает GetEvaluateGraphExposedInputs().Execute(Context)
62 Вызывает Reinitialize()
64 Записывает в PreviousBlendSpace значение GetBlendSpace()
```

<a id="sym-1164196"></a>

## FAnimNode_BlendSpacePlayerBase::CacheBones_AnyThread

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_BlendSpacePlayer.cpp, строка 67 · function

```
void FAnimNode_BlendSpacePlayerBase::CacheBones_AnyThread(const FAnimationCacheBonesContext & Context)
```

Текст тела в диапазоне Ctags · строки 67–70

```
69 Строка реализации — DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(CacheBones_AnyThread)
```

<a id="sym-1164197"></a>

## FAnimNode_BlendSpacePlayerBase::UpdateAssetPlayer

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_BlendSpacePlayer.cpp, строка 72 · function

```
void FAnimNode_BlendSpacePlayerBase::UpdateAssetPlayer(const FAnimationUpdateContext & Context)
```

AST · строки 72–77

```
74 Вызывает GetEvaluateGraphExposedInputs().Execute(Context)
76 Вызывает UpdateInternal(Context)
```

<a id="sym-1164198"></a>

## FAnimNode_BlendSpacePlayerBase::UpdateInternal

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_BlendSpacePlayer.cpp, строка 79 · function

```
void FAnimNode_BlendSpacePlayerBase::UpdateInternal(const FAnimationUpdateContext & Context)
```

AST с фрагментами · строки 79–123

```
81 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(UpdateInternal)
83 Объявляет — UBlendSpace* CurrentBlendSpace = GetBlendSpace();
84 Если (CurrentBlendSpace != nullptr && CurrentBlendSpace->GetSkeleton() != nullptr)
86   Если (PreviousBlendSpace != CurrentBlendSpace)
88     Вызывает Reinitialize(ShouldResetPlayTimeWhenBlendSpaceChanges())
91   Объявляет — const FVector Position = GetPosition();
94   Объявляет — UE::Anim::FAnimSyncGroupScope& SyncScope = Context.GetMessageChecked<UE::Anim::FAnimSyncGroupScope>();
96   Объявляет — FAnimTickRecord TickRecord( CurrentBlendSpace, Position, BlendSampleDataCache, BlendFilter, IsLooping(), GetPlayRate(), ShouldTeleportToTime(), IsEvaluator(), Context.GetFinalBlendWeight(), /*inout*/ InternalTimeAccumulator, MarkerTickRecord);
99   Записывает в TickRecord.RootMotionWeightModifier значение Context.GetRootMotionWeightModifier()
100   Записывает в TickRecord.DeltaTimeRecord значение &DeltaTimeRecord
101   Записывает в TickRecord.bRequestedInertialization значение Context.GetMessage<UE::Anim::FAnimInertializationSyncScope>() != nullptr
102   Ветка препроцессора — #if ANIM_TRACE_ENABLED
103     Записывает в TickRecord.SourceProxy значение Context.AnimInstanceProxy
105   Вызывает TickRecord.GatherContextData(Context)
107   Вызывает SyncScope.AddTickRecord(TickRecord, GetSyncParams(TickRecord.bRequestedInertialization), UE::Anim::FAnimSyncDebugInfo(Context))
109   Ветка препроцессора — #if WITH_EDITORONLY_DATA
110     Если (FAnimBlueprintDebugData* DebugData = Context.AnimInstanceProxy->GetAnimBlueprintDebugData())
112       Вызывает DebugData->RecordBlendSpacePlayer(Context.GetCurrentNodeId(), CurrentBlendSpace, Position, BlendFilter.GetFilterLastOutput())
116   Записывает в PreviousBlendSpace значение CurrentBlendSpace
119 Вызывает TRACE_BLENDSPACE_PLAYER(Context, *this)
120 Вызывает TRACE_ANIM_NODE_VALUE(Context, TEXT("Name"), CurrentBlendSpace ? *CurrentBlendSpace->GetName() : TEXT("None"))
121 Вызывает TRACE_ANIM_NODE_VALUE(Context, TEXT("Asset"), CurrentBlendSpace)
122 Вызывает TRACE_ANIM_NODE_VALUE(Context, TEXT("Playback Time"), InternalTimeAccumulator)
```

<a id="sym-1164199"></a>

## FAnimNode_BlendSpacePlayerBase::Evaluate_AnyThread

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_BlendSpacePlayer.cpp, строка 125 · function

```
void FAnimNode_BlendSpacePlayerBase::Evaluate_AnyThread(FPoseContext & Output)
```

AST с фрагментами · строки 125–140

```
127 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(Evaluate_AnyThread)
128 Вызывает ANIM_MT_SCOPE_CYCLE_COUNTER_VERBOSE(BlendSpacePlayer, !IsInGameThread())
130 Объявляет — UBlendSpace* CurrentBlendSpace = GetBlendSpace();
131 Если (CurrentBlendSpace != nullptr && CurrentBlendSpace->GetSkeleton() != nullptr)
133   Объявляет — FAnimationPoseData AnimationPoseData(Output);
134   Вызывает CurrentBlendSpace->GetAnimationPose(BlendSampleDataCache, FAnimExtractContext(static_cast<double>(InternalTimeAccumulator), Output.AnimInstanceProxy->ShouldExtractRootMotion(), DeltaTimeRecord, IsLooping()), AnimationPoseData)
136 Иначе
138   Вызывает Output.ResetToRefPose()
```

<a id="sym-1164200"></a>

## FAnimNode_BlendSpacePlayerBase::GatherDebugData

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_BlendSpacePlayer.cpp, строка 142 · function

```
void FAnimNode_BlendSpacePlayerBase::GatherDebugData(FNodeDebugData & DebugData)
```

AST с фрагментами · строки 142–154

```
144 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(GatherDebugData)
145 Объявляет — FString DebugLine = DebugData.GetNodeName(this);
147 Объявляет — UBlendSpace* CurrentBlendSpace = GetBlendSpace();
148 Если (CurrentBlendSpace)
150   Обновляет DebugLine операцией += с FString::Printf(TEXT("('%s' Play Time: %.3f)"), *CurrentBlendSpace->GetName(), InternalTimeAccumulator)
152   Вызывает DebugData.AddDebugItem(DebugLine, true)
```

<a id="sym-1164201"></a>

## FAnimNode_BlendSpacePlayerBase::GetTimeFromEnd

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_BlendSpacePlayer.cpp, строка 156 · function

```
float FAnimNode_BlendSpacePlayerBase::GetTimeFromEnd(float CurrentTime) const
```

AST · строки 156–161

```
159 Объявляет — const float PlayLength = 1.0f;
160 Возвращает GetBlendSpace() != nullptr ? PlayLength - CurrentTime : 0.0f
```

<a id="sym-1164202"></a>

## FAnimNode_BlendSpacePlayerBase::SnapToPosition

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_BlendSpacePlayer.cpp, строка 163 · function

```
void FAnimNode_BlendSpacePlayerBase::SnapToPosition(const FVector & NewPosition)
```

AST · строки 163–170

```
165 Объявляет — const int32 NumAxis = FMath::Min(BlendFilter.FilterPerAxis.Num(), 3);
166 Цикл — for (int32 Idx = 0; Idx < NumAxis; Idx++)
168   Вызывает BlendFilter.FilterPerAxis[Idx].SetToValue(static_cast<float>(NewPosition[Idx]))
```

<a id="sym-1164203"></a>

## FAnimNode_BlendSpacePlayerBase::GetAnimAsset

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_BlendSpacePlayer.cpp, строка 172 · function

```
UAnimationAsset * FAnimNode_BlendSpacePlayerBase::GetAnimAsset() const
```

Возвращает результат GetBlendSpace без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 172–175

```
174 Возвращает GetBlendSpace()
```

<a id="sym-1164204"></a>

## FAnimNode_BlendSpacePlayerBase::GetHighestWeightedSample

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_BlendSpacePlayer.cpp, строка 177 · function

```
const FBlendSampleData * FAnimNode_BlendSpacePlayerBase::GetHighestWeightedSample() const
```

AST · строки 177–195

```
179 Если (BlendSampleDataCache.Num() == 0)
181   Возвращает nullptr
184 Объявляет — const FBlendSampleData* HighestSample = &BlendSampleDataCache[0];
186 Цикл — for(int32 Idx = 1; Idx < BlendSampleDataCache.Num(); ++Idx)
188   Если (BlendSampleDataCache[Idx].TotalWeight > HighestSample->TotalWeight)
190     Записывает в HighestSample значение &BlendSampleDataCache[Idx]
194 Возвращает HighestSample
```

<a id="sym-1164205"></a>

## FAnimNode_BlendSpacePlayerBase::Reinitialize

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_BlendSpacePlayer.cpp, строка 197 · function

```
void FAnimNode_BlendSpacePlayerBase::Reinitialize(bool bResetTime)
```

AST · строки 197–219

```
199 Вызывает BlendSampleDataCache.Reset()
200 Если (bResetTime)
202   Объявляет — float CurrentStartPosition = GetStartPosition();
204   Записывает в InternalTimeAccumulator значение FMath::Clamp(CurrentStartPosition, 0.f, 1.0f)
205   Если (CurrentStartPosition == 0.f && GetPlayRate() < 0.0f)
208     Записывает в InternalTimeAccumulator значение 1.0f
211   Вызывает MarkerTickRecord.Reset()
214 Объявляет — UBlendSpace* CurrentBlendSpace = GetBlendSpace();
215 Если (CurrentBlendSpace != nullptr)
217   Вызывает CurrentBlendSpace->InitializeFilter(&BlendFilter)
```

<a id="sym-1164206"></a>

## FAnimNode_BlendSpacePlayer::GetGroupName

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_BlendSpacePlayer.cpp, строка 224 · function

```
FName FAnimNode_BlendSpacePlayer::GetGroupName() const
```

Возвращает результат GET_ANIM_NODE_DATA с аргументами FName, GroupName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 224–227

```
226 Возвращает GET_ANIM_NODE_DATA(FName, GroupName)
```

<a id="sym-1164207"></a>

## FAnimNode_BlendSpacePlayer::GetGroupRole

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_BlendSpacePlayer.cpp, строка 229 · function

```
EAnimGroupRole::Type FAnimNode_BlendSpacePlayer::GetGroupRole() const
```

Возвращает результат GET_ANIM_NODE_DATA с аргументами TEnumAsByte<EAnimGroupRole::Type>, GroupRole. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 229–232

```
231 Возвращает GET_ANIM_NODE_DATA(TEnumAsByte<EAnimGroupRole::Type>, GroupRole)
```

<a id="sym-1164208"></a>

## FAnimNode_BlendSpacePlayer::GetOverridePositionWhenJoiningSyncGroupAsLeader

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_BlendSpacePlayer.cpp, строка 234 · function

```
bool FAnimNode_BlendSpacePlayer::GetOverridePositionWhenJoiningSyncGroupAsLeader() const
```

Возвращает результат GET_ANIM_NODE_DATA с аргументами bool, bOverridePositionWhenJoiningSyncGroupAsLeader. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST с фрагментами · строки 234–237

```
236 Возвращает GET_ANIM_NODE_DATA(bool, bOverridePositionWhenJoiningSyncGroupAsLeader)
```

<a id="sym-1164209"></a>

## FAnimNode_BlendSpacePlayer::GetGroupMethod

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_BlendSpacePlayer.cpp, строка 239 · function

```
EAnimSyncMethod FAnimNode_BlendSpacePlayer::GetGroupMethod() const
```

Возвращает результат GET_ANIM_NODE_DATA с аргументами EAnimSyncMethod, Method. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 239–242

```
241 Возвращает GET_ANIM_NODE_DATA(EAnimSyncMethod, Method)
```

<a id="sym-1164210"></a>

## FAnimNode_BlendSpacePlayer::GetIgnoreForRelevancyTest

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_BlendSpacePlayer.cpp, строка 244 · function

```
bool FAnimNode_BlendSpacePlayer::GetIgnoreForRelevancyTest() const
```

Возвращает результат GET_ANIM_NODE_DATA с аргументами bool, bIgnoreForRelevancyTest. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST с фрагментами · строки 244–247

```
246 Возвращает GET_ANIM_NODE_DATA(bool, bIgnoreForRelevancyTest)
```

<a id="sym-1164211"></a>

## FAnimNode_BlendSpacePlayer::SetGroupName

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_BlendSpacePlayer.cpp, строка 249 · function

```
bool FAnimNode_BlendSpacePlayer::SetGroupName(FName InGroupName)
```

AST · строки 249–262

```
251 Ветка препроцессора — #if WITH_EDITORONLY_DATA
252   Записывает в GroupName значение InGroupName
255 Если (FName* GroupNamePtr = GET_INSTANCE_ANIM_NODE_DATA_PTR(FName, GroupName))
257   Записывает в *GroupNamePtr значение InGroupName
258   Возвращает true
261 Возвращает false
```

<a id="sym-1164212"></a>

## FAnimNode_BlendSpacePlayer::SetGroupRole

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_BlendSpacePlayer.cpp, строка 264 · function

```
bool FAnimNode_BlendSpacePlayer::SetGroupRole(EAnimGroupRole::Type InRole)
```

AST · строки 264–277

```
266 Ветка препроцессора — #if WITH_EDITORONLY_DATA
267   Записывает в GroupRole значение InRole
270 Если (TEnumAsByte<EAnimGroupRole::Type>* GroupRolePtr = GET_INSTANCE_ANIM_NODE_DATA_PTR(TEnumAsByte<EAnimGroupRole::Type>, GroupRole))
272   Записывает в *GroupRolePtr значение InRole
273   Возвращает true
276 Возвращает false
```

<a id="sym-1164213"></a>

## FAnimNode_BlendSpacePlayer::SetOverridePositionWhenJoiningSyncGroupAsLeader

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_BlendSpacePlayer.cpp, строка 279 · function

```
bool FAnimNode_BlendSpacePlayer::SetOverridePositionWhenJoiningSyncGroupAsLeader(bool InOverridePositionWhenJoiningSyncGroupAsLeader)
```

AST с фрагментами · строки 279–292

```
281 Ветка препроцессора — #if WITH_EDITORONLY_DATA
282   Записывает в bOverridePositionWhenJoiningSyncGroupAsLeader значение InOverridePositionWhenJoiningSyncGroupAsLeader
285 Если (bool* OverridePositionPtr = GET_INSTANCE_ANIM_NODE_DATA_PTR(bool, bOverridePositionWhenJoiningSyncGroupAsLeader))
287   Записывает в *OverridePositionPtr значение InOverridePositionWhenJoiningSyncGroupAsLeader
288   Возвращает true
291 Возвращает false
```

<a id="sym-1164214"></a>

## FAnimNode_BlendSpacePlayer::SetGroupMethod

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_BlendSpacePlayer.cpp, строка 294 · function

```
bool FAnimNode_BlendSpacePlayer::SetGroupMethod(EAnimSyncMethod InMethod)
```

AST · строки 294–307

```
296 Ветка препроцессора — #if WITH_EDITORONLY_DATA
297   Записывает в Method значение InMethod
300 Если (EAnimSyncMethod* MethodPtr = GET_INSTANCE_ANIM_NODE_DATA_PTR(EAnimSyncMethod, Method))
302   Записывает в *MethodPtr значение InMethod
303   Возвращает true
306 Возвращает false
```

<a id="sym-1164215"></a>

## FAnimNode_BlendSpacePlayer::SetIgnoreForRelevancyTest

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_BlendSpacePlayer.cpp, строка 309 · function

```
bool FAnimNode_BlendSpacePlayer::SetIgnoreForRelevancyTest(bool bInIgnoreForRelevancyTest)
```

AST с фрагментами · строки 309–322

```
311 Ветка препроцессора — #if WITH_EDITORONLY_DATA
312   Записывает в bIgnoreForRelevancyTest значение bInIgnoreForRelevancyTest
315 Если (bool* bIgnoreForRelevancyTestPtr = GET_INSTANCE_ANIM_NODE_DATA_PTR(bool, bIgnoreForRelevancyTest))
317   Записывает в *bIgnoreForRelevancyTestPtr значение bInIgnoreForRelevancyTest
318   Возвращает true
321 Возвращает false
```

<a id="sym-1164216"></a>

## FAnimNode_BlendSpacePlayer::SetResetPlayTimeWhenBlendSpaceChanges

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_BlendSpacePlayer.cpp, строка 324 · function

```
bool FAnimNode_BlendSpacePlayer::SetResetPlayTimeWhenBlendSpaceChanges(bool bInReset)
```

AST с фрагментами · строки 324–337

```
326 Ветка препроцессора — #if WITH_EDITORONLY_DATA
327   Записывает в bResetPlayTimeWhenBlendSpaceChanges значение bInReset
330 Если (bool* bResetPlayTimeWhenBlendSpaceChangesPtr = GET_INSTANCE_ANIM_NODE_DATA_PTR(bool, bResetPlayTimeWhenBlendSpaceChanges))
332   Записывает в *bResetPlayTimeWhenBlendSpaceChangesPtr значение bInReset
333   Возвращает true
336 Возвращает false
```

<a id="sym-1164217"></a>

## FAnimNode_BlendSpacePlayer::SetBlendSpace

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_BlendSpacePlayer.cpp, строка 339 · function

```
bool FAnimNode_BlendSpacePlayer::SetBlendSpace(UBlendSpace * InBlendSpace)
```

AST · строки 339–343

```
341 Записывает в BlendSpace значение InBlendSpace
342 Возвращает true
```

<a id="sym-1164218"></a>

## FAnimNode_BlendSpacePlayer::GetPosition

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_BlendSpacePlayer.cpp, строка 345 · function

```
FVector FAnimNode_BlendSpacePlayer::GetPosition() const
```

AST с фрагментами · строки 345–348

```
347 Возвращает FVector(GET_ANIM_NODE_DATA(float, X), GET_ANIM_NODE_DATA(float, Y), 0.0f)
```

<a id="sym-1164219"></a>

## FAnimNode_BlendSpacePlayer::SetPosition

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_BlendSpacePlayer.cpp, строка 350 · function

```
bool FAnimNode_BlendSpacePlayer::SetPosition(FVector InPosition)
```

AST с фрагментами · строки 350–370

```
352 Ветка препроцессора — #if WITH_EDITORONLY_DATA
353   Записывает в X значение static_cast<float>(InPosition[0])
354   Записывает в Y значение static_cast<float>(InPosition[1])
355   Фрагмент с неоднозначным синтаксисом — GET_MUTABLE_ANIM_NODE_DATA(float, X) =
355   Вызывает static_cast<float>(InPosition[0])
356   Фрагмент с неоднозначным синтаксисом — GET_MUTABLE_ANIM_NODE_DATA(float, Y) =
356   Вызывает static_cast<float>(InPosition[1])
359 Объявляет — float* XPtr = GET_INSTANCE_ANIM_NODE_DATA_PTR(float, X);
360 Объявляет — float* YPtr = GET_INSTANCE_ANIM_NODE_DATA_PTR(float, Y);
362 Если (XPtr && YPtr)
364   Записывает в *XPtr значение static_cast<float>(InPosition[0])
365   Записывает в *YPtr значение static_cast<float>(InPosition[1])
366   Возвращает true
369 Возвращает false
```

<a id="sym-1164220"></a>

## FAnimNode_BlendSpacePlayer::GetPlayRate

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_BlendSpacePlayer.cpp, строка 373 · function

```
float FAnimNode_BlendSpacePlayer::GetPlayRate() const
```

Возвращает результат GET_ANIM_NODE_DATA с аргументами float, PlayRate. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST с фрагментами · строки 373–376

```
375 Возвращает GET_ANIM_NODE_DATA(float, PlayRate)
```

<a id="sym-1164221"></a>

## FAnimNode_BlendSpacePlayer::SetPlayRate

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_BlendSpacePlayer.cpp, строка 378 · function

```
bool FAnimNode_BlendSpacePlayer::SetPlayRate(float InPlayRate)
```

AST с фрагментами · строки 378–392

```
380 Ветка препроцессора — #if WITH_EDITORONLY_DATA
381   Записывает в PlayRate значение InPlayRate
382   Фрагмент с неоднозначным синтаксисом — GET_MUTABLE_ANIM_NODE_DATA(float, PlayRate) =
382   Операция — InPlayRate
385 Если (float* PlayRatePtr = GET_INSTANCE_ANIM_NODE_DATA_PTR(float, PlayRate))
387   Записывает в *PlayRatePtr значение InPlayRate
388   Возвращает true
391 Возвращает false
```

<a id="sym-1164222"></a>

## FAnimNode_BlendSpacePlayer::IsLooping

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_BlendSpacePlayer.cpp, строка 394 · function

```
bool FAnimNode_BlendSpacePlayer::IsLooping() const
```

Возвращает результат GET_ANIM_NODE_DATA с аргументами bool, bLoop. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST с фрагментами · строки 394–397

```
396 Возвращает GET_ANIM_NODE_DATA(bool, bLoop)
```

<a id="sym-1164223"></a>

## FAnimNode_BlendSpacePlayer::SetLoop

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_BlendSpacePlayer.cpp, строка 399 · function

```
bool FAnimNode_BlendSpacePlayer::SetLoop(bool bInLoop)
```

AST с фрагментами · строки 399–413

```
401 Ветка препроцессора — #if WITH_EDITORONLY_DATA
402   Записывает в bLoop значение bInLoop
403   Фрагмент с неоднозначным синтаксисом — GET_MUTABLE_ANIM_NODE_DATA(bool, bLoop) =
403   Операция — bInLoop
406 Если (bool* bLoopPtr = GET_INSTANCE_ANIM_NODE_DATA_PTR(bool, bLoop))
408   Записывает в *bLoopPtr значение bInLoop
409   Возвращает true
412 Возвращает false
```

<a id="sym-1164224"></a>

## FAnimNode_BlendSpacePlayer::ShouldResetPlayTimeWhenBlendSpaceChanges

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_BlendSpacePlayer.cpp, строка 415 · function

```
bool FAnimNode_BlendSpacePlayer::ShouldResetPlayTimeWhenBlendSpaceChanges() const
```

Возвращает результат GET_ANIM_NODE_DATA с аргументами bool, bResetPlayTimeWhenBlendSpaceChanges. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST с фрагментами · строки 415–418

```
417 Возвращает GET_ANIM_NODE_DATA(bool, bResetPlayTimeWhenBlendSpaceChanges)
```

<a id="sym-1164225"></a>

## FAnimNode_BlendSpacePlayer::GetStartPosition

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_BlendSpacePlayer.cpp, строка 420 · function

```
float FAnimNode_BlendSpacePlayer::GetStartPosition() const
```

Возвращает результат GET_ANIM_NODE_DATA с аргументами float, StartPosition. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST с фрагментами · строки 420–423

```
422 Возвращает GET_ANIM_NODE_DATA(float, StartPosition)
```

<a id="sym-1164226"></a>

## FAnimNode_BlendSpacePlayer::GetBlendSpace

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_BlendSpacePlayer.cpp, строка 425 · function

```
UBlendSpace * FAnimNode_BlendSpacePlayer::GetBlendSpace() const
```

AST · строки 425–428

```
427 Возвращает BlendSpace
```

<a id="sym-1164227"></a>

## FAnimNode_CallFunction::OnInitializeAnimInstance

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_CallFunction.cpp, строка 8 · function

```
void FAnimNode_CallFunction::OnInitializeAnimInstance(const FAnimInstanceProxy * InProxy,const UAnimInstance * InAnimInstance)
```

AST · строки 8–12

```
10 Вызывает Counter.Reset()
11 Записывает в CurrentWeight значение 0.0f
```

<a id="sym-1164228"></a>

## FAnimNode_CallFunction::GatherDebugData

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_CallFunction.cpp, строка 14 · function

```
void FAnimNode_CallFunction::GatherDebugData(FNodeDebugData & DebugData)
```

AST · строки 14–19

```
16 Вызывает DebugData.AddDebugItem(TEXT("CallFunction"))
18 Вызывает Source.GatherDebugData(DebugData)
```

<a id="sym-1164229"></a>

## FAnimNode_CallFunction::CallFunctionFromCallSite

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_CallFunction.cpp, строка 21 · function

```
void FAnimNode_CallFunction::CallFunctionFromCallSite(EAnimFunctionCallSite InCallSite,const FAnimationBaseContext & InContext) const
```

AST · строки 21–27

```
23 Если (CallSite == InCallSite)
25   Вызывает GetFunction().Call(InContext.AnimInstanceProxy->GetAnimInstanceObject())
```

<a id="sym-1164230"></a>

## FAnimNode_CallFunction::Update_AnyThread

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_CallFunction.cpp, строка 29 · function

```
void FAnimNode_CallFunction::Update_AnyThread(const FAnimationUpdateContext & InContext)
```

AST · строки 29–68

```
31 Вызывает CallFunctionFromCallSite(EAnimFunctionCallSite::OnUpdate, InContext)
33 Объявляет — bool bBecameRelevant = false;
34 Если (!Counter.HasEverBeenUpdated() || !Counter.WasSynchronizedCounter(InContext.AnimInstanceProxy->GetUpdateCounter()))
36   Записывает в bBecameRelevant значение true
37   Записывает в CurrentWeight значение 0.0f
38   Вызывает CallFunctionFromCallSite(EAnimFunctionCallSite::OnBecomeRelevant, InContext)
41 Объявляет — const float NewWeight = InContext.GetFinalBlendWeight();
42 Если (FAnimWeight::IsFullWeight(CurrentWeight) && !FAnimWeight::IsFullWeight(NewWeight))
44   Вызывает CallFunctionFromCallSite(EAnimFunctionCallSite::OnStartedBlendingOut, InContext)
47 Если (!FAnimWeight::IsRelevant(CurrentWeight) && FAnimWeight::IsRelevant(NewWeight))
49   Вызывает CallFunctionFromCallSite(EAnimFunctionCallSite::OnStartedBlendingIn, InContext)
52 Если (!FAnimWeight::IsFullWeight(CurrentWeight) && FAnimWeight::IsFullWeight(NewWeight))
54   Вызывает CallFunctionFromCallSite(EAnimFunctionCallSite::OnFinishedBlendingIn, InContext)
57 Вызывает Source.Update(InContext)
59 Если (bBecameRelevant)
61   Вызывает CallFunctionFromCallSite(EAnimFunctionCallSite::OnBecomeRelevantPostRecursion, InContext)
64 Вызывает CallFunctionFromCallSite(EAnimFunctionCallSite::OnUpdatePostRecursion, InContext)
66 Вызывает Counter.SynchronizeWith(InContext.AnimInstanceProxy->GetUpdateCounter())
67 Записывает в CurrentWeight значение NewWeight
```

<a id="sym-1164231"></a>

## FAnimNode_CallFunction::Evaluate_AnyThread

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_CallFunction.cpp, строка 70 · function

```
void FAnimNode_CallFunction::Evaluate_AnyThread(FPoseContext & InContext)
```

AST · строки 70–77

```
72 Вызывает CallFunctionFromCallSite(EAnimFunctionCallSite::OnEvaluate, InContext)
74 Вызывает Source.Evaluate(InContext)
76 Вызывает CallFunctionFromCallSite(EAnimFunctionCallSite::OnEvaluatePostRecursion, InContext)
```

<a id="sym-1164232"></a>

## FAnimNode_CallFunction::Initialize_AnyThread

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_CallFunction.cpp, строка 79 · function

```
void FAnimNode_CallFunction::Initialize_AnyThread(const FAnimationInitializeContext & InContext)
```

AST · строки 79–88

```
81 Записывает в CurrentWeight значение 0.0f
83 Вызывает CallFunctionFromCallSite(EAnimFunctionCallSite::OnInitialize, InContext)
85 Вызывает Source.Initialize(InContext)
87 Вызывает CallFunctionFromCallSite(EAnimFunctionCallSite::OnInitializePostRecursion, InContext)
```

<a id="sym-1164233"></a>

## FAnimNode_CallFunction::CacheBones_AnyThread

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_CallFunction.cpp, строка 90 · function

```
void FAnimNode_CallFunction::CacheBones_AnyThread(const FAnimationCacheBonesContext & Context)
```

Передаёт управление Source.CacheBones с аргументами Context. Сам вызов записан как отдельная инструкция.

AST · строки 90–93

```
92 Вызывает Source.CacheBones(Context)
```

<a id="sym-1164234"></a>

## FAnimNode_CallFunction::GetFunction

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_CallFunction.cpp, строка 95 · function

```
const FAnimNodeFunctionRef & FAnimNode_CallFunction::GetFunction() const
```

Возвращает результат GET_ANIM_NODE_DATA с аргументами FAnimNodeFunctionRef, Function. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 95–98

```
97 Возвращает GET_ANIM_NODE_DATA(FAnimNodeFunctionRef, Function)
```

<a id="sym-1164235"></a>

## FAnimNode_CopyPoseFromMesh::FAnimNode_CopyPoseFromMesh

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_CopyPoseFromMesh.cpp, строка 27 · function

```
FAnimNode_CopyPoseFromMesh::FAnimNode_CopyPoseFromMesh()
```

AST · строки 27–34

```
28 Инициализирует — : SourceMeshComponent(nullptr) , bUseAttachedParent (false) , bCopyCurves (false) , bCopyCustomAttributes(false) , bUseMeshPose (false)
33 Пустое тело функции.
```

<a id="sym-1164236"></a>

## FAnimNode_CopyPoseFromMesh::Initialize_AnyThread

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_CopyPoseFromMesh.cpp, строка 36 · function

```
void FAnimNode_CopyPoseFromMesh::Initialize_AnyThread(const FAnimationInitializeContext & Context)
```

AST с фрагментами · строки 36–43

```
38 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(Initialize_AnyThread)
39 Вызывает FAnimNode_Base::Initialize_AnyThread(Context)
42 Вызывает GetEvaluateGraphExposedInputs().Execute(Context)
```

<a id="sym-1164237"></a>

## FAnimNode_CopyPoseFromMesh::CacheBones_AnyThread

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_CopyPoseFromMesh.cpp, строка 45 · function

```
void FAnimNode_CopyPoseFromMesh::CacheBones_AnyThread(const FAnimationCacheBonesContext & Context)
```

Текст тела в диапазоне Ctags · строки 45–49

```
47 Строка реализации — DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(CacheBones_AnyThread)
```

<a id="sym-1164238"></a>

## FAnimNode_CopyPoseFromMesh::RefreshMeshComponent

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_CopyPoseFromMesh.cpp, строка 51 · function

```
void FAnimNode_CopyPoseFromMesh::RefreshMeshComponent(USkeletalMeshComponent * TargetMeshComponent)
```

AST · строки 51–132

```
53 Объявляет — auto ResetMeshComponent = [this](USkeletalMeshComponent* InMeshComponent, USkeletalMeshComponent* InTargetMeshComponent) { // If our source is running under leader-pose, then get bone data from there if (bTestLeaderPoseEarly && InMeshComponent) { if (USkeletalMeshComponent* LeaderPoseComponent = Cast<USkeletalMeshComponent>(InMeshComponent->LeaderPoseComponent.Get())) { InMeshComponent = LeaderPoseComponent; } } USkeletalMeshComponent* CurrentMeshComponent = CurrentlyUsedSourceMeshComponent.Get(); // if current mesh exists, but not same as input mesh if (CurrentMeshComponent) { // if component has been changed, reinitialize if (CurrentMeshComponent != InMeshComponent) { ReinitializeMeshComponent(InMeshComponent, InTargetMeshComponent); } // if component is still same but mesh has been changed, we have to reinitialize else if (CurrentMeshComponent->GetSkeletalMeshAsset() != CurrentlyUsedSourceMesh.Get()) { ReinitializeMeshComponent(InMeshComponent, InTargetMeshComponent); } else if (InTargetMeshComponent) { // see if target mesh has changed if (InTargetMeshComponent->GetSkeletalMeshAsset() != CurrentlyUsedTargetMesh.Get()) { ReinitializeMeshComponent(InMeshComponent, InTargetMeshComponent); } } } // if not valid, but input mesh is else if (!CurrentMeshComponent && InMeshComponent) { ReinitializeMeshComponent(InMeshComponent, InTargetMeshComponent); } };
95 Если (SourceMeshComponent.IsValid())
97   Вызывает ResetMeshComponent(SourceMeshComponent.Get(), TargetMeshComponent)
99 Иначе
99   Если (bUseAttachedParent)
101     Если (TargetMeshComponent)
104       Объявляет — USkeletalMeshComponent* ParentMeshComponent = nullptr;
105       Цикл — for (USceneComponent* AttachParentComp = TargetMeshComponent->GetAttachParent(); AttachParentComp != nullptr; AttachParentComp = AttachParentComp->GetAttachParent())
107         Записывает в ParentMeshComponent значение Cast<USkeletalMeshComponent>(AttachParentComp)
108         Если (ParentMeshComponent)
110           Выходит из ближайшего цикла или switch — break;
114       Если (ParentMeshComponent)
116         Вызывает ResetMeshComponent(ParentMeshComponent, TargetMeshComponent)
118       Иначе
120         Вызывает CurrentlyUsedSourceMeshComponent.Reset()
123     Иначе
125       Вызывает CurrentlyUsedSourceMeshComponent.Reset()
128   Иначе
130     Вызывает CurrentlyUsedSourceMeshComponent.Reset()
```

<a id="sym-1164239"></a>

## FAnimNode_CopyPoseFromMesh::RefreshMeshComponent::__anon2ec006c70202

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_CopyPoseFromMesh.cpp, строка 54 · function

```
FAnimNode_CopyPoseFromMesh::RefreshMeshComponent::__anon2ec006c70202(USkeletalMeshComponent* InMeshComponent, USkeletalMeshComponent* InTargetMeshComponent)
```

Лямбда AST · строки 54–93

```
53 Захват лямбды — [this]
56 Если (bTestLeaderPoseEarly && InMeshComponent)
58   Если (USkeletalMeshComponent* LeaderPoseComponent = Cast<USkeletalMeshComponent>(InMeshComponent->LeaderPoseComponent.Get()))
60     Записывает в InMeshComponent значение LeaderPoseComponent
64 Объявляет — USkeletalMeshComponent* CurrentMeshComponent = CurrentlyUsedSourceMeshComponent.Get();
67 Если (CurrentMeshComponent)
70   Если (CurrentMeshComponent != InMeshComponent)
72     Вызывает ReinitializeMeshComponent(InMeshComponent, InTargetMeshComponent)
75   Иначе
75     Если (CurrentMeshComponent->GetSkeletalMeshAsset() != CurrentlyUsedSourceMesh.Get())
77       Вызывает ReinitializeMeshComponent(InMeshComponent, InTargetMeshComponent)
79     Иначе
79       Если (InTargetMeshComponent)
82         Если (InTargetMeshComponent->GetSkeletalMeshAsset() != CurrentlyUsedTargetMesh.Get())
84           Вызывает ReinitializeMeshComponent(InMeshComponent, InTargetMeshComponent)
89 Иначе
89   Если (!CurrentMeshComponent && InMeshComponent)
91     Вызывает ReinitializeMeshComponent(InMeshComponent, InTargetMeshComponent)
```

<a id="sym-1164240"></a>

## FAnimNode_CopyPoseFromMesh::PreUpdate

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_CopyPoseFromMesh.cpp, строка 134 · function

```
void FAnimNode_CopyPoseFromMesh::PreUpdate(const UAnimInstance * InAnimInstance)
```

AST · строки 134–204

```
136 Вызывает QUICK_SCOPE_CYCLE_COUNTER(FAnimNode_CopyPoseFromMesh_PreUpdate)
138 Вызывает RefreshMeshComponent(InAnimInstance->GetSkelMeshComponent())
140 Объявляет — USkeletalMeshComponent* CurrentMeshComponent = CurrentlyUsedSourceMeshComponent.IsValid() ? CurrentlyUsedSourceMeshComponent.Get() : nullptr;
142 Если (CurrentMeshComponent && CurrentMeshComponent->GetSkeletalMeshAsset() && CurrentMeshComponent->IsRegistered())
144   Если (!bTestLeaderPoseEarly)
147     Если (USkeletalMeshComponent* LeaderPoseComponent = Cast<USkeletalMeshComponent>(CurrentMeshComponent->LeaderPoseComponent.Get()))
149       Записывает в CurrentMeshComponent значение LeaderPoseComponent
154   Если (CurrentMeshComponent->GetSkeletalMeshAsset() && CurrentMeshComponent->IsRegistered())
156     Объявляет — const bool bUROInSync = CurrentMeshComponent->ShouldUseUpdateRateOptimizations() && CurrentMeshComponent->AnimUpdateRateParams != nullptr && CurrentMeshComponent->AnimUpdateRateParams == InAnimInstance->GetSkelMeshComponent()->AnimUpdateRateParams;
157     Объявляет — const bool bUsingExternalInterpolation = CurrentMeshComponent->IsUsingExternalInterpolation();
158     Объявляет — const TArray<FTransform>& CachedComponentSpaceTransforms = CurrentMeshComponent->GetCachedComponentSpaceTransforms();
159     Объявляет — const bool bArraySizesMatch = CachedComponentSpaceTransforms.Num() == CurrentMeshComponent->GetComponentSpaceTransforms().Num();
162     Вызывает SourceMeshTransformArray.Reset()
163     Вызывает SourceMeshTransformArray.Append((bUROInSync || bUsingExternalInterpolation) && bArraySizesMatch ? CachedComponentSpaceTransforms : CurrentMeshComponent->GetComponentSpaceTransforms())
165     Если (UE::Anim::bUseSafeMeshPoseIndices)
167       Записывает в SourceMeshValidMeshPoseTransforms значение CurrentMeshComponent->GetValidMeshPoseTransforms()
171     Записывает в CurrentlyUsedMesh значение CurrentMeshComponent->GetSkeletalMeshAsset()
173     Если (bCopyCurves)
175       Если (CurrentMeshComponent->bEnableAnimation == false)
179         Вызывает SourceCurves.CopyFrom(CurrentMeshComponent->GetAnimCurves())
181       Иначе
181         Если (UAnimInstance* SourceAnimInstance = CurrentMeshComponent->GetAnimInstance())
185           Объявляет — const TMap<FName, float>& AnimCurveList = SourceAnimInstance->GetAnimationCurveList(EAnimCurveType::AttributeCurve);
186           Вызывает UE::Anim::FCurveUtils::BuildUnsorted(SourceCurves, AnimCurveList)
188         Иначе
190           Вызывает SourceCurves.Empty()
194     Если (bCopyCustomAttributes)
196       Вызывает SourceCustomAttributes.CopyFrom(CurrentMeshComponent->GetCustomAttributes())
199   Иначе
201     Вызывает CurrentlyUsedMesh.Reset()
```

<a id="sym-1164241"></a>

## FAnimNode_CopyPoseFromMesh::Update_AnyThread

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_CopyPoseFromMesh.cpp, строка 206 · function

```
void FAnimNode_CopyPoseFromMesh::Update_AnyThread(const FAnimationUpdateContext & Context)
```

AST с фрагментами · строки 206–215

```
208 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(Update_AnyThread)
211 Вызывает GetEvaluateGraphExposedInputs().Execute(Context)
213 Вызывает TRACE_ANIM_NODE_VALUE(Context, TEXT("Component"), *GetNameSafe(CurrentlyUsedSourceMeshComponent.IsValid() ? CurrentlyUsedSourceMeshComponent.Get() : nullptr))
214 Вызывает TRACE_ANIM_NODE_VALUE(Context, TEXT("Mesh"), *GetNameSafe(CurrentlyUsedSourceMeshComponent.IsValid() ? CurrentlyUsedSourceMeshComponent.Get()->GetSkeletalMeshAsset() : nullptr))
```

<a id="sym-1164242"></a>

## FAnimNode_CopyPoseFromMesh::Evaluate_AnyThread

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_CopyPoseFromMesh.cpp, строка 217 · function

```
void FAnimNode_CopyPoseFromMesh::Evaluate_AnyThread(FPoseContext & Output)
```

AST с фрагментами · строки 217–290

```
219 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(Evaluate_AnyThread)
220 Вызывает ANIM_MT_SCOPE_CYCLE_COUNTER_VERBOSE(CopyPoseFromMesh, !IsInGameThread())
222 Объявляет — FCompactPose& OutPose = Output.Pose;
223 Вызывает OutPose.ResetToRefPose()
224 Объявляет — USkeletalMesh* CurrentMesh = CurrentlyUsedMesh.IsValid() ? CurrentlyUsedMesh.Get() : nullptr;
225 Если (SourceMeshTransformArray.Num() > 0 && CurrentMesh)
227   Объявляет — const FBoneContainer& RequiredBones = OutPose.GetBoneContainer();
229   Если (bUseMeshPose)
231     Объявляет — FCSPose<FCompactPose> MeshPoses;
232     Вызывает MeshPoses.InitPose(OutPose)
234     Перебор — for (FCompactPoseBoneIndex PoseBoneIndex : OutPose.ForEachBoneIndex())
236       Объявляет — const FMeshPoseBoneIndex MeshBoneIndex = RequiredBones.MakeMeshPoseIndex(PoseBoneIndex);
237       Объявляет — const int32* Value = BoneMapToSource.Find(MeshBoneIndex.GetInt());
238       Если (Value && SourceMeshTransformArray.IsValidIndex(*Value))
240         Если ((!UE::Anim::bUseSafeMeshPoseIndices || (SourceMeshValidMeshPoseTransforms.IsValidIndex(*Value) && SourceMeshValidMeshPoseTransforms[*Value])))
242           Объявляет — const int32 SourceBoneIndex = *Value;
243           Вызывает MeshPoses.SetComponentSpaceTransform(PoseBoneIndex, SourceMeshTransformArray[SourceBoneIndex])
248     Вызывает FCSPose<FCompactPose>::ConvertComponentPosesToLocalPosesSafe(MeshPoses, OutPose)
250   Иначе
252     Перебор — for (FCompactPoseBoneIndex PoseBoneIndex : OutPose.ForEachBoneIndex())
254       Объявляет — const FMeshPoseBoneIndex MeshBoneIndex = RequiredBones.MakeMeshPoseIndex(PoseBoneIndex);
255       Объявляет — const int32* Value = BoneMapToSource.Find(MeshBoneIndex.GetInt());
256       Если (Value && SourceMeshTransformArray.IsValidIndex(*Value))
258         Если ((!UE::Anim::bUseSafeMeshPoseIndices || (SourceMeshValidMeshPoseTransforms.IsValidIndex(*Value) && SourceMeshValidMeshPoseTransforms[*Value])))
260           Объявляет — const int32 SourceBoneIndex = *Value;
261           Объявляет — const int32 ParentIndex = CurrentMesh->GetRefSkeleton().GetParentIndex(SourceBoneIndex);
262           Объявляет — const FCompactPoseBoneIndex MyParentIndex = RequiredBones.GetParentBoneIndex(PoseBoneIndex);
264           Если (SourceMeshTransformArray.IsValidIndex(ParentIndex) && MyParentIndex != INDEX_NONE)
266             Объявляет — const FTransform& ParentTransform = SourceMeshTransformArray[ParentIndex];
267             Объявляет — const FTransform& ChildTransform = SourceMeshTransformArray[SourceBoneIndex];
268             Записывает в OutPose[PoseBoneIndex] значение ChildTransform.GetRelativeTransform(ParentTransform)
270           Иначе
272             Записывает в OutPose[PoseBoneIndex] значение SourceMeshTransformArray[SourceBoneIndex]
280 Если (bCopyCurves)
282   Вызывает Output.Curve.CopyFrom(SourceCurves)
285 Если (bCopyCustomAttributes)
287   Объявляет — const FBoneContainer& RequiredBones = OutPose.GetBoneContainer();
288   Вызывает UE::Anim::Attributes::CopyAndRemapAttributes(SourceCustomAttributes, Output.CustomAttributes, SourceBoneToTarget, RequiredBones)
```

<a id="sym-1164243"></a>

## FAnimNode_CopyPoseFromMesh::GatherDebugData

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_CopyPoseFromMesh.cpp, строка 292 · function

```
void FAnimNode_CopyPoseFromMesh::GatherDebugData(FNodeDebugData & DebugData)
```

AST с фрагментами · строки 292–299

```
294 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(GatherDebugData)
295 Объявляет — FString DebugLine = DebugData.GetNodeName(this);
297 Обновляет DebugLine операцией += с FString::Printf(TEXT("('%s')"), *GetNameSafe(CurrentlyUsedSourceMeshComponent.IsValid() ? CurrentlyUsedSourceMeshComponent.Get()->GetSkeletalMeshAsset() : nullptr))
298 Вызывает DebugData.AddDebugItem(DebugLine, true)
```

<a id="sym-1164244"></a>

## FAnimNode_CopyPoseFromMesh::ReinitializeMeshComponent

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_CopyPoseFromMesh.cpp, строка 301 · function

```
void FAnimNode_CopyPoseFromMesh::ReinitializeMeshComponent(USkeletalMeshComponent * NewSourceMeshComponent,USkeletalMeshComponent * TargetMeshComponent)
```

AST · строки 301–352

```
303 Вызывает CurrentlyUsedSourceMeshComponent.Reset()
305 Вызывает CurrentlyUsedSourceMesh.Reset()
306 Вызывает CurrentlyUsedTargetMesh.Reset()
307 Вызывает BoneMapToSource.Reset()
309 Если (TargetMeshComponent && IsValid(NewSourceMeshComponent) && NewSourceMeshComponent->GetSkeletalMeshAsset())
311   Объявляет — USkeletalMesh* SourceSkelMesh = NewSourceMeshComponent->GetSkeletalMeshAsset();
312   Объявляет — USkeletalMesh* TargetSkelMesh = TargetMeshComponent->GetSkeletalMeshAsset();
314   Если (IsValid(SourceSkelMesh) && !SourceSkelMesh->HasAnyFlags(RF_NeedPostLoad) && IsValid(TargetSkelMesh) && !TargetSkelMesh->HasAnyFlags(RF_NeedPostLoad))
317     Записывает в CurrentlyUsedSourceMeshComponent значение NewSourceMeshComponent
318     Записывает в CurrentlyUsedSourceMesh значение SourceSkelMesh
319     Записывает в CurrentlyUsedTargetMesh значение TargetSkelMesh
321     Если (SourceSkelMesh == TargetSkelMesh)
323       Цикл — for(int32 ComponentSpaceBoneId = 0; ComponentSpaceBoneId < SourceSkelMesh->GetRefSkeleton().GetNum(); ++ComponentSpaceBoneId)
325         Вызывает BoneMapToSource.Add(ComponentSpaceBoneId, ComponentSpaceBoneId)
328     Иначе
330       Объявляет — const int32 SplitBoneIndex = (RootBoneToCopy != NAME_Name)? TargetSkelMesh->GetRefSkeleton().FindBoneIndex(RootBoneToCopy) : INDEX_NONE;
331       Цикл — for (int32 ComponentSpaceBoneId = 0; ComponentSpaceBoneId < TargetSkelMesh->GetRefSkeleton().GetNum(); ++ComponentSpaceBoneId)
333         Если (SplitBoneIndex == INDEX_NONE || ComponentSpaceBoneId == SplitBoneIndex || TargetSkelMesh->GetRefSkeleton().BoneIsChildOf(ComponentSpaceBoneId, SplitBoneIndex))
336           Объявляет — FName BoneName = TargetSkelMesh->GetRefSkeleton().GetBoneName(ComponentSpaceBoneId);
337           Вызывает BoneMapToSource.Add(ComponentSpaceBoneId, SourceSkelMesh->GetRefSkeleton().FindBoneIndex(BoneName))
342     Если (bCopyCustomAttributes)
344       Вызывает SourceBoneToTarget.Reserve(BoneMapToSource.Num())
345       Вызывает Algo::Transform(BoneMapToSource, SourceBoneToTarget, [](const TPair<int32, int32>& Pair) { return TPair<int32, int32>(Pair.Value, Pair.Key); })
```

<a id="sym-1164245"></a>

## FAnimNode_CopyPoseFromMesh::ReinitializeMeshComponent::__anon2ec006c70302

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_CopyPoseFromMesh.cpp, строка 346 · function

```
FAnimNode_CopyPoseFromMesh::ReinitializeMeshComponent::__anon2ec006c70302(const TPair<int32, int32>& Pair)
```

Лямбда AST · строки 346–348

```
345 Захват лямбды — []
347 Возвращает TPair<int32, int32>(Pair.Value, Pair.Key)
```

<a id="sym-1164246"></a>

## FAnimNode_CurveSource::FAnimNode_CurveSource

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_CurveSource.cpp, строка 14 · function

```
FAnimNode_CurveSource::FAnimNode_CurveSource()
```

AST · строки 14–18

```
15 Инициализирует — : SourceBinding(ICurveSourceInterface::DefaultBinding) , Alpha(1.0f)
17 Пустое тело функции.
```

<a id="sym-1164247"></a>

## FAnimNode_CurveSource::PreUpdate

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_CurveSource.cpp, строка 20 · function

```
void FAnimNode_CurveSource::PreUpdate(const UAnimInstance * AnimInstance)
```

AST · строки 20–72

```
26 Если (CurveSource.GetObject() == nullptr || Cast<ICurveSourceInterface>(CurveSource.GetObject())->Execute_GetBindingName(CurveSource.GetObject()) != SourceBinding)
28   Объявляет — ICurveSourceInterface* PotentialCurveSource = nullptr;
30   Объявляет — auto IsSpecifiedCurveSource = [&PotentialCurveSource](UObject* InObject, const FName& InSourceBinding, TScriptInterface<ICurveSourceInterface>& InOutCurveSource) { PotentialCurveSource = Cast<ICurveSourceInterface>(InObject); if (PotentialCurveSource && PotentialCurveSource->Execute_GetBindingName(InObject) == InSourceBinding) { InOutCurveSource.SetObject(InObject); InOutCurveSource.SetInterface(PotentialCurveSource); return true; } return false; };
43   Объявляет — AActor* Actor = AnimInstance->GetOwningActor();
44   Если (Actor)
47     Если (IsSpecifiedCurveSource(Actor, SourceBinding, CurveSource))
49       Завершает вызов без значения
52     Цикл — for (TFieldIterator<FObjectProperty> PropertyIt(Actor->GetClass(), EFieldIteratorFlags::IncludeSuper); PropertyIt; ++PropertyIt)
54       Объявляет — FObjectProperty* ObjProp = *PropertyIt;
55       Объявляет — UActorComponent* ActorComponent = Cast<UActorComponent>(ObjProp->GetObjectPropertyValue(ObjProp->ContainerPtrToValuePtr<void>(Actor)));
56       Если (IsSpecifiedCurveSource(ActorComponent, SourceBinding, CurveSource))
58         Завершает вызов без значения
62     Объявляет — const TSet<UActorComponent*>& ActorOwnedComponents = Actor->GetComponents();
63     Перебор — for (UActorComponent* OwnedComponent : ActorOwnedComponents)
65       Если (IsSpecifiedCurveSource(OwnedComponent, SourceBinding, CurveSource))
67         Завершает вызов без значения
```

<a id="sym-1164248"></a>

## FAnimNode_CurveSource::PreUpdate::__anon7028a36a0102

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_CurveSource.cpp, строка 31 · function

```
FAnimNode_CurveSource::PreUpdate::__anon7028a36a0102(UObject* InObject, const FName& InSourceBinding, TScriptInterface<ICurveSourceInterface>& InOutCurveSource)
```

Лямбда AST · строки 31–41

```
30 Захват лямбды — [&PotentialCurveSource]
32 Записывает в PotentialCurveSource значение Cast<ICurveSourceInterface>(InObject)
33 Если (PotentialCurveSource && PotentialCurveSource->Execute_GetBindingName(InObject) == InSourceBinding)
35   Вызывает InOutCurveSource.SetObject(InObject)
36   Вызывает InOutCurveSource.SetInterface(PotentialCurveSource)
37   Возвращает true
40 Возвращает false
```

<a id="sym-1164249"></a>

## FAnimNode_CurveSource::Evaluate_AnyThread

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_CurveSource.cpp, строка 80 · function

```
void FAnimNode_CurveSource::Evaluate_AnyThread(FPoseContext & Output)
```

AST с фрагментами · строки 80–115

```
82 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(Evaluate_AnyThread)
83 Вызывает ANIM_MT_SCOPE_CYCLE_COUNTER_VERBOSE(CurveSource, !IsInGameThread())
85 Вызывает SourcePose.Evaluate(Output)
87 Если (CurveSource.GetInterface() != nullptr)
89   Объявляет — TArray<FNamedCurveValue>& NamedCurveValues = FExternalCurveScratchArea::Get().NamedCurveValues;
90   Вызывает NamedCurveValues.Reset()
91   Вызывает CurveSource->Execute_GetCurves(CurveSource.GetObject(), NamedCurveValues)
93   Объявляет — const float ClampedAlpha = FMath::Clamp(Alpha, 0.0f, 1.0f);
95   Объявляет — FBlendedCurve Curve;
96   Вызывает UE::Anim::FCurveUtils::BuildUnsorted(Curve, NamedCurveValues.Num(), [&NamedCurveValues](int32 InCurveIndex) { return NamedCurveValues[InCurveIndex].Name; }, [&NamedCurveValues](int32 InCurveIndex) { return NamedCurveValues[InCurveIndex].Value; })
106   Ветка препроцессора — #if ANIM_TRACE_ENABLED
107     Перебор — for (FNamedCurveValue NamedValue : NamedCurveValues)
109       Вызывает TRACE_ANIM_NODE_VALUE(Output, *NamedValue.Name.ToString(), NamedValue.Value)
113   Вызывает Output.Curve.LerpToValid(Curve, ClampedAlpha)
```

<a id="sym-1164250"></a>

## FAnimNode_CurveSource::Evaluate_AnyThread::__anon7028a36a0202

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_CurveSource.cpp, строка 98 · function

```
FAnimNode_CurveSource::Evaluate_AnyThread::__anon7028a36a0202(int32 InCurveIndex)
```

Лямбда AST · строки 98–100

```
97 Захват лямбды — [&NamedCurveValues]
99 Возвращает NamedCurveValues[InCurveIndex].Name
```

<a id="sym-1164251"></a>

## FAnimNode_CurveSource::Evaluate_AnyThread::__anon7028a36a0302

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_CurveSource.cpp, строка 102 · function

```
FAnimNode_CurveSource::Evaluate_AnyThread::__anon7028a36a0302(int32 InCurveIndex)
```

Лямбда AST · строки 102–104

```
101 Захват лямбды — [&NamedCurveValues]
103 Возвращает NamedCurveValues[InCurveIndex].Value
```

<a id="sym-1164252"></a>

## FAnimNode_CurveSource::Update_AnyThread

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_CurveSource.cpp, строка 117 · function

```
void FAnimNode_CurveSource::Update_AnyThread(const FAnimationUpdateContext & Context)
```

AST с фрагментами · строки 117–123

```
119 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(Update_AnyThread)
121 Вызывает GetEvaluateGraphExposedInputs().Execute(Context)
122 Вызывает SourcePose.Update(Context)
```

<a id="sym-1164253"></a>

## FAnimNode_CurveSource::Initialize_AnyThread

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_CurveSource.cpp, строка 125 · function

```
void FAnimNode_CurveSource::Initialize_AnyThread(const FAnimationInitializeContext & Context)
```

AST с фрагментами · строки 125–130

```
127 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(Initialize_AnyThread)
128 Вызывает FAnimNode_Base::Initialize_AnyThread(Context)
129 Вызывает SourcePose.Initialize(Context)
```

<a id="sym-1164254"></a>

## FAnimNode_CurveSource::CacheBones_AnyThread

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_CurveSource.cpp, строка 132 · function

```
void FAnimNode_CurveSource::CacheBones_AnyThread(const FAnimationCacheBonesContext & Context)
```

AST с фрагментами · строки 132–137

```
134 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(CacheBones_AnyThread)
135 Вызывает FAnimNode_Base::CacheBones_AnyThread(Context)
136 Вызывает SourcePose.CacheBones(Context)
```

<a id="sym-1164255"></a>

## FAnimNode_CurveSource::GatherDebugData

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_CurveSource.cpp, строка 139 · function

```
void FAnimNode_CurveSource::GatherDebugData(FNodeDebugData & DebugData)
```

AST с фрагментами · строки 139–144

```
141 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(GatherDebugData)
142 Вызывает FAnimNode_Base::GatherDebugData(DebugData)
143 Вызывает SourcePose.GatherDebugData(DebugData.BranchFlow(1.f))
```

<a id="sym-1164256"></a>

## FAnimNode_LayeredBoneBlend::Initialize_AnyThread

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_LayeredBoneBlend.cpp, строка 15 · function

```
void FAnimNode_LayeredBoneBlend::Initialize_AnyThread(const FAnimationInitializeContext & Context)
```

AST с фрагментами · строки 15–33

```
17 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(Initialize_AnyThread)
18 Вызывает FAnimNode_Base::Initialize_AnyThread(Context)
20 Объявляет — const int NumPoses = BlendPoses.Num();
21 Вызывает checkSlow(BlendWeights.Num() == NumPoses)
24 Вызывает BasePose.Initialize(Context)
26 Если (NumPoses > 0)
28   Цикл — for (int32 ChildIndex = 0; ChildIndex < NumPoses; ++ChildIndex)
30     Вызывает BlendPoses[ChildIndex].Initialize(Context)
```

<a id="sym-1164257"></a>

## FAnimNode_LayeredBoneBlend::SyncBlendMasksAndLayers

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_LayeredBoneBlend.cpp, строка 35 · function

```
void FAnimNode_LayeredBoneBlend::SyncBlendMasksAndLayers()
```

AST · строки 35–47

```
37 Если (BlendMode == ELayeredBoneBlendMode::BlendMask)
39   Вызывает BlendMasks.SetNum(BlendPoses.Num())
40   Вызывает LayerSetup.Reset()
42 Иначе
44   Вызывает BlendMasks.Reset()
45   Вызывает LayerSetup.SetNum(BlendPoses.Num())
```

<a id="sym-1164258"></a>

## FAnimNode_LayeredBoneBlend::RebuildPerBoneBlendWeights

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_LayeredBoneBlend.cpp, строка 49 · function

```
void FAnimNode_LayeredBoneBlend::RebuildPerBoneBlendWeights(const USkeleton * InSkeleton)
```

AST · строки 49–65

```
51 Если (InSkeleton)
53   Если (BlendMode == ELayeredBoneBlendMode::BranchFilter)
55     Вызывает FAnimationRuntime::CreateMaskWeights(PerBoneBlendWeights, LayerSetup, InSkeleton)
57   Иначе
59     Вызывает FAnimationRuntime::CreateMaskWeights(PerBoneBlendWeights, BlendMasks, InSkeleton)
62   Записывает в SkeletonGuid значение InSkeleton->GetGuid()
63   Записывает в VirtualBoneGuid значение InSkeleton->GetVirtualBoneGuid()
```

<a id="sym-1164259"></a>

## FAnimNode_LayeredBoneBlend::ArePerBoneBlendWeightsValid

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_LayeredBoneBlend.cpp, строка 67 · function

```
bool FAnimNode_LayeredBoneBlend::ArePerBoneBlendWeightsValid(const USkeleton * InSkeleton) const
```

AST · строки 67–70

```
69 Возвращает (InSkeleton != nullptr && InSkeleton->GetGuid() == SkeletonGuid && InSkeleton->GetVirtualBoneGuid() == VirtualBoneGuid)
```

<a id="sym-1164260"></a>

## FAnimNode_LayeredBoneBlend::UpdateCachedBoneData

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_LayeredBoneBlend.cpp, строка 72 · function

```
void FAnimNode_LayeredBoneBlend::UpdateCachedBoneData(const FBoneContainer & RequiredBones,const USkeleton * Skeleton)
```

AST · строки 72–134

```
74 Если (RequiredBones.GetSerialNumber() == RequiredBonesSerialNumber)
76   Завершает вызов без значения
79 Если (!ArePerBoneBlendWeightsValid(Skeleton))
81   Вызывает RebuildPerBoneBlendWeights(Skeleton)
85 Объявляет — const TArray<FBoneIndexType>& RequiredBoneIndices = RequiredBones.GetBoneIndicesArray();
86 Объявляет — const int32 NumRequiredBones = RequiredBoneIndices.Num();
87 Вызывает DesiredBoneBlendWeights.SetNumZeroed(NumRequiredBones)
88 Цикл — for (int32 RequiredBoneIndex=0; RequiredBoneIndex<NumRequiredBones; RequiredBoneIndex++)
90   Объявляет — const int32 SkeletonBoneIndex = RequiredBones.GetSkeletonIndex(FCompactPoseBoneIndex(RequiredBoneIndex));
91   Если (ensure(SkeletonBoneIndex != INDEX_NONE))
93     Записывает в DesiredBoneBlendWeights[RequiredBoneIndex] значение PerBoneBlendWeights[SkeletonBoneIndex]
97 Вызывает CurrentBoneBlendWeights.Reset(DesiredBoneBlendWeights.Num())
98 Вызывает CurrentBoneBlendWeights.AddZeroed(DesiredBoneBlendWeights.Num())
101 Вызывает FAnimationRuntime::UpdateDesiredBoneWeight(DesiredBoneBlendWeights, CurrentBoneBlendWeights, BlendWeights)
106 Объявляет — int32 OriginalReserve = CurvePoseSourceIndices.Max();
107 Вызывает CurvePoseSourceIndices.Empty()
109 Вызывает Skeleton->ForEachCurveMetaData([this, &RequiredBones](const FName& InCurveName, const FCurveMetaData& InMetaData) { for (const FBoneReference& LinkedBone : InMetaData.LinkedBones) { FCompactPoseBoneIndex CompactPoseIndex = LinkedBone.GetCompactPoseIndex(RequiredBones); if (CompactPoseIndex != INDEX_NONE) { if (DesiredBoneBlendWeights[CompactPoseIndex.GetInt()].BlendWeight > 0.f) { CurvePoseSourceIndices.Add(InCurveName, DesiredBoneBlendWeights[CompactPoseIndex.GetInt()].SourceIndex); break; } } } })
127 Если (CurvePoseSourceIndices.Num() > OriginalReserve)
129   Вызывает CurvePoseSourceIndices.Shrink()
133 Записывает в RequiredBonesSerialNumber значение RequiredBones.GetSerialNumber()
```

<a id="sym-1164261"></a>

## FAnimNode_LayeredBoneBlend::UpdateCachedBoneData::__anon19b0c0230102

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_LayeredBoneBlend.cpp, строка 110 · function

```
FAnimNode_LayeredBoneBlend::UpdateCachedBoneData::__anon19b0c0230102(const FName& InCurveName, const FCurveMetaData& InMetaData)
```

Лямбда AST · строки 110–123

```
109 Захват лямбды — [this, &RequiredBones]
111 Перебор — for (const FBoneReference& LinkedBone : InMetaData.LinkedBones)
113   Объявляет — FCompactPoseBoneIndex CompactPoseIndex = LinkedBone.GetCompactPoseIndex(RequiredBones);
114   Если (CompactPoseIndex != INDEX_NONE)
116     Если (DesiredBoneBlendWeights[CompactPoseIndex.GetInt()].BlendWeight > 0.f)
118       Вызывает CurvePoseSourceIndices.Add(InCurveName, DesiredBoneBlendWeights[CompactPoseIndex.GetInt()].SourceIndex)
119       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1164262"></a>

## FAnimNode_LayeredBoneBlend::CacheBones_AnyThread

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_LayeredBoneBlend.cpp, строка 136 · function

```
void FAnimNode_LayeredBoneBlend::CacheBones_AnyThread(const FAnimationCacheBonesContext & Context)
```

AST с фрагментами · строки 136–147

```
138 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(CacheBones_AnyThread) BasePose.CacheBones(Context)
140 Объявляет — int32 NumPoses = BlendPoses.Num();
141 Цикл — for(int32 ChildIndex=0; ChildIndex<NumPoses; ChildIndex++)
143   Вызывает BlendPoses[ChildIndex].CacheBones(Context)
146 Вызывает UpdateCachedBoneData(Context.AnimInstanceProxy->GetRequiredBones(), Context.AnimInstanceProxy->GetSkeleton())
```

<a id="sym-1164263"></a>

## FAnimNode_LayeredBoneBlend::Update_AnyThread

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_LayeredBoneBlend.cpp, строка 149 · function

```
void FAnimNode_LayeredBoneBlend::Update_AnyThread(const FAnimationUpdateContext & Context)
```

AST с фрагментами · строки 149–241

```
151 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(Update_AnyThread)
152 Записывает в bHasRelevantPoses значение false
153 Объявляет — int32 RootMotionBlendPose = -1;
154 Объявляет — float RootMotionWeight = 0.f;
155 Объявляет — const float RootMotionClearWeight = bBlendRootMotionBasedOnRootBone ? 0.f : 1.f;
157 Объявляет — TArray<float, TInlineAllocator<64>> ChildRootMotionWeight;
158 Если (IsLODEnabled(Context.AnimInstanceProxy))
160   Вызывает GetEvaluateGraphExposedInputs().Execute(Context)
162   Если (bUpdateBasePoseFirst)
164     Вызывает ChildRootMotionWeight.SetNumZeroed(BlendPoses.Num())
167   Цикл — for (int32 ChildIndex = 0; ChildIndex < BlendPoses.Num(); ++ChildIndex)
169     Объявляет — const float ChildWeight = BlendWeights[ChildIndex];
170     Если (FAnimWeight::IsRelevant(ChildWeight))
172       Если (bHasRelevantPoses == false)
175         Вызывает UpdateCachedBoneData(Context.AnimInstanceProxy->GetRequiredBones(), Context.AnimInstanceProxy->GetSkeleton())
178         Вызывает FAnimationRuntime::UpdateDesiredBoneWeight(DesiredBoneBlendWeights, CurrentBoneBlendWeights, BlendWeights)
179         Записывает в bHasRelevantPoses значение true
181         Если (bBlendRootMotionBasedOnRootBone && !CurrentBoneBlendWeights.IsEmpty())
183           Объявляет — const float NewRootMotionWeight = CurrentBoneBlendWeights[0].BlendWeight;
184           Если (NewRootMotionWeight > ZERO_ANIMWEIGHT_THRESH)
186             Записывает в RootMotionWeight значение NewRootMotionWeight
187             Записывает в RootMotionBlendPose значение CurrentBoneBlendWeights[0].SourceIndex
192       Объявляет — const float ThisPoseRootMotionWeight = (ChildIndex == RootMotionBlendPose) ? RootMotionWeight : RootMotionClearWeight;
193       Если (bUpdateBasePoseFirst)
195         Записывает в ChildRootMotionWeight[ChildIndex] значение ThisPoseRootMotionWeight
197       Иначе
199         Вызывает BlendPoses[ChildIndex].Update(Context.FractionalWeightAndRootMotion(ChildWeight, ThisPoseRootMotionWeight))
206 Объявляет — const float BaseRootMotionWeight = 1.f - RootMotionWeight;
208 Если (BaseRootMotionWeight < ZERO_ANIMWEIGHT_THRESH)
210   Вызывает BasePose.Update(Context.FractionalWeightAndRootMotion(1.f, BaseRootMotionWeight))
212 Иначе
214   Вызывает BasePose.Update(Context)
217 Если (!ChildRootMotionWeight.IsEmpty())
219   Вызывает check(bUpdateBasePoseFirst)
220   Вызывает check(ChildRootMotionWeight.Num() == BlendPoses.Num())
222   Цикл — for (int32 ChildIndex = 0; ChildIndex < BlendPoses.Num(); ++ChildIndex)
224     Объявляет — const float ChildWeight = BlendWeights[ChildIndex];
225     Если (FAnimWeight::IsRelevant(ChildWeight))
227       Объявляет — const float ThisPoseRootMotionWeight = ChildRootMotionWeight[ChildIndex];
228       Вызывает BlendPoses[ChildIndex].Update(Context.FractionalWeightAndRootMotion(ChildWeight, ThisPoseRootMotionWeight))
233 Ветка препроцессора — #if ANIM_TRACE_ENABLED
234   Вызывает TRACE_ANIM_NODE_VALUE(Context, TEXT("Num Poses"), BlendPoses.Num())
235   Вызывает TRACE_ANIM_NODE_VALUE(Context, TEXT("Has Relevant Poses"), bHasRelevantPoses)
236   Цикл — for (int32 LayerIndex = 0; LayerIndex < BlendWeights.Num(); ++LayerIndex)
238     Вызывает TRACE_ANIM_NODE_VALUE(Context, *FString::Printf(TEXT("Layer %d Weight"), LayerIndex), BlendWeights[LayerIndex])
```

<a id="sym-1164264"></a>

## FAnimNode_LayeredBoneBlend::Evaluate_AnyThread

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_LayeredBoneBlend.cpp, строка 243 · function

```
void FAnimNode_LayeredBoneBlend::Evaluate_AnyThread(FPoseContext & Output)
```

AST с фрагментами · строки 243–324

```
245 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(Evaluate_AnyThread)
246 Вызывает ANIM_MT_SCOPE_CYCLE_COUNTER(BlendPosesInGraph, !IsInGameThread())
248 Объявляет — const int NumPoses = BlendPoses.Num();
249 Если ((NumPoses == 0) || !bHasRelevantPoses)
251   Вызывает BasePose.Evaluate(Output)
253 Иначе
255   Объявляет — FPoseContext BasePoseContext(Output);
258   Вызывает BasePose.Evaluate(BasePoseContext)
260   Объявляет — TArray<FCompactPose, TMemStackAllocator<>> TargetBlendPoses;
261   Вызывает TargetBlendPoses.SetNum(NumPoses)
263   Объявляет — TArray<FBlendedCurve, TMemStackAllocator<>> TargetBlendCurves;
264   Вызывает TargetBlendCurves.SetNum(NumPoses)
266   Объявляет — TArray<UE::Anim::FStackAttributeContainer, TMemStackAllocator<>> TargetBlendAttributes;
267   Вызывает TargetBlendAttributes.SetNum(NumPoses)
269   Цикл — for (int32 ChildIndex = 0; ChildIndex < NumPoses; ++ChildIndex)
271     Если (FAnimWeight::IsRelevant(BlendWeights[ChildIndex]))
273       Объявляет — FPoseContext CurrentPoseContext(Output);
274       Вызывает BlendPoses[ChildIndex].Evaluate(CurrentPoseContext)
276       Вызывает TargetBlendPoses[ChildIndex].MoveBonesFrom(CurrentPoseContext.Pose)
277       Вызывает TargetBlendCurves[ChildIndex].MoveFrom(CurrentPoseContext.Curve)
278       Вызывает TargetBlendAttributes[ChildIndex].MoveFrom(CurrentPoseContext.CustomAttributes)
280     Иначе
282       Вызывает TargetBlendPoses[ChildIndex].ResetToRefPose(BasePoseContext.Pose.GetBoneContainer())
283       Вызывает TargetBlendCurves[ChildIndex].InitFrom(Output.Curve)
288   Вызывает UE::Anim::FNamedValueArrayUtils::RemoveByPredicate(BasePoseContext.Curve, CurvePoseSourceIndices, [](const UE::Anim::FCurveElement& InOutBasePoseElement, const UE::Anim::FCurveElementIndexed& InSourceIndexElement) { // if source index is set, remove base pose curve value return (InSourceIndexElement.Index != INDEX_NONE); })
296   Цикл — for (int32 ChildIndex = 0; ChildIndex < NumPoses; ++ChildIndex)
298     Вызывает UE::Anim::FNamedValueArrayUtils::RemoveByPredicate(TargetBlendCurves[ChildIndex], CurvePoseSourceIndices, [ChildIndex](const UE::Anim::FCurveElement& InOutBasePoseElement, const UE::Anim::FCurveElementIndexed& InSourceIndexElement) { // if not source, remove it return (InSourceIndexElement.Index != INDEX_NONE) && (InSourceIndexElement.Index != ChildIndex); })
306   Объявляет — FAnimationRuntime::EBlendPosesPerBoneFilterFlags BlendFlags = FAnimationRuntime::EBlendPosesPerBoneFilterFlags::None;
307   Если (bMeshSpaceRotationBlend)
309     Обновляет BlendFlags операцией |= с FAnimationRuntime::EBlendPosesPerBoneFilterFlags::MeshSpaceRotation
311     Если (bRootSpaceRotationBlend)
313       Обновляет BlendFlags операцией |= с FAnimationRuntime::EBlendPosesPerBoneFilterFlags::RootSpaceRotation
316   Если (bMeshSpaceScaleBlend)
318     Обновляет BlendFlags операцией |= с FAnimationRuntime::EBlendPosesPerBoneFilterFlags::MeshSpaceScale
321   Объявляет — FAnimationPoseData AnimationPoseData(Output);
322   Вызывает FAnimationRuntime::BlendPosesPerBoneFilter(BasePoseContext.Pose, TargetBlendPoses, BasePoseContext.Curve, TargetBlendCurves, BasePoseContext.CustomAttributes, TargetBlendAttributes, AnimationPoseData, CurrentBoneBlendWeights, BlendFlags, CurveBlendOption)
```

<a id="sym-1164265"></a>

## FAnimNode_LayeredBoneBlend::Evaluate_AnyThread::__anon19b0c0230202

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_LayeredBoneBlend.cpp, строка 290 · function

```
FAnimNode_LayeredBoneBlend::Evaluate_AnyThread::__anon19b0c0230202(const UE::Anim::FCurveElement& InOutBasePoseElement, const UE::Anim::FCurveElementIndexed& InSourceIndexElement)
```

Лямбда AST · строки 290–293

```
289 Захват лямбды — []
292 Возвращает (InSourceIndexElement.Index != INDEX_NONE)
```

<a id="sym-1164266"></a>

## FAnimNode_LayeredBoneBlend::Evaluate_AnyThread::__anon19b0c0230302

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_LayeredBoneBlend.cpp, строка 300 · function

```
FAnimNode_LayeredBoneBlend::Evaluate_AnyThread::__anon19b0c0230302(const UE::Anim::FCurveElement& InOutBasePoseElement, const UE::Anim::FCurveElementIndexed& InSourceIndexElement)
```

Лямбда AST · строки 300–303

```
299 Захват лямбды — [ChildIndex]
302 Возвращает (InSourceIndexElement.Index != INDEX_NONE) && (InSourceIndexElement.Index != ChildIndex)
```

<a id="sym-1164267"></a>

## FAnimNode_LayeredBoneBlend::GatherDebugData

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_LayeredBoneBlend.cpp, строка 327 · function

```
void FAnimNode_LayeredBoneBlend::GatherDebugData(FNodeDebugData & DebugData)
```

AST с фрагментами · строки 327–342

```
329 Фрагмент с неоднозначным синтаксисом — DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(GatherDebugData) const
330 Объявляет — int NumPoses = BlendPoses.Num();
332 Объявляет — FString DebugLine = DebugData.GetNodeName(this);
333 Обновляет DebugLine операцией += с FString::Printf(TEXT("(Num Poses: %i, Has Relevant Poses: %s)"), NumPoses, bHasRelevantPoses ? TEXT("true") : TEXT("false"))
334 Вызывает DebugData.AddDebugItem(DebugLine)
336 Вызывает BasePose.GatherDebugData(DebugData.BranchFlow(1.f))
338 Цикл — for (int32 ChildIndex = 0; ChildIndex < NumPoses; ++ChildIndex)
340   Вызывает BlendPoses[ChildIndex].GatherDebugData(DebugData.BranchFlow(BlendWeights[ChildIndex]))
```

<a id="sym-1164268"></a>

## FAnimNode_LayeredBoneBlend::SetBlendMask

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_LayeredBoneBlend.cpp, строка 344 · function

```
void FAnimNode_LayeredBoneBlend::SetBlendMask(int32 InPoseIndex,UBlendProfile * InBlendMask)
```

AST · строки 344–353

```
346 Вызывает check(BlendMode == ELayeredBoneBlendMode::BlendMask)
347 Вызывает check(BlendPoses.IsValidIndex(InPoseIndex))
348 Вызывает check(BlendMasks.IsValidIndex(InPoseIndex))
350 Записывает в BlendMasks[InPoseIndex] значение InBlendMask
352 Вызывает InvalidatePerBoneBlendWeights()
```

<a id="sym-1164269"></a>

## FAnimNode_MakeDynamicAdditive::FAnimNode_MakeDynamicAdditive

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_MakeDynamicAdditive.cpp, строка 13 · function

```
FAnimNode_MakeDynamicAdditive::FAnimNode_MakeDynamicAdditive()
```

AST · строки 13–16

```
14 Инициализирует — : bMeshSpaceAdditive(false)
15 Пустое тело функции.
```

<a id="sym-1164270"></a>

## FAnimNode_MakeDynamicAdditive::Initialize_AnyThread

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_MakeDynamicAdditive.cpp, строка 18 · function

```
void FAnimNode_MakeDynamicAdditive::Initialize_AnyThread(const FAnimationInitializeContext & Context)
```

AST с фрагментами · строки 18–25

```
20 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(Initialize_AnyThread)
21 Вызывает FAnimNode_Base::Initialize_AnyThread(Context)
23 Вызывает Base.Initialize(Context)
24 Вызывает Additive.Initialize(Context)
```

<a id="sym-1164271"></a>

## FAnimNode_MakeDynamicAdditive::CacheBones_AnyThread

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_MakeDynamicAdditive.cpp, строка 27 · function

```
void FAnimNode_MakeDynamicAdditive::CacheBones_AnyThread(const FAnimationCacheBonesContext & Context)
```

AST с фрагментами · строки 27–32

```
29 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(CacheBones_AnyThread) Base.CacheBones(Context)
31 Вызывает Additive.CacheBones(Context)
```

<a id="sym-1164272"></a>

## FAnimNode_MakeDynamicAdditive::Update_AnyThread

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_MakeDynamicAdditive.cpp, строка 34 · function

```
void FAnimNode_MakeDynamicAdditive::Update_AnyThread(const FAnimationUpdateContext & Context)
```

AST с фрагментами · строки 34–41

```
36 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(Update_AnyThread) Base.Update(Context.FractionalWeight(1.f))
38 Вызывает Additive.Update(Context.FractionalWeight(1.f))
40 Вызывает TRACE_ANIM_NODE_VALUE(Context, TEXT("Mesh Space Additive"), bMeshSpaceAdditive)
```

<a id="sym-1164273"></a>

## FAnimNode_MakeDynamicAdditive::Evaluate_AnyThread

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_MakeDynamicAdditive.cpp, строка 43 · function

```
void FAnimNode_MakeDynamicAdditive::Evaluate_AnyThread(FPoseContext & Output)
```

AST с фрагментами · строки 43–64

```
45 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(Evaluate_AnyThread)
46 Вызывает ANIM_MT_SCOPE_CYCLE_COUNTER_VERBOSE(MakeDynamicAdditive, !IsInGameThread())
48 Объявляет — FScopedExpectsAdditiveOverride ScopedExpectsAdditiveOverride(Output, false);
49 Объявляет — FPoseContext BaseEvalContext(Output);
51 Вызывает Base.Evaluate(BaseEvalContext)
52 Вызывает Additive.Evaluate(Output)
54 Если (bMeshSpaceAdditive)
56   Вызывает FAnimationRuntime::ConvertPoseToMeshRotation(Output.Pose)
57   Вызывает FAnimationRuntime::ConvertPoseToMeshRotation(BaseEvalContext.Pose)
60 Вызывает FAnimationRuntime::ConvertPoseToAdditive(Output.Pose, BaseEvalContext.Pose)
61 Вызывает Output.Curve.ConvertToAdditive(BaseEvalContext.Curve)
63 Вызывает UE::Anim::Attributes::ConvertToAdditive(BaseEvalContext.CustomAttributes, Output.CustomAttributes)
```

<a id="sym-1164274"></a>

## FAnimNode_MakeDynamicAdditive::GatherDebugData

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_MakeDynamicAdditive.cpp, строка 66 · function

```
void FAnimNode_MakeDynamicAdditive::GatherDebugData(FNodeDebugData & DebugData)
```

AST с фрагментами · строки 66–75

```
68 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(GatherDebugData)
69 Объявляет — FString DebugLine = DebugData.GetNodeName(this);
70 Обновляет DebugLine операцией += с FString::Printf(TEXT("(Mesh Space Additive: %s)"), bMeshSpaceAdditive ? TEXT("true") : TEXT("false"))
72 Вызывает DebugData.AddDebugItem(DebugLine)
73 Вызывает Base.GatherDebugData(DebugData.BranchFlow(1.f))
74 Вызывает Additive.GatherDebugData(DebugData.BranchFlow(1.f))
```

<a id="sym-1164275"></a>

## FAnimNode_MirrorBase::FAnimNode_MirrorBase

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_Mirror.cpp, строка 16 · function

```
FAnimNode_MirrorBase::FAnimNode_MirrorBase()
```

AST · строки 16–20

```
17 Инициализирует — : bMirrorState(false) , bMirrorStateIsValid(false)
19 Пустое тело функции.
```

<a id="sym-1164276"></a>

## FAnimNode_MirrorBase::FAnimNode_MirrorBase

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_Mirror.cpp, строка 22 · prototype

```
FAnimNode_MirrorBase::FAnimNode_MirrorBase(const FAnimNode_MirrorBase &)
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1164277"></a>

## FAnimNode_MirrorBase::~FAnimNode_MirrorBase

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_Mirror.cpp, строка 23 · prototype

```
FAnimNode_MirrorBase::~FAnimNode_MirrorBase()
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1164278"></a>

## FAnimNode_MirrorBase::GetMirrorDataTable

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_Mirror.cpp, строка 25 · function

```
UMirrorDataTable * FAnimNode_MirrorBase::GetMirrorDataTable() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 25–28

```
27 Возвращает nullptr
```

<a id="sym-1164279"></a>

## FAnimNode_MirrorBase::SetMirrorDataTable

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_Mirror.cpp, строка 30 · function

```
bool FAnimNode_MirrorBase::SetMirrorDataTable(UMirrorDataTable * MirrorTable)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 30–33

```
32 Возвращает false
```

<a id="sym-1164280"></a>

## FAnimNode_MirrorBase::GetBlendType

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_Mirror.cpp, строка 35 · function

```
EMirrorBlendType FAnimNode_MirrorBase::GetBlendType() const
```

AST · строки 35–38

```
37 Возвращает EMirrorBlendType::Inertialization
```

<a id="sym-1164281"></a>

## FAnimNode_MirrorBase::GetMirror

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_Mirror.cpp, строка 40 · function

```
bool FAnimNode_MirrorBase::GetMirror() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 40–43

```
42 Возвращает false
```

<a id="sym-1164282"></a>

## FAnimNode_MirrorBase::GetBlendTimeOnMirrorStateChange

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_Mirror.cpp, строка 46 · function

```
float FAnimNode_MirrorBase::GetBlendTimeOnMirrorStateChange() const
```

AST · строки 46–49

```
48 Возвращает 0.0
```

<a id="sym-1164283"></a>

## FAnimNode_MirrorBase::GetBoneMirroring

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_Mirror.cpp, строка 51 · function

```
bool FAnimNode_MirrorBase::GetBoneMirroring() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 51–54

```
53 Возвращает false
```

<a id="sym-1164284"></a>

## FAnimNode_MirrorBase::GetCurveMirroring

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_Mirror.cpp, строка 56 · function

```
bool FAnimNode_MirrorBase::GetCurveMirroring() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 56–59

```
58 Возвращает false
```

<a id="sym-1164285"></a>

## FAnimNode_MirrorBase::GetAttributeMirroring

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_Mirror.cpp, строка 61 · function

```
bool FAnimNode_MirrorBase::GetAttributeMirroring() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 61–64

```
63 Возвращает false
```

<a id="sym-1164286"></a>

## FAnimNode_MirrorBase::GetResetChildOnMirrorStateChange

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_Mirror.cpp, строка 66 · function

```
bool FAnimNode_MirrorBase::GetResetChildOnMirrorStateChange() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 66–69

```
68 Возвращает false
```

<a id="sym-1164287"></a>

## FAnimNode_MirrorBase::SetMirror

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_Mirror.cpp, строка 71 · function

```
bool FAnimNode_MirrorBase::SetMirror(bool bInMirror)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 71–74

```
73 Возвращает false
```

<a id="sym-1164288"></a>

## FAnimNode_MirrorBase::SetBlendTimeOnMirrorStateChange

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_Mirror.cpp, строка 75 · function

```
bool FAnimNode_MirrorBase::SetBlendTimeOnMirrorStateChange(float InBlendTime)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 75–78

```
77 Возвращает false
```

<a id="sym-1164289"></a>

## FAnimNode_MirrorBase::SetBoneMirroring

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_Mirror.cpp, строка 80 · function

```
bool FAnimNode_MirrorBase::SetBoneMirroring(bool bInBoneMirroring)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 80–83

```
82 Возвращает false
```

<a id="sym-1164290"></a>

## FAnimNode_MirrorBase::SetCurveMirroring

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_Mirror.cpp, строка 85 · function

```
bool FAnimNode_MirrorBase::SetCurveMirroring(bool bInCurveMirroring)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 85–88

```
87 Возвращает false
```

<a id="sym-1164291"></a>

## FAnimNode_MirrorBase::SetAttributeMirroring

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_Mirror.cpp, строка 90 · function

```
bool FAnimNode_MirrorBase::SetAttributeMirroring(bool bInAttributeMirroring)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 90–93

```
92 Возвращает false
```

<a id="sym-1164292"></a>

## FAnimNode_MirrorBase::SetResetChildOnMirrorStateChange

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_Mirror.cpp, строка 95 · function

```
bool FAnimNode_MirrorBase::SetResetChildOnMirrorStateChange(bool bInResetChildOnMirrorStateChange)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 95–98

```
97 Возвращает false
```

<a id="sym-1164293"></a>

## FAnimNode_MirrorBase::SetSourceLinkNode

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_Mirror.cpp, строка 100 · function

```
void FAnimNode_MirrorBase::SetSourceLinkNode(FAnimNode_Base * NewLinkNode)
```

Передаёт управление Source.SetLinkNode с аргументами NewLinkNode. Сам вызов записан как отдельная инструкция.

AST · строки 100–103

```
102 Вызывает Source.SetLinkNode(NewLinkNode)
```

<a id="sym-1164294"></a>

## FAnimNode_MirrorBase::GetSourceLinkNode

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_Mirror.cpp, строка 105 · function

```
FAnimNode_Base * FAnimNode_MirrorBase::GetSourceLinkNode()
```

Возвращает результат Source.GetLinkNode без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 105–108

```
107 Возвращает Source.GetLinkNode()
```

<a id="sym-1164295"></a>

## FAnimNode_MirrorBase::Initialize_AnyThread

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_Mirror.cpp, строка 110 · function

```
void FAnimNode_MirrorBase::Initialize_AnyThread(const FAnimationInitializeContext & Context)
```

AST · строки 110–117

```
112 Вызывает FAnimNode_Base::Initialize_AnyThread(Context)
113 Вызывает Source.Initialize(Context)
116 Записывает в bMirrorStateIsValid значение false
```

<a id="sym-1164296"></a>

## FAnimNode_MirrorBase::CacheBones_AnyThread

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_Mirror.cpp, строка 119 · function

```
void FAnimNode_MirrorBase::CacheBones_AnyThread(const FAnimationCacheBonesContext & Context)
```

AST с фрагментами · строки 119–126

```
121 Вызывает Source.CacheBones(Context)
122 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(CacheBones_AnyThread)
123 Вызывает Super::CacheBones_AnyThread(Context)
124 Объявляет — const FBoneContainer& BoneContainer = Context.AnimInstanceProxy->GetRequiredBones();
125 Вызывает FillCompactPoseAndComponentRefRotations(BoneContainer)
```

<a id="sym-1164297"></a>

## FAnimNode_MirrorBase::MirrorPoseInPlace

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_Mirror.cpp, строка 128 · function

```
void FAnimNode_MirrorBase::MirrorPoseInPlace(FPoseContext & InPose)
```

AST · строки 128–167

```
130 Объявляет — UMirrorDataTable* MirrorDataTable = GetMirrorDataTable();
131 Если (MirrorDataTable)
133   Если (GetBoneMirroring())
135     Если (InPose.ExpectsAdditivePose())
137       Объявляет — FText Message = FText::Format(LOCTEXT("AdditiveMirrorWarning", "Trying to mirror an additive animation pose is not supported in anim instance '{0}'"), FText::FromString(InPose.AnimInstanceProxy->GetAnimInstanceName()));
138       Вызывает InPose.LogMessage(EMessageSeverity::Warning, Message)
141       Вызывает InPose.Pose.ResetToAdditiveIdentity()
143     Иначе
145       Объявляет — const FBoneContainer& BoneContainer = InPose.Pose.GetBoneContainer();
146       Объявляет — const TArray<FBoneIndexType>& RequiredBoneIndices = BoneContainer.GetBoneIndicesArray();
147       Объявляет — int32 NumReqBones = RequiredBoneIndices.Num();
148       Если (CompactPoseMirrorBones.Num() != NumReqBones)
150         Вызывает FillCompactPoseAndComponentRefRotations(BoneContainer)
153       Вызывает FAnimationRuntime::MirrorPose(InPose.Pose, MirrorDataTable->MirrorAxis, CompactPoseMirrorBones, ComponentSpaceRefRotations)
157   Если (GetCurveMirroring())
159     Вызывает FAnimationRuntime::MirrorCurves(InPose.Curve, *MirrorDataTable)
162   Если (GetAttributeMirroring())
164     Вызывает UE::Anim::Attributes::MirrorAttributes(InPose.CustomAttributes, *MirrorDataTable, CompactPoseMirrorBones)
```

<a id="sym-1164298"></a>

## FAnimNode_MirrorBase::FillCompactPoseAndComponentRefRotations

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_Mirror.cpp, строка 169 · function

```
void FAnimNode_MirrorBase::FillCompactPoseAndComponentRefRotations(const FBoneContainer & BoneContainer)
```

AST · строки 169–184

```
171 Объявляет — UMirrorDataTable* MirrorDataTable = GetMirrorDataTable();
172 Если (MirrorDataTable)
174   Вызывает MirrorDataTable->FillCompactPoseAndComponentRefRotations( BoneContainer, CompactPoseMirrorBones, ComponentSpaceRefRotations)
179 Иначе
181   Вызывает CompactPoseMirrorBones.Reset()
182   Вызывает ComponentSpaceRefRotations.Reset()
```

<a id="sym-1164299"></a>

## FAnimNode_MirrorBase::Update_AnyThread

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_Mirror.cpp, строка 186 · function

```
void FAnimNode_MirrorBase::Update_AnyThread(const FAnimationUpdateContext & Context)
```

AST · строки 186–257

```
188 Вызывает GetEvaluateGraphExposedInputs().Execute(Context)
190 Объявляет — bool bMirror = GetMirror();
191 Объявляет — bool bRequestedInertialization = false;
193 Если (bMirrorStateIsValid)
195   Если (bMirrorState != bMirror)
197     Вызывает Blend.SetDesiredValue(bMirror ? 1.0f : 0.0f)
198     Если ((GetBlendType() == EMirrorBlendType::Inertialization))
200       Вызывает Blend.SetBlendTime(0.0f)
201       Если (GetBlendTimeOnMirrorStateChange() > SMALL_NUMBER)
204         Объявляет — UE::Anim::IInertializationRequester* InertializationRequester = Context.GetMessage<UE::Anim::IInertializationRequester>();
205         Если (InertializationRequester)
207           Объявляет — FInertializationRequest Request;
208           Записывает в Request.Duration значение GetBlendTimeOnMirrorStateChange()
209           Ветка препроцессора — #if ANIM_TRACE_ENABLED
210             Записывает в Request.NodeId значение Context.GetCurrentNodeId()
211             Записывает в Request.AnimInstance значение Context.AnimInstanceProxy->GetAnimInstanceObject()
214           Вызывает InertializationRequester->RequestInertialization(Request)
215           Вызывает InertializationRequester->AddDebugRecord(*Context.AnimInstanceProxy, Context.GetCurrentNodeId())
217           Записывает в bRequestedInertialization значение true
219         Иначе
221           Вызывает FAnimNode_Inertialization::LogRequestError(Context, Source)
225     Иначе
227       Вызывает Blend.SetBlendTime(GetBlendTimeOnMirrorStateChange())
231     Если (GetResetChildOnMirrorStateChange())
233       Объявляет — FAnimationInitializeContext ReinitializeContext(Context.AnimInstanceProxy, Context.SharedContext);
234       Вызывает Source.Initialize(ReinitializeContext)
238   Вызывает Blend.Update(Context.GetDeltaTime())
240 Иначе
242   Объявляет — const float DesiredAlpha = bMirror ? 1.0f : 0.0f;
243   Вызывает Blend.SetAlpha(DesiredAlpha)
244   Вызывает Blend.SetDesiredValue(DesiredAlpha)
247 Объявляет — UMirrorDataTable* MirrorDataTable = GetMirrorDataTable();
248 Объявляет — UE::Anim::TOptionalScopedGraphMessage<UE::Anim::FMirrorSyncScope> Message(bMirror, Context, Context, MirrorDataTable);
249 Объявляет — UE::Anim::TOptionalScopedGraphMessage<UE::Anim::FAnimInertializationSyncScope> InertializationSync(bRequestedInertialization, Context);
251 Записывает в bMirrorState значение bMirror
252 Записывает в bMirrorStateIsValid значение true
254 Вызывает Source.Update(Context)
256 Вызывает TRACE_ANIM_NODE_VALUE(Context, TEXT("Mirrored"), bMirrorState)
```

<a id="sym-1164300"></a>

## FAnimNode_MirrorBase::Evaluate_AnyThread

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_Mirror.cpp, строка 259 · function

```
void FAnimNode_MirrorBase::Evaluate_AnyThread(FPoseContext & Output)
```

AST · строки 259–287

```
262 Объявляет — const float BlendAlpha = Blend.GetBlendedValue();
263 Если (FAnimWeight::IsFullWeight(BlendAlpha))
265   Вызывает Source.Evaluate(Output)
266   Вызывает MirrorPoseInPlace(Output)
268 Иначе
268   Если (FAnimWeight::IsRelevant(BlendAlpha))
271     Вызывает Source.Evaluate(Output)
273     Объявляет — FPoseContext MirroredPose(Output);
274     Вызывает MirroredPose.Pose.CopyBonesFrom(Output.Pose)
275     Вызывает MirroredPose.Curve.CopyFrom(Output.Curve)
276     Вызывает MirroredPose.CustomAttributes.CopyFrom(Output.CustomAttributes)
277     Вызывает MirrorPoseInPlace(MirroredPose)
279     Объявляет — FAnimationPoseData InOutPoseData(Output);
280     Объявляет — const FAnimationPoseData MirroredPoseData(MirroredPose);
281     Вызывает FAnimationRuntime::BlendTwoPosesTogetherInPlace(InOutPoseData, MirroredPoseData, (1.0f - BlendAlpha))
283   Иначе
285     Вызывает Source.Evaluate(Output)
```

<a id="sym-1164301"></a>

## FAnimNode_MirrorBase::GatherDebugData

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_Mirror.cpp, строка 289 · function

```
void FAnimNode_MirrorBase::GatherDebugData(FNodeDebugData & DebugData)
```

AST · строки 289–296

```
291 Объявляет — FString DebugLine = DebugData.GetNodeName(this);
292 Обновляет DebugLine операцией += с FString::Printf(TEXT("(Mirrored: %s)"), (bMirrorState) ? TEXT("true") : TEXT("false"))
293 Вызывает DebugData.AddDebugItem(DebugLine)
295 Вызывает Source.GatherDebugData(DebugData)
```

<a id="sym-1164302"></a>

## FAnimNode_Mirror::FAnimNode_Mirror

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_Mirror.cpp, строка 298 · prototype

```
FAnimNode_Mirror::FAnimNode_Mirror()
```

Явное объявление · строки 298–298

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1164303"></a>

## FAnimNode_Mirror::~FAnimNode_Mirror

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_Mirror.cpp, строка 299 · prototype

```
FAnimNode_Mirror::~FAnimNode_Mirror()
```

Явное объявление · строки 299–299

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1164304"></a>

## FAnimNode_Mirror::GetMirrorDataTable

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_Mirror.cpp, строка 301 · function

```
UMirrorDataTable * FAnimNode_Mirror::GetMirrorDataTable() const
```

Возвращает результат GET_ANIM_NODE_DATA с аргументами TObjectPtr<UMirrorDataTable>, MirrorDataTable. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 301–304

```
303 Возвращает GET_ANIM_NODE_DATA(TObjectPtr<UMirrorDataTable>, MirrorDataTable)
```

<a id="sym-1164305"></a>

## FAnimNode_Mirror::SetMirrorDataTable

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_Mirror.cpp, строка 306 · function

```
bool FAnimNode_Mirror::SetMirrorDataTable(UMirrorDataTable * InMirrorTable)
```

AST · строки 306–320

```
308 Ветка препроцессора — #if WITH_EDITORONLY_DATA
309   Записывает в MirrorDataTable значение InMirrorTable
310   Записывает в GET_MUTABLE_ANIM_NODE_DATA(TObjectPtr<UMirrorDataTable>, MirrorDataTable) значение InMirrorTable
313 Если (TObjectPtr<UMirrorDataTable>* InMirrorTablePtr = GET_INSTANCE_ANIM_NODE_DATA_PTR(TObjectPtr<UMirrorDataTable>, MirrorDataTable))
315   Записывает в *InMirrorTablePtr значение InMirrorTable
316   Возвращает true
319 Возвращает false
```

<a id="sym-1164306"></a>

## FAnimNode_Mirror::GetBlendType

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_Mirror.cpp, строка 322 · function

```
EMirrorBlendType FAnimNode_Mirror::GetBlendType() const
```

Возвращает результат GET_ANIM_NODE_DATA с аргументами EMirrorBlendType, BlendType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 322–326

```
324 Возвращает GET_ANIM_NODE_DATA(EMirrorBlendType, BlendType)
```

<a id="sym-1164307"></a>

## FAnimNode_Mirror::GetMirror

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_Mirror.cpp, строка 328 · function

```
bool FAnimNode_Mirror::GetMirror() const
```

Возвращает результат GET_ANIM_NODE_DATA с аргументами bool, bMirror. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST с фрагментами · строки 328–331

```
330 Возвращает GET_ANIM_NODE_DATA(bool, bMirror)
```

<a id="sym-1164308"></a>

## FAnimNode_Mirror::GetBlendTimeOnMirrorStateChange

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_Mirror.cpp, строка 333 · function

```
float FAnimNode_Mirror::GetBlendTimeOnMirrorStateChange() const
```

Возвращает результат GET_ANIM_NODE_DATA с аргументами float, BlendTime. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST с фрагментами · строки 333–336

```
335 Возвращает GET_ANIM_NODE_DATA(float, BlendTime)
```

<a id="sym-1164309"></a>

## FAnimNode_Mirror::GetBoneMirroring

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_Mirror.cpp, строка 338 · function

```
bool FAnimNode_Mirror::GetBoneMirroring() const
```

Возвращает результат GET_ANIM_NODE_DATA с аргументами bool, bBoneMirroring. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST с фрагментами · строки 338–341

```
340 Возвращает GET_ANIM_NODE_DATA(bool, bBoneMirroring)
```

<a id="sym-1164310"></a>

## FAnimNode_Mirror::GetCurveMirroring

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_Mirror.cpp, строка 343 · function

```
bool FAnimNode_Mirror::GetCurveMirroring() const
```

Возвращает результат GET_ANIM_NODE_DATA с аргументами bool, bCurveMirroring. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST с фрагментами · строки 343–346

```
345 Возвращает GET_ANIM_NODE_DATA(bool, bCurveMirroring)
```

<a id="sym-1164311"></a>

## FAnimNode_Mirror::GetAttributeMirroring

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_Mirror.cpp, строка 348 · function

```
bool FAnimNode_Mirror::GetAttributeMirroring() const
```

Возвращает результат GET_ANIM_NODE_DATA с аргументами bool, bAttributeMirroring. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST с фрагментами · строки 348–351

```
350 Возвращает GET_ANIM_NODE_DATA(bool, bAttributeMirroring)
```

<a id="sym-1164312"></a>

## FAnimNode_Mirror::GetResetChildOnMirrorStateChange

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_Mirror.cpp, строка 353 · function

```
bool FAnimNode_Mirror::GetResetChildOnMirrorStateChange() const
```

Возвращает результат GET_ANIM_NODE_DATA с аргументами bool, bResetChild. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST с фрагментами · строки 353–356

```
355 Возвращает GET_ANIM_NODE_DATA(bool, bResetChild)
```

<a id="sym-1164313"></a>

## FAnimNode_Mirror::SetMirror

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_Mirror.cpp, строка 358 · function

```
bool FAnimNode_Mirror::SetMirror(bool bInMirror)
```

AST с фрагментами · строки 358–370

```
360 Ветка препроцессора — #if WITH_EDITORONLY_DATA
361   Записывает в bMirror значение bInMirror
364 Если (bool* bMirrorPtr = GET_INSTANCE_ANIM_NODE_DATA_PTR(bool, bMirror))
366   Записывает в *bMirrorPtr значение bInMirror
367   Возвращает true
369 Возвращает false
```

<a id="sym-1164314"></a>

## FAnimNode_Mirror::SetBlendTimeOnMirrorStateChange

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_Mirror.cpp, строка 371 · function

```
bool FAnimNode_Mirror::SetBlendTimeOnMirrorStateChange(float InBlendTime)
```

AST с фрагментами · строки 371–383

```
373 Ветка препроцессора — #if WITH_EDITORONLY_DATA
374   Записывает в BlendTime значение InBlendTime
377 Если (float* BlendTimePtr = GET_INSTANCE_ANIM_NODE_DATA_PTR(float, BlendTime))
379   Записывает в *BlendTimePtr значение InBlendTime
380   Возвращает true
382 Возвращает false
```

<a id="sym-1164315"></a>

## FAnimNode_Mirror::SetBoneMirroring

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_Mirror.cpp, строка 385 · function

```
bool FAnimNode_Mirror::SetBoneMirroring(bool bInBoneMirroring)
```

AST с фрагментами · строки 385–398

```
387 Ветка препроцессора — #if WITH_EDITORONLY_DATA
388   Записывает в bBoneMirroring значение bInBoneMirroring
391 Если (bool* bBoneMirroringPtr = GET_INSTANCE_ANIM_NODE_DATA_PTR(bool, bBoneMirroring))
393   Записывает в *bBoneMirroringPtr значение bInBoneMirroring
394   Возвращает true
397 Возвращает false
```

<a id="sym-1164316"></a>

## FAnimNode_Mirror::SetCurveMirroring

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_Mirror.cpp, строка 400 · function

```
bool FAnimNode_Mirror::SetCurveMirroring(bool bInCurveMirroring)
```

AST с фрагментами · строки 400–413

```
402 Ветка препроцессора — #if WITH_EDITORONLY_DATA
403   Записывает в bCurveMirroring значение bInCurveMirroring
406 Если (bool* bCurveMirroringPtr = GET_INSTANCE_ANIM_NODE_DATA_PTR(bool, bCurveMirroring))
408   Записывает в *bCurveMirroringPtr значение bInCurveMirroring
409   Возвращает true
412 Возвращает false
```

<a id="sym-1164317"></a>

## FAnimNode_Mirror::SetAttributeMirroring

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_Mirror.cpp, строка 415 · function

```
bool FAnimNode_Mirror::SetAttributeMirroring(bool bInAttributeMirroring)
```

AST с фрагментами · строки 415–428

```
417 Ветка препроцессора — #if WITH_EDITORONLY_DATA
418   Записывает в bAttributeMirroring значение bInAttributeMirroring
421 Если (bool* bAttributeMirroringPtr = GET_INSTANCE_ANIM_NODE_DATA_PTR(bool, bAttributeMirroring))
423   Записывает в *bAttributeMirroringPtr значение bInAttributeMirroring
424   Возвращает true
427 Возвращает false
```

<a id="sym-1164318"></a>

## FAnimNode_Mirror::SetResetChildOnMirrorStateChange

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_Mirror.cpp, строка 430 · function

```
bool FAnimNode_Mirror::SetResetChildOnMirrorStateChange(bool bInResetChildOnMirrorStateChange)
```

AST с фрагментами · строки 430–443

```
432 Ветка препроцессора — #if WITH_EDITORONLY_DATA
433   Записывает в bResetChild значение bInResetChildOnMirrorStateChange
436 Если (bool* bResetChildPtr = GET_INSTANCE_ANIM_NODE_DATA_PTR(bool, bResetChild))
438   Записывает в *bResetChildPtr значение bInResetChildOnMirrorStateChange
439   Возвращает true
442 Возвращает false
```

<a id="sym-1164319"></a>

## FAnimNode_Mirror_Standalone::FAnimNode_Mirror_Standalone

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_Mirror.cpp, строка 446 · prototype

```
FAnimNode_Mirror_Standalone::FAnimNode_Mirror_Standalone()
```

Явное объявление · строки 446–446

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1164320"></a>

## FAnimNode_Mirror_Standalone::FAnimNode_Mirror_Standalone

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_Mirror.cpp, строка 447 · prototype

```
FAnimNode_Mirror_Standalone::FAnimNode_Mirror_Standalone(const FAnimNode_Mirror_Standalone &)
```

Явное объявление · строки 447–447

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1164321"></a>

## FAnimNode_Mirror_Standalone::~FAnimNode_Mirror_Standalone

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_Mirror.cpp, строка 448 · prototype

```
FAnimNode_Mirror_Standalone::~FAnimNode_Mirror_Standalone()
```

Явное объявление · строки 448–448

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1164322"></a>

## FAnimNode_Mirror_Standalone::GetMirrorDataTable

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_Mirror.cpp, строка 450 · function

```
UMirrorDataTable * FAnimNode_Mirror_Standalone::GetMirrorDataTable() const
```

Возвращает результат MirrorDataTable.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 450–453

```
452 Возвращает MirrorDataTable.Get()
```

<a id="sym-1164323"></a>

## FAnimNode_Mirror_Standalone::SetMirrorDataTable

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_Mirror.cpp, строка 455 · function

```
bool FAnimNode_Mirror_Standalone::SetMirrorDataTable(UMirrorDataTable * MirrorTable)
```

AST · строки 455–459

```
457 Записывает в MirrorDataTable значение MirrorTable
458 Возвращает true
```

<a id="sym-1164324"></a>

## FAnimNode_Mirror_Standalone::GetBlendType

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_Mirror.cpp, строка 461 · function

```
EMirrorBlendType FAnimNode_Mirror_Standalone::GetBlendType() const
```

AST · строки 461–464

```
463 Возвращает BlendType
```

<a id="sym-1164325"></a>

## FAnimNode_Mirror_Standalone::GetMirror

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_Mirror.cpp, строка 466 · function

```
bool FAnimNode_Mirror_Standalone::GetMirror() const
```

AST · строки 466–469

```
468 Возвращает bMirror
```

<a id="sym-1164326"></a>

## FAnimNode_Mirror_Standalone::GetBlendTimeOnMirrorStateChange

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_Mirror.cpp, строка 471 · function

```
float FAnimNode_Mirror_Standalone::GetBlendTimeOnMirrorStateChange() const
```

AST · строки 471–474

```
473 Возвращает BlendTime
```

<a id="sym-1164327"></a>

## FAnimNode_Mirror_Standalone::GetBoneMirroring

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_Mirror.cpp, строка 476 · function

```
bool FAnimNode_Mirror_Standalone::GetBoneMirroring() const
```

AST · строки 476–479

```
478 Возвращает bBoneMirroring
```

<a id="sym-1164328"></a>

## FAnimNode_Mirror_Standalone::GetCurveMirroring

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_Mirror.cpp, строка 481 · function

```
bool FAnimNode_Mirror_Standalone::GetCurveMirroring() const
```

AST · строки 481–484

```
483 Возвращает bCurveMirroring
```

<a id="sym-1164329"></a>

## FAnimNode_Mirror_Standalone::GetAttributeMirroring

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_Mirror.cpp, строка 486 · function

```
bool FAnimNode_Mirror_Standalone::GetAttributeMirroring() const
```

AST · строки 486–489

```
488 Возвращает bAttributeMirroring
```

<a id="sym-1164330"></a>

## FAnimNode_Mirror_Standalone::GetResetChildOnMirrorStateChange

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_Mirror.cpp, строка 491 · function

```
bool FAnimNode_Mirror_Standalone::GetResetChildOnMirrorStateChange() const
```

AST · строки 491–494

```
493 Возвращает bResetChild
```

<a id="sym-1164331"></a>

## FAnimNode_Mirror_Standalone::SetMirror

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_Mirror.cpp, строка 496 · function

```
bool FAnimNode_Mirror_Standalone::SetMirror(bool bInMirror)
```

AST · строки 496–500

```
498 Записывает в bMirror значение bInMirror
499 Возвращает true
```

<a id="sym-1164332"></a>

## FAnimNode_Mirror_Standalone::SetBlendTimeOnMirrorStateChange

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_Mirror.cpp, строка 501 · function

```
bool FAnimNode_Mirror_Standalone::SetBlendTimeOnMirrorStateChange(float InBlendTime)
```

AST · строки 501–505

```
503 Записывает в BlendTime значение InBlendTime
504 Возвращает true
```

<a id="sym-1164333"></a>

## FAnimNode_Mirror_Standalone::SetBoneMirroring

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_Mirror.cpp, строка 507 · function

```
bool FAnimNode_Mirror_Standalone::SetBoneMirroring(bool bInBoneMirroring)
```

AST · строки 507–512

```
509 Записывает в bBoneMirroring значение bInBoneMirroring
510 Возвращает true
```

<a id="sym-1164334"></a>

## FAnimNode_Mirror_Standalone::SetCurveMirroring

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_Mirror.cpp, строка 514 · function

```
bool FAnimNode_Mirror_Standalone::SetCurveMirroring(bool bInCurveMirroring)
```

AST · строки 514–518

```
516 Записывает в bCurveMirroring значение bInCurveMirroring
517 Возвращает true
```

<a id="sym-1164335"></a>

## FAnimNode_Mirror_Standalone::SetAttributeMirroring

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_Mirror.cpp, строка 520 · function

```
bool FAnimNode_Mirror_Standalone::SetAttributeMirroring(bool bInAttributeMirroring)
```

AST · строки 520–524

```
522 Записывает в bAttributeMirroring значение bInAttributeMirroring
523 Возвращает true
```

<a id="sym-1164336"></a>

## FAnimNode_Mirror_Standalone::SetResetChildOnMirrorStateChange

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_Mirror.cpp, строка 526 · function

```
bool FAnimNode_Mirror_Standalone::SetResetChildOnMirrorStateChange(bool bInResetChildOnMirrorStateChange)
```

AST · строки 526–530

```
528 Записывает в bResetChild значение bInResetChildOnMirrorStateChange
529 Возвращает true
```

<a id="sym-1164337"></a>

## FAnimNode_ModifyCurve::FAnimNode_ModifyCurve

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_ModifyCurve.cpp, строка 12 · function

```
FAnimNode_ModifyCurve::FAnimNode_ModifyCurve()
```

AST · строки 12–16

```
14 Записывает в ApplyMode значение EModifyCurveApplyMode::Blend
15 Записывает в Alpha значение 1.f
```

<a id="sym-1164338"></a>

## FAnimNode_ModifyCurve::Initialize_AnyThread

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_ModifyCurve.cpp, строка 18 · function

```
void FAnimNode_ModifyCurve::Initialize_AnyThread(const FAnimationInitializeContext & Context)
```

AST с фрагментами · строки 18–29

```
20 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(Initialize_AnyThread)
21 Вызывает Super::Initialize_AnyThread(Context)
22 Вызывает SourcePose.Initialize(Context)
25 Если (ApplyMode == EModifyCurveApplyMode::WeightedMovingAverage)
27   Вызывает LastCurve.Empty()
```

<a id="sym-1164339"></a>

## FAnimNode_ModifyCurve::CacheBones_AnyThread

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_ModifyCurve.cpp, строка 31 · function

```
void FAnimNode_ModifyCurve::CacheBones_AnyThread(const FAnimationCacheBonesContext & Context)
```

AST с фрагментами · строки 31–36

```
33 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(CacheBones_AnyThread)
34 Вызывает Super::CacheBones_AnyThread(Context)
35 Вызывает SourcePose.CacheBones(Context)
```

<a id="sym-1164340"></a>

## FAnimNode_ModifyCurve::Evaluate_AnyThread

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_ModifyCurve.cpp, строка 38 · function

```
void FAnimNode_ModifyCurve::Evaluate_AnyThread(FPoseContext & Output)
```

AST с фрагментами · строки 38–131

```
40 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(Evaluate_AnyThread)
41 Вызывает ANIM_MT_SCOPE_CYCLE_COUNTER_VERBOSE(ModifyCurve, !IsInGameThread())
43 Объявляет — FPoseContext SourceData(Output);
44 Вызывает SourcePose.Evaluate(SourceData)
46 Записывает в Output значение SourceData
48 Если (ApplyMode == EModifyCurveApplyMode::WeightedMovingAverage)
53   Объявляет — UE::Anim::FCurveFilter Filter;
54   Вызывает Filter.SetFilterMode(UE::Anim::ECurveFilterMode::AllowOnlyFiltered)
55   Вызывает Filter.Reserve(CurveNames.Num())
56   Цикл — for(int32 CurveIndex = 0; CurveIndex < CurveNames.Num(); ++CurveIndex)
58     Вызывает Filter.Add(CurveNames[CurveIndex], UE::Anim::ECurveFilterFlags::Filtered)
61   Если (CurveMap.Num() > 0)
63     Объявляет — UE::Anim::FCurveFilter MapFilter;
64     Вызывает MapFilter.Reserve(CurveNames.Num())
65     Перебор — for(const TPair<FName, float>& NameValuePair : CurveMap)
67       Вызывает MapFilter.Add(NameValuePair.Key, UE::Anim::ECurveFilterFlags::Filtered)
71     Вызывает UE::Anim::FNamedValueArrayUtils::Union(Filter, MapFilter, [](UE::Anim::FCurveFilterElement& InOutElement, const UE::Anim::FCurveFilterElement& InElement, UE::Anim::ENamedValueUnionFlags InFlags) { if(EnumHasAnyFlags(InFlags, UE::Anim::ENamedValueUnionFlags::ValidArg1)) { InOutElement.Flags = InElement.Flags; } })
82   Вызывает UE::Anim::FCurveUtils::Filter(LastCurve, Filter)
85   Вызывает UE::Anim::FNamedValueArrayUtils::Union(Output.Curve, LastCurve, [this](UE::Anim::FCurveElement& InOutResult, const UE::Anim::FCurveElement& InCurveElement, UE::Anim::ENamedValueUnionFlags InFlags) { // Only apply curves that we are overriding if(EnumHasAnyFlags(InFlags, UE::Anim::ENamedValueUnionFlags::ValidArg1)) { InOutResult.Value = ProcessCurveWMAOperation(InOutResult.Value, InCurveElement.Value); } })
96   Вызывает LastCurve.CopyFrom(Output.Curve)
98 Иначе
101   Объявляет — FBlendedCurve Curve;
102   Вызывает Curve.Reserve(CurveNames.Num())
103   Цикл — for(int32 CurveIndex = 0; CurveIndex < CurveNames.Num(); ++CurveIndex)
105     Вызывает Curve.Add(CurveNames[CurveIndex], CurveValues[CurveIndex])
108   Если (CurveMap.Num() > 0)
110     Объявляет — FBlendedCurve MapCurve;
111     Вызывает MapCurve.Reserve(CurveNames.Num())
112     Перебор — for(const TPair<FName, float>& NameValuePair : CurveMap)
114       Вызывает MapCurve.Add(NameValuePair.Key, NameValuePair.Value)
118     Вызывает Curve.Combine(MapCurve)
121   Вызывает UE::Anim::FNamedValueArrayUtils::Union(Output.Curve, Curve, [this](UE::Anim::FCurveElement& InOutResult, const UE::Anim::FCurveElement& InCurveElement, UE::Anim::ENamedValueUnionFlags InFlags) { // Only apply curves that we are overriding if(EnumHasAnyFlags(InFlags, UE::Anim::ENamedValueUnionFlags::ValidArg1)) { InOutResult.Value = ProcessCurveOperation(InOutResult.Value, InCurveElement.Value); } })
```

<a id="sym-1164341"></a>

## FAnimNode_ModifyCurve::Evaluate_AnyThread::__anondfc028210102

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_ModifyCurve.cpp, строка 73 · function

```
FAnimNode_ModifyCurve::Evaluate_AnyThread::__anondfc028210102(UE::Anim::FCurveFilterElement& InOutElement, const UE::Anim::FCurveFilterElement& InElement, UE::Anim::ENamedValueUnionFlags InFlags)
```

Лямбда AST · строки 73–78

```
72 Захват лямбды — []
74 Если (EnumHasAnyFlags(InFlags, UE::Anim::ENamedValueUnionFlags::ValidArg1))
76   Записывает в InOutElement.Flags значение InElement.Flags
```

<a id="sym-1164342"></a>

## FAnimNode_ModifyCurve::Evaluate_AnyThread::__anondfc028210202

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_ModifyCurve.cpp, строка 87 · function

```
FAnimNode_ModifyCurve::Evaluate_AnyThread::__anondfc028210202(UE::Anim::FCurveElement& InOutResult, const UE::Anim::FCurveElement& InCurveElement, UE::Anim::ENamedValueUnionFlags InFlags)
```

Лямбда AST · строки 87–93

```
86 Захват лямбды — [this]
89 Если (EnumHasAnyFlags(InFlags, UE::Anim::ENamedValueUnionFlags::ValidArg1))
91   Записывает в InOutResult.Value значение ProcessCurveWMAOperation(InOutResult.Value, InCurveElement.Value)
```

<a id="sym-1164343"></a>

## FAnimNode_ModifyCurve::Evaluate_AnyThread::__anondfc028210302

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_ModifyCurve.cpp, строка 123 · function

```
FAnimNode_ModifyCurve::Evaluate_AnyThread::__anondfc028210302(UE::Anim::FCurveElement& InOutResult, const UE::Anim::FCurveElement& InCurveElement, UE::Anim::ENamedValueUnionFlags InFlags)
```

Лямбда AST · строки 123–129

```
122 Захват лямбды — [this]
125 Если (EnumHasAnyFlags(InFlags, UE::Anim::ENamedValueUnionFlags::ValidArg1))
127   Записывает в InOutResult.Value значение ProcessCurveOperation(InOutResult.Value, InCurveElement.Value)
```

<a id="sym-1164344"></a>

## FAnimNode_ModifyCurve::ProcessCurveOperation

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_ModifyCurve.cpp, строка 133 · function

```
float FAnimNode_ModifyCurve::ProcessCurveOperation(float CurrentValue,float NewValue) const
```

AST · строки 133–158

```
135 Объявляет — float UseNewValue = CurrentValue;
138 Если (ApplyMode == EModifyCurveApplyMode::Add)
140   Записывает в UseNewValue значение CurrentValue + NewValue
142 Иначе
142   Если (ApplyMode == EModifyCurveApplyMode::Scale)
144     Записывает в UseNewValue значение CurrentValue * NewValue
146   Иначе
146     Если (ApplyMode == EModifyCurveApplyMode::RemapCurve)
148       Объявляет — const float RemapScale = 1.f / FMath::Max(1.f - NewValue, 0.01f);
149       Записывает в UseNewValue значение FMath::Min(FMath::Max(CurrentValue - NewValue, 0.f) * RemapScale, 1.f)
151     Иначе
151       Если (ApplyMode == EModifyCurveApplyMode::Blend)
153         Записывает в UseNewValue значение NewValue
156 Объявляет — const float UseAlpha = FMath::Clamp(Alpha, 0.f, 1.f);
157 Возвращает FMath::Lerp(CurrentValue, UseNewValue, UseAlpha)
```

<a id="sym-1164345"></a>

## FAnimNode_ModifyCurve::ProcessCurveWMAOperation

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_ModifyCurve.cpp, строка 160 · function

```
float FAnimNode_ModifyCurve::ProcessCurveWMAOperation(float CurrentValue,float LastValue) const
```

Возвращает результат FMath::WeightedMovingAverage с аргументами CurrentValue, LastValue, Alpha. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 160–163

```
162 Возвращает FMath::WeightedMovingAverage(CurrentValue, LastValue, Alpha)
```

<a id="sym-1164346"></a>

## FAnimNode_ModifyCurve::Update_AnyThread

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_ModifyCurve.cpp, строка 165 · function

```
void FAnimNode_ModifyCurve::Update_AnyThread(const FAnimationUpdateContext & Context)
```

AST с фрагментами · строки 165–174

```
167 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(Update_AnyThread)
170 Вызывает SourcePose.Update(Context)
173 Вызывает GetEvaluateGraphExposedInputs().Execute(Context)
```

<a id="sym-1164347"></a>

## FAnimNode_ModifyCurve::GatherDebugData

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_ModifyCurve.cpp, строка 176 · function

```
void FAnimNode_ModifyCurve::GatherDebugData(FNodeDebugData & DebugData)
```

AST с фрагментами · строки 176–184

```
178 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(GatherDebugData)
179 Объявляет — FString DebugLine = DebugData.GetNodeName(this);
180 Обновляет DebugLine операцией += с FString::Printf(TEXT("(Alpha: %.2f)"), Alpha)
181 Вызывает DebugData.AddDebugItem(DebugLine)
183 Вызывает SourcePose.GatherDebugData(DebugData)
```

<a id="sym-1164348"></a>

## FAnimNode_ModifyCurve::AddCurve

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_ModifyCurve.cpp, строка 188 · function

```
void FAnimNode_ModifyCurve::AddCurve(const FName & InName,float InValue)
```

AST · строки 188–192

```
190 Вызывает CurveValues.Add(InValue)
191 Вызывает CurveNames.Add(InName)
```

<a id="sym-1164349"></a>

## FAnimNode_ModifyCurve::RemoveCurve

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_ModifyCurve.cpp, строка 194 · function

```
void FAnimNode_ModifyCurve::RemoveCurve(int32 PoseIndex)
```

AST · строки 194–198

```
196 Вызывает CurveValues.RemoveAt(PoseIndex)
197 Вызывает CurveNames.RemoveAt(PoseIndex)
```

<a id="sym-1164350"></a>

## FAnimNode_MultiWayBlend::Initialize_AnyThread

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_MultiWayBlend.cpp, строка 21 · function

```
void FAnimNode_MultiWayBlend::Initialize_AnyThread(const FAnimationInitializeContext & Context)
```

AST с фрагментами · строки 21–38

```
23 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(Initialize_AnyThread)
24 Вызывает FAnimNode_Base::Initialize_AnyThread(Context)
27 Если (!ensure(Poses.Num() == DesiredAlphas.Num()))
29   Вызывает DesiredAlphas.Init(0.f, Poses.Num())
32 Вызывает UpdateCachedAlphas()
34 Перебор — for (FPoseLink& Pose : Poses)
36   Вызывает Pose.Initialize(Context)
```

<a id="sym-1164351"></a>

## FAnimNode_MultiWayBlend::CacheBones_AnyThread

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_MultiWayBlend.cpp, строка 40 · function

```
void FAnimNode_MultiWayBlend::CacheBones_AnyThread(const FAnimationCacheBonesContext & Context)
```

AST с фрагментами · строки 40–47

```
42 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(CacheBones_AnyThread)
43 Перебор — for (FPoseLink& Pose : Poses)
45   Вызывает Pose.CacheBones(Context)
```

<a id="sym-1164352"></a>

## FAnimNode_MultiWayBlend::UpdateCachedAlphas

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_MultiWayBlend.cpp, строка 49 · function

```
void FAnimNode_MultiWayBlend::UpdateCachedAlphas()
```

AST · строки 49–92

```
51 Объявляет — float TotalAlpha = GetTotalAlpha();
53 Если (DesiredAlphas.Num() > 0)
55   Если (DesiredAlphas.Num() != CachedAlphas.Num())
57     Вызывает CachedAlphas.Init(0.f, DesiredAlphas.Num())
59   Иначе
61     Вызывает FMemory::Memzero(CachedAlphas.GetData(), CachedAlphas.GetAllocatedSize())
64 Иначе
66   Вызывает CachedAlphas.Reset()
69 Объявляет — const float ActualTotalAlpha = AlphaScaleBias.ApplyTo(TotalAlpha);
70 Если (ActualTotalAlpha > ZERO_ANIMWEIGHT_THRESH)
72   Если (bNormalizeAlpha)
75     Цикл — for (int32 AlphaIndex = 0; AlphaIndex < DesiredAlphas.Num(); ++AlphaIndex)
78       Записывает в CachedAlphas[AlphaIndex] значение AlphaScaleBias.ApplyTo(DesiredAlphas[AlphaIndex] / TotalAlpha)
81   Иначе
83     Цикл — for (int32 AlphaIndex = 0; AlphaIndex < DesiredAlphas.Num(); ++AlphaIndex)
86       Записывает в CachedAlphas[AlphaIndex] значение AlphaScaleBias.ApplyTo(DesiredAlphas[AlphaIndex])
91 Вызывает ensure(Poses.Num() == CachedAlphas.Num())
```

<a id="sym-1164353"></a>

## FAnimNode_MultiWayBlend::Update_AnyThread

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_MultiWayBlend.cpp, строка 94 · function

```
void FAnimNode_MultiWayBlend::Update_AnyThread(const FAnimationUpdateContext & Context)
```

AST с фрагментами · строки 94–110

```
96 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(Update_AnyThread)
97 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FAnimationNode_MultiWayBlend_Update)
98 Вызывает GetEvaluateGraphExposedInputs().Execute(Context)
99 Вызывает UpdateCachedAlphas()
101 Цикл — for (int32 PoseIndex = 0; PoseIndex < Poses.Num(); ++PoseIndex)
104   Объявляет — float CurrentAlpha = CachedAlphas[PoseIndex];
105   Если (CurrentAlpha > ZERO_ANIMWEIGHT_THRESH)
107     Вызывает Poses[PoseIndex].Update(Context.FractionalWeight(CurrentAlpha))
```

<a id="sym-1164354"></a>

## FAnimNode_MultiWayBlend::Evaluate_AnyThread

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_MultiWayBlend.cpp, строка 112 · function

```
void FAnimNode_MultiWayBlend::Evaluate_AnyThread(FPoseContext & Output)
```

AST с фрагментами · строки 112–187

```
114 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(Evaluate_AnyThread)
115 Вызывает ANIM_MT_SCOPE_CYCLE_COUNTER_VERBOSE(MultiWayBlend, !IsInGameThread())
119 Объявляет — FMultiBlendData& BlendData = FMultiBlendData::Get();
120 Объявляет — TArray<FCompactPose, TInlineAllocator<8>>& SourcePoses = BlendData.SourcePoses;
121 Объявляет — TArray<FBlendedCurve, TInlineAllocator<8>>& SourceCurves = BlendData.SourceCurves;
122 Объявляет — TArray<UE::Anim::FStackAttributeContainer, TInlineAllocator<8>>& SourceAttributes = BlendData.SourceAttributes;
123 Объявляет — TArray<float, TInlineAllocator<8>>& SourceWeights = BlendData.SourceWeights;
125 Объявляет — const int32 SourcePosesInitialNum = SourcePoses.Num();
126 Объявляет — int32 SourcePosesAdded = 0;
127 Если (ensure(Poses.Num() == CachedAlphas.Num()))
129   Цикл — for (int32 PoseIndex = 0; PoseIndex < Poses.Num(); ++PoseIndex)
131     Объявляет — const float CurrentAlpha = CachedAlphas[PoseIndex];
132     Если (CurrentAlpha > ZERO_ANIMWEIGHT_THRESH)
135       Объявляет — FPoseContext PoseContext(Output);
136       Вызывает Poses[PoseIndex].Evaluate(PoseContext)
139       Объявляет — FCompactPose& SourcePose = SourcePoses.AddDefaulted_GetRef();
140       Вызывает SourcePose.MoveBonesFrom(PoseContext.Pose)
142       Объявляет — FBlendedCurve& SourceCurve = SourceCurves.AddDefaulted_GetRef();
143       Вызывает SourceCurve.MoveFrom(PoseContext.Curve)
145       Объявляет — UE::Anim::FStackAttributeContainer& SourceAttribute = SourceAttributes.AddDefaulted_GetRef();
146       Вызывает SourceAttribute.MoveFrom(PoseContext.CustomAttributes)
148       Вызывает SourceWeights.Add(CurrentAlpha)
150       Операция — ++SourcePosesAdded
155 Если (SourcePosesAdded > 0)
158   Объявляет — TArrayView<FCompactPose> SourcePosesView = MakeArrayView(&SourcePoses[SourcePosesInitialNum], SourcePosesAdded);
159   Объявляет — TArrayView<FBlendedCurve> SourceCurvesView = MakeArrayView(&SourceCurves[SourcePosesInitialNum], SourcePosesAdded);
160   Объявляет — TArrayView<UE::Anim::FStackAttributeContainer> SourceAttributesView = MakeArrayView(&SourceAttributes[SourcePosesInitialNum], SourcePosesAdded);
161   Объявляет — TArrayView<float> SourceWeightsView = MakeArrayView(&SourceWeights[SourcePosesInitialNum], SourcePosesAdded);
163   Объявляет — FAnimationPoseData AnimationPoseData(Output);
165   Вызывает FAnimationRuntime::BlendPosesTogether(SourcePosesView, SourceCurvesView, SourceAttributesView, SourceWeightsView, AnimationPoseData)
168   Вызывает Output.Pose.NormalizeRotations()
171   Вызывает SourcePoses.SetNum(SourcePosesInitialNum, EAllowShrinking::No)
172   Вызывает SourceCurves.SetNum(SourcePosesInitialNum, EAllowShrinking::No)
173   Вызывает SourceWeights.SetNum(SourcePosesInitialNum, EAllowShrinking::No)
174   Вызывает SourceAttributes.SetNum(SourcePosesInitialNum, EAllowShrinking::No)
176 Иначе
178   Если (bAdditiveNode)
180     Вызывает Output.ResetToAdditiveIdentity()
182   Иначе
184     Вызывает Output.ResetToRefPose()
```

<a id="sym-1164355"></a>

## FAnimNode_MultiWayBlend::GatherDebugData

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_MultiWayBlend.cpp, строка 189 · function

```
void FAnimNode_MultiWayBlend::GatherDebugData(FNodeDebugData & DebugData)
```

AST с фрагментами · строки 189–199

```
191 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(GatherDebugData)
192 Объявляет — FString DebugLine = DebugData.GetNodeName(this);
193 Вызывает DebugData.AddDebugItem(DebugLine)
195 Цикл — for (int32 PoseIndex=0; PoseIndex <Poses.Num(); ++PoseIndex)
197   Вызывает Poses[PoseIndex].GatherDebugData(DebugData.BranchFlow(CachedAlphas[PoseIndex]))
```

<a id="sym-1164356"></a>

## FAnimNode_PoseBlendNode::FAnimNode_PoseBlendNode

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_PoseBlendNode.cpp, строка 13 · function

```
FAnimNode_PoseBlendNode::FAnimNode_PoseBlendNode()
```

AST · строки 13–17

```
14 Инициализирует — : CustomCurve(nullptr)
16 Записывает в BlendOption значение UE::Anim::DefaultBlendOption
```

<a id="sym-1164357"></a>

## FAnimNode_PoseBlendNode::Initialize_AnyThread

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_PoseBlendNode.cpp, строка 19 · function

```
void FAnimNode_PoseBlendNode::Initialize_AnyThread(const FAnimationInitializeContext & Context)
```

AST с фрагментами · строки 19–25

```
21 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(Initialize_AnyThread)
22 Вызывает FAnimNode_PoseHandler::Initialize_AnyThread(Context)
24 Вызывает SourcePose.Initialize(Context)
```

<a id="sym-1164358"></a>

## FAnimNode_PoseBlendNode::CacheBones_AnyThread

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_PoseBlendNode.cpp, строка 27 · function

```
void FAnimNode_PoseBlendNode::CacheBones_AnyThread(const FAnimationCacheBonesContext & Context)
```

AST с фрагментами · строки 27–32

```
29 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(CacheBones_AnyThread)
30 Вызывает FAnimNode_PoseHandler::CacheBones_AnyThread(Context)
31 Вызывает SourcePose.CacheBones(Context)
```

<a id="sym-1164359"></a>

## FAnimNode_PoseBlendNode::UpdateAssetPlayer

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_PoseBlendNode.cpp, строка 34 · function

```
void FAnimNode_PoseBlendNode::UpdateAssetPlayer(const FAnimationUpdateContext & Context)
```

AST · строки 34–38

```
36 Вызывает FAnimNode_PoseHandler::UpdateAssetPlayer(Context)
37 Вызывает SourcePose.Update(Context)
```

<a id="sym-1164360"></a>

## FAnimNode_PoseBlendNode::Evaluate_AnyThread

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_PoseBlendNode.cpp, строка 40 · function

```
void FAnimNode_PoseBlendNode::Evaluate_AnyThread(FPoseContext & Output)
```

AST с фрагментами · строки 40–92

```
42 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(Evaluate_AnyThread)
43 Вызывает ANIM_MT_SCOPE_CYCLE_COUNTER(PoseBlendNodeEvaluate, !IsInGameThread())
45 Объявляет — FPoseContext SourceData(Output);
46 Вызывает SourcePose.Evaluate(SourceData)
48 Объявляет — bool bValidPose = false;
50 Объявляет — const UPoseAsset* CachedPoseAsset = CurrentPoseAsset.Get();
51 Если (CachedPoseAsset && PoseExtractContext.PoseCurves.Num() > 0 && CachedPoseAsset->GetSkeleton() != nullptr)
53   Объявляет — FPoseContext CurrentPose(Output);
56   Вызывает UE::Anim::FCurveUtils::BulkGet(SourceData.Curve, BulkCurves, [this](const UE::Anim::FNamedIndexElement& InBulkElement, float InValue) { // Remap using chosen BlendOption const float RemappedValue = FAlphaBlend::AlphaToBlendOption(InValue, BlendOption, CustomCurve); PoseExtractContext.PoseCurves[InBulkElement.Index].Value = RemappedValue; })
63   Объявляет — FAnimationPoseData CurrentAnimationPoseData(CurrentPose);
64   Если (CachedPoseAsset->GetAnimationPose(CurrentAnimationPoseData, PoseExtractContext, bIgnorePoseAssetSourceAnimationCurves))
67     Если (CachedPoseAsset->IsValidAdditive())
69       Записывает в Output значение SourceData
71       Объявляет — FAnimationPoseData BaseAnimationPoseData(Output);
72       Вызывает FAnimationRuntime::AccumulateAdditivePose(BaseAnimationPoseData, CurrentAnimationPoseData, 1.f, EAdditiveAnimationType::AAT_LocalSpaceBase)
74     Иначе
77       Объявляет — FAnimationPoseData OutputAnimationPoseData(Output);
78       Объявляет — const FAnimationPoseData SourceAnimationPoseData(SourceData);
80       Вызывает FAnimationRuntime::BlendTwoPosesTogetherPerBone(SourceAnimationPoseData, CurrentAnimationPoseData, BoneBlendWeights, OutputAnimationPoseData)
83     Записывает в bValidPose значение true
88 Если (!bValidPose)
90   Записывает в Output значение SourceData
```

<a id="sym-1164361"></a>

## FAnimNode_PoseBlendNode::Evaluate_AnyThread::__anon581940b60102

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_PoseBlendNode.cpp, строка 57 · function

```
FAnimNode_PoseBlendNode::Evaluate_AnyThread::__anon581940b60102(const UE::Anim::FNamedIndexElement& InBulkElement, float InValue)
```

Лямбда AST · строки 57–61

```
56 Захват лямбды — [this]
59 Объявляет — const float RemappedValue = FAlphaBlend::AlphaToBlendOption(InValue, BlendOption, CustomCurve);
60 Записывает в PoseExtractContext.PoseCurves[InBulkElement.Index].Value значение RemappedValue
```

<a id="sym-1164362"></a>

## FAnimNode_PoseBlendNode::GatherDebugData

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_PoseBlendNode.cpp, строка 94 · function

```
void FAnimNode_PoseBlendNode::GatherDebugData(FNodeDebugData & DebugData)
```

AST с фрагментами · строки 94–99

```
96 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(GatherDebugData)
97 Вызывает FAnimNode_PoseHandler::GatherDebugData(DebugData)
98 Вызывает SourcePose.GatherDebugData(DebugData.BranchFlow(1.f))
```

<a id="sym-1164363"></a>

## FAnimNode_PoseBlendNode::RebuildPoseList

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_PoseBlendNode.cpp, строка 101 · function

```
void FAnimNode_PoseBlendNode::RebuildPoseList(const FBoneContainer & InBoneContainer,const UPoseAsset * InPoseAsset)
```

AST · строки 101–111

```
103 Вызывает FAnimNode_PoseHandler::RebuildPoseList(InBoneContainer, InPoseAsset)
105 Вызывает BulkCurves.Empty()
106 Цикл — for (int32 PoseIdx = 0; PoseIdx < PoseExtractContext.PoseCurves.Num(); ++PoseIdx)
108   Объявляет — FPoseCurve& PoseCurve = PoseExtractContext.PoseCurves[PoseIdx];
109   Вызывает BulkCurves.Add(PoseCurve.Name, BulkCurves.Num())
```

<a id="sym-1164364"></a>

## FAnimNode_PoseByName::Initialize_AnyThread

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_PoseByName.cpp, строка 12 · function

```
void FAnimNode_PoseByName::Initialize_AnyThread(const FAnimationInitializeContext & Context)
```

AST с фрагментами · строки 12–16

```
14 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(Initialize_AnyThread)
15 Вызывает FAnimNode_PoseHandler::Initialize_AnyThread(Context)
```

<a id="sym-1164365"></a>

## FAnimNode_PoseByName::RebuildPoseList

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_PoseByName.cpp, строка 18 · function

```
void FAnimNode_PoseByName::RebuildPoseList(const FBoneContainer & InBoneContainer,const UPoseAsset * InPoseAsset)
```

AST · строки 18–28

```
20 Вызывает PoseExtractContext.PoseCurves.Reset()
21 Объявляет — const TArray<FName>& PoseNames = InPoseAsset->GetPoseFNames();
22 Объявляет — const int32 PoseIndex = InPoseAsset->GetPoseIndexByName(PoseName);
23 Если (PoseIndex != INDEX_NONE)
26   Вызывает PoseExtractContext.PoseCurves.Add(FPoseCurve(PoseIndex, PoseNames[PoseIndex], 0.f))
```

<a id="sym-1164366"></a>

## FAnimNode_PoseByName::UpdateAssetPlayer

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_PoseByName.cpp, строка 30 · function

```
void FAnimNode_PoseByName::UpdateAssetPlayer(const FAnimationUpdateContext & Context)
```

AST · строки 30–43

```
32 Вызывает FAnimNode_PoseHandler::UpdateAssetPlayer(Context)
35 Если (CurrentPoseName != PoseName)
37   Вызывает RebuildPoseList(Context.AnimInstanceProxy->GetRequiredBones(), PoseAsset)
38   Записывает в CurrentPoseName значение PoseName
41 Вызывает TRACE_ANIM_NODE_VALUE(Context, TEXT("Pose Asset"), CurrentPoseAsset.IsValid() ? *CurrentPoseAsset.Get()->GetName() : TEXT("None"))
42 Вызывает TRACE_ANIM_NODE_VALUE(Context, TEXT("Pose"), *PoseName.ToString())
```

<a id="sym-1164367"></a>

## FAnimNode_PoseByName::Evaluate_AnyThread

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_PoseByName.cpp, строка 45 · function

```
void FAnimNode_PoseByName::Evaluate_AnyThread(FPoseContext & Output)
```

AST с фрагментами · строки 45–63

```
47 Фрагмент с неоднозначным синтаксисом — DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(Evaluate_AnyThread) // make sure we have curve to eval const
49 Объявляет — UPoseAsset* CachedPoseAsset = CurrentPoseAsset.Get();
50 Если (CachedPoseAsset && PoseExtractContext.PoseCurves.Num() > 0 && CurrentPoseAsset->GetSkeleton() != nullptr)
53   Записывает в PoseExtractContext.PoseCurves[0].Value значение PoseWeight
56   Объявляет — FAnimationPoseData OutputAnimationPoseData(Output);
57   Вызывает CurrentPoseAsset->GetAnimationPose(OutputAnimationPoseData, PoseExtractContext)
59 Иначе
61   Вызывает Output.ResetToRefPose()
```

<a id="sym-1164368"></a>

## FAnimNode_PoseByName::GatherDebugData

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_PoseByName.cpp, строка 65 · function

```
void FAnimNode_PoseByName::GatherDebugData(FNodeDebugData & DebugData)
```

AST с фрагментами · строки 65–72

```
67 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(GatherDebugData)
68 Объявляет — FString DebugLine = DebugData.GetNodeName(this);
70 Обновляет DebugLine операцией += с FString::Printf(TEXT("('%s' Pose: %s)"), CurrentPoseAsset.IsValid()? *CurrentPoseAsset.Get()->GetName() : TEXT("None"), *PoseName.ToString())
71 Вызывает DebugData.AddDebugItem(DebugLine, true)
```

<a id="sym-1164369"></a>

## FAnimNode_PoseDriver::FAnimNode_PoseDriver

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_PoseDriver.cpp, строка 13 · function

```
FAnimNode_PoseDriver::FAnimNode_PoseDriver()
```

AST · строки 13–28

```
14 Инициализирует — : DriveSource(EPoseDriverSource::Rotation) , DriveOutput(EPoseDriverOutput::DrivePoses) , LODThreshold(INDEX_NONE)
18 Записывает в RBFParams.DistanceMethod значение ERBFDistanceMethod::SwingAngle
20 Ветка препроцессора — #if WITH_EDITORONLY_DATA
21   Записывает в SoloTargetIndex значение INDEX_NONE
22   Записывает в bSoloDrivenOnly значение false
24   Записывает в RadialScaling_DEPRECATED значение 0.25f
25   Записывает в Type_DEPRECATED значение EPoseDriverType::SwingOnly
26   Записывает в TwistAxis_DEPRECATED значение BA_X
```

<a id="sym-1164370"></a>

## FAnimNode_PoseDriver::Initialize_AnyThread

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_PoseDriver.cpp, строка 30 · function

```
void FAnimNode_PoseDriver::Initialize_AnyThread(const FAnimationInitializeContext & Context)
```

AST с фрагментами · строки 30–36

```
32 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(Initialize_AnyThread)
33 Вызывает FAnimNode_PoseHandler::Initialize_AnyThread(Context)
35 Вызывает SourcePose.Initialize(Context)
```

<a id="sym-1164371"></a>

## FAnimNode_PoseDriver::RebuildPoseList

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_PoseDriver.cpp, строка 38 · function

```
void FAnimNode_PoseDriver::RebuildPoseList(const FBoneContainer & InBoneContainer,const UPoseAsset * InPoseAsset)
```

AST · строки 38–60

```
41 Вызывает PoseExtractContext.PoseCurves.Reset()
42 Объявляет — const USkeleton* Skeleton = InPoseAsset->GetSkeleton();
43 Если (Skeleton)
45   Объявляет — const TArray<FName>& PoseNames = InPoseAsset->GetPoseFNames();
46   Перебор — for (FPoseDriverTarget& PoseTarget : PoseTargets)
48     Объявляет — const int32 PoseIndex = InPoseAsset->GetPoseIndexByName(PoseTarget.DrivenName);
49     Если (PoseIndex != INDEX_NONE)
52       Записывает в PoseTarget.PoseCurveIndex значение PoseExtractContext.PoseCurves.Add(FPoseCurve(PoseIndex, PoseNames[PoseIndex], 0.f))
54     Иначе
56       Записывает в PoseTarget.PoseCurveIndex значение INDEX_NONE
```

<a id="sym-1164372"></a>

## FAnimNode_PoseDriver::CacheBones_AnyThread

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_PoseDriver.cpp, строка 62 · function

```
void FAnimNode_PoseDriver::CacheBones_AnyThread(const FAnimationCacheBonesContext & Context)
```

AST с фрагментами · строки 62–135

```
64 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(CacheBones_AnyThread)
65 Вызывает FAnimNode_PoseHandler::CacheBones_AnyThread(Context)
68 Вызывает SourcePose.CacheBones(Context)
70 Объявляет — const FBoneContainer& BoneContainer = Context.AnimInstanceProxy->GetRequiredBones();
73 Перебор — for (FBoneReference& SourceBoneRef : SourceBones)
75   Вызывает SourceBoneRef.Initialize(BoneContainer)
78 Перебор — for (FBoneReference& OnlyDriveBoneRef : OnlyDriveBones)
80   Вызывает OnlyDriveBoneRef.Initialize(BoneContainer)
83 Вызывает EvalSpaceBone.Initialize(BoneContainer)
86 Перебор — for (FBoneReference& SourceBoneRef : SourceBones)
88   Объявляет — const FCompactPoseBoneIndex SourceCompactIndex = SourceBoneRef.GetCompactPoseIndex(BoneContainer);
89   Если (BoneBlendWeights.IsValidIndex(SourceCompactIndex.GetInt()))
91     Записывает в BoneBlendWeights[SourceCompactIndex.GetInt()] значение 0.f
96 Записывает в bHasOnlyDriveBones значение false
97 Перебор — for (const FBoneReference& BoneRef : OnlyDriveBones)
99   Если (!BoneRef.BoneName.IsNone())
101     Записывает в bHasOnlyDriveBones значение true
102     Выходит из ближайшего цикла или switch — break;
107 Вызывает BonesToFilter.Reset()
108 Если (bHasOnlyDriveBones && CurrentPoseAsset.IsValid())
111   Вызывает check(BoneBlendWeights.Num() == BoneContainer.GetBoneIndicesArray().Num())
113   Объявляет — const TArray<FName> TrackNames = CurrentPoseAsset.Get()->GetTrackNames();
114   Перебор — for (const auto& TrackName : TrackNames)
117     Если (!IsBoneDriven(TrackName))
119       Объявляет — int32 MeshBoneIndex = BoneContainer.GetPoseBoneIndexForBoneName(TrackName);
120       Объявляет — FCompactPoseBoneIndex CompactBoneIndex = BoneContainer.MakeCompactPoseIndex(FMeshPoseBoneIndex(MeshBoneIndex));
121       Если (CompactBoneIndex != INDEX_NONE)
123         Записывает в BoneBlendWeights[CompactBoneIndex.GetInt()] значение 0.f
124         Вызывает BonesToFilter.Add(CompactBoneIndex)
130 Вызывает PoseExtractContext.BonesRequired.SetNumZeroed(BoneBlendWeights.Num())
131 Цикл — for (int32 BoneIndex = 0; BoneIndex < BoneBlendWeights.Num(); BoneIndex++)
133   Записывает в PoseExtractContext.BonesRequired[BoneIndex] значение BoneBlendWeights[BoneIndex] > SMALL_NUMBER
```

<a id="sym-1164373"></a>

## FAnimNode_PoseDriver::UpdateAssetPlayer

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_PoseDriver.cpp, строка 137 · function

```
void FAnimNode_PoseDriver::UpdateAssetPlayer(const FAnimationUpdateContext & Context)
```

AST · строки 137–141

```
139 Вызывает FAnimNode_PoseHandler::UpdateAssetPlayer(Context)
140 Вызывает SourcePose.Update(Context)
```

<a id="sym-1164374"></a>

## FAnimNode_PoseDriver::GatherDebugData

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_PoseDriver.cpp, строка 143 · function

```
void FAnimNode_PoseDriver::GatherDebugData(FNodeDebugData & DebugData)
```

AST с фрагментами · строки 143–148

```
145 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(GatherDebugData)
146 Вызывает FAnimNode_PoseHandler::GatherDebugData(DebugData)
147 Вызывает SourcePose.GatherDebugData(DebugData.BranchFlow(1.f))
```

<a id="sym-1164375"></a>

## FAnimNode_PoseDriver::GetRadiusForTarget

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_PoseDriver.cpp, строка 150 · function

```
float FAnimNode_PoseDriver::GetRadiusForTarget(const FRBFTarget & Target) const
```

Возвращает результат FRBFSolver::GetRadiusForTarget с аргументами Target, RBFParams. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 150–153

```
152 Возвращает FRBFSolver::GetRadiusForTarget(Target, RBFParams)
```

<a id="sym-1164376"></a>

## FAnimNode_PoseDriver::IsBoneDriven

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_PoseDriver.cpp, строка 155 · function

```
bool FAnimNode_PoseDriver::IsBoneDriven(FName BoneName) const
```

AST · строки 155–166

```
157 Перебор — for (const FBoneReference& BoneRef : OnlyDriveBones)
159   Если (BoneRef.BoneName == BoneName)
161     Возвращает true
165 Возвращает false
```

<a id="sym-1164377"></a>

## FAnimNode_PoseDriver::GetRBFTargets

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_PoseDriver.cpp, строка 169 · function

```
void FAnimNode_PoseDriver::GetRBFTargets(TArray<FRBFTarget> & OutTargets,const FBoneContainer * BoneContainer) const
```

AST · строки 169–244

```
171 Вызывает OutTargets.Reset()
172 Вызывает OutTargets.AddZeroed(PoseTargets.Num())
175 Цикл — for (int32 TargetIdx = 0; TargetIdx < PoseTargets.Num(); TargetIdx++)
177   Объявляет — FRBFTarget& RBFTarget = OutTargets[TargetIdx];
178   Объявляет — const FPoseDriverTarget& PoseTarget = PoseTargets[TargetIdx];
182   Цикл — for (int32 SourceIdx = 0; SourceIdx < SourceBones.Num(); SourceIdx++)
184     Если (PoseTarget.BoneTransforms.IsValidIndex(SourceIdx))
186       Объявляет — const FPoseDriverTransform& BoneTransform = PoseTarget.BoneTransforms[SourceIdx];
189       Объявляет — FTransform RefBoneTransform = FTransform::Identity;
190       Если (bEvalFromRefPose && BoneContainer)
192         Объявляет — const FBoneReference& BoneReference = SourceBones[SourceIdx];
193         Если (BoneReference.HasValidSetup())
195           Объявляет — const FCompactPoseBoneIndex CompactPoseIndex = BoneReference.CachedCompactPoseIndex;
196           Если (CompactPoseIndex < BoneContainer->GetCompactPoseNumBones())
198             Записывает в RefBoneTransform значение BoneContainer->GetRefPoseTransform(CompactPoseIndex)
204       Если (DriveSource == EPoseDriverSource::Translation)
207         Если (bEvalFromRefPose)
209           Вызывает RBFTarget.AddFromVector(RefBoneTransform.Inverse().TransformPosition(BoneTransform.TargetTranslation))
211         Иначе
213           Вызывает RBFTarget.AddFromVector(BoneTransform.TargetTranslation)
218       Иначе
221         Если (bEvalFromRefPose)
223           Объявляет — const FQuat TargetRotation = BoneTransform.TargetRotation.Quaternion();
224           Вызывает RBFTarget.AddFromRotator(RefBoneTransform.Inverse().TransformRotation(TargetRotation).Rotator())
226         Иначе
228           Вызывает RBFTarget.AddFromRotator(BoneTransform.TargetRotation)
232     Иначе
234       Вызывает RBFTarget.AddFromVector(FVector::ZeroVector)
238   Записывает в RBFTarget.ScaleFactor значение PoseTarget.TargetScale
239   Записывает в RBFTarget.bApplyCustomCurve значение PoseTarget.bApplyCustomCurve
240   Записывает в RBFTarget.CustomCurve значение PoseTarget.CustomCurve
241   Записывает в RBFTarget.DistanceMethod значение PoseTarget.DistanceMethod
242   Записывает в RBFTarget.FunctionType значение PoseTarget.FunctionType
```

<a id="sym-1164378"></a>

## FAnimNode_PoseDriver::Evaluate_AnyThread

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_PoseDriver.cpp, строка 247 · function

```
void FAnimNode_PoseDriver::Evaluate_AnyThread(FPoseContext & Output)
```

AST с фрагментами · строки 247–505

```
249 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(Evaluate_AnyThread)
250 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_PoseDriver_Eval)
252 Если (!IsLODEnabled(Output.AnimInstanceProxy))
254   Вызывает SourcePose.Evaluate(Output)
255   Завершает вызов без значения
258 Объявляет — FPoseContext SourceData(Output);
259 Вызывает SourcePose.Evaluate(SourceData)
262 Если (bCachedDrivenIDsAreDirty)
264   Если (CurrentPoseAsset.IsValid())
266     Вызывает RebuildPoseList(Output.AnimInstanceProxy->GetRequiredBones(), CurrentPoseAsset.Get())
271 Объявляет — const FBoneContainer& BoneContainer = SourceData.Pose.GetBoneContainer();
273 Вызывает RBFInput.Values.Reset()
275 Вызывает SourceBoneTMs.Reset()
276 Объявляет — bool bFoundAnyBone = false;
277 Перебор — for (const FBoneReference& SourceBoneRef : SourceBones)
279   Объявляет — FTransform SourceBoneTM = FTransform::Identity;
281   Объявляет — const FCompactPoseBoneIndex SourceCompactIndex = SourceBoneRef.GetCompactPoseIndex(BoneContainer);
282   Если (SourceCompactIndex.GetInt() != INDEX_NONE)
285     Если (EvalSpaceBone.IsValidToEvaluate(BoneContainer))
287       Объявляет — FCSPose<FCompactPose> CSPose;
288       Вызывает CSPose.InitPose(SourceData.Pose)
290       Объявляет — const FCompactPoseBoneIndex EvalSpaceCompactIndex = EvalSpaceBone.GetCompactPoseIndex(BoneContainer);
291       Объявляет — FTransform EvalSpaceCompSpace = CSPose.GetComponentSpaceTransform(EvalSpaceCompactIndex);
292       Объявляет — FTransform SourceBoneCompSpace = CSPose.GetComponentSpaceTransform(SourceCompactIndex);
294       Записывает в SourceBoneTM значение SourceBoneCompSpace.GetRelativeTransform(EvalSpaceCompSpace)
297     Иначе
300       Если (bEvalFromRefPose && SourceCompactIndex.GetInt() < BoneContainer.GetCompactPoseNumBones())
302         Записывает в SourceBoneTM значение SourceData.Pose[SourceCompactIndex].GetRelativeTransform(BoneContainer.GetRefPoseTransform(SourceCompactIndex))
304       Иначе
306         Записывает в SourceBoneTM значение SourceData.Pose[SourceCompactIndex]
310     Записывает в bFoundAnyBone значение true
315   Если (DriveSource == EPoseDriverSource::Translation)
317     Вызывает RBFInput.AddFromVector(SourceBoneTM.GetTranslation())
319   Иначе
321     Вызывает RBFInput.AddFromRotator(SourceBoneTM.Rotator())
325   Вызывает SourceBoneTMs.Add(SourceBoneTM)
329 Если (!bFoundAnyBone)
331   Записывает в Output значение SourceData
332   Завершает вызов без значения
335 Записывает в RBFParams.TargetDimensions значение SourceBones.Num() * 3
337 Вызывает OutputWeights.Reset()
340 Ветка препроцессора — #if WITH_EDITORONLY_DATA
341   Если (PoseTargets.IsValidIndex(SoloTargetIndex))
343     Вызывает OutputWeights.Add(FRBFOutputWeight(SoloTargetIndex, 1.0f))
345   Фрагмент с неоднозначным синтаксисом — else
350 Вызывает GetRBFTargets(RBFTargets, &BoneContainer)
352 Если (!SolverData.IsValid() || !FRBFSolver::IsSolverDataValid(*SolverData, RBFParams, RBFTargets))
354   Записывает в SolverData значение FRBFSolver::InitSolver(RBFParams, RBFTargets)
358 Вызывает FRBFSolver::Solve(*SolverData, RBFParams, RBFTargets, RBFInput, OutputWeights)
362 Объявляет — bool bHaveValidPose = false;
365 Если (OutputWeights.Num() > 0)
368   Если (DriveOutput == EPoseDriverOutput::DrivePoses)
370     Объявляет — const UPoseAsset* CachedPoseAsset = CurrentPoseAsset.Get();
373     Если (CachedPoseAsset && CachedPoseAsset->GetSkeleton() != nullptr)
376       Цикл — for (int32 PoseIndex = 0; PoseIndex < PoseExtractContext.PoseCurves.Num(); ++PoseIndex)
378         Записывает в PoseExtractContext.PoseCurves[PoseIndex].Value значение 0.f
382       Перебор — for (const FRBFOutputWeight& Weight : OutputWeights)
384         Объявляет — const FPoseDriverTarget& PoseTarget = PoseTargets[Weight.TargetIndex];
385         Объявляет — const int32 PoseIndex = PoseTarget.PoseCurveIndex;
386         Если (PoseIndex != INDEX_NONE)
388           Записывает в PoseExtractContext.PoseCurves[PoseIndex].Value значение Weight.TargetWeight
392       Объявляет — FPoseContext CurrentPose(Output);
393       Объявляет — FAnimationPoseData CurrentAnimationPoseData(CurrentPose);
396       Если (CachedPoseAsset->GetAnimationPose(CurrentAnimationPoseData, PoseExtractContext))
399         Если (CurrentPoseAsset->IsValidAdditive())
401           Объявляет — const FTransform AdditiveIdentity(FQuat::Identity, FVector::ZeroVector, FVector::ZeroVector);
404           Перебор — for (const FBoneReference& SourceBoneRef : SourceBones)
406             Объявляет — const FCompactPoseBoneIndex SourceCompactIndex = SourceBoneRef.GetCompactPoseIndex(BoneContainer);
407             Записывает в CurrentPose.Pose[SourceCompactIndex] значение AdditiveIdentity
411           Если (bHasOnlyDriveBones)
413             Перебор — for (FCompactPoseBoneIndex BoneIndex : BonesToFilter)
415               Записывает в CurrentPose.Pose[BoneIndex] значение AdditiveIdentity
420           Записывает в Output значение SourceData
422           Объявляет — FAnimationPoseData AccumulatedAnimationPoseData(Output);
423           Вызывает FAnimationRuntime::AccumulateAdditivePose(AccumulatedAnimationPoseData, CurrentAnimationPoseData, 1.f, EAdditiveAnimationType::AAT_LocalSpaceBase)
427         Иначе
429           Объявляет — const FAnimationPoseData SourceAnimationPoseData(SourceData);
430           Объявляет — FAnimationPoseData BlendedAnimationPoseData(Output);
431           Вызывает FAnimationRuntime::BlendTwoPosesTogetherPerBone(SourceAnimationPoseData, CurrentAnimationPoseData, BoneBlendWeights, BlendedAnimationPoseData)
434         Записывает в bHaveValidPose значение true
440   Иначе
440     Если (DriveOutput == EPoseDriverOutput::DriveCurves)
443       Записывает в Output значение SourceData
446       Объявляет — FBlendedCurve DrivenCurves;
447       Перебор — for (const FRBFOutputWeight& Weight : OutputWeights)
449         Объявляет — FPoseDriverTarget& PoseTarget = PoseTargets[Weight.TargetIndex];
450         Если (PoseTarget.DrivenName != NAME_None)
452           Вызывает DrivenCurves.Add(PoseTarget.DrivenName, Weight.TargetWeight)
457       Вызывает UE::Anim::FNamedValueArrayUtils::Union(Output.Curve, DrivenCurves, [](UE::Anim::FCurveElement& InOutElement, const UE::Anim::FCurveElement& InElement0, UE::Anim::ENamedValueUnionFlags InFlags) { if(EnumHasAnyFlags(InFlags, UE::Anim::ENamedValueUnionFlags::ValidArg1)) { InOutElement.Value = InElement0.Value; InOutElement.Flags |= InElement0.Flags; } })
466       Записывает в bHaveValidPose значение true
471 Если (!bHaveValidPose)
473   Записывает в Output значение SourceData
476 Ветка препроцессора — #if WITH_EDITORONLY_DATA
477   Объявляет — else if (!bSoloDrivenOnly && PoseTargets.IsValidIndex(SoloTargetIndex))
479   Вызывает SourceBoneTMs.Reset()
480   Объявляет — const FPoseDriverTarget& PoseTarget = PoseTargets[SoloTargetIndex];
482   Цикл — for (int32 SourceIdx = 0; SourceIdx < SourceBones.Num(); SourceIdx++)
484     Объявляет — const FBoneReference& SourceBoneRef = SourceBones[SourceIdx];
485     Объявляет — const FCompactPoseBoneIndex SourceCompactIndex = SourceBoneRef.GetCompactPoseIndex(BoneContainer);
487     Если (PoseTarget.BoneTransforms.IsValidIndex(SourceIdx) && SourceCompactIndex.GetInt() != INDEX_NONE)
489       Объявляет — FTransform& TargetTransform = Output.Pose[SourceCompactIndex];
490       Объявляет — const FPoseDriverTransform& SourceTransform = PoseTarget.BoneTransforms[SourceIdx];
492       Если (DriveSource == EPoseDriverSource::Translation)
494         Вызывает TargetTransform.SetTranslation(SourceTransform.TargetTranslation)
496       Иначе
498         Вызывает TargetTransform.SetRotation(SourceTransform.TargetRotation.Quaternion())
500       Вызывает SourceBoneTMs.Add(TargetTransform)
```

<a id="sym-1164379"></a>

## FAnimNode_PoseDriver::Evaluate_AnyThread::__anon2f5a86f70102

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_PoseDriver.cpp, строка 458 · function

```
FAnimNode_PoseDriver::Evaluate_AnyThread::__anon2f5a86f70102(UE::Anim::FCurveElement& InOutElement, const UE::Anim::FCurveElement& InElement0, UE::Anim::ENamedValueUnionFlags InFlags)
```

Лямбда AST · строки 458–464

```
457 Захват лямбды — []
459 Если (EnumHasAnyFlags(InFlags, UE::Anim::ENamedValueUnionFlags::ValidArg1))
461   Записывает в InOutElement.Value значение InElement0.Value
462   Обновляет InOutElement.Flags операцией |= с InElement0.Flags
```

<a id="sym-1164380"></a>

## FAnimNode_PoseHandler::Initialize_AnyThread

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_PoseHandler.cpp, строка 12 · function

```
void FAnimNode_PoseHandler::Initialize_AnyThread(const FAnimationInitializeContext & Context)
```

AST с фрагментами · строки 12–18

```
14 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(Initialize_AnyThread)
15 Вызывает FAnimNode_AssetPlayerBase::Initialize_AnyThread(Context)
17 Вызывает UpdatePoseAssetProperty(Context.AnimInstanceProxy)
```

<a id="sym-1164381"></a>

## FAnimNode_PoseHandler::CacheBoneBlendWeights

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_PoseHandler.cpp, строка 20 · function

```
void FAnimNode_PoseHandler::CacheBoneBlendWeights(FAnimInstanceProxy * InstanceProxy)
```

AST · строки 20–50

```
22 Вызывает BoneBlendWeights.Reset()
24 Объявляет — const FBoneContainer& BoneContainer = InstanceProxy->GetRequiredBones();
27 Если (CurrentPoseAsset.IsValid() && BoneContainer.IsValid())
29   Объявляет — const UPoseAsset* CurrentAsset = CurrentPoseAsset.Get();
30   Объявляет — const TArray<FName>& TrackNames = CurrentAsset->GetTrackNames();
31   Объявляет — const TArray<FBoneIndexType>& RequiredBoneIndices = BoneContainer.GetBoneIndicesArray();
32   Вызывает BoneBlendWeights.AddZeroed(RequiredBoneIndices.Num())
34   Перебор — for (const auto& TrackName : TrackNames)
36     Объявляет — int32 MeshBoneIndex = BoneContainer.GetPoseBoneIndexForBoneName(TrackName);
37     Объявляет — FCompactPoseBoneIndex CompactBoneIndex = BoneContainer.MakeCompactPoseIndex(FMeshPoseBoneIndex(MeshBoneIndex));
38     Если (CompactBoneIndex != INDEX_NONE)
40       Записывает в BoneBlendWeights[CompactBoneIndex.GetInt()] значение 1.f
44   Вызывает RebuildPoseList(BoneContainer, CurrentAsset)
46 Иначе
48   Вызывает PoseExtractContext.PoseCurves.Reset()
```

<a id="sym-1164382"></a>

## FAnimNode_PoseHandler::CacheBones_AnyThread

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_PoseHandler.cpp, строка 52 · function

```
void FAnimNode_PoseHandler::CacheBones_AnyThread(const FAnimationCacheBonesContext & Context)
```

AST с фрагментами · строки 52–58

```
54 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(CacheBones_AnyThread)
55 Вызывает FAnimNode_AssetPlayerBase::CacheBones_AnyThread(Context)
57 Вызывает CacheBoneBlendWeights(Context.AnimInstanceProxy)
```

<a id="sym-1164383"></a>

## FAnimNode_PoseHandler::RebuildPoseList

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_PoseHandler.cpp, строка 60 · function

```
void FAnimNode_PoseHandler::RebuildPoseList(const FBoneContainer & InBoneContainer,const UPoseAsset * InPoseAsset)
```

AST · строки 60–75

```
62 Вызывает PoseExtractContext.PoseCurves.Reset()
63 Объявляет — const TArray<FName>& PoseNames = InPoseAsset->GetPoseFNames();
64 Объявляет — const int32 TotalPoseNum = PoseNames.Num();
65 Если (TotalPoseNum > 0)
67   Цикл — for (int32 PoseIndex = 0; PoseIndex < PoseNames.Num(); ++PoseIndex)
69     Объявляет — const FName& PoseName = PoseNames[PoseIndex];
72     Вызывает PoseExtractContext.PoseCurves.Add(FPoseCurve(PoseIndex, PoseName, 0.f))
```

<a id="sym-1164384"></a>

## FAnimNode_PoseHandler::UpdateAssetPlayer

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_PoseHandler.cpp, строка 77 · function

```
void FAnimNode_PoseHandler::UpdateAssetPlayer(const FAnimationUpdateContext & Context)
```

AST · строки 77–89

```
79 Вызывает GetEvaluateGraphExposedInputs().Execute(Context)
82 Если (CurrentPoseAsset.IsValid() == false || CurrentPoseAsset.Get() != PoseAsset)
84   Вызывает UpdatePoseAssetProperty(Context.AnimInstanceProxy)
87 Вызывает TRACE_ANIM_NODE_VALUE(Context, TEXT("Name"), CurrentPoseAsset.IsValid() ? *CurrentPoseAsset.Get()->GetName() : TEXT("None"))
88 Вызывает TRACE_ANIM_NODE_VALUE(Context, TEXT("Pose Asset"), CurrentPoseAsset.IsValid() ? *CurrentPoseAsset.Get()->GetName() : TEXT("None"))
```

<a id="sym-1164385"></a>

## FAnimNode_PoseHandler::SetPoseAsset

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_PoseHandler.cpp, строка 92 · function

```
void FAnimNode_PoseHandler::SetPoseAsset(UPoseAsset * InPoseAsset)
```

Выполняет присваивание PoseAsset из InPoseAsset. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 92–95

```
94 Записывает в PoseAsset значение InPoseAsset
```

<a id="sym-1164386"></a>

## FAnimNode_PoseHandler::GatherDebugData

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_PoseHandler.cpp, строка 98 · function

```
void FAnimNode_PoseHandler::GatherDebugData(FNodeDebugData & DebugData)
```

AST с фрагментами · строки 98–105

```
100 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(GatherDebugData)
101 Объявляет — FString DebugLine = DebugData.GetNodeName(this);
103 Обновляет DebugLine операцией += с FString::Printf(TEXT("('%s')"), *GetNameSafe(PoseAsset))
104 Вызывает DebugData.AddDebugItem(DebugLine, true)
```

<a id="sym-1164387"></a>

## FAnimNode_PoseHandler::UpdatePoseAssetProperty

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_PoseHandler.cpp, строка 107 · function

```
void FAnimNode_PoseHandler::UpdatePoseAssetProperty(struct FAnimInstanceProxy * InstanceProxy)
```

AST · строки 107–111

```
109 Записывает в CurrentPoseAsset значение PoseAsset
110 Вызывает CacheBoneBlendWeights(InstanceProxy)
```

<a id="sym-1164388"></a>

## FAnimNode_PoseSnapshot::FAnimNode_PoseSnapshot

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_PoseSnapshot.cpp, строка 15 · function

```
FAnimNode_PoseSnapshot::FAnimNode_PoseSnapshot()
```

AST · строки 15–22

```
16 Инициализирует — : SnapshotName(NAME_None) , Mode(ESnapshotSourceMode::NamedSnapshot) , MappedSourceMeshName(NAME_None) , MappedTargetMeshName(NAME_None) , TargetBoneNameMesh(NAME_None)
21 Пустое тело функции.
```

<a id="sym-1164389"></a>

## FAnimNode_PoseSnapshot::PreUpdate

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_PoseSnapshot.cpp, строка 24 · function

```
void FAnimNode_PoseSnapshot::PreUpdate(const UAnimInstance * InAnimInstance)
```

AST · строки 24–53

```
27 Объявляет — USkeletalMesh* CurrentSkeletalMesh = nullptr;
28 Если (InAnimInstance->GetSkelMeshComponent() && InAnimInstance->GetSkelMeshComponent()->IsRegistered())
30   Записывает в CurrentSkeletalMesh значение InAnimInstance->GetSkelMeshComponent()->GetSkeletalMeshAsset()
33 Если (CurrentSkeletalMesh)
35   Если (TargetBoneNameMesh != CurrentSkeletalMesh->GetFName())
38     Вызывает TargetBoneNames.Reset()
39     Вызывает TargetBoneNames.AddDefaulted(CurrentSkeletalMesh->GetRefSkeleton().GetNum())
41     Цикл — for (int32 BoneIndex = 0; BoneIndex < CurrentSkeletalMesh->GetRefSkeleton().GetNum(); ++BoneIndex)
43       Записывает в TargetBoneNames[BoneIndex] значение CurrentSkeletalMesh->GetRefSkeleton().GetBoneName(BoneIndex)
47   Записывает в TargetBoneNameMesh значение CurrentSkeletalMesh->GetFName()
49 Иначе
51   Записывает в TargetBoneNameMesh значение NAME_None
```

<a id="sym-1164390"></a>

## FAnimNode_PoseSnapshot::Update_AnyThread

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_PoseSnapshot.cpp, строка 55 · function

```
void FAnimNode_PoseSnapshot::Update_AnyThread(const FAnimationUpdateContext & Context)
```

AST с фрагментами · строки 55–62

```
57 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(Update_AnyThread)
59 Вызывает GetEvaluateGraphExposedInputs().Execute(Context)
61 Вызывает TRACE_ANIM_NODE_VALUE(Context, TEXT("Snapshot Name"), Snapshot.SnapshotName)
```

<a id="sym-1164391"></a>

## FAnimNode_PoseSnapshot::Evaluate_AnyThread

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_PoseSnapshot.cpp, строка 64 · function

```
void FAnimNode_PoseSnapshot::Evaluate_AnyThread(FPoseContext & Output)
```

AST с фрагментами · строки 64–86

```
66 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(Evaluate_AnyThread)
67 Объявляет — FCompactPose& OutPose = Output.Pose;
68 Вызывает OutPose.ResetToRefPose()
70 Выбор ветви — switch (Mode)
72   Ветка ESnapshotSourceMode::NamedSnapshot
74     Если (const FPoseSnapshot* PoseSnapshotData = Output.AnimInstanceProxy->GetPoseSnapshot(SnapshotName))
76       Вызывает ApplyPose(*PoseSnapshotData, OutPose)
79     Выходит из ближайшего цикла или switch — break;
80   Ветка ESnapshotSourceMode::SnapshotPin
82     Вызывает ApplyPose(Snapshot, OutPose)
84     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1164392"></a>

## FAnimNode_PoseSnapshot::ApplyPose

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_PoseSnapshot.cpp, строка 88 · function

```
void FAnimNode_PoseSnapshot::ApplyPose(const FPoseSnapshot & PoseSnapshot,FCompactPose & OutPose)
```

AST · строки 88–126

```
90 Объявляет — const TArray<FTransform>& LocalTMs = PoseSnapshot.LocalTransforms;
91 Объявляет — const FBoneContainer& RequiredBones = OutPose.GetBoneContainer();
93 Если (TargetBoneNameMesh == PoseSnapshot.SkeletalMeshName)
95   Перебор — for (FCompactPoseBoneIndex PoseBoneIndex : OutPose.ForEachBoneIndex())
97     Объявляет — const FMeshPoseBoneIndex MeshBoneIndex = RequiredBones.MakeMeshPoseIndex(PoseBoneIndex);
98     Объявляет — const int32 Index = MeshBoneIndex.GetInt();
100     Если (LocalTMs.IsValidIndex(Index))
102       Записывает в OutPose[PoseBoneIndex] значение LocalTMs[Index]
106 Иначе
109   Вызывает CacheBoneMapping(PoseSnapshot.SkeletalMeshName, TargetBoneNameMesh, PoseSnapshot.BoneNames, TargetBoneNames)
111   Перебор — for (FCompactPoseBoneIndex PoseBoneIndex : OutPose.ForEachBoneIndex())
113     Объявляет — const FMeshPoseBoneIndex MeshBoneIndex = RequiredBones.MakeMeshPoseIndex(PoseBoneIndex);
114     Объявляет — const int32 Index = MeshBoneIndex.GetInt();
116     Если (SourceBoneMapping.IsValidIndex(Index))
118       Объявляет — const int32 SourceBoneIndex = SourceBoneMapping[Index];
119       Если (LocalTMs.IsValidIndex(SourceBoneIndex))
121         Записывает в OutPose[PoseBoneIndex] значение LocalTMs[SourceBoneIndex]
```

<a id="sym-1164393"></a>

## FAnimNode_PoseSnapshot::GatherDebugData

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_PoseSnapshot.cpp, строка 128 · function

```
void FAnimNode_PoseSnapshot::GatherDebugData(FNodeDebugData & DebugData)
```

AST с фрагментами · строки 128–133

```
130 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(GatherDebugData)
131 Объявляет — FString DebugLine = DebugData.GetNodeName(this) + " Snapshot Name:" + SnapshotName.ToString();
132 Вызывает DebugData.AddDebugItem(DebugLine, true)
```

<a id="sym-1164394"></a>

## FAnimNode_PoseSnapshot::CacheBoneMapping

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_PoseSnapshot.cpp, строка 135 · function

```
void FAnimNode_PoseSnapshot::CacheBoneMapping(FName InSourceMeshName,FName InTargetMeshName,const TArray<FName> & InSourceBoneNames,const TArray<FName> & InTargetBoneNames)
```

AST · строки 135–149

```
137 Если (InSourceMeshName != MappedSourceMeshName || InTargetMeshName != MappedTargetMeshName)
139   Вызывает SourceBoneMapping.Reset()
141   Цикл — for (int32 BoneIndex = 0; BoneIndex < InTargetBoneNames.Num(); ++BoneIndex)
143     Вызывает SourceBoneMapping.Add(InSourceBoneNames.IndexOfByKey(InTargetBoneNames[BoneIndex]))
146   Записывает в MappedSourceMeshName значение InSourceMeshName
147   Записывает в MappedTargetMeshName значение InTargetMeshName
```

<a id="sym-1164395"></a>

## FAnimNode_RandomPlayer::FAnimNode_RandomPlayer

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_RandomPlayer.cpp, строка 14 · function

```
FAnimNode_RandomPlayer::FAnimNode_RandomPlayer()
```

AST · строки 14–18

```
15 Инициализирует — : CurrentPlayDataIndex(0) , bShuffleMode(false)
17 Пустое тело функции.
```

<a id="sym-1164396"></a>

## FAnimNode_RandomPlayer::Initialize_AnyThread

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_RandomPlayer.cpp, строка 20 · function

```
void FAnimNode_RandomPlayer::Initialize_AnyThread(const FAnimationInitializeContext & Context)
```

AST с фрагментами · строки 20–116

```
22 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(Initialize_AnyThread)
23 Вызывает FAnimNode_Base::Initialize_AnyThread(Context)
24 Вызывает GetEvaluateGraphExposedInputs().Execute(Context)
27 Вызывает ValidEntries.Empty(Entries.Num())
28 Цикл — for (int32 EntryIndex = 0; EntryIndex < Entries.Num(); EntryIndex++)
30   Объявляет — FRandomPlayerSequenceEntry* Entry = &Entries[EntryIndex];
32   Если (Entry->Sequence == nullptr)
34     Переходит к следующей итерации — continue;
38   Если (!bShuffleMode && Entry->ChanceToPlay <= SMALL_NUMBER)
40     Переходит к следующей итерации — continue;
43   Вызывает ValidEntries.Push(Entry)
46 Объявляет — const int32 NumValidEntries = ValidEntries.Num();
48 Если (NumValidEntries == 0)
51   Завершает вызов без значения
54 Вызывает NormalizedPlayChances.Empty(NormalizedPlayChances.Num())
55 Вызывает NormalizedPlayChances.AddUninitialized(NumValidEntries)
59 Объявляет — float SumChances = 0.0f;
60 Перебор — for (FRandomPlayerSequenceEntry* Entry : ValidEntries)
62   Обновляет SumChances операцией += с Entry->ChanceToPlay
64   Если (Entry->MaxLoopCount < Entry->MinLoopCount)
66     Вызывает Swap(Entry->MaxLoopCount, Entry->MinLoopCount)
69   Если (Entry->MaxPlayRate < Entry->MinPlayRate)
71     Вызывает Swap(Entry->MaxPlayRate, Entry->MinPlayRate)
74   Вызывает Entry->BlendIn.Reset()
77 Если (bShuffleMode)
81   Вызывает BuildShuffleList(INDEX_NONE)
83 Иначе
86   Вызывает check(SumChances > SMALL_NUMBER)
90   Объявляет — float CurrentChance = 0.0f;
91   Цикл — for (int32 Idx = 0; Idx < NumValidEntries; ++Idx)
93     Обновляет CurrentChance операцией += с ValidEntries[Idx]->ChanceToPlay / SumChances
94     Записывает в NormalizedPlayChances[Idx] значение CurrentChance
97   Записывает в NormalizedPlayChances[NumValidEntries - 1] значение 1.0f
101 Вызывает RandomStream.Initialize(FPlatformTime::Cycles())
103 Вызывает PlayData.Empty(2)
104 Вызывает PlayData.AddDefaulted(2)
106 Объявляет — int32 CurrentEntry = GetNextValidEntryIndex();
107 Объявляет — int32 NextEntry = GetNextValidEntryIndex();
111 Объявляет — FRandomAnimPlayData& CurrentData = GetPlayData(ERandomDataIndexType::Current);
112 Вызывает InitPlayData(CurrentData, CurrentEntry, 1.0f)
114 Объявляет — FRandomAnimPlayData& NextData = GetPlayData(ERandomDataIndexType::Next);
115 Вызывает InitPlayData(NextData, NextEntry, 0.0f)
```

<a id="sym-1164397"></a>

## FAnimNode_RandomPlayer::Update_AnyThread

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_RandomPlayer.cpp, строка 118 · function

```
void FAnimNode_RandomPlayer::Update_AnyThread(const FAnimationUpdateContext & Context)
```

AST с фрагментами · строки 118–266

```
120 Записывает в BlendWeight значение Context.GetFinalBlendWeight()
122 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(Update_AnyThread)
123 Вызывает GetEvaluateGraphExposedInputs().Execute(Context)
125 Если (ValidEntries.Num() == 0)
128   Завершает вызов без значения
131 Объявляет — FRandomAnimPlayData* CurrentData = &GetPlayData(ERandomDataIndexType::Current);
132 Объявляет — FRandomAnimPlayData* NextData = &GetPlayData(ERandomDataIndexType::Next);
134 Объявляет — const UAnimSequenceBase* CurrentSequence = CurrentData->Entry->Sequence;
138 Объявляет — float AdjustedPreviousPlayTime = CurrentData->DeltaTimeRecord.GetPrevious();
139 Если (CurrentData->CurrentPlayTime < AdjustedPreviousPlayTime)
141   Обновляет AdjustedPreviousPlayTime операцией -= с CurrentSequence->GetPlayLength()
146 Объявляет — bool bHasLooped = AdjustedPreviousPlayTime < CurrentData->PlayStartTime && CurrentData->PlayStartTime <= CurrentData->CurrentPlayTime;
147 Если (bHasLooped)
150   Операция — --CurrentData->RemainingLoops
153 Объявляет — bool bAdvanceToNextEntry = false;
155 Если (CurrentData->RemainingLoops <= 0)
157   Объявляет — const bool bNextAnimIsDifferent = CurrentData->Entry != NextData->Entry;
161   Объявляет — FRandomPlayerSequenceEntry& NextSequenceEntry = *NextData->Entry;
166   Если (bNextAnimIsDifferent)
168     Объявляет — bool bDoBlending = false;
171     Если (NextSequenceEntry.BlendIn.GetBlendTime() > 0.0f && FAnimationRuntime::HasWeight(NextSequenceEntry.BlendIn.GetAlpha()))
173       Записывает в bDoBlending значение true
175     Иначе
178       Объявляет — float AmountPlayedSoFar = CurrentData->CurrentPlayTime - CurrentData->PlayStartTime;
179       Если (AmountPlayedSoFar < 0.0f)
181         Обновляет AmountPlayedSoFar операцией += с CurrentSequence->GetPlayLength()
184       Объявляет — float TimeRemaining = CurrentSequence->GetPlayLength() - AmountPlayedSoFar;
186       Если (TimeRemaining <= NextSequenceEntry.BlendIn.GetBlendTime() || bHasLooped)
188         Записывает в bDoBlending значение true
192     Если (bDoBlending)
195       Вызывает NextSequenceEntry.BlendIn.Update(Context.GetDeltaTime())
197       Если (NextSequenceEntry.BlendIn.IsComplete())
201         Записывает в NextData->PlayStartTime значение NextData->CurrentPlayTime
202         Записывает в bAdvanceToNextEntry значение true
204       Иначе
206         Объявляет — float BlendedAlpha = NextSequenceEntry.BlendIn.GetBlendedValue();
208         Если (BlendedAlpha < 1.0f)
210           Записывает в NextData->BlendWeight значение BlendedAlpha
211           Записывает в CurrentData->BlendWeight значение 1.0f - BlendedAlpha
216   Иначе
216     Если (!bNextAnimIsDifferent && CurrentData->RemainingLoops < 0)
218       Записывает в NextData->CurrentPlayTime значение CurrentData->CurrentPlayTime
222       Записывает в NextData->PlayStartTime значение NextData->CurrentPlayTime
223       Записывает в bAdvanceToNextEntry значение true
228 Вызывает CurrentData->DeltaTimeRecord.SetPrevious(CurrentData->CurrentPlayTime)
229 Вызывает NextData->DeltaTimeRecord.SetPrevious(NextData->CurrentPlayTime)
231 Если (bAdvanceToNextEntry)
233   Вызывает AdvanceToNextSequence()
236   Записывает в CurrentData значение &GetPlayData(ERandomDataIndexType::Current)
237   Записывает в NextData значение &GetPlayData(ERandomDataIndexType::Next)
240 Объявляет — FAnimTickRecord TickRecord(CurrentData->Entry->Sequence, true, CurrentData->PlayRate, false, CurrentData->BlendWeight * BlendWeight, CurrentData->CurrentPlayTime, CurrentData->MarkerTickRecord);
241 Записывает в TickRecord.DeltaTimeRecord значение &CurrentData->DeltaTimeRecord
242 Ветка препроцессора — #if ANIM_TRACE_ENABLED
243   Записывает в TickRecord.SourceProxy значение Context.AnimInstanceProxy
245 Вызывает TickRecord.GatherContextData(Context)
247 Объявляет — UE::Anim::FAnimSyncGroupScope& SyncScope = Context.GetMessageChecked<UE::Anim::FAnimSyncGroupScope>();
248 Вызывает SyncScope.AddTickRecord(TickRecord, UE::Anim::FAnimSyncParams(), UE::Anim::FAnimSyncDebugInfo(Context))
250 Если (FAnimationRuntime::HasWeight(NextData->BlendWeight))
252   Объявляет — FAnimTickRecord NextTickRecord(NextData->Entry->Sequence, true, NextData->PlayRate, false, NextData->BlendWeight * BlendWeight, NextData->CurrentPlayTime, NextData->MarkerTickRecord);
253   Записывает в NextTickRecord.DeltaTimeRecord значение &NextData->DeltaTimeRecord
254   Ветка препроцессора — #if ANIM_TRACE_ENABLED
255     Записывает в NextTickRecord.SourceProxy значение Context.AnimInstanceProxy
257   Вызывает NextTickRecord.GatherContextData(Context)
259   Вызывает SyncScope.AddTickRecord(NextTickRecord, UE::Anim::FAnimSyncParams(), UE::Anim::FAnimSyncDebugInfo(Context))
262 Вызывает TRACE_ANIM_NODE_VALUE(Context, TEXT("Current Sequence"), CurrentData ? CurrentData->Entry->Sequence : nullptr)
263 Вызывает TRACE_ANIM_NODE_VALUE(Context, TEXT("Current Weight"), CurrentData ? CurrentData->BlendWeight : 0.0f)
264 Вызывает TRACE_ANIM_NODE_VALUE(Context, TEXT("Next Sequence"), NextData ? NextData->Entry->Sequence : nullptr)
265 Вызывает TRACE_ANIM_NODE_VALUE(Context, TEXT("Next Weight"), NextData ? NextData->BlendWeight : 0.0f)
```

<a id="sym-1164398"></a>

## FAnimNode_RandomPlayer::Evaluate_AnyThread

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_RandomPlayer.cpp, строка 268 · function

```
void FAnimNode_RandomPlayer::Evaluate_AnyThread(FPoseContext & Output)
```

AST с фрагментами · строки 268–321

```
270 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(Evaluate_AnyThread)
271 Вызывает ANIM_MT_SCOPE_CYCLE_COUNTER_VERBOSE(RandomPlayer, !IsInGameThread())
273 Если (ValidEntries.Num() == 0)
275   Вызывает Output.ResetToRefPose()
276   Завершает вызов без значения
279 Объявляет — FRandomAnimPlayData& CurrentData = GetPlayData(ERandomDataIndexType::Current);
280 Объявляет — FRandomAnimPlayData& NextData = GetPlayData(ERandomDataIndexType::Next);
282 Объявляет — UAnimSequenceBase* CurrentSequence = CurrentData.Entry->Sequence;
284 Если (!FMath::IsNearlyEqualByULP(CurrentData.BlendWeight, 1.0f))
286   Объявляет — FAnimInstanceProxy* AnimProxy = Output.AnimInstanceProxy;
289   Объявляет — FCompactPose Poses[2];
290   Объявляет — FBlendedCurve Curves[2];
291   Объявляет — UE::Anim::FStackAttributeContainer Attributes[2];
292   Объявляет — float Weights[2];
294   Объявляет — const FBoneContainer& RequiredBone = AnimProxy->GetRequiredBones();
295   Вызывает Poses[0].SetBoneContainer(&RequiredBone)
296   Вызывает Poses[1].SetBoneContainer(&RequiredBone)
298   Вызывает Curves[0].InitFrom(RequiredBone)
299   Вызывает Curves[1].InitFrom(RequiredBone)
301   Записывает в Weights[0] значение CurrentData.BlendWeight
302   Записывает в Weights[1] значение NextData.BlendWeight
304   Объявляет — UAnimSequenceBase* NextSequence = NextData.Entry->Sequence;
306   Объявляет — FAnimationPoseData CurrentPoseData(Poses[0], Curves[0], Attributes[0]);
307   Объявляет — FAnimationPoseData NextPoseData(Poses[1], Curves[1], Attributes[1]);
309   Вызывает CurrentSequence->GetAnimationPose(CurrentPoseData, FAnimExtractContext(static_cast<double>(CurrentData.CurrentPlayTime), AnimProxy->ShouldExtractRootMotion(), CurrentData.DeltaTimeRecord, CurrentData.RemainingLoops > 0))
310   Вызывает NextSequence->GetAnimationPose(NextPoseData, FAnimExtractContext(static_cast<double>(NextData.CurrentPlayTime), AnimProxy->ShouldExtractRootMotion(), NextData.DeltaTimeRecord, NextData.RemainingLoops > 0))
312   Объявляет — FAnimationPoseData AnimationPoseData(Output);
313   Вызывает FAnimationRuntime::BlendPosesTogether(Poses, Curves, Attributes, Weights, AnimationPoseData)
315 Иначе
318   Объявляет — FAnimationPoseData AnimationPoseData(Output);
319   Вызывает CurrentSequence->GetAnimationPose(AnimationPoseData, FAnimExtractContext(static_cast<double>(CurrentData.CurrentPlayTime), Output.AnimInstanceProxy->ShouldExtractRootMotion(), CurrentData.DeltaTimeRecord, CurrentData.RemainingLoops > 0))
```

<a id="sym-1164399"></a>

## FAnimNode_RandomPlayer::GatherDebugData

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_RandomPlayer.cpp, строка 323 · function

```
void FAnimNode_RandomPlayer::GatherDebugData(FNodeDebugData & DebugData)
```

AST с фрагментами · строки 323–329

```
325 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(GatherDebugData)
326 Объявляет — FString DebugLine = DebugData.GetNodeName(this);
328 Вызывает DebugData.AddDebugItem(DebugLine, true)
```

<a id="sym-1164400"></a>

## FAnimNode_RandomPlayer::GetAnimAsset

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_RandomPlayer.cpp, строка 331 · function

```
UAnimationAsset * FAnimNode_RandomPlayer::GetAnimAsset() const
```

AST · строки 331–342

```
333 Объявляет — UAnimationAsset* AnimationAsset = nullptr;
335 Если (ValidEntries.Num() > 0)
337   Объявляет — const FRandomAnimPlayData& CurrentPlayData = GetPlayData(ERandomDataIndexType::Current);
338   Записывает в AnimationAsset значение (CurrentPlayData.Entry != nullptr) ? CurrentPlayData.Entry->Sequence.Get() : nullptr
341 Возвращает AnimationAsset
```

<a id="sym-1164401"></a>

## FAnimNode_RandomPlayer::GetAccumulatedTime

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_RandomPlayer.cpp, строка 344 · function

```
float FAnimNode_RandomPlayer::GetAccumulatedTime() const
```

AST · строки 344–356

```
346 Объявляет — float AccumulatedTime = 0.f;
348 Если (ValidEntries.Num() > 0)
350   Объявляет — const FRandomAnimPlayData& CurrentPlayData = GetPlayData(ERandomDataIndexType::Current);
352   Возвращает CurrentPlayData.CurrentPlayTime
355 Возвращает AccumulatedTime
```

<a id="sym-1164402"></a>

## FAnimNode_RandomPlayer::GetIgnoreForRelevancyTest

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_RandomPlayer.cpp, строка 358 · function

```
bool FAnimNode_RandomPlayer::GetIgnoreForRelevancyTest() const
```

Возвращает результат GET_ANIM_NODE_DATA с аргументами bool, bIgnoreForRelevancyTest. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST с фрагментами · строки 358–361

```
360 Возвращает GET_ANIM_NODE_DATA(bool, bIgnoreForRelevancyTest)
```

<a id="sym-1164403"></a>

## FAnimNode_RandomPlayer::SetIgnoreForRelevancyTest

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_RandomPlayer.cpp, строка 363 · function

```
bool FAnimNode_RandomPlayer::SetIgnoreForRelevancyTest(bool bInIgnoreForRelevancyTest)
```

AST с фрагментами · строки 363–376

```
365 Ветка препроцессора — #if WITH_EDITORONLY_DATA
366   Записывает в bIgnoreForRelevancyTest значение bInIgnoreForRelevancyTest
369 Если (bool* bIgnoreForRelevancyTestPtr = GET_INSTANCE_ANIM_NODE_DATA_PTR(bool, bIgnoreForRelevancyTest))
371   Записывает в *bIgnoreForRelevancyTestPtr значение bInIgnoreForRelevancyTest
372   Возвращает true
375 Возвращает false
```

<a id="sym-1164404"></a>

## FAnimNode_RandomPlayer::GetCachedBlendWeight

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_RandomPlayer.cpp, строка 378 · function

```
float FAnimNode_RandomPlayer::GetCachedBlendWeight() const
```

AST · строки 378–381

```
380 Возвращает BlendWeight
```

<a id="sym-1164405"></a>

## FAnimNode_RandomPlayer::ClearCachedBlendWeight

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_RandomPlayer.cpp, строка 383 · function

```
void FAnimNode_RandomPlayer::ClearCachedBlendWeight()
```

AST · строки 383–386

```
385 Записывает в BlendWeight значение 0.f
```

<a id="sym-1164406"></a>

## FAnimNode_RandomPlayer::GetDeltaTimeRecord

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_RandomPlayer.cpp, строка 388 · function

```
const FDeltaTimeRecord * FAnimNode_RandomPlayer::GetDeltaTimeRecord() const
```

AST · строки 388–396

```
390 Если (ValidEntries.Num() > 0)
392   Объявляет — const FRandomAnimPlayData& CurrentPlayData = GetPlayData(ERandomDataIndexType::Current);
393   Возвращает &CurrentPlayData.DeltaTimeRecord
395 Возвращает nullptr
```

<a id="sym-1164407"></a>

## FAnimNode_RandomPlayer::GetNextValidEntryIndex

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_RandomPlayer.cpp, строка 398 · function

```
int32 FAnimNode_RandomPlayer::GetNextValidEntryIndex()
```

AST · строки 398–424

```
400 Вызывает check(ValidEntries.Num() > 0)
402 Если (bShuffleMode)
405   Объявляет — int32 Index = ShuffleList.Pop(EAllowShrinking::No);
409   Если (ShuffleList.Num() == 0)
411     Вызывает BuildShuffleList(Index)
414   Возвращает Index
416 Иначе
418   Объявляет — float RandomVal = RandomStream.GetFraction();
422   Возвращает Algo::UpperBound(NormalizedPlayChances, RandomVal)
```

<a id="sym-1164408"></a>

## FAnimNode_RandomPlayer::GetPlayData

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_RandomPlayer.cpp, строка 426 · function

```
FRandomAnimPlayData & FAnimNode_RandomPlayer::GetPlayData(ERandomDataIndexType Type)
```

Границы Ctags · строки 426–438

```
430 Если (Type == ERandomDataIndexType::Current)
432   Возвращает PlayData[CurrentPlayDataIndex]
434 Иначе
436   Возвращает PlayData[(CurrentPlayDataIndex + 1) % 2]
```

<a id="sym-1164409"></a>

## FAnimNode_RandomPlayer::GetPlayData

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_RandomPlayer.cpp, строка 440 · function

```
const FRandomAnimPlayData & FAnimNode_RandomPlayer::GetPlayData(ERandomDataIndexType Type) const
```

Границы Ctags · строки 440–443

```
442 Возвращает const_cast<FAnimNode_RandomPlayer*>(this)->GetPlayData(Type)
```

<a id="sym-1164410"></a>

## FAnimNode_RandomPlayer::InitPlayData

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_RandomPlayer.cpp, строка 445 · function

```
void FAnimNode_RandomPlayer::InitPlayData(FRandomAnimPlayData & Data,int32 InValidEntryIndex,float InBlendWeight)
```

AST · строки 445–458

```
447 Объявляет — FRandomPlayerSequenceEntry* Entry = ValidEntries[InValidEntryIndex];
449 Записывает в Data.Entry значение Entry
450 Записывает в Data.BlendWeight значение InBlendWeight
451 Записывает в Data.PlayRate значение static_cast<float>(RandomStream.FRandRange(Entry->MinPlayRate, Entry->MaxPlayRate))
452 Записывает в Data.RemainingLoops значение FMath::Clamp(RandomStream.RandRange(Entry->MinLoopCount, Entry->MaxLoopCount), 0, MAX_int32)
454 Записывает в Data.PlayStartTime значение 0.0f
455 Записывает в Data.CurrentPlayTime значение 0.0f
456 Записывает в Data.DeltaTimeRecord значение FDeltaTimeRecord()
457 Вызывает Data.MarkerTickRecord.Reset()
```

<a id="sym-1164411"></a>

## FAnimNode_RandomPlayer::AdvanceToNextSequence

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_RandomPlayer.cpp, строка 460 · function

```
void FAnimNode_RandomPlayer::AdvanceToNextSequence()
```

AST · строки 460–478

```
463 Объявляет — int32 NextEntry = GetNextValidEntryIndex();
466 Записывает в CurrentPlayDataIndex значение (CurrentPlayDataIndex + 1) % 2
469 Объявляет — FRandomAnimPlayData& CurrentData = GetPlayData(ERandomDataIndexType::Current);
470 Объявляет — FRandomAnimPlayData& NextData = GetPlayData(ERandomDataIndexType::Next);
473 Записывает в CurrentData.BlendWeight значение 1.0f
474 Вызывает CurrentData.Entry->BlendIn.Reset()
477 Вызывает InitPlayData(NextData, NextEntry, 0.0f)
```

<a id="sym-1164412"></a>

## FAnimNode_RandomPlayer::BuildShuffleList

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_RandomPlayer.cpp, строка 480 · function

```
void FAnimNode_RandomPlayer::BuildShuffleList(int32 LastEntry)
```

AST · строки 480–505

```
482 Вызывает ShuffleList.Reset(ValidEntries.Num())
485 Объявляет — const int32 NumValidEntries = ValidEntries.Num();
486 Цикл — for (int32 i = 0; i < NumValidEntries; ++i)
488   Вызывает ShuffleList.Add(i)
492 Объявляет — const int32 NumShuffles = ShuffleList.Num() - 1;
493 Цикл — for (int32 i = 0; i < NumShuffles; ++i)
495   Объявляет — int32 SwapIdx = RandomStream.RandRange(i, NumShuffles);
496   Вызывает ShuffleList.Swap(i, SwapIdx)
500 Если (ShuffleList.Num() > 1 && ShuffleList.Last() == LastEntry)
503   Вызывает ShuffleList.Swap(RandomStream.RandRange(0, ShuffleList.Num() - 2), ShuffleList.Num() - 1)
```

<a id="sym-1164413"></a>

## GetRefPostTypeText

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_RefPose.cpp, строка 17 · function

```
const TCHAR * GetRefPostTypeText(ERefPoseType RefPose)
```

AST с фрагментами · строки 17–24

```
19 Выбор ветви — switch (RefPose)
21   Вызывает FOREACH_ENUM_EREFPOSETYPE(CASE_ENUM_TO_TEXT)
23 Возвращает TEXT("Unknown Ref Pose Type")
```

<a id="sym-1164414"></a>

## FAnimNode_RefPose::Evaluate_AnyThread

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_RefPose.cpp, строка 26 · function

```
void FAnimNode_RefPose::Evaluate_AnyThread(FPoseContext & Output)
```

AST с фрагментами · строки 26–46

```
28 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(Evaluate_AnyThread)
32 Объявляет — ERefPoseType CurrentRefPoseType = GetRefPoseType();
33 Выбор ветви — switch (CurrentRefPoseType)
35   Ветка EIT_LocalSpace
36     Вызывает Output.ResetToRefPose()
37     Выходит из ближайшего цикла или switch — break;
39   Ветка EIT_Additive
40   Ветка default
41     Вызывает Output.ResetToAdditiveIdentity()
42     Выходит из ближайшего цикла или switch — break;
45 Вызывает TRACE_ANIM_NODE_VALUE(Output, TEXT("Ref Pose Type"), GetRefPostTypeText(CurrentRefPoseType))
```

<a id="sym-1164415"></a>

## FAnimNode_RefPose::GetRefPoseType

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_RefPose.cpp, строка 48 · function

```
ERefPoseType FAnimNode_RefPose::GetRefPoseType() const
```

Возвращает результат GET_ANIM_NODE_DATA с аргументами TEnumAsByte<ERefPoseType>, RefPoseType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–51

```
50 Возвращает GET_ANIM_NODE_DATA(TEnumAsByte<ERefPoseType>, RefPoseType)
```

<a id="sym-1164416"></a>

## FAnimNode_MeshSpaceRefPose::EvaluateComponentSpace_AnyThread

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_RefPose.cpp, строка 53 · function

```
void FAnimNode_MeshSpaceRefPose::EvaluateComponentSpace_AnyThread(FComponentSpacePoseContext & Output)
```

AST с фрагментами · строки 53–59

```
55 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(EvaluateComponentSpace_AnyThread)
56 Вызывает ANIM_MT_SCOPE_CYCLE_COUNTER_VERBOSE(MeshSpaceRefPose, !IsInGameThread())
58 Вызывает Output.ResetToRefPose()
```

<a id="sym-1164417"></a>

## FAnimNode_RefPose::GatherDebugData

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_RefPose.cpp, строка 61 · function

```
void FAnimNode_RefPose::GatherDebugData(FNodeDebugData & DebugData)
```

AST с фрагментами · строки 61–67

```
63 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(GatherDebugData)
64 Объявляет — FString DebugLine = DebugData.GetNodeName(this);
65 Обновляет DebugLine операцией += с FString::Printf(TEXT("(Ref Pose Type: %s)"), GetRefPostTypeText(GetRefPoseType()))
66 Вызывает DebugData.AddDebugItem(DebugLine, true)
```

<a id="sym-1164418"></a>

## FAnimNode_RemoveCurve::FAnimNode_RemoveCurve

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_RemoveCurve.cpp, строка 8 · function

```
FAnimNode_RemoveCurve::FAnimNode_RemoveCurve()
```

AST · строки 8–16

```
10 Записывает в bEnabled значение true
11 Записывает в Curves значение {}
12 Записывает в RemoveMode значение ERemoveCurveMode::RemoveSpecifiedCurves
13 Записывает в bAffectMorphTargetCurves значение true
14 Записывает в bAffectMaterialCurves значение true
15 Записывает в bAffectRegularCurves значение true
```

<a id="sym-1164419"></a>

## FAnimNode_RemoveCurve::Initialize_AnyThread

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_RemoveCurve.cpp, строка 18 · function

```
void FAnimNode_RemoveCurve::Initialize_AnyThread(const FAnimationInitializeContext & Context)
```

AST с фрагментами · строки 18–23

```
20 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(Initialize_AnyThread)
21 Вызывает Super::Initialize_AnyThread(Context)
22 Вызывает SourcePose.Initialize(Context)
```

<a id="sym-1164420"></a>

## FAnimNode_RemoveCurve::CacheBones_AnyThread

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_RemoveCurve.cpp, строка 25 · function

```
void FAnimNode_RemoveCurve::CacheBones_AnyThread(const FAnimationCacheBonesContext & Context)
```

AST с фрагментами · строки 25–65

```
27 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(CacheBones_AnyThread)
28 Вызывает Super::CacheBones_AnyThread(Context)
29 Вызывает SourcePose.CacheBones(Context)
32 Вызывает MorphTargetCurveNames.Reset()
33 Вызывает MaterialCurveNames.Reset()
36 Объявляет — const USkeleton* Skel = Context.AnimInstanceProxy ? Context.AnimInstanceProxy->GetSkeleton() : nullptr;
37 Если (!Skel)
39   Завершает вызов без значения
42 Объявляет — const bool bAffectsAllCurves = bAffectMorphTargetCurves && bAffectMaterialCurves && bAffectRegularCurves;
44 Если (!bAffectsAllCurves)
46   Объявляет — TArray<FName> MetaNames;
47   Вызывает Skel->GetCurveMetaDataNames(MetaNames)
49   Перебор — for (const FName& N : MetaNames)
51     Если (const FCurveMetaData* Meta = Skel->GetCurveMetaData(N))
53       Если (Meta->Type.bMorphtarget)
55         Вызывает MorphTargetCurveNames.Add(N)
58       Если (Meta->Type.bMaterial)
60         Вызывает MaterialCurveNames.Add(N)
```

<a id="sym-1164421"></a>

## FAnimNode_RemoveCurve::Update_AnyThread

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_RemoveCurve.cpp, строка 67 · function

```
void FAnimNode_RemoveCurve::Update_AnyThread(const FAnimationUpdateContext & Context)
```

AST с фрагментами · строки 67–72

```
69 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(Update_AnyThread)
70 Вызывает SourcePose.Update(Context)
71 Вызывает GetEvaluateGraphExposedInputs().Execute(Context)
```

<a id="sym-1164422"></a>

## FAnimNode_RemoveCurve::Evaluate_AnyThread

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_RemoveCurve.cpp, строка 74 · function

```
void FAnimNode_RemoveCurve::Evaluate_AnyThread(FPoseContext & Output)
```

AST с фрагментами · строки 74–165

```
76 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(Evaluate_AnyThread)
77 Вызывает ANIM_MT_SCOPE_CYCLE_COUNTER_VERBOSE(RemoveCurve, !IsInGameThread())
80 Вызывает SourcePose.Evaluate(Output)
82 Если (!bEnabled)
84   Завершает вызов без значения
87 Объявляет — const bool bRemoveAllCurves = RemoveMode == ERemoveCurveMode::KeepOnlySpecifiedCurves ? true : false;
89 Если (!bRemoveAllCurves && Curves.Num() == 0)
91   Завершает вызов без значения
95 Объявляет — const bool bAffectsAllCurves = bAffectMorphTargetCurves && bAffectMaterialCurves && bAffectRegularCurves;
96 Если (bRemoveAllCurves && bAffectsAllCurves && Curves.IsEmpty())
98   Вызывает Output.Curve.Empty()
99   Завершает вызов без значения
102 Записывает в CurvesForRemoval значение {}
105 Объявляет — auto CurveIsOfAllowedToRemoveType = [this](const FName& CurveName) -> bool { // not allowed to be removed cause the type is checked off on the node if (!bAffectRegularCurves) { const bool bIsMorphTargetCurve = MorphTargetCurveNames.Contains(CurveName); const bool bIsMaterialCurve = MaterialCurveNames.Contains(CurveName); return (bIsMorphTargetCurve || bIsMaterialCurve) && // Regular (bAffectMorphTargetCurves || !bIsMorphTargetCurve) && // MorphTarget (bAffectMaterialCurves || !bIsMaterialCurve); // Material } else { return (bAffectMorphTargetCurves || !MorphTargetCurveNames.Contains(CurveName)) && // Morph target (bAffectMaterialCurves || !MaterialCurveNames.Contains(CurveName)); // Material } };
126 Если (bRemoveAllCurves)
128   Вызывает CurvesForRemoval.Reserve(Output.Curve.Num())
130   Вызывает Output.Curve.ForEachElement([this, bAffectsAllCurves, CurveIsOfAllowedToRemoveType](const UE::Anim::FCurveElement& Elem) { // is in exceptions list bool bIsInExceptions = Curves.Contains(Elem.Name); if (!bIsInExceptions && (bAffectsAllCurves || CurveIsOfAllowedToRemoveType(Elem.Name))) { CurvesForRemoval.Add(Elem.Name); } })
142 Иначе
144   Вызывает CurvesForRemoval.Reserve(Curves.Num())
147   Перебор — for (const FName& CurveName : Curves)
149     Если (bAffectsAllCurves || CurveIsOfAllowedToRemoveType(CurveName))
151       Вызывает CurvesForRemoval.Add(CurveName)
153   Операция — ;
157 Вызывает UE::Anim::FNamedValueArrayUtils::RemoveByPredicate( Output.Curve, CurvesForRemoval, [](const UE::Anim::FCurveElement& OutputCurve, const UE::Anim::FCurveElement& CurveToRemove) { return true; } )
```

<a id="sym-1164423"></a>

## FAnimNode_RemoveCurve::Evaluate_AnyThread::__anonb4a68fe70102

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_RemoveCurve.cpp, строка 106 · function

```
bool FAnimNode_RemoveCurve::Evaluate_AnyThread::__anonb4a68fe70102(const FName& CurveName)
```

Лямбда AST · строки 106–123

```
105 Захват лямбды — [this]
108 Если (!bAffectRegularCurves)
110   Объявляет — const bool bIsMorphTargetCurve = MorphTargetCurveNames.Contains(CurveName);
111   Объявляет — const bool bIsMaterialCurve = MaterialCurveNames.Contains(CurveName);
113   Возвращает (bIsMorphTargetCurve || bIsMaterialCurve) && // Regular (bAffectMorphTargetCurves || !bIsMorphTargetCurve) && // MorphTarget (bAffectMaterialCurves || !bIsMaterialCurve)
118 Иначе
120   Возвращает (bAffectMorphTargetCurves || !MorphTargetCurveNames.Contains(CurveName)) && // Morph target (bAffectMaterialCurves || !MaterialCurveNames.Contains(CurveName))
```

<a id="sym-1164424"></a>

## FAnimNode_RemoveCurve::Evaluate_AnyThread::__anonb4a68fe70202

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_RemoveCurve.cpp, строка 131 · function

```
FAnimNode_RemoveCurve::Evaluate_AnyThread::__anonb4a68fe70202(const UE::Anim::FCurveElement& Elem)
```

Лямбда AST · строки 131–140

```
130 Захват лямбды — [this, bAffectsAllCurves, CurveIsOfAllowedToRemoveType]
134 Объявляет — bool bIsInExceptions = Curves.Contains(Elem.Name);
136 Если (!bIsInExceptions && (bAffectsAllCurves || CurveIsOfAllowedToRemoveType(Elem.Name)))
138   Вызывает CurvesForRemoval.Add(Elem.Name)
```

<a id="sym-1164425"></a>

## FAnimNode_RemoveCurve::Evaluate_AnyThread::__anonb4a68fe70302

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_RemoveCurve.cpp, строка 161 · function

```
FAnimNode_RemoveCurve::Evaluate_AnyThread::__anonb4a68fe70302(const UE::Anim::FCurveElement& OutputCurve, const UE::Anim::FCurveElement& CurveToRemove)
```

Лямбда AST · строки 161–163

```
160 Захват лямбды — []
162 Возвращает true
```

<a id="sym-1164426"></a>

## FAnimNode_RemoveCurve::GatherDebugData

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_RemoveCurve.cpp, строка 167 · function

```
void FAnimNode_RemoveCurve::GatherDebugData(FNodeDebugData & DebugData)
```

AST с фрагментами · строки 167–199

```
169 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(GatherDebugData)
170 Объявляет — FString DebugLine = DebugData.GetNodeName(this);
172 Обновляет DebugLine операцией += с bEnabled ? TEXT("True") : TEXT("False")
173 Вызывает DebugData.AddDebugItem(DebugLine)
175 Записывает в DebugLine значение TEXT("Affects MorphTarget Type curves: ")
176 Обновляет DebugLine операцией += с bAffectMorphTargetCurves ? TEXT("True") : TEXT("False")
177 Вызывает DebugData.AddDebugItem(DebugLine)
179 Записывает в DebugLine значение TEXT("Affects Material Type curves: ")
180 Обновляет DebugLine операцией += с bAffectMaterialCurves ? TEXT("True") : TEXT("False")
181 Вызывает DebugData.AddDebugItem(DebugLine)
183 Записывает в DebugLine значение TEXT("Affects Regular Type curves: ")
184 Обновляет DebugLine операцией += с bAffectMaterialCurves ? TEXT("True") : TEXT("False")
185 Вызывает DebugData.AddDebugItem(DebugLine)
187 Записывает в DebugLine значение TEXT(" Removed=[")
188 Вызывает CurvesForRemoval.ForEachElement([&DebugLine](const UE::Anim::FCurveElement& Elem) { DebugLine += Elem.Name.ToString(); DebugLine += TEXT(", "); } )
195 Обновляет DebugLine операцией += с TEXT("]")
196 Вызывает DebugData.AddDebugItem(DebugLine)
198 Вызывает SourcePose.GatherDebugData(DebugData)
```

<a id="sym-1164427"></a>

## FAnimNode_RemoveCurve::GatherDebugData::__anonb4a68fe70402

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_RemoveCurve.cpp, строка 189 · function

```
FAnimNode_RemoveCurve::GatherDebugData::__anonb4a68fe70402(const UE::Anim::FCurveElement& Elem)
```

Лямбда AST · строки 189–192

```
188 Захват лямбды — [&DebugLine]
190 Обновляет DebugLine операцией += с Elem.Name.ToString()
191 Обновляет DebugLine операцией += с TEXT(", ")
```

<a id="sym-1164428"></a>

## FAnimNode_RotateRootBone::Initialize_AnyThread

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_RotateRootBone.cpp, строка 13 · function

```
void FAnimNode_RotateRootBone::Initialize_AnyThread(const FAnimationInitializeContext & Context)
```

AST с фрагментами · строки 13–22

```
15 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(Initialize_AnyThread)
16 Вызывает FAnimNode_Base::Initialize_AnyThread(Context)
18 Вызывает BasePose.Initialize(Context)
20 Вызывает PitchScaleBiasClamp.Reinitialize()
21 Вызывает YawScaleBiasClamp.Reinitialize()
```

<a id="sym-1164429"></a>

## FAnimNode_RotateRootBone::CacheBones_AnyThread

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_RotateRootBone.cpp, строка 24 · function

```
void FAnimNode_RotateRootBone::CacheBones_AnyThread(const FAnimationCacheBonesContext & Context)
```

AST с фрагментами · строки 24–28

```
26 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(CacheBones_AnyThread) BasePose.CacheBones(Context)
```

<a id="sym-1164430"></a>

## FAnimNode_RotateRootBone::Update_AnyThread

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_RotateRootBone.cpp, строка 30 · function

```
void FAnimNode_RotateRootBone::Update_AnyThread(const FAnimationUpdateContext & Context)
```

AST с фрагментами · строки 30–41

```
32 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(Update_AnyThread)
33 Вызывает GetEvaluateGraphExposedInputs().Execute(Context)
34 Вызывает BasePose.Update(Context)
36 Записывает в ActualPitch значение PitchScaleBiasClamp.ApplyTo(Pitch, Context.GetDeltaTime())
37 Записывает в ActualYaw значение YawScaleBiasClamp.ApplyTo(Yaw, Context.GetDeltaTime())
39 Вызывает TRACE_ANIM_NODE_VALUE(Context, TEXT("Pitch"), ActualPitch)
40 Вызывает TRACE_ANIM_NODE_VALUE(Context, TEXT("Yaw"), ActualYaw)
```

<a id="sym-1164431"></a>

## FAnimNode_RotateRootBone::Evaluate_AnyThread

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_RotateRootBone.cpp, строка 43 · function

```
void FAnimNode_RotateRootBone::Evaluate_AnyThread(FPoseContext & Output)
```

AST с фрагментами · строки 43–84

```
45 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(Evaluate_AnyThread)
46 Вызывает ANIM_MT_SCOPE_CYCLE_COUNTER_VERBOSE(RotateRootBone, !IsInGameThread())
49 Вызывает BasePose.Evaluate(Output)
51 Вызывает checkSlow(!FMath::IsNaN(ActualYaw) && FMath::IsFinite(ActualYaw))
52 Вызывает checkSlow(!FMath::IsNaN(ActualPitch) && FMath::IsFinite(ActualPitch))
54 Если (!FMath::IsNearlyZero(ActualPitch, KINDA_SMALL_NUMBER) || !FMath::IsNearlyZero(ActualYaw, KINDA_SMALL_NUMBER))
57   Объявляет — const FRotator DeltaRotation(ActualPitch, ActualYaw, 0.f);
58   Объявляет — const FQuat DeltaQuat(DeltaRotation);
59   Объявляет — const FQuat MeshToComponentQuat(MeshToComponent);
62   Объявляет — const FQuat MeshSpaceDeltaQuat = MeshToComponentQuat.Inverse() * DeltaQuat * MeshToComponentQuat;
65   Объявляет — FCompactPoseBoneIndex RootBoneIndex(0);
66   Вызывает Output.Pose[RootBoneIndex].SetRotation(Output.Pose[RootBoneIndex].GetRotation() * MeshSpaceDeltaQuat)
67   Вызывает Output.Pose[RootBoneIndex].NormalizeRotation()
69   Если (bRotateRootMotionAttribute)
72     Объявляет — const UE::Anim::IAnimRootMotionProvider* RootMotionProvider = UE::Anim::IAnimRootMotionProvider::Get();
73     Если (RootMotionProvider && RootMotionProvider->HasRootMotion(Output.CustomAttributes))
75       Объявляет — FTransform RootMotionTransformDelta;
76       Если (RootMotionProvider->ExtractRootMotion(Output.CustomAttributes, RootMotionTransformDelta))
78         Вызывает RootMotionTransformDelta.SetTranslation(MeshSpaceDeltaQuat.RotateVector(RootMotionTransformDelta.GetTranslation()))
79         Вызывает RootMotionProvider->OverrideRootMotion(RootMotionTransformDelta, Output.CustomAttributes)
```

<a id="sym-1164432"></a>

## FAnimNode_RotateRootBone::GatherDebugData

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_RotateRootBone.cpp, строка 87 · function

```
void FAnimNode_RotateRootBone::GatherDebugData(FNodeDebugData & DebugData)
```

AST с фрагментами · строки 87–96

```
89 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(GatherDebugData)
90 Объявляет — FString DebugLine = DebugData.GetNodeName(this);
92 Обновляет DebugLine операцией += с FString::Printf(TEXT("Pitch(%.2f) Yaw(%.2f)"), ActualPitch, ActualYaw)
93 Вызывает DebugData.AddDebugItem(DebugLine)
95 Вызывает BasePose.GatherDebugData(DebugData)
```

<a id="sym-1164433"></a>

## FAnimNode_RotateRootBone::FAnimNode_RotateRootBone

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_RotateRootBone.cpp, строка 98 · function

```
FAnimNode_RotateRootBone::FAnimNode_RotateRootBone()
```

AST · строки 98–106

```
99 Инициализирует — : Pitch(0.0f) , Yaw(0.0f) , MeshToComponent(FRotator::ZeroRotator) , bRotateRootMotionAttribute(false) , ActualPitch(0.f) , ActualYaw(0.f)
105 Пустое тело функции.
```

<a id="sym-1164434"></a>

## FAnimNode_RotationOffsetBlendSpace::FAnimNode_RotationOffsetBlendSpace

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_RotationOffsetBlendSpace.cpp, строка 14 · function

```
FAnimNode_RotationOffsetBlendSpace::FAnimNode_RotationOffsetBlendSpace()
```

AST · строки 14–23

```
15 Инициализирует — : LODThreshold(INDEX_NONE) , Alpha(1.f) , AlphaCurveName(NAME_None) , ActualAlpha(0.0f) , AlphaInputType(EAnimAlphaInputType::Float) , bAlphaBoolEnabled(false) , bIsLODEnabled(false)
22 Пустое тело функции.
```

<a id="sym-1164435"></a>

## FAnimNode_RotationOffsetBlendSpace::Initialize_AnyThread

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_RotationOffsetBlendSpace.cpp, строка 25 · function

```
void FAnimNode_RotationOffsetBlendSpace::Initialize_AnyThread(const FAnimationInitializeContext & Context)
```

AST с фрагментами · строки 25–30

```
27 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(Initialize_AnyThread)
28 Вызывает FAnimNode_BlendSpacePlayer::Initialize_AnyThread(Context)
29 Вызывает BasePose.Initialize(Context)
```

<a id="sym-1164436"></a>

## FAnimNode_RotationOffsetBlendSpace::CacheBones_AnyThread

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_RotationOffsetBlendSpace.cpp, строка 32 · function

```
void FAnimNode_RotationOffsetBlendSpace::CacheBones_AnyThread(const FAnimationCacheBonesContext & Context)
```

AST с фрагментами · строки 32–37

```
34 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(CacheBones_AnyThread)
35 Вызывает FAnimNode_BlendSpacePlayer::CacheBones_AnyThread(Context)
36 Вызывает BasePose.CacheBones(Context)
```

<a id="sym-1164437"></a>

## FAnimNode_RotationOffsetBlendSpace::UpdateAssetPlayer

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_RotationOffsetBlendSpace.cpp, строка 39 · function

```
void FAnimNode_RotationOffsetBlendSpace::UpdateAssetPlayer(const FAnimationUpdateContext & Context)
```

AST · строки 39–77

```
41 Записывает в ActualAlpha значение 0.f
42 Записывает в bIsLODEnabled значение IsLODEnabled(Context.AnimInstanceProxy)
43 Если (bIsLODEnabled)
45   Вызывает GetEvaluateGraphExposedInputs().Execute(Context)
48   Выбор ветви — switch (AlphaInputType)
50     Ветка EAnimAlphaInputType::Float
51       Записывает в ActualAlpha значение AlphaScaleBias.ApplyTo(AlphaScaleBiasClamp.ApplyTo(Alpha, Context.GetDeltaTime()))
52       Выходит из ближайшего цикла или switch — break;
53     Ветка EAnimAlphaInputType::Bool
54       Записывает в ActualAlpha значение AlphaBoolBlend.ApplyTo(bAlphaBoolEnabled, Context.GetDeltaTime())
55       Выходит из ближайшего цикла или switch — break;
56     Ветка EAnimAlphaInputType::Curve
57       Если (UAnimInstance* AnimInstance = Cast<UAnimInstance>(Context.AnimInstanceProxy->GetAnimInstanceObject()))
59         Записывает в ActualAlpha значение AlphaScaleBiasClamp.ApplyTo(AnimInstance->GetCurveValue(AlphaCurveName), Context.GetDeltaTime())
61       Выходит из ближайшего цикла или switch — break;
62   Операция — ;
65   Записывает в ActualAlpha значение FMath::Clamp<float>(ActualAlpha, 0.f, 1.f)
67   Если (FAnimWeight::IsRelevant(ActualAlpha))
69     Вызывает UpdateInternal(Context)
73 Вызывает BasePose.Update(Context)
75 Вызывает TRACE_ANIM_NODE_VALUE(Context, TEXT("Alpha"), ActualAlpha)
76 Вызывает TRACE_ANIM_NODE_VALUE(Context, TEXT("Playback Time"), InternalTimeAccumulator)
```

<a id="sym-1164438"></a>

## FAnimNode_RotationOffsetBlendSpace::Evaluate_AnyThread

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_RotationOffsetBlendSpace.cpp, строка 79 · function

```
void FAnimNode_RotationOffsetBlendSpace::Evaluate_AnyThread(FPoseContext & Context)
```

AST · строки 79–106

```
82 Вызывает BasePose.Evaluate(Context)
84 Если (bIsLODEnabled && FAnimWeight::IsRelevant(ActualAlpha) && GetBlendSpace())
87   Объявляет — FPoseContext MeshSpaceRotationAdditivePoseContext(Context);
88   Вызывает FAnimNode_BlendSpacePlayer::Evaluate_AnyThread(MeshSpaceRotationAdditivePoseContext)
91   Объявляет — FAnimationPoseData BaseAnimationPoseData(Context);
92   Объявляет — const FAnimationPoseData AdditiveAnimationPoseData(MeshSpaceRotationAdditivePoseContext);
94   Если (bApplyAdditiveInRootSpace)
96     Вызывает FAnimationRuntime::AccumulateRootSpaceRotationAdditiveToLocalPose(BaseAnimationPoseData, AdditiveAnimationPoseData, ActualAlpha)
98   Иначе
100     Вызывает FAnimationRuntime::AccumulateMeshSpaceRotationAdditiveToLocalPose(BaseAnimationPoseData, AdditiveAnimationPoseData, ActualAlpha)
104   Вызывает Context.Pose.NormalizeRotations()
```

<a id="sym-1164439"></a>

## FAnimNode_RotationOffsetBlendSpace::GatherDebugData

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_RotationOffsetBlendSpace.cpp, строка 108 · function

```
void FAnimNode_RotationOffsetBlendSpace::GatherDebugData(FNodeDebugData & DebugData)
```

AST с фрагментами · строки 108–117

```
110 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(GatherDebugData)
111 Объявляет — FString DebugLine = DebugData.GetNodeName(this);
113 Обновляет DebugLine операцией += с FString::Printf(TEXT("Alpha (%.1f%%) PlayTime (%.3f)"), ActualAlpha * 100.f, InternalTimeAccumulator)
114 Вызывает DebugData.AddDebugItem(DebugLine)
116 Вызывает BasePose.GatherDebugData(DebugData)
```

<a id="sym-1164440"></a>

## FAnimNode_RotationOffsetBlendSpaceGraph::Initialize_AnyThread

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_RotationOffsetBlendSpaceGraph.cpp, строка 10 · function

```
void FAnimNode_RotationOffsetBlendSpaceGraph::Initialize_AnyThread(const FAnimationInitializeContext & Context)
```

AST с фрагментами · строки 10–15

```
12 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(Initialize_AnyThread)
13 Вызывает FAnimNode_BlendSpaceGraphBase::Initialize_AnyThread(Context)
14 Вызывает BasePose.Initialize(Context)
```

<a id="sym-1164441"></a>

## FAnimNode_RotationOffsetBlendSpaceGraph::CacheBones_AnyThread

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_RotationOffsetBlendSpaceGraph.cpp, строка 17 · function

```
void FAnimNode_RotationOffsetBlendSpaceGraph::CacheBones_AnyThread(const FAnimationCacheBonesContext & Context)
```

AST с фрагментами · строки 17–22

```
19 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(CacheBones_AnyThread)
20 Вызывает FAnimNode_BlendSpaceGraphBase::CacheBones_AnyThread(Context)
21 Вызывает BasePose.CacheBones(Context)
```

<a id="sym-1164442"></a>

## FAnimNode_RotationOffsetBlendSpaceGraph::Update_AnyThread

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_RotationOffsetBlendSpaceGraph.cpp, строка 24 · function

```
void FAnimNode_RotationOffsetBlendSpaceGraph::Update_AnyThread(const FAnimationUpdateContext & Context)
```

AST · строки 24–42

```
26 Записывает в ActualAlpha значение 0.f
28 Записывает в bIsLODEnabled значение IsLODEnabled(Context.AnimInstanceProxy)
29 Если (bIsLODEnabled)
31   Вызывает GetEvaluateGraphExposedInputs().Execute(Context)
33   Если (FAnimNodeAlphaOptions::Update(*this, Context))
35     Вызывает FAnimNode_BlendSpaceGraphBase::UpdateInternal(Context)
39 Вызывает BasePose.Update(Context)
41 Вызывает TRACE_ANIM_NODE_VALUE(Context, TEXT("Alpha"), ActualAlpha)
```

<a id="sym-1164443"></a>

## FAnimNode_RotationOffsetBlendSpaceGraph::Evaluate_AnyThread

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_RotationOffsetBlendSpaceGraph.cpp, строка 44 · function

```
void FAnimNode_RotationOffsetBlendSpaceGraph::Evaluate_AnyThread(FPoseContext & Context)
```

AST · строки 44–71

```
47 Вызывает BasePose.Evaluate(Context)
49 Если (bIsLODEnabled && FAnimWeight::IsRelevant(ActualAlpha))
52   Объявляет — FPoseContext MeshSpaceRotationAdditivePoseContext(Context);
53   Вызывает FAnimNode_BlendSpaceGraphBase::Evaluate_AnyThread(MeshSpaceRotationAdditivePoseContext)
56   Объявляет — FAnimationPoseData BaseAnimationPoseData(Context);
57   Объявляет — const FAnimationPoseData AdditiveAnimationPoseData(MeshSpaceRotationAdditivePoseContext);
59   Если (bApplyAdditiveInRootSpace)
61     Вызывает FAnimationRuntime::AccumulateRootSpaceRotationAdditiveToLocalPose(BaseAnimationPoseData, AdditiveAnimationPoseData, ActualAlpha)
63   Иначе
65     Вызывает FAnimationRuntime::AccumulateMeshSpaceRotationAdditiveToLocalPose(BaseAnimationPoseData, AdditiveAnimationPoseData, ActualAlpha)
69   Вызывает Context.Pose.NormalizeRotations()
```

<a id="sym-1164444"></a>

## FAnimNode_RotationOffsetBlendSpaceGraph::GatherDebugData

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_RotationOffsetBlendSpaceGraph.cpp, строка 73 · function

```
void FAnimNode_RotationOffsetBlendSpaceGraph::GatherDebugData(FNodeDebugData & DebugData)
```

AST с фрагментами · строки 73–82

```
75 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(GatherDebugData)
76 Объявляет — FString DebugLine = DebugData.GetNodeName(this);
78 Обновляет DebugLine операцией += с FString::Printf(TEXT("Alpha (%.1f%%)"), ActualAlpha * 100.f)
79 Вызывает DebugData.AddDebugItem(DebugLine)
81 Вызывает BasePose.GatherDebugData(DebugData)
```

<a id="sym-1164445"></a>

## FAnimNode_SequenceEvaluatorBase::GetCurrentAssetTime

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_SequenceEvaluator.cpp, строка 9 · function

```
float FAnimNode_SequenceEvaluatorBase::GetCurrentAssetTime() const
```

Возвращает результат GetExplicitTime без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 9–12

```
11 Возвращает GetExplicitTime()
```

<a id="sym-1164446"></a>

## FAnimNode_SequenceEvaluatorBase::GetCurrentAssetLength

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_SequenceEvaluator.cpp, строка 14 · function

```
float FAnimNode_SequenceEvaluatorBase::GetCurrentAssetLength() const
```

AST · строки 14–18

```
16 Объявляет — UAnimSequenceBase* CurrentSequence = GetSequence();
17 Возвращает CurrentSequence ? CurrentSequence->GetPlayLength() : 0.0f
```

<a id="sym-1164447"></a>

## FAnimNode_SequenceEvaluatorBase::Initialize_AnyThread

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_SequenceEvaluator.cpp, строка 20 · function

```
void FAnimNode_SequenceEvaluatorBase::Initialize_AnyThread(const FAnimationInitializeContext & Context)
```

AST с фрагментами · строки 20–26

```
22 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(Initialize_AnyThread)
23 Вызывает FAnimNode_AssetPlayerBase::Initialize_AnyThread(Context)
24 Вызывает GetEvaluateGraphExposedInputs().Execute(Context)
25 Записывает в bReinitialized значение true
```

<a id="sym-1164448"></a>

## FAnimNode_SequenceEvaluatorBase::CacheBones_AnyThread

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_SequenceEvaluator.cpp, строка 28 · function

```
void FAnimNode_SequenceEvaluatorBase::CacheBones_AnyThread(const FAnimationCacheBonesContext & Context)
```

Текст тела в диапазоне Ctags · строки 28–31

```
30 Строка реализации — DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(CacheBones_AnyThread)
```

<a id="sym-1164449"></a>

## FAnimNode_SequenceEvaluatorBase::UpdateAssetPlayer

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_SequenceEvaluator.cpp, строка 33 · function

```
void FAnimNode_SequenceEvaluatorBase::UpdateAssetPlayer(const FAnimationUpdateContext & Context)
```

AST · строки 33–38

```
35 Вызывает GetEvaluateGraphExposedInputs().Execute(Context)
37 Вызывает PostExposedInputsUpdateAssetPlayer(Context)
```

<a id="sym-1164450"></a>

## FAnimNode_SequenceEvaluatorBase::PostExposedInputsUpdateAssetPlayer

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_SequenceEvaluator.cpp, строка 40 · function

```
void FAnimNode_SequenceEvaluatorBase::PostExposedInputsUpdateAssetPlayer(const FAnimationUpdateContext & Context)
```

AST · строки 40–90

```
42 Объявляет — float CurrentExplicitTime = GetExplicitTime();
44 Объявляет — UAnimSequenceBase* CurrentSequence = GetSequence();
45 Если (CurrentSequence)
48   Записывает в CurrentExplicitTime значение FMath::Clamp(CurrentExplicitTime, 0.f, CurrentSequence->GetPlayLength())
50   Если ((!GetTeleportToExplicitTime() || (GetGroupName() != NAME_None) || (GetGroupMethod() == EAnimSyncMethod::Graph)) && CurrentSequence->GetSkeleton() != nullptr)
52     Если (bReinitialized)
54       Выбор ветви — switch (GetReinitializationBehavior())
56         Ветка ESequenceEvalReinit::StartPosition
56           Записывает в InternalTimeAccumulator значение GetStartPosition()
56           Выходит из ближайшего цикла или switch — break;
57         Ветка ESequenceEvalReinit::ExplicitTime
57           Записывает в InternalTimeAccumulator значение CurrentExplicitTime
57           Выходит из ближайшего цикла или switch — break;
60       Записывает в InternalTimeAccumulator значение FMath::Clamp(InternalTimeAccumulator, 0.f, CurrentSequence->GetPlayLength())
63     Объявляет — const float TimeJump = GetEffectiveDeltaTime(CurrentExplicitTime, InternalTimeAccumulator);
67     Если (TimeJump == 0.f)
69       Записывает в InternalTimeAccumulator значение CurrentExplicitTime
72     Объявляет — const float DeltaTime = Context.GetDeltaTime();
73     Объявляет — const float RateScale = CurrentSequence->RateScale;
74     Объявляет — const float PlayRate = FMath::IsNearlyZero(DeltaTime) || FMath::IsNearlyZero(RateScale) ? 0.f : (TimeJump / (DeltaTime * RateScale));
75     Вызывает CreateTickRecordForNode(Context, CurrentSequence, IsLooping(), PlayRate, true)
77   Иначе
79     Записывает в InternalTimeAccumulator значение CurrentExplicitTime
80     Вызывает CreateTickRecordForNode(Context, CurrentSequence, IsLooping(), 0, true)
84 Записывает в bReinitialized значение false
86 Вызывает TRACE_ANIM_NODE_VALUE(Context, TEXT("Name"), CurrentSequence != nullptr ? CurrentSequence->GetFName() : NAME_None)
87 Вызывает TRACE_ANIM_NODE_VALUE(Context, TEXT("Sequence"), CurrentSequence)
88 Вызывает TRACE_ANIM_NODE_VALUE(Context, TEXT("InputTime"), CurrentExplicitTime)
89 Вызывает TRACE_ANIM_NODE_VALUE(Context, TEXT("Time"), InternalTimeAccumulator)
```

<a id="sym-1164451"></a>

## FAnimNode_SequenceEvaluatorBase::Evaluate_AnyThread

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_SequenceEvaluator.cpp, строка 92 · function

```
void FAnimNode_SequenceEvaluatorBase::Evaluate_AnyThread(FPoseContext & Output)
```

AST с фрагментами · строки 92–106

```
94 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(Evaluate_AnyThread)
95 Вызывает check(Output.AnimInstanceProxy != nullptr)
96 Объявляет — UAnimSequenceBase* CurrentSequence = GetSequence();
97 Если (CurrentSequence != nullptr && CurrentSequence->GetSkeleton() != nullptr)
99   Объявляет — FAnimationPoseData AnimationPoseData(Output);
100   Вызывает CurrentSequence->GetAnimationPose(AnimationPoseData, FAnimExtractContext(static_cast<double>(InternalTimeAccumulator), Output.AnimInstanceProxy->ShouldExtractRootMotion(), DeltaTimeRecord, IsLooping()))
102 Иначе
104   Вызывает Output.ResetToRefPose()
```

<a id="sym-1164452"></a>

## FAnimNode_SequenceEvaluatorBase::GatherDebugData

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_SequenceEvaluator.cpp, строка 108 · function

```
void FAnimNode_SequenceEvaluatorBase::GatherDebugData(FNodeDebugData & DebugData)
```

AST с фрагментами · строки 108–115

```
110 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(GatherDebugData)
111 Объявляет — FString DebugLine = DebugData.GetNodeName(this);
113 Обновляет DebugLine операцией += с FString::Printf(TEXT("('%s' InputTime: %.3f, Time: %.3f)"), *GetNameSafe(GetSequence()), GetExplicitTime(), InternalTimeAccumulator)
114 Вызывает DebugData.AddDebugItem(DebugLine, true)
```

<a id="sym-1164453"></a>

## FAnimNode_SequenceEvaluatorBase::GetEffectiveDeltaTime

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_SequenceEvaluator.cpp, строка 117 · function

```
float FAnimNode_SequenceEvaluatorBase::GetEffectiveDeltaTime(float ExplicitTime,float PrevExplicitTime) const
```

AST · строки 117–137

```
119 Объявляет — float DeltaTime = ExplicitTime - PrevExplicitTime;
121 Если (IsLooping())
123   Если (FMath::Abs(DeltaTime) > (GetSequence()->GetPlayLength() * 0.5f))
125     Если (DeltaTime > 0.f)
127       Обновляет DeltaTime операцией -= с GetSequence()->GetPlayLength()
129     Иначе
131       Обновляет DeltaTime операцией += с GetSequence()->GetPlayLength()
136 Возвращает DeltaTime
```

<a id="sym-1164454"></a>

## FAnimNode_SequenceEvaluator::SetSequence

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_SequenceEvaluator.cpp, строка 139 · function

```
bool FAnimNode_SequenceEvaluator::SetSequence(UAnimSequenceBase * InSequence)
```

AST · строки 139–153

```
141 Ветка препроцессора — #if WITH_EDITORONLY_DATA
142   Записывает в Sequence значение InSequence
143   Записывает в GET_MUTABLE_ANIM_NODE_DATA(TObjectPtr<UAnimSequenceBase>, Sequence) значение InSequence
146 Если (TObjectPtr<UAnimSequenceBase>* SequencePtr = GET_INSTANCE_ANIM_NODE_DATA_PTR(TObjectPtr<UAnimSequenceBase>, Sequence))
148   Записывает в *SequencePtr значение InSequence
149   Возвращает true
152 Возвращает false
```

<a id="sym-1164455"></a>

## FAnimNode_SequenceEvaluator::GetSequence

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_SequenceEvaluator.cpp, строка 155 · function

```
UAnimSequenceBase * FAnimNode_SequenceEvaluator::GetSequence() const
```

Возвращает результат GET_ANIM_NODE_DATA с аргументами TObjectPtr<UAnimSequenceBase>, Sequence. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 155–158

```
157 Возвращает GET_ANIM_NODE_DATA(TObjectPtr<UAnimSequenceBase>, Sequence)
```

<a id="sym-1164456"></a>

## FAnimNode_SequenceEvaluator::SetShouldUseExplicitFrame

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_SequenceEvaluator.cpp, строка 160 · function

```
bool FAnimNode_SequenceEvaluator::SetShouldUseExplicitFrame(bool bFlag)
```

AST с фрагментами · строки 160–173

```
162 Ветка препроцессора — #if WITH_EDITORONLY_DATA
163   Записывает в bUseExplicitFrame значение bFlag
166 Если (bool* bUseExplicitFrameState = GET_INSTANCE_ANIM_NODE_DATA_PTR(bool, bUseExplicitFrame))
168   Записывает в *bUseExplicitFrameState значение bFlag
169   Возвращает true
172 Возвращает false
```

<a id="sym-1164457"></a>

## FAnimNode_SequenceEvaluator::ShouldUseExplicitFrame

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_SequenceEvaluator.cpp, строка 175 · function

```
bool FAnimNode_SequenceEvaluator::ShouldUseExplicitFrame() const
```

Возвращает результат GET_ANIM_NODE_DATA с аргументами bool, bUseExplicitFrame. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST с фрагментами · строки 175–178

```
177 Возвращает GET_ANIM_NODE_DATA(bool, bUseExplicitFrame)
```

<a id="sym-1164458"></a>

## FAnimNode_SequenceEvaluator::GetExplicitFrame

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_SequenceEvaluator.cpp, строка 180 · function

```
int32 FAnimNode_SequenceEvaluator::GetExplicitFrame() const
```

Возвращает результат GET_ANIM_NODE_DATA с аргументами int32, ExplicitFrame. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 180–183

```
182 Возвращает GET_ANIM_NODE_DATA(int32, ExplicitFrame)
```

<a id="sym-1164459"></a>

## FAnimNode_SequenceEvaluator::SetExplicitFrame

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_SequenceEvaluator.cpp, строка 185 · function

```
bool FAnimNode_SequenceEvaluator::SetExplicitFrame(int32 InFrame)
```

AST · строки 185–198

```
187 Ветка препроцессора — #if WITH_EDITORONLY_DATA
188   Записывает в ExplicitFrame значение InFrame
191 Если (int32* ExplicitFramePtr = GET_INSTANCE_ANIM_NODE_DATA_PTR(int32, ExplicitFrame))
193   Записывает в *ExplicitFramePtr значение InFrame
194   Возвращает true
197 Возвращает false
```

<a id="sym-1164460"></a>

## FAnimNode_SequenceEvaluator::GetExplicitTime

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_SequenceEvaluator.cpp, строка 200 · function

```
float FAnimNode_SequenceEvaluator::GetExplicitTime() const
```

AST с фрагментами · строки 200–214

```
202 Если (ShouldUseExplicitFrame())
204   Если (const UAnimSequenceBase* SequenceBase = GetSequence())
206     Объявляет — const int32 Frame = GET_ANIM_NODE_DATA(int32, ExplicitFrame);
207     Возвращает SequenceBase->GetSamplingFrameRate().AsSeconds(Frame)
210   Возвращает 0.f
213 Возвращает GET_ANIM_NODE_DATA(float, ExplicitTime)
```

<a id="sym-1164461"></a>

## FAnimNode_SequenceEvaluator::SetExplicitTime

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_SequenceEvaluator.cpp, строка 216 · function

```
bool FAnimNode_SequenceEvaluator::SetExplicitTime(float InTime)
```

AST с фрагментами · строки 216–229

```
218 Ветка препроцессора — #if WITH_EDITORONLY_DATA
219   Записывает в ExplicitTime значение InTime
222 Если (float* ExplicitTimePtr = GET_INSTANCE_ANIM_NODE_DATA_PTR(float, ExplicitTime))
224   Записывает в *ExplicitTimePtr значение InTime
225   Возвращает true
228 Возвращает false
```

<a id="sym-1164462"></a>

## FAnimNode_SequenceEvaluator::SetShouldLoop

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_SequenceEvaluator.cpp, строка 231 · function

```
bool FAnimNode_SequenceEvaluator::SetShouldLoop(bool bInShouldLoop)
```

AST с фрагментами · строки 231–244

```
233 Ветка препроцессора — #if WITH_EDITORONLY_DATA
234   Записывает в bShouldLoop значение bInShouldLoop
237 Если (bool* bShouldLoopPtr = GET_INSTANCE_ANIM_NODE_DATA_PTR(bool, bShouldLoop))
239   Записывает в *bShouldLoopPtr значение bInShouldLoop
240   Возвращает true
243 Возвращает false
```

<a id="sym-1164463"></a>

## FAnimNode_SequenceEvaluator::IsLooping

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_SequenceEvaluator.cpp, строка 246 · function

```
bool FAnimNode_SequenceEvaluator::IsLooping() const
```

Возвращает результат GET_ANIM_NODE_DATA с аргументами bool, bShouldLoop. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST с фрагментами · строки 246–249

```
248 Возвращает GET_ANIM_NODE_DATA(bool, bShouldLoop)
```

<a id="sym-1164464"></a>

## FAnimNode_SequenceEvaluator::GetTeleportToExplicitTime

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_SequenceEvaluator.cpp, строка 251 · function

```
bool FAnimNode_SequenceEvaluator::GetTeleportToExplicitTime() const
```

Возвращает результат GET_ANIM_NODE_DATA с аргументами bool, bTeleportToExplicitTime. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST с фрагментами · строки 251–254

```
253 Возвращает GET_ANIM_NODE_DATA(bool, bTeleportToExplicitTime)
```

<a id="sym-1164465"></a>

## FAnimNode_SequenceEvaluator::GetReinitializationBehavior

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_SequenceEvaluator.cpp, строка 256 · function

```
TEnumAsByte<ESequenceEvalReinit::Type> FAnimNode_SequenceEvaluator::GetReinitializationBehavior() const
```

Возвращает результат GET_ANIM_NODE_DATA с аргументами TEnumAsByte<ESequenceEvalReinit::Type>, ReinitializationBehavior. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 256–259

```
258 Возвращает GET_ANIM_NODE_DATA(TEnumAsByte<ESequenceEvalReinit::Type>, ReinitializationBehavior)
```

<a id="sym-1164466"></a>

## FAnimNode_SequenceEvaluator::GetStartPosition

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_SequenceEvaluator.cpp, строка 261 · function

```
float FAnimNode_SequenceEvaluator::GetStartPosition() const
```

Возвращает результат GET_ANIM_NODE_DATA с аргументами float, StartPosition. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST с фрагментами · строки 261–264

```
263 Возвращает GET_ANIM_NODE_DATA(float, StartPosition)
```

<a id="sym-1164467"></a>

## FAnimNode_SequenceEvaluator::GetGroupName

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_SequenceEvaluator.cpp, строка 266 · function

```
FName FAnimNode_SequenceEvaluator::GetGroupName() const
```

Возвращает результат GET_ANIM_NODE_DATA с аргументами FName, GroupName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 266–269

```
268 Возвращает GET_ANIM_NODE_DATA(FName, GroupName)
```

<a id="sym-1164468"></a>

## FAnimNode_SequenceEvaluator::GetGroupRole

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_SequenceEvaluator.cpp, строка 271 · function

```
EAnimGroupRole::Type FAnimNode_SequenceEvaluator::GetGroupRole() const
```

Возвращает результат GET_ANIM_NODE_DATA с аргументами TEnumAsByte<EAnimGroupRole::Type>, GroupRole. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 271–274

```
273 Возвращает GET_ANIM_NODE_DATA(TEnumAsByte<EAnimGroupRole::Type>, GroupRole)
```

<a id="sym-1164469"></a>

## FAnimNode_SequenceEvaluator::GetGroupMethod

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_SequenceEvaluator.cpp, строка 276 · function

```
EAnimSyncMethod FAnimNode_SequenceEvaluator::GetGroupMethod() const
```

Возвращает результат GET_ANIM_NODE_DATA с аргументами EAnimSyncMethod, Method. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 276–279

```
278 Возвращает GET_ANIM_NODE_DATA(EAnimSyncMethod, Method)
```

<a id="sym-1164470"></a>

## FAnimNode_SequenceEvaluator::GetIgnoreForRelevancyTest

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_SequenceEvaluator.cpp, строка 281 · function

```
bool FAnimNode_SequenceEvaluator::GetIgnoreForRelevancyTest() const
```

Возвращает результат GET_ANIM_NODE_DATA с аргументами bool, bIgnoreForRelevancyTest. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST с фрагментами · строки 281–284

```
283 Возвращает GET_ANIM_NODE_DATA(bool, bIgnoreForRelevancyTest)
```

<a id="sym-1164471"></a>

## FAnimNode_SequenceEvaluator::SetGroupName

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_SequenceEvaluator.cpp, строка 286 · function

```
bool FAnimNode_SequenceEvaluator::SetGroupName(FName InGroupName)
```

AST · строки 286–299

```
288 Ветка препроцессора — #if WITH_EDITORONLY_DATA
289   Записывает в GroupName значение InGroupName
292 Если (FName* GroupNamePtr = GET_INSTANCE_ANIM_NODE_DATA_PTR(FName, GroupName))
294   Записывает в *GroupNamePtr значение InGroupName
295   Возвращает true
298 Возвращает false
```

<a id="sym-1164472"></a>

## FAnimNode_SequenceEvaluator::SetGroupRole

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_SequenceEvaluator.cpp, строка 301 · function

```
bool FAnimNode_SequenceEvaluator::SetGroupRole(EAnimGroupRole::Type InRole)
```

AST · строки 301–314

```
303 Ветка препроцессора — #if WITH_EDITORONLY_DATA
304   Записывает в GroupRole значение InRole
307 Если (TEnumAsByte<EAnimGroupRole::Type>* GroupRolePtr = GET_INSTANCE_ANIM_NODE_DATA_PTR(TEnumAsByte<EAnimGroupRole::Type>, GroupRole))
309   Записывает в *GroupRolePtr значение InRole
310   Возвращает true
313 Возвращает false
```

<a id="sym-1164473"></a>

## FAnimNode_SequenceEvaluator::SetGroupMethod

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_SequenceEvaluator.cpp, строка 316 · function

```
bool FAnimNode_SequenceEvaluator::SetGroupMethod(EAnimSyncMethod InMethod)
```

AST · строки 316–329

```
318 Ветка препроцессора — #if WITH_EDITORONLY_DATA
319   Записывает в Method значение InMethod
322 Если (EAnimSyncMethod* MethodPtr = GET_INSTANCE_ANIM_NODE_DATA_PTR(EAnimSyncMethod, Method))
324   Записывает в *MethodPtr значение InMethod
325   Возвращает true
328 Возвращает false
```

<a id="sym-1164474"></a>

## FAnimNode_SequenceEvaluator::SetIgnoreForRelevancyTest

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_SequenceEvaluator.cpp, строка 331 · function

```
bool FAnimNode_SequenceEvaluator::SetIgnoreForRelevancyTest(bool bInIgnoreForRelevancyTest)
```

AST с фрагментами · строки 331–344

```
333 Ветка препроцессора — #if WITH_EDITORONLY_DATA
334   Записывает в bIgnoreForRelevancyTest значение bInIgnoreForRelevancyTest
337 Если (bool* bIgnoreForRelevancyTestPtr = GET_INSTANCE_ANIM_NODE_DATA_PTR(bool, bIgnoreForRelevancyTest))
339   Записывает в *bIgnoreForRelevancyTestPtr значение bInIgnoreForRelevancyTest
340   Возвращает true
343 Возвращает false
```

<a id="sym-1164475"></a>

## FAnimNode_Slot::Initialize_AnyThread

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_Slot.cpp, строка 27 · function

```
void FAnimNode_Slot::Initialize_AnyThread(const FAnimationInitializeContext & Context)
```

AST с фрагментами · строки 27–41

```
29 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(Initialize_AnyThread)
30 Вызывает FAnimNode_Base::Initialize_AnyThread(Context)
32 Вызывает Source.Initialize(Context)
33 Вызывает WeightData.Reset()
36 Если (!SlotNodeInitializationCounter.IsSynchronized_Counter(Context.AnimInstanceProxy->GetSlotNodeInitializationCounter()))
38   Вызывает SlotNodeInitializationCounter.SynchronizeWith(Context.AnimInstanceProxy->GetSlotNodeInitializationCounter())
39   Вызывает Context.AnimInstanceProxy->RegisterSlotNodeWithAnimInstance(SlotName)
```

<a id="sym-1164476"></a>

## FAnimNode_Slot::CacheBones_AnyThread

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_Slot.cpp, строка 43 · function

```
void FAnimNode_Slot::CacheBones_AnyThread(const FAnimationCacheBonesContext & Context)
```

AST с фрагментами · строки 43–47

```
45 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(CacheBones_AnyThread) Source.CacheBones(Context)
```

<a id="sym-1164477"></a>

## FAnimNode_Slot::Update_AnyThread

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_Slot.cpp, строка 49 · function

```
void FAnimNode_Slot::Update_AnyThread(const FAnimationUpdateContext & Context)
```

AST с фрагментами · строки 49–95

```
51 Фрагмент с неоднозначным синтаксисом — DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(Update_AnyThread) // Update weights. const
54 Объявляет — float PreviousSourceWeight = WeightData.SourceWeight;
55 Вызывает Context.AnimInstanceProxy->GetSlotWeight(SlotName, OUT WeightData.SlotNodeWeight, OUT WeightData.SourceWeight, OUT WeightData.TotalNodeWeight)
58 Вызывает Context.AnimInstanceProxy->UpdateSlotNodeWeight(SlotName, WeightData.SlotNodeWeight, Context.GetFinalBlendWeight())
60 Объявляет — FInertializationRequest InertializationRequest;
61 Если (Context.AnimInstanceProxy->GetSlotInertializationRequestData(SlotName, InertializationRequest))
63   Объявляет — UE::Anim::IInertializationRequester* InertializationRequester = Context.GetMessage<UE::Anim::IInertializationRequester>();
64   Если (InertializationRequester)
66     Ветка препроцессора — #if ANIM_TRACE_ENABLED
67       Записывает в InertializationRequest.NodeId значение Context.GetCurrentNodeId()
68       Записывает в InertializationRequest.AnimInstance значение Context.AnimInstanceProxy->GetAnimInstanceObject()
71     Вызывает InertializationRequester->RequestInertialization(InertializationRequest)
73   Иначе
75     Вызывает FAnimNode_Inertialization::LogRequestError(Context, Source)
79 Объявляет — const bool bUpdateSource = bAlwaysUpdateSourcePose || FAnimWeight::IsRelevant(WeightData.SourceWeight);
80 Если (bUpdateSource)
82   Объявляет — const float SourceWeight = FMath::Max(FAnimWeight::GetSmallestRelevantWeight(), WeightData.SourceWeight);
83   Объявляет — const bool bBlendingOutSource = PreviousSourceWeight > WeightData.SourceWeight || FAnimWeight::IsFullWeight(WeightData.SlotNodeWeight);
84   Объявляет — const FAnimationUpdateContext SourceContext = MontageCVars::bMarkMontageSourceAsBlendingOut && bBlendingOutSource ? Context.AsInactive() : Context;
85   Вызывает Source.Update(SourceContext.FractionalWeight(SourceWeight))
88 Ветка препроцессора — #if ANIM_TRACE_ENABLED
89   Вызывает TRACE_ANIM_NODE_VALUE(Context, TEXT("Name"), SlotName)
90   Вызывает TRACE_ANIM_NODE_VALUE(Context, TEXT("Slot Weight"), WeightData.SlotNodeWeight)
91   Вызывает TRACE_ANIM_NODE_VALUE(Context, TEXT("Pose Source"), (WeightData.SourceWeight <= ZERO_ANIMWEIGHT_THRESH))
93   Вызывает Context.AnimInstanceProxy->TraceMontageEvaluationData(Context, SlotName)
```

<a id="sym-1164478"></a>

## FAnimNode_Slot::Evaluate_AnyThread

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_Slot.cpp, строка 97 · function

```
void FAnimNode_Slot::Evaluate_AnyThread(FPoseContext & Output)
```

AST с фрагментами · строки 97–130

```
99 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(Evaluate_AnyThread)
100 Вызывает ANIM_MT_SCOPE_CYCLE_COUNTER_VERBOSE(Slot, !IsInGameThread())
103 Если (WeightData.SlotNodeWeight <= ZERO_ANIMWEIGHT_THRESH)
105   Вызывает Source.Evaluate(Output)
106   Вызывает PostEvaluateSourcePose(Output)
108 Иначе
110   Объявляет — FPoseContext SourceContext(Output);
111   Если (WeightData.SourceWeight > ZERO_ANIMWEIGHT_THRESH)
113     Вызывает Source.Evaluate(SourceContext)
116   Вызывает PostEvaluateSourcePose(SourceContext)
117   Объявляет — const FAnimationPoseData SourcePoseData(SourceContext);
118   Объявляет — FAnimationPoseData OutputPoseData(Output);
119   Вызывает Output.AnimInstanceProxy->SlotEvaluatePose(SlotName, SourcePoseData, WeightData.SourceWeight, OutputPoseData, WeightData.SlotNodeWeight, WeightData.TotalNodeWeight)
121   Вызывает checkSlow(!Output.ContainsNaN())
122   Вызывает checkSlow(Output.IsNormalized())
126 Если (IModularFeatures::Get().IsModularFeatureAvailable(IAnimGraphRuntime_SequencerMixerTargetConnector::GetModularFeatureName()))
128   Вызывает IModularFeatures::Get().GetModularFeature<IAnimGraphRuntime_SequencerMixerTargetConnector>(IAnimGraphRuntime_SequencerMixerTargetConnector::GetModularFeatureName()).ApplySequencerMixedPose(Output, SlotName)
```

<a id="sym-1164479"></a>

## FAnimNode_Slot::GatherDebugData

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_Slot.cpp, строка 132 · function

```
void FAnimNode_Slot::GatherDebugData(FNodeDebugData & DebugData)
```

AST с фрагментами · строки 132–161

```
134 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(GatherDebugData)
135 Объявляет — FString DebugLine = DebugData.GetNodeName(this);
136 Обновляет DebugLine операцией += с FString::Printf(TEXT("(Slot Name: '%s' Weight:%.1f%%)"), *SlotName.ToString(), WeightData.SlotNodeWeight*100.f)
138 Объявляет — bool const bIsPoseSource = (WeightData.SourceWeight <= ZERO_ANIMWEIGHT_THRESH);
139 Вызывает DebugData.AddDebugItem(DebugLine, bIsPoseSource)
140 Вызывает Source.GatherDebugData(DebugData.BranchFlow(WeightData.SourceWeight))
142 Перебор — for (FAnimMontageInstance* MontageInstance : DebugData.AnimInstance->MontageInstances)
144   Если (MontageInstance->IsValid() && MontageInstance->Montage->IsValidSlot(SlotName))
146     Если (const FAnimTrack* const Track = MontageInstance->Montage->GetAnimationData(SlotName))
148       Если (const FAnimSegment* const Segment = Track->GetSegmentAtTime(MontageInstance->GetPosition()))
150         Объявляет — float CurrentAnimPos;
151         Если (UAnimSequenceBase* Anim = Segment->GetAnimationData(MontageInstance->GetPosition(), CurrentAnimPos))
153           Объявляет — FString MontageLine = FString::Printf(TEXT("Montage('%s') Anim('%s') P(%.2f) W(%.0f%%)"), *MontageInstance->Montage->GetName(), *Anim->GetName(), CurrentAnimPos, WeightData.SlotNodeWeight*100.f);
154           Вызывает DebugData.BranchFlow(1.0f).AddDebugItem(MontageLine, true)
155           Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1164480"></a>

## FAnimNode_Slot::FAnimNode_Slot

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_Slot.cpp, строка 163 · function

```
FAnimNode_Slot::FAnimNode_Slot()
```

AST · строки 163–167

```
164 Инициализирует — : SlotName(FAnimSlotGroup::DefaultSlotName) , bAlwaysUpdateSourcePose(false)
166 Пустое тело функции.
```

<a id="sym-1164481"></a>

## FAnimNode_Sync::Initialize_AnyThread

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_Sync.cpp, строка 8 · function

```
void FAnimNode_Sync::Initialize_AnyThread(const FAnimationInitializeContext & Context)
```

Передаёт управление Source.Initialize с аргументами Context. Сам вызов записан как отдельная инструкция.

AST · строки 8–11

```
10 Вызывает Source.Initialize(Context)
```

<a id="sym-1164482"></a>

## FAnimNode_Sync::Update_AnyThread

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_Sync.cpp, строка 13 · function

```
void FAnimNode_Sync::Update_AnyThread(const FAnimationUpdateContext & Context)
```

AST · строки 13–19

```
15 Объявляет — const bool bApplySyncing = GroupName != NAME_None;
16 Объявляет — UE::Anim::TOptionalScopedGraphMessage<UE::Anim::FAnimSyncGroupScope> Message(bApplySyncing, Context, Context, GroupName, GroupRole);
18 Вызывает Source.Update(Context)
```

<a id="sym-1164483"></a>

## FAnimNode_Sync::CacheBones_AnyThread

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_Sync.cpp, строка 21 · function

```
void FAnimNode_Sync::CacheBones_AnyThread(const FAnimationCacheBonesContext & Context)
```

Передаёт управление Source.CacheBones с аргументами Context. Сам вызов записан как отдельная инструкция.

AST · строки 21–24

```
23 Вызывает Source.CacheBones(Context)
```

<a id="sym-1164484"></a>

## FAnimNode_Sync::Evaluate_AnyThread

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_Sync.cpp, строка 26 · function

```
void FAnimNode_Sync::Evaluate_AnyThread(FPoseContext & Output)
```

Передаёт управление Source.Evaluate с аргументами Output. Сам вызов записан как отдельная инструкция.

AST · строки 26–29

```
28 Вызывает Source.Evaluate(Output)
```

<a id="sym-1164485"></a>

## FAnimNode_Sync::GatherDebugData

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_Sync.cpp, строка 31 · function

```
void FAnimNode_Sync::GatherDebugData(FNodeDebugData & DebugData)
```

AST · строки 31–36

```
33 Вызывает DebugData.AddDebugItem(DebugData.GetNodeName(this))
35 Вызывает Source.GatherDebugData(DebugData)
```

<a id="sym-1164486"></a>

## FAnimNode_TwoWayBlend::Initialize_AnyThread

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_TwoWayBlend.cpp, строка 15 · function

```
void FAnimNode_TwoWayBlend::Initialize_AnyThread(const FAnimationInitializeContext & Context)
```

AST с фрагментами · строки 15–28

```
17 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(Initialize_AnyThread)
18 Вызывает FAnimNode_Base::Initialize_AnyThread(Context)
20 Вызывает A.Initialize(Context)
21 Вызывает B.Initialize(Context)
23 Записывает в bAIsRelevant значение false
24 Записывает в bBIsRelevant значение false
26 Вызывает AlphaBoolBlend.Reinitialize()
27 Вызывает AlphaScaleBiasClamp.Reinitialize()
```

<a id="sym-1164487"></a>

## FAnimNode_TwoWayBlend::CacheBones_AnyThread

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_TwoWayBlend.cpp, строка 30 · function

```
void FAnimNode_TwoWayBlend::CacheBones_AnyThread(const FAnimationCacheBonesContext & Context)
```

AST с фрагментами · строки 30–35

```
32 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(CacheBones_AnyThread) A.CacheBones(Context)
34 Вызывает B.CacheBones(Context)
```

<a id="sym-1164488"></a>

## FAnimNode_TwoWayBlend::Update_AnyThread

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_TwoWayBlend.cpp, строка 37 · function

```
void FAnimNode_TwoWayBlend::Update_AnyThread(const FAnimationUpdateContext & Context)
```

AST с фрагментами · строки 37–120

```
39 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(Update_AnyThread)
40 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FAnimationNode_TwoWayBlend_Update)
41 Вызывает GetEvaluateGraphExposedInputs().Execute(Context)
43 Записывает в InternalBlendAlpha значение 0.f
44 Выбор ветви — switch (AlphaInputType)
46   Ветка EAnimAlphaInputType::Float
47     Записывает в InternalBlendAlpha значение AlphaScaleBias.ApplyTo(AlphaScaleBiasClamp.ApplyTo(Alpha, Context.GetDeltaTime()))
48     Выходит из ближайшего цикла или switch — break;
49   Ветка EAnimAlphaInputType::Bool
50     Записывает в InternalBlendAlpha значение AlphaBoolBlend.ApplyTo(bAlphaBoolEnabled, Context.GetDeltaTime())
51     Выходит из ближайшего цикла или switch — break;
52   Ветка EAnimAlphaInputType::Curve
53     Если (UAnimInstance* AnimInstance = Cast<UAnimInstance>(Context.AnimInstanceProxy->GetAnimInstanceObject()))
55       Записывает в InternalBlendAlpha значение AlphaScaleBiasClamp.ApplyTo(AnimInstance->GetCurveValue(AlphaCurveName), Context.GetDeltaTime())
57     Выходит из ближайшего цикла или switch — break;
58 Операция — ;
61 Записывает в InternalBlendAlpha значение FMath::Clamp<float>(InternalBlendAlpha, 0.f, 1.f)
63 Объявляет — const bool bNewAIsRelevant = !FAnimWeight::IsFullWeight(InternalBlendAlpha);
64 Объявляет — const bool bNewBIsRelevant = FAnimWeight::IsRelevant(InternalBlendAlpha);
67 Если (bResetChildOnActivation)
69   Если (bNewAIsRelevant && !bAIsRelevant)
71     Объявляет — FAnimationInitializeContext ReinitializeContext(Context.AnimInstanceProxy, Context.SharedContext);
74     Вызывает A.Initialize(ReinitializeContext)
77   Если (bNewBIsRelevant && !bBIsRelevant)
79     Объявляет — FAnimationInitializeContext ReinitializeContext(Context.AnimInstanceProxy, Context.SharedContext);
82     Вызывает B.Initialize(ReinitializeContext)
86 Записывает в bAIsRelevant значение bNewAIsRelevant
87 Записывает в bBIsRelevant значение bNewBIsRelevant
89 Если (bBIsRelevant)
91   Если (bAIsRelevant)
94     Вызывает A.Update(Context.FractionalWeight(1.0f - InternalBlendAlpha))
95     Вызывает B.Update(Context.FractionalWeight(InternalBlendAlpha))
97   Иначе
99     Если (bAlwaysUpdateChildren)
101       Вызывает A.Update(Context.FractionalWeight(FAnimWeight::GetSmallestRelevantWeight()))
105     Вызывает B.Update(Context)
108 Иначе
111   Вызывает A.Update(Context)
113   Если (bAlwaysUpdateChildren)
115     Вызывает B.Update(Context.FractionalWeight(FAnimWeight::GetSmallestRelevantWeight()))
119 Вызывает TRACE_ANIM_NODE_VALUE(Context, TEXT("Alpha"), InternalBlendAlpha)
```

<a id="sym-1164489"></a>

## FAnimNode_TwoWayBlend::Evaluate_AnyThread

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_TwoWayBlend.cpp, строка 122 · function

```
void FAnimNode_TwoWayBlend::Evaluate_AnyThread(FPoseContext & Output)
```

AST с фрагментами · строки 122–150

```
124 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(Evaluate_AnyThread)
125 Вызывает ANIM_MT_SCOPE_CYCLE_COUNTER_VERBOSE(TwoWayBlend, !IsInGameThread())
127 Если (bBIsRelevant)
129   Если (bAIsRelevant)
132     Вызывает A.Evaluate(Output)
134     Объявляет — FPoseContext Pose2(Output);
135     Вызывает B.Evaluate(Pose2)
137     Объявляет — FAnimationPoseData InOutPoseData(Output);
138     Объявляет — const FAnimationPoseData PoseTwoData(Pose2);
139     Вызывает FAnimationRuntime::BlendTwoPosesTogetherInPlace(InOutPoseData, PoseTwoData, (1.0f - InternalBlendAlpha))
141   Иначе
143     Вызывает B.Evaluate(Output)
146 Иначе
148   Вызывает A.Evaluate(Output)
```

<a id="sym-1164490"></a>

## FAnimNode_TwoWayBlend::GatherDebugData

Source/Runtime/AnimGraphRuntime/Private/AnimNodes/AnimNode_TwoWayBlend.cpp, строка 153 · function

```
void FAnimNode_TwoWayBlend::GatherDebugData(FNodeDebugData & DebugData)
```

AST с фрагментами · строки 153–162

```
155 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(GatherDebugData)
156 Объявляет — FString DebugLine = DebugData.GetNodeName(this);
157 Обновляет DebugLine операцией += с FString::Printf(TEXT("(Alpha: %.1f%%)"), InternalBlendAlpha *100)
158 Вызывает DebugData.AddDebugItem(DebugLine)
160 Вызывает A.GatherDebugData(DebugData.BranchFlow(1.f - InternalBlendAlpha))
161 Вызывает B.GatherDebugData(DebugData.BranchFlow(InternalBlendAlpha))
```

<a id="sym-1164491"></a>

## UAnimNotify_PlayMontageNotify::UAnimNotify_PlayMontageNotify

Source/Runtime/AnimGraphRuntime/Private/AnimNotify_PlayMontageNotify.cpp, строка 15 · function

```
UAnimNotify_PlayMontageNotify::UAnimNotify_PlayMontageNotify(const FObjectInitializer & ObjectInitializer)
```

AST · строки 15–19

```
16 Инициализирует — : Super(ObjectInitializer)
18 Записывает в bIsNativeBranchingPoint значение true
```

<a id="sym-1164492"></a>

## UAnimNotify_PlayMontageNotify::BranchingPointNotify

Source/Runtime/AnimGraphRuntime/Private/AnimNotify_PlayMontageNotify.cpp, строка 22 · function

```
void UAnimNotify_PlayMontageNotify::BranchingPointNotify(FBranchingPointNotifyPayload & BranchingPointPayload)
```

AST · строки 22–33

```
24 Вызывает Super::BranchingPointNotify(BranchingPointPayload)
26 Если (USkeletalMeshComponent* MeshComp = BranchingPointPayload.SkelMeshComponent)
28   Если (UAnimInstance* AnimInstance = MeshComp->GetAnimInstance())
30     Вызывает AnimInstance->OnPlayMontageNotifyBegin.Broadcast(NotifyName, BranchingPointPayload)
```

<a id="sym-1164493"></a>

## UAnimNotify_PlayMontageNotify::GetNotifyName_Implementation

Source/Runtime/AnimGraphRuntime/Private/AnimNotify_PlayMontageNotify.cpp, строка 35 · function

```
FString UAnimNotify_PlayMontageNotify::GetNotifyName_Implementation() const
```

Возвращает результат NotifyName.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–38

```
37 Возвращает NotifyName.ToString()
```

<a id="sym-1164494"></a>

## UAnimNotify_PlayMontageNotify::CanBePlaced

Source/Runtime/AnimGraphRuntime/Private/AnimNotify_PlayMontageNotify.cpp, строка 41 · function

```
bool UAnimNotify_PlayMontageNotify::CanBePlaced(UAnimSequenceBase * Animation) const
```

AST · строки 41–44

```
43 Возвращает (Animation && Animation->IsA(UAnimMontage::StaticClass()))
```

<a id="sym-1164495"></a>

## UAnimNotify_PlayMontageNotifyWindow::UAnimNotify_PlayMontageNotifyWindow

Source/Runtime/AnimGraphRuntime/Private/AnimNotify_PlayMontageNotify.cpp, строка 52 · function

```
UAnimNotify_PlayMontageNotifyWindow::UAnimNotify_PlayMontageNotifyWindow(const FObjectInitializer & ObjectInitializer)
```

AST · строки 52–56

```
53 Инициализирует — : Super(ObjectInitializer)
55 Записывает в bIsNativeBranchingPoint значение true
```

<a id="sym-1164496"></a>

## UAnimNotify_PlayMontageNotifyWindow::BranchingPointNotifyBegin

Source/Runtime/AnimGraphRuntime/Private/AnimNotify_PlayMontageNotify.cpp, строка 59 · function

```
void UAnimNotify_PlayMontageNotifyWindow::BranchingPointNotifyBegin(FBranchingPointNotifyPayload & BranchingPointPayload)
```

AST · строки 59–70

```
61 Вызывает Super::BranchingPointNotifyBegin(BranchingPointPayload)
63 Если (USkeletalMeshComponent* MeshComp = BranchingPointPayload.SkelMeshComponent)
65   Если (UAnimInstance* AnimInstance = MeshComp->GetAnimInstance())
67     Вызывает AnimInstance->OnPlayMontageNotifyBegin.Broadcast(NotifyName, BranchingPointPayload)
```

<a id="sym-1164497"></a>

## UAnimNotify_PlayMontageNotifyWindow::BranchingPointNotifyEnd

Source/Runtime/AnimGraphRuntime/Private/AnimNotify_PlayMontageNotify.cpp, строка 73 · function

```
void UAnimNotify_PlayMontageNotifyWindow::BranchingPointNotifyEnd(FBranchingPointNotifyPayload & BranchingPointPayload)
```

AST · строки 73–84

```
75 Вызывает Super::BranchingPointNotifyEnd(BranchingPointPayload)
77 Если (USkeletalMeshComponent* MeshComp = BranchingPointPayload.SkelMeshComponent)
79   Если (UAnimInstance* AnimInstance = MeshComp->GetAnimInstance())
81     Вызывает AnimInstance->OnPlayMontageNotifyEnd.Broadcast(NotifyName, BranchingPointPayload)
```

<a id="sym-1164498"></a>

## UAnimNotify_PlayMontageNotifyWindow::GetNotifyName_Implementation

Source/Runtime/AnimGraphRuntime/Private/AnimNotify_PlayMontageNotify.cpp, строка 86 · function

```
FString UAnimNotify_PlayMontageNotifyWindow::GetNotifyName_Implementation() const
```

Возвращает результат NotifyName.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 86–89

```
88 Возвращает NotifyName.ToString()
```

<a id="sym-1164499"></a>

## UAnimNotify_PlayMontageNotifyWindow::CanBePlaced

Source/Runtime/AnimGraphRuntime/Private/AnimNotify_PlayMontageNotify.cpp, строка 92 · function

```
bool UAnimNotify_PlayMontageNotifyWindow::CanBePlaced(UAnimSequenceBase * Animation) const
```

AST · строки 92–95

```
94 Возвращает (Animation && Animation->IsA(UAnimMontage::StaticClass()))
```

<a id="sym-1164500"></a>

## UAnimSequencerInstance::UAnimSequencerInstance

Source/Runtime/AnimGraphRuntime/Private/AnimSequencerInstance.cpp, строка 19 · function

```
UAnimSequencerInstance::UAnimSequencerInstance(const FObjectInitializer & ObjectInitializer)
```

AST · строки 19–23

```
20 Инициализирует — : Super(ObjectInitializer)
22 Записывает в bUseMultiThreadedAnimationUpdate значение false
```

<a id="sym-1164501"></a>

## UAnimSequencerInstance::CreateAnimInstanceProxy

Source/Runtime/AnimGraphRuntime/Private/AnimSequencerInstance.cpp, строка 25 · function

```
FAnimInstanceProxy * UAnimSequencerInstance::CreateAnimInstanceProxy()
```

AST · строки 25–28

```
27 Возвращает new FAnimSequencerInstanceProxy(this)
```

<a id="sym-1164502"></a>

## UAnimSequencerInstance::UpdateAnimTrack

Source/Runtime/AnimGraphRuntime/Private/AnimSequencerInstance.cpp, строка 30 · function

```
void UAnimSequencerInstance::UpdateAnimTrack(UAnimSequenceBase * InAnimSequence,int32 SequenceId,float InPosition,float Weight,bool bFireNotifies)
```

AST · строки 30–33

```
32 Вызывает GetProxyOnGameThread<FAnimSequencerInstanceProxy>().UpdateAnimTrack(InAnimSequence, SequenceId, InPosition, Weight, bFireNotifies)
```

<a id="sym-1164503"></a>

## UAnimSequencerInstance::UpdateAnimTrack

Source/Runtime/AnimGraphRuntime/Private/AnimSequencerInstance.cpp, строка 35 · function

```
void UAnimSequencerInstance::UpdateAnimTrack(UAnimSequenceBase * InAnimSequence,int32 SequenceId,float InFromPosition,float InToPosition,float Weight,bool bFireNotifies)
```

AST · строки 35–38

```
37 Вызывает GetProxyOnGameThread<FAnimSequencerInstanceProxy>().UpdateAnimTrack(InAnimSequence, SequenceId, InFromPosition, InToPosition, Weight, bFireNotifies)
```

<a id="sym-1164504"></a>

## UAnimSequencerInstance::UpdateAnimTrackWithRootMotion

Source/Runtime/AnimGraphRuntime/Private/AnimSequencerInstance.cpp, строка 40 · function

```
void UAnimSequencerInstance::UpdateAnimTrackWithRootMotion(const FAnimSequencerData & InAnimSequencerData)
```

AST · строки 40–43

```
42 Вызывает GetProxyOnGameThread<FAnimSequencerInstanceProxy>().UpdateAnimTrackWithRootMotion(InAnimSequencerData)
```

<a id="sym-1164505"></a>

## UAnimSequencerInstance::ConstructNodes

Source/Runtime/AnimGraphRuntime/Private/AnimSequencerInstance.cpp, строка 45 · function

```
void UAnimSequencerInstance::ConstructNodes()
```

AST · строки 45–48

```
47 Вызывает GetProxyOnGameThread<FAnimSequencerInstanceProxy>().ConstructNodes()
```

<a id="sym-1164506"></a>

## UAnimSequencerInstance::ResetNodes

Source/Runtime/AnimGraphRuntime/Private/AnimSequencerInstance.cpp, строка 50 · function

```
void UAnimSequencerInstance::ResetNodes()
```

AST · строки 50–53

```
52 Вызывает GetProxyOnGameThread<FAnimSequencerInstanceProxy>().ResetNodes()
```

<a id="sym-1164507"></a>

## UAnimSequencerInstance::ResetPose

Source/Runtime/AnimGraphRuntime/Private/AnimSequencerInstance.cpp, строка 55 · function

```
void UAnimSequencerInstance::ResetPose()
```

AST · строки 55–58

```
57 Вызывает GetProxyOnGameThread<FAnimSequencerInstanceProxy>().ResetPose()
```

<a id="sym-1164508"></a>

## UAnimSequencerInstance::SavePose

Source/Runtime/AnimGraphRuntime/Private/AnimSequencerInstance.cpp, строка 60 · function

```
void UAnimSequencerInstance::SavePose()
```

AST · строки 60–69

```
62 Если (USkeletalMeshComponent* SkeletalMeshComponent = GetSkelMeshComponent())
64   Если (SkeletalMeshComponent->GetSkeletalMeshAsset() && SkeletalMeshComponent->GetComponentSpaceTransforms().Num() > 0)
66     Вызывает SavePoseSnapshot(UAnimSequencerInstance::SequencerPoseName)
```

<a id="sym-1164509"></a>

## FAnimSequencerInstanceProxy::Initialize

Source/Runtime/AnimGraphRuntime/Private/AnimSequencerInstanceProxy.cpp, строка 9 · function

```
void FAnimSequencerInstanceProxy::Initialize(UAnimInstance * InAnimInstance)
```

AST · строки 9–27

```
11 Вызывает FAnimInstanceProxy::Initialize(InAnimInstance)
12 Вызывает ConstructNodes()
13 Записывает в FullBodyBlendNode.bAdditiveNode значение false
14 Записывает в FullBodyBlendNode.bNormalizeAlpha значение true
16 Записывает в AdditiveBlendNode.bAdditiveNode значение true
17 Записывает в AdditiveBlendNode.bNormalizeAlpha значение false
19 Вызывает FullBodyBlendNode.ResetPoses()
20 Вызывает AdditiveBlendNode.ResetPoses()
23 Записывает в SnapshotNode.SnapshotName значение UAnimSequencerInstance::SequencerPoseName
24 Вызывает ClearSequencePlayerAndMirrorMaps()
25 Вызывает UpdateCounter.Reset()
26 Вызывает RootMotionOverride.Reset()
```

<a id="sym-1164510"></a>

## FAnimSequencerInstanceProxy::Evaluate

Source/Runtime/AnimGraphRuntime/Private/AnimSequencerInstanceProxy.cpp, строка 29 · function

```
bool FAnimSequencerInstanceProxy::Evaluate(FPoseContext & Output)
```

AST · строки 29–71

```
31 Вызывает SequencerRootNode.Evaluate_AnyThread(Output)
32 Если (RootMotionOverride.IsSet())
34   Если (!RootMotionOverride.GetValue().bBlendFirstChildOfRoot)
36     Перебор — for (const FCompactPoseBoneIndex BoneIndex : Output.Pose.ForEachBoneIndex())
38       Если (BoneIndex.IsRootBone())
40         Записывает в Output.Pose[BoneIndex] значение RootMotionOverride.GetValue().RootMotion
41         Выходит из ближайшего цикла или switch — break;
45   Иначе
45     Если (RootMotionOverride.GetValue().ChildBoneIndex != INDEX_NONE)
47       Объявляет — FCompactPoseBoneIndex PoseIndex = Output.Pose.GetBoneContainer().GetCompactPoseIndexFromSkeletonIndex(RootMotionOverride.GetValue().ChildBoneIndex);
48       Если (PoseIndex.IsValid())
50         Записывает в Output.Pose[PoseIndex] значение RootMotionOverride.GetValue().RootMotion
55 Вызывает RootBoneTransform.Reset()
57 Если (SwapRootBone != ESwapRootBone::SwapRootBone_None)
59   Перебор — for (const FCompactPoseBoneIndex BoneIndex : Output.Pose.ForEachBoneIndex())
61     Если (BoneIndex.IsRootBone())
63       Записывает в RootBoneTransform значение Output.Pose[BoneIndex]
64       Записывает в Output.Pose[BoneIndex] значение FTransform::Identity
65       Выходит из ближайшего цикла или switch — break;
70 Возвращает true
```

<a id="sym-1164511"></a>

## FAnimSequencerInstanceProxy::PostEvaluate

Source/Runtime/AnimGraphRuntime/Private/AnimSequencerInstanceProxy.cpp, строка 73 · function

```
void FAnimSequencerInstanceProxy::PostEvaluate(UAnimInstance * InAnimInstance)
```

AST · строки 73–100

```
75 Если (GetSkelMeshComponent() && SwapRootBone != ESwapRootBone::SwapRootBone_None)
77   Если (RootBoneTransform.IsSet())
79     Объявляет — FTransform RelativeTransform = RootBoneTransform.GetValue();
81     Если (InitialTransform.IsSet())
83       Записывает в RelativeTransform значение RootBoneTransform.GetValue() * InitialTransform.GetValue()
86     Если (SwapRootBone == ESwapRootBone::SwapRootBone_Component)
88       Вызывает GetSkelMeshComponent()->SetRelativeLocationAndRotation(RelativeTransform.GetLocation(), RelativeTransform.GetRotation().Rotator())
90     Иначе
90       Если (SwapRootBone == ESwapRootBone::SwapRootBone_Actor)
92         Объявляет — AActor* Actor = GetSkelMeshComponent()->GetOwner();
93         Если (Actor && Actor->GetRootComponent())
95           Вызывает Actor->GetRootComponent()->SetRelativeLocationAndRotation(RelativeTransform.GetLocation(), RelativeTransform.GetRotation().Rotator())
```

<a id="sym-1164512"></a>

## FAnimSequencerInstanceProxy::UpdateAnimationNode

Source/Runtime/AnimGraphRuntime/Private/AnimSequencerInstanceProxy.cpp, строка 102 · function

```
void FAnimSequencerInstanceProxy::UpdateAnimationNode(const FAnimationUpdateContext & InContext)
```

AST · строки 102–107

```
104 Вызывает UpdateCounter.Increment()
106 Вызывает SequencerRootNode.Update_AnyThread(InContext)
```

<a id="sym-1164513"></a>

## FAnimSequencerInstanceProxy::ConstructNodes

Source/Runtime/AnimGraphRuntime/Private/AnimSequencerInstanceProxy.cpp, строка 109 · function

```
void FAnimSequencerInstanceProxy::ConstructNodes()
```

AST · строки 109–115

```
112 Вызывает SequencerRootNode.Base.SetLinkNode(&FullBodyBlendNode)
113 Вызывает SequencerRootNode.Additive.SetLinkNode(&AdditiveBlendNode)
```

<a id="sym-1164514"></a>

## FAnimSequencerInstanceProxy::AddReferencedObjects

Source/Runtime/AnimGraphRuntime/Private/AnimSequencerInstanceProxy.cpp, строка 117 · function

```
void FAnimSequencerInstanceProxy::AddReferencedObjects(UAnimInstance * InAnimInstance,FReferenceCollector & Collector)
```

AST · строки 117–134

```
119 Вызывает Super::AddReferencedObjects(InAnimInstance, Collector)
121 Перебор — for (const TPair<uint32, FSequencerPlayerBase*>& IndexPlayerPair : SequencerToPlayerMap)
123   Если (IndexPlayerPair.Value->IsOfType<FSequencerPlayerAnimSequence>())
125     Объявляет — FSequencerPlayerAnimSequence* SequencerPlayerAnimSequence = static_cast<FSequencerPlayerAnimSequence*>(IndexPlayerPair.Value);
126     Вызывает Collector.AddPropertyReferencesWithStructARO(FAnimNode_SequenceEvaluator_Standalone::StaticStruct(), &SequencerPlayerAnimSequence->PlayerNode)
130 Перебор — for (const TPair<uint32, FAnimNode_Mirror_Standalone*>& IndexMirrorPair : SequencerToMirrorMap)
132   Вызывает Collector.AddPropertyReferencesWithStructARO(FAnimNode_Mirror_Standalone::StaticStruct(), IndexMirrorPair.Value)
```

<a id="sym-1164515"></a>

## FAnimSequencerInstanceProxy::ClearSequencePlayerAndMirrorMaps

Source/Runtime/AnimGraphRuntime/Private/AnimSequencerInstanceProxy.cpp, строка 136 · function

```
void FAnimSequencerInstanceProxy::ClearSequencePlayerAndMirrorMaps()
```

AST · строки 136–151

```
138 Перебор — for (TPair<uint32, FSequencerPlayerBase*>& Iter : SequencerToPlayerMap)
140   Операция — delete Iter.Value
143 Вызывает SequencerToPlayerMap.Empty()
145 Перебор — for (TPair<uint32, FAnimNode_Mirror_Standalone*>& Iter : SequencerToMirrorMap)
147   Операция — delete Iter.Value
150 Вызывает SequencerToMirrorMap.Empty()
```

<a id="sym-1164516"></a>

## FAnimSequencerInstanceProxy::ResetPose

Source/Runtime/AnimGraphRuntime/Private/AnimSequencerInstanceProxy.cpp, строка 153 · function

```
void FAnimSequencerInstanceProxy::ResetPose()
```

Передаёт управление SequencerRootNode.Base.SetLinkNode с аргументами &SnapshotNode. Сам вызов записан как отдельная инструкция.

AST · строки 153–157

```
155 Вызывает SequencerRootNode.Base.SetLinkNode(&SnapshotNode)
```

<a id="sym-1164517"></a>

## FAnimSequencerInstanceProxy::ResetNodes

Source/Runtime/AnimGraphRuntime/Private/AnimSequencerInstanceProxy.cpp, строка 158 · function

```
void FAnimSequencerInstanceProxy::ResetNodes()
```

AST · строки 158–162

```
160 Вызывает FMemory::Memzero(FullBodyBlendNode.DesiredAlphas.GetData(), FullBodyBlendNode.DesiredAlphas.GetAllocatedSize())
161 Вызывает FMemory::Memzero(AdditiveBlendNode.DesiredAlphas.GetData(), AdditiveBlendNode.DesiredAlphas.GetAllocatedSize())
```

<a id="sym-1164518"></a>

## FAnimSequencerInstanceProxy::~FAnimSequencerInstanceProxy

Source/Runtime/AnimGraphRuntime/Private/AnimSequencerInstanceProxy.cpp, строка 164 · function

```
FAnimSequencerInstanceProxy::~FAnimSequencerInstanceProxy()
```

Передаёт управление ClearSequencePlayerAndMirrorMaps без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 164–167

```
166 Вызывает ClearSequencePlayerAndMirrorMaps()
```

<a id="sym-1164519"></a>

## FAnimSequencerInstanceProxy::InitAnimTrack

Source/Runtime/AnimGraphRuntime/Private/AnimSequencerInstanceProxy.cpp, строка 169 · function

```
void FAnimSequencerInstanceProxy::InitAnimTrack(UAnimSequenceBase * InAnimSequence,uint32 SequenceId)
```

AST · строки 169–224

```
171 Если (InAnimSequence != nullptr)
173   Объявляет — FSequencerPlayerAnimSequence* PlayerState = FindPlayer<FSequencerPlayerAnimSequence>(SequenceId);
174   Если (PlayerState == nullptr)
176     Объявляет — const bool bIsAdditive = InAnimSequence->IsValidAdditive();
177     Объявляет — FAnimNode_MultiWayBlend& BlendNode = (bIsAdditive) ? AdditiveBlendNode : FullBodyBlendNode;
181     Если (bIsAdditive && InAnimSequence->GetAdditiveAnimType() == AAT_RotationOffsetMeshSpace)
184       Вызывает UE_LOGF(LogAnimation, Warning, "ERROR: Animation [%ls] in Sequencer has Mesh Space additive animation.  No support on mesh space additive animation. ", *GetNameSafe(InAnimSequence))
187     Объявляет — const int32 PoseIndex = BlendNode.AddPose() - 1;
190     Объявляет — FSequencerPlayerAnimSequence* NewPlayerState = new FSequencerPlayerAnimSequence();
191     Записывает в NewPlayerState->PoseIndex значение PoseIndex
192     Записывает в NewPlayerState->bAdditive значение bIsAdditive
194     Вызывает SequencerToPlayerMap.Add(SequenceId, NewPlayerState)
197     Объявляет — FAnimNode_Mirror_Standalone* NewMirrorNode = new FAnimNode_Mirror_Standalone();
198     Вызывает NewMirrorNode->SetMirror(false)
199     Вызывает NewMirrorNode->SetSourceLinkNode(&NewPlayerState->PlayerNode)
200     Вызывает SequencerToMirrorMap.Add(SequenceId, NewMirrorNode)
203     Вызывает NewPlayerState->PlayerNode.SetTeleportToExplicitTime(false)
204     Вызывает BlendNode.Poses[PoseIndex].SetLinkNode(NewMirrorNode)
207     Записывает в PlayerState значение NewPlayerState
211   Вызывает PlayerState->PlayerNode.SetSequence(InAnimSequence)
212   Вызывает PlayerState->PlayerNode.SetExplicitTime(0.f)
215   Вызывает PlayerState->PlayerNode.Initialize_AnyThread(FAnimationInitializeContext(this))
217   Объявляет — FAnimNode_Mirror_Standalone* Mirror = SequencerToMirrorMap.FindRef(SequenceId);
218   Если (Mirror)
220     Вызывает Mirror->Initialize_AnyThread(FAnimationInitializeContext(this))
221     Вызывает Mirror->CacheBones_AnyThread(FAnimationCacheBonesContext(this))
```

<a id="sym-1164520"></a>

## FAnimSequencerInstanceProxy::UpdateAnimTrack

Source/Runtime/AnimGraphRuntime/Private/AnimSequencerInstanceProxy.cpp, строка 249 · function

```
void FAnimSequencerInstanceProxy::UpdateAnimTrack(UAnimSequenceBase * InAnimSequence,uint32 SequenceId,float InPosition,float Weight,bool bFireNotifies)
```

AST · строки 249–252

```
251 Вызывает UpdateAnimTrack(InAnimSequence, SequenceId, TOptional<FRootMotionOverride>(), TOptional<float>(), InPosition, Weight, bFireNotifies, nullptr)
```

<a id="sym-1164521"></a>

## FAnimSequencerInstanceProxy::UpdateAnimTrack

Source/Runtime/AnimGraphRuntime/Private/AnimSequencerInstanceProxy.cpp, строка 254 · function

```
void FAnimSequencerInstanceProxy::UpdateAnimTrack(UAnimSequenceBase * InAnimSequence,uint32 SequenceId,TOptional<float> InFromPosition,float InToPosition,float Weight,bool bFireNotifies)
```

AST · строки 254–257

```
256 Вызывает UpdateAnimTrack(InAnimSequence, SequenceId, TOptional<FRootMotionOverride>(), InFromPosition, InToPosition, Weight, bFireNotifies, nullptr)
```

<a id="sym-1164522"></a>

## FAnimSequencerInstanceProxy::UpdateAnimTrackWithRootMotion

Source/Runtime/AnimGraphRuntime/Private/AnimSequencerInstanceProxy.cpp, строка 259 · function

```
void FAnimSequencerInstanceProxy::UpdateAnimTrackWithRootMotion(const FAnimSequencerData & InAnimSequencerData)
```

AST · строки 259–264

```
261 Записывает в SwapRootBone значение InAnimSequencerData.SwapRootBone
262 Записывает в InitialTransform значение InAnimSequencerData.InitialTransform
263 Вызывает UpdateAnimTrack(InAnimSequencerData.AnimSequence, InAnimSequencerData.SequenceId, InAnimSequencerData.RootMotion, InAnimSequencerData.FromPosition, InAnimSequencerData.ToPosition, InAnimSequencerData.Weight, InAnimSequencerData.bFireNotifies, InAnimSequencerData.MirrorDataTable)
```

<a id="sym-1164523"></a>

## FAnimSequencerInstanceProxy::UpdateAnimTrack

Source/Runtime/AnimGraphRuntime/Private/AnimSequencerInstanceProxy.cpp, строка 266 · function

```
void FAnimSequencerInstanceProxy::UpdateAnimTrack(UAnimSequenceBase * InAnimSequence,uint32 SequenceId,const TOptional<FRootMotionOverride> & InRootMotionOverride,TOptional<float> InFromPosition,float InToPosition,float Weight,bool bFireNotifies,UMirrorDataTable * InMirrorDataTable)
```

AST · строки 266–308

```
268 Вызывает EnsureAnimTrack(InAnimSequence, SequenceId)
270 Объявляет — FSequencerPlayerAnimSequence* PlayerState = FindPlayer<FSequencerPlayerAnimSequence>(SequenceId);
272 Вызывает PlayerState->PlayerNode.SetExplicitTime(InToPosition)
273 Если (InFromPosition.IsSet())
278   Вызывает PlayerState->PlayerNode.SetExplicitPreviousTime(InFromPosition.GetValue())
279   Вызывает PlayerState->PlayerNode.SetReinitializationBehavior(ESequenceEvalReinit::NoReset)
282 Объявляет — FAnimNode_Mirror_Standalone* MirrorNode = SequencerToMirrorMap.FindRef(SequenceId);
283 Если (MirrorNode)
285   Вызывает MirrorNode->SetMirror(InMirrorDataTable != nullptr)
286   Объявляет — UMirrorDataTable* OldMirrorDataTable = MirrorNode->GetMirrorDataTable();
287   Вызывает MirrorNode->SetMirrorDataTable(InMirrorDataTable)
289   Если (InMirrorDataTable && OldMirrorDataTable != InMirrorDataTable)
291     Вызывает MirrorNode->CacheBones_AnyThread(FAnimationCacheBonesContext(this))
296 Вызывает PlayerState->PlayerNode.SetTeleportToExplicitTime(!bFireNotifies)
298 Объявляет — FAnimNode_MultiWayBlend& BlendNode = (PlayerState->bAdditive) ? AdditiveBlendNode : FullBodyBlendNode;
299 Записывает в BlendNode.DesiredAlphas[PlayerState->PoseIndex] значение Weight
303 Если (PlayerState->bAdditive)
305   Записывает в SequencerRootNode.Alpha значение BlendNode.GetTotalAlpha()
307 Записывает в RootMotionOverride значение InRootMotionOverride
```

<a id="sym-1164524"></a>

## FAnimSequencerInstanceProxy::EnsureAnimTrack

Source/Runtime/AnimGraphRuntime/Private/AnimSequencerInstanceProxy.cpp, строка 309 · function

```
void FAnimSequencerInstanceProxy::EnsureAnimTrack(UAnimSequenceBase * InAnimSequence,uint32 SequenceId)
```

AST · строки 309–320

```
311 Объявляет — FSequencerPlayerAnimSequence* PlayerState = FindPlayer<FSequencerPlayerAnimSequence>(SequenceId);
312 Если (!PlayerState)
314   Вызывает InitAnimTrack(InAnimSequence, SequenceId)
316 Иначе
316   Если (PlayerState->PlayerNode.GetSequence() != InAnimSequence)
318     Вызывает PlayerState->PlayerNode.SetSequence(InAnimSequence)
```

<a id="sym-1164525"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/AnimGraphRuntime/Private/AnimationStateMachineLibrary.cpp, строка 11 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogAnimationStateMachineLibrary,Verbose,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1164526"></a>

## UAnimationStateMachineLibrary::ConvertToAnimationStateResult

Source/Runtime/AnimGraphRuntime/Private/AnimationStateMachineLibrary.cpp, строка 13 · function

```
void UAnimationStateMachineLibrary::ConvertToAnimationStateResult(const FAnimNodeReference & Node,FAnimationStateResultReference & AnimationState,EAnimNodeReferenceConversionResult & Result)
```

AST · строки 13–16

```
15 Записывает в AnimationState значение FAnimNodeReference::ConvertToType<FAnimationStateResultReference>(Node, Result)
```

<a id="sym-1164527"></a>

## UAnimationStateMachineLibrary::ConvertToAnimationStateMachine

Source/Runtime/AnimGraphRuntime/Private/AnimationStateMachineLibrary.cpp, строка 18 · function

```
void UAnimationStateMachineLibrary::ConvertToAnimationStateMachine(const FAnimNodeReference & Node,FAnimationStateMachineReference & AnimationStateMachine,EAnimNodeReferenceConversionResult & Result)
```

AST · строки 18–21

```
20 Записывает в AnimationStateMachine значение FAnimNodeReference::ConvertToType<FAnimationStateMachineReference>(Node, Result)
```

<a id="sym-1164528"></a>

## UAnimationStateMachineLibrary::IsStateBlendingIn

Source/Runtime/AnimGraphRuntime/Private/AnimationStateMachineLibrary.cpp, строка 23 · function

```
bool UAnimationStateMachineLibrary::IsStateBlendingIn(const FAnimUpdateContext & UpdateContext,const FAnimationStateResultReference & Node)
```

AST · строки 23–54

```
25 Объявляет — bool bResult = false;
27 Вызывает Node.CallAnimNodeFunction<FAnimNode_StateResult>( TEXT("IsStateBlendingIn"), [&UpdateContext, &bResult](FAnimNode_StateResult& StateResultNode) { if (const FAnimationUpdateContext* AnimationUpdateContext = UpdateContext.GetContext()) { IAnimClassInterface* AnimBlueprintClass = AnimationUpdateContext->GetAnimClass(); // Previous node to an FAnimNode_StateResult is always its owning FAnimNode_StateMachine const int32 MachineIndex = AnimBlueprintClass->GetAnimNodeProperties().Num() - 1 - AnimationUpdateContext->GetPreviousNodeId(); const int32 StateIndex = StateResultNode.GetStateIndex(); const FAnimInstanceProxy* AnimInstanceProxy = AnimationUpdateContext->AnimInstanceProxy; if (const FAnimNode_StateMachine* MachineInstance = AnimInstanceProxy->GetStateMachineInstance(MachineIndex)) { const int32 CurrentStateIndex = MachineInstance->GetCurrentState(); const float StateWeight = AnimInstanceProxy->GetRecordedStateWeight(MachineInstance->StateMachineIndexInClass, StateIndex); if ((StateWeight < 1.0f) && (CurrentStateIndex == StateIndex)) { bResult = true; } } } })
53 Возвращает bResult
```

<a id="sym-1164529"></a>

## UAnimationStateMachineLibrary::IsStateBlendingIn::__anone4e6a7a80102

Source/Runtime/AnimGraphRuntime/Private/AnimationStateMachineLibrary.cpp, строка 30 · function

```
UAnimationStateMachineLibrary::IsStateBlendingIn::__anone4e6a7a80102(FAnimNode_StateResult& StateResultNode)
```

Лямбда AST · строки 30–51

```
29 Захват лямбды — [&UpdateContext, &bResult]
31 Если (const FAnimationUpdateContext* AnimationUpdateContext = UpdateContext.GetContext())
33   Объявляет — IAnimClassInterface* AnimBlueprintClass = AnimationUpdateContext->GetAnimClass();
36   Объявляет — const int32 MachineIndex = AnimBlueprintClass->GetAnimNodeProperties().Num() - 1 - AnimationUpdateContext->GetPreviousNodeId();
37   Объявляет — const int32 StateIndex = StateResultNode.GetStateIndex();
39   Объявляет — const FAnimInstanceProxy* AnimInstanceProxy = AnimationUpdateContext->AnimInstanceProxy;
40   Если (const FAnimNode_StateMachine* MachineInstance = AnimInstanceProxy->GetStateMachineInstance(MachineIndex))
42     Объявляет — const int32 CurrentStateIndex = MachineInstance->GetCurrentState();
44     Объявляет — const float StateWeight = AnimInstanceProxy->GetRecordedStateWeight(MachineInstance->StateMachineIndexInClass, StateIndex);
45     Если ((StateWeight < 1.0f) && (CurrentStateIndex == StateIndex))
47       Записывает в bResult значение true
```

<a id="sym-1164530"></a>

## UAnimationStateMachineLibrary::IsStateBlendingOut

Source/Runtime/AnimGraphRuntime/Private/AnimationStateMachineLibrary.cpp, строка 56 · function

```
bool UAnimationStateMachineLibrary::IsStateBlendingOut(const FAnimUpdateContext & UpdateContext,const FAnimationStateResultReference & Node)
```

AST · строки 56–87

```
58 Объявляет — bool bResult = false;
60 Вызывает Node.CallAnimNodeFunction<FAnimNode_StateResult>( TEXT("IsStateBlendingOut"), [&UpdateContext, &bResult](FAnimNode_StateResult& StateResultNode) { if (const FAnimationUpdateContext* AnimationUpdateContext = UpdateContext.GetContext()) { IAnimClassInterface* AnimBlueprintClass = AnimationUpdateContext->GetAnimClass(); // Previous node to an FAnimNode_StateResult is always its owning FAnimNode_StateMachine const int32 MachineIndex = AnimBlueprintClass->GetAnimNodeProperties().Num() - 1 - AnimationUpdateContext->GetPreviousNodeId(); const int32 StateIndex = StateResultNode.GetStateIndex(); const FAnimInstanceProxy* AnimInstanceProxy = AnimationUpdateContext->AnimInstanceProxy; if (const FAnimNode_StateMachine* MachineInstance = AnimInstanceProxy->GetStateMachineInstance(MachineIndex)) { const int32 CurrentStateIndex = MachineInstance->GetCurrentState(); const float StateWeight = AnimInstanceProxy->GetRecordedStateWeight(MachineInstance->StateMachineIndexInClass, StateIndex); if ((StateWeight > 0.0f) && (CurrentStateIndex != StateIndex)) { bResult = true; } } } })
86 Возвращает bResult
```

<a id="sym-1164531"></a>

## UAnimationStateMachineLibrary::IsStateBlendingOut::__anone4e6a7a80202

Source/Runtime/AnimGraphRuntime/Private/AnimationStateMachineLibrary.cpp, строка 63 · function

```
UAnimationStateMachineLibrary::IsStateBlendingOut::__anone4e6a7a80202(FAnimNode_StateResult& StateResultNode)
```

Лямбда AST · строки 63–84

```
62 Захват лямбды — [&UpdateContext, &bResult]
64 Если (const FAnimationUpdateContext* AnimationUpdateContext = UpdateContext.GetContext())
66   Объявляет — IAnimClassInterface* AnimBlueprintClass = AnimationUpdateContext->GetAnimClass();
69   Объявляет — const int32 MachineIndex = AnimBlueprintClass->GetAnimNodeProperties().Num() - 1 - AnimationUpdateContext->GetPreviousNodeId();
70   Объявляет — const int32 StateIndex = StateResultNode.GetStateIndex();
72   Объявляет — const FAnimInstanceProxy* AnimInstanceProxy = AnimationUpdateContext->AnimInstanceProxy;
73   Если (const FAnimNode_StateMachine* MachineInstance = AnimInstanceProxy->GetStateMachineInstance(MachineIndex))
75     Объявляет — const int32 CurrentStateIndex = MachineInstance->GetCurrentState();
77     Объявляет — const float StateWeight = AnimInstanceProxy->GetRecordedStateWeight(MachineInstance->StateMachineIndexInClass, StateIndex);
78     Если ((StateWeight > 0.0f) && (CurrentStateIndex != StateIndex))
80       Записывает в bResult значение true
```

<a id="sym-1164532"></a>

## UAnimationStateMachineLibrary::SetState

Source/Runtime/AnimGraphRuntime/Private/AnimationStateMachineLibrary.cpp, строка 89 · function

```
void UAnimationStateMachineLibrary::SetState(const FAnimUpdateContext & UpdateContext,const FAnimationStateMachineReference & Node,FName TargetState,float Duration,TEnumAsByte<ETransitionLogicType::Type> BlendType,UBlendProfile * BlendProfile,EAlphaBlendOption AlphaBlendOption,UCurveFloat * CustomBlendCurve)
```

AST · строки 89–116

```
92 Вызывает Node.CallAnimNodeFunction<FAnimNode_StateMachine>( TEXT("SetState"), [&UpdateContext, TargetState, Duration, BlendType, BlendProfile, AlphaBlendOption, CustomBlendCurve](FAnimNode_StateMachine& StateMachineNode) { if (const FAnimationUpdateContext* AnimationUpdateContext = UpdateContext.GetContext()) { const int32 CurrentStateIndex = StateMachineNode.GetCurrentState(); const int32 TargetStateIndex = StateMachineNode.GetStateIndex(TargetState); if(CurrentStateIndex != INDEX_NONE && TargetStateIndex != INDEX_NONE) { FAnimationTransitionBetweenStates TransitionInfo; TransitionInfo.PreviousState = CurrentStateIndex; TransitionInfo.NextState = TargetStateIndex; TransitionInfo.CrossfadeDuration = Duration; TransitionInfo.BlendMode = AlphaBlendOption; TransitionInfo.CustomCurve = CustomBlendCurve; TransitionInfo.BlendProfile = BlendProfile; TransitionInfo.LogicType = BlendType; StateMachineNode.TransitionToState(*AnimationUpdateContext, TransitionInfo); } } })
```

<a id="sym-1164533"></a>

## UAnimationStateMachineLibrary::SetState::__anone4e6a7a80302

Source/Runtime/AnimGraphRuntime/Private/AnimationStateMachineLibrary.cpp, строка 95 · function

```
UAnimationStateMachineLibrary::SetState::__anone4e6a7a80302(FAnimNode_StateMachine& StateMachineNode)
```

Лямбда AST · строки 95–115

```
94 Захват лямбды — [&UpdateContext, TargetState, Duration, BlendType, BlendProfile, AlphaBlendOption, CustomBlendCurve]
96 Если (const FAnimationUpdateContext* AnimationUpdateContext = UpdateContext.GetContext())
98   Объявляет — const int32 CurrentStateIndex = StateMachineNode.GetCurrentState();
99   Объявляет — const int32 TargetStateIndex = StateMachineNode.GetStateIndex(TargetState);
101   Если (CurrentStateIndex != INDEX_NONE && TargetStateIndex != INDEX_NONE)
103     Объявляет — FAnimationTransitionBetweenStates TransitionInfo;
104     Записывает в TransitionInfo.PreviousState значение CurrentStateIndex
105     Записывает в TransitionInfo.NextState значение TargetStateIndex
106     Записывает в TransitionInfo.CrossfadeDuration значение Duration
107     Записывает в TransitionInfo.BlendMode значение AlphaBlendOption
108     Записывает в TransitionInfo.CustomCurve значение CustomBlendCurve
109     Записывает в TransitionInfo.BlendProfile значение BlendProfile
110     Записывает в TransitionInfo.LogicType значение BlendType
112     Вызывает StateMachineNode.TransitionToState(*AnimationUpdateContext, TransitionInfo)
```

<a id="sym-1164534"></a>

## UAnimationStateMachineLibrary::GetState

Source/Runtime/AnimGraphRuntime/Private/AnimationStateMachineLibrary.cpp, строка 118 · function

```
FName UAnimationStateMachineLibrary::GetState(const FAnimUpdateContext & UpdateContext,const FAnimationStateMachineReference & Node)
```

AST · строки 118–133

```
120 Объявляет — FName OutName = NAME_None;
121 Вызывает Node.CallAnimNodeFunction<FAnimNode_StateMachine>( TEXT("GetState"), [&UpdateContext, &OutName](FAnimNode_StateMachine& StateMachineNode) { if (const FAnimationUpdateContext* AnimationUpdateContext = UpdateContext.GetContext()) { const int32 CurrentStateIndex = StateMachineNode.GetCurrentState(); OutName = StateMachineNode.GetStateInfo(CurrentStateIndex).StateName; } })
132 Возвращает OutName
```

<a id="sym-1164535"></a>

## UAnimationStateMachineLibrary::GetState::__anone4e6a7a80402

Source/Runtime/AnimGraphRuntime/Private/AnimationStateMachineLibrary.cpp, строка 124 · function

```
UAnimationStateMachineLibrary::GetState::__anone4e6a7a80402(FAnimNode_StateMachine& StateMachineNode)
```

Лямбда AST · строки 124–130

```
123 Захват лямбды — [&UpdateContext, &OutName]
125 Если (const FAnimationUpdateContext* AnimationUpdateContext = UpdateContext.GetContext())
127   Объявляет — const int32 CurrentStateIndex = StateMachineNode.GetCurrentState();
128   Записывает в OutName значение StateMachineNode.GetStateInfo(CurrentStateIndex).StateName
```

<a id="sym-1164536"></a>

## UAnimationStateMachineLibrary::GetRelevantAnimTimeRemaining

Source/Runtime/AnimGraphRuntime/Private/AnimationStateMachineLibrary.cpp, строка 135 · function

```
float UAnimationStateMachineLibrary::GetRelevantAnimTimeRemaining(const FAnimUpdateContext & UpdateContext,const FAnimationStateResultReference & Node)
```

AST · строки 135–160

```
137 Объявляет — float Result = MAX_flt;
139 Вызывает Node.CallAnimNodeFunction<FAnimNode_StateResult>( TEXT("IsStateBlendingOut"), [&UpdateContext, &Result](FAnimNode_StateResult& StateResultNode) { if (const FAnimationUpdateContext* AnimationUpdateContext = UpdateContext.GetContext()) { IAnimClassInterface* AnimBlueprintClass = AnimationUpdateContext->GetAnimClass(); // Previous node to an FAnimNode_StateResult is always its owning FAnimNode_StateMachine const int32 MachineIndex = AnimBlueprintClass->GetAnimNodeProperties().Num() - 1 - AnimationUpdateContext->GetPreviousNodeId(); const int32 StateIndex = StateResultNode.GetStateIndex(); const FAnimInstanceProxy* AnimInstanceProxy = AnimationUpdateContext->AnimInstanceProxy; if (const FAnimNode_StateMachine* MachineInstance = AnimInstanceProxy->GetStateMachineInstance(MachineIndex)) { Result = MachineInstance->GetRelevantAnimTimeRemaining(AnimInstanceProxy, StateIndex); } } })
159 Возвращает Result
```

<a id="sym-1164537"></a>

## UAnimationStateMachineLibrary::GetRelevantAnimTimeRemaining::__anone4e6a7a80502

Source/Runtime/AnimGraphRuntime/Private/AnimationStateMachineLibrary.cpp, строка 142 · function

```
UAnimationStateMachineLibrary::GetRelevantAnimTimeRemaining::__anone4e6a7a80502(FAnimNode_StateResult& StateResultNode)
```

Лямбда AST · строки 142–157

```
141 Захват лямбды — [&UpdateContext, &Result]
143 Если (const FAnimationUpdateContext* AnimationUpdateContext = UpdateContext.GetContext())
145   Объявляет — IAnimClassInterface* AnimBlueprintClass = AnimationUpdateContext->GetAnimClass();
148   Объявляет — const int32 MachineIndex = AnimBlueprintClass->GetAnimNodeProperties().Num() - 1 - AnimationUpdateContext->GetPreviousNodeId();
149   Объявляет — const int32 StateIndex = StateResultNode.GetStateIndex();
151   Объявляет — const FAnimInstanceProxy* AnimInstanceProxy = AnimationUpdateContext->AnimInstanceProxy;
152   Если (const FAnimNode_StateMachine* MachineInstance = AnimInstanceProxy->GetStateMachineInstance(MachineIndex))
154     Записывает в Result значение MachineInstance->GetRelevantAnimTimeRemaining(AnimInstanceProxy, StateIndex)
```

<a id="sym-1164538"></a>

## UAnimationStateMachineLibrary::GetRelevantAnimTimeRemainingFraction

Source/Runtime/AnimGraphRuntime/Private/AnimationStateMachineLibrary.cpp, строка 162 · function

```
float UAnimationStateMachineLibrary::GetRelevantAnimTimeRemainingFraction(const FAnimUpdateContext & UpdateContext,const FAnimationStateResultReference & Node)
```

AST · строки 162–187

```
164 Объявляет — float Result = 1.f;
166 Вызывает Node.CallAnimNodeFunction<FAnimNode_StateResult>( TEXT("IsStateBlendingOut"), [&UpdateContext, &Result](FAnimNode_StateResult& StateResultNode) { if (const FAnimationUpdateContext* AnimationUpdateContext = UpdateContext.GetContext()) { IAnimClassInterface* AnimBlueprintClass = AnimationUpdateContext->GetAnimClass(); // Previous node to an FAnimNode_StateResult is always its owning FAnimNode_StateMachine const int32 MachineIndex = AnimBlueprintClass->GetAnimNodeProperties().Num() - 1 - AnimationUpdateContext->GetPreviousNodeId(); const int32 StateIndex = StateResultNode.GetStateIndex(); const FAnimInstanceProxy* AnimInstanceProxy = AnimationUpdateContext->AnimInstanceProxy; if (const FAnimNode_StateMachine* MachineInstance = AnimInstanceProxy->GetStateMachineInstance(MachineIndex)) { Result = MachineInstance->GetRelevantAnimTimeRemainingFraction(AnimInstanceProxy, StateIndex); } } })
186 Возвращает Result
```

<a id="sym-1164539"></a>

## UAnimationStateMachineLibrary::GetRelevantAnimTimeRemainingFraction::__anone4e6a7a80602

Source/Runtime/AnimGraphRuntime/Private/AnimationStateMachineLibrary.cpp, строка 169 · function

```
UAnimationStateMachineLibrary::GetRelevantAnimTimeRemainingFraction::__anone4e6a7a80602(FAnimNode_StateResult& StateResultNode)
```

Лямбда AST · строки 169–184

```
168 Захват лямбды — [&UpdateContext, &Result]
170 Если (const FAnimationUpdateContext* AnimationUpdateContext = UpdateContext.GetContext())
172   Объявляет — IAnimClassInterface* AnimBlueprintClass = AnimationUpdateContext->GetAnimClass();
175   Объявляет — const int32 MachineIndex = AnimBlueprintClass->GetAnimNodeProperties().Num() - 1 - AnimationUpdateContext->GetPreviousNodeId();
176   Объявляет — const int32 StateIndex = StateResultNode.GetStateIndex();
178   Объявляет — const FAnimInstanceProxy* AnimInstanceProxy = AnimationUpdateContext->AnimInstanceProxy;
179   Если (const FAnimNode_StateMachine* MachineInstance = AnimInstanceProxy->GetStateMachineInstance(MachineIndex))
181     Записывает в Result значение MachineInstance->GetRelevantAnimTimeRemainingFraction(AnimInstanceProxy, StateIndex)
```

<a id="sym-1164540"></a>

## UBlendListBaseLibrary::ConvertToBlendListBase

Source/Runtime/AnimGraphRuntime/Private/BlendListBaseLibrary.cpp, строка 9 · function

```
FBlendListBaseReference UBlendListBaseLibrary::ConvertToBlendListBase(const FAnimNodeReference & Node,EAnimNodeReferenceConversionResult & Result)
```

AST · строки 9–13

```
12 Возвращает FAnimNodeReference::ConvertToType<FBlendListBaseReference>(Node, Result)
```

<a id="sym-1164541"></a>

## UBlendListBaseLibrary::ResetNode

Source/Runtime/AnimGraphRuntime/Private/BlendListBaseLibrary.cpp, строка 15 · function

```
void UBlendListBaseLibrary::ResetNode(const FBlendListBaseReference & BlendListBase)
```

AST · строки 15–25

```
17 Объявляет — bool bResult = false;
19 Вызывает BlendListBase.CallAnimNodeFunction<FAnimNode_BlendListBase>( TEXT("ResetNode"), [](FAnimNode_BlendListBase& InBlendListBase) { InBlendListBase.Initialize(); })
```

<a id="sym-1164542"></a>

## UBlendListBaseLibrary::ResetNode::__anonf519dcce0102

Source/Runtime/AnimGraphRuntime/Private/BlendListBaseLibrary.cpp, строка 22 · function

```
UBlendListBaseLibrary::ResetNode::__anonf519dcce0102(FAnimNode_BlendListBase& InBlendListBase)
```

Лямбда AST · строки 22–24

```
21 Захват лямбды — []
23 Вызывает InBlendListBase.Initialize()
```

<a id="sym-1164543"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/AnimGraphRuntime/Private/BlendSpaceLibrary.cpp, строка 9 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogBlendSpaceLibrary,Verbose,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1164544"></a>

## UBlendSpaceLibrary::ConvertToBlendSpace

Source/Runtime/AnimGraphRuntime/Private/BlendSpaceLibrary.cpp, строка 11 · function

```
FBlendSpaceReference UBlendSpaceLibrary::ConvertToBlendSpace(const FAnimNodeReference & Node,EAnimNodeReferenceConversionResult & Result)
```

AST · строки 11–15

```
14 Возвращает FAnimNodeReference::ConvertToType<FBlendSpaceReference>(Node, Result)
```

<a id="sym-1164545"></a>

## UBlendSpaceLibrary::GetPosition

Source/Runtime/AnimGraphRuntime/Private/BlendSpaceLibrary.cpp, строка 17 · function

```
FVector UBlendSpaceLibrary::GetPosition(const FBlendSpaceReference & BlendSpace)
```

AST · строки 17–29

```
19 Объявляет — FVector Position = FVector::ZeroVector;
21 Вызывает BlendSpace.CallAnimNodeFunction<FAnimNode_BlendSpaceGraph>( TEXT("GetPosition"), [&Position](FAnimNode_BlendSpaceGraph& InBlendSpace) { Position = InBlendSpace.GetPosition(); })
28 Возвращает Position
```

<a id="sym-1164546"></a>

## UBlendSpaceLibrary::GetPosition::__anondb3dd7c30102

Source/Runtime/AnimGraphRuntime/Private/BlendSpaceLibrary.cpp, строка 24 · function

```
UBlendSpaceLibrary::GetPosition::__anondb3dd7c30102(FAnimNode_BlendSpaceGraph& InBlendSpace)
```

Лямбда AST · строки 24–26

```
23 Захват лямбды — [&Position]
25 Записывает в Position значение InBlendSpace.GetPosition()
```

<a id="sym-1164547"></a>

## UBlendSpaceLibrary::GetFilteredPosition

Source/Runtime/AnimGraphRuntime/Private/BlendSpaceLibrary.cpp, строка 31 · function

```
FVector UBlendSpaceLibrary::GetFilteredPosition(const FBlendSpaceReference & BlendSpace)
```

AST · строки 31–43

```
33 Объявляет — FVector FilteredPosition = FVector::ZeroVector;
35 Вызывает BlendSpace.CallAnimNodeFunction<FAnimNode_BlendSpaceGraph>( TEXT("GetFilteredPosition"), [&FilteredPosition](FAnimNode_BlendSpaceGraph& InBlendSpace) { FilteredPosition = InBlendSpace.GetFilteredPosition(); })
42 Возвращает FilteredPosition
```

<a id="sym-1164548"></a>

## UBlendSpaceLibrary::GetFilteredPosition::__anondb3dd7c30202

Source/Runtime/AnimGraphRuntime/Private/BlendSpaceLibrary.cpp, строка 38 · function

```
UBlendSpaceLibrary::GetFilteredPosition::__anondb3dd7c30202(FAnimNode_BlendSpaceGraph& InBlendSpace)
```

Лямбда AST · строки 38–40

```
37 Захват лямбды — [&FilteredPosition]
39 Записывает в FilteredPosition значение InBlendSpace.GetFilteredPosition()
```

<a id="sym-1164549"></a>

## UBlendSpaceLibrary::SnapToPosition

Source/Runtime/AnimGraphRuntime/Private/BlendSpaceLibrary.cpp, строка 45 · function

```
void UBlendSpaceLibrary::SnapToPosition(const FBlendSpaceReference & BlendSpace,FVector NewPosition)
```

AST · строки 45–55

```
49 Вызывает BlendSpace.CallAnimNodeFunction<FAnimNode_BlendSpaceGraph>( TEXT("SnapToPosition"), [&NewPosition](FAnimNode_BlendSpaceGraph& InBlendSpace) { InBlendSpace.SnapToPosition(NewPosition); })
```

<a id="sym-1164550"></a>

## UBlendSpaceLibrary::SnapToPosition::__anondb3dd7c30302

Source/Runtime/AnimGraphRuntime/Private/BlendSpaceLibrary.cpp, строка 52 · function

```
UBlendSpaceLibrary::SnapToPosition::__anondb3dd7c30302(FAnimNode_BlendSpaceGraph& InBlendSpace)
```

Лямбда AST · строки 52–54

```
51 Захват лямбды — [&NewPosition]
53 Вызывает InBlendSpace.SnapToPosition(NewPosition)
```

<a id="sym-1164551"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/AnimGraphRuntime/Private/BlendSpacePlayerLibrary.cpp, строка 11 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogBlendSpacePlayerLibrary,Verbose,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1164552"></a>

## UBlendSpacePlayerLibrary::ConvertToBlendSpacePlayer

Source/Runtime/AnimGraphRuntime/Private/BlendSpacePlayerLibrary.cpp, строка 13 · function

```
FBlendSpacePlayerReference UBlendSpacePlayerLibrary::ConvertToBlendSpacePlayer(const FAnimNodeReference & Node,EAnimNodeReferenceConversionResult & Result)
```

AST · строки 13–17

```
16 Возвращает FAnimNodeReference::ConvertToType<FBlendSpacePlayerReference>(Node, Result)
```

<a id="sym-1164553"></a>

## UBlendSpacePlayerLibrary::SetBlendSpace

Source/Runtime/AnimGraphRuntime/Private/BlendSpacePlayerLibrary.cpp, строка 19 · function

```
FBlendSpacePlayerReference UBlendSpacePlayerLibrary::SetBlendSpace(const FBlendSpacePlayerReference & BlendSpacePlayer,UBlendSpace * BlendSpace)
```

AST · строки 19–33

```
22 Вызывает BlendSpacePlayer.CallAnimNodeFunction<FAnimNode_BlendSpacePlayer>( TEXT("SetBlendSpace"), [BlendSpace](FAnimNode_BlendSpacePlayer& InBlendSpacePlayer) { if (!InBlendSpacePlayer.SetBlendSpace(BlendSpace)) { UE_LOGF(LogBlendSpacePlayerLibrary, Warning, "Could not set blendspace on blendspace player, value is not dynamic. Set it as Always Dynamic."); } })
32 Возвращает BlendSpacePlayer
```

<a id="sym-1164554"></a>

## UBlendSpacePlayerLibrary::SetBlendSpace::__anon7ab27d100102

Source/Runtime/AnimGraphRuntime/Private/BlendSpacePlayerLibrary.cpp, строка 25 · function

```
UBlendSpacePlayerLibrary::SetBlendSpace::__anon7ab27d100102(FAnimNode_BlendSpacePlayer& InBlendSpacePlayer)
```

Лямбда AST · строки 25–30

```
24 Захват лямбды — [BlendSpace]
26 Если (!InBlendSpacePlayer.SetBlendSpace(BlendSpace))
28   Вызывает UE_LOGF(LogBlendSpacePlayerLibrary, Warning, "Could not set blendspace on blendspace player, value is not dynamic. Set it as Always Dynamic.")
```

<a id="sym-1164555"></a>

## UBlendSpacePlayerLibrary::SetBlendSpaceWithInertialBlending

Source/Runtime/AnimGraphRuntime/Private/BlendSpacePlayerLibrary.cpp, строка 35 · function

```
FBlendSpacePlayerReference UBlendSpacePlayerLibrary::SetBlendSpaceWithInertialBlending(const FAnimUpdateContext & UpdateContext,const FBlendSpacePlayerReference & BlendSpacePlayer,UBlendSpace * BlendSpace,float BlendTime)
```

AST · строки 35–75

```
39 Вызывает BlendSpacePlayer.CallAnimNodeFunction<FAnimNode_BlendSpacePlayer>( TEXT("SetBlendSpaceWithInertialBlending"), [BlendSpace, &UpdateContext, BlendTime](FAnimNode_BlendSpacePlayer& InBlendSpacePlayer) { const UBlendSpace* CurrentBlendSpace = InBlendSpacePlayer.GetBlendSpace(); const bool bBlendSpaceChanged = (CurrentBlendSpace != BlendSpace); if (!InBlendSpacePlayer.SetBlendSpace(BlendSpace)) { UE_LOGF(LogBlendSpacePlayerLibrary, Warning, "Could not set blendspace on blendspace player, value is not dynamic. Set it as Always Dynamic."); } if (bBlendSpaceChanged && BlendTime > 0.0f) { if (const FAnimationUpdateContext* AnimationUpdateContext = UpdateContext.GetContext()) { if (UE::Anim::IInertializationRequester* InertializationRequester = AnimationUpdateContext->GetMessage<UE::Anim::IInertializationRequester>()) { FInertializationRequest Request; Request.Duration = BlendTime; #if ANIM_TRACE_ENABLED Request.NodeId = AnimationUpdateContext->GetCurrentNodeId(); Request.AnimInstance = AnimationUpdateContext->AnimInstanceProxy->GetAnimInstanceObject(); #endif InertializationRequester->RequestInertialization(Request); } } else { UE_LOGF(LogBlendSpacePlayerLibrary, Warning, "SetBlendSpaceWithIntertialBlending called with invalid context."); } } })
74 Возвращает BlendSpacePlayer
```

<a id="sym-1164556"></a>

## UBlendSpacePlayerLibrary::SetBlendSpaceWithInertialBlending::__anon7ab27d100202

Source/Runtime/AnimGraphRuntime/Private/BlendSpacePlayerLibrary.cpp, строка 42 · function

```
UBlendSpacePlayerLibrary::SetBlendSpaceWithInertialBlending::__anon7ab27d100202(FAnimNode_BlendSpacePlayer& InBlendSpacePlayer)
```

Лямбда AST · строки 42–72

```
41 Захват лямбды — [BlendSpace, &UpdateContext, BlendTime]
43 Объявляет — const UBlendSpace* CurrentBlendSpace = InBlendSpacePlayer.GetBlendSpace();
44 Объявляет — const bool bBlendSpaceChanged = (CurrentBlendSpace != BlendSpace);
46 Если (!InBlendSpacePlayer.SetBlendSpace(BlendSpace))
48   Вызывает UE_LOGF(LogBlendSpacePlayerLibrary, Warning, "Could not set blendspace on blendspace player, value is not dynamic. Set it as Always Dynamic.")
51 Если (bBlendSpaceChanged && BlendTime > 0.0f)
53   Если (const FAnimationUpdateContext* AnimationUpdateContext = UpdateContext.GetContext())
55     Если (UE::Anim::IInertializationRequester* InertializationRequester = AnimationUpdateContext->GetMessage<UE::Anim::IInertializationRequester>())
57       Объявляет — FInertializationRequest Request;
58       Записывает в Request.Duration значение BlendTime
59       Ветка препроцессора — #if ANIM_TRACE_ENABLED
60         Записывает в Request.NodeId значение AnimationUpdateContext->GetCurrentNodeId()
61         Записывает в Request.AnimInstance значение AnimationUpdateContext->AnimInstanceProxy->GetAnimInstanceObject()
64       Вызывает InertializationRequester->RequestInertialization(Request)
67   Иначе
69     Вызывает UE_LOGF(LogBlendSpacePlayerLibrary, Warning, "SetBlendSpaceWithIntertialBlending called with invalid context.")
```

<a id="sym-1164557"></a>

## UBlendSpacePlayerLibrary::SetResetPlayTimeWhenBlendSpaceChanges

Source/Runtime/AnimGraphRuntime/Private/BlendSpacePlayerLibrary.cpp, строка 77 · function

```
FBlendSpacePlayerReference UBlendSpacePlayerLibrary::SetResetPlayTimeWhenBlendSpaceChanges(const FBlendSpacePlayerReference & BlendSpacePlayer,bool bReset)
```

AST · строки 77–91

```
80 Вызывает BlendSpacePlayer.CallAnimNodeFunction<FAnimNode_BlendSpacePlayer>( TEXT("SetResetPlayTimeWhenBlendSpaceChanges"), [bReset](FAnimNode_BlendSpacePlayer& InBlendSpacePlayer) { if (!InBlendSpacePlayer.SetResetPlayTimeWhenBlendSpaceChanges(bReset)) { UE_LOGF(LogBlendSpacePlayerLibrary, Warning, "Could not set reset play time when blend space changes on blendspace player, value is not dynamic. Set it as Always Dynamic."); } })
90 Возвращает BlendSpacePlayer
```

<a id="sym-1164558"></a>

## UBlendSpacePlayerLibrary::SetResetPlayTimeWhenBlendSpaceChanges::__anon7ab27d100302

Source/Runtime/AnimGraphRuntime/Private/BlendSpacePlayerLibrary.cpp, строка 83 · function

```
UBlendSpacePlayerLibrary::SetResetPlayTimeWhenBlendSpaceChanges::__anon7ab27d100302(FAnimNode_BlendSpacePlayer& InBlendSpacePlayer)
```

Лямбда AST · строки 83–88

```
82 Захват лямбды — [bReset]
84 Если (!InBlendSpacePlayer.SetResetPlayTimeWhenBlendSpaceChanges(bReset))
86   Вызывает UE_LOGF(LogBlendSpacePlayerLibrary, Warning, "Could not set reset play time when blend space changes on blendspace player, value is not dynamic. Set it as Always Dynamic.")
```

<a id="sym-1164559"></a>

## UBlendSpacePlayerLibrary::SetPlayRate

Source/Runtime/AnimGraphRuntime/Private/BlendSpacePlayerLibrary.cpp, строка 94 · function

```
FBlendSpacePlayerReference UBlendSpacePlayerLibrary::SetPlayRate(const FBlendSpacePlayerReference & BlendSpacePlayer,float PlayRate)
```

AST · строки 94–108

```
97 Вызывает BlendSpacePlayer.CallAnimNodeFunction<FAnimNode_BlendSpacePlayer>( TEXT("SetPlayRate"), [PlayRate](FAnimNode_BlendSpacePlayer& InBlendSpacePlayer) { if (!InBlendSpacePlayer.SetPlayRate(PlayRate)) { UE_LOGF(LogBlendSpacePlayerLibrary, Warning, "Could not set play rate on blendspace player, value is not dynamic. Set it as Always Dynamic."); } })
107 Возвращает BlendSpacePlayer
```

<a id="sym-1164560"></a>

## UBlendSpacePlayerLibrary::SetPlayRate::__anon7ab27d100402

Source/Runtime/AnimGraphRuntime/Private/BlendSpacePlayerLibrary.cpp, строка 100 · function

```
UBlendSpacePlayerLibrary::SetPlayRate::__anon7ab27d100402(FAnimNode_BlendSpacePlayer& InBlendSpacePlayer)
```

Лямбда AST · строки 100–105

```
99 Захват лямбды — [PlayRate]
101 Если (!InBlendSpacePlayer.SetPlayRate(PlayRate))
103   Вызывает UE_LOGF(LogBlendSpacePlayerLibrary, Warning, "Could not set play rate on blendspace player, value is not dynamic. Set it as Always Dynamic.")
```

<a id="sym-1164561"></a>

## UBlendSpacePlayerLibrary::SetLoop

Source/Runtime/AnimGraphRuntime/Private/BlendSpacePlayerLibrary.cpp, строка 110 · function

```
FBlendSpacePlayerReference UBlendSpacePlayerLibrary::SetLoop(const FBlendSpacePlayerReference & BlendSpacePlayer,bool bLoop)
```

AST · строки 110–124

```
113 Вызывает BlendSpacePlayer.CallAnimNodeFunction<FAnimNode_BlendSpacePlayer>( TEXT("SetLoop"), [bLoop](FAnimNode_BlendSpacePlayer& InBlendSpacePlayer) { if (!InBlendSpacePlayer.SetLoop(bLoop)) { UE_LOGF(LogBlendSpacePlayerLibrary, Warning, "Could not set loop on blendspace player, value is not dynamic. Set it as Always Dynamic."); } })
123 Возвращает BlendSpacePlayer
```

<a id="sym-1164562"></a>

## UBlendSpacePlayerLibrary::SetLoop::__anon7ab27d100502

Source/Runtime/AnimGraphRuntime/Private/BlendSpacePlayerLibrary.cpp, строка 116 · function

```
UBlendSpacePlayerLibrary::SetLoop::__anon7ab27d100502(FAnimNode_BlendSpacePlayer& InBlendSpacePlayer)
```

Лямбда AST · строки 116–121

```
115 Захват лямбды — [bLoop]
117 Если (!InBlendSpacePlayer.SetLoop(bLoop))
119   Вызывает UE_LOGF(LogBlendSpacePlayerLibrary, Warning, "Could not set loop on blendspace player, value is not dynamic. Set it as Always Dynamic.")
```

<a id="sym-1164563"></a>

## UBlendSpacePlayerLibrary::GetBlendSpace

Source/Runtime/AnimGraphRuntime/Private/BlendSpacePlayerLibrary.cpp, строка 126 · function

```
UBlendSpace * UBlendSpacePlayerLibrary::GetBlendSpace(const FBlendSpacePlayerReference & BlendSpacePlayer)
```

AST · строки 126–136

```
128 Объявляет — UBlendSpace* BlendSpace = nullptr;
129 Вызывает BlendSpacePlayer.CallAnimNodeFunction<FAnimNode_BlendSpacePlayer>( TEXT("GetBlendSpace"), [&BlendSpace](FAnimNode_BlendSpacePlayer& InBlendSpacePlayer) { BlendSpace = InBlendSpacePlayer.GetBlendSpace(); })
135 Возвращает BlendSpace
```

<a id="sym-1164564"></a>

## UBlendSpacePlayerLibrary::GetBlendSpace::__anon7ab27d100602

Source/Runtime/AnimGraphRuntime/Private/BlendSpacePlayerLibrary.cpp, строка 132 · function

```
UBlendSpacePlayerLibrary::GetBlendSpace::__anon7ab27d100602(FAnimNode_BlendSpacePlayer& InBlendSpacePlayer)
```

Лямбда AST · строки 132–134

```
131 Захват лямбды — [&BlendSpace]
133 Записывает в BlendSpace значение InBlendSpacePlayer.GetBlendSpace()
```

<a id="sym-1164565"></a>

## UBlendSpacePlayerLibrary::GetPosition

Source/Runtime/AnimGraphRuntime/Private/BlendSpacePlayerLibrary.cpp, строка 138 · function

```
FVector UBlendSpacePlayerLibrary::GetPosition(const FBlendSpacePlayerReference & BlendSpacePlayer)
```

AST · строки 138–148

```
140 Объявляет — FVector Position = FVector::ZeroVector;
141 Вызывает BlendSpacePlayer.CallAnimNodeFunction<FAnimNode_BlendSpacePlayer>( TEXT("GetPosition"), [&Position](FAnimNode_BlendSpacePlayer& InBlendSpacePlayer) { Position = InBlendSpacePlayer.GetPosition(); })
147 Возвращает Position
```

<a id="sym-1164566"></a>

## UBlendSpacePlayerLibrary::GetPosition::__anon7ab27d100702

Source/Runtime/AnimGraphRuntime/Private/BlendSpacePlayerLibrary.cpp, строка 144 · function

```
UBlendSpacePlayerLibrary::GetPosition::__anon7ab27d100702(FAnimNode_BlendSpacePlayer& InBlendSpacePlayer)
```

Лямбда AST · строки 144–146

```
143 Захват лямбды — [&Position]
145 Записывает в Position значение InBlendSpacePlayer.GetPosition()
```

<a id="sym-1164567"></a>

## UBlendSpacePlayerLibrary::GetStartPosition

Source/Runtime/AnimGraphRuntime/Private/BlendSpacePlayerLibrary.cpp, строка 150 · function

```
float UBlendSpacePlayerLibrary::GetStartPosition(const FBlendSpacePlayerReference & BlendSpacePlayer)
```

AST · строки 150–160

```
152 Объявляет — float StartPosition = 0.f;
153 Вызывает BlendSpacePlayer.CallAnimNodeFunction<FAnimNode_BlendSpacePlayer>( TEXT("GetStartPosition"), [&StartPosition](FAnimNode_BlendSpacePlayer& InBlendSpacePlayer) { StartPosition = InBlendSpacePlayer.GetStartPosition(); })
159 Возвращает StartPosition
```

<a id="sym-1164568"></a>

## UBlendSpacePlayerLibrary::GetStartPosition::__anon7ab27d100802

Source/Runtime/AnimGraphRuntime/Private/BlendSpacePlayerLibrary.cpp, строка 156 · function

```
UBlendSpacePlayerLibrary::GetStartPosition::__anon7ab27d100802(FAnimNode_BlendSpacePlayer& InBlendSpacePlayer)
```

Лямбда AST · строки 156–158

```
155 Захват лямбды — [&StartPosition]
157 Записывает в StartPosition значение InBlendSpacePlayer.GetStartPosition()
```

<a id="sym-1164569"></a>

## UBlendSpacePlayerLibrary::GetPlayRate

Source/Runtime/AnimGraphRuntime/Private/BlendSpacePlayerLibrary.cpp, строка 162 · function

```
float UBlendSpacePlayerLibrary::GetPlayRate(const FBlendSpacePlayerReference & BlendSpacePlayer)
```

AST · строки 162–172

```
164 Объявляет — float PlayRate = 0.f;
165 Вызывает BlendSpacePlayer.CallAnimNodeFunction<FAnimNode_BlendSpacePlayer>( TEXT("GetPlayRate"), [&PlayRate](FAnimNode_BlendSpacePlayer& InBlendSpacePlayer) { PlayRate = InBlendSpacePlayer.GetPlayRate(); })
171 Возвращает PlayRate
```

<a id="sym-1164570"></a>

## UBlendSpacePlayerLibrary::GetPlayRate::__anon7ab27d100902

Source/Runtime/AnimGraphRuntime/Private/BlendSpacePlayerLibrary.cpp, строка 168 · function

```
UBlendSpacePlayerLibrary::GetPlayRate::__anon7ab27d100902(FAnimNode_BlendSpacePlayer& InBlendSpacePlayer)
```

Лямбда AST · строки 168–170

```
167 Захват лямбды — [&PlayRate]
169 Записывает в PlayRate значение InBlendSpacePlayer.GetPlayRate()
```

<a id="sym-1164571"></a>

## UBlendSpacePlayerLibrary::GetLoop

Source/Runtime/AnimGraphRuntime/Private/BlendSpacePlayerLibrary.cpp, строка 174 · function

```
bool UBlendSpacePlayerLibrary::GetLoop(const FBlendSpacePlayerReference & BlendSpacePlayer)
```

AST · строки 174–184

```
176 Объявляет — bool bLoop = false;
177 Вызывает BlendSpacePlayer.CallAnimNodeFunction<FAnimNode_BlendSpacePlayer>( TEXT("GetLoop"), [&bLoop](FAnimNode_BlendSpacePlayer& InBlendSpacePlayer) { bLoop = InBlendSpacePlayer.IsLooping(); })
183 Возвращает bLoop
```

<a id="sym-1164572"></a>

## UBlendSpacePlayerLibrary::GetLoop::__anon7ab27d100a02

Source/Runtime/AnimGraphRuntime/Private/BlendSpacePlayerLibrary.cpp, строка 180 · function

```
UBlendSpacePlayerLibrary::GetLoop::__anon7ab27d100a02(FAnimNode_BlendSpacePlayer& InBlendSpacePlayer)
```

Лямбда AST · строки 180–182

```
179 Захват лямбды — [&bLoop]
181 Записывает в bLoop значение InBlendSpacePlayer.IsLooping()
```

<a id="sym-1164573"></a>

## UBlendSpacePlayerLibrary::ShouldResetPlayTimeWhenBlendSpaceChanges

Source/Runtime/AnimGraphRuntime/Private/BlendSpacePlayerLibrary.cpp, строка 186 · function

```
bool UBlendSpacePlayerLibrary::ShouldResetPlayTimeWhenBlendSpaceChanges(const FBlendSpacePlayerReference & BlendSpacePlayer)
```

AST · строки 186–197

```
189 Объявляет — bool bResetPlayTimeWhenBlendSpaceChanges = false;
190 Вызывает BlendSpacePlayer.CallAnimNodeFunction<FAnimNode_BlendSpacePlayer>( TEXT("ShouldResetPlayTimeWhenBlendSpaceChanges"), [&bResetPlayTimeWhenBlendSpaceChanges](FAnimNode_BlendSpacePlayer& InBlendSpacePlayer) { bResetPlayTimeWhenBlendSpaceChanges = InBlendSpacePlayer.ShouldResetPlayTimeWhenBlendSpaceChanges(); })
196 Возвращает bResetPlayTimeWhenBlendSpaceChanges
```

<a id="sym-1164574"></a>

## UBlendSpacePlayerLibrary::ShouldResetPlayTimeWhenBlendSpaceChanges::__anon7ab27d100b02

Source/Runtime/AnimGraphRuntime/Private/BlendSpacePlayerLibrary.cpp, строка 193 · function

```
UBlendSpacePlayerLibrary::ShouldResetPlayTimeWhenBlendSpaceChanges::__anon7ab27d100b02(FAnimNode_BlendSpacePlayer& InBlendSpacePlayer)
```

Лямбда AST · строки 193–195

```
192 Захват лямбды — [&bResetPlayTimeWhenBlendSpaceChanges]
194 Записывает в bResetPlayTimeWhenBlendSpaceChanges значение InBlendSpacePlayer.ShouldResetPlayTimeWhenBlendSpaceChanges()
```

<a id="sym-1164575"></a>

## UBlendSpacePlayerLibrary::SnapToPosition

Source/Runtime/AnimGraphRuntime/Private/BlendSpacePlayerLibrary.cpp, строка 199 · function

```
void UBlendSpacePlayerLibrary::SnapToPosition(const FBlendSpacePlayerReference & BlendSpacePlayer,FVector NewPosition)
```

AST · строки 199–209

```
203 Вызывает BlendSpacePlayer.CallAnimNodeFunction<FAnimNode_BlendSpacePlayer>( TEXT("SnapToPosition"), [&NewPosition](FAnimNode_BlendSpacePlayer& InBlendSpacePlayer) { InBlendSpacePlayer.SnapToPosition(NewPosition); })
```

<a id="sym-1164576"></a>

## UBlendSpacePlayerLibrary::SnapToPosition::__anon7ab27d100c02

Source/Runtime/AnimGraphRuntime/Private/BlendSpacePlayerLibrary.cpp, строка 206 · function

```
UBlendSpacePlayerLibrary::SnapToPosition::__anon7ab27d100c02(FAnimNode_BlendSpacePlayer& InBlendSpacePlayer)
```

Лямбда AST · строки 206–208

```
205 Захват лямбды — [&NewPosition]
207 Вызывает InBlendSpacePlayer.SnapToPosition(NewPosition)
```

<a id="sym-1164577"></a>

## UBlendSpacePlayerLibrary::SetAccumulatedTime

Source/Runtime/AnimGraphRuntime/Private/BlendSpacePlayerLibrary.cpp, строка 211 · function

```
FBlendSpacePlayerReference UBlendSpacePlayerLibrary::SetAccumulatedTime(const FBlendSpacePlayerReference & BlendSpacePlayer,float Time)
```

AST · строки 211–221

```
213 Вызывает BlendSpacePlayer.CallAnimNodeFunction<FAnimNode_BlendSpacePlayer>( TEXT("SetAccumulatedTime"), [Time](FAnimNode_BlendSpacePlayer& InBlendSpacePlayer) { InBlendSpacePlayer.SetAccumulatedTime(Time); })
220 Возвращает BlendSpacePlayer
```

<a id="sym-1164578"></a>

## UBlendSpacePlayerLibrary::SetAccumulatedTime::__anon7ab27d100d02

Source/Runtime/AnimGraphRuntime/Private/BlendSpacePlayerLibrary.cpp, строка 216 · function

```
UBlendSpacePlayerLibrary::SetAccumulatedTime::__anon7ab27d100d02(FAnimNode_BlendSpacePlayer& InBlendSpacePlayer)
```

Лямбда AST · строки 216–218

```
215 Захват лямбды — [Time]
217 Вызывает InBlendSpacePlayer.SetAccumulatedTime(Time)
```

<a id="sym-1164579"></a>

## UBlendSpacePlayerLibrary::GetAccumulatedTime

Source/Runtime/AnimGraphRuntime/Private/BlendSpacePlayerLibrary.cpp, строка 223 · function

```
float UBlendSpacePlayerLibrary::GetAccumulatedTime(const FBlendSpacePlayerReference & BlendSpacePlayer)
```

AST · строки 223–234

```
225 Объявляет — float AccumulatedTime = 0.f;
226 Вызывает BlendSpacePlayer.CallAnimNodeFunction<FAnimNode_BlendSpacePlayer>( TEXT("GetAccumulatedTime"), [&AccumulatedTime](FAnimNode_BlendSpacePlayer& InBlendSpacePlayer) { AccumulatedTime = InBlendSpacePlayer.GetAccumulatedTime(); })
233 Возвращает AccumulatedTime
```

<a id="sym-1164580"></a>

## UBlendSpacePlayerLibrary::GetAccumulatedTime::__anon7ab27d100e02

Source/Runtime/AnimGraphRuntime/Private/BlendSpacePlayerLibrary.cpp, строка 229 · function

```
UBlendSpacePlayerLibrary::GetAccumulatedTime::__anon7ab27d100e02(FAnimNode_BlendSpacePlayer& InBlendSpacePlayer)
```

Лямбда AST · строки 229–231

```
228 Захват лямбды — [&AccumulatedTime]
230 Записывает в AccumulatedTime значение InBlendSpacePlayer.GetAccumulatedTime()
```

<a id="sym-1164581"></a>

## FAnimNode_RotationMultiplier::FAnimNode_RotationMultiplier

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNodeRotationMultiplier.cpp, строка 13 · function

```
FAnimNode_RotationMultiplier::FAnimNode_RotationMultiplier()
```

AST · строки 13–18

```
14 Инициализирует — : Multiplier(0.0f) , RotationAxisToRefer(BA_X) , bIsAdditive(false)
17 Пустое тело функции.
```

<a id="sym-1164582"></a>

## FAnimNode_RotationMultiplier::GatherDebugData

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNodeRotationMultiplier.cpp, строка 20 · function

```
void FAnimNode_RotationMultiplier::GatherDebugData(FNodeDebugData & DebugData)
```

AST с фрагментами · строки 20–31

```
22 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(GatherDebugData)
23 Объявляет — FString DebugLine = DebugData.GetNodeName(this);
25 Обновляет DebugLine операцией += с "("
26 Вызывает AddDebugNodeData(DebugLine)
27 Обновляет DebugLine операцией += с FString::Printf(TEXT(" Src: %s Dst: %s Multiplier: %.2f)"), *SourceBone.BoneName.ToString(), *TargetBone.BoneName.ToString(), Multiplier)
28 Вызывает DebugData.AddDebugItem(DebugLine)
30 Вызывает ComponentPose.GatherDebugData(DebugData)
```

<a id="sym-1164583"></a>

## GetAxisVector

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNodeRotationMultiplier.cpp, строка 33 · function

```
FVector GetAxisVector(const EBoneAxis Axis)
```

AST · строки 33–45

```
35 Выбор ветви — switch (Axis)
37   Ветка BA_X
38   Ветка default
39     Возвращает FVector(1.f,0.f,0.f)
40   Ветка BA_Y
41     Возвращает FVector(0.f,1.f,0.f)
42   Ветка BA_Z
43     Возвращает FVector(0.f,0.f,1.f)
```

<a id="sym-1164584"></a>

## FAnimNode_RotationMultiplier::ExtractAngle

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNodeRotationMultiplier.cpp, строка 47 · function

```
FQuat FAnimNode_RotationMultiplier::ExtractAngle(const FTransform & RefPoseTransform,const FTransform & LocalBoneTransform,const EBoneAxis Axis)
```

AST · строки 47–92

```
50 Объявляет — FTransform ReferenceBoneTransform = RefPoseTransform;
51 Вызывает ReferenceBoneTransform.SetTranslation(LocalBoneTransform.GetTranslation())
54 Объявляет — const FVector RotationAxis = GetAxisVector(Axis);
55 Объявляет — const FVector LocalRotationVector = LocalBoneTransform.GetRotation().RotateVector(RotationAxis);
56 Объявляет — const FVector ReferenceRotationVector = ReferenceBoneTransform.GetRotation().RotateVector(RotationAxis);
58 Объявляет — const FQuat LocalToRefQuat = FQuat::FindBetweenNormals(LocalRotationVector, ReferenceRotationVector);
59 Вызывает checkSlow( LocalToRefQuat.IsNormalized() )
64 Объявляет — const FQuat BoneQuatAligned = LocalToRefQuat* LocalBoneTransform.GetRotation();
65 Вызывает checkSlow( BoneQuatAligned.IsNormalized() )
68 Объявляет — const FQuat DeltaQuat = (ReferenceBoneTransform.GetRotation().Inverse()) * BoneQuatAligned;
69 Вызывает checkSlow( DeltaQuat.IsNormalized() )
71 Ветка препроцессора — #if 0 //DEBUG_TWISTBONECONTROLLER
72   Вызывает UE_LOGF(LogSkeletalControl, Log, "\t ExtractAngle, Bone: %ls", *SourceBone.BoneName.ToString())
74   Вызывает UE_LOGF(LogSkeletalControl, Log, "\t\t Bone Quat: %ls, Rot: %ls, AxisX: %ls", *LocalBoneTransform.GetRotation().ToString(), *LocalBoneTransform.GetRotation().Rotator().ToString(), *LocalRotationVector.ToString() )
75   Вызывает UE_LOGF(LogSkeletalControl, Log, "\t\t BoneRef Quat: %ls, Rot: %ls, AxisX: %ls", *ReferenceBoneTransform.GetRotation().ToString(), *ReferenceBoneTransform.GetRotation().Rotator().ToString(), *ReferenceRotationVector.ToString() )
76   Вызывает UE_LOGF(LogSkeletalControl, Log, "\t\t LocalToRefQuat Quat: %ls, Rot: %ls", *LocalToRefQuat.ToString(), *LocalToRefQuat.Rotator().ToString() )
78   Объявляет — const FVector BoneQuatAlignedX = LocalBoneTransform.GetRotation().RotateVector(RotationAxis);
79   Вызывает UE_LOGF(LogSkeletalControl, Log, "\t\t BoneQuatAligned Quat: %ls, Rot: %ls, AxisX: %ls", *BoneQuatAligned.ToString(), *BoneQuatAligned.Rotator().ToString(), *BoneQuatAlignedX.ToString() )
80   Вызывает UE_LOGF(LogSkeletalControl, Log, "\t\t DeltaQuat Quat: %ls, Rot: %ls", *DeltaQuat.ToString(), *DeltaQuat.Rotator().ToString() )
82   Объявляет — FTransform BoneAtomAligned(BoneQuatAligned, ReferenceBoneTransform.GetTranslation());
83   Объявляет — const FQuat DeltaQuatAligned = FQuat::FindBetween(BoneAtomAligned.GetScaledAxis( EAxis::X ), ReferenceBoneTransform.GetScaledAxis( EAxis::X ));
84   Вызывает UE_LOGF(LogSkeletalControl, Log, "\t\t DeltaQuatAligned Quat: %ls, Rot: %ls", *DeltaQuatAligned.ToString(), *DeltaQuatAligned.Rotator().ToString() )
85   Объявляет — FVector DeltaAxis;
86   Объявляет — float DeltaAngle;
87   Вызывает DeltaQuat.ToAxisAndAngle(DeltaAxis, DeltaAngle)
88   Вызывает UE_LOGF(LogSkeletalControl, Log, "\t\t DeltaAxis: %ls, DeltaAngle: %f", *DeltaAxis.ToString(), DeltaAngle )
91 Возвращает DeltaQuat
```

<a id="sym-1164585"></a>

## FAnimNode_RotationMultiplier::MultiplyQuatBasedOnSourceIndex

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNodeRotationMultiplier.cpp, строка 94 · function

```
FQuat FAnimNode_RotationMultiplier::MultiplyQuatBasedOnSourceIndex(const FTransform & RefPoseTransform,const FTransform & LocalBoneTransform,const EBoneAxis Axis,float InMultiplier,const FQuat & ReferenceQuat)
```

AST · строки 94–128

```
97 Объявляет — FQuat DeltaQuat = ExtractAngle(RefPoseTransform, LocalBoneTransform, Axis);
100 Объявляет — FVector RotationAxis;
101 Объявляет — float RotationAngle;
102 Вызывает DeltaQuat.ToAxisAndAngle(RotationAxis, RotationAngle)
104 Объявляет — const FVector DefaultAxis = GetAxisVector(Axis);
107 Если ( (RotationAxis | DefaultAxis) < 0.f )
109   Записывает в RotationAxis значение -RotationAxis
110   Записывает в RotationAngle значение -RotationAngle
114 Записывает в RotationAngle значение FMath::UnwindRadians(RotationAngle)
117 Объявляет — FQuat OutQuat = ReferenceQuat * FQuat(RotationAxis, RotationAngle* InMultiplier);
119 Вызывает OutQuat.Normalize()
121 Ветка препроцессора — #if 0 //DEBUG_TWISTBONECONTROLLER
122   Вызывает UE_LOGF(LogSkeletalControl, Log, "\t RefQuat: %ls, Rot: %ls", *ReferenceQuat.ToString(), *ReferenceQuat.Rotator().ToString() )
123   Вызывает UE_LOGF(LogSkeletalControl, Log, "\t NewQuat: %ls, Rot: %ls", *OutQuat.ToString(), *OutQuat.Rotator().ToString() )
124   Вызывает UE_LOGF(LogSkeletalControl, Log, "\t RollAxis: %ls, RollAngle: %f", *RotationAxis.ToString(), RotationAngle )
127 Возвращает OutQuat
```

<a id="sym-1164586"></a>

## FAnimNode_RotationMultiplier::EvaluateSkeletalControl_AnyThread

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNodeRotationMultiplier.cpp, строка 130 · function

```
void FAnimNode_RotationMultiplier::EvaluateSkeletalControl_AnyThread(FComponentSpacePoseContext & Output,TArray<FBoneTransform> & OutBoneTransforms)
```

AST с фрагментами · строки 130–173

```
132 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(EvaluateSkeletalControl_AnyThread)
133 Вызывает ANIM_MT_SCOPE_CYCLE_COUNTER_VERBOSE(RotationMultiplier, !IsInGameThread())
135 Вызывает check(OutBoneTransforms.Num() == 0)
137 Если ( Multiplier != 0.f )
140   Объявляет — const FBoneContainer& BoneContainer = Output.Pose.GetPose().GetBoneContainer();
141   Объявляет — const FCompactPoseBoneIndex TargetBoneIndex = TargetBone.GetCompactPoseIndex(BoneContainer);
142   Объявляет — const FCompactPoseBoneIndex SourceBoneIndex = SourceBone.GetCompactPoseIndex(BoneContainer);
144   Объявляет — const FQuat RefQuat = Output.Pose.GetPose().GetRefPose(TargetBoneIndex).GetRotation();
145   Объявляет — const FTransform& SourceRefPose = Output.Pose.GetPose().GetRefPose(SourceBoneIndex);
146   Объявляет — FQuat NewQuat = MultiplyQuatBasedOnSourceIndex(SourceRefPose, Output.Pose.GetLocalSpaceTransform(SourceBoneIndex), RotationAxisToRefer, Multiplier, RefQuat);
148   Объявляет — FTransform NewLocalTransform = Output.Pose.GetLocalSpaceTransform(TargetBoneIndex);
150   Если (bIsAdditive)
152     Записывает в NewQuat значение NewLocalTransform.GetRotation() * NewQuat
155   Вызывает NewLocalTransform.SetRotation(NewQuat)
157   Объявляет — const FCompactPoseBoneIndex ParentIndex = Output.Pose.GetPose().GetParentBoneIndex(TargetBoneIndex);
158   Если ( ParentIndex != INDEX_NONE )
160     Объявляет — const FTransform& ParentTM = Output.Pose.GetComponentSpaceTransform(ParentIndex);
161     Объявляет — FTransform NewTransform = NewLocalTransform * ParentTM;
162     Вызывает OutBoneTransforms.Add( FBoneTransform(TargetBoneIndex, NewTransform) )
164   Иначе
166     Вызывает OutBoneTransforms.Add( FBoneTransform(TargetBoneIndex, NewLocalTransform) )
170 Вызывает TRACE_ANIM_NODE_VALUE(Output, TEXT("Source Bone"), SourceBone.BoneName)
171 Вызывает TRACE_ANIM_NODE_VALUE(Output, TEXT("Target Bone"), TargetBone.BoneName)
172 Вызывает TRACE_ANIM_NODE_VALUE(Output, TEXT("Multiplier"), Multiplier)
```

<a id="sym-1164587"></a>

## FAnimNode_RotationMultiplier::IsValidToEvaluate

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNodeRotationMultiplier.cpp, строка 175 · function

```
bool FAnimNode_RotationMultiplier::IsValidToEvaluate(const USkeleton * Skeleton,const FBoneContainer & RequiredBones)
```

AST · строки 175–179

```
178 Возвращает (TargetBone.IsValidToEvaluate(RequiredBones) && (TargetBone==SourceBone || SourceBone.IsValidToEvaluate(RequiredBones)))
```

<a id="sym-1164588"></a>

## FAnimNode_RotationMultiplier::InitializeBoneReferences

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNodeRotationMultiplier.cpp, строка 181 · function

```
void FAnimNode_RotationMultiplier::InitializeBoneReferences(const FBoneContainer & RequiredBones)
```

AST с фрагментами · строки 181–186

```
183 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(InitializeBoneReferences)
184 Вызывает SourceBone.Initialize(RequiredBones)
185 Вызывает TargetBone.Initialize(RequiredBones)
```

<a id="sym-1164589"></a>

## DEFINE_STAT

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_AnimDynamics.cpp, строка 15 · prototype

```
DEFINE_STAT(STAT_AnimDynamicsOverall)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1164590"></a>

## DEFINE_STAT

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_AnimDynamics.cpp, строка 16 · prototype

```
DEFINE_STAT(STAT_AnimDynamicsWindData)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1164591"></a>

## DEFINE_STAT

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_AnimDynamics.cpp, строка 17 · prototype

```
DEFINE_STAT(STAT_AnimDynamicsBoneEval)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1164592"></a>

## DEFINE_STAT

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_AnimDynamics.cpp, строка 18 · prototype

```
DEFINE_STAT(STAT_AnimDynamicsSubSteps)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1164593"></a>

## FindChainBones

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_AnimDynamics.cpp, строка 50 · function

```
void FindChainBones(const FName BeginBoneName,const FName EndBoneName,TFunctionRef<FName (const FName)> GetParentBoneName,TArray<FName> & OutChainBoneNames)
```

AST · строки 50–76

```
52 Вызывает OutChainBoneNames.Add(BeginBoneName)
54 Если (!EndBoneName.IsNone())
56   Объявляет — const uint32 OutputStartIndex = OutChainBoneNames.Num();
62   Объявляет — FName ParentBoneName = EndBoneName;
63   Цикл — for (; !ParentBoneName.IsNone() && (ParentBoneName != BeginBoneName); ParentBoneName = GetParentBoneName(ParentBoneName))
65     Вызывает OutChainBoneNames.Insert(ParentBoneName, OutputStartIndex)
68   Если (ParentBoneName != BeginBoneName)
70     Вызывает UE_LOGF(LogAnimation, Error, "AnimDynamics: Attempted to find bone chain starting at %ls and ending at %ls but failed.", *BeginBoneName.ToString(), *EndBoneName.ToString())
73     Вызывает OutChainBoneNames.RemoveAt(OutputStartIndex, OutChainBoneNames.Num() - OutputStartIndex)
```

<a id="sym-1164594"></a>

## FAnimNode_AnimDynamics::DrawBodies

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_AnimDynamics.cpp, строка 85 · function

```
void FAnimNode_AnimDynamics::DrawBodies(FComponentSpacePoseContext & InContext,const TArray<FAnimPhysRigidBody * > & InBodies)
```

AST · строки 85–179

```
87 Если (CVarShowDebug.GetValueOnAnyThread() == 0)
89   Завершает вызов без значения
92 Объявляет — auto ToWorldV = [this](FComponentSpacePoseContext& InPoseContext, const FVector& SimLocation) { FVector OutLoc = GetComponentSpaceTransformFromSimSpace(SimulationSpace, InPoseContext, FTransform(SimLocation)).GetTranslation(); OutLoc = InPoseContext.AnimInstanceProxy->GetComponentTransform().TransformPosition(SimLocation); return OutLoc; };
99 Объявляет — FAnimInstanceProxy* Proxy = InContext.AnimInstanceProxy;
101 Вызывает check(Proxy)
103 Объявляет — const FString FilteredBoneName = CVarDebugBone.GetValueOnAnyThread();
104 Объявляет — const bool bFilterBone = FilteredBoneName.Len() > 0;
106 Объявляет — const int32 NumBodies = Bodies.Num();
108 Вызывает check(PhysicsBodyDefinitions.Num() >= NumBodies)
110 Цикл — for(int32 BodyIndex = 0 ; BodyIndex < NumBodies ; ++BodyIndex)
112   Объявляет — const FAnimPhysRigidBody& Body = Bodies[BodyIndex].RigidBody.PhysBody;
113   Объявляет — const FAnimPhysBodyDefinition& PhysicsBodyDef = PhysicsBodyDefinitions[BodyIndex];
115   Если (bFilterBone && PhysicsBodyDef.BoundBone.BoneName != FName(*FilteredBoneName))
117     Переходит к следующей итерации — continue;
120   Объявляет — FTransform Transform(Body.Pose.Orientation, Body.Pose.Position, SimulationSpace != AnimPhysSimSpaceType::World || CVarDisableWorldSpace.GetValueOnAnyThread() ? FVector(Body.Pose.Scale) : FVector(1));
121   Записывает в Transform значение GetComponentSpaceTransformFromSimSpace(SimulationSpace, InContext, Transform)
123   Вызывает Proxy->AnimDrawDebugCoordinateSystem(ToWorldV(InContext, Transform.GetTranslation()), Transform.Rotator(), 2.0f * Body.Pose.Scale, false, -1.0f, 0.15f)
125   Перебор — for(const FAnimPhysShape& Shape : Body.Shapes)
127     Объявляет — const int32 NumTris = Shape.Triangles.Num();
128     Цикл — for(int32 TriIndex = 0; TriIndex < NumTris; ++TriIndex)
130       Объявляет — FIntVector Tri = Shape.Triangles[TriIndex];
132       Вызывает Proxy->AnimDrawDebugLine(ToWorldV(InContext, Transform.TransformPosition(Shape.Vertices[Tri.X])), ToWorldV(InContext, Transform.TransformPosition(Shape.Vertices[Tri.Y])), FColor::Yellow, false, -1.0f, 0.15f)
133       Вызывает Proxy->AnimDrawDebugLine(ToWorldV(InContext, Transform.TransformPosition(Shape.Vertices[Tri.Y])), ToWorldV(InContext, Transform.TransformPosition(Shape.Vertices[Tri.Z])), FColor::Yellow, false, -1.0f, 0.15f)
134       Вызывает Proxy->AnimDrawDebugLine(ToWorldV(InContext, Transform.TransformPosition(Shape.Vertices[Tri.Z])), ToWorldV(InContext, Transform.TransformPosition(Shape.Vertices[Tri.X])), FColor::Yellow, false, -1.0f, 0.15f)
139 Если (SimulationSpace != AnimPhysSimSpaceType::World || CVarDisableWorldSpace.GetValueOnAnyThread())
141   Объявляет — FTransform Origin;
143   Выбор ветви — switch(SimulationSpace)
145     Ветка AnimPhysSimSpaceType::Actor
147       Записывает в Origin значение Proxy->GetActorTransform()
149       Выходит из ближайшего цикла или switch — break;
150     Ветка AnimPhysSimSpaceType::BoneRelative
152       Записывает в Origin значение Proxy->GetComponentTransform()
154       Объявляет — const FCompactPoseBoneIndex CompactPoseBoneIndex(RelativeSpaceBone.BoneIndex);
156       Если (InContext.Pose.GetPose().IsValidIndex(CompactPoseBoneIndex))
158         Обновляет Origin операцией *= с InContext.Pose.GetComponentSpaceTransform(CompactPoseBoneIndex)
161       Выходит из ближайшего цикла или switch — break;
162     Ветка AnimPhysSimSpaceType::Component
164       Записывает в Origin значение Proxy->GetComponentTransform()
166       Выходит из ближайшего цикла или switch — break;
167     Ветка AnimPhysSimSpaceType::RootRelative
169       Записывает в Origin значение Proxy->GetComponentTransform() * InContext.Pose.GetComponentSpaceTransform(FCompactPoseBoneIndex(0))
171       Выходит из ближайшего цикла или switch — break;
173     Ветка default
173       Выходит из ближайшего цикла или switch — break;
176   Вызывает Proxy->AnimDrawDebugSphere(Origin.GetTranslation(), 25.0f, 16, FColor::Green, false, -1.0f, 0.15f)
177   Вызывает Proxy->AnimDrawDebugCoordinateSystem(Origin.GetTranslation(), Origin.Rotator(), 3.0f, false, -1.0f, 0.15f)
```

<a id="sym-1164595"></a>

## FAnimNode_AnimDynamics::DrawBodies::__anon74b9344e0102

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_AnimDynamics.cpp, строка 93 · function

```
FAnimNode_AnimDynamics::DrawBodies::__anon74b9344e0102(FComponentSpacePoseContext& InPoseContext, const FVector& SimLocation)
```

Лямбда AST · строки 93–97

```
92 Захват лямбды — [this]
94 Объявляет — FVector OutLoc = GetComponentSpaceTransformFromSimSpace(SimulationSpace, InPoseContext, FTransform(SimLocation)).GetTranslation();
95 Записывает в OutLoc значение InPoseContext.AnimInstanceProxy->GetComponentTransform().TransformPosition(SimLocation)
96 Возвращает OutLoc
```

<a id="sym-1164596"></a>

## FAnimPhysSimSpaceSettings::FAnimPhysSimSpaceSettings

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_AnimDynamics.cpp, строка 182 · function

```
FAnimPhysSimSpaceSettings::FAnimPhysSimSpaceSettings()
```

AST · строки 182–188

```
183 Инициализирует — : SimSpaceAngularAlpha(0) , MaxAngularVelocity(10000) , MaxAngularAcceleration(10000) , ExternalAngularVelocity(FVector::ZeroVector)
187 Пустое тело функции.
```

<a id="sym-1164597"></a>

## FAnimNode_AnimDynamics::FAnimNode_AnimDynamics

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_AnimDynamics.cpp, строка 190 · function

```
FAnimNode_AnimDynamics::FAnimNode_AnimDynamics()
```

AST · строки 190–246

```
191 Инициализирует — : LinearDampingOverride(0.0f) , AngularDampingOverride(0.0f) , PreviousCompWorldSpaceTM(FTransform::Identity) , PreviousActorWorldSpaceTM(FTransform::Identity) , GravityScale(1.0f) , GravityOverride(ForceInitToZero) , LinearSpringConstant(0.0f) , AngularSpringConstant(0.0f) , WorldSpaceMinimumScale(0.01f) , WindScale(1.0f) , AngularBiasOverride(0.0f) , NumSolverIterationsPreUpdate(4) , NumSolverIterationsPostUpdate(1) , ExternalForce(ForceInitToZero) , SimulationSpace(AnimPhysSimSpaceType::Component) , LastSimSpace(AnimPhysSimSpaceType::Component) , InitTeleportType(ETeleportType::None) , bUseSphericalLimits(false) , bUsePlanarLimit(true) , bDoUpdate(true) , bDoEval(true) , bOverrideLinearDamping(false) , bOverrideAngularBias(false) , bOverrideAngularDamping(false) , bEnableWind(false) , bWindWasEnabled(false) , bUseGravityOverride(false) , bGravityOverrideInSimSpace(false) , bLinearSpring(false) , bAngularSpring(false) , bChain(false) , RetargetingSettings(FRotationRetargetingInfo(false /* enabled */)) #if WITH_EDITORONLY_DATA , BoxExtents_DEPRECATED(FVector::ZeroVector) , LocalJointOffset_DEPRECATED(FVector::ZeroVector) , CollisionType_DEPRECATED(AnimPhysCollisionType::CoM) , SphereCollisionRadius_DEPRECATED(0.0f) #endif #if WITH_EDITOR , bDoPhysicsUpdateInEditor(true) #endif , bEnabled(true) , bShouldUpdateBodiesOnScaleChange(false) #if ENABLE_ANIM_DRAW_DEBUG , FilteredBoneIndex(INDEX_NONE)
238 Записывает в ComponentLinearAccScale значение FVector::ZeroVector
239 Записывает в ComponentLinearVelScale значение FVector::ZeroVector
240 Записывает в ComponentAppliedLinearAccClamp значение FVector(100000, 100000, 100000)
242 Записывает в PreviousComponentLinearVelocity значение FVector::ZeroVector
243 Записывает в PreviousSimSpaceAngularVelocity значение FVector::ZeroVector
245 Вызывает PhysicsBodyDefinitions.Add(FAnimPhysBodyDefinition())
```

<a id="sym-1164598"></a>

## FAnimNode_AnimDynamics::Initialize_AnyThread

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_AnimDynamics.cpp, строка 248 · function

```
void FAnimNode_AnimDynamics::Initialize_AnyThread(const FAnimationInitializeContext & Context)
```

AST с фрагментами · строки 248–268

```
250 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(Initialize_AnyThread)
251 Вызывает FAnimNode_SkeletalControlBase::Initialize_AnyThread(Context)
253 Объявляет — FBoneContainer& RequiredBones = Context.AnimInstanceProxy->GetRequiredBones();
255 Вызывает InitializeBoneReferences(RequiredBones)
257 Если (BoundBone.IsValidToEvaluate(RequiredBones))
259   Вызывает RequestInitialise(ETeleportType::ResetPhysics)
262 Записывает в PreviousCompWorldSpaceTM значение Context.AnimInstanceProxy->GetComponentTransform()
263 Записывает в PreviousActorWorldSpaceTM значение Context.AnimInstanceProxy->GetActorTransform()
264 Записывает в PreviousSimSpaceTM значение PreviousCompWorldSpaceTM
266 Записывает в NextTimeStep значение 0.0f
267 Записывает в TimeDebt значение 0.0f
```

<a id="sym-1164599"></a>

## FAnimNode_AnimDynamics::UpdateInternal

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_AnimDynamics.cpp, строка 270 · function

```
void FAnimNode_AnimDynamics::UpdateInternal(const FAnimationUpdateContext & Context)
```

AST с фрагментами · строки 270–276

```
272 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(UpdateInternal)
273 Вызывает FAnimNode_SkeletalControlBase::UpdateInternal(Context)
275 Записывает в NextTimeStep значение Context.GetDeltaTime()
```

<a id="sym-1164600"></a>

## FAnimNode_AnimDynamics::IsAnimDynamicsSystemEnabledFor

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_AnimDynamics.cpp, строка 283 · function

```
bool FAnimNode_AnimDynamics::IsAnimDynamicsSystemEnabledFor(int32 InLOD)
```

AST · строки 283–291

```
285 Объявляет — int32 RestrictToLOD = CVarRestrictLod.GetValueOnAnyThread();
286 Объявляет — bool bEnabledForLod = RestrictToLOD >= 0 ? InLOD == RestrictToLOD : true;
290 Возвращает (CVarEnableDynamics.GetValueOnAnyThread() == 1 && bEnabledForLod)
```

<a id="sym-1164601"></a>

## FAnimNode_AnimDynamics::GetSimToWorldSpaceTransform

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_AnimDynamics.cpp, строка 293 · function

```
FTransform FAnimNode_AnimDynamics::GetSimToWorldSpaceTransform(AnimPhysSimSpaceType SimSpace,FComponentSpacePoseContext & Output) const
```

AST · строки 293–353

```
295 Объявляет — FTransform OutTransform;
297 Если (CVarDisableWorldSpace.GetValueOnAnyThread() && SimSpace == AnimPhysSimSpaceType::World)
299   Записывает в SimSpace значение AnimPhysSimSpaceType::Component
302 Выбор ветви — switch (SimSpace)
304   Ветка AnimPhysSimSpaceType::Component
306     Записывает в OutTransform значение Output.AnimInstanceProxy->GetComponentTransform()
308     Выходит из ближайшего цикла или switch — break;
311   Ветка AnimPhysSimSpaceType::Actor
313     Записывает в OutTransform значение Output.AnimInstanceProxy->GetActorTransform()
315     Выходит из ближайшего цикла или switch — break;
318   Ветка AnimPhysSimSpaceType::RootRelative
320     Объявляет — const FBoneContainer& RequiredBones = Output.Pose.GetPose().GetBoneContainer();
322     Объявляет — FCompactPoseBoneIndex RootBoneCompactIndex(0);
324     Объявляет — FTransform RelativeBoneTransform = Output.Pose.GetComponentSpaceTransform(RootBoneCompactIndex);
325     Записывает в RelativeBoneTransform значение Output.AnimInstanceProxy->GetComponentTransform() * RelativeBoneTransform
326     Записывает в OutTransform значение RelativeBoneTransform
328     Выходит из ближайшего цикла или switch — break;
331   Ветка AnimPhysSimSpaceType::BoneRelative
333     Объявляет — const FBoneContainer& RequiredBones = Output.Pose.GetPose().GetBoneContainer();
334     Если (RelativeSpaceBone.IsValidToEvaluate(RequiredBones))
336       Объявляет — FTransform RelativeBoneTransform = Output.Pose.GetComponentSpaceTransform(RelativeSpaceBone.GetCompactPoseIndex(RequiredBones));
337       Записывает в RelativeBoneTransform значение Output.AnimInstanceProxy->GetComponentTransform() * RelativeBoneTransform
338       Записывает в OutTransform значение RelativeBoneTransform
341     Выходит из ближайшего цикла или switch — break;
343   Ветка AnimPhysSimSpaceType::World
345     Выходит из ближайшего цикла или switch — break;
348   Ветка default
349     Выходит из ближайшего цикла или switch — break;
352 Возвращает OutTransform
```

<a id="sym-1164602"></a>

## FAnimNode_AnimDynamics::CalculateSimulationSpaceMotion

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_AnimDynamics.cpp, строка 355 · function

```
void FAnimNode_AnimDynamics::CalculateSimulationSpaceMotion(AnimPhysSimSpaceType Space,FAnimPhysSimSpaceSettings Settings,FComponentSpacePoseContext & Output,const float Dt,FVector & SpaceAngularVel,FVector & SpaceAngularAcc)
```

AST · строки 355–400

```
363 Записывает в SpaceAngularVel значение FVector::ZeroVector
364 Записывает в SpaceAngularAcc значение FVector::ZeroVector
367 Если ((Settings.SimSpaceAngularAlpha == 0.0f) || (Dt < UE_SMALL_NUMBER))
369   Завершает вызов без значения
373 Если (Space == AnimPhysSimSpaceType::World && !CVarDisableWorldSpace.GetValueOnAnyThread())
375   Записывает в SpaceAngularVel значение Settings.ExternalAngularVelocity
376   Завершает вызов без значения
379 Объявляет — const FTransform CurrentSimSpaceTM = GetSimToWorldSpaceTransform(SimulationSpace, Output);
382 Записывает в SpaceAngularVel значение Chaos::FRotation3::CalculateAngularVelocity(PreviousSimSpaceTM.GetRotation(), CurrentSimSpaceTM.GetRotation(), Dt)
383 Записывает в SpaceAngularAcc значение (SpaceAngularVel - PreviousSimSpaceAngularVelocity) / Dt
385 Записывает в PreviousSimSpaceAngularVelocity значение SpaceAngularVel
386 Записывает в PreviousSimSpaceTM значение CurrentSimSpaceTM
389 Записывает в SpaceAngularVel значение SpaceAngularVel.GetClampedToMaxSize(Settings.MaxAngularVelocity) + Settings.ExternalAngularVelocity
390 Записывает в SpaceAngularAcc значение SpaceAngularAcc.GetClampedToMaxSize(Settings.MaxAngularAcceleration)
393 Записывает в SpaceAngularVel значение CurrentSimSpaceTM.InverseTransformVectorNoScale(SpaceAngularVel)
394 Записывает в SpaceAngularAcc значение CurrentSimSpaceTM.InverseTransformVectorNoScale(SpaceAngularAcc)
397 Обновляет SpaceAngularVel операцией *= с Settings.SimSpaceAngularAlpha
398 Обновляет SpaceAngularAcc операцией *= с Settings.SimSpaceAngularAlpha
```

<a id="sym-1164603"></a>

## FAnimNode_AnimDynamics::UpdateBodyScaling

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_AnimDynamics.cpp, строка 402 · function

```
void FAnimNode_AnimDynamics::UpdateBodyScaling(const int32 BodyIndex,float Scale) const
```

AST · строки 402–438

```
404 Если (!PhysicsBodyDefinitions.IsValidIndex(BodyIndex))
406   Завершает вызов без значения
409 Объявляет — const FAnimPhysBodyDefinition& PhysicsBodyDef = PhysicsBodyDefinitions[BodyIndex];
410 Объявляет — FAnimPhysRigidBody* RigidBody = BaseBodyPtrs[BodyIndex];
412 Если (RigidBody->Pose.Scale != Scale)
414   Вызывает FAnimPhys::ScaleRigidBodyMass(RigidBody, Scale / RigidBody->Pose.Scale)
416   Объявляет — TArray<FAnimPhysShape> BodyShapes;
418   Вызывает BodyShapes.Add(FAnimPhysShape::MakeBox(PhysicsBodyDef.BoxExtents * Scale))
420   Выбор ветви — switch (RigidBody->CollisionType)
422     Ветка AnimPhysCollisionType::CustomSphere
423       Записывает в RigidBody->SphereCollisionRadius значение static_cast<float>(PhysicsBodyDef.SphereCollisionRadius * Scale)
424       Выходит из ближайшего цикла или switch — break;
425     Ветка AnimPhysCollisionType::InnerSphere
426       Записывает в RigidBody->SphereCollisionRadius значение static_cast<float>(PhysicsBodyDef.BoxExtents.GetAbsMin() * Scale / 2.0)
427       Выходит из ближайшего цикла или switch — break;
428     Ветка AnimPhysCollisionType::OuterSphere
429       Записывает в RigidBody->SphereCollisionRadius значение static_cast<float>(PhysicsBodyDef.BoxExtents.GetAbsMax() * Scale / 2.0)
430       Выходит из ближайшего цикла или switch — break;
431     Ветка default
432       Выходит из ближайшего цикла или switch — break;
434   Записывает в RigidBody->Shapes значение BodyShapes
436   Вызывает FAnimPhys::RigidBodyShapeScaleUpdate(RigidBody, Scale / RigidBody->Pose.Scale)
```

<a id="sym-1164604"></a>

## FAnimNode_AnimDynamics::EvaluateSkeletalControl_AnyThread

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_AnimDynamics.cpp, строка 440 · function

```
void FAnimNode_AnimDynamics::EvaluateSkeletalControl_AnyThread(FComponentSpacePoseContext & Output,TArray<FBoneTransform> & OutBoneTransforms)
```

AST с фрагментами · строки 440–793

```
442 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(EvaluateSkeletalControl_AnyThread)
443 Вызывает SCOPE_CYCLE_COUNTER(STAT_AnimDynamicsOverall)
444 Вызывает CSV_SCOPED_TIMING_STAT(Animation, AnimDynamicsEval)
446 Если (IsAnimDynamicsSystemEnabledFor(Output.AnimInstanceProxy->GetLODLevel()) && bEnabled)
448   Объявляет — const int bScalingEnabled = CVarEnableScaling.GetValueOnAnyThread();
450   Если (LastSimSpace != SimulationSpace)
454     Вызывает ConvertSimulationSpace(Output, LastSimSpace, SimulationSpace)
459   Если (InitTeleportType != ETeleportType::None)
461     Вызывает InitPhysics(Output)
462     Записывает в InitTeleportType значение ETeleportType::None
465   Объявляет — const FTransform SimWorldTransform = GetSimToWorldSpaceTransform(SimulationSpace != AnimPhysSimSpaceType::World ? SimulationSpace : AnimPhysSimSpaceType::Component, Output);
467   Если (bScalingEnabled)
469     Если (bShouldUpdateBodiesOnScaleChange || !SimWorldTransform.GetScale3D().Equals(PreviousSimSpaceTM.GetScale3D(), UE_KINDA_SMALL_NUMBER))
471       Объявляет — const bool bWorldSpace = SimulationSpace == AnimPhysSimSpaceType::World && !CVarDisableWorldSpace.GetValueOnAnyThread();
472       Объявляет — const bool bTeleportEnabled = bWorldSpace && CVarTeleportBodiesOnScaleChange.GetValueOnAnyThread();
475       Объявляет — const FBoneContainer& BoneContainer = Output.Pose.GetPose().GetBoneContainer();
476       Перебор — for (int32 ActiveIndex : ActiveBoneIndices)
478         Объявляет — const FAnimPhysBodyDefinition& PhysicsBodyDef = PhysicsBodyDefinitions[ActiveIndex];
479         Объявляет — const FBoneReference& CurrentBoneRef = PhysicsBodyDef.BoundBone;
482         Если (!CurrentBoneRef.IsValidToEvaluate(BoneContainer))
484           Переходит к следующей итерации — continue;
487         Объявляет — FAnimPhysLinkedBody& ChainBody = Bodies[ActiveIndex];
488         Объявляет — FAnimPhysRigidBody& RigidBody = Bodies[ActiveIndex].RigidBody.PhysBody;
490         Объявляет — FCompactPoseBoneIndex BoneIndex = CurrentBoneRef.GetCompactPoseIndex(BoneContainer);
491         Объявляет — FTransform BoundBoneTransform = GetBoneTransformInSimSpace(Output, BoneIndex);
493         Объявляет — float Scale = BoundBoneTransform.GetScale3D().GetAbsMin();
494         Записывает в Scale значение Scale < UE_KINDA_SMALL_NUMBER ? UE_KINDA_SMALL_NUMBER : Scale
496         Если (RigidBody.Pose.Scale != Scale)
498           Если (bWorldSpace)
500             Вызывает UpdateBodyScaling(ActiveIndex, Scale)
502           Записывает в RigidBody.Pose.Scale значение Scale
504           Если (bTeleportEnabled)
506             Объявляет — FTransform BodyTransform(RigidBody.Pose.Orientation, RigidBody.Pose.Position - RigidBody.Pose.Orientation.RotateVector(PhysicsBodyDefinitions[ActiveIndex].LocalJointOffset));
507             Записывает в BodyTransform значение GetComponentSpaceTransformFromSimSpace(SimulationSpace, Output, BodyTransform, PreviousCompWorldSpaceTM, PreviousActorWorldSpaceTM)
510             Записывает в BodyTransform значение GetSimSpaceTransformFromComponentSpace(SimulationSpace, Output, BodyTransform)
512             Записывает в RigidBody.Pose.Orientation значение BodyTransform.GetRotation()
513             Записывает в RigidBody.PreviousOrientation значение RigidBody.Pose.Orientation
514             Записывает в RigidBody.NextOrientation значение RigidBody.Pose.Orientation
516             Записывает в RigidBody.Pose.Position значение BodyTransform.GetTranslation() + RigidBody.Pose.Orientation.RotateVector(PhysicsBodyDefinitions[ActiveIndex].LocalJointOffset)
521       Записывает в bShouldUpdateBodiesOnScaleChange значение false
525   Объявляет — const FBoneContainer& RequiredBones = Output.Pose.GetPose().GetBoneContainer();
526   Цикл с условием — while(BodiesToReset.Num() > 0)
528     Объявляет — FAnimPhysLinkedBody* BodyToReset = BodiesToReset.Pop(EAllowShrinking::No);
530     Если (BodyToReset && BodyToReset->RigidBody.BoundBone.IsValidToEvaluate(RequiredBones))
532       Объявляет — FTransform BoneTransform = GetBoneTransformInSimSpace(Output, BodyToReset->RigidBody.BoundBone.GetCompactPoseIndex(RequiredBones));
533       Объявляет — FAnimPhysRigidBody& PhysBody = BodyToReset->RigidBody.PhysBody;
535       Записывает в PhysBody.Pose.Position значение BoneTransform.GetTranslation()
536       Записывает в PhysBody.Pose.Orientation значение BoneTransform.GetRotation()
538       Объявляет — float Scale = BoneTransform.GetScale3D().GetAbsMin();
539       Записывает в Scale значение Scale < UE_KINDA_SMALL_NUMBER ? UE_KINDA_SMALL_NUMBER : Scale
540       Записывает в PhysBody.Pose.Scale значение Scale
542       Записывает в PhysBody.LinearMomentum значение FVector::ZeroVector
543       Записывает в PhysBody.AngularMomentum значение FVector::ZeroVector
548   Если (bScalingEnabled && (SimulationSpace == AnimPhysSimSpaceType::World) && !CVarDisableWorldSpace.GetValueOnAnyThread() && (SimWorldTransform.GetScale3D().SizeSquared() < WorldSpaceMinimumScale * WorldSpaceMinimumScale))
550     Завершает вызов без значения
553   Если (ShouldDoPhysicsUpdate() && NextTimeStep > AnimPhysicsMinDeltaTime)
556     Записывает в SimSpaceGravityDirection значение TransformWorldVectorToSimSpace(Output, FVector(0.0f, 0.0f, -1.0f))
558     Объявляет — FVector OrientedExternalForce = ExternalForce;
559     Если (!OrientedExternalForce.IsNearlyZero())
561       Записывает в OrientedExternalForce значение TransformWorldVectorToSimSpace(Output, OrientedExternalForce)
565     Объявляет — TArray<FAnimPhysRigidBody*>& SimBodies = FSimBodiesScratch::Get().SimBodies;
566     Вызывает SimBodies.Empty(SimBodies.Num())
567     Перебор — for(int32& ActiveIndex : ActiveBoneIndices)
569       Если (BaseBodyPtrs.IsValidIndex(ActiveIndex))
571         Вызывает SimBodies.Add(BaseBodyPtrs[ActiveIndex])
575     Объявляет — FVector ComponentLinearAcc(0.0f);
576     Объявляет — FVector SimSpaceGravityOverride = GravityOverride;
578     Объявляет — FVector SimFrameAngularVelocity;
579     Объявляет — FVector SimFrameAngularAcc;
581     Объявляет — FAnimPhysSimSpaceSettings UseSimSpaceSettings = SimSpaceSettings;
582     Если (bAnimDynamics_SimSpace_EnableOverride)
584       Если (AnimDynamics_SimSpaceOverride.SimSpaceAngularAlpha >= 0.0f)
586         Записывает в UseSimSpaceSettings.SimSpaceAngularAlpha значение AnimDynamics_SimSpaceOverride.SimSpaceAngularAlpha
588       Если (AnimDynamics_SimSpaceOverride.MaxAngularVelocity >= 0.0f)
590         Записывает в UseSimSpaceSettings.MaxAngularVelocity значение AnimDynamics_SimSpaceOverride.MaxAngularVelocity
592       Если (AnimDynamics_SimSpaceOverride.MaxAngularAcceleration >= 0.0f)
594         Записывает в UseSimSpaceSettings.MaxAngularAcceleration значение AnimDynamics_SimSpaceOverride.MaxAngularAcceleration
598     Вызывает CalculateSimulationSpaceMotion(SimulationSpace, UseSimSpaceSettings, Output, NextTimeStep, SimFrameAngularVelocity, SimFrameAngularAcc)
600     Если (SimulationSpace != AnimPhysSimSpaceType::World || CVarDisableWorldSpace.GetValueOnAnyThread())
603       Если (bUseGravityOverride && !bGravityOverrideInSimSpace)
605         Записывает в SimSpaceGravityOverride значение TransformWorldVectorToSimSpace(Output, SimSpaceGravityOverride)
608       Объявляет — FTransform CurrentTransform = Output.AnimInstanceProxy->GetComponentTransform();
611       Объявляет — const FVector ComponentDeltaLocation = CurrentTransform.GetTranslation() - PreviousCompWorldSpaceTM.GetTranslation();
612       Объявляет — const FVector ComponentLinearVelocity = (ComponentDeltaLocation / NextTimeStep);
615       Если (bScalingEnabled)
617         Обновляет ComponentLinearAcc операцией += с TransformWorldVectorToSimSpaceScaled(Output, -ComponentLinearVelocity) * ComponentLinearVelScale
619       Иначе
621         Обновляет ComponentLinearAcc операцией += с TransformWorldVectorToSimSpace(Output, -ComponentLinearVelocity) * ComponentLinearVelScale
625       Объявляет — const FVector ComponentLinearAcceleration = (ComponentLinearVelocity - PreviousComponentLinearVelocity) / NextTimeStep;
626       Записывает в PreviousComponentLinearVelocity значение ComponentLinearVelocity
628       Если (bScalingEnabled)
630         Обновляет ComponentLinearAcc операцией += с TransformWorldVectorToSimSpaceScaled(Output, -ComponentLinearAcceleration) * ComponentLinearAccScale
632       Иначе
634         Обновляет ComponentLinearAcc операцией += с TransformWorldVectorToSimSpace(Output, -ComponentLinearAcceleration) * ComponentLinearAccScale
638       Объявляет — FVector LinearAccClamp = ComponentAppliedLinearAccClamp;
640       Объявляет — const float LinearAccClampOverride = CVarComponentAppliedLinearAccClampOverride.GetValueOnAnyThread();
641       Если (LinearAccClampOverride >= 0.0f)
643         Вызывает LinearAccClamp.Set(LinearAccClampOverride, LinearAccClampOverride, LinearAccClampOverride)
646       Записывает в ComponentLinearAcc значение ComponentLinearAcc.BoundToBox(-LinearAccClamp, LinearAccClamp)
651     Объявляет — const float ExternalGravityScale = CVarGravityScale.GetValueOnAnyThread();
653     Объявляет — const FVector AppliedGravityOverride = SimSpaceGravityOverride * ExternalGravityScale;
654     Объявляет — const float AppliedGravityScale = GravityScale * ExternalGravityScale;
656     Перебор — for (FAnimPhysRigidBody* ChainBody : SimBodies)
658       Записывает в ChainBody->GravityOverride значение AppliedGravityOverride
659       Записывает в ChainBody->GravityScale значение AppliedGravityScale
663     Если (CVarEnableAdaptiveSubstep.GetValueOnAnyThread() == 1)
665       Объявляет — float CurrentTimeDilation = Output.AnimInstanceProxy->GetTimeDilation();
666       Объявляет — float FixedTimeStep = MaxSubstepDeltaTime * CurrentTimeDilation;
671       Записывает в FixedTimeStep значение FMath::Clamp(FixedTimeStep, 0.0f, MaxPhysicsDeltaTime)
674       Объявляет — int32 NumIters = FMath::TruncToInt((NextTimeStep + (TimeDebt * CurrentTimeDilation)) / FixedTimeStep);
675       Записывает в NumIters значение FMath::Clamp(NumIters, 0, MaxSubsteps)
677       Вызывает SET_DWORD_STAT(STAT_AnimDynamicsSubSteps, NumIters)
680       Записывает в TimeDebt значение (NextTimeStep + TimeDebt) - (NumIters * FixedTimeStep)
681       Записывает в TimeDebt значение FMath::Clamp(TimeDebt, 0.0f, MaxTimeDebt)
683       Записывает в NextTimeStep значение FixedTimeStep
685       Цикл — for (int32 Iter = 0; Iter < NumIters; ++Iter)
687         Вызывает UpdateLimits(Output)
688         Вызывает FAnimPhys::PhysicsUpdate(FixedTimeStep, SimBodies, LinearLimits, AngularLimits, Springs, SimSpaceGravityDirection, OrientedExternalForce, ComponentLinearAcc, SimFrameAngularAcc, SimFrameAngularVelocity, NumSolverIterationsPreUpdate, NumSolverIterationsPostUpdate)
691     Иначе
694       Объявляет — const float MaxDeltaTime = MaxPhysicsDeltaTime;
696       Записывает в NextTimeStep значение FMath::Min(NextTimeStep, MaxDeltaTime)
698       Вызывает UpdateLimits(Output)
699       Вызывает FAnimPhys::PhysicsUpdate(NextTimeStep, SimBodies, LinearLimits, AngularLimits, Springs, SimSpaceGravityDirection, OrientedExternalForce, ComponentLinearAcc, SimFrameAngularAcc, SimFrameAngularVelocity, NumSolverIterationsPreUpdate, NumSolverIterationsPostUpdate)
702     Ветка препроцессора — #if ENABLE_ANIM_DRAW_DEBUG
703       Вызывает DrawBodies(Output, SimBodies)
707   Если (bDoEval)
709     Вызывает CONDITIONAL_SCOPE_CYCLE_COUNTER(STAT_AnimDynamicsBoneEval, FAnimPhys::bEnableDetailedStats)
711     Объявляет — const bool bPropagateSimulationScaleToOutputPose = CVarPropagateSimulationScaleToOutputPose.GetValueOnAnyThread();
713     Объявляет — const FBoneContainer& BoneContainer = Output.Pose.GetPose().GetBoneContainer();
715     Вызывает check(Bodies.Num() <= PhysicsBodyDefinitions.Num())
716     Вызывает check(Bodies.Num() <= PhysicsBodyJointOffsets.Num())
718     Цикл — for (int32 Idx = 0; Idx < Bodies.Num(); ++Idx)
720       Объявляет — FBoneReference& CurrentChainBone = PhysicsBodyDefinitions[Idx].BoundBone;
721       Объявляет — FAnimPhysRigidBody& CurrentBody = Bodies[Idx].RigidBody.PhysBody;
724       Если (!CurrentChainBone.IsValidToEvaluate(BoneContainer))
726         Переходит к следующей итерации — continue;
729       Объявляет — FCompactPoseBoneIndex BoneIndex = CurrentChainBone.GetCompactPoseIndex(BoneContainer);
733       Объявляет — FTransform NewBoneTransform;
735       Если (bScalingEnabled && SimulationSpace == AnimPhysSimSpaceType::World && !CVarDisableWorldSpace.GetValueOnAnyThread())
737         Записывает в NewBoneTransform значение FTransform(CurrentBody.Pose.Orientation, CurrentBody.Pose.Position - CurrentBody.Pose.Orientation.RotateVector(PhysicsBodyJointOffsets[Idx]), FVector(CurrentBody.Pose.Scale))
739       Иначе
741         Записывает в NewBoneTransform значение FTransform(CurrentBody.Pose.Orientation, CurrentBody.Pose.Position - CurrentBody.Pose.Orientation.RotateVector(PhysicsBodyJointOffsets[Idx]))
744       Если (RetargetingSettings.bEnabled)
746         Объявляет — FTransform ParentTransform = FTransform::Identity;
747         Объявляет — FCompactPoseBoneIndex ParentBoneIndex = BoneContainer.GetParentBoneIndex(BoneIndex);
748         Если (ParentBoneIndex != INDEX_NONE)
750           Записывает в ParentTransform значение GetBoneTransformInSimSpace(Output, ParentBoneIndex)
753         Объявляет — FQuat RetargetedRotation = CommonAnimationLibrary::RetargetSingleRotation( NewBoneTransform.GetRotation(), RetargetingSettings.Source * ParentTransform, RetargetingSettings.Target * ParentTransform, RetargetingSettings.CustomCurve, RetargetingSettings.EasingType, RetargetingSettings.bFlipEasing, RetargetingSettings.EasingWeight, RetargetingSettings.RotationComponent, RetargetingSettings.TwistAxis, RetargetingSettings.bUseAbsoluteAngle, RetargetingSettings.SourceMinimum, RetargetingSettings.SourceMaximum, RetargetingSettings.TargetMinimum, RetargetingSettings.TargetMaximum);
769         Вызывает NewBoneTransform.SetRotation(RetargetedRotation)
772       Если (bPropagateSimulationScaleToOutputPose)
775         Вызывает NewBoneTransform.SetScale3D(FVector(CurrentBody.Pose.Scale))
778       Записывает в NewBoneTransform значение GetComponentSpaceTransformFromSimSpace(SimulationSpace, Output, NewBoneTransform)
780       Вызывает OutBoneTransforms.Add(FBoneTransform(BoneIndex, NewBoneTransform))
784   Записывает в PreviousSimSpaceTM значение SimWorldTransform
787   Записывает в LastSimSpace значение SimulationSpace
790   Записывает в PreviousCompWorldSpaceTM значение Output.AnimInstanceProxy->GetComponentTransform()
791   Записывает в PreviousActorWorldSpaceTM значение Output.AnimInstanceProxy->GetActorTransform()
```

<a id="sym-1164605"></a>

## FAnimNode_AnimDynamics::FindChainBoneNames

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_AnimDynamics.cpp, строка 795 · function

```
void FAnimNode_AnimDynamics::FindChainBoneNames(const FReferenceSkeleton & ReferenceSkeleton,TArray<FName> & ChainBoneNames)
```

AST · строки 795–815

```
797 Объявляет — auto GetParentBoneNameFn = [&ReferenceSkeleton](const FName BoneName) { int32 BoneIndex = ReferenceSkeleton.FindBoneIndex(BoneName); if (ReferenceSkeleton.IsValidIndex(BoneIndex)) { BoneIndex = ReferenceSkeleton.GetParentIndex(BoneIndex); } if (ReferenceSkeleton.IsValidIndex(BoneIndex)) { return ReferenceSkeleton.GetBoneName(BoneIndex); } return FName(NAME_None); };
814 Вызывает FindChainBones(BoundBone.BoneName, ChainEnd.BoneName, GetParentBoneNameFn, ChainBoneNames)
```

<a id="sym-1164606"></a>

## FAnimNode_AnimDynamics::FindChainBoneNames::__anon74b9344e0202

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_AnimDynamics.cpp, строка 798 · function

```
FAnimNode_AnimDynamics::FindChainBoneNames::__anon74b9344e0202(const FName BoneName)
```

Лямбда AST · строки 798–812

```
797 Захват лямбды — [&ReferenceSkeleton]
799 Объявляет — int32 BoneIndex = ReferenceSkeleton.FindBoneIndex(BoneName);
801 Если (ReferenceSkeleton.IsValidIndex(BoneIndex))
803   Записывает в BoneIndex значение ReferenceSkeleton.GetParentIndex(BoneIndex)
806 Если (ReferenceSkeleton.IsValidIndex(BoneIndex))
808   Возвращает ReferenceSkeleton.GetBoneName(BoneIndex)
811 Возвращает FName(NAME_None)
```

<a id="sym-1164607"></a>

## FAnimNode_AnimDynamics::ValidateChainPhysicsBodyDefinitions

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_AnimDynamics.cpp, строка 817 · function

```
void FAnimNode_AnimDynamics::ValidateChainPhysicsBodyDefinitions(const FReferenceSkeleton & ReferenceSkeleton)
```

AST · строки 817–829

```
819 Объявляет — TArray<FName> ChainBoneNames;
820 Вызывает FindChainBoneNames(ReferenceSkeleton, ChainBoneNames)
823 Вызывает PhysicsBodyDefinitions.SetNum(ChainBoneNames.Num())
825 Цикл — for (uint32 BodyIndex = 0, BodyIndexMax = FMath::Min(ChainBoneNames.Num(), PhysicsBodyDefinitions.Num()); BodyIndex < BodyIndexMax; ++BodyIndex)
827   Записывает в PhysicsBodyDefinitions[BodyIndex].BoundBone.BoneName значение ChainBoneNames[BodyIndex]
```

<a id="sym-1164608"></a>

## FAnimNode_AnimDynamics::UpdateChainPhysicsBodyDefinitions

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_AnimDynamics.cpp, строка 831 · function

```
void FAnimNode_AnimDynamics::UpdateChainPhysicsBodyDefinitions(const FReferenceSkeleton & ReferenceSkeleton)
```

AST · строки 831–866

```
833 Объявляет — TArray<FName> ChainBoneNames;
834 Вызывает FindChainBoneNames(ReferenceSkeleton, ChainBoneNames)
835 Вызывает check(ChainBoneNames.Num() > 0)
838 Объявляет — FAnimPhysBodyDefinition PrototypePhysBodyDef;
840 Если (PhysicsBodyDefinitions.Num() == 1)
842   Записывает в PrototypePhysBodyDef значение PhysicsBodyDefinitions[0]
847 Вызывает PhysicsBodyDefinitions.RemoveAll([&ChainBoneNames](const FAnimPhysBodyDefinition& Value) { return ChainBoneNames.Find(Value.BoundBone.BoneName) == INDEX_NONE;})
848 Вызывает PhysicsBodyDefinitions.Reserve(ChainBoneNames.Num())
852 Объявляет — uint32 PhysicsBodyDefIndex = 0;
854 Перебор — for (FName BoneName : ChainBoneNames)
856   Если (!PhysicsBodyDefinitions.FindByPredicate([BoneName](const FAnimPhysBodyDefinition& Value) { return Value.BoundBone.BoneName == BoneName; }))
859     Вызывает PhysicsBodyDefinitions.Insert(PrototypePhysBodyDef, PhysicsBodyDefIndex)
860     Записывает в PhysicsBodyDefinitions[PhysicsBodyDefIndex].BoundBone.BoneName значение BoneName
863   Операция — ++PhysicsBodyDefIndex
```

<a id="sym-1164609"></a>

## FAnimNode_AnimDynamics::UpdateChainPhysicsBodyDefinitions::__anon74b9344e0302

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_AnimDynamics.cpp, строка 847 · function

```
FAnimNode_AnimDynamics::UpdateChainPhysicsBodyDefinitions::__anon74b9344e0302(const FAnimPhysBodyDefinition& Value)
```

Лямбда AST · строки 847–847

```
847 Захват лямбды — [&ChainBoneNames]
847 Возвращает ChainBoneNames.Find(Value.BoundBone.BoneName) == INDEX_NONE
```

<a id="sym-1164610"></a>

## FAnimNode_AnimDynamics::UpdateChainPhysicsBodyDefinitions::__anon74b9344e0402

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_AnimDynamics.cpp, строка 856 · function

```
FAnimNode_AnimDynamics::UpdateChainPhysicsBodyDefinitions::__anon74b9344e0402(const FAnimPhysBodyDefinition& Value)
```

Лямбда AST · строки 856–856

```
856 Захват лямбды — [BoneName]
856 Возвращает Value.BoundBone.BoneName == BoneName
```

<a id="sym-1164611"></a>

## FAnimNode_AnimDynamics::InitializeBoneReferences

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_AnimDynamics.cpp, строка 868 · function

```
void FAnimNode_AnimDynamics::InitializeBoneReferences(const FBoneContainer & RequiredBones)
```

AST с фрагментами · строки 868–926

```
870 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(InitializeBoneReferences) BoundBone.Initialize(RequiredBones)
873 Если (bChain)
875   Вызывает ChainEnd.Initialize(RequiredBones)
878 Перебор — for (FAnimPhysPlanarLimit& PlanarLimit : PlanarLimits)
880   Вызывает PlanarLimit.DrivingBone.Initialize(RequiredBones)
883 Перебор — for (FAnimPhysSphericalLimit& SphericalLimit : SphericalLimits)
885   Вызывает SphericalLimit.DrivingBone.Initialize(RequiredBones)
888 Если (SimulationSpace == AnimPhysSimSpaceType::BoneRelative)
890   Вызывает RelativeSpaceBone.Initialize(RequiredBones)
894 Объявляет — bool bSimulating = ActiveBoneIndices.Num() > 0;
896 Объявляет — const int32 NumRefs = PhysicsBodyDefinitions.Num();
897 Цикл — for(int32 BoneRefIdx = 0; BoneRefIdx < NumRefs; ++BoneRefIdx)
899   Объявляет — FBoneReference& BoneRef = PhysicsBodyDefinitions[BoneRefIdx].BoundBone;
900   Вызывает BoneRef.Initialize(RequiredBones)
902   Если (bSimulating)
904     Если (BoneRef.IsValidToEvaluate(RequiredBones) && !ActiveBoneIndices.Contains(BoneRefIdx))
908       Вызывает BodiesToReset.Add(&Bodies[BoneRefIdx])
913 Вызывает ActiveBoneIndices.Empty(ActiveBoneIndices.Num())
914 Объявляет — const int32 NumBodies = Bodies.Num();
915 Цикл — for(int32 BodyIdx = 0; BodyIdx < NumBodies; ++BodyIdx)
917   Объявляет — FAnimPhysLinkedBody& LinkedBody = Bodies[BodyIdx];
918   Вызывает LinkedBody.RigidBody.BoundBone.Initialize(RequiredBones)
921   Если (LinkedBody.RigidBody.BoundBone.IsValidToEvaluate(RequiredBones))
923     Вызывает ActiveBoneIndices.Add(BodyIdx)
```

<a id="sym-1164612"></a>

## FAnimNode_AnimDynamics::GatherDebugData

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_AnimDynamics.cpp, строка 928 · function

```
void FAnimNode_AnimDynamics::GatherDebugData(FNodeDebugData & DebugData)
```

AST с фрагментами · строки 928–938

```
930 Фрагмент с неоднозначным синтаксисом — DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(GatherDebugData) const
931 Объявляет — float ActualBiasedAlpha = AlphaScaleBias.ApplyTo(Alpha);
933 Объявляет — FString DebugLine = DebugData.GetNodeName(this);
934 Обновляет DebugLine операцией += с FString::Printf(TEXT("(Alpha: %.1f%%)"), ActualBiasedAlpha*100.f)
936 Вызывает DebugData.AddDebugItem(DebugLine)
937 Вызывает ComponentPose.GatherDebugData(DebugData)
```

<a id="sym-1164613"></a>

## FAnimNode_AnimDynamics::IsValidToEvaluate

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_AnimDynamics.cpp, строка 940 · function

```
bool FAnimNode_AnimDynamics::IsValidToEvaluate(const USkeleton * Skeleton,const FBoneContainer & RequiredBones)
```

AST · строки 940–967

```
942 Объявляет — bool bValid = BoundBone.IsValidToEvaluate(RequiredBones);
944 Если (bChain)
946   Объявляет — bool bChainEndValid = ChainEnd.IsValidToEvaluate(RequiredBones);
947   Объявляет — bool bSubChainValid = false;
949   Если (!bChainEndValid)
952     Объявляет — int32 NumValidBonesFromRoot = 0;
953     Перебор — for(const FAnimPhysBodyDefinition& PhysicsBodyDef : PhysicsBodyDefinitions)
955       Если (PhysicsBodyDef.BoundBone.IsValidToEvaluate(RequiredBones))
957         Записывает в bSubChainValid значение true
958         Выходит из ближайшего цикла или switch — break;
963   Записывает в bValid значение bValid && (bChainEndValid || bSubChainValid)
966 Возвращает bValid
```

<a id="sym-1164614"></a>

## FAnimNode_AnimDynamics::GetNumBodies

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_AnimDynamics.cpp, строка 969 · function

```
int32 FAnimNode_AnimDynamics::GetNumBodies() const
```

Возвращает результат Bodies.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 969–972

```
971 Возвращает Bodies.Num()
```

<a id="sym-1164615"></a>

## FAnimNode_AnimDynamics::GetPhysBody

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_AnimDynamics.cpp, строка 974 · function

```
const FAnimPhysRigidBody & FAnimNode_AnimDynamics::GetPhysBody(int32 BodyIndex) const
```

Границы Ctags · строки 974–977

```
976 Возвращает Bodies[BodyIndex].RigidBody.PhysBody
```

<a id="sym-1164616"></a>

## FAnimNode_AnimDynamics::GetBodyComponentSpaceTransform

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_AnimDynamics.cpp, строка 979 · function

```
FTransform FAnimNode_AnimDynamics::GetBodyComponentSpaceTransform(const FAnimPhysRigidBody & Body,const USkeletalMeshComponent * const SkelComp) const
```

AST · строки 979–982

```
981 Возвращает GetComponentSpaceTransformFromSimSpace(SimulationSpace, SkelComp, FTransform(Body.Pose.Orientation, Body.Pose.Position))
```

<a id="sym-1164617"></a>

## FAnimNode_AnimDynamics::GetBodyLocalJointOffset

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_AnimDynamics.cpp, строка 985 · function

```
FVector FAnimNode_AnimDynamics::GetBodyLocalJointOffset(const int32 BodyIndex) const
```

AST · строки 985–992

```
987 Если (PhysicsBodyDefinitions.IsValidIndex(BodyIndex))
989   Возвращает PhysicsBodyDefinitions[BodyIndex].LocalJointOffset
991 Возвращает FVector::ZeroVector
```

<a id="sym-1164618"></a>

## FAnimNode_AnimDynamics::RequestInitialise

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_AnimDynamics.cpp, строка 996 · function

```
void FAnimNode_AnimDynamics::RequestInitialise(ETeleportType InTeleportType)
```

AST · строки 996–1000

```
999 Записывает в InitTeleportType значение ((InTeleportType > InitTeleportType) ? InTeleportType : InitTeleportType)
```

<a id="sym-1164619"></a>

## FAnimNode_AnimDynamics::InitPhysics

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_AnimDynamics.cpp, строка 1002 · function

```
void FAnimNode_AnimDynamics::InitPhysics(FComponentSpacePoseContext & Output)
```

AST · строки 1002–1196

```
1004 Объявляет — const bool bScalingSupportEnabled = CVarEnableScaling.GetValueOnAnyThread() && (SimulationSpace == AnimPhysSimSpaceType::World) && !CVarDisableWorldSpace.GetValueOnAnyThread();
1006 Выбор ветви — switch (InitTeleportType)
1008   Ветка ETeleportType::ResetPhysics
1011     Вызывает TermPhysics()
1013     Объявляет — const FBoneContainer& BoneContainer = Output.Pose.GetPose().GetBoneContainer();
1015     Если (PhysicsBodyDefinitions.Num() && ((PhysicsBodyDefinitions[0].BoundBone.BoneName != BoundBone.BoneName) || (PhysicsBodyDefinitions.Last().BoundBone.BoneName != ChainEnd.BoneName)))
1017       Вызывает UpdateChainPhysicsBodyDefinitions(BoneContainer.GetReferenceSkeleton())
1021     Объявляет — const FVector GravityOverrideSimSpace = (bUseGravityOverride && !bGravityOverrideInSimSpace) ? TransformWorldVectorToSimSpace(Output, GravityOverride) : GravityOverride;
1022     Объявляет — const float ExternalGravityScale = CVarGravityScale.GetValueOnAnyThread();
1024     Вызывает check(PhysicsBodyDefinitions.Num() > 0)
1025     Если (PhysicsBodyDefinitions.Num() > 0)
1027       Вызывает Bodies.Reserve(PhysicsBodyDefinitions.Num())
1028       Записывает в PhysicsBodyDefinitions[0].BoundBone значение BoundBone
1031     Вызывает ConstraintOffsets.Reset(PhysicsBodyDefinitions.Num())
1032     Вызывает PhysicsBodyJointOffsets.Reset(PhysicsBodyDefinitions.Num())
1034     Объявляет — FTransform PreviousBodyTransformSimSpace;
1035     Вызывает PreviousBodyTransformSimSpace.SetIdentity()
1037     Объявляет — const FTransform InitialComponentTransform = GetSimToWorldSpaceTransform(AnimPhysSimSpaceType::Component, Output);
1038     Объявляет — float InitialComponentScale = InitialComponentTransform.GetScale3D().GetAbsMin();
1039     Записывает в InitialComponentScale значение InitialComponentScale < UE_KINDA_SMALL_NUMBER ? UE_KINDA_SMALL_NUMBER : InitialComponentScale
1041     Перебор — for (FAnimPhysBodyDefinition& PhysicsBodyDef : PhysicsBodyDefinitions)
1043       Объявляет — TArray<FAnimPhysShape> BodyShapes;
1045       Вызывает PhysicsBodyDef.BoundBone.Initialize(BoneContainer)
1047       Объявляет — FTransform BodyTransform = GetBoneTransformInSimSpace(Output, PhysicsBodyDef.BoundBone.GetCompactPoseIndex(BoneContainer));
1049       Объявляет — float BodyScale = BodyTransform.GetScale3D().GetAbsMin();
1050       Записывает в BodyScale значение BodyScale < UE_KINDA_SMALL_NUMBER ? UE_KINDA_SMALL_NUMBER : BodyScale
1052       Если (bScalingSupportEnabled)
1054         Вызывает BodyShapes.Add(FAnimPhysShape::MakeBox(PhysicsBodyDef.BoxExtents * BodyScale))
1055         Вызывает BodyTransform.SetTranslation(BodyTransform.TransformPosition(PhysicsBodyDef.LocalJointOffset))
1057       Иначе
1059         Вызывает BodyShapes.Add(FAnimPhysShape::MakeBox(PhysicsBodyDef.BoxExtents))
1060         Вызывает BodyTransform.SetTranslation(BodyTransform.GetTranslation() + BodyTransform.GetRotation().RotateVector(PhysicsBodyDef.LocalJointOffset))
1063       Объявляет — FAnimPhysLinkedBody NewChainBody(BodyShapes, BodyTransform.GetTranslation(), PhysicsBodyDef.BoundBone);
1064       Объявляет — FAnimPhysRigidBody& PhysicsBody = NewChainBody.RigidBody.PhysBody;
1065       Записывает в PhysicsBody.Pose.Orientation значение BodyTransform.GetRotation()
1066       Записывает в PhysicsBody.Pose.Scale значение BodyScale
1067       Записывает в PhysicsBody.PreviousOrientation значение PhysicsBody.Pose.Orientation
1068       Записывает в PhysicsBody.NextOrientation значение PhysicsBody.Pose.Orientation
1069       Записывает в PhysicsBody.CollisionType значение PhysicsBodyDef.CollisionType
1072       Если (bScalingSupportEnabled && !CVarDisableWorldSpace.GetValueOnAnyThread() && CVarScaleInitialBodyMassByComponentSpace.GetValueOnAnyThread())
1074         Вызывает FAnimPhys::ScaleRigidBodyMass(&PhysicsBody, InitialComponentScale)
1077       Выбор ветви — switch (PhysicsBody.CollisionType)
1079         Ветка AnimPhysCollisionType::CustomSphere
1080           Записывает в PhysicsBody.SphereCollisionRadius значение static_cast<float>(bScalingSupportEnabled ? PhysicsBodyDef.SphereCollisionRadius * BodyScale : PhysicsBodyDef.SphereCollisionRadius)
1081           Выходит из ближайшего цикла или switch — break;
1082         Ветка AnimPhysCollisionType::InnerSphere
1083           Записывает в PhysicsBody.SphereCollisionRadius значение static_cast<float>(bScalingSupportEnabled ? (PhysicsBodyDef.BoxExtents.GetAbsMin() * BodyScale / 2.0) : PhysicsBodyDef.BoxExtents.GetAbsMin() / 2.0)
1084           Выходит из ближайшего цикла или switch — break;
1085         Ветка AnimPhysCollisionType::OuterSphere
1086           Записывает в PhysicsBody.SphereCollisionRadius значение static_cast<float>(bScalingSupportEnabled ? (PhysicsBodyDef.BoxExtents.GetAbsMax() * BodyScale / 2.0) : PhysicsBodyDef.BoxExtents.GetAbsMax() / 2.0)
1087           Выходит из ближайшего цикла или switch — break;
1088         Ветка default
1089           Выходит из ближайшего цикла или switch — break;
1092       Если (bOverrideLinearDamping)
1094         Записывает в PhysicsBody.bLinearDampingOverriden значение true
1095         Записывает в PhysicsBody.LinearDamping значение LinearDampingOverride
1098       Если (bOverrideAngularDamping)
1100         Записывает в PhysicsBody.bAngularDampingOverriden значение true
1101         Записывает в PhysicsBody.AngularDamping значение AngularDampingOverride
1104       Записывает в PhysicsBody.GravityScale значение GravityScale * ExternalGravityScale
1105       Записывает в PhysicsBody.bUseGravityOverride значение bUseGravityOverride
1106       Записывает в PhysicsBody.GravityOverride значение GravityOverrideSimSpace * ExternalGravityScale
1108       Записывает в PhysicsBody.bWindEnabled значение bWindWasEnabled
1110       Если (Bodies.Num() > 0)
1113         Записывает в NewChainBody.ParentBody значение &Bodies.Last().RigidBody
1116         Объявляет — const FVector ConstaintLocationSimSpace = (BodyTransform.GetTranslation() - PreviousBodyTransformSimSpace.GetTranslation()) * 0.5f / (bScalingSupportEnabled ? PhysicsBody.Pose.Scale : 1);
1117         Вызывает ConstraintOffsets.Add(FAnimConstraintOffsetPair(PreviousBodyTransformSimSpace.GetRotation().UnrotateVector(ConstaintLocationSimSpace), BodyTransform.GetRotation().UnrotateVector(-ConstaintLocationSimSpace)))
1119       Иначе
1122         Вызывает ConstraintOffsets.Add(FAnimConstraintOffsetPair(FVector::ZeroVector, -PhysicsBodyDef.LocalJointOffset))
1126       Объявляет — const bool bXAxisLocked = PhysicsBodyDef.ConstraintSetup.LinearXLimitType != AnimPhysLinearConstraintType::Free && PhysicsBodyDef.ConstraintSetup.LinearAxesMin.X - PhysicsBodyDef.ConstraintSetup.LinearAxesMax.X == 0.0f;
1127       Объявляет — const bool bYAxisLocked = PhysicsBodyDef.ConstraintSetup.LinearYLimitType != AnimPhysLinearConstraintType::Free && PhysicsBodyDef.ConstraintSetup.LinearAxesMin.Y - PhysicsBodyDef.ConstraintSetup.LinearAxesMax.Y == 0.0f;
1128       Объявляет — const bool bZAxisLocked = PhysicsBodyDef.ConstraintSetup.LinearZLimitType != AnimPhysLinearConstraintType::Free && PhysicsBodyDef.ConstraintSetup.LinearAxesMin.Z - PhysicsBodyDef.ConstraintSetup.LinearAxesMax.Z == 0.0f;
1129       Записывает в PhysicsBodyDef.ConstraintSetup.bLinearFullyLocked значение bXAxisLocked && bYAxisLocked && bZAxisLocked
1131       Вызывает Bodies.Add(NewChainBody)
1132       Вызывает ActiveBoneIndices.Add(Bodies.Num() - 1)
1133       Вызывает PhysicsBodyJointOffsets.Add(PhysicsBodyDef.LocalJointOffset)
1135       Записывает в PreviousBodyTransformSimSpace значение BodyTransform
1138     Вызывает BaseBodyPtrs.Reset()
1139     Перебор — for (FAnimPhysLinkedBody& Body : Bodies)
1141       Вызывает BaseBodyPtrs.Add(&Body.RigidBody.PhysBody)
1145     Если (UPhysicsSettings* Settings = UPhysicsSettings::Get())
1147       Записывает в AnimPhysicsMinDeltaTime значение Settings->AnimPhysicsMinDeltaTime
1148       Записывает в MaxPhysicsDeltaTime значение Settings->MaxPhysicsDeltaTime
1149       Записывает в MaxSubstepDeltaTime значение Settings->MaxSubstepDeltaTime
1150       Записывает в MaxSubsteps значение Settings->MaxSubsteps
1152     Иначе
1154       Записывает в AnimPhysicsMinDeltaTime значение 0.f
1155       Записывает в MaxPhysicsDeltaTime значение (1.0f / 30.0f)
1156       Записывает в MaxSubstepDeltaTime значение (1.0f / 60.0f)
1157       Записывает в MaxSubsteps значение 4
1160     Записывает в SimSpaceGravityDirection значение TransformWorldVectorToSimSpace(Output, FVector(0.0f, 0.0f, -1.0f))
1162     Выходит из ближайшего цикла или switch — break;
1164   Ветка ETeleportType::TeleportPhysics
1167     Записывает в ExternalForce значение FVector::ZeroVector
1170     Перебор — for (const int32& BodyIndex : ActiveBoneIndices)
1172       Объявляет — FAnimPhysRigidBody& Body = Bodies[BodyIndex].RigidBody.PhysBody;
1175       Объявляет — FTransform BodyTransform(Body.Pose.Orientation, Body.Pose.Position - Body.Pose.Orientation.RotateVector(PhysicsBodyDefinitions[BodyIndex].LocalJointOffset));
1176       Записывает в BodyTransform значение GetComponentSpaceTransformFromSimSpace(SimulationSpace, Output, BodyTransform, PreviousCompWorldSpaceTM, PreviousActorWorldSpaceTM)
1179       Записывает в BodyTransform значение GetSimSpaceTransformFromComponentSpace(SimulationSpace, Output, BodyTransform)
1181       Записывает в Body.Pose.Orientation значение BodyTransform.GetRotation()
1182       Записывает в Body.PreviousOrientation значение Body.Pose.Orientation
1183       Записывает в Body.NextOrientation значение Body.Pose.Orientation
1185       Записывает в Body.Pose.Position значение BodyTransform.GetTranslation() + Body.Pose.Orientation.RotateVector(PhysicsBodyDefinitions[BodyIndex].LocalJointOffset)
1188     Выходит из ближайшего цикла или switch — break;
1191 Записывает в InitTeleportType значение ETeleportType::None
1192 Записывает в PreviousCompWorldSpaceTM значение Output.AnimInstanceProxy->GetComponentTransform()
1193 Записывает в PreviousActorWorldSpaceTM значение Output.AnimInstanceProxy->GetActorTransform()
1195 Записывает в PreviousSimSpaceTM значение GetSimToWorldSpaceTransform(SimulationSpace != AnimPhysSimSpaceType::World ? SimulationSpace : AnimPhysSimSpaceType::Component, Output)
```

<a id="sym-1164620"></a>

## FAnimNode_AnimDynamics::TermPhysics

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_AnimDynamics.cpp, строка 1198 · function

```
void FAnimNode_AnimDynamics::TermPhysics()
```

AST · строки 1198–1213

```
1200 Вызывает Bodies.Reset()
1201 Вызывает LinearLimits.Reset()
1202 Вызывает AngularLimits.Reset()
1203 Вызывает Springs.Reset()
1204 Вызывает ActiveBoneIndices.Reset()
1205 Вызывает PhysicsBodyJointOffsets.Reset()
1206 Вызывает ConstraintOffsets.Reset()
1207 Вызывает BodiesToReset.Reset()
1209 Перебор — for (FAnimPhysBodyDefinition& PhysicsBodyDef : PhysicsBodyDefinitions)
1211   Записывает в PhysicsBodyDef.BoundBone.BoneIndex значение INDEX_NONE
```

<a id="sym-1164621"></a>

## FAnimNode_AnimDynamics::UpdateLimits

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_AnimDynamics.cpp, строка 1215 · function

```
void FAnimNode_AnimDynamics::UpdateLimits(FComponentSpacePoseContext & Output)
```

AST · строки 1215–1378

```
1217 Вызывает CONDITIONAL_SCOPE_CYCLE_COUNTER(STAT_AnimDynamicsLimitUpdate, FAnimPhys::bEnableDetailedStats)
1219 Объявляет — const bool bShouldTestForBoneTransformScaleChange = CVarUpdateBodiesOnScaleChange.GetValueOnAnyThread();
1222 Вызывает LinearLimits.Empty(LinearLimits.Num())
1223 Вызывает AngularLimits.Empty(AngularLimits.Num())
1224 Вызывает Springs.Empty(Springs.Num())
1226 Объявляет — const FBoneContainer& BoneContainer = Output.Pose.GetPose().GetBoneContainer();
1228 Объявляет — const bool bShouldScale = SimulationSpace == AnimPhysSimSpaceType::World && !CVarDisableWorldSpace.GetValueOnAnyThread() && CVarEnableScaling.GetValueOnAnyThread();
1229 Объявляет — const bool bScaleSprings = bShouldScale && CVarScaleWorldSpaceSprings.GetValueOnAnyThread();
1231 Перебор — for(int32 ActiveIndex : ActiveBoneIndices)
1233   Объявляет — const FAnimPhysBodyDefinition& PhysicsBodyDef = PhysicsBodyDefinitions[ActiveIndex];
1234   Объявляет — const FBoneReference& CurrentBoneRef = PhysicsBodyDef.BoundBone;
1237   Если (!CurrentBoneRef.IsValidToEvaluate(BoneContainer))
1239     Переходит к следующей итерации — continue;
1242   Объявляет — FAnimPhysLinkedBody& ChainBody = Bodies[ActiveIndex];
1243   Объявляет — FAnimPhysRigidBody& RigidBody = Bodies[ActiveIndex].RigidBody.PhysBody;
1245   Объявляет — FAnimPhysRigidBody* PrevBody = nullptr;
1246   Если (ChainBody.ParentBody)
1248     Записывает в PrevBody значение &ChainBody.ParentBody->PhysBody
1252   Объявляет — FCompactPoseBoneIndex BoneIndex = CurrentBoneRef.GetCompactPoseIndex(BoneContainer);
1254   Объявляет — FTransform BoundBoneComponentSpaceTransform = Output.Pose.GetComponentSpaceTransform(BoneIndex);
1255   Объявляет — FTransform BoundBoneTransform = GetSimSpaceTransformFromComponentSpace(SimulationSpace, Output, BoundBoneComponentSpaceTransform);
1257   Если (bShouldTestForBoneTransformScaleChange && !bShouldUpdateBodiesOnScaleChange)
1260     Записывает в bShouldUpdateBodiesOnScaleChange значение RigidBody.Pose.Scale != BoundBoneComponentSpaceTransform.GetScale3D().GetAbsMin()
1263   Объявляет — FTransform ShapeTransform = BoundBoneTransform;
1265   Если (PrevBody)
1267     Записывает в ShapeTransform значение FTransform(FQuat::Identity, ConstraintOffsets[ActiveIndex].Body0Offset * (bShouldScale ? PrevBody->Pose.Scale : 1))
1271   Объявляет — const FVector Body1JointOffset = ConstraintOffsets[ActiveIndex].Body1Offset * (bShouldScale ? RigidBody.Pose.Scale : 1);
1273   Если (PhysicsBodyDef.ConstraintSetup.bLinearFullyLocked)
1276     Вызывает FAnimPhys::ConstrainPositionNailed(NextTimeStep, LinearLimits, PrevBody, ShapeTransform.GetTranslation(), &RigidBody, Body1JointOffset)
1278   Иначе
1280     Если (PhysicsBodyDef.ConstraintSetup.LinearXLimitType != AnimPhysLinearConstraintType::Free)
1282       Вызывает FAnimPhys::ConstrainAlongDirection(NextTimeStep, LinearLimits, PrevBody, ShapeTransform.GetTranslation(), &RigidBody, Body1JointOffset, ShapeTransform.GetRotation().GetAxisX(), FVector2D(PhysicsBodyDef.ConstraintSetup.LinearAxesMin.X, PhysicsBodyDef.ConstraintSetup.LinearAxesMax.X))
1285     Если (PhysicsBodyDef.ConstraintSetup.LinearYLimitType != AnimPhysLinearConstraintType::Free)
1287       Вызывает FAnimPhys::ConstrainAlongDirection(NextTimeStep, LinearLimits, PrevBody, ShapeTransform.GetTranslation(), &RigidBody, Body1JointOffset, ShapeTransform.GetRotation().GetAxisY(), FVector2D(PhysicsBodyDef.ConstraintSetup.LinearAxesMin.Y, PhysicsBodyDef.ConstraintSetup.LinearAxesMax.Y))
1290     Если (PhysicsBodyDef.ConstraintSetup.LinearZLimitType != AnimPhysLinearConstraintType::Free)
1292       Вызывает FAnimPhys::ConstrainAlongDirection(NextTimeStep, LinearLimits, PrevBody, ShapeTransform.GetTranslation(), &RigidBody, Body1JointOffset, ShapeTransform.GetRotation().GetAxisZ(), FVector2D(PhysicsBodyDef.ConstraintSetup.LinearAxesMin.Z, PhysicsBodyDef.ConstraintSetup.LinearAxesMax.Z))
1296   Если (PhysicsBodyDef.ConstraintSetup.AngularConstraintType == AnimPhysAngularConstraintType::Angular)
1298     Ветка препроцессора — #if WITH_EDITOR
1300       Если (PhysicsBodyDef.ConstraintSetup.AngularLimitsMin.X > PhysicsBodyDef.ConstraintSetup.AngularLimitsMax.X || PhysicsBodyDef.ConstraintSetup.AngularLimitsMin.Y > PhysicsBodyDef.ConstraintSetup.AngularLimitsMax.Y || PhysicsBodyDef.ConstraintSetup.AngularLimitsMin.Z > PhysicsBodyDef.ConstraintSetup.AngularLimitsMax.Z)
1304         Вызывает UE_LOGF(LogAnimation, Warning, "AnimDynamics: Min/Max angular limits for bone %ls incorrect, at least one min axis value is greater than the corresponding max.", *BoundBone.BoneName.ToString())
1309     Вызывает FAnimPhys::ConstrainAngularRange(NextTimeStep, AngularLimits, PrevBody, &RigidBody, ShapeTransform.GetRotation(), PhysicsBodyDef.ConstraintSetup.TwistAxis, PhysicsBodyDef.ConstraintSetup.AngularLimitsMin, PhysicsBodyDef.ConstraintSetup.AngularLimitsMax, bOverrideAngularBias ? AngularBiasOverride : AnimPhysicsConstants::JointBiasFactor)
1311   Иначе
1313     Вызывает FAnimPhys::ConstrainConeAngle(NextTimeStep, AngularLimits, PrevBody, BoundBoneTransform.GetRotation().GetAxisX(), &RigidBody, FVector(1.0f, 0.0f, 0.0f), PhysicsBodyDef.ConstraintSetup.ConeAngle, bOverrideAngularBias ? AngularBiasOverride : AnimPhysicsConstants::JointBiasFactor)
1316   Если (PlanarLimits.Num() > 0 && bUsePlanarLimit)
1318     Перебор — for(FAnimPhysPlanarLimit& PlanarLimit : PlanarLimits)
1320       Объявляет — FTransform LimitPlaneTransform = PlanarLimit.PlaneTransform;
1321       Если (PlanarLimit.DrivingBone.IsValidToEvaluate(BoneContainer))
1323         Объявляет — FCompactPoseBoneIndex DrivingBoneIndex = PlanarLimit.DrivingBone.GetCompactPoseIndex(BoneContainer);
1325         Объявляет — FTransform DrivingBoneTransform = GetBoneTransformInSimSpace(Output, DrivingBoneIndex);
1327         Обновляет LimitPlaneTransform операцией *= с DrivingBoneTransform
1330       Вызывает FAnimPhys::ConstrainPlanar(NextTimeStep, LinearLimits, &RigidBody, LimitPlaneTransform)
1334   Если (SphericalLimits.Num() > 0 && bUseSphericalLimits)
1336     Перебор — for(FAnimPhysSphericalLimit& SphericalLimit : SphericalLimits)
1338       Объявляет — FTransform SphereTransform = FTransform::Identity;
1339       Вызывает SphereTransform.SetTranslation(SphericalLimit.SphereLocalOffset)
1341       Если (SphericalLimit.DrivingBone.IsValidToEvaluate(BoneContainer))
1343         Объявляет — FCompactPoseBoneIndex DrivingBoneIndex = SphericalLimit.DrivingBone.GetCompactPoseIndex(BoneContainer);
1345         Объявляет — FTransform DrivingBoneTransform = GetBoneTransformInSimSpace(Output, DrivingBoneIndex);
1347         Обновляет SphereTransform операцией *= с DrivingBoneTransform
1350       Выбор ветви — switch(SphericalLimit.LimitType)
1352         Ветка ESphericalLimitType::Inner
1353           Вызывает FAnimPhys::ConstrainSphericalInner(NextTimeStep, LinearLimits, &RigidBody, SphereTransform, SphericalLimit.LimitRadius * (bShouldScale ? RigidBody.Pose.Scale : 1))
1354           Выходит из ближайшего цикла или switch — break;
1355         Ветка ESphericalLimitType::Outer
1356           Вызывает FAnimPhys::ConstrainSphericalOuter(NextTimeStep, LinearLimits, &RigidBody, SphereTransform, SphericalLimit.LimitRadius * (bShouldScale ? RigidBody.Pose.Scale : 1))
1357           Выходит из ближайшего цикла или switch — break;
1358         Ветка default
1359           Выходит из ближайшего цикла или switch — break;
1365   Если (bAngularSpring || bLinearSpring)
1367     Вызывает FAnimPhys::CreateSpring(Springs, PrevBody, ShapeTransform.GetTranslation(), &RigidBody, FVector::ZeroVector)
1368     Объявляет — FAnimPhysSpring& NewSpring = Springs.Last();
1369     Записывает в NewSpring.SpringConstantLinear значение LinearSpringConstant * (bScaleSprings ? RigidBody.Pose.Scale : 1)
1370     Записывает в NewSpring.SpringConstantAngular значение AngularSpringConstant * (bScaleSprings ? RigidBody.Pose.Scale * RigidBody.Pose.Scale * RigidBody.Pose.Scale : 1)
1371     Записывает в NewSpring.AngularTarget значение PhysicsBodyDef.ConstraintSetup.AngularTarget.GetSafeNormal()
1372     Записывает в NewSpring.AngularTargetAxis значение PhysicsBodyDef.ConstraintSetup.AngularTargetAxis
1373     Записывает в NewSpring.TargetOrientationOffset значение ShapeTransform.GetRotation()
1374     Записывает в NewSpring.bApplyAngular значение bAngularSpring
1375     Записывает в NewSpring.bApplyLinear значение bLinearSpring
```

<a id="sym-1164622"></a>

## FAnimNode_AnimDynamics::PreUpdate

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_AnimDynamics.cpp, строка 1380 · function

```
void FAnimNode_AnimDynamics::PreUpdate(const UAnimInstance * InAnimInstance)
```

AST · строки 1380–1454

```
1383 Если (CVarEnableDynamics.GetValueOnAnyThread() == 0)
1385   Завершает вызов без значения
1388 Если (!InAnimInstance)
1391   Завершает вызов без значения
1394 Объявляет — const USkeletalMeshComponent* SkelComp = InAnimInstance->GetSkelMeshComponent();
1396 Если (!SkelComp || !SkelComp->GetWorld())
1399   Завершает вызов без значения
1402 Записывает в bEnabled значение SkelComp->GetAllowAnimDynamicsAnimNode()
1404 Объявляет — const UWorld* World = SkelComp->GetWorld();
1406 Если (CVarEnableWind.GetValueOnAnyThread() == 1 && bEnableWind)
1408   Вызывает CONDITIONAL_SCOPE_CYCLE_COUNTER(STAT_AnimDynamicsWindData, FAnimPhys::bEnableDetailedStats)
1410   Перебор — for(FAnimPhysRigidBody* Body : BaseBodyPtrs)
1412     Записывает в Body->bWindEnabled значение bEnableWind
1414     Если (Body->bWindEnabled && World->Scene)
1416       Объявляет — FSceneInterface* Scene = World->Scene;
1419       Объявляет — float WindMinGust;
1420       Объявляет — float WindMaxGust;
1423       Записывает в Body->bWindEnabled значение true
1424       Вызывает Scene->GetWindParameters_GameThread(SkelComp->GetComponentTransform().TransformPosition(Body->Pose.Position), Body->WindData.WindDirection, Body->WindData.WindSpeed, WindMinGust, WindMaxGust)
1426       Записывает в Body->WindData.WindDirection значение SkelComp->GetComponentTransform().Inverse().TransformVector(Body->WindData.WindDirection)
1427       Записывает в Body->WindData.WindAdaption значение FMath::FRandRange(0.0f, 2.0f)
1428       Записывает в Body->WindData.BodyWindScale значение WindScale
1432 Иначе
1432   Если (bWindWasEnabled)
1434     Вызывает CONDITIONAL_SCOPE_CYCLE_COUNTER(STAT_AnimDynamicsWindData, FAnimPhys::bEnableDetailedStats)
1436     Записывает в bWindWasEnabled значение false
1437     Перебор — for(FAnimPhysRigidBody* Body : BaseBodyPtrs)
1439       Записывает в Body->bWindEnabled значение false
1443 Ветка препроцессора — #if ENABLE_ANIM_DRAW_DEBUG
1444   Записывает в FilteredBoneIndex значение INDEX_NONE
1445   Если (SkelComp)
1447     Объявляет — FString FilteredBoneName = CVarDebugBone.GetValueOnGameThread();
1448     Если (FilteredBoneName.Len() > 0)
1450       Записывает в FilteredBoneIndex значение SkelComp->GetBoneIndex(FName(*FilteredBoneName))
```

<a id="sym-1164623"></a>

## FAnimNode_AnimDynamics::GetLODThreshold

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_AnimDynamics.cpp, строка 1456 · function

```
int32 FAnimNode_AnimDynamics::GetLODThreshold() const
```

AST · строки 1456–1473

```
1458 Если (CVarLODThreshold.GetValueOnAnyThread() != -1)
1460   Если (LODThreshold != -1)
1462     Возвращает FMath::Min(LODThreshold, CVarLODThreshold.GetValueOnAnyThread())
1464   Иначе
1466     Возвращает CVarLODThreshold.GetValueOnAnyThread()
1469 Иначе
1471   Возвращает LODThreshold
```

<a id="sym-1164624"></a>

## FAnimNode_AnimDynamics::GetBoneTransformInSimSpace

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_AnimDynamics.cpp, строка 1475 · function

```
FTransform FAnimNode_AnimDynamics::GetBoneTransformInSimSpace(FComponentSpacePoseContext & Output,const FCompactPoseBoneIndex & BoneIndex) const
```

AST · строки 1475–1480

```
1477 Объявляет — FTransform Transform = Output.Pose.GetComponentSpaceTransform(BoneIndex);
1479 Возвращает GetSimSpaceTransformFromComponentSpace(SimulationSpace, Output, Transform)
```

<a id="sym-1164625"></a>

## FAnimNode_AnimDynamics::GetComponentSpaceTransformFromSimSpace

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_AnimDynamics.cpp, строка 1482 · function

```
FTransform FAnimNode_AnimDynamics::GetComponentSpaceTransformFromSimSpace(AnimPhysSimSpaceType SimSpace,FComponentSpacePoseContext & Output,const FTransform & InSimTransform) const
```

AST · строки 1482–1485

```
1484 Возвращает GetComponentSpaceTransformFromSimSpace(SimSpace, Output, InSimTransform, Output.AnimInstanceProxy->GetComponentTransform(), Output.AnimInstanceProxy->GetActorTransform())
```

<a id="sym-1164626"></a>

## FAnimNode_AnimDynamics::GetComponentSpaceTransformFromSimSpace

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_AnimDynamics.cpp, строка 1487 · function

```
FTransform FAnimNode_AnimDynamics::GetComponentSpaceTransformFromSimSpace(AnimPhysSimSpaceType SimSpace,FComponentSpacePoseContext & Output,const FTransform & InSimTransform,const FTransform & InCompWorldSpaceTM,const FTransform & InActorWorldSpaceTM) const
```

AST · строки 1487–1546

```
1489 Объявляет — FTransform OutTransform = InSimTransform;
1491 Если (SimSpace == AnimPhysSimSpaceType::World && CVarDisableWorldSpace.GetValueOnAnyThread())
1493   Записывает в SimSpace значение AnimPhysSimSpaceType::Component
1496 Выбор ветви — switch(SimSpace)
1499   Ветка AnimPhysSimSpaceType::Component
1501     Выходит из ближайшего цикла или switch — break;
1504   Ветка AnimPhysSimSpaceType::Actor
1506     Объявляет — FTransform WorldTransform(OutTransform * InActorWorldSpaceTM);
1507     Вызывает WorldTransform.SetToRelativeTransform(InCompWorldSpaceTM)
1508     Записывает в OutTransform значение WorldTransform
1510     Выходит из ближайшего цикла или switch — break;
1513   Ветка AnimPhysSimSpaceType::RootRelative
1515     Объявляет — const FBoneContainer& RequiredBones = Output.Pose.GetPose().GetBoneContainer();
1517     Объявляет — FCompactPoseBoneIndex RootBoneCompactIndex(0);
1519     Объявляет — FTransform RelativeBoneTransform = Output.Pose.GetComponentSpaceTransform(RootBoneCompactIndex);
1520     Записывает в OutTransform значение OutTransform * RelativeBoneTransform
1522     Выходит из ближайшего цикла или switch — break;
1525   Ветка AnimPhysSimSpaceType::BoneRelative
1527     Объявляет — const FBoneContainer& RequiredBones = Output.Pose.GetPose().GetBoneContainer();
1528     Если (RelativeSpaceBone.IsValidToEvaluate(RequiredBones))
1530       Объявляет — FTransform RelativeBoneTransform = Output.Pose.GetComponentSpaceTransform(RelativeSpaceBone.GetCompactPoseIndex(RequiredBones));
1531       Записывает в OutTransform значение OutTransform * RelativeBoneTransform
1534     Выходит из ближайшего цикла или switch — break;
1536   Ветка AnimPhysSimSpaceType::World
1538     Обновляет OutTransform операцией *= с InCompWorldSpaceTM.Inverse()
1541   Ветка default
1542     Выходит из ближайшего цикла или switch — break;
1545 Возвращает OutTransform
```

<a id="sym-1164627"></a>

## FAnimNode_AnimDynamics::GetComponentSpaceTransformFromSimSpace

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_AnimDynamics.cpp, строка 1548 · function

```
FTransform FAnimNode_AnimDynamics::GetComponentSpaceTransformFromSimSpace(AnimPhysSimSpaceType SimSpace,const USkeletalMeshComponent * const SkelComp,const FTransform & InSimTransform) const
```

AST · строки 1548–1568

```
1550 Объявляет — FTransform OutTransformCS = InSimTransform;
1552 Вызывает check(SkelComp)
1553 Если (SkelComp)
1555   Если (SimSpace == AnimPhysSimSpaceType::RootRelative)
1557     Объявляет — const FTransform RelativeBoneTransform = SkelComp->GetBoneTransform(0);
1558     Записывает в OutTransformCS значение InSimTransform * RelativeBoneTransform
1560   Иначе
1560     Если (SimSpace == AnimPhysSimSpaceType::BoneRelative)
1562       Объявляет — const FTransform RelativeBoneTransform = SkelComp->GetBoneTransform(SkelComp->GetBoneIndex(RelativeSpaceBone.BoneName));
1563       Записывает в OutTransformCS значение InSimTransform * RelativeBoneTransform
1567 Возвращает OutTransformCS
```

<a id="sym-1164628"></a>

## FAnimNode_AnimDynamics::GetSimSpaceTransformFromComponentSpace

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_AnimDynamics.cpp, строка 1570 · function

```
FTransform FAnimNode_AnimDynamics::GetSimSpaceTransformFromComponentSpace(AnimPhysSimSpaceType SimSpace,FComponentSpacePoseContext & Output,const FTransform & InComponentTransform) const
```

AST · строки 1570–1631

```
1572 Объявляет — FTransform ResultTransform = InComponentTransform;
1574 Если (SimSpace == AnimPhysSimSpaceType::World && CVarDisableWorldSpace.GetValueOnAnyThread())
1576   Записывает в SimSpace значение AnimPhysSimSpaceType::Component
1579 Выбор ветви — switch(SimSpace)
1582   Ветка AnimPhysSimSpaceType::Component
1584     Выходит из ближайшего цикла или switch — break;
1587   Ветка AnimPhysSimSpaceType::Actor
1589     Объявляет — FTransform WorldTransform = ResultTransform * Output.AnimInstanceProxy->GetComponentTransform();
1590     Вызывает WorldTransform.SetToRelativeTransform(Output.AnimInstanceProxy->GetActorTransform())
1591     Записывает в ResultTransform значение WorldTransform
1593     Выходит из ближайшего цикла или switch — break;
1596   Ветка AnimPhysSimSpaceType::RootRelative
1598     Объявляет — const FBoneContainer& RequiredBones = Output.Pose.GetPose().GetBoneContainer();
1600     Объявляет — FCompactPoseBoneIndex RootBoneCompactIndex(0);
1602     Объявляет — FTransform RelativeBoneTransform = Output.Pose.GetComponentSpaceTransform(RootBoneCompactIndex);
1603     Записывает в ResultTransform значение ResultTransform.GetRelativeTransform(RelativeBoneTransform)
1605     Выходит из ближайшего цикла или switch — break;
1608   Ветка AnimPhysSimSpaceType::BoneRelative
1610     Объявляет — const FBoneContainer& RequiredBones = Output.Pose.GetPose().GetBoneContainer();
1611     Если (RelativeSpaceBone.IsValidToEvaluate(RequiredBones))
1613       Объявляет — FTransform RelativeBoneTransform = Output.Pose.GetComponentSpaceTransform(RelativeSpaceBone.GetCompactPoseIndex(RequiredBones));
1614       Записывает в ResultTransform значение ResultTransform.GetRelativeTransform(RelativeBoneTransform)
1617     Выходит из ближайшего цикла или switch — break;
1620   Ветка AnimPhysSimSpaceType::World
1623     Обновляет ResultTransform операцией *= с Output.AnimInstanceProxy->GetComponentTransform()
1626   Ветка default
1627     Выходит из ближайшего цикла или switch — break;
1630 Возвращает ResultTransform
```

<a id="sym-1164629"></a>

## FAnimNode_AnimDynamics::TransformWorldVectorToSimSpace

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_AnimDynamics.cpp, строка 1633 · function

```
FVector FAnimNode_AnimDynamics::TransformWorldVectorToSimSpace(FComponentSpacePoseContext & Output,const FVector & InVec) const
```

AST · строки 1633–1694

```
1635 Объявляет — FVector OutVec = InVec;
1638 Если (SimulationSpace == AnimPhysSimSpaceType::World && CVarDisableWorldSpace.GetValueOnAnyThread())
1640   Записывает в OutVec значение Output.AnimInstanceProxy->GetComponentTransform().InverseTransformVectorNoScale(OutVec)
1643 Выбор ветви — switch(SimulationSpace)
1645   Ветка AnimPhysSimSpaceType::Component
1647     Записывает в OutVec значение Output.AnimInstanceProxy->GetComponentTransform().InverseTransformVectorNoScale(OutVec)
1649     Выходит из ближайшего цикла или switch — break;
1652   Ветка AnimPhysSimSpaceType::Actor
1654     Записывает в OutVec значение Output.AnimInstanceProxy->GetActorTransform().InverseTransformVectorNoScale(OutVec)
1656     Выходит из ближайшего цикла или switch — break;
1659   Ветка AnimPhysSimSpaceType::RootRelative
1661     Объявляет — const FBoneContainer& RequiredBones = Output.Pose.GetPose().GetBoneContainer();
1663     Объявляет — FCompactPoseBoneIndex RootBoneCompactIndex(0);
1665     Объявляет — FTransform RelativeBoneTransform = Output.Pose.GetComponentSpaceTransform(RootBoneCompactIndex);
1666     Записывает в RelativeBoneTransform значение Output.AnimInstanceProxy->GetComponentTransform() * RelativeBoneTransform
1667     Записывает в OutVec значение RelativeBoneTransform.InverseTransformVectorNoScale(OutVec)
1669     Выходит из ближайшего цикла или switch — break;
1672   Ветка AnimPhysSimSpaceType::BoneRelative
1674     Объявляет — const FBoneContainer& RequiredBones = Output.Pose.GetPose().GetBoneContainer();
1675     Если (RelativeSpaceBone.IsValidToEvaluate(RequiredBones))
1677       Объявляет — FTransform RelativeBoneTransform = Output.Pose.GetComponentSpaceTransform(RelativeSpaceBone.GetCompactPoseIndex(RequiredBones));
1678       Записывает в RelativeBoneTransform значение Output.AnimInstanceProxy->GetComponentTransform() * RelativeBoneTransform
1679       Записывает в OutVec значение RelativeBoneTransform.InverseTransformVectorNoScale(OutVec)
1682     Выходит из ближайшего цикла или switch — break;
1684   Ветка AnimPhysSimSpaceType::World
1686     Выходит из ближайшего цикла или switch — break;
1689   Ветка default
1690     Выходит из ближайшего цикла или switch — break;
1693 Возвращает OutVec
```

<a id="sym-1164630"></a>

## FAnimNode_AnimDynamics::TransformWorldVectorToSimSpaceScaled

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_AnimDynamics.cpp, строка 1696 · function

```
FVector FAnimNode_AnimDynamics::TransformWorldVectorToSimSpaceScaled(FComponentSpacePoseContext & Output,const FVector & InVec) const
```

AST · строки 1696–1757

```
1698 Объявляет — FVector OutVec = InVec;
1701 Если (SimulationSpace == AnimPhysSimSpaceType::World && CVarDisableWorldSpace.GetValueOnAnyThread())
1703   Записывает в OutVec значение Output.AnimInstanceProxy->GetComponentTransform().InverseTransformVector(OutVec)
1706 Выбор ветви — switch (SimulationSpace)
1708   Ветка AnimPhysSimSpaceType::Component
1710     Записывает в OutVec значение Output.AnimInstanceProxy->GetComponentTransform().InverseTransformVector(OutVec)
1712     Выходит из ближайшего цикла или switch — break;
1715   Ветка AnimPhysSimSpaceType::Actor
1717     Записывает в OutVec значение Output.AnimInstanceProxy->GetActorTransform().InverseTransformVector(OutVec)
1719     Выходит из ближайшего цикла или switch — break;
1722   Ветка AnimPhysSimSpaceType::RootRelative
1724     Объявляет — const FBoneContainer& RequiredBones = Output.Pose.GetPose().GetBoneContainer();
1726     Объявляет — FCompactPoseBoneIndex RootBoneCompactIndex(0);
1728     Объявляет — FTransform RelativeBoneTransform = Output.Pose.GetComponentSpaceTransform(RootBoneCompactIndex);
1729     Записывает в RelativeBoneTransform значение Output.AnimInstanceProxy->GetComponentTransform() * RelativeBoneTransform
1730     Записывает в OutVec значение RelativeBoneTransform.InverseTransformVector(OutVec)
1732     Выходит из ближайшего цикла или switch — break;
1735   Ветка AnimPhysSimSpaceType::BoneRelative
1737     Объявляет — const FBoneContainer& RequiredBones = Output.Pose.GetPose().GetBoneContainer();
1738     Если (RelativeSpaceBone.IsValidToEvaluate(RequiredBones))
1740       Объявляет — FTransform RelativeBoneTransform = Output.Pose.GetComponentSpaceTransform(RelativeSpaceBone.GetCompactPoseIndex(RequiredBones));
1741       Записывает в RelativeBoneTransform значение Output.AnimInstanceProxy->GetComponentTransform() * RelativeBoneTransform
1742       Записывает в OutVec значение RelativeBoneTransform.InverseTransformVector(OutVec)
1745     Выходит из ближайшего цикла или switch — break;
1747   Ветка AnimPhysSimSpaceType::World
1749     Выходит из ближайшего цикла или switch — break;
1752   Ветка default
1753     Выходит из ближайшего цикла или switch — break;
1756 Возвращает OutVec
```

<a id="sym-1164631"></a>

## FAnimNode_AnimDynamics::ConvertSimulationSpace

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_AnimDynamics.cpp, строка 1759 · function

```
void FAnimNode_AnimDynamics::ConvertSimulationSpace(FComponentSpacePoseContext & Output,AnimPhysSimSpaceType From,AnimPhysSimSpaceType To) const
```

AST · строки 1759–1800

```
1761 Объявляет — const int bScalingSupportEnabled = CVarEnableScaling.GetValueOnAnyThread();
1762 Объявляет — const bool bWorldDisabled = CVarDisableWorldSpace.GetValueOnAnyThread();
1764 Цикл — for(int Idx = 0; Idx < BaseBodyPtrs.Num(); Idx++)
1766   Объявляет — FAnimPhysRigidBody* Body = BaseBodyPtrs[Idx];
1767   Если (!Body)
1769     Переходит к следующей итерации — continue;
1773   Объявляет — FTransform BodyTransform(Body->Pose.Orientation, Body->Pose.Position, FVector(Body->Pose.Scale));
1775   Записывает в BodyTransform значение GetComponentSpaceTransformFromSimSpace(LastSimSpace, Output, BodyTransform)
1777   Записывает в BodyTransform значение GetSimSpaceTransformFromComponentSpace(SimulationSpace, Output, BodyTransform)
1780   Записывает в Body->Pose.Orientation значение BodyTransform.GetRotation()
1781   Записывает в Body->Pose.Position значение BodyTransform.GetTranslation()
1783   Объявляет — float NewScale = BodyTransform.GetScale3D().GetAbsMin();
1784   Записывает в NewScale значение NewScale < UE_KINDA_SMALL_NUMBER ? UE_KINDA_SMALL_NUMBER : NewScale
1786   Если (bScalingSupportEnabled)
1788     Если (From == AnimPhysSimSpaceType::World && !bWorldDisabled && To != AnimPhysSimSpaceType::World)
1790       Вызывает UpdateBodyScaling(Idx, 1)
1792     Иначе
1792       Если (From != AnimPhysSimSpaceType::World && To == AnimPhysSimSpaceType::World && !bWorldDisabled)
1794         Вызывает UpdateBodyScaling(Idx, NewScale * Body->Pose.Scale)
1798   Записывает в Body->Pose.Scale значение NewScale
```

<a id="sym-1164632"></a>

## FAnimNode_AnimDynamics::ShouldDoPhysicsUpdate

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_AnimDynamics.cpp, строка 1802 · function

```
bool FAnimNode_AnimDynamics::ShouldDoPhysicsUpdate() const
```

AST · строки 1802–1812

```
1804 Ветка препроцессора — #if WITH_EDITOR
1805   Если (!bDoPhysicsUpdateInEditor)
1807     Возвращает false
1811 Возвращает bDoUpdate
```

<a id="sym-1164633"></a>

## FAnimNode_ApplyLimits::FAnimNode_ApplyLimits

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_ApplyLimits.cpp, строка 15 · function

```
FAnimNode_ApplyLimits::FAnimNode_ApplyLimits()
```

AST · строки 15–17

```
16 Пустое тело функции.
```

<a id="sym-1164634"></a>

## FAnimNode_ApplyLimits::GatherDebugData

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_ApplyLimits.cpp, строка 19 · function

```
void FAnimNode_ApplyLimits::GatherDebugData(FNodeDebugData & DebugData)
```

AST с фрагментами · строки 19–30

```
21 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(GatherDebugData)
22 Объявляет — FString DebugLine = DebugData.GetNodeName(this);
24 Обновляет DebugLine операцией += с "("
25 Вызывает AddDebugNodeData(DebugLine)
26 Обновляет DebugLine операцией += с FString::Printf(TEXT(")"))
27 Вызывает DebugData.AddDebugItem(DebugLine)
29 Вызывает ComponentPose.GatherDebugData(DebugData)
```

<a id="sym-1164635"></a>

## FAnimNode_ApplyLimits::EvaluateSkeletalControl_AnyThread

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_ApplyLimits.cpp, строка 33 · function

```
void FAnimNode_ApplyLimits::EvaluateSkeletalControl_AnyThread(FComponentSpacePoseContext & Output,TArray<FBoneTransform> & OutBoneTransforms)
```

AST с фрагментами · строки 33–85

```
35 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(EvaluateSkeletalControl_AnyThread)
36 Вызывает ANIM_MT_SCOPE_CYCLE_COUNTER_VERBOSE(ApplyLimits, !IsInGameThread())
38 Вызывает checkSlow(OutBoneTransforms.Num() == 0)
40 Объявляет — FPoseContext LocalPose0(Output.AnimInstanceProxy);
41 Объявляет — FPoseContext LocalPose1(Output.AnimInstanceProxy);
42 Вызывает FCSPose<FCompactPose>::ConvertComponentPosesToLocalPoses(Output.Pose, LocalPose0.Pose)
43 Вызывает FCSPose<FCompactPose>::ConvertComponentPosesToLocalPoses(Output.Pose, LocalPose1.Pose)
44 Записывает в LocalPose0.Curve значение Output.Curve
45 Записывает в LocalPose1.Curve значение Output.Curve
46 Записывает в LocalPose0.CustomAttributes значение Output.CustomAttributes
47 Записывает в LocalPose1.CustomAttributes значение Output.CustomAttributes
49 Объявляет — const FTransform ComponentTransform = Output.AnimInstanceProxy->GetComponentTransform();
50 Объявляет — const FBoneContainer& BoneContainer = LocalPose0.Pose.GetBoneContainer();
52 Объявляет — bool bAppliedLimit = false;
53 Объявляет — const int32 AngularLimitCount = AngularRangeLimits.Num();
54 Цикл — for (int32 AngularLimitIndex = 0; AngularLimitIndex < AngularLimitCount; ++AngularLimitIndex)
56   Объявляет — const FAngularRangeLimit& AngularLimit = AngularRangeLimits[AngularLimitIndex];
57   Объявляет — const FCompactPoseBoneIndex BoneIndex = AngularLimit.Bone.GetCompactPoseIndex(BoneContainer);
59   Объявляет — FTransform& BoneTransform = LocalPose0.Pose[BoneIndex];
61   Объявляет — const FTransform& RefBoneTransform = BoneContainer.GetRefPoseTransform(BoneIndex);
63   Объявляет — FQuat BoneRotation = BoneTransform.GetRotation();
64   Если (AnimationCore::ConstrainAngularRangeUsingEuler(BoneRotation, RefBoneTransform.GetRotation(), AngularLimit.LimitMin + AngularOffsets[AngularLimitIndex], AngularLimit.LimitMax + AngularOffsets[AngularLimitIndex]))
66     Вызывает BoneTransform.SetRotation(BoneRotation)
67     Записывает в bAppliedLimit значение true
71 Если (bAppliedLimit)
73   Объявляет — const float BlendWeight = FMath::Clamp<float>(ActualAlpha, 0.f, 1.f);
75   Объявляет — FPoseContext BlendedPose(Output.AnimInstanceProxy);
77   Объявляет — const FAnimationPoseData AnimationPoseData0(LocalPose0);
78   Объявляет — const FAnimationPoseData AnimationPoseData1(LocalPose1);
79   Объявляет — FAnimationPoseData BlendedAnimationPoseData(BlendedPose);
80   Вызывает FAnimationRuntime::BlendTwoPosesTogether(AnimationPoseData0, AnimationPoseData1, BlendWeight, BlendedAnimationPoseData)
82   Вызывает Output.Pose.InitPose(BlendedPose.Pose)
83   Записывает в Output.Curve значение BlendedPose.Curve
```

<a id="sym-1164636"></a>

## FAnimNode_ApplyLimits::IsValidToEvaluate

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_ApplyLimits.cpp, строка 87 · function

```
bool FAnimNode_ApplyLimits::IsValidToEvaluate(const USkeleton * Skeleton,const FBoneContainer & RequiredBones)
```

AST · строки 87–98

```
89 Перебор — for (FAngularRangeLimit& AngularLimit : AngularRangeLimits)
91   Если (AngularLimit.Bone.IsValidToEvaluate(RequiredBones))
93     Возвращает true
97 Возвращает false
```

<a id="sym-1164637"></a>

## FAnimNode_ApplyLimits::RecalcLimits

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_ApplyLimits.cpp, строка 100 · function

```
void FAnimNode_ApplyLimits::RecalcLimits()
```

AST · строки 100–103

```
102 Вызывает AngularOffsets.SetNumZeroed(AngularRangeLimits.Num())
```

<a id="sym-1164638"></a>

## FAnimNode_ApplyLimits::OnInitializeAnimInstance

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_ApplyLimits.cpp, строка 105 · function

```
void FAnimNode_ApplyLimits::OnInitializeAnimInstance(const FAnimInstanceProxy * InProxy,const UAnimInstance * InAnimInstance)
```

Передаёт управление RecalcLimits без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 105–108

```
107 Вызывает RecalcLimits()
```

<a id="sym-1164639"></a>

## FAnimNode_ApplyLimits::InitializeBoneReferences

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_ApplyLimits.cpp, строка 110 · function

```
void FAnimNode_ApplyLimits::InitializeBoneReferences(const FBoneContainer & RequiredBones)
```

AST с фрагментами · строки 110–119

```
112 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(InitializeBoneReferences)
113 Перебор — for (FAngularRangeLimit& AngularLimit : AngularRangeLimits)
115   Вызывает AngularLimit.Bone.Initialize(RequiredBones)
118 Вызывает RecalcLimits()
```

<a id="sym-1164640"></a>

## FAnimNode_BoneDrivenController::FAnimNode_BoneDrivenController

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_BoneDrivenController.cpp, строка 16 · function

```
FAnimNode_BoneDrivenController::FAnimNode_BoneDrivenController()
```

AST · строки 16–40

```
17 Инициализирует — : DrivingCurve(nullptr) , Multiplier(1.0f) , RangeMin(-1.0f) , RangeMax(1.0f) , RemappedMin(0.0f) , RemappedMax(1.0f) #if WITH_EDITORONLY_DATA , TargetComponent_DEPRECATED(EComponentType::None) #endif , DestinationMode(EDrivenDestinationMode::Bone) , ModificationMode(EDrivenBoneModificationMode::AddToInput) , SourceComponent(EComponentType::None) , bUseRange(false) , bAffectTargetTranslationX(false) , bAffectTargetTranslationY(false) , bAffectTargetTranslationZ(false) , bAffectTargetRotationX(false) , bAffectTargetRotationY(false) , bAffectTargetRotationZ(false) , bAffectTargetScaleX(false) , bAffectTargetScaleY(false) , bAffectTargetScaleZ(false)
39 Пустое тело функции.
```

<a id="sym-1164641"></a>

## FAnimNode_BoneDrivenController::GatherDebugData

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_BoneDrivenController.cpp, строка 42 · function

```
void FAnimNode_BoneDrivenController::GatherDebugData(FNodeDebugData & DebugData)
```

AST с фрагментами · строки 42–60

```
44 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(GatherDebugData)
45 Объявляет — FString DebugLine = DebugData.GetNodeName(this);
46 Обновляет DebugLine операцией += с "("
47 Вызывает AddDebugNodeData(DebugLine)
48 Если (DestinationMode == EDrivenDestinationMode::Bone)
50   Обновляет DebugLine операцией += с FString::Printf(TEXT("  DrivingBone: %s\nDrivenBone: %s"), *SourceBone.BoneName.ToString(), *TargetBone.BoneName.ToString())
52 Иначе
54   Обновляет DebugLine операцией += с FString::Printf(TEXT("  DrivingBone: %s\nDrivenParameter: %s"), *SourceBone.BoneName.ToString(), *ParameterName.ToString())
57 Вызывает DebugData.AddDebugItem(DebugLine)
59 Вызывает ComponentPose.GatherDebugData(DebugData)
```

<a id="sym-1164642"></a>

## FAnimNode_BoneDrivenController::EvaluateSkeletalControl_AnyThread

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_BoneDrivenController.cpp, строка 62 · function

```
void FAnimNode_BoneDrivenController::EvaluateSkeletalControl_AnyThread(FComponentSpacePoseContext & Output,TArray<FBoneTransform> & OutBoneTransforms)
```

AST с фрагментами · строки 62–191

```
64 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(EvaluateSkeletalControl_AnyThread)
65 Вызывает ANIM_MT_SCOPE_CYCLE_COUNTER_VERBOSE(BoneDrivenController, !IsInGameThread())
67 Вызывает check(OutBoneTransforms.Num() == 0)
70 Если (SourceComponent == EComponentType::None || DestinationMode != EDrivenDestinationMode::Bone)
72   Завершает вызов без значения
76 Объявляет — const FBoneContainer& BoneContainer = Output.Pose.GetPose().GetBoneContainer();
77 Объявляет — const FTransform& SourceRefPoseBoneTransform = BoneContainer.GetRefPoseArray()[SourceBone.BoneIndex];
78 Объявляет — const FTransform SourceCurrentBoneTransform = Output.Pose.GetLocalSpaceTransform(SourceBone.GetCompactPoseIndex(BoneContainer));
80 Объявляет — const double FinalDriverValue = ExtractSourceValue(SourceCurrentBoneTransform, SourceRefPoseBoneTransform);
84 Объявляет — const FCompactPoseBoneIndex TargetBoneIndex = TargetBone.GetCompactPoseIndex(BoneContainer);
86 Объявляет — const FTransform OriginalLocalTM = Output.Pose.GetLocalSpaceTransform(TargetBoneIndex);
87 Объявляет — FVector NewTrans(OriginalLocalTM.GetTranslation());
88 Объявляет — FVector NewScale(OriginalLocalTM.GetScale3D());
89 Объявляет — FQuat NewRot(OriginalLocalTM.GetRotation());
91 Если (ModificationMode == EDrivenBoneModificationMode::AddToInput)
94   Если (bAffectTargetTranslationX)
94     Обновляет NewTrans.X операцией += с FinalDriverValue
95   Если (bAffectTargetTranslationY)
95     Обновляет NewTrans.Y операцией += с FinalDriverValue
96   Если (bAffectTargetTranslationZ)
96     Обновляет NewTrans.Z операцией += с FinalDriverValue
98   Если (bAffectTargetRotationX || bAffectTargetRotationY || bAffectTargetRotationZ)
100     Объявляет — FVector NewRotDeltaEuler(ForceInitToZero);
101     Если (bAffectTargetRotationX)
101       Записывает в NewRotDeltaEuler.X значение FinalDriverValue
102     Если (bAffectTargetRotationY)
102       Записывает в NewRotDeltaEuler.Y значение FinalDriverValue
103     Если (bAffectTargetRotationZ)
103       Записывает в NewRotDeltaEuler.Z значение FinalDriverValue
104     Записывает в NewRot значение NewRot * FQuat::MakeFromEuler(NewRotDeltaEuler)
107   Если (bAffectTargetScaleX)
107     Обновляет NewScale.X операцией += с FinalDriverValue
108   Если (bAffectTargetScaleY)
108     Обновляет NewScale.Y операцией += с FinalDriverValue
109   Если (bAffectTargetScaleZ)
109     Обновляет NewScale.Z операцией += с FinalDriverValue
111 Иначе
111   Если (ModificationMode == EDrivenBoneModificationMode::ReplaceComponent)
114     Если (bAffectTargetTranslationX)
114       Записывает в NewTrans.X значение FinalDriverValue
115     Если (bAffectTargetTranslationY)
115       Записывает в NewTrans.Y значение FinalDriverValue
116     Если (bAffectTargetTranslationZ)
116       Записывает в NewTrans.Z значение FinalDriverValue
118     Если (bAffectTargetRotationX || bAffectTargetRotationY || bAffectTargetRotationZ)
120       Объявляет — FVector NewRotEuler(NewRot.Euler());
121       Если (bAffectTargetRotationX)
121         Записывает в NewRotEuler.X значение FinalDriverValue
122       Если (bAffectTargetRotationY)
122         Записывает в NewRotEuler.Y значение FinalDriverValue
123       Если (bAffectTargetRotationZ)
123         Записывает в NewRotEuler.Z значение FinalDriverValue
124       Записывает в NewRot значение FQuat::MakeFromEuler(NewRotEuler)
127     Если (bAffectTargetScaleX)
127       Записывает в NewScale.X значение FinalDriverValue
128     Если (bAffectTargetScaleY)
128       Записывает в NewScale.Y значение FinalDriverValue
129     Если (bAffectTargetScaleZ)
129       Записывает в NewScale.Z значение FinalDriverValue
131   Иначе
131     Если (ModificationMode == EDrivenBoneModificationMode::AddToRefPose)
133       Объявляет — const FTransform RefPoseTransform = Output.Pose.GetPose().GetRefPose(TargetBoneIndex);
136       Если (bAffectTargetTranslationX)
136         Записывает в NewTrans.X значение RefPoseTransform.GetTranslation().X + FinalDriverValue
137       Если (bAffectTargetTranslationY)
137         Записывает в NewTrans.Y значение RefPoseTransform.GetTranslation().Y + FinalDriverValue
138       Если (bAffectTargetTranslationZ)
138         Записывает в NewTrans.Z значение RefPoseTransform.GetTranslation().Z + FinalDriverValue
140       Если (bAffectTargetRotationX || bAffectTargetRotationY || bAffectTargetRotationZ)
142         Объявляет — const FVector RefPoseRotEuler(RefPoseTransform.GetRotation().Euler());
145         Объявляет — FVector SourceRotationEuler(NewRot.Euler());
146         Объявляет — FVector NewRotDeltaEuler(ForceInitToZero);
147         Если (bAffectTargetRotationX)
147           Записывает в SourceRotationEuler.X значение RefPoseRotEuler.X
147           Записывает в NewRotDeltaEuler.X значение FinalDriverValue
148         Если (bAffectTargetRotationY)
148           Записывает в SourceRotationEuler.Y значение RefPoseRotEuler.Y
148           Записывает в NewRotDeltaEuler.Y значение FinalDriverValue
149         Если (bAffectTargetRotationZ)
149           Записывает в SourceRotationEuler.Z значение RefPoseRotEuler.Z
149           Записывает в NewRotDeltaEuler.Z значение FinalDriverValue
152         Записывает в NewRot значение FQuat::MakeFromEuler(SourceRotationEuler) * FQuat::MakeFromEuler(NewRotDeltaEuler)
155       Если (bAffectTargetScaleX)
155         Записывает в NewScale.X значение RefPoseTransform.GetScale3D().X + FinalDriverValue
156       Если (bAffectTargetScaleY)
156         Записывает в NewScale.Y значение RefPoseTransform.GetScale3D().Y + FinalDriverValue
157       Если (bAffectTargetScaleZ)
157         Записывает в NewScale.Z значение RefPoseTransform.GetScale3D().Z + FinalDriverValue
159     Иначе
161       Вызывает ensureMsgf(false, TEXT("Unknown entry in EDrivenBoneModificationMode"))
164 Объявляет — const FTransform ModifiedLocalTM(NewRot, NewTrans, NewScale);
167 Объявляет — const FCompactPoseBoneIndex ParentIndex = Output.Pose.GetPose().GetParentBoneIndex(TargetBoneIndex);
169 Если (ParentIndex != INDEX_NONE)
171   Объявляет — const FTransform& ParentTM = Output.Pose.GetComponentSpaceTransform(ParentIndex);
173   Вызывает OutBoneTransforms.Add(FBoneTransform(TargetBoneIndex, ModifiedLocalTM * ParentTM))
175 Иначе
177   Вызывает OutBoneTransforms.Add(FBoneTransform(TargetBoneIndex, ModifiedLocalTM))
180 Ветка препроцессора — #if ANIM_TRACE_ENABLED
181   Вызывает TRACE_ANIM_NODE_VALUE(Output, TEXT("Driving Bone"), SourceBone.BoneName)
182   Если (DestinationMode == EDrivenDestinationMode::Bone)
184     Вызывает TRACE_ANIM_NODE_VALUE(Output, TEXT("Driven Bone"), TargetBone.BoneName)
186   Иначе
188     Вызывает TRACE_ANIM_NODE_VALUE(Output, TEXT("Driven Parameter"), ParameterName)
```

<a id="sym-1164643"></a>

## FAnimNode_BoneDrivenController::EvaluateComponentSpaceInternal

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_BoneDrivenController.cpp, строка 193 · function

```
void FAnimNode_BoneDrivenController::EvaluateComponentSpaceInternal(FComponentSpacePoseContext & Context)
```

AST с фрагментами · строки 193–214

```
195 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(EvaluateComponentSpaceInternal)
197 Если (SourceComponent == EComponentType::None || DestinationMode == EDrivenDestinationMode::Bone)
199   Завершает вызов без значения
203 Объявляет — const FBoneContainer& BoneContainer = Context.Pose.GetPose().GetBoneContainer();
204 Объявляет — const FTransform& SourceRefPoseBoneTransform = BoneContainer.GetRefPoseArray()[SourceBone.BoneIndex];
205 Объявляет — const FTransform SourceCurrentBoneTransform = Context.Pose.GetLocalSpaceTransform(SourceBone.GetCompactPoseIndex(BoneContainer));
207 Если (DestinationMode == EDrivenDestinationMode::MorphTarget || DestinationMode == EDrivenDestinationMode::MaterialParameter)
209   Объявляет — const double FinalDriverValue = ExtractSourceValue(SourceCurrentBoneTransform, SourceRefPoseBoneTransform);
212   Вызывает Context.Curve.Set(ParameterName, static_cast<float>(FinalDriverValue))
```

<a id="sym-1164644"></a>

## FAnimNode_BoneDrivenController::ExtractSourceValue

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_BoneDrivenController.cpp, строка 216 · function

```
const double FAnimNode_BoneDrivenController::ExtractSourceValue(const FTransform & InCurrentBoneTransform,const FTransform & InRefPoseBoneTransform)
```

AST · строки 216–263

```
219 Объявляет — double SourceValue = 0.0;
220 Если (SourceComponent < EComponentType::RotationX)
222   Объявляет — const FVector TranslationDiff = InCurrentBoneTransform.GetLocation() - InRefPoseBoneTransform.GetLocation();
223   Записывает в SourceValue значение TranslationDiff[(int32)(SourceComponent - EComponentType::TranslationX)]
225 Иначе
225   Если (SourceComponent < EComponentType::Scale)
227     Объявляет — const FVector RotationDiff = (InCurrentBoneTransform.GetRotation() * InRefPoseBoneTransform.GetRotation().Inverse()).Euler();
228     Записывает в SourceValue значение RotationDiff[(int32)(SourceComponent - EComponentType::RotationX)]
230   Иначе
230     Если (SourceComponent == EComponentType::Scale)
232       Объявляет — const FVector CurrentScale = InCurrentBoneTransform.GetScale3D();
233       Объявляет — const FVector RefScale = InRefPoseBoneTransform.GetScale3D();
234       Объявляет — const double ScaleDiff = FMath::Max3(CurrentScale[0], CurrentScale[1], CurrentScale[2]) - FMath::Max3(RefScale[0], RefScale[1], RefScale[2]);
235       Записывает в SourceValue значение ScaleDiff
237     Иначе
239       Объявляет — const FVector ScaleDiff = InCurrentBoneTransform.GetScale3D() - InRefPoseBoneTransform.GetScale3D();
240       Записывает в SourceValue значение ScaleDiff[(int32)(SourceComponent - EComponentType::ScaleX)]
244 Объявляет — double FinalDriverValue = SourceValue;
245 Если (DrivingCurve != nullptr)
248   Записывает в FinalDriverValue значение DrivingCurve->GetFloatValue(static_cast<float>(FinalDriverValue))
250 Иначе
253   Если (bUseRange)
255     Объявляет — const double ClampedAlpha = FMath::Clamp(FMath::GetRangePct(RangeMin, RangeMax, FinalDriverValue), 0.0, 1.0);
256     Записывает в FinalDriverValue значение FMath::Lerp(RemappedMin, RemappedMax, ClampedAlpha)
259   Обновляет FinalDriverValue операцией *= с Multiplier
262 Возвращает FinalDriverValue
```

<a id="sym-1164645"></a>

## FAnimNode_BoneDrivenController::IsValidToEvaluate

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_BoneDrivenController.cpp, строка 265 · function

```
bool FAnimNode_BoneDrivenController::IsValidToEvaluate(const USkeleton * Skeleton,const FBoneContainer & RequiredBones)
```

AST · строки 265–268

```
267 Возвращает SourceBone.IsValidToEvaluate(RequiredBones) && ( TargetBone.IsValidToEvaluate(RequiredBones) || DestinationMode != EDrivenDestinationMode::Bone )
```

<a id="sym-1164646"></a>

## FAnimNode_BoneDrivenController::ConvertTargetComponentToBits

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_BoneDrivenController.cpp, строка 272 · function

```
void FAnimNode_BoneDrivenController::ConvertTargetComponentToBits()
```

AST · строки 272–300

```
274 Выбор ветви — switch (TargetComponent_DEPRECATED)
276   Ветка EComponentType::TranslationX
277     Записывает в bAffectTargetTranslationX значение true
278     Выходит из ближайшего цикла или switch — break;
279   Ветка EComponentType::TranslationY
280     Записывает в bAffectTargetTranslationY значение true
281     Выходит из ближайшего цикла или switch — break;
282   Ветка EComponentType::TranslationZ
283     Записывает в bAffectTargetTranslationZ значение true
284     Выходит из ближайшего цикла или switch — break;
285   Ветка EComponentType::RotationX
286     Записывает в bAffectTargetRotationX значение true
287     Выходит из ближайшего цикла или switch — break;
288   Ветка EComponentType::RotationY
289     Записывает в bAffectTargetRotationY значение true
290     Выходит из ближайшего цикла или switch — break;
291   Ветка EComponentType::RotationZ
292     Записывает в bAffectTargetRotationZ значение true
293     Выходит из ближайшего цикла или switch — break;
294   Ветка EComponentType::Scale
295     Записывает в bAffectTargetScaleX значение true
296     Записывает в bAffectTargetScaleY значение true
297     Записывает в bAffectTargetScaleZ значение true
298     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1164647"></a>

## FAnimNode_BoneDrivenController::InitializeBoneReferences

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_BoneDrivenController.cpp, строка 304 · function

```
void FAnimNode_BoneDrivenController::InitializeBoneReferences(const FBoneContainer & RequiredBones)
```

AST с фрагментами · строки 304–309

```
306 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(InitializeBoneReferences)
307 Вызывает SourceBone.Initialize(RequiredBones)
308 Вызывает TargetBone.Initialize(RequiredBones)
```

<a id="sym-1164648"></a>

## FAnimNode_CCDIK::FAnimNode_CCDIK

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_CCDIK.cpp, строка 17 · function

```
FAnimNode_CCDIK::FAnimNode_CCDIK()
```

AST · строки 17–25

```
18 Инициализирует — : EffectorLocation(FVector::ZeroVector) , EffectorLocationSpace(BCS_ComponentSpace) , Precision(1.f) , MaxIterations(10) , bStartFromTail(true) , bEnableRotationLimit(false)
24 Пустое тело функции.
```

<a id="sym-1164649"></a>

## FAnimNode_CCDIK::GetCurrentLocation

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_CCDIK.cpp, строка 27 · function

```
FVector FAnimNode_CCDIK::GetCurrentLocation(FCSPose<FCompactPose> & MeshBases,const FCompactPoseBoneIndex & BoneIndex)
```

AST · строки 27–30

```
29 Возвращает MeshBases.GetComponentSpaceTransform(BoneIndex).GetLocation()
```

<a id="sym-1164650"></a>

## FAnimNode_CCDIK::GetTargetTransform

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_CCDIK.cpp, строка 32 · function

```
FTransform FAnimNode_CCDIK::GetTargetTransform(const FTransform & InComponentTransform,FCSPose<FCompactPose> & MeshBases,FBoneSocketTarget & InTarget,EBoneControlSpace Space,const FVector & InOffset)
```

AST · строки 32–48

```
34 Объявляет — FTransform OutTransform;
35 Если (Space == BCS_BoneSpace)
37   Записывает в OutTransform значение InTarget.GetTargetTransform(InOffset, MeshBases, InComponentTransform)
39 Иначе
43   Вызывает OutTransform.SetLocation(InOffset)
44   Вызывает FAnimationRuntime::ConvertBoneSpaceTransformToCS(InComponentTransform, MeshBases, OutTransform, InTarget.GetCompactPoseBoneIndex(), Space)
47 Возвращает OutTransform
```

<a id="sym-1164651"></a>

## FAnimNode_CCDIK::EvaluateSkeletalControl_AnyThread

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_CCDIK.cpp, строка 50 · function

```
void FAnimNode_CCDIK::EvaluateSkeletalControl_AnyThread(FComponentSpacePoseContext & Output,TArray<FBoneTransform> & OutBoneTransforms)
```

AST с фрагментами · строки 50–151

```
52 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(EvaluateSkeletalControl_AnyThread)
53 Вызывает ANIM_MT_SCOPE_CYCLE_COUNTER_VERBOSE(CCDIK, !IsInGameThread())
55 Объявляет — const FBoneContainer& BoneContainer = Output.Pose.GetPose().GetBoneContainer();
58 Объявляет — FTransform CSEffectorTransform = GetTargetTransform(Output.AnimInstanceProxy->GetComponentTransform(), Output.Pose, EffectorTarget, EffectorLocationSpace, EffectorLocation);
59 Объявляет — FVector const CSEffectorLocation = CSEffectorTransform.GetLocation();
62 Объявляет — TArray<FCompactPoseBoneIndex> BoneIndices;
65 Объявляет — const FCompactPoseBoneIndex RootIndex = RootBone.GetCompactPoseIndex(BoneContainer);
66 Объявляет — FCompactPoseBoneIndex BoneIndex = TipBone.GetCompactPoseIndex(BoneContainer);
67 Тело цикла — do
69   Вызывает BoneIndices.Insert(BoneIndex, 0)
70   Записывает в BoneIndex значение Output.Pose.GetPose().GetParentBoneIndex(BoneIndex)
67 Условие продолжения — (BoneIndex != RootIndex)
72 Вызывает BoneIndices.Insert(BoneIndex, 0)
76 Объявляет — int32 const NumTransforms = BoneIndices.Num();
77 Вызывает OutBoneTransforms.AddUninitialized(NumTransforms)
80 Объявляет — TArray<FCCDIKChainLink> Chain;
81 Вызывает Chain.Reserve(NumTransforms)
84 Объявляет — const FCompactPoseBoneIndex& RootBoneIndex = BoneIndices[0];
85 Объявляет — const FTransform& LocalTransform = Output.Pose.GetLocalSpaceTransform(RootBoneIndex);
86 Объявляет — const FTransform& BoneCSTransform = Output.Pose.GetComponentSpaceTransform(RootBoneIndex);
88 Записывает в OutBoneTransforms[0] значение FBoneTransform(RootBoneIndex, BoneCSTransform)
89 Вызывает Chain.Add(FCCDIKChainLink(BoneCSTransform, LocalTransform, 0))
93 Цикл — for (int32 TransformIndex = 1; TransformIndex < NumTransforms; TransformIndex++)
95   Объявляет — const FCompactPoseBoneIndex& BoneIndex = BoneIndices[TransformIndex];
97   Объявляет — const FTransform& LocalTransform = Output.Pose.GetLocalSpaceTransform(BoneIndex);
98   Объявляет — const FTransform& BoneCSTransform = Output.Pose.GetComponentSpaceTransform(BoneIndex);
99   Объявляет — FVector const BoneCSPosition = BoneCSTransform.GetLocation();
101   Записывает в OutBoneTransforms[TransformIndex] значение FBoneTransform(BoneIndex, BoneCSTransform)
104   Объявляет — double const BoneLength = FVector::Dist(BoneCSPosition, OutBoneTransforms[TransformIndex - 1].Transform.GetLocation());
106   Если (!FMath::IsNearlyZero(BoneLength))
108     Вызывает Chain.Add(FCCDIKChainLink(BoneCSTransform, LocalTransform, TransformIndex))
110   Иначе
114     Объявляет — FCCDIKChainLink & ParentLink = Chain[Chain.Num() - 1];
115     Вызывает ParentLink.ChildZeroLengthTransformIndices.Add(TransformIndex)
120 Объявляет — bool bBoneLocationUpdated = AnimationCore::SolveCCDIK(Chain, CSEffectorLocation, Precision, MaxIterations, bStartFromTail, bEnableRotationLimit, RotationLimitPerJoints);
123 Если (bBoneLocationUpdated)
125   Объявляет — int32 NumChainLinks = Chain.Num();
128   Цикл — for (int32 LinkIndex = 0; LinkIndex < NumChainLinks; LinkIndex++)
130     Объявляет — FCCDIKChainLink const & ChainLink = Chain[LinkIndex];
131     Записывает в OutBoneTransforms[ChainLink.TransformIndex].Transform значение ChainLink.Transform
134     Объявляет — int32 const NumChildren = ChainLink.ChildZeroLengthTransformIndices.Num();
135     Цикл — for (int32 ChildIndex = 0; ChildIndex < NumChildren; ChildIndex++)
137       Записывает в OutBoneTransforms[ChainLink.ChildZeroLengthTransformIndices[ChildIndex]].Transform значение ChainLink.Transform
141   Ветка препроцессора — #if WITH_EDITOR && UE_ENABLE_DEBUG_DRAWING
142     Вызывает DebugLines.Reset(OutBoneTransforms.Num())
143     Вызывает DebugLines.AddUninitialized(OutBoneTransforms.Num())
144     Цикл — for (int32 Index = 0; Index < OutBoneTransforms.Num(); ++Index)
146       Записывает в DebugLines[Index] значение OutBoneTransforms[Index].Transform.GetLocation()
```

<a id="sym-1164652"></a>

## FAnimNode_CCDIK::IsValidToEvaluate

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_CCDIK.cpp, строка 153 · function

```
bool FAnimNode_CCDIK::IsValidToEvaluate(const USkeleton * Skeleton,const FBoneContainer & RequiredBones)
```

AST · строки 153–171

```
155 Если (EffectorLocationSpace == BCS_ParentBoneSpace || EffectorLocationSpace == BCS_BoneSpace)
157   Если (!EffectorTarget.IsValidToEvaluate(RequiredBones))
159     Возвращает false
164 Возвращает ( TipBone.IsValidToEvaluate(RequiredBones) && RootBone.IsValidToEvaluate(RequiredBones) && Precision > 0 && RequiredBones.BoneIsChildOf(TipBone.BoneIndex, RootBone.BoneIndex) )
```

<a id="sym-1164653"></a>

## FAnimNode_CCDIK::ResizeRotationLimitPerJoints

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_CCDIK.cpp, строка 174 · function

```
void FAnimNode_CCDIK::ResizeRotationLimitPerJoints(int32 NewSize)
```

AST · строки 174–189

```
176 Если (NewSize == 0)
178   Вызывает RotationLimitPerJoints.Reset()
180 Иначе
180   Если (RotationLimitPerJoints.Num() != NewSize)
182     Объявляет — int32 StartIndex = RotationLimitPerJoints.Num();
183     Вызывает RotationLimitPerJoints.SetNum(NewSize)
184     Цикл — for (int32 Index = StartIndex; Index < RotationLimitPerJoints.Num(); ++Index)
186       Записывает в RotationLimitPerJoints[Index] значение 30.f
```

<a id="sym-1164654"></a>

## FAnimNode_CCDIK::InitializeBoneReferences

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_CCDIK.cpp, строка 192 · function

```
void FAnimNode_CCDIK::InitializeBoneReferences(const FBoneContainer & RequiredBones)
```

AST с фрагментами · строки 192–198

```
194 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(InitializeBoneReferences) TipBone.Initialize(RequiredBones)
196 Вызывает RootBone.Initialize(RequiredBones)
197 Вызывает EffectorTarget.InitializeBoneReferences(RequiredBones)
```

<a id="sym-1164655"></a>

## FAnimNode_CCDIK::GatherDebugData

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_CCDIK.cpp, строка 200 · function

```
void FAnimNode_CCDIK::GatherDebugData(FNodeDebugData & DebugData)
```

AST с фрагментами · строки 200–207

```
202 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(GatherDebugData)
203 Объявляет — FString DebugLine = DebugData.GetNodeName(this);
205 Вызывает DebugData.AddDebugItem(DebugLine)
206 Вызывает ComponentPose.GatherDebugData(DebugData)
```

<a id="sym-1164656"></a>

## FAnimNode_Constraint::FAnimNode_Constraint

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_Constraint.cpp, строка 16 · function

```
FAnimNode_Constraint::FAnimNode_Constraint()
```

AST · строки 16–18

```
17 Пустое тело функции.
```

<a id="sym-1164657"></a>

## FAnimNode_Constraint::GatherDebugData

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_Constraint.cpp, строка 20 · function

```
void FAnimNode_Constraint::GatherDebugData(FNodeDebugData & DebugData)
```

AST с фрагментами · строки 20–39

```
22 Фрагмент с неоднозначным синтаксисом — DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(GatherDebugData) const
23 Объявляет — float ActualBiasedAlpha = AlphaScaleBias.ApplyTo(Alpha);
25 Объявляет — FString DebugLine = DebugData.GetNodeName(this);
26 Обновляет DebugLine операцией += с FString::Printf(TEXT("(Alpha: %.1f%%)"), ActualBiasedAlpha*100.f)
27 Вызывает DebugData.AddDebugItem(DebugLine)
29 Объявляет — const int32 ConstraintNum = ConstraintSetup.Num();
30 Цикл — for (int32 ConstraintIndex = 0; ConstraintIndex < ConstraintNum; ++ConstraintIndex)
32   Объявляет — const FConstraint& Constraint = ConstraintSetup[ConstraintIndex];
33   Объявляет — const float Weight = ConstraintWeights.IsValidIndex(ConstraintIndex) ? ConstraintWeights[ConstraintIndex] : 0.0f;
34   Записывает в DebugLine значение FString::Printf(TEXT("  Target : %s (%0.2f) "), *Constraint.TargetBone.BoneName.ToString(), Weight)
35   Вызывает DebugData.AddDebugItem(DebugLine)
38 Вызывает ComponentPose.GatherDebugData(DebugData)
```

<a id="sym-1164658"></a>

## FAnimNode_Constraint::EvaluateSkeletalControl_AnyThread

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_Constraint.cpp, строка 41 · function

```
void FAnimNode_Constraint::EvaluateSkeletalControl_AnyThread(FComponentSpacePoseContext & Output,TArray<FBoneTransform> & OutBoneTransforms)
```

AST с фрагментами · строки 41–86

```
43 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(EvaluateSkeletalControl_AnyThread)
44 Вызывает ANIM_MT_SCOPE_CYCLE_COUNTER_VERBOSE(Constraint, !IsInGameThread())
46 Объявляет — const FBoneContainer& BoneContainer = Output.Pose.GetPose().GetBoneContainer();
47 Объявляет — const int32 ConstraintNum = ConstraintSetup.Num();
48 Ветка препроцессора — #if WITH_EDITOR
49   Вызывает CachedTargetTransforms.Empty()
51 Цикл — for (int32 ConstraintIndex = 0; ConstraintIndex < ConstraintNum; ++ConstraintIndex)
53   Объявляет — const FConstraint& Constraint = ConstraintSetup[ConstraintIndex];
54   Объявляет — const float Weight = ConstraintWeights.IsValidIndex(ConstraintIndex) ? ConstraintWeights[ConstraintIndex] : 0.0f;
56   Если (Constraint.IsValidToEvaluate(BoneContainer) && Constraint.ConstraintDataIndex != INDEX_NONE)
58     Записывает в ConstraintData[Constraint.ConstraintDataIndex].Weight значение Weight
59     Записывает в ConstraintData[Constraint.ConstraintDataIndex].CurrentTransform значение Output.Pose.GetComponentSpaceTransform(Constraint.TargetBone.CachedCompactPoseIndex)
61     Ветка препроцессора — #if WITH_EDITOR
62       Вызывает CachedTargetTransforms.Add(ConstraintData[Constraint.ConstraintDataIndex].CurrentTransform)
67 Если (ConstraintData.Num() > 0)
69   Объявляет — FTransform SourceTransform = Output.Pose.GetComponentSpaceTransform(BoneToModify.CachedCompactPoseIndex);
71   Объявляет — FTransform ConstrainedTransform = AnimationCore::SolveConstraints(SourceTransform, FTransform::Identity, ConstraintData);
72   Вызывает OutBoneTransforms.Add(FBoneTransform(BoneToModify.CachedCompactPoseIndex, ConstrainedTransform))
74   Ветка препроцессора — #if WITH_EDITOR
75     Записывает в CachedOriginalTransform значение SourceTransform
76     Записывает в CachedConstrainedTransform значение ConstrainedTransform
80 Ветка препроцессора — #if ANIM_TRACE_ENABLED
81   Цикл — for (int32 ConstraintIndex = 0; ConstraintIndex < ConstraintNum; ++ConstraintIndex)
83     Вызывает TRACE_ANIM_NODE_VALUE(Output, *ConstraintSetup[ConstraintIndex].TargetBone.BoneName.ToString(), ConstraintWeights.IsValidIndex(ConstraintIndex) ? ConstraintWeights[ConstraintIndex] : 0.0f)
```

<a id="sym-1164659"></a>

## FAnimNode_Constraint::IsValidToEvaluate

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_Constraint.cpp, строка 88 · function

```
bool FAnimNode_Constraint::IsValidToEvaluate(const USkeleton * Skeleton,const FBoneContainer & RequiredBones)
```

AST · строки 88–104

```
91 Объявляет — bool bHaveValidConstraint = false;
93 Цикл — for (int32 ConstraintIndex = 0; ConstraintIndex<ConstraintSetup.Num() ; ++ConstraintIndex)
95   Объявляет — FConstraint& Constraint = ConstraintSetup[ConstraintIndex];
97   Если (ConstraintWeights.IsValidIndex(ConstraintIndex) && ConstraintWeights[ConstraintIndex] > ZERO_ANIMWEIGHT_THRESH)
99     Обновляет bHaveValidConstraint операцией |= с Constraint.IsValidToEvaluate(RequiredBones)
103 Возвращает (bHaveValidConstraint && BoneToModify.IsValidToEvaluate(RequiredBones))
```

<a id="sym-1164660"></a>

## FAnimNode_Constraint::InitializeBoneReferences

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_Constraint.cpp, строка 106 · function

```
void FAnimNode_Constraint::InitializeBoneReferences(const FBoneContainer & RequiredBones)
```

AST с фрагментами · строки 106–143

```
108 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(InitializeBoneReferences)
109 Вызывает BoneToModify.Initialize(RequiredBones)
111 Вызывает ConstraintData.Reset(ConstraintSetup.Num())
113 Объявляет — const int32 ConstraintNum = ConstraintSetup.Num();
115 Если (BoneToModify.IsValidToEvaluate(RequiredBones))
117   Объявляет — FTransform SourceTransform = FAnimationRuntime::GetComponentSpaceRefPose(BoneToModify.CachedCompactPoseIndex, RequiredBones);
119   Цикл — for (int32 ConstraintIndex = 0; ConstraintIndex < ConstraintNum; ++ConstraintIndex)
121     Объявляет — FConstraint& Constraint = ConstraintSetup[ConstraintIndex];
122     Вызывает Constraint.Initialize(RequiredBones)
124     Если (Constraint.TargetBone.IsValidToEvaluate(RequiredBones))
126       Объявляет — FConstraintData NewConstraintData(FTransformConstraintDescription(Constraint.TransformType), Constraint.TargetBone.BoneName, 0.f, Constraint.OffsetOption != EConstraintOffsetOption::None);
128       Записывает в NewConstraintData.Constraint.ConstraintDescription->AxesFilterOption значение Constraint.PerAxis
130       Объявляет — FTransform TargetTransform = (NewConstraintData.bMaintainOffset) ? FAnimationRuntime::GetComponentSpaceRefPose(Constraint.TargetBone.CachedCompactPoseIndex, RequiredBones) : FTransform::Identity;
133       Вызывает NewConstraintData.SaveInverseOffset(SourceTransform, TargetTransform, FTransform::Identity)
135       Записывает в Constraint.ConstraintDataIndex значение ConstraintData.Add(NewConstraintData)
137     Иначе
139       Записывает в Constraint.ConstraintDataIndex значение INDEX_NONE
```

<a id="sym-1164661"></a>

## FAnimNode_Constraint::ConditionalDebugDraw

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_Constraint.cpp, строка 149 · function

```
void FAnimNode_Constraint::ConditionalDebugDraw(FPrimitiveDrawInterface * PDI,USkeletalMeshComponent * MeshComp) const
```

AST · строки 149–170

```
151 Если (PDI && MeshComp)
154   Объявляет — FTransform LocalToWorld = MeshComp->GetComponentTransform();
155   Объявляет — FTransform OriginalTransform = CachedOriginalTransform * LocalToWorld;
156   Объявляет — FTransform ConstrainedTransform = CachedConstrainedTransform * LocalToWorld;
158   Вызывает DrawCoordinateSystem(PDI, OriginalTransform.GetLocation(), OriginalTransform.GetRotation().Rotator(), 20.f, SDPG_Foreground)
159   Вызывает DrawCoordinateSystem(PDI, ConstrainedTransform.GetLocation(), ConstrainedTransform.GetRotation().Rotator(), 20.f, SDPG_Foreground)
162   Объявляет — FVector SourceLocation = ConstrainedTransform.GetLocation();
163   Цикл — for (int32 Index = 0; Index < CachedTargetTransforms.Num(); ++Index)
165     Объявляет — FTransform TargetTrasnform = CachedTargetTransforms[Index] * LocalToWorld;
166     Вызывает DrawDashedLine(PDI, SourceLocation, TargetTrasnform.GetLocation(), FColor::Yellow, 5.f, SDPG_World)
167     Вызывает DrawCoordinateSystem(PDI, TargetTrasnform.GetLocation(), TargetTrasnform.GetRotation().Rotator(), 20.f, SDPG_Foreground)
```

<a id="sym-1164662"></a>

## FAnimNode_CopyBone::FAnimNode_CopyBone

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_CopyBone.cpp, строка 14 · function

```
FAnimNode_CopyBone::FAnimNode_CopyBone()
```

AST · строки 14–20

```
15 Инициализирует — : bCopyTranslation(false) , bCopyRotation(false) , bCopyScale(false) , ControlSpace(BCS_ComponentSpace)
19 Пустое тело функции.
```

<a id="sym-1164663"></a>

## FAnimNode_CopyBone::GatherDebugData

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_CopyBone.cpp, строка 22 · function

```
void FAnimNode_CopyBone::GatherDebugData(FNodeDebugData & DebugData)
```

AST с фрагментами · строки 22–33

```
24 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(GatherDebugData)
25 Объявляет — FString DebugLine = DebugData.GetNodeName(this);
27 Обновляет DebugLine операцией += с "("
28 Вызывает AddDebugNodeData(DebugLine)
29 Обновляет DebugLine операцией += с FString::Printf(TEXT(" Src: %s Dst: %s)"), *SourceBone.BoneName.ToString(), *TargetBone.BoneName.ToString())
30 Вызывает DebugData.AddDebugItem(DebugLine)
32 Вызывает ComponentPose.GatherDebugData(DebugData)
```

<a id="sym-1164664"></a>

## FAnimNode_CopyBone::EvaluateSkeletalControl_AnyThread

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_CopyBone.cpp, строка 35 · function

```
void FAnimNode_CopyBone::EvaluateSkeletalControl_AnyThread(FComponentSpacePoseContext & Output,TArray<FBoneTransform> & OutBoneTransforms)
```

AST с фрагментами · строки 35–90

```
37 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(EvaluateSkeletalControl_AnyThread)
38 Вызывает ANIM_MT_SCOPE_CYCLE_COUNTER_VERBOSE(CopyBone, !IsInGameThread())
40 Вызывает check(OutBoneTransforms.Num() == 0)
43 Если ( !bCopyTranslation && !bCopyRotation && !bCopyScale )
45   Завершает вызов без значения
49 Объявляет — const FBoneContainer& BoneContainer = Output.Pose.GetPose().GetBoneContainer();
50 Объявляет — FCompactPoseBoneIndex SourceBoneIndex = SourceBone.GetCompactPoseIndex(BoneContainer);
51 Объявляет — FCompactPoseBoneIndex TargetBoneIndex = TargetBone.GetCompactPoseIndex(BoneContainer);
53 Объявляет — FTransform SourceBoneTM = Output.Pose.GetComponentSpaceTransform(SourceBoneIndex);
54 Объявляет — FTransform CurrentBoneTM = Output.Pose.GetComponentSpaceTransform(TargetBoneIndex);
56 Если (ControlSpace != BCS_ComponentSpace)
59   Вызывает FAnimationRuntime::ConvertCSTransformToBoneSpace(Output.AnimInstanceProxy->GetComponentTransform(), Output.Pose, SourceBoneTM, SourceBoneIndex, ControlSpace)
60   Вызывает FAnimationRuntime::ConvertCSTransformToBoneSpace(Output.AnimInstanceProxy->GetComponentTransform(), Output.Pose, CurrentBoneTM, TargetBoneIndex, ControlSpace)
64 Если (bCopyTranslation)
66   Вызывает CurrentBoneTM.SetTranslation( SourceBoneTM.GetTranslation() )
69 Если (bCopyRotation)
71   Вызывает CurrentBoneTM.SetRotation( SourceBoneTM.GetRotation() )
74 Если (bCopyScale)
76   Вызывает CurrentBoneTM.SetScale3D( SourceBoneTM.GetScale3D() )
79 Если (ControlSpace != BCS_ComponentSpace)
82   Вызывает FAnimationRuntime::ConvertBoneSpaceTransformToCS(Output.AnimInstanceProxy->GetComponentTransform(), Output.Pose, CurrentBoneTM, TargetBoneIndex, ControlSpace)
86 Вызывает OutBoneTransforms.Add(FBoneTransform(TargetBoneIndex, CurrentBoneTM))
88 Вызывает TRACE_ANIM_NODE_VALUE(Output, TEXT("Source Bone"), SourceBone.BoneName)
89 Вызывает TRACE_ANIM_NODE_VALUE(Output, TEXT("Target Bone"), TargetBone.BoneName)
```

<a id="sym-1164665"></a>

## FAnimNode_CopyBone::IsValidToEvaluate

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_CopyBone.cpp, строка 92 · function

```
bool FAnimNode_CopyBone::IsValidToEvaluate(const USkeleton * Skeleton,const FBoneContainer & RequiredBones)
```

AST · строки 92–96

```
95 Возвращает (TargetBone.IsValidToEvaluate(RequiredBones) && (TargetBone==SourceBone || SourceBone.IsValidToEvaluate(RequiredBones)))
```

<a id="sym-1164666"></a>

## FAnimNode_CopyBone::InitializeBoneReferences

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_CopyBone.cpp, строка 98 · function

```
void FAnimNode_CopyBone::InitializeBoneReferences(const FBoneContainer & RequiredBones)
```

AST с фрагментами · строки 98–103

```
100 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(InitializeBoneReferences)
101 Вызывает SourceBone.Initialize(RequiredBones)
102 Вызывает TargetBone.Initialize(RequiredBones)
```

<a id="sym-1164667"></a>

## FAnimNode_CopyBoneDelta::FAnimNode_CopyBoneDelta

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_CopyBoneDelta.cpp, строка 11 · function

```
FAnimNode_CopyBoneDelta::FAnimNode_CopyBoneDelta()
```

AST · строки 11–21

```
12 Инициализирует — : bCopyTranslation(false) , bCopyRotation(false) , bCopyScale(false) , CopyMode(CopyBoneDeltaMode::Accumulate) , TranslationMultiplier(1.0f) , RotationMultiplier(1.0f) , ScaleMultiplier(1.0f)
19 Пустое тело функции.
```

<a id="sym-1164668"></a>

## FAnimNode_CopyBoneDelta::GatherDebugData

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_CopyBoneDelta.cpp, строка 23 · function

```
void FAnimNode_CopyBoneDelta::GatherDebugData(FNodeDebugData & DebugData)
```

AST с фрагментами · строки 23–31

```
25 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(GatherDebugData)
26 Объявляет — FString DebugLine = DebugData.GetNodeName(this);
28 Вызывает DebugData.AddDebugItem(DebugLine)
30 Вызывает ComponentPose.GatherDebugData(DebugData)
```

<a id="sym-1164669"></a>

## FAnimNode_CopyBoneDelta::EvaluateSkeletalControl_AnyThread

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_CopyBoneDelta.cpp, строка 33 · function

```
void FAnimNode_CopyBoneDelta::EvaluateSkeletalControl_AnyThread(FComponentSpacePoseContext & Output,TArray<FBoneTransform> & OutBoneTransforms)
```

AST с фрагментами · строки 33–105

```
35 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(EvaluateSkeletalControl_AnyThread)
36 Если (!bCopyTranslation && !bCopyRotation && !bCopyScale)
38   Завершает вызов без значения
41 Вызывает ANIM_MT_SCOPE_CYCLE_COUNTER_VERBOSE(CopyBoneDelta, !IsInGameThread())
43 Объявляет — const FBoneContainer& BoneContainer = Output.Pose.GetPose().GetBoneContainer();
44 Объявляет — FCompactPoseBoneIndex SourceBoneIndex = SourceBone.GetCompactPoseIndex(BoneContainer);
45 Объявляет — FCompactPoseBoneIndex TargetBoneIndex = TargetBone.GetCompactPoseIndex(BoneContainer);
47 Объявляет — FTransform SourceTM = Output.Pose.GetComponentSpaceTransform(SourceBoneIndex);
48 Объявляет — FTransform TargetTM = Output.Pose.GetComponentSpaceTransform(TargetBoneIndex);
51 Вызывает FAnimationRuntime::ConvertCSTransformToBoneSpace(Output.AnimInstanceProxy->GetComponentTransform(), Output.Pose, SourceTM, SourceBoneIndex, BCS_ParentBoneSpace)
52 Вызывает FAnimationRuntime::ConvertCSTransformToBoneSpace(Output.AnimInstanceProxy->GetComponentTransform(), Output.Pose, TargetTM, TargetBoneIndex, BCS_ParentBoneSpace)
55 Объявляет — FTransform RefLSTransform = BoneContainer.GetReferenceSkeleton().GetRefBonePose()[SourceBone.GetMeshPoseIndex(BoneContainer).GetInt()];
58 Вызывает SourceTM.SetToRelativeTransform(RefLSTransform)
60 Если (CopyMode == CopyBoneDeltaMode::Accumulate)
62   Если (bCopyTranslation)
64     Вызывает TargetTM.AddToTranslation(SourceTM.GetTranslation() * TranslationMultiplier)
66   Если (bCopyRotation)
68     Объявляет — FVector Axis;
69     Объявляет — float Angle;
70     Вызывает SourceTM.GetRotation().ToAxisAndAngle(Axis, Angle)
72     Вызывает TargetTM.SetRotation(FQuat(Axis, Angle * RotationMultiplier) * TargetTM.GetRotation())
74   Если (bCopyScale)
76     Вызывает TargetTM.SetScale3D(TargetTM.GetScale3D() * (SourceTM.GetScale3D() * ScaleMultiplier))
79 Иначе
81   Если (bCopyTranslation)
83     Вызывает TargetTM.SetTranslation(SourceTM.GetTranslation() * TranslationMultiplier)
86   Если (bCopyRotation)
88     Объявляет — FVector Axis;
89     Объявляет — float Angle;
90     Вызывает SourceTM.GetRotation().ToAxisAndAngle(Axis, Angle)
92     Вызывает TargetTM.SetRotation(FQuat(Axis, Angle * RotationMultiplier))
95   Если (bCopyScale)
97     Вызывает TargetTM.SetScale3D(SourceTM.GetScale3D() * ScaleMultiplier)
102 Вызывает FAnimationRuntime::ConvertBoneSpaceTransformToCS(Output.AnimInstanceProxy->GetComponentTransform(), Output.Pose, TargetTM, TargetBoneIndex, BCS_ParentBoneSpace)
104 Вызывает OutBoneTransforms.Add(FBoneTransform(TargetBoneIndex, TargetTM))
```

<a id="sym-1164670"></a>

## FAnimNode_CopyBoneDelta::IsValidToEvaluate

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_CopyBoneDelta.cpp, строка 107 · function

```
bool FAnimNode_CopyBoneDelta::IsValidToEvaluate(const USkeleton * Skeleton,const FBoneContainer & RequiredBones)
```

AST · строки 107–110

```
109 Возвращает (TargetBone.IsValidToEvaluate(RequiredBones) && (TargetBone == SourceBone || SourceBone.IsValidToEvaluate(RequiredBones)))
```

<a id="sym-1164671"></a>

## FAnimNode_CopyBoneDelta::InitializeBoneReferences

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_CopyBoneDelta.cpp, строка 112 · function

```
void FAnimNode_CopyBoneDelta::InitializeBoneReferences(const FBoneContainer & RequiredBones)
```

AST с фрагментами · строки 112–117

```
114 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(InitializeBoneReferences)
115 Вызывает SourceBone.Initialize(RequiredBones)
116 Вызывает TargetBone.Initialize(RequiredBones)
```

<a id="sym-1164672"></a>

## FAnimNode_Fabrik::FAnimNode_Fabrik

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_Fabrik.cpp, строка 18 · function

```
FAnimNode_Fabrik::FAnimNode_Fabrik()
```

AST · строки 18–28

```
19 Инициализирует — : EffectorTransform(FTransform::Identity) , Precision(1.f) , MaxIterations(10) , EffectorTransformSpace(BCS_ComponentSpace) , EffectorRotationSource(BRS_KeepLocalSpaceRotation) #if WITH_EDITORONLY_DATA , bEnableDebugDraw(false)
27 Пустое тело функции.
```

<a id="sym-1164673"></a>

## FAnimNode_Fabrik::GetCurrentLocation

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_Fabrik.cpp, строка 30 · function

```
FVector FAnimNode_Fabrik::GetCurrentLocation(FCSPose<FCompactPose> & MeshBases,const FCompactPoseBoneIndex & BoneIndex)
```

AST · строки 30–33

```
32 Возвращает MeshBases.GetComponentSpaceTransform(BoneIndex).GetLocation()
```

<a id="sym-1164674"></a>

## FAnimNode_Fabrik::GetTargetTransform

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_Fabrik.cpp, строка 35 · function

```
FTransform FAnimNode_Fabrik::GetTargetTransform(const FTransform & InComponentTransform,FCSPose<FCompactPose> & MeshBases,FBoneSocketTarget & InTarget,EBoneControlSpace Space,const FTransform & InOffset)
```

AST · строки 35–51

```
37 Объявляет — FTransform OutTransform;
38 Если (Space == BCS_BoneSpace)
40   Записывает в OutTransform значение InTarget.GetTargetTransform(InOffset, MeshBases, InComponentTransform)
42 Иначе
46   Записывает в OutTransform значение InOffset
47   Вызывает FAnimationRuntime::ConvertBoneSpaceTransformToCS(InComponentTransform, MeshBases, OutTransform, InTarget.GetCompactPoseBoneIndex(), Space)
50 Возвращает OutTransform
```

<a id="sym-1164675"></a>

## FAnimNode_Fabrik::EvaluateSkeletalControl_AnyThread

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_Fabrik.cpp, строка 53 · function

```
void FAnimNode_Fabrik::EvaluateSkeletalControl_AnyThread(FComponentSpacePoseContext & Output,TArray<FBoneTransform> & OutBoneTransforms)
```

AST с фрагментами · строки 53–201

```
55 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(EvaluateSkeletalControl_AnyThread)
56 Вызывает ANIM_MT_SCOPE_CYCLE_COUNTER_VERBOSE(Fabrik, !IsInGameThread())
58 Объявляет — const FBoneContainer& BoneContainer = Output.Pose.GetPose().GetBoneContainer();
61 Объявляет — FTransform CSEffectorTransform = EffectorTransform;
62 Записывает в CSEffectorTransform значение GetTargetTransform(Output.AnimInstanceProxy->GetComponentTransform(), Output.Pose, EffectorTarget, EffectorTransformSpace, EffectorTransform)
64 Объявляет — FVector const CSEffectorLocation = CSEffectorTransform.GetLocation();
66 Ветка препроцессора — #if WITH_EDITOR
67   Записывает в CachedEffectorCSTransform значение CSEffectorTransform
71 Объявляет — TArray<FCompactPoseBoneIndex> BoneIndices;
74 Объявляет — const FCompactPoseBoneIndex RootIndex = RootBone.GetCompactPoseIndex(BoneContainer);
75 Объявляет — FCompactPoseBoneIndex BoneIndex = TipBone.GetCompactPoseIndex(BoneContainer);
76 Тело цикла — do
78   Вызывает BoneIndices.Insert(BoneIndex, 0)
79   Записывает в BoneIndex значение Output.Pose.GetPose().GetParentBoneIndex(BoneIndex)
76 Условие продолжения — (BoneIndex != RootIndex)
81 Вызывает BoneIndices.Insert(BoneIndex, 0)
85 Объявляет — double MaximumReach = 0;
88 Объявляет — int32 const NumTransforms = BoneIndices.Num();
89 Вызывает OutBoneTransforms.AddUninitialized(NumTransforms)
92 Объявляет — TArray<FFABRIKChainLink> Chain;
93 Вызывает Chain.Reserve(NumTransforms)
97 Объявляет — const FCompactPoseBoneIndex& RootBoneIndex = BoneIndices[0];
98 Объявляет — const FTransform& BoneCSTransform = Output.Pose.GetComponentSpaceTransform(RootBoneIndex);
100 Записывает в OutBoneTransforms[0] значение FBoneTransform(RootBoneIndex, BoneCSTransform)
101 Вызывает Chain.Add(FFABRIKChainLink(BoneCSTransform.GetLocation(), 0.f, RootBoneIndex, 0))
105 Цикл — for (int32 TransformIndex = 1; TransformIndex < NumTransforms; TransformIndex++)
107   Объявляет — const FCompactPoseBoneIndex& BoneIndex = BoneIndices[TransformIndex];
109   Объявляет — const FTransform& BoneCSTransform = Output.Pose.GetComponentSpaceTransform(BoneIndex);
110   Объявляет — FVector const BoneCSPosition = BoneCSTransform.GetLocation();
112   Записывает в OutBoneTransforms[TransformIndex] значение FBoneTransform(BoneIndex, BoneCSTransform)
115   Объявляет — double const BoneLength = FVector::Dist(BoneCSPosition, OutBoneTransforms[TransformIndex-1].Transform.GetLocation());
117   Если (!FMath::IsNearlyZero(BoneLength))
119     Вызывает Chain.Add(FFABRIKChainLink(BoneCSPosition, BoneLength, BoneIndex, TransformIndex))
120     Обновляет MaximumReach операцией += с BoneLength
122   Иначе
126     Объявляет — FFABRIKChainLink & ParentLink = Chain[Chain.Num()-1];
127     Вызывает ParentLink.ChildZeroLengthTransformIndices.Add(TransformIndex)
131 Объявляет — int32 const NumChainLinks = Chain.Num();
132 Объявляет — bool bBoneLocationUpdated = AnimationCore::SolveFabrik(Chain, CSEffectorLocation, MaximumReach, Precision, MaxIterations);
134 Если (bBoneLocationUpdated)
137   Цикл — for (int32 LinkIndex = 0; LinkIndex < NumChainLinks; LinkIndex++)
139     Объявляет — FFABRIKChainLink const & ChainLink = Chain[LinkIndex];
140     Вызывает OutBoneTransforms[ChainLink.TransformIndex].Transform.SetTranslation(ChainLink.Position)
143     Объявляет — int32 const NumChildren = ChainLink.ChildZeroLengthTransformIndices.Num();
144     Цикл — for (int32 ChildIndex = 0; ChildIndex < NumChildren; ChildIndex++)
146       Вызывает OutBoneTransforms[ChainLink.ChildZeroLengthTransformIndices[ChildIndex]].Transform.SetTranslation(ChainLink.Position)
151   Цикл — for (int32 LinkIndex = 0; LinkIndex < NumChainLinks - 1; LinkIndex++)
153     Объявляет — FFABRIKChainLink const & CurrentLink = Chain[LinkIndex];
154     Объявляет — FFABRIKChainLink const & ChildLink = Chain[LinkIndex + 1];
157     Объявляет — FVector const OldDir = (GetCurrentLocation(Output.Pose, FCompactPoseBoneIndex(ChildLink.BoneIndex)) - GetCurrentLocation(Output.Pose, FCompactPoseBoneIndex(CurrentLink.BoneIndex))).GetUnsafeNormal();
160     Объявляет — FVector const NewDir = (ChildLink.Position - CurrentLink.Position).GetUnsafeNormal();
163     Объявляет — FVector const RotationAxis = FVector::CrossProduct(OldDir, NewDir).GetSafeNormal();
164     Объявляет — double const RotationAngle = FMath::Acos(FVector::DotProduct(OldDir, NewDir));
165     Объявляет — FQuat const DeltaRotation = FQuat(RotationAxis, RotationAngle);
167     Вызывает checkSlow(DeltaRotation.IsNormalized())
170     Объявляет — FTransform& CurrentBoneTransform = OutBoneTransforms[CurrentLink.TransformIndex].Transform;
171     Вызывает CurrentBoneTransform.SetRotation(DeltaRotation * CurrentBoneTransform.GetRotation())
172     Вызывает CurrentBoneTransform.NormalizeRotation()
175     Объявляет — int32 const NumChildren = CurrentLink.ChildZeroLengthTransformIndices.Num();
176     Цикл — for (int32 ChildIndex = 0; ChildIndex < NumChildren; ChildIndex++)
178       Объявляет — FTransform& ChildBoneTransform = OutBoneTransforms[CurrentLink.ChildZeroLengthTransformIndices[ChildIndex]].Transform;
179       Вызывает ChildBoneTransform.SetRotation(DeltaRotation * ChildBoneTransform.GetRotation())
180       Вызывает ChildBoneTransform.NormalizeRotation()
186 Объявляет — int32 const TipBoneTransformIndex = OutBoneTransforms.Num() - 1;
187 Выбор ветви — switch (EffectorRotationSource)
189   Ветка BRS_KeepLocalSpaceRotation
190     Записывает в OutBoneTransforms[TipBoneTransformIndex].Transform значение Output.Pose.GetLocalSpaceTransform(BoneIndices[TipBoneTransformIndex]) * OutBoneTransforms[TipBoneTransformIndex - 1].Transform
191     Выходит из ближайшего цикла или switch — break;
192   Ветка BRS_CopyFromTarget
193     Вызывает OutBoneTransforms[TipBoneTransformIndex].Transform.SetRotation(CSEffectorTransform.GetRotation())
194     Выходит из ближайшего цикла или switch — break;
195   Ветка BRS_KeepComponentSpaceRotation
197     Выходит из ближайшего цикла или switch — break;
198   Ветка default
199     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1164676"></a>

## FAnimNode_Fabrik::IsValidToEvaluate

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_Fabrik.cpp, строка 203 · function

```
bool FAnimNode_Fabrik::IsValidToEvaluate(const USkeleton * Skeleton,const FBoneContainer & RequiredBones)
```

AST · строки 203–213

```
206 Возвращает ( TipBone.IsValidToEvaluate(RequiredBones) && RootBone.IsValidToEvaluate(RequiredBones) && Precision > 0 && RequiredBones.BoneIsChildOf(TipBone.BoneIndex, RootBone.BoneIndex) )
```

<a id="sym-1164677"></a>

## FAnimNode_Fabrik::ConditionalDebugDraw

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_Fabrik.cpp, строка 215 · function

```
void FAnimNode_Fabrik::ConditionalDebugDraw(FPrimitiveDrawInterface * PDI,USkeletalMeshComponent * PreviewSkelMeshComp) const
```

AST · строки 215–228

```
217 Ветка препроцессора — #if WITH_EDITORONLY_DATA
219   Если (bEnableDebugDraw && PreviewSkelMeshComp && PreviewSkelMeshComp->GetWorld())
221     Объявляет — FVector const CSEffectorLocation = CachedEffectorCSTransform.GetLocation();
224     Вызывает DrawDebugBox(PreviewSkelMeshComp->GetWorld(), CSEffectorLocation, FVector(Precision), FColor::Green, true, 0.1f)
225     Вызывает DrawDebugCoordinateSystem(PreviewSkelMeshComp->GetWorld(), CSEffectorLocation, CachedEffectorCSTransform.GetRotation().Rotator(), 5.f, true, 0.1f)
```

<a id="sym-1164678"></a>

## FAnimNode_Fabrik::InitializeBoneReferences

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_Fabrik.cpp, строка 230 · function

```
void FAnimNode_Fabrik::InitializeBoneReferences(const FBoneContainer & RequiredBones)
```

AST с фрагментами · строки 230–236

```
232 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(InitializeBoneReferences) TipBone.Initialize(RequiredBones)
234 Вызывает RootBone.Initialize(RequiredBones)
235 Вызывает EffectorTarget.InitializeBoneReferences(RequiredBones)
```

<a id="sym-1164679"></a>

## FAnimNode_Fabrik::GatherDebugData

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_Fabrik.cpp, строка 238 · function

```
void FAnimNode_Fabrik::GatherDebugData(FNodeDebugData & DebugData)
```

AST с фрагментами · строки 238–245

```
240 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(GatherDebugData)
241 Объявляет — FString DebugLine = DebugData.GetNodeName(this);
243 Вызывает DebugData.AddDebugItem(DebugLine)
244 Вызывает ComponentPose.GatherDebugData(DebugData)
```

<a id="sym-1164680"></a>

## FAnimNode_Fabrik::Initialize_AnyThread

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_Fabrik.cpp, строка 247 · function

```
void FAnimNode_Fabrik::Initialize_AnyThread(const FAnimationInitializeContext & Context)
```

AST с фрагментами · строки 247–252

```
249 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(Initialize_AnyThread)
250 Вызывает Super::Initialize_AnyThread(Context)
251 Вызывает EffectorTarget.Initialize(Context.AnimInstanceProxy)
```

<a id="sym-1164681"></a>

## FAnimNode_HandIKRetargeting::FAnimNode_HandIKRetargeting

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_HandIKRetargeting.cpp, строка 19 · function

```
FAnimNode_HandIKRetargeting::FAnimNode_HandIKRetargeting()
```

AST · строки 19–23

```
20 Инициализирует — : PerAxisAlpha(1.f,1.f,1.f) , HandFKWeight(0.5f)
22 Пустое тело функции.
```

<a id="sym-1164682"></a>

## FAnimNode_HandIKRetargeting::GatherDebugData

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_HandIKRetargeting.cpp, строка 25 · function

```
void FAnimNode_HandIKRetargeting::GatherDebugData(FNodeDebugData & DebugData)
```

AST с фрагментами · строки 25–41

```
27 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(GatherDebugData)
28 Объявляет — FString DebugLine = DebugData.GetNodeName(this);
30 Обновляет DebugLine операцией += с "("
31 Вызывает AddDebugNodeData(DebugLine)
32 Обновляет DebugLine операцией += с FString::Printf(TEXT(" HandFKWeight: %f)"), HandFKWeight)
33 Цикл — for (int32 BoneIndex = 0; BoneIndex < IKBonesToMove.Num(); BoneIndex++)
35   Обновляет DebugLine операцией += с FString::Printf(TEXT(", %s)"), *IKBonesToMove[BoneIndex].BoneName.ToString())
37 Обновляет DebugLine операцией += с FString::Printf(TEXT(")"))
38 Вызывает DebugData.AddDebugItem(DebugLine)
40 Вызывает ComponentPose.GatherDebugData(DebugData)
```

<a id="sym-1164683"></a>

## FAnimNode_HandIKRetargeting::EvaluateSkeletalControl_AnyThread

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_HandIKRetargeting.cpp, строка 43 · function

```
void FAnimNode_HandIKRetargeting::EvaluateSkeletalControl_AnyThread(FComponentSpacePoseContext & Output,TArray<FBoneTransform> & OutBoneTransforms)
```

AST с фрагментами · строки 43–127

```
45 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(EvaluateSkeletalControl_AnyThread)
46 Вызывает ANIM_MT_SCOPE_CYCLE_COUNTER_VERBOSE(HandIKRetargeting, !IsInGameThread())
48 Ветка препроцессора — #if ENABLE_ANIM_DEBUG
49   Если (!CVarAnimHandIKRetargetingEnable.GetValueOnAnyThread())
51     Завершает вызов без значения
55 Если (PerAxisAlpha.IsNearlyZero())
57   Завершает вызов без значения
60 Вызывает checkSlow(OutBoneTransforms.Num() == 0)
62 Объявляет — const FBoneContainer& BoneContainer = Output.Pose.GetPose().GetBoneContainer();
64 Объявляет — FVector FKLocation = FVector::ZeroVector;
65 Объявляет — FVector IKLocation = FVector::ZeroVector;
67 Если (FAnimWeight::IsFullWeight(HandFKWeight))
69   Объявляет — const FCompactPoseBoneIndex RightHandFKBoneIndex = RightHandFK.GetCompactPoseIndex(BoneContainer);
70   Объявляет — const FCompactPoseBoneIndex RightHandIKBoneIndex = RightHandIK.GetCompactPoseIndex(BoneContainer);
72   Записывает в FKLocation значение Output.Pose.GetComponentSpaceTransform(RightHandFKBoneIndex).GetTranslation()
73   Записывает в IKLocation значение Output.Pose.GetComponentSpaceTransform(RightHandIKBoneIndex).GetTranslation()
75 Иначе
75   Если (!FAnimWeight::IsRelevant(HandFKWeight))
77     Объявляет — const FCompactPoseBoneIndex LeftHandFKBoneIndex = LeftHandFK.GetCompactPoseIndex(BoneContainer);
78     Объявляет — const FCompactPoseBoneIndex LeftHandIKBoneIndex = LeftHandIK.GetCompactPoseIndex(BoneContainer);
80     Записывает в FKLocation значение Output.Pose.GetComponentSpaceTransform(LeftHandFKBoneIndex).GetTranslation()
81     Записывает в IKLocation значение Output.Pose.GetComponentSpaceTransform(LeftHandIKBoneIndex).GetTranslation()
83   Иначе
85     Объявляет — const FCompactPoseBoneIndex RightHandFKBoneIndex = RightHandFK.GetCompactPoseIndex(BoneContainer);
86     Объявляет — const FCompactPoseBoneIndex RightHandIKBoneIndex = RightHandIK.GetCompactPoseIndex(BoneContainer);
87     Объявляет — const FCompactPoseBoneIndex LeftHandFKBoneIndex = LeftHandFK.GetCompactPoseIndex(BoneContainer);
88     Объявляет — const FCompactPoseBoneIndex LeftHandIKBoneIndex = LeftHandIK.GetCompactPoseIndex(BoneContainer);
90     Объявляет — const FVector RightHandFKLocation = Output.Pose.GetComponentSpaceTransform(RightHandFKBoneIndex).GetTranslation();
91     Объявляет — const FVector RightHandIKLocation = Output.Pose.GetComponentSpaceTransform(RightHandIKBoneIndex).GetTranslation();
92     Объявляет — const FVector LeftHandFKLocation = Output.Pose.GetComponentSpaceTransform(LeftHandFKBoneIndex).GetTranslation();
93     Объявляет — const FVector LeftHandIKLocation = Output.Pose.GetComponentSpaceTransform(LeftHandIKBoneIndex).GetTranslation();
96     Записывает в FKLocation значение FMath::Lerp<FVector>(LeftHandFKLocation, RightHandFKLocation, HandFKWeight)
97     Записывает в IKLocation значение FMath::Lerp<FVector>(LeftHandIKLocation, RightHandIKLocation, HandFKWeight)
100 Объявляет — const FVector IK_To_FK_Translation = (FKLocation - IKLocation) * PerAxisAlpha;
103 Если (!IK_To_FK_Translation.IsNearlyZero())
106   Перебор — for (const FBoneReference& BoneReference : IKBonesToMove)
108     Если (BoneReference.IsValidToEvaluate(BoneContainer))
110       Объявляет — const FCompactPoseBoneIndex BoneIndex = BoneReference.GetCompactPoseIndex(BoneContainer);
111       Объявляет — FTransform BoneTransform = Output.Pose.GetComponentSpaceTransform(BoneIndex);
112       Вызывает BoneTransform.AddToTranslation(IK_To_FK_Translation)
114       Вызывает OutBoneTransforms.Add(FBoneTransform(BoneIndex, BoneTransform))
118   Если (OutBoneTransforms.Num() > 0)
120     Вызывает OutBoneTransforms.Sort(FCompareBoneTransformIndex())
124 Ветка препроцессора — #if ANIM_TRACE_ENABLED
125   Вызывает TRACE_ANIM_NODE_VALUE(Output, TEXT("Hand FK Weight"), HandFKWeight)
```

<a id="sym-1164684"></a>

## FAnimNode_HandIKRetargeting::IsValidToEvaluate

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_HandIKRetargeting.cpp, строка 129 · function

```
bool FAnimNode_HandIKRetargeting::IsValidToEvaluate(const USkeleton * Skeleton,const FBoneContainer & RequiredBones)
```

AST · строки 129–147

```
131 Если (RightHandFK.IsValidToEvaluate(RequiredBones) && LeftHandFK.IsValidToEvaluate(RequiredBones) && RightHandIK.IsValidToEvaluate(RequiredBones) && LeftHandIK.IsValidToEvaluate(RequiredBones))
137   Цикл — for (int32 BoneIndex = 0; BoneIndex < IKBonesToMove.Num(); BoneIndex++)
139     Если (IKBonesToMove[BoneIndex].IsValidToEvaluate(RequiredBones))
141       Возвращает true
146 Возвращает false
```

<a id="sym-1164685"></a>

## FAnimNode_HandIKRetargeting::InitializeBoneReferences

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_HandIKRetargeting.cpp, строка 149 · function

```
void FAnimNode_HandIKRetargeting::InitializeBoneReferences(const FBoneContainer & RequiredBones)
```

AST с фрагментами · строки 149–161

```
151 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(InitializeBoneReferences)
152 Вызывает RightHandFK.Initialize(RequiredBones)
153 Вызывает LeftHandFK.Initialize(RequiredBones)
154 Вызывает RightHandIK.Initialize(RequiredBones)
155 Вызывает LeftHandIK.Initialize(RequiredBones)
157 Цикл — for (int32 BoneIndex = 0; BoneIndex < IKBonesToMove.Num(); BoneIndex++)
159   Вызывает IKBonesToMove[BoneIndex].Initialize(RequiredBones)
```

<a id="sym-1164686"></a>

## FAnimNode_LegIK::FAnimNode_LegIK

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_LegIK.cpp, строка 30 · function

```
FAnimNode_LegIK::FAnimNode_LegIK()
```

AST · строки 30–37

```
31 Инициализирует — : MyAnimInstanceProxy(nullptr)
33 Записывает в ReachPrecision значение 0.01f
34 Записывает в MaxIterations значение 12
35 Записывает в SoftPercentLength значение 1.0f
36 Записывает в SoftAlpha значение 1.0f
```

<a id="sym-1164687"></a>

## FAnimNode_LegIK::GatherDebugData

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_LegIK.cpp, строка 39 · function

```
void FAnimNode_LegIK::GatherDebugData(FNodeDebugData & DebugData)
```

AST с фрагментами · строки 39–50

```
41 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(GatherDebugData)
42 Объявляет — FString DebugLine = DebugData.GetNodeName(this);
48 Вызывает DebugData.AddDebugItem(DebugLine)
49 Вызывает ComponentPose.GatherDebugData(DebugData)
```

<a id="sym-1164688"></a>

## GetBoneWorldLocation

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_LegIK.cpp, строка 52 · function

```
FVector GetBoneWorldLocation(const FTransform & InBoneTransform,FAnimInstanceProxy * MyAnimInstanceProxy)
```

AST · строки 52–56

```
54 Объявляет — const FVector MeshCompSpaceLocation = InBoneTransform.GetLocation();
55 Возвращает MyAnimInstanceProxy->GetComponentTransform().TransformPosition(MeshCompSpaceLocation)
```

<a id="sym-1164689"></a>

## DrawDebugLeg

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_LegIK.cpp, строка 59 · function

```
void DrawDebugLeg(const FAnimLegIKData & InLegData,FAnimInstanceProxy * MyAnimInstanceProxy,const FColor & InColor)
```

AST · строки 59–68

```
61 Объявляет — const USkeletalMeshComponent* SkelMeshComp = MyAnimInstanceProxy->GetSkelMeshComponent();
62 Цикл — for (int32 Index = 0; Index < InLegData.NumBones - 1; Index++)
64   Объявляет — const FVector CurrentBoneWorldLoc = GetBoneWorldLocation(InLegData.FKLegBoneTransforms[Index], MyAnimInstanceProxy);
65   Объявляет — const FVector ParentBoneWorldLoc = GetBoneWorldLocation(InLegData.FKLegBoneTransforms[Index + 1], MyAnimInstanceProxy);
66   Вызывает MyAnimInstanceProxy->AnimDrawDebugLine(CurrentBoneWorldLoc, ParentBoneWorldLoc, InColor, false, -1.f, 2.f)
```

<a id="sym-1164690"></a>

## FAnimNode_LegIK::Initialize_AnyThread

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_LegIK.cpp, строка 71 · function

```
void FAnimNode_LegIK::Initialize_AnyThread(const FAnimationInitializeContext & Context)
```

AST с фрагментами · строки 71–77

```
73 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(Initialize_AnyThread)
74 Вызывает FAnimNode_SkeletalControlBase::Initialize_AnyThread(Context)
76 Записывает в MyAnimInstanceProxy значение Context.AnimInstanceProxy
```

<a id="sym-1164691"></a>

## FAnimLegIKData::InitializeTransforms

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_LegIK.cpp, строка 79 · function

```
void FAnimLegIKData::InitializeTransforms(FAnimInstanceProxy * MyAnimInstanceProxy,FCSPose<FCompactPose> & MeshBases)
```

AST · строки 79–98

```
82 Записывает в IKFootTransform значение MeshBases.GetComponentSpaceTransform(IKFootBoneIndex)
84 Вызывает FKLegBoneTransforms.Reset(NumBones)
85 Перебор — for (const FCompactPoseBoneIndex& LegBoneIndex : FKLegBoneIndices)
87   Вызывает FKLegBoneTransforms.Add(MeshBases.GetComponentSpaceTransform(LegBoneIndex))
90 Ветка препроцессора — #if ENABLE_ANIM_DEBUG && ENABLE_DRAW_DEBUG
91   Объявляет — const bool bShowDebug = (CVarAnimNodeLegIKDebug.GetValueOnAnyThread() == 1);
92   Если (bShowDebug)
94     Вызывает DrawDebugLeg(*this, MyAnimInstanceProxy, FColor::Red)
95     Вызывает MyAnimInstanceProxy->AnimDrawDebugSphere(GetBoneWorldLocation(IKFootTransform, MyAnimInstanceProxy), 4.f, 4, FColor::Red, false, -1.f, 2.f)
```

<a id="sym-1164692"></a>

## FAnimNode_LegIK::EvaluateSkeletalControl_AnyThread

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_LegIK.cpp, строка 100 · function

```
void FAnimNode_LegIK::EvaluateSkeletalControl_AnyThread(FComponentSpacePoseContext & Output,TArray<FBoneTransform> & OutBoneTransforms)
```

AST с фрагментами · строки 100–158

```
102 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(EvaluateSkeletalControl_AnyThread)
103 Вызывает SCOPE_CYCLE_COUNTER(STAT_LegIK_Eval)
105 Вызывает check(OutBoneTransforms.Num() == 0)
108 Цикл — for (int32 LimbIndex = 0; LimbIndex < LegsData.Num(); LimbIndex++)
110   Объявляет — FAnimLegIKData& LegData = LegsData[LimbIndex];
112   Вызывает LegData.InitializeTransforms(MyAnimInstanceProxy, Output.Pose)
113   Записывает в LegData.TwistOffsetDegrees значение Output.Curve.Get(LegData.LegDefPtr->TwistOffsetCurveName)
116   Объявляет — const bool bOrientedLegTowardsIK = OrientLegTowardsIK(LegData);
119   Объявляет — const bool bDidLegReachIK = DoLegReachIK(LegData);
122   Объявляет — const bool bAdjustedKneeTwist = LegData.LegDefPtr->bEnableKneeTwistCorrection ? AdjustKneeTwist(LegData) : false;
125   Объявляет — bool bModifiedLimb = bOrientedLegTowardsIK || bDidLegReachIK || bAdjustedKneeTwist;
126   Объявляет — bool bOverrideFootFKRotation = false;
127   Объявляет — const FQuat IKFootRotation = LegData.IKFootTransform.GetRotation();
128   Если (bModifiedLimb || !LegData.FKLegBoneTransforms[0].GetRotation().Equals(IKFootRotation))
130     Вызывает LegData.FKLegBoneTransforms[0].SetRotation(IKFootRotation)
131     Записывает в bOverrideFootFKRotation значение true
132     Записывает в bModifiedLimb значение true
135   Если (bModifiedLimb)
138     Цикл — for (int32 Index = 0; Index < LegData.NumBones; Index++)
140       Вызывает OutBoneTransforms.Add(FBoneTransform(LegData.FKLegBoneIndices[Index], LegData.FKLegBoneTransforms[Index]))
144   Ветка препроцессора — #if ENABLE_ANIM_DEBUG
145     Объявляет — const bool bShowDebug = (CVarAnimNodeLegIKDebug.GetValueOnAnyThread() == 1);
146     Если (bShowDebug)
148       Объявляет — FString DebugString = FString::Printf(TEXT("Limb[%d/%d] (%s) bModifiedLimb(%d) bOrientedLegTowardsIK(%d) bDidLegReachIK(%d) bAdjustedKneeTwist(%d) bOverrideFootFKRotation(%d)"), LimbIndex + 1, LegsData.Num(), *LegData.LegDefPtr->FKFootBone.BoneName.ToString(), bModifiedLimb, bOrientedLegTowardsIK, bDidLegReachIK, bAdjustedKneeTwist, bOverrideFootFKRotation);
151       Вызывает MyAnimInstanceProxy->AnimDrawDebugOnScreenMessage(DebugString, FColor::Red)
157 Вызывает OutBoneTransforms.Sort(FCompareBoneTransformIndex())
```

<a id="sym-1164693"></a>

## RotateLegByQuat

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_LegIK.cpp, строка 160 · function

```
bool RotateLegByQuat(const FQuat & InDeltaRotation,FAnimLegIKData & InLegData)
```

AST · строки 160–179

```
162 Если (!InDeltaRotation.IsIdentity())
164   Объявляет — const FVector HipLocation = InLegData.FKLegBoneTransforms.Last().GetLocation();
167   Перебор — for (FTransform& LegBoneTransform : InLegData.FKLegBoneTransforms)
169     Вызывает LegBoneTransform.SetRotation(InDeltaRotation * LegBoneTransform.GetRotation())
171     Объявляет — const FVector BoneLocation = LegBoneTransform.GetLocation();
172     Вызывает LegBoneTransform.SetLocation(HipLocation + InDeltaRotation.RotateVector(BoneLocation - HipLocation))
175   Возвращает true
178 Возвращает false
```

<a id="sym-1164694"></a>

## RotateLegByDeltaNormals

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_LegIK.cpp, строка 181 · function

```
bool RotateLegByDeltaNormals(const FVector & InInitialDir,const FVector & InTargetDir,FAnimLegIKData & InLegData)
```

AST · строки 181–191

```
183 Если (!InInitialDir.IsZero() && !InInitialDir.Equals(InTargetDir))
186   Объявляет — const FQuat DeltaRotation = FQuat::FindBetweenNormals(InInitialDir, InTargetDir);
187   Возвращает RotateLegByQuat(DeltaRotation, InLegData)
190 Возвращает false
```

<a id="sym-1164695"></a>

## FAnimNode_LegIK::OrientLegTowardsIK

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_LegIK.cpp, строка 193 · function

```
bool FAnimNode_LegIK::OrientLegTowardsIK(FAnimLegIKData & InLegData)
```

AST · строки 193–216

```
195 Вызывает check(InLegData.NumBones > 1)
196 Объявляет — const FVector HipLocation = InLegData.FKLegBoneTransforms.Last().GetLocation();
197 Объявляет — const FVector FootFKLocation = InLegData.FKLegBoneTransforms[0].GetLocation();
198 Объявляет — const FVector FootIKLocation = InLegData.IKFootTransform.GetLocation();
200 Объявляет — const FVector InitialDir = (FootFKLocation - HipLocation).GetSafeNormal();
201 Объявляет — const FVector TargetDir = (FootIKLocation - HipLocation).GetSafeNormal();
203 Если (RotateLegByDeltaNormals(InitialDir, TargetDir, InLegData))
205   Ветка препроцессора — #if ENABLE_ANIM_DEBUG
206     Объявляет — const bool bShowDebug = (CVarAnimNodeLegIKDebug.GetValueOnAnyThread() == 1);
207     Если (bShowDebug)
209       Вызывает DrawDebugLeg(InLegData, MyAnimInstanceProxy, FColor::Green)
212   Возвращает true
215 Возвращает false
```

<a id="sym-1164696"></a>

## FIKChain::InitializeFromLegData

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_LegIK.cpp, строка 218 · function

```
void FIKChain::InitializeFromLegData(FAnimLegIKData & InLegData,FAnimInstanceProxy * InAnimInstanceProxy)
```

AST · строки 218–264

```
220 Если (Links.Num() != InLegData.NumBones)
222   Вызывает Links.Init(FIKChainLink(), InLegData.NumBones)
225 Записывает в TotalChainLength значение 0.0
227 Вызывает check(InLegData.NumBones > 1)
228 Цикл — for (int32 Index = 0; Index < InLegData.NumBones - 1; Index++)
230   Объявляет — const FVector BoneLocation = InLegData.FKLegBoneTransforms[Index].GetLocation();
231   Объявляет — const FVector ParentLocation = InLegData.FKLegBoneTransforms[Index + 1].GetLocation();
232   Объявляет — const double BoneLength = FVector::Dist(BoneLocation, ParentLocation);
234   Объявляет — FIKChainLink& Link = Links[Index];
235   Записывает в Link.Location значение BoneLocation
236   Записывает в Link.Length значение BoneLength
238   Обновляет TotalChainLength операцией += с BoneLength
242 Объявляет — const int32 RootIndex = InLegData.NumBones - 1;
243 Записывает в Links[RootIndex].Location значение InLegData.FKLegBoneTransforms[RootIndex].GetLocation()
244 Записывает в Links[RootIndex].Length значение 0.f
246 Записывает в NumLinks значение Links.Num()
247 Вызывает check(NumLinks == InLegData.NumBones)
249 Если (InLegData.LegDefPtr != nullptr)
251   Записывает в bEnableRotationLimit значение InLegData.LegDefPtr->bEnableRotationLimit
252   Если (bEnableRotationLimit)
254     Записывает в MinRotationAngleRadians значение FMath::DegreesToRadians(FMath::Clamp(InLegData.LegDefPtr->MinRotationAngle, 0.f, 90.f))
257   Записывает в HingeRotationAxis значение (InLegData.LegDefPtr->HingeRotationAxis != EAxis::None) ? InLegData.FKLegBoneTransforms.Last().GetUnitAxis(InLegData.LegDefPtr->HingeRotationAxis) : FVector::ZeroVector
262 Записывает в MyAnimInstanceProxy значение InAnimInstanceProxy
263 Записывает в bInitialized значение true
```

<a id="sym-1164697"></a>

## FIKChain::ReachTarget

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_LegIK.cpp, строка 268 · function

```
void FIKChain::ReachTarget(const FVector & InTargetLocation,double InReachPrecision,int32 InMaxIterations,float SoftPercentLength,float SoftAlpha)
```

AST · строки 268–308

```
275 Если (!bInitialized)
277   Завершает вызов без значения
280 Объявляет — const FVector RootLocation = Links.Last().Location;
283 Объявляет — FVector FinalTargetLocation = InTargetLocation;
284 Объявляет — const bool bUsingSoftIK = SoftPercentLength < 1.0f && SoftAlpha > 0.f;
285 Если (bUsingSoftIK)
287   Вызывает AnimationCore::SoftenIKEffectorPosition(RootLocation, TotalChainLength, SoftPercentLength, SoftAlpha, FinalTargetLocation)
291 Объявляет — const bool bTargetIsReachable = FVector::DistSquared(RootLocation, InTargetLocation) < FMath::Square(GetMaximumReach());
292 Объявляет — const bool bHasTwoOrFewerLinks = NumLinks <= 2;
293 Если (bHasTwoOrFewerLinks || (!bTargetIsReachable && !bUsingSoftIK))
295   Объявляет — const FVector Direction = (InTargetLocation - RootLocation).GetSafeNormal();
296   Вызывает OrientAllLinksToDirection(Direction)
299 Иначе
299   Если (NumLinks == 3 && (CVarAnimLegIKTwoBone.GetValueOnAnyThread() == 1))
301     Вызывает SolveTwoBoneIK(FinalTargetLocation)
304   Иначе
306     Вызывает SolveFABRIK(FinalTargetLocation, InReachPrecision, InMaxIterations)
```

<a id="sym-1164698"></a>

## FIKChain::ApplyTwistOffset

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_LegIK.cpp, строка 310 · function

```
void FIKChain::ApplyTwistOffset(const float InTwistOffsetDegrees)
```

AST · строки 310–324

```
312 Объявляет — const FVector& HeadLoc = Links[0].Location;
313 Объявляет — const FVector HeadToTail = Links.Last().Location - HeadLoc;
314 Объявляет — const FVector RotationAxis = HeadToTail.GetSafeNormal();
317 Цикл — for (int32 Index = 1; Index < Links.Num() - 1; ++Index)
319   Объявляет — FVector& LinkLoc = Links[Index].Location;
320   Объявляет — const FVector LinkToHead = LinkLoc - HeadLoc;
322   Записывает в LinkLoc значение HeadLoc + LinkToHead.RotateAngleAxis(InTwistOffsetDegrees, RotationAxis)
```

<a id="sym-1164699"></a>

## FIKChain::OrientAllLinksToDirection

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_LegIK.cpp, строка 326 · function

```
void FIKChain::OrientAllLinksToDirection(const FVector & InDirection)
```

AST · строки 326–332

```
328 Цикл — for (int32 Index = Links.Num() - 2; Index >= 0; Index--)
330   Записывает в Links[Index].Location значение Links[Index + 1].Location + InDirection * Links[Index].Length
```

<a id="sym-1164700"></a>

## FIKChain::SolveTwoBoneIK

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_LegIK.cpp, строка 334 · function

```
void FIKChain::SolveTwoBoneIK(const FVector & InTargetLocation)
```

AST · строки 334–401

```
336 Вызывает check(Links.Num() == 3)
338 Объявляет — FVector& pA = Links[0].Location;
339 Объявляет — FVector& pB = Links[1].Location;
340 Объявляет — FVector& pC = Links[2].Location;
343 Записывает в pA значение InTargetLocation
345 Объявляет — const FVector HipToFoot = pA - pC;
349 Объявляет — const double a = Links[1].Length;
350 Объявляет — const double b = HipToFoot.Size();
351 Объявляет — const double c = Links[0].Length;
353 Объявляет — const double Two_ab = 2.f * a * b;
354 Объявляет — const double CosC = !FMath::IsNearlyZero(Two_ab) ? (a * a + b * b - c * c) / Two_ab : 0.0;
355 Объявляет — const double C = FMath::Acos(CosC);
358 Объявляет — const FVector HipToFootDir = !FMath::IsNearlyZero(b) ? HipToFoot / b : FVector::ZeroVector;
359 Объявляет — const FVector HipToKnee = pB - pC;
360 Объявляет — const FVector ProjKnee = pC + HipToKnee.ProjectOnToNormal(HipToFootDir);
362 Объявляет — const FVector ProjKneeToKnee = (pB - ProjKnee);
363 Объявляет — FVector BendDir = ProjKneeToKnee.GetSafeNormal(KINDA_SMALL_NUMBER);
369 Если ((HingeRotationAxis != FVector::ZeroVector) && (HipToFootDir != FVector::ZeroVector) && !FMath::IsNearlyZero(a))
371   Объявляет — const FVector HipToKneeDir = HipToKnee / a;
372   Объявляет — const double KneeBendDot = HipToKneeDir | HipToFootDir;
374   Объявляет — FVector& CachedRealBendDir = Links[1].RealBendDir;
375   Объявляет — FVector& CachedBaseBendDir = Links[1].BaseBendDir;
378   Если ((BendDir != FVector::ZeroVector) && (KneeBendDot < 0.99))
380     Записывает в CachedRealBendDir значение BendDir
381     Записывает в CachedBaseBendDir значение HingeRotationAxis ^ HipToFootDir
384   Иначе
387     Если (CachedRealBendDir != FVector::ZeroVector)
389       Объявляет — const FVector CurrentBaseBendDir = HingeRotationAxis ^ HipToFootDir;
390       Объявляет — const FQuat DeltaCachedToCurrBendDir = FQuat::FindBetweenNormals(CachedBaseBendDir, CurrentBaseBendDir);
391       Записывает в BendDir значение DeltaCachedToCurrBendDir.RotateVector(CachedRealBendDir)
399 Объявляет — const FVector NewKneeLoc = pC + a * (HipToFootDir * CosC + BendDir * FMath::Sin(C));
400 Записывает в pB значение NewKneeLoc
```

<a id="sym-1164701"></a>

## FAnimNode_LegIK::DoLegReachIK

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_LegIK.cpp, строка 403 · function

```
bool FAnimNode_LegIK::DoLegReachIK(FAnimLegIKData & InLegData)
```

AST · строки 403–480

```
405 Вызывает SCOPE_CYCLE_COUNTER(STAT_LegIK_FABRIK_Eval)
407 Объявляет — const FVector FootFKLocation = InLegData.FKLegBoneTransforms[0].GetLocation();
408 Объявляет — const FVector FootIKLocation = InLegData.IKFootTransform.GetLocation();
413 Объявляет — const bool bHasTwistOffset = !FMath::IsNearlyZero(InLegData.TwistOffsetDegrees);
418 Объявляет — const bool bUsingSoftIK = SoftPercentLength < 1.0f && SoftAlpha > 0.f;
419 Объявляет — const bool bFootAtGoal = FootFKLocation.Equals(FootIKLocation, ReachPrecision);
420 Объявляет — const bool bUsingRotationLimit = InLegData.LegDefPtr->bEnableRotationLimit;
421 Объявляет — const bool bNeedsSolver = !bFootAtGoal || bUsingRotationLimit || bUsingSoftIK || (CVarAnimLegIKForceAlwaysSolve.GetValueOnAnyThread() == 1);
422 Если (!bNeedsSolver && !bHasTwistOffset)
424   Возвращает false
427 Объявляет — FIKChain& IKChain = InLegData.IKChain;
428 Вызывает IKChain.InitializeFromLegData(InLegData, MyAnimInstanceProxy)
430 Если (bNeedsSolver)
432   Объявляет — const int32 MaxIterationsOverride = CVarAnimLegIKMaxIterations.GetValueOnAnyThread() > 0 ? CVarAnimLegIKMaxIterations.GetValueOnAnyThread() : MaxIterations;
433   Вызывает IKChain.ReachTarget(FootIKLocation, ReachPrecision, MaxIterationsOverride, SoftPercentLength, SoftAlpha)
436 Если (bHasTwistOffset)
438   Вызывает IKChain.ApplyTwistOffset(InLegData.TwistOffsetDegrees)
444 Цикл — for (int32 LinkIndex = InLegData.NumBones - 2; LinkIndex >= 0; LinkIndex--)
446   Объявляет — const FIKChainLink& ParentLink = IKChain.Links[LinkIndex + 1];
447   Объявляет — const FIKChainLink& CurrentLink = IKChain.Links[LinkIndex];
449   Объявляет — FTransform& ParentTransform = InLegData.FKLegBoneTransforms[LinkIndex + 1];
450   Объявляет — FTransform& CurrentTransform = InLegData.FKLegBoneTransforms[LinkIndex];
453   Объявляет — const FVector InitialDir = (CurrentTransform.GetLocation() - ParentTransform.GetLocation()).GetSafeNormal();
456   Объявляет — const FVector TargetDir = (CurrentLink.Location - ParentLink.Location).GetSafeNormal();
458   Объявляет — const FQuat DeltaRotation = FQuat::FindBetweenNormals(InitialDir, TargetDir);
459   Вызывает ParentTransform.SetRotation(DeltaRotation * ParentTransform.GetRotation())
463 Цикл — for (int32 LinkIndex = InLegData.NumBones - 2; LinkIndex >= 0; LinkIndex--)
465   Объявляет — const FIKChainLink& CurrentLink = IKChain.Links[LinkIndex];
466   Объявляет — FTransform& CurrentTransform = InLegData.FKLegBoneTransforms[LinkIndex];
468   Вызывает CurrentTransform.SetTranslation(CurrentLink.Location)
471 Ветка препроцессора — #if ENABLE_ANIM_DEBUG
472   Объявляет — const bool bShowDebug = (CVarAnimNodeLegIKDebug.GetValueOnAnyThread() == 1);
473   Если (bShowDebug)
475     Вызывает DrawDebugLeg(InLegData, MyAnimInstanceProxy, FColor::Yellow)
479 Возвращает true
```

<a id="sym-1164702"></a>

## FIKChain::DrawDebugIKChain

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_LegIK.cpp, строка 482 · function

```
void FIKChain::DrawDebugIKChain(const FIKChain & IKChain,const FColor & InColor)
```

AST · строки 482–495

```
484 Ветка препроцессора — #if ENABLE_DRAW_DEBUG
485   Если (IKChain.bInitialized && IKChain.MyAnimInstanceProxy)
487     Цикл — for (int32 Index = 0; Index < IKChain.NumLinks - 1; Index++)
489       Объявляет — const FVector CurrentBoneWorldLoc = GetBoneWorldLocation(FTransform(IKChain.Links[Index].Location), IKChain.MyAnimInstanceProxy);
490       Объявляет — const FVector ParentBoneWorldLoc = GetBoneWorldLocation(FTransform(IKChain.Links[Index + 1].Location), IKChain.MyAnimInstanceProxy);
491       Вызывает IKChain.MyAnimInstanceProxy->AnimDrawDebugLine(CurrentBoneWorldLoc, ParentBoneWorldLoc, InColor, false, -1.f, 1.f)
```

<a id="sym-1164703"></a>

## FIKChain::FABRIK_ApplyLinkConstraints_Forward

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_LegIK.cpp, строка 497 · function

```
void FIKChain::FABRIK_ApplyLinkConstraints_Forward(FIKChain & IKChain,int32 LinkIndex)
```

AST · строки 497–532

```
499 Если ((LinkIndex <= 0) || (LinkIndex >= IKChain.NumLinks - 1))
501   Завершает вызов без значения
504 Объявляет — const FIKChainLink& ChildLink = IKChain.Links[LinkIndex - 1];
505 Объявляет — const FIKChainLink& CurrentLink = IKChain.Links[LinkIndex];
506 Объявляет — FIKChainLink& ParentLink = IKChain.Links[LinkIndex + 1];
508 Объявляет — const FVector ChildAxisX = (ChildLink.Location - CurrentLink.Location).GetSafeNormal();
509 Объявляет — const FVector ChildAxisY = CurrentLink.LinkAxisZ ^ ChildAxisX;
510 Объявляет — const FVector ParentAxisX = (ParentLink.Location - CurrentLink.Location).GetSafeNormal();
512 Объявляет — const double ParentCos = (ParentAxisX | ChildAxisX);
513 Объявляет — const double ParentSin = (ParentAxisX | ChildAxisY);
515 Объявляет — const bool bNeedsReorient = (ParentSin < 0.0) || (ParentCos > FMath::Cos(IKChain.MinRotationAngleRadians));
518 Если (bNeedsReorient)
521   Если (ParentCos > 0.f)
524     Записывает в ParentLink.Location значение CurrentLink.Location + CurrentLink.Length * (FMath::Cos(IKChain.MinRotationAngleRadians) * ChildAxisX + FMath::Sin(IKChain.MinRotationAngleRadians) * ChildAxisY)
526   Иначе
529     Записывает в ParentLink.Location значение CurrentLink.Location - ChildAxisX * CurrentLink.Length
```

<a id="sym-1164704"></a>

## FIKChain::FABRIK_ApplyLinkConstraints_Backward

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_LegIK.cpp, строка 534 · function

```
void FIKChain::FABRIK_ApplyLinkConstraints_Backward(FIKChain & IKChain,int32 LinkIndex)
```

AST · строки 534–569

```
536 Если ((LinkIndex <= 0) || (LinkIndex >= IKChain.NumLinks - 1))
538   Завершает вызов без значения
541 Объявляет — FIKChainLink& ChildLink = IKChain.Links[LinkIndex - 1];
542 Объявляет — const FIKChainLink& CurrentLink = IKChain.Links[LinkIndex];
543 Объявляет — const FIKChainLink& ParentLink = IKChain.Links[LinkIndex + 1];
545 Объявляет — const FVector ParentAxisX = (ParentLink.Location - CurrentLink.Location).GetSafeNormal();
546 Объявляет — const FVector ParentAxisY = CurrentLink.LinkAxisZ ^ ParentAxisX;
547 Объявляет — const FVector ChildAxisX = (ChildLink.Location - CurrentLink.Location).GetSafeNormal();
549 Объявляет — const double ChildCos = (ChildAxisX | ParentAxisX);
550 Объявляет — const double ChildSin = (ChildAxisX | ParentAxisY);
552 Объявляет — const bool bNeedsReorient = (ChildSin > 0.f) || (ChildCos > FMath::Cos(IKChain.MinRotationAngleRadians));
555 Если (bNeedsReorient)
558   Если (ChildCos > 0.f)
561     Записывает в ChildLink.Location значение CurrentLink.Location + ChildLink.Length * (FMath::Cos(IKChain.MinRotationAngleRadians) * ParentAxisX - FMath::Sin(IKChain.MinRotationAngleRadians) * ParentAxisY)
563   Иначе
566     Записывает в ChildLink.Location значение CurrentLink.Location - ParentAxisX * ChildLink.Length
```

<a id="sym-1164705"></a>

## FIKChain::FABRIK_ForwardReach

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_LegIK.cpp, строка 571 · function

```
void FIKChain::FABRIK_ForwardReach(const FVector & InTargetLocation,FIKChain & IKChain)
```

AST · строки 571–610

```
577 Объявляет — FVector EndEffectorToTarget = InTargetLocation - IKChain.Links[0].Location;
579 Объявляет — FVector EndEffectorToTargetDir;
580 Объявляет — double EndEffectToTargetSize;
581 Вызывает EndEffectorToTarget.ToDirectionAndLength(EndEffectorToTargetDir, EndEffectToTargetSize)
583 Объявляет — const double ReachStepAlpha = FMath::Clamp(CVarAnimLegIKTargetReachStepPercent.GetValueOnAnyThread(), 0.01, 0.99);
585 Объявляет — double Displacement = EndEffectToTargetSize;
586 Цикл — for (int32 LinkIndex = 1; LinkIndex < IKChain.NumLinks; LinkIndex++)
588   Объявляет — FVector EndEffectorToParent = IKChain.Links[LinkIndex].Location - IKChain.Links[0].Location;
589   Объявляет — double ParentDisplacement = (EndEffectorToParent | EndEffectorToTargetDir);
591   Записывает в Displacement значение (ParentDisplacement > 0.0) ? FMath::Min(Displacement, ParentDisplacement * ReachStepAlpha) : Displacement
594 Обновляет IKChain.Links[0].Location операцией += с EndEffectorToTargetDir * Displacement
598 Цикл — for (int32 LinkIndex = 1; LinkIndex < IKChain.NumLinks; LinkIndex++)
600   Объявляет — FIKChainLink& ChildLink = IKChain.Links[LinkIndex - 1];
601   Объявляет — FIKChainLink& CurrentLink = IKChain.Links[LinkIndex];
603   Записывает в CurrentLink.Location значение ChildLink.Location + (CurrentLink.Location - ChildLink.Location).GetSafeNormal() * ChildLink.Length
605   Если (IKChain.bEnableRotationLimit)
607     Вызывает FABRIK_ApplyLinkConstraints_Forward(IKChain, LinkIndex)
```

<a id="sym-1164706"></a>

## FIKChain::FABRIK_BackwardReach

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_LegIK.cpp, строка 612 · function

```
void FIKChain::FABRIK_BackwardReach(const FVector & InRootTargetLocation,FIKChain & IKChain)
```

AST · строки 612–651

```
618 Объявляет — FVector RootToRootTarget = InRootTargetLocation - IKChain.Links.Last().Location;
620 Объявляет — FVector RootToRootTargetDir;
621 Объявляет — float RootToRootTargetSize;
622 Вызывает RootToRootTarget.ToDirectionAndLength(RootToRootTargetDir, RootToRootTargetSize)
624 Объявляет — const double ReachStepAlpha = FMath::Clamp(CVarAnimLegIKTargetReachStepPercent.GetValueOnAnyThread(), 0.01, 0.99);
626 Объявляет — double Displacement = RootToRootTargetSize;
627 Цикл — for (int32 LinkIndex = IKChain.NumLinks - 2; LinkIndex >= 0; LinkIndex--)
629   Объявляет — FVector RootToChild = IKChain.Links[IKChain.NumLinks - 2].Location - IKChain.Links.Last().Location;
630   Объявляет — double ChildDisplacement = (RootToChild | RootToRootTargetDir);
632   Записывает в Displacement значение (ChildDisplacement > 0.0) ? FMath::Min(Displacement, ChildDisplacement * ReachStepAlpha) : Displacement
635 Обновляет IKChain.Links.Last().Location операцией += с RootToRootTargetDir * Displacement
639 Цикл — for (int32 LinkIndex = IKChain.NumLinks - 1; LinkIndex >= 1; LinkIndex--)
641   Объявляет — FIKChainLink& CurrentLink = IKChain.Links[LinkIndex];
642   Объявляет — FIKChainLink& ChildLink = IKChain.Links[LinkIndex - 1];
644   Записывает в ChildLink.Location значение CurrentLink.Location + (ChildLink.Location - CurrentLink.Location).GetSafeNormal() * ChildLink.Length
646   Если (IKChain.bEnableRotationLimit)
648     Вызывает FABRIK_ApplyLinkConstraints_Backward(IKChain, LinkIndex)
```

<a id="sym-1164707"></a>

## FindPlaneNormal

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_LegIK.cpp, строка 653 · function

```
FVector FindPlaneNormal(const TArray<FIKChainLink> & Links,const FVector & RootLocation,const FVector & TargetLocation)
```

AST · строки 653–671

```
655 Объявляет — const FVector AxisX = (TargetLocation - RootLocation).GetSafeNormal();
657 Цикл — for (int32 LinkIndex = Links.Num() - 2; LinkIndex >= 0; LinkIndex--)
659   Объявляет — const FVector AxisY = (Links[LinkIndex].Location - RootLocation).GetSafeNormal();
660   Объявляет — const FVector PlaneNormal = AxisX ^ AxisY;
663   Если (PlaneNormal.SizeSquared() > SMALL_NUMBER)
665     Возвращает PlaneNormal.GetUnsafeNormal()
670 Возвращает FVector::UpVector
```

<a id="sym-1164708"></a>

## FIKChain::SolveFABRIK

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_LegIK.cpp, строка 675 · function

```
void FIKChain::SolveFABRIK(const FVector & InTargetLocation,double InReachPrecision,int32 InMaxIterations)
```

AST · строки 675–804

```
678 Объявляет — const double ReachPrecision = FMath::Max(InReachPrecision, DOUBLE_KINDA_SMALL_NUMBER);
680 Объявляет — const FVector RootTargetLocation = Links.Last().Location;
681 Объявляет — const double PullDistributionAlpha = FMath::Clamp(CVarAnimLegIKPullDistribution.GetValueOnAnyThread(), 0.0, 1.0);
684 Объявляет — double Slop = FVector::Dist(Links[0].Location, InTargetLocation);
685 Если (Slop > ReachPrecision || bEnableRotationLimit)
687   Если (bEnableRotationLimit)
691     Объявляет — const FVector PlaneNormal = FindPlaneNormal(Links, RootTargetLocation, InTargetLocation);
693     Цикл — for (int32 LinkIndex = 1; LinkIndex < (NumLinks - 1); LinkIndex++)
695       Объявляет — const FIKChainLink& ChildLink = Links[LinkIndex - 1];
696       Объявляет — FIKChainLink& CurrentLink = Links[LinkIndex];
697       Объявляет — const FIKChainLink& ParentLink = Links[LinkIndex + 1];
699       Объявляет — const FVector ChildAxisX = (ChildLink.Location - CurrentLink.Location).GetSafeNormal();
700       Объявляет — const FVector ChildAxisY = PlaneNormal ^ ChildAxisX;
701       Объявляет — const FVector ParentAxisX = (ParentLink.Location - CurrentLink.Location).GetSafeNormal();
704       Записывает в CurrentLink.LinkAxisZ значение (ParentAxisX | ChildAxisY) > 0.f ? PlaneNormal : -PlaneNormal
708   Ветка препроцессора — #if ENABLE_ANIM_DEBUG
709     Объявляет — const bool bShowDebug = (CVarAnimNodeLegIKDebug.GetValueOnAnyThread() == 1);
710     Если (bShowDebug)
712       Вызывает DrawDebugIKChain(*this, FColor::Magenta)
717   Объявляет — const FVector PullDistributionOffset = PullDistributionAlpha * (InTargetLocation - Links[0].Location) + (1.f - PullDistributionAlpha) * (RootTargetLocation - Links.Last().Location);
718   Цикл — for (int32 LinkIndex = 0; LinkIndex < NumLinks; LinkIndex++)
720     Обновляет Links[LinkIndex].Location операцией += с PullDistributionOffset
723   Объявляет — int32 IterationCount = 1;
724   Объявляет — const int32 MaxIterations = FMath::Max(InMaxIterations, 1);
725   Тело цикла — do
727     Объявляет — const double PreviousSlop = Slop;
729     Ветка препроцессора — #if ENABLE_ANIM_DEBUG
730       Объявляет — bool bDrawDebug = bShowDebug && (IterationCount == (MaxIterations - 1));
731       Если (bDrawDebug)
731         Вызывает DrawDebugIKChain(*this, FColor::Red)
735     Если ((NumLinks > 3) && (CVarAnimLegIKAveragePull.GetValueOnAnyThread() == 1) && (Slop > 1.f))
737       Объявляет — FIKChain ForwardPull = *this;
738       Вызывает FABRIK_ForwardReach(InTargetLocation, ForwardPull)
740       Объявляет — FIKChain BackwardPull = *this;
741       Вызывает FABRIK_BackwardReach(RootTargetLocation, BackwardPull)
744       Цикл — for (int32 LinkIndex = 0; LinkIndex < NumLinks; LinkIndex++)
746         Записывает в Links[LinkIndex].Location значение 0.5f * (ForwardPull.Links[LinkIndex].Location + BackwardPull.Links[LinkIndex].Location)
749       Ветка препроцессора — #if ENABLE_ANIM_DEBUG
750         Если (bDrawDebug)
752           Вызывает DrawDebugIKChain(ForwardPull, FColor::Green)
753           Вызывает DrawDebugIKChain(BackwardPull, FColor::Blue)
757     Иначе
759       Вызывает FABRIK_ForwardReach(InTargetLocation, *this)
761       Ветка препроцессора — #if ENABLE_ANIM_DEBUG
762         Если (bDrawDebug)
762           Вызывает DrawDebugIKChain(*this, FColor::Green)
765       Вызывает FABRIK_BackwardReach(RootTargetLocation, *this)
766       Ветка препроцессора — #if ENABLE_ANIM_DEBUG
767         Если (bDrawDebug)
767           Вызывает DrawDebugIKChain(*this, FColor::Blue)
771     Записывает в Slop значение FVector::Dist(Links[0].Location, InTargetLocation) + FVector::Dist(Links.Last().Location, RootTargetLocation)
774     Если (Slop > PreviousSlop)
776       Выходит из ближайшего цикла или switch — break;
725   Условие продолжения — ((Slop > ReachPrecision) && (++IterationCount < MaxIterations))
782   Если (!Links.Last().Location.Equals(RootTargetLocation))
784     Вызывает FABRIK_BackwardReach(RootTargetLocation, *this)
788   Если (Slop <= ReachPrecision)
790     Записывает в Links[0].Location значение InTargetLocation
793   Ветка препроцессора — #if ENABLE_ANIM_DEBUG
794     Если (bShowDebug)
796       Вызывает DrawDebugIKChain(*this, FColor::Yellow)
798       Объявляет — FString DebugString = FString::Printf(TEXT("FABRIK IterationCount: [%d]/[%d], Slop: [%f]/[%f]") , IterationCount, MaxIterations, Slop, ReachPrecision);
800       Вызывает MyAnimInstanceProxy->AnimDrawDebugOnScreenMessage(DebugString, FColor::Red)
```

<a id="sym-1164709"></a>

## FAnimNode_LegIK::AdjustKneeTwist

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_LegIK.cpp, строка 806 · function

```
bool FAnimNode_LegIK::AdjustKneeTwist(FAnimLegIKData & InLegData)
```

AST · строки 806–835

```
808 Объявляет — const FVector FootFKLocation = InLegData.FKLegBoneTransforms[0].GetLocation();
809 Объявляет — const FVector FootIKLocation = InLegData.IKFootTransform.GetLocation();
811 Объявляет — const FVector HipLocation = InLegData.FKLegBoneTransforms.Last().GetLocation();
812 Объявляет — const FVector FootAxisZ = (FootIKLocation - HipLocation).GetSafeNormal();
814 Объявляет — FVector FootFKAxisX = InLegData.FKLegBoneTransforms[0].GetUnitAxis(InLegData.LegDefPtr->FootBoneForwardAxis);
815 Объявляет — FVector FootIKAxisX = InLegData.IKFootTransform.GetUnitAxis(InLegData.LegDefPtr->FootBoneForwardAxis);
818 Записывает в FootFKAxisX значение ((FootAxisZ ^ FootFKAxisX) ^ FootAxisZ)
819 Записывает в FootIKAxisX значение ((FootAxisZ ^ FootIKAxisX) ^ FootAxisZ)
822 Если (RotateLegByDeltaNormals(FootFKAxisX, FootIKAxisX, InLegData))
824   Ветка препроцессора — #if ENABLE_ANIM_DEBUG
825     Объявляет — const bool bShowDebug = (CVarAnimNodeLegIKDebug.GetValueOnAnyThread() == 1);
826     Если (bShowDebug)
828       Вызывает DrawDebugLeg(InLegData, MyAnimInstanceProxy, FColor::Magenta)
831   Возвращает true
834 Возвращает false
```

<a id="sym-1164710"></a>

## FAnimNode_LegIK::IsValidToEvaluate

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_LegIK.cpp, строка 837 · function

```
bool FAnimNode_LegIK::IsValidToEvaluate(const USkeleton * Skeleton,const FBoneContainer & RequiredBones)
```

AST · строки 837–841

```
839 Объявляет — const bool bIsEnabled = (CVarAnimLegIKEnable.GetValueOnAnyThread() == 1);
840 Возвращает bIsEnabled && (LegsData.Num() > 0)
```

<a id="sym-1164711"></a>

## PopulateLegBoneIndices

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_LegIK.cpp, строка 843 · function

```
void PopulateLegBoneIndices(FAnimLegIKData & InLegData,const FCompactPoseBoneIndex & InFootBoneIndex,const int32 & NumBonesInLimb,const FBoneContainer & RequiredBones)
```

AST · строки 843–859

```
845 Объявляет — FCompactPoseBoneIndex BoneIndex = InFootBoneIndex;
846 Если (BoneIndex != INDEX_NONE)
848   Вызывает InLegData.FKLegBoneIndices.Add(BoneIndex)
849   Объявляет — FCompactPoseBoneIndex ParentBoneIndex = RequiredBones.GetParentBoneIndex(BoneIndex);
851   Объявляет — int32 NumIterations = NumBonesInLimb;
852   Цикл с условием — while ((NumIterations-- > 0) && (ParentBoneIndex != INDEX_NONE))
854     Записывает в BoneIndex значение ParentBoneIndex
855     Вызывает InLegData.FKLegBoneIndices.Add(BoneIndex)
856     Записывает в ParentBoneIndex значение RequiredBones.GetParentBoneIndex(BoneIndex)
857   Операция — ;
```

<a id="sym-1164712"></a>

## FAnimNode_LegIK::InitializeBoneReferences

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_LegIK.cpp, строка 861 · function

```
void FAnimNode_LegIK::InitializeBoneReferences(const FBoneContainer & RequiredBones)
```

AST с фрагментами · строки 861–901

```
863 Операция — DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(InitializeBoneReferences) // Preserve FIKChain for each leg, as we're trying to maintain CachedBendDir between LOD transitions. TMap<FName, FIKChain> IKChainLUT
866 Перебор — for(const FAnimLegIKData& LegData : LegsData)
868   Если (LegData.LegDefPtr)
870     Вызывает IKChainLUT.Add(LegData.LegDefPtr->FKFootBone.BoneName, LegData.IKChain)
874 Вызывает LegsData.Reset()
875 Перебор — for (FAnimLegIKDefinition& LegDef : LegsDefinition)
877   Вызывает LegDef.IKFootBone.Initialize(RequiredBones)
878   Вызывает LegDef.FKFootBone.Initialize(RequiredBones)
880   Объявляет — FAnimLegIKData LegData;
881   Записывает в LegData.IKFootBoneIndex значение LegDef.IKFootBone.GetCompactPoseIndex(RequiredBones)
882   Объявляет — const FCompactPoseBoneIndex FKFootBoneIndex = LegDef.FKFootBone.GetCompactPoseIndex(RequiredBones);
884   Если ((LegData.IKFootBoneIndex != INDEX_NONE) && (FKFootBoneIndex != INDEX_NONE))
886     Вызывает PopulateLegBoneIndices(LegData, FKFootBoneIndex, FMath::Max(LegDef.NumBonesInLimb, 1), RequiredBones)
889     Если (LegData.FKLegBoneIndices.Num() >= 3)
891       Записывает в LegData.NumBones значение LegData.FKLegBoneIndices.Num()
892       Если (FIKChain* IKChainPtr = IKChainLUT.Find(LegDef.FKFootBone.BoneName))
894         Записывает в LegData.IKChain значение *IKChainPtr
896       Записывает в LegData.LegDefPtr значение &LegDef
897       Вызывает LegsData.Add(LegData)
```

<a id="sym-1164713"></a>

## FAnimNode_LookAt::FAnimNode_LookAt

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_LookAt.cpp, строка 23 · function

```
FAnimNode_LookAt::FAnimNode_LookAt()
```

AST · строки 23–44

```
24 Инициализирует — : LookAtLocation(FVector(100.f, 0.f, 0.f)) , LookAt_Axis(DefaultLookAtAxis) , bUseLookUpAxis(false) , InterpolationType(EInterpolationBlend::Linear) , LookUp_Axis(DefaultLookUpAxis) , LookAtClamp(0.f) , InterpolationTime(0.f) , InterpolationTriggerThreashold(0.f) #if WITH_EDITORONLY_DATA , LookAtAxis_DEPRECATED(EAxisOption::Y) , CustomLookAtAxis_DEPRECATED(FVector(0.f, 1.f, 0.f)) , LookUpAxis_DEPRECATED(EAxisOption::X) , CustomLookUpAxis_DEPRECATED(FVector(1.f, 0.f, 0.f)) #endif , CurrentLookAtLocation(ForceInitToZero) , CurrentTargetLocation(ForceInitToZero) , PreviousTargetLocation(ForceInitToZero) , AccumulatedInterpoolationTime(0.f) , CachedCurrentTargetLocation(ForceInitToZero)
43 Пустое тело функции.
```

<a id="sym-1164714"></a>

## FAnimNode_LookAt::GatherDebugData

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_LookAt.cpp, строка 46 · function

```
void FAnimNode_LookAt::GatherDebugData(FNodeDebugData & DebugData)
```

AST с фрагментами · строки 46–65

```
48 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(GatherDebugData)
49 Объявляет — FString DebugLine = DebugData.GetNodeName(this);
51 Обновляет DebugLine операцией += с "("
52 Вызывает AddDebugNodeData(DebugLine)
53 Если (LookAtTarget.HasValidSetup())
55   Обновляет DebugLine операцией += с FString::Printf(TEXT(" Bone: %s, Look At Target: %s, Look At Location: %s, Target Location : %s)"), *BoneToModify.BoneName.ToString(), *LookAtTarget.GetTargetSetup().ToString(), *LookAtLocation.ToString(), *CachedCurrentTargetLocation.ToString())
57 Иначе
59   Обновляет DebugLine операцией += с FString::Printf(TEXT(" Bone: %s, Look At Location : %s, Target Location : %s)"), *BoneToModify.BoneName.ToString(), *LookAtLocation.ToString(), *CachedCurrentTargetLocation.ToString())
62 Вызывает DebugData.AddDebugItem(DebugLine)
64 Вызывает ComponentPose.GatherDebugData(DebugData)
```

<a id="sym-1164715"></a>

## FAnimNode_LookAt::AlphaToBlendType

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_LookAt.cpp, строка 67 · function

```
float FAnimNode_LookAt::AlphaToBlendType(float InAlpha,EInterpolationBlend::Type BlendType)
```

AST · строки 67–80

```
69 Выбор ветви — switch (BlendType)
71   Ветка EInterpolationBlend::Sinusoidal
71     Возвращает FMath::Clamp<float>((FMath::Sin(InAlpha * PI - HALF_PI) + 1.f) / 2.f, 0.f, 1.f)
72   Ветка EInterpolationBlend::Cubic
72     Возвращает FMath::Clamp<float>(FMath::CubicInterp<float>(0.f, 0.f, 1.f, 0.f, InAlpha), 0.f, 1.f)
73   Ветка EInterpolationBlend::EaseInOutExponent2
73     Возвращает FMath::Clamp<float>(FMath::InterpEaseInOut<float>(0.f, 1.f, InAlpha, 2), 0.f, 1.f)
74   Ветка EInterpolationBlend::EaseInOutExponent3
74     Возвращает FMath::Clamp<float>(FMath::InterpEaseInOut<float>(0.f, 1.f, InAlpha, 3), 0.f, 1.f)
75   Ветка EInterpolationBlend::EaseInOutExponent4
75     Возвращает FMath::Clamp<float>(FMath::InterpEaseInOut<float>(0.f, 1.f, InAlpha, 4), 0.f, 1.f)
76   Ветка EInterpolationBlend::EaseInOutExponent5
76     Возвращает FMath::Clamp<float>(FMath::InterpEaseInOut<float>(0.f, 1.f, InAlpha, 5), 0.f, 1.f)
79 Возвращает InAlpha
```

<a id="sym-1164716"></a>

## FAnimNode_LookAt::EvaluateSkeletalControl_AnyThread

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_LookAt.cpp, строка 82 · function

```
void FAnimNode_LookAt::EvaluateSkeletalControl_AnyThread(FComponentSpacePoseContext & Output,TArray<FBoneTransform> & OutBoneTransforms)
```

AST с фрагментами · строки 82–160

```
84 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(EvaluateSkeletalControl_AnyThread)
85 Вызывает ANIM_MT_SCOPE_CYCLE_COUNTER_VERBOSE(LookAt, !IsInGameThread())
87 Вызывает check(OutBoneTransforms.Num() == 0)
89 Объявляет — const FBoneContainer& BoneContainer = Output.Pose.GetPose().GetBoneContainer();
90 Объявляет — const FCompactPoseBoneIndex ModifyBoneIndex = BoneToModify.GetCompactPoseIndex(BoneContainer);
91 Объявляет — FTransform ComponentBoneTransform = Output.Pose.GetComponentSpaceTransform(ModifyBoneIndex);
94 Объявляет — FTransform TargetTransform = LookAtTarget.GetTargetTransform(LookAtLocation, Output.Pose, Output.AnimInstanceProxy->GetComponentTransform());
95 Объявляет — FVector TargetLocationInComponentSpace = TargetTransform.GetLocation();
97 Объявляет — FVector OldCurrentTargetLocation = CurrentTargetLocation;
98 Объявляет — FVector NewCurrentTargetLocation = TargetLocationInComponentSpace;
100 Если ((NewCurrentTargetLocation - OldCurrentTargetLocation).SizeSquared() > InterpolationTriggerThreashold*InterpolationTriggerThreashold)
102   Если (AccumulatedInterpoolationTime >= InterpolationTime)
105     Записывает в AccumulatedInterpoolationTime значение 0.f
108   Записывает в PreviousTargetLocation значение OldCurrentTargetLocation
109   Записывает в CurrentTargetLocation значение NewCurrentTargetLocation
111 Иначе
111   Если (InterpolationTriggerThreashold == 0.f)
113     Записывает в CurrentTargetLocation значение NewCurrentTargetLocation
116 Если (InterpolationTime > 0.f)
118   Объявляет — float CurrentAlpha = AccumulatedInterpoolationTime/InterpolationTime;
120   Если (CurrentAlpha < 1.f)
122     Объявляет — float BlendAlpha = AlphaToBlendType(CurrentAlpha, InterpolationType);
124     Записывает в CurrentLookAtLocation значение FMath::Lerp(PreviousTargetLocation, CurrentTargetLocation, BlendAlpha)
127 Иначе
129   Записывает в CurrentLookAtLocation значение CurrentTargetLocation
132 Ветка препроцессора — #if UE_ENABLE_DEBUG_DRAWING
133   Записывает в CachedOriginalTransform значение ComponentBoneTransform
134   Записывает в CachedTargetCoordinate значение LookAtTarget.GetTargetTransform(FVector::ZeroVector, Output.Pose, Output.AnimInstanceProxy->GetComponentTransform())
135   Записывает в CachedPreviousTargetLocation значение PreviousTargetLocation
136   Записывает в CachedCurrentLookAtLocation значение CurrentLookAtLocation
138 Записывает в CachedCurrentTargetLocation значение CurrentTargetLocation
141 Объявляет — FVector LookAtVector = LookAt_Axis.GetTransformedAxis(ComponentBoneTransform);
143 Объявляет — FVector LookUpVector = LookUp_Axis.GetTransformedAxis(ComponentBoneTransform);
145 Объявляет — FQuat DeltaRotation = AnimationCore::SolveAim(ComponentBoneTransform, CurrentLookAtLocation, LookAtVector, bUseLookUpAxis, LookUpVector, LookAtClamp);
147 Вызывает ModifyPoseFromDeltaRotation(Output, OutBoneTransforms, ComponentBoneTransform, DeltaRotation)
150 Вызывает OutBoneTransforms.Sort(FCompareBoneTransformIndex())
152 Ветка препроцессора — #if UE_ENABLE_DEBUG_DRAWING
153   Записывает в CachedLookAtTransform значение ComponentBoneTransform
156 Вызывает TRACE_ANIM_NODE_VALUE(Output, TEXT("Bone"), BoneToModify.BoneName)
157 Вызывает TRACE_ANIM_NODE_VALUE(Output, TEXT("Look At Target"), LookAtTarget.HasValidSetup() ? LookAtTarget.GetTargetSetup() : NAME_None)
158 Вызывает TRACE_ANIM_NODE_VALUE(Output, TEXT("Look At Location"), LookAtLocation)
159 Вызывает TRACE_ANIM_NODE_VALUE(Output, TEXT("Target Location"), CachedCurrentTargetLocation)
```

<a id="sym-1164717"></a>

## FAnimNode_LookAt::EvaluateComponentSpaceInternal

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_LookAt.cpp, строка 162 · function

```
void FAnimNode_LookAt::EvaluateComponentSpaceInternal(FComponentSpacePoseContext & Context)
```

AST с фрагментами · строки 162–178

```
164 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(EvaluateComponentSpaceInternal)
165 Вызывает Super::EvaluateComponentSpaceInternal(Context)
167 Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
```

<a id="sym-1164718"></a>

## FAnimNode_LookAt::IsValidToEvaluate

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_LookAt.cpp, строка 180 · function

```
bool FAnimNode_LookAt::IsValidToEvaluate(const USkeleton * Skeleton,const FBoneContainer & RequiredBones)
```

AST · строки 180–188

```
183 Возвращает (BoneToModify.IsValidToEvaluate(RequiredBones) && // or if name isn't set (use Look At Location) or Look at bone is valid 
		// do not call isValid since that means if look at bone isn't in LOD, we won't evaluate
		// we still should evaluate as long as the BoneToModify is valid even LookAtBone isn't included in required bones (!LookAtTarget.HasTargetSetup() || LookAtTarget.IsValidToEvaluate(RequiredBones)) )
```

<a id="sym-1164719"></a>

## FAnimNode_LookAt::ConditionalDebugDraw

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_LookAt.cpp, строка 194 · function

```
void FAnimNode_LookAt::ConditionalDebugDraw(FPrimitiveDrawInterface * PDI,USkeletalMeshComponent * MeshComp) const
```

AST · строки 194–252

```
196 Объявляет — auto CalculateLookAtMatrixFromTransform = [this](const FTransform& BaseTransform) -> FMatrix { FVector TransformedLookAtAxis = BaseTransform.TransformVector(LookAt_Axis.Axis); const FVector DefaultUpVector = BaseTransform.GetUnitAxis(EAxis::Z); FVector UpVector = (bUseLookUpAxis) ? BaseTransform.TransformVector(LookUp_Axis.Axis) : DefaultUpVector; // if parallel with up vector, find something else if (FMath::Abs(FVector::DotProduct(UpVector, TransformedLookAtAxis)) > (1.f - ZERO_ANIMWEIGHT_THRESH)) { UpVector = BaseTransform.GetUnitAxis(EAxis::X); } FVector RightVector = FVector::CrossProduct(TransformedLookAtAxis, UpVector); FMatrix Matrix; FVector Location = BaseTransform.GetLocation(); Matrix.SetAxes(&TransformedLookAtAxis, &RightVector, &UpVector, &Location); return Matrix; };
215 Если (PDI && MeshComp)
217   Объявляет — FTransform LocalToWorld = MeshComp->GetComponentTransform();
218   Объявляет — FTransform ComponentTransform = CachedOriginalTransform * LocalToWorld;
219   Объявляет — FTransform LookAtTransform = CachedLookAtTransform * LocalToWorld;
220   Объявляет — FTransform TargetTrasnform = CachedTargetCoordinate * LocalToWorld;
221   Объявляет — FVector BoneLocation = LookAtTransform.GetLocation();
224   Объявляет — const bool bUseInterpolation = InterpolationTime > 0.f;
225   Если (bUseInterpolation)
228     Вызывает DrawDashedLine(PDI, BoneLocation, LocalToWorld.TransformPosition(CachedPreviousTargetLocation), FColor(0, 255, 0), 5.f, SDPG_World)
232   Вызывает DrawDashedLine(PDI, BoneLocation, LocalToWorld.TransformPosition(CachedCurrentLookAtLocation), FColor::Yellow, 5.f, SDPG_World)
233   Вызывает DrawWireStar(PDI, CachedCurrentLookAtLocation, 5.0f, FColor::Yellow, SDPG_World)
236   Вызывает DrawDashedLine(PDI, BoneLocation, LocalToWorld.TransformPosition(CachedCurrentTargetLocation), FColor::Blue, 5.f, SDPG_World)
237   Вызывает DrawWireStar(PDI, CachedCurrentTargetLocation, 5.0f, FColor::Blue, SDPG_World)
240   Если (LookAtClamp > 0.f)
242     Объявляет — float Angle = FMath::DegreesToRadians(LookAtClamp);
243     Объявляет — float ConeSize = 30.f;
244     Вызывает DrawCone(PDI, FScaleMatrix(ConeSize) * CalculateLookAtMatrixFromTransform(ComponentTransform), Angle, Angle, 20, false, FLinearColor::Green, GEngine->DebugEditorMaterial->GetRenderProxy(), SDPG_World)
248   Вызывает DrawDirectionalArrow(PDI, CalculateLookAtMatrixFromTransform(LookAtTransform), FLinearColor::Red, 20, 5, SDPG_World)
249   Вызывает DrawCoordinateSystem(PDI, BoneLocation, LookAtTransform.GetRotation().Rotator(), 20.f, SDPG_Foreground)
250   Вызывает DrawCoordinateSystem(PDI, TargetTrasnform.GetLocation(), TargetTrasnform.GetRotation().Rotator(), 20.f, SDPG_Foreground)
```

<a id="sym-1164720"></a>

## FAnimNode_LookAt::ConditionalDebugDraw::__anon2b588adb0102

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_LookAt.cpp, строка 197 · function

```
FMatrix FAnimNode_LookAt::ConditionalDebugDraw::__anon2b588adb0102(const FTransform& BaseTransform)
```

Лямбда AST · строки 197–212

```
196 Захват лямбды — [this]
198 Объявляет — FVector TransformedLookAtAxis = BaseTransform.TransformVector(LookAt_Axis.Axis);
199 Объявляет — const FVector DefaultUpVector = BaseTransform.GetUnitAxis(EAxis::Z);
200 Объявляет — FVector UpVector = (bUseLookUpAxis) ? BaseTransform.TransformVector(LookUp_Axis.Axis) : DefaultUpVector;
202 Если (FMath::Abs(FVector::DotProduct(UpVector, TransformedLookAtAxis)) > (1.f - ZERO_ANIMWEIGHT_THRESH))
204   Записывает в UpVector значение BaseTransform.GetUnitAxis(EAxis::X)
207 Объявляет — FVector RightVector = FVector::CrossProduct(TransformedLookAtAxis, UpVector);
208 Объявляет — FMatrix Matrix;
209 Объявляет — FVector Location = BaseTransform.GetLocation();
210 Вызывает Matrix.SetAxes(&TransformedLookAtAxis, &RightVector, &UpVector, &Location)
211 Возвращает Matrix
```

<a id="sym-1164721"></a>

## FAnimNode_LookAt::InitializeBoneReferences

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_LookAt.cpp, строка 255 · function

```
void FAnimNode_LookAt::InitializeBoneReferences(const FBoneContainer & RequiredBones)
```

AST с фрагментами · строки 255–260

```
257 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(InitializeBoneReferences)
258 Вызывает BoneToModify.Initialize(RequiredBones)
259 Вызывает LookAtTarget.InitializeBoneReferences(RequiredBones)
```

<a id="sym-1164722"></a>

## FAnimNode_LookAt::UpdateInternal

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_LookAt.cpp, строка 262 · function

```
void FAnimNode_LookAt::UpdateInternal(const FAnimationUpdateContext & Context)
```

AST с фрагментами · строки 262–268

```
264 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(UpdateInternal)
265 Вызывает FAnimNode_SkeletalControlBase::UpdateInternal(Context)
267 Записывает в AccumulatedInterpoolationTime значение FMath::Clamp(AccumulatedInterpoolationTime+Context.GetDeltaTime(), 0.f, InterpolationTime)
267 Операция — ;
```

<a id="sym-1164723"></a>

## FAnimNode_LookAt::Initialize_AnyThread

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_LookAt.cpp, строка 270 · function

```
void FAnimNode_LookAt::Initialize_AnyThread(const FAnimationInitializeContext & Context)
```

AST с фрагментами · строки 270–290

```
272 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(Initialize_AnyThread)
273 Вызывает FAnimNode_SkeletalControlBase::Initialize_AnyThread(Context)
275 Вызывает LookAtTarget.Initialize(Context.AnimInstanceProxy)
278 Вызывает LookUp_Axis.Initialize()
279 Если (LookUp_Axis.Axis.IsZero())
281   Вызывает UE_LOGF(LogAnimation, Warning, "Zero-length look-up axis specified in LookAt node. Reverting to default. Instance:%ls", *GetFullNameSafe(Context.GetAnimInstanceObject()))
282   Записывает в LookUp_Axis.Axis значение DefaultLookUpAxis
284 Вызывает LookAt_Axis.Initialize()
285 Если (LookAt_Axis.Axis.IsZero())
287   Вызывает UE_LOGF(LogAnimation, Warning, "Zero-length look-at axis specified in LookAt node. Reverting to default. Instance:%ls", *GetFullNameSafe(Context.GetAnimInstanceObject()))
288   Записывает в LookAt_Axis.Axis значение DefaultLookAtAxis
```

<a id="sym-1164724"></a>

## FAnimNode_LookAt::ModifyPoseFromDeltaRotation

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_LookAt.cpp, строка 292 · function

```
void FAnimNode_LookAt::ModifyPoseFromDeltaRotation(FComponentSpacePoseContext & Output,TArray<FBoneTransform> & OutBoneTransforms,FTransform & InOutBoneToModifyTransform,const FQuat & DeltaRotation)
```

AST · строки 292–297

```
294 Вызывает InOutBoneToModifyTransform.SetRotation(DeltaRotation * InOutBoneToModifyTransform.GetRotation())
295 Объявляет — const FCompactPoseBoneIndex BoneToModifyIndex = BoneToModify.GetCompactPoseIndex(Output.Pose.GetPose().GetBoneContainer());
296 Вызывает OutBoneTransforms.Add(FBoneTransform(BoneToModifyIndex, InOutBoneToModifyTransform))
```

<a id="sym-1164725"></a>

## FAnimNode_ModifyBone::FAnimNode_ModifyBone

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_ModifyBone.cpp, строка 14 · function

```
FAnimNode_ModifyBone::FAnimNode_ModifyBone()
```

AST · строки 14–25

```
15 Инициализирует — : Translation(FVector::ZeroVector) , Rotation(FRotator::ZeroRotator) , Scale(FVector(1.0f)) , TranslationMode(BMM_Ignore) , RotationMode(BMM_Ignore) , ScaleMode(BMM_Ignore) , TranslationSpace(BCS_ComponentSpace) , RotationSpace(BCS_ComponentSpace) , ScaleSpace(BCS_ComponentSpace)
24 Пустое тело функции.
```

<a id="sym-1164726"></a>

## FAnimNode_ModifyBone::GatherDebugData

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_ModifyBone.cpp, строка 27 · function

```
void FAnimNode_ModifyBone::GatherDebugData(FNodeDebugData & DebugData)
```

AST с фрагментами · строки 27–38

```
29 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(GatherDebugData)
30 Объявляет — FString DebugLine = DebugData.GetNodeName(this);
32 Обновляет DebugLine операцией += с "("
33 Вызывает AddDebugNodeData(DebugLine)
34 Обновляет DebugLine операцией += с FString::Printf(TEXT(" Target: %s)"), *BoneToModify.BoneName.ToString())
35 Вызывает DebugData.AddDebugItem(DebugLine)
37 Вызывает ComponentPose.GatherDebugData(DebugData)
```

<a id="sym-1164727"></a>

## FAnimNode_ModifyBone::EvaluateSkeletalControl_AnyThread

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_ModifyBone.cpp, строка 40 · function

```
void FAnimNode_ModifyBone::EvaluateSkeletalControl_AnyThread(FComponentSpacePoseContext & Output,TArray<FBoneTransform> & OutBoneTransforms)
```

AST с фрагментами · строки 40–114

```
42 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(EvaluateSkeletalControl_AnyThread)
43 Вызывает ANIM_MT_SCOPE_CYCLE_COUNTER_VERBOSE(ModifyBone, !IsInGameThread())
45 Вызывает check(OutBoneTransforms.Num() == 0)
50 Объявляет — const FBoneContainer& BoneContainer = Output.Pose.GetPose().GetBoneContainer();
52 Объявляет — FCompactPoseBoneIndex CompactPoseBoneToModify = BoneToModify.GetCompactPoseIndex(BoneContainer);
53 Объявляет — FTransform NewBoneTM = Output.Pose.GetComponentSpaceTransform(CompactPoseBoneToModify);
54 Объявляет — FTransform ComponentTransform = Output.AnimInstanceProxy->GetComponentTransform();
56 Если (ScaleMode != BMM_Ignore)
59   Вызывает FAnimationRuntime::ConvertCSTransformToBoneSpace(ComponentTransform, Output.Pose, NewBoneTM, CompactPoseBoneToModify, ScaleSpace)
61   Если (ScaleMode == BMM_Additive)
63     Вызывает NewBoneTM.SetScale3D(NewBoneTM.GetScale3D() * Scale)
65   Иначе
67     Вызывает NewBoneTM.SetScale3D(Scale)
71   Вызывает FAnimationRuntime::ConvertBoneSpaceTransformToCS(ComponentTransform, Output.Pose, NewBoneTM, CompactPoseBoneToModify, ScaleSpace)
74 Если (RotationMode != BMM_Ignore)
77   Вызывает FAnimationRuntime::ConvertCSTransformToBoneSpace(ComponentTransform, Output.Pose, NewBoneTM, CompactPoseBoneToModify, RotationSpace)
79   Объявляет — const FQuat BoneQuat(Rotation);
80   Если (RotationMode == BMM_Additive)
82     Вызывает NewBoneTM.SetRotation(BoneQuat * NewBoneTM.GetRotation())
84   Иначе
86     Вызывает NewBoneTM.SetRotation(BoneQuat)
90   Вызывает FAnimationRuntime::ConvertBoneSpaceTransformToCS(ComponentTransform, Output.Pose, NewBoneTM, CompactPoseBoneToModify, RotationSpace)
93 Если (TranslationMode != BMM_Ignore)
96   Вызывает FAnimationRuntime::ConvertCSTransformToBoneSpace(ComponentTransform, Output.Pose, NewBoneTM, CompactPoseBoneToModify, TranslationSpace)
98   Если (TranslationMode == BMM_Additive)
100     Вызывает NewBoneTM.AddToTranslation(Translation)
102   Иначе
104     Вызывает NewBoneTM.SetTranslation(Translation)
108   Вызывает FAnimationRuntime::ConvertBoneSpaceTransformToCS(ComponentTransform, Output.Pose, NewBoneTM, CompactPoseBoneToModify, TranslationSpace)
111 Вызывает OutBoneTransforms.Add( FBoneTransform(BoneToModify.GetCompactPoseIndex(BoneContainer), NewBoneTM) )
113 Вызывает TRACE_ANIM_NODE_VALUE(Output, TEXT("Target"), BoneToModify.BoneName)
```

<a id="sym-1164728"></a>

## FAnimNode_ModifyBone::IsValidToEvaluate

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_ModifyBone.cpp, строка 116 · function

```
bool FAnimNode_ModifyBone::IsValidToEvaluate(const USkeleton * Skeleton,const FBoneContainer & RequiredBones)
```

AST · строки 116–120

```
119 Возвращает (BoneToModify.IsValidToEvaluate(RequiredBones))
```

<a id="sym-1164729"></a>

## FAnimNode_ModifyBone::InitializeBoneReferences

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_ModifyBone.cpp, строка 122 · function

```
void FAnimNode_ModifyBone::InitializeBoneReferences(const FBoneContainer & RequiredBones)
```

AST с фрагментами · строки 122–126

```
124 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(InitializeBoneReferences)
125 Вызывает BoneToModify.Initialize(RequiredBones)
```

<a id="sym-1164730"></a>

## FAnimNode_ObserveBone::FAnimNode_ObserveBone

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_ObserveBone.cpp, строка 14 · function

```
FAnimNode_ObserveBone::FAnimNode_ObserveBone()
```

AST · строки 14–21

```
15 Инициализирует — : DisplaySpace(BCS_ComponentSpace) , bRelativeToRefPose(false) , Translation(FVector::ZeroVector) , Rotation(FRotator::ZeroRotator) , Scale(FVector(1.0f))
20 Пустое тело функции.
```

<a id="sym-1164731"></a>

## FAnimNode_ObserveBone::GatherDebugData

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_ObserveBone.cpp, строка 23 · function

```
void FAnimNode_ObserveBone::GatherDebugData(FNodeDebugData & DebugData)
```

AST с фрагментами · строки 23–31

```
25 Фрагмент с неоднозначным синтаксисом — DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(GatherDebugData) const
26 Объявляет — FString DebugLine = FString::Printf(TEXT("(Bone: %s has T(%s), R(%s), S(%s))"), *BoneToObserve.BoneName.ToString(), *Translation.ToString(), *Rotation.Euler().ToString(), *Scale.ToString());
28 Вызывает DebugData.AddDebugItem(DebugLine)
30 Вызывает ComponentPose.GatherDebugData(DebugData)
```

<a id="sym-1164732"></a>

## FAnimNode_ObserveBone::EvaluateSkeletalControl_AnyThread

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_ObserveBone.cpp, строка 33 · function

```
void FAnimNode_ObserveBone::EvaluateSkeletalControl_AnyThread(FComponentSpacePoseContext & Output,TArray<FBoneTransform> & OutBoneTransforms)
```

AST с фрагментами · строки 33–62

```
35 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(EvaluateSkeletalControl_AnyThread)
36 Вызывает ANIM_MT_SCOPE_CYCLE_COUNTER_VERBOSE(ObserveBone, !IsInGameThread())
38 Объявляет — const FBoneContainer& BoneContainer = Output.Pose.GetPose().GetBoneContainer();
40 Объявляет — const FCompactPoseBoneIndex BoneIndex = BoneToObserve.GetCompactPoseIndex(BoneContainer);
41 Объявляет — FTransform BoneTM = Output.Pose.GetComponentSpaceTransform(BoneIndex);
44 Вызывает FAnimationRuntime::ConvertCSTransformToBoneSpace(Output.AnimInstanceProxy->GetComponentTransform(), Output.Pose, BoneTM, BoneIndex, DisplaySpace)
47 Если (bRelativeToRefPose)
49   Объявляет — const FTransform& SourceOrigRef = BoneContainer.GetRefPoseArray()[BoneToObserve.BoneIndex];
50   Записывает в BoneTM значение BoneTM.GetRelativeTransform(SourceOrigRef)
54 Записывает в Translation значение BoneTM.GetTranslation()
55 Записывает в Rotation значение BoneTM.GetRotation().Rotator()
56 Записывает в Scale значение BoneTM.GetScale3D()
58 Вызывает TRACE_ANIM_NODE_VALUE(Output, TEXT("Bone"), BoneToObserve.BoneName)
59 Вызывает TRACE_ANIM_NODE_VALUE(Output, TEXT("Translation"), Translation)
60 Вызывает TRACE_ANIM_NODE_VALUE(Output, TEXT("Rotation"), Rotation.Euler())
61 Вызывает TRACE_ANIM_NODE_VALUE(Output, TEXT("Scale"), Scale)
```

<a id="sym-1164733"></a>

## FAnimNode_ObserveBone::IsValidToEvaluate

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_ObserveBone.cpp, строка 64 · function

```
bool FAnimNode_ObserveBone::IsValidToEvaluate(const USkeleton * Skeleton,const FBoneContainer & RequiredBones)
```

AST · строки 64–67

```
66 Возвращает (BoneToObserve.IsValidToEvaluate(RequiredBones))
```

<a id="sym-1164734"></a>

## FAnimNode_ObserveBone::InitializeBoneReferences

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_ObserveBone.cpp, строка 69 · function

```
void FAnimNode_ObserveBone::InitializeBoneReferences(const FBoneContainer & RequiredBones)
```

AST с фрагментами · строки 69–73

```
71 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(InitializeBoneReferences)
72 Вызывает BoneToObserve.Initialize(RequiredBones)
```

<a id="sym-1164735"></a>

## FAnimNode_ResetRoot::FAnimNode_ResetRoot

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_ResetRoot.cpp, строка 13 · function

```
FAnimNode_ResetRoot::FAnimNode_ResetRoot()
```

AST · строки 13–15

```
14 Пустое тело функции.
```

<a id="sym-1164736"></a>

## FAnimNode_ResetRoot::GatherDebugData

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_ResetRoot.cpp, строка 17 · function

```
void FAnimNode_ResetRoot::GatherDebugData(FNodeDebugData & DebugData)
```

AST с фрагментами · строки 17–28

```
19 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(GatherDebugData)
20 Объявляет — FString DebugLine = DebugData.GetNodeName(this);
22 Обновляет DebugLine операцией += с "("
23 Вызывает AddDebugNodeData(DebugLine)
24 Обновляет DebugLine операцией += с FString::Printf(TEXT(")"))
25 Вызывает DebugData.AddDebugItem(DebugLine)
27 Вызывает ComponentPose.GatherDebugData(DebugData)
```

<a id="sym-1164737"></a>

## FAnimNode_ResetRoot::EvaluateSkeletalControl_AnyThread

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_ResetRoot.cpp, строка 30 · function

```
void FAnimNode_ResetRoot::EvaluateSkeletalControl_AnyThread(FComponentSpacePoseContext & Output,TArray<FBoneTransform> & OutBoneTransforms)
```

AST с фрагментами · строки 30–52

```
32 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(EvaluateSkeletalControl_AnyThread)
33 Вызывает ANIM_MT_SCOPE_CYCLE_COUNTER_VERBOSE(ResetRoot, !IsInGameThread())
35 Вызывает check(OutBoneTransforms.IsEmpty())
37 Объявляет — FCSPose<FCompactPose>& CSPose = Output.Pose;
38 Объявляет — const FBoneContainer& BoneContainer = CSPose.GetPose().GetBoneContainer();
41 Объявляет — const FCompactPoseBoneIndex RootBoneIndex = FCompactPoseBoneIndex(0);
42 Объявляет — const FTransform RootTransform = BoneContainer.GetRefPoseTransform(RootBoneIndex);
44 Вызывает OutBoneTransforms.Reserve(RootChildren.Num() + 1)
45 Вызывает OutBoneTransforms.Add(FBoneTransform(RootBoneIndex, RootTransform))
46 Цикл — for (int32 Index = 0; Index < RootChildren.Num(); Index++)
48   Вызывает OutBoneTransforms.Add(FBoneTransform(RootChildren[Index], CSPose.GetComponentSpaceTransform(RootChildren[Index])))
51 Вызывает OutBoneTransforms.Sort(FCompareBoneTransformIndex())
```

<a id="sym-1164738"></a>

## FAnimNode_ResetRoot::IsValidToEvaluate

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_ResetRoot.cpp, строка 54 · function

```
bool FAnimNode_ResetRoot::IsValidToEvaluate(const USkeleton * Skeleton,const FBoneContainer & RequiredBones)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 54–57

```
56 Возвращает true
```

<a id="sym-1164739"></a>

## FAnimNode_ResetRoot::OnInitializeAnimInstance

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_ResetRoot.cpp, строка 59 · function

```
void FAnimNode_ResetRoot::OnInitializeAnimInstance(const FAnimInstanceProxy * InProxy,const UAnimInstance * InAnimInstance)
```

AST · строки 59–61

```
60 Пустое тело функции.
```

<a id="sym-1164740"></a>

## FAnimNode_ResetRoot::InitializeBoneReferences

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_ResetRoot.cpp, строка 63 · function

```
void FAnimNode_ResetRoot::InitializeBoneReferences(const FBoneContainer & RequiredBones)
```

AST с фрагментами · строки 63–79

```
65 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(InitializeBoneReferences)
67 Вызывает RootChildren.Reset()
69 Объявляет — const int32 NumCompactPoseBones = RequiredBones.GetCompactPoseNumBones();
70 Цикл — for (int32 Index = 0; Index < NumCompactPoseBones; Index++)
72   Объявляет — const FCompactPoseBoneIndex BoneIndex = FCompactPoseBoneIndex(Index);
73   Объявляет — const FCompactPoseBoneIndex ParentBoneIndex = RequiredBones.GetParentBoneIndex(BoneIndex);
74   Если (ParentBoneIndex == 0)
76     Вызывает RootChildren.Add(BoneIndex)
```

<a id="sym-1164741"></a>

## LLM_DEFINE_TAG

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_RigidBody.cpp, строка 41 · prototype

```
LLM_DEFINE_TAG(Animation_RigidBody)
```

[Одноимённые определения макроса](macros.md#macro-1525)

<a id="sym-1164742"></a>

## DEFINE_STAT

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_RigidBody.cpp, строка 50 · prototype

```
DEFINE_STAT(STAT_RigidBodyNodeInitTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1164743"></a>

## DEFINE_STAT

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_RigidBody.cpp, строка 51 · prototype

```
DEFINE_STAT(STAT_RigidBodyNodeInitTime_SetupSimulation)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1164744"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_RigidBody.cpp, строка 56 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogRBAN,Warning,Warning)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1164745"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_RigidBody.cpp, строка 58 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogRBAN,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1164746"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_RigidBody.cpp, строка 60 · prototype

```
DEFINE_LOG_CATEGORY(LogRBAN)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1164747"></a>

## FSimSpaceSettings::FSimSpaceSettings

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_RigidBody.cpp, строка 152 · function

```
FSimSpaceSettings::FSimSpaceSettings()
```

AST · строки 152–167

```
153 Инициализирует — : WorldAlpha(0) , VelocityScaleZ(1) , DampingAlpha(1) , MaxLinearVelocity(10000) , MaxAngularVelocity(10000) , MaxLinearAcceleration(10000) , MaxAngularAcceleration(10000) #if WITH_EDITORONLY_DATA , ExternalLinearDrag_DEPRECATED(0) #endif , ExternalLinearDragV(FVector::ZeroVector) , ExternalLinearVelocity(FVector::ZeroVector) , ExternalAngularVelocity(FVector::ZeroVector)
166 Пустое тело функции.
```

<a id="sym-1164748"></a>

## FSimSpaceSettings::PostSerialize

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_RigidBody.cpp, строка 169 · function

```
void FSimSpaceSettings::PostSerialize(const FArchive & Ar)
```

AST · строки 169–180

```
171 Ветка препроцессора — #if WITH_EDITORONLY_DATA
172   Если (Ar.IsLoading())
174     Если (ExternalLinearDrag_DEPRECATED != 0.0f)
176       Записывает в ExternalLinearDragV значение FVector(ExternalLinearDrag_DEPRECATED, ExternalLinearDrag_DEPRECATED, ExternalLinearDrag_DEPRECATED)
```

<a id="sym-1164749"></a>

## FAnimNode_RigidBody::FAnimNode_RigidBody

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_RigidBody.cpp, строка 183 · function

```
FAnimNode_RigidBody::FAnimNode_RigidBody()
```

AST · строки 183–252

```
184 Инициализирует — : OverridePhysicsAsset(nullptr) , PreviousCompWorldSpaceTM() , CurrentTransform() , PreviousTransform() , UsePhysicsAsset(nullptr) , OverrideWorldGravity(0.0f) , ExternalForce(0.0f) , ComponentLinearAccScale(0.0f) , ComponentLinearVelScale(0.0f) , ComponentAppliedLinearAccClamp(10000.0f) , SimSpaceSettings() , CachedBoundsScale(1.2f) , BaseBoneRef() , OverlapChannel(ECC_WorldStatic) , SimulationSpace(ESimulationSpace::ComponentSpace) , bForceDisableCollisionBetweenConstraintBodies(false) , bUseExternalClothCollision(false) , ResetSimulatedTeleportType(ETeleportType::None) , bEnableWorldGeometry(false) , bOverrideWorldGravity(false) , bTransferBoneVelocities(false) , bFreezeIncomingPoseOnStart(false) , bClampLinearTranslationLimitToRefPose(false) , bAllowPoseScalePropagation(true) , WorldSpaceMinimumScale(0.01f) , EvaluationResetTime(0.01f) , bEnabled(false) , bSimulationStarted(false) , bCheckForBodyTransformInit(false) #if WITH_EDITORONLY_DATA , bComponentSpaceSimulation_DEPRECATED(true) #endif , SimulationTiming(ESimulationTiming::Default) , WorldTimeSeconds(0.0) , LastEvalTimeSeconds(0.0) , AccumulatedDeltaTime(0.0f) , AnimPhysicsMinDeltaTime(0.0f) , bSimulateAnimPhysicsAfterReset(false) , SkelMeshCompWeakPtr() , PhysicsSimulation(nullptr) , SolverSettings() , SolverIterations() , SimulationTask() , OutputBoneData() , Bodies() , SkeletonBoneIndexToBodyIndex() , BodyAnimData() , Constraints() , PendingRadialForces() , PerSolverField() , ComponentsInSim() , ComponentsInSimTick(0) , WorldSpaceGravity(0.0f) , TotalMass(0.0) , CachedBounds(FVector::ZeroVector, 0.0f) , QueryParams(NAME_None, FCollisionQueryParams::GetUnknownStatId()) , PhysScene(nullptr) , UnsafeWorld(nullptr) , UnsafeOwner(nullptr) , CapturedBoneVelocityBoneContainer() , CapturedBoneVelocityPose() , CapturedFrozenPose() , CapturedFrozenCurves() , PreviousComponentLinearVelocity(0.0f) , PreviousSimulationSpaceTransform() , PreviousPreviousSimulationSpaceTransform() , PreviousDt(1.0f/30.0f)
251 Пустое тело функции.
```

<a id="sym-1164750"></a>

## FAnimNode_RigidBody::~FAnimNode_RigidBody

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_RigidBody.cpp, строка 254 · function

```
FAnimNode_RigidBody::~FAnimNode_RigidBody()
```

Передаёт управление DestroyPhysicsSimulation без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 254–257

```
256 Вызывает DestroyPhysicsSimulation()
```

<a id="sym-1164751"></a>

## FAnimNode_RigidBody::GatherDebugData

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_RigidBody.cpp, строка 259 · function

```
void FAnimNode_RigidBody::GatherDebugData(FNodeDebugData & DebugData)
```

AST с фрагментами · строки 259–275

```
261 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(GatherDebugData)
262 Объявляет — FString DebugLine = DebugData.GetNodeName(this);
264 Обновляет DebugLine операцией += с "("
265 Вызывает AddDebugNodeData(DebugLine)
266 Обновляет DebugLine операцией += с ")"
268 Вызывает DebugData.AddDebugItem(DebugLine)
270 Объявляет — const bool bUsingFrozenPose = bFreezeIncomingPoseOnStart && bSimulationStarted && (CapturedFrozenPose.GetPose().GetNumBones() > 0);
271 Если (!bUsingFrozenPose)
273   Вызывает ComponentPose.GatherDebugData(DebugData)
```

<a id="sym-1164752"></a>

## FAnimNode_RigidBody::Initialize_AnyThread

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_RigidBody.cpp, строка 277 · function

```
void FAnimNode_RigidBody::Initialize_AnyThread(const FAnimationInitializeContext & Context)
```

AST · строки 277–287

```
279 Вызывает Super::Initialize_AnyThread(Context)
281 Ветка препроцессора — #if WITH_EDITOR
282   Если (GIsReinstancing)
284     Вызывает InitPhysics(Cast<UAnimInstance>(Context.GetAnimInstanceObject()))
```

<a id="sym-1164753"></a>

## FAnimNode_RigidBody::UpdateComponentPose_AnyThread

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_RigidBody.cpp, строка 289 · function

```
void FAnimNode_RigidBody::UpdateComponentPose_AnyThread(const FAnimationUpdateContext & Context)
```

AST с фрагментами · строки 289–313

```
291 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(UpdateComponentPose_AnyThread)
293 Если (bFreezeIncomingPoseOnStart && bSimulationStarted && ResetSimulatedTeleportType == ETeleportType::None)
297   Если (CapturedFrozenPose.GetPose().GetNumBones() > 0)
300   Иначе
304     Объявляет — FAnimationUpdateContext FrozenContext = Context.FractionalWeightAndTime(1.f, 0.f);
306     Вызывает Super::UpdateComponentPose_AnyThread(FrozenContext)
309 Иначе
311   Вызывает Super::UpdateComponentPose_AnyThread(Context)
```

<a id="sym-1164754"></a>

## FAnimNode_RigidBody::EvaluateComponentPose_AnyThread

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_RigidBody.cpp, строка 315 · function

```
void FAnimNode_RigidBody::EvaluateComponentPose_AnyThread(FComponentSpacePoseContext & Output)
```

AST с фрагментами · строки 315–347

```
317 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(EvaluateComponentPose_AnyThread)
318 Если (bFreezeIncomingPoseOnStart && bSimulationStarted)
322   Если (ResetSimulatedTeleportType == ETeleportType::None && (CapturedFrozenPose.GetPose().GetNumBones() > 0))
324     Вызывает Output.Pose.CopyPose(CapturedFrozenPose)
325     Вызывает Output.Curve.CopyFrom(CapturedFrozenCurves)
328   Иначе
330     Вызывает Super::EvaluateComponentPose_AnyThread(Output)
331     Вызывает CapturedFrozenPose.CopyPose(Output.Pose)
332     Вызывает CapturedFrozenCurves.CopyFrom(Output.Curve)
335 Иначе
337   Вызывает Super::EvaluateComponentPose_AnyThread(Output)
342 Если (bTransferBoneVelocities && !bSimulationStarted)
344   Вызывает CapturedBoneVelocityPose.CopyPose(Output.Pose)
345   Вызывает CapturedBoneVelocityPose.CopyAndAssignBoneContainer(CapturedBoneVelocityBoneContainer)
```

<a id="sym-1164755"></a>

## FAnimNode_RigidBody::InitializeNewBodyTransformsDuringSimulation

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_RigidBody.cpp, строка 349 · function

```
void FAnimNode_RigidBody::InitializeNewBodyTransformsDuringSimulation(FComponentSpacePoseContext & Output,const FTransform & ComponentTransform,const FTransform & BaseBoneTM)
```

AST · строки 349–385

```
351 Перебор — for (const FOutputBoneData& OutputData : OutputBoneData)
353   Объявляет — const int32 BodyIndex = OutputData.BodyIndex;
354   Объявляет — FBodyAnimData& BodyData = BodyAnimData[BodyIndex];
355   Если (!BodyData.bBodyTransformInitialized)
357     Записывает в BodyData.bBodyTransformInitialized значение true
360     Если (OutputData.ParentBodyIndex != INDEX_NONE)
362       Вызывает ensure(BodyAnimData[OutputData.ParentBodyIndex].bBodyTransformInitialized)
364       Объявляет — FTransform BodyRelativeTransform = FTransform::Identity;
365       Перебор — for (const FCompactPoseBoneIndex& CompactBoneIndex : OutputData.BoneIndicesToParentBody)
367         Объявляет — const FTransform& LocalSpaceTM = Output.Pose.GetLocalSpaceTransform(CompactBoneIndex);
368         Записывает в BodyRelativeTransform значение BodyRelativeTransform * LocalSpaceTM
371       Объявляет — const FTransform WSBodyTM = BodyRelativeTransform * Bodies[OutputData.ParentBodyIndex]->GetWorldTransform();
372       Вызывает Bodies[BodyIndex]->InitWorldTransform(WSBodyTM)
373       Записывает в BodyAnimData[BodyIndex].RefPoseLength значение static_cast<float>(BodyRelativeTransform.GetLocation().Size())
376     Иначе
378       Объявляет — const FTransform& ComponentSpaceTM = Output.Pose.GetComponentSpaceTransform(OutputData.CompactPoseBoneIndex);
379       Объявляет — const FTransform BodyTM = ConvertCSTransformToSimSpace(SimulationSpace, ComponentSpaceTM, ComponentTransform, BaseBoneTM);
381       Вызывает Bodies[BodyIndex]->InitWorldTransform(BodyTM)
```

<a id="sym-1164756"></a>

## FAnimNode_RigidBody::InitSimulationSpace

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_RigidBody.cpp, строка 387 · function

```
void FAnimNode_RigidBody::InitSimulationSpace(const FTransform & ComponentToWorld,const FTransform & BoneToComponent)
```

AST · строки 387–395

```
391 Объявляет — FTransform SimulationSpaceTransform = SpaceToWorldTransform(SimulationSpace, ComponentToWorld, BoneToComponent);
392 Записывает в PreviousSimulationSpaceTransform значение SimulationSpaceTransform
393 Записывает в PreviousPreviousSimulationSpaceTransform значение SimulationSpaceTransform
394 Записывает в PreviousDt значение 1.0f / 30.0f
```

<a id="sym-1164757"></a>

## FAnimNode_RigidBody::CalculateSimulationSpaceMotion

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_RigidBody.cpp, строка 397 · function

```
void FAnimNode_RigidBody::CalculateSimulationSpaceMotion(ESimulationSpace Space,const FTransform & SimulationSpaceTransform,const FTransform & ComponentToWorld,const float Dt,const FSimSpaceSettings & Settings,FVector & SpaceLinearVel,FVector & SpaceAngularVel,FVector & SpaceLinearAcc,FVector & SpaceAngularAcc)
```

AST · строки 397–462

```
408 Записывает в SpaceLinearVel значение FVector::ZeroVector
409 Записывает в SpaceAngularVel значение FVector::ZeroVector
410 Записывает в SpaceLinearAcc значение FVector::ZeroVector
411 Записывает в SpaceAngularAcc значение FVector::ZeroVector
414 Если ((Settings.WorldAlpha == 0.0f) || (Dt < UE_SMALL_NUMBER))
416   Завершает вызов без значения
420 Если (Space == ESimulationSpace::WorldSpace)
422   Записывает в SpaceLinearVel значение Settings.ExternalLinearVelocity
423   Записывает в SpaceAngularVel значение Settings.ExternalAngularVelocity
424   Завершает вызов без значения
428 Объявляет — FVector PrevSpaceLinearVel = Chaos::FVec3::CalculateVelocity(PreviousPreviousSimulationSpaceTransform.GetTranslation(), PreviousSimulationSpaceTransform.GetTranslation(), PreviousDt);
429 Записывает в SpaceLinearVel значение Chaos::FVec3::CalculateVelocity(PreviousSimulationSpaceTransform.GetTranslation(), SimulationSpaceTransform.GetTranslation(), Dt)
430 Записывает в SpaceLinearAcc значение (SpaceLinearVel - PrevSpaceLinearVel) / Dt
433 Объявляет — FVector PrevSpaceAngularVel = Chaos::FRotation3::CalculateAngularVelocity(PreviousPreviousSimulationSpaceTransform.GetRotation(), PreviousSimulationSpaceTransform.GetRotation(), PreviousDt);
434 Записывает в SpaceAngularVel значение Chaos::FRotation3::CalculateAngularVelocity(PreviousSimulationSpaceTransform.GetRotation(), SimulationSpaceTransform.GetRotation(), Dt)
435 Записывает в SpaceAngularAcc значение (SpaceAngularVel - PrevSpaceAngularVel) / Dt
438 Обновляет SpaceLinearVel.Z операцией *= с Settings.VelocityScaleZ
439 Обновляет SpaceLinearAcc.Z операцией *= с Settings.VelocityScaleZ
442 Записывает в SpaceLinearVel значение SpaceLinearVel.GetClampedToMaxSize(Settings.MaxLinearVelocity) + Settings.ExternalLinearVelocity
443 Записывает в SpaceAngularVel значение SpaceAngularVel.GetClampedToMaxSize(Settings.MaxAngularVelocity) + Settings.ExternalAngularVelocity
444 Записывает в SpaceLinearAcc значение SpaceLinearAcc.GetClampedToMaxSize(Settings.MaxLinearAcceleration)
445 Записывает в SpaceAngularAcc значение SpaceAngularAcc.GetClampedToMaxSize(Settings.MaxAngularAcceleration)
448 Записывает в SpaceLinearVel значение SimulationSpaceTransform.InverseTransformVector(SpaceLinearVel)
449 Записывает в SpaceAngularVel значение SimulationSpaceTransform.InverseTransformVectorNoScale(SpaceAngularVel)
450 Записывает в SpaceLinearAcc значение SimulationSpaceTransform.InverseTransformVector(SpaceLinearAcc)
451 Записывает в SpaceAngularAcc значение SimulationSpaceTransform.InverseTransformVectorNoScale(SpaceAngularAcc)
454 Обновляет SpaceLinearVel операцией *= с Settings.WorldAlpha
455 Обновляет SpaceLinearAcc операцией *= с Settings.WorldAlpha
456 Обновляет SpaceAngularVel операцией *= с Settings.WorldAlpha
457 Обновляет SpaceAngularAcc операцией *= с Settings.WorldAlpha
459 Записывает в PreviousPreviousSimulationSpaceTransform значение PreviousSimulationSpaceTransform
460 Записывает в PreviousSimulationSpaceTransform значение SimulationSpaceTransform
461 Записывает в PreviousDt значение Dt
```

<a id="sym-1164758"></a>

## FAnimNode_RigidBody::RunPhysicsSimulation

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_RigidBody.cpp, строка 470 · function

```
void FAnimNode_RigidBody::RunPhysicsSimulation(float DeltaSeconds,const FVector & SimSpaceGravity)
```

AST · строки 470–488

```
472 Вызывает LLM_SCOPE_BYNAME(TEXT("Animation/RigidBody"))
473 Вызывает SCOPE_CYCLE_COUNTER(STAT_RigidBodyNode_Simulation)
474 Вызывает CSV_SCOPED_TIMING_STAT(Animation, RigidBodyNodeSimulation)
476 Ветка препроцессора — #if ENABLE_LOW_LEVEL_MEM_TRACKER
477   Вызывает LLM_SCOPE_DYNAMIC_STAT_OBJECTPATH_FNAME(OwningAssetPackageName, ELLMTagSet::Assets)
478   Вызывает LLM_SCOPE_DYNAMIC_STAT_OBJECTPATH_FNAME(GRBANClassFName, ELLMTagSet::AssetClasses)
479   Вызывает UE_TRACE_METADATA_SCOPE_ASSET_FNAME(OwningAssetName, GRBANClassFName, OwningAssetPackageName)
482 Объявляет — FScopeCycleCounterUObject AdditionalScope(UsePhysicsAsset, GET_STATID(STAT_RigidBodyNode_Simulation));
484 Объявляет — const int32 MaxSteps = RBAN_MaxSubSteps;
485 Объявляет — const float MaxDeltaSeconds = 1.f / 30.f;
487 Вызывает PhysicsSimulation->Simulate_AssumesLocked(DeltaSeconds, MaxDeltaSeconds, MaxSteps, SimSpaceGravity)
```

<a id="sym-1164759"></a>

## FAnimNode_RigidBody::FlushDeferredSimulationTask

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_RigidBody.cpp, строка 490 · function

```
void FAnimNode_RigidBody::FlushDeferredSimulationTask()
```

AST · строки 490–498

```
492 Если (SimulationTask.IsValid() && !SimulationTask.IsCompleted())
494   Вызывает SCOPE_CYCLE_COUNTER(STAT_RigidBodyNode_SimulationWait)
495   Вызывает CSV_SCOPED_TIMING_STAT(Animation, RigidBodyNodeSimulationWait)
496   Вызывает SimulationTask.Wait()
```

<a id="sym-1164760"></a>

## FAnimNode_RigidBody::DestroyPhysicsSimulation

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_RigidBody.cpp, строка 500 · function

```
void FAnimNode_RigidBody::DestroyPhysicsSimulation()
```

AST · строки 500–506

```
502 Вызывает ClothColliders.Reset()
503 Вызывает FlushDeferredSimulationTask()
504 Операция — delete PhysicsSimulation
505 Записывает в PhysicsSimulation значение nullptr
```

<a id="sym-1164761"></a>

## FAnimNode_RigidBody::EvaluateSkeletalControl_AnyThread

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_RigidBody.cpp, строка 508 · function

```
void FAnimNode_RigidBody::EvaluateSkeletalControl_AnyThread(FComponentSpacePoseContext & Output,TArray<FBoneTransform> & OutBoneTransforms)
```

AST с фрагментами · строки 508–998

```
510 Вызывает LLM_SCOPE_BYNAME(TEXT("Animation/RigidBody"))
511 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(EvaluateSkeletalControl_AnyThread)
512 Вызывает SCOPE_CYCLE_COUNTER(STAT_RigidBody_Eval)
513 Вызывает CSV_SCOPED_TIMING_STAT(Animation, RigidBodyEval)
514 Вызывает SCOPE_CYCLE_COUNTER(STAT_ImmediateEvaluateSkeletalControl)
516 Ветка препроцессора — #if ENABLE_LOW_LEVEL_MEM_TRACKER
517   Вызывает LLM_SCOPE_DYNAMIC_STAT_OBJECTPATH_FNAME(OwningAssetPackageName, ELLMTagSet::Assets)
518   Вызывает LLM_SCOPE_DYNAMIC_STAT_OBJECTPATH_FNAME(GRBANClassFName, ELLMTagSet::AssetClasses)
519   Вызывает UE_TRACE_METADATA_SCOPE_ASSET_FNAME(OwningAssetName, GRBANClassFName, OwningAssetPackageName)
524 Если (CVarEnableRigidBodyNodeSimulation.GetValueOnAnyThread() == 0)
526   Завершает вызов без значения
529 Объявляет — const float DeltaSeconds = AccumulatedDeltaTime;
530 Записывает в AccumulatedDeltaTime значение 0.f
532 Если (bEnabled && PhysicsSimulation)
534   Вызывает FlushDeferredSimulationTask()
536   Объявляет — const FBoneContainer& BoneContainer = Output.Pose.GetPose().GetBoneContainer();
537   Объявляет — const FTransform CompWorldSpaceTM = Output.AnimInstanceProxy->GetComponentTransform();
539   Объявляет — bool bFirstEvalSinceReset = !Output.AnimInstanceProxy->GetEvaluationCounter().HasEverBeenUpdated();
542   Если (bFirstEvalSinceReset)
544     Записывает в PreviousCompWorldSpaceTM значение CompWorldSpaceTM
545     Записывает в ResetSimulatedTeleportType значение ETeleportType::ResetPhysics
552   Если ((EvaluationResetTime > 0.0f) && !bFirstEvalSinceReset)
558     Если (WorldTimeSeconds - (LastEvalTimeSeconds + DeltaSeconds) > EvaluationResetTime)
560       Вызывает UE_LOGF(LogRBAN, Verbose, "%ls Time-Based Reset", *Output.AnimInstanceProxy->GetAnimInstanceName())
561       Записывает в ResetSimulatedTeleportType значение ETeleportType::ResetPhysics
566   Записывает в LastEvalTimeSeconds значение WorldTimeSeconds
569   Если ((SimulationSpace == ESimulationSpace::WorldSpace) && (CompWorldSpaceTM.GetScale3D().SizeSquared() < WorldSpaceMinimumScale * WorldSpaceMinimumScale))
571     Завершает вызов без значения
574   Объявляет — bool bApplyBoneTransformScaleToOutputPose = bAllowPoseScalePropagation && CVarEnableRigidBodyNodePoseScalePropagation.GetValueOnAnyThread();
578   Объявляет — const FTransform& BaseBoneComponentSpaceTM = Output.Pose.GetComponentSpaceTransform(BaseBoneRef.GetCompactPoseIndex(BoneContainer));
579   Объявляет — const FTransform BaseBoneTM(BaseBoneComponentSpaceTM.GetRotation(), BaseBoneComponentSpaceTM.GetTranslation(), bApplyBoneTransformScaleToOutputPose ? FVector(1.0f) : BaseBoneComponentSpaceTM.GetScale3D());
582   Если (ResetSimulatedTeleportType == ETeleportType::None && bCheckForBodyTransformInit)
584     Записывает в bCheckForBodyTransformInit значение false
585     Вызывает InitializeNewBodyTransformsDuringSimulation(Output, CompWorldSpaceTM, BaseBoneTM)
590   Объявляет — const bool bResetOrTeleportBodies = (ResetSimulatedTeleportType != ETeleportType::None);
591   Если (bResetOrTeleportBodies)
594     Если (bTransferBoneVelocities && (CapturedBoneVelocityPose.GetPose().GetNumBones() > 0))
596       Перебор — for (const FOutputBoneData& OutputData : OutputBoneData)
598         Объявляет — const int32 BodyIndex = OutputData.BodyIndex;
599         Объявляет — FBodyAnimData& BodyData = BodyAnimData[BodyIndex];
601         Если (BodyData.bIsSimulated)
603           Объявляет — const FCompactPoseBoneIndex NextCompactPoseBoneIndex = OutputData.CompactPoseBoneIndex;
605           Объявляет — const FSkeletonPoseBoneIndex PoseSkeletonBoneIndex = BoneContainer.GetSkeletonPoseIndexFromCompactPoseIndex(NextCompactPoseBoneIndex);
608           Объявляет — const FCompactPoseBoneIndex PrevCompactPoseBoneIndex = CapturedBoneVelocityBoneContainer.GetCompactPoseIndexFromSkeletonPoseIndex(PoseSkeletonBoneIndex);
610           Если (PrevCompactPoseBoneIndex.IsValid())
612             Объявляет — const FTransform PrevCSTM = CapturedBoneVelocityPose.GetComponentSpaceTransform(PrevCompactPoseBoneIndex);
613             Объявляет — const FTransform NextCSTM = Output.Pose.GetComponentSpaceTransform(NextCompactPoseBoneIndex);
615             Объявляет — const FTransform PrevSSTM = ConvertCSTransformToSimSpace(SimulationSpace, PrevCSTM, CompWorldSpaceTM, BaseBoneTM);
616             Объявляет — const FTransform NextSSTM = ConvertCSTransformToSimSpace(SimulationSpace, NextCSTM, CompWorldSpaceTM, BaseBoneTM);
618             Если (DeltaSeconds > 0.0f)
621               Записывает в BodyData.TransferedBoneLinearVelocity значение ((NextSSTM.GetLocation() - PrevSSTM.GetLocation()) / DeltaSeconds)
624               Объявляет — const FQuat DeltaRotation = (NextSSTM.GetRotation().Inverse() * PrevSSTM.GetRotation());
625               Объявляет — const double RotationAngle = DeltaRotation.GetAngle() / DeltaSeconds;
626               Записывает в BodyData.TransferedBoneAngularVelocity значение (FQuat(DeltaRotation.GetRotationAxis(), RotationAngle))
628             Иначе
630               Записывает в BodyData.TransferedBoneLinearVelocity значение (FVector::ZeroVector)
631               Записывает в BodyData.TransferedBoneAngularVelocity значение (FQuat::Identity)
640     Выбор ветви — switch(ResetSimulatedTeleportType)
642       Ветка ETeleportType::TeleportPhysics
644         Вызывает UE_LOGF(LogRBAN, Verbose, "%ls TeleportPhysics (Scale: %f %f %f)", *Output.AnimInstanceProxy->GetAnimInstanceName(), CompWorldSpaceTM.GetScale3D().X, CompWorldSpaceTM.GetScale3D().Y, CompWorldSpaceTM.GetScale3D().Z)
647         Перебор — for (const FOutputBoneData& OutputData : OutputBoneData)
649           Объявляет — const int32 BodyIndex = OutputData.BodyIndex;
650           Записывает в BodyAnimData[BodyIndex].bBodyTransformInitialized значение true
652           Объявляет — FTransform BodyTM = Bodies[BodyIndex]->GetWorldTransform();
653           Объявляет — FTransform ComponentSpaceTM;
655           Выбор ветви — switch(SimulationSpace)
657             Ветка ESimulationSpace::ComponentSpace
657               Записывает в ComponentSpaceTM значение BodyTM
657               Выходит из ближайшего цикла или switch — break;
658             Ветка ESimulationSpace::WorldSpace
658               Записывает в ComponentSpaceTM значение BodyTM.GetRelativeTransform(PreviousCompWorldSpaceTM)
658               Выходит из ближайшего цикла или switch — break;
659             Ветка ESimulationSpace::BaseBoneSpace
659               Записывает в ComponentSpaceTM значение BodyTM * BaseBoneTM
659               Выходит из ближайшего цикла или switch — break;
660             Ветка default
660               Вызывает ensureMsgf(false, TEXT("Unsupported Simulation Space"))
660               Записывает в ComponentSpaceTM значение BodyTM
663           Записывает в BodyTM значение ConvertCSTransformToSimSpace(SimulationSpace, ComponentSpaceTM, CompWorldSpaceTM, BaseBoneTM)
664           Вызывает Bodies[BodyIndex]->SetWorldTransform(BodyTM)
665           Если (OutputData.ParentBodyIndex != INDEX_NONE)
667             Записывает в BodyAnimData[BodyIndex].RefPoseLength значение static_cast<float>(BodyTM.GetRelativeTransform(Bodies[OutputData.ParentBodyIndex]->GetWorldTransform()).GetLocation().Size())
671         Выходит из ближайшего цикла или switch — break;
673       Ветка ETeleportType::ResetPhysics
675         Вызывает UE_LOGF(LogRBAN, Verbose, "%ls ResetPhysics (Scale: %f %f %f)", *Output.AnimInstanceProxy->GetAnimInstanceName(), CompWorldSpaceTM.GetScale3D().X, CompWorldSpaceTM.GetScale3D().Y, CompWorldSpaceTM.GetScale3D().Z)
677         Вызывает InitSimulationSpace(CompWorldSpaceTM, BaseBoneTM)
680         Перебор — for (const FOutputBoneData& OutputData : OutputBoneData)
682           Объявляет — const int32 BodyIndex = OutputData.BodyIndex;
683           Записывает в BodyAnimData[BodyIndex].bBodyTransformInitialized значение true
685           Объявляет — const FTransform& ComponentSpaceTM = Output.Pose.GetComponentSpaceTransform(OutputData.CompactPoseBoneIndex);
686           Объявляет — const FTransform BodyTM = ConvertCSTransformToSimSpace(SimulationSpace, ComponentSpaceTM, CompWorldSpaceTM, BaseBoneTM);
687           Вызывает Bodies[BodyIndex]->InitWorldTransform(BodyTM)
688           Если (OutputData.ParentBodyIndex != INDEX_NONE)
690             Записывает в BodyAnimData[BodyIndex].RefPoseLength значение static_cast<float>(BodyTM.GetRelativeTransform(Bodies[OutputData.ParentBodyIndex]->GetWorldTransform()).GetLocation().Size())
694         Выходит из ближайшего цикла или switch — break;
698     Записывает в PreviousCompWorldSpaceTM значение CompWorldSpaceTM
699     Записывает в PreviousComponentLinearVelocity значение FVector::ZeroVector
703   Объявляет — const bool bUseDeferredSimulationTask = ((SimulationTiming == ESimulationTiming::Default) || bRBAN_DeferredSimulationForceDefault) ? bRBAN_DeferredSimulationDefault : (SimulationTiming == ESimulationTiming::Deferred);
706   Объявляет — FVector SimSpaceGravity(0.f);
709   Объявляет — const bool bNeedsSimulationTick = ((bSimulateAnimPhysicsAfterReset || (ResetSimulatedTeleportType != ETeleportType::ResetPhysics)) && DeltaSeconds > AnimPhysicsMinDeltaTime);
710   Если (bNeedsSimulationTick)
713     Если (bTransferBoneVelocities && (CapturedBoneVelocityPose.GetPose().GetNumBones() > 0))
715       Перебор — for (const FOutputBoneData& OutputData : OutputBoneData)
717         Объявляет — const int32 BodyIndex = OutputData.BodyIndex;
718         Объявляет — const FBodyAnimData& BodyData = BodyAnimData[BodyIndex];
720         Если (BodyData.bIsSimulated)
722           Объявляет — ImmediatePhysics::FActorHandle* Body = Bodies[BodyIndex];
723           Вызывает Body->SetLinearVelocity(BodyData.TransferedBoneLinearVelocity)
725           Объявляет — const FQuat AngularVelocity = BodyData.TransferedBoneAngularVelocity;
726           Вызывает Body->SetAngularVelocity(AngularVelocity.GetRotationAxis() * AngularVelocity.GetAngle())
731       Вызывает CapturedBoneVelocityPose.Empty()
733     Иначе
733       Если ((SimulationSpace != ESimulationSpace::WorldSpace) && bRBAN_EnableComponentAcceleration)
735         Объявляет — const FVector UseComponentLinearVelScale = (RBAN_Override_ComponentLinearVelScale >= 0) ? FVector(RBAN_Override_ComponentLinearVelScale) : ComponentLinearVelScale;
736         Объявляет — const FVector UseComponentLinearAccScale = (RBAN_Override_ComponentLinearAccScale >= 0) ? FVector(RBAN_Override_ComponentLinearAccScale) : ComponentLinearAccScale;
737         Объявляет — const FVector UseComponentAppliedLinearAccClamp = (RBAN_Override_ComponentAppliedLinearAccClamp >= 0) ? FVector(RBAN_Override_ComponentAppliedLinearAccClamp) : ComponentAppliedLinearAccClamp;
739         Если (!UseComponentLinearVelScale.IsNearlyZero() || !UseComponentLinearAccScale.IsNearlyZero())
742           Объявляет — const FVector ComponentDeltaLocation = CurrentTransform.GetTranslation() - PreviousTransform.GetTranslation();
743           Объявляет — const FVector ComponentLinearVelocity = ComponentDeltaLocation / DeltaSeconds;
745           Объявляет — FVector LinearAccelToApply = WorldVectorToSpaceNoScale(SimulationSpace, -ComponentLinearVelocity, CompWorldSpaceTM, BaseBoneTM) * UseComponentLinearVelScale;
748           Объявляет — const FVector ComponentLinearAcceleration = (ComponentLinearVelocity - PreviousComponentLinearVelocity) / DeltaSeconds;
749           Записывает в PreviousComponentLinearVelocity значение ComponentLinearVelocity
751           Обновляет LinearAccelToApply операцией += с WorldVectorToSpaceNoScale(SimulationSpace, -ComponentLinearAcceleration, CompWorldSpaceTM, BaseBoneTM) * UseComponentLinearAccScale
754           Если (!UseComponentAppliedLinearAccClamp.IsNearlyZero())
756             Записывает в LinearAccelToApply значение LinearAccelToApply.BoundToBox(-UseComponentAppliedLinearAccClamp, UseComponentAppliedLinearAccClamp)
760           Перебор — for (const FOutputBoneData& OutputData : OutputBoneData)
762             Объявляет — const int32 BodyIndex = OutputData.BodyIndex;
763             Объявляет — const FBodyAnimData& BodyData = BodyAnimData[BodyIndex];
765             Если (BodyData.bIsSimulated)
767               Объявляет — ImmediatePhysics::FActorHandle* Body = Bodies[BodyIndex];
768               Объявляет — const double BodyInvMass = Body->GetInverseMass();
769               Если (BodyInvMass > 0.0)
772                 Вызывает Body->AddForce(LinearAccelToApply / BodyInvMass)
780     Объявляет — bool bInputPoseContainsScaledTransforms = false;
782     Перебор — for (const FOutputBoneData& OutputData : OutputBoneData)
784       Объявляет — const int32 BodyIndex = OutputData.BodyIndex;
785       Объявляет — const bool bIsSimulated = BodyAnimData[BodyIndex].bIsSimulated;
787       Если (!bIsSimulated || bApplyBoneTransformScaleToOutputPose)
789         Объявляет — const FTransform& ComponentSpaceTM = Output.Pose.GetComponentSpaceTransform(OutputData.CompactPoseBoneIndex);
791         Если (!bIsSimulated)
794           Объявляет — const FTransform BodyTM = ConvertCSTransformToSimSpace(SimulationSpace, ComponentSpaceTM, CompWorldSpaceTM, BaseBoneTM);
795           Вызывает Bodies[BodyIndex]->SetKinematicTarget(BodyTM)
799         Обновляет bInputPoseContainsScaledTransforms операцией |= с !ComponentSpaceTM.GetScale3D().Equals(FVector(1.0f), SMALL_NUMBER)
804     Обновляет bApplyBoneTransformScaleToOutputPose операцией &= с bInputPoseContainsScaledTransforms
807     Вызывает UpdateWorldForces(CompWorldSpaceTM, BaseBoneTM, DeltaSeconds)
808     Записывает в SimSpaceGravity значение WorldVectorToSpaceNoScale(SimulationSpace, WorldSpaceGravity, CompWorldSpaceTM, BaseBoneTM)
809     Обновляет SimSpaceGravity операцией *= с RBAN_GravityScale
811     Объявляет — FSimSpaceSettings UseSimSpaceSettings = SimSpaceSettings;
812     Если (bRBAN_SimSpace_EnableOverride)
814       Если (RBAN_SimSpaceOverride_WorldAlpha >= 0.0f)
814         Записывает в UseSimSpaceSettings.WorldAlpha значение RBAN_SimSpaceOverride_WorldAlpha
815       Если (RBAN_SimSpaceOverride_VelocityScaleZ >= 0.0f)
815         Записывает в UseSimSpaceSettings.VelocityScaleZ значение RBAN_SimSpaceOverride_VelocityScaleZ
816       Если (RBAN_SimSpaceOverride_DampingAlpha >= 0.0f)
816         Записывает в UseSimSpaceSettings.DampingAlpha значение RBAN_SimSpaceOverride_DampingAlpha
817       Если (RBAN_SimSpaceOverride_MaxLinearVelocity >= 0.0f)
817         Записывает в UseSimSpaceSettings.MaxLinearVelocity значение RBAN_SimSpaceOverride_MaxLinearVelocity
818       Если (RBAN_SimSpaceOverride_MaxAngularVelocity >= 0.0f)
818         Записывает в UseSimSpaceSettings.MaxAngularVelocity значение RBAN_SimSpaceOverride_MaxAngularVelocity
819       Если (RBAN_SimSpaceOverride_MaxLinearAcceleration >= 0.0f)
819         Записывает в UseSimSpaceSettings.MaxLinearAcceleration значение RBAN_SimSpaceOverride_MaxLinearAcceleration
820       Если (RBAN_SimSpaceOverride_MaxAngularAcceleration >= 0.0f)
820         Записывает в UseSimSpaceSettings.MaxAngularAcceleration значение RBAN_SimSpaceOverride_MaxAngularAcceleration
823     Объявляет — const FTransform SpaceTransform = SpaceToWorldTransform(SimulationSpace, CompWorldSpaceTM, BaseBoneTM);
824     Объявляет — FVector SimulationSpaceLinearVelocity;
825     Объявляет — FVector SimulationSpaceAngularVelocity;
826     Объявляет — FVector SimulationSpaceLinearAcceleration;
827     Объявляет — FVector SimulationSpaceAngularAcceleration;
828     Вызывает CalculateSimulationSpaceMotion( SimulationSpace, SpaceTransform, CompWorldSpaceTM, DeltaSeconds, UseSimSpaceSettings, SimulationSpaceLinearVelocity, SimulationSpaceAngularVelocity, SimulationSpaceLinearAcceleration, SimulationSpaceAngularAcceleration)
839     Вызывает UpdateWorldObjects(SpaceTransform)
840     Вызывает UpdateClothColliderObjects(SpaceTransform)
842     Вызывает PhysicsSimulation->UpdateSimulationSpace( SpaceTransform, SimulationSpaceLinearVelocity, SimulationSpaceAngularVelocity, SimulationSpaceLinearAcceleration, SimulationSpaceAngularAcceleration)
849     Вызывает PhysicsSimulation->SetSimulationSpaceSettings( (UseSimSpaceSettings.WorldAlpha > 0.0f), UseSimSpaceSettings.DampingAlpha, UseSimSpaceSettings.ExternalLinearDragV)
854     Вызывает PhysicsSimulation->SetSolverSettings( SolverSettings.FixedTimeStep, SolverSettings.CullDistance, SolverSettings.MaxDepenetrationVelocity, SolverSettings.bUseLinearJointSolver, SolverSettings.PositionIterations, SolverSettings.VelocityIterations, SolverSettings.ProjectionIterations, SolverSettings.bUseManifolds)
864     Объявляет — Chaos::FCollisionDetectorSettings CollisionDetectorSettings = PhysicsSimulation->GetCollisionDetectorSettings();
865     Записывает в CollisionDetectorSettings.BoundsVelocityInflation значение BoundsVelocityMultiplier
866     Записывает в CollisionDetectorSettings.MaxVelocityBoundsExpansion значение MaxVelocityBoundsExpansion
867     Записывает в CollisionDetectorSettings.bAllowCCD значение bAllowCCD
868     Вызывает PhysicsSimulation->SetCollisionDetectorSettings(CollisionDetectorSettings)
870     Если (!bUseDeferredSimulationTask)
872       Вызывает RunPhysicsSimulation(DeltaSeconds, SimSpaceGravity)
876     Если (bRBAN_DebugDraw)
878       Вызывает PhysicsSimulation->DebugDraw()
882   Объявляет — TArray<FTransform> ScaledBodyTransforms;
884   Если (bApplyBoneTransformScaleToOutputPose)
888     Вызывает ScaledBodyTransforms.Init(FTransform::Identity, Bodies.Num())
892   Объявляет — const FTransform& SimulationWorldSpaceTM = bUseDeferredSimulationTask ? PreviousCompWorldSpaceTM : CompWorldSpaceTM;
893   Перебор — for (const FOutputBoneData& OutputData : OutputBoneData)
895     Объявляет — const int32 BodyIndex = OutputData.BodyIndex;
896     Если (BodyAnimData[BodyIndex].bIsSimulated)
898       Объявляет — FTransform BodyTM = Bodies[BodyIndex]->GetWorldTransform();
899       Если (ensure(!BodyTM.ContainsNaN()))
904         Если (bClampLinearTranslationLimitToRefPose &&BodyAnimData[BodyIndex].LinearXMotion == ELinearConstraintMotion::LCM_Locked && BodyAnimData[BodyIndex].LinearYMotion == ELinearConstraintMotion::LCM_Locked && BodyAnimData[BodyIndex].LinearZMotion == ELinearConstraintMotion::LCM_Locked)
913           Объявляет — const int32 ParentBodyIndex = OutputData.ParentBodyIndex;
914           Объявляет — FTransform ParentTransform = FTransform::Identity;
915           Если (ParentBodyIndex != INDEX_NONE)
917             Записывает в ParentTransform значение Bodies[ParentBodyIndex]->GetWorldTransform()
921           Объявляет — FTransform LocalTransform = BodyTM.GetRelativeTransform(ParentTransform);
922           Объявляет — const float CurrentLength = static_cast<float>(LocalTransform.GetTranslation().Size());
925           Если (!FMath::IsNearlyEqual(CurrentLength, BodyAnimData[BodyIndex].RefPoseLength, KINDA_SMALL_NUMBER))
927             Объявляет — float RefPoseLength = BodyAnimData[BodyIndex].RefPoseLength;
928             Если (CurrentLength > RefPoseLength)
930               Объявляет — float Scale = (CurrentLength > KINDA_SMALL_NUMBER) ? RefPoseLength / CurrentLength : 0.f;
933               Если (Scale < 0.9f)
935                 Вызывает LocalTransform.ScaleTranslation(Scale)
936                 Записывает в BodyTM значение LocalTransform * ParentTransform
937                 Вызывает Bodies[BodyIndex]->SetWorldTransform(BodyTM)
944         Если (bApplyBoneTransformScaleToOutputPose)
946           Объявляет — const int32 ParentBodyIndex = OutputData.ParentBodyIndex;
948           Если (ParentBodyIndex != INDEX_NONE)
950             Объявляет — const FTransform ParentTransform = Bodies[ParentBodyIndex]->GetWorldTransform();
952             Если (!BodyAnimData[ParentBodyIndex].bIsSimulated)
955               Объявляет — const FCompactPoseBoneIndex& CompactParentBoneIndex = Output.AnimInstanceProxy->GetRequiredBones().GetParentBoneIndex(OutputData.BoneIndicesToParentBody.Last());
957               Записывает в ScaledBodyTransforms[ParentBodyIndex] значение ParentTransform
958               Вызывает ScaledBodyTransforms[ParentBodyIndex].SetScale3D(Output.Pose.GetComponentSpaceTransform(CompactParentBoneIndex).GetScale3D())
961             Записывает в BodyTM значение BodyTM.GetRelativeTransform(ParentTransform) * ScaledBodyTransforms[ParentBodyIndex]
964           Записывает в ScaledBodyTransforms[BodyIndex] значение BodyTM
967         Объявляет — FTransform ComponentSpaceTM;
969         Выбор ветви — switch(SimulationSpace)
971           Ветка ESimulationSpace::ComponentSpace
971             Записывает в ComponentSpaceTM значение BodyTM
971             Выходит из ближайшего цикла или switch — break;
972           Ветка ESimulationSpace::WorldSpace
972             Записывает в ComponentSpaceTM значение BodyTM.GetRelativeTransform(SimulationWorldSpaceTM)
972             Выходит из ближайшего цикла или switch — break;
973           Ветка ESimulationSpace::BaseBoneSpace
973             Записывает в ComponentSpaceTM значение BodyTM * BaseBoneTM
973             Выходит из ближайшего цикла или switch — break;
974           Ветка default
974             Вызывает ensureMsgf(false, TEXT("Unsupported Simulation Space"))
974             Записывает в ComponentSpaceTM значение BodyTM
977         Вызывает OutBoneTransforms.Add(FBoneTransform(OutputData.CompactPoseBoneIndex, ComponentSpaceTM))
983   Если (bNeedsSimulationTick && bUseDeferredSimulationTask)
986     Вызывает ensure(SimulationTask.IsCompleted())
987     Объявляет — const int32 PriorityIndex = FMath::Clamp<int32>(GRigidBodyNodeSimulationTaskPriority, 0, UE_ARRAY_COUNT(GRigidBodyNodeTaskPriorities) - 1);
988     Объявляет — const UE::Tasks::ETaskPriority TaskPriority = GRigidBodyNodeTaskPriorities[PriorityIndex];
989     Записывает в SimulationTask значение UE::Tasks::Launch( TEXT("RigidBodyNodeSimulationTask"), [this, DeltaSeconds, SimSpaceGravity] { RunPhysicsSimulation(DeltaSeconds, SimSpaceGravity); }, TaskPriority)
995   Записывает в PreviousCompWorldSpaceTM значение CompWorldSpaceTM
996   Записывает в ResetSimulatedTeleportType значение ETeleportType::None
```

<a id="sym-1164762"></a>

## FAnimNode_RigidBody::EvaluateSkeletalControl_AnyThread::__anonb28e71ce0102

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_RigidBody.cpp, строка 991 · function

```
FAnimNode_RigidBody::EvaluateSkeletalControl_AnyThread::__anonb28e71ce0102
```

Лямбда AST · строки 991–991

```
991 Захват лямбды — [this, DeltaSeconds, SimSpaceGravity]
991 Вызывает RunPhysicsSimulation(DeltaSeconds, SimSpaceGravity)
```

<a id="sym-1164763"></a>

## ComputeBodyInsertionOrder

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_RigidBody.cpp, строка 1000 · function

```
void ComputeBodyInsertionOrder(TArray<FBoneIndexType> & InsertionOrder,const USkeletalMeshComponent & SKC)
```

AST · строки 1000–1047

```
1006 Вызывает InsertionOrder.Reset()
1008 Если (SKC.GetSkeletalMeshAsset() == nullptr)
1010   Завершает вызов без значения
1013 Объявляет — const int32 NumLODs = SKC.GetNumLODs();
1014 Если (NumLODs > 0)
1016   Объявляет — TArray<FBoneIndexType> RequiredBones0;
1017   Объявляет — TArray<FBoneIndexType> ComponentSpaceTMs0;
1018   Вызывает SKC.ComputeRequiredBones(RequiredBones0, ComponentSpaceTMs0, 0, /*bIgnorePhysicsAsset=*/ true)
1020   Объявляет — TArray<bool> InSortedOrder;
1021   Вызывает InSortedOrder.AddZeroed(SKC.GetSkeletalMeshAsset()->GetRefSkeleton().GetNum())
1023   Объявляет — auto MergeIndices = [&InsertionOrder, &InSortedOrder](const TArray<FBoneIndexType>& RequiredBones) -> void { for (FBoneIndexType BoneIdx : RequiredBones) { if (!InSortedOrder[BoneIdx]) { InsertionOrder.Add(BoneIdx); } InSortedOrder[BoneIdx] = true; } };
1037   Цикл — for(int32 LodIdx = NumLODs - 1; LodIdx > 0; --LodIdx)
1039     Объявляет — TArray<FBoneIndexType> RequiredBones;
1040     Объявляет — TArray<FBoneIndexType> ComponentSpaceTMs;
1041     Вызывает SKC.ComputeRequiredBones(RequiredBones, ComponentSpaceTMs, LodIdx, /*bIgnorePhysicsAsset=*/ true)
1042     Вызывает MergeIndices(RequiredBones)
1045   Вызывает MergeIndices(RequiredBones0)
```

<a id="sym-1164764"></a>

## ComputeBodyInsertionOrder::__anonb28e71ce0202

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_RigidBody.cpp, строка 1024 · function

```
void ComputeBodyInsertionOrder::__anonb28e71ce0202(const TArray<FBoneIndexType>& RequiredBones)
```

Лямбда AST · строки 1024–1034

```
1023 Захват лямбды — [&InsertionOrder, &InSortedOrder]
1025 Перебор — for (FBoneIndexType BoneIdx : RequiredBones)
1027   Если (!InSortedOrder[BoneIdx])
1029     Вызывает InsertionOrder.Add(BoneIdx)
1032   Записывает в InSortedOrder[BoneIdx] значение true
```

<a id="sym-1164765"></a>

## FAnimNode_RigidBody::GetPhysicsAssetToBeUsed

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_RigidBody.cpp, строка 1049 · function

```
UPhysicsAsset * FAnimNode_RigidBody::GetPhysicsAssetToBeUsed(const UAnimInstance * InAnimInstance) const
```

AST · строки 1049–1066

```
1051 Если (IsValid(OverridePhysicsAsset))
1053   Возвращает ToRawPtr(OverridePhysicsAsset)
1056 Если (InAnimInstance)
1058   Объявляет — const USkeletalMeshComponent* SkeletalMeshComp = InAnimInstance->GetSkelMeshComponent();
1059   Если (bDefaultToSkeletalMeshPhysicsAsset && SkeletalMeshComp)
1061     Возвращает SkeletalMeshComp->GetPhysicsAsset()
1065 Возвращает nullptr
```

<a id="sym-1164766"></a>

## FAnimNode_RigidBody::InitPhysics

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_RigidBody.cpp, строка 1068 · function

```
void FAnimNode_RigidBody::InitPhysics(const UAnimInstance * InAnimInstance)
```

AST · строки 1068–1376

```
1070 Вызывает LLM_SCOPE_BYNAME(TEXT("Animation/RigidBody"))
1072 Вызывает SCOPE_CYCLE_COUNTER(STAT_RigidBodyNodeInitTime)
1074 Вызывает DestroyPhysicsSimulation()
1076 Объявляет — const USkeletalMeshComponent* SkeletalMeshComp = InAnimInstance->GetSkelMeshComponent();
1077 Объявляет — const USkeletalMesh* SkeletalMeshAsset = SkeletalMeshComp->GetSkeletalMeshAsset();
1078 Объявляет — USkeleton* SkeletonAsset = InAnimInstance->CurrentSkeleton;
1080 Если (!SkeletalMeshAsset || !SkeletonAsset)
1084   Завершает вызов без значения
1087 Ветка препроцессора — #if ENABLE_LOW_LEVEL_MEM_TRACKER
1088   Записывает в OwningAssetPackageName значение SkeletalMeshAsset->GetPackage()->GetFName()
1089   Записывает в OwningAssetName значение SkeletalMeshComp->GetFName()
1091   Вызывает LLM_SCOPE_DYNAMIC_STAT_OBJECTPATH_FNAME(OwningAssetPackageName, ELLMTagSet::Assets)
1092   Вызывает LLM_SCOPE_DYNAMIC_STAT_OBJECTPATH_FNAME(GRBANClassFName, ELLMTagSet::AssetClasses)
1093   Вызывает UE_TRACE_METADATA_SCOPE_ASSET_FNAME(OwningAssetName, GRBANClassFName, OwningAssetPackageName)
1096 Объявляет — const FReferenceSkeleton& SkelMeshRefSkel = SkeletalMeshAsset->GetRefSkeleton();
1097 Записывает в UsePhysicsAsset значение GetPhysicsAssetToBeUsed(InAnimInstance)
1099 Вызывает ensure(SkeletonAsset == SkeletalMeshAsset->GetSkeleton())
1101 Объявляет — const FSkeletonToMeshLinkup& LinkupTable = SkeletonAsset->FindOrAddMeshLinkupData(SkeletalMeshAsset);
1102 Объявляет — const TArray<int32>& MeshToSkeletonBoneIndex = LinkupTable.MeshToSkeletonTable;
1104 Объявляет — const int32 NumSkeletonBones = SkeletonAsset->GetReferenceSkeleton().GetNum();
1105 Вызывает SkeletonBoneIndexToBodyIndex.Reset(NumSkeletonBones)
1106 Вызывает SkeletonBoneIndexToBodyIndex.Init(INDEX_NONE, NumSkeletonBones)
1108 Записывает в PreviousTransform значение SkeletalMeshComp->GetComponentToWorld()
1110 Вызывает RemoveClothColliderObjects()
1112 Вызывает ComponentsInSim.Reset()
1113 Записывает в ComponentsInSimTick значение 0
1115 Если (UPhysicsSettings* Settings = UPhysicsSettings::Get())
1117   Записывает в AnimPhysicsMinDeltaTime значение Settings->AnimPhysicsMinDeltaTime
1118   Записывает в bSimulateAnimPhysicsAfterReset значение Settings->bSimulateAnimPhysicsAfterReset
1120 Иначе
1122   Записывает в AnimPhysicsMinDeltaTime значение 0.f
1123   Записывает в bSimulateAnimPhysicsAfterReset значение false
1126 Записывает в bEnabled значение (UsePhysicsAsset && bEnableRigidBodyNode && SkeletalMeshComp->GetAllowRigidBodyAnimNode())
1127 Если (bEnabled)
1129   Вызывает SCOPE_CYCLE_COUNTER(STAT_RigidBodyNodeInitTime_SetupSimulation)
1131   Записывает в PhysicsSimulation значение new ImmediatePhysics::FSimulation()
1133   Ветка препроцессора — #if WITH_CHAOS_VISUAL_DEBUGGER
1134     Записывает в PhysicsSimulation->GetChaosVDContextData().Id значение FChaosVDRuntimeModule::Get().GenerateUniqueID()
1135     Записывает в PhysicsSimulation->GetChaosVDContextData().Type значение static_cast<int32>(EChaosVDContextType::Solver)
1138   Ветка препроцессора — #if CHAOS_DEBUG_DRAW
1139     Если ((SkeletalMeshComp->GetWorld() != nullptr) && (SkeletalMeshComp->GetWorld()->GetPhysicsScene() != nullptr))
1141       Объявляет — const FString DDName = FString::Format(TEXT("RBAN {0}"), { SkeletalMeshComp->GetName()});
1142       Вызывает PhysicsSimulation->SetDebugDrawScene(DDName, SkeletalMeshComp->GetWorld()->GetPhysicsScene()->GetDebugDrawScene())
1146   Объявляет — const int32 NumBodies = UsePhysicsAsset->SkeletalBodySetups.Num();
1147   Вызывает Bodies.Empty(NumBodies)
1148   Вызывает BodyAnimData.Reset(NumBodies)
1149   Вызывает BodyAnimData.AddDefaulted(NumBodies)
1150   Записывает в TotalMass значение 0.0
1154   Объявляет — TArray<FBodyInstance*> HighLevelBodyInstances;
1155   Объявляет — TArray<FConstraintInstance*> HighLevelConstraintInstances;
1158   Объявляет — constexpr bool bCreateBodiesInRefPose = true;
1159   Вызывает SkeletalMeshComp->InstantiatePhysicsAssetRefPose( *UsePhysicsAsset, SimulationSpace == ESimulationSpace::WorldSpace ? SkeletalMeshComp->GetComponentToWorld().GetScale3D() : FVector(1.f), HighLevelBodyInstances, HighLevelConstraintInstances, nullptr, nullptr, INDEX_NONE, FPhysicsAggregateHandle(), bCreateBodiesInRefPose)
1170   Объявляет — TMap<FName, ImmediatePhysics::FActorHandle*> NamesToHandles;
1171   Объявляет — TArray<ImmediatePhysics::FActorHandle*> IgnoreCollisionActors;
1173   Объявляет — TArray<FBoneIndexType> InsertionOrder;
1174   Вызывает ComputeBodyInsertionOrder(InsertionOrder, *SkeletalMeshComp)
1179   Объявляет — const int32 NumBonesLOD0 = InsertionOrder.Num();
1180   Объявляет — const int32 NumBonesTotal = SkelMeshRefSkel.GetNum();
1185   Объявляет — TArray<ImmediatePhysics::FActorHandle*> BodyIndexToActorHandle;
1186   Вызывает BodyIndexToActorHandle.AddZeroed(HighLevelBodyInstances.Num())
1188   Объявляет — TArray<FBodyInstance*> BodiesSorted;
1189   Вызывает BodiesSorted.AddZeroed(NumBonesTotal)
1191   Перебор — for (FBodyInstance* BI : HighLevelBodyInstances)
1193     Если (BI->IsValidBodyInstance())
1195       Записывает в BodiesSorted[BI->InstanceBoneIndex] значение BI
1200   Перебор — for (FBoneIndexType InsertBone : InsertionOrder)
1202     Если (FBodyInstance* BodyInstance = BodiesSorted[InsertBone])
1204       Объявляет — UBodySetup* BodySetup = UsePhysicsAsset->SkeletalBodySetups[BodyInstance->InstanceBodyIndex];
1206       Объявляет — bool bSimulated = (BodySetup->PhysicsType == EPhysicsType::PhysType_Simulated) || (bUseDefaultAsSimulated && BodySetup->PhysicsType == EPhysicsType::PhysType_Default);
1207       Объявляет — ImmediatePhysics::EActorType ActorType = bSimulated ? ImmediatePhysics::EActorType::DynamicActor : ImmediatePhysics::EActorType::KinematicActor;
1208       Объявляет — ImmediatePhysics::FActorHandle* NewBodyHandle = PhysicsSimulation->CreateActor(ImmediatePhysics::MakeActorSetup(ActorType, BodyInstance, BodyInstance->GetUnrealWorldTransform()));
1209       Если (NewBodyHandle)
1211         Вызывает NewBodyHandle->SetCCDEnabled(BodySetup->DefaultInstance.bUseCCD)
1213         Если (bSimulated)
1215           Объявляет — const double InvMass = NewBodyHandle->GetInverseMass();
1216           Обновляет TotalMass операцией += с InvMass > 0.0 ? 1.0 / InvMass : 0.0
1218         Объявляет — const int32 BodyIndex = Bodies.Add(NewBodyHandle);
1219         Объявляет — const int32 SkeletonBoneIndex = MeshToSkeletonBoneIndex[InsertBone];
1220         Если (ensure(SkeletonBoneIndex >= 0))
1222           Записывает в SkeletonBoneIndexToBodyIndex[SkeletonBoneIndex] значение BodyIndex
1224         Записывает в BodyAnimData[BodyIndex].bIsSimulated значение bSimulated
1225         Вызывает NamesToHandles.Add(BodySetup->BoneName, NewBodyHandle)
1226         Записывает в BodyIndexToActorHandle[BodyInstance->InstanceBodyIndex] значение NewBodyHandle
1228         Если (BodySetup->CollisionReponse == EBodyCollisionResponse::BodyCollision_Disabled)
1230           Вызывает IgnoreCollisionActors.Add(NewBodyHandle)
1233         Вызывает NewBodyHandle->SetName(BodySetup->BoneName)
1240   Объявляет — TArray<int32> InsertionOrderPerBone;
1241   Вызывает InsertionOrderPerBone.AddUninitialized(NumBonesTotal)
1243   Цикл — for(int32 Position = 0; Position < NumBonesLOD0; ++Position)
1245     Записывает в InsertionOrderPerBone[InsertionOrder[Position]] значение Position
1248   Вызывает HighLevelConstraintInstances.Sort([&InsertionOrderPerBone, &SkelMeshRefSkel](const FConstraintInstance& LHS, const FConstraintInstance& RHS) { if(LHS.IsValidConstraintInstance() && RHS.IsValidConstraintInstance()) { const int32 BoneIdxLHS1 = SkelMeshRefSkel.FindBoneIndex(LHS.ConstraintBone1); const int32 BoneIdxLHS2 = SkelMeshRefSkel.FindBoneIndex(LHS.ConstraintBone2); const int32 BoneIdxRHS1 = SkelMeshRefSkel.FindBoneIndex(RHS.ConstraintBone1); const int32 BoneIdxRHS2 = SkelMeshRefSkel.FindBoneIndex(RHS.ConstraintBone2); const int32 MaxPositionLHS = FMath::Max(InsertionOrderPerBone[BoneIdxLHS1], InsertionOrderPerBone[BoneIdxLHS2]); const int32 MaxPositionRHS = FMath::Max(InsertionOrderPerBone[BoneIdxRHS1], InsertionOrderPerBone[BoneIdxRHS2]); return MaxPositionLHS < MaxPositionRHS; } return false; })
1268   Объявляет — TArray<ImmediatePhysics::FSimulation::FIgnorePair> IgnorePairs;
1269   Если (NamesToHandles.Num() > 0)
1272     Цикл — for(int32 ConstraintIdx = 0; ConstraintIdx < HighLevelConstraintInstances.Num(); ++ConstraintIdx)
1274       Объявляет — FConstraintInstance* CI = HighLevelConstraintInstances[ConstraintIdx];
1275       Объявляет — ImmediatePhysics::FActorHandle* Body1Handle = NamesToHandles.FindRef(CI->ConstraintBone1);
1276       Объявляет — ImmediatePhysics::FActorHandle* Body2Handle = NamesToHandles.FindRef(CI->ConstraintBone2);
1278       Если (Body1Handle && Body2Handle)
1280         Если (Body1Handle->IsSimulated() || Body2Handle->IsSimulated())
1282           Вызывает PhysicsSimulation->CreateJoint(ImmediatePhysics::MakeJointSetup(CI, Body1Handle, Body2Handle))
1283           Если (bForceDisableCollisionBetweenConstraintBodies)
1285             Объявляет — int32 BodyIndex1 = UsePhysicsAsset->FindBodyIndex(CI->ConstraintBone1);
1286             Объявляет — int32 BodyIndex2 = UsePhysicsAsset->FindBodyIndex(CI->ConstraintBone2);
1287             Если (BodyIndex1 != INDEX_NONE && BodyIndex2 != INDEX_NONE)
1289               Вызывает UsePhysicsAsset->DisableCollision(BodyIndex1, BodyIndex2)
1293           Объявляет — int32 BodyIndex;
1294           Если (Bodies.Find(Body1Handle, BodyIndex))
1296             Записывает в BodyAnimData[BodyIndex].LinearXMotion значение CI->GetLinearXMotion()
1297             Записывает в BodyAnimData[BodyIndex].LinearYMotion значение CI->GetLinearYMotion()
1298             Записывает в BodyAnimData[BodyIndex].LinearZMotion значение CI->GetLinearZMotion()
1299             Записывает в BodyAnimData[BodyIndex].LinearLimit значение CI->GetLinearLimit()
1302             Объявляет — FTransform Body1Transform = Body1Handle->GetWorldTransform();
1303             Объявляет — FTransform Body2Transform = Body2Handle->GetWorldTransform();
1304             Записывает в BodyAnimData[BodyIndex].RefPoseLength значение static_cast<float>(Body1Transform.GetRelativeTransform(Body2Transform).GetLocation().Size())
1307           Если (CI->IsCollisionDisabled())
1309             Объявляет — ImmediatePhysics::FSimulation::FIgnorePair Pair;
1310             Записывает в Pair.A значение Body1Handle
1311             Записывает в Pair.B значение Body2Handle
1312             Вызывает IgnorePairs.Add(Pair)
1318     Записывает в ResetSimulatedTeleportType значение ETeleportType::ResetPhysics
1322   Перебор — for (FConstraintInstance* CI : HighLevelConstraintInstances)
1324     Вызывает CI->TermConstraint()
1325     Операция — delete CI
1329   Перебор — for(FBodyInstance* Instance : HighLevelBodyInstances)
1331     Если (Instance->IsValidBodyInstance())
1333       Вызывает Instance->TermBody(true)
1336     Операция — delete Instance
1339   Вызывает HighLevelConstraintInstances.Empty()
1340   Вызывает HighLevelBodyInstances.Empty()
1341   Вызывает BodiesSorted.Empty()
1343   Объявляет — const TMap<FRigidBodyIndexPair, bool>& DisableTable = UsePhysicsAsset->CollisionDisableTable;
1344   Цикл — for(auto ConstItr = DisableTable.CreateConstIterator(); ConstItr; ++ConstItr)
1346     Объявляет — int32 IndexA = ConstItr.Key().Indices[0];
1347     Объявляет — int32 IndexB = ConstItr.Key().Indices[1];
1348     Если ((IndexA < BodyIndexToActorHandle.Num()) && (IndexB < BodyIndexToActorHandle.Num()))
1350       Если ((BodyIndexToActorHandle[IndexA] != nullptr) && (BodyIndexToActorHandle[IndexB] != nullptr))
1352         Объявляет — ImmediatePhysics::FSimulation::FIgnorePair Pair;
1353         Записывает в Pair.A значение BodyIndexToActorHandle[IndexA]
1354         Записывает в Pair.B значение BodyIndexToActorHandle[IndexB]
1355         Вызывает IgnorePairs.Add(Pair)
1360   Вызывает PhysicsSimulation->SetIgnoreCollisionPairTable(IgnorePairs)
1361   Вызывает PhysicsSimulation->SetIgnoreCollisionActors(IgnoreCollisionActors)
1363   Записывает в SolverSettings значение UsePhysicsAsset->SolverSettings
1364   Вызывает PhysicsSimulation->SetSolverSettings( SolverSettings.FixedTimeStep, SolverSettings.CullDistance, SolverSettings.MaxDepenetrationVelocity, SolverSettings.bUseLinearJointSolver, SolverSettings.PositionIterations, SolverSettings.VelocityIterations, SolverSettings.ProjectionIterations, SolverSettings.bUseManifolds)
1374   Записывает в SolverIterations значение UsePhysicsAsset->SolverIterations
```

<a id="sym-1164767"></a>

## FAnimNode_RigidBody::InitPhysics::__anonb28e71ce0302

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_RigidBody.cpp, строка 1249 · function

```
FAnimNode_RigidBody::InitPhysics::__anonb28e71ce0302(const FConstraintInstance& LHS, const FConstraintInstance& RHS)
```

Лямбда AST · строки 1249–1265

```
1248 Захват лямбды — [&InsertionOrderPerBone, &SkelMeshRefSkel]
1250 Если (LHS.IsValidConstraintInstance() && RHS.IsValidConstraintInstance())
1252   Объявляет — const int32 BoneIdxLHS1 = SkelMeshRefSkel.FindBoneIndex(LHS.ConstraintBone1);
1253   Объявляет — const int32 BoneIdxLHS2 = SkelMeshRefSkel.FindBoneIndex(LHS.ConstraintBone2);
1255   Объявляет — const int32 BoneIdxRHS1 = SkelMeshRefSkel.FindBoneIndex(RHS.ConstraintBone1);
1256   Объявляет — const int32 BoneIdxRHS2 = SkelMeshRefSkel.FindBoneIndex(RHS.ConstraintBone2);
1258   Объявляет — const int32 MaxPositionLHS = FMath::Max(InsertionOrderPerBone[BoneIdxLHS1], InsertionOrderPerBone[BoneIdxLHS2]);
1259   Объявляет — const int32 MaxPositionRHS = FMath::Max(InsertionOrderPerBone[BoneIdxRHS1], InsertionOrderPerBone[BoneIdxRHS2]);
1261   Возвращает MaxPositionLHS < MaxPositionRHS
1264 Возвращает false
```

<a id="sym-1164768"></a>

## FAnimNode_RigidBody::UpdateWorldGeometry

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_RigidBody.cpp, строка 1380 · function

```
void FAnimNode_RigidBody::UpdateWorldGeometry(const UWorld & World,const USkeletalMeshComponent & SKC)
```

AST с фрагментами · строки 1380–1418

```
1382 Вызывает LLM_SCOPE_BYNAME(TEXT("Animation/RigidBody"))
1384 Вызывает SCOPE_CYCLE_COUNTER(STAT_ImmediateUpdateWorldGeometry)
1385 Записывает в QueryParams значение FCollisionQueryParams(SCENE_QUERY_STAT(RagdollNodeFindGeometry), /*bTraceComplex=*/false)
1386 Ветка препроцессора — #if WITH_EDITOR
1387   Если (!World.IsGameWorld())
1389     Записывает в QueryParams.MobilityType значение EQueryMobilityType::Any
1390     Вызывает QueryParams.AddIgnoredComponent(&SKC)
1392   Фрагмент с неоднозначным синтаксисом — else
1395 Записывает в QueryParams.MobilityType значение EQueryMobilityType::Static
1399 Вызывает ExpireWorldObjects()
1402 Объявляет — FSphere Bounds = SKC.CalcBounds(SKC.GetComponentToWorld()).GetSphere();
1403 Если (!Bounds.IsInside(CachedBounds))
1406   Записывает в CachedBounds значение Bounds
1407   Обновляет CachedBounds.W операцией *= с CachedBoundsScale
1411   Записывает в PhysScene значение World.GetPhysicsScene()
1412   Записывает в UnsafeWorld значение &World
1413   Записывает в UnsafeOwner значение SKC.GetOwner()
1416   Операция — ++ComponentsInSimTick
```

<a id="sym-1164769"></a>

## FAnimNode_RigidBody::UpdateWorldForces

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_RigidBody.cpp, строка 1422 · function

```
void FAnimNode_RigidBody::UpdateWorldForces(const FTransform & ComponentToWorld,const FTransform & BaseBoneTM,const float DeltaSeconds)
```

AST · строки 1422–1528

```
1424 Вызывает LLM_SCOPE_BYNAME(TEXT("Animation/RigidBody"))
1425 Вызывает SCOPE_CYCLE_COUNTER(STAT_ImmediateUpdateWorldForces)
1427 Если (TotalMass > 0.0)
1429   Перебор — for (const USkeletalMeshComponent::FPendingRadialForces& PendingRadialForce : PendingRadialForces)
1431     Объявляет — const FVector RadialForceOrigin = WorldPositionToSpace(SimulationSpace, PendingRadialForce.Origin, ComponentToWorld, BaseBoneTM);
1432     Перебор — for(ImmediatePhysics::FActorHandle* Body : Bodies)
1434       Объявляет — const double InvMass = Body->GetInverseMass();
1435       Если (InvMass > 0.0)
1437         Объявляет — const double StrengthPerBody = PendingRadialForce.bIgnoreMass ? PendingRadialForce.Strength : PendingRadialForce.Strength / (TotalMass * InvMass);
1438         Объявляет — ImmediatePhysics::EForceType ForceType;
1439         Если (PendingRadialForce.Type == USkeletalMeshComponent::FPendingRadialForces::AddImpulse)
1441           Записывает в ForceType значение PendingRadialForce.bIgnoreMass ? ImmediatePhysics::EForceType::AddVelocity : ImmediatePhysics::EForceType::AddImpulse
1443         Иначе
1445           Записывает в ForceType значение PendingRadialForce.bIgnoreMass ? ImmediatePhysics::EForceType::AddAcceleration : ImmediatePhysics::EForceType::AddForce
1448         Вызывает Body->AddRadialForce(RadialForceOrigin, StrengthPerBody, PendingRadialForce.Radius, PendingRadialForce.Falloff, ForceType)
1453   Если (!ExternalForce.IsNearlyZero())
1455     Объявляет — const FVector ExternalForceInSimSpace = WorldVectorToSpaceNoScale(SimulationSpace, ExternalForce, ComponentToWorld, BaseBoneTM);
1456     Перебор — for (ImmediatePhysics::FActorHandle* Body : Bodies)
1458       Объявляет — const double InvMass = Body->GetInverseMass();
1459       Если (InvMass > 0.0)
1461         Вызывает Body->AddForce(ExternalForceInSimSpace)
1465   Если (DeltaSeconds != 0.0)
1467     Если (!PerSolverField.IsEmpty())
1469       Объявляет — TArray<FVector>& SamplePositions = PerSolverField.GetSamplePositions();
1470       Объявляет — TArray<FFieldContextIndex>& SampleIndices = PerSolverField.GetSampleIndices();
1472       Вызывает SamplePositions.SetNum(Bodies.Num(), EAllowShrinking::No)
1473       Вызывает SampleIndices.SetNum(Bodies.Num(), EAllowShrinking::No)
1475       Объявляет — int32 Index = 0;
1476       Перебор — for (ImmediatePhysics::FActorHandle* Body : Bodies)
1478         Записывает в SamplePositions[Index] значение (Body->GetWorldTransform() * SpaceToWorldTransform(SimulationSpace, ComponentToWorld, BaseBoneTM)).GetLocation()
1479         Записывает в SampleIndices[Index] значение FFieldContextIndex(Index, Index)
1480         Операция — ++Index
1482       Вызывает PerSolverField.ComputeFieldRigidImpulse(WorldTimeSeconds)
1484       Объявляет — const TArray<FVector>& LinearVelocities = PerSolverField.GetOutputResults(EFieldCommandOutputType::LinearVelocity);
1485       Объявляет — const TArray<FVector>& LinearForces = PerSolverField.GetOutputResults(EFieldCommandOutputType::LinearForce);
1486       Объявляет — const TArray<FVector>& AngularVelocities = PerSolverField.GetOutputResults(EFieldCommandOutputType::AngularVelocity);
1487       Объявляет — const TArray<FVector>& AngularTorques = PerSolverField.GetOutputResults(EFieldCommandOutputType::AngularTorque);
1489       Если (LinearVelocities.Num() == Bodies.Num())
1491         Записывает в Index значение 0
1492         Перебор — for (ImmediatePhysics::FActorHandle* Body : Bodies)
1494           Объявляет — const FVector ExternalForceInSimSpace = WorldVectorToSpaceNoScale(SimulationSpace, LinearVelocities[Index++], ComponentToWorld, BaseBoneTM) * Body->GetMass() / DeltaSeconds;
1495           Вызывает Body->AddForce(ExternalForceInSimSpace)
1498       Если (LinearForces.Num() == Bodies.Num())
1500         Записывает в Index значение 0
1501         Перебор — for (ImmediatePhysics::FActorHandle* Body : Bodies)
1503           Объявляет — const FVector ExternalForceInSimSpace = WorldVectorToSpaceNoScale(SimulationSpace, LinearForces[Index++], ComponentToWorld, BaseBoneTM);
1504           Вызывает Body->AddForce(ExternalForceInSimSpace)
1507       Если (AngularVelocities.Num() == Bodies.Num())
1509         Записывает в Index значение 0
1510         Перебор — for (ImmediatePhysics::FActorHandle* Body : Bodies)
1512           Объявляет — const FVector ExternalTorqueInSimSpace = WorldVectorToSpaceNoScale(SimulationSpace, AngularVelocities[Index++], ComponentToWorld, BaseBoneTM) * Body->GetInertia() / DeltaSeconds;
1513           Вызывает Body->AddTorque(ExternalTorqueInSimSpace)
1516       Если (AngularTorques.Num() == Bodies.Num())
1518         Записывает в Index значение 0
1519         Перебор — for (ImmediatePhysics::FActorHandle* Body : Bodies)
1521           Объявляет — const FVector ExternalTorqueInSimSpace = WorldVectorToSpaceNoScale(SimulationSpace, AngularTorques[Index++], ComponentToWorld, BaseBoneTM);
1522           Вызывает Body->AddTorque(ExternalTorqueInSimSpace)
```

<a id="sym-1164770"></a>

## FAnimNode_RigidBody::NeedsDynamicReset

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_RigidBody.cpp, строка 1530 · function

```
bool FAnimNode_RigidBody::NeedsDynamicReset() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1530–1533

```
1532 Возвращает true
```

<a id="sym-1164771"></a>

## FAnimNode_RigidBody::ResetDynamics

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_RigidBody.cpp, строка 1535 · function

```
void FAnimNode_RigidBody::ResetDynamics(ETeleportType InTeleportType)
```

AST · строки 1535–1540

```
1539 Записывает в ResetSimulatedTeleportType значение ((InTeleportType > ResetSimulatedTeleportType) ? InTeleportType : ResetSimulatedTeleportType)
```

<a id="sym-1164772"></a>

## FAnimNode_RigidBody::SetOverridePhysicsAsset

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_RigidBody.cpp, строка 1542 · function

```
void FAnimNode_RigidBody::SetOverridePhysicsAsset(UPhysicsAsset * PhysicsAsset)
```

Выполняет присваивание OverridePhysicsAsset из PhysicsAsset. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1542–1545

```
1544 Записывает в OverridePhysicsAsset значение PhysicsAsset
```

<a id="sym-1164773"></a>

## FAnimNode_RigidBody::PreUpdate

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_RigidBody.cpp, строка 1549 · function

```
void FAnimNode_RigidBody::PreUpdate(const UAnimInstance * InAnimInstance)
```

AST с фрагментами · строки 1549–1627

```
1552 Объявляет — UPhysicsAsset* PhysicsAssetToBeUsed = GetPhysicsAssetToBeUsed(InAnimInstance);
1553 Если (UsePhysicsAsset != PhysicsAssetToBeUsed)
1555   Вызывает InitPhysics(InAnimInstance)
1558   Вызывает InitializeBoneReferences(InAnimInstance->GetRequiredBones())
1562 Если (!bEnabled)
1564   Завершает вызов без значения
1567 Вызывает SCOPE_CYCLE_COUNTER(STAT_RigidBody_PreUpdate)
1569 Объявляет — USkeletalMeshComponent* SKC = InAnimInstance->GetSkelMeshComponent();
1570 Объявляет — APawn* PawnOwner = InAnimInstance->TryGetPawnOwner();
1571 Объявляет — UPawnMovementComponent* MovementComp = PawnOwner ? PawnOwner->GetMovementComponent() : nullptr;
1573 Ветка препроцессора — #if WITH_EDITOR
1574   Если (bEnableWorldGeometry && SimulationSpace != ESimulationSpace::WorldSpace && SKC && SKC->GetRelativeScale3D() != FVector(1.f, 1.f, 1.f))
1576     Вызывает FMessageLog("PIE").Warning(FText::Format(LOCTEXT("WorldCollisionComponentSpace", "Trying to use world collision without world space simulation for scaled ''{0}''. This is not supported, please change SimulationSpace to WorldSpace"), FText::FromString(GetPathNameSafe(SKC))))
1581 Объявляет — UWorld* World = InAnimInstance->GetWorld();
1582 Если (World)
1584   Записывает в WorldSpaceGravity значение bOverrideWorldGravity ? OverrideWorldGravity : (MovementComp ? FVector(0.f, 0.f, MovementComp->GetGravityZ()) : FVector(0.f, 0.f, World->GetGravityZ()))
1586   Если (SKC)
1589     Записывает в WorldTimeSeconds значение SKC->PrimaryComponentTick.bTickEvenWhenPaused ? World->UnpausedTimeSeconds : World->TimeSeconds
1591     Если (PhysicsSimulation && bEnableWorldGeometry)
1595       Вызывает UpdateWorldGeometry(*World, *SKC)
1598       Вызывает PurgeExpiredWorldObjects()
1601       Вызывает CollectWorldObjects()
1604     Записывает в PendingRadialForces значение SKC->GetPendingRadialForces()
1606     Записывает в PreviousTransform значение CurrentTransform
1607     Записывает в CurrentTransform значение SKC->GetComponentToWorld()
1609     Если (World->PhysicsField)
1611       Объявляет — const FBox BoundingBox = SKC->CalcBounds(SKC->GetComponentTransform()).GetBox();
1613       Объявляет — PRAGMA_DISABLE_UNSAFE_TYPECAST_WARNINGS World->PhysicsField->FillTransientCommands(false, BoundingBox, WorldTimeSeconds, PerSolverField.GetTransientCommands());
1615       Вызывает World->PhysicsField->FillPersistentCommands(false, BoundingBox, WorldTimeSeconds, PerSolverField.GetPersistentCommands())
1616       Операция — PRAGMA_RESTORE_UNSAFE_TYPECAST_WARNINGS
1621 Если (bUseExternalClothCollision && ClothColliders.IsEmpty())
1625   Вызывает CollectClothColliderObjects(SKC)
```

<a id="sym-1164774"></a>

## FAnimNode_RigidBody::GetLODThreshold

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_RigidBody.cpp, строка 1629 · function

```
int32 FAnimNode_RigidBody::GetLODThreshold() const
```

AST · строки 1629–1646

```
1631 Если (bUseLocalLODThresholdOnly || CVarRigidBodyLODThreshold.GetValueOnAnyThread() == -1)
1633   Возвращает LODThreshold
1635 Иначе
1637   Если (LODThreshold != -1)
1639     Возвращает FMath::Min(LODThreshold, CVarRigidBodyLODThreshold.GetValueOnAnyThread())
1641   Иначе
1643     Возвращает CVarRigidBodyLODThreshold.GetValueOnAnyThread()
```

<a id="sym-1164775"></a>

## FAnimNode_RigidBody::UpdateInternal

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_RigidBody.cpp, строка 1650 · function

```
void FAnimNode_RigidBody::UpdateInternal(const FAnimationUpdateContext & Context)
```

AST с фрагментами · строки 1650–1678

```
1652 Вызывает LLM_SCOPE_BYNAME(TEXT("Animation/RigidBody"))
1653 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(UpdateInternal)
1655 Если (!bEnabled)
1657   Завершает вызов без значения
1660 Вызывает SCOPE_CYCLE_COUNTER(STAT_RigidBody_Update)
1663 Вызывает FlushDeferredSimulationTask()
1666 Обновляет AccumulatedDeltaTime операцией += с Context.AnimInstanceProxy->GetDeltaSeconds()
1668 Если (UnsafeWorld != nullptr)
1671   Записывает в bSimulationStarted значение true
1675 Записывает в UnsafeWorld значение nullptr
1676 Записывает в UnsafeOwner значение nullptr
1677 Записывает в PhysScene значение nullptr
```

<a id="sym-1164776"></a>

## FAnimNode_RigidBody::CollectClothColliderObjects

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_RigidBody.cpp, строка 1680 · function

```
void FAnimNode_RigidBody::CollectClothColliderObjects(const USkeletalMeshComponent * SkeletalMeshComp)
```

AST · строки 1680–1721

```
1682 Если (bUseExternalClothCollision && bRBAN_IncludeClothColliders && SkeletalMeshComp && PhysicsSimulation)
1684   Объявляет — const TArray<FClothCollisionSource>& SkeletalMeshClothCollisionSources = SkeletalMeshComp->GetClothCollisionSources();
1686   Перебор — for (const FClothCollisionSource& ClothCollisionSource : SkeletalMeshClothCollisionSources)
1688     Объявляет — const USkeletalMeshComponent* const SourceComponent = ClothCollisionSource.SourceComponent.Get();
1689     Объявляет — const UPhysicsAsset* const PhysicsAsset = ClothCollisionSource.SourcePhysicsAsset.Get();
1691     Если (SourceComponent && PhysicsAsset)
1693       Объявляет — TArray<FBodyInstance*> BodyInstances;
1694       Вызывает SourceComponent->InstantiatePhysicsAssetBodiesRefPose(*PhysicsAsset, BodyInstances)
1696       Цикл — for (uint32 BodyInstanceIndex = 0, BodyInstanceMax = BodyInstances.Num(); BodyInstanceIndex < BodyInstanceMax; ++BodyInstanceIndex)
1698         Объявляет — FBodyInstance* const BodyInstance = BodyInstances[BodyInstanceIndex];
1700         Если (BodyInstance->InstanceBoneIndex != INDEX_NONE)
1702           Объявляет — ImmediatePhysics::FActorHandle* const ActorHandle = PhysicsSimulation->CreateActor(ImmediatePhysics::MakeKinematicActorSetup(BodyInstance, BodyInstance->GetUnrealWorldTransform()));
1703           Вызывает PhysicsSimulation->AddToCollidingPairs(ActorHandle)
1704           Вызывает ClothColliders.Add(FClothCollider(ActorHandle, SourceComponent, BodyInstance->InstanceBoneIndex))
1708         Если (BodyInstance->IsValidBodyInstance())
1710           Вызывает BodyInstance->TermBody(true)
1713         Операция — delete BodyInstance
1714         Записывает в BodyInstances[BodyInstanceIndex] значение nullptr
1717       Вызывает BodyInstances.Reset()
```

<a id="sym-1164777"></a>

## FAnimNode_RigidBody::RemoveClothColliderObjects

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_RigidBody.cpp, строка 1723 · function

```
void FAnimNode_RigidBody::RemoveClothColliderObjects()
```

AST · строки 1723–1731

```
1725 Перебор — for (const FClothCollider& ClothCollider : ClothColliders)
1727   Вызывает PhysicsSimulation->DestroyActor(ClothCollider.ActorHandle)
1730 Вызывает ClothColliders.Reset()
```

<a id="sym-1164778"></a>

## FAnimNode_RigidBody::UpdateClothColliderObjects

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_RigidBody.cpp, строка 1733 · function

```
void FAnimNode_RigidBody::UpdateClothColliderObjects(const FTransform & SpaceTransform)
```

AST · строки 1733–1750

```
1735 Перебор — for (FClothCollider& ClothCollider : ClothColliders)
1737   Если (ClothCollider.ActorHandle && ClothCollider.SkeletalMeshComponent)
1740     Объявляет — const FTransform CompWorldTransform = ClothCollider.SkeletalMeshComponent->GetBoneTransform(ClothCollider.BoneIndex);
1741     Объявляет — FTransform CompSpaceTransform;
1742     Вызывает CompSpaceTransform.SetTranslation(SpaceTransform.InverseTransformPosition(CompWorldTransform.GetLocation()))
1743     Вызывает CompSpaceTransform.SetRotation(SpaceTransform.InverseTransformRotation(CompWorldTransform.GetRotation()))
1744     Вызывает CompSpaceTransform.SetScale3D(FVector::OneVector)
1747     Вызывает ClothCollider.ActorHandle->SetKinematicTarget(CompSpaceTransform)
```

<a id="sym-1164779"></a>

## FAnimNode_RigidBody::CollectWorldObjects

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_RigidBody.cpp, строка 1752 · function

```
void FAnimNode_RigidBody::CollectWorldObjects()
```

AST · строки 1752–1789

```
1754 Если ((UnsafeWorld != nullptr) && (PhysScene != nullptr))
1757   Объявляет — TArray<FOverlapResult> Overlaps;
1758   Вызывает UnsafeWorld->OverlapMultiByChannel(Overlaps, CachedBounds.Center, FQuat::Identity, OverlapChannel, FCollisionShape::MakeSphere(static_cast<float>(CachedBounds.W)), QueryParams, FCollisionResponseParams(ECR_Overlap))
1760   Перебор — for (const FOverlapResult& Overlap : Overlaps)
1762     Если (UPrimitiveComponent* OverlapComp = Overlap.GetComponent())
1764       Объявляет — FWorldObject* WorldObject = ComponentsInSim.Find(OverlapComp);
1765       Если (WorldObject != nullptr)
1768         Записывает в WorldObject->LastSeenTick значение ComponentsInSimTick
1770       Иначе
1773         Объявляет — const bool bIsSelf = (UnsafeOwner == OverlapComp->GetOwner());
1774         Если (!bIsSelf)
1778           Объявляет — ImmediatePhysics::FActorHandle* ActorHandle = PhysicsSimulation->CreateActor( ImmediatePhysics::MakeKinematicActorSetup( &OverlapComp->BodyInstance, OverlapComp->GetComponentTransform()));
1781           Вызывает PhysicsSimulation->AddToCollidingPairs(ActorHandle)
1782           Вызывает ComponentsInSim.Add( OverlapComp, FWorldObject(ActorHandle, ComponentsInSimTick, Overlap.Component))
```

<a id="sym-1164780"></a>

## FAnimNode_RigidBody::ExpireWorldObjects

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_RigidBody.cpp, строка 1792 · function

```
void FAnimNode_RigidBody::ExpireWorldObjects()
```

AST · строки 1792–1815

```
1795 Объявляет — TArray<const UPrimitiveComponent*> PrunedEntries;
1796 Перебор — for (auto& WorldEntry : ComponentsInSim)
1798   Объявляет — FWorldObject& WorldObject = WorldEntry.Value;
1799   Объявляет — const UPrimitiveComponent* WorldComp = WorldObject.Component.Get();
1802   Объявляет — const int32 ExpireTickCount = RBAN_WorldObjectExpiry;
1803   Объявляет — bool bIsInvalid = ((ComponentsInSimTick - WorldObject.LastSeenTick) > ExpireTickCount) // Haven't seen this object for a while || !IsValid(WorldComp) || (WorldComp->GetBodyInstance() == nullptr) || (!WorldComp->GetBodyInstance()->IsValidBodyInstance());
1810   Если (bIsInvalid)
1812     Записывает в WorldObject.bExpired значение true
```

<a id="sym-1164781"></a>

## FAnimNode_RigidBody::PurgeExpiredWorldObjects

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_RigidBody.cpp, строка 1817 · function

```
void FAnimNode_RigidBody::PurgeExpiredWorldObjects()
```

AST · строки 1817–1839

```
1820 Объявляет — TArray<const UPrimitiveComponent*> PurgedEntries;
1821 Перебор — for (auto& WorldEntry : ComponentsInSim)
1823   Объявляет — FWorldObject& WorldObject = WorldEntry.Value;
1825   Если (WorldObject.bExpired)
1827     Вызывает PhysicsSimulation->DestroyActor(WorldObject.ActorHandle)
1828     Записывает в WorldObject.ActorHandle значение nullptr
1830     Вызывает PurgedEntries.Add(WorldEntry.Key)
1835 Перебор — for (const UPrimitiveComponent* PurgedEntry : PurgedEntries)
1837   Вызывает ComponentsInSim.Remove(PurgedEntry)
```

<a id="sym-1164782"></a>

## FAnimNode_RigidBody::UpdateWorldObjects

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_RigidBody.cpp, строка 1844 · function

```
void FAnimNode_RigidBody::UpdateWorldObjects(const FTransform & SpaceTransform)
```

AST · строки 1844–1879

```
1846 Вызывает LLM_SCOPE_BYNAME(TEXT("Animation/RigidBody"))
1849 Если (SimulationSpace != ESimulationSpace::WorldSpace)
1851   Перебор — for (TPair<const UPrimitiveComponent*, FWorldObject>& WorldEntry : ComponentsInSim)
1853     Объявляет — const UPrimitiveComponent* OverlapComp = WorldEntry.Value.Component.Get();
1854     Если (OverlapComp != nullptr)
1856       Объявляет — FWorldObject& WorldObject = WorldEntry.Value;
1857       Объявляет — ImmediatePhysics::FActorHandle* ActorHandle = WorldObject.ActorHandle;
1860       Объявляет — const FTransform CompWorldTransform = OverlapComp->GetComponentTransform();
1861       Объявляет — FTransform CompSpaceTransform;
1862       Вызывает CompSpaceTransform.SetTranslation(SpaceTransform.InverseTransformPosition(CompWorldTransform.GetLocation()))
1863       Вызывает CompSpaceTransform.SetRotation(SpaceTransform.InverseTransformRotation(CompWorldTransform.GetRotation()))
1864       Вызывает CompSpaceTransform.SetScale3D(FVector::OneVector)
1867       Вызывает ActorHandle->SetKinematicTarget(CompSpaceTransform)
1871       Если (WorldObject.bNew)
1873         Записывает в WorldObject.bNew значение false
1874         Вызывает ActorHandle->InitWorldTransform(CompSpaceTransform)
```

<a id="sym-1164783"></a>

## FAnimNode_RigidBody::InitializeBoneReferences

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_RigidBody.cpp, строка 1881 · function

```
void FAnimNode_RigidBody::InitializeBoneReferences(const FBoneContainer & RequiredBones)
```

AST с фрагментами · строки 1881–2008

```
1883 Фрагмент с неоднозначным синтаксисом — DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(InitializeBoneReferences) /** We only need to update simulated bones and children of simulated bones*/ const
1885 Объявляет — int32 NumBodies = Bodies.Num();
1886 Вызывает OutputBoneData.Empty(NumBodies)
1888 Если (!RequiredBones.IsValid())
1890   Вызывает UE_LOGF(LogRBAN, Warning, "FAnimNode_RigidBody::InitializeBoneReferences: Required bones is invalid for Skeleton %ls / SkeletalMesh %ls.", *GetNameSafe(RequiredBones.GetSkeletonAsset()), *GetNameSafe(RequiredBones.GetSkeletalMeshAsset()))
1892   Завершает вызов без значения
1895 Объявляет — const FReferenceSkeleton& RefSkeleton = RequiredBones.GetReferenceSkeleton();
1896 Объявляет — const TArray<FBoneIndexType>& RequiredBoneIndices = RequiredBones.GetBoneIndicesArray();
1897 Объявляет — const int32 NumRequiredBoneIndices = RequiredBoneIndices.Num();
1899 Объявляет — int32 NumSimulatedBodies = 0;
1900 Объявляет — TArray<int32> SimulatedBodyIndices;
1902 Если (BaseBoneRef.BoneName == NAME_None)
1904   Записывает в BaseBoneRef.BoneName значение RefSkeleton.GetBoneName(0)
1909 Вызывает InitializeAndValidateBoneRef(BaseBoneRef, RequiredBones)
1911 Объявляет — bool bHasInvalidBoneReference = false;
1912 Цикл — for (int32 Index = 0; Index < NumRequiredBoneIndices; ++Index)
1914   Объявляет — const FCompactPoseBoneIndex CompactPoseBoneIndex(Index);
1915   Объявляет — const int32 SkeletonBoneIndex = RequiredBones.GetSkeletonIndex(CompactPoseBoneIndex);
1918   Если (!SkeletonBoneIndexToBodyIndex.IsValidIndex(SkeletonBoneIndex))
1920     Записывает в bHasInvalidBoneReference значение true
1921     Выходит из ближайшего цикла или switch — break;
1924   Объявляет — const int32 BodyIndex = SkeletonBoneIndexToBodyIndex[SkeletonBoneIndex];
1926   Если (BodyIndex != INDEX_NONE)
1929     Если (bRBAN_InitializeBoneReferencesRangeCheckEnabled)
1931       Если (!ensure(BodyAnimData.IsValidIndex(BodyIndex)))
1933         Вызывает UE_LOGF(LogRBAN, Warning, "FAnimNode_RigidBody::InitializeBoneReferences: BodyIndex out of range. BodyIndex=%d/%d, SkeletonBoneIndex=%d/%d, CompactPoseBoneIndex=%d, RequiredBoneIndex=%d", BodyIndex, BodyAnimData.Num(), SkeletonBoneIndex, SkeletonBoneIndexToBodyIndex.Num(), CompactPoseBoneIndex.GetInt(), Index)
1936         Записывает в bHasInvalidBoneReference значение true
1937         Выходит из ближайшего цикла или switch — break;
1942     Объявляет — FOutputBoneData* OutputData = new (OutputBoneData) FOutputBoneData();
1943     Записывает в OutputData->BodyIndex значение BodyIndex
1944     Записывает в OutputData->CompactPoseBoneIndex значение CompactPoseBoneIndex
1946     Если (BodyAnimData[BodyIndex].bIsSimulated)
1948       Операция — ++NumSimulatedBodies
1949       Вызывает SimulatedBodyIndices.AddUnique(BodyIndex)
1952     Вызывает OutputData->BoneIndicesToParentBody.Add(CompactPoseBoneIndex)
1955     Записывает в OutputData->ParentBodyIndex значение INDEX_NONE
1956     Объявляет — FCompactPoseBoneIndex CompactParentIndex = RequiredBones.GetParentBoneIndex(CompactPoseBoneIndex);
1957     Цикл с условием — while (CompactParentIndex != INDEX_NONE)
1959       Объявляет — const int32 SkeletonParentBoneIndex = RequiredBones.GetSkeletonIndex(CompactParentIndex);
1962       Если (!SkeletonBoneIndexToBodyIndex.IsValidIndex(SkeletonParentBoneIndex))
1964         Записывает в bHasInvalidBoneReference значение true
1965         Выходит из ближайшего цикла или switch — break;
1968       Записывает в OutputData->ParentBodyIndex значение SkeletonBoneIndexToBodyIndex[SkeletonParentBoneIndex]
1969       Если (OutputData->ParentBodyIndex != INDEX_NONE)
1971         Выходит из ближайшего цикла или switch — break;
1974       Вызывает OutputData->BoneIndicesToParentBody.Add(CompactParentIndex)
1975       Записывает в CompactParentIndex значение RequiredBones.GetParentBoneIndex(CompactParentIndex)
1978     Если (bHasInvalidBoneReference)
1980       Выходит из ближайшего цикла или switch — break;
1985 Если (bHasInvalidBoneReference)
1988   Вызывает UE_LOGF(LogRBAN, Warning, "FAnimNode_RigidBody::InitializeBoneReferences: The Skeleton %ls, is missing bones that SkeletalMesh %ls needs. Skeleton might need to be resaved.", *GetNameSafe(RequiredBones.GetSkeletonAsset()), *GetNameSafe(RequiredBones.GetSkeletalMeshAsset()))
1990   Вызывает ensure(false)
1991   Вызывает OutputBoneData.Empty()
1993 Иначе
1997   Записывает в bCheckForBodyTransformInit значение true
1999   Если (PhysicsSimulation)
2001     Вызывает PhysicsSimulation->SetNumActiveBodies(NumSimulatedBodies, SimulatedBodyIndices)
2005   Вызывает CapturedFrozenPose.Empty()
2006   Вызывает CapturedFrozenCurves.Empty()
```

<a id="sym-1164784"></a>

## FAnimNode_RigidBody::AddImpulseAtLocation

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_RigidBody.cpp, строка 2010 · function

```
void FAnimNode_RigidBody::AddImpulseAtLocation(FVector Impulse,FVector Location,FName BoneName)
```

AST · строки 2010–2021

```
2013 Цикл — for (int32 BodyIndex = 0; BodyIndex < Bodies.Num(); ++BodyIndex)
2015   Объявляет — ImmediatePhysics::FActorHandle* Body = Bodies[BodyIndex];
2016   Если (Body->GetName() == BoneName)
2018     Вызывает Body->AddImpulseAtLocation(Impulse, Location)
```

<a id="sym-1164785"></a>

## FAnimNode_RigidBody::OnInitializeAnimInstance

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_RigidBody.cpp, строка 2023 · function

```
void FAnimNode_RigidBody::OnInitializeAnimInstance(const FAnimInstanceProxy * InProxy,const UAnimInstance * InAnimInstance)
```

Передаёт управление InitPhysics с аргументами InAnimInstance. Сам вызов записан как отдельная инструкция.

AST · строки 2023–2026

```
2025 Вызывает InitPhysics(InAnimInstance)
```

<a id="sym-1164786"></a>

## FAnimNode_RigidBody::PostSerialize

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_RigidBody.cpp, строка 2029 · function

```
void FAnimNode_RigidBody::PostSerialize(const FArchive & Ar)
```

AST · строки 2029–2037

```
2031 Если (bComponentSpaceSimulation_DEPRECATED == false)
2034   Записывает в SimulationSpace значение ESimulationSpace::WorldSpace
2035   Записывает в bComponentSpaceSimulation_DEPRECATED значение true
```

<a id="sym-1164787"></a>

## FAnimNode_RigidBody::IsValidToEvaluate

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_RigidBody.cpp, строка 2040 · function

```
bool FAnimNode_RigidBody::IsValidToEvaluate(const USkeleton * Skeleton,const FBoneContainer & RequiredBones)
```

Возвращает результат BaseBoneRef.IsValidToEvaluate с аргументами RequiredBones. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2040–2043

```
2042 Возвращает BaseBoneRef.IsValidToEvaluate(RequiredBones)
```

<a id="sym-1164788"></a>

## RigidBodyNodeIsPoseScalePropagationEnabledGlobally

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_RigidBody.cpp, строка 2045 · function

```
bool RigidBodyNodeIsPoseScalePropagationEnabledGlobally()
```

Возвращает результат CVarEnableRigidBodyNodePoseScalePropagation.GetValueOnAnyThread без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2045–2048

```
2047 Возвращает CVarEnableRigidBodyNodePoseScalePropagation.GetValueOnAnyThread()
```

<a id="sym-1164789"></a>

## UAnimNodeRigidBodyLibrary::ConvertToRigidBodyAnimNode

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_RigidBody_Library.cpp, строка 7 · function

```
FRigidBodyAnimNodeReference UAnimNodeRigidBodyLibrary::ConvertToRigidBodyAnimNode(const FAnimNodeReference & Node,EAnimNodeReferenceConversionResult & Result)
```

AST · строки 7–10

```
9 Возвращает FAnimNodeReference::ConvertToType<FRigidBodyAnimNodeReference>(Node, Result)
```

<a id="sym-1164790"></a>

## UAnimNodeRigidBodyLibrary::ConvertToRigidBodyAnimNodePure

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_RigidBody_Library.cpp, строка 12 · function

```
void UAnimNodeRigidBodyLibrary::ConvertToRigidBodyAnimNodePure(const FAnimNodeReference & Node,FRigidBodyAnimNodeReference & RigidBodyAnimNode,bool & Result)
```

AST · строки 12–17

```
14 Объявляет — EAnimNodeReferenceConversionResult ConversionResult;
15 Записывает в RigidBodyAnimNode значение ConvertToRigidBodyAnimNode(Node, ConversionResult)
16 Записывает в Result значение (ConversionResult == EAnimNodeReferenceConversionResult::Succeeded)
```

<a id="sym-1164791"></a>

## UAnimNodeRigidBodyLibrary::SetOverridePhysicsAsset

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_RigidBody_Library.cpp, строка 19 · function

```
FRigidBodyAnimNodeReference UAnimNodeRigidBodyLibrary::SetOverridePhysicsAsset(const FRigidBodyAnimNodeReference & Node,UPhysicsAsset * PhysicsAsset)
```

AST · строки 19–29

```
21 Вызывает Node.CallAnimNodeFunction<FAnimNode_RigidBody>( TEXT("SetOverridePhysicsAsset"), [PhysicsAsset](FAnimNode_RigidBody& InRigidBodyNode) { InRigidBodyNode.SetOverridePhysicsAsset(PhysicsAsset); })
28 Возвращает Node
```

<a id="sym-1164792"></a>

## UAnimNodeRigidBodyLibrary::SetOverridePhysicsAsset::__anon65713c020102

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_RigidBody_Library.cpp, строка 24 · function

```
UAnimNodeRigidBodyLibrary::SetOverridePhysicsAsset::__anon65713c020102(FAnimNode_RigidBody& InRigidBodyNode)
```

Лямбда AST · строки 24–26

```
23 Захват лямбды — [PhysicsAsset]
25 Вызывает InRigidBodyNode.SetOverridePhysicsAsset(PhysicsAsset)
```

<a id="sym-1164793"></a>

## FAnimNode_ScaleChainLength::FAnimNode_ScaleChainLength

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_ScaleChainLength.cpp, строка 14 · function

```
FAnimNode_ScaleChainLength::FAnimNode_ScaleChainLength()
```

AST · строки 14–22

```
15 Инициализирует — : DefaultChainLength(0.0f) , TargetLocation(ForceInitToZero) , Alpha(1.f) , ActualAlpha(0.0f) , ChainInitialLength(EScaleChainInitialLength::FixedDefaultLengthValue) , bBoneIndicesCached(false)
21 Пустое тело функции.
```

<a id="sym-1164794"></a>

## FAnimNode_ScaleChainLength::Initialize_AnyThread

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_ScaleChainLength.cpp, строка 24 · function

```
void FAnimNode_ScaleChainLength::Initialize_AnyThread(const FAnimationInitializeContext & Context)
```

AST с фрагментами · строки 24–29

```
26 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(Initialize_AnyThread)
27 Вызывает FAnimNode_Base::Initialize_AnyThread(Context)
28 Вызывает InputPose.Initialize(Context)
```

<a id="sym-1164795"></a>

## FAnimNode_ScaleChainLength::Update_AnyThread

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_ScaleChainLength.cpp, строка 31 · function

```
void FAnimNode_ScaleChainLength::Update_AnyThread(const FAnimationUpdateContext & Context)
```

AST с фрагментами · строки 31–38

```
33 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(Update_AnyThread)
34 Вызывает GetEvaluateGraphExposedInputs().Execute(Context)
35 Вызывает InputPose.Update(Context)
37 Записывает в ActualAlpha значение AlphaScaleBias.ApplyTo(Alpha)
```

<a id="sym-1164796"></a>

## FAnimNode_ScaleChainLength::CacheBones_AnyThread

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_ScaleChainLength.cpp, строка 40 · function

```
void FAnimNode_ScaleChainLength::CacheBones_AnyThread(const FAnimationCacheBonesContext & Context)
```

AST с фрагментами · строки 40–47

```
42 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(CacheBones_AnyThread) InputPose.CacheBones(Context)
46 Записывает в bBoneIndicesCached значение false
```

<a id="sym-1164797"></a>

## FAnimNode_ScaleChainLength::Evaluate_AnyThread

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_ScaleChainLength.cpp, строка 49 · function

```
void FAnimNode_ScaleChainLength::Evaluate_AnyThread(FPoseContext & Output)
```

AST с фрагментами · строки 49–128

```
51 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(Evaluate_AnyThread)
52 Вызывает ANIM_MT_SCOPE_CYCLE_COUNTER_VERBOSE(ScaleChainLength, !IsInGameThread())
55 Вызывает InputPose.Evaluate(Output)
57 Если (!FAnimWeight::IsRelevant(ActualAlpha))
59   Завершает вызов без значения
62 Объявляет — const FBoneContainer& BoneContainer = Output.Pose.GetBoneContainer();
64 Если (!bBoneIndicesCached)
66   Записывает в bBoneIndicesCached значение true
68   Вызывает ChainStartBone.Initialize(BoneContainer)
69   Вызывает ChainEndBone.Initialize(BoneContainer)
70   Вызывает ChainBoneIndices.Reset()
74   Объявляет — const bool bBoneSetupIsValid = ChainStartBone.IsValidToEvaluate(BoneContainer) && ChainEndBone.IsValidToEvaluate(BoneContainer) && BoneContainer.BoneIsChildOf(ChainEndBone.GetCompactPoseIndex(BoneContainer), ChainStartBone.GetCompactPoseIndex(BoneContainer));
77   Если (bBoneSetupIsValid)
79     Объявляет — const FCompactPoseBoneIndex StartBoneIndex = ChainStartBone.GetCompactPoseIndex(BoneContainer);
80     Объявляет — FCompactPoseBoneIndex BoneIndex = ChainEndBone.GetCompactPoseIndex(BoneContainer);
81     Вызывает ChainBoneIndices.Add(BoneIndex)
82     Если (BoneIndex != INDEX_NONE)
84       Объявляет — FCompactPoseBoneIndex ParentBoneIndex = BoneContainer.GetParentBoneIndex(BoneIndex);
85       Цикл с условием — while ((ParentBoneIndex != INDEX_NONE) && (ParentBoneIndex != StartBoneIndex))
87         Записывает в BoneIndex значение ParentBoneIndex
88         Записывает в ParentBoneIndex значение BoneContainer.GetParentBoneIndex(BoneIndex)
89         Вызывает ChainBoneIndices.Insert(BoneIndex, 0)
90       Операция — ;
91       Вызывает ChainBoneIndices.Insert(StartBoneIndex, 0)
97 Если (ChainBoneIndices.Num() < 2)
99   Завершает вызов без значения
102 Объявляет — const FVector TargetLocationCompSpace = Output.AnimInstanceProxy->GetComponentTransform().InverseTransformPosition(TargetLocation);
105 Объявляет — FCSPose<FCompactPose> CSPose;
106 Вызывает CSPose.InitPose(Output.Pose)
108 Объявляет — const FTransform StartTransformCompSpace = CSPose.GetComponentSpaceTransform(ChainBoneIndices[0]);
110 Объявляет — const double DesiredChainLength = (TargetLocationCompSpace - StartTransformCompSpace.GetLocation()).Size();
111 Объявляет — const double InitialChainLength = GetInitialChainLength(Output.Pose, CSPose);
112 Объявляет — const double ChainLengthScale = !FMath::IsNearlyZero(InitialChainLength) ? (DesiredChainLength / InitialChainLength) : 1.0;
113 Объявляет — const double ChainLengthScaleWithAlpha = FMath::LerpStable(1.0, ChainLengthScale, ActualAlpha);
116 Если (FMath::IsNearlyEqual(ChainLengthScaleWithAlpha, 1.0))
118   Завершает вызов без значения
122 Объявляет — FCompactPose& LSPose = Output.Pose;
123 Перебор — for (const FCompactPoseBoneIndex& BoneIndex : ChainBoneIndices)
126   Вызывает LSPose[BoneIndex].ScaleTranslation(ChainLengthScaleWithAlpha)
```

<a id="sym-1164798"></a>

## FAnimNode_ScaleChainLength::GetInitialChainLength

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_ScaleChainLength.cpp, строка 130 · function

```
double FAnimNode_ScaleChainLength::GetInitialChainLength(FCompactPose & InLSPose,FCSPose<FCompactPose> & InCSPose) const
```

AST · строки 130–154

```
132 Выбор ветви — switch (ChainInitialLength)
134   Ветка EScaleChainInitialLength::Distance
136     Объявляет — const FVector ChainStartLocation = InCSPose.GetComponentSpaceTransform(ChainBoneIndices[0]).GetLocation();
137     Объявляет — const FVector ChainEndLocation = InCSPose.GetComponentSpaceTransform(ChainBoneIndices.Last()).GetLocation();
138     Возвращает (ChainEndLocation - ChainStartLocation).Size()
141   Ветка EScaleChainInitialLength::ChainLength
143     Объявляет — double ChainLength = 0.0;
144     Перебор — for (const FCompactPoseBoneIndex& BoneIndex : ChainBoneIndices)
146       Обновляет ChainLength операцией += с InLSPose[BoneIndex].GetTranslation().Size()
148     Возвращает ChainLength
150 Операция — ;
153 Возвращает DefaultChainLength
```

<a id="sym-1164799"></a>

## FAnimNode_ScaleChainLength::GatherDebugData

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_ScaleChainLength.cpp, строка 156 · function

```
void FAnimNode_ScaleChainLength::GatherDebugData(FNodeDebugData & DebugData)
```

AST с фрагментами · строки 156–164

```
158 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(GatherDebugData)
159 Объявляет — FString DebugLine = DebugData.GetNodeName(this);
160 Обновляет DebugLine операцией += с FString::Printf(TEXT("Alpha (%.1f%%)"), ActualAlpha * 100.f)
161 Вызывает DebugData.AddDebugItem(DebugLine)
163 Вызывает InputPose.GatherDebugData(DebugData)
```

<a id="sym-1164800"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_SkeletalControlBase.cpp, строка 16 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogSkeletalControlBase,Warning,Warning)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1164801"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_SkeletalControlBase.cpp, строка 18 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogSkeletalControlBase,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1164802"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_SkeletalControlBase.cpp, строка 20 · prototype

```
DEFINE_LOG_CATEGORY(LogSkeletalControlBase)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1164803"></a>

## FAnimNode_SkeletalControlBase::Initialize_AnyThread

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_SkeletalControlBase.cpp, строка 25 · function

```
void FAnimNode_SkeletalControlBase::Initialize_AnyThread(const FAnimationInitializeContext & Context)
```

AST с фрагментами · строки 25–34

```
27 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(Initialize_AnyThread)
28 Вызывает FAnimNode_Base::Initialize_AnyThread(Context)
30 Вызывает ComponentPose.Initialize(Context)
32 Вызывает AlphaBoolBlend.Reinitialize()
33 Вызывает AlphaScaleBiasClamp.Reinitialize()
```

<a id="sym-1164804"></a>

## FAnimNode_SkeletalControlBase::CacheBones_AnyThread

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_SkeletalControlBase.cpp, строка 36 · function

```
void FAnimNode_SkeletalControlBase::CacheBones_AnyThread(const FAnimationCacheBonesContext & Context)
```

AST с фрагментами · строки 36–46

```
38 Ветка препроцессора — #if WITH_EDITOR
39   Вызывает ClearValidationVisualWarnings()
42 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(CacheBones_AnyThread)
43 Вызывает FAnimNode_Base::CacheBones_AnyThread(Context)
44 Вызывает InitializeBoneReferences(Context.AnimInstanceProxy->GetRequiredBones())
45 Вызывает ComponentPose.CacheBones(Context)
```

<a id="sym-1164805"></a>

## FAnimNode_SkeletalControlBase::UpdateInternal

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_SkeletalControlBase.cpp, строка 48 · function

```
void FAnimNode_SkeletalControlBase::UpdateInternal(const FAnimationUpdateContext & Context)
```

Текст тела в диапазоне Ctags · строки 48–51

```
50 Строка реализации — DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(UpdateInternal)
```

<a id="sym-1164806"></a>

## FAnimNode_SkeletalControlBase::UpdateComponentPose_AnyThread

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_SkeletalControlBase.cpp, строка 53 · function

```
void FAnimNode_SkeletalControlBase::UpdateComponentPose_AnyThread(const FAnimationUpdateContext & Context)
```

AST с фрагментами · строки 53–57

```
55 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(UpdateComponentPose_AnyThread)
56 Вызывает ComponentPose.Update(Context)
```

<a id="sym-1164807"></a>

## FAnimNode_SkeletalControlBase::Update_AnyThread

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_SkeletalControlBase.cpp, строка 59 · function

```
void FAnimNode_SkeletalControlBase::Update_AnyThread(const FAnimationUpdateContext & Context)
```

AST с фрагментами · строки 59–117

```
74 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(Update_AnyThread)
75 Объявляет — UE_DONT_INLINE_CALL UpdateComponentPose_AnyThread(Context);
77 Записывает в ActualAlpha значение 0.f
78 Если (IsLODEnabled(Context.AnimInstanceProxy))
80   Вызывает GetEvaluateGraphExposedInputs().Execute(Context)
83   Выбор ветви — switch (AlphaInputType)
85     Ветка EAnimAlphaInputType::Float
86       Записывает в ActualAlpha значение AlphaScaleBias.ApplyTo(AlphaScaleBiasClamp.ApplyTo(Alpha, Context.GetDeltaTime()))
87       Выходит из ближайшего цикла или switch — break;
88     Ветка EAnimAlphaInputType::Bool
89       Записывает в ActualAlpha значение AlphaBoolBlend.ApplyTo(bAlphaBoolEnabled, Context.GetDeltaTime())
90       Выходит из ближайшего цикла или switch — break;
91     Ветка EAnimAlphaInputType::Curve
92       Если (UAnimInstance* AnimInstance = Cast<UAnimInstance>(Context.AnimInstanceProxy->GetAnimInstanceObject()))
94         Записывает в ActualAlpha значение AlphaScaleBiasClamp.ApplyTo(AnimInstance->GetCurveValue(AlphaCurveName), Context.GetDeltaTime())
96       Выходит из ближайшего цикла или switch — break;
97   Операция — ;
100   Записывает в ActualAlpha значение FMath::Clamp<float>(ActualAlpha, 0.f, 1.f)
102   Если (FAnimWeight::IsRelevant(ActualAlpha))
104     Объявляет — const USkeleton* Skeleton = Context.AnimInstanceProxy->GetSkeleton();
105     Объявляет — const FBoneContainer& RequiredBones = Context.AnimInstanceProxy->GetRequiredBones();
107     Объявляет — bool bIsValidToEvaluate;
108     Объявляет — UE_DONT_INLINE_CALL bIsValidToEvaluate = IsValidToEvaluate(Skeleton, RequiredBones);
109     Если (bIsValidToEvaluate)
111       Объявляет — UE_DONT_INLINE_CALL UpdateInternal(Context);
116 Вызывает TRACE_ANIM_NODE_VALUE(Context, TEXT("Alpha"), ActualAlpha)
```

<a id="sym-1164808"></a>

## ContainsNaN

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_SkeletalControlBase.cpp, строка 119 · function

```
bool ContainsNaN(const TArray<FBoneTransform> & BoneTransforms)
```

AST · строки 119–130

```
121 Цикл — for (int32 i = 0; i < BoneTransforms.Num(); ++i)
123   Если (BoneTransforms[i].Transform.ContainsNaN())
125     Возвращает true
129 Возвращает false
```

<a id="sym-1164809"></a>

## FAnimNode_SkeletalControlBase::EvaluateComponentPose_AnyThread

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_SkeletalControlBase.cpp, строка 132 · function

```
void FAnimNode_SkeletalControlBase::EvaluateComponentPose_AnyThread(FComponentSpacePoseContext & Output)
```

AST с фрагментами · строки 132–137

```
134 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(EvaluateComponentPose_AnyThread)
136 Вызывает ComponentPose.EvaluateComponentSpace(Output)
```

<a id="sym-1164810"></a>

## FAnimNode_SkeletalControlBase::EvaluateComponentSpaceInternal

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_SkeletalControlBase.cpp, строка 139 · function

```
void FAnimNode_SkeletalControlBase::EvaluateComponentSpaceInternal(FComponentSpacePoseContext & Context)
```

AST · строки 139–141

```
140 Пустое тело функции.
```

<a id="sym-1164811"></a>

## FAnimNode_SkeletalControlBase::EvaluateComponentSpace_AnyThread

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_SkeletalControlBase.cpp, строка 143 · function

```
void FAnimNode_SkeletalControlBase::EvaluateComponentSpace_AnyThread(FComponentSpacePoseContext & Output)
```

AST с фрагментами · строки 143–202

```
158 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(EvaluateComponentSpace_AnyThread)
159 Вызывает ANIM_MT_SCOPE_CYCLE_COUNTER_VERBOSE(SkeletalControlBase, !IsInGameThread())
162 Объявляет — FAnimationBaseContext CachedContext(Output);
164 Объявляет — UE_DONT_INLINE_CALL EvaluateComponentPose_AnyThread(Output);
166 Ветка препроцессора — #if WITH_EDITORONLY_DATA
168   Вызывает ForwardedPose.CopyPose(Output.Pose)
171 Ветка препроцессора — #if DO_CHECK
173   Вызывает ensure(Output.ContainsNaN() == false)
177 Если (FAnimWeight::IsRelevant(ActualAlpha))
179   Объявляет — const USkeleton* Skeleton = Output.AnimInstanceProxy->GetSkeleton();
180   Объявляет — const FBoneContainer& RequiredBones = Output.AnimInstanceProxy->GetRequiredBones();
182   Объявляет — bool bIsValidToEvaluate;
183   Объявляет — UE_DONT_INLINE_CALL bIsValidToEvaluate = IsValidToEvaluate(Skeleton, RequiredBones);
184   Если (bIsValidToEvaluate)
186     Вызывает Output.SetNodeIds(CachedContext)
188     Объявляет — UE_DONT_INLINE_CALL EvaluateComponentSpaceInternal(Output);
190     Вызывает BoneTransforms.Reset(BoneTransforms.Num())
191     Объявляет — UE_DONT_INLINE_CALL EvaluateSkeletalControl_AnyThread(Output, BoneTransforms);
193     Если (BoneTransforms.Num() > 0)
195       Объявляет — const float BlendWeight = FMath::Clamp<float>(ActualAlpha, 0.f, 1.f);
196       Вызывает Output.Pose.LocalBlendCSBoneTransforms(BoneTransforms, BlendWeight)
```

<a id="sym-1164812"></a>

## FAnimNode_SkeletalControlBase::AddDebugNodeData

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_SkeletalControlBase.cpp, строка 204 · function

```
void FAnimNode_SkeletalControlBase::AddDebugNodeData(FString & OutDebugData)
```

AST · строки 204–207

```
206 Обновляет OutDebugData операцией += с FString::Printf(TEXT("Alpha: %.1f%%"), ActualAlpha*100.f)
```

<a id="sym-1164813"></a>

## FAnimNode_SkeletalControlBase::EvaluateSkeletalControl_AnyThread

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_SkeletalControlBase.cpp, строка 209 · function

```
void FAnimNode_SkeletalControlBase::EvaluateSkeletalControl_AnyThread(FComponentSpacePoseContext & Output,TArray<FBoneTransform> & OutBoneTransforms)
```

AST · строки 209–211

```
210 Пустое тело функции.
```

<a id="sym-1164814"></a>

## FAnimNode_SkeletalControlBase::SetAlpha

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_SkeletalControlBase.cpp, строка 213 · function

```
void FAnimNode_SkeletalControlBase::SetAlpha(float InAlpha)
```

AST · строки 213–217

```
215 Записывает в Alpha значение InAlpha
216 Записывает в ActualAlpha значение InAlpha
```

<a id="sym-1164815"></a>

## FAnimNode_SkeletalControlBase::GetAlpha

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_SkeletalControlBase.cpp, строка 219 · function

```
float FAnimNode_SkeletalControlBase::GetAlpha() const
```

AST · строки 219–222

```
221 Возвращает ActualAlpha
```

<a id="sym-1164816"></a>

## FAnimNode_SkeletalControlBase::InitializeAndValidateBoneRef

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_SkeletalControlBase.cpp, строка 224 · function

```
void FAnimNode_SkeletalControlBase::InitializeAndValidateBoneRef(FBoneReference & BoneRef,const FBoneContainer & RequiredBones)
```

AST · строки 224–244

```
226 Если (BoneRef.BoneName != NAME_None)
228   Вызывает BoneRef.Initialize(RequiredBones)
231 Если (!BoneRef.HasValidSetup())
233   Объявляет — const FText ErrorText = FText::Format(LOCTEXT("SkeletalControlBoneError", "Referenced Bone {0} does not exist on SkeletalMesh {1}."), FText::AsCultureInvariant(BoneRef.BoneName.ToString()), FText::AsCultureInvariant(GetNameSafe(RequiredBones.GetSkeletalMeshAsset())));
237   Ветка препроцессора — #if WITH_EDITOR
238     Вызывает AddValidationVisualWarning(ErrorText)
242   Вызывает UE_LOGF(LogSkeletalControlBase, Log, "%ls", *ErrorText.ToString())
```

<a id="sym-1164817"></a>

## FAnimNode_SkeletalControlBase::AddBoneRefMissingVisualWarning

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_SkeletalControlBase.cpp, строка 247 · function

```
void FAnimNode_SkeletalControlBase::AddBoneRefMissingVisualWarning(const FString & BoneName,const FString & SkeletalMeshName)
```

AST · строки 247–252

```
249 Объявляет — const FText ErrorText = FText::Format(LOCTEXT("SkeletalControlBoneVisualWarning", "Simulation Base Bone {0} does not exist on SkeletalMesh {1}."), FText::FromString(BoneName), FText::FromString(SkeletalMeshName));
251 Вызывает AddValidationVisualWarning(ErrorText)
```

<a id="sym-1164818"></a>

## FAnimNode_SkeletalControlBase::AddValidationVisualWarning

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_SkeletalControlBase.cpp, строка 254 · function

```
void FAnimNode_SkeletalControlBase::AddValidationVisualWarning(FText ValidationVisualWarning)
```

AST · строки 254–266

```
256 Ветка препроцессора — #if WITH_EDITORONLY_DATA
257   Если (ValidationVisualWarningMessage.IsEmpty())
259     Записывает в ValidationVisualWarningMessage значение ValidationVisualWarning
261   Иначе
263     Записывает в ValidationVisualWarningMessage значение FText::Format(FText::FromString(TEXT("{0}\n{1}")), ValidationVisualWarningMessage, ValidationVisualWarning)
```

<a id="sym-1164819"></a>

## FAnimNode_SkeletalControlBase::ClearValidationVisualWarnings

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_SkeletalControlBase.cpp, строка 268 · function

```
void FAnimNode_SkeletalControlBase::ClearValidationVisualWarnings()
```

AST · строки 268–271

```
270 Записывает в ValidationVisualWarningMessage значение FText::GetEmpty()
```

<a id="sym-1164820"></a>

## FAnimNode_SkeletalControlBase::HasValidationVisualWarnings

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_SkeletalControlBase.cpp, строка 273 · function

```
bool FAnimNode_SkeletalControlBase::HasValidationVisualWarnings() const
```

AST · строки 273–276

```
275 Возвращает ValidationVisualWarningMessage.IsEmpty() == false
```

<a id="sym-1164821"></a>

## FAnimNode_SkeletalControlBase::GetValidationVisualWarningMessage

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_SkeletalControlBase.cpp, строка 278 · function

```
FText FAnimNode_SkeletalControlBase::GetValidationVisualWarningMessage() const
```

AST · строки 278–281

```
280 Возвращает ValidationVisualWarningMessage
```

<a id="sym-1164822"></a>

## FAnimNode_SplineIK::FAnimNode_SplineIK

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_SplineIK.cpp, строка 15 · function

```
FAnimNode_SplineIK::FAnimNode_SplineIK()
```

AST · строки 15–26

```
16 Инициализирует — : BoneAxis(ESplineBoneAxis::X) , bAutoCalculateSpline(true) , PointCount(2) , Roll(0.0f) , TwistStart(0.0f) , TwistEnd(0.0f) , Stretch(0.0f) , Offset(0.0f) , OriginalSplineLength(0.0f)
25 Пустое тело функции.
```

<a id="sym-1164823"></a>

## FAnimNode_SplineIK::GatherDebugData

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_SplineIK.cpp, строка 28 · function

```
void FAnimNode_SplineIK::GatherDebugData(FNodeDebugData & DebugData)
```

AST с фрагментами · строки 28–39

```
30 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(GatherDebugData)
31 Объявляет — FString DebugLine = DebugData.GetNodeName(this);
33 Обновляет DebugLine операцией += с "("
34 Вызывает AddDebugNodeData(DebugLine)
35 Обновляет DebugLine операцией += с FString::Printf(TEXT(" StartBone: %s, EndBone: %s)"), *StartBone.BoneName.ToString(), *EndBone.BoneName.ToString())
36 Вызывает DebugData.AddDebugItem(DebugLine)
38 Вызывает ComponentPose.GatherDebugData(DebugData)
```

<a id="sym-1164824"></a>

## FAnimNode_SplineIK::OnInitializeAnimInstance

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_SplineIK.cpp, строка 41 · function

```
void FAnimNode_SplineIK::OnInitializeAnimInstance(const FAnimInstanceProxy * InProxy,const UAnimInstance * InAnimInstance)
```

AST · строки 41–47

```
43 Если (InAnimInstance->GetSkelMeshComponent() && InAnimInstance->GetSkelMeshComponent()->GetSkeletalMeshAsset())
45   Вызывает GatherBoneReferences(InAnimInstance->GetSkelMeshComponent()->GetSkeletalMeshAsset()->GetRefSkeleton())
```

<a id="sym-1164825"></a>

## FAnimNode_SplineIK::EvaluateSkeletalControl_AnyThread

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_SplineIK.cpp, строка 56 · function

```
void FAnimNode_SplineIK::EvaluateSkeletalControl_AnyThread(FComponentSpacePoseContext & Output,TArray<FBoneTransform> & OutBoneTransforms)
```

AST с фрагментами · строки 56–105

```
58 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(EvaluateSkeletalControl_AnyThread)
59 Вызывает ANIM_MT_SCOPE_CYCLE_COUNTER_VERBOSE(SplineIK, !IsInGameThread())
61 Если (CachedBoneReferences.Num() > 0)
63   Объявляет — const FBoneContainer& BoneContainer = Output.Pose.GetPose().GetBoneContainer();
65   Вызывает TransformSpline()
67   Объявляет — const float TotalSplineLength = TransformedSpline.GetSplineLength();
68   Объявляет — const float TotalSplineAlpha = TransformedSpline.ReparamTable.Points.Last().OutVal;
69   Вызывает TwistBlend.SetValueRange(TwistStart, TwistEnd)
71   Объявляет — TArray<FTransform>& InTransforms = FSplineIKScratchArea::Get().InTransforms;
72   Объявляет — TArray<FTransform>& OutTransforms = FSplineIKScratchArea::Get().OutTransforms;
73   Объявляет — TArray<FCompactPoseBoneIndex>& CompactPoseBoneIndices = FSplineIKScratchArea::Get().CompactPoseBoneIndices;
74   Вызывает InTransforms.Reset()
75   Вызывает OutTransforms.Reset()
76   Вызывает CompactPoseBoneIndices.Reset()
78   Объявляет — const int32 BoneCount = CachedBoneReferences.Num();
79   Цикл — for (int32 BoneIndex = 0; BoneIndex < BoneCount; BoneIndex++)
81     Объявляет — const FSplineIKCachedBoneData& BoneData = CachedBoneReferences[BoneIndex];
82     Если (!BoneData.Bone.IsValidToEvaluate(BoneContainer))
84       Выходит из ближайшего цикла или switch — break;
87     Объявляет — int32 CompactPoseIndexIndex = CompactPoseBoneIndices.Add(BoneData.Bone.GetCompactPoseIndex(BoneContainer));
88     Вызывает InTransforms.Add(Output.Pose.GetComponentSpaceTransform(CompactPoseBoneIndices[CompactPoseIndexIndex]))
91   Вызывает AnimationCore::SolveSplineIK(InTransforms, TransformedSpline.Position, TransformedSpline.Rotation, TransformedSpline.Scale, TotalSplineAlpha, TotalSplineLength, FFloatMapping::CreateRaw(this, &FAnimNode_SplineIK::GetTwist, TotalSplineAlpha), Roll, Stretch, Offset, (EAxis::Type)BoneAxis, FFindParamAtFirstSphereIntersection::CreateRaw(this, &FAnimNode_SplineIK::FindParamAtFirstSphereIntersection), CachedOffsetRotations, CachedBoneLengths, OriginalSplineLength, OutTransforms)
93   Вызывает check(InTransforms.Num() == OutTransforms.Num())
94   Вызывает check(InTransforms.Num() == CompactPoseBoneIndices.Num())
96   Объявляет — const int32 NumOutputBones = CompactPoseBoneIndices.Num();
97   Цикл — for (int32 OutBoneIndex = 0; OutBoneIndex < NumOutputBones; OutBoneIndex++)
99     Вызывает OutBoneTransforms.Emplace(CompactPoseBoneIndices[OutBoneIndex], OutTransforms[OutBoneIndex])
103 Вызывает TRACE_ANIM_NODE_VALUE(Output, TEXT("Start Bone"), StartBone.BoneName)
104 Вызывает TRACE_ANIM_NODE_VALUE(Output, TEXT("End Bone"), EndBone.BoneName)
```

<a id="sym-1164826"></a>

## FAnimNode_SplineIK::IsValidToEvaluate

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_SplineIK.cpp, строка 107 · function

```
bool FAnimNode_SplineIK::IsValidToEvaluate(const USkeleton * Skeleton,const FBoneContainer & RequiredBones)
```

AST · строки 107–122

```
110 Если (CachedBoneReferences.Num() > 0)
112   Перебор — for (FSplineIKCachedBoneData& CachedBoneData : CachedBoneReferences)
114     Если (CachedBoneData.Bone.IsValidToEvaluate(RequiredBones))
116       Возвращает true
121 Возвращает false
```

<a id="sym-1164827"></a>

## FAnimNode_SplineIK::InitializeBoneReferences

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_SplineIK.cpp, строка 124 · function

```
void FAnimNode_SplineIK::InitializeBoneReferences(const FBoneContainer & RequiredBones)
```

AST с фрагментами · строки 124–136

```
126 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(InitializeBoneReferences) StartBone.Initialize(RequiredBones)
128 Вызывает EndBone.Initialize(RequiredBones)
130 Вызывает GatherBoneReferences(RequiredBones.GetReferenceSkeleton())
132 Перебор — for (FSplineIKCachedBoneData& CachedBoneData : CachedBoneReferences)
134   Вызывает CachedBoneData.Bone.Initialize(RequiredBones)
```

<a id="sym-1164828"></a>

## FAnimNode_SplineIK::GetTransformedSplinePoint

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_SplineIK.cpp, строка 138 · function

```
FTransform FAnimNode_SplineIK::GetTransformedSplinePoint(int32 TransformIndex) const
```

AST · строки 138–146

```
140 Если (TransformedSpline.Rotation.Points.IsValidIndex(TransformIndex))
142   Возвращает FTransform(TransformedSpline.Rotation.Points[TransformIndex].OutVal, TransformedSpline.Position.Points[TransformIndex].OutVal, TransformedSpline.Scale.Points[TransformIndex].OutVal)
145 Возвращает FTransform::Identity
```

<a id="sym-1164829"></a>

## FAnimNode_SplineIK::GetControlPoint

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_SplineIK.cpp, строка 148 · function

```
FTransform FAnimNode_SplineIK::GetControlPoint(int32 TransformIndex) const
```

AST · строки 148–156

```
150 Если (ControlPoints.IsValidIndex(TransformIndex))
152   Возвращает ControlPoints[TransformIndex]
155 Возвращает FTransform::Identity
```

<a id="sym-1164830"></a>

## FAnimNode_SplineIK::SetControlPoint

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_SplineIK.cpp, строка 158 · function

```
void FAnimNode_SplineIK::SetControlPoint(int32 TransformIndex,const FTransform & InTransform)
```

AST · строки 158–164

```
160 Если (ControlPoints.IsValidIndex(TransformIndex))
162   Записывает в ControlPoints[TransformIndex] значение InTransform
```

<a id="sym-1164831"></a>

## FAnimNode_SplineIK::SetControlPointLocation

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_SplineIK.cpp, строка 166 · function

```
void FAnimNode_SplineIK::SetControlPointLocation(int32 TransformIndex,const FVector & InLocation)
```

AST · строки 166–172

```
168 Если (ControlPoints.IsValidIndex(TransformIndex))
170   Вызывает ControlPoints[TransformIndex].SetLocation(InLocation)
```

<a id="sym-1164832"></a>

## FAnimNode_SplineIK::SetControlPointRotation

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_SplineIK.cpp, строка 174 · function

```
void FAnimNode_SplineIK::SetControlPointRotation(int32 TransformIndex,const FQuat & InRotation)
```

AST · строки 174–180

```
176 Если (ControlPoints.IsValidIndex(TransformIndex))
178   Вызывает ControlPoints[TransformIndex].SetRotation(InRotation)
```

<a id="sym-1164833"></a>

## FAnimNode_SplineIK::SetControlPointScale

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_SplineIK.cpp, строка 182 · function

```
void FAnimNode_SplineIK::SetControlPointScale(int32 TransformIndex,const FVector & InScale)
```

AST · строки 182–188

```
184 Если (ControlPoints.IsValidIndex(TransformIndex))
186   Вызывает ControlPoints[TransformIndex].SetScale3D(InScale)
```

<a id="sym-1164834"></a>

## FAnimNode_SplineIK::TransformSpline

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_SplineIK.cpp, строка 190 · function

```
void FAnimNode_SplineIK::TransformSpline()
```

AST · строки 190–221

```
192 Вызывает TransformedSpline.Position.Reset()
193 Вызывает TransformedSpline.Rotation.Reset()
194 Вызывает TransformedSpline.Scale.Reset()
196 Цикл — for (int32 PointIndex = 0; PointIndex < BoneSpline.Position.Points.Num(); PointIndex++)
198   Объявляет — FTransform ControlPoint;
199   Если (ControlPoints.IsValidIndex(PointIndex))
201     Записывает в ControlPoint значение ControlPoints[PointIndex]
204   Объявляет — FTransform PointTransform;
205   Вызывает PointTransform.SetLocation(BoneSpline.Position.Points[PointIndex].OutVal + ControlPoint.GetLocation())
206   Вызывает PointTransform.SetRotation(ControlPoint.GetRotation() * BoneSpline.Rotation.Points[PointIndex].OutVal)
207   Вызывает PointTransform.SetScale3D(BoneSpline.Scale.Points[PointIndex].OutVal * ControlPoint.GetScale3D())
209   Вызывает TransformedSpline.Position.Points.Emplace(BoneSpline.Position.Points[PointIndex])
210   Вызывает TransformedSpline.Rotation.Points.Emplace(BoneSpline.Rotation.Points[PointIndex])
211   Вызывает TransformedSpline.Scale.Points.Emplace(BoneSpline.Scale.Points[PointIndex])
213   Записывает в TransformedSpline.Position.Points[PointIndex].OutVal значение PointTransform.GetLocation()
214   Записывает в TransformedSpline.Rotation.Points[PointIndex].OutVal значение PointTransform.GetRotation()
215   Записывает в TransformedSpline.Scale.Points[PointIndex].OutVal значение PointTransform.GetScale3D()
218 Вызывает TransformedSpline.UpdateSpline()
220 Вызывает FSplinePositionLinearApproximation::Build(TransformedSpline, LinearApproximation)
```

<a id="sym-1164835"></a>

## FAnimNode_SplineIK::FindParamAtFirstSphereIntersection

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_SplineIK.cpp, строка 223 · function

```
float FAnimNode_SplineIK::FindParamAtFirstSphereIntersection(const FVector & InOrigin,float InRadius,int32 & StartingLinearIndex)
```

AST · строки 223–248

```
225 Объявляет — const double RadiusSquared = InRadius * InRadius;
226 Объявляет — const int32 LinearCount = LinearApproximation.Num() - 1;
227 Цикл — for (int32 LinearIndex = StartingLinearIndex; LinearIndex < LinearCount; ++LinearIndex)
229   Объявляет — const FSplinePositionLinearApproximation& LinearPoint = LinearApproximation[LinearIndex];
230   Объявляет — const FSplinePositionLinearApproximation& NextLinearPoint = LinearApproximation[LinearIndex + 1];
232   Объявляет — const double InnerDistanceSquared = (InOrigin - LinearPoint.Position).SizeSquared();
233   Объявляет — const double OuterDistanceSquared = (InOrigin - NextLinearPoint.Position).SizeSquared();
234   Если (InnerDistanceSquared <= RadiusSquared && OuterDistanceSquared >= RadiusSquared)
236     Записывает в StartingLinearIndex значение LinearIndex
238     Объявляет — const double InnerDistance = FMath::Sqrt(InnerDistanceSquared);
239     Объявляет — const double OuterDistance = FMath::Sqrt(OuterDistanceSquared);
240     Объявляет — const double InterpParam = FMath::Clamp((InRadius - InnerDistance) / (OuterDistance - InnerDistance), 0.0f, 1.0f);
242     Возвращает FMath::Lerp(LinearPoint.SplineParam, NextLinearPoint.SplineParam, InterpParam)
246 Записывает в StartingLinearIndex значение 0
247 Возвращает TransformedSpline.ReparamTable.Points.Last().OutVal
```

<a id="sym-1164836"></a>

## FAnimNode_SplineIK::GatherBoneReferences

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_SplineIK.cpp, строка 250 · function

```
void FAnimNode_SplineIK::GatherBoneReferences(const FReferenceSkeleton & RefSkeleton)
```

AST · строки 250–294

```
252 Вызывает CachedBoneReferences.Reset()
254 Объявляет — int32 StartIndex = RefSkeleton.FindBoneIndex(StartBone.BoneName);
255 Объявляет — int32 EndIndex = RefSkeleton.FindBoneIndex(EndBone.BoneName);
257 Если (StartIndex != INDEX_NONE && EndIndex != INDEX_NONE)
260   Объявляет — int32 BoneIndex = EndIndex;
261   Цикл с условием — while (BoneIndex != StartIndex)
264     Если (BoneIndex == INDEX_NONE)
266       Вызывает CachedBoneReferences.Reset()
267       Выходит из ближайшего цикла или switch — break;
270     Объявляет — FName BoneName = RefSkeleton.GetBoneName(BoneIndex);
271     Вызывает CachedBoneReferences.EmplaceAt(0, BoneName, BoneIndex)
273     Записывает в BoneIndex значение RefSkeleton.GetParentIndex(BoneIndex)
276   Если (CachedBoneReferences.Num())
278     Объявляет — FName BoneName = RefSkeleton.GetBoneName(StartIndex);
279     Вызывает CachedBoneReferences.EmplaceAt(0, BoneName, StartIndex)
282     Если (bAutoCalculateSpline)
284       Вызывает ControlPoints.SetNum(CachedBoneReferences.Num())
286     Иначе
288       Вызывает ControlPoints.SetNum(FMath::Max(2, PointCount))
293 Вызывает BuildBoneSpline(RefSkeleton)
```

<a id="sym-1164837"></a>

## FAnimNode_SplineIK::BuildBoneSpline

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_SplineIK.cpp, строка 296 · function

```
void FAnimNode_SplineIK::BuildBoneSpline(const FReferenceSkeleton & RefSkeleton)
```

AST · строки 296–398

```
298 Если (CachedBoneReferences.Num() > 0)
300   Объявляет — TArray<FTransform> ComponentSpaceTransforms;
301   Вызывает FAnimationRuntime::FillUpComponentSpaceTransforms(RefSkeleton, RefSkeleton.GetRefBonePose(), ComponentSpaceTransforms)
304   Вызывает CachedBoneLengths.Reset()
305   Вызывает CachedOffsetRotations.Reset()
306   Цикл — for (int32 BoneIndex = 0; BoneIndex < CachedBoneReferences.Num(); BoneIndex++)
308     Объявляет — double BoneLength = 0.0f;
309     Объявляет — FQuat BoneOffsetRotation = FQuat::Identity;
311     Если (BoneIndex > 0)
313       Объявляет — FSplineIKCachedBoneData& BoneData = CachedBoneReferences[BoneIndex];
314       Объявляет — const FTransform& Transform = ComponentSpaceTransforms[BoneData.RefSkeletonIndex];
316       Объявляет — const FSplineIKCachedBoneData& ParentBoneData = CachedBoneReferences[BoneIndex - 1];
317       Объявляет — const FTransform& ParentTransform = ComponentSpaceTransforms[ParentBoneData.RefSkeletonIndex];
318       Объявляет — const FVector BoneDir = Transform.GetLocation() - ParentTransform.GetLocation();
319       Записывает в BoneLength значение BoneDir.Size()
322       Объявляет — FVector TransformedAxis = Transform.GetRotation().RotateVector(FMatrix::Identity.GetUnitAxis((EAxis::Type)BoneAxis)).GetSafeNormal();
323       Записывает в BoneOffsetRotation значение FQuat::FindBetweenNormals(BoneDir.GetSafeNormal(), TransformedAxis)
326     Вызывает CachedBoneLengths.Add(static_cast<float>(BoneLength))
327     Вызывает CachedOffsetRotations.Add(BoneOffsetRotation)
331   Вызывает BoneSpline.Position.Reset()
332   Вызывает BoneSpline.Rotation.Reset()
333   Вызывает BoneSpline.Scale.Reset()
335   Объявляет — const int32 ClampedPointCount = FMath::Max(2, PointCount);
336   Если (bAutoCalculateSpline || ClampedPointCount == CachedBoneReferences.Num())
339     Цикл — for (int32 BoneIndex = 0; BoneIndex < CachedBoneReferences.Num(); BoneIndex++)
341       Объявляет — FSplineIKCachedBoneData& BoneData = CachedBoneReferences[BoneIndex];
342       Объявляет — const float CurveAlpha = (float)BoneIndex;
344       Объявляет — const FTransform& Transform = ComponentSpaceTransforms[BoneData.RefSkeletonIndex];
345       Вызывает BoneSpline.Position.Points.Emplace(CurveAlpha, Transform.GetLocation(), FVector::ZeroVector, FVector::ZeroVector, CIM_CurveAuto)
346       Вызывает BoneSpline.Rotation.Points.Emplace(CurveAlpha, Transform.GetRotation(), FQuat::Identity, FQuat::Identity, CIM_Linear)
347       Вызывает BoneSpline.Scale.Points.Emplace(CurveAlpha, Transform.GetScale3D(), FVector::ZeroVector, FVector::ZeroVector, CIM_CurveAuto)
350   Иначе
354     Вызывает TransformedSpline.Position.Reset()
355     Вызывает TransformedSpline.Rotation.Reset()
356     Вызывает TransformedSpline.Scale.Reset()
359     Объявляет — float TotalBoneCount = (float)(CachedBoneReferences.Num() - 1);
360     Цикл — for (int32 BoneIndex = 0; BoneIndex < CachedBoneReferences.Num(); BoneIndex++)
362       Объявляет — const FSplineIKCachedBoneData& BoneData = CachedBoneReferences[BoneIndex];
363       Объявляет — const float CurveAlpha = (float)BoneIndex / TotalBoneCount;
365       Объявляет — const FTransform& Transform = ComponentSpaceTransforms[BoneData.RefSkeletonIndex];
366       Вызывает TransformedSpline.Position.Points.Emplace(CurveAlpha, Transform.GetLocation(), FVector::ZeroVector, FVector::ZeroVector, CIM_CurveAuto)
367       Вызывает TransformedSpline.Rotation.Points.Emplace(CurveAlpha, Transform.GetRotation(), FQuat::Identity, FQuat::Identity, CIM_Linear)
368       Вызывает TransformedSpline.Scale.Points.Emplace(CurveAlpha, Transform.GetScale3D(), FVector::ZeroVector, FVector::ZeroVector, CIM_CurveAuto)
371     Вызывает TransformedSpline.UpdateSpline()
375     Объявляет — float TotalPointCount = (float)(ClampedPointCount - 1);
376     Цикл — for (int32 PointIndex = 0; PointIndex < ClampedPointCount; ++PointIndex)
378       Объявляет — const float TransformedCurveAlpha = (float)PointIndex / TotalPointCount;
379       Объявляет — const float CurveAlpha = (float)PointIndex;
381       Вызывает BoneSpline.Position.Points.Emplace(CurveAlpha, TransformedSpline.Position.Eval(TransformedCurveAlpha), FVector::ZeroVector, FVector::ZeroVector, CIM_CurveAuto)
382       Вызывает BoneSpline.Rotation.Points.Emplace(CurveAlpha, TransformedSpline.Rotation.Eval(TransformedCurveAlpha), FQuat::Identity, FQuat::Identity, CIM_Linear)
383       Вызывает BoneSpline.Scale.Points.Emplace(CurveAlpha, TransformedSpline.Scale.Eval(TransformedCurveAlpha), FVector::ZeroVector, FVector::ZeroVector, CIM_CurveAuto)
387     Вызывает TransformedSpline.Position.Reset()
388     Вызывает TransformedSpline.Rotation.Reset()
389     Вызывает TransformedSpline.Scale.Reset()
392   Вызывает BoneSpline.UpdateSpline()
394   Записывает в OriginalSplineLength значение BoneSpline.GetSplineLength()
396   Вызывает FSplinePositionLinearApproximation::Build(BoneSpline, LinearApproximation)
```

<a id="sym-1164838"></a>

## FAnimNode_SplineIK::GetTwist

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_SplineIK.cpp, строка 400 · function

```
float FAnimNode_SplineIK::GetTwist(float InAlpha,float TotalSplineAlpha)
```

AST · строки 400–404

```
402 Вызывает TwistBlend.SetAlpha(InAlpha / TotalSplineAlpha)
403 Возвращает TwistBlend.GetBlendedValue()
```

<a id="sym-1164839"></a>

## FAnimNode_SpringBone::FAnimNode_SpringBone

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_SpringBone.cpp, строка 16 · function

```
FAnimNode_SpringBone::FAnimNode_SpringBone()
```

AST · строки 16–39

```
17 Инициализирует — : MaxDisplacement(0.0) , SpringStiffness(50.0) , SpringDamping(4.0) , ErrorResetThresh(256.0) , BoneLocation(FVector::ZeroVector) , BoneVelocity(FVector::ZeroVector) , OwnerVelocity(FVector::ZeroVector) , RemainingTime(0.f) #if WITH_EDITORONLY_DATA , bNoZSpring_DEPRECATED(false) #endif , bLimitDisplacement(false) , bTranslateX(true) , bTranslateY(true) , bTranslateZ(true) , bRotateX(false) , bRotateY(false) , bRotateZ(false) , bHadValidStrength(false) , bOverrideOwnerVelocity(false) , OwnerVelocityOverride(FVector::ZeroVector)
38 Пустое тело функции.
```

<a id="sym-1164840"></a>

## FAnimNode_SpringBone::Initialize_AnyThread

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_SpringBone.cpp, строка 41 · function

```
void FAnimNode_SpringBone::Initialize_AnyThread(const FAnimationInitializeContext & Context)
```

AST с фрагментами · строки 41–47

```
43 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(Initialize_AnyThread)
44 Вызывает FAnimNode_SkeletalControlBase::Initialize_AnyThread(Context)
46 Записывает в RemainingTime значение 0.0f
```

<a id="sym-1164841"></a>

## FAnimNode_SpringBone::CacheBones_AnyThread

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_SpringBone.cpp, строка 49 · function

```
void FAnimNode_SpringBone::CacheBones_AnyThread(const FAnimationCacheBonesContext & Context)
```

AST с фрагментами · строки 49–53

```
51 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(CacheBones_AnyThread)
52 Вызывает FAnimNode_SkeletalControlBase::CacheBones_AnyThread(Context)
```

<a id="sym-1164842"></a>

## FAnimNode_SpringBone::UpdateInternal

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_SpringBone.cpp, строка 55 · function

```
void FAnimNode_SpringBone::UpdateInternal(const FAnimationUpdateContext & Context)
```

AST с фрагментами · строки 55–64

```
57 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(UpdateInternal)
58 Вызывает FAnimNode_SkeletalControlBase::UpdateInternal(Context)
60 Обновляет RemainingTime операцией += с Context.GetDeltaTime()
63 Записывает в FixedTimeStep значение (1.f / 120.f) * TimeDilation
```

<a id="sym-1164843"></a>

## FAnimNode_SpringBone::GatherDebugData

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_SpringBone.cpp, строка 66 · function

```
void FAnimNode_SpringBone::GatherDebugData(FNodeDebugData & DebugData)
```

AST с фрагментами · строки 66–77

```
68 Фрагмент с неоднозначным синтаксисом — DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(GatherDebugData) const
69 Объявляет — float ActualBiasedAlpha = AlphaScaleBias.ApplyTo(Alpha);
72 Объявляет — FString DebugLine = DebugData.GetNodeName(this);
73 Обновляет DebugLine операцией += с FString::Printf(TEXT("(Alpha: %.1f%% RemainingTime: %.3f)"), ActualBiasedAlpha*100.f, RemainingTime)
75 Вызывает DebugData.AddDebugItem(DebugLine)
76 Вызывает ComponentPose.GatherDebugData(DebugData)
```

<a id="sym-1164844"></a>

## CopyToVectorByFlags

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_SpringBone.cpp, строка 79 · function

```
void CopyToVectorByFlags(FVector & DestVec,const FVector & SrcVec,bool bX,bool bY,bool bZ)
```

AST · строки 79–93

```
81 Если (bX)
83   Записывает в DestVec.X значение SrcVec.X
85 Если (bY)
87   Записывает в DestVec.Y значение SrcVec.Y
89 Если (bZ)
91   Записывает в DestVec.Z значение SrcVec.Z
```

<a id="sym-1164845"></a>

## FAnimNode_SpringBone::EvaluateSkeletalControl_AnyThread

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_SpringBone.cpp, строка 95 · function

```
void FAnimNode_SpringBone::EvaluateSkeletalControl_AnyThread(FComponentSpacePoseContext & Output,TArray<FBoneTransform> & OutBoneTransforms)
```

AST с фрагментами · строки 95–228

```
97 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(EvaluateSkeletalControl_AnyThread)
98 Вызывает ANIM_MT_SCOPE_CYCLE_COUNTER_VERBOSE(SpringBone, !IsInGameThread())
100 Вызывает check(OutBoneTransforms.Num() == 0)
102 Объявляет — const bool bNoOffset = !bTranslateX && !bTranslateY && !bTranslateZ;
103 Если (bNoOffset)
105   Завершает вызов без значения
109 Объявляет — const FBoneContainer& BoneContainer = Output.Pose.GetPose().GetBoneContainer();
111 Объявляет — const FCompactPoseBoneIndex SpringBoneIndex = SpringBone.GetCompactPoseIndex(BoneContainer);
112 Объявляет — const FTransform& SpaceBase = Output.Pose.GetComponentSpaceTransform(SpringBoneIndex);
113 Объявляет — FTransform BoneTransformInWorldSpace = SpaceBase * Output.AnimInstanceProxy->GetComponentTransform();
115 Объявляет — FVector const TargetPos = BoneTransformInWorldSpace.GetLocation();
118 Если (RemainingTime == 0.0f)
120   Записывает в BoneLocation значение TargetPos
121   Записывает в BoneVelocity значение FVector::ZeroVector
124 Если (!FMath::IsNearlyZero(FixedTimeStep, KINDA_SMALL_NUMBER))
126   Цикл с условием — while (RemainingTime > FixedTimeStep)
129     Объявляет — FVector const BaseTranslation = (OwnerVelocity * FixedTimeStep);
130     Обновляет BoneLocation операцией += с BaseTranslation
133     Если (((TargetPos - BoneLocation).SizeSquared() > (ErrorResetThresh*ErrorResetThresh)))
135       Записывает в BoneLocation значение TargetPos
136       Записывает в BoneVelocity значение FVector::ZeroVector
140     Объявляет — FVector const Error = (TargetPos - BoneLocation);
141     Объявляет — FVector const DampingForce = SpringDamping * BoneVelocity;
142     Объявляет — FVector const SpringForce = SpringStiffness * Error;
145     Объявляет — FVector const Acceleration = SpringForce - DampingForce;
149     Объявляет — double const CutOffDampingValue = 1.0 / FixedTimeStep;
150     Если (SpringDamping > CutOffDampingValue)
152       Объявляет — double const SafetyScale = CutOffDampingValue / SpringDamping;
153       Обновляет BoneVelocity операцией += с SafetyScale * (Acceleration * FixedTimeStep)
155     Иначе
157       Обновляет BoneVelocity операцией += с (Acceleration * FixedTimeStep)
161     Объявляет — double const BoneVelocityMagnitude = BoneVelocity.Size();
162     Если (BoneVelocityMagnitude * FixedTimeStep > ErrorResetThresh)
164       Обновляет BoneVelocity операцией *= с (ErrorResetThresh / (BoneVelocityMagnitude * FixedTimeStep))
168     Объявляет — FVector const OldBoneLocation = BoneLocation;
169     Объявляет — FVector const DeltaMove = (BoneVelocity * FixedTimeStep);
170     Обновляет BoneLocation операцией += с DeltaMove
173     Вызывает CopyToVectorByFlags(BoneLocation, TargetPos, !bTranslateX, !bTranslateY, !bTranslateZ)
177     Если (bLimitDisplacement)
179       Объявляет — FVector CurrentDisp = BoneLocation - TargetPos;
181       Если (CurrentDisp.SizeSquared() > FMath::Square(MaxDisplacement))
183         Объявляет — FVector DispDir = CurrentDisp.GetSafeNormal();
184         Записывает в BoneLocation значение TargetPos + (MaxDisplacement * DispDir)
189     Записывает в BoneVelocity значение (BoneLocation - OldBoneLocation) / FixedTimeStep
191     Вызывает check(!BoneLocation.ContainsNaN())
192     Вызывает check(!BoneVelocity.ContainsNaN())
194     Обновляет RemainingTime операцией -= с FixedTimeStep
196   Записывает в LocalBoneTransform значение Output.AnimInstanceProxy->GetComponentTransform().InverseTransformPosition(BoneLocation)
198 Иначе
200   Записывает в BoneLocation значение Output.AnimInstanceProxy->GetComponentTransform().TransformPosition(LocalBoneTransform)
203 Объявляет — FTransform OutBoneTM = SpaceBase;
204 Вызывает OutBoneTM.SetLocation(LocalBoneTransform)
206 Объявляет — const bool bUseRotation = bRotateX || bRotateY || bRotateZ;
207 Если (bUseRotation)
209   Объявляет — FCompactPoseBoneIndex ParentBoneIndex = Output.Pose.GetPose().GetParentBoneIndex(SpringBoneIndex);
210   Объявляет — const FTransform& ParentSpaceBase = Output.Pose.GetComponentSpaceTransform(ParentBoneIndex);
212   Объявляет — FVector ParentToTarget = (TargetPos - ParentSpaceBase.GetLocation()).GetSafeNormal();
213   Объявляет — FVector ParentToCurrent = (BoneLocation - ParentSpaceBase.GetLocation()).GetSafeNormal();
215   Объявляет — FQuat AdditionalRotation = FQuat::FindBetweenNormals(ParentToTarget, ParentToCurrent);
218   Объявляет — FVector EularRot = AdditionalRotation.Euler();
219   Вызывает CopyToVectorByFlags(EularRot, FVector::ZeroVector, !bRotateX, !bRotateY, !bRotateZ)
221   Вызывает OutBoneTM.SetRotation(FQuat::MakeFromEuler(EularRot) * OutBoneTM.GetRotation())
225 Вызывает OutBoneTransforms.Add(FBoneTransform(SpringBoneIndex, OutBoneTM))
227 Вызывает TRACE_ANIM_NODE_VALUE(Output, TEXT("Remaining Time"), RemainingTime)
```

<a id="sym-1164846"></a>

## FAnimNode_SpringBone::IsValidToEvaluate

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_SpringBone.cpp, строка 231 · function

```
bool FAnimNode_SpringBone::IsValidToEvaluate(const USkeleton * Skeleton,const FBoneContainer & RequiredBones)
```

AST · строки 231–234

```
233 Возвращает (SpringBone.IsValidToEvaluate(RequiredBones))
```

<a id="sym-1164847"></a>

## FAnimNode_SpringBone::InitializeBoneReferences

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_SpringBone.cpp, строка 236 · function

```
void FAnimNode_SpringBone::InitializeBoneReferences(const FBoneContainer & RequiredBones)
```

AST с фрагментами · строки 236–240

```
238 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(InitializeBoneReferences)
239 Вызывает SpringBone.Initialize(RequiredBones)
```

<a id="sym-1164848"></a>

## FAnimNode_SpringBone::PreUpdate

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_SpringBone.cpp, строка 242 · function

```
void FAnimNode_SpringBone::PreUpdate(const UAnimInstance * InAnimInstance)
```

AST · строки 242–271

```
244 Если (const USkeletalMeshComponent* SkelComp = InAnimInstance->GetSkelMeshComponent())
246   Если (const UWorld* World = SkelComp->GetWorld())
248     Вызывает check(World->GetWorldSettings())
249     Записывает в TimeDilation значение World->GetWorldSettings()->GetEffectiveTimeDilation()
251     Если (bOverrideOwnerVelocity)
253       Записывает в OwnerVelocity значение OwnerVelocityOverride
255     Иначе
257       Объявляет — AActor* SkelOwner = SkelComp->GetOwner();
258       Если (SkelComp->GetAttachParent() != nullptr && (SkelOwner == nullptr))
260         Записывает в SkelOwner значение SkelComp->GetAttachParent()->GetOwner()
261         Записывает в OwnerVelocity значение SkelOwner->GetVelocity()
263       Иначе
265         Записывает в OwnerVelocity значение FVector::ZeroVector
```

<a id="sym-1164849"></a>

## FAnimNode_Trail::FAnimNode_Trail

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_Trail.cpp, строка 15 · function

```
FAnimNode_Trail::FAnimNode_Trail()
```

AST · строки 15–46

```
16 Инициализирует — : ChainLength(2) , ChainBoneAxis(EAxis::X) , bInvertChainBoneAxis(false) , bLimitStretch(false) , bLimitRotation(false) , bUsePlanarLimit(false) , bActorSpaceFakeVel(false) , bReorientParentToChild(true) , bHadValidStrength(false) #if WITH_EDITORONLY_DATA , bEnableDebug(false) , bShowBaseMotion(true) , bShowTrailLocation(false) , bShowLimit(true) , bEditorDebugEnabled(false) , DebugLifeTime(0.f) , TrailRelaxation_DEPRECATED(10.f) #endif// #if WITH_EDITORONLY_DATA , MaxDeltaTime(0.f) , RelaxationSpeedScale(1.f) , StretchLimit(0) , FakeVelocity(FVector::ZeroVector) #if WITH_EDITORONLY_DATA , TrailBoneRotationBlendAlpha_DEPRECATED(1.f) #endif // WITH_EDITORONLY_DATA , LastBoneRotationAnimAlphaBlend(0.f)
43 Объявляет — FRichCurve* TrailRelaxRichCurve = TrailRelaxationSpeed.GetRichCurve();
44 Вызывает TrailRelaxRichCurve->AddKey(0.f, 10.f)
45 Вызывает TrailRelaxRichCurve->AddKey(1.f, 5.f)
```

<a id="sym-1164850"></a>

## FAnimNode_Trail::UpdateInternal

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_Trail.cpp, строка 48 · function

```
void FAnimNode_Trail::UpdateInternal(const FAnimationUpdateContext & Context)
```

AST с фрагментами · строки 48–56

```
50 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(UpdateInternal)
51 Вызывает FAnimNode_SkeletalControlBase::UpdateInternal(Context)
53 Обновляет ThisTimstep операцией += с Context.GetDeltaTime()
55 Вызывает TRACE_ANIM_NODE_VALUE(Context, TEXT("Active Bone"), TrailBone.BoneName)
```

<a id="sym-1164851"></a>

## FAnimNode_Trail::GatherDebugData

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_Trail.cpp, строка 58 · function

```
void FAnimNode_Trail::GatherDebugData(FNodeDebugData & DebugData)
```

AST с фрагментами · строки 58–69

```
60 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(GatherDebugData)
61 Объявляет — FString DebugLine = DebugData.GetNodeName(this);
63 Обновляет DebugLine операцией += с "("
64 Вызывает AddDebugNodeData(DebugLine)
65 Обновляет DebugLine операцией += с FString::Printf(TEXT(" Active: %s)"), *TrailBone.BoneName.ToString())
66 Вызывает DebugData.AddDebugItem(DebugLine)
68 Вызывает ComponentPose.GatherDebugData(DebugData)
```

<a id="sym-1164852"></a>

## FAnimNode_Trail::EvaluateSkeletalControl_AnyThread

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_Trail.cpp, строка 72 · function

```
void FAnimNode_Trail::EvaluateSkeletalControl_AnyThread(FComponentSpacePoseContext & Output,TArray<FBoneTransform> & OutBoneTransforms)
```

AST с фрагментами · строки 72–377

```
74 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(EvaluateSkeletalControl_AnyThread)
75 Вызывает SCOPE_CYCLE_COUNTER(STAT_Trail_Eval)
77 Вызывает check(OutBoneTransforms.Num() == 0)
78 Объявляет — const float TimeStep = (MaxDeltaTime > 0.f)? FMath::Clamp(ThisTimstep, 0.f, MaxDeltaTime) : ThisTimstep;
79 Записывает в ThisTimstep значение 0.f
81 Если ( ChainBoneIndices.Num() <= 0 )
83   Завершает вызов без значения
86 Вызывает checkSlow (ChainBoneIndices.Num() == ChainLength)
87 Вызывает checkSlow (PerJointTrailData.Num() == ChainLength)
90 Объявляет — const FBoneContainer& BoneContainer = Output.Pose.GetPose().GetBoneContainer();
91 Объявляет — const FTransform& ComponentTransform = Output.AnimInstanceProxy->GetComponentTransform();
92 Объявляет — FTransform BaseTransform;
93 Если (BaseJoint.IsValidToEvaluate(BoneContainer))
95   Объявляет — FCompactPoseBoneIndex BasePoseIndex = BoneContainer.MakeCompactPoseIndex(FMeshPoseBoneIndex(BaseJoint.BoneIndex));
96   Объявляет — FTransform BaseBoneTransform = Output.Pose.GetComponentSpaceTransform(BasePoseIndex);
97   Записывает в BaseTransform значение BaseBoneTransform * ComponentTransform
99 Иначе
101   Записывает в BaseTransform значение ComponentTransform
104 Вызывает OutBoneTransforms.AddZeroed(ChainLength)
107 Вызывает checkSlow (TrailBone.IsValidToEvaluate(BoneContainer))
113 Объявляет — bool bHasValidStrength = (Alpha > 0.f);
114 Если (bHasValidStrength && !bHadValidStrength)
116   Цикл — for(int32 i=0; i<ChainBoneIndices.Num(); i++)
118     Если (BoneContainer.Contains(IntCastChecked<FBoneIndexType>(ChainBoneIndices[i])))
120       Объявляет — FCompactPoseBoneIndex ChildIndex = BoneContainer.MakeCompactPoseIndex(FMeshPoseBoneIndex(ChainBoneIndices[i]));
121       Объявляет — const FTransform& ChainTransform = Output.Pose.GetComponentSpaceTransform(ChildIndex);
122       Записывает в TrailBoneLocations[i] значение ChainTransform.GetTranslation()
124     Иначе
126       Записывает в TrailBoneLocations[i] значение FVector::ZeroVector
129   Записывает в OldBaseTransform значение BaseTransform
131 Записывает в bHadValidStrength значение bHasValidStrength
134 Объявляет — FTransform OldToNewTM = OldBaseTransform.GetRelativeTransform(BaseTransform);
137 Если (!FakeVelocity.IsZero())
139   Объявляет — FVector FakeMovement = -FakeVelocity * TimeStep;
141   Если (bActorSpaceFakeVel)
143     Объявляет — FTransform BoneToWorld(Output.AnimInstanceProxy->GetActorTransform());
144     Вызывает BoneToWorld.RemoveScaling()
145     Записывает в FakeMovement значение BoneToWorld.TransformVector(FakeMovement)
148   Записывает в FakeMovement значение BaseTransform.InverseTransformVector(FakeMovement)
150   Цикл — for(int32 i=1; i<TrailBoneLocations.Num(); i++)
152     Обновляет TrailBoneLocations[i] операцией += с FakeMovement
157 Объявляет — FCompactPoseBoneIndex RootIndex = BoneContainer.MakeCompactPoseIndex(FMeshPoseBoneIndex(ChainBoneIndices[0]));
158 Объявляет — const FTransform& ChainTransform = Output.Pose.GetComponentSpaceTransform(RootIndex);
159 Записывает в OutBoneTransforms[0] значение FBoneTransform(RootIndex, ChainTransform)
160 Записывает в TrailBoneLocations[0] значение ChainTransform.GetTranslation()
162 Объявляет — TArray<FTransform> DebugPlaneTransforms;
163 Ветка препроцессора — #if WITH_EDITORONLY_DATA
164   Если (bUsePlanarLimit)
166     Вызывает DebugPlaneTransforms.AddDefaulted(PlanarLimits.Num())
170 Вызывает checkSlow(RotationLimits.Num() == ChainLength)
171 Вызывает checkSlow(RotationOffsets.Num() == ChainLength)
174 Цикл — for (int32 i = 1; i < ChainBoneIndices.Num(); i++)
177   Объявляет — FCompactPoseBoneIndex ParentIndex = BoneContainer.MakeCompactPoseIndex(FMeshPoseBoneIndex(ChainBoneIndices[i - 1]));
178   Объявляет — FVector ParentPos = TrailBoneLocations[i - 1];
179   Объявляет — FVector ParentAnimPos = Output.Pose.GetComponentSpaceTransform(ParentIndex).GetTranslation();
182   Объявляет — FCompactPoseBoneIndex ChildIndex = BoneContainer.MakeCompactPoseIndex(FMeshPoseBoneIndex(ChainBoneIndices[i]));
183   Объявляет — FVector ChildPos = OldToNewTM.TransformPosition(TrailBoneLocations[i]);
184   Объявляет — FVector ChildAnimPos = Output.Pose.GetComponentSpaceTransform(ChildIndex).GetTranslation();
187   Объявляет — FVector TargetDelta = (ChildAnimPos - ParentAnimPos);
190   Объявляет — FVector ChildTarget = ParentPos + TargetDelta;
193   Объявляет — FVector Error = (ChildTarget - ChildPos);
195   Объявляет — const float SpeedScale = RelaxationSpeedScaleInputProcessor.ApplyTo(RelaxationSpeedScale, TimeStep);
196   Объявляет — const float Correction = FMath::Clamp<float>(TimeStep * SpeedScale * PerJointTrailData[i].TrailRelaxationSpeedPerSecond, 0.f, 1.f);
199   Записывает в TrailBoneLocations[i] значение ChildPos + (Error * Correction)
203   Если (bLimitStretch)
205     Объявляет — double RefPoseLength = TargetDelta.Size();
206     Объявляет — FVector CurrentDelta = TrailBoneLocations[i] - TrailBoneLocations[i - 1];
207     Объявляет — double CurrentLength = CurrentDelta.Size();
210     Если ((CurrentLength - RefPoseLength > StretchLimit) && CurrentLength > UE_DOUBLE_SMALL_NUMBER)
212       Объявляет — FVector CurrentDir = CurrentDelta / CurrentLength;
213       Записывает в TrailBoneLocations[i] значение TrailBoneLocations[i - 1] + (CurrentDir * (RefPoseLength + StretchLimit))
218   Если (bUsePlanarLimit)
220     Цикл — for (int32 Index = 0; Index<PlanarLimits.Num(); ++Index)
222       Объявляет — const FAnimPhysPlanarLimit& PlanarLimit = PlanarLimits[Index];
223       Объявляет — FTransform LimitPlaneTransform = PlanarLimit.PlaneTransform;
225       Если (PlanarLimit.DrivingBone.IsValidToEvaluate(BoneContainer))
227         Объявляет — FCompactPoseBoneIndex DrivingBoneIndex = PlanarLimit.DrivingBone.GetCompactPoseIndex(BoneContainer);
229         Объявляет — FTransform DrivingBoneTransform = Output.Pose.GetComponentSpaceTransform(DrivingBoneIndex);
230         Обновляет LimitPlaneTransform операцией *= с DrivingBoneTransform
233       Объявляет — FPlane LimitPlane(LimitPlaneTransform.GetLocation(), LimitPlaneTransform.GetUnitAxis(EAxis::Z));
234       Ветка препроцессора — #if WITH_EDITORONLY_DATA
235         Записывает в DebugPlaneTransforms[Index] значение LimitPlaneTransform
237       Объявляет — const double DistanceFromPlane = LimitPlane.PlaneDot(TrailBoneLocations[i]);
238       Если (DistanceFromPlane < 0.0)
240         Обновляет TrailBoneLocations[i] операцией -= с DistanceFromPlane*FVector(LimitPlane.X, LimitPlane.Y, LimitPlane.Z)
246   Записывает в OutBoneTransforms[i] значение FBoneTransform(ChildIndex, Output.Pose.GetComponentSpaceTransform(ChildIndex))
247   Вызывает OutBoneTransforms[i].Transform.SetTranslation(TrailBoneLocations[i])
250   Если (bReorientParentToChild)
252     Объявляет — FVector CurrentBoneDir = OutBoneTransforms[i - 1].Transform.TransformVector(GetAlignVector(ChainBoneAxis, bInvertChainBoneAxis));
253     Записывает в CurrentBoneDir значение CurrentBoneDir.GetSafeNormal(UE_DOUBLE_SMALL_NUMBER)
256     Объявляет — FVector DeltaTranslation = OutBoneTransforms[i].Transform.GetTranslation() - OutBoneTransforms[i - 1].Transform.GetTranslation();
257     Объявляет — FVector NewBoneDir = FVector(DeltaTranslation).GetSafeNormal(UE_DOUBLE_SMALL_NUMBER);
260     Объявляет — FQuat DeltaLookQuat = FQuat::FindBetweenNormals(CurrentBoneDir, NewBoneDir);
261     Объявляет — FQuat ParentRotation = OutBoneTransforms[i - 1].Transform.GetRotation();
262     Объявляет — FQuat NewRotation = DeltaLookQuat * ParentRotation;
263     Если (bLimitRotation)
267       Объявляет — FQuat GrandParentRotation = FQuat::Identity;
268       Если (i == 1)
270         Объявляет — const FCompactPoseBoneIndex GrandParentIndex = BoneContainer.GetParentBoneIndex(ParentIndex);
271         Если (GrandParentIndex != INDEX_NONE)
273           Записывает в GrandParentRotation значение Output.Pose.GetComponentSpaceTransform(GrandParentIndex).GetRotation()
276       Иначе
279         Записывает в GrandParentRotation значение OutBoneTransforms[i - 2].Transform.GetRotation()
283       Объявляет — FQuat NewLocalRotation = GrandParentRotation.Inverse() * NewRotation;
284       Объявляет — const FQuat& RefRotation = BoneContainer.GetRefPoseTransform(ParentIndex).GetRotation();
285       Объявляет — const FRotationLimit& RotationLimit = RotationLimits[i - 1];
287       Если (AnimationCore::ConstrainAngularRangeUsingEuler(NewLocalRotation, RefRotation, RotationLimit.LimitMin + RotationOffsets[i - 1], RotationLimit.LimitMax + RotationOffsets[i - 1]))
290         Записывает в NewRotation значение GrandParentRotation * NewLocalRotation
291         Объявляет — FVector NewTransltion = NewRotation.Vector() * DeltaTranslation.Size();
294         Объявляет — FVector AdjustedLocation = FMath::Lerp(DeltaTranslation, NewTransltion, Correction) + OutBoneTransforms[i - 1].Transform.GetTranslation();
295         Вызывает OutBoneTransforms[i].Transform.SetTranslation(AdjustedLocation)
297         Записывает в TrailBoneLocations[i] значение AdjustedLocation
302     Вызывает OutBoneTransforms[i - 1].Transform.SetRotation(NewRotation)
307 Объявляет — FQuat LeafRotation = FQuat::FastLerp(OutBoneTransforms[ChainLength - 2].Transform.GetRotation(), OutBoneTransforms[ChainLength - 1].Transform.GetRotation(), LastBoneRotationAnimAlphaBlend);
308 Вызывает LeafRotation.Normalize()
309 Вызывает OutBoneTransforms[ChainLength - 1].Transform.SetRotation(LeafRotation)
311 Ветка препроцессора — #if WITH_EDITORONLY_DATA
312   Если (bEnableDebug || bEditorDebugEnabled)
314     Если (bShowBaseMotion)
317       Объявляет — FVector PreviousLoc = OldBaseTransform.GetLocation();
318       Объявляет — FVector NewLoc = BaseTransform.GetLocation();
319       Вызывает Output.AnimInstanceProxy->AnimDrawDebugDirectionalArrow(PreviousLoc, NewLoc, 5.f, FColor::Red, false, DebugLifeTime)
322     Если (bShowTrailLocation)
324       Объявляет — const int32 TrailNum = TrailBoneLocations.Num();
325       Если (TrailDebugColors.Num() != TrailNum)
327         Вызывает TrailDebugColors.Reset()
328         Вызывает TrailDebugColors.AddUninitialized(TrailNum)
330         Цикл — for (int32 Index = 0; Index < TrailNum; ++Index)
332           Записывает в TrailDebugColors[Index] значение FColor::MakeRandomColor()
336       Цикл — for (int32 Index = 0; Index < TrailNum - 1; ++Index)
338         Объявляет — FVector PreviousLoc = ComponentTransform.TransformPosition(TrailBoneLocations[Index]);
339         Объявляет — FVector NewLoc = ComponentTransform.TransformPosition(TrailBoneLocations[Index + 1]);
340         Вызывает Output.AnimInstanceProxy->AnimDrawDebugLine(PreviousLoc, NewLoc, TrailDebugColors[Index], false, DebugLifeTime)
345     Если (bShowLimit)
347       Если (bUsePlanarLimit)
349         Объявляет — const int32 PlaneLimitNum = DebugPlaneTransforms.Num();
350         Если (PlaneDebugColors.Num() != PlaneLimitNum)
352           Вызывает PlaneDebugColors.Reset()
353           Вызывает PlaneDebugColors.AddUninitialized(PlaneLimitNum)
355           Цикл — for (int32 Index = 0; Index < PlaneLimitNum; ++Index)
357             Записывает в PlaneDebugColors[Index] значение FColor::MakeRandomColor()
362         Цикл — for (int32 Index = 0; Index < PlaneLimitNum; ++Index)
364           Объявляет — const FTransform& PlaneTransform = DebugPlaneTransforms[Index];
365           Объявляет — FTransform WorldPlaneTransform = PlaneTransform * ComponentTransform;
366           Вызывает Output.AnimInstanceProxy->AnimDrawDebugPlane(WorldPlaneTransform, 40.f, PlaneDebugColors[Index], false, DebugLifeTime, 0.5)
367           Вызывает Output.AnimInstanceProxy->AnimDrawDebugDirectionalArrow(WorldPlaneTransform.GetLocation(), WorldPlaneTransform.GetLocation() + WorldPlaneTransform.GetRotation().RotateVector(FVector(0, 0, 40)), 10.f, PlaneDebugColors[Index], false, DebugLifeTime, 0.5f)
376 Записывает в OldBaseTransform значение BaseTransform
```

<a id="sym-1164853"></a>

## FAnimNode_Trail::IsValidToEvaluate

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_Trail.cpp, строка 379 · function

```
bool FAnimNode_Trail::IsValidToEvaluate(const USkeleton * Skeleton,const FBoneContainer & RequiredBones)
```

AST · строки 379–400

```
382 Если (TrailBone.IsValidToEvaluate(RequiredBones))
384   Перебор — for (auto& ChainIndex : ChainBoneIndices)
386     Если (ChainIndex == INDEX_NONE)
390       Возвращает false
392     Иначе
392       Если (RequiredBones.Contains(IntCastChecked<FBoneIndexType>(ChainIndex)) == false)
394         Возвращает false
399 Возвращает (ChainBoneIndices.Num() > 0)
```

<a id="sym-1164854"></a>

## FAnimNode_Trail::InitializeBoneReferences

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_Trail.cpp, строка 402 · function

```
void FAnimNode_Trail::InitializeBoneReferences(const FBoneContainer & RequiredBones)
```

AST с фрагментами · строки 402–440

```
404 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(InitializeBoneReferences) TrailBone.Initialize(RequiredBones)
406 Вызывает BaseJoint.Initialize(RequiredBones)
409 Вызывает ChainBoneIndices.Reset()
410 Если (ChainLength > 1 && TrailBone.IsValidToEvaluate(RequiredBones))
412   Вызывает ChainBoneIndices.AddZeroed(ChainLength)
414   Объявляет — int32 WalkBoneIndex = TrailBone.BoneIndex;
415   Записывает в ChainBoneIndices[ChainLength - 1] значение WalkBoneIndex
417   Цикл — for(int32 i = 1; i < ChainLength; i++)
420     Объявляет — int32 TransformIndex = ChainLength - (i + 1);
423     Если (WalkBoneIndex == INDEX_NONE || WalkBoneIndex == 0)
425       Записывает в ChainBoneIndices[TransformIndex] значение INDEX_NONE
427     Иначе
430       Записывает в WalkBoneIndex значение RequiredBones.GetParentBoneIndex(WalkBoneIndex)
431       Записывает в ChainBoneIndices[TransformIndex] значение WalkBoneIndex
436 Перебор — for (FAnimPhysPlanarLimit& PlanarLimit : PlanarLimits)
438   Вызывает PlanarLimit.DrivingBone.Initialize(RequiredBones)
```

<a id="sym-1164855"></a>

## FAnimNode_Trail::GetAlignVector

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_Trail.cpp, строка 442 · function

```
FVector FAnimNode_Trail::GetAlignVector(EAxis::Type AxisOption,bool bInvert)
```

AST · строки 442–465

```
444 Объявляет — FVector AxisDir;
446 Если (AxisOption == EAxis::X)
448   Записывает в AxisDir значение FVector(1, 0, 0)
450 Иначе
450   Если (AxisOption == EAxis::Y)
452     Записывает в AxisDir значение FVector(0, 1, 0)
454   Иначе
456     Записывает в AxisDir значение FVector(0, 0, 1)
459 Если (bInvert)
461   Обновляет AxisDir операцией *= с -1.f
464 Возвращает AxisDir
```

<a id="sym-1164856"></a>

## FAnimNode_Trail::PostLoad

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_Trail.cpp, строка 467 · function

```
void FAnimNode_Trail::PostLoad()
```

AST · строки 467–482

```
469 Ветка препроцессора — #if WITH_EDITORONLY_DATA
470   Если (TrailRelaxation_DEPRECATED != 10.f)
472     Объявляет — FRichCurve* TrailRelaxRichCurve = TrailRelaxationSpeed.GetRichCurve();
473     Вызывает TrailRelaxRichCurve->Reset()
474     Вызывает TrailRelaxRichCurve->AddKey(0.f, TrailRelaxation_DEPRECATED)
475     Вызывает TrailRelaxRichCurve->AddKey(1.f, TrailRelaxation_DEPRECATED)
478     Записывает в TrailRelaxation_DEPRECATED значение 10.f
480   Вызывает EnsureChainSize()
```

<a id="sym-1164857"></a>

## FAnimNode_Trail::Initialize_AnyThread

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_Trail.cpp, строка 484 · function

```
void FAnimNode_Trail::Initialize_AnyThread(const FAnimationInitializeContext & Context)
```

AST с фрагментами · строки 484–507

```
486 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(Initialize_AnyThread)
487 Вызывает FAnimNode_SkeletalControlBase::Initialize_AnyThread(Context)
490 Вызывает PerJointTrailData.Reset()
491 Вызывает TrailBoneLocations.Reset()
492 Если (ChainLength > 1)
494   Вызывает PerJointTrailData.AddZeroed(ChainLength)
495   Вызывает TrailBoneLocations.AddZeroed(ChainLength)
497   Объявляет — float Interval = (ChainLength > 1)? (1.f/(ChainLength-1)) : 0.f;
498   Объявляет — const FRichCurve* TrailRelaxRichCurve = TrailRelaxationSpeed.GetRichCurveConst();
499   Вызывает check(TrailRelaxRichCurve)
500   Цикл — for(int32 Idx=0; Idx<ChainLength; ++Idx)
502     Записывает в PerJointTrailData[Idx].TrailRelaxationSpeedPerSecond значение TrailRelaxRichCurve->Eval(Interval * Idx)
506 Вызывает RelaxationSpeedScaleInputProcessor.Reinitialize()
```

<a id="sym-1164858"></a>

## FAnimNode_Trail::EnsureChainSize

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_Trail.cpp, строка 510 · function

```
void FAnimNode_Trail::EnsureChainSize()
```

AST · строки 510–526

```
512 Если (RotationLimits.Num() != ChainLength)
514   Объявляет — const int32 CurNum = RotationLimits.Num();
515   Если (CurNum >= ChainLength)
517     Вызывает RotationLimits.SetNum(ChainLength)
518     Вызывает RotationOffsets.SetNum(ChainLength)
520   Иначе
522     Вызывает RotationLimits.AddDefaulted(ChainLength - CurNum)
523     Вызывает RotationOffsets.AddZeroed(ChainLength - CurNum)
```

<a id="sym-1164859"></a>

## FAnimNode_TwistCorrectiveNode::FAnimNode_TwistCorrectiveNode

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_TwistCorrectiveNode.cpp, строка 14 · function

```
FAnimNode_TwistCorrectiveNode::FAnimNode_TwistCorrectiveNode()
```

AST · строки 14–19

```
15 Инициализирует — : RangeMax(90.0f) , RemappedMin(0.0f) , RemappedMax(1.0f)
18 Пустое тело функции.
```

<a id="sym-1164860"></a>

## FAnimNode_TwistCorrectiveNode::GatherDebugData

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_TwistCorrectiveNode.cpp, строка 21 · function

```
void FAnimNode_TwistCorrectiveNode::GatherDebugData(FNodeDebugData & DebugData)
```

AST с фрагментами · строки 21–25

```
23 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(GatherDebugData)
24 Вызывает ComponentPose.GatherDebugData(DebugData)
```

<a id="sym-1164861"></a>

## FAnimNode_TwistCorrectiveNode::GetReferenceAxis

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_TwistCorrectiveNode.cpp, строка 27 · function

```
FVector FAnimNode_TwistCorrectiveNode::GetReferenceAxis(FCSPose<FCompactPose> & MeshBases,const FReferenceBoneFrame & Reference) const
```

AST · строки 27–33

```
29 Объявляет — const FBoneContainer& BoneContainer = MeshBases.GetPose().GetBoneContainer();
30 Объявляет — const FTransform ReferencetBoneTransform = MeshBases.GetComponentSpaceTransform(Reference.Bone.GetCompactPoseIndex(BoneContainer));
32 Возвращает Reference.Axis.GetTransformedAxis(ReferencetBoneTransform)
```

<a id="sym-1164862"></a>

## FAnimNode_TwistCorrectiveNode::EvaluateComponentSpaceInternal

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_TwistCorrectiveNode.cpp, строка 35 · function

```
void FAnimNode_TwistCorrectiveNode::EvaluateComponentSpaceInternal(FComponentSpacePoseContext & Context)
```

AST с фрагментами · строки 35–54

```
37 Фрагмент с неоднозначным синтаксисом — DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(EvaluateComponentSpaceInternal) // Get the Local space transform and the ref pose transform to see how the transform for the source bone has changed const
39 Объявляет — FBoneContainer& BoneContainer = Context.Pose.GetPose().GetBoneContainer();
42 Объявляет — const FVector BaseDirVector = GetReferenceAxis(Context.Pose, BaseFrame);
43 Объявляет — const FVector TwistDirVector = GetReferenceAxis(Context.Pose, TwistFrame);
45 Объявляет — const FTransform ReferencetBoneTransform = Context.Pose.GetComponentSpaceTransform(BaseFrame.Bone.GetCompactPoseIndex(BoneContainer));
46 Объявляет — const float CurAngle = GetAngle(BaseDirVector, TwistDirVector, ReferencetBoneTransform);
50 Объявляет — const float FinalMappedValue = (FMath::Clamp(CurAngle, ReferenceAngle, RangeMaxInRadian) - ReferenceAngle) * (RemappedMax - RemappedMin) / (RangeMaxInRadian - ReferenceAngle);
53 Вызывает Context.Curve.Set(CurveName, FinalMappedValue*Alpha)
```

<a id="sym-1164863"></a>

## FAnimNode_TwistCorrectiveNode::IsValidToEvaluate

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_TwistCorrectiveNode.cpp, строка 56 · function

```
bool FAnimNode_TwistCorrectiveNode::IsValidToEvaluate(const USkeleton * Skeleton,const FBoneContainer & RequiredBones)
```

AST · строки 56–60

```
58 Возвращает BaseFrame.Bone.IsValidToEvaluate(RequiredBones) && BaseFrame.Axis.IsValid() && TwistFrame.Bone.IsValidToEvaluate(RequiredBones) && TwistFrame.Axis.IsValid()
```

<a id="sym-1164864"></a>

## FAnimNode_TwistCorrectiveNode::InitializeBoneReferences

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_TwistCorrectiveNode.cpp, строка 62 · function

```
void FAnimNode_TwistCorrectiveNode::InitializeBoneReferences(const FBoneContainer & RequiredBones)
```

AST с фрагментами · строки 62–72

```
64 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(InitializeBoneReferences) BaseFrame.Bone.Initialize(RequiredBones)
66 Вызывает TwistFrame.Bone.Initialize(RequiredBones)
68 Вызывает BaseFrame.Axis.Initialize()
69 Вызывает TwistFrame.Axis.Initialize()
71 Записывает в RangeMaxInRadian значение FMath::DegreesToRadians(RangeMax)
```

<a id="sym-1164865"></a>

## FAnimNode_TwistCorrectiveNode::Initialize_AnyThread

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_TwistCorrectiveNode.cpp, строка 74 · function

```
void FAnimNode_TwistCorrectiveNode::Initialize_AnyThread(const FAnimationInitializeContext & Context)
```

AST с фрагментами · строки 74–78

```
76 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(Initialize_AnyThread)
77 Вызывает FAnimNode_SkeletalControlBase::Initialize_AnyThread(Context)
```

<a id="sym-1164866"></a>

## FAnimNode_TwistCorrectiveNode::CacheBones_AnyThread

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_TwistCorrectiveNode.cpp, строка 80 · function

```
void FAnimNode_TwistCorrectiveNode::CacheBones_AnyThread(const FAnimationCacheBonesContext & Context)
```

AST с фрагментами · строки 80–98

```
82 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(CacheBones_AnyThread)
83 Вызывает FAnimNode_SkeletalControlBase::CacheBones_AnyThread(Context)
84 Объявляет — TArray<FTransform> SpaceBases;
86 Объявляет — const FTransform ComponentToWorld = Context.AnimInstanceProxy->GetSkelMeshComponent()->GetComponentToWorld();
87 Объявляет — const FBoneContainer& BoneContainer = Context.AnimInstanceProxy->GetRequiredBones();
88 Объявляет — const FTransform BaseFrameTransform = FAnimationRuntime::GetComponentSpaceRefPose(BaseFrame.Bone.GetCompactPoseIndex(BoneContainer), BoneContainer) * ComponentToWorld;
89 Объявляет — const FTransform TwistFrameTransform = FAnimationRuntime::GetComponentSpaceRefPose(TwistFrame.Bone.GetCompactPoseIndex(BoneContainer), BoneContainer) * ComponentToWorld;
92 Объявляет — const FVector BaseAxis = BaseFrame.Axis.GetTransformedAxis(BaseFrameTransform);
93 Объявляет — const FVector TwistAxis = TwistFrame.Axis.GetTransformedAxis(TwistFrameTransform);
95 Объявляет — FCSPose<FCompactPose> MeshRefPose;
97 Записывает в ReferenceAngle значение GetAngle(BaseAxis, TwistAxis, BaseFrameTransform)
```

<a id="sym-1164867"></a>

## FAnimNode_TwistCorrectiveNode::GetAngle

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_TwistCorrectiveNode.cpp, строка 100 · function

```
float FAnimNode_TwistCorrectiveNode::GetAngle(const FVector & Base,const FVector & Twist,const FTransform & ReferencetBoneTransform) const
```

AST · строки 100–127

```
106 Объявляет — FVector TwistPlaneNormal = TwistPlaneNormalAxis.GetTransformedAxis(ReferencetBoneTransform);
109 Объявляет — float BaseAngle = 0.0, TwistAngle = 0.0;
112 Объявляет — float BaseDotProduct = static_cast<float>(FVector::DotProduct(TwistPlaneNormal, Base));
113 Если (BaseDotProduct > 0.0)
116   Записывает в BaseAngle значение FMath::Asin(BaseDotProduct)
119 Объявляет — float TwistDotProduct = static_cast<float>(FVector::DotProduct(TwistPlaneNormal, Twist));
120 Если (TwistDotProduct > 0.0)
123   Записывает в TwistAngle значение FMath::Asin(TwistDotProduct)
126 Возвращает TwistAngle - BaseAngle
```

<a id="sym-1164868"></a>

## FAnimNode_TwistCorrectiveNode::Serialize

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_TwistCorrectiveNode.cpp, строка 129 · function

```
bool FAnimNode_TwistCorrectiveNode::Serialize(FArchive & Ar)
```

AST · строки 129–133

```
131 Вызывает Ar.UsingCustomVersion(FUE5MainStreamObjectVersion::GUID)
132 Возвращает false
```

<a id="sym-1164869"></a>

## FAnimNode_TwistCorrectiveNode::PostSerialize

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_TwistCorrectiveNode.cpp, строка 135 · function

```
void FAnimNode_TwistCorrectiveNode::PostSerialize(const FArchive & Ar)
```

AST · строки 135–143

```
137 Ветка препроцессора — #if WITH_EDITORONLY_DATA
138   Если (Ar.CustomVer(FUE5MainStreamObjectVersion::GUID) < FUE5MainStreamObjectVersion::AnimationRemoveSmartNames)
140     Записывает в CurveName значение Curve_DEPRECATED.Name
```

<a id="sym-1164870"></a>

## FAnimNode_TwoBoneIK::FAnimNode_TwoBoneIK

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_TwoBoneIK.cpp, строка 24 · function

```
FAnimNode_TwoBoneIK::FAnimNode_TwoBoneIK()
```

AST · строки 24–42

```
25 Инициализирует — : StartStretchRatio(1.f) , MaxStretchScale(1.2f) #if WITH_EDITORONLY_DATA , StretchLimits_DEPRECATED(FVector2D::ZeroVector) , bNoTwist_DEPRECATED(false) #endif , EffectorLocation(FVector::ZeroVector) , CachedUpperLimbIndex(INDEX_NONE) , JointTargetLocation(FVector::ZeroVector) , CachedLowerLimbIndex(INDEX_NONE) , EffectorLocationSpace(BCS_ComponentSpace) , JointTargetLocationSpace(BCS_ComponentSpace) , bAllowStretching(false) , bTakeRotationFromEffectorSpace(false) , bMaintainEffectorRelRot(false) , bAllowTwist(true)
41 Пустое тело функции.
```

<a id="sym-1164871"></a>

## FAnimNode_TwoBoneIK::GatherDebugData

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_TwoBoneIK.cpp, строка 44 · function

```
void FAnimNode_TwoBoneIK::GatherDebugData(FNodeDebugData & DebugData)
```

AST с фрагментами · строки 44–55

```
46 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(GatherDebugData)
47 Объявляет — FString DebugLine = DebugData.GetNodeName(this);
49 Обновляет DebugLine операцией += с "("
50 Вызывает AddDebugNodeData(DebugLine)
51 Обновляет DebugLine операцией += с FString::Printf(TEXT(" IKBone: %s)"), *IKBone.BoneName.ToString())
52 Вызывает DebugData.AddDebugItem(DebugLine)
54 Вызывает ComponentPose.GatherDebugData(DebugData)
```

<a id="sym-1164872"></a>

## FAnimNode_TwoBoneIK::GetTargetTransform

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_TwoBoneIK.cpp, строка 57 · function

```
FTransform FAnimNode_TwoBoneIK::GetTargetTransform(const FTransform & InComponentTransform,FCSPose<FCompactPose> & MeshBases,FBoneSocketTarget & InTarget,EBoneControlSpace Space,const FVector & InOffset)
```

AST · строки 57–73

```
59 Объявляет — FTransform OutTransform;
60 Если (Space == BCS_BoneSpace)
62   Записывает в OutTransform значение InTarget.GetTargetTransform(InOffset, MeshBases, InComponentTransform)
64 Иначе
68   Вызывает OutTransform.SetLocation(InOffset)
69   Вызывает FAnimationRuntime::ConvertBoneSpaceTransformToCS(InComponentTransform, MeshBases, OutTransform, InTarget.GetCompactPoseBoneIndex(), Space)
72 Возвращает OutTransform
```

<a id="sym-1164873"></a>

## FAnimNode_TwoBoneIK::EvaluateSkeletalControl_AnyThread

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_TwoBoneIK.cpp, строка 75 · function

```
void FAnimNode_TwoBoneIK::EvaluateSkeletalControl_AnyThread(FComponentSpacePoseContext & Output,TArray<FBoneTransform> & OutBoneTransforms)
```

AST с фрагментами · строки 75–197

```
77 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(EvaluateSkeletalControl_AnyThread)
78 Вызывает SCOPE_CYCLE_COUNTER(STAT_TwoBoneIK_Eval)
80 Вызывает check(OutBoneTransforms.Num() == 0)
82 Объявляет — const FBoneContainer& BoneContainer = Output.Pose.GetPose().GetBoneContainer();
85 Объявляет — bool bInvalidLimb = false;
87 Объявляет — FCompactPoseBoneIndex IKBoneCompactPoseIndex = IKBone.GetCompactPoseIndex(BoneContainer);
89 Объявляет — const bool bInBoneSpace = (EffectorLocationSpace == BCS_ParentBoneSpace) || (EffectorLocationSpace == BCS_BoneSpace);
94 Объявляет — const FTransform EndBoneLocalTransform = Output.Pose.GetLocalSpaceTransform(IKBoneCompactPoseIndex);
95 Объявляет — const FTransform LowerLimbLocalTransform = Output.Pose.GetLocalSpaceTransform(CachedLowerLimbIndex);
96 Объявляет — const FTransform UpperLimbLocalTransform = Output.Pose.GetLocalSpaceTransform(CachedUpperLimbIndex);
99 Объявляет — FTransform LowerLimbCSTransform = Output.Pose.GetComponentSpaceTransform(CachedLowerLimbIndex);
100 Объявляет — FTransform UpperLimbCSTransform = Output.Pose.GetComponentSpaceTransform(CachedUpperLimbIndex);
101 Объявляет — FTransform EndBoneCSTransform = Output.Pose.GetComponentSpaceTransform(IKBoneCompactPoseIndex);
105 Объявляет — const FVector RootPos = UpperLimbCSTransform.GetTranslation();
106 Объявляет — const FVector InitialJointPos = LowerLimbCSTransform.GetTranslation();
107 Объявляет — const FVector InitialEndPos = EndBoneCSTransform.GetTranslation();
110 Объявляет — FTransform EffectorTransform = GetTargetTransform(Output.AnimInstanceProxy->GetComponentTransform(), Output.Pose, EffectorTarget, EffectorLocationSpace, EffectorLocation);
113 Объявляет — FTransform JointTargetTransform = GetTargetTransform(Output.AnimInstanceProxy->GetComponentTransform(), Output.Pose, JointTarget, JointTargetLocationSpace, JointTargetLocation);
115 Объявляет — FVector JointTargetPos = JointTargetTransform.GetTranslation();
118 Объявляет — FVector DesiredPos = EffectorTransform.GetTranslation();
121 Вызывает UpperLimbCSTransform.SetLocation(RootPos)
122 Вызывает LowerLimbCSTransform.SetLocation(InitialJointPos)
123 Вызывает EndBoneCSTransform.SetLocation(InitialEndPos)
125 Вызывает AnimationCore::SolveTwoBoneIK(UpperLimbCSTransform, LowerLimbCSTransform, EndBoneCSTransform, JointTargetPos, DesiredPos, bAllowStretching, StartStretchRatio, MaxStretchScale)
127 Ветка препроцессора — #if WITH_EDITOR
128   Записывает в CachedJointTargetPos значение JointTargetPos
129   Записывает в CachedJoints[0] значение UpperLimbCSTransform.GetLocation()
130   Записывает в CachedJoints[1] значение LowerLimbCSTransform.GetLocation()
131   Записывает в CachedJoints[2] значение EndBoneCSTransform.GetLocation()
135 Если (!bAllowTwist)
137   Объявляет — auto RemoveTwist = [this](const FTransform& InParentTransform, FTransform& InOutTransform, const FTransform& OriginalLocalTransform, const FVector& InAlignVector) { FTransform LocalTransform = InOutTransform.GetRelativeTransform(InParentTransform); FQuat LocalRotation = LocalTransform.GetRotation(); FQuat NewTwist, NewSwing; LocalRotation.ToSwingTwist(InAlignVector, NewSwing, NewTwist); NewSwing.Normalize(); // get new twist from old local LocalRotation = OriginalLocalTransform.GetRotation(); FQuat OldTwist, OldSwing; LocalRotation.ToSwingTwist(InAlignVector, OldSwing, OldTwist); OldTwist.Normalize(); InOutTransform.SetRotation(InParentTransform.GetRotation() * NewSwing * OldTwist); InOutTransform.NormalizeRotation(); };
155   Объявляет — const FCompactPoseBoneIndex UpperLimbParentIndex = BoneContainer.GetParentBoneIndex(CachedUpperLimbIndex);
156   Объявляет — FVector AlignDir = TwistAxis.GetTransformedAxis(FTransform::Identity);
157   Если (UpperLimbParentIndex != INDEX_NONE)
159     Объявляет — FTransform UpperLimbParentTransform = Output.Pose.GetComponentSpaceTransform(UpperLimbParentIndex);
160     Вызывает RemoveTwist(UpperLimbParentTransform, UpperLimbCSTransform, UpperLimbLocalTransform, AlignDir)
163   Вызывает RemoveTwist(UpperLimbCSTransform, LowerLimbCSTransform, LowerLimbLocalTransform, AlignDir)
169 Вызывает OutBoneTransforms.Add( FBoneTransform(CachedUpperLimbIndex, UpperLimbCSTransform) )
175 Вызывает OutBoneTransforms.Add( FBoneTransform(CachedLowerLimbIndex, LowerLimbCSTransform) )
181 Если (bInBoneSpace && bTakeRotationFromEffectorSpace)
183   Вызывает EndBoneCSTransform.SetRotation(EffectorTransform.GetRotation())
185 Иначе
185   Если (bMaintainEffectorRelRot)
187     Записывает в EndBoneCSTransform значение EndBoneLocalTransform * LowerLimbCSTransform
190 Вызывает OutBoneTransforms.Add(FBoneTransform(IKBoneCompactPoseIndex, EndBoneCSTransform))
194 Вызывает check(OutBoneTransforms.Num() == 3)
196 Вызывает TRACE_ANIM_NODE_VALUE(Output, TEXT("IK Bone"), IKBone.BoneName)
```

<a id="sym-1164874"></a>

## FAnimNode_TwoBoneIK::EvaluateSkeletalControl_AnyThread::__anone48c90230102

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_TwoBoneIK.cpp, строка 138 · function

```
FAnimNode_TwoBoneIK::EvaluateSkeletalControl_AnyThread::__anone48c90230102(const FTransform& InParentTransform, FTransform& InOutTransform, const FTransform& OriginalLocalTransform, const FVector& InAlignVector)
```

Лямбда AST · строки 138–153

```
137 Захват лямбды — [this]
139 Объявляет — FTransform LocalTransform = InOutTransform.GetRelativeTransform(InParentTransform);
140 Объявляет — FQuat LocalRotation = LocalTransform.GetRotation();
141 Объявляет — FQuat NewTwist, NewSwing;
142 Вызывает LocalRotation.ToSwingTwist(InAlignVector, NewSwing, NewTwist)
143 Вызывает NewSwing.Normalize()
146 Записывает в LocalRotation значение OriginalLocalTransform.GetRotation()
147 Объявляет — FQuat OldTwist, OldSwing;
148 Вызывает LocalRotation.ToSwingTwist(InAlignVector, OldSwing, OldTwist)
149 Вызывает OldTwist.Normalize()
151 Вызывает InOutTransform.SetRotation(InParentTransform.GetRotation() * NewSwing * OldTwist)
152 Вызывает InOutTransform.NormalizeRotation()
```

<a id="sym-1164875"></a>

## FAnimNode_TwoBoneIK::IsValidToEvaluate

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_TwoBoneIK.cpp, строка 199 · function

```
bool FAnimNode_TwoBoneIK::IsValidToEvaluate(const USkeleton * Skeleton,const FBoneContainer & RequiredBones)
```

AST · строки 199–229

```
201 Если (!IKBone.IsValidToEvaluate(RequiredBones))
203   Возвращает false
206 Если (CachedUpperLimbIndex == INDEX_NONE || CachedLowerLimbIndex == INDEX_NONE)
208   Возвращает false
212 Если (EffectorLocationSpace == BCS_ParentBoneSpace || EffectorLocationSpace == BCS_BoneSpace)
214   Если (!EffectorTarget.IsValidToEvaluate(RequiredBones))
216     Возвращает false
220 Если (JointTargetLocationSpace == BCS_ParentBoneSpace || JointTargetLocationSpace == BCS_BoneSpace)
222   Если (!JointTarget.IsValidToEvaluate(RequiredBones))
224     Возвращает false
228 Возвращает true
```

<a id="sym-1164876"></a>

## FAnimNode_TwoBoneIK::InitializeBoneReferences

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_TwoBoneIK.cpp, строка 231 · function

```
void FAnimNode_TwoBoneIK::InitializeBoneReferences(const FBoneContainer & RequiredBones)
```

AST с фрагментами · строки 231–251

```
233 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(InitializeBoneReferences) IKBone.Initialize(RequiredBones)
236 Вызывает EffectorTarget.InitializeBoneReferences(RequiredBones)
237 Вызывает JointTarget.InitializeBoneReferences(RequiredBones)
239 Объявляет — FCompactPoseBoneIndex IKBoneCompactPoseIndex = IKBone.GetCompactPoseIndex(RequiredBones);
240 Записывает в CachedLowerLimbIndex значение FCompactPoseBoneIndex(INDEX_NONE)
241 Записывает в CachedUpperLimbIndex значение FCompactPoseBoneIndex(INDEX_NONE)
242 Если (IKBoneCompactPoseIndex != INDEX_NONE)
244   Записывает в CachedLowerLimbIndex значение RequiredBones.GetParentBoneIndex(IKBoneCompactPoseIndex)
245   Если (CachedLowerLimbIndex != INDEX_NONE)
247     Записывает в CachedUpperLimbIndex значение RequiredBones.GetParentBoneIndex(CachedLowerLimbIndex)
```

<a id="sym-1164877"></a>

## FAnimNode_TwoBoneIK::Initialize_AnyThread

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_TwoBoneIK.cpp, строка 253 · function

```
void FAnimNode_TwoBoneIK::Initialize_AnyThread(const FAnimationInitializeContext & Context)
```

AST с фрагментами · строки 253–259

```
255 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(Initialize_AnyThread)
256 Вызывает Super::Initialize_AnyThread(Context)
257 Вызывает EffectorTarget.Initialize(Context.AnimInstanceProxy)
258 Вызывает JointTarget.Initialize(Context.AnimInstanceProxy)
```

<a id="sym-1164878"></a>

## FAnimNode_TwoBoneIK::ConditionalDebugDraw

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/AnimNode_TwoBoneIK.cpp, строка 265 · function

```
void FAnimNode_TwoBoneIK::ConditionalDebugDraw(FPrimitiveDrawInterface * PDI,USkeletalMeshComponent * MeshComp) const
```

AST · строки 265–278

```
267 Объявляет — FTransform LocalToWorld = MeshComp->GetComponentToWorld();
268 Объявляет — FVector WorldPosition[3];
269 Записывает в WorldPosition[0] значение LocalToWorld.TransformPosition(CachedJoints[0])
270 Записывает в WorldPosition[1] значение LocalToWorld.TransformPosition(CachedJoints[1])
271 Записывает в WorldPosition[2] значение LocalToWorld.TransformPosition(CachedJoints[2])
272 Объявляет — const FVector JointTargetInWorld = LocalToWorld.TransformPosition(CachedJointTargetPos);
274 Вызывает DrawTriangle(PDI, WorldPosition[0], WorldPosition[1], WorldPosition[2], GEngine->DebugEditorMaterial->GetRenderProxy(), SDPG_World)
275 Вызывает PDI->DrawLine(WorldPosition[0], JointTargetInWorld, FLinearColor::Red, SDPG_Foreground)
276 Вызывает PDI->DrawLine(WorldPosition[1], JointTargetInWorld, FLinearColor::Red, SDPG_Foreground)
277 Вызывает PDI->DrawLine(WorldPosition[2], JointTargetInWorld, FLinearColor::Red, SDPG_Foreground)
```

<a id="sym-1164879"></a>

## FIKFootPelvisPullDownSolver::Solve

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/BoneControllerSolvers.cpp, строка 7 · function

```
FTransform FIKFootPelvisPullDownSolver::Solve(FTransform PelvisTransform,TArrayView<const float> FKFootDistancesToPelvis,TArrayView<const FVector> IKFootLocations,float DeltaTime)
```

AST · строки 7–63

```
9 Объявляет — const FVector InitialPelvisLocation = PelvisTransform.GetLocation();
11 Объявляет — const int32 IKFootLocationsCount = IKFootLocations.Num();
12 Объявляет — const int32 FKFootDistancesCount = FKFootDistancesToPelvis.Num();
13 Вызывает check(IKFootLocationsCount > 0)
14 Вызывает check(FKFootDistancesCount > 0)
15 Вызывает check(FKFootDistancesCount == IKFootLocationsCount)
17 Объявляет — FVector AdjustedPelvisLocation = InitialPelvisLocation;
18 Объявляет — FVector DeltaAdjustment = FVector::ZeroVector;
20 Объявляет — const double PerFootWeight = 1.0 / static_cast<double>(IKFootLocationsCount);
21 Объявляет — const double AdjustmentDistMaxSquared = FMath::Pow(PelvisAdjustmentMaxDistance, 2.0);
24 Цикл — for (int32 Iter = 0; Iter < PelvisAdjustmentMaxIter; ++Iter)
26   Объявляет — const FVector PreAdjustmentLocation = AdjustedPelvisLocation;
27   Записывает в AdjustedPelvisLocation значение FVector::ZeroVector
30   Цикл — for (int32 Index = 0; Index < IKFootLocationsCount; ++Index)
32     Объявляет — const FVector IdealLocation = IKFootLocations[Index] + (PreAdjustmentLocation - IKFootLocations[Index]).GetSafeNormal() * FKFootDistancesToPelvis[Index];
33     Обновляет AdjustedPelvisLocation операцией += с (IdealLocation * PerFootWeight)
36   Объявляет — const FVector PrevDeltaAdjustment = DeltaAdjustment;
37   Записывает в DeltaAdjustment значение AdjustedPelvisLocation - InitialPelvisLocation
38   Объявляет — const double DeltaAdjustmentDist = FVector::Dist(PrevDeltaAdjustment, DeltaAdjustment);
41   Если (DeltaAdjustmentDist <= PelvisAdjustmentErrorTolerance)
43     Выходит из ближайшего цикла или switch — break;
49 Вызывает PelvisAdjustmentInterp.Update(DeltaAdjustment, DeltaTime)
52 Записывает в AdjustedPelvisLocation значение InitialPelvisLocation + FMath::Lerp(FVector::ZeroVector, PelvisAdjustmentInterp.GetPosition(), PelvisAdjustmentInterpAlpha)
55 Если (FVector::DistSquared(AdjustedPelvisLocation, InitialPelvisLocation) >= AdjustmentDistMaxSquared)
57   Записывает в DeltaAdjustment значение AdjustedPelvisLocation - InitialPelvisLocation
58   Записывает в AdjustedPelvisLocation значение InitialPelvisLocation + DeltaAdjustment.GetSafeNormal() * PelvisAdjustmentMaxDistance
61 Вызывает PelvisTransform.SetLocation(AdjustedPelvisLocation)
62 Возвращает PelvisTransform
```

<a id="sym-1164880"></a>

## FWarpingVectorValue::AsComponentSpaceDirection

Source/Runtime/AnimGraphRuntime/Private/BoneControllers/BoneControllerTypes.cpp, строка 8 · function

```
FVector FWarpingVectorValue::AsComponentSpaceDirection(const FAnimInstanceProxy * AnimInstanceProxy,const FTransform & IKFootRootTransform) const
```

AST · строки 8–31

```
10 Выбор ветви — switch (Mode)
12   Ветка EWarpingVectorMode::ComponentSpaceVector
13     Возвращает Value.GetSafeNormal()
14   Ветка EWarpingVectorMode::ActorSpaceVector
16     Объявляет — const FVector WorldSpaceDirection = AnimInstanceProxy->GetActorTransform().TransformVectorNoScale(Value);
17     Объявляет — const FVector ComponentSpaceDirection = AnimInstanceProxy->GetComponentTransform().InverseTransformVectorNoScale(WorldSpaceDirection);
18     Возвращает ComponentSpaceDirection.GetSafeNormal()
20   Ветка EWarpingVectorMode::WorldSpaceVector
21     Возвращает AnimInstanceProxy->GetComponentTransform().InverseTransformVectorNoScale(Value).GetSafeNormal()
22   Ветка EWarpingVectorMode::IKFootRootLocalSpaceVector
23     Возвращает IKFootRootTransform.TransformVectorNoScale(Value.GetSafeNormal())
25 Ветка препроцессора — #if WITH_EDITORONLY_DATA
26   Объявляет — const UEnum* TypeEnum = FindObject<UEnum>(nullptr, TEXT("/Script/AnimGraphRuntime.EWarpingVectorMode"));
27   Вызывает check(!!TypeEnum)
28   Вызывает ensureMsgf(false, TEXT("AsComponentSpaceDirection specified an unhandled EWarpingVectorMode: %s"), *(TypeEnum->GetNameStringByIndex(static_cast<int32>(Mode))))
30 Возвращает Value
```

<a id="sym-1164881"></a>

## CommonAnimationLibrary::ScalarEasing

Source/Runtime/AnimGraphRuntime/Private/CommonAnimationLibrary.cpp, строка 10 · function

```
float CommonAnimationLibrary::ScalarEasing(float Value,const FRuntimeFloatCurve & CustomCurve,EEasingFuncType EasingType,bool bFlip,float Weight)
```

AST · строки 10–108

```
12 Объявляет — const float Original = Value;
13 Объявляет — float Result = Value;
15 Если (bFlip)
17   Записывает в Value значение 1.f - Value
20 Выбор ветви — switch(EasingType)
22   Ветка EEasingFuncType::Linear
24     Записывает в Result значение FMath::Clamp<float>(Value, 0.f, 1.f)
25     Выходит из ближайшего цикла или switch — break;
27   Ветка EEasingFuncType::Sinusoidal
29     Записывает в Result значение FMath::Clamp<float>((FMath::Sin(Value * UE_PI - UE_HALF_PI) + 1.f) / 2.f, 0.f, 1.f)
30     Выходит из ближайшего цикла или switch — break;
32   Ветка EEasingFuncType::Cubic
34     Записывает в Result значение FMath::Clamp<float>(FMath::CubicInterp<float>(0.f, 0.f, 1.f, 0.f, Value), 0.f, 1.f)
35     Выходит из ближайшего цикла или switch — break;
37   Ветка EEasingFuncType::QuadraticInOut
39     Записывает в Result значение FMath::Clamp<float>(FMath::InterpEaseInOut<float>(0.f, 1.f, Value, 2), 0.f, 1.f)
40     Выходит из ближайшего цикла или switch — break;
42   Ветка EEasingFuncType::CubicInOut
44     Записывает в Result значение FMath::Clamp<float>(FMath::InterpEaseInOut<float>(0.f, 1.f, Value, 3), 0.f, 1.f)
45     Выходит из ближайшего цикла или switch — break;
47   Ветка EEasingFuncType::HermiteCubic
49     Записывает в Result значение FMath::Clamp<float>(FMath::SmoothStep(0.0f, 1.0f, Value), 0.0f, 1.0f)
50     Выходит из ближайшего цикла или switch — break;
52   Ветка EEasingFuncType::QuarticInOut
54     Записывает в Result значение FMath::Clamp<float>(FMath::InterpEaseInOut<float>(0.f, 1.f, Value, 4), 0.f, 1.f)
55     Выходит из ближайшего цикла или switch — break;
57   Ветка EEasingFuncType::QuinticInOut
59     Записывает в Result значение FMath::Clamp<float>(FMath::InterpEaseInOut<float>(0.f, 1.f, Value, 5), 0.f, 1.f)
60     Выходит из ближайшего цикла или switch — break;
62   Ветка EEasingFuncType::CircularIn
64     Записывает в Result значение FMath::Clamp<float>(FMath::InterpCircularIn<float>(0.0f, 1.0f, Value), 0.0f, 1.0f)
65     Выходит из ближайшего цикла или switch — break;
67   Ветка EEasingFuncType::CircularOut
69     Записывает в Result значение FMath::Clamp<float>(FMath::InterpCircularOut<float>(0.0f, 1.0f, Value), 0.0f, 1.0f)
70     Выходит из ближайшего цикла или switch — break;
72   Ветка EEasingFuncType::CircularInOut
74     Записывает в Result значение FMath::Clamp<float>(FMath::InterpCircularInOut<float>(0.0f, 1.0f, Value), 0.0f, 1.0f)
75     Выходит из ближайшего цикла или switch — break;
77   Ветка EEasingFuncType::ExpIn
79     Записывает в Result значение FMath::Clamp<float>(FMath::InterpExpoIn<float>(0.0f, 1.0f, Value), 0.0f, 1.0f)
80     Выходит из ближайшего цикла или switch — break;
82   Ветка EEasingFuncType::ExpOut
84     Записывает в Result значение FMath::Clamp<float>(FMath::InterpExpoOut<float>(0.0f, 1.0f, Value), 0.0f, 1.0f)
85     Выходит из ближайшего цикла или switch — break;
87   Ветка EEasingFuncType::ExpInOut
89     Записывает в Result значение FMath::Clamp<float>(FMath::InterpExpoInOut<float>(0.0f, 1.0f, Value), 0.0f, 1.0f)
90     Выходит из ближайшего цикла или switch — break;
92   Ветка EEasingFuncType::CustomCurve
94     Если (CustomCurve.GetRichCurveConst() != nullptr)
96       Записывает в Result значение CustomCurve.GetRichCurveConst()->Eval(Value, Value)
98     Выходит из ближайшего цикла или switch — break;
102 Если (bFlip)
104   Записывает в Result значение 1.f - Result
107 Возвращает FMath::Lerp<float>(Original, Result, Weight)
```

<a id="sym-1164882"></a>

## CommonAnimationLibrary::RetargetSingleLocation

Source/Runtime/AnimGraphRuntime/Private/CommonAnimationLibrary.cpp, строка 110 · function

```
FVector CommonAnimationLibrary::RetargetSingleLocation(FVector Location,const FTransform & Source,const FTransform & Target,const FRuntimeFloatCurve & CustomCurve,EEasingFuncType EasingType,bool bFlipEasing,float EasingWeight,FVector Axis,float SourceMinimum,float SourceMaximum,float TargetMinimum,float TargetMaximum)
```

AST · строки 110–156

```
125 Объявляет — const float SourceDelta = SourceMaximum - SourceMinimum;
126 Объявляет — const float TargetDelta = TargetMaximum - TargetMinimum;
127 Если (FMath::IsNearlyEqual(SourceDelta, 0.f) || FMath::IsNearlyEqual(TargetDelta, 0.f))
129   Возвращает Location
132 Объявляет — const float AxisLengthSquared =static_cast<float>(Axis.SizeSquared());
133 Если (FMath::IsNearlyEqual(AxisLengthSquared, 0.f))
135   Записывает в Axis значение FVector(1.f, 0.f, 0.f)
137 Иначе
137   Если (!FMath::IsNearlyEqual(AxisLengthSquared, 1.f))
140     Записывает в Axis значение Axis * (1.f / sqrt(AxisLengthSquared))
143 Записывает в Location значение Source.InverseTransformPosition(Location)
145 Объявляет — const float Delta = static_cast<float>(FVector::DotProduct(Location, Axis));
146 Объявляет — float OutBias = (Delta - SourceMinimum) / SourceDelta;
147 Если (EasingType != EEasingFuncType::Linear)
149   Записывает в OutBias значение ScalarEasing(OutBias, CustomCurve, EasingType, bFlipEasing, EasingWeight)
151 Объявляет — const float TargetBias = FMath::Lerp<float>(TargetMinimum, TargetMaximum, OutBias);
153 Записывает в Location значение Location + Axis * (TargetBias - Delta)
155 Возвращает Target.TransformPosition(Location)
```

<a id="sym-1164883"></a>

## CommonAnimationLibrary::RetargetSingleRotation

Source/Runtime/AnimGraphRuntime/Private/CommonAnimationLibrary.cpp, строка 158 · function

```
FQuat CommonAnimationLibrary::RetargetSingleRotation(const FQuat & RotationIn,const FTransform & Source,const FTransform & Target,const FRuntimeFloatCurve & CustomCurve,EEasingFuncType EasingType,bool bFlipEasing,float EasingWeight,ERotationComponent RotationComponent,FVector TwistAxis,bool bUseAbsoluteAngle,float SourceMinimum,float SourceMaximum,float TargetMinimum,float TargetMaximum)
```

AST · строки 158–299

```
175 Объявляет — FQuat Rotation = RotationIn;
177 Объявляет — const float SourceDelta = SourceMaximum - SourceMinimum;
178 Объявляет — const float TargetDelta = TargetMaximum - TargetMinimum;
179 Если (FMath::IsNearlyEqual(SourceDelta, 0.f) || FMath::IsNearlyEqual(TargetDelta, 0.f))
181   Возвращает Rotation
184 Записывает в Rotation значение Source.InverseTransformRotation(Rotation)
186 Объявляет — float Angle = 0.f;
187 Объявляет — FQuat Swing, Twist;
188 Объявляет — FVector Euler;
190 Выбор ветви — switch (RotationComponent)
192   Ветка ERotationComponent::EulerX
194     Записывает в Euler значение Rotation.Euler()
195     Записывает в Angle значение static_cast<float>(Euler.X)
196     Выходит из ближайшего цикла или switch — break;
198   Ветка ERotationComponent::EulerY
200     Записывает в Euler значение Rotation.Euler()
201     Записывает в Angle значение static_cast<float>(Euler.Y)
202     Выходит из ближайшего цикла или switch — break;
204   Ветка ERotationComponent::EulerZ
206     Записывает в Euler значение Rotation.Euler()
207     Записывает в Angle значение static_cast<float>(Euler.Z)
208     Выходит из ближайшего цикла или switch — break;
210   Ветка ERotationComponent::QuaternionAngle
212     Записывает в Angle значение static_cast<float>(FMath::RadiansToDegrees(Rotation.GetAngle()))
213     Выходит из ближайшего цикла или switch — break;
215   Ветка ERotationComponent::SwingAngle
216   Ветка ERotationComponent::TwistAngle
218     Объявляет — const float AxisLengthSquared = static_cast<float>(TwistAxis.SizeSquared());
219     Если (FMath::IsNearlyEqual(AxisLengthSquared, 0.f))
221       Записывает в TwistAxis значение FVector(1.f, 0.f, 0.f)
223     Иначе
225       Вызывает TwistAxis.Normalize()
228     Вызывает Rotation.ToSwingTwist(TwistAxis, Swing, Twist)
229     Если (RotationComponent == ERotationComponent::SwingAngle)
231       Записывает в Angle значение FMath::RadiansToDegrees(static_cast<float>(Swing.GetAngle()))
233     Иначе
235       Записывает в Angle значение FMath::RadiansToDegrees(static_cast<float>(Twist.GetAngle()))
237     Выходит из ближайшего цикла или switch — break;
241 Объявляет — const float AngleSign = Angle < 0.f ? -1.f : 1.f;
242 Если (bUseAbsoluteAngle)
244   Записывает в Angle значение FMath::Abs<float>(Angle)
247 Объявляет — float OutBias = (Angle - SourceMinimum) / SourceDelta;
248 Объявляет — const float TempBias = OutBias;
249 Если (EasingType != EEasingFuncType::Linear)
251   Записывает в OutBias значение ScalarEasing(OutBias, CustomCurve, EasingType, bFlipEasing, EasingWeight)
254 Объявляет — float TargetAngle = FMath::Lerp<float>(TargetMinimum, TargetMaximum, OutBias);
255 Если (bUseAbsoluteAngle)
257   Обновляет TargetAngle операцией *= с AngleSign
260 Выбор ветви — switch (RotationComponent)
262   Ветка ERotationComponent::EulerX
264     Записывает в Euler.X значение TargetAngle
265     Записывает в Rotation значение FQuat::MakeFromEuler(Euler)
266     Выходит из ближайшего цикла или switch — break;
268   Ветка ERotationComponent::EulerY
270     Записывает в Euler.Y значение TargetAngle
271     Записывает в Rotation значение FQuat::MakeFromEuler(Euler)
272     Выходит из ближайшего цикла или switch — break;
274   Ветка ERotationComponent::EulerZ
276     Записывает в Euler.Z значение TargetAngle
277     Записывает в Rotation значение FQuat::MakeFromEuler(Euler)
278     Выходит из ближайшего цикла или switch — break;
280   Ветка ERotationComponent::QuaternionAngle
282     Записывает в Rotation значение FQuat(Rotation.GetRotationAxis(), FMath::DegreesToRadians(TargetAngle))
283     Выходит из ближайшего цикла или switch — break;
285   Ветка ERotationComponent::SwingAngle
287     Записывает в Rotation значение Twist * FQuat(Swing.GetRotationAxis(), FMath::DegreesToRadians(TargetAngle))
288     Выходит из ближайшего цикла или switch — break;
290   Ветка ERotationComponent::TwistAngle
292     Записывает в Rotation значение FQuat(Twist.GetRotationAxis(), FMath::DegreesToRadians(TargetAngle)) * Swing
293     Выходит из ближайшего цикла или switch — break;
297 Вызывает Rotation.Normalize()
298 Возвращает Target.TransformRotation(Rotation)
```

<a id="sym-1164884"></a>

## UKismetAnimationLibrary::UKismetAnimationLibrary

Source/Runtime/AnimGraphRuntime/Private/KismetAnimationLibrary.cpp, строка 19 · function

```
UKismetAnimationLibrary::UKismetAnimationLibrary(const FObjectInitializer & ObjectInitializer)
```

AST · строки 19–28

```
20 Инициализирует — : Super(ObjectInitializer)
22 Вызывает FBlueprintSupport::RegisterBlueprintWarning( FBlueprintWarningDeclaration( AnimationLibraryWarning, LOCTEXT("AnimationLibraryWarning", "Animation Library Warning") ) )
```

<a id="sym-1164885"></a>

## UKismetAnimationLibrary::K2_TwoBoneIK

Source/Runtime/AnimGraphRuntime/Private/KismetAnimationLibrary.cpp, строка 30 · function

```
void UKismetAnimationLibrary::K2_TwoBoneIK(const FVector & RootPos,const FVector & JointPos,const FVector & EndPos,const FVector & JointTarget,const FVector & Effector,FVector & OutJointPos,FVector & OutEndPos,bool bAllowStretching,float StartStretchRatio,float MaxStretchScale)
```

Передаёт управление AnimationCore::SolveTwoBoneIK с аргументами RootPos, JointPos, EndPos, JointTarget, Effector, OutJointPos, OutEndPos, bAllowStretching, StartStretchRatio, MaxStretchScale. Сам вызов записан как отдельная инструкция.

AST · строки 30–33

```
32 Вызывает AnimationCore::SolveTwoBoneIK(RootPos, JointPos, EndPos, JointTarget, Effector, OutJointPos, OutEndPos, bAllowStretching, StartStretchRatio, MaxStretchScale)
```

<a id="sym-1164886"></a>

## UKismetAnimationLibrary::K2_LookAt

Source/Runtime/AnimGraphRuntime/Private/KismetAnimationLibrary.cpp, строка 35 · function

```
FTransform UKismetAnimationLibrary::K2_LookAt(const FTransform & CurrentTransform,const FVector & TargetPosition,FVector AimVector,bool bUseUpVector,FVector UpVector,float ClampConeInDegree)
```

AST · строки 35–61

```
37 Если (AimVector.IsNearlyZero())
40   Вызывает FFrame::KismetExecutionMessage(*FString::Printf(TEXT("AimVector should not be zero. Please specify which direction.")), ELogVerbosity::Warning, AnimationLibraryWarning)
41   Возвращает FTransform::Identity
44 Если (bUseUpVector && UpVector.IsNearlyZero())
47   Вызывает FFrame::KismetExecutionMessage(*FString::Printf(TEXT("LookUpVector should not be zero. Please specify which direction.")), ELogVerbosity::Warning, AnimationLibraryWarning)
48   Записывает в bUseUpVector значение false
51 Если (ClampConeInDegree < 0.f || ClampConeInDegree > 180.f)
54   Вызывает FFrame::KismetExecutionMessage(*FString::Printf(TEXT("ClampConeInDegree should range from (0, 180). ")), ELogVerbosity::Warning, AnimationLibraryWarning)
57 Объявляет — FQuat DiffRotation = AnimationCore::SolveAim(CurrentTransform, TargetPosition, AimVector.GetSafeNormal(), bUseUpVector, UpVector.GetSafeNormal(), ClampConeInDegree);
58 Объявляет — FTransform NewTransform = CurrentTransform;
59 Вызывает NewTransform.SetRotation(DiffRotation)
60 Возвращает NewTransform
```

<a id="sym-1164887"></a>

## UKismetAnimationLibrary::K2_DistanceBetweenTwoSocketsAndMapRange

Source/Runtime/AnimGraphRuntime/Private/KismetAnimationLibrary.cpp, строка 63 · function

```
float UKismetAnimationLibrary::K2_DistanceBetweenTwoSocketsAndMapRange(const USkeletalMeshComponent * Component,const FName SocketOrBoneNameA,ERelativeTransformSpace SocketSpaceA,const FName SocketOrBoneNameB,ERelativeTransformSpace SocketSpaceB,bool bRemapRange,float InRangeMin,float InRangeMax,float OutRangeMin,float OutRangeMax)
```

AST · строки 63–83

```
65 Если (Component && SocketOrBoneNameA != NAME_None && SocketOrBoneNameB != NAME_None)
67   Объявляет — FTransform SocketTransformA = Component->GetSocketTransform(SocketOrBoneNameA, SocketSpaceA);
68   Объявляет — FTransform SocketTransformB = Component->GetSocketTransform(SocketOrBoneNameB, SocketSpaceB);
70   Объявляет — const float Distance = static_cast<float>((SocketTransformB.GetLocation() - SocketTransformA.GetLocation()).Size());
72   Если (bRemapRange)
74     Возвращает FMath::GetMappedRangeValueClamped(FVector2f(InRangeMin, InRangeMax), FVector2f(OutRangeMin, OutRangeMax), Distance)
76   Иначе
78     Возвращает Distance
82 Возвращает 0.f
```

<a id="sym-1164888"></a>

## UKismetAnimationLibrary::K2_DirectionBetweenSockets

Source/Runtime/AnimGraphRuntime/Private/KismetAnimationLibrary.cpp, строка 85 · function

```
FVector UKismetAnimationLibrary::K2_DirectionBetweenSockets(const USkeletalMeshComponent * Component,const FName SocketOrBoneNameFrom,const FName SocketOrBoneNameTo)
```

AST · строки 85–96

```
87 Если (Component && SocketOrBoneNameFrom != NAME_None && SocketOrBoneNameTo != NAME_None)
89   Объявляет — FTransform SocketTransformFrom = Component->GetSocketTransform(SocketOrBoneNameFrom, RTS_World);
90   Объявляет — FTransform SocketTransformTo = Component->GetSocketTransform(SocketOrBoneNameTo, RTS_World);
92   Возвращает (SocketTransformTo.GetLocation() - SocketTransformFrom.GetLocation())
95 Возвращает FVector(0.f)
```

<a id="sym-1164889"></a>

## UKismetAnimationLibrary::K2_MakePerlinNoiseVectorAndRemap

Source/Runtime/AnimGraphRuntime/Private/KismetAnimationLibrary.cpp, строка 98 · function

```
FVector UKismetAnimationLibrary::K2_MakePerlinNoiseVectorAndRemap(float X,float Y,float Z,float RangeOutMinX,float RangeOutMaxX,float RangeOutMinY,float RangeOutMaxY,float RangeOutMinZ,float RangeOutMaxZ)
```

AST · строки 98–105

```
100 Объявляет — FVector OutVector;
101 Записывает в OutVector.X значение K2_MakePerlinNoiseAndRemap(X, RangeOutMinX, RangeOutMaxX)
102 Записывает в OutVector.Y значение K2_MakePerlinNoiseAndRemap(Y, RangeOutMinY, RangeOutMaxY)
103 Записывает в OutVector.Z значение K2_MakePerlinNoiseAndRemap(Z, RangeOutMinZ, RangeOutMaxZ)
104 Возвращает OutVector
```

<a id="sym-1164890"></a>

## UKismetAnimationLibrary::K2_MakePerlinNoiseAndRemap

Source/Runtime/AnimGraphRuntime/Private/KismetAnimationLibrary.cpp, строка 107 · function

```
float UKismetAnimationLibrary::K2_MakePerlinNoiseAndRemap(float Value,float RangeOutMin,float RangeOutMax)
```

AST · строки 107–111

```
110 Возвращает FMath::GetMappedRangeValueClamped(FVector2f(-1.f, 1.f), FVector2f(RangeOutMin, RangeOutMax), FMath::PerlinNoise1D(Value))
```

<a id="sym-1164891"></a>

## UKismetAnimationLibrary::K2_CalculateVelocityFromPositionHistory

Source/Runtime/AnimGraphRuntime/Private/KismetAnimationLibrary.cpp, строка 113 · function

```
float UKismetAnimationLibrary::K2_CalculateVelocityFromPositionHistory(float DeltaSeconds,FVector Position,FPositionHistory & History,int32 NumberOfSamples,float VelocityMin,float VelocityMax)
```

AST · строки 113–192

```
121 Записывает в NumberOfSamples значение FMath::Max<uint32>(NumberOfSamples, 2)
122 Если (DeltaSeconds <= 0.0f)
124   Возвращает 0.f
128 Если (History.Positions.Num() > NumberOfSamples)
130   Вызывает History.Positions.Reset()
131   Вызывает History.Velocities.Reset()
132   Записывает в History.LastIndex значение 0
135 Если (History.Positions.Num() != History.Velocities.Num())
137   Вызывает UE_LOGF(LogAnimation, Warning, "Position History has a different number of position and velocity samples.")
138   Возвращает 0.f
143 Если (History.Positions.Num() == 0)
145   Вызывает History.Positions.Reserve(NumberOfSamples)
146   Вызывает History.Velocities.Reserve(NumberOfSamples)
147   Вызывает History.Positions.Add(Position)
148   Вызывает History.Velocities.Add(0.f)
149   Записывает в History.LastIndex значение 0
150   Возвращает 0.f
152 Иначе
154   Объявляет — const float LengthOfV = static_cast<float>(((Position - History.Positions[History.LastIndex]) / DeltaSeconds).Size());
156   Если (History.Positions.Num() == NumberOfSamples)
158     Объявляет — int32 NextIndex = History.LastIndex + 1;
159     Если (NextIndex == History.Positions.Num())
161       Записывает в NextIndex значение 0
163     Записывает в History.Positions[NextIndex] значение Position
164     Записывает в History.Velocities[NextIndex] значение LengthOfV
165     Записывает в History.LastIndex значение NextIndex
167   Иначе
169     Записывает в History.LastIndex значение History.Positions.Num()
170     Вызывает History.Positions.Add(Position)
171     Вызывает History.Velocities.Add(LengthOfV)
176 Объявляет — float LengthOfV = 0.0f;
177 Цикл — for (int32 i = 0; i < History.Velocities.Num(); i++)
179   Обновляет LengthOfV операцией += с History.Velocities[i]
183 Обновляет LengthOfV операцией /= с float(History.Velocities.Num())
185 Если (VelocityMin < 0.0f || VelocityMax < 0.0f || VelocityMax <= VelocityMin)
187   Возвращает LengthOfV
191 Возвращает FMath::Clamp((LengthOfV - VelocityMin) / (VelocityMax - VelocityMin), 0.f, 1.f)
```

<a id="sym-1164892"></a>

## UKismetAnimationLibrary::K2_CalculateVelocityFromSockets

Source/Runtime/AnimGraphRuntime/Private/KismetAnimationLibrary.cpp, строка 194 · function

```
float UKismetAnimationLibrary::K2_CalculateVelocityFromSockets(float DeltaSeconds,USkeletalMeshComponent * Component,const FName SocketOrBoneName,const FName FrameOfReference,ERelativeTransformSpace SocketSpace,FVector OffsetInBoneSpace,FPositionHistory & History,int32 NumberOfSamples,float VelocityMin,float VelocityMax,EEasingFuncType EasingType,const FRuntimeFloatCurve & CustomCurve)
```

AST · строки 194–224

```
208 Если (Component && SocketOrBoneName != NAME_None)
210   Объявляет — FTransform SocketTransform = Component->GetSocketTransform(SocketOrBoneName, SocketSpace);
211   Если (FrameOfReference != NAME_None)
214     Объявляет — FTransform FrameOfReferenceTransform = Component->GetSocketTransform(FrameOfReference, SocketSpace);
215     Записывает в SocketTransform значение SocketTransform.GetRelativeTransform(FrameOfReferenceTransform)
218   Объявляет — FVector Position = SocketTransform.TransformPosition(OffsetInBoneSpace);
219   Объявляет — float Velocity = K2_CalculateVelocityFromPositionHistory(DeltaSeconds, Position, History, NumberOfSamples, VelocityMin, VelocityMax);
220   Возвращает CommonAnimationLibrary::ScalarEasing(Velocity, CustomCurve, EasingType)
223 Возвращает VelocityMin
```

<a id="sym-1164893"></a>

## UKismetAnimationLibrary::K2_StartProfilingTimer

Source/Runtime/AnimGraphRuntime/Private/KismetAnimationLibrary.cpp, строка 238 · function

```
void UKismetAnimationLibrary::K2_StartProfilingTimer()
```

AST · строки 238–244

```
240 Объявляет — FK2ProfilingTimer Timer;
241 Записывает в Timer.LastTime значение FPlatformTime::Seconds() * 1000.0
242 Записывает в Timer.AccummulatedTime значение 0.0
243 Вызывает FProfilingTimerPerThread::Get().ProfilingTimers.Add(Timer)
```

<a id="sym-1164894"></a>

## UKismetAnimationLibrary::K2_EndProfilingTimer

Source/Runtime/AnimGraphRuntime/Private/KismetAnimationLibrary.cpp, строка 246 · function

```
float UKismetAnimationLibrary::K2_EndProfilingTimer(bool bLog,const FString & LogPrefix)
```

AST · строки 246–274

```
248 Объявляет — TArray<FK2ProfilingTimer>& ProfilingTimers = FProfilingTimerPerThread::Get().ProfilingTimers;
250 Если (ProfilingTimers.Num() == 0)
252   Вызывает UE_LOGF(LogAnimation, Warning, "Unbalanced use of Start & End Profiling Timer nodes.")
253   Возвращает 0.f
256 Объявляет — FK2ProfilingTimer Timer = ProfilingTimers.Pop();
257 Объявляет — double CurrentTimer = FPlatformTime::Seconds() * 1000.0;
258 Записывает в Timer.AccummulatedTime значение CurrentTimer - Timer.LastTime
260 Объявляет — float Delta = (float)Timer.AccummulatedTime;
261 Если (bLog)
263   Если (LogPrefix.IsEmpty())
265     Вызывает UE_LOGF(LogAnimation, Warning, "%.03f ms", Delta)
267   Иначе
269     Вызывает UE_LOGF(LogAnimation, Warning, "[%ls] %.03f ms", *LogPrefix, Delta)
273 Возвращает Delta
```

<a id="sym-1164895"></a>

## UKismetAnimationLibrary::CalculateDirection

Source/Runtime/AnimGraphRuntime/Private/KismetAnimationLibrary.cpp, строка 276 · function

```
float UKismetAnimationLibrary::CalculateDirection(const FVector & Velocity,const FRotator & BaseRotation)
```

AST · строки 276–301

```
278 Если (!Velocity.IsNearlyZero())
280   Объявляет — const FMatrix RotMatrix = FRotationMatrix(BaseRotation);
281   Объявляет — const FVector ForwardVector = RotMatrix.GetScaledAxis(EAxis::X);
282   Объявляет — const FVector RightVector = RotMatrix.GetScaledAxis(EAxis::Y);
283   Объявляет — const FVector NormalizedVel = Velocity.GetSafeNormal2D();
286   Объявляет — const float ForwardCosAngle = static_cast<float>(FVector::DotProduct(ForwardVector, NormalizedVel));
288   Объявляет — float ForwardDeltaDegree = FMath::RadiansToDegrees(FMath::Acos(ForwardCosAngle));
291   Объявляет — const float RightCosAngle = static_cast<float>(FVector::DotProduct(RightVector, NormalizedVel));
292   Если (RightCosAngle < 0.f)
294     Обновляет ForwardDeltaDegree операцией *= с -1.f
297   Возвращает ForwardDeltaDegree
300 Возвращает 0.f
```

<a id="sym-1164896"></a>

## ULayeredBoneBlendLibrary::ConvertToLayeredBoneBlend

Source/Runtime/AnimGraphRuntime/Private/LayeredBoneBlendLibrary.cpp, строка 9 · function

```
FLayeredBoneBlendReference ULayeredBoneBlendLibrary::ConvertToLayeredBoneBlend(const FAnimNodeReference & Node,EAnimNodeReferenceConversionResult & Result)
```

AST · строки 9–12

```
11 Возвращает FAnimNodeReference::ConvertToType<FLayeredBoneBlendReference>(Node, Result)
```

<a id="sym-1164897"></a>

## ULayeredBoneBlendLibrary::GetNumPoses

Source/Runtime/AnimGraphRuntime/Private/LayeredBoneBlendLibrary.cpp, строка 14 · function

```
int32 ULayeredBoneBlendLibrary::GetNumPoses(const FLayeredBoneBlendReference & LayeredBoneBlend)
```

AST · строки 14–26

```
16 Объявляет — int32 NumPoses = 0;
18 Вызывает LayeredBoneBlend.CallAnimNodeFunction<FAnimNode_LayeredBoneBlend>( TEXT("GetNumPoses"), [&NumPoses](const FAnimNode_LayeredBoneBlend& InLayeredBoneBlend) { NumPoses = InLayeredBoneBlend.BlendPoses.Num(); })
25 Возвращает NumPoses
```

<a id="sym-1164898"></a>

## ULayeredBoneBlendLibrary::GetNumPoses::__anon149355c10102

Source/Runtime/AnimGraphRuntime/Private/LayeredBoneBlendLibrary.cpp, строка 21 · function

```
ULayeredBoneBlendLibrary::GetNumPoses::__anon149355c10102(const FAnimNode_LayeredBoneBlend& InLayeredBoneBlend)
```

Лямбда AST · строки 21–23

```
20 Захват лямбды — [&NumPoses]
22 Записывает в NumPoses значение InLayeredBoneBlend.BlendPoses.Num()
```

<a id="sym-1164899"></a>

## ULayeredBoneBlendLibrary::SetBlendMask

Source/Runtime/AnimGraphRuntime/Private/LayeredBoneBlendLibrary.cpp, строка 28 · function

```
FLayeredBoneBlendReference ULayeredBoneBlendLibrary::SetBlendMask(const FAnimUpdateContext & UpdateContext,const FLayeredBoneBlendReference & LayeredBoneBlend,int32 PoseIndex,FName BlendMaskName)
```

AST · строки 28–77

```
30 Вызывает LayeredBoneBlend.CallAnimNodeFunction<FAnimNode_LayeredBoneBlend>( TEXT("SetBlendMask"), [&UpdateContext, PoseIndex, BlendMaskName](FAnimNode_LayeredBoneBlend& InLayeredBoneBlend) { const FAnimationUpdateContext* AnimationUpdateContext = UpdateContext.GetContext(); if(AnimationUpdateContext == nullptr) { UE_LOGF(LogAnimation, Warning, "SetBlendMask: Invalid update context provided."); return; } USkeleton* Skeleton = AnimationUpdateContext->AnimInstanceProxy->GetSkeleton(); if(Skeleton == nullptr) { UE_LOGF(LogAnimation, Warning, "SetBlendMask: Invalid skeleton."); return; } if(InLayeredBoneBlend.BlendMode != ELayeredBoneBlendMode::BlendMask) { UE_LOGF(LogAnimation, Warning, "SetBlendMask: Node is not set to use blend masks."); return; } if(!InLayeredBoneBlend.BlendPoses.IsValidIndex(PoseIndex)) { UE_LOGF(LogAnimation, Warning, "SetBlendMask: Invalid pose index %d provided (%d present).", PoseIndex, InLayeredBoneBlend.BlendPoses.Num()); return; } UBlendProfile* BlendMask = Skeleton->GetBlendProfile(BlendMaskName); if(BlendMask == nullptr) { UE_LOGF(LogAnimation, Warning, "SetBlendMask: Blend mask '%ls' not found.", *BlendMaskName.ToString()); return; } if(BlendMask->Mode != EBlendProfileMode::BlendMask) { UE_LOGF(LogAnimation, Warning, "SetBlendMask: Blend mask '%ls' does not use BlendMask mode.", *BlendMaskName.ToString()); return; } InLayeredBoneBlend.SetBlendMask(PoseIndex, BlendMask); })
76 Возвращает LayeredBoneBlend
```

<a id="sym-1164900"></a>

## ULayeredBoneBlendLibrary::SetBlendMask::__anon149355c10202

Source/Runtime/AnimGraphRuntime/Private/LayeredBoneBlendLibrary.cpp, строка 33 · function

```
ULayeredBoneBlendLibrary::SetBlendMask::__anon149355c10202(FAnimNode_LayeredBoneBlend& InLayeredBoneBlend)
```

Лямбда AST · строки 33–74

```
32 Захват лямбды — [&UpdateContext, PoseIndex, BlendMaskName]
34 Объявляет — const FAnimationUpdateContext* AnimationUpdateContext = UpdateContext.GetContext();
35 Если (AnimationUpdateContext == nullptr)
37   Вызывает UE_LOGF(LogAnimation, Warning, "SetBlendMask: Invalid update context provided.")
38   Завершает вызов без значения
41 Объявляет — USkeleton* Skeleton = AnimationUpdateContext->AnimInstanceProxy->GetSkeleton();
42 Если (Skeleton == nullptr)
44   Вызывает UE_LOGF(LogAnimation, Warning, "SetBlendMask: Invalid skeleton.")
45   Завершает вызов без значения
48 Если (InLayeredBoneBlend.BlendMode != ELayeredBoneBlendMode::BlendMask)
50   Вызывает UE_LOGF(LogAnimation, Warning, "SetBlendMask: Node is not set to use blend masks.")
51   Завершает вызов без значения
54 Если (!InLayeredBoneBlend.BlendPoses.IsValidIndex(PoseIndex))
56   Вызывает UE_LOGF(LogAnimation, Warning, "SetBlendMask: Invalid pose index %d provided (%d present).", PoseIndex, InLayeredBoneBlend.BlendPoses.Num())
57   Завершает вызов без значения
60 Объявляет — UBlendProfile* BlendMask = Skeleton->GetBlendProfile(BlendMaskName);
61 Если (BlendMask == nullptr)
63   Вызывает UE_LOGF(LogAnimation, Warning, "SetBlendMask: Blend mask '%ls' not found.", *BlendMaskName.ToString())
64   Завершает вызов без значения
67 Если (BlendMask->Mode != EBlendProfileMode::BlendMask)
69   Вызывает UE_LOGF(LogAnimation, Warning, "SetBlendMask: Blend mask '%ls' does not use BlendMask mode.", *BlendMaskName.ToString())
70   Завершает вызов без значения
73 Вызывает InLayeredBoneBlend.SetBlendMask(PoseIndex, BlendMask)
```

<a id="sym-1164901"></a>

## ULinkedAnimGraphLibrary::ConvertToLinkedAnimGraph

Source/Runtime/AnimGraphRuntime/Private/LinkedAnimGraphLibrary.cpp, строка 9 · function

```
FLinkedAnimGraphReference ULinkedAnimGraphLibrary::ConvertToLinkedAnimGraph(const FAnimNodeReference & Node,EAnimNodeReferenceConversionResult & Result)
```

AST · строки 9–12

```
11 Возвращает FAnimNodeReference::ConvertToType<FLinkedAnimGraphReference>(Node, Result)
```

<a id="sym-1164902"></a>

## ULinkedAnimGraphLibrary::HasLinkedAnimInstance

Source/Runtime/AnimGraphRuntime/Private/LinkedAnimGraphLibrary.cpp, строка 14 · function

```
bool ULinkedAnimGraphLibrary::HasLinkedAnimInstance(const FLinkedAnimGraphReference & Node)
```

AST · строки 14–26

```
16 Объявляет — bool bResult = false;
18 Вызывает Node.CallAnimNodeFunction<FAnimNode_LinkedAnimGraph>( TEXT("HasLinkedAnimInstance"), [&bResult](FAnimNode_LinkedAnimGraph& LinkedAnimGraphNode) { bResult = LinkedAnimGraphNode.GetTargetInstance<UAnimInstance>() != nullptr; })
25 Возвращает bResult
```

<a id="sym-1164903"></a>

## ULinkedAnimGraphLibrary::HasLinkedAnimInstance::__anonf24510800102

Source/Runtime/AnimGraphRuntime/Private/LinkedAnimGraphLibrary.cpp, строка 21 · function

```
ULinkedAnimGraphLibrary::HasLinkedAnimInstance::__anonf24510800102(FAnimNode_LinkedAnimGraph& LinkedAnimGraphNode)
```

Лямбда AST · строки 21–23

```
20 Захват лямбды — [&bResult]
22 Записывает в bResult значение LinkedAnimGraphNode.GetTargetInstance<UAnimInstance>() != nullptr
```

<a id="sym-1164904"></a>

## ULinkedAnimGraphLibrary::GetLinkedAnimInstance

Source/Runtime/AnimGraphRuntime/Private/LinkedAnimGraphLibrary.cpp, строка 28 · function

```
UAnimInstance * ULinkedAnimGraphLibrary::GetLinkedAnimInstance(const FLinkedAnimGraphReference & Node)
```

AST · строки 28–40

```
30 Объявляет — UAnimInstance* Instance = nullptr;
32 Вызывает Node.CallAnimNodeFunction<FAnimNode_LinkedAnimGraph>( TEXT("GetLinkedAnimInstance"), [&Instance](FAnimNode_LinkedAnimGraph& LinkedAnimGraphNode) { Instance = LinkedAnimGraphNode.GetTargetInstance<UAnimInstance>(); })
39 Возвращает Instance
```

<a id="sym-1164905"></a>

## ULinkedAnimGraphLibrary::GetLinkedAnimInstance::__anonf24510800202

Source/Runtime/AnimGraphRuntime/Private/LinkedAnimGraphLibrary.cpp, строка 35 · function

```
ULinkedAnimGraphLibrary::GetLinkedAnimInstance::__anonf24510800202(FAnimNode_LinkedAnimGraph& LinkedAnimGraphNode)
```

Лямбда AST · строки 35–37

```
34 Захват лямбды — [&Instance]
36 Записывает в Instance значение LinkedAnimGraphNode.GetTargetInstance<UAnimInstance>()
```

<a id="sym-1164906"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/AnimGraphRuntime/Private/MirrorAnimLibrary.cpp, строка 7 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogMirrorNodeLibrary,Verbose,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1164907"></a>

## UMirrorAnimLibrary::ConvertToMirrorNode

Source/Runtime/AnimGraphRuntime/Private/MirrorAnimLibrary.cpp, строка 9 · function

```
FMirrorAnimNodeReference UMirrorAnimLibrary::ConvertToMirrorNode(const FAnimNodeReference & Node,EAnimNodeReferenceConversionResult & Result)
```

AST · строки 9–12

```
11 Возвращает FAnimNodeReference::ConvertToType<FMirrorAnimNodeReference>(Node, Result)
```

<a id="sym-1164908"></a>

## UMirrorAnimLibrary::SetMirror

Source/Runtime/AnimGraphRuntime/Private/MirrorAnimLibrary.cpp, строка 14 · function

```
FMirrorAnimNodeReference UMirrorAnimLibrary::SetMirror(const FMirrorAnimNodeReference & MirrorNode,bool bInMirror)
```

AST · строки 14–25

```
16 Вызывает MirrorNode.CallAnimNodeFunction<FAnimNode_MirrorBase>( TEXT("SetMirror"),[bInMirror](FAnimNode_MirrorBase& InMirrorBaseNode) { if (!InMirrorBaseNode.SetMirror(bInMirror)) { UE_LOGF(LogMirrorNodeLibrary, Warning, "Could not set Mirror flag on mirror anim node, value is not dynamic. Set it as Always Dynamic."); } })
24 Возвращает MirrorNode
```

<a id="sym-1164909"></a>

## UMirrorAnimLibrary::SetMirror::__anondb8e01120102

Source/Runtime/AnimGraphRuntime/Private/MirrorAnimLibrary.cpp, строка 18 · function

```
UMirrorAnimLibrary::SetMirror::__anondb8e01120102(FAnimNode_MirrorBase& InMirrorBaseNode)
```

Лямбда AST · строки 18–23

```
17 Захват лямбды — [bInMirror]
19 Если (!InMirrorBaseNode.SetMirror(bInMirror))
21   Вызывает UE_LOGF(LogMirrorNodeLibrary, Warning, "Could not set Mirror flag on mirror anim node, value is not dynamic. Set it as Always Dynamic.")
```

<a id="sym-1164910"></a>

## UMirrorAnimLibrary::SetMirrorTransitionBlendTime

Source/Runtime/AnimGraphRuntime/Private/MirrorAnimLibrary.cpp, строка 27 · function

```
FMirrorAnimNodeReference UMirrorAnimLibrary::SetMirrorTransitionBlendTime(const FMirrorAnimNodeReference & MirrorNode,float InBlendTime)
```

AST · строки 27–38

```
29 Вызывает MirrorNode.CallAnimNodeFunction<FAnimNode_MirrorBase>( TEXT("SetBlendTimeOnMirrorStateChange"),[InBlendTime](FAnimNode_MirrorBase& InMirrorBaseNode) { if (!InMirrorBaseNode.SetBlendTimeOnMirrorStateChange(InBlendTime)) { UE_LOGF(LogMirrorNodeLibrary, Warning, "Could not set Mirror Transition Blend Time on mirror anim node, value is not dynamic. Set it as Always Dynamic."); } })
37 Возвращает MirrorNode
```

<a id="sym-1164911"></a>

## UMirrorAnimLibrary::SetMirrorTransitionBlendTime::__anondb8e01120202

Source/Runtime/AnimGraphRuntime/Private/MirrorAnimLibrary.cpp, строка 31 · function

```
UMirrorAnimLibrary::SetMirrorTransitionBlendTime::__anondb8e01120202(FAnimNode_MirrorBase& InMirrorBaseNode)
```

Лямбда AST · строки 31–36

```
30 Захват лямбды — [InBlendTime]
32 Если (!InMirrorBaseNode.SetBlendTimeOnMirrorStateChange(InBlendTime))
34   Вызывает UE_LOGF(LogMirrorNodeLibrary, Warning, "Could not set Mirror Transition Blend Time on mirror anim node, value is not dynamic. Set it as Always Dynamic.")
```

<a id="sym-1164912"></a>

## UMirrorAnimLibrary::GetMirror

Source/Runtime/AnimGraphRuntime/Private/MirrorAnimLibrary.cpp, строка 40 · function

```
bool UMirrorAnimLibrary::GetMirror(const FMirrorAnimNodeReference & MirrorNode)
```

AST · строки 40–50

```
42 Объявляет — bool bIsMirrored = false;
44 Вызывает MirrorNode.CallAnimNodeFunction<FAnimNode_MirrorBase>( TEXT("GetMirror"),[&bIsMirrored](FAnimNode_MirrorBase& InMirrorBaseNode) { bIsMirrored = InMirrorBaseNode.GetMirror(); })
49 Возвращает bIsMirrored
```

<a id="sym-1164913"></a>

## UMirrorAnimLibrary::GetMirror::__anondb8e01120302

Source/Runtime/AnimGraphRuntime/Private/MirrorAnimLibrary.cpp, строка 46 · function

```
UMirrorAnimLibrary::GetMirror::__anondb8e01120302(FAnimNode_MirrorBase& InMirrorBaseNode)
```

Лямбда AST · строки 46–48

```
45 Захват лямбды — [&bIsMirrored]
47 Записывает в bIsMirrored значение InMirrorBaseNode.GetMirror()
```

<a id="sym-1164914"></a>

## UMirrorAnimLibrary::GetMirrorDataTable

Source/Runtime/AnimGraphRuntime/Private/MirrorAnimLibrary.cpp, строка 52 · function

```
UMirrorDataTable * UMirrorAnimLibrary::GetMirrorDataTable(const FMirrorAnimNodeReference & MirrorNode)
```

AST · строки 52–62

```
54 Объявляет — UMirrorDataTable* MirrorDataTable = nullptr;
56 Вызывает MirrorNode.CallAnimNodeFunction<FAnimNode_MirrorBase>( TEXT("GetMirrorDataTable"),[&MirrorDataTable](FAnimNode_MirrorBase& InMirrorBaseNode) { MirrorDataTable = InMirrorBaseNode.GetMirrorDataTable(); })
61 Возвращает MirrorDataTable
```

<a id="sym-1164915"></a>

## UMirrorAnimLibrary::GetMirrorDataTable::__anondb8e01120402

Source/Runtime/AnimGraphRuntime/Private/MirrorAnimLibrary.cpp, строка 58 · function

```
UMirrorAnimLibrary::GetMirrorDataTable::__anondb8e01120402(FAnimNode_MirrorBase& InMirrorBaseNode)
```

Лямбда AST · строки 58–60

```
57 Захват лямбды — [&MirrorDataTable]
59 Записывает в MirrorDataTable значение InMirrorBaseNode.GetMirrorDataTable()
```

<a id="sym-1164916"></a>

## UMirrorAnimLibrary::GetMirrorTransitionBlendTime

Source/Runtime/AnimGraphRuntime/Private/MirrorAnimLibrary.cpp, строка 64 · function

```
float UMirrorAnimLibrary::GetMirrorTransitionBlendTime(const FMirrorAnimNodeReference & MirrorNode)
```

AST · строки 64–74

```
66 Объявляет — float BlendTime = false;
68 Вызывает MirrorNode.CallAnimNodeFunction<FAnimNode_MirrorBase>( TEXT("GetBlendTimeOnMirrorStateChange"),[&BlendTime](FAnimNode_MirrorBase& InMirrorBaseNode) { BlendTime = InMirrorBaseNode.GetBlendTimeOnMirrorStateChange(); })
73 Возвращает BlendTime
```

<a id="sym-1164917"></a>

## UMirrorAnimLibrary::GetMirrorTransitionBlendTime::__anondb8e01120502

Source/Runtime/AnimGraphRuntime/Private/MirrorAnimLibrary.cpp, строка 70 · function

```
UMirrorAnimLibrary::GetMirrorTransitionBlendTime::__anondb8e01120502(FAnimNode_MirrorBase& InMirrorBaseNode)
```

Лямбда AST · строки 70–72

```
69 Захват лямбды — [&BlendTime]
71 Записывает в BlendTime значение InMirrorBaseNode.GetBlendTimeOnMirrorStateChange()
```

<a id="sym-1164918"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/AnimGraphRuntime/Private/ModifyCurveLibrary.cpp, строка 7 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogModifyCurveNodeLibrary,Verbose,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1164919"></a>

## UModifyCurveAnimLibrary::ConvertToModifyCurveNode

Source/Runtime/AnimGraphRuntime/Private/ModifyCurveLibrary.cpp, строка 9 · function

```
FModifyCurveAnimNodeReference UModifyCurveAnimLibrary::ConvertToModifyCurveNode(const FAnimNodeReference & Node,EAnimNodeReferenceConversionResult & Result)
```

AST · строки 9–12

```
11 Возвращает FAnimNodeReference::ConvertToType<FModifyCurveAnimNodeReference>(Node, Result)
```

<a id="sym-1164920"></a>

## UModifyCurveAnimLibrary::SetCurveMap

Source/Runtime/AnimGraphRuntime/Private/ModifyCurveLibrary.cpp, строка 14 · function

```
FModifyCurveAnimNodeReference UModifyCurveAnimLibrary::SetCurveMap(const FModifyCurveAnimNodeReference & ModifyCurveNode,const TMap<FName,float> & InCurveMap)
```

AST · строки 14–22

```
16 Вызывает ModifyCurveNode.CallAnimNodeFunction<FAnimNode_ModifyCurve>(TEXT("SetCurveMap"),[&InCurveMap](FAnimNode_ModifyCurve& InModifyCurveNode) { InModifyCurveNode.CurveMap.Append(InCurveMap); })
21 Возвращает ModifyCurveNode
```

<a id="sym-1164921"></a>

## UModifyCurveAnimLibrary::SetCurveMap::__anonef52e65f0102

Source/Runtime/AnimGraphRuntime/Private/ModifyCurveLibrary.cpp, строка 17 · function

```
UModifyCurveAnimLibrary::SetCurveMap::__anonef52e65f0102(FAnimNode_ModifyCurve& InModifyCurveNode)
```

Лямбда AST · строки 17–19

```
16 Захват лямбды — [&InCurveMap]
18 Вызывает InModifyCurveNode.CurveMap.Append(InCurveMap)
```

<a id="sym-1164922"></a>

## UModifyCurveAnimLibrary::GetApplyMode

Source/Runtime/AnimGraphRuntime/Private/ModifyCurveLibrary.cpp, строка 24 · function

```
EModifyCurveApplyMode UModifyCurveAnimLibrary::GetApplyMode(const FModifyCurveAnimNodeReference & ModifyCurveNode)
```

AST · строки 24–34

```
26 Объявляет — EModifyCurveApplyMode OutMode = EModifyCurveApplyMode::Blend;
28 Вызывает ModifyCurveNode.CallAnimNodeFunction<FAnimNode_ModifyCurve>(TEXT("GetApplyMode"),[&OutMode](FAnimNode_ModifyCurve& InModifyCurveNode) { OutMode = InModifyCurveNode.ApplyMode; })
33 Возвращает OutMode
```

<a id="sym-1164923"></a>

## UModifyCurveAnimLibrary::GetApplyMode::__anonef52e65f0202

Source/Runtime/AnimGraphRuntime/Private/ModifyCurveLibrary.cpp, строка 29 · function

```
UModifyCurveAnimLibrary::GetApplyMode::__anonef52e65f0202(FAnimNode_ModifyCurve& InModifyCurveNode)
```

Лямбда AST · строки 29–31

```
28 Захват лямбды — [&OutMode]
30 Записывает в OutMode значение InModifyCurveNode.ApplyMode
```

<a id="sym-1164924"></a>

## UModifyCurveAnimLibrary::SetApplyMode

Source/Runtime/AnimGraphRuntime/Private/ModifyCurveLibrary.cpp, строка 36 · function

```
FModifyCurveAnimNodeReference UModifyCurveAnimLibrary::SetApplyMode(const FModifyCurveAnimNodeReference & ModifyCurveNode,EModifyCurveApplyMode InMode)
```

AST · строки 36–44

```
38 Вызывает ModifyCurveNode.CallAnimNodeFunction<FAnimNode_ModifyCurve>(TEXT("SetApplyMode"),[InMode](FAnimNode_ModifyCurve& InModifyCurveNode) { InModifyCurveNode.ApplyMode = InMode; })
43 Возвращает ModifyCurveNode
```

<a id="sym-1164925"></a>

## UModifyCurveAnimLibrary::SetApplyMode::__anonef52e65f0302

Source/Runtime/AnimGraphRuntime/Private/ModifyCurveLibrary.cpp, строка 39 · function

```
UModifyCurveAnimLibrary::SetApplyMode::__anonef52e65f0302(FAnimNode_ModifyCurve& InModifyCurveNode)
```

Лямбда AST · строки 39–41

```
38 Захват лямбды — [InMode]
40 Записывает в InModifyCurveNode.ApplyMode значение InMode
```

<a id="sym-1164926"></a>

## UModifyCurveAnimLibrary::GetAlpha

Source/Runtime/AnimGraphRuntime/Private/ModifyCurveLibrary.cpp, строка 46 · function

```
float UModifyCurveAnimLibrary::GetAlpha(const FModifyCurveAnimNodeReference & ModifyCurveNode)
```

AST · строки 46–56

```
48 Объявляет — float OutAlpha = 0.0f;
50 Вызывает ModifyCurveNode.CallAnimNodeFunction<FAnimNode_ModifyCurve>(TEXT("GetAlpha"), [&OutAlpha](const FAnimNode_ModifyCurve& InModifyCurveNode) { OutAlpha = InModifyCurveNode.Alpha; })
55 Возвращает OutAlpha
```

<a id="sym-1164927"></a>

## UModifyCurveAnimLibrary::GetAlpha::__anonef52e65f0402

Source/Runtime/AnimGraphRuntime/Private/ModifyCurveLibrary.cpp, строка 51 · function

```
UModifyCurveAnimLibrary::GetAlpha::__anonef52e65f0402(const FAnimNode_ModifyCurve& InModifyCurveNode)
```

Лямбда AST · строки 51–53

```
50 Захват лямбды — [&OutAlpha]
52 Записывает в OutAlpha значение InModifyCurveNode.Alpha
```

<a id="sym-1164928"></a>

## UModifyCurveAnimLibrary::SetAlpha

Source/Runtime/AnimGraphRuntime/Private/ModifyCurveLibrary.cpp, строка 58 · function

```
FModifyCurveAnimNodeReference UModifyCurveAnimLibrary::SetAlpha(const FModifyCurveAnimNodeReference & ModifyCurveNode,float InAlpha)
```

AST · строки 58–66

```
60 Вызывает ModifyCurveNode.CallAnimNodeFunction<FAnimNode_ModifyCurve>(TEXT("SetAlpha"), [InAlpha](FAnimNode_ModifyCurve& InModifyCurveNode) { InModifyCurveNode.Alpha = InAlpha; })
65 Возвращает ModifyCurveNode
```

<a id="sym-1164929"></a>

## UModifyCurveAnimLibrary::SetAlpha::__anonef52e65f0502

Source/Runtime/AnimGraphRuntime/Private/ModifyCurveLibrary.cpp, строка 61 · function

```
UModifyCurveAnimLibrary::SetAlpha::__anonef52e65f0502(FAnimNode_ModifyCurve& InModifyCurveNode)
```

Лямбда AST · строки 61–63

```
60 Захват лямбды — [InAlpha]
62 Записывает в InModifyCurveNode.Alpha значение InAlpha
```

<a id="sym-1164930"></a>

## UPlayMontageCallbackProxy::UPlayMontageCallbackProxy

Source/Runtime/AnimGraphRuntime/Private/PlayMontageCallbackProxy.cpp, строка 12 · function

```
UPlayMontageCallbackProxy::UPlayMontageCallbackProxy(const FObjectInitializer & ObjectInitializer)
```

AST · строки 12–17

```
13 Инициализирует — : Super(ObjectInitializer) , MontageInstanceID(INDEX_NONE) , bInterruptedCalledBeforeBlendingOut(false)
16 Пустое тело функции.
```

<a id="sym-1164931"></a>

## UPlayMontageCallbackProxy::CreateProxyObjectForPlayMontage

Source/Runtime/AnimGraphRuntime/Private/PlayMontageCallbackProxy.cpp, строка 19 · function

```
UPlayMontageCallbackProxy * UPlayMontageCallbackProxy::CreateProxyObjectForPlayMontage(class USkeletalMeshComponent * InSkeletalMeshComponent,class UAnimMontage * MontageToPlay,float PlayRate,float StartingPosition,FName StartingSection,bool bShouldStopAllMontages)
```

AST · строки 19–31

```
27 Объявляет — UPlayMontageCallbackProxy* Proxy = NewObject<UPlayMontageCallbackProxy>();
28 Вызывает Proxy->SetFlags(RF_StrongRefOnFrame)
29 Вызывает Proxy->PlayMontage(InSkeletalMeshComponent, MontageToPlay, PlayRate, StartingPosition, StartingSection, bShouldStopAllMontages)
30 Возвращает Proxy
```

<a id="sym-1164932"></a>

## UPlayMontageCallbackProxy::PlayMontage

Source/Runtime/AnimGraphRuntime/Private/PlayMontageCallbackProxy.cpp, строка 34 · function

```
bool UPlayMontageCallbackProxy::PlayMontage(class USkeletalMeshComponent * InSkeletalMeshComponent,class UAnimMontage * MontageToPlay,float PlayRate,float StartingPosition,FName StartingSection,bool bShouldStopAllMontages)
```

AST · строки 34–80

```
41 Объявляет — bool bPlayedSuccessfully = false;
42 Если (InSkeletalMeshComponent)
44   Если (UAnimInstance* AnimInstance = InSkeletalMeshComponent->GetAnimInstance())
46     Объявляет — const float MontageLength = AnimInstance->Montage_Play(MontageToPlay, PlayRate, EMontagePlayReturnType::MontageLength, StartingPosition, bShouldStopAllMontages);
47     Записывает в bPlayedSuccessfully значение (MontageLength > 0.f)
49     Если (bPlayedSuccessfully)
51       Записывает в AnimInstancePtr значение AnimInstance
52       Если (FAnimMontageInstance* MontageInstance = AnimInstance->GetActiveInstanceForMontage(MontageToPlay))
54         Записывает в MontageInstanceID значение MontageInstance->GetInstanceID()
57       Если (StartingSection != NAME_None)
59         Вызывает AnimInstance->Montage_JumpToSection(StartingSection, MontageToPlay)
62       Вызывает BlendingOutDelegate.BindUObject(this, &UPlayMontageCallbackProxy::OnMontageBlendingOut)
63       Вызывает AnimInstance->Montage_SetBlendingOutDelegate(BlendingOutDelegate, MontageToPlay)
65       Вызывает MontageEndedDelegate.BindUObject(this, &UPlayMontageCallbackProxy::OnMontageEnded)
66       Вызывает AnimInstance->Montage_SetEndDelegate(MontageEndedDelegate, MontageToPlay)
68       Вызывает AnimInstance->OnPlayMontageNotifyBegin.AddDynamic(this, &UPlayMontageCallbackProxy::OnNotifyBeginReceived)
69       Вызывает AnimInstance->OnPlayMontageNotifyEnd.AddDynamic(this, &UPlayMontageCallbackProxy::OnNotifyEndReceived)
74 Если (!bPlayedSuccessfully)
76   Вызывает OnInterrupted.Broadcast(NAME_None)
79 Возвращает bPlayedSuccessfully
```

<a id="sym-1164933"></a>

## UPlayMontageCallbackProxy::IsNotifyValid

Source/Runtime/AnimGraphRuntime/Private/PlayMontageCallbackProxy.cpp, строка 82 · function

```
bool UPlayMontageCallbackProxy::IsNotifyValid(FName NotifyName,const FBranchingPointNotifyPayload & BranchingPointNotifyPayload) const
```

AST · строки 82–85

```
84 Возвращает ((MontageInstanceID != INDEX_NONE) && (BranchingPointNotifyPayload.MontageInstanceID == MontageInstanceID))
```

<a id="sym-1164934"></a>

## UPlayMontageCallbackProxy::OnNotifyBeginReceived

Source/Runtime/AnimGraphRuntime/Private/PlayMontageCallbackProxy.cpp, строка 88 · function

```
void UPlayMontageCallbackProxy::OnNotifyBeginReceived(FName NotifyName,const FBranchingPointNotifyPayload & BranchingPointNotifyPayload)
```

AST · строки 88–94

```
90 Если (IsNotifyValid(NotifyName, BranchingPointNotifyPayload))
92   Вызывает OnNotifyBegin.Broadcast(NotifyName)
```

<a id="sym-1164935"></a>

## UPlayMontageCallbackProxy::OnNotifyEndReceived

Source/Runtime/AnimGraphRuntime/Private/PlayMontageCallbackProxy.cpp, строка 97 · function

```
void UPlayMontageCallbackProxy::OnNotifyEndReceived(FName NotifyName,const FBranchingPointNotifyPayload & BranchingPointNotifyPayload)
```

AST · строки 97–103

```
99 Если (IsNotifyValid(NotifyName, BranchingPointNotifyPayload))
101   Вызывает OnNotifyEnd.Broadcast(NotifyName)
```

<a id="sym-1164936"></a>

## UPlayMontageCallbackProxy::OnMontageBlendingOut

Source/Runtime/AnimGraphRuntime/Private/PlayMontageCallbackProxy.cpp, строка 106 · function

```
void UPlayMontageCallbackProxy::OnMontageBlendingOut(UAnimMontage * Montage,bool bInterrupted)
```

AST · строки 106–117

```
108 Если (bInterrupted)
110   Вызывает OnInterrupted.Broadcast(NAME_None)
111   Записывает в bInterruptedCalledBeforeBlendingOut значение true
113 Иначе
115   Вызывает OnBlendOut.Broadcast(NAME_None)
```

<a id="sym-1164937"></a>

## UPlayMontageCallbackProxy::OnMontageEnded

Source/Runtime/AnimGraphRuntime/Private/PlayMontageCallbackProxy.cpp, строка 119 · function

```
void UPlayMontageCallbackProxy::OnMontageEnded(UAnimMontage * Montage,bool bInterrupted)
```

AST · строки 119–131

```
121 Если (!bInterrupted)
123   Вызывает OnCompleted.Broadcast(NAME_None)
125 Иначе
125   Если (!bInterruptedCalledBeforeBlendingOut)
127     Вызывает OnInterrupted.Broadcast(NAME_None)
130 Вызывает UnbindDelegates()
```

<a id="sym-1164938"></a>

## UPlayMontageCallbackProxy::UnbindDelegates

Source/Runtime/AnimGraphRuntime/Private/PlayMontageCallbackProxy.cpp, строка 133 · function

```
void UPlayMontageCallbackProxy::UnbindDelegates()
```

AST · строки 133–140

```
135 Если (UAnimInstance* AnimInstance = AnimInstancePtr.Get())
137   Вызывает AnimInstance->OnPlayMontageNotifyBegin.RemoveDynamic(this, &UPlayMontageCallbackProxy::OnNotifyBeginReceived)
138   Вызывает AnimInstance->OnPlayMontageNotifyEnd.RemoveDynamic(this, &UPlayMontageCallbackProxy::OnNotifyEndReceived)
```

<a id="sym-1164939"></a>

## UPlayMontageCallbackProxy::BeginDestroy

Source/Runtime/AnimGraphRuntime/Private/PlayMontageCallbackProxy.cpp, строка 142 · function

```
void UPlayMontageCallbackProxy::BeginDestroy()
```

AST · строки 142–147

```
144 Вызывает UnbindDelegates()
146 Вызывает Super::BeginDestroy()
```

<a id="sym-1164940"></a>

## FRBFInterpolatorBase::SetUpperKernel

Source/Runtime/AnimGraphRuntime/Private/RBF/RBFInterpolator.cpp, строка 24 · function

```
PRAGMA_DEFAULT_VISIBILITY_START THIRD_PARTY_INCLUDES_START THIRD_PARTY_INCLUDES_END PRAGMA_DEFAULT_VISIBILITY_END bool FRBFInterpolatorBase::SetUpperKernel(const TArrayView<float> & UpperKernel,int32 Size)
```

AST с фрагментами · строки 24–93

```
29 Объявляет — using namespace Eigen;
31 Объявляет — bool bSuccess = false;
38 Вызывает Coeffs.Init(0.0f, Size * Size)
40 Операция — UE_AUTORTFM_OPEN { MatrixXf FullKernel; // Construct the full kernel from the upper half calculated in the templated // portion. FullKernel = MatrixXf::Identity(Size, Size)
48 Цикл — for (int32 c = 0, i = 0; i < Size; i++)
50   Цикл — for (int32 j = i; j < Size; j++)
52     Записывает в FullKernel(i, j) значение FullKernel(j, i) = UpperKernel[c++]
81 Объявляет — Map<MatrixXf> Result(Coeffs.GetData(), Size, Size);
84 Объявляет — float Det = FullKernel.determinant();
85 Если (!FMath::IsNearlyZero(Det))
87   Записывает в Result значение FullKernel.inverse()
88   Записывает в bSuccess значение true
```

<a id="sym-1164941"></a>

## FRBFEntry::AsRotator

Source/Runtime/AnimGraphRuntime/Private/RBF/RBFSolver.cpp, строка 21 · function

```
FRotator FRBFEntry::AsRotator(int32 Index) const
```

AST · строки 21–34

```
23 Объявляет — FRotator Result = FRotator::ZeroRotator;
25 Объявляет — const int32 BaseIndex = Index * 3;
27 Если (Values.Num() >= BaseIndex + 3)
29   Записывает в Result.Roll значение Values[BaseIndex + 0]
30   Записывает в Result.Pitch значение Values[BaseIndex + 1]
31   Записывает в Result.Yaw значение Values[BaseIndex + 2]
33 Возвращает Result
```

<a id="sym-1164942"></a>

## FRBFEntry::AsQuat

Source/Runtime/AnimGraphRuntime/Private/RBF/RBFSolver.cpp, строка 36 · function

```
FQuat FRBFEntry::AsQuat(int32 Index) const
```

AST · строки 36–39

```
38 Возвращает AsRotator(Index).Quaternion()
```

<a id="sym-1164943"></a>

## FRBFEntry::AsVector

Source/Runtime/AnimGraphRuntime/Private/RBF/RBFSolver.cpp, строка 41 · function

```
FVector FRBFEntry::AsVector(int32 Index) const
```

AST · строки 41–44

```
43 Возвращает AsRotator(Index).Vector()
```

<a id="sym-1164944"></a>

## FRBFEntry::AddFromRotator

Source/Runtime/AnimGraphRuntime/Private/RBF/RBFSolver.cpp, строка 48 · function

```
void FRBFEntry::AddFromRotator(const FRotator & InRot)
```

AST · строки 48–55

```
50 Объявляет — const int32 BaseIndex = Values.AddUninitialized(3);
52 Записывает в Values[BaseIndex + 0] значение static_cast<float>(InRot.Roll)
53 Записывает в Values[BaseIndex + 1] значение static_cast<float>(InRot.Pitch)
54 Записывает в Values[BaseIndex + 2] значение static_cast<float>(InRot.Yaw)
```

<a id="sym-1164945"></a>

## FRBFEntry::AddFromVector

Source/Runtime/AnimGraphRuntime/Private/RBF/RBFSolver.cpp, строка 57 · function

```
void FRBFEntry::AddFromVector(const FVector & InVector)
```

AST · строки 57–64

```
59 Объявляет — const int32 BaseIndex = Values.AddUninitialized(3);
61 Записывает в Values[BaseIndex + 0] значение static_cast<float>(InVector.X)
62 Записывает в Values[BaseIndex + 1] значение static_cast<float>(InVector.Y)
63 Записывает в Values[BaseIndex + 2] значение static_cast<float>(InVector.Z)
```

<a id="sym-1164946"></a>

## FRBFParams::FRBFParams

Source/Runtime/AnimGraphRuntime/Private/RBF/RBFSolver.cpp, строка 68 · function

```
FRBFParams::FRBFParams()
```

AST · строки 68–83

```
69 Инициализирует — : TargetDimensions(3) , SolverType(ERBFSolverType::Additive) , Radius(1.f) , bAutomaticRadius(false) , Function(ERBFFunctionType::Gaussian) , DistanceMethod(ERBFDistanceMethod::Euclidean) , TwistAxis(EBoneAxis::BA_X) , WeightThreshold(KINDA_SMALL_NUMBER) , NormalizeMethod(ERBFNormalizeMethod::OnlyNormalizeAboveOne) , MedianReference(FVector(0, 0, 0)) , MedianMin(45.0f) , MedianMax(60.0f)
81 Пустое тело функции.
```

<a id="sym-1164947"></a>

## FRBFParams::GetTwistAxisVector

Source/Runtime/AnimGraphRuntime/Private/RBF/RBFSolver.cpp, строка 85 · function

```
FVector FRBFParams::GetTwistAxisVector() const
```

AST · строки 85–97

```
87 Выбор ветви — switch (TwistAxis)
89   Ветка BA_X
90   Ветка default
91     Возвращает FVector(1.f, 0.f, 0.f)
92   Ветка BA_Y
93     Возвращает FVector(0.f, 1.f, 0.f)
94   Ветка BA_Z
95     Возвращает FVector(0.f, 0.f, 1.f)
```

<a id="sym-1164948"></a>

## GetDistanceBetweenEntries

Source/Runtime/AnimGraphRuntime/Private/RBF/RBFSolver.cpp, строка 103 · function

```
float GetDistanceBetweenEntries(const FRBFEntry & A,const FRBFEntry & B,ERBFDistanceMethod DistanceMetric,const FVector & TwistAxis)
```

AST · строки 103–142

```
110 Вызывает check(A.GetDimensions() == B.GetDimensions())
112 Объявляет — const int32 NumRots = A.GetDimensions() / 3;
113 Объявляет — float TotalDistance = 0.0f;
115 Цикл — for (int32 i = 0; i < NumRots; i++)
117   Объявляет — float Distance = 0.0f;
118   Выбор ветви — switch (DistanceMetric)
120     Ветка ERBFDistanceMethod::Euclidean
121       Записывает в Distance значение static_cast<float>(RBFDistanceMetric::Euclidean(A.AsRotator(i), B.AsRotator(i)))
122       Выходит из ближайшего цикла или switch — break;
124     Ветка ERBFDistanceMethod::Quaternion
125       Записывает в Distance значение static_cast<float>(RBFDistanceMetric::ArcLength(A.AsQuat(i), B.AsQuat(i)))
126       Выходит из ближайшего цикла или switch — break;
128     Ветка ERBFDistanceMethod::SwingAngle
129     Ветка ERBFDistanceMethod::DefaultMethod
130       Обновляет Distance операцией += с static_cast<float>(RBFDistanceMetric::SwingAngle(A.AsQuat(i), B.AsQuat(i), TwistAxis))
131       Выходит из ближайшего цикла или switch — break;
133     Ветка ERBFDistanceMethod::TwistAngle
134       Обновляет Distance операцией += с static_cast<float>(RBFDistanceMetric::TwistAngle(A.AsQuat(i), B.AsQuat(i), TwistAxis))
135       Выходит из ближайшего цикла или switch — break;
138   Обновляет TotalDistance операцией += с FMath::Square(Distance)
141 Возвращает FMath::Sqrt(TotalDistance)
```

<a id="sym-1164949"></a>

## FRBFSolver::FindDistanceBetweenEntries

Source/Runtime/AnimGraphRuntime/Private/RBF/RBFSolver.cpp, строка 145 · function

```
float FRBFSolver::FindDistanceBetweenEntries(const FRBFEntry & A,const FRBFEntry & B,const FRBFParams & Params,ERBFDistanceMethod OverrideMethod)
```

AST · строки 145–151

```
147 Объявляет — ERBFDistanceMethod DistanceMethod = OverrideMethod == ERBFDistanceMethod::DefaultMethod ? Params.DistanceMethod : OverrideMethod;
149 Объявляет — float Distance = GetDistanceBetweenEntries(A, B, DistanceMethod, Params.GetTwistAxisVector());
150 Возвращает FMath::RadiansToDegrees(Distance)
```

<a id="sym-1164950"></a>

## GetWeightedValue

Source/Runtime/AnimGraphRuntime/Private/RBF/RBFSolver.cpp, строка 155 · function

```
float GetWeightedValue(float Value,float KernelWidth,ERBFFunctionType FalloffFunctionType,bool bBackCompFix=false)
```

AST · строки 155–215

```
162 Если (ensure(Value >= 0.0f))
164   Выбор ветви — switch (FalloffFunctionType)
166     Ветка ERBFFunctionType::Linear
167     Ветка ERBFFunctionType::DefaultFunction
168     Ветка default
169       Если (bBackCompFix)
173         Возвращает FMath::Max(1.0f - Value, 0.0f)
175       Иначе
177         Возвращает RBFKernel::Linear(Value, KernelWidth)
180     Ветка ERBFFunctionType::Gaussian
181       Если (bBackCompFix)
185         Возвращает FMath::Exp(-Value * Value)
187       Иначе
189         Возвращает RBFKernel::Gaussian(Value, KernelWidth)
192     Ветка ERBFFunctionType::Exponential
193       Если (bBackCompFix)
197         Возвращает 1.f / FMath::Exp(Value)
199       Иначе
201         Возвращает RBFKernel::Exponential(Value, KernelWidth)
204     Ветка ERBFFunctionType::Cubic
205       Возвращает RBFKernel::Cubic(Value, KernelWidth)
207     Ветка ERBFFunctionType::Quintic
208       Возвращает RBFKernel::Quintic(Value, KernelWidth)
211 Иначе
213   Возвращает 0.0f
```

<a id="sym-1164951"></a>

## GetOptimalKernelWidth

Source/Runtime/AnimGraphRuntime/Private/RBF/RBFSolver.cpp, строка 217 · function

```
float GetOptimalKernelWidth(const FRBFParams & Params,const FVector & TwistAxis,const TArrayView<FRBFEntry> & Targets)
```

AST · строки 217–239

```
223 Объявляет — float Sum = 0.0f;
224 Объявляет — int Count = 0;
226 Перебор — for (const FRBFEntry& A : Targets)
228   Перебор — for (const FRBFEntry& B : Targets)
230     Если (&A != &B)
232       Обновляет Sum операцией += с GetDistanceBetweenEntries(A, B, Params.DistanceMethod, TwistAxis)
233       Операция — Count++
238 Возвращает Sum / float(Count)
```

<a id="sym-1164952"></a>

## InterpolativeWeightFunction

Source/Runtime/AnimGraphRuntime/Private/RBF/RBFSolver.cpp, строка 241 · function

```
auto InterpolativeWeightFunction(const FRBFParams & Params,const TArrayView<FRBFEntry> & Targets)
```

AST · строки 241–262

```
246 Объявляет — FVector TwistAxis = Params.GetTwistAxisVector();
248 Объявляет — float KernelWidth;
249 Если (Params.bAutomaticRadius)
251   Записывает в KernelWidth значение GetOptimalKernelWidth(Params, TwistAxis, Targets)
253 Иначе
255   Записывает в KernelWidth значение FMath::DegreesToRadians(Params.Radius)
258 Возвращает [KernelWidth, TwistAxis, &Params](const FRBFEntry& A, const FRBFEntry& B) { float Distance = GetDistanceBetweenEntries(A, B, Params.DistanceMethod, TwistAxis); return GetWeightedValue(Distance, KernelWidth, Params.Function); }
```

<a id="sym-1164953"></a>

## InterpolativeWeightFunction::__anonb29e305b0102

Source/Runtime/AnimGraphRuntime/Private/RBF/RBFSolver.cpp, строка 258 · function

```
InterpolativeWeightFunction::__anonb29e305b0102(const FRBFEntry& A, const FRBFEntry& B)
```

Лямбда AST · строки 258–261

```
258 Захват лямбды — [KernelWidth, TwistAxis, &Params]
259 Объявляет — float Distance = GetDistanceBetweenEntries(A, B, Params.DistanceMethod, TwistAxis);
260 Возвращает GetWeightedValue(Distance, KernelWidth, Params.Function)
```

<a id="sym-1164954"></a>

## ValidateInterpolative

Source/Runtime/AnimGraphRuntime/Private/RBF/RBFSolver.cpp, строка 264 · function

```
bool ValidateInterpolative(const FRBFParams & Params,const TArray<FRBFTarget> & Targets,TArray<int> & InvalidTargets)
```

AST · строки 264–293

```
270 Объявляет — TArray<FRBFEntry> EntryTargets;
271 Перебор — for (const auto& T : Targets)
272   Вызывает EntryTargets.Add(T)
274 Объявляет — TArray<TTuple<int, int>> InvalidPairs;
275 Объявляет — TSet<int> InvalidTargetSet;
277 Вызывает InvalidTargets.Empty()
278 Если (TRBFInterpolator<FRBFEntry>::GetIdenticalNodePairs(EntryTargets, InterpolativeWeightFunction(Params, EntryTargets), InvalidPairs))
282   Перебор — for (const auto& IP : InvalidPairs)
283     Вызывает InvalidTargetSet.Add(IP.Get<1>())
285   Перебор — for (const auto& IT : InvalidTargetSet)
286     Вызывает InvalidTargets.Add(IT)
289   Вызывает InvalidTargets.Sort()
292 Возвращает InvalidTargets.Num() == 0
```

<a id="sym-1164955"></a>

## FRBFSolver::ValidateTargets

Source/Runtime/AnimGraphRuntime/Private/RBF/RBFSolver.cpp, строка 295 · function

```
bool FRBFSolver::ValidateTargets(const FRBFParams & Params,const TArray<FRBFTarget> & Targets,TArray<int> & InvalidTargets)
```

AST · строки 295–311

```
301 Выбор ветви — switch (Params.SolverType)
303   Ветка ERBFSolverType::Additive
304   Ветка default
306     Возвращает true
308   Ветка ERBFSolverType::Interpolative
309     Возвращает ValidateInterpolative(Params, Targets, InvalidTargets)
```

<a id="sym-1164956"></a>

## SolveAdditive

Source/Runtime/AnimGraphRuntime/Private/RBF/RBFSolver.cpp, строка 314 · function

```
void SolveAdditive(const FRBFParams & Params,const TArray<FRBFTarget> & Targets,const FRBFEntry & Input,float * AllWeights)
```

AST · строки 314–345

```
322 Цикл — for (int32 TargetIdx = 0; TargetIdx < Targets.Num(); TargetIdx++)
324   Объявляет — const FRBFTarget& Target = Targets[TargetIdx];
325   Объявляет — ERBFFunctionType FunctionType = Target.FunctionType == ERBFFunctionType::DefaultFunction ? Params.Function : Target.FunctionType;
328   Объявляет — const float Distance = FRBFSolver::FindDistanceBetweenEntries(Target, Input, Params, Target.DistanceMethod);
329   Объявляет — const float Scaling = FRBFSolver::GetRadiusForTarget(Target, Params);
330   Объявляет — const float X = Distance / Scaling;
334   Объявляет — float Weight = GetWeightedValue(X, 1.0f, FunctionType, /*BackCompFix=*/ true);
337   Если (Target.bApplyCustomCurve)
339     Записывает в Weight значение Target.CustomCurve.Eval(Weight, Weight)
343   Записывает в AllWeights[TargetIdx] значение Weight
```

<a id="sym-1164957"></a>

## FRBFSolver::InitSolver

Source/Runtime/AnimGraphRuntime/Private/RBF/RBFSolver.cpp, строка 347 · function

```
TSharedPtr<const FRBFSolverData> FRBFSolver::InitSolver(const FRBFParams & Params,const TArray<FRBFTarget> & Targets)
```

AST · строки 347–362

```
349 Объявляет — FRBFSolverData* InitData = new FRBFSolverData;
351 Записывает в InitData->Params значение Params
353 Если (Params.SolverType == ERBFSolverType::Interpolative)
355   Перебор — for (const FRBFTarget& T : Targets)
356     Вызывает InitData->EntryTargets.Add(T)
358   Записывает в InitData->Rbf значение TRBFInterpolator<FRBFEntry>(InitData->EntryTargets, InterpolativeWeightFunction(Params, InitData->EntryTargets))
361 Возвращает TSharedPtr<const FRBFSolverData>(InitData)
```

<a id="sym-1164958"></a>

## FRBFSolver::IsSolverDataValid

Source/Runtime/AnimGraphRuntime/Private/RBF/RBFSolver.cpp, строка 365 · function

```
bool FRBFSolver::IsSolverDataValid(const FRBFSolverData & SolverData,const FRBFParams & Params,const TArray<FRBFTarget> & Targets)
```

AST · строки 365–394

```
367 Если (SolverData.EntryTargets.Num() != Targets.Num())
368   Возвращает false
370 Цикл — for (int32 i = 0; i < Targets.Num(); i++)
372   Объявляет — const TArray<float>& ValuesA = Targets[i].Values;
373   Объявляет — const TArray<float>& ValuesB = SolverData.EntryTargets[i].Values;
375   Если (ValuesA.Num() != ValuesB.Num())
377     Возвращает false
380   Цикл — for (int j = 0; j < ValuesA.Num(); j++)
382     Если (!FMath::IsNearlyEqualByULP(ValuesA[j], ValuesB[j]))
384       Возвращает false
389 Возвращает SolverData.Params.SolverType == Params.SolverType && FMath::IsNearlyEqualByULP(SolverData.Params.Radius, Params.Radius) && SolverData.Params.Function == Params.Function && SolverData.Params.DistanceMethod == Params.DistanceMethod && SolverData.Params.TwistAxis == Params.TwistAxis
```

<a id="sym-1164959"></a>

## FRBFSolver::Solve

Source/Runtime/AnimGraphRuntime/Private/RBF/RBFSolver.cpp, строка 397 · function

```
void FRBFSolver::Solve(const FRBFSolverData & SolverData,const FRBFParams & Params,const TArray<FRBFTarget> & Targets,const FRBFEntry & Input,TArray<FRBFOutputWeight> & OutputWeights)
```

AST · строки 397–503

```
405 Если (!ensure(Params.TargetDimensions == Input.GetDimensions()))
407   Завершает вызов без значения
410 Объявляет — TArray<float, TMemStackAllocator<>> AllWeights;
411 Вызывает AllWeights.AddZeroed(Targets.Num())
413 Выбор ветви — switch (SolverData.Params.SolverType)
415   Ветка ERBFSolverType::Additive
416   Ветка default
417     Вызывает SolveAdditive(Params, Targets, Input, AllWeights.GetData())
418     Выходит из ближайшего цикла или switch — break;
420   Ветка ERBFSolverType::Interpolative
422     Вызывает SolverData.Rbf.Interpolate(AllWeights, Input)
425     Цикл — for (int32 i = 0; i < Targets.Num(); i++)
427       Обновляет AllWeights[i] операцией *= с Targets[i].ScaleFactor
429     Выходит из ближайшего цикла или switch — break;
433 Объявляет — float TotalWeight = 0.f;
434 Перебор — for (float Weight : AllWeights)
436   Обновляет TotalWeight операцией += с Weight
440 Если (TotalWeight > KINDA_SMALL_NUMBER)
442   Объявляет — float WeightScale = 1.f;
443   Если (TotalWeight > 1.f)
445     Записывает в WeightScale значение 1.f / TotalWeight
447   Иначе
449     Выбор ветви — switch (Params.NormalizeMethod)
451       Ветка ERBFNormalizeMethod::OnlyNormalizeAboveOne
453         Выходит из ближайшего цикла или switch — break;
455       Ветка ERBFNormalizeMethod::AlwaysNormalize
457         Записывает в WeightScale значение 1.f / TotalWeight
458         Выходит из ближайшего цикла или switch — break;
460       Ветка ERBFNormalizeMethod::NormalizeWithinMedian
462         Если (Params.MedianMax < Params.MedianMin)
464           Выходит из ближайшего цикла или switch — break;
467         Объявляет — FRBFEntry MedianEntry;
468         Цикл с условием — while (Input.GetDimensions() > MedianEntry.GetDimensions())
470           Вызывает MedianEntry.AddFromVector(Params.MedianReference)
473         Объявляет — float MedianDistance = FindDistanceBetweenEntries(Input, MedianEntry, Params);
474         Если (MedianDistance > Params.MedianMax)
476           Выходит из ближайшего цикла или switch — break;
478         Если (MedianDistance <= Params.MedianMin)
480           Записывает в WeightScale значение 1.f / TotalWeight
481           Выходит из ближайшего цикла или switch — break;
484         Объявляет — float Bias = FMath::Clamp<float>((MedianDistance - Params.MedianMin) / (Params.MedianMax - Params.MedianMin), 0.f, 1.f);
485         Записывает в WeightScale значение FMath::Lerp<float>(1.f / TotalWeight, 1.f, Bias)
486         Выходит из ближайшего цикла или switch — break;
492   Цикл — for (int32 TargetIdx = 0; TargetIdx < Targets.Num(); TargetIdx++)
494     Объявляет — float NormalizedWeight = AllWeights[TargetIdx] * WeightScale;
497     Если (NormalizedWeight > Params.WeightThreshold)
499       Вызывает OutputWeights.Add(FRBFOutputWeight(TargetIdx, NormalizedWeight))
```

<a id="sym-1164960"></a>

## FRBFSolver::FindTargetNeighbourDistances

Source/Runtime/AnimGraphRuntime/Private/RBF/RBFSolver.cpp, строка 506 · function

```
bool FRBFSolver::FindTargetNeighbourDistances(const FRBFParams & Params,const TArray<FRBFTarget> & Targets,TArray<float> & NeighbourDists)
```

AST · строки 506–541

```
508 Объявляет — const int32 NumTargets = Targets.Num();
510 Вызывает NeighbourDists.Empty()
511 Вызывает NeighbourDists.AddZeroed(NumTargets)
513 Если (NumTargets > 1)
516   Цикл — for (int32 TargetIdx = 0; TargetIdx < NumTargets; TargetIdx++)
518     Объявляет — float& NearestDist = NeighbourDists[TargetIdx];
519     Записывает в NearestDist значение BIG_NUMBER
521     Цикл — for (int32 OtherTargetIdx = 0; OtherTargetIdx < NumTargets; OtherTargetIdx++)
523       Если (OtherTargetIdx != TargetIdx)
526         Объявляет — float Dist = FindDistanceBetweenEntries(Targets[TargetIdx], Targets[OtherTargetIdx], Params, Targets[TargetIdx].DistanceMethod);
527         Записывает в NearestDist значение FMath::Min(Dist, NearestDist)
532     Записывает в NearestDist значение FMath::Max(NearestDist, KINDA_SMALL_NUMBER)
535   Возвращает true
537 Иначе
539   Возвращает false
```

<a id="sym-1164961"></a>

## FRBFSolver::GetRadiusForTarget

Source/Runtime/AnimGraphRuntime/Private/RBF/RBFSolver.cpp, строка 543 · function

```
float FRBFSolver::GetRadiusForTarget(const FRBFTarget & Target,const FRBFParams & Params)
```

AST · строки 543–552

```
545 Объявляет — float Radius = Params.Radius;
546 Если (Params.SolverType == ERBFSolverType::Additive)
548   Обновляет Radius операцией *= с Target.ScaleFactor
551 Возвращает FMath::Max(Radius, KINDA_SMALL_NUMBER)
```

<a id="sym-1164962"></a>

## FRBFSolver::GetOptimalRadiusForTargets

Source/Runtime/AnimGraphRuntime/Private/RBF/RBFSolver.cpp, строка 555 · function

```
float FRBFSolver::GetOptimalRadiusForTargets(const FRBFParams & Params,const TArray<FRBFTarget> & Targets)
```

AST · строки 555–567

```
557 Объявляет — TArray<FRBFEntry, TMemStackAllocator<>> EntryTargets;
558 Вызывает EntryTargets.Reset(Targets.Num())
559 Перебор — for (const auto& T : Targets)
560   Вызывает EntryTargets.Add(T)
562 Объявляет — FVector TwistAxis = Params.GetTwistAxisVector();
564 Объявляет — float KernelWidth = GetOptimalKernelWidth(Params, TwistAxis, EntryTargets);
566 Возвращает FMath::RadiansToDegrees(KernelWidth)
```

<a id="sym-1164963"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/AnimGraphRuntime/Private/SequenceEvaluatorLibrary.cpp, строка 13 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogSequenceEvaluatorLibrary,Verbose,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1164964"></a>

## USequenceEvaluatorLibrary::ConvertToSequenceEvaluator

Source/Runtime/AnimGraphRuntime/Private/SequenceEvaluatorLibrary.cpp, строка 15 · function

```
FSequenceEvaluatorReference USequenceEvaluatorLibrary::ConvertToSequenceEvaluator(const FAnimNodeReference & Node,EAnimNodeReferenceConversionResult & Result)
```

AST · строки 15–18

```
17 Возвращает FAnimNodeReference::ConvertToType<FSequenceEvaluatorReference>(Node, Result)
```

<a id="sym-1164965"></a>

## USequenceEvaluatorLibrary::SetExplicitTime

Source/Runtime/AnimGraphRuntime/Private/SequenceEvaluatorLibrary.cpp, строка 20 · function

```
FSequenceEvaluatorReference USequenceEvaluatorLibrary::SetExplicitTime(const FSequenceEvaluatorReference & SequenceEvaluator,float Time)
```

AST · строки 20–33

```
22 Вызывает SequenceEvaluator.CallAnimNodeFunction<FAnimNode_SequenceEvaluator>( TEXT("SetExplicitTime"), [Time](FAnimNode_SequenceEvaluator& InSequenceEvaluator) { if(!InSequenceEvaluator.SetExplicitTime(Time)) { UE_LOGF(LogSequenceEvaluatorLibrary, Warning, "Could not set explicit time on sequence evaluator, value is not dynamic. Set it as Always Dynamic."); } })
32 Возвращает SequenceEvaluator
```

<a id="sym-1164966"></a>

## USequenceEvaluatorLibrary::SetExplicitTime::__anon949a205e0102

Source/Runtime/AnimGraphRuntime/Private/SequenceEvaluatorLibrary.cpp, строка 25 · function

```
USequenceEvaluatorLibrary::SetExplicitTime::__anon949a205e0102(FAnimNode_SequenceEvaluator& InSequenceEvaluator)
```

Лямбда AST · строки 25–30

```
24 Захват лямбды — [Time]
26 Если (!InSequenceEvaluator.SetExplicitTime(Time))
28   Вызывает UE_LOGF(LogSequenceEvaluatorLibrary, Warning, "Could not set explicit time on sequence evaluator, value is not dynamic. Set it as Always Dynamic.")
```

<a id="sym-1164967"></a>

## USequenceEvaluatorLibrary::SetExplicitFrame

Source/Runtime/AnimGraphRuntime/Private/SequenceEvaluatorLibrary.cpp, строка 35 · function

```
FSequenceEvaluatorReference USequenceEvaluatorLibrary::SetExplicitFrame(const FSequenceEvaluatorReference & SequenceEvaluator,int32 Frame)
```

AST · строки 35–48

```
37 Вызывает SequenceEvaluator.CallAnimNodeFunction<FAnimNode_SequenceEvaluator>( TEXT("SetExplicitTime"), [Frame](FAnimNode_SequenceEvaluator& InSequenceEvaluator) { if(!InSequenceEvaluator.SetExplicitFrame(Frame)) { UE_LOGF(LogSequenceEvaluatorLibrary, Warning, "Could not set explicit frame on sequence evaluator, value is not dynamic. Set it as Always Dynamic."); } })
47 Возвращает SequenceEvaluator
```

<a id="sym-1164968"></a>

## USequenceEvaluatorLibrary::SetExplicitFrame::__anon949a205e0202

Source/Runtime/AnimGraphRuntime/Private/SequenceEvaluatorLibrary.cpp, строка 40 · function

```
USequenceEvaluatorLibrary::SetExplicitFrame::__anon949a205e0202(FAnimNode_SequenceEvaluator& InSequenceEvaluator)
```

Лямбда AST · строки 40–45

```
39 Захват лямбды — [Frame]
41 Если (!InSequenceEvaluator.SetExplicitFrame(Frame))
43   Вызывает UE_LOGF(LogSequenceEvaluatorLibrary, Warning, "Could not set explicit frame on sequence evaluator, value is not dynamic. Set it as Always Dynamic.")
```

<a id="sym-1164969"></a>

## USequenceEvaluatorLibrary::AdvanceTime

Source/Runtime/AnimGraphRuntime/Private/SequenceEvaluatorLibrary.cpp, строка 50 · function

```
FSequenceEvaluatorReference USequenceEvaluatorLibrary::AdvanceTime(const FAnimUpdateContext & UpdateContext,const FSequenceEvaluatorReference & SequenceEvaluator,float PlayRate)
```

AST · строки 50–73

```
52 Вызывает SequenceEvaluator.CallAnimNodeFunction<FAnimNode_SequenceEvaluator>( TEXT("AdvanceTime"), [&UpdateContext, PlayRate](FAnimNode_SequenceEvaluator& InSequenceEvaluator) { if (const FAnimationUpdateContext* AnimationUpdateContext = UpdateContext.GetContext()) { float ExplicitTime = InSequenceEvaluator.GetExplicitTime(); FAnimationRuntime::AdvanceTime(InSequenceEvaluator.IsLooping(), AnimationUpdateContext->GetDeltaTime() * PlayRate, ExplicitTime, InSequenceEvaluator.GetCurrentAssetLength()); if (!InSequenceEvaluator.SetExplicitTime(ExplicitTime)) { UE_LOGF(LogSequenceEvaluatorLibrary, Warning, "Could not advance time on sequence evaluator, ExplicitTime is not dynamic. Set it as Always Dynamic."); } } else { UE_LOGF(LogSequenceEvaluatorLibrary, Warning, "AdvanceTime called with invalid context"); } })
72 Возвращает SequenceEvaluator
```

<a id="sym-1164970"></a>

## USequenceEvaluatorLibrary::AdvanceTime::__anon949a205e0302

Source/Runtime/AnimGraphRuntime/Private/SequenceEvaluatorLibrary.cpp, строка 55 · function

```
USequenceEvaluatorLibrary::AdvanceTime::__anon949a205e0302(FAnimNode_SequenceEvaluator& InSequenceEvaluator)
```

Лямбда AST · строки 55–70

```
54 Захват лямбды — [&UpdateContext, PlayRate]
56 Если (const FAnimationUpdateContext* AnimationUpdateContext = UpdateContext.GetContext())
58   Объявляет — float ExplicitTime = InSequenceEvaluator.GetExplicitTime();
59   Вызывает FAnimationRuntime::AdvanceTime(InSequenceEvaluator.IsLooping(), AnimationUpdateContext->GetDeltaTime() * PlayRate, ExplicitTime, InSequenceEvaluator.GetCurrentAssetLength())
61   Если (!InSequenceEvaluator.SetExplicitTime(ExplicitTime))
63     Вызывает UE_LOGF(LogSequenceEvaluatorLibrary, Warning, "Could not advance time on sequence evaluator, ExplicitTime is not dynamic. Set it as Always Dynamic.")
66 Иначе
68   Вызывает UE_LOGF(LogSequenceEvaluatorLibrary, Warning, "AdvanceTime called with invalid context")
```

<a id="sym-1164971"></a>

## USequenceEvaluatorLibrary::SetSequence

Source/Runtime/AnimGraphRuntime/Private/SequenceEvaluatorLibrary.cpp, строка 75 · function

```
FSequenceEvaluatorReference USequenceEvaluatorLibrary::SetSequence(const FSequenceEvaluatorReference & SequenceEvaluator,UAnimSequenceBase * Sequence)
```

AST · строки 75–88

```
77 Вызывает SequenceEvaluator.CallAnimNodeFunction<FAnimNode_SequenceEvaluator>( TEXT("SetSequence"), [Sequence](FAnimNode_SequenceEvaluator& InSequenceEvaluator) { if(!InSequenceEvaluator.SetSequence(Sequence)) { UE_LOGF(LogSequenceEvaluatorLibrary, Warning, "Could not set sequence on sequence evaluator, value is not dynamic. Set it as Always Dynamic."); } })
87 Возвращает SequenceEvaluator
```

<a id="sym-1164972"></a>

## USequenceEvaluatorLibrary::SetSequence::__anon949a205e0402

Source/Runtime/AnimGraphRuntime/Private/SequenceEvaluatorLibrary.cpp, строка 80 · function

```
USequenceEvaluatorLibrary::SetSequence::__anon949a205e0402(FAnimNode_SequenceEvaluator& InSequenceEvaluator)
```

Лямбда AST · строки 80–85

```
79 Захват лямбды — [Sequence]
81 Если (!InSequenceEvaluator.SetSequence(Sequence))
83   Вызывает UE_LOGF(LogSequenceEvaluatorLibrary, Warning, "Could not set sequence on sequence evaluator, value is not dynamic. Set it as Always Dynamic.")
```

<a id="sym-1164973"></a>

## USequenceEvaluatorLibrary::SetSequenceWithInertialBlending

Source/Runtime/AnimGraphRuntime/Private/SequenceEvaluatorLibrary.cpp, строка 90 · function

```
FSequenceEvaluatorReference USequenceEvaluatorLibrary::SetSequenceWithInertialBlending(const FAnimUpdateContext & UpdateContext,const FSequenceEvaluatorReference & SequenceEvaluator,UAnimSequenceBase * Sequence,float BlendTime)
```

AST · строки 90–128

```
92 Вызывает SequenceEvaluator.CallAnimNodeFunction<FAnimNode_SequenceEvaluator>( TEXT("SetSequenceWithInterialBlending"), [Sequence, &UpdateContext, BlendTime](FAnimNode_SequenceEvaluator& InSequenceEvaluator) { const UAnimSequenceBase* CurrentSequence = InSequenceEvaluator.GetSequence(); const bool bAnimSequenceChanged = (CurrentSequence != Sequence); if(!InSequenceEvaluator.SetSequence(Sequence)) { UE_LOGF(LogSequenceEvaluatorLibrary, Warning, "Could not set sequence on sequence evaluator, value is not dynamic. Set it as Always Dynamic."); } if(bAnimSequenceChanged && BlendTime > 0.0f) { if (const FAnimationUpdateContext* AnimationUpdateContext = UpdateContext.GetContext()) { if (UE::Anim::IInertializationRequester* InertializationRequester = AnimationUpdateContext->GetMessage<UE::Anim::IInertializationRequester>()) { FInertializationRequest Request; Request.Duration = BlendTime; #if ANIM_TRACE_ENABLED Request.NodeId = AnimationUpdateContext->GetCurrentNodeId(); Request.AnimInstance = AnimationUpdateContext->AnimInstanceProxy->GetAnimInstanceObject(); #endif InertializationRequester->RequestInertialization(Request); } } else { UE_LOGF(LogSequenceEvaluatorLibrary, Warning, "SetSequenceWithInterialBlending called with invalid context"); } } })
127 Возвращает SequenceEvaluator
```

<a id="sym-1164974"></a>

## USequenceEvaluatorLibrary::SetSequenceWithInertialBlending::__anon949a205e0502

Source/Runtime/AnimGraphRuntime/Private/SequenceEvaluatorLibrary.cpp, строка 95 · function

```
USequenceEvaluatorLibrary::SetSequenceWithInertialBlending::__anon949a205e0502(FAnimNode_SequenceEvaluator& InSequenceEvaluator)
```

Лямбда AST · строки 95–125

```
94 Захват лямбды — [Sequence, &UpdateContext, BlendTime]
96 Объявляет — const UAnimSequenceBase* CurrentSequence = InSequenceEvaluator.GetSequence();
97 Объявляет — const bool bAnimSequenceChanged = (CurrentSequence != Sequence);
99 Если (!InSequenceEvaluator.SetSequence(Sequence))
101   Вызывает UE_LOGF(LogSequenceEvaluatorLibrary, Warning, "Could not set sequence on sequence evaluator, value is not dynamic. Set it as Always Dynamic.")
104 Если (bAnimSequenceChanged && BlendTime > 0.0f)
106   Если (const FAnimationUpdateContext* AnimationUpdateContext = UpdateContext.GetContext())
108     Если (UE::Anim::IInertializationRequester* InertializationRequester = AnimationUpdateContext->GetMessage<UE::Anim::IInertializationRequester>())
110       Объявляет — FInertializationRequest Request;
111       Записывает в Request.Duration значение BlendTime
112       Ветка препроцессора — #if ANIM_TRACE_ENABLED
113         Записывает в Request.NodeId значение AnimationUpdateContext->GetCurrentNodeId()
114         Записывает в Request.AnimInstance значение AnimationUpdateContext->AnimInstanceProxy->GetAnimInstanceObject()
117       Вызывает InertializationRequester->RequestInertialization(Request)
120   Иначе
122     Вызывает UE_LOGF(LogSequenceEvaluatorLibrary, Warning, "SetSequenceWithInterialBlending called with invalid context")
```

<a id="sym-1164975"></a>

## USequenceEvaluatorLibrary::GetAccumulatedTime

Source/Runtime/AnimGraphRuntime/Private/SequenceEvaluatorLibrary.cpp, строка 130 · function

```
float USequenceEvaluatorLibrary::GetAccumulatedTime(const FSequenceEvaluatorReference & SequenceEvaluator)
```

AST · строки 130–141

```
132 Объявляет — float OutAccumulatedTime = 0.0f;
133 Вызывает SequenceEvaluator.CallAnimNodeFunction<FAnimNode_SequenceEvaluator>( TEXT("GetAccumulatedTime"), [&OutAccumulatedTime](FAnimNode_SequenceEvaluator& InSequenceEvaluator) { OutAccumulatedTime = InSequenceEvaluator.GetAccumulatedTime(); })
140 Возвращает OutAccumulatedTime
```

<a id="sym-1164976"></a>

## USequenceEvaluatorLibrary::GetAccumulatedTime::__anon949a205e0602

Source/Runtime/AnimGraphRuntime/Private/SequenceEvaluatorLibrary.cpp, строка 136 · function

```
USequenceEvaluatorLibrary::GetAccumulatedTime::__anon949a205e0602(FAnimNode_SequenceEvaluator& InSequenceEvaluator)
```

Лямбда AST · строки 136–138

```
135 Захват лямбды — [&OutAccumulatedTime]
137 Записывает в OutAccumulatedTime значение InSequenceEvaluator.GetAccumulatedTime()
```

<a id="sym-1164977"></a>

## USequenceEvaluatorLibrary::GetSequence

Source/Runtime/AnimGraphRuntime/Private/SequenceEvaluatorLibrary.cpp, строка 143 · function

```
UAnimSequenceBase * USequenceEvaluatorLibrary::GetSequence(const FSequenceEvaluatorReference & SequenceEvaluator)
```

AST · строки 143–154

```
145 Объявляет — UAnimSequenceBase* OutSequence = nullptr;
146 Вызывает SequenceEvaluator.CallAnimNodeFunction<FAnimNode_SequenceEvaluator>( TEXT("GetAccumulatedTime"), [&OutSequence](FAnimNode_SequenceEvaluator& InSequenceEvaluator) { OutSequence = InSequenceEvaluator.GetSequence(); })
153 Возвращает OutSequence
```

<a id="sym-1164978"></a>

## USequenceEvaluatorLibrary::GetSequence::__anon949a205e0702

Source/Runtime/AnimGraphRuntime/Private/SequenceEvaluatorLibrary.cpp, строка 149 · function

```
USequenceEvaluatorLibrary::GetSequence::__anon949a205e0702(FAnimNode_SequenceEvaluator& InSequenceEvaluator)
```

Лямбда AST · строки 149–151

```
148 Захват лямбды — [&OutSequence]
150 Записывает в OutSequence значение InSequenceEvaluator.GetSequence()
```

<a id="sym-1164979"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/AnimGraphRuntime/Private/SequencePlayerLibrary.cpp, строка 12 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogSequencePlayerLibrary,Verbose,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1164980"></a>

## USequencePlayerLibrary::ConvertToSequencePlayer

Source/Runtime/AnimGraphRuntime/Private/SequencePlayerLibrary.cpp, строка 14 · function

```
FSequencePlayerReference USequencePlayerLibrary::ConvertToSequencePlayer(const FAnimNodeReference & Node,EAnimNodeReferenceConversionResult & Result)
```

AST · строки 14–17

```
16 Возвращает FAnimNodeReference::ConvertToType<FSequencePlayerReference>(Node, Result)
```

<a id="sym-1164981"></a>

## USequencePlayerLibrary::SetAccumulatedTime

Source/Runtime/AnimGraphRuntime/Private/SequencePlayerLibrary.cpp, строка 19 · function

```
FSequencePlayerReference USequencePlayerLibrary::SetAccumulatedTime(const FSequencePlayerReference & SequencePlayer,float Time)
```

AST · строки 19–29

```
21 Вызывает SequencePlayer.CallAnimNodeFunction<FAnimNode_SequencePlayer>( TEXT("SetAccumulatedTime"), [Time](FAnimNode_SequencePlayer& InSequencePlayer) { InSequencePlayer.SetAccumulatedTime(Time); })
28 Возвращает SequencePlayer
```

<a id="sym-1164982"></a>

## USequencePlayerLibrary::SetAccumulatedTime::__anon6a0bfdf80102

Source/Runtime/AnimGraphRuntime/Private/SequencePlayerLibrary.cpp, строка 24 · function

```
USequencePlayerLibrary::SetAccumulatedTime::__anon6a0bfdf80102(FAnimNode_SequencePlayer& InSequencePlayer)
```

Лямбда AST · строки 24–26

```
23 Захват лямбды — [Time]
25 Вызывает InSequencePlayer.SetAccumulatedTime(Time)
```

<a id="sym-1164983"></a>

## USequencePlayerLibrary::SetStartPosition

Source/Runtime/AnimGraphRuntime/Private/SequencePlayerLibrary.cpp, строка 31 · function

```
FSequencePlayerReference USequencePlayerLibrary::SetStartPosition(const FSequencePlayerReference & SequencePlayer,float StartPosition)
```

AST · строки 31–44

```
33 Вызывает SequencePlayer.CallAnimNodeFunction<FAnimNode_SequencePlayer>( TEXT("SetStartPosition"), [StartPosition](FAnimNode_SequencePlayer& InSequencePlayer) { if(!InSequencePlayer.SetStartPosition(StartPosition)) { UE_LOGF(LogSequencePlayerLibrary, Warning, "Could not set start position on sequence player, value is not dynamic. Set it as Always Dynamic."); } })
43 Возвращает SequencePlayer
```

<a id="sym-1164984"></a>

## USequencePlayerLibrary::SetStartPosition::__anon6a0bfdf80202

Source/Runtime/AnimGraphRuntime/Private/SequencePlayerLibrary.cpp, строка 36 · function

```
USequencePlayerLibrary::SetStartPosition::__anon6a0bfdf80202(FAnimNode_SequencePlayer& InSequencePlayer)
```

Лямбда AST · строки 36–41

```
35 Захват лямбды — [StartPosition]
37 Если (!InSequencePlayer.SetStartPosition(StartPosition))
39   Вызывает UE_LOGF(LogSequencePlayerLibrary, Warning, "Could not set start position on sequence player, value is not dynamic. Set it as Always Dynamic.")
```

<a id="sym-1164985"></a>

## USequencePlayerLibrary::SetPlayRate

Source/Runtime/AnimGraphRuntime/Private/SequencePlayerLibrary.cpp, строка 46 · function

```
FSequencePlayerReference USequencePlayerLibrary::SetPlayRate(const FSequencePlayerReference & SequencePlayer,float PlayRate)
```

AST · строки 46–59

```
48 Вызывает SequencePlayer.CallAnimNodeFunction<FAnimNode_SequencePlayer>( TEXT("SetPlayRate"), [PlayRate](FAnimNode_SequencePlayer& InSequencePlayer) { if(!InSequencePlayer.SetPlayRate(PlayRate)) { UE_LOGF(LogSequencePlayerLibrary, Warning, "Could not set play rate on sequence player, value is not dynamic. Set it as Always Dynamic."); } })
58 Возвращает SequencePlayer
```

<a id="sym-1164986"></a>

## USequencePlayerLibrary::SetPlayRate::__anon6a0bfdf80302

Source/Runtime/AnimGraphRuntime/Private/SequencePlayerLibrary.cpp, строка 51 · function

```
USequencePlayerLibrary::SetPlayRate::__anon6a0bfdf80302(FAnimNode_SequencePlayer& InSequencePlayer)
```

Лямбда AST · строки 51–56

```
50 Захват лямбды — [PlayRate]
52 Если (!InSequencePlayer.SetPlayRate(PlayRate))
54   Вызывает UE_LOGF(LogSequencePlayerLibrary, Warning, "Could not set play rate on sequence player, value is not dynamic. Set it as Always Dynamic.")
```

<a id="sym-1164987"></a>

## USequencePlayerLibrary::SetSequence

Source/Runtime/AnimGraphRuntime/Private/SequencePlayerLibrary.cpp, строка 61 · function

```
FSequencePlayerReference USequencePlayerLibrary::SetSequence(const FSequencePlayerReference & SequencePlayer,UAnimSequenceBase * Sequence)
```

AST · строки 61–74

```
63 Вызывает SequencePlayer.CallAnimNodeFunction<FAnimNode_SequencePlayer>( TEXT("SetSequence"), [Sequence](FAnimNode_SequencePlayer& InSequencePlayer) { if(!InSequencePlayer.SetSequence(Sequence)) { UE_LOGF(LogSequencePlayerLibrary, Warning, "Could not set sequence on sequence player, value is not dynamic. Set it as Always Dynamic."); } })
73 Возвращает SequencePlayer
```

<a id="sym-1164988"></a>

## USequencePlayerLibrary::SetSequence::__anon6a0bfdf80402

Source/Runtime/AnimGraphRuntime/Private/SequencePlayerLibrary.cpp, строка 66 · function

```
USequencePlayerLibrary::SetSequence::__anon6a0bfdf80402(FAnimNode_SequencePlayer& InSequencePlayer)
```

Лямбда AST · строки 66–71

```
65 Захват лямбды — [Sequence]
67 Если (!InSequencePlayer.SetSequence(Sequence))
69   Вызывает UE_LOGF(LogSequencePlayerLibrary, Warning, "Could not set sequence on sequence player, value is not dynamic. Set it as Always Dynamic.")
```

<a id="sym-1164989"></a>

## USequencePlayerLibrary::SetSequenceWithInertialBlending

Source/Runtime/AnimGraphRuntime/Private/SequencePlayerLibrary.cpp, строка 76 · function

```
FSequencePlayerReference USequencePlayerLibrary::SetSequenceWithInertialBlending(const FAnimUpdateContext & UpdateContext,const FSequencePlayerReference & SequencePlayer,UAnimSequenceBase * Sequence,float BlendTime)
```

AST · строки 76–114

```
78 Вызывает SequencePlayer.CallAnimNodeFunction<FAnimNode_SequencePlayer>( TEXT("SetSequenceWithInterialBlending"), [Sequence, &UpdateContext, BlendTime](FAnimNode_SequencePlayer& InSequencePlayer) { const UAnimSequenceBase* CurrentSequence = InSequencePlayer.GetSequence(); const bool bAnimSequenceChanged = (CurrentSequence != Sequence); if(!InSequencePlayer.SetSequence(Sequence)) { UE_LOGF(LogSequencePlayerLibrary, Warning, "Could not set sequence on sequence player, value is not dynamic. Set it as Always Dynamic."); } if(bAnimSequenceChanged && BlendTime > 0.0f) { if (const FAnimationUpdateContext* AnimationUpdateContext = UpdateContext.GetContext()) { if (UE::Anim::IInertializationRequester* InertializationRequester = AnimationUpdateContext->GetMessage<UE::Anim::IInertializationRequester>()) { FInertializationRequest Request; Request.Duration = BlendTime; #if ANIM_TRACE_ENABLED Request.NodeId = AnimationUpdateContext->GetCurrentNodeId(); Request.AnimInstance = AnimationUpdateContext->AnimInstanceProxy->GetAnimInstanceObject(); #endif InertializationRequester->RequestInertialization(Request); } } else { UE_LOGF(LogSequencePlayerLibrary, Warning, "SetSequenceWithInertialBlending called with invalid context"); } } })
113 Возвращает SequencePlayer
```

<a id="sym-1164990"></a>

## USequencePlayerLibrary::SetSequenceWithInertialBlending::__anon6a0bfdf80502

Source/Runtime/AnimGraphRuntime/Private/SequencePlayerLibrary.cpp, строка 81 · function

```
USequencePlayerLibrary::SetSequenceWithInertialBlending::__anon6a0bfdf80502(FAnimNode_SequencePlayer& InSequencePlayer)
```

Лямбда AST · строки 81–111

```
80 Захват лямбды — [Sequence, &UpdateContext, BlendTime]
82 Объявляет — const UAnimSequenceBase* CurrentSequence = InSequencePlayer.GetSequence();
83 Объявляет — const bool bAnimSequenceChanged = (CurrentSequence != Sequence);
85 Если (!InSequencePlayer.SetSequence(Sequence))
87   Вызывает UE_LOGF(LogSequencePlayerLibrary, Warning, "Could not set sequence on sequence player, value is not dynamic. Set it as Always Dynamic.")
90 Если (bAnimSequenceChanged && BlendTime > 0.0f)
92   Если (const FAnimationUpdateContext* AnimationUpdateContext = UpdateContext.GetContext())
94     Если (UE::Anim::IInertializationRequester* InertializationRequester = AnimationUpdateContext->GetMessage<UE::Anim::IInertializationRequester>())
96       Объявляет — FInertializationRequest Request;
97       Записывает в Request.Duration значение BlendTime
98       Ветка препроцессора — #if ANIM_TRACE_ENABLED
99         Записывает в Request.NodeId значение AnimationUpdateContext->GetCurrentNodeId()
100         Записывает в Request.AnimInstance значение AnimationUpdateContext->AnimInstanceProxy->GetAnimInstanceObject()
103       Вызывает InertializationRequester->RequestInertialization(Request)
106   Иначе
108     Вызывает UE_LOGF(LogSequencePlayerLibrary, Warning, "SetSequenceWithInertialBlending called with invalid context")
```

<a id="sym-1164991"></a>

## USequencePlayerLibrary::GetSequence

Source/Runtime/AnimGraphRuntime/Private/SequencePlayerLibrary.cpp, строка 116 · function

```
FSequencePlayerReference USequencePlayerLibrary::GetSequence(const FSequencePlayerReference & SequencePlayer,UAnimSequenceBase * & SequenceBase)
```

AST · строки 116–126

```
118 Вызывает SequencePlayer.CallAnimNodeFunction<FAnimNode_SequencePlayer>( TEXT("GetSequence"), [&SequenceBase](FAnimNode_SequencePlayer& InSequencePlayer) { SequenceBase = InSequencePlayer.GetSequence(); })
125 Возвращает SequencePlayer
```

<a id="sym-1164992"></a>

## USequencePlayerLibrary::GetSequence::__anon6a0bfdf80602

Source/Runtime/AnimGraphRuntime/Private/SequencePlayerLibrary.cpp, строка 121 · function

```
USequencePlayerLibrary::GetSequence::__anon6a0bfdf80602(FAnimNode_SequencePlayer& InSequencePlayer)
```

Лямбда AST · строки 121–123

```
120 Захват лямбды — [&SequenceBase]
122 Записывает в SequenceBase значение InSequencePlayer.GetSequence()
```

<a id="sym-1164993"></a>

## USequencePlayerLibrary::GetSequencePure

Source/Runtime/AnimGraphRuntime/Private/SequencePlayerLibrary.cpp, строка 128 · function

```
UAnimSequenceBase * USequencePlayerLibrary::GetSequencePure(const FSequencePlayerReference & SequencePlayer)
```

AST · строки 128–140

```
130 Объявляет — UAnimSequenceBase* SequenceBase = nullptr;
132 Вызывает SequencePlayer.CallAnimNodeFunction<FAnimNode_SequencePlayer>( TEXT("GetSequence"), [&SequenceBase](FAnimNode_SequencePlayer& InSequencePlayer) { SequenceBase = InSequencePlayer.GetSequence(); })
139 Возвращает SequenceBase
```

<a id="sym-1164994"></a>

## USequencePlayerLibrary::GetSequencePure::__anon6a0bfdf80702

Source/Runtime/AnimGraphRuntime/Private/SequencePlayerLibrary.cpp, строка 135 · function

```
USequencePlayerLibrary::GetSequencePure::__anon6a0bfdf80702(FAnimNode_SequencePlayer& InSequencePlayer)
```

Лямбда AST · строки 135–137

```
134 Захват лямбды — [&SequenceBase]
136 Записывает в SequenceBase значение InSequencePlayer.GetSequence()
```

<a id="sym-1164995"></a>

## USequencePlayerLibrary::GetAccumulatedTime

Source/Runtime/AnimGraphRuntime/Private/SequencePlayerLibrary.cpp, строка 142 · function

```
float USequencePlayerLibrary::GetAccumulatedTime(const FSequencePlayerReference & SequencePlayer)
```

AST · строки 142–153

```
144 Объявляет — float AccumulatedTime = 0.f;
145 Вызывает SequencePlayer.CallAnimNodeFunction<FAnimNode_SequencePlayer>( TEXT("GetAccumulatedTime"), [&AccumulatedTime](FAnimNode_SequencePlayer& InSequencePlayer) { AccumulatedTime = InSequencePlayer.GetAccumulatedTime(); })
152 Возвращает AccumulatedTime
```

<a id="sym-1164996"></a>

## USequencePlayerLibrary::GetAccumulatedTime::__anon6a0bfdf80802

Source/Runtime/AnimGraphRuntime/Private/SequencePlayerLibrary.cpp, строка 148 · function

```
USequencePlayerLibrary::GetAccumulatedTime::__anon6a0bfdf80802(FAnimNode_SequencePlayer& InSequencePlayer)
```

Лямбда AST · строки 148–150

```
147 Захват лямбды — [&AccumulatedTime]
149 Записывает в AccumulatedTime значение InSequencePlayer.GetAccumulatedTime()
```

<a id="sym-1164997"></a>

## USequencePlayerLibrary::GetStartPosition

Source/Runtime/AnimGraphRuntime/Private/SequencePlayerLibrary.cpp, строка 155 · function

```
float USequencePlayerLibrary::GetStartPosition(const FSequencePlayerReference & SequencePlayer)
```

AST · строки 155–166

```
157 Объявляет — float StartPosition = 0.f;
158 Вызывает SequencePlayer.CallAnimNodeFunction<FAnimNode_SequencePlayer>( TEXT("GetStartPosition"), [&StartPosition](FAnimNode_SequencePlayer& InSequencePlayer) { StartPosition = InSequencePlayer.GetStartPosition(); })
165 Возвращает StartPosition
```

<a id="sym-1164998"></a>

## USequencePlayerLibrary::GetStartPosition::__anon6a0bfdf80902

Source/Runtime/AnimGraphRuntime/Private/SequencePlayerLibrary.cpp, строка 161 · function

```
USequencePlayerLibrary::GetStartPosition::__anon6a0bfdf80902(FAnimNode_SequencePlayer& InSequencePlayer)
```

Лямбда AST · строки 161–163

```
160 Захват лямбды — [&StartPosition]
162 Записывает в StartPosition значение InSequencePlayer.GetStartPosition()
```

<a id="sym-1164999"></a>

## USequencePlayerLibrary::GetPlayRate

Source/Runtime/AnimGraphRuntime/Private/SequencePlayerLibrary.cpp, строка 168 · function

```
float USequencePlayerLibrary::GetPlayRate(const FSequencePlayerReference & SequencePlayer)
```

AST · строки 168–179

```
170 Объявляет — float PlayRate = 1.f;
171 Вызывает SequencePlayer.CallAnimNodeFunction<FAnimNode_SequencePlayer>( TEXT("GetPlayRate"), [&PlayRate](FAnimNode_SequencePlayer& InSequencePlayer) { PlayRate = InSequencePlayer.GetPlayRate(); })
178 Возвращает PlayRate
```

<a id="sym-1165000"></a>

## USequencePlayerLibrary::GetPlayRate::__anon6a0bfdf80a02

Source/Runtime/AnimGraphRuntime/Private/SequencePlayerLibrary.cpp, строка 174 · function

```
USequencePlayerLibrary::GetPlayRate::__anon6a0bfdf80a02(FAnimNode_SequencePlayer& InSequencePlayer)
```

Лямбда AST · строки 174–176

```
173 Захват лямбды — [&PlayRate]
175 Записывает в PlayRate значение InSequencePlayer.GetPlayRate()
```

