# Записи 1441001–1442000

[По модулям](README.md) · [Предыдущий том](symbols-1441.md) · [Следующий том](symbols-1443.md)

<a id="sym-1441001"></a>

## FIOSAudioDevice::HandleError

Source/Runtime/IOS/IOSAudio/Public/IOSAudioDevice.h, строка 247 · prototype

```
void FIOSAudioDevice::HandleError(const TCHAR * InLogOutput,bool bTeardown=false)
```

[Разбор связанной реализации](symbols-1441.md#sym-1440933)

<a id="sym-1441002"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/IOS/IOSLocalNotification/Private/IOSLocalNotification.cpp, строка 28 · prototype

```
DEFINE_LOG_CATEGORY(LogIOSLocalNotification)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1441003"></a>

## FIOSLocalNotificationModule::GetLocalNotificationService

Source/Runtime/IOS/IOSLocalNotification/Private/IOSLocalNotification.cpp, строка 35 · function

```
ILocalNotificationService * FIOSLocalNotificationModule::GetLocalNotificationService()
```

AST · строки 35–45

```
37 Объявляет — static ILocalNotificationService* oneTrueLocalNotificationService = nullptr;
39 Если (oneTrueLocalNotificationService == nullptr)
41   Записывает в oneTrueLocalNotificationService значение new FIOSLocalNotificationService
44 Возвращает oneTrueLocalNotificationService
```

<a id="sym-1441004"></a>

## FIOSLocalNotificationModule::CreateNotificationContent

Source/Runtime/IOS/IOSLocalNotification/Private/IOSLocalNotification.cpp, строка 48 · function

```
UNMutableNotificationContent * FIOSLocalNotificationModule::CreateNotificationContent(NSString * NotificationTitle,NSString * NotificationBody,NSString * ActivationEventString,uint32 BadgeNumber)
```

AST с фрагментами · строки 48–78

```
50 Объявляет — UNMutableNotificationContent* Content = [UNMutableNotificationContent new];
51 Если (Content != nil)
53   Если (NotificationTitle != nil)
55     Записывает в Content.title значение NotificationTitle
58   Если (NotificationBody != nil)
60     Записывает в Content.body значение NotificationBody
63   Объявляет — NSNumber* BadgeNSNumber = [NSNumber numberWithInt:BadgeNumber]; Content.badge = BadgeNSNumber;
65   Операция — Content.sound
67   Если (ActivationEventString != nil)
69     Фрагмент с неоднозначным синтаксисом — NSDictionary* Dict = [NSDictionary dictionaryWithObjectsAndKeys: ActivationEventString, @"ActivationEvent", @
69     Операция — "Local", @"NotificationType", nil
70     Если (Dict != nil)
72       Записывает в Content.userInfo значение Dict
77 Возвращает Content
```

<a id="sym-1441005"></a>

## FIOSLocalNotificationModule::CreateCalendarNotificationTrigger

Source/Runtime/IOS/IOSLocalNotification/Private/IOSLocalNotification.cpp, строка 79 · function

```
UNCalendarNotificationTrigger * FIOSLocalNotificationModule::CreateCalendarNotificationTrigger(const FDateTime & FireDateTime,bool LocalTime)
```

AST с фрагментами · строки 79–112

```
81 Объявляет — NSCalendar *calendar = [NSCalendar autoupdatingCurrentCalendar]; NSDateComponents *dateComps = [[NSDateComponents alloc] init]; [dateComps setDay : FireDateTime.GetDay()]; [dateComps setMonth : FireDateTime.GetMonth()]; [dateComps setYear : FireDateTime.GetYear()]; [dateComps setHour : FireDateTime.GetHour()]; [dateComps setMinute : FireDateTime.GetMinute()]; [dateComps setSecond : FireDateTime.GetSecond()]; if (!LocalTime) { // if not local time, convert from UTC to local time, UNCalendarNotificationTrigger misbehaves // if the components have anything more than previously set (can't specify timeZone) NSCalendar *utcCalendar = [NSCalendar calendarWithIdentifier:NSCalendarIdentifierISO8601]; utcCalendar.timeZone = [NSTimeZone timeZoneForSecondsFromGMT:0]; NSDate *utcDate = [utcCalendar dateFromComponents:dateComps]; NSDateComponents *utcDateComps = [utcCalendar componentsInTimeZone:calendar.timeZone fromDate:utcDate]; // now copy components back because utcDateComps has too many fields set for // UNCalendarNotificationTrigger and will now work properly on all devices dateComps.day = utcDateComps.day; dateComps.month = utcDateComps.month; dateComps.year = utcDateComps.year; dateComps.hour = utcDateComps.hour; dateComps.minute = utcDateComps.minute; dateComps.second = utcDateComps.second; }
108 Объявляет — UNCalendarNotificationTrigger *trigger = [UNCalendarNotificationTrigger triggerWithDateMatchingComponents:dateComps repeats:NO]; [dateComps release];
111 Возвращает trigger
```

<a id="sym-1441006"></a>

## IMPLEMENT_MODULE

Source/Runtime/IOS/IOSLocalNotification/Private/IOSLocalNotification.cpp, строка 116 · prototype

```
IMPLEMENT_MODULE(FIOSLocalNotificationModule,IOSLocalNotification)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1441007"></a>

## FIOSLocalNotificationService::FIOSLocalNotificationService

Source/Runtime/IOS/IOSLocalNotification/Private/IOSLocalNotification.cpp, строка 121 · function

```
FIOSLocalNotificationService::FIOSLocalNotificationService()
```

AST · строки 121–125

```
123 Записывает в AppLaunchedWithNotification значение false
124 Записывает в LaunchNotificationFireDate значение 0
```

<a id="sym-1441008"></a>

## FIOSLocalNotificationService::ClearAllLocalNotifications

Source/Runtime/IOS/IOSLocalNotification/Private/IOSLocalNotification.cpp, строка 127 · function

```
void FIOSLocalNotificationService::ClearAllLocalNotifications()
```

AST с фрагментами · строки 127–135

```
129 Ветка препроцессора — #if !PLATFORM_TVOS
130   Вызывает dispatch_async(dispatch_get_main_queue(), ^{ UNUserNotificationCenter *Center = [UNUserNotificationCenter currentNotificationCenter]; [Center removeAllPendingNotificationRequests]; })
```

<a id="sym-1441009"></a>

## FIOSLocalNotificationService::ScheduleLocalNotificationAtTime

Source/Runtime/IOS/IOSLocalNotification/Private/IOSLocalNotification.cpp, строка 138 · function

```
int32 FIOSLocalNotificationService::ScheduleLocalNotificationAtTime(const FDateTime & FireDateTime,bool LocalTime,const FText & Title,const FText & Body,const FText & Action,const FString & ActivationEvent)
```

AST · строки 138–146

```
140 Ветка препроцессора — #if !PLATFORM_TVOS
141   Объявляет — const int32 CurrentNotificationId = NotificationNumber++;
142   Возвращает ScheduleLocalNotificationAtTimeOverrideId(FireDateTime, LocalTime, Title, Body, Action, ActivationEvent, CurrentNotificationId)
143   Ветка препроцессора — #else
144     Возвращает -1
```

<a id="sym-1441010"></a>

## FIOSLocalNotificationService::ScheduleLocalNotificationAtTimeOverrideId

Source/Runtime/IOS/IOSLocalNotification/Private/IOSLocalNotification.cpp, строка 148 · function

```
int32 FIOSLocalNotificationService::ScheduleLocalNotificationAtTimeOverrideId(const FDateTime & FireDateTime,bool LocalTime,const FText & Title,const FText & Body,const FText & Action,const FString & ActivationEvent,int32 IdOverride)
```

AST с фрагментами · строки 148–183

```
150 Ветка препроцессора — #if !PLATFORM_TVOS
151   Если (FireDateTime < (LocalTime ? FDateTime::Now() : FDateTime::UtcNow()))
153     Возвращает -1
158   Объявляет — NSString* NotificationTitle = Title.IsEmpty() ? nil : [NSString stringWithFString:Title.ToString()];
159   Объявляет — NSString* NotificationBody = Body.IsEmpty() ? nil : [NSString stringWithFString:Body.ToString()];
160   Объявляет — NSString* ActivationEventString = ActivationEvent.IsEmpty() ? nil : [NSString stringWithFString:ActivationEvent]; FDateTime FireDateTimeCopy = FireDateTime;
162   Объявляет — const int32 CurrentNotificationId = IdOverride;
165   Вызывает dispatch_async(dispatch_get_main_queue(), ^{ UNMutableNotificationContent* Content = FIOSLocalNotificationModule::CreateNotificationContent(NotificationTitle, NotificationBody, ActivationEventString, 1); UNCalendarNotificationTrigger* Trigger = FIOSLocalNotificationModule::CreateCalendarNotificationTrigger(FireDateTimeCopy, LocalTime); UNNotificationRequest *Request = [UNNotificationRequest requestWithIdentifier:@(CurrentNotificationId).stringValue content:Content trigger:Trigger]; UNUserNotificationCenter *Center = [UNUserNotificationCenter currentNotificationCenter]; [Center addNotificationRequest : Request withCompletionHandler : ^ (NSError * _Nullable error) { if (error != nil) { UE_LOGF(LogIOSLocalNotification, Warning, "Error scheduling notification: %d", CurrentNotificationId); } }]; [Content release]; })
179   Возвращает CurrentNotificationId
180   Ветка препроцессора — #else
181     Возвращает -1
```

<a id="sym-1441011"></a>

## FIOSLocalNotificationService::ScheduleLocalNotificationBadgeAtTime

Source/Runtime/IOS/IOSLocalNotification/Private/IOSLocalNotification.cpp, строка 185 · function

```
int32 FIOSLocalNotificationService::ScheduleLocalNotificationBadgeAtTime(const FDateTime & FireDateTime,bool LocalTime,const FString & ActivationEvent)
```

AST с фрагментами · строки 185–217

```
187 Ветка препроцессора — #if !PLATFORM_TVOS
188   Если (FireDateTime < (LocalTime ? FDateTime::Now() : FDateTime::UtcNow()))
190     Возвращает -1
193   Объявляет — NSString* ActivationEventString = ActivationEvent.IsEmpty() ? nil : [NSString stringWithFString:ActivationEvent]; FDateTime FireDateTimeCopy = FireDateTime;
195   Объявляет — int32 CurrentNotificationId = NotificationNumber++;
198   Вызывает dispatch_async(dispatch_get_main_queue(), ^{ UNMutableNotificationContent* Content = FIOSLocalNotificationModule::CreateNotificationContent(nil, nil, ActivationEventString, 1); UNCalendarNotificationTrigger* Trigger = FIOSLocalNotificationModule::CreateCalendarNotificationTrigger(FireDateTime, LocalTime); UNNotificationRequest *Request = [UNNotificationRequest requestWithIdentifier:@(CurrentNotificationId).stringValue content:Content trigger:Trigger]; UNUserNotificationCenter *Center = [UNUserNotificationCenter currentNotificationCenter]; [Center addNotificationRequest:Request withCompletionHandler:^(NSError * _Nullable error) { if (error != nil) { UE_LOGF(LogIOSLocalNotification, Warning, "Error scheduling notification: %d", CurrentNotificationId); } }]; [Content release]; })
213   Возвращает CurrentNotificationId
214   Ветка препроцессора — #else
215     Возвращает -1
```

<a id="sym-1441012"></a>

## FIOSLocalNotificationService::CancelLocalNotification

Source/Runtime/IOS/IOSLocalNotification/Private/IOSLocalNotification.cpp, строка 219 · function

```
void FIOSLocalNotificationService::CancelLocalNotification(const FString & ActivationEvent)
```

AST · строки 219–222

```
220 Пустое тело функции.
```

<a id="sym-1441013"></a>

## FIOSLocalNotificationService::CancelLocalNotification

Source/Runtime/IOS/IOSLocalNotification/Private/IOSLocalNotification.cpp, строка 224 · function

```
void FIOSLocalNotificationService::CancelLocalNotification(int32 NotificationId)
```

AST с фрагментами · строки 224–232

```
226 Ветка препроцессора — #if !PLATFORM_TVOS
227   Объявляет — UNUserNotificationCenter *Center = [UNUserNotificationCenter currentNotificationCenter]; NSArray<NSString*> *Identifiers = @[@(NotificationId).stringValue]; [Center removePendingNotificationRequestsWithIdentifiers: Identifiers]; [Center removeDeliveredNotificationsWithIdentifiers: Identifiers];
```

<a id="sym-1441014"></a>

## FIOSLocalNotificationService::GetLaunchNotification

Source/Runtime/IOS/IOSLocalNotification/Private/IOSLocalNotification.cpp, строка 234 · function

```
void FIOSLocalNotificationService::GetLaunchNotification(bool & NotificationLaunchedApp,FString & ActivationEvent,int32 & FireDate)
```

AST · строки 234–239

```
236 Записывает в NotificationLaunchedApp значение AppLaunchedWithNotification
237 Записывает в ActivationEvent значение LaunchNotificationActivationEvent
238 Записывает в FireDate значение LaunchNotificationFireDate
```

<a id="sym-1441015"></a>

## FIOSLocalNotificationService::SetLaunchNotification

Source/Runtime/IOS/IOSLocalNotification/Private/IOSLocalNotification.cpp, строка 241 · function

```
void FIOSLocalNotificationService::SetLaunchNotification(FString const & ActivationEvent,int32 FireDate)
```

AST · строки 241–246

```
243 Записывает в AppLaunchedWithNotification значение true
244 Записывает в LaunchNotificationActivationEvent значение ActivationEvent
245 Записывает в LaunchNotificationFireDate значение FireDate
```

<a id="sym-1441016"></a>

## FIOSLocalNotificationService::CheckAllowedNotifications

Source/Runtime/IOS/IOSLocalNotification/Private/IOSLocalNotification.cpp, строка 250 · function

```
void FIOSLocalNotificationService::CheckAllowedNotifications(const FAllowedNotifications & AllowedNotificationsDelegate)
```

AST с фрагментами · строки 250–263

```
252 Записывает в NotificationsAllowedDelegate значение AllowedNotificationsDelegate
254 Ветка препроцессора — #if !PLATFORM_TVOS
255   Объявляет — UNUserNotificationCenter *Center = [UNUserNotificationCenter currentNotificationCenter]; [Center getNotificationSettingsWithCompletionHandler:^(UNNotificationSettings * _Nonnull settings) { bool NotificationsAllowed = settings.authorizationStatus == UNAuthorizationStatusAuthorized; NotificationsAllowedDelegate.ExecuteIfBound(NotificationsAllowed); }];
260   Ветка препроцессора — #else
261     Вызывает NotificationsAllowedDelegate.ExecuteIfBound(false)
```

<a id="sym-1441017"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/IOS/IOSLocalNotification/Public/IOSLocalNotification.h, строка 13 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogIOSLocalNotification,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1441018"></a>

## FIOSLocalNotificationService::FIOSLocalNotificationService

Source/Runtime/IOS/IOSLocalNotification/Public/IOSLocalNotification.h, строка 21 · prototype

```
FIOSLocalNotificationService::FIOSLocalNotificationService()
```

[Разбор связанной реализации](symbols-1442.md#sym-1441007)

<a id="sym-1441019"></a>

## FIOSLocalNotificationService::~FIOSLocalNotificationService

Source/Runtime/IOS/IOSLocalNotification/Public/IOSLocalNotification.h, строка 22 · function

```
FIOSLocalNotificationService::~FIOSLocalNotificationService()
```

AST · строки 22–22

```
22 Пустое тело функции.
```

<a id="sym-1441020"></a>

## FIOSLocalNotificationService::ClearAllLocalNotifications

Source/Runtime/IOS/IOSLocalNotification/Public/IOSLocalNotification.h, строка 23 · prototype

```
void FIOSLocalNotificationService::ClearAllLocalNotifications()
```

[Разбор связанной реализации](symbols-1442.md#sym-1441008)

<a id="sym-1441021"></a>

## FIOSLocalNotificationService::ScheduleLocalNotificationAtTime

Source/Runtime/IOS/IOSLocalNotification/Public/IOSLocalNotification.h, строка 24 · prototype

```
int32 FIOSLocalNotificationService::ScheduleLocalNotificationAtTime(const FDateTime & FireDateTime,bool LocalTime,const FText & Title,const FText & Body,const FText & Action,const FString & ActivationEvent)
```

[Разбор связанной реализации](symbols-1442.md#sym-1441009)

<a id="sym-1441022"></a>

## FIOSLocalNotificationService::ScheduleLocalNotificationAtTimeOverrideId

Source/Runtime/IOS/IOSLocalNotification/Public/IOSLocalNotification.h, строка 25 · prototype

```
int32 FIOSLocalNotificationService::ScheduleLocalNotificationAtTimeOverrideId(const FDateTime & FireDateTime,bool LocalTime,const FText & Title,const FText & Body,const FText & Action,const FString & ActivationEvent,int32 IdOverride)
```

[Разбор связанной реализации](symbols-1442.md#sym-1441010)

<a id="sym-1441023"></a>

## FIOSLocalNotificationService::ScheduleLocalNotificationBadgeAtTime

Source/Runtime/IOS/IOSLocalNotification/Public/IOSLocalNotification.h, строка 26 · prototype

```
int32 FIOSLocalNotificationService::ScheduleLocalNotificationBadgeAtTime(const FDateTime & FireDateTime,bool LocalTime,const FString & ActivationEvent)
```

[Разбор связанной реализации](symbols-1442.md#sym-1441011)

<a id="sym-1441024"></a>

## FIOSLocalNotificationService::GetLaunchNotification

Source/Runtime/IOS/IOSLocalNotification/Public/IOSLocalNotification.h, строка 27 · prototype

```
void FIOSLocalNotificationService::GetLaunchNotification(bool & NotificationLaunchedApp,FString & ActivationEvent,int32 & FireDate)
```

[Разбор связанной реализации](symbols-1442.md#sym-1441014)

<a id="sym-1441025"></a>

## FIOSLocalNotificationService::SetLaunchNotification

Source/Runtime/IOS/IOSLocalNotification/Public/IOSLocalNotification.h, строка 28 · prototype

```
void FIOSLocalNotificationService::SetLaunchNotification(FString const & ActivationEvent,int32 FireDate)
```

[Разбор связанной реализации](symbols-1442.md#sym-1441015)

<a id="sym-1441026"></a>

## FIOSLocalNotificationService::CancelLocalNotification

Source/Runtime/IOS/IOSLocalNotification/Public/IOSLocalNotification.h, строка 29 · prototype

```
void FIOSLocalNotificationService::CancelLocalNotification(const FString & ActivationEvent)
```

[Разбор связанной реализации](symbols-1442.md#sym-1441012)

<a id="sym-1441027"></a>

## FIOSLocalNotificationService::CancelLocalNotification

Source/Runtime/IOS/IOSLocalNotification/Public/IOSLocalNotification.h, строка 30 · prototype

```
void FIOSLocalNotificationService::CancelLocalNotification(int NotificationId)
```

Реализация для этой записи пока не установлена.

<a id="sym-1441028"></a>

## FIOSLocalNotificationService::DECLARE_DELEGATE_OneParam

Source/Runtime/IOS/IOSLocalNotification/Public/IOSLocalNotification.h, строка 33 · prototype

```
FIOSLocalNotificationService::DECLARE_DELEGATE_OneParam(FAllowedNotifications,bool)
```

Явное объявление · строки 33–33

```
Объявляет одноадресный делегат. Аргументы объявления — (FAllowedNotifications,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1441029"></a>

## FIOSLocalNotificationService::CheckAllowedNotifications

Source/Runtime/IOS/IOSLocalNotification/Public/IOSLocalNotification.h, строка 34 · prototype

```
void FIOSLocalNotificationService::CheckAllowedNotifications(const FAllowedNotifications & AllowedNotificationsDelegate)
```

[Разбор связанной реализации](symbols-1442.md#sym-1441016)

<a id="sym-1441030"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/IOS/IOSPlatformFeatures/Private/IOSGamepadUtils.cpp, строка 9 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogIOSGamepadUtils,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1441031"></a>

## FIOSGamepadUtils::FIOSGamepadUtils

Source/Runtime/IOS/IOSPlatformFeatures/Private/IOSGamepadUtils.cpp, строка 15 · function

```
FIOSGamepadUtils::FIOSGamepadUtils()
```

Передаёт управление FIOSPlatformApplicationMisc::GetGamePadGlyphDelegate.BindRaw с аргументами this, &FIOSGamepadUtils::GetGamepadButtonGlyph. Сам вызов записан как отдельная инструкция.

AST · строки 15–19

```
18 Вызывает FIOSPlatformApplicationMisc::GetGamePadGlyphDelegate.BindRaw(this, &FIOSGamepadUtils::GetGamepadButtonGlyph)
```

<a id="sym-1441032"></a>

## FIOSGamepadUtils::~FIOSGamepadUtils

Source/Runtime/IOS/IOSPlatformFeatures/Private/IOSGamepadUtils.cpp, строка 21 · function

```
FIOSGamepadUtils::~FIOSGamepadUtils()
```

Передаёт управление FIOSPlatformApplicationMisc::GetGamePadGlyphDelegate.Unbind без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 21–24

```
23 Вызывает FIOSPlatformApplicationMisc::GetGamePadGlyphDelegate.Unbind()
```

<a id="sym-1441033"></a>

## FIOSGamepadUtils::GetGamepadButtonGlyph

Source/Runtime/IOS/IOSPlatformFeatures/Private/IOSGamepadUtils.cpp, строка 26 · function

```
UTexture2D * FIOSGamepadUtils::GetGamepadButtonGlyph(const FGamepadKeyNames::Type & ButtonKey,uint32 ControllerIndex)
```

AST с фрагментами · строки 26–78

```
28 Объявляет — UTexture2D *NewTexture = nullptr;
30 Объявляет — FIOSInputInterface* InputInterface = static_cast<FIOSInputInterface*>(FIOSPlatformApplicationMisc::CachedApplication->GetInputInterface());
31 Вызывает check(InputInterface)
33 Объявляет — ControllerType ControllerType = InputInterface->GetControllerType(ControllerIndex);
35 Цикл — for (int32 Index = 0; Index != GlyphsArray.Num(); ++Index)
37   Если (GlyphsArray[Index].ButtonName == ButtonKey && GlyphsArray[Index].ControllerType == ControllerType)
39     Возвращает GlyphsArray[Index].ButtonTexture
43   Объявляет — NSData* RawData = InputInterface->GetGamepadGlyphRawData(ButtonKey, ControllerIndex);
44   Объявляет — UInt8 Buf[RawData.length];
45   Фрагмент с неоднозначным синтаксисом — [RawData getBytes:Buf length:RawData.length]
45   Операция — ;
46   Объявляет — const uint8_t* Bytes = (const uint8_t*)[RawData bytes]; long Length = [RawData length]; IImageWrapperModule& ImageWrapperModule = FModuleManager::LoadModuleChecked<IImageWrapperModule>(FName("ImageWrapper"));
49   Объявляет — TSharedPtr<IImageWrapper> ImageWrapper = ImageWrapperModule.CreateImageWrapper(EImageFormat::PNG);
51   Если (ImageWrapper != nullptr && Length > 0)
53     Объявляет — TArray<uint8> RawImageData;
54     Вызывает ImageWrapper->SetCompressed(Bytes, Length)
56     Если (ImageWrapper->GetRaw(ERGBFormat::BGRA, 8, RawImageData))
58       Записывает в NewTexture значение UTexture2D::CreateTransient(ImageWrapper->GetWidth(), ImageWrapper->GetHeight(), PF_B8G8R8A8)
60       Если (NewTexture != nullptr)
62         Объявляет — FTexture2DMipMap& Mip0 = NewTexture->GetPlatformData()->Mips[0];
63         Объявляет — void* TextureData = Mip0.BulkData.Lock(LOCK_READ_WRITE);
64         Вызывает FMemory::Memcpy(TextureData, RawImageData.GetData(), RawImageData.Num())
65         Вызывает Mip0.BulkData.Unlock()
66         Вызывает NewTexture->UpdateResource()
67         Объявляет — GamepadGlyph GamepadGlyph;
68         Записывает в GamepadGlyph.ControllerType значение ControllerType
69         Записывает в GamepadGlyph.ButtonName значение ButtonKey
70         Записывает в GamepadGlyph.ButtonTexture значение NewTexture
71         Вызывает GamepadGlyph.ButtonTexture->AddToRoot()
72         Вызывает GlyphsArray.Add(GamepadGlyph)
77 Возвращает NewTexture
```

<a id="sym-1441034"></a>

## FIOSPlatformFeatures::StartupModule

Source/Runtime/IOS/IOSPlatformFeatures/Private/IOSPlatformFeatures.cpp, строка 11 · function

```
void FIOSPlatformFeatures::StartupModule()
```

AST · строки 11–15

```
14 Записывает в IOSGamepadUtils значение new FIOSGamepadUtils
```

<a id="sym-1441035"></a>

## FIOSPlatformFeatures::ShutdownModule

Source/Runtime/IOS/IOSPlatformFeatures/Private/IOSPlatformFeatures.cpp, строка 17 · function

```
void FIOSPlatformFeatures::ShutdownModule()
```

AST · строки 17–21

```
19 Операция — delete IOSGamepadUtils
20 Записывает в IOSGamepadUtils значение nullptr
```

<a id="sym-1441036"></a>

## FIOSPlatformFeatures::GetSaveGameSystem

Source/Runtime/IOS/IOSPlatformFeatures/Private/IOSPlatformFeatures.cpp, строка 23 · function

```
class:ISaveGameSystem * FIOSPlatformFeatures::GetSaveGameSystem()
```

AST · строки 23–27

```
25 Объявляет — static FIOSSaveGameSystem IOSSaveGameSystem;
26 Возвращает &IOSSaveGameSystem
```

<a id="sym-1441037"></a>

## IMPLEMENT_MODULE

Source/Runtime/IOS/IOSPlatformFeatures/Private/IOSPlatformFeatures.cpp, строка 33 · prototype

```
IMPLEMENT_MODULE(FIOSPlatformFeatures,IOSPlatformFeatures)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1441038"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/IOS/IOSPlatformFeatures/Private/IOSSaveGameSystem.cpp, строка 6 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogIOSSaveGame,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1441039"></a>

## FIOSSaveGameSystem::FIOSSaveGameSystem

Source/Runtime/IOS/IOSPlatformFeatures/Private/IOSSaveGameSystem.cpp, строка 12 · function

```
FIOSSaveGameSystem::FIOSSaveGameSystem()
```

Передаёт управление Initialize без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 12–15

```
14 Вызывает Initialize()
```

<a id="sym-1441040"></a>

## FIOSSaveGameSystem::~FIOSSaveGameSystem

Source/Runtime/IOS/IOSPlatformFeatures/Private/IOSSaveGameSystem.cpp, строка 17 · function

```
FIOSSaveGameSystem::~FIOSSaveGameSystem()
```

Передаёт управление Shutdown без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 17–20

```
19 Вызывает Shutdown()
```

<a id="sym-1441041"></a>

## FIOSSaveGameSystem::Initialize

Source/Runtime/IOS/IOSPlatformFeatures/Private/IOSSaveGameSystem.cpp, строка 22 · function

```
void FIOSSaveGameSystem::Initialize()
```

AST · строки 22–24

```
23 Пустое тело функции.
```

<a id="sym-1441042"></a>

## FIOSSaveGameSystem::Shutdown

Source/Runtime/IOS/IOSPlatformFeatures/Private/IOSSaveGameSystem.cpp, строка 26 · function

```
void FIOSSaveGameSystem::Shutdown()
```

AST · строки 26–28

```
27 Пустое тело функции.
```

<a id="sym-1441043"></a>

## FIOSSaveGameSystem::GetSaveGameNames

Source/Runtime/IOS/IOSPlatformFeatures/Private/IOSSaveGameSystem.cpp, строка 30 · function

```
bool FIOSSaveGameSystem::GetSaveGameNames(TArray<FString> & FoundSaves,const int32 UserIndex)
```

AST · строки 30–42

```
32 Объявляет — TArray<FString> FoundFiles;
33 Объявляет — const FString SaveGameDirectory = FPaths::ProjectSavedDir() / TEXT("SaveGames/");
34 Вызывает IFileManager::Get().FindFiles(FoundFiles, *SaveGameDirectory, TEXT("*.sav"))
36 Перебор — for (FString& File : FoundFiles)
38   Вызывает FoundSaves.Add(FPaths::GetBaseFilename(File))
41 Возвращает true
```

<a id="sym-1441044"></a>

## FIOSSaveGameSystem::DoesSaveGameExistWithResult

Source/Runtime/IOS/IOSPlatformFeatures/Private/IOSSaveGameSystem.cpp, строка 44 · function

```
ISaveGameSystem::ESaveExistsResult FIOSSaveGameSystem::DoesSaveGameExistWithResult(const TCHAR * Name,const int32 UserIndex)
```

AST · строки 44–51

```
46 Если (IFileManager::Get().FileSize(*GetSaveGamePath(Name)) >= 0)
48   Возвращает ESaveExistsResult::OK
50 Возвращает ESaveExistsResult::DoesNotExist
```

<a id="sym-1441045"></a>

## FIOSSaveGameSystem::SaveGame

Source/Runtime/IOS/IOSPlatformFeatures/Private/IOSSaveGameSystem.cpp, строка 53 · function

```
bool FIOSSaveGameSystem::SaveGame(bool bAttemptToUseUI,const TCHAR * Name,const int32 UserIndex,const TArray<uint8> & Data)
```

AST · строки 53–63

```
55 Объявляет — bool DidSucceed = false;
57 Если (OnUpdateCloudDataFromLocalSave.IsBound())
59   Записывает в DidSucceed значение OnUpdateCloudDataFromLocalSave.Execute(FString::Printf(TEXT("%s""SaveGames/%s.sav"), *FPaths::ProjectSavedDir(), Name))
62 Возвращает DidSucceed ? DidSucceed : FFileHelper::SaveArrayToFile(Data, *GetSaveGamePath(Name))
```

<a id="sym-1441046"></a>

## FIOSSaveGameSystem::LoadGame

Source/Runtime/IOS/IOSPlatformFeatures/Private/IOSSaveGameSystem.cpp, строка 65 · function

```
bool FIOSSaveGameSystem::LoadGame(bool bAttemptToUseUI,const TCHAR * Name,const int32 UserIndex,TArray<uint8> & Data)
```

AST · строки 65–75

```
67 Объявляет — bool DidSucceed = false;
69 Если (OnUpdateLocalSaveFileFromCloud.IsBound())
71   Записывает в DidSucceed значение OnUpdateLocalSaveFileFromCloud.Execute(FString::Printf(TEXT("%s""SaveGames/%s.sav"), *FPaths::ProjectSavedDir(), Name))
74 Возвращает DidSucceed ? DidSucceed : FFileHelper::LoadFileToArray(Data, *GetSaveGamePath(Name))
```

<a id="sym-1441047"></a>

## FIOSSaveGameSystem::DeleteGame

Source/Runtime/IOS/IOSPlatformFeatures/Private/IOSSaveGameSystem.cpp, строка 77 · function

```
bool FIOSSaveGameSystem::DeleteGame(bool bAttemptToUseUI,const TCHAR * Name,const int32 UserIndex)
```

AST · строки 77–84

```
80 Вызывает OnDeleteCloudData.ExecuteIfBound(FString(Name))
83 Возвращает IFileManager::Get().Delete(*GetSaveGamePath(Name), true, false, !bAttemptToUseUI)
```

<a id="sym-1441048"></a>

## FIOSSaveGameSystem::GetSaveGamePath

Source/Runtime/IOS/IOSPlatformFeatures/Private/IOSSaveGameSystem.cpp, строка 86 · function

```
FString FIOSSaveGameSystem::GetSaveGamePath(const TCHAR * Name)
```

AST · строки 86–89

```
88 Возвращает FString::Printf(TEXT("%s""SaveGames/%s.sav"), *FPaths::ProjectSavedDir(), Name)
```

<a id="sym-1441049"></a>

## FIOSGamepadUtils::FIOSGamepadUtils

Source/Runtime/IOS/IOSPlatformFeatures/Public/IOSGamepadUtils.h, строка 22 · prototype

```
FIOSGamepadUtils::FIOSGamepadUtils()
```

[Разбор связанной реализации](symbols-1442.md#sym-1441031)

<a id="sym-1441050"></a>

## FIOSGamepadUtils::~FIOSGamepadUtils

Source/Runtime/IOS/IOSPlatformFeatures/Public/IOSGamepadUtils.h, строка 23 · prototype

```
FIOSGamepadUtils::~FIOSGamepadUtils()
```

[Разбор связанной реализации](symbols-1442.md#sym-1441032)

<a id="sym-1441051"></a>

## FIOSGamepadUtils::GetGamepadButtonGlyph

Source/Runtime/IOS/IOSPlatformFeatures/Public/IOSGamepadUtils.h, строка 25 · prototype

```
UTexture2D * FIOSGamepadUtils::GetGamepadButtonGlyph(const FGamepadKeyNames::Type & ButtonKey,uint32 ControllerIndex)
```

[Разбор связанной реализации](symbols-1442.md#sym-1441033)

<a id="sym-1441052"></a>

## FIOSSaveGameSystem::FIOSSaveGameSystem

Source/Runtime/IOS/IOSPlatformFeatures/Public/IOSSaveGameSystem.h, строка 10 · prototype

```
FIOSSaveGameSystem::FIOSSaveGameSystem()
```

[Разбор связанной реализации](symbols-1442.md#sym-1441039)

<a id="sym-1441053"></a>

## FIOSSaveGameSystem::~FIOSSaveGameSystem

Source/Runtime/IOS/IOSPlatformFeatures/Public/IOSSaveGameSystem.h, строка 11 · prototype

```
FIOSSaveGameSystem::~FIOSSaveGameSystem()
```

[Разбор связанной реализации](symbols-1442.md#sym-1441040)

<a id="sym-1441054"></a>

## FIOSSaveGameSystem::PlatformHasNativeUI

Source/Runtime/IOS/IOSPlatformFeatures/Public/IOSSaveGameSystem.h, строка 14 · function

```
bool FIOSSaveGameSystem::PlatformHasNativeUI()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 14–17

```
16 Возвращает false
```

<a id="sym-1441055"></a>

## FIOSSaveGameSystem::DoesSaveSystemSupportMultipleUsers

Source/Runtime/IOS/IOSPlatformFeatures/Public/IOSSaveGameSystem.h, строка 19 · function

```
bool FIOSSaveGameSystem::DoesSaveSystemSupportMultipleUsers()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 19–22

```
21 Возвращает false
```

<a id="sym-1441056"></a>

## FIOSSaveGameSystem::GetSaveGameNames

Source/Runtime/IOS/IOSPlatformFeatures/Public/IOSSaveGameSystem.h, строка 24 · prototype

```
bool FIOSSaveGameSystem::GetSaveGameNames(TArray<FString> & FoundSaves,const int32 UserIndex)
```

[Разбор связанной реализации](symbols-1442.md#sym-1441043)

<a id="sym-1441057"></a>

## FIOSSaveGameSystem::DoesSaveGameExist

Source/Runtime/IOS/IOSPlatformFeatures/Public/IOSSaveGameSystem.h, строка 26 · function

```
bool FIOSSaveGameSystem::DoesSaveGameExist(const TCHAR * Name,const int32 UserIndex)
```

AST · строки 26–29

```
28 Возвращает ESaveExistsResult::OK == DoesSaveGameExistWithResult(Name, UserIndex)
```

<a id="sym-1441058"></a>

## FIOSSaveGameSystem::DoesSaveGameExistWithResult

Source/Runtime/IOS/IOSPlatformFeatures/Public/IOSSaveGameSystem.h, строка 31 · prototype

```
ESaveExistsResult FIOSSaveGameSystem::DoesSaveGameExistWithResult(const TCHAR * Name,const int32 UserIndex)
```

[Разбор связанной реализации](symbols-1442.md#sym-1441044)

<a id="sym-1441059"></a>

## FIOSSaveGameSystem::SaveGame

Source/Runtime/IOS/IOSPlatformFeatures/Public/IOSSaveGameSystem.h, строка 33 · prototype

```
bool FIOSSaveGameSystem::SaveGame(bool bAttemptToUseUI,const TCHAR * Name,const int32 UserIndex,const TArray<uint8> & Data)
```

[Разбор связанной реализации](symbols-1442.md#sym-1441045)

<a id="sym-1441060"></a>

## FIOSSaveGameSystem::DECLARE_DELEGATE_RetVal_OneParam

Source/Runtime/IOS/IOSPlatformFeatures/Public/IOSSaveGameSystem.h, строка 37 · prototype

```
FIOSSaveGameSystem::DECLARE_DELEGATE_RetVal_OneParam(bool,FUpdateCloudDataFromLocalSave,const FString &)
```

Явное объявление · строки 37–37

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FUpdateCloudDataFromLocalSave,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1441061"></a>

## FIOSSaveGameSystem::LoadGame

Source/Runtime/IOS/IOSPlatformFeatures/Public/IOSSaveGameSystem.h, строка 40 · prototype

```
bool FIOSSaveGameSystem::LoadGame(bool bAttemptToUseUI,const TCHAR * Name,const int32 UserIndex,TArray<uint8> & Data)
```

[Разбор связанной реализации](symbols-1442.md#sym-1441046)

<a id="sym-1441062"></a>

## FIOSSaveGameSystem::DECLARE_DELEGATE_RetVal_OneParam

Source/Runtime/IOS/IOSPlatformFeatures/Public/IOSSaveGameSystem.h, строка 44 · prototype

```
FIOSSaveGameSystem::DECLARE_DELEGATE_RetVal_OneParam(bool,FUpdateLocalSaveFileFromCloud,const FString &)
```

Явное объявление · строки 44–44

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FUpdateLocalSaveFileFromCloud,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1441063"></a>

## FIOSSaveGameSystem::DeleteGame

Source/Runtime/IOS/IOSPlatformFeatures/Public/IOSSaveGameSystem.h, строка 47 · prototype

```
bool FIOSSaveGameSystem::DeleteGame(bool bAttemptToUseUI,const TCHAR * Name,const int32 UserIndex)
```

[Разбор связанной реализации](symbols-1442.md#sym-1441047)

<a id="sym-1441064"></a>

## FIOSSaveGameSystem::DECLARE_DELEGATE_OneParam

Source/Runtime/IOS/IOSPlatformFeatures/Public/IOSSaveGameSystem.h, строка 51 · prototype

```
FIOSSaveGameSystem::DECLARE_DELEGATE_OneParam(FDeleteCloudData,const FString &)
```

Явное объявление · строки 51–51

```
Объявляет одноадресный делегат. Аргументы объявления — (FDeleteCloudData,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1441065"></a>

## FIOSSaveGameSystem::Initialize

Source/Runtime/IOS/IOSPlatformFeatures/Public/IOSSaveGameSystem.h, строка 58 · prototype

```
void FIOSSaveGameSystem::Initialize()
```

[Разбор связанной реализации](symbols-1442.md#sym-1441041)

Комментарий исходника

```
Initializes the SaveData library then loads and initializes the SaveDialog library
```

<a id="sym-1441066"></a>

## FIOSSaveGameSystem::Shutdown

Source/Runtime/IOS/IOSPlatformFeatures/Public/IOSSaveGameSystem.h, строка 63 · prototype

```
void FIOSSaveGameSystem::Shutdown()
```

[Разбор связанной реализации](symbols-1442.md#sym-1441042)

Комментарий исходника

```
Terminates and unloads the SaveDialog library then terminates the SaveData library
```

<a id="sym-1441067"></a>

## FIOSSaveGameSystem::GetSaveGamePath

Source/Runtime/IOS/IOSPlatformFeatures/Public/IOSSaveGameSystem.h, строка 68 · prototype

```
FString FIOSSaveGameSystem::GetSaveGamePath(const TCHAR * Name)
```

[Разбор связанной реализации](symbols-1442.md#sym-1441048)

Комментарий исходника

```
Get the path to save game file for the given name
```

<a id="sym-1441068"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/IOS/IOSRuntimeSettings/Classes/IOSRuntimeSettings.h, строка 92 · prototype

```
ENUM_CLASS_FLAGS(EIOSScreenEdge)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1441069"></a>

## FIOSBuildResourceFilePath::GENERATED_USTRUCT_BODY

Source/Runtime/IOS/IOSRuntimeSettings/Classes/IOSRuntimeSettings.h, строка 100 · function

```
FIOSBuildResourceFilePath::GENERATED_USTRUCT_BODY()
```

Границы Ctags · строки 100–109

```
107 Обновляет ValueStr операцией += с FilePath
108 Возвращает true
```

<a id="sym-1441070"></a>

## FIOSBuildResourceFilePath::ImportTextItem

Source/Runtime/IOS/IOSRuntimeSettings/Classes/IOSRuntimeSettings.h, строка 114 · function

```
bool FIOSBuildResourceFilePath::ImportTextItem(const TCHAR * & Buffer,int32 PortFlags,UObject * Parent,FOutputDevice * ErrorText)
```

AST · строки 114–118

```
116 Записывает в FilePath значение Buffer
117 Возвращает true
```

<a id="sym-1441071"></a>

## FIOSBuildResourceDirectory::GENERATED_USTRUCT_BODY

Source/Runtime/IOS/IOSRuntimeSettings/Classes/IOSRuntimeSettings.h, строка 148 · function

```
FIOSBuildResourceDirectory::GENERATED_USTRUCT_BODY()
```

Границы Ctags · строки 148–157

```
155 Обновляет ValueStr операцией += с Path
156 Возвращает true
```

<a id="sym-1441072"></a>

## FIOSBuildResourceDirectory::ImportTextItem

Source/Runtime/IOS/IOSRuntimeSettings/Classes/IOSRuntimeSettings.h, строка 162 · function

```
bool FIOSBuildResourceDirectory::ImportTextItem(const TCHAR * & Buffer,int32 PortFlags,UObject * Parent,FOutputDevice * ErrorText)
```

AST · строки 162–166

```
164 Записывает в Path значение Buffer
165 Возвращает true
```

<a id="sym-1441073"></a>

## UIOSRuntimeSettings::PostReloadConfig

Source/Runtime/IOS/IOSRuntimeSettings/Classes/IOSRuntimeSettings.h, строка 635 · prototype

```
void UIOSRuntimeSettings::PostReloadConfig(class FProperty * PropertyThatWasLoaded)
```

[Разбор связанной реализации](symbols-1442.md#sym-1441077)

<a id="sym-1441074"></a>

## UIOSRuntimeSettings::PostEditChangeProperty

Source/Runtime/IOS/IOSRuntimeSettings/Classes/IOSRuntimeSettings.h, строка 639 · prototype

```
void UIOSRuntimeSettings::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1442.md#sym-1441078)

Комментарий исходника

```
UObject interface
```

<a id="sym-1441075"></a>

## UIOSRuntimeSettings::PostInitProperties

Source/Runtime/IOS/IOSRuntimeSettings/Classes/IOSRuntimeSettings.h, строка 640 · prototype

```
void UIOSRuntimeSettings::PostInitProperties()
```

[Разбор связанной реализации](symbols-1442.md#sym-1441079)

<a id="sym-1441076"></a>

## UIOSRuntimeSettings::UIOSRuntimeSettings

Source/Runtime/IOS/IOSRuntimeSettings/Private/IOSRuntimeSettings.cpp, строка 20 · function

```
UIOSRuntimeSettings::UIOSRuntimeSettings(const FObjectInitializer & ObjectInitializer)
```

AST · строки 20–70

```
21 Инициализирует — : Super(ObjectInitializer) , CacheSizeKB(65536) , MaxSampleRate(48000) , HighSampleRate(32000) , MedSampleRate(24000) , LowSampleRate(12000) , MinSampleRate(8000) , CompressionQualityModifier(1)
30 Записывает в bEnableStoreKitSupport значение true
31 Записывает в bEnableGameCenterSupport значение true
32 Записывает в bEnableCloudKitSupport значение false
33 Записывает в bUserSwitching значение false
34 Записывает в bSupportsPortraitOrientation значение true
35 Записывает в bSupportsITunesFileSharing значение false
36 Записывает в bSupportsFilesApp значение false
37 Записывает в BundleDisplayName значение TEXT("UnrealGame")
38 Записывает в BundleName значение TEXT("MyUnrealGame")
39 Записывает в BundleIdentifier значение TEXT("com.YourCompany.GameNameNoSpaces")
40 Записывает в VersionInfo значение TEXT("1.0.0")
41 Записывает в FrameRateLock значение EPowerUsageFrameRateLock::PUFRL_30
42 Записывает в bEnableDynamicMaxFPS значение false
43 Записывает в bSupportsIPad значение true
44 Записывает в bSupportsIPhone значение true
45 Записывает в bEnableSplitView значение false
46 Записывает в MinimumiOSVersion значение EIOSVersion::IOS_17
47 Записывает в bGeneratedSYMFile значение false
48 Записывает в bGeneratedSYMBundle значение false
49 Записывает в bGenerateXCArchive значение false
50 Записывает в bUsesNonExemptEncryption значение false
51 Записывает в ITSEncryptionExportComplianceCode значение TEXT("")
52 Записывает в bSupportSecondaryMac значение false
53 Записывает в bUseRSync значение true
54 Записывает в bCustomLaunchscreenStoryboard значение false
55 Записывает в AdditionalPlistData значение TEXT("")
56 Записывает в AdditionalLinkerFlags значение TEXT("")
57 Записывает в AdditionalShippingLinkerFlags значение TEXT("")
58 Записывает в bGameSupportsMultipleActiveControllers значение false
59 Записывает в bAllowRemoteRotation значение true
60 Записывает в bDisableMotionData значение false
61 Записывает в bEnableRemoteNotificationsSupport значение false
62 Записывает в bEnableBackgroundFetch значение false
63 Записывает в bSupportsMetal значение true
64 Записывает в bSupportsMetalMobileSM5 значение false
65 Записывает в bSupportsMetalMobileSM6 значение false
66 Записывает в bSupportHighRefreshRates значение false
67 Записывает в bDisableHTTPS значение false
68 Записывает в bSupportsBackgroundAudio значение false
69 Записывает в ScreenEdgesDeferredGestures значение (int32)(EIOSScreenEdge::Top | EIOSScreenEdge::Left | EIOSScreenEdge::Bottom | EIOSScreenEdge::Right)
```

<a id="sym-1441077"></a>

## UIOSRuntimeSettings::PostReloadConfig

Source/Runtime/IOS/IOSRuntimeSettings/Private/IOSRuntimeSettings.cpp, строка 72 · function

```
void UIOSRuntimeSettings::PostReloadConfig(class FProperty * PropertyThatWasLoaded)
```

AST · строки 72–81

```
74 Вызывает Super::PostReloadConfig(PropertyThatWasLoaded)
76 Ветка препроцессора — #if PLATFORM_IOS
78   Вызывает FPlatformApplicationMisc::SetGamepadsAllowed(bAllowControllers)
```

<a id="sym-1441078"></a>

## UIOSRuntimeSettings::PostEditChangeProperty

Source/Runtime/IOS/IOSRuntimeSettings/Private/IOSRuntimeSettings.cpp, строка 84 · function

```
void UIOSRuntimeSettings::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 84–115

```
86 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
89 Если (!bSupportsPortraitOrientation && !bSupportsUpsideDownOrientation && !bSupportsLandscapeLeftOrientation && !bSupportsLandscapeRightOrientation)
91   Записывает в bSupportsPortraitOrientation значение true
92   Вызывает UpdateSinglePropertyInConfigFile(GetClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UIOSRuntimeSettings, bSupportsPortraitOrientation)), GetDefaultConfigFilename())
96 Если (!bSupportsMetal && !bSupportsMetalMobileSM5 && !bSupportsMetalMobileSM6)
98   Записывает в bSupportsMetal значение true
99   Вызывает UpdateSinglePropertyInConfigFile(GetClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UIOSRuntimeSettings, bSupportsMetal)), GetDefaultConfigFilename())
102 Если (PropertyChangedEvent.GetPropertyName() == GET_MEMBER_NAME_CHECKED(UIOSRuntimeSettings, MinimumiOSVersion) && (MinimumiOSVersion == EIOSVersion::IOS_15 || MinimumiOSVersion == EIOSVersion::IOS_16))
106   Вызывает FMessageDialog::Open( EAppMsgCategory::Warning, EAppMsgType::Ok, LOCTEXT("MinimumIOSVersionChanged_ShaderStrippingReminder", "You set the Minimum iOS Version to iOS 15 or iOS 16.\n\n" "Remember to disable Metal Shader Stripping (r.Shaders.Symbols=1) to avoid the 'Corrupted library' " "assertion at PSO creation caused by the Xcode 26 / 16.4 metal-strip toolchain."), LOCTEXT("MinimumIOSVersionChanged_Title", "Minimum iOS Version Changed"))
```

<a id="sym-1441079"></a>

## UIOSRuntimeSettings::PostInitProperties

Source/Runtime/IOS/IOSRuntimeSettings/Private/IOSRuntimeSettings.cpp, строка 118 · function

```
void UIOSRuntimeSettings::PostInitProperties()
```

AST · строки 118–180

```
120 Вызывает Super::PostInitProperties()
123 Объявляет — bool bSupportsMetalMRT = false;
124 Если (GConfig->GetBool(TEXT("/Script/IOSRuntimeSettings.IOSRuntimeSettings"), TEXT("bSupportsMetalMRT"), bSupportsMetalMRT, GEngineIni))
126   Записывает в bSupportsMetalMobileSM5 значение bSupportsMetalMRT
127   Вызывает UpdateSinglePropertyInConfigFile( GetClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UIOSRuntimeSettings, bSupportsMetalMobileSM5)), GetDefaultConfigFilename())
130   Вызывает GConfig->RemoveKey(TEXT("/Script/IOSRuntimeSettings.IOSRuntimeSettings"), TEXT("bSupportsMetalMRT"), GEngineIni)
134 Если (!RemoteServerName.IsEmpty() && !RSyncUsername.IsEmpty())
136   Записывает в SSHPrivateKeyLocation значение TEXT("")
138   Объявляет — FString RealRemoteServerName = RemoteServerName;
139   Если (RemoteServerName.Contains(TEXT(":")))
141     Объявляет — FString RemoteServerPort;
142     Вызывает RemoteServerName.Split(TEXT(":"),&RealRemoteServerName,&RemoteServerPort)
144   Объявляет — const FString DefaultKeyFilename = "RemoteToolChainPrivate.key";
145   Объявляет — const FString RelativeFilePathLocation = FPaths::Combine(TEXT("SSHKeys"), *RealRemoteServerName, *RSyncUsername, *DefaultKeyFilename);
147   Объявляет — FString Path = FPlatformMisc::GetEnvironmentVariable(TEXT("APPDATA"));
149   Объявляет — TArray<FString> PossibleKeyLocations;
150   Вызывает PossibleKeyLocations.Add(FPaths::Combine(*FPaths::ProjectDir(), TEXT("Restricted"), TEXT("NotForLicensees"), TEXT("Build"), *RelativeFilePathLocation))
151   Вызывает PossibleKeyLocations.Add(FPaths::Combine(*FPaths::ProjectDir(), TEXT("Restricted"), TEXT("NoRedist"), TEXT("Build"), *RelativeFilePathLocation))
152   Вызывает PossibleKeyLocations.Add(FPaths::Combine(*FPaths::ProjectDir(), TEXT("Build"), *RelativeFilePathLocation))
153   Вызывает PossibleKeyLocations.Add(FPaths::Combine(*FPaths::EngineDir(), TEXT("Restricted"), TEXT("NotForLicensees"), TEXT("Build"), TEXT("NotForLicensees"), *RelativeFilePathLocation))
154   Вызывает PossibleKeyLocations.Add(FPaths::Combine(*FPaths::EngineDir(), TEXT("Restricted"), TEXT("NoRedist"), TEXT("Build"), *RelativeFilePathLocation))
155   Вызывает PossibleKeyLocations.Add(FPaths::Combine(*FPaths::EngineDir(), TEXT("Build"), *RelativeFilePathLocation))
156   Вызывает PossibleKeyLocations.Add(FPaths::Combine(*Path, TEXT("Unreal Engine"), TEXT("UnrealBuildTool"), *RelativeFilePathLocation))
160   Перебор — for (const FString& NextLocation : PossibleKeyLocations)
162     Если (IFileManager::Get().FileSize(*NextLocation) > 0)
164       Записывает в SSHPrivateKeyLocation значение NextLocation
165       Выходит из ближайшего цикла или switch — break;
170 Если ((MinimumiOSVersion < EIOSVersion::IOS_15) && (MinimumiOSVersion != EIOSVersion::IOS_Minimum))
172   Записывает в MinimumiOSVersion значение EIOSVersion::IOS_Minimum
173   Вызывает UpdateSinglePropertyInConfigFile(GetClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UIOSRuntimeSettings, MinimumiOSVersion)), GetDefaultConfigFilename())
175 Если (!bSupportsMetal && !bSupportsMetalMobileSM5 && !bSupportsMetalMobileSM6)
177   Записывает в bSupportsMetal значение true
178   Вызывает UpdateSinglePropertyInConfigFile(GetClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UIOSRuntimeSettings, bSupportsMetal)), GetDefaultConfigFilename())
```

<a id="sym-1441080"></a>

## IMPLEMENT_MODULE

Source/Runtime/IOS/IOSRuntimeSettings/Private/IOSRuntimeSettingsModule.cpp, строка 6 · prototype

```
IMPLEMENT_MODULE(FDefaultModuleImpl,IOSRuntimeSettings)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1441081"></a>

## FIOSLaunchDaemonPong::GENERATED_USTRUCT_BODY

Source/Runtime/IOS/LaunchDaemonMessages/Classes/IOSMessageProtocol.h, строка 23 · prototype

```
FIOSLaunchDaemonPong::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1441082"></a>

## FIOSLaunchDaemonPong::FIOSLaunchDaemonPong

Source/Runtime/IOS/LaunchDaemonMessages/Classes/IOSMessageProtocol.h, строка 61 · function

```
FIOSLaunchDaemonPong::FIOSLaunchDaemonPong()
```

AST · строки 61–66

```
62 Инициализирует — : bCanPowerOff(false) , bCanPowerOn(false) , bIsAuthorized(false) , bCanReboot(false)
66 Пустое тело функции.
```

<a id="sym-1441083"></a>

## FIOSLaunchDaemonPong::FIOSLaunchDaemonPong

Source/Runtime/IOS/LaunchDaemonMessages/Classes/IOSMessageProtocol.h, строка 68 · function

```
FIOSLaunchDaemonPong::FIOSLaunchDaemonPong(FString InDeviceID,FString InDeviceUDID,FString InDeviceName,FString InDeviceStatus,FString InDeviceType,FString InDeviceConnectionType,bool bInCanPowerOff,bool bInCanPowerOn,bool bInCanReboot,bool bIsAuthorized)
```

AST · строки 68–79

```
69 Инициализирует — : DeviceID(InDeviceID) , DeviceUDID(InDeviceUDID) , DeviceName(InDeviceName) , DeviceStatus(InDeviceStatus) , DeviceType(InDeviceType) , DeviceConnectionType(InDeviceConnectionType) , bCanPowerOff(bInCanPowerOff) , bCanPowerOn(bInCanPowerOn) , bIsAuthorized(bIsAuthorized) , bCanReboot(bInCanReboot)
79 Пустое тело функции.
```

<a id="sym-1441084"></a>

## FIOSLaunchDaemonLaunchApp::GENERATED_USTRUCT_BODY

Source/Runtime/IOS/LaunchDaemonMessages/Classes/IOSMessageProtocol.h, строка 86 · prototype

```
FIOSLaunchDaemonLaunchApp::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1441085"></a>

## FIOSLaunchDaemonLaunchApp::FIOSLaunchDaemonLaunchApp

Source/Runtime/IOS/LaunchDaemonMessages/Classes/IOSMessageProtocol.h, строка 94 · function

```
FIOSLaunchDaemonLaunchApp::FIOSLaunchDaemonLaunchApp()
```

AST · строки 94–94

```
94 Пустое тело функции.
```

<a id="sym-1441086"></a>

## FIOSLaunchDaemonLaunchApp::FIOSLaunchDaemonLaunchApp

Source/Runtime/IOS/LaunchDaemonMessages/Classes/IOSMessageProtocol.h, строка 96 · function

```
FIOSLaunchDaemonLaunchApp::FIOSLaunchDaemonLaunchApp(FString InAppID,FString Params)
```

AST · строки 96–99

```
97 Инициализирует — : AppID(InAppID) , Parameters(Params)
99 Пустое тело функции.
```

<a id="sym-1441087"></a>

## FLaunchDaemonMessagesModule::StartupModule

Source/Runtime/IOS/LaunchDaemonMessages/Private/LaunchDaemonMessagesModule.cpp, строка 15 · function

```
void FLaunchDaemonMessagesModule::StartupModule()
```

AST · строки 15–15

```
15 Пустое тело функции.
```

<a id="sym-1441088"></a>

## FLaunchDaemonMessagesModule::ShutdownModule

Source/Runtime/IOS/LaunchDaemonMessages/Private/LaunchDaemonMessagesModule.cpp, строка 17 · function

```
void FLaunchDaemonMessagesModule::ShutdownModule()
```

AST · строки 17–17

```
17 Пустое тело функции.
```

<a id="sym-1441089"></a>

## FLaunchDaemonMessagesModule::SupportsDynamicReloading

Source/Runtime/IOS/LaunchDaemonMessages/Private/LaunchDaemonMessagesModule.cpp, строка 19 · function

```
bool FLaunchDaemonMessagesModule::SupportsDynamicReloading()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 19–22

```
21 Возвращает true
```

<a id="sym-1441090"></a>

## IMPLEMENT_MODULE

Source/Runtime/IOS/LaunchDaemonMessages/Private/LaunchDaemonMessagesModule.cpp, строка 26 · prototype

```
IMPLEMENT_MODULE(FLaunchDaemonMessagesModule,LaunchDaemonMessages)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1441091"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/IOS/MarketplaceKit/Private/MarketplaceKit.cpp, строка 14 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogMarketplaceKit,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1441092"></a>

## IsMarketplaceKitWrapperAvailable

Source/Runtime/IOS/MarketplaceKit/Private/MarketplaceKit.cpp, строка 24 · function

```
bool IsMarketplaceKitWrapperAvailable()
```

Результат определяет оператор != для левого операнда MKW_GetCurrent и правого операнда nullptr.

AST · строки 24–28

```
27 Возвращает MKW_GetCurrent != nullptr
```

<a id="sym-1441093"></a>

## LexToString

Source/Runtime/IOS/MarketplaceKit/Private/MarketplaceKit.cpp, строка 30 · function

```
const FString LexToString(EMarketplaceType Value)
```

AST · строки 30–42

```
32 Выбор ветви — switch (Value)
34   Ветка EMarketplaceType::AppStore
34     Возвращает "AppStore"
35   Ветка EMarketplaceType::TestFlight
35     Возвращает "TestFlight"
36   Ветка EMarketplaceType::Marketplace
36     Возвращает "Marketplace"
37   Ветка EMarketplaceType::Web
37     Возвращает "Web"
38   Ветка EMarketplaceType::Other
38     Возвращает "Other"
39   Ветка default
39     Вызывает checkNoEntry()
39     Операция — [[fallthrough]];
40   Ветка EMarketplaceType::NotAvailable
40     Возвращает "NotAvailable"
```

<a id="sym-1441094"></a>

## LexFromString

Source/Runtime/IOS/MarketplaceKit/Private/MarketplaceKit.cpp, строка 44 · function

```
void LexFromString(EMarketplaceType & OutValue,const TCHAR * InValue)
```

AST · строки 44–75

```
46 Если (FCString::Stricmp(InValue, TEXT("AppStore")) == 0)
48   Записывает в OutValue значение EMarketplaceType::AppStore
50 Иначе
50   Если (FCString::Stricmp(InValue, TEXT("TestFlight")) == 0)
52     Записывает в OutValue значение EMarketplaceType::TestFlight
54   Иначе
54     Если (FCString::Stricmp(InValue, TEXT("Marketplace")) == 0)
56       Записывает в OutValue значение EMarketplaceType::Marketplace
58     Иначе
58       Если (FCString::Stricmp(InValue, TEXT("Web")) == 0)
60         Записывает в OutValue значение EMarketplaceType::Web
62       Иначе
62         Если (FCString::Stricmp(InValue, TEXT("Other")) == 0)
64           Записывает в OutValue значение EMarketplaceType::Other
66         Иначе
66           Если (FCString::Stricmp(InValue, TEXT("NotAvailable")) == 0)
68             Записывает в OutValue значение EMarketplaceType::NotAvailable
70           Иначе
72             Вызывает checkNoEntry()
73             Записывает в OutValue значение EMarketplaceType::NotAvailable
```

<a id="sym-1441095"></a>

## FMarketplaceKitModule::StartupModule

Source/Runtime/IOS/MarketplaceKit/Private/MarketplaceKit.cpp, строка 77 · function

```
void FMarketplaceKitModule::StartupModule()
```

AST · строки 77–100

```
79 Объявляет — FString TestFlightMarketplaceTypeString;
80 Вызывает GConfig->GetString(TEXT("MarketplaceKit"), TEXT("TestFlightMarketplaceType"), TestFlightMarketplaceTypeString, GEngineIni)
81 Вызывает FParse::Value(FCommandLine::Get(), TEXT("TestFlightMarketplaceType="), TestFlightMarketplaceTypeString)
82 Если (!TestFlightMarketplaceTypeString.IsEmpty())
84   Вызывает LexFromString(TestFlightMarketplaceType, *TestFlightMarketplaceTypeString)
87 Вызывает GConfig->GetString(TEXT("MarketplaceKit"), TEXT("TestFlightMarketplaceBundleId"), TestFlightMarketplaceBundleId, GEngineIni)
88 Вызывает FParse::Value(FCommandLine::Get(), TEXT("TestFlightMarketplaceBundleId="), TestFlightMarketplaceBundleId)
90 Вызывает GConfig->GetString(TEXT("MarketplaceKit"), TEXT("TestOverrideEligibilityRegion"), TestOverrideEligibilityRegion, GEngineIni)
91 Вызывает FParse::Value(FCommandLine::Get(), TEXT("TestOverrideEligibilityRegion="), TestOverrideEligibilityRegion)
93 Если (!IsMarketplaceKitWrapperAvailable())
95   Вызывает UE_LOGF(LogMarketplaceKit, Warning, "MarketplaceKitWrapper framework not available, marketplace features will be disabled")
98 Вызывает CacheValue()
99 Вызывает GetEligibilityRegionAsync()
```

<a id="sym-1441096"></a>

## FMarketplaceKitModule::ShutdownModule

Source/Runtime/IOS/MarketplaceKit/Private/MarketplaceKit.cpp, строка 102 · function

```
void FMarketplaceKitModule::ShutdownModule()
```

Выполняет присваивание GPendingEligibilityRegionSelf из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 102–105

```
104 Записывает в GPendingEligibilityRegionSelf значение nullptr
```

<a id="sym-1441097"></a>

## FMarketplaceKitModule::SupportsDynamicReloading

Source/Runtime/IOS/MarketplaceKit/Private/MarketplaceKit.cpp, строка 107 · function

```
bool FMarketplaceKitModule::SupportsDynamicReloading()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 107–110

```
109 Возвращает true
```

<a id="sym-1441098"></a>

## ConvertMarketplaceType

Source/Runtime/IOS/MarketplaceKit/Private/MarketplaceKit.cpp, строка 112 · function

```
EMarketplaceType ConvertMarketplaceType(const long Type)
```

AST · строки 112–124

```
114 Выбор ветви — switch (Type)
116   Ветка 0
116     Возвращает EMarketplaceType::AppStore
117   Ветка 1
117     Возвращает EMarketplaceType::TestFlight
118   Ветка 2
118     Возвращает EMarketplaceType::Marketplace
119   Ветка 3
119     Возвращает EMarketplaceType::Web
120   Ветка 4
120     Возвращает EMarketplaceType::Other
121   Ветка 5
121     Возвращает EMarketplaceType::AppStore
122   Ветка default
122     Возвращает EMarketplaceType::Other
```

<a id="sym-1441099"></a>

## FMarketplaceKitModule::GetCurrentTypeAsync

Source/Runtime/IOS/MarketplaceKit/Private/MarketplaceKit.cpp, строка 126 · function

```
void FMarketplaceKitModule::GetCurrentTypeAsync(TFunction<void (EMarketplaceType Type,const FString & Name)> Callback)
```

AST · строки 126–176

```
128 Если (!IsMarketplaceKitWrapperAvailable())
130   Вызывает Callback(EMarketplaceType::NotAvailable, FString())
131   Завершает вызов без значения
136 Объявляет — static TFunction<void(EMarketplaceType, const FString&)>* PendingGetCurrentCallback = nullptr;
137 Объявляет — static FMarketplaceKitModule* PendingSelf = nullptr;
139 Записывает в PendingGetCurrentCallback значение new TFunction<void(EMarketplaceType, const FString&)>(MoveTemp(Callback))
140 Записывает в PendingSelf значение this
142 Вызывает MKW_GetCurrent([](long Type, const char* Name) { const EMarketplaceType ConvertedType = ConvertMarketplaceType(Type); const FString ConvertedName = FString(UTF8_TO_TCHAR(Name ? Name : "")); UE_LOGF(LogMarketplaceKit, Log, "MKW_GetCurrent callback %ls %ls", *LexToString(ConvertedType), *ConvertedName); if (PendingSelf) { PendingSelf->CachedType = ConvertedType; PendingSelf->CachedName = ConvertedName; PendingSelf->bCachedTypeValid = true; } if (PendingGetCurrentCallback) { EMarketplaceType EffectiveType; FString EffectiveName; if (PendingSelf) { PendingSelf->GetEffectiveType(EffectiveType, EffectiveName); } else { EffectiveType = ConvertedType; EffectiveName = ConvertedName; } (*PendingGetCurrentCallback)(EffectiveType, EffectiveName); delete PendingGetCurrentCallback; PendingGetCurrentCallback = nullptr; PendingSelf = nullptr; } })
```

<a id="sym-1441100"></a>

## FMarketplaceKitModule::GetCurrentTypeAsync::__anonccd4b4fe0102

Source/Runtime/IOS/MarketplaceKit/Private/MarketplaceKit.cpp, строка 143 · function

```
FMarketplaceKitModule::GetCurrentTypeAsync::__anonccd4b4fe0102(long Type, const char* Name)
```

Лямбда AST · строки 143–175

```
142 Захват лямбды — []
144 Объявляет — const EMarketplaceType ConvertedType = ConvertMarketplaceType(Type);
145 Объявляет — const FString ConvertedName = FString(UTF8_TO_TCHAR(Name ? Name : ""));
147 Вызывает UE_LOGF(LogMarketplaceKit, Log, "MKW_GetCurrent callback %ls %ls", *LexToString(ConvertedType), *ConvertedName)
149 Если (PendingSelf)
151   Записывает в PendingSelf->CachedType значение ConvertedType
152   Записывает в PendingSelf->CachedName значение ConvertedName
153   Записывает в PendingSelf->bCachedTypeValid значение true
156 Если (PendingGetCurrentCallback)
158   Объявляет — EMarketplaceType EffectiveType;
159   Объявляет — FString EffectiveName;
160   Если (PendingSelf)
162     Вызывает PendingSelf->GetEffectiveType(EffectiveType, EffectiveName)
164   Иначе
166     Записывает в EffectiveType значение ConvertedType
167     Записывает в EffectiveName значение ConvertedName
170   Вызывает (*PendingGetCurrentCallback)(EffectiveType, EffectiveName)
171   Операция — delete PendingGetCurrentCallback
172   Записывает в PendingGetCurrentCallback значение nullptr
173   Записывает в PendingSelf значение nullptr
```

<a id="sym-1441101"></a>

## FMarketplaceKitModule::RequestCTTokenAsync

Source/Runtime/IOS/MarketplaceKit/Private/MarketplaceKit.cpp, строка 178 · function

```
void FMarketplaceKitModule::RequestCTTokenAsync(TDelegate<void (bool Success,FString Output)> Callback)
```

AST · строки 178–194

```
180 Если (!MKW_RequestCTToken)
182   Вызывает Callback.ExecuteIfBound(false, FString(TEXT("MarketplaceKitWrapper framework not loaded")))
183   Завершает вызов без значения
186 Объявляет — static TDelegate<void(bool, FString)> PendingCTTokenCallback;
187 Записывает в PendingCTTokenCallback значение MoveTemp(Callback)
189 Вызывает MKW_RequestCTToken([](bool Success, const char* Output) { PendingCTTokenCallback.ExecuteIfBound(Success, FString(UTF8_TO_TCHAR(Output ? Output : ""))); PendingCTTokenCallback.Unbind(); })
```

<a id="sym-1441102"></a>

## FMarketplaceKitModule::RequestCTTokenAsync::__anonccd4b4fe0202

Source/Runtime/IOS/MarketplaceKit/Private/MarketplaceKit.cpp, строка 190 · function

```
FMarketplaceKitModule::RequestCTTokenAsync::__anonccd4b4fe0202(bool Success, const char* Output)
```

Лямбда AST · строки 190–193

```
189 Захват лямбды — []
191 Вызывает PendingCTTokenCallback.ExecuteIfBound(Success, FString(UTF8_TO_TCHAR(Output ? Output : "")))
192 Вызывает PendingCTTokenCallback.Unbind()
```

<a id="sym-1441103"></a>

## FMarketplaceKitModule::GetEligibilityRegionAsync

Source/Runtime/IOS/MarketplaceKit/Private/MarketplaceKit.cpp, строка 196 · function

```
void FMarketplaceKitModule::GetEligibilityRegionAsync()
```

AST · строки 196–233

```
201 Если (!MKW_GetEligibilityRegion)
203   Вызывает UE_LOGF(LogMarketplaceKit, Warning, "CTC Reporting: Cannot initialize eligibility region.")
204   Завершает вызов без значения
207 Вызывает UE_LOGF(LogMarketplaceKit, Verbose, "CTC Reporting: Querying eligibility region")
211 Записывает в GPendingEligibilityRegionSelf значение this
213 Вызывает MKW_GetEligibilityRegion([](bool Success, const char* Output) { const FString OutputString(UTF8_TO_TCHAR(Output ? Output : "")); if (GPendingEligibilityRegionSelf) { if (Success) { GPendingEligibilityRegionSelf->CachedEligibilityRegion = OutputString; } // Store with default seq_cst ordering ensures CachedEligibilityRegion is visible to // any thread that subsequently loads bCachedEligibilityRegionInitialized and sees true. GPendingEligibilityRegionSelf->bCachedEligibilityRegionInitialized.Store(true); GPendingEligibilityRegionSelf = nullptr; UE_LOGF(LogMarketplaceKit, Verbose, "CTC Reporting: [%ls] Obtained eligibility region [%ls]", Success ? TEXT("SUCCESS") : TEXT("FAILURE"), *OutputString); } })
```

<a id="sym-1441104"></a>

## FMarketplaceKitModule::GetEligibilityRegionAsync::__anonccd4b4fe0302

Source/Runtime/IOS/MarketplaceKit/Private/MarketplaceKit.cpp, строка 214 · function

```
FMarketplaceKitModule::GetEligibilityRegionAsync::__anonccd4b4fe0302(bool Success, const char* Output)
```

Лямбда AST · строки 214–232

```
213 Захват лямбды — []
215 Объявляет — const FString OutputString(UTF8_TO_TCHAR(Output ? Output : ""));
217 Если (GPendingEligibilityRegionSelf)
219   Если (Success)
221     Записывает в GPendingEligibilityRegionSelf->CachedEligibilityRegion значение OutputString
226   Вызывает GPendingEligibilityRegionSelf->bCachedEligibilityRegionInitialized.Store(true)
227   Записывает в GPendingEligibilityRegionSelf значение nullptr
229   Вызывает UE_LOGF(LogMarketplaceKit, Verbose, "CTC Reporting: [%ls] Obtained eligibility region [%ls]", Success ? TEXT("SUCCESS") : TEXT("FAILURE"), *OutputString)
```

<a id="sym-1441105"></a>

## FMarketplaceKitModule::GetEligibilityRegionStatic

Source/Runtime/IOS/MarketplaceKit/Private/MarketplaceKit.cpp, строка 235 · function

```
FString FMarketplaceKitModule::GetEligibilityRegionStatic()
```

AST · строки 235–257

```
237 Если (CVarForceEmptyEligibilityRegion.GetValueOnAnyThread())
239   Вызывает UE_LOGF(LogMarketplaceKit, Verbose, "CTC Reporting: Force empty eligibility region is set, returning empty string.")
240   Возвращает FString()
243 Если (FMarketplaceKitModule* Module = FModuleManager::LoadModulePtr<FMarketplaceKitModule>(TEXT("MarketplaceKit")))
245   Если (!Module->TestOverrideEligibilityRegion.IsEmpty())
247     Вызывает UE_LOGF(LogMarketplaceKit, Verbose, "CTC Reporting: Using overridden eligibility region [%ls]", *Module->TestOverrideEligibilityRegion)
248     Возвращает Module->TestOverrideEligibilityRegion
251   Если (Module->bCachedEligibilityRegionInitialized.Load())
253     Возвращает Module->CachedEligibilityRegion
256 Возвращает FString()
```

<a id="sym-1441106"></a>

## FMarketplaceKitModule::GetCurrentType

Source/Runtime/IOS/MarketplaceKit/Private/MarketplaceKit.cpp, строка 259 · function

```
void FMarketplaceKitModule::GetCurrentType(EMarketplaceType & OutType,FString & OutName)
```

AST · строки 259–263

```
261 Вызывает CacheValue()
262 Вызывает GetEffectiveType(OutType, OutName)
```

<a id="sym-1441107"></a>

## FMarketplaceKitModule::GetCurrentTypeStatic

Source/Runtime/IOS/MarketplaceKit/Private/MarketplaceKit.cpp, строка 265 · function

```
EMarketplaceType FMarketplaceKitModule::GetCurrentTypeStatic()
```

AST · строки 265–274

```
267 Объявляет — EMarketplaceType Result = EMarketplaceType::NotAvailable;
268 Если (FMarketplaceKitModule* MarketplaceKitModule = FModuleManager::LoadModulePtr<FMarketplaceKitModule>(TEXT("MarketplaceKit")))
270   Объявляет — FString Unused;
271   Вызывает MarketplaceKitModule->GetCurrentType(Result, Unused)
273 Возвращает Result
```

<a id="sym-1441108"></a>

## FMarketplaceKitModule::GetCurrentTypeAsString

Source/Runtime/IOS/MarketplaceKit/Private/MarketplaceKit.cpp, строка 276 · function

```
FString FMarketplaceKitModule::GetCurrentTypeAsString()
```

AST · строки 276–304

```
278 Вызывает CacheValue()
280 Объявляет — TStringBuilder<256> Result;
282 Объявляет — EMarketplaceType EffectiveType;
283 Объявляет — FString EffectiveName;
284 Вызывает GetEffectiveType(EffectiveType, EffectiveName)
286 Выбор ветви — switch (EffectiveType)
288   Ветка EMarketplaceType::AppStore
288     Вызывает Result.Append(TEXT("AppStore"))
288     Выходит из ближайшего цикла или switch — break;
289   Ветка EMarketplaceType::TestFlight
289     Вызывает Result.Append(TEXT("TestFlight"))
289     Выходит из ближайшего цикла или switch — break;
290   Ветка EMarketplaceType::Marketplace
290     Вызывает Result.Append(TEXT("Marketplace"))
290     Выходит из ближайшего цикла или switch — break;
291   Ветка EMarketplaceType::Web
291     Вызывает Result.Append(TEXT("Web"))
291     Выходит из ближайшего цикла или switch — break;
292   Ветка EMarketplaceType::NotAvailable
292     Вызывает Result.Append(TEXT("NotAvailable"))
292     Выходит из ближайшего цикла или switch — break;
293   Ветка EMarketplaceType::Other
293     Операция — [[fallthrough]];
294   Ветка default
294     Вызывает Result.Append(TEXT("Other"))
294     Выходит из ближайшего цикла или switch — break;
297 Если (EffectiveType == EMarketplaceType::Marketplace && !EffectiveName.IsEmpty())
299   Вызывает Result.Append(TEXT("-"))
300   Вызывает Result.Append(MoveTemp(EffectiveName))
303 Возвращает *Result
```

<a id="sym-1441109"></a>

## FMarketplaceKitModule::GetCurrentTypeAsStringStatic

Source/Runtime/IOS/MarketplaceKit/Private/MarketplaceKit.cpp, строка 306 · function

```
FString FMarketplaceKitModule::GetCurrentTypeAsStringStatic()
```

AST · строки 306–313

```
308 Если (FMarketplaceKitModule* MarketplaceKitModule = FModuleManager::LoadModulePtr<FMarketplaceKitModule>(TEXT("MarketplaceKit")))
310   Возвращает MarketplaceKitModule->GetCurrentTypeAsString()
312 Возвращает FString()
```

<a id="sym-1441110"></a>

## FMarketplaceKitModule::GetMarketplaceBundleIdStatic

Source/Runtime/IOS/MarketplaceKit/Private/MarketplaceKit.cpp, строка 315 · function

```
FString FMarketplaceKitModule::GetMarketplaceBundleIdStatic()
```

AST · строки 315–328

```
317 Если (FMarketplaceKitModule* MarketplaceKitModule = FModuleManager::LoadModulePtr<FMarketplaceKitModule>(TEXT("MarketplaceKit")))
319   Объявляет — EMarketplaceType Type;
320   Объявляет — FString Name;
321   Вызывает MarketplaceKitModule->GetCurrentType(Type, Name)
322   Если (Type == EMarketplaceType::Marketplace)
324     Возвращает Name
327 Возвращает FString()
```

<a id="sym-1441111"></a>

## FMarketplaceKitModule::IsTestFlight

Source/Runtime/IOS/MarketplaceKit/Private/MarketplaceKit.cpp, строка 330 · function

```
bool FMarketplaceKitModule::IsTestFlight()
```

AST · строки 330–334

```
332 Вызывает CacheValue()
333 Возвращает CachedType == EMarketplaceType::TestFlight
```

<a id="sym-1441112"></a>

## FMarketplaceKitModule::IsTestFlightStatic

Source/Runtime/IOS/MarketplaceKit/Private/MarketplaceKit.cpp, строка 336 · function

```
bool FMarketplaceKitModule::IsTestFlightStatic()
```

AST · строки 336–343

```
338 Если (FMarketplaceKitModule* MarketplaceKitModule = FModuleManager::LoadModulePtr<FMarketplaceKitModule>(TEXT("MarketplaceKit")))
340   Возвращает MarketplaceKitModule->IsTestFlight()
342 Возвращает false
```

<a id="sym-1441113"></a>

## FMarketplaceKitModule::CacheValue

Source/Runtime/IOS/MarketplaceKit/Private/MarketplaceKit.cpp, строка 345 · function

```
void FMarketplaceKitModule::CacheValue()
```

AST · строки 345–385

```
347 Если (bCachedTypeValid)
349   Завершает вызов без значения
352 Если (!IsMarketplaceKitWrapperAvailable())
354   Завершает вызов без значения
359 Объявляет — dispatch_semaphore_t Semaphore = dispatch_semaphore_create(0);
361 Объявляет — static EMarketplaceType* PendingCacheType = nullptr;
362 Объявляет — static FString* PendingCacheName = nullptr;
363 Объявляет — static bool* PendingCacheValid = nullptr;
364 Объявляет — static dispatch_semaphore_t PendingCacheSemaphore = nullptr;
366 Записывает в PendingCacheType значение &CachedType
367 Записывает в PendingCacheName значение &CachedName
368 Записывает в PendingCacheValid значение &bCachedTypeValid
369 Записывает в PendingCacheSemaphore значение Semaphore
371 Вызывает MKW_GetCurrent([](long Type, const char* Name) { *PendingCacheType = ConvertMarketplaceType(Type); *PendingCacheName = FString(UTF8_TO_TCHAR(Name ? Name : "")); *PendingCacheValid = true; UE_LOGF(LogMarketplaceKit, Log, "MKW_GetCurrent CacheValue callback %ls %ls", *LexToString(*PendingCacheType), **PendingCacheName); dispatch_semaphore_signal(PendingCacheSemaphore); })
383 Вызывает dispatch_semaphore_wait(Semaphore, DISPATCH_TIME_FOREVER)
384 Вызывает dispatch_release(Semaphore)
```

<a id="sym-1441114"></a>

## FMarketplaceKitModule::CacheValue::__anonccd4b4fe0402

Source/Runtime/IOS/MarketplaceKit/Private/MarketplaceKit.cpp, строка 372 · function

```
FMarketplaceKitModule::CacheValue::__anonccd4b4fe0402(long Type, const char* Name)
```

Лямбда AST · строки 372–380

```
371 Захват лямбды — []
373 Записывает в *PendingCacheType значение ConvertMarketplaceType(Type)
374 Записывает в *PendingCacheName значение FString(UTF8_TO_TCHAR(Name ? Name : ""))
375 Записывает в *PendingCacheValid значение true
377 Вызывает UE_LOGF(LogMarketplaceKit, Log, "MKW_GetCurrent CacheValue callback %ls %ls", *LexToString(*PendingCacheType), **PendingCacheName)
379 Вызывает dispatch_semaphore_signal(PendingCacheSemaphore)
```

<a id="sym-1441115"></a>

## FMarketplaceKitModule::GetEffectiveType

Source/Runtime/IOS/MarketplaceKit/Private/MarketplaceKit.cpp, строка 387 · function

```
void FMarketplaceKitModule::GetEffectiveType(EMarketplaceType & OutType,FString & OutName)
```

AST · строки 387–399

```
389 Если (CachedType == EMarketplaceType::TestFlight // Other == run from XCode || CachedType == EMarketplaceType::Other)
393   Записывает в OutType значение TestFlightMarketplaceType
394   Записывает в OutName значение TestFlightMarketplaceBundleId
395   Завершает вызов без значения
397 Записывает в OutType значение CachedType
398 Записывает в OutName значение CachedName
```

<a id="sym-1441116"></a>

## IMPLEMENT_MODULE

Source/Runtime/IOS/MarketplaceKit/Private/MarketplaceKit.cpp, строка 401 · prototype

```
IMPLEMENT_MODULE(FMarketplaceKitModule,MarketplaceKit)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1441117"></a>

## MKW_GetCurrent

Source/Runtime/IOS/MarketplaceKit/Private/MarketplaceKitWrapperAPI.h, строка 20 · prototype

```
void MKW_GetCurrent(MKW_GetCurrentCallback Callback)
```

Реализация для этой записи пока не установлена.

<a id="sym-1441118"></a>

## MKW_RequestCTToken

Source/Runtime/IOS/MarketplaceKit/Private/MarketplaceKitWrapperAPI.h, строка 21 · prototype

```
void MKW_RequestCTToken(MKW_BoolStringCallback Callback)
```

Реализация для этой записи пока не установлена.

<a id="sym-1441119"></a>

## MKW_GetEligibilityRegion

Source/Runtime/IOS/MarketplaceKit/Private/MarketplaceKitWrapperAPI.h, строка 22 · prototype

```
void MKW_GetEligibilityRegion(MKW_BoolStringCallback Callback)
```

Реализация для этой записи пока не установлена.

<a id="sym-1441120"></a>

## LexToString

Source/Runtime/IOS/MarketplaceKit/Public/MarketplaceKit.h, строка 19 · prototype

```
const FString LexToString(EMarketplaceType Value)
```

[Разбор связанной реализации](symbols-1442.md#sym-1441093)

<a id="sym-1441121"></a>

## LexFromString

Source/Runtime/IOS/MarketplaceKit/Public/MarketplaceKit.h, строка 20 · prototype

```
void LexFromString(EMarketplaceType & OutValue,const TCHAR * InValue)
```

[Разбор связанной реализации](symbols-1442.md#sym-1441094)

<a id="sym-1441122"></a>

## FMarketplaceKitModule::StartupModule

Source/Runtime/IOS/MarketplaceKit/Public/MarketplaceKit.h, строка 25 · prototype

```
void FMarketplaceKitModule::StartupModule()
```

[Разбор связанной реализации](symbols-1442.md#sym-1441095)

<a id="sym-1441123"></a>

## FMarketplaceKitModule::ShutdownModule

Source/Runtime/IOS/MarketplaceKit/Public/MarketplaceKit.h, строка 26 · prototype

```
void FMarketplaceKitModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-1442.md#sym-1441096)

<a id="sym-1441124"></a>

## FMarketplaceKitModule::SupportsDynamicReloading

Source/Runtime/IOS/MarketplaceKit/Public/MarketplaceKit.h, строка 27 · prototype

```
bool FMarketplaceKitModule::SupportsDynamicReloading()
```

[Разбор связанной реализации](symbols-1442.md#sym-1441097)

<a id="sym-1441125"></a>

## FMarketplaceKitModule::GetCurrentTypeAsync

Source/Runtime/IOS/MarketplaceKit/Public/MarketplaceKit.h, строка 29 · prototype

```
void FMarketplaceKitModule::GetCurrentTypeAsync(TFunction<void (EMarketplaceType Type,const FString & Name)> Callback)
```

[Разбор связанной реализации](symbols-1442.md#sym-1441099)

<a id="sym-1441126"></a>

## FMarketplaceKitModule::RequestCTTokenAsync

Source/Runtime/IOS/MarketplaceKit/Public/MarketplaceKit.h, строка 30 · prototype

```
void FMarketplaceKitModule::RequestCTTokenAsync(TDelegate<void (bool Success,FString Output)> Callback)
```

[Разбор связанной реализации](symbols-1442.md#sym-1441101)

<a id="sym-1441127"></a>

## FMarketplaceKitModule::GetEligibilityRegionStatic

Source/Runtime/IOS/MarketplaceKit/Public/MarketplaceKit.h, строка 31 · prototype

```
FString FMarketplaceKitModule::GetEligibilityRegionStatic()
```

[Разбор связанной реализации](symbols-1442.md#sym-1441105)

<a id="sym-1441128"></a>

## FMarketplaceKitModule::GetCurrentType

Source/Runtime/IOS/MarketplaceKit/Public/MarketplaceKit.h, строка 34 · prototype

```
void FMarketplaceKitModule::GetCurrentType(EMarketplaceType & OutType,FString & OutName)
```

[Разбор связанной реализации](symbols-1442.md#sym-1441106)

Комментарий исходника

```
Returns the MarketplaceType, and BundleId
```

<a id="sym-1441129"></a>

## FMarketplaceKitModule::GetCurrentTypeStatic

Source/Runtime/IOS/MarketplaceKit/Public/MarketplaceKit.h, строка 36 · prototype

```
EMarketplaceType FMarketplaceKitModule::GetCurrentTypeStatic()
```

[Разбор связанной реализации](symbols-1442.md#sym-1441107)

Комментарий исходника

```
Returns the MarketplaceType
```

<a id="sym-1441130"></a>

## FMarketplaceKitModule::GetMarketplaceBundleIdStatic

Source/Runtime/IOS/MarketplaceKit/Public/MarketplaceKit.h, строка 38 · prototype

```
FString FMarketplaceKitModule::GetMarketplaceBundleIdStatic()
```

[Разбор связанной реализации](symbols-1442.md#sym-1441110)

Комментарий исходника

```
Returns the BundleId of the Marketplace, when MarketplaceType == Marketplace
```

<a id="sym-1441131"></a>

## FMarketplaceKitModule::GetCurrentTypeAsString

Source/Runtime/IOS/MarketplaceKit/Public/MarketplaceKit.h, строка 40 · prototype

```
FString FMarketplaceKitModule::GetCurrentTypeAsString()
```

[Разбор связанной реализации](symbols-1442.md#sym-1441108)

<a id="sym-1441132"></a>

## FMarketplaceKitModule::GetCurrentTypeAsStringStatic

Source/Runtime/IOS/MarketplaceKit/Public/MarketplaceKit.h, строка 41 · prototype

```
FString FMarketplaceKitModule::GetCurrentTypeAsStringStatic()
```

[Разбор связанной реализации](symbols-1442.md#sym-1441109)

<a id="sym-1441133"></a>

## FMarketplaceKitModule::IsTestFlight

Source/Runtime/IOS/MarketplaceKit/Public/MarketplaceKit.h, строка 44 · prototype

```
bool FMarketplaceKitModule::IsTestFlight()
```

[Разбор связанной реализации](symbols-1442.md#sym-1441111)

Комментарий исходника

```
When installed from TestFlight, GetCurrentType etc above can return an emulated value for EMarketplaceType. If you _really_ need to know if you're running from TestFlight, this will tell you.
```

<a id="sym-1441134"></a>

## FMarketplaceKitModule::IsTestFlightStatic

Source/Runtime/IOS/MarketplaceKit/Public/MarketplaceKit.h, строка 45 · prototype

```
bool FMarketplaceKitModule::IsTestFlightStatic()
```

[Разбор связанной реализации](symbols-1442.md#sym-1441112)

<a id="sym-1441135"></a>

## FMarketplaceKitModule::GetEligibilityRegionAsync

Source/Runtime/IOS/MarketplaceKit/Public/MarketplaceKit.h, строка 48 · prototype

```
void FMarketplaceKitModule::GetEligibilityRegionAsync()
```

[Разбор связанной реализации](symbols-1442.md#sym-1441103)

<a id="sym-1441136"></a>

## FMarketplaceKitModule::CacheValue

Source/Runtime/IOS/MarketplaceKit/Public/MarketplaceKit.h, строка 62 · prototype

```
void FMarketplaceKitModule::CacheValue()
```

[Разбор связанной реализации](symbols-1442.md#sym-1441113)

<a id="sym-1441137"></a>

## FMarketplaceKitModule::GetEffectiveType

Source/Runtime/IOS/MarketplaceKit/Public/MarketplaceKit.h, строка 65 · prototype

```
void FMarketplaceKitModule::GetEffectiveType(EMarketplaceType & OutType,FString & OutName)
```

[Разбор связанной реализации](symbols-1442.md#sym-1441115)

Комментарий исходника

```
Redirects TestFlight to an emulated Type/Name set by CVar for testing.
```

<a id="sym-1441138"></a>

## MKW_GetEligibilityRegion

Source/Runtime/IOS/MarketplaceKitWrapper/MarketplaceKitWrapper.h, строка 391 · prototype

```
SWIFT_EXTERN void MKW_GetEligibilityRegion(void (* _Nonnull callback)(BOOL,char const * _Nullable))
```

Реализация для этой записи пока не установлена.

<a id="sym-1441139"></a>

## MKW_RequestCTToken

Source/Runtime/IOS/MarketplaceKitWrapper/MarketplaceKitWrapper.h, строка 393 · prototype

```
SWIFT_EXTERN void MKW_RequestCTToken(void (* _Nonnull callback)(BOOL,char const * _Nullable))
```

Реализация для этой записи пока не установлена.

<a id="sym-1441140"></a>

## IPC::FSynchronizedInterprocessMemory::FSynchronizedInterprocessMemory

Source/Runtime/IPC/Public/IPC.h, строка 28 · function

```
IPC::FSynchronizedInterprocessMemory::FSynchronizedInterprocessMemory(FPlatformProcess::FSemaphore * InMutex,FPlatformMemory::FSharedMemoryRegion * InMemory)
```

AST · строки 28–34

```
29 Инициализирует — : Mutex(InMutex) , Memory(InMemory)
32 Вызывает check(Mutex)
33 Вызывает check(Memory)
```

<a id="sym-1441141"></a>

## IPC::FSynchronizedInterprocessMemory::~FSynchronizedInterprocessMemory

Source/Runtime/IPC/Public/IPC.h, строка 41 · function

```
IPC::FSynchronizedInterprocessMemory::~FSynchronizedInterprocessMemory()
```

AST · строки 41–54

```
43 Если (Mutex)
45   Вызывает FPlatformProcess::DeleteInterprocessSynchObject(Mutex)
46   Записывает в Mutex значение NULL
49 Если (Memory)
51   Вызывает FPlatformMemory::UnmapNamedSharedMemoryRegion(Memory)
52   Записывает в Memory значение NULL
```

<a id="sym-1441142"></a>

## IPC::FSynchronizedInterprocessMemory::Create

Source/Runtime/IPC/Public/IPC.h, строка 59 · function

```
FSynchronizedInterprocessMemory * IPC::FSynchronizedInterprocessMemory::Create(const TCHAR * Name,SIZE_T Size)
```

AST · строки 59–81

```
61 Объявляет — FPlatformMemory::FSharedMemoryRegion * Memory = FPlatformMemory::MapNamedSharedMemoryRegion(Name, true, FPlatformMemory::ESharedMemoryAccess::Read | FPlatformMemory::ESharedMemoryAccess::Write, Size);
64 Если (!Memory)
66   Возвращает NULL
70 Вызывает check(Memory->GetAddress())
71 Вызывает FMemory::Memzero(Memory->GetAddress(), Memory->GetSize())
73 Объявляет — FPlatformProcess::FSemaphore * Mutex = FPlatformProcess::NewInterprocessSynchObject(Name, true);
74 Если (!Mutex)
76   Вызывает FPlatformMemory::UnmapNamedSharedMemoryRegion(Memory)
77   Возвращает NULL
80 Возвращает new FSynchronizedInterprocessMemory(Mutex, Memory)
```

<a id="sym-1441143"></a>

## IPC::FSynchronizedInterprocessMemory::OpenExisting

Source/Runtime/IPC/Public/IPC.h, строка 86 · function

```
FSynchronizedInterprocessMemory * IPC::FSynchronizedInterprocessMemory::OpenExisting(const TCHAR * Name,SIZE_T Size)
```

AST · строки 86–104

```
88 Объявляет — FPlatformMemory::FSharedMemoryRegion * Memory = FPlatformMemory::MapNamedSharedMemoryRegion(Name, false, FPlatformMemory::ESharedMemoryAccess::Read | FPlatformMemory::ESharedMemoryAccess::Write, Size);
91 Если (!Memory)
93   Возвращает NULL
96 Объявляет — FPlatformProcess::FSemaphore * Mutex = FPlatformProcess::NewInterprocessSynchObject(Name, false);
97 Если (!Mutex)
99   Вызывает FPlatformMemory::UnmapNamedSharedMemoryRegion(Memory)
100   Возвращает NULL
103 Возвращает new FSynchronizedInterprocessMemory(Mutex, Memory)
```

<a id="sym-1441144"></a>

## IPC::FSynchronizedInterprocessMemory::Write

Source/Runtime/IPC/Public/IPC.h, строка 114 · function

```
bool IPC::FSynchronizedInterprocessMemory::Write(const FString & String,uint32 MaxMillisecondsToWait=0)
```

AST · строки 114–140

```
116 Вызывает check(Mutex)
117 Вызывает check(Memory)
120 Если (!MaxMillisecondsToWait)
122   Вызывает Mutex->Lock()
124 Иначе
126   Если (!Mutex->TryLock(MaxMillisecondsToWait * 1000000ULL))
128     Возвращает false
133 Объявляет — TCHAR* RawMemory = reinterpret_cast< TCHAR* >(Memory->GetAddress() );
134 Вызывает FCString::Strncpy(RawMemory, *String, Memory->GetSize())
137 Вызывает Mutex->Unlock()
139 Возвращает true
```

<a id="sym-1441145"></a>

## IPC::FSynchronizedInterprocessMemory::Read

Source/Runtime/IPC/Public/IPC.h, строка 150 · function

```
bool IPC::FSynchronizedInterprocessMemory::Read(FString & OutString,uint32 MaxMillisecondsToWait=0)
```

AST · строки 150–176

```
152 Вызывает check(Mutex)
153 Вызывает check(Memory)
156 Если (!MaxMillisecondsToWait)
158   Вызывает Mutex->Lock()
160 Иначе
162   Если (!Mutex->TryLock(MaxMillisecondsToWait * 1000000ULL))
164     Возвращает false
169 Объявляет — const TCHAR* RawMemory = reinterpret_cast< const TCHAR* >( Memory->GetAddress() );
170 Записывает в OutString значение FString(RawMemory)
173 Вызывает Mutex->Unlock()
175 Возвращает true
```

<a id="sym-1441146"></a>

## IIPCModule::Get

Source/Runtime/IPC/Public/IPCModule.h, строка 24 · function

```
IIPCModule & IIPCModule::Get()
```

Границы Ctags · строки 24–27

```
26 Возвращает FModuleManager::LoadModuleChecked< IIPCModule >("IPC")
```

<a id="sym-1441147"></a>

## IIPCModule::IsAvailable

Source/Runtime/IPC/Public/IPCModule.h, строка 34 · function

```
bool IIPCModule::IsAvailable()
```

AST · строки 34–37

```
36 Возвращает FModuleManager::Get().IsModuleLoaded("IPC")
```

<a id="sym-1441148"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/ImageCore/Private/DDSFile.cpp, строка 6 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogDDSFile,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1441149"></a>

## UE::DDS::MakeFOURCC

Source/Runtime/ImageCore/Private/DDSFile.cpp, строка 11 · function

```
uint32 UE::DDS::MakeFOURCC(uint32 a,uint32 b,uint32 c,uint32 d)
```

AST · строки 11–11

```
11 Возвращает ((a) | ((b) << 8) | ((c) << 16) | ((d) << 24))
```

<a id="sym-1441150"></a>

## UE::DDS::DXGIFormatGetName

Source/Runtime/ImageCore/Private/DDSFile.cpp, строка 91 · function

```
const TCHAR * UE::DDS::DXGIFormatGetName(EDXGIFormat fmt)
```

AST файла с фрагментами · строки 91–112

```
93 Объявляет — static const FDXGIFormatName FormatList[] = { #define RGBFMT(name,id,bypu) { EDXGIFormat::name, TEXT(#name) }, #define BCNFMT(name,id,bypu) { EDXGIFormat::name, TEXT(#name) }, #define ODDFMT(name,id) { EDXGIFormat::name, TEXT(#name) }, UE_DXGI_FORMAT_LIST #undef RGBFMT #undef BCNFMT #undef ODDFMT };
104 Цикл — for(size_t i = 0; i < sizeof(FormatList) / sizeof(*FormatList); ++i)
106   Если (FormatList[i].Format == fmt)
108     Возвращает FormatList[i].Name
111 Возвращает FormatList[0].Name
```

<a id="sym-1441151"></a>

## UE::DDS::DXGIFormatFindInTableImpl

Source/Runtime/ImageCore/Private/DDSFile.cpp, строка 140 · function

```
int UE::DDS::DXGIFormatFindInTableImpl(const EDXGIFormat * InTable,int InCount,EDXGIFormat InFormat)
```

AST · строки 140–151

```
142 Цикл — for (int i = 0; i < InCount; ++i)
144   Если (InTable[i] == InFormat)
146     Возвращает i
150 Возвращает -1
```

<a id="sym-1441152"></a>

## UE::DDS::DXGIFormatFindInTable

Source/Runtime/ImageCore/Private/DDSFile.cpp, строка 154 · function

```
int UE::DDS::DXGIFormatFindInTable(const EDXGIFormat (& InTable)[N],EDXGIFormat InFormat)
```

Возвращает результат DXGIFormatFindInTableImpl с аргументами InTable, N, InFormat. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 154–157

```
156 Возвращает DXGIFormatFindInTableImpl(InTable, N, InFormat)
```

<a id="sym-1441153"></a>

## UE::DDS::DXGIFormatIsSRGB

Source/Runtime/ImageCore/Private/DDSFile.cpp, строка 159 · function

```
bool UE::DDS::DXGIFormatIsSRGB(EDXGIFormat Format)
```

AST · строки 159–163

```
161 Объявляет — int idx = DXGIFormatFindInTable(DXGIFormatSRGBTable, Format);
162 Возвращает idx >= 0 && ((idx & 1) == 1)
```

<a id="sym-1441154"></a>

## UE::DDS::DXGIFormatHasLinearAndSRGBForm

Source/Runtime/ImageCore/Private/DDSFile.cpp, строка 165 · function

```
bool UE::DDS::DXGIFormatHasLinearAndSRGBForm(EDXGIFormat Format)
```

AST · строки 165–169

```
167 Объявляет — int idx = DXGIFormatFindInTable(DXGIFormatSRGBTable, Format);
168 Возвращает idx >= 0
```

<a id="sym-1441155"></a>

## UE::DDS::DXGIFormatRemoveSRGB

Source/Runtime/ImageCore/Private/DDSFile.cpp, строка 171 · function

```
EDXGIFormat UE::DDS::DXGIFormatRemoveSRGB(EDXGIFormat fmt)
```

AST · строки 171–182

```
173 Объявляет — int idx = DXGIFormatFindInTable(DXGIFormatSRGBTable, fmt);
174 Если (idx >= 0)
176   Возвращает DXGIFormatSRGBTable[idx & ~1]
178 Иначе
180   Возвращает fmt
```

<a id="sym-1441156"></a>

## UE::DDS::DXGIFormatAddSRGB

Source/Runtime/ImageCore/Private/DDSFile.cpp, строка 184 · function

```
EDXGIFormat UE::DDS::DXGIFormatAddSRGB(EDXGIFormat fmt)
```

AST · строки 184–195

```
186 Объявляет — int idx = DXGIFormatFindInTable(DXGIFormatSRGBTable, fmt);
187 Если (idx >= 0)
189   Возвращает DXGIFormatSRGBTable[idx | 1]
191 Иначе
193   Возвращает fmt
```

<a id="sym-1441157"></a>

## UE::DDS::DXGIFormatGetInfo

Source/Runtime/ImageCore/Private/DDSFile.cpp, строка 298 · function

```
const FDXGIFormatInfo * UE::DDS::DXGIFormatGetInfo(EDXGIFormat InFormat)
```

AST · строки 298–316

```
302 Если (InFormat == EDXGIFormat::UNKNOWN)
304   Возвращает 0
307 Цикл — for (size_t i = 0; i < sizeof(SupportedFormatList)/sizeof(*SupportedFormatList); ++i)
309   Если (InFormat == SupportedFormatList[i].Format)
311     Возвращает &SupportedFormatList[i]
315 Возвращает 0
```

<a id="sym-1441158"></a>

## UE::DDS::DXGIFormatFromDDS9Header

Source/Runtime/ImageCore/Private/DDSFile.cpp, строка 318 · function

```
EDXGIFormat UE::DDS::DXGIFormatFromDDS9Header(const FDDSHeaderWithMagic * InDDSHeader)
```

AST · строки 318–349

```
322 Объявляет — const FDDSPixelFormat &ddpf = InDDSHeader->ddspf;
323 Если (ddpf.flags & DDPF_FOURCC)
325   Цикл — for (size_t i = 0; i < sizeof(FOURCCToDXGITable)/sizeof(*FOURCCToDXGITable); ++i)
327     Если (ddpf.fourCC == FOURCCToDXGITable[i].fourcc)
329       Возвращает FOURCCToDXGITable[i].Format
333 Иначе
335   Объявляет — uint32 type_flags = ddpf.flags & (DDPF_RGB | DDPF_LUMINANCE | DDPF_ALPHA | DDPF_BUMPDUDV);
336   Цикл — for (size_t i = 0; i < sizeof(BitmaskToDXGITable)/sizeof(*BitmaskToDXGITable); ++i)
338     Объявляет — const FBitmaskToDXGI *fmt = &BitmaskToDXGITable[i];
339     Если (type_flags == fmt->Flags && ddpf.RGBBitCount == fmt->Bits && ddpf.RBitMask == fmt->RMask && ddpf.GBitMask == fmt->GMask && ddpf.BBitMask == fmt->BMask && ddpf.ABitMask == fmt->AMask)
343       Возвращает fmt->Format
348 Возвращает EDXGIFormat::UNKNOWN
```

<a id="sym-1441159"></a>

## UE::DDS::MipDimension

Source/Runtime/ImageCore/Private/DDSFile.cpp, строка 351 · function

```
uint32 UE::DDS::MipDimension(uint32 dim,uint32 level)
```

AST · строки 351–358

```
353 Вызывает check( level <= FDDSFile::MAX_MIPS_SUPPORTED )
356 Объявляет — uint32 x = dim >> level;
357 Возвращает x ? x : 1
```

<a id="sym-1441160"></a>

## UE::DDS::InitMip

Source/Runtime/ImageCore/Private/DDSFile.cpp, строка 360 · function

```
void UE::DDS::InitMip(FDDSMip * InMip,uint32 InWidth,uint32 InHeight,uint32 InDepth,const FDXGIFormatInfo * InFormatInfo)
```

AST · строки 360–372

```
362 Объявляет — uint32 width_u = (InWidth + InFormatInfo->UnitWidth-1) / InFormatInfo->UnitWidth;
363 Объявляет — uint32 height_u = (InHeight + InFormatInfo->UnitHeight-1) / InFormatInfo->UnitHeight;
365 Записывает в InMip->Width значение InWidth
366 Записывает в InMip->Height значение InHeight
367 Записывает в InMip->Depth значение InDepth
368 Записывает в InMip->RowStride значение (int64)width_u * InFormatInfo->UnitBytes
369 Записывает в InMip->SliceStride значение (int64)height_u * InMip->RowStride
370 Записывает в InMip->DataSize значение (int64)InDepth * InMip->SliceStride
371 Записывает в InMip->Data значение 0
```

<a id="sym-1441161"></a>

## UE::DDS::InitMips

Source/Runtime/ImageCore/Private/DDSFile.cpp, строка 374 · function

```
int64 UE::DDS::InitMips(FDDSFile * InDDS,const FDXGIFormatInfo * InFormatInfo)
```

AST · строки 374–391

```
376 Объявляет — int64 AllMipsSize = 0;
377 Цикл — for (uint32 ArrayIndex = 0; ArrayIndex < InDDS->ArraySize; ++ArrayIndex)
379   Цикл — for (uint32 MipIndex = 0; MipIndex < InDDS->MipCount; ++MipIndex)
381     Объявляет — FDDSMip* Mip = &InDDS->Mips[ArrayIndex * InDDS->MipCount + MipIndex];
382     Объявляет — uint32 MipWidth = MipDimension(InDDS->Width, MipIndex);
383     Объявляет — uint32 MipHeight = MipDimension(InDDS->Height, MipIndex);
384     Объявляет — uint32 MipDepth = MipDimension(InDDS->Depth, MipIndex);
385     Вызывает InitMip(Mip, MipWidth, MipHeight, MipDepth, InFormatInfo)
386     Обновляет AllMipsSize операцией += с Mip->DataSize
390 Возвращает AllMipsSize
```

<a id="sym-1441162"></a>

## UE::DDS::FDDSFile::Validate

Source/Runtime/ImageCore/Private/DDSFile.cpp, строка 393 · function

```
EDDSError UE::DDS::FDDSFile::Validate() const
```

AST · строки 393–511

```
396 Объявляет — const FDXGIFormatInfo* FormatInfo = DXGIFormatGetInfo(DXGIFormat);
397 Если (!FormatInfo)
399   Вызывает UE_LOGF(LogDDSFile, Warning, "Unsupported format %d (%ls)", int(DXGIFormat), DXGIFormatGetName(DXGIFormat))
400   Возвращает EDDSError::BadPixelFormat
404 Выбор ветви — switch (Dimension)
406   Ветка 1
407     Если (Height != 1 || Depth != 1)
409       Вызывает UE_LOGF(LogDDSFile, Warning, "1D textures must have height and depth of 1.")
410       Возвращает EDDSError::BadImageDimension
412     Выходит из ближайшего цикла или switch — break;
414   Ветка 2
415     Если (Depth != 1)
417       Вызывает UE_LOGF(LogDDSFile, Warning, "2D textures must have depth of 1.")
418       Возвращает EDDSError::BadImageDimension
420     Выходит из ближайшего цикла или switch — break;
422   Ветка 3
423     Если (ArraySize != 1)
425       Вызывает UE_LOGF(LogDDSFile, Warning, "3D textures must have array size of 1.")
426       Возвращает EDDSError::BadImageDimension
428     Выходит из ближайшего цикла или switch — break;
430   Ветка default
431     Вызывает UE_LOGF(LogDDSFile, Warning, "DDS textures must be 1D, 2D or 3D.")
432     Возвращает EDDSError::BadResourceDimension
436 Если (Width == 0 || Height == 0 || Depth == 0 || MipCount == 0 || ArraySize == 0)
438   Вызывает UE_LOGF(LogDDSFile, Warning, "One or more image dimensions are zero.")
439   Возвращает EDDSError::BadImageDimension
443 Вызывает check( MAX_MIPS_SUPPORTED < 32 )
444 Объявляет — const uint32 MaxDimension = (1 << MAX_MIPS_SUPPORTED) - 1;
445 Если (Width > MaxDimension || Height > MaxDimension || Depth > MaxDimension)
447   Вызывает UE_LOGF(LogDDSFile, Warning, "Image dimensions %ux%ux%u of DDS exceed maximum of %u.", Width, Height, Depth, MaxDimension)
448   Возвращает EDDSError::BadImageDimension
452 Если (MipCount > MAX_MIPS_SUPPORTED)
454   Вызывает UE_LOGF(LogDDSFile, Warning, "Invalid mipmap count of %u.", MipCount)
455   Возвращает EDDSError::BadMipmapCount
460 Если ( ArraySize > MaxDimension )
462   Вызывает UE_LOGF(LogDDSFile, Warning, "ArraySize %ux of DDS exceed maximum of %u.", ArraySize, MaxDimension)
463   Возвращает EDDSError::BadImageDimension
468 Объявляет — uint64 MaxPixelCount = 1ULL<<40;
470 Если ( float(Width) * float(Height) * float(Depth) * float(ArraySize) > float(MaxPixelCount) )
472   Вызывает UE_LOGF(LogDDSFile, Warning, "Image dimensions %ux%ux%ux%u of DDS exceed maximum pixel count.", Width, Height, Depth, ArraySize)
473   Возвращает EDDSError::BadImageDimension
479 Объявляет — const uint32 FinalMip = MipCount - 1;
480 Если ((Width >> FinalMip) == 0 && (Height >> FinalMip) == 0 && (Depth >> FinalMip) == 0)
484   Вызывает UE_LOGF(LogDDSFile, Warning, "Invalid mipmap count of %u for %ux%ux%u image.", MipCount, Width, Height, Depth)
485   Возвращает EDDSError::BadMipmapCount
489 Если (CreateFlags & CREATE_FLAG_CUBEMAP)
491   Если (Dimension != 2 )
493     Вызывает UE_LOGF(LogDDSFile, Warning, "Cubemap must be dimension 2!")
494     Возвращает EDDSError::BadCubemap
497   Если (Width != Height || Depth != 1)
499     Вызывает UE_LOGF(LogDDSFile, Warning, "Cubemap has non-square faces or non-1 depth!")
500     Возвращает EDDSError::BadCubemap
503   Если (ArraySize < 6 || (ArraySize % 6) != 0)
505     Вызывает UE_LOGF(LogDDSFile, Warning, "Cubemap or cubemap array doesn't have a multiple of 6 faces.")
506     Возвращает EDDSError::BadCubemap
510 Возвращает EDDSError::OK
```

<a id="sym-1441163"></a>

## UE::DDS::FDDSFile::IsValidTexture2D

Source/Runtime/ImageCore/Private/DDSFile.cpp, строка 513 · function

```
bool UE::DDS::FDDSFile::IsValidTexture2D() const
```

AST · строки 513–529

```
515 Если ( Validate() != EDDSError::OK )
517   Возвращает false
520 Если ( Dimension == 1 || Dimension == 2 )
522   Если ( ArraySize == 1 )
524     Возвращает true
528 Возвращает false
```

<a id="sym-1441164"></a>

## UE::DDS::FDDSFile::IsValidTextureCube

Source/Runtime/ImageCore/Private/DDSFile.cpp, строка 531 · function

```
bool UE::DDS::FDDSFile::IsValidTextureCube() const
```

AST · строки 531–544

```
533 Если ( Validate() != EDDSError::OK )
535   Возвращает false
538 Если (CreateFlags & CREATE_FLAG_CUBEMAP)
540   Возвращает true
543 Возвращает false
```

<a id="sym-1441165"></a>

## UE::DDS::FDDSFile::IsValidTextureArray

Source/Runtime/ImageCore/Private/DDSFile.cpp, строка 546 · function

```
bool UE::DDS::FDDSFile::IsValidTextureArray() const
```

AST · строки 546–568

```
548 Если ( Validate() != EDDSError::OK )
550   Возвращает false
553 Если (CreateFlags & CREATE_FLAG_CUBEMAP)
556   Возвращает false
559 Если ( Dimension == 1 || Dimension == 2 )
561   Если ( ArraySize > 1 )
563     Возвращает true
567 Возвращает false
```

<a id="sym-1441166"></a>

## UE::DDS::FDDSFile::IsValidTextureVolume

Source/Runtime/ImageCore/Private/DDSFile.cpp, строка 570 · function

```
bool UE::DDS::FDDSFile::IsValidTextureVolume() const
```

AST · строки 570–585

```
572 Если ( Validate() != EDDSError::OK )
574   Возвращает false
577 Если ( Dimension == 3 )
580   Вызывает check( ArraySize == 1 )
581   Возвращает true
584 Возвращает false
```

<a id="sym-1441167"></a>

## UE::DDS::AllocateMips

Source/Runtime/ImageCore/Private/DDSFile.cpp, строка 587 · function

```
EDDSError UE::DDS::AllocateMips(FDDSFile * InDDS,const FDXGIFormatInfo * InFormatInfo,uint32 InCreateFlags)
```

AST · строки 587–614

```
589 Вызывает InDDS->Mips.Empty()
590 Вызывает InDDS->Mips.SetNumZeroed(InDDS->ArraySize * InDDS->MipCount)
592 Если (!(InCreateFlags & FDDSFile::CREATE_FLAG_NO_MIP_STORAGE_ALLOC))
599   Объявляет — int64 AllMipsSize = InitMips(InDDS, InFormatInfo);
601   Вызывает InDDS->MipRawData.SetNumUninitialized(AllMipsSize)
603   Объявляет — int64 CurrentOffset = 0;
604   Перебор — for (auto& Mip : InDDS->Mips)
606     Записывает в Mip.Data значение &InDDS->MipRawData[CurrentOffset]
607     Обновляет CurrentOffset операцией += с Mip.DataSize
610   Вызывает check(CurrentOffset == AllMipsSize)
613 Возвращает EDDSError::OK
```

<a id="sym-1441168"></a>

## UE::DDS::FDDSFile::CreateEmpty

Source/Runtime/ImageCore/Private/DDSFile.cpp, строка 616 · function

```
FDDSFile * UE::DDS::FDDSFile::CreateEmpty(int InDimension,uint32 InWidth,uint32 InHeight,uint32 InDepth,uint32 InMipCount,uint32 InArraySize,EDXGIFormat InFormat,uint32 InCreateFlags,EDDSError * OutError)
```

AST · строки 616–660

```
619 Объявляет — EDDSError DummyError;
620 Если (!OutError)
621   Записывает в OutError значение &DummyError
624 Объявляет — FDDSFile* DDS = new FDDSFile();
625 Если (!DDS)
627   Записывает в *OutError значение EDDSError::OutOfMemory
628   Возвращает nullptr
632 Записывает в DDS->Dimension значение InDimension
633 Записывает в DDS->Width значение InWidth
634 Записывает в DDS->Height значение InHeight
635 Записывает в DDS->Depth значение InDepth
636 Записывает в DDS->MipCount значение InMipCount
637 Записывает в DDS->ArraySize значение InArraySize
638 Записывает в DDS->DXGIFormat значение InFormat
639 Записывает в DDS->CreateFlags значение InCreateFlags & ~CREATE_FLAG_NO_MIP_STORAGE_ALLOC
642 Записывает в *OutError значение DDS->Validate()
643 Если (*OutError != EDDSError::OK)
645   Операция — delete DDS
646   Возвращает nullptr
651 Объявляет — const FDXGIFormatInfo* FormatInfo = DXGIFormatGetInfo(InFormat);
652 Записывает в *OutError значение AllocateMips(DDS, FormatInfo, InCreateFlags)
653 Если (*OutError != EDDSError::OK)
655   Операция — delete DDS
656   Возвращает nullptr
659 Возвращает DDS
```

<a id="sym-1441169"></a>

## UE::DDS::FDDSFile::CreateEmpty2D

Source/Runtime/ImageCore/Private/DDSFile.cpp, строка 662 · function

```
FDDSFile * UE::DDS::FDDSFile::CreateEmpty2D(uint32 InWidth,uint32 InHeight,uint32 InMipCount,EDXGIFormat InFormat,uint32 InCreateFlags,EDDSError * OutError)
```

Возвращает результат FDDSFile::CreateEmpty с аргументами 2, InWidth, InHeight, 1, InMipCount, 1, InFormat, InCreateFlags, OutError. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 662–665

```
664 Возвращает FDDSFile::CreateEmpty(2, InWidth, InHeight, 1, InMipCount, 1, InFormat, InCreateFlags, OutError)
```

<a id="sym-1441170"></a>

## UE::DDS::ParseHeader

Source/Runtime/ImageCore/Private/DDSFile.cpp, строка 667 · function

```
EDDSError UE::DDS::ParseHeader(FDDSFile * InDDS,FDDSHeaderWithMagic const * InHeader,FDDSHeaderDX10 const * InDX10Header)
```

AST · строки 667–720

```
671 Объявляет — bool bDX10 = false;
672 Объявляет — const FDDSPixelFormat& ddpf = InHeader->ddspf;
673 Если ((ddpf.flags & DDPF_FOURCC) && ddpf.fourCC == DX10_MAGIC)
675   Если (InDX10Header->resource_dimension >= RESOURCE_DIMENSION_TEXTURE1D && InDX10Header->resource_dimension <= RESOURCE_DIMENSION_TEXTURE3D)
677     Записывает в InDDS->Dimension значение (InDX10Header->resource_dimension - RESOURCE_DIMENSION_TEXTURE1D) + 1
679   Иначе
681     Вызывает UE_LOGF(LogDDSFile, Warning, "D3D10 resource dimension in DDS is neither 1D, 2D, nor 3D.")
682     Возвращает EDDSError::BadResourceDimension
684   Записывает в InDDS->DXGIFormat значение (EDXGIFormat)InDX10Header->dxgi_format
685   Записывает в bDX10 значение true
687 Иначе
691   Записывает в InDDS->Dimension значение (InHeader->caps2 & DDSCAPS2_VOLUME) ? 3 : 2
692   Записывает в InDDS->DXGIFormat значение DXGIFormatFromDDS9Header(InHeader)
696 Объявляет — bool bIsCubemap = bDX10 ? (InDX10Header->misc_flag & RESOURCE_MISC_TEXTURECUBE) != 0 : (InHeader->caps2 & DDSCAPS2_CUBEMAP) != 0;
697 Объявляет — bool bIsVolume = InDDS->Dimension == 3;
699 Записывает в InDDS->Width значение InHeader->width
700 Записывает в InDDS->Height значение InHeader->height
701 Записывает в InDDS->Depth значение bIsVolume ? InHeader->depth : 1
702 Записывает в InDDS->MipCount значение (InHeader->caps & DDSCAPS_MIPMAP) ? InHeader->num_mips : 1
703 Записывает в InDDS->ArraySize значение bDX10 ? InDX10Header->array_size : 1
704 Записывает в InDDS->CreateFlags значение 0
705 Если (bIsCubemap)
707   Обновляет InDDS->CreateFlags операцией |= с FDDSFile::CREATE_FLAG_CUBEMAP
708   Обновляет InDDS->ArraySize операцией *= с 6
711 Если (!bDX10)
713   Обновляет InDDS->CreateFlags операцией |= с FDDSFile::CREATE_FLAG_WAS_D3D9
717 Объявляет — EDDSError Error = InDDS->Validate();
719 Возвращает Error
```

<a id="sym-1441171"></a>

## UE::DDS::ReadPayload

Source/Runtime/ImageCore/Private/DDSFile.cpp, строка 722 · function

```
EDDSError UE::DDS::ReadPayload(FDDSFile * InDDS,const uint8 * InReadCursor,const uint8 * InReadEnd)
```

AST · строки 722–744

```
724 Объявляет — const FDXGIFormatInfo* FormatInfo = DXGIFormatGetInfo(InDDS->DXGIFormat);
725 Объявляет — EDDSError Error = AllocateMips(InDDS, FormatInfo, InDDS->CreateFlags);
726 Если (Error != EDDSError::OK)
728   Возвращает Error
731 Перебор — for (auto& Mip : InDDS->Mips)
733   Если (InReadEnd - InReadCursor < Mip.DataSize)
735     Вызывает UE_LOGF(LogDDSFile, Warning, "Error reading texture data.")
736     Возвращает EDDSError::IoError
739   Вызывает memcpy(Mip.Data, InReadCursor, Mip.DataSize)
740   Обновляет InReadCursor операцией += с Mip.DataSize
743 Возвращает EDDSError::OK
```

<a id="sym-1441172"></a>

## UE::DDS::GetDDSHeaderMaximalSize

Source/Runtime/ImageCore/Private/DDSFile.cpp, строка 747 · function

```
int64 UE::DDS::GetDDSHeaderMaximalSize()
```

AST · строки 747–750

```
749 Возвращает sizeof(FDDSHeaderWithMagic) + sizeof(FDDSHeaderDX10)
```

<a id="sym-1441173"></a>

## UE::DDS::GetDDSHeaderMinimalSize

Source/Runtime/ImageCore/Private/DDSFile.cpp, строка 752 · function

```
int64 UE::DDS::GetDDSHeaderMinimalSize()
```

Возвращает результат sizeof с аргументами FDDSHeaderWithMagic. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 752–755

```
754 Возвращает sizeof(FDDSHeaderWithMagic)
```

<a id="sym-1441174"></a>

## UE::DDS::FDDSFile::CreateFromDDSInMemory

Source/Runtime/ImageCore/Private/DDSFile.cpp, строка 758 · function

```
FDDSFile * UE::DDS::FDDSFile::CreateFromDDSInMemory(const uint8 * InDDS,int64 InDDSSize,EDDSError * OutError,bool bHeaderOnly)
```

AST · строки 758–761

```
760 Возвращает CreateFromDDSInMemory(InDDS, InDDSSize, OutError, static_cast<EDDSReadMipMode>(bHeaderOnly))
```

<a id="sym-1441175"></a>

## UE::DDS::FDDSFile::CreateFromDDSInMemory

Source/Runtime/ImageCore/Private/DDSFile.cpp, строка 763 · function

```
FDDSFile * UE::DDS::FDDSFile::CreateFromDDSInMemory(const uint8 * InDDS,int64 InDDSSize,EDDSError * OutError,EDDSReadMipMode InMipReadMode)
```

AST · строки 763–843

```
766 Объявляет — EDDSError DummyError;
767 Если (!OutError)
769   Записывает в OutError значение &DummyError
772 Объявляет — FDDSHeaderWithMagic DDSHeader = {};
773 Объявляет — FDDSHeaderDX10 DDS10Header = {};
777 Если (InDDSSize < sizeof(DDSHeader))
780   Записывает в *OutError значение EDDSError::IoError
781   Возвращает nullptr
787 Объявляет — const uint8* ReadEnd = InDDS + InDDSSize;
788 Объявляет — const uint8* ReadCursor = InDDS;
790 Вызывает memcpy(&DDSHeader, ReadCursor, sizeof(DDSHeader))
791 Обновляет ReadCursor операцией += с sizeof(DDSHeader)
793 Если (DDSHeader.Magic != DDS_MAGIC)
796   Записывает в *OutError значение EDDSError::NotADds
797   Возвращает nullptr
801 Объявляет — const FDDSPixelFormat& ddpf = DDSHeader.ddspf;
802 Если ((ddpf.flags & DDPF_FOURCC) && ddpf.fourCC == DX10_MAGIC)
804   Если (ReadEnd - ReadCursor < sizeof(DDS10Header))
806     Вызывает UE_LOGF(LogDDSFile, Display, "Failed to read DX10 DDS header")
807     Записывает в *OutError значение EDDSError::IoError
808     Возвращает nullptr
811   Вызывает memcpy(&DDS10Header, ReadCursor, sizeof(DDS10Header))
812   Обновляет ReadCursor операцией += с sizeof(DDS10Header)
815 Объявляет — FDDSFile* DDS = new FDDSFile();
817 Записывает в *OutError значение ParseHeader(DDS, &DDSHeader, &DDS10Header)
818 Если (*OutError == EDDSError::OK)
820   Если (InMipReadMode == UE::DDS::EDDSReadMipMode::Full)
822     Записывает в *OutError значение ReadPayload(DDS, ReadCursor, ReadEnd)
824   Иначе
824     Если (InMipReadMode == UE::DDS::EDDSReadMipMode::HeaderWithMipInfo)
826       Объявляет — const FDXGIFormatInfo* FormatInfo = DXGIFormatGetInfo(DDS->DXGIFormat);
828       Вызывает DDS->Mips.Empty()
829       Вызывает DDS->Mips.SetNumZeroed(DDS->ArraySize * DDS->MipCount)
832       Вызывает InitMips(DDS, FormatInfo)
836 Если (*OutError != EDDSError::OK)
838   Операция — delete DDS
839   Возвращает nullptr
842 Возвращает DDS
```

<a id="sym-1441176"></a>

## UE::DDS::FDDSFile::IsADDS

Source/Runtime/ImageCore/Private/DDSFile.cpp, строка 845 · function

```
bool UE::DDS::FDDSFile::IsADDS(const uint8 * InDDS,int64 InDDSSize)
```

AST · строки 845–885

```
847 Объявляет — FDDSHeaderWithMagic DDSHeader = {};
848 Объявляет — FDDSHeaderDX10 DDS10Header = {};
852 Если (InDDSSize < sizeof(DDSHeader))
854   Возвращает false
860 Объявляет — const uint8* ReadEnd = InDDS + InDDSSize;
861 Объявляет — const uint8* ReadCursor = InDDS;
863 Вызывает memcpy(&DDSHeader, ReadCursor, sizeof(DDSHeader))
864 Обновляет ReadCursor операцией += с sizeof(DDSHeader)
866 Если (DDSHeader.Magic != DDS_MAGIC)
868   Возвращает false
872 Объявляет — const FDDSPixelFormat& ddpf = DDSHeader.ddspf;
873 Если ((ddpf.flags & DDPF_FOURCC) && ddpf.fourCC == DX10_MAGIC)
875   Если (ReadEnd - ReadCursor < sizeof(DDS10Header))
877     Возвращает false
880   Вызывает memcpy(&DDS10Header, ReadCursor, sizeof(DDS10Header))
881   Обновляет ReadCursor операцией += с sizeof(DDS10Header)
884 Возвращает true
```

<a id="sym-1441177"></a>

## UE::DDS::FDDSFile::WriteDDS

Source/Runtime/ImageCore/Private/DDSFile.cpp, строка 890 · function

```
EDDSError UE::DDS::FDDSFile::WriteDDS(TArray64<uint8> & OutDDS,EDDSFormatVersion InFormatVersion)
```

AST · строки 890–1083

```
893 Объявляет — EDDSError ValidateErr = Validate();
894 Если (ValidateErr != EDDSError::OK)
896   Возвращает ValidateErr
900 Объявляет — int64 PreallocSize = sizeof(FDDSHeaderWithMagic) + sizeof(FDDSHeaderDX10);
901 Перебор — for (auto& Mip : Mips)
903   Обновляет PreallocSize операцией += с Mip.DataSize
905 Вызывает OutDDS.Empty()
906 Вызывает OutDDS.Reserve(PreallocSize)
910 Объявляет — int32 EffectiveDimension = Dimension;
911 Объявляет — EDXGIFormat EffectiveFormat = DXGIFormat;
913 Объявляет — bool bIsCubemap = (this->CreateFlags & CREATE_FLAG_CUBEMAP) != 0;
914 Объявляет — uint32 DepthFlag = (this->Dimension == 3) ? 0x800000 : 0;
915 Объявляет — uint32 WriteArraySize = bIsCubemap ? this->ArraySize / 6 : this->ArraySize;
917 Объявляет — uint32 Caps2 = 0;
918 Если (this->Dimension == 3)
920   Обновляет Caps2 операцией |= с DDSCAPS2_VOLUME
922 Если (bIsCubemap)
924   Обновляет Caps2 операцией |= с 0xFE00
933 Объявляет — int MinAutoD3d9 = 1;
934 Если (InFormatVersion == EDDSFormatVersion::D3D9)
937   Записывает в MinAutoD3d9 значение 0
940   Записывает в EffectiveFormat значение DXGIFormatRemoveSRGB(EffectiveFormat)
945 Объявляет — const FBitmaskToDXGI* D3d9BitmaskFormat = nullptr;
946 Цикл — for (size_t i = 0; i < sizeof(BitmaskToDXGITable) / sizeof(*BitmaskToDXGITable); ++i)
948   Если (BitmaskToDXGITable[i].Format == EffectiveFormat && BitmaskToDXGITable[i].AutoD3d9 >= MinAutoD3d9)
950     Записывает в D3d9BitmaskFormat значение &BitmaskToDXGITable[i]
951     Выходит из ближайшего цикла или switch — break;
957 Объявляет — uint32 D3d9FourCC = 0;
958 Цикл — for (size_t i = 0; i < sizeof(FOURCCToDXGITable) / sizeof(*FOURCCToDXGITable); i++)
960   Если (FOURCCToDXGITable[i].Format == EffectiveFormat && FOURCCToDXGITable[i].AutoD3d9 >= MinAutoD3d9)
962     Записывает в D3d9FourCC значение FOURCCToDXGITable[i].fourcc
963     Выходит из ближайшего цикла или switch — break;
968 Если (InFormatVersion == EDDSFormatVersion::D3D9)
971   Если (!D3d9BitmaskFormat && !D3d9FourCC)
973     Вызывает UE_LOGF(LogDDSFile, Warning, "Unsupported pixel format %ls for D3D9 DDS.", DXGIFormatGetName(EffectiveFormat))
974     Возвращает EDDSError::BadPixelFormat
977   Если (ArraySize != 1)
979     Вызывает UE_LOGF(LogDDSFile, Warning, "D3D9 .DDS does not support arrays.")
980     Возвращает EDDSError::BadImageDimension
983   Если (EffectiveDimension == 1)
988     Записывает в EffectiveDimension значение 2
993 Объявляет — FDDSHeaderWithMagic DDSHeader = { DDS_MAGIC, 124, // size value. Required to be 124 DDSD_CAPS | DDSD_HEIGHT | DDSD_WIDTH | DDSD_PIXELFORMAT | DDSD_MIPMAPCOUNT | DepthFlag, this->Height, this->Width, 0, // pitch or linear size this->Depth, this->MipCount, {}, // reserved U32's // DDSPF (DDS PixelFormat) { 32, // size, must be 32 DDPF_FOURCC, // DDPF_FOURCC DX10_MAGIC, // Set up for writing as D3D10-format file 0,0,0,0,0 // Mask and bit counts, if used, are set up below. }, DDSCAPS_COMPLEX | DDSCAPS_TEXTURE | DDSCAPS_MIPMAP, Caps2, 0, 0, 0 };
1018 Объявляет — uint32 ResourceDimension = RESOURCE_DIMENSION_TEXTURE1D + (EffectiveDimension - 1);
1019 Объявляет — uint32 MiscFlags = bIsCubemap ? RESOURCE_MISC_TEXTURECUBE : 0;
1020 Объявляет — FDDSHeaderDX10 DX10Header = { (uint32)EffectiveFormat, // DXGI_FORMAT ResourceDimension, MiscFlags, WriteArraySize, 0, // DDS_ALPHA_MODE_UNKNOWN };
1036 Если (InFormatVersion != EDDSFormatVersion::D3D10 && EffectiveDimension >= 2 && ArraySize == 1)
1040   Объявляет — FDDSPixelFormat* PixelFmt = &DDSHeader.ddspf;
1042   Если (D3d9BitmaskFormat)
1045     Записывает в PixelFmt->flags значение D3d9BitmaskFormat->Flags
1046     Записывает в PixelFmt->fourCC значение 0
1047     Записывает в PixelFmt->RGBBitCount значение D3d9BitmaskFormat->Bits
1048     Записывает в PixelFmt->RBitMask значение D3d9BitmaskFormat->RMask
1049     Записывает в PixelFmt->GBitMask значение D3d9BitmaskFormat->GMask
1050     Записывает в PixelFmt->BBitMask значение D3d9BitmaskFormat->BMask
1051     Записывает в PixelFmt->ABitMask значение D3d9BitmaskFormat->AMask
1053   Иначе
1053     Если (D3d9FourCC != 0)
1055       Записывает в PixelFmt->fourCC значение D3d9FourCC
1066 Вызывает OutDDS.Append((const uint8*)&DDSHeader, sizeof(DDSHeader))
1067 Если (DDSHeader.ddspf.fourCC == DX10_MAGIC)
1069   Вызывает check(InFormatVersion != EDDSFormatVersion::D3D9)
1070   Вызывает OutDDS.Append((const uint8*)&DX10Header, sizeof(DX10Header))
1077 Перебор — for (auto &Mip : this->Mips)
1079   Вызывает OutDDS.Append(Mip.Data, Mip.DataSize)
1082 Возвращает EDDSError::OK
```

<a id="sym-1441178"></a>

## UE::DDS::FDDSFile::ConvertRGBXtoRGBA

Source/Runtime/ImageCore/Private/DDSFile.cpp, строка 1085 · function

```
void UE::DDS::FDDSFile::ConvertRGBXtoRGBA()
```

AST · строки 1085–1121

```
1088 Если ( DXGIFormat == EDXGIFormat::R8G8B8X8 )
1090   Записывает в DXGIFormat значение EDXGIFormat::R8G8B8A8_UNORM_SRGB
1092 Иначе
1092   Если ( DXGIFormat == EDXGIFormat::B8G8R8X8_UNORM )
1094     Записывает в DXGIFormat значение EDXGIFormat::B8G8R8A8_UNORM
1096   Иначе
1096     Если ( DXGIFormat == EDXGIFormat::B8G8R8X8_UNORM_SRGB )
1098       Записывает в DXGIFormat значение EDXGIFormat::B8G8R8A8_UNORM_SRGB
1100     Иначе
1100       Если ( DXGIFormat == EDXGIFormat::B8G8R8X8_TYPELESS )
1102         Записывает в DXGIFormat значение EDXGIFormat::B8G8R8A8_TYPELESS
1104       Иначе
1107         Завершает вызов без значения
1111 Перебор — for (auto& Mip : Mips)
1114   Объявляет — uint8* PixelData = Mip.Data;
1115   Объявляет — const int64 DataSize = Mip.DataSize;
1116   Цикл — for (int64 i = 0; i < DataSize; i += 4)
1118     Записывает в PixelData[3] значение 0xFF
```

<a id="sym-1441179"></a>

## UE::DDS::FDDSFile::ConvertChannelOrder

Source/Runtime/ImageCore/Private/DDSFile.cpp, строка 1123 · function

```
void UE::DDS::FDDSFile::ConvertChannelOrder(EChannelOrder InTargetOrder)
```

AST · строки 1123–1160

```
1126 Объявляет — int FormatIndex = DXGIFormatFindInTable(DXGIFormatRGBATable, DXGIFormat);
1127 Если (FormatIndex < 0)
1130   Завершает вызов без значения
1135 Объявляет — EChannelOrder CurrentOrder = (FormatIndex & 1) ? EChannelOrder::BGRA : EChannelOrder::RGBA;
1136 Если (CurrentOrder == InTargetOrder)
1139   Завершает вызов без значения
1144 Записывает в DXGIFormat значение DXGIFormatRGBATable[FormatIndex ^ 1]
1146 Перебор — for (auto& Mip : Mips)
1149   Объявляет — uint8* PixelData = Mip.Data;
1150   Объявляет — const int64 DataSize = Mip.DataSize;
1151   Цикл — for (int64 i = 0; i < DataSize; i += 4)
1155     Объявляет — uint8 t = PixelData[i];
1156     Записывает в PixelData[i] значение PixelData[i + 2]
1157     Записывает в PixelData[i + 2] значение t
```

<a id="sym-1441180"></a>

## UE::DDS::FDDSFile::FillMip

Source/Runtime/ImageCore/Private/DDSFile.cpp, строка 1162 · function

```
void UE::DDS::FDDSFile::FillMip(const FImageView & FromImage,int MipIndex)
```

AST · строки 1162–1171

```
1164 Вызывает check( MipIndex < Mips.Num() )
1165 Объявляет — const FDDSMip & ToMip = Mips[MipIndex];
1167 Вызывает check( FromImage.GetNumPixels() == ToMip.Width * ToMip.Height * (int64) ToMip.Depth )
1168 Вызывает check( FromImage.GetImageSizeBytes() == ToMip.DataSize )
1170 Вызывает memcpy(ToMip.Data,FromImage.RawData,ToMip.DataSize)
```

<a id="sym-1441181"></a>

## UE::DDS::FDDSFile::GetMipImage

Source/Runtime/ImageCore/Private/DDSFile.cpp, строка 1175 · function

```
bool UE::DDS::FDDSFile::GetMipImage(const FImageView & ToImage,int MipIndex) const
```

AST · строки 1175–1280

```
1177 Вызывает check( MipIndex < Mips.Num() )
1178 Объявляет — const FDDSMip & FromMip = Mips[MipIndex];
1180 Вызывает check( ToImage.GetNumPixels() == FromMip.Width * FromMip.Height * (int64) FromMip.Depth )
1185 Если ( ToImage.Format == ERawImageFormat::BGRA8 && DXGIFormat == EDXGIFormat::B8G8R8 )
1187   Объявляет — const uint8 * FmPtr = FromMip.Data;
1188   Объявляет — uint8 * ToPtr = (uint8 *)ToImage.RawData;
1189   Объявляет — int64 Count = ToImage.GetNumPixels();
1190   Вызывает check( ToImage.GetImageSizeBytes() == Count*4 )
1191   Вызывает check( FromMip.DataSize == Count*3 )
1192   Цикл с условием — while(Count--)
1194     Записывает в *ToPtr++ значение *FmPtr++
1195     Записывает в *ToPtr++ значение *FmPtr++
1196     Записывает в *ToPtr++ значение *FmPtr++
1197     Записывает в *ToPtr++ значение 0xFF
1199   Возвращает true
1201 Иначе
1201   Если ( ToImage.Format == ERawImageFormat::BGRA8 && DXGIFormat == EDXGIFormat::R8G8B8 )
1203     Объявляет — const uint8 * FmPtr = FromMip.Data;
1204     Объявляет — uint8 * ToPtr = (uint8 *)ToImage.RawData;
1205     Объявляет — int64 Count = ToImage.GetNumPixels();
1206     Вызывает check( ToImage.GetImageSizeBytes() == Count*4 )
1207     Вызывает check( FromMip.DataSize == Count*3 )
1208     Цикл с условием — while(Count--)
1210       Записывает в *ToPtr++ значение FmPtr[2]
1211       Записывает в *ToPtr++ значение FmPtr[1]
1212       Записывает в *ToPtr++ значение FmPtr[0]
1213       Записывает в *ToPtr++ значение 0xFF
1214       Обновляет FmPtr операцией += с 3
1216     Возвращает true
1218   Иначе
1218     Если ( ToImage.Format == ERawImageFormat::BGRA8 && ( DXGIFormat == EDXGIFormat::R8G8_TYPELESS || DXGIFormat == EDXGIFormat::R8G8_UNORM || DXGIFormat == EDXGIFormat::R8G8_UINT || DXGIFormat == EDXGIFormat::R8G8_SNORM || DXGIFormat == EDXGIFormat::R8G8_SINT ) )
1225       Объявляет — const uint8 * FmPtr = FromMip.Data;
1226       Объявляет — uint8 * ToPtr = (uint8 *)ToImage.RawData;
1227       Объявляет — int64 Count = ToImage.GetNumPixels();
1228       Вызывает check( ToImage.GetImageSizeBytes() == Count*4 )
1229       Вызывает check( FromMip.DataSize == Count*2 )
1230       Цикл с условием — while(Count--)
1232         Записывает в *ToPtr++ значение 0
1233         Записывает в *ToPtr++ значение FmPtr[1]
1234         Записывает в *ToPtr++ значение FmPtr[0]
1235         Записывает в *ToPtr++ значение 0xFF
1236         Обновляет FmPtr операцией += с 2
1238       Вызывает check( ToPtr == (uint8 *)ToImage.RawData + ToImage.GetImageSizeBytes() )
1239       Вызывает check( FmPtr == FromMip.Data + FromMip.DataSize )
1240       Возвращает true
1242     Иначе
1242       Если ( ToImage.GetImageSizeBytes() == FromMip.DataSize )
1244         Объявляет — bool bIsExactMatch;
1245         Объявляет — ERawImageFormat::Type DXGIToRawFormat = DXGIFormatGetClosestRawFormat(DXGIFormat,&bIsExactMatch);
1247         Если ( DXGIToRawFormat == ToImage.Format )
1249           Если ( ! bIsExactMatch )
1251             Вызывает UE_LOGF(LogDDSFile, Warning, "DDS BlitMip DXGIFormat isn't exact match fmt %d=(%ls) to (%ls)", \ int(DXGIFormat), DXGIFormatGetName(DXGIFormat),ERawImageFormat::GetName(ToImage.Format))
1256           Вызывает memcpy(ToImage.RawData,FromMip.Data,FromMip.DataSize)
1257           Возвращает true
1259         Иначе
1264           Вызывает UE_LOGF(LogDDSFile, Warning, "DDS BlitMip DXGIFormat incompatible but same size! may be junk!  fmt %d=(%ls) to (%ls)", \ int(DXGIFormat), DXGIFormatGetName(DXGIFormat),ERawImageFormat::GetName(ToImage.Format))
1267           Вызывает memcpy(ToImage.RawData,FromMip.Data,FromMip.DataSize)
1268           Возвращает true
1271       Иначе
1275         Вызывает UE_LOGF(LogDDSFile, Warning, "DDS BlitMip DXGIFormat cannot blit!  %d (%ls) to (%ls)", \ int(DXGIFormat), DXGIFormatGetName(DXGIFormat),ERawImageFormat::GetName(ToImage.Format))
1278         Возвращает false
```

<a id="sym-1441182"></a>

## UE::DDS::DXGIFormatGetClosestRawFormat

Source/Runtime/ImageCore/Private/DDSFile.cpp, строка 1350 · function

```
ERawImageFormat::Type UE::DDS::DXGIFormatGetClosestRawFormat(EDXGIFormat fmt,bool * pIsExactMatch)
```

AST · строки 1350–1365

```
1352 Цикл — for(const FDXGIFormatRawFormatMapping * Mapping = DXGIRawFormatMap;Mapping->DXGIFormat != EDXGIFormat::UNKNOWN;++Mapping)
1354   Если ( Mapping->DXGIFormat == fmt )
1356     Если ( pIsExactMatch )
1358       Записывает в *pIsExactMatch значение Mapping->bIsExactMatch
1360     Возвращает Mapping->RawFormat
1364 Возвращает ERawImageFormat::Invalid
```

<a id="sym-1441183"></a>

## UE::DDS::DXGIFormatFromRawFormat

Source/Runtime/ImageCore/Private/DDSFile.cpp, строка 1367 · function

```
EDXGIFormat UE::DDS::DXGIFormatFromRawFormat(ERawImageFormat::Type RawFormat,EGammaSpace GammaSpace)
```

AST · строки 1367–1389

```
1369 Выбор ветви — switch(RawFormat)
1371   Ветка ERawImageFormat::G8
1371     Возвращает EDXGIFormat::R8_UNORM
1372   Ветка ERawImageFormat::BGRA8
1374     Если ( GammaSpace == EGammaSpace::Linear)
1375       Возвращает EDXGIFormat::B8G8R8A8_UNORM
1376     Иначе
1377       Возвращает EDXGIFormat::B8G8R8A8_UNORM_SRGB
1379   Ветка ERawImageFormat::BGRE8
1379     Возвращает EDXGIFormat::B8G8R8A8_UNORM
1380   Ветка ERawImageFormat::RGBA16
1380     Возвращает EDXGIFormat::R16G16B16A16_UNORM
1381   Ветка ERawImageFormat::RGBA16F
1381     Возвращает EDXGIFormat::R16G16B16A16_FLOAT
1382   Ветка ERawImageFormat::RGBA32F
1382     Возвращает EDXGIFormat::R32G32B32A32_FLOAT
1383   Ветка ERawImageFormat::G16
1383     Возвращает EDXGIFormat::R16_UNORM
1384   Ветка ERawImageFormat::R16F
1384     Возвращает EDXGIFormat::R16_FLOAT
1385   Ветка ERawImageFormat::R32F
1385     Возвращает EDXGIFormat::R32_FLOAT
1386   Ветка default
1387     Возвращает EDXGIFormat::UNKNOWN
```

<a id="sym-1441184"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/ImageCore/Private/ImageCore.cpp, строка 12 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogImageCore,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1441185"></a>

## IMPLEMENT_MODULE

Source/Runtime/ImageCore/Private/ImageCore.cpp, строка 14 · prototype

```
IMPLEMENT_MODULE(FDefaultModuleImpl,ImageCore)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1441186"></a>

## Requantize16to8

Source/Runtime/ImageCore/Private/ImageCore.cpp, строка 20 · function

```
uint8 Requantize16to8(const uint16 In)
```

AST · строки 20–26

```
23 Объявляет — uint32 Ret = ( (uint32)In * 255 + 32768 + 127 )>>16;
24 Вызывает checkSlow( Ret <= 255 )
25 Возвращает (uint8)Ret
```

<a id="sym-1441187"></a>

## GammaSpaceGetName

Source/Runtime/ImageCore/Private/ImageCore.cpp, строка 28 · function

```
const TCHAR * GammaSpaceGetName(EGammaSpace GammaSpace)
```

AST · строки 28–37

```
30 Выбор ветви — switch(GammaSpace)
32   Ветка EGammaSpace::Linear
32     Возвращает TEXT("Linear")
33   Ветка EGammaSpace::Pow22
33     Возвращает TEXT("Pow22")
34   Ветка EGammaSpace::sRGB
34     Возвращает TEXT("sRGB")
35   Ветка default
35     Возвращает TEXT("Invalid")
```

<a id="sym-1441188"></a>

## InitImageStorage

Source/Runtime/ImageCore/Private/ImageCore.cpp, строка 45 · function

```
void InitImageStorage(FImage & Image)
```

AST · строки 45–55

```
49 Вызывает check( Image.IsImageInfoValid() )
52 Объявляет — int64 NumBytes = Image.GetImageSizeBytes();
53 Вызывает Image.RawData.Empty(NumBytes)
54 Вызывает Image.RawData.AddUninitialized(NumBytes)
```

<a id="sym-1441189"></a>

## ParallelForComputeNumJobs

Source/Runtime/ImageCore/Private/ImageCore.cpp, строка 66 · function

```
int32 ParallelForComputeNumJobs(int64 & OutNumItemsPerJob,int64 NumItems,int64 MinNumItemsPerJob,int64 MinNumItemsForAnyJobs=0)
```

AST · строки 66–115

```
68 Если ( NumItems <= FMath::Max(MinNumItemsPerJob,MinNumItemsForAnyJobs) )
70   Записывает в OutNumItemsPerJob значение NumItems
71   Возвращает 1
76 Объявляет — const int32 NumWorkers = FMath::Max(1, FTaskGraphInterface::Get().GetNumWorkerThreads());
77 Объявляет — int32 NumJobs = IntCastChecked<int32>(NumItems / MinNumItemsPerJob);
87 Если ( NumJobs >= NumWorkers*3 )
91   Записывает в NumJobs значение NumWorkers*3 - 1
93 Иначе
93   Если ( NumJobs >= NumWorkers*2 )
96     Записывает в NumJobs значение NumWorkers*2 - 1
98   Иначе
101     Записывает в NumJobs значение FMath::Clamp(NumJobs, int32(1), NumWorkers)
104 Если ( NumJobs > 16 )
108   Операция — NumJobs--
111 Записывает в OutNumItemsPerJob значение (NumItems + NumJobs-1) / NumJobs
112 Вызывает check( NumJobs*OutNumItemsPerJob >= NumItems )
114 Возвращает NumJobs
```

<a id="sym-1441190"></a>

## ImageParallelForComputeNumJobsForPixels

Source/Runtime/ImageCore/Private/ImageCore.cpp, строка 123 · function

```
int32 ImageParallelForComputeNumJobsForPixels(int64 & OutNumPixelsPerJob,int64 NumPixels)
```

AST · строки 123–142

```
125 Вызывает check( NumPixels > 0 )
127 Объявляет — int32 NumJobs = ParallelForComputeNumJobs(OutNumPixelsPerJob,NumPixels,MinPixelsPerJob,MinPixelsForAnyJob);
129 Если ( NumJobs > 1 )
133   Записывает в OutNumPixelsPerJob значение (OutNumPixelsPerJob + PixelsPerJobAlignment-1) & (~ (PixelsPerJobAlignment-1) )
135   Записывает в NumJobs значение (NumPixels + OutNumPixelsPerJob-1) / OutNumPixelsPerJob
138 Вызывает check( NumJobs*OutNumPixelsPerJob >= NumPixels )
139 Вызывает check( (NumJobs-1)*OutNumPixelsPerJob < NumPixels )
141 Возвращает NumJobs
```

<a id="sym-1441191"></a>

## ImageParallelForComputeNumJobsForRows

Source/Runtime/ImageCore/Private/ImageCore.cpp, строка 144 · function

```
int32 ImageParallelForComputeNumJobsForRows(int32 & OutNumItemsPerJob,int64 SizeX,int64 SizeY)
```

AST · строки 144–161

```
146 Вызывает check( SizeX > 0 && SizeY > 0 )
148 Объявляет — int64 NumPixels = SizeX*SizeY;
149 Объявляет — int64 OutNumPixelsPerJob;
150 Объявляет — int64 NumJobs1 = ParallelForComputeNumJobs(OutNumPixelsPerJob,NumPixels,MinPixelsPerJob,MinPixelsForAnyJob);
151 Объявляет — int64 OutNumItemsPerJob64 = (SizeY + NumJobs1-1) / NumJobs1;
154 Объявляет — int64 NumJobs = (SizeY + OutNumItemsPerJob64-1) / OutNumItemsPerJob64;
156 Вызывает check( OutNumItemsPerJob64*NumJobs >= SizeY )
157 Вызывает check( OutNumItemsPerJob64*(NumJobs-1) < SizeY )
159 Записывает в OutNumItemsPerJob значение IntCastChecked<int32>(OutNumItemsPerJob64)
160 Возвращает IntCastChecked<int32>(NumJobs)
```

<a id="sym-1441192"></a>

## ParallelLoop

Source/Runtime/ImageCore/Private/ImageCore.cpp, строка 164 · function

```
void ParallelLoop(const TCHAR * DebugName,int32 NumJobs,int64 TexelsPerJob,int64 NumTexels,const Lambda & Func)
```

AST · строки 164–189

```
166 Если ( NumJobs <= 1 )
172   Цикл — for (int64 TexelIndex = 0; TexelIndex < NumTexels; ++TexelIndex)
174     Вызывает Func(TexelIndex)
177 Иначе
179   Вызывает ParallelFor(DebugName, NumJobs, 1, [=](int64 JobIndex) { const int64 StartIndex = JobIndex * TexelsPerJob; const int64 EndIndex = FMath::Min(StartIndex + TexelsPerJob, NumTexels); for (int64 TexelIndex = StartIndex; TexelIndex < EndIndex; ++TexelIndex) { Func(TexelIndex); } }, EParallelForFlags::Unbalanced)
```

<a id="sym-1441193"></a>

## ParallelLoop::__anon62ae3b5a0102

Source/Runtime/ImageCore/Private/ImageCore.cpp, строка 180 · function

```
ParallelLoop::__anon62ae3b5a0102(int64 JobIndex)
```

Лямбда AST · строки 180–187

```
179 Захват лямбды — [=]
181 Объявляет — const int64 StartIndex = JobIndex * TexelsPerJob;
182 Объявляет — const int64 EndIndex = FMath::Min(StartIndex + TexelsPerJob, NumTexels);
183 Цикл — for (int64 TexelIndex = StartIndex; TexelIndex < EndIndex; ++TexelIndex)
185   Вызывает Func(TexelIndex)
```

<a id="sym-1441194"></a>

## ParallelOr

Source/Runtime/ImageCore/Private/ImageCore.cpp, строка 193 · function

```
bool ParallelOr(const TCHAR * DebugName,int32 NumJobs,int64 TexelsPerJob,int64 NumTexels,const Lambda & Func)
```

AST · строки 193–217

```
196 Объявляет — std::atomic<bool> merged_bool(false);
198 Вызывает ParallelFor(DebugName, NumJobs, 1, [&](int64 JobIndex) { const int64 StartIndex = JobIndex * TexelsPerJob; const int64 EndIndex = FMath::Min(StartIndex + TexelsPerJob, NumTexels); for (int64 TexelIndex = StartIndex; TexelIndex < EndIndex; ++TexelIndex) { if ( Func(TexelIndex) ) { merged_bool.store(true,std::memory_order_release); return; } } // if Func was really slow, you might want to check if merged_bool was set to true on some other thread // and terminate our loop when that is true // but that causes cache traffic for the shared variable, so should not be done in tight loops }, EParallelForFlags::Unbalanced)
215 Объявляет — bool ret = merged_bool.load(std::memory_order_acquire);
216 Возвращает ret
```

<a id="sym-1441195"></a>

## ParallelOr::__anon62ae3b5a0202

Source/Runtime/ImageCore/Private/ImageCore.cpp, строка 199 · function

```
ParallelOr::__anon62ae3b5a0202(int64 JobIndex)
```

Лямбда AST · строки 199–213

```
198 Захват лямбды — [&]
200 Объявляет — const int64 StartIndex = JobIndex * TexelsPerJob;
201 Объявляет — const int64 EndIndex = FMath::Min(StartIndex + TexelsPerJob, NumTexels);
202 Цикл — for (int64 TexelIndex = StartIndex; TexelIndex < EndIndex; ++TexelIndex)
204   Если ( Func(TexelIndex) )
206     Вызывает merged_bool.store(true,std::memory_order_release)
207     Завершает вызов без значения
```

<a id="sym-1441196"></a>

## ParallelLoop

Source/Runtime/ImageCore/Private/ImageCore.cpp, строка 220 · function

```
void ParallelLoop(const TCHAR * DebugName,int32 NumJobs,int64 TexelsPerJob,int64 NumTexels,const LambdaVec & FuncVec,const Lambda & Func)
```

AST · строки 220–244

```
222 Операция — static_assert(FMath::IsPowerOfTwo(TexelsPerVec), "TexelsPerVec must be power of 2");
224 Вызывает ParallelFor(DebugName, NumJobs, 1, [=](int64 JobIndex) { const int64 StartIndex = JobIndex * TexelsPerJob; const int64 EndIndex = FMath::Min(StartIndex + TexelsPerJob, NumTexels); int64 TexelIndex = StartIndex; #if PLATFORM_CPU_X86_FAMILY const int64 TexelCount = EndIndex - StartIndex; const int64 EndIndexVec = StartIndex + (TexelCount & ~(TexelsPerVec - 1)); while (TexelIndex < EndIndexVec) { FuncVec(TexelIndex); TexelIndex += TexelsPerVec; } #endif while (TexelIndex < EndIndex) { Func(TexelIndex); ++TexelIndex; } }, EParallelForFlags::Unbalanced)
```

<a id="sym-1441197"></a>

## ParallelLoop::__anon62ae3b5a0302

Source/Runtime/ImageCore/Private/ImageCore.cpp, строка 225 · function

```
ParallelLoop::__anon62ae3b5a0302(int64 JobIndex)
```

Лямбда AST · строки 225–243

```
224 Захват лямбды — [=]
226 Объявляет — const int64 StartIndex = JobIndex * TexelsPerJob;
227 Объявляет — const int64 EndIndex = FMath::Min(StartIndex + TexelsPerJob, NumTexels);
228 Объявляет — int64 TexelIndex = StartIndex;
229 Ветка препроцессора — #if PLATFORM_CPU_X86_FAMILY
230   Объявляет — const int64 TexelCount = EndIndex - StartIndex;
231   Объявляет — const int64 EndIndexVec = StartIndex + (TexelCount & ~(TexelsPerVec - 1));
232   Цикл с условием — while (TexelIndex < EndIndexVec)
234     Вызывает FuncVec(TexelIndex)
235     Обновляет TexelIndex операцией += с TexelsPerVec
238 Цикл с условием — while (TexelIndex < EndIndex)
240   Вызывает Func(TexelIndex)
241   Операция — ++TexelIndex
```

<a id="sym-1441198"></a>

## FImageCore::CopyImageTo2U16

Source/Runtime/ImageCore/Private/ImageCore.cpp, строка 249 · function

```
void FImageCore::CopyImageTo2U16(const FImageView & SrcImage,const FImageView & DestImage)
```

AST · строки 249–307

```
251 Вызывает check( SrcImage.GetNumPixels() == DestImage.GetNumPixels() )
252 Вызывает check( DestImage.Format == ERawImageFormat::BGRA8 )
253 Вызывает check(SrcImage.IsImageInfoValid())
254 Вызывает check(DestImage.IsImageInfoValid())
256 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Texture.CopyImageTo2U16)
258 Вызывает UE_LOGF(LogImageCore,Verbose,"CopyImageTo2U16: %ls %ls -> %ls %ls %dx%d", ERawImageFormat::GetName(SrcImage.Format), GammaSpaceGetName(SrcImage.GammaSpace), ERawImageFormat::GetName(DestImage.Format), GammaSpaceGetName(DestImage.GammaSpace), SrcImage.SizeX,SrcImage.SizeY)
265 Объявляет — const int64 NumTexels = SrcImage.GetNumPixels();
266 Объявляет — int64 TexelsPerJob;
267 Объявляет — int32 NumJobs = ImageParallelForComputeNumJobsForPixels(TexelsPerJob,NumTexels);
269 Если (SrcImage.Format == ERawImageFormat::RGBA32F)
272   Объявляет — const FLinearColor* SrcColors = (const FLinearColor*) SrcImage.RawData;
273   Объявляет — uint16* DestColors = (uint16 *) DestImage.RawData;
275   Вызывает ParallelLoop(TEXT("Texture.CopyImageTo2U16.PF"), NumJobs, TexelsPerJob, NumTexels, [DestColors, SrcColors](int64 TexelIndex) { FLinearColor Src = SrcColors[TexelIndex]; uint16* Dst = DestColors + TexelIndex * 2; Dst[0] = FColor::QuantizeUNormFloatTo16(Src.R); Dst[1] = FColor::QuantizeUNormFloatTo16(Src.G); })
283 Иначе
283   Если (SrcImage.Format == ERawImageFormat::BGRA8 && SrcImage.GammaSpace == EGammaSpace::Linear )
285     Объявляет — const FColor* SrcColors = (const FColor*) SrcImage.RawData;
286     Объявляет — uint16* DestColors = (uint16*) DestImage.RawData;
288     Вызывает ParallelLoop(TEXT("Texture.CopyImageTo2U16.PF"), NumJobs, TexelsPerJob, NumTexels, [DestColors, SrcColors](int64 TexelIndex) { FColor Src = SrcColors[TexelIndex]; uint16* Dst = DestColors + TexelIndex * 2; Dst[0] = (Src.R << 8) | Src.R; Dst[1] = (Src.G << 8) | Src.G; })
296   Иначе
298     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Texture.CopyImageTo2U16.TempLinear)
303     Объявляет — FImage TempImage(SrcImage.SizeX, SrcImage.SizeY, SrcImage.NumSlices, ERawImageFormat::RGBA32F, EGammaSpace::Linear);
304     Вызывает FImageCore::CopyImage(SrcImage, TempImage)
305     Вызывает FImageCore::CopyImageTo2U16(TempImage, DestImage)
```

<a id="sym-1441199"></a>

## FImageCore::CopyImageTo2U16::__anon62ae3b5a0402

Source/Runtime/ImageCore/Private/ImageCore.cpp, строка 276 · function

```
FImageCore::CopyImageTo2U16::__anon62ae3b5a0402(int64 TexelIndex)
```

Лямбда AST · строки 276–281

```
275 Захват лямбды — [DestColors, SrcColors]
277 Объявляет — FLinearColor Src = SrcColors[TexelIndex];
278 Объявляет — uint16* Dst = DestColors + TexelIndex * 2;
279 Записывает в Dst[0] значение FColor::QuantizeUNormFloatTo16(Src.R)
280 Записывает в Dst[1] значение FColor::QuantizeUNormFloatTo16(Src.G)
```

<a id="sym-1441200"></a>

## FImageCore::CopyImageTo2U16::__anon62ae3b5a0502

Source/Runtime/ImageCore/Private/ImageCore.cpp, строка 289 · function

```
FImageCore::CopyImageTo2U16::__anon62ae3b5a0502(int64 TexelIndex)
```

Лямбда AST · строки 289–294

```
288 Захват лямбды — [DestColors, SrcColors]
290 Объявляет — FColor Src = SrcColors[TexelIndex];
291 Объявляет — uint16* Dst = DestColors + TexelIndex * 2;
292 Записывает в Dst[0] значение (Src.R << 8) | Src.R
293 Записывает в Dst[1] значение (Src.G << 8) | Src.G
```

<a id="sym-1441201"></a>

## FImageCore::CopyImageRGBABGRA

Source/Runtime/ImageCore/Private/ImageCore.cpp, строка 311 · function

```
void FImageCore::CopyImageRGBABGRA(const FImageView & SrcImage,const FImageView & DestImage)
```

AST · строки 311–355

```
313 Вызывает check( SrcImage.GetNumPixels() == DestImage.GetNumPixels() )
314 Вызывает check( SrcImage.Format == DestImage.Format )
315 Объявляет — const int64 NumTexels = SrcImage.GetNumPixels();
317 Если ( SrcImage.Format == ERawImageFormat::BGRA8 )
319   Объявляет — const uint8 * SrcColors = (const uint8 *)SrcImage.RawData;
320   Объявляет — const uint8 * SrcColorsEnd = SrcColors + SrcImage.GetImageSizeBytes();
321   Объявляет — uint8 * DestColors = (uint8 *)DestImage.RawData;
323   Цикл — for(;SrcColors<SrcColorsEnd;SrcColors+=4,DestColors+=4)
326     Объявляет — uint8 R = SrcColors[0];
327     Объявляет — uint8 B = SrcColors[2];
328     Записывает в DestColors[0] значение B
329     Записывает в DestColors[1] значение SrcColors[1]
330     Записывает в DestColors[2] значение R
331     Записывает в DestColors[3] значение SrcColors[3]
334 Иначе
334   Если ( SrcImage.Format == ERawImageFormat::RGBA16 )
336     Объявляет — const uint16 * SrcColors = (const uint16 *)SrcImage.RawData;
337     Объявляет — const uint16 * SrcColorsEnd = SrcColors + SrcImage.GetImageSizeBytes()/sizeof(uint16);
338     Объявляет — uint16 * DestColors = (uint16 * )DestImage.RawData;
340     Цикл — for(;SrcColors<SrcColorsEnd;SrcColors+=4,DestColors+=4)
343       Объявляет — uint16 R = SrcColors[0];
344       Объявляет — uint16 B = SrcColors[2];
345       Записывает в DestColors[0] значение B
346       Записывает в DestColors[1] значение SrcColors[1]
347       Записывает в DestColors[2] значение R
348       Записывает в DestColors[3] значение SrcColors[3]
351   Иначе
353     Вызывает check(0)
```

<a id="sym-1441202"></a>

## FImageCore::TransposeImageRGBABGRA

Source/Runtime/ImageCore/Private/ImageCore.cpp, строка 357 · function

```
void FImageCore::TransposeImageRGBABGRA(const FImageView & Image)
```

Передаёт управление CopyImageRGBABGRA с аргументами Image,Image. Сам вызов записан как отдельная инструкция.

AST · строки 357–361

```
360 Вызывает CopyImageRGBABGRA(Image,Image)
```

<a id="sym-1441203"></a>

## FImageCore::CopyImage

Source/Runtime/ImageCore/Private/ImageCore.cpp, строка 369 · function

```
void FImageCore::CopyImage(const FImageView & SrcImage,const FImageView & DestImage)
```

AST · строки 369–911

```
374 Если ( SrcImage.IsGammaCorrected() && ! GetFormatNeedsGammaSpace(SrcImage.Format) )
376   Вызывает UE_LOGF(LogImageCore,Warning,"CopyImage: SrcImage has invalid gamma settings %ls %ls", ERawImageFormat::GetName(SrcImage.Format), GammaSpaceGetName(SrcImage.GammaSpace))
381   Объявляет — FImageView SrcLinear = SrcImage;
382   Записывает в SrcLinear.GammaSpace значение EGammaSpace::Linear
383   Вызывает FImageCore::CopyImage(SrcLinear,DestImage)
384   Завершает вызов без значения
386 Иначе
386   Если ( DestImage.IsGammaCorrected() && ! GetFormatNeedsGammaSpace(DestImage.Format) )
388     Вызывает UE_LOGF(LogImageCore,Warning,"CopyImage: DestImage has invalid gamma settings %ls %ls", ERawImageFormat::GetName(DestImage.Format), GammaSpaceGetName(DestImage.GammaSpace))
393     Объявляет — FImageView DestLinear = DestImage;
394     Записывает в DestLinear.GammaSpace значение EGammaSpace::Linear
395     Вызывает FImageCore::CopyImage(SrcImage,DestLinear)
396     Завершает вызов без значения
399 Объявляет — bool bDoTrace = SrcImage.GetNumPixels() > 16384;
400 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_TEXT_CONDITIONAL("Texture.CopyImage",bDoTrace)
402 Вызывает check(SrcImage.IsImageInfoValid())
403 Вызывает check(DestImage.IsImageInfoValid())
404 Вызывает check(SrcImage.GetNumPixels() == DestImage.GetNumPixels())
407 Если ( SrcImage.Format == DestImage.Format && SrcImage.GammaSpace == DestImage.GammaSpace )
412   Объявляет — int64 Bytes = SrcImage.GetImageSizeBytes();
413   Вызывает check( DestImage.GetImageSizeBytes() == Bytes )
414   Вызывает memcpy(DestImage.RawData,SrcImage.RawData,Bytes)
415   Завершает вызов без значения
418 Вызывает UE_LOGF(LogImageCore,Verbose,"CopyImage: %ls %ls -> %ls %ls %dx%d", ERawImageFormat::GetName(SrcImage.Format), GammaSpaceGetName(SrcImage.GammaSpace), ERawImageFormat::GetName(DestImage.Format), GammaSpaceGetName(DestImage.GammaSpace), SrcImage.SizeX,SrcImage.SizeY)
427 Объявляет — const bool bDestIsGammaCorrected = DestImage.IsGammaCorrected();
428 Объявляет — const int64 NumTexels = SrcImage.GetNumPixels();
429 Объявляет — int64 TexelsPerJob;
430 Объявляет — int32 NumJobs = ImageParallelForComputeNumJobsForPixels(TexelsPerJob,NumTexels);
432 Если (SrcImage.Format == ERawImageFormat::RGBA32F)
435   Объявляет — const FLinearColor* SrcColors = (const FLinearColor*) SrcImage.RawData;
439   Если ( DestImage.GammaSpace == EGammaSpace::Pow22 )
441     Вызывает UE_LOGF(LogImageCore, Warning, "Pow22 should not be used as a Dest GammaSpace.  Pow22 Source should encode to sRGB Dest.")
444   Выбор ветви — switch (DestImage.Format)
446     Ветка ERawImageFormat::G8
450       Объявляет — uint8* DestLum = (uint8 *) DestImage.RawData;
451       Если (bDestIsGammaCorrected)
453         Вызывает ParallelLoop(TEXT("Texture.CopyImage.PF"), NumJobs, TexelsPerJob, NumTexels, [DestLum, SrcColors](int64 TexelIndex) { DestLum[TexelIndex] = SrcColors[TexelIndex].ToFColorSRGB().R; })
458       Иначе
460         Вызывает ParallelLoop(TEXT("Texture.CopyImage.PF"), NumJobs, TexelsPerJob, NumTexels, [DestLum, SrcColors](int64 TexelIndex) { DestLum[TexelIndex] = SrcColors[TexelIndex].QuantizeRound().R; })
466       Выходит из ближайшего цикла или switch — break;
468     Ветка ERawImageFormat::G16
472       Объявляет — uint16* DestLum = (uint16 *) DestImage.RawData;
473       Вызывает ParallelLoop(TEXT("Texture.CopyImage.PF"), NumJobs, TexelsPerJob, NumTexels, [DestLum, SrcColors](int64 TexelIndex) { DestLum[TexelIndex] = FColor::QuantizeUNormFloatTo16(SrcColors[TexelIndex].R); })
478       Выходит из ближайшего цикла или switch — break;
480     Ветка ERawImageFormat::BGRA8
482       Объявляет — FColor* DestColors = (FColor *) DestImage.RawData;
483       Если (bDestIsGammaCorrected)
485         Вызывает ParallelFor(TEXT("Texture.CopyImage.PF"), NumJobs, 1, [DestColors, SrcColors, TexelsPerJob, NumTexels](int64 JobIndex) { const int64 StartIndex = JobIndex * TexelsPerJob; const int64 Count = FMath::Min(TexelsPerJob, NumTexels - StartIndex); ConvertFLinearColorsToFColorSRGB(&SrcColors[StartIndex], &DestColors[StartIndex], Count); } , EParallelForFlags::Unbalanced)
494       Иначе
496         Вызывает ParallelLoop<4>(TEXT("Texture.CopyImage.PF"), NumJobs, TexelsPerJob, NumTexels, [DestColors, SrcColors](int64 TexelIndex) { #if PLATFORM_CPU_X86_FAMILY // load 4x RGBA32F __m128 Pixel0 = _mm_loadu_ps(&SrcColors[TexelIndex + 0].Component(0)); __m128 Pixel1 = _mm_loadu_ps(&SrcColors[TexelIndex + 1].Component(0)); __m128 Pixel2 = _mm_loadu_ps(&SrcColors[TexelIndex + 2].Component(0)); __m128 Pixel3 = _mm_loadu_ps(&SrcColors[TexelIndex + 3].Component(0)); // RGBA -> BGRA Pixel0 = _mm_shuffle_ps(Pixel0, Pixel0, _MM_SHUFFLE(3, 0, 1, 2)); Pixel1 = _mm_shuffle_ps(Pixel1, Pixel1, _MM_SHUFFLE(3, 0, 1, 2)); Pixel2 = _mm_shuffle_ps(Pixel2, Pixel2, _MM_SHUFFLE(3, 0, 1, 2)); Pixel3 = _mm_shuffle_ps(Pixel3, Pixel3, _MM_SHUFFLE(3, 0, 1, 2)); // Scale to [0,255] __m128 Mul = _mm_set_ps1(255.f); __m128 Add = _mm_set_ps1(0.5f); Pixel0 = _mm_add_ps(_mm_mul_ps(Pixel0, Mul), Add); Pixel1 = _mm_add_ps(_mm_mul_ps(Pixel1, Mul), Add); Pixel2 = _mm_add_ps(_mm_mul_ps(Pixel2, Mul), Add); Pixel3 = _mm_add_ps(_mm_mul_ps(Pixel3, Mul), Add); // Clamp large values at 255. Must be first arg: SSE min_ps(255, NaN) = NaN, // but min_ps(NaN, 255) = 255, and we want the NaNs to turn into 0 not 255, // for consistency with QuantizeRound. Pixel0 = _mm_min_ps(Mul, Pixel0); Pixel1 = _mm_min_ps(Mul, Pixel1); Pixel2 = _mm_min_ps(Mul, Pixel2); Pixel3 = _mm_min_ps(Mul, Pixel3); // Convert float to 32-bit integer // values are <=255 so no overflow; NaNs and too-large negative values // convert to INT_MIN, all saturate to 0 during pack (no special clamp necessary) __m128i Pixel0i = _mm_cvttps_epi32(Pixel0); __m128i Pixel1i = _mm_cvttps_epi32(Pixel1); __m128i Pixel2i = _mm_cvttps_epi32(Pixel2); __m128i Pixel3i = _mm_cvttps_epi32(Pixel3); // pack to 8-bit components __m128i Out0 = _mm_packs_epi32(Pixel0i, Pixel1i); __m128i Out1 = _mm_packs_epi32(Pixel2i, Pixel3i); __m128i Out = _mm_packus_epi16(Out0, Out1); // store 4xBGRA8 _mm_storeu_si128((__m128i*)&DestColors[TexelIndex], Out); #else check(false); // not supported for other platforms, see ParallelLoop #endif }, [DestColors, SrcColors](int64 TexelIndex) { DestColors[TexelIndex] = SrcColors[TexelIndex].QuantizeRound(); } )
554       Выходит из ближайшего цикла или switch — break;
556     Ветка ERawImageFormat::BGRE8
558       Объявляет — FColor* DestColors = (FColor*) DestImage.RawData;
559       Вызывает ParallelLoop(TEXT("Texture.CopyImage.PF"), NumJobs, TexelsPerJob, NumTexels, [DestColors, SrcColors](int64 TexelIndex) { DestColors[TexelIndex] = SrcColors[TexelIndex].ToRGBE(); })
564       Выходит из ближайшего цикла или switch — break;
566     Ветка ERawImageFormat::RGBA16
568       Объявляет — uint16* DestColors = (uint16 *) DestImage.RawData;
569       Вызывает ParallelLoop(TEXT("Texture.CopyImage.PF"), NumJobs, TexelsPerJob, NumTexels, [DestColors, SrcColors](int64 TexelIndex) { FLinearColor Src = SrcColors[TexelIndex]; uint16* Dst = DestColors + TexelIndex * 4; Dst[0] = FColor::QuantizeUNormFloatTo16(Src.R); Dst[1] = FColor::QuantizeUNormFloatTo16(Src.G); Dst[2] = FColor::QuantizeUNormFloatTo16(Src.B); Dst[3] = FColor::QuantizeUNormFloatTo16(Src.A); })
579       Выходит из ближайшего цикла или switch — break;
581     Ветка ERawImageFormat::RGBA16F
583       Объявляет — FFloat16Color* DestColors = (FFloat16Color*) DestImage.RawData;
584       Вызывает ParallelLoop(TEXT("Texture.CopyImage.PF"), NumJobs, TexelsPerJob, NumTexels, [DestColors, SrcColors](int64 TexelIndex) { DestColors[TexelIndex] = FFloat16Color(SrcColors[TexelIndex]); })
589       Выходит из ближайшего цикла или switch — break;
591     Ветка ERawImageFormat::R16F
593       Объявляет — FFloat16* DestColors = (FFloat16*) DestImage.RawData;
594       Вызывает ParallelLoop(TEXT("Texture.CopyImage.PF"), NumJobs, TexelsPerJob, NumTexels, [DestColors, SrcColors](int64 TexelIndex) { DestColors[TexelIndex] = FFloat16(SrcColors[TexelIndex].R); })
599       Выходит из ближайшего цикла или switch — break;
601     Ветка ERawImageFormat::R32F
603       Объявляет — float* DestColors = (float*) DestImage.RawData;
604       Вызывает ParallelLoop(TEXT("Texture.CopyImage.PF"), NumJobs, TexelsPerJob, NumTexels, [DestColors, SrcColors](int64 TexelIndex) { DestColors[TexelIndex] = SrcColors[TexelIndex].R; })
609       Выходит из ближайшего цикла или switch — break;
611     Ветка default
612       Вызывает check(0)
613       Выходит из ближайшего цикла или switch — break;
616 Иначе
616   Если (DestImage.Format == ERawImageFormat::RGBA32F)
619     Объявляет — FLinearColor* DestColors = (FLinearColor*) DestImage.RawData;
620     Выбор ветви — switch (SrcImage.Format)
622       Ветка ERawImageFormat::G8
624         Объявляет — const uint8* SrcLum = (const uint8*) SrcImage.RawData;
625         Выбор ветви — switch (SrcImage.GammaSpace)
627           Ветка EGammaSpace::Linear
628             Вызывает ParallelLoop(TEXT("Texture.CopyImage.PF"), NumJobs, TexelsPerJob, NumTexels, [DestColors, SrcLum](int64 TexelIndex) { uint8 Lum = SrcLum[TexelIndex]; FColor SrcColor(Lum, Lum, Lum, 255); DestColors[TexelIndex] = SrcColor.ReinterpretAsLinear(); })
634             Выходит из ближайшего цикла или switch — break;
635           Ветка EGammaSpace::sRGB
636             Вызывает ParallelLoop(TEXT("Texture.CopyImage.PF"), NumJobs, TexelsPerJob, NumTexels, [DestColors, SrcLum](int64 TexelIndex) { uint8 Lum = SrcLum[TexelIndex]; FColor SrcColor(Lum, Lum, Lum, 255); DestColors[TexelIndex] = FLinearColor(SrcColor); })
642             Выходит из ближайшего цикла или switch — break;
643           Ветка EGammaSpace::Pow22
644             Вызывает ParallelLoop(TEXT("Texture.CopyImage.PF"), NumJobs, TexelsPerJob, NumTexels, [DestColors, SrcLum](int64 TexelIndex) { uint8 Lum = SrcLum[TexelIndex]; FColor SrcColor(Lum, Lum, Lum, 255); DestColors[TexelIndex] = FLinearColor::FromPow22Color(SrcColor); })
650             Выходит из ближайшего цикла или switch — break;
653         Выходит из ближайшего цикла или switch — break;
655       Ветка ERawImageFormat::G16
657         Объявляет — const uint16* SrcLum = (const uint16*) SrcImage.RawData;
658         Вызывает ParallelLoop(TEXT("Texture.CopyImage.PF"), NumJobs, TexelsPerJob, NumTexels, [DestColors, SrcLum](int64 TexelIndex) { float Value = FColor::DequantizeUNorm16ToFloat(SrcLum[TexelIndex]); DestColors[TexelIndex] = FLinearColor(Value, Value, Value, 1.0f); })
664         Выходит из ближайшего цикла или switch — break;
666       Ветка ERawImageFormat::BGRA8
668         Объявляет — const FColor* SrcColors = (const FColor*) SrcImage.RawData;
669         Выбор ветви — switch (SrcImage.GammaSpace)
671           Ветка EGammaSpace::Linear
672             Вызывает ParallelLoop<4>(TEXT("Texture.CopyImage.PF"), NumJobs, TexelsPerJob, NumTexels, [DestColors, SrcColors](int64 TexelIndex) { #if PLATFORM_CPU_X86_FAMILY // load 4x BGRA8 __m128i Pixels = _mm_loadu_si128((const __m128i*)&SrcColors[TexelIndex]); // expand 8-bit components to 32-bit __m128i Zero = _mm_setzero_si128(); __m128i PixelsL = _mm_unpacklo_epi8(Pixels, Zero); __m128i PixelsH = _mm_unpackhi_epi8(Pixels, Zero); __m128i Pixel0 = _mm_unpacklo_epi16(PixelsL, Zero); __m128i Pixel1 = _mm_unpackhi_epi16(PixelsL, Zero); __m128i Pixel2 = _mm_unpacklo_epi16(PixelsH, Zero); __m128i Pixel3 = _mm_unpackhi_epi16(PixelsH, Zero); // scale to [0,1] __m128 OneOver255 = _mm_set_ps1(1.f / 255.f); __m128 Out0 = _mm_mul_ps(_mm_cvtepi32_ps(Pixel0), OneOver255); __m128 Out1 = _mm_mul_ps(_mm_cvtepi32_ps(Pixel1), OneOver255); __m128 Out2 = _mm_mul_ps(_mm_cvtepi32_ps(Pixel2), OneOver255); __m128 Out3 = _mm_mul_ps(_mm_cvtepi32_ps(Pixel3), OneOver255); // BGRA -> RGBA Out0 = _mm_shuffle_ps(Out0, Out0, _MM_SHUFFLE(3, 0, 1, 2)); Out1 = _mm_shuffle_ps(Out1, Out1, _MM_SHUFFLE(3, 0, 1, 2)); Out2 = _mm_shuffle_ps(Out2, Out2, _MM_SHUFFLE(3, 0, 1, 2)); Out3 = _mm_shuffle_ps(Out3, Out3, _MM_SHUFFLE(3, 0, 1, 2)); // Store 4 pixels _mm_storeu_ps(&DestColors[TexelIndex + 0].Component(0), Out0); _mm_storeu_ps(&DestColors[TexelIndex + 1].Component(0), Out1); _mm_storeu_ps(&DestColors[TexelIndex + 2].Component(0), Out2); _mm_storeu_ps(&DestColors[TexelIndex + 3].Component(0), Out3); #else check(false); // not supported for other platforms, see ParallelLoop #endif }, [DestColors, SrcColors](int64 TexelIndex) { DestColors[TexelIndex] = SrcColors[TexelIndex].ReinterpretAsLinear(); } )
715             Выходит из ближайшего цикла или switch — break;
716           Ветка EGammaSpace::sRGB
717             Вызывает ParallelLoop(TEXT("Texture.CopyImage.PF"), NumJobs, TexelsPerJob, NumTexels, [DestColors, SrcColors](int64 TexelIndex) { DestColors[TexelIndex] = FLinearColor(SrcColors[TexelIndex]); })
721             Выходит из ближайшего цикла или switch — break;
722           Ветка EGammaSpace::Pow22
723             Вызывает ParallelLoop(TEXT("Texture.CopyImage.PF"), NumJobs, TexelsPerJob, NumTexels, [DestColors, SrcColors](int64 TexelIndex) { DestColors[TexelIndex] = FLinearColor::FromPow22Color(SrcColors[TexelIndex]); })
727             Выходит из ближайшего цикла или switch — break;
730         Выходит из ближайшего цикла или switch — break;
732       Ветка ERawImageFormat::BGRE8
734         Объявляет — const FColor* SrcColors = (const FColor*) SrcImage.RawData;
735         Вызывает ParallelLoop(TEXT("Texture.CopyImage.PF"), NumJobs, TexelsPerJob, NumTexels, [DestColors, SrcColors](int64 TexelIndex) { DestColors[TexelIndex] = SrcColors[TexelIndex].FromRGBE(); })
740         Выходит из ближайшего цикла или switch — break;
742       Ветка ERawImageFormat::RGBA16
744         Объявляет — const uint16* SrcColors = (const uint16*) SrcImage.RawData;
745         Вызывает ParallelLoop(TEXT("Texture.CopyImage.PF"), NumJobs, TexelsPerJob, NumTexels, [DestColors, SrcColors](int64 TexelIndex) { int64 SrcIndex = TexelIndex * 4; DestColors[TexelIndex] = FLinearColor( SrcColors[SrcIndex + 0] * (1.f/65535.0f), SrcColors[SrcIndex + 1] * (1.f/65535.0f), SrcColors[SrcIndex + 2] * (1.f/65535.0f), SrcColors[SrcIndex + 3] * (1.f/65535.0f) ); })
756         Выходит из ближайшего цикла или switch — break;
758       Ветка ERawImageFormat::RGBA16F
760         Объявляет — const FFloat16Color* SrcColors = (const FFloat16Color*) SrcImage.RawData;
761         Вызывает ParallelLoop(TEXT("Texture.CopyImage.PF"), NumJobs, TexelsPerJob, NumTexels, [DestColors, SrcColors](int64 TexelIndex) { DestColors[TexelIndex] = SrcColors[TexelIndex].GetFloats(); })
766         Выходит из ближайшего цикла или switch — break;
768       Ветка ERawImageFormat::R16F
770         Объявляет — const FFloat16* SrcColors = (const FFloat16*) SrcImage.RawData;
771         Вызывает ParallelLoop(TEXT("Texture.CopyImage.PF"), NumJobs, TexelsPerJob, NumTexels, [DestColors, SrcColors](int64 TexelIndex) { DestColors[TexelIndex] = FLinearColor(SrcColors[TexelIndex].GetFloat(), 0, 0, 1); })
776         Выходит из ближайшего цикла или switch — break;
778       Ветка ERawImageFormat::R32F
780         Объявляет — const float* SrcColors = (const float*) SrcImage.RawData;
781         Вызывает ParallelLoop(TEXT("Texture.CopyImage.PF"), NumJobs, TexelsPerJob, NumTexels, [DestColors, SrcColors](int64 TexelIndex) { DestColors[TexelIndex] = FLinearColor(SrcColors[TexelIndex], 0, 0, 1); })
786         Выходит из ближайшего цикла или switch — break;
788       Ветка default
789         Вызывает check(0)
790         Выходит из ближайшего цикла или switch — break;
793   Иначе
793     Если (SrcImage.Format == ERawImageFormat::BGRA8 && DestImage.Format == ERawImageFormat::RGBA16 && SrcImage.GammaSpace == EGammaSpace::Linear )
796       Объявляет — const FColor* SrcColors = (const FColor*) SrcImage.RawData;
797       Объявляет — uint16* DestColors = (uint16*) DestImage.RawData;
798       Вызывает ParallelLoop<4>(TEXT("Texture.CopyImage.PF"), NumJobs, TexelsPerJob, NumTexels, [DestColors, SrcColors](int64 TexelIndex) { #if PLATFORM_CPU_X86_FAMILY // load 4x BGRA __m128i Pixels = _mm_loadu_si128((const __m128i*)&SrcColors[TexelIndex]); // 8-bit to 16-bit conversion (same as multiply with 65535.f/255.f) __m128i Pixel01 = _mm_unpacklo_epi8(Pixels, Pixels); __m128i Pixel23 = _mm_unpackhi_epi8(Pixels, Pixels); // BGRA -> RGBA Pixel01 = _mm_shufflelo_epi16(Pixel01, _MM_SHUFFLE(3, 0, 1, 2)); Pixel01 = _mm_shufflehi_epi16(Pixel01, _MM_SHUFFLE(3, 0, 1, 2)); Pixel23 = _mm_shufflelo_epi16(Pixel23, _MM_SHUFFLE(3, 0, 1, 2)); Pixel23 = _mm_shufflehi_epi16(Pixel23, _MM_SHUFFLE(3, 0, 1, 2)); // store two 2xRGBA16 pixels _mm_storeu_si128((__m128i*)&DestColors[TexelIndex * 4 + 0], Pixel01); _mm_storeu_si128((__m128i*)&DestColors[TexelIndex * 4 + 8], Pixel23); #else check(false); // not supported for other platforms, see ParallelLoop #endif }, [DestColors, SrcColors](int64 TexelIndex) { FColor Src = SrcColors[TexelIndex]; uint16* Dst = DestColors + TexelIndex * 4; Dst[0] = (Src.R << 8) | Src.R; Dst[1] = (Src.G << 8) | Src.G; Dst[2] = (Src.B << 8) | Src.B; Dst[3] = (Src.A << 8) | Src.A; } )
833     Иначе
833       Если (SrcImage.Format == ERawImageFormat::RGBA16 && DestImage.Format == ERawImageFormat::BGRA8 && DestImage.GammaSpace == EGammaSpace::Linear )
836         Объявляет — const uint16 * SrcChannels = (const uint16*) SrcImage.RawData;
837         Объявляет — FColor* DestColors = (FColor*) DestImage.RawData;
838         Вызывает ParallelLoop(TEXT("Texture.CopyImage.PF"), NumJobs, TexelsPerJob, NumTexels, [DestColors, SrcChannels](int64 TexelIndex) { const uint16* Src = SrcChannels + TexelIndex * 4; DestColors[TexelIndex] = FColor( Requantize16to8(Src[0]), Requantize16to8(Src[1]), Requantize16to8(Src[2]), Requantize16to8(Src[3])); } )
850       Иначе
850         Если (SrcImage.Format == ERawImageFormat::BGRA8 && DestImage.Format == ERawImageFormat::G8 && SrcImage.GammaSpace == DestImage.GammaSpace )
853           Объявляет — const FColor* SrcColors = (const FColor*) SrcImage.RawData;
854           Объявляет — uint8* DestLum = (uint8*) DestImage.RawData;
855           Вызывает ParallelLoop(TEXT("Texture.CopyImage.PF"), NumJobs, TexelsPerJob, NumTexels, [DestLum, SrcColors](int64 TexelIndex) { DestLum[TexelIndex] = SrcColors[TexelIndex].R; } )
862         Иначе
862           Если (SrcImage.Format == ERawImageFormat::G8 && DestImage.Format == ERawImageFormat::BGRA8 && SrcImage.GammaSpace == DestImage.GammaSpace )
865             Объявляет — const uint8* SrcLum = (const uint8*) SrcImage.RawData;
866             Объявляет — FColor* DestColors = (FColor*) DestImage.RawData;
867             Вызывает ParallelLoop(TEXT("Texture.CopyImage.PF"), NumJobs, TexelsPerJob, NumTexels, [SrcLum, DestColors](int64 TexelIndex) { uint8 Lum = SrcLum[TexelIndex]; DestColors[TexelIndex] = FColor(Lum,Lum,Lum,255); } )
875           Иначе
877             Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Texture.CopyImage.TempLinear)
883             Если ( SrcImage.GetNumPixels()*16 < 65536 )
887               Объявляет — FImage TempImage(SrcImage.SizeX, SrcImage.SizeY, SrcImage.NumSlices, ERawImageFormat::RGBA32F, EGammaSpace::Linear);
888               Вызывает FImageCore::CopyImage(SrcImage, TempImage)
889               Вызывает FImageCore::CopyImage(TempImage, DestImage)
891             Иначе
895               Вызывает ImageParallelFor(TEXT("PF.CopyImage.TempLinear"),SrcImage,[&](const FImageView & SrcImagePart,int64 StartY) { FImage TempRow(SrcImage.SizeX, 1, 1, ERawImageFormat::RGBA32F, EGammaSpace::Linear); int64 NumRows = SrcImagePart.SizeY; for(int64 RowY = StartY; RowY < StartY+NumRows; RowY++) { FImageView SrcRow = ImageParallelForGetOneRowView(SrcImage,RowY); FImageView DestRow = ImageParallelForGetOneRowView(DestImage,RowY); FImageCore::CopyImage(SrcRow, TempRow); FImageCore::CopyImage(TempRow,DestRow); } })
```

<a id="sym-1441204"></a>

## FImageCore::CopyImage::__anon62ae3b5a0602

Source/Runtime/ImageCore/Private/ImageCore.cpp, строка 454 · function

```
FImageCore::CopyImage::__anon62ae3b5a0602(int64 TexelIndex)
```

Лямбда AST · строки 454–456

```
453 Захват лямбды — [DestLum, SrcColors]
455 Записывает в DestLum[TexelIndex] значение SrcColors[TexelIndex].ToFColorSRGB().R
```

<a id="sym-1441205"></a>

## FImageCore::CopyImage::__anon62ae3b5a0702

Source/Runtime/ImageCore/Private/ImageCore.cpp, строка 461 · function

```
FImageCore::CopyImage::__anon62ae3b5a0702(int64 TexelIndex)
```

Лямбда AST · строки 461–463

```
460 Захват лямбды — [DestLum, SrcColors]
462 Записывает в DestLum[TexelIndex] значение SrcColors[TexelIndex].QuantizeRound().R
```

<a id="sym-1441206"></a>

## FImageCore::CopyImage::__anon62ae3b5a0802

Source/Runtime/ImageCore/Private/ImageCore.cpp, строка 474 · function

```
FImageCore::CopyImage::__anon62ae3b5a0802(int64 TexelIndex)
```

Лямбда AST · строки 474–476

```
473 Захват лямбды — [DestLum, SrcColors]
475 Записывает в DestLum[TexelIndex] значение FColor::QuantizeUNormFloatTo16(SrcColors[TexelIndex].R)
```

<a id="sym-1441207"></a>

## FImageCore::CopyImage::__anon62ae3b5a0902

Source/Runtime/ImageCore/Private/ImageCore.cpp, строка 487 · function

```
FImageCore::CopyImage::__anon62ae3b5a0902(int64 JobIndex)
```

Лямбда AST · строки 487–491

```
486 Захват лямбды — [DestColors, SrcColors, TexelsPerJob, NumTexels]
488 Объявляет — const int64 StartIndex = JobIndex * TexelsPerJob;
489 Объявляет — const int64 Count = FMath::Min(TexelsPerJob, NumTexels - StartIndex);
490 Вызывает ConvertFLinearColorsToFColorSRGB(&SrcColors[StartIndex], &DestColors[StartIndex], Count)
```

<a id="sym-1441208"></a>

## FImageCore::CopyImage::__anon62ae3b5a0a02

Source/Runtime/ImageCore/Private/ImageCore.cpp, строка 498 · function

```
FImageCore::CopyImage::__anon62ae3b5a0a02(int64 TexelIndex)
```

Лямбда AST · строки 498–546

```
497 Захват лямбды — [DestColors, SrcColors]
499 Ветка препроцессора — #if PLATFORM_CPU_X86_FAMILY
501   Объявляет — __m128 Pixel0 = _mm_loadu_ps(&SrcColors[TexelIndex + 0].Component(0));
502   Объявляет — __m128 Pixel1 = _mm_loadu_ps(&SrcColors[TexelIndex + 1].Component(0));
503   Объявляет — __m128 Pixel2 = _mm_loadu_ps(&SrcColors[TexelIndex + 2].Component(0));
504   Объявляет — __m128 Pixel3 = _mm_loadu_ps(&SrcColors[TexelIndex + 3].Component(0));
507   Записывает в Pixel0 значение _mm_shuffle_ps(Pixel0, Pixel0, _MM_SHUFFLE(3, 0, 1, 2))
508   Записывает в Pixel1 значение _mm_shuffle_ps(Pixel1, Pixel1, _MM_SHUFFLE(3, 0, 1, 2))
509   Записывает в Pixel2 значение _mm_shuffle_ps(Pixel2, Pixel2, _MM_SHUFFLE(3, 0, 1, 2))
510   Записывает в Pixel3 значение _mm_shuffle_ps(Pixel3, Pixel3, _MM_SHUFFLE(3, 0, 1, 2))
513   Объявляет — __m128 Mul = _mm_set_ps1(255.f);
514   Объявляет — __m128 Add = _mm_set_ps1(0.5f);
515   Записывает в Pixel0 значение _mm_add_ps(_mm_mul_ps(Pixel0, Mul), Add)
516   Записывает в Pixel1 значение _mm_add_ps(_mm_mul_ps(Pixel1, Mul), Add)
517   Записывает в Pixel2 значение _mm_add_ps(_mm_mul_ps(Pixel2, Mul), Add)
518   Записывает в Pixel3 значение _mm_add_ps(_mm_mul_ps(Pixel3, Mul), Add)
523   Записывает в Pixel0 значение _mm_min_ps(Mul, Pixel0)
524   Записывает в Pixel1 значение _mm_min_ps(Mul, Pixel1)
525   Записывает в Pixel2 значение _mm_min_ps(Mul, Pixel2)
526   Записывает в Pixel3 значение _mm_min_ps(Mul, Pixel3)
531   Объявляет — __m128i Pixel0i = _mm_cvttps_epi32(Pixel0);
532   Объявляет — __m128i Pixel1i = _mm_cvttps_epi32(Pixel1);
533   Объявляет — __m128i Pixel2i = _mm_cvttps_epi32(Pixel2);
534   Объявляет — __m128i Pixel3i = _mm_cvttps_epi32(Pixel3);
537   Объявляет — __m128i Out0 = _mm_packs_epi32(Pixel0i, Pixel1i);
538   Объявляет — __m128i Out1 = _mm_packs_epi32(Pixel2i, Pixel3i);
539   Объявляет — __m128i Out = _mm_packus_epi16(Out0, Out1);
542   Вызывает _mm_storeu_si128((__m128i*)&DestColors[TexelIndex], Out)
543   Ветка препроцессора — #else
544     Вызывает check(false)
```

<a id="sym-1441209"></a>

## FImageCore::CopyImage::__anon62ae3b5a0b02

Source/Runtime/ImageCore/Private/ImageCore.cpp, строка 548 · function

```
FImageCore::CopyImage::__anon62ae3b5a0b02(int64 TexelIndex)
```

Лямбда AST · строки 548–550

```
547 Захват лямбды — [DestColors, SrcColors]
549 Записывает в DestColors[TexelIndex] значение SrcColors[TexelIndex].QuantizeRound()
```

<a id="sym-1441210"></a>

## FImageCore::CopyImage::__anon62ae3b5a0c02

Source/Runtime/ImageCore/Private/ImageCore.cpp, строка 560 · function

```
FImageCore::CopyImage::__anon62ae3b5a0c02(int64 TexelIndex)
```

Лямбда AST · строки 560–562

```
559 Захват лямбды — [DestColors, SrcColors]
561 Записывает в DestColors[TexelIndex] значение SrcColors[TexelIndex].ToRGBE()
```

<a id="sym-1441211"></a>

## FImageCore::CopyImage::__anon62ae3b5a0d02

Source/Runtime/ImageCore/Private/ImageCore.cpp, строка 570 · function

```
FImageCore::CopyImage::__anon62ae3b5a0d02(int64 TexelIndex)
```

Лямбда AST · строки 570–577

```
569 Захват лямбды — [DestColors, SrcColors]
571 Объявляет — FLinearColor Src = SrcColors[TexelIndex];
572 Объявляет — uint16* Dst = DestColors + TexelIndex * 4;
573 Записывает в Dst[0] значение FColor::QuantizeUNormFloatTo16(Src.R)
574 Записывает в Dst[1] значение FColor::QuantizeUNormFloatTo16(Src.G)
575 Записывает в Dst[2] значение FColor::QuantizeUNormFloatTo16(Src.B)
576 Записывает в Dst[3] значение FColor::QuantizeUNormFloatTo16(Src.A)
```

<a id="sym-1441212"></a>

## FImageCore::CopyImage::__anon62ae3b5a0e02

Source/Runtime/ImageCore/Private/ImageCore.cpp, строка 585 · function

```
FImageCore::CopyImage::__anon62ae3b5a0e02(int64 TexelIndex)
```

Лямбда AST · строки 585–587

```
584 Захват лямбды — [DestColors, SrcColors]
586 Записывает в DestColors[TexelIndex] значение FFloat16Color(SrcColors[TexelIndex])
```

<a id="sym-1441213"></a>

## FImageCore::CopyImage::__anon62ae3b5a0f02

Source/Runtime/ImageCore/Private/ImageCore.cpp, строка 595 · function

```
FImageCore::CopyImage::__anon62ae3b5a0f02(int64 TexelIndex)
```

Лямбда AST · строки 595–597

```
594 Захват лямбды — [DestColors, SrcColors]
596 Записывает в DestColors[TexelIndex] значение FFloat16(SrcColors[TexelIndex].R)
```

<a id="sym-1441214"></a>

## FImageCore::CopyImage::__anon62ae3b5a1002

Source/Runtime/ImageCore/Private/ImageCore.cpp, строка 605 · function

```
FImageCore::CopyImage::__anon62ae3b5a1002(int64 TexelIndex)
```

Лямбда AST · строки 605–607

```
604 Захват лямбды — [DestColors, SrcColors]
606 Записывает в DestColors[TexelIndex] значение SrcColors[TexelIndex].R
```

<a id="sym-1441215"></a>

## FImageCore::CopyImage::__anon62ae3b5a1102

Source/Runtime/ImageCore/Private/ImageCore.cpp, строка 629 · function

```
FImageCore::CopyImage::__anon62ae3b5a1102(int64 TexelIndex)
```

Лямбда AST · строки 629–633

```
628 Захват лямбды — [DestColors, SrcLum]
630 Объявляет — uint8 Lum = SrcLum[TexelIndex];
631 Объявляет — FColor SrcColor(Lum, Lum, Lum, 255);
632 Записывает в DestColors[TexelIndex] значение SrcColor.ReinterpretAsLinear()
```

<a id="sym-1441216"></a>

## FImageCore::CopyImage::__anon62ae3b5a1202

Source/Runtime/ImageCore/Private/ImageCore.cpp, строка 637 · function

```
FImageCore::CopyImage::__anon62ae3b5a1202(int64 TexelIndex)
```

Лямбда AST · строки 637–641

```
636 Захват лямбды — [DestColors, SrcLum]
638 Объявляет — uint8 Lum = SrcLum[TexelIndex];
639 Объявляет — FColor SrcColor(Lum, Lum, Lum, 255);
640 Записывает в DestColors[TexelIndex] значение FLinearColor(SrcColor)
```

<a id="sym-1441217"></a>

## FImageCore::CopyImage::__anon62ae3b5a1302

Source/Runtime/ImageCore/Private/ImageCore.cpp, строка 645 · function

```
FImageCore::CopyImage::__anon62ae3b5a1302(int64 TexelIndex)
```

Лямбда AST · строки 645–649

```
644 Захват лямбды — [DestColors, SrcLum]
646 Объявляет — uint8 Lum = SrcLum[TexelIndex];
647 Объявляет — FColor SrcColor(Lum, Lum, Lum, 255);
648 Записывает в DestColors[TexelIndex] значение FLinearColor::FromPow22Color(SrcColor)
```

<a id="sym-1441218"></a>

## FImageCore::CopyImage::__anon62ae3b5a1402

Source/Runtime/ImageCore/Private/ImageCore.cpp, строка 659 · function

```
FImageCore::CopyImage::__anon62ae3b5a1402(int64 TexelIndex)
```

Лямбда AST · строки 659–662

```
658 Захват лямбды — [DestColors, SrcLum]
660 Объявляет — float Value = FColor::DequantizeUNorm16ToFloat(SrcLum[TexelIndex]);
661 Записывает в DestColors[TexelIndex] значение FLinearColor(Value, Value, Value, 1.0f)
```

<a id="sym-1441219"></a>

## FImageCore::CopyImage::__anon62ae3b5a1502

Source/Runtime/ImageCore/Private/ImageCore.cpp, строка 674 · function

```
FImageCore::CopyImage::__anon62ae3b5a1502(int64 TexelIndex)
```

Лямбда AST · строки 674–709

```
673 Захват лямбды — [DestColors, SrcColors]
675 Ветка препроцессора — #if PLATFORM_CPU_X86_FAMILY
677   Объявляет — __m128i Pixels = _mm_loadu_si128((const __m128i*)&SrcColors[TexelIndex]);
680   Объявляет — __m128i Zero = _mm_setzero_si128();
681   Объявляет — __m128i PixelsL = _mm_unpacklo_epi8(Pixels, Zero);
682   Объявляет — __m128i PixelsH = _mm_unpackhi_epi8(Pixels, Zero);
683   Объявляет — __m128i Pixel0 = _mm_unpacklo_epi16(PixelsL, Zero);
684   Объявляет — __m128i Pixel1 = _mm_unpackhi_epi16(PixelsL, Zero);
685   Объявляет — __m128i Pixel2 = _mm_unpacklo_epi16(PixelsH, Zero);
686   Объявляет — __m128i Pixel3 = _mm_unpackhi_epi16(PixelsH, Zero);
689   Объявляет — __m128 OneOver255 = _mm_set_ps1(1.f / 255.f);
690   Объявляет — __m128 Out0 = _mm_mul_ps(_mm_cvtepi32_ps(Pixel0), OneOver255);
691   Объявляет — __m128 Out1 = _mm_mul_ps(_mm_cvtepi32_ps(Pixel1), OneOver255);
692   Объявляет — __m128 Out2 = _mm_mul_ps(_mm_cvtepi32_ps(Pixel2), OneOver255);
693   Объявляет — __m128 Out3 = _mm_mul_ps(_mm_cvtepi32_ps(Pixel3), OneOver255);
696   Записывает в Out0 значение _mm_shuffle_ps(Out0, Out0, _MM_SHUFFLE(3, 0, 1, 2))
697   Записывает в Out1 значение _mm_shuffle_ps(Out1, Out1, _MM_SHUFFLE(3, 0, 1, 2))
698   Записывает в Out2 значение _mm_shuffle_ps(Out2, Out2, _MM_SHUFFLE(3, 0, 1, 2))
699   Записывает в Out3 значение _mm_shuffle_ps(Out3, Out3, _MM_SHUFFLE(3, 0, 1, 2))
702   Вызывает _mm_storeu_ps(&DestColors[TexelIndex + 0].Component(0), Out0)
703   Вызывает _mm_storeu_ps(&DestColors[TexelIndex + 1].Component(0), Out1)
704   Вызывает _mm_storeu_ps(&DestColors[TexelIndex + 2].Component(0), Out2)
705   Вызывает _mm_storeu_ps(&DestColors[TexelIndex + 3].Component(0), Out3)
706   Ветка препроцессора — #else
707     Вызывает check(false)
```

<a id="sym-1441220"></a>

## FImageCore::CopyImage::__anon62ae3b5a1602

Source/Runtime/ImageCore/Private/ImageCore.cpp, строка 711 · function

```
FImageCore::CopyImage::__anon62ae3b5a1602(int64 TexelIndex)
```

Лямбда AST · строки 711–713

```
710 Захват лямбды — [DestColors, SrcColors]
712 Записывает в DestColors[TexelIndex] значение SrcColors[TexelIndex].ReinterpretAsLinear()
```

<a id="sym-1441221"></a>

## FImageCore::CopyImage::__anon62ae3b5a1702

Source/Runtime/ImageCore/Private/ImageCore.cpp, строка 718 · function

```
FImageCore::CopyImage::__anon62ae3b5a1702(int64 TexelIndex)
```

Лямбда AST · строки 718–720

```
717 Захват лямбды — [DestColors, SrcColors]
719 Записывает в DestColors[TexelIndex] значение FLinearColor(SrcColors[TexelIndex])
```

<a id="sym-1441222"></a>

## FImageCore::CopyImage::__anon62ae3b5a1802

Source/Runtime/ImageCore/Private/ImageCore.cpp, строка 724 · function

```
FImageCore::CopyImage::__anon62ae3b5a1802(int64 TexelIndex)
```

Лямбда AST · строки 724–726

```
723 Захват лямбды — [DestColors, SrcColors]
725 Записывает в DestColors[TexelIndex] значение FLinearColor::FromPow22Color(SrcColors[TexelIndex])
```

<a id="sym-1441223"></a>

## FImageCore::CopyImage::__anon62ae3b5a1902

Source/Runtime/ImageCore/Private/ImageCore.cpp, строка 736 · function

```
FImageCore::CopyImage::__anon62ae3b5a1902(int64 TexelIndex)
```

Лямбда AST · строки 736–738

```
735 Захват лямбды — [DestColors, SrcColors]
737 Записывает в DestColors[TexelIndex] значение SrcColors[TexelIndex].FromRGBE()
```

<a id="sym-1441224"></a>

## FImageCore::CopyImage::__anon62ae3b5a1a02

Source/Runtime/ImageCore/Private/ImageCore.cpp, строка 746 · function

```
FImageCore::CopyImage::__anon62ae3b5a1a02(int64 TexelIndex)
```

Лямбда AST · строки 746–754

```
745 Захват лямбды — [DestColors, SrcColors]
747 Объявляет — int64 SrcIndex = TexelIndex * 4;
748 Записывает в DestColors[TexelIndex] значение FLinearColor( SrcColors[SrcIndex + 0] * (1.f/65535.0f), SrcColors[SrcIndex + 1] * (1.f/65535.0f), SrcColors[SrcIndex + 2] * (1.f/65535.0f), SrcColors[SrcIndex + 3] * (1.f/65535.0f) )
```

<a id="sym-1441225"></a>

## FImageCore::CopyImage::__anon62ae3b5a1b02

Source/Runtime/ImageCore/Private/ImageCore.cpp, строка 762 · function

```
FImageCore::CopyImage::__anon62ae3b5a1b02(int64 TexelIndex)
```

Лямбда AST · строки 762–764

```
761 Захват лямбды — [DestColors, SrcColors]
763 Записывает в DestColors[TexelIndex] значение SrcColors[TexelIndex].GetFloats()
```

<a id="sym-1441226"></a>

## FImageCore::CopyImage::__anon62ae3b5a1c02

Source/Runtime/ImageCore/Private/ImageCore.cpp, строка 772 · function

```
FImageCore::CopyImage::__anon62ae3b5a1c02(int64 TexelIndex)
```

Лямбда AST · строки 772–774

```
771 Захват лямбды — [DestColors, SrcColors]
773 Записывает в DestColors[TexelIndex] значение FLinearColor(SrcColors[TexelIndex].GetFloat(), 0, 0, 1)
```

<a id="sym-1441227"></a>

## FImageCore::CopyImage::__anon62ae3b5a1d02

Source/Runtime/ImageCore/Private/ImageCore.cpp, строка 782 · function

```
FImageCore::CopyImage::__anon62ae3b5a1d02(int64 TexelIndex)
```

Лямбда AST · строки 782–784

```
781 Захват лямбды — [DestColors, SrcColors]
783 Записывает в DestColors[TexelIndex] значение FLinearColor(SrcColors[TexelIndex], 0, 0, 1)
```

<a id="sym-1441228"></a>

## FImageCore::CopyImage::__anon62ae3b5a1e02

Source/Runtime/ImageCore/Private/ImageCore.cpp, строка 800 · function

```
FImageCore::CopyImage::__anon62ae3b5a1e02(int64 TexelIndex)
```

Лямбда AST · строки 800–821

```
799 Захват лямбды — [DestColors, SrcColors]
801 Ветка препроцессора — #if PLATFORM_CPU_X86_FAMILY
803   Объявляет — __m128i Pixels = _mm_loadu_si128((const __m128i*)&SrcColors[TexelIndex]);
806   Объявляет — __m128i Pixel01 = _mm_unpacklo_epi8(Pixels, Pixels);
807   Объявляет — __m128i Pixel23 = _mm_unpackhi_epi8(Pixels, Pixels);
810   Записывает в Pixel01 значение _mm_shufflelo_epi16(Pixel01, _MM_SHUFFLE(3, 0, 1, 2))
811   Записывает в Pixel01 значение _mm_shufflehi_epi16(Pixel01, _MM_SHUFFLE(3, 0, 1, 2))
812   Записывает в Pixel23 значение _mm_shufflelo_epi16(Pixel23, _MM_SHUFFLE(3, 0, 1, 2))
813   Записывает в Pixel23 значение _mm_shufflehi_epi16(Pixel23, _MM_SHUFFLE(3, 0, 1, 2))
816   Вызывает _mm_storeu_si128((__m128i*)&DestColors[TexelIndex * 4 + 0], Pixel01)
817   Вызывает _mm_storeu_si128((__m128i*)&DestColors[TexelIndex * 4 + 8], Pixel23)
818   Ветка препроцессора — #else
819     Вызывает check(false)
```

<a id="sym-1441229"></a>

## FImageCore::CopyImage::__anon62ae3b5a1f02

Source/Runtime/ImageCore/Private/ImageCore.cpp, строка 823 · function

```
FImageCore::CopyImage::__anon62ae3b5a1f02(int64 TexelIndex)
```

Лямбда AST · строки 823–830

```
822 Захват лямбды — [DestColors, SrcColors]
824 Объявляет — FColor Src = SrcColors[TexelIndex];
825 Объявляет — uint16* Dst = DestColors + TexelIndex * 4;
826 Записывает в Dst[0] значение (Src.R << 8) | Src.R
827 Записывает в Dst[1] значение (Src.G << 8) | Src.G
828 Записывает в Dst[2] значение (Src.B << 8) | Src.B
829 Записывает в Dst[3] значение (Src.A << 8) | Src.A
```

<a id="sym-1441230"></a>

## FImageCore::CopyImage::__anon62ae3b5a2002

Source/Runtime/ImageCore/Private/ImageCore.cpp, строка 840 · function

```
FImageCore::CopyImage::__anon62ae3b5a2002(int64 TexelIndex)
```

Лямбда AST · строки 840–847

```
839 Захват лямбды — [DestColors, SrcChannels]
841 Объявляет — const uint16* Src = SrcChannels + TexelIndex * 4;
842 Записывает в DestColors[TexelIndex] значение FColor( Requantize16to8(Src[0]), Requantize16to8(Src[1]), Requantize16to8(Src[2]), Requantize16to8(Src[3]))
```

<a id="sym-1441231"></a>

## FImageCore::CopyImage::__anon62ae3b5a2102

Source/Runtime/ImageCore/Private/ImageCore.cpp, строка 857 · function

```
FImageCore::CopyImage::__anon62ae3b5a2102(int64 TexelIndex)
```

Лямбда AST · строки 857–859

```
856 Захват лямбды — [DestLum, SrcColors]
858 Записывает в DestLum[TexelIndex] значение SrcColors[TexelIndex].R
```

<a id="sym-1441232"></a>

## FImageCore::CopyImage::__anon62ae3b5a2202

Source/Runtime/ImageCore/Private/ImageCore.cpp, строка 869 · function

```
FImageCore::CopyImage::__anon62ae3b5a2202(int64 TexelIndex)
```

Лямбда AST · строки 869–872

```
868 Захват лямбды — [SrcLum, DestColors]
870 Объявляет — uint8 Lum = SrcLum[TexelIndex];
871 Записывает в DestColors[TexelIndex] значение FColor(Lum,Lum,Lum,255)
```

<a id="sym-1441233"></a>

## FImageCore::CopyImage::__anon62ae3b5a2302

Source/Runtime/ImageCore/Private/ImageCore.cpp, строка 896 · function

```
FImageCore::CopyImage::__anon62ae3b5a2302(const FImageView & SrcImagePart,int64 StartY)
```

Лямбда AST · строки 896–908

```
895 Захват лямбды — [&]
897 Объявляет — FImage TempRow(SrcImage.SizeX, 1, 1, ERawImageFormat::RGBA32F, EGammaSpace::Linear);
898 Объявляет — int64 NumRows = SrcImagePart.SizeY;
900 Цикл — for(int64 RowY = StartY; RowY < StartY+NumRows; RowY++)
902   Объявляет — FImageView SrcRow = ImageParallelForGetOneRowView(SrcImage,RowY);
903   Объявляет — FImageView DestRow = ImageParallelForGetOneRowView(DestImage,RowY);
905   Вызывает FImageCore::CopyImage(SrcRow, TempRow)
906   Вызывает FImageCore::CopyImage(TempRow,DestRow)
```

<a id="sym-1441234"></a>

## SaturateToHalfFloat

Source/Runtime/ImageCore/Private/ImageCore.cpp, строка 913 · function

```
FLinearColor SaturateToHalfFloat(const FLinearColor & LinearCol)
```

AST · строки 913–923

```
915 Объявляет — static constexpr float MAX_HALF_FLOAT16 = 65504.0f;
917 Объявляет — FLinearColor Result;
918 Записывает в Result.R значение FMath::Clamp(LinearCol.R, -MAX_HALF_FLOAT16, MAX_HALF_FLOAT16)
919 Записывает в Result.G значение FMath::Clamp(LinearCol.G, -MAX_HALF_FLOAT16, MAX_HALF_FLOAT16)
920 Записывает в Result.B значение FMath::Clamp(LinearCol.B, -MAX_HALF_FLOAT16, MAX_HALF_FLOAT16)
921 Записывает в Result.A значение LinearCol.A
922 Возвращает Result
```

<a id="sym-1441235"></a>

## FImage::TransformToWorkingColorSpace

Source/Runtime/ImageCore/Private/ImageCore.cpp, строка 925 · function

```
void FImage::TransformToWorkingColorSpace(const FVector2d & SourceRedChromaticity,const FVector2d & SourceGreenChromaticity,const FVector2d & SourceBlueChromaticity,const FVector2d & SourceWhiteChromaticity,UE::Color::EChromaticAdaptationMethod Method,double EqualityTolerance)
```

Возвращает результат FImageCore::TransformToWorkingColorSpace с аргументами *this, SourceRedChromaticity, SourceGreenChromaticity, SourceBlueChromaticity, SourceWhiteChromaticity, Method, EqualityTolerance. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 925–928

```
927 Возвращает FImageCore::TransformToWorkingColorSpace(*this, SourceRedChromaticity, SourceGreenChromaticity, SourceBlueChromaticity, SourceWhiteChromaticity, Method, EqualityTolerance)
```

<a id="sym-1441236"></a>

## FImage::FImage

Source/Runtime/ImageCore/Private/ImageCore.cpp, строка 933 · function

```
FImage::FImage(int32 InSizeX,int32 InSizeY,int32 InNumSlices,ERawImageFormat::Type InFormat,EGammaSpace InGammaSpace)
```

AST · строки 933–937

```
934 Инициализирует — : FImageInfo(InSizeX,InSizeY,InNumSlices,InFormat,InGammaSpace)
936 Вызывает InitImageStorage(*this)
```

<a id="sym-1441237"></a>

## FImage::Init

Source/Runtime/ImageCore/Private/ImageCore.cpp, строка 939 · function

```
void FImage::Init(const FImageInfo & Info)
```

AST · строки 939–945

```
942 Объявляет — FImageInfo * MyInfo = this;
943 Записывает в *MyInfo значение Info
944 Вызывает InitImageStorage(*this)
```

<a id="sym-1441238"></a>

## FImage::Init

Source/Runtime/ImageCore/Private/ImageCore.cpp, строка 947 · function

```
void FImage::Init(int32 InSizeX,int32 InSizeY,int32 InNumSlices,ERawImageFormat::Type InFormat,EGammaSpace InGammaSpace)
```

AST · строки 947–955

```
949 Записывает в SizeX значение InSizeX
950 Записывает в SizeY значение InSizeY
951 Записывает в NumSlices значение InNumSlices
952 Записывает в Format значение InFormat
953 Записывает в GammaSpace значение InGammaSpace
954 Вызывает InitImageStorage(*this)
```

<a id="sym-1441239"></a>

## FImage::Init

Source/Runtime/ImageCore/Private/ImageCore.cpp, строка 958 · function

```
void FImage::Init(int32 InSizeX,int32 InSizeY,ERawImageFormat::Type InFormat,EGammaSpace InGammaSpace)
```

AST · строки 958–966

```
960 Записывает в SizeX значение InSizeX
961 Записывает в SizeY значение InSizeY
962 Записывает в NumSlices значение 1
963 Записывает в Format значение InFormat
964 Записывает в GammaSpace значение InGammaSpace
965 Вызывает InitImageStorage(*this)
```

<a id="sym-1441240"></a>

## FImage::FreeData

Source/Runtime/ImageCore/Private/ImageCore.cpp, строка 972 · function

```
void FImage::FreeData(bool bAsyncDetached)
```

AST · строки 972–999

```
974 Если ( !bAsyncDetached )
976   Вызывает RawData.Empty()
978 Иначе
983   Объявляет — TArray64<uint8>* PtrImageData = new TArray64<uint8> ();
984   Вызывает ::Swap(RawData,*PtrImageData)
986   Вызывает UE::Tasks::Launch(TEXT("FImage.FreeData.Task"), [PtrImageData]() // by value, not ref { TRACE_CPUPROFILER_EVENT_SCOPE(FImage.FreeData.Task); delete PtrImageData; return true; }, LowLevelTasks::ETaskPriority::BackgroundHigh)
```

<a id="sym-1441241"></a>

## FImage::FreeData::__anon62ae3b5a2402

Source/Runtime/ImageCore/Private/ImageCore.cpp, строка 988 · function

```
FImage::FreeData::__anon62ae3b5a2402()
```

Лямбда AST · строки 988–992

```
987 Захват лямбды — [PtrImageData]
989 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FImage.FreeData.Task)
990 Операция — delete PtrImageData
991 Возвращает true
```

<a id="sym-1441242"></a>

## FImage::ChangeFormat

Source/Runtime/ImageCore/Private/ImageCore.cpp, строка 1001 · function

```
void FImage::ChangeFormat(ERawImageFormat::Type DestFormat,EGammaSpace DestGammaSpace)
```

AST · строки 1001–1014

```
1003 Если ( Format == DestFormat && ( GammaSpace == DestGammaSpace || ! ERawImageFormat::GetFormatNeedsGammaSpace(Format)) )
1008 Иначе
1010   Объявляет — FImage Temp;
1011   Вызывает CopyTo(Temp,DestFormat,DestGammaSpace)
1012   Вызывает Swap(Temp)
```

<a id="sym-1441243"></a>

## FImage::CopyTo

Source/Runtime/ImageCore/Private/ImageCore.cpp, строка 1016 · function

```
void FImage::CopyTo(FImage & DestImage,ERawImageFormat::Type DestFormat,EGammaSpace DestGammaSpace) const
```

AST · строки 1016–1031

```
1021 Если ( DestGammaSpace == EGammaSpace::Pow22 && GammaSpace != EGammaSpace::Pow22 )
1024   Вызывает UE_LOGF(LogImageCore, Warning, "Pow22 should not be used as a Dest GammaSpace.  Pow22 Source should encode to sRGB Dest.")
1025   Записывает в DestGammaSpace значение EGammaSpace::sRGB
1029 Вызывает DestImage.Init(SizeX,SizeY,NumSlices,DestFormat,DestGammaSpace)
1030 Вызывает FImageCore::CopyImage(*this, DestImage)
```

<a id="sym-1441244"></a>

## FImageView::CopyTo

Source/Runtime/ImageCore/Private/ImageCore.cpp, строка 1033 · function

```
void FImageView::CopyTo(FImage & DestImage,ERawImageFormat::Type DestFormat,EGammaSpace DestGammaSpace) const
```

AST · строки 1033–1047

```
1038 Если ( DestGammaSpace == EGammaSpace::Pow22 && GammaSpace != EGammaSpace::Pow22 )
1041   Вызывает UE_LOGF(LogImageCore, Warning, "Pow22 should not be used as a Dest GammaSpace.  Pow22 Source should encode to sRGB Dest.")
1042   Записывает в DestGammaSpace значение EGammaSpace::sRGB
1045 Вызывает DestImage.Init(SizeX,SizeY,NumSlices,DestFormat,DestGammaSpace)
1046 Вызывает FImageCore::CopyImage(*this, DestImage)
```

<a id="sym-1441245"></a>

## FImage::ResizeTo

Source/Runtime/ImageCore/Private/ImageCore.cpp, строка 1050 · function

```
void FImage::ResizeTo(FImage & DestImage,int32 DestSizeX,int32 DestSizeY,ERawImageFormat::Type DestFormat,EGammaSpace DestGammaSpace) const
```

Передаёт управление FImageCore::ResizeTo с аргументами *this,DestImage,DestSizeX,DestSizeY,DestFormat,DestGammaSpace. Сам вызов записан как отдельная инструкция.

AST · строки 1050–1053

```
1052 Вызывает FImageCore::ResizeTo(*this,DestImage,DestSizeX,DestSizeY,DestFormat,DestGammaSpace)
```

<a id="sym-1441246"></a>

## FImageCore::ResizeTo

Source/Runtime/ImageCore/Private/ImageCore.cpp, строка 1056 · function

```
void FImageCore::ResizeTo(const FImageView & SourceImage,FImage & DestImage,int32 DestSizeX,int32 DestSizeY,ERawImageFormat::Type DestFormat,EGammaSpace DestGammaSpace)
```

Передаёт управление FImageCore::ResizeImageAllocDest с аргументами SourceImage,DestImage,DestSizeX,DestSizeY,DestFormat,DestGammaSpace. Сам вызов записан как отдельная инструкция.

AST · строки 1056–1059

```
1058 Вызывает FImageCore::ResizeImageAllocDest(SourceImage,DestImage,DestSizeX,DestSizeY,DestFormat,DestGammaSpace)
```

<a id="sym-1441247"></a>

## FImageView::GetSlice

Source/Runtime/ImageCore/Private/ImageCore.cpp, строка 1061 · function

```
FImageView FImageView::GetSlice(int32 SliceIndex) const
```

AST · строки 1061–1069

```
1063 Вызывает check( SliceIndex >= 0 && SliceIndex < NumSlices )
1064 Объявляет — FImageView Ret = *this;
1065 Записывает в Ret.NumSlices значение 1
1066 Объявляет — int64 BytesPerSlice = Ret.GetImageSizeBytes();
1067 Записывает в Ret.RawData значение (void *)((uint8 *)RawData + SliceIndex * BytesPerSlice)
1068 Возвращает Ret
```

<a id="sym-1441248"></a>

## FImage::GetSlice

Source/Runtime/ImageCore/Private/ImageCore.cpp, строка 1071 · function

```
FImageView FImage::GetSlice(int32 SliceIndex) const
```

AST · строки 1071–1080

```
1073 Вызывает check( SliceIndex >= 0 && SliceIndex < NumSlices )
1074 Объявляет — FImageView Ret = *this;
1075 Записывает в Ret.NumSlices значение 1
1076 Объявляет — int64 BytesPerSlice = Ret.GetImageSizeBytes();
1077 Вызывает check( RawData.Num() == NumSlices * BytesPerSlice )
1078 Записывает в Ret.RawData значение (void *)(RawData.GetData() + SliceIndex * BytesPerSlice)
1079 Возвращает Ret
```

<a id="sym-1441249"></a>

## FImage::Linearize

Source/Runtime/ImageCore/Private/ImageCore.cpp, строка 1082 · function

```
void FImage::Linearize(uint8 SourceEncoding,FImage & DestImage) const
```

AST · строки 1082–1276

```
1084 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Texture.Linearize)
1086 Записывает в DestImage.SizeX значение SizeX
1087 Записывает в DestImage.SizeY значение SizeY
1088 Записывает в DestImage.NumSlices значение NumSlices
1089 Записывает в DestImage.Format значение ERawImageFormat::RGBA32F
1090 Записывает в DestImage.GammaSpace значение EGammaSpace::Linear
1091 Вызывает InitImageStorage(DestImage)
1093 Объявляет — const FImage& SrcImage = *this;
1094 Вызывает check(SrcImage.SizeX == DestImage.SizeX)
1095 Вызывает check(SrcImage.SizeY == DestImage.SizeY)
1096 Вызывает check(SrcImage.NumSlices == DestImage.NumSlices)
1104 Объявляет — UE::Color::EEncoding SourceEncodingType = static_cast<UE::Color::EEncoding>(SourceEncoding);
1106 Если (SourceEncodingType == UE::Color::EEncoding::None)
1109   Вызывает FImageCore::CopyImage(SrcImage, DestImage)
1110   Завершает вызов без значения
1112 Иначе
1112   Если (SourceEncodingType >= UE::Color::EEncoding::Max)
1114     Вызывает UE_LOGF(LogImageCore, Warning, "Invalid encoding %d, falling back to linearization using CopyImage.", SourceEncoding)
1115     Вызывает FImageCore::CopyImage(SrcImage, DestImage)
1116     Завершает вызов без значения
1122 Если (SourceEncodingType == UE::Color::EEncoding::sRGB && ERawImageFormat::GetFormatNeedsGammaSpace(SrcImage.Format) )
1125   Объявляет — FImageView SrcImageView(SrcImage);
1126   Записывает в SrcImageView.GammaSpace значение EGammaSpace::sRGB
1127   Вызывает FImageCore::CopyImage(SrcImageView, DestImage)
1128   Завершает вызов без значения
1130 Иначе
1130   Если (SourceEncodingType == UE::Color::EEncoding::Gamma22 && ERawImageFormat::GetFormatNeedsGammaSpace(SrcImage.Format) )
1133     Объявляет — FImageView SrcImageView(SrcImage);
1134     Записывает в SrcImageView.GammaSpace значение EGammaSpace::Pow22
1135     Вызывает FImageCore::CopyImage(SrcImageView, DestImage)
1136     Завершает вызов без значения
1138   Иначе
1138     Если (SourceEncodingType == UE::Color::EEncoding::Linear )
1140       Объявляет — FImageView SrcImageView(SrcImage);
1141       Записывает в SrcImageView.GammaSpace значение EGammaSpace::Linear
1142       Вызывает FImageCore::CopyImage(SrcImageView, DestImage)
1143       Завершает вызов без значения
1149 Объявляет — const int64 NumTexels = int64(SrcImage.SizeX) * SrcImage.SizeY * SrcImage.NumSlices;
1151 Объявляет — int64 TexelsPerJob;
1152 Объявляет — int32 NumJobs = ParallelForComputeNumJobs(TexelsPerJob,NumTexels,MinPixelsPerJob,MinPixelsForAnyJob);
1154 Объявляет — TFunction<FLinearColor(const FLinearColor&)> DecodeFunction = UE::Color::GetColorDecodeFunction(SourceEncodingType);
1155 Вызывает check(DecodeFunction != nullptr)
1158 Объявляет — FLinearColor* DestColors = DestImage.AsRGBA32F().GetData();
1159 Выбор ветви — switch (SrcImage.Format)
1161   Ветка ERawImageFormat::G8
1163     Объявляет — const uint8* SrcLum = SrcImage.AsG8().GetData();
1164     Вызывает ParallelLoop(TEXT("Texture.Linearize.PF"), NumJobs, TexelsPerJob, NumTexels, [DestColors, SrcLum, DecodeFunction](int64 TexelIndex) { FColor SrcColor(SrcLum[TexelIndex], SrcLum[TexelIndex], SrcLum[TexelIndex], 255); FLinearColor Color = SrcColor.ReinterpretAsLinear(); Color = DecodeFunction(Color); DestColors[TexelIndex] = SaturateToHalfFloat(Color); })
1171     Выходит из ближайшего цикла или switch — break;
1174   Ветка ERawImageFormat::G16
1176     Объявляет — const uint16* SrcLum = SrcImage.AsG16().GetData();
1177     Вызывает ParallelLoop(TEXT("Texture.Linearize.PF"), NumJobs, TexelsPerJob, NumTexels, [DestColors, SrcLum, DecodeFunction](int64 TexelIndex) { float Value = FColor::DequantizeUNorm16ToFloat(SrcLum[TexelIndex]); FLinearColor Color = FLinearColor(Value, Value, Value, 1.0f); Color = DecodeFunction(Color); DestColors[TexelIndex] = SaturateToHalfFloat(Color); })
1184     Выходит из ближайшего цикла или switch — break;
1187   Ветка ERawImageFormat::BGRA8
1189     Объявляет — const FColor* SrcColors = SrcImage.AsBGRA8().GetData();
1190     Вызывает ParallelLoop(TEXT("Texture.Linearize.PF"), NumJobs, TexelsPerJob, NumTexels, [DestColors, SrcColors, DecodeFunction](int64 TexelIndex) { FLinearColor Color = SrcColors[TexelIndex].ReinterpretAsLinear(); Color = DecodeFunction(Color); DestColors[TexelIndex] = SaturateToHalfFloat(Color); })
1196     Выходит из ближайшего цикла или switch — break;
1199   Ветка ERawImageFormat::BGRE8
1201     Объявляет — const FColor* SrcColors = SrcImage.AsBGRE8().GetData();
1202     Вызывает ParallelLoop(TEXT("Texture.Linearize.PF"), NumJobs, TexelsPerJob, NumTexels, [DestColors, SrcColors, DecodeFunction](int64 TexelIndex) { FLinearColor Color = SrcColors[TexelIndex].FromRGBE(); Color = DecodeFunction(Color); DestColors[TexelIndex] = SaturateToHalfFloat(Color); })
1208     Выходит из ближайшего цикла или switch — break;
1211   Ветка ERawImageFormat::RGBA16
1213     Объявляет — const uint16* SrcColors = SrcImage.AsRGBA16().GetData();
1214     Вызывает ParallelLoop(TEXT("Texture.Linearize.PF"), NumJobs, TexelsPerJob, NumTexels, [DestColors, SrcColors, DecodeFunction](int64 TexelIndex) { int64 SrcIndex = TexelIndex * 4; FLinearColor Color( SrcColors[SrcIndex + 0] * (1.f/65535.0f), SrcColors[SrcIndex + 1] * (1.f/65535.0f), SrcColors[SrcIndex + 2] * (1.f/65535.0f), SrcColors[SrcIndex + 3] * (1.f/65535.0f) ); Color = DecodeFunction(Color); DestColors[TexelIndex] = SaturateToHalfFloat(Color); })
1226     Выходит из ближайшего цикла или switch — break;
1229   Ветка ERawImageFormat::RGBA16F
1231     Объявляет — const FFloat16Color* SrcColors = SrcImage.AsRGBA16F().GetData();
1232     Вызывает ParallelLoop(TEXT("Texture.Linearize.PF"), NumJobs, TexelsPerJob, NumTexels, [DestColors, SrcColors, DecodeFunction](int64 TexelIndex) { FLinearColor Color = SrcColors[TexelIndex].GetFloats(); Color = DecodeFunction(Color); DestColors[TexelIndex] = SaturateToHalfFloat(Color); })
1238     Выходит из ближайшего цикла или switch — break;
1241   Ветка ERawImageFormat::RGBA32F
1243     Объявляет — const FLinearColor* SrcColors = SrcImage.AsRGBA32F().GetData();
1244     Вызывает ParallelLoop(TEXT("Texture.Linearize.PF"), NumJobs, TexelsPerJob, NumTexels, [DestColors, SrcColors, DecodeFunction](int64 TexelIndex) { FLinearColor Color = DecodeFunction(SrcColors[TexelIndex]); DestColors[TexelIndex] = SaturateToHalfFloat(Color); })
1249     Выходит из ближайшего цикла или switch — break;
1252   Ветка ERawImageFormat::R16F
1254     Объявляет — const FFloat16* SrcColors = SrcImage.AsR16F().GetData();
1255     Вызывает ParallelLoop(TEXT("Texture.Linearize.PF"), NumJobs, TexelsPerJob, NumTexels, [DestColors, SrcColors, DecodeFunction](int64 TexelIndex) { FLinearColor Color(SrcColors[TexelIndex].GetFloat(), 0, 0, 1); Color = DecodeFunction(Color); DestColors[TexelIndex] = SaturateToHalfFloat(Color); })
1261     Выходит из ближайшего цикла или switch — break;
1264   Ветка ERawImageFormat::R32F
1266     Объявляет — const float* SrcColors = SrcImage.AsR32F().GetData();
1267     Вызывает ParallelLoop(TEXT("Texture.Linearize.PF"), NumJobs, TexelsPerJob, NumTexels, [DestColors, SrcColors, DecodeFunction](int64 TexelIndex) { FLinearColor Color(SrcColors[TexelIndex], 0, 0, 1); Color = DecodeFunction(Color); DestColors[TexelIndex] = SaturateToHalfFloat(Color); })
1273     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1441250"></a>

## FImage::Linearize::__anon62ae3b5a2502

Source/Runtime/ImageCore/Private/ImageCore.cpp, строка 1165 · function

```
FImage::Linearize::__anon62ae3b5a2502(int64 TexelIndex)
```

Лямбда AST · строки 1165–1170

```
1164 Захват лямбды — [DestColors, SrcLum, DecodeFunction]
1166 Объявляет — FColor SrcColor(SrcLum[TexelIndex], SrcLum[TexelIndex], SrcLum[TexelIndex], 255);
1167 Объявляет — FLinearColor Color = SrcColor.ReinterpretAsLinear();
1168 Записывает в Color значение DecodeFunction(Color)
1169 Записывает в DestColors[TexelIndex] значение SaturateToHalfFloat(Color)
```

<a id="sym-1441251"></a>

## FImage::Linearize::__anon62ae3b5a2602

Source/Runtime/ImageCore/Private/ImageCore.cpp, строка 1178 · function

```
FImage::Linearize::__anon62ae3b5a2602(int64 TexelIndex)
```

Лямбда AST · строки 1178–1183

```
1177 Захват лямбды — [DestColors, SrcLum, DecodeFunction]
1179 Объявляет — float Value = FColor::DequantizeUNorm16ToFloat(SrcLum[TexelIndex]);
1180 Объявляет — FLinearColor Color = FLinearColor(Value, Value, Value, 1.0f);
1181 Записывает в Color значение DecodeFunction(Color)
1182 Записывает в DestColors[TexelIndex] значение SaturateToHalfFloat(Color)
```

<a id="sym-1441252"></a>

## FImage::Linearize::__anon62ae3b5a2702

Source/Runtime/ImageCore/Private/ImageCore.cpp, строка 1191 · function

```
FImage::Linearize::__anon62ae3b5a2702(int64 TexelIndex)
```

Лямбда AST · строки 1191–1195

```
1190 Захват лямбды — [DestColors, SrcColors, DecodeFunction]
1192 Объявляет — FLinearColor Color = SrcColors[TexelIndex].ReinterpretAsLinear();
1193 Записывает в Color значение DecodeFunction(Color)
1194 Записывает в DestColors[TexelIndex] значение SaturateToHalfFloat(Color)
```

<a id="sym-1441253"></a>

## FImage::Linearize::__anon62ae3b5a2802

Source/Runtime/ImageCore/Private/ImageCore.cpp, строка 1203 · function

```
FImage::Linearize::__anon62ae3b5a2802(int64 TexelIndex)
```

Лямбда AST · строки 1203–1207

```
1202 Захват лямбды — [DestColors, SrcColors, DecodeFunction]
1204 Объявляет — FLinearColor Color = SrcColors[TexelIndex].FromRGBE();
1205 Записывает в Color значение DecodeFunction(Color)
1206 Записывает в DestColors[TexelIndex] значение SaturateToHalfFloat(Color)
```

<a id="sym-1441254"></a>

## FImage::Linearize::__anon62ae3b5a2902

Source/Runtime/ImageCore/Private/ImageCore.cpp, строка 1215 · function

```
FImage::Linearize::__anon62ae3b5a2902(int64 TexelIndex)
```

Лямбда AST · строки 1215–1225

```
1214 Захват лямбды — [DestColors, SrcColors, DecodeFunction]
1216 Объявляет — int64 SrcIndex = TexelIndex * 4;
1217 Объявляет — FLinearColor Color( SrcColors[SrcIndex + 0] * (1.f/65535.0f), SrcColors[SrcIndex + 1] * (1.f/65535.0f), SrcColors[SrcIndex + 2] * (1.f/65535.0f), SrcColors[SrcIndex + 3] * (1.f/65535.0f) );
1223 Записывает в Color значение DecodeFunction(Color)
1224 Записывает в DestColors[TexelIndex] значение SaturateToHalfFloat(Color)
```

<a id="sym-1441255"></a>

## FImage::Linearize::__anon62ae3b5a2a02

Source/Runtime/ImageCore/Private/ImageCore.cpp, строка 1233 · function

```
FImage::Linearize::__anon62ae3b5a2a02(int64 TexelIndex)
```

Лямбда AST · строки 1233–1237

```
1232 Захват лямбды — [DestColors, SrcColors, DecodeFunction]
1234 Объявляет — FLinearColor Color = SrcColors[TexelIndex].GetFloats();
1235 Записывает в Color значение DecodeFunction(Color)
1236 Записывает в DestColors[TexelIndex] значение SaturateToHalfFloat(Color)
```

<a id="sym-1441256"></a>

## FImage::Linearize::__anon62ae3b5a2b02

Source/Runtime/ImageCore/Private/ImageCore.cpp, строка 1245 · function

```
FImage::Linearize::__anon62ae3b5a2b02(int64 TexelIndex)
```

Лямбда AST · строки 1245–1248

```
1244 Захват лямбды — [DestColors, SrcColors, DecodeFunction]
1246 Объявляет — FLinearColor Color = DecodeFunction(SrcColors[TexelIndex]);
1247 Записывает в DestColors[TexelIndex] значение SaturateToHalfFloat(Color)
```

<a id="sym-1441257"></a>

## FImage::Linearize::__anon62ae3b5a2c02

Source/Runtime/ImageCore/Private/ImageCore.cpp, строка 1256 · function

```
FImage::Linearize::__anon62ae3b5a2c02(int64 TexelIndex)
```

Лямбда AST · строки 1256–1260

```
1255 Захват лямбды — [DestColors, SrcColors, DecodeFunction]
1257 Объявляет — FLinearColor Color(SrcColors[TexelIndex].GetFloat(), 0, 0, 1);
1258 Записывает в Color значение DecodeFunction(Color)
1259 Записывает в DestColors[TexelIndex] значение SaturateToHalfFloat(Color)
```

<a id="sym-1441258"></a>

## FImage::Linearize::__anon62ae3b5a2d02

Source/Runtime/ImageCore/Private/ImageCore.cpp, строка 1268 · function

```
FImage::Linearize::__anon62ae3b5a2d02(int64 TexelIndex)
```

Лямбда AST · строки 1268–1272

```
1267 Захват лямбды — [DestColors, SrcColors, DecodeFunction]
1269 Объявляет — FLinearColor Color(SrcColors[TexelIndex], 0, 0, 1);
1270 Записывает в Color значение DecodeFunction(Color)
1271 Записывает в DestColors[TexelIndex] значение SaturateToHalfFloat(Color)
```

<a id="sym-1441259"></a>

## FMipMapImage::Init

Source/Runtime/ImageCore/Private/ImageCore.cpp, строка 1280 · function

```
void FMipMapImage::Init(ERawImageFormat::Type InFormat,EGammaSpace InGammaSpace)
```

AST · строки 1280–1286

```
1282 Записывает в Format значение InFormat
1283 Записывает в GammaSpace значение InGammaSpace
1284 Вызывает SubImages.Empty()
1285 Вызывает RawData.Empty()
```

<a id="sym-1441260"></a>

## FMipMapImage::Init

Source/Runtime/ImageCore/Private/ImageCore.cpp, строка 1288 · function

```
void FMipMapImage::Init(int32 MipZeroWidth,int32 MipZeroHeight,int32 NumMips,ERawImageFormat::Type InFormat,EGammaSpace InGammaSpace)
```

AST · строки 1288–1314

```
1290 Записывает в Format значение InFormat
1291 Записывает в GammaSpace значение InGammaSpace
1293 Объявляет — const int32 BytesPerPixel = ERawImageFormat::GetBytesPerPixel(Format);
1294 Объявляет — int64 BufferSizeBytes = 0;
1296 Объявляет — int32 CurrMipWidth = MipZeroWidth;
1297 Объявляет — int32 CurrMipHeight = MipZeroHeight;
1299 Вызывает SubImages.Empty(NumMips)
1301 Тело цикла — do
1303   Объявляет — const int32 MipSizeBytes = CurrMipWidth * CurrMipHeight * BytesPerPixel;
1304   Вызывает SubImages.Add(FMipInfo{ CurrMipWidth, CurrMipHeight, BufferSizeBytes, MipSizeBytes })
1306   Обновляет BufferSizeBytes операцией += с MipSizeBytes
1307   Записывает в CurrMipWidth значение CurrMipWidth >> 1
1308   Записывает в CurrMipHeight значение CurrMipHeight >> 1
1309   Операция — NumMips--
1301 Условие продолжения — ((NumMips > 0) && (CurrMipWidth > 0) && (CurrMipHeight > 0))
1312 Вызывает RawData.Empty(BufferSizeBytes)
1313 Вызывает RawData.AddUninitialized(BufferSizeBytes)
```

<a id="sym-1441261"></a>

## FMipMapImage::CopyTo

Source/Runtime/ImageCore/Private/ImageCore.cpp, строка 1316 · function

```
void FMipMapImage::CopyTo(FMipMapImage & DestImage,ERawImageFormat::Type DestFormat,EGammaSpace DestGammaSpace)
```

AST · строки 1316–1341

```
1321 Если (DestGammaSpace == EGammaSpace::Pow22 && GammaSpace != EGammaSpace::Pow22)
1324   Вызывает UE_LOGF(LogImageCore, Warning, "Pow22 should not be used as a Dest GammaSpace.  Pow22 Source should encode to sRGB Dest.")
1325   Записывает в DestGammaSpace значение EGammaSpace::sRGB
1328 Объявляет — constexpr int32 MipLevel = 0;
1329 Объявляет — int32 Width, Height;
1330 Если (GetMipDimensions(MipLevel, Width, Height))
1333   Вызывает DestImage.Init(Width, Height, GetMipCount(), DestFormat, DestGammaSpace)
1334   Вызывает ParallelFor(GetMipCount(), [this, &DestImage](int32 MipLevel) { FImageView SrcMipImageView = GetMipImage(MipLevel); FImageView DestMipImageView = DestImage.GetMipImage(MipLevel); FImageCore::CopyImage(SrcMipImageView, DestMipImageView); })
```

<a id="sym-1441262"></a>

## FMipMapImage::CopyTo::__anon62ae3b5a2e02

Source/Runtime/ImageCore/Private/ImageCore.cpp, строка 1335 · function

```
FMipMapImage::CopyTo::__anon62ae3b5a2e02(int32 MipLevel)
```

Лямбда AST · строки 1335–1339

```
1334 Захват лямбды — [this, &DestImage]
1336 Объявляет — FImageView SrcMipImageView = GetMipImage(MipLevel);
1337 Объявляет — FImageView DestMipImageView = DestImage.GetMipImage(MipLevel);
1338 Вызывает FImageCore::CopyImage(SrcMipImageView, DestMipImageView)
```

<a id="sym-1441263"></a>

## FMipMapImage::ChangeFormat

Source/Runtime/ImageCore/Private/ImageCore.cpp, строка 1343 · function

```
void FMipMapImage::ChangeFormat(ERawImageFormat::Type DestFormat,EGammaSpace DestGammaSpace)
```

AST · строки 1343–1356

```
1345 Если (Format == DestFormat && (GammaSpace == DestGammaSpace || !ERawImageFormat::GetFormatNeedsGammaSpace(Format)))
1350 Иначе
1352   Объявляет — FMipMapImage Temp;
1353   Вызывает CopyTo(Temp, DestFormat, DestGammaSpace)
1354   Вызывает ::Swap(*this, Temp)
```

<a id="sym-1441264"></a>

## ERawImageFormat::GetNameView

Source/Runtime/ImageCore/Private/ImageCore.cpp, строка 1358 · function

```
const FUtf8StringView ERawImageFormat::GetNameView(Type Format)
```

AST · строки 1358–1375

```
1360 Выбор ветви — switch (Format)
1362   Ветка ERawImageFormat::G8
1362     Возвращает UTF8TEXTVIEW("G8")
1363   Ветка ERawImageFormat::G16
1363     Возвращает UTF8TEXTVIEW("G16")
1364   Ветка ERawImageFormat::R16F
1364     Возвращает UTF8TEXTVIEW("R16F")
1365   Ветка ERawImageFormat::R32F
1365     Возвращает UTF8TEXTVIEW("R32F")
1366   Ветка ERawImageFormat::BGRA8
1366     Возвращает UTF8TEXTVIEW("BGRA8")
1367   Ветка ERawImageFormat::BGRE8
1367     Возвращает UTF8TEXTVIEW("BGRE8")
1368   Ветка ERawImageFormat::RGBA16
1368     Возвращает UTF8TEXTVIEW("RGBA16")
1369   Ветка ERawImageFormat::RGBA16F
1369     Возвращает UTF8TEXTVIEW("RGBA16F")
1370   Ветка ERawImageFormat::RGBA32F
1370     Возвращает UTF8TEXTVIEW("RGBA32F")
1371   Ветка default
1372     Вызывает check(0)
1373     Возвращает UTF8TEXTVIEW("invalid")
```

<a id="sym-1441265"></a>

## ERawImageFormat::GetName

Source/Runtime/ImageCore/Private/ImageCore.cpp, строка 1378 · function

```
const TCHAR * ERawImageFormat::GetName(Type Format)
```

AST · строки 1378–1395

```
1380 Выбор ветви — switch (Format)
1382   Ветка ERawImageFormat::G8
1382     Возвращает TEXT("G8")
1383   Ветка ERawImageFormat::G16
1383     Возвращает TEXT("G16")
1384   Ветка ERawImageFormat::R16F
1384     Возвращает TEXT("R16F")
1385   Ветка ERawImageFormat::R32F
1385     Возвращает TEXT("R32F")
1386   Ветка ERawImageFormat::BGRA8
1386     Возвращает TEXT("BGRA8")
1387   Ветка ERawImageFormat::BGRE8
1387     Возвращает TEXT("BGRE8")
1388   Ветка ERawImageFormat::RGBA16
1388     Возвращает TEXT("RGBA16")
1389   Ветка ERawImageFormat::RGBA16F
1389     Возвращает TEXT("RGBA16F")
1390   Ветка ERawImageFormat::RGBA32F
1390     Возвращает TEXT("RGBA32F")
1391   Ветка default
1392     Вызывает check(0)
1393     Возвращает TEXT("invalid")
```

<a id="sym-1441266"></a>

## ERawImageFormat::GetFormatFromString

Source/Runtime/ImageCore/Private/ImageCore.cpp, строка 1397 · function

```
bool ERawImageFormat::GetFormatFromString(FUtf8StringView InString,ERawImageFormat::Type & OutType)
```

AST · строки 1397–1413

```
1399 Если (InString.Compare(UTF8TEXTVIEW("G8"), ESearchCase::IgnoreCase) == 0)
1399   Записывает в OutType значение ERawImageFormat::G8
1399   Возвращает true
1400 Иначе
1400   Если (InString.Compare(UTF8TEXTVIEW("G16"), ESearchCase::IgnoreCase) == 0)
1400     Записывает в OutType значение ERawImageFormat::G16
1400     Возвращает true
1401   Иначе
1401     Если (InString.Compare(UTF8TEXTVIEW("R16F"), ESearchCase::IgnoreCase) == 0)
1401       Записывает в OutType значение ERawImageFormat::R16F
1401       Возвращает true
1402     Иначе
1402       Если (InString.Compare(UTF8TEXTVIEW("R32F"), ESearchCase::IgnoreCase) == 0)
1402         Записывает в OutType значение ERawImageFormat::R32F
1402         Возвращает true
1403       Иначе
1403         Если (InString.Compare(UTF8TEXTVIEW("BGRA8"), ESearchCase::IgnoreCase) == 0)
1403           Записывает в OutType значение ERawImageFormat::BGRA8
1403           Возвращает true
1404         Иначе
1404           Если (InString.Compare(UTF8TEXTVIEW("BGRE8"), ESearchCase::IgnoreCase) == 0)
1404             Записывает в OutType значение ERawImageFormat::BGRE8
1404             Возвращает true
1405           Иначе
1405             Если (InString.Compare(UTF8TEXTVIEW("RGBA16"), ESearchCase::IgnoreCase) == 0)
1405               Записывает в OutType значение ERawImageFormat::RGBA16
1405               Возвращает true
1406             Иначе
1406               Если (InString.Compare(UTF8TEXTVIEW("RGBA16F"), ESearchCase::IgnoreCase) == 0)
1406                 Записывает в OutType значение ERawImageFormat::RGBA16F
1406                 Возвращает true
1407               Иначе
1407                 Если (InString.Compare(UTF8TEXTVIEW("RGBA32F"), ESearchCase::IgnoreCase) == 0)
1407                   Записывает в OutType значение ERawImageFormat::RGBA32F
1407                   Возвращает true
1408                 Иначе
1408                   Если (InString.Compare(UTF8TEXTVIEW("Invalid"), ESearchCase::IgnoreCase) == 0)
1408                     Записывает в OutType значение ERawImageFormat::Invalid
1408                     Возвращает true
1411 Записывает в OutType значение ERawImageFormat::Invalid
1412 Возвращает false
```

<a id="sym-1441267"></a>

## ERawImageFormat::GetBytesPerPixel

Source/Runtime/ImageCore/Private/ImageCore.cpp, строка 1415 · function

```
int64 ERawImageFormat::GetBytesPerPixel(Type Format)
```

AST · строки 1415–1449

```
1417 Объявляет — int64 BytesPerPixel = 0;
1418 Выбор ветви — switch (Format)
1420   Ветка ERawImageFormat::G8
1421     Записывает в BytesPerPixel значение 1
1422     Выходит из ближайшего цикла или switch — break;
1424   Ветка ERawImageFormat::G16
1425   Ветка ERawImageFormat::R16F
1426     Записывает в BytesPerPixel значение 2
1427     Выходит из ближайшего цикла или switch — break;
1429   Ветка ERawImageFormat::R32F
1430   Ветка ERawImageFormat::BGRA8
1431   Ветка ERawImageFormat::BGRE8
1432     Записывает в BytesPerPixel значение 4
1433     Выходит из ближайшего цикла или switch — break;
1435   Ветка ERawImageFormat::RGBA16
1436   Ветка ERawImageFormat::RGBA16F
1437     Записывает в BytesPerPixel значение 8
1438     Выходит из ближайшего цикла или switch — break;
1440   Ветка ERawImageFormat::RGBA32F
1441     Записывает в BytesPerPixel значение 16
1442     Выходит из ближайшего цикла или switch — break;
1444   Ветка default
1445     Вызывает check(0)
1446     Выходит из ближайшего цикла или switch — break;
1448 Возвращает BytesPerPixel
```

<a id="sym-1441268"></a>

## ERawImageFormat::NumChannels

Source/Runtime/ImageCore/Private/ImageCore.cpp, строка 1452 · function

```
int ERawImageFormat::NumChannels(Type Format)
```

AST · строки 1452–1469

```
1454 Выбор ветви — switch(Format)
1456   Ветка ERawImageFormat::G8
1456     Возвращает 1
1457   Ветка ERawImageFormat::BGRA8
1457     Возвращает 4
1458   Ветка ERawImageFormat::BGRE8
1458     Возвращает 3
1459   Ветка ERawImageFormat::RGBA16
1459     Возвращает 4
1460   Ветка ERawImageFormat::RGBA16F
1460     Возвращает 4
1461   Ветка ERawImageFormat::RGBA32F
1461     Возвращает 4
1462   Ветка ERawImageFormat::G16
1462     Возвращает 1
1463   Ветка ERawImageFormat::R16F
1463     Возвращает 1
1464   Ветка ERawImageFormat::R32F
1464     Возвращает 1
1465   Ветка default
1466     Вызывает check(0)
1467     Возвращает 0
```

<a id="sym-1441269"></a>

## ERawImageFormat::IsU8Channels

Source/Runtime/ImageCore/Private/ImageCore.cpp, строка 1471 · function

```
bool ERawImageFormat::IsU8Channels(Type Format)
```

AST · строки 1471–1475

```
1474 Возвращает Format == G8 || Format == BGRA8
```

<a id="sym-1441270"></a>

## ERawImageFormat::IsHDR

Source/Runtime/ImageCore/Private/ImageCore.cpp, строка 1477 · function

```
bool ERawImageFormat::IsHDR(Type Format)
```

AST · строки 1477–1480

```
1479 Возвращает Format == RGBA16F || Format == RGBA32F || Format == R16F || Format == R32F || Format == BGRE8
```

<a id="sym-1441271"></a>

## ERawImageFormat::HasAlphaChannel

Source/Runtime/ImageCore/Private/ImageCore.cpp, строка 1482 · function

```
bool ERawImageFormat::HasAlphaChannel(Type Format)
```

AST · строки 1482–1485

```
1484 Возвращает Format == BGRA8 || Format == RGBA16 || Format == RGBA16F || Format == RGBA32F
```

<a id="sym-1441272"></a>

## ERawImageFormat::GetOnePixelLinear

Source/Runtime/ImageCore/Private/ImageCore.cpp, строка 1487 · function

```
const FLinearColor ERawImageFormat::GetOnePixelLinear(const void * PixelData,ERawImageFormat::Type Format,EGammaSpace Gamma)
```

Границы Ctags · строки 1487–1556

```
1489 Выбор ветви — switch(Format)
1491   Ветка G8
1493     Объявляет — uint8 Gray = ((const uint8 *)PixelData)[0];
1494     Объявляет — FColor Color(Gray,Gray,Gray);
1495     Если ( Gamma == EGammaSpace::sRGB )
1496       Возвращает FLinearColor::FromSRGBColor(Color)
1497     Иначе
1497       Если ( Gamma == EGammaSpace::Pow22 )
1498         Возвращает FLinearColor::FromPow22Color(Color)
1499       Иначе
1500         Возвращает Color.ReinterpretAsLinear()
1502   Ветка G16
1504     Объявляет — const uint16 * Samples = (const uint16 *)PixelData;
1505     Объявляет — float Gray = Samples[0]*(1.f/65535.f);
1506     Возвращает FLinearColor(Gray,Gray,Gray,1.f)
1508   Ветка BGRA8
1510     Объявляет — FColor Color = *((const FColor *)PixelData);
1511     Если ( Gamma == EGammaSpace::sRGB )
1512       Возвращает FLinearColor::FromSRGBColor(Color)
1513     Иначе
1513       Если ( Gamma == EGammaSpace::Pow22 )
1514         Возвращает FLinearColor::FromPow22Color(Color)
1515       Иначе
1516         Возвращает Color.ReinterpretAsLinear()
1518   Ветка BGRE8
1520     Объявляет — FColor Color = *((const FColor *)PixelData);
1521     Возвращает Color.FromRGBE()
1523   Ветка RGBA16
1525     Объявляет — const uint16 * Samples = (const uint16 *)PixelData;
1526     Возвращает FLinearColor( Samples[0]*(1.f/65535.f), Samples[1]*(1.f/65535.f), Samples[2]*(1.f/65535.f), Samples[3]*(1.f/65535.f))
1532   Ветка RGBA16F
1534     Объявляет — FFloat16Color Color = *((const FFloat16Color *)PixelData);
1535     Возвращает Color.GetFloats()
1537   Ветка RGBA32F
1539     Возвращает *((const FLinearColor *)PixelData)
1541   Ветка R16F
1543     Объявляет — float R = FPlatformMath::LoadHalf((const uint16 *)PixelData);
1544     Возвращает FLinearColor(R,0,0,1.f)
1546   Ветка R32F
1548     Объявляет — float R = *((const float *)PixelData);
1549     Возвращает FLinearColor(R,0,0,1.f)
1552   Ветка default
1553     Вызывает check(0)
1554     Возвращает FLinearColor()
```

<a id="sym-1441273"></a>

## FImageCore::SanitizeFloat16AndSetAlphaOpaqueForBC6H

Source/Runtime/ImageCore/Private/ImageCore.cpp, строка 1559 · function

```
void FImageCore::SanitizeFloat16AndSetAlphaOpaqueForBC6H(const FImageView & InOutImageWhole)
```

AST · строки 1559–1579

```
1561 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Texture.SanitizeFloat16AndSetAlphaOpaqueForBC6H)
1562 Вызывает check(InOutImageWhole.Format == ERawImageFormat::RGBA16F)
1564 Вызывает ImageParallelFor(TEXT("PF.SanitizeFloat16AndSetAlphaOpaqueForBC6H"),InOutImageWhole,[](const FImageView & InOutImagePart,int64 RowY) { const int64 TexelNum = InOutImagePart.GetNumPixels(); FFloat16Color* Data = reinterpret_cast<FFloat16Color*>(InOutImagePart.RawData); for (int64 TexelIndex = 0; TexelIndex < TexelNum; ++TexelIndex) { FFloat16Color& F16Color = Data[TexelIndex]; F16Color.R = F16Color.R.GetClampedNonNegativeAndFinite(); F16Color.G = F16Color.G.GetClampedNonNegativeAndFinite(); F16Color.B = F16Color.B.GetClampedNonNegativeAndFinite(); F16Color.A.SetOne(); } } )
```

<a id="sym-1441274"></a>

## FImageCore::SanitizeFloat16AndSetAlphaOpaqueForBC6H::__anon62ae3b5a2f02

Source/Runtime/ImageCore/Private/ImageCore.cpp, строка 1565 · function

```
FImageCore::SanitizeFloat16AndSetAlphaOpaqueForBC6H::__anon62ae3b5a2f02(const FImageView & InOutImagePart,int64 RowY)
```

Лямбда AST · строки 1565–1578

```
1564 Захват лямбды — []
1566 Объявляет — const int64 TexelNum = InOutImagePart.GetNumPixels();
1567 Объявляет — FFloat16Color* Data = reinterpret_cast<FFloat16Color*>(InOutImagePart.RawData);
1569 Цикл — for (int64 TexelIndex = 0; TexelIndex < TexelNum; ++TexelIndex)
1571   Объявляет — FFloat16Color& F16Color = Data[TexelIndex];
1573   Записывает в F16Color.R значение F16Color.R.GetClampedNonNegativeAndFinite()
1574   Записывает в F16Color.G значение F16Color.G.GetClampedNonNegativeAndFinite()
1575   Записывает в F16Color.B значение F16Color.B.GetClampedNonNegativeAndFinite()
1576   Вызывает F16Color.A.SetOne()
```

<a id="sym-1441275"></a>

## FImageCore::DetectAlphaChannel

Source/Runtime/ImageCore/Private/ImageCore.cpp, строка 1581 · function

```
bool FImageCore::DetectAlphaChannel(const FImageView & InImage)
```

AST · строки 1581–1658

```
1583 Если ( ! HasAlphaChannel(InImage.Format) )
1585   Возвращает false
1588 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Texture.DetectAlphaChannel)
1592 Объявляет — const float FloatNonOpaqueAlpha = 254.5f / 255.f;
1594 Объявляет — int64 NumTexels = InImage.GetNumPixels();
1595 Объявляет — int64 TexelsPerJob;
1596 Объявляет — int32 NumJobs = ImageParallelForComputeNumJobsForPixels(TexelsPerJob,NumTexels);
1598 Если (InImage.Format == ERawImageFormat::BGRA8)
1600   Объявляет — TArrayView64<const FColor> SrcColorArray = InImage.AsBGRA8();
1601   Вызывает check(SrcColorArray.Num() == NumTexels)
1603   Объявляет — const FColor* ColorPtr = &SrcColorArray[0];
1605   Возвращает ParallelOr(TEXT("Texture.DetectAlphaChannel.PF"), NumJobs, TexelsPerJob, NumTexels, [&](int64 TexelIndex) { return (ColorPtr[TexelIndex].A != 255); })
1610 Иначе
1610   Если (InImage.Format == ERawImageFormat::RGBA32F)
1612     Объявляет — TArrayView64<const FLinearColor> SrcColorArray = InImage.AsRGBA32F();
1613     Вызывает check(SrcColorArray.Num() == NumTexels)
1615     Объявляет — const FLinearColor* ColorPtr = &SrcColorArray[0];
1617     Возвращает ParallelOr(TEXT("Texture.DetectAlphaChannel.PF"), NumJobs, TexelsPerJob, NumTexels, [&](int64 TexelIndex) { return (ColorPtr[TexelIndex].A <= FloatNonOpaqueAlpha); })
1622   Иначе
1622     Если (InImage.Format == ERawImageFormat::RGBA16)
1624       Объявляет — TArrayView64<const uint16> SrcChannelArray = InImage.AsRGBA16();
1625       Вызывает check(SrcChannelArray.Num() == NumTexels * 4)
1627       Объявляет — const uint16* ChannelPtr = &SrcChannelArray[0];
1629       Возвращает ParallelOr(TEXT("Texture.DetectAlphaChannel.PF"), NumJobs, TexelsPerJob, NumTexels, [&](int64 TexelIndex) { return (ChannelPtr[TexelIndex*4+3] != 0xFFFF); })
1634     Иначе
1634       Если (InImage.Format == ERawImageFormat::RGBA16F)
1636         Объявляет — TArrayView64<const FFloat16Color> SrcColorArray = InImage.AsRGBA16F();
1637         Вызывает check(SrcColorArray.Num() == NumTexels)
1639         Объявляет — const FFloat16Color* ColorPtr = &SrcColorArray[0];
1645         Возвращает ParallelOr(TEXT("Texture.DetectAlphaChannel.PF"), NumJobs, TexelsPerJob, NumTexels, [&](int64 TexelIndex) { return (ColorPtr[TexelIndex].A.GetFloat() <= FloatNonOpaqueAlpha); })
1650       Иначе
1654         Вызывает check(0)
1657 Возвращает false
```

<a id="sym-1441276"></a>

## FImageCore::DetectAlphaChannel::__anon62ae3b5a3002

Source/Runtime/ImageCore/Private/ImageCore.cpp, строка 1606 · function

```
FImageCore::DetectAlphaChannel::__anon62ae3b5a3002(int64 TexelIndex)
```

Лямбда AST · строки 1606–1608

```
1605 Захват лямбды — [&]
1607 Возвращает (ColorPtr[TexelIndex].A != 255)
```

<a id="sym-1441277"></a>

## FImageCore::DetectAlphaChannel::__anon62ae3b5a3102

Source/Runtime/ImageCore/Private/ImageCore.cpp, строка 1618 · function

```
FImageCore::DetectAlphaChannel::__anon62ae3b5a3102(int64 TexelIndex)
```

Лямбда AST · строки 1618–1620

```
1617 Захват лямбды — [&]
1619 Возвращает (ColorPtr[TexelIndex].A <= FloatNonOpaqueAlpha)
```

<a id="sym-1441278"></a>

## FImageCore::DetectAlphaChannel::__anon62ae3b5a3202

Source/Runtime/ImageCore/Private/ImageCore.cpp, строка 1630 · function

```
FImageCore::DetectAlphaChannel::__anon62ae3b5a3202(int64 TexelIndex)
```

Лямбда AST · строки 1630–1632

```
1629 Захват лямбды — [&]
1631 Возвращает (ChannelPtr[TexelIndex*4+3] != 0xFFFF)
```

<a id="sym-1441279"></a>

## FImageCore::DetectAlphaChannel::__anon62ae3b5a3302

Source/Runtime/ImageCore/Private/ImageCore.cpp, строка 1646 · function

```
FImageCore::DetectAlphaChannel::__anon62ae3b5a3302(int64 TexelIndex)
```

Лямбда AST · строки 1646–1648

```
1645 Захват лямбды — [&]
1647 Возвращает (ColorPtr[TexelIndex].A.GetFloat() <= FloatNonOpaqueAlpha)
```

<a id="sym-1441280"></a>

## SetAlphaOpaque_SingleThreaded

Source/Runtime/ImageCore/Private/ImageCore.cpp, строка 1660 · function

```
void SetAlphaOpaque_SingleThreaded(const FImageView & InImage)
```

AST · строки 1660–1731

```
1662 Объявляет — int64 NumPixels = (int64)InImage.SizeX * InImage.SizeY * InImage.NumSlices;
1664 Если (InImage.Format == ERawImageFormat::BGRA8)
1666   Объявляет — TArrayView64<FColor> SrcColorArray = InImage.AsBGRA8();
1667   Вызывает check(SrcColorArray.Num() == NumPixels)
1669   Объявляет — FColor* ColorPtr = &SrcColorArray[0];
1670   Объявляет — FColor* EndPtr = ColorPtr + SrcColorArray.Num();
1672   Цикл — for (; ColorPtr < EndPtr; ++ColorPtr)
1674     Записывает в ColorPtr->A значение 255
1677 Иначе
1677   Если (InImage.Format == ERawImageFormat::RGBA32F)
1679     Объявляет — TArrayView64<FLinearColor> SrcColorArray = InImage.AsRGBA32F();
1680     Вызывает check(SrcColorArray.Num() == NumPixels)
1682     Объявляет — FLinearColor* ColorPtr = &SrcColorArray[0];
1683     Объявляет — FLinearColor* EndPtr = ColorPtr + SrcColorArray.Num();
1685     Цикл — for (; ColorPtr < EndPtr; ++ColorPtr)
1687       Записывает в ColorPtr->A значение 1.f
1690   Иначе
1690     Если (InImage.Format == ERawImageFormat::RGBA16)
1692       Объявляет — TArrayView64<uint16> SrcChannelArray = InImage.AsRGBA16();
1693       Вызывает check(SrcChannelArray.Num() == NumPixels * 4)
1695       Объявляет — uint16* ChannelPtr = &SrcChannelArray[0];
1696       Объявляет — uint16* EndPtr = ChannelPtr + SrcChannelArray.Num();
1698       Цикл — for (; ChannelPtr < EndPtr; ChannelPtr += 4)
1700         Записывает в ChannelPtr[3] значение 0xFFFF
1703     Иначе
1703       Если (InImage.Format == ERawImageFormat::RGBA16F)
1705         Объявляет — TArrayView64<FFloat16Color> SrcColorArray = InImage.AsRGBA16F();
1706         Вызывает check(SrcColorArray.Num() == NumPixels)
1708         Объявляет — FFloat16Color* ColorPtr = &SrcColorArray[0];
1709         Объявляет — FFloat16Color* EndPtr = ColorPtr + SrcColorArray.Num();
1711         Объявляет — FFloat16 One(1.f);
1713         Цикл — for (; ColorPtr < EndPtr; ++ColorPtr)
1715           Записывает в ColorPtr->A значение One
1718       Иначе
1718         Если (InImage.Format == ERawImageFormat::G8 || InImage.Format == ERawImageFormat::BGRE8 || InImage.Format == ERawImageFormat::G16 || InImage.Format == ERawImageFormat::R16F || InImage.Format == ERawImageFormat::R32F)
1726         Иначе
1729           Вызывает check(0)
```

<a id="sym-1441281"></a>

## FImageCore::SetAlphaOpaque

Source/Runtime/ImageCore/Private/ImageCore.cpp, строка 1733 · function

```
void FImageCore::SetAlphaOpaque(const FImageView & InImage)
```

AST · строки 1733–1743

```
1735 Если ( ! HasAlphaChannel(InImage.Format) )
1737   Завершает вызов без значения
1740 Вызывает ImageParallelFor(TEXT("PF.SetAlphaOpaque"),InImage,[](const FImageView & Part,int64 Row) { SetAlphaOpaque_SingleThreaded(Part); } )
```

<a id="sym-1441282"></a>

## FImageCore::SetAlphaOpaque::__anon62ae3b5a3402

Source/Runtime/ImageCore/Private/ImageCore.cpp, строка 1740 · function

```
FImageCore::SetAlphaOpaque::__anon62ae3b5a3402(const FImageView & Part,int64 Row)
```

Лямбда AST · строки 1740–1742

```
1740 Захват лямбды — []
1741 Вызывает SetAlphaOpaque_SingleThreaded(Part)
```

<a id="sym-1441283"></a>

## FImageCore::TransformToWorkingColorSpace

Source/Runtime/ImageCore/Private/ImageCore.cpp, строка 1745 · function

```
void FImageCore::TransformToWorkingColorSpace(const FImageView & InLinearImage,const FVector2d & SourceRedChromaticity,const FVector2d & SourceGreenChromaticity,const FVector2d & SourceBlueChromaticity,const FVector2d & SourceWhiteChromaticity,UE::Color::EChromaticAdaptationMethod Method,double EqualityTolerance)
```

AST · строки 1745–1774

```
1747 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Texture.TransformToWorkingColorSpace)
1749 Вызывает check(InLinearImage.GammaSpace == EGammaSpace::Linear)
1751 Объявляет — const UE::Color::FColorSpace Source(SourceRedChromaticity, SourceGreenChromaticity, SourceBlueChromaticity, SourceWhiteChromaticity);
1752 Объявляет — const UE::Color::FColorSpace& Target = UE::Color::FColorSpace::GetWorking();
1754 Если (Source.Equals(Target, EqualityTolerance))
1756   Вызывает UE_LOGF(LogImageCore, VeryVerbose, "Source and working color spaces are equal within tolerance, bypass color space transformation.")
1757   Завершает вызов без значения
1760 Объявляет — UE::Color::FColorSpaceTransform Transform(Source, Target, Method);
1762 Объявляет — FLinearColor* ImageColors = InLinearImage.AsRGBA32F().GetData();
1764 Объявляет — const int64 NumTexels = int64(InLinearImage.SizeX) * InLinearImage.SizeY * InLinearImage.NumSlices;
1765 Объявляет — int64 TexelsPerJob;
1766 Объявляет — int32 NumJobs = ImageParallelForComputeNumJobsForPixels(TexelsPerJob, NumTexels);
1768 Вызывает ParallelLoop(TEXT("Texture.TransformToWorkingColorSpace.PF"), NumJobs, TexelsPerJob, NumTexels, [Transform, ImageColors](int64 TexelIndex) { FLinearColor Color = ImageColors[TexelIndex]; Color = Transform.Apply(Color); ImageColors[TexelIndex] = SaturateToHalfFloat(Color); })
```

<a id="sym-1441284"></a>

## FImageCore::TransformToWorkingColorSpace::__anon62ae3b5a3502

Source/Runtime/ImageCore/Private/ImageCore.cpp, строка 1769 · function

```
FImageCore::TransformToWorkingColorSpace::__anon62ae3b5a3502(int64 TexelIndex)
```

Лямбда AST · строки 1769–1773

```
1768 Захват лямбды — [Transform, ImageColors]
1770 Объявляет — FLinearColor Color = ImageColors[TexelIndex];
1771 Записывает в Color значение Transform.Apply(Color)
1772 Записывает в ImageColors[TexelIndex] значение SaturateToHalfFloat(Color)
```

<a id="sym-1441285"></a>

## FImageInfo::ImageInfoToCompactBinary

Source/Runtime/ImageCore/Private/ImageCore.cpp, строка 1778 · function

```
void FImageInfo::ImageInfoToCompactBinary(FCbObject & OutObject) const
```

AST · строки 1778–1790

```
1780 Объявляет — FCbWriter Writer;
1781 Вызывает Writer.BeginObject()
1782 Вызывает Writer.AddInteger("Version", ImageInfoSerializationVersion)
1783 Вызывает Writer.AddInteger("SizeX", SizeX)
1784 Вызывает Writer.AddInteger("SizeY", SizeY)
1785 Вызывает Writer.AddInteger("NumSlices", NumSlices)
1786 Вызывает Writer.AddInteger("GammaSpace", (uint8)GammaSpace)
1787 Вызывает Writer.AddString("Format", ERawImageFormat::GetNameView(Format))
1788 Вызывает Writer.EndObject()
1789 Записывает в OutObject значение Writer.Save().AsObject()
```

<a id="sym-1441286"></a>

## FImageInfo::ImageInfoFromCompactBinary

Source/Runtime/ImageCore/Private/ImageCore.cpp, строка 1792 · function

```
bool FImageInfo::ImageInfoFromCompactBinary(const FCbObject & InObject)
```

AST · строки 1792–1809

```
1794 Если (InObject["Version"].AsUInt32() != ImageInfoSerializationVersion)
1796   Возвращает false
1799 Записывает в SizeX значение InObject["SizeX"].AsInt32()
1800 Записывает в SizeY значение InObject["SizeY"].AsInt32()
1801 Записывает в NumSlices значение InObject["NumSlices"].AsInt32()
1802 Записывает в GammaSpace значение (EGammaSpace)InObject["GammaSpace"].AsUInt8()
1803 Если (ERawImageFormat::GetFormatFromString(InObject["Format"].AsString(), Format) == false)
1805   Возвращает false
1808 Возвращает true
```

<a id="sym-1441287"></a>

## FImageCore::GetFormatSTBIR

Source/Runtime/ImageCore/Private/ImageCore.cpp, строка 1838 · function

```
bool FImageCore::GetFormatSTBIR(ERawImageFormat::Type Format,EGammaSpace GammaSpace,int & DestNumChannels,stbir_datatype & DestDataType,stbir_pixel_layout & DestLayout)
```

AST · строки 1838–1903

```
1843 Вызывает check( Format < ERawImageFormat::MAX )
1849 Выбор ветви — switch(Format)
1851   Ветка ERawImageFormat::G8
1852     Записывает в DestNumChannels значение 1
1853     Если ( GammaSpace != EGammaSpace::Linear )
1854       Записывает в DestDataType значение STBIR_TYPE_UINT8_SRGB
1855     Иначе
1856       Записывает в DestDataType значение STBIR_TYPE_UINT8
1857     Записывает в DestLayout значение STBIR_1CHANNEL
1858     Возвращает true
1859   Ветка ERawImageFormat::BGRA8
1860     Записывает в DestNumChannels значение 4
1861     Если ( GammaSpace != EGammaSpace::Linear )
1862       Записывает в DestDataType значение STBIR_TYPE_UINT8_SRGB
1863     Иначе
1864       Записывает в DestDataType значение STBIR_TYPE_UINT8
1865     Записывает в DestLayout значение STBIR_BGRA_PM
1866     Возвращает true
1867   Ветка ERawImageFormat::BGRE8
1868     Возвращает false
1869   Ветка ERawImageFormat::RGBA16
1870     Записывает в DestNumChannels значение 4
1871     Записывает в DestDataType значение STBIR_TYPE_UINT16
1872     Записывает в DestLayout значение STBIR_RGBA_PM
1873     Возвращает true
1874   Ветка ERawImageFormat::RGBA16F
1875     Записывает в DestNumChannels значение 4
1876     Записывает в DestDataType значение STBIR_TYPE_HALF_FLOAT
1877     Записывает в DestLayout значение STBIR_RGBA_PM
1878     Возвращает true
1879   Ветка ERawImageFormat::RGBA32F
1880     Записывает в DestNumChannels значение 4
1881     Записывает в DestDataType значение STBIR_TYPE_FLOAT
1882     Записывает в DestLayout значение STBIR_RGBA_PM
1883     Возвращает true
1884   Ветка ERawImageFormat::G16
1885     Записывает в DestNumChannels значение 1
1886     Записывает в DestDataType значение STBIR_TYPE_UINT16
1887     Записывает в DestLayout значение STBIR_1CHANNEL
1888     Возвращает true
1889   Ветка ERawImageFormat::R16F
1890     Записывает в DestNumChannels значение 1
1891     Записывает в DestDataType значение STBIR_TYPE_HALF_FLOAT
1892     Записывает в DestLayout значение STBIR_1CHANNEL
1893     Возвращает true
1894   Ветка ERawImageFormat::R32F
1895     Записывает в DestNumChannels значение 1
1896     Записывает в DestDataType значение STBIR_TYPE_FLOAT
1897     Записывает в DestLayout значение STBIR_1CHANNEL
1898     Возвращает true
1900   Ветка default
1901     Возвращает false
```

<a id="sym-1441288"></a>

## FImageCore::ChangeToAlphaWeighted

Source/Runtime/ImageCore/Private/ImageCore.cpp, строка 1905 · function

```
stbir_pixel_layout FImageCore::ChangeToAlphaWeighted(stbir_pixel_layout layout)
```

AST · строки 1905–1923

```
1915 Выбор ветви — switch(layout)
1917   Ветка STBIR_RGBA_PM
1917     Возвращает STBIR_RGBA
1918   Ветка STBIR_BGRA_PM
1918     Возвращает STBIR_BGRA
1919   Ветка default
1920     Вызывает check(0)
1921     Возвращает layout
```

<a id="sym-1441289"></a>

## FImageCore::FilterIsNopWhenSameSize

Source/Runtime/ImageCore/Private/ImageCore.cpp, строка 1925 · function

```
bool FImageCore::FilterIsNopWhenSameSize(EResizeImageFilter FilterWithFlags)
```

AST · строки 1925–1954

```
1927 Объявляет — EResizeImageFilter Filter = FilterWithFlags & EResizeImageFilter::WithoutFlagsMask;
1928 Выбор ветви — switch(Filter)
1930   Ветка EResizeImageFilter::PointSample
1931   Ветка EResizeImageFilter::Box
1932   Ветка EResizeImageFilter::Triangle
1933   Ветка EResizeImageFilter::Default
1934   Ветка EResizeImageFilter::AdaptiveSharp
1935   Ветка EResizeImageFilter::AdaptiveSmooth
1936     Возвращает true
1939   Ветка EResizeImageFilter::CubicGaussian
1940   Ветка EResizeImageFilter::CubicSharp
1941   Ветка EResizeImageFilter::CubicMitchell
1942   Ветка EResizeImageFilter::MitchellOneQuarter
1943   Ветка EResizeImageFilter::MitchellOneSixth
1944   Ветка EResizeImageFilter::MitchellNegOneSixth
1945   Ветка EResizeImageFilter::MitchellNegOneThird
1946   Ветка EResizeImageFilter::Lanczos4
1947   Ветка EResizeImageFilter::Lanczos5
1948     Возвращает false
1950   Ветка default
1951     Вызывает check(false)
1952     Возвращает false
```

<a id="sym-1441290"></a>

## FImageCore::pulse_cubic_mitchell_B

Source/Runtime/ImageCore/Private/ImageCore.cpp, строка 1962 · function

```
float FImageCore::pulse_cubic_mitchell_B(const float signed_x,const float B)
```

AST · строки 1962–1977

```
1964 Объявляет — const float ax = fabsf(signed_x);
1965 Если (ax<1.f)
1967   Возвращает ax*ax* ( ((9/6.f)-(6/6.f)*B)*ax - (15/6.f) + (9/6.f)*B ) + ((6/6.f) - (2/6.f)*B)
1969 Иначе
1969   Если (ax<2.f)
1971     Возвращает ax*ax* ( ((2/6.f)*B - (3/6.f))*ax + ((15/6.f) - (9/6.f)*B) ) + ((12/6.f)*B - (24/6.f))*ax + ((12/6.f) - (4/6.f)*B)
1973   Иначе
1975     Возвращает 0.0f
```

<a id="sym-1441291"></a>

## FImageCore::my_filter_mitchell_B

Source/Runtime/ImageCore/Private/ImageCore.cpp, строка 1982 · function

```
float FImageCore::my_filter_mitchell_B(float x,float s,void * user_data)
```

AST · строки 1982–1987

```
1984 Объявляет — const float B = 1.f/denom;
1986 Возвращает pulse_cubic_mitchell_B(x,B)
```

<a id="sym-1441292"></a>

## FImageCore::my_pulse_sinc

Source/Runtime/ImageCore/Private/ImageCore.cpp, строка 1989 · function

```
float FImageCore::my_pulse_sinc(const float x)
```

AST · строки 1989–2003

```
1991 Объявляет — const float pix = (3.141592653590f) * x;
1993 Объявляет — const float tiny = 1e-4f;
1994 Если ( fabsf(pix) < tiny )
1997   Возвращает 1.f - (pix*pix)*(1/6.f)
1999 Иначе
2001   Возвращает sinf(pix) / pix
```

<a id="sym-1441293"></a>

## FImageCore::my_filter_lanczos

Source/Runtime/ImageCore/Private/ImageCore.cpp, строка 2006 · function

```
float FImageCore::my_filter_lanczos(float x,float support)
```

AST · строки 2006–2013

```
2008 Если ( fabsf(x) >= support )
2008   Возвращает 0.f
2010 Объявляет — float pulse = my_pulse_sinc(x);
2011 Объявляет — float window = my_pulse_sinc(x * (1.f/support));
2012 Возвращает pulse * window
```

<a id="sym-1441294"></a>

## FImageCore::my_filter_lanczos4

Source/Runtime/ImageCore/Private/ImageCore.cpp, строка 2015 · function

```
float FImageCore::my_filter_lanczos4(float x,float s,void * user_data)
```

Возвращает результат my_filter_lanczos с аргументами x,2.f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2015–2018

```
2017 Возвращает my_filter_lanczos(x,2.f)
```

<a id="sym-1441295"></a>

## FImageCore::my_filter_lanczos5

Source/Runtime/ImageCore/Private/ImageCore.cpp, строка 2019 · function

```
float FImageCore::my_filter_lanczos5(float x,float s,void * user_data)
```

Возвращает результат my_filter_lanczos с аргументами x,2.5f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2019–2022

```
2021 Возвращает my_filter_lanczos(x,2.5f)
```

<a id="sym-1441296"></a>

## FImageCore::my_filter_support_two

Source/Runtime/ImageCore/Private/ImageCore.cpp, строка 2024 · function

```
float FImageCore::my_filter_support_two(float s,void * user_data)
```

AST · строки 2024–2027

```
2026 Возвращает 2
```

<a id="sym-1441297"></a>

## FImageCore::my_filter_support_twoandhalf

Source/Runtime/ImageCore/Private/ImageCore.cpp, строка 2028 · function

```
float FImageCore::my_filter_support_twoandhalf(float s,void * user_data)
```

AST · строки 2028–2031

```
2030 Возвращает 2.5f
```

<a id="sym-1441298"></a>

## FImageCore::MapFilterToStb

Source/Runtime/ImageCore/Private/ImageCore.cpp, строка 2047 · function

```
stbir_filter FImageCore::MapFilterToStb(EResizeImageFilter FilterWithFlags,int64 SizeFm,int64 SizeTo,uint32 WrapFlag,stbir_edge & OutStbirEdgeMode,stbir_kernel_and_support & OutCustomKS)
```

AST · строки 2047–2102

```
2050 Если ( SizeFm == SizeTo && FilterIsNopWhenSameSize(FilterWithFlags) )
2052   Записывает в OutStbirEdgeMode значение STBIR_EDGE_CLAMP
2053   Возвращает STBIR_FILTER_POINT_SAMPLE
2056 Записывает в OutStbirEdgeMode значение WrapFlag ? STBIR_EDGE_WRAP : STBIR_EDGE_CLAMP
2058 Объявляет — EResizeImageFilter Filter = FilterWithFlags & EResizeImageFilter::WithoutFlagsMask;
2061 Объявляет — const stbir_filter STBIR_FILTER_OutCustomKS = STBIR_FILTER_DEFAULT;
2063 Выбор ветви — switch(Filter)
2065   Ветка EResizeImageFilter::Box
2065     Возвращает STBIR_FILTER_BOX
2066   Ветка EResizeImageFilter::Triangle
2066     Возвращает STBIR_FILTER_TRIANGLE
2067   Ветка EResizeImageFilter::CubicGaussian
2067     Возвращает STBIR_FILTER_CUBICBSPLINE
2068   Ветка EResizeImageFilter::CubicSharp
2068     Возвращает STBIR_FILTER_CATMULLROM
2069   Ветка EResizeImageFilter::CubicMitchell
2069     Возвращает STBIR_FILTER_MITCHELL
2070   Ветка EResizeImageFilter::PointSample
2070     Возвращает STBIR_FILTER_POINT_SAMPLE
2072   Ветка EResizeImageFilter::MitchellOneQuarter
2073     Записывает в OutCustomKS значение c_my_ks_mitchell_onequarter
2074     Возвращает STBIR_FILTER_OutCustomKS
2075   Ветка EResizeImageFilter::MitchellOneSixth
2076     Записывает в OutCustomKS значение c_my_ks_mitchell_onesixth
2077     Возвращает STBIR_FILTER_OutCustomKS
2078   Ветка EResizeImageFilter::MitchellNegOneSixth
2079     Записывает в OutCustomKS значение c_my_ks_mitchell_negonesixth
2080     Возвращает STBIR_FILTER_OutCustomKS
2081   Ветка EResizeImageFilter::MitchellNegOneThird
2082     Записывает в OutCustomKS значение c_my_ks_mitchell_negonethird
2083     Возвращает STBIR_FILTER_OutCustomKS
2084   Ветка EResizeImageFilter::Lanczos4
2085     Записывает в OutCustomKS значение c_my_ks_lanczos4
2086     Возвращает STBIR_FILTER_OutCustomKS
2087   Ветка EResizeImageFilter::Lanczos5
2088     Записывает в OutCustomKS значение c_my_ks_lanczos5
2089     Возвращает STBIR_FILTER_OutCustomKS
2091   Ветка EResizeImageFilter::Default
2092   Ветка EResizeImageFilter::AdaptiveSharp
2093     Возвращает ( SizeFm < SizeTo ) ? STBIR_FILTER_CATMULLROM : STBIR_FILTER_MITCHELL
2095   Ветка EResizeImageFilter::AdaptiveSmooth
2096     Возвращает ( SizeFm < SizeTo ) ? STBIR_FILTER_MITCHELL : STBIR_FILTER_CUBICBSPLINE
2098   Ветка default
2099     Вызывает check(false)
2100     Возвращает STBIR_FILTER_DEFAULT
```

<a id="sym-1441299"></a>

## FImageCore::ResizeImage

Source/Runtime/ImageCore/Private/ImageCore.cpp, строка 2106 · function

```
void FImageCore::ResizeImage(const FImageView & SourceImage,const FImageView & DestImage,EResizeImageFilter Filter)
```

AST · строки 2106–2274

```
2108 Вызывает check( SourceImage.IsImageInfoValid() )
2109 Вызывает check( DestImage.IsImageInfoValid() )
2111 Объявляет — int64 DestNumPixels = DestImage.GetNumPixels();
2112 Если ( DestNumPixels == 0 )
2114   Завершает вызов без значения
2117 Если ( SourceImage.NumSlices != 1 || DestImage.NumSlices != 1 )
2119   Если ( SourceImage.NumSlices == DestImage.NumSlices )
2124     Вызывает ParallelFor(TEXT("ResizeImage.Slices"), SourceImage.NumSlices, 1, [&](int64 SliceIndex) { const FImageView SourceSlice = SourceImage.GetSlice(SliceIndex); const FImageView DestSlice = DestImage.GetSlice(SliceIndex); ResizeImage(SourceSlice,DestSlice,Filter); }, EParallelForFlags::Unbalanced)
2131   Иначе
2135     Вызывает UE_LOGF(LogImageCore,Error,"ResizeImage: different slice count : %d -> %d", SourceImage.NumSlices,DestImage.NumSlices)
2141   Завершает вызов без значения
2145 Вызывает check( SourceImage.NumSlices == 1 && DestImage.NumSlices == 1 )
2147 Если ( SourceImage.SizeX == DestImage.SizeX && SourceImage.SizeY == DestImage.SizeY && FilterIsNopWhenSameSize(Filter) )
2152   Вызывает FImageCore::CopyImage(SourceImage,DestImage)
2153   Завершает вызов без значения
2157 Вызывает check( DestImage.GetGammaSpace() != EGammaSpace::Pow22 )
2159 Объявляет — int SourceNumChannels;
2160 Объявляет — stbir_datatype SourceDataType;
2161 Объявляет — stbir_pixel_layout SourceLayout;
2162 Объявляет — bool SourceOk = GetFormatSTBIR(SourceImage.Format,SourceImage.GetGammaSpace(), SourceNumChannels,SourceDataType,SourceLayout);
2165 Объявляет — int DestNumChannels;
2166 Объявляет — stbir_datatype DestDataType;
2167 Объявляет — stbir_pixel_layout DestLayout;
2168 Объявляет — bool DestOk = GetFormatSTBIR(DestImage.Format,DestImage.GetGammaSpace(), DestNumChannels,DestDataType,DestLayout);
2171 Если ( !SourceOk || !DestOk || SourceNumChannels != DestNumChannels )
2177   Объявляет — FImageView SourceImageF32Linear = SourceImage;
2178   Объявляет — FImage SourceScratch;
2179   Если ( SourceImageF32Linear.Format != ERawImageFormat::RGBA32F )
2182     Вызывает SourceImage.CopyTo(SourceScratch,ERawImageFormat::RGBA32F,EGammaSpace::Linear)
2183     Записывает в SourceImageF32Linear значение SourceScratch
2186   Объявляет — FImageView DestImageF32Linear = DestImage;
2187   Объявляет — FImage DestScratch;
2188   Если ( DestImageF32Linear.Format != ERawImageFormat::RGBA32F )
2191     Вызывает DestScratch.Init(DestImage.SizeX,DestImage.SizeY,ERawImageFormat::RGBA32F,EGammaSpace::Linear)
2192     Записывает в DestImageF32Linear значение DestScratch
2196   Вызывает ResizeImage(SourceImageF32Linear,DestImageF32Linear, Filter)
2199   Если ( DestImageF32Linear.RawData != DestImage.RawData )
2201     Вызывает FImageCore::CopyImage(DestImageF32Linear,DestImage)
2204   Завершает вызов без значения
2209 Объявляет — STBIR_RESIZE resize;
2210 Вызывает stbir_resize_init( &resize, SourceImage.RawData,SourceImage.SizeX,SourceImage.SizeY,SourceImage.GetBytesPerPixel()*SourceImage.SizeX, DestImage.RawData,DestImage.SizeX,DestImage.SizeY,DestImage.GetBytesPerPixel()*DestImage.SizeX, SourceLayout,SourceDataType)
2217 Вызывает check( SourceNumChannels == DestNumChannels )
2218 Если ( (uint32)( Filter & EResizeImageFilter::Flag_AlphaWeighted ) && SourceNumChannels == 4 )
2220   Записывает в SourceLayout значение ChangeToAlphaWeighted(SourceLayout)
2221   Записывает в DestLayout значение ChangeToAlphaWeighted(DestLayout)
2224 Вызывает stbir_set_pixel_layouts(&resize,SourceLayout,DestLayout)
2225 Вызывает stbir_set_datatypes(&resize,SourceDataType,DestDataType)
2227 Объявляет — stbir_edge StbirEdgeX,StbirEdgeY;
2228 Объявляет — stbir_kernel_and_support StbirKSX,StbirKSY;
2229 Объявляет — stbir_filter StbirFilterX = MapFilterToStb(Filter,SourceImage.SizeX,DestImage.SizeX, (uint32)(Filter & EResizeImageFilter::Flag_WrapX), StbirEdgeX, StbirKSX);
2230 Объявляет — stbir_filter StbirFilterY = MapFilterToStb(Filter,SourceImage.SizeY,DestImage.SizeY, (uint32)(Filter & EResizeImageFilter::Flag_WrapY), StbirEdgeY, StbirKSY);
2232 Вызывает stbir_set_edgemodes(&resize, StbirEdgeX, StbirEdgeY)
2233 Вызывает stbir_set_filters(&resize, StbirFilterX, StbirFilterY)
2234 Вызывает stbir_set_filter_callbacks(&resize,StbirKSX.kernel,StbirKSX.support,StbirKSY.kernel,StbirKSY.support)
2236 Объявляет — const int32 NumWorkers = FTaskGraphInterface::Get().GetNumWorkerThreads();
2239 Объявляет — int32 MaxNumSplits = NumWorkers*2 - 1;
2242 Если ( MaxNumSplits * MinPixelsPerJob > DestNumPixels )
2244   Записывает в MaxNumSplits значение (int)(DestNumPixels/MinPixelsPerJob)
2247 Если ( MaxNumSplits <= 1 )
2250   Объявляет — bool ok = !! stbir_resize_extended(&resize);
2251   Вызывает check(ok)
2253   Завершает вызов без значения
2258 Объявляет — int64 NumSplits = stbir_build_samplers_with_splits(&resize,MaxNumSplits);
2259 Вызывает check( NumSplits > 0 )
2261 Если ( NumSplits == 1 )
2263   Вызывает stbir_resize_extended_split(&resize,0,1)
2265 Иначе
2267   Вызывает ParallelFor(TEXT("ResizeImage"), NumSplits, 1, [&](int64 SplitIndex) { stbir_resize_extended_split(&resize,SplitIndex,1); }, EParallelForFlags::Unbalanced)
2273 Вызывает stbir_free_samplers(&resize)
```

<a id="sym-1441300"></a>

## FImageCore::ResizeImage::__anon62ae3b5a3602

Source/Runtime/ImageCore/Private/ImageCore.cpp, строка 2125 · function

```
FImageCore::ResizeImage::__anon62ae3b5a3602(int64 SliceIndex)
```

Лямбда AST · строки 2125–2129

```
2124 Захват лямбды — [&]
2126 Объявляет — const FImageView SourceSlice = SourceImage.GetSlice(SliceIndex);
2127 Объявляет — const FImageView DestSlice = DestImage.GetSlice(SliceIndex);
2128 Вызывает ResizeImage(SourceSlice,DestSlice,Filter)
```

<a id="sym-1441301"></a>

## FImageCore::ResizeImage::__anon62ae3b5a3702

Source/Runtime/ImageCore/Private/ImageCore.cpp, строка 2268 · function

```
FImageCore::ResizeImage::__anon62ae3b5a3702(int64 SplitIndex)
```

Лямбда AST · строки 2268–2270

```
2267 Захват лямбды — [&]
2269 Вызывает stbir_resize_extended_split(&resize,SplitIndex,1)
```

<a id="sym-1441302"></a>

## FImageCore::ResizeImageAllocDest

Source/Runtime/ImageCore/Private/ImageCore.cpp, строка 2276 · function

```
void FImageCore::ResizeImageAllocDest(const FImageView & SourceImage,FImage & DestImage,int32 DestSizeX,int32 DestSizeY,ERawImageFormat::Type DestFormat,EGammaSpace DestGammaSpace,EResizeImageFilter Filter)
```

AST · строки 2276–2286

```
2278 Вызывает check( DestImage.RawData.Num() == 0 || SourceImage.RawData != DestImage.GetPixelPointer(0,0) )
2281 Вызывает check( DestGammaSpace != EGammaSpace::Pow22 )
2284 Вызывает DestImage.Init(DestSizeX,DestSizeY,SourceImage.NumSlices,DestFormat,DestGammaSpace)
2285 Вызывает ResizeImage(SourceImage,DestImage,Filter)
```

<a id="sym-1441303"></a>

## FImageCore::ResizeImageAllocDest

Source/Runtime/ImageCore/Private/ImageCore.cpp, строка 2288 · function

```
void FImageCore::ResizeImageAllocDest(const FImageView & SourceImage,FImage & DestImage,int32 DestSizeX,int32 DestSizeY,EResizeImageFilter Filter)
```

AST · строки 2288–2299

```
2290 Объявляет — EGammaSpace DestGammaSpace = SourceImage.GetGammaSpace();
2293 Если ( DestGammaSpace == EGammaSpace::Pow22 )
2295   Записывает в DestGammaSpace значение EGammaSpace::sRGB
2298 Вызывает ResizeImageAllocDest(SourceImage,DestImage,DestSizeX,DestSizeY,SourceImage.Format,DestGammaSpace,Filter)
```

<a id="sym-1441304"></a>

## FImageCore::ResizeImageInPlace

Source/Runtime/ImageCore/Private/ImageCore.cpp, строка 2301 · function

```
void FImageCore::ResizeImageInPlace(FImage & Image,int32 DestSizeX,int32 DestSizeY,ERawImageFormat::Type DestFormat,EGammaSpace DestGammaSpace,EResizeImageFilter Filter)
```

AST · строки 2301–2319

```
2303 Если ( DestSizeX == Image.SizeX && DestSizeY == Image.SizeY && DestFormat == Image.Format && DestGammaSpace == Image.GetGammaSpace() && FilterIsNopWhenSameSize(Filter) )
2307   Завершает вызов без значения
2311 Если ( DestGammaSpace == EGammaSpace::Pow22 )
2313   Записывает в DestGammaSpace значение EGammaSpace::sRGB
2316 Объявляет — FImage Source;
2317 Вызывает Image.Swap(Source)
2318 Вызывает ResizeImageAllocDest(Source,Image,DestSizeX,DestSizeY,DestFormat,DestGammaSpace, Filter)
```

<a id="sym-1441305"></a>

## FImageCore::ResizeImageInPlace

Source/Runtime/ImageCore/Private/ImageCore.cpp, строка 2321 · function

```
void FImageCore::ResizeImageInPlace(FImage & Image,int32 DestSizeX,int32 DestSizeY,EResizeImageFilter Filter)
```

AST · строки 2321–2324

```
2323 Вызывает ResizeImageInPlace(Image,DestSizeX,DestSizeY,Image.Format,Image.GetGammaSpace(), Filter)
```

<a id="sym-1441306"></a>

## USharedImageConstRefBlueprintFns::IsValid

Source/Runtime/ImageCore/Private/ImageCoreBP.cpp, строка 7 · function

```
bool USharedImageConstRefBlueprintFns::IsValid(const FSharedImageConstRefBlueprint & InSharedImage)
```

AST · строки 7–10

```
9 Возвращает InSharedImage.Reference && InSharedImage.Reference->IsImageInfoValid()
```

<a id="sym-1441307"></a>

## USharedImageConstRefBlueprintFns::GetSize

Source/Runtime/ImageCore/Private/ImageCoreBP.cpp, строка 12 · function

```
FVector2f USharedImageConstRefBlueprintFns::GetSize(const FSharedImageConstRefBlueprint & InSharedImage)
```

AST · строки 12–20

```
14 Если (InSharedImage.Reference && InSharedImage.Reference->IsImageInfoValid())
17   Возвращает FVector2f((float)InSharedImage.Reference->GetWidth(), (float)InSharedImage.Reference->GetHeight())
19 Возвращает FVector2f(-1, -1)
```

<a id="sym-1441308"></a>

## USharedImageConstRefBlueprintFns::GetWidth

Source/Runtime/ImageCore/Private/ImageCoreBP.cpp, строка 22 · function

```
int USharedImageConstRefBlueprintFns::GetWidth(const FSharedImageConstRefBlueprint & InSharedImage)
```

AST · строки 22–30

```
24 Если (InSharedImage.Reference && InSharedImage.Reference->IsImageInfoValid())
27   Возвращает InSharedImage.Reference->GetWidth()
29 Возвращает -1
```

<a id="sym-1441309"></a>

## USharedImageConstRefBlueprintFns::GetHeight

Source/Runtime/ImageCore/Private/ImageCoreBP.cpp, строка 32 · function

```
int USharedImageConstRefBlueprintFns::GetHeight(const FSharedImageConstRefBlueprint & InSharedImage)
```

AST · строки 32–40

```
34 Если (InSharedImage.Reference && InSharedImage.Reference->IsImageInfoValid())
37   Возвращает InSharedImage.Reference->GetHeight()
39 Возвращает -1
```

<a id="sym-1441310"></a>

## USharedImageConstRefBlueprintFns::GetPixelLinearColor

Source/Runtime/ImageCore/Private/ImageCoreBP.cpp, строка 42 · function

```
FLinearColor USharedImageConstRefBlueprintFns::GetPixelLinearColor(const FSharedImageConstRefBlueprint & InSharedImage,int32 InX,int32 InY,bool & bOutValid,FLinearColor InFailureColor)
```

AST · строки 42–66

```
44 Объявляет — const FImage* Image = InSharedImage.Reference;
46 Записывает в bOutValid значение false
47 Если (Image == nullptr || Image->IsImageInfoValid() == false)
49   Возвращает InFailureColor
52 Если (InX < 0 || InY < 0 || InX >= Image->GetWidth() || InY >= Image->GetHeight())
55   Возвращает InFailureColor
59 Если (Image->Format >= ERawImageFormat::MAX)
61   Возвращает InFailureColor
64 Записывает в bOutValid значение true
65 Возвращает ERawImageFormat::GetOnePixelLinear(Image->GetPixelPointer(InX, InY), Image->Format, Image->GammaSpace)
```

<a id="sym-1441311"></a>

## USharedImageConstRefBlueprintFns::GetPixelValue

Source/Runtime/ImageCore/Private/ImageCoreBP.cpp, строка 68 · function

```
FVector4f USharedImageConstRefBlueprintFns::GetPixelValue(const FSharedImageConstRefBlueprint & InSharedImage,int32 InX,int32 InY,bool & bOutValid)
```

AST · строки 68–146

```
70 Объявляет — const FImage* Image = InSharedImage.Reference;
72 Записывает в bOutValid значение false
73 Если (Image == nullptr || Image->IsImageInfoValid() == false)
75   Возвращает FVector4f(0, 0, 0, 0)
78 Если (InX < 0 || InY < 0 || InX >= Image->GetWidth() || InY >= Image->GetHeight())
81   Возвращает FVector4f(0, 0, 0, 0)
84 Выбор ветви — switch (Image->Format)
86   Ветка ERawImageFormat::G8
88     Записывает в bOutValid значение true
89     Объявляет — uint8 G = *(const uint8*)Image->GetPixelPointer(InX, InY);
90     Возвращает FVector4f((float)G, (float)G, (float)G, 255.0f)
92   Ветка ERawImageFormat::BGRA8
94     Записывает в bOutValid значение true
95     Объявляет — FColor Result = *(const FColor*)Image->GetPixelPointer(InX, InY);
96     Возвращает FVector4f((float)Result.R, (float)Result.G, (float)Result.B, (float)Result.A)
98   Ветка ERawImageFormat::BGRE8
100     Записывает в bOutValid значение true
101     Объявляет — FColor Result = *(const FColor*)Image->GetPixelPointer(InX, InY);
102     Возвращает Result.FromRGBE()
104   Ветка ERawImageFormat::RGBA16
106     Записывает в bOutValid значение true
107     Объявляет — const uint16* Result = (const uint16*)Image->GetPixelPointer(InX, InY);
108     Возвращает FVector4f((float)Result[0], (float)Result[1], (float)Result[2], (float)Result[3])
110   Ветка ERawImageFormat::RGBA16F
112     Записывает в bOutValid значение true
113     Объявляет — const FFloat16* Result = (const FFloat16*)Image->GetPixelPointer(InX, InY);
114     Возвращает FVector4f(Result[0].GetFloat(), Result[1].GetFloat(), Result[2].GetFloat(), Result[3].GetFloat())
116   Ветка ERawImageFormat::RGBA32F
118     Записывает в bOutValid значение true
119     Объявляет — const float* Result = (const float*)Image->GetPixelPointer(InX, InY);
120     Возвращает FVector4f(Result[0], Result[1], Result[2], Result[3])
122   Ветка ERawImageFormat::G16
124     Записывает в bOutValid значение true
125     Объявляет — uint16 Result = *(const uint16*)Image->GetPixelPointer(InX, InY);
126     Возвращает FVector4f((float)Result, (float)Result, (float)Result, 1.0f)
128   Ветка ERawImageFormat::R16F
130     Записывает в bOutValid значение true
131     Объявляет — const FFloat16* Result = (const FFloat16*)Image->GetPixelPointer(InX, InY);
132     Объявляет — float ResultFloat = Result->GetFloat();
133     Возвращает FVector4f(ResultFloat, 0.0f, 0.0f, 1.0f)
135   Ветка ERawImageFormat::R32F
137     Записывает в bOutValid значение true
138     Объявляет — float Result = *(const float*)Image->GetPixelPointer(InX, InY);
139     Возвращает FVector4f(Result, 0.0f, 0.0f, 1.0f)
141   Ветка default
143     Возвращает FVector4f(0, 0, 0, 0)
```

<a id="sym-1441312"></a>

## ImageCoreDeltaComputeNumCuts

Source/Runtime/ImageCore/Private/ImageCoreDelta.cpp, строка 23 · function

```
int64 ImageCoreDeltaComputeNumCuts(int64 NumItems)
```

AST · строки 23–38

```
25 Если ( NumItems <= MinPixelsPerCut )
27   Возвращает 1
30 Объявляет — int64 NumCuts = (NumItems / MinPixelsPerCut);
32 Цикл с условием — while( NumCuts > MaxNumCuts )
34   Обновляет NumCuts операцией >>= с 1
37 Возвращает NumCuts
```

<a id="sym-1441313"></a>

## ImageCoreDeltaComputeNumCutsForRows

Source/Runtime/ImageCore/Private/ImageCoreDelta.cpp, строка 42 · function

```
int64 ImageCoreDeltaComputeNumCutsForRows(int64 & OutNumRowsPerCut,int64 SizeX,int64 SizeY)
```

AST · строки 42–58

```
44 Вызывает check( SizeX > 0 && SizeY > 0 )
46 Объявляет — int64 NumPixels = SizeX*SizeY;
47 Объявляет — int64 NumCuts1 = ImageCoreDeltaComputeNumCuts(NumPixels);
48 Объявляет — int64 NumRowsPerCut = (SizeY + NumCuts1-1) / NumCuts1;
51 Объявляет — int64 NumCuts = (SizeY + NumRowsPerCut-1) / NumRowsPerCut;
53 Вызывает check( NumRowsPerCut*NumCuts >= SizeY )
54 Вызывает check( NumRowsPerCut*(NumCuts-1) < SizeY )
56 Записывает в OutNumRowsPerCut значение NumRowsPerCut
57 Возвращает NumCuts
```

<a id="sym-1441314"></a>

## FImageCoreDelta::AddSplitStridedViewsForDelta

Source/Runtime/ImageCore/Private/ImageCoreDelta.cpp, строка 60 · function

```
void FImageCoreDelta::AddSplitStridedViewsForDelta(TArray64<FImageViewStrided> & OutViews,const FImageView & InView)
```

AST · строки 60–132

```
67 Цикл — for(int64 SliceIndex=0;SliceIndex<InView.NumSlices;SliceIndex++)
69   Объявляет — FImageView SliceView = InView.GetSlice(SliceIndex);
71   Если ( SliceView.GetNumPixels() <= MinPixelsForAnyCut )
73     Вызывает OutViews.Add( FImageViewStrided(SliceView) )
75   Иначе
77     Объявляет — int64 StrideBytes = SliceView.GetStrideBytes();
80     Если ( StrideBytes <= CutStrideBytes )
85       Объявляет — int64 NumRowsPerCut;
86       Объявляет — int64 NumCuts = ImageCoreDeltaComputeNumCutsForRows(NumRowsPerCut,SliceView.SizeX,SliceView.SizeY);
87       Цикл — for(int64 CutIndex=0;CutIndex<NumCuts;CutIndex++)
89         Объявляет — int64 StartY = CutIndex * NumRowsPerCut;
90         Объявляет — int64 CutSizeY = FMath::Min(NumRowsPerCut,SliceView.SizeY - StartY);
92         Вызывает OutViews.Add( FImageViewStrided(SliceView).GetPortion(0,SliceView.SizeX,StartY,CutSizeY) )
95     Иначе
99       Объявляет — int64 NumHorizontalParts = FMath::DivideAndRoundUp(StrideBytes,CutStrideBytes);
100       Объявляет — int64 HorizontalPartBytes = (StrideBytes + (NumHorizontalParts/2) ) / NumHorizontalParts;
101       Вызывает check( HorizontalPartBytes > 0 && HorizontalPartBytes <= CutStrideBytes )
105       Записывает в HorizontalPartBytes значение (HorizontalPartBytes + 63) & (~63)
106       Объявляет — int64 HorizontalPartPixels = HorizontalPartBytes / SliceView.GetBytesPerPixel();
109       Записывает в NumHorizontalParts значение FMath::DivideAndRoundUp<int32>(SliceView.SizeX,(int32)HorizontalPartPixels)
111       Цикл — for(int64 HorizontalIndex=0;HorizontalIndex<NumHorizontalParts;HorizontalIndex++)
113         Объявляет — int64 StartX = HorizontalIndex * HorizontalPartPixels;
114         Объявляет — int64 StripWidthX = FMath::Min(HorizontalPartPixels,SliceView.SizeX - StartX);
118         Объявляет — int64 NumRowsPerCut;
119         Объявляет — int64 NumCuts = ImageCoreDeltaComputeNumCutsForRows(NumRowsPerCut,StripWidthX,SliceView.SizeY);
121         Цикл — for(int64 CutIndex=0;CutIndex<NumCuts;CutIndex++)
123           Объявляет — int64 StartY = CutIndex * NumRowsPerCut;
124           Объявляет — int64 CutSizeY = FMath::Min(NumRowsPerCut,SliceView.SizeY - StartY);
126           Вызывает OutViews.Add( FImageViewStrided(SliceView).GetPortion(StartX,StripWidthX,StartY,CutSizeY) )
```

<a id="sym-1441315"></a>

## __anon6952a9440111::ImageCoreDeltaSub16bytes

Source/Runtime/ImageCore/Private/ImageCoreDelta.cpp, строка 164 · function

```
void __anon6952a9440111::ImageCoreDeltaSub16bytes(uint8 * Out,const uint8 * In1,const uint8 * In2)
```

AST · строки 164–176

```
166 Ветка препроцессора — #if PLATFORM_CPU_X86_FAMILY
167   Объявляет — __m128i V1 = _mm_loadu_si128((const __m128i*)In1);
168   Объявляет — __m128i V2 = _mm_loadu_si128((const __m128i*)In2);
169   Вызывает _mm_storeu_si128((__m128i*)Out, _mm_sub_epi8(V1,V2))
170   Ветка препроцессора — #else
171     Цикл — for(int i=0;i<16;i++)
173       Записывает в Out[i] значение In1[i] - In2[i]
```

<a id="sym-1441316"></a>

## __anon6952a9440111::ImageCoreDeltaAdd16bytes

Source/Runtime/ImageCore/Private/ImageCoreDelta.cpp, строка 179 · function

```
void __anon6952a9440111::ImageCoreDeltaAdd16bytes(uint8 * Out,const uint8 * In1,const uint8 * In2)
```

AST · строки 179–191

```
181 Ветка препроцессора — #if PLATFORM_CPU_X86_FAMILY
182   Объявляет — __m128i V1 = _mm_loadu_si128((const __m128i*)In1);
183   Объявляет — __m128i V2 = _mm_loadu_si128((const __m128i*)In2);
184   Вызывает _mm_storeu_si128((__m128i*)Out, _mm_add_epi8(V1,V2))
185   Ветка препроцессора — #else
186     Цикл — for(int i=0;i<16;i++)
188       Записывает в Out[i] значение In1[i] + In2[i]
```

<a id="sym-1441317"></a>

## __anon6952a9440111::ImageCoreDeltaSub16bytes

Source/Runtime/ImageCore/Private/ImageCoreDelta.cpp, строка 194 · function

```
void __anon6952a9440111::ImageCoreDeltaSub16bytes(uint16 * Out,const uint16 * In1,const uint16 * In2)
```

AST с фрагментами · строки 194–212

```
196 Ветка препроцессора — #if PLATFORM_CPU_X86_FAMILY
197   Объявляет — __m128i V1 = _mm_loadu_si128((const __m128i*)In1);
198   Объявляет — __m128i V2 = _mm_loadu_si128((const __m128i*)In2);
199   Фрагмент с неоднозначным синтаксисом — _mm_storeu_si128((__m128i*)Out,
200   Ветка препроцессора — #if UEDELTA_DO_BIAS
201     Вызывает _mm_add_epi16(_mm_sub_epi16(V1,V2), c_bias_16)
202     Ветка препроцессора — #else
203       Вызывает _mm_sub_epi16(V1,V2)
206       Операция — #else
207       Цикл — for(int i=0;i<8;i++)
209         Записывает в Out[i] значение In1[i] - In2[i] + Bias<uint16>::Value
```

<a id="sym-1441318"></a>

## __anon6952a9440111::ImageCoreDeltaAdd16bytes

Source/Runtime/ImageCore/Private/ImageCoreDelta.cpp, строка 215 · function

```
void __anon6952a9440111::ImageCoreDeltaAdd16bytes(uint16 * Out,const uint16 * In1,const uint16 * In2)
```

AST с фрагментами · строки 215–233

```
217 Ветка препроцессора — #if PLATFORM_CPU_X86_FAMILY
218   Объявляет — __m128i V1 = _mm_loadu_si128((const __m128i*)In1);
219   Объявляет — __m128i V2 = _mm_loadu_si128((const __m128i*)In2);
220   Фрагмент с неоднозначным синтаксисом — _mm_storeu_si128((__m128i*)Out,
221   Ветка препроцессора — #if UEDELTA_DO_BIAS
222     Вызывает _mm_sub_epi16(_mm_add_epi16(V1,V2), c_bias_16)
223     Ветка препроцессора — #else
224       Вызывает _mm_add_epi16(V1,V2)
227       Операция — #else
228       Цикл — for(int i=0;i<8;i++)
230         Записывает в Out[i] значение In1[i] + In2[i] - Bias<uint16>::Value
```

<a id="sym-1441319"></a>

## __anon6952a9440111::ImageCoreDeltaSub16bytes

Source/Runtime/ImageCore/Private/ImageCoreDelta.cpp, строка 236 · function

```
void __anon6952a9440111::ImageCoreDeltaSub16bytes(uint32 * Out,const uint32 * In1,const uint32 * In2)
```

AST с фрагментами · строки 236–254

```
238 Ветка препроцессора — #if PLATFORM_CPU_X86_FAMILY
239   Объявляет — __m128i V1 = _mm_loadu_si128((const __m128i*)In1);
240   Объявляет — __m128i V2 = _mm_loadu_si128((const __m128i*)In2);
241   Фрагмент с неоднозначным синтаксисом — _mm_storeu_si128((__m128i*)Out,
242   Ветка препроцессора — #if UEDELTA_DO_BIAS
243     Вызывает _mm_add_epi32(_mm_sub_epi32(V1,V2), c_bias_32)
244     Ветка препроцессора — #else
245       Вызывает _mm_sub_epi32(V1,V2)
248       Операция — #else
249       Цикл — for(int i=0;i<4;i++)
251         Записывает в Out[i] значение In1[i] - In2[i] + Bias<uint32>::Value
```

<a id="sym-1441320"></a>

## __anon6952a9440111::ImageCoreDeltaAdd16bytes

Source/Runtime/ImageCore/Private/ImageCoreDelta.cpp, строка 257 · function

```
void __anon6952a9440111::ImageCoreDeltaAdd16bytes(uint32 * Out,const uint32 * In1,const uint32 * In2)
```

AST с фрагментами · строки 257–275

```
259 Ветка препроцессора — #if PLATFORM_CPU_X86_FAMILY
260   Объявляет — __m128i V1 = _mm_loadu_si128((const __m128i*)In1);
261   Объявляет — __m128i V2 = _mm_loadu_si128((const __m128i*)In2);
262   Фрагмент с неоднозначным синтаксисом — _mm_storeu_si128((__m128i*)Out,
263   Ветка препроцессора — #if UEDELTA_DO_BIAS
264     Вызывает _mm_sub_epi32(_mm_add_epi32(V1,V2), c_bias_32)
265     Ветка препроцессора — #else
266       Вызывает _mm_add_epi32(V1,V2)
269       Операция — #else
270       Цикл — for(int i=0;i<4;i++)
272         Записывает в Out[i] значение In1[i] + In2[i] - Bias<uint32>::Value
```

<a id="sym-1441321"></a>

## __anon6952a9440111::DeltaT

Source/Runtime/ImageCore/Private/ImageCoreDelta.cpp, строка 284 · function

```
void __anon6952a9440111::DeltaT(const FImageViewStrided & InImage,uint8 * OutData,const int64 NumX,const bool bForward)
```

AST · строки 284–346

```
286 Объявляет — constexpr int64 c_type_bytes = sizeof(t_type);
287 Объявляет — constexpr int64 c_num_per_16bytes = 16/c_type_bytes;
290 Объявляет — int64 NumX16 = NumX & (~(c_num_per_16bytes-1));
291 Объявляет — int64 TailBytes = (NumX - NumX16) * c_type_bytes;
292 Вызывает check( TailBytes >= 0 && TailBytes < 16 )
294 Объявляет — t_type TailIn1[c_num_per_16bytes] = { 0 };
295 Объявляет — t_type TailIn2[c_num_per_16bytes] = { 0 };
296 Объявляет — t_type TailOut[c_num_per_16bytes] = { 0 };
298 Если ( bForward )
301   Цикл — for(int64 Y=1;Y<InImage.SizeY;Y++)
303     Объявляет — const uint8 * InPtr8 = InImage.GetRowPointer(Y);
304     Объявляет — const t_type * InPtr = (const t_type *)InPtr8;
305     Объявляет — t_type * OutPtr = (t_type *)( OutData + (InPtr8 - (const uint8 *)InImage.RawData) );
306     Объявляет — const t_type * InPtrUp = (const t_type *)( InPtr8 - InImage.StrideBytes );
308     Цикл — for(int64 X=0;X<NumX16;X+=c_num_per_16bytes)
310       Вызывает ImageCoreDeltaSub16bytes(OutPtr+X,InPtr+X,InPtrUp+X)
313     Если ( TailBytes )
315       Вызывает memcpy(TailIn1,InPtr+NumX16,TailBytes)
316       Вызывает memcpy(TailIn2,InPtrUp+NumX16,TailBytes)
317       Вызывает ImageCoreDeltaSub16bytes(TailOut,TailIn1,TailIn2)
318       Вызывает memcpy(OutPtr+NumX16,TailOut,TailBytes)
322 Иначе
325   Цикл — for(int64 Y=1;Y<InImage.SizeY;Y++)
327     Объявляет — const uint8 * InPtr8 = InImage.GetRowPointer(Y);
328     Объявляет — const t_type * InPtr = (const t_type *)InPtr8;
329     Объявляет — t_type * OutPtr = (t_type *)( OutData + (InPtr8 - (const uint8 *)InImage.RawData) );
330     Объявляет — const t_type * OutPtrUp = (const t_type *)( (uint8 *)OutPtr - InImage.StrideBytes );
332     Цикл — for(int64 X=0;X<NumX16;X+=c_num_per_16bytes)
334       Вызывает ImageCoreDeltaAdd16bytes(OutPtr+X,InPtr+X,OutPtrUp+X)
337     Если ( TailBytes )
339       Вызывает memcpy(TailIn1,InPtr+NumX16,TailBytes)
340       Вызывает memcpy(TailIn2,OutPtrUp+NumX16,TailBytes)
341       Вызывает ImageCoreDeltaAdd16bytes(TailOut,TailIn1,TailIn2)
342       Вызывает memcpy(OutPtr+NumX16,TailOut,TailBytes)
```

<a id="sym-1441322"></a>

## __anon6952a9440111::DeltaImage8

Source/Runtime/ImageCore/Private/ImageCoreDelta.cpp, строка 349 · function

```
void __anon6952a9440111::DeltaImage8(const FImageViewStrided & InImage,uint8 * OutData,int64 NumX,bool bForward)
```

AST · строки 349–352

```
351 Вызывает DeltaT<uint8>(InImage,OutData,NumX,bForward)
```

<a id="sym-1441323"></a>

## __anon6952a9440111::DeltaImage16

Source/Runtime/ImageCore/Private/ImageCoreDelta.cpp, строка 354 · function

```
void __anon6952a9440111::DeltaImage16(const FImageViewStrided & InImage,uint8 * OutData,int64 NumX,bool bForward)
```

AST · строки 354–357

```
356 Вызывает DeltaT<uint16>(InImage,OutData,NumX,bForward)
```

<a id="sym-1441324"></a>

## __anon6952a9440111::DeltaImage32

Source/Runtime/ImageCore/Private/ImageCoreDelta.cpp, строка 359 · function

```
void __anon6952a9440111::DeltaImage32(const FImageViewStrided & InImage,uint8 * OutData,int64 NumX,bool bForward)
```

AST · строки 359–362

```
361 Вызывает DeltaT<uint32>(InImage,OutData,NumX,bForward)
```

<a id="sym-1441325"></a>

## FImageCoreDelta::DoTransform

Source/Runtime/ImageCore/Private/ImageCoreDelta.cpp, строка 366 · function

```
void FImageCoreDelta::DoTransform(const FImageViewStrided & InImage,uint8 * OutData,bool bForward)
```

AST · строки 366–428

```
369 Вызывает check( InImage.NumSlices == 1 )
370 Вызывает check( InImage.SizeX > 0 && InImage.SizeY > 0 )
372 Объявляет — int64 NumX = InImage.SizeX;
373 Объявляет — int64 WidthBytes = NumX * InImage.GetBytesPerPixel();
375 Вызывает check( InImage.StrideBytes >= WidthBytes )
377 Если ( CVarTextureUEDeltaDebugColor.GetValueOnAnyThread() )
381   Если ( InImage.Format == ERawImageFormat::BGRA8 )
383     Объявляет — FColor DebugColor = FColor::MakeRandomColor();
385     Цикл — for(int64 Y=0;Y<InImage.SizeY;Y++)
387       Объявляет — const uint8 * InPtr = InImage.GetRowPointer(Y);
388       Объявляет — uint8 * OutPtr = OutData + (InPtr - (const uint8 *)InImage.RawData);
390       Цикл — for(int64 X=0;X<NumX;X++)
390         Записывает в ((FColor *)OutPtr)[X] значение DebugColor
393     Завершает вызов без значения
399 Вызывает memcpy(OutData,InImage.RawData,WidthBytes)
401 Выбор ветви — switch(InImage.Format)
403   Ветка ERawImageFormat::G8
404     Вызывает DeltaImage8(InImage,OutData,NumX,bForward)
405     Выходит из ближайшего цикла или switch — break;
406   Ветка ERawImageFormat::BGRA8
407   Ветка ERawImageFormat::BGRE8
408     Вызывает DeltaImage8(InImage,OutData,NumX*4,bForward)
409     Выходит из ближайшего цикла или switch — break;
410   Ветка ERawImageFormat::RGBA16
411   Ветка ERawImageFormat::RGBA16F
412     Вызывает DeltaImage16(InImage,OutData,NumX*4,bForward)
413     Выходит из ближайшего цикла или switch — break;
414   Ветка ERawImageFormat::RGBA32F
415     Вызывает DeltaImage32(InImage,OutData,NumX*4,bForward)
416     Выходит из ближайшего цикла или switch — break;
417   Ветка ERawImageFormat::G16
418   Ветка ERawImageFormat::R16F
419     Вызывает DeltaImage16(InImage,OutData,NumX,bForward)
420     Выходит из ближайшего цикла или switch — break;
421   Ветка ERawImageFormat::R32F
422     Вызывает DeltaImage32(InImage,OutData,NumX,bForward)
423     Выходит из ближайшего цикла или switch — break;
424   Ветка default
425     Вызывает checkNoEntry()
426     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1441326"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/ImageCore/Private/ImageCoreUtils.cpp, строка 5 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogImageCoreUtils,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1441327"></a>

## FImageCoreUtils::IsImageImportPossible

Source/Runtime/ImageCore/Private/ImageCoreUtils.cpp, строка 7 · function

```
bool FImageCoreUtils::IsImageImportPossible(int64 Width,int64 Height)
```

AST · строки 7–33

```
9 Если ( Width <= 0 || Height <= 0 )
11   Возвращает false
15 Если ( Width > INT32_MAX || Height > INT32_MAX )
17   Возвращает false
20 Объявляет — int64 PixelCount = Width * Height;
25 Если ( PixelCount > UINT32_MAX )
27   Возвращает false
32 Возвращает true
```

<a id="sym-1441328"></a>

## FImageCoreUtils::GetMipCountFromDimensions

Source/Runtime/ImageCore/Private/ImageCoreUtils.cpp, строка 35 · function

```
int32 FImageCoreUtils::GetMipCountFromDimensions(int32 InSizeX,int32 InSizeY,int32 InVolumeZ,bool bInIsVolume)
```

AST · строки 35–39

```
37 Объявляет — uint32 MaxMipDimension = FMath::Max3(InSizeX, InSizeY, bInIsVolume ? InVolumeZ : 1);
38 Возвращает 1 + FMath::FloorLog2(MaxMipDimension)
```

<a id="sym-1441329"></a>

## FImageCoreUtils::GetPixelFormatForRawImageFormat

Source/Runtime/ImageCore/Private/ImageCoreUtils.cpp, строка 42 · function

```
EPixelFormat FImageCoreUtils::GetPixelFormatForRawImageFormat(ERawImageFormat::Type InFormat,ERawImageFormat::Type * pOutEquivalentFormat)
```

Границы Ctags · строки 42–84

```
45 Объявляет — ERawImageFormat::Type OutEquivalentFormatDummy;
46 Если ( pOutEquivalentFormat == nullptr )
48   Записывает в pOutEquivalentFormat значение &OutEquivalentFormatDummy
52 Записывает в *pOutEquivalentFormat значение InFormat
57 Выбор ветви — switch(InFormat)
59   Ветка ERawImageFormat::G8
60     Возвращает PF_G8
61   Ветка ERawImageFormat::BGRA8
62     Возвращает PF_B8G8R8A8
63   Ветка ERawImageFormat::BGRE8
64     Записывает в *pOutEquivalentFormat значение ERawImageFormat::RGBA16F
65     Возвращает PF_FloatRGBA
66   Ветка ERawImageFormat::RGBA16
67     Возвращает PF_R16G16B16A16_UNORM
68   Ветка ERawImageFormat::G16
69     Возвращает PF_G16
70   Ветка ERawImageFormat::RGBA16F
71     Возвращает PF_FloatRGBA
72   Ветка ERawImageFormat::RGBA32F
73     Записывает в *pOutEquivalentFormat значение ERawImageFormat::RGBA16F
74     Возвращает PF_FloatRGBA
75   Ветка ERawImageFormat::R16F
76     Возвращает PF_R16F
77   Ветка ERawImageFormat::R32F
78     Возвращает PF_R32_FLOAT
80   Ветка default
81     Вызывает check(0)
82     Возвращает PF_Unknown
```

<a id="sym-1441330"></a>

## FImageCoreUtils::ConvertToRawImageFormat

Source/Runtime/ImageCore/Private/ImageCoreUtils.cpp, строка 87 · function

```
ERawImageFormat::Type FImageCoreUtils::ConvertToRawImageFormat(ETextureSourceFormat Format)
```

Границы Ctags · строки 87–113

```
89 Выбор ветви — switch(Format)
91   Ветка TSF_G8
91     Возвращает ERawImageFormat::G8
92   Ветка TSF_BGRA8
92     Возвращает ERawImageFormat::BGRA8
93   Ветка TSF_BGRE8
93     Возвращает ERawImageFormat::BGRE8
94   Ветка TSF_RGBA16
94     Возвращает ERawImageFormat::RGBA16
95   Ветка TSF_RGBA16F
95     Возвращает ERawImageFormat::RGBA16F
97   Ветка TSF_G16
97     Возвращает ERawImageFormat::G16
98   Ветка TSF_RGBA32F
98     Возвращает ERawImageFormat::RGBA32F
99   Ветка TSF_R16F
99     Возвращает ERawImageFormat::R16F
100   Ветка TSF_R32F
100     Возвращает ERawImageFormat::R32F
103   Ветка TSF_RGBA8_DEPRECATED
104   Ветка TSF_RGBE8_DEPRECATED
105     Вызывает UE_LOGF(LogImageCoreUtils, Warning,"Deprecated format in ConvertToRawImageFormat not supported.")
106     Возвращает ERawImageFormat::Invalid
108   Ветка default
109   Ветка TSF_Invalid
110     Вызывает check(0)
111     Возвращает ERawImageFormat::Invalid
```

<a id="sym-1441331"></a>

## FImageCoreUtils::ConvertToTextureSourceFormat

Source/Runtime/ImageCore/Private/ImageCoreUtils.cpp, строка 115 · function

```
ETextureSourceFormat FImageCoreUtils::ConvertToTextureSourceFormat(ERawImageFormat::Type Format)
```

Границы Ctags · строки 115–133

```
117 Выбор ветви — switch(Format)
119   Ветка ERawImageFormat::G8
119     Возвращает TSF_G8
120   Ветка ERawImageFormat::BGRA8
120     Возвращает TSF_BGRA8
121   Ветка ERawImageFormat::BGRE8
121     Возвращает TSF_BGRE8
122   Ветка ERawImageFormat::RGBA16
122     Возвращает TSF_RGBA16
123   Ветка ERawImageFormat::RGBA16F
123     Возвращает TSF_RGBA16F
124   Ветка ERawImageFormat::RGBA32F
124     Возвращает TSF_RGBA32F
125   Ветка ERawImageFormat::G16
125     Возвращает TSF_G16
126   Ветка ERawImageFormat::R16F
126     Возвращает TSF_R16F
127   Ветка ERawImageFormat::R32F
127     Возвращает TSF_R32F
129   Ветка default
130     Вызывает check(0)
131     Возвращает TSF_Invalid
```

<a id="sym-1441332"></a>

## FImageCoreUtils::ConvertToUncompressedTextureFormatName

Source/Runtime/ImageCore/Private/ImageCoreUtils.cpp, строка 136 · function

```
FName FImageCoreUtils::ConvertToUncompressedTextureFormatName(ERawImageFormat::Type Format)
```

AST · строки 136–167

```
139 Операция — #define ENUM_SUPPORTED_FORMATS(op) \ op(BGRA8) \ op(G8) \ op(G16) \ op(RGBA16F) \ op(RGBA32F) \ op(R16F) \ op(R32F)
147 Операция — #define DECL_FORMAT_NAME(FormatName) static FName TextureFormatName##FormatName = FName(TEXT(#FormatName));
148 Вызывает ENUM_SUPPORTED_FORMATS(DECL_FORMAT_NAME)
149 Операция — #undef DECL_FORMAT_NAME
151 Выбор ветви — switch(Format)
153   Ветка ERawImageFormat::G8
153     Возвращает TextureFormatNameG8
154   Ветка ERawImageFormat::BGRA8
154     Возвращает TextureFormatNameBGRA8
155   Ветка ERawImageFormat::BGRE8
155     Возвращает TextureFormatNameRGBA16F
156   Ветка ERawImageFormat::RGBA16
156     Возвращает TextureFormatNameBGRA8
157   Ветка ERawImageFormat::RGBA16F
157     Возвращает TextureFormatNameRGBA16F
158   Ветка ERawImageFormat::RGBA32F
158     Возвращает TextureFormatNameRGBA32F
159   Ветка ERawImageFormat::G16
159     Возвращает TextureFormatNameG16
160   Ветка ERawImageFormat::R16F
160     Возвращает TextureFormatNameR16F
161   Ветка ERawImageFormat::R32F
161     Возвращает TextureFormatNameR32F
163   Ветка default
164     Вызывает check(0)
165     Возвращает FName()
```

<a id="sym-1441333"></a>

## FImageCoreUtils::GetCommonSourceFormat

Source/Runtime/ImageCore/Private/ImageCoreUtils.cpp, строка 169 · function

```
ETextureSourceFormat FImageCoreUtils::GetCommonSourceFormat(ETextureSourceFormat Format1,ETextureSourceFormat Format2)
```

Границы Ctags · строки 169–202

```
171 Если (Format1 == Format2)
173   Возвращает Format1
185 Выбор ветви — switch (Format1)
187   Ветка TSF_G8
188     Возвращает !UE::TextureDefines::IsHDR(Format2) ? Format2 : TSF_RGBA32F
189   Ветка TSF_G16
190   Ветка TSF_BGRA8
191     Возвращает Format2 == TSF_G8 ? Format1 : !UE::TextureDefines::IsHDR(Format2) ? TSF_RGBA16 : TSF_RGBA32F
192   Ветка TSF_RGBA16
193     Возвращает !UE::TextureDefines::IsHDR(Format2) ? Format1 : TSF_RGBA32F
194   Ветка TSF_R16F
195     Возвращает Format2 == TSF_R32F || Format2 == TSF_RGBA16F ? Format2 : TSF_RGBA32F
196   Ветка TSF_R32F
197   Ветка TSF_RGBA16F
198     Возвращает Format2 == TSF_R16F ? Format1 : TSF_RGBA32F
199   Ветка default
200     Возвращает TSF_RGBA32F
```

<a id="sym-1441334"></a>

## FImageCoreUtils::GetRawImageFormatForPixelFormat

Source/Runtime/ImageCore/Private/ImageCoreUtils.cpp, строка 204 · function

```
ERawImageFormat::Type FImageCoreUtils::GetRawImageFormatForPixelFormat(EPixelFormat PF)
```

Границы Ctags · строки 204–324

```
206 Выбор ветви — switch(PF)
208   Ветка PF_Unknown
209   Ветка PF_DepthStencil
210   Ветка PF_ShadowDepth
211   Ветка PF_D24
212     Возвращает ERawImageFormat::Invalid
214   Ветка PF_A32B32G32R32F
215   Ветка PF_G32R32F
216   Ветка PF_R32G32B32A32_UINT
217   Ветка PF_R32G32B32_UINT
218   Ветка PF_R32G32B32_SINT
219   Ветка PF_R32G32B32F
220   Ветка PF_R32G32_UINT
221     Возвращает ERawImageFormat::RGBA32F
223   Ветка PF_B8G8R8A8
224   Ветка PF_R5G6B5_UNORM
225   Ветка PF_R8G8B8A8
226   Ветка PF_A8R8G8B8
227   Ветка PF_R8G8
228   Ветка PF_XGXR8
229   Ветка PF_R8G8B8A8_UINT
230   Ветка PF_R8G8B8A8_SNORM
231   Ветка PF_B5G5R5A1_UNORM
232   Ветка PF_G16R16_SNORM
233   Ветка PF_R8G8_UINT
234     Возвращает ERawImageFormat::BGRA8
236   Ветка PF_G8
237   Ветка PF_L8
238   Ветка PF_R8_UINT
239   Ветка PF_R8
240     Возвращает ERawImageFormat::G8
242   Ветка PF_G16
243     Возвращает ERawImageFormat::G16
245   Ветка PF_FloatRGB
246   Ветка PF_FloatRGBA
247   Ветка PF_G16R16F
248   Ветка PF_G16R16F_FILTER
249   Ветка PF_FloatR11G11B10
250   Ветка PF_R9G9B9EXP5
251     Возвращает ERawImageFormat::RGBA16F
253   Ветка PF_R16F
254   Ветка PF_R16F_FILTER
255     Возвращает ERawImageFormat::R16F
257   Ветка PF_R32_FLOAT
258   Ветка PF_R32_UINT
259   Ветка PF_R32_SINT
260   Ветка PF_R8_SINT
261   Ветка PF_R64_UINT
262     Возвращает ERawImageFormat::R32F
264   Ветка PF_G16R16
265   Ветка PF_A2B10G10R10
266   Ветка PF_A16B16G16R16
267   Ветка PF_R16_UINT
268   Ветка PF_R16_SINT
269   Ветка PF_R16G16B16A16_UINT
270   Ветка PF_R16G16B16A16_SINT
271   Ветка PF_R16G16_UINT
272   Ветка PF_R16G16B16A16_UNORM
273   Ветка PF_R16G16B16A16_SNORM
274     Возвращает ERawImageFormat::RGBA16
276   Ветка PF_DXT1
277   Ветка PF_DXT3
278   Ветка PF_DXT5
279   Ветка PF_UYVY
280   Ветка PF_BC5
281   Ветка PF_V8U8
282   Ветка PF_A1
283   Ветка PF_A8
284   Ветка PF_PVRTC2
285   Ветка PF_PVRTC4
286   Ветка PF_BC4
287   Ветка PF_ATC_RGB
288   Ветка PF_ATC_RGBA_E
289   Ветка PF_ATC_RGBA_I
290   Ветка PF_X24_G8
291   Ветка PF_ETC1
292   Ветка PF_ETC2_RGB
293   Ветка PF_ETC2_RGBA
294   Ветка PF_ASTC_4x4
295   Ветка PF_ASTC_6x6
296   Ветка PF_ASTC_8x8
297   Ветка PF_ASTC_10x10
298   Ветка PF_ASTC_12x12
299   Ветка PF_BC6H
300   Ветка PF_BC7
301   Ветка PF_PLATFORM_HDR_0
302   Ветка PF_PLATFORM_HDR_1
303   Ветка PF_PLATFORM_HDR_2
304   Ветка PF_NV12
305   Ветка PF_ETC2_R11_EAC
306   Ветка PF_ETC2_RG11_EAC
307   Ветка PF_ASTC_4x4_HDR
308   Ветка PF_ASTC_6x6_HDR
309   Ветка PF_ASTC_8x8_HDR
310   Ветка PF_ASTC_10x10_HDR
311   Ветка PF_ASTC_12x12_HDR
312   Ветка PF_P010
313   Ветка PF_ASTC_4x4_NORM_RG
314   Ветка PF_ASTC_6x6_NORM_RG
315   Ветка PF_ASTC_8x8_NORM_RG
316   Ветка PF_ASTC_10x10_NORM_RG
317   Ветка PF_ASTC_12x12_NORM_RG
318     Возвращает ERawImageFormat::Invalid
320   Ветка default
321     Вызывает check(0)
322     Возвращает ERawImageFormat::Invalid
```

<a id="sym-1441335"></a>

## FImageCore::ImageParallelForComputeNumJobs

Source/Runtime/ImageCore/Private/ImageParallelFor.cpp, строка 18 · function

```
int32 FImageCore::ImageParallelForComputeNumJobs(const FImageView & Image,int64 * pRowsPerJob)
```

AST · строки 18–31

```
20 Объявляет — int64 SizeX = Image.SizeX;
21 Объявляет — int64 SizeY = ImageParallelForComputeNumRows(Image);
23 Объявляет — int32 RowsPerJob;
24 Объявляет — int32 NumJobs = ImageParallelForComputeNumJobsForRows(RowsPerJob,SizeX,SizeY);
26 Вызывает check( (int64)NumJobs * RowsPerJob >= SizeY )
27 Вызывает check( (int64)(NumJobs-1) * RowsPerJob < SizeY )
29 Записывает в *pRowsPerJob значение RowsPerJob
30 Возвращает NumJobs
```

<a id="sym-1441336"></a>

## FImageCore::ImageParallelForMakePart

Source/Runtime/ImageCore/Private/ImageParallelFor.cpp, строка 33 · function

```
int64 FImageCore::ImageParallelForMakePart(FImageView * Part,const FImageView & Image,int64 JobIndex,int64 RowsPerJob)
```

AST · строки 33–49

```
35 Объявляет — int64 SizeX = Image.SizeX;
36 Объявляет — int64 SizeY = ImageParallelForComputeNumRows(Image);
38 Объявляет — int64 StartY = JobIndex * RowsPerJob;
39 Вызывает check( StartY < SizeY )
41 Объявляет — int64 EndY = FMath::Min(StartY + RowsPerJob,SizeY);
43 Записывает в *Part значение Image
44 Записывает в Part->SizeY значение EndY - StartY
45 Записывает в Part->NumSlices значение 1
46 Записывает в Part->RawData значение (uint8 *)Image.RawData + Image.GetBytesPerPixel() * SizeX * StartY
48 Возвращает StartY
```

<a id="sym-1441337"></a>

## __anon2d688b650111::FLinearColorCmp::operator () 

Source/Runtime/ImageCore/Private/ImageParallelFor.cpp, строка 56 · function

```
bool __anon2d688b650111::FLinearColorCmp::operator () (const FLinearColor & lhs,const FLinearColor & rhs) const
```

AST · строки 56–63

```
58 Если ( lhs.R != rhs.R )
58   Возвращает lhs.R < rhs.R
59 Если ( lhs.G != rhs.G )
59   Возвращает lhs.G < rhs.G
60 Если ( lhs.B != rhs.B )
60   Возвращает lhs.B < rhs.B
61 Если ( lhs.A != rhs.A )
61   Возвращает lhs.A < rhs.A
62 Возвращает false
```

<a id="sym-1441338"></a>

## __anon2d688b650111::SumColors

Source/Runtime/ImageCore/Private/ImageParallelFor.cpp, строка 66 · function

```
FLinearColor __anon2d688b650111::SumColors(const TArrayView64<FLinearColor> & Colors)
```

AST · строки 66–78

```
68 Объявляет — VectorRegister4Float VecSum = VectorSetFloat1(0.f);
69 Перебор — for ( FLinearColor & Color : Colors )
71   Записывает в VecSum значение VectorAdd(VecSum, VectorLoad(&Color.Component(0)))
74 Объявляет — FLinearColor Sum;
75 Вызывает VectorStore(VecSum,&Sum.Component(0))
77 Возвращает Sum
```

<a id="sym-1441339"></a>

## FImageCore::ComputeImageLinearAverage

Source/Runtime/ImageCore/Private/ImageParallelFor.cpp, строка 82 · function

```
FLinearColor FImageCore::ComputeImageLinearAverage(const FImageView & Image)
```

AST · строки 82–118

```
84 Объявляет — TArray<FLinearColor> Accumulator_Rows;
85 Объявляет — int64 Accumulator_RowCount = ImageParallelForComputeNumRows(Image);
86 Вызывает Accumulator_Rows.SetNum(Accumulator_RowCount)
95 Вызывает ImageParallelProcessLinearPixels(TEXT("PF.ComputeImageLinearAverage"),Image, [&](TArrayView64<FLinearColor> & Colors,int64 Y) { // this is called once per row // so it is always the same grouping of colors regardless of thread count FLinearColor Sum = SumColors(Colors); // do not just += on accumulator here because that would be an order-dependent race that changes output // instead we store all the row sums to later accumulate in known order Accumulator_Rows[Y] = Sum; return ProcessLinearPixelsAction::ReadOnly; } )
112 Объявляет — FLinearColor Accumulator = SumColors(Accumulator_Rows);
114 Объявляет — int64 NumPixels = Image.GetNumPixels();
115 Обновляет Accumulator операцией *= с (1.f / NumPixels)
117 Возвращает Accumulator
```

<a id="sym-1441340"></a>

## FImageCore::ComputeImageLinearAverage::__anon2d688b650202

Source/Runtime/ImageCore/Private/ImageParallelFor.cpp, строка 97 · function

```
FImageCore::ComputeImageLinearAverage::__anon2d688b650202(TArrayView64<FLinearColor> & Colors,int64 Y)
```

Лямбда AST · строки 97–109

```
96 Захват лямбды — [&]
101 Объявляет — FLinearColor Sum = SumColors(Colors);
106 Записывает в Accumulator_Rows[Y] значение Sum
108 Возвращает ProcessLinearPixelsAction::ReadOnly
```

<a id="sym-1441341"></a>

## __anon2d688b650311::FMinMax::FMinMax

Source/Runtime/ImageCore/Private/ImageParallelFor.cpp, строка 128 · function

```
__anon2d688b650311::FMinMax::FMinMax()
```

AST · строки 128–128

```
128 Пустое тело функции.
```

<a id="sym-1441342"></a>

## __anon2d688b650311::FMinMax::FMinMax

Source/Runtime/ImageCore/Private/ImageParallelFor.cpp, строка 130 · function

```
__anon2d688b650311::FMinMax::FMinMax(VectorRegister4Float InMin,VectorRegister4Float InMax)
```

AST · строки 130–132

```
130 Инициализирует — : VMin(InMin), VMax(InMax)
131 Пустое тело функции.
```

<a id="sym-1441343"></a>

## __anon2d688b650311::MinMax

Source/Runtime/ImageCore/Private/ImageParallelFor.cpp, строка 135 · function

```
FMinMax __anon2d688b650311::MinMax(const FMinMax & A,const FMinMax & B)
```

AST · строки 135–140

```
137 Возвращает FMinMax( VectorMin(A.VMin,B.VMin), VectorMax(A.VMax,B.VMax) )
```

<a id="sym-1441344"></a>

## __anon2d688b650311::MinMaxColors

Source/Runtime/ImageCore/Private/ImageParallelFor.cpp, строка 142 · function

```
FMinMax __anon2d688b650311::MinMaxColors(const TArrayView64<FLinearColor> & Colors)
```

AST · строки 142–158

```
144 Вызывает check( Colors.Num() > 0 )
146 Объявляет — VectorRegister4Float VMin = VectorLoad(&Colors[0].Component(0));
147 Объявляет — VectorRegister4Float VMax = VMin;
149 Перебор — for ( const FLinearColor & Color : Colors )
151   Объявляет — VectorRegister4Float VCur = VectorLoad(&Color.Component(0));
153   Записывает в VMin значение VectorMin(VMin,VCur)
154   Записывает в VMax значение VectorMax(VMax,VCur)
157 Возвращает FMinMax(VMin,VMax)
```

<a id="sym-1441345"></a>

## ComputeChannelLinearMinMax_Generic

Source/Runtime/ImageCore/Private/ImageParallelFor.cpp, строка 163 · function

```
void ComputeChannelLinearMinMax_Generic(const FImageView & Image,FLinearColor & OutMin,FLinearColor & OutMax)
```

AST · строки 163–227

```
165 Вызывает check( Image.GetNumPixels() > 0 )
170 Если ( Image.GetNumPixels() <= 32 )
175   Объявляет — TArrayView64<FLinearColor> Colors;
176   Объявляет — FLinearColor StackColors[32];
178   Если ( Image.Format == ERawImageFormat::RGBA32F )
180     Записывает в Colors значение Image.AsRGBA32F()
182   Иначе
184     Объявляет — FImageView LinearView;
185     Записывает в LinearView значение Image
186     Записывает в LinearView.Format значение ERawImageFormat::RGBA32F
187     Записывает в LinearView.GammaSpace значение EGammaSpace::Linear
188     Записывает в LinearView.RawData значение (void *) &StackColors[0]
190     Вызывает FImageCore::CopyImage(Image,LinearView)
192     Записывает в Colors значение LinearView.AsRGBA32F()
195   Объявляет — FMinMax MM = MinMaxColors(Colors);
197   Вызывает VectorStore(MM.VMin,&OutMin.Component(0))
198   Вызывает VectorStore(MM.VMax,&OutMax.Component(0))
200 Иначе
202   Объявляет — TArray<FMinMax> MinMax_Rows;
203   Объявляет — int64 MinMax_RowCount = FImageCore::ImageParallelForComputeNumRows(Image);
204   Вызывает MinMax_Rows.SetNum(MinMax_RowCount)
206   Вызывает FImageCore::ImageParallelProcessLinearPixels(TEXT("PF.ComputeChannelLinearMinMax"),Image, [&](TArrayView64<FLinearColor> & Colors,int64 Y) { FMinMax Sum = MinMaxColors(Colors); MinMax_Rows[Y] = Sum; return FImageCore::ProcessLinearPixelsAction::ReadOnly; } )
218   Объявляет — FMinMax NetMinMax = MinMax_Rows[0];
219   Перебор — for (const FMinMax & MM_Row : TArrayView64<FMinMax>(MinMax_Rows) ) // TArray iterator is slow, must wrap in ArrayView
221     Записывает в NetMinMax значение MinMax(NetMinMax, MM_Row )
224   Вызывает VectorStore(NetMinMax.VMin,&OutMin.Component(0))
225   Вызывает VectorStore(NetMinMax.VMax,&OutMax.Component(0))
```

<a id="sym-1441346"></a>

## ComputeChannelLinearMinMax_Generic::__anon2d688b650402

Source/Runtime/ImageCore/Private/ImageParallelFor.cpp, строка 208 · function

```
ComputeChannelLinearMinMax_Generic::__anon2d688b650402(TArrayView64<FLinearColor> & Colors,int64 Y)
```

Лямбда AST · строки 208–214

```
207 Захват лямбды — [&]
209 Объявляет — FMinMax Sum = MinMaxColors(Colors);
211 Записывает в MinMax_Rows[Y] значение Sum
213 Возвращает FImageCore::ProcessLinearPixelsAction::ReadOnly
```

<a id="sym-1441347"></a>

## __anon2d688b650511::U8Min

Source/Runtime/ImageCore/Private/ImageParallelFor.cpp, строка 240 · function

```
SixteenBytes __anon2d688b650511::U8Min(const SixteenBytes & A,const SixteenBytes & B)
```

AST · строки 240–248

```
242 Объявляет — SixteenBytes X;
243 Цикл — for(int64 i=0;i<16;i++)
245   Записывает в X.Bytes[i] значение FMath::Min<uint8>(A.Bytes[i],B.Bytes[i])
247 Возвращает X
```

<a id="sym-1441348"></a>

## __anon2d688b650511::U8Max

Source/Runtime/ImageCore/Private/ImageParallelFor.cpp, строка 249 · function

```
SixteenBytes __anon2d688b650511::U8Max(const SixteenBytes & A,const SixteenBytes & B)
```

AST · строки 249–257

```
251 Объявляет — SixteenBytes X;
252 Цикл — for(int64 i=0;i<16;i++)
254   Записывает в X.Bytes[i] значение FMath::Max<uint8>(A.Bytes[i],B.Bytes[i])
256 Возвращает X
```

<a id="sym-1441349"></a>

## __anon2d688b650511::U16Min

Source/Runtime/ImageCore/Private/ImageParallelFor.cpp, строка 259 · function

```
SixteenBytes __anon2d688b650511::U16Min(const SixteenBytes & A,const SixteenBytes & B)
```

AST · строки 259–267

```
261 Объявляет — SixteenBytes X;
262 Цикл — for(int64 i=0;i<8;i++)
264   Записывает в X.Words[i] значение FMath::Min<uint16>(A.Words[i],B.Words[i])
266 Возвращает X
```

<a id="sym-1441350"></a>

## __anon2d688b650511::U16Max

Source/Runtime/ImageCore/Private/ImageParallelFor.cpp, строка 268 · function

```
SixteenBytes __anon2d688b650511::U16Max(const SixteenBytes & A,const SixteenBytes & B)
```

AST · строки 268–276

```
270 Объявляет — SixteenBytes X;
271 Цикл — for(int64 i=0;i<8;i++)
273   Записывает в X.Words[i] значение FMath::Max<uint16>(A.Words[i],B.Words[i])
275 Возвращает X
```

<a id="sym-1441351"></a>

## __anon2d688b650511::ComputeChannelLinearMinMax_Part_U8

Source/Runtime/ImageCore/Private/ImageParallelFor.cpp, строка 278 · function

```
void __anon2d688b650511::ComputeChannelLinearMinMax_Part_U8(const uint8 * PartStart,int64 Num16,SixteenBytes * OutMin,SixteenBytes * OutMax)
```

AST · строки 278–314

```
280 Вызывает check( Num16 > 0 )
282 Объявляет — const SixteenBytes * P16 = (const SixteenBytes *)PartStart;
284 Ветка препроцессора — #if PLATFORM_CPU_X86_FAMILY
286   Объявляет — __m128i VMin = _mm_loadu_si128((const __m128i*)P16);
287   Объявляет — __m128i VMax = VMin;
289   Цикл — for(int64 i=1;i<Num16;i++)
291     Объявляет — __m128i Cur = _mm_loadu_si128((const __m128i*)&P16[i]);
292     Записывает в VMin значение _mm_min_epu8(VMin,Cur)
293     Записывает в VMax значение _mm_max_epu8(VMax,Cur)
296   Вызывает _mm_storeu_si128((__m128i *)OutMin,VMin)
297   Вызывает _mm_storeu_si128((__m128i *)OutMax,VMax)
299   Ветка препроцессора — #else // fallback ; todo: ARM NEON ?
301     Объявляет — SixteenBytes VMin,VMax;
302     Записывает в VMin значение VMax = *P16
304     Цикл — for(int64 i=1;i<Num16;i++)
306       Записывает в VMin значение U8Min(VMin,P16[i])
307       Записывает в VMax значение U8Max(VMax,P16[i])
310     Записывает в *OutMin значение VMin
311     Записывает в *OutMax значение VMax
```

<a id="sym-1441352"></a>

## __anon2d688b650511::ComputeChannelLinearMinMax_Part_U16

Source/Runtime/ImageCore/Private/ImageParallelFor.cpp, строка 316 · function

```
void __anon2d688b650511::ComputeChannelLinearMinMax_Part_U16(const uint8 * PartStart,int64 Num16,SixteenBytes * OutMin,SixteenBytes * OutMax)
```

AST · строки 316–352

```
318 Вызывает check( Num16 > 0 )
320 Объявляет — const SixteenBytes * P16 = (const SixteenBytes *)PartStart;
322 Ветка препроцессора — #if PLATFORM_CPU_X86_FAMILY
324   Объявляет — __m128i VMin = _mm_loadu_si128((const __m128i*)P16);
325   Объявляет — __m128i VMax = VMin;
327   Цикл — for(int64 i=1;i<Num16;i++)
329     Объявляет — __m128i Cur = _mm_loadu_si128((const __m128i*)&P16[i]);
330     Записывает в VMin значение _mm_min_epu16(VMin,Cur)
331     Записывает в VMax значение _mm_max_epu16(VMax,Cur)
334   Вызывает _mm_storeu_si128((__m128i *)OutMin,VMin)
335   Вызывает _mm_storeu_si128((__m128i *)OutMax,VMax)
337   Ветка препроцессора — #else // fallback ; todo: ARM NEON ?
339     Объявляет — SixteenBytes VMin,VMax;
340     Записывает в VMin значение VMax = *P16
342     Цикл — for(int64 i=1;i<Num16;i++)
344       Записывает в VMin значение U16Min(VMin,P16[i])
345       Записывает в VMax значение U16Max(VMax,P16[i])
348     Записывает в *OutMin значение VMin
349     Записывает в *OutMax значение VMax
```

<a id="sym-1441353"></a>

## FImageCore::ComputeChannelLinearMinMax

Source/Runtime/ImageCore/Private/ImageParallelFor.cpp, строка 356 · function

```
void FImageCore::ComputeChannelLinearMinMax(const FImageView & Image,FLinearColor & OutMin,FLinearColor & OutMax)
```

AST · строки 356–534

```
358 Объявляет — int64 NumPixels = Image.GetNumPixels();
360 Если ( NumPixels == 0 )
362   Записывает в OutMin значение OutMax = FLinearColor(ForceInit)
363   Завершает вызов без значения
368 Объявляет — int64 PixelBytesPerChannel = 0;
370 Выбор ветви — switch(Image.Format)
372   Ветка ERawImageFormat::G8
373   Ветка ERawImageFormat::BGRA8
374     Записывает в PixelBytesPerChannel значение 1
375     Выходит из ближайшего цикла или switch — break;
376   Ветка ERawImageFormat::G16
377   Ветка ERawImageFormat::RGBA16
378     Записывает в PixelBytesPerChannel значение 2
379     Выходит из ближайшего цикла или switch — break;
380   Ветка ERawImageFormat::BGRE8
381   Ветка ERawImageFormat::RGBA16F
382   Ветка ERawImageFormat::RGBA32F
383   Ветка ERawImageFormat::R16F
384   Ветка ERawImageFormat::R32F
385     Выходит из ближайшего цикла или switch — break;
386   Ветка default
387     Вызывает checkf(false,TEXT("ComputeChannelLinearMinMax Invalid pixel format"))
389     Записывает в OutMin значение OutMax = FLinearColor(ForceInit)
390     Завершает вызов без значения
393 Если ( PixelBytesPerChannel == 0 || NumPixels < 16 )
396   Вызывает ComputeChannelLinearMinMax_Generic(Image,OutMin,OutMax)
397   Завершает вызов без значения
423 Объявляет — int64 BytesPerPixel = Image.GetBytesPerPixel();
424 Объявляет — int64 PixelsPer16 = 16 / (uint32)BytesPerPixel;
427 Вызывает check( (PixelsPer16 * BytesPerPixel) == 16 )
429 Объявляет — int64 ImageSizeBytes = Image.GetImageSizeBytes();
430 Вызывает check( (BytesPerPixel * NumPixels) == ImageSizeBytes )
436 Объявляет — int64 ImageSizeBytes16 = ImageSizeBytes & (~(int64)0xF);
437 Объявляет — bool Non16Tail = (ImageSizeBytes != ImageSizeBytes16);
439 Объявляет — int64 NumPixelsPerJob = 0;
440 Объявляет — int32 NumJobs = ImageParallelForComputeNumJobsForPixels(NumPixelsPerJob,NumPixels);
441 Объявляет — int64 BytesPerJob = NumPixelsPerJob * BytesPerPixel;
444 Записывает в BytesPerJob значение (BytesPerJob + 0xF) & (~(int64)0xF)
447 Объявляет — int64 NumSixteens = NumJobs + ( Non16Tail ? 1 : 0 );
448 Объявляет — TArray64<SixteenBytes> MinMaxes;
449 Вызывает MinMaxes.SetNumUninitialized( NumSixteens*2 )
450 Объявляет — SixteenBytes * VMins = &MinMaxes[0];
451 Объявляет — SixteenBytes * VMaxs = &MinMaxes[NumSixteens];
453 Объявляет — uint8 * ImageBytes = (uint8 *) Image.RawData;
455 Вызывает ParallelFor(TEXT("PF.ComputeChannelLinearMinMax"), NumJobs, 1, [&](int64 JobIndex) { int64 JobStartBytes = JobIndex * BytesPerJob; int64 JobNumBytes = FMath::Min( BytesPerJob, (ImageSizeBytes16 - JobStartBytes) ); check( JobNumBytes > 0 ); check( (JobStartBytes & 0xF) == 0 ); check( (JobNumBytes & 0xF) == 0 ); const uint8 * PartStart = ImageBytes + JobStartBytes; int64 JobNum16 = JobNumBytes>>4; check( PixelBytesPerChannel == 1 || PixelBytesPerChannel == 2 ); if ( PixelBytesPerChannel == 1 ) { ComputeChannelLinearMinMax_Part_U8(PartStart,JobNum16,VMins+JobIndex,VMaxs+JobIndex); } else { ComputeChannelLinearMinMax_Part_U16(PartStart,JobNum16,VMins+JobIndex,VMaxs+JobIndex); } }, EParallelForFlags::Unbalanced)
480 Если ( Non16Tail )
484   Вызывает check( NumSixteens == NumJobs + 1 )
486   Объявляет — uint8 * Tail16 = ImageBytes + ImageSizeBytes16;
487   Объявляет — int64 TailSize = ImageSizeBytes - ImageSizeBytes16;
488   Вызывает check( TailSize > 0 && TailSize < 16 )
490   Объявляет — SixteenBytes Tail;
491   Вызывает memcpy(Tail.Bytes,Tail16,TailSize)
493   Объявляет — uint8 * TailPtr = Tail.Bytes + TailSize;
494   Объявляет — uint8 * TailEnd = Tail.Bytes + 16;
495   Цикл с условием — while( TailPtr < TailEnd )
497     Вызывает memcpy(TailPtr,Tail.Bytes,BytesPerPixel)
498     Обновляет TailPtr операцией += с BytesPerPixel
500   Вызывает check( TailPtr == TailEnd )
502   Записывает в VMins[NumJobs] значение Tail
503   Записывает в VMaxs[NumJobs] значение Tail
510 Объявляет — SixteenBytes Accum[2];
512 Если ( PixelBytesPerChannel == 1 )
514   Вызывает ComputeChannelLinearMinMax_Part_U8(MinMaxes[0].Bytes,NumSixteens*2,&Accum[0],&Accum[1])
516 Иначе
518   Вызывает ComputeChannelLinearMinMax_Part_U16(MinMaxes[0].Bytes,NumSixteens*2,&Accum[0],&Accum[1])
526 Объявляет — FImageView AccumView(Image);
527 Записывает в AccumView.RawData значение Accum[0].Bytes
528 Записывает в AccumView.NumSlices значение 1
529 Записывает в AccumView.SizeY значение 1
530 Записывает в AccumView.SizeX значение 32 / (uint32)BytesPerPixel
531 Вызывает check( AccumView.GetImageSizeBytes() == 32 )
533 Вызывает ComputeChannelLinearMinMax_Generic(AccumView,OutMin,OutMax)
```

<a id="sym-1441354"></a>

## FImageCore::ComputeChannelLinearMinMax::__anon2d688b650602

Source/Runtime/ImageCore/Private/ImageParallelFor.cpp, строка 456 · function

```
FImageCore::ComputeChannelLinearMinMax::__anon2d688b650602(int64 JobIndex)
```

Лямбда AST · строки 456–478

```
455 Захват лямбды — [&]
457 Объявляет — int64 JobStartBytes = JobIndex * BytesPerJob;
458 Объявляет — int64 JobNumBytes = FMath::Min( BytesPerJob, (ImageSizeBytes16 - JobStartBytes) );
460 Вызывает check( JobNumBytes > 0 )
461 Вызывает check( (JobStartBytes & 0xF) == 0 )
462 Вызывает check( (JobNumBytes & 0xF) == 0 )
464 Объявляет — const uint8 * PartStart = ImageBytes + JobStartBytes;
465 Объявляет — int64 JobNum16 = JobNumBytes>>4;
467 Вызывает check( PixelBytesPerChannel == 1 || PixelBytesPerChannel == 2 )
469 Если ( PixelBytesPerChannel == 1 )
471   Вызывает ComputeChannelLinearMinMax_Part_U8(PartStart,JobNum16,VMins+JobIndex,VMaxs+JobIndex)
473 Иначе
475   Вызывает ComputeChannelLinearMinMax_Part_U16(PartStart,JobNum16,VMins+JobIndex,VMaxs+JobIndex)
```

<a id="sym-1441355"></a>

## FImageCore::ScaleChannelsSoMinMaxIsInZeroToOne

Source/Runtime/ImageCore/Private/ImageParallelFor.cpp, строка 536 · function

```
bool FImageCore::ScaleChannelsSoMinMaxIsInZeroToOne(const FImageView & Image)
```

AST · строки 536–589

```
538 Если ( Image.GetNumPixels() == 0 )
540   Возвращает false
542 Если ( ! ERawImageFormat::IsHDR(Image.Format) )
545   Возвращает false
548 Объявляет — FLinearColor Min,Max;
549 Вызывает ComputeChannelLinearMinMax(Image,Min,Max)
551 Если ( Min.R >= 0.f && Min.G >= 0.f && Min.B >= 0.f && Min.A >= 0.f && Max.R <= 1.f && Max.G <= 1.f && Max.B <= 1.f && Max.A <= 1.f )
555   Возвращает false
558 Объявляет — VectorRegister4Float VMin = VectorLoad(&Min.Component(0));
559 Объявляет — VectorRegister4Float VMax = VectorLoad(&Max.Component(0));
562 Записывает в VMin значение VectorMin( VMin, MakeVectorRegisterFloat(0.f,0.f,0.f,0.f) )
563 Записывает в VMax значение VectorMax( VMax, MakeVectorRegisterFloat(1.f,1.f,1.f,1.f) )
566 Объявляет — VectorRegister4Float VSub = VectorSubtract(VMax,VMin);
568 Записывает в VSub значение VectorMax(VSub, MakeVectorRegisterFloat(FLT_MIN,FLT_MIN,FLT_MIN,FLT_MIN) )
569 Объявляет — VectorRegister4Float VScale = VectorReciprocalAccurate(VSub);
571 Вызывает ImageParallelProcessLinearPixels(TEXT("PF.ScaleChannelsSoMinMaxIsInZeroToOne"),Image, [&](TArrayView64<FLinearColor> & Colors,int64 Y) { for ( FLinearColor & Color : Colors ) { VectorRegister4Float VCur = VectorLoad(&Color.Component(0)); VCur = VectorSubtract(VCur,VMin); VCur = VectorMultiply(VCur,VScale); VectorStore(VCur, &Color.Component(0)); } return ProcessLinearPixelsAction::Modified; } )
588 Возвращает true
```

<a id="sym-1441356"></a>

## FImageCore::ScaleChannelsSoMinMaxIsInZeroToOne::__anon2d688b650702

Source/Runtime/ImageCore/Private/ImageParallelFor.cpp, строка 573 · function

```
FImageCore::ScaleChannelsSoMinMaxIsInZeroToOne::__anon2d688b650702(TArrayView64<FLinearColor> & Colors,int64 Y)
```

Лямбда AST · строки 573–585

```
572 Захват лямбды — [&]
574 Перебор — for ( FLinearColor & Color : Colors )
576   Объявляет — VectorRegister4Float VCur = VectorLoad(&Color.Component(0));
578   Записывает в VCur значение VectorSubtract(VCur,VMin)
579   Записывает в VCur значение VectorMultiply(VCur,VScale)
581   Вызывает VectorStore(VCur, &Color.Component(0))
584 Возвращает ProcessLinearPixelsAction::Modified
```

<a id="sym-1441357"></a>

## UE::DDS::FDDSFile::WriteDDS

Source/Runtime/ImageCore/Public/DDSFile.h, строка 263 · prototype

```
EDDSError UE::DDS::FDDSFile::WriteDDS(TArray64<uint8> & OutDDS,EDDSFormatVersion InFormatVersion=EDDSFormatVersion::D3D10)
```

[Разбор связанной реализации](symbols-1442.md#sym-1441177)

Комментарий исходника

```
Write DDS-format data to memory. This produces a memory image of a DDS file.

Automatic format selection rules used are:
- D3D9 DDS does not support 1D or array textures directly, so these always write as D3D10
- The pixel format must be a "common" D3D9 format (more obscure formats can be used for D3D9
writing when InFormatVersion is D3D9, but "Auto" sticks with a restricted subset)
- For 8-bit pixel formats, the format must be non-sRGB.

The latter is somewhat arbitrary. D3D9 DDS files don't store whether pixels for a texture are meant
to be interpreted as sRGB or not. This reader treats the resulting formats as non-sRGB UNORM,
so the writer does the same for symmetry.
```

<a id="sym-1441358"></a>

## UE::DDS::FDDSFile::CreateEmpty

Source/Runtime/ImageCore/Public/DDSFile.h, строка 283 · prototype

```
FDDSFile * UE::DDS::FDDSFile::CreateEmpty(int32 InDimension,uint32 InWidth,uint32 InHeight,uint32 InDepth,uint32 InMipCount,uint32 InArraySize,EDXGIFormat InFormat,uint32 InCreateFlags,EDDSError * OutError=nullptr)
```

Комментарий исходника

```
Create an empty DDS structure (for writing DDS files typically)

InDimension is [1,3] (1D,2D,3D)
InWidth/InHeight are for the top mip. Cubemaps must be square.
InDepth is only used for 3D textures, must be 1 otherwise.
InMipCount <= MAX_MIPS_SUPPORTED.
InArraySize number of textures provided - must be multiple of 6 for cubemaps (CREATE_FLAG_CUBEMAP)

Note for texture arrays the mip data pointers are expecting the entire mip chain
for one texture before moving to the next

On error, returns nullptr. If a non-null OutError is supplied, error information
is written there.
```

<a id="sym-1441359"></a>

## UE::DDS::FDDSFile::CreateEmpty2D

Source/Runtime/ImageCore/Public/DDSFile.h, строка 286 · prototype

```
FDDSFile * UE::DDS::FDDSFile::CreateEmpty2D(uint32 InWidth,uint32 InHeight,uint32 InMipCount,EDXGIFormat InFormat,uint32 InCreateFlags,EDDSError * OutError=nullptr)
```

[Разбор связанной реализации](symbols-1442.md#sym-1441169)

Комментарий исходника

```
Convenience version of the above to create a basic 2D texture with mip chain
```

<a id="sym-1441360"></a>

## UE::DDS::FDDSFile::Validate

Source/Runtime/ImageCore/Public/DDSFile.h, строка 289 · prototype

```
EDDSError UE::DDS::FDDSFile::Validate() const
```

[Разбор связанной реализации](symbols-1442.md#sym-1441162)

Комментарий исходника

```
Sanity-check that all members make sense and return an error code.
```

<a id="sym-1441361"></a>

## UE::DDS::FDDSFile::IsValidTexture2D

Source/Runtime/ImageCore/Public/DDSFile.h, строка 292 · prototype

```
bool UE::DDS::FDDSFile::IsValidTexture2D() const
```

[Разбор связанной реализации](symbols-1442.md#sym-1441163)

Комментарий исходника

```
Check if this DDS is usable in Unreal Texture types:
```

<a id="sym-1441362"></a>

## UE::DDS::FDDSFile::IsValidTextureCube

Source/Runtime/ImageCore/Public/DDSFile.h, строка 293 · prototype

```
bool UE::DDS::FDDSFile::IsValidTextureCube() const
```

[Разбор связанной реализации](symbols-1442.md#sym-1441164)

<a id="sym-1441363"></a>

## UE::DDS::FDDSFile::IsValidTextureArray

Source/Runtime/ImageCore/Public/DDSFile.h, строка 294 · prototype

```
bool UE::DDS::FDDSFile::IsValidTextureArray() const
```

[Разбор связанной реализации](symbols-1442.md#sym-1441165)

<a id="sym-1441364"></a>

## UE::DDS::FDDSFile::IsValidTextureVolume

Source/Runtime/ImageCore/Public/DDSFile.h, строка 295 · prototype

```
bool UE::DDS::FDDSFile::IsValidTextureVolume() const
```

[Разбор связанной реализации](symbols-1442.md#sym-1441166)

<a id="sym-1441365"></a>

## UE::DDS::FDDSFile::CreateFromDDSInMemory

Source/Runtime/ImageCore/Public/DDSFile.h, строка 298 · prototype

```
FDDSFile * UE::DDS::FDDSFile::CreateFromDDSInMemory(const uint8 * InDDS,int64 InDDSSize,EDDSError * OutError,bool bHeaderOnly)
```

[Разбор связанной реализации](symbols-1442.md#sym-1441174)

<a id="sym-1441366"></a>

## UE::DDS::FDDSFile::CreateFromDDSInMemory

Source/Runtime/ImageCore/Public/DDSFile.h, строка 304 · prototype

```
FDDSFile * UE::DDS::FDDSFile::CreateFromDDSInMemory(const uint8 * InDDS,int64 InDDSSize,EDDSError * OutError=nullptr,EDDSReadMipMode InMipReadMode=EDDSReadMipMode::Full)
```

[Разбор связанной реализации](symbols-1442.md#sym-1441175)

Комментарий исходника

```
Used for loading from a DDS file image in memory.

On error, returns nullptr. If a non-null OutError is supplied, error information
is written there.
```

<a id="sym-1441367"></a>

## UE::DDS::FDDSFile::IsADDS

Source/Runtime/ImageCore/Public/DDSFile.h, строка 307 · prototype

```
bool UE::DDS::FDDSFile::IsADDS(const uint8 * InDDS,int64 InDDSSize)
```

[Разбор связанной реализации](symbols-1442.md#sym-1441176)

Комментарий исходника

```
is this buffer a DDS ?
```

<a id="sym-1441368"></a>

## UE::DDS::FDDSFile::ConvertChannelOrder

Source/Runtime/ImageCore/Public/DDSFile.h, строка 314 · prototype

```
void UE::DDS::FDDSFile::ConvertChannelOrder(EChannelOrder InTargetOrder)
```

[Разбор связанной реализации](symbols-1442.md#sym-1441179)

Комментарий исходника

```
For 8-bit UNorm formats, both RGBA and BGRA channel order variants exist and
are popular. This function does the trivial conversion between the two, updating
both the DXGI Format and the pixel data to do so. When the channel order is already
correct or the pixel format is not one of the few formats that exist in both RGBA
and BGRA variants, this function does nothing.
```

<a id="sym-1441369"></a>

## UE::DDS::FDDSFile::ConvertRGBXtoRGBA

Source/Runtime/ImageCore/Public/DDSFile.h, строка 317 · prototype

```
void UE::DDS::FDDSFile::ConvertRGBXtoRGBA()
```

[Разбор связанной реализации](symbols-1442.md#sym-1441178)

Комментарий исходника

```
convert X alpha to A  and fill 255
```

<a id="sym-1441370"></a>

## UE::DDS::FDDSFile::GetMipImage

Source/Runtime/ImageCore/Public/DDSFile.h, строка 322 · prototype

```
bool UE::DDS::FDDSFile::GetMipImage(const FImageView & ToImage,int MipIndex) const
```

[Разбор связанной реализации](symbols-1442.md#sym-1441181)

Комментарий исходника

```
Blit pixels from DDS mip to Image
return false if no pixel format conversion is supported
ToImage is not allocated, must be pre-allocated and sized correctly
```

<a id="sym-1441371"></a>

## UE::DDS::FDDSFile::FillMip

Source/Runtime/ImageCore/Public/DDSFile.h, строка 326 · prototype

```
void UE::DDS::FDDSFile::FillMip(const FImageView & FromImage,int MipIndex)
```

[Разбор связанной реализации](symbols-1442.md#sym-1441180)

Комментарий исходника

```
Fill DDS mip from Image
Image must be of format DXGIFormatFromRawFormat
```

<a id="sym-1441372"></a>

## UE::DDS::DXGIFormatGetName

Source/Runtime/ImageCore/Public/DDSFile.h, строка 336 · prototype

```
const TCHAR * UE::DDS::DXGIFormatGetName(EDXGIFormat InFormat)
```

[Разбор связанной реализации](symbols-1442.md#sym-1441150)

Комментарий исходника

```
Returns the name of a DXGI format
```

<a id="sym-1441373"></a>

## UE::DDS::DXGIFormatIsSRGB

Source/Runtime/ImageCore/Public/DDSFile.h, строка 339 · prototype

```
bool UE::DDS::DXGIFormatIsSRGB(EDXGIFormat InFormat)
```

[Разбор связанной реализации](symbols-1442.md#sym-1441153)

Комментарий исходника

```
Returns whether a given pixel format is sRGB
```

<a id="sym-1441374"></a>

## UE::DDS::DXGIFormatHasLinearAndSRGBForm

Source/Runtime/ImageCore/Public/DDSFile.h, строка 340 · prototype

```
bool UE::DDS::DXGIFormatHasLinearAndSRGBForm(EDXGIFormat InFormat)
```

[Разбор связанной реализации](symbols-1442.md#sym-1441154)

<a id="sym-1441375"></a>

## UE::DDS::DXGIFormatRemoveSRGB

Source/Runtime/ImageCore/Public/DDSFile.h, строка 343 · prototype

```
EDXGIFormat UE::DDS::DXGIFormatRemoveSRGB(EDXGIFormat InFormat)
```

[Разбор связанной реализации](symbols-1442.md#sym-1441155)

Комментарий исходника

```
Return the corresponding non-sRGB version of a pixel format if there is one
```

<a id="sym-1441376"></a>

## UE::DDS::DXGIFormatAddSRGB

Source/Runtime/ImageCore/Public/DDSFile.h, строка 346 · prototype

```
EDXGIFormat UE::DDS::DXGIFormatAddSRGB(EDXGIFormat InFormat)
```

[Разбор связанной реализации](symbols-1442.md#sym-1441156)

Комментарий исходника

```
Return the corresponding sRGB version of a pixel format if there is one
```

<a id="sym-1441377"></a>

## UE::DDS::DXGIFormatFromRawFormat

Source/Runtime/ImageCore/Public/DDSFile.h, строка 348 · prototype

```
EDXGIFormat UE::DDS::DXGIFormatFromRawFormat(ERawImageFormat::Type RawFormat,EGammaSpace GammaSpace)
```

[Разбор связанной реализации](symbols-1442.md#sym-1441183)

<a id="sym-1441378"></a>

## UE::DDS::DXGIFormatGetClosestRawFormat

Source/Runtime/ImageCore/Public/DDSFile.h, строка 350 · prototype

```
ERawImageFormat::Type UE::DDS::DXGIFormatGetClosestRawFormat(EDXGIFormat fmt,bool * pIsExactMatch=nullptr)
```

[Разбор связанной реализации](symbols-1442.md#sym-1441182)

<a id="sym-1441379"></a>

## UE::DDS::GetDDSHeaderMaximalSize

Source/Runtime/ImageCore/Public/DDSFile.h, строка 353 · prototype

```
int64 UE::DDS::GetDDSHeaderMaximalSize()
```

[Разбор связанной реализации](symbols-1442.md#sym-1441172)

Комментарий исходника

```
note these sizes include the 4-byte magic word, unlike the older DDSLoader functions
```

<a id="sym-1441380"></a>

## UE::DDS::GetDDSHeaderMinimalSize

Source/Runtime/ImageCore/Public/DDSFile.h, строка 354 · prototype

```
int64 UE::DDS::GetDDSHeaderMinimalSize()
```

[Разбор связанной реализации](symbols-1442.md#sym-1441173)

<a id="sym-1441381"></a>

## ERawImageFormat::GetBytesPerPixel

Source/Runtime/ImageCore/Public/ImageCore.h, строка 74 · prototype

```
int64 ERawImageFormat::GetBytesPerPixel(Type Format)
```

[Разбор связанной реализации](symbols-1442.md#sym-1441267)

<a id="sym-1441382"></a>

## ERawImageFormat::GetName

Source/Runtime/ImageCore/Public/ImageCore.h, строка 76 · prototype

```
const TCHAR * ERawImageFormat::GetName(Type Format)
```

[Разбор связанной реализации](symbols-1442.md#sym-1441265)

<a id="sym-1441383"></a>

## ERawImageFormat::GetNameView

Source/Runtime/ImageCore/Public/ImageCore.h, строка 77 · prototype

```
const FUtf8StringView ERawImageFormat::GetNameView(Type Format)
```

[Разбор связанной реализации](symbols-1442.md#sym-1441264)

<a id="sym-1441384"></a>

## ERawImageFormat::GetFormatFromString

Source/Runtime/ImageCore/Public/ImageCore.h, строка 78 · prototype

```
bool ERawImageFormat::GetFormatFromString(FUtf8StringView InString,Type & OutFormat)
```

Реализация для этой записи пока не установлена.

<a id="sym-1441385"></a>

## ERawImageFormat::IsU8Channels

Source/Runtime/ImageCore/Public/ImageCore.h, строка 81 · prototype

```
bool ERawImageFormat::IsU8Channels(Type Format)
```

[Разбор связанной реализации](symbols-1442.md#sym-1441269)

Комментарий исходника

```
IsU8Channels is not true for BGRE8, it means channels of uint8 in [0,255]
```

<a id="sym-1441386"></a>

## ERawImageFormat::NumChannels

Source/Runtime/ImageCore/Public/ImageCore.h, строка 82 · prototype

```
int ERawImageFormat::NumChannels(Type Format)
```

[Разбор связанной реализации](symbols-1442.md#sym-1441268)

<a id="sym-1441387"></a>

## ERawImageFormat::IsHDR

Source/Runtime/ImageCore/Public/ImageCore.h, строка 83 · prototype

```
bool ERawImageFormat::IsHDR(Type Format)
```

[Разбор связанной реализации](symbols-1442.md#sym-1441270)

<a id="sym-1441388"></a>

## ERawImageFormat::HasAlphaChannel

Source/Runtime/ImageCore/Public/ImageCore.h, строка 84 · prototype

```
bool ERawImageFormat::HasAlphaChannel(Type Format)
```

[Разбор связанной реализации](symbols-1442.md#sym-1441271)

<a id="sym-1441389"></a>

## ERawImageFormat::GetOnePixelLinear

Source/Runtime/ImageCore/Public/ImageCore.h, строка 87 · prototype

```
const FLinearColor ERawImageFormat::GetOnePixelLinear(const void * PixelData,Type Format,EGammaSpace Gamma)
```

Комментарий исходника

```
Get one pixel of Format type from PixelData and return in Linear color
```

<a id="sym-1441390"></a>

## ERawImageFormat::GetOnePixelLinear

Source/Runtime/ImageCore/Public/ImageCore.h, строка 90 · function

```
const FLinearColor ERawImageFormat::GetOnePixelLinear(const void * PixelData,Type Format,bool bSRGB)
```

Возвращает результат GetOnePixelLinear с аргументами PixelData,Format,bSRGB ? EGammaSpace::sRGB : EGammaSpace::Linear. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 90–93

```
92 Возвращает GetOnePixelLinear(PixelData,Format,bSRGB ? EGammaSpace::sRGB : EGammaSpace::Linear)
```

<a id="sym-1441391"></a>

## ERawImageFormat::GetFormatNeedsGammaSpace

Source/Runtime/ImageCore/Public/ImageCore.h, строка 97 · function

```
bool ERawImageFormat::GetFormatNeedsGammaSpace(Type Format)
```

AST · строки 97–108

```
99 Если ( Format == G8 || Format == BGRA8 )
101   Возвращает true
103 Иначе
106   Возвращает false
```

<a id="sym-1441392"></a>

## ERawImageFormat::GetDefaultGammaSpace

Source/Runtime/ImageCore/Public/ImageCore.h, строка 113 · function

```
EGammaSpace ERawImageFormat::GetDefaultGammaSpace(Type Format)
```

AST · строки 113–123

```
115 Если ( GetFormatNeedsGammaSpace(Format) )
117   Возвращает EGammaSpace::sRGB
119 Иначе
121   Возвращает EGammaSpace::Linear
```

<a id="sym-1441393"></a>

## FImageInfo::FImageInfo

Source/Runtime/ImageCore/Public/ImageCore.h, строка 155 · function

```
FImageInfo::FImageInfo()
```

AST · строки 155–155

```
155 Пустое тело функции.
```

<a id="sym-1441394"></a>

## FImageInfo::FImageInfo

Source/Runtime/ImageCore/Public/ImageCore.h, строка 157 · function

```
FImageInfo::FImageInfo(int32 InSizeX,int32 InSizeY,int32 InNumSlices,ERawImageFormat::Type InFormat,EGammaSpace InGammaSpace)
```

AST · строки 157–164

```
158 Инициализирует — : SizeX(InSizeX) , SizeY(InSizeY) , NumSlices(InNumSlices) , Format(InFormat) , GammaSpace(InGammaSpace)
163 Пустое тело функции.
```

<a id="sym-1441395"></a>

## FImageInfo::operator ==

Source/Runtime/ImageCore/Public/ImageCore.h, строка 166 · function

```
bool FImageInfo::operator ==(const FImageInfo & rhs) const
```

AST · строки 166–174

```
168 Возвращает SizeX == rhs.SizeX && SizeY == rhs.SizeY && NumSlices == rhs.NumSlices && Format == rhs.Format && GammaSpace == rhs.GammaSpace
```

<a id="sym-1441396"></a>

## FImageInfo::IsImageInfoValid

Source/Runtime/ImageCore/Public/ImageCore.h, строка 176 · function

```
bool FImageInfo::IsImageInfoValid() const
```

AST · строки 176–183

```
178 Если ( SizeX < 0 || SizeY < 0 || NumSlices < 0 )
178   Возвращает false
179 Если ( Format == ERawImageFormat::Invalid )
179   Возвращает false
180 Если ( GammaSpace == EGammaSpace::Invalid )
180   Возвращает false
181 Если ( ! GetFormatNeedsGammaSpace(Format) && GammaSpace != EGammaSpace::Linear )
181   Возвращает false
182 Возвращает true
```

<a id="sym-1441397"></a>

## FImageInfo::IsGammaCorrected

Source/Runtime/ImageCore/Public/ImageCore.h, строка 185 · function

```
bool FImageInfo::IsGammaCorrected() const
```

Результат определяет оператор != для левого операнда GammaSpace и правого операнда EGammaSpace::Linear.

AST · строки 185–188

```
187 Возвращает GammaSpace != EGammaSpace::Linear
```

<a id="sym-1441398"></a>

## FImageInfo::GetBytesPerPixel

Source/Runtime/ImageCore/Public/ImageCore.h, строка 195 · function

```
int64 FImageInfo::GetBytesPerPixel() const
```

Возвращает результат ERawImageFormat::GetBytesPerPixel с аргументами Format. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 195–198

```
197 Возвращает ERawImageFormat::GetBytesPerPixel(Format)
```

<a id="sym-1441399"></a>

## FImageInfo::GetNumPixels

Source/Runtime/ImageCore/Public/ImageCore.h, строка 200 · function

```
int64 FImageInfo::GetNumPixels() const
```

AST · строки 200–203

```
202 Возвращает (int64) SizeX * SizeY * NumSlices
```

<a id="sym-1441400"></a>

## FImageInfo::GetImageSizeBytes

Source/Runtime/ImageCore/Public/ImageCore.h, строка 205 · function

```
int64 FImageInfo::GetImageSizeBytes() const
```

AST · строки 205–208

```
207 Возвращает GetNumPixels() * GetBytesPerPixel()
```

<a id="sym-1441401"></a>

## FImageInfo::GetSliceNumPixels

Source/Runtime/ImageCore/Public/ImageCore.h, строка 210 · function

```
int64 FImageInfo::GetSliceNumPixels() const
```

AST · строки 210–213

```
212 Возвращает (int64) SizeX * SizeY
```

<a id="sym-1441402"></a>

## FImageInfo::GetSliceSizeBytes

Source/Runtime/ImageCore/Public/ImageCore.h, строка 215 · function

```
int64 FImageInfo::GetSliceSizeBytes() const
```

AST · строки 215–218

```
217 Возвращает GetSliceNumPixels() * GetBytesPerPixel()
```

<a id="sym-1441403"></a>

## FImageInfo::GetWidth

Source/Runtime/ImageCore/Public/ImageCore.h, строка 220 · function

```
int64 FImageInfo::GetWidth() const
```

AST · строки 220–220

```
220 Возвращает SizeX
```

<a id="sym-1441404"></a>

## FImageInfo::GetHeight

Source/Runtime/ImageCore/Public/ImageCore.h, строка 221 · function

```
int64 FImageInfo::GetHeight() const
```

AST · строки 221–221

```
221 Возвращает SizeY
```

<a id="sym-1441405"></a>

## FImageInfo::GetStrideBytes

Source/Runtime/ImageCore/Public/ImageCore.h, строка 223 · function

```
int64 FImageInfo::GetStrideBytes() const
```

AST · строки 223–223

```
223 Возвращает SizeX * GetBytesPerPixel()
```

<a id="sym-1441406"></a>

## FImageInfo::GetGammaSpace

Source/Runtime/ImageCore/Public/ImageCore.h, строка 225 · function

```
EGammaSpace FImageInfo::GetGammaSpace() const
```

AST · строки 225–231

```
228 Вызывает check( GetFormatNeedsGammaSpace(Format) || GammaSpace == EGammaSpace::Linear )
230 Возвращает GammaSpace
```

<a id="sym-1441407"></a>

## FImageInfo::GetPixelOffsetBytes

Source/Runtime/ImageCore/Public/ImageCore.h, строка 234 · function

```
int64 FImageInfo::GetPixelOffsetBytes(int32 X,int32 Y,int32 Slice=0) const
```

AST · строки 234–247

```
236 Вызывает checkSlow( X >= 0 && X < SizeX )
237 Вызывает checkSlow( Y >= 0 && Y < SizeY )
238 Вызывает checkSlow( Slice >= 0 && Slice < NumSlices )
240 Объявляет — int64 Offset = Slice * GetSliceNumPixels();
241 Обновляет Offset операцией += с Y * (int64)SizeX
242 Обновляет Offset операцией += с X
244 Обновляет Offset операцией *= с GetBytesPerPixel()
246 Возвращает Offset
```

<a id="sym-1441408"></a>

## FImageInfo::ImageInfoToCompactBinary

Source/Runtime/ImageCore/Public/ImageCore.h, строка 249 · prototype

```
void FImageInfo::ImageInfoToCompactBinary(class FCbObject & OutObject) const
```

[Разбор связанной реализации](symbols-1442.md#sym-1441285)

<a id="sym-1441409"></a>

## FImageInfo::ImageInfoFromCompactBinary

Source/Runtime/ImageCore/Public/ImageCore.h, строка 251 · prototype

```
bool FImageInfo::ImageInfoFromCompactBinary(const FCbObject & InObject)
```

[Разбор связанной реализации](symbols-1442.md#sym-1441286)

Комментарий исходника

```
Overwrites the current info with the object's info/
```

<a id="sym-1441410"></a>

## FImageView::FImageView

Source/Runtime/ImageCore/Public/ImageCore.h, строка 267 · function

```
FImageView::FImageView()
```

AST · строки 267–267

```
267 Пустое тело функции.
```

<a id="sym-1441411"></a>

## FImageView::FImageView

Source/Runtime/ImageCore/Public/ImageCore.h, строка 269 · function

```
FImageView::FImageView(const FImageInfo & InInfo,void * InRawData)
```

AST · строки 269–271

```
269 Инициализирует — : FImageInfo(InInfo), RawData(InRawData)
270 Пустое тело функции.
```

<a id="sym-1441412"></a>

## FImageView::FImageView

Source/Runtime/ImageCore/Public/ImageCore.h, строка 274 · function

```
FImageView::FImageView(const FColor * InColors,int32 InSizeX,int32 InSizeY,EGammaSpace InGammaSpace=EGammaSpace::sRGB)
```

AST · строки 274–282

```
276 Записывает в RawData значение (void *) InColors
277 Записывает в SizeX значение InSizeX
278 Записывает в SizeY значение InSizeY
279 Записывает в NumSlices значение 1
280 Записывает в Format значение ERawImageFormat::BGRA8
281 Записывает в GammaSpace значение InGammaSpace
```

<a id="sym-1441413"></a>

## FImageView::FImageView

Source/Runtime/ImageCore/Public/ImageCore.h, строка 285 · function

```
FImageView::FImageView(const FLinearColor * InColors,int32 InSizeX,int32 InSizeY)
```

AST · строки 285–293

```
287 Записывает в RawData значение (void *) InColors
288 Записывает в SizeX значение InSizeX
289 Записывает в SizeY значение InSizeY
290 Записывает в NumSlices значение 1
291 Записывает в Format значение ERawImageFormat::RGBA32F
292 Записывает в GammaSpace значение EGammaSpace::Linear
```

<a id="sym-1441414"></a>

## FImageView::FImageView

Source/Runtime/ImageCore/Public/ImageCore.h, строка 296 · function

```
FImageView::FImageView(const FFloat16Color * InColors,int32 InSizeX,int32 InSizeY)
```

AST · строки 296–304

```
298 Записывает в RawData значение (void *) InColors
299 Записывает в SizeX значение InSizeX
300 Записывает в SizeY значение InSizeY
301 Записывает в NumSlices значение 1
302 Записывает в Format значение ERawImageFormat::RGBA16F
303 Записывает в GammaSpace значение EGammaSpace::Linear
```

<a id="sym-1441415"></a>

## FImageView::FImageView

Source/Runtime/ImageCore/Public/ImageCore.h, строка 306 · function

```
FImageView::FImageView(void * InData,int32 InSizeX,int32 InSizeY,int32 InNumSlices,ERawImageFormat::Type InFormat,EGammaSpace InGammaSpace)
```

AST · строки 306–310

```
307 Инициализирует — : FImageInfo(InSizeX,InSizeY,InNumSlices,InFormat,InGammaSpace), RawData(InData)
309 Пустое тело функции.
```

<a id="sym-1441416"></a>

## FImageView::FImageView

Source/Runtime/ImageCore/Public/ImageCore.h, строка 312 · function

```
FImageView::FImageView(void * InData,int32 InSizeX,int32 InSizeY,ERawImageFormat::Type InFormat)
```

AST · строки 312–316

```
313 Инициализирует — : FImageInfo(InSizeX,InSizeY,1,InFormat, ERawImageFormat::GetDefaultGammaSpace(InFormat) ), RawData(InData)
315 Пустое тело функции.
```

<a id="sym-1441417"></a>

## FImageView::GetSlice

Source/Runtime/ImageCore/Public/ImageCore.h, строка 319 · prototype

```
FImageView FImageView::GetSlice(int32 SliceIndex) const
```

[Разбор связанной реализации](symbols-1442.md#sym-1441247)

Комментарий исходника

```
get an FImageView to one 2d slice
```

<a id="sym-1441418"></a>

## FImageView::CopyTo

Source/Runtime/ImageCore/Public/ImageCore.h, строка 328 · prototype

```
void FImageView::CopyTo(FImage & DestImage,ERawImageFormat::Type DestFormat,EGammaSpace DestGammaSpace) const
```

[Разбор связанной реализации](symbols-1442.md#sym-1441244)

Комментарий исходника

```
Copies the image to a destination image with the specified format.

@param DestImage - The destination image.
@param DestFormat - The destination image format.
@param DestSRGB - Whether the destination image is in SRGB format.
```

<a id="sym-1441419"></a>

## FImageView::CopyTo

Source/Runtime/ImageCore/Public/ImageCore.h, строка 331 · function

```
void FImageView::CopyTo(FImage & DestImage) const
```

Передаёт управление CopyTo с аргументами DestImage,Format,GammaSpace. Сам вызов записан как отдельная инструкция.

AST · строки 331–334

```
333 Вызывает CopyTo(DestImage,Format,GammaSpace)
```

<a id="sym-1441420"></a>

## FImageView::GetPixelPointer

Source/Runtime/ImageCore/Public/ImageCore.h, строка 337 · function

```
void * FImageView::GetPixelPointer(int32 X,int32 Y,int32 Slice=0) const
```

AST · строки 337–342

```
339 Объявляет — uint8 * Ptr = (uint8 *)RawData;
340 Обновляет Ptr операцией += с GetPixelOffsetBytes(X,Y,Slice)
341 Возвращает (void *)Ptr
```

<a id="sym-1441421"></a>

## FImageView::GetOnePixelLinear

Source/Runtime/ImageCore/Public/ImageCore.h, строка 345 · function

```
const FLinearColor FImageView::GetOnePixelLinear(int32 X,int32 Y,int32 Slice=0) const
```

AST · строки 345–349

```
347 Объявляет — void * Ptr = GetPixelPointer(X,Y,Slice);
348 Возвращает ERawImageFormat::GetOnePixelLinear(Ptr,Format,GammaSpace)
```

<a id="sym-1441422"></a>

## FImageView::AsG8

Source/Runtime/ImageCore/Public/ImageCore.h, строка 356 · function

```
TArrayView64<uint8> FImageView::AsG8() const
```

AST · строки 356–360

```
358 Вызывает check(Format == ERawImageFormat::G8)
359 Возвращает { (uint8 *)RawData, GetNumPixels() }
```

<a id="sym-1441423"></a>

## FImageView::AsG16

Source/Runtime/ImageCore/Public/ImageCore.h, строка 362 · function

```
TArrayView64<uint16> FImageView::AsG16() const
```

AST · строки 362–366

```
364 Вызывает check(Format == ERawImageFormat::G16)
365 Возвращает { (uint16*)RawData, GetNumPixels() }
```

<a id="sym-1441424"></a>

## FImageView::AsBGRA8

Source/Runtime/ImageCore/Public/ImageCore.h, строка 368 · function

```
TArrayView64<FColor> FImageView::AsBGRA8() const
```

AST · строки 368–372

```
370 Вызывает check(Format == ERawImageFormat::BGRA8)
371 Возвращает { (struct FColor*)RawData, GetNumPixels() }
```

<a id="sym-1441425"></a>

## FImageView::AsBGRE8

Source/Runtime/ImageCore/Public/ImageCore.h, строка 374 · function

```
TArrayView64<FColor> FImageView::AsBGRE8() const
```

AST · строки 374–378

```
376 Вызывает check(Format == ERawImageFormat::BGRE8)
377 Возвращает { (struct FColor*)RawData, GetNumPixels() }
```

<a id="sym-1441426"></a>

## FImageView::AsRGBA16

Source/Runtime/ImageCore/Public/ImageCore.h, строка 380 · function

```
TArrayView64<uint16> FImageView::AsRGBA16() const
```

AST · строки 380–384

```
382 Вызывает check(Format == ERawImageFormat::RGBA16)
383 Возвращает { (uint16*)RawData, GetNumPixels() * 4 }
```

<a id="sym-1441427"></a>

## FImageView::AsRGBA16F

Source/Runtime/ImageCore/Public/ImageCore.h, строка 386 · function

```
TArrayView64<FFloat16Color> FImageView::AsRGBA16F() const
```

AST · строки 386–390

```
388 Вызывает check(Format == ERawImageFormat::RGBA16F)
389 Возвращает { (class FFloat16Color*)RawData, GetNumPixels() }
```

<a id="sym-1441428"></a>

## FImageView::AsRGBA32F

Source/Runtime/ImageCore/Public/ImageCore.h, строка 392 · function

```
TArrayView64<FLinearColor> FImageView::AsRGBA32F() const
```

AST · строки 392–397

```
394 Вызывает check(Format == ERawImageFormat::RGBA32F)
395 Вызывает check(GammaSpace == EGammaSpace::Linear)
396 Возвращает { (struct FLinearColor*)RawData, GetNumPixels() }
```

<a id="sym-1441429"></a>

## FImageView::AsR16F

Source/Runtime/ImageCore/Public/ImageCore.h, строка 399 · function

```
TArrayView64<FFloat16> FImageView::AsR16F() const
```

AST · строки 399–403

```
401 Вызывает check(Format == ERawImageFormat::R16F)
402 Возвращает { (class FFloat16*)RawData, GetNumPixels() }
```

<a id="sym-1441430"></a>

## FImageView::AsR32F

Source/Runtime/ImageCore/Public/ImageCore.h, строка 405 · function

```
TArrayView64<float> FImageView::AsR32F() const
```

AST · строки 405–409

```
407 Вызывает check(Format == ERawImageFormat::R32F)
408 Возвращает { (float *)RawData, GetNumPixels() }
```

<a id="sym-1441431"></a>

## FImage::FImage

Source/Runtime/ImageCore/Public/ImageCore.h, строка 425 · function

```
FImage::FImage()
```

AST · строки 425–427

```
426 Пустое тело функции.
```

<a id="sym-1441432"></a>

## FImage::FImage

Source/Runtime/ImageCore/Public/ImageCore.h, строка 429 · prototype

```
FImage::FImage(const FImage & CopyFrom)
```

Явное объявление · строки 429–429

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1441433"></a>

## FImage::operator =

Source/Runtime/ImageCore/Public/ImageCore.h, строка 430 · prototype

```
FImage & FImage::operator =(const FImage & CopyFrom)
```

Явное объявление · строки 430–430

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1441434"></a>

## FImage::FImage

Source/Runtime/ImageCore/Public/ImageCore.h, строка 433 · function

```
FImage::FImage(FImage && MoveFrom)
```

AST · строки 433–436

```
433 Инициализирует — : FImageInfo(MoveFrom), RawData(MoveTemp(MoveFrom.RawData))
435 Вызывает MoveFrom.Reset()
```

<a id="sym-1441435"></a>

## FImage::operator =

Source/Runtime/ImageCore/Public/ImageCore.h, строка 439 · function

```
FImage & FImage::operator =(FImage && MoveFrom)
```

Границы Ctags · строки 439–447

```
441 Если (this != &MoveFrom)
443   Вызывает Swap(MoveFrom)
444   Вызывает MoveFrom.Reset()
446 Возвращает *this
```

<a id="sym-1441436"></a>

## FImage::FImage

Source/Runtime/ImageCore/Public/ImageCore.h, строка 458 · prototype

```
FImage::FImage(int32 InSizeX,int32 InSizeY,int32 InNumSlices,ERawImageFormat::Type InFormat,EGammaSpace InGammaSpace)
```

[Разбор связанной реализации](symbols-1442.md#sym-1441236)

Комментарий исходника

```
Creates and initializes a new image with the specified number of slices.

@param InSizeX - The image width.
@param InSizeY - The image height.
@param InNumSlices - The number of slices.
@param InFormat - The image format.
@param InGammaSpace - (optional) Image Gamma Space.  GetDefaultGammaSpace() if not provided.
```

<a id="sym-1441437"></a>

## FImage::FImage

Source/Runtime/ImageCore/Public/ImageCore.h, строка 461 · function

```
FImage::FImage(int32 InSizeX,int32 InSizeY,int32 InNumSlices,ERawImageFormat::Type InFormat)
```

AST · строки 461–464

```
461 Инициализирует — : FImage(InSizeX,InSizeY,InNumSlices,InFormat,ERawImageFormat::GetDefaultGammaSpace(InFormat))
463 Пустое тело функции.
```

<a id="sym-1441438"></a>

## FImage::FImage

Source/Runtime/ImageCore/Public/ImageCore.h, строка 474 · function

```
FImage::FImage(int32 InSizeX,int32 InSizeY,ERawImageFormat::Type InFormat,EGammaSpace InGammaSpace)
```

AST · строки 474–477

```
474 Инициализирует — : FImage(InSizeX,InSizeY,1,InFormat,InGammaSpace)
476 Пустое тело функции.
```

<a id="sym-1441439"></a>

## FImage::FImage

Source/Runtime/ImageCore/Public/ImageCore.h, строка 480 · function

```
FImage::FImage(int32 InSizeX,int32 InSizeY,ERawImageFormat::Type InFormat)
```

AST · строки 480–483

```
480 Инициализирует — : FImage(InSizeX,InSizeY,1,InFormat,ERawImageFormat::GetDefaultGammaSpace(InFormat))
482 Пустое тело функции.
```

<a id="sym-1441440"></a>

## FImage::FreeData

Source/Runtime/ImageCore/Public/ImageCore.h, строка 491 · prototype

```
void FImage::FreeData(bool bAsyncDetached)
```

[Разбор связанной реализации](symbols-1442.md#sym-1441240)

Комментарий исходника

```
Free FImage.RawData
if bAsyncDetached free is done on a Task, not immediately, but the RawData member is empty upon return
note that FreeData does not change the FImageInfo fields, only frees RawData, follow up with Reset() if desired
```

<a id="sym-1441441"></a>

## FImage::Swap

Source/Runtime/ImageCore/Public/ImageCore.h, строка 494 · function

```
void FImage::Swap(FImage & Other)
```

AST · строки 494–499

```
496 Вызывает ::Swap(RawData,Other.RawData)
498 Вызывает ::Swap<FImageInfo>(*this,Other)
```

<a id="sym-1441442"></a>

## FImage::Reset

Source/Runtime/ImageCore/Public/ImageCore.h, строка 502 · function

```
void FImage::Reset()
```

AST · строки 502–506

```
504 Объявляет — FImage Nada;
505 Вызывает Swap(Nada)
```

<a id="sym-1441443"></a>

## FImage::operator FImageView

Source/Runtime/ImageCore/Public/ImageCore.h, строка 511 · function

```
FImage::operator FImageView() const
```

Границы Ctags · строки 511–516

```
514 Объявляет — const FImageInfo & Info = *this;
515 Возвращает FImageView( Info , (void *) RawData.GetData() )
```

<a id="sym-1441444"></a>

## FImage::GetSlice

Source/Runtime/ImageCore/Public/ImageCore.h, строка 519 · prototype

```
FImageView FImage::GetSlice(int32 SliceIndex) const
```

[Разбор связанной реализации](symbols-1442.md#sym-1441248)

Комментарий исходника

```
get an FImageView to one 2d slice
```

<a id="sym-1441445"></a>

## FImage::CopyTo

Source/Runtime/ImageCore/Public/ImageCore.h, строка 528 · prototype

```
void FImage::CopyTo(FImage & DestImage,ERawImageFormat::Type DestFormat,EGammaSpace DestGammaSpace) const
```

[Разбор связанной реализации](symbols-1442.md#sym-1441243)

Комментарий исходника

```
Copies the image to a destination image with the specified format.

@param DestImage - The destination image.  Will be allocated.  Any existing contents are replaced.
@param DestFormat - The destination image format.
@param DestSRGB - Whether the destination image is in SRGB format.
```

<a id="sym-1441446"></a>

## FImage::CopyTo

Source/Runtime/ImageCore/Public/ImageCore.h, строка 531 · function

```
void FImage::CopyTo(FImage & DestImage) const
```

Передаёт управление CopyTo с аргументами DestImage,Format,GammaSpace. Сам вызов записан как отдельная инструкция.

AST · строки 531–534

```
533 Вызывает CopyTo(DestImage,Format,GammaSpace)
```

<a id="sym-1441447"></a>

## FImage::ChangeFormat

Source/Runtime/ImageCore/Public/ImageCore.h, строка 538 · prototype

```
void FImage::ChangeFormat(ERawImageFormat::Type DestFormat,EGammaSpace DestGammaSpace)
```

[Разбор связанной реализации](symbols-1442.md#sym-1441242)

Комментарий исходника

```
in-place format change :
does nothing if already in the desired format
```

<a id="sym-1441448"></a>

## FImage::ResizeTo

Source/Runtime/ImageCore/Public/ImageCore.h, строка 552 · prototype

```
void FImage::ResizeTo(FImage & DestImage,int32 DestSizeX,int32 DestSizeY,ERawImageFormat::Type DestFormat,EGammaSpace DestGammaSpace) const
```

[Разбор связанной реализации](symbols-1442.md#sym-1441245)

Комментарий исходника

```
Copies and resizes the image to a destination image with the specified size and format.
Resize is done using bilinear filtering; gamma correct (light linear) by converting through RGBA32F.

legacy API, prefer ResizeImage

@param DestImage - The destination image.
@param DestSizeX - Width of the resized image
@param DestSizeY - Height of the resized image
@param DestFormat - The destination image format.
@param DestSRGB - Whether the destination image is in SRGB format.
```

<a id="sym-1441449"></a>

## FImage::Linearize

Source/Runtime/ImageCore/Public/ImageCore.h, строка 563 · prototype

```
void FImage::Linearize(uint8 SourceEncoding,FImage & DestImage) const
```

[Разбор связанной реализации](symbols-1442.md#sym-1441249)

Комментарий исходника

```
Linearize to a RGBA32F destination image by applying the decoding function that corresponds to the specified source encoding.
If None, this call will be equivalent to CopyTo(DestImage, ERawImageFormat::RGBA32F, EGammaSpace::Linear).

@param SourceEncoding - Opaque source encoding (matching UE::Color::EEncoding).
@param DestImage - The destination image.

SourceEncoding = None (0) to Linearize using the GammaSpace in this FImage
```

<a id="sym-1441450"></a>

## FImage::Linearize

Source/Runtime/ImageCore/Public/ImageCore.h, строка 565 · function

```
void FImage::Linearize(FImage & DestImage) const
```

Передаёт управление Linearize с аргументами 0,DestImage. Сам вызов записан как отдельная инструкция.

AST · строки 565–568

```
567 Вызывает Linearize(0,DestImage)
```

<a id="sym-1441451"></a>

## FImage::TransformToWorkingColorSpace

Source/Runtime/ImageCore/Public/ImageCore.h, строка 571 · prototype

```
void FImage::TransformToWorkingColorSpace(const FVector2d & SourceRedChromaticity,const FVector2d & SourceGreenChromaticity,const FVector2d & SourceBlueChromaticity,const FVector2d & SourceWhiteChromaticity,UE::Color::EChromaticAdaptationMethod Method,double EqualityTolerance=1.e-7)
```

[Разбор связанной реализации](symbols-1442.md#sym-1441235)

<a id="sym-1441452"></a>

## FImage::Init

Source/Runtime/ImageCore/Public/ImageCore.h, строка 583 · prototype

```
void FImage::Init(int32 InSizeX,int32 InSizeY,int32 InNumSlices,ERawImageFormat::Type InFormat,EGammaSpace InGammaSpace)
```

[Разбор связанной реализации](symbols-1442.md#sym-1441238)

Комментарий исходника

```
Initializes this image with the specified number of slices.
Allocates RawData.

@param InSizeX - The image width.
@param InSizeY - The image height.
@param InNumSlices - The number of slices.
@param InFormat - The image format.
@param bInSRGB - Whether the color values are in SRGB format.
```

<a id="sym-1441453"></a>

## FImage::Init

Source/Runtime/ImageCore/Public/ImageCore.h, строка 585 · function

```
void FImage::Init(int32 InSizeX,int32 InSizeY,int32 InNumSlices,ERawImageFormat::Type InFormat)
```

AST · строки 585–588

```
587 Вызывает Init(InSizeX,InSizeY,InNumSlices,InFormat,ERawImageFormat::GetDefaultGammaSpace(InFormat))
```

<a id="sym-1441454"></a>

## FImage::Init

Source/Runtime/ImageCore/Public/ImageCore.h, строка 599 · prototype

```
void FImage::Init(int32 InSizeX,int32 InSizeY,ERawImageFormat::Type InFormat,EGammaSpace InGammaSpace)
```

[Разбор связанной реализации](symbols-1442.md#sym-1441239)

Комментарий исходника

```
Initializes this image with a single slice.
Allocates RawData.

@param InSizeX - The image width.
@param InSizeY - The image height.
@param InFormat - The image format.
@param bInSRGB - Whether the color values are in SRGB format.
```

<a id="sym-1441455"></a>

## FImage::Init

Source/Runtime/ImageCore/Public/ImageCore.h, строка 601 · function

```
void FImage::Init(int32 InSizeX,int32 InSizeY,ERawImageFormat::Type InFormat)
```

AST · строки 601–604

```
603 Вызывает Init(InSizeX,InSizeY,InFormat,ERawImageFormat::GetDefaultGammaSpace(InFormat))
```

<a id="sym-1441456"></a>

## FImage::Init

Source/Runtime/ImageCore/Public/ImageCore.h, строка 612 · prototype

```
void FImage::Init(const FImageInfo & Info)
```

[Разбор связанной реализации](symbols-1442.md#sym-1441237)

Комментарий исходника

```
Initializes this image with specified Info.
Allocates RawData.

@param Info - The image description.  Can also pass an FImage or FImageView to this function.
```

<a id="sym-1441457"></a>

## FImage::GetPixelPointer

Source/Runtime/ImageCore/Public/ImageCore.h, строка 615 · function

```
void * FImage::GetPixelPointer(int32 X,int32 Y,int32 Slice=0) const
```

AST · строки 615–619

```
617 Объявляет — int64 Offset = GetPixelOffsetBytes(X,Y,Slice);
618 Возвращает (void *)&RawData[Offset]
```

<a id="sym-1441458"></a>

## FImage::GetOnePixelLinear

Source/Runtime/ImageCore/Public/ImageCore.h, строка 622 · function

```
const FLinearColor FImage::GetOnePixelLinear(int32 X,int32 Y,int32 Slice=0) const
```

AST · строки 622–626

```
624 Объявляет — void * Ptr = GetPixelPointer(X,Y,Slice);
625 Возвращает ERawImageFormat::GetOnePixelLinear(Ptr,Format,GammaSpace)
```

<a id="sym-1441459"></a>

## FImage::AsG8

Source/Runtime/ImageCore/Public/ImageCore.h, строка 632 · function

```
TArrayView64<uint8> FImage::AsG8()
```

AST · строки 632–636

```
634 Вызывает check(Format == ERawImageFormat::G8)
635 Возвращает { RawData.GetData(), int64(RawData.Num()) }
```

<a id="sym-1441460"></a>

## FImage::AsG16

Source/Runtime/ImageCore/Public/ImageCore.h, строка 638 · function

```
TArrayView64<uint16> FImage::AsG16()
```

AST · строки 638–642

```
640 Вызывает check(Format == ERawImageFormat::G16)
641 Возвращает { (uint16*)RawData.GetData(), int64(RawData.Num() / sizeof(uint16)) }
```

<a id="sym-1441461"></a>

## FImage::AsBGRA8

Source/Runtime/ImageCore/Public/ImageCore.h, строка 644 · function

```
TArrayView64<FColor> FImage::AsBGRA8()
```

AST · строки 644–648

```
646 Вызывает check(Format == ERawImageFormat::BGRA8)
647 Возвращает { (struct FColor*)RawData.GetData(), int64(RawData.Num() / sizeof(FColor)) }
```

<a id="sym-1441462"></a>

## FImage::AsBGRE8

Source/Runtime/ImageCore/Public/ImageCore.h, строка 650 · function

```
TArrayView64<FColor> FImage::AsBGRE8()
```

AST · строки 650–654

```
652 Вызывает check(Format == ERawImageFormat::BGRE8)
653 Возвращает { (struct FColor*)RawData.GetData(), int64(RawData.Num() / sizeof(FColor)) }
```

<a id="sym-1441463"></a>

## FImage::AsRGBA16

Source/Runtime/ImageCore/Public/ImageCore.h, строка 656 · function

```
TArrayView64<uint16> FImage::AsRGBA16()
```

AST · строки 656–660

```
658 Вызывает check(Format == ERawImageFormat::RGBA16)
659 Возвращает { (uint16*)RawData.GetData(), int64(RawData.Num() / sizeof(uint16)) }
```

<a id="sym-1441464"></a>

## FImage::AsRGBA16F

Source/Runtime/ImageCore/Public/ImageCore.h, строка 662 · function

```
TArrayView64<FFloat16Color> FImage::AsRGBA16F()
```

AST · строки 662–666

```
664 Вызывает check(Format == ERawImageFormat::RGBA16F)
665 Возвращает { (class FFloat16Color*)RawData.GetData(), int64(RawData.Num() / sizeof(FFloat16Color)) }
```

<a id="sym-1441465"></a>

## FImage::AsRGBA32F

Source/Runtime/ImageCore/Public/ImageCore.h, строка 668 · function

```
TArrayView64<FLinearColor> FImage::AsRGBA32F()
```

AST · строки 668–672

```
670 Вызывает check(Format == ERawImageFormat::RGBA32F)
671 Возвращает { (struct FLinearColor*)RawData.GetData(), int64(RawData.Num() / sizeof(FLinearColor)) }
```

<a id="sym-1441466"></a>

## FImage::AsR16F

Source/Runtime/ImageCore/Public/ImageCore.h, строка 674 · function

```
TArrayView64<FFloat16> FImage::AsR16F()
```

AST · строки 674–678

```
676 Вызывает check(Format == ERawImageFormat::R16F)
677 Возвращает { (class FFloat16*)RawData.GetData(), int64(RawData.Num() / sizeof(FFloat16)) }
```

<a id="sym-1441467"></a>

## FImage::AsR32F

Source/Runtime/ImageCore/Public/ImageCore.h, строка 680 · function

```
TArrayView64<float> FImage::AsR32F()
```

AST · строки 680–684

```
682 Вызывает check(Format == ERawImageFormat::R32F)
683 Возвращает { (float *)RawData.GetData(), int64(RawData.Num() / sizeof(float)) }
```

<a id="sym-1441468"></a>

## FImage::AsG8

Source/Runtime/ImageCore/Public/ImageCore.h, строка 688 · function

```
TArrayView64<const uint8> FImage::AsG8() const
```

AST · строки 688–692

```
690 Вызывает check(Format == ERawImageFormat::G8)
691 Возвращает { RawData.GetData(), int64(RawData.Num()) }
```

<a id="sym-1441469"></a>

## FImage::AsG16

Source/Runtime/ImageCore/Public/ImageCore.h, строка 694 · function

```
TArrayView64<const uint16> FImage::AsG16() const
```

AST · строки 694–698

```
696 Вызывает check(Format == ERawImageFormat::G16)
697 Возвращает { (const uint16*)RawData.GetData(), int64(RawData.Num() / sizeof(uint16)) }
```

<a id="sym-1441470"></a>

## FImage::AsBGRA8

Source/Runtime/ImageCore/Public/ImageCore.h, строка 700 · function

```
TArrayView64<const FColor> FImage::AsBGRA8() const
```

AST · строки 700–704

```
702 Вызывает check(Format == ERawImageFormat::BGRA8)
703 Возвращает { (const struct FColor*)RawData.GetData(), int64(RawData.Num() / sizeof(FColor)) }
```

<a id="sym-1441471"></a>

## FImage::AsBGRE8

Source/Runtime/ImageCore/Public/ImageCore.h, строка 706 · function

```
TArrayView64<const FColor> FImage::AsBGRE8() const
```

AST · строки 706–710

```
708 Вызывает check(Format == ERawImageFormat::BGRE8)
709 Возвращает { (struct FColor*)RawData.GetData(), int64(RawData.Num() / sizeof(FColor)) }
```

<a id="sym-1441472"></a>

## FImage::AsRGBA16

Source/Runtime/ImageCore/Public/ImageCore.h, строка 712 · function

```
TArrayView64<const uint16> FImage::AsRGBA16() const
```

AST · строки 712–716

```
714 Вызывает check(Format == ERawImageFormat::RGBA16)
715 Возвращает { (const uint16*)RawData.GetData(), int64(RawData.Num() / sizeof(uint16)) }
```

<a id="sym-1441473"></a>

## FImage::AsRGBA16F

Source/Runtime/ImageCore/Public/ImageCore.h, строка 718 · function

```
TArrayView64<const FFloat16Color> FImage::AsRGBA16F() const
```

AST · строки 718–722

```
720 Вызывает check(Format == ERawImageFormat::RGBA16F)
721 Возвращает { (const class FFloat16Color*)RawData.GetData(), int64(RawData.Num() / sizeof(FFloat16Color)) }
```

<a id="sym-1441474"></a>

## FImage::AsRGBA32F

Source/Runtime/ImageCore/Public/ImageCore.h, строка 724 · function

```
TArrayView64<const FLinearColor> FImage::AsRGBA32F() const
```

AST · строки 724–728

```
726 Вызывает check(Format == ERawImageFormat::RGBA32F)
727 Возвращает { (struct FLinearColor*)RawData.GetData(), int64(RawData.Num() / sizeof(FLinearColor)) }
```

<a id="sym-1441475"></a>

## FImage::AsR16F

Source/Runtime/ImageCore/Public/ImageCore.h, строка 730 · function

```
TArrayView64<const FFloat16> FImage::AsR16F() const
```

AST · строки 730–734

```
732 Вызывает check(Format == ERawImageFormat::R16F)
733 Возвращает { (const class FFloat16*)RawData.GetData(), int64(RawData.Num() / sizeof(FFloat16)) }
```

<a id="sym-1441476"></a>

## FImage::AsR32F

Source/Runtime/ImageCore/Public/ImageCore.h, строка 736 · function

```
TArrayView64<const float> FImage::AsR32F() const
```

AST · строки 736–740

```
738 Вызывает check(Format == ERawImageFormat::R32F)
739 Возвращает { (const float*)RawData.GetData(), int64(RawData.Num() / sizeof(float)) }
```

<a id="sym-1441477"></a>

## FSharedImage::FSharedImage

Source/Runtime/ImageCore/Public/ImageCore.h, строка 747 · prototype

```
FSharedImage::FSharedImage()
```

Явное объявление · строки 747–747

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1441478"></a>

## FSharedImage::~FSharedImage

Source/Runtime/ImageCore/Public/ImageCore.h, строка 748 · prototype

```
FSharedImage::~FSharedImage()
```

Явное объявление · строки 748–748

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1441479"></a>

## FMipMapImage::Init

Source/Runtime/ImageCore/Public/ImageCore.h, строка 790 · prototype

```
void FMipMapImage::Init(ERawImageFormat::Type InFormat,EGammaSpace InGammaSpace)
```

[Разбор связанной реализации](symbols-1442.md#sym-1441259)

Комментарий исходника

```
Initializes the Mip Map Image with parameters with uninitialized SubImages.

@param InFormat Raw Image Format
@param InGammaSpace Gamma Space
```

<a id="sym-1441480"></a>

## FMipMapImage::Init

Source/Runtime/ImageCore/Public/ImageCore.h, строка 798 · prototype

```
void FMipMapImage::Init(int32 MipZeroWidth,int32 MipZeroHeight,int32 NumMips,ERawImageFormat::Type InFormat,EGammaSpace InGammaSpace)
```

[Разбор связанной реализации](symbols-1442.md#sym-1441260)

Комментарий исходника

```
Initializes the Mip Map Image with reserving space for mip maps.

@param InFormat Raw Image Format
@param InGammaSpace Gamma Space
```

<a id="sym-1441481"></a>

## FMipMapImage::CopyTo

Source/Runtime/ImageCore/Public/ImageCore.h, строка 807 · prototype

```
void FMipMapImage::CopyTo(FMipMapImage & DestImage,ERawImageFormat::Type DestFormat,EGammaSpace DestGammaSpace)
```

[Разбор связанной реализации](symbols-1442.md#sym-1441261)

Комментарий исходника

```
Copies the image to a destination image with the specified format.

@param DestImage - The destination image.  Will be allocated.  Any existing contents are replaced.
@param DestFormat - The destination image format.
@param DestSRGB - Whether the destination image is in SRGB format.
```

<a id="sym-1441482"></a>

## FMipMapImage::CopyTo

Source/Runtime/ImageCore/Public/ImageCore.h, строка 809 · function

```
void FMipMapImage::CopyTo(FMipMapImage & DestImage)
```

Передаёт управление CopyTo с аргументами DestImage, Format, GammaSpace. Сам вызов записан как отдельная инструкция.

AST · строки 809–812

```
811 Вызывает CopyTo(DestImage, Format, GammaSpace)
```

<a id="sym-1441483"></a>

## FMipMapImage::ChangeFormat

Source/Runtime/ImageCore/Public/ImageCore.h, строка 818 · prototype

```
void FMipMapImage::ChangeFormat(ERawImageFormat::Type DestFormat,EGammaSpace DestGammaSpace)
```

[Разбор связанной реализации](symbols-1442.md#sym-1441263)

Комментарий исходника

```
In - place format change
does nothing if already in the desired format
```

<a id="sym-1441484"></a>

## FMipMapImage::IsValid

Source/Runtime/ImageCore/Public/ImageCore.h, строка 821 · function

```
bool FMipMapImage::IsValid() const
```

AST · строки 821–834

```
823 Объявляет — bool bMipInfoValid = true;
824 Перебор — for (const FMipInfo& MipInfo : SubImages)
826   Обновляет bMipInfoValid операцией &= с (MipInfo.Width > 0 && MipInfo.Height > 0 && MipInfo.Size > 0)
829 Если (!bMipInfoValid)
829   Возвращает false
830 Если (Format == ERawImageFormat::Invalid)
830   Возвращает false
831 Если (GammaSpace == EGammaSpace::Invalid)
831   Возвращает false
832 Если (!GetFormatNeedsGammaSpace(Format) && GammaSpace != EGammaSpace::Linear)
832   Возвращает false
833 Возвращает true
```

<a id="sym-1441485"></a>

## FMipMapImage::GetMipDimensions

Source/Runtime/ImageCore/Public/ImageCore.h, строка 836 · function

```
bool FMipMapImage::GetMipDimensions(int32 MipLevel,int32 & OutWidth,int32 & OutHeight) const
```

AST · строки 836–848

```
838 Если (!SubImages.IsValidIndex(MipLevel))
840   Записывает в OutWidth значение 0
841   Записывает в OutHeight значение 0
842   Возвращает false
845 Записывает в OutWidth значение SubImages[MipLevel].Width
846 Записывает в OutHeight значение SubImages[MipLevel].Height
847 Возвращает true
```

<a id="sym-1441486"></a>

## FMipMapImage::GetMipCount

Source/Runtime/ImageCore/Public/ImageCore.h, строка 850 · function

```
int32 FMipMapImage::GetMipCount() const
```

Возвращает результат SubImages.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 850–853

```
852 Возвращает SubImages.Num()
```

<a id="sym-1441487"></a>

## FMipMapImage::GetMipImage

Source/Runtime/ImageCore/Public/ImageCore.h, строка 855 · function

```
FImageView FMipMapImage::GetMipImage(int32 MipLevel)
```

AST · строки 855–859

```
857 Вызывает check(SubImages.IsValidIndex(MipLevel))
858 Возвращает FImageView(static_cast<void*>(RawData.GetData() + SubImages[MipLevel].Offset), SubImages[MipLevel].Width, SubImages[MipLevel].Height, 1, Format, GammaSpace)
```

<a id="sym-1441488"></a>

## FMipMapImage::AddMipImage

Source/Runtime/ImageCore/Public/ImageCore.h, строка 861 · function

```
void FMipMapImage::AddMipImage(TArray64<uint8> && Buffer,int32 Width,int32 Height)
```

AST · строки 861–872

```
863 Объявляет — FMipInfo MipInfo;
865 Записывает в MipInfo.Width значение Width
866 Записывает в MipInfo.Height значение Height
867 Записывает в MipInfo.Offset значение RawData.Num()
868 Записывает в MipInfo.Size значение Width * Height * ERawImageFormat::GetBytesPerPixel(Format)
870 Вызывает SubImages.Add(MipInfo)
871 Вызывает RawData.Append(MoveTemp(Buffer))
```

<a id="sym-1441489"></a>

## FMipMapImage::GetNumPixels

Source/Runtime/ImageCore/Public/ImageCore.h, строка 874 · function

```
int64 FMipMapImage::GetNumPixels()
```

AST · строки 874–877

```
876 Возвращает (RawData.Num() / ERawImageFormat::GetBytesPerPixel(Format))
```

<a id="sym-1441490"></a>

## ImageParallelForComputeNumJobsForPixels

Source/Runtime/ImageCore/Public/ImageCore.h, строка 885 · prototype

```
int32 ImageParallelForComputeNumJobsForPixels(int64 & OutNumPixelsPerJob,int64 NumPixels)
```

[Разбор связанной реализации](symbols-1442.md#sym-1441190)

<a id="sym-1441491"></a>

## ImageParallelForComputeNumJobsForRows

Source/Runtime/ImageCore/Public/ImageCore.h, строка 887 · prototype

```
int32 ImageParallelForComputeNumJobsForRows(int32 & OutNumItemsPerJob,int64 SizeX,int64 SizeY)
```

[Разбор связанной реализации](symbols-1442.md#sym-1441191)

<a id="sym-1441492"></a>

## FImageCore::CopyImage

Source/Runtime/ImageCore/Public/ImageCore.h, строка 902 · prototype

```
void FImageCore::CopyImage(const FImageView & SrcImage,const FImageView & DestImage)
```

[Разбор связанной реализации](symbols-1442.md#sym-1441203)

Комментарий исходника

```
Copy FImageView data, converting pixels if necessary.
Sizes must match. Dest must already be allocated.
For a function that allocates Dest, use CopyTo().

Because FImage implicitly convers to FImageView, these functions can be used on FImage types as well.

@param SrcImage - The source image to copy from.
@param DestImage - The destination image to copy to. (the FImageView is const but what it points at is not)
```

<a id="sym-1441493"></a>

## FImageCore::CopyImageRGBABGRA

Source/Runtime/ImageCore/Public/ImageCore.h, строка 912 · prototype

```
void FImageCore::CopyImageRGBABGRA(const FImageView & SrcImage,const FImageView & DestImage)
```

[Разбор связанной реализации](symbols-1442.md#sym-1441201)

Комментарий исходника

```
Copy Image, swapping RB, SrcImage must be BGRA8 or RGBA16.
Sizes must match. Dest must already be allocated.
Src == Dest is okay for in-place transpose.

@param SrcImage - The source image to copy from.
@param DestImage - The destination image to copy to. (the FImageView is const but what it points at is not)
```

<a id="sym-1441494"></a>

## FImageCore::CopyImageTo2U16

Source/Runtime/ImageCore/Public/ImageCore.h, строка 921 · prototype

```
void FImageCore::CopyImageTo2U16(const FImageView & SrcImage,const FImageView & DestImage)
```

[Разбор связанной реализации](symbols-1442.md#sym-1441198)

Комментарий исходника

```
Copy Image to 2xU16 ; Dest Image should be allocated as BGRA8 but is actually 2xU16
Sizes must match. Dest must already be allocated.

@param SrcImage - The source image to copy from.
@param DestImage - The destination image to copy to. (the FImageView is const but what it points at is not)
```

<a id="sym-1441495"></a>

## FImageCore::TransposeImageRGBABGRA

Source/Runtime/ImageCore/Public/ImageCore.h, строка 928 · prototype

```
void FImageCore::TransposeImageRGBABGRA(const FImageView & Image)
```

[Разбор связанной реализации](symbols-1442.md#sym-1441202)

Комментарий исходника

```
Swap RB channels on Image.  Image must be BGRA8 or RGBA16.

@param  Image is modified (the FImageView is const but what it points at is not)
```

<a id="sym-1441496"></a>

## FImageCore::SanitizeFloat16AndSetAlphaOpaqueForBC6H

Source/Runtime/ImageCore/Public/ImageCore.h, строка 938 · prototype

```
void FImageCore::SanitizeFloat16AndSetAlphaOpaqueForBC6H(const FImageView & InOutImage)
```

[Разбор связанной реализации](symbols-1442.md#sym-1441273)

Комментарий исходника

```
Clamp Float16 colors which aren't encodable in the BC6H format
RGB is clamped to non-negative and finite
A is set to 1.0

@param  InOutImage is modified.  Must be RGBA16F. (the FImageView is const but what it points at is not)
```

<a id="sym-1441497"></a>

## FImageCore::DetectAlphaChannel

Source/Runtime/ImageCore/Public/ImageCore.h, строка 947 · prototype

```
bool FImageCore::DetectAlphaChannel(const FImageView & InImage)
```

[Разбор связанной реализации](symbols-1442.md#sym-1441275)

Комментарий исходника

```
Detects whether or not the image contains an alpha channel where at least one texel is != 255.

@param InImage - The image to look for alpha in.
@return True if the image both supports and uses the alpha channel. False otherwise.
```

<a id="sym-1441498"></a>

## FImageCore::SetAlphaOpaque

Source/Runtime/ImageCore/Public/ImageCore.h, строка 954 · prototype

```
void FImageCore::SetAlphaOpaque(const FImageView & InImage)
```

[Разбор связанной реализации](symbols-1442.md#sym-1441281)

Комментарий исходника

```
Change alpha channel to opaque, if present

@param InImage - The image to look for alpha in.
```

<a id="sym-1441499"></a>

## FImageCore::ResizeTo

Source/Runtime/ImageCore/Public/ImageCore.h, строка 968 · prototype

```
void FImageCore::ResizeTo(const FImageView & SourceImage,FImage & DestImage,int32 DestSizeX,int32 DestSizeY,ERawImageFormat::Type DestFormat,EGammaSpace DestGammaSpace)
```

[Разбор связанной реализации](symbols-1442.md#sym-1441246)

Комментарий исходника

```
Copies and resizes the image to a destination image with the specified size and format.
Resize is done using bilinear filtering; gamma correct (light linear) by converting through RGBA32F.

legacy API, prefer ResizeImage

@param DestImage - The destination image.
@param DestSizeX - Width of the resized image
@param DestSizeY - Height of the resized image
@param DestFormat - The destination image format.
@param DestSRGB - Whether the destination image is in SRGB format.
```

<a id="sym-1441500"></a>

## FImageCore::ComputeChannelLinearMinMax

Source/Runtime/ImageCore/Public/ImageCore.h, строка 978 · prototype

```
void FImageCore::ComputeChannelLinearMinMax(const FImageView & InImage,FLinearColor & OutMin,FLinearColor & OutMax)
```

[Разбор связанной реализации](symbols-1442.md#sym-1441353)

Комментарий исходника

```
Compute the min/max of each channel to get value ranges
Colors are converted to float Linear Gamma

@param InImage - The image to scan
@param OutMin - filled with the minimum of the color channels
@param OutMax - filled with the maximum of the color channels
```

<a id="sym-1441501"></a>

## FImageCore::ScaleChannelsSoMinMaxIsInZeroToOne

Source/Runtime/ImageCore/Public/ImageCore.h, строка 994 · prototype

```
bool FImageCore::ScaleChannelsSoMinMaxIsInZeroToOne(const FImageView & ImageToModify)
```

[Разбор связанной реализации](symbols-1442.md#sym-1441355)

Комментарий исходника

```
If the image has any values outside the [0,1] range, rescale that edge of the domain so that it is in [0,1]
does not affect images that were previously in [0,1]

also does not change the side of the domain that is not out of bounds
eg. values in [0.25,200.0] will be rescaled to [0.25,1.0]

returns bool if any change was made

If the input format is U8 or U16, no change will ever be made and this will return false.

This can be useful if you want to save an HDR/float image to a U8 image format for visualization.
This is equivalent to what's called the "UNorm" transformation by the RenderTarget ReadPixels functions.
```

<a id="sym-1441502"></a>

## FImageCore::ComputeImageLinearAverage

Source/Runtime/ImageCore/Public/ImageCore.h, строка 1001 · prototype

```
FLinearColor FImageCore::ComputeImageLinearAverage(const FImageView & Image)
```

[Разбор связанной реализации](symbols-1442.md#sym-1441339)

Комментарий исходника

```
ComputeImageLinearAverage
compute the average linear color of the image
image can be any pixel format
parallel processing is used, but the result is not machine-dependent
```

<a id="sym-1441503"></a>

## FImageCore::TransformToWorkingColorSpace

Source/Runtime/ImageCore/Public/ImageCore.h, строка 1014 · prototype

```
void FImageCore::TransformToWorkingColorSpace(const FImageView & InLinearImage,const FVector2d & SourceRedChromaticity,const FVector2d & SourceGreenChromaticity,const FVector2d & SourceBlueChromaticity,const FVector2d & SourceWhiteChromaticity,UE::Color::EChromaticAdaptationMethod Method,double EqualityTolerance=1.e-7)
```

[Разбор связанной реализации](symbols-1442.md#sym-1441283)

Комментарий исходника

```
Apply a color space transformation from the source chromaticities to the engine's working color space.

@param InLinearImage - The image to convert, which must be linear.
@param SourceRedChromaticity - The red chromaticity coordinate of the source color space.
@param SourceGreenChromaticity - The green chromaticity coordinate of the source color space.
@param SourceBlueChromaticity - The blue chromaticity coordinate of the source color space.
@param SourceWhiteChromaticity - The white chromaticity coordinate of the source color space.
@param Method - The chromatic adapation method.
@param EqualityTolerance - The tolerance for the source and working color space chromaticities to be considered equal, bypassing the transform.
```

<a id="sym-1441504"></a>

## FImageCore::ENUM_CLASS_FLAGS

Source/Runtime/ImageCore/Public/ImageCore.h, строка 1054 · prototype

```
FImageCore::ENUM_CLASS_FLAGS(EResizeImageFilter)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1441505"></a>

## FImageCore::ResizeImage

Source/Runtime/ImageCore/Public/ImageCore.h, строка 1067 · prototype

```
void FImageCore::ResizeImage(const FImageView & SourceImage,const FImageView & DestImage,EResizeImageFilter Filter=EResizeImageFilter::Default)
```

[Разбор связанной реализации](symbols-1442.md#sym-1441299)

Комментарий исходника

```
ResizeImage :
DestImage should be already allocated; DestImage will be filled in specified format
filter is always computed in floating point, gamma correct linear light, but no intermediate conversion is done
note: some filters (the three "Cubic" options) will change the image even if Source.Size == Dest.Size
this function can be used to apply filters on same-size image with the Cubic set
the "Adaptive" (and Default) filters automatically change depending on if the resize is an upsample or downsample, and are nops for same size

@param SourceImage - Source Image to resize from
@param DestImage - Dest Image to resize to; specifies output size and format.  Note the FImageView itself is const but the Dest pixels are written.  Dest should be already allocated.  Source == Dest in-place resizing not allowed.
@param Filter - EResizeImageFilter filter choice, or Default if none
```

<a id="sym-1441506"></a>

## FImageCore::ResizeImageAllocDest

Source/Runtime/ImageCore/Public/ImageCore.h, строка 1082 · prototype

```
void FImageCore::ResizeImageAllocDest(const FImageView & SourceImage,FImage & DestImage,int32 DestSizeX,int32 DestSizeY,ERawImageFormat::Type DestFormat,EGammaSpace DestGammaSpace,EResizeImageFilter Filter=EResizeImageFilter::Default)
```

[Разбор связанной реализации](symbols-1442.md#sym-1441302)

Комментарий исходника

```
ResizeImage variant.  See main ResizeImage function for notes.

Allocate DestImage (if needed) to specified size and Resize from SourceImage into it
do not use this with Source == Dest (call ResizeImageInPlace)

@param SourceImage - Source Image to resize from
@param DestImage - Dest to allocated and write to.  Will not be allocated if it is already the right size.  DestImage size/format is replaced.
@param DestSizeX - Specifies output of resize.  DestImage will be changed to this.
@param DestSizeY - Specifies output of resize.  DestImage will be changed to this.
@param DestFormat - Specifies output of resize.  DestImage will be changed to this.
@param DestGammaSpace - Specifies output of resize.  DestImage will be changed to this.
@param Filter - EResizeImageFilter filter choice, or Default if none
```

<a id="sym-1441507"></a>

## FImageCore::ResizeImageAllocDest

Source/Runtime/ImageCore/Public/ImageCore.h, строка 1097 · prototype

```
void FImageCore::ResizeImageAllocDest(const FImageView & SourceImage,FImage & DestImage,int32 DestSizeX,int32 DestSizeY,EResizeImageFilter Filter=EResizeImageFilter::Default)
```

[Разбор связанной реализации](symbols-1442.md#sym-1441303)

Комментарий исходника

```
ResizeImage variant.  See main ResizeImage function for notes.

Allocate DestImage (if needed) to specified size and Resize from SourceImage into it
do not use this with Source == Dest (call ResizeImageInPlace)

DestImage will have same format as Source

@param SourceImage - Source Image to resize from
@param DestImage - Dest to allocated and write to.  Will not be allocated if it is already the right size.  DestImage size/format is replaced.
@param DestSizeX - Specifies output of resize.  DestImage will be changed to this.
@param DestSizeY - Specifies output of resize.  DestImage will be changed to this.
@param Filter - EResizeImageFilter filter choice, or Default if none
```

<a id="sym-1441508"></a>

## FImageCore::ResizeImageInPlace

Source/Runtime/ImageCore/Public/ImageCore.h, строка 1113 · prototype

```
void FImageCore::ResizeImageInPlace(FImage & Image,int32 DestSizeX,int32 DestSizeY,ERawImageFormat::Type DestFormat,EGammaSpace DestGammaSpace,EResizeImageFilter Filter=EResizeImageFilter::Default)
```

[Разбор связанной реализации](symbols-1442.md#sym-1441304)

Комментарий исходника

```
ResizeImage variant.  See main ResizeImage function for notes.

Resize from Image and write the result into Image.
Image may be reallocated to fit the destination size/format requested.

Other ResizeImage functions do not work in-place.

@param Image - Source Image to resize from, will be changed to hold the destination image and reallocated if needed.
@param DestSizeX - Specifies output of resize.  DestImage will be changed to this.
@param DestSizeY - Specifies output of resize.  DestImage will be changed to this.
@param DestFormat - Specifies output of resize.  DestImage will be changed to this.
@param DestGammaSpace - Specifies output of resize.  DestImage will be changed to this.
@param Filter - EResizeImageFilter filter choice, or Default if none
```

<a id="sym-1441509"></a>

## FImageCore::ResizeImageInPlace

Source/Runtime/ImageCore/Public/ImageCore.h, строка 1129 · prototype

```
void FImageCore::ResizeImageInPlace(FImage & Image,int32 DestSizeX,int32 DestSizeY,EResizeImageFilter Filter=EResizeImageFilter::Default)
```

[Разбор связанной реализации](symbols-1442.md#sym-1441305)

Комментарий исходника

```
ResizeImage variant.  See main ResizeImage function for notes.

Resize from Image and write the result into Image.
Image may be reallocated to fit the destination size/format requested.

Other ResizeImage functions do not work in-place.

Format of image will not be changed.

@param Image - Source Image to resize from, will be changed to hold the destination image and reallocated if needed.
@param DestSizeX - Specifies output of resize.  DestImage will be changed to this.
@param DestSizeY - Specifies output of resize.  DestImage will be changed to this.
@param Filter - EResizeImageFilter filter choice, or Default if none
```

<a id="sym-1441510"></a>

## FSharedImageConstRefBlueprint::FSharedImageConstRefBlueprint

Source/Runtime/ImageCore/Public/ImageCoreBP.h, строка 19 · prototype

```
FSharedImageConstRefBlueprint::FSharedImageConstRefBlueprint()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1441511"></a>

## FSharedImageConstRefBlueprint::~FSharedImageConstRefBlueprint

Source/Runtime/ImageCore/Public/ImageCoreBP.h, строка 20 · prototype

```
FSharedImageConstRefBlueprint::~FSharedImageConstRefBlueprint()
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1441512"></a>

## FSharedImageConstRefBlueprint::FSharedImageConstRefBlueprint

Source/Runtime/ImageCore/Public/ImageCoreBP.h, строка 21 · prototype

```
FSharedImageConstRefBlueprint::FSharedImageConstRefBlueprint(const FSharedImageConstRefBlueprint &)
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1441513"></a>

## FSharedImageConstRefBlueprint::FSharedImageConstRefBlueprint

Source/Runtime/ImageCore/Public/ImageCoreBP.h, строка 22 · prototype

```
FSharedImageConstRefBlueprint::FSharedImageConstRefBlueprint(FSharedImageConstRefBlueprint &&)
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1441514"></a>

## FSharedImageConstRefBlueprint::operator =

Source/Runtime/ImageCore/Public/ImageCoreBP.h, строка 23 · prototype

```
FSharedImageConstRefBlueprint & FSharedImageConstRefBlueprint::operator =(const FSharedImageConstRefBlueprint &)
```

Явное объявление · строки 23–23

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1441515"></a>

## FSharedImageConstRefBlueprint::operator =

Source/Runtime/ImageCore/Public/ImageCoreBP.h, строка 24 · prototype

```
FSharedImageConstRefBlueprint & FSharedImageConstRefBlueprint::operator =(FSharedImageConstRefBlueprint &&)
```

Явное объявление · строки 24–24

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1441516"></a>

## USharedImageConstRefBlueprintFns::IsValid

Source/Runtime/ImageCore/Public/ImageCoreBP.h, строка 34 · prototype

```
UE_API bool USharedImageConstRefBlueprintFns::IsValid(const FSharedImageConstRefBlueprint & Image)
```

[Разбор связанной реализации](symbols-1442.md#sym-1441306)

<a id="sym-1441517"></a>

## USharedImageConstRefBlueprintFns::GetSize

Source/Runtime/ImageCore/Public/ImageCoreBP.h, строка 38 · prototype

```
UE_API FVector2f USharedImageConstRefBlueprintFns::GetSize(const FSharedImageConstRefBlueprint & Image)
```

[Разбор связанной реализации](symbols-1442.md#sym-1441307)

Комментарий исходника

```
Returns (-1, -1) if Image is invalid
```

<a id="sym-1441518"></a>

## USharedImageConstRefBlueprintFns::GetWidth

Source/Runtime/ImageCore/Public/ImageCoreBP.h, строка 42 · prototype

```
UE_API int32 USharedImageConstRefBlueprintFns::GetWidth(const FSharedImageConstRefBlueprint & Image)
```

Комментарий исходника

```
Returns -1 if Image is invalid
```

<a id="sym-1441519"></a>

## USharedImageConstRefBlueprintFns::GetHeight

Source/Runtime/ImageCore/Public/ImageCoreBP.h, строка 46 · prototype

```
UE_API int32 USharedImageConstRefBlueprintFns::GetHeight(const FSharedImageConstRefBlueprint & Image)
```

Комментарий исходника

```
Returns -1 if Image is invalid
```

<a id="sym-1441520"></a>

## USharedImageConstRefBlueprintFns::GetPixelLinearColor

Source/Runtime/ImageCore/Public/ImageCoreBP.h, строка 57 · prototype

```
UE_API FLinearColor USharedImageConstRefBlueprintFns::GetPixelLinearColor(const FSharedImageConstRefBlueprint & Image,int32 X,int32 Y,bool & bValid,FLinearColor FailureColor=FLinearColor::Black)
```

[Разбор связанной реализации](symbols-1442.md#sym-1441310)

Комментарий исходника

```
Returns the color value for the given pixel. If the input position is invalid, the format is invalid,
or the reference isn't set, bValid will be false and the function will return FailureColor. The color
is converted using the image's gamma space in to linear space.

Do not use this for full image processing as it will be extremely slow, contact support if you need such
functionality.
```

<a id="sym-1441521"></a>

## USharedImageConstRefBlueprintFns::GetPixelValue

Source/Runtime/ImageCore/Public/ImageCoreBP.h, строка 76 · prototype

```
UE_API FVector4f USharedImageConstRefBlueprintFns::GetPixelValue(const FSharedImageConstRefBlueprint & Image,int32 X,int32 Y,bool & bValid)
```

[Разбор связанной реализации](symbols-1442.md#sym-1441311)

Комментарий исходника

```
Returns the value in the texture for the given pixel as a float vector. If the input position is invalid, the format is invalid,
or the reference isn't set, bValid will be false and the function will return FVector4(0,0,0,0).

Pixel values are directly returned with no gamma transformation to allow for lookup tables. Also note that
8 bit formats that you might normally expect to be normalized to 0..1 will return their values directly as 0..256.

This supports all image formats. 

G8 is replicated to X/Y/Z/1.
R16/R32 is returned as R/0/0/1.

Do not use this for full image processing as it will be extremely slow, contact support if you need such
functionality.
```

<a id="sym-1441522"></a>

## FImageViewStrided::FImageViewStrided

Source/Runtime/ImageCore/Public/ImageCoreDelta.h, строка 23 · function

```
FImageViewStrided::FImageViewStrided()
```

AST · строки 23–23

```
23 Пустое тело функции.
```

<a id="sym-1441523"></a>

## FImageViewStrided::FImageViewStrided

Source/Runtime/ImageCore/Public/ImageCoreDelta.h, строка 25 · function

```
FImageViewStrided::FImageViewStrided(const FImageInfo & InInfo,void * InRawData,int64 InStride=0)
```

AST · строки 25–31

```
25 Инициализирует — : FImageInfo(InInfo), RawData(InRawData), StrideBytes(InStride)
27 Если ( StrideBytes == 0 )
29   Записывает в StrideBytes значение InInfo.GetStrideBytes()
```

<a id="sym-1441524"></a>

## FImageViewStrided::FImageViewStrided

Source/Runtime/ImageCore/Public/ImageCoreDelta.h, строка 33 · function

```
FImageViewStrided::FImageViewStrided(const FImageView & InView)
```

AST · строки 33–38

```
35 Записывает в *((FImageInfo *)this) значение InView
36 Записывает в RawData значение InView.RawData
37 Записывает в StrideBytes значение InView.GetStrideBytes()
```

<a id="sym-1441525"></a>

## FImageViewStrided::GetStrideBytes

Source/Runtime/ImageCore/Public/ImageCoreDelta.h, строка 41 · function

```
int64 FImageViewStrided::GetStrideBytes() const
```

AST · строки 41–41

```
41 Возвращает StrideBytes
```

<a id="sym-1441526"></a>

## FImageViewStrided::IsStrideWidth

Source/Runtime/ImageCore/Public/ImageCoreDelta.h, строка 44 · function

```
bool FImageViewStrided::IsStrideWidth() const
```

AST · строки 44–44

```
44 Возвращает StrideBytes == SizeX * GetBytesPerPixel()
```

<a id="sym-1441527"></a>

## FImageViewStrided::GetPixelOffsetBytes

Source/Runtime/ImageCore/Public/ImageCoreDelta.h, строка 48 · function

```
int64 FImageViewStrided::GetPixelOffsetBytes(int32 X,int32 Y,int32 Slice=0) const
```

AST · строки 48–59

```
50 Вызывает checkSlow( X >= 0 && X < SizeX )
51 Вызывает checkSlow( Y >= 0 && Y < SizeY )
52 Вызывает checkSlow( Slice >= 0 && Slice < NumSlices )
54 Объявляет — int64 Offset = Slice * StrideBytes * SizeY;
55 Обновляет Offset операцией += с X * GetBytesPerPixel()
56 Обновляет Offset операцией += с Y * StrideBytes
58 Возвращает Offset
```

<a id="sym-1441528"></a>

## FImageViewStrided::GetRowPointer

Source/Runtime/ImageCore/Public/ImageCoreDelta.h, строка 63 · function

```
uint8 * FImageViewStrided::GetRowPointer(int32 Y,int32 Slice=0) const
```

AST · строки 63–72

```
65 Вызывает checkSlow( Y >= 0 && Y < SizeY )
66 Вызывает checkSlow( Slice >= 0 && Slice < NumSlices )
68 Объявляет — int64 Offset = Slice * StrideBytes * SizeY;
69 Обновляет Offset операцией += с Y * StrideBytes
71 Возвращает (uint8 *)RawData + Offset
```

<a id="sym-1441529"></a>

## FImageViewStrided::GetPixelPointer

Source/Runtime/ImageCore/Public/ImageCoreDelta.h, строка 75 · function

```
void * FImageViewStrided::GetPixelPointer(int32 X,int32 Y,int32 Slice=0) const
```

AST · строки 75–80

```
77 Объявляет — uint8 * Ptr = (uint8 *)RawData;
78 Обновляет Ptr операцией += с GetPixelOffsetBytes(X,Y,Slice)
79 Возвращает (void *)Ptr
```

<a id="sym-1441530"></a>

## FImageViewStrided::GetPortion

Source/Runtime/ImageCore/Public/ImageCoreDelta.h, строка 82 · function

```
const FImageViewStrided FImageViewStrided::GetPortion(int64 PortionStartX,int64 PortionSizeX,int64 PortionStartY,int64 PortionSizeY) const
```

AST · строки 82–93

```
84 Вызывает check( PortionStartX >= 0 && (PortionStartX + PortionSizeX) <= SizeX )
85 Вызывает check( PortionStartY >= 0 && (PortionStartY + PortionSizeY) <= SizeY )
86 Вызывает check( NumSlices == 1 )
88 Объявляет — FImageViewStrided Ret = *this;
89 Записывает в Ret.SizeX значение PortionSizeX
90 Записывает в Ret.SizeY значение PortionSizeY
91 Записывает в Ret.RawData значение GetPixelPointer(PortionStartX,PortionStartY)
92 Возвращает Ret
```

<a id="sym-1441531"></a>

## FImageCoreDelta::AddSplitStridedViewsForDelta

Source/Runtime/ImageCore/Public/ImageCoreDelta.h, строка 102 · prototype

```
void FImageCoreDelta::AddSplitStridedViewsForDelta(TArray64<FImageViewStrided> & OutViews,const FImageView & InView)
```

[Разбор связанной реализации](symbols-1442.md#sym-1441314)

Комментарий исходника

```
Split InView into tiles and add to OutViews.  Will add 1 more entries to OutViews.
```

<a id="sym-1441532"></a>

## FImageCoreDelta::DoTransform

Source/Runtime/ImageCore/Public/ImageCoreDelta.h, строка 111 · prototype

```
void FImageCoreDelta::DoTransform(const FImageViewStrided & InImage,uint8 * OutData,bool bForward)
```

[Разбор связанной реализации](symbols-1442.md#sym-1441325)

Комментарий исходника

```
Do Delta Transform
bForward=false is the inverse transform

OutData must be the same size and layout as InImage ; eg. same pixel sizes and strides.  It is not rearranged in any way.
No headers are added.
```

<a id="sym-1441533"></a>

## FImageCoreUtils::IsImageImportPossible

Source/Runtime/ImageCore/Public/ImageCoreUtils.h, строка 28 · prototype

```
bool FImageCoreUtils::IsImageImportPossible(int64 Width,int64 Height)
```

[Разбор связанной реализации](symbols-1442.md#sym-1441327)

Комментарий исходника

```
IsImageImportPossible returns false if the image dimensions are not supported to import
if this function returns true, image import might still fail due to further constraints
(this constraint is weaker than the one actually required)
(see IsImportResolutionValid, which is also still weaker than the final constraint)
IsImageImportPossible does not check current Engine config or platform limits, only hard-coded absolute limits
```

<a id="sym-1441534"></a>

## FImageCoreUtils::GetMipCountFromDimensions

Source/Runtime/ImageCore/Public/ImageCoreUtils.h, строка 32 · prototype

```
int32 FImageCoreUtils::GetMipCountFromDimensions(int32 InSizeX,int32 InSizeY,int32 InVolumeZ,bool bInIsVolume)
```

[Разбор связанной реализации](symbols-1442.md#sym-1441328)

Комментарий исходника

```
Returns the number of mips that constitute a full mip chain for the given top level mip size.
InVolumeZ is ignored unless bInIsVolume is true
```

<a id="sym-1441535"></a>

## FImageCoreUtils::ConvertToRawImageFormat

Source/Runtime/ImageCore/Public/ImageCoreUtils.h, строка 35 · prototype

```
ERawImageFormat::Type FImageCoreUtils::ConvertToRawImageFormat(ETextureSourceFormat Format)
```

[Разбор связанной реализации](symbols-1442.md#sym-1441330)

Комментарий исходника

```
ETextureSourceFormat and ERawImageFormat::Type are one-to-one :
```

<a id="sym-1441536"></a>

## FImageCoreUtils::ConvertToTextureSourceFormat

Source/Runtime/ImageCore/Public/ImageCoreUtils.h, строка 36 · prototype

```
ETextureSourceFormat FImageCoreUtils::ConvertToTextureSourceFormat(ERawImageFormat::Type Format)
```

[Разбор связанной реализации](symbols-1442.md#sym-1441331)

<a id="sym-1441537"></a>

## FImageCoreUtils::GetPixelFormatForRawImageFormat

Source/Runtime/ImageCore/Public/ImageCoreUtils.h, строка 44 · prototype

```
EPixelFormat FImageCoreUtils::GetPixelFormatForRawImageFormat(ERawImageFormat::Type InFormat,ERawImageFormat::Type * pOutEquivalentFormat=nullptr)
```

[Разбор связанной реализации](symbols-1442.md#sym-1441329)

Комментарий исходника

```
EPixelFormat is the graphics texture pixel format
it is a much larger superset of ERawImageFormat
GetPixelFormatForRawImageFormat does not map to the very closest EPixelFormat
instead map to a close one that is actually usable as Texture
if *pOutEquivalentFormat != InFormat , then conversion is needed
and conversion can be done using CopyImage to OutEquivalentFormat
```

<a id="sym-1441538"></a>

## FImageCoreUtils::ConvertToUncompressedTextureFormatName

Source/Runtime/ImageCore/Public/ImageCoreUtils.h, строка 48 · prototype

```
FName FImageCoreUtils::ConvertToUncompressedTextureFormatName(ERawImageFormat::Type Format)
```

[Разбор связанной реализации](symbols-1442.md#sym-1441332)

<a id="sym-1441539"></a>

## FImageCoreUtils::GetCommonSourceFormat

Source/Runtime/ImageCore/Public/ImageCoreUtils.h, строка 56 · prototype

```
ETextureSourceFormat FImageCoreUtils::GetCommonSourceFormat(ETextureSourceFormat Format1,ETextureSourceFormat Format2)
```

[Разбор связанной реализации](symbols-1442.md#sym-1441333)

Комментарий исходника

```
Returns ETextureSourceFormat which can be used to efficiently store data encoded in both input formats.
Can be used in cases when multiple sources need to be mixed together (i.e. in a texture array or UDIM)
@param Format1 - First source format.
@param Format2 - Second source format.
```

<a id="sym-1441540"></a>

## FImageCoreUtils::GetRawImageFormatForPixelFormat

Source/Runtime/ImageCore/Public/ImageCoreUtils.h, строка 62 · prototype

```
ERawImageFormat::Type FImageCoreUtils::GetRawImageFormatForPixelFormat(EPixelFormat PF)
```

[Разбор связанной реализации](symbols-1442.md#sym-1441334)

Комментарий исходника

```
return an ERawImageFormat for a PixelFormat
these are not equal and you cannot blit between them
it's just the closest reasonable thing that can hold that PixelFormat
often there is no good match
```

<a id="sym-1441541"></a>

## FImageCore::ImageParallelForComputeNumRows

Source/Runtime/ImageCore/Public/ImageParallelFor.h, строка 36 · function

```
int64 FImageCore::ImageParallelForComputeNumRows(const FImageView & Image)
```

AST · строки 36–39

```
38 Возвращает (int64)Image.SizeY * Image.NumSlices
```

<a id="sym-1441542"></a>

## FImageCore::ImageParallelForGetOneRowView

Source/Runtime/ImageCore/Public/ImageParallelFor.h, строка 42 · function

```
FImageView FImageCore::ImageParallelForGetOneRowView(const FImageView & Image,int64 Y)
```

AST · строки 42–52

```
44 Вызывает check( Y >= 0 && Y < ImageParallelForComputeNumRows(Image) )
47 Объявляет — FImageView ImageRow = Image;
48 Записывает в ImageRow.SizeY значение 1
49 Записывает в ImageRow.NumSlices значение 1
50 Записывает в ImageRow.RawData значение (uint8 *)Image.RawData + Image.GetBytesPerPixel() * Y * Image.SizeX
51 Возвращает ImageRow
```

<a id="sym-1441543"></a>

## FImageCore::ImageParallelForComputeNumJobs

Source/Runtime/ImageCore/Public/ImageParallelFor.h, строка 54 · prototype

```
int32 FImageCore::ImageParallelForComputeNumJobs(const FImageView & Image,int64 * pRowsPerJob)
```

[Разбор связанной реализации](symbols-1442.md#sym-1441335)

<a id="sym-1441544"></a>

## FImageCore::ImageParallelForMakePart

Source/Runtime/ImageCore/Public/ImageParallelFor.h, строка 55 · prototype

```
int64 FImageCore::ImageParallelForMakePart(FImageView * Part,const FImageView & Whole,int64 JobIndex,int64 RowsPerJob)
```

[Разбор связанной реализации](symbols-1442.md#sym-1441336)

<a id="sym-1441545"></a>

## FImageCore::ImageParallelFor

Source/Runtime/ImageCore/Public/ImageParallelFor.h, строка 63 · function

```
void FImageCore::ImageParallelFor(const TCHAR * DebugName,const FImageView & Image,const Lambda & Func)
```

AST · строки 63–74

```
65 Объявляет — int64 RowsPerJob;
66 Объявляет — int32 NumJobs = ImageParallelForComputeNumJobs(Image,&RowsPerJob);
68 Вызывает ParallelFor(DebugName, NumJobs, 1, [=](int64 JobIndex) { FImageView Part; int64 StartY = ImageParallelForMakePart(&Part,Image,JobIndex,RowsPerJob); Func(Part,StartY); }, EParallelForFlags::Unbalanced)
```

<a id="sym-1441546"></a>

## FImageCore::ImageParallelFor::__anon79e3288e0102

Source/Runtime/ImageCore/Public/ImageParallelFor.h, строка 69 · function

```
FImageCore::ImageParallelFor::__anon79e3288e0102(int64 JobIndex)
```

Лямбда AST · строки 69–73

```
68 Захват лямбды — [=]
70 Объявляет — FImageView Part;
71 Объявляет — int64 StartY = ImageParallelForMakePart(&Part,Image,JobIndex,RowsPerJob);
72 Вызывает Func(Part,StartY)
```

<a id="sym-1441547"></a>

## FImageCore::ProcessLinearPixels

Source/Runtime/ImageCore/Public/ImageParallelFor.h, строка 92 · function

```
void FImageCore::ProcessLinearPixels(const FImageView & Image,const Lambda & Func,int64 StartY)
```

AST · строки 92–128

```
94 Если ( Image.Format == ERawImageFormat::RGBA32F )
97   Объявляет — TArrayView64<FLinearColor> Colors = Image.AsRGBA32F();
98   Объявляет — FLinearColor * Start = &Colors[0];
100   Цикл — for(int64 Y=0;Y<ImageParallelForComputeNumRows(Image);Y++)
102     Объявляет — TArrayView64<FLinearColor> RowColors(Start+Y*Image.SizeX,Image.SizeX);
103     Вызывает Func(RowColors,StartY+Y)
106 Иначе
109   Объявляет — FImage LinearRow(Image.SizeX,1,1,ERawImageFormat::RGBA32F,EGammaSpace::Linear);
110   Объявляет — TArrayView64<FLinearColor> RowColors = LinearRow.AsRGBA32F();
112   Цикл — for(int64 Y=0;Y<ImageParallelForComputeNumRows(Image);Y++)
115     Объявляет — FImageView ImageRow = ImageParallelForGetOneRowView(Image,Y);
117     Вызывает CopyImage(ImageRow,LinearRow)
119     Объявляет — ProcessLinearPixelsAction Action = Func(RowColors,StartY+Y);
121     Если ( Action == ProcessLinearPixelsAction::Modified )
124       Вызывает CopyImage(LinearRow,ImageRow)
```

<a id="sym-1441548"></a>

## FImageCore::ImageParallelProcessLinearPixels

Source/Runtime/ImageCore/Public/ImageParallelFor.h, строка 133 · function

```
void FImageCore::ImageParallelProcessLinearPixels(const TCHAR * DebugName,const FImageView & Image,const Lambda & Func)
```

AST · строки 133–139

```
135 Вызывает ImageParallelFor(DebugName,Image,[Func](const FImageView &Part,int64 StartY) { // call ProcessLinearPixels on each part : ProcessLinearPixels(Part,Func,StartY); } )
```

<a id="sym-1441549"></a>

## FImageCore::ImageParallelProcessLinearPixels::__anon79e3288e0202

Source/Runtime/ImageCore/Public/ImageParallelFor.h, строка 135 · function

```
FImageCore::ImageParallelProcessLinearPixels::__anon79e3288e0202(const FImageView &Part,int64 StartY)
```

Лямбда AST · строки 135–138

```
135 Захват лямбды — [Func]
137 Вызывает ProcessLinearPixels(Part,Func,StartY)
```

<a id="sym-1441550"></a>

## BmpDimensionIsValid

Source/Runtime/ImageWrapper/Private/Formats/BmpImageWrapper.cpp, строка 9 · function

```
bool BmpDimensionIsValid(int32 Dim)
```

AST · строки 9–17

```
13 Объявляет — const int32 BmpMaxDimension = (INT32_MAX/4) - 2;
16 Возвращает Dim > 0 && Dim <= BmpMaxDimension
```

<a id="sym-1441551"></a>

## FBmpImageWrapper::FBmpImageWrapper

Source/Runtime/ImageWrapper/Private/Formats/BmpImageWrapper.cpp, строка 24 · function

```
FBmpImageWrapper::FBmpImageWrapper(bool bInHasHeader,bool bInHalfHeight)
```

AST · строки 24–30

```
25 Инициализирует — : FImageWrapperBase() , bHasHeader(bInHasHeader) , bHalfHeight(bInHalfHeight)
28 Пустое тело функции.
```

<a id="sym-1441552"></a>

## FBmpImageWrapper::Uncompress

Source/Runtime/ImageWrapper/Private/Formats/BmpImageWrapper.cpp, строка 32 · function

```
void FBmpImageWrapper::Uncompress(const ERGBFormat InFormat,const int32 InBitDepth)
```

AST · строки 32–53

```
34 Вызывает RawData.Empty()
35 Если ( CompressedData.IsEmpty() )
37   Завершает вызов без значения
40 Объявляет — const uint8* Buffer = CompressedData.GetData();
42 Если (!bHasHeader || ((CompressedData.Num()>=sizeof(FBitmapFileHeader)+sizeof(FBitmapInfoHeader)) && Buffer[0]=='B' && Buffer[1]=='M'))
44   Если ( ! UncompressBMPData(InFormat, InBitDepth) )
46     Вызывает RawData.Empty()
47     Если ( LastError.IsEmpty() )
49       Вызывает SetError(TEXT("UncompressBMPData failed"))
```

<a id="sym-1441553"></a>

## SafeAdvancePointer

Source/Runtime/ImageWrapper/Private/Formats/BmpImageWrapper.cpp, строка 55 · function

```
bool SafeAdvancePointer(const uint8 * & OutPtr,const uint8 * StartPtr,const uint8 * EndPtr,ptrdiff_t Step)
```

AST · строки 55–63

```
57 Если ( Step < 0 || Step > (EndPtr - StartPtr) )
59   Возвращает false
61 Записывает в OutPtr значение StartPtr + Step
62 Возвращает true
```

<a id="sym-1441554"></a>

## FBmpImageWrapper::UncompressBMPData

Source/Runtime/ImageWrapper/Private/Formats/BmpImageWrapper.cpp, строка 66 · function

```
bool FBmpImageWrapper::UncompressBMPData(const ERGBFormat InFormat,const int32 InBitDepth)
```

AST · строки 66–458

```
69 Вызывает check( InFormat == ERGBFormat::BGRA )
70 Вызывает check( InBitDepth == 8 )
73 Вызывает check( CompressedData.Num() >= sizeof(FBitmapFileHeader)+sizeof(FBitmapInfoHeader) )
75 Объявляет — const uint8* const Buffer = CompressedData.GetData();
76 Объявляет — const uint8* const BufferEnd = Buffer + CompressedData.Num();
78 Объявляет — const FBitmapInfoHeader* bmhdr = nullptr;
79 Объявляет — ptrdiff_t BitsOffset = 0;
80 Объявляет — EBitmapHeaderVersion HeaderVersion = EBitmapHeaderVersion::BHV_BITMAPINFOHEADER;
82 Если (bHasHeader)
84   Записывает в bmhdr значение (FBitmapInfoHeader *)(Buffer + sizeof(FBitmapFileHeader))
86   Объявляет — const FBitmapFileHeader * bmfh = (const FBitmapFileHeader*) Buffer;
87   Записывает в BitsOffset значение bmfh->bfOffBits
89 Иначе
92   Записывает в bmhdr значение (FBitmapInfoHeader *)Buffer
93   Записывает в BitsOffset значение bmhdr->biSize
96 Записывает в HeaderVersion значение bmhdr->GetHeaderVersion()
97 Если ( HeaderVersion == EBitmapHeaderVersion::BHV_INVALID )
99   Вызывает UE_LOGF(LogImageWrapper, Error, "BitmapHeaderVersion invalid")
100   Возвращает false
109 Если (bmhdr->biCompression != BCBI_RGB && bmhdr->biCompression != BCBI_BITFIELDS && bmhdr->biCompression != BCBI_ALPHABITFIELDS)
111   Вызывает UE_LOGF(LogImageWrapper, Error, "RLE compression of BMP images not supported")
112   Возвращает false
115 Если (bmhdr->biPlanes != 1 )
117   Вызывает UE_LOGF(LogImageWrapper, Error, "BMP uses an unsupported biPlanes != 1")
118   Возвращает false
121 Если ( bmhdr->biBitCount != 8 && bmhdr->biBitCount != 16 && bmhdr->biBitCount != 24 && bmhdr->biBitCount != 32 )
123   Вызывает UE_LOGF(LogImageWrapper, Error, "BMP uses an unsupported biBitCount (%i)", bmhdr->biBitCount)
124   Возвращает false
127 Объявляет — const uint8* Bits;
128 Если ( ! SafeAdvancePointer(Bits,Buffer,BufferEnd,BitsOffset) )
130   Вызывает UE_LOGF(LogImageWrapper, Error, "Bmp read would overrun buffer")
131   Возвращает false
134 Объявляет — const uint8 * AfterHeader;
135 Если ( ! SafeAdvancePointer(AfterHeader, (const uint8 *)bmhdr, BufferEnd, bmhdr->biSize) )
137   Вызывает UE_LOGF(LogImageWrapper, Error, "Bmp read would overrun buffer")
138   Возвращает false
144 Вызывает check( Format == ERGBFormat::BGRA )
145 Вызывает check( BitDepth == 8 )
147 Записывает в Width значение bmhdr->biWidth
148 Объявляет — const bool bNegativeHeight = (bmhdr->biHeight < 0);
149 Записывает в Height значение FMath::Abs(bmhdr->biHeight)
150 Если ( bHalfHeight )
152   Обновляет Height операцией /= с 2
154 Если ( ! BmpDimensionIsValid(Width) || ! BmpDimensionIsValid(Height) )
156   Вызывает UE_LOGF(LogImageWrapper, Error, "Bmp dimensions invalid")
157   Возвращает false
160 Объявляет — int64 RawDataBytes = Width * (int64)Height * 4;
162 Если ( RawDataBytes > INT32_MAX )
164   Вызывает UE_LOGF(LogImageWrapper, Error, "Bmp dimensions invalid")
165   Возвращает false
168 Вызывает RawData.Empty(RawDataBytes)
169 Вызывает RawData.AddUninitialized(RawDataBytes)
170 Объявляет — uint8* ImageData = RawData.GetData();
173 Объявляет — const int32 SrcBytesPerPel = (bmhdr->biBitCount/8);
174 Вызывает check( SrcBytesPerPel*8 == bmhdr->biBitCount )
175 Объявляет — const int32 SrcStride = Align(Width*SrcBytesPerPel, 4);
176 Если ( SrcStride <= 0 )
178   Вызывает UE_LOGF(LogImageWrapper, Error, "Bmp dimensions invalid")
179   Возвращает false
182 Объявляет — const int64 SrcDataSize = SrcStride * (int64) Height;
183 Если ( SrcDataSize > (BufferEnd - Bits) )
185   Вызывает UE_LOGF(LogImageWrapper, Error, "Bmp read would overrun buffer")
186   Возвращает false
189 Объявляет — const int32 SrcPtrDiff = bNegativeHeight ? SrcStride : -SrcStride;
190 Объявляет — const uint8* SrcPtr = Bits + (bNegativeHeight ? 0 : Height - 1) * SrcStride;
192 Если ( bmhdr->biBitCount==8)
197   Объявляет — uint32 clrPaletteCount = bmhdr->biClrUsed ? bmhdr->biClrUsed : 256;
198   Если ( clrPaletteCount > 256 )
200     Вызывает UE_LOGF(LogImageWrapper, Error, "Bmp paletteCount over 256")
201     Возвращает false
204   Объявляет — const uint8* bmpal = AfterHeader;
206   Если ( clrPaletteCount*4 > (BufferEnd - bmpal) )
208     Вызывает UE_LOGF(LogImageWrapper, Error, "Bmp read would overrun buffer")
209     Возвращает false
212   Объявляет — TArray<FColor> Palette;
213   Вызывает Palette.SetNum(256)
215   Цикл — for (uint32 i = 0; i < clrPaletteCount; i++)
217     Записывает в Palette[i] значение FColor(bmpal[i * 4 + 2], bmpal[i * 4 + 1], bmpal[i * 4 + 0], 255)
220   Цикл — for(uint32 i= clrPaletteCount; i < 256; i++)
222     Записывает в Palette[i] значение FColor(0, 0, 0, 255)
225   Объявляет — FColor* ImageColors = (FColor*)ImageData;
227   Цикл — for (int32 Y = 0; Y < Height; Y++)
229     Цикл — for (int32 X = 0; X < Width; X++)
231       Записывает в *ImageColors++ значение Palette[SrcPtr[X]]
234     Обновляет SrcPtr операцией += с SrcPtrDiff
237 Иначе
237   Если ( bmhdr->biBitCount==24)
239     Цикл — for (int32 Y = 0; Y < Height; Y++)
241       Объявляет — const uint8* SrcRowPtr = SrcPtr;
242       Цикл — for (int32 X = 0; X < Width; X++)
244         Записывает в *ImageData++ значение *SrcRowPtr++
245         Записывает в *ImageData++ значение *SrcRowPtr++
246         Записывает в *ImageData++ значение *SrcRowPtr++
247         Записывает в *ImageData++ значение 0xFF
250       Обновляет SrcPtr операцией += с SrcPtrDiff
253   Иначе
253     Если ( bmhdr->biBitCount==32 && bmhdr->biCompression == BCBI_RGB)
263       Объявляет — uint64 TotalA = 0;
264       Цикл — for (int32 Y = 0; Y < Height; Y++)
267         Объявляет — const uint8* SrcRowPtr = SrcPtr;
268         Цикл — for (int32 X = 0; X < Width; X++)
270           Записывает в *ImageData++ значение *SrcRowPtr++
271           Записывает в *ImageData++ значение *SrcRowPtr++
272           Записывает в *ImageData++ значение *SrcRowPtr++
273           Обновляет TotalA операцией += с *SrcRowPtr
274           Записывает в *ImageData++ значение *SrcRowPtr++
277         Обновляет SrcPtr операцией += с SrcPtrDiff
280       Если ( TotalA == 0 )
285         Записывает в ImageData значение RawData.GetData()
287         Цикл — for (int32 Y = 0; Y < Height; Y++)
289           Цикл — for (int32 X = 0; X < Width; X++)
291             Записывает в ImageData[3] значение 0xFF
292             Обновляет ImageData операцией += с 4
297     Иначе
297       Если ( bmhdr->biBitCount==16 && bmhdr->biCompression == BCBI_RGB)
301         Цикл — for (int32 Y = 0; Y < Height; Y++)
303           Цикл — for (int32 X = 0; X < Width; X++)
305             Объявляет — const uint32 SrcPixel = ((const uint16*)SrcPtr)[X];
309             Объявляет — uint32 r = (SrcPixel>>10)&0x1f;
309             Операция — ;
310             Объявляет — uint32 g = (SrcPixel>> 5)&0x1f;
311             Объявляет — uint32 b = (SrcPixel )&0x1f;
313             Записывает в *ImageData++ значение (uint8) ( (b<<3) | (b>>2) )
314             Записывает в *ImageData++ значение (uint8) ( (g<<3) | (g>>2) )
315             Записывает в *ImageData++ значение (uint8) ( (r<<3) | (r>>2) )
316             Записывает в *ImageData++ значение 0xFF
319           Обновляет SrcPtr операцией += с SrcPtrDiff
322       Иначе
322         Если ( ( bmhdr->biBitCount==16 || bmhdr->biBitCount==32 ) && ( bmhdr->biCompression == BCBI_BITFIELDS || bmhdr->biCompression == BCBI_ALPHABITFIELDS) )
329           Объявляет — const uint8 * bmhdrEnd;
330           Если ( ! SafeAdvancePointer(bmhdrEnd, (const uint8 *)bmhdr, BufferEnd, sizeof(FBitmapInfoHeader)) )
332             Вызывает UE_LOGF(LogImageWrapper, Error, "Bmp read would overrun buffer")
333             Возвращает false
339           Объявляет — const FBmiColorsMask* ColorMask = (FBmiColorsMask*)bmhdrEnd;
340           Если ( sizeof(FBmiColorsMask) > (BufferEnd - (const uint8 *)ColorMask) )
342             Вызывает UE_LOGF(LogImageWrapper, Error, "Bmp read would overrun buffer")
343             Возвращает false
348           Если (HeaderVersion >= EBitmapHeaderVersion::BHV_BITMAPV4HEADER)
350             Объявляет — const FBitmapInfoHeaderV4* bmhdrV4 = (FBitmapInfoHeaderV4*)bmhdr;
351             Если ( sizeof(FBitmapInfoHeaderV4) > (BufferEnd - (const uint8 *)bmhdrV4) )
353               Вызывает UE_LOGF(LogImageWrapper, Error, "Bmp read would overrun buffer")
354               Возвращает false
357             Если (bmhdrV4->biCSType != (uint32)EBitmapCSType::BCST_LCS_sRGB && bmhdrV4->biCSType != (uint32)EBitmapCSType::BCST_LCS_WINDOWS_COLOR_SPACE)
359               Вызывает UE_LOGF(LogImageWrapper, Warning, "BMP uses an unsupported custom color space definition, sRGB color space will be used instead.")
366           Объявляет — uint32 RGBAMask[4];
367           Объявляет — float MappingRatio[4];
368           Цикл — for (uint32 MaskIndex = 0; MaskIndex < 4; MaskIndex++)
370             Объявляет — uint32 Mask = RGBAMask[MaskIndex] = ColorMask->RGBAMask[MaskIndex];
371             Если ( Mask == 0 )
373               Записывает в MappingRatio[MaskIndex] значение 0
375             Иначе
378               Объявляет — int32 TrailingBits = FMath::CountTrailingZeros(Mask);
379               Объявляет — int32 NumberOfBits = 32 - (TrailingBits + FMath::CountLeadingZeros(Mask));
380               Вызывает check( NumberOfBits > 0 )
385               Записывает в MappingRatio[MaskIndex] значение ldexpf( (255.f / ((1ULL<<NumberOfBits) - 1) ) , -TrailingBits )
390           Объявляет — const bool bHasAlphaChannel = RGBAMask[3] != 0 && HeaderVersion >= EBitmapHeaderVersion::BHV_BITMAPV4HEADER;
391           Если ( bmhdr->biSize == 56 && RGBAMask[3] != 0 )
397             Вызывает UE_LOGF(LogImageWrapper, Display, "Adobe 56-byte header might have alpha but we ignore it %08X", RGBAMask[3])
400           Объявляет — float AlphaBias = 0.5f;
401           Если ( ! bHasAlphaChannel )
403             Записывает в RGBAMask[3] значение 0
404             Записывает в MappingRatio[3] значение 0.f
405             Записывает в AlphaBias значение 255.f
408           Если ( bmhdr->biBitCount == 32 )
410             Цикл — for (int32 Y = 0; Y < Height; Y++)
412               Цикл — for (int32 X = 0; X < Width; X++)
414                 Объявляет — const uint32 SrcPixel = ((const uint32*)SrcPtr)[X];
418                 Записывает в *ImageData++ значение (uint8) ((SrcPixel & RGBAMask[2]) * MappingRatio[2] + 0.5f)
419                 Записывает в *ImageData++ значение (uint8) ((SrcPixel & RGBAMask[1]) * MappingRatio[1] + 0.5f)
420                 Записывает в *ImageData++ значение (uint8) ((SrcPixel & RGBAMask[0]) * MappingRatio[0] + 0.5f)
421                 Записывает в *ImageData++ значение (uint8) ((SrcPixel & RGBAMask[3]) * MappingRatio[3] + AlphaBias)
424               Обновляет SrcPtr операцией += с SrcPtrDiff
427           Иначе
430             Вызывает check( bmhdr->biBitCount == 16 )
432             Цикл — for (int32 Y = 0; Y < Height; Y++)
434               Цикл — for (int32 X = 0; X < Width; X++)
436                 Объявляет — const uint32 SrcPixel = ((const uint16*)SrcPtr)[X];
440                 Записывает в *ImageData++ значение (uint8) ((SrcPixel & RGBAMask[2]) * MappingRatio[2] + 0.5f)
441                 Записывает в *ImageData++ значение (uint8) ((SrcPixel & RGBAMask[1]) * MappingRatio[1] + 0.5f)
442                 Записывает в *ImageData++ значение (uint8) ((SrcPixel & RGBAMask[0]) * MappingRatio[0] + 0.5f)
443                 Записывает в *ImageData++ значение (uint8) ((SrcPixel & RGBAMask[3]) * MappingRatio[3] + AlphaBias)
446               Обновляет SrcPtr операцией += с SrcPtrDiff
450         Иначе
452           Вызывает UE_LOGF(LogImageWrapper, Error, "BMP uses an unsupported format (planes=%i, bitcount=%i, compression=%i)", bmhdr->biPlanes, bmhdr->biBitCount, bmhdr->biCompression)
454           Возвращает false
457 Возвращает true
```

<a id="sym-1441555"></a>

## FBmpImageWrapper::SetCompressed

Source/Runtime/ImageWrapper/Private/Formats/BmpImageWrapper.cpp, строка 461 · function

```
bool FBmpImageWrapper::SetCompressed(const void * InCompressedData,int64 InCompressedSize)
```

AST · строки 461–480

```
463 Объявляет — bool bResult = FImageWrapperBase::SetCompressed(InCompressedData, InCompressedSize);
465 Записывает в bResult значение bResult && (bHasHeader ? LoadBMPHeader() : LoadBMPInfoHeader(0))
467 Если ( ! bResult )
469   Вызывает CompressedData.Reset()
470   Возвращает false
473 Если ( ! FImageCoreUtils::IsImageImportPossible(Width,Height) )
475   Вызывает SetError(TEXT("Image dimensions are not possible to import"))
476   Возвращает false
479 Возвращает bResult
```

<a id="sym-1441556"></a>

## FBmpImageWrapper::LoadBMPHeader

Source/Runtime/ImageWrapper/Private/Formats/BmpImageWrapper.cpp, строка 483 · function

```
bool FBmpImageWrapper::LoadBMPHeader()
```

AST · строки 483–499

```
485 Если ( CompressedData.Num() < sizeof(FBitmapInfoHeader) + sizeof(FBitmapFileHeader) )
487   Вызывает UE_LOGF(LogImageWrapper, Error, "Bmp read would overrun buffer")
488   Возвращает false
491 Объявляет — const FBitmapInfoHeader* bmhdr = (FBitmapInfoHeader *)(CompressedData.GetData() + sizeof(FBitmapFileHeader));
492 Если ((CompressedData.Num() >= sizeof(FBitmapFileHeader) + sizeof(FBitmapInfoHeader)) && CompressedData.GetData()[0] == 'B' && CompressedData.GetData()[1] == 'M')
494   Возвращает LoadBMPInfoHeader(sizeof(FBitmapFileHeader))
497 Вызывает UE_LOGF(LogImageWrapper, Error, "Bmp header invalid")
498 Возвращает false
```

<a id="sym-1441557"></a>

## FBmpImageWrapper::LoadBMPInfoHeader

Source/Runtime/ImageWrapper/Private/Formats/BmpImageWrapper.cpp, строка 502 · function

```
bool FBmpImageWrapper::LoadBMPInfoHeader(int64 HeaderOffset)
```

AST · строки 502–543

```
504 Если ( CompressedData.Num() < HeaderOffset+(int64)sizeof(FBitmapInfoHeader) )
506   Вызывает UE_LOGF(LogImageWrapper, Error, "Bmp read would overrun buffer")
507   Возвращает false
510 Объявляет — const FBitmapInfoHeader* bmhdr = (FBitmapInfoHeader *)(CompressedData.GetData() + HeaderOffset);
512 Если (bmhdr->biCompression != BCBI_RGB && bmhdr->biCompression != BCBI_BITFIELDS && bmhdr->biCompression != BCBI_ALPHABITFIELDS)
514   Вызывает UE_LOGF(LogImageWrapper, Error, "RLE compression of BMP images not supported")
515   Возвращает false
518 Если (bmhdr->biPlanes==1 && (bmhdr->biBitCount==8 || bmhdr->biBitCount==16 || bmhdr->biBitCount==24 || bmhdr->biBitCount==32))
521   Записывает в Width значение bmhdr->biWidth
522   Записывает в Height значение FMath::Abs(bmhdr->biHeight)
523   Если ( bHalfHeight )
525     Обновляет Height операцией /= с 2
527   Записывает в Format значение ERGBFormat::BGRA
528   Записывает в BitDepth значение 8
530   Если ( ! BmpDimensionIsValid(Width) || ! BmpDimensionIsValid(Height) )
532     Вызывает UE_LOGF(LogImageWrapper, Error, "Bmp dimensions invalid")
533     Возвращает false
536   Возвращает true
538 Иначе
540   Вызывает UE_LOGF(LogImageWrapper, Error, "BMP uses an unsupported format (planes = %i, bitcount = %i)", bmhdr->biPlanes, bmhdr->biBitCount)
541   Возвращает false
```

<a id="sym-1441558"></a>

## FBmpImageWrapper::CanSetRawFormat

Source/Runtime/ImageWrapper/Private/Formats/BmpImageWrapper.cpp, строка 545 · function

```
bool FBmpImageWrapper::CanSetRawFormat(const ERGBFormat InFormat,const int32 InBitDepth) const
```

AST · строки 545–548

```
547 Возвращает ((InFormat == ERGBFormat::BGRA || InFormat == ERGBFormat::Gray) && InBitDepth == 8)
```

<a id="sym-1441559"></a>

## FBmpImageWrapper::GetSupportedRawFormat

Source/Runtime/ImageWrapper/Private/Formats/BmpImageWrapper.cpp, строка 550 · function

```
ERawImageFormat::Type FBmpImageWrapper::GetSupportedRawFormat(const ERawImageFormat::Type InFormat) const
```

AST · строки 550–570

```
552 Выбор ветви — switch(InFormat)
554   Ветка ERawImageFormat::G8
555   Ветка ERawImageFormat::BGRA8
556     Возвращает InFormat
557   Ветка ERawImageFormat::G16
558     Возвращает ERawImageFormat::G8
559   Ветка ERawImageFormat::BGRE8
560   Ветка ERawImageFormat::RGBA16
561   Ветка ERawImageFormat::RGBA16F
562   Ветка ERawImageFormat::RGBA32F
563   Ветка ERawImageFormat::R16F
564   Ветка ERawImageFormat::R32F
565     Возвращает ERawImageFormat::BGRA8
566   Ветка default
567     Вызывает check(0)
568     Возвращает ERawImageFormat::BGRA8
569 Операция — ;
```

<a id="sym-1441560"></a>

## FBmpImageWrapper::Compress

Source/Runtime/ImageWrapper/Private/Formats/BmpImageWrapper.cpp, строка 573 · function

```
void FBmpImageWrapper::Compress(int32 Quality)
```

AST с фрагментами · строки 573–787

```
575 Вызывает check( Format == ERGBFormat::BGRA || Format == ERGBFormat::Gray )
576 Вызывает check( BitDepth == 8 )
578 Вызывает check( BmpDimensionIsValid(Width) )
579 Вызывает check( BmpDimensionIsValid(Height) )
583 Объявляет — int64 NumPixels = Width*(int64)Height;
584 Объявляет — int64 RawDataSize = RawData.Num();
586 Объявляет — int RawBytesPerPel = (Format == ERGBFormat::BGRA) ? 4 : 1;
588 Вызывает check( RawDataSize == NumPixels*RawBytesPerPel )
590 Объявляет — int OutputBytesPerPel = RawBytesPerPel;
592 Если ( RawBytesPerPel == 4 )
596   Объявляет — const FColor * RawColors = (const FColor *)RawData.GetData();
597   Объявляет — bool bHasAnyAlpha = false;
598   Цикл — for(int64 i=0;i<NumPixels;i++)
600     Если ( RawColors[i].A != 255 )
602       Записывает в bHasAnyAlpha значение true
603       Выходит из ближайшего цикла или switch — break;
607   Если ( ! bHasAnyAlpha )
609     Записывает в OutputBytesPerPel значение 3
613 Объявляет — bool bWritePal = (RawBytesPerPel == 1);
615 Объявляет — int OutputRowBytes = (Width*OutputBytesPerPel + 3)&(~3);
616 Объявляет — int OutputPalBytes = bWritePal ? 1024 : 0;
617 Объявляет — int64 OutputImageBytes = OutputRowBytes * Height;
619 Вызывает CompressedData.Empty( OutputImageBytes + OutputPalBytes + 1024 )
626 Ветка препроцессора — #if PLATFORM_SUPPORTS_PRAGMA_PACK
627   Операция — #pragma pack (push,1)
629 Объявляет — struct BITMAPFILEHEADER { uint16 bfType GCC_PACK(1); uint32 bfSize GCC_PACK(1); uint16 bfReserved1 GCC_PACK(1); uint16 bfReserved2 GCC_PACK(1); uint32 bfOffBits GCC_PACK(1); } FH = { };
637 Объявляет — struct BITMAPINFOHEADER { uint32 biSize GCC_PACK(1); int32 biWidth GCC_PACK(1); int32 biHeight GCC_PACK(1); uint16 biPlanes GCC_PACK(1); uint16 biBitCount GCC_PACK(1); uint32 biCompression GCC_PACK(1); uint32 biSizeImage GCC_PACK(1); int32 biXPelsPerMeter GCC_PACK(1); int32 biYPelsPerMeter GCC_PACK(1); uint32 biClrUsed GCC_PACK(1); uint32 biClrImportant GCC_PACK(1); } IH = { };
651 Объявляет — struct BITMAPV4HEADER { uint32 bV4RedMask GCC_PACK(1); uint32 bV4GreenMask GCC_PACK(1); uint32 bV4BlueMask GCC_PACK(1); uint32 bV4AlphaMask GCC_PACK(1); uint32 bV4CSType GCC_PACK(1); uint32 bV4EndpointR[3] GCC_PACK(1); uint32 bV4EndpointG[3] GCC_PACK(1); uint32 bV4EndpointB[3] GCC_PACK(1); uint32 bV4GammaRed GCC_PACK(1); uint32 bV4GammaGreen GCC_PACK(1); uint32 bV4GammaBlue GCC_PACK(1); } IHV4 = { };
665 Ветка препроцессора — #if PLATFORM_SUPPORTS_PRAGMA_PACK
666   Операция — #pragma pack (pop)
669 Объявляет — bool bInWriteAlpha = ( OutputBytesPerPel == 4 );
670 Объявляет — uint32 InfoHeaderSize = sizeof(BITMAPINFOHEADER) + (bInWriteAlpha ? sizeof(BITMAPV4HEADER) : 0);
673 Записывает в FH.bfType значение INTEL_ORDER16((uint16) ('B' + 256*'M'))
674 Записывает в FH.bfSize значение INTEL_ORDER32((uint32) (sizeof(BITMAPFILEHEADER) + InfoHeaderSize + OutputImageBytes + OutputPalBytes))
675 Записывает в FH.bfOffBits значение INTEL_ORDER32((uint32) (sizeof(BITMAPFILEHEADER) + InfoHeaderSize))
676 Вызывает CompressedData.Append( (const uint8 *) &FH, sizeof(FH) )
679 Записывает в IH.biSize значение INTEL_ORDER32((uint32) InfoHeaderSize)
680 Записывает в IH.biWidth значение INTEL_ORDER32((uint32) Width)
681 Записывает в IH.biHeight значение INTEL_ORDER32((uint32) Height)
682 Записывает в IH.biPlanes значение INTEL_ORDER16((uint16) 1)
683 Записывает в IH.biBitCount значение INTEL_ORDER16((uint16) OutputBytesPerPel * 8)
684 Если (bInWriteAlpha)
686   Записывает в IH.biCompression значение INTEL_ORDER32((uint32) 3)
688 Иначе
690   Записывает в IH.biCompression значение INTEL_ORDER32((uint32) 0)
692 Записывает в IH.biSizeImage значение INTEL_ORDER32((uint32) OutputImageBytes)
693 Если ( bWritePal )
695   Записывает в IH.biClrUsed значение INTEL_ORDER32((uint32) 256)
696   Записывает в IH.biClrImportant значение INTEL_ORDER32((uint32) 256)
698 Вызывает CompressedData.Append( (const uint8 *) &IH, sizeof(IH) )
701 Если (bInWriteAlpha)
703   Записывает в IHV4.bV4RedMask значение INTEL_ORDER32((uint32) 0x00ff0000)
704   Записывает в IHV4.bV4GreenMask значение INTEL_ORDER32((uint32) 0x0000ff00)
705   Записывает в IHV4.bV4BlueMask значение INTEL_ORDER32((uint32) 0x000000ff)
706   Записывает в IHV4.bV4AlphaMask значение INTEL_ORDER32((uint32) 0xff000000)
707   Записывает в IHV4.bV4CSType значение INTEL_ORDER32((uint32) 'Win ')
708   Вызывает CompressedData.Append( (const uint8 *) &IHV4, sizeof(IHV4) )
712 Если ( bWritePal )
715   Объявляет — FColor Palette[256];
717   Цикл — for(int i=0;i<256;i++)
719     Записывает в Palette[i] значение FColor(i,i,i,255)
722   Вызывает check( sizeof(Palette) == OutputPalBytes )
723   Вызывает CompressedData.Append( (const uint8 *)Palette,1024 )
726 Объявляет — int64 HeaderBytes = CompressedData.Num();
727 Вызывает CompressedData.SetNum( HeaderBytes + OutputImageBytes )
728 Объявляет — uint8 * PayloadPtr = CompressedData.GetData() + HeaderBytes;
730 Объявляет — int OutputRowPadBytes = OutputRowBytes - Width*OutputBytesPerPel;
731 Вызывает check( OutputRowPadBytes < 4 )
734 Выбор ветви — switch(OutputBytesPerPel)
736   Ветка 1
738     Объявляет — const uint8 * RawPtr = RawData.GetData();
739     Цикл — for(int y=Height-1;y>=0;y--)
741       Вызывает memcpy(PayloadPtr,RawPtr + y * Width,Width)
742       Обновляет PayloadPtr операцией += с Width
743       Вызывает memset(PayloadPtr,0,OutputRowPadBytes)
744       Обновляет PayloadPtr операцией += с OutputRowPadBytes
746     Выходит из ближайшего цикла или switch — break;
749   Ветка 3
751     Объявляет — const FColor * RawColors = (const FColor *) RawData.GetData();
752     Цикл — for(int y=Height-1;y>=0;y--)
754       Объявляет — const FColor * RawRow = RawColors + y * Width;
755       Цикл — for(int x=0;x<Width;x++)
757         Записывает в *PayloadPtr++ значение RawRow[x].B
758         Записывает в *PayloadPtr++ значение RawRow[x].G
759         Записывает в *PayloadPtr++ значение RawRow[x].R
761       Вызывает memset(PayloadPtr,0,OutputRowPadBytes)
762       Обновляет PayloadPtr операцией += с OutputRowPadBytes
764     Выходит из ближайшего цикла или switch — break;
767   Ветка 4
769     Вызывает check( OutputRowBytes == Width * 4 )
770     Вызывает check( OutputRowPadBytes == 0 )
772     Объявляет — const uint8 * RawPtr = RawData.GetData();
773     Цикл — for(int y=Height-1;y>=0;y--)
775       Вызывает memcpy(PayloadPtr,RawPtr + y * OutputRowBytes,OutputRowBytes)
776       Обновляет PayloadPtr операцией += с OutputRowBytes
778     Выходит из ближайшего цикла или switch — break;
781   Ветка default
782     Вызывает check(0)
783     Выходит из ближайшего цикла или switch — break;
786 Вызывает check( PayloadPtr == CompressedData.GetData() + CompressedData.Num() )
```

<a id="sym-1441561"></a>

## FBmpImageWrapper::FBmpImageWrapper

Source/Runtime/ImageWrapper/Private/Formats/BmpImageWrapper.h, строка 18 · prototype

```
FBmpImageWrapper::FBmpImageWrapper(bool bInHasHeader=true,bool bInHalfHeight=false)
```

[Разбор связанной реализации](symbols-1442.md#sym-1441551)

Комментарий исходника

```
Default Constructor.
```

<a id="sym-1441562"></a>

## FBmpImageWrapper::UncompressBMPData

Source/Runtime/ImageWrapper/Private/Formats/BmpImageWrapper.h, строка 23 · prototype

```
bool FBmpImageWrapper::UncompressBMPData(const ERGBFormat InFormat,const int32 InBitDepth)
```

[Разбор связанной реализации](symbols-1442.md#sym-1441554)

Комментарий исходника

```
Helper function used to uncompress BMP data from a buffer
```

<a id="sym-1441563"></a>

## FBmpImageWrapper::LoadBMPHeader

Source/Runtime/ImageWrapper/Private/Formats/BmpImageWrapper.h, строка 30 · prototype

```
bool FBmpImageWrapper::LoadBMPHeader()
```

[Разбор связанной реализации](symbols-1442.md#sym-1441556)

Комментарий исходника

```
Load the header information, returns true if successful.

@return true if successful
```

<a id="sym-1441564"></a>

## FBmpImageWrapper::LoadBMPInfoHeader

Source/Runtime/ImageWrapper/Private/Formats/BmpImageWrapper.h, строка 37 · prototype

```
bool FBmpImageWrapper::LoadBMPInfoHeader(int64 HeaderOffset)
```

[Разбор связанной реализации](symbols-1442.md#sym-1441557)

Комментарий исходника

```
Load the sub-header information, returns true if successful.

@return true if successful
```

<a id="sym-1441565"></a>

## FBmpImageWrapper::Compress

Source/Runtime/ImageWrapper/Private/Formats/BmpImageWrapper.h, строка 43 · prototype

```
void FBmpImageWrapper::Compress(int32 Quality)
```

[Разбор связанной реализации](symbols-1442.md#sym-1441560)

<a id="sym-1441566"></a>

## FBmpImageWrapper::Uncompress

Source/Runtime/ImageWrapper/Private/Formats/BmpImageWrapper.h, строка 44 · prototype

```
void FBmpImageWrapper::Uncompress(const ERGBFormat InFormat,int32 InBitDepth)
```

[Разбор связанной реализации](symbols-1442.md#sym-1441552)

<a id="sym-1441567"></a>

## FBmpImageWrapper::SetCompressed

Source/Runtime/ImageWrapper/Private/Formats/BmpImageWrapper.h, строка 45 · prototype

```
bool FBmpImageWrapper::SetCompressed(const void * InCompressedData,int64 InCompressedSize)
```

[Разбор связанной реализации](symbols-1442.md#sym-1441555)

<a id="sym-1441568"></a>

## FBmpImageWrapper::CanSetRawFormat

Source/Runtime/ImageWrapper/Private/Formats/BmpImageWrapper.h, строка 47 · prototype

```
bool FBmpImageWrapper::CanSetRawFormat(const ERGBFormat InFormat,const int32 InBitDepth) const
```

[Разбор связанной реализации](symbols-1442.md#sym-1441558)

<a id="sym-1441569"></a>

## FBmpImageWrapper::GetSupportedRawFormat

Source/Runtime/ImageWrapper/Private/Formats/BmpImageWrapper.h, строка 48 · prototype

```
ERawImageFormat::Type FBmpImageWrapper::GetSupportedRawFormat(const ERawImageFormat::Type InFormat) const
```

[Разбор связанной реализации](symbols-1442.md#sym-1441559)

<a id="sym-1441570"></a>

## FDdsImageWrapper::Reset

Source/Runtime/ImageWrapper/Private/Formats/DdsImageWrapper.cpp, строка 7 · function

```
void FDdsImageWrapper::Reset()
```

AST · строки 7–12

```
9 Вызывает Super::Reset()
11 Вызывает FreeDDS()
```

<a id="sym-1441571"></a>

## FDdsImageWrapper::Compress

Source/Runtime/ImageWrapper/Private/Formats/DdsImageWrapper.cpp, строка 14 · function

```
void FDdsImageWrapper::Compress(int32 Quality)
```

AST · строки 14–107

```
16 Вызывает CompressedData.Reset()
17 Вызывает FreeDDS()
19 Объявляет — bool bIsExactMatch;
20 Объявляет — ERawImageFormat::Type RawImageFormat = GetClosestRawImageFormat(&bIsExactMatch);
21 Если ( RawImageFormat == ERawImageFormat::Invalid )
24   Вызывает SetError(TEXT("Format not supported"))
25   Вызывает check( CompressedData.IsEmpty() )
26   Завершает вызов без значения
30 Объявляет — EGammaSpace GammaSpace = ERawImageFormat::GetDefaultGammaSpace(RawImageFormat);
38 Объявляет — FImageView RawImage(RawData.GetData(),Width,Height,1,RawImageFormat,GammaSpace);
39 Объявляет — FImage TempImage;
41 Если ( ! bIsExactMatch )
45   Выбор ветви — switch(Format)
47     Ветка ERGBFormat::RGBA
50       Вызывает check( BitDepth == 8 )
51       Вызывает check( RawImageFormat == ERawImageFormat::BGRA8 )
52       Вызывает FImageCore::CopyImageRGBABGRA(RawImage, RawImage )
53       Выходит из ближайшего цикла или switch — break;
56     Ветка ERGBFormat::BGRA
59       Вызывает check( BitDepth == 16 )
60       Вызывает check( RawImageFormat == ERawImageFormat::RGBA16 )
61       Вызывает FImageCore::CopyImageRGBABGRA(RawImage, RawImage )
62       Выходит из ближайшего цикла или switch — break;
65     Ветка ERGBFormat::GrayF
68       Вызывает check( BitDepth == 32 )
69       Вызывает check( RawImageFormat == ERawImageFormat::RGBA32F )
70       Объявляет — const float * Src = (const float *)RawImage.RawData;
71       Объявляет — FLinearColor * Dst = (FLinearColor *)TempImage.RawData.GetData();
72       Объявляет — int64 NumPixels = RawImage.GetNumPixels();
73       Цикл — for(int64 i=0;i<NumPixels;i++)
75         Записывает в Dst[i] значение FLinearColor( Src[i],Src[i],Src[i],1.f )
77       Записывает в RawImage значение TempImage
78       Выходит из ближайшего цикла или switch — break;
81     Ветка default
82       Вызывает check(0)
83       Выходит из ближайшего цикла или switch — break;
89 Объявляет — UE::DDS::EDXGIFormat DXGIFormat = UE::DDS::DXGIFormatFromRawFormat(RawImage.Format,RawImage.GammaSpace);
91 Записывает в DDS значение UE::DDS::FDDSFile::CreateEmpty2D(Width,Height,1,DXGIFormat,0)
93 Вызывает DDS->FillMip(RawImage,0)
95 Объявляет — UE::DDS::EDDSError Error = DDS->WriteDDS(CompressedData);
97 Вызывает FreeDDS()
99 Если ( Error != UE::DDS::EDDSError::OK )
101   Вызывает SetError(TEXT("WriteDDS failed"))
102   Вызывает CompressedData.Empty()
103   Завершает вызов без значения
106 Завершает вызов без значения
```

<a id="sym-1441572"></a>

## FDdsImageWrapper::SetCompressed

Source/Runtime/ImageWrapper/Private/Formats/DdsImageWrapper.cpp, строка 109 · function

```
bool FDdsImageWrapper::SetCompressed(const void * InCompressedData,int64 InCompressedSize)
```

AST · строки 109–169

```
111 Вызывает Super::SetCompressed(InCompressedData,InCompressedSize)
112 Вызывает FreeDDS()
114 Объявляет — UE::DDS::EDDSError Error;
115 Записывает в DDS значение UE::DDS::FDDSFile::CreateFromDDSInMemory((const uint8 *)InCompressedData,InCompressedSize,&Error)
116 Если ( DDS == nullptr || Error != UE::DDS::EDDSError::OK )
118   Вызывает SetError(TEXT("CreateFromDDSInMemory failed"))
119   Вызывает RawData.Empty()
120   Вызывает FreeDDS()
121   Возвращает false
127 Вызывает DDS->ConvertRGBXtoRGBA()
129 Вызывает DDS->ConvertChannelOrder(UE::DDS::EChannelOrder::BGRA)
132 Объявляет — ERawImageFormat::Type RawImageFormat = UE::DDS::DXGIFormatGetClosestRawFormat(DDS->DXGIFormat);
133 Если ( RawImageFormat == ERawImageFormat::Invalid )
137   Вызывает SetError(TEXT("DDS DXGIFormat not supported"))
138   Вызывает RawData.Empty()
139   Вызывает FreeDDS()
140   Возвращает false
143 Если ( ! DDS->IsValidTexture2D() )
146   Вызывает SetError(TEXT("DDS is a complex 3d/cube/array image, only 2d DDS surfaces are supported here"))
148   Вызывает RawData.Empty()
149   Вызывает FreeDDS()
150   Возвращает false
157 Вызывает ConvertRawImageFormat(RawImageFormat, Format,BitDepth)
159 Записывает в Width значение DDS->Width
160 Записывает в Height значение DDS->Height
162 Если ( ! FImageCoreUtils::IsImageImportPossible(Width,Height) )
164   Вызывает SetError(TEXT("Image dimensions are not possible to import"))
165   Возвращает false
168 Возвращает true
```

<a id="sym-1441573"></a>

## FDdsImageWrapper::Uncompress

Source/Runtime/ImageWrapper/Private/Formats/DdsImageWrapper.cpp, строка 171 · function

```
void FDdsImageWrapper::Uncompress(const ERGBFormat InFormat,int32 InBitDepth)
```

AST · строки 171–194

```
173 Вызывает RawData.Reset()
175 Вызывает check( DDS != nullptr )
177 Вызывает check( InFormat == GetFormat() )
178 Вызывает check( InBitDepth == GetBitDepth() )
180 Объявляет — ERawImageFormat::Type RawImageFormat = UE::DDS::DXGIFormatGetClosestRawFormat(DDS->DXGIFormat);
183 Объявляет — FImage RawImage(Width,Height,RawImageFormat);
185 Если ( ! DDS->GetMipImage(RawImage,0) )
187   Вызывает SetError(TEXT("DDS GetMipImage failed"))
188   Вызывает FreeDDS()
189   Вызывает check( RawData.IsEmpty() )
190   Завершает вызов без значения
193 Записывает в RawData значение MoveTemp(RawImage.RawData)
```

<a id="sym-1441574"></a>

## FDdsImageWrapper::CanSetRawFormat

Source/Runtime/ImageWrapper/Private/Formats/DdsImageWrapper.cpp, строка 196 · function

```
bool FDdsImageWrapper::CanSetRawFormat(const ERGBFormat InFormat,const int32 InBitDepth) const
```

AST · строки 196–215

```
201 Объявляет — ERawImageFormat::Type RawImageFormat = ConvertRGBFormat(InFormat,InBitDepth,nullptr);
203 Объявляет — ERGBFormat OutFormat;
204 Объявляет — int OutBitDepth;
205 Вызывает ConvertRawImageFormat(RawImageFormat, OutFormat,OutBitDepth)
207 Если ( InFormat == OutFormat && InBitDepth == OutBitDepth )
209   Возвращает true
211 Иначе
213   Возвращает false
```

<a id="sym-1441575"></a>

## FDdsImageWrapper::GetSupportedRawFormat

Source/Runtime/ImageWrapper/Private/Formats/DdsImageWrapper.cpp, строка 217 · function

```
ERawImageFormat::Type FDdsImageWrapper::GetSupportedRawFormat(const ERawImageFormat::Type InFormat) const
```

AST · строки 217–221

```
220 Возвращает InFormat
```

<a id="sym-1441576"></a>

## FDdsImageWrapper::FDdsImageWrapper

Source/Runtime/ImageWrapper/Private/Formats/DdsImageWrapper.h, строка 17 · function

```
FDdsImageWrapper::FDdsImageWrapper()
```

AST · строки 17–19

```
18 Пустое тело функции.
```

<a id="sym-1441577"></a>

## FDdsImageWrapper::~FDdsImageWrapper

Source/Runtime/ImageWrapper/Private/Formats/DdsImageWrapper.h, строка 20 · function

```
FDdsImageWrapper::~FDdsImageWrapper()
```

Передаёт управление FreeDDS без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 20–23

```
22 Вызывает FreeDDS()
```

<a id="sym-1441578"></a>

## FDdsImageWrapper::FreeDDS

Source/Runtime/ImageWrapper/Private/Formats/DdsImageWrapper.h, строка 25 · function

```
void FDdsImageWrapper::FreeDDS()
```

AST · строки 25–32

```
27 Если ( DDS != nullptr )
29   Операция — delete DDS
30   Записывает в DDS значение nullptr
```

<a id="sym-1441579"></a>

## FDdsImageWrapper::Reset

Source/Runtime/ImageWrapper/Private/Formats/DdsImageWrapper.h, строка 38 · prototype

```
void FDdsImageWrapper::Reset()
```

[Разбор связанной реализации](symbols-1442.md#sym-1441570)

<a id="sym-1441580"></a>

## FDdsImageWrapper::Compress

Source/Runtime/ImageWrapper/Private/Formats/DdsImageWrapper.h, строка 40 · prototype

```
void FDdsImageWrapper::Compress(int32 Quality)
```

[Разбор связанной реализации](symbols-1442.md#sym-1441571)

<a id="sym-1441581"></a>

## FDdsImageWrapper::SetCompressed

Source/Runtime/ImageWrapper/Private/Formats/DdsImageWrapper.h, строка 41 · prototype

```
bool FDdsImageWrapper::SetCompressed(const void * InCompressedData,int64 InCompressedSize)
```

[Разбор связанной реализации](symbols-1442.md#sym-1441572)

<a id="sym-1441582"></a>

## FDdsImageWrapper::Uncompress

Source/Runtime/ImageWrapper/Private/Formats/DdsImageWrapper.h, строка 42 · prototype

```
void FDdsImageWrapper::Uncompress(const ERGBFormat InFormat,int32 InBitDepth)
```

[Разбор связанной реализации](symbols-1442.md#sym-1441573)

<a id="sym-1441583"></a>

## FDdsImageWrapper::CanSetRawFormat

Source/Runtime/ImageWrapper/Private/Formats/DdsImageWrapper.h, строка 44 · prototype

```
bool FDdsImageWrapper::CanSetRawFormat(const ERGBFormat InFormat,const int32 InBitDepth) const
```

[Разбор связанной реализации](symbols-1442.md#sym-1441574)

<a id="sym-1441584"></a>

## FDdsImageWrapper::GetSupportedRawFormat

Source/Runtime/ImageWrapper/Private/Formats/DdsImageWrapper.h, строка 45 · prototype

```
ERawImageFormat::Type FDdsImageWrapper::GetSupportedRawFormat(const ERawImageFormat::Type InFormat) const
```

[Разбор связанной реализации](symbols-1442.md#sym-1441575)

<a id="sym-1441585"></a>

## FExrImageWrapper::FExrImageWrapper

Source/Runtime/ImageWrapper/Private/Formats/ExrImageWrapper.cpp, строка 15 · function

```
FExrImageWrapper::FExrImageWrapper()
```

Внешние ветви препроцессора по исходному тексту

```
#if WITH_UNREALEXR
```

AST · строки 15–18

```
16 Инициализирует — : FImageWrapperBase()
17 Пустое тело функции.
```

<a id="sym-1441586"></a>

## FMemFileOut::FMemFileOut

Source/Runtime/ImageWrapper/Private/Formats/ExrImageWrapper.cpp, строка 28 · function

```
FMemFileOut::FMemFileOut(const char fileName[])
```

AST · строки 28–32

```
28 Инициализирует — : Imf::OStream(fileName), Pos(0)
31 Пустое тело функции.
```

<a id="sym-1441587"></a>

## FMemFileOut::write

Source/Runtime/ImageWrapper/Private/Formats/ExrImageWrapper.cpp, строка 35 · function

```
void FMemFileOut::write(const char c[],int32 InN)
```

AST · строки 35–49

```
37 Объявляет — int64 SrcN = (int64)InN;
38 Объявляет — int64 DestPost = Pos + SrcN;
39 Если (DestPost > Data.Num())
41   Вызывает Data.AddUninitialized(FMath::Max(Data.Num() * 2, DestPost) - Data.Num())
44 Цикл — for (int64 i = 0; i < SrcN; ++i)
46   Записывает в Data[Pos + i] значение c[i]
48 Обновляет Pos операцией += с SrcN
```

<a id="sym-1441588"></a>

## FMemFileOut::tellp

Source/Runtime/ImageWrapper/Private/Formats/ExrImageWrapper.cpp, строка 59 · function

```
uint64_t FMemFileOut::tellp()
```

AST · строки 59–62

```
61 Возвращает Pos
```

<a id="sym-1441589"></a>

## FMemFileOut::seekp

Source/Runtime/ImageWrapper/Private/Formats/ExrImageWrapper.cpp, строка 70 · function

```
void FMemFileOut::seekp(uint64_t pos)
```

Выполняет присваивание Pos из pos. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 70–73

```
72 Записывает в Pos значение pos
```

<a id="sym-1441590"></a>

## FMemFileIn::FMemFileIn

Source/Runtime/ImageWrapper/Private/Formats/ExrImageWrapper.cpp, строка 89 · function

```
FMemFileIn::FMemFileIn(const void * InData,int64 InSize)
```

AST · строки 89–104

```
90 Инициализирует — : Imf::IStream("") , Data((const char *)InData) , Size(InSize) , Pos(0)
96 Если (InSize < 0)
98   Записывает в Size значение 0
102   Выбрасывает исключение — throw std::exception();
```

<a id="sym-1441591"></a>

## FMemFileIn::read

Source/Runtime/ImageWrapper/Private/Formats/ExrImageWrapper.cpp, строка 117 · function

```
bool FMemFileIn::read(char Out[],int32 Count)
```

AST · строки 117–141

```
122 Объявляет — FGuardedInt64 NextPosition = FGuardedInt64(Pos) + Count;
123 Если (Count < 0 || NextPosition.InvalidOrGreaterThan(Size))
127   Выбрасывает исключение — throw std::exception();
130 Вызывает memcpy(Out,Data+Pos,Count)
131 Обновляет Pos операцией += с Count
133 Если ( Pos == Size )
135   Возвращает false
137 Иначе
139   Возвращает true
```

<a id="sym-1441592"></a>

## FMemFileIn::tellg

Source/Runtime/ImageWrapper/Private/Formats/ExrImageWrapper.cpp, строка 149 · function

```
uint64_t FMemFileIn::tellg()
```

AST · строки 149–152

```
151 Возвращает Pos
```

<a id="sym-1441593"></a>

## FMemFileIn::seekg

Source/Runtime/ImageWrapper/Private/Formats/ExrImageWrapper.cpp, строка 159 · function

```
void FMemFileIn::seekg(uint64_t pos)
```

Выполняет присваивание Pos из pos. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 159–162

```
161 Записывает в Pos значение pos
```

<a id="sym-1441594"></a>

## FMemFileIn::size

Source/Runtime/ImageWrapper/Private/Formats/ExrImageWrapper.cpp, строка 164 · function

```
int64_t FMemFileIn::size()
```

AST · строки 164–168

```
167 Возвращает static_cast<int64_t>(Size)
```

<a id="sym-1441595"></a>

## GetChannelNames

Source/Runtime/ImageWrapper/Private/Formats/ExrImageWrapper.cpp, строка 184 · function

```
int32 GetChannelNames(ERGBFormat InRGBFormat,const char * const * & OutChannelNames)
```

AST · строки 184–213

```
186 Объявляет — int32 ChannelCount;
188 Выбор ветви — switch (InRGBFormat)
190   Ветка ERGBFormat::RGBA
191   Ветка ERGBFormat::RGBAF
192     Записывает в OutChannelNames значение cChannelNamesRGBA
193     Записывает в ChannelCount значение UE_ARRAY_COUNT(cChannelNamesRGBA)
194     Выходит из ближайшего цикла или switch — break;
196   Ветка ERGBFormat::BGRA
197     Записывает в OutChannelNames значение cChannelNamesBGRA
198     Записывает в ChannelCount значение UE_ARRAY_COUNT(cChannelNamesBGRA)
199     Выходит из ближайшего цикла или switch — break;
201   Ветка ERGBFormat::Gray
202   Ветка ERGBFormat::GrayF
203     Записывает в OutChannelNames значение cChannelNamesGray
204     Записывает в ChannelCount значение UE_ARRAY_COUNT(cChannelNamesGray)
205     Выходит из ближайшего цикла или switch — break;
207   Ветка default
208     Записывает в OutChannelNames значение nullptr
209     Записывает в ChannelCount значение 0
212 Возвращает ChannelCount
```

<a id="sym-1441596"></a>

## FExrImageWrapper::CanSetRawFormat

Source/Runtime/ImageWrapper/Private/Formats/ExrImageWrapper.cpp, строка 216 · function

```
bool FExrImageWrapper::CanSetRawFormat(const ERGBFormat InFormat,const int32 InBitDepth) const
```

Внешние ветви препроцессора по исходному тексту

```
#if WITH_UNREALEXR
```

AST · строки 216–221

```
220 Возвращает (InFormat == ERGBFormat::RGBAF || InFormat == ERGBFormat::GrayF) && (InBitDepth == 16 || InBitDepth == 32)
```

<a id="sym-1441597"></a>

## FExrImageWrapper::GetSupportedRawFormat

Source/Runtime/ImageWrapper/Private/Formats/ExrImageWrapper.cpp, строка 223 · function

```
ERawImageFormat::Type FExrImageWrapper::GetSupportedRawFormat(const ERawImageFormat::Type InFormat) const
```

Внешние ветви препроцессора по исходному тексту

```
#if WITH_UNREALEXR
```

AST · строки 223–244

```
225 Выбор ветви — switch(InFormat)
227   Ветка ERawImageFormat::RGBA16F
228   Ветка ERawImageFormat::RGBA32F
229   Ветка ERawImageFormat::R16F
230   Ветка ERawImageFormat::R32F
231     Возвращает InFormat
232   Ветка ERawImageFormat::G8
233     Возвращает ERawImageFormat::R16F
234   Ветка ERawImageFormat::BGRA8
235   Ветка ERawImageFormat::BGRE8
236     Возвращает ERawImageFormat::RGBA16F
237   Ветка ERawImageFormat::G16
238   Ветка ERawImageFormat::RGBA16
239     Возвращает ERawImageFormat::RGBA32F
240   Ветка default
241     Вызывает check(0)
242     Возвращает ERawImageFormat::BGRA8
```

<a id="sym-1441598"></a>

## FExrImageWrapper::SetCompressed

Source/Runtime/ImageWrapper/Private/Formats/ExrImageWrapper.cpp, строка 246 · function

```
bool FExrImageWrapper::SetCompressed(const void * InCompressedData,int64 InCompressedSize)
```

Внешние ветви препроцессора по исходному тексту

```
#if WITH_UNREALEXR
```

AST · строки 246–323

```
248 Вызывает check(InCompressedData)
249 Вызывает check(InCompressedSize > 0)
252 Вызывает FileChannelNames.Empty()
255 Если (InCompressedSize < sizeof(uint32) || *(uint32*)InCompressedData != Imf::MAGIC)
257   Возвращает false
260 Если (!FImageWrapperBase::SetCompressed(InCompressedData, InCompressedSize))
262   Возвращает false
266 Защищённый блок — try
268   Объявляет — FMemFileIn MemFile(CompressedData.GetData(), CompressedData.Num());
269   Объявляет — Imf::InputFile ImfFile(MemFile);
270   Объявляет — Imf::Header ImfHeader = ImfFile.header();
271   Объявляет — Imf::ChannelList ImfChannels = ImfHeader.channels();
272   Объявляет — Imath::Box2i ImfDataWindow = ImfHeader.dataWindow();
273   Записывает в Width значение ImfDataWindow.max.x - ImfDataWindow.min.x + 1
274   Записывает в Height значение ImfDataWindow.max.y - ImfDataWindow.min.y + 1
276   Объявляет — bool bHasOnlyHALFChannels = true;
277   Объявляет — int32 ChannelCount = 0;
279   Цикл — for (Imf::ChannelList::Iterator Iter = ImfChannels.begin(); Iter != ImfChannels.end(); ++Iter)
281     Операция — ++ChannelCount
283     Записывает в bHasOnlyHALFChannels значение bHasOnlyHALFChannels && Iter.channel().type == Imf::HALF
285     Вызывает FileChannelNames.Add( MakeUniqueCString(Iter.name()) )
288   Если ( ChannelCount == 0 )
290     Вызывает SetError( TEXT("EXR has no channels") )
291     Возвращает false
294   Записывает в BitDepth значение (ChannelCount && bHasOnlyHALFChannels) ? 16 : 32
299   Если (ChannelCount == 1 )
301     Записывает в Format значение ERGBFormat::GrayF
303   Иначе
305     Записывает в Format значение ERGBFormat::RGBAF
308   Обработчик исключения — catch (const std::exception& Exception)
310     Объявляет — TStringConversion<TStringConvert<char, TCHAR>> Convertor(Exception.what());
311     Вызывает UE_LOGF(LogImageWrapper, Error, "Cannot parse EXR image header: %ls", Convertor.Get())
312     Вызывает SetError(Convertor.Get())
313     Возвращает false
316 Если ( ! FImageCoreUtils::IsImageImportPossible(Width,Height) )
318   Вызывает SetError(TEXT("Image dimensions are not possible to import"))
319   Возвращает false
322 Возвращает true
```

<a id="sym-1441599"></a>

## FExrImageWrapper::Compress

Source/Runtime/ImageWrapper/Private/Formats/ExrImageWrapper.cpp, строка 325 · function

```
void FExrImageWrapper::Compress(int32 Quality)
```

Внешние ветви препроцессора по исходному тексту

```
#if WITH_UNREALEXR
```

AST · строки 325–426

```
327 Вызывает check(RawData.Num())
330 Если (CompressedData.Num())
332   Завершает вызов без значения
335 Объявляет — const double StartTime = FPlatformTime::Seconds();
337 Объявляет — Imf::PixelType ImfPixelType;
338 Объявляет — TArray64<uint8> ConvertedRawData;
339 Объявляет — bool bNeedsConversion = false;
341 Если (BitDepth == 8)
346   Вызывает ConvertedRawData.SetNumUninitialized(sizeof(FFloat16) * RawData.Num())
347   Объявляет — FFloat16* Output = reinterpret_cast<FFloat16*>(ConvertedRawData.GetData());
348   Цикл — for (int64 i = 0; i < RawData.Num(); ++i)
350     Записывает в Output[i] значение FFloat16(RawData[i] / 255.f)
352   Записывает в ImfPixelType значение Imf::HALF
353   Записывает в bNeedsConversion значение true
355 Иначе
357   Записывает в ImfPixelType значение (BitDepth == 16) ? Imf::HALF : Imf::FLOAT
360 Объявляет — const TArray64<uint8>& PixelData = bNeedsConversion ? ConvertedRawData : RawData;
362 Объявляет — const char* const* ChannelNames;
363 Объявляет — int32 ChannelCount = GetChannelNames(Format, ChannelNames);
364 Вызывает check((int64)ChannelCount * Width * Height * BitDepth == RawData.Num() * 8)
366 Объявляет — int32 BytesPerChannelPixel = (ImfPixelType == Imf::HALF) ? 2 : 4;
367 Объявляет — TArray<TArray64<uint8>> ChannelData;
368 Вызывает ChannelData.SetNum(ChannelCount)
370 Цикл — for (int32 c = 0; c < ChannelCount; ++c)
372   Вызывает ChannelData[c].SetNumUninitialized((int64)BytesPerChannelPixel * Width * Height)
376 Цикл — for (int64 OffsetNonInterleaved = 0, OffsetInterleaved = 0; OffsetInterleaved < PixelData.Num(); OffsetNonInterleaved += BytesPerChannelPixel)
378   Цикл — for (int32 c = 0; c < ChannelCount; ++c)
380     Цикл — for (int32 b = 0; b < BytesPerChannelPixel; ++b, ++OffsetInterleaved)
382       Записывает в ChannelData[c][OffsetNonInterleaved + b] значение PixelData[OffsetInterleaved]
387 Объявляет — Imf::Compression ImfCompression = (Quality == (int32)EImageCompressionQuality::Uncompressed) ? Imf::Compression::NO_COMPRESSION : Imf::Compression::ZIP_COMPRESSION;
388 Объявляет — Imf::Header ImfHeader(Width, Height, 1, Imath::V2f(0, 0), 1, Imf::LineOrder::INCREASING_Y, ImfCompression);
389 Объявляет — Imf::FrameBuffer ImfFrameBuffer;
391 Цикл — for (int32 c = 0; c < ChannelCount; ++c)
393   Вызывает ImfHeader.channels().insert(ChannelNames[c], Imf::Channel(ImfPixelType))
394   Вызывает ImfFrameBuffer.insert(ChannelNames[c], Imf::Slice(ImfPixelType, (char*)ChannelData[c].GetData(), BytesPerChannelPixel, (size_t)BytesPerChannelPixel * Width))
398 Объявляет — const UE::Color::FColorSpace& WCS = UE::Color::FColorSpace::GetWorking();
399 Объявляет — Imf::Chromaticities Chromaticities = { IMATH_NAMESPACE::V2f((float)WCS.GetRedChromaticity().X, (float)WCS.GetRedChromaticity().Y), IMATH_NAMESPACE::V2f((float)WCS.GetGreenChromaticity().X, (float)WCS.GetGreenChromaticity().Y), IMATH_NAMESPACE::V2f((float)WCS.GetBlueChromaticity().X, (float)WCS.GetBlueChromaticity().Y), IMATH_NAMESPACE::V2f((float)WCS.GetWhiteChromaticity().X, (float)WCS.GetWhiteChromaticity().Y), };
405 Вызывает Imf::addChromaticities(ImfHeader, Chromaticities)
407 Объявляет — FMemFileOut MemFile("");
408 Объявляет — int64 MemFileLength;
415 Объявляет — Imf::OutputFile ImfFile(MemFile, ImfHeader, FPlatformMisc::NumberOfCoresIncludingHyperthreads());
416 Вызывает ImfFile.setFrameBuffer(ImfFrameBuffer)
417 Вызывает ImfFile.writePixels(Height)
418 Записывает в MemFileLength значение MemFile.tellp()
421 Записывает в CompressedData значение MoveTemp(MemFile.Data)
422 Вызывает CompressedData.SetNum(MemFileLength)
424 Объявляет — const double DeltaTime = FPlatformTime::Seconds() - StartTime;
425 Вызывает UE_LOGF(LogImageWrapper, Verbose, "Compressed image in %.3f seconds", DeltaTime)
```

<a id="sym-1441600"></a>

## FExrImageWrapper::Uncompress

Source/Runtime/ImageWrapper/Private/Formats/ExrImageWrapper.cpp, строка 428 · function

```
void FExrImageWrapper::Uncompress(const ERGBFormat InFormat,const int32 InBitDepth)
```

AST · строки 428–673

```
430 Вызывает check(CompressedData.Num())
433 Если (RawData.Num() && InFormat == Format && InBitDepth == BitDepth)
435   Завершает вызов без значения
438 Объявляет — FString ErrorMessage;
440 Если (InBitDepth == 16 && (InFormat == ERGBFormat::RGBA || InFormat == ERGBFormat::Gray))
444   Объявляет — const TCHAR* FormatName = (InFormat == ERGBFormat::RGBA) ? TEXT("RGBA") : TEXT("Gray");
445   Записывает в ErrorMessage значение FString::Printf(TEXT("Usage of 16-bit ERGBFormat::%s raw format for decompressing float EXR channels is deprecated, please use ERGBFormat::%sF instead."), FormatName, FormatName)
447 Иначе
447   Если (InBitDepth != 16 && InBitDepth != 32)
449     Записывает в ErrorMessage значение TEXT("Unsupported bit depth, expected 16 or 32.")
451   Иначе
451     Если (InFormat != ERGBFormat::RGBAF && InFormat != ERGBFormat::GrayF)
454       Записывает в ErrorMessage значение TEXT("Unsupported RGB format, expected ERGBFormat::RGBAF or ERGBFormat::GrayF.")
457 Если (!ErrorMessage.IsEmpty())
459   Вызывает UE_LOGF(LogImageWrapper, Error, "Cannot decompress EXR image: %ls.", *ErrorMessage)
460   Вызывает SetError(*ErrorMessage)
461   Завершает вызов без значения
466 Объявляет — const char* ChannelNames[4] = { };
467 Объявляет — int32 ChannelCount;
468 Если ( InFormat == ERGBFormat::GrayF )
472   Вызывает check( FileChannelNames.Num() == 1 )
473   Записывает в ChannelNames[0] значение FileChannelNames[0].Get()
474   Записывает в ChannelCount значение 1
476 Иначе
478   Объявляет — const char * ChannelNamesDesiredChars = "RGBA";
479   Записывает в ChannelCount значение 4
485   Объявляет — TArray<const char *> FileChannelNamesUnused;
486   Цикл — for(int FileChannelNamesI=0;FileChannelNamesI<FileChannelNames.Num();FileChannelNamesI++)
488     Объявляет — const char * Str = FileChannelNames[FileChannelNamesI].Get();
489     Вызывает check( Str && *Str )
490     Объявляет — char LastChar = toupper( Str[ strlen(Str)-1 ] );
492     Цикл — for(int ChannelIndex=0;ChannelIndex<4;ChannelIndex++)
494       Объявляет — char DesiredChar = ChannelNamesDesiredChars[ChannelIndex];
495       Если ( LastChar == DesiredChar && ChannelNames[ChannelIndex] == nullptr )
497         Записывает в ChannelNames[ChannelIndex] значение Str
498         Записывает в Str значение nullptr
499         Выходит из ближайшего цикла или switch — break;
503     Если ( Str )
505       Вызывает FileChannelNamesUnused.Add( Str )
513   Цикл — for(int ChannelIndex=0;ChannelIndex<4;ChannelIndex++)
515     Если ( ChannelNames[ChannelIndex] )
517       Переходит к следующей итерации — continue;
520     Если ( ! FileChannelNamesUnused.IsEmpty() )
522       Записывает в ChannelNames[ChannelIndex] значение FileChannelNamesUnused.Pop(EAllowShrinking::No)
524     Иначе
529       Объявляет — const char * DefaultChannelNames[4] = { "default.R","default.G","default.B","default.A" };
533       Записывает в ChannelNames[ChannelIndex] значение DefaultChannelNames[ChannelIndex]
537   Вызывает UE_LOGF(LogImageWrapper, Verbose, "Reading EXR with Channel Names: %ls %ls %ls %ls", ANSI_TO_TCHAR(ChannelNames[0]), ANSI_TO_TCHAR(ChannelNames[1]), ANSI_TO_TCHAR(ChannelNames[2]), ANSI_TO_TCHAR(ChannelNames[3]))
544 Вызывает check(ChannelCount == 1 || ChannelCount == 4)
546 Объявляет — TArray<TArray64<uint8>> ChannelData;
547 Вызывает ChannelData.SetNum(ChannelCount)
549 Объявляет — Imf::PixelType ImfPixelType = (InBitDepth == 16) ? Imf::HALF : Imf::FLOAT;
550 Объявляет — int32 BytesPerChannelPixel = (ImfPixelType == Imf::HALF) ? 2 : 4;
553 Защищённый блок — try
555   Объявляет — Imf::FrameBuffer ImfFrameBuffer;
556   Объявляет — FMemFileIn MemFile(CompressedData.GetData(), CompressedData.Num());
557   Объявляет — Imf::InputFile ImfFile(MemFile);
558   Объявляет — Imf::Header ImfHeader = ImfFile.header();
559   Объявляет — Imath::Box2i ImfDataWindow = ImfHeader.dataWindow();
560   Цикл — for (int32 c = 0; c < ChannelCount; ++c)
562     Вызывает ChannelData[c].SetNumUninitialized((int64)BytesPerChannelPixel * Width * Height)
566     Объявляет — bool bIsAlphaChannel = false;
569     Если ( c == 3 )
572       Записывает в bIsAlphaChannel значение toupper( ChannelNames[c][ strlen(ChannelNames[c]) -1 ] ) == 'A'
574     Объявляет — double DefaultValue = bIsAlphaChannel ? 1.0 : 0.0;
576     Объявляет — int64 DataWindowOffset = (ImfDataWindow.min.x + ImfDataWindow.min.y * Width) * ((int64)BytesPerChannelPixel);
577     Вызывает check( (ImfDataWindow.max.x - ImfDataWindow.min.x + 1) == Width )
578     Вызывает check( (ImfDataWindow.max.y - ImfDataWindow.min.y + 1) == Height )
581     Объявляет — char* ChannelBase = (char*)((intptr_t)ChannelData[c].GetData() - DataWindowOffset);
583     Вызывает ImfFrameBuffer.insert(ChannelNames[c], Imf::Slice(ImfPixelType, ChannelBase, BytesPerChannelPixel, (size_t)BytesPerChannelPixel * Width, 1, 1, DefaultValue))
585   Вызывает ImfFile.setFrameBuffer(ImfFrameBuffer)
586   Вызывает ImfFile.readPixels(ImfDataWindow.min.y, ImfDataWindow.max.y)
588   Обработчик исключения — catch (const std::exception& Exception)
590     Объявляет — TStringConversion<TStringConvert<char, TCHAR>> Convertor(Exception.what());
591     Вызывает UE_LOGF(LogImageWrapper, Error, "Cannot decompress EXR image: %ls", Convertor.Get())
592     Вызывает SetError(Convertor.Get())
593     Завершает вызов без значения
597 Объявляет — int64 BytesPerChannel = (int64)BytesPerChannelPixel * Width * Height;
598 Вызывает RawData.SetNumUninitialized(BytesPerChannel * ChannelCount)
600 Объявляет — const uint8 * ChannelDataPointers[4];
601 Вызывает check(ChannelCount == 1 || ChannelCount == 4)
602 Цикл — for (int32 c = 0; c < ChannelCount; ++c)
604   Записывает в ChannelDataPointers[c] значение ChannelData[c].GetData()
607 Если ( InBitDepth == 16 )
609   Объявляет — FFloat16 * Out = (FFloat16 *)&RawData[0];
611   Цикл — for (int64 OffsetNonInterleaved = 0; OffsetNonInterleaved < BytesPerChannel; OffsetNonInterleaved += 2)
613     Цикл — for (int32 c = 0; c < ChannelCount; ++c)
615       Объявляет — const FFloat16 * In = (const FFloat16 *)&ChannelDataPointers[c][OffsetNonInterleaved];
617       Записывает в *Out значение In->GetClampedFinite()
622       Операция — Out++
626 Иначе
628   Вызывает check( InBitDepth == 32 )
630   Объявляет — float * Out = (float *)&RawData[0];
632   Цикл — for (int64 OffsetNonInterleaved = 0; OffsetNonInterleaved < BytesPerChannel; OffsetNonInterleaved += 4)
634     Цикл — for (int32 c = 0; c < ChannelCount; ++c)
636       Объявляет — const float * In = (const float *)&ChannelDataPointers[c][OffsetNonInterleaved];
638       Объявляет — float f = *In;
641       Если ( f >= -FLT_MAX && f <= FLT_MAX )
646       Иначе
646         Если ( f > FLT_MAX )
649           Записывает в f значение FLT_MAX
651         Иначе
651           Если ( f < -FLT_MAX )
654             Записывает в f значение -FLT_MAX
656           Иначе
659             Записывает в f значение 0.f
662       Записывает в *Out значение f
666       Операция — Out++
671 Записывает в Format значение InFormat
672 Записывает в BitDepth значение InBitDepth
```

<a id="sym-1441601"></a>

## FExrImageWrapper::FExrImageWrapper

Source/Runtime/ImageWrapper/Private/Formats/ExrImageWrapper.cpp, строка 677 · function

```
FExrImageWrapper::FExrImageWrapper()
```

Внешние ветви препроцессора по исходному тексту

```
#if WITH_UNREALEXR → #elif WITH_UNREALEXR_MINIMAL
```

AST · строки 677–680

```
678 Инициализирует — : FImageWrapperBase()
679 Пустое тело функции.
```

<a id="sym-1441602"></a>

## FExrImageWrapper::SetCompressed

Source/Runtime/ImageWrapper/Private/Formats/ExrImageWrapper.cpp, строка 682 · function

```
bool FExrImageWrapper::SetCompressed(const void * InCompressedData,int64 InCompressedSize)
```

Внешние ветви препроцессора по исходному тексту

```
#if WITH_UNREALEXR → #elif WITH_UNREALEXR_MINIMAL
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 682–685

```
684 Возвращает false
```

<a id="sym-1441603"></a>

## FExrImageWrapper::Compress

Source/Runtime/ImageWrapper/Private/Formats/ExrImageWrapper.cpp, строка 687 · function

```
void FExrImageWrapper::Compress(int32 Quality)
```

Внешние ветви препроцессора по исходному тексту

```
#if WITH_UNREALEXR → #elif WITH_UNREALEXR_MINIMAL
```

AST · строки 687–825

```
689 Вызывает check(RawData.Num())
692 Если (CompressedData.Num())
694   Завершает вызов без значения
697 Объявляет — const double StartTime = FPlatformTime::Seconds();
700 Вызывает check(BitDepth == 32)
701 Вызывает check(Format == ERGBFormat::RGBAF)
703 Объявляет — constexpr uint32 EXRHeaderSize = 313;
706 Объявляет — const uint32 LineOffsetTableSize = 8 * Height;
707 Объявляет — const uint64 TotalHeaderSize = EXRHeaderSize + LineOffsetTableSize;
710 Объявляет — const uint32 PerChannelStride = Width * sizeof(FFloat16);
713 Объявляет — const uint32 PixelDataRowSize = PerChannelStride * 3;
716 Объявляет — const uint32 FullDataRowSize = 2 * sizeof(uint32) + PixelDataRowSize;
719 Объявляет — uint32 CompressedDataReservedSize = TotalHeaderSize + Height * FullDataRowSize;
720 Вызывает CompressedData.Reserve(CompressedDataReservedSize)
722 Объявляет — auto AddDataU32 = [&](uint32 Value) { CompressedData.Append((uint8*)&Value, sizeof(uint32)); };
725 Объявляет — auto AddHeaderString = [&](const char* Value) { int32 Len = FCStringAnsi::Strlen(Value); CompressedData.Append((uint8*)Value, Len + 1); };
728 Вызывает AddDataU32(0x01312f76)
728 Вызывает AddDataU32(0x00000002)
731 Вызывает AddHeaderString("channels")
731 Вызывает AddHeaderString("chlist")
731 Вызывает AddDataU32(55)
733 Вызывает AddHeaderString("B")
733 Вызывает AddDataU32(1)
733 Вызывает AddDataU32(0)
733 Вызывает AddDataU32(1)
733 Вызывает AddDataU32(1)
734 Вызывает AddHeaderString("G")
734 Вызывает AddDataU32(1)
734 Вызывает AddDataU32(0)
734 Вызывает AddDataU32(1)
734 Вызывает AddDataU32(1)
735 Вызывает AddHeaderString("R")
735 Вызывает AddDataU32(1)
735 Вызывает AddDataU32(0)
735 Вызывает AddDataU32(1)
735 Вызывает AddDataU32(1)
737 Вызывает CompressedData.Add(0)
740 Вызывает AddHeaderString("compression")
740 Вызывает AddHeaderString("compression")
740 Вызывает AddDataU32(1)
742 Вызывает CompressedData.Add(0)
745 Вызывает AddHeaderString("dataWindow")
745 Вызывает AddHeaderString("box2i")
745 Вызывает AddDataU32(16)
747 Вызывает AddDataU32(0)
747 Вызывает AddDataU32(0)
747 Вызывает AddDataU32(Width - 1)
747 Вызывает AddDataU32(Height - 1)
750 Вызывает AddHeaderString("displayWindow")
750 Вызывает AddHeaderString("box2i")
750 Вызывает AddDataU32(16)
751 Вызывает AddDataU32(0)
751 Вызывает AddDataU32(0)
751 Вызывает AddDataU32(Width - 1)
751 Вызывает AddDataU32(Height - 1)
754 Вызывает AddHeaderString("lineOrder")
754 Вызывает AddHeaderString("lineOrder")
754 Вызывает AddDataU32(1)
756 Вызывает CompressedData.Add(0)
759 Вызывает AddHeaderString("pixelAspectRatio")
759 Вызывает AddHeaderString("float")
759 Вызывает AddDataU32(4)
761 Вызывает AddDataU32(0x3f800000)
764 Вызывает AddHeaderString("screenWindowCenter")
764 Вызывает AddHeaderString("v2f")
764 Вызывает AddDataU32(8)
766 Вызывает AddDataU32(0)
766 Вызывает AddDataU32(0)
769 Вызывает AddHeaderString("screenWindowWidth")
769 Вызывает AddHeaderString("float")
769 Вызывает AddDataU32(4)
771 Вызывает AddDataU32(0x3f800000)
774 Вызывает CompressedData.Add(0)
777 Вызывает check(CompressedData.Num() == EXRHeaderSize)
780 Объявляет — uint64 LineOffset = TotalHeaderSize;
782 Цикл — for (int32 RowIndex = 0; RowIndex < Height; ++RowIndex)
784   Вызывает CompressedData.Append((uint8*)&LineOffset, sizeof(uint64))
785   Обновляет LineOffset операцией += с FullDataRowSize
787 Вызывает check(CompressedData.Num() == TotalHeaderSize)
790 Объявляет — const FLinearColor* SrcPixelData = (FLinearColor*)RawData.GetData();
791 Цикл — for (int32 RowIndex = 0; RowIndex < Height; ++RowIndex, SrcPixelData += Width)
793   Объявляет — uint32 OutEXRFileDataRowBeginSize = CompressedData.Num();
795   Вызывает AddDataU32(RowIndex)
796   Вызывает AddDataU32(PixelDataRowSize)
799   Цикл — for (int32 ColIndex = 0; ColIndex < Width; ++ColIndex)
801     Объявляет — FFloat16 B16(SrcPixelData[ColIndex].B);
802     Вызывает CompressedData.Append((uint8*)&B16.Encoded, sizeof(B16.Encoded))
805   Цикл — for (int32 ColIndex = 0; ColIndex < Width; ++ColIndex)
807     Объявляет — FFloat16 G16(SrcPixelData[ColIndex].G);
808     Вызывает CompressedData.Append((uint8*)&G16.Encoded, sizeof(G16.Encoded))
811   Цикл — for (int32 ColIndex = 0; ColIndex < Width; ++ColIndex)
813     Объявляет — FFloat16 R16(SrcPixelData[ColIndex].R);
814     Вызывает CompressedData.Append((uint8*)&R16.Encoded, sizeof(R16.Encoded))
817   Вызывает check(CompressedData.Num() == OutEXRFileDataRowBeginSize + FullDataRowSize)
821 Вызывает check(CompressedData.Num() == CompressedDataReservedSize)
823 Объявляет — const double DeltaTime = FPlatformTime::Seconds() - StartTime;
824 Вызывает UE_LOGF(LogImageWrapper, Verbose, "written image in %.3f seconds", DeltaTime)
```

<a id="sym-1441604"></a>

## FExrImageWrapper::Compress::__anon8058d3a40102

Source/Runtime/ImageWrapper/Private/Formats/ExrImageWrapper.cpp, строка 722 · function

```
FExrImageWrapper::Compress::__anon8058d3a40102(uint32 Value)
```

Лямбда AST · строки 722–722

```
722 Захват лямбды — [&]
722 Вызывает CompressedData.Append((uint8*)&Value, sizeof(uint32))
```

<a id="sym-1441605"></a>

## FExrImageWrapper::Compress::__anon8058d3a40202

Source/Runtime/ImageWrapper/Private/Formats/ExrImageWrapper.cpp, строка 725 · function

```
FExrImageWrapper::Compress::__anon8058d3a40202(const char* Value)
```

Лямбда AST · строки 725–725

```
725 Захват лямбды — [&]
725 Объявляет — int32 Len = FCStringAnsi::Strlen(Value);
725 Вызывает CompressedData.Append((uint8*)Value, Len + 1)
```

<a id="sym-1441606"></a>

## FExrImageWrapper::Uncompress

Source/Runtime/ImageWrapper/Private/Formats/ExrImageWrapper.cpp, строка 827 · function

```
void FExrImageWrapper::Uncompress(const ERGBFormat InFormat,const int32 InBitDepth)
```

AST · строки 827–831

```
829 Вызывает ensure(false)
830 Вызывает UE_LOGF(LogImageWrapper, Error, "FExrImageWrapper::Uncompress is not supported")
```

<a id="sym-1441607"></a>

## FExrImageWrapper::CanSetRawFormat

Source/Runtime/ImageWrapper/Private/Formats/ExrImageWrapper.cpp, строка 833 · function

```
bool FExrImageWrapper::CanSetRawFormat(const ERGBFormat InFormat,const int32 InBitDepth) const
```

Внешние ветви препроцессора по исходному тексту

```
#if WITH_UNREALEXR → #elif WITH_UNREALEXR_MINIMAL
```

AST · строки 833–836

```
835 Возвращает (InFormat == ERGBFormat::RGBAF) && (InBitDepth == 32)
```

<a id="sym-1441608"></a>

## FExrImageWrapper::GetSupportedRawFormat

Source/Runtime/ImageWrapper/Private/Formats/ExrImageWrapper.cpp, строка 838 · function

```
ERawImageFormat::Type FExrImageWrapper::GetSupportedRawFormat(const ERawImageFormat::Type InFormat) const
```

Внешние ветви препроцессора по исходному тексту

```
#if WITH_UNREALEXR → #elif WITH_UNREALEXR_MINIMAL
```

AST · строки 838–841

```
840 Возвращает ERawImageFormat::RGBA32F
```

<a id="sym-1441609"></a>

## FExrImageWrapper::FExrImageWrapper

Source/Runtime/ImageWrapper/Private/Formats/ExrImageWrapper.h, строка 38 · prototype

```
FExrImageWrapper::FExrImageWrapper()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1442.md#sym-1441585) · [вариант 2](symbols-1442.md#sym-1441601)

Комментарий исходника

```
Default Constructor.
```

<a id="sym-1441610"></a>

## FExrImageWrapper::SetCompressed

Source/Runtime/ImageWrapper/Private/Formats/ExrImageWrapper.h, строка 44 · prototype

```
bool FExrImageWrapper::SetCompressed(const void * InCompressedData,int64 InCompressedSize)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1442.md#sym-1441598) · [вариант 2](symbols-1442.md#sym-1441602)

<a id="sym-1441611"></a>

## FExrImageWrapper::Compress

Source/Runtime/ImageWrapper/Private/Formats/ExrImageWrapper.h, строка 45 · prototype

```
void FExrImageWrapper::Compress(int32 Quality)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1442.md#sym-1441599) · [вариант 2](symbols-1442.md#sym-1441603)

<a id="sym-1441612"></a>

## FExrImageWrapper::Uncompress

Source/Runtime/ImageWrapper/Private/Formats/ExrImageWrapper.h, строка 46 · prototype

```
void FExrImageWrapper::Uncompress(const ERGBFormat InFormat,int32 InBitDepth)
```

Реализация для этой записи пока не установлена.

<a id="sym-1441613"></a>

## FExrImageWrapper::CanSetRawFormat

Source/Runtime/ImageWrapper/Private/Formats/ExrImageWrapper.h, строка 48 · prototype

```
bool FExrImageWrapper::CanSetRawFormat(const ERGBFormat InFormat,const int32 InBitDepth) const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1442.md#sym-1441596) · [вариант 2](symbols-1442.md#sym-1441607)

<a id="sym-1441614"></a>

## FExrImageWrapper::GetSupportedRawFormat

Source/Runtime/ImageWrapper/Private/Formats/ExrImageWrapper.h, строка 49 · prototype

```
ERawImageFormat::Type FExrImageWrapper::GetSupportedRawFormat(const ERawImageFormat::Type InFormat) const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1442.md#sym-1441597) · [вариант 2](symbols-1442.md#sym-1441608)

<a id="sym-1441615"></a>

## FExrImageWrapper::MakeUniqueCString

Source/Runtime/ImageWrapper/Private/Formats/ExrImageWrapper.h, строка 52 · function

```
FUniqueCString FExrImageWrapper::MakeUniqueCString(const char * str)
```

AST · строки 52–58

```
54 Объявляет — size_t num = strlen(str)+1;
55 Объявляет — FUniqueCString Ret = MakeUnique<char[]>( num );
56 Вызывает memcpy(Ret.Get(),str,num)
57 Возвращает Ret
```

<a id="sym-1441616"></a>

## UE::ImageWrapper::Private::HdrImageWrapper::GetMalformedHeaderErrorMessage

Source/Runtime/ImageWrapper/Private/Formats/HdrImageWrapper.cpp, строка 11 · function

```
FText UE::ImageWrapper::Private::HdrImageWrapper::GetMalformedHeaderErrorMessage()
```

Возвращает результат LOCTEXT с аргументами "MalformedHeader", "The file header is malformed. The HDR image is likely corrupted.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 11–14

```
13 Возвращает LOCTEXT("MalformedHeader", "The file header is malformed. The HDR image is likely corrupted.")
```

<a id="sym-1441617"></a>

## UE::ImageWrapper::Private::HdrImageWrapper::GetEndOfBufferErrorMessage

Source/Runtime/ImageWrapper/Private/Formats/HdrImageWrapper.cpp, строка 16 · function

```
FText UE::ImageWrapper::Private::HdrImageWrapper::GetEndOfBufferErrorMessage()
```

Возвращает результат LOCTEXT с аргументами "EndOFBufferError", "Reached the end of the buffer before finishing decompressing the HDR. The HDR image is likely corrupted.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 16–19

```
18 Возвращает LOCTEXT("EndOFBufferError", "Reached the end of the buffer before finishing decompressing the HDR. The HDR image is likely corrupted.")
```

<a id="sym-1441618"></a>

## UE::ImageWrapper::Private::HdrImageWrapper::GetMalformedScanlineErrorMessage

Source/Runtime/ImageWrapper/Private/Formats/HdrImageWrapper.cpp, строка 21 · function

```
FText UE::ImageWrapper::Private::HdrImageWrapper::GetMalformedScanlineErrorMessage()
```

Возвращает результат LOCTEXT с аргументами "MalformedScanline", "Compressed data for HDR scanline is malformed. The HDR image is likely to be corrupted.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–24

```
23 Возвращает LOCTEXT("MalformedScanline", "Compressed data for HDR scanline is malformed. The HDR image is likely to be corrupted.")
```

<a id="sym-1441619"></a>

## FHdrImageWrapper::SetCompressedFromView

Source/Runtime/ImageWrapper/Private/Formats/HdrImageWrapper.cpp, строка 28 · function

```
bool FHdrImageWrapper::SetCompressedFromView(TArrayView64<const uint8> Data)
```

AST · строки 28–121

```
31 Записывает в CompressedData значение Data
33 Если (CompressedData.Num() < 11)
35   Возвращает FailHeaderParsing()
38 Объявляет — const uint8* FileDataPtr = CompressedData.GetData();
39 Объявляет — char Line[256];
41 Если (!GetHeaderLine(FileDataPtr, Line))
43   Возвращает FailHeaderParsing()
46 Если (FCStringAnsi::Strcmp(Line, "#?RADIANCE") != 0 && FCStringAnsi::Strcmp(Line, "#?RGBE") != 0)
49   Возвращает FailHeaderParsing()
53 Объявляет — bool bHasFormat = false;
55 Цикл — for (;;)
57   Если (!GetHeaderLine(FileDataPtr, Line))
59     Возвращает FailHeaderParsing()
63   Если (!Line[0])
64     Выходит из ближайшего цикла или switch — break;
66   Объявляет — const char* Cursor = Line;
69   Если (ParseMatchString(Cursor, "FORMAT="))
71     Записывает в bHasFormat значение true
74     Если (FCStringAnsi::Strcmp(Cursor, "32-bit_rle_rgbe") != 0)
76       Вызывает SetAndLogError(LOCTEXT("WrongFormatError", "The HDR image uses an unsupported format. Only the 32-bit_rle_rgbe format is supported."))
77       Вызывает FreeCompressedData()
78       Возвращает false
84 Если (!bHasFormat)
86   Возвращает FailHeaderParsing()
90 Если (!GetHeaderLine(FileDataPtr, Line))
92   Возвращает FailHeaderParsing()
95 Объявляет — int ImageWidth;
96 Объявляет — int ImageHeight;
97 Если ( !ParseImageSize(Line, &ImageWidth, &ImageHeight) || ImageWidth <= 0 || ImageHeight <= 0 )
102   Объявляет — FString BadResolutionLine(Line);
103   Вызывает UE_LOGF(LogImageWrapper, Display, "HDR bad resolution line was: \"%ls\"", *BadResolutionLine)
105   Вызывает SetAndLogError(LOCTEXT("InvalidSizeError", "The HDR image specifies an invalid size."))
106   Вызывает FreeCompressedData()
107   Возвращает false
110 Записывает в Width значение ImageWidth
111 Записывает в Height значение ImageHeight
112 Записывает в RGBDataStart значение FileDataPtr
114 Если ( ! FImageCoreUtils::IsImageImportPossible(Width,Height) )
116   Вызывает SetAndLogError(LOCTEXT("ImpossibleImport","Image dimensions are not possible to import"))
117   Возвращает false
120 Возвращает true
```

<a id="sym-1441620"></a>

## FHdrImageWrapper::SetCompressed

Source/Runtime/ImageWrapper/Private/Formats/HdrImageWrapper.cpp, строка 123 · function

```
bool FHdrImageWrapper::SetCompressed(const void * InCompressedData,int64 InCompressedSize)
```

AST · строки 123–130

```
126 Вызывает CompressedDataHolder.Reset(InCompressedSize)
127 Вызывает CompressedDataHolder.Append((const uint8*)InCompressedData, InCompressedSize)
129 Возвращает SetCompressedFromView(MakeArrayView(CompressedDataHolder))
```

<a id="sym-1441621"></a>

## FHdrImageWrapper::CanSetRawFormat

Source/Runtime/ImageWrapper/Private/Formats/HdrImageWrapper.cpp, строка 133 · function

```
bool FHdrImageWrapper::CanSetRawFormat(const ERGBFormat InFormat,const int32 InBitDepth) const
```

AST · строки 133–136

```
135 Возвращает InFormat == ERGBFormat::BGRE && InBitDepth == 8
```

<a id="sym-1441622"></a>

## FHdrImageWrapper::GetSupportedRawFormat

Source/Runtime/ImageWrapper/Private/Formats/HdrImageWrapper.cpp, строка 139 · function

```
ERawImageFormat::Type FHdrImageWrapper::GetSupportedRawFormat(const ERawImageFormat::Type InFormat) const
```

AST · строки 139–143

```
142 Возвращает ERawImageFormat::BGRE8
```

<a id="sym-1441623"></a>

## FHdrImageWrapper::SetRaw

Source/Runtime/ImageWrapper/Private/Formats/HdrImageWrapper.cpp, строка 145 · function

```
bool FHdrImageWrapper::SetRaw(const void * InRawData,int64 InRawSize,const int32 InWidth,const int32 InHeight,const ERGBFormat InFormat,const int32 InBitDepth,const int32 InBytesPerRow)
```

AST · строки 145–168

```
147 Если ( ! CanSetRawFormat(InFormat,InBitDepth) )
149   Вызывает UE_LOGF(LogImageWrapper, Warning, "ImageWrapper unsupported format; check CanSetRawFormat; %d x %d", (int)InFormat,InBitDepth)
150   Возвращает false
153 Если (InWidth <= 0 || InHeight <= 0)
155   Вызывает UE_LOGF(LogImageWrapper, Warning, "ImageWrapper HDR unsupported size %d x %d", InWidth, InHeight)
156   Возвращает false
159 Вызывает RawDataHolder.Empty(InRawSize)
160 Вызывает RawDataHolder.Append((const uint8 *)InRawData,InRawSize)
161 Записывает в Width значение InWidth
162 Записывает в Height значение InHeight
164 Вызывает check( InFormat == ERGBFormat::BGRE )
165 Вызывает check( InBitDepth == 8 )
167 Возвращает true
```

<a id="sym-1441624"></a>

## FHdrImageWrapper::GetCompressed

Source/Runtime/ImageWrapper/Private/Formats/HdrImageWrapper.cpp, строка 170 · function

```
TArray64<uint8> FHdrImageWrapper::GetCompressed(int32 Quality)
```

AST · строки 170–203

```
173 Объявляет — int64 NumPixels = (int64)Width * Height;
174 Вызывает check( RawDataHolder.Num() == NumPixels * 4 )
176 Объявляет — char Header[MAX_SPRINTF];
177 Объявляет — int32 HeaderLen = FCStringAnsi::Sprintf(Header, "#?RADIANCE\nFORMAT=32-bit_rle_rgbe\n\n-Y %d +X %d\n", Height, Width);
178 Если (HeaderLen <= 0)
180   Возвращает TArray64<uint8>()
183 Вызывает FreeCompressedData()
184 Объявляет — TArray64<uint8> CompressedDataArray;
185 Вызывает CompressedDataArray.SetNumUninitialized(HeaderLen + NumPixels * 4)
186 Объявляет — uint8 * CompressedPtr = CompressedDataArray.GetData();
188 Вызывает memcpy(CompressedPtr,Header,HeaderLen)
189 Обновляет CompressedPtr операцией += с HeaderLen
193 Объявляет — const uint8* FromBytes = RawDataHolder.GetData();
194 Цикл — for(int64 i=0;i<NumPixels;i++)
196   Записывает в CompressedPtr[i * 4 + 0] значение FromBytes[i * 4 + 2]
197   Записывает в CompressedPtr[i * 4 + 1] значение FromBytes[i * 4 + 1]
198   Записывает в CompressedPtr[i * 4 + 2] значение FromBytes[i * 4 + 0]
199   Записывает в CompressedPtr[i * 4 + 3] значение FromBytes[i * 4 + 3]
202 Возвращает MoveTemp(CompressedDataArray)
```

<a id="sym-1441625"></a>

## FHdrImageWrapper::GetRaw

Source/Runtime/ImageWrapper/Private/Formats/HdrImageWrapper.cpp, строка 205 · function

```
bool FHdrImageWrapper::GetRaw(const ERGBFormat InFormat,int32 InBitDepth,TArray64<uint8> & OutRawData)
```

AST · строки 205–235

```
207 Если (InFormat != ERGBFormat::BGRE || InBitDepth != 8)
209   Вызывает SetAndLogError(LOCTEXT("UnSupportedFormatORBitDepth", "The format and/or the bit depth is not supported by the HdrImageWrapper. Only the BGRE format and a bitdepth of 8 is supported"))
210   Возвращает false
213 Если (!IsCompressedImageValid())
215   Возвращает false
218 Объявляет — const int64 SizeRawImageInBytes = (int64)Width * Height * 4;
219 Вызывает OutRawData.Reset(SizeRawImageInBytes)
220 Вызывает OutRawData.AddUninitialized(SizeRawImageInBytes)
222 Объявляет — const uint8* FileDataPtr = RGBDataStart;
223 Объявляет — const uint8* FileDataEnd = CompressedData.GetData() + CompressedData.Num();
225 Цикл — for (int32 Y = 0; Y < Height; ++Y)
227   Если (!DecompressScanline(&(OutRawData[(int64)Width * Y * 4]), FileDataPtr, FileDataEnd))
229     Вызывает OutRawData.Empty()
230     Возвращает false
234 Возвращает true
```

<a id="sym-1441626"></a>

## FHdrImageWrapper::GetRaw

Source/Runtime/ImageWrapper/Private/Formats/HdrImageWrapper.cpp, строка 237 · function

```
bool FHdrImageWrapper::GetRaw(const ERGBFormat InFormat,int32 InBitDepth,FDecompressedImageOutput & OutDecompressedImage)
```

AST · строки 237–246

```
239 Объявляет — TArray64<uint8> OutRawBuffer;
240 Если (!GetRaw(InFormat, InBitDepth, OutRawBuffer))
242   Возвращает false
244 Вызывает OutDecompressedImage.MipMapImage.AddMipImage(MoveTemp(OutRawBuffer), GetWidth(), GetHeight())
245 Возвращает true
```

<a id="sym-1441627"></a>

## FHdrImageWrapper::GetWidth

Source/Runtime/ImageWrapper/Private/Formats/HdrImageWrapper.cpp, строка 248 · function

```
int64 FHdrImageWrapper::GetWidth() const
```

AST · строки 248–251

```
250 Возвращает Width
```

<a id="sym-1441628"></a>

## FHdrImageWrapper::GetHeight

Source/Runtime/ImageWrapper/Private/Formats/HdrImageWrapper.cpp, строка 253 · function

```
int64 FHdrImageWrapper::GetHeight() const
```

AST · строки 253–256

```
255 Возвращает Height
```

<a id="sym-1441629"></a>

## FHdrImageWrapper::GetBitDepth

Source/Runtime/ImageWrapper/Private/Formats/HdrImageWrapper.cpp, строка 258 · function

```
int32 FHdrImageWrapper::GetBitDepth() const
```

AST · строки 258–261

```
260 Возвращает 8
```

<a id="sym-1441630"></a>

## FHdrImageWrapper::GetFormat

Source/Runtime/ImageWrapper/Private/Formats/HdrImageWrapper.cpp, строка 263 · function

```
ERGBFormat FHdrImageWrapper::GetFormat() const
```

AST · строки 263–266

```
265 Возвращает ERGBFormat::BGRE
```

<a id="sym-1441631"></a>

## FHdrImageWrapper::GetErrorMessage

Source/Runtime/ImageWrapper/Private/Formats/HdrImageWrapper.cpp, строка 268 · function

```
const FText & FHdrImageWrapper::GetErrorMessage() const
```

Границы Ctags · строки 268–271

```
270 Возвращает ErrorMessage
```

<a id="sym-1441632"></a>

## FHdrImageWrapper::SetAndLogError

Source/Runtime/ImageWrapper/Private/Formats/HdrImageWrapper.cpp, строка 273 · function

```
void FHdrImageWrapper::SetAndLogError(const FText & InText)
```

AST · строки 273–277

```
275 Записывает в ErrorMessage значение InText
276 Вызывает UE_LOGF(LogImageWrapper, Error, "%ls", *InText.ToString())
```

<a id="sym-1441633"></a>

## FHdrImageWrapper::FailHeaderParsing

Source/Runtime/ImageWrapper/Private/Formats/HdrImageWrapper.cpp, строка 279 · function

```
bool FHdrImageWrapper::FailHeaderParsing()
```

AST · строки 279–284

```
281 Вызывает SetAndLogError(UE::ImageWrapper::Private::HdrImageWrapper::GetMalformedHeaderErrorMessage())
282 Вызывает FreeCompressedData()
283 Возвращает false
```

<a id="sym-1441634"></a>

## FHdrImageWrapper::FailUnexpectedEOB

Source/Runtime/ImageWrapper/Private/Formats/HdrImageWrapper.cpp, строка 286 · function

```
bool FHdrImageWrapper::FailUnexpectedEOB()
```

AST · строки 286–290

```
288 Вызывает SetAndLogError(UE::ImageWrapper::Private::HdrImageWrapper::GetEndOfBufferErrorMessage())
289 Возвращает false
```

<a id="sym-1441635"></a>

## FHdrImageWrapper::FailMalformedScanline

Source/Runtime/ImageWrapper/Private/Formats/HdrImageWrapper.cpp, строка 292 · function

```
bool FHdrImageWrapper::FailMalformedScanline()
```

AST · строки 292–296

```
294 Вызывает SetAndLogError(UE::ImageWrapper::Private::HdrImageWrapper::GetMalformedScanlineErrorMessage())
295 Возвращает false
```

<a id="sym-1441636"></a>

## FHdrImageWrapper::GetHeaderLine

Source/Runtime/ImageWrapper/Private/Formats/HdrImageWrapper.cpp, строка 298 · function

```
bool FHdrImageWrapper::GetHeaderLine(const uint8 * & BufferPos,char Line[256])
```

AST · строки 298–333

```
300 Объявляет — const uint8* EndOfBuffer = CompressedData.GetData() + CompressedData.Num();
302 Цикл — for(int i = 0; i < 256; ++i)
305   Вызывает check(BufferPos <= EndOfBuffer)
307   Если (BufferPos >= EndOfBuffer)
309     Возвращает false
312   Если (*BufferPos == 0)
315     Возвращает false
317   Иначе
317     Если (*BufferPos == '\n')
322       Операция — BufferPos++
323       Записывает в Line[i] значение 0
324       Возвращает true
328   Записывает в Line[i] значение *BufferPos++
332 Возвращает false
```

<a id="sym-1441637"></a>

## FHdrImageWrapper::ParseMatchString

Source/Runtime/ImageWrapper/Private/Formats/HdrImageWrapper.cpp, строка 340 · function

```
bool FHdrImageWrapper::ParseMatchString(const char * & InOutCursor,const char * InExpected)
```

AST · строки 340–358

```
342 Объявляет — const char* Cursor = InOutCursor;
344 Цикл с условием — while (*InExpected)
346   Если (*Cursor != *InExpected)
348     Возвращает false
352   Операция — ++Cursor
353   Операция — ++InExpected
356 Записывает в InOutCursor значение Cursor
357 Возвращает true
```

<a id="sym-1441638"></a>

## FHdrImageWrapper::ParsePositiveInt

Source/Runtime/ImageWrapper/Private/Formats/HdrImageWrapper.cpp, строка 365 · function

```
bool FHdrImageWrapper::ParsePositiveInt(const char * & InOutCursor,int * OutValue)
```

AST · строки 365–396

```
368 Если (*InOutCursor < '0' || *InOutCursor > '9')
370   Возвращает false
373 Объявляет — int Value = *InOutCursor - '0';
374 Операция — ++InOutCursor
377 Цикл с условием — while (*InOutCursor >= '0' && *InOutCursor <= '9')
379   Объявляет — int Digit = *InOutCursor - '0';
380   Операция — ++InOutCursor
382   Объявляет — int64 NewValue = (int64)Value * 10 + Digit;
385   Если (NewValue > TNumericLimits<int>::Max())
387     Возвращает false
391   Записывает в Value значение (int)NewValue
394 Записывает в *OutValue значение Value
395 Возвращает true
```

<a id="sym-1441639"></a>

## FHdrImageWrapper::ParseImageSize

Source/Runtime/ImageWrapper/Private/Formats/HdrImageWrapper.cpp, строка 399 · function

```
bool FHdrImageWrapper::ParseImageSize(const char * InLine,int * OutWidth,int * OutHeight)
```

AST · строки 399–423

```
402 Если (!ParseMatchString(InLine, "-Y "))
404   Возвращает false
407 Если (!ParsePositiveInt(InLine, OutHeight))
409   Возвращает false
412 Если (!ParseMatchString(InLine, " +X "))
414   Возвращает false
417 Если (!ParsePositiveInt(InLine, OutWidth))
419   Возвращает false
422 Возвращает *InLine == 0
```

<a id="sym-1441640"></a>

## FHdrImageWrapper::HaveBytes

Source/Runtime/ImageWrapper/Private/Formats/HdrImageWrapper.cpp, строка 428 · function

```
bool FHdrImageWrapper::HaveBytes(const uint8 * InCursor,const uint8 * InEnd,int InAmount)
```

AST · строки 428–434

```
433 Возвращает InEnd - InCursor >= InAmount
```

<a id="sym-1441641"></a>

## FHdrImageWrapper::DecompressScanline

Source/Runtime/ImageWrapper/Private/Formats/HdrImageWrapper.cpp, строка 436 · function

```
bool FHdrImageWrapper::DecompressScanline(uint8 * Out,const uint8 * & In,const uint8 * InEnd)
```

AST · строки 436–560

```
439 Объявляет — const int32 MINELEN = 8;
440 Объявляет — const int32 MAXELEN = 0x7fff;
442 Если (Width < MINELEN || Width > MAXELEN)
444   Возвращает OldDecompressScanline(Out, In, InEnd, Width, false)
447 Если (!HaveBytes(In, InEnd, 1))
449   Возвращает false
452 Объявляет — uint8 Red = *In;
454 Если (Red != 2)
456   Возвращает OldDecompressScanline(Out, In, InEnd, Width, false)
459 Операция — ++In
461 Если (!HaveBytes(In, InEnd, 3))
463   Возвращает false
466 Объявляет — uint8 Green = *In++;
467 Объявляет — uint8 Blue = *In++;
468 Объявляет — uint8 Exponent = *In++;
470 Если (Green != 2 || (Blue & 128))
472   Записывает в *Out++ значение Blue
473   Записывает в *Out++ значение Green
474   Записывает в *Out++ значение Red
475   Записывает в *Out++ значение Exponent
476   Возвращает OldDecompressScanline(Out, In, InEnd, Width - 1, true)
479 Цикл — for(uint32 ChannelRead = 0; ChannelRead < 4; ++ChannelRead)
482   Объявляет — uint8 CurrentToWrite = ChannelRead;
483   Если (ChannelRead == 0)
485     Записывает в CurrentToWrite значение 2
487   Иначе
487     Если (ChannelRead == 2)
489       Записывает в CurrentToWrite значение 0
492   Объявляет — const uint8* LocalIn = In;
493   Объявляет — uint8* OutSingleChannel = Out + CurrentToWrite;
494   Объявляет — int32 MultiRunIndex = 0;
496   Цикл с условием — while ( MultiRunIndex < Width )
498     Если (!HaveBytes(LocalIn, InEnd, 1))
500       Возвращает FailUnexpectedEOB()
503     Объявляет — uint8 Current = *LocalIn++;
505     Если (Current > 128)
508       Объявляет — int Count = Current & 0x7f;
510       Если (!HaveBytes(LocalIn, InEnd, 1))
512         Возвращает FailUnexpectedEOB()
514       Записывает в Current значение *LocalIn++
517       Если (Width - MultiRunIndex < Count)
519         Возвращает FailMalformedScanline()
522       Цикл — for(int RunIndex = 0; RunIndex < Count; ++RunIndex)
524         Записывает в *OutSingleChannel значение Current
525         Обновляет OutSingleChannel операцией += с 4
527       Обновляет MultiRunIndex операцией += с Count
529     Иначе
532       Объявляет — int Count = Current;
535       Если (!HaveBytes(LocalIn, InEnd, Count))
537         Возвращает FailUnexpectedEOB()
541       Если (Width - MultiRunIndex < Count)
543         Возвращает FailMalformedScanline()
546       Цикл — for(int RunIndex = 0; RunIndex < Count; ++RunIndex)
549         Записывает в *OutSingleChannel значение *LocalIn++
550         Обновляет OutSingleChannel операцией += с 4
552       Обновляет MultiRunIndex операцией += с Count
556   Записывает в In значение LocalIn
559 Возвращает true
```

<a id="sym-1441642"></a>

## FHdrImageWrapper::OldDecompressScanline

Source/Runtime/ImageWrapper/Private/Formats/HdrImageWrapper.cpp, строка 562 · function

```
bool FHdrImageWrapper::OldDecompressScanline(uint8 * Out,const uint8 * & InCodedScanline,const uint8 * InEnd,int32 Length,bool bInitialRunAllowed)
```

AST · строки 562–641

```
564 Объявляет — const uint8* In = InCodedScanline;
565 Объявляет — int32 Shift = 0;
569 Если (!bInitialRunAllowed)
571   Записывает в Shift значение 32
574 Цикл с условием — while (Length > 0)
576   Если (!HaveBytes(In, InEnd, 4))
578     Возвращает FailUnexpectedEOB()
581   Объявляет — uint8 Red = *In++;
582   Объявляет — uint8 Green = *In++;
583   Объявляет — uint8 Blue = *In++;
584   Объявляет — uint8 Exponent = *In++;
586   Если (Red == 1 && Green == 1 && Blue == 1)
595     Если (Shift >= 32)
597       Возвращает FailMalformedScanline()
601     Объявляет — int64 Count = (int64)Exponent << Shift;
602     Если (Count > Length)
604       Возвращает FailMalformedScanline()
607     Обновляет Length операцией -= с Count
611     Записывает в Red значение *(Out - 4)
612     Записывает в Green значение *(Out - 3)
613     Записывает в Blue значение *(Out - 2)
614     Записывает в Exponent значение *(Out - 1)
616     Цикл с условием — while (Count > 0)
618       Записывает в *Out++ значение Blue
619       Записывает в *Out++ значение Green
620       Записывает в *Out++ значение Red
621       Записывает в *Out++ значение Exponent
622       Операция — --Count
625     Обновляет Shift операцией += с 8
627   Иначе
629     Записывает в *Out++ значение Blue
630     Записывает в *Out++ значение Green
631     Записывает в *Out++ значение Red
632     Записывает в *Out++ значение Exponent
633     Записывает в Shift значение 0
634     Операция — --Length
639 Записывает в InCodedScanline значение In
640 Возвращает true
```

<a id="sym-1441643"></a>

## FHdrImageWrapper::IsCompressedImageValid

Source/Runtime/ImageWrapper/Private/Formats/HdrImageWrapper.cpp, строка 643 · function

```
bool FHdrImageWrapper::IsCompressedImageValid() const
```

AST · строки 643–646

```
645 Возвращает CompressedData.Num() > 0 && RGBDataStart
```

<a id="sym-1441644"></a>

## FHdrImageWrapper::FreeCompressedData

Source/Runtime/ImageWrapper/Private/Formats/HdrImageWrapper.cpp, строка 648 · function

```
void FHdrImageWrapper::FreeCompressedData()
```

AST · строки 648–653

```
650 Записывает в CompressedData значение TArrayView64<const uint8>()
651 Записывает в RGBDataStart значение nullptr
652 Вызывает CompressedDataHolder.Empty()
```

<a id="sym-1441645"></a>

## FHdrImageWrapper::SupportsMetadata

Source/Runtime/ImageWrapper/Private/Formats/HdrImageWrapper.cpp, строка 655 · function

```
bool FHdrImageWrapper::SupportsMetadata() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 655–658

```
657 Возвращает false
```

<a id="sym-1441646"></a>

## FHdrImageWrapper::AddMetadata

Source/Runtime/ImageWrapper/Private/Formats/HdrImageWrapper.cpp, строка 660 · function

```
void FHdrImageWrapper::AddMetadata(const FString &,const FString &)
```

AST · строки 660–662

```
661 Пустое тело функции.
```

<a id="sym-1441647"></a>

## FHdrImageWrapper::GetMetadata

Source/Runtime/ImageWrapper/Private/Formats/HdrImageWrapper.cpp, строка 664 · function

```
void FHdrImageWrapper::GetMetadata(TStringMap & OutMetadata) const
```

Передаёт управление OutMetadata.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 664–667

```
666 Вызывает OutMetadata.Reset()
```

<a id="sym-1441648"></a>

## FIcnsImageWrapper::FIcnsImageWrapper

Source/Runtime/ImageWrapper/Private/Formats/IcnsImageWrapper.cpp, строка 16 · function

```
FIcnsImageWrapper::FIcnsImageWrapper()
```

AST · строки 16–18

```
17 Инициализирует — : FImageWrapperBase()
18 Пустое тело функции.
```

<a id="sym-1441649"></a>

## FIcnsImageWrapper::SetCompressed

Source/Runtime/ImageWrapper/Private/Formats/IcnsImageWrapper.cpp, строка 24 · function

```
bool FIcnsImageWrapper::SetCompressed(const void * InCompressedData,int64 InCompressedSize)
```

AST с фрагментами · строки 24–70

```
26 Ветка препроцессора — #if PLATFORM_MAC
27   Если ( ! FImageWrapperBase::SetCompressed(InCompressedData, InCompressedSize) )
29     Возвращает false
35   Записывает в Format значение ERGBFormat::BGRA
36   Записывает в BitDepth значение 8
37   Записывает в Width значение Height = 0
41   Операция — SCOPED_AUTORELEASE_POOL
43   Объявляет — NSData* ImageData = [NSData dataWithBytesNoCopy:CompressedData.GetData() length:CompressedData.Num()
43   Операция — freeWhenDone:NO];
44   Объявляет — NSImage* Image = [[NSImage alloc] initWithData:ImageData];
45   Если (Image)
47     Записывает в Width значение Image.size.width
48     Записывает в Height значение Image.size.height
51     Фрагмент с неоднозначным синтаксисом — [Image release]
51     Операция — ;
55   Если ( Width == 0 )
57     Возвращает false
60   Если ( ! FImageCoreUtils::IsImageImportPossible(Width,Height) )
62     Вызывает SetError(TEXT("Image dimensions are not possible to import"))
63     Возвращает false
66   Возвращает true
67   Ветка препроцессора — #else
68     Возвращает false
```

<a id="sym-1441650"></a>

## FIcnsImageWrapper::CanSetRawFormat

Source/Runtime/ImageWrapper/Private/Formats/IcnsImageWrapper.cpp, строка 74 · function

```
bool FIcnsImageWrapper::CanSetRawFormat(const ERGBFormat InFormat,const int32 InBitDepth) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 74–78

```
77 Возвращает false
```

<a id="sym-1441651"></a>

## FIcnsImageWrapper::GetSupportedRawFormat

Source/Runtime/ImageWrapper/Private/Formats/IcnsImageWrapper.cpp, строка 81 · function

```
ERawImageFormat::Type FIcnsImageWrapper::GetSupportedRawFormat(const ERawImageFormat::Type InFormat) const
```

AST · строки 81–85

```
84 Возвращает ERawImageFormat::BGRA8
```

<a id="sym-1441652"></a>

## FIcnsImageWrapper::SetRaw

Source/Runtime/ImageWrapper/Private/Formats/IcnsImageWrapper.cpp, строка 87 · function

```
bool FIcnsImageWrapper::SetRaw(const void * InRawData,int64 InRawSize,const int32 InWidth,const int32 InHeight,const ERGBFormat InFormat,const int32 InBitDepth,const int32 InBytesPerRow)
```

AST · строки 87–98

```
90 Вызывает check(InBytesPerRow == 0)
92 Ветка препроцессора — #if PLATFORM_MAC
94   Возвращает FImageWrapperBase::SetRaw(InRawData, InRawSize, InWidth, InHeight, InFormat, InBitDepth, InBytesPerRow)
95   Ветка препроцессора — #else
96     Возвращает false
```

<a id="sym-1441653"></a>

## FIcnsImageWrapper::Compress

Source/Runtime/ImageWrapper/Private/Formats/IcnsImageWrapper.cpp, строка 101 · function

```
void FIcnsImageWrapper::Compress(int32 Quality)
```

AST · строки 101–104

```
103 Вызывает checkf(false, TEXT("ICNS compression not supported"))
```

<a id="sym-1441654"></a>

## FIcnsImageWrapper::Uncompress

Source/Runtime/ImageWrapper/Private/Formats/IcnsImageWrapper.cpp, строка 107 · function

```
void FIcnsImageWrapper::Uncompress(const ERGBFormat InFormat,const int32 InBitDepth)
```

AST с фрагментами · строки 107–238

```
109 Ветка препроцессора — #if PLATFORM_MAC
110   Операция — SCOPED_AUTORELEASE_POOL
112   Объявляет — NSData* ImageData = [NSData dataWithBytesNoCopy:CompressedData.GetData() length:CompressedData.Num()
112   Операция — freeWhenDone:NO];
113   Объявляет — NSImage* Image = [[NSImage alloc] initWithData:ImageData];
114   Если (Image)
116     Объявляет — NSBitmapImageRep* Bitmap = [NSBitmapImageRep imageRepWithData:[Image TIFFRepresentation]]; if (Bitmap) { check(InFormat == ERGBFormat::BGRA || InFormat == ERGBFormat::RGBA); check(InBitDepth == 8); Format = InFormat; BitDepth = InBitDepth; Width = [Bitmap pixelsWide]; Height = [Bitmap pixelsHigh]; // InBitDepth of 8 above must be the per channel value not the image pixel bit depth const size_t SrcBitDepth = (Bitmap.bitsPerPixel / Bitmap.samplesPerPixel); check(SrcBitDepth == 8); // Non compressed total image size const size_t SrcImageSize = Width * Height * Bitmap.samplesPerPixel; // 4 channel output BGRA or RGBA const size_t DestBytesPerPixel = 4; const size_t DestImageSize = Width * Height * DestBytesPerPixel; RawData.Empty(); RawData.AddUninitialized(DestImageSize); if(SrcImageSize == DestImageSize && Bitmap.bytesPerPlane == SrcImageSize && Bitmap.numberOfPlanes == 1) { // Exact match direct copy FMemory::Memcpy(RawData.GetData(), [Bitmap bitmapData], DestImageSize); } else if(Bitmap.bytesPerPlane == SrcImageSize && Bitmap.numberOfPlanes == 1) { // Manual copy, could be 24bit or gray scale. Be conservative about the number of availble source channels during the copy uint8* SrcData = [Bitmap bitmapData]; #define SRC_IMAGE_INDEX ((Y * Bitmap.bytesPerRow) + (X * Bitmap.samplesPerPixel)) #define DEST_IMAGE_INDEX ((Y * (DestBytesPerPixel * Width)) + (X * DestBytesPerPixel)) for(size_t Y = 0;Y < Height;++Y) { if(Bitmap.samplesPerPixel >= 4) { for(size_t X = 0;X < Width;++X) { size_t SrcIndex = SRC_IMAGE_INDEX; size_t DestIndex = DEST_IMAGE_INDEX; RawData[DestIndex + 0] = SrcData[SrcIndex + 0]; RawData[DestIndex + 1] = SrcData[SrcIndex + 1]; RawData[DestIndex + 2] = SrcData[SrcIndex + 2]; RawData[DestIndex + 3] = SrcData[SrcIndex + 3]; } } else if(Bitmap.samplesPerPixel == 3) { for(size_t X = 0;X < Width;++X) { size_t SrcIndex = SRC_IMAGE_INDEX; size_t DestIndex = DEST_IMAGE_INDEX; RawData[DestIndex + 0] = SrcData[SrcIndex + 0]; RawData[DestIndex + 1] = SrcData[SrcIndex + 1]; RawData[DestIndex + 2] = SrcData[SrcIndex + 2]; RawData[DestIndex + 3] = 0xff; } } else if(Bitmap.samplesPerPixel == 2) { // Placeholder - not sure if this is correct for(size_t X = 0;X < Width;++X) { size_t SrcIndex = SRC_IMAGE_INDEX; size_t DestIndex = DEST_IMAGE_INDEX; RawData[DestIndex + 0] = SrcData[SrcIndex + 0]; RawData[DestIndex + 1] = SrcData[SrcIndex + 1]; RawData[DestIndex + 2] = 0x00; RawData[DestIndex + 3] = 0xff; } } else if(Bitmap.samplesPerPixel == 1) { // Assume gray scale - copy single input channel to all color output channels for(size_t X = 0;X < Width;++X) { size_t SrcIndex = SRC_IMAGE_INDEX; size_t DestIndex = DEST_IMAGE_INDEX; RawData[DestIndex + 0] = SrcData[SrcIndex + 0]; RawData[DestIndex + 1] = SrcData[SrcIndex + 0]; RawData[DestIndex + 2] = SrcData[SrcIndex + 0]; RawData[DestIndex + 3] = 0xff; } } } #undef SRC_IMAGE_INDEX #undef DEST_IMAGE_INDEX } else { // Unhandled case (e.g. Planar) SetError(TEXT("FIcnsImageWrapper: Cannot uncompress, unsupported format.")); RawData.Reset(); } if ((size_t)RawData.Num() >= DestImageSize && Format == ERGBFormat::BGRA) { for (size_t Index = 0; Index < DestImageSize; Index += 4) { uint8 Byte = RawData[Index]; RawData[Index] = RawData[Index + 2]; RawData[Index + 2] = Byte; } } } [Image release];
235   Ветка препроцессора — #else
236     Вызывает checkf(false, TEXT("ICNS uncompressing not supported on this platform"))
```

<a id="sym-1441655"></a>

## FIcnsImageWrapper::FIcnsImageWrapper

Source/Runtime/ImageWrapper/Private/Formats/IcnsImageWrapper.h, строка 17 · prototype

```
FIcnsImageWrapper::FIcnsImageWrapper()
```

[Разбор связанной реализации](symbols-1442.md#sym-1441648)

Комментарий исходника

```
Default Constructor.
```

<a id="sym-1441656"></a>

## FIcnsImageWrapper::SetCompressed

Source/Runtime/ImageWrapper/Private/Formats/IcnsImageWrapper.h, строка 23 · prototype

```
bool FIcnsImageWrapper::SetCompressed(const void * InCompressedData,int64 InCompressedSize)
```

[Разбор связанной реализации](symbols-1442.md#sym-1441649)

<a id="sym-1441657"></a>

## FIcnsImageWrapper::SetRaw

Source/Runtime/ImageWrapper/Private/Formats/IcnsImageWrapper.h, строка 24 · prototype

```
bool FIcnsImageWrapper::SetRaw(const void * InRawData,int64 InRawSize,const int32 InWidth,const int32 InHeight,const ERGBFormat InFormat,const int32 InBitDepth,const int32 InBytesPerRow=0)
```

[Разбор связанной реализации](symbols-1442.md#sym-1441652)

<a id="sym-1441658"></a>

## FIcnsImageWrapper::Compress

Source/Runtime/ImageWrapper/Private/Formats/IcnsImageWrapper.h, строка 25 · prototype

```
void FIcnsImageWrapper::Compress(int32 Quality)
```

[Разбор связанной реализации](symbols-1442.md#sym-1441653)

<a id="sym-1441659"></a>

## FIcnsImageWrapper::Uncompress

Source/Runtime/ImageWrapper/Private/Formats/IcnsImageWrapper.h, строка 26 · prototype

```
void FIcnsImageWrapper::Uncompress(const ERGBFormat InFormat,int32 InBitDepth)
```

[Разбор связанной реализации](symbols-1442.md#sym-1441654)

<a id="sym-1441660"></a>

## FIcnsImageWrapper::CanSetRawFormat

Source/Runtime/ImageWrapper/Private/Formats/IcnsImageWrapper.h, строка 28 · prototype

```
bool FIcnsImageWrapper::CanSetRawFormat(const ERGBFormat InFormat,const int32 InBitDepth) const
```

[Разбор связанной реализации](symbols-1442.md#sym-1441650)

<a id="sym-1441661"></a>

## FIcnsImageWrapper::GetSupportedRawFormat

Source/Runtime/ImageWrapper/Private/Formats/IcnsImageWrapper.h, строка 29 · prototype

```
ERawImageFormat::Type FIcnsImageWrapper::GetSupportedRawFormat(const ERawImageFormat::Type InFormat) const
```

[Разбор связанной реализации](symbols-1442.md#sym-1441651)

<a id="sym-1441662"></a>

## FIcoImageWrapper::FIcoImageWrapper

Source/Runtime/ImageWrapper/Private/Formats/IcoImageWrapper.cpp, строка 61 · function

```
FIcoImageWrapper::FIcoImageWrapper()
```

AST · строки 61–63

```
62 Инициализирует — : FImageWrapperBase()
63 Пустое тело функции.
```

<a id="sym-1441663"></a>

## FIcoImageWrapper::CanSetRawFormat

Source/Runtime/ImageWrapper/Private/Formats/IcoImageWrapper.cpp, строка 70 · function

```
bool FIcoImageWrapper::CanSetRawFormat(const ERGBFormat InFormat,const int32 InBitDepth) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 70–74

```
73 Возвращает false
```

<a id="sym-1441664"></a>

## FIcoImageWrapper::GetSupportedRawFormat

Source/Runtime/ImageWrapper/Private/Formats/IcoImageWrapper.cpp, строка 77 · function

```
ERawImageFormat::Type FIcoImageWrapper::GetSupportedRawFormat(const ERawImageFormat::Type InFormat) const
```

AST · строки 77–81

```
80 Возвращает ERawImageFormat::BGRA8
```

<a id="sym-1441665"></a>

## FIcoImageWrapper::Compress

Source/Runtime/ImageWrapper/Private/Formats/IcoImageWrapper.cpp, строка 83 · function

```
void FIcoImageWrapper::Compress(int32 Quality)
```

AST · строки 83–86

```
85 Вызывает checkf(false, TEXT("ICO compression not supported"))
```

<a id="sym-1441666"></a>

## FIcoImageWrapper::Uncompress

Source/Runtime/ImageWrapper/Private/Formats/IcoImageWrapper.cpp, строка 89 · function

```
void FIcoImageWrapper::Uncompress(const ERGBFormat InFormat,const int32 InBitDepth)
```

AST · строки 89–100

```
91 Объявляет — const uint8* Buffer = CompressedData.GetData();
93 Если (ImageOffset != 0 && ImageSize != 0 && SubImageWrapper != nullptr)
95   Вызывает SubImageWrapper->Uncompress(InFormat, InBitDepth)
98   Записывает в LastError значение SubImageWrapper->GetLastError()
```

<a id="sym-1441667"></a>

## FIcoImageWrapper::SetCompressed

Source/Runtime/ImageWrapper/Private/Formats/IcoImageWrapper.cpp, строка 103 · function

```
bool FIcoImageWrapper::SetCompressed(const void * InCompressedData,int64 InCompressedSize)
```

AST · строки 103–108

```
105 Объявляет — bool bResult = FImageWrapperBase::SetCompressed( InCompressedData, InCompressedSize );
107 Возвращает bResult && LoadICOHeader()
```

<a id="sym-1441668"></a>

## FIcoImageWrapper::GetRaw

Source/Runtime/ImageWrapper/Private/Formats/IcoImageWrapper.cpp, строка 111 · function

```
bool FIcoImageWrapper::GetRaw(const ERGBFormat InFormat,int32 InBitDepth,TArray64<uint8> & OutRawData)
```

AST · строки 111–126

```
113 Вызывает LastError.Empty()
114 Вызывает Uncompress(InFormat, InBitDepth)
116 Если (LastError.IsEmpty() && SubImageWrapper != nullptr)
118   Вызывает SubImageWrapper->MoveRawData(OutRawData)
119   Если ( OutRawData.IsEmpty() )
121     Возвращает false
125 Возвращает LastError.IsEmpty()
```

<a id="sym-1441669"></a>

## FIcoImageWrapper::LoadICOHeader

Source/Runtime/ImageWrapper/Private/Formats/IcoImageWrapper.cpp, строка 132 · function

```
bool FIcoImageWrapper::LoadICOHeader()
```

AST с фрагментами · строки 132–228

```
134 Объявляет — const uint8* Buffer = CompressedData.GetData();
135 Объявляет — uint64 BufferSize = CompressedData.Num();
137 Ветка препроцессора — #if WITH_UNREALPNG
138   Объявляет — TSharedPtr<FPngImageWrapper> PngWrapper = MakeShareable(new FPngImageWrapper);
140 Объявляет — TSharedPtr<FBmpImageWrapper> BmpWrapper = MakeShareable(new FBmpImageWrapper(false, true));
142 Объявляет — bool bFoundImage = false;
143 Записывает в SubImageWrapper значение nullptr
145 Если ( BufferSize < sizeof(FIconDir) )
147   Вызывает SetError(TEXT("LoadICOHeader corrupt; insufficient data"))
148   Возвращает false
150 Объявляет — const FIconDir* IconHeader = (FIconDir*)(Buffer);
152 Если (IconHeader->idReserved == 0 && IconHeader->idType == 1)
155   Объявляет — uint32 LargestWidth = 0;
156   Объявляет — const FIconDirEntry* IconDirEntry = IconHeader->idEntries;
158   Если ( IconHeader->idCount == 0 )
160     Вызывает SetError(TEXT("LoadICOHeader corrupt; no entries"))
161     Возвращает false
164   Если ( BufferSize < sizeof(FIconDir) + (IconHeader->idCount-1)*sizeof(FIconDirEntry) )
166     Вызывает SetError(TEXT("LoadICOHeader corrupt; insufficient data"))
167     Возвращает false
170   Цикл — for (int32 Entry = 0; Entry < (int32)IconHeader->idCount; Entry++, IconDirEntry++)
172     Объявляет — const uint32 RealWidth = IconDirEntry->bWidth == 0 ? 256 : IconDirEntry->bWidth;
173     Если ( IconDirEntry->wBitCount == 32 && RealWidth > LargestWidth )
175       Если ( (uint64)IconDirEntry->dwImageOffset + IconDirEntry->dwBytesInRes > BufferSize )
177         Вызывает SetError(TEXT("LoadICOHeader corrupt; insufficient data"))
178         Возвращает false
181       Ветка препроцессора — #if WITH_UNREALPNG
182         Если (PngWrapper->SetCompressed(Buffer + IconDirEntry->dwImageOffset, (int64)IconDirEntry->dwBytesInRes))
184           Записывает в Width значение PngWrapper->GetWidth()
185           Записывает в Height значение PngWrapper->GetHeight()
186           Записывает в Format значение PngWrapper->GetFormat()
187           Записывает в BitDepth значение PngWrapper->GetBitDepth()
188           Записывает в LargestWidth значение RealWidth
189           Записывает в bFoundImage значение true
190           Записывает в bIsPng значение true
191           Записывает в ImageOffset значение IconDirEntry->dwImageOffset
192           Записывает в ImageSize значение IconDirEntry->dwBytesInRes
194         Фрагмент с неоднозначным синтаксисом — else
196       Если (BmpWrapper->SetCompressed(Buffer + IconDirEntry->dwImageOffset, (int64)IconDirEntry->dwBytesInRes))
199         Записывает в Width значение BmpWrapper->GetWidth()
200         Записывает в Height значение BmpWrapper->GetHeight()
201         Записывает в Format значение BmpWrapper->GetFormat()
202         Записывает в BitDepth значение BmpWrapper->GetBitDepth()
203         Записывает в LargestWidth значение RealWidth
204         Записывает в bFoundImage значение true
205         Записывает в bIsPng значение false
206         Записывает в ImageOffset значение IconDirEntry->dwImageOffset
207         Записывает в ImageSize значение IconDirEntry->dwBytesInRes
213 Если (bFoundImage)
215   Ветка препроцессора — #if WITH_UNREALPNG
216     Если (bIsPng)
218       Записывает в SubImageWrapper значение PngWrapper
220     Фрагмент с неоднозначным синтаксисом — else
223   Записывает в SubImageWrapper значение BmpWrapper
227 Возвращает bFoundImage
```

<a id="sym-1441670"></a>

## FIcoImageWrapper::FIcoImageWrapper

Source/Runtime/ImageWrapper/Private/Formats/IcoImageWrapper.h, строка 20 · prototype

```
FIcoImageWrapper::FIcoImageWrapper()
```

[Разбор связанной реализации](symbols-1442.md#sym-1441662)

Комментарий исходника

```
Default Constructor.
```

<a id="sym-1441671"></a>

## FIcoImageWrapper::Compress

Source/Runtime/ImageWrapper/Private/Formats/IcoImageWrapper.h, строка 26 · prototype

```
void FIcoImageWrapper::Compress(int32 Quality)
```

[Разбор связанной реализации](symbols-1442.md#sym-1441665)

<a id="sym-1441672"></a>

## FIcoImageWrapper::Uncompress

Source/Runtime/ImageWrapper/Private/Formats/IcoImageWrapper.h, строка 27 · prototype

```
void FIcoImageWrapper::Uncompress(const ERGBFormat InFormat,int32 InBitDepth)
```

[Разбор связанной реализации](symbols-1442.md#sym-1441666)

<a id="sym-1441673"></a>

## FIcoImageWrapper::SetCompressed

Source/Runtime/ImageWrapper/Private/Formats/IcoImageWrapper.h, строка 28 · prototype

```
bool FIcoImageWrapper::SetCompressed(const void * InCompressedData,int64 InCompressedSize)
```

[Разбор связанной реализации](symbols-1442.md#sym-1441667)

<a id="sym-1441674"></a>

## FIcoImageWrapper::GetRaw

Source/Runtime/ImageWrapper/Private/Formats/IcoImageWrapper.h, строка 29 · prototype

```
bool FIcoImageWrapper::GetRaw(const ERGBFormat InFormat,int32 InBitDepth,TArray64<uint8> & OutRawData)
```

[Разбор связанной реализации](symbols-1442.md#sym-1441668)

<a id="sym-1441675"></a>

## FIcoImageWrapper::CanSetRawFormat

Source/Runtime/ImageWrapper/Private/Formats/IcoImageWrapper.h, строка 31 · prototype

```
bool FIcoImageWrapper::CanSetRawFormat(const ERGBFormat InFormat,const int32 InBitDepth) const
```

[Разбор связанной реализации](symbols-1442.md#sym-1441663)

<a id="sym-1441676"></a>

## FIcoImageWrapper::GetSupportedRawFormat

Source/Runtime/ImageWrapper/Private/Formats/IcoImageWrapper.h, строка 32 · prototype

```
ERawImageFormat::Type FIcoImageWrapper::GetSupportedRawFormat(const ERawImageFormat::Type InFormat) const
```

[Разбор связанной реализации](symbols-1442.md#sym-1441664)

<a id="sym-1441677"></a>

## FIcoImageWrapper::LoadICOHeader

Source/Runtime/ImageWrapper/Private/Formats/IcoImageWrapper.h, строка 41 · prototype

```
bool FIcoImageWrapper::LoadICOHeader()
```

[Разбор связанной реализации](symbols-1442.md#sym-1441669)

Комментарий исходника

```
Load the header information.

@return true if successful
```

<a id="sym-1441678"></a>

## __anon8df9121b0111::ConvertTJpegPixelFormat

Source/Runtime/ImageWrapper/Private/Formats/JpegImageWrapper.cpp, строка 45 · function

```
int __anon8df9121b0111::ConvertTJpegPixelFormat(ERGBFormat InFormat)
```

AST · строки 45–56

```
49 Выбор ветви — switch (InFormat)
51   Ветка ERGBFormat::BGRA
51     Возвращает TJPF_BGRA
52   Ветка ERGBFormat::Gray
52     Возвращает TJPF_GRAY
53   Ветка ERGBFormat::RGBA
53     Возвращает TJPF_RGBA
54   Ветка default
54     Вызывает check(0)
54     Возвращает TJPF_RGBA
```

<a id="sym-1441679"></a>

## FJpegImageWrapper::FJpegImageWrapper

Source/Runtime/ImageWrapper/Private/Formats/JpegImageWrapper.cpp, строка 81 · function

```
FJpegImageWrapper::FJpegImageWrapper(int32 InNumComponents)
```

AST · строки 81–89

```
82 Инициализирует — : FImageWrapperBase() , NumComponents(InNumComponents) #if WITH_LIBJPEGTURBO , Decompressor(0)
87 Пустое тело функции.
```

<a id="sym-1441680"></a>

## FJpegImageWrapper::~FJpegImageWrapper

Source/Runtime/ImageWrapper/Private/Formats/JpegImageWrapper.cpp, строка 92 · function

```
FJpegImageWrapper::~FJpegImageWrapper()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 92–95

```
94 Вызывает Reset()
```

<a id="sym-1441681"></a>

## FJpegImageWrapper::Reset

Source/Runtime/ImageWrapper/Private/Formats/JpegImageWrapper.cpp, строка 97 · function

```
void FJpegImageWrapper::Reset()
```

AST · строки 97–111

```
99 Вызывает FImageWrapperBase::Reset()
101 Ветка препроцессора — #if WITH_LIBJPEGTURBO
102   Если (Decompressor)
104     Вызывает JPEG_SCOPE_CRITSEC()
106     Вызывает tjDestroy(Decompressor)
107     Записывает в Decompressor значение 0
```

<a id="sym-1441682"></a>

## FJpegImageWrapper::SetCompressed

Source/Runtime/ImageWrapper/Private/Formats/JpegImageWrapper.cpp, строка 116 · function

```
bool FJpegImageWrapper::SetCompressed(const void * InCompressedData,int64 InCompressedSize)
```

AST · строки 116–166

```
118 Ветка препроцессора — #if WITH_LIBJPEGTURBO
119   Возвращает SetCompressedTurbo(InCompressedData, InCompressedSize)
120   Ветка препроцессора — #else
122     Если (InCompressedSize < 0 || InCompressedSize > MAX_uint32)
124       Возвращает false
127     Объявляет — jpgd::jpeg_decoder_mem_stream jpeg_memStream((uint8*)InCompressedData, (uint32)InCompressedSize);
129     Объявляет — jpgd::jpeg_decoder decoder(&jpeg_memStream);
130     Если (decoder.get_error_code() != jpgd::JPGD_SUCCESS)
132       Возвращает false
135     Если ( ! FImageWrapperBase::SetCompressed(InCompressedData, InCompressedSize) )
137       Возвращает false
141     Записывает в BitDepth значение 8
143     Записывает в Width значение decoder.get_width()
144     Записывает в Height значение decoder.get_height()
146     Выбор ветви — switch (decoder.get_num_components())
148       Ветка 1
149         Записывает в Format значение ERGBFormat::Gray
150         Выходит из ближайшего цикла или switch — break;
151       Ветка 3
152         Записывает в Format значение ERGBFormat::RGBA
153         Выходит из ближайшего цикла или switch — break;
154       Ветка default
155         Возвращает false
158     Если ( ! FImageCoreUtils::IsImageImportPossible(Width,Height) )
160       Вызывает SetError(TEXT("Image dimensions are not possible to import"))
161       Возвращает false
164     Возвращает true
```

<a id="sym-1441683"></a>

## FJpegImageWrapper::CanSetRawFormat

Source/Runtime/ImageWrapper/Private/Formats/JpegImageWrapper.cpp, строка 170 · function

```
bool FJpegImageWrapper::CanSetRawFormat(const ERGBFormat InFormat,const int32 InBitDepth) const
```

AST · строки 170–173

```
172 Возвращает ((InFormat == ERGBFormat::RGBA || InFormat == ERGBFormat::BGRA || InFormat == ERGBFormat::Gray) && InBitDepth == 8)
```

<a id="sym-1441684"></a>

## FJpegImageWrapper::GetSupportedRawFormat

Source/Runtime/ImageWrapper/Private/Formats/JpegImageWrapper.cpp, строка 176 · function

```
ERawImageFormat::Type FJpegImageWrapper::GetSupportedRawFormat(const ERawImageFormat::Type InFormat) const
```

AST · строки 176–195

```
178 Выбор ветви — switch(InFormat)
180   Ветка ERawImageFormat::G8
181   Ветка ERawImageFormat::BGRA8
182     Возвращает InFormat
183   Ветка ERawImageFormat::BGRE8
184   Ветка ERawImageFormat::RGBA16
185   Ветка ERawImageFormat::RGBA16F
186   Ветка ERawImageFormat::RGBA32F
187   Ветка ERawImageFormat::G16
188   Ветка ERawImageFormat::R16F
189   Ветка ERawImageFormat::R32F
190     Возвращает ERawImageFormat::BGRA8
191   Ветка default
192     Вызывает check(0)
193     Возвращает ERawImageFormat::BGRA8
194 Операция — ;
```

<a id="sym-1441685"></a>

## FJpegImageWrapper::Compress

Source/Runtime/ImageWrapper/Private/Formats/JpegImageWrapper.cpp, строка 197 · function

```
void FJpegImageWrapper::Compress(int32 Quality)
```

AST · строки 197–262

```
199 Если (Quality == 0)
202   Записывает в Quality значение 85
204 Иначе
204   Если (Quality == (int32)EImageCompressionQuality::Uncompressed)
207     Записывает в Quality значение 100
209   Иначе
211     Вызывает ensure(Quality >= 1 && Quality <= 100)
213     Операция — #define JPEG_QUALITY_MIN 40
215     Записывает в Quality значение FMath::Clamp(Quality, JPEG_QUALITY_MIN, 100)
218 Ветка препроцессора — #if WITH_LIBJPEGTURBO
219   Вызывает CompressTurbo(Quality)
220   Ветка препроцессора — #else
221     Если (CompressedData.Num() == 0)
223       Вызывает JPEG_SCOPE_CRITSEC()
225       Вызывает check(RawData.Num())
226       Вызывает check(Width > 0)
227       Вызывает check(Height > 0)
230       Если (Format == ERGBFormat::BGRA)
232         Объявляет — FColor* Colors = (FColor*)RawData.GetData();
233         Объявляет — const int32 NumColors = RawData.Num() / 4;
234         Цикл — for(int32 ColorIndex = 0; ColorIndex < NumColors; ColorIndex++)
236           Записывает в Colors[ColorIndex].B значение Colors[ColorIndex].B ^ Colors[ColorIndex].R
237           Записывает в Colors[ColorIndex].R значение Colors[ColorIndex].R ^ Colors[ColorIndex].B
238           Записывает в Colors[ColorIndex].B значение Colors[ColorIndex].B ^ Colors[ColorIndex].R
247       Объявляет — int64_t OutBufferSize = std::max<int64>(RawData.Num(), 1024);
249       Вызывает CompressedData.Reset(OutBufferSize)
250       Вызывает CompressedData.AddUninitialized(OutBufferSize)
252       Объявляет — jpge::params Parameters;
253       Записывает в Parameters.m_quality значение Quality
254       Объявляет — bool bSuccess = jpge::compress_image_to_jpeg_file_in_memory( CompressedData.GetData(), OutBufferSize, Width, Height, NumComponents, RawData.GetData(), Parameters);
257       Вызывает check(bSuccess)
259       Вызывает CompressedData.RemoveAt((int64)OutBufferSize, CompressedData.Num() - (int64)OutBufferSize)
```

<a id="sym-1441686"></a>

## FJpegImageWrapper::Uncompress

Source/Runtime/ImageWrapper/Private/Formats/JpegImageWrapper.cpp, строка 265 · function

```
void FJpegImageWrapper::Uncompress(const ERGBFormat InFormat,int32 InBitDepth)
```

AST · строки 265–316

```
267 Ветка препроцессора — #if WITH_LIBJPEGTURBO
268   Вызывает UncompressTurbo(InFormat, InBitDepth)
269   Ветка препроцессора — #else
271     Если (RawData.Num() != 0)
273       Завершает вызов без значения
277     Объявляет — int Channels = 0;
278     Если ((InFormat == ERGBFormat::RGBA || InFormat == ERGBFormat::BGRA) && InBitDepth == 8)
280       Записывает в Channels значение 4
282     Иначе
282       Если (InFormat == ERGBFormat::Gray && InBitDepth == 8)
284         Записывает в Channels значение 1
286       Иначе
288         Вызывает check(false)
289         Завершает вызов без значения
292     Вызывает JPEG_SCOPE_CRITSEC()
294     Вызывает check(CompressedData.Num())
296     Объявляет — int32 NumColors;
297     Объявляет — int32 jpegWidth,jpegHeight;
298     Объявляет — uint8* OutData = jpgd::decompress_jpeg_image_from_memory( CompressedData.GetData(), CompressedData.Num(), &jpegWidth, &jpegHeight, &NumColors, Channels, (int)InFormat);
301     Если (OutData)
303       Записывает в Width значение jpegWidth
304       Записывает в Height значение jpegHeight
305       Вызывает RawData.Reset(Width * Height * Channels)
306       Вызывает RawData.AddUninitialized(Width * Height * Channels)
307       Вызывает FMemory::Memcpy(RawData.GetData(), OutData, RawData.Num())
308       Вызывает FMemory::Free(OutData)
310     Иначе
312       Вызывает UE_LOGF(LogImageWrapper, Error, "JPEG Decompress Error")
313       Вызывает RawData.Empty()
```

<a id="sym-1441687"></a>

## FJpegImageWrapper::SetCompressedTurbo

Source/Runtime/ImageWrapper/Private/Formats/JpegImageWrapper.cpp, строка 319 · function

```
bool FJpegImageWrapper::SetCompressedTurbo(const void * InCompressedData,int64 InCompressedSize)
```

AST · строки 319–365

```
322 Если ( ! FImageWrapperBase::SetCompressed(InCompressedData, InCompressedSize) )
324   Возвращает false
327 Вызывает JPEG_SCOPE_CRITSEC()
329 Вызывает check( Decompressor == 0 )
330 Записывает в Decompressor значение tjInitDecompress()
332 Объявляет — int ImageWidth;
333 Объявляет — int ImageHeight;
334 Объявляет — int SubSampling;
335 Объявляет — int ColorSpace;
336 Если (tjDecompressHeader3(Decompressor, reinterpret_cast<const uint8*>(InCompressedData), InCompressedSize, &ImageWidth, &ImageHeight, &SubSampling, &ColorSpace) != 0)
338   Вызывает SetError(TEXT("tjDecompressHeader3 failed"))
339   Возвращает false
342 Если (ColorSpace == TJCS_CMYK || ColorSpace == TJCS_YCCK)
344   Вызывает UE_LOGF(LogImageWrapper, Error, "Unsupported CMYK colorspace for JPEG, only Grayscale and RGB are supported")
345   Возвращает false
349 Записывает в Width значение ImageWidth
350 Записывает в Height значение ImageHeight
351 Записывает в BitDepth значение 8
354 Записывает в Format значение ( SubSampling == TJSAMP_GRAY ) ? ERGBFormat::Gray : ERGBFormat::BGRA
356 Если ( ! FImageCoreUtils::IsImageImportPossible(Width,Height) )
358   Вызывает SetError(TEXT("Image dimensions are not possible to import"))
359   Возвращает false
364 Возвращает true
```

<a id="sym-1441688"></a>

## FJpegImageWrapper::CompressTurbo

Source/Runtime/ImageWrapper/Private/Formats/JpegImageWrapper.cpp, строка 367 · function

```
void FJpegImageWrapper::CompressTurbo(int32 Quality)
```

AST · строки 367–413

```
369 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FJpegImageWrapper::CompressTurbo)
371 Если (CompressedData.Num() == 0)
373   Вызывает JPEG_SCOPE_CRITSEC()
376   Вызывает check( Quality >= JPEG_QUALITY_MIN && Quality <= 100 )
378   Вызывает check(RawData.Num())
379   Вызывает check(Width > 0)
380   Вызывает check(Height > 0)
381   Вызывает check(BitDepth == 8)
383   Объявляет — const int PixelFormat = ConvertTJpegPixelFormat(Format);
386   Объявляет — const int Subsampling = (NumComponents == 1 || Format == ERGBFormat::Gray) ? TJSAMP_GRAY : TJSAMP_420;
387   Объявляет — const int Flags = TJFLAG_NOREALLOC | TJFLAG_FASTDCT;
389   Объявляет — unsigned long OutBufferSize = tjBufSize(Width, Height, Subsampling);
390   Вызывает CompressedData.SetNum(OutBufferSize)
391   Объявляет — unsigned char* OutBuffer = CompressedData.GetData();
393   Объявляет — int BytesPerRow = GetBytesPerRow();
395   Объявляет — tjhandle Compressor = tjInitCompress();
397   Объявляет — const bool bSuccess = tjCompress2(Compressor, RawData.GetData(), Width, BytesPerRow, Height, PixelFormat, &OutBuffer, &OutBufferSize, Subsampling, Quality, Flags) == 0;
398   Вызывает check(bSuccess)
400   Вызывает tjDestroy(Compressor)
402   Если ( ! bSuccess )
404     Вызывает CompressedData.Empty()
405     Вызывает SetError(TEXT("tjCompress2 failed"))
407   Иначе
409     Вызывает check( CompressedData.GetData() == OutBuffer )
410     Вызывает CompressedData.SetNum(OutBufferSize)
```

<a id="sym-1441689"></a>

## FJpegImageWrapper::UncompressTurbo

Source/Runtime/ImageWrapper/Private/Formats/JpegImageWrapper.cpp, строка 415 · function

```
void FJpegImageWrapper::UncompressTurbo(const ERGBFormat InFormat,int32 InBitDepth)
```

AST · строки 415–459

```
417 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FJpegImageWrapper::UncompressTurbo)
420 Если (RawData.Num() != 0)
422   Завершает вызов без значения
426 Объявляет — int Channels = 0;
427 Если ((InFormat == ERGBFormat::RGBA || InFormat == ERGBFormat::BGRA) && InBitDepth == 8)
429   Записывает в Channels значение 4
431 Иначе
431   Если (InFormat == ERGBFormat::Gray && InBitDepth == 8)
433     Записывает в Channels значение 1
435   Иначе
437     Вызывает check(false)
438     Завершает вызов без значения
441 Вызывает JPEG_SCOPE_CRITSEC()
443 Вызывает check(Decompressor)
444 Вызывает check(CompressedData.Num())
446 Вызывает RawData.Reset(Width * Height * Channels)
447 Вызывает RawData.AddUninitialized(Width * Height * Channels)
448 Объявляет — const int PixelFormat = ConvertTJpegPixelFormat(InFormat);
449 Объявляет — const int Flags = TJFLAG_NOREALLOC | TJFLAG_FASTDCT;
452 Если (tjDecompress2(Decompressor, CompressedData.GetData(), CompressedData.Num(), RawData.GetData(), Width, 0, Height, PixelFormat, Flags) != 0)
454   Вызывает UE_LOGF(LogImageWrapper, Error, "JPEG Decompress Error - %ls", ANSI_TO_TCHAR(tj3GetErrorStr(Decompressor)))
455   Вызывает SetError(TEXT("tjDecompress2 failed"))
456   Вызывает RawData.Empty()
457   Завершает вызов без значения
```

<a id="sym-1441690"></a>

## FJpegImageWrapper::FJpegImageWrapper

Source/Runtime/ImageWrapper/Private/Formats/JpegImageWrapper.h, строка 26 · prototype

```
FJpegImageWrapper::FJpegImageWrapper(int32 InNumComponents=4)
```

[Разбор связанной реализации](symbols-1442.md#sym-1441679)

Комментарий исходника

```
NumComponents == 1 for GrayscaleJPEG , but not supported by TJPEG path so currently broken
```

<a id="sym-1441691"></a>

## FJpegImageWrapper::~FJpegImageWrapper

Source/Runtime/ImageWrapper/Private/Formats/JpegImageWrapper.h, строка 28 · prototype

```
FJpegImageWrapper::~FJpegImageWrapper()
```

[Разбор связанной реализации](symbols-1442.md#sym-1441680)

<a id="sym-1441692"></a>

## FJpegImageWrapper::Reset

Source/Runtime/ImageWrapper/Private/Formats/JpegImageWrapper.h, строка 29 · prototype

```
void FJpegImageWrapper::Reset()
```

[Разбор связанной реализации](symbols-1442.md#sym-1441681)

<a id="sym-1441693"></a>

## FJpegImageWrapper::SetCompressed

Source/Runtime/ImageWrapper/Private/Formats/JpegImageWrapper.h, строка 35 · prototype

```
bool FJpegImageWrapper::SetCompressed(const void * InCompressedData,int64 InCompressedSize)
```

[Разбор связанной реализации](symbols-1442.md#sym-1441682)

<a id="sym-1441694"></a>

## FJpegImageWrapper::Uncompress

Source/Runtime/ImageWrapper/Private/Formats/JpegImageWrapper.h, строка 36 · prototype

```
void FJpegImageWrapper::Uncompress(const ERGBFormat InFormat,int32 InBitDepth)
```

[Разбор связанной реализации](symbols-1442.md#sym-1441686)

<a id="sym-1441695"></a>

## FJpegImageWrapper::Compress

Source/Runtime/ImageWrapper/Private/Formats/JpegImageWrapper.h, строка 37 · prototype

```
void FJpegImageWrapper::Compress(int32 Quality)
```

[Разбор связанной реализации](symbols-1442.md#sym-1441685)

<a id="sym-1441696"></a>

## FJpegImageWrapper::CanSetRawFormat

Source/Runtime/ImageWrapper/Private/Formats/JpegImageWrapper.h, строка 39 · prototype

```
bool FJpegImageWrapper::CanSetRawFormat(const ERGBFormat InFormat,const int32 InBitDepth) const
```

[Разбор связанной реализации](symbols-1442.md#sym-1441683)

<a id="sym-1441697"></a>

## FJpegImageWrapper::GetSupportedRawFormat

Source/Runtime/ImageWrapper/Private/Formats/JpegImageWrapper.h, строка 40 · prototype

```
ERawImageFormat::Type FJpegImageWrapper::GetSupportedRawFormat(const ERawImageFormat::Type InFormat) const
```

[Разбор связанной реализации](symbols-1442.md#sym-1441684)

<a id="sym-1441698"></a>

## FJpegImageWrapper::SetCompressedTurbo

Source/Runtime/ImageWrapper/Private/Formats/JpegImageWrapper.h, строка 47 · prototype

```
bool FJpegImageWrapper::SetCompressedTurbo(const void * InCompressedData,int64 InCompressedSize)
```

[Разбор связанной реализации](symbols-1442.md#sym-1441687)

<a id="sym-1441699"></a>

## FJpegImageWrapper::CompressTurbo

Source/Runtime/ImageWrapper/Private/Formats/JpegImageWrapper.h, строка 48 · prototype

```
void FJpegImageWrapper::CompressTurbo(int32 Quality)
```

[Разбор связанной реализации](symbols-1442.md#sym-1441688)

<a id="sym-1441700"></a>

## FJpegImageWrapper::UncompressTurbo

Source/Runtime/ImageWrapper/Private/Formats/JpegImageWrapper.h, строка 49 · prototype

```
void FJpegImageWrapper::UncompressTurbo(const ERGBFormat InFormat,int32 InBitDepth)
```

[Разбор связанной реализации](symbols-1442.md#sym-1441689)

<a id="sym-1441701"></a>

## FPNGImageCRCError::FPNGImageCRCError

Source/Runtime/ImageWrapper/Private/Formats/PngImageWrapper.cpp, строка 32 · function

```
FPNGImageCRCError::FPNGImageCRCError(FString InErrorText)
```

AST · строки 32–34

```
33 Инициализирует — : ErrorText(MoveTemp(InErrorText))
34 Пустое тело функции.
```

<a id="sym-1441702"></a>

## PNGReadGuard::PNGReadGuard

Source/Runtime/ImageWrapper/Private/Formats/PngImageWrapper.cpp, строка 46 · function

```
PNGReadGuard::PNGReadGuard(png_structp * InReadStruct,png_infop * InInfo)
```

AST · строки 46–51

```
47 Инициализирует — : png_ptr(InReadStruct) , info_ptr(InInfo) , PNGRowPointers(NULL)
50 Пустое тело функции.
```

<a id="sym-1441703"></a>

## PNGReadGuard::~PNGReadGuard

Source/Runtime/ImageWrapper/Private/Formats/PngImageWrapper.cpp, строка 53 · function

```
PNGReadGuard::~PNGReadGuard()
```

AST · строки 53–60

```
55 Если (PNGRowPointers != NULL)
57   Вызывает png_free(*png_ptr, PNGRowPointers)
59 Вызывает png_destroy_read_struct(png_ptr, info_ptr, NULL)
```

<a id="sym-1441704"></a>

## PNGReadGuard::SetRowPointers

Source/Runtime/ImageWrapper/Private/Formats/PngImageWrapper.cpp, строка 62 · function

```
void PNGReadGuard::SetRowPointers(png_bytep * InRowPointers)
```

Выполняет присваивание PNGRowPointers из InRowPointers. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 62–65

```
64 Записывает в PNGRowPointers значение InRowPointers
```

<a id="sym-1441705"></a>

## PNGWriteGuard::PNGWriteGuard

Source/Runtime/ImageWrapper/Private/Formats/PngImageWrapper.cpp, строка 81 · function

```
PNGWriteGuard::PNGWriteGuard(png_structp * InWriteStruct,png_infop * InInfo)
```

AST · строки 81–86

```
82 Инициализирует — : PNGWriteStruct(InWriteStruct) , info_ptr(InInfo) , PNGRowPointers(NULL)
85 Пустое тело функции.
```

<a id="sym-1441706"></a>

## PNGWriteGuard::~PNGWriteGuard

Source/Runtime/ImageWrapper/Private/Formats/PngImageWrapper.cpp, строка 88 · function

```
PNGWriteGuard::~PNGWriteGuard()
```

AST · строки 88–96

```
90 Если (PNGRowPointers != NULL)
92   Вызывает png_free(*PNGWriteStruct, PNGRowPointers)
95 Вызывает png_destroy_write_struct(PNGWriteStruct, info_ptr)
```

<a id="sym-1441707"></a>

## PNGWriteGuard::SetRowPointers

Source/Runtime/ImageWrapper/Private/Formats/PngImageWrapper.cpp, строка 98 · function

```
void PNGWriteGuard::SetRowPointers(png_bytep * InRowPointers)
```

Выполняет присваивание PNGRowPointers из InRowPointers. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 98–101

```
100 Записывает в PNGRowPointers значение InRowPointers
```

<a id="sym-1441708"></a>

## FPngImageWrapper::FPngImageWrapper

Source/Runtime/ImageWrapper/Private/Formats/PngImageWrapper.cpp, строка 116 · function

```
FPngImageWrapper::FPngImageWrapper()
```

AST · строки 116–121

```
117 Инициализирует — : FImageWrapperBase() , ReadOffset(0) , ColorType(0) , Channels(0)
121 Пустое тело функции.
```

<a id="sym-1441709"></a>

## FPngImageWrapper::CanSetRawFormat

Source/Runtime/ImageWrapper/Private/Formats/PngImageWrapper.cpp, строка 128 · function

```
bool FPngImageWrapper::CanSetRawFormat(const ERGBFormat InFormat,const int32 InBitDepth) const
```

AST · строки 128–132

```
130 Возвращает (InFormat == ERGBFormat::RGBA || InFormat == ERGBFormat::BGRA || InFormat == ERGBFormat::Gray) && ( InBitDepth == 8 || InBitDepth == 16 )
```

<a id="sym-1441710"></a>

## FPngImageWrapper::GetSupportedRawFormat

Source/Runtime/ImageWrapper/Private/Formats/PngImageWrapper.cpp, строка 135 · function

```
ERawImageFormat::Type FPngImageWrapper::GetSupportedRawFormat(const ERawImageFormat::Type InFormat) const
```

AST · строки 135–154

```
137 Выбор ветви — switch(InFormat)
139   Ветка ERawImageFormat::G8
140   Ветка ERawImageFormat::BGRA8
141   Ветка ERawImageFormat::RGBA16
142   Ветка ERawImageFormat::G16
143     Возвращает InFormat
144   Ветка ERawImageFormat::BGRE8
145   Ветка ERawImageFormat::RGBA16F
146   Ветка ERawImageFormat::RGBA32F
147   Ветка ERawImageFormat::R16F
148   Ветка ERawImageFormat::R32F
149     Возвращает ERawImageFormat::RGBA16
150   Ветка default
151     Вызывает check(0)
152     Возвращает ERawImageFormat::BGRA8
153 Операция — ;
```

<a id="sym-1441711"></a>

## FPngImageWrapper::Compress

Source/Runtime/ImageWrapper/Private/Formats/PngImageWrapper.cpp, строка 156 · function

```
void FPngImageWrapper::Compress(int32 Quality)
```

AST с фрагментами · строки 156–284

```
158 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPngImageWrapper::Compress)
160 Если (!CompressedData.Num())
163   Ветка препроцессора — #if PLATFORM_ANDROID
165     Объявляет — FScopeLock PNGLock(&GPNGSection);
168   Вызывает check(RawData.Num())
169   Вызывает check(Width > 0)
170   Вызывает check(Height > 0)
173   Записывает в ReadOffset значение 0
175   Объявляет — png_structp png_ptr = png_create_write_struct_2(PNG_LIBPNG_VER_STRING, this, FPngImageWrapper::user_error_fn, FPngImageWrapper::user_warning_fn, NULL, FPngImageWrapper::user_malloc, FPngImageWrapper::user_free);
176   Вызывает check(png_ptr)
178   Объявляет — png_infop info_ptr = png_create_info_struct(png_ptr);
179   Вызывает check(info_ptr)
181   Объявляет — png_bytep* row_pointers = (png_bytep*) png_malloc( png_ptr, Height*sizeof(png_bytep) );
183   Объявляет — PNGWriteGuard PNGGuard(&png_ptr, &info_ptr);
184   Вызывает PNGGuard.SetRowPointers( row_pointers )
187   Ветка препроцессора — #if PLATFORM_ANDROID
189     Если (setjmp(SetjmpBuffer) != 0)
189       Операция — 
190     Ветка препроцессора — #else
192       Если (setjmp(png_jmpbuf(png_ptr)) != 0)
195         Вызывает CompressedData.Empty()
196         Вызывает UE_LOGF(LogImageWrapper, Error, "PNG Compress Error")
197         Завершает вызов без значения
204       Объявляет — int ZlibLevel = 3;
206       Если ( Quality != 0 )
208         Если ( Quality == (int32)EImageCompressionQuality::Uncompressed )
210           Записывает в ZlibLevel значение 0
212         Иначе
212           Если ( -Quality >= 1 && -Quality <= 9 )
215             Записывает в ZlibLevel значение -Quality
217           Иначе
217             Если ( Quality >= 20 && Quality <= 100 )
222             Иначе
224               Вызывает UE_LOGF(LogImageWrapper, Warning, "PNG Quality ZlibLevel out of range %d", Quality )
228       Вызывает PNGGuard.MetadataKeyValuePairs.Reserve(TextBlocks.Num())
229       Вызывает PNGGuard.MetadataStrings.Reserve(TextBlocks.Num() * 2)
231       Перебор — for (auto& Block : TextBlocks)
233         Объявляет — png_text info {};
234         Записывает в info.compression значение PNG_TEXT_COMPRESSION_NONE
236         Вызывает PNGGuard.MetadataStrings.Emplace((*Block.Key))
237         Записывает в info.key значение (char*)*PNGGuard.MetadataStrings.Last()
239         Вызывает PNGGuard.MetadataStrings.Emplace((*Block.Value))
240         Записывает в info.text значение (char*)*PNGGuard.MetadataStrings.Last()
242         Вызывает PNGGuard.MetadataKeyValuePairs.Add(info)
245       Вызывает png_set_text(png_ptr, info_ptr, PNGGuard.MetadataKeyValuePairs.GetData(), PNGGuard.MetadataKeyValuePairs.Num())
247       Вызывает png_set_compression_level(png_ptr, ZlibLevel)
248       Вызывает png_set_IHDR(png_ptr, info_ptr, Width, Height, BitDepth, (Format == ERGBFormat::Gray) ? PNG_COLOR_TYPE_GRAY : PNG_COLOR_TYPE_RGBA, PNG_INTERLACE_NONE, PNG_COMPRESSION_TYPE_DEFAULT, PNG_FILTER_TYPE_DEFAULT)
249       Вызывает png_set_write_fn(png_ptr, this, FPngImageWrapper::user_write_compressed, FPngImageWrapper::user_flush_data)
255       Если (Quality == (int32)EImageCompressionQuality::Uncompressed)
257         Вызывает png_set_filter(png_ptr, 0, PNG_FILTER_UP | PNG_FILTER_VALUE_UP)
260       Объявляет — const uint64 PixelChannels = (Format == ERGBFormat::Gray) ? 1 : 4;
261       Объявляет — const uint64 BytesPerPixel = (BitDepth * PixelChannels) / 8;
262       Объявляет — const uint64 BytesPerRow = BytesPerPixel * Width;
264       Цикл — for (int64 i = 0; i < Height; i++)
266         Записывает в row_pointers[i] значение &RawData[i * BytesPerRow]
268       Вызывает png_set_rows(png_ptr, info_ptr, row_pointers)
270       Объявляет — uint32 Transform = (Format == ERGBFormat::BGRA) ? PNG_TRANSFORM_BGR : PNG_TRANSFORM_IDENTITY;
273       Ветка препроцессора — #if PLATFORM_LITTLE_ENDIAN
275         Если (BitDepth == 16)
277           Обновляет Transform операцией |= с PNG_TRANSFORM_SWAP_ENDIAN
281       Вызывает png_write_png(png_ptr, info_ptr, Transform, NULL)
```

<a id="sym-1441712"></a>

## FPngImageWrapper::Reset

Source/Runtime/ImageWrapper/Private/Formats/PngImageWrapper.cpp, строка 287 · function

```
void FPngImageWrapper::Reset()
```

AST · строки 287–294

```
289 Вызывает FImageWrapperBase::Reset()
291 Записывает в ReadOffset значение 0
292 Записывает в ColorType значение 0
293 Записывает в Channels значение 0
```

<a id="sym-1441713"></a>

## FPngImageWrapper::SetCompressed

Source/Runtime/ImageWrapper/Private/Formats/PngImageWrapper.cpp, строка 297 · function

```
bool FPngImageWrapper::SetCompressed(const void * InCompressedData,int64 InCompressedSize)
```

AST · строки 297–357

```
299 Если ( ! FImageWrapperBase::SetCompressed(InCompressedData, InCompressedSize) )
301   Возвращает false
304 Если ( ! LoadPNGHeader() )
306   Возвращает false
309 Если ((BitDepth == 1 || BitDepth == 2 || BitDepth == 4) && ((ColorType & PNG_COLOR_MASK_ALPHA) == 0))
313   Если ((ColorType == PNG_COLOR_TYPE_PALETTE) || (ColorType == PNG_COLOR_TYPE_GRAY))
325     Если (!RawData.Num())
327       Вызывает check(CompressedData.Num())
328       Вызывает UncompressPNGData(Format, 8)
333   Иначе
333     Если (ColorType == PNG_COLOR_TYPE_RGB)
339 Если ( (Format == ERGBFormat::BGRA || Format == ERGBFormat::RGBA || Format == ERGBFormat::Gray) && (BitDepth == 8 || BitDepth == 16) )
343   Если ( ! FImageCoreUtils::IsImageImportPossible(Width,Height) )
345     Вызывает SetError(TEXT("Image dimensions are not possible to import"))
346     Возвращает false
349   Возвращает true
351 Иначе
354   Вызывает UE_LOGF(LogImageWrapper, Warning, "PNG Unsupported Format")
355   Возвращает false
```

<a id="sym-1441714"></a>

## FPngImageWrapper::Uncompress

Source/Runtime/ImageWrapper/Private/Formats/PngImageWrapper.cpp, строка 360 · function

```
void FPngImageWrapper::Uncompress(const ERGBFormat InFormat,const int32 InBitDepth)
```

AST · строки 360–367

```
362 Если (!RawData.Num() || InFormat != Format || InBitDepth != BitDepth)
364   Вызывает check(CompressedData.Num())
365   Вызывает UncompressPNGData(InFormat, InBitDepth)
```

<a id="sym-1441715"></a>

## FPngImageWrapper::UncompressPNGData

Source/Runtime/ImageWrapper/Private/Formats/PngImageWrapper.cpp, строка 370 · function

```
void FPngImageWrapper::UncompressPNGData(const ERGBFormat InFormat,const int32 InBitDepth)
```

AST с фрагментами · строки 370–544

```
373 Ветка препроцессора — #if PLATFORM_ANDROID
375   Объявляет — FScopeLock PNGLock(&GPNGSection);
378 Вызывает check(CompressedData.Num())
379 Вызывает check(Width > 0)
380 Вызывает check(Height > 0)
383 Вызывает check(InFormat == ERGBFormat::BGRA || InFormat == ERGBFormat::RGBA || InFormat == ERGBFormat::Gray)
384 Вызывает check(InBitDepth == 1 || InBitDepth == 2 || InBitDepth == 4 || InBitDepth == 8 || InBitDepth == 16)
387 Если (Height > PNG_UINT_32_MAX / sizeof(png_bytep))
389   Вызывает RawData.Empty()
390   Вызывает UE_LOGF(LogImageWrapper, Error, "PNG image too high to process with libPNG")
391   Завершает вызов без значения
395 Записывает в ReadOffset значение 0
397 Объявляет — png_structp png_ptr = png_create_read_struct_2(PNG_LIBPNG_VER_STRING, this, FPngImageWrapper::user_error_fn, FPngImageWrapper::user_warning_fn, NULL, FPngImageWrapper::user_malloc, FPngImageWrapper::user_free);
398 Вызывает check(png_ptr)
400 Объявляет — png_infop info_ptr = png_create_info_struct(png_ptr);
401 Вызывает check(info_ptr)
403 Ветка препроцессора — #if !PLATFORM_EXCEPTIONS_DISABLED
404   Фрагмент с неоднозначным синтаксисом — try
407 Объявляет — png_bytep* row_pointers = (png_bytep*) png_malloc( png_ptr, Height*sizeof(png_bytep) );
408 Объявляет — PNGReadGuard PNGGuard( &png_ptr, &info_ptr );
409 Вызывает PNGGuard.SetRowPointers(row_pointers)
412 Ветка препроцессора — #if PLATFORM_ANDROID
414   Если (setjmp(SetjmpBuffer) != 0)
414     Операция — 
415   Ветка препроцессора — #else
417     Если (setjmp(png_jmpbuf(png_ptr)) != 0)
420       Вызывает RawData.Empty()
421       Вызывает UE_LOGF(LogImageWrapper, Error, "PNG Decompress Error")
422       Завершает вызов без значения
428     Вызывает png_set_read_fn(png_ptr, this, FPngImageWrapper::user_read_compressed)
431     Вызывает png_read_info(png_ptr, info_ptr)
434     Вызывает png_set_expand(png_ptr)
437     Если ((ColorType & PNG_COLOR_MASK_ALPHA) == 0 && (InFormat == ERGBFormat::BGRA || InFormat == ERGBFormat::RGBA))
439       Если (InBitDepth == 8)
441         Вызывает png_set_add_alpha(png_ptr, 0xff , PNG_FILLER_AFTER)
443       Иначе
443         Если (InBitDepth == 16)
445           Вызывает png_set_add_alpha(png_ptr, 0xffff , PNG_FILLER_AFTER)
450     Объявляет — const uint64 PixelChannels = (InFormat == ERGBFormat::Gray) ? 1 : 4;
451     Объявляет — const uint64 BytesPerPixel = (InBitDepth * PixelChannels) / 8;
452     Вызывает check(BytesPerPixel > 0)
454     Объявляет — const int64 BytesPerRow = BytesPerPixel * Width;
455     Вызывает check(Height <= MAX_int64 / BytesPerRow)
456     Объявляет — const int64 TotalBytes = Height * BytesPerRow;
458     Вызывает RawData.Empty(TotalBytes)
459     Вызывает RawData.AddUninitialized(TotalBytes)
461     Цикл — for (int64 i = 0; i < Height; i++)
463       Записывает в row_pointers[i] значение &RawData[i * BytesPerRow]
465     Вызывает png_set_rows(png_ptr, info_ptr, row_pointers)
468     Если (InFormat == ERGBFormat::BGRA)
470       Вызывает png_set_bgr(png_ptr)
474     Ветка препроцессора — #if PLATFORM_LITTLE_ENDIAN
476       Если (BitDepth == 16)
478         Вызывает png_set_swap(png_ptr)
487     Если ((ColorType & PNG_COLOR_MASK_COLOR) == 0 && (InFormat == ERGBFormat::RGBA || InFormat == ERGBFormat::BGRA))
490       Вызывает png_set_gray_to_rgb(png_ptr)
494     Если ((ColorType & PNG_COLOR_MASK_COLOR) != 0 && InFormat == ERGBFormat::Gray)
496       Вызывает png_set_rgb_to_gray_fixed(png_ptr, PNG_ERROR_ACTION_WARN, -1, -1)
500     Если (InFormat == ERGBFormat::Gray)
505       Вызывает png_set_strip_alpha(png_ptr)
509     Если (BitDepth == 16 && InBitDepth == 8)
511       Вызывает png_set_scale_16(png_ptr)
515     Если (BitDepth <= 8 && InBitDepth == 16)
517       Вызывает png_set_expand_16(png_ptr)
521     Операция — (void)png_set_interlace_handling(png_ptr)
522     Вызывает png_read_update_info(png_ptr, info_ptr)
525     Вызывает png_read_image(png_ptr, row_pointers)
527     Вызывает png_read_end(png_ptr, info_ptr)
530 Ветка препроцессора — #if !PLATFORM_EXCEPTIONS_DISABLED
531   Вложенное определение — catch (const FPNGImageCRCError& e)
542 Записывает в Format значение InFormat
543 Записывает в BitDepth значение InBitDepth
```

<a id="sym-1441716"></a>

## FPngImageWrapper::IsPNG

Source/Runtime/ImageWrapper/Private/Formats/PngImageWrapper.cpp, строка 551 · function

```
bool FPngImageWrapper::IsPNG() const
```

AST · строки 551–564

```
553 Вызывает check(CompressedData.Num())
555 Объявляет — const int32 PNGSigSize = sizeof(png_size_t);
557 Если (CompressedData.Num() > PNGSigSize)
559   Объявляет — png_size_t PNGSignature = *reinterpret_cast<const png_size_t*>(CompressedData.GetData());
560   Возвращает (0 == png_sig_cmp(reinterpret_cast<png_bytep>(&PNGSignature), 0, PNGSigSize))
563 Возвращает false
```

<a id="sym-1441717"></a>

## FPngImageWrapper::LoadPNGHeader

Source/Runtime/ImageWrapper/Private/Formats/PngImageWrapper.cpp, строка 566 · function

```
bool FPngImageWrapper::LoadPNGHeader()
```

AST с фрагментами · строки 566–658

```
568 Вызывает check(CompressedData.Num())
571 Если (IsPNG())
573   Ветка препроцессора — #if PLATFORM_ANDROID
575     Объявляет — FScopeLock PNGLock(&GPNGSection);
578   Объявляет — png_structp png_ptr = png_create_read_struct_2(PNG_LIBPNG_VER_STRING, this, FPngImageWrapper::user_error_fn, FPngImageWrapper::user_warning_fn, NULL, FPngImageWrapper::user_malloc, FPngImageWrapper::user_free);
579   Вызывает check(png_ptr)
581   Объявляет — png_infop info_ptr = png_create_info_struct(png_ptr);
582   Вызывает check(info_ptr)
584   Объявляет — PNGReadGuard PNGGuard(&png_ptr, &info_ptr);
587   Ветка препроцессора — #if PLATFORM_ANDROID
589     Если (setjmp(SetjmpBuffer) != 0)
589       Операция — 
590     Ветка препроцессора — #else
592       Если (setjmp(png_jmpbuf(png_ptr)) != 0)
595         Вызывает UE_LOGF(LogImageWrapper, Error, "PNG Header Error")
596         Возвращает false
602       Ветка препроцессора — #if !PLATFORM_EXCEPTIONS_DISABLED
603         Фрагмент с неоднозначным синтаксисом — try
606       Вызывает png_set_read_fn(png_ptr, this, FPngImageWrapper::user_read_compressed)
608       Вызывает png_read_info(png_ptr, info_ptr)
610       Записывает в Width значение info_ptr->width
611       Записывает в Height значение info_ptr->height
612       Записывает в ColorType значение info_ptr->color_type
613       Записывает в BitDepth значение info_ptr->bit_depth
614       Записывает в Channels значение info_ptr->channels
615       Если (info_ptr->valid & PNG_INFO_tRNS)
617         Записывает в Format значение ERGBFormat::RGBA
619       Иначе
621         Записывает в Format значение (ColorType & PNG_COLOR_MASK_COLOR || ColorType & PNG_COLOR_MASK_ALPHA) ? ERGBFormat::RGBA : ERGBFormat::Gray
624       Если (Format == ERGBFormat::RGBA && BitDepth <= 8)
626         Записывает в Format значение ERGBFormat::BGRA
630       Вызывает TextBlocks.Reset()
631       Объявляет — png_textp TextPointers = nullptr;
632       Объявляет — int32 NumTextBlocks = 0;
633       Если (png_get_text(png_ptr, info_ptr, &TextPointers, &NumTextBlocks) != 0)
635         Цикл — for (int32 Index = 0; Index < NumTextBlocks; Index++)
637           Вызывает TextBlocks.Add(TextPointers[Index].key, TextPointers[Index].text)
641       Ветка препроцессора — #if !PLATFORM_EXCEPTIONS_DISABLED
642         Вложенное определение — catch (const FPNGImageCRCError& e)
654       Возвращает true
657 Возвращает false
```

<a id="sym-1441718"></a>

## FPngImageWrapper::SupportsMetadata

Source/Runtime/ImageWrapper/Private/Formats/PngImageWrapper.cpp, строка 660 · function

```
bool FPngImageWrapper::SupportsMetadata() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 660–663

```
662 Возвращает true
```

<a id="sym-1441719"></a>

## FPngImageWrapper::AddMetadata

Source/Runtime/ImageWrapper/Private/Formats/PngImageWrapper.cpp, строка 665 · function

```
void FPngImageWrapper::AddMetadata(const FString & InKey,const FString & InValue)
```

Передаёт управление TextBlocks.Add с аргументами InKey, InValue. Сам вызов записан как отдельная инструкция.

AST · строки 665–668

```
667 Вызывает TextBlocks.Add(InKey, InValue)
```

<a id="sym-1441720"></a>

## FPngImageWrapper::GetMetadata

Source/Runtime/ImageWrapper/Private/Formats/PngImageWrapper.cpp, строка 670 · function

```
void FPngImageWrapper::GetMetadata(TStringMap & OutMetadata) const
```

Выполняет присваивание OutMetadata из TextBlocks. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 670–673

```
672 Записывает в OutMetadata значение TextBlocks
```

<a id="sym-1441721"></a>

## FPngImageWrapper::user_read_compressed

Source/Runtime/ImageWrapper/Private/Formats/PngImageWrapper.cpp, строка 678 · function

```
void FPngImageWrapper::user_read_compressed(png_structp png_ptr,png_bytep data,png_size_t length)
```

AST с фрагментами · строки 678–698

```
680 Объявляет — FPngImageWrapper* ctx = (FPngImageWrapper*)png_get_io_ptr(png_ptr);
681 Если (IntFitsIn<int64>(length) == false)
683   Вызывает UE_LOGF(LogImageWrapper, Warning, "Bad PNG read length: %llu", length)
684   Вызывает ctx->SetError(TEXT("Invalid length in read_compressed"))
685   Завершает вызов без значения
688 Объявляет — FGuardedInt64 GuardedEndOffset = FGuardedInt64(ctx->ReadOffset) + length;
689 Если (GuardedEndOffset.InvalidOrGreaterThan(ctx->CompressedData.Num()))
691   Вызывает UE_LOG(LogImageWrapper, Warning, TEXT("Bad PNG read position: offset %" INT64_FMT " num %lld length: %llu"), ctx->ReadOffset, ctx->CompressedData.Num(), length)
692   Вызывает ctx->SetError(TEXT("Invalid read position for CompressedData."))
693   Завершает вызов без значения
696 Вызывает FMemory::Memcpy(data, &ctx->CompressedData[ctx->ReadOffset], length)
697 Записывает в ctx->ReadOffset значение GuardedEndOffset.Get(0)
```

<a id="sym-1441722"></a>

## FPngImageWrapper::user_write_compressed

Source/Runtime/ImageWrapper/Private/Formats/PngImageWrapper.cpp, строка 701 · function

```
void FPngImageWrapper::user_write_compressed(png_structp png_ptr,png_bytep data,png_size_t length)
```

AST · строки 701–707

```
703 Объявляет — FPngImageWrapper* ctx = (FPngImageWrapper*) png_get_io_ptr(png_ptr);
705 Объявляет — int64 Offset = ctx->CompressedData.AddUninitialized(length);
706 Вызывает FMemory::Memcpy(&ctx->CompressedData[Offset], data, length)
```

<a id="sym-1441723"></a>

## FPngImageWrapper::user_flush_data

Source/Runtime/ImageWrapper/Private/Formats/PngImageWrapper.cpp, строка 710 · function

```
void FPngImageWrapper::user_flush_data(png_structp png_ptr)
```

AST · строки 710–712

```
711 Пустое тело функции.
```

<a id="sym-1441724"></a>

## FPngImageWrapper::user_error_fn

Source/Runtime/ImageWrapper/Private/Formats/PngImageWrapper.cpp, строка 715 · function

```
void FPngImageWrapper::user_error_fn(png_structp png_ptr,png_const_charp error_msg)
```

AST · строки 715–747

```
717 Объявляет — FPngImageWrapper* ctx = (FPngImageWrapper*)png_get_error_ptr(png_ptr);
720 Объявляет — FString ErrorMsg = ANSI_TO_TCHAR(error_msg);
721 Вызывает ctx->SetError(*ErrorMsg)
723 Вызывает UE_LOGF(LogImageWrapper, Error, "PNG Error(%ls): %ls", ctx->DebugImageName != nullptr ? ctx->DebugImageName : TEXT(""), *ErrorMsg)
725 Ветка препроцессора — #if !PLATFORM_EXCEPTIONS_DISABLED
732   Если (ErrorMsg.Contains(TEXT("CRC error")))
734     Выбрасывает исключение — throw FPNGImageCRCError(ErrorMsg);
741 Ветка препроцессора — #if PLATFORM_ANDROID
744   Вызывает longjmp(ctx->SetjmpBuffer, 1)
```

<a id="sym-1441725"></a>

## FPngImageWrapper::user_warning_fn

Source/Runtime/ImageWrapper/Private/Formats/PngImageWrapper.cpp, строка 750 · function

```
void FPngImageWrapper::user_warning_fn(png_structp png_ptr,png_const_charp warning_msg)
```

AST · строки 750–765

```
752 Объявляет — FPngImageWrapper* ctx = (FPngImageWrapper*)png_get_error_ptr(png_ptr);
753 Объявляет — const TCHAR* LocalDebugImageName = ctx != nullptr ? ctx->DebugImageName : nullptr;
757 Если (FPlatformString::Strncmp(warning_msg, "iCCP:", 5) == 0)
759   Вызывает UE_LOGF(LogImageWrapper, Verbose, "PNG Warning(%ls) %ls", LocalDebugImageName != nullptr ? LocalDebugImageName : TEXT(""), ANSI_TO_TCHAR(warning_msg))
761 Иначе
763   Вызывает UE_LOGF(LogImageWrapper, Warning, "PNG Warning(%ls) %ls", LocalDebugImageName != nullptr ? LocalDebugImageName : TEXT(""), ANSI_TO_TCHAR(warning_msg))
```

<a id="sym-1441726"></a>

## FPngImageWrapper::user_malloc

Source/Runtime/ImageWrapper/Private/Formats/PngImageWrapper.cpp, строка 767 · function

```
void * FPngImageWrapper::user_malloc(png_structp,png_size_t size)
```

AST · строки 767–771

```
769 Вызывает check(size > 0)
770 Возвращает FMemory::Malloc(size)
```

<a id="sym-1441727"></a>

## FPngImageWrapper::user_free

Source/Runtime/ImageWrapper/Private/Formats/PngImageWrapper.cpp, строка 773 · function

```
void FPngImageWrapper::user_free(png_structp,png_voidp struct_ptr)
```

AST · строки 773–777

```
775 Вызывает check(struct_ptr)
776 Вызывает FMemory::Free(struct_ptr)
```

<a id="sym-1441728"></a>

## FPngImageWrapper::FPngImageWrapper

Source/Runtime/ImageWrapper/Private/Formats/PngImageWrapper.h, строка 42 · prototype

```
FPngImageWrapper::FPngImageWrapper()
```

[Разбор связанной реализации](symbols-1442.md#sym-1441708)

Комментарий исходника

```
Default Constructor.
```

<a id="sym-1441729"></a>

## FPngImageWrapper::Compress

Source/Runtime/ImageWrapper/Private/Formats/PngImageWrapper.h, строка 48 · prototype

```
void FPngImageWrapper::Compress(int32 Quality)
```

[Разбор связанной реализации](symbols-1442.md#sym-1441711)

<a id="sym-1441730"></a>

## FPngImageWrapper::Reset

Source/Runtime/ImageWrapper/Private/Formats/PngImageWrapper.h, строка 49 · prototype

```
void FPngImageWrapper::Reset()
```

[Разбор связанной реализации](symbols-1442.md#sym-1441712)

<a id="sym-1441731"></a>

## FPngImageWrapper::SetCompressed

Source/Runtime/ImageWrapper/Private/Formats/PngImageWrapper.h, строка 50 · prototype

```
bool FPngImageWrapper::SetCompressed(const void * InCompressedData,int64 InCompressedSize)
```

[Разбор связанной реализации](symbols-1442.md#sym-1441713)

<a id="sym-1441732"></a>

## FPngImageWrapper::Uncompress

Source/Runtime/ImageWrapper/Private/Formats/PngImageWrapper.h, строка 51 · prototype

```
void FPngImageWrapper::Uncompress(const ERGBFormat InFormat,int32 InBitDepth)
```

[Разбор связанной реализации](symbols-1442.md#sym-1441714)

<a id="sym-1441733"></a>

## FPngImageWrapper::CanSetRawFormat

Source/Runtime/ImageWrapper/Private/Formats/PngImageWrapper.h, строка 53 · prototype

```
bool FPngImageWrapper::CanSetRawFormat(const ERGBFormat InFormat,const int32 InBitDepth) const
```

[Разбор связанной реализации](symbols-1442.md#sym-1441709)

<a id="sym-1441734"></a>

## FPngImageWrapper::GetSupportedRawFormat

Source/Runtime/ImageWrapper/Private/Formats/PngImageWrapper.h, строка 54 · prototype

```
ERawImageFormat::Type FPngImageWrapper::GetSupportedRawFormat(const ERawImageFormat::Type InFormat) const
```

[Разбор связанной реализации](symbols-1442.md#sym-1441710)

<a id="sym-1441735"></a>

## FPngImageWrapper::SupportsMetadata

Source/Runtime/ImageWrapper/Private/Formats/PngImageWrapper.h, строка 61 · prototype

```
bool FPngImageWrapper::SupportsMetadata() const
```

[Разбор связанной реализации](symbols-1442.md#sym-1441718)

Комментарий исходника

```
Does this image type support embedded metadata in its header?

PNG is an example of an image type which supports adding user-defined metadata to its header.
```

<a id="sym-1441736"></a>

## FPngImageWrapper::AddMetadata

Source/Runtime/ImageWrapper/Private/Formats/PngImageWrapper.h, строка 69 · prototype

```
void FPngImageWrapper::AddMetadata(const FString & InKey,const FString & InValue)
```

[Разбор связанной реализации](symbols-1442.md#sym-1441719)

Комментарий исходника

```
Adds a key and value to this image's metadata.  Will be saved in the image's header and restored when the image is loaded.

@param InKey Metadata consists of key value pairs.
@param InValue Metadata consists of key value pairs.
```

<a id="sym-1441737"></a>

## FPngImageWrapper::GetMetadata

Source/Runtime/ImageWrapper/Private/Formats/PngImageWrapper.h, строка 76 · prototype

```
void FPngImageWrapper::GetMetadata(TStringMap & OutMetadata) const
```

[Разбор связанной реализации](symbols-1442.md#sym-1441720)

Комментарий исходника

```
Copies this image's metadata to the caller's map.

@param OutMetadata A copy of this image's metadata.
```

<a id="sym-1441738"></a>

## FPngImageWrapper::IsPNG

Source/Runtime/ImageWrapper/Private/Formats/PngImageWrapper.h, строка 85 · prototype

```
bool FPngImageWrapper::IsPNG() const
```

[Разбор связанной реализации](symbols-1442.md#sym-1441716)

Комментарий исходника

```
Query whether this is a valid PNG type.

@return true if data a PNG
```

<a id="sym-1441739"></a>

## FPngImageWrapper::LoadPNGHeader

Source/Runtime/ImageWrapper/Private/Formats/PngImageWrapper.h, строка 92 · prototype

```
bool FPngImageWrapper::LoadPNGHeader()
```

[Разбор связанной реализации](symbols-1442.md#sym-1441717)

Комментарий исходника

```
Load the header information, returns true if successful.

@return true if successful
```

<a id="sym-1441740"></a>

## FPngImageWrapper::UncompressPNGData

Source/Runtime/ImageWrapper/Private/Formats/PngImageWrapper.h, строка 95 · prototype

```
void FPngImageWrapper::UncompressPNGData(const ERGBFormat InFormat,const int32 InBitDepth)
```

[Разбор связанной реализации](symbols-1442.md#sym-1441715)

Комментарий исходника

```
Helper function used to uncompress PNG data from a buffer
```

<a id="sym-1441741"></a>

## FPngImageWrapper::user_read_compressed

Source/Runtime/ImageWrapper/Private/Formats/PngImageWrapper.h, строка 100 · prototype

```
void FPngImageWrapper::user_read_compressed(png_structp png_ptr,png_bytep data,png_size_t length)
```

[Разбор связанной реализации](symbols-1442.md#sym-1441721)

Комментарий исходника

```
Callbacks for the pnglibs
```

<a id="sym-1441742"></a>

## FPngImageWrapper::user_write_compressed

Source/Runtime/ImageWrapper/Private/Formats/PngImageWrapper.h, строка 101 · prototype

```
void FPngImageWrapper::user_write_compressed(png_structp png_ptr,png_bytep data,png_size_t length)
```

[Разбор связанной реализации](symbols-1442.md#sym-1441722)

<a id="sym-1441743"></a>

## FPngImageWrapper::user_flush_data

Source/Runtime/ImageWrapper/Private/Formats/PngImageWrapper.h, строка 102 · prototype

```
void FPngImageWrapper::user_flush_data(png_structp png_ptr)
```

[Разбор связанной реализации](symbols-1442.md#sym-1441723)

<a id="sym-1441744"></a>

## FPngImageWrapper::user_error_fn

Source/Runtime/ImageWrapper/Private/Formats/PngImageWrapper.h, строка 103 · prototype

```
void FPngImageWrapper::user_error_fn(png_structp png_ptr,png_const_charp error_msg)
```

[Разбор связанной реализации](symbols-1442.md#sym-1441724)

<a id="sym-1441745"></a>

## FPngImageWrapper::user_warning_fn

Source/Runtime/ImageWrapper/Private/Formats/PngImageWrapper.h, строка 104 · prototype

```
void FPngImageWrapper::user_warning_fn(png_structp png_ptr,png_const_charp warning_msg)
```

[Разбор связанной реализации](symbols-1442.md#sym-1441725)

<a id="sym-1441746"></a>

## FPngImageWrapper::user_malloc

Source/Runtime/ImageWrapper/Private/Formats/PngImageWrapper.h, строка 105 · prototype

```
void * FPngImageWrapper::user_malloc(png_structp png_ptr,png_size_t size)
```

[Разбор связанной реализации](symbols-1442.md#sym-1441726)

<a id="sym-1441747"></a>

## FPngImageWrapper::user_free

Source/Runtime/ImageWrapper/Private/Formats/PngImageWrapper.h, строка 106 · prototype

```
void FPngImageWrapper::user_free(png_structp png_ptr,png_voidp struct_ptr)
```

[Разбор связанной реализации](symbols-1442.md#sym-1441727)

<a id="sym-1441748"></a>

## FTgaImageWrapper::CanSetRawFormat

Source/Runtime/ImageWrapper/Private/Formats/TgaImageWrapper.cpp, строка 12 · function

```
bool FTgaImageWrapper::CanSetRawFormat(const ERGBFormat InFormat,const int32 InBitDepth) const
```

AST · строки 12–15

```
14 Возвращает ( InFormat == ERGBFormat::BGRA ) && ( InBitDepth == 8 )
```

<a id="sym-1441749"></a>

## FTgaImageWrapper::GetSupportedRawFormat

Source/Runtime/ImageWrapper/Private/Formats/TgaImageWrapper.cpp, строка 18 · function

```
ERawImageFormat::Type FTgaImageWrapper::GetSupportedRawFormat(const ERawImageFormat::Type InFormat) const
```

AST · строки 18–21

```
20 Возвращает ERawImageFormat::BGRA8
```

<a id="sym-1441750"></a>

## FTgaImageWrapper::Compress

Source/Runtime/ImageWrapper/Private/Formats/TgaImageWrapper.cpp, строка 23 · function

```
void FTgaImageWrapper::Compress(int32 Quality)
```

AST · строки 23–109

```
25 Вызывает CompressedData.Reset()
27 Объявляет — FImageView Image;
28 Если ( ! GetImageViewOfSetRawForCompress(Image) )
30   Вызывает SetError(TEXT("No valid image to compress"))
31   Завершает вызов без значения
34 Если ( Width > UINT16_MAX || Height > UINT16_MAX )
36   Вызывает SetError(TEXT("Image is too large to export as TGA"))
37   Завершает вызов без значения
40 Вызывает check( Image.Format == ERawImageFormat::BGRA8 )
41 Объявляет — int64 ImageRowBytes = Width * 4;
44 Объявляет — bool bHasAlpha = FImageCore::DetectAlphaChannel(Image);
45 Объявляет — int64 OutBytesPerPixel = bHasAlpha ? 4 : 3;
46 Объявляет — int64 OutSurfaceBytes = (int64) Width * Height * OutBytesPerPixel;
48 Объявляет — int64 CompresedSize = sizeof(FTGAFileHeader) + OutSurfaceBytes;
49 Вызывает CompressedData.SetNum(CompresedSize)
51 Объявляет — uint8 * CompressedPtr = CompressedData.GetData();
55 Объявляет — FTGAFileHeader header = { };
57 Объявляет — uint16 Width16 = IntCastChecked<uint16>( Width );
58 Объявляет — uint16 Height16 = IntCastChecked<uint16>( Height );
59 Записывает в header.Width значение INTEL_ORDER16( Width16 )
60 Записывает в header.Height значение INTEL_ORDER16( Height16 )
61 Записывает в header.ImageTypeCode значение 2
62 Записывает в header.BitsPerPixel значение OutBytesPerPixel*8
65 Записывает в header.ImageDescriptor значение bHasAlpha ? 8 : 0
67 Вызывает memcpy(CompressedPtr,&header,sizeof(header))
68 Обновляет CompressedPtr операцией += с sizeof(header)
71 Цикл — for(int32 y = Height-1; y>= 0;y--)
73   Объявляет — const uint8 * From = &RawData[y * ImageRowBytes];
75   Если ( bHasAlpha )
77     Вызывает check( OutBytesPerPixel == 4 )
78     Вызывает check( RawData.Num() == OutSurfaceBytes )
80     Вызывает memcpy(CompressedPtr,From,ImageRowBytes)
81     Обновляет CompressedPtr операцией += с ImageRowBytes
83   Иначе
85     Вызывает check( OutBytesPerPixel == 3 )
87     Цикл — for(int32 x=0;x<Width;x++)
90       Записывает в CompressedPtr[0] значение From[0]
91       Записывает в CompressedPtr[1] значение From[1]
92       Записывает в CompressedPtr[2] значение From[2]
93       Обновляет From операцией += с 4
94       Обновляет CompressedPtr операцией += с 3
108 Вызывает check( CompressedPtr == CompressedData.GetData() + CompressedData.Num() )
```

<a id="sym-1441751"></a>

## FTgaImageWrapper::SetCompressed

Source/Runtime/ImageWrapper/Private/Formats/TgaImageWrapper.cpp, строка 111 · function

```
bool FTgaImageWrapper::SetCompressed(const void * InCompressedData,int64 InCompressedSize)
```

AST · строки 111–129

```
113 Объявляет — bool bResult = FImageWrapperBase::SetCompressed(InCompressedData, InCompressedSize);
115 Если ( bResult && LoadTGAHeader() )
117   Если ( ! FImageCoreUtils::IsImageImportPossible(Width,Height) )
119     Вызывает SetError(TEXT("Image dimensions are not possible to import"))
120     Возвращает false
123   Возвращает true
125 Иначе
127   Возвращает false
```

<a id="sym-1441752"></a>

## FTgaImageWrapper::Uncompress

Source/Runtime/ImageWrapper/Private/Formats/TgaImageWrapper.cpp, строка 131 · function

```
void FTgaImageWrapper::Uncompress(const ERGBFormat InFormat,const int32 InBitDepth)
```

AST · строки 131–146

```
133 Объявляет — const int32 BytesPerPixel = ( InFormat == ERGBFormat::Gray ? 1 : 4 );
134 Объявляет — int64 TextureDataSize = (int64)Width * Height * BytesPerPixel;
135 Вызывает RawData.Empty(TextureDataSize)
136 Вызывает RawData.AddUninitialized(TextureDataSize)
138 Объявляет — uint32* TextureData = reinterpret_cast< uint32* >( RawData.GetData() );
140 Объявляет — FTGAFileHeader* TgaHeader = reinterpret_cast< FTGAFileHeader* >( CompressedData.GetData() );
141 Если ( !DecompressTGA_helper( TgaHeader, CompressedData.Num(), TextureData, TextureDataSize ) )
143   Вызывает SetError(TEXT("Error while decompressing a TGA"))
144   Вызывает RawData.Reset()
```

<a id="sym-1441753"></a>

## FTgaImageWrapper::IsTGAHeader

Source/Runtime/ImageWrapper/Private/Formats/TgaImageWrapper.cpp, строка 148 · function

```
bool FTgaImageWrapper::IsTGAHeader(const void * CompressedData,int64 CompressedDataLength)
```

AST · строки 148–164

```
150 Объявляет — const FTGAFileHeader* TgaHeader = (FTGAFileHeader*)CompressedData;
152 Если ( CompressedDataLength >= sizeof( FTGAFileHeader ) && ( (TgaHeader->ColorMapType == 0 && TgaHeader->ImageTypeCode == 2) || ( TgaHeader->ColorMapType == 0 && TgaHeader->ImageTypeCode == 3 ) || // ImageTypeCode 3 is greyscale ( TgaHeader->ColorMapType == 0 && TgaHeader->ImageTypeCode == 10 ) || ( TgaHeader->ColorMapType == 1 && TgaHeader->ImageTypeCode == 1 && TgaHeader->BitsPerPixel == 8 ) ) )
158   Возвращает true
160 Иначе
162   Возвращает false
```

<a id="sym-1441754"></a>

## FTgaImageWrapper::LoadTGAHeader

Source/Runtime/ImageWrapper/Private/Formats/TgaImageWrapper.cpp, строка 166 · function

```
bool FTgaImageWrapper::LoadTGAHeader()
```

AST · строки 166–201

```
168 Вызывает check( CompressedData.Num() )
170 Если ( ! IsTGAHeader(CompressedData.GetData(),CompressedData.Num()) )
172   Возвращает false
175 Объявляет — const FTGAFileHeader* TgaHeader = (FTGAFileHeader*)CompressedData.GetData();
177 Записывает в Width значение TgaHeader->Width
178 Записывает в Height значение TgaHeader->Height
179 Записывает в BitDepth значение 8
182 Если (TgaHeader->ColorMapType == 1 && TgaHeader->ImageTypeCode == 1 && TgaHeader->BitsPerPixel == 8)
184   Записывает в Format значение ERGBFormat::Gray
186 Иначе
186   Если (TgaHeader->ColorMapType == 0 && TgaHeader->ImageTypeCode == 3 && TgaHeader->BitsPerPixel == 8)
188     Записывает в Format значение ERGBFormat::Gray
190   Иначе
192     Записывает в Format значение ERGBFormat::BGRA
195 Записывает в ColorMapType значение TgaHeader->ColorMapType
196 Записывает в ImageTypeCode значение TgaHeader->ImageTypeCode
200 Возвращает true
```

<a id="sym-1441755"></a>

## FTgaImageWrapper::LoadTGAHeader

Source/Runtime/ImageWrapper/Private/Formats/TgaImageWrapper.h, строка 19 · prototype

```
bool FTgaImageWrapper::LoadTGAHeader()
```

[Разбор связанной реализации](symbols-1442.md#sym-1441754)

Комментарий исходника

```
Load the header information, returns true if successful.
```

<a id="sym-1441756"></a>

## FTgaImageWrapper::IsTGAHeader

Source/Runtime/ImageWrapper/Private/Formats/TgaImageWrapper.h, строка 21 · prototype

```
bool FTgaImageWrapper::IsTGAHeader(const void * CompressedData,int64 CompressedDataLength)
```

[Разбор связанной реализации](symbols-1442.md#sym-1441753)

<a id="sym-1441757"></a>

## FTgaImageWrapper::Compress

Source/Runtime/ImageWrapper/Private/Formats/TgaImageWrapper.h, строка 27 · prototype

```
void FTgaImageWrapper::Compress(int32 Quality)
```

[Разбор связанной реализации](symbols-1442.md#sym-1441750)

<a id="sym-1441758"></a>

## FTgaImageWrapper::SetCompressed

Source/Runtime/ImageWrapper/Private/Formats/TgaImageWrapper.h, строка 28 · prototype

```
bool FTgaImageWrapper::SetCompressed(const void * InCompressedData,int64 InCompressedSize)
```

[Разбор связанной реализации](symbols-1442.md#sym-1441751)

<a id="sym-1441759"></a>

## FTgaImageWrapper::Uncompress

Source/Runtime/ImageWrapper/Private/Formats/TgaImageWrapper.h, строка 29 · prototype

```
void FTgaImageWrapper::Uncompress(const ERGBFormat InFormat,int32 InBitDepth)
```

[Разбор связанной реализации](symbols-1442.md#sym-1441752)

<a id="sym-1441760"></a>

## FTgaImageWrapper::CanSetRawFormat

Source/Runtime/ImageWrapper/Private/Formats/TgaImageWrapper.h, строка 31 · prototype

```
bool FTgaImageWrapper::CanSetRawFormat(const ERGBFormat InFormat,const int32 InBitDepth) const
```

[Разбор связанной реализации](symbols-1442.md#sym-1441748)

<a id="sym-1441761"></a>

## FTgaImageWrapper::GetSupportedRawFormat

Source/Runtime/ImageWrapper/Private/Formats/TgaImageWrapper.h, строка 32 · prototype

```
ERawImageFormat::Type FTgaImageWrapper::GetSupportedRawFormat(const ERawImageFormat::Type InFormat) const
```

[Разбор связанной реализации](symbols-1442.md#sym-1441749)

<a id="sym-1441762"></a>

## UE::ImageWrapper::Private::TiffImageWrapper::ConvertToWriteFormat

Source/Runtime/ImageWrapper/Private/Formats/TiffImageWrapper.cpp, строка 33 · function

```
DataTypeDest UE::ImageWrapper::Private::TiffImageWrapper::ConvertToWriteFormat(DataTypeSrc ReadValue)
```

AST · строки 33–66

```
35 Если (std::is_same_v<DataTypeDest, DataTypeSrc>)
37   Возвращает ReadValue
39 Иначе
46   Объявляет — double SrcValue;
47   Если (std::is_same_v<DataTypeSrc, FFloat16> || TIsFloatingPoint<DataTypeSrc>::Value)
49     Записывает в SrcValue значение FMath::Clamp((double)ReadValue, 0.0, 1.0)
51   Иначе
53     Записывает в SrcValue значение ReadValue * (1.0 / (double)TNumericLimits<DataTypeSrc>::Max() )
57   Если (std::is_same_v<DataTypeDest, FFloat16> || TIsFloatingPoint<DataTypeDest>::Value)
59     Возвращает DataTypeDest(SrcValue)
61   Иначе
63     Возвращает (DataTypeDest)( SrcValue * (double)TNumericLimits<DataTypeDest>::Max() + 0.50 )
```

<a id="sym-1441763"></a>

## UE::ImageWrapper::Private::TiffImageWrapper::TDefaultAdapter::TDefaultAdapter

Source/Runtime/ImageWrapper/Private/Formats/TiffImageWrapper.cpp, строка 75 · function

```
UE::ImageWrapper::Private::TiffImageWrapper::TDefaultAdapter::TDefaultAdapter(TIFF * Tiff)
```

AST · строки 75–77

```
76 Пустое тело функции.
```

<a id="sym-1441764"></a>

## UE::ImageWrapper::Private::TiffImageWrapper::TDefaultAdapter::ReadAndWrite

Source/Runtime/ImageWrapper/Private/Formats/TiffImageWrapper.cpp, строка 79 · function

```
void UE::ImageWrapper::Private::TiffImageWrapper::TDefaultAdapter::ReadAndWrite(TArrayView64<const DataTypeSrc> & ReadArray,int64 ReadIndex,TArrayView64<DataTypeDest> & WriteArray,int64 WriteIndex)
```

AST · строки 79–82

```
81 Записывает в WriteArray[WriteIndex] значение ConvertToWriteFormat<DataTypeDest, DataTypeSrc>(ReadArray[ReadIndex])
```

<a id="sym-1441765"></a>

## UE::ImageWrapper::Private::TiffImageWrapper::TReadBitsBaseAdapter::TReadBitsBaseAdapter

Source/Runtime/ImageWrapper/Private/Formats/TiffImageWrapper.cpp, строка 93 · function

```
UE::ImageWrapper::Private::TiffImageWrapper::TReadBitsBaseAdapter::TReadBitsBaseAdapter(TIFF * Tiff)
```

AST · строки 93–97

```
95 Записывает в LineSizeScr значение TIFFScanlineSize64(Tiff)
96 Вызывает TIFFGetField(Tiff, TIFFTAG_IMAGEWIDTH, &Width)
```

<a id="sym-1441766"></a>

## UE::ImageWrapper::Private::TiffImageWrapper::TReadBitsBaseAdapter::Read

Source/Runtime/ImageWrapper/Private/Formats/TiffImageWrapper.cpp, строка 99 · function

```
uint8 UE::ImageWrapper::Private::TiffImageWrapper::TReadBitsBaseAdapter::Read(TArrayView64<const uint8> & ReadArray,int64 ReadIndex)
```

AST · строки 99–123

```
101 Объявляет — constexpr uint8 BaseMask = uint8(0xff) >> ((ChannelPerReadIndex - 1) * NumBits);
103 Объявляет — const uint32 Row = ReadIndex / Width;
104 Объявляет — const uint32 Column = ReadIndex % Width;
106 Объявляет — const uint32 PositionOfColInBuffer = Column / ChannelPerReadIndex;
112 Объявляет — const uint32 PositionInByte = Column % ChannelPerReadIndex;
114 Объявляет — const uint8 NumShift = ((ChannelPerReadIndex - 1) - PositionInByte) * NumBits;
115 Объявляет — const uint8 Mask = BaseMask << NumShift;
117 Записывает в ReadIndex значение LineSizeScr * Row + PositionOfColInBuffer
119 Объявляет — const uint8 RawValues = ReadArray[ReadIndex];
120 Объявляет — const uint8 RawValue = RawValues & Mask;
122 Возвращает RawValue >> NumShift
```

<a id="sym-1441767"></a>

## UE::ImageWrapper::Private::TiffImageWrapper::TWriteBitsToUint8Adaptor::TWriteBitsToUint8Adaptor

Source/Runtime/ImageWrapper/Private/Formats/TiffImageWrapper.cpp, строка 141 · function

```
UE::ImageWrapper::Private::TiffImageWrapper::TWriteBitsToUint8Adaptor::TWriteBitsToUint8Adaptor(TIFF * Tiff)
```

AST · строки 141–144

```
142 Инициализирует — : Parent(Tiff)
143 Пустое тело функции.
```

<a id="sym-1441768"></a>

## UE::ImageWrapper::Private::TiffImageWrapper::TWriteBitsToUint8Adaptor::ReadAndWrite

Source/Runtime/ImageWrapper/Private/Formats/TiffImageWrapper.cpp, строка 146 · function

```
void UE::ImageWrapper::Private::TiffImageWrapper::TWriteBitsToUint8Adaptor::ReadAndWrite(TArrayView64<const uint8> & ReadArray,int64 ReadIndex,TArrayView64<uint8> & WriteArray,int64 WriteIndex)
```

AST · строки 146–152

```
148 Объявляет — constexpr uint8 MaxValue = uint8(0xff) >> ((Parent::ChannelPerReadIndex - 1) * NumBits);
150 Объявляет — const uint8 ReadValue = Parent::Read(ReadArray, ReadIndex);
151 Записывает в WriteArray[WriteIndex] значение TNumericLimits<uint8>::Max() * (double(ReadValue) / MaxValue)
```

<a id="sym-1441769"></a>

## UE::ImageWrapper::Private::TiffImageWrapper::TPaletteBaseAdapter::TPaletteBaseAdapter

Source/Runtime/ImageWrapper/Private/Formats/TiffImageWrapper.cpp, строка 160 · function

```
UE::ImageWrapper::Private::TiffImageWrapper::TPaletteBaseAdapter::TPaletteBaseAdapter(TIFF * Tiff)
```

AST · строки 160–176

```
162 Объявляет — uint16* RedsPtr = nullptr;
163 Объявляет — uint16* GreensPtr = nullptr;
164 Объявляет — uint16* BluesPtr = nullptr;
165 Вызывает TIFFGetField(Tiff, TIFFTAG_COLORMAP, &RedsPtr, &GreensPtr, &BluesPtr)
167 Вызывает check (RedsPtr && GreensPtr && BluesPtr)
169 Объявляет — uint16 BitsPerSample;
170 Вызывает TIFFGetField(Tiff, TIFFTAG_BITSPERSAMPLE, &BitsPerSample)
171 Объявляет — int64 NumValues = int64(1) << BitsPerSample;
173 Записывает в Reds значение TArrayView64<uint16>(RedsPtr, NumValues)
174 Записывает в Greens значение TArrayView64<uint16>(GreensPtr, NumValues)
175 Записывает в Blues значение TArrayView64<uint16>(BluesPtr, NumValues)
```

<a id="sym-1441770"></a>

## UE::ImageWrapper::Private::TiffImageWrapper::TPaletteBaseAdapter::Write

Source/Runtime/ImageWrapper/Private/Formats/TiffImageWrapper.cpp, строка 178 · function

```
void UE::ImageWrapper::Private::TiffImageWrapper::TPaletteBaseAdapter::Write(TArrayView64<uint16> & WriteArray,int64 WriteIndex,DataTypeSrc ReadValue)
```

AST · строки 178–183

```
180 Записывает в WriteArray[WriteIndex] значение Reds[ReadValue]
181 Записывает в WriteArray[WriteIndex + 1] значение Greens[ReadValue]
182 Записывает в WriteArray[WriteIndex + 2] значение Blues[ReadValue]
```

<a id="sym-1441771"></a>

## UE::ImageWrapper::Private::TiffImageWrapper::TPaletteAdapter::TPaletteAdapter

Source/Runtime/ImageWrapper/Private/Formats/TiffImageWrapper.cpp, строка 199 · function

```
UE::ImageWrapper::Private::TiffImageWrapper::TPaletteAdapter::TPaletteAdapter(TIFF * Tiff)
```

AST · строки 199–202

```
200 Инициализирует — : Parent(Tiff)
201 Пустое тело функции.
```

<a id="sym-1441772"></a>

## UE::ImageWrapper::Private::TiffImageWrapper::TPaletteAdapter::ReadAndWrite

Source/Runtime/ImageWrapper/Private/Formats/TiffImageWrapper.cpp, строка 204 · function

```
void UE::ImageWrapper::Private::TiffImageWrapper::TPaletteAdapter::ReadAndWrite(TArrayView64<const DataTypeSrc> & ReadArray,int64 ReadIndex,TArrayView64<uint16> & WriteArray,int64 WriteIndex)
```

Передаёт управление Parent::Write с аргументами WriteArray, WriteIndex, ReadArray[ReadIndex]. Сам вызов записан как отдельная инструкция.

AST · строки 204–207

```
206 Вызывает Parent::Write(WriteArray, WriteIndex, ReadArray[ReadIndex])
```

<a id="sym-1441773"></a>

## UE::ImageWrapper::Private::TiffImageWrapper::TPaletteBitsAdapter::TPaletteBitsAdapter

Source/Runtime/ImageWrapper/Private/Formats/TiffImageWrapper.cpp, строка 218 · function

```
UE::ImageWrapper::Private::TiffImageWrapper::TPaletteBitsAdapter::TPaletteBitsAdapter(TIFF * Tiff)
```

AST · строки 218–222

```
219 Инициализирует — : TPaletteBaseAdapter<uint8>(Tiff) , Reader(Tiff)
221 Пустое тело функции.
```

<a id="sym-1441774"></a>

## UE::ImageWrapper::Private::TiffImageWrapper::TPaletteBitsAdapter::ReadAndWrite

Source/Runtime/ImageWrapper/Private/Formats/TiffImageWrapper.cpp, строка 224 · function

```
void UE::ImageWrapper::Private::TiffImageWrapper::TPaletteBitsAdapter::ReadAndWrite(TArrayView64<const uint8> & ReadArray,int64 ReadIndex,TArrayView64<uint16> & WriteArray,int64 WriteIndex)
```

AST · строки 224–227

```
226 Вызывает Write(WriteArray, WriteIndex, Reader::Read(ReadArray, ReadIndex))
```

<a id="sym-1441775"></a>

## UE::ImageWrapper::Private::TiffImageWrapper::TTwoChannelToFourAdapter::TTwoChannelToFourAdapter

Source/Runtime/ImageWrapper/Private/Formats/TiffImageWrapper.cpp, строка 234 · function

```
UE::ImageWrapper::Private::TiffImageWrapper::TTwoChannelToFourAdapter::TTwoChannelToFourAdapter(TIFF * Tiff)
```

AST · строки 234–237

```
235 Инициализирует — : ParentApdater(Tiff)
236 Пустое тело функции.
```

<a id="sym-1441776"></a>

## UE::ImageWrapper::Private::TiffImageWrapper::TTwoChannelToFourAdapter::ReadAndWrite

Source/Runtime/ImageWrapper/Private/Formats/TiffImageWrapper.cpp, строка 239 · function

```
void UE::ImageWrapper::Private::TiffImageWrapper::TTwoChannelToFourAdapter::ReadAndWrite(TArrayView64<const DataTypeSrc> & ReadArray,int64 ReadIndex,TArrayView64<DataTypeDest> & WriteArray,int64 WriteIndex)
```

AST · строки 239–254

```
241 Объявляет — bool IsAlpha = WriteIndex % 2 == 1;
243 Если (IsAlpha)
245   Вызывает ParentApdater::ReadAndWrite(ReadArray, ReadIndex, WriteArray, WriteIndex + 2)
247 Иначе
249   Вызывает ParentApdater::ReadAndWrite(ReadArray, ReadIndex, WriteArray, WriteIndex)
250   Объявляет — DataTypeDest ValueWritten = WriteArray[WriteIndex];
251   Записывает в WriteArray[WriteIndex + 1] значение ValueWritten
252   Записывает в WriteArray[WriteIndex + 2] значение ValueWritten
```

<a id="sym-1441777"></a>

## UE::ImageWrapper::Private::TiffImageWrapper::FProcessDecodedDataTask::FProcessDecodedDataTask

Source/Runtime/ImageWrapper/Private/Formats/TiffImageWrapper.cpp, строка 268 · function

```
UE::ImageWrapper::Private::TiffImageWrapper::FProcessDecodedDataTask::FProcessDecodedDataTask(TUniqueFunction<void ()> && InFunction)
```

AST · строки 268–271

```
269 Инициализирует — : Function(MoveTemp(InFunction)) , DesiredThread(IsInGameThread() ? ENamedThreads::AnyHiPriThreadHiPriTask : ENamedThreads::AnyBackgroundThreadNormalTask)
271 Пустое тело функции.
```

<a id="sym-1441778"></a>

## UE::ImageWrapper::Private::TiffImageWrapper::FProcessDecodedDataTask::DoTask

Source/Runtime/ImageWrapper/Private/Formats/TiffImageWrapper.cpp, строка 281 · function

```
void UE::ImageWrapper::Private::TiffImageWrapper::FProcessDecodedDataTask::DoTask(ENamedThreads::Type CurrentThread,const FGraphEventRef & MyCompletionGraphEvent)
```

Передаёт управление Function без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 281–284

```
283 Вызывает Function()
```

<a id="sym-1441779"></a>

## UE::ImageWrapper::Private::TiffImageWrapper::FProcessDecodedDataTask::GetDesiredThread

Source/Runtime/ImageWrapper/Private/Formats/TiffImageWrapper.cpp, строка 291 · function

```
ENamedThreads::Type UE::ImageWrapper::Private::TiffImageWrapper::FProcessDecodedDataTask::GetDesiredThread()
```

AST · строки 291–294

```
293 Возвращает DesiredThread
```

<a id="sym-1441780"></a>

## UE::ImageWrapper::Private::TiffImageWrapper::FProcessDecodedDataTask::GetStatId

Source/Runtime/ImageWrapper/Private/Formats/TiffImageWrapper.cpp, строка 301 · function

```
TStatId UE::ImageWrapper::Private::TiffImageWrapper::FProcessDecodedDataTask::GetStatId() const
```

Возвращает результат GET_STATID с аргументами STAT_TaskGraph_OtherTasks. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 301–304

```
303 Возвращает GET_STATID(STAT_TaskGraph_OtherTasks)
```

<a id="sym-1441781"></a>

## UE::ImageWrapper::Private::TiffImageWrapper::FProcessDecodedDataTask::GetSubsequentsMode

Source/Runtime/ImageWrapper/Private/Formats/TiffImageWrapper.cpp, строка 311 · function

```
ESubsequentsMode::Type UE::ImageWrapper::Private::TiffImageWrapper::FProcessDecodedDataTask::GetSubsequentsMode()
```

AST · строки 311–314

```
313 Возвращает ESubsequentsMode::TrackSubsequents
```

<a id="sym-1441782"></a>

## UE::ImageWrapper::Private::FScopedTiffAllocation::FScopedTiffAllocation

Source/Runtime/ImageWrapper/Private/Formats/TiffImageWrapper.cpp, строка 326 · function

```
UE::ImageWrapper::Private::FScopedTiffAllocation::FScopedTiffAllocation(int64 BytesSize)
```

AST · строки 326–329

```
328 Записывает в Allocation значение _TIFFmalloc(BytesSize)
```

<a id="sym-1441783"></a>

## UE::ImageWrapper::Private::FScopedTiffAllocation::~FScopedTiffAllocation

Source/Runtime/ImageWrapper/Private/Formats/TiffImageWrapper.cpp, строка 331 · function

```
UE::ImageWrapper::Private::FScopedTiffAllocation::~FScopedTiffAllocation()
```

Передаёт управление _TIFFfree с аргументами Allocation. Сам вызов записан как отдельная инструкция.

AST · строки 331–334

```
333 Вызывает _TIFFfree(Allocation)
```

<a id="sym-1441784"></a>

## UE::ImageWrapper::Private::FTIFFReadMemoryFile::Read

Source/Runtime/ImageWrapper/Private/Formats/TiffImageWrapper.cpp, строка 341 · function

```
tmsize_t UE::ImageWrapper::Private::FTIFFReadMemoryFile::Read(thandle_t Handle,void * Buffer,tmsize_t Size)
```

AST · строки 341–362

```
343 Объявляет — FTiffImageWrapper* TiffImageWrapper = reinterpret_cast<FTiffImageWrapper*>(Handle);
344 Если (TiffImageWrapper->CurrentPosition < 0 || TiffImageWrapper->CurrentPosition >= TiffImageWrapper->CompressedData.Num())
346   Возвращает 0
349 Если (IntFitsIn<int64>(Size) == false)
351   Записывает в Size значение TNumericLimits<int64>::Max()
355 Объявляет — int64 RemainingBytes = TiffImageWrapper->CompressedData.Num() - TiffImageWrapper->CurrentPosition;
356 Объявляет — int64 NumBytesRead = FMath::Min<int64>(RemainingBytes, Size);
358 Вызывает FMemory::Memcpy(Buffer, TiffImageWrapper->CompressedData.GetData() + TiffImageWrapper->CurrentPosition, NumBytesRead)
359 Обновляет TiffImageWrapper->CurrentPosition операцией += с NumBytesRead
361 Возвращает NumBytesRead
```

<a id="sym-1441785"></a>

## UE::ImageWrapper::Private::FTIFFReadMemoryFile::Write

Source/Runtime/ImageWrapper/Private/Formats/TiffImageWrapper.cpp, строка 364 · function

```
tmsize_t UE::ImageWrapper::Private::FTIFFReadMemoryFile::Write(thandle_t Handle,void * Buffer,tmsize_t Size)
```

AST · строки 364–368

```
367 Возвращает -1
```

<a id="sym-1441786"></a>

## UE::ImageWrapper::Private::FTIFFReadMemoryFile::Seek

Source/Runtime/ImageWrapper/Private/Formats/TiffImageWrapper.cpp, строка 370 · function

```
toff_t UE::ImageWrapper::Private::FTIFFReadMemoryFile::Seek(thandle_t Handle,toff_t Offset,int Whence)
```

AST · строки 370–402

```
372 Объявляет — FTiffImageWrapper* TiffImageWrapper = reinterpret_cast<FTiffImageWrapper*>(Handle);
374 Объявляет — const int Set = 0;
375 Объявляет — const int OffsetFromCurrent = 1;
376 Объявляет — const int FromEnd = 2;
378 Объявляет — FGuardedInt64 TargetPosition;
379 Выбор ветви — switch (Whence)
381   Ветка Set
383     Записывает в TargetPosition значение FGuardedInt64(Offset)
384     Выходит из ближайшего цикла или switch — break;
386   Ветка OffsetFromCurrent
388     Записывает в TargetPosition значение FGuardedInt64(TiffImageWrapper->CurrentPosition) + Offset
389     Выходит из ближайшего цикла или switch — break;
391   Ветка FromEnd
393     Записывает в TargetPosition значение FGuardedInt64(TiffImageWrapper->CompressedData.Num()) + Offset
394     Выходит из ближайшего цикла или switch — break;
396   Ветка default
397     Возвращает -1
400 Записывает в TiffImageWrapper->CurrentPosition значение FMath::Max(0, TargetPosition.Get(TiffImageWrapper->CurrentPosition))
401 Возвращает TiffImageWrapper->CurrentPosition
```

<a id="sym-1441787"></a>

## UE::ImageWrapper::Private::FTIFFReadMemoryFile::GetSize

Source/Runtime/ImageWrapper/Private/Formats/TiffImageWrapper.cpp, строка 404 · function

```
toff_t UE::ImageWrapper::Private::FTIFFReadMemoryFile::GetSize(thandle_t Handle)
```

AST · строки 404–408

```
406 Объявляет — FTiffImageWrapper* TiffImageWrapper = reinterpret_cast<FTiffImageWrapper*>(Handle);
407 Возвращает TiffImageWrapper->CompressedData.Num()
```

<a id="sym-1441788"></a>

## UE::ImageWrapper::Private::FTIFFReadMemoryFile::Close

Source/Runtime/ImageWrapper/Private/Formats/TiffImageWrapper.cpp, строка 410 · function

```
int UE::ImageWrapper::Private::FTIFFReadMemoryFile::Close(thandle_t Handle)
```

AST · строки 410–413

```
412 Возвращает 0
```

<a id="sym-1441789"></a>

## UE::ImageWrapper::Private::FTIFFReadMemoryFile::MapFile

Source/Runtime/ImageWrapper/Private/Formats/TiffImageWrapper.cpp, строка 415 · function

```
int UE::ImageWrapper::Private::FTIFFReadMemoryFile::MapFile(thandle_t Handle,void ** Base,toff_t * Size)
```

AST · строки 415–418

```
417 Возвращает 0
```

<a id="sym-1441790"></a>

## UE::ImageWrapper::Private::FTIFFReadMemoryFile::UnmapFile

Source/Runtime/ImageWrapper/Private/Formats/TiffImageWrapper.cpp, строка 420 · function

```
void UE::ImageWrapper::Private::FTIFFReadMemoryFile::UnmapFile(thandle_t Handle,void * base,toff_t Size)
```

AST · строки 420–422

```
421 Пустое тело функции.
```

<a id="sym-1441791"></a>

## UE::ImageWrapper::Private::FTiffImageWrapper::~FTiffImageWrapper

Source/Runtime/ImageWrapper/Private/Formats/TiffImageWrapper.cpp, строка 425 · function

```
UE::ImageWrapper::Private::FTiffImageWrapper::~FTiffImageWrapper()
```

Передаёт управление ReleaseTiffImage без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 425–428

```
427 Вызывает ReleaseTiffImage()
```

<a id="sym-1441792"></a>

## UE::ImageWrapper::Private::FTiffImageWrapper::Compress

Source/Runtime/ImageWrapper/Private/Formats/TiffImageWrapper.cpp, строка 430 · function

```
void UE::ImageWrapper::Private::FTiffImageWrapper::Compress(int32 Quality)
```

AST · строки 430–434

```
433 Вызывает checkf(false, TEXT("TIFF compression not supported"))
```

<a id="sym-1441793"></a>

## UE::ImageWrapper::Private::FTiffImageWrapper::CanSetRawFormat

Source/Runtime/ImageWrapper/Private/Formats/TiffImageWrapper.cpp, строка 437 · function

```
bool UE::ImageWrapper::Private::FTiffImageWrapper::CanSetRawFormat(const ERGBFormat InFormat,const int32 InBitDepth) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 437–440

```
439 Возвращает false
```

<a id="sym-1441794"></a>

## UE::ImageWrapper::Private::FTiffImageWrapper::GetSupportedRawFormat

Source/Runtime/ImageWrapper/Private/Formats/TiffImageWrapper.cpp, строка 443 · function

```
ERawImageFormat::Type UE::ImageWrapper::Private::FTiffImageWrapper::GetSupportedRawFormat(const ERawImageFormat::Type InFormat) const
```

AST · строки 443–446

```
445 Возвращает ERawImageFormat::BGRA8
```

<a id="sym-1441795"></a>

## UE::ImageWrapper::Private::FTiffImageWrapper::Uncompress

Source/Runtime/ImageWrapper/Private/Formats/TiffImageWrapper.cpp, строка 448 · function

```
void UE::ImageWrapper::Private::FTiffImageWrapper::Uncompress(const ERGBFormat InFormat,int32 InBitDepth)
```

AST с фрагментами · строки 448–476

```
450 Операция — ON_SCOPE_EXIT{ ReleaseTiffImage(); }
454 Если (Tiff == nullptr)
456   Вызывает SetError(TEXT("Tiff invalid."))
457   Завершает вызов без значения
461 Объявляет — TMap<FString, FString> OutTagMetaData;
462 Объявляет — const bool bUncompressResult = Uncompress_Internal(InFormat, InBitDepth, OutTagMetaData);
463 Если (bUncompressResult && SubImageBuffer.Num())
466   Вызывает RawData.Append(MoveTemp(SubImageBuffer))
468 Иначе
470   Записывает в Width значение 0
471   Записывает в Height значение 0
474 Записывает в CurrSubImageWidth значение 0
475 Записывает в CurrSubImageHeight значение 0
```

<a id="sym-1441796"></a>

## UE::ImageWrapper::Private::FTiffImageWrapper::Uncompress

Source/Runtime/ImageWrapper/Private/Formats/TiffImageWrapper.cpp, строка 478 · function

```
void UE::ImageWrapper::Private::FTiffImageWrapper::Uncompress(const ERGBFormat InFormat,int32 InBitDepth,FDecompressedImageOutput & OutDecompressedImage)
```

AST с фрагментами · строки 478–518

```
480 Операция — ON_SCOPE_EXIT{ ReleaseTiffImage(); }
484 Если (Tiff == nullptr)
486   Вызывает SetError(TEXT("Tiff invalid."))
487   Завершает вызов без значения
490 Тело цикла — do
492   Объявляет — TMap<FString, FString> OutTagMetaData;
493   Объявляет — const bool bUncompressResult = Uncompress_Internal(InFormat, InBitDepth, OutTagMetaData);
494   Если (OutDecompressedImage.ApplicationName.IsEmpty())
496     Записывает в OutDecompressedImage.ApplicationName значение OutTagMetaData.FindRef(TEXT("Software"),TEXT(""))
499   Если (bUncompressResult && SubImageBuffer.Num())
501     Объявляет — static bool bExactMatch = false;
503     Объявляет — const int64 SubImageOffset = RawData.Num();
505     Вызывает OutDecompressedImage.MipMapImage.AddMipImage(MoveTemp(SubImageBuffer), CurrSubImageWidth, CurrSubImageHeight)
507   Иначе
509     Записывает в Width значение 0
510     Записывает в Height значение 0
511     Выходит из ближайшего цикла или switch — break;
490 Условие продолжения — (TIFFReadDirectory(Tiff))
516 Записывает в CurrSubImageWidth значение 0
517 Записывает в CurrSubImageHeight значение 0
```

<a id="sym-1441797"></a>

## UE::ImageWrapper::Private::FTiffImageWrapper::Uncompress_Internal

Source/Runtime/ImageWrapper/Private/Formats/TiffImageWrapper.cpp, строка 520 · function

```
bool UE::ImageWrapper::Private::FTiffImageWrapper::Uncompress_Internal(const ERGBFormat InFormat,int32 InBitDepth,TMap<FString,FString> & OutTagMetaData)
```

AST · строки 520–661

```
523 Вызывает TIFFGetField(Tiff, TIFFTAG_IMAGEWIDTH, &CurrSubImageWidth)
524 Вызывает TIFFGetField(Tiff, TIFFTAG_IMAGELENGTH, &CurrSubImageHeight)
526 Объявляет — const int32 TagCount = TIFFGetTagListCount(Tiff);
527 Вызывает OutTagMetaData.Reserve(TagCount)
528 Цикл — for (int32 TagCountIndex = 0; TagCountIndex < TagCount; ++TagCountIndex)
530   Объявляет — uint32 TagListEntry = TIFFGetTagListEntry(Tiff, TagCountIndex);
531   Объявляет — const TIFFField* TiffField = TIFFFieldWithTag(Tiff, TagListEntry);
532   Если (!TiffField)
534     Переходит к следующей итерации — continue;
537   Объявляет — TIFFDataType TiffDataType = TIFFFieldDataType(TiffField);
539   Если (TiffDataType != TIFF_ASCII)
541     Переходит к следующей итерации — continue;
544   Объявляет — const int32 PassCount = TIFFFieldPassCount(TiffField);
545   Объявляет — const int32 ReadCount = TIFFFieldReadCount(TiffField);
547   Объявляет — char* FieldCString = nullptr;
548   Объявляет — bool bCanProcessField = false;
550   Если (PassCount > 0 && ReadCount == TIFF_VARIABLE)
552     Объявляет — uint16 SmallValueCount = 0;
553     Записывает в bCanProcessField значение TIFFGetField(Tiff, TagListEntry, &SmallValueCount, &FieldCString) == 1
555   Иначе
555     Если (PassCount > 0 && ReadCount == TIFF_VARIABLE2)
557       Объявляет — uint32 FieldValueCount = 0;
558       Записывает в bCanProcessField значение TIFFGetField(Tiff, TagListEntry, &FieldValueCount, &FieldCString) == 1
560     Иначе
560       Если (ReadCount > 0)
562         Записывает в bCanProcessField значение TIFFGetField(Tiff, TagListEntry, &FieldCString) == 1
564       Иначе
566         Записывает в bCanProcessField значение TIFFGetField(Tiff, TagListEntry, &FieldCString) == 1
569   Если (bCanProcessField && FieldCString && *FieldCString)
572     Если (const char* FieldName = TIFFFieldName(TiffField))
574       Вызывает OutTagMetaData.Emplace(FieldName, (const char*)FieldCString)
579 Если (InFormat == Format && InBitDepth == BitDepth)
582   Если (Format == ERGBFormat::BGRA && BitDepth == 8)
584     Объявляет — FGuardedInt64 GuardedBufferSize = FGuardedInt64(CurrSubImageWidth) * CurrSubImageHeight * sizeof(uint32);
585     Если (GuardedBufferSize.IsValid() == false)
587       Вызывает SetError(TEXT("Tiff image is massive - likely corrupted file."))
588       Возвращает false
591     Объявляет — const int64 BufferSize = GuardedBufferSize.Get(0);
592     Объявляет — const int Flags = 0;
594     Вызывает SubImageBuffer.Empty(BufferSize)
595     Вызывает SubImageBuffer.AddUninitialized(BufferSize)
597     Если (TIFFReadRGBAImageOriented(Tiff, CurrSubImageWidth, CurrSubImageHeight, static_cast<uint32*>(static_cast<void*>(SubImageBuffer.GetData())), ORIENTATION_LEFTTOP, 0) != 0)
600       Объявляет — EParallelForFlags ParallelForFlags = IsInGameThread() ? EParallelForFlags::None : EParallelForFlags::BackgroundPriority;
601       Вызывает ParallelFor(CurrSubImageHeight, [this](int32 HeightIndex) { const int64 HeightOffset = HeightIndex * CurrSubImageWidth; for (int32 WidthIndex = 0; WidthIndex < CurrSubImageWidth; WidthIndex++) { // Swap from RGBA to BGRA const int64 CurrentPixelIndex = (WidthIndex + HeightOffset) * sizeof(uint32); uint8 Red = SubImageBuffer[CurrentPixelIndex]; SubImageBuffer[CurrentPixelIndex] = SubImageBuffer[CurrentPixelIndex + 2]; SubImageBuffer[CurrentPixelIndex + 2] = Red; } } , ParallelForFlags)
615     Иначе
617       Вызывает UnpackIntoRawBuffer<uint8>(4)
620   Иначе
620     Если (Format == ERGBFormat::RGBA && BitDepth == 16)
622       Вызывает UnpackIntoRawBuffer<uint16>(4)
624     Иначе
624       Если (Format == ERGBFormat::RGBAF && BitDepth == 16)
626         Вызывает UnpackIntoRawBuffer<FFloat16>(4)
628       Иначе
628         Если (Format == ERGBFormat::RGBAF && BitDepth == 32)
630           Вызывает UnpackIntoRawBuffer<float>(4)
632         Иначе
632           Если (Format == ERGBFormat::Gray && BitDepth == 8)
634             Вызывает UnpackIntoRawBuffer<uint8>(1)
636           Иначе
636             Если (Format == ERGBFormat::Gray && BitDepth == 16)
638               Вызывает UnpackIntoRawBuffer<uint16>(1)
640             Иначе
640               Если (Format == ERGBFormat::GrayF && BitDepth == 16)
642                 Вызывает UnpackIntoRawBuffer<FFloat16>(1)
644               Иначе
644                 Если (Format == ERGBFormat::GrayF && BitDepth == 32)
646                   Вызывает UnpackIntoRawBuffer<float>(1)
648                 Иначе
650                   Вызывает SetError(TEXT("Unsupported requested format for the input image. Can't uncompress the tiff image."))
651                   Возвращает false
654 Иначе
656   Вызывает SetError(TEXT("Unsupported requested format for the input image. Can't uncompress the tiff image."))
657   Возвращает false
660 Возвращает true
```

<a id="sym-1441798"></a>

## UE::ImageWrapper::Private::FTiffImageWrapper::Uncompress_Internal::__anon0cc4563e0102

Source/Runtime/ImageWrapper/Private/Formats/TiffImageWrapper.cpp, строка 602 · function

```
UE::ImageWrapper::Private::FTiffImageWrapper::Uncompress_Internal::__anon0cc4563e0102(int32 HeightIndex)
```

Лямбда AST · строки 602–612

```
601 Захват лямбды — [this]
603 Объявляет — const int64 HeightOffset = HeightIndex * CurrSubImageWidth;
604 Цикл — for (int32 WidthIndex = 0; WidthIndex < CurrSubImageWidth; WidthIndex++)
607   Объявляет — const int64 CurrentPixelIndex = (WidthIndex + HeightOffset) * sizeof(uint32);
608   Объявляет — uint8 Red = SubImageBuffer[CurrentPixelIndex];
609   Записывает в SubImageBuffer[CurrentPixelIndex] значение SubImageBuffer[CurrentPixelIndex + 2]
610   Записывает в SubImageBuffer[CurrentPixelIndex + 2] значение Red
```

<a id="sym-1441799"></a>

## UE::ImageWrapper::Private::FTiffImageWrapper::SetCompressed

Source/Runtime/ImageWrapper/Private/Formats/TiffImageWrapper.cpp, строка 663 · function

```
bool UE::ImageWrapper::Private::FTiffImageWrapper::SetCompressed(const void * InCompressedData,int64 InCompressedSize)
```

AST · строки 663–848

```
665 Если ( ! FImageWrapperBase::SetCompressed( InCompressedData, InCompressedSize ) )
667   Возвращает false
671 Записывает в Tiff значение TIFFClientOpen("" , "r" , this , FTIFFReadMemoryFile::Read , FTIFFReadMemoryFile::Write , FTIFFReadMemoryFile::Seek , FTIFFReadMemoryFile::Close , FTIFFReadMemoryFile::GetSize , FTIFFReadMemoryFile::MapFile , FTIFFReadMemoryFile::UnmapFile)
682 Если (Tiff)
684   Вызывает TIFFGetField(Tiff, TIFFTAG_IMAGEWIDTH, &Width)
685   Вызывает TIFFGetField(Tiff, TIFFTAG_IMAGELENGTH, &Height)
686   Вызывает TIFFGetField(Tiff, TIFFTAG_PHOTOMETRIC, &Photometric)
687   Вызывает TIFFGetField(Tiff, TIFFTAG_COMPRESSION, &Compression)
688   Вызывает TIFFGetField(Tiff, TIFFTAG_SAMPLESPERPIXEL, &SamplesPerPixel)
689   Вызывает TIFFGetField(Tiff, TIFFTAG_BITSPERSAMPLE, &BitsPerSample)
690   Вызывает TIFFGetField(Tiff, TIFFTAG_SAMPLEFORMAT, &SampleFormat)
692   Записывает в Format значение ERGBFormat::Invalid
694   Если (Width <= 0 || Height <= 0)
697     Вызывает SetError(TEXT("Invalid resolution in tiff: zero or negative."))
698     Возвращает false
701   Если ( SampleFormat != SAMPLEFORMAT_UINT && SampleFormat != SAMPLEFORMAT_IEEEFP && SampleFormat != 0 /* assume it's uint */)
705     Вызывает SetError(TEXT("The sample format of the tiff is unsuported. (We support UInt and IEEEFP)"))
706     Возвращает false
709   Выбор ветви — switch (Photometric)
711     Ветка PHOTOMETRIC_RGB
712       Если ( SamplesPerPixel == 3 || SamplesPerPixel == 4)
714         Если (BitsPerSample == 16 || BitsPerSample == 32 || BitsPerSample == 64)
716           Если (SampleFormat == SAMPLEFORMAT_IEEEFP )
718             Записывает в Format значение ERGBFormat::RGBAF
720             Записывает в BitDepth значение ( BitsPerSample >= 32 ) ? 32 : 16
722           Иначе
724             Записывает в Format значение ERGBFormat::RGBA
727             Записывает в BitDepth значение 16
730         Иначе
730           Если ( BitsPerSample <= 8 )
733             Записывает в Format значение ERGBFormat::BGRA
734             Записывает в BitDepth значение 8
737       Выходит из ближайшего цикла или switch — break;
739     Ветка PHOTOMETRIC_YCBCR
740     Ветка PHOTOMETRIC_CIELAB
741     Ветка PHOTOMETRIC_ICCLAB
742     Ветка PHOTOMETRIC_ITULAB
743       Записывает в Format значение ERGBFormat::BGRA
744       Записывает в BitDepth значение 8
745       Выходит из ближайшего цикла или switch — break;
747     Ветка PHOTOMETRIC_MINISBLACK
748     Ветка PHOTOMETRIC_MINISWHITE
749       Если (SamplesPerPixel == 1 || SamplesPerPixel == 2)
751         Если (BitsPerSample == 1 || BitsPerSample == 2 || BitsPerSample == 4 || BitsPerSample == 8)
753           Если (SamplesPerPixel == 1)
755             Записывает в Format значение ERGBFormat::Gray
757           Иначе
759             Записывает в Format значение ERGBFormat::BGRA
761           Записывает в BitDepth значение 8
763         Иначе
763           Если (BitsPerSample == 16 || BitsPerSample == 32 || BitsPerSample == 64)
765             Если (SamplesPerPixel == 1)
767               Если (SampleFormat == SAMPLEFORMAT_IEEEFP)
769                 Записывает в Format значение ERGBFormat::GrayF
771               Иначе
773                 Записывает в Format значение ERGBFormat::Gray
776             Иначе
778               Если (SampleFormat == SAMPLEFORMAT_IEEEFP)
780                 Записывает в Format значение ERGBFormat::RGBAF
782               Иначе
784                 Записывает в Format значение ERGBFormat::RGBA
788             Если (SampleFormat == SAMPLEFORMAT_IEEEFP && BitsPerSample >= 32 )
790               Записывает в BitDepth значение 32
792             Иначе
795               Записывает в BitDepth значение 16
799       Выходит из ближайшего цикла или switch — break;
801     Ветка PHOTOMETRIC_PALETTE
802       Если (SamplesPerPixel == 1)
804         Если (BitsPerSample == 1 || BitsPerSample == 2 || BitsPerSample == 4 || BitsPerSample == 8)
809           Записывает в Format значение ERGBFormat::BGRA
810           Записывает в BitDepth значение 8
812         Иначе
812           Если ( BitsPerSample == 16 || BitsPerSample == 32 || BitsPerSample == 64)
816             Записывает в Format значение ERGBFormat::RGBA
817             Записывает в BitDepth значение 16
820       Выходит из ближайшего цикла или switch — break;
822     Ветка default
823       Выходит из ближайшего цикла или switch — break;
826   Если (Format == ERGBFormat::Invalid)
828     Вызывает SetError(TEXT("Unsupported Tiff content."))
829     Возвращает false
834 Иначе
836   Возвращает false
840 Если ( ! FImageCoreUtils::IsImageImportPossible(Width,Height) )
842   Вызывает SetError(TEXT("Image dimensions are not possible to import"))
843   Возвращает false
846 Возвращает true
```

<a id="sym-1441800"></a>

## UE::ImageWrapper::Private::FTiffImageWrapper::ReleaseTiffImage

Source/Runtime/ImageWrapper/Private/Formats/TiffImageWrapper.cpp, строка 852 · function

```
void UE::ImageWrapper::Private::FTiffImageWrapper::ReleaseTiffImage()
```

AST · строки 852–859

```
854 Если (Tiff)
856   Вызывает TIFFClose(Tiff)
857   Записывает в Tiff значение nullptr
```

<a id="sym-1441801"></a>

## UE::ImageWrapper::Private::FTiffImageWrapper::CallUnpackIntoRawBufferImpl

Source/Runtime/ImageWrapper/Private/Formats/TiffImageWrapper.cpp, строка 864 · function

```
void UE::ImageWrapper::Private::FTiffImageWrapper::CallUnpackIntoRawBufferImpl(uint8 NumOfChannelDest,const bool bIsTiled)
```

AST · строки 864–897

```
866 Объявляет — const bool bShouldAddAlpha = NumOfChannelDest == 4 && SamplesPerPixel == 3;
867 Если (NumOfChannelDest == SamplesPerPixel || bShouldAddAlpha)
869   Если (bIsTiled)
871     Вызывает UnpackIntoRawBufferImpl<DataTypeDest, DataTypeSrc, true, Adapter> (NumOfChannelDest, bShouldAddAlpha)
874   Иначе
876     Вызывает UnpackIntoRawBufferImpl<DataTypeDest, DataTypeSrc, false, Adapter> (NumOfChannelDest, bShouldAddAlpha)
880 Иначе
880   Если (SamplesPerPixel == 2 && NumOfChannelDest == 4)
882     Если (bIsTiled)
884       Вызывает UnpackIntoRawBufferImpl<DataTypeDest, DataTypeSrc, true, TiffImageWrapper::TTwoChannelToFourAdapter<Adapter, DataTypeDest, DataTypeSrc>> (NumOfChannelDest, false)
887     Иначе
889       Вызывает UnpackIntoRawBufferImpl<DataTypeDest, DataTypeSrc, false, TiffImageWrapper::TTwoChannelToFourAdapter<Adapter, DataTypeDest, DataTypeSrc>> (NumOfChannelDest, false)
893   Иначе
895     Вызывает SetError(TEXT("Tiff, Unsupported conversion of sample data format."))
```

<a id="sym-1441802"></a>

## UE::ImageWrapper::Private::FTiffImageWrapper::DefaultCallUnpackIntoRawBufferImpl

Source/Runtime/ImageWrapper/Private/Formats/TiffImageWrapper.cpp, строка 900 · function

```
void UE::ImageWrapper::Private::FTiffImageWrapper::DefaultCallUnpackIntoRawBufferImpl(uint8 NumOfChannelDest,const bool bIsTiled)
```

AST · строки 900–903

```
902 Вызывает CallUnpackIntoRawBufferImpl<DataTypeDest, DataTypeSrc, TiffImageWrapper::TDefaultAdapter<DataTypeDest, DataTypeSrc>>(NumOfChannelDest, bIsTiled)
```

<a id="sym-1441803"></a>

## UE::ImageWrapper::Private::FTiffImageWrapper::PaletteCallUnpackIntoRawBufferImpl

Source/Runtime/ImageWrapper/Private/Formats/TiffImageWrapper.cpp, строка 906 · function

```
void UE::ImageWrapper::Private::FTiffImageWrapper::PaletteCallUnpackIntoRawBufferImpl(uint8 NumOfChannelDest,const bool bIsTiled)
```

AST · строки 906–918

```
908 Если (bIsTiled)
910   Вызывает UnpackIntoRawBufferImpl<DataTypeDest, DataTypeSrc, true, Adapter> (NumOfChannelDest, true)
913 Иначе
915   Вызывает UnpackIntoRawBufferImpl<DataTypeDest, DataTypeSrc, false, Adapter> (NumOfChannelDest, true)
```

<a id="sym-1441804"></a>

## UE::ImageWrapper::Private::FTiffImageWrapper::UnpackIntoRawBuffer

Source/Runtime/ImageWrapper/Private/Formats/TiffImageWrapper.cpp, строка 922 · function

```
void UE::ImageWrapper::Private::FTiffImageWrapper::UnpackIntoRawBuffer(const uint8 NumOfChannelDest)
```

AST · строки 922–1059

```
924 Объявляет — const int64 PixelSize = sizeof(DataTypeDest) * NumOfChannelDest;
925 Объявляет — const int64 RowSize = PixelSize * int64(CurrSubImageWidth);
926 Объявляет — const int64 BufferSize = RowSize * int64(CurrSubImageHeight);
927 Объявляет — const int Flags = 0;
929 Вызывает SubImageBuffer.Empty(BufferSize)
930 Вызывает SubImageBuffer.AddUninitialized(BufferSize)
932 Объявляет — const bool bIsTiled = TIFFIsTiled(Tiff) != 0;
934 Если (std::is_same_v<DataTypeDest, uint8>)
936   Если (BitsPerSample == 1)
938     Вызывает CallUnpackIntoRawBufferImpl<DataTypeDest, uint8, TiffImageWrapper::TWriteBitsToUint8Adaptor<1>>(NumOfChannelDest, bIsTiled)
940   Иначе
940     Если (BitsPerSample == 2)
942       Вызывает CallUnpackIntoRawBufferImpl<DataTypeDest, uint8, TiffImageWrapper::TWriteBitsToUint8Adaptor<2>>(NumOfChannelDest, bIsTiled)
944     Иначе
944       Если (BitsPerSample == 4)
946         Вызывает CallUnpackIntoRawBufferImpl<DataTypeDest, uint8, TiffImageWrapper::TWriteBitsToUint8Adaptor<4>>(NumOfChannelDest, bIsTiled)
948       Иначе
948         Если (BitsPerSample == 8)
950           Вызывает DefaultCallUnpackIntoRawBufferImpl<DataTypeDest, uint8>(NumOfChannelDest, bIsTiled)
952         Иначе
954           Вызывает SetError(TEXT("Tiff, Unsupported bits per sample from a uint sample format."))
957 Иначе
959   Если (SampleFormat == SAMPLEFORMAT_UINT || SampleFormat == 0)
961     Если (Photometric == PHOTOMETRIC_PALETTE)
963       Если (std::is_same_v<DataTypeDest, uint16>)
965         Выбор ветви — switch (BitsPerSample)
967           Ветка 1
968             Вызывает PaletteCallUnpackIntoRawBufferImpl<DataTypeDest, uint8, TiffImageWrapper::TPaletteBitsAdapter<1>>(NumOfChannelDest, bIsTiled)
969             Выходит из ближайшего цикла или switch — break;
970           Ветка 2
971             Вызывает PaletteCallUnpackIntoRawBufferImpl<DataTypeDest, uint8, TiffImageWrapper::TPaletteBitsAdapter<2>>(NumOfChannelDest, bIsTiled)
972             Выходит из ближайшего цикла или switch — break;
973           Ветка 4
974             Вызывает PaletteCallUnpackIntoRawBufferImpl<DataTypeDest, uint8, TiffImageWrapper::TPaletteBitsAdapter<4>>(NumOfChannelDest, bIsTiled)
975             Выходит из ближайшего цикла или switch — break;
976           Ветка 8
977             Вызывает PaletteCallUnpackIntoRawBufferImpl<DataTypeDest, uint8, TiffImageWrapper::TPaletteAdapter<uint8>>(NumOfChannelDest, bIsTiled)
978             Выходит из ближайшего цикла или switch — break;
979           Ветка 16
980             Вызывает PaletteCallUnpackIntoRawBufferImpl<DataTypeDest, uint16, TiffImageWrapper::TPaletteAdapter<uint16>>(NumOfChannelDest, bIsTiled)
981             Выходит из ближайшего цикла или switch — break;
982           Ветка 32
983             Вызывает PaletteCallUnpackIntoRawBufferImpl<DataTypeDest, uint32, TiffImageWrapper::TPaletteAdapter<uint32>>(NumOfChannelDest, bIsTiled)
984             Выходит из ближайшего цикла или switch — break;
986           Ветка default
987             Вызывает SetError(TEXT("Tiff, Unsupported bits per sample from a Palette base image."))
988             Выходит из ближайшего цикла или switch — break;
991       Иначе
993         Вызывает SetError(TEXT("Tiff, Unsupported bits per sample from a Palette base image."))
996     Иначе
996       Если (BitsPerSample == 16)
998         Вызывает DefaultCallUnpackIntoRawBufferImpl<DataTypeDest, uint16>(NumOfChannelDest, bIsTiled)
1000       Иначе
1000         Если (BitsPerSample == 32)
1002           Вызывает DefaultCallUnpackIntoRawBufferImpl<DataTypeDest, uint32>(NumOfChannelDest, bIsTiled)
1004         Иначе
1004           Если (BitsPerSample == 64)
1006             Вызывает DefaultCallUnpackIntoRawBufferImpl<DataTypeDest, uint64>(NumOfChannelDest, bIsTiled)
1008           Иначе
1010             Вызывает SetError(TEXT("Tiff, Unsupported bits per sample from a uint sample format."))
1013   Иначе
1013     Если (SampleFormat == SAMPLEFORMAT_IEEEFP)
1015       Если (BitsPerSample == 16)
1017         Вызывает DefaultCallUnpackIntoRawBufferImpl<DataTypeDest, FFloat16>(NumOfChannelDest, bIsTiled)
1019       Иначе
1019         Если (BitsPerSample == 32)
1021           Вызывает DefaultCallUnpackIntoRawBufferImpl<DataTypeDest, float>(NumOfChannelDest, bIsTiled)
1023         Иначе
1023           Если (BitsPerSample == 64)
1025             Вызывает DefaultCallUnpackIntoRawBufferImpl<DataTypeDest, double>(NumOfChannelDest, bIsTiled)
1027           Иначе
1029             Вызывает SetError(TEXT("Tiff, Unsupported bits per sample from a IEEEFP sample format."))
1034 Если (Photometric == PHOTOMETRIC_MINISWHITE)
1036   Если (std::is_same_v<DataTypeDest, FFloat16> || TIsFloatingPoint<DataTypeDest>::Value)
1040     Вызывает UE_LOGF(LogImageWrapper, Warning, "Tiff MINISWHITE floating point?  This is probably wrong.")
1042     Объявляет — TArrayView64<DataTypeDest> FinalImage(static_cast<DataTypeDest*>(static_cast<void*>(SubImageBuffer.GetData())), SubImageBuffer.Num());
1043     Вызывает ParallelFor(CurrSubImageWidth* CurrSubImageHeight, [&FinalImage](int32 Index) { DataTypeDest& FinalValue = FinalImage[Index]; FinalValue = 1.f - FinalValue; // uses implicit operator float() on FFloat16 }, IsInGameThread() ? EParallelForFlags::None : EParallelForFlags::BackgroundPriority)
1049   Иначе
1051     Объявляет — TArrayView64<DataTypeDest> FinalImage(static_cast<DataTypeDest*>(static_cast<void*>(SubImageBuffer.GetData())), SubImageBuffer.Num());
1052     Вызывает ParallelFor(CurrSubImageWidth* CurrSubImageHeight, [&FinalImage](int32 Index) { DataTypeDest& FinalValue = FinalImage[Index]; FinalValue = TNumericLimits<DataTypeDest>::Max() - FinalValue; }, IsInGameThread() ? EParallelForFlags::None : EParallelForFlags::BackgroundPriority)
```

<a id="sym-1441805"></a>

## UE::ImageWrapper::Private::FTiffImageWrapper::UnpackIntoRawBuffer::__anon0cc4563e0202

Source/Runtime/ImageWrapper/Private/Formats/TiffImageWrapper.cpp, строка 1044 · function

```
UE::ImageWrapper::Private::FTiffImageWrapper::UnpackIntoRawBuffer::__anon0cc4563e0202(int32 Index)
```

Лямбда AST · строки 1044–1047

```
1043 Захват лямбды — [&FinalImage]
1045 Объявляет — DataTypeDest& FinalValue = FinalImage[Index];
1046 Записывает в FinalValue значение 1.f - FinalValue
```

<a id="sym-1441806"></a>

## UE::ImageWrapper::Private::FTiffImageWrapper::UnpackIntoRawBuffer::__anon0cc4563e0302

Source/Runtime/ImageWrapper/Private/Formats/TiffImageWrapper.cpp, строка 1053 · function

```
UE::ImageWrapper::Private::FTiffImageWrapper::UnpackIntoRawBuffer::__anon0cc4563e0302(int32 Index)
```

Лямбда AST · строки 1053–1056

```
1052 Захват лямбды — [&FinalImage]
1054 Объявляет — DataTypeDest& FinalValue = FinalImage[Index];
1055 Записывает в FinalValue значение TNumericLimits<DataTypeDest>::Max() - FinalValue
```

<a id="sym-1441807"></a>

## UE::ImageWrapper::Private::FTiffImageWrapper::UnpackIntoRawBufferImpl

Source/Runtime/ImageWrapper/Private/Formats/TiffImageWrapper.cpp, строка 1062 · function

```
bool UE::ImageWrapper::Private::FTiffImageWrapper::UnpackIntoRawBufferImpl(const uint8 NumOfChannelDest,const bool bAddAlpha)
```

AST с фрагментами · строки 1062–1307

```
1064 Объявляет — using namespace TiffImageWrapper;
1066 Объявляет — const uint64 LineSizeScr = TIFFScanlineSize64(Tiff);
1067 Объявляет — const uint64 StripByteSize = TIFFStripSize64(Tiff);
1069 Объявляет — TArrayView64<DataTypeDest> WriteArray(static_cast<DataTypeDest*>(static_cast<void*>(SubImageBuffer.GetData())), SubImageBuffer.Num() / sizeof(DataTypeDest));
1071 Объявляет — uint16 PlanarConfig = 0;
1072 Вызывает TIFFGetFieldDefaulted(Tiff, TIFFTAG_PLANARCONFIG, &PlanarConfig)
1073 Объявляет — const bool bIsPlanarConfigSepareted = PlanarConfig == PLANARCONFIG_SEPARATE;
1075 Объявляет — const uint8 StepDest = bIsPlanarConfigSepareted ? NumOfChannelDest : 1;
1076 Объявляет — const uint8 NumberOfChannelInReadArray = bIsPlanarConfigSepareted ? 1 : SamplesPerPixel;
1078 Объявляет — int32 TileWidth = CurrSubImageWidth;
1079 Объявляет — int32 TileHeight = CurrSubImageHeight;
1081 Если (bIsTiled)
1083   Если (!TIFFGetField(Tiff, TIFFTAG_TILEWIDTH, &TileWidth) || !TIFFGetField(Tiff, TIFFTAG_TILELENGTH, &TileHeight))
1085     Вызывает SetError(TEXT("The tiff file is invalid.(Tiled image but no tile dimensions)"))
1086     Возвращает false
1090 Объявляет — ReadWriteAdapter Adapter(Tiff);
1092 Объявляет — auto ProcessDecodedData = [this, &WriteArray, NumOfChannelDest, StepDest, NumberOfChannelInReadArray, TileWidth, TileHeight, &Adapter] (int32 NumberOfColumnRead, int32 NumberOfRowRead, TArray64<uint8>& ReadBuffer, uint8 SampleIndex, int32 BlockX, int32 BlockY) { TArrayView64<const DataTypeSrc> ReadArray(static_cast<DataTypeSrc*>(static_cast<void*>(ReadBuffer.GetData())), ReadBuffer.Num() / sizeof(DataTypeSrc)); uint64 CurrentOffset = int64(BlockY) * CurrSubImageWidth * NumOfChannelDest; if constexpr (bIsTiled) { CurrentOffset *= TileHeight; CurrentOffset += int64(BlockX) * TileWidth * NumOfChannelDest; } ParallelFor(NumberOfRowRead * NumberOfColumnRead , [this, BlockY, &WriteArray, &ReadArray, NumOfChannelDest, StepDest, NumberOfChannelInReadArray, SampleIndex, CurrentOffset, NumberOfColumnRead, TileWidth, &Adapter] (int32 PixelReadIndex) { int64 ReadIndex; int64 WriteIndex; if constexpr (bIsTiled) { const int32 PositionXInTile = PixelReadIndex % NumberOfColumnRead; const int32 PositionYInTile = PixelReadIndex / NumberOfColumnRead; WriteIndex = CurrentOffset + PositionXInTile * NumOfChannelDest + PositionYInTile * CurrSubImageWidth* NumOfChannelDest + SampleIndex; // The end of tile in X can be some garbage that act as padding data so that all tiles are the same size ReadIndex = PositionXInTile * NumberOfChannelInReadArray + PositionYInTile * TileWidth * NumberOfChannelInReadArray; } else { WriteIndex = CurrentOffset + int64(PixelReadIndex) * NumOfChannelDest + SampleIndex; ReadIndex = int64(PixelReadIndex) * NumberOfChannelInReadArray; } for (int32 I = 0; I < NumberOfChannelInReadArray; I++) { Adapter.ReadAndWrite(ReadArray, ReadIndex, WriteArray, WriteIndex); WriteIndex += StepDest; ++ReadIndex; } } , IsInGameThread() ? EParallelForFlags::None : EParallelForFlags::BackgroundPriority); };
1137 Объявляет — const uint8 NumOfPlanes = bIsPlanarConfigSepareted ? SamplesPerPixel : 1;
1139 Объявляет — TQueue<TSharedPtr<TArray64<uint8>, ESPMode::ThreadSafe>, EQueueMode::Mpsc> UsableBufferQueue;
1140 Объявляет — FGraphEventArray Tasks;
1142 Объявляет — ENamedThreads::Type NamedThread = IsInGameThread() ? ENamedThreads::GameThread : ENamedThreads::AnyThread;
1143 Операция — ON_SCOPE_EXIT { FTaskGraphInterface::Get().WaitUntilTasksComplete(Tasks, NamedThread); }
1145 Если (bIsTiled)
1147   Объявляет — uint64 TileSize = TIFFTileSize64(Tiff);
1148   Если (TileSize < TileHeight * TileWidth * NumberOfChannelInReadArray * sizeof(DataTypeSrc) / ReadWriteAdapter::ChannelPerReadIndex)
1151     Вызывает SetError(TEXT("Tiff tiles are smaller than expected. This is generally due to channels of different size which is not supported by UE"))
1152     Возвращает false
1155   Объявляет — const uint64 NumTiles = TIFFNumberOfTiles(Tiff);
1156   Если (NumTiles > (uint64)INT32_MAX)
1158     Объявляет — const FString TileErrorMessage = FString::Printf(TEXT("UE can support at most %u tiles at the moment. The file contains %" UINT64_FMT " tiles."), INT32_MAX, NumTiles);
1159     Вызывает SetError(*TileErrorMessage)
1160     Возвращает false
1163   Вызывает Tasks.Reserve(NumTiles)
1165   Цикл — for (uint8 SampleIndex = 0; SampleIndex < NumOfPlanes; SampleIndex++)
1167     Цикл — for (int32 Y = 0, TileY = 0; Y < CurrSubImageHeight; Y += TileHeight, ++TileY)
1169       Объявляет — const int32 NumberOfRow = Y + TileHeight > CurrSubImageHeight ? CurrSubImageHeight - Y : TileHeight;
1171       Цикл — for (int32 X = 0, TileX = 0; X < CurrSubImageWidth; X += TileWidth, ++TileX)
1173         Объявляет — TSharedPtr<TArray64<uint8>, ESPMode::ThreadSafe> BufferPtr;
1174         Если (!UsableBufferQueue.Dequeue(BufferPtr))
1176           Записывает в BufferPtr значение MakeShared<TArray64<uint8>, ESPMode::ThreadSafe>()
1177           Вызывает BufferPtr->AddUninitialized(TileSize)
1180         Если (TIFFReadTile(Tiff, BufferPtr->GetData(), X, Y, 0, SampleIndex) < 0)
1182           Вызывает SetError(TEXT("Couldn't open Tiff tile. This is generally caused by a compression format that UE doesn't support."))
1183           Возвращает false
1186         Объявляет — const int32 NumberOfColumn = X + TileWidth > CurrSubImageWidth ? CurrSubImageWidth - X : TileWidth;
1187         Вызывает Tasks.Add(TGraphTask<FProcessDecodedDataTask>::CreateTask().ConstructAndDispatchWhenReady([&UsableBufferQueue, &ProcessDecodedData, NumberOfColumn, NumberOfRow, BufferPtr, SampleIndex, TileX, TileY]() { ProcessDecodedData(NumberOfColumn, NumberOfRow, *(BufferPtr.Get()), SampleIndex, TileX, TileY); UsableBufferQueue.Enqueue(BufferPtr); }))
1196 Иначе
1198   Объявляет — uint32 RowPerStrip = 0;
1199   Вызывает TIFFGetField(Tiff, TIFFTAG_ROWSPERSTRIP, &RowPerStrip)
1201   Объявляет — const int32 NumberOfRow = RowPerStrip > CurrSubImageHeight || RowPerStrip == 0 ? CurrSubImageHeight : RowPerStrip;
1202   Если (StripByteSize < NumberOfRow * CurrSubImageWidth * sizeof(DataTypeSrc) * NumberOfChannelInReadArray / ReadWriteAdapter::ChannelPerReadIndex)
1205     Вызывает SetError(TEXT("Tiff strips are smaller than expected. This is generally due to channels of different size which is not supported by UE"))
1206     Возвращает false
1209   Объявляет — const uint64 NumStrips = TIFFNumberOfStrips(Tiff);
1210   Если (NumStrips > (uint64)INT32_MAX)
1212     Объявляет — const FString StripErrorMessage = FString::Printf(TEXT("UE can support at most %u strips at the moment. The file contains %" UINT64_FMT " strips."), INT32_MAX, NumStrips);
1213     Вызывает SetError(*StripErrorMessage)
1214     Возвращает false
1217   Объявляет — const TCHAR* ErrorMessage = TEXT("Couldn't open Tiff strip. This is generally caused by a compression format that UE doesn't support.");
1219   Вызывает Tasks.Reserve(NumStrips)
1221   Цикл — for (uint8 SampleIndex = 0; SampleIndex < NumOfPlanes; SampleIndex++)
1223     Если (RowPerStrip != 0)
1225       Цикл — for (int32 Y = 0; Y < CurrSubImageHeight; Y += RowPerStrip)
1227         Объявляет — TSharedPtr<TArray64<uint8>, ESPMode::ThreadSafe> BufferPtr;
1228         Если (!UsableBufferQueue.Dequeue(BufferPtr))
1230           Записывает в BufferPtr значение MakeShared<TArray64<uint8>, ESPMode::ThreadSafe>()
1231           Вызывает BufferPtr->AddUninitialized(StripByteSize)
1235         Объявляет — int32 NumberOfRowRead = Y + RowPerStrip > CurrSubImageHeight ? CurrSubImageHeight - Y : RowPerStrip;
1236         Если (TIFFReadEncodedStrip(Tiff, TIFFComputeStrip(Tiff, Y, SampleIndex), BufferPtr->GetData(), NumberOfRowRead * LineSizeScr) == -1)
1238           Вызывает SetError(ErrorMessage)
1239           Возвращает false
1243         Вызывает Tasks.Add(TGraphTask<FProcessDecodedDataTask>::CreateTask().ConstructAndDispatchWhenReady([this, &ProcessDecodedData, &UsableBufferQueue, NumberOfRowRead, BufferPtr, Y, SampleIndex]() { // Consider the strip to be a tile that as the full with of the image. ProcessDecodedData(CurrSubImageWidth, NumberOfRowRead, *(BufferPtr.Get()), SampleIndex, 0, Y); UsableBufferQueue.Enqueue(BufferPtr); }))
1251     Иначе
1253       Объявляет — TSharedPtr<TArray64<uint8>, ESPMode::ThreadSafe> BufferPtr;
1254       Если (!UsableBufferQueue.Dequeue(BufferPtr))
1256         Записывает в BufferPtr значение MakeShared<TArray64<uint8>, ESPMode::ThreadSafe>()
1257         Вызывает BufferPtr->AddUninitialized(StripByteSize)
1260       Если (TIFFReadEncodedStrip(Tiff, SampleIndex, BufferPtr->GetData(), StripByteSize) == -1)
1262         Вызывает SetError(ErrorMessage)
1263         Возвращает false
1266       Вызывает Tasks.Add(TGraphTask<FProcessDecodedDataTask>::CreateTask().ConstructAndDispatchWhenReady([this, &UsableBufferQueue, &ProcessDecodedData, BufferPtr, SampleIndex]() { // Consider the image to be one big tile. ProcessDecodedData(CurrSubImageWidth, CurrSubImageHeight, *(BufferPtr.Get()), SampleIndex, 0, 0); UsableBufferQueue.Enqueue(BufferPtr); }))
1277 Если (bAddAlpha)
1282   Вызывает FTaskGraphInterface::Get().WaitUntilTasksComplete(Tasks, NamedThread)
1283   Вызывает Tasks.SetNum(0)
1290   Вызывает ParallelFor(CurrSubImageWidth * CurrSubImageHeight, [NumOfChannelDest, &WriteArray](int32 Index) { const int64 WriteIndex = int64(NumOfChannelDest) * Index + NumOfChannelDest-1; if constexpr (std::is_same_v<DataTypeDest, FFloat16> || TIsFloatingPoint<DataTypeDest>::Value) { WriteArray[WriteIndex] = DataTypeDest(1.f); } else { WriteArray[WriteIndex]= TNumericLimits<DataTypeDest>::Max(); } }, IsInGameThread() ? EParallelForFlags::None : EParallelForFlags::BackgroundPriority)
1306 Возвращает true
```

<a id="sym-1441808"></a>

## UE::ImageWrapper::Private::FTiffImageWrapper::UnpackIntoRawBufferImpl::__anon0cc4563e0402

Source/Runtime/ImageWrapper/Private/Formats/TiffImageWrapper.cpp, строка 1095 · function

```
UE::ImageWrapper::Private::FTiffImageWrapper::UnpackIntoRawBufferImpl::__anon0cc4563e0402(int32 NumberOfColumnRead, int32 NumberOfRowRead, TArray64<uint8>& ReadBuffer, uint8 SampleIndex, int32 BlockX, int32 BlockY)
```

Лямбда AST · строки 1095–1134

```
1093 Захват лямбды — [this, &WriteArray, NumOfChannelDest, StepDest, NumberOfChannelInReadArray, TileWidth, TileHeight, &Adapter]
1096 Объявляет — TArrayView64<const DataTypeSrc> ReadArray(static_cast<DataTypeSrc*>(static_cast<void*>(ReadBuffer.GetData())), ReadBuffer.Num() / sizeof(DataTypeSrc));
1097 Объявляет — uint64 CurrentOffset = int64(BlockY) * CurrSubImageWidth * NumOfChannelDest;
1098 Если (bIsTiled)
1100   Обновляет CurrentOffset операцией *= с TileHeight
1101   Обновляет CurrentOffset операцией += с int64(BlockX) * TileWidth * NumOfChannelDest
1104 Вызывает ParallelFor(NumberOfRowRead * NumberOfColumnRead , [this, BlockY, &WriteArray, &ReadArray, NumOfChannelDest, StepDest, NumberOfChannelInReadArray, SampleIndex, CurrentOffset, NumberOfColumnRead, TileWidth, &Adapter] (int32 PixelReadIndex) { int64 ReadIndex; int64 WriteIndex; if constexpr (bIsTiled) { const int32 PositionXInTile = PixelReadIndex % NumberOfColumnRead; const int32 PositionYInTile = PixelReadIndex / NumberOfColumnRead; WriteIndex = CurrentOffset + PositionXInTile * NumOfChannelDest + PositionYInTile * CurrSubImageWidth* NumOfChannelDest + SampleIndex; // The end of tile in X can be some garbage that act as padding data so that all tiles are the same size ReadIndex = PositionXInTile * NumberOfChannelInReadArray + PositionYInTile * TileWidth * NumberOfChannelInReadArray; } else { WriteIndex = CurrentOffset + int64(PixelReadIndex) * NumOfChannelDest + SampleIndex; ReadIndex = int64(PixelReadIndex) * NumberOfChannelInReadArray; } for (int32 I = 0; I < NumberOfChannelInReadArray; I++) { Adapter.ReadAndWrite(ReadArray, ReadIndex, WriteArray, WriteIndex); WriteIndex += StepDest; ++ReadIndex; } } , IsInGameThread() ? EParallelForFlags::None : EParallelForFlags::BackgroundPriority)
```

<a id="sym-1441809"></a>

## UE::ImageWrapper::Private::FTiffImageWrapper::UnpackIntoRawBufferImpl::__anon0cc4563e0402::__anon0cc4563e0502

Source/Runtime/ImageWrapper/Private/Formats/TiffImageWrapper.cpp, строка 1107 · function

```
UE::ImageWrapper::Private::FTiffImageWrapper::UnpackIntoRawBufferImpl::__anon0cc4563e0402::__anon0cc4563e0502(int32 PixelReadIndex)
```

Лямбда AST · строки 1107–1132

```
1105 Захват лямбды — [this, BlockY, &WriteArray, &ReadArray, NumOfChannelDest, StepDest, NumberOfChannelInReadArray, SampleIndex, CurrentOffset, NumberOfColumnRead, TileWidth, &Adapter]
1108 Объявляет — int64 ReadIndex;
1109 Объявляет — int64 WriteIndex;
1110 Если (bIsTiled)
1112   Объявляет — const int32 PositionXInTile = PixelReadIndex % NumberOfColumnRead;
1113   Объявляет — const int32 PositionYInTile = PixelReadIndex / NumberOfColumnRead;
1114   Записывает в WriteIndex значение CurrentOffset + PositionXInTile * NumOfChannelDest + PositionYInTile * CurrSubImageWidth* NumOfChannelDest + SampleIndex
1117   Записывает в ReadIndex значение PositionXInTile * NumberOfChannelInReadArray + PositionYInTile * TileWidth * NumberOfChannelInReadArray
1119 Иначе
1121   Записывает в WriteIndex значение CurrentOffset + int64(PixelReadIndex) * NumOfChannelDest + SampleIndex
1122   Записывает в ReadIndex значение int64(PixelReadIndex) * NumberOfChannelInReadArray
1125 Цикл — for (int32 I = 0; I < NumberOfChannelInReadArray; I++)
1127   Вызывает Adapter.ReadAndWrite(ReadArray, ReadIndex, WriteArray, WriteIndex)
1129   Обновляет WriteIndex операцией += с StepDest
1130   Операция — ++ReadIndex
```

<a id="sym-1441810"></a>

## UE::ImageWrapper::Private::FTiffImageWrapper::UnpackIntoRawBufferImpl::__anon0cc4563e0602

Source/Runtime/ImageWrapper/Private/Formats/TiffImageWrapper.cpp, строка 1188 · function

```
UE::ImageWrapper::Private::FTiffImageWrapper::UnpackIntoRawBufferImpl::__anon0cc4563e0602()
```

Лямбда AST · строки 1188–1191

```
1187 Захват лямбды — [&UsableBufferQueue, &ProcessDecodedData, NumberOfColumn, NumberOfRow, BufferPtr, SampleIndex, TileX, TileY]
1189 Вызывает ProcessDecodedData(NumberOfColumn, NumberOfRow, *(BufferPtr.Get()), SampleIndex, TileX, TileY)
1190 Вызывает UsableBufferQueue.Enqueue(BufferPtr)
```

<a id="sym-1441811"></a>

## UE::ImageWrapper::Private::FTiffImageWrapper::UnpackIntoRawBufferImpl::__anon0cc4563e0702

Source/Runtime/ImageWrapper/Private/Formats/TiffImageWrapper.cpp, строка 1244 · function

```
UE::ImageWrapper::Private::FTiffImageWrapper::UnpackIntoRawBufferImpl::__anon0cc4563e0702()
```

Лямбда AST · строки 1244–1248

```
1243 Захват лямбды — [this, &ProcessDecodedData, &UsableBufferQueue, NumberOfRowRead, BufferPtr, Y, SampleIndex]
1246 Вызывает ProcessDecodedData(CurrSubImageWidth, NumberOfRowRead, *(BufferPtr.Get()), SampleIndex, 0, Y)
1247 Вызывает UsableBufferQueue.Enqueue(BufferPtr)
```

<a id="sym-1441812"></a>

## UE::ImageWrapper::Private::FTiffImageWrapper::UnpackIntoRawBufferImpl::__anon0cc4563e0802

Source/Runtime/ImageWrapper/Private/Formats/TiffImageWrapper.cpp, строка 1267 · function

```
UE::ImageWrapper::Private::FTiffImageWrapper::UnpackIntoRawBufferImpl::__anon0cc4563e0802()
```

Лямбда AST · строки 1267–1271

```
1266 Захват лямбды — [this, &UsableBufferQueue, &ProcessDecodedData, BufferPtr, SampleIndex]
1269 Вызывает ProcessDecodedData(CurrSubImageWidth, CurrSubImageHeight, *(BufferPtr.Get()), SampleIndex, 0, 0)
1270 Вызывает UsableBufferQueue.Enqueue(BufferPtr)
```

<a id="sym-1441813"></a>

## UE::ImageWrapper::Private::FTiffImageWrapper::UnpackIntoRawBufferImpl::__anon0cc4563e0902

Source/Runtime/ImageWrapper/Private/Formats/TiffImageWrapper.cpp, строка 1291 · function

```
UE::ImageWrapper::Private::FTiffImageWrapper::UnpackIntoRawBufferImpl::__anon0cc4563e0902(int32 Index)
```

Лямбда AST · строки 1291–1301

```
1290 Захват лямбды — [NumOfChannelDest, &WriteArray]
1292 Объявляет — const int64 WriteIndex = int64(NumOfChannelDest) * Index + NumOfChannelDest-1;
1293 Если (std::is_same_v<DataTypeDest, FFloat16> || TIsFloatingPoint<DataTypeDest>::Value)
1295   Записывает в WriteArray[WriteIndex] значение DataTypeDest(1.f)
1297 Иначе
1299   Записывает в WriteArray[WriteIndex] значение TNumericLimits<DataTypeDest>::Max()
```

<a id="sym-1441814"></a>

## UE::ImageWrapper::Private::FTiffImageWrapper::~FTiffImageWrapper

Source/Runtime/ImageWrapper/Private/Formats/TiffImageWrapper.h, строка 17 · prototype

```
UE::ImageWrapper::Private::FTiffImageWrapper::~FTiffImageWrapper()
```

[Разбор связанной реализации](symbols-1442.md#sym-1441791)

<a id="sym-1441815"></a>

## UE::ImageWrapper::Private::FTiffImageWrapper::FTiffImageWrapper

Source/Runtime/ImageWrapper/Private/Formats/TiffImageWrapper.h, строка 19 · prototype

```
UE::ImageWrapper::Private::FTiffImageWrapper::FTiffImageWrapper()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1441816"></a>

## UE::ImageWrapper::Private::FTiffImageWrapper::FTiffImageWrapper

Source/Runtime/ImageWrapper/Private/Formats/TiffImageWrapper.h, строка 20 · prototype

```
UE::ImageWrapper::Private::FTiffImageWrapper::FTiffImageWrapper(FTiffImageWrapper &&)
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1441817"></a>

## UE::ImageWrapper::Private::FTiffImageWrapper::operator =

Source/Runtime/ImageWrapper/Private/Formats/TiffImageWrapper.h, строка 21 · prototype

```
FTiffImageWrapper & UE::ImageWrapper::Private::FTiffImageWrapper::operator =(FTiffImageWrapper &&)
```

Явное объявление · строки 21–21

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1441818"></a>

## UE::ImageWrapper::Private::FTiffImageWrapper::FTiffImageWrapper

Source/Runtime/ImageWrapper/Private/Formats/TiffImageWrapper.h, строка 23 · prototype

```
UE::ImageWrapper::Private::FTiffImageWrapper::FTiffImageWrapper(const FTiffImageWrapper &)
```

Явное объявление · строки 23–23

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1441819"></a>

## UE::ImageWrapper::Private::FTiffImageWrapper::operator =

Source/Runtime/ImageWrapper/Private/Formats/TiffImageWrapper.h, строка 24 · prototype

```
FTiffImageWrapper & UE::ImageWrapper::Private::FTiffImageWrapper::operator =(const FTiffImageWrapper &)
```

Явное объявление · строки 24–24

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1441820"></a>

## UE::ImageWrapper::Private::FTiffImageWrapper::Compress

Source/Runtime/ImageWrapper/Private/Formats/TiffImageWrapper.h, строка 27 · prototype

```
void UE::ImageWrapper::Private::FTiffImageWrapper::Compress(int32 Quality)
```

[Разбор связанной реализации](symbols-1442.md#sym-1441792)

Комментарий исходника

```
FImageWrapperBase Interface
```

<a id="sym-1441821"></a>

## UE::ImageWrapper::Private::FTiffImageWrapper::Uncompress

Source/Runtime/ImageWrapper/Private/Formats/TiffImageWrapper.h, строка 28 · prototype

```
void UE::ImageWrapper::Private::FTiffImageWrapper::Uncompress(const ERGBFormat InFormat,int32 InBitDepth)
```

[Разбор связанной реализации](symbols-1442.md#sym-1441795)

<a id="sym-1441822"></a>

## UE::ImageWrapper::Private::FTiffImageWrapper::Uncompress

Source/Runtime/ImageWrapper/Private/Formats/TiffImageWrapper.h, строка 29 · prototype

```
void UE::ImageWrapper::Private::FTiffImageWrapper::Uncompress(const ERGBFormat InFormat,int32 InBitDepth,FDecompressedImageOutput & OutDecompressedImage)
```

[Разбор связанной реализации](symbols-1442.md#sym-1441796)

<a id="sym-1441823"></a>

## UE::ImageWrapper::Private::FTiffImageWrapper::SetCompressed

Source/Runtime/ImageWrapper/Private/Formats/TiffImageWrapper.h, строка 30 · prototype

```
bool UE::ImageWrapper::Private::FTiffImageWrapper::SetCompressed(const void * InCompressedData,int64 InCompressedSize)
```

[Разбор связанной реализации](symbols-1442.md#sym-1441799)

<a id="sym-1441824"></a>

## UE::ImageWrapper::Private::FTiffImageWrapper::CanSetRawFormat

Source/Runtime/ImageWrapper/Private/Formats/TiffImageWrapper.h, строка 32 · prototype

```
bool UE::ImageWrapper::Private::FTiffImageWrapper::CanSetRawFormat(const ERGBFormat InFormat,const int32 InBitDepth) const
```

[Разбор связанной реализации](symbols-1442.md#sym-1441793)

<a id="sym-1441825"></a>

## UE::ImageWrapper::Private::FTiffImageWrapper::GetSupportedRawFormat

Source/Runtime/ImageWrapper/Private/Formats/TiffImageWrapper.h, строка 33 · prototype

```
ERawImageFormat::Type UE::ImageWrapper::Private::FTiffImageWrapper::GetSupportedRawFormat(const ERawImageFormat::Type InFormat) const
```

[Разбор связанной реализации](symbols-1442.md#sym-1441794)

<a id="sym-1441826"></a>

## UE::ImageWrapper::Private::FTiffImageWrapper::Uncompress_Internal

Source/Runtime/ImageWrapper/Private/Formats/TiffImageWrapper.h, строка 36 · prototype

```
bool UE::ImageWrapper::Private::FTiffImageWrapper::Uncompress_Internal(const ERGBFormat InFormat,int32 InBitDepth,TMap<FString,FString> & OutTagMetaData)
```

[Разбор связанной реализации](symbols-1442.md#sym-1441797)

<a id="sym-1441827"></a>

## UE::ImageWrapper::Private::FTiffImageWrapper::ReleaseTiffImage

Source/Runtime/ImageWrapper/Private/Formats/TiffImageWrapper.h, строка 38 · prototype

```
void UE::ImageWrapper::Private::FTiffImageWrapper::ReleaseTiffImage()
```

[Разбор связанной реализации](symbols-1442.md#sym-1441800)

<a id="sym-1441828"></a>

## UE::ImageWrapper::Private::FTiffImageWrapper::UnpackIntoRawBuffer

Source/Runtime/ImageWrapper/Private/Formats/TiffImageWrapper.h, строка 42 · prototype

```
void UE::ImageWrapper::Private::FTiffImageWrapper::UnpackIntoRawBuffer(const uint8 NumOfChannelDst)
```

[Разбор связанной реализации](symbols-1442.md#sym-1441804)

Комментарий исходника

```
Unpack the compressed data into the raw buffer. It will also add the alpha channel when needed.
```

<a id="sym-1441829"></a>

## UE::ImageWrapper::Private::FTiffImageWrapper::CallUnpackIntoRawBufferImpl

Source/Runtime/ImageWrapper/Private/Formats/TiffImageWrapper.h, строка 45 · prototype

```
void UE::ImageWrapper::Private::FTiffImageWrapper::CallUnpackIntoRawBufferImpl(uint8 NumOfChannelDest,const bool bIsTiled)
```

[Разбор связанной реализации](symbols-1442.md#sym-1441801)

<a id="sym-1441830"></a>

## UE::ImageWrapper::Private::FTiffImageWrapper::DefaultCallUnpackIntoRawBufferImpl

Source/Runtime/ImageWrapper/Private/Formats/TiffImageWrapper.h, строка 48 · prototype

```
void UE::ImageWrapper::Private::FTiffImageWrapper::DefaultCallUnpackIntoRawBufferImpl(uint8 NumOfChannelDest,const bool bIsTiled)
```

[Разбор связанной реализации](symbols-1442.md#sym-1441802)

<a id="sym-1441831"></a>

## UE::ImageWrapper::Private::FTiffImageWrapper::PaletteCallUnpackIntoRawBufferImpl

Source/Runtime/ImageWrapper/Private/Formats/TiffImageWrapper.h, строка 51 · prototype

```
void UE::ImageWrapper::Private::FTiffImageWrapper::PaletteCallUnpackIntoRawBufferImpl(uint8 NumOfChannelDest,const bool bIsTiled)
```

[Разбор связанной реализации](symbols-1442.md#sym-1441803)

<a id="sym-1441832"></a>

## UE::ImageWrapper::Private::FTiffImageWrapper::UnpackIntoRawBufferImpl

Source/Runtime/ImageWrapper/Private/Formats/TiffImageWrapper.h, строка 54 · prototype

```
bool UE::ImageWrapper::Private::FTiffImageWrapper::UnpackIntoRawBufferImpl(const uint8 NumOfChannelDest,const bool bAddAlpha)
```

[Разбор связанной реализации](symbols-1442.md#sym-1441807)

<a id="sym-1441833"></a>

## UE::ImageWrapper::Private::FTiffImageWrapper::Reset

Source/Runtime/ImageWrapper/Private/Formats/TiffImageWrapper.h, строка 73 · function

```
void UE::ImageWrapper::Private::FTiffImageWrapper::Reset()
```

AST · строки 73–87

```
75 Вызывает FImageWrapperBase::Reset()
77 Вызывает ReleaseTiffImage()
79 Записывает в CurrentPosition значение 0
80 Записывает в Photometric значение 0
81 Записывает в Compression значение 0
82 Записывает в BitsPerSample значение 0
83 Записывает в SamplesPerPixel значение 0
84 Записывает в SampleFormat значение 0
86 Вызывает SubImageBuffer.Empty()
```

<a id="sym-1441834"></a>

## ue_malloc

Source/Runtime/ImageWrapper/Private/Formats/UEJpegImageWrapper.cpp, строка 15 · function

```
void * ue_malloc(size_t size)
```

Возвращает результат FMemory::Malloc с аргументами size. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 15–18

```
17 Возвращает FMemory::Malloc(size)
```

<a id="sym-1441835"></a>

## ue_free

Source/Runtime/ImageWrapper/Private/Formats/UEJpegImageWrapper.cpp, строка 20 · function

```
void ue_free(void * ptr)
```

Передаёт управление FMemory::Free с аргументами ptr. Сам вызов записан как отдельная инструкция.

AST · строки 20–23

```
22 Вызывает FMemory::Free(ptr)
```

<a id="sym-1441836"></a>

## ue_realloc

Source/Runtime/ImageWrapper/Private/Formats/UEJpegImageWrapper.cpp, строка 25 · function

```
void * ue_realloc(void * ptr,size_t size)
```

Возвращает результат FMemory::Realloc с аргументами ptr, size. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–28

```
27 Возвращает FMemory::Realloc(ptr, size)
```

<a id="sym-1441837"></a>

## FUEJpegImageWrapper::FUEJpegImageWrapper

Source/Runtime/ImageWrapper/Private/Formats/UEJpegImageWrapper.cpp, строка 31 · function

```
FUEJpegImageWrapper::FUEJpegImageWrapper(int32 InNumComponents)
```

AST · строки 31–38

```
32 Инициализирует — : FImageWrapperBase() , NumComponents(InNumComponents)
36 Объявляет — static uejpeg_alloc_t UeAlloc = { ue_malloc, ue_free, ue_realloc };
37 Вызывает uejpeg_set_alloc(&UeAlloc)
```

<a id="sym-1441838"></a>

## FUEJpegImageWrapper::~FUEJpegImageWrapper

Source/Runtime/ImageWrapper/Private/Formats/UEJpegImageWrapper.cpp, строка 41 · function

```
FUEJpegImageWrapper::~FUEJpegImageWrapper()
```

AST · строки 41–43

```
42 Пустое тело функции.
```

<a id="sym-1441839"></a>

## FUEJpegImageWrapper::SetCompressed

Source/Runtime/ImageWrapper/Private/Formats/UEJpegImageWrapper.cpp, строка 48 · function

```
bool FUEJpegImageWrapper::SetCompressed(const void * InCompressedData,int64 InCompressedSize)
```

AST · строки 48–158

```
51 Если (InCompressedSize < 0 || InCompressedSize > MAX_uint32)
53   Возвращает false
56 Объявляет — int x, y, n;
57 Объявляет — unsigned char* d;
60 Если (!FMemory::Memcmp(InCompressedData, "\xFF\xD8\xFF", 3))
63   Объявляет — unsigned char* UEJData = 0;
64   Объявляет — int UEJDataSize = 0;
66   Объявляет — uejpeg_encode_context_t ctx = uejpeg_encode_jpeg_mem_threaded_start((uint8*)InCompressedData, InCompressedSize, 0);
67   Если (ctx.error)
69     Возвращает false
71   Вызывает ParallelFor(ctx.jobs_to_run, [&](int idx) { uejpeg_encode_jpeg_thread_run(&ctx, idx); })
74   Объявляет — int err = uejpeg_encode_jpeg_mem_threaded_finish(&ctx, &UEJData, &UEJDataSize);
75   Если (err)
77     Возвращает false
83   Объявляет — uejpeg_decode_context_t ctx = uejpeg_decode_mem_threaded_start(UEJData, UEJDataSize, UEJPEG_FLAG_FASTDCT);
84   Если (ctx.error)
86     Вызывает FMemory::Free(UEJData)
87     Возвращает false
89   Вызывает ParallelFor(ctx.jobs_to_run, [&](int idx) { uejpeg_decode_thread_run(&ctx, idx); })
92   Записывает в d значение uejpeg_decode_threaded_finish(&ctx, &x, &y, &n)
94   Если (!d)
96     Вызывает FMemory::Free(UEJData)
97     Возвращает false
99   Вызывает FMemory::Free(d)
101   Если (!FImageWrapperBase::SetCompressed(UEJData, UEJDataSize))
103     Вызывает FMemory::Free(UEJData)
104     Возвращает false
107   Вызывает FMemory::Free(UEJData)
109 Иначе
111   Объявляет — uejpeg_decode_context_t ctx = uejpeg_decode_mem_threaded_start((uint8*)InCompressedData, (uint32)InCompressedSize, UEJPEG_FLAG_FASTDCT);
112   Если (ctx.error)
114     Возвращает false
116   Вызывает ParallelFor(ctx.jobs_to_run, [&](int idx) { uejpeg_decode_thread_run(&ctx, idx); })
119   Записывает в d значение uejpeg_decode_threaded_finish(&ctx, &x, &y, &n)
120   Если (!d)
122     Возвращает false
124   Вызывает FMemory::Free(d)
126   Если (!FImageWrapperBase::SetCompressed(InCompressedData, InCompressedSize))
128     Возвращает false
134 Записывает в BitDepth значение 8
136 Записывает в Width значение x
137 Записывает в Height значение y
139 Выбор ветви — switch (n)
141   Ветка 1
142     Записывает в Format значение ERGBFormat::Gray
143     Выходит из ближайшего цикла или switch — break;
144   Ветка 4
145     Записывает в Format значение ERGBFormat::RGBA
146     Выходит из ближайшего цикла или switch — break;
147   Ветка default
148     Возвращает false
151 Если ( ! FImageCoreUtils::IsImageImportPossible(Width,Height) )
153   Вызывает SetError(TEXT("Image dimensions are not possible to import"))
154   Возвращает false
157 Возвращает true
```

<a id="sym-1441840"></a>

## FUEJpegImageWrapper::SetCompressed::__anond2222e550102

Source/Runtime/ImageWrapper/Private/Formats/UEJpegImageWrapper.cpp, строка 71 · function

```
FUEJpegImageWrapper::SetCompressed::__anond2222e550102(int idx)
```

Лямбда AST · строки 71–73

```
71 Захват лямбды — [&]
72 Вызывает uejpeg_encode_jpeg_thread_run(&ctx, idx)
```

<a id="sym-1441841"></a>

## FUEJpegImageWrapper::SetCompressed::__anond2222e550202

Source/Runtime/ImageWrapper/Private/Formats/UEJpegImageWrapper.cpp, строка 89 · function

```
FUEJpegImageWrapper::SetCompressed::__anond2222e550202(int idx)
```

Лямбда AST · строки 89–91

```
89 Захват лямбды — [&]
90 Вызывает uejpeg_decode_thread_run(&ctx, idx)
```

<a id="sym-1441842"></a>

## FUEJpegImageWrapper::SetCompressed::__anond2222e550302

Source/Runtime/ImageWrapper/Private/Formats/UEJpegImageWrapper.cpp, строка 116 · function

```
FUEJpegImageWrapper::SetCompressed::__anond2222e550302(int idx)
```

Лямбда AST · строки 116–118

```
116 Захват лямбды — [&]
117 Вызывает uejpeg_decode_thread_run(&ctx, idx)
```

<a id="sym-1441843"></a>

## FUEJpegImageWrapper::CanSetRawFormat

Source/Runtime/ImageWrapper/Private/Formats/UEJpegImageWrapper.cpp, строка 162 · function

```
bool FUEJpegImageWrapper::CanSetRawFormat(const ERGBFormat InFormat,const int32 InBitDepth) const
```

AST · строки 162–165

```
164 Возвращает ((InFormat == ERGBFormat::RGBA || InFormat == ERGBFormat::BGRA || InFormat == ERGBFormat::Gray) && InBitDepth == 8)
```

<a id="sym-1441844"></a>

## FUEJpegImageWrapper::GetSupportedRawFormat

Source/Runtime/ImageWrapper/Private/Formats/UEJpegImageWrapper.cpp, строка 168 · function

```
ERawImageFormat::Type FUEJpegImageWrapper::GetSupportedRawFormat(const ERawImageFormat::Type InFormat) const
```

AST · строки 168–187

```
170 Выбор ветви — switch(InFormat)
172   Ветка ERawImageFormat::G8
173   Ветка ERawImageFormat::BGRA8
174     Возвращает InFormat
175   Ветка ERawImageFormat::BGRE8
176   Ветка ERawImageFormat::RGBA16
177   Ветка ERawImageFormat::RGBA16F
178   Ветка ERawImageFormat::RGBA32F
179   Ветка ERawImageFormat::G16
180   Ветка ERawImageFormat::R16F
181   Ветка ERawImageFormat::R32F
182     Возвращает ERawImageFormat::BGRA8
183   Ветка default
184     Вызывает check(0)
185     Возвращает ERawImageFormat::BGRA8
186 Операция — ;
```

<a id="sym-1441845"></a>

## FUEJpegImageWrapper::Compress

Source/Runtime/ImageWrapper/Private/Formats/UEJpegImageWrapper.cpp, строка 189 · function

```
void FUEJpegImageWrapper::Compress(int32 Quality)
```

AST · строки 189–245

```
191 Если (Quality == 0)
194   Записывает в Quality значение 85
196 Иначе
196   Если (Quality == (int32)EImageCompressionQuality::Uncompressed)
199     Записывает в Quality значение 100
201   Иначе
203     Вызывает ensure(Quality >= 1 && Quality <= 100)
205     Операция — #define JPEG_QUALITY_MIN 40
207     Записывает в Quality значение FMath::Clamp(Quality, JPEG_QUALITY_MIN, 100)
210 Если (CompressedData.Num() == 0)
212   Вызывает check(RawData.Num())
213   Вызывает check(Width > 0)
214   Вызывает check(Height > 0)
217   Если (Format == ERGBFormat::BGRA)
219     Объявляет — FColor* Colors = (FColor*)RawData.GetData();
220     Объявляет — const int32 NumColors = RawData.Num() / 4;
221     Цикл — for(int32 ColorIndex = 0; ColorIndex < NumColors; ColorIndex++)
223       Объявляет — int32 tmp = Colors[ColorIndex].B;
224       Записывает в Colors[ColorIndex].B значение Colors[ColorIndex].R
225       Записывает в Colors[ColorIndex].R значение tmp
230   Объявляет — int data_size;
231   Объявляет — unsigned char* data;
232   Объявляет — uejpeg_encode_image_context_t ctx = uejpeg_encode_image_mem_threaded_start(Width, Height, NumComponents, RawData.GetData(), Quality, 0);
233   Вызывает check(!ctx.error)
234   Вызывает ParallelFor(ctx.jobs_to_run, [&](int idx) { uejpeg_encode_image_thread_run(&ctx, idx); })
237   Объявляет — int error = uejpeg_encode_image_mem_threaded_finish(&ctx, &data, &data_size);
238   Вызывает check(!error)
240   Вызывает CompressedData.Reset(data_size)
241   Вызывает CompressedData.AddUninitialized(data_size)
242   Вызывает FMemory::Memcpy(CompressedData.GetData(), data, data_size)
243   Вызывает FMemory::Free(data)
```

<a id="sym-1441846"></a>

## FUEJpegImageWrapper::Compress::__anond2222e550402

Source/Runtime/ImageWrapper/Private/Formats/UEJpegImageWrapper.cpp, строка 234 · function

```
FUEJpegImageWrapper::Compress::__anond2222e550402(int idx)
```

Лямбда AST · строки 234–236

```
234 Захват лямбды — [&]
235 Вызывает uejpeg_encode_image_thread_run(&ctx, idx)
```

<a id="sym-1441847"></a>

## FUEJpegImageWrapper::Uncompress

Source/Runtime/ImageWrapper/Private/Formats/UEJpegImageWrapper.cpp, строка 248 · function

```
void FUEJpegImageWrapper::Uncompress(const ERGBFormat InFormat,int32 InBitDepth)
```

AST · строки 248–285

```
251 Если (RawData.Num() != 0)
253   Завершает вызов без значения
256 Вызывает check(CompressedData.Num())
258 Объявляет — int32 NumColors;
259 Объявляет — int32 jpegWidth,jpegHeight;
260 Объявляет — uint8* OutData;
261 Объявляет — uejpeg_decode_context_t ctx = uejpeg_decode_mem_threaded_start(CompressedData.GetData(), CompressedData.Num(), UEJPEG_FLAG_FASTDCT);
262 Если (ctx.error)
264   Завершает вызов без значения
266 Вызывает ParallelFor(ctx.jobs_to_run, [&](int idx) { uejpeg_decode_thread_run(&ctx, idx); })
269 Записывает в OutData значение uejpeg_decode_threaded_finish(&ctx, &jpegWidth, &jpegHeight, &NumColors)
271 Если (OutData)
273   Записывает в Width значение jpegWidth
274   Записывает в Height значение jpegHeight
275   Вызывает RawData.Reset(Width * Height * NumColors)
276   Вызывает RawData.AddUninitialized(Width * Height * NumColors)
277   Вызывает FMemory::Memcpy(RawData.GetData(), OutData, RawData.Num())
278   Вызывает FMemory::Free(OutData)
280 Иначе
282   Вызывает UE_LOGF(LogImageWrapper, Error, "UEJPEG Decompress Error")
283   Вызывает RawData.Empty()
```

<a id="sym-1441848"></a>

## FUEJpegImageWrapper::Uncompress::__anond2222e550502

Source/Runtime/ImageWrapper/Private/Formats/UEJpegImageWrapper.cpp, строка 266 · function

```
FUEJpegImageWrapper::Uncompress::__anond2222e550502(int idx)
```

Лямбда AST · строки 266–268

```
266 Захват лямбды — [&]
267 Вызывает uejpeg_decode_thread_run(&ctx, idx)
```

<a id="sym-1441849"></a>

## FUEJpegImageWrapper::GetExportData

Source/Runtime/ImageWrapper/Private/Formats/UEJpegImageWrapper.cpp, строка 287 · function

```
TArray64<uint8> FUEJpegImageWrapper::GetExportData(int32 Quality)
```

AST · строки 287–299

```
289 Объявляет — uint8* Data;
290 Объявляет — int Size;
291 Вызывает uejpeg_decode_mem_to_jpeg(CompressedData.GetData(), CompressedData.Num(), &Data, &Size, 0)
293 Объявляет — TArray64<uint8> ExportData;
294 Вызывает ExportData.Reset()
295 Вызывает ExportData.AddUninitialized(Size)
296 Вызывает FMemory::Memcpy(ExportData.GetData(), Data, Size)
297 Вызывает FMemory::Free(Data)
298 Возвращает ExportData
```

<a id="sym-1441850"></a>

## FUEJpegImageWrapper::FUEJpegImageWrapper

Source/Runtime/ImageWrapper/Private/Formats/UEJpegImageWrapper.h, строка 17 · prototype

```
FUEJpegImageWrapper::FUEJpegImageWrapper(int32 InNumComponents=4)
```

[Разбор связанной реализации](symbols-1442.md#sym-1441837)

Комментарий исходника

```
NumComponents == 1 for GrayscaleJPEG
```

<a id="sym-1441851"></a>

## FUEJpegImageWrapper::~FUEJpegImageWrapper

Source/Runtime/ImageWrapper/Private/Formats/UEJpegImageWrapper.h, строка 19 · prototype

```
FUEJpegImageWrapper::~FUEJpegImageWrapper()
```

[Разбор связанной реализации](symbols-1442.md#sym-1441838)

<a id="sym-1441852"></a>

## FUEJpegImageWrapper::SetCompressed

Source/Runtime/ImageWrapper/Private/Formats/UEJpegImageWrapper.h, строка 25 · prototype

```
bool FUEJpegImageWrapper::SetCompressed(const void * InCompressedData,int64 InCompressedSize)
```

[Разбор связанной реализации](symbols-1442.md#sym-1441839)

<a id="sym-1441853"></a>

## FUEJpegImageWrapper::Uncompress

Source/Runtime/ImageWrapper/Private/Formats/UEJpegImageWrapper.h, строка 26 · prototype

```
void FUEJpegImageWrapper::Uncompress(const ERGBFormat InFormat,int32 InBitDepth)
```

[Разбор связанной реализации](symbols-1442.md#sym-1441847)

<a id="sym-1441854"></a>

## FUEJpegImageWrapper::Compress

Source/Runtime/ImageWrapper/Private/Formats/UEJpegImageWrapper.h, строка 27 · prototype

```
void FUEJpegImageWrapper::Compress(int32 Quality)
```

[Разбор связанной реализации](symbols-1442.md#sym-1441845)

<a id="sym-1441855"></a>

## FUEJpegImageWrapper::GetExportData

Source/Runtime/ImageWrapper/Private/Formats/UEJpegImageWrapper.h, строка 28 · prototype

```
TArray64<uint8> FUEJpegImageWrapper::GetExportData(int32 Quality)
```

[Разбор связанной реализации](symbols-1442.md#sym-1441849)

<a id="sym-1441856"></a>

## FUEJpegImageWrapper::CanSetRawFormat

Source/Runtime/ImageWrapper/Private/Formats/UEJpegImageWrapper.h, строка 30 · prototype

```
bool FUEJpegImageWrapper::CanSetRawFormat(const ERGBFormat InFormat,const int32 InBitDepth) const
```

[Разбор связанной реализации](symbols-1442.md#sym-1441843)

<a id="sym-1441857"></a>

## FUEJpegImageWrapper::GetSupportedRawFormat

Source/Runtime/ImageWrapper/Private/Formats/UEJpegImageWrapper.h, строка 31 · prototype

```
ERawImageFormat::Type FUEJpegImageWrapper::GetSupportedRawFormat(const ERawImageFormat::Type InFormat) const
```

[Разбор связанной реализации](symbols-1442.md#sym-1441844)

<a id="sym-1441858"></a>

## FImageWrapperBase::FImageWrapperBase

Source/Runtime/ImageWrapper/Private/ImageWrapperBase.cpp, строка 11 · function

```
FImageWrapperBase::FImageWrapperBase()
```

AST · строки 11–16

```
12 Инициализирует — : Format(ERGBFormat::Invalid) , BitDepth(0) , Width(0) , Height(0)
16 Пустое тело функции.
```

<a id="sym-1441859"></a>

## FImageWrapperBase::Reset

Source/Runtime/ImageWrapper/Private/ImageWrapperBase.cpp, строка 22 · function

```
void FImageWrapperBase::Reset()
```

AST · строки 22–33

```
24 Вызывает LastError.Empty()
26 Вызывает RawData.Empty()
27 Вызывает CompressedData.Empty()
29 Записывает в Format значение ERGBFormat::Invalid
30 Записывает в BitDepth значение 0
31 Записывает в Width значение 0
32 Записывает в Height значение 0
```

<a id="sym-1441860"></a>

## FImageWrapperBase::SetError

Source/Runtime/ImageWrapper/Private/ImageWrapperBase.cpp, строка 36 · function

```
void FImageWrapperBase::SetError(const TCHAR * ErrorMessage)
```

Выполняет присваивание LastError из ErrorMessage. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 36–39

```
38 Записывает в LastError значение ErrorMessage
```

<a id="sym-1441861"></a>

## FImageWrapperBase::Uncompress

Source/Runtime/ImageWrapper/Private/ImageWrapperBase.cpp, строка 45 · function

```
void FImageWrapperBase::Uncompress(const ERGBFormat InFormat,int32 InBitDepth,FDecompressedImageOutput & OutDecompressedImage)
```

AST · строки 45–50

```
47 Записывает в OutDecompressedImage значение FDecompressedImageOutput()
48 Вызывает Uncompress(InFormat, InBitDepth)
49 Вызывает OutDecompressedImage.MipMapImage.AddMipImage(MoveTemp(RawData), GetWidth(), GetHeight())
```

<a id="sym-1441862"></a>

## FImageWrapperBase::GetCompressed

Source/Runtime/ImageWrapper/Private/ImageWrapperBase.cpp, строка 52 · function

```
TArray64<uint8> FImageWrapperBase::GetCompressed(int32 Quality)
```

AST · строки 52–58

```
54 Вызывает LastError.Empty()
55 Вызывает Compress(Quality)
57 Возвращает MoveTemp(CompressedData)
```

<a id="sym-1441863"></a>

## FImageWrapperBase::GetRaw

Source/Runtime/ImageWrapper/Private/ImageWrapperBase.cpp, строка 61 · function

```
bool FImageWrapperBase::GetRaw(const ERGBFormat InFormat,int32 InBitDepth,TArray64<uint8> & OutRawData)
```

AST · строки 61–80

```
63 Вызывает LastError.Empty()
64 Вызывает Uncompress(InFormat, InBitDepth)
66 Если (!LastError.IsEmpty())
68   Вызывает UE_LOGF(LogImageWrapper, Warning, "ImageWrapper GetRaw failed: %ls", *LastError)
69   Возвращает false
72 Если (RawData.IsEmpty())
74   Возвращает false
77 Записывает в OutRawData значение MoveTemp(RawData)
79 Возвращает true
```

<a id="sym-1441864"></a>

## FImageWrapperBase::GetRaw

Source/Runtime/ImageWrapper/Private/ImageWrapperBase.cpp, строка 82 · function

```
bool FImageWrapperBase::GetRaw(const ERGBFormat InFormat,int32 InBitDepth,FDecompressedImageOutput & OutDecompressedImage)
```

AST · строки 82–101

```
84 Вызывает LastError.Empty()
87 Вызывает Uncompress(InFormat, InBitDepth, OutDecompressedImage)
89 Если (!LastError.IsEmpty())
91   Вызывает UE_LOGF(LogImageWrapper, Warning, "ImageWrapper GetRaw failed: %ls", *LastError)
92   Возвращает false
95 Если (OutDecompressedImage.MipMapImage.RawData.IsEmpty())
97   Возвращает false
100 Возвращает true
```

<a id="sym-1441865"></a>

## FImageWrapperBase::SetCompressed

Source/Runtime/ImageWrapper/Private/ImageWrapperBase.cpp, строка 104 · function

```
bool FImageWrapperBase::SetCompressed(const void * InCompressedData,int64 InCompressedSize)
```

AST · строки 104–122

```
106 Вызывает Reset()
107 Вызывает RawData.Empty()
109 Если (InCompressedSize > 0 && InCompressedData != nullptr)
114   Вызывает CompressedData.Empty(InCompressedSize)
115   Вызывает CompressedData.AddUninitialized(InCompressedSize)
116   Вызывает FMemory::Memcpy(CompressedData.GetData(), InCompressedData, InCompressedSize)
118   Возвращает true
121 Возвращает false
```

<a id="sym-1441866"></a>

## FImageWrapperBase::SetRaw

Source/Runtime/ImageWrapper/Private/ImageWrapperBase.cpp, строка 125 · function

```
bool FImageWrapperBase::SetRaw(const void * InRawData,int64 InRawSize,const int32 InWidth,const int32 InHeight,const ERGBFormat InFormat,const int32 InBitDepth,const int32 InBytesPerRow)
```

AST · строки 125–182

```
127 Операция — #define check_and_return_false(exp) do { check(exp); if ( ! (exp) ) return false; } while(0)
129 Вызывает check_and_return_false(InRawData != NULL)
130 Вызывает check_and_return_false(InRawSize > 0)
131 Вызывает check_and_return_false(InWidth > 0)
132 Вызывает check_and_return_false(InHeight > 0)
133 Вызывает check_and_return_false(InBytesPerRow >= 0)
135 Вызывает Reset()
136 Вызывает CompressedData.Empty()
138 Если ( ! CanSetRawFormat(InFormat,InBitDepth) )
140   Вызывает UE_LOGF(LogImageWrapper, Warning, "ImageWrapper unsupported format; check CanSetRawFormat; %d x %d", (int)InFormat,InBitDepth)
141   Возвращает false
144 Записывает в Format значение InFormat
145 Записывает в BitDepth значение InBitDepth
146 Записывает в Width значение InWidth
147 Записывает в Height значение InHeight
149 Объявляет — int64 BytesPerRow = GetBytesPerRow();
151 Объявляет — int64 RawSize = BytesPerRow * Height;
152 Вызывает RawData.Empty(RawSize)
153 Вызывает RawData.AddUninitialized(RawSize)
156 Если ( InBytesPerRow == 0 || BytesPerRow == InBytesPerRow )
161   Вызывает check_and_return_false( InRawSize >= RawSize )
163   Вызывает FMemory::Memcpy(RawData.GetData(), InRawData, RawSize)
165 Иначе
170   Вызывает check_and_return_false(InBytesPerRow > BytesPerRow)
171   Вызывает check_and_return_false(InRawSize >= (int64) (Height-1)*InBytesPerRow + BytesPerRow)
173   Цикл — for (int32 y = 0; y < Height; y++)
175     Вызывает FMemory::Memcpy(RawData.GetData() + (y * BytesPerRow), (uint8*)InRawData + (int64) y * InBytesPerRow, BytesPerRow)
179 Операция — #undef check_and_return_false
181 Возвращает true
```

<a id="sym-1441867"></a>

## IImageWrapper::GetRGBFormatBytesPerPel

Source/Runtime/ImageWrapper/Private/ImageWrapperBase.cpp, строка 185 · function

```
int64 IImageWrapper::GetRGBFormatBytesPerPel(ERGBFormat RGBFormat,int BitDepth)
```

AST · строки 185–247

```
187 Выбор ветви — switch(RGBFormat)
189   Ветка ERGBFormat::RGBA
190   Ветка ERGBFormat::BGRA
191     Если ( BitDepth == 8 )
193       Возвращает 4
195     Иначе
195       Если ( BitDepth == 16 )
197         Возвращает 8
199     Выходит из ближайшего цикла или switch — break;
201   Ветка ERGBFormat::Gray
202     Если ( BitDepth == 8 )
204       Возвращает 1
206     Иначе
206       Если ( BitDepth == 16 )
208         Возвращает 2
210     Выходит из ближайшего цикла или switch — break;
212   Ветка ERGBFormat::BGRE
213     Если ( BitDepth == 8 )
215       Возвращает 4
217     Выходит из ближайшего цикла или switch — break;
219   Ветка ERGBFormat::RGBAF
220     Если ( BitDepth == 16 )
222       Возвращает 8
224     Иначе
224       Если ( BitDepth == 32 )
226         Возвращает 16
228     Выходит из ближайшего цикла или switch — break;
230   Ветка ERGBFormat::GrayF
231     Если ( BitDepth == 16 )
233       Возвращает 2
235     Иначе
235       Если ( BitDepth == 32 )
237         Возвращает 4
239     Выходит из ближайшего цикла или switch — break;
241   Ветка default
242     Выходит из ближайшего цикла или switch — break;
245 Вызывает UE_LOGF(LogImageWrapper, Error, "GetRGBFormatBytesPerPel not handled : %d,%d", (int)RGBFormat,BitDepth )
246 Возвращает 0
```

<a id="sym-1441868"></a>

## IImageWrapper::ConvertRGBFormat

Source/Runtime/ImageWrapper/Private/ImageWrapperBase.cpp, строка 250 · function

```
ERawImageFormat::Type IImageWrapper::ConvertRGBFormat(ERGBFormat RGBFormat,int BitDepth,bool * bIsExactMatch)
```

AST · строки 250–341

```
252 Объявляет — bool bIsExactMatchDummy;
253 Если ( ! bIsExactMatch )
255   Записывает в bIsExactMatch значение &bIsExactMatchDummy
258 Выбор ветви — switch(RGBFormat)
260   Ветка ERGBFormat::RGBA
261     Если ( BitDepth == 8 )
263       Записывает в *bIsExactMatch значение false
264       Возвращает ERawImageFormat::BGRA8
266     Иначе
266       Если ( BitDepth == 16 )
268         Записывает в *bIsExactMatch значение true
269         Возвращает ERawImageFormat::RGBA16
271     Выходит из ближайшего цикла или switch — break;
273   Ветка ERGBFormat::BGRA
274     Если ( BitDepth == 8 )
276       Записывает в *bIsExactMatch значение true
277       Возвращает ERawImageFormat::BGRA8
279     Иначе
279       Если ( BitDepth == 16 )
281         Записывает в *bIsExactMatch значение false
282         Возвращает ERawImageFormat::RGBA16
284     Выходит из ближайшего цикла или switch — break;
286   Ветка ERGBFormat::Gray
287     Если ( BitDepth == 8 )
289       Записывает в *bIsExactMatch значение true
290       Возвращает ERawImageFormat::G8
292     Иначе
292       Если ( BitDepth == 16 )
294         Записывает в *bIsExactMatch значение true
295         Возвращает ERawImageFormat::G16
297     Выходит из ближайшего цикла или switch — break;
299   Ветка ERGBFormat::BGRE
300     Если ( BitDepth == 8 )
302       Записывает в *bIsExactMatch значение true
303       Возвращает ERawImageFormat::BGRE8
305     Выходит из ближайшего цикла или switch — break;
307   Ветка ERGBFormat::RGBAF
308     Если ( BitDepth == 16 )
310       Записывает в *bIsExactMatch значение true
311       Возвращает ERawImageFormat::RGBA16F
313     Иначе
313       Если ( BitDepth == 32 )
315         Записывает в *bIsExactMatch значение true
316         Возвращает ERawImageFormat::RGBA32F
318     Выходит из ближайшего цикла или switch — break;
320   Ветка ERGBFormat::GrayF
321     Если ( BitDepth == 16 )
323       Записывает в *bIsExactMatch значение true
324       Возвращает ERawImageFormat::R16F
326     Иначе
326       Если ( BitDepth == 32 )
328         Записывает в *bIsExactMatch значение true
329         Возвращает ERawImageFormat::R32F
331     Выходит из ближайшего цикла или switch — break;
333   Ветка default
334     Выходит из ближайшего цикла или switch — break;
337 Вызывает UE_LOGF(LogImageWrapper, Warning, "ConvertRGBFormat not handled : %d,%d", (int)RGBFormat,BitDepth )
339 Записывает в *bIsExactMatch значение false
340 Возвращает ERawImageFormat::Invalid
```

<a id="sym-1441869"></a>

## IImageWrapper::ConvertRawImageFormat

Source/Runtime/ImageWrapper/Private/ImageWrapperBase.cpp, строка 343 · function

```
void IImageWrapper::ConvertRawImageFormat(ERawImageFormat::Type RawFormat,ERGBFormat & OutFormat,int & OutBitDepth)
```

AST · строки 343–387

```
345 Выбор ветви — switch(RawFormat)
347   Ветка ERawImageFormat::G8
348     Записывает в OutFormat значение ERGBFormat::Gray
349     Записывает в OutBitDepth значение 8
350     Выходит из ближайшего цикла или switch — break;
351   Ветка ERawImageFormat::BGRA8
352     Записывает в OutFormat значение ERGBFormat::BGRA
353     Записывает в OutBitDepth значение 8
354     Выходит из ближайшего цикла или switch — break;
355   Ветка ERawImageFormat::BGRE8
356     Записывает в OutFormat значение ERGBFormat::BGRE
357     Записывает в OutBitDepth значение 8
358     Выходит из ближайшего цикла или switch — break;
359   Ветка ERawImageFormat::RGBA16
360     Записывает в OutFormat значение ERGBFormat::RGBA
361     Записывает в OutBitDepth значение 16
362     Выходит из ближайшего цикла или switch — break;
363   Ветка ERawImageFormat::RGBA16F
364     Записывает в OutFormat значение ERGBFormat::RGBAF
365     Записывает в OutBitDepth значение 16
366     Выходит из ближайшего цикла или switch — break;
367   Ветка ERawImageFormat::RGBA32F
368     Записывает в OutFormat значение ERGBFormat::RGBAF
369     Записывает в OutBitDepth значение 32
370     Выходит из ближайшего цикла или switch — break;
371   Ветка ERawImageFormat::G16
372     Записывает в OutFormat значение ERGBFormat::Gray
373     Записывает в OutBitDepth значение 16
374     Выходит из ближайшего цикла или switch — break;
375   Ветка ERawImageFormat::R16F
376     Записывает в OutFormat значение ERGBFormat::GrayF
377     Записывает в OutBitDepth значение 16
378     Выходит из ближайшего цикла или switch — break;
379   Ветка ERawImageFormat::R32F
380     Записывает в OutFormat значение ERGBFormat::GrayF
381     Записывает в OutBitDepth значение 32
382     Выходит из ближайшего цикла или switch — break;
383   Ветка default
384     Вызывает check(0)
385     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1441870"></a>

## FImageWrapperBase::GetImageViewOfSetRawForCompress

Source/Runtime/ImageWrapper/Private/ImageWrapperBase.cpp, строка 389 · function

```
bool FImageWrapperBase::GetImageViewOfSetRawForCompress(FImageView & OutImage) const
```

AST · строки 389–418

```
391 Если ( RawData.IsEmpty() )
393   Возвращает false
396 Объявляет — bool bExactMatch;
397 Объявляет — ERawImageFormat::Type RawFormat = GetClosestRawImageFormat(&bExactMatch);
401 Если ( RawFormat == ERawImageFormat::Invalid || !bExactMatch )
403   Возвращает false
408 Объявляет — EGammaSpace GammaSpace = ERawImageFormat::GetDefaultGammaSpace(RawFormat);
410 Записывает в OutImage.RawData значение (void *) &RawData[0]
411 Записывает в OutImage.SizeX значение Width
412 Записывает в OutImage.SizeY значение Height
413 Записывает в OutImage.NumSlices значение 1
414 Записывает в OutImage.Format значение RawFormat
415 Записывает в OutImage.GammaSpace значение GammaSpace
417 Возвращает true
```

<a id="sym-1441871"></a>

## IImageWrapper::GetRawImage

Source/Runtime/ImageWrapper/Private/ImageWrapperBase.cpp, строка 420 · function

```
bool IImageWrapper::GetRawImage(FImage & OutImage)
```

AST · строки 420–490

```
422 Объявляет — TArray64<uint8> OutRawData;
423 Если (!GetRaw(OutRawData))
425   Возвращает false
428 Объявляет — int64 Width = GetWidth();
429 Объявляет — int64 Height = GetHeight();
430 Объявляет — ERGBFormat RGBFormat = GetFormat();
431 Объявляет — int32 BitDepth = GetBitDepth();
433 Объявляет — bool bExactMatch;
434 Объявляет — ERawImageFormat::Type RawFormat = GetClosestRawImageFormat(&bExactMatch);
436 Если (RawFormat == ERawImageFormat::Invalid)
438   Возвращает false
443 Объявляет — EGammaSpace GammaSpace = ERawImageFormat::GetDefaultGammaSpace(RawFormat);
445 Если (bExactMatch)
449   Записывает в OutImage.RawData значение MoveTemp(OutRawData)
450   Записывает в OutImage.SizeX значение Width
451   Записывает в OutImage.SizeY значение Height
452   Записывает в OutImage.NumSlices значение 1
453   Записывает в OutImage.Format значение RawFormat
454   Записывает в OutImage.GammaSpace значение GammaSpace
456 Иначе
458   Вызывает OutImage.Init(Width, Height, RawFormat, GammaSpace)
460   Объявляет — FImageView SrcImage = OutImage;
461   Записывает в SrcImage.RawData значение OutRawData.GetData()
463   Выбор ветви — switch (RGBFormat)
465     Ветка ERGBFormat::RGBA
468       Вызывает check(BitDepth == 8)
469       Вызывает check(RawFormat == ERawImageFormat::BGRA8)
470       Вызывает FImageCore::CopyImageRGBABGRA(SrcImage, OutImage)
471       Выходит из ближайшего цикла или switch — break;
474     Ветка ERGBFormat::BGRA
477       Вызывает check(BitDepth == 16)
478       Вызывает check(RawFormat == ERawImageFormat::RGBA16)
479       Вызывает FImageCore::CopyImageRGBABGRA(SrcImage, OutImage)
480       Выходит из ближайшего цикла или switch — break;
483     Ветка default
484       Вызывает check(0)
485       Возвращает false
489 Возвращает true
```

<a id="sym-1441872"></a>

## IImageWrapper::GetRawImage

Source/Runtime/ImageWrapper/Private/ImageWrapperBase.cpp, строка 492 · function

```
bool IImageWrapper::GetRawImage(FDecompressedImageOutput & OutDecomressedImage)
```

AST · строки 492–559

```
495 Если (!GetRaw(OutDecomressedImage))
497   Возвращает false
500 Объявляет — int64 Width = GetWidth();
501 Объявляет — int64 Height = GetHeight();
502 Объявляет — ERGBFormat RGBFormat = GetFormat();
503 Объявляет — int32 BitDepth = GetBitDepth();
505 Объявляет — bool bExactMatch;
506 Объявляет — ERawImageFormat::Type RawFormat = GetClosestRawImageFormat(&bExactMatch);
508 Если (RawFormat == ERawImageFormat::Invalid)
510   Возвращает false
515 Объявляет — EGammaSpace GammaSpace = ERawImageFormat::GetDefaultGammaSpace(RawFormat);
517 Если (bExactMatch)
520   Записывает в OutDecomressedImage.MipMapImage.Format значение RawFormat
521   Записывает в OutDecomressedImage.MipMapImage.GammaSpace значение GammaSpace
523 Иначе
525   Объявляет — FMipMapImage& MipMapImage = OutDecomressedImage.MipMapImage;
527   Цикл — for (int32 MipLevelIndex = 0; MipLevelIndex < MipMapImage.GetMipCount(); ++MipLevelIndex)
529     Объявляет — FImageView SrcImage = MipMapImage.GetMipImage(MipLevelIndex);
531     Выбор ветви — switch (RGBFormat)
533       Ветка ERGBFormat::RGBA
536         Вызывает check(BitDepth == 8)
537         Вызывает check(RawFormat == ERawImageFormat::BGRA8)
538         Вызывает FImageCore::TransposeImageRGBABGRA(SrcImage)
539         Выходит из ближайшего цикла или switch — break;
542       Ветка ERGBFormat::BGRA
545         Вызывает check(BitDepth == 16)
546         Вызывает check(RawFormat == ERawImageFormat::RGBA16)
547         Вызывает FImageCore::TransposeImageRGBABGRA(SrcImage)
548         Выходит из ближайшего цикла или switch — break;
551       Ветка default
552         Вызывает check(0)
553         Возвращает false
558 Возвращает true
```

<a id="sym-1441873"></a>

## FImageWrapperBase::SupportsMetadata

Source/Runtime/ImageWrapper/Private/ImageWrapperBase.cpp, строка 561 · function

```
bool FImageWrapperBase::SupportsMetadata() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 561–564

```
563 Возвращает false
```

<a id="sym-1441874"></a>

## FImageWrapperBase::AddMetadata

Source/Runtime/ImageWrapper/Private/ImageWrapperBase.cpp, строка 566 · function

```
void FImageWrapperBase::AddMetadata(const FString &,const FString &)
```

AST · строки 566–568

```
567 Пустое тело функции.
```

<a id="sym-1441875"></a>

## FImageWrapperBase::GetMetadata

Source/Runtime/ImageWrapper/Private/ImageWrapperBase.cpp, строка 570 · function

```
void FImageWrapperBase::GetMetadata(TStringMap & OutMetadata) const
```

Передаёт управление OutMetadata.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 570–573

```
572 Вызывает OutMetadata.Reset()
```

<a id="sym-1441876"></a>

## FImageWrapperBase::FImageWrapperBase

Source/Runtime/ImageWrapper/Private/ImageWrapperBase.h, строка 21 · prototype

```
FImageWrapperBase::FImageWrapperBase()
```

[Разбор связанной реализации](symbols-1442.md#sym-1441858)

Комментарий исходника

```
Default Constructor.
```

<a id="sym-1441877"></a>

## FImageWrapperBase::GetRawData

Source/Runtime/ImageWrapper/Private/ImageWrapperBase.h, строка 30 · function

```
const TArray64<uint8> & FImageWrapperBase::GetRawData() const
```

Границы Ctags · строки 30–33

```
32 Возвращает RawData
```

<a id="sym-1441878"></a>

## FImageWrapperBase::MoveRawData

Source/Runtime/ImageWrapper/Private/ImageWrapperBase.h, строка 40 · function

```
void FImageWrapperBase::MoveRawData(TArray64<uint8> & OutRawData)
```

AST · строки 40–43

```
42 Записывает в OutRawData значение MoveTemp(RawData)
```

<a id="sym-1441879"></a>

## FImageWrapperBase::Compress

Source/Runtime/ImageWrapper/Private/ImageWrapperBase.h, строка 54 · prototype

```
void FImageWrapperBase::Compress(int32 Quality)
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1441880"></a>

## FImageWrapperBase::Reset

Source/Runtime/ImageWrapper/Private/ImageWrapperBase.h, строка 59 · prototype

```
void FImageWrapperBase::Reset()
```

[Разбор связанной реализации](symbols-1442.md#sym-1441859)

Комментарий исходника

```
Resets the local variables.
```

<a id="sym-1441881"></a>

## FImageWrapperBase::SetError

Source/Runtime/ImageWrapper/Private/ImageWrapperBase.h, строка 66 · prototype

```
void FImageWrapperBase::SetError(const TCHAR * ErrorMessage)
```

[Разбор связанной реализации](symbols-1442.md#sym-1441860)

Комментарий исходника

```
Sets last error message.

@param ErrorMessage The error message to set.
```

<a id="sym-1441882"></a>

## FImageWrapperBase::GetLastError

Source/Runtime/ImageWrapper/Private/ImageWrapperBase.h, строка 71 · function

```
const FString & FImageWrapperBase::GetLastError() const
```

Границы Ctags · строки 71–74

```
73 Возвращает LastError
```

<a id="sym-1441883"></a>

## FImageWrapperBase::Uncompress

Source/Runtime/ImageWrapper/Private/ImageWrapperBase.h, строка 84 · prototype

```
void FImageWrapperBase::Uncompress(const ERGBFormat InFormat,int32 InBitDepth)
```

Явное объявление · строки 84–84

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1441884"></a>

## FImageWrapperBase::Uncompress

Source/Runtime/ImageWrapper/Private/ImageWrapperBase.h, строка 96 · prototype

```
void FImageWrapperBase::Uncompress(const ERGBFormat InFormat,int32 InBitDepth,FDecompressedImageOutput & OutDecompressedImage)
```

[Разбор связанной реализации](symbols-1442.md#sym-1441861)

Комментарий исходника

```
Function to uncompress our data and retrive meta info along with it.

@param InFormat				How we want to manipulate the RGB data
@param InBitDepth			The bit depth per-channel of the image.
@param OutDecompressedImage	Holds decompressed image, its mip-maps if available along with meta 
							data that can be retrived during the decompression of the image.

returns void. call SetError() in your implementation if you fail.
```

<a id="sym-1441885"></a>

## FImageWrapperBase::GetCompressed

Source/Runtime/ImageWrapper/Private/ImageWrapperBase.h, строка 102 · prototype

```
TArray64<uint8> FImageWrapperBase::GetCompressed(int32 Quality=0)
```

[Разбор связанной реализации](symbols-1442.md#sym-1441862)

<a id="sym-1441886"></a>

## FImageWrapperBase::GetBitDepth

Source/Runtime/ImageWrapper/Private/ImageWrapperBase.h, строка 104 · function

```
int32 FImageWrapperBase::GetBitDepth() const
```

AST · строки 104–107

```
106 Возвращает BitDepth
```

<a id="sym-1441887"></a>

## FImageWrapperBase::GetFormat

Source/Runtime/ImageWrapper/Private/ImageWrapperBase.h, строка 109 · function

```
ERGBFormat FImageWrapperBase::GetFormat() const
```

AST · строки 109–112

```
111 Возвращает Format
```

<a id="sym-1441888"></a>

## FImageWrapperBase::GetHeight

Source/Runtime/ImageWrapper/Private/ImageWrapperBase.h, строка 114 · function

```
int64 FImageWrapperBase::GetHeight() const
```

AST · строки 114–117

```
116 Возвращает Height
```

<a id="sym-1441889"></a>

## FImageWrapperBase::GetRaw

Source/Runtime/ImageWrapper/Private/ImageWrapperBase.h, строка 119 · prototype

```
bool FImageWrapperBase::GetRaw(const ERGBFormat InFormat,int32 InBitDepth,TArray64<uint8> & OutRawData)
```

[Разбор связанной реализации](symbols-1442.md#sym-1441863)

<a id="sym-1441890"></a>

## FImageWrapperBase::GetRaw

Source/Runtime/ImageWrapper/Private/ImageWrapperBase.h, строка 122 · prototype

```
bool FImageWrapperBase::GetRaw(const ERGBFormat InFormat,int32 InBitDepth,FDecompressedImageOutput & OutDecompressedImage)
```

[Разбор связанной реализации](symbols-1442.md#sym-1441864)

Комментарий исходника

```
Use this version when you expect more information such as mipmaps, etc.
```

<a id="sym-1441891"></a>

## FImageWrapperBase::GetWidth

Source/Runtime/ImageWrapper/Private/ImageWrapperBase.h, строка 124 · function

```
int64 FImageWrapperBase::GetWidth() const
```

AST · строки 124–127

```
126 Возвращает Width
```

<a id="sym-1441892"></a>

## FImageWrapperBase::SetCompressed

Source/Runtime/ImageWrapper/Private/ImageWrapperBase.h, строка 129 · prototype

```
bool FImageWrapperBase::SetCompressed(const void * InCompressedData,int64 InCompressedSize)
```

[Разбор связанной реализации](symbols-1442.md#sym-1441865)

<a id="sym-1441893"></a>

## FImageWrapperBase::SetRaw

Source/Runtime/ImageWrapper/Private/ImageWrapperBase.h, строка 130 · prototype

```
bool FImageWrapperBase::SetRaw(const void * InRawData,int64 InRawSize,const int32 InWidth,const int32 InHeight,const ERGBFormat InFormat,const int32 InBitDepth,const int32 InBytesPerRow=0)
```

[Разбор связанной реализации](symbols-1442.md#sym-1441866)

<a id="sym-1441894"></a>

## FImageWrapperBase::SupportsMetadata

Source/Runtime/ImageWrapper/Private/ImageWrapperBase.h, строка 137 · prototype

```
bool FImageWrapperBase::SupportsMetadata() const
```

[Разбор связанной реализации](symbols-1442.md#sym-1441873)

Комментарий исходника

```
Does this image type support embedded metadata in its header?

PNG is an example of an image type which supports adding user-defined metadata to its header.
```

<a id="sym-1441895"></a>

## FImageWrapperBase::AddMetadata

Source/Runtime/ImageWrapper/Private/ImageWrapperBase.h, строка 145 · prototype

```
void FImageWrapperBase::AddMetadata(const FString & InKey,const FString & InValue)
```

[Разбор связанной реализации](symbols-1442.md#sym-1441874)

Комментарий исходника

```
Adds a key and value to this image's metadata.  Will be saved in the image's header and restored when the image is loaded.

@param InKey Metadata consists of key value pairs.
@param InValue Metadata consists of key value pairs.
```

<a id="sym-1441896"></a>

## FImageWrapperBase::GetMetadata

Source/Runtime/ImageWrapper/Private/ImageWrapperBase.h, строка 152 · prototype

```
void FImageWrapperBase::GetMetadata(TStringMap & OutMetadata) const
```

[Разбор связанной реализации](symbols-1442.md#sym-1441875)

Комментарий исходника

```
Copies this image's metadata to the caller's map.

@param OutMetadata A copy of this image's metadata.
```

<a id="sym-1441897"></a>

## FImageWrapperBase::GetBytesPerPel

Source/Runtime/ImageWrapper/Private/ImageWrapperBase.h, строка 156 · function

```
int64 FImageWrapperBase::GetBytesPerPel() const
```

Возвращает результат GetRGBFormatBytesPerPel с аргументами Format,BitDepth. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 156–156

```
156 Возвращает GetRGBFormatBytesPerPel(Format,BitDepth)
```

<a id="sym-1441898"></a>

## FImageWrapperBase::GetBytesPerRow

Source/Runtime/ImageWrapper/Private/ImageWrapperBase.h, строка 157 · function

```
int64 FImageWrapperBase::GetBytesPerRow() const
```

AST · строки 157–157

```
157 Возвращает Width * GetBytesPerPel()
```

<a id="sym-1441899"></a>

## FImageWrapperBase::GetImageViewOfSetRawForCompress

Source/Runtime/ImageWrapper/Private/ImageWrapperBase.h, строка 162 · prototype

```
bool FImageWrapperBase::GetImageViewOfSetRawForCompress(FImageView & OutImage) const
```

[Разбор связанной реализации](symbols-1442.md#sym-1441870)

Комментарий исходника

```
For writers: after SetRaw(), call this to get an ImageView of the raw data that was set
can return false if the SetRaw does not map to an image format
pixels point at the RawData array
```

<a id="sym-1441900"></a>

## ImageWrapperHelper::GetFormatExtension

Source/Runtime/ImageWrapper/Private/ImageWrapperHelper.cpp, строка 6 · function

```
FStringView ImageWrapperHelper::GetFormatExtension(EImageFormat InImageFormat,bool bIncludeDot)
```

AST · строки 6–51

```
8 Объявляет — const TCHAR* StringExtension = nullptr;
9 Выбор ветви — switch (InImageFormat)
11   Ветка EImageFormat::Invalid
12     Возвращает FStringView(TEXT(""))
13   Ветка EImageFormat::PNG
14     Записывает в StringExtension значение TEXT(".png")
15     Выходит из ближайшего цикла или switch — break;
16   Ветка EImageFormat::JPEG
17   Ветка EImageFormat::GrayscaleJPEG
18     Записывает в StringExtension значение TEXT(".jpg")
19     Выходит из ближайшего цикла или switch — break;
20   Ветка EImageFormat::UEJPEG
21   Ветка EImageFormat::GrayscaleUEJPEG
22     Записывает в StringExtension значение TEXT(".uej")
23     Выходит из ближайшего цикла или switch — break;
24   Ветка EImageFormat::BMP
25     Записывает в StringExtension значение TEXT(".bmp")
26     Выходит из ближайшего цикла или switch — break;
27   Ветка EImageFormat::ICO
28     Записывает в StringExtension значение TEXT(".ico")
29     Выходит из ближайшего цикла или switch — break;
30   Ветка EImageFormat::EXR
31     Записывает в StringExtension значение TEXT(".exr")
32     Выходит из ближайшего цикла или switch — break;
33   Ветка EImageFormat::ICNS
34     Записывает в StringExtension значение TEXT(".icns")
35     Выходит из ближайшего цикла или switch — break;
36   Ветка EImageFormat::TGA
37     Записывает в StringExtension значение TEXT(".tga")
38     Выходит из ближайшего цикла или switch — break;
39   Ветка EImageFormat::HDR
40     Записывает в StringExtension значение TEXT(".hdr")
41     Выходит из ближайшего цикла или switch — break;
42   Ветка default
44     Возвращает FStringView(TEXT(""))
46 Если (!bIncludeDot)
48   Операция — ++StringExtension
50 Возвращает StringExtension
```

<a id="sym-1441901"></a>

## ImageWrapperHelper::GetImageFormat

Source/Runtime/ImageWrapper/Private/ImageWrapperHelper.cpp, строка 53 · function

```
EImageFormat ImageWrapperHelper::GetImageFormat(FStringView StringExtention)
```

AST · строки 53–109

```
57 Объявляет — int32 Length = StringExtention.Len();
58 Если (Length == 0)
60   Возвращает EImageFormat::Invalid
63 Если (StringExtention.GetData()[0] == TEXT('.'))
65   Записывает в StringExtention значение StringExtention.SubStr(1, Length)
68 Если (StringExtention.Equals(TEXT("png"), ESearchCase::IgnoreCase))
70   Возвращает EImageFormat::PNG
72 Если (StringExtention.Equals(TEXT("jpeg"), ESearchCase::IgnoreCase))
74   Возвращает EImageFormat::JPEG
76 Если (StringExtention.Equals(TEXT("jpg"), ESearchCase::IgnoreCase))
78   Возвращает EImageFormat::JPEG
80 Если (StringExtention.Equals(TEXT("uej"), ESearchCase::IgnoreCase))
82   Возвращает EImageFormat::UEJPEG
84 Если (StringExtention.Equals(TEXT("bmp"), ESearchCase::IgnoreCase))
86   Возвращает EImageFormat::BMP
88 Если (StringExtention.Equals(TEXT("ico"), ESearchCase::IgnoreCase))
90   Возвращает EImageFormat::ICO
92 Если (StringExtention.Equals(TEXT("exr"), ESearchCase::IgnoreCase))
94   Возвращает EImageFormat::EXR
96 Если (StringExtention.Equals(TEXT("icns"), ESearchCase::IgnoreCase))
98   Возвращает EImageFormat::ICNS
100 Если (StringExtention.Equals(TEXT("tga"), ESearchCase::IgnoreCase))
102   Возвращает EImageFormat::TGA
104 Если (StringExtention.Equals(TEXT("hdr"), ESearchCase::IgnoreCase))
106   Возвращает EImageFormat::HDR
108 Возвращает EImageFormat::Invalid
```

<a id="sym-1441902"></a>

## ImageWrapperHelper::GetImageFilesFilterString

Source/Runtime/ImageWrapper/Private/ImageWrapperHelper.cpp, строка 111 · function

```
const FStringView ImageWrapperHelper::GetImageFilesFilterString(bool bIncludeAllFiles)
```

AST · строки 111–116

```
113 Возвращает (bIncludeAllFiles) ? TEXT("Image files (*.jpg; *.png; *.bmp; *.ico; *.exr; *.icns; *.jpeg; *.tga; *.hdr; *.ooj)|*.jpg; *.png; *.bmp; *.ico; *.exr; *.icns; *.jpeg; *.tga; *.hdr; *.ooj|All files (*.*)|*.*") : TEXT("Image files (*.jpg; *.png; *.bmp; *.ico; *.exr; *.icns; *.jpeg; *.tga; *.hdr; *.ooj)|*.jpg; *.png; *.bmp; *.ico; *.exr; *.icns; *.jpeg; *.tga; *.hdr; *.ooj")
```

<a id="sym-1441903"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/ImageWrapper/Private/ImageWrapperModule.cpp, строка 25 · prototype

```
DEFINE_LOG_CATEGORY(LogImageWrapper)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1441904"></a>

## __anonc77554300111::StartsWith

Source/Runtime/ImageWrapper/Private/ImageWrapperModule.cpp, строка 49 · function

```
bool __anonc77554300111::StartsWith(const uint8 * Content,int64 ContentSize,const uint8 (& Magic)[MagicCount])
```

AST · строки 49–65

```
51 Если (ContentSize < MagicCount)
53   Возвращает false
56 Цикл — for (int32 I = 0; I < MagicCount; ++I)
58   Если (Content[I] != Magic[I])
60     Возвращает false
64 Возвращает true
```

<a id="sym-1441905"></a>

## FImageWrapperModule::CreateImageWrapper

Source/Runtime/ImageWrapper/Private/ImageWrapperModule.cpp, строка 79 · function

```
TSharedPtr<IImageWrapper> FImageWrapperModule::CreateImageWrapper(const EImageFormat InFormat,const TCHAR * InOptionalDebugImageName=nullptr)
```

AST · строки 79–158

```
81 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ImageWrapper.Create)
83 Объявляет — TSharedPtr<IImageWrapper> ImageWrapper;
86 Выбор ветви — switch(InFormat)
88   Ветка препроцессора — #if WITH_UNREALPNG
89     Ветка EImageFormat::PNG
90       Записывает в ImageWrapper значение MakeShared<FPngImageWrapper>()
91       Выходит из ближайшего цикла или switch — break;
94   Ветка препроцессора — #if WITH_UNREALJPEG
95     Ветка EImageFormat::JPEG
96       Записывает в ImageWrapper значение MakeShared<FJpegImageWrapper>()
97       Выходит из ближайшего цикла или switch — break;
99     Ветка EImageFormat::GrayscaleJPEG
100       Записывает в ImageWrapper значение MakeShared<FJpegImageWrapper>(1)
101       Выходит из ближайшего цикла или switch — break;
104   Ветка препроцессора — #if WITH_UEJPEG
105     Ветка EImageFormat::UEJPEG
106       Записывает в ImageWrapper значение MakeShared<FUEJpegImageWrapper>()
107       Выходит из ближайшего цикла или switch — break;
109     Ветка EImageFormat::GrayscaleUEJPEG
110       Записывает в ImageWrapper значение MakeShared<FUEJpegImageWrapper>(1)
111       Выходит из ближайшего цикла или switch — break;
114   Ветка EImageFormat::BMP
115     Записывает в ImageWrapper значение MakeShared<FBmpImageWrapper>()
116     Выходит из ближайшего цикла или switch — break;
118   Ветка EImageFormat::ICO
119     Записывает в ImageWrapper значение MakeShared<FIcoImageWrapper>()
120     Выходит из ближайшего цикла или switch — break;
122   Ветка препроцессора — #if WITH_UNREALEXR || WITH_UNREALEXR_MINIMAL
123     Ветка EImageFormat::EXR
124       Записывает в ImageWrapper значение MakeShared<FExrImageWrapper>()
125       Выходит из ближайшего цикла или switch — break;
127   Ветка EImageFormat::ICNS
128     Записывает в ImageWrapper значение MakeShared<FIcnsImageWrapper>()
129     Выходит из ближайшего цикла или switch — break;
131   Ветка EImageFormat::TGA
132     Записывает в ImageWrapper значение MakeShared<FTgaImageWrapper>()
133     Выходит из ближайшего цикла или switch — break;
134   Ветка EImageFormat::HDR
135     Записывает в ImageWrapper значение MakeShared<FHdrImageWrapper>()
136     Выходит из ближайшего цикла или switch — break;
138   Ветка препроцессора — #if WITH_LIBTIFF
139     Ветка EImageFormat::TIFF
140       Записывает в ImageWrapper значение MakeShared<UE::ImageWrapper::Private::FTiffImageWrapper>()
141       Выходит из ближайшего цикла или switch — break;
144   Ветка EImageFormat::DDS
145     Записывает в ImageWrapper значение MakeShared<FDdsImageWrapper>()
146     Выходит из ближайшего цикла или switch — break;
148   Ветка default
149     Выходит из ближайшего цикла или switch — break;
152 Если (InOptionalDebugImageName != nullptr)
154   Вызывает ImageWrapper->SetDebugImageName(InOptionalDebugImageName)
157 Возвращает ImageWrapper
```

<a id="sym-1441906"></a>

## FImageWrapperModule::DetectImageFormat

Source/Runtime/ImageWrapper/Private/ImageWrapperModule.cpp, строка 160 · function

```
EImageFormat FImageWrapperModule::DetectImageFormat(const void * CompressedData,int64 CompressedSize)
```

AST · строки 160–217

```
162 Объявляет — EImageFormat Format = EImageFormat::Invalid;
163 Если (StartsWith((uint8*) CompressedData, CompressedSize, IMAGE_MAGIC_PNG))
165   Записывает в Format значение EImageFormat::PNG
167 Иначе
167   Если (StartsWith((uint8*) CompressedData, CompressedSize, IMAGE_MAGIC_JPEG))
169     Записывает в Format значение EImageFormat::JPEG
171   Иначе
171     Если (StartsWith((uint8*)CompressedData, CompressedSize, IMAGE_MAGIC_UEJPEG))
173       Записывает в Format значение EImageFormat::UEJPEG
175     Иначе
175       Если (StartsWith((uint8*) CompressedData, CompressedSize, IMAGE_MAGIC_BMP))
177         Записывает в Format значение EImageFormat::BMP
179       Иначе
179         Если (StartsWith((uint8*) CompressedData, CompressedSize, IMAGE_MAGIC_ICO))
181           Записывает в Format значение EImageFormat::ICO
183         Иначе
183           Если (StartsWith((uint8*) CompressedData, CompressedSize, IMAGE_MAGIC_EXR))
185             Записывает в Format значение EImageFormat::EXR
187           Иначе
187             Если (StartsWith((uint8*) CompressedData, CompressedSize, IMAGE_MAGIC_ICNS))
189               Записывает в Format значение EImageFormat::ICNS
191             Иначе
191               Если (StartsWith((uint8*)CompressedData, CompressedSize, IMAGE_MAGIC_HDR) || StartsWith((uint8*)CompressedData, CompressedSize, IMAGE_MAGIC_HDR2))
194                 Записывает в Format значение EImageFormat::HDR
196               Иначе
196                 Если (StartsWith((uint8*)CompressedData, CompressedSize, IMAGE_MAGIC_TIFF_LITTLE_ENDIAN))
198                   Записывает в Format значение EImageFormat::TIFF
200                 Иначе
200                   Если (StartsWith((uint8*)CompressedData, CompressedSize, IMAGE_MAGIC_TIFF_BIG_ENDIAN))
202                     Записывает в Format значение EImageFormat::TIFF
204                   Иначе
204                     Если ( UE::DDS::FDDSFile::IsADDS((const uint8 *)CompressedData, CompressedSize) )
206                       Записывает в Format значение EImageFormat::DDS
208                     Иначе
208                       Если ( FTgaImageWrapper::IsTGAHeader(CompressedData, CompressedSize) )
213                         Записывает в Format значение EImageFormat::TGA
216 Возвращает Format
```

<a id="sym-1441907"></a>

## FImageWrapperModule::GetExtension

Source/Runtime/ImageWrapper/Private/ImageWrapperModule.cpp, строка 219 · function

```
const TCHAR * FImageWrapperModule::GetExtension(EImageFormat Format)
```

AST · строки 219–241

```
221 Выбор ветви — switch(Format)
223   Ветка EImageFormat::PNG
223     Возвращает TEXT("png")
224   Ветка EImageFormat::JPEG
224     Возвращает TEXT("jpg")
225   Ветка EImageFormat::GrayscaleJPEG
225     Возвращает TEXT("jpg")
226   Ветка EImageFormat::UEJPEG
226     Возвращает TEXT("uej")
227   Ветка EImageFormat::GrayscaleUEJPEG
227     Возвращает TEXT("uej")
228   Ветка EImageFormat::BMP
228     Возвращает TEXT("bmp")
229   Ветка EImageFormat::ICO
229     Возвращает TEXT("ico")
230   Ветка EImageFormat::EXR
230     Возвращает TEXT("exr")
231   Ветка EImageFormat::ICNS
231     Возвращает TEXT("icns")
232   Ветка EImageFormat::TGA
232     Возвращает TEXT("tga")
233   Ветка EImageFormat::HDR
233     Возвращает TEXT("hdr")
234   Ветка EImageFormat::TIFF
234     Возвращает TEXT("tiff")
235   Ветка EImageFormat::DDS
235     Возвращает TEXT("dds")
236   Ветка EImageFormat::Invalid
237   Ветка default
238     Вызывает check(0)
239     Возвращает nullptr
```

<a id="sym-1441908"></a>

## FImageWrapperModule::GetImageFormatFromExtension

Source/Runtime/ImageWrapper/Private/ImageWrapperModule.cpp, строка 243 · function

```
EImageFormat FImageWrapperModule::GetImageFormatFromExtension(const TCHAR * Name)
```

AST · строки 243–301

```
245 Объявляет — const TCHAR * Dot = FCString::Strrchr(Name,TEXT('.'));
246 Если ( Dot )
248   Записывает в Name значение Dot+1
250 Если ( FCString::Stricmp(Name,TEXT("png")) == 0 )
252   Возвращает EImageFormat::PNG
254 Иначе
254   Если ( FCString::Stricmp(Name,TEXT("jpg")) == 0 || FCString::Stricmp(Name,TEXT("jpeg")) == 0 )
257     Возвращает EImageFormat::JPEG
259   Иначе
259     Если (FCString::Stricmp(Name, TEXT("uej")) == 0)
261       Возвращает EImageFormat::UEJPEG
263     Иначе
263       Если ( FCString::Stricmp(Name,TEXT("bmp")) == 0 )
265         Возвращает EImageFormat::BMP
267       Иначе
267         Если ( FCString::Stricmp(Name,TEXT("ico")) == 0 )
269           Возвращает EImageFormat::ICO
271         Иначе
271           Если ( FCString::Stricmp(Name,TEXT("exr")) == 0 )
273             Возвращает EImageFormat::EXR
275           Иначе
275             Если ( FCString::Stricmp(Name,TEXT("icns")) == 0 )
277               Возвращает EImageFormat::ICNS
279             Иначе
279               Если ( FCString::Stricmp(Name,TEXT("tga")) == 0 )
281                 Возвращает EImageFormat::TGA
283               Иначе
283                 Если ( FCString::Stricmp(Name,TEXT("hdr")) == 0 )
285                   Возвращает EImageFormat::HDR
287                 Иначе
287                   Если ( FCString::Stricmp(Name,TEXT("tiff")) == 0 || FCString::Stricmp(Name,TEXT("tif")) == 0 || FCString::Stricmp(Name, TEXT("tx")) == 0)
291                     Возвращает EImageFormat::TIFF
293                   Иначе
293                     Если ( FCString::Stricmp(Name,TEXT("dds")) == 0 )
295                       Возвращает EImageFormat::DDS
297                     Иначе
299                       Возвращает EImageFormat::Invalid
```

<a id="sym-1441909"></a>

## FImageWrapperModule::ConvertRGBFormat

Source/Runtime/ImageWrapper/Private/ImageWrapperModule.cpp, строка 303 · function

```
ERawImageFormat::Type FImageWrapperModule::ConvertRGBFormat(ERGBFormat RGBFormat,int BitDepth,bool * bIsExactMatch)
```

Возвращает результат IImageWrapper::ConvertRGBFormat с аргументами RGBFormat,BitDepth,bIsExactMatch. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 303–306

```
305 Возвращает IImageWrapper::ConvertRGBFormat(RGBFormat,BitDepth,bIsExactMatch)
```

<a id="sym-1441910"></a>

## FImageWrapperModule::ConvertRawImageFormat

Source/Runtime/ImageWrapper/Private/ImageWrapperModule.cpp, строка 308 · function

```
void FImageWrapperModule::ConvertRawImageFormat(ERawImageFormat::Type RawFormat,ERGBFormat & OutFormat,int & OutBitDepth)
```

Передаёт управление IImageWrapper::ConvertRawImageFormat с аргументами RawFormat,OutFormat,OutBitDepth. Сам вызов записан как отдельная инструкция.

AST · строки 308–311

```
310 Вызывает IImageWrapper::ConvertRawImageFormat(RawFormat,OutFormat,OutBitDepth)
```

<a id="sym-1441911"></a>

## FImageWrapperModule::GetDefaultOutputFormat

Source/Runtime/ImageWrapper/Private/ImageWrapperModule.cpp, строка 313 · function

```
EImageFormat FImageWrapperModule::GetDefaultOutputFormat(ERawImageFormat::Type RawFormat)
```

AST · строки 313–336

```
315 Выбор ветви — switch(RawFormat)
317   Ветка ERawImageFormat::G8
318   Ветка ERawImageFormat::BGRA8
319   Ветка ERawImageFormat::RGBA16
320   Ветка ERawImageFormat::G16
321     Возвращает EImageFormat::PNG
323   Ветка ERawImageFormat::BGRE8
324     Возвращает EImageFormat::HDR
326   Ветка ERawImageFormat::RGBA16F
327   Ветка ERawImageFormat::RGBA32F
328   Ветка ERawImageFormat::R16F
329   Ветка ERawImageFormat::R32F
330     Возвращает EImageFormat::EXR
332   Ветка default
333     Вызывает check(0)
334     Возвращает EImageFormat::Invalid
```

<a id="sym-1441912"></a>

## FImageWrapperModule::StressDecompressImage

Source/Runtime/ImageWrapper/Private/ImageWrapperModule.cpp, строка 341 · function

```
void FImageWrapperModule::StressDecompressImage(TSharedPtr<IImageWrapper> ImageWrapper,const void * InCompressedData,int64 InCompressedSize)
```

AST · строки 341–383

```
343 Объявляет — FImage OutImage;
346 Объявляет — int64 AllocSize = (InCompressedSize + 0xFFFF) & (~0xFFFFULL);
347 Объявляет — uint8 * Scratch = (uint8 *) FMemory::Malloc(AllocSize,65536);
348 Объявляет — uint8 * End = Scratch + AllocSize;
352 Цикл — for(int64 TruncatedSize = InCompressedSize-1, Step=1; TruncatedSize>0; TruncatedSize -= Step, Step += Step+1)
355   Объявляет — uint8 * TruncatedData = End - TruncatedSize;
356   Вызывает memcpy(TruncatedData,InCompressedData,TruncatedSize)
358   Если ( ImageWrapper->SetCompressed(TruncatedData,TruncatedSize) )
360     Вызывает ImageWrapper->GetRawImage(OutImage)
364 Вызывает memcpy(Scratch,InCompressedData,InCompressedSize)
367 Цикл — for(int Bit=1; Bit < 256; Bit *= 2)
369   Цикл — for(int64 Pos=0, Step=1;Pos < InCompressedSize;Pos+= Step, Step += Step+1)
371     Обновляет Scratch[Pos] операцией ^= с Bit
373     Если ( ImageWrapper->SetCompressed(Scratch,InCompressedSize) )
375       Вызывает ImageWrapper->GetRawImage(OutImage)
378     Обновляет Scratch[Pos] операцией ^= с Bit
382 Вызывает FMemory::Free(Scratch)
```

<a id="sym-1441913"></a>

## FImageWrapperModule::DecompressImage

Source/Runtime/ImageWrapper/Private/ImageWrapperModule.cpp, строка 385 · function

```
bool FImageWrapperModule::DecompressImage(const void * InCompressedData,int64 InCompressedSize,FImage & OutImage)
```

AST · строки 385–419

```
387 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ImageWrapper.Decompress)
389 Записывает в OutImage значение FImage()
391 Объявляет — EImageFormat ImageFormat = DetectImageFormat(InCompressedData,InCompressedSize);
392 Если ( ImageFormat == EImageFormat::Invalid )
394   Возвращает false
397 Объявляет — TSharedPtr<IImageWrapper> ImageWrapper = CreateImageWrapper(ImageFormat);
398 Если ( ! ImageWrapper.IsValid() )
400   Возвращает false
403 Ветка препроцессора — #if 0
405   Вызывает StressDecompressImage(ImageWrapper,InCompressedData,InCompressedSize)
408 Если ( ! ImageWrapper->SetCompressed(InCompressedData,InCompressedSize) )
410   Возвращает false
413 Если ( ! ImageWrapper->GetRawImage(OutImage) )
415   Возвращает false
418 Возвращает true
```

<a id="sym-1441914"></a>

## FImageWrapperModule::DecompressImage

Source/Runtime/ImageWrapper/Private/ImageWrapperModule.cpp, строка 421 · function

```
bool FImageWrapperModule::DecompressImage(const void * InCompressedData,int64 InCompressedSize,FDecompressedImageOutput & OutDecompressedImage)
```

AST · строки 421–450

```
423 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ImageWrapper.Decompress)
425 Записывает в OutDecompressedImage значение FDecompressedImageOutput()
427 Объявляет — EImageFormat ImageFormat = DetectImageFormat(InCompressedData, InCompressedSize);
428 Если (ImageFormat == EImageFormat::Invalid)
430   Возвращает false
433 Объявляет — TSharedPtr<IImageWrapper> ImageWrapper = CreateImageWrapper(ImageFormat);
434 Если (!ImageWrapper.IsValid())
436   Возвращает false
439 Если (!ImageWrapper->SetCompressed(InCompressedData, InCompressedSize))
441   Возвращает false
444 Если (!ImageWrapper->GetRawImage(OutDecompressedImage))
446   Возвращает false
449 Возвращает true
```

<a id="sym-1441915"></a>

## FImageWrapperModule::CompressImage

Source/Runtime/ImageWrapper/Private/ImageWrapperModule.cpp, строка 452 · function

```
bool FImageWrapperModule::CompressImage(TArray64<uint8> & OutData,EImageFormat ToFormat,const FImageView & InImage,int32 Quality)
```

AST · строки 452–521

```
454 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ImageWrapper.Compress)
456 Вызывает OutData.Empty()
458 Объявляет — TSharedPtr<IImageWrapper> ImageWrapper = CreateImageWrapper(ToFormat);
459 Если ( ! ImageWrapper.IsValid() )
461   Возвращает false
464 Объявляет — ERGBFormat RGBFormat;
465 Объявляет — int BitDepth;
466 Вызывает ConvertRawImageFormat(InImage.Format,RGBFormat,BitDepth)
469 Вызывает check(InImage.NumSlices == 1 )
471 Объявляет — FImageView WriteImage = InImage;
472 Объявляет — FImage TempImage;
474 Если ( ! ImageWrapper->CanSetRawFormat(RGBFormat,BitDepth) )
479   Объявляет — ERawImageFormat::Type NewFormat = ImageWrapper->GetSupportedRawFormat(InImage.Format);
480   Вызывает check( NewFormat != InImage.Format )
485   Вызывает TempImage.Init(InImage.SizeX,InImage.SizeY,NewFormat,ERawImageFormat::GetDefaultGammaSpace(NewFormat))
486   Записывает в WriteImage значение TempImage
488   Вызывает FImageCore::CopyImage(InImage,WriteImage)
491   Вызывает ConvertRawImageFormat(NewFormat,RGBFormat,BitDepth)
492   Вызывает check( ImageWrapper->CanSetRawFormat(RGBFormat,BitDepth) )
494 Иначе
494   Если ( InImage.GetGammaSpace() != ERawImageFormat::GetDefaultGammaSpace(InImage.Format) )
508 Если ( ! ImageWrapper->SetRaw(WriteImage.RawData,WriteImage.GetImageSizeBytes(),WriteImage.SizeX,WriteImage.SizeY,RGBFormat,BitDepth) )
510   Возвращает false
513 Записывает в OutData значение ImageWrapper->GetCompressed(Quality)
515 Если ( OutData.IsEmpty() )
517   Возвращает false
520 Возвращает true
```

<a id="sym-1441916"></a>

## FImageWrapperModule::StartupModule

Source/Runtime/ImageWrapper/Private/ImageWrapperModule.cpp, строка 528 · function

```
void FImageWrapperModule::StartupModule()
```

AST · строки 528–528

```
528 Пустое тело функции.
```

<a id="sym-1441917"></a>

## FImageWrapperModule::ShutdownModule

Source/Runtime/ImageWrapper/Private/ImageWrapperModule.cpp, строка 529 · function

```
void FImageWrapperModule::ShutdownModule()
```

AST · строки 529–529

```
529 Пустое тело функции.
```

<a id="sym-1441918"></a>

## IMPLEMENT_MODULE

Source/Runtime/ImageWrapper/Private/ImageWrapperModule.cpp, строка 533 · prototype

```
IMPLEMENT_MODULE(FImageWrapperModule,ImageWrapper)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1441919"></a>

## png_write_sig2

Source/Runtime/ImageWrapper/Private/ImageWrapperModule.cpp, строка 537 · function

```
DLLEXPORT void png_write_sig2()
```

AST · строки 537–537

```
537 Пустое тело функции.
```

<a id="sym-1441920"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/ImageWrapper/Private/ImageWrapperPrivate.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogImageWrapper,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1441921"></a>

## TgaImageSupportImpl::GetImageData

Source/Runtime/ImageWrapper/Private/TgaImageSupport.cpp, строка 9 · function

```
const uint8 * TgaImageSupportImpl::GetImageData(const FTGAFileHeader * TGA,const int64 TGABufferLength)
```

AST · строки 9–25

```
11 Если ( TGABufferLength < sizeof(FTGAFileHeader) )
12   Возвращает nullptr
14 Объявляет — int64 ColorMapEntryBytes = (TGA->ColorMapEntrySize + 7) / 8;
15 Объявляет — int64 ColorMapBytes = ColorMapEntryBytes * TGA->ColorMapLength;
17 Объявляет — int64 OffsetToImageData = sizeof(FTGAFileHeader) + TGA->IdFieldLength + ColorMapBytes;
19 Если ( TGABufferLength < OffsetToImageData )
20   Возвращает nullptr
22 Объявляет — const uint8* ImageData = (const uint8*)TGA + OffsetToImageData;
24 Возвращает ImageData
```

<a id="sym-1441922"></a>

## TgaImageSupportImpl::ConvertA1R5G5B5ToBGRA8

Source/Runtime/ImageWrapper/Private/TgaImageSupport.cpp, строка 27 · function

```
uint32 TgaImageSupportImpl::ConvertA1R5G5B5ToBGRA8(uint32 FilePixel)
```

AST · строки 27–36

```
30 Объявляет — uint32 TexturePixel;
31 Записывает в TexturePixel значение ((FilePixel & 0x001F) * 33) >> 2
32 Обновляет TexturePixel операцией += с ((FilePixel & 0x03E0) * (33 << 1)) & 0x0000FF00
33 Обновляет TexturePixel операцией += с ((FilePixel & 0x7C00) * (33 << 4)) & 0x00FF0000
34 Обновляет TexturePixel операцией += с (FilePixel & 0x8000) * (255<<9)
35 Возвращает TexturePixel
```

<a id="sym-1441923"></a>

## TgaImageSupportImpl::ConvertA1R5G5B5ToBGRA8

Source/Runtime/ImageWrapper/Private/TgaImageSupport.cpp, строка 38 · function

```
uint32 TgaImageSupportImpl::ConvertA1R5G5B5ToBGRA8(const uint8 * Bytes)
```

AST · строки 38–42

```
40 Объявляет — uint32 FilePixel = Bytes[0] + (Bytes[1]<<8);
41 Возвращает ConvertA1R5G5B5ToBGRA8(FilePixel)
```

<a id="sym-1441924"></a>

## TgaImageSupportImpl::ConvertBGRToBGRA8

Source/Runtime/ImageWrapper/Private/TgaImageSupport.cpp, строка 44 · function

```
uint32 TgaImageSupportImpl::ConvertBGRToBGRA8(const uint8 * BGR)
```

AST · строки 44–48

```
46 Объявляет — uint32 Pixel = BGR[0] + (BGR[1]<<8) + (BGR[2]<<16) + 0xFF000000U;
47 Возвращает Pixel
```

<a id="sym-1441925"></a>

## TgaImageSupportImpl::DecompressTGA_RLE_32bpp

Source/Runtime/ImageWrapper/Private/TgaImageSupport.cpp, строка 50 · function

```
bool TgaImageSupportImpl::DecompressTGA_RLE_32bpp(const FTGAFileHeader * TGA,const int64 TGABufferLength,uint32 * TextureData)
```

AST · строки 50–106

```
52 Объявляет — const uint8* ImageData = GetImageData(TGA,TGABufferLength);
53 Если ( ImageData == nullptr )
54   Возвращает false
56 Объявляет — const uint8* TGAEnd = (uint8*)TGA + TGABufferLength;
58 Объявляет — uint32 Pixel = 0;
59 Объявляет — int32 RLERun = 0;
60 Объявляет — int32 RAWRun = 0;
62 Цикл — for(int64 Y = TGA->Height-1; Y >=0; Y--) // Y-flipped.
64   Цикл — for(int64 X = 0;X < TGA->Width;X++)
66     Если ( RLERun > 0 )
68       Операция — RLERun--
70     Иначе
70       Если ( RAWRun == 0 )
72         Если ( TGAEnd <= ImageData )
74           Возвращает false
76         Объявляет — uint8 RLEChunk = *(ImageData++);
77         Если ( RLEChunk & 0x80 )
79           Записывает в RLERun значение ( RLEChunk & 0x7F ) + 1
80           Записывает в RAWRun значение 1
82         Иначе
84           Записывает в RAWRun значение ( RLEChunk & 0x7F ) + 1
87         Если ( TGAEnd < ImageData + RAWRun * 4 )
89           Возвращает false
93     Если ( RAWRun > 0 )
95       Записывает в Pixel значение *(uint32*)ImageData
96       Обновляет ImageData операцией += с 4
97       Операция — RAWRun--
98       Операция — RLERun--
101     Записывает в *( (TextureData + Y*TGA->Width)+X ) значение Pixel
105 Возвращает true
```

<a id="sym-1441926"></a>

## TgaImageSupportImpl::DecompressTGA_RLE_24bpp

Source/Runtime/ImageWrapper/Private/TgaImageSupport.cpp, строка 108 · function

```
bool TgaImageSupportImpl::DecompressTGA_RLE_24bpp(const FTGAFileHeader * TGA,const int64 TGABufferLength,uint32 * TextureData)
```

AST · строки 108–163

```
110 Объявляет — const uint8* ImageData = GetImageData(TGA,TGABufferLength);
111 Если ( ImageData == nullptr )
112   Возвращает false
114 Объявляет — const uint8* TGAEnd = (uint8*)TGA + TGABufferLength;
116 Объявляет — uint32 Pixel = 0;
117 Объявляет — int32 RLERun = 0;
118 Объявляет — int32 RAWRun = 0;
120 Цикл — for(int64 Y = TGA->Height-1; Y >=0; Y--) // Y-flipped.
122   Цикл — for(int64 X = 0;X < TGA->Width;X++)
124     Если ( RLERun > 0 )
126       Операция — RLERun--
128     Иначе
128       Если ( RAWRun == 0 )
130         Если ( TGAEnd <= ImageData )
132           Возвращает false
134         Объявляет — uint8 RLEChunk = *(ImageData++);
135         Если ( RLEChunk & 0x80 )
137           Записывает в RLERun значение ( RLEChunk & 0x7F ) + 1
138           Записывает в RAWRun значение 1
140         Иначе
142           Записывает в RAWRun значение ( RLEChunk & 0x7F ) + 1
145         Если ( TGAEnd < ImageData + RAWRun * 3 )
147           Возвращает false
151     Если ( RAWRun > 0 )
153       Записывает в Pixel значение ConvertBGRToBGRA8(ImageData)
154       Обновляет ImageData операцией += с 3
155       Операция — RAWRun--
156       Операция — RLERun--
159     Записывает в *( (TextureData + Y*TGA->Width)+X ) значение Pixel
162 Возвращает true
```

<a id="sym-1441927"></a>

## TgaImageSupportImpl::DecompressTGA_RLE_16bpp

Source/Runtime/ImageWrapper/Private/TgaImageSupport.cpp, строка 165 · function

```
bool TgaImageSupportImpl::DecompressTGA_RLE_16bpp(const FTGAFileHeader * TGA,const int64 TGABufferLength,uint32 * TextureData)
```

AST · строки 165–221

```
167 Объявляет — const uint8* ImageData = GetImageData(TGA,TGABufferLength);
168 Если ( ImageData == nullptr )
169   Возвращает false
171 Объявляет — const uint8* TGAEnd = (uint8*)TGA + TGABufferLength;
173 Объявляет — uint32 TexturePixel = 0;
174 Объявляет — int32 RLERun = 0;
175 Объявляет — int32 RAWRun = 0;
177 Цикл — for(int64 Y = TGA->Height-1; Y >=0; Y--) // Y-flipped.
179   Цикл — for( int64 X=0;X<TGA->Width;X++ )
181     Если ( RLERun > 0 )
183       Операция — RLERun--
185     Иначе
185       Если ( RAWRun == 0 )
187         Если ( TGAEnd <= ImageData )
189           Возвращает false
191         Объявляет — uint8 RLEChunk = *ImageData++;
192         Если ( RLEChunk & 0x80 )
194           Записывает в RLERun значение ( RLEChunk & 0x7F ) + 1
195           Записывает в RAWRun значение 1
197         Иначе
199           Записывает в RAWRun значение ( RLEChunk & 0x7F ) + 1
202         Если ( TGAEnd < ImageData + RAWRun*2 )
204           Возвращает false
208     Если ( RAWRun > 0 )
210       Записывает в TexturePixel значение ConvertA1R5G5B5ToBGRA8(ImageData)
211       Обновляет ImageData операцией += с 2
212       Операция — RAWRun--
213       Операция — RLERun--
216     Записывает в *( (TextureData + Y*TGA->Width)+X ) значение TexturePixel
220 Возвращает true
```

<a id="sym-1441928"></a>

## TgaImageSupportImpl::DecompressTGA_32bpp

Source/Runtime/ImageWrapper/Private/TgaImageSupport.cpp, строка 223 · function

```
bool TgaImageSupportImpl::DecompressTGA_32bpp(const FTGAFileHeader * TGA,const int64 TGABufferLength,uint32 * TextureData)
```

AST · строки 223–240

```
225 Объявляет — const uint8* ImageData = GetImageData(TGA,TGABufferLength);
226 Если ( ImageData == nullptr )
227   Возвращает false
229 Если ( TGABufferLength < ((uint8*)ImageData - (uint8*)TGA) + (int64)TGA->Width * TGA->Height*4 )
231   Возвращает false
234 Цикл — for(int64 Y = 0;Y < TGA->Height;Y++)
236   Вызывает FMemory::Memcpy(TextureData + Y * TGA->Width,ImageData + (TGA->Height - Y - 1) * TGA->Width * 4,TGA->Width * 4)
239 Возвращает true
```

<a id="sym-1441929"></a>

## TgaImageSupportImpl::DecompressTGA_24bpp

Source/Runtime/ImageWrapper/Private/TgaImageSupport.cpp, строка 242 · function

```
bool TgaImageSupportImpl::DecompressTGA_24bpp(const FTGAFileHeader * TGA,const int64 TGABufferLength,uint32 * TextureData)
```

AST · строки 242–264

```
244 Объявляет — const uint8* ImageData = GetImageData(TGA,TGABufferLength);
245 Если ( ImageData == nullptr )
246   Возвращает false
248 Если ( TGABufferLength < ((uint8*)ImageData - (uint8*)TGA) + (int64)TGA->Width * TGA->Height * 3 )
250   Возвращает false
253 Цикл — for(int64 Y = 0; Y < TGA->Height; Y++)
255   Цикл — for(int64 X = 0; X < TGA->Width; X++)
257     Объявляет — const uint8 * BGR = ImageData+( TGA->Height-Y-1 )*TGA->Width*3 +X*3;
259     Записывает в TextureData[Y*TGA->Width+X] значение ConvertBGRToBGRA8(BGR)
263 Возвращает true
```

<a id="sym-1441930"></a>

## TgaImageSupportImpl::DecompressTGA_16bpp

Source/Runtime/ImageWrapper/Private/TgaImageSupport.cpp, строка 266 · function

```
bool TgaImageSupportImpl::DecompressTGA_16bpp(const FTGAFileHeader * TGA,const int64 TGABufferLength,uint32 * TextureData)
```

AST · строки 266–287

```
268 Объявляет — const uint8* ImageData = GetImageData(TGA,TGABufferLength);
269 Если ( ImageData == nullptr )
270   Возвращает false
272 Если ( TGABufferLength < ((uint8*)ImageData - (uint8*)TGA) + (int64)TGA->Height * TGA->Width * 2 )
274   Возвращает false
277 Цикл — for (int64 Y = TGA->Height - 1; Y >= 0; Y--)
279   Цикл — for (int64 X = 0; X < TGA->Width; X++)
281     Записывает в *((TextureData + Y*TGA->Width) + X) значение ConvertA1R5G5B5ToBGRA8(ImageData)
282     Обновляет ImageData операцией += с 2
286 Возвращает true
```

<a id="sym-1441931"></a>

## TgaImageSupportImpl::DecompressTGA_8bpp

Source/Runtime/ImageWrapper/Private/TgaImageSupport.cpp, строка 289 · function

```
bool TgaImageSupportImpl::DecompressTGA_8bpp(const FTGAFileHeader * TGA,const int64 TGABufferLength,uint8 * TextureData)
```

AST · строки 289–309

```
291 Объявляет — const uint8* ImageData = GetImageData(TGA,TGABufferLength);
292 Если ( ImageData == nullptr )
293   Возвращает false
295 Если ( TGABufferLength < ((uint8*)ImageData - (uint8*)TGA) + (int64)TGA->Width * TGA->Height )
297   Возвращает false
300 Объявляет — int64 RevY = 0;
301 Цикл — for (int64 Y = TGA->Height-1; Y >= 0; --Y)
303   Объявляет — const uint8* ImageCol = ImageData + (Y * TGA->Width);
304   Объявляет — uint8* TextureCol = TextureData + (RevY++ * TGA->Width);
305   Вызывает FMemory::Memcpy(TextureCol, ImageCol, TGA->Width)
308 Возвращает true
```

<a id="sym-1441932"></a>

## DecompressTGA_helper

Source/Runtime/ImageWrapper/Private/TgaImageSupport.cpp, строка 312 · function

```
bool DecompressTGA_helper(const FTGAFileHeader * TgaHeader,const int64 TGABufferLength,uint32 * TextureData,const int64 TextureDataSize)
```

AST · строки 312–435

```
314 Объявляет — bool bSuccess = false;
315 Если ( TgaHeader->ImageTypeCode == 10 )
317   Вызывает check( TextureDataSize == (int64) TgaHeader->Width * TgaHeader->Height * 4 )
321   Если (TgaHeader->BitsPerPixel == 32)
323     Записывает в bSuccess значение TgaImageSupportImpl::DecompressTGA_RLE_32bpp(TgaHeader, TGABufferLength, TextureData)
325   Иначе
325     Если ( TgaHeader->BitsPerPixel == 24 )
327       Записывает в bSuccess значение TgaImageSupportImpl::DecompressTGA_RLE_24bpp(TgaHeader, TGABufferLength, TextureData)
329     Иначе
329       Если ( TgaHeader->BitsPerPixel == 16 )
331         Записывает в bSuccess значение TgaImageSupportImpl::DecompressTGA_RLE_16bpp(TgaHeader, TGABufferLength, TextureData)
333       Иначе
335         Вызывает UE_LOGF( LogImageWrapper, Error, "TgaHeader uses an unsupported rle-compressed bit-depth: %u", TgaHeader->BitsPerPixel )
336         Возвращает false
339 Иначе
339   Если (TgaHeader->ImageTypeCode == 2)
341     Вызывает check( TextureDataSize == (int64)TgaHeader->Width * TgaHeader->Height * 4 )
343     Если (TgaHeader->BitsPerPixel == 32)
345       Записывает в bSuccess значение TgaImageSupportImpl::DecompressTGA_32bpp(TgaHeader, TGABufferLength, TextureData)
347     Иначе
347       Если (TgaHeader->BitsPerPixel == 16)
349         Записывает в bSuccess значение TgaImageSupportImpl::DecompressTGA_16bpp(TgaHeader, TGABufferLength, TextureData)
351       Иначе
351         Если (TgaHeader->BitsPerPixel == 24)
353           Записывает в bSuccess значение TgaImageSupportImpl::DecompressTGA_24bpp(TgaHeader, TGABufferLength, TextureData)
355         Иначе
357           Вызывает UE_LOGF( LogImageWrapper, Error, "TgaHeader uses an unsupported bit-depth: %u", TgaHeader->BitsPerPixel )
358           Возвращает false
362   Иначе
362     Если (TgaHeader->ColorMapType == 1 && TgaHeader->ImageTypeCode == 1 && TgaHeader->BitsPerPixel == 8)
364       Вызывает check( TextureDataSize == (int64) TgaHeader->Width * TgaHeader->Height * 1 )
366       Записывает в bSuccess значение TgaImageSupportImpl::DecompressTGA_8bpp(TgaHeader, TGABufferLength, (uint8*)TextureData)
369     Иначе
369       Если (TgaHeader->ColorMapType == 0 && TgaHeader->ImageTypeCode == 3 && TgaHeader->BitsPerPixel == 8)
371         Вызывает check( TextureDataSize == (int64) TgaHeader->Width * TgaHeader->Height * 1 )
373         Записывает в bSuccess значение TgaImageSupportImpl::DecompressTGA_8bpp(TgaHeader, TGABufferLength, (uint8*)TextureData)
375       Иначе
377         Вызывает UE_LOGF( LogImageWrapper, Error, "TgaHeader is an unsupported type: %u", TgaHeader->ImageTypeCode )
378         Возвращает false
381 Если (!bSuccess)
383   Вызывает UE_LOGF(LogImageWrapper, Error, "The TGA file is invalid or corrupted")
384   Возвращает false
388 Объявляет — const bool bFlipX = (TgaHeader->ImageDescriptor & 0x10) ? 1 : 0;
389 Объявляет — const bool bFlipY = (TgaHeader->ImageDescriptor & 0x20) ? 1 : 0;
390 Если ( bFlipX || bFlipY )
392   Объявляет — TArray<uint8> FlippedData;
393   Вызывает FlippedData.AddUninitialized(TextureDataSize)
395   Объявляет — int64 NumBlocksX = TgaHeader->Width;
396   Объявляет — int64 NumBlocksY = TgaHeader->Height;
397   Объявляет — int64 BlockBytes = TgaHeader->BitsPerPixel == 8 ? 1 : 4;
399   Вызывает check( TextureDataSize == NumBlocksX * NumBlocksY * BlockBytes )
401   Объявляет — const uint8* MipData = (uint8*)TextureData;
402   Объявляет — uint8 * FlippedDataPtr = &FlippedData[0];
404   Если ( BlockBytes == 1 )
406     Цикл — for( int64 Y = 0; Y < NumBlocksY;Y++ )
408       Цикл — for( int64 X = 0; X < NumBlocksX; X++ )
410         Объявляет — int64 DestX = bFlipX ? (NumBlocksX - X - 1) : X;
411         Объявляет — int64 DestY = bFlipY ? (NumBlocksY - Y - 1) : Y;
413         Записывает в FlippedDataPtr[DestX + DestY * NumBlocksX] значение MipData[X + Y * NumBlocksX]
417   Иначе
419     Цикл — for( int64 Y = 0; Y < NumBlocksY;Y++ )
421       Цикл — for( int64 X = 0; X < NumBlocksX; X++ )
423         Объявляет — int64 DestX = bFlipX ? (NumBlocksX - X - 1) : X;
424         Объявляет — int64 DestY = bFlipY ? (NumBlocksY - Y - 1) : Y;
426         Записывает в ((uint32 *)FlippedDataPtr)[DestX + DestY * NumBlocksX] значение ((uint32 *)MipData)[X + Y * NumBlocksX]
431   Вызывает FMemory::Memcpy( TextureData, FlippedDataPtr, FlippedData.Num() )
434 Возвращает true
```

<a id="sym-1441933"></a>

## operator <<

Source/Runtime/ImageWrapper/Public/BmpImageSupport.h, строка 53 · function

```
FArchive & operator <<(FArchive & Ar,FBitmapFileHeader & H)
```

Границы Ctags · строки 53–57

```
55 Операция — Ar << H.bfType << H.bfSize << H.bfReserved1 << H.bfReserved2 << H.bfOffBits
56 Возвращает Ar
```

<a id="sym-1441934"></a>

## operator <<

Source/Runtime/ImageWrapper/Public/BmpImageSupport.h, строка 76 · function

```
FArchive & operator <<(FArchive & Ar,FBitmapInfoHeader & H)
```

Границы Ctags · строки 76–84

```
78 Операция — Ar << H.biSize << H.biWidth << H.biHeight
79 Операция — Ar << H.biPlanes << H.biBitCount
80 Операция — Ar << H.biCompression << H.biSizeImage
81 Операция — Ar << H.biXPelsPerMeter << H.biYPelsPerMeter
82 Операция — Ar << H.biClrUsed << H.biClrImportant
83 Возвращает Ar
```

<a id="sym-1441935"></a>

## FBitmapInfoHeader::GetHeaderVersion

Source/Runtime/ImageWrapper/Public/BmpImageSupport.h, строка 87 · function

```
EBitmapHeaderVersion FBitmapInfoHeader::GetHeaderVersion() const
```

AST · строки 87–111

```
94 Выбор ветви — switch (biSize)
96   Ветка 40
97     Возвращает EBitmapHeaderVersion::BHV_BITMAPINFOHEADER
98   Ветка 52
100     Возвращает EBitmapHeaderVersion::BHV_BITMAPV2INFOHEADER
101   Ветка 56
103     Возвращает EBitmapHeaderVersion::BHV_BITMAPV3INFOHEADER
104   Ветка 108
105     Возвращает EBitmapHeaderVersion::BHV_BITMAPV4HEADER
106   Ветка 124
107     Возвращает EBitmapHeaderVersion::BHV_BITMAPV5HEADER
108   Ветка default
109     Возвращает EBitmapHeaderVersion::BHV_INVALID
```

<a id="sym-1441936"></a>

## operator <<

Source/Runtime/ImageWrapper/Public/BmpImageSupport.h, строка 149 · function

```
FArchive & operator <<(FArchive & Ar,FBitmapInfoHeaderV4 & H)
```

Границы Ctags · строки 149–162

```
151 Операция — Ar << H.biSize << H.biWidth << H.biHeight
152 Операция — Ar << H.biPlanes << H.biBitCount
153 Операция — Ar << H.biCompression << H.biSizeImage
154 Операция — Ar << H.biXPelsPerMeter << H.biYPelsPerMeter
155 Операция — Ar << H.biClrUsed << H.biClrImportant
156 Операция — Ar << H.biRedMask << H.biGreenMask << H.biBlueMask << H.biAlphaMask
157 Операция — Ar << H.biCSType << H.biEndPointRedX << H.biEndPointRedY << H.bibiEndPointRedZ
158 Операция — Ar << H.bibiEndPointGreenX << H.biEndPointGreenY << H.biEndPointGreenZ
159 Операция — Ar << H.biEndPointBlueX << H.biEndPointBlueY << H.biEndPointBlueZ
160 Операция — Ar << H.biGammaRed << H.biGammaGreen << H.biGammaBlue
161 Возвращает Ar
```

<a id="sym-1441937"></a>

## FHdrImageWrapper::SetCompressedFromView

Source/Runtime/ImageWrapper/Public/Formats/HdrImageWrapper.h, строка 22 · prototype

```
bool FHdrImageWrapper::SetCompressedFromView(TArrayView64<const uint8> Data)
```

[Разбор связанной реализации](symbols-1442.md#sym-1441619)

Комментарий исходника

```
Todo we should have this for all image wrapper.
```

<a id="sym-1441938"></a>

## FHdrImageWrapper::SetCompressed

Source/Runtime/ImageWrapper/Public/Formats/HdrImageWrapper.h, строка 25 · prototype

```
bool FHdrImageWrapper::SetCompressed(const void * InCompressedData,int64 InCompressedSize)
```

[Разбор связанной реализации](symbols-1442.md#sym-1441620)

Комментарий исходника

```
IIMageWrapper Interface begin
```

<a id="sym-1441939"></a>

## FHdrImageWrapper::SetRaw

Source/Runtime/ImageWrapper/Public/Formats/HdrImageWrapper.h, строка 26 · prototype

```
bool FHdrImageWrapper::SetRaw(const void * InRawData,int64 InRawSize,const int32 InWidth,const int32 InHeight,const ERGBFormat InFormat,const int32 InBitDepth,const int32 InBytesPerRow)
```

[Разбор связанной реализации](symbols-1442.md#sym-1441623)

<a id="sym-1441940"></a>

## FHdrImageWrapper::GetCompressed

Source/Runtime/ImageWrapper/Public/Formats/HdrImageWrapper.h, строка 27 · prototype

```
TArray64<uint8> FHdrImageWrapper::GetCompressed(int32 Quality=0)
```

[Разбор связанной реализации](symbols-1442.md#sym-1441624)

<a id="sym-1441941"></a>

## FHdrImageWrapper::GetRaw

Source/Runtime/ImageWrapper/Public/Formats/HdrImageWrapper.h, строка 28 · prototype

```
bool FHdrImageWrapper::GetRaw(const ERGBFormat InFormat,int32 InBitDepth,TArray64<uint8> & OutRawData)
```

[Разбор связанной реализации](symbols-1442.md#sym-1441625)

<a id="sym-1441942"></a>

## FHdrImageWrapper::GetRaw

Source/Runtime/ImageWrapper/Public/Formats/HdrImageWrapper.h, строка 29 · prototype

```
bool FHdrImageWrapper::GetRaw(const ERGBFormat InFormat,int32 InBitDepth,FDecompressedImageOutput & OutDecompressedImage)
```

[Разбор связанной реализации](symbols-1442.md#sym-1441626)

<a id="sym-1441943"></a>

## FHdrImageWrapper::CanSetRawFormat

Source/Runtime/ImageWrapper/Public/Formats/HdrImageWrapper.h, строка 31 · prototype

```
bool FHdrImageWrapper::CanSetRawFormat(const ERGBFormat InFormat,const int32 InBitDepth) const
```

[Разбор связанной реализации](symbols-1442.md#sym-1441621)

<a id="sym-1441944"></a>

## FHdrImageWrapper::GetSupportedRawFormat

Source/Runtime/ImageWrapper/Public/Formats/HdrImageWrapper.h, строка 32 · prototype

```
ERawImageFormat::Type FHdrImageWrapper::GetSupportedRawFormat(const ERawImageFormat::Type InFormat) const
```

[Разбор связанной реализации](symbols-1442.md#sym-1441622)

<a id="sym-1441945"></a>

## FHdrImageWrapper::GetWidth

Source/Runtime/ImageWrapper/Public/Formats/HdrImageWrapper.h, строка 34 · prototype

```
int64 FHdrImageWrapper::GetWidth() const
```

[Разбор связанной реализации](symbols-1442.md#sym-1441627)

<a id="sym-1441946"></a>

## FHdrImageWrapper::GetHeight

Source/Runtime/ImageWrapper/Public/Formats/HdrImageWrapper.h, строка 35 · prototype

```
int64 FHdrImageWrapper::GetHeight() const
```

[Разбор связанной реализации](symbols-1442.md#sym-1441628)

<a id="sym-1441947"></a>

## FHdrImageWrapper::GetBitDepth

Source/Runtime/ImageWrapper/Public/Formats/HdrImageWrapper.h, строка 36 · prototype

```
int32 FHdrImageWrapper::GetBitDepth() const
```

[Разбор связанной реализации](symbols-1442.md#sym-1441629)

<a id="sym-1441948"></a>

## FHdrImageWrapper::GetFormat

Source/Runtime/ImageWrapper/Public/Formats/HdrImageWrapper.h, строка 37 · prototype

```
ERGBFormat FHdrImageWrapper::GetFormat() const
```

[Разбор связанной реализации](symbols-1442.md#sym-1441630)

<a id="sym-1441949"></a>

## FHdrImageWrapper::GetErrorMessage

Source/Runtime/ImageWrapper/Public/Formats/HdrImageWrapper.h, строка 42 · prototype

```
const FText & FHdrImageWrapper::GetErrorMessage() const
```

[Разбор связанной реализации](symbols-1442.md#sym-1441631)

Комментарий исходника

```
GetErrorMessage : nice idea, but not virtual, never called by the standard import path
```

<a id="sym-1441950"></a>

## FHdrImageWrapper::FreeCompressedData

Source/Runtime/ImageWrapper/Public/Formats/HdrImageWrapper.h, строка 44 · prototype

```
void FHdrImageWrapper::FreeCompressedData()
```

[Разбор связанной реализации](symbols-1442.md#sym-1441644)

<a id="sym-1441951"></a>

## FHdrImageWrapper::SupportsMetadata

Source/Runtime/ImageWrapper/Public/Formats/HdrImageWrapper.h, строка 51 · prototype

```
bool FHdrImageWrapper::SupportsMetadata() const
```

[Разбор связанной реализации](symbols-1442.md#sym-1441645)

Комментарий исходника

```
Does this image type support embedded metadata in its header?

PNG is an example of an image type which supports adding user-defined metadata to its header.
```

<a id="sym-1441952"></a>

## FHdrImageWrapper::AddMetadata

Source/Runtime/ImageWrapper/Public/Formats/HdrImageWrapper.h, строка 59 · prototype

```
void FHdrImageWrapper::AddMetadata(const FString & InKey,const FString & InValue)
```

[Разбор связанной реализации](symbols-1442.md#sym-1441646)

Комментарий исходника

```
Adds a key and value to this image's metadata.  Will be saved in the image's header and restored when the image is loaded.

@param InKey Metadata consists of key value pairs.
@param InValue Metadata consists of key value pairs.
```

<a id="sym-1441953"></a>

## FHdrImageWrapper::GetMetadata

Source/Runtime/ImageWrapper/Public/Formats/HdrImageWrapper.h, строка 66 · prototype

```
void FHdrImageWrapper::GetMetadata(TStringMap & OutMetadata) const
```

[Разбор связанной реализации](symbols-1442.md#sym-1441647)

Комментарий исходника

```
Copies this image's metadata to the caller's map.

@param OutMetadata A copy of this image's metadata.
```

<a id="sym-1441954"></a>

## FHdrImageWrapper::SetAndLogError

Source/Runtime/ImageWrapper/Public/Formats/HdrImageWrapper.h, строка 72 · prototype

```
void FHdrImageWrapper::SetAndLogError(const FText & InText)
```

[Разбор связанной реализации](symbols-1442.md#sym-1441632)

Комментарий исходника

```
Helpers for error exits. Set error messages and return false.
```

<a id="sym-1441955"></a>

## FHdrImageWrapper::FailHeaderParsing

Source/Runtime/ImageWrapper/Public/Formats/HdrImageWrapper.h, строка 73 · prototype

```
bool FHdrImageWrapper::FailHeaderParsing()
```

[Разбор связанной реализации](symbols-1442.md#sym-1441633)

<a id="sym-1441956"></a>

## FHdrImageWrapper::FailUnexpectedEOB

Source/Runtime/ImageWrapper/Public/Formats/HdrImageWrapper.h, строка 74 · prototype

```
bool FHdrImageWrapper::FailUnexpectedEOB()
```

[Разбор связанной реализации](symbols-1442.md#sym-1441634)

<a id="sym-1441957"></a>

## FHdrImageWrapper::FailMalformedScanline

Source/Runtime/ImageWrapper/Public/Formats/HdrImageWrapper.h, строка 75 · prototype

```
bool FHdrImageWrapper::FailMalformedScanline()
```

[Разбор связанной реализации](symbols-1442.md#sym-1441635)

<a id="sym-1441958"></a>

## FHdrImageWrapper::GetHeaderLine

Source/Runtime/ImageWrapper/Public/Formats/HdrImageWrapper.h, строка 77 · prototype

```
bool FHdrImageWrapper::GetHeaderLine(const uint8 * & BufferPos,char Line[256])
```

[Разбор связанной реализации](symbols-1442.md#sym-1441636)

<a id="sym-1441959"></a>

## FHdrImageWrapper::ParseMatchString

Source/Runtime/ImageWrapper/Public/Formats/HdrImageWrapper.h, строка 79 · prototype

```
bool FHdrImageWrapper::ParseMatchString(const char * & InOutCursor,const char * InExpected)
```

[Разбор связанной реализации](symbols-1442.md#sym-1441637)

<a id="sym-1441960"></a>

## FHdrImageWrapper::ParsePositiveInt

Source/Runtime/ImageWrapper/Public/Formats/HdrImageWrapper.h, строка 80 · prototype

```
bool FHdrImageWrapper::ParsePositiveInt(const char * & InOutCursor,int * OutValue)
```

[Разбор связанной реализации](symbols-1442.md#sym-1441638)

<a id="sym-1441961"></a>

## FHdrImageWrapper::ParseImageSize

Source/Runtime/ImageWrapper/Public/Formats/HdrImageWrapper.h, строка 81 · prototype

```
bool FHdrImageWrapper::ParseImageSize(const char * InLine,int * OutWidth,int * OutHeight)
```

[Разбор связанной реализации](symbols-1442.md#sym-1441639)

<a id="sym-1441962"></a>

## FHdrImageWrapper::HaveBytes

Source/Runtime/ImageWrapper/Public/Formats/HdrImageWrapper.h, строка 83 · prototype

```
bool FHdrImageWrapper::HaveBytes(const uint8 * InCursor,const uint8 * InEnd,int InAmount)
```

[Разбор связанной реализации](symbols-1442.md#sym-1441640)

<a id="sym-1441963"></a>

## FHdrImageWrapper::DecompressScanline

Source/Runtime/ImageWrapper/Public/Formats/HdrImageWrapper.h, строка 86 · prototype

```
bool FHdrImageWrapper::DecompressScanline(uint8 * Out,const uint8 * & In,const uint8 * InEnd)
```

[Разбор связанной реализации](symbols-1442.md#sym-1441641)

Комментарий исходника

```
@param Out order in bytes: RGBE
```

<a id="sym-1441964"></a>

## FHdrImageWrapper::OldDecompressScanline

Source/Runtime/ImageWrapper/Public/Formats/HdrImageWrapper.h, строка 88 · prototype

```
bool FHdrImageWrapper::OldDecompressScanline(uint8 * Out,const uint8 * & In,const uint8 * InEnd,int32 Length,bool bInitialRunAllowed)
```

[Разбор связанной реализации](symbols-1442.md#sym-1441642)

<a id="sym-1441965"></a>

## FHdrImageWrapper::IsCompressedImageValid

Source/Runtime/ImageWrapper/Public/Formats/HdrImageWrapper.h, строка 90 · prototype

```
bool FHdrImageWrapper::IsCompressedImageValid() const
```

[Разбор связанной реализации](symbols-1442.md#sym-1441643)

<a id="sym-1441966"></a>

## IImageWrapper::SetCompressed

Source/Runtime/ImageWrapper/Public/IImageWrapper.h, строка 151 · prototype

```
bool IImageWrapper::SetCompressed(const void * InCompressedData,int64 InCompressedSize)
```

Явное объявление · строки 151–151

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1441967"></a>

## IImageWrapper::SetRaw

Source/Runtime/ImageWrapper/Public/IImageWrapper.h, строка 171 · prototype

```
bool IImageWrapper::SetRaw(const void * InRawData,int64 InRawSize,const int32 InWidth,const int32 InHeight,const ERGBFormat InFormat,const int32 InBitDepth,const int32 InBytesPerRow=0)
```

Явное объявление · строки 171–171

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1441968"></a>

## IImageWrapper::CanSetRawFormat

Source/Runtime/ImageWrapper/Public/IImageWrapper.h, строка 174 · prototype

```
bool IImageWrapper::CanSetRawFormat(const ERGBFormat InFormat,const int32 InBitDepth) const
```

Явное объявление · строки 174–174

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1441969"></a>

## IImageWrapper::GetSupportedRawFormat

Source/Runtime/ImageWrapper/Public/IImageWrapper.h, строка 180 · prototype

```
ERawImageFormat::Type IImageWrapper::GetSupportedRawFormat(const ERawImageFormat::Type InFormat) const
```

Явное объявление · строки 180–180

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1441970"></a>

## IImageWrapper::GetCompressed

Source/Runtime/ImageWrapper/Public/IImageWrapper.h, строка 190 · prototype

```
TArray64<uint8> IImageWrapper::GetCompressed(int32 Quality=0)
```

Явное объявление · строки 190–190

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1441971"></a>

## IImageWrapper::GetExportData

Source/Runtime/ImageWrapper/Public/IImageWrapper.h, строка 199 · function

```
TArray64<uint8> IImageWrapper::GetExportData(int32 Quality=0)
```

Возвращает результат GetCompressed с аргументами Quality. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 199–202

```
201 Возвращает GetCompressed(Quality)
```

<a id="sym-1441972"></a>

## IImageWrapper::GetRaw

Source/Runtime/ImageWrapper/Public/IImageWrapper.h, строка 213 · function

```
bool IImageWrapper::GetRaw(TArray64<uint8> & OutRawData)
```

AST · строки 213–225

```
215 Объявляет — ERGBFormat Format = GetFormat();
216 Объявляет — int32 BitDepth = GetBitDepth();
219 Если ( Format == ERGBFormat::Invalid || BitDepth == 0 )
221   Возвращает false
224 Возвращает GetRaw(Format,BitDepth,OutRawData)
```

<a id="sym-1441973"></a>

## IImageWrapper::GetRaw

Source/Runtime/ImageWrapper/Public/IImageWrapper.h, строка 237 · function

```
bool IImageWrapper::GetRaw(FDecompressedImageOutput & OutDecompressedImage)
```

AST · строки 237–249

```
239 Объявляет — ERGBFormat Format = GetFormat();
240 Объявляет — int32 BitDepth = GetBitDepth();
243 Если (Format == ERGBFormat::Invalid || BitDepth == 0)
245   Возвращает false
248 Возвращает GetRaw(Format, BitDepth, OutDecompressedImage)
```

<a id="sym-1441974"></a>

## IImageWrapper::GetRawImage

Source/Runtime/ImageWrapper/Public/IImageWrapper.h, строка 262 · prototype

```
bool IImageWrapper::GetRawImage(FImage & OutImage)
```

[Разбор связанной реализации](symbols-1442.md#sym-1441871)

Комментарий исходника

```
Decode the image file data from SetCompressed() into an FImage
OutImage is allocated and attributes are filled
Any previous passed-in contents of OutImage are destroyed
OutImage.Format is ignored, a new format is set from the loaded image

@param OutImage	 Filled with the image

This is the recommended API to get the raw image data from the imagewrapper.
Prefer this instead of any of the GetRaw() calls.
```

<a id="sym-1441975"></a>

## IImageWrapper::GetRawImage

Source/Runtime/ImageWrapper/Public/IImageWrapper.h, строка 276 · prototype

```
bool IImageWrapper::GetRawImage(FDecompressedImageOutput & OutDecompressedImage)
```

[Разбор связанной реализации](symbols-1442.md#sym-1441872)

Комментарий исходника

```
Decode the image file data from SetCompressed() into an FImage
OutImage is allocated and attributes are filled.
Any previous passed-in contents of OutImage are destroyed.
OutImage.Format is ignored, a new format is set from the loaded image
MetaInfo is filled if applicable

@param OutDecompressedImage	Image and meta data along with Mip Map Images

This is the recommended API to get the raw image data from the imagewrapper.
Prefer this instead of any of the GetRaw() calls.
```

<a id="sym-1441976"></a>

## IImageWrapper::GetRaw

Source/Runtime/ImageWrapper/Public/IImageWrapper.h, строка 291 · prototype

```
bool IImageWrapper::GetRaw(const ERGBFormat InFormat,int32 InBitDepth,TArray64<uint8> & OutRawData)
```

Явное объявление · строки 291–291

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1441977"></a>

## IImageWrapper::GetRaw

Source/Runtime/ImageWrapper/Public/IImageWrapper.h, строка 306 · prototype

```
bool IImageWrapper::GetRaw(const ERGBFormat InFormat,int32 InBitDepth,FDecompressedImageOutput & OutDecompressedImage)
```

Явное объявление · строки 306–306

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1441978"></a>

## IImageWrapper::GetRaw

Source/Runtime/ImageWrapper/Public/IImageWrapper.h, строка 321 · function

```
bool IImageWrapper::GetRaw(const ERGBFormat InFormat,int32 InBitDepth,TArray<uint8> & OutRawData)
```

AST с фрагментами · строки 321–333

```
323 Объявляет — TArray64<uint8> TmpRawData;
324 Если (GetRaw(InFormat, InBitDepth, TmpRawData) && ensureMsgf(TmpRawData.Num() == (int32)TmpRawData.Num(), TEXT("Tried to get %" INT64_FMT "x%" INT64_FMT " %dbpp image with format %d into 32-bit TArray (%lld bytes)"), GetWidth(), GetHeight(), InBitDepth, EnumToUnderlyingType(InFormat), (long long int)TmpRawData.Num()))
326   Записывает в OutRawData значение MoveTemp(TmpRawData)
327   Возвращает true
329 Иначе
331   Возвращает false
```

<a id="sym-1441979"></a>

## IImageWrapper::GetRaw

Source/Runtime/ImageWrapper/Public/IImageWrapper.h, строка 347 · function

```
bool IImageWrapper::GetRaw(const ERGBFormat InFormat,int32 InBitDepth,TArrayView64<uint8> OutRawData)
```

AST · строки 347–360

```
349 Объявляет — TArray64<uint8> TmpRawData;
350 Если (GetRaw(InFormat, InBitDepth, TmpRawData))
352   Если (ensureMsgf(TmpRawData.Num() == OutRawData.Num(), TEXT("The view doesn't have the proper size to receive the texture.")))
354     Вызывает FPlatformMemory::Memcpy(OutRawData.GetData(), TmpRawData.GetData(), OutRawData.Num())
355     Возвращает true
359 Возвращает false
```

<a id="sym-1441980"></a>

## IImageWrapper::GetWidth

Source/Runtime/ImageWrapper/Public/IImageWrapper.h, строка 368 · prototype

```
int64 IImageWrapper::GetWidth() const
```

Явное объявление · строки 368–368

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1441981"></a>

## IImageWrapper::GetHeight

Source/Runtime/ImageWrapper/Public/IImageWrapper.h, строка 376 · prototype

```
int64 IImageWrapper::GetHeight() const
```

Явное объявление · строки 376–376

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1441982"></a>

## IImageWrapper::GetBitDepth

Source/Runtime/ImageWrapper/Public/IImageWrapper.h, строка 386 · prototype

```
int32 IImageWrapper::GetBitDepth() const
```

Явное объявление · строки 386–386

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1441983"></a>

## IImageWrapper::GetFormat

Source/Runtime/ImageWrapper/Public/IImageWrapper.h, строка 394 · prototype

```
ERGBFormat IImageWrapper::GetFormat() const
```

Явное объявление · строки 394–394

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1441984"></a>

## IImageWrapper::GetSRGB

Source/Runtime/ImageWrapper/Public/IImageWrapper.h, строка 403 · function

```
bool IImageWrapper::GetSRGB() const
```

AST · строки 403–409

```
408 Возвращает GetBitDepth() == 8 && GetFormat() != ERGBFormat::BGRE
```

<a id="sym-1441985"></a>

## IImageWrapper::ConvertRawImageFormat

Source/Runtime/ImageWrapper/Public/IImageWrapper.h, строка 412 · prototype

```
void IImageWrapper::ConvertRawImageFormat(ERawImageFormat::Type RawFormat,ERGBFormat & OutFormat,int & OutBitDepth)
```

[Разбор связанной реализации](symbols-1442.md#sym-1441869)

Комментарий исходника

```
external users call these from ImageWrapperModule.h , see documentation there
```

<a id="sym-1441986"></a>

## IImageWrapper::ConvertRGBFormat

Source/Runtime/ImageWrapper/Public/IImageWrapper.h, строка 413 · prototype

```
ERawImageFormat::Type IImageWrapper::ConvertRGBFormat(ERGBFormat RGBFormat,int BitDepth,bool * bIsExactMatch=nullptr)
```

[Разбор связанной реализации](symbols-1442.md#sym-1441868)

<a id="sym-1441987"></a>

## IImageWrapper::GetRGBFormatBytesPerPel

Source/Runtime/ImageWrapper/Public/IImageWrapper.h, строка 415 · prototype

```
int64 IImageWrapper::GetRGBFormatBytesPerPel(ERGBFormat RGBFormat,int BitDepth)
```

[Разбор связанной реализации](symbols-1442.md#sym-1441867)

<a id="sym-1441988"></a>

## IImageWrapper::GetClosestRawImageFormat

Source/Runtime/ImageWrapper/Public/IImageWrapper.h, строка 421 · function

```
ERawImageFormat::Type IImageWrapper::GetClosestRawImageFormat(bool * bIsExactMatch=nullptr) const
```

AST · строки 421–427

```
423 Объявляет — ERGBFormat Format = GetFormat();
424 Объявляет — int BitDepth = GetBitDepth();
425 Объявляет — ERawImageFormat::Type Ret = ConvertRGBFormat(Format,BitDepth,bIsExactMatch);
426 Возвращает Ret
```

<a id="sym-1441989"></a>

## IImageWrapper::SetDebugImageName

Source/Runtime/ImageWrapper/Public/IImageWrapper.h, строка 431 · function

```
void IImageWrapper::SetDebugImageName(const TCHAR * InDebugImageName)
```

Выполняет присваивание DebugImageName из InDebugImageName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 431–434

```
433 Записывает в DebugImageName значение InDebugImageName
```

<a id="sym-1441990"></a>

## IImageWrapper::SupportsMetadata

Source/Runtime/ImageWrapper/Public/IImageWrapper.h, строка 441 · prototype

```
bool IImageWrapper::SupportsMetadata() const
```

Явное объявление · строки 441–441

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1441991"></a>

## IImageWrapper::AddMetadata

Source/Runtime/ImageWrapper/Public/IImageWrapper.h, строка 449 · prototype

```
void IImageWrapper::AddMetadata(const FString & InKey,const FString & InValue)
```

Явное объявление · строки 449–449

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1441992"></a>

## IImageWrapper::GetMetadata

Source/Runtime/ImageWrapper/Public/IImageWrapper.h, строка 457 · prototype

```
void IImageWrapper::GetMetadata(TStringMap & OutMetadata) const
```

Явное объявление · строки 457–457

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1441993"></a>

## IImageWrapper::~IImageWrapper

Source/Runtime/ImageWrapper/Public/IImageWrapper.h, строка 462 · prototype

```
IImageWrapper::~IImageWrapper()
```

Явное объявление · строки 462–462

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1441994"></a>

## IImageWrapperModule::CompressImage

Source/Runtime/ImageWrapper/Public/IImageWrapperModule.h, строка 67 · prototype

```
bool IImageWrapperModule::CompressImage(TArray64<uint8> & OutData,EImageFormat ToFormat,const FImageView & InImage,int32 Quality=0)
```

Явное объявление · строки 67–67

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1441995"></a>

## IImageWrapperModule::DecompressImage

Source/Runtime/ImageWrapper/Public/IImageWrapperModule.h, строка 77 · prototype

```
bool IImageWrapperModule::DecompressImage(const void * InCompressedData,int64 InCompressedSize,FImage & OutImage)
```

Явное объявление · строки 77–77

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1441996"></a>

## IImageWrapperModule::DecompressImage

Source/Runtime/ImageWrapper/Public/IImageWrapperModule.h, строка 87 · prototype

```
bool IImageWrapperModule::DecompressImage(const void * InCompressedData,int64 InCompressedSize,FDecompressedImageOutput & OutDecompressedImage)
```

Явное объявление · строки 87–87

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1441997"></a>

## IImageWrapperModule::CreateImageWrapper

Source/Runtime/ImageWrapper/Public/IImageWrapperModule.h, строка 99 · prototype

```
TSharedPtr<IImageWrapper> IImageWrapperModule::CreateImageWrapper(const EImageFormat InFormat,const TCHAR * InOptionalDebugImageName=nullptr)
```

Явное объявление · строки 99–99

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1441998"></a>

## IImageWrapperModule::DetectImageFormat

Source/Runtime/ImageWrapper/Public/IImageWrapperModule.h, строка 109 · prototype

```
EImageFormat IImageWrapperModule::DetectImageFormat(const void * InCompressedData,int64 InCompressedSize)
```

Явное объявление · строки 109–109

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1441999"></a>

## IImageWrapperModule::GetImageFormatFromExtension

Source/Runtime/ImageWrapper/Public/IImageWrapperModule.h, строка 114 · prototype

```
EImageFormat IImageWrapperModule::GetImageFormatFromExtension(const TCHAR * Name)
```

Явное объявление · строки 114–114

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1442000"></a>

## IImageWrapperModule::GetExtension

Source/Runtime/ImageWrapper/Public/IImageWrapperModule.h, строка 117 · prototype

```
const TCHAR * IImageWrapperModule::GetExtension(EImageFormat Format)
```

Явное объявление · строки 117–117

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

