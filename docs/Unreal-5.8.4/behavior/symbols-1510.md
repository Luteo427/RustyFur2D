# Записи 1509001–1510000

[По модулям](README.md) · [Предыдущий том](symbols-1509.md) · [Следующий том](symbols-1511.md)

<a id="sym-1509001"></a>

## ULocalizedOverlays::GetOverlaysForTime

Source/Runtime/Overlay/Public/LocalizedOverlays.h, строка 63 · prototype

```
void ULocalizedOverlays::GetOverlaysForTime(const FTimespan & Time,TArray<FOverlayItem> & OutOverlays) const
```

[Разбор связанной реализации](symbols-1509.md#sym-1508981)

<a id="sym-1509002"></a>

## ULocalizedOverlays::PostInitProperties

Source/Runtime/Overlay/Public/LocalizedOverlays.h, строка 70 · prototype

```
void ULocalizedOverlays::PostInitProperties()
```

[Разбор связанной реализации](symbols-1509.md#sym-1508976)

<a id="sym-1509003"></a>

## ULocalizedOverlays::GetAssetRegistryTags

Source/Runtime/Overlay/Public/LocalizedOverlays.h, строка 71 · prototype

```
void ULocalizedOverlays::GetAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

[Разбор связанной реализации](symbols-1509.md#sym-1508978)

<a id="sym-1509004"></a>

## ULocalizedOverlays::GetAssetRegistryTags

Source/Runtime/Overlay/Public/LocalizedOverlays.h, строка 73 · prototype

```
void ULocalizedOverlays::GetAssetRegistryTags(TArray<FAssetRegistryTag> & OutTags) const
```

[Разбор связанной реализации](symbols-1509.md#sym-1508977)

<a id="sym-1509005"></a>

## ULocalizedOverlays::GetCurrentLocaleOverlays

Source/Runtime/Overlay/Public/LocalizedOverlays.h, строка 80 · prototype

```
UBasicOverlays * ULocalizedOverlays::GetCurrentLocaleOverlays() const
```

[Разбор связанной реализации](symbols-1509.md#sym-1508979)

Комментарий исходника

```
Retrieves the overlays object for the current locale
```

<a id="sym-1509006"></a>

## FOverlayItem::FOverlayItem

Source/Runtime/Overlay/Public/Overlays.h, строка 18 · function

```
FOverlayItem::FOverlayItem()
```

AST · строки 18–23

```
19 Инициализирует — : StartTime(0) , EndTime(0) , Position(0.0f, 0.0f)
22 Пустое тело функции.
```

<a id="sym-1509007"></a>

## UOverlays::GetAllOverlays

Source/Runtime/Overlay/Public/Overlays.h, строка 57 · prototype

```
TArray<FOverlayItem> UOverlays::GetAllOverlays() const
```

Явное объявление · строки 57–57

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1509008"></a>

## UOverlays::GetOverlaysForTime

Source/Runtime/Overlay/Public/Overlays.h, строка 65 · prototype

```
void UOverlays::GetOverlaysForTime(const FTimespan & Time,TArray<FOverlayItem> & OutOverlays) const
```

Явное объявление · строки 65–65

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1509009"></a>

## FOverlaysImporter::FOverlaysImporter

Source/Runtime/Overlay/Public/OverlaysImporter.h, строка 20 · prototype

```
FOverlaysImporter::FOverlaysImporter()
```

[Разбор связанной реализации](symbols-1509.md#sym-1508982)

<a id="sym-1509010"></a>

## FOverlaysImporter::~FOverlaysImporter

Source/Runtime/Overlay/Public/OverlaysImporter.h, строка 21 · prototype

```
FOverlaysImporter::~FOverlaysImporter()
```

[Разбор связанной реализации](symbols-1509.md#sym-1508983)

<a id="sym-1509011"></a>

## FOverlaysImporter::OpenFile

Source/Runtime/Overlay/Public/OverlaysImporter.h, строка 29 · prototype

```
bool FOverlaysImporter::OpenFile(const FString & FilePath)
```

[Разбор связанной реализации](symbols-1509.md#sym-1508984)

Комментарий исходника

```
Opens the file and preparses it for import

@param	Filename	The file to open
@return	True if the file was opened successfully, false if the file could not be opened or is not an overlay file.
```

<a id="sym-1509012"></a>

## FOverlaysImporter::ImportBasic

Source/Runtime/Overlay/Public/OverlaysImporter.h, строка 37 · prototype

```
bool FOverlaysImporter::ImportBasic(TArray<FOverlayItem> & OutOverlays) const
```

[Разбор связанной реализации](symbols-1509.md#sym-1508986)

Комментарий исходника

```
Parses the supplied import file for basic overlay data

@param	OutSubtitles	The output array where new overlays are stored. This is emptied when the import begins
@return	True if the file was parsed successfully
```

<a id="sym-1509013"></a>

## FOverlaysImporter::Reset

Source/Runtime/Overlay/Public/OverlaysImporter.h, строка 42 · prototype

```
void FOverlaysImporter::Reset()
```

[Разбор связанной реализации](symbols-1509.md#sym-1508985)

Комментарий исходника

```
Resets the importer to a default state
```

<a id="sym-1509014"></a>

## FOverlaysImporter::ParseSubRipSubtitles

Source/Runtime/Overlay/Public/OverlaysImporter.h, строка 45 · prototype

```
bool FOverlaysImporter::ParseSubRipSubtitles(TArray<FOverlayItem> & OutSubtitles) const
```

[Разбор связанной реализации](symbols-1509.md#sym-1508987)

<a id="sym-1509015"></a>

## UHandlerComponentFactory::CreateComponentInstance

Source/Runtime/PacketHandlers/PacketHandler/Classes/HandlerComponentFactory.h, строка 22 · prototype

```
TSharedPtr<HandlerComponent> UHandlerComponentFactory::CreateComponentInstance(FString & Options)
```

Явное объявление · строки 22–22

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1509016"></a>

## UHandlerComponentFactory::UHandlerComponentFactory

Source/Runtime/PacketHandlers/PacketHandler/Private/HandlerComponentFactory.cpp, строка 11 · function

```
UHandlerComponentFactory::UHandlerComponentFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 11–14

```
12 Инициализирует — : Super(ObjectInitializer)
13 Пустое тело функции.
```

<a id="sym-1509017"></a>

## IMPLEMENT_MODULE

Source/Runtime/PacketHandlers/PacketHandler/Private/PacketHandler.cpp, строка 26 · prototype

```
IMPLEMENT_MODULE(FPacketHandlerComponentModuleInterface,PacketHandler)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1509018"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/PacketHandlers/PacketHandler/Private/PacketHandler.cpp, строка 28 · prototype

```
DEFINE_LOG_CATEGORY(PacketHandlerLog)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1509019"></a>

## UE_AUTORTFM_DECLARE_THREAD_LOCAL_VAR

Source/Runtime/PacketHandlers/PacketHandler/Private/PacketHandler.cpp, строка 46 · prototype

```
UE_AUTORTFM_DECLARE_THREAD_LOCAL_VAR(bool,GPacketHandlerDiscardTimeguardMeasurement)
```

[Одноимённые определения макроса](macros.md#macro-1897)

<a id="sym-1509020"></a>

## UE::Net::SetDiscardTimeguardMeasurement

Source/Runtime/PacketHandlers/PacketHandler/Private/PacketHandler.cpp, строка 66 · function

```
void UE::Net::SetDiscardTimeguardMeasurement(const bool bShouldDiscard)
```

Выполняет присваивание GPacketHandlerDiscardTimeguardMeasurement из bShouldDiscard. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 66–69

```
68 Записывает в GPacketHandlerDiscardTimeguardMeasurement значение bShouldDiscard
```

<a id="sym-1509021"></a>

## UE::Net::GetDiscardTimeguardMeasurement

Source/Runtime/PacketHandlers/PacketHandler/Private/PacketHandler.cpp, строка 71 · function

```
bool UE::Net::GetDiscardTimeguardMeasurement()
```

AST · строки 71–74

```
73 Возвращает GPacketHandlerDiscardTimeguardMeasurement
```

<a id="sym-1509022"></a>

## UE::Net::GetTimeguardLimit

Source/Runtime/PacketHandlers/PacketHandler/Private/PacketHandler.cpp, строка 79 · function

```
int32 UE::Net::GetTimeguardLimit()
```

AST · строки 79–83

```
81 Объявляет — UE::TReadScopeLock Lock(PacketHandlerTimeguardLock);
82 Возвращает GPacketHandlerTimeguardLimit
```

<a id="sym-1509023"></a>

## UE::Net::DecrementTimeguardLimit

Source/Runtime/PacketHandlers/PacketHandler/Private/PacketHandler.cpp, строка 85 · function

```
void UE::Net::DecrementTimeguardLimit()
```

AST · строки 85–89

```
87 Объявляет — UE::TWriteScopeLock Lock(PacketHandlerTimeguardLock);
88 Операция — GPacketHandlerTimeguardLimit--
```

<a id="sym-1509024"></a>

## IntCastLog

Source/Runtime/PacketHandlers/PacketHandler/Private/PacketHandler.cpp, строка 116 · function

```
OutType IntCastLog(InType In)
```

AST · строки 116–122

```
118 Объявляет — bool bFitsIn = IntFitsIn<OutType, InType>(In);
119 Вызывает ensureMsgf(bFitsIn, TEXT("PacketHandler: Loss of data caused by truncated cast"))
120 Вызывает UE_CLOGF(!bFitsIn, PacketHandlerLog, Warning, "PacketHandler: Loss of data caused by truncated cast")
121 Возвращает static_cast<OutType>(In)
```

<a id="sym-1509025"></a>

## BufferedPacket::~BufferedPacket

Source/Runtime/PacketHandlers/PacketHandler/Private/PacketHandler.cpp, строка 128 · function

```
BufferedPacket::~BufferedPacket()
```

AST · строки 128–131

```
130 Операция — delete [] Data
```

<a id="sym-1509026"></a>

## PacketHandler::PacketHandler

Source/Runtime/PacketHandlers/PacketHandler/Private/PacketHandler.cpp, строка 137 · function

```
PacketHandler::PacketHandler(FDDoSDetection * InDDoS)
```

AST · строки 137–162

```
138 Инициализирует — : Mode(UE::Handler::Mode::Client) , State(UE::Handler::State::Uninitialized) , bRawSend(false) , bBeganHandshaking(false) , bConnectionlessHandler(false) , MaxPacketBits(0) , DDoS(InDDoS) , LowLevelSendDel() , HandshakeCompleteDel() , OutgoingPacket(MAX_PACKET_SIZE * 8) , IncomingPacket() , HandlerComponents() , BufferedPackets() , QueuedPackets() , QueuedRawPackets() , QueuedHandlerPackets() , BufferedConnectionlessPackets() , QueuedConnectionlessPackets() , ReliabilityComponent(nullptr) , Provider() , Aggregator()
160 Вызывает OutgoingPacket.SetAllowResize(true)
161 Вызывает OutgoingPacket.AllowAppend(true)
```

<a id="sym-1509027"></a>

## PacketHandler::Tick

Source/Runtime/PacketHandlers/PacketHandler/Private/PacketHandler.cpp, строка 164 · function

```
void PacketHandler::Tick(float DeltaTime)
```

AST · строки 164–187

```
166 Перебор — for (const TSharedPtr<HandlerComponent>& Component : HandlerComponents)
168   Если (Component.IsValid())
170     Вызывает Component->Tick(DeltaTime)
175 Объявляет — BufferedPacket* QueuedPacket = nullptr;
177 Цикл с условием — while (QueuedHandlerPackets.Dequeue(QueuedPacket))
179   Вызывает check(QueuedPacket->FromComponent != nullptr)
181   Объявляет — FBitWriter OutPacket;
183   Вызывает OutPacket.SerializeBits(QueuedPacket->Data, QueuedPacket->CountBits)
185   Вызывает SendHandlerPacket(QueuedPacket->FromComponent, OutPacket, QueuedPacket->Traits)
```

<a id="sym-1509028"></a>

## PacketHandler::GetAddComponentByNameDelegate

Source/Runtime/PacketHandlers/PacketHandler/Private/PacketHandler.cpp, строка 189 · function

```
FPacketHandlerAddComponentByNameDelegate & PacketHandler::GetAddComponentByNameDelegate()
```

Границы Ctags · строки 189–193

```
191 Объявляет — static FPacketHandlerAddComponentByNameDelegate AddComponentByNameDelegate;
192 Возвращает AddComponentByNameDelegate
```

<a id="sym-1509029"></a>

## PacketHandler::GetAddComponentDelegate

Source/Runtime/PacketHandlers/PacketHandler/Private/PacketHandler.cpp, строка 195 · function

```
FPacketHandlerAddComponentDelegate & PacketHandler::GetAddComponentDelegate()
```

Границы Ctags · строки 195–199

```
197 Объявляет — static FPacketHandlerAddComponentDelegate AddComponentDelegate;
198 Возвращает AddComponentDelegate
```

<a id="sym-1509030"></a>

## PacketHandler::Initialize

Source/Runtime/PacketHandlers/PacketHandler/Private/PacketHandler.cpp, строка 201 · function

```
void PacketHandler::Initialize(UE::Handler::Mode InMode,uint32 InMaxPacketBits,bool bConnectionlessOnly,TSharedPtr<IAnalyticsProvider> InProvider,FDDoSDetection * InDDoS,FName InDriverProfile)
```

AST с фрагментами · строки 201–277

```
204 Записывает в Mode значение InMode
205 Записывает в MaxPacketBits значение InMaxPacketBits
206 Записывает в DDoS значение InDDoS
208 Записывает в bConnectionlessHandler значение bConnectionlessOnly
211 Если (!bConnectionlessHandler)
213   Объявляет — TArray<FString> Components;
214   Объявляет — FString DriverProfileCategory = FString::Printf(TEXT("%s PacketHandlerProfileConfig"), *InDriverProfile.GetPlainNameString());
215   Вызывает GConfig->GetArray(*DriverProfileCategory, TEXT("Components"), Components, GEngineIni)
218   Если (Components.Num() == 0)
220     Вызывает GConfig->GetArray(TEXT("PacketHandlerComponents"), TEXT("Components"), Components, GEngineIni)
224   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS GetAddComponentByNameDelegate().ExecuteIfBound(Components);
226   Вложенное определение — PRAGMA_ENABLE_DEPRECATION_WARNINGS
234   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS // Users of this delegate can supply constructed additional components to be added after the named components TArray<TSharedPtr<HandlerComponent>> AdditionalComponents;
238   Вызывает GetAddComponentDelegate().ExecuteIfBound(AdditionalComponents)
240   Перебор — for (TSharedPtr<HandlerComponent> AdditionalComponent : AdditionalComponents)
242     Вызывает AddHandler(AdditionalComponent, true)
245   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
249 Объявляет — FString EncryptionComponentName;
250 Если (GConfig->GetString(TEXT("PacketHandlerComponents"), TEXT("EncryptionComponent"), EncryptionComponentName, GEngineIni) && !EncryptionComponentName.IsEmpty())
252   Объявляет — static IConsoleVariable* const AllowEncryptionCVar = IConsoleManager::Get().FindConsoleVariable(TEXT("net.AllowEncryption"));
253   Если (AllowEncryptionCVar == nullptr || AllowEncryptionCVar->GetInt() != 0)
255     Записывает в EncryptionComponent значение StaticCastSharedPtr<FEncryptionComponent>(AddHandler(EncryptionComponentName, true))
257   Иначе
259     Вызывает UE_LOGF(PacketHandlerLog, Warning, "PacketHandler encryption component is configured as %ls, but it won't be used because the cvar net.AllowEncryption is false.", *EncryptionComponentName)
263 Объявляет — bool bEnableReliability = false;
265 Вызывает GConfig->GetBool(TEXT("PacketHandlerComponents"), TEXT("bEnableReliability"), bEnableReliability, GEngineIni)
267 Если (bEnableReliability && !ReliabilityComponent.IsValid())
269   Вызывает UE_LOGF(PacketHandlerLog, Warning, "bEnableReliability for PacketHandlerComponents is deprecated. For fully-reliable data, use reliable RPCs or a separate connection with a reliable protocol.")
271   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS TSharedPtr<HandlerComponent> NewComponent = MakeShareable(new ReliabilityHandlerComponent);
273   Записывает в ReliabilityComponent значение StaticCastSharedPtr<ReliabilityHandlerComponent>(NewComponent)
274   Вызывает AddHandler(NewComponent, true)
275   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1509031"></a>

## PacketHandler::InitializeDelegates

Source/Runtime/PacketHandlers/PacketHandler/Private/PacketHandler.cpp, строка 279 · function

```
void PacketHandler::InitializeDelegates(FPacketHandlerLowLevelSendTraits InLowLevelSendDel,FPacketHandlerNotifyAddHandler InAddHandlerDel)
```

AST · строки 279–284

```
282 Записывает в LowLevelSendDel значение InLowLevelSendDel
283 Записывает в AddHandlerDel значение InAddHandlerDel
```

<a id="sym-1509032"></a>

## PacketHandler::InitFaultRecovery

Source/Runtime/PacketHandlers/PacketHandler/Private/PacketHandler.cpp, строка 286 · function

```
void PacketHandler::InitFaultRecovery(UE::Net::FNetConnectionFaultRecoveryBase * InFaultRecovery)
```

AST · строки 286–292

```
288 Перебор — for (TSharedPtr<HandlerComponent>& CurComponent : HandlerComponents)
290   Вызывает CurComponent->InitFaultRecovery(InFaultRecovery)
```

<a id="sym-1509033"></a>

## PacketHandler::NotifyAnalyticsProvider

Source/Runtime/PacketHandlers/PacketHandler/Private/PacketHandler.cpp, строка 294 · function

```
void PacketHandler::NotifyAnalyticsProvider(TSharedPtr<IAnalyticsProvider> InProvider,TSharedPtr<FNetAnalyticsAggregator> InAggregator)
```

AST · строки 294–309

```
296 Записывает в Provider значение InProvider
297 Записывает в Aggregator значение InAggregator
299 Если (State != UE::Handler::State::Uninitialized)
301   Перебор — for (const TSharedPtr<HandlerComponent>& CurComponent : HandlerComponents)
303     Если (CurComponent->IsInitialized())
305       Вызывает CurComponent->NotifyAnalyticsProvider()
```

<a id="sym-1509034"></a>

## PacketHandler::InitializeComponents

Source/Runtime/PacketHandlers/PacketHandler/Private/PacketHandler.cpp, строка 311 · function

```
void PacketHandler::InitializeComponents()
```

AST · строки 311–337

```
313 Если (State == UE::Handler::State::Uninitialized)
315   Если (HandlerComponents.Num() > 0)
317     Вызывает SetState(UE::Handler::State::InitializingComponents)
319   Иначе
321     Вызывает HandlerInitialized()
326 Перебор — for (TSharedPtr<HandlerComponent>& Component : HandlerComponents)
328   Если (Component.IsValid() && !Component->IsInitialized())
330     Вызывает Component->Initialize()
331     Вызывает Component->NotifyAnalyticsProvider()
336 Вызывает GetTotalReservedPacketBits()
```

<a id="sym-1509035"></a>

## PacketHandler::BeginHandshaking

Source/Runtime/PacketHandlers/PacketHandler/Private/PacketHandler.cpp, строка 339 · function

```
void PacketHandler::BeginHandshaking(FPacketHandlerHandshakeComplete InHandshakeDel)
```

AST · строки 339–357

```
341 Вызывает check(!bBeganHandshaking)
343 Записывает в bBeganHandshaking значение true
345 Записывает в HandshakeCompleteDel значение InHandshakeDel
347 Цикл — for (int32 i=HandlerComponents.Num() - 1; i>=0; --i)
349   Объявляет — HandlerComponent& CurComponent = *HandlerComponents[i];
351   Если (CurComponent.RequiresHandshake() && !CurComponent.IsInitialized())
353     Вызывает CurComponent.NotifyHandshakeBegin()
354     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1509036"></a>

## PacketHandler::AddHandler

Source/Runtime/PacketHandlers/PacketHandler/Private/PacketHandler.cpp, строка 359 · function

```
void PacketHandler::AddHandler(TSharedPtr<HandlerComponent> & NewHandler,bool bDeferInitialize)
```

AST · строки 359–396

```
362 Если (State != UE::Handler::State::Uninitialized)
364   Вызывает LowLevelFatalError(TEXT("Handler added during runtime."))
365   Завершает вызов без значения
369 Если (!NewHandler.IsValid())
371   Вызывает LowLevelFatalError(TEXT("Failed to add handler - invalid instance."))
372   Завершает вызов без значения
376 Объявляет — const bool bNameAlreadyExists = HandlerComponents.ContainsByPredicate([NewHandler](const TSharedPtr<HandlerComponent>& Component) { return Component->GetName() == NewHandler->GetName(); });
381 Если (bNameAlreadyExists)
383   Вызывает UE_LOGF(PacketHandlerLog, Warning, "Packet handler already contains a component with name %ls.", *NewHandler->GetName().ToString())
384   Завершает вызов без значения
387 Вызывает HandlerComponents.Add(NewHandler)
388 Записывает в NewHandler->Handler значение this
390 Вызывает AddHandlerDel.ExecuteIfBound(NewHandler)
392 Если (!bDeferInitialize)
394   Вызывает NewHandler->Initialize()
```

<a id="sym-1509037"></a>

## PacketHandler::AddHandler::__anon089f2c460102

Source/Runtime/PacketHandlers/PacketHandler/Private/PacketHandler.cpp, строка 377 · function

```
PacketHandler::AddHandler::__anon089f2c460102(const TSharedPtr<HandlerComponent>& Component)
```

Лямбда AST · строки 377–379

```
376 Захват лямбды — [NewHandler]
378 Возвращает Component->GetName() == NewHandler->GetName()
```

<a id="sym-1509038"></a>

## PacketHandler::AddHandler

Source/Runtime/PacketHandlers/PacketHandler/Private/PacketHandler.cpp, строка 398 · function

```
TSharedPtr<HandlerComponent> PacketHandler::AddHandler(const FString & ComponentStr,bool bDeferInitialize)
```

AST · строки 398–503

```
400 Объявляет — TSharedPtr<HandlerComponent> ReturnVal = nullptr;
402 Если (!ComponentStr.IsEmpty())
404   Объявляет — FString ComponentName;
405   Объявляет — FString ComponentOptions;
407   Цикл — for (int32 i=0; i<ComponentStr.Len(); i++)
409     Объявляет — TCHAR c = ComponentStr[i];
412     Если (c == '(')
415       Операция — ++i
418       Цикл — for (; i<ComponentStr.Len(); i++)
420         Записывает в c значение ComponentStr[i]
423         Если (c == ')')
425           Выходит из ближайшего цикла или switch — break;
428         Иначе
430           Вызывает ComponentOptions.AppendChar(c)
435     Иначе
435       Если (c != ' ')
437         Вызывает ComponentName.AppendChar(c)
441   Если (ComponentName != TEXT("ReliabilityHandlerComponent"))
443     Объявляет — int32 FactoryComponentDelim = ComponentName.Find(TEXT("."));
445     Если (FactoryComponentDelim != INDEX_NONE)
448       Объявляет — FString SingletonName = ComponentName.Mid(FactoryComponentDelim + 1) + TEXT("_Singleton");
449       Объявляет — UHandlerComponentFactory* Factory = FindFirstObject<UHandlerComponentFactory>(*SingletonName, EFindFirstObjectOptions::NativeFirst | EFindFirstObjectOptions::EnsureIfAmbiguous);
451       Если (Factory == nullptr)
453         Объявляет — UClass* FactoryClass = StaticLoadClass(UHandlerComponentFactory::StaticClass(), nullptr, *ComponentName);
455         Если (FactoryClass != nullptr)
457           Записывает в Factory значение NewObject<UHandlerComponentFactory>(GetTransientPackage(), FactoryClass, *SingletonName)
462       Если (Factory != nullptr)
464         Записывает в ReturnVal значение Factory->CreateComponentInstance(ComponentOptions)
466       Иначе
468         Вызывает UE_LOGF(PacketHandlerLog, Warning, "Unable to load HandlerComponent factory: %ls", *ComponentName)
472     Иначе
474       Объявляет — FPacketHandlerComponentModuleInterface* PacketHandlerInterface = FModuleManager::Get().LoadModulePtr<FPacketHandlerComponentModuleInterface>(FName(*ComponentName));
476       Если (PacketHandlerInterface != nullptr)
478         Записывает в ReturnVal значение PacketHandlerInterface->CreateComponentInstance(ComponentOptions)
481       Если (!ReturnVal.IsValid())
483         Вызывает UE_LOGF(PacketHandlerLog, Warning, "Unable to Load Module: %ls", *ComponentName)
488     Если (ReturnVal.IsValid())
490       Вызывает UE_LOGF(PacketHandlerLog, Log, "Loaded PacketHandler component: %ls (%ls)", *ComponentName, *ComponentOptions)
493       Вызывает AddHandler(ReturnVal, bDeferInitialize)
496   Иначе
498     Вызывает UE_LOGF(PacketHandlerLog, Warning, "PacketHandlerComponent 'ReliabilityHandlerComponent' is internal-only.")
502 Возвращает ReturnVal
```

<a id="sym-1509039"></a>

## PacketHandler::IncomingHigh

Source/Runtime/PacketHandlers/PacketHandler/Private/PacketHandler.cpp, строка 505 · function

```
void PacketHandler::IncomingHigh(FBitReader & Reader)
```

AST · строки 505–508

```
506 Пустое тело функции.
```

<a id="sym-1509040"></a>

## PacketHandler::OutgoingHigh

Source/Runtime/PacketHandlers/PacketHandler/Private/PacketHandler.cpp, строка 510 · function

```
void PacketHandler::OutgoingHigh(FBitWriter & Writer)
```

AST · строки 510–513

```
511 Пустое тело функции.
```

<a id="sym-1509041"></a>

## PacketHandler::GetEncryptionComponent

Source/Runtime/PacketHandlers/PacketHandler/Private/PacketHandler.cpp, строка 515 · function

```
TSharedPtr<FEncryptionComponent> PacketHandler::GetEncryptionComponent()
```

AST · строки 515–518

```
517 Возвращает EncryptionComponent
```

<a id="sym-1509042"></a>

## PacketHandler::GetComponentByName

Source/Runtime/PacketHandlers/PacketHandler/Private/PacketHandler.cpp, строка 520 · function

```
TSharedPtr<HandlerComponent> PacketHandler::GetComponentByName(FName ComponentName) const
```

AST · строки 520–531

```
522 Перебор — for (const TSharedPtr<HandlerComponent>& Component : HandlerComponents)
524   Если (Component.IsValid() && Component->GetName() == ComponentName)
526     Возвращает Component
530 Возвращает nullptr
```

<a id="sym-1509043"></a>

## PacketHandler::CountBytes

Source/Runtime/PacketHandlers/PacketHandler/Private/PacketHandler.cpp, строка 533 · function

```
void PacketHandler::CountBytes(FArchive & Ar) const
```

AST · строки 533–574

```
535 Вызывает Ar.CountBytes(sizeof(*this), sizeof(*this))
536 Вызывает OutgoingPacket.CountMemory(Ar)
537 Вызывает IncomingPacket.CountMemory(Ar)
539 Вызывает HandlerComponents.CountBytes(Ar)
540 Перебор — for (const TSharedPtr<HandlerComponent>& Component : HandlerComponents)
542   Если (HandlerComponent const * const LocalComponent = Component.Get())
544     Вызывает LocalComponent->CountBytes(Ar)
550 Вызывает BufferedPackets.CountBytes(Ar)
551 Перебор — for (BufferedPacket const * const LocalPacket : BufferedPackets)
553   Если (LocalPacket)
555     Вызывает LocalPacket->CountBytes(Ar)
563 Вызывает BufferedConnectionlessPackets.CountBytes(Ar)
564 Перебор — for (BufferedPacket const * const LocalPacket : BufferedConnectionlessPackets)
566   Если (LocalPacket)
568     Вызывает LocalPacket->CountBytes(Ar)
```

<a id="sym-1509044"></a>

## HandlerComponent::CountBytes

Source/Runtime/PacketHandlers/PacketHandler/Private/PacketHandler.cpp, строка 576 · function

```
void HandlerComponent::CountBytes(FArchive & Ar) const
```

AST · строки 576–579

```
578 Вызывает Ar.CountBytes(sizeof(*this), sizeof(*this))
```

<a id="sym-1509045"></a>

## PacketHandler::Incoming_Internal

Source/Runtime/PacketHandlers/PacketHandler/Private/PacketHandler.cpp, строка 581 · function

```
EIncomingResult PacketHandler::Incoming_Internal(FReceivedPacketView & PacketView)
```

AST · строки 581–762

```
583 Вызывает SCOPE_CYCLE_COUNTER(Stat_PacketHandler_Incoming_Internal)
585 Объявляет — EIncomingResult ReturnVal = EIncomingResult::Success;
586 Объявляет — FPacketDataView& DataView = PacketView.DataView;
587 Объявляет — int32 CountBits = DataView.NumBits();
589 Ветка препроцессора — #if !UE_BUILD_SHIPPING
590   Объявляет — uint32 SocketCRC = 0;
592   Если (UNLIKELY(!!GPacketHandlerCRCDump))
594     Записывает в SocketCRC значение FCrc::MemCrc32(DataView.GetData(), DataView.NumBytes())
598 Если (HandlerComponents.Num() > 0)
600   Объявляет — const uint8* DataPtr = DataView.GetData();
601   Объявляет — uint8 LastByte = (UNLIKELY(DataPtr == nullptr)) ? 0 : DataPtr[DataView.NumBytes() - 1];
603   Если (LastByte != 0)
605     Операция — CountBits--
607     Цикл с условием — while (!(LastByte & 0x80))
609       Обновляет LastByte операцией *= с 2
610       Операция — CountBits--
613   Иначе
615     Записывает в PacketView.DataView значение {nullptr, 0, ECountUnits::Bits}
616     Записывает в ReturnVal значение EIncomingResult::Error
618     Ветка препроцессора — #if !UE_BUILD_SHIPPING
619       Вызывает UE_CLOGF((DDoS == nullptr || !DDoS->CheckLogRestrictions()), PacketHandlerLog, Error, "PacketHandler parsing packet with zero's in last byte.")
625 Ветка препроцессора — #if !UE_BUILD_SHIPPING
626   Операция — struct FHandlerCRC { uint32 CRC; bool bHasAlignedCRC; bool bError; }
633   Объявляет — TArray<FHandlerCRC> HandlerCRCs;
634   Объявляет — uint32 NetConnectionCRC = 0;
637 Если (ReturnVal == EIncomingResult::Success)
639   Объявляет — FBitReader ProcessedPacketReader(DataView.GetMutableData(), CountBits);
640   Объявляет — FIncomingPacketRef PacketRef = {ProcessedPacketReader, PacketView.Address, PacketView.Traits};
642   Вызывает FPacketAudit::CheckStage(TEXT("PostPacketHandler"), ProcessedPacketReader)
644   Если (State == UE::Handler::State::Uninitialized)
646     Вызывает UpdateInitialState()
650   Цикл — for (int32 i=HandlerComponents.Num() - 1; i>=0; --i)
652     Объявляет — HandlerComponent& CurComponent = *HandlerComponents[i];
654     Ветка препроцессора — #if !UE_BUILD_SHIPPING
655       Если (UNLIKELY(!!GPacketHandlerCRCDump))
657         Если (ProcessedPacketReader.IsError())
659           Вызывает HandlerCRCs.Add({0, false, true})
661         Иначе
661           Если (ProcessedPacketReader.GetPosBits() == 0)
663             Вызывает HandlerCRCs.Add({FCrc::MemCrc32(ProcessedPacketReader.GetData(), IntCastLog<int32, int64>(ProcessedPacketReader.GetNumBytes())), true, false})
665           Иначе
667             Вызывает HandlerCRCs.Add({0, false, false})
672     Если (CurComponent.IsActive() && !ProcessedPacketReader.IsError() && ProcessedPacketReader.GetBitsLeft() > 0)
675       Если (ProcessedPacketReader.GetPosBits() != 0 && !CurComponent.CanReadUnaligned())
677         Вызывает RealignPacket(ProcessedPacketReader)
679         Ветка препроцессора — #if !UE_BUILD_SHIPPING
680           Если (UNLIKELY(!!GPacketHandlerCRCDump))
682             Объявляет — FHandlerCRC& CurCRC = HandlerCRCs[HandlerCRCs.Num() - 1];
684             Записывает в CurCRC.CRC значение FCrc::MemCrc32(ProcessedPacketReader.GetData(), IntCastLog<int32, int64>(ProcessedPacketReader.GetNumBytes()))
685             Записывает в CurCRC.bHasAlignedCRC значение true
690       Если (PacketView.Traits.bConnectionlessPacket)
692         Вызывает CurComponent.IncomingConnectionless(PacketRef)
694       Иначе
696         Вызывает NET_LIGHTWEIGHT_TIME_GUARD_BEGIN(Incoming, GPacketHandlerTimeguardThresholdMS)
698         Вызывает CurComponent.Incoming(PacketRef)
700         Вызывает NET_LIGHTWEIGHT_TIME_GUARD_END(Incoming, CurComponent.GetName().ToString())
705   Если (!ProcessedPacketReader.IsError())
707     Вызывает ReplaceIncomingPacket(ProcessedPacketReader)
709     Если (IncomingPacket.GetBitsLeft() > 0)
711       Вызывает FPacketAudit::CheckStage(TEXT("PrePacketHandler"), IncomingPacket, true)
713       Ветка препроцессора — #if !UE_BUILD_SHIPPING
714         Если (UNLIKELY(!!GPacketHandlerCRCDump))
716           Записывает в NetConnectionCRC значение FCrc::MemCrc32(IncomingPacket.GetData(), IntCastLog<int32, int64>(IncomingPacket.GetBytesLeft()))
721     Записывает в PacketView.DataView значение {IncomingPacket.GetData(), (int32)IncomingPacket.GetBitsLeft(), ECountUnits::Bits}
723   Иначе
725     Записывает в PacketView.DataView значение {nullptr, 0, ECountUnits::Bits}
726     Записывает в ReturnVal значение EIncomingResult::Error
730 Ветка препроцессора — #if !UE_BUILD_SHIPPING
731   Если (UNLIKELY(!!GPacketHandlerCRCDump))
733     Объявляет — TStringBuilder<2048> HandlerCRCStr;
735     Цикл — for (int32 i=HandlerCRCs.Num()-1; i>=0; i--)
737       Объявляет — FHandlerCRC& CurCRC = HandlerCRCs[i];
739       Вызывает HandlerCRCStr.Appendf(TEXT("%s%i: "), (i != HandlerCRCs.Num()-1 ? TEXT(", ") : TEXT("")), (HandlerCRCs.Num() - 1) - i)
741       Если (CurCRC.bError)
743         Операция — HandlerCRCStr << TEXT("Error")
745       Иначе
745         Если (!CurCRC.bHasAlignedCRC)
747           Операция — HandlerCRCStr << TEXT("Unaligned")
749         Иначе
751           Операция — HandlerCRCStr << FString::Printf(TEXT("%08X"), CurCRC.CRC)
755     Вызывает UE_LOGF(PacketHandlerLog, Log, "PacketHandler::Incoming: CRC Dump: NetConnection: %ls, Component: %ls, Socket: %08X", (ReturnVal == EIncomingResult::Success ? *FString::Printf(TEXT("%08X"), NetConnectionCRC) : TEXT("Error")), *HandlerCRCStr, SocketCRC)
761 Возвращает ReturnVal
```

<a id="sym-1509046"></a>

## PacketHandler::Outgoing_Internal

Source/Runtime/PacketHandlers/PacketHandler/Private/PacketHandler.cpp, строка 764 · function

```
const ProcessedPacket PacketHandler::Outgoing_Internal(uint8 * Packet,int32 CountBits,FOutPacketTraits & Traits,bool bConnectionless,const TSharedPtr<const FInternetAddr> & Address)
```

AST с фрагментами · строки 764–934

```
766 Вызывает SCOPE_CYCLE_COUNTER(Stat_PacketHandler_Outgoing_Internal)
768 Объявляет — ProcessedPacket ReturnVal;
770 Ветка препроцессора — #if !UE_BUILD_SHIPPING
771   Объявляет — uint32 NetConnectionCRC = 0;
773   Операция — struct FHandlerCRC { uint32 CRC; bool bError; }
779   Объявляет — TArray<FHandlerCRC> HandlerCRCs;
781   Если (UNLIKELY(!!GPacketHandlerCRCDump))
783     Записывает в NetConnectionCRC значение FCrc::MemCrc32(Packet, FMath::DivideAndRoundUp(CountBits, 8))
787 Если (!bRawSend)
789   Вызывает OutgoingPacket.Reset()
791   Если (State == UE::Handler::State::Uninitialized)
793     Вызывает UpdateInitialState()
797   Если (State == UE::Handler::State::Initialized)
799     Вызывает OutgoingPacket.SerializeBits(Packet, CountBits)
801     Вызывает FPacketAudit::AddStage(TEXT("PrePacketHandler"), OutgoingPacket, true)
803     Цикл — for (int32 i=0; i<HandlerComponents.Num() && !OutgoingPacket.IsError(); ++i)
805       Объявляет — HandlerComponent& CurComponent = *HandlerComponents[i];
807       Если (CurComponent.IsActive())
809         Если (OutgoingPacket.GetNumBits() <= CurComponent.MaxOutgoingBits)
811           Если (bConnectionless)
813             Вызывает CurComponent.OutgoingConnectionless(Address, OutgoingPacket, Traits)
815           Иначе
817             Вызывает NET_LIGHTWEIGHT_TIME_GUARD_BEGIN(Outgoing, GPacketHandlerTimeguardThresholdMS)
819             Вызывает CurComponent.Outgoing(OutgoingPacket, Traits)
821             Вызывает NET_LIGHTWEIGHT_TIME_GUARD_END(Outgoing, CurComponent.GetName().ToString())
824         Иначе
826           Вызывает OutgoingPacket.SetError()
828           Вызывает UE_LOG(PacketHandlerLog, Error, TEXT("Packet exceeded HandlerComponents 'MaxOutgoingBits' value: %" INT64_FMT " vs %i"), OutgoingPacket.GetNumBits(), CurComponent.MaxOutgoingBits)
831           Выходит из ближайшего цикла или switch — break;
835       Ветка препроцессора — #if !UE_BUILD_SHIPPING
836         Если (UNLIKELY(!!GPacketHandlerCRCDump))
838           Если (OutgoingPacket.IsError())
840             Вызывает HandlerCRCs.Add({0, true})
842           Иначе
844             Вызывает HandlerCRCs.Add({FCrc::MemCrc32(OutgoingPacket.GetData(), IntCastLog<int32, int64>(OutgoingPacket.GetNumBytes())), false})
851     Если (HandlerComponents.Num() > 0 && OutgoingPacket.GetNumBits() > 0)
853       Вызывает FPacketAudit::AddStage(TEXT("PostPacketHandler"), OutgoingPacket)
855       Вызывает OutgoingPacket.WriteBit(1)
858     Если (!bConnectionless && ReliabilityComponent.IsValid() && OutgoingPacket.GetNumBits() > 0)
860       Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS // Let the reliability handler know about all processed packets, so it can record them for resending if needed ReliabilityComponent->QueuePacketForResending(OutgoingPacket.GetData(), IntCastLog<int32, int64>(OutgoingPacket.GetNumBits()), Traits);
863       Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
867   Иначе
867     Если (State == UE::Handler::State::InitializingComponents && CountBits > 0)
869       Если (bConnectionless)
871         Вызывает BufferedConnectionlessPackets.Add(new BufferedPacket(Address, Packet, CountBits, Traits))
873       Иначе
875         Вызывает BufferedPackets.Add(new BufferedPacket(Packet, CountBits, Traits))
878       Записывает в Packet значение nullptr
879       Записывает в CountBits значение 0
882   Если (!OutgoingPacket.IsError())
884     Записывает в ReturnVal значение {OutgoingPacket.GetData(), (int32)OutgoingPacket.GetNumBits()}
886   Иначе
888     Записывает в ReturnVal значение {nullptr, 0, true}
891 Иначе
893   Записывает в ReturnVal значение {Packet, CountBits}
896 Ветка препроцессора — #if !UE_BUILD_SHIPPING
897   Если (UNLIKELY(!!GPacketHandlerCRCDump))
899     Объявляет — TStringBuilder<2048> HandlerCRCStr;
901     Цикл — for (int32 i=0; i<HandlerCRCs.Num(); i++)
903       Объявляет — FHandlerCRC& CurCRC = HandlerCRCs[i];
905       Вызывает HandlerCRCStr.Appendf(TEXT("%s%i: "), (i > 0 ? TEXT(", ") : TEXT("")), i)
907       Если (CurCRC.bError)
909         Операция — HandlerCRCStr << TEXT("Error")
911       Иначе
913         Вызывает HandlerCRCStr.Appendf(TEXT("%08X"), CurCRC.CRC)
917     Объявляет — TStringBuilder<32> SocketCRCStr;
919     Если (ReturnVal.bError)
921       Операция — SocketCRCStr << TEXT("Error")
923     Иначе
925       Вызывает SocketCRCStr.Appendf(TEXT("%08X"), FCrc::MemCrc32(ReturnVal.Data, FMath::DivideAndRoundUp(ReturnVal.CountBits, 8)))
928     Вызывает UE_LOGF(PacketHandlerLog, Log, "PacketHandler::Outgoing: CRC Dump: NetConnection: %08X, Component: %ls, Socket: %ls", NetConnectionCRC, *HandlerCRCStr, *SocketCRCStr)
933 Возвращает ReturnVal
```

<a id="sym-1509047"></a>

## PacketHandler::CanRunHandlerComponentsOnParallelOutgoingConnections

Source/Runtime/PacketHandlers/PacketHandler/Private/PacketHandler.cpp, строка 936 · function

```
bool PacketHandler::CanRunHandlerComponentsOnParallelOutgoingConnections()
```

AST · строки 936–949

```
938 Объявляет — bool bCanRunInParallel = true;
939 Цикл — for (int32 i = 0; i < HandlerComponents.Num(); ++i)
941   Если (HandlerComponents[i])
943     Объявляет — HandlerComponent& CurComponent = *HandlerComponents[i];
944     Обновляет bCanRunInParallel операцией &= с CurComponent.SupportsParallelConnectionOutgoing()
948 Возвращает bCanRunInParallel
```

<a id="sym-1509048"></a>

## PacketHandler::LogHandlerComponentList

Source/Runtime/PacketHandlers/PacketHandler/Private/PacketHandler.cpp, строка 951 · function

```
void PacketHandler::LogHandlerComponentList()
```

AST · строки 951–962

```
953 Цикл — for (int32 i = 0; i < HandlerComponents.Num(); ++i)
955   Если (HandlerComponents[i])
957     Объявляет — HandlerComponent& CurComponent = *HandlerComponents[i];
959     Вызывает UE_LOGF(PacketHandlerLog, Log, "Handler: %ls SupportsParallel: %ls", *CurComponent.GetName().ToString(), CurComponent.SupportsParallelConnectionOutgoing() ? TEXT("TRUE") : TEXT("FALSE"))
```

<a id="sym-1509049"></a>

## PacketHandler::ReplaceIncomingPacket

Source/Runtime/PacketHandlers/PacketHandler/Private/PacketHandler.cpp, строка 964 · function

```
void PacketHandler::ReplaceIncomingPacket(FBitReader & ReplacementPacket)
```

AST · строки 964–982

```
966 Если (ReplacementPacket.GetPosBits() == 0 || ReplacementPacket.GetBitsLeft() == 0)
968   Записывает в IncomingPacket значение MoveTemp(ReplacementPacket)
970 Иначе
973   Объявляет — TArray<uint8> TempPacketData;
974   Вызывает TempPacketData.AddUninitialized(IntCastLog<int32, int64>(ReplacementPacket.GetBytesLeft()))
975   Записывает в TempPacketData[TempPacketData.Num()-1] значение 0
977   Объявляет — int64 NewPacketSizeBits = ReplacementPacket.GetBitsLeft();
979   Вызывает ReplacementPacket.SerializeBits(TempPacketData.GetData(), NewPacketSizeBits)
980   Вызывает IncomingPacket.SetData(MoveTemp(TempPacketData), NewPacketSizeBits)
```

<a id="sym-1509050"></a>

## PacketHandler::RealignPacket

Source/Runtime/PacketHandlers/PacketHandler/Private/PacketHandler.cpp, строка 984 · function

```
void PacketHandler::RealignPacket(FBitReader & Packet)
```

AST · строки 984–1001

```
986 Если (Packet.GetPosBits() != 0)
988   Объявляет — const int32 BitsLeft = IntCastLog<int32, int64>(Packet.GetBitsLeft());
990   Если (BitsLeft > 0)
993     Объявляет — TArray<uint8> TempPacketData;
994     Вызывает TempPacketData.AddUninitialized(IntCastLog<int32, int64>(Packet.GetBytesLeft()))
995     Записывает в TempPacketData[TempPacketData.Num()-1] значение 0
997     Вызывает Packet.SerializeBits(TempPacketData.GetData(), BitsLeft)
998     Вызывает Packet.SetData(MoveTemp(TempPacketData), BitsLeft)
```

<a id="sym-1509051"></a>

## PacketHandler::SendHandlerPacket

Source/Runtime/PacketHandlers/PacketHandler/Private/PacketHandler.cpp, строка 1003 · function

```
void PacketHandler::SendHandlerPacket(HandlerComponent * InComponent,FBitWriter & Writer,FOutPacketTraits & Traits)
```

AST с фрагментами · строки 1003–1076

```
1008 Вызывает check(State != UE::Handler::State::Uninitialized)
1010 Если (LowLevelSendDel.IsBound())
1012   Объявляет — bool bEncounteredComponent = false;
1014   Цикл — for (int32 i=0; i<HandlerComponents.Num() && !Writer.IsError(); ++i)
1016     Объявляет — HandlerComponent& CurComponent = *HandlerComponents[i];
1019     Если (!bEncounteredComponent)
1021       Если (&CurComponent == InComponent)
1023         Записывает в bEncounteredComponent значение true
1026       Переходит к следующей итерации — continue;
1029     Если (CurComponent.IsActive())
1031       Если (Writer.GetNumBits() <= CurComponent.MaxOutgoingBits)
1033         Вызывает CurComponent.Outgoing(Writer, Traits)
1035       Иначе
1037         Вызывает Writer.SetError()
1039         Вызывает UE_LOG(PacketHandlerLog, Error, TEXT("Handler packet exceeded HandlerComponents 'MaxOutgoingBits' value: %" INT64_FMT " vs %i"), Writer.GetNumBits(), CurComponent.MaxOutgoingBits)
1042         Выходит из ближайшего цикла или switch — break;
1047   Если (!Writer.IsError() && Writer.GetNumBits() > 0)
1049     Вызывает FPacketAudit::AddStage(TEXT("PostPacketHandler"), Writer)
1052     Вызывает Writer.WriteBit(1)
1054     Если (ReliabilityComponent.IsValid())
1056       Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS // Let the reliability handler know about all processed packets, so it can record them for resending if needed ReliabilityComponent->QueueHandlerPacketForResending(InComponent, Writer.GetData(), IntCastLog<int32, int64>(Writer.GetNumBits()), Traits);
1059       Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
1063     Объявляет — bool bOldRawSend = bRawSend;
1065     Записывает в bRawSend значение true
1067     Вызывает LowLevelSendDel.ExecuteIfBound(Writer.GetData(), IntCastLog<int32, int64>(Writer.GetNumBits()), Traits)
1069     Записывает в bRawSend значение bOldRawSend
1072 Иначе
1074   Вызывает LowLevelFatalError(TEXT("Called SendHandlerPacket when no LowLevelSend delegate is bound"))
```

<a id="sym-1509052"></a>

## PacketHandler::SetState

Source/Runtime/PacketHandlers/PacketHandler/Private/PacketHandler.cpp, строка 1078 · function

```
void PacketHandler::SetState(UE::Handler::State InState)
```

AST · строки 1078–1088

```
1080 Если (InState == State)
1082   Вызывает LowLevelFatalError(TEXT("Set new Packet Processor State to the state it is currently in."))
1084 Иначе
1086   Записывает в State значение InState
```

<a id="sym-1509053"></a>

## PacketHandler::UpdateInitialState

Source/Runtime/PacketHandlers/PacketHandler/Private/PacketHandler.cpp, строка 1090 · function

```
void PacketHandler::UpdateInitialState()
```

AST · строки 1090–1103

```
1092 Если (State == UE::Handler::State::Uninitialized)
1094   Если (HandlerComponents.Num() > 0)
1096     Вызывает InitializeComponents()
1098   Иначе
1100     Вызывает HandlerInitialized()
```

<a id="sym-1509054"></a>

## PacketHandler::HandlerInitialized

Source/Runtime/PacketHandlers/PacketHandler/Private/PacketHandler.cpp, строка 1105 · function

```
void PacketHandler::HandlerInitialized()
```

AST · строки 1105–1150

```
1108 Если (!ReliabilityComponent.IsValid())
1110   Перебор — for(const TSharedPtr<HandlerComponent>& Component : HandlerComponents)
1112     Если (Component.IsValid() && Component->RequiresReliability())
1116       Ветка препроцессора — #if UE_BUILD_SHIPPING
1117         Вызывает UE_LOGF(PacketHandlerLog, Fatal, "Some HandlerComponents require bEnableReliability!!!")
1118         Ветка препроцессора — #else
1119           Вызывает UE_LOGF(PacketHandlerLog, Warning, "Some HandlerComponents require bEnableReliability!!!")
1122       Выходит из ближайшего цикла или switch — break;
1128 Цикл — for (int32 i=0; i<BufferedPackets.Num(); ++i)
1130   Вызывает QueuedPackets.Enqueue(BufferedPackets[i])
1131   Записывает в BufferedPackets[i] значение nullptr
1134 Вызывает BufferedPackets.Empty()
1136 Цикл — for (int32 i=0; i<BufferedConnectionlessPackets.Num(); ++i)
1138   Вызывает QueuedConnectionlessPackets.Enqueue(BufferedConnectionlessPackets[i])
1139   Записывает в BufferedConnectionlessPackets[i] значение nullptr
1142 Вызывает BufferedConnectionlessPackets.Empty()
1144 Вызывает SetState(UE::Handler::State::Initialized)
1146 Если (bBeganHandshaking)
1148   Вызывает HandshakeCompleteDel.ExecuteIfBound()
```

<a id="sym-1509055"></a>

## PacketHandler::HandlerComponentInitialized

Source/Runtime/PacketHandlers/PacketHandler/Private/PacketHandler.cpp, строка 1152 · function

```
void PacketHandler::HandlerComponentInitialized(HandlerComponent * InComponent)
```

AST · строки 1152–1192

```
1155 Если (State != UE::Handler::State::Initialized)
1157   Объявляет — bool bAllInitialized = true;
1158   Объявляет — bool bEncounteredComponent = false;
1159   Объявляет — bool bPassedHandshakeNotify = false;
1161   Цикл — for (int32 i=HandlerComponents.Num() - 1; i>=0; --i)
1163     Объявляет — HandlerComponent& CurComponent = *HandlerComponents[i];
1165     Если (!CurComponent.IsInitialized())
1167       Записывает в bAllInitialized значение false
1170     Если (bEncounteredComponent)
1174       Если (bBeganHandshaking && !CurComponent.IsInitialized() && InComponent->RequiresHandshake() && !bPassedHandshakeNotify && CurComponent.RequiresHandshake())
1177         Вызывает CurComponent.NotifyHandshakeBegin()
1178         Записывает в bPassedHandshakeNotify значение true
1181     Иначе
1183       Записывает в bEncounteredComponent значение &CurComponent == InComponent
1187   Если (bAllInitialized)
1189     Вызывает HandlerInitialized()
```

<a id="sym-1509056"></a>

## PacketHandler::DoesAnyProfileHaveComponent

Source/Runtime/PacketHandlers/PacketHandler/Private/PacketHandler.cpp, строка 1194 · function

```
bool PacketHandler::DoesAnyProfileHaveComponent(const FString & InComponentName)
```

AST · строки 1194–1210

```
1196 Объявляет — TArray<FString> ProfileSectionNames;
1197 Если (GConfig->GetPerObjectConfigSections(GEngineIni, TEXT("PacketHandlerProfileConfig"), ProfileSectionNames))
1199   Перебор — for (const FString& CurProfileSection : ProfileSectionNames)
1201     Объявляет — FName CurNetDriver(*CurProfileSection.Left(CurProfileSection.Find(TEXT(" "))));
1202     Если (DoesProfileHaveComponent(CurNetDriver, InComponentName))
1204       Возвращает true
1209 Возвращает false
```

<a id="sym-1509057"></a>

## PacketHandler::DoesProfileHaveComponent

Source/Runtime/PacketHandlers/PacketHandler/Private/PacketHandler.cpp, строка 1212 · function

```
bool PacketHandler::DoesProfileHaveComponent(const FName InNetDriverName,const FString & InComponentName)
```

AST · строки 1212–1226

```
1214 Объявляет — TArray<FString> Components;
1215 Объявляет — FString DriverProfileCategory = FString::Printf(TEXT("%s PacketHandlerProfileConfig"), *InNetDriverName.GetPlainNameString());
1216 Вызывает GConfig->GetArray(*DriverProfileCategory, TEXT("Components"), Components, GEngineIni)
1218 Перебор — for (const FString& Component : Components)
1220   Если (Component.Contains(InComponentName, ESearchCase::CaseSensitive))
1222     Возвращает true
1225 Возвращает false
```

<a id="sym-1509058"></a>

## PacketHandler::GetQueuedPacket

Source/Runtime/PacketHandlers/PacketHandler/Private/PacketHandler.cpp, строка 1228 · function

```
BufferedPacket * PacketHandler::GetQueuedPacket()
```

AST · строки 1228–1235

```
1230 Объявляет — BufferedPacket* QueuedPacket = nullptr;
1232 Вызывает QueuedPackets.Dequeue(QueuedPacket)
1234 Возвращает QueuedPacket
```

<a id="sym-1509059"></a>

## PacketHandler::GetQueuedRawPacket

Source/Runtime/PacketHandlers/PacketHandler/Private/PacketHandler.cpp, строка 1237 · function

```
BufferedPacket * PacketHandler::GetQueuedRawPacket()
```

AST · строки 1237–1244

```
1239 Объявляет — BufferedPacket* QueuedPacket = nullptr;
1241 Вызывает QueuedRawPackets.Dequeue(QueuedPacket)
1243 Возвращает QueuedPacket
```

<a id="sym-1509060"></a>

## PacketHandler::GetQueuedConnectionlessPacket

Source/Runtime/PacketHandlers/PacketHandler/Private/PacketHandler.cpp, строка 1246 · function

```
BufferedPacket * PacketHandler::GetQueuedConnectionlessPacket()
```

AST · строки 1246–1253

```
1248 Объявляет — BufferedPacket* QueuedConnectionlessPacket = nullptr;
1250 Вызывает QueuedConnectionlessPackets.Dequeue(QueuedConnectionlessPacket)
1252 Возвращает QueuedConnectionlessPacket
```

<a id="sym-1509061"></a>

## PacketHandler::GetTotalReservedPacketBits

Source/Runtime/PacketHandlers/PacketHandler/Private/PacketHandler.cpp, строка 1255 · function

```
int32 PacketHandler::GetTotalReservedPacketBits()
```

AST · строки 1255–1288

```
1257 Объявляет — int32 ReturnVal = 0;
1258 Объявляет — uint32 CurMaxOutgoingBits = MaxPacketBits;
1260 Цикл — for (int32 i=HandlerComponents.Num()-1; i>=0; i--)
1262   Объявляет — HandlerComponent* CurComponent = HandlerComponents[i].Get();
1263   Объявляет — int32 CurReservedBits = CurComponent->GetReservedPacketBits();
1266   Если (CurReservedBits == -1)
1268     Вызывает LowLevelFatalError(TEXT("Handler returned invalid 'GetReservedPacketBits' value."))
1269     Переходит к следующей итерации — continue;
1274   Записывает в CurComponent->MaxOutgoingBits значение CurMaxOutgoingBits
1275   Обновляет CurMaxOutgoingBits операцией -= с CurReservedBits
1277   Обновляет ReturnVal операцией += с CurReservedBits
1282 Если (HandlerComponents.Num() > 0)
1284   Операция — ReturnVal++
1287 Возвращает ReturnVal
```

<a id="sym-1509062"></a>

## HandlerComponent::HandlerComponent

Source/Runtime/PacketHandlers/PacketHandler/Private/PacketHandler.cpp, строка 1295 · function

```
HandlerComponent::HandlerComponent()
```

AST · строки 1295–1304

```
1296 Инициализирует — : Handler(nullptr) , State(UE::Handler::Component::State::UnInitialized) , MaxOutgoingBits(0) , bRequiresHandshake(false) , bRequiresReliability(false) , bActive(false) , bInitialized(false)
1303 Пустое тело функции.
```

<a id="sym-1509063"></a>

## HandlerComponent::HandlerComponent

Source/Runtime/PacketHandlers/PacketHandler/Private/PacketHandler.cpp, строка 1306 · function

```
HandlerComponent::HandlerComponent(FName InName)
```

AST · строки 1306–1316

```
1307 Инициализирует — : Handler(nullptr) , State(UE::Handler::Component::State::UnInitialized) , MaxOutgoingBits(0) , bRequiresHandshake(false) , bRequiresReliability(false) , bActive(false) , bInitialized(false) , Name(InName)
1315 Пустое тело функции.
```

<a id="sym-1509064"></a>

## HandlerComponent::~HandlerComponent

Source/Runtime/PacketHandlers/PacketHandler/Private/PacketHandler.cpp, строка 1318 · prototype

```
HandlerComponent::~HandlerComponent()
```

Явное объявление · строки 1318–1318

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1509065"></a>

## HandlerComponent::IsActive

Source/Runtime/PacketHandlers/PacketHandler/Private/PacketHandler.cpp, строка 1321 · function

```
bool HandlerComponent::IsActive() const
```

AST · строки 1321–1324

```
1323 Возвращает bActive
```

<a id="sym-1509066"></a>

## HandlerComponent::SetActive

Source/Runtime/PacketHandlers/PacketHandler/Private/PacketHandler.cpp, строка 1326 · function

```
void HandlerComponent::SetActive(bool Active)
```

Выполняет присваивание bActive из Active. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1326–1329

```
1328 Записывает в bActive значение Active
```

<a id="sym-1509067"></a>

## HandlerComponent::SetState

Source/Runtime/PacketHandlers/PacketHandler/Private/PacketHandler.cpp, строка 1331 · function

```
void HandlerComponent::SetState(UE::Handler::Component::State InState)
```

Выполняет присваивание State из InState. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1331–1334

```
1333 Записывает в State значение InState
```

<a id="sym-1509068"></a>

## HandlerComponent::Initialized

Source/Runtime/PacketHandlers/PacketHandler/Private/PacketHandler.cpp, строка 1336 · function

```
void HandlerComponent::Initialized()
```

AST · строки 1336–1340

```
1338 Записывает в bInitialized значение true
1339 Вызывает Handler->HandlerComponentInitialized(this)
```

<a id="sym-1509069"></a>

## HandlerComponent::IsInitialized

Source/Runtime/PacketHandlers/PacketHandler/Private/PacketHandler.cpp, строка 1342 · function

```
bool HandlerComponent::IsInitialized() const
```

AST · строки 1342–1345

```
1344 Возвращает bInitialized
```

<a id="sym-1509070"></a>

## FPacketHandlerComponentModuleInterface::StartupModule

Source/Runtime/PacketHandlers/PacketHandler/Private/PacketHandler.cpp, строка 1350 · function

```
void FPacketHandlerComponentModuleInterface::StartupModule()
```

Передаёт управление FPacketAudit::Init без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1350–1353

```
1352 Вызывает FPacketAudit::Init()
```

<a id="sym-1509071"></a>

## FPacketHandlerComponentModuleInterface::ShutdownModule

Source/Runtime/PacketHandlers/PacketHandler/Private/PacketHandler.cpp, строка 1355 · function

```
void FPacketHandlerComponentModuleInterface::ShutdownModule()
```

Передаёт управление FPacketAudit::Destruct без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1355–1358

```
1357 Вызывает FPacketAudit::Destruct()
```

<a id="sym-1509072"></a>

## UPacketHandlerProfileConfig::UPacketHandlerProfileConfig

Source/Runtime/PacketHandlers/PacketHandler/Private/PacketHandlerProfileConfig.cpp, строка 7 · function

```
UPacketHandlerProfileConfig::UPacketHandlerProfileConfig(const FObjectInitializer & ObjectInitializer)
```

AST · строки 7–10

```
8 Инициализирует — : Super(ObjectInitializer)
9 Пустое тело функции.
```

<a id="sym-1509073"></a>

## FEncryptionComponent::FEncryptionComponent

Source/Runtime/PacketHandlers/PacketHandler/Public/EncryptionComponent.h, строка 19 · function

```
FEncryptionComponent::FEncryptionComponent(FName InName)
```

AST · строки 19–19

```
19 Инициализирует — : HandlerComponent(InName)
19 Пустое тело функции.
```

<a id="sym-1509074"></a>

## FEncryptionComponent::EnableEncryption

Source/Runtime/PacketHandlers/PacketHandler/Public/EncryptionComponent.h, строка 24 · prototype

```
void FEncryptionComponent::EnableEncryption()
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1509075"></a>

## FEncryptionComponent::DisableEncryption

Source/Runtime/PacketHandlers/PacketHandler/Public/EncryptionComponent.h, строка 29 · prototype

```
void FEncryptionComponent::DisableEncryption()
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1509076"></a>

## FEncryptionComponent::IsEncryptionEnabled

Source/Runtime/PacketHandlers/PacketHandler/Public/EncryptionComponent.h, строка 34 · prototype

```
bool FEncryptionComponent::IsEncryptionEnabled() const
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1509077"></a>

## FEncryptionComponent::SetEncryptionKey

Source/Runtime/PacketHandlers/PacketHandler/Public/EncryptionComponent.h, строка 41 · function

```
void FEncryptionComponent::SetEncryptionKey(TArrayView<const uint8> Key)
```

AST · строки 41–46

```
43 Объявляет — FEncryptionData EncryptionData;
44 Вызывает EncryptionData.Key.Append(Key.GetData(), Key.Num())
45 Вызывает SetEncryptionData(EncryptionData)
```

<a id="sym-1509078"></a>

## FEncryptionComponent::SetEncryptionData

Source/Runtime/PacketHandlers/PacketHandler/Public/EncryptionComponent.h, строка 51 · prototype

```
void FEncryptionComponent::SetEncryptionData(const FEncryptionData & EncryptionData)
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1509079"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/PacketHandlers/PacketHandler/Public/PacketHandler.h, строка 26 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(PacketHandlerLog,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1509080"></a>

## UE::Net::SetDiscardTimeguardMeasurement

Source/Runtime/PacketHandlers/PacketHandler/Public/PacketHandler.h, строка 47 · prototype

```
void UE::Net::SetDiscardTimeguardMeasurement(const bool bShouldDiscard)
```

[Разбор связанной реализации](symbols-1510.md#sym-1509020)

Комментарий исходника

```
bShouldDiscard=true will prevent the log warning from firing when calling NET_LIGHTWEIGHT_TIME_GUARD_END
If called in a parallel thread, this will only apply to the current thread of execution
```

<a id="sym-1509081"></a>

## UE::Net::GetDiscardTimeguardMeasurement

Source/Runtime/PacketHandlers/PacketHandler/Public/PacketHandler.h, строка 48 · prototype

```
bool UE::Net::GetDiscardTimeguardMeasurement()
```

[Разбор связанной реализации](symbols-1510.md#sym-1509021)

<a id="sym-1509082"></a>

## DECLARE_DELEGATE_ThreeParams

Source/Runtime/PacketHandlers/PacketHandler/Public/PacketHandler.h, строка 58 · prototype

```
DECLARE_DELEGATE_ThreeParams(FPacketHandlerLowLevelSendTraits,void *,int32,FOutPacketTraits &)
```

Явное объявление · строки 58–58

```
Объявляет одноадресный делегат. Аргументы объявления — (FPacketHandlerLowLevelSendTraits,void *,int32,FOutPacketTraits &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:66  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1509083"></a>

## DECLARE_DELEGATE_ThreeParams

Source/Runtime/PacketHandlers/PacketHandler/Public/PacketHandler.h, строка 60 · prototype

```
DECLARE_DELEGATE_ThreeParams(FPacketHandlerLowLevelSend,void *,int32,int32)
```

Явное объявление · строки 60–60

```
Объявляет одноадресный делегат. Аргументы объявления — (FPacketHandlerLowLevelSend,void *,int32,int32). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:66  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1509084"></a>

## DECLARE_DELEGATE_OneParam

Source/Runtime/PacketHandlers/PacketHandler/Public/PacketHandler.h, строка 63 · prototype

```
DECLARE_DELEGATE_OneParam(FPacketHandlerAddComponentByNameDelegate,TArray<FString> &)
```

Явное объявление · строки 63–63

```
Объявляет одноадресный делегат. Аргументы объявления — (FPacketHandlerAddComponentByNameDelegate,TArray<FString> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1509085"></a>

## DECLARE_DELEGATE_OneParam

Source/Runtime/PacketHandlers/PacketHandler/Public/PacketHandler.h, строка 64 · prototype

```
DECLARE_DELEGATE_OneParam(FPacketHandlerAddComponentDelegate,TArray<TSharedPtr<HandlerComponent>> &)
```

Явное объявление · строки 64–64

```
Объявляет одноадресный делегат. Аргументы объявления — (FPacketHandlerAddComponentDelegate,TArray<TSharedPtr<HandlerComponent>> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1509086"></a>

## DECLARE_DELEGATE_OneParam

Source/Runtime/PacketHandlers/PacketHandler/Public/PacketHandler.h, строка 71 · prototype

```
DECLARE_DELEGATE_OneParam(FPacketHandlerNotifyAddHandler,TSharedPtr<HandlerComponent> &)
```

Явное объявление · строки 71–71

```
Объявляет одноадресный делегат. Аргументы объявления — (FPacketHandlerNotifyAddHandler,TSharedPtr<HandlerComponent> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1509087"></a>

## DECLARE_DELEGATE

Source/Runtime/PacketHandlers/PacketHandler/Public/PacketHandler.h, строка 76 · prototype

```
DECLARE_DELEGATE(FPacketHandlerHandshakeComplete)
```

Явное объявление · строки 76–76

```
Объявляет одноадресный делегат. Аргументы объявления — (FPacketHandlerHandshakeComplete). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-1509088"></a>

## ProcessedPacket::ProcessedPacket

Source/Runtime/PacketHandlers/PacketHandler/Public/PacketHandler.h, строка 137 · function

```
ProcessedPacket::ProcessedPacket()
```

AST · строки 137–142

```
138 Инициализирует — : Data() , CountBits(0) , bError(false)
141 Пустое тело функции.
```

<a id="sym-1509089"></a>

## ProcessedPacket::ProcessedPacket

Source/Runtime/PacketHandlers/PacketHandler/Public/PacketHandler.h, строка 147 · function

```
ProcessedPacket::ProcessedPacket(uint8 * InData,int32 InCountBits,bool bInError=false)
```

AST · строки 147–152

```
148 Инициализирует — : Data(InData) , CountBits(InCountBits) , bError(bInError)
151 Пустое тело функции.
```

<a id="sym-1509090"></a>

## BufferedPacket::BufferedPacket

Source/Runtime/PacketHandlers/PacketHandler/Public/PacketHandler.h, строка 185 · function

```
BufferedPacket::BufferedPacket()
```

AST · строки 185–194

```
186 Инициализирует — : Data(nullptr) , CountBits(0) , Traits() , ResendTime(0.0) , Id(0) , Address(nullptr) , FromComponent(nullptr)
193 Пустое тело функции.
```

<a id="sym-1509091"></a>

## BufferedPacket::BufferedPacket

Source/Runtime/PacketHandlers/PacketHandler/Public/PacketHandler.h, строка 197 · function

```
BufferedPacket::BufferedPacket(uint8 * InCopyData,uint32 InCountBits,FOutPacketTraits & InTraits,double InResendTime=0.0,uint32 InId=0)
```

AST · строки 197–209

```
198 Инициализирует — : CountBits(InCountBits) , Traits(InTraits) , ResendTime(InResendTime) , Id(InId) , Address(nullptr) , FromComponent(nullptr)
205 Вызывает check(InCopyData != nullptr)
207 Записывает в Data значение new uint8[FMath::DivideAndRoundUp(InCountBits, 8u)]
208 Вызывает FMemory::Memcpy(Data, InCopyData, FMath::DivideAndRoundUp(InCountBits, 8u))
```

<a id="sym-1509092"></a>

## BufferedPacket::BufferedPacket

Source/Runtime/PacketHandlers/PacketHandler/Public/PacketHandler.h, строка 211 · function

```
BufferedPacket::BufferedPacket(TSharedPtr<const FInternetAddr> InAddress,uint8 * InCopyData,uint32 InCountBits,FOutPacketTraits & InTraits,double InResendTime=0.0,uint32 InId=0)
```

AST · строки 211–215

```
212 Инициализирует — : BufferedPacket(InCopyData, InCountBits, InTraits, InResendTime, InId)
214 Записывает в Address значение InAddress
```

<a id="sym-1509093"></a>

## BufferedPacket::~BufferedPacket

Source/Runtime/PacketHandlers/PacketHandler/Public/PacketHandler.h, строка 220 · prototype

```
BufferedPacket::~BufferedPacket()
```

[Разбор связанной реализации](symbols-1510.md#sym-1509025)

Комментарий исходника

```
Base destructor
```

<a id="sym-1509094"></a>

## BufferedPacket::CountBytes

Source/Runtime/PacketHandlers/PacketHandler/Public/PacketHandler.h, строка 222 · function

```
void BufferedPacket::CountBytes(FArchive & Ar) const
```

AST · строки 222–226

```
224 Вызывает Ar.CountBytes(sizeof(*this), sizeof(*this))
225 Вызывает Ar.CountBytes(FMath::DivideAndRoundUp(CountBits, 8u), FMath::DivideAndRoundUp(CountBits, 8u))
```

<a id="sym-1509095"></a>

## PacketHandler::PacketHandler

Source/Runtime/PacketHandlers/PacketHandler/Public/PacketHandler.h, строка 263 · prototype

```
PacketHandler::PacketHandler(FDDoSDetection * InDDoS=nullptr)
```

[Разбор связанной реализации](symbols-1510.md#sym-1509026)

Комментарий исходника

```
Base constructor

@param InDDoS			Reference to the owning net drivers DDoS detection handler
```

<a id="sym-1509096"></a>

## PacketHandler::Initialize

Source/Runtime/PacketHandlers/PacketHandler/Public/PacketHandler.h, строка 275 · prototype

```
void PacketHandler::Initialize(UE::Handler::Mode Mode,uint32 InMaxPacketBits,bool bConnectionlessOnly=false,TSharedPtr<class IAnalyticsProvider> InProvider=nullptr,FDDoSDetection * InDDoS=nullptr,FName InDriverProfile=NAME_None)
```

[Разбор связанной реализации](symbols-1510.md#sym-1509030)

Комментарий исходника

```
Handles initialization of manager

@param Mode					The mode the manager should be initialized in
@param InMaxPacketBits		The maximum supported packet size
@param bConnectionlessOnly	Whether or not this is a connectionless-only manager (ignores .ini components)
@param InProvider			The analytics provider
@param InDDoS				Reference to the owning net drivers DDoS detection handler
@param InDriverProfile		The PacketHandler configuration profile to use
```

<a id="sym-1509097"></a>

## PacketHandler::InitializeDelegates

Source/Runtime/PacketHandlers/PacketHandler/Public/PacketHandler.h, строка 284 · prototype

```
void PacketHandler::InitializeDelegates(FPacketHandlerLowLevelSendTraits InLowLevelSendDel,FPacketHandlerNotifyAddHandler InAddHandlerDel=FPacketHandlerNotifyAddHandler ())
```

[Разбор связанной реализации](symbols-1510.md#sym-1509031)

Комментарий исходника

```
Used for external initialization of delegates

@param InLowLevelSendDel		The delegate the PacketHandler should use for triggering packet sends
@param InAddHandlerDel		Callback for notifying of new HandlerComponent's
```

<a id="sym-1509098"></a>

## PacketHandler::InitFaultRecovery

Source/Runtime/PacketHandlers/PacketHandler/Public/PacketHandler.h, строка 292 · prototype

```
void PacketHandler::InitFaultRecovery(UE::Net::FNetConnectionFaultRecoveryBase * InFaultRecovery)
```

[Разбор связанной реализации](symbols-1510.md#sym-1509032)

Комментарий исходника

```
Initializes a reference to the NetConnection fault recovery interface (does not require Engine dependency)

@param InFaultRecovery	A reference to the fault recovery interface
```

<a id="sym-1509099"></a>

## PacketHandler::NotifyAnalyticsProvider

Source/Runtime/PacketHandlers/PacketHandler/Public/PacketHandler.h, строка 301 · prototype

```
void PacketHandler::NotifyAnalyticsProvider(TSharedPtr<IAnalyticsProvider> InProvider,TSharedPtr<FNetAnalyticsAggregator> InAggregator)
```

[Разбор связанной реализации](symbols-1510.md#sym-1509033)

Комментарий исходника

```
Notification that the NetDriver analytics provider has been updated (NOT called on first initialization)
NOTE: Can also mean disabled, e.g. during hotfix

@param InProvider		The analytics provider
@param InAggregator		The net analytics aggregator
```

<a id="sym-1509100"></a>

## PacketHandler::InitializeComponents

Source/Runtime/PacketHandlers/PacketHandler/Public/PacketHandler.h, строка 306 · prototype

```
void PacketHandler::InitializeComponents()
```

[Разбор связанной реализации](symbols-1510.md#sym-1509034)

Комментарий исходника

```
Triggers initialization of HandlerComponents.
```

<a id="sym-1509101"></a>

## PacketHandler::BeginHandshaking

Source/Runtime/PacketHandlers/PacketHandler/Public/PacketHandler.h, строка 312 · prototype

```
void PacketHandler::BeginHandshaking(FPacketHandlerHandshakeComplete InHandshakeDel=FPacketHandlerHandshakeComplete ())
```

[Разбор связанной реализации](symbols-1510.md#sym-1509035)

Комментарий исходника

```
Triggered by the higher level netcode, to begin any required HandlerComponent handshakes
```

<a id="sym-1509102"></a>

## PacketHandler::Tick

Source/Runtime/PacketHandlers/PacketHandler/Public/PacketHandler.h, строка 315 · prototype

```
void PacketHandler::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-1510.md#sym-1509027)

<a id="sym-1509103"></a>

## PacketHandler::AddHandler

Source/Runtime/PacketHandlers/PacketHandler/Public/PacketHandler.h, строка 323 · prototype

```
void PacketHandler::AddHandler(TSharedPtr<HandlerComponent> & NewHandler,bool bDeferInitialize=false)
```

[Разбор связанной реализации](symbols-1510.md#sym-1509036)

Комментарий исходника

```
Adds a HandlerComponent to the pipeline, prior to initialization (none can be added after initialization)

@param NewHandler		The HandlerComponent to add
@param bDeferInitialize	Whether or not to defer triggering Initialize (for batch-adds - code calling this, triggers it instead)
```

<a id="sym-1509104"></a>

## PacketHandler::AddHandler

Source/Runtime/PacketHandlers/PacketHandler/Public/PacketHandler.h, строка 331 · prototype

```
TSharedPtr<HandlerComponent> PacketHandler::AddHandler(const FString & ComponentStr,bool bDeferInitialize=false)
```

[Разбор связанной реализации](symbols-1510.md#sym-1509038)

Комментарий исходника

```
As above, but initializes from a string specifying the component module, and (optionally) additional options

@param ComponentStr		The handler component to load
@param bDeferInitialize	Whether or not to defer triggering Initialize (for batch-adds - code calling this, triggers it instead)
```

<a id="sym-1509105"></a>

## PacketHandler::IncomingHigh

Source/Runtime/PacketHandlers/PacketHandler/Public/PacketHandler.h, строка 350 · prototype

```
void PacketHandler::IncomingHigh(FBitReader & Reader)
```

[Разбор связанной реализации](symbols-1510.md#sym-1509039)

Комментарий исходника

```
@todo #JohnB: Work in progress, don't use yet.

Processes incoming packets at the UNetConnection level, after uncapping the packet into an FBitReader.

Use this for simple data additions to packets, and for maximum compatibility with other HandlerComponent's.

@param Reader	The FBitReader for the incoming packet
```

<a id="sym-1509106"></a>

## PacketHandler::OutgoingHigh

Source/Runtime/PacketHandlers/PacketHandler/Public/PacketHandler.h, строка 361 · prototype

```
void PacketHandler::OutgoingHigh(FBitWriter & Writer)
```

[Разбор связанной реализации](symbols-1510.md#sym-1509040)

Комментарий исходника

```
@todo #JohnB: Work in progress, don't use yet.

Processes outgoing packets at the UNetConnection level, after game data is written, and just before the packet is capped.

Use this for simple data additions to packets, and for maximum compatibility with other HandlerComponent's.

@param Writer	The FBitWriter for the outgoing packet
```

<a id="sym-1509107"></a>

## PacketHandler::Incoming

Source/Runtime/PacketHandlers/PacketHandler/Public/PacketHandler.h, строка 365 · function

```
const ProcessedPacket PacketHandler::Incoming(uint8 * Packet,int32 CountBytes)
```

AST с фрагментами · строки 365–371

```
367 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS const TSharedPtr<const FInternetAddr> EmptyAddress = nullptr;
369 Возвращает Incoming_Internal(Packet, CountBytes, false, EmptyAddress)
370 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1509108"></a>

## PacketHandler::Incoming

Source/Runtime/PacketHandlers/PacketHandler/Public/PacketHandler.h, строка 382 · function

```
EIncomingResult PacketHandler::Incoming(FReceivedPacketView & PacketView)
```

Возвращает результат Incoming_Internal с аргументами PacketView. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 382–385

```
384 Возвращает Incoming_Internal(PacketView)
```

<a id="sym-1509109"></a>

## PacketHandler::Outgoing

Source/Runtime/PacketHandlers/PacketHandler/Public/PacketHandler.h, строка 398 · function

```
const ProcessedPacket PacketHandler::Outgoing(uint8 * Packet,int32 CountBits,FOutPacketTraits & Traits)
```

AST · строки 398–402

```
400 Объявляет — const TSharedPtr<const FInternetAddr> EmptyAddress = nullptr;
401 Возвращает Outgoing_Internal(Packet, CountBits, Traits, false, EmptyAddress)
```

<a id="sym-1509110"></a>

## PacketHandler::IncomingConnectionless

Source/Runtime/PacketHandlers/PacketHandler/Public/PacketHandler.h, строка 407 · function

```
const ProcessedPacket PacketHandler::IncomingConnectionless(const TSharedPtr<const FInternetAddr> & Address,uint8 * Packet,int32 CountBytes)
```

AST с фрагментами · строки 407–412

```
409 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return Incoming_Internal(Packet, CountBytes, true, Address);
411 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1509111"></a>

## PacketHandler::IncomingConnectionless

Source/Runtime/PacketHandlers/PacketHandler/Public/PacketHandler.h, строка 422 · function

```
EIncomingResult PacketHandler::IncomingConnectionless(FReceivedPacketView & PacketView)
```

AST · строки 422–427

```
424 Записывает в PacketView.Traits.bConnectionlessPacket значение true
426 Возвращает Incoming_Internal(PacketView)
```

<a id="sym-1509112"></a>

## PacketHandler::OutgoingConnectionless

Source/Runtime/PacketHandlers/PacketHandler/Public/PacketHandler.h, строка 439 · function

```
const ProcessedPacket PacketHandler::OutgoingConnectionless(const TSharedPtr<const FInternetAddr> & Address,uint8 * Packet,int32 CountBits,FOutPacketTraits & Traits)
```

Возвращает результат Outgoing_Internal с аргументами Packet, CountBits, Traits, true, Address. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 439–442

```
441 Возвращает Outgoing_Internal(Packet, CountBits, Traits, true, Address)
```

<a id="sym-1509113"></a>

## PacketHandler::GetEncryptionComponent

Source/Runtime/PacketHandlers/PacketHandler/Public/PacketHandler.h, строка 445 · prototype

```
TSharedPtr<FEncryptionComponent> PacketHandler::GetEncryptionComponent()
```

[Разбор связанной реализации](symbols-1510.md#sym-1509041)

Комментарий исходника

```
Returns a pointer to the component set as the encryption handler, if any.
```

<a id="sym-1509114"></a>

## PacketHandler::GetComponentByName

Source/Runtime/PacketHandlers/PacketHandler/Public/PacketHandler.h, строка 448 · prototype

```
TSharedPtr<HandlerComponent> PacketHandler::GetComponentByName(FName ComponentName) const
```

[Разбор связанной реализации](symbols-1510.md#sym-1509042)

Комментарий исходника

```
Returns a pointer to the first component in the HandlerComponents array with the specified name.
```

<a id="sym-1509115"></a>

## PacketHandler::CountBytes

Source/Runtime/PacketHandlers/PacketHandler/Public/PacketHandler.h, строка 450 · prototype

```
void PacketHandler::CountBytes(FArchive & Ar) const
```

[Разбор связанной реализации](symbols-1510.md#sym-1509043)

<a id="sym-1509116"></a>

## PacketHandler::Incoming_Internal

Source/Runtime/PacketHandlers/PacketHandler/Public/PacketHandler.h, строка 454 · function

```
const ProcessedPacket PacketHandler::Incoming_Internal(uint8 * Packet,int32 CountBytes,bool bConnectionless,const TSharedPtr<const FInternetAddr> & Address)
```

AST · строки 454–472

```
456 Объявляет — FReceivedPacketView PacketView;
458 Записывает в PacketView.DataView значение {Packet, CountBytes, ECountUnits::Bytes}
459 Записывает в PacketView.Address значение Address
460 Записывает в PacketView.Traits.bConnectionlessPacket значение bConnectionless
462 Объявляет — EIncomingResult Result = Incoming_Internal(PacketView);
464 Если (Result == EIncomingResult::Success)
466   Возвращает ProcessedPacket(PacketView.DataView.GetMutableData(), PacketView.DataView.NumBits())
468 Иначе
470   Возвращает ProcessedPacket(nullptr, 0, true)
```

<a id="sym-1509117"></a>

## PacketHandler::Incoming_Internal

Source/Runtime/PacketHandlers/PacketHandler/Public/PacketHandler.h, строка 480 · prototype

```
EIncomingResult PacketHandler::Incoming_Internal(FReceivedPacketView & PacketView)
```

[Разбор связанной реализации](symbols-1510.md#sym-1509045)

Комментарий исходника

```
Internal handling for Incoming/IncomingConnectionless

@param PacketView	View of the packet being processed - PacketView.Data should be used to return the result
@return				Returns Success/Failure
```

<a id="sym-1509118"></a>

## PacketHandler::Outgoing_Internal

Source/Runtime/PacketHandlers/PacketHandler/Public/PacketHandler.h, строка 492 · prototype

```
const ProcessedPacket PacketHandler::Outgoing_Internal(uint8 * Packet,int32 CountBits,FOutPacketTraits & Traits,bool bConnectionless,const TSharedPtr<const FInternetAddr> & Address)
```

[Разбор связанной реализации](symbols-1510.md#sym-1509046)

Комментарий исходника

```
Internal handling for Outgoing/OutgoingConnectionless

@param Packet			The packet data to be processed
@param CountBits			The size of the packet data in bits
@param Traits			Traits for the packet, passed down from the NetConnection, if applicable
@param bConnectionless	Whether or not this should be sent as a connectionless packet
@param Address			The address the packet is being sent to
@return					Returns the final packet
```

<a id="sym-1509119"></a>

## PacketHandler::SendHandlerPacket

Source/Runtime/PacketHandlers/PacketHandler/Public/PacketHandler.h, строка 505 · prototype

```
void PacketHandler::SendHandlerPacket(HandlerComponent * InComponent,FBitWriter & Writer,FOutPacketTraits & Traits)
```

[Разбор связанной реализации](symbols-1510.md#sym-1509051)

Комментарий исходника

```
Send a packet originating from a HandlerComponent - will process through the HandlerComponents chain,
starting after the triggering component.
NOTE: Requires that InitializeDelegates is called, with a valid LowLevelSend delegate.

@param Component		The HandlerComponent sending the packet
@param Writer		The packet being sent
@param Traits		The traits applied to the packet, if applicable
```

<a id="sym-1509120"></a>

## PacketHandler::HandlerComponentInitialized

Source/Runtime/PacketHandlers/PacketHandler/Public/PacketHandler.h, строка 511 · prototype

```
void PacketHandler::HandlerComponentInitialized(HandlerComponent * InComponent)
```

[Разбор связанной реализации](symbols-1510.md#sym-1509055)

Комментарий исходника

```
Triggered when a child HandlerComponent has been initialized
```

<a id="sym-1509121"></a>

## PacketHandler::QueuePacketForRawSending

Source/Runtime/PacketHandlers/PacketHandler/Public/PacketHandler.h, строка 518 · function

```
void PacketHandler::QueuePacketForRawSending(BufferedPacket * PacketToQueue)
```

Передаёт управление QueuedRawPackets.Enqueue с аргументами PacketToQueue. Сам вызов записан как отдельная инструкция.

AST · строки 518–521

```
520 Вызывает QueuedRawPackets.Enqueue(PacketToQueue)
```

<a id="sym-1509122"></a>

## PacketHandler::QueueHandlerPacketForSending

Source/Runtime/PacketHandlers/PacketHandler/Public/PacketHandler.h, строка 528 · function

```
void PacketHandler::QueueHandlerPacketForSending(BufferedPacket * PacketToQueue)
```

Передаёт управление QueuedHandlerPackets.Enqueue с аргументами PacketToQueue. Сам вызов записан как отдельная инструкция.

AST · строки 528–531

```
530 Вызывает QueuedHandlerPackets.Enqueue(PacketToQueue)
```

<a id="sym-1509123"></a>

## PacketHandler::DoesAnyProfileHaveComponent

Source/Runtime/PacketHandlers/PacketHandler/Public/PacketHandler.h, строка 539 · prototype

```
bool PacketHandler::DoesAnyProfileHaveComponent(const FString & InComponentName)
```

[Разбор связанной реализации](symbols-1510.md#sym-1509056)

Комментарий исходника

```
Searches the PacketHandler profile configurations to find if a component is listed.

@param InComponentName	The PacketHandler Component to search for
@return if there is a profile that has the component included.
```

<a id="sym-1509124"></a>

## PacketHandler::DoesProfileHaveComponent

Source/Runtime/PacketHandlers/PacketHandler/Public/PacketHandler.h, строка 548 · prototype

```
bool PacketHandler::DoesProfileHaveComponent(const FName InNetDriverName,const FString & InComponentName)
```

[Разбор связанной реализации](symbols-1510.md#sym-1509057)

Комментарий исходника

```
Searches the PacketHandler profile configuration for the given netdriver to find if a component is listed.

@param InNetDriverName	The name of the netdriver to search configuration for
@param InComponentName	The component to search for
@return if the component is listed in the profile configuration.
```

<a id="sym-1509125"></a>

## PacketHandler::GetQueuedPacket

Source/Runtime/PacketHandlers/PacketHandler/Public/PacketHandler.h, строка 555 · prototype

```
BufferedPacket * PacketHandler::GetQueuedPacket()
```

[Разбор связанной реализации](symbols-1510.md#sym-1509058)

Комментарий исходника

```
Gets a packet from the buffered packet queue for sending

@return		The packet to be sent, or nullptr if none are to be sent
```

<a id="sym-1509126"></a>

## PacketHandler::GetQueuedRawPacket

Source/Runtime/PacketHandlers/PacketHandler/Public/PacketHandler.h, строка 562 · prototype

```
BufferedPacket * PacketHandler::GetQueuedRawPacket()
```

[Разбор связанной реализации](symbols-1510.md#sym-1509059)

Комментарий исходника

```
Gets a packet from the buffered packet queue for sending (as a raw packet)

@return		The packet to be sent, or nullptr if none are to be sent
```

<a id="sym-1509127"></a>

## PacketHandler::GetQueuedConnectionlessPacket

Source/Runtime/PacketHandlers/PacketHandler/Public/PacketHandler.h, строка 569 · prototype

```
BufferedPacket * PacketHandler::GetQueuedConnectionlessPacket()
```

[Разбор связанной реализации](symbols-1510.md#sym-1509060)

Комментарий исходника

```
Gets a packet from the buffered connectionless packet queue for sending

@return		The packet to be sent, or nullptr if none are to be sent
```

<a id="sym-1509128"></a>

## PacketHandler::GetTotalReservedPacketBits

Source/Runtime/PacketHandlers/PacketHandler/Public/PacketHandler.h, строка 576 · prototype

```
int32 PacketHandler::GetTotalReservedPacketBits()
```

[Разбор связанной реализации](symbols-1510.md#sym-1509061)

Комментарий исходника

```
Gets the combined reserved packet/protocol bits from all handlers, for reserving space in the parent connections packets

@return	The combined reserved packet/protocol bits
```

<a id="sym-1509129"></a>

## PacketHandler::CanRunHandlerComponentsOnParallelOutgoingConnections

Source/Runtime/PacketHandlers/PacketHandler/Public/PacketHandler.h, строка 581 · prototype

```
bool PacketHandler::CanRunHandlerComponentsOnParallelOutgoingConnections()
```

[Разбор связанной реализации](symbols-1510.md#sym-1509047)

Комментарий исходника

```
Whether or not all the HandlerComponents can support parallel Outgoing Connections
```

<a id="sym-1509130"></a>

## PacketHandler::LogHandlerComponentList

Source/Runtime/PacketHandlers/PacketHandler/Public/PacketHandler.h, строка 586 · prototype

```
void PacketHandler::LogHandlerComponentList()
```

[Разбор связанной реализации](symbols-1510.md#sym-1509048)

Комментарий исходника

```
Output names of HandlerComponents to PacketHandlerLog
```

<a id="sym-1509131"></a>

## PacketHandler::SetRawSend

Source/Runtime/PacketHandlers/PacketHandler/Public/PacketHandler.h, строка 594 · function

```
void PacketHandler::SetRawSend(bool bInEnabled)
```

Выполняет присваивание bRawSend из bInEnabled. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 594–597

```
596 Записывает в bRawSend значение bInEnabled
```

<a id="sym-1509132"></a>

## PacketHandler::GetRawSend

Source/Runtime/PacketHandlers/PacketHandler/Public/PacketHandler.h, строка 602 · function

```
bool PacketHandler::GetRawSend()
```

AST · строки 602–605

```
604 Возвращает bRawSend
```

<a id="sym-1509133"></a>

## PacketHandler::IsFullyInitialized

Source/Runtime/PacketHandlers/PacketHandler/Public/PacketHandler.h, строка 610 · function

```
bool PacketHandler::IsFullyInitialized()
```

Результат определяет оператор == для левого операнда State и правого операнда UE::Handler::State::Initialized.

AST · строки 610–613

```
612 Возвращает State == UE::Handler::State::Initialized
```

<a id="sym-1509134"></a>

## PacketHandler::GetDDoS

Source/Runtime/PacketHandlers/PacketHandler/Public/PacketHandler.h, строка 616 · function

```
FDDoSDetection * PacketHandler::GetDDoS() const
```

AST · строки 616–616

```
616 Возвращает DDoS
```

<a id="sym-1509135"></a>

## PacketHandler::GetProvider

Source/Runtime/PacketHandlers/PacketHandler/Public/PacketHandler.h, строка 619 · function

```
TSharedPtr<IAnalyticsProvider> PacketHandler::GetProvider() const
```

AST · строки 619–619

```
619 Возвращает Provider
```

<a id="sym-1509136"></a>

## PacketHandler::GetAggregator

Source/Runtime/PacketHandlers/PacketHandler/Public/PacketHandler.h, строка 622 · function

```
TSharedPtr<FNetAnalyticsAggregator> PacketHandler::GetAggregator() const
```

AST · строки 622–622

```
622 Возвращает Aggregator
```

<a id="sym-1509137"></a>

## PacketHandler::SetState

Source/Runtime/PacketHandlers/PacketHandler/Public/PacketHandler.h, строка 631 · prototype

```
void PacketHandler::SetState(UE::Handler::State InState)
```

[Разбор связанной реализации](symbols-1510.md#sym-1509052)

Комментарий исходника

```
Set state of handler

@param InState	The new state for the handler
```

<a id="sym-1509138"></a>

## PacketHandler::UpdateInitialState

Source/Runtime/PacketHandlers/PacketHandler/Public/PacketHandler.h, строка 636 · prototype

```
void PacketHandler::UpdateInitialState()
```

[Разбор связанной реализации](symbols-1510.md#sym-1509053)

Комментарий исходника

```
Called when net send/receive functions are triggered, when the handler is still uninitialized - to set a valid initial state
```

<a id="sym-1509139"></a>

## PacketHandler::HandlerInitialized

Source/Runtime/PacketHandlers/PacketHandler/Public/PacketHandler.h, строка 641 · prototype

```
void PacketHandler::HandlerInitialized()
```

[Разбор связанной реализации](symbols-1510.md#sym-1509054)

Комментарий исходника

```
Called when handler is finished initializing
```

<a id="sym-1509140"></a>

## PacketHandler::ReplaceIncomingPacket

Source/Runtime/PacketHandlers/PacketHandler/Public/PacketHandler.h, строка 648 · prototype

```
void PacketHandler::ReplaceIncomingPacket(FBitReader & ReplacementPacket)
```

[Разбор связанной реализации](symbols-1510.md#sym-1509049)

Комментарий исходника

```
Replaces IncomingPacket with all unread data from ReplacementPacket

@param ReplacementPacket		The packet whose unread data should replace IncomingPacket
```

<a id="sym-1509141"></a>

## PacketHandler::RealignPacket

Source/Runtime/PacketHandlers/PacketHandler/Public/PacketHandler.h, строка 655 · prototype

```
void PacketHandler::RealignPacket(FBitReader & Packet)
```

[Разбор связанной реализации](symbols-1510.md#sym-1509050)

Комментарий исходника

```
Takes a Packet whose position is not at bit 0, and shifts/aligns all packet data to place the current bit at position 0

@param Packet	The packet to realign
```

<a id="sym-1509142"></a>

## PacketHandler::GetAddComponentByNameDelegate

Source/Runtime/PacketHandlers/PacketHandler/Public/PacketHandler.h, строка 663 · prototype

```
FPacketHandlerAddComponentByNameDelegate & PacketHandler::GetAddComponentByNameDelegate()
```

[Разбор связанной реализации](symbols-1510.md#sym-1509028)

<a id="sym-1509143"></a>

## PacketHandler::GetAddComponentDelegate

Source/Runtime/PacketHandlers/PacketHandler/Public/PacketHandler.h, строка 665 · prototype

```
FPacketHandlerAddComponentDelegate & PacketHandler::GetAddComponentDelegate()
```

[Разбор связанной реализации](symbols-1510.md#sym-1509029)

<a id="sym-1509144"></a>

## HandlerComponent::HandlerComponent

Source/Runtime/PacketHandlers/PacketHandler/Public/PacketHandler.h, строка 747 · prototype

```
HandlerComponent::HandlerComponent()
```

[Разбор связанной реализации](symbols-1510.md#sym-1509062)

Комментарий исходника

```
Base constructor
```

<a id="sym-1509145"></a>

## HandlerComponent::HandlerComponent

Source/Runtime/PacketHandlers/PacketHandler/Public/PacketHandler.h, строка 752 · prototype

```
HandlerComponent::HandlerComponent(FName InName)
```

[Разбор связанной реализации](symbols-1510.md#sym-1509063)

Комментарий исходника

```
Constructor that accepts a name
```

<a id="sym-1509146"></a>

## HandlerComponent::~HandlerComponent

Source/Runtime/PacketHandlers/PacketHandler/Public/PacketHandler.h, строка 757 · prototype

```
HandlerComponent::~HandlerComponent()
```

[Разбор связанной реализации](symbols-1510.md#sym-1509064)

Комментарий исходника

```
Base destructor
```

<a id="sym-1509147"></a>

## HandlerComponent::IsActive

Source/Runtime/PacketHandlers/PacketHandler/Public/PacketHandler.h, строка 762 · prototype

```
bool HandlerComponent::IsActive() const
```

[Разбор связанной реализации](symbols-1510.md#sym-1509065)

Комментарий исходника

```
Returns whether this handler is currently active
```

<a id="sym-1509148"></a>

## HandlerComponent::IsValid

Source/Runtime/PacketHandlers/PacketHandler/Public/PacketHandler.h, строка 767 · prototype

```
bool HandlerComponent::IsValid() const
```

Явное объявление · строки 767–767

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1509149"></a>

## HandlerComponent::IsInitialized

Source/Runtime/PacketHandlers/PacketHandler/Public/PacketHandler.h, строка 772 · prototype

```
bool HandlerComponent::IsInitialized() const
```

[Разбор связанной реализации](symbols-1510.md#sym-1509069)

Комментарий исходника

```
Returns whether this handler is initialized
```

<a id="sym-1509150"></a>

## HandlerComponent::RequiresHandshake

Source/Runtime/PacketHandlers/PacketHandler/Public/PacketHandler.h, строка 777 · function

```
bool HandlerComponent::RequiresHandshake() const
```

AST · строки 777–780

```
779 Возвращает bRequiresHandshake
```

<a id="sym-1509151"></a>

## HandlerComponent::RequiresReliability

Source/Runtime/PacketHandlers/PacketHandler/Public/PacketHandler.h, строка 785 · function

```
bool HandlerComponent::RequiresReliability() const
```

AST · строки 785–788

```
787 Возвращает bRequiresReliability
```

<a id="sym-1509152"></a>

## HandlerComponent::Incoming

Source/Runtime/PacketHandlers/PacketHandler/Public/PacketHandler.h, строка 792 · function

```
void HandlerComponent::Incoming(FBitReader & Packet)
```

AST · строки 792–794

```
793 Пустое тело функции.
```

<a id="sym-1509153"></a>

## HandlerComponent::Incoming

Source/Runtime/PacketHandlers/PacketHandler/Public/PacketHandler.h, строка 801 · function

```
void HandlerComponent::Incoming(FIncomingPacketRef PacketRef)
```

AST с фрагментами · строки 801–807

```
804 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS Incoming(PacketRef.Packet);
806 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1509154"></a>

## HandlerComponent::Outgoing

Source/Runtime/PacketHandlers/PacketHandler/Public/PacketHandler.h, строка 815 · function

```
void HandlerComponent::Outgoing(FBitWriter & Packet,FOutPacketTraits & Traits)
```

AST · строки 815–817

```
816 Пустое тело функции.
```

<a id="sym-1509155"></a>

## HandlerComponent::IncomingConnectionless

Source/Runtime/PacketHandlers/PacketHandler/Public/PacketHandler.h, строка 824 · function

```
void HandlerComponent::IncomingConnectionless(FIncomingPacketRef PacketRef)
```

AST · строки 824–826

```
825 Пустое тело функции.
```

<a id="sym-1509156"></a>

## HandlerComponent::OutgoingConnectionless

Source/Runtime/PacketHandlers/PacketHandler/Public/PacketHandler.h, строка 835 · function

```
void HandlerComponent::OutgoingConnectionless(const TSharedPtr<const FInternetAddr> & Address,FBitWriter & Packet,FOutPacketTraits & Traits)
```

AST · строки 835–837

```
836 Пустое тело функции.
```

<a id="sym-1509157"></a>

## HandlerComponent::CanReadUnaligned

Source/Runtime/PacketHandlers/PacketHandler/Public/PacketHandler.h, строка 846 · function

```
bool HandlerComponent::CanReadUnaligned() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 846–849

```
848 Возвращает false
```

<a id="sym-1509158"></a>

## HandlerComponent::SupportsParallelConnectionOutgoing

Source/Runtime/PacketHandlers/PacketHandler/Public/PacketHandler.h, строка 857 · function

```
bool HandlerComponent::SupportsParallelConnectionOutgoing() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 857–860

```
859 Возвращает false
```

<a id="sym-1509159"></a>

## HandlerComponent::Initialize

Source/Runtime/PacketHandlers/PacketHandler/Public/PacketHandler.h, строка 865 · prototype

```
void HandlerComponent::Initialize()
```

Явное объявление · строки 865–865

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1509160"></a>

## HandlerComponent::InitFaultRecovery

Source/Runtime/PacketHandlers/PacketHandler/Public/PacketHandler.h, строка 872 · function

```
void HandlerComponent::InitFaultRecovery(UE::Net::FNetConnectionFaultRecoveryBase * InFaultRecovery)
```

AST · строки 872–874

```
873 Пустое тело функции.
```

<a id="sym-1509161"></a>

## HandlerComponent::NotifyHandshakeBegin

Source/Runtime/PacketHandlers/PacketHandler/Public/PacketHandler.h, строка 879 · function

```
void HandlerComponent::NotifyHandshakeBegin()
```

AST · строки 879–881

```
880 Пустое тело функции.
```

<a id="sym-1509162"></a>

## HandlerComponent::Tick

Source/Runtime/PacketHandlers/PacketHandler/Public/PacketHandler.h, строка 886 · function

```
void HandlerComponent::Tick(float DeltaTime)
```

AST · строки 886–886

```
886 Пустое тело функции.
```

<a id="sym-1509163"></a>

## HandlerComponent::SetActive

Source/Runtime/PacketHandlers/PacketHandler/Public/PacketHandler.h, строка 893 · prototype

```
void HandlerComponent::SetActive(bool Active)
```

[Разбор связанной реализации](symbols-1510.md#sym-1509066)

Комментарий исходника

```
Sets whether this handler is currently active

@param Active	Whether or not the handled should be active
```

<a id="sym-1509164"></a>

## HandlerComponent::GetReservedPacketBits

Source/Runtime/PacketHandlers/PacketHandler/Public/PacketHandler.h, строка 903 · prototype

```
int32 HandlerComponent::GetReservedPacketBits() const
```

Явное объявление · строки 903–903

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1509165"></a>

## HandlerComponent::GetName

Source/Runtime/PacketHandlers/PacketHandler/Public/PacketHandler.h, строка 906 · function

```
FName HandlerComponent::GetName() const
```

AST · строки 906–906

```
906 Возвращает Name
```

<a id="sym-1509166"></a>

## HandlerComponent::NotifyAnalyticsProvider

Source/Runtime/PacketHandlers/PacketHandler/Public/PacketHandler.h, строка 912 · function

```
void HandlerComponent::NotifyAnalyticsProvider()
```

AST · строки 912–912

```
912 Пустое тело функции.
```

<a id="sym-1509167"></a>

## HandlerComponent::CountBytes

Source/Runtime/PacketHandlers/PacketHandler/Public/PacketHandler.h, строка 914 · prototype

```
void HandlerComponent::CountBytes(FArchive & Ar) const
```

[Разбор связанной реализации](symbols-1510.md#sym-1509044)

<a id="sym-1509168"></a>

## HandlerComponent::SetState

Source/Runtime/PacketHandlers/PacketHandler/Public/PacketHandler.h, строка 922 · prototype

```
void HandlerComponent::SetState(UE::Handler::Component::State State)
```

[Разбор связанной реализации](symbols-1510.md#sym-1509067)

Комментарий исходника

```
Sets the state of the handler

@param State		The new state for the handler
```

<a id="sym-1509169"></a>

## HandlerComponent::Initialized

Source/Runtime/PacketHandlers/PacketHandler/Public/PacketHandler.h, строка 927 · prototype

```
void HandlerComponent::Initialized()
```

[Разбор связанной реализации](symbols-1510.md#sym-1509068)

Комментарий исходника

```
Should be called when the handler is fully initialized on both remote and local
```

<a id="sym-1509170"></a>

## FPacketHandlerComponentModuleInterface::CreateComponentInstance

Source/Runtime/PacketHandlers/PacketHandler/Public/PacketHandler.h, строка 965 · function

```
TSharedPtr<HandlerComponent> FPacketHandlerComponentModuleInterface::CreateComponentInstance(FString & Options)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 965–968

```
967 Возвращает nullptr
```

<a id="sym-1509171"></a>

## FPacketHandlerComponentModuleInterface::StartupModule

Source/Runtime/PacketHandlers/PacketHandler/Public/PacketHandler.h, строка 970 · prototype

```
void FPacketHandlerComponentModuleInterface::StartupModule()
```

[Разбор связанной реализации](symbols-1510.md#sym-1509070)

<a id="sym-1509172"></a>

## FPacketHandlerComponentModuleInterface::ShutdownModule

Source/Runtime/PacketHandlers/PacketHandler/Public/PacketHandler.h, строка 972 · prototype

```
void FPacketHandlerComponentModuleInterface::ShutdownModule()
```

[Разбор связанной реализации](symbols-1510.md#sym-1509071)

<a id="sym-1509173"></a>

## IMPLEMENT_MODULE

Source/Runtime/PacketHandlers/ReliabilityHandlerComponent/Private/ReliabilityHandlerComponent.cpp, строка 8 · prototype

```
IMPLEMENT_MODULE(FReliabilityHandlerComponentModuleInterface,ReliabilityHandlerComponent)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1509174"></a>

## ReliabilityHandlerComponent::ReliabilityHandlerComponent

Source/Runtime/PacketHandlers/ReliabilityHandlerComponent/Private/ReliabilityHandlerComponent.cpp, строка 11 · function

```
ReliabilityHandlerComponent::ReliabilityHandlerComponent()
```

AST · строки 11–20

```
12 Инициализирует — : HandlerComponent(FName("ReliabilityHandlerComponent")) , LocalPacketID(1) , LocalPacketIDACKED(0) , RemotePacketID(0) , RemotePacketIDACKED(0) , ResendResolutionTime(0.1) , LastResendTime(0.0)
19 Пустое тело функции.
```

<a id="sym-1509175"></a>

## ReliabilityHandlerComponent::CountBytes

Source/Runtime/PacketHandlers/ReliabilityHandlerComponent/Private/ReliabilityHandlerComponent.cpp, строка 22 · function

```
void ReliabilityHandlerComponent::CountBytes(FArchive & Ar) const
```

AST · строки 22–37

```
24 Вызывает HandlerComponent::CountBytes(Ar)
26 Объявляет — const SIZE_T SizeOfThis = sizeof(*this) - sizeof(HandlerComponent);
27 Вызывает Ar.CountBytes(SizeOfThis, SizeOfThis)
29 Вызывает BufferedPackets.CountBytes(Ar)
30 Перебор — for (BufferedPacket const * const LocalPacket : BufferedPackets)
32   Если (LocalPacket)
34     Вызывает LocalPacket->CountBytes(Ar)
```

<a id="sym-1509176"></a>

## ReliabilityHandlerComponent::Initialize

Source/Runtime/PacketHandlers/ReliabilityHandlerComponent/Private/ReliabilityHandlerComponent.cpp, строка 39 · function

```
void ReliabilityHandlerComponent::Initialize()
```

AST · строки 39–44

```
41 Вызывает SetActive(true)
42 Вызывает Initialized()
43 Записывает в State значение UE::Handler::Component::State::Initialized
```

<a id="sym-1509177"></a>

## ReliabilityHandlerComponent::IsValid

Source/Runtime/PacketHandlers/ReliabilityHandlerComponent/Private/ReliabilityHandlerComponent.cpp, строка 46 · function

```
bool ReliabilityHandlerComponent::IsValid() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 46–49

```
48 Возвращает true
```

<a id="sym-1509178"></a>

## ReliabilityHandlerComponent::Outgoing

Source/Runtime/PacketHandlers/ReliabilityHandlerComponent/Private/ReliabilityHandlerComponent.cpp, строка 51 · function

```
void ReliabilityHandlerComponent::Outgoing(FBitWriter & Packet,FOutPacketTraits & Traits)
```

AST · строки 51–80

```
53 Выбор ветви — switch (State)
55   Ветка UE::Handler::Component::State::Initialized
57     Вызывает check(IsActive() && IsValid())
59     Объявляет — FBitWriter Local;
60     Вызывает Local.AllowAppend(true)
61     Вызывает Local.SetAllowResize(true)
63     Вызывает check(Packet.GetNumBytes() > 0)
65     Вызывает Local.SerializeIntPacked(RemotePacketID)
66     Вызывает Local.SerializeIntPacked(LocalPacketID)
67     Вызывает Local.SerializeBits(Packet.GetData(), Packet.GetNumBits())
69     Записывает в Packet значение Local
71     Вызывает FPacketAudit::AddStage(TEXT("PostReliability"), Packet)
73     Выходит из ближайшего цикла или switch — break;
75   Ветка default
77     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1509179"></a>

## ReliabilityHandlerComponent::Incoming

Source/Runtime/PacketHandlers/ReliabilityHandlerComponent/Private/ReliabilityHandlerComponent.cpp, строка 82 · function

```
void ReliabilityHandlerComponent::Incoming(FBitReader & Packet)
```

AST · строки 82–125

```
84 Выбор ветви — switch (State)
86   Ветка UE::Handler::Component::State::Initialized
88     Если (IsActive() && IsValid())
90       Вызывает FPacketAudit::CheckStage(TEXT("PostReliability"), Packet)
93       Объявляет — uint32 IncomingLocalPacketIDACK;
94       Вызывает Packet.SerializeIntPacked(IncomingLocalPacketIDACK)
97       Объявляет — uint32 IncomingRemotePacketID;
98       Вызывает Packet.SerializeIntPacked(IncomingRemotePacketID)
101       Если (RemotePacketID + 1 != IncomingRemotePacketID)
103         Вызывает Packet.SetData(nullptr, 0)
104         Завершает вызов без значения
108       Записывает в RemotePacketID значение IncomingRemotePacketID
110       Вызывает check(IncomingLocalPacketIDACK >= LocalPacketIDACKED)
113       Записывает в LocalPacketIDACKED значение IncomingLocalPacketIDACK
118     Выходит из ближайшего цикла или switch — break;
120   Ветка default
122     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1509180"></a>

## ReliabilityHandlerComponent::Tick

Source/Runtime/PacketHandlers/ReliabilityHandlerComponent/Private/ReliabilityHandlerComponent.cpp, строка 127 · function

```
void ReliabilityHandlerComponent::Tick(float DeltaTime)
```

AST · строки 127–161

```
129 Объявляет — const double CurrentTime = FPlatformTime::Seconds();
131 Если (CurrentTime - LastResendTime < ResendResolutionTime)
133   Завершает вызов без значения
136 Записывает в LastResendTime значение CurrentTime
141 Цикл — for (int i = 0; i < BufferedPackets.Num(); i++)
143   Объявляет — BufferedPacket* Packet = BufferedPackets[i];
145   Вызывает check(Packet->Id >= 1)
147   Если (LocalPacketIDACKED < Packet->Id)
150     Вызывает Handler->QueuePacketForRawSending(Packet)
152   Иначе
155     Вызывает check(i == 0)
156     Вызывает BufferedPackets.RemoveAt(i)
157     Операция — i--
158     Операция — delete Packet
```

<a id="sym-1509181"></a>

## ReliabilityHandlerComponent::QueuePacketForResending

Source/Runtime/PacketHandlers/ReliabilityHandlerComponent/Private/ReliabilityHandlerComponent.cpp, строка 163 · function

```
void ReliabilityHandlerComponent::QueuePacketForResending(uint8 * Packet,int32 CountBits,FOutPacketTraits & Traits)
```

AST · строки 163–166

```
165 Вызывает BufferedPackets.Add(new BufferedPacket(Packet, CountBits, Traits, FPlatformTime::Seconds() + ResendResolutionTime, LocalPacketID++))
```

<a id="sym-1509182"></a>

## ReliabilityHandlerComponent::GetReservedPacketBits

Source/Runtime/PacketHandlers/ReliabilityHandlerComponent/Private/ReliabilityHandlerComponent.cpp, строка 168 · function

```
int32 ReliabilityHandlerComponent::GetReservedPacketBits() const
```

AST · строки 168–171

```
170 Возвращает 64
```

<a id="sym-1509183"></a>

## FReliabilityHandlerComponentModuleInterface::CreateComponentInstance

Source/Runtime/PacketHandlers/ReliabilityHandlerComponent/Private/ReliabilityHandlerComponent.cpp, строка 174 · function

```
TSharedPtr<HandlerComponent> FReliabilityHandlerComponentModuleInterface::CreateComponentInstance(FString & Options)
```

AST с фрагментами · строки 174–179

```
176 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return MakeShareable(new ReliabilityHandlerComponent);
178 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1509184"></a>

## ReliabilityHandlerComponent::ReliabilityHandlerComponent

Source/Runtime/PacketHandlers/ReliabilityHandlerComponent/Public/ReliabilityHandlerComponent.h, строка 24 · prototype

```
ReliabilityHandlerComponent::ReliabilityHandlerComponent()
```

[Разбор связанной реализации](symbols-1510.md#sym-1509174)

Комментарий исходника

```
Initializes default data
```

<a id="sym-1509185"></a>

## ReliabilityHandlerComponent::CountBytes

Source/Runtime/PacketHandlers/ReliabilityHandlerComponent/Public/ReliabilityHandlerComponent.h, строка 26 · prototype

```
void ReliabilityHandlerComponent::CountBytes(FArchive & Ar) const
```

[Разбор связанной реализации](symbols-1510.md#sym-1509175)

<a id="sym-1509186"></a>

## ReliabilityHandlerComponent::Initialize

Source/Runtime/PacketHandlers/ReliabilityHandlerComponent/Public/ReliabilityHandlerComponent.h, строка 28 · prototype

```
void ReliabilityHandlerComponent::Initialize()
```

[Разбор связанной реализации](symbols-1510.md#sym-1509176)

<a id="sym-1509187"></a>

## ReliabilityHandlerComponent::IsValid

Source/Runtime/PacketHandlers/ReliabilityHandlerComponent/Public/ReliabilityHandlerComponent.h, строка 30 · prototype

```
bool ReliabilityHandlerComponent::IsValid() const
```

[Разбор связанной реализации](symbols-1510.md#sym-1509177)

<a id="sym-1509188"></a>

## ReliabilityHandlerComponent::Tick

Source/Runtime/PacketHandlers/ReliabilityHandlerComponent/Public/ReliabilityHandlerComponent.h, строка 32 · prototype

```
void ReliabilityHandlerComponent::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-1510.md#sym-1509180)

<a id="sym-1509189"></a>

## ReliabilityHandlerComponent::Incoming

Source/Runtime/PacketHandlers/ReliabilityHandlerComponent/Public/ReliabilityHandlerComponent.h, строка 34 · prototype

```
void ReliabilityHandlerComponent::Incoming(FBitReader & Packet)
```

[Разбор связанной реализации](symbols-1510.md#sym-1509179)

<a id="sym-1509190"></a>

## ReliabilityHandlerComponent::Outgoing

Source/Runtime/PacketHandlers/ReliabilityHandlerComponent/Public/ReliabilityHandlerComponent.h, строка 35 · prototype

```
void ReliabilityHandlerComponent::Outgoing(FBitWriter & Packet,FOutPacketTraits & Traits)
```

[Разбор связанной реализации](symbols-1510.md#sym-1509178)

<a id="sym-1509191"></a>

## ReliabilityHandlerComponent::QueuePacketForResending

Source/Runtime/PacketHandlers/ReliabilityHandlerComponent/Public/ReliabilityHandlerComponent.h, строка 38 · prototype

```
void ReliabilityHandlerComponent::QueuePacketForResending(uint8 * Packet,int32 CountBits,FOutPacketTraits & Traits)
```

[Разбор связанной реализации](symbols-1510.md#sym-1509181)

Комментарий исходника

```
Queues a packet for resending
```

<a id="sym-1509192"></a>

## ReliabilityHandlerComponent::QueueHandlerPacketForResending

Source/Runtime/PacketHandlers/ReliabilityHandlerComponent/Public/ReliabilityHandlerComponent.h, строка 41 · function

```
void ReliabilityHandlerComponent::QueueHandlerPacketForResending(HandlerComponent * InComponent,uint8 * Packet,int32 CountBits)
```

AST · строки 41–45

```
43 Объявляет — FOutPacketTraits EmptyTraits;
44 Вызывает QueueHandlerPacketForResending(InComponent, Packet, CountBits, EmptyTraits)
```

<a id="sym-1509193"></a>

## ReliabilityHandlerComponent::QueueHandlerPacketForResending

Source/Runtime/PacketHandlers/ReliabilityHandlerComponent/Public/ReliabilityHandlerComponent.h, строка 54 · function

```
void ReliabilityHandlerComponent::QueueHandlerPacketForResending(HandlerComponent * InComponent,uint8 * Packet,int32 CountBits,FOutPacketTraits & Traits)
```

AST · строки 54–59

```
56 Вызывает QueuePacketForResending(Packet, CountBits, Traits)
58 Записывает в BufferedPackets[BufferedPackets.Num()-1]->FromComponent значение InComponent
```

<a id="sym-1509194"></a>

## ReliabilityHandlerComponent::GetReservedPacketBits

Source/Runtime/PacketHandlers/ReliabilityHandlerComponent/Public/ReliabilityHandlerComponent.h, строка 61 · prototype

```
int32 ReliabilityHandlerComponent::GetReservedPacketBits() const
```

[Разбор связанной реализации](symbols-1510.md#sym-1509182)

<a id="sym-1509195"></a>

## FReliabilityHandlerComponentModuleInterface::CreateComponentInstance

Source/Runtime/PacketHandlers/ReliabilityHandlerComponent/Public/ReliabilityHandlerComponent.h, строка 90 · prototype

```
TSharedPtr<HandlerComponent> FReliabilityHandlerComponentModuleInterface::CreateComponentInstance(FString & Options)
```

[Разбор связанной реализации](symbols-1510.md#sym-1509183)

<a id="sym-1509196"></a>

## FFileIoStoreContainerFilePartition::FFileIoStoreContainerFilePartition

Source/Runtime/PakFile/Internal/IoDispatcherFileBackendTypes.h, строка 29 · prototype

```
FFileIoStoreContainerFilePartition::FFileIoStoreContainerFilePartition()
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1509197"></a>

## FFileIoStoreContainerFilePartition::FFileIoStoreContainerFilePartition

Source/Runtime/PakFile/Internal/IoDispatcherFileBackendTypes.h, строка 30 · prototype

```
FFileIoStoreContainerFilePartition::FFileIoStoreContainerFilePartition(FFileIoStoreContainerFilePartition &&)
```

Явное объявление · строки 30–30

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1509198"></a>

## FFileIoStoreContainerFilePartition::FFileIoStoreContainerFilePartition

Source/Runtime/PakFile/Internal/IoDispatcherFileBackendTypes.h, строка 31 · prototype

```
FFileIoStoreContainerFilePartition::FFileIoStoreContainerFilePartition(const FFileIoStoreContainerFilePartition &)
```

Явное объявление · строки 31–31

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1509199"></a>

## FFileIoStoreContainerFilePartition::~FFileIoStoreContainerFilePartition

Source/Runtime/PakFile/Internal/IoDispatcherFileBackendTypes.h, строка 32 · prototype

```
FFileIoStoreContainerFilePartition::~FFileIoStoreContainerFilePartition()
```

[Разбор связанной реализации](symbols-1510.md#sym-1509873)

<a id="sym-1509200"></a>

## FFileIoStoreContainerFilePartition::operator =

Source/Runtime/PakFile/Internal/IoDispatcherFileBackendTypes.h, строка 34 · prototype

```
FFileIoStoreContainerFilePartition & FFileIoStoreContainerFilePartition::operator =(FFileIoStoreContainerFilePartition &&)
```

Явное объявление · строки 34–34

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1509201"></a>

## FFileIoStoreContainerFilePartition::operator =

Source/Runtime/PakFile/Internal/IoDispatcherFileBackendTypes.h, строка 35 · prototype

```
FFileIoStoreContainerFilePartition & FFileIoStoreContainerFilePartition::operator =(const FFileIoStoreContainerFilePartition &)
```

Явное объявление · строки 35–35

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1509202"></a>

## FFileIoStoreContainerFilePartition::BorrowMappedFileHandle

Source/Runtime/PakFile/Internal/IoDispatcherFileBackendTypes.h, строка 39 · prototype

```
IMappedFileHandle * FFileIoStoreContainerFilePartition::BorrowMappedFileHandle()
```

[Разбор связанной реализации](symbols-1510.md#sym-1509874)

Комментарий исходника

```
This will lazily map the file, if needed. It is thread-safe to borrow
handles, but their lifetimes are tied to this partition.
```

<a id="sym-1509203"></a>

## FFileIoStoreContainerFile::FFileIoStoreContainerFile

Source/Runtime/PakFile/Internal/IoDispatcherFileBackendTypes.h, строка 54 · prototype

```
FFileIoStoreContainerFile::FFileIoStoreContainerFile()
```

Явное объявление · строки 54–54

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1509204"></a>

## FFileIoStoreContainerFile::UE_NONCOPYABLE

Source/Runtime/PakFile/Internal/IoDispatcherFileBackendTypes.h, строка 55 · prototype

```
FFileIoStoreContainerFile::UE_NONCOPYABLE(FFileIoStoreContainerFile)
```

[Одноимённые определения макроса](macros.md#macro-1969)

<a id="sym-1509205"></a>

## FFileIoStoreContainerFile::GetPartitionAndOffset

Source/Runtime/PakFile/Internal/IoDispatcherFileBackendTypes.h, строка 70 · function

```
void FFileIoStoreContainerFile::GetPartitionAndOffset(uint64 TocOffset,FFileIoStoreContainerFilePartition * & OutPartition,uint64 & OutOffset)
```

AST · строки 70–75

```
72 Объявляет — int32 PartitionIndex = int32(TocOffset / PartitionSize);
73 Записывает в OutPartition значение &Partitions[PartitionIndex]
74 Записывает в OutOffset значение TocOffset % PartitionSize
```

<a id="sym-1509206"></a>

## FFileIoStoreContainerFile::Empty

Source/Runtime/PakFile/Internal/IoDispatcherFileBackendTypes.h, строка 77 · function

```
void FFileIoStoreContainerFile::Empty()
```

AST · строки 77–90

```
79 Записывает в PartitionSize значение 0
80 Записывает в CompressionBlockSize значение 0
81 Вызывает CompressionMethods.Empty()
82 Записывает в CompressionBlocks значение TConstArrayView<FIoStoreTocCompressedBlockEntry>()
83 Вызывает FilePath.Empty()
84 Записывает в EncryptionKeyGuid значение FGuid()
85 Записывает в EncryptionKey значение FAES::FAESKey()
86 Записывает в ContainerFlags значение EIoContainerFlags::None
87 Записывает в BlockSignatureTable значение TConstArrayView<FSHAHash>()
88 Вызывает Partitions.Empty()
89 Записывает в ContainerInstanceId значение 0
```

<a id="sym-1509207"></a>

## operator ==

Source/Runtime/PakFile/Internal/IoDispatcherFileBackendTypes.h, строка 112 · function

```
bool operator ==(const FFileIoStoreBlockKey & A,const FFileIoStoreBlockKey & B)
```

Результат определяет оператор == для левого операнда A.Hash и правого операнда B.Hash.

AST · строки 112–115

```
114 Возвращает A.Hash == B.Hash
```

<a id="sym-1509208"></a>

## GetTypeHash

Source/Runtime/PakFile/Internal/IoDispatcherFileBackendTypes.h, строка 117 · function

```
uint32 GetTypeHash(const FFileIoStoreBlockKey & Key)
```

Возвращает результат GetTypeHash с аргументами Key.Hash. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 117–120

```
119 Возвращает GetTypeHash(Key.Hash)
```

<a id="sym-1509209"></a>

## FFileIoStoreReadRequest::FFileIoStoreReadRequest

Source/Runtime/PakFile/Internal/IoDispatcherFileBackendTypes.h, строка 163 · function

```
FFileIoStoreReadRequest::FFileIoStoreReadRequest()
```

AST · строки 163–167

```
164 Инициализирует — : Sequence(NextSequence++) , CreationTime(FPlatformTime::Cycles64())
166 Пустое тело функции.
```

<a id="sym-1509210"></a>

## FFileIoStoreReadRequestListStealingIterator::FFileIoStoreReadRequestListStealingIterator

Source/Runtime/PakFile/Internal/IoDispatcherFileBackendTypes.h, строка 202 · prototype

```
FFileIoStoreReadRequestListStealingIterator::FFileIoStoreReadRequestListStealingIterator(const FFileIoStoreReadRequestListStealingIterator &)
```

Явное объявление · строки 202–202

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1509211"></a>

## FFileIoStoreReadRequestListStealingIterator::operator =

Source/Runtime/PakFile/Internal/IoDispatcherFileBackendTypes.h, строка 203 · prototype

```
FFileIoStoreReadRequestListStealingIterator & FFileIoStoreReadRequestListStealingIterator::operator =(const FFileIoStoreReadRequestListStealingIterator &)
```

Явное объявление · строки 203–203

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1509212"></a>

## FFileIoStoreReadRequestListStealingIterator::FFileIoStoreReadRequestListStealingIterator

Source/Runtime/PakFile/Internal/IoDispatcherFileBackendTypes.h, строка 205 · function

```
FFileIoStoreReadRequestListStealingIterator::FFileIoStoreReadRequestListStealingIterator(FFileIoStoreReadRequestListStealingIterator && Other)
```

AST · строки 205–211

```
207 Записывает в Current значение Other.Current
208 Записывает в Next значение Other.Next
210 Записывает в Other.Current значение Other.Next = nullptr
```

<a id="sym-1509213"></a>

## FFileIoStoreReadRequestListStealingIterator::operator =

Source/Runtime/PakFile/Internal/IoDispatcherFileBackendTypes.h, строка 213 · function

```
FFileIoStoreReadRequestListStealingIterator & FFileIoStoreReadRequestListStealingIterator::operator =(FFileIoStoreReadRequestListStealingIterator && Other)
```

Границы Ctags · строки 213–221

```
215 Записывает в Current значение Other.Current
216 Записывает в Next значение Other.Next
218 Записывает в Other.Current значение Other.Next = nullptr
220 Возвращает *this
```

<a id="sym-1509214"></a>

## FFileIoStoreReadRequestListStealingIterator::operator ++

Source/Runtime/PakFile/Internal/IoDispatcherFileBackendTypes.h, строка 223 · function

```
void FFileIoStoreReadRequestListStealingIterator::operator ++()
```

Передаёт управление AdvanceTo с аргументами Next. Сам вызов записан как отдельная инструкция.

AST · строки 223–226

```
225 Вызывает AdvanceTo(Next)
```

<a id="sym-1509215"></a>

## FFileIoStoreReadRequestListStealingIterator::operator *

Source/Runtime/PakFile/Internal/IoDispatcherFileBackendTypes.h, строка 228 · function

```
FFileIoStoreReadRequest * FFileIoStoreReadRequestListStealingIterator::operator *()
```

AST · строки 228–231

```
230 Возвращает Current
```

<a id="sym-1509216"></a>

## FFileIoStoreReadRequestListStealingIterator::operator ->

Source/Runtime/PakFile/Internal/IoDispatcherFileBackendTypes.h, строка 233 · function

```
FFileIoStoreReadRequest * FFileIoStoreReadRequestListStealingIterator::operator ->()
```

AST · строки 233–236

```
235 Возвращает Current
```

<a id="sym-1509217"></a>

## FFileIoStoreReadRequestListStealingIterator::operator bool

Source/Runtime/PakFile/Internal/IoDispatcherFileBackendTypes.h, строка 238 · function

```
FFileIoStoreReadRequestListStealingIterator::operator bool() const
```

Результат определяет оператор != для левого операнда Current и правого операнда nullptr.

Границы Ctags · строки 238–241

```
240 Возвращает Current != nullptr
```

<a id="sym-1509218"></a>

## FFileIoStoreReadRequestListStealingIterator::FFileIoStoreReadRequestListStealingIterator

Source/Runtime/PakFile/Internal/IoDispatcherFileBackendTypes.h, строка 246 · function

```
FFileIoStoreReadRequestListStealingIterator::FFileIoStoreReadRequestListStealingIterator(FFileIoStoreReadRequest * InHead)
```

AST · строки 246–257

```
248 Ветка препроцессора — #if CHECK_IO_STORE_READ_REQUEST_LIST_MEMBERSHIP
250   Цикл — for (FFileIoStoreReadRequest* Cursor = InHead; Cursor; Cursor = Cursor->Next)
252     Записывает в Cursor->ListCookie значение 0
256 Вызывает AdvanceTo(InHead)
```

<a id="sym-1509219"></a>

## FFileIoStoreReadRequestListStealingIterator::AdvanceTo

Source/Runtime/PakFile/Internal/IoDispatcherFileBackendTypes.h, строка 259 · function

```
void FFileIoStoreReadRequestListStealingIterator::AdvanceTo(FFileIoStoreReadRequest * NewCurrent)
```

AST · строки 259–272

```
261 Записывает в Current значение NewCurrent
262 Если (Current)
265   Записывает в Next значение Current->Next
266   Записывает в Current->Next значение nullptr
268 Иначе
270   Записывает в Next значение nullptr
```

<a id="sym-1509220"></a>

## FFileIoStoreReadRequestListIterator::FFileIoStoreReadRequestListIterator

Source/Runtime/PakFile/Internal/IoDispatcherFileBackendTypes.h, строка 281 · prototype

```
FFileIoStoreReadRequestListIterator::FFileIoStoreReadRequestListIterator(const FFileIoStoreReadRequestListIterator &)
```

Явное объявление · строки 281–281

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1509221"></a>

## FFileIoStoreReadRequestListIterator::operator =

Source/Runtime/PakFile/Internal/IoDispatcherFileBackendTypes.h, строка 282 · prototype

```
FFileIoStoreReadRequestListIterator & FFileIoStoreReadRequestListIterator::operator =(const FFileIoStoreReadRequestListIterator &)
```

Явное объявление · строки 282–282

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1509222"></a>

## FFileIoStoreReadRequestListIterator::operator ++

Source/Runtime/PakFile/Internal/IoDispatcherFileBackendTypes.h, строка 284 · function

```
void FFileIoStoreReadRequestListIterator::operator ++()
```

AST · строки 284–288

```
286 Вызывает checkf(Current->Next == Next, TEXT("FFileIoStoreReadRequestListIterator cached Next pointer != Current->Next - was list modified during iteration?"))
287 Вызывает AdvanceTo(Next)
```

<a id="sym-1509223"></a>

## FFileIoStoreReadRequestListIterator::operator *

Source/Runtime/PakFile/Internal/IoDispatcherFileBackendTypes.h, строка 290 · function

```
FFileIoStoreReadRequest * FFileIoStoreReadRequestListIterator::operator *()
```

AST · строки 290–293

```
292 Возвращает Current
```

<a id="sym-1509224"></a>

## FFileIoStoreReadRequestListIterator::operator ->

Source/Runtime/PakFile/Internal/IoDispatcherFileBackendTypes.h, строка 295 · function

```
FFileIoStoreReadRequest * FFileIoStoreReadRequestListIterator::operator ->()
```

AST · строки 295–298

```
297 Возвращает Current
```

<a id="sym-1509225"></a>

## FFileIoStoreReadRequestListIterator::operator bool

Source/Runtime/PakFile/Internal/IoDispatcherFileBackendTypes.h, строка 300 · function

```
FFileIoStoreReadRequestListIterator::operator bool() const
```

Результат определяет оператор != для левого операнда Current и правого операнда nullptr.

Границы Ctags · строки 300–303

```
302 Возвращает Current != nullptr
```

<a id="sym-1509226"></a>

## FFileIoStoreReadRequestListIterator::operator !=

Source/Runtime/PakFile/Internal/IoDispatcherFileBackendTypes.h, строка 305 · function

```
bool FFileIoStoreReadRequestListIterator::operator !=(const FFileIoStoreReadRequestListIterator & Other) const
```

Результат определяет оператор != для левого операнда Current и правого операнда Other.Current.

AST · строки 305–308

```
307 Возвращает Current != Other.Current
```

<a id="sym-1509227"></a>

## FFileIoStoreReadRequestListIterator::FFileIoStoreReadRequestListIterator

Source/Runtime/PakFile/Internal/IoDispatcherFileBackendTypes.h, строка 313 · function

```
FFileIoStoreReadRequestListIterator::FFileIoStoreReadRequestListIterator(FFileIoStoreReadRequest * InHead)
```

Передаёт управление AdvanceTo с аргументами InHead. Сам вызов записан как отдельная инструкция.

AST · строки 313–316

```
315 Вызывает AdvanceTo(InHead)
```

<a id="sym-1509228"></a>

## FFileIoStoreReadRequestListIterator::AdvanceTo

Source/Runtime/PakFile/Internal/IoDispatcherFileBackendTypes.h, строка 318 · function

```
void FFileIoStoreReadRequestListIterator::AdvanceTo(FFileIoStoreReadRequest * NewCurrent)
```

AST · строки 318–331

```
320 Записывает в Current значение NewCurrent
322 Если (Current)
325   Записывает в Next значение Current->Next
327 Иначе
329   Записывает в Next значение nullptr
```

<a id="sym-1509229"></a>

## FFileIoStoreReadRequestList::FFileIoStoreReadRequestList

Source/Runtime/PakFile/Internal/IoDispatcherFileBackendTypes.h, строка 343 · function

```
FFileIoStoreReadRequestList::FFileIoStoreReadRequestList()
```

Границы Ctags · строки 343–348

```
347 Пустое тело функции.
```

<a id="sym-1509230"></a>

## FFileIoStoreReadRequestList::FFileIoStoreReadRequestList

Source/Runtime/PakFile/Internal/IoDispatcherFileBackendTypes.h, строка 351 · prototype

```
FFileIoStoreReadRequestList::FFileIoStoreReadRequestList(const FFileIoStoreReadRequestList & Other)
```

Явное объявление · строки 351–351

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1509231"></a>

## FFileIoStoreReadRequestList::operator =

Source/Runtime/PakFile/Internal/IoDispatcherFileBackendTypes.h, строка 352 · prototype

```
FFileIoStoreReadRequestList & FFileIoStoreReadRequestList::operator =(const FFileIoStoreReadRequestList & Other)
```

Явное объявление · строки 352–352

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1509232"></a>

## FFileIoStoreReadRequestList::FFileIoStoreReadRequestList

Source/Runtime/PakFile/Internal/IoDispatcherFileBackendTypes.h, строка 354 · function

```
FFileIoStoreReadRequestList::FFileIoStoreReadRequestList(FFileIoStoreReadRequestList && Other)
```

AST · строки 354–366

```
356 Записывает в Head значение Other.Head
357 Записывает в Tail значение Other.Tail
358 Записывает в Other.Head значение Other.Tail = nullptr
360 Ветка препроцессора — #if CHECK_IO_STORE_READ_REQUEST_LIST_MEMBERSHIP
361   Цикл — for (FFileIoStoreReadRequest* Cursor = Head; Cursor; Cursor = Cursor->Next)
363     Записывает в Cursor->ListCookie значение ListCookie
```

<a id="sym-1509233"></a>

## FFileIoStoreReadRequestList::operator =

Source/Runtime/PakFile/Internal/IoDispatcherFileBackendTypes.h, строка 368 · function

```
FFileIoStoreReadRequestList & FFileIoStoreReadRequestList::operator =(FFileIoStoreReadRequestList && Other)
```

Границы Ctags · строки 368–384

```
370 Вызывает check(!Head && !Tail)
372 Записывает в Head значение Other.Head
373 Записывает в Tail значение Other.Tail
374 Записывает в Other.Head значение Other.Tail = nullptr
376 Ветка препроцессора — #if CHECK_IO_STORE_READ_REQUEST_LIST_MEMBERSHIP
377   Цикл — for (FFileIoStoreReadRequest* Cursor = Head; Cursor; Cursor = Cursor->Next)
379     Записывает в Cursor->ListCookie значение ListCookie
383 Возвращает *this
```

<a id="sym-1509234"></a>

## FFileIoStoreReadRequestList::~FFileIoStoreReadRequestList

Source/Runtime/PakFile/Internal/IoDispatcherFileBackendTypes.h, строка 387 · function

```
FFileIoStoreReadRequestList::~FFileIoStoreReadRequestList()
```

AST · строки 387–394

```
390 Цикл — for (FFileIoStoreReadRequest* Cursor = Head; Cursor; Cursor = Cursor->Next)
392   Вызывает check(Cursor->ListCookie == ListCookie)
```

<a id="sym-1509235"></a>

## FFileIoStoreReadRequestList::IsEmpty

Source/Runtime/PakFile/Internal/IoDispatcherFileBackendTypes.h, строка 397 · function

```
bool FFileIoStoreReadRequestList::IsEmpty() const
```

Результат определяет оператор == для левого операнда Head и правого операнда nullptr.

AST · строки 397–400

```
399 Возвращает Head == nullptr
```

<a id="sym-1509236"></a>

## FFileIoStoreReadRequestList::Steal

Source/Runtime/PakFile/Internal/IoDispatcherFileBackendTypes.h, строка 403 · function

```
FFileIoStoreReadRequestListStealingIterator FFileIoStoreReadRequestList::Steal()
```

AST · строки 403–415

```
405 Ветка препроцессора — #if CHECK_IO_STORE_READ_REQUEST_LIST_MEMBERSHIP
406   Цикл — for (FFileIoStoreReadRequest* Cursor = Head; Cursor; Cursor = Cursor->Next)
408     Вызывает check(Cursor->ListCookie == ListCookie)
412 Объявляет — FFileIoStoreReadRequest* OldHead = Head;
413 Вызывает Clear()
414 Возвращает FFileIoStoreReadRequestListStealingIterator(OldHead)
```

<a id="sym-1509237"></a>

## FFileIoStoreReadRequestList::CreateIterator

Source/Runtime/PakFile/Internal/IoDispatcherFileBackendTypes.h, строка 418 · function

```
FFileIoStoreReadRequestListIterator FFileIoStoreReadRequestList::CreateIterator() const
```

Возвращает результат FFileIoStoreReadRequestListIterator с аргументами Head. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 418–421

```
420 Возвращает FFileIoStoreReadRequestListIterator(Head)
```

<a id="sym-1509238"></a>

## FFileIoStoreReadRequestList::begin

Source/Runtime/PakFile/Internal/IoDispatcherFileBackendTypes.h, строка 423 · function

```
FFileIoStoreReadRequestListIterator FFileIoStoreReadRequestList::begin() const
```

Возвращает результат CreateIterator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 423–425

```
424 Возвращает CreateIterator()
```

<a id="sym-1509239"></a>

## FFileIoStoreReadRequestList::end

Source/Runtime/PakFile/Internal/IoDispatcherFileBackendTypes.h, строка 426 · function

```
FFileIoStoreReadRequestListIterator FFileIoStoreReadRequestList::end() const
```

Возвращает результат FFileIoStoreReadRequestListIterator с аргументами nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 426–428

```
427 Возвращает FFileIoStoreReadRequestListIterator(nullptr)
```

<a id="sym-1509240"></a>

## FFileIoStoreReadRequestList::PeekHead

Source/Runtime/PakFile/Internal/IoDispatcherFileBackendTypes.h, строка 430 · function

```
FFileIoStoreReadRequest * FFileIoStoreReadRequestList::PeekHead() const
```

AST · строки 430–433

```
432 Возвращает Head
```

<a id="sym-1509241"></a>

## FFileIoStoreReadRequestList::Add

Source/Runtime/PakFile/Internal/IoDispatcherFileBackendTypes.h, строка 435 · function

```
void FFileIoStoreReadRequestList::Add(FFileIoStoreReadRequest * Request)
```

AST · строки 435–454

```
437 Ветка препроцессора — #if CHECK_IO_STORE_READ_REQUEST_LIST_MEMBERSHIP
438   Вызывает check(Request->ListCookie == 0)
439   Записывает в Request->ListCookie значение ListCookie
442 Если (Tail)
444   Записывает в Tail->Next значение Request
445   Записывает в Request->Previous значение Tail
447 Иначе
449   Записывает в Head значение Request
450   Записывает в Request->Previous значение nullptr
452 Записывает в Tail значение Request
453 Записывает в Request->Next значение nullptr
```

<a id="sym-1509242"></a>

## FFileIoStoreReadRequestList::AppendSteal

Source/Runtime/PakFile/Internal/IoDispatcherFileBackendTypes.h, строка 458 · function

```
void FFileIoStoreReadRequestList::AppendSteal(FFileIoStoreReadRequestList & List)
```

AST · строки 458–466

```
460 Если (List.Head)
462   Объявляет — FFileIoStoreReadRequest *ListHead = List.Head, *ListTail = List.Tail;
463   Вызывает List.Clear()
464   Вызывает AppendSteal(ListHead, ListTail)
```

<a id="sym-1509243"></a>

## FFileIoStoreReadRequestList::Remove

Source/Runtime/PakFile/Internal/IoDispatcherFileBackendTypes.h, строка 468 · function

```
void FFileIoStoreReadRequestList::Remove(FFileIoStoreReadRequest * Request)
```

AST · строки 468–508

```
470 Ветка препроцессора — #if CHECK_IO_STORE_READ_REQUEST_LIST_MEMBERSHIP
471   Вызывает check(Request)
472   Вызывает check(Request->ListCookie == ListCookie)
473   Записывает в Request->ListCookie значение 0
476 Если (Head == Request && Tail == Request)
478   Вызывает check(Request->Next == nullptr)
479   Вызывает check(Request->Previous == nullptr)
481   Записывает в Head значение Tail = nullptr
483 Иначе
483   Если (Head == Request)
485     Вызывает check(Request->Previous == nullptr)
487     Записывает в Head значение Request->Next
488     Записывает в Head->Previous значение nullptr
489     Записывает в Request->Next значение nullptr
491   Иначе
491     Если (Tail == Request)
493       Вызывает check(Request->Next == nullptr)
495       Записывает в Tail значение Request->Previous
496       Записывает в Tail->Next значение nullptr
497       Записывает в Request->Previous значение nullptr
499     Иначе
501       Вызывает check(Request->Next != nullptr && Request->Previous != nullptr)
503       Записывает в Request->Next->Previous значение Request->Previous
504       Записывает в Request->Previous->Next значение Request->Next
506       Записывает в Request->Next значение Request->Previous = nullptr
```

<a id="sym-1509244"></a>

## FFileIoStoreReadRequestList::Clear

Source/Runtime/PakFile/Internal/IoDispatcherFileBackendTypes.h, строка 510 · function

```
void FFileIoStoreReadRequestList::Clear()
```

AST · строки 510–520

```
512 Ветка препроцессора — #if CHECK_IO_STORE_READ_REQUEST_LIST_MEMBERSHIP
513   Цикл — for (FFileIoStoreReadRequest* Cursor = Head; Cursor; Cursor = Cursor->Next)
515     Вызывает check(Cursor->ListCookie == ListCookie)
516     Записывает в Cursor->ListCookie значение 0
519 Записывает в Head значение Tail = nullptr
```

<a id="sym-1509245"></a>

## FFileIoStoreReadRequestList::AppendSteal

Source/Runtime/PakFile/Internal/IoDispatcherFileBackendTypes.h, строка 531 · function

```
void FFileIoStoreReadRequestList::AppendSteal(FFileIoStoreReadRequest * ListHead,FFileIoStoreReadRequest * ListTail)
```

AST · строки 531–559

```
533 Вызывает check(ListHead)
534 Вызывает check(ListTail)
535 Вызывает check(!ListTail->Next)
536 Вызывает check(!ListHead->Previous)
537 Вызывает check(ListTail == ListHead || ListTail->Previous != nullptr)
538 Вызывает check(ListTail == ListHead || ListHead->Next != nullptr)
540 Ветка препроцессора — #if CHECK_IO_STORE_READ_REQUEST_LIST_MEMBERSHIP
541   Цикл — for (FFileIoStoreReadRequest* Cursor = ListHead; Cursor; Cursor = Cursor->Next)
543     Вызывает check(Cursor->ListCookie == 0)
544     Записывает в Cursor->ListCookie значение ListCookie
548 Если (Tail)
550   Записывает в Tail->Next значение ListHead
551   Записывает в ListHead->Previous значение Tail
553 Иначе
555   Записывает в Head значение ListHead
556   Записывает в ListHead->Previous значение nullptr
558 Записывает в Tail значение ListTail
```

<a id="sym-1509246"></a>

## FFileIoStoreBufferAllocator::FFileIoStoreBufferAllocator

Source/Runtime/PakFile/Internal/IoDispatcherFileBackendTypes.h, строка 567 · function

```
FFileIoStoreBufferAllocator::FFileIoStoreBufferAllocator(FFileIoStoreStats & InStats)
```

AST · строки 567–570

```
568 Инициализирует — : Stats(InStats)
569 Пустое тело функции.
```

<a id="sym-1509247"></a>

## FFileIoStoreBufferAllocator::Initialize

Source/Runtime/PakFile/Internal/IoDispatcherFileBackendTypes.h, строка 572 · prototype

```
void FFileIoStoreBufferAllocator::Initialize(uint64 MemorySize,uint64 BufferSize,uint32 BufferAlignment)
```

[Разбор связанной реализации](symbols-1510.md#sym-1509840)

<a id="sym-1509248"></a>

## FFileIoStoreBufferAllocator::AllocBuffer

Source/Runtime/PakFile/Internal/IoDispatcherFileBackendTypes.h, строка 573 · prototype

```
FFileIoStoreBuffer * FFileIoStoreBufferAllocator::AllocBuffer()
```

[Разбор связанной реализации](symbols-1510.md#sym-1509841)

<a id="sym-1509249"></a>

## FFileIoStoreBufferAllocator::FreeBuffer

Source/Runtime/PakFile/Internal/IoDispatcherFileBackendTypes.h, строка 574 · prototype

```
void FFileIoStoreBufferAllocator::FreeBuffer(FFileIoStoreBuffer * Buffer)
```

[Разбор связанной реализации](symbols-1510.md#sym-1509842)

<a id="sym-1509250"></a>

## FFileIoStoreBufferAllocator::GetBufferSize

Source/Runtime/PakFile/Internal/IoDispatcherFileBackendTypes.h, строка 575 · function

```
uint64 FFileIoStoreBufferAllocator::GetBufferSize() const
```

AST · строки 575–575

```
575 Возвращает BufferSize
```

<a id="sym-1509251"></a>

## FFileIoStoreBlockCache::FFileIoStoreBlockCache

Source/Runtime/PakFile/Internal/IoDispatcherFileBackendTypes.h, строка 588 · prototype

```
FFileIoStoreBlockCache::FFileIoStoreBlockCache(FFileIoStoreStats & Stats)
```

[Разбор связанной реализации](symbols-1510.md#sym-1509843)

<a id="sym-1509252"></a>

## FFileIoStoreBlockCache::~FFileIoStoreBlockCache

Source/Runtime/PakFile/Internal/IoDispatcherFileBackendTypes.h, строка 589 · prototype

```
FFileIoStoreBlockCache::~FFileIoStoreBlockCache()
```

[Разбор связанной реализации](symbols-1510.md#sym-1509844)

<a id="sym-1509253"></a>

## FFileIoStoreBlockCache::Initialize

Source/Runtime/PakFile/Internal/IoDispatcherFileBackendTypes.h, строка 591 · prototype

```
void FFileIoStoreBlockCache::Initialize(uint64 CacheMemorySize,uint64 ReadBufferSize)
```

[Разбор связанной реализации](symbols-1510.md#sym-1509845)

<a id="sym-1509254"></a>

## FFileIoStoreBlockCache::Read

Source/Runtime/PakFile/Internal/IoDispatcherFileBackendTypes.h, строка 592 · prototype

```
bool FFileIoStoreBlockCache::Read(FFileIoStoreReadRequest * Block)
```

[Разбор связанной реализации](symbols-1510.md#sym-1509846)

<a id="sym-1509255"></a>

## FFileIoStoreBlockCache::Store

Source/Runtime/PakFile/Internal/IoDispatcherFileBackendTypes.h, строка 593 · prototype

```
void FFileIoStoreBlockCache::Store(const FFileIoStoreReadRequest * Block)
```

[Разбор связанной реализации](symbols-1510.md#sym-1509847)

<a id="sym-1509256"></a>

## FFileIoStoreReadRequestSortKey::FFileIoStoreReadRequestSortKey

Source/Runtime/PakFile/Internal/IoDispatcherFileBackendTypes.h, строка 618 · function

```
FFileIoStoreReadRequestSortKey::FFileIoStoreReadRequestSortKey()
```

AST · строки 618–618

```
618 Пустое тело функции.
```

<a id="sym-1509257"></a>

## FFileIoStoreReadRequestSortKey::FFileIoStoreReadRequestSortKey

Source/Runtime/PakFile/Internal/IoDispatcherFileBackendTypes.h, строка 619 · function

```
FFileIoStoreReadRequestSortKey::FFileIoStoreReadRequestSortKey(FFileIoStoreReadRequest * Request)
```

AST · строки 619–622

```
620 Инициализирует — : Offset(Request->Offset), Handle(Request->ContainerFilePartition->FileHandle), Priority(Request->Priority)
621 Пустое тело функции.
```

<a id="sym-1509258"></a>

## FFileIoStoreOffsetSortedRequestQueue::FFileIoStoreOffsetSortedRequestQueue

Source/Runtime/PakFile/Internal/IoDispatcherFileBackendTypes.h, строка 629 · prototype

```
FFileIoStoreOffsetSortedRequestQueue::FFileIoStoreOffsetSortedRequestQueue(int32 InPriority)
```

[Разбор связанной реализации](symbols-1510.md#sym-1509849)

<a id="sym-1509259"></a>

## FFileIoStoreOffsetSortedRequestQueue::FFileIoStoreOffsetSortedRequestQueue

Source/Runtime/PakFile/Internal/IoDispatcherFileBackendTypes.h, строка 630 · prototype

```
FFileIoStoreOffsetSortedRequestQueue::FFileIoStoreOffsetSortedRequestQueue(const FFileIoStoreOffsetSortedRequestQueue &)
```

Явное объявление · строки 630–630

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1509260"></a>

## FFileIoStoreOffsetSortedRequestQueue::FFileIoStoreOffsetSortedRequestQueue

Source/Runtime/PakFile/Internal/IoDispatcherFileBackendTypes.h, строка 631 · prototype

```
FFileIoStoreOffsetSortedRequestQueue::FFileIoStoreOffsetSortedRequestQueue(FFileIoStoreOffsetSortedRequestQueue &&)
```

Явное объявление · строки 631–631

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1509261"></a>

## FFileIoStoreOffsetSortedRequestQueue::operator =

Source/Runtime/PakFile/Internal/IoDispatcherFileBackendTypes.h, строка 632 · prototype

```
FFileIoStoreOffsetSortedRequestQueue & FFileIoStoreOffsetSortedRequestQueue::operator =(const FFileIoStoreOffsetSortedRequestQueue &)
```

Явное объявление · строки 632–632

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1509262"></a>

## FFileIoStoreOffsetSortedRequestQueue::operator =

Source/Runtime/PakFile/Internal/IoDispatcherFileBackendTypes.h, строка 633 · prototype

```
FFileIoStoreOffsetSortedRequestQueue & FFileIoStoreOffsetSortedRequestQueue::operator =(FFileIoStoreOffsetSortedRequestQueue &&)
```

Явное объявление · строки 633–633

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1509263"></a>

## FFileIoStoreOffsetSortedRequestQueue::GetPriority

Source/Runtime/PakFile/Internal/IoDispatcherFileBackendTypes.h, строка 635 · function

```
int32 FFileIoStoreOffsetSortedRequestQueue::GetPriority() const
```

AST · строки 635–635

```
635 Возвращает Priority
```

<a id="sym-1509264"></a>

## FFileIoStoreOffsetSortedRequestQueue::IsEmpty

Source/Runtime/PakFile/Internal/IoDispatcherFileBackendTypes.h, строка 636 · function

```
bool FFileIoStoreOffsetSortedRequestQueue::IsEmpty() const
```

AST · строки 636–636

```
636 Возвращает Requests.Num() == 0
```

<a id="sym-1509265"></a>

## FFileIoStoreOffsetSortedRequestQueue::StealRequests

Source/Runtime/PakFile/Internal/IoDispatcherFileBackendTypes.h, строка 639 · prototype

```
TArray<FFileIoStoreReadRequest * > FFileIoStoreOffsetSortedRequestQueue::StealRequests()
```

[Разбор связанной реализации](symbols-1510.md#sym-1509850)

Комментарий исходника

```
Remove all requests from this container and return them, for switching to a different queue scheme
```

<a id="sym-1509266"></a>

## FFileIoStoreOffsetSortedRequestQueue::RemoveMisprioritizedRequests

Source/Runtime/PakFile/Internal/IoDispatcherFileBackendTypes.h, строка 641 · prototype

```
TArray<FFileIoStoreReadRequest * > FFileIoStoreOffsetSortedRequestQueue::RemoveMisprioritizedRequests()
```

[Разбор связанной реализации](symbols-1510.md#sym-1509851)

Комментарий исходника

```
Remove all requests whose priority has been changed to something other than the Priority of this queue
```

<a id="sym-1509267"></a>

## FFileIoStoreOffsetSortedRequestQueue::RemoveCancelledRequests

Source/Runtime/PakFile/Internal/IoDispatcherFileBackendTypes.h, строка 642 · prototype

```
void FFileIoStoreOffsetSortedRequestQueue::RemoveCancelledRequests(TArray<FFileIoStoreReadRequest * > & OutCancelled)
```

[Разбор связанной реализации](symbols-1510.md#sym-1509852)

<a id="sym-1509268"></a>

## FFileIoStoreOffsetSortedRequestQueue::Pop

Source/Runtime/PakFile/Internal/IoDispatcherFileBackendTypes.h, строка 644 · prototype

```
FFileIoStoreReadRequest * FFileIoStoreOffsetSortedRequestQueue::Pop(FFileIoStoreReadRequestSortKey LastSortKey)
```

[Разбор связанной реализации](symbols-1510.md#sym-1509854)

<a id="sym-1509269"></a>

## FFileIoStoreOffsetSortedRequestQueue::Push

Source/Runtime/PakFile/Internal/IoDispatcherFileBackendTypes.h, строка 645 · prototype

```
void FFileIoStoreOffsetSortedRequestQueue::Push(FFileIoStoreReadRequest * Request)
```

[Разбор связанной реализации](symbols-1510.md#sym-1509855)

<a id="sym-1509270"></a>

## FFileIoStoreOffsetSortedRequestQueue::HandleContainerUnmounted

Source/Runtime/PakFile/Internal/IoDispatcherFileBackendTypes.h, строка 646 · prototype

```
int32 FFileIoStoreOffsetSortedRequestQueue::HandleContainerUnmounted(const FFileIoStoreContainerFile & ContainerFile)
```

[Разбор связанной реализации](symbols-1510.md#sym-1509857)

<a id="sym-1509271"></a>

## FFileIoStoreOffsetSortedRequestQueue::GetNextInternal

Source/Runtime/PakFile/Internal/IoDispatcherFileBackendTypes.h, строка 659 · prototype

```
FFileIoStoreReadRequest * FFileIoStoreOffsetSortedRequestQueue::GetNextInternal(FFileIoStoreReadRequestSortKey LastSortKey,bool bPop)
```

[Разбор связанной реализации](symbols-1510.md#sym-1509853)

<a id="sym-1509272"></a>

## FFileIoStoreOffsetSortedRequestQueue::RequestSortProjection

Source/Runtime/PakFile/Internal/IoDispatcherFileBackendTypes.h, строка 661 · function

```
FFileIoStoreReadRequestSortKey FFileIoStoreOffsetSortedRequestQueue::RequestSortProjection(FFileIoStoreReadRequest * Request)
```

Возвращает результат FFileIoStoreReadRequestSortKey с аргументами Request. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 661–661

```
661 Возвращает FFileIoStoreReadRequestSortKey(Request)
```

<a id="sym-1509273"></a>

## FFileIoStoreOffsetSortedRequestQueue::RequestSortPredicate

Source/Runtime/PakFile/Internal/IoDispatcherFileBackendTypes.h, строка 662 · prototype

```
bool FFileIoStoreOffsetSortedRequestQueue::RequestSortPredicate(const FFileIoStoreReadRequestSortKey & A,const FFileIoStoreReadRequestSortKey & B)
```

[Разбор связанной реализации](symbols-1510.md#sym-1509848)

<a id="sym-1509274"></a>

## FFileIoStoreRequestQueue::Pop

Source/Runtime/PakFile/Internal/IoDispatcherFileBackendTypes.h, строка 668 · prototype

```
FFileIoStoreReadRequest * FFileIoStoreRequestQueue::Pop()
```

[Разбор связанной реализации](symbols-1510.md#sym-1509861)

<a id="sym-1509275"></a>

## FFileIoStoreRequestQueue::PopCancelled

Source/Runtime/PakFile/Internal/IoDispatcherFileBackendTypes.h, строка 669 · prototype

```
void FFileIoStoreRequestQueue::PopCancelled(TArray<FFileIoStoreReadRequest * > & OutCancelled)
```

[Разбор связанной реализации](symbols-1510.md#sym-1509862)

<a id="sym-1509276"></a>

## FFileIoStoreRequestQueue::Push

Source/Runtime/PakFile/Internal/IoDispatcherFileBackendTypes.h, строка 670 · prototype

```
void FFileIoStoreRequestQueue::Push(FFileIoStoreReadRequest & Request)
```

[Разбор связанной реализации](symbols-1510.md#sym-1509865)

<a id="sym-1509277"></a>

## FFileIoStoreRequestQueue::Push

Source/Runtime/PakFile/Internal/IoDispatcherFileBackendTypes.h, строка 671 · prototype

```
void FFileIoStoreRequestQueue::Push(FFileIoStoreReadRequestList & Requests)
```

[Разбор связанной реализации](symbols-1510.md#sym-1509866)

<a id="sym-1509278"></a>

## FFileIoStoreRequestQueue::UpdateOrder

Source/Runtime/PakFile/Internal/IoDispatcherFileBackendTypes.h, строка 672 · prototype

```
void FFileIoStoreRequestQueue::UpdateOrder()
```

[Разбор связанной реализации](symbols-1510.md#sym-1509867)

<a id="sym-1509279"></a>

## FFileIoStoreRequestQueue::Lock

Source/Runtime/PakFile/Internal/IoDispatcherFileBackendTypes.h, строка 673 · prototype

```
void FFileIoStoreRequestQueue::Lock()
```

[Разбор связанной реализации](symbols-1510.md#sym-1509870)

<a id="sym-1509280"></a>

## FFileIoStoreRequestQueue::Unlock

Source/Runtime/PakFile/Internal/IoDispatcherFileBackendTypes.h, строка 674 · prototype

```
void FFileIoStoreRequestQueue::Unlock()
```

[Разбор связанной реализации](symbols-1510.md#sym-1509871)

<a id="sym-1509281"></a>

## FFileIoStoreRequestQueue::HandleContainerUnmounted

Source/Runtime/PakFile/Internal/IoDispatcherFileBackendTypes.h, строка 675 · prototype

```
int32 FFileIoStoreRequestQueue::HandleContainerUnmounted(const FFileIoStoreContainerFile & ContainerFile)
```

[Разбор связанной реализации](symbols-1510.md#sym-1509872)

<a id="sym-1509282"></a>

## FFileIoStoreRequestQueue::QueueSortFunc

Source/Runtime/PakFile/Internal/IoDispatcherFileBackendTypes.h, строка 678 · function

```
bool FFileIoStoreRequestQueue::QueueSortFunc(const FFileIoStoreReadRequest & A,const FFileIoStoreReadRequest & B)
```

AST · строки 678–685

```
680 Если (A.Priority == B.Priority)
682   Возвращает A.Sequence < B.Sequence
684 Возвращает A.Priority > B.Priority
```

<a id="sym-1509283"></a>

## FFileIoStoreRequestQueue::UpdateSortRequestsByOffset

Source/Runtime/PakFile/Internal/IoDispatcherFileBackendTypes.h, строка 686 · prototype

```
void FFileIoStoreRequestQueue::UpdateSortRequestsByOffset()
```

[Разбор связанной реализации](symbols-1510.md#sym-1509858)

<a id="sym-1509284"></a>

## FFileIoStoreRequestQueue::PushToPriorityQueues

Source/Runtime/PakFile/Internal/IoDispatcherFileBackendTypes.h, строка 687 · prototype

```
void FFileIoStoreRequestQueue::PushToPriorityQueues(FFileIoStoreReadRequest * Request)
```

[Разбор связанной реализации](symbols-1510.md#sym-1509864)

<a id="sym-1509285"></a>

## FFileIoStoreRequestQueue::QueuePriorityProjection

Source/Runtime/PakFile/Internal/IoDispatcherFileBackendTypes.h, строка 688 · function

```
int32 FFileIoStoreRequestQueue::QueuePriorityProjection(const FFileIoStoreOffsetSortedRequestQueue & A)
```

Возвращает результат A.GetPriority без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 688–688

```
688 Возвращает A.GetPriority()
```

<a id="sym-1509286"></a>

## FFileIoStoreReadRequestLink::FFileIoStoreReadRequestLink

Source/Runtime/PakFile/Internal/IoDispatcherFileBackendTypes.h, строка 711 · function

```
FFileIoStoreReadRequestLink::FFileIoStoreReadRequestLink(FFileIoStoreReadRequest & InReadRequest)
```

AST · строки 711–714

```
712 Инициализирует — : ReadRequest(InReadRequest)
713 Пустое тело функции.
```

<a id="sym-1509287"></a>

## FFileIoStoreRequestAllocator::GetLiveReadRequestsCount

Source/Runtime/PakFile/Internal/IoDispatcherFileBackendTypes.h, строка 723 · function

```
int64 FFileIoStoreRequestAllocator::GetLiveReadRequestsCount() const
```

AST · строки 723–726

```
725 Возвращает LiveReadRequestsCount
```

<a id="sym-1509288"></a>

## FFileIoStoreRequestAllocator::AllocResolvedRequest

Source/Runtime/PakFile/Internal/IoDispatcherFileBackendTypes.h, строка 729 · function

```
FFileIoStoreResolvedRequest * FFileIoStoreRequestAllocator::AllocResolvedRequest(FIoRequestImpl & InDispatcherRequest,FFileIoStoreContainerFile * InContainerFile,uint64 InResolvedOffset,uint64 InResolvedSize,int32 InPriority)
```

Возвращает результат ResolvedRequestAllocator.Construct с аргументами  InDispatcherRequest, InContainerFile, InResolvedOffset, InResolvedSize, InPriority. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 729–742

```
736 Возвращает ResolvedRequestAllocator.Construct( InDispatcherRequest, InContainerFile, InResolvedOffset, InResolvedSize, InPriority)
```

<a id="sym-1509289"></a>

## FFileIoStoreRequestAllocator::Free

Source/Runtime/PakFile/Internal/IoDispatcherFileBackendTypes.h, строка 744 · function

```
void FFileIoStoreRequestAllocator::Free(FFileIoStoreResolvedRequest * ResolvedRequest)
```

Передаёт управление ResolvedRequestAllocator.Destroy с аргументами ResolvedRequest. Сам вызов записан как отдельная инструкция.

AST · строки 744–747

```
746 Вызывает ResolvedRequestAllocator.Destroy(ResolvedRequest)
```

<a id="sym-1509290"></a>

## FFileIoStoreRequestAllocator::AllocReadRequest

Source/Runtime/PakFile/Internal/IoDispatcherFileBackendTypes.h, строка 749 · function

```
FFileIoStoreReadRequest * FFileIoStoreRequestAllocator::AllocReadRequest()
```

AST · строки 749–754

```
752 Операция — ++LiveReadRequestsCount
753 Возвращает ReadRequestAllocator.Construct()
```

<a id="sym-1509291"></a>

## FFileIoStoreRequestAllocator::Free

Source/Runtime/PakFile/Internal/IoDispatcherFileBackendTypes.h, строка 756 · function

```
void FFileIoStoreRequestAllocator::Free(FFileIoStoreReadRequest * ReadRequest)
```

AST · строки 756–761

```
759 Вызывает ReadRequestAllocator.Destroy(ReadRequest)
760 Операция — --LiveReadRequestsCount
```

<a id="sym-1509292"></a>

## FFileIoStoreRequestAllocator::AllocCompressedBlock

Source/Runtime/PakFile/Internal/IoDispatcherFileBackendTypes.h, строка 763 · function

```
FFileIoStoreCompressedBlock * FFileIoStoreRequestAllocator::AllocCompressedBlock()
```

Возвращает результат CompressedBlockAllocator.Construct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 763–767

```
766 Возвращает CompressedBlockAllocator.Construct()
```

<a id="sym-1509293"></a>

## FFileIoStoreRequestAllocator::Free

Source/Runtime/PakFile/Internal/IoDispatcherFileBackendTypes.h, строка 769 · function

```
void FFileIoStoreRequestAllocator::Free(FFileIoStoreCompressedBlock * CompressedBlock)
```

Передаёт управление CompressedBlockAllocator.Destroy с аргументами CompressedBlock. Сам вызов записан как отдельная инструкция.

AST · строки 769–773

```
772 Вызывает CompressedBlockAllocator.Destroy(CompressedBlock)
```

<a id="sym-1509294"></a>

## FFileIoStoreRequestAllocator::AllocRequestLink

Source/Runtime/PakFile/Internal/IoDispatcherFileBackendTypes.h, строка 775 · function

```
FFileIoStoreReadRequestLink * FFileIoStoreRequestAllocator::AllocRequestLink(FFileIoStoreReadRequest * ReadRequest)
```

AST · строки 775–779

```
777 Вызывает check(ReadRequest)
778 Возвращает RequestLinkAllocator.Construct(*ReadRequest)
```

<a id="sym-1509295"></a>

## FFileIoStoreRequestAllocator::Free

Source/Runtime/PakFile/Internal/IoDispatcherFileBackendTypes.h, строка 781 · function

```
void FFileIoStoreRequestAllocator::Free(FFileIoStoreReadRequestLink * RequestLink)
```

Передаёт управление RequestLinkAllocator.Destroy с аргументами RequestLink. Сам вызов записан как отдельная инструкция.

AST · строки 781–784

```
783 Вызывает RequestLinkAllocator.Destroy(RequestLink)
```

<a id="sym-1509296"></a>

## FFileIoStoreResolvedRequest::FFileIoStoreResolvedRequest

Source/Runtime/PakFile/Internal/IoDispatcherFileBackendTypes.h, строка 797 · prototype

```
FFileIoStoreResolvedRequest::FFileIoStoreResolvedRequest(FIoRequestImpl & InDispatcherRequest,FFileIoStoreContainerFile * InContainerFile,uint64 InResolvedOffset,uint64 InResolvedSize,int32 InPriority)
```

[Разбор связанной реализации](symbols-1510.md#sym-1509887)

<a id="sym-1509297"></a>

## FFileIoStoreResolvedRequest::GetContainerFile

Source/Runtime/PakFile/Internal/IoDispatcherFileBackendTypes.h, строка 804 · function

```
const FFileIoStoreContainerFile * FFileIoStoreResolvedRequest::GetContainerFile() const
```

AST · строки 804–807

```
806 Возвращает ContainerFile
```

<a id="sym-1509298"></a>

## FFileIoStoreResolvedRequest::GetContainerFile

Source/Runtime/PakFile/Internal/IoDispatcherFileBackendTypes.h, строка 809 · function

```
FFileIoStoreContainerFile * FFileIoStoreResolvedRequest::GetContainerFile()
```

AST · строки 809–812

```
811 Возвращает ContainerFile
```

<a id="sym-1509299"></a>

## FFileIoStoreResolvedRequest::GetResolvedOffset

Source/Runtime/PakFile/Internal/IoDispatcherFileBackendTypes.h, строка 814 · function

```
uint64 FFileIoStoreResolvedRequest::GetResolvedOffset() const
```

AST · строки 814–817

```
816 Возвращает ResolvedOffset
```

<a id="sym-1509300"></a>

## FFileIoStoreResolvedRequest::GetResolvedSize

Source/Runtime/PakFile/Internal/IoDispatcherFileBackendTypes.h, строка 819 · function

```
uint64 FFileIoStoreResolvedRequest::GetResolvedSize() const
```

AST · строки 819–822

```
821 Возвращает ResolvedSize
```

<a id="sym-1509301"></a>

## FFileIoStoreResolvedRequest::GetPriority

Source/Runtime/PakFile/Internal/IoDispatcherFileBackendTypes.h, строка 824 · function

```
int32 FFileIoStoreResolvedRequest::GetPriority() const
```

AST · строки 824–827

```
826 Возвращает Priority
```

<a id="sym-1509302"></a>

## FFileIoStoreResolvedRequest::HasBuffer

Source/Runtime/PakFile/Internal/IoDispatcherFileBackendTypes.h, строка 829 · function

```
bool FFileIoStoreResolvedRequest::HasBuffer() const
```

AST · строки 829–833

```
831 Вызывает check(DispatcherRequest)
832 Возвращает DispatcherRequest->HasBuffer()
```

<a id="sym-1509303"></a>

## FFileIoStoreResolvedRequest::CreateBuffer

Source/Runtime/PakFile/Internal/IoDispatcherFileBackendTypes.h, строка 835 · function

```
void FFileIoStoreResolvedRequest::CreateBuffer(uint64 Size)
```

AST · строки 835–839

```
837 Вызывает check(DispatcherRequest)
838 Вызывает DispatcherRequest->CreateBuffer(Size)
```

<a id="sym-1509304"></a>

## FFileIoStoreResolvedRequest::GetBuffer

Source/Runtime/PakFile/Internal/IoDispatcherFileBackendTypes.h, строка 841 · function

```
FIoBuffer & FFileIoStoreResolvedRequest::GetBuffer()
```

Границы Ctags · строки 841–845

```
843 Вызывает check(DispatcherRequest)
844 Возвращает DispatcherRequest->GetBuffer()
```

<a id="sym-1509305"></a>

## FFileIoStoreResolvedRequest::AddReadRequestLink

Source/Runtime/PakFile/Internal/IoDispatcherFileBackendTypes.h, строка 847 · prototype

```
void FFileIoStoreResolvedRequest::AddReadRequestLink(FFileIoStoreReadRequestLink * ReadRequestLink)
```

[Разбор связанной реализации](symbols-1510.md#sym-1509888)

<a id="sym-1509306"></a>

## FFileIoStoreStats::FFileIoStoreStats

Source/Runtime/PakFile/Internal/IoDispatcherFileBackendTypes.h, строка 871 · prototype

```
FFileIoStoreStats::FFileIoStoreStats()
```

[Разбор связанной реализации](symbols-1510.md#sym-1509939)

<a id="sym-1509307"></a>

## FFileIoStoreStats::~FFileIoStoreStats

Source/Runtime/PakFile/Internal/IoDispatcherFileBackendTypes.h, строка 872 · prototype

```
FFileIoStoreStats::~FFileIoStoreStats()
```

[Разбор связанной реализации](symbols-1510.md#sym-1509940)

<a id="sym-1509308"></a>

## FFileIoStoreStats::OnFilesystemReadStarted

Source/Runtime/PakFile/Internal/IoDispatcherFileBackendTypes.h, строка 875 · prototype

```
void FFileIoStoreStats::OnFilesystemReadStarted(const FFileIoStoreReadRequest * Request)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1510.md#sym-1509327) · [вариант 2](symbols-1510.md#sym-1509942)

Комментарий исходника

```
Called by the backend when underlying file system reads start
```

<a id="sym-1509309"></a>

## FFileIoStoreStats::OnFilesystemReadsStarted

Source/Runtime/PakFile/Internal/IoDispatcherFileBackendTypes.h, строка 876 · prototype

```
void FFileIoStoreStats::OnFilesystemReadsStarted(const FFileIoStoreReadRequestList & Requests)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1510.md#sym-1509328) · [вариант 2](symbols-1510.md#sym-1509943)

<a id="sym-1509310"></a>

## FFileIoStoreStats::OnFilesystemReadCompleted

Source/Runtime/PakFile/Internal/IoDispatcherFileBackendTypes.h, строка 878 · prototype

```
void FFileIoStoreStats::OnFilesystemReadCompleted(const FFileIoStoreReadRequest * Request)
```

[Разбор связанной реализации](symbols-1510.md#sym-1509329)

Комментарий исходника

```
Called by the backend when underlying filesystem reads complete, possibly already decompressed on some systems
```

<a id="sym-1509311"></a>

## FFileIoStoreStats::OnFilesystemReadsCompleted

Source/Runtime/PakFile/Internal/IoDispatcherFileBackendTypes.h, строка 879 · prototype

```
void FFileIoStoreStats::OnFilesystemReadsCompleted(const FFileIoStoreReadRequestList & CompletedRequests)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1510.md#sym-1509330) · [вариант 2](symbols-1510.md#sym-1509945)

<a id="sym-1509312"></a>

## FFileIoStoreStats::OnReadRequestsQueued

Source/Runtime/PakFile/Internal/IoDispatcherFileBackendTypes.h, строка 887 · prototype

```
void FFileIoStoreStats::OnReadRequestsQueued(const FFileIoStoreReadRequestList & Requests)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1510.md#sym-1509331) · [вариант 2](symbols-1510.md#sym-1509941)

<a id="sym-1509313"></a>

## FFileIoStoreStats::OnReadRequestsCompleted

Source/Runtime/PakFile/Internal/IoDispatcherFileBackendTypes.h, строка 888 · prototype

```
void FFileIoStoreStats::OnReadRequestsCompleted(const FFileIoStoreReadRequestList & Requests)
```

[Разбор связанной реализации](symbols-1510.md#sym-1509332)

<a id="sym-1509314"></a>

## FFileIoStoreStats::OnDecompressQueued

Source/Runtime/PakFile/Internal/IoDispatcherFileBackendTypes.h, строка 889 · prototype

```
void FFileIoStoreStats::OnDecompressQueued(const FFileIoStoreCompressedBlock * CompressedBlock)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1510.md#sym-1509333) · [вариант 2](symbols-1510.md#sym-1509947)

<a id="sym-1509315"></a>

## FFileIoStoreStats::OnDecompressComplete

Source/Runtime/PakFile/Internal/IoDispatcherFileBackendTypes.h, строка 890 · prototype

```
void FFileIoStoreStats::OnDecompressComplete(const FFileIoStoreCompressedBlock * CompressedBlock)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1510.md#sym-1509334) · [вариант 2](symbols-1510.md#sym-1509948)

<a id="sym-1509316"></a>

## FFileIoStoreStats::OnBytesScattered

Source/Runtime/PakFile/Internal/IoDispatcherFileBackendTypes.h, строка 893 · prototype

```
void FFileIoStoreStats::OnBytesScattered(int64 BytesScattered)
```

[Разбор связанной реализации](symbols-1510.md#sym-1509335)

Комментарий исходника

```
Bytes were copied into the buffer provided to users of the io system
```

<a id="sym-1509317"></a>

## FFileIoStoreStats::OnBlockCacheStore

Source/Runtime/PakFile/Internal/IoDispatcherFileBackendTypes.h, строка 895 · prototype

```
void FFileIoStoreStats::OnBlockCacheStore(uint64 NumBytes)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1510.md#sym-1509336) · [вариант 2](symbols-1510.md#sym-1509950)

Комментарий исходника

```
Record stats for block cache hit/miss rate & data throughput
```

<a id="sym-1509318"></a>

## FFileIoStoreStats::OnBlockCacheHit

Source/Runtime/PakFile/Internal/IoDispatcherFileBackendTypes.h, строка 896 · prototype

```
void FFileIoStoreStats::OnBlockCacheHit(uint64 NumBytes)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1510.md#sym-1509337) · [вариант 2](symbols-1510.md#sym-1509951)

<a id="sym-1509319"></a>

## FFileIoStoreStats::OnBlockCacheMiss

Source/Runtime/PakFile/Internal/IoDispatcherFileBackendTypes.h, строка 897 · prototype

```
void FFileIoStoreStats::OnBlockCacheMiss(uint64 NumBytes)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1510.md#sym-1509338) · [вариант 2](symbols-1510.md#sym-1509952)

<a id="sym-1509320"></a>

## FFileIoStoreStats::OnSequentialRead

Source/Runtime/PakFile/Internal/IoDispatcherFileBackendTypes.h, строка 900 · prototype

```
void FFileIoStoreStats::OnSequentialRead()
```

Комментарий исходника

```
A read was started without seeking
```

<a id="sym-1509321"></a>

## FFileIoStoreStats::OnSeek

Source/Runtime/PakFile/Internal/IoDispatcherFileBackendTypes.h, строка 902 · prototype

```
void FFileIoStoreStats::OnSeek(uint64 LastOffset,uint64 NewOffset)
```

Комментарий исходника

```
A read was started and was either a forward or reverse seek
```

<a id="sym-1509322"></a>

## FFileIoStoreStats::OnHandleChangeSeek

Source/Runtime/PakFile/Internal/IoDispatcherFileBackendTypes.h, строка 904 · prototype

```
void FFileIoStoreStats::OnHandleChangeSeek()
```

Комментарий исходника

```
A read was started from a different file handle from the last one we used
```

<a id="sym-1509323"></a>

## FFileIoStoreStats::OnTocMounted

Source/Runtime/PakFile/Internal/IoDispatcherFileBackendTypes.h, строка 906 · prototype

```
void FFileIoStoreStats::OnTocMounted(uint64 AllocatedSize)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1510.md#sym-1509339) · [вариант 2](symbols-1510.md#sym-1509953)

<a id="sym-1509324"></a>

## FFileIoStoreStats::OnTocUnmounted

Source/Runtime/PakFile/Internal/IoDispatcherFileBackendTypes.h, строка 907 · prototype

```
void FFileIoStoreStats::OnTocUnmounted(uint64 AllocatedSize)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1510.md#sym-1509340) · [вариант 2](symbols-1510.md#sym-1509954)

<a id="sym-1509325"></a>

## FFileIoStoreStats::OnBufferReleased

Source/Runtime/PakFile/Internal/IoDispatcherFileBackendTypes.h, строка 909 · prototype

```
void FFileIoStoreStats::OnBufferReleased()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1510.md#sym-1509341) · [вариант 2](symbols-1510.md#sym-1509955)

<a id="sym-1509326"></a>

## FFileIoStoreStats::OnBufferAllocated

Source/Runtime/PakFile/Internal/IoDispatcherFileBackendTypes.h, строка 910 · prototype

```
void FFileIoStoreStats::OnBufferAllocated()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1510.md#sym-1509342) · [вариант 2](symbols-1510.md#sym-1509956)

<a id="sym-1509327"></a>

## FFileIoStoreStats::OnFilesystemReadStarted

Source/Runtime/PakFile/Internal/IoDispatcherFileBackendTypes.h, строка 918 · function

```
void FFileIoStoreStats::OnFilesystemReadStarted(const FFileIoStoreReadRequest * Request)
```

Внешние ветви препроцессора по исходному тексту

```
#if UE_FILEIOSTORE_STATS_ENABLED → #else
```

AST · строки 918–918

```
918 Пустое тело функции.
```

<a id="sym-1509328"></a>

## FFileIoStoreStats::OnFilesystemReadsStarted

Source/Runtime/PakFile/Internal/IoDispatcherFileBackendTypes.h, строка 919 · function

```
void FFileIoStoreStats::OnFilesystemReadsStarted(const FFileIoStoreReadRequestList & Requests)
```

Внешние ветви препроцессора по исходному тексту

```
#if UE_FILEIOSTORE_STATS_ENABLED → #else
```

AST · строки 919–919

```
919 Пустое тело функции.
```

<a id="sym-1509329"></a>

## FFileIoStoreStats::OnFilesystemReadCompleted

Source/Runtime/PakFile/Internal/IoDispatcherFileBackendTypes.h, строка 920 · function

```
void FFileIoStoreStats::OnFilesystemReadCompleted(const FFileIoStoreReadRequest * Request)
```

AST · строки 920–920

```
920 Пустое тело функции.
```

<a id="sym-1509330"></a>

## FFileIoStoreStats::OnFilesystemReadsCompleted

Source/Runtime/PakFile/Internal/IoDispatcherFileBackendTypes.h, строка 921 · function

```
void FFileIoStoreStats::OnFilesystemReadsCompleted(const FFileIoStoreReadRequestList & CompletedRequests)
```

Внешние ветви препроцессора по исходному тексту

```
#if UE_FILEIOSTORE_STATS_ENABLED → #else
```

AST · строки 921–921

```
921 Пустое тело функции.
```

<a id="sym-1509331"></a>

## FFileIoStoreStats::OnReadRequestsQueued

Source/Runtime/PakFile/Internal/IoDispatcherFileBackendTypes.h, строка 929 · function

```
void FFileIoStoreStats::OnReadRequestsQueued(const FFileIoStoreReadRequestList & Requests)
```

Внешние ветви препроцессора по исходному тексту

```
#if UE_FILEIOSTORE_STATS_ENABLED → #else
```

AST · строки 929–929

```
929 Пустое тело функции.
```

<a id="sym-1509332"></a>

## FFileIoStoreStats::OnReadRequestsCompleted

Source/Runtime/PakFile/Internal/IoDispatcherFileBackendTypes.h, строка 930 · function

```
void FFileIoStoreStats::OnReadRequestsCompleted(const FFileIoStoreReadRequestList & Requests)
```

AST · строки 930–930

```
930 Пустое тело функции.
```

<a id="sym-1509333"></a>

## FFileIoStoreStats::OnDecompressQueued

Source/Runtime/PakFile/Internal/IoDispatcherFileBackendTypes.h, строка 931 · function

```
void FFileIoStoreStats::OnDecompressQueued(const FFileIoStoreCompressedBlock * CompressedBlock)
```

Внешние ветви препроцессора по исходному тексту

```
#if UE_FILEIOSTORE_STATS_ENABLED → #else
```

AST · строки 931–931

```
931 Пустое тело функции.
```

<a id="sym-1509334"></a>

## FFileIoStoreStats::OnDecompressComplete

Source/Runtime/PakFile/Internal/IoDispatcherFileBackendTypes.h, строка 932 · function

```
void FFileIoStoreStats::OnDecompressComplete(const FFileIoStoreCompressedBlock * CompressedBlock)
```

Внешние ветви препроцессора по исходному тексту

```
#if UE_FILEIOSTORE_STATS_ENABLED → #else
```

AST · строки 932–932

```
932 Пустое тело функции.
```

<a id="sym-1509335"></a>

## FFileIoStoreStats::OnBytesScattered

Source/Runtime/PakFile/Internal/IoDispatcherFileBackendTypes.h, строка 933 · function

```
void FFileIoStoreStats::OnBytesScattered(int64 BytesScattered)
```

AST · строки 933–933

```
933 Пустое тело функции.
```

<a id="sym-1509336"></a>

## FFileIoStoreStats::OnBlockCacheStore

Source/Runtime/PakFile/Internal/IoDispatcherFileBackendTypes.h, строка 934 · function

```
void FFileIoStoreStats::OnBlockCacheStore(uint64 NumBytes)
```

Внешние ветви препроцессора по исходному тексту

```
#if UE_FILEIOSTORE_STATS_ENABLED → #else
```

AST · строки 934–934

```
934 Пустое тело функции.
```

<a id="sym-1509337"></a>

## FFileIoStoreStats::OnBlockCacheHit

Source/Runtime/PakFile/Internal/IoDispatcherFileBackendTypes.h, строка 935 · function

```
void FFileIoStoreStats::OnBlockCacheHit(uint64 NumBytes)
```

Внешние ветви препроцессора по исходному тексту

```
#if UE_FILEIOSTORE_STATS_ENABLED → #else
```

AST · строки 935–935

```
935 Пустое тело функции.
```

<a id="sym-1509338"></a>

## FFileIoStoreStats::OnBlockCacheMiss

Source/Runtime/PakFile/Internal/IoDispatcherFileBackendTypes.h, строка 936 · function

```
void FFileIoStoreStats::OnBlockCacheMiss(uint64 NumBytes)
```

Внешние ветви препроцессора по исходному тексту

```
#if UE_FILEIOSTORE_STATS_ENABLED → #else
```

AST · строки 936–936

```
936 Пустое тело функции.
```

<a id="sym-1509339"></a>

## FFileIoStoreStats::OnTocMounted

Source/Runtime/PakFile/Internal/IoDispatcherFileBackendTypes.h, строка 937 · function

```
void FFileIoStoreStats::OnTocMounted(uint64 AllocatedSize)
```

Внешние ветви препроцессора по исходному тексту

```
#if UE_FILEIOSTORE_STATS_ENABLED → #else
```

AST · строки 937–937

```
937 Пустое тело функции.
```

<a id="sym-1509340"></a>

## FFileIoStoreStats::OnTocUnmounted

Source/Runtime/PakFile/Internal/IoDispatcherFileBackendTypes.h, строка 938 · function

```
void FFileIoStoreStats::OnTocUnmounted(uint64 AllocatedSize)
```

Внешние ветви препроцессора по исходному тексту

```
#if UE_FILEIOSTORE_STATS_ENABLED → #else
```

AST · строки 938–938

```
938 Пустое тело функции.
```

<a id="sym-1509341"></a>

## FFileIoStoreStats::OnBufferReleased

Source/Runtime/PakFile/Internal/IoDispatcherFileBackendTypes.h, строка 939 · function

```
void FFileIoStoreStats::OnBufferReleased()
```

Внешние ветви препроцессора по исходному тексту

```
#if UE_FILEIOSTORE_STATS_ENABLED → #else
```

AST · строки 939–939

```
939 Пустое тело функции.
```

<a id="sym-1509342"></a>

## FFileIoStoreStats::OnBufferAllocated

Source/Runtime/PakFile/Internal/IoDispatcherFileBackendTypes.h, строка 940 · function

```
void FFileIoStoreStats::OnBufferAllocated()
```

Внешние ветви препроцессора по исходному тексту

```
#if UE_FILEIOSTORE_STATS_ENABLED → #else
```

AST · строки 940–940

```
940 Пустое тело функции.
```

<a id="sym-1509343"></a>

## IPlatformFileIoStore::~IPlatformFileIoStore

Source/Runtime/PakFile/Internal/IoDispatcherFileBackendTypes.h, строка 956 · prototype

```
IPlatformFileIoStore::~IPlatformFileIoStore()
```

Явное объявление · строки 956–956

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1509344"></a>

## IPlatformFileIoStore::Initialize

Source/Runtime/PakFile/Internal/IoDispatcherFileBackendTypes.h, строка 957 · prototype

```
void IPlatformFileIoStore::Initialize(const FInitializePlatformFileIoStoreParams & Params)
```

Явное объявление · строки 957–957

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1509345"></a>

## IPlatformFileIoStore::OpenContainer

Source/Runtime/PakFile/Internal/IoDispatcherFileBackendTypes.h, строка 959 · prototype

```
bool IPlatformFileIoStore::OpenContainer(const TCHAR * ContainerFilePath,uint64 & ContainerFileHandle,uint64 & ContainerFileSize)
```

Явное объявление · строки 959–959

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1509346"></a>

## IPlatformFileIoStore::CloseContainer

Source/Runtime/PakFile/Internal/IoDispatcherFileBackendTypes.h, строка 960 · prototype

```
void IPlatformFileIoStore::CloseContainer(uint64 ContainerFileHandle)
```

Явное объявление · строки 960–960

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1509347"></a>

## IPlatformFileIoStore::CreateCustomRequests

Source/Runtime/PakFile/Internal/IoDispatcherFileBackendTypes.h, строка 962 · prototype

```
bool IPlatformFileIoStore::CreateCustomRequests(FFileIoStoreResolvedRequest & ResolvedRequest,FFileIoStoreReadRequestList & OutRequests)
```

Явное объявление · строки 962–962

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1509348"></a>

## IPlatformFileIoStore::StartRequests

Source/Runtime/PakFile/Internal/IoDispatcherFileBackendTypes.h, строка 963 · prototype

```
bool IPlatformFileIoStore::StartRequests(FFileIoStoreRequestQueue & RequestQueue)
```

Явное объявление · строки 963–963

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1509349"></a>

## IPlatformFileIoStore::GetCompletedRequests

Source/Runtime/PakFile/Internal/IoDispatcherFileBackendTypes.h, строка 964 · prototype

```
void IPlatformFileIoStore::GetCompletedRequests(FFileIoStoreReadRequestList & OutRequests)
```

Явное объявление · строки 964–964

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1509350"></a>

## IPlatformFileIoStore::ServiceNotify

Source/Runtime/PakFile/Internal/IoDispatcherFileBackendTypes.h, строка 966 · prototype

```
void IPlatformFileIoStore::ServiceNotify()
```

Явное объявление · строки 966–966

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1509351"></a>

## IPlatformFileIoStore::ServiceWait

Source/Runtime/PakFile/Internal/IoDispatcherFileBackendTypes.h, строка 967 · prototype

```
void IPlatformFileIoStore::ServiceWait()
```

Явное объявление · строки 967–967

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1509352"></a>

## IPlatformFileIoStoreModule::CreatePlatformFileIoStore

Source/Runtime/PakFile/Internal/IoDispatcherFileBackendTypes.h, строка 973 · prototype

```
TUniquePtr<IPlatformFileIoStore> IPlatformFileIoStoreModule::CreatePlatformFileIoStore()
```

Явное объявление · строки 973–973

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1509353"></a>

## CreatePlatformFileIoStore

Source/Runtime/PakFile/Internal/IoDispatcherFileBackendTypes.h, строка 977 · prototype

```
TUniquePtr<IPlatformFileIoStore> CreatePlatformFileIoStore()
```

Реализация для этой записи пока не установлена.

<a id="sym-1509354"></a>

## UE::IoStore::FMappedFileProxy::FMappedFileProxy

Source/Runtime/PakFile/Private/FileIoDispatcherBackend.cpp, строка 55 · function

```
UE::IoStore::FMappedFileProxy::FMappedFileProxy(IMappedFileHandle * InSharedMappedFileHandle,uint64 InFileSize,int64 InBlockOffset)
```

AST · строки 55–60

```
56 Инициализирует — : IMappedFileHandle(InFileSize) , SharedMappedFileHandle(InSharedMappedFileHandle) , BlockOffset(InBlockOffset)
59 Пустое тело функции.
```

<a id="sym-1509355"></a>

## UE::IoStore::FMappedFileProxy::~FMappedFileProxy

Source/Runtime/PakFile/Private/FileIoDispatcherBackend.cpp, строка 62 · function

```
UE::IoStore::FMappedFileProxy::~FMappedFileProxy()
```

AST · строки 62–62

```
62 Пустое тело функции.
```

<a id="sym-1509356"></a>

## UE::IoStore::FMappedFileProxy::MapRegion

Source/Runtime/PakFile/Private/FileIoDispatcherBackend.cpp, строка 64 · function

```
IMappedFileRegion * UE::IoStore::FMappedFileProxy::MapRegion(int64 Offset=0,int64 BytesToMap=MAX_int64,FFileMappingFlags Flags=EMappedFileFlags::ENone)
```

AST · строки 64–67

```
66 Возвращает SharedMappedFileHandle != nullptr ? SharedMappedFileHandle->MapRegion(BlockOffset + Offset, BytesToMap, Flags) : nullptr
```

<a id="sym-1509357"></a>

## UE::IoStore::FChunkLookup::Find

Source/Runtime/PakFile/Private/FileIoDispatcherBackend.cpp, строка 76 · prototype

```
const FIoOffsetAndLength * UE::IoStore::FChunkLookup::Find(const FIoChunkId & ChunkId) const
```

[Разбор связанной реализации](symbols-1510.md#sym-1509358)

<a id="sym-1509358"></a>

## UE::IoStore::FChunkLookup::Find

Source/Runtime/PakFile/Private/FileIoDispatcherBackend.cpp, строка 97 · function

```
const FIoOffsetAndLength * UE::IoStore::FChunkLookup::Find(const FIoChunkId & ChunkId) const
```

AST · строки 97–145

```
99 Если (Type == EType::Default)
101   Возвращает DefaultMap.Find(ChunkId)
105 Объявляет — const uint32 ChunkCount = PerfectMap.ChunkIds.Num();
106 Если (ChunkCount == 0)
108   Возвращает nullptr
111 Объявляет — const uint32 SeedCount = PerfectMap.ChunkHashSeeds.Num();
112 Объявляет — uint32 SeedIndex = FIoStoreTocResource::HashChunkIdWithSeed(0, ChunkId) % SeedCount;
113 Объявляет — const int32 Seed = PerfectMap.ChunkHashSeeds[SeedIndex];
115 Если (Seed == 0)
117   Возвращает nullptr
120 Объявляет — uint32 Slot = MAX_uint32;
121 Если (Seed < 0)
123   Объявляет — const uint32 SeedAsIndex = static_cast<uint32>(-Seed - 1);
124   Если (SeedAsIndex < ChunkCount)
126     Записывает в Slot значение static_cast<uint32>(SeedAsIndex)
128   Иначе
131     Возвращает DefaultMap.Find(ChunkId)
134 Иначе
136   Записывает в Slot значение FIoStoreTocResource::HashChunkIdWithSeed(static_cast<uint32>(Seed), ChunkId) % ChunkCount
139 Если (PerfectMap.ChunkIds[Slot] == ChunkId)
141   Возвращает &PerfectMap.Offsets[Slot]
144 Возвращает nullptr
```

<a id="sym-1509359"></a>

## UE::IoStore::FContainer::Open

Source/Runtime/PakFile/Private/FileIoDispatcherBackend.cpp, строка 161 · prototype

```
TIoStatusOr<TUniquePtr<FContainer>> UE::IoStore::FContainer::Open(const TCHAR * Filename,int32 MountOrder,uint32 InstanceId,bool bReadsSoftRefs,FIoContainerHeader & OutContainerHeader)
```

[Разбор связанной реализации](symbols-1510.md#sym-1509362)

<a id="sym-1509360"></a>

## UE::IoStore::FContainer::GetPartition

Source/Runtime/PakFile/Private/FileIoDispatcherBackend.cpp, строка 162 · prototype

```
FContainerPartition & UE::IoStore::FContainer::GetPartition(uint64 Offset,uint64 & OutPartitionOffset,int32 * OutIndex=nullptr)
```

[Разбор связанной реализации](symbols-1510.md#sym-1509363)

<a id="sym-1509361"></a>

## UE::IoStore::FContainer::GetAllocatedSize

Source/Runtime/PakFile/Private/FileIoDispatcherBackend.cpp, строка 163 · prototype

```
uint64 UE::IoStore::FContainer::GetAllocatedSize() const
```

[Разбор связанной реализации](symbols-1510.md#sym-1509364)

<a id="sym-1509362"></a>

## UE::IoStore::FContainer::Open

Source/Runtime/PakFile/Private/FileIoDispatcherBackend.cpp, строка 185 · function

```
TIoStatusOr<TUniquePtr<FContainer>> UE::IoStore::FContainer::Open(const TCHAR * Filename,int32 MountOrder,uint32 InstanceId,bool bReadSoftRefs,FIoContainerHeader & OutContainerHeader)
```

AST с фрагментами · строки 185–421

```
192 Вызывает LLM_SCOPE_BYNAME(TEXT("Filesystem/IODispatcher"))
193 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ReadContainerHeader)
195 Объявляет — FString BaseFilePath = FString(FPathViews::GetBaseFilenameWithPath(Filename));
197 Объявляет — TStringBuilder<256> Sb;
199 Операция — Sb << BaseFilePath << TEXT(".utoc")
201 Объявляет — FIoStoreTocResourceView TocView;
202 Объявляет — FIoStoreTocResourceStorage TocStorage;
204 Объявляет — FIoStatus Status = FIoStoreTocResourceView::Read(Sb.ToString(), EIoStoreTocReadOptions::Default, TocView, TocStorage);
205 Если (Status.IsOk() == false)
207   Возвращает Status
210 Объявляет — FUniqueContainer Container = MakeUnique<FContainer>();
212 Если (EnumHasAnyFlags(TocView.Header.ContainerFlags, EIoContainerFlags::Encrypted))
214   Если (FEncryptionKeyManager::Get().TryGetKey(TocView.Header.EncryptionKeyGuid, Container->EncryptionKey) == false)
216     Возвращает FIoStatus(EIoErrorCode::InvalidEncryptionKey)
220 Записывает в Container->TocStorage значение MoveTemp(TocStorage)
221 Записывает в Container->BaseFilePath значение BaseFilePath
222 Записывает в Container->PartitionSize значение TocView.Header.PartitionSize
223 Записывает в Container->CompressionMethods значение MoveTemp(TocView.CompressionMethods)
224 Записывает в Container->CompressionBlockSize значение TocView.Header.CompressionBlockSize
225 Записывает в Container->CompressionBlocks значение MoveTemp(TocView.CompressionBlocks)
226 Записывает в Container->CompressionBlockHashes значение MoveTemp(TocView.ChunkBlockSignatures)
227 Записывает в Container->ContainerFlags значение TocView.Header.ContainerFlags
228 Записывает в Container->ContainerId значение TocView.Header.ContainerId
229 Записывает в Container->MountOrder значение MountOrder
230 Записывает в Container->InstanceId значение InstanceId
233 Если (TocView.ChunkPerfectHashSeeds.IsEmpty() == false)
235   Перебор — for (int32 ChunkIndex : TocView.ChunkIndicesWithoutPerfectHash)
237     Объявляет — const FIoChunkId& ChunkId = TocView.ChunkIds[ChunkIndex];
238     Объявляет — const FIoOffsetAndLength& OffsetLength = TocView.ChunkOffsetLengths[ChunkIndex];
240     Вызывает Container->ChunkLookup.DefaultMap.Add(ChunkId, OffsetLength)
243   Записывает в Container->ChunkLookup.PerfectMap.ChunkHashSeeds значение MoveTemp(TocView.ChunkPerfectHashSeeds)
244   Записывает в Container->ChunkLookup.PerfectMap.Offsets значение MoveTemp(TocView.ChunkOffsetLengths)
245   Записывает в Container->ChunkLookup.PerfectMap.ChunkIds значение MoveTemp(TocView.ChunkIds)
246   Записывает в Container->ChunkLookup.Type значение FChunkLookup::EType::Perfect
248 Иначе
250   Цикл — for (uint32 ChunkIndex = 0; ChunkIndex < TocView.Header.TocEntryCount; ++ChunkIndex)
252     Объявляет — const FIoChunkId& ChunkId = TocView.ChunkIds[ChunkIndex];
253     Объявляет — const FIoOffsetAndLength& OffsetLength = TocView.ChunkOffsetLengths[ChunkIndex];
255     Вызывает Container->ChunkLookup.DefaultMap.Add(ChunkId, OffsetLength)
257   Записывает в Container->ChunkLookup.Type значение FChunkLookup::EType::Default
261 Вызывает Container->Partitions.Reserve(TocView.Header.PartitionCount)
262 Цикл — for (uint32 PartitionIndex = 0; PartitionIndex < TocView.Header.PartitionCount; PartitionIndex++)
264   Объявляет — FContainerPartition& Part = Container->Partitions.Add_GetRef(FContainerPartition { .Container = *Container, });
269   Вызывает Sb.Reset()
270   Операция — Sb << BaseFilePath
271   Если (PartitionIndex > 0)
273     Вызывает Sb.Appendf(TEXT("_s%d"), PartitionIndex)
275   Вызывает Sb.Append(TEXT(".ucas"))
277   Объявляет — EIoFilePropertyFlags FileFlags = EIoFilePropertyFlags::None;
278   Если (EnumHasAnyFlags(Container->ContainerFlags, EIoContainerFlags::Encrypted))
280     Обновляет FileFlags операцией |= с EIoFilePropertyFlags::Encrypted
282   Если (EnumHasAnyFlags(Container->ContainerFlags, EIoContainerFlags::Signed))
284     Обновляет FileFlags операцией |= с EIoFilePropertyFlags::Signed
287   Объявляет — FIoFileProperties FileProperties { .CompressionMethods = Container->CompressionMethods, .CompressionBlockSize = IntCastChecked<uint32>(Container->CompressionBlockSize), .Flags = FileFlags };
294   Объявляет — FIoFileStat FileStats;
295   Объявляет — TIoStatusOr<FIoFileHandle> Handle = FPlatformIoDispatcher::Get().OpenFile( Sb.ToString(), FileProperties, &FileStats);
300   Если (Handle.IsOk() == false)
302     Возвращает Handle.Status()
305   Записывает в Part.Filename значение Sb.ToString()
306   Записывает в Part.FileHandle значение Handle.ConsumeValueOrDie()
307   Записывает в Part.FileSize значение FileStats.FileSize
311 Объявляет — const FIoChunkId HeaderChunkId = CreateContainerHeaderChunkId(Container->ContainerId);
312 Объявляет — const FIoOffsetAndLength* OffsetAndLength = Container->ChunkLookup.Find(HeaderChunkId);
315 Если (OffsetAndLength != nullptr)
317   Объявляет — const uint32 FirstBlock = uint32(OffsetAndLength->GetOffset() / Container->CompressionBlockSize);
318   Объявляет — const uint32 LastBlock = uint32((OffsetAndLength->GetOffset() + OffsetAndLength->GetLength() - 1) / Container->CompressionBlockSize);
319   Объявляет — uint64 EncodedSize = 0;
321   Объявляет — FName CompressionMethod = NAME_None;
322   Объявляет — TArray<uint32> BlockSizes;
323   Вызывает BlockSizes.Reserve((LastBlock - FirstBlock) + 1)
325   Цикл — for (uint32 Idx = FirstBlock; Idx <= LastBlock; ++Idx)
327     Объявляет — const FIoStoreTocCompressedBlockEntry& Block = Container->CompressionBlocks[Idx];
328     Объявляет — const FName BlockCompressionMethod = Container->CompressionMethods[Block.GetCompressionMethodIndex()];
329     Объявляет — const uint32 EncodedBlockSize = Block.GetCompressedSize();
331     Если (BlockCompressionMethod != NAME_None)
333       Вызывает ensure(CompressionMethod == NAME_None || CompressionMethod == BlockCompressionMethod)
334       Записывает в CompressionMethod значение BlockCompressionMethod
337     Вызывает BlockSizes.Add(EncodedBlockSize)
338     Обновляет EncodedSize операцией += с Align(EncodedBlockSize, FAES::AESBlockSize)
341   Объявляет — uint64 PartitionOffset = MAX_uint64;
342   Объявляет — int32 PartitionIndex = INDEX_NONE;
344   Объявляет — FContainerPartition& Partition = Container->GetPartition( Container->CompressionBlocks[FirstBlock].GetOffset(), PartitionOffset, &PartitionIndex);
349   Объявляет — IPlatformFile& Ipf = FPlatformFileManager::Get().GetPlatformFile();
350   Объявляет — TUniquePtr<IFileHandle> FileHandle(Ipf.OpenRead(*Partition.Filename));
351   Если (FileHandle.IsValid() == false)
353     Возвращает FIoStatus(FIoStatusBuilder(EIoErrorCode::FileOpenFailed) << TEXT("Failed to open container '") << Sb.ToString() << TEXT("'"))
357   Если (FileHandle->Seek(PartitionOffset) == false)
359     Возвращает FIoStatus(FIoStatusBuilder(EIoErrorCode::FileOpenFailed) << TEXT("Failed to seek to container header offset"))
363   Объявляет — FIoBuffer EncodedBlocks(EncodedSize);
364   Если (FileHandle->Read(EncodedBlocks.GetData(), EncodedBlocks.GetSize()) == false)
366     Возвращает FIoStatus(FIoStatusBuilder(EIoErrorCode::FileOpenFailed) << TEXT("Failed to read container header chunk"))
370   Объявляет — const FMemoryView EncryptionKey = EnumHasAnyFlags(Container->ContainerFlags, EIoContainerFlags::Encrypted) ? MakeMemoryView(Container->EncryptionKey.Key, FAES::FAESKey::KeySize) : FMemoryView();
374   Объявляет — FIoBuffer DecodedChunk(OffsetAndLength->GetLength());
376   Объявляет — FIoChunkDecodingParams Params;
377   Записывает в Params.CompressionFormat значение CompressionMethod
378   Записывает в Params.EncryptionKey значение EncryptionKey
379   Записывает в Params.BlockSize значение uint32(Container->CompressionBlockSize)
380   Записывает в Params.TotalRawSize значение OffsetAndLength->GetLength()
381   Записывает в Params.EncodedBlockSize значение BlockSizes
383   Если (FIoChunkEncoding::Decode(Params, EncodedBlocks.GetView(), DecodedChunk.GetMutableView()) == false)
385     Возвращает FIoStatus(FIoStatusBuilder(EIoErrorCode::FileOpenFailed) << TEXT("Failed to deserialize container header"))
389   Объявляет — FMemoryReaderView Ar(DecodedChunk.GetView());
390   Операция — Ar << OutContainerHeader
392   Если (Ar.IsError() || Ar.IsCriticalError())
394     Возвращает FIoStatus(FIoStatusBuilder(EIoErrorCode::FileOpenFailed) << TEXT("Failed to serialize container header"))
398   Если (bReadSoftRefs)
400     Если (OutContainerHeader.SoftPackageReferencesSerialInfo.Offset < 0)
402       Возвращает FIoStatusBuilder(EIoErrorCode::ReadError) << FString::Printf(TEXT("Invalid soft package reference offset '%" INT64_FMT "'"), OutContainerHeader.SoftPackageReferencesSerialInfo.Offset)
406     Если ((OutContainerHeader.SoftPackageReferencesSerialInfo.Offset + OutContainerHeader.SoftPackageReferencesSerialInfo.Size) > Ar.TotalSize())
408       Возвращает FIoStatusBuilder(EIoErrorCode::ReadError) << FString::Printf(TEXT("Soft package reference offset '%" INT64_FMT "' and size '%" INT64_FMT "' will seek past the end of archive size '%" INT64_FMT "'"), OutContainerHeader.SoftPackageReferencesSerialInfo.Offset, OutContainerHeader.SoftPackageReferencesSerialInfo.Size, Ar.TotalSize())
415     Вызывает Ar.Seek(OutContainerHeader.SoftPackageReferencesSerialInfo.Offset)
416     Операция — Ar << OutContainerHeader.SoftPackageReferences
420 Возвращает Container
```

<a id="sym-1509363"></a>

## UE::IoStore::FContainer::GetPartition

Source/Runtime/PakFile/Private/FileIoDispatcherBackend.cpp, строка 423 · function

```
FContainerPartition & UE::IoStore::FContainer::GetPartition(uint64 Offset,uint64 & OutPartitionOffset,int32 * OutIndex)
```

Границы Ctags · строки 423–435

```
425 Объявляет — const int32 PartitionIndex = IntCastChecked<int32>(Offset / PartitionSize);
426 Записывает в OutPartitionOffset значение Offset % PartitionSize
428 Если (OutIndex != nullptr)
430   Записывает в *OutIndex значение PartitionIndex
433 Вызывает ensure(PartitionIndex < Partitions.Num())
434 Возвращает Partitions[PartitionIndex]
```

<a id="sym-1509364"></a>

## UE::IoStore::FContainer::GetAllocatedSize

Source/Runtime/PakFile/Private/FileIoDispatcherBackend.cpp, строка 437 · function

```
uint64 UE::IoStore::FContainer::GetAllocatedSize() const
```

AST · строки 437–440

```
439 Возвращает TocStorage.GetAllocatedSize() + ChunkLookup.DefaultMap.GetAllocatedSize()
```

<a id="sym-1509365"></a>

## UE::IoStore::FChunkInfo::FChunkInfo

Source/Runtime/PakFile/Private/FileIoDispatcherBackend.cpp, строка 445 · prototype

```
UE::IoStore::FChunkInfo::FChunkInfo()
```

Явное объявление · строки 445–445

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1509366"></a>

## UE::IoStore::FChunkInfo::FChunkInfo

Source/Runtime/PakFile/Private/FileIoDispatcherBackend.cpp, строка 446 · prototype

```
UE::IoStore::FChunkInfo::FChunkInfo(FContainer * Container,const FIoOffsetAndLength * OffsetLength)
```

[Разбор связанной реализации](symbols-1510.md#sym-1509371)

<a id="sym-1509367"></a>

## UE::IoStore::FChunkInfo::IsValid

Source/Runtime/PakFile/Private/FileIoDispatcherBackend.cpp, строка 447 · function

```
bool UE::IoStore::FChunkInfo::IsValid() const
```

Результат определяет оператор != для левого операнда Container и правого операнда nullptr.

AST · строки 447–447

```
447 Возвращает Container != nullptr
```

<a id="sym-1509368"></a>

## UE::IoStore::FChunkInfo::Offset

Source/Runtime/PakFile/Private/FileIoDispatcherBackend.cpp, строка 448 · function

```
uint64 UE::IoStore::FChunkInfo::Offset() const
```

Возвращает результат OffsetLength->GetOffset без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 448–448

```
448 Возвращает OffsetLength->GetOffset()
```

<a id="sym-1509369"></a>

## UE::IoStore::FChunkInfo::Size

Source/Runtime/PakFile/Private/FileIoDispatcherBackend.cpp, строка 449 · function

```
uint64 UE::IoStore::FChunkInfo::Size() const
```

Возвращает результат OffsetLength->GetLength без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 449–449

```
449 Возвращает OffsetLength->GetLength()
```

<a id="sym-1509370"></a>

## UE::IoStore::FChunkInfo::GetContainer

Source/Runtime/PakFile/Private/FileIoDispatcherBackend.cpp, строка 450 · function

```
FContainer & UE::IoStore::FChunkInfo::GetContainer()
```

Границы Ctags · строки 450–450

```
450 Возвращает *Container
```

<a id="sym-1509371"></a>

## UE::IoStore::FChunkInfo::FChunkInfo

Source/Runtime/PakFile/Private/FileIoDispatcherBackend.cpp, строка 458 · function

```
UE::IoStore::FChunkInfo::FChunkInfo(FContainer * InContainer,const FIoOffsetAndLength * InOffsetLength)
```

AST · строки 458–462

```
459 Инициализирует — : Container(InContainer) , OffsetLength(InOffsetLength)
461 Пустое тело функции.
```

<a id="sym-1509372"></a>

## UE::IoStore::FFileIoStore::GetChunkInfo

Source/Runtime/PakFile/Private/FileIoDispatcherBackend.cpp, строка 468 · prototype

```
FChunkInfo UE::IoStore::FFileIoStore::GetChunkInfo(const FIoChunkId & ChunkId) const
```

[Разбор связанной реализации](symbols-1510.md#sym-1509378)

<a id="sym-1509373"></a>

## UE::IoStore::FFileIoStore::Mount

Source/Runtime/PakFile/Private/FileIoDispatcherBackend.cpp, строка 469 · prototype

```
TIoStatusOr<FIoContainerHeader> UE::IoStore::FFileIoStore::Mount(const TCHAR * TocPath,int32 MountOrder,ETocMountOptions Options)
```

[Разбор связанной реализации](symbols-1510.md#sym-1509379)

<a id="sym-1509374"></a>

## UE::IoStore::FFileIoStore::Unmount

Source/Runtime/PakFile/Private/FileIoDispatcherBackend.cpp, строка 470 · prototype

```
bool UE::IoStore::FFileIoStore::Unmount(const TCHAR * TocPath)
```

[Разбор связанной реализации](symbols-1510.md#sym-1509381)

<a id="sym-1509375"></a>

## UE::IoStore::FFileIoStore::ReopenAllFileHandles

Source/Runtime/PakFile/Private/FileIoDispatcherBackend.cpp, строка 471 · prototype

```
void UE::IoStore::FFileIoStore::ReopenAllFileHandles()
```

[Разбор связанной реализации](symbols-1510.md#sym-1509382)

<a id="sym-1509376"></a>

## UE::IoStore::FFileIoStore::GetLock

Source/Runtime/PakFile/Private/FileIoDispatcherBackend.cpp, строка 472 · function

```
FRWLock & UE::IoStore::FFileIoStore::GetLock()
```

Границы Ctags · строки 472–472

```
472 Возвращает RwLock
```

<a id="sym-1509377"></a>

## UE::IoStore::FFileIoStore::GetLock

Source/Runtime/PakFile/Private/FileIoDispatcherBackend.cpp, строка 473 · function

```
FRWLock & UE::IoStore::FFileIoStore::GetLock() const
```

Границы Ctags · строки 473–473

```
473 Возвращает RwLock
```

<a id="sym-1509378"></a>

## UE::IoStore::FFileIoStore::GetChunkInfo

Source/Runtime/PakFile/Private/FileIoDispatcherBackend.cpp, строка 481 · function

```
FChunkInfo UE::IoStore::FFileIoStore::GetChunkInfo(const FIoChunkId & ChunkId) const
```

AST · строки 481–492

```
483 Перебор — for (const FUniqueContainer& Container : MountedContainers)
485   Если (const FIoOffsetAndLength* OffsetLength = Container->ChunkLookup.Find(ChunkId))
487     Возвращает FChunkInfo(Container.Get(), OffsetLength)
491 Возвращает FChunkInfo()
```

<a id="sym-1509379"></a>

## UE::IoStore::FFileIoStore::Mount

Source/Runtime/PakFile/Private/FileIoDispatcherBackend.cpp, строка 495 · function

```
TIoStatusOr<FIoContainerHeader> UE::IoStore::FFileIoStore::Mount(const TCHAR * TocPath,int32 MountOrder,ETocMountOptions Options)
```

AST · строки 495–533

```
497 Объявляет — const uint32 InstanceId = ContainerInstanceId.fetch_add(1, std::memory_order_relaxed);
498 Объявляет — FIoContainerHeader Hdr;
500 Объявляет — const bool bReadSoftRefs = EnumHasAnyFlags(Options, ETocMountOptions::WithSoftReferences);
501 Объявляет — TIoStatusOr<FUniqueContainer> Status = FContainer::Open(TocPath, MountOrder, InstanceId, bReadSoftRefs, Hdr);
502 Если (Status.IsOk() == false)
504   Возвращает Status.Status()
507 Объявляет — FUniqueContainer Container = Status.ConsumeValueOrDie();
508 Объявляет — const EIoContainerFlags ContainerFlags = Container->ContainerFlags;
509 Объявляет — int32 MountIndex = INDEX_NONE;
511 Объявляет — FWriteScopeLock _(RwLock);
513 Записывает в MountIndex значение Algo::UpperBound( MountedContainers, Container, [](const FUniqueContainer& A, const FUniqueContainer& B) { if (A->MountOrder != B->MountOrder) { return A->MountOrder > B->MountOrder; } return A->InstanceId > B->InstanceId; })
525 Вызывает MountedContainers.Insert(MoveTemp(Container), MountIndex)
528 Вызывает UE_LOGF(LogIoStore, Display, "Mounted container '%ls', Id='%ls', Order=%d, Slot=%d, Options=(%ls), Flags=(%ls), HasSoftRefs=%ls", TocPath, *LexToString(Hdr.ContainerId), MountOrder, MountIndex, LexToString(Options), *LexToString(ContainerFlags), Hdr.SoftPackageReferences.bContainsSoftPackageReferences ? TEXT("True") : TEXT("False"))
532 Возвращает Hdr
```

<a id="sym-1509380"></a>

## UE::IoStore::FFileIoStore::Mount::__anon87821fa50102

Source/Runtime/PakFile/Private/FileIoDispatcherBackend.cpp, строка 517 · function

```
UE::IoStore::FFileIoStore::Mount::__anon87821fa50102(const FUniqueContainer& A, const FUniqueContainer& B)
```

Лямбда AST · строки 517–523

```
516 Захват лямбды — []
518 Если (A->MountOrder != B->MountOrder)
520   Возвращает A->MountOrder > B->MountOrder
522 Возвращает A->InstanceId > B->InstanceId
```

<a id="sym-1509381"></a>

## UE::IoStore::FFileIoStore::Unmount

Source/Runtime/PakFile/Private/FileIoDispatcherBackend.cpp, строка 535 · function

```
bool UE::IoStore::FFileIoStore::Unmount(const TCHAR * TocPath)
```

AST · строки 535–596

```
537 Объявляет — const FString BaseFilePath = FString(FPathViews::GetBaseFilenameWithPath(TocPath));
539 Объявляет — FUniqueContainer ContainerToRemove;
541 Объявляет — FWriteScopeLock _(RwLock);
543 Объявляет — int32 ContainerIdx = INDEX_NONE;
544 Перебор — for (int32 Idx = 0; FUniqueContainer& Container : MountedContainers)
546   Если (Container->BaseFilePath == BaseFilePath)
548     Записывает в ContainerIdx значение Idx
549     Выходит из ближайшего цикла или switch — break;
551   Операция — ++Idx
554 Если (ContainerIdx != INDEX_NONE)
556   Записывает в ContainerToRemove значение MoveTemp(MountedContainers[ContainerIdx])
557   Вызывает MountedContainers.RemoveAt(ContainerIdx)
561 Если (ContainerToRemove.IsValid() == false)
563   Вызывает UE_LOGF(LogIoStore, Warning, "Failed to unmount container '%ls', reason 'Not Found'", TocPath)
564   Возвращает false
567 Если (ContainerToRemove->ActiveReadCount.load(std::memory_order_seq_cst) > 0)
569   Перебор — for (FContainerPartition& Part : ContainerToRemove->Partitions)
571     Вызывает UE_LOGF(LogIoStore, Log, "Cancelling inflight read requests for file '%ls'", *Part.Filename)
572     Вызывает UE::FPlatformIoDispatcher::Get().CancelAllRequests((Part.FileHandle))
575   Вызывает UE_LOGF(LogIoStore, Log, "Waiting for read request(s) to finish before unmounting '%ls.utoc'", TocPath)
576   Объявляет — const double MaxWaitTimeSeconds = Config::FileIoStoreUnmountTimeOutSeconds;
577   Объявляет — const double StartTime = FMath::Clamp(FPlatformTime::Seconds(), 5.0f, 30.0f);
578   Цикл с условием — while (ContainerToRemove->ActiveReadCount.load(std::memory_order_seq_cst) > 0)
580     Вызывает FPlatformProcess::Sleep(0)
581     Если (FPlatformTime::Seconds() - StartTime > MaxWaitTimeSeconds)
583       Вызывает UE_LOGF(LogIoStore, Warning, "Stopped waiting for read request(s) after %.2lf seconds", MaxWaitTimeSeconds)
584       Выходит из ближайшего цикла или switch — break;
589 Перебор — for (FContainerPartition& Part : ContainerToRemove->Partitions)
591   Вызывает UE::FPlatformIoDispatcher::Get().CloseFile((Part.FileHandle))
594 Вызывает UE_LOGF(LogIoStore, Log, "Unmounted container '%ls'", TocPath)
595 Возвращает true
```

<a id="sym-1509382"></a>

## UE::IoStore::FFileIoStore::ReopenAllFileHandles

Source/Runtime/PakFile/Private/FileIoDispatcherBackend.cpp, строка 598 · function

```
void UE::IoStore::FFileIoStore::ReopenAllFileHandles()
```

AST · строки 598–630

```
600 Объявляет — FWriteScopeLock _(RwLock);
601 Перебор — for (FUniqueContainer& Container : MountedContainers)
603   Вызывает UE_CLOGF(Container->ActiveReadCount.load(std::memory_order_seq_cst) > 0, LogIoStore, Warning, "Calling ReopenAllFileHandles with read requests in flight")
604   Перебор — for (FContainerPartition& Part : Container->Partitions)
606     Вызывает UE_LOGF(LogIoStore, Log, "Reopening container file '%ls'", *Part.Filename)
607     Вызывает UE::FPlatformIoDispatcher::Get().CloseFile((Part.FileHandle))
609     Объявляет — EIoFilePropertyFlags FileFlags = EIoFilePropertyFlags::None;
610     Если (EnumHasAnyFlags(Container->ContainerFlags, EIoContainerFlags::Encrypted))
612       Обновляет FileFlags операцией |= с EIoFilePropertyFlags::Encrypted
614     Если (EnumHasAnyFlags(Container->ContainerFlags, EIoContainerFlags::Signed))
616       Обновляет FileFlags операцией |= с EIoFilePropertyFlags::Signed
619     Объявляет — FIoFileProperties FileProperties { .CompressionMethods = Container->CompressionMethods, .CompressionBlockSize = IntCastChecked<uint32>(Container->CompressionBlockSize), .Flags = FileFlags };
626     Объявляет — TIoStatusOr<FIoFileHandle> Handle = FPlatformIoDispatcher::Get().OpenFile(*Part.Filename, FileProperties);
627     Записывает в Part.FileHandle значение Handle.ConsumeValueOrDie()
```

<a id="sym-1509383"></a>

## UE::IoStore::FResolvedRequest::FResolvedRequest

Source/Runtime/PakFile/Private/FileIoDispatcherBackend.cpp, строка 635 · function

```
UE::IoStore::FResolvedRequest::FResolvedRequest(FIoRequestImpl & InDispatcherRequest)
```

AST · строки 635–640

```
636 Инициализирует — : DispatcherRequest(InDispatcherRequest)
638 Вызывает check(DispatcherRequest.BackendData == nullptr)
639 Записывает в DispatcherRequest.BackendData значение this
```

<a id="sym-1509384"></a>

## UE::IoStore::FResolvedRequest::Get

Source/Runtime/PakFile/Private/FileIoDispatcherBackend.cpp, строка 642 · function

```
FResolvedRequest & UE::IoStore::FResolvedRequest::Get(FIoRequestImpl & DispatcherRequest)
```

Границы Ctags · строки 642–645

```
644 Возвращает *reinterpret_cast<FResolvedRequest*>(DispatcherRequest.BackendData)
```

<a id="sym-1509385"></a>

## UE::IoStore::FResolvedRequest::TryGet

Source/Runtime/PakFile/Private/FileIoDispatcherBackend.cpp, строка 647 · function

```
FResolvedRequest * UE::IoStore::FResolvedRequest::TryGet(FIoRequestImpl * DispatcherRequest)
```

AST · строки 647–654

```
649 Если (DispatcherRequest != nullptr && DispatcherRequest->BackendData != nullptr)
651   Возвращает reinterpret_cast<FResolvedRequest*>(DispatcherRequest->BackendData)
653 Возвращает nullptr
```

<a id="sym-1509386"></a>

## UE::IoStore::FFileIoDispatcherBackend::FFileIoDispatcherBackend

Source/Runtime/PakFile/Private/FileIoDispatcherBackend.cpp, строка 673 · prototype

```
UE::IoStore::FFileIoDispatcherBackend::FFileIoDispatcherBackend()
```

[Разбор связанной реализации](symbols-1510.md#sym-1509402)

<a id="sym-1509387"></a>

## UE::IoStore::FFileIoDispatcherBackend::~FFileIoDispatcherBackend

Source/Runtime/PakFile/Private/FileIoDispatcherBackend.cpp, строка 674 · prototype

```
UE::IoStore::FFileIoDispatcherBackend::~FFileIoDispatcherBackend()
```

[Разбор связанной реализации](symbols-1510.md#sym-1509403)

<a id="sym-1509388"></a>

## UE::IoStore::FFileIoDispatcherBackend::Mount

Source/Runtime/PakFile/Private/FileIoDispatcherBackend.cpp, строка 677 · prototype

```
TIoStatusOr<FIoContainerHeader> UE::IoStore::FFileIoDispatcherBackend::Mount(const TCHAR * TocPath,int32 Order,const FGuid & EncryptionKeyGuid,const FAES::FAESKey & EncryptionKey,ETocMountOptions Options)
```

[Разбор связанной реализации](symbols-1510.md#sym-1509404)

Комментарий исходника

```
IFileIoDispatcherBackend
```

<a id="sym-1509389"></a>

## UE::IoStore::FFileIoDispatcherBackend::Unmount

Source/Runtime/PakFile/Private/FileIoDispatcherBackend.cpp, строка 683 · prototype

```
bool UE::IoStore::FFileIoDispatcherBackend::Unmount(const TCHAR * TocPath)
```

[Разбор связанной реализации](symbols-1510.md#sym-1509405)

<a id="sym-1509390"></a>

## UE::IoStore::FFileIoDispatcherBackend::ReopenAllFileHandles

Source/Runtime/PakFile/Private/FileIoDispatcherBackend.cpp, строка 684 · prototype

```
void UE::IoStore::FFileIoDispatcherBackend::ReopenAllFileHandles()
```

[Разбор связанной реализации](symbols-1510.md#sym-1509406)

<a id="sym-1509391"></a>

## UE::IoStore::FFileIoDispatcherBackend::Initialize

Source/Runtime/PakFile/Private/FileIoDispatcherBackend.cpp, строка 687 · prototype

```
void UE::IoStore::FFileIoDispatcherBackend::Initialize(TSharedRef<const FIoDispatcherBackendContext> Context)
```

[Разбор связанной реализации](symbols-1510.md#sym-1509407)

Комментарий исходника

```
IIoDispatcherBackend
```

<a id="sym-1509392"></a>

## UE::IoStore::FFileIoDispatcherBackend::Shutdown

Source/Runtime/PakFile/Private/FileIoDispatcherBackend.cpp, строка 688 · prototype

```
void UE::IoStore::FFileIoDispatcherBackend::Shutdown()
```

[Разбор связанной реализации](symbols-1510.md#sym-1509408)

<a id="sym-1509393"></a>

## UE::IoStore::FFileIoDispatcherBackend::ResolveIoRequests

Source/Runtime/PakFile/Private/FileIoDispatcherBackend.cpp, строка 689 · prototype

```
void UE::IoStore::FFileIoDispatcherBackend::ResolveIoRequests(FIoRequestList Requests,FIoRequestList & OutUnresolved)
```

[Разбор связанной реализации](symbols-1510.md#sym-1509409)

<a id="sym-1509394"></a>

## UE::IoStore::FFileIoDispatcherBackend::GetCompletedIoRequests

Source/Runtime/PakFile/Private/FileIoDispatcherBackend.cpp, строка 690 · prototype

```
FIoRequestImpl * UE::IoStore::FFileIoDispatcherBackend::GetCompletedIoRequests()
```

[Разбор связанной реализации](symbols-1510.md#sym-1509412)

<a id="sym-1509395"></a>

## UE::IoStore::FFileIoDispatcherBackend::CancelIoRequest

Source/Runtime/PakFile/Private/FileIoDispatcherBackend.cpp, строка 691 · prototype

```
void UE::IoStore::FFileIoDispatcherBackend::CancelIoRequest(FIoRequestImpl * Request)
```

[Разбор связанной реализации](symbols-1510.md#sym-1509413)

<a id="sym-1509396"></a>

## UE::IoStore::FFileIoDispatcherBackend::UpdatePriorityForIoRequest

Source/Runtime/PakFile/Private/FileIoDispatcherBackend.cpp, строка 692 · prototype

```
void UE::IoStore::FFileIoDispatcherBackend::UpdatePriorityForIoRequest(FIoRequestImpl * Request)
```

[Разбор связанной реализации](symbols-1510.md#sym-1509414)

<a id="sym-1509397"></a>

## UE::IoStore::FFileIoDispatcherBackend::DoesChunkExist

Source/Runtime/PakFile/Private/FileIoDispatcherBackend.cpp, строка 693 · prototype

```
bool UE::IoStore::FFileIoDispatcherBackend::DoesChunkExist(const FIoChunkId & ChunkId) const
```

[Разбор связанной реализации](symbols-1510.md#sym-1509415)

<a id="sym-1509398"></a>

## UE::IoStore::FFileIoDispatcherBackend::GetSizeForChunk

Source/Runtime/PakFile/Private/FileIoDispatcherBackend.cpp, строка 694 · prototype

```
TIoStatusOr<uint64> UE::IoStore::FFileIoDispatcherBackend::GetSizeForChunk(const FIoChunkId & ChunkId) const
```

[Разбор связанной реализации](symbols-1510.md#sym-1509416)

<a id="sym-1509399"></a>

## UE::IoStore::FFileIoDispatcherBackend::OpenMapped

Source/Runtime/PakFile/Private/FileIoDispatcherBackend.cpp, строка 695 · prototype

```
TIoStatusOr<FIoMappedRegion> UE::IoStore::FFileIoDispatcherBackend::OpenMapped(const FIoChunkId & ChunkId,const FIoReadOptions & Options)
```

[Разбор связанной реализации](symbols-1510.md#sym-1509417)

<a id="sym-1509400"></a>

## UE::IoStore::FFileIoDispatcherBackend::GetName

Source/Runtime/PakFile/Private/FileIoDispatcherBackend.cpp, строка 696 · function

```
const TCHAR * UE::IoStore::FFileIoDispatcherBackend::GetName() const
```

Возвращает результат TEXT с аргументами "File". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 696–696

```
696 Возвращает TEXT("File")
```

<a id="sym-1509401"></a>

## UE::IoStore::FFileIoDispatcherBackend::HandleSignatureError

Source/Runtime/PakFile/Private/FileIoDispatcherBackend.cpp, строка 699 · prototype

```
void UE::IoStore::FFileIoDispatcherBackend::HandleSignatureError(FIoRequestImpl & DispatcherRequest,uint32 FailedBlockIndex)
```

[Разбор связанной реализации](symbols-1510.md#sym-1509418)

<a id="sym-1509402"></a>

## UE::IoStore::FFileIoDispatcherBackend::FFileIoDispatcherBackend

Source/Runtime/PakFile/Private/FileIoDispatcherBackend.cpp, строка 709 · function

```
UE::IoStore::FFileIoDispatcherBackend::FFileIoDispatcherBackend()
```

AST · строки 709–711

```
710 Пустое тело функции.
```

<a id="sym-1509403"></a>

## UE::IoStore::FFileIoDispatcherBackend::~FFileIoDispatcherBackend

Source/Runtime/PakFile/Private/FileIoDispatcherBackend.cpp, строка 713 · function

```
UE::IoStore::FFileIoDispatcherBackend::~FFileIoDispatcherBackend()
```

AST · строки 713–715

```
714 Пустое тело функции.
```

<a id="sym-1509404"></a>

## UE::IoStore::FFileIoDispatcherBackend::Mount

Source/Runtime/PakFile/Private/FileIoDispatcherBackend.cpp, строка 717 · function

```
TIoStatusOr<FIoContainerHeader> UE::IoStore::FFileIoDispatcherBackend::Mount(const TCHAR * TocPath,int32 Order,const FGuid & EncryptionKeyGuid,const FAES::FAESKey & EncryptionKey,ETocMountOptions Options)
```

AST · строки 717–726

```
724 Вызывает LLM_SCOPE_BYNAME(TEXT("FileSystem/FileIoStore"))
725 Возвращает IoStore.Mount(TocPath, Order, Options)
```

<a id="sym-1509405"></a>

## UE::IoStore::FFileIoDispatcherBackend::Unmount

Source/Runtime/PakFile/Private/FileIoDispatcherBackend.cpp, строка 728 · function

```
bool UE::IoStore::FFileIoDispatcherBackend::Unmount(const TCHAR * TocPath)
```

Возвращает результат IoStore.Unmount с аргументами TocPath. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 728–731

```
730 Возвращает IoStore.Unmount(TocPath)
```

<a id="sym-1509406"></a>

## UE::IoStore::FFileIoDispatcherBackend::ReopenAllFileHandles

Source/Runtime/PakFile/Private/FileIoDispatcherBackend.cpp, строка 733 · function

```
void UE::IoStore::FFileIoDispatcherBackend::ReopenAllFileHandles()
```

Передаёт управление IoStore.ReopenAllFileHandles без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 733–736

```
735 Вызывает IoStore.ReopenAllFileHandles()
```

<a id="sym-1509407"></a>

## UE::IoStore::FFileIoDispatcherBackend::Initialize

Source/Runtime/PakFile/Private/FileIoDispatcherBackend.cpp, строка 738 · function

```
void UE::IoStore::FFileIoDispatcherBackend::Initialize(TSharedRef<const FIoDispatcherBackendContext> Context)
```

Выполняет присваивание BackendContext из Context. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 738–741

```
740 Записывает в BackendContext значение Context
```

<a id="sym-1509408"></a>

## UE::IoStore::FFileIoDispatcherBackend::Shutdown

Source/Runtime/PakFile/Private/FileIoDispatcherBackend.cpp, строка 743 · function

```
void UE::IoStore::FFileIoDispatcherBackend::Shutdown()
```

AST · строки 743–745

```
744 Пустое тело функции.
```

<a id="sym-1509409"></a>

## UE::IoStore::FFileIoDispatcherBackend::ResolveIoRequests

Source/Runtime/PakFile/Private/FileIoDispatcherBackend.cpp, строка 747 · function

```
void UE::IoStore::FFileIoDispatcherBackend::ResolveIoRequests(FIoRequestList Requests,FIoRequestList & OutUnresolved)
```

AST · строки 747–934

```
749 Объявляет — FIoRequestList ResolvedRequests;
751 Объявляет — FReadScopeLock ReadScope(IoStore.GetLock());
753 Цикл с условием — while (FIoRequestImpl* DispatcherRequest = Requests.PopHead())
755   Объявляет — const FChunkInfo ChunkInfo = IoStore.GetChunkInfo(DispatcherRequest->ChunkId);
756   Если (ChunkInfo.IsValid() == false)
758     Вызывает OutUnresolved.AddTail(DispatcherRequest)
759     Переходит к следующей итерации — continue;
762   Объявляет — const int64 ResolvedSize = FMath::Min(DispatcherRequest->Options.GetSize(), ChunkInfo.Size() - DispatcherRequest->Options.GetOffset());
763   Если (ResolvedSize > 0)
765     Объявляет — FResolvedRequest* ResolvedRequest = RequestAllocator.Construct(*DispatcherRequest);
766     Записывает в ResolvedRequest->ChunkInfo значение ChunkInfo
767     Записывает в ResolvedRequest->Offset значение ChunkInfo.Offset() + DispatcherRequest->Options.GetOffset()
768     Записывает в ResolvedRequest->Size значение ResolvedSize
769     Вызывает check(DispatcherRequest->BackendData != nullptr)
771     Вызывает ResolvedRequests.AddTail(DispatcherRequest)
773     Если (DispatcherRequest->Options.GetTargetVa() != nullptr)
775       Вызывает DispatcherRequest->CreateBuffer(ResolvedRequest->Size)
778   Иначе
780     Если (ResolvedSize < 0)
782       Вызывает DispatcherRequest->SetFailed()
784     Иначе
786       Вызывает DispatcherRequest->CreateBuffer(0)
788     Объявляет — TUniqueLock Lock(Mutex);
789     Вызывает CompletedDispatcherRequests.AddTail(DispatcherRequest)
794 Цикл с условием — while (FIoRequestImpl* DispatcherRequest = ResolvedRequests.PopHead())
796   Объявляет — FResolvedRequest& ResolvedRequest = FResolvedRequest::Get(*DispatcherRequest);
798   Объявляет — FIoBuffer& Dst = DispatcherRequest->HasBuffer() ? DispatcherRequest->GetBuffer() : ResolvedRequest.Buffer;
799   Объявляет — FContainer& Container = ResolvedRequest.ChunkInfo.GetContainer();
800   Объявляет — const int32 FirstCompressedBlock = IntCastChecked<int32>(ResolvedRequest.Offset / Container.CompressionBlockSize);
801   Объявляет — const int32 LastCompressedBlock = IntCastChecked<int32>((ResolvedRequest.Offset + ResolvedRequest.Size - 1) / Container.CompressionBlockSize);
802   Объявляет — uint64 RequestStartOffsetInBlock = ResolvedRequest.Offset - (FirstCompressedBlock * Container.CompressionBlockSize);
805   Объявляет — const FIoStoreTocCompressedBlockEntry& FirstBlock = Container.CompressionBlocks[FirstCompressedBlock];
806   Объявляет — uint64 FirstBlockOffsetInPartition = MAX_uint64;
807   Объявляет — FContainerPartition& Partition = Container.GetPartition(FirstBlock.GetOffset(), FirstBlockOffsetInPartition);
808   Записывает в ResolvedRequest.FileHandle значение Partition.FileHandle
812   Вызывает Container.ActiveReadCount.fetch_add(1, std::memory_order_relaxed)
813   Записывает в ResolvedRequest.PlatformRequest значение FPlatformIoDispatcher::Get().ReadDirect( FIoDirectReadRequestParams { .FileHandle = Partition.FileHandle, .Dst = Dst, .Offset = FirstBlockOffsetInPartition + RequestStartOffsetInBlock, .Size = ResolvedRequest.Size, .UserData = DispatcherRequest }, [this](FIoFileReadResult&& Result) { FIoRequestImpl* DispatcherRequest = reinterpret_cast<FIoRequestImpl*>(Result.UserData); if (Result.ErrorCode != EIoErrorCode::Ok) { DispatcherRequest->SetFailed(); } { UE::TUniqueLock Lock(Mutex); CompletedDispatcherRequests.AddTail(DispatcherRequest); } BackendContext->WakeUpDispatcherThreadDelegate.Execute(); })
837   Если (ResolvedRequest.PlatformRequest.IsValid())
839     Переходит к следующей итерации — continue;
841   Иначе
843     Вызывает Container.ActiveReadCount.fetch_sub(1, std::memory_order_relaxed)
847   Объявляет — FIoScatterGatherRequestParams ScatterGather(Partition.FileHandle, Dst, ResolvedRequest.Size, DispatcherRequest, DispatcherRequest->Priority);
850   Объявляет — uint64 RequestRemainingBytes = ResolvedRequest.Size;
851   Объявляет — uint64 OffsetInRequest = 0;
852   Объявляет — uint64 BlockFileOffset = FirstBlockOffsetInPartition;
854   Цикл — for (int32 BlockIndex = FirstCompressedBlock; BlockIndex <= LastCompressedBlock; ++BlockIndex)
856     Объявляет — const FIoStoreTocCompressedBlockEntry& CompressedBlock = Container.CompressionBlocks[BlockIndex];
858     Объявляет — const uint32 BlockCompressedSize = CompressedBlock.GetCompressedSize();
859     Объявляет — const uint32 BlockUncompressedSize = CompressedBlock.GetUncompressedSize();
860     Объявляет — const uint32 BlockFileSize = Align(BlockCompressedSize, FAES::AESBlockSize);
861     Объявляет — const uint64 ScatterOffset = RequestStartOffsetInBlock;
862     Объявляет — const uint64 ScatterSize = FMath::Min<uint64>(CompressedBlock.GetUncompressedSize() - RequestStartOffsetInBlock, RequestRemainingBytes);
863     Объявляет — const uint64 DstOffset = OffsetInRequest;
865     Объявляет — FMemoryView EncryptionKey;
866     Если (EnumHasAnyFlags(Container.ContainerFlags, EIoContainerFlags::Encrypted))
868       Записывает в EncryptionKey значение MakeMemoryView(Container.EncryptionKey.Key, FAES::FAESKey::KeySize)
871     Объявляет — FName CompressionMethod = NAME_None;
872     Если (EnumHasAnyFlags(Container.ContainerFlags, EIoContainerFlags::Compressed))
874       Записывает в CompressionMethod значение Container.CompressionMethods[CompressedBlock.GetCompressionMethodIndex()]
877     Объявляет — FMemoryView BlockHash;
878     Если (EnumHasAnyFlags(Container.ContainerFlags, EIoContainerFlags::Signed))
880       Объявляет — const FSHAHash& ShaHash = Container.CompressionBlockHashes[BlockIndex];
881       Записывает в BlockHash значение MakeMemoryView(ShaHash.Hash, sizeof(ShaHash.Hash))
884     Вызывает ScatterGather.Scatter( BlockFileOffset, BlockIndex, BlockCompressedSize, BlockUncompressedSize, ScatterOffset, ScatterSize, DstOffset, CompressionMethod, EncryptionKey, BlockHash)
896     Обновляет BlockFileOffset операцией += с BlockFileSize
897     Обновляет RequestRemainingBytes операцией -= с ScatterSize
898     Обновляет OffsetInRequest операцией += с ScatterSize
899     Записывает в RequestStartOffsetInBlock значение 0
902   Вызывает Container.ActiveReadCount.fetch_add(1, std::memory_order_relaxed)
903   Записывает в ResolvedRequest.PlatformRequest значение FPlatformIoDispatcher::Get().ScatterGather( MoveTemp(ScatterGather), [this](FIoFileReadResult&& Result) { FIoRequestImpl* DispatcherRequest = reinterpret_cast<FIoRequestImpl*>(Result.UserData); if (DispatcherRequest->IsCancelled() == false && Result.ErrorCode != EIoErrorCode::Ok) { DispatcherRequest->SetFailed(); if (Result.ErrorCode == EIoErrorCode::SignatureError) { HandleSignatureError(*DispatcherRequest, Result.FailedBlockId); } } { UE::TUniqueLock Lock(Mutex); CompletedDispatcherRequests.AddTail(DispatcherRequest); } BackendContext->WakeUpDispatcherThreadDelegate.Execute(); })
923   Если (ResolvedRequest.PlatformRequest.IsValid() == false)
925     Вызывает UE_LOGF(LogIoStore, Warning, "Failed to create platform read request, ChunkId='%ls' Filenname='%ls'", *LexToString(ResolvedRequest.DispatcherRequest.ChunkId), *Container.BaseFilePath)
927     Вызывает ResolvedRequest.DispatcherRequest.SetFailed()
929     Объявляет — UE::TUniqueLock Lock(Mutex);
930     Вызывает CompletedDispatcherRequests.AddTail(DispatcherRequest)
```

<a id="sym-1509410"></a>

## UE::IoStore::FFileIoDispatcherBackend::ResolveIoRequests::__anon87821fa50202

Source/Runtime/PakFile/Private/FileIoDispatcherBackend.cpp, строка 823 · function

```
UE::IoStore::FFileIoDispatcherBackend::ResolveIoRequests::__anon87821fa50202(FIoFileReadResult&& Result)
```

Лямбда AST · строки 823–835

```
822 Захват лямбды — [this]
824 Объявляет — FIoRequestImpl* DispatcherRequest = reinterpret_cast<FIoRequestImpl*>(Result.UserData);
825 Если (Result.ErrorCode != EIoErrorCode::Ok)
827   Вызывает DispatcherRequest->SetFailed()
831 Объявляет — UE::TUniqueLock Lock(Mutex);
832 Вызывает CompletedDispatcherRequests.AddTail(DispatcherRequest)
834 Вызывает BackendContext->WakeUpDispatcherThreadDelegate.Execute()
```

<a id="sym-1509411"></a>

## UE::IoStore::FFileIoDispatcherBackend::ResolveIoRequests::__anon87821fa50302

Source/Runtime/PakFile/Private/FileIoDispatcherBackend.cpp, строка 906 · function

```
UE::IoStore::FFileIoDispatcherBackend::ResolveIoRequests::__anon87821fa50302(FIoFileReadResult&& Result)
```

Лямбда AST · строки 906–921

```
905 Захват лямбды — [this]
907 Объявляет — FIoRequestImpl* DispatcherRequest = reinterpret_cast<FIoRequestImpl*>(Result.UserData);
908 Если (DispatcherRequest->IsCancelled() == false && Result.ErrorCode != EIoErrorCode::Ok)
910   Вызывает DispatcherRequest->SetFailed()
911   Если (Result.ErrorCode == EIoErrorCode::SignatureError)
913     Вызывает HandleSignatureError(*DispatcherRequest, Result.FailedBlockId)
917 Объявляет — UE::TUniqueLock Lock(Mutex);
918 Вызывает CompletedDispatcherRequests.AddTail(DispatcherRequest)
920 Вызывает BackendContext->WakeUpDispatcherThreadDelegate.Execute()
```

<a id="sym-1509412"></a>

## UE::IoStore::FFileIoDispatcherBackend::GetCompletedIoRequests

Source/Runtime/PakFile/Private/FileIoDispatcherBackend.cpp, строка 936 · function

```
FIoRequestImpl * UE::IoStore::FFileIoDispatcherBackend::GetCompletedIoRequests()
```

AST · строки 936–969

```
938 Вызывает LLM_SCOPE_BYNAME(TEXT("FileSystem/FileIoStore"))
940 Объявляет — FIoRequestList LocalCompletedDispatcherRequests;
942 Объявляет — UE::TUniqueLock Lock(Mutex);
943 Записывает в LocalCompletedDispatcherRequests значение MoveTemp(CompletedDispatcherRequests)
944 Записывает в CompletedDispatcherRequests значение FIoRequestList()
947 Перебор — for (FIoRequestImpl& DispatcherRequest : LocalCompletedDispatcherRequests)
949   Объявляет — FResolvedRequest& ResolvedRequest = FResolvedRequest::Get(DispatcherRequest);
950   Вызывает FPlatformIoDispatcher::Get().DeleteRequest(ResolvedRequest.PlatformRequest)
951   Вызывает check(ResolvedRequest.ChunkInfo.GetContainer().ActiveReadCount > 0)
952   Вызывает ResolvedRequest.ChunkInfo.GetContainer().ActiveReadCount.fetch_sub(1, std::memory_order_relaxed)
954   Объявляет — const bool bSucceeded = !DispatcherRequest.IsFailed() && !DispatcherRequest.IsCancelled();
955   Вызывает check(!bSucceeded || ResolvedRequest.Buffer.GetSize() > 0 || DispatcherRequest.GetBuffer().GetSize() > 0)
956   Если (bSucceeded)
958     Если (DispatcherRequest.HasBuffer() == false)
960       Вызывает DispatcherRequest.SetResult(MoveTemp(ResolvedRequest.Buffer))
964   Вызывает RequestAllocator.Destroy(&ResolvedRequest)
965   Записывает в DispatcherRequest.BackendData значение nullptr
968 Возвращает LocalCompletedDispatcherRequests.GetHead()
```

<a id="sym-1509413"></a>

## UE::IoStore::FFileIoDispatcherBackend::CancelIoRequest

Source/Runtime/PakFile/Private/FileIoDispatcherBackend.cpp, строка 971 · function

```
void UE::IoStore::FFileIoDispatcherBackend::CancelIoRequest(FIoRequestImpl * DispatcherRequest)
```

AST · строки 971–977

```
973 Если (FResolvedRequest* ResolvedRequest = FResolvedRequest::TryGet(DispatcherRequest))
975   Вызывает FPlatformIoDispatcher::Get().CancelRequest(ResolvedRequest->PlatformRequest)
```

<a id="sym-1509414"></a>

## UE::IoStore::FFileIoDispatcherBackend::UpdatePriorityForIoRequest

Source/Runtime/PakFile/Private/FileIoDispatcherBackend.cpp, строка 979 · function

```
void UE::IoStore::FFileIoDispatcherBackend::UpdatePriorityForIoRequest(FIoRequestImpl * DispatcherRequest)
```

AST · строки 979–985

```
981 Если (FResolvedRequest* ResolvedRequest = FResolvedRequest::TryGet(DispatcherRequest))
983   Вызывает FPlatformIoDispatcher::Get().UpdatePriority(ResolvedRequest->PlatformRequest, DispatcherRequest->Priority)
```

<a id="sym-1509415"></a>

## UE::IoStore::FFileIoDispatcherBackend::DoesChunkExist

Source/Runtime/PakFile/Private/FileIoDispatcherBackend.cpp, строка 987 · function

```
bool UE::IoStore::FFileIoDispatcherBackend::DoesChunkExist(const FIoChunkId & ChunkId) const
```

AST · строки 987–993

```
989 Объявляет — FReadScopeLock ReadScope(IoStore.GetLock());
991 Объявляет — const FChunkInfo ChunkInfo = IoStore.GetChunkInfo(ChunkId);
992 Возвращает ChunkInfo.IsValid()
```

<a id="sym-1509416"></a>

## UE::IoStore::FFileIoDispatcherBackend::GetSizeForChunk

Source/Runtime/PakFile/Private/FileIoDispatcherBackend.cpp, строка 995 · function

```
TIoStatusOr<uint64> UE::IoStore::FFileIoDispatcherBackend::GetSizeForChunk(const FIoChunkId & ChunkId) const
```

AST · строки 995–1005

```
997 Объявляет — FReadScopeLock ReadScope(IoStore.GetLock());
999 Если (const FChunkInfo ChunkInfo = IoStore.GetChunkInfo(ChunkId); ChunkInfo.IsValid())
1001   Возвращает ChunkInfo.Size()
1004 Возвращает FIoStatus::Unknown
```

<a id="sym-1509417"></a>

## UE::IoStore::FFileIoDispatcherBackend::OpenMapped

Source/Runtime/PakFile/Private/FileIoDispatcherBackend.cpp, строка 1007 · function

```
TIoStatusOr<FIoMappedRegion> UE::IoStore::FFileIoDispatcherBackend::OpenMapped(const FIoChunkId & ChunkId,const FIoReadOptions & Options)
```

AST · строки 1007–1070

```
1009 Если (!FPlatformProperties::SupportsMemoryMappedFiles())
1011   Возвращает FIoStatus(EIoErrorCode::Unknown, TEXT("Platform does not support memory mapped files"))
1014 Если (Options.GetTargetVa() != nullptr)
1016   Возвращает FIoStatus(EIoErrorCode::InvalidParameter, TEXT("Invalid read options"))
1019 Объявляет — FWriteScopeLock WriteScope(IoStore.GetLock());
1020 Объявляет — FChunkInfo ChunkInfo = IoStore.GetChunkInfo(ChunkId);
1021 Если (ChunkInfo.IsValid() == false)
1023   Возвращает FIoStatus(EIoErrorCode::NotFound)
1026 Объявляет — const int64 ResolvedOffset = ChunkInfo.Offset();
1027 Объявляет — const int64 ResolvedSize = FMath::Min(Options.GetSize(), ChunkInfo.Size() - Options.GetOffset());
1028 Объявляет — FContainer& Container = ChunkInfo.GetContainer();
1029 Объявляет — const int32 BlockIndex = IntCastChecked<int32>(ResolvedOffset / Container.CompressionBlockSize);
1031 Объявляет — const FIoStoreTocCompressedBlockEntry& Block = Container.CompressionBlocks[BlockIndex];
1032 Объявляет — uint64 BlockOffsetInPartition = MAX_uint64;
1033 Объявляет — FContainerPartition& Partition = Container.GetPartition(Block.GetOffset(), BlockOffsetInPartition);
1035 Если (Partition.MappedFileHandle.IsValid() == false)
1037   Объявляет — IPlatformFile& Ipf = FPlatformFileManager::Get().GetPlatformFile();
1038   Если (FOpenMappedResult Result = Ipf.OpenMappedEx2(*Partition.Filename); !Result.HasError())
1040     Записывает в Partition.MappedFileHandle значение Result.StealValue()
1042   Иначе
1044     Вызывает UE_LOGF(LogIoStore, Error, "Failed to memory map chunk, ChunkId='%ls', Filename='%ls', Reason='%ls'", *LexToString(ChunkId), *Partition.Filename, *Result.GetError().GetMessage())
1049 Если (Partition.MappedFileHandle.IsValid() == false)
1051   Возвращает FIoStatus(EIoErrorCode::FileOpenFailed)
1054 Объявляет — IMappedFileHandle& MappedFileHandle = *Partition.MappedFileHandle.Get();
1055 Если (IMappedFileRegion* MappedFileRegion = MappedFileHandle.MapRegion(BlockOffsetInPartition + Options.GetOffset(), ResolvedSize))
1057   Возвращает FIoMappedRegion { .MappedFileHandle = new FMappedFileProxy(Partition.MappedFileHandle.Get(), MappedFileHandle.GetFileSize(), IntCastChecked<int64>(BlockOffsetInPartition)), .MappedFileRegion = MappedFileRegion }
1063 Иначе
1065   Вызывает UE_LOGF(LogIoStore, Error, "Failed to memory map region, ChunkId='%ls', Filename='%ls', Region=(%llu, %lld)", *LexToString(ChunkId), *Partition.Filename, BlockOffsetInPartition + Options.GetOffset(), ResolvedSize)
1069 Возвращает FIoStatus(EIoErrorCode::FileOpenFailed)
```

<a id="sym-1509418"></a>

## UE::IoStore::FFileIoDispatcherBackend::HandleSignatureError

Source/Runtime/PakFile/Private/FileIoDispatcherBackend.cpp, строка 1072 · function

```
void UE::IoStore::FFileIoDispatcherBackend::HandleSignatureError(FIoRequestImpl & DispatcherRequest,uint32 FailedBlockIndex)
```

AST · строки 1072–1106

```
1074 Объявляет — FIoSignatureError SignatureError;
1076 Объявляет — FWriteScopeLock _(IoStore.GetLock());
1078 Объявляет — FResolvedRequest& ResolvedRequest = FResolvedRequest::Get(DispatcherRequest);
1079 Объявляет — const FContainer& Container = ResolvedRequest.ChunkInfo.GetContainer();
1080 Объявляет — const FIoStoreTocCompressedBlockEntry& Block = Container.CompressionBlocks[FailedBlockIndex];
1082 Объявляет — int32 PartIdx = 0;
1083 Перебор — for (const FContainerPartition& Part : Container.Partitions)
1085   Если (Part.FileHandle.Value() == ResolvedRequest.FileHandle.Value())
1087     Выходит из ближайшего цикла или switch — break;
1089   Операция — PartIdx++
1092 Вызывает UE_LOGF(LogIoStore, Warning, "Signature error detected, ChunkId='%ls', Filename='%ls', Offset=%llu", *LexToString(DispatcherRequest.ChunkId), *Container.Partitions[PartIdx].Filename, Block.GetOffset())
1095 Записывает в SignatureError.ContainerName значение Container.BaseFilePath
1096 Записывает в SignatureError.BlockIndex значение FailedBlockIndex
1097 Записывает в SignatureError.ExpectedHash значение Container.CompressionBlockHashes[FailedBlockIndex]
1101 Вызывает check(BackendContext)
1102 Если (BackendContext->SignatureErrorDelegate.IsBound())
1104   Вызывает BackendContext->SignatureErrorDelegate.Broadcast(SignatureError)
```

<a id="sym-1509419"></a>

## UE::IoStore::MakeFileIoDispatcherBackend

Source/Runtime/PakFile/Private/FileIoDispatcherBackend.cpp, строка 1109 · function

```
TSharedPtr<IFileIoDispatcherBackend> UE::IoStore::MakeFileIoDispatcherBackend()
```

AST · строки 1109–1112

```
1111 Возвращает MakeShared<FFileIoDispatcherBackend>()
```

<a id="sym-1509420"></a>

## UE::IoStore::ENUM_CLASS_FLAGS

Source/Runtime/PakFile/Private/FileIoDispatcherBackend.h, строка 22 · prototype

```
UE::IoStore::ENUM_CLASS_FLAGS(ETocMountOptions)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1509421"></a>

## UE::IoStore::IFileIoDispatcherBackend::~IFileIoDispatcherBackend

Source/Runtime/PakFile/Private/FileIoDispatcherBackend.h, строка 28 · prototype

```
UE::IoStore::IFileIoDispatcherBackend::~IFileIoDispatcherBackend()
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1509422"></a>

## UE::IoStore::IFileIoDispatcherBackend::Mount

Source/Runtime/PakFile/Private/FileIoDispatcherBackend.h, строка 30 · prototype

```
TIoStatusOr<FIoContainerHeader> UE::IoStore::IFileIoDispatcherBackend::Mount(const TCHAR * TocPath,int32 Order,const FGuid & EncryptionKeyGuid,const FAES::FAESKey & EncryptionKey,ETocMountOptions Options=ETocMountOptions::None)
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1509423"></a>

## UE::IoStore::IFileIoDispatcherBackend::Unmount

Source/Runtime/PakFile/Private/FileIoDispatcherBackend.h, строка 36 · prototype

```
bool UE::IoStore::IFileIoDispatcherBackend::Unmount(const TCHAR * TocPath)
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1509424"></a>

## UE::IoStore::IFileIoDispatcherBackend::ReopenAllFileHandles

Source/Runtime/PakFile/Private/FileIoDispatcherBackend.h, строка 37 · prototype

```
void UE::IoStore::IFileIoDispatcherBackend::ReopenAllFileHandles()
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1509425"></a>

## UE::IoStore::MakeFileIoDispatcherBackend

Source/Runtime/PakFile/Private/FileIoDispatcherBackend.h, строка 40 · prototype

```
TSharedPtr<IFileIoDispatcherBackend> UE::IoStore::MakeFileIoDispatcherBackend()
```

[Разбор связанной реализации](symbols-1510.md#sym-1509419)

<a id="sym-1509426"></a>

## LexToString

Source/Runtime/PakFile/Private/FileIoDispatcherBackend.h, строка 44 · function

```
const TCHAR * LexToString(UE::IoStore::ETocMountOptions MountOptions)
```

AST · строки 44–55

```
46 Объявляет — static const TCHAR* Names[] { TEXT("None"), TEXT("WithSoftReferences") };
51 Операция — static_assert(std::size(Names) == (1 + SIZE_T(UE::IoStore::ETocMountOptions::Last)));
54 Возвращает Names[int32(MountOptions)]
```

<a id="sym-1509427"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/PakFile/Private/FilePackageStore.cpp, строка 16 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogFilePackageStore,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1509428"></a>

## UE::FilePackageStorePrivate::IsSlotEnd

Source/Runtime/PakFile/Private/FilePackageStore.cpp, строка 30 · function

```
bool UE::FilePackageStorePrivate::IsSlotEnd(uint16 Quarter)
```

AST · строки 30–33

```
32 Возвращает Quarter & QuarterSlotEndMask
```

<a id="sym-1509429"></a>

## UE::FilePackageStorePrivate::GetSlotSortRadix

Source/Runtime/PakFile/Private/FilePackageStore.cpp, строка 42 · function

```
uint32 UE::FilePackageStorePrivate::GetSlotSortRadix(FPackageId PID)
```

AST · строки 42–45

```
44 Возвращает static_cast<uint32>(PID.Value() >> 32)
```

<a id="sym-1509430"></a>

## UE::FilePackageStorePrivate::Split

Source/Runtime/PakFile/Private/FilePackageStore.cpp, строка 47 · function

```
FPackageIdKey UE::FilePackageStorePrivate::Split(FPackageId PID,uint32 SlotBits)
```

AST · строки 47–56

```
49 Вызывает check(PID.IsValid())
50 Вызывает check(SlotBits >= MinSlotBits && SlotBits <= MaxSlotBits)
51 Объявляет — FPackageIdKey Out;
52 Записывает в Out.SlotIndex значение static_cast<uint32>(PID.Value() >> (64 - SlotBits))
53 Записывает в Out.Half значение static_cast<uint32>(PID.Value() >> QuarterBits)
54 Записывает в Out.Quarter значение static_cast<uint16>(PID.Value()) & QuarterMask
55 Возвращает Out
```

<a id="sym-1509431"></a>

## UE::FilePackageStorePrivate::Fuse

Source/Runtime/PakFile/Private/FilePackageStore.cpp, строка 58 · function

```
FPackageId UE::FilePackageStorePrivate::Fuse(FPackageIdKey Key,uint32 SlotBits)
```

AST · строки 58–64

```
60 Объявляет — uint64 SlotPart = uint64(Key.SlotIndex) << (64 - SlotBits);
61 Объявляет — uint64 HalfPart = uint64(Key.Half) << QuarterBits;
62 Объявляет — uint64 QuarterPart = uint64(Key.Quarter & QuarterMask);
63 Возвращает FPackageId::FromValue(QuarterPart | HalfPart | SlotPart)
```

<a id="sym-1509432"></a>

## UE::FilePackageStorePrivate::GetNumSlots

Source/Runtime/PakFile/Private/FilePackageStore.cpp, строка 66 · function

```
uint32 UE::FilePackageStorePrivate::GetNumSlots(uint32 NumValues)
```

AST · строки 66–71

```
68 Объявляет — uint32 AvgValuesPerSlot = 4;
69 Объявляет — uint32 Out = FMath::RoundUpToPowerOfTwo(NumValues / AvgValuesPerSlot);
70 Возвращает FMath::Max(MinSlots, Out)
```

<a id="sym-1509433"></a>

## UE::FilePackageStorePrivate::operator ==

Source/Runtime/PakFile/Private/FilePackageStore.cpp, строка 73 · function

```
bool UE::FilePackageStorePrivate::operator ==(FEntryHandle A,FEntryHandle B)
```

AST · строки 73–77

```
75 Операция — static_assert(sizeof(FEntryHandle) == sizeof(uint32));
76 Возвращает reinterpret_cast<uint32&>(A) == reinterpret_cast<uint32&>(B)
```

<a id="sym-1509434"></a>

## UE::FilePackageStorePrivate::SortByEntryOffset

Source/Runtime/PakFile/Private/FilePackageStore.cpp, строка 79 · function

```
FORCENOINLINE void UE::FilePackageStorePrivate::SortByEntryOffset(TArray<TPair<FPackageId,FEntryHandle>> & Pairs)
```

AST · строки 79–86

```
81 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SortByEntryOffset)
82 Объявляет — TArray<TPair<FPackageId, FEntryHandle>> Sorted;
83 Вызывает Sorted.SetNumUninitialized(Pairs.Num())
84 Вызывает RadixSort32(Sorted.GetData(), Pairs.GetData(), Pairs.Num(), [](TPair<FPackageId, FEntryHandle> P) { return P.Value.Offset; } )
85 Вызывает Swap(Sorted, Pairs)
```

<a id="sym-1509435"></a>

## UE::FilePackageStorePrivate::SortByEntryOffset::__anon4df23ef70102

Source/Runtime/PakFile/Private/FilePackageStore.cpp, строка 84 · function

```
UE::FilePackageStorePrivate::SortByEntryOffset::__anon4df23ef70102(TPair<FPackageId, FEntryHandle> P)
```

Лямбда AST · строки 84–84

```
84 Захват лямбды — []
84 Возвращает P.Value.Offset
```

<a id="sym-1509436"></a>

## UE::FilePackageStorePrivate::SortBySlotIndex

Source/Runtime/PakFile/Private/FilePackageStore.cpp, строка 88 · function

```
FORCENOINLINE void UE::FilePackageStorePrivate::SortBySlotIndex(TArray<TPair<FPackageId,FEntryHandle>> & Pairs)
```

AST · строки 88–95

```
90 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SortBySlotIndex)
91 Объявляет — TArray<TPair<FPackageId, FEntryHandle>> Sorted;
92 Вызывает Sorted.SetNumUninitialized(Pairs.Num())
93 Вызывает RadixSort32(Sorted.GetData(), Pairs.GetData(), Pairs.Num(), [](TPair<FPackageId, FEntryHandle> P) { return GetSlotSortRadix(P.Key); } )
94 Вызывает Swap(Sorted, Pairs)
```

<a id="sym-1509437"></a>

## UE::FilePackageStorePrivate::SortBySlotIndex::__anon4df23ef70202

Source/Runtime/PakFile/Private/FilePackageStore.cpp, строка 93 · function

```
UE::FilePackageStorePrivate::SortBySlotIndex::__anon4df23ef70202(TPair<FPackageId, FEntryHandle> P)
```

Лямбда AST · строки 93–93

```
93 Захват лямбды — []
93 Возвращает GetSlotSortRadix(P.Key)
```

<a id="sym-1509438"></a>

## UE::FilePackageStorePrivate::FPackageIdMap::FPackageIdMap

Source/Runtime/PakFile/Private/FilePackageStore.cpp, строка 102 · function

```
UE::FilePackageStorePrivate::FPackageIdMap::FPackageIdMap(TArray<TPair<FPackageId,FEntryHandle>> && Pairs)
```

AST · строки 102–138

```
103 Инициализирует — : MaxValues(Align(Pairs.Num(), ValuesAlignment)) , SlotBits(Pairs.IsEmpty() ? 0 : FMath::CountTrailingZeros(GetNumSlots(Pairs.Num()))) , Values((uint16*)FMemory::Malloc(MaxValues * BytesPerValue))
107 Вызывает check(SlotBits == 0 || SlotBits >= MinSlotBits && SlotBits <= MaxSlotBits)
110 Записывает в Slots значение (uint32*)FMemory::Malloc(sizeof(uint32) * NumSlots())
111 Вызывает FMemory::Memset(Slots, 0xFF, sizeof(uint32) * NumSlots())
113 Вызывает SortBySlotIndex(Pairs)
116 Объявляет — uint16* Quarters = Values;
117 Объявляет — uint32* Halves = reinterpret_cast<uint32*>(Values + MaxValues);
118 Объявляет — FEntryHandle* Entries = reinterpret_cast<FEntryHandle*>(Halves + MaxValues);
119 Цикл — for (uint32 Idx = 0, Num = Pairs.Num(); Idx < Num; ++Idx)
121   Объявляет — FPackageIdKey Key = Split(Pairs[Idx].Key, SlotBits);
123   Если (Slots[Key.SlotIndex] == EmptySlotValue)
125     Записывает в Slots[Key.SlotIndex] значение Idx
127   Иначе
129     Вызывает check(Idx > 0 && IsSlotEnd(Values[Idx - 1]))
130     Вызывает check(Split(Pairs[Idx - 1].Key, SlotBits).SlotIndex == Key.SlotIndex)
131     Обновляет Values[Idx - 1] операцией &= с QuarterMask
134   Записывает в Quarters[Idx] значение Key.Quarter | QuarterSlotEndMask
135   Записывает в Halves[Idx] значение Key.Half
136   Записывает в Entries[Idx] значение Pairs[Idx].Value
```

<a id="sym-1509439"></a>

## UE::FilePackageStorePrivate::FPackageIdMap::operator =

Source/Runtime/PakFile/Private/FilePackageStore.cpp, строка 139 · function

```
FPackageIdMap & UE::FilePackageStorePrivate::FPackageIdMap::operator =(FPackageIdMap && O)
```

Границы Ctags · строки 139–148

```
141 Если (this != &O)
143   Вызывает Empty()
144   Вызывает FMemory::Memcpy(*this, O)
145   Вызывает FMemory::Memzero(O)
147 Возвращает *this
```

<a id="sym-1509440"></a>

## UE::FilePackageStorePrivate::FPackageIdMap::Empty

Source/Runtime/PakFile/Private/FilePackageStore.cpp, строка 150 · function

```
void UE::FilePackageStorePrivate::FPackageIdMap::Empty()
```

AST · строки 150–155

```
152 Вызывает FMemory::Free(Slots)
153 Вызывает FMemory::Free(Values)
154 Вызывает FMemory::Memzero(*this)
```

<a id="sym-1509441"></a>

## UE::FilePackageStorePrivate::FPackageIdMap::Find

Source/Runtime/PakFile/Private/FilePackageStore.cpp, строка 157 · function

```
const FEntryHandle * UE::FilePackageStorePrivate::FPackageIdMap::Find(FPackageId InKey) const
```

AST · строки 157–197

```
159 Если (MaxValues == 0)
161   Возвращает nullptr
164 Объявляет — FPackageIdKey Key = Split(InKey, SlotBits);
165 Объявляет — uint32 Idx = Slots[Key.SlotIndex];
167 Объявляет — uint32* Halves = reinterpret_cast<uint32*>(Values + MaxValues);
168 Объявляет — FEntryHandle* Entries = reinterpret_cast<FEntryHandle*>(Halves + MaxValues);
170 Вызывает FPlatformMisc::Prefetch(Values + Idx)
171 Вызывает FPlatformMisc::Prefetch(Halves + Idx)
172 Вызывает FPlatformMisc::Prefetch(Entries + Idx)
174 Если (Idx == EmptySlotValue)
176   Возвращает nullptr
179 Цикл с условием — while (true)
181   Вызывает check(Idx < MaxValues)
182   Объявляет — uint16 Quarter = Values[Idx];
183   Если (Key.Quarter != (Quarter & QuarterMask))
185     Если (IsSlotEnd(Quarter))
187       Возвращает nullptr
190   Иначе
190     Если (Key.Half == Halves[Idx])
192       Возвращает Entries + Idx
195   Операция — ++Idx
```

<a id="sym-1509442"></a>

## UE::FilePackageStorePrivate::FPackageIdMap::GetAllocatedSize

Source/Runtime/PakFile/Private/FilePackageStore.cpp, строка 199 · function

```
uint64 UE::FilePackageStorePrivate::FPackageIdMap::GetAllocatedSize() const
```

AST · строки 199–202

```
201 Возвращает NumSlots() * sizeof(uint32) + MaxValues * BytesPerValue
```

<a id="sym-1509443"></a>

## UE::FilePackageStorePrivate::FPackageIdMap::FConstIterator::FConstIterator

Source/Runtime/PakFile/Private/FilePackageStore.cpp, строка 207 · function

```
UE::FilePackageStorePrivate::FPackageIdMap::FConstIterator::FConstIterator(const FPackageIdMap & Map)
```

AST · строки 207–214

```
208 Инициализирует — : Slots(Map.Slots) , Values(Map.Values) , SlotBits(Map.SlotBits) , NumSlots(Map.NumSlots()) , MaxValues(Map.MaxValues) , ValueIdx(GetSlotValue())
214 Пустое тело функции.
```

<a id="sym-1509444"></a>

## UE::FilePackageStorePrivate::FPackageIdMap::FConstIterator::operator bool

Source/Runtime/PakFile/Private/FilePackageStore.cpp, строка 216 · function

```
UE::FilePackageStorePrivate::FPackageIdMap::FConstIterator::operator bool() const
```

Результат определяет оператор < для левого операнда SlotIdx и правого операнда NumSlots.

Границы Ctags · строки 216–219

```
218 Возвращает SlotIdx < NumSlots
```

<a id="sym-1509445"></a>

## UE::FilePackageStorePrivate::FPackageIdMap::FConstIterator::operator *

Source/Runtime/PakFile/Private/FilePackageStore.cpp, строка 221 · function

```
TPair<FPackageId,FEntryHandle> UE::FilePackageStorePrivate::FPackageIdMap::FConstIterator::operator *() const
```

AST · строки 221–233

```
223 Вызывает check(*this)
225 Объявляет — FEntryHandle Value = GetEntries()[ValueIdx];
227 Объявляет — FPackageIdKey Key;
228 Записывает в Key.SlotIndex значение SlotIdx
229 Записывает в Key.Half значение GetHalves()[ValueIdx]
230 Записывает в Key.Quarter значение Values[ValueIdx]
232 Возвращает { Fuse(Key, SlotBits), Value }
```

<a id="sym-1509446"></a>

## UE::FilePackageStorePrivate::FPackageIdMap::FConstIterator::operator ++

Source/Runtime/PakFile/Private/FilePackageStore.cpp, строка 235 · function

```
void UE::FilePackageStorePrivate::FPackageIdMap::FConstIterator::operator ++()
```

AST · строки 235–249

```
237 Вызывает check(*this)
239 Если (IsSlotEnd(Values[ValueIdx]))
241   Операция — ++SlotIdx
242   Записывает в ValueIdx значение GetSlotValue()
244 Иначе
246   Операция — ++ValueIdx
247   Вызывает check(ValueIdx < MaxValues)
```

<a id="sym-1509447"></a>

## UE::FilePackageStorePrivate::FPackageIdMap::FConstIterator::GetSlotValue

Source/Runtime/PakFile/Private/FilePackageStore.cpp, строка 260 · function

```
uint32 UE::FilePackageStorePrivate::FPackageIdMap::FConstIterator::GetSlotValue()
```

AST · строки 260–268

```
262 Цикл с условием — while (SlotIdx < NumSlots && Slots[SlotIdx] == EmptySlotValue)
264   Операция — ++SlotIdx
267 Возвращает *this ? Slots[SlotIdx] : 0
```

<a id="sym-1509448"></a>

## UE::FilePackageStorePrivate::FPackageIdMap::FConstIterator::GetHalves

Source/Runtime/PakFile/Private/FilePackageStore.cpp, строка 270 · function

```
const uint32 * UE::FilePackageStorePrivate::FPackageIdMap::FConstIterator::GetHalves() const
```

AST · строки 270–273

```
272 Возвращает reinterpret_cast<const uint32*>(Values + MaxValues)
```

<a id="sym-1509449"></a>

## UE::FilePackageStorePrivate::FPackageIdMap::FConstIterator::GetEntries

Source/Runtime/PakFile/Private/FilePackageStore.cpp, строка 275 · function

```
const FEntryHandle * UE::FilePackageStorePrivate::FPackageIdMap::FConstIterator::GetEntries() const
```

AST · строки 275–278

```
277 Возвращает reinterpret_cast<const FEntryHandle*>(GetHalves() + MaxValues)
```

<a id="sym-1509450"></a>

## UE::FilePackageStorePrivate::ToArray

Source/Runtime/PakFile/Private/FilePackageStore.cpp, строка 281 · function

```
TArray<TPair<FPackageId,FEntryHandle>> UE::FilePackageStorePrivate::ToArray(const FPackageIdMap & Map)
```

AST · строки 281–290

```
283 Объявляет — TArray<TPair<FPackageId, FEntryHandle>> Out;
284 Вызывает Out.Reserve(Map.GetCapacity())
285 Цикл — for (FPackageIdMap::FConstIterator It(Map); It; ++It)
287   Вызывает Out.Add(*It)
289 Возвращает Out
```

<a id="sym-1509451"></a>

## UE::FilePackageStorePrivate::GetRootPathFromPackageName

Source/Runtime/PakFile/Private/FilePackageStore.cpp, строка 294 · function

```
FStringView UE::FilePackageStorePrivate::GetRootPathFromPackageName(const FStringView Path)
```

AST · строки 294–303

```
296 Объявляет — FStringView RootPath;
297 Объявляет — int32 SecondForwardSlash = INDEX_NONE;
298 Если (ensure(FStringView(Path.GetData() + 1, Path.Len() - 1).FindChar(TEXT('/'), SecondForwardSlash)))
300   Записывает в RootPath значение FStringView(Path.GetData(), SecondForwardSlash + 2)
302 Возвращает RootPath
```

<a id="sym-1509452"></a>

## UE::FilePackageStorePrivate::IsEmpty

Source/Runtime/PakFile/Private/FilePackageStore.cpp, строка 305 · function

```
bool UE::FilePackageStorePrivate::IsEmpty(FEntryHandle Handle)
```

AST · строки 305–308

```
307 Возвращает Handle.HasPackageIds + Handle.HasShaderMaps + Handle.HasSoftRefs == 0
```

<a id="sym-1509453"></a>

## IsEmpty

Source/Runtime/PakFile/Private/FilePackageStore.cpp, строка 312 · function

```
bool IsEmpty(const FFilePackageStoreEntry & E,const FFilePackageStoreEntrySoftReferences * SoftRefs)
```

AST · строки 312–315

```
314 Возвращает (E.ImportedPackages.Num() + E.ShaderMapHashes.Num() == 0) && (SoftRefs == nullptr || SoftRefs->Indices.Num() == 0)
```

<a id="sym-1509454"></a>

## FFilePackageStoreBackend::BeginRead

Source/Runtime/PakFile/Private/FilePackageStore.cpp, строка 319 · function

```
void FFilePackageStoreBackend::BeginRead()
```

AST · строки 319–326

```
321 Вызывает EntriesLock.ReadLock()
322 Если (bNeedsContainerUpdate)
324   Вызывает Update()
```

<a id="sym-1509455"></a>

## FFilePackageStoreBackend::EndRead

Source/Runtime/PakFile/Private/FilePackageStore.cpp, строка 328 · function

```
void FFilePackageStoreBackend::EndRead()
```

Передаёт управление EntriesLock.ReadUnlock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 328–331

```
330 Вызывает EntriesLock.ReadUnlock()
```

<a id="sym-1509456"></a>

## FFilePackageStoreBackend::GetPackageStoreEntry

Source/Runtime/PakFile/Private/FilePackageStore.cpp, строка 333 · function

```
EPackageStoreEntryStatus FFilePackageStoreBackend::GetPackageStoreEntry(FPackageId PackageId,FName PackageName,FPackageStoreEntry & OutPackageStoreEntry)
```

AST · строки 333–357

```
336 Если (const FEntryHandle* Entry = PackageEntries.Find(PackageId))
338   Если (!IsEmpty(*Entry))
340     Записывает в OutPackageStoreEntry.ImportedPackageIds значение GetImportedPackages(*Entry)
341     Записывает в OutPackageStoreEntry.ShaderMapHashes значение GetShaderHashes(*Entry)
344   Ветка препроцессора — #if WITH_EDITOR
345     Объявляет — const FFilePackageStoreEntry* FindOptionalSegmentEntry = OptionalSegmentStoreEntriesMap.FindRef(PackageId);
346     Если (FindOptionalSegmentEntry)
348       Записывает в OutPackageStoreEntry.OptionalSegmentImportedPackageIds значение MakeArrayView(FindOptionalSegmentEntry->ImportedPackages.Data(), FindOptionalSegmentEntry->ImportedPackages.Num())
349       Записывает в OutPackageStoreEntry.bHasOptionalSegment значение true
353   Возвращает EPackageStoreEntryStatus::Ok
356 Возвращает EPackageStoreEntryStatus::Missing
```

<a id="sym-1509457"></a>

## FFilePackageStoreBackend::GetPackageRedirectInfo

Source/Runtime/PakFile/Private/FilePackageStore.cpp, строка 359 · function

```
bool FFilePackageStoreBackend::GetPackageRedirectInfo(FPackageId PackageId,FName & OutSourcePackageName,FPackageId & OutRedirectedToPackageId)
```

AST · строки 359–390

```
361 Объявляет — TTuple<FName, FPackageId>* FindRedirect = RedirectsPackageMap.Find(PackageId);
362 Если (FindRedirect)
364   Записывает в OutSourcePackageName значение FindRedirect->Get<0>()
365   Записывает в OutRedirectedToPackageId значение FindRedirect->Get<1>()
366   Вызывает UE_LOGF(LogFilePackageStore, Verbose, "Redirecting from %ls to 0x%ls", *OutSourcePackageName.ToString(), *LexToString(OutRedirectedToPackageId))
367   Возвращает true
370 Если (!GIsEditor)
372   Объявляет — const FName* FindLocalizedPackageSourceName = LocalizedPackages.Find(PackageId);
373   Если (FindLocalizedPackageSourceName)
375     Объявляет — FName LocalizedPackageName = FPackageLocalizationManager::Get().FindLocalizedPackageName(*FindLocalizedPackageSourceName);
376     Если (!LocalizedPackageName.IsNone())
378       Объявляет — FPackageId LocalizedPackageId = FPackageId::FromName(LocalizedPackageName);
379       Если (PackageEntries.Find(LocalizedPackageId))
381         Записывает в OutSourcePackageName значение *FindLocalizedPackageSourceName
382         Записывает в OutRedirectedToPackageId значение LocalizedPackageId
383         Вызывает UE_LOGF(LogFilePackageStore, Verbose, "Redirecting from localized package %ls to 0x%ls", *OutSourcePackageName.ToString(), *LexToString(OutRedirectedToPackageId))
384         Возвращает true
389 Возвращает false
```

<a id="sym-1509458"></a>

## FFilePackageStoreBackend::GetSoftReferences

Source/Runtime/PakFile/Private/FilePackageStore.cpp, строка 392 · function

```
TConstArrayView<uint32> FFilePackageStoreBackend::GetSoftReferences(FPackageId PackageId,TConstArrayView<FPackageId> & OutPackageIds)
```

AST · строки 392–444

```
394 Если (const FEntryHandle* Entry = PackageEntries.Find(PackageId); Entry != nullptr)
396   Если (IsEmpty(*Entry))
398     Записывает в OutPackageIds значение TConstArrayView<FPackageId>()
399     Возвращает TConstArrayView<uint32>()
402   Если (Entry->HasSoftRefs)
404     Объявляет — FMountedContainer* Container = Algo::FindByPredicate( MountedContainers, [Entry](const FMountedContainer& C) { return C.EntryDataRange.Contains(Entry->Offset); });
408     Если (Container != nullptr)
411       Если (!Container->ContainerHeader->SoftPackageReferences.bLoadedSoftPackageReferences)
413         Вызывает UE_LOGF(LogFilePackageStore, Error, "Attempting to read softreference information for package %ls but container %ls never loaded softreference information", *LexToString(PackageId), *LexToString(Container->ContainerHeader->ContainerId))
415       Записывает в OutPackageIds значение Container->ContainerHeader->SoftPackageReferences.PackageIds
416       Возвращает GetSoftReferenceIndices(*Entry)
418     Иначе
420       Вызывает UE_LOGF(LogFilePackageStore, Warning, "Failed to find container with soft references for package ID '%ls'", *LexToString(PackageId))
423   Иначе
443 Возвращает TConstArrayView<uint32>()
```

<a id="sym-1509459"></a>

## FFilePackageStoreBackend::GetSoftReferences::__anon4df23ef70302

Source/Runtime/PakFile/Private/FilePackageStore.cpp, строка 406 · function

```
FFilePackageStoreBackend::GetSoftReferences::__anon4df23ef70302(const FMountedContainer& C)
```

Лямбда AST · строки 406–406

```
406 Захват лямбды — [Entry]
406 Возвращает C.EntryDataRange.Contains(Entry->Offset)
```

<a id="sym-1509460"></a>

## FFilePackageStoreBackend::Mount

Source/Runtime/PakFile/Private/FilePackageStore.cpp, строка 446 · function

```
void FFilePackageStoreBackend::Mount(FIoContainerHeader * ContainerHeader,uint32 Order)
```

AST · строки 446–464

```
448 Вызывает LLM_SCOPE_BYNAME(TEXT("Filesystem/FilePackageStore"))
449 Объявляет — FWriteScopeLock _(EntriesLock);
450 Вызывает MountedContainers.Add({ ContainerHeader, Order, NextSequence++ })
452 Вызывает Algo::StableSort(MountedContainers, [](const FMountedContainer& A, const FMountedContainer& B) { if (A.Order == B.Order) { return A.Sequence > B.Sequence; } return A.Order > B.Order; })
460 Записывает в bNeedsContainerUpdate значение true
462 Вызывает UE_LOGF(LogFilePackageStore, Log, "Mounting container: Id=%ls, Order=%u, NumPackages=%d", *LexToString(ContainerHeader->ContainerId), Order, ContainerHeader->PackageIds.Num())
```

<a id="sym-1509461"></a>

## FFilePackageStoreBackend::Mount::__anon4df23ef70402

Source/Runtime/PakFile/Private/FilePackageStore.cpp, строка 453 · function

```
FFilePackageStoreBackend::Mount::__anon4df23ef70402(const FMountedContainer& A, const FMountedContainer& B)
```

Лямбда AST · строки 453–459

```
452 Захват лямбды — []
454 Если (A.Order == B.Order)
456   Возвращает A.Sequence > B.Sequence
458 Возвращает A.Order > B.Order
```

<a id="sym-1509462"></a>

## FFilePackageStoreBackend::Unmount

Source/Runtime/PakFile/Private/FilePackageStore.cpp, строка 466 · function

```
void FFilePackageStoreBackend::Unmount(const FIoContainerHeader * ContainerHeader)
```

AST · строки 466–478

```
468 Объявляет — FWriteScopeLock _(EntriesLock);
469 Цикл — for (auto It = MountedContainers.CreateIterator(); It; ++It)
471   Если (It->ContainerHeader == ContainerHeader)
473     Вызывает It.RemoveCurrent()
474     Записывает в bNeedsContainerUpdate значение true
475     Завершает вызов без значения
```

<a id="sym-1509463"></a>

## GetNumWords

Source/Runtime/PakFile/Private/FilePackageStore.cpp, строка 481 · function

```
uint32 GetNumWords(uint32 Num)
```

AST · строки 481–485

```
483 Операция — static_assert(sizeof(T) % sizeof(uint32) == 0);
484 Возвращает (sizeof(T) / sizeof(uint32)) * Num
```

<a id="sym-1509464"></a>

## FFilePackageStoreBackend::AddNewEntryData

Source/Runtime/PakFile/Private/FilePackageStore.cpp, строка 487 · function

```
FFilePackageStoreBackend::FEntryHandle FFilePackageStoreBackend::AddNewEntryData(const FFilePackageStoreEntry & Entry,const FFilePackageStoreEntrySoftReferences * SoftReferences)
```

AST · строки 487–526

```
489 Вызывает check(EntryData.Num() < (1u << FEntryHandle::OffsetBits))
490 Объявляет — FEntryHandle Out;
491 Записывает в Out.Offset значение EntryData.Num()
493 Если (IsEmpty(Entry, SoftReferences))
495   Вызывает EntryData.Add(0u)
497 Иначе
499   Объявляет — auto AppendEntryData = [this](const auto* Data, uint32 Num) { EntryData.Add(Num); EntryData.Append(reinterpret_cast<const uint32*>(Data), GetNumWords<decltype(*Data)>(Num)); };
505   Если (uint32 Num = Entry.ImportedPackages.Num())
507     Записывает в Out.HasPackageIds значение 1
508     Вызывает AppendEntryData(Entry.ImportedPackages.Data(), Num)
511   Если (uint32 Num = Entry.ShaderMapHashes.Num())
513     Записывает в Out.HasShaderMaps значение 1
514     Вызывает AppendEntryData(Entry.ShaderMapHashes.Data(), Num)
517   Если (uint32 Num = SoftReferences != nullptr ? SoftReferences->Indices.Num() : 0)
519     Записывает в Out.HasSoftRefs значение 1
520     Вызывает AppendEntryData(SoftReferences->Indices.Data(), Num)
524 Вызывает check((uint32)EntryData.Num() > Out.Offset)
525 Возвращает Out
```

<a id="sym-1509465"></a>

## FFilePackageStoreBackend::AddNewEntryData::__anon4df23ef70502

Source/Runtime/PakFile/Private/FilePackageStore.cpp, строка 500 · function

```
FFilePackageStoreBackend::AddNewEntryData::__anon4df23ef70502(const auto* Data, uint32 Num)
```

Лямбда AST · строки 500–503

```
499 Захват лямбды — [this]
501 Вызывает EntryData.Add(Num)
502 Вызывает EntryData.Append(reinterpret_cast<const uint32*>(Data), GetNumWords<decltype(*Data)>(Num))
```

<a id="sym-1509466"></a>

## FFilePackageStoreBackend::AddOldEntryData

Source/Runtime/PakFile/Private/FilePackageStore.cpp, строка 528 · function

```
FFilePackageStoreBackend::FEntryHandle FFilePackageStoreBackend::AddOldEntryData(FEntryHandle OldHandle,TConstArrayView<uint32> OldEntryData)
```

AST с фрагментами · строки 528–560

```
530 Вызывает check(EntryData.Num() < (1u << FEntryHandle::OffsetBits))
531 Объявляет — FEntryHandle Out = OldHandle;
532 Записывает в Out.Offset значение EntryData.Num()
534 Если (IsEmpty(OldHandle))
536   Вызывает EntryData.Add(0u)
538 Иначе
540   Объявляет — const uint32* It = &OldEntryData[OldHandle.Offset];
541   Объявляет — uint32 NumPackageWords = OldHandle.HasPackageIds ? 1 + GetNumWords<FPackageId>(*It) : 0;
542   Вызывает check(It + NumPackageWords <= OldEntryData.end()) EntryData.Append(It, NumPackageWords)
545   Обновляет It операцией += с NumPackageWords
547   Объявляет — uint32 NumShaderWords = OldHandle.HasShaderMaps ? 1 + GetNumWords<FShaderHash>(*It) : 0;
548   Вызывает check(It + NumShaderWords <= OldEntryData.end()) EntryData.Append(It, NumShaderWords)
551   Обновляет It операцией += с NumShaderWords
553   Объявляет — uint32 NumSoftRefWords = OldHandle.HasSoftRefs ? 1 + GetNumWords<uint32>(*It) : 0;
554   Вызывает check(It + NumSoftRefWords <= OldEntryData.end()) EntryData.Append(It, NumSoftRefWords)
558 Вызывает check((uint32)EntryData.Num() > Out.Offset)
559 Возвращает Out
```

<a id="sym-1509467"></a>

## MakeEntryDataSlice

Source/Runtime/PakFile/Private/FilePackageStore.cpp, строка 563 · function

```
TConstArrayView<T> MakeEntryDataSlice(const uint32 * NumHeader,TConstArrayView<uint32> Bounds)
```

AST · строки 563–570

```
565 Вызывает check(NumHeader >= Bounds.GetData())
566 Объявляет — TConstArrayView<T> Out(reinterpret_cast<const T*>(NumHeader + 1), *NumHeader);
567 Вызывает check(Out.Num() > 0)
568 Вызывает check(reinterpret_cast<const uint32*>(Out.end()) <= Bounds.end())
569 Возвращает Out
```

<a id="sym-1509468"></a>

## FFilePackageStoreBackend::GetImportedPackages

Source/Runtime/PakFile/Private/FilePackageStore.cpp, строка 572 · function

```
TConstArrayView<FPackageId> FFilePackageStoreBackend::GetImportedPackages(FEntryHandle Handle)
```

AST · строки 572–580

```
574 Если (Handle.HasPackageIds == 0)
576   Возвращает {}
579 Возвращает MakeEntryDataSlice<FPackageId>(&EntryData[Handle.Offset], EntryData)
```

<a id="sym-1509469"></a>

## FFilePackageStoreBackend::GetShaderHashes

Source/Runtime/PakFile/Private/FilePackageStore.cpp, строка 582 · function

```
TConstArrayView<FShaderHash> FFilePackageStoreBackend::GetShaderHashes(FEntryHandle Handle)
```

AST · строки 582–592

```
584 Если (Handle.HasShaderMaps == 0)
586   Возвращает {}
589 Объявляет — const uint32* Data = &EntryData[Handle.Offset];
590 Объявляет — uint32 NumPackageIdWords = Handle.HasPackageIds ? 1 + GetNumWords<FPackageId>(*Data) : 0;
591 Возвращает MakeEntryDataSlice<FShaderHash>(Data + NumPackageIdWords, EntryData)
```

<a id="sym-1509470"></a>

## FFilePackageStoreBackend::GetSoftReferenceIndices

Source/Runtime/PakFile/Private/FilePackageStore.cpp, строка 594 · function

```
TConstArrayView<uint32> FFilePackageStoreBackend::GetSoftReferenceIndices(FEntryHandle Handle)
```

AST · строки 594–608

```
596 Если (Handle.HasSoftRefs == 0)
598   Возвращает {}
601 Объявляет — const uint32* Data = &EntryData[Handle.Offset];
602 Объявляет — uint32 NumPackageIdAndHashWords = Handle.HasPackageIds ? 1 + GetNumWords<FPackageId>(*Data) : 0;
603 Если (Handle.HasShaderMaps)
605   Обновляет NumPackageIdAndHashWords операцией += с (1 + GetNumWords<FShaderHash>(*(Data + NumPackageIdAndHashWords)))
607 Возвращает MakeEntryDataSlice<uint32>(Data + NumPackageIdAndHashWords, EntryData)
```

<a id="sym-1509471"></a>

## FFilePackageStoreEntryRef::GetImportedPackages

Source/Runtime/PakFile/Private/FilePackageStore.cpp, строка 616 · function

```
FMemoryView FFilePackageStoreEntryRef::GetImportedPackages() const
```

AST · строки 616–619

```
618 Возвращает MakeMemoryView(Entry->ImportedPackages.begin(), Entry->ImportedPackages.end())
```

<a id="sym-1509472"></a>

## FFilePackageStoreEntryRef::GetShaderHashes

Source/Runtime/PakFile/Private/FilePackageStore.cpp, строка 621 · function

```
FMemoryView FFilePackageStoreEntryRef::GetShaderHashes() const
```

AST · строки 621–624

```
623 Возвращает MakeMemoryView(Entry->ShaderMapHashes.begin(), Entry->ShaderMapHashes.end())
```

<a id="sym-1509473"></a>

## FFilePackageStoreEntryRef::GetSoftReferences

Source/Runtime/PakFile/Private/FilePackageStore.cpp, строка 626 · function

```
FMemoryView FFilePackageStoreEntryRef::GetSoftReferences() const
```

AST · строки 626–629

```
628 Возвращает SoftReferences != nullptr ? FMemoryView(SoftReferences->Indices.begin(), SoftReferences->Indices.end()) : FMemoryView()
```

<a id="sym-1509474"></a>

## FFilePackageStoreEntryRef::operator ==

Source/Runtime/PakFile/Private/FilePackageStore.cpp, строка 631 · function

```
bool FFilePackageStoreEntryRef::operator ==(FFilePackageStoreEntryRef O) const
```

AST · строки 631–634

```
633 Возвращает GetImportedPackages().EqualBytes(O.GetImportedPackages()) && GetShaderHashes().EqualBytes(O.GetShaderHashes()) && GetSoftReferences().EqualBytes(O.GetSoftReferences())
```

<a id="sym-1509475"></a>

## GetTypeHash

Source/Runtime/PakFile/Private/FilePackageStore.cpp, строка 636 · function

```
uint32 GetTypeHash(FFilePackageStoreEntryRef Ref)
```

AST · строки 636–659

```
638 Объявляет — uint32 Out = 0;
640 Перебор — for (FPackageId PID : Ref.Entry->ImportedPackages)
642   Записывает в Out значение HashCombineFast(Out, static_cast<uint32>(PID.Value()))
645 Перебор — for (const FShaderHash& ShaderMapHash : Ref.Entry->ShaderMapHashes)
647   Записывает в Out значение HashCombineFast(Out, static_cast<uint32>(ShaderMapHash.Hash))
650 Если (Ref.SoftReferences != nullptr)
652   Перебор — for (uint32 Idx : Ref.SoftReferences->Indices)
654     Записывает в Out значение HashCombineFast(Out, Idx)
658 Возвращает Out
```

<a id="sym-1509476"></a>

## FFilePackageStoreBackend::Update

Source/Runtime/PakFile/Private/FilePackageStore.cpp, строка 662 · function

```
void FFilePackageStoreBackend::Update()
```

AST · строки 662–835

```
664 Вызывает LLM_SCOPE_BYNAME(TEXT("Filesystem/FilePackageStore"))
665 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UpdateFilePackageStore)
667 Объявляет — FScopeLock Lock(&UpdateLock);
668 Если (bNeedsContainerUpdate)
671   Объявляет — uint32 TotalNewPackages = 0;
672   Объявляет — uint32 TotalOldPackages = 0;
673   Перебор — for (const FMountedContainer& MountedContainer : MountedContainers)
675     Обновляет TotalNewPackages операцией += с MountedContainer.ContainerHeader->PackageIds.Num()
676     Обновляет TotalOldPackages операцией += с MountedContainer.NumMountedPackages
680   Объявляет — TArray<TPair<FPackageId, FEntryHandle>> OldPairs = ToArray(PackageEntries);
681   Объявляет — TMap<FFilePackageStoreEntryRef, FEntryHandle> UniqueEntriesPerNewContainer;
682   Объявляет — TMap<uint32, FEntryHandle> UniqueEntriesPerOldContainer;
683   Объявляет — TArray<TPair<FPackageId, FEntryHandle>> Pairs;
684   Вызывает SortByEntryOffset(OldPairs)
685   Вызывает UniqueEntriesPerNewContainer.Reserve(TotalNewPackages / 2)
686   Вызывает UniqueEntriesPerOldContainer.Reserve(TotalOldPackages / 2)
687   Вызывает Pairs.Reserve(TotalNewPackages + TotalOldPackages)
690   Вызывает LocalizedPackages.Empty()
691   Вызывает RedirectsPackageMap.Empty()
692   Ветка препроцессора — #if WITH_EDITOR
693     Вызывает OptionalSegmentStoreEntriesMap.Empty()
695   Объявляет — TArray<uint32> OldEntryData;
696   Вызывает Swap(EntryData, OldEntryData)
697   Вызывает EntryData.Reserve(static_cast<int32>(OldEntryData.Num() + 32 * TotalNewPackages))
700   Объявляет — const uint32 IllegalHandleValue = ~0u;
701   Объявляет — const FEntryHandle IllegalHandle = reinterpret_cast<const FEntryHandle&>(IllegalHandleValue);
702   Объявляет — const FFilePackageStoreEntry EmptyEntry;
704   Объявляет — const TPair<FPackageId, FEntryHandle>* OldIt = OldPairs.GetData();
705   Объявляет — const TPair<FPackageId, FEntryHandle>* OldEnd = OldIt + OldPairs.Num();
706   Перебор — for (FMountedContainer& MountedContainer : MountedContainers)
708     Объявляет — FIoContainerHeader* ContainerHeader = MountedContainer.ContainerHeader;
710     Объявляет — const FMountedDataRange OldMountedEntries = MountedContainer.EntryDataRange;
711     Записывает в MountedContainer.EntryDataRange.Begin значение EntryData.Num()
713     Если (MountedContainer.NumMountedPackages > 0)
715       Вызывает UniqueEntriesPerOldContainer.Reset()
718       Цикл — for (; OldIt != OldEnd && OldIt->Value.Offset < OldMountedEntries.Begin; ++OldIt)
718         Операция — ;
721       Цикл — for (; OldIt != OldEnd && OldIt->Value.Offset < OldMountedEntries.End; ++OldIt)
723         Вызывает check(OldIt->Value.Offset >= OldMountedEntries.Begin)
725         Объявляет — FEntryHandle& NewHandle = UniqueEntriesPerOldContainer.FindOrAdd(OldIt->Value.Offset, IllegalHandle);
726         Если (NewHandle == IllegalHandle)
728           Записывает в NewHandle значение AddOldEntryData(OldIt->Value, OldEntryData)
731         Вызывает Pairs.Add({OldIt->Key, NewHandle})
734     Иначе
734       Если (int32 NumNewPackages = ContainerHeader->PackageIds.Num())
736         Вызывает check(UniqueEntriesPerNewContainer.IsEmpty())
740         Вызывает UniqueEntriesPerNewContainer.Add({&EmptyEntry}, AddNewEntryData(EmptyEntry, nullptr))
742         Объявляет — TConstArrayView<FFilePackageStoreEntrySoftReferences> AllSoftReferences;
743         Если (ContainerHeader->SoftPackageReferences.bContainsSoftPackageReferences)
745           Записывает в AllSoftReferences значение MakeArrayView<const FFilePackageStoreEntrySoftReferences>( reinterpret_cast<const FFilePackageStoreEntrySoftReferences*>(ContainerHeader->SoftPackageReferences.PackageIndices.GetData()), ContainerHeader->PackageIds.Num())
750         Объявляет — TConstArrayView<FFilePackageStoreEntry> PackageStoreEntries = MakeArrayView(reinterpret_cast<const FFilePackageStoreEntry*>(ContainerHeader->StoreEntries.GetData()), NumNewPackages);
751         Перебор — for (int32 Idx = 0; const FFilePackageStoreEntry& StoreEntry : PackageStoreEntries)
753           Объявляет — const FFilePackageStoreEntrySoftReferences* SoftReferences = AllSoftReferences.IsEmpty() ? nullptr : &AllSoftReferences[Idx];
754           Объявляет — FEntryHandle& Handle = UniqueEntriesPerNewContainer.FindOrAdd({&StoreEntry, SoftReferences}, IllegalHandle);
755           Если (Handle == IllegalHandle)
757             Записывает в Handle значение AddNewEntryData(StoreEntry, SoftReferences)
760           Объявляет — const FPackageId& PackageId = ContainerHeader->PackageIds[Idx++];
761           Вызывает Pairs.Add({PackageId, Handle})
765         Вызывает UniqueEntriesPerNewContainer.Reset()
767         Записывает в MountedContainer.NumMountedPackages значение NumNewPackages
768         Вызывает ContainerHeader->PackageIds.Empty()
769         Вызывает ContainerHeader->SoftPackageReferences.PackageIndices.Empty()
773     Записывает в MountedContainer.EntryDataRange.End значение EntryData.Num()
774     Вызывает check(MountedContainer.EntryDataRange.End > MountedContainer.EntryDataRange.Begin || MountedContainer.NumMountedPackages == 0)
776     Ветка препроцессора — #if WITH_EDITOR
777       Объявляет — TArrayView<const FFilePackageStoreEntry> ContainerOptionalSegmentStoreEntries(reinterpret_cast<const FFilePackageStoreEntry*>(ContainerHeader->OptionalSegmentStoreEntries.GetData()), ContainerHeader->OptionalSegmentPackageIds.Num());
778       Объявляет — int32 Index = 0;
779       Перебор — for (const FFilePackageStoreEntry& OptionalSegmentStoreEntry : ContainerOptionalSegmentStoreEntries)
781         Объявляет — const FPackageId& PackageId = ContainerHeader->OptionalSegmentPackageIds[Index];
782         Вызывает check(PackageId.IsValid())
783         Вызывает OptionalSegmentStoreEntriesMap.FindOrAdd(PackageId, &OptionalSegmentStoreEntry)
784         Операция — ++Index
788     Перебор — for (const FIoContainerHeaderLocalizedPackage& LocalizedPackage : ContainerHeader->LocalizedPackages)
790       Объявляет — FName& LocalizedPackageSourceName = LocalizedPackages.FindOrAdd(LocalizedPackage.SourcePackageId);
791       Если (LocalizedPackageSourceName.IsNone())
793         Объявляет — FDisplayNameEntryId NameEntry = ContainerHeader->RedirectsNameMap[LocalizedPackage.SourcePackageName.GetIndex()];
794         Записывает в LocalizedPackageSourceName значение NameEntry.ToName(LocalizedPackage.SourcePackageName.GetNumber())
798     Перебор — for (const FIoContainerHeaderPackageRedirect& Redirect : ContainerHeader->PackageRedirects)
800       Объявляет — TTuple<FName, FPackageId>& RedirectEntry = RedirectsPackageMap.FindOrAdd(Redirect.SourcePackageId);
801       Объявляет — FName& SourcePackageName = RedirectEntry.Key;
802       Если (SourcePackageName.IsNone())
804         Объявляет — FDisplayNameEntryId NameEntry = ContainerHeader->RedirectsNameMap[Redirect.SourcePackageName.GetIndex()];
805         Записывает в SourcePackageName значение NameEntry.ToName(Redirect.SourcePackageName.GetNumber())
806         Записывает в RedirectEntry.Value значение Redirect.TargetPackageId
812   Вызывает UniqueEntriesPerNewContainer.Empty()
813   Вызывает PackageEntries.Empty()
814   Вызывает OldEntryData.Empty()
815   Перебор — for (FMountedContainer& MountedContainer : MountedContainers)
817     Вызывает MountedContainer.ContainerHeader->StoreEntries.Empty()
818     Вызывает check(MountedContainer.ContainerHeader->PackageIds.GetAllocatedSize() == 0)
822   Вызывает EntryData.Shrink()
823   Вызывает LocalizedPackages.Shrink()
824   Вызывает RedirectsPackageMap.Shrink()
825   Ветка препроцессора — #if WITH_EDITOR
826     Вызывает OptionalSegmentStoreEntriesMap.Shrink()
828   Записывает в PackageEntries значение FPackageIdMap(MoveTemp(Pairs))
830   Записывает в bNeedsContainerUpdate значение false
832   Вызывает UE_LOGF(LogFilePackageStore, Log, "Updated: NewPackages=%u, OldPackages=%u, TotalPackages=%u", TotalNewPackages, TotalOldPackages, PackageEntries.GetCapacity())
```

<a id="sym-1509477"></a>

## FPackageId::FromValue

Source/Runtime/PakFile/Private/FilePackageStore.cpp, строка 863 · prototype

```
CHECK (==Fuse (Split (FPackageId::FromValue (Value),SlotBits),SlotBits)) FPackageId::FromValue(Value)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 63](symbols-1510.md#sym-1509431)

<a id="sym-1509478"></a>

## FPackageId::FromValue

Source/Runtime/PakFile/Private/FilePackageStore.cpp, строка 864 · prototype

```
CHECK (==Fuse (Split (FPackageId::FromValue (~Value),SlotBits),SlotBits)) FPackageId::FromValue(~Value)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 63](symbols-1510.md#sym-1509431)

<a id="sym-1509479"></a>

## __anon4df23ef70602

Source/Runtime/PakFile/Private/FilePackageStore.cpp, строка 870 · function

```
__anon4df23ef70602(uint32 Offset)
```

Лямбда AST · строки 870–876

```
869 Захват лямбды — []
871 Объявляет — FEntryHandle Out;
872 Записывает в Out.Offset значение Offset
873 Записывает в Out.HasPackageIds значение Offset & 1
874 Записывает в Out.HasShaderMaps значение Offset/2 & 1
875 Возвращает Out
```

<a id="sym-1509480"></a>

## SortByEntryOffset

Source/Runtime/PakFile/Private/FilePackageStore.cpp, строка 898 · prototype

```
SortByEntryOffset(OffsetSorted)
```

Реализация для этой записи пока не установлена.

<a id="sym-1509481"></a>

## SortBySlotIndex

Source/Runtime/PakFile/Private/FilePackageStore.cpp, строка 905 · prototype

```
SortBySlotIndex(SlotSorted)
```

Реализация для этой записи пока не установлена.

<a id="sym-1509482"></a>

## __anon4df23ef70702

Source/Runtime/PakFile/Private/FilePackageStore.cpp, строка 914 · function

```
__anon4df23ef70702(TConstArrayView<TPair<FPackageId, FEntryHandle>> Pairs)
```

Лямбда AST · строки 914–922

```
913 Захват лямбды — []
915 Объявляет — TMap<FPackageId, FEntryHandle> Out;
916 Вызывает Out.Reserve(Pairs.Num())
917 Перебор — for (TPair<FPackageId, FEntryHandle> Pair : Pairs)
919   Вызывает Out.Add(Pair)
921 Возвращает Out
```

<a id="sym-1509483"></a>

## PidMap

Source/Runtime/PakFile/Private/FilePackageStore.cpp, строка 950 · prototype

```
FPackageIdMap PidMap(MoveTemp (Pairs))
```

Реализация для этой записи пока не установлена.

<a id="sym-1509484"></a>

## UE::FilePackageStorePrivate::FMountedDataRange::Contains

Source/Runtime/PakFile/Private/FilePackageStore.h, строка 19 · function

```
bool UE::FilePackageStorePrivate::FMountedDataRange::Contains(uint32 Offset) const
```

AST · строки 19–19

```
19 Возвращает Offset >= Begin && Offset <= End
```

<a id="sym-1509485"></a>

## UE::FilePackageStorePrivate::FEntryHandle::FEntryHandle

Source/Runtime/PakFile/Private/FilePackageStore.h, строка 43 · function

```
UE::FilePackageStorePrivate::FEntryHandle::FEntryHandle()
```

Передаёт управление FMemory::Memzero с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 43–46

```
45 Вызывает FMemory::Memzero(*this)
```

<a id="sym-1509486"></a>

## UE::FilePackageStorePrivate::FPackageIdMap::FPackageIdMap

Source/Runtime/PakFile/Private/FilePackageStore.h, строка 53 · prototype

```
UE::FilePackageStorePrivate::FPackageIdMap::FPackageIdMap()
```

Явное объявление · строки 53–53

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1509487"></a>

## UE::FilePackageStorePrivate::FPackageIdMap::FPackageIdMap

Source/Runtime/PakFile/Private/FilePackageStore.h, строка 54 · prototype

```
UE::FilePackageStorePrivate::FPackageIdMap::FPackageIdMap(TArray<TPair<FPackageId,FEntryHandle>> && Pairs)
```

[Разбор связанной реализации](symbols-1510.md#sym-1509438)

<a id="sym-1509488"></a>

## UE::FilePackageStorePrivate::FPackageIdMap::FPackageIdMap

Source/Runtime/PakFile/Private/FilePackageStore.h, строка 55 · function

```
UE::FilePackageStorePrivate::FPackageIdMap::FPackageIdMap(FPackageIdMap && O)
```

AST · строки 55–55

```
55 Записывает в *this значение MoveTemp(O)
```

<a id="sym-1509489"></a>

## UE::FilePackageStorePrivate::FPackageIdMap::operator =

Source/Runtime/PakFile/Private/FilePackageStore.h, строка 56 · prototype

```
FPackageIdMap & UE::FilePackageStorePrivate::FPackageIdMap::operator =(FPackageIdMap && O)
```

[Разбор связанной реализации](symbols-1510.md#sym-1509439)

<a id="sym-1509490"></a>

## UE::FilePackageStorePrivate::FPackageIdMap::~FPackageIdMap

Source/Runtime/PakFile/Private/FilePackageStore.h, строка 57 · function

```
UE::FilePackageStorePrivate::FPackageIdMap::~FPackageIdMap()
```

Передаёт управление Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 57–57

```
57 Вызывает Empty()
```

<a id="sym-1509491"></a>

## UE::FilePackageStorePrivate::FPackageIdMap::Empty

Source/Runtime/PakFile/Private/FilePackageStore.h, строка 59 · prototype

```
void UE::FilePackageStorePrivate::FPackageIdMap::Empty()
```

[Разбор связанной реализации](symbols-1510.md#sym-1509440)

<a id="sym-1509492"></a>

## UE::FilePackageStorePrivate::FPackageIdMap::Find

Source/Runtime/PakFile/Private/FilePackageStore.h, строка 60 · prototype

```
const FEntryHandle * UE::FilePackageStorePrivate::FPackageIdMap::Find(FPackageId Key) const
```

[Разбор связанной реализации](symbols-1510.md#sym-1509441)

<a id="sym-1509493"></a>

## UE::FilePackageStorePrivate::FPackageIdMap::GetCapacity

Source/Runtime/PakFile/Private/FilePackageStore.h, строка 61 · function

```
uint32 UE::FilePackageStorePrivate::FPackageIdMap::GetCapacity() const
```

AST · строки 61–61

```
61 Возвращает MaxValues
```

<a id="sym-1509494"></a>

## UE::FilePackageStorePrivate::FPackageIdMap::GetAllocatedSize

Source/Runtime/PakFile/Private/FilePackageStore.h, строка 62 · prototype

```
uint64 UE::FilePackageStorePrivate::FPackageIdMap::GetAllocatedSize() const
```

[Разбор связанной реализации](symbols-1510.md#sym-1509442)

<a id="sym-1509495"></a>

## UE::FilePackageStorePrivate::FPackageIdMap::NumSlots

Source/Runtime/PakFile/Private/FilePackageStore.h, строка 71 · function

```
uint32 UE::FilePackageStorePrivate::FPackageIdMap::NumSlots() const
```

AST · строки 71–74

```
73 Возвращает SlotBits ? (1u << SlotBits) : 0u
```

<a id="sym-1509496"></a>

## FFilePackageStoreBackend::OnMounted

Source/Runtime/PakFile/Private/FilePackageStore.h, строка 91 · function

```
void FFilePackageStoreBackend::OnMounted(TSharedRef<const FPackageStoreBackendContext>)
```

AST · строки 91–91

```
91 Пустое тело функции.
```

<a id="sym-1509497"></a>

## FFilePackageStoreBackend::BeginRead

Source/Runtime/PakFile/Private/FilePackageStore.h, строка 92 · prototype

```
void FFilePackageStoreBackend::BeginRead()
```

[Разбор связанной реализации](symbols-1510.md#sym-1509454)

<a id="sym-1509498"></a>

## FFilePackageStoreBackend::EndRead

Source/Runtime/PakFile/Private/FilePackageStore.h, строка 93 · prototype

```
void FFilePackageStoreBackend::EndRead()
```

[Разбор связанной реализации](symbols-1510.md#sym-1509455)

<a id="sym-1509499"></a>

## FFilePackageStoreBackend::GetPackageStoreEntry

Source/Runtime/PakFile/Private/FilePackageStore.h, строка 94 · prototype

```
EPackageStoreEntryStatus FFilePackageStoreBackend::GetPackageStoreEntry(FPackageId PackageId,FName PackageName,FPackageStoreEntry & OutPackageStoreEntry)
```

[Разбор связанной реализации](symbols-1510.md#sym-1509456)

<a id="sym-1509500"></a>

## FFilePackageStoreBackend::GetPackageRedirectInfo

Source/Runtime/PakFile/Private/FilePackageStore.h, строка 95 · prototype

```
bool FFilePackageStoreBackend::GetPackageRedirectInfo(FPackageId PackageId,FName & OutSourcePackageName,FPackageId & OutRedirectedToPackageId)
```

[Разбор связанной реализации](symbols-1510.md#sym-1509457)

<a id="sym-1509501"></a>

## FFilePackageStoreBackend::GetSoftReferences

Source/Runtime/PakFile/Private/FilePackageStore.h, строка 96 · prototype

```
TConstArrayView<uint32> FFilePackageStoreBackend::GetSoftReferences(FPackageId PackageId,TConstArrayView<FPackageId> & OutPackageIds)
```

[Разбор связанной реализации](symbols-1510.md#sym-1509458)

<a id="sym-1509502"></a>

## FFilePackageStoreBackend::Mount

Source/Runtime/PakFile/Private/FilePackageStore.h, строка 98 · prototype

```
void FFilePackageStoreBackend::Mount(FIoContainerHeader * ContainerHeader,uint32 Order)
```

[Разбор связанной реализации](symbols-1510.md#sym-1509460)

<a id="sym-1509503"></a>

## FFilePackageStoreBackend::Unmount

Source/Runtime/PakFile/Private/FilePackageStore.h, строка 99 · prototype

```
void FFilePackageStoreBackend::Unmount(const FIoContainerHeader * ContainerHeader)
```

[Разбор связанной реализации](symbols-1510.md#sym-1509462)

<a id="sym-1509504"></a>

## FFilePackageStoreBackend::AddUncookedPackagesFromRoot

Source/Runtime/PakFile/Private/FilePackageStore.h, строка 129 · prototype

```
uint64 FFilePackageStoreBackend::AddUncookedPackagesFromRoot(const FString & RootPath)
```

Реализация для этой записи пока не установлена.

<a id="sym-1509505"></a>

## FFilePackageStoreBackend::RemoveUncookedPackagesFromRoot

Source/Runtime/PakFile/Private/FilePackageStore.h, строка 130 · prototype

```
uint64 FFilePackageStoreBackend::RemoveUncookedPackagesFromRoot(const TSet<FString> & RootPath)
```

Реализация для этой записи пока не установлена.

<a id="sym-1509506"></a>

## FFilePackageStoreBackend::Update

Source/Runtime/PakFile/Private/FilePackageStore.h, строка 133 · prototype

```
void FFilePackageStoreBackend::Update()
```

[Разбор связанной реализации](symbols-1510.md#sym-1509476)

<a id="sym-1509507"></a>

## FFilePackageStoreBackend::AddNewEntryData

Source/Runtime/PakFile/Private/FilePackageStore.h, строка 134 · prototype

```
FEntryHandle FFilePackageStoreBackend::AddNewEntryData(const FFilePackageStoreEntry & Entry,const FFilePackageStoreEntrySoftReferences * SoftReferences)
```

[Разбор связанной реализации](symbols-1510.md#sym-1509464)

<a id="sym-1509508"></a>

## FFilePackageStoreBackend::AddOldEntryData

Source/Runtime/PakFile/Private/FilePackageStore.h, строка 135 · prototype

```
FEntryHandle FFilePackageStoreBackend::AddOldEntryData(FEntryHandle OldHandle,TConstArrayView<uint32> OldEntryData)
```

[Разбор связанной реализации](symbols-1510.md#sym-1509466)

<a id="sym-1509509"></a>

## FFilePackageStoreBackend::GetImportedPackages

Source/Runtime/PakFile/Private/FilePackageStore.h, строка 136 · prototype

```
TConstArrayView<FPackageId> FFilePackageStoreBackend::GetImportedPackages(FEntryHandle Handle)
```

[Разбор связанной реализации](symbols-1510.md#sym-1509468)

<a id="sym-1509510"></a>

## FFilePackageStoreBackend::GetShaderHashes

Source/Runtime/PakFile/Private/FilePackageStore.h, строка 137 · prototype

```
TConstArrayView<FShaderHash> FFilePackageStoreBackend::GetShaderHashes(FEntryHandle Handle)
```

[Разбор связанной реализации](symbols-1510.md#sym-1509469)

<a id="sym-1509511"></a>

## FFilePackageStoreBackend::GetSoftReferenceIndices

Source/Runtime/PakFile/Private/FilePackageStore.h, строка 138 · prototype

```
TConstArrayView<uint32> FFilePackageStoreBackend::GetSoftReferenceIndices(FEntryHandle Handle)
```

[Разбор связанной реализации](symbols-1510.md#sym-1509470)

<a id="sym-1509512"></a>

## TRACE_DECLARE_INT_COUNTER_EXTERN

Source/Runtime/PakFile/Private/GenericPlatformIoDispatcher.cpp, строка 22 · prototype

```
TRACE_DECLARE_INT_COUNTER_EXTERN(IoDispatcherFileBackendSequentialReads)
```

[Одноимённые определения макроса](macros.md#macro-1878)

<a id="sym-1509513"></a>

## TRACE_DECLARE_INT_COUNTER_EXTERN

Source/Runtime/PakFile/Private/GenericPlatformIoDispatcher.cpp, строка 23 · prototype

```
TRACE_DECLARE_INT_COUNTER_EXTERN(IoDispatcherFileBackendForwardSeeks)
```

[Одноимённые определения макроса](macros.md#macro-1878)

<a id="sym-1509514"></a>

## TRACE_DECLARE_INT_COUNTER_EXTERN

Source/Runtime/PakFile/Private/GenericPlatformIoDispatcher.cpp, строка 24 · prototype

```
TRACE_DECLARE_INT_COUNTER_EXTERN(IoDispatcherFileBackendBackwardSeeks)
```

[Одноимённые определения макроса](macros.md#macro-1878)

<a id="sym-1509515"></a>

## TRACE_DECLARE_INT_COUNTER_EXTERN

Source/Runtime/PakFile/Private/GenericPlatformIoDispatcher.cpp, строка 25 · prototype

```
TRACE_DECLARE_INT_COUNTER_EXTERN(IoDispatcherFileBackendSwitchContainerSeeks)
```

[Одноимённые определения макроса](macros.md#macro-1878)

<a id="sym-1509516"></a>

## TRACE_DECLARE_MEMORY_COUNTER_EXTERN

Source/Runtime/PakFile/Private/GenericPlatformIoDispatcher.cpp, строка 26 · prototype

```
TRACE_DECLARE_MEMORY_COUNTER_EXTERN(IoDispatcherFileBackendTotalSeekDistance)
```

[Одноимённые определения макроса](macros.md#macro-1879)

<a id="sym-1509517"></a>

## TRACE_DECLARE_INT_COUNTER_EXTERN

Source/Runtime/PakFile/Private/GenericPlatformIoDispatcher.cpp, строка 27 · prototype

```
TRACE_DECLARE_INT_COUNTER_EXTERN(IoDispatcherFileBackendFileSystemRequests)
```

[Одноимённые определения макроса](macros.md#macro-1878)

<a id="sym-1509518"></a>

## TRACE_DECLARE_MEMORY_COUNTER_EXTERN

Source/Runtime/PakFile/Private/GenericPlatformIoDispatcher.cpp, строка 28 · prototype

```
TRACE_DECLARE_MEMORY_COUNTER_EXTERN(IoDispatcherFileBackendFileSystemTotalBytesRead)
```

[Одноимённые определения макроса](macros.md#macro-1879)

<a id="sym-1509519"></a>

## FGenericFileIoStoreEventQueue::FGenericFileIoStoreEventQueue

Source/Runtime/PakFile/Private/GenericPlatformIoDispatcher.cpp, строка 30 · function

```
FGenericFileIoStoreEventQueue::FGenericFileIoStoreEventQueue()
```

AST · строки 30–33

```
31 Инициализирует — : ServiceEvent(FPlatformProcess::GetSynchEventFromPool())
32 Пустое тело функции.
```

<a id="sym-1509520"></a>

## FGenericFileIoStoreEventQueue::~FGenericFileIoStoreEventQueue

Source/Runtime/PakFile/Private/GenericPlatformIoDispatcher.cpp, строка 35 · function

```
FGenericFileIoStoreEventQueue::~FGenericFileIoStoreEventQueue()
```

Передаёт управление FPlatformProcess::ReturnSynchEventToPool с аргументами ServiceEvent. Сам вызов записан как отдельная инструкция.

AST · строки 35–38

```
37 Вызывает FPlatformProcess::ReturnSynchEventToPool(ServiceEvent)
```

<a id="sym-1509521"></a>

## FGenericFileIoStoreEventQueue::ServiceNotify

Source/Runtime/PakFile/Private/GenericPlatformIoDispatcher.cpp, строка 40 · function

```
void FGenericFileIoStoreEventQueue::ServiceNotify()
```

Передаёт управление ServiceEvent->Trigger без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 40–43

```
42 Вызывает ServiceEvent->Trigger()
```

<a id="sym-1509522"></a>

## FGenericFileIoStoreEventQueue::ServiceWait

Source/Runtime/PakFile/Private/GenericPlatformIoDispatcher.cpp, строка 45 · function

```
void FGenericFileIoStoreEventQueue::ServiceWait()
```

Передаёт управление ServiceEvent->Wait без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 45–48

```
47 Вызывает ServiceEvent->Wait()
```

<a id="sym-1509523"></a>

## FGenericFileIoStoreImpl::FGenericFileIoStoreImpl

Source/Runtime/PakFile/Private/GenericPlatformIoDispatcher.cpp, строка 50 · function

```
FGenericFileIoStoreImpl::FGenericFileIoStoreImpl()
```

AST · строки 50–52

```
51 Пустое тело функции.
```

<a id="sym-1509524"></a>

## FGenericFileIoStoreImpl::~FGenericFileIoStoreImpl

Source/Runtime/PakFile/Private/GenericPlatformIoDispatcher.cpp, строка 54 · function

```
FGenericFileIoStoreImpl::~FGenericFileIoStoreImpl()
```

AST · строки 54–56

```
55 Пустое тело функции.
```

<a id="sym-1509525"></a>

## FGenericFileIoStoreImpl::OpenContainer

Source/Runtime/PakFile/Private/GenericPlatformIoDispatcher.cpp, строка 58 · function

```
bool FGenericFileIoStoreImpl::OpenContainer(const TCHAR * ContainerFilePath,uint64 & ContainerFileHandle,uint64 & ContainerFileSize)
```

AST · строки 58–83

```
60 Объявляет — IPlatformFile* Ipf = nullptr;
61 Если (UE::IsUsingZenPakFileStreaming())
63   Записывает в Ipf значение &FPlatformFileManager::Get().GetPlatformFile()
65 Иначе
67   Записывает в Ipf значение &IPlatformFile::GetPlatformPhysical()
70 Объявляет — const int64 FileSize = Ipf->FileSize(ContainerFilePath);
71 Если (FileSize < 0)
73   Возвращает false
75 Объявляет — IFileHandle* FileHandle = Ipf->OpenReadNoBuffering(ContainerFilePath);
76 Если (!FileHandle)
78   Возвращает false
80 Записывает в ContainerFileHandle значение reinterpret_cast<UPTRINT>(FileHandle)
81 Записывает в ContainerFileSize значение uint64(FileSize)
82 Возвращает true
```

<a id="sym-1509526"></a>

## FGenericFileIoStoreImpl::CloseContainer

Source/Runtime/PakFile/Private/GenericPlatformIoDispatcher.cpp, строка 85 · function

```
void FGenericFileIoStoreImpl::CloseContainer(uint64 ContainerFileHandle)
```

AST · строки 85–90

```
87 Вызывает check(ContainerFileHandle)
88 Объявляет — IFileHandle* FileHandle = reinterpret_cast<IFileHandle*>(ContainerFileHandle);
89 Операция — delete FileHandle
```

<a id="sym-1509527"></a>

## FGenericFileIoStoreImpl::StartRequests

Source/Runtime/PakFile/Private/GenericPlatformIoDispatcher.cpp, строка 92 · function

```
bool FGenericFileIoStoreImpl::StartRequests(FFileIoStoreRequestQueue & RequestQueue)
```

AST · строки 92–177

```
94 Если (GIoDispatcherCullCancelledReadRequests)
96   Объявляет — TArray<FFileIoStoreReadRequest*> Cancelled;
97   Вызывает RequestQueue.PopCancelled(Cancelled)
98   Если (!Cancelled.IsEmpty())
101     Объявляет — FScopeLock _(&CompletedRequestsCritical);
102     Перебор — for (FFileIoStoreReadRequest* Request : Cancelled)
104       Вызывает CompletedRequests.Add(Request)
107     Вызывает WakeUpDispatcherThreadDelegate->Execute()
111 Если (!AcquiredBuffer)
113   Записывает в AcquiredBuffer значение BufferAllocator->AllocBuffer()
114   Если (!AcquiredBuffer)
116     Возвращает false
120 Объявляет — FFileIoStoreReadRequest* NextRequest = RequestQueue.Pop();
121 Если (!NextRequest)
123   Возвращает false
126 Если (NextRequest->bCancelled | NextRequest->bFailed)
129   Объявляет — FScopeLock _(&CompletedRequestsCritical);
130   Вызывает CompletedRequests.Add(NextRequest)
132   Вызывает WakeUpDispatcherThreadDelegate->Execute()
133   Возвращает true
136 Объявляет — uint8* Dest;
137 Вызывает check(!NextRequest->ImmediateScatter.Request)
139 Записывает в NextRequest->Buffer значение AcquiredBuffer
140 Записывает в AcquiredBuffer значение nullptr
141 Записывает в Dest значение NextRequest->Buffer->Memory
143 Если (!BlockCache->Read(NextRequest))
145   Объявляет — IFileHandle* FileHandle = reinterpret_cast<IFileHandle*>(static_cast<UPTRINT>(NextRequest->ContainerFilePartition->FileHandle));
147   Вызывает Stats->OnFilesystemReadStarted(NextRequest)
149   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ReadBlockFromFile)
150   Записывает в NextRequest->bFailed значение true
151   Объявляет — int32 RetryCount = 0;
152   Цикл с условием — while (RetryCount++ < 10)
154     Если (!FileHandle->Seek(NextRequest->Offset))
156       Вызывает UE_LOGF(LogIoDispatcher, Warning, "Failed seeking to offset %lld (Retries: %d)", NextRequest->Offset, (RetryCount - 1))
157       Переходит к следующей итерации — continue;
159     Если (!FileHandle->Read(Dest, NextRequest->Size))
161       Вызывает UE_LOGF(LogIoDispatcher, Warning, "Failed reading %lld bytes at offset %lld (Retries: %d)", NextRequest->Size, NextRequest->Offset, (RetryCount - 1))
162       Переходит к следующей итерации — continue;
164     Записывает в NextRequest->bFailed значение false
165     Вызывает Stats->OnFilesystemReadCompleted(NextRequest)
166     Вызывает BlockCache->Store(NextRequest)
167     Выходит из ближайшего цикла или switch — break;
172 Объявляет — FScopeLock _(&CompletedRequestsCritical);
173 Вызывает CompletedRequests.Add(NextRequest)
175 Вызывает WakeUpDispatcherThreadDelegate->Execute()
176 Возвращает true
```

<a id="sym-1509528"></a>

## FGenericFileIoStoreImpl::GetCompletedRequests

Source/Runtime/PakFile/Private/GenericPlatformIoDispatcher.cpp, строка 179 · function

```
void FGenericFileIoStoreImpl::GetCompletedRequests(FFileIoStoreReadRequestList & OutRequests)
```

AST · строки 179–183

```
181 Объявляет — FScopeLock _(&CompletedRequestsCritical);
182 Вызывает OutRequests.AppendSteal(CompletedRequests)
```

<a id="sym-1509529"></a>

## FGenericFileIoStoreEventQueue::FGenericFileIoStoreEventQueue

Source/Runtime/PakFile/Private/GenericPlatformIoDispatcher.h, строка 17 · prototype

```
FGenericFileIoStoreEventQueue::FGenericFileIoStoreEventQueue()
```

[Разбор связанной реализации](symbols-1510.md#sym-1509519)

<a id="sym-1509530"></a>

## FGenericFileIoStoreEventQueue::~FGenericFileIoStoreEventQueue

Source/Runtime/PakFile/Private/GenericPlatformIoDispatcher.h, строка 18 · prototype

```
FGenericFileIoStoreEventQueue::~FGenericFileIoStoreEventQueue()
```

[Разбор связанной реализации](symbols-1510.md#sym-1509520)

<a id="sym-1509531"></a>

## FGenericFileIoStoreEventQueue::ServiceNotify

Source/Runtime/PakFile/Private/GenericPlatformIoDispatcher.h, строка 19 · prototype

```
void FGenericFileIoStoreEventQueue::ServiceNotify()
```

[Разбор связанной реализации](symbols-1510.md#sym-1509521)

<a id="sym-1509532"></a>

## FGenericFileIoStoreEventQueue::ServiceWait

Source/Runtime/PakFile/Private/GenericPlatformIoDispatcher.h, строка 20 · prototype

```
void FGenericFileIoStoreEventQueue::ServiceWait()
```

[Разбор связанной реализации](symbols-1510.md#sym-1509522)

<a id="sym-1509533"></a>

## FGenericFileIoStoreImpl::FGenericFileIoStoreImpl

Source/Runtime/PakFile/Private/GenericPlatformIoDispatcher.h, строка 29 · prototype

```
FGenericFileIoStoreImpl::FGenericFileIoStoreImpl()
```

[Разбор связанной реализации](symbols-1510.md#sym-1509523)

<a id="sym-1509534"></a>

## FGenericFileIoStoreImpl::~FGenericFileIoStoreImpl

Source/Runtime/PakFile/Private/GenericPlatformIoDispatcher.h, строка 30 · prototype

```
FGenericFileIoStoreImpl::~FGenericFileIoStoreImpl()
```

[Разбор связанной реализации](symbols-1510.md#sym-1509524)

<a id="sym-1509535"></a>

## FGenericFileIoStoreImpl::Initialize

Source/Runtime/PakFile/Private/GenericPlatformIoDispatcher.h, строка 31 · function

```
void FGenericFileIoStoreImpl::Initialize(const FInitializePlatformFileIoStoreParams & Params)
```

AST · строки 31–37

```
33 Записывает в WakeUpDispatcherThreadDelegate значение Params.WakeUpDispatcherThreadDelegate
34 Записывает в BufferAllocator значение Params.BufferAllocator
35 Записывает в BlockCache значение Params.BlockCache
36 Записывает в Stats значение Params.Stats
```

<a id="sym-1509536"></a>

## FGenericFileIoStoreImpl::OpenContainer

Source/Runtime/PakFile/Private/GenericPlatformIoDispatcher.h, строка 38 · prototype

```
bool FGenericFileIoStoreImpl::OpenContainer(const TCHAR * ContainerFilePath,uint64 & ContainerFileHandle,uint64 & ContainerFileSize)
```

[Разбор связанной реализации](symbols-1510.md#sym-1509525)

<a id="sym-1509537"></a>

## FGenericFileIoStoreImpl::CloseContainer

Source/Runtime/PakFile/Private/GenericPlatformIoDispatcher.h, строка 39 · prototype

```
void FGenericFileIoStoreImpl::CloseContainer(uint64 ContainerFileHandle)
```

[Разбор связанной реализации](symbols-1510.md#sym-1509526)

<a id="sym-1509538"></a>

## FGenericFileIoStoreImpl::CreateCustomRequests

Source/Runtime/PakFile/Private/GenericPlatformIoDispatcher.h, строка 40 · function

```
bool FGenericFileIoStoreImpl::CreateCustomRequests(FFileIoStoreResolvedRequest & ResolvedRequest,FFileIoStoreReadRequestList & OutRequests)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 40–43

```
42 Возвращает false
```

<a id="sym-1509539"></a>

## FGenericFileIoStoreImpl::StartRequests

Source/Runtime/PakFile/Private/GenericPlatformIoDispatcher.h, строка 44 · prototype

```
bool FGenericFileIoStoreImpl::StartRequests(FFileIoStoreRequestQueue & RequestQueue)
```

[Разбор связанной реализации](symbols-1510.md#sym-1509527)

<a id="sym-1509540"></a>

## FGenericFileIoStoreImpl::GetCompletedRequests

Source/Runtime/PakFile/Private/GenericPlatformIoDispatcher.h, строка 45 · prototype

```
void FGenericFileIoStoreImpl::GetCompletedRequests(FFileIoStoreReadRequestList & OutRequests)
```

[Разбор связанной реализации](symbols-1510.md#sym-1509528)

<a id="sym-1509541"></a>

## FGenericFileIoStoreImpl::ServiceNotify

Source/Runtime/PakFile/Private/GenericPlatformIoDispatcher.h, строка 47 · function

```
void FGenericFileIoStoreImpl::ServiceNotify()
```

Передаёт управление EventQueue.ServiceNotify без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 47–50

```
49 Вызывает EventQueue.ServiceNotify()
```

<a id="sym-1509542"></a>

## FGenericFileIoStoreImpl::ServiceWait

Source/Runtime/PakFile/Private/GenericPlatformIoDispatcher.h, строка 51 · function

```
void FGenericFileIoStoreImpl::ServiceWait()
```

Передаёт управление EventQueue.ServiceWait без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 51–54

```
53 Вызывает EventQueue.ServiceWait()
```

<a id="sym-1509543"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 58 · prototype

```
DEFINE_LOG_CATEGORY(LogPakFile)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1509544"></a>

## DEFINE_STAT

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 60 · prototype

```
DEFINE_STAT(STAT_PakFile_Read)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1509545"></a>

## DEFINE_STAT

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 61 · prototype

```
DEFINE_STAT(STAT_PakFile_NumOpenHandles)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1509546"></a>

## CSV_DEFINE_CATEGORY

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 64 · prototype

```
CSV_DEFINE_CATEGORY(FileIOVerbose,false)
```

[Одноимённые определения макроса](macros.md#macro-200)

<a id="sym-1509547"></a>

## ShouldCheckPak

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 93 · function

```
bool ShouldCheckPak()
```

AST · строки 93–97

```
95 Объявляет — static bool bShouldCheckPak = FParse::Param(FCommandLine::Get(), TEXT("checkpak"));
96 Возвращает bShouldCheckPak
```

<a id="sym-1509548"></a>

## CheckIoStoreContainerBlockSignatures

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 99 · function

```
bool CheckIoStoreContainerBlockSignatures(const TCHAR * InContainerPath)
```

AST · строки 99–181

```
101 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(CheckIoStoreContainerBlockSignatures)
102 Вызывает UE_LOGF(LogPakFile, Display, "Checking container file \"%ls\"...", InContainerPath)
103 Объявляет — double StartTime = FPlatformTime::Seconds();
105 Объявляет — FIoStoreTocResourceView TocResource;
106 Объявляет — FIoStoreTocResourceStorage TocResourceStorage;
107 Объявляет — FIoStatus Status = FIoStoreTocResourceView::Read(InContainerPath, EIoStoreTocReadOptions::Default, TocResource, TocResourceStorage);
108 Если (!Status.IsOk())
110   Вызывает UE_LOGF(LogPakFile, Error, "Failed reading toc file \"%ls\".", InContainerPath)
111   Возвращает false
114 Если (TocResource.ChunkBlockSignatures.Num() != TocResource.CompressionBlocks.Num())
116   Вызывает UE_LOGF(LogPakFile, Error, "Toc file \"%ls\" doesn't contain any chunk block signatures.", InContainerPath)
117   Возвращает false
120 Объявляет — TUniquePtr<FArchive> ContainerFileReader;
121 Объявляет — int32 LastPartitionIndex = -1;
122 Объявляет — IPlatformFile& Ipf = FPlatformFileManager::Get().GetPlatformFile();
123 Объявляет — TArray<uint8> BlockBuffer;
124 Вызывает BlockBuffer.SetNum(static_cast<int32>(TocResource.Header.CompressionBlockSize))
125 Объявляет — const int32 BlockCount = TocResource.CompressionBlocks.Num();
126 Объявляет — int32 ErrorCount = 0;
127 Объявляет — FString ContainerBasePath = FPaths::ChangeExtension(InContainerPath, TEXT(""));
128 Объявляет — TStringBuilder<256> UcasFilePath;
129 Цикл — for (int32 BlockIndex = 0; BlockIndex < BlockCount; ++BlockIndex)
131   Объявляет — const FIoStoreTocCompressedBlockEntry& CompressionBlockEntry = TocResource.CompressionBlocks[BlockIndex];
132   Объявляет — uint64 BlockRawSize = Align(CompressionBlockEntry.GetCompressedSize(), FAES::AESBlockSize);
133   Вызывает check(BlockRawSize <= TocResource.Header.CompressionBlockSize)
134   Объявляет — const int32 PartitionIndex = int32(CompressionBlockEntry.GetOffset() / TocResource.Header.PartitionSize);
135   Объявляет — const uint64 PartitionRawOffset = CompressionBlockEntry.GetOffset() % TocResource.Header.PartitionSize;
136   Если (PartitionIndex != LastPartitionIndex)
138     Вызывает UcasFilePath.Reset()
139     Вызывает UcasFilePath.Append(ContainerBasePath)
140     Если (PartitionIndex > 0)
142       Вызывает UcasFilePath.Append(FString::Printf(TEXT("_s%d"), PartitionIndex))
144     Вызывает UcasFilePath.Append(TEXT(".ucas"))
145     Объявляет — IFileHandle* ContainerFileHandle = Ipf.OpenRead(*UcasFilePath, /* allowwrite */ false);
146     Если (!ContainerFileHandle)
148       Вызывает UE_LOGF(LogPakFile, Error, "Failed opening container file \"%ls\".", *UcasFilePath)
149       Возвращает false
151     Вызывает ContainerFileReader.Reset(new FArchiveFileReaderGeneric(ContainerFileHandle, *UcasFilePath, ContainerFileHandle->Size(), 256 << 10))
152     Записывает в LastPartitionIndex значение PartitionIndex
154   Вызывает ContainerFileReader->Seek(PartitionRawOffset)
155   Вызывает ContainerFileReader->Precache(PartitionRawOffset, 0)
156   Вызывает ContainerFileReader->Serialize(BlockBuffer.GetData(), BlockRawSize)
157   Объявляет — FSHAHash BlockHash;
158   Вызывает FSHA1::HashBuffer(BlockBuffer.GetData(), BlockRawSize, BlockHash.Hash)
159   Если (TocResource.ChunkBlockSignatures[BlockIndex] != BlockHash)
161     Вызывает UE_LOGF(LogPakFile, Warning, "Hash mismatch for block [%i/%i]! Expected %ls, Received %ls", BlockIndex, BlockCount, *TocResource.ChunkBlockSignatures[BlockIndex].ToString(), *BlockHash.ToString())
163     Объявляет — FPakChunkSignatureCheckFailedData Data(*UcasFilePath, TPakChunkHash(), TPakChunkHash(), BlockIndex);
164     Ветка препроцессора — #if PAKHASH_USE_CRC
165       Записывает в Data.ExpectedHash значение GetTypeHash(TocResource.ChunkBlockSignatures[BlockIndex])
166       Записывает в Data.ReceivedHash значение GetTypeHash(BlockHash)
167       Ветка препроцессора — #else
168         Записывает в Data.ExpectedHash значение TocResource.ChunkBlockSignatures[BlockIndex]
169         Записывает в Data.ReceivedHash значение BlockHash
171     Вызывает FPakPlatformFile::BroadcastPakChunkSignatureCheckFailure(Data)
172     Операция — ++ErrorCount
176 Объявляет — double EndTime = FPlatformTime::Seconds();
177 Объявляет — double ElapsedTime = EndTime - StartTime;
178 Вызывает UE_LOGF(LogPakFile, Display, "Container file \"%ls\" checked in %.2fs", InContainerPath, ElapsedTime)
180 Возвращает ErrorCount == 0
```

<a id="sym-1509549"></a>

## GetPakchunkIndexFromPakFile

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 183 · function

```
int32 GetPakchunkIndexFromPakFile(const FString & InFilename)
```

Возвращает результат FGenericPlatformMisc::GetPakchunkIndexFromPakFile с аргументами InFilename. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 183–186

```
185 Возвращает FGenericPlatformMisc::GetPakchunkIndexFromPakFile(InFilename)
```

<a id="sym-1509550"></a>

## TestRegisterEncryptionKey

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 189 · function

```
void TestRegisterEncryptionKey(const TArray<FString> & Args)
```

AST · строки 189–207

```
191 Если (Args.Num() == 2)
193   Объявляет — FGuid EncryptionKeyGuid;
194   Объявляет — FAES::FAESKey EncryptionKey;
195   Если (FGuid::Parse(Args[0], EncryptionKeyGuid))
197     Объявляет — TArray<uint8> KeyBytes;
198     Если (FBase64::Decode(Args[1], KeyBytes))
200       Вызывает check(KeyBytes.Num() == sizeof(FAES::FAESKey))
201       Вызывает FMemory::Memcpy(EncryptionKey.Key, &KeyBytes[0], sizeof(EncryptionKey.Key))
203       Вызывает FCoreDelegates::GetRegisterEncryptionKeyMulticastDelegate().Broadcast(EncryptionKeyGuid, EncryptionKey)
```

<a id="sym-1509551"></a>

## ComputePakChunkHash

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 238 · function

```
TPakChunkHash ComputePakChunkHash(const void * InData,int64 InDataSizeInBytes)
```

AST · строки 238–247

```
240 Ветка препроцессора — #if PAKHASH_USE_CRC
241   Возвращает FCrc::MemCrc32(InData, IntCastChecked<int32>(InDataSizeInBytes))
242   Ветка препроцессора — #else
243     Объявляет — FSHAHash Hash;
244     Вызывает FSHA1::HashBuffer(InData, InDataSizeInBytes, Hash.Hash)
245     Возвращает Hash
```

<a id="sym-1509552"></a>

## UE::PakFile::Private::MountFailsOnMissingUToc

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 252 · function

```
bool UE::PakFile::Private::MountFailsOnMissingUToc()
```

AST · строки 252–263

```
254 Ветка препроцессора — #if !UE_BUILD_SHIPPING
255   Объявляет — static bool bAllowMissingUToc = FParse::Param(FCommandLine::Get(), TEXT("pak.AllowMissingUToc"));
256   Если (bAllowMissingUToc || GPak_AllowMissingUToc)
258     Возвращает false
262 Возвращает FPakPlatformFile::bMountFailOnMissingUtoc
```

<a id="sym-1509553"></a>

## UE::PakFile::Private::FPreventDuplicatesVisitorBase::FPreventDuplicatesVisitorBase

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 273 · function

```
UE::PakFile::Private::FPreventDuplicatesVisitorBase::FPreventDuplicatesVisitorBase(TSet<FString> & InVisitedFiles)
```

AST · строки 273–276

```
274 Инициализирует — : VisitedFiles(InVisitedFiles)
275 Пустое тело функции.
```

<a id="sym-1509554"></a>

## UE::PakFile::Private::FPreventDuplicatesVisitorBase::CheckDuplicate

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 278 · function

```
bool UE::PakFile::Private::FPreventDuplicatesVisitorBase::CheckDuplicate(const TCHAR * FilenameOrDirectory)
```

AST · строки 278–289

```
280 Вызывает NormalizedFilename.Reset()
281 Вызывает NormalizedFilename.AppendChars(FilenameOrDirectory, TCString<TCHAR>::Strlen(FilenameOrDirectory))
282 Вызывает FPaths::MakeStandardFilename(NormalizedFilename)
283 Если (VisitedFiles.Contains(NormalizedFilename))
285   Возвращает true
287 Вызывает VisitedFiles.Add(NormalizedFilename)
288 Возвращает false
```

<a id="sym-1509555"></a>

## UE::PakFile::Private::FPreventDuplicatesVisitor::FPreventDuplicatesVisitor

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 299 · function

```
UE::PakFile::Private::FPreventDuplicatesVisitor::FPreventDuplicatesVisitor(FDirectoryVisitor & InVisitor,TSet<FString> & InVisitedFiles)
```

AST · строки 299–302

```
300 Инициализирует — : FPreventDuplicatesVisitorBase(InVisitedFiles) , Visitor(InVisitor)
302 Пустое тело функции.
```

<a id="sym-1509556"></a>

## UE::PakFile::Private::FPreventDuplicatesVisitor::Visit

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 303 · function

```
bool UE::PakFile::Private::FPreventDuplicatesVisitor::Visit(const TCHAR * FilenameOrDirectory,bool bIsDirectory)
```

AST · строки 303–311

```
305 Если (CheckDuplicate(FilenameOrDirectory))
308   Возвращает true
310 Возвращает Visitor.CallShouldVisitAndVisit(*NormalizedFilename, bIsDirectory)
```

<a id="sym-1509557"></a>

## UE::PakFile::Private::FPakFileDirectoryVisitorBase::FPakFileDirectoryVisitorBase

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 321 · function

```
UE::PakFile::Private::FPakFileDirectoryVisitorBase::FPakFileDirectoryVisitorBase()
```

AST · строки 321–323

```
322 Пустое тело функции.
```

<a id="sym-1509558"></a>

## UE::PakFile::Private::FPakFileDirectoryVisitorBase::~FPakFileDirectoryVisitorBase

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 324 · function

```
UE::PakFile::Private::FPakFileDirectoryVisitorBase::~FPakFileDirectoryVisitorBase()
```

AST · строки 324–324

```
324 Пустое тело функции.
```

<a id="sym-1509559"></a>

## UE::PakFile::Private::FPakFileDirectoryVisitorBase::ShouldVisitLeafPathname

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 326 · prototype

```
bool UE::PakFile::Private::FPakFileDirectoryVisitorBase::ShouldVisitLeafPathname(FStringView LeafNormalizedPathname)
```

Явное объявление · строки 326–326

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1509560"></a>

## UE::PakFile::Private::FPakFileDirectoryVisitorBase::Visit

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 327 · prototype

```
bool UE::PakFile::Private::FPakFileDirectoryVisitorBase::Visit(const FString & Filename,const FString & NormalizedFilename,bool bIsDir,FPakFile & PakFile)
```

Явное объявление · строки 327–327

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1509561"></a>

## UE::PakFile::Private::FPakFileDirectoryVisitor::FPakFileDirectoryVisitor

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 337 · function

```
UE::PakFile::Private::FPakFileDirectoryVisitor::FPakFileDirectoryVisitor(IPlatformFile::FDirectoryVisitor & InInner)
```

AST · строки 337–340

```
338 Инициализирует — : Inner(InInner)
339 Пустое тело функции.
```

<a id="sym-1509562"></a>

## UE::PakFile::Private::FPakFileDirectoryVisitor::ShouldVisitLeafPathname

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 341 · function

```
bool UE::PakFile::Private::FPakFileDirectoryVisitor::ShouldVisitLeafPathname(FStringView LeafNormalizedPathname)
```

Возвращает результат Inner.ShouldVisitLeafPathname с аргументами LeafNormalizedPathname. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 341–344

```
343 Возвращает Inner.ShouldVisitLeafPathname(LeafNormalizedPathname)
```

<a id="sym-1509563"></a>

## UE::PakFile::Private::FPakFileDirectoryVisitor::Visit

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 345 · function

```
bool UE::PakFile::Private::FPakFileDirectoryVisitor::Visit(const FString & Filename,const FString & NormalizedFilename,bool bIsDir,FPakFile & PakFile)
```

AST · строки 345–350

```
348 Записывает в bKeepIterating значение bKeepIterating && Inner.Visit(*NormalizedFilename, bIsDir)
349 Возвращает bKeepIterating
```

<a id="sym-1509564"></a>

## UE::PakFile::Private::FPreventDuplicatesStatVisitor::FPreventDuplicatesStatVisitor

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 367 · function

```
UE::PakFile::Private::FPreventDuplicatesStatVisitor::FPreventDuplicatesStatVisitor(FDirectoryStatVisitor & InVisitor,TSet<FString> & InVisitedFiles)
```

AST · строки 367–370

```
368 Инициализирует — : FPreventDuplicatesVisitorBase(InVisitedFiles) , Visitor(InVisitor)
370 Пустое тело функции.
```

<a id="sym-1509565"></a>

## UE::PakFile::Private::FPreventDuplicatesStatVisitor::Visit

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 371 · function

```
bool UE::PakFile::Private::FPreventDuplicatesStatVisitor::Visit(const TCHAR * FilenameOrDirectory,const FFileStatData & StatData)
```

AST · строки 371–379

```
373 Если (CheckDuplicate(FilenameOrDirectory))
376   Возвращает true
378 Возвращает Visitor.CallShouldVisitAndVisit(*NormalizedFilename, StatData)
```

<a id="sym-1509566"></a>

## UE::PakFile::Private::FPakFileDirectoryStatVisitor::FPakFileDirectoryStatVisitor

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 386 · function

```
UE::PakFile::Private::FPakFileDirectoryStatVisitor::FPakFileDirectoryStatVisitor(FPakPlatformFile & InPlatformFile,IPlatformFile::FDirectoryStatVisitor & InInner)
```

AST · строки 386–390

```
387 Инициализирует — : PlatformFile(InPlatformFile) , Inner(InInner)
389 Пустое тело функции.
```

<a id="sym-1509567"></a>

## UE::PakFile::Private::FPakFileDirectoryStatVisitor::ShouldVisitLeafPathname

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 391 · function

```
bool UE::PakFile::Private::FPakFileDirectoryStatVisitor::ShouldVisitLeafPathname(FStringView LeafNormalizedPathname)
```

Возвращает результат Inner.ShouldVisitLeafPathname с аргументами LeafNormalizedPathname. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 391–394

```
393 Возвращает Inner.ShouldVisitLeafPathname(LeafNormalizedPathname)
```

<a id="sym-1509568"></a>

## UE::PakFile::Private::FPakFileDirectoryStatVisitor::Visit

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 395 · function

```
bool UE::PakFile::Private::FPakFileDirectoryStatVisitor::Visit(const FString & Filename,const FString & NormalizedFilename,bool bIsDir,FPakFile & PakFile)
```

AST · строки 395–419

```
398 Объявляет — int64 FileSize = -1;
399 Если (!bIsDir)
401   Объявляет — FPakEntry FileEntry;
402   Если (PlatformFile.FindFileInPakFiles(*Filename, nullptr, &FileEntry))
404     Записывает в FileSize значение (FileEntry.CompressionMethodIndex != 0) ? FileEntry.UncompressedSize : FileEntry.Size
408 Объявляет — const FFileStatData StatData( PakFile.GetTimestamp(), PakFile.GetTimestamp(), PakFile.GetTimestamp(), FileSize, bIsDir, true // IsReadOnly );
417 Записывает в bKeepIterating значение bKeepIterating && Inner.Visit(*NormalizedFilename, StatData)
418 Возвращает bKeepIterating
```

<a id="sym-1509569"></a>

## DecryptData

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 445 · function

```
void DecryptData(uint8 * InData,uint64 InDataSize,FGuid InEncryptionKeyGuid)
```

AST · строки 445–460

```
447 Объявляет — uint32 DataSize = IntCastChecked<uint32>(InDataSize);
448 Если (FPakPlatformFile::GetPakCustomEncryptionDelegate().IsBound())
450   Вызывает FPakPlatformFile::GetPakCustomEncryptionDelegate().Execute(InData, DataSize, InEncryptionKeyGuid)
452 Иначе
454   Вызывает SCOPE_SECONDS_ACCUMULATOR(STAT_PakCache_DecryptTime)
455   Объявляет — FAES::FAESKey Key;
456   Вызывает FPakPlatformFile::GetPakEncryptionKey(Key, InEncryptionKeyGuid)
457   Вызывает check(Key.IsValid())
458   Вызывает FAES::DecryptData(InData, DataSize, Key)
```

<a id="sym-1509570"></a>

## GetPakCacheForcePakProcessedReads

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 475 · function

```
bool GetPakCacheForcePakProcessedReads()
```

AST · строки 475–479

```
477 Объявляет — static bool bInitialValue = (GPakCache_ForcePakProcessedReads = FParse::Param(FCommandLine::Get(), TEXT("ForcePakProcessReads")));
478 Возвращает GPakCache_ForcePakProcessedReads
```

<a id="sym-1509571"></a>

## FPakSizeRequest::FPakSizeRequest

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 487 · function

```
FPakSizeRequest::FPakSizeRequest(FAsyncFileCallBack * CompleteCallback,int64 InFileSize)
```

AST · строки 487–492

```
488 Инициализирует — : IAsyncReadRequest(CompleteCallback, true, nullptr)
490 Записывает в Size значение InFileSize
491 Вызывает SetComplete()
```

<a id="sym-1509572"></a>

## FPakSizeRequest::WaitCompletionImpl

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 494 · function

```
void FPakSizeRequest::WaitCompletionImpl(float TimeLimitSeconds)
```

AST · строки 494–499

```
498 Цикл с условием — while (!*(volatile bool*)&bCompleteAndCallbackCalled)
498   Операция — ;
```

<a id="sym-1509573"></a>

## FPakSizeRequest::CancelImpl

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 501 · function

```
void FPakSizeRequest::CancelImpl()
```

AST · строки 501–503

```
502 Пустое тело функции.
```

<a id="sym-1509574"></a>

## FPakSizeRequest::ReleaseMemoryOwnershipImpl

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 505 · function

```
void FPakSizeRequest::ReleaseMemoryOwnershipImpl()
```

AST · строки 505–507

```
506 Пустое тело функции.
```

<a id="sym-1509575"></a>

## IPakRequestor::IPakRequestor

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 610 · function

```
IPakRequestor::IPakRequestor()
```

AST · строки 610–615

```
611 Инициализирует — : OffsetAndPakIndex(MAX_uint64) // invalid value , UniqueID(0) , InRequestIndex(IntervalTreeInvalidIndex)
614 Пустое тело функции.
```

<a id="sym-1509576"></a>

## IPakRequestor::~IPakRequestor

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 616 · function

```
IPakRequestor::~IPakRequestor()
```

AST · строки 616–618

```
617 Пустое тело функции.
```

<a id="sym-1509577"></a>

## IPakRequestor::RequestIsComplete

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 619 · function

```
void IPakRequestor::RequestIsComplete()
```

AST · строки 619–621

```
620 Пустое тело функции.
```

<a id="sym-1509578"></a>

## FPakPrecacher::FCacheBlock::FCacheBlock

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 662 · function

```
FPakPrecacher::FCacheBlock::FCacheBlock()
```

AST · строки 662–672

```
663 Инициализирует — : OffsetAndPakIndex(0) , Size(0) , Memory(nullptr) , InRequestRefCount(0) , Index(IntervalTreeInvalidIndex) , Next(IntervalTreeInvalidIndex) , Status(EBlockStatus::InFlight) , TimeNoLongerReferenced(0)
671 Пустое тело функции.
```

<a id="sym-1509579"></a>

## FPakPrecacher::FPakInRequest::FPakInRequest

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 686 · function

```
FPakPrecacher::FPakInRequest::FPakInRequest()
```

AST · строки 686–696

```
687 Инициализирует — : OffsetAndPakIndex(0) , Size(0) , Owner(nullptr) , UniqueID(0) , Index(IntervalTreeInvalidIndex) , Next(IntervalTreeInvalidIndex) , PriorityAndFlags(AIOP_MIN) , Status(EInRequestStatus::Waiting)
695 Пустое тело функции.
```

<a id="sym-1509580"></a>

## FPakPrecacher::FPakInRequest::GetPriority

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 698 · function

```
EAsyncIOPriorityAndFlags FPakPrecacher::FPakInRequest::GetPriority() const
```

AST · строки 698–701

```
700 Возвращает PriorityAndFlags & AIOP_PRIORITY_MASK
```

<a id="sym-1509581"></a>

## FPakPrecacher::FPakData::FPakData

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 720 · function

```
FPakPrecacher::FPakData::FPakData(FPakFile * InActualPakFile,IAsyncReadFileHandle * InHandle,FName InName,int64 InTotalSize)
```

AST · строки 720–776

```
721 Инициализирует — : Handle(InHandle) , ActualPakFile(InActualPakFile) , TotalSize(InTotalSize) , StartShift(0) , MaxShift(0) , BytesToBitsShift(0) , Name(InName) , Signatures(nullptr)
730 Вызывает check(Handle && TotalSize > 0 && Name != NAME_None)
731 Цикл — for (int32 Index = 0; Index < AIOP_NUM; Index++)
733   Цикл — for (int32 IndexInner = 0; IndexInner < (int32)EInRequestStatus::Num; IndexInner++)
735     Записывает в InRequests[Index][IndexInner] значение IntervalTreeInvalidIndex
738 Цикл — for (int32 IndexInner = 0; IndexInner < (int32)EBlockStatus::Num; IndexInner++)
740   Записывает в CacheBlocks[IndexInner] значение IntervalTreeInvalidIndex
742 Объявляет — uint64 StartingLastByte = FMath::Max((uint64)TotalSize, uint64(PAK_CACHE_GRANULARITY + 1));
743 Операция — StartingLastByte--
746 Объявляет — uint64 LastByte = StartingLastByte;
747 Цикл с условием — while (!HighBit(LastByte))
749   Обновляет LastByte операцией <<= с 1
750   Операция — StartShift++
754 Объявляет — uint64 LastByte = StartingLastByte;
755 Объявляет — uint64 Block = (uint64)PAK_CACHE_GRANULARITY;
757 Цикл с условием — while (Block)
759   Обновляет Block операцией >>= с 1
760   Обновляет LastByte операцией >>= с 1
761   Операция — BytesToBitsShift++
763 Операция — BytesToBitsShift--
764 Вызывает check(1 << BytesToBitsShift == PAK_CACHE_GRANULARITY)
765 Записывает в MaxShift значение StartShift
766 Цикл с условием — while (LastByte)
768   Обновляет LastByte операцией >>= с 1
769   Операция — MaxShift++
771 Записывает в MaxNode значение MAX_uint64 >> StartShift
772 Вызывает check(MaxNode >= StartingLastByte && (MaxNode >> 1) < StartingLastByte)
774 Вызывает check(MaxShift && (uint64(PAK_CACHE_GRANULARITY) << (MaxShift + 1)) == 0 && (uint64(PAK_CACHE_GRANULARITY) << MaxShift) != 0)
```

<a id="sym-1509582"></a>

## FPakPrecacher::FRequestToLower::FRequestToLower

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 793 · function

```
FPakPrecacher::FRequestToLower::FRequestToLower()
```

AST · строки 793–799

```
794 Инициализирует — : RequestHandle(nullptr) , BlockIndex(IntervalTreeInvalidIndex) , RequestSize(0) , Memory(nullptr)
798 Пустое тело функции.
```

<a id="sym-1509583"></a>

## FPakPrecacher::GetBlockMemory

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 813 · function

```
int64 FPakPrecacher::GetBlockMemory()
```

AST · строки 813–813

```
813 Возвращает BlockMemory
```

<a id="sym-1509584"></a>

## FPakPrecacher::GetBlockMemoryHighWater

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 814 · function

```
int64 FPakPrecacher::GetBlockMemoryHighWater()
```

AST · строки 814–814

```
814 Возвращает BlockMemoryHighWater
```

<a id="sym-1509585"></a>

## FPakPrecacher::Init

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 816 · function

```
void FPakPrecacher::Init(IPlatformFile * InLowerLevel,bool bInEnableSignatureChecks)
```

AST · строки 816–823

```
818 Если (!PakPrecacherSingleton)
820   Вызывает verify(!FPlatformAtomics::InterlockedCompareExchangePointer((void**)& PakPrecacherSingleton, new FPakPrecacher(InLowerLevel, bInEnableSignatureChecks), nullptr))
822 Вызывает check(PakPrecacherSingleton)
```

<a id="sym-1509586"></a>

## FPakPrecacher::Shutdown

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 825 · function

```
void FPakPrecacher::Shutdown()
```

AST · строки 825–848

```
827 Если (PakPrecacherSingleton)
829   Объявляет — FPakPrecacher* LocalPakPrecacherSingleton = PakPrecacherSingleton;
830   Если (LocalPakPrecacherSingleton && LocalPakPrecacherSingleton == FPlatformAtomics::InterlockedCompareExchangePointer((void**)&PakPrecacherSingleton, nullptr, LocalPakPrecacherSingleton))
832     Вызывает LocalPakPrecacherSingleton->TrimCache(true)
833     Объявляет — double StartTime = FPlatformTime::Seconds();
834     Цикл с условием — while (!LocalPakPrecacherSingleton->IsProbablyIdle())
836       Вызывает FPlatformProcess::SleepNoStats(0.001f)
837       Если (FPlatformTime::Seconds() - StartTime > 10.0)
839         Вызывает UE_LOGF(LogPakFile, Error, "FPakPrecacher was not idle after 10s, exiting anyway and leaking.")
840         Завершает вызов без значения
843     Операция — delete PakPrecacherSingleton
844     Записывает в PakPrecacherSingleton значение nullptr
847 Вызывает check(!PakPrecacherSingleton)
```

<a id="sym-1509587"></a>

## FPakPrecacher::Get

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 850 · function

```
FPakPrecacher & FPakPrecacher::Get()
```

Границы Ctags · строки 850–854

```
852 Вызывает check(PakPrecacherSingleton)
853 Возвращает *PakPrecacherSingleton
```

<a id="sym-1509588"></a>

## FPakPrecacher::FPakPrecacher

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 856 · function

```
FPakPrecacher::FPakPrecacher(IPlatformFile * InLowerLevel,bool bInEnableSignatureChecks)
```

AST · строки 856–872

```
857 Инициализирует — : LowerLevel(InLowerLevel) , LastReadRequest(0) , NextUniqueID(1) , BlockMemory(0) , BlockMemoryHighWater(0) , NotifyRecursion(0) , Loads(0) , Frees(0) , LoadSize(0) , AsyncMinPriority(AIOP_MIN) , bEnableSignatureChecks(bInEnableSignatureChecks)
869 Вызывает check(LowerLevel && FPlatformProcess::SupportsMultithreading())
871 Вызывает check(GPakCache_MaxRequestsToLowerLevel <= PAK_CACHE_MAX_REQUESTS)
```

<a id="sym-1509589"></a>

## FPakPrecacher::StartSignatureCheck

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 874 · prototype

```
void FPakPrecacher::StartSignatureCheck(bool bWasCanceled,IAsyncReadRequest * Request,int32 IndexToFill)
```

[Разбор связанной реализации](symbols-1510.md#sym-1509681)

<a id="sym-1509590"></a>

## FPakPrecacher::DoSignatureCheck

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 875 · prototype

```
void FPakPrecacher::DoSignatureCheck(bool bWasCanceled,IAsyncReadRequest * Request,int32 IndexToFill)
```

[Разбор связанной реализации](symbols-1510.md#sym-1509682)

<a id="sym-1509591"></a>

## FPakPrecacher::GetRequestCount

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 877 · function

```
int32 FPakPrecacher::GetRequestCount() const
```

Возвращает результат RequestCounter.GetValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 877–880

```
879 Возвращает RequestCounter.GetValue()
```

<a id="sym-1509592"></a>

## FPakPrecacher::GetLowerLevelHandle

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 882 · function

```
IPlatformFile * FPakPrecacher::GetLowerLevelHandle()
```

AST · строки 882–886

```
884 Вызывает check(LowerLevel)
885 Возвращает LowerLevel
```

<a id="sym-1509593"></a>

## FPakPrecacher::RegisterPakFile

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 888 · function

```
uint16 * FPakPrecacher::RegisterPakFile(FPakFile * InActualPakFile,FName File,int64 PakFileSize)
```

AST · строки 888–963

```
891 Объявляет — uint16* PakIndexPtr = CachedPaks.Find(InActualPakFile);
893 Если (!PakIndexPtr)
895   Если (!InActualPakFile->GetIsMounted())
899     Возвращает nullptr
901   Объявляет — FString PakFilename = File.ToString();
902   Вызывает check(CachedPakData.Num() < MAX_uint16)
903   Объявляет — IAsyncReadFileHandle* Handle = LowerLevel->OpenAsyncRead(*PakFilename);
904   Если (!Handle)
906     Возвращает nullptr
908   Вызывает CachedPakData.Add(FPakData(InActualPakFile, Handle, File, PakFileSize))
909   Записывает в PakIndexPtr значение &CachedPaks.Add(InActualPakFile, static_cast<uint16>(CachedPakData.Num() - 1))
910   Объявляет — FPakData& Pak = CachedPakData[*PakIndexPtr];
913   Если (OffsetAndPakIndexOfSavedBlocked.Num() == 0)
916     Вызывает OffsetAndPakIndexOfSavedBlocked.AddDefaulted(1)
919   Объявляет — static bool bFirst = true;
920   Если (bFirst)
922     Если (FParse::Param(FCommandLine::Get(), TEXT("CachePerPak")))
924       Записывает в GPakCache_CachePerPakFile значение 1
927     Если (FParse::Param(FCommandLine::Get(), TEXT("NewTrimCache")))
929       Записывает в GPakCache_UseNewTrim значение 1
931     Вызывает FParse::Value(FCommandLine::Get(), TEXT("PakCacheMaxBlockMemory="), GPakCache_MaxBlockMemory)
932     Записывает в bFirst значение false
935   Если (Pak.ActualPakFile->GetCacheType() == FPakFile::ECacheType::Individual || GPakCache_CachePerPakFile != 0 )
937     Вызывает Pak.ActualPakFile->SetCacheIndex(OffsetAndPakIndexOfSavedBlocked.Num())
938     Вызывает OffsetAndPakIndexOfSavedBlocked.AddDefaulted(1)
940   Иначе
942     Вызывает Pak.ActualPakFile->SetCacheIndex(0)
945   Вызывает UE_LOGF(LogPakFile, Log, "New pak file %ls added to pak precacher.", *PakFilename)
948   Записывает в Pak.Signatures значение FPakPlatformFile::GetPakSignatureFile(*PakFilename)
950   Если (Pak.Signatures.IsValid())
955     Вызывает check(Pak.Signatures)
958     Объявляет — int64 NumPakChunks = Align(PakFileSize, FPakInfo::MaxChunkDataSize) / FPakInfo::MaxChunkDataSize;
959     Вызывает ensure(NumPakChunks == Pak.Signatures->ChunkHashes.Num())
962 Возвращает PakIndexPtr
```

<a id="sym-1509594"></a>

## FPakPrecacher::SimulatePakFileCorruption

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 966 · function

```
void FPakPrecacher::SimulatePakFileCorruption()
```

AST · строки 966–977

```
968 Объявляет — FScopeLock Lock(&CachedFilesScopeLock);
970 Перебор — for (FPakData& PakData : CachedPakData)
972   Перебор — for (const TPakChunkHash& Hash : PakData.Signatures->ChunkHashes)
974     Обновляет *((uint8*)&Hash) операцией |= с 0x1
```

<a id="sym-1509595"></a>

## FPakPrecacher::GetRequestPakIndex

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 982 · function

```
uint16 FPakPrecacher::GetRequestPakIndex(FJoinedOffsetAndPakIndex OffsetAndPakIndex)
```

AST · строки 982–987

```
984 Объявляет — uint16 Result = GetRequestPakIndexLow(OffsetAndPakIndex);
985 Вызывает check(Result < CachedPakData.Num())
986 Возвращает Result
```

<a id="sym-1509596"></a>

## FPakPrecacher::FirstUnfilledBlockForRequest

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 989 · function

```
FJoinedOffsetAndPakIndex FPakPrecacher::FirstUnfilledBlockForRequest(TIntervalTreeIndex NewIndex,FJoinedOffsetAndPakIndex ReadHead=0)
```

AST · строки 989–1070

```
992 Объявляет — FPakInRequest& Request = InRequestAllocator.Get(NewIndex);
993 Объявляет — uint16 PakIndex = GetRequestPakIndex(Request.OffsetAndPakIndex);
994 Объявляет — int64 Offset = GetRequestOffset(Request.OffsetAndPakIndex);
995 Объявляет — int64 Size = Request.Size;
996 Объявляет — FPakData& Pak = CachedPakData[PakIndex];
997 Вызывает check(Offset + Request.Size <= Pak.TotalSize && Size > 0 && Request.GetPriority() >= AIOP_MIN && Request.GetPriority() <= AIOP_MAX && Request.Status != EInRequestStatus::Complete && Request.Owner)
998 Если (PakIndex != GetRequestPakIndex(ReadHead))
1001   Записывает в ReadHead значение 0
1003 Если (ReadHead)
1006   Объявляет — int64 Trim = FMath::Max(Offset, GetRequestOffset(ReadHead)) - Offset;
1007   Обновляет Offset операцией += с Trim
1008   Обновляет Size операцией -= с Trim
1011 Объявляет — static TArray<uint64> InFlightOrDone;
1013 Объявляет — int64 FirstByte = AlignDown(Offset, PAK_CACHE_GRANULARITY);
1014 Объявляет — int64 LastByte = Align(Offset + Size, PAK_CACHE_GRANULARITY) - 1;
1015 Объявляет — uint32 NumBits = IntCastChecked<uint32>((PAK_CACHE_GRANULARITY + LastByte - FirstByte) / PAK_CACHE_GRANULARITY);
1016 Объявляет — uint32 NumQWords = (NumBits + 63) >> 6;
1017 Вызывает InFlightOrDone.Reset()
1018 Вызывает InFlightOrDone.AddZeroed(NumQWords)
1019 Если (NumBits != NumQWords * 64)
1021   Объявляет — uint32 Extras = NumQWords * 64 - NumBits;
1022   Записывает в InFlightOrDone[NumQWords - 1] значение (MAX_uint64 << (64 - Extras))
1025 Если (Pak.CacheBlocks[(int32)EBlockStatus::Complete] != IntervalTreeInvalidIndex)
1027   Вызывает OverlappingNodesInIntervalTreeMask<FCacheBlock>( Pak.CacheBlocks[(int32)EBlockStatus::Complete], CacheBlockAllocator, FirstByte, LastByte, 0, Pak.MaxNode, Pak.StartShift, Pak.MaxShift, Pak.BytesToBitsShift, &InFlightOrDone[0] )
1040 Если (Request.Status == EInRequestStatus::Waiting && Pak.CacheBlocks[(int32)EBlockStatus::InFlight] != IntervalTreeInvalidIndex)
1042   Вызывает OverlappingNodesInIntervalTreeMask<FCacheBlock>( Pak.CacheBlocks[(int32)EBlockStatus::InFlight], CacheBlockAllocator, FirstByte, LastByte, 0, Pak.MaxNode, Pak.StartShift, Pak.MaxShift, Pak.BytesToBitsShift, &InFlightOrDone[0] )
1055 Цикл — for (uint32 Index = 0; Index < NumQWords; Index++)
1057   Если (InFlightOrDone[Index] != MAX_uint64)
1059     Объявляет — uint64 Mask = InFlightOrDone[Index];
1060     Объявляет — int64 FinalOffset = FirstByte + PAK_CACHE_GRANULARITY * 64 * Index;
1061     Цикл с условием — while (Mask & 1)
1063       Обновляет FinalOffset операцией += с PAK_CACHE_GRANULARITY
1064       Обновляет Mask операцией >>= с 1
1066     Возвращает MakeJoinedRequest(PakIndex, FinalOffset)
1069 Возвращает MAX_uint64
```

<a id="sym-1509597"></a>

## FPakPrecacher::AddRequest

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 1072 · function

```
bool FPakPrecacher::AddRequest(FPakInRequest & Request,TIntervalTreeIndex NewIndex)
```

AST · строки 1072–1195

```
1075 Объявляет — uint16 PakIndex = GetRequestPakIndex(Request.OffsetAndPakIndex);
1076 Объявляет — int64 Offset = GetRequestOffset(Request.OffsetAndPakIndex);
1077 Объявляет — FPakData& Pak = CachedPakData[PakIndex];
1078 Вызывает check(Offset + Request.Size <= Pak.TotalSize && Request.Size > 0 && Request.GetPriority() >= AIOP_MIN && Request.GetPriority() <= AIOP_MAX && Request.Status == EInRequestStatus::Waiting && Request.Owner)
1080 Объявляет — static TArray<uint64> InFlightOrDone;
1082 Объявляет — int64 FirstByte = AlignDown(Offset, PAK_CACHE_GRANULARITY);
1083 Объявляет — int64 LastByte = Align(Offset + Request.Size, PAK_CACHE_GRANULARITY) - 1;
1084 Объявляет — uint32 NumBits = IntCastChecked<uint32>((PAK_CACHE_GRANULARITY + LastByte - FirstByte) / PAK_CACHE_GRANULARITY);
1085 Объявляет — uint32 NumQWords = (NumBits + 63) >> 6;
1086 Вызывает InFlightOrDone.Reset()
1087 Вызывает InFlightOrDone.AddZeroed(NumQWords)
1088 Если (NumBits != NumQWords * 64)
1090   Объявляет — uint32 Extras = NumQWords * 64 - NumBits;
1091   Записывает в InFlightOrDone[NumQWords - 1] значение (MAX_uint64 << (64 - Extras))
1094 Если (Pak.CacheBlocks[(int32)EBlockStatus::Complete] != IntervalTreeInvalidIndex)
1096   Записывает в Request.Status значение EInRequestStatus::Complete
1097   Вызывает OverlappingNodesInIntervalTree<FCacheBlock>( Pak.CacheBlocks[(int32)EBlockStatus::Complete], CacheBlockAllocator, FirstByte, LastByte, 0, Pak.MaxNode, Pak.StartShift, Pak.MaxShift, [this, &Pak, FirstByte, LastByte](TIntervalTreeIndex Index) -> bool { CacheBlockAllocator.Get(Index).InRequestRefCount++; MaskInterval(Index, CacheBlockAllocator, FirstByte, LastByte, Pak.BytesToBitsShift, &InFlightOrDone[0]); return true; } )
1113   Цикл — for (uint32 Index = 0; Index < NumQWords; Index++)
1115     Если (InFlightOrDone[Index] != MAX_uint64)
1117       Записывает в Request.Status значение EInRequestStatus::Waiting
1118       Выходит из ближайшего цикла или switch — break;
1123 Если (Request.Status == EInRequestStatus::Waiting)
1125   Если (Pak.CacheBlocks[(int32)EBlockStatus::InFlight] != IntervalTreeInvalidIndex)
1127     Записывает в Request.Status значение EInRequestStatus::InFlight
1128     Вызывает OverlappingNodesInIntervalTree<FCacheBlock>( Pak.CacheBlocks[(int32)EBlockStatus::InFlight], CacheBlockAllocator, FirstByte, LastByte, 0, Pak.MaxNode, Pak.StartShift, Pak.MaxShift, [this, &Pak, FirstByte, LastByte](TIntervalTreeIndex Index) -> bool { CacheBlockAllocator.Get(Index).InRequestRefCount++; MaskInterval(Index, CacheBlockAllocator, FirstByte, LastByte, Pak.BytesToBitsShift, &InFlightOrDone[0]); return true; } )
1145     Цикл — for (uint32 Index = 0; Index < NumQWords; Index++)
1147       Если (InFlightOrDone[Index] != MAX_uint64)
1149         Записывает в Request.Status значение EInRequestStatus::Waiting
1150         Выходит из ближайшего цикла или switch — break;
1155 Иначе
1157   Ветка препроцессора — #if PAK_EXTRA_CHECKS
1158     Вызывает OverlappingNodesInIntervalTree<FCacheBlock>( Pak.CacheBlocks[(int32)EBlockStatus::InFlight], CacheBlockAllocator, FirstByte, LastByte, 0, Pak.MaxNode, Pak.StartShift, Pak.MaxShift, [this, &Pak, FirstByte, LastByte](TIntervalTreeIndex Index) -> bool { check(0); // if we are complete, then how come there are overlapping in flight blocks? return true; } )
1176 Вызывает AddToIntervalTree<FPakInRequest>( &Pak.InRequests[Request.GetPriority()][(int32)Request.Status], InRequestAllocator, NewIndex, Pak.StartShift, Pak.MaxShift )
1184 Вызывает check(&Request == &InRequestAllocator.Get(NewIndex))
1185 Если (Request.Status == EInRequestStatus::Complete)
1187   Вызывает NotifyComplete(NewIndex)
1188   Возвращает true
1190 Иначе
1190   Если (Request.Status == EInRequestStatus::Waiting)
1192     Вызывает StartNextRequest()
1194 Возвращает false
```

<a id="sym-1509598"></a>

## FPakPrecacher::AddRequest::__anon358910c80102

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 1107 · function

```
bool FPakPrecacher::AddRequest::__anon358910c80102(TIntervalTreeIndex Index)
```

Лямбда AST · строки 1107–1111

```
1106 Захват лямбды — [this, &Pak, FirstByte, LastByte]
1108 Операция — CacheBlockAllocator.Get(Index).InRequestRefCount++
1109 Вызывает MaskInterval(Index, CacheBlockAllocator, FirstByte, LastByte, Pak.BytesToBitsShift, &InFlightOrDone[0])
1110 Возвращает true
```

<a id="sym-1509599"></a>

## FPakPrecacher::AddRequest::__anon358910c80202

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 1138 · function

```
bool FPakPrecacher::AddRequest::__anon358910c80202(TIntervalTreeIndex Index)
```

Лямбда AST · строки 1138–1142

```
1137 Захват лямбды — [this, &Pak, FirstByte, LastByte]
1139 Операция — CacheBlockAllocator.Get(Index).InRequestRefCount++
1140 Вызывает MaskInterval(Index, CacheBlockAllocator, FirstByte, LastByte, Pak.BytesToBitsShift, &InFlightOrDone[0])
1141 Возвращает true
```

<a id="sym-1509600"></a>

## FPakPrecacher::AddRequest::__anon358910c80302

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 1168 · function

```
bool FPakPrecacher::AddRequest::__anon358910c80302(TIntervalTreeIndex Index)
```

Лямбда AST · строки 1168–1171

```
1167 Захват лямбды — [this, &Pak, FirstByte, LastByte]
1169 Вызывает check(0)
1170 Возвращает true
```

<a id="sym-1509601"></a>

## FPakPrecacher::ClearBlock

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 1197 · function

```
void FPakPrecacher::ClearBlock(FCacheBlock & Block)
```

AST · строки 1197–1213

```
1199 Вызывает UE_LOGF(LogPakFile, VeryVerbose, "FPakReadRequest[%016llX, %016llX) ClearBlock", Block.OffsetAndPakIndex, Block.OffsetAndPakIndex + Block.Size)
1201 Если (Block.Memory)
1203   Вызывает check(Block.Size)
1204   Обновляет BlockMemory операцией -= с Block.Size
1205   Вызывает DEC_MEMORY_STAT_BY(STAT_PakCacheMem, Block.Size)
1206   Вызывает check(BlockMemory >= 0)
1208   Вызывает FMemory::Free(Block.Memory)
1209   Записывает в Block.Memory значение nullptr
1211 Записывает в Block.Next значение IntervalTreeInvalidIndex
1212 Вызывает CacheBlockAllocator.Free(Block.Index)
```

<a id="sym-1509602"></a>

## FPakPrecacher::ClearRequest

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 1215 · function

```
void FPakPrecacher::ClearRequest(FPakInRequest & DoneRequest)
```

AST · строки 1215–1232

```
1217 Объявляет — uint64 Id = DoneRequest.UniqueID;
1218 Объявляет — TIntervalTreeIndex Index = DoneRequest.Index;
1220 Записывает в DoneRequest.OffsetAndPakIndex значение 0
1221 Записывает в DoneRequest.Size значение 0
1222 Записывает в DoneRequest.Owner значение nullptr
1223 Записывает в DoneRequest.UniqueID значение 0
1224 Записывает в DoneRequest.Index значение IntervalTreeInvalidIndex
1225 Записывает в DoneRequest.Next значение IntervalTreeInvalidIndex
1226 Записывает в DoneRequest.PriorityAndFlags значение AIOP_MIN
1227 Записывает в DoneRequest.Status значение EInRequestStatus::Num
1229 Вызывает verify(OutstandingRequests.Remove(Id) == 1)
1230 Вызывает RequestCounter.Decrement()
1231 Вызывает InRequestAllocator.Free(Index)
```

<a id="sym-1509603"></a>

## FPakPrecacher::TrimCache

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 1234 · function

```
void FPakPrecacher::TrimCache(bool bDiscardAll=false,uint16 StartPakIndex=65535)
```

AST · строки 1234–1456

```
1237 Если (GPakCache_UseNewTrim && !bDiscardAll)
1239   Записывает в StartPakIndex значение 0
1240   Объявляет — uint16 EndPakIndex = IntCastChecked<uint16>(CachedPakData.Num());
1243   Объявляет — TArray<bool> CacheVisitedAlready;
1244   Вызывает CacheVisitedAlready.AddDefaulted(OffsetAndPakIndexOfSavedBlocked.Num())
1246   Объявляет — int64 MemoryBudget = GPakCache_MaxBlockMemory * (1024 * 1024);
1247   Объявляет — bool AlreadyRemovedBlocksBecauseOfMemoryOverage = false;
1249   Цикл с условием — while (BlockMemory > MemoryBudget)
1251     Цикл — for (int i = 0; i < CacheVisitedAlready.Num(); i++)
1253       Записывает в CacheVisitedAlready[i] значение false
1256     Объявляет — bool NoneToRemove = true;
1258     Цикл — for (uint16 RealPakIndex = StartPakIndex; RealPakIndex < EndPakIndex; RealPakIndex++)
1260       Если (!CachedPakData[RealPakIndex].Handle)
1263         Переходит к следующей итерации — continue;
1265       Объявляет — int32 CacheIndex = CachedPakData[RealPakIndex].ActualPakFile->GetCacheIndex();
1266       Если (CacheIndex < 0 || OffsetAndPakIndexOfSavedBlocked.Num() <= CacheIndex)
1271         Вызывает UE_LOGF(LogPakFile, Error, "TrimCache1: Non-deleted Pak File %ls has invalid CacheIndex %d.", *CachedPakData[RealPakIndex].Name.ToString(), CacheIndex)
1272         Переходит к следующей итерации — continue;
1274       Если (CacheVisitedAlready[CacheIndex] == true)
1275         Переходит к следующей итерации — continue;
1276       Записывает в CacheVisitedAlready[CacheIndex] значение true
1278       Объявляет — int32 NumToKeep = bDiscardAll ? 0 : GPakCache_NumUnreferencedBlocksToCache;
1279       Объявляет — int32 NumToRemove = FMath::Max<int32>(0, OffsetAndPakIndexOfSavedBlocked[CacheIndex].Num() - NumToKeep);
1280       Если (!bDiscardAll)
1281         Записывает в NumToRemove значение 1
1283       Если (NumToRemove && OffsetAndPakIndexOfSavedBlocked[CacheIndex].Num())
1285         Записывает в NoneToRemove значение false
1286         Цикл — for (int32 Index = 0; Index < NumToRemove; Index++)
1288           Объявляет — FJoinedOffsetAndPakIndex OffsetAndPakIndex = OffsetAndPakIndexOfSavedBlocked[CacheIndex][Index];
1289           Объявляет — uint16 PakIndex = GetRequestPakIndex(OffsetAndPakIndex);
1290           Объявляет — int64 Offset = GetRequestOffset(OffsetAndPakIndex);
1291           Объявляет — FPakData& Pak = CachedPakData[PakIndex];
1292           Вызывает MaybeRemoveOverlappingNodesInIntervalTree<FCacheBlock>( &Pak.CacheBlocks[(int32)EBlockStatus::Complete], CacheBlockAllocator, Offset, Offset, 0, Pak.MaxNode, Pak.StartShift, Pak.MaxShift, [this](TIntervalTreeIndex BlockIndex) -> bool { FCacheBlock &Block = CacheBlockAllocator.Get(BlockIndex); if (!Block.InRequestRefCount) { UE_LOGF(LogPakFile, VeryVerbose, "FPakReadRequest[%016llX, %016llX) Discard Cached", Block.OffsetAndPakIndex, Block.OffsetAndPakIndex + Block.Size); ClearBlock(Block); return true; } return false; } )
1314         Вызывает OffsetAndPakIndexOfSavedBlocked[CacheIndex].RemoveAt(0, NumToRemove, EAllowShrinking::No)
1315         Записывает в AlreadyRemovedBlocksBecauseOfMemoryOverage значение true
1318     Если (NoneToRemove)
1320       Выходит из ближайшего цикла или switch — break;
1323   Если (GPakCache_TimeToTrim != 0.0f)
1326     Объявляет — double CurrentTime = FPlatformTime::Seconds();
1328     Цикл — for (uint16 RealPakIndex = StartPakIndex; RealPakIndex < EndPakIndex; RealPakIndex++)
1330       Если (!CachedPakData[RealPakIndex].Handle)
1333         Переходит к следующей итерации — continue;
1335       Объявляет — int32 CacheIndex = CachedPakData[RealPakIndex].ActualPakFile->GetCacheIndex();
1336       Если (CacheIndex < 0 || OffsetAndPakIndexOfSavedBlocked.Num() <= CacheIndex)
1341         Вызывает UE_LOGF(LogPakFile, Error, "TrimCache2: Non-deleted Pak File %ls has invalid CacheIndex %d.", *CachedPakData[RealPakIndex].Name.ToString(), CacheIndex)
1342         Переходит к следующей итерации — continue;
1345       Объявляет — int32 NumToRemove = 0;
1347       Если (OffsetAndPakIndexOfSavedBlocked[CacheIndex].Num())
1349         Цикл — for (int32 Index = 0; Index < OffsetAndPakIndexOfSavedBlocked[CacheIndex].Num(); Index++)
1351           Объявляет — FJoinedOffsetAndPakIndex OffsetAndPakIndex = OffsetAndPakIndexOfSavedBlocked[CacheIndex][Index];
1352           Объявляет — uint16 PakIndex = GetRequestPakIndex(OffsetAndPakIndex);
1353           Объявляет — int64 Offset = GetRequestOffset(OffsetAndPakIndex);
1354           Объявляет — FPakData& Pak = CachedPakData[PakIndex];
1355           Объявляет — bool bRemovedAll = true;
1356           Вызывает MaybeRemoveOverlappingNodesInIntervalTree<FCacheBlock>( &Pak.CacheBlocks[(int32)EBlockStatus::Complete], CacheBlockAllocator, Offset, Offset, 0, Pak.MaxNode, Pak.StartShift, Pak.MaxShift, [this, CurrentTime, &bRemovedAll](TIntervalTreeIndex BlockIndex) -> bool { FCacheBlock &Block = CacheBlockAllocator.Get(BlockIndex); if (!Block.InRequestRefCount && (CurrentTime - Block.TimeNoLongerReferenced >= GPakCache_TimeToTrim)) { UE_LOGF(LogPakFile, VeryVerbose, "FPakReadRequest[%016llX, %016llX) Discard Cached Based on Time", Block.OffsetAndPakIndex, Block.OffsetAndPakIndex + Block.Size); ClearBlock(Block); return true; } bRemovedAll = false; return false; } )
1378           Если (!bRemovedAll)
1379             Выходит из ближайшего цикла или switch — break;
1380           Операция — NumToRemove++
1382         Если (NumToRemove)
1384           Вызывает OffsetAndPakIndexOfSavedBlocked[CacheIndex].RemoveAt(0, NumToRemove, EAllowShrinking::No)
1390 Иначе
1392   Объявляет — uint16 EndPakIndex = 65535;
1393   Если (StartPakIndex != 65535)
1395     Записывает в EndPakIndex значение StartPakIndex + 1
1397   Иначе
1399     Записывает в StartPakIndex значение 0
1400     Записывает в EndPakIndex значение IntCastChecked<uint16>(CachedPakData.Num())
1404   Цикл — for (uint16 RealPakIndex = StartPakIndex; RealPakIndex < EndPakIndex; RealPakIndex++)
1406     Если (!CachedPakData[RealPakIndex].Handle)
1409       Переходит к следующей итерации — continue;
1411     Объявляет — int32 CacheIndex = CachedPakData[RealPakIndex].ActualPakFile->GetCacheIndex();
1412     Если (CacheIndex < 0 || OffsetAndPakIndexOfSavedBlocked.Num() <= CacheIndex)
1417       Вызывает UE_LOGF(LogPakFile, Error, "TrimCache3: Non-deleted Pak File %ls has invalid CacheIndex %d.", *CachedPakData[RealPakIndex].Name.ToString(), CacheIndex)
1418       Переходит к следующей итерации — continue;
1420     Объявляет — int32 NumToKeep = bDiscardAll ? 0 : GPakCache_NumUnreferencedBlocksToCache;
1421     Объявляет — int32 NumToRemove = FMath::Max<int32>(0, OffsetAndPakIndexOfSavedBlocked[CacheIndex].Num() - NumToKeep);
1422     Если (NumToRemove)
1424       Цикл — for (int32 Index = 0; Index < NumToRemove; Index++)
1426         Объявляет — FJoinedOffsetAndPakIndex OffsetAndPakIndex = OffsetAndPakIndexOfSavedBlocked[CacheIndex][Index];
1427         Объявляет — uint16 PakIndex = GetRequestPakIndex(OffsetAndPakIndex);
1428         Объявляет — int64 Offset = GetRequestOffset(OffsetAndPakIndex);
1429         Объявляет — FPakData& Pak = CachedPakData[PakIndex];
1430         Вызывает MaybeRemoveOverlappingNodesInIntervalTree<FCacheBlock>( &Pak.CacheBlocks[(int32)EBlockStatus::Complete], CacheBlockAllocator, Offset, Offset, 0, Pak.MaxNode, Pak.StartShift, Pak.MaxShift, [this](TIntervalTreeIndex BlockIndex) -> bool { FCacheBlock &Block = CacheBlockAllocator.Get(BlockIndex); if (!Block.InRequestRefCount) { UE_LOGF(LogPakFile, VeryVerbose, "FPakReadRequest[%016llX, %016llX) Discard Cached", Block.OffsetAndPakIndex, Block.OffsetAndPakIndex + Block.Size); ClearBlock(Block); return true; } return false; } )
1452       Вызывает OffsetAndPakIndexOfSavedBlocked[CacheIndex].RemoveAt(0, NumToRemove, EAllowShrinking::No)
```

<a id="sym-1509604"></a>

## FPakPrecacher::TrimCache::__anon358910c80402

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 1302 · function

```
bool FPakPrecacher::TrimCache::__anon358910c80402(TIntervalTreeIndex BlockIndex)
```

Лямбда AST · строки 1302–1311

```
1301 Захват лямбды — [this]
1303 Объявляет — FCacheBlock &Block = CacheBlockAllocator.Get(BlockIndex);
1304 Если (!Block.InRequestRefCount)
1306   Вызывает UE_LOGF(LogPakFile, VeryVerbose, "FPakReadRequest[%016llX, %016llX) Discard Cached", Block.OffsetAndPakIndex, Block.OffsetAndPakIndex + Block.Size)
1307   Вызывает ClearBlock(Block)
1308   Возвращает true
1310 Возвращает false
```

<a id="sym-1509605"></a>

## FPakPrecacher::TrimCache::__anon358910c80502

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 1366 · function

```
bool FPakPrecacher::TrimCache::__anon358910c80502(TIntervalTreeIndex BlockIndex)
```

Лямбда AST · строки 1366–1376

```
1365 Захват лямбды — [this, CurrentTime, &bRemovedAll]
1367 Объявляет — FCacheBlock &Block = CacheBlockAllocator.Get(BlockIndex);
1368 Если (!Block.InRequestRefCount && (CurrentTime - Block.TimeNoLongerReferenced >= GPakCache_TimeToTrim))
1370   Вызывает UE_LOGF(LogPakFile, VeryVerbose, "FPakReadRequest[%016llX, %016llX) Discard Cached Based on Time", Block.OffsetAndPakIndex, Block.OffsetAndPakIndex + Block.Size)
1371   Вызывает ClearBlock(Block)
1372   Возвращает true
1374 Записывает в bRemovedAll значение false
1375 Возвращает false
```

<a id="sym-1509606"></a>

## FPakPrecacher::TrimCache::__anon358910c80602

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 1440 · function

```
bool FPakPrecacher::TrimCache::__anon358910c80602(TIntervalTreeIndex BlockIndex)
```

Лямбда AST · строки 1440–1449

```
1439 Захват лямбды — [this]
1441 Объявляет — FCacheBlock &Block = CacheBlockAllocator.Get(BlockIndex);
1442 Если (!Block.InRequestRefCount)
1444   Вызывает UE_LOGF(LogPakFile, VeryVerbose, "FPakReadRequest[%016llX, %016llX) Discard Cached", Block.OffsetAndPakIndex, Block.OffsetAndPakIndex + Block.Size)
1445   Вызывает ClearBlock(Block)
1446   Возвращает true
1448 Возвращает false
```

<a id="sym-1509607"></a>

## FPakPrecacher::RemoveRequest

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 1458 · function

```
void FPakPrecacher::RemoveRequest(TIntervalTreeIndex Index)
```

AST · строки 1458–1544

```
1461 Объявляет — FPakInRequest& Request = InRequestAllocator.Get(Index);
1462 Объявляет — uint16 PakIndex = GetRequestPakIndex(Request.OffsetAndPakIndex);
1463 Объявляет — int64 Offset = GetRequestOffset(Request.OffsetAndPakIndex);
1464 Объявляет — int64 Size = Request.Size;
1465 Объявляет — FPakData& Pak = CachedPakData[PakIndex];
1466 Вызывает check(Offset + Request.Size <= Pak.TotalSize && Request.Size > 0 && Request.GetPriority() >= AIOP_MIN && Request.GetPriority() <= AIOP_MAX && int32(Request.Status) >= 0 && int32(Request.Status) < int32(EInRequestStatus::Num))
1468 Объявляет — bool RequestDontCache = (Request.PriorityAndFlags & AIOP_FLAG_DONTCACHE) != 0;
1471 Если (RemoveFromIntervalTree<FPakInRequest>(&Pak.InRequests[Request.GetPriority()][(int32)Request.Status], InRequestAllocator, Index, Pak.StartShift, Pak.MaxShift))
1474   Объявляет — int64 OffsetOfLastByte = Offset + Size - 1;
1475   Вызывает MaybeRemoveOverlappingNodesInIntervalTree<FCacheBlock>( &Pak.CacheBlocks[(int32)EBlockStatus::Complete], CacheBlockAllocator, Offset, OffsetOfLastByte, 0, Pak.MaxNode, Pak.StartShift, Pak.MaxShift, [this, OffsetOfLastByte, RequestDontCache](TIntervalTreeIndex BlockIndex) -> bool { FCacheBlock &Block = CacheBlockAllocator.Get(BlockIndex); check(Block.InRequestRefCount); if (!--Block.InRequestRefCount) { if (GPakCache_NumUnreferencedBlocksToCache && GetRequestOffset(Block.OffsetAndPakIndex) + Block.Size > OffsetOfLastByte) // last block { if (RequestDontCache && GPakCache_EnableNoCaching != 0) { uint16 BlocksPakIndex = GetRequestPakIndexLow(Block.OffsetAndPakIndex); int32 BlocksCacheIndex = CachedPakData[BlocksPakIndex].ActualPakFile->GetCacheIndex(); Block.TimeNoLongerReferenced = 0.0; OffsetAndPakIndexOfSavedBlocked[BlocksCacheIndex].Remove(Block.OffsetAndPakIndex); ClearBlock(Block); return true; } else { uint16 BlocksPakIndex = GetRequestPakIndexLow(Block.OffsetAndPakIndex); int32 BlocksCacheIndex = CachedPakData[BlocksPakIndex].ActualPakFile->GetCacheIndex(); Block.TimeNoLongerReferenced = FPlatformTime::Seconds(); OffsetAndPakIndexOfSavedBlocked[BlocksCacheIndex].Remove(Block.OffsetAndPakIndex); OffsetAndPakIndexOfSavedBlocked[BlocksCacheIndex].Add(Block.OffsetAndPakIndex); } return false; } ClearBlock(Block); return true; } return false; } )
1517   Если (!Pak.ActualPakFile->GetUnderlyingCacheTrimDisabled())
1519     Вызывает TrimCache(false, PakIndex)
1521   Вызывает OverlappingNodesInIntervalTree<FCacheBlock>( Pak.CacheBlocks[(int32)EBlockStatus::InFlight], CacheBlockAllocator, Offset, Offset + Size - 1, 0, Pak.MaxNode, Pak.StartShift, Pak.MaxShift, [this](TIntervalTreeIndex BlockIndex) -> bool { FCacheBlock &Block = CacheBlockAllocator.Get(BlockIndex); check(Block.InRequestRefCount); Block.InRequestRefCount--; return true; } )
1539 Иначе
1541   Вызывает check(0)
1543 Вызывает ClearRequest(Request)
```

<a id="sym-1509608"></a>

## FPakPrecacher::RemoveRequest::__anon358910c80702

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 1485 · function

```
bool FPakPrecacher::RemoveRequest::__anon358910c80702(TIntervalTreeIndex BlockIndex)
```

Лямбда AST · строки 1485–1515

```
1484 Захват лямбды — [this, OffsetOfLastByte, RequestDontCache]
1486 Объявляет — FCacheBlock &Block = CacheBlockAllocator.Get(BlockIndex);
1487 Вызывает check(Block.InRequestRefCount)
1488 Если (!--Block.InRequestRefCount)
1490   Если (GPakCache_NumUnreferencedBlocksToCache && GetRequestOffset(Block.OffsetAndPakIndex) + Block.Size > OffsetOfLastByte)
1492     Если (RequestDontCache && GPakCache_EnableNoCaching != 0)
1494       Объявляет — uint16 BlocksPakIndex = GetRequestPakIndexLow(Block.OffsetAndPakIndex);
1495       Объявляет — int32 BlocksCacheIndex = CachedPakData[BlocksPakIndex].ActualPakFile->GetCacheIndex();
1496       Записывает в Block.TimeNoLongerReferenced значение 0.0
1497       Вызывает OffsetAndPakIndexOfSavedBlocked[BlocksCacheIndex].Remove(Block.OffsetAndPakIndex)
1498       Вызывает ClearBlock(Block)
1499       Возвращает true
1501     Иначе
1503       Объявляет — uint16 BlocksPakIndex = GetRequestPakIndexLow(Block.OffsetAndPakIndex);
1504       Объявляет — int32 BlocksCacheIndex = CachedPakData[BlocksPakIndex].ActualPakFile->GetCacheIndex();
1505       Записывает в Block.TimeNoLongerReferenced значение FPlatformTime::Seconds()
1506       Вызывает OffsetAndPakIndexOfSavedBlocked[BlocksCacheIndex].Remove(Block.OffsetAndPakIndex)
1507       Вызывает OffsetAndPakIndexOfSavedBlocked[BlocksCacheIndex].Add(Block.OffsetAndPakIndex)
1509     Возвращает false
1511   Вызывает ClearBlock(Block)
1512   Возвращает true
1514 Возвращает false
```

<a id="sym-1509609"></a>

## FPakPrecacher::RemoveRequest::__anon358910c80802

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 1531 · function

```
bool FPakPrecacher::RemoveRequest::__anon358910c80802(TIntervalTreeIndex BlockIndex)
```

Лямбда AST · строки 1531–1536

```
1530 Захват лямбды — [this]
1532 Объявляет — FCacheBlock &Block = CacheBlockAllocator.Get(BlockIndex);
1533 Вызывает check(Block.InRequestRefCount)
1534 Операция — Block.InRequestRefCount--
1535 Возвращает true
```

<a id="sym-1509610"></a>

## FPakPrecacher::NotifyComplete

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 1546 · function

```
void FPakPrecacher::NotifyComplete(TIntervalTreeIndex RequestIndex)
```

AST · строки 1546–1568

```
1549 Объявляет — FPakInRequest& Request = InRequestAllocator.Get(RequestIndex);
1551 Объявляет — uint16 PakIndex = GetRequestPakIndex(Request.OffsetAndPakIndex);
1552 Объявляет — int64 Offset = GetRequestOffset(Request.OffsetAndPakIndex);
1553 Объявляет — FPakData& Pak = CachedPakData[PakIndex];
1554 Вызывает check(Offset + Request.Size <= Pak.TotalSize && Request.Size > 0 && Request.GetPriority() >= AIOP_MIN && Request.GetPriority() <= AIOP_MAX && Request.Status == EInRequestStatus::Complete)
1556 Вызывает check(Request.Owner && Request.UniqueID)
1558 Если (Request.Status == EInRequestStatus::Complete && Request.UniqueID == Request.Owner->UniqueID && RequestIndex == Request.Owner->InRequestIndex && Request.OffsetAndPakIndex == Request.Owner->OffsetAndPakIndex)
1560   Вызывает UE_LOGF(LogPakFile, VeryVerbose, "FPakReadRequest[%016llX, %016llX) Notify complete", Request.OffsetAndPakIndex, Request.OffsetAndPakIndex + Request.Size)
1561   Вызывает Request.Owner->RequestIsComplete()
1562   Завершает вызов без значения
1564 Иначе
1566   Вызывает check(0)
```

<a id="sym-1509611"></a>

## FPakPrecacher::GetNextBlock

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 1570 · function

```
FJoinedOffsetAndPakIndex FPakPrecacher::GetNextBlock(EAsyncIOPriorityAndFlags & OutPriority)
```

AST · строки 1570–1647

```
1572 Объявляет — EAsyncIOPriorityAndFlags AsyncMinPriorityLocal = AsyncMinPriority;
1575 Объявляет — uint16 BestPakIndex = 0;
1576 Объявляет — FJoinedOffsetAndPakIndex BestNext = MAX_uint64;
1578 Записывает в OutPriority значение AIOP_MIN
1579 Объявляет — bool bAnyOutstanding = false;
1580 Цикл — for (int32 Priority = AIOP_MAX; ; Priority--)
1582   Если (Priority < AsyncMinPriorityLocal && bAnyOutstanding)
1584     Выходит из ближайшего цикла или switch — break;
1586   Цикл — for (int32 Pass = 0; ; Pass++)
1588     Объявляет — FJoinedOffsetAndPakIndex LocalLastReadRequest = Pass ? 0 : LastReadRequest;
1590     Объявляет — uint16 PakIndex = GetRequestPakIndex(LocalLastReadRequest);
1591     Объявляет — int64 Offset = GetRequestOffset(LocalLastReadRequest);
1592     Вызывает check(Offset <= CachedPakData[PakIndex].TotalSize)
1595     Цикл — for (; BestNext == MAX_uint64 && PakIndex < CachedPakData.Num(); PakIndex++)
1597       Объявляет — FPakData& Pak = CachedPakData[PakIndex];
1598       Если (Pak.InRequests[Priority][(int32)EInRequestStatus::Complete] != IntervalTreeInvalidIndex)
1600         Записывает в bAnyOutstanding значение true
1602       Если (Pak.InRequests[Priority][(int32)EInRequestStatus::Waiting] != IntervalTreeInvalidIndex)
1604         Объявляет — uint64 Limit = uint64(Pak.TotalSize - 1);
1605         Если (BestNext != MAX_uint64 && GetRequestPakIndex(BestNext) == PakIndex)
1607           Записывает в Limit значение GetRequestOffset(BestNext) - 1
1610         Вызывает OverlappingNodesInIntervalTreeWithShrinkingInterval<FPakInRequest>( Pak.InRequests[Priority][(int32)EInRequestStatus::Waiting], InRequestAllocator, uint64(Offset), Limit, 0, Pak.MaxNode, Pak.StartShift, Pak.MaxShift, [this, &Pak, &BestNext, &BestPakIndex, PakIndex, &Limit, LocalLastReadRequest](TIntervalTreeIndex Index) -> bool { FJoinedOffsetAndPakIndex First = FirstUnfilledBlockForRequest(Index, LocalLastReadRequest); check(LocalLastReadRequest != 0 || First != MAX_uint64); // if there was not trimming, and this thing is in the waiting list, then why was no start block found? if (First < BestNext) { BestNext = First; BestPakIndex = PakIndex; Limit = GetRequestOffset(BestNext) - 1; } return true; // always have to keep going because we want the smallest one } )
1634     Если (!LocalLastReadRequest)
1636       Выходит из ближайшего цикла или switch — break;
1640   Если (Priority == AIOP_MIN || BestNext != MAX_uint64)
1642     Записывает в OutPriority значение (EAsyncIOPriorityAndFlags)Priority
1643     Выходит из ближайшего цикла или switch — break;
1646 Возвращает BestNext
```

<a id="sym-1509612"></a>

## FPakPrecacher::GetNextBlock::__anon358910c80902

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 1620 · function

```
bool FPakPrecacher::GetNextBlock::__anon358910c80902(TIntervalTreeIndex Index)
```

Лямбда AST · строки 1620–1630

```
1619 Захват лямбды — [this, &Pak, &BestNext, &BestPakIndex, PakIndex, &Limit, LocalLastReadRequest]
1621 Объявляет — FJoinedOffsetAndPakIndex First = FirstUnfilledBlockForRequest(Index, LocalLastReadRequest);
1622 Вызывает check(LocalLastReadRequest != 0 || First != MAX_uint64)
1623 Если (First < BestNext)
1625   Записывает в BestNext значение First
1626   Записывает в BestPakIndex значение PakIndex
1627   Записывает в Limit значение GetRequestOffset(BestNext) - 1
1629 Возвращает true
```

<a id="sym-1509613"></a>

## FPakPrecacher::AddNewBlock

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 1649 · function

```
bool FPakPrecacher::AddNewBlock()
```

AST · строки 1649–1852

```
1652 Объявляет — EAsyncIOPriorityAndFlags RequestPriority;
1653 Объявляет — FJoinedOffsetAndPakIndex BestNext = GetNextBlock(RequestPriority);
1654 Вызывает check(RequestPriority < AIOP_NUM)
1655 Если (BestNext == MAX_uint64)
1657   Возвращает false
1659 Объявляет — uint16 PakIndex = GetRequestPakIndex(BestNext);
1660 Объявляет — int64 Offset = GetRequestOffset(BestNext);
1661 Объявляет — FPakData& Pak = CachedPakData[PakIndex];
1662 Вызывает check(Offset < Pak.TotalSize)
1663 Объявляет — int64 FirstByte = AlignDown(Offset, PAK_CACHE_GRANULARITY);
1664 Объявляет — int64 LastByte = FMath::Min(Align(FirstByte + (GPakCache_MaxRequestSizeToLowerLevelKB * 1024), PAK_CACHE_GRANULARITY) - 1, Pak.TotalSize - 1);
1665 Вызывает check(FirstByte >= 0 && LastByte < Pak.TotalSize && LastByte >= 0 && LastByte >= FirstByte)
1667 Объявляет — uint32 NumBits = IntCastChecked<uint32>((PAK_CACHE_GRANULARITY + LastByte - FirstByte) / PAK_CACHE_GRANULARITY);
1668 Объявляет — uint32 NumQWords = (NumBits + 63) >> 6;
1670 Объявляет — static TArray<uint64> InFlightOrDone;
1671 Вызывает InFlightOrDone.Reset()
1672 Вызывает InFlightOrDone.AddZeroed(NumQWords)
1673 Если (NumBits != NumQWords * 64)
1675   Объявляет — uint32 Extras = NumQWords * 64 - NumBits;
1676   Записывает в InFlightOrDone[NumQWords - 1] значение (MAX_uint64 << (64 - Extras))
1679 Если (Pak.CacheBlocks[(int32)EBlockStatus::Complete] != IntervalTreeInvalidIndex)
1681   Вызывает OverlappingNodesInIntervalTreeMask<FCacheBlock>( Pak.CacheBlocks[(int32)EBlockStatus::Complete], CacheBlockAllocator, FirstByte, LastByte, 0, Pak.MaxNode, Pak.StartShift, Pak.MaxShift, Pak.BytesToBitsShift, &InFlightOrDone[0] )
1694 Если (Pak.CacheBlocks[(int32)EBlockStatus::InFlight] != IntervalTreeInvalidIndex)
1696   Вызывает OverlappingNodesInIntervalTreeMask<FCacheBlock>( Pak.CacheBlocks[(int32)EBlockStatus::InFlight], CacheBlockAllocator, FirstByte, LastByte, 0, Pak.MaxNode, Pak.StartShift, Pak.MaxShift, Pak.BytesToBitsShift, &InFlightOrDone[0] )
1710 Объявляет — static TArray<uint64> Requested;
1711 Вызывает Requested.Reset()
1712 Вызывает Requested.AddZeroed(NumQWords)
1713 Цикл — for (int32 Priority = AIOP_MAX;; Priority--)
1715   Если (Priority + PAK_CACHE_MAX_PRIORITY_DIFFERENCE_MERGE < RequestPriority)
1717     Выходит из ближайшего цикла или switch — break;
1719   Если (Pak.InRequests[Priority][(int32)EInRequestStatus::Waiting] != IntervalTreeInvalidIndex)
1721     Вызывает OverlappingNodesInIntervalTreeMask<FPakInRequest>( Pak.InRequests[Priority][(int32)EInRequestStatus::Waiting], InRequestAllocator, FirstByte, LastByte, 0, Pak.MaxNode, Pak.StartShift, Pak.MaxShift, Pak.BytesToBitsShift, &Requested[0] )
1734   Если (Priority == AIOP_MIN)
1736     Выходит из ближайшего цикла или switch — break;
1741 Объявляет — int64 Size = PAK_CACHE_GRANULARITY * 64 * NumQWords;
1742 Цикл — for (uint32 Index = 0; Index < NumQWords; Index++)
1744   Объявляет — uint64 NotAlreadyInFlightAndRequested = ((~InFlightOrDone[Index]) & Requested[Index]);
1745   Если (NotAlreadyInFlightAndRequested != MAX_uint64)
1747     Записывает в Size значение PAK_CACHE_GRANULARITY * 64 * Index
1748     Цикл с условием — while (NotAlreadyInFlightAndRequested & 1)
1750       Обновляет Size операцией += с PAK_CACHE_GRANULARITY
1751       Обновляет NotAlreadyInFlightAndRequested операцией >>= с 1
1753     Выходит из ближайшего цикла или switch — break;
1756 Вызывает check(Size > 0 && Size <= (GPakCache_MaxRequestSizeToLowerLevelKB * 1024))
1757 Записывает в Size значение FMath::Min(FirstByte + Size, LastByte + 1) - FirstByte
1759 Объявляет — TIntervalTreeIndex NewIndex = CacheBlockAllocator.Alloc();
1761 Объявляет — FCacheBlock& Block = CacheBlockAllocator.Get(NewIndex);
1762 Записывает в Block.Index значение NewIndex
1763 Записывает в Block.InRequestRefCount значение 0
1764 Записывает в Block.Memory значение nullptr
1765 Записывает в Block.OffsetAndPakIndex значение MakeJoinedRequest(PakIndex, FirstByte)
1766 Записывает в Block.Size значение Size
1767 Записывает в Block.Status значение EBlockStatus::InFlight
1769 Вызывает AddToIntervalTree<FCacheBlock>( &Pak.CacheBlocks[(int32)EBlockStatus::InFlight], CacheBlockAllocator, NewIndex, Pak.StartShift, Pak.MaxShift )
1777 Объявляет — TArray<TIntervalTreeIndex> Inflights;
1779 Цикл — for (int32 Priority = AIOP_MAX;; Priority--)
1781   Если (Pak.InRequests[Priority][(int32)EInRequestStatus::Waiting] != IntervalTreeInvalidIndex)
1783     Вызывает MaybeRemoveOverlappingNodesInIntervalTree<FPakInRequest>( &Pak.InRequests[Priority][(int32)EInRequestStatus::Waiting], InRequestAllocator, uint64(FirstByte), uint64(FirstByte + Size - 1), 0, Pak.MaxNode, Pak.StartShift, Pak.MaxShift, [this, &Block, &Inflights](TIntervalTreeIndex RequestIndex) -> bool { Block.InRequestRefCount++; if (FirstUnfilledBlockForRequest(RequestIndex) == MAX_uint64) { InRequestAllocator.Get(RequestIndex).Next = IntervalTreeInvalidIndex; Inflights.Add(RequestIndex); return true; } return false; } )
1805   Ветка препроцессора — #if PAK_EXTRA_CHECKS
1806     Вызывает OverlappingNodesInIntervalTree<FPakInRequest>( Pak.InRequests[Priority][(int32)EInRequestStatus::InFlight], InRequestAllocator, uint64(FirstByte), uint64(FirstByte + Size - 1), 0, Pak.MaxNode, Pak.StartShift, Pak.MaxShift, [](TIntervalTreeIndex) -> bool { check(0); // if this is in flight, then why does it overlap my new block return false; } )
1821     Вызывает OverlappingNodesInIntervalTree<FPakInRequest>( Pak.InRequests[Priority][(int32)EInRequestStatus::Complete], InRequestAllocator, uint64(FirstByte), uint64(FirstByte + Size - 1), 0, Pak.MaxNode, Pak.StartShift, Pak.MaxShift, [](TIntervalTreeIndex) -> bool { check(0); // if this is complete, then why does it overlap my new block return false; } )
1837   Если (Priority == AIOP_MIN)
1839     Выходит из ближайшего цикла или switch — break;
1842 Перебор — for (TIntervalTreeIndex Fli : Inflights)
1844   Объявляет — FPakInRequest& CompReq = InRequestAllocator.Get(Fli);
1845   Записывает в CompReq.Status значение EInRequestStatus::InFlight
1846   Вызывает AddToIntervalTree(&Pak.InRequests[CompReq.GetPriority()][(int32)EInRequestStatus::InFlight], InRequestAllocator, Fli, Pak.StartShift, Pak.MaxShift)
1849 Вызывает StartBlockTask(Block)
1850 Возвращает true
```

<a id="sym-1509614"></a>

## FPakPrecacher::AddNewBlock::__anon358910c80a02

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 1793 · function

```
bool FPakPrecacher::AddNewBlock::__anon358910c80a02(TIntervalTreeIndex RequestIndex)
```

Лямбда AST · строки 1793–1802

```
1792 Захват лямбды — [this, &Block, &Inflights]
1794 Операция — Block.InRequestRefCount++
1795 Если (FirstUnfilledBlockForRequest(RequestIndex) == MAX_uint64)
1797   Записывает в InRequestAllocator.Get(RequestIndex).Next значение IntervalTreeInvalidIndex
1798   Вызывает Inflights.Add(RequestIndex)
1799   Возвращает true
1801 Возвращает false
```

<a id="sym-1509615"></a>

## FPakPrecacher::AddNewBlock::__anon358910c80b02

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 1816 · function

```
bool FPakPrecacher::AddNewBlock::__anon358910c80b02(TIntervalTreeIndex)
```

Лямбда AST · строки 1816–1819

```
1815 Захват лямбды — []
1817 Вызывает check(0)
1818 Возвращает false
```

<a id="sym-1509616"></a>

## FPakPrecacher::AddNewBlock::__anon358910c80c02

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 1831 · function

```
bool FPakPrecacher::AddNewBlock::__anon358910c80c02(TIntervalTreeIndex)
```

Лямбда AST · строки 1831–1834

```
1830 Захват лямбды — []
1832 Вызывает check(0)
1833 Возвращает false
```

<a id="sym-1509617"></a>

## FPakPrecacher::OpenTaskSlot

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 1854 · function

```
int32 FPakPrecacher::OpenTaskSlot()
```

AST · строки 1854–1866

```
1856 Объявляет — int32 IndexToFill = -1;
1857 Цикл — for (int32 Index = 0; Index < GPakCache_MaxRequestsToLowerLevel; Index++)
1859   Если (!RequestsToLower[Index].RequestHandle)
1861     Записывает в IndexToFill значение Index
1862     Выходит из ближайшего цикла или switch — break;
1865 Возвращает IndexToFill
```

<a id="sym-1509618"></a>

## FPakPrecacher::HasRequestsAtStatus

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 1869 · function

```
bool FPakPrecacher::HasRequestsAtStatus(EInRequestStatus Status)
```

AST · строки 1869–1887

```
1871 Цикл — for (uint16 PakIndex = 0; PakIndex < CachedPakData.Num(); PakIndex++)
1873   Объявляет — FPakData& Pak = CachedPakData[PakIndex];
1874   Цикл — for (int32 Priority = AIOP_MAX;; Priority--)
1876     Если (Pak.InRequests[Priority][(int32)Status] != IntervalTreeInvalidIndex)
1878       Возвращает true
1880     Если (Priority == AIOP_MIN)
1882       Выходит из ближайшего цикла или switch — break;
1886 Возвращает false
```

<a id="sym-1509619"></a>

## FPakPrecacher::CanStartAnotherTask

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 1889 · function

```
bool FPakPrecacher::CanStartAnotherTask()
```

AST · строки 1889–1896

```
1891 Если (OpenTaskSlot() < 0)
1893   Возвращает false
1895 Возвращает HasRequestsAtStatus(EInRequestStatus::Waiting)
```

<a id="sym-1509620"></a>

## FPakPrecacher::ClearOldBlockTasks

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 1897 · function

```
void FPakPrecacher::ClearOldBlockTasks()
```

AST · строки 1897–1918

```
1899 Если (!NotifyRecursion)
1901   Объявляет — TArray<IAsyncReadRequest*> Swapped;
1903   Объявляет — FScopeLock Lock(&CachedFilesScopeLock);
1904   Записывает в Swapped значение (MoveTemp(RequestsToDelete))
1905   Вызывает check(RequestsToDelete.IsEmpty())
1908   Перебор — for (IAsyncReadRequest* Elem : Swapped)
1910     Цикл с условием — while (!Elem->PollCompletion())
1912       Вызывает FPlatformProcess::Sleep(0)
1914     Операция — delete Elem
1916   Вызывает Swapped.Empty()
```

<a id="sym-1509621"></a>

## FPakPrecacher::StartBlockTask

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 1919 · function

```
void FPakPrecacher::StartBlockTask(FCacheBlock & Block)
```

AST с фрагментами · строки 1919–2033

```
1922 Операция — #define CHECK_REDUNDANT_READS (0)
1923 Ветка препроцессора — #if CHECK_REDUNDANT_READS
1924   Объявляет — static struct FRedundantReadTracker { TMap<int64, double> LastReadTime; int32 NumRedundant; FRedundantReadTracker() : NumRedundant(0) { } void CheckBlock(int64 Offset, int64 Size) { double NowTime = FPlatformTime::Seconds(); int64 StartBlock = Offset / PAK_CACHE_GRANULARITY; int64 LastBlock = (Offset + Size - 1) / PAK_CACHE_GRANULARITY; for (int64 CurBlock = StartBlock; CurBlock <= LastBlock; CurBlock++) { double LastTime = LastReadTime.FindRef(CurBlock); if (LastTime > 0.0 && NowTime - LastTime < 3.0) { NumRedundant++; FPlatformMisc::LowLevelOutputDebugStringf(TEXT("Redundant read at block %d, %6.1fms ago       (%d total redundant blocks)\r\n"), int32(CurBlock), 1000.0f * float(NowTime - LastTime), NumRedundant); } LastReadTime.Add(CurBlock, NowTime); } } } RedundantReadTracker;
1950   Ветка препроцессора — #else
1951     Объявляет — static struct FRedundantReadTracker { FORCEINLINE void CheckBlock(int64 Offset, int64 Size) { } } RedundantReadTracker;
1960 Объявляет — int32 IndexToFill = OpenTaskSlot();
1961 Если (IndexToFill < 0)
1963   Вызывает check(0)
1964   Завершает вызов без значения
1966 Объявляет — EAsyncIOPriorityAndFlags Priority = AIOP_Normal;
1967 Вызывает check(Block.Status == EBlockStatus::InFlight)
1968 Вызывает UE_LOGF(LogPakFile, VeryVerbose, "FPakReadRequest[%016llX, %016llX) StartBlockTask", Block.OffsetAndPakIndex, Block.OffsetAndPakIndex + Block.Size)
1969 Объявляет — uint16 PakIndex = GetRequestPakIndex(Block.OffsetAndPakIndex);
1970 Объявляет — FPakData& Pak = CachedPakData[PakIndex];
1971 Записывает в RequestsToLower[IndexToFill].BlockIndex значение Block.Index
1972 Записывает в RequestsToLower[IndexToFill].RequestSize значение Block.Size
1973 Записывает в RequestsToLower[IndexToFill].Memory значение nullptr
1974 Вызывает check(&CacheBlockAllocator.Get(RequestsToLower[IndexToFill].BlockIndex) == &Block)
1976 Ветка препроцессора — #if USE_PAK_PRECACHE && CSV_PROFILER_STATS
1977   Вызывает FPlatformAtomics::InterlockedAdd(&GPreCacheTotalLoaded, Block.Size)
1978   Вызывает FPlatformAtomics::InterlockedAdd(&GTotalLoaded, Block.Size)
1984 Объявляет — bool bDoCheck = true;
1985 Ветка препроцессора — #if PLATFORM_IOS
1986   Объявляет — static const int32 Range = 100;
1987   Объявляет — static const int32 Offset = 500;
1988   Объявляет — static int32 RandomCheckCount = FMath::Rand() % Range + Offset;
1989   Записывает в bDoCheck значение --RandomCheckCount <= 0
1990   Если (bDoCheck)
1992     Записывает в RandomCheckCount значение FMath::Rand() % Range + Offset
1995 Объявляет — FAsyncFileCallBack CallbackFromLower = [this, IndexToFill, bDoCheck](bool bWasCanceled, IAsyncReadRequest* Request) { if (bEnableSignatureChecks && bDoCheck) { StartSignatureCheck(bWasCanceled, Request, IndexToFill); } else { NewRequestsToLowerComplete(bWasCanceled, Request, IndexToFill); } };
2008 Записывает в RequestsToLower[IndexToFill].RequestHandle значение Pak.Handle->ReadRequest(GetRequestOffset(Block.OffsetAndPakIndex), Block.Size, Priority, &CallbackFromLower)
2009 Вызывает RedundantReadTracker.CheckBlock(GetRequestOffset(Block.OffsetAndPakIndex), Block.Size)
2011 Ветка препроцессора — #if CSV_PROFILER_STATS
2012   Объявляет — FJoinedOffsetAndPakIndex OldLastReadRequest = LastReadRequest;
2013   Записывает в LastReadRequest значение Block.OffsetAndPakIndex + Block.Size
2015   Если (OldLastReadRequest != Block.OffsetAndPakIndex)
2017     Если (GetRequestPakIndexLow(OldLastReadRequest) != GetRequestPakIndexLow(Block.OffsetAndPakIndex))
2019       Операция — GPreCacheBadSeeks++
2021     Иначе
2023       Операция — GPreCacheSeeks++
2026   Иначе
2028     Операция — GPreCacheContiguousReads++
2031 Операция — Loads++
2032 Обновляет LoadSize операцией += с Block.Size
```

<a id="sym-1509622"></a>

## FPakPrecacher::StartBlockTask::FRedundantReadTracker::FRedundantReadTracker

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 1928 · function

```
FPakPrecacher::StartBlockTask::FRedundantReadTracker::FRedundantReadTracker()
```

AST · строки 1928–1931

```
1929 Инициализирует — : NumRedundant(0)
1930 Пустое тело функции.
```

<a id="sym-1509623"></a>

## FPakPrecacher::StartBlockTask::FRedundantReadTracker::CheckBlock

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 1933 · function

```
void FPakPrecacher::StartBlockTask::FRedundantReadTracker::CheckBlock(int64 Offset,int64 Size)
```

AST · строки 1933–1948

```
1935 Объявляет — double NowTime = FPlatformTime::Seconds();
1936 Объявляет — int64 StartBlock = Offset / PAK_CACHE_GRANULARITY;
1937 Объявляет — int64 LastBlock = (Offset + Size - 1) / PAK_CACHE_GRANULARITY;
1938 Цикл — for (int64 CurBlock = StartBlock; CurBlock <= LastBlock; CurBlock++)
1940   Объявляет — double LastTime = LastReadTime.FindRef(CurBlock);
1941   Если (LastTime > 0.0 && NowTime - LastTime < 3.0)
1943     Операция — NumRedundant++
1944     Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("Redundant read at block %d, %6.1fms ago       (%d total redundant blocks)\r\n"), int32(CurBlock), 1000.0f * float(NowTime - LastTime), NumRedundant)
1946   Вызывает LastReadTime.Add(CurBlock, NowTime)
```

<a id="sym-1509624"></a>

## FPakPrecacher::StartBlockTask::__anon358910c80d02

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 1997 · function

```
FPakPrecacher::StartBlockTask::__anon358910c80d02(bool bWasCanceled, IAsyncReadRequest* Request)
```

Лямбда AST · строки 1997–2006

```
1996 Захват лямбды — [this, IndexToFill, bDoCheck]
1998 Если (bEnableSignatureChecks && bDoCheck)
2000   Вызывает StartSignatureCheck(bWasCanceled, Request, IndexToFill)
2002 Иначе
2004   Вызывает NewRequestsToLowerComplete(bWasCanceled, Request, IndexToFill)
```

<a id="sym-1509625"></a>

## FPakPrecacher::CompleteRequest

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 2035 · function

```
void FPakPrecacher::CompleteRequest(bool bWasCanceled,uint8 * Memory,TIntervalTreeIndex BlockIndex)
```

AST · строки 2035–2129

```
2037 Объявляет — FCacheBlock& Block = CacheBlockAllocator.Get(BlockIndex);
2038 Объявляет — uint16 PakIndex = GetRequestPakIndex(Block.OffsetAndPakIndex);
2039 Объявляет — int64 Offset = GetRequestOffset(Block.OffsetAndPakIndex);
2040 Объявляет — FPakData& Pak = CachedPakData[PakIndex];
2041 Вызывает check(!Block.Memory && Block.Size)
2042 Вызывает check(!bWasCanceled)
2044 Если (!RemoveFromIntervalTree<FCacheBlock>(&Pak.CacheBlocks[(int32)EBlockStatus::InFlight], CacheBlockAllocator, Block.Index, Pak.StartShift, Pak.MaxShift))
2046   Вызывает check(0)
2049 Если (Block.InRequestRefCount == 0 || bWasCanceled)
2051   Вызывает check(Block.Size > 0)
2052   Вызывает FMemory::Free(Memory)
2053   Вызывает UE_LOGF(LogPakFile, VeryVerbose, "FPakReadRequest[%016llX, %016llX) Cancelled", Block.OffsetAndPakIndex, Block.OffsetAndPakIndex + Block.Size)
2054   Вызывает ClearBlock(Block)
2056 Иначе
2058   Записывает в Block.Memory значение Memory
2059   Вызывает check(Block.Memory && Block.Size)
2060   Обновляет BlockMemory операцией += с Block.Size
2061   Вызывает check(BlockMemory > 0)
2062   Вызывает check(Block.Size > 0)
2063   Вызывает INC_MEMORY_STAT_BY(STAT_PakCacheMem, Block.Size)
2065   Если (BlockMemory > BlockMemoryHighWater)
2067     Записывает в BlockMemoryHighWater значение BlockMemory
2068     Вызывает SET_MEMORY_STAT(STAT_PakCacheHighWater, BlockMemoryHighWater)
2070     Ветка препроцессора — #if 1
2071       Объявляет — static int64 LastPrint = 0;
2072       Если (BlockMemoryHighWater / 1024 / 1024 / 16 != LastPrint)
2074         Записывает в LastPrint значение BlockMemoryHighWater / 1024 / 1024 / 16
2076         Вызывает UE_LOGF(LogPakFile, Log, "Precache HighWater %dMB\r\n", int32(LastPrint * 16))
2080   Записывает в Block.Status значение EBlockStatus::Complete
2081   Вызывает AddToIntervalTree<FCacheBlock>( &Pak.CacheBlocks[(int32)EBlockStatus::Complete], CacheBlockAllocator, Block.Index, Pak.StartShift, Pak.MaxShift )
2088   Объявляет — TArray<TIntervalTreeIndex> Completeds;
2089   Цикл — for (int32 Priority = AIOP_MAX;; Priority--)
2091     Если (Pak.InRequests[Priority][(int32)EInRequestStatus::InFlight] != IntervalTreeInvalidIndex)
2093       Вызывает MaybeRemoveOverlappingNodesInIntervalTree<FPakInRequest>( &Pak.InRequests[Priority][(int32)EInRequestStatus::InFlight], InRequestAllocator, uint64(Offset), uint64(Offset + Block.Size - 1), 0, Pak.MaxNode, Pak.StartShift, Pak.MaxShift, [this, &Completeds](TIntervalTreeIndex RequestIndex) -> bool { if (FirstUnfilledBlockForRequest(RequestIndex) == MAX_uint64) { InRequestAllocator.Get(RequestIndex).Next = IntervalTreeInvalidIndex; Completeds.Add(RequestIndex); return true; } return false; } )
2114     Если (Priority == AIOP_MIN)
2116       Выходит из ближайшего цикла или switch — break;
2119   Перебор — for (TIntervalTreeIndex Comp : Completeds)
2121     Объявляет — FPakInRequest& CompReq = InRequestAllocator.Get(Comp);
2122     Записывает в CompReq.Status значение EInRequestStatus::Complete
2123     Вызывает AddToIntervalTree(&Pak.InRequests[CompReq.GetPriority()][(int32)EInRequestStatus::Complete], InRequestAllocator, Comp, Pak.StartShift, Pak.MaxShift)
2124     Вызывает NotifyComplete(Comp)
2128 Вызывает TrimCache()
```

<a id="sym-1509626"></a>

## FPakPrecacher::CompleteRequest::__anon358910c80e02

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 2103 · function

```
bool FPakPrecacher::CompleteRequest::__anon358910c80e02(TIntervalTreeIndex RequestIndex)
```

Лямбда AST · строки 2103–2111

```
2102 Захват лямбды — [this, &Completeds]
2104 Если (FirstUnfilledBlockForRequest(RequestIndex) == MAX_uint64)
2106   Записывает в InRequestAllocator.Get(RequestIndex).Next значение IntervalTreeInvalidIndex
2107   Вызывает Completeds.Add(RequestIndex)
2108   Возвращает true
2110 Возвращает false
```

<a id="sym-1509627"></a>

## FPakPrecacher::StartNextRequest

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 2131 · function

```
bool FPakPrecacher::StartNextRequest()
```

AST · строки 2131–2138

```
2133 Если (CanStartAnotherTask())
2135   Возвращает AddNewBlock()
2137 Возвращает false
```

<a id="sym-1509628"></a>

## FPakPrecacher::GetCompletedRequestData

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 2140 · function

```
bool FPakPrecacher::GetCompletedRequestData(FPakInRequest & DoneRequest,uint8 * Result)
```

AST · строки 2140–2218

```
2143 Вызывает check(DoneRequest.Status == EInRequestStatus::Complete)
2144 Объявляет — uint16 PakIndex = GetRequestPakIndex(DoneRequest.OffsetAndPakIndex);
2145 Объявляет — int64 Offset = GetRequestOffset(DoneRequest.OffsetAndPakIndex);
2146 Объявляет — int64 Size = DoneRequest.Size;
2148 Объявляет — FPakData& Pak = CachedPakData[PakIndex];
2149 Вызывает check(Offset + DoneRequest.Size <= Pak.TotalSize && DoneRequest.Size > 0 && DoneRequest.GetPriority() >= AIOP_MIN && DoneRequest.GetPriority() <= AIOP_MAX && DoneRequest.Status == EInRequestStatus::Complete)
2151 Объявляет — int64 BytesCopied = 0;
2153 Ветка препроцессора — #if 0 // this path removes the block in one pass, however, this is not what we want because it wrecks precaching, if we change back GetCompletedRequest needs to maybe start a new request and the logic of the IAsyncFile read needs to change
2154   Вызывает MaybeRemoveOverlappingNodesInIntervalTree<FCacheBlock>( &Pak.CacheBlocks[(int32)EBlockStatus::Complete], CacheBlockAllocator, Offset, Offset + Size - 1, 0, Pak.MaxNode, Pak.StartShift, Pak.MaxShift, [this, Offset, Size, &BytesCopied, Result, &Pak](TIntervalTreeIndex BlockIndex) -> bool { FCacheBlock &Block = CacheBlockAllocator.Get(BlockIndex); int64 BlockOffset = GetRequestOffset(Block.OffsetAndPakIndex); check(Block.Memory && Block.Size && BlockOffset >= 0 && BlockOffset + Block.Size <= Pak.TotalSize); int64 OverlapStart = FMath::Max(Offset, BlockOffset); int64 OverlapEnd = FMath::Min(Offset + Size, BlockOffset + Block.Size); check(OverlapEnd > OverlapStart); BytesCopied += OverlapEnd - OverlapStart; FMemory::Memcpy(Result + OverlapStart - Offset, Block.Memory + OverlapStart - BlockOffset, OverlapEnd - OverlapStart); check(Block.InRequestRefCount); if (!--Block.InRequestRefCount) { ClearBlock(Block); return true; } return false; } )
2184   Если (!RemoveFromIntervalTree<FPakInRequest>(&Pak.InRequests[DoneRequest.GetPriority()][(int32)EInRequestStatus::Complete], InRequestAllocator, DoneRequest.Index, Pak.StartShift, Pak.MaxShift))
2186     Вызывает check(0)
2188   Вызывает ClearRequest(DoneRequest)
2189   Ветка препроцессора — #else
2190     Вызывает OverlappingNodesInIntervalTree<FCacheBlock>( Pak.CacheBlocks[(int32)EBlockStatus::Complete], CacheBlockAllocator, Offset, Offset + Size - 1, 0, Pak.MaxNode, Pak.StartShift, Pak.MaxShift, [this, Offset, Size, &BytesCopied, Result, &Pak](TIntervalTreeIndex BlockIndex) -> bool { FCacheBlock &Block = CacheBlockAllocator.Get(BlockIndex); int64 BlockOffset = GetRequestOffset(Block.OffsetAndPakIndex); check(Block.Memory && Block.Size && BlockOffset >= 0 && BlockOffset + Block.Size <= Pak.TotalSize); int64 OverlapStart = FMath::Max(Offset, BlockOffset); int64 OverlapEnd = FMath::Min(Offset + Size, BlockOffset + Block.Size); check(OverlapEnd > OverlapStart); BytesCopied += OverlapEnd - OverlapStart; FMemory::Memcpy(Result + OverlapStart - Offset, Block.Memory + OverlapStart - BlockOffset, OverlapEnd - OverlapStart); return true; } )
2214 Вызывает check(BytesCopied == Size)
2217 Возвращает true
```

<a id="sym-1509629"></a>

## FPakPrecacher::GetCompletedRequestData::__anon358910c80f02

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 2200 · function

```
bool FPakPrecacher::GetCompletedRequestData::__anon358910c80f02(TIntervalTreeIndex BlockIndex)
```

Лямбда AST · строки 2200–2211

```
2199 Захват лямбды — [this, Offset, Size, &BytesCopied, Result, &Pak]
2201 Объявляет — FCacheBlock &Block = CacheBlockAllocator.Get(BlockIndex);
2202 Объявляет — int64 BlockOffset = GetRequestOffset(Block.OffsetAndPakIndex);
2203 Вызывает check(Block.Memory && Block.Size && BlockOffset >= 0 && BlockOffset + Block.Size <= Pak.TotalSize)
2205 Объявляет — int64 OverlapStart = FMath::Max(Offset, BlockOffset);
2206 Объявляет — int64 OverlapEnd = FMath::Min(Offset + Size, BlockOffset + Block.Size);
2207 Вызывает check(OverlapEnd > OverlapStart)
2208 Обновляет BytesCopied операцией += с OverlapEnd - OverlapStart
2209 Вызывает FMemory::Memcpy(Result + OverlapStart - Offset, Block.Memory + OverlapStart - BlockOffset, OverlapEnd - OverlapStart)
2210 Возвращает true
```

<a id="sym-1509630"></a>

## FPakPrecacher::NewRequestsToLowerComplete

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 2224 · function

```
void FPakPrecacher::NewRequestsToLowerComplete(bool bWasCanceled,IAsyncReadRequest * Request,int32 Index)
```

AST · строки 2224–2242

```
2226 Вызывает LLM_SCOPE_BYNAME(TEXT("FileSystem/PakFile"))
2227 Вызывает ClearOldBlockTasks()
2229 Объявляет — FScopeLock Lock(&CachedFilesScopeLock);
2230 Записывает в RequestsToLower[Index].RequestHandle значение Request
2231 Операция — NotifyRecursion++
2232 Если (!RequestsToLower[Index].Memory)
2234   Записывает в RequestsToLower[Index].Memory значение Request->GetReadResults()
2236 Вызывает CompleteRequest(bWasCanceled, RequestsToLower[Index].Memory, RequestsToLower[Index].BlockIndex)
2237 Записывает в RequestsToLower[Index].RequestHandle значение nullptr
2238 Вызывает RequestsToDelete.Add(Request)
2239 Записывает в RequestsToLower[Index].BlockIndex значение IntervalTreeInvalidIndex
2240 Вызывает StartNextRequest()
2241 Операция — NotifyRecursion--
```

<a id="sym-1509631"></a>

## FPakPrecacher::QueueRequest

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 2244 · function

```
bool FPakPrecacher::QueueRequest(IPakRequestor * Owner,FPakFile * InActualPakFile,FName File,int64 PakFileSize,int64 Offset,int64 Size,EAsyncIOPriorityAndFlags PriorityAndFlags)
```

AST с фрагментами · строки 2244–2298

```
2246 Вызывает CSV_SCOPED_TIMING_STAT(FileIOVerbose, PakPrecacherQueueRequest)
2247 Вызывает check(Owner && File != NAME_None && Size > 0 && Offset >= 0 && Offset < PakFileSize && (PriorityAndFlags&AIOP_PRIORITY_MASK) >= AIOP_MIN && (PriorityAndFlags&AIOP_PRIORITY_MASK) <= AIOP_MAX)
2248 Объявляет — FScopeLock Lock(&CachedFilesScopeLock);
2249 Объявляет — uint16* PakIndexPtr = RegisterPakFile(InActualPakFile, File, PakFileSize);
2250 Если (PakIndexPtr == nullptr)
2252   Возвращает false
2256 Операция — ++NotifyRecursion
2257 Операция — ON_SCOPE_EXIT{ --NotifyRecursion; }
2259 Объявляет — uint16 PakIndex = *PakIndexPtr;
2260 Объявляет — FPakData& Pak = CachedPakData[PakIndex];
2261 Вызывает check(Pak.Name == File && Pak.TotalSize == PakFileSize && Pak.Handle)
2263 Объявляет — TIntervalTreeIndex RequestIndex = InRequestAllocator.Alloc();
2264 Объявляет — FPakInRequest& Request = InRequestAllocator.Get(RequestIndex);
2265 Объявляет — FJoinedOffsetAndPakIndex RequestOffsetAndPakIndex = MakeJoinedRequest(PakIndex, Offset);
2266 Записывает в Request.OffsetAndPakIndex значение RequestOffsetAndPakIndex
2267 Записывает в Request.Size значение Size
2268 Записывает в Request.PriorityAndFlags значение PriorityAndFlags
2269 Записывает в Request.Status значение EInRequestStatus::Waiting
2270 Записывает в Request.Owner значение Owner
2271 Записывает в Request.UniqueID значение NextUniqueID++
2272 Записывает в Request.Index значение RequestIndex
2273 Вызывает check(Request.Next == IntervalTreeInvalidIndex)
2274 Записывает в Owner->OffsetAndPakIndex значение Request.OffsetAndPakIndex
2275 Записывает в Owner->UniqueID значение Request.UniqueID
2276 Записывает в Owner->InRequestIndex значение RequestIndex
2277 Вызывает check(!OutstandingRequests.Contains(Request.UniqueID))
2278 Вызывает OutstandingRequests.Add(Request.UniqueID, RequestIndex)
2279 Вызывает RequestCounter.Increment()
2281 Если (AddRequest(Request, RequestIndex))
2283   Ветка препроцессора — #if USE_PAK_PRECACHE && CSV_PROFILER_STATS
2284     Вызывает FPlatformAtomics::InterlockedIncrement(&GPreCacheHotBlocksCount)
2286   Вызывает UE_LOGF(LogPakFile, VeryVerbose, "FPakReadRequest[%016llX, %016llX) QueueRequest HOT", RequestOffsetAndPakIndex, RequestOffsetAndPakIndex + Request.Size)
2288 Иначе
2290   Ветка препроцессора — #if USE_PAK_PRECACHE && CSV_PROFILER_STATS
2291     Вызывает FPlatformAtomics::InterlockedIncrement(&GPreCacheColdBlocksCount)
2293   Вызывает UE_LOGF(LogPakFile, VeryVerbose, "FPakReadRequest[%016llX, %016llX) QueueRequest COLD", RequestOffsetAndPakIndex, RequestOffsetAndPakIndex + Request.Size)
2296 Вызывает TrimCache()
2297 Возвращает true
```

<a id="sym-1509632"></a>

## FPakPrecacher::SetAsyncMinimumPriority

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 2300 · function

```
void FPakPrecacher::SetAsyncMinimumPriority(EAsyncIOPriorityAndFlags NewPriority)
```

AST · строки 2300–2320

```
2302 Объявляет — bool bStartNewRequests = false;
2304 Объявляет — FScopeLock Lock(&SetAsyncMinimumPriorityScopeLock);
2305 Если (AsyncMinPriority != NewPriority)
2307   Если (NewPriority < AsyncMinPriority)
2309     Записывает в bStartNewRequests значение true
2311   Записывает в AsyncMinPriority значение NewPriority
2315 Если (bStartNewRequests)
2317   Объявляет — FScopeLock Lock(&CachedFilesScopeLock);
2318   Вызывает StartNextRequest()
```

<a id="sym-1509633"></a>

## FPakPrecacher::GetCompletedRequest

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 2322 · function

```
bool FPakPrecacher::GetCompletedRequest(IPakRequestor * Owner,uint8 * UserSuppliedMemory)
```

AST · строки 2322–2337

```
2324 Вызывает check(Owner)
2325 Вызывает ClearOldBlockTasks()
2327 Объявляет — FScopeLock Lock(&CachedFilesScopeLock);
2328 Объявляет — TIntervalTreeIndex RequestIndex = OutstandingRequests.FindRef(Owner->UniqueID);
2329 Операция — static_assert(IntervalTreeInvalidIndex == 0, "FindRef will return 0 for something not found");
2330 Если (RequestIndex)
2332   Объявляет — FPakInRequest& Request = InRequestAllocator.Get(RequestIndex);
2333   Вызывает check(Owner == Request.Owner && Request.Status == EInRequestStatus::Complete && Request.UniqueID == Request.Owner->UniqueID && RequestIndex == Request.Owner->InRequestIndex && Request.OffsetAndPakIndex == Request.Owner->OffsetAndPakIndex)
2334   Возвращает GetCompletedRequestData(Request, UserSuppliedMemory)
2336 Возвращает false
```

<a id="sym-1509634"></a>

## FPakPrecacher::CancelRequest

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 2339 · function

```
void FPakPrecacher::CancelRequest(IPakRequestor * Owner)
```

AST · строки 2339–2354

```
2341 Вызывает check(Owner)
2342 Вызывает ClearOldBlockTasks()
2344 Объявляет — FScopeLock Lock(&CachedFilesScopeLock);
2345 Объявляет — TIntervalTreeIndex RequestIndex = OutstandingRequests.FindRef(Owner->UniqueID);
2346 Операция — static_assert(IntervalTreeInvalidIndex == 0, "FindRef will return 0 for something not found");
2347 Если (RequestIndex)
2349   Объявляет — FPakInRequest& Request = InRequestAllocator.Get(RequestIndex);
2350   Вызывает check(Owner == Request.Owner && Request.UniqueID == Request.Owner->UniqueID && RequestIndex == Request.Owner->InRequestIndex && Request.OffsetAndPakIndex == Request.Owner->OffsetAndPakIndex)
2351   Вызывает RemoveRequest(RequestIndex)
2353 Вызывает StartNextRequest()
```

<a id="sym-1509635"></a>

## FPakPrecacher::IsProbablyIdle

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 2356 · function

```
bool FPakPrecacher::IsProbablyIdle()
```

AST · строки 2356–2360

```
2358 Объявляет — FScopeLock Lock(&CachedFilesScopeLock);
2359 Возвращает !HasRequestsAtStatus(EInRequestStatus::Waiting) && !HasRequestsAtStatus(EInRequestStatus::InFlight)
```

<a id="sym-1509636"></a>

## FPakPrecacher::Unmount

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 2362 · function

```
void FPakPrecacher::Unmount(FName PakFile,FPakFile * UnmountedPak)
```

AST · строки 2362–2513

```
2364 Объявляет — FScopeLock Lock(&CachedFilesScopeLock);
2366 Цикл — for (TMap<FPakFile*, uint16>::TIterator It(CachedPaks); It; ++It)
2368   Если ( It->Key->GetFilenameName() == PakFile )
2370     Объявляет — uint16 PakIndex = It->Value;
2371     Вызывает TrimCache(true)
2372     Объявляет — FPakData& Pak = CachedPakData[PakIndex];
2373     Объявляет — int64 Offset = MakeJoinedRequest(PakIndex, 0);
2375     Объявляет — bool bHasOutstandingRequests = false;
2377     Вызывает OverlappingNodesInIntervalTree<FCacheBlock>( Pak.CacheBlocks[(int32)EBlockStatus::Complete], CacheBlockAllocator, 0, Offset + Pak.TotalSize - 1, 0, Pak.MaxNode, Pak.StartShift, Pak.MaxShift, [&bHasOutstandingRequests](TIntervalTreeIndex BlockIndex) -> bool { check(!"Pak cannot be unmounted with outstanding requests"); bHasOutstandingRequests = true; return false; } )
2393     Вызывает OverlappingNodesInIntervalTree<FCacheBlock>( Pak.CacheBlocks[(int32)EBlockStatus::InFlight], CacheBlockAllocator, 0, Offset + Pak.TotalSize - 1, 0, Pak.MaxNode, Pak.StartShift, Pak.MaxShift, [&bHasOutstandingRequests](TIntervalTreeIndex BlockIndex) -> bool { check(!"Pak cannot be unmounted with outstanding requests"); bHasOutstandingRequests = true; return false; } )
2409     Цикл — for (int32 Priority = AIOP_MAX;; Priority--)
2411       Вызывает OverlappingNodesInIntervalTree<FPakInRequest>( Pak.InRequests[Priority][(int32)EInRequestStatus::InFlight], InRequestAllocator, 0, Offset + Pak.TotalSize - 1, 0, Pak.MaxNode, Pak.StartShift, Pak.MaxShift, [&bHasOutstandingRequests](TIntervalTreeIndex BlockIndex) -> bool { check(!"Pak cannot be unmounted with outstanding requests"); bHasOutstandingRequests = true; return false; } )
2427       Вызывает OverlappingNodesInIntervalTree<FPakInRequest>( Pak.InRequests[Priority][(int32)EInRequestStatus::Complete], InRequestAllocator, 0, Offset + Pak.TotalSize - 1, 0, Pak.MaxNode, Pak.StartShift, Pak.MaxShift, [&bHasOutstandingRequests](TIntervalTreeIndex BlockIndex) -> bool { check(!"Pak cannot be unmounted with outstanding requests"); bHasOutstandingRequests = true; return false; } )
2443       Вызывает OverlappingNodesInIntervalTree<FPakInRequest>( Pak.InRequests[Priority][(int32)EInRequestStatus::Waiting], InRequestAllocator, 0, Offset + Pak.TotalSize - 1, 0, Pak.MaxNode, Pak.StartShift, Pak.MaxShift, [&bHasOutstandingRequests](TIntervalTreeIndex BlockIndex) -> bool { check(!"Pak cannot be unmounted with outstanding requests"); bHasOutstandingRequests = true; return false; } )
2459       Если (Priority == AIOP_MIN)
2461         Выходит из ближайшего цикла или switch — break;
2464     Если (!bHasOutstandingRequests)
2466       Вызывает UE_LOGF(LogPakFile, Log, "Pak file %ls removed from pak precacher.", *PakFile.ToString())
2467       Если (Pak.ActualPakFile != UnmountedPak)
2469         Если (UnmountedPak)
2471           Вызывает UE_LOGF(LogPakFile, Warning, "FPakPrecacher::Unmount found multiple PakFiles with the name %ls. Unmounting all of them.", *PakFile.ToString())
2473         Вызывает Pak.ActualPakFile->SetIsMounted(false)
2476       Вызывает It.RemoveCurrent()
2477       Вызывает check(Pak.Handle)
2478       Операция — delete Pak.Handle
2479       Записывает в Pak.Handle значение nullptr
2480       Записывает в Pak.ActualPakFile значение nullptr
2481       Объявляет — int32 NumToTrim = 0;
2482       Цикл — for (int32 Index = CachedPakData.Num() - 1; Index >= 0; Index--)
2484         Если (!CachedPakData[Index].Handle)
2486           Операция — NumToTrim++
2488         Иначе
2490           Выходит из ближайшего цикла или switch — break;
2493       Если (NumToTrim)
2495         Вызывает CachedPakData.RemoveAt(CachedPakData.Num() - NumToTrim, NumToTrim)
2496         Записывает в LastReadRequest значение 0
2499     Иначе
2501       Вызывает UE_LOGF(LogPakFile, Log, "Pak file %ls was NOT removed from pak precacher because it had outstanding requests.", *PakFile.ToString())
2509 Если (UnmountedPak)
2511   Вызывает UnmountedPak->SetIsMounted(false)
```

<a id="sym-1509637"></a>

## FPakPrecacher::Unmount::__anon358910c81002

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 2387 · function

```
bool FPakPrecacher::Unmount::__anon358910c81002(TIntervalTreeIndex BlockIndex)
```

Лямбда AST · строки 2387–2391

```
2386 Захват лямбды — [&bHasOutstandingRequests]
2388 Вызывает check(!"Pak cannot be unmounted with outstanding requests")
2389 Записывает в bHasOutstandingRequests значение true
2390 Возвращает false
```

<a id="sym-1509638"></a>

## FPakPrecacher::Unmount::__anon358910c81102

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 2403 · function

```
bool FPakPrecacher::Unmount::__anon358910c81102(TIntervalTreeIndex BlockIndex)
```

Лямбда AST · строки 2403–2407

```
2402 Захват лямбды — [&bHasOutstandingRequests]
2404 Вызывает check(!"Pak cannot be unmounted with outstanding requests")
2405 Записывает в bHasOutstandingRequests значение true
2406 Возвращает false
```

<a id="sym-1509639"></a>

## FPakPrecacher::Unmount::__anon358910c81202

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 2421 · function

```
bool FPakPrecacher::Unmount::__anon358910c81202(TIntervalTreeIndex BlockIndex)
```

Лямбда AST · строки 2421–2425

```
2420 Захват лямбды — [&bHasOutstandingRequests]
2422 Вызывает check(!"Pak cannot be unmounted with outstanding requests")
2423 Записывает в bHasOutstandingRequests значение true
2424 Возвращает false
```

<a id="sym-1509640"></a>

## FPakPrecacher::Unmount::__anon358910c81302

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 2437 · function

```
bool FPakPrecacher::Unmount::__anon358910c81302(TIntervalTreeIndex BlockIndex)
```

Лямбда AST · строки 2437–2441

```
2436 Захват лямбды — [&bHasOutstandingRequests]
2438 Вызывает check(!"Pak cannot be unmounted with outstanding requests")
2439 Записывает в bHasOutstandingRequests значение true
2440 Возвращает false
```

<a id="sym-1509641"></a>

## FPakPrecacher::Unmount::__anon358910c81402

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 2453 · function

```
bool FPakPrecacher::Unmount::__anon358910c81402(TIntervalTreeIndex BlockIndex)
```

Лямбда AST · строки 2453–2457

```
2452 Захват лямбды — [&bHasOutstandingRequests]
2454 Вызывает check(!"Pak cannot be unmounted with outstanding requests")
2455 Записывает в bHasOutstandingRequests значение true
2456 Возвращает false
```

<a id="sym-1509642"></a>

## FPakPrecacher::GetLoadSize

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 2517 · function

```
uint64 FPakPrecacher::GetLoadSize()
```

AST · строки 2517–2520

```
2519 Возвращает LoadSize
```

<a id="sym-1509643"></a>

## FPakPrecacher::GetLoads

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 2521 · function

```
uint32 FPakPrecacher::GetLoads()
```

AST · строки 2521–2524

```
2523 Возвращает Loads
```

<a id="sym-1509644"></a>

## FPakPrecacher::GetFrees

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 2525 · function

```
uint32 FPakPrecacher::GetFrees()
```

AST · строки 2525–2528

```
2527 Возвращает Frees
```

<a id="sym-1509645"></a>

## FPakPrecacher::DumpBlocks

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 2530 · function

```
void FPakPrecacher::DumpBlocks()
```

AST · строки 2530–2548

```
2532 Цикл с условием — while (!FPakPrecacher::Get().IsProbablyIdle())
2534   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_WaitDumpBlocks)
2535   Вызывает FPlatformProcess::SleepNoStats(0.001f)
2537 Объявляет — FScopeLock Lock(&CachedFilesScopeLock);
2538 Объявляет — bool bDone = !HasRequestsAtStatus(EInRequestStatus::Waiting) && !HasRequestsAtStatus(EInRequestStatus::InFlight) && !HasRequestsAtStatus(EInRequestStatus::Complete);
2540 Если (!bDone)
2542   Вызывает UE_LOGF(LogPakFile, Log, "PakCache has outstanding requests with %llu total memory.", BlockMemory)
2544 Иначе
2546   Вызывает UE_LOGF(LogPakFile, Log, "PakCache has no outstanding requests with %llu total memory.", BlockMemory)
```

<a id="sym-1509646"></a>

## WaitPrecache

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 2551 · function

```
void WaitPrecache(const TArray<FString> & Args)
```

AST · строки 2551–2571

```
2553 Объявляет — uint32 Frees = FPakPrecacher::Get().GetFrees();
2554 Объявляет — uint32 Loads = FPakPrecacher::Get().GetLoads();
2555 Объявляет — uint64 LoadSize = FPakPrecacher::Get().GetLoadSize();
2557 Объявляет — double StartTime = FPlatformTime::Seconds();
2559 Цикл с условием — while (!FPakPrecacher::Get().IsProbablyIdle())
2561   Вызывает check(Frees == FPakPrecacher::Get().GetFrees())
2562   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_WaitPrecache)
2563   Вызывает FPlatformProcess::SleepNoStats(0.001f)
2565 Записывает в Loads значение FPakPrecacher::Get().GetLoads() - Loads
2566 Записывает в LoadSize значение FPakPrecacher::Get().GetLoadSize() - LoadSize
2567 Объявляет — float TimeSpent = FloatCastChecked<float>(FPlatformTime::Seconds() - StartTime, UE::LWC::DefaultFloatPrecision);
2568 Объявляет — float LoadSizeMB = float(LoadSize) / (1024.0f * 1024.0f);
2569 Объявляет — float MBs = LoadSizeMB / TimeSpent;
2570 Вызывает UE_LOGF(LogPakFile, Log, "Loaded %4d blocks (align %4dKB) totalling %7.2fMB in %4.2fs   = %6.2fMB/s", Loads, PAK_CACHE_GRANULARITY / 1024, LoadSizeMB, TimeSpent, MBs)
```

<a id="sym-1509647"></a>

## DumpBlocks

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 2579 · function

```
void DumpBlocks(const TArray<FString> & Args)
```

AST · строки 2579–2582

```
2581 Вызывает FPakPrecacher::Get().DumpBlocks()
```

<a id="sym-1509648"></a>

## FCachedAsyncBlock::FCachedAsyncBlock

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 2640 · function

```
FCachedAsyncBlock::FCachedAsyncBlock()
```

AST · строки 2640–2653

```
2641 Инициализирует — : RawRequest(0) , Raw(nullptr) , Processed(nullptr) , RawSize(0) , DecompressionRawSize(0) , ProcessedSize(0) , RefCount(0) , BlockIndex(-1) , bInFlight(false) , bCPUWorkIsComplete(false) , bCancelledBlock(false)
2652 Пустое тело функции.
```

<a id="sym-1509649"></a>

## FPakReadRequestBase::FPakReadRequestBase

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 2672 · function

```
FPakReadRequestBase::FPakReadRequestBase(FName InPakFile,int64 PakFileSize,FAsyncFileCallBack * CompleteCallback,int64 InOffset,int64 InBytesToRead,EAsyncIOPriorityAndFlags InPriorityAndFlags,uint8 * UserSuppliedMemory,bool bInInternalRequest=false,FCachedAsyncBlock * InBlockPtr=nullptr)
```

AST · строки 2672–2684

```
2673 Инициализирует — : IAsyncReadRequest(CompleteCallback, false, UserSuppliedMemory) , Offset(InOffset) , BytesToRead(InBytesToRead) , WaitEvent(nullptr) , BlockPtr(InBlockPtr) , PanicPakFile(InPakFile) , PriorityAndFlags(InPriorityAndFlags) , bRequestOutstanding(true) , bNeedsRemoval(true) , bInternalRequest(bInInternalRequest)
2683 Пустое тело функции.
```

<a id="sym-1509650"></a>

## FPakReadRequestBase::~FPakReadRequestBase

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 2686 · function

```
FPakReadRequestBase::~FPakReadRequestBase()
```

AST · строки 2686–2700

```
2688 Если (bNeedsRemoval)
2690   Вызывает FPakPrecacher::Get().CancelRequest(this)
2692 Если (Memory && !bUserSuppliedMemory)
2695   Вызывает check(BytesToRead > 0)
2696   Вызывает DEC_MEMORY_STAT_BY(STAT_AsyncFileMemory, BytesToRead)
2697   Вызывает FMemory::Free(Memory)
2699 Записывает в Memory значение nullptr
```

<a id="sym-1509651"></a>

## FPakReadRequestBase::WaitCompletionImpl

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 2704 · function

```
void FPakReadRequestBase::WaitCompletionImpl(float TimeLimitSeconds)
```

AST · строки 2704–2729

```
2707 Объявляет — FScopeLock Lock(&FPakReadRequestEvent);
2708 Если (bRequestOutstanding)
2710   Вызывает check(!WaitEvent)
2711   Записывает в WaitEvent значение FPlatformProcess::GetSynchEventFromPool(true)
2714 Если (WaitEvent)
2716   Если (TimeLimitSeconds == 0.0f)
2718     Вызывает WaitEvent->Wait()
2719     Вызывает check(!bRequestOutstanding)
2721   Иначе
2723     Вызывает WaitEvent->Wait(static_cast<uint32>(TimeLimitSeconds * 1000.0f))
2725   Объявляет — FScopeLock Lock(&FPakReadRequestEvent);
2726   Вызывает FPlatformProcess::ReturnSynchEventToPool(WaitEvent)
2727   Записывает в WaitEvent значение nullptr
```

<a id="sym-1509652"></a>

## FPakReadRequestBase::CancelImpl

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 2730 · function

```
void FPakReadRequestBase::CancelImpl()
```

AST · строки 2730–2740

```
2732 Вызывает check(!WaitEvent)
2733 Вызывает FPakPrecacher::Get().CancelRequest(this)
2734 Записывает в bNeedsRemoval значение false
2735 Если (bRequestOutstanding)
2737   Записывает в bRequestOutstanding значение false
2738   Вызывает SetComplete()
```

<a id="sym-1509653"></a>

## FPakReadRequestBase::ReleaseMemoryOwnershipImpl

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 2742 · function

```
void FPakReadRequestBase::ReleaseMemoryOwnershipImpl()
```

Передаёт управление DEC_MEMORY_STAT_BY с аргументами STAT_AsyncFileMemory, BytesToRead. Сам вызов записан как отдельная инструкция.

AST · строки 2742–2745

```
2744 Вызывает DEC_MEMORY_STAT_BY(STAT_AsyncFileMemory, BytesToRead)
```

<a id="sym-1509654"></a>

## FPakReadRequestBase::GetBlock

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 2747 · function

```
FCachedAsyncBlock & FPakReadRequestBase::GetBlock()
```

Границы Ctags · строки 2747–2751

```
2749 Вызывает check(bInternalRequest && BlockPtr)
2750 Возвращает *BlockPtr
```

<a id="sym-1509655"></a>

## FPakReadRequest::FPakReadRequest

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 2758 · function

```
FPakReadRequest::FPakReadRequest(FPakFile * InActualPakFile,FName InPakFile,int64 PakFileSize,FAsyncFileCallBack * CompleteCallback,int64 InOffset,int64 InBytesToRead,EAsyncIOPriorityAndFlags InPriorityAndFlags,uint8 * UserSuppliedMemory,bool bInInternalRequest=false,FCachedAsyncBlock * InBlockPtr=nullptr)
```

AST · строки 2758–2769

```
2759 Инициализирует — : FPakReadRequestBase(InPakFile, PakFileSize, CompleteCallback, InOffset, InBytesToRead, InPriorityAndFlags, UserSuppliedMemory, bInInternalRequest, InBlockPtr)
2761 Вызывает check(Offset >= 0 && BytesToRead > 0)
2762 Вызывает check(bInternalRequest || ( InPriorityAndFlags & AIOP_FLAG_PRECACHE ) == 0 || !bUserSuppliedMemory)
2764 Если (!FPakPrecacher::Get().QueueRequest(this, InActualPakFile, InPakFile, PakFileSize, Offset, BytesToRead, InPriorityAndFlags))
2766   Записывает в bRequestOutstanding значение false
2767   Вызывает SetComplete()
```

<a id="sym-1509656"></a>

## FPakReadRequest::RequestIsComplete

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 2771 · function

```
void FPakReadRequest::RequestIsComplete()
```

AST · строки 2771–2802

```
2773 Вызывает check(bRequestOutstanding)
2774 Если (!bCanceled && (bInternalRequest || (PriorityAndFlags & AIOP_FLAG_PRECACHE) == 0))
2776   Если (!bUserSuppliedMemory)
2778     Вызывает check(!Memory)
2779     Записывает в Memory значение (uint8*)FMemory::Malloc(BytesToRead)
2780     Вызывает check(BytesToRead > 0)
2781     Вызывает INC_MEMORY_STAT_BY(STAT_AsyncFileMemory, BytesToRead)
2783   Иначе
2785     Вызывает check(Memory)
2787   Если (!FPakPrecacher::Get().GetCompletedRequest(this, Memory))
2789     Вызывает check(bCanceled)
2792 Вызывает SetDataComplete()
2794 Объявляет — FScopeLock Lock(&FPakReadRequestEvent);
2795 Записывает в bRequestOutstanding значение false
2796 Если (WaitEvent)
2798   Вызывает WaitEvent->Trigger()
2800 Вызывает SetAllComplete()
```

<a id="sym-1509657"></a>

## FPakReadRequest::PanicSyncRead

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 2804 · function

```
void FPakReadRequest::PanicSyncRead(uint8 * Buffer)
```

AST · строки 2804–2818

```
2806 Объявляет — IFileHandle* Handle = IPlatformFile::GetPlatformPhysical().OpenRead(*PanicPakFile.ToString());
2807 Вызывает UE_CLOGF(!Handle, LogPakFile, Fatal, "PanicSyncRead failed to open pak file %ls", *PanicPakFile.ToString())
2808 Если (!Handle->Seek(Offset))
2810   Вызывает UE_LOGF(LogPakFile, Fatal, "PanicSyncRead failed to seek pak file %ls   %lld bytes at %lld ", *PanicPakFile.ToString(), BytesToRead, Offset)
2813 Если (!Handle->Read(Buffer, BytesToRead))
2815   Вызывает UE_LOGF(LogPakFile, Fatal, "PanicSyncRead failed to read pak file %ls   %lld bytes at %lld ", *PanicPakFile.ToString(), BytesToRead, Offset)
2817 Операция — delete Handle
```

<a id="sym-1509658"></a>

## FPakEncryptedReadRequest::FPakEncryptedReadRequest

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 2829 · function

```
FPakEncryptedReadRequest::FPakEncryptedReadRequest(FPakFile * InActualPakFile,FName InPakFile,int64 PakFileSize,FAsyncFileCallBack * CompleteCallback,int64 InPakFileStartOffset,int64 InFileOffset,int64 InBytesToRead,EAsyncIOPriorityAndFlags InPriorityAndFlags,uint8 * UserSuppliedMemory,const FGuid & InEncryptionKeyGuid,bool bInInternalRequest=false,FCachedAsyncBlock * InBlockPtr=nullptr)
```

AST · строки 2829–2843

```
2830 Инициализирует — : FPakReadRequestBase(InPakFile, PakFileSize, CompleteCallback, InPakFileStartOffset + InFileOffset, InBytesToRead, InPriorityAndFlags, UserSuppliedMemory, bInInternalRequest, InBlockPtr) , OriginalOffset(InPakFileStartOffset + InFileOffset) , OriginalSize(InBytesToRead) , EncryptionKeyGuid(InEncryptionKeyGuid)
2835 Записывает в Offset значение InPakFileStartOffset + AlignDown(InFileOffset, FAES::AESBlockSize)
2836 Записывает в BytesToRead значение Align(InFileOffset + InBytesToRead, FAES::AESBlockSize) - AlignDown(InFileOffset, FAES::AESBlockSize)
2838 Если (!FPakPrecacher::Get().QueueRequest(this, InActualPakFile, InPakFile, PakFileSize, Offset, BytesToRead, InPriorityAndFlags))
2840   Записывает в bRequestOutstanding значение false
2841   Вызывает SetComplete()
```

<a id="sym-1509659"></a>

## FPakEncryptedReadRequest::RequestIsComplete

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 2845 · function

```
void FPakEncryptedReadRequest::RequestIsComplete()
```

AST · строки 2845–2916

```
2847 Вызывает check(bRequestOutstanding)
2848 Если (!bCanceled && (bInternalRequest || ( PriorityAndFlags & AIOP_FLAG_PRECACHE) == 0 ))
2850   Объявляет — uint8* OversizedBuffer = nullptr;
2851   Если (OriginalOffset != Offset || OriginalSize != BytesToRead)
2855     Записывает в OversizedBuffer значение (uint8*)FMemory::Malloc(BytesToRead)
2857   Объявляет — uint8* DestBuffer = Memory;
2859   Если (!bUserSuppliedMemory)
2861     Вызывает check(!Memory)
2862     Записывает в DestBuffer значение (uint8*)FMemory::Malloc(OriginalSize)
2863     Вызывает INC_MEMORY_STAT_BY(STAT_AsyncFileMemory, OriginalSize)
2865   Иначе
2867     Вызывает check(DestBuffer)
2870   Если (!FPakPrecacher::Get().GetCompletedRequest(this, OversizedBuffer != nullptr ? OversizedBuffer : DestBuffer))
2872     Вызывает check(bCanceled)
2873     Если (!bUserSuppliedMemory)
2875       Вызывает check(!Memory && DestBuffer)
2876       Вызывает FMemory::Free(DestBuffer)
2877       Вызывает DEC_MEMORY_STAT_BY(STAT_AsyncFileMemory, OriginalSize)
2878       Записывает в DestBuffer значение nullptr
2880     Если (OversizedBuffer)
2882       Вызывает FMemory::Free(OversizedBuffer)
2883       Записывает в OversizedBuffer значение nullptr
2886   Иначе
2888     Записывает в Memory значение DestBuffer
2889     Вызывает check(Memory)
2890     Вызывает INC_DWORD_STAT(STAT_PakCache_UncompressedDecrypts)
2892     Если (OversizedBuffer)
2894       Вызывает check(IsAligned(BytesToRead, FAES::AESBlockSize))
2895       Вызывает DecryptData(OversizedBuffer, BytesToRead, EncryptionKeyGuid)
2896       Вызывает FMemory::Memcpy(Memory, OversizedBuffer + (OriginalOffset - Offset), OriginalSize)
2897       Вызывает FMemory::Free(OversizedBuffer)
2899     Иначе
2901       Вызывает check(IsAligned(OriginalSize, FAES::AESBlockSize))
2902       Вызывает DecryptData(Memory, OriginalSize, EncryptionKeyGuid)
2906 Вызывает SetDataComplete()
2908 Объявляет — FScopeLock Lock(&FPakReadRequestEvent);
2909 Записывает в bRequestOutstanding значение false
2910 Если (WaitEvent)
2912   Вызывает WaitEvent->Trigger()
2914 Вызывает SetAllComplete()
```

<a id="sym-1509660"></a>

## FPakProcessedReadRequest::FPakProcessedReadRequest

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 2934 · function

```
FPakProcessedReadRequest::FPakProcessedReadRequest(FPakAsyncReadFileHandle * InOwner,FAsyncFileCallBack * CompleteCallback,int64 InOffset,int64 InBytesToRead,EAsyncIOPriorityAndFlags InPriorityAndFlags,uint8 * UserSuppliedMemory)
```

AST · строки 2934–2947

```
2935 Инициализирует — : IAsyncReadRequest(CompleteCallback, false, UserSuppliedMemory) , Owner(InOwner) , Offset(InOffset) , BytesToRead(InBytesToRead) , WaitEvent(nullptr) , PriorityAndFlags(InPriorityAndFlags) , bRequestOutstanding(true) , bHasCancelled(false) , bHasCompleted(false)
2945 Вызывает check(Offset >= 0 && BytesToRead > 0)
2946 Вызывает check( ( PriorityAndFlags & AIOP_FLAG_PRECACHE ) == 0 || !bUserSuppliedMemory)
```

<a id="sym-1509661"></a>

## FPakProcessedReadRequest::~FPakProcessedReadRequest

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 2949 · function

```
FPakProcessedReadRequest::~FPakProcessedReadRequest()
```

AST · строки 2949–2962

```
2951 Вызывает UE_CLOGF(!bCompleteAndCallbackCalled, LogPakFile, Fatal, "IAsyncReadRequests must not be deleted until they are completed.")
2952 Вызывает check(!MyCanceledBlocks.Num())
2953 Вызывает DoneWithRawRequests()
2954 Если (Memory && !bUserSuppliedMemory)
2957   Вызывает check(BytesToRead > 0)
2958   Вызывает DEC_MEMORY_STAT_BY(STAT_AsyncFileMemory, BytesToRead)
2959   Вызывает FMemory::Free(Memory)
2961 Записывает в Memory значение nullptr
```

<a id="sym-1509662"></a>

## FPakProcessedReadRequest::WaitCompletionImpl

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 2964 · function

```
void FPakProcessedReadRequest::WaitCompletionImpl(float TimeLimitSeconds)
```

AST · строки 2964–2989

```
2967 Объявляет — FScopeLock Lock(&FPakReadRequestEvent);
2968 Если (bRequestOutstanding)
2970   Вызывает check(!WaitEvent)
2971   Записывает в WaitEvent значение FPlatformProcess::GetSynchEventFromPool(true)
2974 Если (WaitEvent)
2976   Если (TimeLimitSeconds == 0.0f)
2978     Вызывает WaitEvent->Wait()
2979     Вызывает check(!bRequestOutstanding)
2981   Иначе
2983     Вызывает WaitEvent->Wait(static_cast<uint32>(TimeLimitSeconds * 1000.0f))
2985   Объявляет — FScopeLock Lock(&FPakReadRequestEvent);
2986   Вызывает FPlatformProcess::ReturnSynchEventToPool(WaitEvent)
2987   Записывает в WaitEvent значение nullptr
```

<a id="sym-1509663"></a>

## FPakProcessedReadRequest::CancelImpl

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 2991 · function

```
void FPakProcessedReadRequest::CancelImpl()
```

AST · строки 2991–3006

```
2993 Вызывает check(!WaitEvent)
2994 Если (CompleteRace.Increment() == 1)
2996   Если (bRequestOutstanding)
2998     Вызывает CancelRawRequests()
2999     Если (!MyCanceledBlocks.Num())
3001       Записывает в bRequestOutstanding значение false
3002       Вызывает SetComplete()
```

<a id="sym-1509664"></a>

## FPakProcessedReadRequest::ReleaseMemoryOwnershipImpl

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 3008 · function

```
void FPakProcessedReadRequest::ReleaseMemoryOwnershipImpl()
```

Передаёт управление DEC_MEMORY_STAT_BY с аргументами STAT_AsyncFileMemory, BytesToRead. Сам вызов записан как отдельная инструкция.

AST · строки 3008–3011

```
3010 Вызывает DEC_MEMORY_STAT_BY(STAT_AsyncFileMemory, BytesToRead)
```

<a id="sym-1509665"></a>

## FPakProcessedReadRequest::RequestIsComplete

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 3013 · function

```
void FPakProcessedReadRequest::RequestIsComplete()
```

AST · строки 3013–3034

```
3016 Если (CompleteRace.Increment() == 1)
3018   Вызывает check(bRequestOutstanding)
3019   Если (!bCanceled && ( PriorityAndFlags & AIOP_FLAG_PRECACHE) == 0 )
3021     Вызывает GatherResults()
3023   Вызывает SetDataComplete()
3025   Объявляет — FScopeLock Lock(&FPakReadRequestEvent);
3026   Записывает в bRequestOutstanding значение false
3027   Если (WaitEvent)
3029     Вызывает WaitEvent->Trigger()
3031   Вызывает SetAllComplete()
```

<a id="sym-1509666"></a>

## FPakProcessedReadRequest::CancelBlockComplete

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 3035 · function

```
bool FPakProcessedReadRequest::CancelBlockComplete(FCachedAsyncBlock * BlockPtr)
```

AST · строки 3035–3051

```
3037 Вызывает check(MyCanceledBlocks.Contains(BlockPtr))
3038 Вызывает MyCanceledBlocks.Remove(BlockPtr)
3039 Если (!MyCanceledBlocks.Num())
3041   Объявляет — FScopeLock Lock(&FPakReadRequestEvent);
3042   Записывает в bRequestOutstanding значение false
3043   Если (WaitEvent)
3045     Вызывает WaitEvent->Trigger()
3047   Вызывает SetComplete()
3048   Возвращает true
3050 Возвращает false
```

<a id="sym-1509667"></a>

## FPakProcessedReadRequest::GatherResults

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 3054 · prototype

```
void FPakProcessedReadRequest::GatherResults()
```

[Разбор связанной реализации](symbols-1510.md#sym-1509697)

<a id="sym-1509668"></a>

## FPakProcessedReadRequest::DoneWithRawRequests

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 3055 · prototype

```
void FPakProcessedReadRequest::DoneWithRawRequests()
```

[Разбор связанной реализации](symbols-1510.md#sym-1509698)

<a id="sym-1509669"></a>

## FPakProcessedReadRequest::CheckCompletion

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 3056 · prototype

```
bool FPakProcessedReadRequest::CheckCompletion(const FPakEntry & FileEntry,int32 BlockIndex,TArray<FCachedAsyncBlock * > & Blocks)
```

[Разбор связанной реализации](symbols-1510.md#sym-1509699)

<a id="sym-1509670"></a>

## FPakProcessedReadRequest::CancelRawRequests

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 3057 · prototype

```
void FPakProcessedReadRequest::CancelRawRequests()
```

[Разбор связанной реализации](symbols-1510.md#sym-1509696)

<a id="sym-1509671"></a>

## FAsyncIOCPUWorkTask::FAsyncIOCPUWorkTask

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 3074 · function

```
FAsyncIOCPUWorkTask::FAsyncIOCPUWorkTask(FPakAsyncReadFileHandle & InOwner,FCachedAsyncBlock * InBlockPtr)
```

Границы Ctags · строки 3074–3078

```
3077 Пустое тело функции.
```

<a id="sym-1509672"></a>

## FAsyncIOCPUWorkTask::GetStatId

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 3079 · function

```
TStatId FAsyncIOCPUWorkTask::GetStatId()
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FAsyncIOCPUWorkTask, STATGROUP_TaskGraphTasks. Сам вызов записан как отдельная инструкция.

AST · строки 3079–3082

```
3081 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FAsyncIOCPUWorkTask, STATGROUP_TaskGraphTasks)
```

<a id="sym-1509673"></a>

## FAsyncIOCPUWorkTask::GetDesiredThread

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 3083 · function

```
ENamedThreads::Type FAsyncIOCPUWorkTask::GetDesiredThread()
```

Возвращает результат CPrio_AsyncIOCPUWorkTaskPriority.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 3083–3086

```
3085 Возвращает CPrio_AsyncIOCPUWorkTaskPriority.Get()
```

<a id="sym-1509674"></a>

## FAsyncIOCPUWorkTask::GetSubsequentsMode

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 3087 · function

```
ESubsequentsMode::Type FAsyncIOCPUWorkTask::GetSubsequentsMode()
```

Границы Ctags · строки 3087–3090

```
3089 Возвращает ESubsequentsMode::TrackSubsequents
```

<a id="sym-1509675"></a>

## FAsyncIOCPUWorkTask::DoTask

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 3091 · prototype

```
void FAsyncIOCPUWorkTask::DoTask(ENamedThreads::Type CurrentThread,const FGraphEventRef & MyCompletionGraphEvent)
```

[Разбор связанной реализации](symbols-1510.md#sym-1509700)

<a id="sym-1509676"></a>

## FAsyncIOSignatureCheckTask::FAsyncIOSignatureCheckTask

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 3101 · function

```
FAsyncIOSignatureCheckTask::FAsyncIOSignatureCheckTask(bool bInWasCanceled,IAsyncReadRequest * InRequest,int32 InIndexToFill)
```

Границы Ctags · строки 3101–3106

```
3105 Пустое тело функции.
```

<a id="sym-1509677"></a>

## FAsyncIOSignatureCheckTask::GetStatId

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 3108 · function

```
TStatId FAsyncIOSignatureCheckTask::GetStatId()
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FAsyncIOSignatureCheckTask, STATGROUP_TaskGraphTasks. Сам вызов записан как отдельная инструкция.

AST · строки 3108–3111

```
3110 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FAsyncIOSignatureCheckTask, STATGROUP_TaskGraphTasks)
```

<a id="sym-1509678"></a>

## FAsyncIOSignatureCheckTask::GetDesiredThread

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 3112 · function

```
ENamedThreads::Type FAsyncIOSignatureCheckTask::GetDesiredThread()
```

Возвращает результат CPrio_AsyncIOCPUWorkTaskPriority.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 3112–3115

```
3114 Возвращает CPrio_AsyncIOCPUWorkTaskPriority.Get()
```

<a id="sym-1509679"></a>

## FAsyncIOSignatureCheckTask::GetSubsequentsMode

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 3116 · function

```
ESubsequentsMode::Type FAsyncIOSignatureCheckTask::GetSubsequentsMode()
```

Границы Ctags · строки 3116–3119

```
3118 Возвращает ESubsequentsMode::TrackSubsequents
```

<a id="sym-1509680"></a>

## FAsyncIOSignatureCheckTask::DoTask

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 3120 · function

```
void FAsyncIOSignatureCheckTask::DoTask(ENamedThreads::Type CurrentThread,const FGraphEventRef & MyCompletionGraphEvent)
```

AST · строки 3120–3123

```
3122 Вызывает FPakPrecacher::Get().DoSignatureCheck(bWasCanceled, Request, IndexToFill)
```

<a id="sym-1509681"></a>

## FPakPrecacher::StartSignatureCheck

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 3126 · function

```
void FPakPrecacher::StartSignatureCheck(bool bWasCanceled,IAsyncReadRequest * Request,int32 Index)
```

AST · строки 3126–3129

```
3128 Вызывает TGraphTask<FAsyncIOSignatureCheckTask>::CreateTask().ConstructAndDispatchWhenReady(bWasCanceled, Request, Index)
```

<a id="sym-1509682"></a>

## FPakPrecacher::DoSignatureCheck

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 3131 · function

```
void FPakPrecacher::DoSignatureCheck(bool bWasCanceled,IAsyncReadRequest * Request,int32 Index)
```

AST · строки 3131–3227

```
3133 Объявляет — int32 SignatureIndex = -1;
3134 Объявляет — int64 NumSignaturesToCheck = 0;
3135 Объявляет — const uint8* Data = nullptr;
3136 Объявляет — int64 RequestSize = 0;
3137 Объявляет — int64 RequestOffset = 0;
3138 Объявляет — uint16 PakIndex;
3139 Объявляет — FSHAHash PrincipalSignatureHash;
3140 Объявляет — static const int64 MaxHashesToCache = 16;
3142 Ветка препроцессора — #if PAKHASH_USE_CRC
3143   Объявляет — TPakChunkHash HashCache[MaxHashesToCache] = { 0 };
3144   Ветка препроцессора — #else
3145     Объявляет — TPakChunkHash HashCache[MaxHashesToCache];
3150 Объявляет — FScopeLock Lock(&CachedFilesScopeLock);
3151 Объявляет — FRequestToLower& RequestToLower = RequestsToLower[Index];
3152 Записывает в RequestToLower.RequestHandle значение Request
3153 Записывает в RequestToLower.Memory значение Request->GetReadResults()
3155 Записывает в NumSignaturesToCheck значение Align(RequestToLower.RequestSize, FPakInfo::MaxChunkDataSize) / FPakInfo::MaxChunkDataSize
3156 Вызывает check(NumSignaturesToCheck >= 1)
3158 Объявляет — FCacheBlock& Block = CacheBlockAllocator.Get(RequestToLower.BlockIndex);
3159 Записывает в RequestOffset значение GetRequestOffset(Block.OffsetAndPakIndex)
3160 Вызывает check((RequestOffset % FPakInfo::MaxChunkDataSize) == 0)
3161 Записывает в RequestSize значение RequestToLower.RequestSize
3162 Записывает в PakIndex значение GetRequestPakIndex(Block.OffsetAndPakIndex)
3163 Записывает в Data значение RequestToLower.Memory
3164 Записывает в SignatureIndex значение IntCastChecked<int32>(RequestOffset / FPakInfo::MaxChunkDataSize)
3166 Объявляет — FPakData& PakData = CachedPakData[PakIndex];
3167 Записывает в PrincipalSignatureHash значение PakData.Signatures->DecryptedHash
3169 Цикл — for (int32 CacheIndex = 0; CacheIndex < FMath::Min(NumSignaturesToCheck, MaxHashesToCache); ++CacheIndex)
3171   Записывает в HashCache[CacheIndex] значение PakData.Signatures->ChunkHashes[SignatureIndex + CacheIndex]
3175 Вызывает check(Data)
3176 Вызывает check(NumSignaturesToCheck > 0)
3177 Вызывает check(RequestSize > 0)
3178 Вызывает check(RequestOffset >= 0)
3181 Цикл — for (int64 SignedChunkIndex = 0; SignedChunkIndex < NumSignaturesToCheck; ++SignedChunkIndex, ++SignatureIndex)
3183   Объявляет — int64 Size = FMath::Min(RequestSize, (int64)FPakInfo::MaxChunkDataSize);
3185   Если ((SignedChunkIndex > 0) && ((SignedChunkIndex % MaxHashesToCache) == 0))
3187     Объявляет — FScopeLock Lock(&CachedFilesScopeLock);
3188     Объявляет — FPakData& PakData = CachedPakData[PakIndex];
3189     Цикл — for (int32 CacheIndex = 0; (CacheIndex < MaxHashesToCache) && ((SignedChunkIndex + CacheIndex) < NumSignaturesToCheck); ++CacheIndex)
3191       Записывает в HashCache[CacheIndex] значение PakData.Signatures->ChunkHashes[SignatureIndex + CacheIndex]
3196   Вызывает SCOPE_SECONDS_ACCUMULATOR(STAT_PakCache_SigningChunkHashTime)
3198   Объявляет — TPakChunkHash ThisHash = ComputePakChunkHash(Data, Size);
3199   Объявляет — bool bChunkHashesMatch = (ThisHash == HashCache[SignedChunkIndex % MaxHashesToCache]);
3201   Если (!bChunkHashesMatch)
3203     Объявляет — FScopeLock Lock(&CachedFilesScopeLock);
3204     Объявляет — FPakData* PakData = &CachedPakData[PakIndex];
3206     Вызывает UE_LOGF(LogPakFile, Warning, "Pak chunk signing mismatch on chunk [%i/%i]! Expected %ls, Received %ls", SignatureIndex, PakData->Signatures->ChunkHashes.Num() - 1, *ChunkHashToString(PakData->Signatures->ChunkHashes[SignatureIndex]), *ChunkHashToString(ThisHash))
3209     Если (PakData->Signatures->DecryptedHash != PakData->Signatures->ComputeCurrentPrincipalHash())
3211       Вызывает UE_LOGF(LogPakFile, Warning, "Principal signature table has changed since initialization!")
3214     Объявляет — FPakChunkSignatureCheckFailedData FailedData(PakData->Name.ToString(), HashCache[SignedChunkIndex % MaxHashesToCache], ThisHash, SignatureIndex);
3215     Вызывает FPakPlatformFile::BroadcastPakChunkSignatureCheckFailure(FailedData)
3219   Вызывает INC_MEMORY_STAT_BY(STAT_PakCache_SigningChunkHashSize, Size)
3221   Обновляет RequestOffset операцией += с Size
3222   Обновляет Data операцией += с Size
3223   Обновляет RequestSize операцией -= с Size
3226 Вызывает NewRequestsToLowerComplete(bWasCanceled, Request, Index)
```

<a id="sym-1509683"></a>

## FPakAsyncReadFileHandle::GetBlock

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 3276 · function

```
FCachedAsyncBlock & FPakAsyncReadFileHandle::GetBlock(int32 Index)
```

Границы Ctags · строки 3276–3284

```
3278 Если (!Blocks[Index])
3280   Записывает в Blocks[Index] значение new FCachedAsyncBlock
3281   Записывает в Blocks[Index]->BlockIndex значение Index
3283 Возвращает *Blocks[Index]
```

<a id="sym-1509684"></a>

## FPakAsyncReadFileHandle::FPakAsyncReadFileHandle

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 3288 · function

```
FPakAsyncReadFileHandle::FPakAsyncReadFileHandle(const FPakEntry * InFileEntry,const TRefCountPtr<FPakFile> & InPakFile,const TCHAR * Filename)
```

AST · строки 3288–3340

```
3289 Инициализирует — : PakFile(InPakFile->GetFilenameName()) , ActualPakFile(InPakFile) , PakFileSize(InPakFile->TotalSize()) , FileEntry(*InFileEntry) , NumLiveRawRequests(0) , CompressedChunkOffset(0) , EncryptionKeyGuid(InPakFile->GetInfo().EncryptionKeyGuid)
3297 Записывает в OffsetInPak значение FileEntry.Offset + FileEntry.GetSerializedSize(InPakFile->GetInfo().Version)
3298 Записывает в UncompressedFileSize значение FileEntry.UncompressedSize
3299 Объявляет — int64 CompressedFileSize = FileEntry.UncompressedSize;
3300 Записывает в CompressionMethod значение InPakFile->GetInfo().GetCompressionMethod(FileEntry.CompressionMethodIndex)
3301 Ветка препроцессора — #if !UE_BUILD_SHIPPING
3302   Если (GetPakCacheForcePakProcessedReads() && CompressionMethod.IsNone() && UncompressedFileSize)
3304     Вызывает check(FileEntry.CompressionBlocks.Num() == 0)
3305     Записывает в CompressionMethod значение GPakFakeCompression
3306     Записывает в FileEntry.CompressionBlockSize значение 65536
3307     Объявляет — int64 EndSize = 0;
3308     Цикл с условием — while (EndSize < UncompressedFileSize)
3310       Объявляет — FPakCompressedBlock& CompressedBlock = FileEntry.CompressionBlocks.Emplace_GetRef();
3311       Записывает в CompressedBlock.CompressedStart значение EndSize + OffsetInPak - (InPakFile->GetInfo().HasRelativeCompressedChunkOffsets() ? FileEntry.Offset : 0)
3312       Записывает в CompressedBlock.CompressedEnd значение CompressedBlock.CompressedStart + FileEntry.CompressionBlockSize
3313       Обновляет EndSize операцией += с FileEntry.CompressionBlockSize
3314       Если (EndSize > UncompressedFileSize)
3316         Обновляет CompressedBlock.CompressedEnd операцией -= с EndSize - UncompressedFileSize
3317         Записывает в EndSize значение UncompressedFileSize
3322 Если (!CompressionMethod.IsNone() && UncompressedFileSize)
3324   Вызывает check(FileEntry.CompressionBlocks.Num())
3325   Записывает в CompressedFileSize значение FileEntry.CompressionBlocks.Last().CompressedEnd - FileEntry.CompressionBlocks[0].CompressedStart
3326   Вызывает check(CompressedFileSize >= 0)
3327   Объявляет — const int32 CompressionBlockSize = FileEntry.CompressionBlockSize;
3328   Вызывает check((UncompressedFileSize + CompressionBlockSize - 1) / CompressionBlockSize == FileEntry.CompressionBlocks.Num())
3329   Вызывает Blocks.AddDefaulted(FileEntry.CompressionBlocks.Num())
3330   Записывает в CompressedChunkOffset значение InPakFile->GetInfo().HasRelativeCompressedChunkOffsets() ? FileEntry.Offset : 0
3332 Вызывает UE_LOGF(LogPakFile, VeryVerbose, "FPakPlatformFile::OpenAsyncRead[%016llX, %016llX) %ls", OffsetInPak, OffsetInPak + CompressedFileSize, Filename)
3333 Вызывает check(PakFileSize > 0 && OffsetInPak + CompressedFileSize <= PakFileSize && OffsetInPak >= 0)
3335 Записывает в ReadCallbackFunction значение [this](bool bWasCancelled, IAsyncReadRequest* Request) { RawReadCallback(bWasCancelled, Request); }
```

<a id="sym-1509685"></a>

## FPakAsyncReadFileHandle::FPakAsyncReadFileHandle::__anon358910c81502

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 3336 · function

```
FPakAsyncReadFileHandle::FPakAsyncReadFileHandle::__anon358910c81502(bool bWasCancelled, IAsyncReadRequest* Request)
```

Лямбда AST · строки 3336–3338

```
3335 Захват лямбды — [this]
3337 Вызывает RawReadCallback(bWasCancelled, Request)
```

<a id="sym-1509686"></a>

## FPakAsyncReadFileHandle::~FPakAsyncReadFileHandle

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 3341 · function

```
FPakAsyncReadFileHandle::~FPakAsyncReadFileHandle()
```

AST · строки 3341–3359

```
3343 Объявляет — FScopeLock ScopedLock(&CriticalSection);
3344 Если (LiveRequests.Num() > 0 || NumLiveRawRequests > 0)
3346   Вызывает UE_LOGF(LogPakFile, Fatal, "LiveRequests.Num or NumLiveRawReqeusts was > 0 in ~FPakAsyncReadFileHandle!")
3348 Вызывает check(!LiveRequests.Num())
3349 Вызывает check(!NumLiveRawRequests)
3350 Перебор — for (FCachedAsyncBlock* Block : Blocks)
3352   Если (Block)
3354     Вызывает check(Block->RefCount == 0)
3355     Вызывает ClearBlock(*Block, true)
3356     Операция — delete Block
```

<a id="sym-1509687"></a>

## FPakAsyncReadFileHandle::SizeRequest

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 3361 · function

```
IAsyncReadRequest * FPakAsyncReadFileHandle::SizeRequest(FAsyncFileCallBack * CompleteCallback=nullptr)
```

AST · строки 3361–3364

```
3363 Возвращает new FPakSizeRequest(CompleteCallback, UncompressedFileSize)
```

<a id="sym-1509688"></a>

## FPakAsyncReadFileHandle::ReadRequest

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 3365 · function

```
IAsyncReadRequest * FPakAsyncReadFileHandle::ReadRequest(int64 Offset,int64 BytesToRead,EAsyncIOPriorityAndFlags PriorityAndFlags=AIOP_Normal,FAsyncFileCallBack * CompleteCallback=nullptr,uint8 * UserSuppliedMemory=nullptr)
```

AST · строки 3365–3425

```
3367 Вызывает LLM_SCOPE_BYNAME(TEXT("FileSystem/PakFile"))
3369 Если (BytesToRead == MAX_int64)
3371   Записывает в BytesToRead значение UncompressedFileSize - Offset
3373 Вызывает check(Offset + BytesToRead <= UncompressedFileSize && Offset >= 0)
3374 Если (CompressionMethod == NAME_None)
3376   Вызывает check(Offset + BytesToRead + OffsetInPak <= PakFileSize)
3377   Вызывает check(!Blocks.Num())
3379   Если (FileEntry.IsEncrypted())
3382     Возвращает new FPakEncryptedReadRequest(ActualPakFile, PakFile, PakFileSize, CompleteCallback, OffsetInPak, Offset, BytesToRead, PriorityAndFlags, UserSuppliedMemory, EncryptionKeyGuid)
3384   Иначе
3387     Возвращает new FPakReadRequest(ActualPakFile, PakFile, PakFileSize, CompleteCallback, OffsetInPak + Offset, BytesToRead, PriorityAndFlags, UserSuppliedMemory)
3390 Объявляет — bool bAnyUnfinished = false;
3391 Объявляет — FPakProcessedReadRequest* Result;
3393 Объявляет — FScopeLock ScopedLock(&CriticalSection);
3394 Вызывает check(Blocks.Num())
3395 Объявляет — int32 FirstBlock = IntCastChecked<int32>(Offset / FileEntry.CompressionBlockSize);
3396 Объявляет — int32 LastBlock = IntCastChecked<int32>((Offset + BytesToRead - 1) / FileEntry.CompressionBlockSize);
3398 Вызывает check(FirstBlock >= 0 && FirstBlock < Blocks.Num() && LastBlock >= 0 && LastBlock < Blocks.Num() && FirstBlock <= LastBlock)
3400 Записывает в Result значение new FPakProcessedReadRequest(this, CompleteCallback, Offset, BytesToRead, PriorityAndFlags, UserSuppliedMemory)
3401 Цикл — for (int32 BlockIndex = FirstBlock; BlockIndex <= LastBlock; BlockIndex++)
3404   Объявляет — FCachedAsyncBlock& Block = GetBlock(BlockIndex);
3405   Операция — Block.RefCount++
3406   Если (!Block.bInFlight)
3408     Вызывает check(Block.RefCount == 1)
3409     Вызывает StartBlock(BlockIndex, PriorityAndFlags)
3410     Записывает в bAnyUnfinished значение true
3412   Если (!Block.Processed)
3414     Записывает в bAnyUnfinished значение true
3417 Вызывает check(!LiveRequests.Contains(Result))
3418 Вызывает LiveRequests.Add(Result)
3419 Если (!bAnyUnfinished)
3421   Вызывает Result->RequestIsComplete()
3424 Возвращает Result
```

<a id="sym-1509689"></a>

## FPakAsyncReadFileHandle::StartBlock

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 3427 · function

```
void FPakAsyncReadFileHandle::StartBlock(int32 BlockIndex,EAsyncIOPriorityAndFlags PriorityAndFlags)
```

AST · строки 3427–3442

```
3430 Объявляет — FCachedAsyncBlock& Block = GetBlock(BlockIndex);
3431 Записывает в Block.bInFlight значение true
3432 Вызывает check(!Block.RawRequest && !Block.Processed && !Block.Raw && !Block.CPUWorkGraphEvent.GetReference() && !Block.ProcessedSize && !Block.RawSize && !Block.bCPUWorkIsComplete)
3433 Записывает в Block.RawSize значение IntCastChecked<int32>(FileEntry.CompressionBlocks[BlockIndex].CompressedEnd - FileEntry.CompressionBlocks[BlockIndex].CompressedStart)
3434 Записывает в Block.DecompressionRawSize значение Block.RawSize
3435 Если (FileEntry.IsEncrypted())
3437   Записывает в Block.RawSize значение Align(Block.RawSize, FAES::AESBlockSize)
3439 Операция — NumLiveRawRequests++
3441 Записывает в Block.RawRequest значение new FPakReadRequest(ActualPakFile, PakFile, PakFileSize, &ReadCallbackFunction, FileEntry.CompressionBlocks[BlockIndex].CompressedStart + CompressedChunkOffset, Block.RawSize, PriorityAndFlags, nullptr, true, &Block)
```

<a id="sym-1509690"></a>

## FPakAsyncReadFileHandle::RawReadCallback

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 3443 · function

```
void FPakAsyncReadFileHandle::RawReadCallback(bool bWasCancelled,IAsyncReadRequest * InRequest)
```

AST · строки 3443–3482

```
3446 Объявляет — FPakReadRequest* Request = static_cast<FPakReadRequest*>(InRequest);
3448 Объявляет — FCachedAsyncBlock& Block = Request->GetBlock();
3449 Вызывает check((Block.RawRequest == Request || (!Block.RawRequest && Block.RawSize)) // we still might be in the constructor so the assignment hasn't happened yet && !Block.Processed && !Block.Raw)
3452 Записывает в Block.Raw значение Request->GetReadResults()
3453 Вызывает FPlatformMisc::MemoryBarrier()
3454 Если (Block.bCancelledBlock || !Block.Raw)
3456   Вызывает check(Block.bCancelledBlock)
3457   Если (Block.Raw)
3459     Вызывает FMemory::Free(Block.Raw)
3460     Записывает в Block.Raw значение nullptr
3461     Вызывает check(Block.RawSize > 0)
3462     Записывает в Block.RawSize значение 0
3465 Иначе
3467   Вызывает check(Block.Raw)
3469   Вызывает INC_MEMORY_STAT_BY(STAT_AsyncFileMemory, Block.RawSize)
3470   Записывает в Block.ProcessedSize значение FileEntry.CompressionBlockSize
3471   Если (Block.BlockIndex == Blocks.Num() - 1)
3473     Записывает в Block.ProcessedSize значение FileEntry.UncompressedSize % FileEntry.CompressionBlockSize
3474     Если (!Block.ProcessedSize)
3476       Записывает в Block.ProcessedSize значение FileEntry.CompressionBlockSize
3479   Вызывает check(Block.ProcessedSize && !Block.bCPUWorkIsComplete)
3481 Записывает в Block.CPUWorkGraphEvent значение TGraphTask<FAsyncIOCPUWorkTask>::CreateTask().ConstructAndDispatchWhenReady(*this, &Block)
```

<a id="sym-1509691"></a>

## FPakAsyncReadFileHandle::DoProcessing

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 3483 · function

```
void FPakAsyncReadFileHandle::DoProcessing(FCachedAsyncBlock * BlockPtr)
```

AST с фрагментами · строки 3483–3665

```
3485 Объявляет — FCachedAsyncBlock& Block = *BlockPtr;
3486 Вызывает check(!Block.Processed)
3487 Объявляет — uint8* Output = nullptr;
3488 Если (Block.Raw)
3490   Вызывает check(Block.Raw && Block.RawSize && !Block.Processed)
3492   Ветка препроцессора — #if !UE_BUILD_SHIPPING
3493     Объявляет — bool bCorrupted = false;
3494     Если (GPakCache_ForceDecompressionFails && FMath::FRand() < 0.001f)
3496       Объявляет — int32 CorruptOffset = FMath::Clamp(FMath::RandRange(0, Block.RawSize - 1), 0, Block.RawSize - 1);
3497       Объявляет — uint8 CorruptValue = uint8(FMath::Clamp(FMath::RandRange(0, 255), 0, 255));
3498       Если (Block.Raw[CorruptOffset] != CorruptValue)
3500         Вызывает UE_LOGF(LogPakFile, Error, "Forcing corruption of decompression source data (predecryption) to verify panic read recovery.  Offset = %d, Value = 0x%x", CorruptOffset, int32(CorruptValue))
3501         Записывает в Block.Raw[CorruptOffset] значение CorruptValue
3502         Записывает в bCorrupted значение true
3508   Если (FileEntry.IsEncrypted())
3510     Вызывает INC_DWORD_STAT(STAT_PakCache_CompressedDecrypts)
3511     Вызывает check(IsAligned(Block.RawSize, FAES::AESBlockSize))
3512     Вызывает DecryptData(Block.Raw, Block.RawSize, EncryptionKeyGuid)
3515   Вызывает check(Block.ProcessedSize > 0)
3516   Вызывает INC_MEMORY_STAT_BY(STAT_AsyncFileMemory, Block.ProcessedSize)
3517   Записывает в Output значение (uint8*)FMemory::Malloc(Block.ProcessedSize)
3518   Если (FileEntry.IsEncrypted())
3520     Вызывает check(Align(Block.DecompressionRawSize, FAES::AESBlockSize) == Block.RawSize)
3522   Иначе
3524     Вызывает check(Block.DecompressionRawSize == Block.RawSize)
3527   Объявляет — bool bFailed = false;
3528   Ветка препроцессора — #if !UE_BUILD_SHIPPING
3529     Если (CompressionMethod != GPakFakeCompression)
3532       Записывает в bFailed значение !FCompression::UncompressMemory(CompressionMethod, Output, Block.ProcessedSize, Block.Raw, Block.DecompressionRawSize)
3534     Ветка препроцессора — #if !UE_BUILD_SHIPPING
3535       Операция — else { if (bCorrupted) { bFailed = true; } else { check(Block.ProcessedSize == Block.DecompressionRawSize); FMemory::Memcpy(Output, Block.Raw, Block.ProcessedSize); } }
3547       Если (bCorrupted && !bFailed)
3549         Вызывает UE_LOGF(LogPakFile, Error, "The payload was corrupted, but this did not trigger a decompression failed.....pretending it failed anyway because otherwise it can crash later.")
3550         Записывает в bFailed значение true
3554     Если (bFailed)
3557       Объявляет — const FString HexBytes = BytesToHex(Block.Raw, FMath::Min(Block.DecompressionRawSize, 32));
3558       Вызывает UE_LOGF(LogPakFile, Error, "Pak Decompression failed. PakFile:%ls, EntryOffset:%lld, EntrySize:%lld, Method:%ls, ProcessedSize:%d, RawSize:%d, Crc32:%u, BlockIndex:%d, Encrypt:%d, Delete:%d, Output:%p, Raw:%p, Processed:%p, Bytes:[%ls...]", *PakFile.ToString(), FileEntry.Offset, FileEntry.Size, *CompressionMethod.ToString(), Block.ProcessedSize, Block.DecompressionRawSize, FCrc::MemCrc32(Block.Raw, Block.DecompressionRawSize), Block.BlockIndex, FileEntry.IsEncrypted() ? 1 : 0, FileEntry.IsDeleteRecord() ? 1 : 0, Output, Block.Raw, Block.Processed, *HexBytes)
3562       Объявляет — uint8* TempBuffer = (uint8*)FMemory::Malloc(Block.RawSize);
3564       Объявляет — FScopeLock ScopedLock(&CriticalSection);
3565       Вызывает UE_CLOGF(!Block.RawRequest, LogPakFile, Fatal, "Cannot retry because Block.RawRequest is null.")
3567       Вызывает Block.RawRequest->PanicSyncRead(TempBuffer)
3570       Если (FileEntry.IsEncrypted())
3572         Вызывает DecryptData(TempBuffer, Block.RawSize, EncryptionKeyGuid)
3574       Если (FMemory::Memcmp(TempBuffer, Block.Raw, Block.DecompressionRawSize) != 0)
3576         Вызывает UE_LOGF(LogPakFile, Warning, "Panic re-read (and decrypt if applicable) resulted in a different buffer.")
3578         Объявляет — int32 Offset = 0;
3579         Цикл — for (; Offset < Block.DecompressionRawSize; Offset++)
3581           Если (TempBuffer[Offset] != Block.Raw[Offset])
3583             Выходит из ближайшего цикла или switch — break;
3586         Вызывает UE_CLOGF(Offset >= Block.DecompressionRawSize, LogPakFile, Fatal, "Buffers were different yet all bytes were the same????")
3588         Вызывает UE_LOGF(LogPakFile, Warning, "Buffers differ at offset %d.", Offset)
3589         Объявляет — const FString HexBytes1 = BytesToHex(Block.Raw + Offset, FMath::Min(Block.DecompressionRawSize - Offset, 64));
3590         Вызывает UE_LOGF(LogPakFile, Warning, "Original read (and decrypt) %ls", *HexBytes1)
3591         Объявляет — const FString HexBytes2 = BytesToHex(TempBuffer + Offset, FMath::Min(Block.DecompressionRawSize - Offset, 64));
3592         Вызывает UE_LOGF(LogPakFile, Warning, "Panic reread  (and decrypt) %ls", *HexBytes2)
3594       Если (!FCompression::UncompressMemory(CompressionMethod, Output, Block.ProcessedSize, TempBuffer, Block.DecompressionRawSize))
3596         Вызывает UE_LOGF(LogPakFile, Fatal, "Retry was NOT sucessful.")
3598       Иначе
3600         Вызывает UE_LOGF(LogPakFile, Warning, "Retry was sucessful.")
3602       Вызывает FMemory::Free(TempBuffer)
3604     Вызывает FMemory::Free(Block.Raw)
3605     Записывает в Block.Raw значение nullptr
3606     Вызывает check(Block.RawSize > 0)
3607     Вызывает DEC_MEMORY_STAT_BY(STAT_AsyncFileMemory, Block.RawSize)
3608     Записывает в Block.RawSize значение 0
3610 Иначе
3612   Вызывает check(Block.ProcessedSize == 0)
3616 Объявляет — FScopeLock ScopedLock(&CriticalSection);
3617 Вызывает check(!Block.Processed)
3618 Записывает в Block.Processed значение Output
3619 Если (Block.RawRequest)
3621   Вызывает Block.RawRequest->WaitCompletion()
3622   Операция — delete Block.RawRequest
3623   Записывает в Block.RawRequest значение nullptr
3624   Операция — NumLiveRawRequests--
3626 Если (Block.RefCount > 0)
3628   Вызывает check(&Block == Blocks[Block.BlockIndex] && !Block.bCancelledBlock)
3629   Объявляет — TArray<FPakProcessedReadRequest*, TInlineAllocator<4> > CompletedRequests;
3630   Перебор — for (FPakProcessedReadRequest* Req : LiveRequests)
3632     Если (Req->CheckCompletion(FileEntry, Block.BlockIndex, Blocks))
3634       Вызывает CompletedRequests.Add(Req)
3637   Перебор — for (FPakProcessedReadRequest* Req : CompletedRequests)
3639     Если (LiveRequests.Contains(Req))
3641       Вызывает Req->RequestIsComplete()
3644   Записывает в Block.bCPUWorkIsComplete значение true
3646 Иначе
3648   Вызывает check(&Block != Blocks[Block.BlockIndex] && Block.bCancelledBlock)
3650   Объявляет — FPakProcessedReadRequest* Owner;
3652   Вызывает check(OutstandingCancelMapBlock.Contains(&Block))
3653   Записывает в Owner значение OutstandingCancelMapBlock[&Block]
3654   Вызывает OutstandingCancelMapBlock.Remove(&Block)
3655   Вызывает check(LiveRequests.Contains(Owner))
3657   Если (Owner->CancelBlockComplete(&Block))
3659     Вызывает LiveRequests.Remove(Owner)
3661   Вызывает ClearBlock(Block)
3662   Операция — delete &Block
```

<a id="sym-1509692"></a>

## FPakAsyncReadFileHandle::ClearBlock

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 3666 · function

```
void FPakAsyncReadFileHandle::ClearBlock(FCachedAsyncBlock & Block,bool bForDestructorShouldAlreadyBeClear=false)
```

AST · строки 3666–3695

```
3670 Вызывает check(!Block.RawRequest)
3671 Записывает в Block.RawRequest значение nullptr
3673 Записывает в Block.CPUWorkGraphEvent значение nullptr
3674 Если (Block.Raw)
3676   Вызывает check(!bForDestructorShouldAlreadyBeClear)
3678   Вызывает FMemory::Free(Block.Raw)
3679   Записывает в Block.Raw значение nullptr
3680   Вызывает check(Block.RawSize > 0)
3681   Вызывает DEC_MEMORY_STAT_BY(STAT_AsyncFileMemory, Block.RawSize)
3683 Записывает в Block.RawSize значение 0
3684 Если (Block.Processed)
3686   Вызывает check(bForDestructorShouldAlreadyBeClear == false)
3687   Вызывает FMemory::Free(Block.Processed)
3688   Записывает в Block.Processed значение nullptr
3689   Вызывает check(Block.ProcessedSize > 0)
3690   Вызывает DEC_MEMORY_STAT_BY(STAT_AsyncFileMemory, Block.ProcessedSize)
3692 Записывает в Block.ProcessedSize значение 0
3693 Записывает в Block.bCPUWorkIsComplete значение false
3694 Записывает в Block.bInFlight значение false
```

<a id="sym-1509693"></a>

## FPakAsyncReadFileHandle::RemoveRequest

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 3697 · function

```
void FPakAsyncReadFileHandle::RemoveRequest(FPakProcessedReadRequest * Req,int64 Offset,int64 BytesToRead,const bool & bAlreadyCancelled)
```

AST · строки 3697–3734

```
3699 Объявляет — FScopeLock ScopedLock(&CriticalSection);
3700 Если (bAlreadyCancelled)
3702   Вызывает check(!LiveRequests.Contains(Req))
3703   Завершает вызов без значения
3706 Вызывает check(LiveRequests.Contains(Req))
3707 Вызывает LiveRequests.Remove(Req)
3708 Объявляет — int32 FirstBlock = IntCastChecked<int32>(Offset / FileEntry.CompressionBlockSize);
3709 Объявляет — int32 LastBlock = IntCastChecked<int32>((Offset + BytesToRead - 1) / FileEntry.CompressionBlockSize);
3710 Вызывает check(FirstBlock >= 0 && FirstBlock < Blocks.Num() && LastBlock >= 0 && LastBlock < Blocks.Num() && FirstBlock <= LastBlock)
3712 Цикл — for (int32 BlockIndex = FirstBlock; BlockIndex <= LastBlock; BlockIndex++)
3714   Объявляет — FCachedAsyncBlock& Block = GetBlock(BlockIndex);
3715   Вызывает check(Block.RefCount > 0)
3716   Если (!--Block.RefCount)
3722     Вызывает UE_CLOGF(Block.bInFlight && !Block.bCPUWorkIsComplete, LogPakFile, Fatal, "RemoveRequest called on Request that still has a block in processing.")
3723     Если (Block.RawRequest)
3725       Вызывает Block.RawRequest->Cancel()
3726       Вызывает Block.RawRequest->WaitCompletion()
3727       Операция — delete Block.RawRequest
3728       Записывает в Block.RawRequest значение nullptr
3729       Операция — NumLiveRawRequests--
3731     Вызывает ClearBlock(Block)
```

<a id="sym-1509694"></a>

## FPakAsyncReadFileHandle::HandleCanceledRequest

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 3736 · function

```
void FPakAsyncReadFileHandle::HandleCanceledRequest(TSet<FCachedAsyncBlock * > & MyCanceledBlocks,FPakProcessedReadRequest * Req,int64 Offset,int64 BytesToRead,bool & bHasCancelledRef)
```

AST · строки 3736–3773

```
3738 Объявляет — FScopeLock ScopedLock(&CriticalSection);
3739 Вызывает check(!bHasCancelledRef)
3740 Записывает в bHasCancelledRef значение true
3741 Вызывает check(LiveRequests.Contains(Req))
3742 Объявляет — int32 FirstBlock = IntCastChecked<int32>(Offset / FileEntry.CompressionBlockSize);
3743 Объявляет — int32 LastBlock = IntCastChecked<int32>((Offset + BytesToRead - 1) / FileEntry.CompressionBlockSize);
3744 Вызывает check(FirstBlock >= 0 && FirstBlock < Blocks.Num() && LastBlock >= 0 && LastBlock < Blocks.Num() && FirstBlock <= LastBlock)
3746 Цикл — for (int32 BlockIndex = FirstBlock; BlockIndex <= LastBlock; BlockIndex++)
3748   Объявляет — FCachedAsyncBlock& Block = GetBlock(BlockIndex);
3749   Вызывает check(Block.RefCount > 0)
3750   Если (!--Block.RefCount)
3752     Если (Block.bInFlight && !Block.bCPUWorkIsComplete)
3754       Вызывает MyCanceledBlocks.Add(&Block)
3755       Записывает в Blocks[BlockIndex] значение nullptr
3756       Вызывает check(!OutstandingCancelMapBlock.Contains(&Block))
3757       Вызывает OutstandingCancelMapBlock.Add(&Block, Req)
3758       Записывает в Block.bCancelledBlock значение true
3759       Вызывает FPlatformMisc::MemoryBarrier()
3760       Вызывает Block.RawRequest->Cancel()
3762     Иначе
3764       Вызывает ClearBlock(Block)
3769 Если (!MyCanceledBlocks.Num())
3771   Вызывает LiveRequests.Remove(Req)
```

<a id="sym-1509695"></a>

## FPakAsyncReadFileHandle::GatherResults

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 3776 · function

```
void FPakAsyncReadFileHandle::GatherResults(uint8 * Memory,int64 Offset,int64 BytesToRead)
```

AST · строки 3776–3812

```
3779 Объявляет — int32 FirstBlock = IntCastChecked<int32>(Offset / FileEntry.CompressionBlockSize);
3780 Объявляет — int32 LastBlock = IntCastChecked<int32>((Offset + BytesToRead - 1) / FileEntry.CompressionBlockSize);
3781 Вызывает check(FirstBlock >= 0 && FirstBlock < Blocks.Num() && LastBlock >= 0 && LastBlock < Blocks.Num() && FirstBlock <= LastBlock)
3783 Цикл — for (int32 BlockIndex = FirstBlock; BlockIndex <= LastBlock; BlockIndex++)
3785   Объявляет — FCachedAsyncBlock& Block = GetBlock(BlockIndex);
3786   Вызывает check(Block.RefCount > 0 && Block.Processed && Block.ProcessedSize)
3787   Объявляет — int64 BlockStart = int64(BlockIndex) * int64(FileEntry.CompressionBlockSize);
3788   Объявляет — int64 BlockEnd = BlockStart + Block.ProcessedSize;
3790   Объявляет — int64 SrcOffset = 0;
3791   Объявляет — int64 DestOffset = BlockStart - Offset;
3792   Если (DestOffset < 0)
3794     Обновляет SrcOffset операцией -= с DestOffset
3795     Записывает в DestOffset значение 0
3797   Объявляет — int64 CopySize = Block.ProcessedSize;
3798   Если (DestOffset + CopySize > BytesToRead)
3800     Записывает в CopySize значение BytesToRead - DestOffset
3802   Если (SrcOffset + CopySize > Block.ProcessedSize)
3804     Записывает в CopySize значение Block.ProcessedSize - SrcOffset
3806   Вызывает check(CopySize > 0 && DestOffset >= 0 && DestOffset + CopySize <= BytesToRead)
3807   Вызывает check(SrcOffset >= 0 && SrcOffset + CopySize <= Block.ProcessedSize)
3808   Вызывает FMemory::Memcpy(Memory + DestOffset, Block.Processed + SrcOffset, CopySize)
3810   Вызывает check(Block.RefCount > 0)
```

<a id="sym-1509696"></a>

## FPakProcessedReadRequest::CancelRawRequests

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 3815 · function

```
void FPakProcessedReadRequest::CancelRawRequests()
```

Передаёт управление Owner->HandleCanceledRequest с аргументами MyCanceledBlocks, this, Offset, BytesToRead, bHasCancelled. Сам вызов записан как отдельная инструкция.

AST · строки 3815–3818

```
3817 Вызывает Owner->HandleCanceledRequest(MyCanceledBlocks, this, Offset, BytesToRead, bHasCancelled)
```

<a id="sym-1509697"></a>

## FPakProcessedReadRequest::GatherResults

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 3820 · function

```
void FPakProcessedReadRequest::GatherResults()
```

AST · строки 3820–3831

```
3823 Если (!bUserSuppliedMemory)
3825   Вызывает check(!Memory)
3826   Записывает в Memory значение (uint8*)FMemory::Malloc(BytesToRead)
3827   Вызывает INC_MEMORY_STAT_BY(STAT_AsyncFileMemory, BytesToRead)
3829 Вызывает check(Memory)
3830 Вызывает Owner->GatherResults(Memory, Offset, BytesToRead)
```

<a id="sym-1509698"></a>

## FPakProcessedReadRequest::DoneWithRawRequests

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 3833 · function

```
void FPakProcessedReadRequest::DoneWithRawRequests()
```

Передаёт управление Owner->RemoveRequest с аргументами this, Offset, BytesToRead, bHasCancelled. Сам вызов записан как отдельная инструкция.

AST · строки 3833–3836

```
3835 Вызывает Owner->RemoveRequest(this, Offset, BytesToRead, bHasCancelled)
```

<a id="sym-1509699"></a>

## FPakProcessedReadRequest::CheckCompletion

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 3838 · function

```
bool FPakProcessedReadRequest::CheckCompletion(const FPakEntry & FileEntry,int32 BlockIndex,TArray<FCachedAsyncBlock * > & Blocks)
```

AST · строки 3838–3867

```
3841 Если (!bRequestOutstanding || bHasCompleted || bHasCancelled)
3843   Возвращает false
3846 Объявляет — int64 BlockStart = int64(BlockIndex) * int64(FileEntry.CompressionBlockSize);
3847 Объявляет — int64 BlockEnd = (int64(BlockIndex) + 1) * int64(FileEntry.CompressionBlockSize);
3848 Если (Offset >= BlockEnd || Offset + BytesToRead <= BlockStart)
3850   Возвращает false
3853 Объявляет — int32 FirstBlock = IntCastChecked<int32>(Offset / FileEntry.CompressionBlockSize);
3854 Объявляет — int32 LastBlock = IntCastChecked<int32>((Offset + BytesToRead - 1) / FileEntry.CompressionBlockSize);
3855 Вызывает check(FirstBlock >= 0 && FirstBlock < Blocks.Num() && LastBlock >= 0 && LastBlock < Blocks.Num() && FirstBlock <= LastBlock)
3857 Цикл — for (int32 MyBlockIndex = FirstBlock; MyBlockIndex <= LastBlock; MyBlockIndex++)
3859   Вызывает check(Blocks[MyBlockIndex])
3860   Если (!Blocks[MyBlockIndex]->Processed)
3862     Возвращает false
3865 Записывает в bHasCompleted значение true
3866 Возвращает true
```

<a id="sym-1509700"></a>

## FAsyncIOCPUWorkTask::DoTask

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 3869 · function

```
void FAsyncIOCPUWorkTask::DoTask(ENamedThreads::Type CurrentThread,const FGraphEventRef & MyCompletionGraphEvent)
```

AST · строки 3869–3873

```
3871 Вызывает SCOPED_NAMED_EVENT(FAsyncIOCPUWorkTask_DoTask, FColor::Cyan)
3872 Вызывает Owner.DoProcessing(BlockPtr)
```

<a id="sym-1509701"></a>

## FBypassPakAsyncReadFileHandle::FBypassPakAsyncReadFileHandle

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 3892 · function

```
FBypassPakAsyncReadFileHandle::FBypassPakAsyncReadFileHandle(const FPakEntry * InFileEntry,const TRefCountPtr<FPakFile> & InPakFile,const TCHAR * Filename)
```

AST · строки 3892–3905

```
3893 Инициализирует — : PakFile(InPakFile->GetFilenameName()) , PakFileSize(InPakFile->TotalSize()) , FileEntry(*InFileEntry)
3897 Записывает в OffsetInPak значение FileEntry.Offset + FileEntry.GetSerializedSize(InPakFile->GetInfo().Version)
3898 Записывает в UncompressedFileSize значение FileEntry.UncompressedSize
3899 Объявляет — int64 CompressedFileSize = FileEntry.UncompressedSize;
3900 Вызывает check(FileEntry.CompressionMethodIndex == 0)
3901 Вызывает UE_LOGF(LogPakFile, VeryVerbose, "FPakPlatformFile::OpenAsyncRead (FBypassPakAsyncReadFileHandle)[%016llX, %016llX) %ls", OffsetInPak, OffsetInPak + CompressedFileSize, Filename)
3902 Вызывает check(PakFileSize > 0 && OffsetInPak + CompressedFileSize <= PakFileSize && OffsetInPak >= 0)
3904 Записывает в LowerHandle значение FPlatformFileManager::Get().GetPlatformPhysical().OpenAsyncRead(*InPakFile->GetFilename())
```

<a id="sym-1509702"></a>

## FBypassPakAsyncReadFileHandle::~FBypassPakAsyncReadFileHandle

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 3906 · function

```
FBypassPakAsyncReadFileHandle::~FBypassPakAsyncReadFileHandle()
```

AST · строки 3906–3909

```
3908 Операция — delete LowerHandle
```

<a id="sym-1509703"></a>

## FBypassPakAsyncReadFileHandle::SizeRequest

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 3911 · function

```
IAsyncReadRequest * FBypassPakAsyncReadFileHandle::SizeRequest(FAsyncFileCallBack * CompleteCallback=nullptr)
```

AST · строки 3911–3918

```
3913 Если (!LowerHandle)
3915   Возвращает nullptr
3917 Возвращает new FPakSizeRequest(CompleteCallback, UncompressedFileSize)
```

<a id="sym-1509704"></a>

## FBypassPakAsyncReadFileHandle::ReadRequest

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 3919 · function

```
IAsyncReadRequest * FBypassPakAsyncReadFileHandle::ReadRequest(int64 Offset,int64 BytesToRead,EAsyncIOPriorityAndFlags PriorityAndFlags=AIOP_Normal,FAsyncFileCallBack * CompleteCallback=nullptr,uint8 * UserSuppliedMemory=nullptr)
```

AST · строки 3919–3939

```
3921 Если (!LowerHandle)
3923   Возвращает nullptr
3925 Если (BytesToRead == MAX_int64)
3927   Записывает в BytesToRead значение UncompressedFileSize - Offset
3929 Вызывает check(Offset + BytesToRead <= UncompressedFileSize && Offset >= 0)
3930 Вызывает check(FileEntry.CompressionMethodIndex == 0)
3931 Вызывает check(Offset + BytesToRead + OffsetInPak <= PakFileSize)
3934 Ветка препроцессора — #if CSV_PROFILER_STATS
3935   Вызывает FPlatformAtomics::InterlockedAdd(&GTotalLoaded, BytesToRead)
3938 Возвращает LowerHandle->ReadRequest(Offset + OffsetInPak, BytesToRead, PriorityAndFlags, CompleteCallback, UserSuppliedMemory)
```

<a id="sym-1509705"></a>

## FBypassPakAsyncReadFileHandle::UsesCache

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 3940 · function

```
bool FBypassPakAsyncReadFileHandle::UsesCache()
```

Возвращает результат LowerHandle->UsesCache без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3940–3943

```
3942 Возвращает LowerHandle->UsesCache()
```

<a id="sym-1509706"></a>

## FMappedRegionPakProxy::FMappedRegionPakProxy

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 3952 · function

```
FMappedRegionPakProxy::FMappedRegionPakProxy(TSharedPtr<IMappedFileHandle> InParent,TUniquePtr<IMappedFileRegion> InLowerLevel,const FString & InDebugFilename,size_t InDebugOffsetIntoFile)
```

AST · строки 3952–3957

```
3953 Инициализирует — : IMappedFileRegion(InLowerLevel->GetMappedPtr(), InLowerLevel->GetMappedSize(), InDebugFilename, InDebugOffsetIntoFile) , Parent(InParent) , LowerLevel(MoveTemp(InLowerLevel))
3956 Пустое тело функции.
```

<a id="sym-1509707"></a>

## FMappedRegionPakProxy::PreloadHint

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 3959 · function

```
void FMappedRegionPakProxy::PreloadHint(int64 PreloadOffset=0,int64 BytesToPreload=MAX_int64)
```

Передаёт управление LowerLevel->PreloadHint с аргументами PreloadOffset, BytesToPreload. Сам вызов записан как отдельная инструкция.

AST · строки 3959–3962

```
3961 Вызывает LowerLevel->PreloadHint(PreloadOffset, BytesToPreload)
```

<a id="sym-1509708"></a>

## FMappedFilePakProxy::FMappedFilePakProxy

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 3972 · function

```
FMappedFilePakProxy::FMappedFilePakProxy(TSharedPtr<IMappedFileHandle> InLowerLevel,int64 InOffset,int64 InSize,int64 InPakSize,const TCHAR * InDebugFilename)
```

AST · строки 3972–3980

```
3973 Инициализирует — : IMappedFileHandle(InSize) , LowerLevel(MoveTemp(InLowerLevel)) , OffsetInPak(InOffset) , PakSize(InPakSize) , DebugFilename(InDebugFilename)
3979 Вызывает check(PakSize >= 0)
```

<a id="sym-1509709"></a>

## FMappedFilePakProxy::MapRegion

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 3981 · function

```
IMappedFileRegion * FMappedFilePakProxy::MapRegion(int64 Offset=0,int64 BytesToMap=MAX_int64,FFileMappingFlags Flags=EMappedFileFlags::ENone)
```

AST · строки 3981–3991

```
3984 Вызывает check(Offset < GetFileSize())
3985 Записывает в BytesToMap значение FMath::Min<int64>(BytesToMap, GetFileSize() - Offset)
3986 Вызывает check(BytesToMap > 0)
3989 Объявляет — TUniquePtr<IMappedFileRegion> LowerLevelMappedRegion = TUniquePtr<IMappedFileRegion>(LowerLevel->MapRegion(Offset + OffsetInPak, BytesToMap, Flags));
3990 Возвращает new FMappedRegionPakProxy(LowerLevel, MoveTemp(LowerLevelMappedRegion), DebugFilename, Offset + OffsetInPak)
```

<a id="sym-1509710"></a>

## MappedFileTest

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 3997 · function

```
void MappedFileTest(const TArray<FString> & Args)
```

AST · строки 3997–4017

```
3999 Объявляет — FString TestFile("../../../Engine/Config/BaseDeviceProfiles.ini");
4000 Если (Args.Num() > 0)
4002   Записывает в TestFile значение Args[0]
4005 Цикл с условием — while (true)
4007   Объявляет — TUniquePtr<IMappedFileHandle> Handle = FPlatformFileManager::Get().GetPlatformFile().OpenMappedEx(*TestFile).StealValue();
4008   Объявляет — IMappedFileRegion *Region = Handle->MapRegion();
4010   Объявляет — int64 Size = Region->GetMappedSize();
4011   Объявляет — const char* Data = (const char *)Region->GetMappedPtr();
4013   Операция — delete Region
```

<a id="sym-1509711"></a>

## FPakSimpleEncryption::AlignReadRequest

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 4045 · function

```
int64 FPakSimpleEncryption::AlignReadRequest(int64 Size)
```

Возвращает результат Align с аргументами Size, Alignment. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4045–4048

```
4047 Возвращает Align(Size, Alignment)
```

<a id="sym-1509712"></a>

## FPakSimpleEncryption::DecryptBlock

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 4050 · function

```
void FPakSimpleEncryption::DecryptBlock(void * Data,int64 Size,const FGuid & EncryptionKeyGuid)
```

AST · строки 4050–4054

```
4052 Вызывает INC_DWORD_STAT(STAT_PakCache_SyncDecrypts)
4053 Вызывает DecryptData((uint8*)Data, Size, EncryptionKeyGuid)
```

<a id="sym-1509713"></a>

## FCompressionScratchBuffers::FCompressionScratchBuffers

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 4059 · function

```
FCompressionScratchBuffers::FCompressionScratchBuffers()
```

AST · строки 4059–4065

```
4060 Инициализирует — : TempBufferSize(0) , ScratchBufferSize(0) , LastPakEntryOffset(-1) , LastDecompressedBlock(0xFFFFFFFF) , Next(nullptr)
4065 Пустое тело функции.
```

<a id="sym-1509714"></a>

## FCompressionScratchBuffers::EnsureBufferSpace

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 4078 · function

```
void FCompressionScratchBuffers::EnsureBufferSpace(int64 CompressionBlockSize,int64 ScrachSize)
```

AST · строки 4078–4090

```
4080 Если (TempBufferSize < CompressionBlockSize)
4082   Записывает в TempBufferSize значение CompressionBlockSize
4083   Записывает в TempBuffer значение MakeUnique<uint8[]>(TempBufferSize)
4085 Если (ScratchBufferSize < ScrachSize)
4087   Записывает в ScratchBufferSize значение ScrachSize
4088   Записывает в ScratchBuffer значение MakeUnique<uint8[]>(ScratchBufferSize)
```

<a id="sym-1509715"></a>

## FCompressionScratchBuffersStack::FCompressionScratchBuffersStack

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 4099 · function

```
FCompressionScratchBuffersStack::FCompressionScratchBuffersStack()
```

AST · строки 4099–4102

```
4100 Инициализирует — : bFirstInUse(false) , RecursionList(nullptr)
4102 Пустое тело функции.
```

<a id="sym-1509716"></a>

## FCompressionScratchBuffersStack::Acquire

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 4105 · function

```
FCompressionScratchBuffers * FCompressionScratchBuffersStack::Acquire()
```

AST · строки 4105–4116

```
4107 Если (!bFirstInUse)
4109   Записывает в bFirstInUse значение true
4110   Возвращает &First
4112 Объявляет — FCompressionScratchBuffers* Top = new FCompressionScratchBuffers;
4113 Записывает в Top->Next значение RecursionList
4114 Записывает в RecursionList значение Top
4115 Возвращает Top
```

<a id="sym-1509717"></a>

## FCompressionScratchBuffersStack::Release

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 4118 · function

```
void FCompressionScratchBuffersStack::Release(FCompressionScratchBuffers * Top)
```

AST · строки 4118–4132

```
4120 Вызывает check(bFirstInUse)
4121 Если (!RecursionList)
4123   Вызывает check(Top == &First)
4124   Записывает в bFirstInUse значение false
4126 Иначе
4128   Вызывает check(Top == RecursionList)
4129   Записывает в RecursionList значение Top->Next
4130   Операция — delete Top
```

<a id="sym-1509718"></a>

## FScopedCompressionScratchBuffers::FScopedCompressionScratchBuffers

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 4144 · function

```
FScopedCompressionScratchBuffers::FScopedCompressionScratchBuffers()
```

AST · строки 4144–4146

```
4145 Инициализирует — : Inner(FCompressionScratchBuffersStack::Get().Acquire())
4146 Пустое тело функции.
```

<a id="sym-1509719"></a>

## FScopedCompressionScratchBuffers::~FScopedCompressionScratchBuffers

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 4148 · function

```
FScopedCompressionScratchBuffers::~FScopedCompressionScratchBuffers()
```

AST · строки 4148–4151

```
4150 Вызывает FCompressionScratchBuffersStack::Get().Release(Inner)
```

<a id="sym-1509720"></a>

## FScopedCompressionScratchBuffers::operator ->

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 4153 · function

```
FCompressionScratchBuffers * FScopedCompressionScratchBuffers::operator ->() const
```

AST · строки 4153–4156

```
4155 Возвращает Inner
```

<a id="sym-1509721"></a>

## FPakCompressedReaderPolicy::FPakUncompressTask::DoWork

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 4182 · function

```
void FPakCompressedReaderPolicy::FPakUncompressTask::DoWork()
```

AST · строки 4182–4192

```
4185 Объявляет — int64 EncryptionSize = EncryptionPolicy::AlignReadRequest(CompressedSize);
4186 Вызывает EncryptionPolicy::DecryptBlock(CompressedBuffer, EncryptionSize, EncryptionKeyGuid)
4187 Вызывает FCompression::UncompressMemory(CompressionFormat, UncompressedBuffer, UncompressedSize, CompressedBuffer, CompressedSize)
4188 Если (CopyOut)
4190   Вызывает FMemory::Memcpy(CopyOut, UncompressedBuffer + CopyOffset, CopyLength)
```

<a id="sym-1509722"></a>

## FPakCompressedReaderPolicy::FPakUncompressTask::GetStatId

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 4194 · function

```
TStatId FPakCompressedReaderPolicy::FPakUncompressTask::GetStatId() const
```

Возвращает результат TStatId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4194–4199

```
4197 Возвращает TStatId()
```

<a id="sym-1509723"></a>

## FPakCompressedReaderPolicy::FPakCompressedReaderPolicy

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 4202 · function

```
FPakCompressedReaderPolicy::FPakCompressedReaderPolicy(const FPakFile & InPakFile,const FPakEntry & InPakEntry,TAcquirePakReaderFunction & InAcquirePakReader)
```

AST · строки 4202–4207

```
4203 Инициализирует — : PakFile(InPakFile) , PakEntry(InPakEntry) , AcquirePakReader(InAcquirePakReader)
4206 Пустое тело функции.
```

<a id="sym-1509724"></a>

## FPakCompressedReaderPolicy::~FPakCompressedReaderPolicy

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 4209 · function

```
FPakCompressedReaderPolicy::~FPakCompressedReaderPolicy()
```

AST · строки 4209–4211

```
4210 Пустое тело функции.
```

<a id="sym-1509725"></a>

## FPakCompressedReaderPolicy::FileSize

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 4220 · function

```
int64 FPakCompressedReaderPolicy::FileSize() const
```

AST · строки 4220–4223

```
4222 Возвращает PakEntry.UncompressedSize
```

<a id="sym-1509726"></a>

## FPakCompressedReaderPolicy::Serialize

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 4225 · function

```
void FPakCompressedReaderPolicy::Serialize(int64 DesiredPosition,void * V,int64 Length) const
```

AST с фрагментами · строки 4225–4362

```
4227 Объявляет — const int32 CompressionBlockSize = PakEntry.CompressionBlockSize;
4228 Объявляет — uint32 CompressionBlockIndex = (uint32)(DesiredPosition / CompressionBlockSize);
4229 Объявляет — uint8* WorkingBuffers[2];
4230 Объявляет — int64 DirectCopyStart = DesiredPosition % PakEntry.CompressionBlockSize;
4231 Объявляет — FAsyncTask<FPakUncompressTask> UncompressTask;
4232 Объявляет — FScopedCompressionScratchBuffers ScratchSpace;
4233 Объявляет — bool bStartedUncompress = false;
4235 Объявляет — FName CompressionMethod = PakFile.GetInfo().GetCompressionMethod(PakEntry.CompressionMethodIndex);
4236 Вызывает checkf(FCompression::IsFormatValid(CompressionMethod), TEXT("Attempting to use compression format %s when loading a file from a .pak, but that compression format is not available.\n") TEXT("If you are running a program (like UnrealPak) you may need to pass the .uproject on the commandline so the plugin can be found.\n") TEXT("It's also possible that a necessary compression plugin has not been loaded yet, and this file needs to be forced to use zlib compression.\n") TEXT("Unfortunately, the code that can check this does not have the context of the filename that is being read. You will need to look in the callstack in a debugger.\n") TEXT("See ExtensionsToNotUsePluginCompression in [Pak] section of Engine.ini to add more extensions."), *CompressionMethod.ToString())
4245 Объявляет — int64 WorkingBufferRequiredSize;
4246 Если (!FCompression::GetMaximumCompressedSize(CompressionMethod, WorkingBufferRequiredSize, CompressionBlockSize))
4249   Вызывает LowLevelFatalError(TEXT("Failed to get compressed size for compression method: %s. Check plugin is loaded."), *CompressionMethod.ToString())
4252 Если ( CompressionMethod != NAME_Oodle )
4256   Объявляет — double SlopMultiplier = 1.1f;
4257   Записывает в WorkingBufferRequiredSize значение (int64)((double)WorkingBufferRequiredSize * SlopMultiplier )
4260 Записывает в WorkingBufferRequiredSize значение EncryptionPolicy::AlignReadRequest(WorkingBufferRequiredSize)
4261 Объявляет — const bool bExistingScratchBufferValid = ScratchSpace->TempBufferSize >= CompressionBlockSize;
4262 Вызывает ScratchSpace->EnsureBufferSpace(CompressionBlockSize, WorkingBufferRequiredSize * 2)
4263 Записывает в WorkingBuffers[0] значение ScratchSpace->ScratchBuffer.Get()
4264 Записывает в WorkingBuffers[1] значение ScratchSpace->ScratchBuffer.Get() + WorkingBufferRequiredSize
4266 Объявляет — FSharedPakReader PakReader = AcquirePakReader();
4268 Цикл с условием — while (Length > 0)
4270   Объявляет — const FPakCompressedBlock& Block = PakEntry.CompressionBlocks[CompressionBlockIndex];
4271   Объявляет — int64 Pos = CompressionBlockIndex * CompressionBlockSize;
4272   Объявляет — int64 CompressedBlockSize = Block.CompressedEnd - Block.CompressedStart;
4273   Объявляет — int64 UncompressedBlockSize = FMath::Min<int64>(PakEntry.UncompressedSize - Pos, PakEntry.CompressionBlockSize);
4275   Если (CompressedBlockSize > UncompressedBlockSize)
4277     Вызывает UE_LOG(LogPakFile, Verbose, TEXT("Bigger compressed? Block[%d]: %" INT64_FMT " -> %" INT64_FMT " > %" INT64_FMT " [%" INT64_FMT " min %d]"), CompressionBlockIndex, Block.CompressedStart, Block.CompressedEnd, UncompressedBlockSize, PakEntry.UncompressedSize - Pos, PakEntry.CompressionBlockSize)
4281   Объявляет — int64 ReadSize = EncryptionPolicy::AlignReadRequest(CompressedBlockSize);
4282   Объявляет — int64 WriteSize = FMath::Min<int64>(UncompressedBlockSize - DirectCopyStart, Length);
4284   Объявляет — const bool bCurrentScratchTempBufferValid = bExistingScratchBufferValid && !bStartedUncompress // ensure this object was the last reader from the scratch buffer and the last thing it decompressed was this block. && (ScratchSpace->LastPakEntryOffset == PakEntry.Offset) && (ScratchSpace->LastPakIndexHash == PakFile.GetInfo().IndexHash) && (ScratchSpace->LastDecompressedBlock == CompressionBlockIndex) // ensure the previous decompression destination was the scratch buffer. && !(DirectCopyStart == 0 && Length >= CompressionBlockSize);
4293   Если (bCurrentScratchTempBufferValid)
4296     Вызывает FMemory::Memcpy(V, ScratchSpace->TempBuffer.Get() + DirectCopyStart, WriteSize)
4298   Иначе
4300     Вызывает PakReader->Seek(Block.CompressedStart + (PakFile.GetInfo().HasRelativeCompressedChunkOffsets() ? PakEntry.Offset : 0))
4301     Вызывает PakReader->Serialize(WorkingBuffers[CompressionBlockIndex & 1], ReadSize)
4302     Если (bStartedUncompress)
4304       Вызывает UncompressTask.EnsureCompletion()
4305       Записывает в bStartedUncompress значение false
4308     Объявляет — FPakUncompressTask& TaskDetails = UncompressTask.GetTask();
4309     Записывает в TaskDetails.EncryptionKeyGuid значение PakFile.GetInfo().EncryptionKeyGuid
4311     Если (DirectCopyStart == 0 && Length >= CompressionBlockSize)
4314       Записывает в TaskDetails.CompressionFormat значение CompressionMethod
4315       Записывает в TaskDetails.UncompressedBuffer значение (uint8*)V
4316       Записывает в TaskDetails.UncompressedSize значение IntCastChecked<int32>(UncompressedBlockSize)
4317       Записывает в TaskDetails.CompressedBuffer значение WorkingBuffers[CompressionBlockIndex & 1]
4318       Записывает в TaskDetails.CompressedSize значение IntCastChecked<int32>(CompressedBlockSize)
4319       Записывает в TaskDetails.CopyOut значение nullptr
4320       Записывает в ScratchSpace->LastDecompressedBlock значение 0xFFFFFFFF
4321       Записывает в ScratchSpace->LastPakIndexHash значение FSHAHash()
4322       Записывает в ScratchSpace->LastPakEntryOffset значение -1
4324     Иначе
4327       Записывает в TaskDetails.CompressionFormat значение CompressionMethod
4328       Записывает в TaskDetails.UncompressedBuffer значение ScratchSpace->TempBuffer.Get()
4329       Записывает в TaskDetails.UncompressedSize значение IntCastChecked<int32>(UncompressedBlockSize)
4330       Записывает в TaskDetails.CompressedBuffer значение WorkingBuffers[CompressionBlockIndex & 1]
4331       Записывает в TaskDetails.CompressedSize значение IntCastChecked<int32>(CompressedBlockSize)
4332       Записывает в TaskDetails.CopyOut значение V
4333       Записывает в TaskDetails.CopyOffset значение DirectCopyStart
4334       Записывает в TaskDetails.CopyLength значение WriteSize
4335       Записывает в ScratchSpace->LastDecompressedBlock значение CompressionBlockIndex
4336       Записывает в ScratchSpace->LastPakIndexHash значение PakFile.GetInfo().IndexHash
4337       Записывает в ScratchSpace->LastPakEntryOffset значение PakEntry.Offset
4340     Если (Length == WriteSize)
4342       Вызывает UncompressTask.StartSynchronousTask()
4344     Иначе
4346       Вызывает UncompressTask.StartBackgroundTask()
4349     Записывает в bStartedUncompress значение true
4352   Записывает в V значение (void*)((uint8*)V + WriteSize)
4353   Обновляет Length операцией -= с WriteSize
4354   Записывает в DirectCopyStart значение 0
4355   Операция — ++CompressionBlockIndex
4358 Если (bStartedUncompress)
4360   Вызывает UncompressTask.EnsureCompletion()
```

<a id="sym-1509727"></a>

## FPakEntry::VerifyPakEntriesMatch

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 4365 · function

```
bool FPakEntry::VerifyPakEntriesMatch(const FPakEntry & FileEntryA,const FPakEntry & FileEntryB)
```

AST · строки 4365–4389

```
4367 Объявляет — bool bResult = true;
4368 Если (FileEntryA.Size != FileEntryB.Size)
4370   Вызывает UE_LOGF(LogPakFile, Error, "Pak header file size mismatch, got: %lld, expected: %lld", FileEntryB.Size, FileEntryA.Size)
4371   Записывает в bResult значение false
4373 Если (FileEntryA.UncompressedSize != FileEntryB.UncompressedSize)
4375   Вызывает UE_LOGF(LogPakFile, Error, "Pak header uncompressed file size mismatch, got: %lld, expected: %lld", FileEntryB.UncompressedSize, FileEntryA.UncompressedSize)
4376   Записывает в bResult значение false
4378 Если (FileEntryA.CompressionMethodIndex != FileEntryB.CompressionMethodIndex)
4380   Вызывает UE_LOGF(LogPakFile, Error, "Pak header file compression method mismatch, got: %d, expected: %d", FileEntryB.CompressionMethodIndex, FileEntryA.CompressionMethodIndex)
4381   Записывает в bResult значение false
4383 Если (FMemory::Memcmp(FileEntryA.Hash, FileEntryB.Hash, sizeof(FileEntryA.Hash)) != 0)
4385   Вызывает UE_LOGF(LogPakFile, Error, "Pak file hash does not match its index entry")
4386   Записывает в bResult значение false
4388 Возвращает bResult
```

<a id="sym-1509728"></a>

## FSharedPakReader::FSharedPakReader

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 4393 · function

```
FSharedPakReader::FSharedPakReader(FArchive * InArchive,FPakFile * InPakFile)
```

AST · строки 4393–4398

```
4394 Инициализирует — : Archive(InArchive) , PakFile(InPakFile)
4397 Вызывает check(PakFile)
```

<a id="sym-1509729"></a>

## FSharedPakReader::~FSharedPakReader

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 4400 · function

```
FSharedPakReader::~FSharedPakReader()
```

AST · строки 4400–4407

```
4402 Если (Archive)
4404   Вызывает PakFile->ReturnSharedReader(Archive)
4405   Записывает в Archive значение nullptr
```

<a id="sym-1509730"></a>

## FSharedPakReader::FSharedPakReader

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 4409 · function

```
FSharedPakReader::FSharedPakReader(FSharedPakReader && Other)
```

AST · строки 4409–4415

```
4410 Инициализирует — : Archive(Other.Archive) , PakFile(Other.PakFile)
4413 Записывает в Other.Archive значение nullptr
4414 Записывает в Other.PakFile значение nullptr
```

<a id="sym-1509731"></a>

## FSharedPakReader::operator =

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 4417 · function

```
FSharedPakReader & FSharedPakReader::operator =(FSharedPakReader && Other)
```

Границы Ctags · строки 4417–4431

```
4419 Если (Archive)
4421   Вызывает PakFile->ReturnSharedReader(Archive)
4424 Записывает в Archive значение Other.Archive
4425 Записывает в PakFile значение Other.PakFile
4427 Записывает в Other.Archive значение nullptr
4428 Записывает в Other.PakFile значение nullptr
4430 Возвращает *this
```

<a id="sym-1509732"></a>

## FPakExec::FPakExec

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 4442 · function

```
FPakExec::FPakExec(FPakPlatformFile & InPlatformFile)
```

AST · строки 4442–4444

```
4443 Инициализирует — : PlatformFile(InPlatformFile)
4444 Пустое тело функции.
```

<a id="sym-1509733"></a>

## FPakExec::Exec_Dev

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 4448 · function

```
bool FPakExec::Exec_Dev(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 4448–4476

```
4450 Если (FParse::Command(&Cmd, TEXT("Mount")))
4452   Вызывает PlatformFile.HandleMountCommand(Cmd, Ar)
4453   Возвращает true
4455 Иначе
4455   Если (FParse::Command(&Cmd, TEXT("Unmount")))
4457     Вызывает PlatformFile.HandleUnmountCommand(Cmd, Ar)
4458     Возвращает true
4460   Иначе
4460     Если (FParse::Command(&Cmd, TEXT("PakList")))
4462       Вызывает PlatformFile.HandlePakListCommand(Cmd, Ar)
4463       Возвращает true
4465     Иначе
4465       Если (FParse::Command(&Cmd, TEXT("PakCorrupt")))
4467         Вызывает PlatformFile.HandlePakCorruptCommand(Cmd, Ar)
4468         Возвращает true
4470       Иначе
4470         Если (FParse::Command(&Cmd, TEXT("ReloadPakReaders")))
4472           Вызывает PlatformFile.HandleReloadPakReadersCommand(Cmd, Ar)
4473           Возвращает true
4475 Возвращает false
```

<a id="sym-1509734"></a>

## FPakPlatformFile::HandleMountCommand

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 4480 · function

```
void FPakPlatformFile::HandleMountCommand(const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 4480–4488

```
4482 Объявляет — const FString PakFilename = FParse::Token(Cmd, false);
4483 Если (!PakFilename.IsEmpty())
4485   Объявляет — const FString MountPoint = FParse::Token(Cmd, false);
4486   Вызывает Mount(*PakFilename, 0, MountPoint.IsEmpty() ? NULL : *MountPoint)
```

<a id="sym-1509735"></a>

## FPakPlatformFile::HandleUnmountCommand

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 4490 · function

```
void FPakPlatformFile::HandleUnmountCommand(const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 4490–4497

```
4492 Объявляет — const FString PakFilename = FParse::Token(Cmd, false);
4493 Если (!PakFilename.IsEmpty())
4495   Вызывает Unmount(*PakFilename)
```

<a id="sym-1509736"></a>

## FPakPlatformFile::HandlePakListCommand

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 4499 · function

```
void FPakPlatformFile::HandlePakListCommand(const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 4499–4507

```
4501 Объявляет — TArray<FPakListEntry> Paks;
4502 Вызывает GetMountedPaks(Paks)
4503 Перебор — for (auto Pak : Paks)
4505   Вызывает Ar.Logf(TEXT("%s Mounted to %s"), *Pak.PakFile->GetFilename(), *Pak.PakFile->GetMountPoint())
```

<a id="sym-1509737"></a>

## FPakPlatformFile::HandlePakCorruptCommand

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 4509 · function

```
void FPakPlatformFile::HandlePakCorruptCommand(const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 4509–4514

```
4511 Ветка препроцессора — #if USE_PAK_PRECACHE
4512   Вызывает FPakPrecacher::Get().SimulatePakFileCorruption()
```

<a id="sym-1509738"></a>

## FPakPlatformFile::HandleReloadPakReadersCommand

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 4516 · function

```
void FPakPlatformFile::HandleReloadPakReadersCommand(const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 4516–4524

```
4518 Объявляет — TArray<FPakListEntry> Paks;
4519 Вызывает GetMountedPaks(Paks)
4520 Перебор — for (FPakListEntry& Pak : Paks)
4522   Вызывает Pak.PakFile->RecreatePakReaders(LowerLevel)
```

<a id="sym-1509739"></a>

## UE::PakFile::Private::FHandleMountPaksExDelegate::HandleDelegate

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 4534 · prototype

```
bool UE::PakFile::Private::FHandleMountPaksExDelegate::HandleDelegate(FPakPlatformFile * Self,TArrayView<UE::FMountPaksExArgs> MountArgs)
```

[Разбор связанной реализации](symbols-1510.md#sym-1509823)

<a id="sym-1509740"></a>

## FPakPlatformFile::FPakPlatformFile

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 4538 · function

```
FPakPlatformFile::FPakPlatformFile()
```

AST · строки 4538–4543

```
4539 Инициализирует — : LowerLevel(NULL) , bSigned(false)
4542 Вызывает UE::FEncryptionKeyManager::Get().OnKeyAdded().AddRaw(this, &FPakPlatformFile::RegisterEncryptionKey)
```

<a id="sym-1509741"></a>

## FPakPlatformFile::~FPakPlatformFile

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 4545 · function

```
FPakPlatformFile::~FPakPlatformFile()
```

AST · строки 4545–4570

```
4547 Вызывает UE_LOGF(LogPakFile, Log, "Destroying PakPlatformFile")
4549 Вызывает FTSTicker::RemoveTicker(RetireReadersHandle)
4551 Вызывает UE::FEncryptionKeyManager::Get().OnKeyAdded().RemoveAll(this)
4552 Вызывает FCoreDelegates::OnFEngineLoopInitComplete.RemoveAll(this)
4554 Вызывает FCoreDelegates::OnMountAllPakFiles.Unbind()
4555 Вызывает FCoreDelegates::MountPak.Unbind()
4556 Вызывает FCoreDelegates::MountPaksEx.Unbind()
4557 Вызывает FCoreDelegates::OnUnmountPak.Unbind()
4558 Вызывает FCoreDelegates::OnOptimizeMemoryUsageForMountedPaks.Unbind()
4560 Ветка препроцессора — #if USE_PAK_PRECACHE
4561   Вызывает FPakPrecacher::Shutdown()
4564 Объявляет — UE::TScopeLock ScopedLock(PakListCritical);
4565 Цикл — for (int32 PakFileIndex = 0; PakFileIndex < PakFiles.Num(); PakFileIndex++)
4567   Вызывает PakFiles[PakFileIndex].PakFile.SafeRelease()
```

<a id="sym-1509742"></a>

## FPakPlatformFile::IsNonPakFilenameAllowed

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 4572 · function

```
bool FPakPlatformFile::IsNonPakFilenameAllowed(const FString & InFilename)
```

AST с фрагментами · строки 4572–4640

```
4574 Объявляет — bool bAllowed = true;
4576 Ветка препроцессора — #if EXCLUDE_NONPAK_UE_EXTENSIONS
4578   Ветка препроцессора — #if !UE_BUILD_SHIPPING
4583     Если (bProcessHasEverMountedAPakFile.load(std::memory_order_relaxed))
4586       Объявляет — FName Ext = FName(*FPaths::GetExtension(InFilename));
4587       Записывает в bAllowed значение !ExcludedNonPakExtensions.Contains(Ext)
4588       Вызывает UE_CLOGF(!bAllowed, LogPakFile, VeryVerbose, "Access to file '%ls' is limited to pak contents due to file extension being listed in ExcludedNonPakExtensions.", *InFilename)
4592   Объявляет — bool bIsIniFile = InFilename.EndsWith(IniFileExtension);
4593   Ветка препроцессора — #if DISABLE_NONUFS_INI_WHEN_COOKED
4594     Объявляет — bool bSkipIniFile = bIsIniFile && !InFilename.EndsWith(GameUserSettingsIniFilename);
4595     Если (FPlatformProperties::RequiresCookedData() && bSkipIniFile)
4597       Записывает в bAllowed значение false
4600   Ветка препроцессора — #if ALLOW_INI_OVERRIDE_FROM_COMMANDLINE
4601     Объявляет — FString FileList;
4602     Если (bIsIniFile && FParse::Value(FCommandLine::Get(), TEXT("-iniFile="), FileList, false))
4604       Объявляет — TArray<FString> Files;
4605       Вызывает FileList.ParseIntoArray(Files, TEXT(","), true)
4606       Цикл — for (int32 Index = 0; Index < Files.Num(); Index++)
4608         Если (InFilename == Files[Index])
4610           Записывает в bAllowed значение true
4611           Вызывает UE_LOGF(LogPakFile, Log, " Override -inifile: %ls", *InFilename)
4612           Выходит из ближайшего цикла или switch — break;
4617   Ветка препроцессора — #if !DISABLE_CHEAT_CVARS && !UE_BUILD_SHIPPING
4618     Если (bIsIniFile && !bAllowed)
4620       Объявляет — FString OverrideConsoleVariablesPath;
4621       Вызывает FParse::Value(FCommandLine::Get(), TEXT("-cvarsini="), OverrideConsoleVariablesPath)
4623       Если (!OverrideConsoleVariablesPath.IsEmpty() && InFilename == OverrideConsoleVariablesPath)
4625         Записывает в bAllowed значение true
4630   Объявляет — FFilenameSecurityDelegate& FilenameSecurityDelegate = GetFilenameSecurityDelegate();
4631   Если (bAllowed)
4633     Если (FilenameSecurityDelegate.IsBound())
4635       Записывает в bAllowed значение FilenameSecurityDelegate.Execute(*InFilename)
4635       Операция — ;
4639   Возвращает bAllowed
```

<a id="sym-1509743"></a>

## FPakPlatformFile::IsPakFileInstalled

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 4643 · function

```
bool FPakPlatformFile::IsPakFileInstalled(const FString & InFilename)
```

AST · строки 4643–4662

```
4645 Ветка препроцессора — #if ENABLE_PLATFORM_CHUNK_INSTALL
4646   Объявляет — IPlatformChunkInstall* ChunkInstall = FPlatformMisc::GetPlatformChunkInstall();
4647   Если (ChunkInstall)
4650     Объявляет — int32 PakchunkIndex = GetPakchunkIndexFromPakFile(InFilename);
4651     Если (PakchunkIndex != INDEX_NONE)
4653       Если (ChunkInstall->GetPakchunkLocation(PakchunkIndex) == EChunkLocation::NotAvailable)
4655         Возвращает false
4661 Возвращает true
```

<a id="sym-1509744"></a>

## TOpenMappedExImpl

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 4666 · function

```
FOpenMappedResult TOpenMappedExImpl(FPakPlatformFile * pThis,const TCHAR * Filename,OpenOptionsType OpenOptions,int64 MaximumSize,FOpenMappedResult (IPlatformFile::* LowLevelOpenMappedEx)(const TCHAR *,OpenOptionsType,int64))
```

AST с фрагментами · строки 4666–4720

```
4670 Объявляет — MSVC_PRAGMA(warning(push))
4671 Вызывает MSVC_PRAGMA(warning(disable : 6001))
4673 Если (!GMMIO_Enable)
4675   Возвращает MakeError(TEXT("Memory mapped IO is not enabled on this platform"))
4678 Ветка препроцессора — #if !UE_BUILD_SHIPPING
4679   Если (pThis->bLookLooseFirst && pThis->IsNonPakFilenameAllowed(Filename))
4681     Объявляет — FOpenMappedResult Result = (pThis->LowerLevel->*LowLevelOpenMappedEx)(Filename, OpenOptions, MaximumSize);
4682     Если (Result.HasValue())
4684       Возвращает MakeValue(Result.StealValue())
4690 Объявляет — FPakEntry FileEntry;
4691 Объявляет — TRefCountPtr<FPakFile> PakEntry;
4692 Если (pThis->FindFileInPakFiles(Filename, &PakEntry, &FileEntry) && PakEntry.IsValid())
4694   Если (FileEntry.CompressionMethodIndex != 0 || (FileEntry.Flags & FPakEntry::Flag_Encrypted) != 0)
4696     Возвращает MakeError(FString::Printf(TEXT("Can't map compressed or encrypted file '%s'"), Filename))
4698   Объявляет — FScopeLock Lock(&PakEntry->MappedFileHandleCriticalSection);
4699   Если (!PakEntry->MappedFileHandle)
4701     Объявляет — FOpenMappedResult Result = (pThis->LowerLevel->*LowLevelOpenMappedEx)(*PakEntry->GetFilename(), OpenOptions, MaximumSize);
4702     Если (Result.HasError())
4704       Возвращает MakeError(Result.StealError())
4707     Записывает в PakEntry->MappedFileHandle значение TSharedPtr<IMappedFileHandle>(Result.StealValue().Release())
4710   Возвращает MakeValue(new FMappedFilePakProxy(PakEntry->MappedFileHandle, FileEntry.Offset + FileEntry.GetSerializedSize(PakEntry->GetInfo().Version), FileEntry.UncompressedSize, PakEntry->TotalSize(), Filename))
4712 Если (pThis->IsNonPakFilenameAllowed(Filename))
4714   Возвращает (pThis->LowerLevel->*LowLevelOpenMappedEx)(Filename, OpenOptions, MaximumSize)
4716 Возвращает MakeError(FString::Printf(TEXT("Failed to open mapped file '%s'"), Filename))
4719 Объявляет — MSVC_PRAGMA(warning(pop))
```

<a id="sym-1509745"></a>

## FPakPlatformFile::OpenMappedEx

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 4722 · function

```
FOpenMappedResult FPakPlatformFile::OpenMappedEx(const TCHAR * Filename,EOpenReadFlags OpenOptions,int64 MaximumSize)
```

Возвращает результат TOpenMappedExImpl с аргументами this, Filename, OpenOptions, MaximumSize, &IPlatformFile::OpenMappedEx. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4722–4725

```
4724 Возвращает TOpenMappedExImpl(this, Filename, OpenOptions, MaximumSize, &IPlatformFile::OpenMappedEx)
```

<a id="sym-1509746"></a>

## FPakPlatformFile::OpenMappedEx2

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 4727 · function

```
FOpenMappedResult FPakPlatformFile::OpenMappedEx2(const TCHAR * Filename,EOpenMappedFlags OpenOptions,int64 MaximumSize)
```

Возвращает результат TOpenMappedExImpl с аргументами this, Filename, OpenOptions, MaximumSize, &IPlatformFile::OpenMappedEx2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4727–4730

```
4729 Возвращает TOpenMappedExImpl(this, Filename, OpenOptions, MaximumSize, &IPlatformFile::OpenMappedEx2)
```

<a id="sym-1509747"></a>

## FPakPlatformFile::OpenAsyncRead

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 4732 · function

```
IAsyncReadFileHandle * FPakPlatformFile::OpenAsyncRead(const TCHAR * Filename,bool bAllowWrite)
```

AST · строки 4732–4766

```
4734 Вызывает CSV_SCOPED_TIMING_STAT(FileIOVerbose, PakOpenAsyncRead)
4735 Ветка препроцессора — #if USE_PAK_PRECACHE
4736   Если (FPlatformProcess::SupportsMultithreading() && GPakCache_Enable > 0)
4738     Объявляет — FPakEntry FileEntry;
4739     Объявляет — TRefCountPtr<FPakFile> PakFile;
4740     Объявляет — bool bFoundEntry = FindFileInPakFiles(Filename, &PakFile, &FileEntry);
4741     Если (bFoundEntry && PakFile && PakFile->GetFilenameName() != NAME_None)
4743       Ветка препроцессора — #if PAK_TRACKER
4744         Вызывает TrackPak(Filename, &FileEntry)
4747       Возвращает new FPakAsyncReadFileHandle(&FileEntry, PakFile, Filename)
4750   Ветка препроцессора — #elif PLATFORM_BYPASS_PAK_PRECACHE
4752     Объявляет — FPakEntry FileEntry;
4753     Объявляет — TRefCountPtr<FPakFile> PakFile;
4754     Объявляет — bool bFoundEntry = FindFileInPakFiles(Filename, &PakFile, &FileEntry);
4755     Если (bFoundEntry && PakFile && PakFile->GetFilenameName() != NAME_None && FileEntry.CompressionMethodIndex == 0 && !FileEntry.IsEncrypted())
4757       Ветка препроцессора — #if PAK_TRACKER
4758         Вызывает TrackPak(Filename, &FileEntry)
4760       Возвращает new FBypassPakAsyncReadFileHandle(&FileEntry, PakFile, Filename)
4765 Возвращает IPlatformFile::OpenAsyncRead(Filename, bAllowWrite)
```

<a id="sym-1509748"></a>

## FPakPlatformFile::SetAsyncMinimumPriority

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 4768 · function

```
void FPakPlatformFile::SetAsyncMinimumPriority(EAsyncIOPriorityAndFlags Priority)
```

AST · строки 4768–4778

```
4770 Ветка препроцессора — #if USE_PAK_PRECACHE
4771   Если (FPlatformProcess::SupportsMultithreading() && GPakCache_Enable > 0)
4773     Вызывает FPakPrecacher::Get().SetAsyncMinimumPriority(Priority)
4775   Ветка препроцессора — #elif PLATFORM_BYPASS_PAK_PRECACHE
4776     Вызывает IPlatformFile::GetPlatformPhysical().SetAsyncMinimumPriority(Priority)
```

<a id="sym-1509749"></a>

## FPakPlatformFile::Tick

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 4780 · function

```
void FPakPlatformFile::Tick()
```

AST · строки 4780–4831

```
4782 Ветка препроцессора — #if USE_PAK_PRECACHE && CSV_PROFILER_STATS
4783   Если (PakPrecacherSingleton != nullptr)
4785     Вызывает CSV_CUSTOM_STAT(FileIOVerbose, PakPrecacherRequests, FPakPrecacher::Get().GetRequestCount(), ECsvCustomStatOp::Set)
4786     Вызывает CSV_CUSTOM_STAT(FileIOVerbose, PakPrecacherHotBlocksCount, (int32)GPreCacheHotBlocksCount, ECsvCustomStatOp::Set)
4787     Вызывает CSV_CUSTOM_STAT(FileIOVerbose, PakPrecacherColdBlocksCount, (int32)GPreCacheColdBlocksCount, ECsvCustomStatOp::Set)
4788     Вызывает CSV_CUSTOM_STAT(FileIOVerbose, PakPrecacherTotalLoadedMB, (int32)(GPreCacheTotalLoaded / (1024 * 1024)), ECsvCustomStatOp::Set)
4789     Вызывает CSV_CUSTOM_STAT(FileIO, PakPrecacherBlockMemoryMB, (int32)(FPakPrecacher::Get().GetBlockMemory() / (1024 * 1024)), ECsvCustomStatOp::Set)
4791     Если (GPreCacheTotalLoadedLastTick != 0)
4793       Объявляет — int64 diff = GPreCacheTotalLoaded - GPreCacheTotalLoadedLastTick;
4794       Обновляет diff операцией /= с 1024
4795       Вызывает CSV_CUSTOM_STAT(FileIO, PakPrecacherPerFrameKB, (int32)diff, ECsvCustomStatOp::Set)
4797     Записывает в GPreCacheTotalLoadedLastTick значение GPreCacheTotalLoaded
4799     Вызывает CSV_CUSTOM_STAT(FileIOVerbose, PakPrecacherSeeks, (int32)GPreCacheSeeks, ECsvCustomStatOp::Set)
4800     Вызывает CSV_CUSTOM_STAT(FileIOVerbose, PakPrecacherBadSeeks, (int32)GPreCacheBadSeeks, ECsvCustomStatOp::Set)
4801     Вызывает CSV_CUSTOM_STAT(FileIOVerbose, PakPrecacherContiguousReads, (int32)GPreCacheContiguousReads, ECsvCustomStatOp::Set)
4803     Вызывает CSV_CUSTOM_STAT(FileIOVerbose, PakLoads, (int32)PakPrecacherSingleton->Get().GetLoads(), ECsvCustomStatOp::Set)
4807 Ветка препроцессора — #if TRACK_DISK_UTILIZATION && CSV_PROFILER_STATS
4808   Вызывает CSV_CUSTOM_STAT(DiskIO, OutstandingIORequests, int32(GDiskUtilizationTracker.GetOutstandingRequests()), ECsvCustomStatOp::Set)
4809   Вызывает CSV_CUSTOM_STAT(DiskIO, BusyTime, float(GDiskUtilizationTracker.GetShortTermStats().GetTotalIOTimeInSeconds()), ECsvCustomStatOp::Set)
4810   Вызывает CSV_CUSTOM_STAT(DiskIO, IdleTime, float(GDiskUtilizationTracker.GetShortTermStats().GetTotalIdleTimeInSeconds()), ECsvCustomStatOp::Set)
4813 Ветка препроцессора — #if CSV_PROFILER_STATS
4815   Объявляет — int64 LocalTotalLoaded = GTotalLoaded;
4816   Если (IoDispatcherFileBackend.IsValid())
4818     Обновляет LocalTotalLoaded операцией += с FIoDispatcher::Get().GetTotalLoaded()
4821   Вызывает CSV_CUSTOM_STAT(FileIOVerbose, TotalLoadedMB, (int32)(LocalTotalLoaded / (1024 * 1024)), ECsvCustomStatOp::Set)
4822   Если (GTotalLoadedLastTick != 0)
4824     Объявляет — int64 diff = LocalTotalLoaded - GTotalLoadedLastTick;
4825     Обновляет diff операцией /= с 1024
4826     Вызывает CSV_CUSTOM_STAT(FileIO, PerFrameKB, (int32)diff, ECsvCustomStatOp::Set)
4828   Записывает в GTotalLoadedLastTick значение LocalTotalLoaded
```

<a id="sym-1509750"></a>

## FPakPlatformFile::TrackPak

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 4834 · function

```
void FPakPlatformFile::TrackPak(const TCHAR * Filename,const FPakEntry * PakEntry)
```

AST · строки 4834–4842

```
4836 Объявляет — FString Key(Filename);
4838 Если (!GPakSizeMap.Find(Key))
4840   Вызывает GPakSizeMap.Add(Key, PakEntry->Size)
```

<a id="sym-1509751"></a>

## FPakPlatformFile::GetPakSignatureFile

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 4845 · function

```
TSharedPtr<const FPakSignatureFile,ESPMode::ThreadSafe> FPakPlatformFile::GetPakSignatureFile(const TCHAR * InFilename)
```

AST · строки 4845–4904

```
4847 Объявляет — FName FilenameFName(InFilename);
4849 Объявляет — FScopeLock Lock(&PakSignatureFileCacheLock);
4850 Если (TSharedPtr<const FPakSignatureFile, ESPMode::ThreadSafe>* ExistingSignatureFile = PakSignatureFileCache.Find(FilenameFName))
4852   Возвращает *ExistingSignatureFile
4856 Объявляет — static FRSAKeyHandle PublicKey = []() -> FRSAKeyHandle { TDelegate<void(TArray<uint8>&, TArray<uint8>&)>& Delegate = FCoreDelegates::GetPakSigningKeysDelegate(); if (Delegate.IsBound()) { TArray<uint8> Exponent; TArray<uint8> Modulus; Delegate.Execute(Exponent, Modulus); return FRSA::CreateKey(Exponent, TArray<uint8>(), Modulus); } return InvalidRSAKeyHandle; }();
4869 Объявляет — TSharedPtr<FPakSignatureFile, ESPMode::ThreadSafe> NewSignatureFile;
4871 Если (PublicKey != InvalidRSAKeyHandle)
4873   Объявляет — FString SignaturesFilename = FPaths::ChangeExtension(InFilename, TEXT("sig"));
4874   Объявляет — TUniquePtr<FArchive> Reader(IFileManager::Get().CreateFileReader(*SignaturesFilename));
4875   Если (Reader != nullptr)
4877     Записывает в NewSignatureFile значение MakeShared<FPakSignatureFile, ESPMode::ThreadSafe>()
4878     Вызывает NewSignatureFile->Serialize(*Reader)
4880     Если (!NewSignatureFile->DecryptSignatureAndValidate(PublicKey, InFilename))
4884       Вызывает NewSignatureFile.Reset()
4888     Объявляет — FScopeLock Lock(&PakSignatureFileCacheLock);
4889     Если (TSharedPtr<const FPakSignatureFile, ESPMode::ThreadSafe>* ExistingSignatureFile = PakSignatureFileCache.Find(FilenameFName))
4891       Возвращает *ExistingSignatureFile
4893     Вызывает PakSignatureFileCache.Add(FilenameFName, NewSignatureFile)
4896   Иначе
4898     Вызывает UE_LOGF(LogPakFile, Warning, "Couldn't find pak signature file '%ls'", InFilename)
4899     Вызывает BroadcastPakPrincipalSignatureTableCheckFailure(InFilename)
4903 Возвращает NewSignatureFile
```

<a id="sym-1509752"></a>

## FPakPlatformFile::GetPakSignatureFile::__anon358910c81702

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 4857 · function

```
FRSAKeyHandle FPakPlatformFile::GetPakSignatureFile::__anon358910c81702()
```

Лямбда AST · строки 4857–4867

```
4856 Захват лямбды — []
4858 Объявляет — TDelegate<void(TArray<uint8>&, TArray<uint8>&)>& Delegate = FCoreDelegates::GetPakSigningKeysDelegate();
4859 Если (Delegate.IsBound())
4861   Объявляет — TArray<uint8> Exponent;
4862   Объявляет — TArray<uint8> Modulus;
4863   Вызывает Delegate.Execute(Exponent, Modulus)
4864   Возвращает FRSA::CreateKey(Exponent, TArray<uint8>(), Modulus)
4866 Возвращает InvalidRSAKeyHandle
```

<a id="sym-1509753"></a>

## FPakPlatformFile::RemoveCachedPakSignaturesFile

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 4906 · function

```
void FPakPlatformFile::RemoveCachedPakSignaturesFile(const TCHAR * InFilename)
```

AST · строки 4906–4911

```
4908 Объявляет — FName FilenameFName(InFilename);
4909 Объявляет — FScopeLock Lock(&PakSignatureFileCacheLock);
4910 Вызывает PakSignatureFileCache.Remove(FilenameFName)
```

<a id="sym-1509754"></a>

## FPakPlatformFile::GetPakEncryptionKey

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 4913 · function

```
void FPakPlatformFile::GetPakEncryptionKey(FAES::FAESKey & OutKey,const FGuid & InEncryptionKeyGuid)
```

AST · строки 4913–4928

```
4915 Вызывает OutKey.Reset()
4917 Если (!UE::FEncryptionKeyManager::Get().TryGetKey(InEncryptionKeyGuid, OutKey))
4919   Если (!InEncryptionKeyGuid.IsValid() && FCoreDelegates::GetPakEncryptionKeyDelegate().IsBound())
4921     Вызывает FCoreDelegates::GetPakEncryptionKeyDelegate().Execute(OutKey.Key)
4923   Иначе
4925     Вызывает UE_LOGF(LogPakFile, Fatal, "Failed to find requested encryption key %ls", *InEncryptionKeyGuid.ToString())
```

<a id="sym-1509755"></a>

## FPakPlatformFile::IterateDirectoryStat

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 4930 · function

```
bool FPakPlatformFile::IterateDirectoryStat(const TCHAR * Directory,IPlatformFile::FDirectoryStatVisitor & Visitor)
```

Возвращает результат IterateDirectoryStatInternal с аргументами Directory, Visitor, false /* bRecursive */. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4930–4933

```
4932 Возвращает IterateDirectoryStatInternal(Directory, Visitor, false /* bRecursive */)
```

<a id="sym-1509756"></a>

## FPakPlatformFile::IterateDirectoryStatInternal

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 4935 · function

```
bool FPakPlatformFile::IterateDirectoryStatInternal(const TCHAR * Directory,IPlatformFile::FDirectoryStatVisitor & Visitor,bool bRecursive)
```

AST · строки 4935–4971

```
4938 Объявляет — using namespace UE::PakFile::Private;
4940 Объявляет — FPakFileDirectoryStatVisitor PakVisitor(*this, Visitor);
4941 Объявляет — TSet<FString> FilesVisitedInPak;
4942 Объявляет — bool Result = IterateDirectoryInPakFiles(Directory, PakVisitor, bRecursive, FilesVisitedInPak);
4943 Если (!PakVisitor.bKeepIterating)
4945   Возвращает false
4947 Объявляет — bool bExistsInPakFiles = Result;
4948 Если (!LowerLevel->DirectoryExists(Directory))
4950   Возвращает bExistsInPakFiles
4954 Объявляет — FPreventDuplicatesStatVisitor PreventDuplicatesVisitor(Visitor, FilesVisitedInPak);
4955 Операция — IPlatformFile::FDirectoryStatVisitor& LowerLevelVisitor( // For performance, skip using PreventDuplicatedVisitor if there were no hits in pak FilesVisitedInPak.Num() ? PreventDuplicatesVisitor : Visitor)
4958 Если (bRecursive)
4960   Записывает в Result значение LowerLevel->IterateDirectoryStatRecursively(Directory, LowerLevelVisitor)
4962 Иначе
4964   Записывает в Result значение LowerLevel->IterateDirectoryStat(Directory, LowerLevelVisitor)
4970 Возвращает Result
```

<a id="sym-1509757"></a>

## FPakPlatformFile::IterateDirectoryStatRecursively

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 4973 · function

```
bool FPakPlatformFile::IterateDirectoryStatRecursively(const TCHAR * Directory,IPlatformFile::FDirectoryStatVisitor & Visitor)
```

Возвращает результат IterateDirectoryStatInternal с аргументами Directory, Visitor, true/* bRecursive */. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4973–4977

```
4976 Возвращает IterateDirectoryStatInternal(Directory, Visitor, true/* bRecursive */)
```

<a id="sym-1509758"></a>

## FPakPlatformFile::FindFiles

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 4979 · function

```
void FPakPlatformFile::FindFiles(TArray<FString> & FoundFiles,const TCHAR * Directory,const TCHAR * FileExtension)
```

AST · строки 4979–4988

```
4981 Если (LowerLevel->DirectoryExists(Directory))
4983   Вызывает LowerLevel->FindFiles(FoundFiles, Directory, FileExtension)
4986 Объявляет — bool bRecursive = false;
4987 Вызывает FindFilesInternal(FoundFiles, Directory, FileExtension, bRecursive)
```

<a id="sym-1509759"></a>

## FPakPlatformFile::FindFilesRecursively

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 4990 · function

```
void FPakPlatformFile::FindFilesRecursively(TArray<FString> & FoundFiles,const TCHAR * Directory,const TCHAR * FileExtension)
```

AST · строки 4990–5000

```
4993 Если (LowerLevel->DirectoryExists(Directory))
4995   Вызывает LowerLevel->FindFilesRecursively(FoundFiles, Directory, FileExtension)
4998 Объявляет — bool bRecursive = true;
4999 Вызывает FindFilesInternal(FoundFiles, Directory, FileExtension, bRecursive)
```

<a id="sym-1509760"></a>

## FPakPlatformFile::FindFilesInternal

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 5002 · function

```
void FPakPlatformFile::FindFilesInternal(TArray<FString> & FoundFiles,const TCHAR * Directory,const TCHAR * FileExtension,bool bRecursive)
```

AST · строки 5002–5043

```
5005 Объявляет — TArray<FPakListEntry> Paks;
5006 Вызывает GetMountedPaks(Paks)
5007 Если (Paks.Num())
5009   Объявляет — TSet<FString> FilesVisited;
5010   Вызывает FilesVisited.Append(FoundFiles)
5012   Объявляет — FString StandardDirectory = Directory;
5013   Объявляет — FStringView FileExtensionStr = FileExtension;
5014   Вызывает FPaths::MakeStandardFilename(StandardDirectory)
5015   Объявляет — bool bIncludeFiles = true;
5016   Объявляет — bool bIncludeFolders = false;
5018   Объявляет — auto ShouldVisit = [FileExtensionStr](FStringView Filename) { // filter out files by FileExtension return FileExtensionStr.Len() == 0 || Filename.EndsWith(FileExtensionStr, ESearchCase::IgnoreCase); };
5024   Объявляет — TArray<FString> FilesInPak;
5025   Вызывает FilesInPak.Reserve(64)
5026   Цикл — for (int32 PakIndex = 0; PakIndex < Paks.Num(); PakIndex++)
5028     Объявляет — FPakFile& PakFile = *Paks[PakIndex].PakFile;
5029     Вызывает PakFile.FindPrunedFilesAtPathInternal(*StandardDirectory, FilesInPak, FPakFile::FVisitFilter(ShouldVisit, bIncludeFiles, bIncludeFolders, bRecursive))
5032   Перебор — for (const FString& Filename : FilesInPak)
5035     Объявляет — bool bVisited = false;
5036     Вызывает FilesVisited.Add(Filename, &bVisited)
5037     Если (!bVisited)
5039       Вызывает FoundFiles.Add(Filename)
```

<a id="sym-1509761"></a>

## FPakPlatformFile::FindFilesInternal::__anon358910c81802

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 5019 · function

```
FPakPlatformFile::FindFilesInternal::__anon358910c81802(FStringView Filename)
```

Лямбда AST · строки 5019–5022

```
5018 Захват лямбды — [FileExtensionStr]
5021 Возвращает FileExtensionStr.Len() == 0 || Filename.EndsWith(FileExtensionStr, ESearchCase::IgnoreCase)
```

<a id="sym-1509762"></a>

## FPakPlatformFile::DeleteDirectoryRecursively

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 5045 · function

```
bool FPakPlatformFile::DeleteDirectoryRecursively(const TCHAR * Directory)
```

AST · строки 5045–5054

```
5048 Если (DirectoryExistsInPrunedPakFiles(Directory))
5050   Возвращает false
5053 Возвращает LowerLevel->DeleteDirectoryRecursively(Directory)
```

<a id="sym-1509763"></a>

## FPakPlatformFile::CreateDirectoryTree

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 5056 · function

```
bool FPakPlatformFile::CreateDirectoryTree(const TCHAR * Directory)
```

Возвращает результат LowerLevel->CreateDirectoryTree с аргументами Directory. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5056–5060

```
5059 Возвращает LowerLevel->CreateDirectoryTree(Directory)
```

<a id="sym-1509764"></a>

## FPakPlatformFile::GetPrunedFilenamesInPakFile

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 5062 · function

```
void FPakPlatformFile::GetPrunedFilenamesInPakFile(const FString & InPakFilename,TArray<FString> & OutFileList)
```

AST · строки 5062–5075

```
5064 Объявляет — TArray<FPakListEntry> Paks;
5065 Вызывает GetMountedPaks(Paks)
5067 Перебор — for (const FPakListEntry& Pak : Paks)
5069   Если (Pak.PakFile && Pak.PakFile->GetFilename() == InPakFilename)
5071     Вызывает Pak.PakFile->GetPrunedFilenames(OutFileList)
5072     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1509765"></a>

## FPakPlatformFile::GetFilenamesFromIostoreContainer

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 5077 · function

```
void FPakPlatformFile::GetFilenamesFromIostoreContainer(const FString & InContainerName,TArray<FString> & OutFileList)
```

AST · строки 5077–5101

```
5079 Объявляет — FPakPlatformFile* PakPlatformFile = static_cast<FPakPlatformFile*>(FPlatformFileManager::Get().FindPlatformFile(FPakPlatformFile::GetTypeName()));
5080 Если (!PakPlatformFile || !PakPlatformFile->IoDispatcherFileBackend.IsValid())
5082   Завершает вызов без значения
5085 Объявляет — const TMap<FGuid, FAES::FAESKey> Keys = UE::FEncryptionKeyManager::Get().GetAllKeys();
5087 Объявляет — UE::TScopeLock ScopedLock(PakPlatformFile->PakListCritical);
5088 Перебор — for (const FPakListEntry& PakListEntry : PakPlatformFile->PakFiles)
5090   Если (FPaths::GetBaseFilename(PakListEntry.PakFile->PakFilename) == InContainerName)
5092     Объявляет — TUniquePtr<FIoStoreReader> IoStoreReader(new FIoStoreReader());
5093     Объявляет — FIoStatus Status = IoStoreReader->Initialize(*FPaths::ChangeExtension(PakListEntry.PakFile->PakFilename, TEXT("")), Keys);
5094     Если (Status.IsOk())
5096       Вызывает IoStoreReader->GetFilenames(OutFileList)
5098     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1509766"></a>

## FPakPlatformFile::ForeachPackageInIostoreWhile

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 5103 · function

```
void FPakPlatformFile::ForeachPackageInIostoreWhile(TFunctionRef<bool (FName)> Predicate)
```

AST · строки 5103–5147

```
5105 Объявляет — FPakPlatformFile* PakPlatformFile = static_cast<FPakPlatformFile*>(FPlatformFileManager::Get().FindPlatformFile(FPakPlatformFile::GetTypeName()));
5106 Если (!PakPlatformFile || !PakPlatformFile->IoDispatcherFileBackend.IsValid())
5108   Завершает вызов без значения
5111 Объявляет — const TMap<FGuid, FAES::FAESKey> Keys = UE::FEncryptionKeyManager::Get().GetAllKeys();
5113 Объявляет — UE::TScopeLock ScopedLock(PakPlatformFile->PakListCritical);
5114 Перебор — for (const FPakListEntry& PakListEntry : PakPlatformFile->PakFiles)
5116   Объявляет — TUniquePtr<FIoStoreReader> IoStoreReader(new FIoStoreReader());
5117   Объявляет — FIoStatus Status = IoStoreReader->Initialize(*FPaths::ChangeExtension(PakListEntry.PakFile->PakFilename, TEXT("")), Keys);
5118   Если (Status.IsOk())
5120     Объявляет — const FIoDirectoryIndexReader& DirectoryIndex = IoStoreReader->GetDirectoryIndexReader();
5122     Объявляет — const bool Result = DirectoryIndex.IterateDirectoryIndex( FIoDirectoryIndexHandle::RootDirectory(), TEXT(""), [Predicate](FStringView Filename, uint32) -> bool { const FStringView Ext = FPathViews::GetExtension(Filename); if (Ext != TEXTVIEW("umap") && Ext != TEXTVIEW("uasset")) { return true; // ignore non package files } TStringBuilder<256> PackageNameBuilder; if (FPackageName::TryConvertFilenameToLongPackageName(Filename, PackageNameBuilder)) { return Invoke(Predicate, FName(PackageNameBuilder.ToView())); } return true; // ignore not mapped packages });
5141     Если (!Result)
5143       Завершает вызов без значения
```

<a id="sym-1509767"></a>

## FPakPlatformFile::ForeachPackageInIostoreWhile::__anon358910c81902

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 5126 · function

```
bool FPakPlatformFile::ForeachPackageInIostoreWhile::__anon358910c81902(FStringView Filename, uint32)
```

Лямбда AST · строки 5126–5140

```
5125 Захват лямбды — [Predicate]
5127 Объявляет — const FStringView Ext = FPathViews::GetExtension(Filename);
5128 Если (Ext != TEXTVIEW("umap") && Ext != TEXTVIEW("uasset"))
5130   Возвращает true
5133 Объявляет — TStringBuilder<256> PackageNameBuilder;
5134 Если (FPackageName::TryConvertFilenameToLongPackageName(Filename, PackageNameBuilder))
5136   Возвращает Invoke(Predicate, FName(PackageNameBuilder.ToView()))
5139 Возвращает true
```

<a id="sym-1509768"></a>

## FPakPlatformFile::IterateDirectory

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 5149 · function

```
bool FPakPlatformFile::IterateDirectory(const TCHAR * Directory,IPlatformFile::FDirectoryVisitor & Visitor)
```

Возвращает результат IterateDirectoryInternal с аргументами Directory, Visitor, false /* bRecursive */. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5149–5152

```
5151 Возвращает IterateDirectoryInternal(Directory, Visitor, false /* bRecursive */)
```

<a id="sym-1509769"></a>

## FPakPlatformFile::IterateDirectoryInternal

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 5154 · function

```
bool FPakPlatformFile::IterateDirectoryInternal(const TCHAR * Directory,IPlatformFile::FDirectoryVisitor & Visitor,bool bRecursive)
```

AST · строки 5154–5192

```
5157 Объявляет — using namespace UE::PakFile::Private;
5159 Объявляет — FPakFileDirectoryVisitor PakVisitor(Visitor);
5160 Объявляет — TSet<FString> FilesVisitedInPak;
5161 Объявляет — bool Result = IterateDirectoryInPakFiles(Directory, PakVisitor, bRecursive, FilesVisitedInPak);
5162 Если (!PakVisitor.bKeepIterating)
5164   Возвращает false
5166 Объявляет — bool bExistsInPakFiles = Result;
5167 Если (!LowerLevel->DirectoryExists(Directory))
5169   Возвращает bExistsInPakFiles
5173 Объявляет — FPreventDuplicatesVisitor PreventDuplicatesVisitor(Visitor, FilesVisitedInPak);
5174 Операция — IPlatformFile::FDirectoryVisitor& LowerLevelVisitor( // For performance, skip using PreventDuplicatedVisitor if there were no hits in pak FilesVisitedInPak.Num() ? PreventDuplicatesVisitor : Visitor )
5178 Если (bRecursive)
5180   Записывает в Result значение LowerLevel->IterateDirectoryRecursively(Directory, LowerLevelVisitor)
5182 Иначе
5184   Записывает в Result значение LowerLevel->IterateDirectory(Directory, LowerLevelVisitor)
5191 Возвращает Result
```

<a id="sym-1509770"></a>

## FPakPlatformFile::IterateDirectoryInPakFiles

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 5194 · function

```
bool FPakPlatformFile::IterateDirectoryInPakFiles(const TCHAR * Directory,UE::PakFile::Private::FPakFileDirectoryVisitorBase & Visitor,bool bRecursive,TSet<FString> & FilesVisitedInPak)
```

AST · строки 5194–5271

```
5197 Объявляет — TArray<FPakListEntry> Paks;
5198 Объявляет — FString StandardDirectory = Directory;
5199 Вызывает FPaths::MakeStandardFilename(StandardDirectory)
5201 Объявляет — bool bIsDownloadableDir = ( FPaths::HasProjectPersistentDownloadDir() && StandardDirectory.StartsWith(FPaths::ProjectPersistentDownloadDir()) ) || StandardDirectory.StartsWith(FPaths::CloudDir());
5209 Если (!bIsDownloadableDir)
5211   Вызывает GetMountedPaks(Paks)
5214 Объявляет — bool bPathExistsInPak = false;
5216 Объявляет — FString NormalizationBuffer;
5217 Объявляет — TSet<FString> FilesVisitedInThisPak;
5218 Объявляет — auto ShouldVisit = [&Visitor, &bPathExistsInPak](FStringView UnnormalizedPath) { // This calculation of bPathExistsInPak is currently correct but depends on bIncludeFiles=true and // bIncludeFolders=true both being set. We need to report whether the queried directory exists in the pak // file at all, but we only get a call to our ShouldVisit function here if it has files or folders in it. // For pak files it is equivalent to say that PathExists <=> ItHasFilesOrFoldersInIt, so our equivalency // that ShouldVisitIsCalled <=> bPathExistsInPak is valid. // But if we were to set bIncludeFiles=false or bIncludeFolders=false, we would skip being called for // in some cases even when PathExists, and that would break the equivalency. // We rely on this behavior rather than changing FindPrunedFilesAtPathInternal to return whether the path // exists because determining whether the path exists is expensive when FindPrunedFilesAtPathInternal is called // for other purposes that don't care about bPathExistsInPak and want to skip the enumeration of files // or folders. bPathExistsInPak = true; FStringView NormalizedPath = UE::String::RemoveFromEnd(UnnormalizedPath, TEXTVIEW("/")); return Visitor.ShouldVisitLeafPathname(FPathViews::GetCleanFilename(NormalizedPath)); };
5236 Цикл — for (int32 PakIndex = 0; PakIndex < Paks.Num(); PakIndex++)
5238   Объявляет — FPakFile& PakFile = *Paks[PakIndex].PakFile;
5240   Объявляет — const bool bIncludeFiles = true;
5241   Объявляет — const bool bIncludeFolders = true;
5243   Вызывает FilesVisitedInThisPak.Reset()
5244   Вызывает PakFile.FindPrunedFilesAtPathInternal(*StandardDirectory, FilesVisitedInThisPak, FPakFile::FVisitFilter(ShouldVisit, bIncludeFiles, bIncludeFolders, bRecursive))
5245   Цикл — for (TSet<FString>::TConstIterator SetIt(FilesVisitedInThisPak); SetIt; ++SetIt)
5247     Объявляет — const FString& Filename = *SetIt;
5248     Объявляет — bool bIsDir = Filename.Len() && Filename[Filename.Len() - 1] == '/';
5249     Объявляет — const FString* NormalizedFilename;
5250     Если (bIsDir)
5252       Вызывает NormalizationBuffer.Reset(Filename.Len())
5253       Вызывает NormalizationBuffer.AppendChars(*Filename, Filename.Len() - 1)
5254       Записывает в NormalizedFilename значение &NormalizationBuffer
5256     Иначе
5258       Записывает в NormalizedFilename значение &Filename
5260     Если (!FilesVisitedInPak.Contains(*NormalizedFilename))
5262       Вызывает FilesVisitedInPak.Add(*NormalizedFilename)
5263       Если (!Visitor.Visit(Filename, *NormalizedFilename, bIsDir, PakFile))
5265         Возвращает false
5270 Возвращает bPathExistsInPak
```

<a id="sym-1509771"></a>

## FPakPlatformFile::IterateDirectoryInPakFiles::__anon358910c81a02

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 5219 · function

```
FPakPlatformFile::IterateDirectoryInPakFiles::__anon358910c81a02(FStringView UnnormalizedPath)
```

Лямбда AST · строки 5219–5234

```
5218 Захват лямбды — [&Visitor, &bPathExistsInPak]
5231 Записывает в bPathExistsInPak значение true
5232 Объявляет — FStringView NormalizedPath = UE::String::RemoveFromEnd(UnnormalizedPath, TEXTVIEW("/"));
5233 Возвращает Visitor.ShouldVisitLeafPathname(FPathViews::GetCleanFilename(NormalizedPath))
```

<a id="sym-1509772"></a>

## FPakPlatformFile::IterateDirectoryRecursively

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 5273 · function

```
bool FPakPlatformFile::IterateDirectoryRecursively(const TCHAR * Directory,IPlatformFile::FDirectoryVisitor & Visitor)
```

Возвращает результат IterateDirectoryInternal с аргументами Directory, Visitor, true /* bRecursive */. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5273–5276

```
5275 Возвращает IterateDirectoryInternal(Directory, Visitor, true /* bRecursive */)
```

<a id="sym-1509773"></a>

## FPakPlatformFile::RefreshPakChunkIndicies

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 5278 · function

```
void FPakPlatformFile::RefreshPakChunkIndicies()
```

AST · строки 5278–5290

```
5280 Объявляет — UE::TScopeLock ScopedLock(PakListCritical);
5281 Перебор — for (FPakListEntry& PakEntry : PakFiles)
5283   Записывает в PakEntry.PakFile->PakchunkIndex значение GetPakchunkIndexFromPakFile(PakEntry.PakFile->PakFilename)
5286 Перебор — for (FPakListDeferredEntry& Entry : PendingEncryptedPakFiles)
5288   Записывает в Entry.PakchunkIndex значение GetPakchunkIndexFromPakFile(Entry.Filename)
```

<a id="sym-1509774"></a>

## FPakPlatformFile::GetFilenameSecurityDelegate

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 5292 · function

```
FFilenameSecurityDelegate & FPakPlatformFile::GetFilenameSecurityDelegate()
```

Границы Ctags · строки 5292–5296

```
5294 Объявляет — static FFilenameSecurityDelegate Delegate;
5295 Возвращает Delegate
```

<a id="sym-1509775"></a>

## FPakPlatformFile::GetPakCustomEncryptionDelegate

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 5298 · function

```
FPakCustomEncryptionDelegate & FPakPlatformFile::GetPakCustomEncryptionDelegate()
```

Границы Ctags · строки 5298–5302

```
5300 Объявляет — static FPakCustomEncryptionDelegate Delegate;
5301 Возвращает Delegate
```

<a id="sym-1509776"></a>

## FPakPlatformFile::GetPakSigningFailureHandlerData

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 5304 · function

```
FPakPlatformFile::FPakSigningFailureHandlerData & FPakPlatformFile::GetPakSigningFailureHandlerData()
```

Границы Ctags · строки 5304–5308

```
5306 Объявляет — static FPakSigningFailureHandlerData Instance;
5307 Возвращает Instance
```

<a id="sym-1509777"></a>

## FPakPlatformFile::BroadcastPakChunkSignatureCheckFailure

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 5310 · function

```
void FPakPlatformFile::BroadcastPakChunkSignatureCheckFailure(const FPakChunkSignatureCheckFailedData & InData)
```

AST · строки 5310–5315

```
5312 Объявляет — FPakSigningFailureHandlerData& HandlerData = GetPakSigningFailureHandlerData();
5313 Объявляет — FScopeLock Lock(&HandlerData.GetLock());
5314 Вызывает HandlerData.GetPakChunkSignatureCheckFailedDelegate().Broadcast(InData)
```

<a id="sym-1509778"></a>

## FPakPlatformFile::BroadcastPakPrincipalSignatureTableCheckFailure

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 5317 · function

```
void FPakPlatformFile::BroadcastPakPrincipalSignatureTableCheckFailure(const FString & InFilename)
```

AST · строки 5317–5322

```
5319 Объявляет — FPakSigningFailureHandlerData& HandlerData = GetPakSigningFailureHandlerData();
5320 Объявляет — FScopeLock Lock(&HandlerData.GetLock());
5321 Вызывает HandlerData.GetPrincipalSignatureTableCheckFailedDelegate().Broadcast(InFilename)
```

<a id="sym-1509779"></a>

## FPakPlatformFile::BroadcastPakMasterSignatureTableCheckFailure

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 5325 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void FPakPlatformFile::BroadcastPakMasterSignatureTableCheckFailure(const FString & InFilename)
```

Возвращает результат BroadcastPakPrincipalSignatureTableCheckFailure с аргументами InFilename. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5325–5328

```
5327 Возвращает BroadcastPakPrincipalSignatureTableCheckFailure(InFilename)
```

<a id="sym-1509780"></a>

## FPakPlatformFile::GetPakSetIndexSettingsDelegate

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 5332 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS FPakSetIndexSettings & FPakPlatformFile::GetPakSetIndexSettingsDelegate()
```

Границы Ctags · строки 5332–5336

```
5334 Объявляет — static FPakSetIndexSettings Delegate;
5335 Возвращает Delegate
```

<a id="sym-1509781"></a>

## FPakPlatformFile::GetPrunedFilenamesInChunk

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 5338 · function

```
void FPakPlatformFile::GetPrunedFilenamesInChunk(const FString & InPakFilename,const TArray<int32> & InChunkIDs,TArray<FString> & OutFileList)
```

AST · строки 5338–5351

```
5340 Объявляет — TArray<FPakListEntry> Paks;
5341 Вызывает GetMountedPaks(Paks)
5343 Перебор — for (const FPakListEntry& Pak : Paks)
5345   Если (Pak.PakFile && Pak.PakFile->GetFilename() == InPakFilename)
5347     Вызывает Pak.PakFile->GetPrunedFilenamesInChunk(InChunkIDs, OutFileList)
5348     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1509782"></a>

## FPakPlatformFile::GetFilenamesFromIostoreByBlockIndex

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 5353 · function

```
void FPakPlatformFile::GetFilenamesFromIostoreByBlockIndex(const FString & InContainerName,const TArray<int32> & InBlockIndex,TArray<FString> & OutFileList)
```

AST · строки 5353–5378

```
5355 Объявляет — FPakPlatformFile* PakPlatformFile = static_cast<FPakPlatformFile*>(FPlatformFileManager::Get().FindPlatformFile(FPakPlatformFile::GetTypeName()));
5356 Если (!PakPlatformFile || !PakPlatformFile->IoDispatcherFileBackend.IsValid())
5358   Завершает вызов без значения
5361 Объявляет — const TMap<FGuid, FAES::FAESKey> Keys = UE::FEncryptionKeyManager::Get().GetAllKeys();
5363 Объявляет — UE::TScopeLock ScopedLock(PakPlatformFile->PakListCritical);
5364 Перебор — for (const FPakListEntry& PakListEntry : PakPlatformFile->PakFiles)
5366   Если (FPaths::GetBaseFilename(PakListEntry.PakFile->PakFilename) == InContainerName)
5368     Объявляет — TUniquePtr<FIoStoreReader> IoStoreReader(new FIoStoreReader());
5369     Объявляет — FIoStatus Status = IoStoreReader->Initialize(*FPaths::ChangeExtension(PakListEntry.PakFile->PakFilename, TEXT("")), Keys);
5370     Если (Status.IsOk())
5372       Вызывает IoStoreReader->GetFilenamesByBlockIndex(InBlockIndex, OutFileList)
5375     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1509783"></a>

## FPakPlatformFile::DirectoryExistsInPrunedPakFiles

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 5380 · function

```
bool FPakPlatformFile::DirectoryExistsInPrunedPakFiles(const TCHAR * Directory)
```

AST · строки 5380–5397

```
5382 Объявляет — FString StandardPath = Directory;
5383 Вызывает FPaths::MakeStandardFilename(StandardPath)
5385 Объявляет — TArray<FPakListEntry> Paks;
5386 Вызывает GetMountedPaks(Paks)
5389 Цикл — for (int32 PakIndex = 0; PakIndex < Paks.Num(); PakIndex++)
5391   Если (Paks[PakIndex].PakFile->DirectoryExistsInPruned(*StandardPath))
5393     Возвращает true
5396 Возвращает false
```

<a id="sym-1509784"></a>

## FPakPlatformFile::FindFileInPakFiles

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 5399 · function

```
bool FPakPlatformFile::FindFileInPakFiles(TArray<FPakListEntry> & Paks,const TCHAR * Filename,TRefCountPtr<FPakFile> * OutPakFile,FPakEntry * OutEntry)
```

AST · строки 5399–5460

```
5402 Объявляет — FString StandardFilename(Filename);
5403 Вызывает FPaths::MakeStandardFilename(StandardFilename)
5405 Объявляет — TArray<const FPakListEntry*, TInlineAllocator<1>> PaksWithDeleteRecord;
5406 Объявляет — bool bFoundOlderVersionOfDeleteRecordPak = false;
5408 Цикл — for (int32 PakIndex = 0; PakIndex < Paks.Num(); PakIndex++)
5410   Объявляет — const FPakListEntry& PakEntry = Paks[PakIndex];
5411   Объявляет — FPakFile* PakFile = PakEntry.PakFile.GetReference();
5412   Если (!PakFile)
5414     Переходит к следующей итерации — continue;
5417   Если (PaksWithDeleteRecord.Num() > 0)
5419     Если (Algo::AnyOf(PaksWithDeleteRecord, [&PakEntry](const FPakListEntry* DeletedPakEntry) { return DeletedPakEntry->ReadOrder > PakEntry.ReadOrder && DeletedPakEntry->PakFile->PakchunkIndex == PakEntry.PakFile->PakchunkIndex; }))
5427       Записывает в bFoundOlderVersionOfDeleteRecordPak значение true
5428       Переходит к следующей итерации — continue;
5432   Объявляет — FPakFile::EFindResult FindResult = PakFile->Find(StandardFilename, OutEntry);
5433   Если (FindResult == FPakFile::EFindResult::Found)
5435     Если (OutPakFile != NULL)
5437       Записывает в *OutPakFile значение PakFile
5439     Вызывает UE_CLOGF(!PaksWithDeleteRecord.IsEmpty(), LogPakFile, Verbose, "Delete Record: Ignored delete record for %ls - found it in %ls instead (asset was moved or duplicated between chunks)", Filename, *PakFile->GetFilename())
5442     Возвращает true
5444   Иначе
5444     Если (FindResult == FPakFile::EFindResult::FoundDeleted)
5446       Вызывает PaksWithDeleteRecord.Add(&PakEntry)
5447       Вызывает UE_LOGF(LogPakFile, Verbose, "Delete Record: Found a delete record for %ls in %ls", Filename, *PakFile->GetFilename())
5452 Если (!PaksWithDeleteRecord.IsEmpty())
5454   Вызывает UE_CLOGF(bFoundOlderVersionOfDeleteRecordPak, LogPakFile, Verbose, "Delete Record: Accepted a delete record for %ls", Filename)
5456   Вызывает UE_CLOGF(!bFoundOlderVersionOfDeleteRecordPak, LogPakFile, Warning, "Delete Record: No lower priority pak files looking for %ls. (maybe not downloaded?)", Filename)
5459 Возвращает false
```

<a id="sym-1509785"></a>

## FPakPlatformFile::FindFileInPakFiles::__anon358910c81b02

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 5420 · function

```
FPakPlatformFile::FindFileInPakFiles::__anon358910c81b02(const FPakListEntry* DeletedPakEntry)
```

Лямбда AST · строки 5420–5423

```
5419 Захват лямбды — [&PakEntry]
5421 Возвращает DeletedPakEntry->ReadOrder > PakEntry.ReadOrder && DeletedPakEntry->PakFile->PakchunkIndex == PakEntry.PakFile->PakchunkIndex
```

<a id="sym-1509786"></a>

## FPakPlatformFile::FindFileInPakFiles

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 5462 · function

```
bool FPakPlatformFile::FindFileInPakFiles(const TCHAR * Filename,TRefCountPtr<FPakFile> * OutPakFile,FPakEntry * OutEntry)
```

AST · строки 5462–5469

```
5465 Объявляет — TArray<FPakListEntry> Paks;
5466 Вызывает GetMountedPaks(Paks)
5468 Возвращает FindFileInPakFiles(Paks, Filename, OutPakFile, OutEntry)
```

<a id="sym-1509787"></a>

## FPakPlatformFile::DirectoryExists

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 5471 · function

```
bool FPakPlatformFile::DirectoryExists(const TCHAR * Directory)
```

AST · строки 5471–5481

```
5474 Если (DirectoryExistsInPrunedPakFiles(Directory))
5476   Возвращает true
5479 Объявляет — bool Result = LowerLevel->DirectoryExists(Directory);
5480 Возвращает Result
```

<a id="sym-1509788"></a>

## FPakPlatformFile::CreateDirectory

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 5483 · function

```
bool FPakPlatformFile::CreateDirectory(const TCHAR * Directory)
```

Возвращает результат LowerLevel->CreateDirectory с аргументами Directory. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5483–5487

```
5486 Возвращает LowerLevel->CreateDirectory(Directory)
```

<a id="sym-1509789"></a>

## FPakPlatformFile::DeleteDirectory

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 5489 · function

```
bool FPakPlatformFile::DeleteDirectory(const TCHAR * Directory)
```

AST · строки 5489–5500

```
5494 Если (DirectoryExistsInPrunedPakFiles(Directory))
5496   Возвращает false
5499 Возвращает LowerLevel->DeleteDirectory(Directory)
```

<a id="sym-1509790"></a>

## FPakPlatformFile::GetStatData

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 5502 · function

```
FFileStatData FPakPlatformFile::GetStatData(const TCHAR * FilenameOrDirectory)
```

AST · строки 5502–5541

```
5505 Объявляет — FPakEntry FileEntry;
5506 Объявляет — TRefCountPtr<FPakFile> PakFile;
5507 Если (FindFileInPakFiles(FilenameOrDirectory, &PakFile, &FileEntry))
5509   Возвращает FFileStatData( PakFile->GetTimestamp(), PakFile->GetTimestamp(), PakFile->GetTimestamp(), (FileEntry.CompressionMethodIndex != 0) ? FileEntry.UncompressedSize : FileEntry.Size, false, // IsDirectory true // IsReadOnly )
5520 Если (DirectoryExistsInPrunedPakFiles(FilenameOrDirectory))
5522   Объявляет — FDateTime DirectoryTimeStamp = FDateTime::MinValue();
5523   Возвращает FFileStatData( DirectoryTimeStamp, DirectoryTimeStamp, DirectoryTimeStamp, -1, // FileSize true, // IsDirectory true // IsReadOnly )
5534 Объявляет — FFileStatData FileStatData;
5535 Если (IsNonPakFilenameAllowed(FilenameOrDirectory))
5537   Записывает в FileStatData значение LowerLevel->GetStatData(FilenameOrDirectory)
5540 Возвращает FileStatData
```

<a id="sym-1509791"></a>

## FPakPlatformFile::FindPakFilesInDirectory

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 5543 · function

```
void FPakPlatformFile::FindPakFilesInDirectory(IPlatformFile * LowLevelFile,const TCHAR * Directory,const FString & WildCard,TArray<FString> & OutPakFiles)
```

AST · строки 5543–5607

```
5546 Операция — class FPakSearchVisitor : public IPlatformFile::FDirectoryVisitor { TArray<FString>& FoundPakFiles; const FString& WildCard; FString SkipPaksWildCard; bool bSkipOptionalPakFiles; bool bSkipOnDemandPakFiles; public: FPakSearchVisitor(TArray<FString>& InFoundPakFiles, const FString& InWildCard) : FoundPakFiles(InFoundPakFiles) , WildCard(InWildCard) { bSkipOptionalPakFiles = FParse::Param(FCommandLine::Get(), TEXT("SkipOptionalPakFiles")); bSkipOnDemandPakFiles = FParse::Param(FCommandLine::Get(), TEXT("SkipOnDemandPakFiles")); FParse::Value(FCommandLine::Get(), TEXT("-SkipStartupPaksWildCard="), SkipPaksWildCard); } virtual bool Visit(const TCHAR* FilenameOrDirectory, bool bIsDirectory) { if (bIsDirectory == false) { FString Filename(FilenameOrDirectory); if (Filename.MatchesWildcard(WildCard)) { if (!FPakPlatformFile::IsPakFileInstalled(Filename)) { return true; } #if !UE_BUILD_SHIPPING if (bSkipOptionalPakFiles && Filename.Contains("optional")) { return true; } if (bSkipOnDemandPakFiles && Filename.Contains("ondemand")) { return true; } if (!SkipPaksWildCard.IsEmpty() && Filename.MatchesWildcard(SkipPaksWildCard)) { return true; } #endif FoundPakFiles.Add(Filename); } } return true; } }
5605 Объявляет — FPakSearchVisitor Visitor(OutPakFiles, WildCard);
5606 Вызывает LowLevelFile->IterateDirectoryRecursively(Directory, Visitor)
```

<a id="sym-1509792"></a>

## FPakPlatformFile::FindPakFilesInDirectory::FPakSearchVisitor::FPakSearchVisitor

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 5556 · function

```
FPakPlatformFile::FindPakFilesInDirectory::FPakSearchVisitor::FPakSearchVisitor(TArray<FString> & InFoundPakFiles,const FString & InWildCard)
```

AST · строки 5556–5564

```
5557 Инициализирует — : FoundPakFiles(InFoundPakFiles) , WildCard(InWildCard)
5560 Записывает в bSkipOptionalPakFiles значение FParse::Param(FCommandLine::Get(), TEXT("SkipOptionalPakFiles"))
5561 Записывает в bSkipOnDemandPakFiles значение FParse::Param(FCommandLine::Get(), TEXT("SkipOnDemandPakFiles"))
5563 Вызывает FParse::Value(FCommandLine::Get(), TEXT("-SkipStartupPaksWildCard="), SkipPaksWildCard)
```

<a id="sym-1509793"></a>

## FPakPlatformFile::FindPakFilesInDirectory::FPakSearchVisitor::Visit

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 5566 · function

```
bool FPakPlatformFile::FindPakFilesInDirectory::FPakSearchVisitor::Visit(const TCHAR * FilenameOrDirectory,bool bIsDirectory)
```

AST · строки 5566–5599

```
5568 Если (bIsDirectory == false)
5570   Объявляет — FString Filename(FilenameOrDirectory);
5571   Если (Filename.MatchesWildcard(WildCard))
5573     Если (!FPakPlatformFile::IsPakFileInstalled(Filename))
5575       Возвращает true
5578     Ветка препроцессора — #if !UE_BUILD_SHIPPING
5579       Если (bSkipOptionalPakFiles && Filename.Contains("optional"))
5581         Возвращает true
5584       Если (bSkipOnDemandPakFiles && Filename.Contains("ondemand"))
5586         Возвращает true
5589       Если (!SkipPaksWildCard.IsEmpty() && Filename.MatchesWildcard(SkipPaksWildCard))
5591         Возвращает true
5595     Вызывает FoundPakFiles.Add(Filename)
5598 Возвращает true
```

<a id="sym-1509794"></a>

## FPakPlatformFile::FindAllPakFiles

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 5609 · function

```
void FPakPlatformFile::FindAllPakFiles(IPlatformFile * LowLevelFile,const TArray<FString> & PakFolders,const FString & WildCard,TArray<FString> & OutPakFiles)
```

AST · строки 5609–5622

```
5612 Цикл — for (int32 FolderIndex = 0; FolderIndex < PakFolders.Num(); ++FolderIndex)
5614   Вызывает FindPakFilesInDirectory(LowLevelFile, *PakFolders[FolderIndex], WildCard, OutPakFiles)
5618 Если (OutPakFiles.Num() == 0)
5620   Вызывает FCoreDelegates::NoPakFilesMountedDelegate.Broadcast()
```

<a id="sym-1509795"></a>

## FPakPlatformFile::GetPakFolders

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 5624 · function

```
void FPakPlatformFile::GetPakFolders(const TCHAR * CmdLine,TArray<FString> & OutPakFolders)
```

AST · строки 5624–5642

```
5626 Ветка препроцессора — #if !UE_BUILD_SHIPPING
5628   Объявляет — FString PakDirs;
5629   Если (FParse::Value(CmdLine, TEXT("-pakdir="), PakDirs))
5631     Объявляет — TArray<FString> CmdLineFolders;
5632     Вызывает PakDirs.ParseIntoArray(CmdLineFolders, TEXT("*"), true)
5633     Вызывает OutPakFolders.Append(CmdLineFolders)
5639 Вызывает OutPakFolders.Add(FString::Printf(TEXT("%sPaks/"), *FPaths::ProjectContentDir()))
5640 Вызывает OutPakFolders.Add(FString::Printf(TEXT("%sPaks/"), *FPaths::ProjectSavedDir()))
5641 Вызывает OutPakFolders.Add(FString::Printf(TEXT("%sPaks/"), *FPaths::EngineContentDir()))
```

<a id="sym-1509796"></a>

## FPakPlatformFile::CheckIfPakFilesExist

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 5644 · function

```
bool FPakPlatformFile::CheckIfPakFilesExist(IPlatformFile * LowLevelFile,const TArray<FString> & PakFolders)
```

AST · строки 5644–5649

```
5646 Объявляет — TArray<FString> FoundPakFiles;
5647 Вызывает FindAllPakFiles(LowLevelFile, PakFolders, TEXT(ALL_PAKS_WILDCARD), FoundPakFiles)
5648 Возвращает FoundPakFiles.Num() > 0
```

<a id="sym-1509797"></a>

## FPakPlatformFile::ShouldBeUsed

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 5651 · function

```
bool FPakPlatformFile::ShouldBeUsed(IPlatformFile * Inner,const TCHAR * CmdLine) const
```

AST · строки 5651–5681

```
5653 Ветка препроцессора — #if WITH_EDITOR
5654   Если (FParse::Param(CmdLine, TEXT("UsePaks")))
5656     Объявляет — TArray<FString> PakFolders;
5657     Вызывает GetPakFolders(CmdLine, PakFolders)
5658     Если (!CheckIfPakFilesExist(Inner, PakFolders))
5660       Вызывает UE_LOGF(LogPakFile, Log, "No Pak files were found when checking to make Pak Environment")
5662     Возвращает true
5666 Объявляет — bool Result = false;
5667 Ветка препроцессора — #if (!WITH_EDITOR || IS_MONOLITHIC || UE_FORCE_USE_PAKS)
5668   Если (!FParse::Param(CmdLine, TEXT("NoPak")))
5670     Ветка препроцессора — #if UE_FORCE_USE_PAKS
5672       Записывает в Result значение true
5673       Ветка препроцессора — #else
5674         Объявляет — TArray<FString> PakFolders;
5675         Вызывает GetPakFolders(CmdLine, PakFolders)
5676         Записывает в Result значение CheckIfPakFilesExist(Inner, PakFolders)
5680 Возвращает Result
```

<a id="sym-1509798"></a>

## PakPlatformFile_IsForceUseIoStore

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 5683 · function

```
bool PakPlatformFile_IsForceUseIoStore(const TCHAR * CmdLine)
```

AST · строки 5683–5692

```
5685 Ветка препроцессора — #if UE_FORCE_USE_IOSTORE
5686   Возвращает true
5687   Ветка препроцессора — #elif WITH_IOSTORE_IN_EDITOR
5688     Возвращает FParse::Param(CmdLine, TEXT("UseIoStore"))
5689     Ветка препроцессора — #else
5690       Возвращает false
```

<a id="sym-1509799"></a>

## FPakPlatformFile::Initialize

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 5694 · function

```
bool FPakPlatformFile::Initialize(IPlatformFile * Inner,const TCHAR * CmdLine)
```

AST · строки 5694–5829

```
5696 Вызывает UE_LOGF(LogPakFile, Log, "Initializing PakPlatformFile")
5698 Вызывает LLM_SCOPE_BYNAME(TEXT("FileSystem/PakFile"))
5699 Вызывает SCOPED_BOOT_TIMING("FPakPlatformFile::Initialize")
5701 Вызывает check(Inner != NULL)
5702 Записывает в LowerLevel значение Inner
5704 Записывает в RetireReadersHandle значение FTSTicker::GetCoreTicker().AddTicker(TEXT("RetirePakReaders"), 1.0f, [this](float){ this->ReleaseOldReaders(); return true; })
5706 Ветка препроцессора — #if EXCLUDE_NONPAK_UE_EXTENSIONS
5708   Вызывает ExcludedNonPakExtensions.Add(TEXT("uasset"))
5709   Вызывает ExcludedNonPakExtensions.Add(TEXT("umap"))
5710   Вызывает ExcludedNonPakExtensions.Add(TEXT("ubulk"))
5711   Вызывает ExcludedNonPakExtensions.Add(TEXT("uexp"))
5712   Вызывает ExcludedNonPakExtensions.Add(TEXT("uptnl"))
5713   Вызывает ExcludedNonPakExtensions.Add(TEXT("ushaderbytecode"))
5714   Вызывает ExcludedNonPakExtensions.Add(TEXT("metalmap"))
5717 Ветка препроцессора — #if DISABLE_NONUFS_INI_WHEN_COOKED
5718   Записывает в IniFileExtension значение TEXT(".ini")
5719   Записывает в GameUserSettingsIniFilename значение TEXT("GameUserSettings.ini")
5723 Записывает в bSigned значение FCoreDelegates::GetPakSigningKeysDelegate().IsBound()
5724 Ветка препроцессора — #if !UE_BUILD_SHIPPING
5725   Обновляет bSigned операцией &= с !FParse::Param(FCommandLine::Get(), TEXT("fileopenlog"))
5728 Объявляет — FString StartupPaksWildcard = GMountStartupPaksWildCard;
5729 Ветка препроцессора — #if !UE_BUILD_SHIPPING
5730   Вызывает FParse::Value(FCommandLine::Get(), TEXT("StartupPaksWildcard="), StartupPaksWildcard)
5733   Записывает в bLookLooseFirst значение FParse::Param(FCommandLine::Get(), TEXT("LookLooseFirst"))
5736 Если (FIoDispatcher::IsInitialized())
5738   Объявляет — FString GlobalUTocPath = FString::Printf(TEXT("%sPaks/global.utoc"), *FPaths::ProjectContentDir());
5739   Объявляет — const bool bShouldMountGlobal = FPlatformFileManager::Get().GetPlatformFile().FileExists(*GlobalUTocPath);
5740   Если (bShouldMountGlobal || PakPlatformFile_IsForceUseIoStore(CmdLine))
5742     Если (ShouldCheckPak())
5744       Вызывает ensure(CheckIoStoreContainerBlockSignatures(*GlobalUTocPath))
5747     Объявляет — FIoDispatcher& IoDispatcher = FIoDispatcher::Get();
5749     Если (UE::IPlatformIoDispatcher* PlatformIoDispatcher = UE::FPlatformIoDispatcher::TryGet())
5751       Записывает в IoDispatcherFileBackend значение UE::IoStore::MakeFileIoDispatcherBackend()
5753     Иначе
5755       Записывает в IoDispatcherFileBackend значение CreateIoDispatcherFileBackend()
5757     Вызывает IoDispatcher.Mount(IoDispatcherFileBackend.ToSharedRef())
5758     Записывает в PackageStoreBackend значение MakeShared<FFilePackageStoreBackend>()
5759     Вызывает FPackageStore::Get().Mount(PackageStoreBackend.ToSharedRef())
5761     Если (bShouldMountGlobal)
5763       Объявляет — TIoStatusOr<FIoContainerHeader> IoDispatcherMountStatus = IoDispatcherFileBackend->Mount(*GlobalUTocPath, 0, FGuid(), FAES::FAESKey());
5764       Если (IoDispatcherMountStatus.IsOk())
5766         Вызывает UE_LOGF(LogPakFile, Display, "Initialized I/O dispatcher file backend. Mounted the global container: %ls", *GlobalUTocPath)
5767         Вызывает IoDispatcher.OnSignatureError().AddLambda([](const FIoSignatureError& Error) { FPakChunkSignatureCheckFailedData FailedData(Error.ContainerName, TPakChunkHash(), TPakChunkHash(), Error.BlockIndex); #if PAKHASH_USE_CRC FailedData.ExpectedHash = GetTypeHash(Error.ExpectedHash); FailedData.ReceivedHash = GetTypeHash(Error.ActualHash); #else FailedData.ExpectedHash = Error.ExpectedHash; FailedData.ReceivedHash = Error.ActualHash; #endif FPakPlatformFile::BroadcastPakChunkSignatureCheckFailure(FailedData); })
5779         Вызывает FIoDispatcherInternal::MountContainerMeta(GlobalUTocPath)
5781       Иначе
5783         Вызывает UE_LOGF(LogPakFile, Error, "Initialized I/O dispatcher file backend. Failed to mount the global container: '%ls'", *IoDispatcherMountStatus.Status().ToString())
5786     Иначе
5788       Вызывает UE_LOGF(LogPakFile, Display, "Initialized I/O dispatcher file backend. Running with -useiostore without the global container.")
5794 Объявляет — TArray<FString> PakFolders;
5795 Вызывает GetPakFolders(FCommandLine::Get(), PakFolders)
5796 Вызывает MountAllPakFiles(PakFolders, StartupPaksWildcard)
5798 Ветка препроцессора — #if !UE_BUILD_SHIPPING
5799   Записывает в GPakExec значение MakeUnique<FPakExec>(*this)
5802 Вызывает FCoreDelegates::OnMountAllPakFiles.BindRaw(this, &FPakPlatformFile::MountAllPakFiles)
5803 Вызывает FCoreDelegates::MountPak.BindRaw(this, &FPakPlatformFile::HandleMountPakDelegate)
5804 Вызывает FCoreDelegates::MountPaksEx.BindLambda([this](TArrayView<UE::FMountPaksExArgs> MountArgs) { return UE::PakFile::Private::FHandleMountPaksExDelegate::HandleDelegate(this, MountArgs); })
5808 Вызывает FCoreDelegates::OnUnmountPak.BindRaw(this, &FPakPlatformFile::HandleUnmountPakDelegate)
5809 Вызывает FCoreDelegates::OnOptimizeMemoryUsageForMountedPaks.BindRaw(this, &FPakPlatformFile::OptimizeMemoryUsageForMountedPaks)
5810 Вызывает FCoreInternalDelegates::GetCurrentlyMountedPaksDelegate().BindLambda([this]() { TArray<FPakListEntry> Paks; GetMountedPaks(Paks); TArray<FMountedPakInfo> PakInfo; PakInfo.Reserve(Paks.Num()); for (const FPakListEntry& Entry : Paks) { PakInfo.Emplace(FMountedPakInfo(Entry.PakFile, Entry.ReadOrder)); } return PakInfo; })
5826 Вызывает FCoreDelegates::OnFEngineLoopInitComplete.AddRaw(this, &FPakPlatformFile::OptimizeMemoryUsageForMountedPaks)
5828 Возвращает !!LowerLevel
```

<a id="sym-1509800"></a>

## FPakPlatformFile::Initialize::__anon358910c81c02

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 5704 · function

```
FPakPlatformFile::Initialize::__anon358910c81c02(float)
```

Лямбда AST · строки 5704–5704

```
5704 Захват лямбды — [this]
5704 Вызывает this->ReleaseOldReaders()
5704 Возвращает true
```

<a id="sym-1509801"></a>

## FPakPlatformFile::Initialize::__anon358910c81d02

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 5768 · function

```
FPakPlatformFile::Initialize::__anon358910c81d02(const FIoSignatureError& Error)
```

Лямбда AST · строки 5768–5778

```
5767 Захват лямбды — []
5769 Объявляет — FPakChunkSignatureCheckFailedData FailedData(Error.ContainerName, TPakChunkHash(), TPakChunkHash(), Error.BlockIndex);
5770 Ветка препроцессора — #if PAKHASH_USE_CRC
5771   Записывает в FailedData.ExpectedHash значение GetTypeHash(Error.ExpectedHash)
5772   Записывает в FailedData.ReceivedHash значение GetTypeHash(Error.ActualHash)
5773   Ветка препроцессора — #else
5774     Записывает в FailedData.ExpectedHash значение Error.ExpectedHash
5775     Записывает в FailedData.ReceivedHash значение Error.ActualHash
5777 Вызывает FPakPlatformFile::BroadcastPakChunkSignatureCheckFailure(FailedData)
```

<a id="sym-1509802"></a>

## FPakPlatformFile::Initialize::__anon358910c81e02

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 5805 · function

```
FPakPlatformFile::Initialize::__anon358910c81e02(TArrayView<UE::FMountPaksExArgs> MountArgs)
```

Лямбда AST · строки 5805–5807

```
5804 Захват лямбды — [this]
5806 Возвращает UE::PakFile::Private::FHandleMountPaksExDelegate::HandleDelegate(this, MountArgs)
```

<a id="sym-1509803"></a>

## FPakPlatformFile::Initialize::__anon358910c81f02

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 5811 · function

```
FPakPlatformFile::Initialize::__anon358910c81f02()
```

Лямбда AST · строки 5811–5824

```
5810 Захват лямбды — [this]
5812 Объявляет — TArray<FPakListEntry> Paks;
5813 Вызывает GetMountedPaks(Paks)
5815 Объявляет — TArray<FMountedPakInfo> PakInfo;
5816 Вызывает PakInfo.Reserve(Paks.Num())
5818 Перебор — for (const FPakListEntry& Entry : Paks)
5820   Вызывает PakInfo.Emplace(FMountedPakInfo(Entry.PakFile, Entry.ReadOrder))
5823 Возвращает PakInfo
```

<a id="sym-1509804"></a>

## FPakPlatformFile::InitializeNewAsyncIO

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 5831 · function

```
void FPakPlatformFile::InitializeNewAsyncIO()
```

AST с фрагментами · строки 5831–5846

```
5833 Ветка препроцессора — #if USE_PAK_PRECACHE
5834   Ветка препроцессора — #if !WITH_EDITOR
5835     Если (FPlatformProcess::SupportsMultithreading() && !FParse::Param(FCommandLine::Get(), TEXT("FileOpenLog")))
5837       Вызывает FPakPrecacher::Init(LowerLevel, FCoreDelegates::GetPakSigningKeysDelegate().IsBound())
5839     Фрагмент с неоднозначным синтаксисом — else
5842   Вызывает UE_CLOGF(FParse::Param(FCommandLine::Get(), TEXT("FileOpenLog")), LogPakFile, Display, "Disabled pak precacher to get an accurate load order. This should only be used to collect gameopenorder.log, as it is quite slow.")
5843   Записывает в GPakCache_Enable значение 0
```

<a id="sym-1509805"></a>

## GetRecursiveAllocatedSize

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 5849 · function

```
uint64 GetRecursiveAllocatedSize(const FPakDirectory & Index)
```

AST · строки 5849–5857

```
5851 Объявляет — uint64 Size = Index.GetAllocatedSize();
5852 Перебор — for (const TPair<FUtf8String, FPakEntryLocation>& kvpair : Index)
5854   Обновляет Size операцией += с kvpair.Key.GetAllocatedSize()
5856 Возвращает Size
```

<a id="sym-1509806"></a>

## GetRecursiveAllocatedSize

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 5858 · function

```
uint64 GetRecursiveAllocatedSize(const FPakFile::FDirectoryIndex & Index)
```

AST · строки 5858–5867

```
5860 Объявляет — uint64 Size = Index.GetAllocatedSize();
5861 Перебор — for (const TPair<FString, FPakDirectory>& kvpair : Index)
5863   Обновляет Size операцией += с kvpair.Key.GetAllocatedSize()
5864   Обновляет Size операцией += с GetRecursiveAllocatedSize(kvpair.Value)
5866 Возвращает Size
```

<a id="sym-1509807"></a>

## GetRecursiveAllocatedSize

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 5869 · function

```
uint64 GetRecursiveAllocatedSize(const UE::PakFile::Private::FDirectoryTreeIndex & Index)
```

AST · строки 5869–5877

```
5871 Объявляет — uint64 Size = Index.GetAllocatedSize();
5872 Перебор — for (const TPair<FStringView, const FPakDirectory&> kvpair : Index)
5874   Обновляет Size операцией += с GetRecursiveAllocatedSize(kvpair.Value)
5876 Возвращает Size
```

<a id="sym-1509808"></a>

## FPakPlatformFile::ReleaseOldReaders

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 5888 · function

```
void FPakPlatformFile::ReleaseOldReaders()
```

AST · строки 5888–5900

```
5890 Если (GPakReaderReleaseDelay == 0.0f)
5891   Завершает вызов без значения
5894 Объявляет — TArray<FPakListEntry> LocalPaks;
5895 Вызывает GetMountedPaks(LocalPaks)
5896 Перебор — for (FPakListEntry& Entry : LocalPaks)
5898   Вызывает Entry.PakFile->ReleaseOldReaders(GPakReaderReleaseDelay)
```

<a id="sym-1509809"></a>

## FPakPlatformFile::OptimizeMemoryUsageForMountedPaks

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 5902 · function

```
void FPakPlatformFile::OptimizeMemoryUsageForMountedPaks()
```

AST · строки 5902–5995

```
5904 Ветка препроцессора — #if !UE_BUILD_SHIPPING
5906   Объявляет — bool bUnloadPakEntryFilenamesIfPossible = false;
5907   Вызывает GConfig->GetBool(TEXT("Pak"), TEXT("UnloadPakEntryFilenamesIfPossible"), bUnloadPakEntryFilenamesIfPossible, GEngineIni)
5908   Если (bUnloadPakEntryFilenamesIfPossible)
5910     Вызывает UE_LOGF(LogPakFile, Warning, "The UnloadPakEntryFilenamesIfPossible has been deprecated and is no longer sufficient to specify the unloading of pak files.\n" "The choice to not load pak files is now made earlier than Ini settings are available.\n" "To specify that filenames should be removed from the runtime PakFileIndex, use the new runtime delegate FPakPlatformFile::GetPakSetIndexSettingsDelegate().\n" "In a global variable constructor that executes before the process main function, bind this delegate to a function that sets the output bool bKeepFullDirectory to false.\n" "See FShooterPreMainCallbacks in Samples\\Games\\ShooterGame\\Source\\ShooterGame\\Private\\ShooterGameModule.cpp for an example binding.")
5919 Ветка препроцессора — #if ENABLE_PAKFILE_RUNTIME_PRUNING || !UE_BUILD_SHIPPING
5920   Объявляет — TArray<FPakListEntry> Paks;
5921   Объявляет — bool bNeedsPaks = false;
5924 Ветка препроцессора — #if !UE_BUILD_SHIPPING
5925   Записывает в bNeedsPaks значение true
5927 Ветка препроцессора — #if ENABLE_PAKFILE_RUNTIME_PRUNING
5928   Записывает в bNeedsPaks значение bNeedsPaks || FPakFile::bSomePakNeedsPruning
5930 Если (bNeedsPaks)
5932   Вызывает GetMountedPaks(Paks)
5935 Ветка препроцессора — #if ENABLE_PAKFILE_RUNTIME_PRUNING
5936   Если (FPakFile::bSomePakNeedsPruning)
5938     Перебор — for (FPakListEntry& Pak : Paks)
5940       Объявляет — FPakFile* PakFile = Pak.PakFile;
5941       Если (PakFile->bWillPruneDirectoryIndex)
5943         Вызывает check(PakFile->bHasPathHashIndex)
5944         Объявляет — FWriteScopeLock DirectoryLock(PakFile->DirectoryIndexLock);
5945         Если (PakFile->bNeedsLegacyPruning)
5947           Вызывает FPakFile::PruneDirectoryIndexInternal(&PakFile->DirectoryIndex, &PakFile->DirectoryTreeIndex, &PakFile->PrunedDirectoryIndex, &PakFile->PrunedDirectoryTreeIndex, PakFile->MountPoint)
5949           Записывает в PakFile->bNeedsLegacyPruning значение false
5952         Вызывает Swap(PakFile->DirectoryIndex, PakFile->PrunedDirectoryIndex)
5953         Вызывает PakFile->PrunedDirectoryIndex.Empty()
5954         Ветка препроцессора — #if ENABLE_PAKFILE_USE_DIRECTORY_TREE
5955           Вызывает Swap(PakFile->DirectoryTreeIndex, PakFile->PrunedDirectoryTreeIndex)
5956           Вызывает PakFile->PrunedDirectoryTreeIndex.Empty()
5958         Записывает в PakFile->bHasFullDirectoryIndex значение false
5959         Записывает в PakFile->bWillPruneDirectoryIndex значение false
5965 Ветка препроцессора — #if !UE_BUILD_SHIPPING
5966   Объявляет — uint64 DirectoryHashSize = 0;
5967   Объявляет — uint64 PathHashSize = 0;
5968   Объявляет — uint64 EntriesSize = 0;
5969   Объявляет — uint64 DirTreeIndexSize = 0;
5971   Перебор — for (FPakListEntry& Pak : Paks)
5973     Объявляет — FPakFile* PakFile = Pak.PakFile;
5975     Объявляет — FPakFile::FScopedPakDirectoryIndexAccess ScopeAccess(*PakFile);
5976     Обновляет DirectoryHashSize операцией += с GetRecursiveAllocatedSize(PakFile->DirectoryIndex)
5977     Ветка препроцессора — #if ENABLE_PAKFILE_USE_DIRECTORY_TREE
5978       Обновляет DirTreeIndexSize операцией += с GetRecursiveAllocatedSize(PakFile->DirectoryTreeIndex)
5981     Ветка препроцессора — #if ENABLE_PAKFILE_RUNTIME_PRUNING
5982       Обновляет DirectoryHashSize операцией += с GetRecursiveAllocatedSize(PakFile->PrunedDirectoryIndex)
5983       Ветка препроцессора — #if ENABLE_PAKFILE_USE_DIRECTORY_TREE
5984         Обновляет DirTreeIndexSize операцией += с GetRecursiveAllocatedSize(PakFile->PrunedDirectoryTreeIndex)
5988     Обновляет PathHashSize операцией += с PakFile->PathHashIndex.GetAllocatedSize()
5989     Обновляет EntriesSize операцией += с PakFile->EncodedPakEntries.GetAllocatedSize()
5990     Обновляет EntriesSize операцией += с PakFile->Files.GetAllocatedSize()
5992   Вызывает UE_LOGF(LogPakFile, Log, "AllPaks IndexSizes: DirectoryHashSize=%llu, PathHashSize=%llu, EntriesSize=%llu, DirTreeIndexSize=%llu, TotalSize=%llu", DirectoryHashSize, PathHashSize, EntriesSize, DirTreeIndexSize, DirectoryHashSize + PathHashSize + EntriesSize + DirTreeIndexSize)
```

<a id="sym-1509810"></a>

## FPakPlatformFile::Mount

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 5998 · function

```
bool FPakPlatformFile::Mount(const TCHAR * InPakFilename,uint32 PakOrder,const TCHAR * InPath,bool bLoadIndex,FPakListEntry * OutPakListEntry)
```

AST · строки 5998–6014

```
6005 Объявляет — FPakMountArgs MountArgs { .PakFilename = InPakFilename, .PakOrder = PakOrder, .Path = InPath, .bLoadIndex = bLoadIndex };
6013 Возвращает Mount(MountArgs, nullptr, OutPakListEntry)
```

<a id="sym-1509811"></a>

## FPakPlatformFile::Mount

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 6016 · function

```
bool FPakPlatformFile::Mount(const FPakMountArgs & MountArgs,FIoStatus * OutIoMountStatus,FPakListEntry * OutPakListEntry)
```

AST · строки 6016–6286

```
6018 Вызывает LLM_SCOPE_BYNAME(TEXT("FileSystem/PakFile"))
6020 Объявляет — const TCHAR* InPakFilename = MountArgs.PakFilename;
6021 Объявляет — uint32 PakOrder = MountArgs.PakOrder;
6022 Объявляет — const TCHAR* InPath = MountArgs.Path;
6023 Объявляет — const bool bLoadIndex = MountArgs.bLoadIndex;
6025 Объявляет — bool bPakSuccess = false;
6026 Объявляет — FIoStatus IoStoreSuccess = FIoStatus::Unknown;
6027 Если (LowerLevel->FileExists(InPakFilename))
6029   Объявляет — TRefCountPtr<FPakFile> Pak = MakeRefCount<FPakFile>(LowerLevel, InPakFilename, bSigned, bLoadIndex);
6030   Если (Pak.GetReference()->IsValid())
6032     Если (!Pak->GetInfo().EncryptionKeyGuid.IsValid() || UE::FEncryptionKeyManager::Get().ContainsKey(Pak->GetInfo().EncryptionKeyGuid))
6034       Если (InPath != nullptr)
6036         Вызывает Pak->SetMountPoint(InPath)
6038       Объявляет — FString PakFilename = InPakFilename;
6039       Если (PakFilename.EndsWith(TEXT("_P.pak")))
6043         Объявляет — uint32 ChunkVersionNumber = 1;
6044         Объявляет — FString StrippedPakFilename = PakFilename.LeftChop(6);
6045         Объявляет — int32 VersionEndIndex = PakFilename.Find("_", ESearchCase::CaseSensitive, ESearchDir::FromEnd);
6046         Если (VersionEndIndex != INDEX_NONE && VersionEndIndex > 0)
6048           Объявляет — int32 VersionStartIndex = PakFilename.Find("_", ESearchCase::CaseSensitive, ESearchDir::FromEnd, VersionEndIndex - 1);
6049           Если (VersionStartIndex != INDEX_NONE)
6051             Операция — VersionStartIndex++
6052             Объявляет — FString VersionString = PakFilename.Mid(VersionStartIndex, VersionEndIndex - VersionStartIndex);
6053             Если (VersionString.IsNumeric())
6055               Объявляет — int32 ChunkVersionSigned = FCString::Atoi(*VersionString);
6056               Если (ChunkVersionSigned >= 1)
6059                 Записывает в ChunkVersionNumber значение (uint32)ChunkVersionSigned + 1
6064         Обновляет PakOrder операцией += с 100 * ChunkVersionNumber
6068       Записывает в bPakSuccess значение true
6070     Иначе
6072       Вызывает UE_LOGF(LogPakFile, Display, "Deferring mount of pak \"%ls\" until encryption key '%ls' becomes available", InPakFilename, *Pak->GetInfo().EncryptionKeyGuid.ToString())
6074       Вызывает check(!UE::FEncryptionKeyManager::Get().ContainsKey(Pak->GetInfo().EncryptionKeyGuid))
6075       Объявляет — FPakListDeferredEntry& Entry = PendingEncryptedPakFiles[PendingEncryptedPakFiles.Add(FPakListDeferredEntry())];
6076       Записывает в Entry.Filename значение InPakFilename
6077       Записывает в Entry.Path значение InPath
6078       Записывает в Entry.ReadOrder значение PakOrder
6079       Записывает в Entry.EncryptionKeyGuid значение Pak->GetInfo().EncryptionKeyGuid
6080       Записывает в Entry.PakchunkIndex значение Pak->PakchunkIndex
6081       Записывает в Entry.MountOptions значение MountArgs.MountOptions
6082       Записывает в Entry.bLoadIndex значение bLoadIndex
6084       Вызывает Pak.SafeRelease()
6086       Если (OutIoMountStatus)
6088         Записывает в *OutIoMountStatus значение FIoStatus(EIoErrorCode::PendingEncryptionKey, TEXT("Encryption key not available"))
6091       Возвращает false
6094   Иначе
6096     Вызывает UE_LOGF(LogPakFile, Warning, "Failed to mount pak \"%ls\", pak is invalid.", InPakFilename)
6097     Записывает в IoStoreSuccess значение FIoStatus(EIoErrorCode::SignatureError, TEXT("Pak is invalid"))
6100   Если (!bPakSuccess)
6102     Вызывает Pak.SafeRelease()
6104   Иначе
6106     Если (!IoDispatcherFileBackend.IsValid() || EnumHasAnyFlags(MountArgs.MountOptions.MountFlags, FPakMountOptions::EMountFlags::SkipContainerFile))
6108       Записывает в IoStoreSuccess значение FIoStatus::Ok
6110     Иначе
6112       Объявляет — FGuid EncryptionKeyGuid = Pak->GetInfo().EncryptionKeyGuid;
6113       Объявляет — FAES::FAESKey EncryptionKey;
6115       Если (!UE::FEncryptionKeyManager::Get().TryGetKey(EncryptionKeyGuid, EncryptionKey))
6117         Если (!EncryptionKeyGuid.IsValid() && FCoreDelegates::GetPakEncryptionKeyDelegate().IsBound())
6119           Вызывает FCoreDelegates::GetPakEncryptionKeyDelegate().Execute(EncryptionKey.Key)
6123       Объявляет — const FString UtocPath = FPaths::ChangeExtension(InPakFilename, TEXT(".utoc"));
6124       Если (FPlatformFileManager::Get().GetPlatformFile().FileExists(*UtocPath))
6126         Вызывает FIoDispatcherInternal::MountContainerMeta(UtocPath)
6128         Если (ShouldCheckPak())
6130           Вызывает ensure(CheckIoStoreContainerBlockSignatures(*UtocPath))
6133         Объявляет — UE::IoStore::ETocMountOptions TocMountOptions = UE::IoStore::ETocMountOptions::None;
6134         Если (EnumHasAnyFlags(MountArgs.MountOptions.MountFlags, FPakMountOptions::EMountFlags::WithSoftReferences))
6136           Обновляет TocMountOptions операцией |= с UE::IoStore::ETocMountOptions::WithSoftReferences
6139         Объявляет — TIoStatusOr<FIoContainerHeader> MountResult = IoDispatcherFileBackend->Mount( *UtocPath, PakOrder, EncryptionKeyGuid, EncryptionKey, TocMountOptions);
6141         Записывает в IoStoreSuccess значение MountResult.Status()
6143         Если (MountResult.IsOk())
6145           Записывает в Pak->IoContainerHeader значение MakeUnique<FIoContainerHeader>(MountResult.ConsumeValueOrDie())
6146           Ветка препроцессора — #if WITH_EDITOR
6147             Объявляет — FString OptionalSegmentUtocPath = FPaths::ChangeExtension(InPakFilename, FString::Printf(TEXT("%s.utoc"), FPackagePath::GetOptionalSegmentExtensionModifier()));
6148             Если (FPlatformFileManager::Get().GetPlatformFile().FileExists(*OptionalSegmentUtocPath))
6150               Записывает в MountResult значение IoDispatcherFileBackend->Mount(*OptionalSegmentUtocPath, PakOrder, EncryptionKeyGuid, EncryptionKey)
6151               Записывает в IoStoreSuccess значение MountResult.Status()
6153               Если (MountResult.IsOk())
6155                 Вызывает PackageStoreBackend->Mount(Pak->IoContainerHeader.Get(), PakOrder)
6156                 Вызывает UE_LOGF(LogPakFile, Display, "Mounted IoStore container \"%ls\"", *UtocPath)
6158                 Записывает в Pak->OptionalSegmentIoContainerHeader значение MakeUnique<FIoContainerHeader>(MountResult.ConsumeValueOrDie())
6159                 Вызывает PackageStoreBackend->Mount(Pak->OptionalSegmentIoContainerHeader.Get(), PakOrder)
6160                 Вызывает UE_LOGF(LogPakFile, Display, "Mounted optional segment extension IoStore container \"%ls\"", *OptionalSegmentUtocPath)
6162               Иначе
6164                 Вызывает UE_LOGF(LogPakFile, Warning, "Failed to mount optional segment extension IoStore container \"%ls\" [%ls]", *OptionalSegmentUtocPath, *MountResult.Status().ToString())
6165                 Вызывает FCoreDelegates::PakFileMountFailedDelegate.Broadcast(OptionalSegmentUtocPath)
6168             Иначе
6170               Вызывает PackageStoreBackend->Mount(Pak->IoContainerHeader.Get(), PakOrder)
6171               Вызывает UE_LOGF(LogPakFile, Display, "Mounted IoStore container \"%ls\"", *UtocPath)
6173             Ветка препроцессора — #else
6174               Вызывает PackageStoreBackend->Mount(Pak->IoContainerHeader.Get(), PakOrder)
6175               Вызывает UE_LOGF(LogPakFile, Display, "Mounted IoStore container \"%ls\"", *UtocPath)
6178         Иначе
6180           Вызывает UE_LOGF(LogPakFile, Warning, "Failed to mount IoStore container \"%ls\" [%ls]", *UtocPath, *MountResult.Status().ToString())
6181           Вызывает FCoreDelegates::PakFileMountFailedDelegate.Broadcast(UtocPath)
6184       Иначе
6186         Если (UE::PakFile::Private::MountFailsOnMissingUToc())
6188           Записывает в IoStoreSuccess значение FIoStatus(EIoErrorCode::NotFound, TEXT("utoc not found"))
6189           Вызывает UE_LOGF(LogPakFile, Warning, "IoStore container \"%ls\" not found", *UtocPath)
6190           Вызывает FCoreDelegates::PakFileMountFailedDelegate.Broadcast(UtocPath)
6192         Иначе
6194           Записывает в IoStoreSuccess значение FIoStatus::Ok
6199     Если (!IoStoreSuccess.IsOk())
6201       Вызывает Pak.SafeRelease()
6203     Иначе
6206       Объявляет — UE::TScopeLock ScopedLock(PakListCritical);
6207       Объявляет — FPakListEntry Entry;
6208       Записывает в Entry.ReadOrder значение PakOrder
6209       Записывает в Entry.PakFile значение Pak
6210       Вызывает Pak->SetIsMounted(true)
6211       Вызывает PakFiles.Add(Entry)
6212       Ветка препроцессора — #if !UE_BUILD_SHIPPING
6213         Вызывает bProcessHasEverMountedAPakFile.store(true, std::memory_order_relaxed)
6215       Вызывает PakFiles.StableSort()
6217       Если (OutPakListEntry)
6219         Записывает в *OutPakListEntry значение MoveTemp(Entry)
6223       Если (FCoreInternalDelegates::GetOnPakMountOperation().IsBound())
6225         Вызывает FCoreInternalDelegates::GetOnPakMountOperation().Broadcast(EMountOperation::Mount, InPakFilename, PakOrder)
6228       Объявляет — double OnPakFileMounted2Time = 0.0;
6230       Объявляет — FScopedDurationTimer Timer(OnPakFileMounted2Time);
6232       Вызывает FCoreDelegates::GetOnPakFileMounted2().Broadcast(*Pak)
6235       Вызывает UE_LOGF(LogPakFile, Display, "Mounted Pak file '%ls', mount point: '%ls'", InPakFilename, *Pak->GetMountPoint())
6236       Вызывает UE_LOGF(LogPakFile, Verbose, "OnPakFileMounted2Time == %lf", OnPakFileMounted2Time)
6239       Объявляет — FString NormalizedPakMountPoint = FPaths::CreateStandardFilename(Pak->GetMountPoint());
6240       Объявляет — bool bIsMountingToRoot = NormalizedPakMountPoint == FPaths::CreateStandardFilename(FPaths::RootDir());
6241       Ветка препроцессора — #if WITH_EDITOR
6242         Обновляет bIsMountingToRoot операцией |= с NormalizedPakMountPoint == FPaths::CreateStandardFilename(FPaths::GameFeatureRootPrefix())
6244       Если (!bIsMountingToRoot)
6246         Объявляет — FString OutPackageName;
6247         Объявляет — const FString& MountPoint = Pak->GetMountPoint();
6248         Если (!FPackageName::TryConvertFilenameToLongPackageName(MountPoint, OutPackageName))
6253           Объявляет — FString MountPointAbsPath = FPaths::ConvertRelativePathToFull(MountPoint);
6254           Объявляет — bool bParentOfMountPoint = false;
6255           Перебор — for (const FString& ExistingMountPoint : FPackageName::QueryMountPointLocalAbsPaths())
6257             Если (FPathViews::IsParentPathOf(MountPointAbsPath, ExistingMountPoint))
6259               Записывает в bParentOfMountPoint значение true
6260               Выходит из ближайшего цикла или switch — break;
6263           Если (!bParentOfMountPoint)
6265             Вызывает UE_LOGF(LogPakFile, Display, "Mount point '%ls' is not mounted to a valid Root Path yet, " "assets in this pak file may not be accessible until a corresponding UFS Mount Point is added through FPackageName::RegisterMountPoint.", *MountPoint)
6274 Иначе
6276   Вызывает UE_LOGF(LogPakFile, Warning, "Failed to open pak \"%ls\"", InPakFilename)
6277   Записывает в IoStoreSuccess значение FIoStatus(EIoErrorCode::NotFound, TEXT("Pak not found"))
6280 Если (OutIoMountStatus)
6282   Записывает в *OutIoMountStatus значение IoStoreSuccess
6285 Возвращает bPakSuccess && IoStoreSuccess.IsOk()
```

<a id="sym-1509812"></a>

## FPakPlatformFile::Unmount

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 6288 · function

```
bool FPakPlatformFile::Unmount(const TCHAR * InPakFilename)
```

AST с фрагментами · строки 6288–6356

```
6290 Объявляет — TRefCountPtr<FPakFile> UnmountedPak;
6291 Объявляет — bool bRemovedContainerFile = false;
6293 Объявляет — UE::TScopeLock ScopedLock(PakListCritical);
6294 Цикл — for (int32 PakIndex = 0; PakIndex < PakFiles.Num(); PakIndex++)
6296   Объявляет — FPakListEntry& PakListEntry = PakFiles[PakIndex];
6297   Если (PakFiles[PakIndex].PakFile->GetFilename() == InPakFilename)
6299     Записывает в UnmountedPak значение MoveTemp(PakListEntry.PakFile)
6300     Вызывает PakFiles.RemoveAt(PakIndex)
6301     Выходит из ближайшего цикла или switch — break;
6306 Если (UnmountedPak)
6308   Вызывает FCoreDelegates::GetOnPakFileUnmounting().Broadcast(*UnmountedPak)
6309   Вызывает RemoveCachedPakSignaturesFile(*UnmountedPak->GetFilename())
6312 Если (IoDispatcherFileBackend.IsValid())
6314   Если (UnmountedPak)
6316     Вызывает PackageStoreBackend->Unmount(UnmountedPak->IoContainerHeader.Get())
6318   Объявляет — FString ContainerPath = FPaths::ChangeExtension(InPakFilename, FString());
6319   Записывает в bRemovedContainerFile значение IoDispatcherFileBackend->Unmount(*ContainerPath)
6320   Ветка препроцессора — #if WITH_EDITOR
6321     Если (UnmountedPak && UnmountedPak->OptionalSegmentIoContainerHeader.IsValid())
6323       Вызывает PackageStoreBackend->Unmount(UnmountedPak->OptionalSegmentIoContainerHeader.Get())
6324       Объявляет — FString OptionalSegmentContainerPath = ContainerPath + FPackagePath::GetOptionalSegmentExtensionModifier();
6325       Вызывает IoDispatcherFileBackend->Unmount(*OptionalSegmentContainerPath)
6330 Если (UnmountedPak)
6332   Вызывает UnmountedPak->Readers.Empty()
6334 Ветка препроцессора — #if USE_PAK_PRECACHE
6335   Если (GPakCache_Enable)
6339     Вызывает FPakPrecacher::Get().Unmount(InPakFilename, UnmountedPak.GetReference())
6340     Вызывает check(!UnmountedPak || !UnmountedPak->GetIsMounted())
6342   Фрагмент с неоднозначным синтаксисом — else
6345 Если (UnmountedPak)
6347   Вызывает UnmountedPak->SetIsMounted(false)
6351 Если (UnmountedPak)
6353   Вызывает FCoreDelegates::GetOnPakFileUnmounted().Broadcast(*UnmountedPak)
6355 Возвращает UnmountedPak.IsValid() || bRemovedContainerFile
```

<a id="sym-1509813"></a>

## FPakPlatformFile::ReloadPakReaders

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 6358 · function

```
bool FPakPlatformFile::ReloadPakReaders()
```

AST · строки 6358–6376

```
6360 Объявляет — TArray<FPakListEntry> Paks;
6361 Вызывает GetMountedPaks(Paks)
6362 Перебор — for (FPakListEntry& Pak : Paks)
6364   Если (!Pak.PakFile->RecreatePakReaders(LowerLevel))
6366     Возвращает false
6370 Если (IoDispatcherFileBackend)
6372   Вызывает IoDispatcherFileBackend->ReopenAllFileHandles()
6375 Возвращает true
```

<a id="sym-1509814"></a>

## FPakPlatformFile::CreatePakFileHandle

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 6378 · function

```
IFileHandle * FPakPlatformFile::CreatePakFileHandle(const TCHAR * Filename,const TRefCountPtr<FPakFile> & PakFile,const FPakEntry * FileEntry)
```

AST · строки 6378–6409

```
6380 Объявляет — IFileHandle* Result = nullptr;
6381 Объявляет — TAcquirePakReaderFunction AcquirePakReader = [StoredPakFile=TRefCountPtr<FPakFile>(PakFile), LowerLevelPlatformFile = LowerLevel]() -> FSharedPakReader { return StoredPakFile->GetSharedReader(LowerLevelPlatformFile); };
6387 Объявляет — const TRefCountPtr<const FPakFile>& ConstPakFile = (const TRefCountPtr<const FPakFile>&)PakFile;
6388 Если (FileEntry->CompressionMethodIndex != 0 && PakFile->GetInfo().Version >= FPakInfo::PakFile_Version_CompressionEncryption)
6390   Если (FileEntry->IsEncrypted())
6392     Записывает в Result значение new FPakFileHandle< FPakCompressedReaderPolicy<FPakSimpleEncryption> >(ConstPakFile, *FileEntry, AcquirePakReader)
6394   Иначе
6396     Записывает в Result значение new FPakFileHandle< FPakCompressedReaderPolicy<> >(ConstPakFile, *FileEntry, AcquirePakReader)
6399 Иначе
6399   Если (FileEntry->IsEncrypted())
6401     Записывает в Result значение new FPakFileHandle< FPakReaderPolicy<FPakSimpleEncryption> >(ConstPakFile, *FileEntry, AcquirePakReader)
6403   Иначе
6405     Записывает в Result значение new FPakFileHandle<>(ConstPakFile, *FileEntry, AcquirePakReader)
6408 Возвращает Result
```

<a id="sym-1509815"></a>

## FPakPlatformFile::CreatePakFileHandle::__anon358910c82002

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 6382 · function

```
FSharedPakReader FPakPlatformFile::CreatePakFileHandle::__anon358910c82002()
```

Лямбда AST · строки 6382–6384

```
6381 Захват лямбды — [StoredPakFile=TRefCountPtr<FPakFile>(PakFile), LowerLevelPlatformFile = LowerLevel]
6383 Возвращает StoredPakFile->GetSharedReader(LowerLevelPlatformFile)
```

<a id="sym-1509816"></a>

## FPakPlatformFile::MountAllPakFiles

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 6411 · function

```
int32 FPakPlatformFile::MountAllPakFiles(const TArray<FString> & PakFolders)
```

AST · строки 6411–6414

```
6413 Возвращает MountAllPakFiles(PakFolders, TEXT(ALL_PAKS_WILDCARD))
```

<a id="sym-1509817"></a>

## FPakPlatformFile::MountAllPakFiles

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 6416 · function

```
int32 FPakPlatformFile::MountAllPakFiles(const TArray<FString> & PakFolders,const FString & WildCard)
```

AST · строки 6416–6485

```
6418 Объявляет — int32 NumPakFilesMounted = 0;
6420 Объявляет — bool bMountPaks = true;
6421 Объявляет — TArray<FString> PaksToLoad;
6422 Ветка препроцессора — #if !UE_BUILD_SHIPPING
6424   Объявляет — FString CmdLinePaksToLoad;
6425   Если (FParse::Value(FCommandLine::Get(), TEXT("-paklist="), CmdLinePaksToLoad))
6427     Вызывает CmdLinePaksToLoad.ParseIntoArray(PaksToLoad, TEXT("+"), true)
6431 Если (bMountPaks)
6433   Объявляет — TArray<FString> FoundPakFiles;
6434   Вызывает FindAllPakFiles(LowerLevel, PakFolders, WildCard, FoundPakFiles)
6437   Если (FoundPakFiles.Num() == 0)
6439     Вызывает FindAllPakFiles(LowerLevel, PakFolders, ALL_PAKS_WILDCARD, FoundPakFiles)
6443   Вызывает FoundPakFiles.Sort(TGreater<FString>())
6446   Объявляет — TArray<FPakListEntry> ExistingPaks;
6447   Вызывает GetMountedPaks(ExistingPaks)
6448   Объявляет — TSet<FString> ExistingPaksFileName;
6450   Перебор — for (const FPakListEntry& Pak : ExistingPaks)
6452     Вызывает ExistingPaksFileName.Add(Pak.PakFile->GetFilename())
6456   Цикл — for (int32 PakFileIndex = 0; PakFileIndex < FoundPakFiles.Num(); PakFileIndex++)
6458     Объявляет — const FString& PakFilename = FoundPakFiles[PakFileIndex];
6460     Вызывает UE_LOGF(LogPakFile, Display, "Found Pak file %ls attempting to mount.", *PakFilename)
6462     Если (PaksToLoad.Num() && !PaksToLoad.Contains(FPaths::GetBaseFilename(PakFilename)))
6464       Переходит к следующей итерации — continue;
6467     Если (ExistingPaksFileName.Contains(PakFilename))
6469       Вызывает UE_LOGF(LogPakFile, Display, "Pak file %ls already exists.", *PakFilename)
6470       Переходит к следующей итерации — continue;
6473     Объявляет — uint32 PakOrder = GetPakOrderFromPakFilePath(PakFilename);
6475     Вызывает UE_LOGF(LogPakFile, Display, "Mounting pak file %ls.", *PakFilename)
6477     Вызывает SCOPED_BOOT_TIMING("Pak_Mount")
6478     Если (Mount(*PakFilename, PakOrder))
6480       Операция — ++NumPakFilesMounted
6484 Возвращает NumPakFilesMounted
```

<a id="sym-1509818"></a>

## FPakPlatformFile::GetPakOrderFromPakFilePath

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 6487 · function

```
int32 FPakPlatformFile::GetPakOrderFromPakFilePath(const FStringView PakFilePath)
```

AST · строки 6487–6507

```
6489 Если (PakFilePath.StartsWith(FString::Printf(TEXT("%sPaks/%s-"), *FPaths::ProjectContentDir(), FApp::GetProjectName())))
6491   Возвращает 4
6493 Иначе
6493   Если (PakFilePath.StartsWith(FPaths::ProjectContentDir()))
6495     Возвращает 3
6497   Иначе
6497     Если (PakFilePath.StartsWith(FPaths::EngineContentDir()))
6499       Возвращает 2
6501     Иначе
6501       Если (PakFilePath.StartsWith(FPaths::ProjectSavedDir()))
6503         Возвращает 1
6506 Возвращает 0
```

<a id="sym-1509819"></a>

## FPakPlatformFile::HandleMountPakDelegate

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 6509 · function

```
IPakFile * FPakPlatformFile::HandleMountPakDelegate(const FString & PakFilePath,int32 PakOrder)
```

AST · строки 6509–6524

```
6511 Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("Mounting pak file: %s \n"), *PakFilePath)
6513 Если (PakOrder == INDEX_NONE)
6515   Записывает в PakOrder значение GetPakOrderFromPakFilePath(PakFilePath)
6518 Объявляет — FPakListEntry Pak;
6519 Если (Mount(*PakFilePath, PakOrder, nullptr, true, &Pak))
6521   Возвращает Pak.PakFile
6523 Возвращает nullptr
```

<a id="sym-1509820"></a>

## UE::PakFile::Private::FPakEntryFilenameSetKeyFuncs::GetSetKey

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 6534 · function

```
KeyInitType UE::PakFile::Private::FPakEntryFilenameSetKeyFuncs::GetSetKey(ElementInitType Element)
```

AST · строки 6534–6537

```
6536 Возвращает MakeStringView(Element.PakFile->GetFilename())
```

<a id="sym-1509821"></a>

## UE::PakFile::Private::FPakEntryFilenameSetKeyFuncs::Matches

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 6539 · function

```
bool UE::PakFile::Private::FPakEntryFilenameSetKeyFuncs::Matches(KeyInitType A,KeyInitType B)
```

AST · строки 6539–6542

```
6541 Возвращает DefaultKeyFuncs<FStringView, bInAllowDuplicateKeys>::Matches(A, B)
```

<a id="sym-1509822"></a>

## UE::PakFile::Private::FPakEntryFilenameSetKeyFuncs::GetKeyHash

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 6544 · function

```
uint32 UE::PakFile::Private::FPakEntryFilenameSetKeyFuncs::GetKeyHash(KeyInitType Key)
```

AST · строки 6544–6547

```
6546 Возвращает DefaultKeyFuncs<FStringView, bInAllowDuplicateKeys>::GetKeyHash(Key)
```

<a id="sym-1509823"></a>

## UE::PakFile::Private::FHandleMountPaksExDelegate::HandleDelegate

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 6551 · function

```
bool UE::PakFile::Private::FHandleMountPaksExDelegate::HandleDelegate(FPakPlatformFile * Self,TArrayView<UE::FMountPaksExArgs> MountArgs)
```

Границы Ctags · строки 6551–6620

```
6555 Объявляет — bool bMountedAnything = false;
6558 Объявляет — TSet<FPakPlatformFile::FPakListEntry, UE::PakFile::Private::FPakEntryFilenameSetKeyFuncs<>> MountedPaks;
6559 Если (MountArgs.Num() > 0)
6561   Объявляет — UE::TScopeLock ScopedLock(Self->PakListCritical);
6562   Вызывает MountedPaks.Empty(Self->PakFiles.Num())
6563   Перебор — for (FPakPlatformFile::FPakListEntry& Entry : Self->PakFiles)
6565     Вызывает MountedPaks.Add(Entry)
6569 Перебор — for (UE::FMountPaksExArgs& Args : MountArgs)
6571   Объявляет — const FStringView PakFilePathView(Args.PakFilePath);
6573   Если (const FPakPlatformFile::FPakListEntry* MountedPak = MountedPaks.FindByHash(GetTypeHash(PakFilePathView), Args.PakFilePath))
6575     Вызывает UE_LOGF(LogPakFile, Warning, "Pak file %ls already exists, skipping mount.", Args.PakFilePath)
6576     Записывает в Args.Result значение MakeValue(UE::FMountPaksExArgs::FMountResult{ MountedPak->PakFile.GetReference() })
6577     Переходит к следующей итерации — continue;
6580   Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("Mounting pak file: %s \n"), Args.PakFilePath)
6582   Объявляет — int32 PakOrder = Args.Order;
6583   Если (PakOrder == INDEX_NONE)
6585     Записывает в PakOrder значение Self->GetPakOrderFromPakFilePath(PakFilePathView)
6588   Объявляет — FPakMountArgs PakMountArgs { .PakFilename = Args.PakFilePath, .PakOrder = static_cast<uint32>(PakOrder), .MountOptions = Args.MountOptions };
6595   Объявляет — FIoStatus IoMountStatus;
6596   Объявляет — FPakPlatformFile::FPakListEntry Pak;
6597   Объявляет — const bool bMountSuccess = Self->Mount(PakMountArgs, &IoMountStatus, &Pak);
6599   Записывает в bMountedAnything значение bMountedAnything || bMountSuccess
6601   Если (bMountSuccess)
6603     Записывает в Args.Result значение MakeValue(UE::FMountPaksExArgs::FMountResult{ Pak.PakFile.GetReference() })
6605   Иначе
6605     Если ((IoMountStatus.GetErrorCode() == EIoErrorCode::PendingEncryptionKey) && !EnumHasAnyFlags(PakMountArgs.MountOptions.MountFlags, FPakMountOptions::EMountFlags::ReportDecryptionFailure))
6609       Записывает в Args.Result значение MakeValue(UE::FMountPaksExArgs::FMountResult{ nullptr })
6611     Иначе
6614       Объявляет — UE::UnifiedError::FError Error = UE::IoStore::ConvertError(IoMountStatus);
6615       Записывает в Args.Result значение MakeError(MoveTemp(Error))
6619 Возвращает bMountedAnything
```

<a id="sym-1509824"></a>

## FPakPlatformFile::HandleUnmountPakDelegate

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 6622 · function

```
bool FPakPlatformFile::HandleUnmountPakDelegate(const FString & PakFilePath)
```

AST · строки 6622–6627

```
6624 Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("Unmounting pak file: %s \n"), *PakFilePath)
6626 Возвращает Unmount(*PakFilePath)
```

<a id="sym-1509825"></a>

## FPakPlatformFile::RegisterEncryptionKey

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 6629 · function

```
void FPakPlatformFile::RegisterEncryptionKey(const FGuid & InGuid,const FAES::FAESKey & InKey)
```

AST · строки 6629–6688

```
6631 Объявляет — int32 NumMounted = 0;
6632 Объявляет — TSet<int32> ChunksToNotify;
6635 Объявляет — const TArray<FPakListDeferredEntry> LocalPendingEncryptedPakFiles = PendingEncryptedPakFiles;
6636 Перебор — for (const FPakListDeferredEntry& Entry : LocalPendingEncryptedPakFiles)
6638   Если (Entry.EncryptionKeyGuid == InGuid)
6640     Объявляет — FPakMountArgs MountArgs { .PakFilename = *Entry.Filename, .PakOrder = Entry.ReadOrder, .Path = Entry.Path.Len() == 0 ? nullptr : *Entry.Path, .MountOptions = Entry.MountOptions, .bLoadIndex = Entry.bLoadIndex };
6649     Если (Mount(MountArgs))
6651       Вызывает UE_LOGF(LogPakFile, Log, "Successfully mounted deferred pak file '%ls'", *Entry.Filename)
6652       Операция — NumMounted++
6654       Объявляет — int32 PakchunkIndex = GetPakchunkIndexFromPakFile(Entry.Filename);
6655       Если (PakchunkIndex != INDEX_NONE)
6657         Вызывает ChunksToNotify.Add(PakchunkIndex)
6660     Иначе
6662       Вызывает UE_LOGF(LogPakFile, Warning, "Failed to mount deferred pak file '%ls'", *Entry.Filename)
6668 Если (NumMounted > 0)
6670   Объявляет — IPlatformChunkInstall * ChunkInstall = FPlatformMisc::GetPlatformChunkInstall();
6671   Если (ChunkInstall)
6673     Перебор — for (int32 PakchunkIndex : ChunksToNotify)
6675       Вызывает ChunkInstall->ExternalNotifyChunkAvailable(PakchunkIndex)
6679   Вызывает PendingEncryptedPakFiles.RemoveAll([InGuid](const FPakListDeferredEntry& Entry) { return Entry.EncryptionKeyGuid == InGuid; })
6682   Вызывает LLM_SCOPE_BYNAME(TEXT("FileSystem/PakFile"))
6683   Вызывает OptimizeMemoryUsageForMountedPaks()
6686   Вызывает UE_LOGF(LogPakFile, Log, "Registered encryption key '%ls': %d pak files mounted, %d remain pending", *InGuid.ToString(), NumMounted, PendingEncryptedPakFiles.Num())
```

<a id="sym-1509826"></a>

## FPakPlatformFile::RegisterEncryptionKey::__anon358910c82102

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 6679 · function

```
FPakPlatformFile::RegisterEncryptionKey::__anon358910c82102(const FPakListDeferredEntry& Entry)
```

Лямбда AST · строки 6679–6679

```
6679 Захват лямбды — [InGuid]
6679 Возвращает Entry.EncryptionKeyGuid == InGuid
```

<a id="sym-1509827"></a>

## FPakPlatformFile::OpenRead

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 6690 · function

```
IFileHandle * FPakPlatformFile::OpenRead(const TCHAR * Filename,bool bAllowWrite)
```

AST · строки 6690–6730

```
6692 Объявляет — IFileHandle* Result = NULL;
6694 Ветка препроцессора — #if !UE_BUILD_SHIPPING
6695   Если (bLookLooseFirst && IsNonPakFilenameAllowed(Filename))
6697     Записывает в Result значение LowerLevel->OpenRead(Filename, bAllowWrite)
6698     Если (Result != nullptr)
6700       Возвращает Result
6706 Объявляет — TRefCountPtr<FPakFile> PakFile;
6707 Объявляет — FPakEntry FileEntry;
6708 Если (FindFileInPakFiles(Filename, &PakFile, &FileEntry))
6710   Ветка препроцессора — #if PAK_TRACKER
6711     Вызывает TrackPak(Filename, &FileEntry)
6714   Записывает в Result значение CreatePakFileHandle(Filename, PakFile, &FileEntry)
6716   Если (Result)
6718     Вызывает FCoreDelegates::GetOnFileOpenedForReadFromPakFile().Broadcast(*PakFile->GetFilename(), Filename)
6721 Иначе
6723   Если (IsNonPakFilenameAllowed(Filename))
6726     Записывает в Result значение LowerLevel->OpenRead(Filename, bAllowWrite)
6729 Возвращает Result
```

<a id="sym-1509828"></a>

## FPakPlatformFile::OpenWrite

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 6732 · function

```
IFileHandle * FPakPlatformFile::OpenWrite(const TCHAR * Filename,bool bAppend,bool bAllowRead)
```

AST · строки 6732–6741

```
6735 Если (FindFileInPakFiles(Filename))
6737   Возвращает nullptr
6740 Возвращает LowerLevel->OpenWrite(Filename, bAppend, bAllowRead)
```

<a id="sym-1509829"></a>

## FPakPlatformFile::GetMountStartupPaksWildCard

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 6743 · function

```
const TCHAR * FPakPlatformFile::GetMountStartupPaksWildCard()
```

AST · строки 6743–6746

```
6745 Возвращает *GMountStartupPaksWildCard
```

<a id="sym-1509830"></a>

## FPakPlatformFile::SetMountStartupPaksWildCard

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 6748 · function

```
void FPakPlatformFile::SetMountStartupPaksWildCard(const FString & WildCard)
```

Выполняет присваивание GMountStartupPaksWildCard из WildCard. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 6748–6751

```
6750 Записывает в GMountStartupPaksWildCard значение WildCard
```

<a id="sym-1509831"></a>

## FPakPlatformFile::GetPakChunkLocation

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 6754 · function

```
EChunkLocation::Type FPakPlatformFile::GetPakChunkLocation(int32 InPakchunkIndex) const
```

AST · строки 6754–6775

```
6756 Объявляет — UE::TScopeLock ScopedLock(PakListCritical);
6758 Перебор — for (const FPakListEntry& PakEntry : PakFiles)
6760   Если (PakEntry.PakFile->PakchunkIndex == InPakchunkIndex)
6762     Возвращает EChunkLocation::LocalFast
6766 Перебор — for (const FPakListDeferredEntry& PendingPak : PendingEncryptedPakFiles)
6768   Если (PendingPak.PakchunkIndex == InPakchunkIndex)
6770     Возвращает EChunkLocation::NotAvailable
6774 Возвращает EChunkLocation::DoesNotExist
```

<a id="sym-1509832"></a>

## FPakPlatformFile::AnyChunksAvailable

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 6777 · function

```
bool FPakPlatformFile::AnyChunksAvailable() const
```

AST · строки 6777–6798

```
6779 Объявляет — UE::TScopeLock ScopedLock(PakListCritical);
6781 Перебор — for (const FPakListEntry& PakEntry : PakFiles)
6783   Если (PakEntry.PakFile->PakchunkIndex != INDEX_NONE)
6785     Возвращает true
6789 Перебор — for (const FPakListDeferredEntry& PendingPak : PendingEncryptedPakFiles)
6791   Если (PendingPak.PakchunkIndex != INDEX_NONE)
6793     Возвращает true
6797 Возвращает false
```

<a id="sym-1509833"></a>

## FPakPlatformFile::BufferedCopyFile

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 6800 · function

```
bool FPakPlatformFile::BufferedCopyFile(IFileHandle & Dest,IFileHandle & Source,const int64 FileSize,uint8 * Buffer,const int64 BufferSize) const
```

AST · строки 6800–6818

```
6802 Объявляет — int64 RemainingSizeToCopy = FileSize;
6804 Цикл с условием — while (RemainingSizeToCopy > 0)
6806   Объявляет — const int64 SizeToCopy = FMath::Min(BufferSize, RemainingSizeToCopy);
6807   Если (Source.Read(Buffer, SizeToCopy) == false)
6809     Возвращает false
6811   Если (Dest.Write(Buffer, SizeToCopy) == false)
6813     Возвращает false
6815   Обновляет RemainingSizeToCopy операцией -= с SizeToCopy
6817 Возвращает true
```

<a id="sym-1509834"></a>

## FPakPlatformFile::CopyFile

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 6820 · function

```
bool FPakPlatformFile::CopyFile(const TCHAR * To,const TCHAR * From,EPlatformFileRead ReadFlags,EPlatformFileWrite WriteFlags)
```

AST · строки 6820–6853

```
6822 Ветка препроцессора — #if !UE_BUILD_SHIPPING
6823   Если (bLookLooseFirst && LowerLevel->FileExists(From))
6825     Возвращает LowerLevel->CopyFile(To, From, ReadFlags, WriteFlags)
6830 Объявляет — bool Result = false;
6831 Объявляет — FPakEntry FileEntry;
6832 Объявляет — TRefCountPtr<FPakFile> PakFile;
6833 Если (FindFileInPakFiles(From, &PakFile, &FileEntry))
6837   Объявляет — TUniquePtr<IFileHandle> DestHandle(LowerLevel->OpenWrite(To, false, (WriteFlags & EPlatformFileWrite::AllowRead) != EPlatformFileWrite::None));
6838   Объявляет — TUniquePtr<IFileHandle> SourceHandle(CreatePakFileHandle(From, PakFile, &FileEntry));
6840   Если (DestHandle && SourceHandle)
6842     Объявляет — const int64 BufferSize = 64 * 1024;
6843     Объявляет — uint8* Buffer = (uint8*)FMemory::Malloc(BufferSize);
6844     Записывает в Result значение BufferedCopyFile(*DestHandle, *SourceHandle, SourceHandle->Size(), Buffer, BufferSize)
6845     Вызывает FMemory::Free(Buffer)
6848 Иначе
6850   Записывает в Result значение LowerLevel->CopyFile(To, From, ReadFlags, WriteFlags)
6852 Возвращает Result
```

<a id="sym-1509835"></a>

## FPakPlatformFile::MakeUniquePakFilesForTheseFiles

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 6855 · function

```
void FPakPlatformFile::MakeUniquePakFilesForTheseFiles(const TArray<TArray<FString>> & InFiles)
```

AST · строки 6855–6906

```
6857 Цикл — for (int k = 0; k < InFiles.Num(); k++)
6859   Объявляет — TRefCountPtr<FPakFile> NewPakFile;
6860   Цикл — for (int i = 0; i < InFiles[k].Num(); i++)
6862     Объявляет — FPakEntry FileEntry;
6863     Объявляет — TRefCountPtr<FPakFile> ExistingRealPakFile;
6864     Объявляет — bool bFoundEntry = FindFileInPakFiles(*InFiles[k][i], &ExistingRealPakFile, &FileEntry);
6865     Если (bFoundEntry && ExistingRealPakFile && ExistingRealPakFile->GetFilenameName() != NAME_None)
6867       Если (NewPakFile == nullptr)
6870         Объявляет — const bool bLoadIndex = false;
6871         Если (Mount(*ExistingRealPakFile->GetFilename(), 500, *ExistingRealPakFile->MountPoint, bLoadIndex))
6874           Цикл — for (int j = 0; j < PakFiles.Num(); j++)
6876             Объявляет — FPakFile& PotentialNewPakFile = *PakFiles[j].PakFile;
6877             Если (PotentialNewPakFile.PakFilename == ExistingRealPakFile->PakFilename && // It has the right name PotentialNewPakFile.CachedTotalSize == ExistingRealPakFile->CachedTotalSize && // And it has the right size PotentialNewPakFile.GetNumFiles() == 0)
6881               Записывает в NewPakFile значение &PotentialNewPakFile
6882               Выходит из ближайшего цикла или switch — break;
6886           Если (NewPakFile != nullptr)
6888             Вызывает NewPakFile->SetCacheType(FPakFile::ECacheType::Individual)
6893       Если (NewPakFile != nullptr)
6895         Ветка препроцессора — #if ENABLE_PAKFILE_USE_DIRECTORY_TREE
6896           Записывает в NewPakFile->bUseDirectoryTree значение GPak_UseDirectoryTreeForPakSearch
6899         Вызывает NewPakFile->AddSpecialFile(FileEntry, *InFiles[k][i])
```

<a id="sym-1509836"></a>

## AsyncFileTest

Source/Runtime/PakFile/Private/IPlatformFilePak.cpp, строка 6909 · function

```
void AsyncFileTest(const TArray<FString> & Args)
```

AST с фрагментами · строки 6909–6976

```
6911 Объявляет — FString TestFile;
6912 Если (Args.Num() == 0)
6914   Вызывает UE_LOGF(LogPakFile, Error, "pak.AsyncFileTest requires a filename argument: \"pak.AsyncFileTest <filename> <size> <offset>\"")
6915   Завершает вызов без значения
6918 Записывает в TestFile значение Args[0]
6919 Объявляет — int64 Size = 1;
6920 Если (Args.Num() > 1)
6922   Записывает в Size значение -1
6923   Вызывает LexFromString(Size, *Args[1])
6924   Если (Size <= 0)
6926     Вызывает UE_LOGF(LogPakFile, Error, "pak.AsyncFileTest size must be > 0: \"pak.AsyncFileTest <filename> <size> <offset>\"")
6927     Завершает вызов без значения
6931 Объявляет — int64 Offset = 0;
6932 Если (Args.Num() > 2)
6934   Записывает в Offset значение -1
6935   Вызывает LexFromString(Offset, *Args[2])
6936   Если (Size < 0)
6938     Вызывает UE_LOGF(LogPakFile, Error, "pak.AsyncFileTest offset must be >= 0: \"pak.AsyncFileTest <filename> <size> <offset>\"")
6939     Завершает вызов без значения
6943 Объявляет — IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
6944 Объявляет — TUniquePtr<IAsyncReadFileHandle> FileHandle(PlatformFile.OpenAsyncRead(*TestFile));
6945 Вызывает check(FileHandle)
6947 Объявляет — TUniquePtr<IAsyncReadRequest> SizeRequest(FileHandle->SizeRequest());
6948 Если (!SizeRequest)
6950   Вызывает UE_LOGF(LogPakFile, Error, "pak.AsyncFileTest: SizeRequest failed for %ls.", *TestFile)
6951   Завершает вызов без значения
6953 Вызывает SizeRequest->WaitCompletion()
6954 Объявляет — int64 TotalSize = SizeRequest->GetSizeResults();
6955 Вызывает SizeRequest.Reset()
6956 Если (Offset + Size > TotalSize)
6958   Вызывает UE_LOG(LogPakFile, Error, TEXT("pak.AsyncFileTest: Requested size offset is out of range for %s. Size=%" INT64_FMT", Offset=%" INT64_FMT ", End=%" INT64_FMT ", Available Size = %" INT64_FMT "."), *TestFile, Size, Offset, Size + Offset, TotalSize)
6960   Завершает вызов без значения
6963 Объявляет — TUniquePtr<IAsyncReadRequest> ReadRequest(FileHandle->ReadRequest(Offset, Size));
6964 Если (!ReadRequest)
6966   Вызывает UE_LOG(LogPakFile, Error, TEXT("pak.AsyncFileTest: ReadRequest failed for %s size %" INT64_FMT " offset %" INT64_FMT "."), *TestFile, Size, Offset)
6967   Завершает вызов без значения
6970 Вызывает ReadRequest.Reset()
6971 Вызывает FPlatformProcess::Sleep(3.0f)
6973 Вызывает FileHandle.Reset()
6975 Вызывает UE_LOG(LogPakFile, Display, TEXT("pak.AsyncFileTest: ReadRequest succeeded with no errors for %s size %" INT64_FMT " offset %" INT64_FMT "."), *TestFile, Size, Offset)
```

<a id="sym-1509837"></a>

## FMappedFileProxy::FMappedFileProxy

Source/Runtime/PakFile/Private/IoDispatcherFileBackend.cpp, строка 60 · function

```
FMappedFileProxy::FMappedFileProxy(IMappedFileHandle * InSharedMappedFileHandle,uint64 InSize,uint64 InPartitionSize)
```

AST · строки 60–65

```
61 Инициализирует — : IMappedFileHandle(InSize) , PartitionSize(InPartitionSize) , SharedMappedFileHandle(InSharedMappedFileHandle)
64 Пустое тело функции.
```

<a id="sym-1509838"></a>

## FMappedFileProxy::~FMappedFileProxy

Source/Runtime/PakFile/Private/IoDispatcherFileBackend.cpp, строка 67 · function

```
FMappedFileProxy::~FMappedFileProxy()
```

AST · строки 67–67

```
67 Пустое тело функции.
```

<a id="sym-1509839"></a>

## FMappedFileProxy::MapRegion

Source/Runtime/PakFile/Private/IoDispatcherFileBackend.cpp, строка 69 · function

```
IMappedFileRegion * FMappedFileProxy::MapRegion(int64 Offset=0,int64 BytesToMap=MAX_int64,FFileMappingFlags Flags=EMappedFileFlags::ENone)
```

AST · строки 69–77

```
72 Если (PartitionSize)
74   Обновляет Offset операцией %= с PartitionSize
76 Возвращает SharedMappedFileHandle != nullptr ? SharedMappedFileHandle->MapRegion(Offset, BytesToMap, Flags) : nullptr
```

<a id="sym-1509840"></a>

## FFileIoStoreBufferAllocator::Initialize

Source/Runtime/PakFile/Private/IoDispatcherFileBackend.cpp, строка 83 · function

```
void FFileIoStoreBufferAllocator::Initialize(uint64 InMemorySize,uint64 InBufferSize,uint32 InBufferAlignment)
```

AST · строки 83–97

```
85 Объявляет — uint64 BufferCount = InMemorySize / InBufferSize;
86 Объявляет — uint64 MemorySize = BufferCount * InBufferSize;
87 Записывает в BufferMemory значение reinterpret_cast<uint8*>(FMemory::Malloc(MemorySize, InBufferAlignment))
88 Записывает в BufferSize значение InBufferSize
89 Цикл — for (uint64 BufferIndex = 0; BufferIndex < BufferCount; ++BufferIndex)
91   Объявляет — FFileIoStoreBuffer* Buffer = new FFileIoStoreBuffer();
92   Записывает в Buffer->Memory значение BufferMemory + BufferIndex * BufferSize
93   Записывает в Buffer->Next значение FirstFreeBuffer
94   Записывает в FirstFreeBuffer значение Buffer
95   Вызывает Stats.OnBufferReleased()
```

<a id="sym-1509841"></a>

## FFileIoStoreBufferAllocator::AllocBuffer

Source/Runtime/PakFile/Private/IoDispatcherFileBackend.cpp, строка 99 · function

```
FFileIoStoreBuffer * FFileIoStoreBufferAllocator::AllocBuffer()
```

AST · строки 99–113

```
101 Объявляет — FFileIoStoreBuffer* Buffer;
103 Объявляет — FScopeLock Lock(&BuffersCritical);
104 Записывает в Buffer значение FirstFreeBuffer
105 Если (!Buffer)
107   Возвращает nullptr
109 Записывает в FirstFreeBuffer значение Buffer->Next
111 Вызывает Stats.OnBufferAllocated()
112 Возвращает Buffer
```

<a id="sym-1509842"></a>

## FFileIoStoreBufferAllocator::FreeBuffer

Source/Runtime/PakFile/Private/IoDispatcherFileBackend.cpp, строка 115 · function

```
void FFileIoStoreBufferAllocator::FreeBuffer(FFileIoStoreBuffer * Buffer)
```

AST · строки 115–124

```
117 Вызывает check(Buffer)
119 Объявляет — FScopeLock Lock(&BuffersCritical);
120 Записывает в Buffer->Next значение FirstFreeBuffer
121 Записывает в FirstFreeBuffer значение Buffer
123 Вызывает Stats.OnBufferReleased()
```

<a id="sym-1509843"></a>

## FFileIoStoreBlockCache::FFileIoStoreBlockCache

Source/Runtime/PakFile/Private/IoDispatcherFileBackend.cpp, строка 126 · function

```
FFileIoStoreBlockCache::FFileIoStoreBlockCache(FFileIoStoreStats & InStats)
```

AST · строки 126–131

```
127 Инициализирует — : Stats(InStats)
129 Записывает в CacheLruHead.LruNext значение &CacheLruTail
130 Записывает в CacheLruTail.LruPrev значение &CacheLruHead
```

<a id="sym-1509844"></a>

## FFileIoStoreBlockCache::~FFileIoStoreBlockCache

Source/Runtime/PakFile/Private/IoDispatcherFileBackend.cpp, строка 133 · function

```
FFileIoStoreBlockCache::~FFileIoStoreBlockCache()
```

AST · строки 133–143

```
135 Объявляет — FCachedBlock* CachedBlock = CacheLruHead.LruNext;
136 Цикл с условием — while (CachedBlock != &CacheLruTail)
138   Объявляет — FCachedBlock* Next = CachedBlock->LruNext;
139   Операция — delete CachedBlock
140   Записывает в CachedBlock значение Next
142 Вызывает FMemory::Free(CacheMemory)
```

<a id="sym-1509845"></a>

## FFileIoStoreBlockCache::Initialize

Source/Runtime/PakFile/Private/IoDispatcherFileBackend.cpp, строка 145 · function

```
void FFileIoStoreBlockCache::Initialize(uint64 InCacheMemorySize,uint64 InReadBufferSize)
```

AST · строки 145–166

```
147 Записывает в ReadBufferSize значение InReadBufferSize
148 Объявляет — uint64 CacheBlockCount = InCacheMemorySize / InReadBufferSize;
149 Если (CacheBlockCount)
151   Записывает в InCacheMemorySize значение CacheBlockCount * InReadBufferSize
152   Записывает в CacheMemory значение reinterpret_cast<uint8*>(FMemory::Malloc(InCacheMemorySize))
153   Объявляет — FCachedBlock* Prev = &CacheLruHead;
154   Цикл — for (uint64 CacheBlockIndex = 0; CacheBlockIndex < CacheBlockCount; ++CacheBlockIndex)
156     Объявляет — FCachedBlock* CachedBlock = new FCachedBlock();
157     Записывает в CachedBlock->Key значение uint64(-1)
158     Записывает в CachedBlock->Buffer значение CacheMemory + CacheBlockIndex * InReadBufferSize
159     Записывает в Prev->LruNext значение CachedBlock
160     Записывает в CachedBlock->LruPrev значение Prev
161     Записывает в Prev значение CachedBlock
163   Записывает в Prev->LruNext значение &CacheLruTail
164   Записывает в CacheLruTail.LruPrev значение Prev
```

<a id="sym-1509846"></a>

## FFileIoStoreBlockCache::Read

Source/Runtime/PakFile/Private/IoDispatcherFileBackend.cpp, строка 168 · function

```
bool FFileIoStoreBlockCache::Read(FFileIoStoreReadRequest * Block)
```

AST · строки 168–196

```
170 Если (!CacheMemory)
172   Возвращает false
174 Вызывает check(Block->Buffer)
175 Объявляет — FCachedBlock* CachedBlock = CachedBlocks.FindRef(Block->Key.Hash);
176 Если (!CachedBlock)
178   Вызывает Stats.OnBlockCacheMiss(ReadBufferSize)
179   Возвращает false
182 Записывает в CachedBlock->LruPrev->LruNext значение CachedBlock->LruNext
183 Записывает в CachedBlock->LruNext->LruPrev значение CachedBlock->LruPrev
185 Записывает в CachedBlock->LruPrev значение &CacheLruHead
186 Записывает в CachedBlock->LruNext значение CacheLruHead.LruNext
188 Записывает в CachedBlock->LruPrev->LruNext значение CachedBlock
189 Записывает в CachedBlock->LruNext->LruPrev значение CachedBlock
191 Вызывает check(CachedBlock->Buffer)
192 Вызывает Stats.OnBlockCacheHit(ReadBufferSize)
193 Вызывает FMemory::Memcpy(Block->Buffer->Memory, CachedBlock->Buffer, ReadBufferSize)
195 Возвращает true
```

<a id="sym-1509847"></a>

## FFileIoStoreBlockCache::Store

Source/Runtime/PakFile/Private/IoDispatcherFileBackend.cpp, строка 198 · function

```
void FFileIoStoreBlockCache::Store(const FFileIoStoreReadRequest * Block)
```

AST · строки 198–229

```
200 Объявляет — bool bIsCacheableBlock = CacheMemory != nullptr && Block->BytesUsed < Block->Size;
201 Если (!bIsCacheableBlock)
203   Завершает вызов без значения
205 Вызывает check(Block->Buffer)
206 Вызывает check(Block->Buffer->Memory)
207 Объявляет — FCachedBlock* BlockToReplace = CacheLruTail.LruPrev;
208 Если (BlockToReplace == &CacheLruHead)
210   Завершает вызов без значения
212 Вызывает check(BlockToReplace)
213 Вызывает CachedBlocks.Remove(BlockToReplace->Key)
214 Записывает в BlockToReplace->Key значение Block->Key.Hash
216 Записывает в BlockToReplace->LruPrev->LruNext значение BlockToReplace->LruNext
217 Записывает в BlockToReplace->LruNext->LruPrev значение BlockToReplace->LruPrev
219 Записывает в BlockToReplace->LruPrev значение &CacheLruHead
220 Записывает в BlockToReplace->LruNext значение CacheLruHead.LruNext
222 Записывает в BlockToReplace->LruPrev->LruNext значение BlockToReplace
223 Записывает в BlockToReplace->LruNext->LruPrev значение BlockToReplace
225 Вызывает check(BlockToReplace->Buffer)
226 Вызывает FMemory::Memcpy(BlockToReplace->Buffer, Block->Buffer->Memory, ReadBufferSize)
227 Вызывает Stats.OnBlockCacheStore(ReadBufferSize)
228 Вызывает CachedBlocks.Add(BlockToReplace->Key, BlockToReplace)
```

<a id="sym-1509848"></a>

## FFileIoStoreOffsetSortedRequestQueue::RequestSortPredicate

Source/Runtime/PakFile/Private/IoDispatcherFileBackend.cpp, строка 238 · function

```
bool FFileIoStoreOffsetSortedRequestQueue::RequestSortPredicate(const FFileIoStoreReadRequestSortKey & A,const FFileIoStoreReadRequestSortKey & B)
```

AST · строки 238–245

```
240 Если (A.Handle == B.Handle)
242   Возвращает A.Offset < B.Offset
244 Возвращает A.Handle < B.Handle
```

<a id="sym-1509849"></a>

## FFileIoStoreOffsetSortedRequestQueue::FFileIoStoreOffsetSortedRequestQueue

Source/Runtime/PakFile/Private/IoDispatcherFileBackend.cpp, строка 247 · function

```
FFileIoStoreOffsetSortedRequestQueue::FFileIoStoreOffsetSortedRequestQueue(int32 InPriority)
```

AST · строки 247–250

```
248 Инициализирует — : Priority(InPriority)
249 Пустое тело функции.
```

<a id="sym-1509850"></a>

## FFileIoStoreOffsetSortedRequestQueue::StealRequests

Source/Runtime/PakFile/Private/IoDispatcherFileBackend.cpp, строка 252 · function

```
TArray<FFileIoStoreReadRequest * > FFileIoStoreOffsetSortedRequestQueue::StealRequests()
```

AST · строки 252–257

```
254 Вызывает RequestsBySequence.Clear()
255 Записывает в PeekRequestIndex значение INDEX_NONE
256 Возвращает MoveTemp(Requests)
```

<a id="sym-1509851"></a>

## FFileIoStoreOffsetSortedRequestQueue::RemoveMisprioritizedRequests

Source/Runtime/PakFile/Private/IoDispatcherFileBackend.cpp, строка 260 · function

```
TArray<FFileIoStoreReadRequest * > FFileIoStoreOffsetSortedRequestQueue::RemoveMisprioritizedRequests()
```

AST · строки 260–275

```
262 Записывает в PeekRequestIndex значение INDEX_NONE
263 Объявляет — TArray<FFileIoStoreReadRequest*> RequestsToReturn;
264 Цикл — for (int32 i = Requests.Num()-1; i >= 0; --i)
266   Если (Requests[i]->Priority != Priority)
268     Вызывает RequestsToReturn.Add(Requests[i])
269     Вызывает RequestsBySequence.Remove(Requests[i])
270     Вызывает Requests.RemoveAt(i, EAllowShrinking::No)
274 Возвращает RequestsToReturn
```

<a id="sym-1509852"></a>

## FFileIoStoreOffsetSortedRequestQueue::RemoveCancelledRequests

Source/Runtime/PakFile/Private/IoDispatcherFileBackend.cpp, строка 277 · function

```
void FFileIoStoreOffsetSortedRequestQueue::RemoveCancelledRequests(TArray<FFileIoStoreReadRequest * > & OutCancelled)
```

AST · строки 277–290

```
279 Цикл — for (int32 Idx = Requests.Num() - 1; Idx >= 0; --Idx)
281   Объявляет — FFileIoStoreReadRequest* Request = Requests[Idx];
282   Если (Request->bCancelled)
284     Записывает в PeekRequestIndex значение INDEX_NONE
285     Вызывает OutCancelled.Add(Request)
286     Вызывает RequestsBySequence.Remove(Request)
287     Вызывает Requests.RemoveAt(Idx, EAllowShrinking::No)
```

<a id="sym-1509853"></a>

## FFileIoStoreOffsetSortedRequestQueue::GetNextInternal

Source/Runtime/PakFile/Private/IoDispatcherFileBackend.cpp, строка 292 · function

```
FFileIoStoreReadRequest * FFileIoStoreOffsetSortedRequestQueue::GetNextInternal(FFileIoStoreReadRequestSortKey LastSortKey,bool bPop)
```

AST · строки 292–372

```
294 Если (Requests.Num() == 0)
296   Возвращает nullptr
299 Объявляет — int32 RequestIndex = INDEX_NONE;
300 Если (PeekRequestIndex != INDEX_NONE)
302   Записывает в RequestIndex значение PeekRequestIndex
304 Иначе
306   Объявляет — bool bHeadRequestTooOld = false;
307   Если (GIoDispatcherRequestLatencyCircuitBreakerMS > 0)
310     Объявляет — uint64 ThresholdCycles = uint64((GIoDispatcherRequestLatencyCircuitBreakerMS * 1000.0) / FPlatformTime::GetSecondsPerCycle64());
311     Записывает в bHeadRequestTooOld значение (FPlatformTime::Cycles64() - RequestsBySequence.PeekHead()->CreationTime) >= ThresholdCycles
313     Ветка препроцессора — #if UE_FILEIOSTORE_DETAILED_QUEUE_COUNTERS_ENABLED
314       Если (bPop)
316         Вызывает TRACE_COUNTER_INCREMENT(IoDispatcherLatencyCircuitBreaks)
321   Объявляет — const bool bChooseByOffset = LastSortKey.Handle != 0 && !bHeadRequestTooOld && (GIoDispatcherMaintainSortingOnPriorityChange || LastSortKey.Priority == Priority);
325   Если (bChooseByOffset)
328     Записывает в RequestIndex значение Algo::LowerBoundBy(Requests, LastSortKey, RequestSortProjection, RequestSortPredicate)
329     Если (Requests.IsValidIndex(RequestIndex))
331       Если (Requests[RequestIndex]->ContainerFilePartition->FileHandle != LastSortKey.Handle)
334         Записывает в RequestIndex значение INDEX_NONE
336       Иначе
336         Если (GIoDispatcherMaxForwardSeekKB > 0 && (LastSortKey.Offset - Requests[RequestIndex]->Offset) > uint64(GIoDispatcherMaxForwardSeekKB) * 1024)
339           Записывает в RequestIndex значение INDEX_NONE
341           Ветка препроцессора — #if UE_FILEIOSTORE_DETAILED_QUEUE_COUNTERS_ENABLED
342             Если (bPop)
344               Вызывает TRACE_COUNTER_INCREMENT(IoDispatcherSeekDistanceCircuitBreaks)
351   Если (!Requests.IsValidIndex(RequestIndex))
353     Записывает в RequestIndex значение Requests.Find(RequestsBySequence.PeekHead())
354     Вызывает check(Requests[RequestIndex] == RequestsBySequence.PeekHead())
358 Вызывает check(Requests.IsValidIndex(RequestIndex))
360 Объявляет — FFileIoStoreReadRequest* Request = Requests[RequestIndex];
361 Если (bPop)
363   Вызывает Requests.RemoveAt(RequestIndex)
364   Вызывает RequestsBySequence.Remove(Request)
365   Записывает в PeekRequestIndex значение INDEX_NONE
367 Иначе
369   Записывает в PeekRequestIndex значение RequestIndex
371 Возвращает Request
```

<a id="sym-1509854"></a>

## FFileIoStoreOffsetSortedRequestQueue::Pop

Source/Runtime/PakFile/Private/IoDispatcherFileBackend.cpp, строка 374 · function

```
FFileIoStoreReadRequest * FFileIoStoreOffsetSortedRequestQueue::Pop(FFileIoStoreReadRequestSortKey LastSortKey)
```

Возвращает результат GetNextInternal с аргументами LastSortKey, true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 374–377

```
376 Возвращает GetNextInternal(LastSortKey, true)
```

<a id="sym-1509855"></a>

## FFileIoStoreOffsetSortedRequestQueue::Push

Source/Runtime/PakFile/Private/IoDispatcherFileBackend.cpp, строка 379 · function

```
void FFileIoStoreOffsetSortedRequestQueue::Push(FFileIoStoreReadRequest * Request)
```

AST · строки 379–389

```
382 Объявляет — int32 InsertIndex = Algo::UpperBoundBy(Requests, RequestSortProjection(Request), RequestSortProjection, RequestSortPredicate);
383 Вызывает Requests.Insert(Request, InsertIndex)
386 Вызывает RequestsBySequence.Add(Request)
388 Записывает в PeekRequestIndex значение INDEX_NONE
```

<a id="sym-1509856"></a>

## HandleContainerUnmounted

Source/Runtime/PakFile/Private/IoDispatcherFileBackend.cpp, строка 391 · function

```
int32 HandleContainerUnmounted(const TArrayView<FFileIoStoreReadRequest * > Requests,const FFileIoStoreContainerFile & ContainerFile)
```

AST · строки 391–411

```
393 Объявляет — static FFileIoStoreContainerFilePartition UnmountedPartition;
395 Объявляет — int32 FailedRequestsCount = 0;
397 Перебор — for (const FFileIoStoreContainerFilePartition& Partition : ContainerFile.Partitions)
399   Перебор — for (FFileIoStoreReadRequest* Request : Requests)
401     Если (Request->ContainerFilePartition == &Partition)
403       Записывает в Request->bFailed значение true
404       Записывает в Request->ContainerFilePartition значение &UnmountedPartition
405       Операция — ++FailedRequestsCount
410 Возвращает FailedRequestsCount
```

<a id="sym-1509857"></a>

## FFileIoStoreOffsetSortedRequestQueue::HandleContainerUnmounted

Source/Runtime/PakFile/Private/IoDispatcherFileBackend.cpp, строка 413 · function

```
int32 FFileIoStoreOffsetSortedRequestQueue::HandleContainerUnmounted(const FFileIoStoreContainerFile & ContainerFile)
```

AST · строки 413–416

```
415 Возвращает ::HandleContainerUnmounted(Requests, ContainerFile)
```

<a id="sym-1509858"></a>

## FFileIoStoreRequestQueue::UpdateSortRequestsByOffset

Source/Runtime/PakFile/Private/IoDispatcherFileBackend.cpp, строка 418 · function

```
void FFileIoStoreRequestQueue::UpdateSortRequestsByOffset()
```

AST · строки 418–452

```
421 Если (bSortRequestsByOffset == bool(GIoDispatcherSortRequestsByOffset))
423   Завершает вызов без значения
426 Записывает в bSortRequestsByOffset значение bool(GIoDispatcherSortRequestsByOffset)
427 Если (bSortRequestsByOffset)
430   Перебор — for (FFileIoStoreReadRequest* Request : Heap)
432     Вызывает Push(*Request)
434   Вызывает Heap.Empty()
436 Иначе
439   Объявляет — TArray< FFileIoStoreReadRequest*> AllRequests;
440   Перебор — for (FFileIoStoreOffsetSortedRequestQueue& SubQueue : SortedPriorityQueues)
442     Вызывает AllRequests.Append(SubQueue.StealRequests())
444   Вызывает Algo::SortBy(AllRequests, [](FFileIoStoreReadRequest* Request) { return Request->Sequence; })
445   Перебор — for (FFileIoStoreReadRequest* Request : AllRequests)
447     Вызывает Push(*Request)
449   Вызывает check(Algo::AllOf(SortedPriorityQueues, [](const FFileIoStoreOffsetSortedRequestQueue& Q) { return Q.IsEmpty(); }))
450   Вызывает SortedPriorityQueues.Empty()
```

<a id="sym-1509859"></a>

## FFileIoStoreRequestQueue::UpdateSortRequestsByOffset::__anon944247250102

Source/Runtime/PakFile/Private/IoDispatcherFileBackend.cpp, строка 444 · function

```
FFileIoStoreRequestQueue::UpdateSortRequestsByOffset::__anon944247250102(FFileIoStoreReadRequest* Request)
```

Лямбда AST · строки 444–444

```
444 Захват лямбды — []
444 Возвращает Request->Sequence
```

<a id="sym-1509860"></a>

## FFileIoStoreRequestQueue::UpdateSortRequestsByOffset::__anon944247250202

Source/Runtime/PakFile/Private/IoDispatcherFileBackend.cpp, строка 449 · function

```
FFileIoStoreRequestQueue::UpdateSortRequestsByOffset::__anon944247250202(const FFileIoStoreOffsetSortedRequestQueue& Q)
```

Лямбда AST · строки 449–449

```
449 Захват лямбды — []
449 Возвращает Q.IsEmpty()
```

<a id="sym-1509861"></a>

## FFileIoStoreRequestQueue::Pop

Source/Runtime/PakFile/Private/IoDispatcherFileBackend.cpp, строка 454 · function

```
FFileIoStoreReadRequest * FFileIoStoreRequestQueue::Pop()
```

AST · строки 454–494

```
456 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(RequestQueuePop)
457 Объявляет — FScopeLock _(&CriticalSection);
458 Вызывает UpdateSortRequestsByOffset()
459 Объявляет — FFileIoStoreReadRequest* Result = nullptr;
460 Если (bSortRequestsByOffset)
462   Если (SortedPriorityQueues.Num() == 0)
464     Возвращает nullptr
467   Объявляет — FFileIoStoreOffsetSortedRequestQueue& SubQueue = SortedPriorityQueues.Last();
468   Вызывает check(!SubQueue.IsEmpty())
469   Записывает в Result значение SubQueue.Pop(LastSortKey)
470   Вызывает check(Result)
471   Записывает в LastSortKey значение Result
472   Если (SubQueue.IsEmpty())
474     Вызывает SortedPriorityQueues.Pop()
476     Ветка препроцессора — #if UE_FILEIOSTORE_DETAILED_QUEUE_COUNTERS_ENABLED
477       Вызывает TRACE_COUNTER_DECREMENT(IoDispatcherNumPriorityQueues)
481 Иначе
483   Если (Heap.Num() == 0)
485     Возвращает nullptr
487   Вызывает Heap.HeapPop(Result, QueueSortFunc, EAllowShrinking::No)
490 Вызывает check(Result->QueueStatus == FFileIoStoreReadRequest::QueueStatus_InQueue)
491 Записывает в Result->QueueStatus значение FFileIoStoreReadRequest::QueueStatus_Started
492 Вызывает Result->ContainerFilePartition->StartedReadRequestsCount.fetch_add(1, std::memory_order_release)
493 Возвращает Result
```

<a id="sym-1509862"></a>

## FFileIoStoreRequestQueue::PopCancelled

Source/Runtime/PakFile/Private/IoDispatcherFileBackend.cpp, строка 496 · function

```
void FFileIoStoreRequestQueue::PopCancelled(TArray<FFileIoStoreReadRequest * > & OutCancelled)
```

AST · строки 496–536

```
498 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(RequestQueuePopCancelled)
499 Объявляет — FScopeLock _(&CriticalSection);
500 Вызывает UpdateSortRequestsByOffset()
502 Если (bSortRequestsByOffset)
504   Перебор — for (FFileIoStoreOffsetSortedRequestQueue& PrioQueue : SortedPriorityQueues)
506     Вызывает PrioQueue.RemoveCancelledRequests(OutCancelled)
510   Вызывает SortedPriorityQueues.RemoveAll([](FFileIoStoreOffsetSortedRequestQueue& SubQueue) { return SubQueue.IsEmpty(); })
512 Иначе
514   Цикл — for (int32 Idx = Heap.Num() - 1; Idx >= 0; --Idx)
516     Объявляет — FFileIoStoreReadRequest* Request = Heap[Idx];
517     Если (Request->bCancelled)
519       Вызывает OutCancelled.Add(Request)
520       Вызывает Heap.RemoveAt(Idx, EAllowShrinking::No)
524   Если (!OutCancelled.IsEmpty())
526     Вызывает Heap.Heapify(QueueSortFunc)
530 Перебор — for (FFileIoStoreReadRequest* Request : OutCancelled)
532   Вызывает check(Request->bCancelled)
533   Записывает в Request->QueueStatus значение FFileIoStoreReadRequest::QueueStatus_Started
534   Вызывает Request->ContainerFilePartition->StartedReadRequestsCount.fetch_add(1, std::memory_order_release)
```

<a id="sym-1509863"></a>

## FFileIoStoreRequestQueue::PopCancelled::__anon944247250302

Source/Runtime/PakFile/Private/IoDispatcherFileBackend.cpp, строка 510 · function

```
FFileIoStoreRequestQueue::PopCancelled::__anon944247250302(FFileIoStoreOffsetSortedRequestQueue& SubQueue)
```

Лямбда AST · строки 510–510

```
510 Захват лямбды — []
510 Возвращает SubQueue.IsEmpty()
```

<a id="sym-1509864"></a>

## FFileIoStoreRequestQueue::PushToPriorityQueues

Source/Runtime/PakFile/Private/IoDispatcherFileBackend.cpp, строка 538 · function

```
void FFileIoStoreRequestQueue::PushToPriorityQueues(FFileIoStoreReadRequest * Request)
```

AST · строки 538–552

```
540 Объявляет — int32 QueueIndex = Algo::LowerBoundBy(SortedPriorityQueues, Request->Priority, QueuePriorityProjection, TLess<int32>());
541 Если (!SortedPriorityQueues.IsValidIndex(QueueIndex) || SortedPriorityQueues[QueueIndex].GetPriority() != Request->Priority)
543   Вызывает SortedPriorityQueues.Insert(FFileIoStoreOffsetSortedRequestQueue(Request->Priority), QueueIndex)
544   Ветка препроцессора — #if UE_FILEIOSTORE_DETAILED_QUEUE_COUNTERS_ENABLED
545     Вызывает TRACE_COUNTER_INCREMENT(IoDispatcherNumPriorityQueues)
548 Вызывает check(Algo::IsSortedBy(SortedPriorityQueues, QueuePriorityProjection, TLess<int32>()))
549 Объявляет — FFileIoStoreOffsetSortedRequestQueue& Queue = SortedPriorityQueues[QueueIndex];
550 Вызывает check(Queue.GetPriority() == Request->Priority)
551 Вызывает Queue.Push(Request)
```

<a id="sym-1509865"></a>

## FFileIoStoreRequestQueue::Push

Source/Runtime/PakFile/Private/IoDispatcherFileBackend.cpp, строка 554 · function

```
void FFileIoStoreRequestQueue::Push(FFileIoStoreReadRequest & Request)
```

AST · строки 554–571

```
556 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(RequestQueuePush)
557 Объявляет — FScopeLock _(&CriticalSection);
558 Вызывает UpdateSortRequestsByOffset()
560 Вызывает check(Request.QueueStatus == FFileIoStoreReadRequest::QueueStatus_NotInQueue)
561 Записывает в Request.QueueStatus значение FFileIoStoreReadRequest::QueueStatus_InQueue
563 Если (bSortRequestsByOffset)
565   Вызывает PushToPriorityQueues(&Request)
567 Иначе
569   Вызывает Heap.HeapPush(&Request, QueueSortFunc)
```

<a id="sym-1509866"></a>

## FFileIoStoreRequestQueue::Push

Source/Runtime/PakFile/Private/IoDispatcherFileBackend.cpp, строка 573 · function

```
void FFileIoStoreRequestQueue::Push(FFileIoStoreReadRequestList & Requests)
```

AST · строки 573–593

```
575 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(RequestQueuePush)
576 Объявляет — FScopeLock _(&CriticalSection);
577 Вызывает UpdateSortRequestsByOffset()
579 Цикл — for (auto It = Requests.Steal(); It; ++It)
581   Вызывает check(It->QueueStatus == FFileIoStoreReadRequest::QueueStatus_NotInQueue)
582   Записывает в It->QueueStatus значение FFileIoStoreReadRequest::QueueStatus_InQueue
584   Если (bSortRequestsByOffset)
586     Вызывает PushToPriorityQueues(*It)
588   Иначе
590     Вызывает Heap.HeapPush(*It, QueueSortFunc)
```

<a id="sym-1509867"></a>

## FFileIoStoreRequestQueue::UpdateOrder

Source/Runtime/PakFile/Private/IoDispatcherFileBackend.cpp, строка 595 · function

```
void FFileIoStoreRequestQueue::UpdateOrder()
```

AST · строки 595–622

```
597 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(RequestQueueUpdateOrder)
598 Объявляет — FScopeLock _(&CriticalSection);
599 Вызывает UpdateSortRequestsByOffset()
600 Если (bSortRequestsByOffset)
602   Объявляет — TArray<FFileIoStoreReadRequest*> Requests;
603   Перебор — for (FFileIoStoreOffsetSortedRequestQueue& SubQueue : SortedPriorityQueues)
605     Объявляет — TArray<FFileIoStoreReadRequest*> RequestsRemoved = SubQueue.RemoveMisprioritizedRequests();
606     Вызывает Requests.Append(RequestsRemoved)
610   Вызывает SortedPriorityQueues.RemoveAll([](FFileIoStoreOffsetSortedRequestQueue& SubQueue) { return SubQueue.IsEmpty(); })
612   Вызывает Algo::SortBy(Requests, [](FFileIoStoreReadRequest* Request) { return Request->Sequence; })
613   Перебор — for (FFileIoStoreReadRequest* Request : Requests)
615     Вызывает PushToPriorityQueues(Request)
618 Иначе
620   Вызывает Heap.Heapify(QueueSortFunc)
```

<a id="sym-1509868"></a>

## FFileIoStoreRequestQueue::UpdateOrder::__anon944247250402

Source/Runtime/PakFile/Private/IoDispatcherFileBackend.cpp, строка 610 · function

```
FFileIoStoreRequestQueue::UpdateOrder::__anon944247250402(FFileIoStoreOffsetSortedRequestQueue& SubQueue)
```

Лямбда AST · строки 610–610

```
610 Захват лямбды — []
610 Возвращает SubQueue.IsEmpty()
```

<a id="sym-1509869"></a>

## FFileIoStoreRequestQueue::UpdateOrder::__anon944247250502

Source/Runtime/PakFile/Private/IoDispatcherFileBackend.cpp, строка 612 · function

```
FFileIoStoreRequestQueue::UpdateOrder::__anon944247250502(FFileIoStoreReadRequest* Request)
```

Лямбда AST · строки 612–612

```
612 Захват лямбды — []
612 Возвращает Request->Sequence
```

<a id="sym-1509870"></a>

## FFileIoStoreRequestQueue::Lock

Source/Runtime/PakFile/Private/IoDispatcherFileBackend.cpp, строка 624 · function

```
void FFileIoStoreRequestQueue::Lock()
```

Передаёт управление CriticalSection.Lock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 624–627

```
626 Вызывает CriticalSection.Lock()
```

<a id="sym-1509871"></a>

## FFileIoStoreRequestQueue::Unlock

Source/Runtime/PakFile/Private/IoDispatcherFileBackend.cpp, строка 629 · function

```
void FFileIoStoreRequestQueue::Unlock()
```

Передаёт управление CriticalSection.Unlock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 629–632

```
631 Вызывает CriticalSection.Unlock()
```

<a id="sym-1509872"></a>

## FFileIoStoreRequestQueue::HandleContainerUnmounted

Source/Runtime/PakFile/Private/IoDispatcherFileBackend.cpp, строка 634 · function

```
int32 FFileIoStoreRequestQueue::HandleContainerUnmounted(const FFileIoStoreContainerFile & ContainerFile)
```

AST · строки 634–653

```
636 Объявляет — FScopeLock _(&CriticalSection);
638 Объявляет — int32 FailedRequestsCount = 0;
640 Если (bSortRequestsByOffset)
642   Перебор — for (FFileIoStoreOffsetSortedRequestQueue& SubQueue : SortedPriorityQueues)
644     Обновляет FailedRequestsCount операцией += с SubQueue.HandleContainerUnmounted(ContainerFile)
647 Иначе
649   Обновляет FailedRequestsCount операцией += с ::HandleContainerUnmounted(Heap, ContainerFile)
652 Возвращает FailedRequestsCount
```

<a id="sym-1509873"></a>

## FFileIoStoreContainerFilePartition::~FFileIoStoreContainerFilePartition

Source/Runtime/PakFile/Private/IoDispatcherFileBackend.cpp, строка 655 · function

```
FFileIoStoreContainerFilePartition::~FFileIoStoreContainerFilePartition()
```

AST · строки 655–659

```
657 Объявляет — UE::TUniqueLock Lock(MappedFileHandleMutex);
658 Операция — delete MappedFileHandle.load(std::memory_order_relaxed)
```

<a id="sym-1509874"></a>

## FFileIoStoreContainerFilePartition::BorrowMappedFileHandle

Source/Runtime/PakFile/Private/IoDispatcherFileBackend.cpp, строка 661 · function

```
IMappedFileHandle * FFileIoStoreContainerFilePartition::BorrowMappedFileHandle()
```

AST · строки 661–684

```
663 Объявляет — IMappedFileHandle* Handle = MappedFileHandle.load(std::memory_order_acquire);
664 Если (UNLIKELY(Handle == nullptr))
666   Объявляет — UE::TUniqueLock Lock(MappedFileHandleMutex);
667   Записывает в Handle значение MappedFileHandle.load(std::memory_order_relaxed)
668   Если (UNLIKELY(Handle == nullptr))
670     Объявляет — IPlatformFile& Ipf = FPlatformFileManager::Get().GetPlatformFile();
671     Объявляет — FOpenMappedResult Result = Ipf.OpenMappedEx2(*FilePath);
672     Если (!Result.HasError())
674       Записывает в Handle значение Result.StealValue().Release()
675       Вызывает MappedFileHandle.store(Handle, std::memory_order_release)
677     Иначе
679       Вызывает UE_LOGF(LogIoDispatcher, Error, "OpenMappedEx failed on: %ls", *FilePath)
683 Возвращает Handle
```

<a id="sym-1509875"></a>

## FFileIoStoreReader::FFileIoStoreReader

Source/Runtime/PakFile/Private/IoDispatcherFileBackend.cpp, строка 686 · function

```
FFileIoStoreReader::FFileIoStoreReader(IPlatformFileIoStore & InPlatformImpl,FFileIoStoreStats & InStats)
```

AST · строки 686–690

```
687 Инициализирует — : PlatformImpl(InPlatformImpl) , Stats(InStats)
689 Пустое тело функции.
```

<a id="sym-1509876"></a>

## FFileIoStoreReader::~FFileIoStoreReader

Source/Runtime/PakFile/Private/IoDispatcherFileBackend.cpp, строка 692 · function

```
FFileIoStoreReader::~FFileIoStoreReader()
```

Передаёт управление Close без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 692–695

```
694 Вызывает Close()
```

<a id="sym-1509877"></a>

## FFileIoStoreReader::GetTocAllocatedSize

Source/Runtime/PakFile/Private/IoDispatcherFileBackend.cpp, строка 697 · function

```
uint64 FFileIoStoreReader::GetTocAllocatedSize() const
```

AST · строки 697–700

```
699 Возвращает DataContainer.GetAllocatedSize() + TocImperfectHashMapFallback.GetAllocatedSize()
```

<a id="sym-1509878"></a>

## FFileIoStoreReader::Initialize

Source/Runtime/PakFile/Private/IoDispatcherFileBackend.cpp, строка 702 · function

```
FIoStatus FFileIoStoreReader::Initialize(const TCHAR * InTocFilePath,int32 InOrder)
```

AST · строки 702–786

```
704 Вызывает UE_TRACE_METADATA_SCOPE_ASSET_FNAME(FName(InTocFilePath), FName("FileIoStoreReader"), FName(InTocFilePath))
706 Объявляет — FStringView ContainerPathView(InTocFilePath);
707 Если (!ContainerPathView.EndsWith(TEXT(".utoc")))
709   Возвращает FIoStatusBuilder(EIoErrorCode::FileOpenFailed) << TEXT("Expected .utoc extension on container path '") << InTocFilePath << TEXT("'")
711 Объявляет — FStringView BasePathView = ContainerPathView.LeftChop(5);
712 Записывает в ContainerFile.FilePath значение BasePathView
714 Объявляет — IPlatformFile& Ipf = FPlatformFileManager::Get().GetPlatformFile();
716 Вызывает UE_LOGF(LogIoDispatcher, Verbose, "Reading toc: %ls", InTocFilePath)
718 Объявляет — FIoStoreTocResourceView TocResource;
719 Объявляет — FIoStoreTocResourceStorage TocStorage;
720 Объявляет — FIoStatus Status = FIoStoreTocResourceView::Read(InTocFilePath, EIoStoreTocReadOptions::Default, TocResource, TocStorage);
721 Если (!Status.IsOk())
723   Возвращает Status
726 Записывает в ContainerFile.PartitionSize значение TocResource.Header.PartitionSize
727 Вызывает ContainerFile.Partitions.SetNum(TocResource.Header.PartitionCount)
728 Цикл — for (uint32 PartitionIndex = 0; PartitionIndex < TocResource.Header.PartitionCount; ++PartitionIndex)
730   Объявляет — FFileIoStoreContainerFilePartition& Partition = ContainerFile.Partitions[PartitionIndex];
731   Объявляет — TStringBuilder<256> ContainerFilePath;
732   Вызывает ContainerFilePath.Append(BasePathView)
733   Если (PartitionIndex > 0)
735     Вызывает ContainerFilePath.Appendf(TEXT("_s%d"), PartitionIndex)
737   Вызывает ContainerFilePath.Append(TEXT(".ucas"))
738   Записывает в Partition.FilePath значение ContainerFilePath
739   Если (!PlatformImpl.OpenContainer(*ContainerFilePath, Partition.FileHandle, Partition.FileSize))
741     Возвращает FIoStatusBuilder(EIoErrorCode::FileOpenFailed) << TEXT("Failed to open IoStore container file '") << *ContainerFilePath << TEXT("'")
743   Записывает в Partition.ContainerFileIndex значение GlobalPartitionIndex++
746 Если (GIoDispatcherTocsEnablePerfectHashing && !TocResource.ChunkPerfectHashSeeds.IsEmpty())
748   Перебор — for (int32 ChunkIndexWithoutPerfectHash : TocResource.ChunkIndicesWithoutPerfectHash)
750     Вызывает TocImperfectHashMapFallback.Add(TocResource.ChunkIds[ChunkIndexWithoutPerfectHash], TocResource.ChunkOffsetLengths[ChunkIndexWithoutPerfectHash])
753   Записывает в PerfectHashMap.TocChunkHashSeeds значение MoveTemp(TocResource.ChunkPerfectHashSeeds)
754   Записывает в PerfectHashMap.TocOffsetAndLengths значение MoveTemp(TocResource.ChunkOffsetLengths)
755   Записывает в PerfectHashMap.TocChunkIds значение MoveTemp(TocResource.ChunkIds)
756   Записывает в bHasPerfectHashMap значение true
758 Иначе
760   Вызывает UE_LOGF(LogIoDispatcher, Warning, "Falling back to imperfect hashmap for container '%ls'", InTocFilePath)
761   Цикл — for (uint32 ChunkIndex = 0; ChunkIndex < TocResource.Header.TocEntryCount; ++ChunkIndex)
763     Вызывает TocImperfectHashMapFallback.Add(TocResource.ChunkIds[ChunkIndex], TocResource.ChunkOffsetLengths[ChunkIndex])
765   Записывает в bHasPerfectHashMap значение false
768 Записывает в ContainerFile.CompressionMethods значение MoveTemp(TocResource.CompressionMethods)
769 Записывает в ContainerFile.CompressionBlockSize значение TocResource.Header.CompressionBlockSize
770 Записывает в ContainerFile.CompressionBlocks значение MoveTemp(TocResource.CompressionBlocks)
771 Записывает в ContainerFile.ContainerFlags значение TocResource.Header.ContainerFlags
772 Записывает в ContainerFile.EncryptionKeyGuid значение TocResource.Header.EncryptionKeyGuid
773 Записывает в ContainerFile.BlockSignatureTable значение MoveTemp(TocResource.ChunkBlockSignatures)
774 Записывает в ContainerFile.ContainerInstanceId значение ++GlobalContainerInstanceId
776 Вызывает Stats.OnTocMounted(GetTocAllocatedSize())
778 Вызывает UE_LOGF(LogIoDispatcher, Verbose, "Toc loaded : %ls, Id=%ls, Order=%d, EntryCount=%u, SignatureHash=%ls", InTocFilePath, *LexToString(TocResource.Header.ContainerId), InOrder, TocResource.Header.TocEntryCount, *TocResource.SignatureHash.ToString())
782 Записывает в DataContainer значение MoveTemp(TocStorage)
783 Записывает в ContainerId значение TocResource.Header.ContainerId
784 Записывает в Order значение InOrder
785 Возвращает FIoStatus::Ok
```

<a id="sym-1509879"></a>

## FFileIoStoreReader::Close

Source/Runtime/PakFile/Private/IoDispatcherFileBackend.cpp, строка 788 · function

```
FIoStatus FFileIoStoreReader::Close()
```

AST · строки 788–811

```
790 Если (bClosed)
792   Возвращает FIoStatus::Ok
795 Перебор — for (FFileIoStoreContainerFilePartition& Partition : ContainerFile.Partitions)
797   Вызывает PlatformImpl.CloseContainer(Partition.FileHandle)
800 Вызывает Stats.OnTocUnmounted(GetTocAllocatedSize())
802 Записывает в PerfectHashMap значение FFileIoStoreReader::FPerfectHashMap()
803 Вызывает TocImperfectHashMapFallback.Empty()
804 Вызывает ContainerFile.Empty()
805 Записывает в DataContainer значение FIoStoreTocResourceStorage()
806 Записывает в ContainerId значение FIoContainerId()
807 Записывает в Order значение INDEX_NONE
808 Записывает в bClosed значение true
810 Возвращает FIoStatus::Ok
```

<a id="sym-1509880"></a>

## FFileIoStoreReader::FindChunkInternal

Source/Runtime/PakFile/Private/IoDispatcherFileBackend.cpp, строка 813 · function

```
const FIoOffsetAndLength * FFileIoStoreReader::FindChunkInternal(const FIoChunkId & ChunkId) const
```

AST · строки 813–858

```
815 Если (bHasPerfectHashMap)
818   Объявляет — const uint32 ChunkCount = PerfectHashMap.TocChunkIds.Num();
819   Если (!ChunkCount)
821     Возвращает nullptr
823   Объявляет — const uint32 SeedCount = PerfectHashMap.TocChunkHashSeeds.Num();
824   Объявляет — uint32 SeedIndex = FIoStoreTocResource::HashChunkIdWithSeed(0, ChunkId) % SeedCount;
825   Объявляет — const int32 Seed = PerfectHashMap.TocChunkHashSeeds[SeedIndex];
826   Если (Seed == 0)
828     Возвращает nullptr
830   Объявляет — uint32 Slot;
831   Если (Seed < 0)
833     Объявляет — uint32 SeedAsIndex = static_cast<uint32>(-Seed - 1);
834     Если (SeedAsIndex < ChunkCount)
836       Записывает в Slot значение static_cast<uint32>(SeedAsIndex)
838     Иначе
841       Возвращает TocImperfectHashMapFallback.Find(ChunkId)
844   Иначе
846     Записывает в Slot значение FIoStoreTocResource::HashChunkIdWithSeed(static_cast<uint32>(Seed), ChunkId) % ChunkCount
848   Если (PerfectHashMap.TocChunkIds[Slot] == ChunkId)
850     Возвращает &PerfectHashMap.TocOffsetAndLengths[Slot]
852   Возвращает nullptr
854 Иначе
856   Возвращает TocImperfectHashMapFallback.Find(ChunkId)
```

<a id="sym-1509881"></a>

## FFileIoStoreReader::DoesChunkExist

Source/Runtime/PakFile/Private/IoDispatcherFileBackend.cpp, строка 860 · function

```
bool FFileIoStoreReader::DoesChunkExist(const FIoChunkId & ChunkId) const
```

AST · строки 860–864

```
862 Вызывает check(!bClosed)
863 Возвращает FindChunkInternal(ChunkId) != nullptr
```

<a id="sym-1509882"></a>

## FFileIoStoreReader::GetSizeForChunk

Source/Runtime/PakFile/Private/IoDispatcherFileBackend.cpp, строка 866 · function

```
TIoStatusOr<uint64> FFileIoStoreReader::GetSizeForChunk(const FIoChunkId & ChunkId) const
```

AST · строки 866–878

```
868 Вызывает check(!bClosed)
869 Объявляет — const FIoOffsetAndLength* OffsetAndLength = FindChunkInternal(ChunkId);
870 Если (OffsetAndLength)
872   Возвращает OffsetAndLength->GetLength()
874 Иначе
876   Возвращает FIoStatus(EIoErrorCode::NotFound)
```

<a id="sym-1509883"></a>

## FFileIoStoreReader::Resolve

Source/Runtime/PakFile/Private/IoDispatcherFileBackend.cpp, строка 880 · function

```
const FIoOffsetAndLength * FFileIoStoreReader::Resolve(const FIoChunkId & ChunkId) const
```

AST · строки 880–884

```
882 Вызывает check(!bClosed)
883 Возвращает FindChunkInternal(ChunkId)
```

<a id="sym-1509884"></a>

## FFileIoStoreReader::GetMappedContainerFileHandle

Source/Runtime/PakFile/Private/IoDispatcherFileBackend.cpp, строка 886 · function

```
TUniquePtr<IMappedFileHandle> FFileIoStoreReader::GetMappedContainerFileHandle(uint64 TocOffset)
```

AST · строки 886–900

```
888 Вызывает check(!bClosed)
889 Объявляет — int32 PartitionIndex = int32(TocOffset / ContainerFile.PartitionSize);
890 Объявляет — FFileIoStoreContainerFilePartition& Partition = ContainerFile.Partitions[PartitionIndex];
891 Объявляет — IMappedFileHandle* MappedFileHandle = nullptr;
893 Если (!EnumHasAnyFlags(ContainerFile.ContainerFlags, EIoContainerFlags::Encrypted))
895   Записывает в MappedFileHandle значение Partition.BorrowMappedFileHandle()
898 Вызывает check(Partition.FileSize > 0)
899 Возвращает TUniquePtr<IMappedFileHandle>(new FMappedFileProxy(MappedFileHandle, Partition.FileSize, ContainerFile.PartitionSize))
```

<a id="sym-1509885"></a>

## FFileIoStoreReader::ReadContainerHeader

Source/Runtime/PakFile/Private/IoDispatcherFileBackend.cpp, строка 902 · function

```
TIoStatusOr<FIoContainerHeader> FFileIoStoreReader::ReadContainerHeader(bool bReadSoftRefs) const
```

AST с фрагментами · строки 902–1012

```
904 Вызывает LLM_SCOPE_BYNAME(TEXT("Filesystem/FileIOStore"))
905 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ReadContainerHeader)
906 Объявляет — FIoChunkId HeaderChunkId = CreateIoChunkId(ContainerId.Value(), 0, EIoChunkType::ContainerHeader);
907 Объявляет — const FIoOffsetAndLength* OffsetAndLength = FindChunkInternal(HeaderChunkId);
908 Если (!OffsetAndLength)
910   Возвращает FIoStatus(FIoStatusBuilder(EIoErrorCode::NotFound) << TEXT("Container header chunk not found"))
913 Объявляет — const uint64 CompressionBlockSize = ContainerFile.CompressionBlockSize;
914 Объявляет — const uint64 Offset = OffsetAndLength->GetOffset();
915 Объявляет — const uint64 Size = OffsetAndLength->GetLength();
916 Объявляет — const uint64 RequestEndOffset = Offset + Size;
917 Объявляет — const int32 RequestBeginBlockIndex = int32(Offset / CompressionBlockSize);
918 Объявляет — const int32 RequestEndBlockIndex = int32((RequestEndOffset - 1) / CompressionBlockSize);
921 Объявляет — const FIoStoreTocCompressedBlockEntry* CompressionBlockEntry = &ContainerFile.CompressionBlocks[RequestBeginBlockIndex];
922 Объявляет — const int32 PartitionIndex = int32(CompressionBlockEntry->GetOffset() / ContainerFile.PartitionSize);
923 Объявляет — const FFileIoStoreContainerFilePartition& Partition = ContainerFile.Partitions[PartitionIndex];
924 Объявляет — const uint64 RawOffset = CompressionBlockEntry->GetOffset() % ContainerFile.PartitionSize;
926 Ветка препроцессора — #if !UE_BUILD_SHIPPING
928   Если (EnumHasAnyFlags(ContainerFile.ContainerFlags, EIoContainerFlags::Compressed))
930     Вызывает FileCache_PostIoStoreCompressionBlockSize(IntCastChecked<int32>(CompressionBlockSize), Partition.FilePath)
934 Объявляет — FIoBuffer IoBuffer(Align(Size, FAES::AESBlockSize));
935 Объявляет — IPlatformFile& Ipf = FPlatformFileManager::Get().GetPlatformFile();
936 Объявляет — TUniquePtr<IFileHandle> ContainerFileHandle(Ipf.OpenRead(*Partition.FilePath));
937 Если (!ContainerFileHandle)
939   Возвращает FIoStatus(FIoStatusBuilder(EIoErrorCode::FileOpenFailed) << TEXT("Failed to open container file ") << Partition.FilePath)
942 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ReadFromContainerFile)
943 Если (!ContainerFileHandle->Seek(RawOffset))
945   Возвращает FIoStatus(FIoStatusBuilder(EIoErrorCode::ReadError) << FString::Printf(TEXT("Failed seeking to offset %llu in container file"), RawOffset))
947 Если (!ContainerFileHandle->Read(IoBuffer.Data(), IoBuffer.DataSize()))
949   Возвращает FIoStatus(FIoStatusBuilder(EIoErrorCode::ReadError) << FString::Printf(TEXT("Failed reading %llu bytes at offset %llu"), IoBuffer.DataSize(), RawOffset))
953 Объявляет — const bool bSigned = EnumHasAnyFlags(ContainerFile.ContainerFlags, EIoContainerFlags::Signed);
954 Объявляет — const bool bEncrypted = ContainerFile.EncryptionKey.IsValid();
955 Если (bSigned || bEncrypted)
957   Объявляет — uint8* BlockData = IoBuffer.Data();
958   Цикл — for (int32 CompressedBlockIndex = RequestBeginBlockIndex; CompressedBlockIndex <= RequestEndBlockIndex; ++CompressedBlockIndex)
960     Записывает в CompressionBlockEntry значение &ContainerFile.CompressionBlocks[CompressedBlockIndex]
961     Вызывает check(ContainerFile.CompressionMethods[CompressionBlockEntry->GetCompressionMethodIndex()].IsNone())
962     Объявляет — const uint64 BlockSize = Align(CompressionBlockEntry->GetCompressedSize(), FAES::AESBlockSize);
963     Если (bSigned)
965       Объявляет — const FSHAHash& SignatureHash = ContainerFile.BlockSignatureTable[CompressedBlockIndex];
966       Объявляет — FSHAHash BlockHash;
967       Вызывает FSHA1::HashBuffer(BlockData, BlockSize, BlockHash.Hash)
968       Если (SignatureHash != BlockHash)
970         Возвращает FIoStatus(FIoStatusBuilder(EIoErrorCode::SignatureError) << TEXT("Signature error detected when reading container header"))
973     Если (bEncrypted)
975       Вызывает FAES::DecryptData(BlockData, uint32(BlockSize), ContainerFile.EncryptionKey)
977     Обновляет BlockData операцией += с BlockSize
980 Объявляет — FMemoryReaderView Ar(MakeArrayView(IoBuffer.Data(), static_cast<int32>(IoBuffer.DataSize())));
981 Объявляет — FIoContainerHeader ContainerHeader;
982 Операция — Ar << ContainerHeader
983 Если (Ar.IsError())
985   Вызывает UE_LOGF(LogIoDispatcher, Warning, "Invalid container header in file '%ls'", *ContainerFile.FilePath)
986   Записывает в ContainerHeader значение FIoContainerHeader()
990 Если (bReadSoftRefs)
992   Если (ContainerHeader.SoftPackageReferencesSerialInfo.Offset < 0)
994     Объявляет — FIoStatus Status = FIoStatusBuilder(EIoErrorCode::ReadError) << FString::Printf(TEXT("Invalid soft package reference offset '%" INT64_FMT "'"), ContainerHeader.SoftPackageReferencesSerialInfo.Offset);
996     Возвращает Status
998   Если ((ContainerHeader.SoftPackageReferencesSerialInfo.Offset + ContainerHeader.SoftPackageReferencesSerialInfo.Size) > Ar.TotalSize())
1000     Объявляет — FIoStatus Status = FIoStatusBuilder(EIoErrorCode::ReadError) << FString::Printf(TEXT("Soft package reference offset '%" INT64_FMT "' and size '%" INT64_FMT "' will seek past the end of archive size '%" INT64_FMT "'"), ContainerHeader.SoftPackageReferencesSerialInfo.Offset, ContainerHeader.SoftPackageReferencesSerialInfo.Size, Ar.TotalSize());
1005     Возвращает Status
1007   Вызывает Ar.Seek(ContainerHeader.SoftPackageReferencesSerialInfo.Offset)
1008   Операция — Ar << ContainerHeader.SoftPackageReferences
1011 Возвращает ContainerHeader
```

<a id="sym-1509886"></a>

## FFileIoStoreReader::ReopenAllFileHandles

Source/Runtime/PakFile/Private/IoDispatcherFileBackend.cpp, строка 1014 · function

```
void FFileIoStoreReader::ReopenAllFileHandles()
```

AST · строки 1014–1021

```
1016 Перебор — for (FFileIoStoreContainerFilePartition& Partition : ContainerFile.Partitions)
1018   Вызывает PlatformImpl.CloseContainer(Partition.FileHandle)
1019   Вызывает PlatformImpl.OpenContainer(*Partition.FilePath, Partition.FileHandle, Partition.FileSize)
```

<a id="sym-1509887"></a>

## FFileIoStoreResolvedRequest::FFileIoStoreResolvedRequest

Source/Runtime/PakFile/Private/IoDispatcherFileBackend.cpp, строка 1023 · function

```
FFileIoStoreResolvedRequest::FFileIoStoreResolvedRequest(FIoRequestImpl & InDispatcherRequest,FFileIoStoreContainerFile * InContainerFile,uint64 InResolvedOffset,uint64 InResolvedSize,int32 InPriority)
```

AST · строки 1023–1036

```
1029 Инициализирует — : DispatcherRequest(&InDispatcherRequest) , ContainerFile(InContainerFile) , ResolvedOffset(InResolvedOffset) , ResolvedSize(InResolvedSize) , Priority(InPriority)
1035 Вызывает ContainerFile->RefCount.fetch_add(1, std::memory_order_acq_rel)
```

<a id="sym-1509888"></a>

## FFileIoStoreResolvedRequest::AddReadRequestLink

Source/Runtime/PakFile/Private/IoDispatcherFileBackend.cpp, строка 1038 · function

```
void FFileIoStoreResolvedRequest::AddReadRequestLink(FFileIoStoreReadRequestLink * ReadRequestLink)
```

AST · строки 1038–1050

```
1040 Вызывает check(!ReadRequestLink->Next)
1041 Если (ReadRequestsTail)
1043   Записывает в ReadRequestsTail->Next значение ReadRequestLink
1045 Иначе
1047   Записывает в ReadRequestsHead значение ReadRequestLink
1049 Записывает в ReadRequestsTail значение ReadRequestLink
```

<a id="sym-1509889"></a>

## FFileIoStoreRequestTracker::FFileIoStoreRequestTracker

Source/Runtime/PakFile/Private/IoDispatcherFileBackend.cpp, строка 1052 · function

```
FFileIoStoreRequestTracker::FFileIoStoreRequestTracker(FFileIoStoreRequestAllocator & InRequestAllocator,FFileIoStoreRequestQueue & InRequestQueue)
```

AST · строки 1052–1057

```
1053 Инициализирует — : RequestAllocator(InRequestAllocator) , RequestQueue(InRequestQueue)
1055 Пустое тело функции.
```

<a id="sym-1509890"></a>

## FFileIoStoreRequestTracker::~FFileIoStoreRequestTracker

Source/Runtime/PakFile/Private/IoDispatcherFileBackend.cpp, строка 1059 · function

```
FFileIoStoreRequestTracker::~FFileIoStoreRequestTracker()
```

AST · строки 1059–1062

```
1060 Пустое тело функции.
```

<a id="sym-1509891"></a>

## FFileIoStoreRequestTracker::FindOrAddCompressedBlock

Source/Runtime/PakFile/Private/IoDispatcherFileBackend.cpp, строка 1064 · function

```
FFileIoStoreCompressedBlock * FFileIoStoreRequestTracker::FindOrAddCompressedBlock(FFileIoStoreBlockKey Key,bool & bOutWasAdded)
```

AST · строки 1064–1075

```
1066 Записывает в bOutWasAdded значение false
1067 Объявляет — FFileIoStoreCompressedBlock*& Result = CompressedBlocksMap.FindOrAdd(Key);
1068 Если (!Result)
1070   Записывает в Result значение RequestAllocator.AllocCompressedBlock()
1071   Записывает в Result->Key значение Key
1072   Записывает в bOutWasAdded значение true
1074 Возвращает Result
```

<a id="sym-1509892"></a>

## FFileIoStoreRequestTracker::FindOrAddRawBlock

Source/Runtime/PakFile/Private/IoDispatcherFileBackend.cpp, строка 1077 · function

```
FFileIoStoreReadRequest * FFileIoStoreRequestTracker::FindOrAddRawBlock(FFileIoStoreBlockKey Key,bool & bOutWasAdded)
```

AST · строки 1077–1088

```
1079 Записывает в bOutWasAdded значение false
1080 Объявляет — FFileIoStoreReadRequest*& Result = RawBlocksMap.FindOrAdd(Key);
1081 Если (!Result)
1083   Записывает в Result значение RequestAllocator.AllocReadRequest()
1084   Записывает в Result->Key значение Key
1085   Записывает в bOutWasAdded значение true
1087 Возвращает Result
```

<a id="sym-1509893"></a>

## FFileIoStoreRequestTracker::RemoveRawBlock

Source/Runtime/PakFile/Private/IoDispatcherFileBackend.cpp, строка 1090 · function

```
void FFileIoStoreRequestTracker::RemoveRawBlock(const FFileIoStoreReadRequest * RawBlock,bool bRemoveFromCancel)
```

AST · строки 1090–1100

```
1092 Если (!RawBlock->bCancelled || bRemoveFromCancel)
1094   Вызывает RawBlocksMap.Remove(RawBlock->Key)
1095   Если (RawBlocksMap.IsEmpty())
1097     Вызывает RawBlocksMap.Empty(128)
```

<a id="sym-1509894"></a>

## FFileIoStoreRequestTracker::AddReadRequestsToResolvedRequest

Source/Runtime/PakFile/Private/IoDispatcherFileBackend.cpp, строка 1102 · function

```
void FFileIoStoreRequestTracker::AddReadRequestsToResolvedRequest(FFileIoStoreCompressedBlock * CompressedBlock,FFileIoStoreResolvedRequest & ResolvedRequest)
```

AST · строки 1102–1123

```
1105 Объявляет — bool bUpdateQueueOrder = false;
1106 Операция — ++ResolvedRequest.UnfinishedReadsCount
1107 Перебор — for (FFileIoStoreReadRequest* ReadRequest : CompressedBlock->RawBlocks)
1109   Объявляет — FFileIoStoreReadRequestLink* Link = RequestAllocator.AllocRequestLink(ReadRequest);
1110   Операция — ++ReadRequest->RefCount
1111   Вызывает ResolvedRequest.AddReadRequestLink(Link)
1112   Если (ResolvedRequest.GetPriority() > ReadRequest->Priority)
1114     Записывает в ReadRequest->Priority значение ResolvedRequest.GetPriority()
1115     Записывает в bUpdateQueueOrder значение true
1118 Если (bUpdateQueueOrder)
1120   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(RequestTrackerAddIoRequestUpdateOrder)
1121   Вызывает RequestQueue.UpdateOrder()
```

<a id="sym-1509895"></a>

## FFileIoStoreRequestTracker::AddReadRequestsToResolvedRequest

Source/Runtime/PakFile/Private/IoDispatcherFileBackend.cpp, строка 1125 · function

```
void FFileIoStoreRequestTracker::AddReadRequestsToResolvedRequest(const FFileIoStoreReadRequestList & Requests,FFileIoStoreResolvedRequest & ResolvedRequest)
```

AST · строки 1125–1136

```
1128 Перебор — for (FFileIoStoreReadRequest* Request : Requests)
1130   Операция — ++ResolvedRequest.UnfinishedReadsCount
1131   Объявляет — FFileIoStoreReadRequestLink* Link = RequestAllocator.AllocRequestLink(Request);
1132   Операция — ++Request->RefCount
1133   Вызывает ResolvedRequest.AddReadRequestLink(Link)
1134   Вызывает check(ResolvedRequest.GetPriority() == Request->Priority)
```

<a id="sym-1509896"></a>

## FFileIoStoreRequestTracker::RemoveCompressedBlock

Source/Runtime/PakFile/Private/IoDispatcherFileBackend.cpp, строка 1138 · function

```
void FFileIoStoreRequestTracker::RemoveCompressedBlock(const FFileIoStoreCompressedBlock * CompressedBlock,bool bRemoveFromCancel)
```

AST · строки 1138–1148

```
1140 Если (!CompressedBlock->bCancelled || bRemoveFromCancel)
1142   Вызывает CompressedBlocksMap.Remove(CompressedBlock->Key)
1143   Если (CompressedBlocksMap.IsEmpty())
1145     Вызывает CompressedBlocksMap.Empty(512)
```

<a id="sym-1509897"></a>

## FFileIoStoreRequestTracker::CancelIoRequest

Source/Runtime/PakFile/Private/IoDispatcherFileBackend.cpp, строка 1150 · function

```
bool FFileIoStoreRequestTracker::CancelIoRequest(FFileIoStoreResolvedRequest & ResolvedRequest)
```

AST · строки 1150–1221

```
1152 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(RequestTrackerCancelIoRequest)
1153 Вызывает check(!ResolvedRequest.bCancelled)
1154 Объявляет — bool bShouldComplete = true;
1155 Вызывает RequestQueue.Lock()
1156 Объявляет — FFileIoStoreReadRequestLink* Link = ResolvedRequest.ReadRequestsHead;
1157 Цикл с условием — while (Link)
1159   Объявляет — FFileIoStoreReadRequest& ReadRequest = Link->ReadRequest;
1160   Записывает в Link значение Link->Next
1162   Если (ReadRequest.bCancelled)
1164     Переходит к следующей итерации — continue;
1167   Если (ReadRequest.QueueStatus >= FFileIoStoreReadRequest::QueueStatus_Started)
1169     Записывает в bShouldComplete значение false
1170     Переходит к следующей итерации — continue;
1173   Объявляет — bool bCancelReadRequest = true;
1174   Перебор — for (FFileIoStoreCompressedBlock* CompressedBlock : ReadRequest.CompressedBlocks)
1176     Если (CompressedBlock->bCancelled)
1178       Переходит к следующей итерации — continue;
1180     Объявляет — bool bCancelCompressedBlock = true;
1181     Перебор — for (FFileIoStoreBlockScatter& Scatter : CompressedBlock->ScatterList)
1183       Если (Scatter.Size > 0 && Scatter.Request != &ResolvedRequest)
1185         Записывает в bCancelCompressedBlock значение false
1186         Записывает в bCancelReadRequest значение false
1188       Иначе
1190         Записывает в Scatter.Size значение 0
1193     Если (bCancelCompressedBlock)
1195       Записывает в CompressedBlock->bCancelled значение true
1196       Вызывает RemoveCompressedBlock(CompressedBlock, /*bRemoveFromCancel*/ true)
1199   Если (bCancelReadRequest)
1201     Записывает в ReadRequest.bCancelled значение true
1202     Если (!ReadRequest.ImmediateScatter.Request)
1204       Вызывает RemoveRawBlock(&ReadRequest, /*bRemoveFromCancel*/ true)
1206     Ветка препроцессора — #if DO_CHECK
1207       Перебор — for (FFileIoStoreCompressedBlock* CompressedBlock : ReadRequest.CompressedBlocks)
1209         Вызывает check(CompressedBlock->bCancelled)
1210         Перебор — for (FFileIoStoreBlockScatter& Scatter : CompressedBlock->ScatterList)
1212           Вызывает check(!Scatter.Request->DispatcherRequest || Scatter.Request->DispatcherRequest->IsCancelled())
1218 Вызывает RequestQueue.Unlock()
1220 Возвращает bShouldComplete
```

<a id="sym-1509898"></a>

## FFileIoStoreRequestTracker::UpdatePriorityForIoRequest

Source/Runtime/PakFile/Private/IoDispatcherFileBackend.cpp, строка 1223 · function

```
void FFileIoStoreRequestTracker::UpdatePriorityForIoRequest(FFileIoStoreResolvedRequest & ResolvedRequest)
```

AST · строки 1223–1242

```
1225 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(RequestTrackerUpdatePriorityForIoRequest)
1226 Объявляет — bool bUpdateOrder = false;
1227 Объявляет — FFileIoStoreReadRequestLink* Link = ResolvedRequest.ReadRequestsHead;
1228 Цикл с условием — while (Link)
1230   Объявляет — FFileIoStoreReadRequest& ReadRequest = Link->ReadRequest;
1231   Записывает в Link значение Link->Next
1232   Если (ResolvedRequest.GetPriority() > ReadRequest.Priority)
1234     Записывает в ReadRequest.Priority значение ResolvedRequest.GetPriority()
1235     Записывает в bUpdateOrder значение true
1238 Если (bUpdateOrder)
1240   Вызывает RequestQueue.UpdateOrder()
```

<a id="sym-1509899"></a>

## FFileIoStoreRequestTracker::ReleaseIoRequestReferences

Source/Runtime/PakFile/Private/IoDispatcherFileBackend.cpp, строка 1244 · function

```
void FFileIoStoreRequestTracker::ReleaseIoRequestReferences(FFileIoStoreResolvedRequest & ResolvedRequest)
```

AST · строки 1244–1269

```
1246 Объявляет — FFileIoStoreReadRequestLink* Link = ResolvedRequest.ReadRequestsHead;
1247 Цикл с условием — while (Link)
1249   Объявляет — FFileIoStoreReadRequestLink* Next = Link->Next;
1250   Вызывает check(Link->ReadRequest.RefCount > 0)
1251   Если (--Link->ReadRequest.RefCount == 0)
1253     Перебор — for (FFileIoStoreCompressedBlock* CompressedBlock : Link->ReadRequest.CompressedBlocks)
1255       Вызывает check(CompressedBlock->RefCount > 0)
1256       Если (--CompressedBlock->RefCount == 0)
1258         Вызывает RequestAllocator.Free(CompressedBlock)
1261     Вызывает RequestAllocator.Free(&Link->ReadRequest)
1263   Вызывает RequestAllocator.Free(Link)
1264   Записывает в Link значение Next
1266 Записывает в ResolvedRequest.ReadRequestsHead значение nullptr
1267 Записывает в ResolvedRequest.ReadRequestsTail значение nullptr
1268 Вызывает RequestAllocator.Free(&ResolvedRequest)
```

<a id="sym-1509900"></a>

## FFileIoStoreRequestTracker::GetLiveReadRequestsCount

Source/Runtime/PakFile/Private/IoDispatcherFileBackend.cpp, строка 1271 · function

```
int64 FFileIoStoreRequestTracker::GetLiveReadRequestsCount() const
```

Возвращает результат RequestAllocator.GetLiveReadRequestsCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1271–1274

```
1273 Возвращает RequestAllocator.GetLiveReadRequestsCount()
```

<a id="sym-1509901"></a>

## FFileIoStoreReadersToUnload::~FFileIoStoreReadersToUnload

Source/Runtime/PakFile/Private/IoDispatcherFileBackend.cpp, строка 1276 · function

```
FFileIoStoreReadersToUnload::~FFileIoStoreReadersToUnload()
```

AST · строки 1276–1310

```
1278 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(WaitOnReferencedContainers)
1280 Объявляет — const double MaxWaitTime = FMath::Clamp(GFileIoStoreUnmountTimeoutSeconds, 1.0, 10.0);
1281 Объявляет — const double StartTime = FPlatformTime::Seconds();
1283 Цикл — for (;;)
1285   Объявляет — int32 Pending = 0;
1287   Объявляет — UE::TUniqueLock Lock(Mutex);
1288   Перебор — for (TUniquePtr<FFileIoStoreReader>& Reader : Readers)
1290     Если (Reader->GetContainerFile()->RefCount.load(std::memory_order_acquire) > 0)
1292       Операция — Pending++
1297   Если (Pending == 0)
1299     Выходит из ближайшего цикла или switch — break;
1302   Если (double WaitTime = FPlatformTime::Seconds() - StartTime; WaitTime > MaxWaitTime)
1304     Вызывает UE_LOGF(LogIoDispatcher, Error, "Shutting down file I/O dispatcher backend with %d referenced container(s).", Pending)
1305     Выходит из ближайшего цикла или switch — break;
1308   Вызывает FPlatformProcess::SleepNoStats(0.01f)
```

<a id="sym-1509902"></a>

## FFileIoStoreReadersToUnload::Add

Source/Runtime/PakFile/Private/IoDispatcherFileBackend.cpp, строка 1312 · function

```
void FFileIoStoreReadersToUnload::Add(TUniquePtr<FFileIoStoreReader> && Reader)
```

AST · строки 1312–1316

```
1314 Объявляет — UE::TUniqueLock Lock(Mutex);
1315 Вызывает Readers.Add(MoveTemp(Reader))
```

<a id="sym-1509903"></a>

## FFileIoStoreReadersToUnload::TryUnload

Source/Runtime/PakFile/Private/IoDispatcherFileBackend.cpp, строка 1318 · function

```
void FFileIoStoreReadersToUnload::TryUnload()
```

AST · строки 1318–1347

```
1320 Объявляет — TArray<TUniquePtr<FFileIoStoreReader>> ToUnload;
1322 Объявляет — UE::TUniqueLock Lock(Mutex);
1323 Цикл — for (auto It = Readers.CreateIterator(); It; ++It)
1325   Объявляет — TUniquePtr<FFileIoStoreReader>& Reader = *It;
1326   Объявляет — FFileIoStoreContainerFile& Container = *Reader->GetContainerFile();
1327   Объявляет — const int32 RefCount = Container.RefCount.load(std::memory_order_acquire);
1329   Если (RefCount > 0)
1331     Вызывает UE_LOGF(LogIoDispatcher, Warning, "Waiting on %d pending I/O request before unloading container '%ls'", RefCount, *Container.FilePath)
1334   Иначе
1336     Вызывает check(RefCount == 0)
1337     Вызывает ToUnload.Add(MoveTemp(Reader))
1338     Вызывает It.RemoveCurrent()
1343 Перебор — for (TUniquePtr<FFileIoStoreReader>& Reader : ToUnload)
1345   Вызывает UE_LOGF(LogIoDispatcher, Display, "Unloading container '%ls'", *Reader->GetContainerFile()->FilePath)
```

<a id="sym-1509904"></a>

## FFileIoStore::FFileIoStore

Source/Runtime/PakFile/Private/IoDispatcherFileBackend.cpp, строка 1349 · function

```
FFileIoStore::FFileIoStore(TUniquePtr<IPlatformFileIoStore> && InPlatformImpl)
```

AST · строки 1349–1355

```
1350 Инициализирует — : BlockCache(Stats) , BufferAllocator(Stats) , RequestTracker(RequestAllocator, RequestQueue) , PlatformImpl(MoveTemp(InPlatformImpl))
1354 Пустое тело функции.
```

<a id="sym-1509905"></a>

## FFileIoStore::~FFileIoStore

Source/Runtime/PakFile/Private/IoDispatcherFileBackend.cpp, строка 1357 · function

```
FFileIoStore::~FFileIoStore()
```

Передаёт управление StopThread без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1357–1360

```
1359 Вызывает StopThread()
```

<a id="sym-1509906"></a>

## FFileIoStore::Initialize

Source/Runtime/PakFile/Private/IoDispatcherFileBackend.cpp, строка 1362 · function

```
void FFileIoStore::Initialize(TSharedRef<const FIoDispatcherBackendContext> InContext)
```

AST · строки 1362–1406

```
1364 Вызывает check(!Thread)
1366 Записывает в BackendContext значение InContext
1367 Записывает в bIsMultithreaded значение InContext->bIsMultiThreaded
1369 Записывает в ReadBufferSize значение (GIoDispatcherBufferSizeKB > 0 ? uint64(GIoDispatcherBufferSizeKB) << 10 : 256 << 10)
1371 Объявляет — uint64 BufferMemorySize = uint64(GIoDispatcherBufferMemoryMB) << 20ull;
1372 Объявляет — uint64 BufferSize = uint64(GIoDispatcherBufferSizeKB) << 10ull;
1373 Объявляет — uint32 BufferAlignment = uint32(GIoDispatcherBufferAlignment);
1374 Вызывает BufferAllocator.Initialize(BufferMemorySize, BufferSize, BufferAlignment)
1376 Объявляет — uint64 CacheMemorySize = uint64(GIoDispatcherCacheSizeMB) << 20ull;
1377 Вызывает BlockCache.Initialize(CacheMemorySize, BufferSize)
1379 Вызывает PlatformImpl->Initialize({ &BackendContext->WakeUpDispatcherThreadDelegate, &RequestAllocator, &BufferAllocator, &BlockCache, &Stats })
1387 Объявляет — int32 DecompressionContextCount = int32(GIoDispatcherDecompressionWorkerCount > 0 ? GIoDispatcherDecompressionWorkerCount : 4);
1388 Вызывает CompressionContexts.SetNum(DecompressionContextCount)
1389 Перебор — for (TUniquePtr<FFileIoStoreCompressionContext>& CompressionContext : CompressionContexts)
1391   Записывает в CompressionContext значение MakeUnique<FFileIoStoreCompressionContext>()
1392   Записывает в CompressionContext->Next значение FirstFreeCompressionContext
1393   Записывает в FirstFreeCompressionContext значение CompressionContext.Get()
1396 Записывает в Thread значение FRunnableThread::Create(this, TEXT("IoService"), 0, TPri_AboveNormal)
1398 Объявляет — using namespace LowLevelTasks;
1399 Записывает в OversubscriptionLimitReached значение FScheduler::Get().GetOversubscriptionLimitReachedEvent().AddLambda( [this]() { BackendContext->WakeUpDispatcherThreadDelegate.Execute(); } )
```

<a id="sym-1509907"></a>

## FFileIoStore::Initialize::__anon944247250602

Source/Runtime/PakFile/Private/IoDispatcherFileBackend.cpp, строка 1402 · function

```
FFileIoStore::Initialize::__anon944247250602()
```

Лямбда AST · строки 1402–1404

```
1401 Захват лямбды — [this]
1403 Вызывает BackendContext->WakeUpDispatcherThreadDelegate.Execute()
```

<a id="sym-1509908"></a>

## FFileIoStore::StopThread

Source/Runtime/PakFile/Private/IoDispatcherFileBackend.cpp, строка 1408 · function

```
void FFileIoStore::StopThread()
```

AST · строки 1408–1415

```
1410 Если (Thread)
1412   Операция — delete Thread
1413   Записывает в Thread значение nullptr
```

<a id="sym-1509909"></a>

## FFileIoStore::Shutdown

Source/Runtime/PakFile/Private/IoDispatcherFileBackend.cpp, строка 1417 · function

```
void FFileIoStore::Shutdown()
```

AST · строки 1417–1423

```
1419 Вызывает StopThread()
1421 Объявляет — using namespace LowLevelTasks;
1422 Вызывает FScheduler::Get().GetOversubscriptionLimitReachedEvent().Remove(OversubscriptionLimitReached)
```

<a id="sym-1509910"></a>

## FFileIoStore::Mount

Source/Runtime/PakFile/Private/IoDispatcherFileBackend.cpp, строка 1425 · function

```
TIoStatusOr<FIoContainerHeader> FFileIoStore::Mount(const TCHAR * InTocPath,int32 Order,const FGuid & EncryptionKeyGuid,const FAES::FAESKey & EncryptionKey,UE::IoStore::ETocMountOptions Options)
```

AST · строки 1425–1484

```
1432 Вызывает LLM_SCOPE_BYNAME(TEXT("FileSystem/FileIoStore"))
1433 Объявляет — TUniquePtr<FFileIoStoreReader> Reader(new FFileIoStoreReader(*PlatformImpl, Stats));
1434 Объявляет — FIoStatus IoStatus = Reader->Initialize(InTocPath, Order);
1435 Если (!IoStatus.IsOk())
1437   Возвращает IoStatus
1440 Если (Reader->IsEncrypted())
1442   Если (Reader->GetEncryptionKeyGuid() == EncryptionKeyGuid && EncryptionKey.IsValid())
1444     Вызывает Reader->SetEncryptionKey(EncryptionKey)
1446   Иначе
1448     Возвращает FIoStatus(EIoErrorCode::InvalidEncryptionKey, *FString::Printf(TEXT("Invalid encryption key '%s' (container '%s', encryption key '%s')"), *EncryptionKeyGuid.ToString(), InTocPath, *Reader->GetEncryptionKeyGuid().ToString()))
1453 Объявляет — TIoStatusOr<FIoContainerHeader> ContainerHeaderReadResult = Reader->ReadContainerHeader( EnumHasAnyFlags(Options, UE::IoStore::ETocMountOptions::WithSoftReferences));
1455 Объявляет — FIoContainerHeader ContainerHeader;
1456 Если (ContainerHeaderReadResult.IsOk())
1458   Записывает в ContainerHeader значение ContainerHeaderReadResult.ConsumeValueOrDie()
1460 Иначе
1460   Если (EIoErrorCode::NotFound != ContainerHeaderReadResult.Status().GetErrorCode())
1462     Возвращает ContainerHeaderReadResult
1465 Объявляет — int32 InsertionIndex;
1467 Объявляет — FWriteScopeLock _(IoStoreReadersLock);
1468 Записывает в InsertionIndex значение Algo::UpperBound(IoStoreReaders, Reader, [](const TUniquePtr<FFileIoStoreReader>& A, const TUniquePtr<FFileIoStoreReader>& B) { if (A->GetOrder() != B->GetOrder()) { return A->GetOrder() > B->GetOrder(); } return A->GetContainerInstanceId() > B->GetContainerInstanceId(); })
1476 Объявляет — const EIoContainerFlags ContainerFlags = Reader->GetContainerFile() != nullptr ? Reader->GetContainerFile()->ContainerFlags : EIoContainerFlags::None;
1477 Вызывает IoStoreReaders.Insert(MoveTemp(Reader), InsertionIndex)
1478 Вызывает UE_LOGF(LogIoDispatcher, Display, "Mounted container '%ls', Id='%ls', Order=%d, Slot=%d, Options=(%ls), Flags=(%ls), HasSoftRefs=%ls", InTocPath, *LexToString(ContainerHeader.ContainerId), Order, InsertionIndex, LexToString(Options), *LexToString(ContainerFlags), ContainerHeader.SoftPackageReferences.bContainsSoftPackageReferences ? TEXT("True") : TEXT("False"))
1483 Возвращает ContainerHeader
```

<a id="sym-1509911"></a>

## FFileIoStore::Mount::__anon944247250702

Source/Runtime/PakFile/Private/IoDispatcherFileBackend.cpp, строка 1469 · function

```
FFileIoStore::Mount::__anon944247250702(const TUniquePtr<FFileIoStoreReader>& A, const TUniquePtr<FFileIoStoreReader>& B)
```

Лямбда AST · строки 1469–1475

```
1468 Захват лямбды — []
1470 Если (A->GetOrder() != B->GetOrder())
1472   Возвращает A->GetOrder() > B->GetOrder()
1474 Возвращает A->GetContainerInstanceId() > B->GetContainerInstanceId()
```

<a id="sym-1509912"></a>

## FFileIoStore::Unmount

Source/Runtime/PakFile/Private/IoDispatcherFileBackend.cpp, строка 1486 · function

```
bool FFileIoStore::Unmount(const TCHAR * InTocPath)
```

AST · строки 1486–1560

```
1488 Объявляет — TUniquePtr<FFileIoStoreReader> ReaderToUnmount;
1490 Объявляет — FWriteScopeLock _(IoStoreReadersLock);
1492 Цикл — for (int32 Idx = 0; Idx < IoStoreReaders.Num(); ++Idx)
1494   Если (IoStoreReaders[Idx]->GetContainerFile()->FilePath == InTocPath)
1496     Записывает в ReaderToUnmount значение MoveTemp(IoStoreReaders[Idx])
1497     Вызывает IoStoreReaders.RemoveAt(Idx)
1499     Выходит из ближайшего цикла или switch — break;
1503 Если (ReaderToUnmount)
1505   Вызывает UE_LOGF(LogIoDispatcher, Display, "Unmounting container '%ls'", InTocPath)
1507   Объявляет — int32 FailedRequestsCount = RequestQueue.HandleContainerUnmounted(*ReaderToUnmount->GetContainerFile());
1509   Вызывает UE_CLOGF(FailedRequestsCount > 0, LogIoDispatcher, Warning, "Marking %d queued requests from unmounted container as failed", FailedRequestsCount)
1511   Если (GFileIoStoreAsyncUnmountEnabled)
1513     Вызывает IoStoreReadersToUnload.Add(MoveTemp(ReaderToUnmount))
1514     Вызывает BackendContext->WakeUpDispatcherThreadDelegate.Execute()
1515     Возвращает true
1518   Объявляет — bool bHasWarned = false;
1519   Перебор — for (const FFileIoStoreContainerFilePartition& Partition : ReaderToUnmount->GetContainerFile()->Partitions)
1521     Если (Partition.StartedReadRequestsCount.load(std::memory_order_acquire) != 0)
1523       Вызывает UE_CLOGF(!bHasWarned, LogIoDispatcher, Warning, "Waiting for read requests to finish before unmounting container")
1524       Записывает в bHasWarned значение true
1525       Цикл с условием — while (Partition.StartedReadRequestsCount.load(std::memory_order_acquire) != 0)
1527         Вызывает FPlatformProcess::Sleep(0)
1533   Объявляет — FFileIoStoreContainerFile& Container = *ReaderToUnmount->GetContainerFile();
1534   Объявляет — int32 RefCount = Container.RefCount.load(std::memory_order_acquire);
1535   Вызывает UE_CLOGF(RefCount > 0, LogIoDispatcher, Warning, "Waiting for %d request(s) before unmounting container '%ls'", RefCount, InTocPath)
1538   Объявляет — const double MaxWaitTime = FMath::Clamp(GFileIoStoreUnmountTimeoutSeconds, 1.0, 10.0);
1539   Объявляет — const double StartTime = FPlatformTime::Seconds();
1540   Цикл с условием — while (RefCount > 0)
1542     Если (FPlatformTime::Seconds() - StartTime > MaxWaitTime)
1544       Вызывает UE_LOGF(LogIoDispatcher, Warning, "Unmounting container '%ls' with %d remaining requests(s) after waiting for %.2f seconds(s).", InTocPath, RefCount, GFileIoStoreUnmountTimeoutSeconds)
1546       Выходит из ближайшего цикла или switch — break;
1548     Вызывает FPlatformProcess::SleepNoStats(0.0)
1549     Записывает в RefCount значение Container.RefCount.load(std::memory_order_acquire)
1552   Возвращает true
1554 Иначе
1556   Вызывает UE_LOGF(LogIoDispatcher, Display, "Failed to unmount container '%ls'", InTocPath)
1559 Возвращает false
```

<a id="sym-1509913"></a>

## FFileIoStore::Resolve

Source/Runtime/PakFile/Private/IoDispatcherFileBackend.cpp, строка 1562 · function

```
bool FFileIoStore::Resolve(FIoRequestImpl * Request)
```

AST · строки 1562–1621

```
1565 Перебор — for (const TUniquePtr<FFileIoStoreReader>& Reader : IoStoreReaders)
1567   Если (const FIoOffsetAndLength* OffsetAndLength = Reader->Resolve(Request->ChunkId))
1569     Объявляет — uint64 RequestedOffset = Request->Options.GetOffset();
1570     Объявляет — uint64 ResolvedOffset = OffsetAndLength->GetOffset() + RequestedOffset;
1571     Объявляет — uint64 ResolvedSize = 0;
1572     Если (RequestedOffset <= OffsetAndLength->GetLength())
1574       Записывает в ResolvedSize значение FMath::Min(Request->Options.GetSize(), OffsetAndLength->GetLength() - RequestedOffset)
1577     Объявляет — FFileIoStoreResolvedRequest* ResolvedRequest = RequestAllocator.AllocResolvedRequest( *Request, Reader->GetContainerFile(), ResolvedOffset, ResolvedSize, Request->Priority);
1583     Записывает в Request->BackendData значение ResolvedRequest
1585     Вызывает TRACE_IOSTORE_BACKEND_REQUEST_STARTED(Request, this)
1586     Если (ResolvedSize > 0)
1588       Объявляет — FFileIoStoreReadRequestList CustomRequests;
1589       Если (PlatformImpl->CreateCustomRequests(*ResolvedRequest, CustomRequests))
1591         Вызывает Stats.OnReadRequestsQueued(CustomRequests)
1592         Вызывает RequestTracker.AddReadRequestsToResolvedRequest(CustomRequests, *ResolvedRequest)
1593         Вызывает RequestQueue.Push(CustomRequests)
1594         Вызывает OnNewPendingRequestsAdded()
1596       Иначе
1598         Вызывает ReadBlocks(*ResolvedRequest)
1601     Иначе
1604       Если (RequestedOffset > OffsetAndLength->GetLength())
1606         Записывает в ResolvedRequest->bFailed значение true
1608       Иначе
1610         Вызывает ResolvedRequest->CreateBuffer(0)
1612       Вызывает CompleteDispatcherRequest(ResolvedRequest)
1613       Вызывает RequestTracker.ReleaseIoRequestReferences(*ResolvedRequest)
1616     Возвращает true
1620 Возвращает false
```

<a id="sym-1509914"></a>

## FFileIoStore::ResolveIoRequests

Source/Runtime/PakFile/Private/IoDispatcherFileBackend.cpp, строка 1623 · function

```
void FFileIoStore::ResolveIoRequests(FIoRequestList Requests,FIoRequestList & OutUnresolved)
```

AST · строки 1623–1633

```
1625 Объявляет — FReadScopeLock _(IoStoreReadersLock);
1626 Цикл с условием — while (FIoRequestImpl* Request = Requests.PopHead())
1628   Если (Resolve(Request) == false)
1630     Вызывает OutUnresolved.AddTail(Request)
```

<a id="sym-1509915"></a>

## FFileIoStore::CancelIoRequest

Source/Runtime/PakFile/Private/IoDispatcherFileBackend.cpp, строка 1635 · function

```
void FFileIoStore::CancelIoRequest(FIoRequestImpl * Request)
```

AST · строки 1635–1652

```
1637 Если (Request->BackendData)
1639   Объявляет — FFileIoStoreResolvedRequest* ResolvedRequest = static_cast<FFileIoStoreResolvedRequest*>(Request->BackendData);
1640   Объявляет — bool bShouldComplete = RequestTracker.CancelIoRequest(*ResolvedRequest);
1641   Если (bShouldComplete)
1643     Записывает в ResolvedRequest->bCancelled значение true
1644     Вызывает CompleteDispatcherRequest(ResolvedRequest)
1646   Иначе
1649     Вызывает PlatformImpl->ServiceNotify()
```

<a id="sym-1509916"></a>

## FFileIoStore::UpdatePriorityForIoRequest

Source/Runtime/PakFile/Private/IoDispatcherFileBackend.cpp, строка 1654 · function

```
void FFileIoStore::UpdatePriorityForIoRequest(FIoRequestImpl * Request)
```

AST · строки 1654–1662

```
1656 Если (Request->BackendData)
1658   Объявляет — FFileIoStoreResolvedRequest* ResolvedRequest = static_cast<FFileIoStoreResolvedRequest*>(Request->BackendData);
1659   Записывает в ResolvedRequest->Priority значение Request->Priority
1660   Вызывает RequestTracker.UpdatePriorityForIoRequest(*ResolvedRequest)
```

<a id="sym-1509917"></a>

## FFileIoStore::DoesChunkExist

Source/Runtime/PakFile/Private/IoDispatcherFileBackend.cpp, строка 1664 · function

```
bool FFileIoStore::DoesChunkExist(const FIoChunkId & ChunkId) const
```

AST · строки 1664–1675

```
1666 Объявляет — FReadScopeLock _(IoStoreReadersLock);
1667 Перебор — for (const TUniquePtr<FFileIoStoreReader>& Reader : IoStoreReaders)
1669   Если (Reader->DoesChunkExist(ChunkId))
1671     Возвращает true
1674 Возвращает false
```

<a id="sym-1509918"></a>

## FFileIoStore::GetSizeForChunk

Source/Runtime/PakFile/Private/IoDispatcherFileBackend.cpp, строка 1677 · function

```
TIoStatusOr<uint64> FFileIoStore::GetSizeForChunk(const FIoChunkId & ChunkId) const
```

AST · строки 1677–1689

```
1679 Объявляет — FReadScopeLock _(IoStoreReadersLock);
1680 Перебор — for (const TUniquePtr<FFileIoStoreReader>& Reader : IoStoreReaders)
1682   Объявляет — TIoStatusOr<uint64> ReaderResult = Reader->GetSizeForChunk(ChunkId);
1683   Если (ReaderResult.IsOk())
1685     Возвращает ReaderResult
1688 Возвращает FIoStatus(EIoErrorCode::NotFound)
```

<a id="sym-1509919"></a>

## FFileIoStore::ScatterBlock

Source/Runtime/PakFile/Private/IoDispatcherFileBackend.cpp, строка 1699 · function

```
void FFileIoStore::ScatterBlock(FFileIoStoreCompressedBlock * CompressedBlock,bool bIsAsync)
```

AST · строки 1699–1798

```
1701 Вызывает LLM_SCOPE_BYNAME(TEXT("FileSystem/FileIoStore"))
1702 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(IoDispatcherScatter)
1704 Вызывает check(!CompressedBlock->bFailed)
1706 Объявляет — FFileIoStoreCompressionContext* CompressionContext = CompressedBlock->CompressionContext;
1707 Вызывает check(CompressionContext)
1708 Объявляет — uint8* CompressedBuffer;
1709 Если (CompressedBlock->RawBlocks.Num() > 1)
1711   Вызывает check(CompressedBlock->CompressedDataBuffer)
1712   Записывает в CompressedBuffer значение CompressedBlock->CompressedDataBuffer
1714 Иначе
1716   Объявляет — FFileIoStoreReadRequest* RawBlock = CompressedBlock->RawBlocks[0];
1717   Вызывает check(CompressedBlock->RawOffset >= RawBlock->Offset)
1718   Объявляет — uint64 OffsetInBuffer = CompressedBlock->RawOffset - RawBlock->Offset;
1719   Записывает в CompressedBuffer значение RawBlock->Buffer->Memory + OffsetInBuffer
1721 Если (!CompressedBlock->bFailed)
1723   Если (CompressedBlock->SignatureHash)
1725     Объявляет — FSHAHash BlockHash;
1726     Вызывает FSHA1::HashBuffer(CompressedBuffer, CompressedBlock->RawSize, BlockHash.Hash)
1727     Если (*CompressedBlock->SignatureHash != BlockHash)
1729       Объявляет — FIoSignatureError Error;
1731       Объявляет — FReadScopeLock _(IoStoreReadersLock);
1732       Перебор — for (const TUniquePtr<FFileIoStoreReader>& Reader : IoStoreReaders)
1734         Если (CompressedBlock->Key.FileIndex == Reader->GetContainerInstanceId())
1736           Записывает в Error.ContainerName значение FPaths::GetBaseFilename(Reader->GetContainerFile()->FilePath)
1739       Записывает в Error.BlockIndex значение CompressedBlock->Key.BlockIndex
1740       Записывает в Error.ExpectedHash значение *CompressedBlock->SignatureHash
1741       Записывает в Error.ActualHash значение BlockHash
1744       Вызывает UE_LOGF(LogIoDispatcher, Warning, "Signature error detected in container '%ls' at block index '%d'", *Error.ContainerName, Error.BlockIndex)
1746       Вызывает check(BackendContext)
1747       Если (BackendContext->SignatureErrorDelegate.IsBound())
1749         Вызывает BackendContext->SignatureErrorDelegate.Broadcast(Error)
1754   Если (CompressedBlock->EncryptionKey.IsValid())
1756     Вызывает FAES::DecryptData(CompressedBuffer, CompressedBlock->RawSize, CompressedBlock->EncryptionKey)
1758   Объявляет — uint8* UncompressedBuffer;
1759   Если (CompressedBlock->CompressionMethod.IsNone())
1761     Записывает в UncompressedBuffer значение CompressedBuffer
1763   Иначе
1765     Если (CompressionContext->UncompressedBufferSize < CompressedBlock->UncompressedSize)
1767       Вызывает FMemory::Free(CompressionContext->UncompressedBuffer)
1768       Записывает в CompressionContext->UncompressedBuffer значение reinterpret_cast<uint8*>(FMemory::Malloc(CompressedBlock->UncompressedSize))
1769       Записывает в CompressionContext->UncompressedBufferSize значение CompressedBlock->UncompressedSize
1771     Записывает в UncompressedBuffer значение CompressionContext->UncompressedBuffer
1773     Объявляет — bool bFailed = !FCompression::UncompressMemory(CompressedBlock->CompressionMethod, UncompressedBuffer, int32(CompressedBlock->UncompressedSize), CompressedBuffer, int32(CompressedBlock->CompressedSize));
1774     Если (bFailed)
1776       Вызывает UE_LOGF(LogIoDispatcher, Warning, "Failed decompressing block")
1777       Записывает в CompressedBlock->bFailed значение true
1781   Перебор — for (FFileIoStoreBlockScatter& Scatter : CompressedBlock->ScatterList)
1783     Если (Scatter.Size)
1785       Вызывает check(Scatter.DstOffset + Scatter.Size <= Scatter.Request->GetBuffer().DataSize())
1786       Вызывает check(Scatter.SrcOffset + Scatter.Size <= CompressedBlock->UncompressedSize)
1787       Вызывает FMemory::Memcpy(Scatter.Request->GetBuffer().Data() + Scatter.DstOffset, UncompressedBuffer + Scatter.SrcOffset, Scatter.Size)
1792 Если (bIsAsync)
1794   Объявляет — FScopeLock Lock(&DecompressedBlocksCritical);
1795   Записывает в CompressedBlock->Next значение FirstDecompressedBlock
1796   Записывает в FirstDecompressedBlock значение CompressedBlock
```

<a id="sym-1509920"></a>

## FFileIoStore::CompleteDispatcherRequest

Source/Runtime/PakFile/Private/IoDispatcherFileBackend.cpp, строка 1800 · function

```
void FFileIoStore::CompleteDispatcherRequest(FFileIoStoreResolvedRequest * ResolvedRequest)
```

AST · строки 1800–1828

```
1802 Вызывает check(ResolvedRequest)
1803 Вызывает check(ResolvedRequest->DispatcherRequest)
1805 Вызывает ResolvedRequest->ContainerFile->RefCount.fetch_sub(1, std::memory_order_acq_rel)
1806 Объявляет — FIoRequestImpl* DispatcherRequest = ResolvedRequest->DispatcherRequest;
1807 Записывает в ResolvedRequest->DispatcherRequest значение nullptr
1808 Если (ResolvedRequest->bFailed)
1810   Вызывает DispatcherRequest->SetFailed()
1811   Вызывает TRACE_IOSTORE_BACKEND_REQUEST_FAILED(DispatcherRequest)
1813 Иначе
1815   Вызывает TRACE_IOSTORE_BACKEND_REQUEST_COMPLETED(DispatcherRequest, ResolvedRequest->GetResolvedSize())
1817 Записывает в DispatcherRequest->BackendData значение nullptr
1818 Если (!CompletedRequestsTail)
1820   Записывает в CompletedRequestsHead значение CompletedRequestsTail = DispatcherRequest
1822 Иначе
1824   Записывает в CompletedRequestsTail->NextRequest значение DispatcherRequest
1825   Записывает в CompletedRequestsTail значение DispatcherRequest
1827 Записывает в CompletedRequestsTail->NextRequest значение nullptr
```

<a id="sym-1509921"></a>

## FFileIoStore::FinalizeCompressedBlock

Source/Runtime/PakFile/Private/IoDispatcherFileBackend.cpp, строка 1830 · function

```
void FFileIoStore::FinalizeCompressedBlock(FFileIoStoreCompressedBlock * CompressedBlock)
```

AST · строки 1830–1877

```
1832 Вызывает Stats.OnDecompressComplete(CompressedBlock)
1834 Если (CompressedBlock->RawBlocks.Num() > 1)
1836   Вызывает check(CompressedBlock->CompressedDataBuffer || CompressedBlock->bCancelled || CompressedBlock->bFailed)
1837   Если (CompressedBlock->CompressedDataBuffer)
1839     Вызывает FMemory::Free(CompressedBlock->CompressedDataBuffer)
1842 Иначе
1844   Объявляет — FFileIoStoreReadRequest* RawBlock = CompressedBlock->RawBlocks[0];
1845   Вызывает check(RawBlock->BufferRefCount > 0)
1846   Если (--RawBlock->BufferRefCount == 0)
1848     Вызывает check(RawBlock->Buffer || RawBlock->bCancelled || RawBlock->bFailed)
1849     Если (RawBlock->Buffer)
1851       Вызывает FreeBuffer(*RawBlock->Buffer)
1852       Записывает в RawBlock->Buffer значение nullptr
1856 Вызывает check(CompressedBlock->CompressionContext || CompressedBlock->bCancelled || CompressedBlock->bFailed)
1857 Если (CompressedBlock->CompressionContext)
1859   Вызывает FreeCompressionContext(CompressedBlock->CompressionContext)
1861 Цикл — for (int32 ScatterIndex = 0, ScatterCount = CompressedBlock->ScatterList.Num(); ScatterIndex < ScatterCount; ++ScatterIndex)
1863   Объявляет — FFileIoStoreBlockScatter& Scatter = CompressedBlock->ScatterList[ScatterIndex];
1864   Вызывает Stats.OnBytesScattered(Scatter.Size)
1865   Обновляет Scatter.Request->bFailed операцией |= с CompressedBlock->bFailed
1866   Вызывает check(!CompressedBlock->bCancelled || !Scatter.Request->DispatcherRequest || Scatter.Request->DispatcherRequest->IsCancelled())
1867   Вызывает check(Scatter.Request->UnfinishedReadsCount > 0)
1868   Если (--Scatter.Request->UnfinishedReadsCount == 0)
1870     Если (!Scatter.Request->bCancelled)
1872       Вызывает CompleteDispatcherRequest(Scatter.Request)
1874     Вызывает RequestTracker.ReleaseIoRequestReferences(*Scatter.Request)
```

<a id="sym-1509922"></a>

## FileIoStoreImpl::HasActiveScatterTasks

Source/Runtime/PakFile/Private/IoDispatcherFileBackend.cpp, строка 1883 · function

```
bool FileIoStoreImpl::HasActiveScatterTasks()
```

AST · строки 1883–1886

```
1885 Возвращает ActiveScatterTasks.load(std::memory_order_relaxed) > 0
```

<a id="sym-1509923"></a>

## FileIoStoreImpl::IsSchedulerOversubscribed

Source/Runtime/PakFile/Private/IoDispatcherFileBackend.cpp, строка 1888 · function

```
bool FileIoStoreImpl::IsSchedulerOversubscribed(UE::Tasks::ETaskPriority TaskPriority)
```

AST · строки 1888–1891

```
1890 Возвращает LowLevelTasks::FScheduler::Get().IsOversubscriptionLimitReached(TaskPriority)
```

<a id="sym-1509924"></a>

## FFileIoStore::GetCompletedIoRequests

Source/Runtime/PakFile/Private/IoDispatcherFileBackend.cpp, строка 1894 · function

```
FIoRequestImpl * FFileIoStore::GetCompletedIoRequests()
```

AST · строки 1894–2120

```
1896 Вызывает LLM_SCOPE_BYNAME(TEXT("FileSystem/FileIoStore"))
1899 Если (!bIsMultithreaded)
1901   Цикл с условием — while (PlatformImpl->StartRequests(RequestQueue))
1901     Операция — ;
1904 Объявляет — FFileIoStoreReadRequestList CompletedRequests;
1905 Вызывает PlatformImpl->GetCompletedRequests(CompletedRequests)
1906 Вызывает Stats.OnReadRequestsCompleted(CompletedRequests)
1907 Цикл — for (auto It = CompletedRequests.Steal(); It; ++It)
1909   Объявляет — FFileIoStoreReadRequest* CompletedRequest = *It;
1911   Вызывает check(CompletedRequest->QueueStatus == FFileIoStoreReadRequest::QueueStatus_Started)
1912   Записывает в CompletedRequest->QueueStatus значение FFileIoStoreReadRequest::QueueStatus_Completed
1913   Объявляет — int32 PreviousStartedReadRequestsCount = CompletedRequest->ContainerFilePartition->StartedReadRequestsCount.fetch_sub(1, std::memory_order_release);
1914   Вызывает check(PreviousStartedReadRequestsCount >= 1)
1916   Если (!CompletedRequest->ImmediateScatter.Request)
1918     Вызывает check(CompletedRequest->Buffer || CompletedRequest->bCancelled || CompletedRequest->bFailed)
1919     Вызывает RequestTracker.RemoveRawBlock(CompletedRequest)
1922     Перебор — for (FFileIoStoreCompressedBlock* CompressedBlock : CompletedRequest->CompressedBlocks)
1924       Обновляет CompressedBlock->bFailed операцией |= с CompletedRequest->bFailed
1925       Обновляет CompressedBlock->bCancelled операцией |= с CompletedRequest->bCancelled
1926       Если (CompressedBlock->RawBlocks.Num() > 1)
1929         Если (!(CompressedBlock->bCancelled | CompressedBlock->bFailed))
1931           Вызывает check(CompletedRequest->Buffer)
1932           Если (!CompressedBlock->CompressedDataBuffer)
1934             Записывает в CompressedBlock->CompressedDataBuffer значение reinterpret_cast<uint8*>(FMemory::Malloc(CompressedBlock->RawSize))
1937           Объявляет — uint8* Src = CompletedRequest->Buffer->Memory;
1938           Объявляет — uint8* Dst = CompressedBlock->CompressedDataBuffer;
1939           Объявляет — uint64 CopySize = CompletedRequest->Size;
1940           Объявляет — int64 CompletedBlockOffsetInBuffer = int64(CompletedRequest->Offset) - int64(CompressedBlock->RawOffset);
1941           Если (CompletedBlockOffsetInBuffer < 0)
1943             Обновляет Src операцией -= с CompletedBlockOffsetInBuffer
1944             Обновляет CopySize операцией += с CompletedBlockOffsetInBuffer
1946           Иначе
1948             Обновляет Dst операцией += с CompletedBlockOffsetInBuffer
1950           Объявляет — uint64 CompressedBlockRawEndOffset = CompressedBlock->RawOffset + CompressedBlock->RawSize;
1951           Объявляет — uint64 CompletedBlockEndOffset = CompletedRequest->Offset + CompletedRequest->Size;
1952           Если (CompletedBlockEndOffset > CompressedBlockRawEndOffset)
1954             Обновляет CopySize операцией -= с CompletedBlockEndOffset - CompressedBlockRawEndOffset
1956           Вызывает FMemory::Memcpy(Dst, Src, CopySize)
1958         Вызывает check(CompletedRequest->BufferRefCount > 0)
1959         Если (--CompletedRequest->BufferRefCount == 0)
1961           Если (CompletedRequest->Buffer)
1963             Вызывает FreeBuffer(*CompletedRequest->Buffer)
1964             Записывает в CompletedRequest->Buffer значение nullptr
1969       Вызывает check(CompressedBlock->UnfinishedRawBlocksCount > 0)
1970       Если (--CompressedBlock->UnfinishedRawBlocksCount == 0)
1972         Вызывает Stats.OnDecompressQueued(CompressedBlock)
1973         Вызывает RequestTracker.RemoveCompressedBlock(CompressedBlock)
1974         Если (!ReadyForDecompressionTail)
1976           Записывает в ReadyForDecompressionHead значение ReadyForDecompressionTail = CompressedBlock
1978         Иначе
1980           Записывает в ReadyForDecompressionTail->Next значение CompressedBlock
1981           Записывает в ReadyForDecompressionTail значение CompressedBlock
1983         Записывает в CompressedBlock->Next значение nullptr
1987   Иначе
1989     Вызывает check(!CompletedRequest->Buffer)
1990     Вызывает Stats.OnBytesScattered(CompletedRequest->ImmediateScatter.Size)
1991     Объявляет — FFileIoStoreResolvedRequest* CompletedResolvedRequest = CompletedRequest->ImmediateScatter.Request;
1992     Обновляет CompletedResolvedRequest->bFailed операцией |= с CompletedRequest->bFailed
1993     Вызывает check(!CompletedRequest->bCancelled || !CompletedResolvedRequest->DispatcherRequest || CompletedResolvedRequest->DispatcherRequest->IsCancelled())
1994     Вызывает check(CompletedResolvedRequest->UnfinishedReadsCount > 0)
1995     Если (--CompletedResolvedRequest->UnfinishedReadsCount == 0)
1997       Если (!CompletedResolvedRequest->bCancelled)
1999         Вызывает CompleteDispatcherRequest(CompletedResolvedRequest)
2001       Вызывает RequestTracker.ReleaseIoRequestReferences(*CompletedResolvedRequest)
2006 Объявляет — FFileIoStoreCompressedBlock* BlockToReap;
2008 Объявляет — FScopeLock Lock(&DecompressedBlocksCritical);
2009 Записывает в BlockToReap значение FirstDecompressedBlock
2010 Записывает в FirstDecompressedBlock значение nullptr
2013 Цикл с условием — while (BlockToReap)
2015   Объявляет — FFileIoStoreCompressedBlock* Next = BlockToReap->Next;
2016   Вызывает FinalizeCompressedBlock(BlockToReap)
2017   Записывает в BlockToReap значение Next
2021 Объявляет — UE::Tasks::FTask* DecompressionTask;
2022 Цикл с условием — while ((DecompressionTask = DecompressionTasks.Peek()) != nullptr && DecompressionTask->IsCompleted())
2024   Вызывает DecompressionTasks.Dequeue()
2028 Если (GIoDispatcherCanDecompressOnStarvation && !FileIoStoreImpl::HasActiveScatterTasks() && (DecompressionTask = DecompressionTasks.Peek()) != nullptr)
2030   Если (FileIoStoreImpl::IsSchedulerOversubscribed(DecompressionTask->GetPriority()))
2033     Вызывает DecompressionTask->TryRetractAndExecute()
2035     Вызывает DecompressionTasks.Dequeue()
2039 Объявляет — FFileIoStoreCompressedBlock* BlockToDecompress = ReadyForDecompressionHead;
2040 Цикл с условием — while (BlockToDecompress)
2042   Объявляет — FFileIoStoreCompressedBlock* Next = BlockToDecompress->Next;
2043   Если (BlockToDecompress->bFailed | BlockToDecompress->bCancelled)
2045     Вызывает FinalizeCompressedBlock(BlockToDecompress)
2046     Записывает в BlockToDecompress значение Next
2047     Переходит к следующей итерации — continue;
2050   Записывает в BlockToDecompress->CompressionContext значение AllocCompressionContext()
2051   Если (!BlockToDecompress->CompressionContext)
2053     Выходит из ближайшего цикла или switch — break;
2056   Перебор — for (const FFileIoStoreBlockScatter& Scatter : BlockToDecompress->ScatterList)
2058     Если (Scatter.Size)
2060       Объявляет — FIoRequestImpl* DispatcherRequest = Scatter.Request->DispatcherRequest;
2061       Вызывает check(DispatcherRequest)
2062       Если (!DispatcherRequest->HasBuffer())
2064         Вызывает DispatcherRequest->CreateBuffer(Scatter.Request->ResolvedSize)
2069   Объявляет — const UE::Tasks::ETaskPriority IoDispatcherTaskPriority = EnumHasAnyFlags(CPrio_IoDispatcherTaskPriority.Get(), ENamedThreads::BackgroundThreadPriority) ? UE::Tasks::ETaskPriority::BackgroundNormal : UE::Tasks::ETaskPriority::Normal;
2075   Объявляет — const bool bScatterAsync = bIsMultithreaded && GIoDispatcherForceSynchronousScatter == 0 && (!BlockToDecompress->CompressionMethod.IsNone() || BlockToDecompress->EncryptionKey.IsValid() || BlockToDecompress->SignatureHash) && // If we're already oversubscribed, we might not receive any further event to wake us and // allow us to process our queue. In that case we simply run decompression locally. !FileIoStoreImpl::IsSchedulerOversubscribed(IoDispatcherTaskPriority);
2083   Если (bScatterAsync)
2085     Вызывает DecompressionTasks.Enqueue( UE::Tasks::Launch( TEXT("ScatterBlockDecompressionTask"), [this, BlockToDecompress] { FileIoStoreImpl::ActiveScatterTasks++; ScatterBlock(BlockToDecompress, true); FileIoStoreImpl::ActiveScatterTasks--; // Important that the notification goes after the decrement of the active scatter tasks // otherwise we could end up missing an event and deadlock. BackendContext->WakeUpDispatcherThreadDelegate.Execute(); }, IoDispatcherTaskPriority ) )
2102   Иначе
2104     Вызывает ScatterBlock(BlockToDecompress, false)
2105     Вызывает FinalizeCompressedBlock(BlockToDecompress)
2107   Записывает в BlockToDecompress значение Next
2109 Записывает в ReadyForDecompressionHead значение BlockToDecompress
2110 Если (!ReadyForDecompressionHead)
2112   Записывает в ReadyForDecompressionTail значение nullptr
2115 Вызывает IoStoreReadersToUnload.TryUnload()
2117 Объявляет — FIoRequestImpl* Result = CompletedRequestsHead;
2118 Записывает в CompletedRequestsHead значение CompletedRequestsTail = nullptr
2119 Возвращает Result
```

<a id="sym-1509925"></a>

## FFileIoStore::GetCompletedIoRequests::__anon944247250802

Source/Runtime/PakFile/Private/IoDispatcherFileBackend.cpp, строка 2089 · function

```
FFileIoStore::GetCompletedIoRequests::__anon944247250802
```

Лямбда AST · строки 2089–2097

```
2088 Захват лямбды — [this, BlockToDecompress]
2090 Операция — FileIoStoreImpl::ActiveScatterTasks++
2091 Вызывает ScatterBlock(BlockToDecompress, true)
2092 Операция — FileIoStoreImpl::ActiveScatterTasks--
2096 Вызывает BackendContext->WakeUpDispatcherThreadDelegate.Execute()
```

<a id="sym-1509926"></a>

## FFileIoStore::OpenMapped

Source/Runtime/PakFile/Private/IoDispatcherFileBackend.cpp, строка 2122 · function

```
TIoStatusOr<FIoMappedRegion> FFileIoStore::OpenMapped(const FIoChunkId & ChunkId,const FIoReadOptions & Options)
```

AST с фрагментами · строки 2122–2172

```
2124 Если (!FPlatformProperties::SupportsMemoryMappedFiles())
2126   Возвращает FIoStatus(EIoErrorCode::Unknown, TEXT("Platform does not support memory mapped files"))
2129 Если (Options.GetTargetVa() != nullptr)
2131   Возвращает FIoStatus(EIoErrorCode::InvalidParameter, TEXT("Invalid read options"))
2134 Объявляет — FReadScopeLock _(IoStoreReadersLock);
2135 Перебор — for (TUniquePtr<FFileIoStoreReader>& Reader : IoStoreReaders)
2137   Если (const FIoOffsetAndLength* OffsetAndLength = Reader->Resolve(ChunkId))
2139     Объявляет — uint64 ResolvedOffset = OffsetAndLength->GetOffset();
2140     Объявляет — uint64 ResolvedSize = FMath::Min(Options.GetSize(), OffsetAndLength->GetLength());
2142     Объявляет — const FFileIoStoreContainerFile* ContainerFile = Reader->GetContainerFile();
2144     Объявляет — int32 BlockIndex = int32(ResolvedOffset / ContainerFile->CompressionBlockSize);
2145     Объявляет — const FIoStoreTocCompressedBlockEntry& CompressionBlockEntry = ContainerFile->CompressionBlocks[BlockIndex];
2146     Объявляет — const int64 BlockOffset = (int64)CompressionBlockEntry.GetOffset();
2150     Объявляет — TUniquePtr<IMappedFileHandle> MappedFileHandle = Reader->GetMappedContainerFileHandle(BlockOffset);
2151     Объявляет — const int64 MappingOffset = BlockOffset + Options.GetOffset();
2152     Объявляет — IMappedFileRegion* MappedFileRegion = MappedFileHandle->MapRegion(MappingOffset, ResolvedSize);
2153     Если (MappedFileRegion != nullptr)
2159       Возвращает FIoMappedRegion{ MappedFileHandle.Release(), MappedFileRegion }
2161     Иначе
2163       Объявляет — const FString& FilePath = Reader->GetContainerFile()->FilePath;
2164       Вызывает UE_LOG(LogIoDispatcher, Error, TEXT("MapRegion failed on: %s (0x%016" INT64_x_FMT ", size: %" UINT64_FMT ")"), *FilePath, MappingOffset, ResolvedSize)
2165       Возвращает FIoStatus(EIoErrorCode::ReadError)
2171 Возвращает FIoStatus(EIoErrorCode::NotFound)
```

<a id="sym-1509927"></a>

## FFileIoStore::GetName

Source/Runtime/PakFile/Private/IoDispatcherFileBackend.cpp, строка 2174 · function

```
const TCHAR * FFileIoStore::GetName() const
```

Возвращает результат TEXT с аргументами "PakFile". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2174–2177

```
2176 Возвращает TEXT("PakFile")
```

<a id="sym-1509928"></a>

## FFileIoStore::ReopenAllFileHandles

Source/Runtime/PakFile/Private/IoDispatcherFileBackend.cpp, строка 2179 · function

```
void FFileIoStore::ReopenAllFileHandles()
```

AST · строки 2179–2187

```
2181 Вызывает UE_CLOGF(RequestTracker.GetLiveReadRequestsCount(), LogIoDispatcher, Warning, "Calling ReopenAllFileHandles with read requests in flight")
2182 Объявляет — FWriteScopeLock _(IoStoreReadersLock);
2183 Перебор — for (const TUniquePtr<FFileIoStoreReader>& Reader : IoStoreReaders)
2185   Вызывает Reader->ReopenAllFileHandles()
```

<a id="sym-1509929"></a>

## FFileIoStore::OnNewPendingRequestsAdded

Source/Runtime/PakFile/Private/IoDispatcherFileBackend.cpp, строка 2189 · function

```
void FFileIoStore::OnNewPendingRequestsAdded()
```

AST · строки 2189–2195

```
2191 Если (bIsMultithreaded)
2193   Вызывает PlatformImpl->ServiceNotify()
```

<a id="sym-1509930"></a>

## FFileIoStore::ReadBlocks

Source/Runtime/PakFile/Private/IoDispatcherFileBackend.cpp, строка 2197 · function

```
void FFileIoStore::ReadBlocks(FFileIoStoreResolvedRequest & ResolvedRequest)
```

AST · строки 2197–2299

```
2203 Объявляет — FFileIoStoreContainerFile* ContainerFile = ResolvedRequest.GetContainerFile();
2204 Объявляет — const uint64 CompressionBlockSize = ContainerFile->CompressionBlockSize;
2205 Объявляет — const uint64 RequestEndOffset = ResolvedRequest.ResolvedOffset + ResolvedRequest.ResolvedSize;
2206 Объявляет — int32 RequestBeginBlockIndex = int32(ResolvedRequest.ResolvedOffset / CompressionBlockSize);
2207 Объявляет — int32 RequestEndBlockIndex = int32((RequestEndOffset - 1) / CompressionBlockSize);
2209 Объявляет — FFileIoStoreReadRequestList NewBlocks;
2211 Объявляет — uint64 RequestStartOffsetInBlock = ResolvedRequest.ResolvedOffset - RequestBeginBlockIndex * CompressionBlockSize;
2212 Объявляет — uint64 RequestRemainingBytes = ResolvedRequest.ResolvedSize;
2213 Объявляет — uint64 OffsetInRequest = 0;
2214 Цикл — for (int32 CompressedBlockIndex = RequestBeginBlockIndex; CompressedBlockIndex <= RequestEndBlockIndex; ++CompressedBlockIndex)
2216   Объявляет — FFileIoStoreBlockKey CompressedBlockKey;
2217   Записывает в CompressedBlockKey.FileIndex значение ContainerFile->ContainerInstanceId
2218   Записывает в CompressedBlockKey.BlockIndex значение CompressedBlockIndex
2219   Объявляет — bool bCompressedBlockWasAdded;
2220   Объявляет — FFileIoStoreCompressedBlock* CompressedBlock = RequestTracker.FindOrAddCompressedBlock(CompressedBlockKey, bCompressedBlockWasAdded);
2221   Вызывает check(CompressedBlock)
2222   Вызывает check(!CompressedBlock->bCancelled)
2223   Если (bCompressedBlockWasAdded)
2225     Записывает в CompressedBlock->EncryptionKey значение ContainerFile->EncryptionKey
2226     Объявляет — const FIoStoreTocCompressedBlockEntry& CompressionBlockEntry = ContainerFile->CompressionBlocks[CompressedBlockIndex];
2227     Записывает в CompressedBlock->UncompressedSize значение CompressionBlockEntry.GetUncompressedSize()
2228     Записывает в CompressedBlock->CompressedSize значение CompressionBlockEntry.GetCompressedSize()
2229     Записывает в CompressedBlock->CompressionMethod значение ContainerFile->CompressionMethods[CompressionBlockEntry.GetCompressionMethodIndex()]
2230     Если (EnumHasAnyFlags(ContainerFile->ContainerFlags, EIoContainerFlags::Signed))
2232       Вызывает check(!ContainerFile->BlockSignatureTable.IsEmpty())
2233       Записывает в CompressedBlock->BlockSignatureTable значение ContainerFile->BlockSignatureTable
2234       Записывает в CompressedBlock->SignatureHash значение &ContainerFile->BlockSignatureTable[CompressedBlockIndex]
2236     Записывает в CompressedBlock->RawSize значение Align(CompressionBlockEntry.GetCompressedSize(), FAES::AESBlockSize)
2238     Объявляет — int32 PartitionIndex = int32(CompressionBlockEntry.GetOffset() / ContainerFile->PartitionSize);
2239     Объявляет — FFileIoStoreContainerFilePartition& Partition = ContainerFile->Partitions[PartitionIndex];
2240     Объявляет — uint64 PartitionRawOffset = CompressionBlockEntry.GetOffset() % ContainerFile->PartitionSize;
2241     Записывает в CompressedBlock->RawOffset значение PartitionRawOffset
2242     Объявляет — const uint32 RawBeginBlockIndex = uint32(PartitionRawOffset / ReadBufferSize);
2243     Объявляет — const uint32 RawEndBlockIndex = uint32((PartitionRawOffset + CompressedBlock->RawSize - 1) / ReadBufferSize);
2244     Объявляет — const uint32 RawBlockCount = RawEndBlockIndex - RawBeginBlockIndex + 1;
2245     Вызывает check(RawBlockCount > 0)
2246     Цикл — for (uint32 RawBlockIndex = RawBeginBlockIndex; RawBlockIndex <= RawEndBlockIndex; ++RawBlockIndex)
2248       Объявляет — FFileIoStoreBlockKey RawBlockKey;
2249       Записывает в RawBlockKey.BlockIndex значение RawBlockIndex
2250       Записывает в RawBlockKey.FileIndex значение Partition.ContainerFileIndex
2252       Объявляет — bool bRawBlockWasAdded;
2253       Объявляет — FFileIoStoreReadRequest* RawBlock = RequestTracker.FindOrAddRawBlock(RawBlockKey, bRawBlockWasAdded);
2254       Вызывает check(RawBlock)
2255       Вызывает check(!RawBlock->bCancelled)
2256       Если (bRawBlockWasAdded)
2258         Записывает в RawBlock->Priority значение ResolvedRequest.GetPriority()
2259         Записывает в RawBlock->ContainerFilePartition значение &Partition
2260         Записывает в RawBlock->Offset значение RawBlockIndex * ReadBufferSize
2261         Объявляет — uint64 ReadSize = FMath::Min(Partition.FileSize, RawBlock->Offset + ReadBufferSize) - RawBlock->Offset;
2262         Записывает в RawBlock->Size значение ReadSize
2263         Вызывает NewBlocks.Add(RawBlock)
2265       Обновляет RawBlock->BytesUsed операцией += с uint32(FMath::Min(CompressedBlock->RawOffset + CompressedBlock->RawSize, RawBlock->Offset + RawBlock->Size) - FMath::Max(CompressedBlock->RawOffset, RawBlock->Offset))
2268       Вызывает CompressedBlock->RawBlocks.Add(RawBlock)
2269       Операция — ++CompressedBlock->UnfinishedRawBlocksCount
2270       Операция — ++CompressedBlock->RefCount
2271       Вызывает RawBlock->CompressedBlocks.Add(CompressedBlock)
2272       Операция — ++RawBlock->BufferRefCount
2275   Вызывает check(CompressedBlock->UncompressedSize > RequestStartOffsetInBlock)
2276   Объявляет — uint64 RequestSizeInBlock = FMath::Min<uint64>(CompressedBlock->UncompressedSize - RequestStartOffsetInBlock, RequestRemainingBytes);
2277   Вызывает check(OffsetInRequest + RequestSizeInBlock <= ResolvedRequest.ResolvedSize)
2278   Вызывает check(RequestStartOffsetInBlock + RequestSizeInBlock <= CompressedBlock->UncompressedSize)
2280   Объявляет — FFileIoStoreBlockScatter& Scatter = CompressedBlock->ScatterList.AddDefaulted_GetRef();
2281   Записывает в Scatter.Request значение &ResolvedRequest
2282   Записывает в Scatter.DstOffset значение OffsetInRequest
2283   Записывает в Scatter.SrcOffset значение RequestStartOffsetInBlock
2284   Записывает в Scatter.Size значение RequestSizeInBlock
2286   Обновляет RequestRemainingBytes операцией -= с RequestSizeInBlock
2287   Обновляет OffsetInRequest операцией += с RequestSizeInBlock
2288   Записывает в RequestStartOffsetInBlock значение 0
2290   Вызывает RequestTracker.AddReadRequestsToResolvedRequest(CompressedBlock, ResolvedRequest)
2293 Если (!NewBlocks.IsEmpty())
2295   Вызывает Stats.OnReadRequestsQueued(NewBlocks)
2296   Вызывает RequestQueue.Push(NewBlocks)
2297   Вызывает OnNewPendingRequestsAdded()
```

<a id="sym-1509931"></a>

## FFileIoStore::FreeBuffer

Source/Runtime/PakFile/Private/IoDispatcherFileBackend.cpp, строка 2301 · function

```
void FFileIoStore::FreeBuffer(FFileIoStoreBuffer & Buffer)
```

AST · строки 2301–2305

```
2303 Вызывает BufferAllocator.FreeBuffer(&Buffer)
2304 Вызывает PlatformImpl->ServiceNotify()
```

<a id="sym-1509932"></a>

## FFileIoStore::AllocCompressionContext

Source/Runtime/PakFile/Private/IoDispatcherFileBackend.cpp, строка 2307 · function

```
FFileIoStoreCompressionContext * FFileIoStore::AllocCompressionContext()
```

AST · строки 2307–2315

```
2309 Объявляет — FFileIoStoreCompressionContext* Result = FirstFreeCompressionContext;
2310 Если (Result)
2312   Записывает в FirstFreeCompressionContext значение FirstFreeCompressionContext->Next
2314 Возвращает Result
```

<a id="sym-1509933"></a>

## FFileIoStore::FreeCompressionContext

Source/Runtime/PakFile/Private/IoDispatcherFileBackend.cpp, строка 2317 · function

```
void FFileIoStore::FreeCompressionContext(FFileIoStoreCompressionContext * CompressionContext)
```

AST · строки 2317–2321

```
2319 Записывает в CompressionContext->Next значение FirstFreeCompressionContext
2320 Записывает в FirstFreeCompressionContext значение CompressionContext
```

<a id="sym-1509934"></a>

## FFileIoStore::Init

Source/Runtime/PakFile/Private/IoDispatcherFileBackend.cpp, строка 2323 · function

```
bool FFileIoStore::Init()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 2323–2326

```
2325 Возвращает true
```

<a id="sym-1509935"></a>

## FFileIoStore::Stop

Source/Runtime/PakFile/Private/IoDispatcherFileBackend.cpp, строка 2328 · function

```
void FFileIoStore::Stop()
```

AST · строки 2328–2332

```
2330 Записывает в bStopRequested значение true
2331 Вызывает PlatformImpl->ServiceNotify()
```

<a id="sym-1509936"></a>

## FFileIoStore::Run

Source/Runtime/PakFile/Private/IoDispatcherFileBackend.cpp, строка 2334 · function

```
uint32 FFileIoStore::Run()
```

AST · строки 2334–2344

```
2336 Цикл с условием — while (!bStopRequested)
2338   Если (!PlatformImpl->StartRequests(RequestQueue))
2340     Вызывает PlatformImpl->ServiceWait()
2343 Возвращает 0
```

<a id="sym-1509937"></a>

## CreateIoDispatcherFileBackend

Source/Runtime/PakFile/Private/IoDispatcherFileBackend.cpp, строка 2346 · function

```
TSharedRef<FFileIoStore> CreateIoDispatcherFileBackend()
```

AST · строки 2346–2385

```
2348 Объявляет — bool bCheckForPlatformImplementation = true;
2349 Если (!FGenericPlatformProcess::SupportsMultithreading())
2351   Записывает в bCheckForPlatformImplementation значение false
2353 Ветка препроцессора — #if !UE_BUILD_SHIPPING
2354   Если (FParse::Param(FCommandLine::Get(), TEXT("forcegenericio")))
2356     Записывает в bCheckForPlatformImplementation значение false
2360 Если (bCheckForPlatformImplementation)
2362   Если (FModuleManager::Get().ModuleExists(ANSI_TO_TCHAR(PLATFORM_IODISPATCHER_MODULE)))
2364     Объявляет — IPlatformFileIoStoreModule* PlatformModule = FModuleManager::LoadModulePtr<IPlatformFileIoStoreModule>(ANSI_TO_TCHAR(PLATFORM_IODISPATCHER_MODULE));
2365     Если (PlatformModule)
2367       Объявляет — TUniquePtr<IPlatformFileIoStore> PlatformImpl = PlatformModule->CreatePlatformFileIoStore();
2368       Если (PlatformImpl.IsValid())
2370         Возвращает MakeShared<FFileIoStore>(MoveTemp(PlatformImpl))
2374   Ветка препроцессора — #if PLATFORM_IMPLEMENTS_IO
2376     Объявляет — TUniquePtr<IPlatformFileIoStore> PlatformImpl = CreatePlatformFileIoStore();
2377     Если (PlatformImpl.IsValid())
2379       Возвращает MakeShared<FFileIoStore>(MoveTemp(PlatformImpl))
2384 Возвращает MakeShared<FFileIoStore>(MakeUnique<FGenericFileIoStoreImpl>())
```

<a id="sym-1509938"></a>

## FFileIoStore::GetThreadId

Source/Runtime/PakFile/Private/IoDispatcherFileBackend.cpp, строка 2387 · function

```
uint32 FFileIoStore::GetThreadId() const
```

AST · строки 2387–2390

```
2389 Возвращает Thread ? Thread->GetThreadID() : 0
```

<a id="sym-1509939"></a>

## FFileIoStoreStats::FFileIoStoreStats

Source/Runtime/PakFile/Private/IoDispatcherFileBackend.cpp, строка 2394 · function

```
FFileIoStoreStats::FFileIoStoreStats()
```

AST · строки 2394–2396

```
2395 Пустое тело функции.
```

<a id="sym-1509940"></a>

## FFileIoStoreStats::~FFileIoStoreStats

Source/Runtime/PakFile/Private/IoDispatcherFileBackend.cpp, строка 2398 · function

```
FFileIoStoreStats::~FFileIoStoreStats()
```

AST · строки 2398–2400

```
2399 Пустое тело функции.
```

<a id="sym-1509941"></a>

## FFileIoStoreStats::OnReadRequestsQueued

Source/Runtime/PakFile/Private/IoDispatcherFileBackend.cpp, строка 2402 · function

```
void FFileIoStoreStats::OnReadRequestsQueued(const FFileIoStoreReadRequestList & Requests)
```

Внешние ветви препроцессора по исходному тексту

```
#if UE_FILEIOSTORE_STATS_ENABLED
```

AST · строки 2402–2413

```
2404 Объявляет — uint64 TotalBytes = 0;
2405 Объявляет — int32 NumReads = 0;
2406 Перебор — for (const FFileIoStoreReadRequest* Request : Requests)
2408   Операция — ++NumReads
2409   Обновляет TotalBytes операцией += с Request->Size
2412 Вызывает Stats.OnReadRequestsQueued(TotalBytes, NumReads)
```

<a id="sym-1509942"></a>

## FFileIoStoreStats::OnFilesystemReadStarted

Source/Runtime/PakFile/Private/IoDispatcherFileBackend.cpp, строка 2415 · function

```
void FFileIoStoreStats::OnFilesystemReadStarted(const FFileIoStoreReadRequest * Request)
```

Внешние ветви препроцессора по исходному тексту

```
#if UE_FILEIOSTORE_STATS_ENABLED
```

AST · строки 2415–2418

```
2417 Вызывает Stats.OnFilesystemReadStarted(uint64(Request->ContainerFilePartition), Request->Offset, Request->Size)
```

<a id="sym-1509943"></a>

## FFileIoStoreStats::OnFilesystemReadsStarted

Source/Runtime/PakFile/Private/IoDispatcherFileBackend.cpp, строка 2420 · function

```
void FFileIoStoreStats::OnFilesystemReadsStarted(const FFileIoStoreReadRequestList & Requests)
```

Внешние ветви препроцессора по исходному тексту

```
#if UE_FILEIOSTORE_STATS_ENABLED
```

AST · строки 2420–2426

```
2422 Перебор — for (const FFileIoStoreReadRequest* Request : Requests)
2424   Вызывает Stats.OnFilesystemReadStarted(uint64(Request->ContainerFilePartition), Request->Offset, Request->Size)
```

<a id="sym-1509944"></a>

## FFileIoStoreStats::OnFilesystemReadCompleted

Source/Runtime/PakFile/Private/IoDispatcherFileBackend.cpp, строка 2428 · function

```
void FFileIoStoreStats::OnFilesystemReadCompleted(const FFileIoStoreReadRequest * CompletedRequest)
```

AST · строки 2428–2431

```
2430 Вызывает Stats.OnFilesystemReadCompleted(uint64(CompletedRequest->ContainerFilePartition), CompletedRequest->Offset, CompletedRequest->Size)
```

<a id="sym-1509945"></a>

## FFileIoStoreStats::OnFilesystemReadsCompleted

Source/Runtime/PakFile/Private/IoDispatcherFileBackend.cpp, строка 2433 · function

```
void FFileIoStoreStats::OnFilesystemReadsCompleted(const FFileIoStoreReadRequestList & CompletedRequests)
```

Внешние ветви препроцессора по исходному тексту

```
#if UE_FILEIOSTORE_STATS_ENABLED
```

AST · строки 2433–2439

```
2435 Перебор — for (const FFileIoStoreReadRequest* Request : CompletedRequests)
2437   Вызывает Stats.OnFilesystemReadCompleted(uint64(Request->ContainerFilePartition), Request->Offset, Request->Size)
```

<a id="sym-1509946"></a>

## FFileIoStoreStats::OnReadRequestsCompleted

Source/Runtime/PakFile/Private/IoDispatcherFileBackend.cpp, строка 2441 · function

```
void FFileIoStoreStats::OnReadRequestsCompleted(const FFileIoStoreReadRequestList & CompletedRequests)
```

AST · строки 2441–2451

```
2443 Объявляет — int64 TotalBytes = 0;
2444 Объявляет — int32 NumReads = 0;
2445 Перебор — for (const FFileIoStoreReadRequest* Request : CompletedRequests)
2447   Операция — ++NumReads
2448   Обновляет TotalBytes операцией += с Request->Size
2450 Вызывает Stats.OnReadRequestsCompleted(TotalBytes, NumReads)
```

<a id="sym-1509947"></a>

## FFileIoStoreStats::OnDecompressQueued

Source/Runtime/PakFile/Private/IoDispatcherFileBackend.cpp, строка 2453 · function

```
void FFileIoStoreStats::OnDecompressQueued(const FFileIoStoreCompressedBlock * CompressedBlock)
```

Внешние ветви препроцессора по исходному тексту

```
#if UE_FILEIOSTORE_STATS_ENABLED
```

Передаёт управление Stats.OnDecompressQueued с аргументами CompressedBlock->CompressedSize, CompressedBlock->UncompressedSize. Сам вызов записан как отдельная инструкция.

AST · строки 2453–2456

```
2455 Вызывает Stats.OnDecompressQueued(CompressedBlock->CompressedSize, CompressedBlock->UncompressedSize)
```

<a id="sym-1509948"></a>

## FFileIoStoreStats::OnDecompressComplete

Source/Runtime/PakFile/Private/IoDispatcherFileBackend.cpp, строка 2458 · function

```
void FFileIoStoreStats::OnDecompressComplete(const FFileIoStoreCompressedBlock * CompressedBlock)
```

Внешние ветви препроцессора по исходному тексту

```
#if UE_FILEIOSTORE_STATS_ENABLED
```

Передаёт управление Stats.OnDecompressComplete с аргументами CompressedBlock->CompressedSize, CompressedBlock->UncompressedSize. Сам вызов записан как отдельная инструкция.

AST · строки 2458–2461

```
2460 Вызывает Stats.OnDecompressComplete(CompressedBlock->CompressedSize, CompressedBlock->UncompressedSize)
```

<a id="sym-1509949"></a>

## FFileIoStoreStats::OnBytesScattered

Source/Runtime/PakFile/Private/IoDispatcherFileBackend.cpp, строка 2463 · function

```
void FFileIoStoreStats::OnBytesScattered(int64 NumBytes)
```

Передаёт управление Stats.OnBytesScattered с аргументами NumBytes. Сам вызов записан как отдельная инструкция.

AST · строки 2463–2466

```
2465 Вызывает Stats.OnBytesScattered(NumBytes)
```

<a id="sym-1509950"></a>

## FFileIoStoreStats::OnBlockCacheStore

Source/Runtime/PakFile/Private/IoDispatcherFileBackend.cpp, строка 2468 · function

```
void FFileIoStoreStats::OnBlockCacheStore(uint64 NumBytes)
```

Внешние ветви препроцессора по исходному тексту

```
#if UE_FILEIOSTORE_STATS_ENABLED
```

Передаёт управление Stats.OnBlockCacheStore с аргументами NumBytes. Сам вызов записан как отдельная инструкция.

AST · строки 2468–2471

```
2470 Вызывает Stats.OnBlockCacheStore(NumBytes)
```

<a id="sym-1509951"></a>

## FFileIoStoreStats::OnBlockCacheHit

Source/Runtime/PakFile/Private/IoDispatcherFileBackend.cpp, строка 2473 · function

```
void FFileIoStoreStats::OnBlockCacheHit(uint64 NumBytes)
```

Внешние ветви препроцессора по исходному тексту

```
#if UE_FILEIOSTORE_STATS_ENABLED
```

Передаёт управление Stats.OnBlockCacheHit с аргументами NumBytes. Сам вызов записан как отдельная инструкция.

AST · строки 2473–2476

```
2475 Вызывает Stats.OnBlockCacheHit(NumBytes)
```

<a id="sym-1509952"></a>

## FFileIoStoreStats::OnBlockCacheMiss

Source/Runtime/PakFile/Private/IoDispatcherFileBackend.cpp, строка 2478 · function

```
void FFileIoStoreStats::OnBlockCacheMiss(uint64 NumBytes)
```

Внешние ветви препроцессора по исходному тексту

```
#if UE_FILEIOSTORE_STATS_ENABLED
```

Передаёт управление Stats.OnBlockCacheMiss с аргументами NumBytes. Сам вызов записан как отдельная инструкция.

AST · строки 2478–2481

```
2480 Вызывает Stats.OnBlockCacheMiss(NumBytes)
```

<a id="sym-1509953"></a>

## FFileIoStoreStats::OnTocMounted

Source/Runtime/PakFile/Private/IoDispatcherFileBackend.cpp, строка 2483 · function

```
void FFileIoStoreStats::OnTocMounted(uint64 AllocatedSize)
```

Внешние ветви препроцессора по исходному тексту

```
#if UE_FILEIOSTORE_STATS_ENABLED
```

Передаёт управление Stats.OnTocMounted с аргументами AllocatedSize. Сам вызов записан как отдельная инструкция.

AST · строки 2483–2486

```
2485 Вызывает Stats.OnTocMounted(AllocatedSize)
```

<a id="sym-1509954"></a>

## FFileIoStoreStats::OnTocUnmounted

Source/Runtime/PakFile/Private/IoDispatcherFileBackend.cpp, строка 2488 · function

```
void FFileIoStoreStats::OnTocUnmounted(uint64 AllocatedSize)
```

Внешние ветви препроцессора по исходному тексту

```
#if UE_FILEIOSTORE_STATS_ENABLED
```

Передаёт управление Stats.OnTocUnmounted с аргументами AllocatedSize. Сам вызов записан как отдельная инструкция.

AST · строки 2488–2491

```
2490 Вызывает Stats.OnTocUnmounted(AllocatedSize)
```

<a id="sym-1509955"></a>

## FFileIoStoreStats::OnBufferReleased

Source/Runtime/PakFile/Private/IoDispatcherFileBackend.cpp, строка 2493 · function

```
void FFileIoStoreStats::OnBufferReleased()
```

Внешние ветви препроцессора по исходному тексту

```
#if UE_FILEIOSTORE_STATS_ENABLED
```

Передаёт управление Stats.OnBufferReleased без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 2493–2496

```
2495 Вызывает Stats.OnBufferReleased()
```

<a id="sym-1509956"></a>

## FFileIoStoreStats::OnBufferAllocated

Source/Runtime/PakFile/Private/IoDispatcherFileBackend.cpp, строка 2498 · function

```
void FFileIoStoreStats::OnBufferAllocated()
```

Внешние ветви препроцессора по исходному тексту

```
#if UE_FILEIOSTORE_STATS_ENABLED
```

Передаёт управление Stats.OnBufferAllocated без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 2498–2501

```
2500 Вызывает Stats.OnBufferAllocated()
```

<a id="sym-1509957"></a>

## FFileIoStoreReader::FFileIoStoreReader

Source/Runtime/PakFile/Private/IoDispatcherFileBackend.h, строка 35 · prototype

```
FFileIoStoreReader::FFileIoStoreReader(IPlatformFileIoStore & InPlatformImpl,FFileIoStoreStats & InStats)
```

[Разбор связанной реализации](symbols-1510.md#sym-1509875)

<a id="sym-1509958"></a>

## FFileIoStoreReader::~FFileIoStoreReader

Source/Runtime/PakFile/Private/IoDispatcherFileBackend.h, строка 36 · prototype

```
FFileIoStoreReader::~FFileIoStoreReader()
```

[Разбор связанной реализации](symbols-1510.md#sym-1509876)

<a id="sym-1509959"></a>

## FFileIoStoreReader::Initialize

Source/Runtime/PakFile/Private/IoDispatcherFileBackend.h, строка 37 · prototype

```
FIoStatus FFileIoStoreReader::Initialize(const TCHAR * InTocFilePath,int32 Order)
```

[Разбор связанной реализации](symbols-1510.md#sym-1509878)

<a id="sym-1509960"></a>

## FFileIoStoreReader::GetContainerInstanceId

Source/Runtime/PakFile/Private/IoDispatcherFileBackend.h, строка 38 · function

```
uint32 FFileIoStoreReader::GetContainerInstanceId() const
```

AST · строки 38–41

```
40 Возвращает ContainerFile.ContainerInstanceId
```

<a id="sym-1509961"></a>

## FFileIoStoreReader::Close

Source/Runtime/PakFile/Private/IoDispatcherFileBackend.h, строка 42 · prototype

```
FIoStatus FFileIoStoreReader::Close()
```

[Разбор связанной реализации](symbols-1510.md#sym-1509879)

<a id="sym-1509962"></a>

## FFileIoStoreReader::DoesChunkExist

Source/Runtime/PakFile/Private/IoDispatcherFileBackend.h, строка 43 · prototype

```
bool FFileIoStoreReader::DoesChunkExist(const FIoChunkId & ChunkId) const
```

[Разбор связанной реализации](symbols-1510.md#sym-1509881)

<a id="sym-1509963"></a>

## FFileIoStoreReader::GetSizeForChunk

Source/Runtime/PakFile/Private/IoDispatcherFileBackend.h, строка 44 · prototype

```
TIoStatusOr<uint64> FFileIoStoreReader::GetSizeForChunk(const FIoChunkId & ChunkId) const
```

[Разбор связанной реализации](symbols-1510.md#sym-1509882)

<a id="sym-1509964"></a>

## FFileIoStoreReader::Resolve

Source/Runtime/PakFile/Private/IoDispatcherFileBackend.h, строка 45 · prototype

```
const FIoOffsetAndLength * FFileIoStoreReader::Resolve(const FIoChunkId & ChunkId) const
```

[Разбор связанной реализации](symbols-1510.md#sym-1509883)

<a id="sym-1509965"></a>

## FFileIoStoreReader::GetContainerFile

Source/Runtime/PakFile/Private/IoDispatcherFileBackend.h, строка 46 · function

```
FFileIoStoreContainerFile * FFileIoStoreReader::GetContainerFile()
```

Применяет унарный оператор & к ContainerFile и возвращает результат.

AST · строки 46–46

```
46 Возвращает &ContainerFile
```

<a id="sym-1509966"></a>

## FFileIoStoreReader::GetContainerFile

Source/Runtime/PakFile/Private/IoDispatcherFileBackend.h, строка 47 · function

```
const FFileIoStoreContainerFile * FFileIoStoreReader::GetContainerFile() const
```

Применяет унарный оператор & к ContainerFile и возвращает результат.

AST · строки 47–47

```
47 Возвращает &ContainerFile
```

<a id="sym-1509967"></a>

## FFileIoStoreReader::GetMappedContainerFileHandle

Source/Runtime/PakFile/Private/IoDispatcherFileBackend.h, строка 48 · prototype

```
TUniquePtr<IMappedFileHandle> FFileIoStoreReader::GetMappedContainerFileHandle(uint64 TocOffset)
```

[Разбор связанной реализации](symbols-1510.md#sym-1509884)

<a id="sym-1509968"></a>

## FFileIoStoreReader::GetContainerId

Source/Runtime/PakFile/Private/IoDispatcherFileBackend.h, строка 49 · function

```
const FIoContainerId & FFileIoStoreReader::GetContainerId() const
```

Границы Ctags · строки 49–49

```
49 Возвращает ContainerId
```

<a id="sym-1509969"></a>

## FFileIoStoreReader::GetOrder

Source/Runtime/PakFile/Private/IoDispatcherFileBackend.h, строка 50 · function

```
int32 FFileIoStoreReader::GetOrder() const
```

AST · строки 50–50

```
50 Возвращает Order
```

<a id="sym-1509970"></a>

## FFileIoStoreReader::IsEncrypted

Source/Runtime/PakFile/Private/IoDispatcherFileBackend.h, строка 51 · function

```
bool FFileIoStoreReader::IsEncrypted() const
```

Возвращает результат EnumHasAnyFlags с аргументами ContainerFile.ContainerFlags, EIoContainerFlags::Encrypted. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 51–51

```
51 Возвращает EnumHasAnyFlags(ContainerFile.ContainerFlags, EIoContainerFlags::Encrypted)
```

<a id="sym-1509971"></a>

## FFileIoStoreReader::IsSigned

Source/Runtime/PakFile/Private/IoDispatcherFileBackend.h, строка 52 · function

```
bool FFileIoStoreReader::IsSigned() const
```

Возвращает результат EnumHasAnyFlags с аргументами ContainerFile.ContainerFlags, EIoContainerFlags::Signed. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 52–52

```
52 Возвращает EnumHasAnyFlags(ContainerFile.ContainerFlags, EIoContainerFlags::Signed)
```

<a id="sym-1509972"></a>

## FFileIoStoreReader::GetEncryptionKeyGuid

Source/Runtime/PakFile/Private/IoDispatcherFileBackend.h, строка 53 · function

```
const FGuid & FFileIoStoreReader::GetEncryptionKeyGuid() const
```

Границы Ctags · строки 53–53

```
53 Возвращает ContainerFile.EncryptionKeyGuid
```

<a id="sym-1509973"></a>

## FFileIoStoreReader::SetEncryptionKey

Source/Runtime/PakFile/Private/IoDispatcherFileBackend.h, строка 54 · function

```
void FFileIoStoreReader::SetEncryptionKey(const FAES::FAESKey & Key)
```

Выполняет присваивание ContainerFile.EncryptionKey из Key. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 54–54

```
54 Записывает в ContainerFile.EncryptionKey значение Key
```

<a id="sym-1509974"></a>

## FFileIoStoreReader::GetEncryptionKey

Source/Runtime/PakFile/Private/IoDispatcherFileBackend.h, строка 55 · function

```
const FAES::FAESKey & FFileIoStoreReader::GetEncryptionKey() const
```

Границы Ctags · строки 55–55

```
55 Возвращает ContainerFile.EncryptionKey
```

<a id="sym-1509975"></a>

## FFileIoStoreReader::ReadContainerHeader

Source/Runtime/PakFile/Private/IoDispatcherFileBackend.h, строка 56 · prototype

```
TIoStatusOr<FIoContainerHeader> FFileIoStoreReader::ReadContainerHeader(bool bReadSoftRefs) const
```

[Разбор связанной реализации](symbols-1510.md#sym-1509885)

<a id="sym-1509976"></a>

## FFileIoStoreReader::ReopenAllFileHandles

Source/Runtime/PakFile/Private/IoDispatcherFileBackend.h, строка 57 · prototype

```
void FFileIoStoreReader::ReopenAllFileHandles()
```

[Разбор связанной реализации](symbols-1510.md#sym-1509886)

<a id="sym-1509977"></a>

## FFileIoStoreReader::FindChunkInternal

Source/Runtime/PakFile/Private/IoDispatcherFileBackend.h, строка 60 · prototype

```
const FIoOffsetAndLength * FFileIoStoreReader::FindChunkInternal(const FIoChunkId & ChunkId) const
```

[Разбор связанной реализации](symbols-1510.md#sym-1509880)

<a id="sym-1509978"></a>

## FFileIoStoreReader::GetTocAllocatedSize

Source/Runtime/PakFile/Private/IoDispatcherFileBackend.h, строка 61 · prototype

```
uint64 FFileIoStoreReader::GetTocAllocatedSize() const
```

[Разбор связанной реализации](symbols-1510.md#sym-1509877)

<a id="sym-1509979"></a>

## FFileIoStoreRequestTracker::FFileIoStoreRequestTracker

Source/Runtime/PakFile/Private/IoDispatcherFileBackend.h, строка 89 · prototype

```
FFileIoStoreRequestTracker::FFileIoStoreRequestTracker(FFileIoStoreRequestAllocator & RequestAllocator,FFileIoStoreRequestQueue & RequestQueue)
```

[Разбор связанной реализации](symbols-1510.md#sym-1509889)

<a id="sym-1509980"></a>

## FFileIoStoreRequestTracker::~FFileIoStoreRequestTracker

Source/Runtime/PakFile/Private/IoDispatcherFileBackend.h, строка 90 · prototype

```
FFileIoStoreRequestTracker::~FFileIoStoreRequestTracker()
```

[Разбор связанной реализации](symbols-1510.md#sym-1509890)

<a id="sym-1509981"></a>

## FFileIoStoreRequestTracker::FindOrAddCompressedBlock

Source/Runtime/PakFile/Private/IoDispatcherFileBackend.h, строка 92 · prototype

```
FFileIoStoreCompressedBlock * FFileIoStoreRequestTracker::FindOrAddCompressedBlock(FFileIoStoreBlockKey Key,bool & bOutWasAdded)
```

[Разбор связанной реализации](symbols-1510.md#sym-1509891)

<a id="sym-1509982"></a>

## FFileIoStoreRequestTracker::RemoveCompressedBlock

Source/Runtime/PakFile/Private/IoDispatcherFileBackend.h, строка 93 · prototype

```
void FFileIoStoreRequestTracker::RemoveCompressedBlock(const FFileIoStoreCompressedBlock * CompressedBlock,bool bRemoveFromCancel=false)
```

[Разбор связанной реализации](symbols-1510.md#sym-1509896)

<a id="sym-1509983"></a>

## FFileIoStoreRequestTracker::FindOrAddRawBlock

Source/Runtime/PakFile/Private/IoDispatcherFileBackend.h, строка 94 · prototype

```
FFileIoStoreReadRequest * FFileIoStoreRequestTracker::FindOrAddRawBlock(FFileIoStoreBlockKey Key,bool & bOutWasAdded)
```

[Разбор связанной реализации](symbols-1510.md#sym-1509892)

<a id="sym-1509984"></a>

## FFileIoStoreRequestTracker::RemoveRawBlock

Source/Runtime/PakFile/Private/IoDispatcherFileBackend.h, строка 95 · prototype

```
void FFileIoStoreRequestTracker::RemoveRawBlock(const FFileIoStoreReadRequest * RawBlock,bool bRemoveFromCancel=false)
```

[Разбор связанной реализации](symbols-1510.md#sym-1509893)

<a id="sym-1509985"></a>

## FFileIoStoreRequestTracker::AddReadRequestsToResolvedRequest

Source/Runtime/PakFile/Private/IoDispatcherFileBackend.h, строка 96 · prototype

```
void FFileIoStoreRequestTracker::AddReadRequestsToResolvedRequest(FFileIoStoreCompressedBlock * CompressedBlock,FFileIoStoreResolvedRequest & ResolvedRequest)
```

[Разбор связанной реализации](symbols-1510.md#sym-1509894)

<a id="sym-1509986"></a>

## FFileIoStoreRequestTracker::AddReadRequestsToResolvedRequest

Source/Runtime/PakFile/Private/IoDispatcherFileBackend.h, строка 97 · prototype

```
void FFileIoStoreRequestTracker::AddReadRequestsToResolvedRequest(const FFileIoStoreReadRequestList & Requests,FFileIoStoreResolvedRequest & ResolvedRequest)
```

[Разбор связанной реализации](symbols-1510.md#sym-1509895)

<a id="sym-1509987"></a>

## FFileIoStoreRequestTracker::CancelIoRequest

Source/Runtime/PakFile/Private/IoDispatcherFileBackend.h, строка 98 · prototype

```
bool FFileIoStoreRequestTracker::CancelIoRequest(FFileIoStoreResolvedRequest & ResolvedRequest)
```

[Разбор связанной реализации](symbols-1510.md#sym-1509897)

<a id="sym-1509988"></a>

## FFileIoStoreRequestTracker::UpdatePriorityForIoRequest

Source/Runtime/PakFile/Private/IoDispatcherFileBackend.h, строка 99 · prototype

```
void FFileIoStoreRequestTracker::UpdatePriorityForIoRequest(FFileIoStoreResolvedRequest & ResolvedRequest)
```

[Разбор связанной реализации](symbols-1510.md#sym-1509898)

<a id="sym-1509989"></a>

## FFileIoStoreRequestTracker::ReleaseIoRequestReferences

Source/Runtime/PakFile/Private/IoDispatcherFileBackend.h, строка 100 · prototype

```
void FFileIoStoreRequestTracker::ReleaseIoRequestReferences(FFileIoStoreResolvedRequest & ResolvedRequest)
```

[Разбор связанной реализации](symbols-1510.md#sym-1509899)

<a id="sym-1509990"></a>

## FFileIoStoreRequestTracker::GetLiveReadRequestsCount

Source/Runtime/PakFile/Private/IoDispatcherFileBackend.h, строка 101 · prototype

```
int64 FFileIoStoreRequestTracker::GetLiveReadRequestsCount() const
```

[Разбор связанной реализации](symbols-1510.md#sym-1509900)

<a id="sym-1509991"></a>

## FFileIoStoreReadersToUnload::FFileIoStoreReadersToUnload

Source/Runtime/PakFile/Private/IoDispatcherFileBackend.h, строка 113 · prototype

```
FFileIoStoreReadersToUnload::FFileIoStoreReadersToUnload()
```

Явное объявление · строки 113–113

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1509992"></a>

## FFileIoStoreReadersToUnload::~FFileIoStoreReadersToUnload

Source/Runtime/PakFile/Private/IoDispatcherFileBackend.h, строка 114 · prototype

```
FFileIoStoreReadersToUnload::~FFileIoStoreReadersToUnload()
```

[Разбор связанной реализации](symbols-1510.md#sym-1509901)

<a id="sym-1509993"></a>

## FFileIoStoreReadersToUnload::Add

Source/Runtime/PakFile/Private/IoDispatcherFileBackend.h, строка 115 · prototype

```
void FFileIoStoreReadersToUnload::Add(TUniquePtr<FFileIoStoreReader> && Reader)
```

[Разбор связанной реализации](symbols-1510.md#sym-1509902)

<a id="sym-1509994"></a>

## FFileIoStoreReadersToUnload::TryUnload

Source/Runtime/PakFile/Private/IoDispatcherFileBackend.h, строка 116 · prototype

```
void FFileIoStoreReadersToUnload::TryUnload()
```

[Разбор связанной реализации](symbols-1510.md#sym-1509903)

<a id="sym-1509995"></a>

## FFileIoStore::FFileIoStore

Source/Runtime/PakFile/Private/IoDispatcherFileBackend.h, строка 128 · prototype

```
FFileIoStore::FFileIoStore(TUniquePtr<IPlatformFileIoStore> && PlatformImpl)
```

[Разбор связанной реализации](symbols-1510.md#sym-1509904)

<a id="sym-1509996"></a>

## FFileIoStore::~FFileIoStore

Source/Runtime/PakFile/Private/IoDispatcherFileBackend.h, строка 129 · prototype

```
FFileIoStore::~FFileIoStore()
```

[Разбор связанной реализации](symbols-1510.md#sym-1509905)

<a id="sym-1509997"></a>

## FFileIoStore::Initialize

Source/Runtime/PakFile/Private/IoDispatcherFileBackend.h, строка 130 · prototype

```
void FFileIoStore::Initialize(TSharedRef<const FIoDispatcherBackendContext> Context)
```

[Разбор связанной реализации](symbols-1510.md#sym-1509906)

<a id="sym-1509998"></a>

## FFileIoStore::Shutdown

Source/Runtime/PakFile/Private/IoDispatcherFileBackend.h, строка 131 · prototype

```
void FFileIoStore::Shutdown()
```

[Разбор связанной реализации](symbols-1510.md#sym-1509909)

<a id="sym-1509999"></a>

## FFileIoStore::Mount

Source/Runtime/PakFile/Private/IoDispatcherFileBackend.h, строка 132 · prototype

```
TIoStatusOr<FIoContainerHeader> FFileIoStore::Mount(const TCHAR * InTocPath,int32 Order,const FGuid & EncryptionKeyGuid,const FAES::FAESKey & EncryptionKey,UE::IoStore::ETocMountOptions Options)
```

[Разбор связанной реализации](symbols-1510.md#sym-1509910)

<a id="sym-1510000"></a>

## FFileIoStore::Unmount

Source/Runtime/PakFile/Private/IoDispatcherFileBackend.h, строка 138 · prototype

```
bool FFileIoStore::Unmount(const TCHAR * InTocPath)
```

[Разбор связанной реализации](symbols-1510.md#sym-1509912)

