# Записи 886001–887000

[По модулям](README.md) · [Предыдущий том](symbols-0886.md) · [Следующий том](symbols-0888.md)

<a id="sym-886001"></a>

## ULiveLinkKiProDeviceBase::GetTransportState::__anonc1aeba400702

Plugins/VirtualProduction/LiveLinkKiProDevice/Source/LiveLinkKiProDevice/Private/LiveLinkKiProDeviceBase.cpp, строка 351 · function

```
ULiveLinkKiProDeviceBase::GetTransportState::__anonc1aeba400702(bool bSuccess, const FString& Value, const FString& Text)
```

Лямбда AST · строки 351–353

```
350 Захват лямбды — [OnComplete]
352 Вызывает OnComplete(bSuccess, Text)
```

<a id="sym-886002"></a>

## ULiveLinkKiProDeviceBase::SendTransportCommand

Plugins/VirtualProduction/LiveLinkKiProDevice/Source/LiveLinkKiProDevice/Private/LiveLinkKiProDeviceBase.cpp, строка 356 · function

```
void ULiveLinkKiProDeviceBase::SendTransportCommand(const FString & CommandText)
```

AST · строки 356–372

```
358 Объявляет — const int32* FoundValue = TransportCommandValues.Find(CommandText);
359 Если (!FoundValue)
361   Вызывает UE_LOGF(LogTemp, Error, "Unknown transport command: %ls (device reported %d available commands)", *CommandText, TransportCommandValues.Num())
362   Завершает вызов без значения
365 Вызывает SetParameter(TEXT("eParamID_TransportCommand"), FString::FromInt(*FoundValue), [CommandText](bool bSuccess) { if (!bSuccess) { UE_LOGF(LogTemp, Error, "Failed to send transport command: %ls", *CommandText); } })
```

<a id="sym-886003"></a>

## ULiveLinkKiProDeviceBase::SendTransportCommand::__anonc1aeba400802

Plugins/VirtualProduction/LiveLinkKiProDevice/Source/LiveLinkKiProDevice/Private/LiveLinkKiProDeviceBase.cpp, строка 366 · function

```
ULiveLinkKiProDeviceBase::SendTransportCommand::__anonc1aeba400802(bool bSuccess)
```

Лямбда AST · строки 366–371

```
365 Захват лямбды — [CommandText]
367 Если (!bSuccess)
369   Вызывает UE_LOGF(LogTemp, Error, "Failed to send transport command: %ls", *CommandText)
```

<a id="sym-886004"></a>

## ULiveLinkKiProDeviceBase::QueryTransportCommands

Plugins/VirtualProduction/LiveLinkKiProDevice/Source/LiveLinkKiProDevice/Private/LiveLinkKiProDeviceBase.cpp, строка 374 · function

```
void ULiveLinkKiProDeviceBase::QueryTransportCommands(TFunction<void (bool bSuccess)> OnComplete)
```

AST · строки 374–455

```
376 Объявляет — const float HttpRequestTimeout = 5.0f;
377 Объявляет — TSharedRef<IHttpRequest, ESPMode::ThreadSafe> HttpRequest = FHttpModule::Get().CreateRequest();
378 Вызывает HttpRequest->SetVerb(TEXT("GET"))
379 Вызывает HttpRequest->SetURL(GetBaseUrl() + TEXT("/options?eParamID_TransportCommand"))
380 Вызывает HttpRequest->SetTimeout(HttpRequestTimeout)
382 Объявляет — TWeakObjectPtr<ULiveLinkKiProDeviceBase> WeakThis(this);
383 Вызывает HttpRequest->OnProcessRequestComplete().BindWeakLambda(this, [WeakThis, OnComplete](FHttpRequestPtr Request, FHttpResponsePtr Response, bool bWasSuccessful) { if (!WeakThis.IsValid()) { return; } ULiveLinkKiProDeviceBase* Self = WeakThis.Get(); if (!bWasSuccessful || !Response.IsValid() || Response->GetResponseCode() != 200) { OnComplete(false); return; } FString ResponseContent = Response->GetContentAsString(); // Sanitize Ki Pro JavaScript notation to valid JSON ResponseContent.TrimEndInline(); if (ResponseContent.EndsWith(TEXT(";"))) { ResponseContent.LeftChopInline(1); ResponseContent.TrimEndInline(); } FRegexPattern PropertyPattern(TEXT("([,{]\\s*)([a-zA-Z_][a-zA-Z0-9_]*)\\s*:")); FRegexMatcher PropertyMatcher(PropertyPattern, ResponseContent); FString SanitizedContent; int32 LastEndPos = 0; while (PropertyMatcher.FindNext()) { SanitizedContent.Append(ResponseContent.Mid(LastEndPos, PropertyMatcher.GetMatchBeginning() - LastEndPos)); SanitizedContent.Append(PropertyMatcher.GetCaptureGroup(1)); SanitizedContent.Append(TEXT("\"")); SanitizedContent.Append(PropertyMatcher.GetCaptureGroup(2)); SanitizedContent.Append(TEXT("\":")); LastEndPos = PropertyMatcher.GetMatchEnding(); } SanitizedContent.Append(ResponseContent.Mid(LastEndPos)); TArray<TSharedPtr<FJsonValue>> OptionsArray; TSharedRef<TJsonReader<>> JsonReader = TJsonReaderFactory<>::Create(SanitizedContent); if (!FJsonSerializer::Deserialize(JsonReader, OptionsArray)) { UE_LOGF(LogTemp, Error, "Failed to parse transport command options from Ki Pro"); OnComplete(false); return; } Self->TransportCommandValues.Empty(); for (const TSharedPtr<FJsonValue>& OptionValue : OptionsArray) { TSharedPtr<FJsonObject> OptionObject = OptionValue->AsObject(); if (OptionObject.IsValid()) { FString CommandText, CommandValueStr; OptionObject->TryGetStringField(TEXT("text"), CommandText); OptionObject->TryGetStringField(TEXT("value"), CommandValueStr); if (!CommandText.IsEmpty()) { Self->TransportCommandValues.Add(CommandText, FCString::Atoi(*CommandValueStr)); } } } UE_LOGF(LogTemp, Log, "Queried %d transport commands from Ki Pro", Self->TransportCommandValues.Num()); OnComplete(Self->TransportCommandValues.Num() > 0); })
454 Вызывает HttpRequest->ProcessRequest()
```

<a id="sym-886005"></a>

## ULiveLinkKiProDeviceBase::QueryTransportCommands::__anonc1aeba400902

Plugins/VirtualProduction/LiveLinkKiProDevice/Source/LiveLinkKiProDevice/Private/LiveLinkKiProDeviceBase.cpp, строка 384 · function

```
ULiveLinkKiProDeviceBase::QueryTransportCommands::__anonc1aeba400902(FHttpRequestPtr Request, FHttpResponsePtr Response, bool bWasSuccessful)
```

Лямбда AST · строки 384–452

```
383 Захват лямбды — [WeakThis, OnComplete]
385 Если (!WeakThis.IsValid())
387   Завершает вызов без значения
390 Объявляет — ULiveLinkKiProDeviceBase* Self = WeakThis.Get();
392 Если (!bWasSuccessful || !Response.IsValid() || Response->GetResponseCode() != 200)
394   Вызывает OnComplete(false)
395   Завершает вызов без значения
398 Объявляет — FString ResponseContent = Response->GetContentAsString();
401 Вызывает ResponseContent.TrimEndInline()
402 Если (ResponseContent.EndsWith(TEXT(";")))
404   Вызывает ResponseContent.LeftChopInline(1)
405   Вызывает ResponseContent.TrimEndInline()
408 Объявляет — FRegexPattern PropertyPattern(TEXT("([,{]\\s*)([a-zA-Z_][a-zA-Z0-9_]*)\\s*:"));
409 Объявляет — FRegexMatcher PropertyMatcher(PropertyPattern, ResponseContent);
410 Объявляет — FString SanitizedContent;
411 Объявляет — int32 LastEndPos = 0;
412 Цикл с условием — while (PropertyMatcher.FindNext())
414   Вызывает SanitizedContent.Append(ResponseContent.Mid(LastEndPos, PropertyMatcher.GetMatchBeginning() - LastEndPos))
415   Вызывает SanitizedContent.Append(PropertyMatcher.GetCaptureGroup(1))
416   Вызывает SanitizedContent.Append(TEXT("\""))
417   Вызывает SanitizedContent.Append(PropertyMatcher.GetCaptureGroup(2))
418   Вызывает SanitizedContent.Append(TEXT("\":"))
419   Записывает в LastEndPos значение PropertyMatcher.GetMatchEnding()
421 Вызывает SanitizedContent.Append(ResponseContent.Mid(LastEndPos))
423 Объявляет — TArray<TSharedPtr<FJsonValue>> OptionsArray;
424 Объявляет — TSharedRef<TJsonReader<>> JsonReader = TJsonReaderFactory<>::Create(SanitizedContent);
426 Если (!FJsonSerializer::Deserialize(JsonReader, OptionsArray))
428   Вызывает UE_LOGF(LogTemp, Error, "Failed to parse transport command options from Ki Pro")
429   Вызывает OnComplete(false)
430   Завершает вызов без значения
433 Вызывает Self->TransportCommandValues.Empty()
434 Перебор — for (const TSharedPtr<FJsonValue>& OptionValue : OptionsArray)
436   Объявляет — TSharedPtr<FJsonObject> OptionObject = OptionValue->AsObject();
437   Если (OptionObject.IsValid())
439     Объявляет — FString CommandText, CommandValueStr;
440     Вызывает OptionObject->TryGetStringField(TEXT("text"), CommandText)
441     Вызывает OptionObject->TryGetStringField(TEXT("value"), CommandValueStr)
443     Если (!CommandText.IsEmpty())
445       Вызывает Self->TransportCommandValues.Add(CommandText, FCString::Atoi(*CommandValueStr))
450 Вызывает UE_LOGF(LogTemp, Log, "Queried %d transport commands from Ki Pro", Self->TransportCommandValues.Num())
451 Вызывает OnComplete(Self->TransportCommandValues.Num() > 0)
```

<a id="sym-886006"></a>

## ULiveLinkKiProDeviceBase::SetMediaStateForRecordPlay

Plugins/VirtualProduction/LiveLinkKiProDevice/Source/LiveLinkKiProDevice/Private/LiveLinkKiProDeviceBase.cpp, строка 457 · function

```
void ULiveLinkKiProDeviceBase::SetMediaStateForRecordPlay()
```

AST · строки 457–468

```
460 Вызывает GetParameter(TEXT("eParamID_MediaState"), [this](bool bSuccess, const FString& Value, const FString& Text) { if (bSuccess && Text == TEXT("Data - LAN")) { UE_LOGF(LogTemp, Log, "Switching Ki Pro from Data-LAN to Record-Play mode"); SetParameter(TEXT("eParamID_MediaState"), TEXT("0"), [](bool bSuccess) {}); } })
```

<a id="sym-886007"></a>

## ULiveLinkKiProDeviceBase::SetMediaStateForRecordPlay::__anonc1aeba400a02

Plugins/VirtualProduction/LiveLinkKiProDevice/Source/LiveLinkKiProDevice/Private/LiveLinkKiProDeviceBase.cpp, строка 461 · function

```
ULiveLinkKiProDeviceBase::SetMediaStateForRecordPlay::__anonc1aeba400a02(bool bSuccess, const FString& Value, const FString& Text)
```

Лямбда AST · строки 461–467

```
460 Захват лямбды — [this]
462 Если (bSuccess && Text == TEXT("Data - LAN"))
464   Вызывает UE_LOGF(LogTemp, Log, "Switching Ki Pro from Data-LAN to Record-Play mode")
465   Вызывает SetParameter(TEXT("eParamID_MediaState"), TEXT("0"), [](bool bSuccess) {})
```

<a id="sym-886008"></a>

## ULiveLinkKiProDeviceBase::SetMediaStateForRecordPlay::__anonc1aeba400a02::__anonc1aeba400b02

Plugins/VirtualProduction/LiveLinkKiProDevice/Source/LiveLinkKiProDevice/Private/LiveLinkKiProDeviceBase.cpp, строка 465 · function

```
ULiveLinkKiProDeviceBase::SetMediaStateForRecordPlay::__anonc1aeba400a02::__anonc1aeba400b02(bool bSuccess)
```

Лямбда AST · строки 465–465

```
465 Захват лямбды — []
465 Пустое тело функции.
```

<a id="sym-886009"></a>

## ULiveLinkKiProDeviceBase::PollTransportState

Plugins/VirtualProduction/LiveLinkKiProDevice/Source/LiveLinkKiProDevice/Private/LiveLinkKiProDeviceBase.cpp, строка 470 · function

```
void ULiveLinkKiProDeviceBase::PollTransportState()
```

AST · строки 470–495

```
473 Если (bPollingRequestInFlight)
475   Завершает вызов без значения
479 Если (FPlatformTime::Seconds() - PollingStartTime > PollingTimeoutSeconds)
481   Вызывает UE_LOGF(LogTemp, Warning, "Timeout waiting for transport state change")
482   Записывает в CurrentPollingOperation значение EPollingOperation::None
483   Записывает в bPollingRequestInFlight значение false
484   Завершает вызов без значения
488 Записывает в bPollingRequestInFlight значение true
491 Вызывает GetTransportState([this](bool bSuccess, const FString& StateText) { OnTransportStateReceived(bSuccess, StateText); })
```

<a id="sym-886010"></a>

## ULiveLinkKiProDeviceBase::PollTransportState::__anonc1aeba400c02

Plugins/VirtualProduction/LiveLinkKiProDevice/Source/LiveLinkKiProDevice/Private/LiveLinkKiProDeviceBase.cpp, строка 492 · function

```
ULiveLinkKiProDeviceBase::PollTransportState::__anonc1aeba400c02(bool bSuccess, const FString& StateText)
```

Лямбда AST · строки 492–494

```
491 Захват лямбды — [this]
493 Вызывает OnTransportStateReceived(bSuccess, StateText)
```

<a id="sym-886011"></a>

## ULiveLinkKiProDeviceBase::OnTransportStateReceived

Plugins/VirtualProduction/LiveLinkKiProDevice/Source/LiveLinkKiProDevice/Private/LiveLinkKiProDeviceBase.cpp, строка 497 · function

```
void ULiveLinkKiProDeviceBase::OnTransportStateReceived(bool bSuccess,const FString & StateText)
```

AST · строки 497–547

```
500 Записывает в bPollingRequestInFlight значение false
502 Если (!bSuccess)
504   Вызывает UE_LOGF(LogTemp, Error, "Failed to get transport state")
505   Записывает в CurrentPollingOperation значение EPollingOperation::None
506   Завершает вызов без значения
509 Объявляет — bool bOperationComplete = false;
511 Выбор ветви — switch (CurrentPollingOperation)
513   Ветка EPollingOperation::WaitingForRecording
514     Если (StateText == TEXT("Recording"))
516       Записывает в bIsRecording значение true
517       Записывает в bOperationComplete значение true
518       Вызывает UE_LOGF(LogTemp, Log, "Recording started on Ki Pro")
520     Выходит из ближайшего цикла или switch — break;
522   Ветка EPollingOperation::WaitingForIdle
523     Если (StateText == TEXT("Idle"))
525       Записывает в bIsRecording значение false
526       Записывает в bOperationComplete значение true
527       Вызывает OnRecordingStopped()
529     Выходит из ближайшего цикла или switch — break;
531   Ветка EPollingOperation::WaitingForPlay
532     Если (StateText == TEXT("Playing Forward"))
534       Записывает в bOperationComplete значение true
535       Вызывает UE_LOGF(LogTemp, Log, "Playback started on Ki Pro")
537     Выходит из ближайшего цикла или switch — break;
539   Ветка default
540     Выходит из ближайшего цикла или switch — break;
543 Если (bOperationComplete)
545   Записывает в CurrentPollingOperation значение EPollingOperation::None
```

<a id="sym-886012"></a>

## ULiveLinkKiProDeviceBase::OnRecordingStopped

Plugins/VirtualProduction/LiveLinkKiProDevice/Source/LiveLinkKiProDevice/Private/LiveLinkKiProDeviceBase.cpp, строка 549 · function

```
void ULiveLinkKiProDeviceBase::OnRecordingStopped()
```

AST · строки 549–571

```
552 Вызывает GetParameter(TEXT("eParamID_CurrentClip"), [this](bool bSuccess, const FString& Value, const FString& Text) { if (bSuccess) { UE_LOGF(LogTemp, Log, "Recording stopped. Clip: %ls", *Text); } // Auto-play if enabled const ULiveLinkKiProDeviceSettings* DeviceSettings = GetDeviceSettings<ULiveLinkKiProDeviceSettings>(); if (DeviceSettings->bAutoPlayAfterStop) { UE_LOGF(LogTemp, Log, "Auto-play enabled, starting playback"); SendTransportCommand(TEXT("Play Command")); // Continue polling for playback state (handled by main ticker) CurrentPollingOperation = EPollingOperation::WaitingForPlay; PollingStartTime = FPlatformTime::Seconds(); } })
```

<a id="sym-886013"></a>

## ULiveLinkKiProDeviceBase::OnRecordingStopped::__anonc1aeba400d02

Plugins/VirtualProduction/LiveLinkKiProDevice/Source/LiveLinkKiProDevice/Private/LiveLinkKiProDeviceBase.cpp, строка 553 · function

```
ULiveLinkKiProDeviceBase::OnRecordingStopped::__anonc1aeba400d02(bool bSuccess, const FString& Value, const FString& Text)
```

Лямбда AST · строки 553–570

```
552 Захват лямбды — [this]
554 Если (bSuccess)
556   Вызывает UE_LOGF(LogTemp, Log, "Recording stopped. Clip: %ls", *Text)
560 Объявляет — const ULiveLinkKiProDeviceSettings* DeviceSettings = GetDeviceSettings<ULiveLinkKiProDeviceSettings>();
561 Если (DeviceSettings->bAutoPlayAfterStop)
563   Вызывает UE_LOGF(LogTemp, Log, "Auto-play enabled, starting playback")
564   Вызывает SendTransportCommand(TEXT("Play Command"))
567   Записывает в CurrentPollingOperation значение EPollingOperation::WaitingForPlay
568   Записывает в PollingStartTime значение FPlatformTime::Seconds()
```

<a id="sym-886014"></a>

## ULiveLinkKiProDeviceBase::HandleGetParameterResponse

Plugins/VirtualProduction/LiveLinkKiProDevice/Source/LiveLinkKiProDevice/Private/LiveLinkKiProDeviceBase.cpp, строка 573 · function

```
void ULiveLinkKiProDeviceBase::HandleGetParameterResponse(FHttpRequestPtr Request,FHttpResponsePtr Response,bool bWasSuccessful,TFunction<void (bool,const FString &,const FString &)> OnComplete)
```

AST · строки 573–644

```
575 Если (!bWasSuccessful || !Response.IsValid() || Response->GetResponseCode() != 200)
577   Вызывает OnComplete(false, FString(), FString())
578   Завершает вызов без значения
581 Объявляет — FString ResponseContent = Response->GetContentAsString();
586 Вызывает ResponseContent.TrimEndInline()
587 Если (ResponseContent.EndsWith(TEXT(";")))
589   Вызывает ResponseContent.LeftChopInline(1)
590   Вызывает ResponseContent.TrimEndInline()
596 Объявляет — FRegexPattern PropertyPattern(TEXT("([,{]\\s*)([a-zA-Z_][a-zA-Z0-9_]*)\\s*:"));
597 Объявляет — FRegexMatcher PropertyMatcher(PropertyPattern, ResponseContent);
598 Объявляет — FString SanitizedContent;
599 Объявляет — int32 LastEndPos = 0;
600 Цикл с условием — while (PropertyMatcher.FindNext())
603   Вызывает SanitizedContent.Append(ResponseContent.Mid(LastEndPos, PropertyMatcher.GetMatchBeginning() - LastEndPos))
606   Вызывает SanitizedContent.Append(PropertyMatcher.GetCaptureGroup(1))
607   Вызывает SanitizedContent.Append(TEXT("\""))
608   Вызывает SanitizedContent.Append(PropertyMatcher.GetCaptureGroup(2))
609   Вызывает SanitizedContent.Append(TEXT("\":"))
611   Записывает в LastEndPos значение PropertyMatcher.GetMatchEnding()
614 Вызывает SanitizedContent.Append(ResponseContent.Mid(LastEndPos))
617 Объявляет — TArray<TSharedPtr<FJsonValue>> OptionsArray;
618 Объявляет — TSharedRef<TJsonReader<>> JsonReader = TJsonReaderFactory<>::Create(SanitizedContent);
620 Если (FJsonSerializer::Deserialize(JsonReader, OptionsArray))
623   Перебор — for (const TSharedPtr<FJsonValue>& OptionValue : OptionsArray)
625     Объявляет — TSharedPtr<FJsonObject> OptionObject = OptionValue->AsObject();
626     Если (OptionObject.IsValid())
628       Объявляет — FString SelectedStr;
629       Вызывает OptionObject->TryGetStringField(TEXT("selected"), SelectedStr)
631       Если (SelectedStr == TEXT("true"))
633         Объявляет — FString Value, Text;
634         Вызывает OptionObject->TryGetStringField(TEXT("value"), Value)
635         Вызывает OptionObject->TryGetStringField(TEXT("text"), Text)
636         Вызывает OnComplete(true, Value, Text)
637         Завершает вызов без значения
643 Вызывает OnComplete(false, FString(), FString())
```

<a id="sym-886015"></a>

## ULiveLinkKiProDeviceBase::HandleSetParameterResponse

Plugins/VirtualProduction/LiveLinkKiProDevice/Source/LiveLinkKiProDevice/Private/LiveLinkKiProDeviceBase.cpp, строка 646 · function

```
void ULiveLinkKiProDeviceBase::HandleSetParameterResponse(FHttpRequestPtr Request,FHttpResponsePtr Response,bool bWasSuccessful,TFunction<void (bool)> OnComplete)
```

AST · строки 646–649

```
648 Вызывает OnComplete(bWasSuccessful && Response.IsValid() && Response->GetResponseCode() == 200)
```

<a id="sym-886016"></a>

## ULiveLinkKiProDeviceBase::DeviceTick

Plugins/VirtualProduction/LiveLinkKiProDevice/Source/LiveLinkKiProDevice/Private/LiveLinkKiProDeviceBase.cpp, строка 651 · function

```
bool ULiveLinkKiProDeviceBase::DeviceTick(float DeltaTime)
```

AST · строки 651–677

```
654 Если (ConnectionStatus == ELiveLinkDeviceConnectionStatus::Disconnected)
656   Обновляет ReconnectionTimeAccumulator операцией += с DeltaTime
657   Если (ReconnectionTimeAccumulator >= ReconnectionIntervalSeconds)
659     Записывает в ReconnectionTimeAccumulator значение 0.0f
660     Вызывает AttemptReconnection()
663 Иначе
666   Записывает в ReconnectionTimeAccumulator значение 0.0f
670 Если (CurrentPollingOperation != EPollingOperation::None)
672   Вызывает PollTransportState()
676 Возвращает true
```

<a id="sym-886017"></a>

## ULiveLinkKiProDeviceBase::AttemptReconnection

Plugins/VirtualProduction/LiveLinkKiProDevice/Source/LiveLinkKiProDevice/Private/LiveLinkKiProDeviceBase.cpp, строка 679 · function

```
void ULiveLinkKiProDeviceBase::AttemptReconnection()
```

AST · строки 679–683

```
681 Вызывает UE_LOGF(LogTemp, Log, "Attempting to reconnect to Ki Pro...")
682 Вызывает ILiveLinkDeviceCapability_Connection::Execute_Connect(this)
```

<a id="sym-886018"></a>

## ULiveLinkKiProDeviceBase::HandleSlateNameChanged

Plugins/VirtualProduction/LiveLinkKiProDevice/Source/LiveLinkKiProDevice/Private/LiveLinkKiProDeviceBase.cpp, строка 685 · function

```
void ULiveLinkKiProDeviceBase::HandleSlateNameChanged(FStringView InSlateName)
```

AST · строки 685–694

```
688 Если (ConnectionStatus == ELiveLinkDeviceConnectionStatus::Connected)
690   Объявляет — FString SlateName(InSlateName);
691   Вызывает UE_LOGF(LogTemp, Log, "Slate name changed to: %ls", *SlateName)
692   Вызывает SetParameter(TEXT("eParamID_CustomClipName"), SlateName, [](bool bSuccess) {})
```

<a id="sym-886019"></a>

## ULiveLinkKiProDeviceBase::HandleSlateNameChanged::__anonc1aeba400e02

Plugins/VirtualProduction/LiveLinkKiProDevice/Source/LiveLinkKiProDevice/Private/LiveLinkKiProDeviceBase.cpp, строка 692 · function

```
ULiveLinkKiProDeviceBase::HandleSlateNameChanged::__anonc1aeba400e02(bool bSuccess)
```

Лямбда AST · строки 692–692

```
692 Захват лямбды — []
692 Пустое тело функции.
```

<a id="sym-886020"></a>

## ULiveLinkKiProDeviceBase::HandleTakeNumberChanged

Plugins/VirtualProduction/LiveLinkKiProDevice/Source/LiveLinkKiProDevice/Private/LiveLinkKiProDeviceBase.cpp, строка 696 · function

```
void ULiveLinkKiProDeviceBase::HandleTakeNumberChanged(int32 InTakeNumber)
```

AST · строки 696–704

```
699 Если (ConnectionStatus == ELiveLinkDeviceConnectionStatus::Connected)
701   Вызывает UE_LOGF(LogTemp, Log, "Take number changed to: %d", InTakeNumber)
702   Вызывает SetParameter(TEXT("eParamID_CustomTake"), FString::FromInt(InTakeNumber), [](bool bSuccess) {})
```

<a id="sym-886021"></a>

## ULiveLinkKiProDeviceBase::HandleTakeNumberChanged::__anonc1aeba400f02

Plugins/VirtualProduction/LiveLinkKiProDevice/Source/LiveLinkKiProDevice/Private/LiveLinkKiProDeviceBase.cpp, строка 702 · function

```
ULiveLinkKiProDeviceBase::HandleTakeNumberChanged::__anonc1aeba400f02(bool bSuccess)
```

Лямбда AST · строки 702–702

```
702 Захват лямбды — []
702 Пустое тело функции.
```

<a id="sym-886022"></a>

## IMPLEMENT_MODULE

Plugins/VirtualProduction/LiveLinkKiProDevice/Source/LiveLinkKiProDevice/Private/LiveLinkKiProDeviceModule.cpp, строка 5 · prototype

```
IMPLEMENT_MODULE(FDefaultModuleImpl,LiveLinkKiProDevice)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-886023"></a>

## ULiveLinkKiProDeviceBase::GetSettingsClass

Plugins/VirtualProduction/LiveLinkKiProDevice/Source/LiveLinkKiProDevice/Public/LiveLinkKiProDeviceBase.h, строка 28 · prototype

```
TSubclassOf<ULiveLinkDeviceSettings> ULiveLinkKiProDeviceBase::GetSettingsClass() const
```

[Разбор связанной реализации](symbols-0886.md#sym-885975)

Комментарий исходника

```
~ Begin ULiveLinkDevice interface
```

<a id="sym-886024"></a>

## ULiveLinkKiProDeviceBase::GetDeviceHealth

Plugins/VirtualProduction/LiveLinkKiProDevice/Source/LiveLinkKiProDevice/Public/LiveLinkKiProDeviceBase.h, строка 29 · prototype

```
EDeviceHealth ULiveLinkKiProDeviceBase::GetDeviceHealth() const
```

[Разбор связанной реализации](symbols-0886.md#sym-885976)

<a id="sym-886025"></a>

## ULiveLinkKiProDeviceBase::GetHealthText

Plugins/VirtualProduction/LiveLinkKiProDevice/Source/LiveLinkKiProDevice/Public/LiveLinkKiProDeviceBase.h, строка 30 · prototype

```
FText ULiveLinkKiProDeviceBase::GetHealthText() const
```

[Разбор связанной реализации](symbols-0886.md#sym-885977)

<a id="sym-886026"></a>

## ULiveLinkKiProDeviceBase::OnDeviceAdded

Plugins/VirtualProduction/LiveLinkKiProDevice/Source/LiveLinkKiProDevice/Public/LiveLinkKiProDeviceBase.h, строка 31 · prototype

```
void ULiveLinkKiProDeviceBase::OnDeviceAdded()
```

[Разбор связанной реализации](symbols-0886.md#sym-885978)

<a id="sym-886027"></a>

## ULiveLinkKiProDeviceBase::OnDeviceRemoved

Plugins/VirtualProduction/LiveLinkKiProDevice/Source/LiveLinkKiProDevice/Public/LiveLinkKiProDeviceBase.h, строка 32 · prototype

```
void ULiveLinkKiProDeviceBase::OnDeviceRemoved()
```

[Разбор связанной реализации](symbols-0886.md#sym-885979)

<a id="sym-886028"></a>

## ULiveLinkKiProDeviceBase::OnSettingChanged

Plugins/VirtualProduction/LiveLinkKiProDevice/Source/LiveLinkKiProDevice/Public/LiveLinkKiProDeviceBase.h, строка 33 · prototype

```
void ULiveLinkKiProDeviceBase::OnSettingChanged(const FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0886.md#sym-885980)

<a id="sym-886029"></a>

## ULiveLinkKiProDeviceBase::GetConnectionStatus_Implementation

Plugins/VirtualProduction/LiveLinkKiProDevice/Source/LiveLinkKiProDevice/Public/LiveLinkKiProDeviceBase.h, строка 37 · prototype

```
ELiveLinkDeviceConnectionStatus ULiveLinkKiProDeviceBase::GetConnectionStatus_Implementation() const
```

[Разбор связанной реализации](symbols-0886.md#sym-885981)

Комментарий исходника

```
~ Begin ILiveLinkDeviceCapability_Connection interface
```

<a id="sym-886030"></a>

## ULiveLinkKiProDeviceBase::GetHardwareId_Implementation

Plugins/VirtualProduction/LiveLinkKiProDevice/Source/LiveLinkKiProDevice/Public/LiveLinkKiProDeviceBase.h, строка 38 · prototype

```
FString ULiveLinkKiProDeviceBase::GetHardwareId_Implementation() const
```

[Разбор связанной реализации](symbols-0886.md#sym-885982)

<a id="sym-886031"></a>

## ULiveLinkKiProDeviceBase::SetHardwareId_Implementation

Plugins/VirtualProduction/LiveLinkKiProDevice/Source/LiveLinkKiProDevice/Public/LiveLinkKiProDeviceBase.h, строка 39 · prototype

```
bool ULiveLinkKiProDeviceBase::SetHardwareId_Implementation(const FString & HardwareID)
```

[Разбор связанной реализации](symbols-0886.md#sym-885983)

<a id="sym-886032"></a>

## ULiveLinkKiProDeviceBase::CanSetHardwareId_Implementation

Plugins/VirtualProduction/LiveLinkKiProDevice/Source/LiveLinkKiProDevice/Public/LiveLinkKiProDeviceBase.h, строка 40 · prototype

```
bool ULiveLinkKiProDeviceBase::CanSetHardwareId_Implementation()
```

[Разбор связанной реализации](symbols-0886.md#sym-885984)

<a id="sym-886033"></a>

## ULiveLinkKiProDeviceBase::Connect_Implementation

Plugins/VirtualProduction/LiveLinkKiProDevice/Source/LiveLinkKiProDevice/Public/LiveLinkKiProDeviceBase.h, строка 41 · prototype

```
bool ULiveLinkKiProDeviceBase::Connect_Implementation()
```

[Разбор связанной реализации](symbols-0886.md#sym-885985)

<a id="sym-886034"></a>

## ULiveLinkKiProDeviceBase::Disconnect_Implementation

Plugins/VirtualProduction/LiveLinkKiProDevice/Source/LiveLinkKiProDevice/Public/LiveLinkKiProDeviceBase.h, строка 42 · prototype

```
bool ULiveLinkKiProDeviceBase::Disconnect_Implementation()
```

[Разбор связанной реализации](symbols-0886.md#sym-885988)

<a id="sym-886035"></a>

## ULiveLinkKiProDeviceBase::StartRecording_Implementation

Plugins/VirtualProduction/LiveLinkKiProDevice/Source/LiveLinkKiProDevice/Public/LiveLinkKiProDeviceBase.h, строка 46 · prototype

```
bool ULiveLinkKiProDeviceBase::StartRecording_Implementation()
```

[Разбор связанной реализации](symbols-0886.md#sym-885989)

Комментарий исходника

```
~ Begin ILiveLinkDeviceCapability_Recording interface
```

<a id="sym-886036"></a>

## ULiveLinkKiProDeviceBase::StopRecording_Implementation

Plugins/VirtualProduction/LiveLinkKiProDevice/Source/LiveLinkKiProDevice/Public/LiveLinkKiProDeviceBase.h, строка 47 · prototype

```
bool ULiveLinkKiProDeviceBase::StopRecording_Implementation()
```

[Разбор связанной реализации](symbols-0886.md#sym-885992)

<a id="sym-886037"></a>

## ULiveLinkKiProDeviceBase::IsRecording_Implementation

Plugins/VirtualProduction/LiveLinkKiProDevice/Source/LiveLinkKiProDevice/Public/LiveLinkKiProDeviceBase.h, строка 48 · prototype

```
bool ULiveLinkKiProDeviceBase::IsRecording_Implementation() const
```

[Разбор связанной реализации](symbols-0886.md#sym-885993)

<a id="sym-886038"></a>

## ULiveLinkKiProDeviceBase::GetBaseUrl

Plugins/VirtualProduction/LiveLinkKiProDevice/Source/LiveLinkKiProDevice/Public/LiveLinkKiProDeviceBase.h, строка 53 · prototype

```
FString ULiveLinkKiProDeviceBase::GetBaseUrl() const
```

[Разбор связанной реализации](symbols-0886.md#sym-885994)

Комментарий исходника

```
Build URL for Ki Pro REST API
```

<a id="sym-886039"></a>

## ULiveLinkKiProDeviceBase::DecodeFirmwareVersion

Plugins/VirtualProduction/LiveLinkKiProDevice/Source/LiveLinkKiProDevice/Public/LiveLinkKiProDeviceBase.h, строка 56 · prototype

```
FString ULiveLinkKiProDeviceBase::DecodeFirmwareVersion(int32 VersionBits)
```

[Разбор связанной реализации](symbols-0886.md#sym-885995)

Комментарий исходника

```
Decode firmware version from 32-bit integer to dotted string (e.g., 67239937 -> "4.2.0.1")
```

<a id="sym-886040"></a>

## ULiveLinkKiProDeviceBase::GetParameter

Plugins/VirtualProduction/LiveLinkKiProDevice/Source/LiveLinkKiProDevice/Public/LiveLinkKiProDeviceBase.h, строка 59 · prototype

```
void ULiveLinkKiProDeviceBase::GetParameter(const FString & ParamId,TFunction<void (bool bSuccess,const FString & Value,const FString & Text)> OnComplete)
```

[Разбор связанной реализации](symbols-0886.md#sym-885996)

Комментарий исходника

```
Get a parameter from the Ki Pro device
```

<a id="sym-886041"></a>

## ULiveLinkKiProDeviceBase::SetParameter

Plugins/VirtualProduction/LiveLinkKiProDevice/Source/LiveLinkKiProDevice/Public/LiveLinkKiProDeviceBase.h, строка 62 · prototype

```
void ULiveLinkKiProDeviceBase::SetParameter(const FString & ParamId,const FString & Value,TFunction<void (bool bSuccess)> OnComplete)
```

[Разбор связанной реализации](symbols-0886.md#sym-885998)

Комментарий исходника

```
Set a parameter on the Ki Pro device
```

<a id="sym-886042"></a>

## ULiveLinkKiProDeviceBase::GetTransportState

Plugins/VirtualProduction/LiveLinkKiProDevice/Source/LiveLinkKiProDevice/Public/LiveLinkKiProDeviceBase.h, строка 65 · prototype

```
void ULiveLinkKiProDeviceBase::GetTransportState(TFunction<void (bool bSuccess,const FString & StateText)> OnComplete)
```

[Разбор связанной реализации](symbols-0886.md#sym-886000)

Комментарий исходника

```
Get the transport state
```

<a id="sym-886043"></a>

## ULiveLinkKiProDeviceBase::SendTransportCommand

Plugins/VirtualProduction/LiveLinkKiProDevice/Source/LiveLinkKiProDevice/Public/LiveLinkKiProDeviceBase.h, строка 68 · prototype

```
void ULiveLinkKiProDeviceBase::SendTransportCommand(const FString & CommandText)
```

[Разбор связанной реализации](symbols-0887.md#sym-886002)

Комментарий исходника

```
Send a transport command using the cached value for the given command text
```

<a id="sym-886044"></a>

## ULiveLinkKiProDeviceBase::QueryTransportCommands

Plugins/VirtualProduction/LiveLinkKiProDevice/Source/LiveLinkKiProDevice/Public/LiveLinkKiProDeviceBase.h, строка 71 · prototype

```
void ULiveLinkKiProDeviceBase::QueryTransportCommands(TFunction<void (bool bSuccess)> OnComplete)
```

[Разбор связанной реализации](symbols-0887.md#sym-886004)

Комментарий исходника

```
Query the device for available transport commands and cache their values
```

<a id="sym-886045"></a>

## ULiveLinkKiProDeviceBase::SetMediaStateForRecordPlay

Plugins/VirtualProduction/LiveLinkKiProDevice/Source/LiveLinkKiProDevice/Public/LiveLinkKiProDeviceBase.h, строка 74 · prototype

```
void ULiveLinkKiProDeviceBase::SetMediaStateForRecordPlay()
```

[Разбор связанной реализации](symbols-0887.md#sym-886006)

Комментарий исходника

```
Ensure device is in Record-Play mode (not Data-LAN)
```

<a id="sym-886046"></a>

## ULiveLinkKiProDeviceBase::PollTransportState

Plugins/VirtualProduction/LiveLinkKiProDevice/Source/LiveLinkKiProDevice/Public/LiveLinkKiProDeviceBase.h, строка 77 · prototype

```
void ULiveLinkKiProDeviceBase::PollTransportState()
```

[Разбор связанной реализации](symbols-0887.md#sym-886009)

Комментарий исходника

```
Poll transport state until target state is reached
```

<a id="sym-886047"></a>

## ULiveLinkKiProDeviceBase::OnTransportStateReceived

Plugins/VirtualProduction/LiveLinkKiProDevice/Source/LiveLinkKiProDevice/Public/LiveLinkKiProDeviceBase.h, строка 80 · prototype

```
void ULiveLinkKiProDeviceBase::OnTransportStateReceived(bool bSuccess,const FString & StateText)
```

[Разбор связанной реализации](symbols-0887.md#sym-886011)

Комментарий исходника

```
Called when transport state polling completes
```

<a id="sym-886048"></a>

## ULiveLinkKiProDeviceBase::OnRecordingStopped

Plugins/VirtualProduction/LiveLinkKiProDevice/Source/LiveLinkKiProDevice/Public/LiveLinkKiProDeviceBase.h, строка 83 · prototype

```
void ULiveLinkKiProDeviceBase::OnRecordingStopped()
```

[Разбор связанной реализации](symbols-0887.md#sym-886012)

Комментарий исходника

```
Called when recording stop is confirmed
```

<a id="sym-886049"></a>

## ULiveLinkKiProDeviceBase::HandleGetParameterResponse

Plugins/VirtualProduction/LiveLinkKiProDevice/Source/LiveLinkKiProDevice/Public/LiveLinkKiProDeviceBase.h, строка 86 · prototype

```
void ULiveLinkKiProDeviceBase::HandleGetParameterResponse(FHttpRequestPtr Request,FHttpResponsePtr Response,bool bWasSuccessful,TFunction<void (bool,const FString &,const FString &)> OnComplete)
```

[Разбор связанной реализации](symbols-0887.md#sym-886014)

Комментарий исходника

```
Handle HTTP request completion for GetParameter
```

<a id="sym-886050"></a>

## ULiveLinkKiProDeviceBase::HandleSetParameterResponse

Plugins/VirtualProduction/LiveLinkKiProDevice/Source/LiveLinkKiProDevice/Public/LiveLinkKiProDeviceBase.h, строка 89 · prototype

```
void ULiveLinkKiProDeviceBase::HandleSetParameterResponse(FHttpRequestPtr Request,FHttpResponsePtr Response,bool bWasSuccessful,TFunction<void (bool)> OnComplete)
```

[Разбор связанной реализации](symbols-0887.md#sym-886015)

Комментарий исходника

```
Handle HTTP request completion for SetParameter
```

<a id="sym-886051"></a>

## ULiveLinkKiProDeviceBase::DeviceTick

Plugins/VirtualProduction/LiveLinkKiProDevice/Source/LiveLinkKiProDevice/Public/LiveLinkKiProDeviceBase.h, строка 92 · prototype

```
bool ULiveLinkKiProDeviceBase::DeviceTick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0887.md#sym-886016)

Комментарий исходника

```
Main device tick function (handles reconnection and polling)
```

<a id="sym-886052"></a>

## ULiveLinkKiProDeviceBase::AttemptReconnection

Plugins/VirtualProduction/LiveLinkKiProDevice/Source/LiveLinkKiProDevice/Public/LiveLinkKiProDeviceBase.h, строка 95 · prototype

```
void ULiveLinkKiProDeviceBase::AttemptReconnection()
```

[Разбор связанной реализации](symbols-0887.md#sym-886017)

Комментарий исходника

```
Attempt reconnection if disconnected
```

<a id="sym-886053"></a>

## ULiveLinkKiProDeviceBase::HandleSlateNameChanged

Plugins/VirtualProduction/LiveLinkKiProDevice/Source/LiveLinkKiProDevice/Public/LiveLinkKiProDeviceBase.h, строка 98 · prototype

```
void ULiveLinkKiProDeviceBase::HandleSlateNameChanged(FStringView InSlateName)
```

[Разбор связанной реализации](symbols-0887.md#sym-886018)

Комментарий исходника

```
Handle slate name changes from recording session
```

<a id="sym-886054"></a>

## ULiveLinkKiProDeviceBase::HandleTakeNumberChanged

Plugins/VirtualProduction/LiveLinkKiProDevice/Source/LiveLinkKiProDevice/Public/LiveLinkKiProDeviceBase.h, строка 101 · prototype

```
void ULiveLinkKiProDeviceBase::HandleTakeNumberChanged(int32 InTakeNumber)
```

[Разбор связанной реализации](symbols-0887.md#sym-886020)

Комментарий исходника

```
Handle take number changes from recording session
```

<a id="sym-886055"></a>

## ULiveLinkLensController::OnEvaluateRegistered

Plugins/VirtualProduction/LiveLinkLens/Source/LiveLinkLens/Private/LiveLinkLensController.cpp, строка 12 · function

```
void ULiveLinkLensController::OnEvaluateRegistered()
```

Передаёт управление Super::OnEvaluateRegistered без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 12–15

```
14 Вызывает Super::OnEvaluateRegistered()
```

<a id="sym-886056"></a>

## ULiveLinkLensController::SetAttachedComponent

Plugins/VirtualProduction/LiveLinkLens/Source/LiveLinkLens/Private/LiveLinkLensController.cpp, строка 17 · function

```
void ULiveLinkLensController::SetAttachedComponent(UActorComponent * ActorComponent)
```

Передаёт управление Super::SetAttachedComponent с аргументами ActorComponent. Сам вызов записан как отдельная инструкция.

AST · строки 17–20

```
19 Вызывает Super::SetAttachedComponent(ActorComponent)
```

<a id="sym-886057"></a>

## ULiveLinkLensController::Tick

Plugins/VirtualProduction/LiveLinkLens/Source/LiveLinkLens/Private/LiveLinkLensController.cpp, строка 22 · function

```
void ULiveLinkLensController::Tick(float DeltaTime,const FLiveLinkSubjectFrameData & SubjectData)
```

AST · строки 22–52

```
24 Объявляет — const FLiveLinkLensStaticData* StaticData = SubjectData.StaticData.Cast<FLiveLinkLensStaticData>();
25 Объявляет — const FLiveLinkLensFrameData* FrameData = SubjectData.FrameData.Cast<FLiveLinkLensFrameData>();
27 Если (StaticData && FrameData)
29   Если (ULensComponent* const LensComponent = Cast<ULensComponent>(GetAttachedComponent()))
31     Если (LensComponent->GetDistortionSource() == EDistortionSource::LiveLinkLensSubject)
33       Объявляет — UCameraCalibrationSubsystem* const SubSystem = GEngine->GetEngineSubsystem<UCameraCalibrationSubsystem>();
34       Объявляет — const TSubclassOf<ULensModel> LensModel = SubSystem->GetRegisteredLensModel(StaticData->LensModel);
36       Если (LensComponent->GetLensModel() != LensModel)
38         Вызывает LensComponent->SetLensModel(LensModel)
42       Объявляет — FLensDistortionState DistortionState;
44       Записывает в DistortionState.DistortionInfo.Parameters значение FrameData->DistortionParameters
45       Записывает в DistortionState.FocalLengthInfo.FxFy значение FrameData->FxFy
46       Записывает в DistortionState.ImageCenter.PrincipalPoint значение FrameData->PrincipalPoint
48       Вызывает LensComponent->SetDistortionState(DistortionState)
```

<a id="sym-886058"></a>

## ULiveLinkLensController::Cleanup

Plugins/VirtualProduction/LiveLinkLens/Source/LiveLinkLens/Private/LiveLinkLensController.cpp, строка 54 · function

```
void ULiveLinkLensController::Cleanup()
```

AST · строки 54–64

```
56 Если (ULensComponent* const LensComponent = Cast<ULensComponent>(GetAttachedComponent()))
59   Если (LensComponent->GetDistortionSource() == EDistortionSource::LiveLinkLensSubject)
61     Вызывает LensComponent->ClearDistortionState()
```

<a id="sym-886059"></a>

## ULiveLinkLensController::IsRoleSupported

Plugins/VirtualProduction/LiveLinkLens/Source/LiveLinkLens/Private/LiveLinkLensController.cpp, строка 66 · function

```
bool ULiveLinkLensController::IsRoleSupported(const TSubclassOf<ULiveLinkRole> & RoleToSupport)
```

AST · строки 66–69

```
68 Возвращает RoleToSupport == ULiveLinkLensRole::StaticClass()
```

<a id="sym-886060"></a>

## ULiveLinkLensController::GetDesiredComponentClass

Plugins/VirtualProduction/LiveLinkLens/Source/LiveLinkLens/Private/LiveLinkLensController.cpp, строка 71 · function

```
TSubclassOf<UActorComponent> ULiveLinkLensController::GetDesiredComponentClass() const
```

Возвращает результат ULensComponent::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 71–74

```
73 Возвращает ULensComponent::StaticClass()
```

<a id="sym-886061"></a>

## ULiveLinkLensController::PostLoad

Plugins/VirtualProduction/LiveLinkLens/Source/LiveLinkLens/Private/LiveLinkLensController.cpp, строка 76 · function

```
void ULiveLinkLensController::PostLoad()
```

AST с фрагментами · строки 76–141

```
78 Вызывает Super::PostLoad()
80 Ветка препроцессора — #if WITH_EDITOR
81   Объявляет — const int32 UE5MainVersion = GetLinkerCustomVersion(FUE5MainStreamObjectVersion::GUID);
82   Если (UE5MainVersion < FUE5MainStreamObjectVersion::LensComponentDistortion)
87     Объявляет — AActor* const CameraActor = GetOuterActor();
88     Вызывает CameraActor->ConditionalPostLoad()
89     Если (CameraActor->GetWorld())
91       Объявляет — TInlineComponentArray<ULensComponent*> LensComponents;
92       Вызывает CameraActor->GetComponents(LensComponents)
95       Объявляет — bool bFoundMatchingLensComponent = false;
96       Перебор — for (ULensComponent* LensComponent : LensComponents)
98         Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS FDistortionHandlerPicker DeprecatedPicker = LensComponent->GetDistortionHandlerPicker();
100         Если (DeprecatedPicker.DistortionProducerID == DistortionProducerID_DEPRECATED)
102           Записывает в bFoundMatchingLensComponent значение true
105           Объявляет — const bool bPreviousDistortionSetting = LensComponent->ShouldApplyDistortion();
106           Вызывает SetAttachedComponent(LensComponent)
107           Вызывает LensComponent->SetApplyDistortion(bPreviousDistortionSetting)
110           Если (bScaleOverscan_DEPRECATED)
112             Вызывает LensComponent->SetOverscanMultiplier(OverscanMultiplier_DEPRECATED)
115         Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
119       Если (!bFoundMatchingLensComponent)
121         Объявляет — ULensComponent* LensComponent = NewObject<ULensComponent>(CameraActor, MakeUniqueObjectName(this, ULensComponent::StaticClass(), TEXT("Lens")));
122         Вызывает CameraActor->AddInstanceComponent(LensComponent)
123         Вызывает LensComponent->RegisterComponent()
125         Вызывает SetAttachedComponent(LensComponent)
128         Вызывает LensComponent->SetApplyDistortion(false)
130         Вложенное определение — PRAGMA_DISABLE_DEPRECATION_WARNINGS
136         Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-886062"></a>

## ULiveLinkLensRole::GetStaticDataStruct

Plugins/VirtualProduction/LiveLinkLens/Source/LiveLinkLens/Private/LiveLinkLensRole.cpp, строка 8 · function

```
UScriptStruct * ULiveLinkLensRole::GetStaticDataStruct() const
```

Возвращает результат FLiveLinkLensStaticData::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 8–11

```
10 Возвращает FLiveLinkLensStaticData::StaticStruct()
```

<a id="sym-886063"></a>

## ULiveLinkLensRole::GetFrameDataStruct

Plugins/VirtualProduction/LiveLinkLens/Source/LiveLinkLens/Private/LiveLinkLensRole.cpp, строка 13 · function

```
UScriptStruct * ULiveLinkLensRole::GetFrameDataStruct() const
```

Возвращает результат FLiveLinkLensFrameData::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 13–16

```
15 Возвращает FLiveLinkLensFrameData::StaticStruct()
```

<a id="sym-886064"></a>

## ULiveLinkLensRole::GetBlueprintDataStruct

Plugins/VirtualProduction/LiveLinkLens/Source/LiveLinkLens/Private/LiveLinkLensRole.cpp, строка 18 · function

```
UScriptStruct * ULiveLinkLensRole::GetBlueprintDataStruct() const
```

Возвращает результат FLiveLinkLensBlueprintData::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–21

```
20 Возвращает FLiveLinkLensBlueprintData::StaticStruct()
```

<a id="sym-886065"></a>

## ULiveLinkLensRole::InitializeBlueprintData

Plugins/VirtualProduction/LiveLinkLens/Source/LiveLinkLens/Private/LiveLinkLensRole.cpp, строка 23 · function

```
bool ULiveLinkLensRole::InitializeBlueprintData(const FLiveLinkSubjectFrameData & InSourceData,FLiveLinkBlueprintDataStruct & OutBlueprintData) const
```

AST · строки 23–38

```
25 Объявляет — bool bSuccess = false;
27 Объявляет — FLiveLinkLensBlueprintData* BlueprintData = OutBlueprintData.Cast<FLiveLinkLensBlueprintData>();
28 Объявляет — const FLiveLinkLensStaticData* StaticData = InSourceData.StaticData.Cast<FLiveLinkLensStaticData>();
29 Объявляет — const FLiveLinkLensFrameData* FrameData = InSourceData.FrameData.Cast<FLiveLinkLensFrameData>();
30 Если (BlueprintData && StaticData && FrameData)
32   Вызывает GetStaticDataStruct()->CopyScriptStruct(&BlueprintData->StaticData, StaticData)
33   Вызывает GetFrameDataStruct()->CopyScriptStruct(&BlueprintData->FrameData, FrameData)
34   Записывает в bSuccess значение true
37 Возвращает bSuccess
```

<a id="sym-886066"></a>

## ULiveLinkLensRole::GetDisplayName

Plugins/VirtualProduction/LiveLinkLens/Source/LiveLinkLens/Private/LiveLinkLensRole.cpp, строка 40 · function

```
FText ULiveLinkLensRole::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "LensRole", "Lens". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–43

```
42 Возвращает LOCTEXT("LensRole", "Lens")
```

<a id="sym-886067"></a>

## UMovieSceneLiveLinkSubSectionLensRole::Initialize

Plugins/VirtualProduction/LiveLinkLens/Source/LiveLinkLens/Private/MovieSceneLiveLinkSubSectionLensRole.cpp, строка 19 · function

```
void UMovieSceneLiveLinkSubSectionLensRole::Initialize(TSubclassOf<ULiveLinkRole> InSubjectRole,const TSharedPtr<FLiveLinkStaticDataStruct> & InStaticData)
```

AST · строки 19–24

```
21 Вызывает Super::Initialize(InSubjectRole, InStaticData)
23 Вызывает CreatePropertiesChannel()
```

<a id="sym-886068"></a>

## UMovieSceneLiveLinkSubSectionLensRole::CreateChannelProxy

Plugins/VirtualProduction/LiveLinkLens/Source/LiveLinkLens/Private/MovieSceneLiveLinkSubSectionLensRole.cpp, строка 26 · function

```
int32 UMovieSceneLiveLinkSubSectionLensRole::CreateChannelProxy(int32 InChannelIndex,TArray<bool> & OutChannelMask,FMovieSceneChannelProxyData & OutChannelData)
```

AST · строки 26–69

```
28 Объявляет — int32 StartIndex = InChannelIndex;
29 Записывает в InChannelIndex значение 0
32 Объявляет — ULensModel* LensModel = nullptr;
33 Объявляет — FLiveLinkLensStaticData* LensData = StaticData->Cast<FLiveLinkLensStaticData>();
34 Вызывает check(LensData)
36 Объявляет — UCameraCalibrationSubsystem* const SubSystem = GEngine->GetEngineSubsystem<UCameraCalibrationSubsystem>();
37 Если (SubSystem)
39   Объявляет — TSubclassOf<ULensModel> LensModelClass = SubSystem->GetRegisteredLensModel(LensData->LensModel);
41   Если (LensModelClass.Get())
43     Записывает в LensModel значение LensModelClass->GetDefaultObject<ULensModel>()
47 Если (LensModel)
49   Объявляет — const int32 ParameterCount = LensModel->GetNumParameters();
51   Ветка препроцессора — #if WITH_EDITOR
52     Объявляет — TArray<FText> ParameterDisplayNames = LensModel->GetParameterDisplayNames();
53     Вызывает check(ParameterDisplayNames.Num() == ParameterCount)
56   Цикл — for (int32 Index = 0; Index < ParameterCount; ++Index)
58     Ветка препроцессора — #if WITH_EDITOR
59       Вызывает MovieSceneLiveLinkSectionUtils::CreateChannelEditor(ParameterDisplayNames[Index], SubSectionData.Properties[0].FloatChannel[InChannelIndex], StartIndex + InChannelIndex, TMovieSceneExternalValue<float>(), OutChannelMask, OutChannelData)
60       Ветка препроцессора — #else
61         Вызывает OutChannelData.Add(SubSectionData.Properties[0].FloatChannel[InChannelIndex])
64     Операция — ++InChannelIndex
68 Возвращает InChannelIndex
```

<a id="sym-886069"></a>

## UMovieSceneLiveLinkSubSectionLensRole::CreatePropertiesChannel

Plugins/VirtualProduction/LiveLinkLens/Source/LiveLinkLens/Private/MovieSceneLiveLinkSubSectionLensRole.cpp, строка 71 · function

```
void UMovieSceneLiveLinkSubSectionLensRole::CreatePropertiesChannel()
```

AST · строки 71–101

```
74 Объявляет — ULensModel* LensModel = nullptr;
75 Объявляет — FLiveLinkLensStaticData* LensData = StaticData->Cast<FLiveLinkLensStaticData>();
76 Вызывает check(LensData)
78 Объявляет — UCameraCalibrationSubsystem* const SubSystem = GEngine->GetEngineSubsystem<UCameraCalibrationSubsystem>();
79 Если (SubSystem)
81   Объявляет — TSubclassOf<ULensModel> LensModelClass = SubSystem->GetRegisteredLensModel(LensData->LensModel);
83   Если (LensModelClass.Get())
85     Записывает в LensModel значение LensModelClass->GetDefaultObject<ULensModel>()
89 Если (LensModel)
91   Объявляет — const int32 ParameterCount = LensModel->GetNumParameters();
92   Если (ParameterCount > 0)
94     Объявляет — const FName PropertyName = GET_MEMBER_NAME_CHECKED(FLiveLinkLensFrameData, DistortionParameters);
95     Вызывает SubSectionData.Properties.SetNum(1)
96     Записывает в SubSectionData.Properties[0].PropertyName значение PropertyName
97     Записывает в PropertyHandler значение LiveLinkPropertiesUtils::CreatePropertyHandler(*FLiveLinkLensFrameData::StaticStruct(), &SubSectionData.Properties[0])
98     Вызывает PropertyHandler->CreateChannels(*FLiveLinkLensFrameData::StaticStruct(), ParameterCount)
```

<a id="sym-886070"></a>

## UMovieSceneLiveLinkSubSectionLensRole::RecordFrame

Plugins/VirtualProduction/LiveLinkLens/Source/LiveLinkLens/Private/MovieSceneLiveLinkSubSectionLensRole.cpp, строка 103 · function

```
void UMovieSceneLiveLinkSubSectionLensRole::RecordFrame(FFrameNumber InFrameNumber,const FLiveLinkFrameDataStruct & InFrameData)
```

AST · строки 103–112

```
105 Объявляет — const FLiveLinkLensFrameData* LensFrameData = InFrameData.Cast<FLiveLinkLensFrameData>();
106 Вызывает check(LensFrameData)
108 Если (PropertyHandler.IsValid())
110   Вызывает PropertyHandler->RecordFrame(InFrameNumber, *FLiveLinkLensFrameData::StaticStruct(), InFrameData.GetBaseData())
```

<a id="sym-886071"></a>

## UMovieSceneLiveLinkSubSectionLensRole::FinalizeSection

Plugins/VirtualProduction/LiveLinkLens/Source/LiveLinkLens/Private/MovieSceneLiveLinkSubSectionLensRole.cpp, строка 114 · function

```
void UMovieSceneLiveLinkSubSectionLensRole::FinalizeSection(bool bInReduceKeys,const FKeyDataOptimizationParams & InOptimizationParams)
```

AST · строки 114–120

```
116 Если (PropertyHandler.IsValid())
118   Вызывает PropertyHandler->Finalize(bInReduceKeys, InOptimizationParams)
```

<a id="sym-886072"></a>

## UMovieSceneLiveLinkSubSectionLensRole::IsRoleSupported

Plugins/VirtualProduction/LiveLinkLens/Source/LiveLinkLens/Private/MovieSceneLiveLinkSubSectionLensRole.cpp, строка 122 · function

```
bool UMovieSceneLiveLinkSubSectionLensRole::IsRoleSupported(const TSubclassOf<ULiveLinkRole> & RoleToSupport) const
```

AST · строки 122–125

```
124 Возвращает (RoleToSupport->IsChildOf(ULiveLinkLensRole::StaticClass()))
```

<a id="sym-886073"></a>

## UMovieSceneLiveLinkSubSectionLensRole::Initialize

Plugins/VirtualProduction/LiveLinkLens/Source/LiveLinkLens/Private/MovieSceneLiveLinkSubSectionLensRole.h, строка 20 · prototype

```
void UMovieSceneLiveLinkSubSectionLensRole::Initialize(TSubclassOf<ULiveLinkRole> InSubjectRole,const TSharedPtr<FLiveLinkStaticDataStruct> & InStaticData)
```

[Разбор связанной реализации](symbols-0887.md#sym-886067)

<a id="sym-886074"></a>

## UMovieSceneLiveLinkSubSectionLensRole::CreateChannelProxy

Plugins/VirtualProduction/LiveLinkLens/Source/LiveLinkLens/Private/MovieSceneLiveLinkSubSectionLensRole.h, строка 21 · prototype

```
int32 UMovieSceneLiveLinkSubSectionLensRole::CreateChannelProxy(int32 InChannelIndex,TArray<bool> & OutChannelMask,FMovieSceneChannelProxyData & OutChannelData)
```

[Разбор связанной реализации](symbols-0887.md#sym-886068)

<a id="sym-886075"></a>

## UMovieSceneLiveLinkSubSectionLensRole::RecordFrame

Plugins/VirtualProduction/LiveLinkLens/Source/LiveLinkLens/Private/MovieSceneLiveLinkSubSectionLensRole.h, строка 22 · prototype

```
void UMovieSceneLiveLinkSubSectionLensRole::RecordFrame(FFrameNumber InFrameNumber,const FLiveLinkFrameDataStruct & InFrameData)
```

[Разбор связанной реализации](symbols-0887.md#sym-886070)

<a id="sym-886076"></a>

## UMovieSceneLiveLinkSubSectionLensRole::FinalizeSection

Plugins/VirtualProduction/LiveLinkLens/Source/LiveLinkLens/Private/MovieSceneLiveLinkSubSectionLensRole.h, строка 23 · prototype

```
void UMovieSceneLiveLinkSubSectionLensRole::FinalizeSection(bool bReduceKeys,const FKeyDataOptimizationParams & OptimizationParams)
```

[Разбор связанной реализации](symbols-0887.md#sym-886071)

<a id="sym-886077"></a>

## UMovieSceneLiveLinkSubSectionLensRole::IsRoleSupported

Plugins/VirtualProduction/LiveLinkLens/Source/LiveLinkLens/Private/MovieSceneLiveLinkSubSectionLensRole.h, строка 26 · prototype

```
bool UMovieSceneLiveLinkSubSectionLensRole::IsRoleSupported(const TSubclassOf<ULiveLinkRole> & RoleToSupport) const
```

[Разбор связанной реализации](symbols-0887.md#sym-886072)

<a id="sym-886078"></a>

## UMovieSceneLiveLinkSubSectionLensRole::CreatePropertiesChannel

Plugins/VirtualProduction/LiveLinkLens/Source/LiveLinkLens/Private/MovieSceneLiveLinkSubSectionLensRole.h, строка 29 · prototype

```
void UMovieSceneLiveLinkSubSectionLensRole::CreatePropertiesChannel()
```

[Разбор связанной реализации](symbols-0887.md#sym-886069)

<a id="sym-886079"></a>

## ULiveLinkLensController::OnEvaluateRegistered

Plugins/VirtualProduction/LiveLinkLens/Source/LiveLinkLens/Public/LiveLinkLensController.h, строка 21 · prototype

```
void ULiveLinkLensController::OnEvaluateRegistered()
```

[Разбор связанной реализации](symbols-0887.md#sym-886055)

Комментарий исходника

```
~ Begin ULiveLinkControllerBase interface
```

<a id="sym-886080"></a>

## ULiveLinkLensController::Tick

Plugins/VirtualProduction/LiveLinkLens/Source/LiveLinkLens/Public/LiveLinkLensController.h, строка 22 · prototype

```
void ULiveLinkLensController::Tick(float DeltaTime,const FLiveLinkSubjectFrameData & SubjectData)
```

[Разбор связанной реализации](symbols-0887.md#sym-886057)

<a id="sym-886081"></a>

## ULiveLinkLensController::IsRoleSupported

Plugins/VirtualProduction/LiveLinkLens/Source/LiveLinkLens/Public/LiveLinkLensController.h, строка 23 · prototype

```
bool ULiveLinkLensController::IsRoleSupported(const TSubclassOf<ULiveLinkRole> & RoleToSupport)
```

[Разбор связанной реализации](symbols-0887.md#sym-886059)

<a id="sym-886082"></a>

## ULiveLinkLensController::GetDesiredComponentClass

Plugins/VirtualProduction/LiveLinkLens/Source/LiveLinkLens/Public/LiveLinkLensController.h, строка 24 · prototype

```
TSubclassOf<UActorComponent> ULiveLinkLensController::GetDesiredComponentClass() const
```

[Разбор связанной реализации](symbols-0887.md#sym-886060)

<a id="sym-886083"></a>

## ULiveLinkLensController::SetAttachedComponent

Plugins/VirtualProduction/LiveLinkLens/Source/LiveLinkLens/Public/LiveLinkLensController.h, строка 25 · prototype

```
void ULiveLinkLensController::SetAttachedComponent(UActorComponent * ActorComponent)
```

[Разбор связанной реализации](symbols-0887.md#sym-886056)

<a id="sym-886084"></a>

## ULiveLinkLensController::Cleanup

Plugins/VirtualProduction/LiveLinkLens/Source/LiveLinkLens/Public/LiveLinkLensController.h, строка 26 · prototype

```
void ULiveLinkLensController::Cleanup()
```

[Разбор связанной реализации](symbols-0887.md#sym-886058)

<a id="sym-886085"></a>

## ULiveLinkLensController::PostLoad

Plugins/VirtualProduction/LiveLinkLens/Source/LiveLinkLens/Public/LiveLinkLensController.h, строка 30 · prototype

```
void ULiveLinkLensController::PostLoad()
```

[Разбор связанной реализации](symbols-0887.md#sym-886061)

Комментарий исходника

```
~ Begin UObject interface
```

<a id="sym-886086"></a>

## ULiveLinkLensRole::GetStaticDataStruct

Plugins/VirtualProduction/LiveLinkLens/Source/LiveLinkLens/Public/LiveLinkLensRole.h, строка 19 · prototype

```
UScriptStruct * ULiveLinkLensRole::GetStaticDataStruct() const
```

[Разбор связанной реализации](symbols-0887.md#sym-886062)

Комментарий исходника

```
~ Begin ULiveLinkRole interface
```

<a id="sym-886087"></a>

## ULiveLinkLensRole::GetFrameDataStruct

Plugins/VirtualProduction/LiveLinkLens/Source/LiveLinkLens/Public/LiveLinkLensRole.h, строка 20 · prototype

```
UScriptStruct * ULiveLinkLensRole::GetFrameDataStruct() const
```

[Разбор связанной реализации](symbols-0887.md#sym-886063)

<a id="sym-886088"></a>

## ULiveLinkLensRole::GetBlueprintDataStruct

Plugins/VirtualProduction/LiveLinkLens/Source/LiveLinkLens/Public/LiveLinkLensRole.h, строка 21 · prototype

```
UScriptStruct * ULiveLinkLensRole::GetBlueprintDataStruct() const
```

[Разбор связанной реализации](symbols-0887.md#sym-886064)

<a id="sym-886089"></a>

## ULiveLinkLensRole::InitializeBlueprintData

Plugins/VirtualProduction/LiveLinkLens/Source/LiveLinkLens/Public/LiveLinkLensRole.h, строка 23 · prototype

```
bool ULiveLinkLensRole::InitializeBlueprintData(const FLiveLinkSubjectFrameData & InSourceData,FLiveLinkBlueprintDataStruct & OutBlueprintData) const
```

[Разбор связанной реализации](symbols-0887.md#sym-886065)

<a id="sym-886090"></a>

## ULiveLinkLensRole::GetDisplayName

Plugins/VirtualProduction/LiveLinkLens/Source/LiveLinkLens/Public/LiveLinkLensRole.h, строка 25 · prototype

```
FText ULiveLinkLensRole::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0887.md#sym-886066)

<a id="sym-886091"></a>

## ULiveLinkMasterLockitSourceFactory::GetSourceDisplayName

Plugins/VirtualProduction/LiveLinkMasterLockit/Source/LiveLinkMasterLockit/Private/LiveLinkMasterLockitFactory.cpp, строка 11 · function

```
FText ULiveLinkMasterLockitSourceFactory::GetSourceDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "SourceDisplayName", "MasterLockit". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 11–14

```
13 Возвращает LOCTEXT("SourceDisplayName", "MasterLockit")
```

<a id="sym-886092"></a>

## ULiveLinkMasterLockitSourceFactory::GetSourceTooltip

Plugins/VirtualProduction/LiveLinkMasterLockit/Source/LiveLinkMasterLockit/Private/LiveLinkMasterLockitFactory.cpp, строка 16 · function

```
FText ULiveLinkMasterLockitSourceFactory::GetSourceTooltip() const
```

Возвращает результат LOCTEXT с аргументами "SourceTooltip", "Creates a connection to a MasterLockit metadata server". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 16–19

```
18 Возвращает LOCTEXT("SourceTooltip", "Creates a connection to a MasterLockit metadata server")
```

<a id="sym-886093"></a>

## ULiveLinkMasterLockitSourceFactory::BuildCreationPanel

Plugins/VirtualProduction/LiveLinkMasterLockit/Source/LiveLinkMasterLockit/Private/LiveLinkMasterLockitFactory.cpp, строка 21 · function

```
TSharedPtr<SWidget> ULiveLinkMasterLockitSourceFactory::BuildCreationPanel(FOnLiveLinkSourceCreated InOnLiveLinkSourceCreated) const
```

AST · строки 21–28

```
23 Если (OnBuildCreationPanel.IsBound())
25   Возвращает OnBuildCreationPanel.Execute(this, InOnLiveLinkSourceCreated)
27 Возвращает TSharedPtr<SWidget>()
```

<a id="sym-886094"></a>

## ULiveLinkMasterLockitSourceFactory::CreateSource

Plugins/VirtualProduction/LiveLinkMasterLockit/Source/LiveLinkMasterLockit/Private/LiveLinkMasterLockitFactory.cpp, строка 30 · function

```
TSharedPtr<ILiveLinkSource> ULiveLinkMasterLockitSourceFactory::CreateSource(const FString & ConnectionString) const
```

AST · строки 30–38

```
32 Объявляет — FLiveLinkMasterLockitConnectionSettings Settings;
33 Если (!ConnectionString.IsEmpty())
35   Вызывает FLiveLinkMasterLockitConnectionSettings::StaticStruct()->ImportText(*ConnectionString, &Settings, nullptr, EPropertyPortFlags::PPF_None, nullptr, FLiveLinkMasterLockitConnectionSettings::StaticStruct()->GetName(), true)
37 Возвращает MakeShared<FLiveLinkMasterLockitSource>(Settings)
```

<a id="sym-886095"></a>

## ULiveLinkMasterLockitSourceFactory::CreateConnectionString

Plugins/VirtualProduction/LiveLinkMasterLockit/Source/LiveLinkMasterLockit/Private/LiveLinkMasterLockitFactory.cpp, строка 40 · function

```
FString ULiveLinkMasterLockitSourceFactory::CreateConnectionString(const FLiveLinkMasterLockitConnectionSettings & Settings)
```

AST · строки 40–45

```
42 Объявляет — FString ConnectionString;
43 Вызывает FLiveLinkMasterLockitConnectionSettings::StaticStruct()->ExportText(ConnectionString, &Settings, nullptr, nullptr, EPropertyPortFlags::PPF_None, nullptr, true)
44 Возвращает ConnectionString
```

<a id="sym-886096"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/VirtualProduction/LiveLinkMasterLockit/Source/LiveLinkMasterLockit/Private/LiveLinkMasterLockitSource.cpp, строка 17 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogMasterLockitPlugin,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-886097"></a>

## FLiveLinkMasterLockitSource::FLiveLinkMasterLockitSource

Plugins/VirtualProduction/LiveLinkMasterLockit/Source/LiveLinkMasterLockit/Private/LiveLinkMasterLockitSource.cpp, строка 19 · function

```
FLiveLinkMasterLockitSource::FLiveLinkMasterLockitSource(FLiveLinkMasterLockitConnectionSettings InConnectionSettings)
```

AST · строки 19–26

```
20 Инициализирует — : SocketSubsystem(ISocketSubsystem::Get(PLATFORM_SOCKETSUBSYSTEM)) , ConnectionSettings(MoveTemp(InConnectionSettings)) , LastTimeDataReceived(0.0) , bReceivedData(false)
25 Записывает в SourceMachineName значение FText::Format(LOCTEXT("MasterLockitMachineName", "{0}:{1}"), FText::FromString(ConnectionSettings.IPAddress), FText::AsNumber(MasterLockitPortNumber, &FNumberFormattingOptions::DefaultNoGrouping()))
```

<a id="sym-886098"></a>

## FLiveLinkMasterLockitSource::~FLiveLinkMasterLockitSource

Plugins/VirtualProduction/LiveLinkMasterLockit/Source/LiveLinkMasterLockit/Private/LiveLinkMasterLockitSource.cpp, строка 28 · function

```
FLiveLinkMasterLockitSource::~FLiveLinkMasterLockitSource()
```

Передаёт управление RequestSourceShutdown без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 28–31

```
30 Вызывает RequestSourceShutdown()
```

<a id="sym-886099"></a>

## FLiveLinkMasterLockitSource::ReceiveClient

Plugins/VirtualProduction/LiveLinkMasterLockit/Source/LiveLinkMasterLockit/Private/LiveLinkMasterLockitSource.cpp, строка 33 · function

```
void FLiveLinkMasterLockitSource::ReceiveClient(ILiveLinkClient * InClient,FGuid InSourceGuid)
```

AST · строки 33–53

```
35 Записывает в Client значение InClient
37 Записывает в SubjectKey значение FLiveLinkSubjectKey(InSourceGuid, ConnectionSettings.SubjectName)
39 Объявляет — FLiveLinkStaticDataStruct MasterLockitStaticDataStruct(FLiveLinkCameraStaticData::StaticStruct());
40 Объявляет — FLiveLinkCameraStaticData* MasterLockitStaticData = MasterLockitStaticDataStruct.Cast<FLiveLinkCameraStaticData>();
42 Записывает в MasterLockitStaticData->bIsFocalLengthSupported значение true
43 Записывает в MasterLockitStaticData->bIsApertureSupported значение true
44 Записывает в MasterLockitStaticData->bIsFocusDistanceSupported значение true
46 Записывает в MasterLockitStaticData->bIsFieldOfViewSupported значение false
47 Записывает в MasterLockitStaticData->bIsAspectRatioSupported значение false
48 Записывает в MasterLockitStaticData->bIsProjectionModeSupported значение false
50 Вызывает Client->PushSubjectStaticData_AnyThread(SubjectKey, ULiveLinkCameraRole::StaticClass(), MoveTemp(MasterLockitStaticDataStruct))
52 Вызывает OpenConnection()
```

<a id="sym-886100"></a>

## FLiveLinkMasterLockitSource::OnHandshakeEstablished_AnyThread

Plugins/VirtualProduction/LiveLinkMasterLockit/Source/LiveLinkMasterLockit/Private/LiveLinkMasterLockitSource.cpp, строка 55 · function

```
void FLiveLinkMasterLockitSource::OnHandshakeEstablished_AnyThread()
```

Выполняет присваивание bReceivedData из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 55–58

```
57 Записывает в bReceivedData значение true
```

<a id="sym-886101"></a>

## FLiveLinkMasterLockitSource::IsSourceStillValid

Plugins/VirtualProduction/LiveLinkMasterLockit/Source/LiveLinkMasterLockit/Private/LiveLinkMasterLockitSource.cpp, строка 60 · function

```
bool FLiveLinkMasterLockitSource::IsSourceStillValid() const
```

AST · строки 60–72

```
62 Если (Socket->GetConnectionState() != ESocketConnectionState::SCS_Connected)
64   Возвращает false
66 Иначе
66   Если (bReceivedData == false)
68     Возвращает false
71 Возвращает true
```

<a id="sym-886102"></a>

## FLiveLinkMasterLockitSource::RequestSourceShutdown

Plugins/VirtualProduction/LiveLinkMasterLockit/Source/LiveLinkMasterLockit/Private/LiveLinkMasterLockitSource.cpp, строка 74 · function

```
bool FLiveLinkMasterLockitSource::RequestSourceShutdown()
```

AST · строки 74–89

```
76 Если (MessageThread)
78   Вызывает MessageThread->Stop()
79   Вызывает MessageThread.Reset()
82 Если (Socket)
84   Вызывает SocketSubsystem->DestroySocket(Socket)
85   Записывает в Socket значение nullptr
88 Возвращает true
```

<a id="sym-886103"></a>

## FLiveLinkMasterLockitSource::GetSourceType

Plugins/VirtualProduction/LiveLinkMasterLockit/Source/LiveLinkMasterLockit/Private/LiveLinkMasterLockitSource.cpp, строка 91 · function

```
FText FLiveLinkMasterLockitSource::GetSourceType() const
```

Возвращает результат LOCTEXT с аргументами "MasterLockitSourceType", "MasterLockit". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 91–94

```
93 Возвращает LOCTEXT("MasterLockitSourceType", "MasterLockit")
```

<a id="sym-886104"></a>

## FLiveLinkMasterLockitSource::GetSourceStatus

Plugins/VirtualProduction/LiveLinkMasterLockit/Source/LiveLinkMasterLockit/Private/LiveLinkMasterLockitSource.cpp, строка 96 · function

```
FText FLiveLinkMasterLockitSource::GetSourceStatus() const
```

AST · строки 96–111

```
98 Если (Socket->GetConnectionState() == ESocketConnectionState::SCS_ConnectionError)
100   Возвращает LOCTEXT("FailedConnectionStatus", "Failed to connect")
102 Иначе
102   Если (bReceivedData == false)
104     Возвращает LOCTEXT("InvalidConnectionStatus", "Connected...waiting for handshake")
106   Иначе
106     Если (FPlatformTime::Seconds() - LastTimeDataReceived > DataReceivedTimeout)
108       Возвращает LOCTEXT("WaitingForDataStatus", "Connected...waiting for data")
110 Возвращает LOCTEXT("ActiveStatus", "Active")
```

<a id="sym-886105"></a>

## FLiveLinkMasterLockitSource::OpenConnection

Plugins/VirtualProduction/LiveLinkMasterLockit/Source/LiveLinkMasterLockit/Private/LiveLinkMasterLockitSource.cpp, строка 113 · function

```
void FLiveLinkMasterLockitSource::OpenConnection()
```

AST · строки 113–153

```
115 Вызывает check(!Socket)
118 Записывает в Socket значение SocketSubsystem->CreateSocket(NAME_Stream, TEXT("MasterLockit Socket"), FNetworkProtocolTypes::IPv4)
119 Вызывает Socket->SetNonBlocking(true)
120 Вызывает Socket->SetNoDelay(true)
121 Вызывает Socket->SetRecvErr(true)
123 Объявляет — FIPv4Address IPAddr;
124 Если (FIPv4Address::Parse(ConnectionSettings.IPAddress, IPAddr) == false)
126   Вызывает UE_LOGF(LogMasterLockitPlugin, Warning, "Ill-formed IP Address")
127   Завершает вызов без значения
130 Объявляет — uint16 PortNumber = MasterLockitPortNumber;
132 Объявляет — FIPv4Endpoint Endpoint = FIPv4Endpoint(IPAddr, PortNumber);
133 Объявляет — TSharedRef<FInternetAddr> Addr = Endpoint.ToInternetAddr();
135 Если (!Socket->Connect(*Addr))
137   Вызывает UE_LOGF(LogMasterLockitPlugin, Warning, "Could not connect the client socket to %ls:%d", *IPAddr.ToString(), PortNumber)
138   Завершает вызов без значения
141 Если (Socket->GetConnectionState() == ESocketConnectionState::SCS_ConnectionError)
143   Вызывает UE_LOGF(LogMasterLockitPlugin, Warning, "Could not connect the client socket to %ls:%d", *IPAddr.ToString(), PortNumber)
144   Завершает вызов без значения
147 Записывает в MessageThread значение MakeUnique<FMasterLockitMessageThread>(Socket)
149 Вызывает MessageThread->OnHandshakeEstablished_AnyThread().BindRaw(this, &FLiveLinkMasterLockitSource::OnHandshakeEstablished_AnyThread)
150 Вызывает MessageThread->OnFrameDataReady_AnyThread().BindRaw(this, &FLiveLinkMasterLockitSource::OnFrameDataReady_AnyThread)
152 Вызывает MessageThread->Start()
```

<a id="sym-886106"></a>

## FLiveLinkMasterLockitSource::OnFrameDataReady_AnyThread

Plugins/VirtualProduction/LiveLinkMasterLockit/Source/LiveLinkMasterLockit/Private/LiveLinkMasterLockitSource.cpp, строка 155 · function

```
void FLiveLinkMasterLockitSource::OnFrameDataReady_AnyThread(FLensPacket InData)
```

AST · строки 155–169

```
157 Объявляет — FLiveLinkFrameDataStruct LensFrameDataStruct(FLiveLinkCameraFrameData::StaticStruct());
158 Объявляет — FLiveLinkCameraFrameData* LensFrameData = LensFrameDataStruct.Cast<FLiveLinkCameraFrameData>();
160 Записывает в LastTimeDataReceived значение FPlatformTime::Seconds()
161 Записывает в LensFrameData->WorldTime значение LastTimeDataReceived.load()
162 Записывает в LensFrameData->MetaData.SceneTime значение InData.FrameTime
163 Записывает в LensFrameData->FocusDistance значение InData.FocusDistance
164 Записывает в LensFrameData->FocalLength значение InData.FocalLength
165 Записывает в LensFrameData->Aperture значение InData.Aperture
166 Записывает в LensFrameData->FieldOfView значение InData.HorizontalFOV
168 Вызывает Client->PushSubjectFrameData_AnyThread(SubjectKey, MoveTemp(LensFrameDataStruct))
```

<a id="sym-886107"></a>

## FLiveLinkMasterLockitSource::FLiveLinkMasterLockitSource

Plugins/VirtualProduction/LiveLinkMasterLockit/Source/LiveLinkMasterLockit/Private/LiveLinkMasterLockitSource.h, строка 25 · prototype

```
FLiveLinkMasterLockitSource::FLiveLinkMasterLockitSource(FLiveLinkMasterLockitConnectionSettings ConnectionSettings)
```

[Разбор связанной реализации](symbols-0887.md#sym-886097)

<a id="sym-886108"></a>

## FLiveLinkMasterLockitSource::~FLiveLinkMasterLockitSource

Plugins/VirtualProduction/LiveLinkMasterLockit/Source/LiveLinkMasterLockit/Private/LiveLinkMasterLockitSource.h, строка 26 · prototype

```
FLiveLinkMasterLockitSource::~FLiveLinkMasterLockitSource()
```

[Разбор связанной реализации](symbols-0887.md#sym-886098)

<a id="sym-886109"></a>

## FLiveLinkMasterLockitSource::ReceiveClient

Plugins/VirtualProduction/LiveLinkMasterLockit/Source/LiveLinkMasterLockit/Private/LiveLinkMasterLockitSource.h, строка 29 · prototype

```
void FLiveLinkMasterLockitSource::ReceiveClient(ILiveLinkClient * InClient,FGuid InSourceGuid)
```

[Разбор связанной реализации](symbols-0887.md#sym-886099)

Комментарий исходника

```
Begin ILiveLinkSource Implementation
```

<a id="sym-886110"></a>

## FLiveLinkMasterLockitSource::IsSourceStillValid

Plugins/VirtualProduction/LiveLinkMasterLockit/Source/LiveLinkMasterLockit/Private/LiveLinkMasterLockitSource.h, строка 31 · prototype

```
bool FLiveLinkMasterLockitSource::IsSourceStillValid() const
```

[Разбор связанной реализации](symbols-0887.md#sym-886101)

<a id="sym-886111"></a>

## FLiveLinkMasterLockitSource::RequestSourceShutdown

Plugins/VirtualProduction/LiveLinkMasterLockit/Source/LiveLinkMasterLockit/Private/LiveLinkMasterLockitSource.h, строка 33 · prototype

```
bool FLiveLinkMasterLockitSource::RequestSourceShutdown()
```

[Разбор связанной реализации](symbols-0887.md#sym-886102)

<a id="sym-886112"></a>

## FLiveLinkMasterLockitSource::GetSourceType

Plugins/VirtualProduction/LiveLinkMasterLockit/Source/LiveLinkMasterLockit/Private/LiveLinkMasterLockitSource.h, строка 35 · prototype

```
FText FLiveLinkMasterLockitSource::GetSourceType() const
```

[Разбор связанной реализации](symbols-0887.md#sym-886103)

<a id="sym-886113"></a>

## FLiveLinkMasterLockitSource::GetSourceMachineName

Plugins/VirtualProduction/LiveLinkMasterLockit/Source/LiveLinkMasterLockit/Private/LiveLinkMasterLockitSource.h, строка 36 · function

```
FText FLiveLinkMasterLockitSource::GetSourceMachineName() const
```

AST · строки 36–36

```
36 Возвращает SourceMachineName
```

<a id="sym-886114"></a>

## FLiveLinkMasterLockitSource::GetSourceStatus

Plugins/VirtualProduction/LiveLinkMasterLockit/Source/LiveLinkMasterLockit/Private/LiveLinkMasterLockitSource.h, строка 37 · prototype

```
FText FLiveLinkMasterLockitSource::GetSourceStatus() const
```

[Разбор связанной реализации](symbols-0887.md#sym-886104)

<a id="sym-886115"></a>

## FLiveLinkMasterLockitSource::GetSettingsClass

Plugins/VirtualProduction/LiveLinkMasterLockit/Source/LiveLinkMasterLockit/Private/LiveLinkMasterLockitSource.h, строка 39 · function

```
TSubclassOf<ULiveLinkSourceSettings> FLiveLinkMasterLockitSource::GetSettingsClass() const
```

Возвращает результат ULiveLinkMasterLockitSourceSettings::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–39

```
39 Возвращает ULiveLinkMasterLockitSourceSettings::StaticClass()
```

<a id="sym-886116"></a>

## FLiveLinkMasterLockitSource::OpenConnection

Plugins/VirtualProduction/LiveLinkMasterLockit/Source/LiveLinkMasterLockit/Private/LiveLinkMasterLockitSource.h, строка 43 · prototype

```
void FLiveLinkMasterLockitSource::OpenConnection()
```

[Разбор связанной реализации](symbols-0887.md#sym-886105)

<a id="sym-886117"></a>

## FLiveLinkMasterLockitSource::OnHandshakeEstablished_AnyThread

Plugins/VirtualProduction/LiveLinkMasterLockit/Source/LiveLinkMasterLockit/Private/LiveLinkMasterLockitSource.h, строка 44 · prototype

```
void FLiveLinkMasterLockitSource::OnHandshakeEstablished_AnyThread()
```

[Разбор связанной реализации](symbols-0887.md#sym-886100)

<a id="sym-886118"></a>

## FLiveLinkMasterLockitSource::OnFrameDataReady_AnyThread

Plugins/VirtualProduction/LiveLinkMasterLockit/Source/LiveLinkMasterLockit/Private/LiveLinkMasterLockitSource.h, строка 45 · prototype

```
void FLiveLinkMasterLockitSource::OnFrameDataReady_AnyThread(FLensPacket InData)
```

[Разбор связанной реализации](symbols-0887.md#sym-886106)

<a id="sym-886119"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/VirtualProduction/LiveLinkMasterLockit/Source/LiveLinkMasterLockit/Private/MasterLockitMessageThread.cpp, строка 15 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogMasterLockitMessageThread,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-886120"></a>

## FMasterLockitMessageThread::FMasterLockitMessageThread

Plugins/VirtualProduction/LiveLinkMasterLockit/Source/LiveLinkMasterLockit/Private/MasterLockitMessageThread.cpp, строка 38 · function

```
FMasterLockitMessageThread::FMasterLockitMessageThread(FSocket * InSocket)
```

AST · строки 38–41

```
38 Инициализирует — : Socket(InSocket)
40 Пустое тело функции.
```

<a id="sym-886121"></a>

## FMasterLockitMessageThread::~FMasterLockitMessageThread

Plugins/VirtualProduction/LiveLinkMasterLockit/Source/LiveLinkMasterLockit/Private/MasterLockitMessageThread.cpp, строка 43 · function

```
FMasterLockitMessageThread::~FMasterLockitMessageThread()
```

AST · строки 43–49

```
45 Если (Thread != nullptr)
47   Вызывает Thread->Kill(true)
```

<a id="sym-886122"></a>

## FMasterLockitMessageThread::Start

Plugins/VirtualProduction/LiveLinkMasterLockit/Source/LiveLinkMasterLockit/Private/MasterLockitMessageThread.cpp, строка 51 · function

```
void FMasterLockitMessageThread::Start()
```

AST · строки 51–54

```
53 Вызывает Thread.Reset(FRunnableThread::Create(this, TEXT("MasterLockit TCP Message Thread"), ThreadStackSize, TPri_AboveNormal))
```

<a id="sym-886123"></a>

## FMasterLockitMessageThread::Init

Plugins/VirtualProduction/LiveLinkMasterLockit/Source/LiveLinkMasterLockit/Private/MasterLockitMessageThread.cpp, строка 56 · function

```
bool FMasterLockitMessageThread::Init()
```

AST · строки 56–60

```
58 Записывает в bIsThreadRunning значение true
59 Возвращает true
```

<a id="sym-886124"></a>

## FMasterLockitMessageThread::Stop

Plugins/VirtualProduction/LiveLinkMasterLockit/Source/LiveLinkMasterLockit/Private/MasterLockitMessageThread.cpp, строка 62 · function

```
void FMasterLockitMessageThread::Stop()
```

Выполняет присваивание bIsThreadRunning из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 62–65

```
64 Записывает в bIsThreadRunning значение false
```

<a id="sym-886125"></a>

## FMasterLockitMessageThread::Run

Plugins/VirtualProduction/LiveLinkMasterLockit/Source/LiveLinkMasterLockit/Private/MasterLockitMessageThread.cpp, строка 67 · function

```
uint32 FMasterLockitMessageThread::Run()
```

AST · строки 67–130

```
70 Объявляет — FArrayReader ReceiveBuffer;
71 Вызывает ReceiveBuffer.SetNumZeroed(ReceiveBufferSize)
73 Вызывает Packet.SetNumZeroed(ReceiveBufferSize)
75 Объявляет — uint32 ReceiveBufferTail = ReceiveBuffer.Tell();
76 Объявляет — int32 NumBytesReceived = 0;
79 Вызывает GenerateFrameRateMap()
81 Цикл с условием — while (bIsThreadRunning)
83   Если (Socket->Recv(ReceiveBuffer.GetData() + ReceiveBufferTail, ReceiveBuffer.Num() - ReceiveBufferTail, NumBytesReceived))
85     Обновляет ReceiveBufferTail операцией += с NumBytesReceived
88     Цикл с условием — while (true)
92       Если (ReceiveBufferTail < sizeof(uint32))
94         Выходит из ближайшего цикла или switch — break;
98       Объявляет — uint32 PacketLength;
99       Операция — ReceiveBuffer << PacketLength
100       Обновляет PacketLength операцией += с sizeof(uint32)
102       Вызывает ReceiveBuffer.Seek(0)
105       Если (PacketLength > ReceiveBufferTail)
107         Выходит из ближайшего цикла или switch — break;
111       Вызывает ReceiveBuffer.Serialize(Packet.GetData(), PacketLength)
114       Вызывает ReceiveBuffer.RemoveAt(0, PacketLength, EAllowShrinking::No)
115       Вызывает ReceiveBuffer.AddZeroed(PacketLength)
116       Вызывает ReceiveBuffer.Seek(0)
118       Обновляет ReceiveBufferTail операцией -= с PacketLength
120       Вызывает ParsePacket(Packet)
123   Иначе
123     Если (Socket->GetConnectionState() == ESocketConnectionState::SCS_ConnectionError)
125       Выходит из ближайшего цикла или switch — break;
129 Возвращает 0
```

<a id="sym-886126"></a>

## FMasterLockitMessageThread::ParsePacket

Plugins/VirtualProduction/LiveLinkMasterLockit/Source/LiveLinkMasterLockit/Private/MasterLockitMessageThread.cpp, строка 132 · function

```
void FMasterLockitMessageThread::ParsePacket(FArrayReader & InPacketData)
```

AST · строки 132–440

```
134 Вызывает InPacketData.Seek(0)
135 Объявляет — uint32 PacketSize = InPacketData.TotalSize();
136 Вызывает check(PacketSize > 0)
138 Объявляет — uint32 MessageSize;
139 Операция — InPacketData << MessageSize
140 Обновляет MessageSize операцией += с sizeof(uint32)
142 Объявляет — EMasterLockitMessageType MessageType;
143 Операция — InPacketData << MessageType
145 Выбор ветви — switch (MessageType)
147   Ветка EMasterLockitMessageType::ServerToClientHandshake
149     Объявляет — EServerHandshakeMessageCode MessageCode;
150     Операция — InPacketData << MessageCode
152     Выбор ветви — switch (MessageCode)
154       Ветка EServerHandshakeMessageCode::Challenge
156         Вызывает InitiateHandshake()
157         Выходит из ближайшего цикла или switch — break;
159       Ветка EServerHandshakeMessageCode::Success
161         Вызывает HandshakeEstablishedDelegate.ExecuteIfBound()
163         Вызывает SubscribeToDeviceMetadataUpdates(EMasterLockitDeviceType::TimecodeGenerator)
164         Вызывает SubscribeToDeviceMetadataUpdates(EMasterLockitDeviceType::Lens)
166         Выходит из ближайшего цикла или switch — break;
168       Ветка EServerHandshakeMessageCode::Failure
170         Выходит из ближайшего цикла или switch — break;
172       Ветка default
174         Выходит из ближайшего цикла или switch — break;
178     Выходит из ближайшего цикла или switch — break;
180   Ветка EMasterLockitMessageType::ServerToClientDataRequest
182     Объявляет — EServerDataRequestMessageCode MessageCode;
183     Операция — InPacketData << MessageCode
185     Выбор ветви — switch (MessageCode)
187       Ветка EServerDataRequestMessageCode::DataEvent
189         Вызывает InPacketData.Seek(0)
190         Вызывает AcknowledgeMessageFromServer(InPacketData, MessageSize)
191         Выходит из ближайшего цикла или switch — break;
193       Ветка EServerDataRequestMessageCode::Ping
195         Вызывает InPacketData.Seek(0)
196         Вызывает AcknowledgeMessageFromServer(InPacketData, MessageSize)
197         Выходит из ближайшего цикла или switch — break;
199       Ветка default
201         Выходит из ближайшего цикла или switch — break;
205     Выходит из ближайшего цикла или switch — break;
207   Ветка EMasterLockitMessageType::ServerToClientNotification
209     Объявляет — EServerNotificationMessageCode MessageCode;
210     Операция — InPacketData << MessageCode
212     Объявляет — uint64 DeviceID;
213     Операция — InPacketData << DeviceID
215     Объявляет — EMasterLockitDeviceType DeviceType;
216     Операция — InPacketData << DeviceType
218     Выбор ветви — switch (MessageCode)
220       Ветка EServerNotificationMessageCode::DeviceAppeared
222         Если (!DetectedDevices.Contains(DeviceID))
224           Объявляет — FMasterLockitDevice NewDevice;
225           Записывает в NewDevice.DeviceType значение DeviceType
226           Вызывает DetectedDevices.Add(DeviceID, NewDevice)
229         Записывает в DetectedDevices[DeviceID].bHasAppeared значение true
231         Вызывает SubscribeToVolatileDataUpdates(DeviceID, DeviceType)
233         Выходит из ближайшего цикла или switch — break;
235       Ветка EServerNotificationMessageCode::DeviceDisappeared
238         Выходит из ближайшего цикла или switch — break;
240       Ветка EServerNotificationMessageCode::DeviceMetaEvent
242         Объявляет — uint32 PayloadSize = MessageSize - InPacketData.Tell();
243         Объявляет — TArray<ANSICHAR> Payload;
244         Вызывает Payload.SetNumUninitialized(PayloadSize)
245         Вызывает InPacketData.Serialize(Payload.GetData(), PayloadSize)
247         Если (!DetectedDevices.Contains(DeviceID))
249           Объявляет — FMasterLockitDevice NewDevice;
250           Записывает в NewDevice.DeviceType значение DeviceType
251           Вызывает DetectedDevices.Add(DeviceID, NewDevice)
254         Объявляет — FMasterLockitDevice& Device = DetectedDevices[DeviceID];
257         Объявляет — TSharedPtr<FJsonObject> JsonObject = MakeShared<FJsonObject>();
258         Объявляет — FString JsonString = Payload.GetData();
259         Вызывает JsonString.RemoveAt(Payload.Num(), JsonString.Len() + 1 - Payload.Num())
260         Объявляет — TSharedRef<TJsonReader<>> JsonReader = TJsonReaderFactory<>::Create(JsonString);
261         Вызывает FJsonSerializer::Deserialize(JsonReader, JsonObject)
264         Если (!JsonObject->HasField(FMasterLockitProtocol::CommonCategoryString) || !JsonObject->HasField(FMasterLockitProtocol::VendorDataCategoryString))
267           Выходит из ближайшего цикла или switch — break;
270         Объявляет — const TSharedPtr<FJsonObject>& commonData = JsonObject->GetFieldUntyped(FMasterLockitProtocol::CommonCategoryString)->AsObject();
271         Объявляет — const TSharedPtr<FJsonObject>& vendorData = JsonObject->GetFieldUntyped(FMasterLockitProtocol::VendorDataCategoryString)->AsObject();
273         Выбор ветви — switch (DeviceType)
275           Ветка EMasterLockitDeviceType::Lens
277             Если (Device.bHasAppeared)
279               Вызывает SubscribeToVolatileDataUpdates(DeviceID, DeviceType)
282             Вызывает vendorData->TryGetStringField(FMasterLockitProtocol::ManufacturerNameString, Device.ManufacturerName)
283             Вызывает vendorData->TryGetStringField(FMasterLockitProtocol::SerialNumberString, Device.SerialNumber)
284             Вызывает vendorData->TryGetStringField(FMasterLockitProtocol::LensTypeNameString, Device.LensName)
286             Объявляет — FString FirmwareVersionString;
287             Если (vendorData->TryGetStringField(FMasterLockitProtocol::FirmwareVersionString, FirmwareVersionString))
289               Объявляет — TArray<FString> Tokens;
290               Вызывает FirmwareVersionString.ParseIntoArray(Tokens, TEXT("."), true)
291               Если (Tokens.Num() == 2)
293                 Записывает в Device.FirmwareMajorVersion значение FCString::Atoi(*Tokens[0])
294                 Записывает в Device.FirmwareMinorVersion значение FCString::Atoi(*Tokens[1])
298             Объявляет — FString UnitTypeString;
299             Если (vendorData->TryGetStringField(FMasterLockitProtocol::UnitTypeString, UnitTypeString))
301               Если (UnitTypeString == FMasterLockitProtocol::ImperialUnitString)
303                 Записывает в Device.UnitType значение EMasterLockitUnitType::Imperial
305               Иначе
307                 Записывает в Device.UnitType значение EMasterLockitUnitType::Metric
311             Объявляет — FString LensTypeString;
312             Если (vendorData->TryGetStringField(FMasterLockitProtocol::LensTypeString, LensTypeString))
314               Если (LensTypeString == FMasterLockitProtocol::PrimeLensString)
316                 Записывает в Device.LensType значение EMasterLockitLensType::Prime
318               Иначе
320                 Записывает в Device.LensType значение EMasterLockitLensType::Zoom
324             Выходит из ближайшего цикла или switch — break;
326           Ветка EMasterLockitDeviceType::TimecodeGenerator
328             Объявляет — bool bIsConnected;
329             Если (commonData->TryGetBoolField(FMasterLockitProtocol::ConnectedStatusString, bIsConnected))
331               Если (!bIsConnected)
333                 Выходит из ближайшего цикла или switch — break;
336               Объявляет — FString FrameRateString;
337               Если (vendorData->TryGetStringField(FMasterLockitProtocol::FrameRateString, FrameRateString))
339                 Если (FrameRates.Contains(FrameRateString))
341                   Записывает в MasterLockitFrameRate значение FrameRates[FrameRateString]
345                 Объявляет — TArray<FString> Tokens;
346                 Вызывает FrameRateString.ParseIntoArray(Tokens, *FMasterLockitProtocol::FrameRateDelimiter, true)
347                 Если (Tokens.Last() == FMasterLockitProtocol::DropFrameRateString)
349                   Записывает в bIsDropFrameRate значение true
351                 Иначе
353                   Записывает в bIsDropFrameRate значение false
358             Выходит из ближайшего цикла или switch — break;
362         Выходит из ближайшего цикла или switch — break;
364       Ветка EServerNotificationMessageCode::VolatileDataEvent
366         Выбор ветви — switch (DeviceType)
368           Ветка EMasterLockitDeviceType::Camera
371             Выходит из ближайшего цикла или switch — break;
373           Ветка EMasterLockitDeviceType::SoundRecorder
376             Выходит из ближайшего цикла или switch — break;
378           Ветка EMasterLockitDeviceType::TimecodeGenerator
381             Выходит из ближайшего цикла или switch — break;
383           Ветка EMasterLockitDeviceType::SlateInfoDevice
386             Выходит из ближайшего цикла или switch — break;
388           Ветка EMasterLockitDeviceType::Slate
391             Выходит из ближайшего цикла или switch — break;
393           Ветка EMasterLockitDeviceType::Storage
396             Выходит из ближайшего цикла или switch — break;
398           Ветка EMasterLockitDeviceType::Lens
400             Если (DetectedDevices.Contains(DeviceID))
402               Объявляет — FMasterLockitDevice Device = DetectedDevices[DeviceID];
403               Если (Device.ManufacturerName.Equals(FMasterLockitDevice::ZeissLensName))
405                 Вызывает ParseZeissLensData(InPacketData, Device)
409             Выходит из ближайшего цикла или switch — break;
411           Ветка default
413             Выходит из ближайшего цикла или switch — break;
417         Выходит из ближайшего цикла или switch — break;
419       Ветка default
423     Выходит из ближайшего цикла или switch — break;
425   Ветка EMasterLockitMessageType::ServerToClientAcknowledge
428     Выходит из ближайшего цикла или switch — break;
430   Ветка EMasterLockitMessageType::ServerToClientNegativeAcknowledge
433     Выходит из ближайшего цикла или switch — break;
435   Ветка default
437     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-886127"></a>

## FMasterLockitMessageThread::InitiateHandshake

Plugins/VirtualProduction/LiveLinkMasterLockit/Source/LiveLinkMasterLockit/Private/MasterLockitMessageThread.cpp, строка 442 · function

```
void FMasterLockitMessageThread::InitiateHandshake()
```

AST · строки 442–487

```
444 Объявляет — FArrayWriter ReplyMessage;
446 Объявляет — uint32 ZeroMessageLength = 0;
448 Объявляет — const EMasterLockitMessageType MessageType = EMasterLockitMessageType::ClientToServerHandshake;
450 Объявляет — int64 TimeStamp = FDateTime::UtcNow().ToUnixTimestamp();
452 Объявляет — uint64 DeviceID = 0xBABABABABABABABA;
454 Объявляет — FString Alias = FString(TEXT("Unreal Engine 4"));
456 Объявляет — const TArray<uint8> ProtocolVersions = { 0x01 };
457 Объявляет — int32 NumProtocolVersions = ProtocolVersions.Num();
459 Объявляет — constexpr uint32 APIKeyLength = 24;
460 Объявляет — TArray<uint8> APIKey;
461 Вызывает APIKey.SetNumUninitialized(APIKeyLength)
463 Объявляет — constexpr uint32 SignatureLength = 32;
464 Объявляет — TArray<uint8> Signature;
465 Вызывает Signature.SetNumUninitialized(SignatureLength)
467 Операция — ReplyMessage << ZeroMessageLength
468 Операция — ReplyMessage << MessageType
469 Операция — ReplyMessage << TimeStamp
470 Операция — ReplyMessage << DeviceID
471 Операция — ReplyMessage << Alias
472 Операция — ReplyMessage << NumProtocolVersions
474 Перебор — for (uint8 Version : ProtocolVersions)
476   Операция — ReplyMessage << Version
479 Вызывает ReplyMessage.Serialize(APIKey.GetData(), APIKey.Num())
480 Вызывает ReplyMessage.Serialize(Signature.GetData(), Signature.Num())
482 Объявляет — uint32 MessageLength = ReplyMessage.Num() - sizeof(ZeroMessageLength);
483 Вызывает ReplyMessage.Seek(0)
484 Операция — ReplyMessage << MessageLength
486 Вызывает SendMessageToServer(ReplyMessage)
```

<a id="sym-886128"></a>

## FMasterLockitMessageThread::AcknowledgeMessageFromServer

Plugins/VirtualProduction/LiveLinkMasterLockit/Source/LiveLinkMasterLockit/Private/MasterLockitMessageThread.cpp, строка 489 · function

```
void FMasterLockitMessageThread::AcknowledgeMessageFromServer(const TArray<uint8> InMessageFromServer,const uint32 InServerMessageLength)
```

AST · строки 489–522

```
498 Объявляет — uint32 ZeroMessageLength = 0;
500 Объявляет — EMasterLockitMessageType MessageType = EMasterLockitMessageType::ClientToServerAcknowledge;
502 Объявляет — constexpr uint32 HashLength = 20;
503 Объявляет — TArray<uint8> MessageFromServerSHA1;
504 Вызывает MessageFromServerSHA1.SetNumUninitialized(HashLength)
505 Вызывает FSHA1::HashBuffer(InMessageFromServer.GetData(), InServerMessageLength, MessageFromServerSHA1.GetData())
508 Объявляет — FArrayWriter Message;
509 Операция — Message << ZeroMessageLength
510 Операция — Message << MessageType
511 Вызывает Message.Serialize(MessageFromServerSHA1.GetData(), MessageFromServerSHA1.Num())
514 Объявляет — uint32 MessageLength = Message.Num() - sizeof(ZeroMessageLength);
517 Вызывает Message.Seek(0)
518 Операция — Message << MessageLength
521 Вызывает SendMessageToServer(Message)
```

<a id="sym-886129"></a>

## FMasterLockitMessageThread::SendMessageToServer

Plugins/VirtualProduction/LiveLinkMasterLockit/Source/LiveLinkMasterLockit/Private/MasterLockitMessageThread.cpp, строка 524 · function

```
void FMasterLockitMessageThread::SendMessageToServer(const FArrayWriter InMessageToSend)
```

AST · строки 524–533

```
526 Объявляет — int32 Sent;
527 Вызывает Socket->Send(InMessageToSend.GetData(), InMessageToSend.Num(), Sent)
529 Если (Sent != InMessageToSend.Num())
531   Вызывает UE_LOGF(LogMasterLockitMessageThread, Warning, "Full message was not sent to the MasterLockit server")
```

<a id="sym-886130"></a>

## FMasterLockitMessageThread::SubscribeToDeviceMetadataUpdates

Plugins/VirtualProduction/LiveLinkMasterLockit/Source/LiveLinkMasterLockit/Private/MasterLockitMessageThread.cpp, строка 535 · function

```
void FMasterLockitMessageThread::SubscribeToDeviceMetadataUpdates(const EMasterLockitDeviceType InDeviceType)
```

AST · строки 535–562

```
544 Объявляет — uint32 ZeroMessageLength = 0;
545 Объявляет — EMasterLockitMessageType MessageType = EMasterLockitMessageType::ClientToServerDataRequest;
546 Объявляет — EClientDataRequestMessageCode MessageCode = EClientDataRequestMessageCode::SubscribeDeviceUpdates;
549 Объявляет — FArrayWriter Message;
550 Операция — Message << ZeroMessageLength
551 Операция — Message << MessageType
552 Операция — Message << MessageCode
553 Операция — Message << InDeviceType
555 Объявляет — uint32 MessageLength = Message.Num() - sizeof(ZeroMessageLength);
556 Вызывает Message.Seek(0)
557 Операция — Message << MessageLength
559 Вызывает SendMessageToServer(Message)
561 Вызывает HashDataRequestMessage(Message, "Subscribe to Device Metadata Events")
```

<a id="sym-886131"></a>

## FMasterLockitMessageThread::SubscribeToVolatileDataUpdates

Plugins/VirtualProduction/LiveLinkMasterLockit/Source/LiveLinkMasterLockit/Private/MasterLockitMessageThread.cpp, строка 564 · function

```
void FMasterLockitMessageThread::SubscribeToVolatileDataUpdates(uint64 InDeviceID,const EMasterLockitDeviceType InDeviceType)
```

AST · строки 564–592

```
573 Объявляет — uint32 ZeroMessageLength = 0;
574 Объявляет — EMasterLockitMessageType MessageType = EMasterLockitMessageType::ClientToServerDataRequest;
575 Объявляет — EClientDataRequestMessageCode MessageCode = EClientDataRequestMessageCode::SubscribeVolatileDataUpdates;
578 Объявляет — FArrayWriter Message;
579 Операция — Message << ZeroMessageLength
580 Операция — Message << MessageType
581 Операция — Message << MessageCode
582 Операция — Message << InDeviceID
583 Операция — Message << InDeviceType
585 Объявляет — uint32 MessageLength = Message.Num() - sizeof(ZeroMessageLength);
586 Вызывает Message.Seek(0)
587 Операция — Message << MessageLength
589 Вызывает SendMessageToServer(Message)
591 Вызывает HashDataRequestMessage(Message, "Subscribe to Volatile Data Events")
```

<a id="sym-886132"></a>

## FMasterLockitMessageThread::HashDataRequestMessage

Plugins/VirtualProduction/LiveLinkMasterLockit/Source/LiveLinkMasterLockit/Private/MasterLockitMessageThread.cpp, строка 594 · function

```
void FMasterLockitMessageThread::HashDataRequestMessage(const FArrayWriter InMessage,const FString InRequestName)
```

AST · строки 594–602

```
596 Объявляет — constexpr uint32 HashLength = 20;
597 Объявляет — FArrayReader MessageHash;
598 Вызывает MessageHash.SetNumUninitialized(HashLength)
599 Вызывает FSHA1::HashBuffer(InMessage.GetData(), InMessage.Num(), MessageHash.GetData())
601 Вызывает DataRequests.Add(MessageHash, InRequestName)
```

<a id="sym-886133"></a>

## FMasterLockitMessageThread::ParseZeissLensData

Plugins/VirtualProduction/LiveLinkMasterLockit/Source/LiveLinkMasterLockit/Private/MasterLockitMessageThread.cpp, строка 604 · function

```
void FMasterLockitMessageThread::ParseZeissLensData(FArrayReader & InData,const FMasterLockitDevice & Device)
```

AST · строки 604–698

```
606 Объявляет — FLensPacket LensData;
609 Объявляет — uint32 TimeCodeSeconds;
610 Объявляет — uint16 TimeCodeFrames;
611 Объявляет — uint8 Tag;
613 Операция — InData << TimeCodeSeconds << TimeCodeFrames << Tag
615 Вызывает InData.Serialize(ZeissRawPacket.RawFocusDistance.GetData(), ZeissRawPacket.RawFocusDistance.Num())
616 Вызывает InData.Serialize(ZeissRawPacket.RawAperture.GetData(), ZeissRawPacket.RawAperture.Num())
617 Вызывает InData.Serialize(ZeissRawPacket.RawHorizontalFOV.GetData(), ZeissRawPacket.RawHorizontalFOV.Num())
618 Вызывает InData.Serialize(ZeissRawPacket.RawEntrancePupilPosition.GetData(), ZeissRawPacket.RawEntrancePupilPosition.Num())
619 Вызывает InData.Serialize(ZeissRawPacket.RawShadingData.GetData(), ZeissRawPacket.RawShadingData.Num())
620 Вызывает InData.Serialize(ZeissRawPacket.RawDistortionData.GetData(), ZeissRawPacket.RawDistortionData.Num())
623 Если (Tag != 'z')
625   Завершает вызов без значения
630 Записывает в ZeissRawPacket.RawFocusDistance[0] значение ZeissRawPacket.RawFocusDistance[0] & 0x3F
631 Записывает в ZeissRawPacket.RawFocusDistance[1] значение ZeissRawPacket.RawFocusDistance[1] & 0x3F
632 Записывает в ZeissRawPacket.RawFocusDistance[2] значение ZeissRawPacket.RawFocusDistance[2] & 0x3F
633 Записывает в ZeissRawPacket.RawFocusDistance[3] значение ZeissRawPacket.RawFocusDistance[3] & 0x3F
635 Записывает в LensData.FocusDistance значение (ZeissRawPacket.RawFocusDistance[0] << 18) + (ZeissRawPacket.RawFocusDistance[1] << 12) + (ZeissRawPacket.RawFocusDistance[2] << 6) + (ZeissRawPacket.RawFocusDistance[3])
638 Если (Device.UnitType == EMasterLockitUnitType::Imperial)
640   Записывает в LensData.FocusDistance значение LensData.FocusDistance / 10.0f
641   Записывает в LensData.FocusDistance значение LensData.FocusDistance * 2.54
643 Иначе
645   Записывает в LensData.FocusDistance значение LensData.FocusDistance / 10.0f
649 Записывает в LensData.Aperture значение (((ZeissRawPacket.RawAperture[1] & 0x40) << 7) + (ZeissRawPacket.RawAperture[0] & 0x7F)) / 10.0f
650 Объявляет — uint8 ApertureFraction = ZeissRawPacket.RawAperture[1] & 0x0F;
652 Обновляет LensData.Aperture операцией += с (ApertureFraction / 10.0f)
655 Записывает в LensData.HorizontalFOV значение ((ZeissRawPacket.RawHorizontalFOV[0] & 0x1F) << 6) + (ZeissRawPacket.RawHorizontalFOV[1] & 0x3F)
656 Обновляет LensData.HorizontalFOV операцией /= с 10.0f
659 Объявляет — bool bIsNegative = (((ZeissRawPacket.RawEntrancePupilPosition[0] & 0x20) >> 5) == 1);
660 Записывает в LensData.EntrancePupilPosition значение ((ZeissRawPacket.RawEntrancePupilPosition[0] & 0x0F) << 6) + (ZeissRawPacket.RawEntrancePupilPosition[1] & 0x3F)
661 Если (bIsNegative)
663   Обновляет LensData.EntrancePupilPosition операцией *= с -1
667 Записывает в LensData.ShadingData[0] значение ((ZeissRawPacket.RawShadingData[0] << 8) + ZeissRawPacket.RawShadingData[1]) / 10.0f
668 Записывает в LensData.ShadingData[1] значение ((ZeissRawPacket.RawShadingData[2] << 8) + ZeissRawPacket.RawShadingData[3]) / 10.0f
669 Записывает в LensData.ShadingData[2] значение ((ZeissRawPacket.RawShadingData[4] << 8) + ZeissRawPacket.RawShadingData[5]) / 10.0f
670 Записывает в LensData.ShadingData[3] значение ((ZeissRawPacket.RawShadingData[6] << 8) + ZeissRawPacket.RawShadingData[7]) / 10.0f
671 Записывает в LensData.ShadingData[4] значение ((ZeissRawPacket.RawShadingData[8] << 8) + ZeissRawPacket.RawShadingData[9]) / 10.0f
672 Записывает в LensData.ShadingData[5] значение ((ZeissRawPacket.RawShadingData[10] << 8) + ZeissRawPacket.RawShadingData[11]) / 10.0f
675 Записывает в LensData.DistortionData[0] значение int16((ZeissRawPacket.RawDistortionData[0] << 8) + ZeissRawPacket.RawDistortionData[1]) / 10.0f
676 Записывает в LensData.DistortionData[1] значение int16((ZeissRawPacket.RawDistortionData[2] << 8) + ZeissRawPacket.RawDistortionData[3]) / 10.0f
677 Записывает в LensData.DistortionData[2] значение int16((ZeissRawPacket.RawDistortionData[4] << 8) + ZeissRawPacket.RawDistortionData[5]) / 10.0f
678 Записывает в LensData.DistortionData[3] значение int16((ZeissRawPacket.RawDistortionData[6] << 8) + ZeissRawPacket.RawDistortionData[7]) / 10.0f
679 Записывает в LensData.DistortionData[4] значение int16((ZeissRawPacket.RawDistortionData[8] << 8) + ZeissRawPacket.RawDistortionData[9]) / 10.0f
680 Записывает в LensData.DistortionData[5] значение int16((ZeissRawPacket.RawDistortionData[10] << 8) + ZeissRawPacket.RawDistortionData[11]) / 10.0f
683 Если (((Device.FirmwareMajorVersion == 1) && (Device.FirmwareMinorVersion >= 71)) || (Device.FirmwareMajorVersion > 1))
685   Объявляет — constexpr float SensorSize = 24.9f;
686   Записывает в LensData.FocalLength значение (SensorSize / 2.f) / FMath::Tan(FMath::DegreesToRadians(LensData.HorizontalFOV / 2.f))
688 Иначе
690   Объявляет — const float SensorSize = FMath::Sqrt((36.0f * 36.0f) + (24.0f * 24.0f));
691   Записывает в LensData.FocalLength значение (SensorSize / 2.f) / FMath::Tan(FMath::DegreesToRadians(LensData.HorizontalFOV / 2.f))
694 Объявляет — FTimecode Timecode = FTimecode(TimeCodeSeconds + TimeCodeFrames / MasterLockitFrameRate.AsDecimal(), MasterLockitFrameRate, bIsDropFrameRate, false);
695 Записывает в LensData.FrameTime значение FQualifiedFrameTime(Timecode, MasterLockitFrameRate)
697 Вызывает FrameDataReadyDelegate.ExecuteIfBound(LensData)
```

<a id="sym-886134"></a>

## FMasterLockitMessageThread::GenerateFrameRateMap

Plugins/VirtualProduction/LiveLinkMasterLockit/Source/LiveLinkMasterLockit/Private/MasterLockitMessageThread.cpp, строка 700 · function

```
void FMasterLockitMessageThread::GenerateFrameRateMap()
```

AST · строки 700–714

```
702 Вызывает FrameRates.Add("FPS_23_976", FFrameRate(24000, 1001))
703 Вызывает FrameRates.Add("FPS_24", FFrameRate(24, 1))
704 Вызывает FrameRates.Add("FPS_25", FFrameRate(25, 1))
705 Вызывает FrameRates.Add("FPS_29_97", FFrameRate(30000, 1001))
706 Вызывает FrameRates.Add("FPS_29_97_DROP", FFrameRate(30000, 1001))
707 Вызывает FrameRates.Add("FPS_30", FFrameRate(30, 1))
708 Вызывает FrameRates.Add("FPS_47_952", FFrameRate(48000, 1001))
709 Вызывает FrameRates.Add("FPS_48", FFrameRate(48, 1))
710 Вызывает FrameRates.Add("FPS_50", FFrameRate(50, 1))
711 Вызывает FrameRates.Add("FPS_59_94", FFrameRate(60000, 1001))
712 Вызывает FrameRates.Add("FPS_59_94_DROP", FFrameRate(60000, 1001))
713 Вызывает FrameRates.Add("FPS_60", FFrameRate(60, 1))
```

<a id="sym-886135"></a>

## DECLARE_DELEGATE_OneParam

Plugins/VirtualProduction/LiveLinkMasterLockit/Source/LiveLinkMasterLockit/Private/MasterLockitMessageThread.h, строка 20 · prototype

```
DECLARE_DELEGATE_OneParam(FOnFrameDataReady,FLensPacket InData)
```

Явное объявление · строки 20–20

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnFrameDataReady,FLensPacket InData). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-886136"></a>

## DECLARE_DELEGATE

Plugins/VirtualProduction/LiveLinkMasterLockit/Source/LiveLinkMasterLockit/Private/MasterLockitMessageThread.h, строка 21 · prototype

```
DECLARE_DELEGATE(FOnHandshakeEstablished)
```

Явное объявление · строки 21–21

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnHandshakeEstablished). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-886137"></a>

## FMessageHash::FMessageHash

Plugins/VirtualProduction/LiveLinkMasterLockit/Source/LiveLinkMasterLockit/Private/MasterLockitMessageThread.h, строка 41 · function

```
FMessageHash::FMessageHash(TArray<uint8> InArray)
```

Выполняет присваивание Hash из InArray. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 41–41

```
41 Записывает в Hash значение InArray
```

<a id="sym-886138"></a>

## FMessageHash::operator ==

Plugins/VirtualProduction/LiveLinkMasterLockit/Source/LiveLinkMasterLockit/Private/MasterLockitMessageThread.h, строка 43 · function

```
bool FMessageHash::operator ==(const FMessageHash & OtherMessage) const
```

AST · строки 43–46

```
45 Возвращает (Hash == OtherMessage.Hash)
```

<a id="sym-886139"></a>

## GetTypeHash

Plugins/VirtualProduction/LiveLinkMasterLockit/Source/LiveLinkMasterLockit/Private/MasterLockitMessageThread.h, строка 49 · function

```
uint32 GetTypeHash(const FMessageHash & MessageHash)
```

AST · строки 49–52

```
51 Возвращает FCrc::MemCrc32(MessageHash.Hash.GetData(), MessageHash.Hash.Num())
```

<a id="sym-886140"></a>

## FZeissRawPacket::FZeissRawPacket

Plugins/VirtualProduction/LiveLinkMasterLockit/Source/LiveLinkMasterLockit/Private/MasterLockitMessageThread.h, строка 180 · function

```
FZeissRawPacket::FZeissRawPacket()
```

AST · строки 180–188

```
182 Вызывает RawFocusDistance.SetNumUninitialized(NumFocusDistanceBytes)
183 Вызывает RawAperture.SetNumUninitialized(NumApertureBytes)
184 Вызывает RawHorizontalFOV.SetNumUninitialized(NumHorizontalFOVBytes)
185 Вызывает RawEntrancePupilPosition.SetNumUninitialized(NumEntrancePupilBytes)
186 Вызывает RawShadingData.SetNumUninitialized(NumShadingBytes)
187 Вызывает RawDistortionData.SetNumUninitialized(NumDistortionBytes)
```

<a id="sym-886141"></a>

## FMasterLockitMessageThread::FMasterLockitMessageThread

Plugins/VirtualProduction/LiveLinkMasterLockit/Source/LiveLinkMasterLockit/Private/MasterLockitMessageThread.h, строка 220 · prototype

```
FMasterLockitMessageThread::FMasterLockitMessageThread(FSocket * InSocket)
```

[Разбор связанной реализации](symbols-0887.md#sym-886120)

<a id="sym-886142"></a>

## FMasterLockitMessageThread::~FMasterLockitMessageThread

Plugins/VirtualProduction/LiveLinkMasterLockit/Source/LiveLinkMasterLockit/Private/MasterLockitMessageThread.h, строка 221 · prototype

```
FMasterLockitMessageThread::~FMasterLockitMessageThread()
```

[Разбор связанной реализации](symbols-0887.md#sym-886121)

<a id="sym-886143"></a>

## FMasterLockitMessageThread::Start

Plugins/VirtualProduction/LiveLinkMasterLockit/Source/LiveLinkMasterLockit/Private/MasterLockitMessageThread.h, строка 223 · prototype

```
void FMasterLockitMessageThread::Start()
```

[Разбор связанной реализации](symbols-0887.md#sym-886122)

<a id="sym-886144"></a>

## FMasterLockitMessageThread::OnFrameDataReady_AnyThread

Plugins/VirtualProduction/LiveLinkMasterLockit/Source/LiveLinkMasterLockit/Private/MasterLockitMessageThread.h, строка 230 · function

```
FOnFrameDataReady & FMasterLockitMessageThread::OnFrameDataReady_AnyThread()
```

Границы Ctags · строки 230–233

```
232 Возвращает FrameDataReadyDelegate
```

<a id="sym-886145"></a>

## FMasterLockitMessageThread::OnHandshakeEstablished_AnyThread

Plugins/VirtualProduction/LiveLinkMasterLockit/Source/LiveLinkMasterLockit/Private/MasterLockitMessageThread.h, строка 235 · function

```
FOnHandshakeEstablished & FMasterLockitMessageThread::OnHandshakeEstablished_AnyThread()
```

Границы Ctags · строки 235–238

```
237 Возвращает HandshakeEstablishedDelegate
```

<a id="sym-886146"></a>

## FMasterLockitMessageThread::Init

Plugins/VirtualProduction/LiveLinkMasterLockit/Source/LiveLinkMasterLockit/Private/MasterLockitMessageThread.h, строка 243 · prototype

```
bool FMasterLockitMessageThread::Init()
```

[Разбор связанной реализации](symbols-0887.md#sym-886123)

Комментарий исходника

```
~ FRunnable Interface
```

<a id="sym-886147"></a>

## FMasterLockitMessageThread::Run

Plugins/VirtualProduction/LiveLinkMasterLockit/Source/LiveLinkMasterLockit/Private/MasterLockitMessageThread.h, строка 244 · prototype

```
uint32 FMasterLockitMessageThread::Run()
```

[Разбор связанной реализации](symbols-0887.md#sym-886125)

<a id="sym-886148"></a>

## FMasterLockitMessageThread::Stop

Plugins/VirtualProduction/LiveLinkMasterLockit/Source/LiveLinkMasterLockit/Private/MasterLockitMessageThread.h, строка 245 · prototype

```
void FMasterLockitMessageThread::Stop()
```

[Разбор связанной реализации](symbols-0887.md#sym-886124)

<a id="sym-886149"></a>

## FMasterLockitMessageThread::GenerateFrameRateMap

Plugins/VirtualProduction/LiveLinkMasterLockit/Source/LiveLinkMasterLockit/Private/MasterLockitMessageThread.h, строка 250 · prototype

```
void FMasterLockitMessageThread::GenerateFrameRateMap()
```

[Разбор связанной реализации](symbols-0887.md#sym-886134)

<a id="sym-886150"></a>

## FMasterLockitMessageThread::ParsePacket

Plugins/VirtualProduction/LiveLinkMasterLockit/Source/LiveLinkMasterLockit/Private/MasterLockitMessageThread.h, строка 252 · prototype

```
void FMasterLockitMessageThread::ParsePacket(FArrayReader & InData)
```

[Разбор связанной реализации](symbols-0887.md#sym-886126)

<a id="sym-886151"></a>

## FMasterLockitMessageThread::InitiateHandshake

Plugins/VirtualProduction/LiveLinkMasterLockit/Source/LiveLinkMasterLockit/Private/MasterLockitMessageThread.h, строка 254 · prototype

```
void FMasterLockitMessageThread::InitiateHandshake()
```

[Разбор связанной реализации](symbols-0887.md#sym-886127)

<a id="sym-886152"></a>

## FMasterLockitMessageThread::SendMessageToServer

Plugins/VirtualProduction/LiveLinkMasterLockit/Source/LiveLinkMasterLockit/Private/MasterLockitMessageThread.h, строка 256 · prototype

```
void FMasterLockitMessageThread::SendMessageToServer(const FArrayWriter InMessageToSend)
```

[Разбор связанной реализации](symbols-0887.md#sym-886129)

<a id="sym-886153"></a>

## FMasterLockitMessageThread::AcknowledgeMessageFromServer

Plugins/VirtualProduction/LiveLinkMasterLockit/Source/LiveLinkMasterLockit/Private/MasterLockitMessageThread.h, строка 257 · prototype

```
void FMasterLockitMessageThread::AcknowledgeMessageFromServer(const TArray<uint8> InMessageFromServer,const uint32 InServerMessageLength)
```

[Разбор связанной реализации](symbols-0887.md#sym-886128)

<a id="sym-886154"></a>

## FMasterLockitMessageThread::HashDataRequestMessage

Plugins/VirtualProduction/LiveLinkMasterLockit/Source/LiveLinkMasterLockit/Private/MasterLockitMessageThread.h, строка 259 · prototype

```
void FMasterLockitMessageThread::HashDataRequestMessage(const FArrayWriter InMessage,const FString InRequestName)
```

[Разбор связанной реализации](symbols-0887.md#sym-886132)

<a id="sym-886155"></a>

## FMasterLockitMessageThread::SubscribeToDeviceMetadataUpdates

Plugins/VirtualProduction/LiveLinkMasterLockit/Source/LiveLinkMasterLockit/Private/MasterLockitMessageThread.h, строка 261 · prototype

```
void FMasterLockitMessageThread::SubscribeToDeviceMetadataUpdates(const EMasterLockitDeviceType InDeviceType)
```

[Разбор связанной реализации](symbols-0887.md#sym-886130)

<a id="sym-886156"></a>

## FMasterLockitMessageThread::SubscribeToVolatileDataUpdates

Plugins/VirtualProduction/LiveLinkMasterLockit/Source/LiveLinkMasterLockit/Private/MasterLockitMessageThread.h, строка 262 · prototype

```
void FMasterLockitMessageThread::SubscribeToVolatileDataUpdates(uint64 InDeviceID,const EMasterLockitDeviceType InDeviceType)
```

[Разбор связанной реализации](symbols-0887.md#sym-886131)

<a id="sym-886157"></a>

## FMasterLockitMessageThread::ParseZeissLensData

Plugins/VirtualProduction/LiveLinkMasterLockit/Source/LiveLinkMasterLockit/Private/MasterLockitMessageThread.h, строка 264 · prototype

```
void FMasterLockitMessageThread::ParseZeissLensData(FArrayReader & InData,const FMasterLockitDevice & Device)
```

[Разбор связанной реализации](symbols-0887.md#sym-886133)

<a id="sym-886158"></a>

## ULiveLinkMasterLockitSourceFactory::DECLARE_DELEGATE_RetVal_TwoParams

Plugins/VirtualProduction/LiveLinkMasterLockit/Source/LiveLinkMasterLockit/Public/LiveLinkMasterLockitFactory.h, строка 16 · prototype

```
ULiveLinkMasterLockitSourceFactory::DECLARE_DELEGATE_RetVal_TwoParams(TSharedPtr<SWidget>,FBuildCreationPanelDelegate,const ULiveLinkMasterLockitSourceFactory *,FOnLiveLinkSourceCreated)
```

Явное объявление · строки 16–16

```
Объявляет одноадресный делегат. Аргументы объявления — (TSharedPtr<SWidget>,FBuildCreationPanelDelegate,const ULiveLinkMasterLockitSourceFactory *,FOnLiveLinkSourceCreated). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-886159"></a>

## ULiveLinkMasterLockitSourceFactory::GetSourceDisplayName

Plugins/VirtualProduction/LiveLinkMasterLockit/Source/LiveLinkMasterLockit/Public/LiveLinkMasterLockitFactory.h, строка 23 · prototype

```
FText ULiveLinkMasterLockitSourceFactory::GetSourceDisplayName() const
```

[Разбор связанной реализации](symbols-0887.md#sym-886091)

Комментарий исходника

```
~ Begin ULiveLinkSourceFactory interface
```

<a id="sym-886160"></a>

## ULiveLinkMasterLockitSourceFactory::GetSourceTooltip

Plugins/VirtualProduction/LiveLinkMasterLockit/Source/LiveLinkMasterLockit/Public/LiveLinkMasterLockitFactory.h, строка 24 · prototype

```
FText ULiveLinkMasterLockitSourceFactory::GetSourceTooltip() const
```

[Разбор связанной реализации](symbols-0887.md#sym-886092)

<a id="sym-886161"></a>

## ULiveLinkMasterLockitSourceFactory::GetMenuType

Plugins/VirtualProduction/LiveLinkMasterLockit/Source/LiveLinkMasterLockit/Public/LiveLinkMasterLockitFactory.h, строка 26 · function

```
EMenuType ULiveLinkMasterLockitSourceFactory::GetMenuType() const
```

AST · строки 26–26

```
26 Возвращает EMenuType::SubPanel
```

<a id="sym-886162"></a>

## ULiveLinkMasterLockitSourceFactory::BuildCreationPanel

Plugins/VirtualProduction/LiveLinkMasterLockit/Source/LiveLinkMasterLockit/Public/LiveLinkMasterLockitFactory.h, строка 27 · prototype

```
TSharedPtr<SWidget> ULiveLinkMasterLockitSourceFactory::BuildCreationPanel(FOnLiveLinkSourceCreated OnLiveLinkSourceCreated) const
```

[Разбор связанной реализации](symbols-0887.md#sym-886093)

<a id="sym-886163"></a>

## ULiveLinkMasterLockitSourceFactory::CreateSource

Plugins/VirtualProduction/LiveLinkMasterLockit/Source/LiveLinkMasterLockit/Public/LiveLinkMasterLockitFactory.h, строка 28 · prototype

```
TSharedPtr<ILiveLinkSource> ULiveLinkMasterLockitSourceFactory::CreateSource(const FString & ConnectionString) const
```

[Разбор связанной реализации](symbols-0887.md#sym-886094)

<a id="sym-886164"></a>

## ULiveLinkMasterLockitSourceFactory::CreateConnectionString

Plugins/VirtualProduction/LiveLinkMasterLockit/Source/LiveLinkMasterLockit/Public/LiveLinkMasterLockitFactory.h, строка 31 · prototype

```
FString ULiveLinkMasterLockitSourceFactory::CreateConnectionString(const FLiveLinkMasterLockitConnectionSettings & Settings)
```

[Разбор связанной реализации](symbols-0887.md#sym-886095)

<a id="sym-886165"></a>

## FLiveLinkMasterLockitEditorModule::StartupModule

Plugins/VirtualProduction/LiveLinkMasterLockit/Source/LiveLinkMasterLockitEditor/Private/LiveLinkMasterLockitEditorModule.cpp, строка 11 · function

```
void FLiveLinkMasterLockitEditorModule::StartupModule()
```

AST · строки 11–22

```
14 Объявляет — auto BuildCreationPanel = [](const ULiveLinkMasterLockitSourceFactory* Factory, ULiveLinkSourceFactory::FOnLiveLinkSourceCreated OnSourceCreated) -> TSharedPtr<SWidget> { return SNew(SLiveLinkMasterLockitSourcePanel) .Factory(Factory) .OnSourceCreated(OnSourceCreated); };
21 Вызывает ULiveLinkMasterLockitSourceFactory::OnBuildCreationPanel.BindLambda(BuildCreationPanel)
```

<a id="sym-886166"></a>

## FLiveLinkMasterLockitEditorModule::StartupModule::__anondcebb5300102

Plugins/VirtualProduction/LiveLinkMasterLockit/Source/LiveLinkMasterLockitEditor/Private/LiveLinkMasterLockitEditorModule.cpp, строка 16 · function

```
TSharedPtr<SWidget> FLiveLinkMasterLockitEditorModule::StartupModule::__anondcebb5300102(const ULiveLinkMasterLockitSourceFactory* Factory, ULiveLinkSourceFactory::FOnLiveLinkSourceCreated OnSourceCreated)
```

Лямбда AST · строки 16–20

```
14 Захват лямбды — []
17 Возвращает SNew(SLiveLinkMasterLockitSourcePanel) .Factory(Factory) .OnSourceCreated(OnSourceCreated)
```

<a id="sym-886167"></a>

## FLiveLinkMasterLockitEditorModule::ShutdownModule

Plugins/VirtualProduction/LiveLinkMasterLockit/Source/LiveLinkMasterLockitEditor/Private/LiveLinkMasterLockitEditorModule.cpp, строка 24 · function

```
void FLiveLinkMasterLockitEditorModule::ShutdownModule()
```

Передаёт управление ULiveLinkMasterLockitSourceFactory::OnBuildCreationPanel.Unbind без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 24–27

```
26 Вызывает ULiveLinkMasterLockitSourceFactory::OnBuildCreationPanel.Unbind()
```

<a id="sym-886168"></a>

## FLiveLinkMasterLockitEditorModule::StartupModule

Plugins/VirtualProduction/LiveLinkMasterLockit/Source/LiveLinkMasterLockitEditor/Private/LiveLinkMasterLockitEditorModule.h, строка 12 · prototype

```
void FLiveLinkMasterLockitEditorModule::StartupModule()
```

[Разбор связанной реализации](symbols-0887.md#sym-886165)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-886169"></a>

## FLiveLinkMasterLockitEditorModule::ShutdownModule

Plugins/VirtualProduction/LiveLinkMasterLockit/Source/LiveLinkMasterLockitEditor/Private/LiveLinkMasterLockitEditorModule.h, строка 13 · prototype

```
void FLiveLinkMasterLockitEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0887.md#sym-886167)

<a id="sym-886170"></a>

## SLiveLinkMasterLockitSourcePanel::Construct

Plugins/VirtualProduction/LiveLinkMasterLockit/Source/LiveLinkMasterLockitEditor/Private/LiveLinkMasterLockitSourcePanel.cpp, строка 18 · function

```
void SLiveLinkMasterLockitSourcePanel::Construct(const FArguments & Args)
```

AST · строки 18–72

```
20 Записывает в SourceFactory значение Args._Factory
21 Записывает в OnSourceCreated значение Args._OnSourceCreated
23 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
25 Объявляет — FDetailsViewArgs DetailsViewArgs;
26 Записывает в DetailsViewArgs.bUpdatesFromSelection значение false
27 Записывает в DetailsViewArgs.bLockable значение false
28 Записывает в DetailsViewArgs.bAllowSearch значение false
29 Записывает в DetailsViewArgs.bShowPropertyMatrixButton значение false
30 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
31 Записывает в DetailsViewArgs.ViewIdentifier значение NAME_None
32 Записывает в DetailsViewArgs.bShowCustomFilterOption значение false
33 Записывает в DetailsViewArgs.bShowOptions значение false
35 Объявляет — FStructureDetailsViewArgs StructViewArgs;
37 Объявляет — TSharedRef<FStructOnScope> StructOnScope = MakeShared<FStructOnScope>(FLiveLinkMasterLockitConnectionSettings::StaticStruct(), reinterpret_cast<uint8*>(&ConnectionSettings));
38 Объявляет — TSharedRef<IStructureDetailsView> StructureDetailsView = PropertyEditorModule.CreateStructureDetailView(DetailsViewArgs, StructViewArgs, StructOnScope);
40 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .FillHeight(1.f) [ StructureDetailsView->GetWidget().ToSharedRef() ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.f) + SHorizontalBox::Slot() .AutoWidth() .HAlign(EHorizontalAlignment::HAlign_Right) [ SNew(SButton) .Text(LOCTEXT("OkButton", "Ok")) .OnClicked(this, &SLiveLinkMasterLockitSourcePanel::CreateNewSource, true) ] + SHorizontalBox::Slot() .AutoWidth() .HAlign(EHorizontalAlignment::HAlign_Right) [ SNew(SButton) .Text(LOCTEXT("CancelButton", "Cancel")) .OnClicked(this, &SLiveLinkMasterLockitSourcePanel::CreateNewSource, false) ] ] ]
```

<a id="sym-886171"></a>

## SLiveLinkMasterLockitSourcePanel::CreateNewSource

Plugins/VirtualProduction/LiveLinkMasterLockit/Source/LiveLinkMasterLockitEditor/Private/LiveLinkMasterLockitSourcePanel.cpp, строка 74 · function

```
FReply SLiveLinkMasterLockitSourcePanel::CreateNewSource(bool bShouldCreateSource)
```

AST · строки 74–90

```
76 Объявляет — TSharedPtr<ILiveLinkSource> Source;
77 Объявляет — FString ConnectionString;
78 Если (bShouldCreateSource)
80   Объявляет — const ULiveLinkMasterLockitSourceFactory* SourceFactoryPtr = SourceFactory.Get();
81   Если (SourceFactoryPtr)
83     Записывает в ConnectionString значение ULiveLinkMasterLockitSourceFactory::CreateConnectionString(ConnectionSettings)
84     Записывает в Source значение SourceFactoryPtr->CreateSource(ConnectionString)
88 Вызывает OnSourceCreated.ExecuteIfBound(Source, ConnectionString)
89 Возвращает FReply::Handled()
```

<a id="sym-886172"></a>

## SLiveLinkMasterLockitSourcePanel::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/LiveLinkMasterLockit/Source/LiveLinkMasterLockitEditor/Private/LiveLinkMasterLockitSourcePanel.h, строка 14 · function

```
SLiveLinkMasterLockitSourcePanel::SLATE_BEGIN_ARGS(SLiveLinkMasterLockitSourcePanel)
```

AST · строки 14–14

```
14 Пустое тело функции.
```

<a id="sym-886173"></a>

## SLiveLinkMasterLockitSourcePanel::SLATE_ARGUMENT

Plugins/VirtualProduction/LiveLinkMasterLockit/Source/LiveLinkMasterLockitEditor/Private/LiveLinkMasterLockitSourcePanel.h, строка 15 · prototype

```
SLiveLinkMasterLockitSourcePanel::SLATE_ARGUMENT(const ULiveLinkMasterLockitSourceFactory *,Factory)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-886174"></a>

## SLiveLinkMasterLockitSourcePanel::CreateNewSource

Plugins/VirtualProduction/LiveLinkMasterLockit/Source/LiveLinkMasterLockitEditor/Private/LiveLinkMasterLockitSourcePanel.h, строка 22 · prototype

```
FReply SLiveLinkMasterLockitSourcePanel::CreateNewSource(bool bShouldCreateSource)
```

[Разбор связанной реализации](symbols-0887.md#sym-886171)

<a id="sym-886175"></a>

## FLiveLinkOBSDeviceSettingsCustomization::MakeInstance

Plugins/VirtualProduction/LiveLinkOBSDevice/Source/LiveLinkOBSDevice/Private/Customization/LiveLinkOBSDeviceSettingsCustomization.cpp, строка 15 · function

```
TSharedRef<IDetailCustomization> FLiveLinkOBSDeviceSettingsCustomization::MakeInstance()
```

AST · строки 15–18

```
17 Возвращает MakeShared<FLiveLinkOBSDeviceSettingsCustomization>()
```

<a id="sym-886176"></a>

## FLiveLinkOBSDeviceSettingsCustomization::CustomizeDetails

Plugins/VirtualProduction/LiveLinkOBSDevice/Source/LiveLinkOBSDevice/Private/Customization/LiveLinkOBSDeviceSettingsCustomization.cpp, строка 20 · function

```
void FLiveLinkOBSDeviceSettingsCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 20–77

```
22 Объявляет — IDetailCategoryBuilder& Category = DetailBuilder.EditCategory("OBS Device");
24 Объявляет — TArray<TSharedRef<IPropertyHandle>> DefaultProperties;
25 Вызывает Category.GetDefaultProperties(DefaultProperties)
28 Объявляет — FNamingTokenFilterArgs FilterArgs;
29 Записывает в FilterArgs.bIncludeGlobal значение false
30 Вызывает FilterArgs.AdditionalNamespacesToInclude.Add(TEXT("llh"))
34 Перебор — for (const TSharedRef<IPropertyHandle>& PropertyHandle : DefaultProperties)
36   Вызывает DetailBuilder.HideProperty(PropertyHandle)
42 Перебор — for (TSharedRef<IPropertyHandle>& PropertyHandle : DefaultProperties)
44   Объявляет — IDetailPropertyRow& Row = Category.AddProperty(PropertyHandle);
46   Если (!PropertyHandle->HasMetaData(*UE::NamingTokens::Specifiers::UseNamingTokens))
48     Переходит к следующей итерации — continue;
51   Операция — Row.CustomWidget() .NameContent() [ PropertyHandle->CreatePropertyNameWidget( LOCTEXT("FilenameFormatLabel", "Output Filename Format")) ] .ValueContent() [ SNew(SNamingTokensEditableTextBox) // Show the raw token string; the user is editing a format template, // not viewing a resolved filename. .ShouldEvaluateTokens(false) .FilterArgs(FilterArgs) .NamespaceSuggestionPriority(TArray<FString>{ TEXT("llh") }) .Text_Lambda([PropertyHandle]() -> FText { FString Value; PropertyHandle->GetValue(Value); return FText::FromString(Value); }) .OnTextChanged_Lambda([PropertyHandle](const FText& InText) { PropertyHandle->SetValue(InText.ToString()); }) ]
```

<a id="sym-886177"></a>

## FLiveLinkOBSDeviceSettingsCustomization::CustomizeDetails::__anon3a4d9f540102

Plugins/VirtualProduction/LiveLinkOBSDevice/Source/LiveLinkOBSDevice/Private/Customization/LiveLinkOBSDeviceSettingsCustomization.cpp, строка 66 · function

```
FText FLiveLinkOBSDeviceSettingsCustomization::CustomizeDetails::__anon3a4d9f540102()
```

Лямбда AST · строки 66–70

```
65 Захват лямбды — [PropertyHandle]
67 Объявляет — FString Value;
68 Вызывает PropertyHandle->GetValue(Value)
69 Возвращает FText::FromString(Value)
```

<a id="sym-886178"></a>

## FLiveLinkOBSDeviceSettingsCustomization::CustomizeDetails::__anon3a4d9f540202

Plugins/VirtualProduction/LiveLinkOBSDevice/Source/LiveLinkOBSDevice/Private/Customization/LiveLinkOBSDeviceSettingsCustomization.cpp, строка 72 · function

```
FLiveLinkOBSDeviceSettingsCustomization::CustomizeDetails::__anon3a4d9f540202(const FText& InText)
```

Лямбда AST · строки 72–74

```
71 Захват лямбды — [PropertyHandle]
73 Вызывает PropertyHandle->SetValue(InText.ToString())
```

<a id="sym-886179"></a>

## FLiveLinkOBSDeviceSettingsCustomization::MakeInstance

Plugins/VirtualProduction/LiveLinkOBSDevice/Source/LiveLinkOBSDevice/Private/Customization/LiveLinkOBSDeviceSettingsCustomization.h, строка 13 · prototype

```
TSharedRef<IDetailCustomization> FLiveLinkOBSDeviceSettingsCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0887.md#sym-886175)

<a id="sym-886180"></a>

## FLiveLinkOBSDeviceSettingsCustomization::CustomizeDetails

Plugins/VirtualProduction/LiveLinkOBSDevice/Source/LiveLinkOBSDevice/Private/Customization/LiveLinkOBSDeviceSettingsCustomization.h, строка 16 · prototype

```
void FLiveLinkOBSDeviceSettingsCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0887.md#sym-886176)

Комментарий исходника

```
~ Begin IDetailCustomization interface
```

<a id="sym-886181"></a>

## DEFINE_LOG_CATEGORY

Plugins/VirtualProduction/LiveLinkOBSDevice/Source/LiveLinkOBSDevice/Private/Devices/LiveLinkOBSDevice.cpp, строка 28 · prototype

```
DEFINE_LOG_CATEGORY(LogLiveLinkOBSDevice)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-886182"></a>

## ULiveLinkOBSDevice::GetDeviceHealth

Plugins/VirtualProduction/LiveLinkOBSDevice/Source/LiveLinkOBSDevice/Private/Devices/LiveLinkOBSDevice.cpp, строка 68 · function

```
EDeviceHealth ULiveLinkOBSDevice::GetDeviceHealth() const
```

AST · строки 68–87

```
70 Если (bAuthFailed)
72   Возвращает EDeviceHealth::Error
74 Если (bPasswordRequired)
76   Возвращает EDeviceHealth::Warning
79 Выбор ветви — switch (ConnectionStatus)
81   Ветка ELiveLinkDeviceConnectionStatus::Connected
81     Возвращает bIdentified ? EDeviceHealth::Good : EDeviceHealth::Info
82   Ветка ELiveLinkDeviceConnectionStatus::Connecting
82     Возвращает EDeviceHealth::Warning
83   Ветка ELiveLinkDeviceConnectionStatus::Disconnecting
83     Возвращает EDeviceHealth::Warning
84   Ветка ELiveLinkDeviceConnectionStatus::Disconnected
84     Возвращает EDeviceHealth::Warning
85   Ветка default
85     Возвращает EDeviceHealth::Error
```

<a id="sym-886183"></a>

## ULiveLinkOBSDevice::GetHealthText

Plugins/VirtualProduction/LiveLinkOBSDevice/Source/LiveLinkOBSDevice/Private/Devices/LiveLinkOBSDevice.cpp, строка 89 · function

```
FText ULiveLinkOBSDevice::GetHealthText() const
```

AST · строки 89–113

```
91 Если (bAuthFailed)
93   Возвращает LOCTEXT("HealthText_AuthFailed", "Authentication failed. Check password.")
95 Если (bPasswordRequired)
97   Возвращает LOCTEXT("HealthText_PasswordRequired", "OBS requires a password. Enter one in device settings.")
100 Выбор ветви — switch (ConnectionStatus)
102   Ветка ELiveLinkDeviceConnectionStatus::Connected
103     Возвращает bIdentified ? FText::GetEmpty() : LOCTEXT("HealthText_Authenticating", "Authenticating...")
106   Ветка ELiveLinkDeviceConnectionStatus::Connecting
107     Возвращает LOCTEXT("HealthText_Connecting", "Connecting...")
108   Ветка ELiveLinkDeviceConnectionStatus::Disconnecting
109     Возвращает LOCTEXT("HealthText_Disconnecting", "Disconnecting...")
110   Ветка default
111     Возвращает LOCTEXT("HealthText_Disconnected", "Not connected")
```

<a id="sym-886184"></a>

## ULiveLinkOBSDevice::OnDeviceAdded

Plugins/VirtualProduction/LiveLinkOBSDevice/Source/LiveLinkOBSDevice/Private/Devices/LiveLinkOBSDevice.cpp, строка 115 · function

```
void ULiveLinkOBSDevice::OnDeviceAdded()
```

AST · строки 115–126

```
117 Вызывает Super::OnDeviceAdded()
119 Если (IModularFeatures::Get().IsModularFeatureAvailable(ILiveLinkRecordingSession::GetModularFeatureName()))
121   Объявляет — ILiveLinkRecordingSession& Session = ILiveLinkRecordingSession::Get();
122   Вызывает Session.OnSlateNameChanged().AddUObject(this, &ULiveLinkOBSDevice::HandleSlateNameChanged)
123   Вызывает Session.OnTakeNumberChanged().AddUObject(this, &ULiveLinkOBSDevice::HandleTakeNumberChanged)
125 Вызывает Connect()
```

<a id="sym-886185"></a>

## ULiveLinkOBSDevice::OnDeviceRemoved

Plugins/VirtualProduction/LiveLinkOBSDevice/Source/LiveLinkOBSDevice/Private/Devices/LiveLinkOBSDevice.cpp, строка 128 · function

```
void ULiveLinkOBSDevice::OnDeviceRemoved()
```

AST · строки 128–139

```
130 Если (IModularFeatures::Get().IsModularFeatureAvailable(ILiveLinkRecordingSession::GetModularFeatureName()))
132   Объявляет — ILiveLinkRecordingSession& Session = ILiveLinkRecordingSession::Get();
133   Вызывает Session.OnSlateNameChanged().RemoveAll(this)
134   Вызывает Session.OnTakeNumberChanged().RemoveAll(this)
136 Вызывает Disconnect()
138 Вызывает Super::OnDeviceRemoved()
```

<a id="sym-886186"></a>

## ULiveLinkOBSDevice::OnSettingChanged

Plugins/VirtualProduction/LiveLinkOBSDevice/Source/LiveLinkOBSDevice/Private/Devices/LiveLinkOBSDevice.cpp, строка 141 · function

```
void ULiveLinkOBSDevice::OnSettingChanged(const FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 141–157

```
143 Вызывает Super::OnSettingChanged(InPropertyChangedEvent)
145 Объявляет — const FName Changed = InPropertyChangedEvent.GetPropertyName();
147 Объявляет — static const FName HostName = GET_MEMBER_NAME_CHECKED(ULiveLinkOBSDeviceSettings, Host);
148 Объявляет — static const FName PortName = GET_MEMBER_NAME_CHECKED(ULiveLinkOBSDeviceSettings, Port);
149 Объявляет — static const FName PasswordName = GET_MEMBER_NAME_CHECKED(ULiveLinkOBSDeviceSettings, Password);
150 Объявляет — static const FName FilenameFormatName = GET_MEMBER_NAME_CHECKED(ULiveLinkOBSDeviceSettings, FilenameFormat);
152 Если (Changed == HostName || Changed == PortName || Changed == PasswordName)
154   Записывает в bReconnectAfterSettingsChange значение true
155   Вызывает Disconnect()
```

<a id="sym-886187"></a>

## ULiveLinkOBSDevice::GetConnectionStatus_Implementation

Plugins/VirtualProduction/LiveLinkOBSDevice/Source/LiveLinkOBSDevice/Private/Devices/LiveLinkOBSDevice.cpp, строка 164 · function

```
ELiveLinkDeviceConnectionStatus ULiveLinkOBSDevice::GetConnectionStatus_Implementation() const
```

AST · строки 164–167

```
166 Возвращает ConnectionStatus
```

<a id="sym-886188"></a>

## ULiveLinkOBSDevice::GetHardwareId_Implementation

Plugins/VirtualProduction/LiveLinkOBSDevice/Source/LiveLinkOBSDevice/Private/Devices/LiveLinkOBSDevice.cpp, строка 169 · function

```
FString ULiveLinkOBSDevice::GetHardwareId_Implementation() const
```

AST · строки 169–173

```
171 Объявляет — const ULiveLinkOBSDeviceSettings* S = GetSettings();
172 Возвращает FString::Printf(TEXT("%s:%d"), *S->Host, S->Port)
```

<a id="sym-886189"></a>

## ULiveLinkOBSDevice::Connect_Implementation

Plugins/VirtualProduction/LiveLinkOBSDevice/Source/LiveLinkOBSDevice/Private/Devices/LiveLinkOBSDevice.cpp, строка 175 · function

```
bool ULiveLinkOBSDevice::Connect_Implementation()
```

AST · строки 175–184

```
177 Если (ConnectionStatus == ELiveLinkDeviceConnectionStatus::Connected || ConnectionStatus == ELiveLinkDeviceConnectionStatus::Connecting)
180   Возвращает false
182 Вызывает Connect()
183 Возвращает true
```

<a id="sym-886190"></a>

## ULiveLinkOBSDevice::Disconnect_Implementation

Plugins/VirtualProduction/LiveLinkOBSDevice/Source/LiveLinkOBSDevice/Private/Devices/LiveLinkOBSDevice.cpp, строка 186 · function

```
bool ULiveLinkOBSDevice::Disconnect_Implementation()
```

AST · строки 186–194

```
188 Если (ConnectionStatus == ELiveLinkDeviceConnectionStatus::Disconnected)
190   Возвращает false
192 Вызывает Disconnect()
193 Возвращает true
```

<a id="sym-886191"></a>

## ULiveLinkOBSDevice::SetConnectionStatus

Plugins/VirtualProduction/LiveLinkOBSDevice/Source/LiveLinkOBSDevice/Private/Devices/LiveLinkOBSDevice.cpp, строка 196 · function

```
void ULiveLinkOBSDevice::SetConnectionStatus(ELiveLinkDeviceConnectionStatus InStatus)
```

AST · строки 196–200

```
198 Записывает в ConnectionStatus значение InStatus
199 Вызывает ILiveLinkDeviceCapability_Connection::SetConnectionStatus(InStatus)
```

<a id="sym-886192"></a>

## ULiveLinkOBSDevice::StartRecording_Implementation

Plugins/VirtualProduction/LiveLinkOBSDevice/Source/LiveLinkOBSDevice/Private/Devices/LiveLinkOBSDevice.cpp, строка 207 · function

```
bool ULiveLinkOBSDevice::StartRecording_Implementation()
```

AST · строки 207–297

```
209 Если (bIsRecording || !bIdentified)
211   Возвращает false
215 Если (IModularFeatures::Get().IsModularFeatureAvailable(ILiveLinkRecordingSession::GetModularFeatureName()))
217   Объявляет — ILiveLinkRecordingSession& Session = ILiveLinkRecordingSession::Get();
218   Записывает в RecordingSlateName значение Session.GetSlateName()
219   Записывает в RecordingTakeNumber значение Session.GetTakeNumber()
240 Объявляет — TSharedRef<FJsonObject> QueryData = MakeShared<FJsonObject>();
241 Вызывает QueryData->SetStringField(TEXT("parameterCategory"), TEXT("Output"))
242 Вызывает QueryData->SetStringField(TEXT("parameterName"), TEXT("FilenameFormatting"))
244 Вызывает SendRequest(TEXT("GetProfileParameter"), QueryData, [WeakThis = TWeakObjectPtr<ULiveLinkOBSDevice>(this)](const TSharedRef<FJsonObject>& ResponseData, bool bSuccess) { TStrongObjectPtr<ULiveLinkOBSDevice> This = WeakThis.Pin(); if (!This.IsValid()) { return; } if (bSuccess) { FString Value; if (ResponseData->TryGetStringField(TEXT("parameterValue"), Value)) { This->OriginalFilenameFormatting = MoveTemp(Value); This->bOriginalFilenameCached = true; } } else { UE_LOGFMT(LogLiveLinkOBSDevice, Warning, "{DeviceName}: Failed to refresh OBS FilenameFormatting before recording. " "Proceeding with {State} value.", This->GetSettings()->DisplayName, This->bOriginalFilenameCached ? TEXT("previously cached") : TEXT("no cached")); } // 4. Restore the original filename. OBS has already started recording with the // Hub filename by the time it processes this request. This->RestoreOriginalFilenameFormatting(); })
277 Объявляет — const FString HubFilename = EvaluateFilenameFormat();
279 Вызывает UE_LOGFMT(LogLiveLinkOBSDevice, Log, "{DeviceName}: Setting OBS recording filename to '{Filename}'.", GetSettings()->DisplayName, HubFilename)
282 Объявляет — TSharedRef<FJsonObject> SetFilenameData = MakeShared<FJsonObject>();
283 Вызывает SetFilenameData->SetStringField(TEXT("parameterCategory"), TEXT("Output"))
284 Вызывает SetFilenameData->SetStringField(TEXT("parameterName"), TEXT("FilenameFormatting"))
285 Вызывает SetFilenameData->SetStringField(TEXT("parameterValue"), HubFilename)
286 Вызывает SendRequest(TEXT("SetProfileParameter"), SetFilenameData)
289 Если (SendRequest(TEXT("StartRecord")).IsEmpty())
291   Возвращает false
294 Вызывает UE_LOGFMT(LogLiveLinkOBSDevice, Log, "{DeviceName}: Sending StartRecord.", GetSettings()->DisplayName)
296 Возвращает true
```

<a id="sym-886193"></a>

## ULiveLinkOBSDevice::StartRecording_Implementation::__anone31e1ad40102

Plugins/VirtualProduction/LiveLinkOBSDevice/Source/LiveLinkOBSDevice/Private/Devices/LiveLinkOBSDevice.cpp, строка 246 · function

```
ULiveLinkOBSDevice::StartRecording_Implementation::__anone31e1ad40102(const TSharedRef<FJsonObject>& ResponseData, bool bSuccess)
```

Лямбда AST · строки 246–274

```
245 Захват лямбды — [WeakThis = TWeakObjectPtr<ULiveLinkOBSDevice>(this)]
247 Объявляет — TStrongObjectPtr<ULiveLinkOBSDevice> This = WeakThis.Pin();
248 Если (!This.IsValid())
250   Завершает вызов без значения
253 Если (bSuccess)
255   Объявляет — FString Value;
256   Если (ResponseData->TryGetStringField(TEXT("parameterValue"), Value))
258     Записывает в This->OriginalFilenameFormatting значение MoveTemp(Value)
259     Записывает в This->bOriginalFilenameCached значение true
262 Иначе
264   Вызывает UE_LOGFMT(LogLiveLinkOBSDevice, Warning, "{DeviceName}: Failed to refresh OBS FilenameFormatting before recording. " "Proceeding with {State} value.", This->GetSettings()->DisplayName, This->bOriginalFilenameCached ? TEXT("previously cached") : TEXT("no cached"))
273 Вызывает This->RestoreOriginalFilenameFormatting()
```

<a id="sym-886194"></a>

## ULiveLinkOBSDevice::StopRecording_Implementation

Plugins/VirtualProduction/LiveLinkOBSDevice/Source/LiveLinkOBSDevice/Private/Devices/LiveLinkOBSDevice.cpp, строка 299 · function

```
bool ULiveLinkOBSDevice::StopRecording_Implementation()
```

AST · строки 299–319

```
301 Если (!bIdentified)
303   Возвращает false
311 Если (SendRequest(TEXT("StopRecord")).IsEmpty())
313   Возвращает false
316 Вызывает UE_LOGFMT(LogLiveLinkOBSDevice, Log, "{DeviceName}: Sending StopRecord.", GetSettings()->DisplayName)
318 Возвращает true
```

<a id="sym-886195"></a>

## ULiveLinkOBSDevice::IsRecording_Implementation

Plugins/VirtualProduction/LiveLinkOBSDevice/Source/LiveLinkOBSDevice/Private/Devices/LiveLinkOBSDevice.cpp, строка 321 · function

```
bool ULiveLinkOBSDevice::IsRecording_Implementation() const
```

AST · строки 321–324

```
323 Возвращает bIsRecording
```

<a id="sym-886196"></a>

## ULiveLinkOBSDevice::GetFullTakePath

Plugins/VirtualProduction/LiveLinkOBSDevice/Source/LiveLinkOBSDevice/Private/Devices/LiveLinkOBSDevice.cpp, строка 331 · function

```
FString ULiveLinkOBSDevice::GetFullTakePath(UE::CaptureManager::FTakeId InTakeId) const
```

AST · строки 331–341

```
333 Объявляет — FScopeLock Lock(&FullTakePathsMutex);
335 Если (const FString* TakePath = FullTakePaths.Find(InTakeId))
337   Возвращает *TakePath
340 Возвращает FString()
```

<a id="sym-886197"></a>

## ULiveLinkOBSDevice::RunConvertAndUploadTake

Plugins/VirtualProduction/LiveLinkOBSDevice/Source/LiveLinkOBSDevice/Private/Devices/LiveLinkOBSDevice.cpp, строка 343 · function

```
void ULiveLinkOBSDevice::RunConvertAndUploadTake(const UIngestCapability_ProcessHandle * InProcessHandle,const UIngestCapability_Options * InIngestOptions)
```

AST · строки 343–377

```
345 Объявляет — auto Task = [WeakThis = TWeakObjectPtr<ULiveLinkOBSDevice>(this), ProcessHandle = TStrongObjectPtr<const UIngestCapability_ProcessHandle>(InProcessHandle), IngestOptions = TStrongObjectPtr<const UIngestCapability_Options>(InIngestOptions)]() { TStrongObjectPtr<ULiveLinkOBSDevice> This = WeakThis.Pin(); if (!This.IsValid()) { UE_LOG(LogLiveLinkOBSDevice, Warning, TEXT("Failed to ingest take, the device has been destroyed")); return; } static constexpr uint32 NumberOfTasks = 2; // Convert, Upload using namespace UE::CaptureManager; TSharedPtr<FTaskProgress> TaskProgress = MakeShared<FTaskProgress>(NumberOfTasks, FTaskProgress::FProgressReporter::CreateLambda([WeakThis, ProcessHandle](double InProgress) { TStrongObjectPtr<ULiveLinkOBSDevice> PinnedThis = WeakThis.Pin(); if (!PinnedThis.IsValid()) { return; } PinnedThis->ExecuteProcessProgressReporter(ProcessHandle.Get(), InProgress); })); This->Super::IngestTake(ProcessHandle.Get(), IngestOptions.Get(), MoveTemp(TaskProgress)); };
376 Вызывает UE::Tasks::Launch(UE_SOURCE_LOCATION, MoveTemp(Task), UE::Tasks::ETaskPriority::BackgroundNormal)
```

<a id="sym-886198"></a>

## ULiveLinkOBSDevice::RunConvertAndUploadTake::__anone31e1ad40202

Plugins/VirtualProduction/LiveLinkOBSDevice/Source/LiveLinkOBSDevice/Private/Devices/LiveLinkOBSDevice.cpp, строка 348 · function

```
ULiveLinkOBSDevice::RunConvertAndUploadTake::__anone31e1ad40202()
```

Лямбда AST · строки 348–374

```
345 Захват лямбды — [WeakThis = TWeakObjectPtr<ULiveLinkOBSDevice>(this), ProcessHandle = TStrongObjectPtr<const UIngestCapability_ProcessHandle>(InProcessHandle), IngestOptions = TStrongObjectPtr<const UIngestCapability_Options>(InIngestOptions)]
349 Объявляет — TStrongObjectPtr<ULiveLinkOBSDevice> This = WeakThis.Pin();
351 Если (!This.IsValid())
353   Вызывает UE_LOG(LogLiveLinkOBSDevice, Warning, TEXT("Failed to ingest take, the device has been destroyed"))
354   Завершает вызов без значения
357 Объявляет — static constexpr uint32 NumberOfTasks = 2;
359 Объявляет — using namespace UE::CaptureManager;
360 Объявляет — TSharedPtr<FTaskProgress> TaskProgress = MakeShared<FTaskProgress>(NumberOfTasks, FTaskProgress::FProgressReporter::CreateLambda([WeakThis, ProcessHandle](double InProgress) { TStrongObjectPtr<ULiveLinkOBSDevice> PinnedThis = WeakThis.Pin(); if (!PinnedThis.IsValid()) { return; } PinnedThis->ExecuteProcessProgressReporter(ProcessHandle.Get(), InProgress); }));
373 Вызывает This->Super::IngestTake(ProcessHandle.Get(), IngestOptions.Get(), MoveTemp(TaskProgress))
```

<a id="sym-886199"></a>

## ULiveLinkOBSDevice::RunConvertAndUploadTake::__anone31e1ad40202::__anone31e1ad40302

Plugins/VirtualProduction/LiveLinkOBSDevice/Source/LiveLinkOBSDevice/Private/Devices/LiveLinkOBSDevice.cpp, строка 362 · function

```
ULiveLinkOBSDevice::RunConvertAndUploadTake::__anone31e1ad40202::__anone31e1ad40302(double InProgress)
```

Лямбда AST · строки 362–371

```
361 Захват лямбды — [WeakThis, ProcessHandle]
363 Объявляет — TStrongObjectPtr<ULiveLinkOBSDevice> PinnedThis = WeakThis.Pin();
365 Если (!PinnedThis.IsValid())
367   Завершает вызов без значения
370 Вызывает PinnedThis->ExecuteProcessProgressReporter(ProcessHandle.Get(), InProgress)
```

<a id="sym-886200"></a>

## ULiveLinkOBSDevice::RunUpdateTakeList

Plugins/VirtualProduction/LiveLinkOBSDevice/Source/LiveLinkOBSDevice/Private/Devices/LiveLinkOBSDevice.cpp, строка 379 · function

```
void ULiveLinkOBSDevice::RunUpdateTakeList(UIngestCapability_UpdateTakeListCallback * InCallback)
```

AST · строки 379–455

```
381 Вызывает RemoveAllTakes()
384 Объявляет — FScopeLock Lock(&FullTakePathsMutex);
385 Вызывает FullTakePaths.Empty()
388 Если (CachedRecordDirectory.IsEmpty())
390   Вызывает UE_LOGFMT(LogLiveLinkOBSDevice, Warning, "{DeviceName}: No OBS record directory cached. Connect to OBS first.", GetSettings()->DisplayName)
392   Вызывает ExecuteUpdateTakeListCallback(InCallback, TArray<int32>())
393   Завершает вызов без значения
396 Если (!FPaths::DirectoryExists(CachedRecordDirectory))
398   Вызывает UE_LOGFMT(LogLiveLinkOBSDevice, Warning, "{DeviceName}: OBS record directory does not exist: {Dir}", GetSettings()->DisplayName, CachedRecordDirectory)
400   Вызывает ExecuteUpdateTakeListCallback(InCallback, TArray<int32>())
401   Завершает вызов без значения
404 Объявляет — TArray<FString> VideoFiles;
405 Вызывает IFileManager::Get().IterateDirectoryRecursively(*CachedRecordDirectory, [&](const TCHAR* InFileNameOrDirectory, bool bInIsDirectory) { if (IsUpdateTakeListAbortRequested()) { return false; } if (!bInIsDirectory && IsOBSVideoFile(InFileNameOrDirectory)) { VideoFiles.Add(InFileNameOrDirectory); } return true; })
421 Объявляет — const FString DerivedExpression = DeriveDiscoveryExpression(GetSettings()->FilenameFormat);
422 Объявляет — static const FString FallbackExpression = TEXT("<Auto>");
424 Перебор — for (const FString& VideoFile : VideoFiles)
426   Если (IsUpdateTakeListAbortRequested())
428     Вызывает ExecuteUpdateTakeListCallback(InCallback, TArray<int32>())
429     Завершает вызов без значения
434   Объявляет — TOptional<FTakeMetadata> TakeInfoResult = ReadTakeFromFile(VideoFile, DerivedExpression);
436   Если (!TakeInfoResult.IsSet() && FallbackExpression != DerivedExpression)
438     Записывает в TakeInfoResult значение ReadTakeFromFile(VideoFile, FallbackExpression)
441   Если (TakeInfoResult.IsSet())
443     Объявляет — int32 TakeId = AddTake(MoveTemp(TakeInfoResult.GetValue()));
446     Объявляет — FScopeLock Lock(&FullTakePathsMutex);
447     Вызывает FullTakePaths.Add(TakeId, VideoFile)
450     Вызывает PublishEvent<FIngestCapability_TakeAddedEvent>(TakeId)
454 Вызывает ExecuteUpdateTakeListCallback(InCallback, Execute_GetTakeIdentifiers(this))
```

<a id="sym-886201"></a>

## ULiveLinkOBSDevice::RunUpdateTakeList::__anone31e1ad40402

Plugins/VirtualProduction/LiveLinkOBSDevice/Source/LiveLinkOBSDevice/Private/Devices/LiveLinkOBSDevice.cpp, строка 406 · function

```
ULiveLinkOBSDevice::RunUpdateTakeList::__anone31e1ad40402(const TCHAR* InFileNameOrDirectory, bool bInIsDirectory)
```

Лямбда AST · строки 406–418

```
405 Захват лямбды — [&]
407 Если (IsUpdateTakeListAbortRequested())
409   Возвращает false
412 Если (!bInIsDirectory && IsOBSVideoFile(InFileNameOrDirectory))
414   Вызывает VideoFiles.Add(InFileNameOrDirectory)
417 Возвращает true
```

<a id="sym-886202"></a>

## ULiveLinkOBSDevice::Connect

Plugins/VirtualProduction/LiveLinkOBSDevice/Source/LiveLinkOBSDevice/Private/Devices/LiveLinkOBSDevice.cpp, строка 462 · function

```
void ULiveLinkOBSDevice::Connect()
```

AST · строки 462–485

```
464 Если (ConnectionStatus != ELiveLinkDeviceConnectionStatus::Disconnected)
466   Завершает вызов без значения
469 Записывает в bAuthFailed значение false
470 Записывает в bPasswordRequired значение false
472 Объявляет — const ULiveLinkOBSDeviceSettings* S = GetSettings();
473 Объявляет — const FString Url = FString::Printf(TEXT("ws://%s:%d"), *S->Host, S->Port);
475 Вызывает UE_LOGFMT(LogLiveLinkOBSDevice, Log, "{DeviceName}: Connecting to {Url}.", S->DisplayName, Url)
477 Записывает в WebSocket значение FWebSocketsModule::Get().CreateWebSocket(Url, TEXT("obswebsocket.v5"))
478 Вызывает WebSocket->OnConnected() .AddUObject(this, &ULiveLinkOBSDevice::HandleConnected)
479 Вызывает WebSocket->OnMessage() .AddUObject(this, &ULiveLinkOBSDevice::HandleMessage)
480 Вызывает WebSocket->OnClosed() .AddUObject(this, &ULiveLinkOBSDevice::HandleClosed)
481 Вызывает WebSocket->OnConnectionError().AddUObject(this, &ULiveLinkOBSDevice::HandleError)
483 Вызывает SetConnectionStatus(ELiveLinkDeviceConnectionStatus::Connecting)
484 Вызывает WebSocket->Connect()
```

<a id="sym-886203"></a>

## ULiveLinkOBSDevice::Disconnect

Plugins/VirtualProduction/LiveLinkOBSDevice/Source/LiveLinkOBSDevice/Private/Devices/LiveLinkOBSDevice.cpp, строка 487 · function

```
void ULiveLinkOBSDevice::Disconnect()
```

AST · строки 487–500

```
489 Записывает в bIntentionalDisconnect значение true
491 Если (WebSocket && WebSocket->IsConnected())
493   Вызывает SetConnectionStatus(ELiveLinkDeviceConnectionStatus::Disconnecting)
494   Вызывает WebSocket->Close()
496 Иначе
498   Вызывает OnDisconnect()
```

<a id="sym-886204"></a>

## ULiveLinkOBSDevice::OnDisconnect

Plugins/VirtualProduction/LiveLinkOBSDevice/Source/LiveLinkOBSDevice/Private/Devices/LiveLinkOBSDevice.cpp, строка 502 · function

```
void ULiveLinkOBSDevice::OnDisconnect()
```

AST · строки 502–553

```
504 Записывает в bIdentified значение false
505 Записывает в bIsRecording значение false
506 Записывает в RequestCounter значение 0
507 Вызывает PendingCallbacks.Empty()
508 Вызывает CachedRecordDirectory.Empty()
509 Вызывает OriginalFilenameFormatting.Empty()
510 Записывает в bOriginalFilenameCached значение false
512 Если (WebSocket)
514   Вызывает WebSocket->OnConnected() .RemoveAll(this)
515   Вызывает WebSocket->OnMessage() .RemoveAll(this)
516   Вызывает WebSocket->OnClosed() .RemoveAll(this)
517   Вызывает WebSocket->OnConnectionError().RemoveAll(this)
518   Вызывает WebSocket.Reset()
521 Вызывает SetConnectionStatus(ELiveLinkDeviceConnectionStatus::Disconnected)
524 Если (ReconnectTickerHandle.IsValid())
526   Вызывает FTSTicker::GetCoreTicker().RemoveTicker(ReconnectTickerHandle)
527   Вызывает ReconnectTickerHandle.Reset()
530 Если (!bIntentionalDisconnect)
532   Вызывает UE_LOGFMT(LogLiveLinkOBSDevice, Log, "{DeviceName}: Unexpected disconnect, reconnecting in {Delay}s.", GetSettings()->DisplayName, ReconnectDelay)
535   Записывает в ReconnectTickerHandle значение FTSTicker::GetCoreTicker().AddTicker( FTickerDelegate::CreateWeakLambda(this, [this](float) -> bool { ReconnectTickerHandle.Reset(); Connect(); return false; // one-shot }), ReconnectDelay )
546 Записывает в bIntentionalDisconnect значение false
548 Если (bReconnectAfterSettingsChange)
550   Записывает в bReconnectAfterSettingsChange значение false
551   Вызывает Connect()
```

<a id="sym-886205"></a>

## ULiveLinkOBSDevice::OnDisconnect::__anone31e1ad40502

Plugins/VirtualProduction/LiveLinkOBSDevice/Source/LiveLinkOBSDevice/Private/Devices/LiveLinkOBSDevice.cpp, строка 537 · function

```
bool ULiveLinkOBSDevice::OnDisconnect::__anone31e1ad40502(float)
```

Лямбда AST · строки 537–541

```
536 Захват лямбды — [this]
538 Вызывает ReconnectTickerHandle.Reset()
539 Вызывает Connect()
540 Возвращает false
```

<a id="sym-886206"></a>

## ULiveLinkOBSDevice::HandleConnected

Plugins/VirtualProduction/LiveLinkOBSDevice/Source/LiveLinkOBSDevice/Private/Devices/LiveLinkOBSDevice.cpp, строка 560 · function

```
void ULiveLinkOBSDevice::HandleConnected()
```

AST · строки 560–566

```
565 Вызывает UE_LOGFMT(LogLiveLinkOBSDevice, Log, "{DeviceName}: WebSocket connected; waiting for Hello.", GetSettings()->DisplayName)
```

<a id="sym-886207"></a>

## ULiveLinkOBSDevice::HandleMessage

Plugins/VirtualProduction/LiveLinkOBSDevice/Source/LiveLinkOBSDevice/Private/Devices/LiveLinkOBSDevice.cpp, строка 568 · function

```
void ULiveLinkOBSDevice::HandleMessage(const FString & InMessage)
```

AST · строки 568–616

```
570 Объявляет — TSharedPtr<FJsonObject> Root;
571 Объявляет — TSharedRef<TJsonReader<>> Reader = TJsonReaderFactory<>::Create(InMessage);
572 Если (!FJsonSerializer::Deserialize(Reader, Root) || !Root.IsValid())
574   Вызывает UE_LOGFMT(LogLiveLinkOBSDevice, Warning, "{DeviceName}: Failed to parse JSON: {Msg}", GetSettings()->DisplayName, InMessage)
576   Завершает вызов без значения
579 Объявляет — int32 OpCode = 0;
580 Если (!Root->TryGetNumberField(TEXT("op"), OpCode))
582   Вызывает UE_LOGFMT(LogLiveLinkOBSDevice, Warning, "{DeviceName}: Message missing 'op' field.", GetSettings()->DisplayName)
583   Завершает вызов без значения
586 Объявляет — const TSharedPtr<FJsonObject>* DataObj = nullptr;
587 Вызывает Root->TryGetObjectField(TEXT("d"), DataObj)
588 Объявляет — TSharedRef<FJsonObject> Data = DataObj ? DataObj->ToSharedRef() : MakeShared<FJsonObject>();
590 Выбор ветви — switch (OpCode)
592   Ветка OBSWebSocketOpCode::Hello
593     Вызывает HandleHello(Data)
594     Выходит из ближайшего цикла или switch — break;
596   Ветка OBSWebSocketOpCode::Identified
597     Вызывает UE_LOGFMT(LogLiveLinkOBSDevice, Log, "{DeviceName}: Identified. Device ready.", GetSettings()->DisplayName)
598     Записывает в bIdentified значение true
599     Вызывает QueryOriginalFilenameFormatting()
600     Вызывает QueryRecordDirectory()
603     Выходит из ближайшего цикла или switch — break;
605   Ветка OBSWebSocketOpCode::Event
606     Вызывает HandleEvent(Data)
607     Выходит из ближайшего цикла или switch — break;
609   Ветка OBSWebSocketOpCode::Response
610     Вызывает HandleResponse(Data)
611     Выходит из ближайшего цикла или switch — break;
613   Ветка default
614     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-886208"></a>

## ULiveLinkOBSDevice::HandleClosed

Plugins/VirtualProduction/LiveLinkOBSDevice/Source/LiveLinkOBSDevice/Private/Devices/LiveLinkOBSDevice.cpp, строка 618 · function

```
void ULiveLinkOBSDevice::HandleClosed(int32 StatusCode,const FString & Reason,bool bWasClean)
```

AST · строки 618–651

```
620 Вызывает UE_LOGFMT(LogLiveLinkOBSDevice, Log, "{DeviceName}: WebSocket closed (code={StatusCode}, reason='{Reason}', clean={WasClean}).", GetSettings()->DisplayName, StatusCode, Reason, bWasClean)
627 Объявляет — static constexpr int32 OBSCloseCode_AuthenticationFailed = 4009;
628 Если (StatusCode == OBSCloseCode_AuthenticationFailed)
630   Записывает в bIntentionalDisconnect значение true
632   Если (bPasswordRequired)
636     Вызывает UE_LOGFMT(LogLiveLinkOBSDevice, Warning, "{DeviceName}: OBS requires authentication, no password configured.", GetSettings()->DisplayName)
640   Иначе
643     Вызывает UE_LOGFMT(LogLiveLinkOBSDevice, Error, "{DeviceName}: Authentication failed. Verify the password in device settings.", GetSettings()->DisplayName)
646     Записывает в bAuthFailed значение true
650 Вызывает OnDisconnect()
```

<a id="sym-886209"></a>

## ULiveLinkOBSDevice::HandleError

Plugins/VirtualProduction/LiveLinkOBSDevice/Source/LiveLinkOBSDevice/Private/Devices/LiveLinkOBSDevice.cpp, строка 653 · function

```
void ULiveLinkOBSDevice::HandleError(const FString & Error)
```

AST · строки 653–658

```
655 Вызывает UE_LOGFMT(LogLiveLinkOBSDevice, Error, "{DeviceName}: WebSocket error: {Error}", GetSettings()->DisplayName, Error)
657 Вызывает OnDisconnect()
```

<a id="sym-886210"></a>

## ULiveLinkOBSDevice::HandleHello

Plugins/VirtualProduction/LiveLinkOBSDevice/Source/LiveLinkOBSDevice/Private/Devices/LiveLinkOBSDevice.cpp, строка 665 · function

```
void ULiveLinkOBSDevice::HandleHello(const TSharedRef<FJsonObject> & InPayload)
```

AST · строки 665–688

```
667 Объявляет — const TSharedPtr<FJsonObject>* AuthObj = nullptr;
668 Если (InPayload->TryGetObjectField(TEXT("authentication"), AuthObj))
670   Объявляет — FString Challenge, Salt;
671   Вызывает (*AuthObj)->TryGetStringField(TEXT("challenge"), Challenge)
672   Вызывает (*AuthObj)->TryGetStringField(TEXT("salt"), Salt)
674   Если (GetSettings()->Password.IsEmpty())
676     Вызывает UE_LOGFMT(LogLiveLinkOBSDevice, Warning, "{DeviceName}: OBS requires authentication but no password is configured.", GetSettings()->DisplayName)
679     Записывает в bPasswordRequired значение true
682   Вызывает SendIdentify(ComputeAuthResponse(GetSettings()->Password, Challenge, Salt))
684 Иначе
686   Вызывает SendIdentify(FString())
```

<a id="sym-886211"></a>

## ULiveLinkOBSDevice::HandleEvent

Plugins/VirtualProduction/LiveLinkOBSDevice/Source/LiveLinkOBSDevice/Private/Devices/LiveLinkOBSDevice.cpp, строка 690 · function

```
void ULiveLinkOBSDevice::HandleEvent(const TSharedRef<FJsonObject> & InPayload)
```

AST · строки 690–730

```
692 Объявляет — FString EventType;
693 Если (!InPayload->TryGetStringField(TEXT("eventType"), EventType))
695   Завершает вызов без значения
698 Если (EventType == TEXT("RecordStateChanged"))
700   Объявляет — const TSharedPtr<FJsonObject>* EventData = nullptr;
701   Вызывает InPayload->TryGetObjectField(TEXT("eventData"), EventData)
702   Если (!EventData)
704     Завершает вызов без значения
707   Объявляет — FString OutputState;
708   Вызывает (*EventData)->TryGetStringField(TEXT("outputState"), OutputState)
710   Объявляет — const bool bNowRecording = (OutputState == TEXT("OBS_WEBSOCKET_OUTPUT_STARTED"));
711   Объявляет — const bool bStopped = (OutputState == TEXT("OBS_WEBSOCKET_OUTPUT_STOPPED"));
713   Если (bIsRecording != bNowRecording)
715     Записывает в bIsRecording значение bNowRecording
716     Вызывает UE_LOGFMT(LogLiveLinkOBSDevice, Log, "{DeviceName}: Recording state -> {State}.", GetSettings()->DisplayName, bIsRecording ? TEXT("Recording") : TEXT("Stopped"))
721   Если (bStopped)
723     Объявляет — FString OutputPath;
724     Если ((*EventData)->TryGetStringField(TEXT("outputPath"), OutputPath) && !OutputPath.IsEmpty())
726       Вызывает AddTakeFromRecording(OutputPath)
```

<a id="sym-886212"></a>

## ULiveLinkOBSDevice::HandleResponse

Plugins/VirtualProduction/LiveLinkOBSDevice/Source/LiveLinkOBSDevice/Private/Devices/LiveLinkOBSDevice.cpp, строка 732 · function

```
void ULiveLinkOBSDevice::HandleResponse(const TSharedRef<FJsonObject> & InPayload)
```

AST · строки 732–768

```
735 Объявляет — FString RequestId;
736 Вызывает InPayload->TryGetStringField(TEXT("requestId"), RequestId)
739 Объявляет — bool bSuccess = false;
740 Объявляет — const TSharedPtr<FJsonObject>* StatusObj = nullptr;
741 Если (InPayload->TryGetObjectField(TEXT("requestStatus"), StatusObj))
743   Вызывает (*StatusObj)->TryGetBoolField(TEXT("result"), bSuccess)
745   Если (!bSuccess)
747     Объявляет — FString RequestType;
748     Объявляет — int32 StatusCode = 0;
749     Вызывает InPayload->TryGetStringField(TEXT("requestType"), RequestType)
750     Вызывает (*StatusObj)->TryGetNumberField(TEXT("code"), StatusCode)
751     Вызывает UE_LOGFMT(LogLiveLinkOBSDevice, Warning, "{DeviceName}: Request '{RequestType}' failed with OBS status code {StatusCode}.", GetSettings()->DisplayName, RequestType, StatusCode)
758 Объявляет — const TSharedPtr<FJsonObject>* ResponseDataObj = nullptr;
759 Вызывает InPayload->TryGetObjectField(TEXT("responseData"), ResponseDataObj)
760 Объявляет — TSharedRef<FJsonObject> ResponseData = ResponseDataObj ? ResponseDataObj->ToSharedRef() : MakeShared<FJsonObject>();
763 Объявляет — FResponseCallback Callback;
764 Если (!RequestId.IsEmpty() && PendingCallbacks.RemoveAndCopyValue(RequestId, Callback))
766   Вызывает Callback(ResponseData, bSuccess)
```

<a id="sym-886213"></a>

## ULiveLinkOBSDevice::SendIdentify

Plugins/VirtualProduction/LiveLinkOBSDevice/Source/LiveLinkOBSDevice/Private/Devices/LiveLinkOBSDevice.cpp, строка 775 · function

```
void ULiveLinkOBSDevice::SendIdentify(const FString & InAuthResponse)
```

AST · строки 775–793

```
777 Объявляет — TSharedRef<FJsonObject> Data = MakeShared<FJsonObject>();
778 Вызывает Data->SetNumberField(TEXT("rpcVersion"), 1)
779 Если (!InAuthResponse.IsEmpty())
781   Вызывает Data->SetStringField(TEXT("authentication"), InAuthResponse)
783 Вызывает Data->SetNumberField(TEXT("eventSubscriptions"), 1 << 6)
785 Объявляет — TSharedRef<FJsonObject> Root = MakeShared<FJsonObject>();
786 Вызывает Root->SetNumberField(TEXT("op"), OBSWebSocketOpCode::Identify)
787 Вызывает Root->SetObjectField(TEXT("d"), Data)
789 Объявляет — FString Out;
790 Объявляет — TSharedRef<TJsonWriter<>> Writer = TJsonWriterFactory<>::Create(&Out);
791 Вызывает FJsonSerializer::Serialize(Root, Writer)
792 Вызывает SendRaw(Out)
```

<a id="sym-886214"></a>

## ULiveLinkOBSDevice::SendRequest

Plugins/VirtualProduction/LiveLinkOBSDevice/Source/LiveLinkOBSDevice/Private/Devices/LiveLinkOBSDevice.cpp, строка 795 · function

```
FString ULiveLinkOBSDevice::SendRequest(const FString & InRequestType,TSharedPtr<FJsonObject> InRequestData,FResponseCallback InCallback)
```

AST · строки 795–827

```
797 Если (!WebSocket || !WebSocket->IsConnected())
799   Возвращает FString()
802 Объявляет — const FString RequestId = FString::Printf(TEXT("llhub-%u"), ++RequestCounter);
804 Объявляет — TSharedRef<FJsonObject> Data = MakeShared<FJsonObject>();
805 Вызывает Data->SetStringField(TEXT("requestType"), InRequestType)
806 Вызывает Data->SetStringField(TEXT("requestId"), RequestId)
807 Если (InRequestData.IsValid())
809   Вызывает Data->SetObjectField(TEXT("requestData"), InRequestData.ToSharedRef())
812 Объявляет — TSharedRef<FJsonObject> Root = MakeShared<FJsonObject>();
813 Вызывает Root->SetNumberField(TEXT("op"), OBSWebSocketOpCode::Request)
814 Вызывает Root->SetObjectField(TEXT("d"), Data)
816 Объявляет — FString Out;
817 Объявляет — TSharedRef<TJsonWriter<>> Writer = TJsonWriterFactory<>::Create(&Out);
818 Вызывает FJsonSerializer::Serialize(Root, Writer)
819 Вызывает SendRaw(Out)
821 Если (InCallback)
823   Вызывает PendingCallbacks.Add(RequestId, MoveTemp(InCallback))
826 Возвращает RequestId
```

<a id="sym-886215"></a>

## ULiveLinkOBSDevice::SendRaw

Plugins/VirtualProduction/LiveLinkOBSDevice/Source/LiveLinkOBSDevice/Private/Devices/LiveLinkOBSDevice.cpp, строка 829 · function

```
void ULiveLinkOBSDevice::SendRaw(const FString & InJson)
```

AST · строки 829–835

```
831 Если (WebSocket && WebSocket->IsConnected())
833   Вызывает WebSocket->Send(InJson)
```

<a id="sym-886216"></a>

## ULiveLinkOBSDevice::HandleSlateNameChanged

Plugins/VirtualProduction/LiveLinkOBSDevice/Source/LiveLinkOBSDevice/Private/Devices/LiveLinkOBSDevice.cpp, строка 842 · function

```
void ULiveLinkOBSDevice::HandleSlateNameChanged(FStringView InSlateName)
```

AST · строки 842–846

```
845 Операция — (void)InSlateName
```

<a id="sym-886217"></a>

## ULiveLinkOBSDevice::HandleTakeNumberChanged

Plugins/VirtualProduction/LiveLinkOBSDevice/Source/LiveLinkOBSDevice/Private/Devices/LiveLinkOBSDevice.cpp, строка 848 · function

```
void ULiveLinkOBSDevice::HandleTakeNumberChanged(int32 InTakeNumber)
```

AST · строки 848–852

```
851 Операция — (void)InTakeNumber
```

<a id="sym-886218"></a>

## ULiveLinkOBSDevice::EvaluateFilenameFormat

Plugins/VirtualProduction/LiveLinkOBSDevice/Source/LiveLinkOBSDevice/Private/Devices/LiveLinkOBSDevice.cpp, строка 854 · function

```
FString ULiveLinkOBSDevice::EvaluateFilenameFormat() const
```

AST · строки 854–867

```
856 Объявляет — UNamingTokensEngineSubsystem* TokenSubsystem = GEngine->GetEngineSubsystem<UNamingTokensEngineSubsystem>();
858 Объявляет — FNamingTokenFilterArgs FilterArgs;
859 Вызывает FilterArgs.AdditionalNamespacesToInclude.Add(TEXT("llh"))
861 Объявляет — FNamingTokenResultData Result = TokenSubsystem->EvaluateTokenText( FText::FromString(GetSettings()->FilenameFormat), FilterArgs );
866 Возвращает Result.EvaluatedText.ToString()
```

<a id="sym-886219"></a>

## ULiveLinkOBSDevice::QueryOriginalFilenameFormatting

Plugins/VirtualProduction/LiveLinkOBSDevice/Source/LiveLinkOBSDevice/Private/Devices/LiveLinkOBSDevice.cpp, строка 869 · function

```
void ULiveLinkOBSDevice::QueryOriginalFilenameFormatting()
```

AST · строки 869–905

```
871 Объявляет — TSharedRef<FJsonObject> RequestData = MakeShared<FJsonObject>();
872 Вызывает RequestData->SetStringField(TEXT("parameterCategory"), TEXT("Output"))
873 Вызывает RequestData->SetStringField(TEXT("parameterName"), TEXT("FilenameFormatting"))
875 Вызывает SendRequest(TEXT("GetProfileParameter"), RequestData, [WeakThis = TWeakObjectPtr<ULiveLinkOBSDevice>(this)](const TSharedRef<FJsonObject>& ResponseData, bool bSuccess) { TStrongObjectPtr<ULiveLinkOBSDevice> This = WeakThis.Pin(); if (!This.IsValid()) { return; } if (bSuccess) { FString Value; if (ResponseData->TryGetStringField(TEXT("parameterValue"), Value)) { This->OriginalFilenameFormatting = MoveTemp(Value); This->bOriginalFilenameCached = true; UE_LOGFMT(LogLiveLinkOBSDevice, Log, "{DeviceName}: Cached original OBS FilenameFormatting: '{Value}'.", This->GetSettings()->DisplayName, This->OriginalFilenameFormatting); } } else { UE_LOGFMT(LogLiveLinkOBSDevice, Warning, "{DeviceName}: Failed to query original OBS FilenameFormatting. " "The user's OBS filename format may be overwritten during Hub recordings.", This->GetSettings()->DisplayName); } })
```

<a id="sym-886220"></a>

## ULiveLinkOBSDevice::QueryOriginalFilenameFormatting::__anone31e1ad40602

Plugins/VirtualProduction/LiveLinkOBSDevice/Source/LiveLinkOBSDevice/Private/Devices/LiveLinkOBSDevice.cpp, строка 877 · function

```
ULiveLinkOBSDevice::QueryOriginalFilenameFormatting::__anone31e1ad40602(const TSharedRef<FJsonObject>& ResponseData, bool bSuccess)
```

Лямбда AST · строки 877–904

```
876 Захват лямбды — [WeakThis = TWeakObjectPtr<ULiveLinkOBSDevice>(this)]
878 Объявляет — TStrongObjectPtr<ULiveLinkOBSDevice> This = WeakThis.Pin();
879 Если (!This.IsValid())
881   Завершает вызов без значения
884 Если (bSuccess)
886   Объявляет — FString Value;
887   Если (ResponseData->TryGetStringField(TEXT("parameterValue"), Value))
889     Записывает в This->OriginalFilenameFormatting значение MoveTemp(Value)
890     Записывает в This->bOriginalFilenameCached значение true
892     Вызывает UE_LOGFMT(LogLiveLinkOBSDevice, Log, "{DeviceName}: Cached original OBS FilenameFormatting: '{Value}'.", This->GetSettings()->DisplayName, This->OriginalFilenameFormatting)
897 Иначе
899   Вызывает UE_LOGFMT(LogLiveLinkOBSDevice, Warning, "{DeviceName}: Failed to query original OBS FilenameFormatting. " "The user's OBS filename format may be overwritten during Hub recordings.", This->GetSettings()->DisplayName)
```

<a id="sym-886221"></a>

## ULiveLinkOBSDevice::RestoreOriginalFilenameFormatting

Plugins/VirtualProduction/LiveLinkOBSDevice/Source/LiveLinkOBSDevice/Private/Devices/LiveLinkOBSDevice.cpp, строка 907 · function

```
void ULiveLinkOBSDevice::RestoreOriginalFilenameFormatting()
```

AST · строки 907–927

```
909 Если (!bOriginalFilenameCached)
911   Вызывает UE_LOGFMT(LogLiveLinkOBSDevice, Warning, "{DeviceName}: Cannot restore OBS filename — original value was not cached.", GetSettings()->DisplayName)
914   Завершает вызов без значения
917 Вызывает UE_LOGFMT(LogLiveLinkOBSDevice, Log, "{DeviceName}: Restoring original OBS FilenameFormatting: '{Value}'.", GetSettings()->DisplayName, OriginalFilenameFormatting)
921 Объявляет — TSharedRef<FJsonObject> RequestData = MakeShared<FJsonObject>();
922 Вызывает RequestData->SetStringField(TEXT("parameterCategory"), TEXT("Output"))
923 Вызывает RequestData->SetStringField(TEXT("parameterName"), TEXT("FilenameFormatting"))
924 Вызывает RequestData->SetStringField(TEXT("parameterValue"), OriginalFilenameFormatting)
926 Вызывает SendRequest(TEXT("SetProfileParameter"), RequestData)
```

<a id="sym-886222"></a>

## ULiveLinkOBSDevice::QueryRecordDirectory

Plugins/VirtualProduction/LiveLinkOBSDevice/Source/LiveLinkOBSDevice/Private/Devices/LiveLinkOBSDevice.cpp, строка 934 · function

```
void ULiveLinkOBSDevice::QueryRecordDirectory()
```

AST · строки 934–960

```
936 Вызывает SendRequest(TEXT("GetRecordDirectory"), nullptr, [WeakThis = TWeakObjectPtr<ULiveLinkOBSDevice>(this)](const TSharedRef<FJsonObject>& ResponseData, bool bSuccess) { TStrongObjectPtr<ULiveLinkOBSDevice> This = WeakThis.Pin(); if (!This.IsValid()) { return; } if (bSuccess) { FString Directory; if (ResponseData->TryGetStringField(TEXT("recordDirectory"), Directory)) { This->CachedRecordDirectory = MoveTemp(Directory); UE_LOGFMT(LogLiveLinkOBSDevice, Log, "{DeviceName}: OBS record directory: {Dir}", This->GetSettings()->DisplayName, This->CachedRecordDirectory); } } // Now that we have the record directory (or failed trying), transition to Connected. // This triggers Capture Manager's auto-refresh of the take list. This->SetConnectionStatus(ELiveLinkDeviceConnectionStatus::Connected); })
```

<a id="sym-886223"></a>

## ULiveLinkOBSDevice::QueryRecordDirectory::__anone31e1ad40702

Plugins/VirtualProduction/LiveLinkOBSDevice/Source/LiveLinkOBSDevice/Private/Devices/LiveLinkOBSDevice.cpp, строка 938 · function

```
ULiveLinkOBSDevice::QueryRecordDirectory::__anone31e1ad40702(const TSharedRef<FJsonObject>& ResponseData, bool bSuccess)
```

Лямбда AST · строки 938–959

```
937 Захват лямбды — [WeakThis = TWeakObjectPtr<ULiveLinkOBSDevice>(this)]
939 Объявляет — TStrongObjectPtr<ULiveLinkOBSDevice> This = WeakThis.Pin();
940 Если (!This.IsValid())
942   Завершает вызов без значения
945 Если (bSuccess)
947   Объявляет — FString Directory;
948   Если (ResponseData->TryGetStringField(TEXT("recordDirectory"), Directory))
950     Записывает в This->CachedRecordDirectory значение MoveTemp(Directory)
951     Вызывает UE_LOGFMT(LogLiveLinkOBSDevice, Log, "{DeviceName}: OBS record directory: {Dir}", This->GetSettings()->DisplayName, This->CachedRecordDirectory)
958 Вызывает This->SetConnectionStatus(ELiveLinkDeviceConnectionStatus::Connected)
```

<a id="sym-886224"></a>

## ULiveLinkOBSDevice::AddTakeFromRecording

Plugins/VirtualProduction/LiveLinkOBSDevice/Source/LiveLinkOBSDevice/Private/Devices/LiveLinkOBSDevice.cpp, строка 962 · function

```
void ULiveLinkOBSDevice::AddTakeFromRecording(const FString & InOutputPath)
```

AST · строки 962–1017

```
964 Вызывает UE_LOGFMT(LogLiveLinkOBSDevice, Log, "{DeviceName}: Recording completed: {Path}", GetSettings()->DisplayName, InOutputPath)
967 Объявляет — FTakeMetadata TakeMetadata;
968 Записывает в TakeMetadata.Version.Major значение 4
969 Записывает в TakeMetadata.Version.Minor значение 1
970 Записывает в TakeMetadata.UniqueId значение FGuid::NewGuid().ToString(EGuidFormats::DigitsWithHyphensLower)
971 Записывает в TakeMetadata.DateTime значение FDateTime::Now()
972 Записывает в TakeMetadata.Device.Model значение TEXT("OBSStudio")
975 Если (!RecordingSlateName.IsEmpty())
977   Записывает в TakeMetadata.Slate значение RecordingSlateName
978   Записывает в TakeMetadata.TakeNumber значение (RecordingTakeNumber != INDEX_NONE) ? RecordingTakeNumber : 1
980 Иначе
983   Записывает в TakeMetadata.Slate значение FPaths::GetBaseFilename(InOutputPath)
984   Записывает в TakeMetadata.TakeNumber значение 1
987 Объявляет — FTakeMetadata::FVideo Video;
988 Записывает в Video.Name значение TEXT("video")
989 Записывает в Video.Path значение InOutputPath
990 Записывает в Video.PathType значение FTakeMetadata::FVideo::EPathType::File
991 Записывает в Video.Format значение FPaths::GetExtension(InOutputPath)
992 Записывает в Video.Orientation значение FTakeMetadata::FVideo::EOrientation::Original
994 Вызывает TakeMetadata.Video.Add(MoveTemp(Video))
997 Объявляет — using namespace UE::CaptureManager;
998 Объявляет — FVideoDeviceThumbnailExtractor ThumbnailExtractor;
999 Объявляет — TOptional<FTakeThumbnailData::FRawImage> RawImageOpt = ThumbnailExtractor.ExtractThumbnail(InOutputPath);
1000 Если (RawImageOpt.IsSet())
1002   Записывает в TakeMetadata.Thumbnail значение MoveTemp(RawImageOpt.GetValue())
1005 Объявляет — int32 TakeId = AddTake(MoveTemp(TakeMetadata));
1008 Объявляет — FScopeLock Lock(&FullTakePathsMutex);
1009 Вызывает FullTakePaths.Add(TakeId, InOutputPath)
1012 Вызывает PublishEvent<FIngestCapability_TakeAddedEvent>(TakeId)
1015 Вызывает RecordingSlateName.Empty()
1016 Записывает в RecordingTakeNumber значение INDEX_NONE
```

<a id="sym-886225"></a>

## ULiveLinkOBSDevice::ReadTakeFromFile

Plugins/VirtualProduction/LiveLinkOBSDevice/Source/LiveLinkOBSDevice/Private/Devices/LiveLinkOBSDevice.cpp, строка 1019 · function

```
TOptional<FTakeMetadata> ULiveLinkOBSDevice::ReadTakeFromFile(const FString & InVideoFilePath,const FString & InDiscoveryExpression) const
```

AST · строки 1019–1089

```
1021 Объявляет — FTakeMetadata TakeMetadata;
1023 Объявляет — FFileStatData FileData = IFileManager::Get().GetStatData(*InVideoFilePath);
1025 Объявляет — FString FileName = FPaths::GetBaseFilename(InVideoFilePath);
1027 Объявляет — FString SlateName;
1028 Объявляет — FString Name;
1029 Объявляет — int32 TakeNumber = INDEX_NONE;
1031 Если (InDiscoveryExpression != TEXT("<Auto>"))
1033   Объявляет — FTakeDiscoveryExpressionParser TokenParser(InDiscoveryExpression, FileName, OBSSupportedVideoFormats::Delimiters);
1034   Объявляет — bool bParse = TokenParser.Parse();
1036   Если (!bParse)
1038     Возвращает {}
1041   Записывает в SlateName значение TokenParser.GetSlateName()
1042   Записывает в TakeNumber значение TokenParser.GetTakeNumber()
1043   Записывает в Name значение TokenParser.GetName()
1046 Если (SlateName.IsEmpty())
1048   Записывает в SlateName значение MoveTemp(FileName)
1051 Если (TakeNumber == INDEX_NONE)
1053   Записывает в TakeNumber значение 1
1056 Если (Name.IsEmpty())
1058   Записывает в Name значение TEXT("video")
1061 Записывает в TakeMetadata.Version.Major значение 4
1062 Записывает в TakeMetadata.Version.Minor значение 1
1064 Записывает в TakeMetadata.Slate значение MoveTemp(SlateName)
1065 Записывает в TakeMetadata.TakeNumber значение TakeNumber
1066 Записывает в TakeMetadata.UniqueId значение FGuid::NewGuid().ToString(EGuidFormats::DigitsWithHyphensLower)
1067 Записывает в TakeMetadata.DateTime значение FileData.bIsValid ? FileData.CreationTime : FDateTime::Now()
1068 Записывает в TakeMetadata.Device.Model значение TEXT("OBSStudio")
1070 Объявляет — FTakeMetadata::FVideo Video;
1071 Записывает в Video.Name значение MoveTemp(Name)
1072 Записывает в Video.Format значение FPaths::GetExtension(InVideoFilePath)
1073 Записывает в Video.Path значение InVideoFilePath
1074 Записывает в Video.PathType значение FTakeMetadata::FVideo::EPathType::File
1075 Записывает в Video.Orientation значение FTakeMetadata::FVideo::EOrientation::Original
1077 Вызывает TakeMetadata.Video.Add(MoveTemp(Video))
1080 Объявляет — using namespace UE::CaptureManager;
1081 Объявляет — FVideoDeviceThumbnailExtractor ThumbnailExtractor;
1082 Объявляет — TOptional<FTakeThumbnailData::FRawImage> RawImageOpt = ThumbnailExtractor.ExtractThumbnail(InVideoFilePath);
1083 Если (RawImageOpt.IsSet())
1085   Записывает в TakeMetadata.Thumbnail значение MoveTemp(RawImageOpt.GetValue())
1088 Возвращает TakeMetadata
```

<a id="sym-886226"></a>

## ULiveLinkOBSDevice::IsOBSVideoFile

Plugins/VirtualProduction/LiveLinkOBSDevice/Source/LiveLinkOBSDevice/Private/Devices/LiveLinkOBSDevice.cpp, строка 1091 · function

```
bool ULiveLinkOBSDevice::IsOBSVideoFile(const FString & InFilePath)
```

AST · строки 1091–1095

```
1093 Объявляет — FString Extension = FPaths::GetExtension(InFilePath);
1094 Возвращает OBSSupportedVideoFormats::Extensions.Contains(Extension)
```

<a id="sym-886227"></a>

## ULiveLinkOBSDevice::DeriveDiscoveryExpression

Plugins/VirtualProduction/LiveLinkOBSDevice/Source/LiveLinkOBSDevice/Private/Devices/LiveLinkOBSDevice.cpp, строка 1097 · function

```
FString ULiveLinkOBSDevice::DeriveDiscoveryExpression(const FString & InFilenameFormat)
```

AST · строки 1097–1145

```
1102 Объявляет — FString Result;
1103 Вызывает Result.Reserve(InFilenameFormat.Len())
1105 Объявляет — int32 Index = 0;
1106 Цикл с условием — while (Index < InFilenameFormat.Len())
1108   Если (InFilenameFormat[Index] == '{')
1110     Объявляет — int32 CloseIndex = InFilenameFormat.Find(TEXT("}"), ESearchCase::CaseSensitive, ESearchDir::FromStart, Index + 1);
1111     Если (CloseIndex != INDEX_NONE)
1113       Объявляет — FString TokenName = InFilenameFormat.Mid(Index + 1, CloseIndex - Index - 1).ToLower();
1115       Если (TokenName == TEXT("slate"))
1117         Обновляет Result операцией += с TEXT("<Slate>")
1119       Иначе
1119         Если (TokenName == TEXT("take"))
1121           Обновляет Result операцией += с TEXT("<Take>")
1123         Иначе
1125           Обновляет Result операцией += с TEXT("<Any>")
1128       Записывает в Index значение CloseIndex + 1
1130     Иначе
1133       Обновляет Result операцией += с InFilenameFormat[Index]
1134       Операция — ++Index
1137   Иначе
1139     Обновляет Result операцией += с InFilenameFormat[Index]
1140     Операция — ++Index
1144 Возвращает Result
```

<a id="sym-886228"></a>

## ULiveLinkOBSDevice::ComputeAuthResponse

Plugins/VirtualProduction/LiveLinkOBSDevice/Source/LiveLinkOBSDevice/Private/Devices/LiveLinkOBSDevice.cpp, строка 1152 · function

```
FString ULiveLinkOBSDevice::ComputeAuthResponse(const FString & InPassword,const FString & InChallenge,const FString & InSalt)
```

AST · строки 1152–1173

```
1157 Объявляет — auto SHA256AndBase64 = [](const FString& InStr) -> FString { const FTCHARToUTF8 Utf8(*InStr); uint8 Digest[32]; #if LLOBS_WITH_OPENSSL SHA256_CTX Ctx; SHA256_Init(&Ctx); SHA256_Update(&Ctx, Utf8.Get(), Utf8.Length()); SHA256_Final(Digest, &Ctx); #else FMemory::Memzero(Digest); #endif return FBase64::Encode(Digest, sizeof(Digest)); };
1172 Возвращает SHA256AndBase64(SHA256AndBase64(InPassword + InSalt) + InChallenge)
```

<a id="sym-886229"></a>

## ULiveLinkOBSDevice::ComputeAuthResponse::__anone31e1ad40802

Plugins/VirtualProduction/LiveLinkOBSDevice/Source/LiveLinkOBSDevice/Private/Devices/LiveLinkOBSDevice.cpp, строка 1158 · function

```
FString ULiveLinkOBSDevice::ComputeAuthResponse::__anone31e1ad40802(const FString& InStr)
```

Лямбда AST · строки 1158–1170

```
1157 Захват лямбды — []
1159 Объявляет — const FTCHARToUTF8 Utf8(*InStr);
1160 Объявляет — uint8 Digest[32];
1161 Ветка препроцессора — #if LLOBS_WITH_OPENSSL
1162   Объявляет — SHA256_CTX Ctx;
1163   Вызывает SHA256_Init(&Ctx)
1164   Вызывает SHA256_Update(&Ctx, Utf8.Get(), Utf8.Length())
1165   Вызывает SHA256_Final(Digest, &Ctx)
1166   Ветка препроцессора — #else
1167     Вызывает FMemory::Memzero(Digest)
1169 Возвращает FBase64::Encode(Digest, sizeof(Digest))
```

<a id="sym-886230"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/VirtualProduction/LiveLinkOBSDevice/Source/LiveLinkOBSDevice/Private/Devices/LiveLinkOBSDevice.h, строка 11 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogLiveLinkOBSDevice,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-886231"></a>

## ULiveLinkOBSDeviceSettings::ULiveLinkOBSDeviceSettings

Plugins/VirtualProduction/LiveLinkOBSDevice/Source/LiveLinkOBSDevice/Private/Devices/LiveLinkOBSDevice.h, строка 27 · function

```
ULiveLinkOBSDeviceSettings::ULiveLinkOBSDeviceSettings()
```

AST · строки 27–30

```
29 Записывает в DisplayName значение TEXT("OBS Studio")
```

<a id="sym-886232"></a>

## ULiveLinkOBSDevice::GetSettings

Plugins/VirtualProduction/LiveLinkOBSDevice/Source/LiveLinkOBSDevice/Private/Devices/LiveLinkOBSDevice.h, строка 81 · function

```
ULiveLinkOBSDeviceSettings * ULiveLinkOBSDevice::GetSettings()
```

AST · строки 81–81

```
81 Возвращает GetDeviceSettings<ULiveLinkOBSDeviceSettings>()
```

<a id="sym-886233"></a>

## ULiveLinkOBSDevice::GetSettings

Plugins/VirtualProduction/LiveLinkOBSDevice/Source/LiveLinkOBSDevice/Private/Devices/LiveLinkOBSDevice.h, строка 82 · function

```
const ULiveLinkOBSDeviceSettings * ULiveLinkOBSDevice::GetSettings() const
```

AST · строки 82–82

```
82 Возвращает GetDeviceSettings<ULiveLinkOBSDeviceSettings>()
```

<a id="sym-886234"></a>

## ULiveLinkOBSDevice::GetSettingsClass

Plugins/VirtualProduction/LiveLinkOBSDevice/Source/LiveLinkOBSDevice/Private/Devices/LiveLinkOBSDevice.h, строка 85 · function

```
TSubclassOf<ULiveLinkDeviceSettings> ULiveLinkOBSDevice::GetSettingsClass() const
```

Возвращает результат ULiveLinkOBSDeviceSettings::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 85–85

```
85 Возвращает ULiveLinkOBSDeviceSettings::StaticClass()
```

<a id="sym-886235"></a>

## ULiveLinkOBSDevice::GetDeviceHealth

Plugins/VirtualProduction/LiveLinkOBSDevice/Source/LiveLinkOBSDevice/Private/Devices/LiveLinkOBSDevice.h, строка 86 · prototype

```
EDeviceHealth ULiveLinkOBSDevice::GetDeviceHealth() const
```

[Разбор связанной реализации](symbols-0887.md#sym-886182)

<a id="sym-886236"></a>

## ULiveLinkOBSDevice::GetHealthText

Plugins/VirtualProduction/LiveLinkOBSDevice/Source/LiveLinkOBSDevice/Private/Devices/LiveLinkOBSDevice.h, строка 87 · prototype

```
FText ULiveLinkOBSDevice::GetHealthText() const
```

[Разбор связанной реализации](symbols-0887.md#sym-886183)

<a id="sym-886237"></a>

## ULiveLinkOBSDevice::OnDeviceAdded

Plugins/VirtualProduction/LiveLinkOBSDevice/Source/LiveLinkOBSDevice/Private/Devices/LiveLinkOBSDevice.h, строка 88 · prototype

```
void ULiveLinkOBSDevice::OnDeviceAdded()
```

[Разбор связанной реализации](symbols-0887.md#sym-886184)

<a id="sym-886238"></a>

## ULiveLinkOBSDevice::OnDeviceRemoved

Plugins/VirtualProduction/LiveLinkOBSDevice/Source/LiveLinkOBSDevice/Private/Devices/LiveLinkOBSDevice.h, строка 89 · prototype

```
void ULiveLinkOBSDevice::OnDeviceRemoved()
```

[Разбор связанной реализации](symbols-0887.md#sym-886185)

<a id="sym-886239"></a>

## ULiveLinkOBSDevice::OnSettingChanged

Plugins/VirtualProduction/LiveLinkOBSDevice/Source/LiveLinkOBSDevice/Private/Devices/LiveLinkOBSDevice.h, строка 90 · prototype

```
void ULiveLinkOBSDevice::OnSettingChanged(const FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0887.md#sym-886186)

<a id="sym-886240"></a>

## ULiveLinkOBSDevice::GetConnectionStatus_Implementation

Plugins/VirtualProduction/LiveLinkOBSDevice/Source/LiveLinkOBSDevice/Private/Devices/LiveLinkOBSDevice.h, строка 94 · prototype

```
ELiveLinkDeviceConnectionStatus ULiveLinkOBSDevice::GetConnectionStatus_Implementation() const
```

[Разбор связанной реализации](symbols-0887.md#sym-886187)

Комментарий исходника

```
~ Begin ILiveLinkDeviceCapability_Connection interface
```

<a id="sym-886241"></a>

## ULiveLinkOBSDevice::GetHardwareId_Implementation

Plugins/VirtualProduction/LiveLinkOBSDevice/Source/LiveLinkOBSDevice/Private/Devices/LiveLinkOBSDevice.h, строка 95 · prototype

```
FString ULiveLinkOBSDevice::GetHardwareId_Implementation() const
```

[Разбор связанной реализации](symbols-0887.md#sym-886188)

<a id="sym-886242"></a>

## ULiveLinkOBSDevice::SetHardwareId_Implementation

Plugins/VirtualProduction/LiveLinkOBSDevice/Source/LiveLinkOBSDevice/Private/Devices/LiveLinkOBSDevice.h, строка 96 · function

```
bool ULiveLinkOBSDevice::SetHardwareId_Implementation(const FString & InHardwareID)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 96–96

```
96 Возвращает false
```

<a id="sym-886243"></a>

## ULiveLinkOBSDevice::Connect_Implementation

Plugins/VirtualProduction/LiveLinkOBSDevice/Source/LiveLinkOBSDevice/Private/Devices/LiveLinkOBSDevice.h, строка 97 · prototype

```
bool ULiveLinkOBSDevice::Connect_Implementation()
```

[Разбор связанной реализации](symbols-0887.md#sym-886189)

<a id="sym-886244"></a>

## ULiveLinkOBSDevice::Disconnect_Implementation

Plugins/VirtualProduction/LiveLinkOBSDevice/Source/LiveLinkOBSDevice/Private/Devices/LiveLinkOBSDevice.h, строка 98 · prototype

```
bool ULiveLinkOBSDevice::Disconnect_Implementation()
```

[Разбор связанной реализации](symbols-0887.md#sym-886190)

<a id="sym-886245"></a>

## ULiveLinkOBSDevice::SetConnectionStatus

Plugins/VirtualProduction/LiveLinkOBSDevice/Source/LiveLinkOBSDevice/Private/Devices/LiveLinkOBSDevice.h, строка 100 · prototype

```
void ULiveLinkOBSDevice::SetConnectionStatus(ELiveLinkDeviceConnectionStatus InStatus)
```

[Разбор связанной реализации](symbols-0887.md#sym-886191)

<a id="sym-886246"></a>

## ULiveLinkOBSDevice::StartRecording_Implementation

Plugins/VirtualProduction/LiveLinkOBSDevice/Source/LiveLinkOBSDevice/Private/Devices/LiveLinkOBSDevice.h, строка 105 · prototype

```
bool ULiveLinkOBSDevice::StartRecording_Implementation()
```

[Разбор связанной реализации](symbols-0887.md#sym-886192)

Комментарий исходника

```
~ Begin ILiveLinkDeviceCapability_Recording interface
```

<a id="sym-886247"></a>

## ULiveLinkOBSDevice::StopRecording_Implementation

Plugins/VirtualProduction/LiveLinkOBSDevice/Source/LiveLinkOBSDevice/Private/Devices/LiveLinkOBSDevice.h, строка 106 · prototype

```
bool ULiveLinkOBSDevice::StopRecording_Implementation()
```

[Разбор связанной реализации](symbols-0887.md#sym-886194)

<a id="sym-886248"></a>

## ULiveLinkOBSDevice::IsRecording_Implementation

Plugins/VirtualProduction/LiveLinkOBSDevice/Source/LiveLinkOBSDevice/Private/Devices/LiveLinkOBSDevice.h, строка 107 · prototype

```
bool ULiveLinkOBSDevice::IsRecording_Implementation() const
```

[Разбор связанной реализации](symbols-0887.md#sym-886195)

<a id="sym-886249"></a>

## ULiveLinkOBSDevice::GetFullTakePath

Plugins/VirtualProduction/LiveLinkOBSDevice/Source/LiveLinkOBSDevice/Private/Devices/LiveLinkOBSDevice.h, строка 112 · prototype

```
FString ULiveLinkOBSDevice::GetFullTakePath(UE::CaptureManager::FTakeId InTakeId) const
```

[Разбор связанной реализации](symbols-0887.md#sym-886196)

Комментарий исходника

```
~ Begin UBaseIngestLiveLinkDevice interface
```

<a id="sym-886250"></a>

## ULiveLinkOBSDevice::RunConvertAndUploadTake

Plugins/VirtualProduction/LiveLinkOBSDevice/Source/LiveLinkOBSDevice/Private/Devices/LiveLinkOBSDevice.h, строка 113 · prototype

```
void ULiveLinkOBSDevice::RunConvertAndUploadTake(const UIngestCapability_ProcessHandle * InProcessHandle,const UIngestCapability_Options * InIngestOptions)
```

[Разбор связанной реализации](symbols-0887.md#sym-886197)

<a id="sym-886251"></a>

## ULiveLinkOBSDevice::RunUpdateTakeList

Plugins/VirtualProduction/LiveLinkOBSDevice/Source/LiveLinkOBSDevice/Private/Devices/LiveLinkOBSDevice.h, строка 114 · prototype

```
void ULiveLinkOBSDevice::RunUpdateTakeList(UIngestCapability_UpdateTakeListCallback * InCallback)
```

[Разбор связанной реализации](symbols-0887.md#sym-886200)

<a id="sym-886252"></a>

## ULiveLinkOBSDevice::Connect

Plugins/VirtualProduction/LiveLinkOBSDevice/Source/LiveLinkOBSDevice/Private/Devices/LiveLinkOBSDevice.h, строка 122 · prototype

```
void ULiveLinkOBSDevice::Connect()
```

[Разбор связанной реализации](symbols-0887.md#sym-886202)

Комментарий исходника

```
Open the WebSocket connection to OBS.
```

<a id="sym-886253"></a>

## ULiveLinkOBSDevice::Disconnect

Plugins/VirtualProduction/LiveLinkOBSDevice/Source/LiveLinkOBSDevice/Private/Devices/LiveLinkOBSDevice.h, строка 125 · prototype

```
void ULiveLinkOBSDevice::Disconnect()
```

[Разбор связанной реализации](symbols-0887.md#sym-886203)

Комментарий исходника

```
Close the WebSocket connection gracefully.
```

<a id="sym-886254"></a>

## ULiveLinkOBSDevice::OnDisconnect

Plugins/VirtualProduction/LiveLinkOBSDevice/Source/LiveLinkOBSDevice/Private/Devices/LiveLinkOBSDevice.h, строка 128 · prototype

```
void ULiveLinkOBSDevice::OnDisconnect()
```

[Разбор связанной реализации](symbols-0887.md#sym-886204)

Комментарий исходника

```
Reset transient state (called on any disconnect path).
```

<a id="sym-886255"></a>

## ULiveLinkOBSDevice::HandleConnected

Plugins/VirtualProduction/LiveLinkOBSDevice/Source/LiveLinkOBSDevice/Private/Devices/LiveLinkOBSDevice.h, строка 135 · prototype

```
void ULiveLinkOBSDevice::HandleConnected()
```

[Разбор связанной реализации](symbols-0887.md#sym-886206)

Комментарий исходника

```
Called when the WebSocket connects. OBS sends a Hello immediately after.
```

<a id="sym-886256"></a>

## ULiveLinkOBSDevice::HandleMessage

Plugins/VirtualProduction/LiveLinkOBSDevice/Source/LiveLinkOBSDevice/Private/Devices/LiveLinkOBSDevice.h, строка 138 · prototype

```
void ULiveLinkOBSDevice::HandleMessage(const FString & InMessage)
```

[Разбор связанной реализации](symbols-0887.md#sym-886207)

Комментарий исходника

```
Called when the WebSocket receives a text message from OBS.
```

<a id="sym-886257"></a>

## ULiveLinkOBSDevice::HandleClosed

Plugins/VirtualProduction/LiveLinkOBSDevice/Source/LiveLinkOBSDevice/Private/Devices/LiveLinkOBSDevice.h, строка 141 · prototype

```
void ULiveLinkOBSDevice::HandleClosed(int32 StatusCode,const FString & Reason,bool bWasClean)
```

[Разбор связанной реализации](symbols-0887.md#sym-886208)

Комментарий исходника

```
Called when the WebSocket connection is lost.
```

<a id="sym-886258"></a>

## ULiveLinkOBSDevice::HandleError

Plugins/VirtualProduction/LiveLinkOBSDevice/Source/LiveLinkOBSDevice/Private/Devices/LiveLinkOBSDevice.h, строка 144 · prototype

```
void ULiveLinkOBSDevice::HandleError(const FString & Error)
```

[Разбор связанной реализации](symbols-0887.md#sym-886209)

Комментарий исходника

```
Called when the WebSocket encounters an error.
```

<a id="sym-886259"></a>

## ULiveLinkOBSDevice::HandleHello

Plugins/VirtualProduction/LiveLinkOBSDevice/Source/LiveLinkOBSDevice/Private/Devices/LiveLinkOBSDevice.h, строка 151 · prototype

```
void ULiveLinkOBSDevice::HandleHello(const TSharedRef<FJsonObject> & InPayload)
```

[Разбор связанной реализации](symbols-0887.md#sym-886210)

Комментарий исходника

```
Op 0 (Hello): OBS announces its version and optional auth challenge.
```

<a id="sym-886260"></a>

## ULiveLinkOBSDevice::HandleEvent

Plugins/VirtualProduction/LiveLinkOBSDevice/Source/LiveLinkOBSDevice/Private/Devices/LiveLinkOBSDevice.h, строка 154 · prototype

```
void ULiveLinkOBSDevice::HandleEvent(const TSharedRef<FJsonObject> & InPayload)
```

[Разбор связанной реализации](symbols-0887.md#sym-886211)

Комментарий исходника

```
Op 5 (Event): OBS pushed an event (e.g. RecordStateChanged).
```

<a id="sym-886261"></a>

## ULiveLinkOBSDevice::HandleResponse

Plugins/VirtualProduction/LiveLinkOBSDevice/Source/LiveLinkOBSDevice/Private/Devices/LiveLinkOBSDevice.h, строка 157 · prototype

```
void ULiveLinkOBSDevice::HandleResponse(const TSharedRef<FJsonObject> & InPayload)
```

[Разбор связанной реализации](symbols-0887.md#sym-886212)

Комментарий исходника

```
Op 7 (Response): OBS is responding to a request we sent.
```

<a id="sym-886262"></a>

## ULiveLinkOBSDevice::SendIdentify

Plugins/VirtualProduction/LiveLinkOBSDevice/Source/LiveLinkOBSDevice/Private/Devices/LiveLinkOBSDevice.h, строка 164 · prototype

```
void ULiveLinkOBSDevice::SendIdentify(const FString & InAuthResponse)
```

[Разбор связанной реализации](symbols-0887.md#sym-886213)

Комментарий исходника

```
Send an Identify (op 1) message. Pass the computed auth response, or empty string if auth is not required.
```

<a id="sym-886263"></a>

## ULiveLinkOBSDevice::SendRequest

Plugins/VirtualProduction/LiveLinkOBSDevice/Source/LiveLinkOBSDevice/Private/Devices/LiveLinkOBSDevice.h, строка 173 · prototype

```
FString ULiveLinkOBSDevice::SendRequest(const FString & InRequestType,TSharedPtr<FJsonObject> InRequestData=nullptr,FResponseCallback InCallback=nullptr)
```

[Разбор связанной реализации](symbols-0887.md#sym-886214)

Комментарий исходника

```
Send a request (op 6) to OBS. Returns the request ID used.
If a callback is provided, it will be invoked when the response arrives.
```

<a id="sym-886264"></a>

## ULiveLinkOBSDevice::SendRaw

Plugins/VirtualProduction/LiveLinkOBSDevice/Source/LiveLinkOBSDevice/Private/Devices/LiveLinkOBSDevice.h, строка 176 · prototype

```
void ULiveLinkOBSDevice::SendRaw(const FString & InJson)
```

[Разбор связанной реализации](symbols-0887.md#sym-886215)

Комментарий исходника

```
Build and send a raw JSON string over the WebSocket.
```

<a id="sym-886265"></a>

## ULiveLinkOBSDevice::HandleSlateNameChanged

Plugins/VirtualProduction/LiveLinkOBSDevice/Source/LiveLinkOBSDevice/Private/Devices/LiveLinkOBSDevice.h, строка 181 · prototype

```
void ULiveLinkOBSDevice::HandleSlateNameChanged(FStringView InSlateName)
```

[Разбор связанной реализации](symbols-0887.md#sym-886216)

Комментарий исходника

```
----------------------------------------------------------------
Live Link Hub session callbacks
----------------------------------------------------------------
```

<a id="sym-886266"></a>

## ULiveLinkOBSDevice::HandleTakeNumberChanged

Plugins/VirtualProduction/LiveLinkOBSDevice/Source/LiveLinkOBSDevice/Private/Devices/LiveLinkOBSDevice.h, строка 182 · prototype

```
void ULiveLinkOBSDevice::HandleTakeNumberChanged(int32 InTakeNumber)
```

[Разбор связанной реализации](symbols-0887.md#sym-886217)

<a id="sym-886267"></a>

## ULiveLinkOBSDevice::EvaluateFilenameFormat

Plugins/VirtualProduction/LiveLinkOBSDevice/Source/LiveLinkOBSDevice/Private/Devices/LiveLinkOBSDevice.h, строка 185 · prototype

```
FString ULiveLinkOBSDevice::EvaluateFilenameFormat() const
```

[Разбор связанной реализации](symbols-0887.md#sym-886218)

Комментарий исходника

```
Evaluate the FilenameFormat naming-tokens template and return the result.
```

<a id="sym-886268"></a>

## ULiveLinkOBSDevice::QueryOriginalFilenameFormatting

Plugins/VirtualProduction/LiveLinkOBSDevice/Source/LiveLinkOBSDevice/Private/Devices/LiveLinkOBSDevice.h, строка 192 · prototype

```
void ULiveLinkOBSDevice::QueryOriginalFilenameFormatting()
```

[Разбор связанной реализации](symbols-0887.md#sym-886219)

Комментарий исходника

```
Query the original FilenameFormatting value from OBS and cache it.
Called after identification. Also sent as part of the recording start
sequence so the cached value is always fresh when we restore.
```

<a id="sym-886269"></a>

## ULiveLinkOBSDevice::RestoreOriginalFilenameFormatting

Plugins/VirtualProduction/LiveLinkOBSDevice/Source/LiveLinkOBSDevice/Private/Devices/LiveLinkOBSDevice.h, строка 195 · prototype

```
void ULiveLinkOBSDevice::RestoreOriginalFilenameFormatting()
```

[Разбор связанной реализации](symbols-0887.md#sym-886221)

Комментарий исходника

```
Restore the original OBS FilenameFormatting that was cached.
```

<a id="sym-886270"></a>

## ULiveLinkOBSDevice::QueryRecordDirectory

Plugins/VirtualProduction/LiveLinkOBSDevice/Source/LiveLinkOBSDevice/Private/Devices/LiveLinkOBSDevice.h, строка 202 · prototype

```
void ULiveLinkOBSDevice::QueryRecordDirectory()
```

[Разбор связанной реализации](symbols-0887.md#sym-886222)

Комментарий исходника

```
Query OBS for its configured record directory and cache the result.
```

<a id="sym-886271"></a>

## ULiveLinkOBSDevice::AddTakeFromRecording

Plugins/VirtualProduction/LiveLinkOBSDevice/Source/LiveLinkOBSDevice/Private/Devices/LiveLinkOBSDevice.h, строка 205 · prototype

```
void ULiveLinkOBSDevice::AddTakeFromRecording(const FString & InOutputPath)
```

[Разбор связанной реализации](symbols-0887.md#sym-886224)

Комментарий исходника

```
Build a take from a completed recording (real-time path, known slate/take).
```

<a id="sym-886272"></a>

## ULiveLinkOBSDevice::ReadTakeFromFile

Plugins/VirtualProduction/LiveLinkOBSDevice/Source/LiveLinkOBSDevice/Private/Devices/LiveLinkOBSDevice.h, строка 208 · prototype

```
TOptional<FTakeMetadata> ULiveLinkOBSDevice::ReadTakeFromFile(const FString & InVideoFilePath,const FString & InDiscoveryExpression) const
```

[Разбор связанной реализации](symbols-0887.md#sym-886225)

Комментарий исходника

```
Build a take from a discovered video file (directory scan path, parsed naming).
```

<a id="sym-886273"></a>

## ULiveLinkOBSDevice::IsOBSVideoFile

Plugins/VirtualProduction/LiveLinkOBSDevice/Source/LiveLinkOBSDevice/Private/Devices/LiveLinkOBSDevice.h, строка 211 · prototype

```
bool ULiveLinkOBSDevice::IsOBSVideoFile(const FString & InFilePath)
```

[Разбор связанной реализации](symbols-0887.md#sym-886226)

Комментарий исходника

```
Returns true if the file extension is a video format OBS can produce.
```

<a id="sym-886274"></a>

## ULiveLinkOBSDevice::DeriveDiscoveryExpression

Plugins/VirtualProduction/LiveLinkOBSDevice/Source/LiveLinkOBSDevice/Private/Devices/LiveLinkOBSDevice.h, строка 217 · prototype

```
FString ULiveLinkOBSDevice::DeriveDiscoveryExpression(const FString & InFilenameFormat)
```

[Разбор связанной реализации](symbols-0887.md#sym-886227)

Комментарий исходника

```
Convert a FilenameFormat (NamingTokens syntax) to a TakeDiscoveryExpression.
E.g. "{slate}-{take}" -> "<Slate>-<Take>", "{slate}_{take}_{yyyy}" -> "<Slate>_<Take>_<Any>"
```

<a id="sym-886275"></a>

## ULiveLinkOBSDevice::ComputeAuthResponse

Plugins/VirtualProduction/LiveLinkOBSDevice/Source/LiveLinkOBSDevice/Private/Devices/LiveLinkOBSDevice.h, строка 224 · prototype

```
FString ULiveLinkOBSDevice::ComputeAuthResponse(const FString & InPassword,const FString & InChallenge,const FString & InSalt)
```

[Разбор связанной реализации](symbols-0887.md#sym-886228)

Комментарий исходника

```
Compute the OBS WebSocket v5 auth response string.
```

<a id="sym-886276"></a>

## FLiveLinkOBSDeviceModule::StartupModule

Plugins/VirtualProduction/LiveLinkOBSDevice/Source/LiveLinkOBSDevice/Private/LiveLinkOBSDeviceModule.cpp, строка 12 · function

```
void FLiveLinkOBSDeviceModule::StartupModule()
```

AST · строки 12–23

```
14 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
17 Вызывает PropertyModule.RegisterCustomClassLayout( ULiveLinkOBSDeviceSettings::StaticClass()->GetFName(), FOnGetDetailCustomizationInstance::CreateStatic( &FLiveLinkOBSDeviceSettingsCustomization::MakeInstance))
22 Вызывает PropertyModule.NotifyCustomizationModuleChanged()
```

<a id="sym-886277"></a>

## FLiveLinkOBSDeviceModule::ShutdownModule

Plugins/VirtualProduction/LiveLinkOBSDevice/Source/LiveLinkOBSDevice/Private/LiveLinkOBSDeviceModule.cpp, строка 25 · function

```
void FLiveLinkOBSDeviceModule::ShutdownModule()
```

AST · строки 25–35

```
27 Если (FModuleManager::Get().IsModuleLoaded("PropertyEditor"))
29   Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
32   Вызывает PropertyModule.UnregisterCustomClassLayout( ULiveLinkOBSDeviceSettings::StaticClass()->GetFName())
```

<a id="sym-886278"></a>

## IMPLEMENT_MODULE

Plugins/VirtualProduction/LiveLinkOBSDevice/Source/LiveLinkOBSDevice/Private/LiveLinkOBSDeviceModule.cpp, строка 38 · prototype

```
IMPLEMENT_MODULE(FLiveLinkOBSDeviceModule,LiveLinkOBSDevice)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-886279"></a>

## DEFINE_LOG_CATEGORY

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIO.cpp, строка 7 · prototype

```
DEFINE_LOG_CATEGORY(LogLiveLinkOpenTrackIO)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-886280"></a>

## FLiveLinkOpenTrackIOModule::StartupModule

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIO.cpp, строка 9 · function

```
void FLiveLinkOpenTrackIOModule::StartupModule()
```

AST · строки 9–11

```
10 Пустое тело функции.
```

<a id="sym-886281"></a>

## FLiveLinkOpenTrackIOModule::ShutdownModule

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIO.cpp, строка 13 · function

```
void FLiveLinkOpenTrackIOModule::ShutdownModule()
```

AST · строки 13–15

```
14 Пустое тело функции.
```

<a id="sym-886282"></a>

## LiveLinkOpenTrackIOConversions::__anon0229827c0111::ConvertBrownConradyOTRKToOpenCV

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOConversions.cpp, строка 15 · function

```
void LiveLinkOpenTrackIOConversions::__anon0229827c0111::ConvertBrownConradyOTRKToOpenCV(const TArray<float> & InRadial,const TArray<float> & InTangential,float FocalLength_mm,TArray<float> & OutParameters)
```

AST · строки 15–66

```
26 Вызывает OutParameters.Empty(8)
31 Если (InRadial.Num() >= 6 && FocalLength_mm > KINDA_SMALL_NUMBER)
33   Объявляет — const float F2 = FocalLength_mm * FocalLength_mm;
34   Объявляет — const float F4 = F2 * F2;
35   Объявляет — const float F6 = F4 * F2;
38   Вызывает OutParameters.Add(InRadial[0] * F2)
39   Вызывает OutParameters.Add(InRadial[2] * F4)
40   Вызывает OutParameters.Add(InRadial[4] * F6)
41   Вызывает OutParameters.Add(InRadial[1] * F2)
42   Вызывает OutParameters.Add(InRadial[3] * F4)
43   Вызывает OutParameters.Add(InRadial[5] * F6)
45 Иначе
48   Цикл — for (int32 Idx = 0; Idx < 6; ++Idx)
50     Вызывает OutParameters.Add(0.0f)
55 Если (InTangential.Num() >= 2 && FocalLength_mm > KINDA_SMALL_NUMBER)
57   Вызывает OutParameters.Add(InTangential[0] * FocalLength_mm)
58   Вызывает OutParameters.Add(InTangential[1] * FocalLength_mm)
60 Иначе
63   Вызывает OutParameters.Add(0.0f)
64   Вызывает OutParameters.Add(0.0f)
```

<a id="sym-886283"></a>

## LiveLinkOpenTrackIOConversions::__anon0229827c0111::RequiresParameterConversion

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOConversions.cpp, строка 70 · function

```
bool LiveLinkOpenTrackIOConversions::__anon0229827c0111::RequiresParameterConversion(const FName & OTRKModelName)
```

AST · строки 70–73

```
72 Возвращает (OTRKModelName == UE::OpenTrackIO::BrownConradyDU || OTRKModelName == UE::OpenTrackIO::BrownConradyUD)
```

<a id="sym-886284"></a>

## LiveLinkOpenTrackIOConversions::ToUnrealLens

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOConversions.cpp, строка 76 · function

```
void LiveLinkOpenTrackIOConversions::ToUnrealLens(FLiveLinkLensFrameData & OutUnrealLensData,const FLiveLinkOpenTrackIOLens * InLensData,const FLiveLinkOpenTrackIOStaticCamera * InCamera)
```

AST · строки 76–179

```
83 Если (InLensData)
85   Если (InLensData->FocusDistance.IsSet())
87     Записывает в OutUnrealLensData.FocusDistance значение InLensData->FocusDistance.GetValue() * MetersToCentimeters
90   Если (InLensData->FStop.IsSet())
92     Записывает в OutUnrealLensData.Aperture значение InLensData->FStop.GetValue()
95   Если (InLensData->PinholeFocalLength.IsSet())
97     Записывает в OutUnrealLensData.FocalLength значение InLensData->PinholeFocalLength.GetValue()
102 Если (InCamera)
104   Если (InCamera->ActiveSensorPhysicalDimensions.Height.IsSet())
106     Записывает в OutUnrealLensData.FilmBackHeight значение InCamera->ActiveSensorPhysicalDimensions.Height.GetValue()
109   Если (InCamera->ActiveSensorPhysicalDimensions.Width.IsSet())
111     Записывает в OutUnrealLensData.FilmBackWidth значение InCamera->ActiveSensorPhysicalDimensions.Width.GetValue()
118 Если (InCamera && InLensData && InCamera->ActiveSensorPhysicalDimensions.Height.IsSet() && InCamera->ActiveSensorPhysicalDimensions.Width.IsSet() && InLensData->PinholeFocalLength.IsSet() )
124   Объявляет — const float Width_mm = InCamera->ActiveSensorPhysicalDimensions.Width.GetValue();
125   Объявляет — const float Height_mm = InCamera->ActiveSensorPhysicalDimensions.Height.GetValue();
126   Объявляет — const float F_mm = InLensData->PinholeFocalLength.GetValue();
128   Если ((Width_mm > KINDA_SMALL_NUMBER) && (Height_mm > KINDA_SMALL_NUMBER))
135     Записывает в OutUnrealLensData.PrincipalPoint.X значение 0.5 + InLensData->ProjectionOffset.X / Width_mm
136     Записывает в OutUnrealLensData.PrincipalPoint.Y значение 0.5 + InLensData->ProjectionOffset.Y / Height_mm
144     Записывает в OutUnrealLensData.FxFy.X значение F_mm / Width_mm
145     Записывает в OutUnrealLensData.FxFy.Y значение F_mm / Height_mm
150     Если (InLensData->Distortion.Num() > 0)
153       Объявляет — const FLiveLinkOpenTrackIOLens_DistortionCoeff& Distortion = InLensData->Distortion[0];
155       Объявляет — FName OTRKModelName = Distortion.Model.IsNone() ? UE::OpenTrackIO::BrownConradyDU : Distortion.Model;
158       Если (RequiresParameterConversion(OTRKModelName))
160         Вызывает ConvertBrownConradyOTRKToOpenCV( Distortion.Radial, Distortion.Tangential, F_mm, OutUnrealLensData.DistortionParameters )
167       Иначе
170         Вызывает OutUnrealLensData.DistortionParameters.Empty()
172         Вызывает OutUnrealLensData.DistortionParameters.Append(Distortion.Radial.GetData(), Distortion.Radial.Num())
173         Вызывает OutUnrealLensData.DistortionParameters.Append(Distortion.Tangential.GetData(), Distortion.Tangential.Num())
174         Вызывает OutUnrealLensData.DistortionParameters.Append(Distortion.Custom.GetData(), Distortion.Custom.Num())
```

<a id="sym-886285"></a>

## LiveLinkOpenTrackIOConversions::ToUnrealLens

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOConversions.h, строка 36 · prototype

```
void LiveLinkOpenTrackIOConversions::ToUnrealLens(FLiveLinkLensFrameData & OutUnrealLensData,const FLiveLinkOpenTrackIOLens * InLensData,const FLiveLinkOpenTrackIOStaticCamera * InCamera)
```

[Разбор связанной реализации](symbols-0887.md#sym-886284)

Комментарий исходника

```
Populate Live Link Lens Frame Data from relevant OpenTrackIO structures
```

<a id="sym-886286"></a>

## LiveLinkOpenTrackIOConversions::ToUnrealTranslation

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOConversions.h, строка 43 · function

```
FVector LiveLinkOpenTrackIOConversions::ToUnrealTranslation(const FLiveLinkOpenTrackIO_XYZ & InXYZ)
```

AST · строки 43–46

```
45 Возвращает FVector(InXYZ.Y, InXYZ.X, InXYZ.Z) * MetersToCentimeters
```

<a id="sym-886287"></a>

## LiveLinkOpenTrackIOConversions::ToUnrealScale

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOConversions.h, строка 49 · function

```
FVector LiveLinkOpenTrackIOConversions::ToUnrealScale(const FLiveLinkOpenTrackIO_XYZ & InXYZ)
```

Возвращает результат FVector с аргументами InXYZ.Y, InXYZ.X, InXYZ.Z. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 49–52

```
51 Возвращает FVector(InXYZ.Y, InXYZ.X, InXYZ.Z)
```

<a id="sym-886288"></a>

## LiveLinkOpenTrackIOConversions::ToUnrealRotation

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOConversions.h, строка 55 · function

```
FRotator LiveLinkOpenTrackIOConversions::ToUnrealRotation(const FLiveLinkOpenTrackIO_Rotator & InRotator)
```

Возвращает результат FRotator с аргументами InRotator.Tilt, -InRotator.Pan, InRotator.Roll. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–58

```
57 Возвращает FRotator(InRotator.Tilt, -InRotator.Pan, InRotator.Roll)
```

<a id="sym-886289"></a>

## LiveLinkOpenTrackIOConversions::ToUnrealTransform

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOConversions.h, строка 61 · function

```
FTransform LiveLinkOpenTrackIOConversions::ToUnrealTransform(const FLiveLinkOpenTrackIOTransform & InTransform)
```

AST · строки 61–68

```
63 Возвращает FTransform( ToUnrealRotation(InTransform.Rotation), ToUnrealTranslation(InTransform.Translation), ToUnrealScale(InTransform.Scale) )
```

<a id="sym-886290"></a>

## FLiveLinkOpenTrackIODatagramHeader::IsLastSegment

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIODatagram.h, строка 74 · function

```
bool FLiveLinkOpenTrackIODatagramHeader::IsLastSegment() const
```

AST · строки 74–77

```
76 Возвращает LastSegmentFlagAndPayloadLength & 0x8000
```

<a id="sym-886291"></a>

## FLiveLinkOpenTrackIODatagramHeader::GetPayloadSize

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIODatagram.h, строка 80 · function

```
uint16 FLiveLinkOpenTrackIODatagramHeader::GetPayloadSize() const
```

AST · строки 80–85

```
82 Операция — static_assert(sizeof(FLiveLinkOpenTrackIODatagramHeader) == 16, "OpenTrackIO header is expected to be 16 bytes.");
84 Возвращает LastSegmentFlagAndPayloadLength & 0x7FFF
```

<a id="sym-886292"></a>

## FLiveLinkOpenTrackIOPayload::AddBytes

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOParser.cpp, строка 35 · function

```
void FLiveLinkOpenTrackIOPayload::AddBytes(uint32 InOffset,TArrayView<const uint8> InBytes)
```

AST · строки 35–52

```
37 Объявляет — const float PayloadSizeLimitInFloatBytes = PayloadSizeLimitInMb * 1024 * 1024;
38 Объявляет — const uint32 PayloadLimitBytes = static_cast<uint32>(PayloadSizeLimitInFloatBytes);
40 Если ((PayloadBytes.Num() + InOffset + InBytes.Num()) > PayloadLimitBytes)
42   Записывает в bValidPayload значение false
43   Вызывает UE_LOGF(LogLiveLinkOpenTrackIO, Error, "Payload size limit exceeded %f MB. Use OpenTrackIO.PayloadSizeLimit to adjust this limit.", PayloadSizeLimitInMb)
44   Завершает вызов без значения
46 Вызывает Sections.Add(FSegmentSection{ InOffset, InBytes.Num() })
49 Вызывает PayloadBytes.SetNum(InOffset + InBytes.Num())
51 Вызывает FMemory::Memcpy(PayloadBytes.GetData()+InOffset, InBytes.GetData(), InBytes.Num())
```

<a id="sym-886293"></a>

## FLiveLinkOpenTrackIOPayload::IsComplete

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOParser.cpp, строка 54 · function

```
bool FLiveLinkOpenTrackIOPayload::IsComplete() const
```

AST · строки 54–95

```
56 Если (!bValidPayload)
58   Возвращает false
61 Объявляет — int32 TotalBytes = 0;
63 Перебор — for (const FSegmentSection& Section : Sections)
65   Обновляет TotalBytes операцией += с Section.Size
68 Если (TotalBytes != PayloadBytes.Num())
71   Возвращает false
76 Вызывает Algo::Sort( Sections, [](const FSegmentSection& A, const FSegmentSection& B) { return A.Offset < B.Offset; } )
84 Объявляет — bool bOverlaps = false;
86 Цикл — for (int32 Index = 1; !bOverlaps && Index < Sections.Num(); Index++)
88   Если ((Sections[Index - 1].Offset + Sections[Index - 1].Size) < Sections[Index].Offset)
90     Записывает в bOverlaps значение true
91     Выходит из ближайшего цикла или switch — break;
94 Возвращает !bOverlaps
```

<a id="sym-886294"></a>

## FLiveLinkOpenTrackIOPayload::IsComplete::__anon6e7522700102

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOParser.cpp, строка 79 · function

```
FLiveLinkOpenTrackIOPayload::IsComplete::__anon6e7522700102(const FSegmentSection& A, const FSegmentSection& B)
```

Лямбда AST · строки 79–81

```
78 Захват лямбды — []
80 Возвращает A.Offset < B.Offset
```

<a id="sym-886295"></a>

## UE::OpenTrackIO::Private::TryReadStructOptional

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOParser.cpp, строка 109 · function

```
bool UE::OpenTrackIO::Private::TryReadStructOptional(const TSharedPtr<FJsonValue> & JsonValue,FProperty * Property,void * ContainerPtr)
```

AST · строки 109–197

```
116 Объявляет — FStructProperty* StructProperty = CastField<FStructProperty>(Property);
118 Если (!StructProperty)
120   Возвращает false
125 Объявляет — UScriptStruct* ScriptStruct = StructProperty->Struct;
127 Если (!IsOpenTrackIOOptionalType(ScriptStruct))
129   Возвращает false
134 Объявляет — FProperty* ValueProperty = ScriptStruct->FindPropertyByName(OptionalTypeValueName);
136 Если (!ValueProperty)
138   Возвращает false
143 Объявляет — FNumericProperty* NumericProperty = CastField<FNumericProperty>(ValueProperty);
145 Если (!NumericProperty)
147   Возвращает false
152 Если (!ContainerPtr)
154   Возвращает false
157 Объявляет — void* NumericPtr = NumericProperty->ContainerPtrToValuePtr<void>(ContainerPtr);
159 Если (!NumericPtr)
161   Возвращает false
166 Если (NumericProperty->IsFloatingPoint())
168   Вызывает NumericProperty->SetFloatingPointPropertyValue(NumericPtr, JsonValue->AsNumber())
170 Иначе
170   Если (NumericProperty->IsInteger())
172     Если (JsonValue->Type == EJson::String)
175       Вызывает NumericProperty->SetIntPropertyValue(NumericPtr, FCString::Atoi64(*JsonValue->AsString()))
177     Иначе
179       Вызывает NumericProperty->SetIntPropertyValue(NumericPtr, (int64)JsonValue->AsNumber())
182   Иначе
184     Возвращает false
189 Объявляет — FBoolProperty* BoolProp = CastField<FBoolProperty>(ScriptStruct->FindPropertyByName(OptionalTypeIsSetName));
191 Если (BoolProp)
193   Вызывает BoolProp->SetPropertyValue_InContainer(ContainerPtr, true)
196 Возвращает true
```

<a id="sym-886296"></a>

## UE::OpenTrackIO::Private::TryReadTOptional

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOParser.cpp, строка 208 · function

```
bool UE::OpenTrackIO::Private::TryReadTOptional(const TSharedPtr<FJsonValue> & JsonValue,FProperty * Property,void * Value)
```

AST · строки 208–271

```
213 Объявляет — FOptionalProperty* OptionalProperty = CastField<FOptionalProperty>(Property);
215 Если (!OptionalProperty)
217   Возвращает false
222 Объявляет — FNumericProperty* NumericProperty = CastField<FNumericProperty>(OptionalProperty->GetValueProperty());
224 Если (!NumericProperty)
226   Возвращает false
231 Если (NumericProperty->IsFloatingPoint())
233   Объявляет — void* OptionalValue = OptionalProperty->MarkSetAndGetInitializedValuePointerToReplace(Value);
235   Если (!OptionalValue)
237     Возвращает false
240   Вызывает NumericProperty->SetFloatingPointPropertyValue(OptionalValue, JsonValue->AsNumber())
242   Возвращает true
247 Если (NumericProperty->IsInteger())
249   Объявляет — void* OptionalValue = OptionalProperty->MarkSetAndGetInitializedValuePointerToReplace(Value);
251   Если (!OptionalValue)
253     Возвращает false
256   Если (JsonValue->Type == EJson::String)
259     Вызывает NumericProperty->SetIntPropertyValue(OptionalValue, FCString::Atoi64(*JsonValue->AsString()))
261   Иначе
263     Вызывает NumericProperty->SetIntPropertyValue(OptionalValue, (int64)JsonValue->AsNumber())
266   Возвращает true
270 Возвращает false
```

<a id="sym-886297"></a>

## UE::OpenTrackIO::Private::JsonOptionalImporterCallback

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOParser.cpp, строка 283 · function

```
bool UE::OpenTrackIO::Private::JsonOptionalImporterCallback(const TSharedPtr<FJsonValue> & JsonValue,FProperty * Property,void * Value)
```

AST · строки 283–293

```
286 Если (TryReadStructOptional(JsonValue, Property, Value))
288   Возвращает true
292 Возвращает TryReadTOptional(JsonValue, Property, Value)
```

<a id="sym-886298"></a>

## UE::OpenTrackIO::Private::ParseJsonBlob

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOParser.cpp, строка 295 · function

```
TOptional<FLiveLinkOpenTrackIOData> UE::OpenTrackIO::Private::ParseJsonBlob(const FString & JsonBlob)
```

AST · строки 295–328

```
297 Объявляет — TSharedPtr<FJsonObject> JsonObject;
298 Вызывает FJsonSerializer::Deserialize(TJsonReaderFactory<TCHAR>::Create(*JsonBlob), JsonObject)
300 Объявляет — TOptional<FLiveLinkOpenTrackIOData> OutData;
301 Если (!JsonObject)
303   Возвращает OutData
306 Объявляет — TSharedPtr<FJsonValue> StaticData = JsonObject->TryGetField(TEXT("static"));
307 Объявляет — TSharedPtr<FJsonValue> LensData = JsonObject->TryGetField(TEXT("lens"));
308 Объявляет — TSharedPtr<FJsonValue> TrackerData = JsonObject->TryGetField(TEXT("timing"));
309 Объявляет — TSharedPtr<FJsonValue> ProtocolData = JsonObject->TryGetField(TEXT("protocol"));
312 Если (!StaticData && !LensData && !TrackerData && !ProtocolData)
314   Возвращает OutData
317 Объявляет — FLiveLinkOpenTrackIOData Data;
320 Объявляет — FJsonObjectConverter::CustomImportCallback OptionalNumericImporter;
321 Вызывает OptionalNumericImporter.BindStatic(JsonOptionalImporterCallback)
323 Если (FJsonObjectConverter::JsonObjectStringToUStruct(JsonBlob, &Data, 0, 0, false, nullptr, &OptionalNumericImporter))
325   Вызывает OutData.Emplace(MoveTemp(Data))
327 Возвращает OutData
```

<a id="sym-886299"></a>

## UE::OpenTrackIO::Private::ParseCborBlob

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOParser.cpp, строка 330 · function

```
TOptional<FLiveLinkOpenTrackIOData> UE::OpenTrackIO::Private::ParseCborBlob(TArrayView<const uint8> InBytes)
```

AST · строки 330–352

```
332 Объявляет — TOptional<FLiveLinkOpenTrackIOData> OutData;
333 Если (InBytes.IsEmpty())
335   Возвращает OutData
338 Объявляет — FMemoryReaderView Reader(InBytes);
339 Объявляет — FOpenTrackIOCborStructDeserializerBackend Deserializer(Reader);
341 Объявляет — UScriptStruct* InType = TBaseStructure<FLiveLinkOpenTrackIOData>::Get();
343 Объявляет — FLiveLinkOpenTrackIOData Data;
344 Объявляет — const bool bReadCbor = FStructDeserializer::Deserialize(&Data, *InType, Deserializer) && !Reader.GetError();
346 Если (bReadCbor)
348   Вызывает OutData.Emplace(MoveTemp(Data))
351 Возвращает OutData
```

<a id="sym-886300"></a>

## UE::OpenTrackIO::Private::CalculateChecksum

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOParser.cpp, строка 358 · function

```
uint16_t UE::OpenTrackIO::Private::CalculateChecksum(TArrayView<const uint8> HeaderBytes,TArrayView<const uint8> PayloadBytes)
```

AST · строки 358–385

```
360 Объявляет — uint32_t C0 = 0;
361 Объявляет — uint32_t C1 = 0;
363 Объявляет — auto CalcFletcher16Chunk = [&](const uint8* Data, uint32 Len) { while (Len > 0) { uint32 BlockLen = Len > 5802 ? 5802 : Len; Len -= BlockLen; do { C0 += *Data++; C1 += C0; } while (--BlockLen); C0 %= ChecksumModulo; C1 %= ChecksumModulo; } };
381 Вызывает CalcFletcher16Chunk(HeaderBytes.GetData(), HeaderBytes.Num())
382 Вызывает CalcFletcher16Chunk(PayloadBytes.GetData(), PayloadBytes.Num())
384 Возвращает static_cast<uint16>((C1 << 8) | C0)
```

<a id="sym-886301"></a>

## UE::OpenTrackIO::Private::CalculateChecksum::__anon6e7522700202

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOParser.cpp, строка 364 · function

```
UE::OpenTrackIO::Private::CalculateChecksum::__anon6e7522700202(const uint8* Data, uint32 Len)
```

Лямбда AST · строки 364–379

```
363 Захват лямбды — [&]
365 Цикл с условием — while (Len > 0)
367   Объявляет — uint32 BlockLen = Len > 5802 ? 5802 : Len;
369   Обновляет Len операцией -= с BlockLen
371   Тело цикла — do
372     Обновляет C0 операцией += с *Data++
373     Обновляет C1 операцией += с C0
371   Условие продолжения — (--BlockLen)
376   Обновляет C0 операцией %= с ChecksumModulo
377   Обновляет C1 операцией %= с ChecksumModulo
```

<a id="sym-886302"></a>

## UE::OpenTrackIO::Private::ByteSwap

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOParser.cpp, строка 394 · function

```
uint16 UE::OpenTrackIO::Private::ByteSwap(uint16 InVal)
```

AST · строки 394–401

```
396 Ветка препроцессора — #if PLATFORM_LITTLE_ENDIAN
397   Возвращает BYTESWAP_ORDER16(InVal)
398   Ветка препроцессора — #else
399     Возвращает InVal
```

<a id="sym-886303"></a>

## UE::OpenTrackIO::Private::ByteSwap

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOParser.cpp, строка 403 · function

```
uint32 UE::OpenTrackIO::Private::ByteSwap(uint32 InVal)
```

AST · строки 403–410

```
405 Ветка препроцессора — #if PLATFORM_LITTLE_ENDIAN
406   Возвращает BYTESWAP_ORDER32(InVal)
407   Ветка препроцессора — #else
408     Возвращает InVal
```

<a id="sym-886304"></a>

## UE::OpenTrackIO::Private::operator <<

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOParser.cpp, строка 412 · function

```
FArchive & UE::OpenTrackIO::Private::operator <<(FArchive & Ar,FLiveLinkOpenTrackIODatagramHeader & Header)
```

Границы Ctags · строки 412–440

```
415 Объявляет — uint32 Identifier;
416 Операция — Ar << Identifier
417 Записывает в Header.Identifier значение ByteSwap(Identifier)
420 Операция — Ar << Header.Reserved
421 Операция — Ar << Header.Encoding
423 Объявляет — uint16 SequenceNumber;
424 Операция — Ar << SequenceNumber
425 Записывает в Header.SequenceNumber значение ByteSwap(SequenceNumber)
427 Объявляет — uint32 SegmentOffset;
428 Операция — Ar << SegmentOffset
429 Записывает в Header.SegmentOffset значение ByteSwap(SegmentOffset)
431 Объявляет — uint16 SegmentAndPayloadLength;
432 Операция — Ar << SegmentAndPayloadLength
433 Записывает в Header.LastSegmentFlagAndPayloadLength значение ByteSwap(SegmentAndPayloadLength)
435 Объявляет — uint16 Checksum;
436 Операция — Ar << Checksum
437 Записывает в Header.Checksum значение ByteSwap(Checksum)
439 Возвращает Ar
```

<a id="sym-886305"></a>

## UE::OpenTrackIO::Private::IsHeaderValid

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOParser.cpp, строка 442 · function

```
bool UE::OpenTrackIO::Private::IsHeaderValid(TArrayView<const uint8> Bytes)
```

AST · строки 442–468

```
444 Объявляет — const uint32 HeaderSize = sizeof(FLiveLinkOpenTrackIODatagramHeader);
446 Если (Bytes.Num() < HeaderSize)
448   Возвращает false
453 Объявляет — FMemoryReaderView Reader(Bytes);
455 Объявляет — uint32 Identifier;
456 Операция — Reader << Identifier
457 Записывает в Identifier значение ByteSwap(Identifier)
458 Если (Identifier != OpenTrackIOHeaderId)
460   Вызывает UE_LOGF(LogLiveLinkOpenTrackIO, Error, "Invalid OpenTrackIO header. It was %08X instead of %08X", Identifier, OpenTrackIOHeaderId )
464   Возвращает false
467 Возвращает true
```

<a id="sym-886306"></a>

## UE::OpenTrackIO::Private::ConvertPayloadToData

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOParser.cpp, строка 470 · function

```
TOptional<FLiveLinkOpenTrackIOData> UE::OpenTrackIO::Private::ConvertPayloadToData(const FLiveLinkOpenTrackIODatagramHeader & Header,TArrayView<const uint8> Payload)
```

AST · строки 470–490

```
473 Объявляет — TOptional<FLiveLinkOpenTrackIOData> Data;
474 Если (Header.Encoding == JSON_Encoding)
476   Объявляет — FString JsonBlob;
477   Вызывает FFileHelper::BufferToString(JsonBlob, Payload.GetData(), Payload.Num())
478   Записывает в Data значение ParseJsonBlob(JsonBlob)
480 Иначе
480   Если (Header.Encoding == CBOR_Encoding)
482     Записывает в Data значение ParseCborBlob(Payload)
484   Иначе
486     Вызывает UE_LOGF(LogLiveLinkOpenTrackIO, Error, "Unsupported encoding.")
489 Возвращает Data
```

<a id="sym-886307"></a>

## UE::OpenTrackIO::Private::TryEmitOpenTrackData

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOParser.cpp, строка 497 · function

```
TOptional<FLiveLinkOpenTrackIOData> UE::OpenTrackIO::Private::TryEmitOpenTrackData(FLiveLinkOpenTrackIODatagramHeader Header,TArrayView<const uint8> Payload)
```

AST · строки 497–521

```
499 Объявляет — TOptional<FLiveLinkOpenTrackIOData> Data = ConvertPayloadToData(Header, Payload);
500 Если (Data && Data->Protocol.IsSupported())
505   Объявляет — const int32 RatioNum = Data->Timing.SampleRate.Num * Data->Timing.Timecode.FrameRate.Denom;
506   Объявляет — const int32 RatioDen = FMath::Max(1, Data->Timing.SampleRate.Denom * Data->Timing.Timecode.FrameRate.Num);
509   Записывает в Data->Timing.Timecode.SubframesPerFrame значение FMath::Max(1, FMath::DivideAndRoundNearest(RatioNum, RatioDen))
512 Иначе
512   Если (Data)
516     Вызывает Data.Reset()
517     Вызывает UE_LOGF(LogLiveLinkOpenTrackIO, Warning, "Unsupported OpenTrackIO protocol.")
520 Возвращает Data
```

<a id="sym-886308"></a>

## UE::OpenTrackIO::Private::GetHeaderAndPayloadFromBytes

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOParser.cpp, строка 523 · function

```
bool UE::OpenTrackIO::Private::GetHeaderAndPayloadFromBytes(TArrayView<const uint8> Bytes,FOpenTrackIOHeaderWithPayload & OutPayloadContainer)
```

AST · строки 523–573

```
525 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(OpenTrackIO::GetHeaderAndPayloadFromBytes)
527 Объявляет — const uint32 HeaderSize = sizeof(FLiveLinkOpenTrackIODatagramHeader);
528 Если (!IsHeaderValid(Bytes))
530   Вызывает UE_LOGF(LogLiveLinkOpenTrackIO, Error, "Invalid OpenTrackIO Header Received.")
531   Возвращает false
534 Объявляет — FLiveLinkOpenTrackIODatagramHeader& Header = OutPayloadContainer.GetMutableHeader();
535 Объявляет — uint16 PrevSequenceNumber = Header.SequenceNumber;
538 Объявляет — FMemoryReaderView Reader(Bytes);
539 Операция — Reader << Header
542 Объявляет — uint16 PayloadSize = Header.GetPayloadSize();
543 Если (PayloadSize > Bytes.Num())
546   Вызывает UE_LOGF(LogLiveLinkOpenTrackIO, Error, "Payload size does not match provided OpenTrackIO packet header.")
547   Возвращает false
550 Объявляет — TArrayView<const uint8> HeaderMinusChecksum = Bytes.Slice(0, HeaderSize-2);
551 Объявляет — TArrayView<const uint8> Payload = Bytes.Slice(HeaderSize, PayloadSize);
554 Объявляет — uint16_t Checksum = CalculateChecksum(HeaderMinusChecksum, Payload);
555 Если (Checksum != Header.Checksum)
557   Вызывает UE_LOGF(LogLiveLinkOpenTrackIO, Warning, "Failed to verify packet checksum.")
558   Возвращает false
563 Объявляет — FLiveLinkOpenTrackIOPayload& PayloadStorage = OutPayloadContainer.GetMutablePayload();
564 Если (PayloadStorage.HasAnyPayloadData() && Header.SequenceNumber != PrevSequenceNumber)
566   Вызывает UE_LOGF(LogLiveLinkOpenTrackIO, Warning, "Invalid sequence number for segmented payload. Expected %d but received %d.", PrevSequenceNumber, Header.SequenceNumber)
567   Возвращает false
570 Вызывает PayloadStorage.AddBytes(Header.SegmentOffset, Payload)
572 Возвращает true
```

<a id="sym-886309"></a>

## UE::OpenTrackIO::Private::ParsePayload

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOParser.cpp, строка 575 · function

```
TOptional<FLiveLinkOpenTrackIOData> UE::OpenTrackIO::Private::ParsePayload(const FOpenTrackIOHeaderWithPayload & HeaderAndPayload)
```

AST · строки 575–588

```
577 Объявляет — const FLiveLinkOpenTrackIODatagramHeader& Header = HeaderAndPayload.GetHeader();
578 Вызывает check(HeaderAndPayload.GetHeader().IsLastSegment())
580 Объявляет — const FLiveLinkOpenTrackIOPayload& Payload = HeaderAndPayload.GetPayload();
581 Если (!Payload.IsComplete())
583   Вызывает UE_LOGF(LogLiveLinkOpenTrackIO, Warning, "Discarding a partial payload because of missing segments.")
584   Возвращает {}
587 Возвращает TryEmitOpenTrackData(Header, Payload.GetBytes())
```

<a id="sym-886310"></a>

## FLiveLinkOpenTrackIOPayload::FLiveLinkOpenTrackIOPayload

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOParser.h, строка 22 · prototype

```
FLiveLinkOpenTrackIOPayload::FLiveLinkOpenTrackIOPayload()
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-886311"></a>

## FLiveLinkOpenTrackIOPayload::AddBytes

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOParser.h, строка 25 · prototype

```
void FLiveLinkOpenTrackIOPayload::AddBytes(uint32 InOffset,TArrayView<const uint8> InBytes)
```

[Разбор связанной реализации](symbols-0887.md#sym-886292)

Комментарий исходника

```
Add a partial payload to this class.
```

<a id="sym-886312"></a>

## FLiveLinkOpenTrackIOPayload::IsComplete

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOParser.h, строка 33 · prototype

```
bool FLiveLinkOpenTrackIOPayload::IsComplete() const
```

[Разбор связанной реализации](symbols-0887.md#sym-886293)

Комментарий исходника

```
Inspect all data received and confirm that it is complete.

To qualify as completed, we must have no gaps in our received data and the payload must not have exceeded
our payload limit set in OpenTrackIO.PayloadLimitSize
```

<a id="sym-886313"></a>

## FLiveLinkOpenTrackIOPayload::HasAnyPayloadData

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOParser.h, строка 39 · function

```
bool FLiveLinkOpenTrackIOPayload::HasAnyPayloadData() const
```

AST · строки 39–42

```
41 Возвращает Sections.Num() > 0
```

<a id="sym-886314"></a>

## FLiveLinkOpenTrackIOPayload::GetBytes

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOParser.h, строка 49 · function

```
TArrayView<const uint8> FLiveLinkOpenTrackIOPayload::GetBytes() const
```

AST · строки 49–52

```
51 Возвращает PayloadBytes
```

<a id="sym-886315"></a>

## FOpenTrackIOHeaderWithPayload::GetHeader

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOParser.h, строка 86 · function

```
const FLiveLinkOpenTrackIODatagramHeader & FOpenTrackIOHeaderWithPayload::GetHeader() const
```

Границы Ctags · строки 86–89

```
88 Возвращает Header
```

<a id="sym-886316"></a>

## FOpenTrackIOHeaderWithPayload::GetPayload

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOParser.h, строка 94 · function

```
const FLiveLinkOpenTrackIOPayload & FOpenTrackIOHeaderWithPayload::GetPayload() const
```

Границы Ctags · строки 94–97

```
96 Возвращает Payload
```

<a id="sym-886317"></a>

## FOpenTrackIOHeaderWithPayload::GetMutableHeader

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOParser.h, строка 102 · function

```
FLiveLinkOpenTrackIODatagramHeader & FOpenTrackIOHeaderWithPayload::GetMutableHeader()
```

Границы Ctags · строки 102–105

```
104 Возвращает Header
```

<a id="sym-886318"></a>

## FOpenTrackIOHeaderWithPayload::GetMutablePayload

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOParser.h, строка 110 · function

```
FLiveLinkOpenTrackIOPayload & FOpenTrackIOHeaderWithPayload::GetMutablePayload()
```

Границы Ctags · строки 110–113

```
112 Возвращает Payload
```

<a id="sym-886319"></a>

## UE::OpenTrackIO::Private::ParseJsonBlob

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOParser.h, строка 130 · prototype

```
TOptional<FLiveLinkOpenTrackIOData> UE::OpenTrackIO::Private::ParseJsonBlob(const FString & JsonBlob)
```

[Разбор связанной реализации](symbols-0887.md#sym-886298)

Комментарий исходника

```
Try to parse a JSON string and return an optional FLiveLinkOpenTrackIOData type.  If parsing fails
an unset optional will be returned.  If parsing succeeds then data will be returned.

It is assumed that the JSON blob conforms to the minimal JSON. If it does not conform to the
minimal JSON then an unset optional will be returned.
```

<a id="sym-886320"></a>

## UE::OpenTrackIO::Private::ParseCborBlob

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOParser.h, строка 135 · prototype

```
TOptional<FLiveLinkOpenTrackIOData> UE::OpenTrackIO::Private::ParseCborBlob(TArrayView<const uint8> ByteArray)
```

[Разбор связанной реализации](symbols-0887.md#sym-886299)

Комментарий исходника

```
Try to parse a CBOR blob. Return an optional FLiveLinkOpenTrackIOData type if CBOR parsing succeeds.
```

<a id="sym-886321"></a>

## UE::OpenTrackIO::Private::GetHeaderAndPayloadFromBytes

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOParser.h, строка 144 · prototype

```
bool UE::OpenTrackIO::Private::GetHeaderAndPayloadFromBytes(TArrayView<const uint8> Bytes,FOpenTrackIOHeaderWithPayload & OutPayloadContainer)
```

[Разбор связанной реализации](symbols-0887.md#sym-886308)

Комментарий исходника

```
From a byte data, split the byte stream into a header and payload part validating the header and running a Fletcher-16 checksum on the
header and payload.

The result, if successful, is placed into OutPayloadContainer.  The function will return false if the checksum, header, or payload data
is invalid.
```

<a id="sym-886322"></a>

## UE::OpenTrackIO::Private::ParsePayload

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOParser.h, строка 150 · prototype

```
TOptional<FLiveLinkOpenTrackIOData> UE::OpenTrackIO::Private::ParsePayload(const FOpenTrackIOHeaderWithPayload & HeaderAndPayload)
```

[Разбор связанной реализации](symbols-0887.md#sym-886309)

Комментарий исходника

```
Try to parse the payload from the given header and payload data. This will produce a FLiveLinkOpenTrackIOData struct that contains the full
values read from the payload data. If the parsers fail to read the payload then an unset optional will be returned.
```

<a id="sym-886323"></a>

## ULiveLinkOpenTrackIORole::GetStaticDataStruct

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIORole.cpp, строка 10 · function

```
UScriptStruct * ULiveLinkOpenTrackIORole::GetStaticDataStruct() const
```

Возвращает результат FLiveLinkOpenTrackIOStaticData::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 10–13

```
12 Возвращает FLiveLinkOpenTrackIOStaticData::StaticStruct()
```

<a id="sym-886324"></a>

## ULiveLinkOpenTrackIORole::GetFrameDataStruct

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIORole.cpp, строка 15 · function

```
UScriptStruct * ULiveLinkOpenTrackIORole::GetFrameDataStruct() const
```

Возвращает результат FLiveLinkOpenTrackIOFrameData::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 15–18

```
17 Возвращает FLiveLinkOpenTrackIOFrameData::StaticStruct()
```

<a id="sym-886325"></a>

## ULiveLinkOpenTrackIORole::GetBlueprintDataStruct

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIORole.cpp, строка 20 · function

```
UScriptStruct * ULiveLinkOpenTrackIORole::GetBlueprintDataStruct() const
```

Возвращает результат FLiveLinkOpenTrackIOBlueprintData::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–23

```
22 Возвращает FLiveLinkOpenTrackIOBlueprintData::StaticStruct()
```

<a id="sym-886326"></a>

## ULiveLinkOpenTrackIORole::InitializeBlueprintData

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIORole.cpp, строка 25 · function

```
bool ULiveLinkOpenTrackIORole::InitializeBlueprintData(const FLiveLinkSubjectFrameData & InSourceData,FLiveLinkBlueprintDataStruct & OutBlueprintData) const
```

AST · строки 25–40

```
27 Объявляет — bool bSuccess = false;
29 Объявляет — FLiveLinkOpenTrackIOBlueprintData* BlueprintData = OutBlueprintData.Cast<FLiveLinkOpenTrackIOBlueprintData>();
30 Объявляет — const FLiveLinkOpenTrackIOStaticData* StaticData = InSourceData.StaticData.Cast<FLiveLinkOpenTrackIOStaticData>();
31 Объявляет — const FLiveLinkOpenTrackIOFrameData* FrameData = InSourceData.FrameData.Cast<FLiveLinkOpenTrackIOFrameData>();
32 Если (BlueprintData && StaticData && FrameData)
34   Вызывает GetStaticDataStruct()->CopyScriptStruct(&BlueprintData->StaticData, StaticData)
35   Вызывает GetFrameDataStruct()->CopyScriptStruct(&BlueprintData->FrameData, FrameData)
36   Записывает в bSuccess значение true
39 Возвращает bSuccess
```

<a id="sym-886327"></a>

## ULiveLinkOpenTrackIORole::GetDisplayName

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIORole.cpp, строка 42 · function

```
FText ULiveLinkOpenTrackIORole::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "OpenTrackIORole", "OpenTrackIO". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–45

```
44 Возвращает LOCTEXT("OpenTrackIORole", "OpenTrackIO")
```

<a id="sym-886328"></a>

## ULiveLinkOpenTrackIORole::GetStaticDataStruct

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIORole.h, строка 19 · prototype

```
UScriptStruct * ULiveLinkOpenTrackIORole::GetStaticDataStruct() const
```

[Разбор связанной реализации](symbols-0887.md#sym-886323)

Комментарий исходника

```
~ Begin ULiveLinkRole interface
```

<a id="sym-886329"></a>

## ULiveLinkOpenTrackIORole::GetFrameDataStruct

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIORole.h, строка 20 · prototype

```
UScriptStruct * ULiveLinkOpenTrackIORole::GetFrameDataStruct() const
```

[Разбор связанной реализации](symbols-0887.md#sym-886324)

<a id="sym-886330"></a>

## ULiveLinkOpenTrackIORole::GetBlueprintDataStruct

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIORole.h, строка 21 · prototype

```
UScriptStruct * ULiveLinkOpenTrackIORole::GetBlueprintDataStruct() const
```

[Разбор связанной реализации](symbols-0887.md#sym-886325)

<a id="sym-886331"></a>

## ULiveLinkOpenTrackIORole::InitializeBlueprintData

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIORole.h, строка 23 · prototype

```
bool ULiveLinkOpenTrackIORole::InitializeBlueprintData(const FLiveLinkSubjectFrameData & InSourceData,FLiveLinkBlueprintDataStruct & OutBlueprintData) const
```

[Разбор связанной реализации](symbols-0887.md#sym-886326)

<a id="sym-886332"></a>

## ULiveLinkOpenTrackIORole::GetDisplayName

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIORole.h, строка 25 · prototype

```
FText ULiveLinkOpenTrackIORole::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0887.md#sym-886327)

<a id="sym-886333"></a>

## UE::LiveLinkOpenTrackIO::Private::ParseEndpoint

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOSource.cpp, строка 40 · function

```
TOptional<FIPv4Endpoint> UE::LiveLinkOpenTrackIO::Private::ParseEndpoint(const FString & InEndpointString)
```

AST · строки 40–60

```
42 Объявляет — FIPv4Endpoint Endpoint;
43 Объявляет — bool bParsedAddr = FIPv4Endpoint::Parse(InEndpointString, Endpoint);
44 Если (!bParsedAddr)
46   Записывает в bParsedAddr значение FIPv4Endpoint::FromHostAndPort(InEndpointString, Endpoint)
48 Если (bParsedAddr)
51   Если (Endpoint.Address.A == 169 && Endpoint.Address.B == 254)
53     Вызывает UE_LOGF(LogLiveLinkOpenTrackIO, Warning, "Detected IPv4 address in the form of 169.254.x.x. This is a link assigned address and may prevent you from reaching external endpoints. ")
56   Возвращает Endpoint
59 Возвращает {}
```

<a id="sym-886334"></a>

## UE::LiveLinkOpenTrackIO::Private::DoJoinMulticastGroup

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOSource.cpp, строка 62 · function

```
void UE::LiveLinkOpenTrackIO::Private::DoJoinMulticastGroup(const TSharedRef<FInternetAddr> & MulticastAddr,const TSharedPtr<FInternetAddr> & IpAddr,FSocket * MulticastSocket)
```

AST · строки 62–77

```
64 Если (!IpAddr.IsValid())
66   Завершает вызов без значения
68 Объявляет — const bool bJoinedGroup = MulticastSocket->JoinMulticastGroup(*MulticastAddr, *IpAddr);
69 Если (bJoinedGroup)
71   Вызывает UE_LOGF(LogLiveLinkOpenTrackIO, Display, "Added local interface '%ls' to multicast group '%ls'", *IpAddr->ToString(false), *MulticastAddr->ToString(true))
73 Иначе
75   Вызывает UE_LOGF(LogLiveLinkOpenTrackIO, Warning, "Failed to join multicast group '%ls' on detected local interface '%ls'", *MulticastAddr->ToString(true), *IpAddr->ToString(false))
```

<a id="sym-886335"></a>

## UE::LiveLinkOpenTrackIO::Private::JoinedToGroup

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOSource.cpp, строка 79 · function

```
void UE::LiveLinkOpenTrackIO::Private::JoinedToGroup(const FIPv4Endpoint & UnicastEndpoint,const FIPv4Endpoint & MulticastEndpoint,FSocket * MulticastSocket)
```

AST · строки 79–105

```
81 Ветка препроцессора — #if PLATFORM_SUPPORTS_UDP_MULTICAST_GROUP
82   Объявляет — TSharedRef<FInternetAddr> MulticastAddr = MulticastEndpoint.ToInternetAddr();
83   Если (UnicastEndpoint.Address == FIPv4Address::Any)
85     Объявляет — TArray<TSharedPtr<FInternetAddr>> LocapIps;
86     Вызывает ISocketSubsystem::Get(PLATFORM_SOCKETSUBSYSTEM)->GetLocalAdapterAddresses(LocapIps)
87     Перебор — for (const TSharedPtr<FInternetAddr>& LocalIp : LocapIps)
89       Вызывает DoJoinMulticastGroup(MulticastAddr, LocalIp, MulticastSocket)
93     Если (LocapIps.Num() == 0)
95       Объявляет — bool bCanBindAll = false;
96       Вызывает DoJoinMulticastGroup(MulticastAddr, ISocketSubsystem::Get(PLATFORM_SOCKETSUBSYSTEM)->GetLocalHostAddr(*GLog, bCanBindAll), MulticastSocket)
99   Иначе
101     Объявляет — TSharedRef<FInternetAddr> UnicastAddr = UnicastEndpoint.ToInternetAddr();
102     Вызывает DoJoinMulticastGroup(MulticastAddr, UnicastAddr, MulticastSocket)
```

<a id="sym-886336"></a>

## FLiveLinkOpenTrackIOSource::FLiveLinkOpenTrackIOSource

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOSource.cpp, строка 109 · function

```
FLiveLinkOpenTrackIOSource::FLiveLinkOpenTrackIOSource(FLiveLinkOpenTrackIOConnectionSettings InConnectionSettings)
```

AST · строки 109–117

```
110 Инициализирует — : ConnectionSettings(MoveTemp(InConnectionSettings))
112 Записывает в SourceType значение LOCTEXT("SourceType_OpenTrackIO", "OpenTrack I/O")
113 Записывает в SourceStatus значение LOCTEXT("Initialization", "Initializing receivers...")
116 Вызывает FCoreDelegates::OnEnginePreExit.AddRaw(this, &FLiveLinkOpenTrackIOSource::OnEnginePreExit)
```

<a id="sym-886337"></a>

## FLiveLinkOpenTrackIOSource::OnEnginePreExit

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOSource.cpp, строка 119 · function

```
void FLiveLinkOpenTrackIOSource::OnEnginePreExit()
```

AST · строки 119–130

```
128 Вызывает RequestSourceShutdown()
129 Вызывает Update()
```

<a id="sym-886338"></a>

## FLiveLinkOpenTrackIOSource::~FLiveLinkOpenTrackIOSource

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOSource.cpp, строка 132 · function

```
FLiveLinkOpenTrackIOSource::~FLiveLinkOpenTrackIOSource()
```

AST · строки 132–138

```
134 Вызывает CloseSockets()
137 Вызывает FCoreDelegates::OnEnginePreExit.RemoveAll(this)
```

<a id="sym-886339"></a>

## FLiveLinkOpenTrackIOSource::ReceiveClient

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOSource.cpp, строка 140 · function

```
void FLiveLinkOpenTrackIOSource::ReceiveClient(ILiveLinkClient * InClient,FGuid InSourceGuid)
```

AST · строки 140–144

```
142 Записывает в Client значение InClient
143 Записывает в SourceGuid значение InSourceGuid
```

<a id="sym-886340"></a>

## FLiveLinkOpenTrackIOSource::IsSourceStillValid

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOSource.cpp, строка 146 · function

```
bool FLiveLinkOpenTrackIOSource::IsSourceStillValid() const
```

Результат определяет оператор == для левого операнда ConnectionState и правого операнда ELiveLinkOpenTrackIOState::Receiving.

AST · строки 146–149

```
148 Возвращает ConnectionState == ELiveLinkOpenTrackIOState::Receiving
```

<a id="sym-886341"></a>

## FLiveLinkOpenTrackIOSource::RequestSourceShutdown

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOSource.cpp, строка 151 · function

```
bool FLiveLinkOpenTrackIOSource::RequestSourceShutdown()
```

AST · строки 151–173

```
153 Если (ConnectionState == ELiveLinkOpenTrackIOState::ShutDown)
155   Возвращает true
167 Вызывает StopUdpReceivers()
170 Записывает в bShutdownRequested значение true
172 Возвращает false
```

<a id="sym-886342"></a>

## FLiveLinkOpenTrackIOSource::Update

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOSource.cpp, строка 175 · function

```
void FLiveLinkOpenTrackIOSource::Update()
```

AST · строки 175–254

```
178 Если (bShutdownRequested && (ConnectionState != ELiveLinkOpenTrackIOState::ShutDown))
180   Вызывает CloseSockets()
181   Вызывает SetConnectionState(ELiveLinkOpenTrackIOState::ShutDown)
186 Иначе
186   Если (bResetRequested)
189     Вызывает SetConnectionState(ELiveLinkOpenTrackIOState::ResetRequested)
191     Записывает в bResetRequested значение false
194 Выбор ветви — switch (ConnectionState)
196   Ветка ELiveLinkOpenTrackIOState::NotStarted
197     Записывает в SourceStatus значение LOCTEXT("NotStarted", "Not started")
200     Выходит из ближайшего цикла или switch — break;
202   Ветка ELiveLinkOpenTrackIOState::ResetRequested
204     Записывает в SourceStatus значение LOCTEXT("Resetting", "Resetting source.")
207     Вызывает CloseSockets()
209     Записывает в LastDataReadTime значение 0
212     Если (ParseEndpointFromSourceSettings())
214       Вызывает SetConnectionState(ELiveLinkOpenTrackIOState::EndpointsReady)
217     Выходит из ближайшего цикла или switch — break;
219   Ветка ELiveLinkOpenTrackIOState::EndpointsReady
220     Записывает в SourceStatus значение LOCTEXT("EndpointsReady", "Starting socket setup.")
222     Если (OpenSockets())
224       Вызывает SetConnectionState(ELiveLinkOpenTrackIOState::Receiving)
226     Иначе
228       Вызывает SetConnectionState(ELiveLinkOpenTrackIOState::ResetRequested)
231     Выходит из ближайшего цикла или switch — break;
233   Ветка ELiveLinkOpenTrackIOState::Receiving
234     Если (FPlatformTime::Seconds() - LastDataReadTime < 1.0)
236       Записывает в SourceStatus значение LOCTEXT("Receiving", "Receiving.")
238     Иначе
240       Записывает в SourceStatus значение LOCTEXT("WaitingForData", "Waiting for data.")
242     Выходит из ближайшего цикла или switch — break;
244   Ветка ELiveLinkOpenTrackIOState::ShutDown
245     Записывает в SourceStatus значение LOCTEXT("ShutDown", "Shut Down")
248     Выходит из ближайшего цикла или switch — break;
250   Ветка default
251     Вызывает checkNoEntry()
252     Выходит из ближайшего цикла или switch — break;
253 Операция — ;
```

<a id="sym-886343"></a>

## FLiveLinkOpenTrackIOSource::ParseEndpointFromSourceSettings

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOSource.cpp, строка 256 · function

```
bool FLiveLinkOpenTrackIOSource::ParseEndpointFromSourceSettings()
```

AST · строки 256–306

```
258 Вызывает check(IsValid(SavedSourceSettings))
260 Объявляет — using namespace UE::LiveLinkOpenTrackIO::Private;
265 Записывает в UnicastEndpoint.Port значение ConnectionSettings.UnicastPort
267 Объявляет — TOptional<FIPv4Endpoint> UniEndpoint = ParseEndpoint(SavedSourceSettings->UnicastEndpoint);
269 Если (UniEndpoint.IsSet())
271   Записывает в UnicastEndpoint значение *UniEndpoint
276 Объявляет — TOptional<FIPv4Endpoint> MultiEndpoint = ParseEndpoint(SavedSourceSettings->MulticastEndpoint);
278 Если (MultiEndpoint.IsSet())
280   Записывает в MulticastEndpoint значение *MultiEndpoint
283 Выбор ветви — switch (SavedSourceSettings->Protocol)
285   Ветка ELiveLinkOpenTrackIONetworkProtocol::Unicast
287     Если (!UniEndpoint.IsSet())
289       Возвращает false
291     Выходит из ближайшего цикла или switch — break;
293   Ветка ELiveLinkOpenTrackIONetworkProtocol::Multicast
295     Если (!UniEndpoint.IsSet() || !MultiEndpoint.IsSet() || !MultiEndpoint->Address.IsMulticastAddress())
297       Возвращает false
299     Выходит из ближайшего цикла или switch — break;
301   Ветка default
302     Возвращает false
305 Возвращает true
```

<a id="sym-886344"></a>

## FLiveLinkOpenTrackIOSource::InitializeSettings

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOSource.cpp, строка 308 · function

```
void FLiveLinkOpenTrackIOSource::InitializeSettings(ULiveLinkSourceSettings * Settings)
```

AST · строки 308–347

```
310 Объявляет — using namespace UE::LiveLinkOpenTrackIO::Private;
312 Вызывает ILiveLinkSource::InitializeSettings(Settings)
314 Если (ULiveLinkOpenTrackIOSourceSettings* OpenTrackIOSettings = Cast<ULiveLinkOpenTrackIOSourceSettings>(Settings))
317   Записывает в OpenTrackIOSettings->Protocol значение ConnectionSettings.Protocol
321   Объявляет — FIPv4Endpoint Endpoint;
323   Вызывает FIPv4Address::Parse(ConnectionSettings.MulticastGroup, Endpoint.Address)
324   Записывает в Endpoint.Port значение ConnectionSettings.MulticastPort
326   Записывает в OpenTrackIOSettings->MulticastEndpoint значение Endpoint.ToString()
331   Объявляет — FIPv4Endpoint Endpoint;
333   Вызывает FIPv4Address::Parse(ConnectionSettings.LocalInterface, Endpoint.Address)
334   Записывает в Endpoint.Port значение ConnectionSettings.UnicastPort
336   Записывает в OpenTrackIOSettings->UnicastEndpoint значение Endpoint.ToString()
339   Записывает в SavedSourceSettings значение OpenTrackIOSettings
341   Записывает в bResetRequested значение true
343 Иначе
345   Вызывает UE_LOGF(LogLiveLinkOpenTrackIO, Error, "Invalid source settings.")
```

<a id="sym-886345"></a>

## FLiveLinkOpenTrackIOSource::HandleInboundData

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOSource.cpp, строка 349 · function

```
void FLiveLinkOpenTrackIOSource::HandleInboundData(const TSharedPtr<FArrayReader,ESPMode::ThreadSafe> & InData,const FIPv4Endpoint & InSender)
```

AST · строки 349–396

```
351 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(OpenTrackIO::HandleInboundData)
353 Объявляет — FInboundMessage Message{ InData, InSender };
355 Если (!Message.Data.IsValid())
357   Завершает вызов без значения
360 Объявляет — TArrayView<const uint8> MessageData(Message.Data->GetData(), Message.Data->Num());
362 Объявляет — FOpenTrackIOHeaderWithPayload& PayloadContainer = WorkingPayloads.FindOrAdd(Message.Sender);
363 Если (UE::OpenTrackIO::Private::GetHeaderAndPayloadFromBytes(MessageData, PayloadContainer))
366   Если (LastSender_RunnableThread != Message.Sender)
368     Записывает в LastSender_RunnableThread значение Message.Sender
369     Вызывает AsyncTask(ENamedThreads::GameThread, [this, Sender = Message.Sender]() { SourceMachineName = Sender.Address.ToText(); })
374   Записывает в LastDataReadTime значение FPlatformTime::Seconds()
376   Если (PayloadContainer.GetHeader().IsLastSegment())
380     Объявляет — const FLiveLinkOpenTrackIODatagramHeader& Header = PayloadContainer.GetHeader();
381     Объявляет — TOptional<FLiveLinkOpenTrackIOData> Data = UE::OpenTrackIO::Private::ParsePayload(PayloadContainer);
382     Если (Data)
385       Вызывает PushDataToLiveLink_AnyThread(Header, MoveTemp(*Data))
389     Вызывает WorkingPayloads.Remove(Message.Sender)
392 Иначе
394   Вызывает UE_LOGF(LogLiveLinkOpenTrackIO, Display, "Failed to handle inbound data.")
```

<a id="sym-886346"></a>

## FLiveLinkOpenTrackIOSource::HandleInboundData::__anon4b98b5f40102

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOSource.cpp, строка 369 · function

```
FLiveLinkOpenTrackIOSource::HandleInboundData::__anon4b98b5f40102()
```

Лямбда AST · строки 369–371

```
369 Захват лямбды — [this, Sender = Message.Sender]
370 Записывает в SourceMachineName значение Sender.Address.ToText()
```

<a id="sym-886347"></a>

## FLiveLinkOpenTrackIOSource::RemoveAllTransformSubjects

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOSource.cpp, строка 398 · function

```
void FLiveLinkOpenTrackIOSource::RemoveAllTransformSubjects(FLiveLinkOpenTrackIOCache * Cache)
```

AST · строки 398–406

```
401 Перебор — for (FName TransformSubjectName : Cache->TransformSubjectNames)
403   Вызывает Client->RemoveSubject_AnyThread({ SourceGuid, TransformSubjectName })
405 Вызывает Cache->TransformSubjectNames.Reset()
```

<a id="sym-886348"></a>

## FLiveLinkOpenTrackIOSource::ConditionallyPushLiveLinkTransformData

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOSource.cpp, строка 408 · function

```
void FLiveLinkOpenTrackIOSource::ConditionallyPushLiveLinkTransformData(FLiveLinkOpenTrackIOCache * Cache,const FLiveLinkOpenTrackIOData & InData)
```

AST · строки 408–438

```
410 Объявляет — const bool bEnableTransformSubjects = IsValid(SavedSourceSettings) ? SavedSourceSettings->ShouldExtractTransformSubjects() : false;
411 Если (!bEnableTransformSubjects)
413   Вызывает RemoveAllTransformSubjects(Cache)
414   Завершает вызов без значения
417 Перебор — for (const FLiveLinkOpenTrackIOTransform& Transform : InData.Transforms)
419   Объявляет — FName TransformName = Cache->GetTransformName(Transform);
420   Если (!Cache->TransformSubjectNames.Contains(TransformName))
422     Объявляет — FLiveLinkStaticDataStruct StaticData(FLiveLinkTransformStaticData::StaticStruct());
423     Объявляет — FLiveLinkTransformStaticData& NewStaticData = *StaticData.Cast<FLiveLinkTransformStaticData>();
424     Записывает в NewStaticData.bIsLocationSupported значение true
425     Записывает в NewStaticData.bIsRotationSupported значение true
426     Записывает в NewStaticData.bIsScaleSupported значение true
428     Вызывает Client->PushSubjectStaticData_AnyThread({ SourceGuid, TransformName }, ULiveLinkTransformRole::StaticClass(), MoveTemp(StaticData))
431   Вызывает Cache->TransformSubjectNames.Add(TransformName)
432   Объявляет — FLiveLinkFrameDataStruct FrameData(FLiveLinkTransformFrameData::StaticStruct());
433   Объявляет — FLiveLinkTransformFrameData& NewFrameData = *FrameData.Cast<FLiveLinkTransformFrameData>();
435   Записывает в NewFrameData.Transform значение LiveLinkOpenTrackIOConversions::ToUnrealTransform(Transform)
436   Вызывает Client->PushSubjectFrameData_AnyThread({ SourceGuid, TransformName }, MoveTemp(FrameData))
```

<a id="sym-886349"></a>

## FLiveLinkOpenTrackIOSource::PushDataToLiveLink_AnyThread

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOSource.cpp, строка 440 · function

```
void FLiveLinkOpenTrackIOSource::PushDataToLiveLink_AnyThread(const FLiveLinkOpenTrackIODatagramHeader & Header,FLiveLinkOpenTrackIOData InData)
```

AST · строки 440–522

```
442 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(OpenTrackIO::PushDataToLiveLink_AnyThread)
444 Объявляет — FLiveLinkOpenTrackIOCache* Cache;
448 Объявляет — const FString OpenTrackIOStreamKey = FString::Printf(TEXT("%s:%lld"), *InData.SourceId, InData.SourceNumber);
450 Если (OpenTrackIOCacheMap.Contains(OpenTrackIOStreamKey))
452   Записывает в Cache значение OpenTrackIOCacheMap.FindChecked(OpenTrackIOStreamKey).Get()
454 Иначе
456   Записывает в Cache значение OpenTrackIOCacheMap.Add(OpenTrackIOStreamKey, MakePimpl<FLiveLinkOpenTrackIOCache>()).Get()
460 Если (!Cache->IsPacketInSequence(Header.SequenceNumber, InData.Timing.SampleRate.GetFrameRate()))
462   Вызывает UE_LOGF(LogLiveLinkOpenTrackIO, Warning, "Received packet for %ls is out of sequence. Discarding %d.", *InData.SourceId, Header.SequenceNumber)
463   Завершает вызов без значения
467 Записывает в Cache->StaticCamera значение InData.Static.Camera
470 Если (InData.Static.Lens.IsValid())
472   Записывает в Cache->StaticLens значение InData.Static.Lens
476 Объявляет — bool bSubjectNameChanged = false;
478 Объявляет — const FName SubjectName = Cache->GetSubjectNameFromData(ConnectionSettings.SubjectName, InData);
480 Если (Cache->SubjectName != SubjectName)
483   Записывает в bSubjectNameChanged значение true
486   Если (!Cache->SubjectName.IsNone())
488     Вызывает Client->RemoveSubject_AnyThread({ SourceGuid, Cache->SubjectName })
490   Вызывает RemoveAllTransformSubjects(Cache)
492   Записывает в Cache->SubjectName значение SubjectName
496 Объявляет — const bool bShouldApplyTransform = IsValid(SavedSourceSettings) && SavedSourceSettings->ShouldApplyXformToCamera();
500 Объявляет — FLiveLinkStaticDataStruct StaticData = Cache->MakeStaticData(InData, bShouldApplyTransform);
501 Объявляет — const bool bStaticDataChanged = Cache->StaticData != StaticData;
503 Если (bSubjectNameChanged || bStaticDataChanged)
505   Вызывает Cache->StaticData.InitializeWith(StaticData)
506   Вызывает Client->PushSubjectStaticData_AnyThread({ SourceGuid, Cache->SubjectName }, ULiveLinkOpenTrackIORole::StaticClass(), MoveTemp(StaticData))
510 Вызывает ConditionallyPushLiveLinkTransformData(Cache, InData)
513 Объявляет — FLiveLinkFrameDataStruct FrameData = Cache->MakeFrameData(InData, bShouldApplyTransform);
514 Объявляет — FLiveLinkOpenTrackIOFrameData& OpenTrackIOData = *FrameData.Cast<FLiveLinkOpenTrackIOFrameData>();
517 Записывает в OpenTrackIOData.OpenTrackData значение MoveTemp(InData)
519 Вызывает Client->PushSubjectFrameData_AnyThread({ SourceGuid, Cache->SubjectName }, MoveTemp(FrameData))
521 Вызывает Cache->UpdateLastKnownSequenceNumber(Header.SequenceNumber)
```

<a id="sym-886350"></a>

## FLiveLinkOpenTrackIOSource::StopUdpReceivers

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOSource.cpp, строка 524 · function

```
void FLiveLinkOpenTrackIOSource::StopUdpReceivers()
```

AST · строки 524–535

```
526 Если (MulticastReceiver)
528   Вызывает MulticastReceiver->Stop()
531 Если (UnicastReceiver)
533   Вызывает UnicastReceiver->Stop()
```

<a id="sym-886351"></a>

## FLiveLinkOpenTrackIOSource::CloseSockets

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOSource.cpp, строка 537 · function

```
void FLiveLinkOpenTrackIOSource::CloseSockets()
```

AST · строки 537–574

```
539 Вызывает StopUdpReceivers()
543 Если (MulticastSocket)
545   Вызывает MulticastSocket->Close()
548 Если (UnicastSocket)
550   Вызывает UnicastSocket->Close()
554 Вызывает MulticastReceiver.Reset()
555 Вызывает UnicastReceiver.Reset()
558 Объявляет — ISocketSubsystem* SocketSubsystem = ISocketSubsystem::Get(PLATFORM_SOCKETSUBSYSTEM);
559 Вызывает check(SocketSubsystem)
561 Если (MulticastSocket)
563   Вызывает SocketSubsystem->DestroySocket(MulticastSocket)
564   Записывает в MulticastSocket значение nullptr
566 Если (UnicastSocket)
568   Вызывает SocketSubsystem->DestroySocket(UnicastSocket)
569   Записывает в UnicastSocket значение nullptr
573 Вызывает OpenTrackIOCacheMap.Reset()
```

<a id="sym-886352"></a>

## FLiveLinkOpenTrackIOSource::OpenMulticastSocket

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOSource.cpp, строка 576 · function

```
bool FLiveLinkOpenTrackIOSource::OpenMulticastSocket()
```

AST с фрагментами · строки 576–623

```
579 Объявляет — const uint32 ReceiveBufferSize = 2 * 1024 * 1024;
582 Записывает в MulticastSocket значение FUdpSocketBuilder(TEXT("UdpOpenTrackIO_MulticastSocket")) .AsNonBlocking() .AsReusable()
585 Ветка препроцессора — #if PLATFORM_WINDOWS
595   Фрагмент с неоднозначным синтаксисом — .BoundToAddress(UnicastEndpoint.Address) #endif .BoundToPort(MulticastEndpoint.Port) #if
598   Вызывает PLATFORM_SUPPORTS_UDP_MULTICAST_GROUP .WithMulticastLoopback() .WithMulticastInterface(UnicastEndpoint.Address) #endif .WithReceiveBufferSize(ReceiveBufferSize)
604   Если (!MulticastSocket)
606     Вызывает UE_LOGF(LogLiveLinkOpenTrackIO, Warning, "StartTransport failed to create multicast socket on %ls, joined to %ls", *UnicastEndpoint.ToString(), *MulticastEndpoint.ToString())
607     Возвращает false
610   Вызывает UE::LiveLinkOpenTrackIO::Private::JoinedToGroup(UnicastEndpoint, MulticastEndpoint, MulticastSocket)
614   Объявляет — const FTimespan ThreadWaitTime = FTimespan::FromMilliseconds(100);
616   Записывает в MulticastReceiver значение MakeUnique<FUdpSocketReceiver>(MulticastSocket, ThreadWaitTime, TEXT("LiveLinkOpenTransportIO_MulticastReceiver"))
617   Вызывает MulticastReceiver->OnDataReceived().BindRaw(this, &FLiveLinkOpenTrackIOSource::HandleInboundData)
618   Вызывает MulticastReceiver->SetMaxReadBufferSize(2048)
619   Вызывает MulticastReceiver->SetThreadStackSize(512 * 1024)
620   Вызывает MulticastReceiver->Start()
622   Возвращает true
```

<a id="sym-886353"></a>

## FLiveLinkOpenTrackIOSource::OpenUnicastSocket

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOSource.cpp, строка 625 · function

```
bool FLiveLinkOpenTrackIOSource::OpenUnicastSocket()
```

AST · строки 625–657

```
628 Объявляет — const uint32 ReceiveBufferSize = 2 * 1024 * 1024;
630 Записывает в UnicastSocket значение FUdpSocketBuilder(TEXT("UdpOpenTrackIO_UnicastSocket")) .AsNonBlocking() .BoundToEndpoint(UnicastEndpoint) .WithMulticastLoopback() .WithReceiveBufferSize(ReceiveBufferSize)
636 Если (!UnicastSocket)
638   Вызывает UE_LOGF(LogLiveLinkOpenTrackIO, Error, "Failed to create OpenTrackIO socket on %ls", *UnicastEndpoint.ToString())
639   Возвращает false
642 Объявляет — const int32 PortNo = UnicastSocket->GetPortNo();
643 Объявляет — FString IpPortStr = FString::Format(TEXT("{0}:{1}"), { UnicastEndpoint.Address.ToString(), PortNo });
644 Вызывает UE_LOGF(LogLiveLinkOpenTrackIO, Display, "OpenTrackIO unicast socket socket bound to '%ls'.", *IpPortStr)
648 Объявляет — const FTimespan ThreadWaitTime = FTimespan::FromMilliseconds(100);
650 Записывает в UnicastReceiver значение MakeUnique<FUdpSocketReceiver>(UnicastSocket, ThreadWaitTime, TEXT("LiveLinkOpenTransportIO_UnicastReceiver"))
651 Вызывает UnicastReceiver->OnDataReceived().BindRaw(this, &FLiveLinkOpenTrackIOSource::HandleInboundData)
652 Вызывает UnicastReceiver->SetMaxReadBufferSize(2048)
653 Вызывает UnicastReceiver->SetThreadStackSize(512 * 1024)
654 Вызывает UnicastReceiver->Start()
656 Возвращает true
```

<a id="sym-886354"></a>

## FLiveLinkOpenTrackIOSource::OpenSockets

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOSource.cpp, строка 659 · function

```
bool FLiveLinkOpenTrackIOSource::OpenSockets()
```

AST · строки 659–688

```
661 Выбор ветви — switch (SavedSourceSettings->Protocol)
663   Ветка ELiveLinkOpenTrackIONetworkProtocol::Unicast
665     Если (!OpenUnicastSocket())
667       Возвращает false
670     Выходит из ближайшего цикла или switch — break;
672   Ветка ELiveLinkOpenTrackIONetworkProtocol::Multicast
674     Если (!OpenMulticastSocket())
676       Возвращает false
679     Выходит из ближайшего цикла или switch — break;
681   Ветка default
683     Возвращает false
687 Возвращает true
```

<a id="sym-886355"></a>

## FLiveLinkOpenTrackIOSource::FLiveLinkOpenTrackIOSource

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOSource.h, строка 56 · prototype

```
FLiveLinkOpenTrackIOSource::FLiveLinkOpenTrackIOSource(FLiveLinkOpenTrackIOConnectionSettings ConnectionSettings)
```

[Разбор связанной реализации](symbols-0887.md#sym-886336)

<a id="sym-886356"></a>

## FLiveLinkOpenTrackIOSource::~FLiveLinkOpenTrackIOSource

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOSource.h, строка 58 · prototype

```
FLiveLinkOpenTrackIOSource::~FLiveLinkOpenTrackIOSource()
```

[Разбор связанной реализации](symbols-0887.md#sym-886338)

<a id="sym-886357"></a>

## FLiveLinkOpenTrackIOSource::ReceiveClient

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOSource.h, строка 61 · prototype

```
void FLiveLinkOpenTrackIOSource::ReceiveClient(ILiveLinkClient * InClient,FGuid InSourceGuid)
```

[Разбор связанной реализации](symbols-0887.md#sym-886339)

Комментарий исходника

```
Begin ILiveLinkSource Interface
```

<a id="sym-886358"></a>

## FLiveLinkOpenTrackIOSource::InitializeSettings

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOSource.h, строка 62 · prototype

```
void FLiveLinkOpenTrackIOSource::InitializeSettings(ULiveLinkSourceSettings * Settings)
```

[Разбор связанной реализации](symbols-0887.md#sym-886344)

<a id="sym-886359"></a>

## FLiveLinkOpenTrackIOSource::IsSourceStillValid

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOSource.h, строка 64 · prototype

```
bool FLiveLinkOpenTrackIOSource::IsSourceStillValid() const
```

[Разбор связанной реализации](symbols-0887.md#sym-886340)

<a id="sym-886360"></a>

## FLiveLinkOpenTrackIOSource::RequestSourceShutdown

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOSource.h, строка 66 · prototype

```
bool FLiveLinkOpenTrackIOSource::RequestSourceShutdown()
```

[Разбор связанной реализации](symbols-0887.md#sym-886341)

<a id="sym-886361"></a>

## FLiveLinkOpenTrackIOSource::Update

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOSource.h, строка 68 · prototype

```
void FLiveLinkOpenTrackIOSource::Update()
```

[Разбор связанной реализации](symbols-0887.md#sym-886342)

<a id="sym-886362"></a>

## FLiveLinkOpenTrackIOSource::GetSourceType

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOSource.h, строка 70 · function

```
FText FLiveLinkOpenTrackIOSource::GetSourceType() const
```

AST · строки 70–70

```
70 Возвращает SourceType
```

<a id="sym-886363"></a>

## FLiveLinkOpenTrackIOSource::GetSourceMachineName

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOSource.h, строка 71 · function

```
FText FLiveLinkOpenTrackIOSource::GetSourceMachineName() const
```

AST · строки 71–71

```
71 Возвращает SourceMachineName
```

<a id="sym-886364"></a>

## FLiveLinkOpenTrackIOSource::GetSourceStatus

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOSource.h, строка 72 · function

```
FText FLiveLinkOpenTrackIOSource::GetSourceStatus() const
```

AST · строки 72–72

```
72 Возвращает SourceStatus
```

<a id="sym-886365"></a>

## FLiveLinkOpenTrackIOSource::GetSettingsClass

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOSource.h, строка 74 · function

```
TSubclassOf<ULiveLinkSourceSettings> FLiveLinkOpenTrackIOSource::GetSettingsClass() const
```

Возвращает результат ULiveLinkOpenTrackIOSourceSettings::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 74–74

```
74 Возвращает ULiveLinkOpenTrackIOSourceSettings::StaticClass()
```

<a id="sym-886366"></a>

## FLiveLinkOpenTrackIOSource::OpenSockets

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOSource.h, строка 80 · prototype

```
bool FLiveLinkOpenTrackIOSource::OpenSockets()
```

[Разбор связанной реализации](symbols-0887.md#sym-886354)

Комментарий исходника

```
Create listening sockets for OpenTrack channels. Returns true if socket handles were successfully opened and receivers started.
```

<a id="sym-886367"></a>

## FLiveLinkOpenTrackIOSource::OpenMulticastSocket

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOSource.h, строка 83 · prototype

```
bool FLiveLinkOpenTrackIOSource::OpenMulticastSocket()
```

[Разбор связанной реализации](symbols-0887.md#sym-886352)

Комментарий исходника

```
Create Multicast socket (called by OpenSockets)
```

<a id="sym-886368"></a>

## FLiveLinkOpenTrackIOSource::OpenUnicastSocket

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOSource.h, строка 86 · prototype

```
bool FLiveLinkOpenTrackIOSource::OpenUnicastSocket()
```

[Разбор связанной реализации](symbols-0887.md#sym-886353)

Комментарий исходника

```
Create Uniicast socket (called by OpenSockets)
```

<a id="sym-886369"></a>

## FLiveLinkOpenTrackIOSource::CloseSockets

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOSource.h, строка 89 · prototype

```
void FLiveLinkOpenTrackIOSource::CloseSockets()
```

[Разбор связанной реализации](symbols-0887.md#sym-886351)

Комментарий исходника

```
Close any open sockets.
```

<a id="sym-886370"></a>

## FLiveLinkOpenTrackIOSource::StopUdpReceivers

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOSource.h, строка 92 · prototype

```
void FLiveLinkOpenTrackIOSource::StopUdpReceivers()
```

[Разбор связанной реализации](symbols-0887.md#sym-886350)

Комментарий исходника

```
Stop the udp receivers, but does not destroy the sockets.
```

<a id="sym-886371"></a>

## FLiveLinkOpenTrackIOSource::ParseEndpointFromSourceSettings

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOSource.h, строка 95 · prototype

```
bool FLiveLinkOpenTrackIOSource::ParseEndpointFromSourceSettings()
```

[Разбор связанной реализации](symbols-0887.md#sym-886343)

Комментарий исходника

```
Read the source settings and assign the endpoint addresses. Returns true if the endpoints are ready
```

<a id="sym-886372"></a>

## FLiveLinkOpenTrackIOSource::HandleInboundData

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOSource.h, строка 98 · prototype

```
void FLiveLinkOpenTrackIOSource::HandleInboundData(const TSharedPtr<FArrayReader,ESPMode::ThreadSafe> & InData,const FIPv4Endpoint & InSender)
```

[Разбор связанной реализации](symbols-0887.md#sym-886345)

Комментарий исходника

```
Delegate for handling inbound segments.
```

<a id="sym-886373"></a>

## FLiveLinkOpenTrackIOSource::PushDataToLiveLink_AnyThread

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOSource.h, строка 101 · prototype

```
void FLiveLinkOpenTrackIOSource::PushDataToLiveLink_AnyThread(const FLiveLinkOpenTrackIODatagramHeader & Header,FLiveLinkOpenTrackIOData InData)
```

[Разбор связанной реализации](symbols-0887.md#sym-886349)

Комментарий исходника

```
Copy the open track data into Live Link equivalent data. This will establish any static data if the InData specifies it.
```

<a id="sym-886374"></a>

## FLiveLinkOpenTrackIOSource::RemoveAllTransformSubjects

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOSource.h, строка 104 · prototype

```
void FLiveLinkOpenTrackIOSource::RemoveAllTransformSubjects(FLiveLinkOpenTrackIOCache * Cache)
```

[Разбор связанной реализации](symbols-0887.md#sym-886347)

Комментарий исходника

```
Remove all transform subjects from the LL source.
```

<a id="sym-886375"></a>

## FLiveLinkOpenTrackIOSource::ConditionallyPushLiveLinkTransformData

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOSource.h, строка 107 · prototype

```
void FLiveLinkOpenTrackIOSource::ConditionallyPushLiveLinkTransformData(FLiveLinkOpenTrackIOCache * Cache,const FLiveLinkOpenTrackIOData & InData)
```

[Разбор связанной реализации](symbols-0887.md#sym-886348)

Комментарий исходника

```
Push transform data to Live Link if the user has asked for it in the SavedSourceSettings. New subjects will get created automatically.
```

<a id="sym-886376"></a>

## FLiveLinkOpenTrackIOSource::SetConnectionState

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOSource.h, строка 110 · function

```
void FLiveLinkOpenTrackIOSource::SetConnectionState(const ELiveLinkOpenTrackIOState InConnectionState)
```

AST · строки 110–114

```
112 Вызывает checkSlow(IsInGameThread())
113 Записывает в ConnectionState значение InConnectionState
```

<a id="sym-886377"></a>

## FLiveLinkOpenTrackIOSource::OnEnginePreExit

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOSource.h, строка 117 · prototype

```
void FLiveLinkOpenTrackIOSource::OnEnginePreExit()
```

[Разбор связанной реализации](symbols-0887.md#sym-886337)

Комментарий исходника

```
Called when FCoreDelegates::OnEnginePreExit fires
```

<a id="sym-886378"></a>

## ULiveLinkOpenTrackIOSourceFactory::GetSourceDisplayName

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOSourceFactory.cpp, строка 13 · function

```
FText ULiveLinkOpenTrackIOSourceFactory::GetSourceDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "SourceDisplayName", "Live Link OpenTrackIO Source". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 13–16

```
15 Возвращает LOCTEXT("SourceDisplayName", "Live Link OpenTrackIO Source")
```

<a id="sym-886379"></a>

## ULiveLinkOpenTrackIOSourceFactory::GetSourceTooltip

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOSourceFactory.cpp, строка 18 · function

```
FText ULiveLinkOpenTrackIOSourceFactory::GetSourceTooltip() const
```

AST · строки 18–21

```
20 Возвращает LOCTEXT("SourceTooltip", "Creates a Live Link OpenTrackIO source (https://www.opentrackio.org/).")
```

<a id="sym-886380"></a>

## ULiveLinkOpenTrackIOSourceFactory::BuildCreationPanel

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOSourceFactory.cpp, строка 23 · function

```
TSharedPtr<SWidget> ULiveLinkOpenTrackIOSourceFactory::BuildCreationPanel(FOnLiveLinkSourceCreated InOnLiveLinkSourceCreated) const
```

AST · строки 23–27

```
25 Возвращает SNew(SLiveLinkOpenTrackIOSourceFactory) .OnConnectionSettingsAccepted(FOnLiveLinkOpenTrackIOConnectionSettingsAccepted::CreateUObject(this, &ULiveLinkOpenTrackIOSourceFactory::CreateSourceFromSettings, InOnLiveLinkSourceCreated))
```

<a id="sym-886381"></a>

## ULiveLinkOpenTrackIOSourceFactory::CreateSource

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOSourceFactory.cpp, строка 29 · function

```
TSharedPtr<ILiveLinkSource> ULiveLinkOpenTrackIOSourceFactory::CreateSource(const FString & ConnectionString) const
```

AST · строки 29–37

```
31 Объявляет — FLiveLinkOpenTrackIOConnectionSettings ConnectionSettings;
32 Если (!ConnectionString.IsEmpty())
34   Вызывает FLiveLinkOpenTrackIOConnectionSettings::StaticStruct()->ImportText(*ConnectionString, &ConnectionSettings, nullptr, PPF_None, GLog, TEXT("ULiveLinkOpenTrackIOSourceFactory"))
36 Возвращает MakeShared<FLiveLinkOpenTrackIOSource>(ConnectionSettings)
```

<a id="sym-886382"></a>

## ULiveLinkOpenTrackIOSourceFactory::CreateSourceFromSettings

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOSourceFactory.cpp, строка 39 · function

```
void ULiveLinkOpenTrackIOSourceFactory::CreateSourceFromSettings(FLiveLinkOpenTrackIOConnectionSettings InConnectionSettings,FOnLiveLinkSourceCreated OnSourceCreated) const
```

AST · строки 39–46

```
41 Объявляет — FString ConnectionString;
42 Вызывает FLiveLinkOpenTrackIOConnectionSettings::StaticStruct()->ExportText(ConnectionString, &InConnectionSettings, nullptr, nullptr, PPF_None, nullptr)
44 Объявляет — TSharedPtr<FLiveLinkOpenTrackIOSource> SharedPtr = MakeShared<FLiveLinkOpenTrackIOSource>(InConnectionSettings);
45 Вызывает OnSourceCreated.ExecuteIfBound(SharedPtr, MoveTemp(ConnectionString))
```

<a id="sym-886383"></a>

## ULiveLinkOpenTrackIOSourceFactory::GetSourceDisplayName

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOSourceFactory.h, строка 15 · prototype

```
FText ULiveLinkOpenTrackIOSourceFactory::GetSourceDisplayName() const
```

[Разбор связанной реализации](symbols-0887.md#sym-886378)

<a id="sym-886384"></a>

## ULiveLinkOpenTrackIOSourceFactory::GetSourceTooltip

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOSourceFactory.h, строка 16 · prototype

```
FText ULiveLinkOpenTrackIOSourceFactory::GetSourceTooltip() const
```

[Разбор связанной реализации](symbols-0887.md#sym-886379)

<a id="sym-886385"></a>

## ULiveLinkOpenTrackIOSourceFactory::GetMenuType

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOSourceFactory.h, строка 18 · function

```
EMenuType ULiveLinkOpenTrackIOSourceFactory::GetMenuType() const
```

AST · строки 18–18

```
18 Возвращает EMenuType::SubPanel
```

<a id="sym-886386"></a>

## ULiveLinkOpenTrackIOSourceFactory::BuildCreationPanel

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOSourceFactory.h, строка 19 · prototype

```
TSharedPtr<SWidget> ULiveLinkOpenTrackIOSourceFactory::BuildCreationPanel(FOnLiveLinkSourceCreated OnLiveLinkSourceCreated) const
```

[Разбор связанной реализации](symbols-0887.md#sym-886380)

<a id="sym-886387"></a>

## ULiveLinkOpenTrackIOSourceFactory::CreateSource

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOSourceFactory.h, строка 20 · prototype

```
TSharedPtr<ILiveLinkSource> ULiveLinkOpenTrackIOSourceFactory::CreateSource(const FString & ConnectionString) const
```

[Разбор связанной реализации](symbols-0887.md#sym-886381)

<a id="sym-886388"></a>

## ULiveLinkOpenTrackIOSourceFactory::CreateSourceFromSettings

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOSourceFactory.h, строка 23 · prototype

```
void ULiveLinkOpenTrackIOSourceFactory::CreateSourceFromSettings(FLiveLinkOpenTrackIOConnectionSettings ConnectionSettings,FOnLiveLinkSourceCreated OnSourceCreated) const
```

[Разбор связанной реализации](symbols-0887.md#sym-886382)

<a id="sym-886389"></a>

## FLiveLinkOpenTrackIOCache::IsPacketInSequence

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOTranscoder.cpp, строка 14 · function

```
bool FLiveLinkOpenTrackIOCache::IsPacketInSequence(uint16 SequenceNumber,const FFrameRate & InRate) const
```

AST · строки 14–33

```
17 Если (ExpectedSequenceNumber > 0 && SequenceNumber < ExpectedSequenceNumber)
20   Объявляет — constexpr double MinimumPeriod = 1.0 / 120.0;
21   Объявляет — const double Period = static_cast<double>(InRate.Denominator) / FMath::Max(1, InRate.Numerator);
22   Объявляет — const double SampleRateExpiry = 3 * FMath::Max(MinimumPeriod, Period);
26   Если ((FPlatformTime::Seconds() - LastDataReceiveTimeInSeconds) < SampleRateExpiry)
28     Возвращает false
32 Возвращает true
```

<a id="sym-886390"></a>

## FLiveLinkOpenTrackIOCache::GetSubjectNameFromData

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOTranscoder.cpp, строка 35 · function

```
FName FLiveLinkOpenTrackIOCache::GetSubjectNameFromData(const FString & InSubjectName,const FLiveLinkOpenTrackIOData & InData)
```

AST · строки 35–64

```
39 Если (!InSubjectName.IsEmpty() && (InSubjectName != FLiveLinkOpenTrackIOConnectionSettings::AutoSubjectName))
41   Возвращает FName(InSubjectName)
45 Если (StaticCamera.IsValid())
47   Объявляет — const FString Postfix = FString::Printf(TEXT("%03lld"), InData.SourceNumber);
48   Возвращает UE::OpenTrackIO::ConvertTypeToFName(StaticCamera, Postfix)
52 Если (StaticLens.IsSet())
54   Объявляет — const FString Postfix = FString::Printf(TEXT("%03lld"), InData.SourceNumber);
55   Возвращает UE::OpenTrackIO::ConvertTypeToFName(StaticLens.GetValue(), Postfix)
60 Объявляет — constexpr int32 NumLastSourceIdCharsToTake = 6;
61 Объявляет — const FString LastOfSourceId = InData.SourceId.Right(FMath::Min(NumLastSourceIdCharsToTake, InData.SourceId.Len()));
63 Возвращает FName(FString::Printf(TEXT("OTrIO_%s_%03lld"), *LastOfSourceId, InData.SourceNumber))
```

<a id="sym-886391"></a>

## FLiveLinkOpenTrackIOCache::GetTransformName

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOTranscoder.cpp, строка 66 · function

```
FName FLiveLinkOpenTrackIOCache::GetTransformName(const FLiveLinkOpenTrackIOTransform & InTransform)
```

AST · строки 66–74

```
68 Если (!SubjectName.IsNone())
70   Возвращает FName(FString::Printf(TEXT("%s_%s"), *SubjectName.ToString(), *InTransform.Id))
73 Возвращает FName(InTransform.Id)
```

<a id="sym-886392"></a>

## FLiveLinkOpenTrackIOCache::MakeStaticData

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOTranscoder.cpp, строка 76 · function

```
FLiveLinkStaticDataStruct FLiveLinkOpenTrackIOCache::MakeStaticData(const FLiveLinkOpenTrackIOData & Data,bool bApplyXform)
```

AST · строки 76–146

```
80 Объявляет — FLiveLinkStaticDataStruct StaticDataStruct(FLiveLinkOpenTrackIOStaticData::StaticStruct());
81 Объявляет — FLiveLinkOpenTrackIOStaticData& NewStaticData = *StaticDataStruct.Cast<FLiveLinkOpenTrackIOStaticData>();
83 Если (Data.Lens.PinholeFocalLength.IsSet())
85   Записывает в NewStaticData.bIsFocalLengthSupported значение true
88 Если (Data.Lens.FStop.IsSet())
90   Записывает в NewStaticData.bIsApertureSupported значение true
93 Если (Data.Lens.FocusDistance.IsSet())
95   Записывает в NewStaticData.bIsFocusDistanceSupported значение true
98 Если ((bApplyXform && Data.Transforms.Num() > 0))
100   Записывает в NewStaticData.bIsLocationSupported значение true
101   Записывает в NewStaticData.bIsRotationSupported значение true
102   Записывает в NewStaticData.bIsScaleSupported значение true
111 Если ((Data.Static.Camera.ActiveSensorPhysicalDimensions.Height.IsSet() && Data.Static.Camera.ActiveSensorPhysicalDimensions.Width.IsSet()))
114   Записывает в NewStaticData.bIsDynamicFilmbackSupported значение true
116 Иначе
118   Если (StaticCamera.ActiveSensorPhysicalDimensions.Height.IsSet() && StaticCamera.ActiveSensorPhysicalDimensions.Width.IsSet())
121     Записывает в NewStaticData.bIsDynamicFilmbackSupported значение true
128 Если (Data.Lens.Distortion.Num() > 0)
131   Объявляет — const FLiveLinkOpenTrackIOLens_DistortionCoeff& Distortion = Data.Lens.Distortion[0];
132   Если (Distortion.Model.IsNone())
135     Записывает в NewStaticData.LensModel значение UE::OpenTrackIO::BrownConradyDU
137   Иначе
141     Записывает в NewStaticData.LensModel значение Distortion.Model
145 Возвращает StaticDataStruct
```

<a id="sym-886393"></a>

## FLiveLinkOpenTrackIOCache::MakeFrameData

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOTranscoder.cpp, строка 148 · function

```
FLiveLinkFrameDataStruct FLiveLinkOpenTrackIOCache::MakeFrameData(const FLiveLinkOpenTrackIOData & Data,bool bApplyXform)
```

AST · строки 148–205

```
150 Объявляет — using namespace LiveLinkOpenTrackIOConversions;
152 Объявляет — FTransform FinalTransform;
153 Если (bApplyXform)
156   Перебор — for (const FLiveLinkOpenTrackIOTransform& Transform : Data.Transforms)
158     Записывает в FinalTransform значение ToUnrealTransform(Transform) * FinalTransform
163 Объявляет — const FLiveLinkOpenTrackIO_XYZ EntrancePupilAsXYZ(0, Data.Lens.EntrancePupilOffset, 0);
165 Объявляет — const FTransform PupilOffset( FQuat::Identity, ToUnrealTranslation(EntrancePupilAsXYZ), FVector(1, 1, 1));
170 Записывает в FinalTransform значение PupilOffset * FinalTransform
172 Объявляет — FQualifiedFrameTime SampleTC;
173 Если (Data.Timing.IsDefault())
175   Объявляет — const TOptional<FQualifiedFrameTime> CurrentFrameTime = FApp::GetCurrentFrameTime();
176   Если (CurrentFrameTime)
178     Записывает в SampleTC значение *CurrentFrameTime
181 Иначе
183   Записывает в SampleTC значение Data.Timing.Timecode.GetQualifiedFrameTime()
186 Объявляет — const FLiveLinkOpenTrackIOStaticCamera* Camera = &StaticCamera;
187 Объявляет — const FLiveLinkOpenTrackIOStaticLens* Lens = StaticLens.IsSet() ? &StaticLens.GetValue() : nullptr;
189 Объявляет — FLiveLinkFrameDataStruct FrameDataStruct = FLiveLinkFrameDataStruct(FLiveLinkOpenTrackIOFrameData::StaticStruct());
190 Объявляет — FLiveLinkOpenTrackIOFrameData& CameraAndLensData = *FrameDataStruct.Cast<FLiveLinkOpenTrackIOFrameData>();
192 Вызывает ToUnrealLens(CameraAndLensData, &Data.Lens, Camera)
194 Записывает в CameraAndLensData.Transform значение FinalTransform
195 Записывает в CameraAndLensData.MetaData.SceneTime значение SampleTC
196 Записывает в CameraAndLensData.WorldTime значение FPlatformTime::Seconds()
199 Перебор — for (const FLiveLinkOpenTrackIOCustomDataField& Field : Data.Custom.LiveLinkMetaData)
201   Вызывает CameraAndLensData.MetaData.StringMetaData.Add(FName(Field.Key), Field.Value)
204 Возвращает FrameDataStruct
```

<a id="sym-886394"></a>

## FLiveLinkOpenTrackIOCache::IsPacketInSequence

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOTranscoder.h, строка 36 · prototype

```
bool FLiveLinkOpenTrackIOCache::IsPacketInSequence(uint16 SequenceNumber,const FFrameRate & InRate) const
```

[Разбор связанной реализации](symbols-0887.md#sym-886389)

Комментарий исходника

```
Check the given sequence number and return true if it is the expected number. Sequence numbers should be incrementing
modulo UINT16_MAX.  This also accounts for delays in transmission based on sample rate provided by the first inbound packets.
```

<a id="sym-886395"></a>

## FLiveLinkOpenTrackIOCache::UpdateLastKnownSequenceNumber

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOTranscoder.h, строка 41 · function

```
void FLiveLinkOpenTrackIOCache::UpdateLastKnownSequenceNumber(uint16 SequenceNumber)
```

AST · строки 41–49

```
43 Записывает в ExpectedSequenceNumber значение SequenceNumber + 1
44 Если (ExpectedSequenceNumber > UINT16_MAX)
46   Записывает в ExpectedSequenceNumber значение 0
48 Записывает в LastDataReceiveTimeInSeconds значение FPlatformTime::Seconds()
```

<a id="sym-886396"></a>

## FLiveLinkOpenTrackIOCache::GetSubjectNameFromData

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOTranscoder.h, строка 52 · prototype

```
FName FLiveLinkOpenTrackIOCache::GetSubjectNameFromData(const FString & Prefix,const FLiveLinkOpenTrackIOData & Data)
```

[Разбор связанной реализации](symbols-0887.md#sym-886390)

Комментарий исходника

```
Constructs a subject name from the given data.
```

<a id="sym-886397"></a>

## FLiveLinkOpenTrackIOCache::GetTransformName

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOTranscoder.h, строка 55 · prototype

```
FName FLiveLinkOpenTrackIOCache::GetTransformName(const FLiveLinkOpenTrackIOTransform & InTransform)
```

[Разбор связанной реализации](symbols-0887.md#sym-886391)

Комментарий исходника

```
Constructs a subject name from the given data.
```

<a id="sym-886398"></a>

## FLiveLinkOpenTrackIOCache::MakeStaticData

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOTranscoder.h, строка 58 · prototype

```
FLiveLinkStaticDataStruct FLiveLinkOpenTrackIOCache::MakeStaticData(const FLiveLinkOpenTrackIOData & StaticData,const bool bApplyXform)
```

[Разбор связанной реализации](symbols-0887.md#sym-886392)

Комментарий исходника

```
Create Live Link static data from the OpenTrackIO data
```

<a id="sym-886399"></a>

## FLiveLinkOpenTrackIOCache::MakeFrameData

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOTranscoder.h, строка 61 · prototype

```
FLiveLinkFrameDataStruct FLiveLinkOpenTrackIOCache::MakeFrameData(const FLiveLinkOpenTrackIOData & Data,const bool bApplyXform)
```

[Разбор связанной реализации](symbols-0887.md#sym-886393)

Комментарий исходника

```
Create Live Link the per-frame data from the OpenTrackIO data
```

<a id="sym-886400"></a>

## FOpenTrackIOOptionalFloat::operator ==

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOTypes.h, строка 37 · function

```
bool FOpenTrackIOOptionalFloat::operator ==(const FOpenTrackIOOptionalFloat & Other) const
```

AST · строки 37–52

```
39 Если (bIsSet != Other.bIsSet)
41   Возвращает false
45 Если (!bIsSet)
47   Возвращает true
51 Возвращает FMath::IsNearlyEqual(Value, Other.Value)
```

<a id="sym-886401"></a>

## FOpenTrackIOOptionalFloat::operator !=

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOTypes.h, строка 55 · function

```
bool FOpenTrackIOOptionalFloat::operator !=(const FOpenTrackIOOptionalFloat & Other) const
```

AST · строки 55–58

```
57 Возвращает !(*this == Other)
```

<a id="sym-886402"></a>

## FOpenTrackIOOptionalFloat::IsSet

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOTypes.h, строка 61 · function

```
bool FOpenTrackIOOptionalFloat::IsSet() const
```

AST · строки 61–64

```
63 Возвращает bIsSet
```

<a id="sym-886403"></a>

## FOpenTrackIOOptionalFloat::GetValue

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOTypes.h, строка 67 · function

```
float FOpenTrackIOOptionalFloat::GetValue() const
```

AST · строки 67–70

```
69 Возвращает Value
```

<a id="sym-886404"></a>

## FOpenTrackIOOptionalFloat::SetValue

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOTypes.h, строка 73 · function

```
void FOpenTrackIOOptionalFloat::SetValue(float InValue)
```

AST · строки 73–77

```
75 Записывает в bIsSet значение true
76 Записывает в Value значение InValue
```

<a id="sym-886405"></a>

## FOpenTrackIOOptionalFloat::Reset

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOTypes.h, строка 80 · function

```
void FOpenTrackIOOptionalFloat::Reset()
```

AST · строки 80–84

```
82 Записывает в bIsSet значение false
83 Записывает в Value значение 0.0f
```

<a id="sym-886406"></a>

## FOpenTrackIOOptionalInt32::operator ==

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOTypes.h, строка 109 · function

```
bool FOpenTrackIOOptionalInt32::operator ==(const FOpenTrackIOOptionalInt32 & Other) const
```

AST · строки 109–124

```
111 Если (bIsSet != Other.bIsSet)
113   Возвращает false
117 Если (!bIsSet)
119   Возвращает true
123 Возвращает Value == Other.Value
```

<a id="sym-886407"></a>

## FOpenTrackIOOptionalInt32::operator !=

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOTypes.h, строка 127 · function

```
bool FOpenTrackIOOptionalInt32::operator !=(const FOpenTrackIOOptionalInt32 & Other) const
```

AST · строки 127–130

```
129 Возвращает !(*this == Other)
```

<a id="sym-886408"></a>

## FOpenTrackIOOptionalInt32::IsSet

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOTypes.h, строка 133 · function

```
bool FOpenTrackIOOptionalInt32::IsSet() const
```

AST · строки 133–136

```
135 Возвращает bIsSet
```

<a id="sym-886409"></a>

## FOpenTrackIOOptionalInt32::GetValue

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOTypes.h, строка 139 · function

```
int32 FOpenTrackIOOptionalInt32::GetValue() const
```

AST · строки 139–142

```
141 Возвращает Value
```

<a id="sym-886410"></a>

## FOpenTrackIOOptionalInt32::SetValue

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOTypes.h, строка 145 · function

```
void FOpenTrackIOOptionalInt32::SetValue(int32 InValue)
```

AST · строки 145–149

```
147 Записывает в bIsSet значение true
148 Записывает в Value значение InValue
```

<a id="sym-886411"></a>

## FOpenTrackIOOptionalInt32::Reset

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOTypes.h, строка 152 · function

```
void FOpenTrackIOOptionalInt32::Reset()
```

AST · строки 152–156

```
154 Записывает в bIsSet значение false
155 Записывает в Value значение 0
```

<a id="sym-886412"></a>

## FOpenTrackIOOptionalDouble::operator ==

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOTypes.h, строка 181 · function

```
bool FOpenTrackIOOptionalDouble::operator ==(const FOpenTrackIOOptionalDouble & Other) const
```

AST · строки 181–196

```
183 Если (bIsSet != Other.bIsSet)
185   Возвращает false
189 Если (!bIsSet)
191   Возвращает true
195 Возвращает FMath::IsNearlyEqual(Value, Other.Value, UE_DOUBLE_SMALL_NUMBER)
```

<a id="sym-886413"></a>

## FOpenTrackIOOptionalDouble::operator !=

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOTypes.h, строка 199 · function

```
bool FOpenTrackIOOptionalDouble::operator !=(const FOpenTrackIOOptionalDouble & Other) const
```

AST · строки 199–202

```
201 Возвращает !(*this == Other)
```

<a id="sym-886414"></a>

## FOpenTrackIOOptionalDouble::IsSet

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOTypes.h, строка 205 · function

```
bool FOpenTrackIOOptionalDouble::IsSet() const
```

AST · строки 205–208

```
207 Возвращает bIsSet
```

<a id="sym-886415"></a>

## FOpenTrackIOOptionalDouble::GetValue

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOTypes.h, строка 211 · function

```
double FOpenTrackIOOptionalDouble::GetValue() const
```

AST · строки 211–214

```
213 Возвращает Value
```

<a id="sym-886416"></a>

## FOpenTrackIOOptionalDouble::SetValue

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOTypes.h, строка 217 · function

```
void FOpenTrackIOOptionalDouble::SetValue(double InValue)
```

AST · строки 217–221

```
219 Записывает в bIsSet значение true
220 Записывает в Value значение InValue
```

<a id="sym-886417"></a>

## FOpenTrackIOOptionalDouble::Reset

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOTypes.h, строка 224 · function

```
void FOpenTrackIOOptionalDouble::Reset()
```

AST · строки 224–228

```
226 Записывает в bIsSet значение false
227 Записывает в Value значение 0.0
```

<a id="sym-886418"></a>

## FLiveLinkOpenTrackIOFrameRate::IsDefault

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOTypes.h, строка 242 · function

```
bool FLiveLinkOpenTrackIOFrameRate::IsDefault() const
```

AST · строки 242–246

```
244 Объявляет — static FLiveLinkOpenTrackIOFrameRate DefaultValue;
245 Возвращает DefaultValue == *this
```

<a id="sym-886419"></a>

## FLiveLinkOpenTrackIOFrameRate::operator ==

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOTypes.h, строка 248 · prototype

```
bool FLiveLinkOpenTrackIOFrameRate::operator ==(const FLiveLinkOpenTrackIOFrameRate &) const
```

Явное объявление · строки 248–248

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-886420"></a>

## FLiveLinkOpenTrackIOFrameRate::operator !=

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOTypes.h, строка 249 · prototype

```
bool FLiveLinkOpenTrackIOFrameRate::operator !=(const FLiveLinkOpenTrackIOFrameRate &) const
```

Явное объявление · строки 249–249

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-886421"></a>

## FLiveLinkOpenTrackIOFrameRate::GetFrameRate

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOTypes.h, строка 251 · function

```
FFrameRate FLiveLinkOpenTrackIOFrameRate::GetFrameRate() const
```

AST · строки 251–254

```
253 Возвращает FFrameRate(static_cast<uint32>(Num), static_cast<uint32>(Denom))
```

<a id="sym-886422"></a>

## UE::OpenTrackIO::ConvertTypeToFName

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOTypes.h, строка 285 · function

```
FName UE::OpenTrackIO::ConvertTypeToFName(const T & Type,const FString & Postfix)
```

AST · строки 285–303

```
287 Объявляет — FNameBuilder Builder;
288 Если (CHasLabelMember<T>)
290   Вызывает Builder.Append(*Type.Label)
292 Иначе
294   Вызывает Builder.Appendf(TEXT("%s_%s"), *Type.Make, *Type.Model)
297 Если (!Postfix.IsEmpty())
299   Вызывает Builder.Appendf(TEXT(":%s"), *Postfix)
302 Возвращает *Builder
```

<a id="sym-886423"></a>

## FLiveLinkOpenTrackIOSensorDimensions::IsDefault

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOTypes.h, строка 315 · function

```
bool FLiveLinkOpenTrackIOSensorDimensions::IsDefault() const
```

AST · строки 315–319

```
317 Объявляет — static FLiveLinkOpenTrackIOSensorDimensions DefaultValue;
318 Возвращает DefaultValue == *this
```

<a id="sym-886424"></a>

## FLiveLinkOpenTrackIOSensorDimensions::operator ==

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOTypes.h, строка 321 · prototype

```
bool FLiveLinkOpenTrackIOSensorDimensions::operator ==(const FLiveLinkOpenTrackIOSensorDimensions &) const
```

Явное объявление · строки 321–321

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-886425"></a>

## FLiveLinkOpenTrackIOSensorDimensions::operator !=

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOTypes.h, строка 322 · prototype

```
bool FLiveLinkOpenTrackIOSensorDimensions::operator !=(const FLiveLinkOpenTrackIOSensorDimensions &) const
```

Явное объявление · строки 322–322

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-886426"></a>

## FLiveLinkOpenTrackIOSensorResolution::IsDefault

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOTypes.h, строка 340 · function

```
bool FLiveLinkOpenTrackIOSensorResolution::IsDefault() const
```

AST · строки 340–344

```
342 Объявляет — static FLiveLinkOpenTrackIOSensorResolution DefaultValue;
343 Возвращает DefaultValue == *this
```

<a id="sym-886427"></a>

## FLiveLinkOpenTrackIOSensorResolution::operator ==

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOTypes.h, строка 346 · prototype

```
bool FLiveLinkOpenTrackIOSensorResolution::operator ==(const FLiveLinkOpenTrackIOSensorResolution &) const
```

Явное объявление · строки 346–346

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-886428"></a>

## FLiveLinkOpenTrackIOSensorResolution::operator !=

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOTypes.h, строка 347 · prototype

```
bool FLiveLinkOpenTrackIOSensorResolution::operator !=(const FLiveLinkOpenTrackIOSensorResolution &) const
```

Явное объявление · строки 347–347

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-886429"></a>

## FLiveLinkOpenTrackIOAnamorphicSqueeze::IsDefault

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOTypes.h, строка 367 · function

```
bool FLiveLinkOpenTrackIOAnamorphicSqueeze::IsDefault() const
```

AST · строки 367–371

```
369 Объявляет — static FLiveLinkOpenTrackIOAnamorphicSqueeze DefaultValue;
370 Возвращает DefaultValue == *this
```

<a id="sym-886430"></a>

## FLiveLinkOpenTrackIOAnamorphicSqueeze::operator ==

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOTypes.h, строка 373 · prototype

```
bool FLiveLinkOpenTrackIOAnamorphicSqueeze::operator ==(const FLiveLinkOpenTrackIOAnamorphicSqueeze &) const
```

Явное объявление · строки 373–373

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-886431"></a>

## FLiveLinkOpenTrackIOAnamorphicSqueeze::operator !=

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOTypes.h, строка 374 · prototype

```
bool FLiveLinkOpenTrackIOAnamorphicSqueeze::operator !=(const FLiveLinkOpenTrackIOAnamorphicSqueeze &) const
```

Явное объявление · строки 374–374

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-886432"></a>

## FLiveLinkOpenTrackIOStaticCamera::IsDefault

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOTypes.h, строка 389 · function

```
bool FLiveLinkOpenTrackIOStaticCamera::IsDefault() const
```

AST · строки 389–393

```
391 Объявляет — static FLiveLinkOpenTrackIOStaticCamera DefaultValue;
392 Возвращает DefaultValue == *this
```

<a id="sym-886433"></a>

## FLiveLinkOpenTrackIOStaticCamera::operator ==

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOTypes.h, строка 395 · function

```
bool FLiveLinkOpenTrackIOStaticCamera::operator ==(const FLiveLinkOpenTrackIOStaticCamera & Other) const
```

AST · строки 395–403

```
397 Возвращает Other.Make == Make && Other.Model == Model && Other.SerialNumber == SerialNumber && Other.Label == Label && Other.FdlLink == FdlLink && Other.FirmwareVersion == FirmwareVersion
```

<a id="sym-886434"></a>

## FLiveLinkOpenTrackIOStaticCamera::operator !=

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOTypes.h, строка 404 · function

```
bool FLiveLinkOpenTrackIOStaticCamera::operator !=(const FLiveLinkOpenTrackIOStaticCamera & Other) const
```

AST · строки 404–407

```
406 Возвращает !(Other == *this)
```

<a id="sym-886435"></a>

## FLiveLinkOpenTrackIOStaticCamera::IsValid

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOTypes.h, строка 410 · function

```
bool FLiveLinkOpenTrackIOStaticCamera::IsValid() const
```

AST · строки 410–413

```
412 Возвращает !Make.IsEmpty() && !Model.IsEmpty() && !SerialNumber.IsEmpty() && !Label.IsEmpty()
```

<a id="sym-886436"></a>

## FLiveLinkOpenTrackIOStaticCamera::UpdateStaticData

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOTypes.h, строка 415 · function

```
void FLiveLinkOpenTrackIOStaticCamera::UpdateStaticData(const FLiveLinkOpenTrackIOStaticCamera & Other)
```

AST · строки 415–420

```
417 Записывает в ActiveSensorPhysicalDimensions значение Other.ActiveSensorPhysicalDimensions
418 Записывает в IsoSpeed значение Other.IsoSpeed
419 Записывает в ShutterAngle значение Other.ShutterAngle
```

<a id="sym-886437"></a>

## FLiveLinkOpenTrackIOStaticLens::IsDefault

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOTypes.h, строка 483 · function

```
bool FLiveLinkOpenTrackIOStaticLens::IsDefault() const
```

AST · строки 483–487

```
485 Объявляет — static FLiveLinkOpenTrackIOStaticLens DefaultValue;
486 Возвращает DefaultValue == *this
```

<a id="sym-886438"></a>

## FLiveLinkOpenTrackIOStaticLens::operator ==

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOTypes.h, строка 489 · prototype

```
bool FLiveLinkOpenTrackIOStaticLens::operator ==(const FLiveLinkOpenTrackIOStaticLens &) const
```

Явное объявление · строки 489–489

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-886439"></a>

## FLiveLinkOpenTrackIOStaticLens::operator !=

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOTypes.h, строка 490 · prototype

```
bool FLiveLinkOpenTrackIOStaticLens::operator !=(const FLiveLinkOpenTrackIOStaticLens &) const
```

Явное объявление · строки 490–490

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-886440"></a>

## FLiveLinkOpenTrackIOStaticLens::IsValid

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOTypes.h, строка 493 · function

```
bool FLiveLinkOpenTrackIOStaticLens::IsValid() const
```

AST · строки 493–496

```
495 Возвращает !Make.IsEmpty() && !Model.IsEmpty() && !SerialNumber.IsEmpty()
```

<a id="sym-886441"></a>

## FLiveLinkOpenTrackIOStaticLens::UpdateStaticData

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOTypes.h, строка 498 · function

```
void FLiveLinkOpenTrackIOStaticLens::UpdateStaticData(const FLiveLinkOpenTrackIOStaticLens &)
```

AST · строки 498–501

```
499 Пустое тело функции.
```

<a id="sym-886442"></a>

## FLiveLinkOpenTrackIOStaticTracker::IsDefault

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOTypes.h, строка 551 · function

```
bool FLiveLinkOpenTrackIOStaticTracker::IsDefault() const
```

AST · строки 551–555

```
553 Объявляет — static FLiveLinkOpenTrackIOStaticTracker DefaultValue;
554 Возвращает DefaultValue == *this
```

<a id="sym-886443"></a>

## FLiveLinkOpenTrackIOStaticTracker::operator ==

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOTypes.h, строка 557 · prototype

```
bool FLiveLinkOpenTrackIOStaticTracker::operator ==(const FLiveLinkOpenTrackIOStaticTracker &) const
```

Явное объявление · строки 557–557

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-886444"></a>

## FLiveLinkOpenTrackIOStaticTracker::operator !=

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOTypes.h, строка 558 · prototype

```
bool FLiveLinkOpenTrackIOStaticTracker::operator !=(const FLiveLinkOpenTrackIOStaticTracker &) const
```

Явное объявление · строки 558–558

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-886445"></a>

## FLiveLinkOpenTrackIOStaticTracker::IsValid

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOTypes.h, строка 561 · function

```
bool FLiveLinkOpenTrackIOStaticTracker::IsValid() const
```

AST · строки 561–564

```
563 Возвращает !Make.IsEmpty() && !Model.IsEmpty() && !SerialNumber.IsEmpty()
```

<a id="sym-886446"></a>

## FLiveLinkOpenTrackIOStaticDuration::IsDefault

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOTypes.h, строка 589 · function

```
bool FLiveLinkOpenTrackIOStaticDuration::IsDefault() const
```

AST · строки 589–593

```
591 Объявляет — static FLiveLinkOpenTrackIOStaticDuration DefaultValue;
592 Возвращает DefaultValue == *this
```

<a id="sym-886447"></a>

## FLiveLinkOpenTrackIOStaticDuration::operator ==

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOTypes.h, строка 595 · prototype

```
bool FLiveLinkOpenTrackIOStaticDuration::operator ==(const FLiveLinkOpenTrackIOStaticDuration &) const
```

Явное объявление · строки 595–595

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-886448"></a>

## FLiveLinkOpenTrackIOStaticDuration::operator !=

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOTypes.h, строка 596 · prototype

```
bool FLiveLinkOpenTrackIOStaticDuration::operator !=(const FLiveLinkOpenTrackIOStaticDuration &) const
```

Явное объявление · строки 596–596

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-886449"></a>

## FLiveLinkOpenTrackIOStatics::IsDefault

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOTypes.h, строка 614 · function

```
bool FLiveLinkOpenTrackIOStatics::IsDefault() const
```

AST · строки 614–618

```
616 Объявляет — static FLiveLinkOpenTrackIOStatics DefaultValue;
617 Возвращает DefaultValue == *this
```

<a id="sym-886450"></a>

## FLiveLinkOpenTrackIOStatics::operator ==

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOTypes.h, строка 620 · prototype

```
bool FLiveLinkOpenTrackIOStatics::operator ==(const FLiveLinkOpenTrackIOStatics &) const
```

Явное объявление · строки 620–620

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-886451"></a>

## FLiveLinkOpenTrackIOStatics::operator !=

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOTypes.h, строка 621 · prototype

```
bool FLiveLinkOpenTrackIOStatics::operator !=(const FLiveLinkOpenTrackIOStatics &) const
```

Явное объявление · строки 621–621

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-886452"></a>

## FLiveLinkOpenTrackIOTracker::IsDefault

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOTypes.h, строка 642 · function

```
bool FLiveLinkOpenTrackIOTracker::IsDefault() const
```

AST · строки 642–646

```
644 Объявляет — static FLiveLinkOpenTrackIOTracker DefaultValue;
645 Возвращает DefaultValue == *this
```

<a id="sym-886453"></a>

## FLiveLinkOpenTrackIOTracker::operator ==

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOTypes.h, строка 648 · prototype

```
bool FLiveLinkOpenTrackIOTracker::operator ==(const FLiveLinkOpenTrackIOTracker &) const
```

Явное объявление · строки 648–648

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-886454"></a>

## FLiveLinkOpenTrackIOTracker::operator !=

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOTypes.h, строка 649 · prototype

```
bool FLiveLinkOpenTrackIOTracker::operator !=(const FLiveLinkOpenTrackIOTracker &) const
```

Явное объявление · строки 649–649

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-886455"></a>

## FLiveLinkOpenTrackIOTimestamp::IsDefault

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOTypes.h, строка 681 · function

```
bool FLiveLinkOpenTrackIOTimestamp::IsDefault() const
```

AST · строки 681–685

```
683 Объявляет — static FLiveLinkOpenTrackIOTimestamp DefaultValue;
684 Возвращает DefaultValue == *this
```

<a id="sym-886456"></a>

## FLiveLinkOpenTrackIOTimestamp::operator ==

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOTypes.h, строка 687 · prototype

```
bool FLiveLinkOpenTrackIOTimestamp::operator ==(const FLiveLinkOpenTrackIOTimestamp &) const
```

Явное объявление · строки 687–687

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-886457"></a>

## FLiveLinkOpenTrackIOTimestamp::operator !=

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOTypes.h, строка 688 · prototype

```
bool FLiveLinkOpenTrackIOTimestamp::operator !=(const FLiveLinkOpenTrackIOTimestamp &) const
```

Явное объявление · строки 688–688

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-886458"></a>

## FLiveLinkOpenTrackIOSynchronizationOffsets::IsDefault

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOTypes.h, строка 705 · function

```
bool FLiveLinkOpenTrackIOSynchronizationOffsets::IsDefault() const
```

AST · строки 705–709

```
707 Объявляет — static FLiveLinkOpenTrackIOSynchronizationOffsets DefaultValue;
708 Возвращает DefaultValue == *this
```

<a id="sym-886459"></a>

## FLiveLinkOpenTrackIOSynchronizationOffsets::operator ==

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOTypes.h, строка 711 · prototype

```
bool FLiveLinkOpenTrackIOSynchronizationOffsets::operator ==(const FLiveLinkOpenTrackIOSynchronizationOffsets &) const
```

Явное объявление · строки 711–711

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-886460"></a>

## FLiveLinkOpenTrackIOSynchronizationOffsets::operator !=

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOTypes.h, строка 712 · prototype

```
bool FLiveLinkOpenTrackIOSynchronizationOffsets::operator !=(const FLiveLinkOpenTrackIOSynchronizationOffsets &) const
```

Явное объявление · строки 712–712

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-886461"></a>

## FLiveLinkOpenTrackIO_PTPLeaderPriorities::IsDefault

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOTypes.h, строка 730 · function

```
bool FLiveLinkOpenTrackIO_PTPLeaderPriorities::IsDefault() const
```

AST · строки 730–734

```
732 Объявляет — static FLiveLinkOpenTrackIO_PTPLeaderPriorities DefaultValue;
733 Возвращает DefaultValue == *this
```

<a id="sym-886462"></a>

## FLiveLinkOpenTrackIO_PTPLeaderPriorities::operator ==

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOTypes.h, строка 736 · prototype

```
bool FLiveLinkOpenTrackIO_PTPLeaderPriorities::operator ==(const FLiveLinkOpenTrackIO_PTPLeaderPriorities &) const
```

Явное объявление · строки 736–736

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-886463"></a>

## FLiveLinkOpenTrackIO_PTPLeaderPriorities::operator !=

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOTypes.h, строка 737 · prototype

```
bool FLiveLinkOpenTrackIO_PTPLeaderPriorities::operator !=(const FLiveLinkOpenTrackIO_PTPLeaderPriorities &) const
```

Явное объявление · строки 737–737

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-886464"></a>

## FLiveLinkOpenTrackIO_PTP::IsDefault

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOTypes.h, строка 752 · function

```
bool FLiveLinkOpenTrackIO_PTP::IsDefault() const
```

AST · строки 752–756

```
754 Объявляет — static FLiveLinkOpenTrackIO_PTP DefaultValue;
755 Возвращает DefaultValue == *this
```

<a id="sym-886465"></a>

## FLiveLinkOpenTrackIO_PTP::operator ==

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOTypes.h, строка 758 · prototype

```
bool FLiveLinkOpenTrackIO_PTP::operator ==(const FLiveLinkOpenTrackIO_PTP &) const
```

Явное объявление · строки 758–758

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-886466"></a>

## FLiveLinkOpenTrackIO_PTP::operator !=

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOTypes.h, строка 759 · prototype

```
bool FLiveLinkOpenTrackIO_PTP::operator !=(const FLiveLinkOpenTrackIO_PTP &) const
```

Явное объявление · строки 759–759

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-886467"></a>

## FLiveLinkOpenTrackIOSynchronization::IsDefault

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOTypes.h, строка 855 · function

```
bool FLiveLinkOpenTrackIOSynchronization::IsDefault() const
```

AST · строки 855–859

```
857 Объявляет — static FLiveLinkOpenTrackIOSynchronization DefaultValue;
858 Возвращает DefaultValue == *this
```

<a id="sym-886468"></a>

## FLiveLinkOpenTrackIOSynchronization::operator ==

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOTypes.h, строка 861 · prototype

```
bool FLiveLinkOpenTrackIOSynchronization::operator ==(const FLiveLinkOpenTrackIOSynchronization &) const
```

Явное объявление · строки 861–861

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-886469"></a>

## FLiveLinkOpenTrackIOSynchronization::operator !=

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOTypes.h, строка 862 · prototype

```
bool FLiveLinkOpenTrackIOSynchronization::operator !=(const FLiveLinkOpenTrackIOSynchronization &) const
```

Явное объявление · строки 862–862

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-886470"></a>

## FLiveLinkOpenTrackIOTimecode::IsDefault

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOTypes.h, строка 901 · function

```
bool FLiveLinkOpenTrackIOTimecode::IsDefault() const
```

AST · строки 901–905

```
903 Объявляет — static FLiveLinkOpenTrackIOTimecode DefaultValue;
904 Возвращает DefaultValue == *this
```

<a id="sym-886471"></a>

## FLiveLinkOpenTrackIOTimecode::operator ==

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOTypes.h, строка 907 · prototype

```
bool FLiveLinkOpenTrackIOTimecode::operator ==(const FLiveLinkOpenTrackIOTimecode &) const
```

Явное объявление · строки 907–907

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-886472"></a>

## FLiveLinkOpenTrackIOTimecode::operator !=

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOTypes.h, строка 908 · prototype

```
bool FLiveLinkOpenTrackIOTimecode::operator !=(const FLiveLinkOpenTrackIOTimecode &) const
```

Явное объявление · строки 908–908

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-886473"></a>

## FLiveLinkOpenTrackIOTimecode::GetQualifiedFrameTime

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOTypes.h, строка 910 · function

```
FQualifiedFrameTime FLiveLinkOpenTrackIOTimecode::GetQualifiedFrameTime() const
```

AST · строки 910–924

```
912 Объявляет — const double SubFrameFraction = FMath::Clamp<double>( static_cast<double>(SubFrame) / FMath::Max(1, SubframesPerFrame), 0.0, 1.0 );
918 Объявляет — const bool bDropFrameFlag = FTimecode::UseDropFormatTimecode(FrameRate.GetFrameRate());
920 Возвращает FQualifiedFrameTime( FTimecode(Hours, Minutes, Seconds, Frames, static_cast<float>(SubFrameFraction), bDropFrameFlag), FrameRate.GetFrameRate() )
```

<a id="sym-886474"></a>

## FLiveLinkOpenTrackIOTiming::IsDefault

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOTypes.h, строка 955 · function

```
bool FLiveLinkOpenTrackIOTiming::IsDefault() const
```

AST · строки 955–959

```
957 Объявляет — static FLiveLinkOpenTrackIOTiming DefaultValue;
958 Возвращает DefaultValue == *this
```

<a id="sym-886475"></a>

## FLiveLinkOpenTrackIOTiming::operator ==

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOTypes.h, строка 961 · prototype

```
bool FLiveLinkOpenTrackIOTiming::operator ==(const FLiveLinkOpenTrackIOTiming &) const
```

Явное объявление · строки 961–961

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-886476"></a>

## FLiveLinkOpenTrackIOTiming::operator !=

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOTypes.h, строка 962 · prototype

```
bool FLiveLinkOpenTrackIOTiming::operator !=(const FLiveLinkOpenTrackIOTiming &) const
```

Явное объявление · строки 962–962

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-886477"></a>

## FLiveLinkOpenTrackIOLens_DistortionOffset::IsDefault

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOTypes.h, строка 1010 · function

```
bool FLiveLinkOpenTrackIOLens_DistortionOffset::IsDefault() const
```

AST · строки 1010–1014

```
1012 Объявляет — static FLiveLinkOpenTrackIOLens_DistortionOffset DefaultValue;
1013 Возвращает DefaultValue == *this
```

<a id="sym-886478"></a>

## FLiveLinkOpenTrackIOLens_DistortionOffset::operator ==

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOTypes.h, строка 1016 · prototype

```
bool FLiveLinkOpenTrackIOLens_DistortionOffset::operator ==(const FLiveLinkOpenTrackIOLens_DistortionOffset &) const
```

Явное объявление · строки 1016–1016

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-886479"></a>

## FLiveLinkOpenTrackIOLens_DistortionOffset::operator !=

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOTypes.h, строка 1017 · prototype

```
bool FLiveLinkOpenTrackIOLens_DistortionOffset::operator !=(const FLiveLinkOpenTrackIOLens_DistortionOffset &) const
```

Явное объявление · строки 1017–1017

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-886480"></a>

## FLiveLinkOpenTrackIOLens_DistortionOffset::AsVector

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOTypes.h, строка 1019 · function

```
FVector2D FLiveLinkOpenTrackIOLens_DistortionOffset::AsVector() const
```

Возвращает результат FVector2D с аргументами X,Y. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1019–1022

```
1021 Возвращает FVector2D(X,Y)
```

<a id="sym-886481"></a>

## FLiveLinkOpenTrackIOLens_Encoders::IsDefault

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOTypes.h, строка 1049 · function

```
bool FLiveLinkOpenTrackIOLens_Encoders::IsDefault() const
```

AST · строки 1049–1053

```
1051 Объявляет — static FLiveLinkOpenTrackIOLens_Encoders DefaultValue;
1052 Возвращает DefaultValue == *this
```

<a id="sym-886482"></a>

## FLiveLinkOpenTrackIOLens_Encoders::operator ==

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOTypes.h, строка 1055 · prototype

```
bool FLiveLinkOpenTrackIOLens_Encoders::operator ==(const FLiveLinkOpenTrackIOLens_Encoders &) const
```

Явное объявление · строки 1055–1055

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-886483"></a>

## FLiveLinkOpenTrackIOLens_Encoders::operator !=

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOTypes.h, строка 1056 · prototype

```
bool FLiveLinkOpenTrackIOLens_Encoders::operator !=(const FLiveLinkOpenTrackIOLens_Encoders &) const
```

Явное объявление · строки 1056–1056

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-886484"></a>

## FLiveLinkOpenTrackIOLens_RawEncoders::IsDefault

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOTypes.h, строка 1080 · function

```
bool FLiveLinkOpenTrackIOLens_RawEncoders::IsDefault() const
```

AST · строки 1080–1084

```
1082 Объявляет — static FLiveLinkOpenTrackIOLens_RawEncoders DefaultValue;
1083 Возвращает DefaultValue == *this
```

<a id="sym-886485"></a>

## FLiveLinkOpenTrackIOLens_RawEncoders::operator ==

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOTypes.h, строка 1086 · prototype

```
bool FLiveLinkOpenTrackIOLens_RawEncoders::operator ==(const FLiveLinkOpenTrackIOLens_RawEncoders &) const
```

Явное объявление · строки 1086–1086

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-886486"></a>

## FLiveLinkOpenTrackIOLens_RawEncoders::operator !=

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOTypes.h, строка 1087 · prototype

```
bool FLiveLinkOpenTrackIOLens_RawEncoders::operator !=(const FLiveLinkOpenTrackIOLens_RawEncoders &) const
```

Явное объявление · строки 1087–1087

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-886487"></a>

## FLiveLinkOpenTrackIOLens_ExposureFalloff::IsDefault

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOTypes.h, строка 1108 · function

```
bool FLiveLinkOpenTrackIOLens_ExposureFalloff::IsDefault() const
```

AST · строки 1108–1112

```
1110 Объявляет — static FLiveLinkOpenTrackIOLens_ExposureFalloff DefaultValue;
1111 Возвращает DefaultValue == *this
```

<a id="sym-886488"></a>

## FLiveLinkOpenTrackIOLens_ExposureFalloff::operator ==

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOTypes.h, строка 1114 · prototype

```
bool FLiveLinkOpenTrackIOLens_ExposureFalloff::operator ==(const FLiveLinkOpenTrackIOLens_ExposureFalloff &) const
```

Явное объявление · строки 1114–1114

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-886489"></a>

## FLiveLinkOpenTrackIOLens_ExposureFalloff::operator !=

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOTypes.h, строка 1115 · prototype

```
bool FLiveLinkOpenTrackIOLens_ExposureFalloff::operator !=(const FLiveLinkOpenTrackIOLens_ExposureFalloff &) const
```

Явное объявление · строки 1115–1115

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-886490"></a>

## FLiveLinkOpenTrackIOLens_DistortionCoeff::IsDefault

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOTypes.h, строка 1133 · function

```
bool FLiveLinkOpenTrackIOLens_DistortionCoeff::IsDefault() const
```

AST · строки 1133–1137

```
1135 Объявляет — static FLiveLinkOpenTrackIOLens_DistortionCoeff DefaultValue;
1136 Возвращает DefaultValue == *this
```

<a id="sym-886491"></a>

## FLiveLinkOpenTrackIOLens_DistortionCoeff::operator ==

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOTypes.h, строка 1139 · prototype

```
bool FLiveLinkOpenTrackIOLens_DistortionCoeff::operator ==(const FLiveLinkOpenTrackIOLens_DistortionCoeff &) const
```

Явное объявление · строки 1139–1139

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-886492"></a>

## FLiveLinkOpenTrackIOLens_DistortionCoeff::operator !=

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOTypes.h, строка 1140 · prototype

```
bool FLiveLinkOpenTrackIOLens_DistortionCoeff::operator !=(const FLiveLinkOpenTrackIOLens_DistortionCoeff &) const
```

Явное объявление · строки 1140–1140

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-886493"></a>

## FLiveLinkOpenTrackIOLens::IsDefault

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOTypes.h, строка 1165 · function

```
bool FLiveLinkOpenTrackIOLens::IsDefault() const
```

AST · строки 1165–1169

```
1167 Объявляет — static FLiveLinkOpenTrackIOLens DefaultValue;
1168 Возвращает DefaultValue == *this
```

<a id="sym-886494"></a>

## FLiveLinkOpenTrackIOLens::operator ==

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOTypes.h, строка 1171 · prototype

```
bool FLiveLinkOpenTrackIOLens::operator ==(const FLiveLinkOpenTrackIOLens &) const
```

Явное объявление · строки 1171–1171

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-886495"></a>

## FLiveLinkOpenTrackIOLens::operator !=

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOTypes.h, строка 1172 · prototype

```
bool FLiveLinkOpenTrackIOLens::operator !=(const FLiveLinkOpenTrackIOLens &) const
```

Явное объявление · строки 1172–1172

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-886496"></a>

## FLiveLinkOpenTrackIOProtocol::FLiveLinkOpenTrackIOProtocol

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOTypes.h, строка 1251 · function

```
FLiveLinkOpenTrackIOProtocol::FLiveLinkOpenTrackIOProtocol()
```

AST · строки 1251–1254

```
1253 Записывает в Version значение TArray<int8>{1,0,0}
```

<a id="sym-886497"></a>

## FLiveLinkOpenTrackIOProtocol::IsDefault

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOTypes.h, строка 1257 · function

```
bool FLiveLinkOpenTrackIOProtocol::IsDefault() const
```

AST · строки 1257–1261

```
1259 Объявляет — static FLiveLinkOpenTrackIOProtocol DefaultValue;
1260 Возвращает DefaultValue == *this
```

<a id="sym-886498"></a>

## FLiveLinkOpenTrackIOProtocol::operator ==

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOTypes.h, строка 1263 · prototype

```
bool FLiveLinkOpenTrackIOProtocol::operator ==(const FLiveLinkOpenTrackIOProtocol &) const
```

Явное объявление · строки 1263–1263

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-886499"></a>

## FLiveLinkOpenTrackIOProtocol::operator !=

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOTypes.h, строка 1264 · prototype

```
bool FLiveLinkOpenTrackIOProtocol::operator !=(const FLiveLinkOpenTrackIOProtocol &) const
```

Явное объявление · строки 1264–1264

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-886500"></a>

## FLiveLinkOpenTrackIOProtocol::IsSupported

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOTypes.h, строка 1266 · function

```
bool FLiveLinkOpenTrackIOProtocol::IsSupported() const
```

AST · строки 1266–1273

```
1269 Возвращает Name == TEXT("OpenTrackIO") && Version.Num() >= 2 && Version[0] == 1 && Version[1] == 0
```

<a id="sym-886501"></a>

## ULiveLinkOpenTrackIOLibrary::GetVersionString

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOTypes.h, строка 1293 · function

```
FString ULiveLinkOpenTrackIOLibrary::GetVersionString(const FLiveLinkOpenTrackIOProtocol & Protocol)
```

AST · строки 1293–1299

```
1295 Объявляет — int Major = Protocol.Version.Num() > 0 ? Protocol.Version[0] : 1;
1296 Объявляет — int Minor = Protocol.Version.Num() > 1 ? Protocol.Version[1] : 0;
1297 Объявляет — int Patch = Protocol.Version.Num() > 2 ? Protocol.Version[2] : 0;
1298 Возвращает FString::Printf(TEXT("%s %d.%d.%d"), *Protocol.Name, Major, Minor, Patch)
```

<a id="sym-886502"></a>

## FLiveLinkOpenTrackIOGlobalStage::IsDefault

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOTypes.h, строка 1314 · function

```
bool FLiveLinkOpenTrackIOGlobalStage::IsDefault() const
```

AST · строки 1314–1318

```
1316 Объявляет — static FLiveLinkOpenTrackIOGlobalStage DefaultValue;
1317 Возвращает DefaultValue == *this
```

<a id="sym-886503"></a>

## FLiveLinkOpenTrackIOGlobalStage::operator ==

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOTypes.h, строка 1320 · prototype

```
bool FLiveLinkOpenTrackIOGlobalStage::operator ==(const FLiveLinkOpenTrackIOGlobalStage &) const
```

Явное объявление · строки 1320–1320

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-886504"></a>

## FLiveLinkOpenTrackIOGlobalStage::operator !=

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOTypes.h, строка 1321 · prototype

```
bool FLiveLinkOpenTrackIOGlobalStage::operator !=(const FLiveLinkOpenTrackIOGlobalStage &) const
```

Явное объявление · строки 1321–1321

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-886505"></a>

## FLiveLinkOpenTrackIO_Rotator::IsDefault

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOTypes.h, строка 1348 · function

```
bool FLiveLinkOpenTrackIO_Rotator::IsDefault() const
```

AST · строки 1348–1352

```
1350 Объявляет — static FLiveLinkOpenTrackIO_Rotator DefaultValue;
1351 Возвращает DefaultValue == *this
```

<a id="sym-886506"></a>

## FLiveLinkOpenTrackIO_Rotator::operator ==

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOTypes.h, строка 1354 · prototype

```
bool FLiveLinkOpenTrackIO_Rotator::operator ==(const FLiveLinkOpenTrackIO_Rotator &) const
```

Явное объявление · строки 1354–1354

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-886507"></a>

## FLiveLinkOpenTrackIO_Rotator::operator !=

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOTypes.h, строка 1355 · prototype

```
bool FLiveLinkOpenTrackIO_Rotator::operator !=(const FLiveLinkOpenTrackIO_Rotator &) const
```

Явное объявление · строки 1355–1355

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-886508"></a>

## FLiveLinkOpenTrackIO_XYZ::FLiveLinkOpenTrackIO_XYZ

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOTypes.h, строка 1372 · prototype

```
FLiveLinkOpenTrackIO_XYZ::FLiveLinkOpenTrackIO_XYZ()
```

Явное объявление · строки 1372–1372

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-886509"></a>

## FLiveLinkOpenTrackIO_XYZ::FLiveLinkOpenTrackIO_XYZ

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOTypes.h, строка 1373 · function

```
FLiveLinkOpenTrackIO_XYZ::FLiveLinkOpenTrackIO_XYZ(double InX,double InY,double InZ)
```

AST · строки 1373–1376

```
1374 Инициализирует — : X(InX), Y(InY), Z(InZ)
1375 Пустое тело функции.
```

<a id="sym-886510"></a>

## FLiveLinkOpenTrackIO_XYZ::IsDefault

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOTypes.h, строка 1379 · function

```
bool FLiveLinkOpenTrackIO_XYZ::IsDefault() const
```

AST · строки 1379–1383

```
1381 Объявляет — static FLiveLinkOpenTrackIO_XYZ DefaultValue;
1382 Возвращает DefaultValue == *this
```

<a id="sym-886511"></a>

## FLiveLinkOpenTrackIO_XYZ::operator ==

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOTypes.h, строка 1385 · prototype

```
bool FLiveLinkOpenTrackIO_XYZ::operator ==(const FLiveLinkOpenTrackIO_XYZ &) const
```

Явное объявление · строки 1385–1385

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-886512"></a>

## FLiveLinkOpenTrackIO_XYZ::operator !=

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOTypes.h, строка 1386 · prototype

```
bool FLiveLinkOpenTrackIO_XYZ::operator !=(const FLiveLinkOpenTrackIO_XYZ &) const
```

Явное объявление · строки 1386–1386

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-886513"></a>

## FLiveLinkOpenTrackIOTransform::IsDefault

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOTypes.h, строка 1404 · function

```
bool FLiveLinkOpenTrackIOTransform::IsDefault() const
```

AST · строки 1404–1408

```
1406 Объявляет — static FLiveLinkOpenTrackIOTransform DefaultValue;
1407 Возвращает DefaultValue == *this
```

<a id="sym-886514"></a>

## FLiveLinkOpenTrackIOTransform::operator ==

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOTypes.h, строка 1410 · prototype

```
bool FLiveLinkOpenTrackIOTransform::operator ==(const FLiveLinkOpenTrackIOTransform &) const
```

Явное объявление · строки 1410–1410

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-886515"></a>

## FLiveLinkOpenTrackIOTransform::operator !=

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOTypes.h, строка 1411 · prototype

```
bool FLiveLinkOpenTrackIOTransform::operator !=(const FLiveLinkOpenTrackIOTransform &) const
```

Явное объявление · строки 1411–1411

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-886516"></a>

## FLiveLinkOpenTrackIOCustomDataField::IsDefault

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOTypes.h, строка 1436 · function

```
bool FLiveLinkOpenTrackIOCustomDataField::IsDefault() const
```

AST · строки 1436–1440

```
1438 Объявляет — static FLiveLinkOpenTrackIOCustomDataField DefaultValue;
1439 Возвращает DefaultValue == *this
```

<a id="sym-886517"></a>

## FLiveLinkOpenTrackIOCustomDataField::operator ==

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOTypes.h, строка 1442 · prototype

```
bool FLiveLinkOpenTrackIOCustomDataField::operator ==(const FLiveLinkOpenTrackIOCustomDataField &) const
```

Явное объявление · строки 1442–1442

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-886518"></a>

## FLiveLinkOpenTrackIOCustomDataField::operator !=

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOTypes.h, строка 1443 · prototype

```
bool FLiveLinkOpenTrackIOCustomDataField::operator !=(const FLiveLinkOpenTrackIOCustomDataField &) const
```

Явное объявление · строки 1443–1443

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-886519"></a>

## FLiveLinkOpenTrackIOCustomData::IsDefault

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOTypes.h, строка 1460 · function

```
bool FLiveLinkOpenTrackIOCustomData::IsDefault() const
```

AST · строки 1460–1464

```
1462 Объявляет — static FLiveLinkOpenTrackIOCustomData DefaultValue;
1463 Возвращает DefaultValue == *this
```

<a id="sym-886520"></a>

## FLiveLinkOpenTrackIOCustomData::operator ==

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOTypes.h, строка 1466 · prototype

```
bool FLiveLinkOpenTrackIOCustomData::operator ==(const FLiveLinkOpenTrackIOCustomData &) const
```

Явное объявление · строки 1466–1466

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-886521"></a>

## FLiveLinkOpenTrackIOCustomData::operator !=

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOTypes.h, строка 1467 · prototype

```
bool FLiveLinkOpenTrackIOCustomData::operator !=(const FLiveLinkOpenTrackIOCustomData &) const
```

Явное объявление · строки 1467–1467

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-886522"></a>

## FLiveLinkOpenTrackIOData::IsDefault

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOTypes.h, строка 1486 · function

```
bool FLiveLinkOpenTrackIOData::IsDefault() const
```

AST · строки 1486–1490

```
1488 Объявляет — static FLiveLinkOpenTrackIOData DefaultValue;
1489 Возвращает DefaultValue == *this
```

<a id="sym-886523"></a>

## FLiveLinkOpenTrackIOData::operator ==

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOTypes.h, строка 1492 · prototype

```
bool FLiveLinkOpenTrackIOData::operator ==(const FLiveLinkOpenTrackIOData &) const
```

Явное объявление · строки 1492–1492

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-886524"></a>

## FLiveLinkOpenTrackIOData::operator !=

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOTypes.h, строка 1493 · prototype

```
bool FLiveLinkOpenTrackIOData::operator !=(const FLiveLinkOpenTrackIOData &) const
```

Явное объявление · строки 1493–1493

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-886525"></a>

## UE::OpenTrackIO::IsOpenTrackIOOptionalType

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/LiveLinkOpenTrackIOTypes.h, строка 1595 · function

```
bool UE::OpenTrackIO::IsOpenTrackIOOptionalType(const UScriptStruct * ScriptStruct)
```

AST · строки 1595–1612

```
1597 Объявляет — static UScriptStruct* OptionalStructs[] = { FOpenTrackIOOptionalFloat::StaticStruct(), FOpenTrackIOOptionalInt32::StaticStruct(), FOpenTrackIOOptionalDouble::StaticStruct() };
1603 Перебор — for (UScriptStruct* OptionalStruct : OptionalStructs)
1605   Если (ScriptStruct == OptionalStruct)
1607     Возвращает true
1611 Возвращает false
```

<a id="sym-886526"></a>

## UE::OpenTrackIO::Cbor::Private::ClearPropertyValue

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/OpenTrackIOCborStructDeserializerBackend.cpp, строка 29 · function

```
bool UE::OpenTrackIO::Cbor::Private::ClearPropertyValue(FProperty * Property,FProperty * Outer,void * Data,int32 ArrayIndex)
```

AST · строки 29–47

```
31 Объявляет — FArrayProperty* ArrayProperty = CastField<FArrayProperty>(Outer);
33 Если (ArrayProperty != nullptr)
35   Если (ArrayProperty->Inner != Property)
37     Возвращает false
40   Объявляет — FScriptArrayHelper ArrayHelper(ArrayProperty, ArrayProperty->template ContainerPtrToValuePtr<void>(Data));
41   Записывает в ArrayIndex значение ArrayHelper.AddValue()
44 Вызывает Property->ClearValue_InContainer(Data, ArrayIndex)
46 Возвращает true
```

<a id="sym-886527"></a>

## UE::OpenTrackIO::Cbor::Private::GetPropertyValuePtr

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/OpenTrackIOCborStructDeserializerBackend.cpp, строка 60 · function

```
void * UE::OpenTrackIO::Cbor::Private::GetPropertyValuePtr(FProperty * Property,FProperty * Outer,void * Data,int32 ArrayIndex)
```

AST · строки 60–83

```
62 Вызывает check(Property)
64 Если (FArrayProperty* ArrayProperty = CastField<FArrayProperty>(Outer))
66   Если (ArrayProperty->Inner != Property)
68     Возвращает nullptr
71   Объявляет — FScriptArrayHelper ArrayHelper(ArrayProperty, ArrayProperty->template ContainerPtrToValuePtr<void>(Data));
72   Объявляет — int32 Index = ArrayHelper.AddValue();
74   Возвращает ArrayHelper.GetRawPtr(Index)
77 Если (ArrayIndex >= Property->ArrayDim)
79   Возвращает nullptr
82 Возвращает Property->template ContainerPtrToValuePtr<void>(Data, ArrayIndex)
```

<a id="sym-886528"></a>

## UE::OpenTrackIO::Cbor::Private::SetPropertyValue

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/OpenTrackIOCborStructDeserializerBackend.cpp, строка 96 · function

```
bool UE::OpenTrackIO::Cbor::Private::SetPropertyValue(PropertyType * Property,FProperty * Outer,void * Data,int32 ArrayIndex,const ValueType & Value)
```

AST · строки 96–105

```
98 Если (void* Ptr = GetPropertyValuePtr(Property, Outer, Data, ArrayIndex))
100   Вызывает Property->SetPropertyValue(Ptr, Value)
101   Возвращает true
104 Возвращает false
```

<a id="sym-886529"></a>

## UE::OpenTrackIO::Cbor::Private::SetNumericPropertyValue

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/OpenTrackIOCborStructDeserializerBackend.cpp, строка 120 · function

```
bool UE::OpenTrackIO::Cbor::Private::SetNumericPropertyValue(FProperty * Property,FProperty * Outer,void * Data,int32 ArrayIndex,T InValue)
```

AST · строки 120–155

```
127 Если (FNumericProperty* NumProp = CastField<FNumericProperty>(Property))
129   Объявляет — void* ValuePtr = GetPropertyValuePtr(Property, Outer, Data, ArrayIndex);
131   Если (!ValuePtr)
133     Возвращает false
136   Если (NumProp->IsFloatingPoint())
138     Вызывает NumProp->SetFloatingPointPropertyValue(ValuePtr, static_cast<double>(InValue))
140   Иначе
142     Если (std::is_signed_v<T>)
144       Вызывает NumProp->SetIntPropertyValue(ValuePtr, static_cast<int64>(InValue))
146     Иначе
148       Вызывает NumProp->SetIntPropertyValue(ValuePtr, static_cast<uint64>(InValue))
151   Возвращает true
154 Возвращает false
```

<a id="sym-886530"></a>

## UE::OpenTrackIO::Cbor::Private::TryReadOurOptionalStruct

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/OpenTrackIOCborStructDeserializerBackend.cpp, строка 161 · function

```
bool UE::OpenTrackIO::Cbor::Private::TryReadOurOptionalStruct(FOpenTrackIOCborStructDeserializerBackend * Backend,const UScriptStruct * OptionalStruct,FStructProperty * StructProp,FProperty * Outer,void * Data,int32 ArrayIndex)
```

AST · строки 161–190

```
169 Объявляет — void* StructData = GetPropertyValuePtr(StructProp, Outer, Data, ArrayIndex);
170 Если (!StructData)
172   Возвращает false
175 Если (FProperty* ValueProp = OptionalStruct->FindPropertyByName(OptionalTypeValueName))
177   Если (!Backend->ReadProperty(ValueProp, StructProp, StructData, /* Inner ArrayIndex */ 0))
179     Возвращает false
182   Если (FBoolProperty* BoolProp = CastField<FBoolProperty>(OptionalStruct->FindPropertyByName(OptionalTypeIsSetName)))
184     Вызывает BoolProp->SetPropertyValue_InContainer(StructData, true)
187   Возвращает true
189 Возвращает false
```

<a id="sym-886531"></a>

## FOpenTrackIOCborStructDeserializerBackend::FOpenTrackIOCborStructDeserializerBackend

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/OpenTrackIOCborStructDeserializerBackend.cpp, строка 194 · function

```
FOpenTrackIOCborStructDeserializerBackend::FOpenTrackIOCborStructDeserializerBackend(FArchive & Archive)
```

AST · строки 194–196

```
195 Инициализирует — : CborReader(&Archive, ECborEndianness::StandardCompliant)
196 Пустое тело функции.
```

<a id="sym-886532"></a>

## FOpenTrackIOCborStructDeserializerBackend::~FOpenTrackIOCborStructDeserializerBackend

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/OpenTrackIOCborStructDeserializerBackend.cpp, строка 198 · prototype

```
FOpenTrackIOCborStructDeserializerBackend::~FOpenTrackIOCborStructDeserializerBackend()
```

Явное объявление · строки 198–198

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-886533"></a>

## FOpenTrackIOCborStructDeserializerBackend::GetCurrentPropertyName

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/OpenTrackIOCborStructDeserializerBackend.cpp, строка 200 · function

```
const FString & FOpenTrackIOCborStructDeserializerBackend::GetCurrentPropertyName() const
```

Границы Ctags · строки 200–203

```
202 Возвращает LastMapKey
```

<a id="sym-886534"></a>

## FOpenTrackIOCborStructDeserializerBackend::GetDebugString

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/OpenTrackIOCborStructDeserializerBackend.cpp, строка 205 · function

```
FString FOpenTrackIOCborStructDeserializerBackend::GetDebugString() const
```

AST с фрагментами · строки 205–209

```
207 Объявляет — FArchive* Ar = const_cast<FArchive*>(CborReader.GetArchive());
208 Возвращает FString::Printf(TEXT("Offset: %" UINT64_FMT), Ar ? Ar->Tell() : 0)
```

<a id="sym-886535"></a>

## FOpenTrackIOCborStructDeserializerBackend::GetLastErrorMessage

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/OpenTrackIOCborStructDeserializerBackend.cpp, строка 211 · function

```
const FString & FOpenTrackIOCborStructDeserializerBackend::GetLastErrorMessage() const
```

Границы Ctags · строки 211–215

```
213 Объявляет — static FString Dummy;
214 Возвращает Dummy
```

<a id="sym-886536"></a>

## UE::OpenTrackIOCborStructDeserializerBackend::Private::ConvertCborTypeToString

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/OpenTrackIOCborStructDeserializerBackend.cpp, строка 220 · function

```
FString UE::OpenTrackIOCborStructDeserializerBackend::Private::ConvertCborTypeToString(ECborCode CborCode)
```

AST · строки 220–243

```
222 Выбор ветви — switch (CborCode)
224   Ветка ECborCode::Uint
225     Возвращает TEXT("Uint")
226   Ветка ECborCode::Int
227     Возвращает TEXT("Int")
228   Ветка ECborCode::ByteString
229     Возвращает TEXT("ByteString")
230   Ветка ECborCode::TextString
231     Возвращает TEXT("TextString")
232   Ветка ECborCode::Array
233     Возвращает TEXT("Array")
234   Ветка ECborCode::Map
235     Возвращает TEXT("Map")
236   Ветка ECborCode::Tag
237     Возвращает TEXT("Tag")
238   Ветка ECborCode::Prim
239     Возвращает TEXT("Prim")
241 Операция — ;
242 Возвращает TEXT("InvalidType")
```

<a id="sym-886537"></a>

## FOpenTrackIOCborStructDeserializerBackend::GetNextToken

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/OpenTrackIOCborStructDeserializerBackend.cpp, строка 247 · function

```
bool FOpenTrackIOCborStructDeserializerBackend::GetNextToken(EStructDeserializerBackendTokens & OutToken)
```

AST · строки 247–340

```
249 Вызывает LastMapKey.Reset()
251 Если (bDeserializingByteArray)
253   Если (DeserializingByteArrayIndex < LastContext.AsByteArray().Num())
255     Записывает в OutToken значение EStructDeserializerBackendTokens::Property
257   Иначе
259     Записывает в bDeserializingByteArray значение false
260     Записывает в OutToken значение EStructDeserializerBackendTokens::ArrayEnd
263   Возвращает true
266 Если (!CborReader.ReadNext(LastContext))
268   Записывает в OutToken значение LastContext.IsError() ? EStructDeserializerBackendTokens::Error : EStructDeserializerBackendTokens::None
269   Возвращает false
272 Если (LastContext.IsBreak())
274   Объявляет — ECborCode ContainerEndType = LastContext.AsBreak();
276   Вызывает check(ContainerEndType == ECborCode::Array || ContainerEndType == ECborCode::Map)
277   Записывает в OutToken значение ContainerEndType == ECborCode::Array ? EStructDeserializerBackendTokens::ArrayEnd : EStructDeserializerBackendTokens::StructureEnd
278   Возвращает true
282 Если (CborReader.GetContext().MajorType() == ECborCode::Map && (CborReader.GetContext().AsLength() & 1))
287   Если (LastContext.MajorType() == ECborCode::TextString)
289     Записывает в LastMapKey значение LastContext.AsString()
292     Если (!CborReader.ReadNext(LastContext))
294       Записывает в OutToken значение LastContext.IsError() ? EStructDeserializerBackendTokens::Error : EStructDeserializerBackendTokens::None
295       Возвращает false
298   Иначе
300     Записывает в OutToken значение EStructDeserializerBackendTokens::Error
301     Объявляет — FString CborMajorTypeAsString = UE::OpenTrackIOCborStructDeserializerBackend::Private::ConvertCborTypeToString(LastContext.MajorType());
302     Объявляет — uint8 CborMajorTypeAsInt = static_cast<uint8>(LastContext.MajorType());
303     Вызывает UE_LOGF(LogSerialization, Error, "Encountered invalided context while parsing CBOR map. Expected a string type but got code %d (%ls)", CborMajorTypeAsInt, *CborMajorTypeAsString)
304     Возвращает false
308 Выбор ветви — switch (LastContext.MajorType())
310   Ветка ECborCode::Array
311     Записывает в OutToken значение EStructDeserializerBackendTokens::ArrayStart
312     Выходит из ближайшего цикла или switch — break;
314   Ветка ECborCode::Map
315     Записывает в OutToken значение EStructDeserializerBackendTokens::StructureStart
316     Выходит из ближайшего цикла или switch — break;
318   Ветка ECborCode::ByteString
319     Записывает в OutToken значение EStructDeserializerBackendTokens::ArrayStart
320     Записывает в DeserializingByteArrayIndex значение 0
321     Записывает в bDeserializingByteArray значение true
322     Выходит из ближайшего цикла или switch — break;
324   Ветка ECborCode::Int
326   Ветка ECborCode::Uint
328   Ветка ECborCode::TextString
330   Ветка ECborCode::Prim
331     Записывает в OutToken значение EStructDeserializerBackendTokens::Property
332     Выходит из ближайшего цикла или switch — break;
334   Ветка default
336     Возвращает false
339 Возвращает true
```

<a id="sym-886538"></a>

## FOpenTrackIOCborStructDeserializerBackend::ReadProperty

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/OpenTrackIOCborStructDeserializerBackend.cpp, строка 342 · function

```
bool FOpenTrackIOCborStructDeserializerBackend::ReadProperty(FProperty * Property,FProperty * Outer,void * Data,int32 ArrayIndex)
```

AST с фрагментами · строки 342–610

```
347 Если (FStructProperty* StructProp = CastField<FStructProperty>(Property))
349   Объявляет — const UScriptStruct* UDStruct = StructProp->Struct;
351   Если (UE::OpenTrackIO::IsOpenTrackIOOptionalType(UDStruct))
353     Возвращает UE::OpenTrackIO::Cbor::Private::TryReadOurOptionalStruct(this, UDStruct, StructProp, Outer, Data, ArrayIndex)
358 Если (FOptionalProperty* OptionalProperty = CastField<FOptionalProperty>(Property))
360   Объявляет — void* ValuePtr = UE::OpenTrackIO::Cbor::Private::GetPropertyValuePtr(OptionalProperty, Outer, Data, ArrayIndex);
362   Если (!ValuePtr)
364     Возвращает false
369   Объявляет — void* InnerData = OptionalProperty->MarkSetAndGetInitializedValuePointerToReplace(ValuePtr);
371   Если (!InnerData)
373     Возвращает false
378   Объявляет — FProperty* ValueProp = OptionalProperty->GetValueProperty();
380   Если (!ValueProp)
382     Возвращает false
386   Объявляет — const bool bInnerPropertyWasSet = ReadProperty(ValueProp, Property, InnerData, ArrayIndex);
389   Если (!bInnerPropertyWasSet)
391     Вызывает OptionalProperty->MarkUnset(ValuePtr)
394   Возвращает bInnerPropertyWasSet
397 Выбор ветви — switch (LastContext.MajorType())
400   Ветка ECborCode::Uint
402     Объявляет — const bool bWasSet = UE::OpenTrackIO::Cbor::Private::SetNumericPropertyValue(Property, Outer, Data, ArrayIndex, LastContext.AsUInt());
404     Если (!bWasSet)
406       Вызывает UE_LOG(LogLiveLinkOpenTrackIO, Verbose, TEXT("Unsigned integer field %s with value '%" UINT64_FMT "' is not supported in FProperty type %s (%s)"), *Property->GetFName().ToString(), LastContext.AsUInt(), *Property->GetClass()->GetName(), *GetDebugString())
410     Возвращает bWasSet
414   Ветка ECborCode::Int
416     Объявляет — const bool bWasSet = UE::OpenTrackIO::Cbor::Private::SetNumericPropertyValue(Property, Outer, Data, ArrayIndex, LastContext.AsInt());
418     Если (!bWasSet)
420       Вызывает UE_LOG(LogLiveLinkOpenTrackIO, Verbose, TEXT("Integer field %s with value '%" UINT64_FMT "' is not supported in FProperty type %s (%s)"), *Property->GetFName().ToString(), LastContext.AsUInt(), *Property->GetClass()->GetName(), *GetDebugString())
424     Возвращает bWasSet
428   Ветка ECborCode::TextString
430     Если (FAnsiStrProperty* AnsiStrProperty = CastField<FAnsiStrProperty>(Property))
432       Возвращает UE::OpenTrackIO::Cbor::Private::SetPropertyValue(AnsiStrProperty, Outer, Data, ArrayIndex, LastContext.AsAnsiString())
435     Если (FUtf8StrProperty* Utf8StrProperty = CastField<FUtf8StrProperty>(Property))
437       Возвращает UE::OpenTrackIO::Cbor::Private::SetPropertyValue(Utf8StrProperty, Outer, Data, ArrayIndex, LastContext.AsUtf8String())
440     Объявляет — const FString StringValue = LastContext.AsString();
442     Если (FStrProperty* StrProperty = CastField<FStrProperty>(Property))
444       Возвращает UE::OpenTrackIO::Cbor::Private::SetPropertyValue(StrProperty, Outer, Data, ArrayIndex, StringValue)
447     Если (FNameProperty* NameProperty = CastField<FNameProperty>(Property))
449       Возвращает UE::OpenTrackIO::Cbor::Private::SetPropertyValue(NameProperty, Outer, Data, ArrayIndex, FName(*StringValue))
452     Если (FTextProperty* TextProperty = CastField<FTextProperty>(Property))
454       Объявляет — FText TextValue;
455       Если (!FTextStringHelper::ReadFromBuffer(*StringValue, TextValue))
457         Записывает в TextValue значение FText::FromString(StringValue)
459       Возвращает UE::OpenTrackIO::Cbor::Private::SetPropertyValue(TextProperty, Outer, Data, ArrayIndex, TextValue)
462     Если (FByteProperty* ByteProperty = CastField<FByteProperty>(Property))
464       Если (!ByteProperty->Enum)
466         Возвращает false
469       Объявляет — int64 Value = ByteProperty->Enum->GetValueByName(*StringValue);
470       Если (Value == INDEX_NONE)
472         Возвращает false
475       Возвращает UE::OpenTrackIO::Cbor::Private::SetPropertyValue(ByteProperty, Outer, Data, ArrayIndex, (uint8)Value)
478     Если (FEnumProperty* EnumProperty = CastField<FEnumProperty>(Property))
480       Объявляет — int64 Value = EnumProperty->GetEnum()->GetValueByName(*StringValue);
481       Если (Value == INDEX_NONE)
483         Возвращает false
486       Если (void* ElementPtr = UE::OpenTrackIO::Cbor::Private::GetPropertyValuePtr(EnumProperty, Outer, Data, ArrayIndex))
488         Вызывает EnumProperty->GetUnderlyingProperty()->SetIntPropertyValue(ElementPtr, Value)
489         Возвращает true
492       Возвращает false
495     Если (FClassProperty* ClassProperty = CastField<FClassProperty>(Property))
497       Возвращает UE::OpenTrackIO::Cbor::Private::SetPropertyValue(ClassProperty, Outer, Data, ArrayIndex, LoadObject<UClass>(NULL, *StringValue, NULL, LOAD_NoWarn))
500     Если (FSoftClassProperty* SoftClassProperty = CastField<FSoftClassProperty>(Property))
502       Возвращает UE::OpenTrackIO::Cbor::Private::SetPropertyValue(SoftClassProperty, Outer, Data, ArrayIndex, FSoftObjectPtr(FSoftObjectPath(StringValue)))
505     Если (FObjectProperty* ObjectProperty = CastField<FObjectProperty>(Property))
507       Возвращает UE::OpenTrackIO::Cbor::Private::SetPropertyValue(ObjectProperty, Outer, Data, ArrayIndex, StaticFindObject(ObjectProperty->PropertyClass, nullptr, *StringValue))
510     Если (FWeakObjectProperty* WeakObjectProperty = CastField<FWeakObjectProperty>(Property))
512       Возвращает UE::OpenTrackIO::Cbor::Private::SetPropertyValue(WeakObjectProperty, Outer, Data, ArrayIndex, FWeakObjectPtr(StaticFindObject(WeakObjectProperty->PropertyClass, nullptr, *StringValue)))
515     Если (FSoftObjectProperty* SoftObjectProperty = CastField<FSoftObjectProperty>(Property))
517       Возвращает UE::OpenTrackIO::Cbor::Private::SetPropertyValue(SoftObjectProperty, Outer, Data, ArrayIndex, FSoftObjectPtr(FSoftObjectPath(StringValue)))
520     Вызывает UE_LOGF(LogLiveLinkOpenTrackIO, Verbose, "String field %ls with value '%ls' is not supported in FProperty type %ls (%ls)", *Property->GetFName().ToString(), *StringValue, *Property->GetClass()->GetName(), *GetDebugString())
522     Возвращает false
526   Ветка ECborCode::ByteString
528     Вызывает check(bDeserializingByteArray)
531     Объявляет — TArrayView<const uint8> DeserializedByteArray = LastContext.AsByteArray();
532     Вызывает check(DeserializingByteArrayIndex < DeserializedByteArray.Num())
533     Объявляет — uint8 ByteValue = DeserializedByteArray[DeserializingByteArrayIndex++];
535     Если (FByteProperty* ByteProperty = CastField<FByteProperty>(Property))
537       Возвращает UE::OpenTrackIO::Cbor::Private::SetPropertyValue(ByteProperty, Outer, Data, ArrayIndex, ByteValue)
539     Иначе
539       Если (FInt8Property* Int8Property = CastField<FInt8Property>(Property))
541         Возвращает UE::OpenTrackIO::Cbor::Private::SetPropertyValue(Int8Property, Outer, Data, ArrayIndex, (int8)ByteValue)
544     Вызывает UE_LOGF(LogLiveLinkOpenTrackIO, Verbose, "Error while deserializing field %ls. Unexpected UProperty type %ls. Expected a UByteProperty/UInt8Property to deserialize a TArray<uint8>/TArray<int8>", *Property->GetFName().ToString(), *Property->GetClass()->GetName())
545     Возвращает false
549   Ветка ECborCode::Prim
551     Выбор ветви — switch (LastContext.AdditionalValue())
554       Ветка ECborCode::True
556       Ветка ECborCode::False
558         Объявляет — const FCoreTexts& CoreTexts = FCoreTexts::Get();
560         Если (FBoolProperty* BoolProperty = CastField<FBoolProperty>(Property))
562           Возвращает UE::OpenTrackIO::Cbor::Private::SetPropertyValue(BoolProperty, Outer, Data, ArrayIndex, LastContext.AsBool())
564         Вызывает UE_LOGF(LogLiveLinkOpenTrackIO, Verbose, "Boolean field %ls with value '%ls' is not supported in FProperty type %ls (%ls)", *Property->GetFName().ToString(), LastContext.AsBool() ? *(CoreTexts.True.ToString()) : *(CoreTexts.False.ToString()), *Property->GetClass()->GetName(), *GetDebugString())
565         Возвращает false
569       Ветка ECborCode::Null
571         Возвращает UE::OpenTrackIO::Cbor::Private::ClearPropertyValue(Property, Outer, Data, ArrayIndex)
575       Ветка ECborCode::Value_4Bytes
577         Объявляет — const bool bWasSet = UE::OpenTrackIO::Cbor::Private::SetNumericPropertyValue(Property, Outer, Data, ArrayIndex, LastContext.AsFloat());
579         Если (!bWasSet)
581           Вызывает UE_LOGF(LogLiveLinkOpenTrackIO, Verbose, "Float field %ls with value '%f' is not supported in FProperty type %ls (%ls)", *Property->GetFName().ToString(), LastContext.AsFloat(), *Property->GetClass()->GetName(), *GetDebugString())
585         Возвращает bWasSet
589       Ветка ECborCode::Value_8Bytes
591         Объявляет — const bool bWasSet = UE::OpenTrackIO::Cbor::Private::SetNumericPropertyValue(Property, Outer, Data, ArrayIndex, LastContext.AsDouble());
593         Если (!bWasSet)
595           Вызывает UE_LOGF(LogLiveLinkOpenTrackIO, Verbose, "Double field %ls with value '%f' is not supported in FProperty type %ls (%ls)", *Property->GetFName().ToString(), LastContext.AsFloat(), *Property->GetClass()->GetName(), *GetDebugString())
599         Возвращает bWasSet
602       Ветка default
603         Вызывает UE_LOGF(LogLiveLinkOpenTrackIO, Verbose, "Unsupported primitive type for %ls with value '%f' in FProperty type %ls (%ls)", *Property->GetFName().ToString(), LastContext.AsDouble(), *Property->GetClass()->GetName(), *GetDebugString())
604         Возвращает false
609 Возвращает true
```

<a id="sym-886539"></a>

## FOpenTrackIOCborStructDeserializerBackend::ReadPODArray

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/OpenTrackIOCborStructDeserializerBackend.cpp, строка 612 · function

```
bool FOpenTrackIOCborStructDeserializerBackend::ReadPODArray(FArrayProperty * ArrayProperty,void * Data)
```

AST · строки 612–630

```
615 Если (bDeserializingByteArray && (CastField<FByteProperty>(ArrayProperty->Inner) || CastField<FInt8Property>(ArrayProperty->Inner)))
618   Объявляет — FScriptArrayHelper ArrayHelper(ArrayProperty, ArrayProperty->template ContainerPtrToValuePtr<void>(Data));
619   Объявляет — TArrayView<const uint8> DeserializedByteArray = LastContext.AsByteArray();
620   Если (DeserializedByteArray.Num())
622     Вызывает ArrayHelper.AddUninitializedValues(DeserializedByteArray.Num())
623     Объявляет — void* ArrayStart = ArrayHelper.GetRawPtr();
624     Вызывает FMemory::Memcpy(ArrayStart, DeserializedByteArray.GetData(), DeserializedByteArray.Num())
626   Записывает в bDeserializingByteArray значение false
627   Возвращает true
629 Возвращает false
```

<a id="sym-886540"></a>

## FOpenTrackIOCborStructDeserializerBackend::SkipArray

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/OpenTrackIOCborStructDeserializerBackend.cpp, строка 632 · function

```
void FOpenTrackIOCborStructDeserializerBackend::SkipArray()
```

AST · строки 632–643

```
634 Если (bDeserializingByteArray)
636   Вызывает check(DeserializingByteArrayIndex == 0)
637   Записывает в bDeserializingByteArray значение false
639 Иначе
641   Вызывает CborReader.SkipContainer(ECborCode::Array)
```

<a id="sym-886541"></a>

## FOpenTrackIOCborStructDeserializerBackend::SkipStructure

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/OpenTrackIOCborStructDeserializerBackend.cpp, строка 645 · function

```
void FOpenTrackIOCborStructDeserializerBackend::SkipStructure()
```

Передаёт управление CborReader.SkipContainer с аргументами ECborCode::Map. Сам вызов записан как отдельная инструкция.

AST · строки 645–648

```
647 Вызывает CborReader.SkipContainer(ECborCode::Map)
```

<a id="sym-886542"></a>

## FOpenTrackIOCborStructDeserializerBackend::FOpenTrackIOCborStructDeserializerBackend

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/OpenTrackIOCborStructDeserializerBackend.h, строка 29 · prototype

```
FOpenTrackIOCborStructDeserializerBackend::FOpenTrackIOCborStructDeserializerBackend(FArchive & Archive)
```

[Разбор связанной реализации](symbols-0887.md#sym-886531)

Комментарий исходника

```
Creates and initializes a new instance.

@param Archive The archive to deserialize from.
```

<a id="sym-886543"></a>

## FOpenTrackIOCborStructDeserializerBackend::~FOpenTrackIOCborStructDeserializerBackend

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/OpenTrackIOCborStructDeserializerBackend.h, строка 30 · prototype

```
FOpenTrackIOCborStructDeserializerBackend::~FOpenTrackIOCborStructDeserializerBackend()
```

[Разбор связанной реализации](symbols-0887.md#sym-886532)

<a id="sym-886544"></a>

## FOpenTrackIOCborStructDeserializerBackend::GetCurrentPropertyName

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/OpenTrackIOCborStructDeserializerBackend.h, строка 35 · prototype

```
const FString & FOpenTrackIOCborStructDeserializerBackend::GetCurrentPropertyName() const
```

[Разбор связанной реализации](symbols-0887.md#sym-886533)

Комментарий исходника

```
IStructDeserializerBackend interface
```

<a id="sym-886545"></a>

## FOpenTrackIOCborStructDeserializerBackend::GetDebugString

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/OpenTrackIOCborStructDeserializerBackend.h, строка 36 · prototype

```
FString FOpenTrackIOCborStructDeserializerBackend::GetDebugString() const
```

[Разбор связанной реализации](symbols-0887.md#sym-886534)

<a id="sym-886546"></a>

## FOpenTrackIOCborStructDeserializerBackend::GetLastErrorMessage

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/OpenTrackIOCborStructDeserializerBackend.h, строка 37 · prototype

```
const FString & FOpenTrackIOCborStructDeserializerBackend::GetLastErrorMessage() const
```

[Разбор связанной реализации](symbols-0887.md#sym-886535)

<a id="sym-886547"></a>

## FOpenTrackIOCborStructDeserializerBackend::GetNextToken

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/OpenTrackIOCborStructDeserializerBackend.h, строка 38 · prototype

```
bool FOpenTrackIOCborStructDeserializerBackend::GetNextToken(EStructDeserializerBackendTokens & OutToken)
```

[Разбор связанной реализации](symbols-0887.md#sym-886537)

<a id="sym-886548"></a>

## FOpenTrackIOCborStructDeserializerBackend::ReadProperty

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/OpenTrackIOCborStructDeserializerBackend.h, строка 39 · prototype

```
bool FOpenTrackIOCborStructDeserializerBackend::ReadProperty(FProperty * Property,FProperty * Outer,void * Data,int32 ArrayIndex)
```

[Разбор связанной реализации](symbols-0887.md#sym-886538)

<a id="sym-886549"></a>

## FOpenTrackIOCborStructDeserializerBackend::ReadPODArray

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/OpenTrackIOCborStructDeserializerBackend.h, строка 40 · prototype

```
bool FOpenTrackIOCborStructDeserializerBackend::ReadPODArray(FArrayProperty * ArrayProperty,void * Data)
```

[Разбор связанной реализации](symbols-0887.md#sym-886539)

<a id="sym-886550"></a>

## FOpenTrackIOCborStructDeserializerBackend::SkipArray

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/OpenTrackIOCborStructDeserializerBackend.h, строка 41 · prototype

```
void FOpenTrackIOCborStructDeserializerBackend::SkipArray()
```

[Разбор связанной реализации](symbols-0887.md#sym-886540)

<a id="sym-886551"></a>

## FOpenTrackIOCborStructDeserializerBackend::SkipStructure

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/OpenTrackIOCborStructDeserializerBackend.h, строка 42 · prototype

```
void FOpenTrackIOCborStructDeserializerBackend::SkipStructure()
```

[Разбор связанной реализации](symbols-0887.md#sym-886541)

<a id="sym-886552"></a>

## SLiveLinkOpenTrackIOSourceFactory::Construct

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/SLiveLinkOpenTrackIOSourceFactory.cpp, строка 16 · function

```
void SLiveLinkOpenTrackIOSourceFactory::Construct(const FArguments & Args)
```

AST · строки 16–50

```
18 Ветка препроцессора — #if WITH_EDITOR
19   Записывает в OnConnectionSettingsAccepted значение Args._OnConnectionSettingsAccepted
21   Объявляет — FStructureDetailsViewArgs StructureViewArgs;
22   Объявляет — FDetailsViewArgs DetailArgs;
23   Записывает в DetailArgs.bAllowSearch значение false
24   Записывает в DetailArgs.bShowScrollBar значение false
26   Объявляет — FPropertyEditorModule& PropertyEditor = FModuleManager::Get().LoadModuleChecked<FPropertyEditorModule>(TEXT("PropertyEditor"));
28   Записывает в StructOnScope значение MakeShared<FStructOnScope>(FLiveLinkOpenTrackIOConnectionSettings::StaticStruct())
29   Вызывает CastChecked<UScriptStruct>(StructOnScope->GetStruct())->CopyScriptStruct(StructOnScope->GetStructMemory(), &ConnectionSettings)
30   Записывает в StructureDetailsView значение PropertyEditor.CreateStructureDetailView(DetailArgs, StructureViewArgs, StructOnScope)
32   Операция — ChildSlot [ SNew(SVerticalBox) +SVerticalBox::Slot() .FillHeight(1.f) [ StructureDetailsView->GetWidget().ToSharedRef() ] + SVerticalBox::Slot() .HAlign(HAlign_Right) .AutoHeight() [ SNew(SButton) .OnClicked(this, &SLiveLinkOpenTrackIOSourceFactory::OnSettingsAccepted) .Text(LOCTEXT("AddSource", "Add")) ] ]
```

<a id="sym-886553"></a>

## SLiveLinkOpenTrackIOSourceFactory::OnSettingsAccepted

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/SLiveLinkOpenTrackIOSourceFactory.cpp, строка 52 · function

```
FReply SLiveLinkOpenTrackIOSourceFactory::OnSettingsAccepted()
```

AST · строки 52–60

```
54 Ветка препроцессора — #if WITH_EDITOR
55   Вызывает CastChecked<UScriptStruct>(StructOnScope->GetStruct())->CopyScriptStruct(&ConnectionSettings, StructOnScope->GetStructMemory())
56   Вызывает OnConnectionSettingsAccepted.ExecuteIfBound(ConnectionSettings)
59 Возвращает FReply::Handled()
```

<a id="sym-886554"></a>

## DECLARE_DELEGATE_OneParam

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/SLiveLinkOpenTrackIOSourceFactory.h, строка 17 · prototype

```
DECLARE_DELEGATE_OneParam(FOnLiveLinkOpenTrackIOConnectionSettingsAccepted,FLiveLinkOpenTrackIOConnectionSettings)
```

Явное объявление · строки 17–17

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnLiveLinkOpenTrackIOConnectionSettingsAccepted,FLiveLinkOpenTrackIOConnectionSettings). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-886555"></a>

## SLiveLinkOpenTrackIOSourceFactory::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/SLiveLinkOpenTrackIOSourceFactory.h, строка 21 · function

```
SLiveLinkOpenTrackIOSourceFactory::SLATE_BEGIN_ARGS(SLiveLinkOpenTrackIOSourceFactory)
```

AST · строки 21–22

```
22 Пустое тело функции.
```

<a id="sym-886556"></a>

## SLiveLinkOpenTrackIOSourceFactory::SLATE_EVENT

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/SLiveLinkOpenTrackIOSourceFactory.h, строка 23 · prototype

```
SLiveLinkOpenTrackIOSourceFactory::SLATE_EVENT(FOnLiveLinkOpenTrackIOConnectionSettingsAccepted,OnConnectionSettingsAccepted)
```

[Одноимённые определения макроса](macros.md#macro-1810)

<a id="sym-886557"></a>

## SLiveLinkOpenTrackIOSourceFactory::OnSettingsAccepted

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/SLiveLinkOpenTrackIOSourceFactory.h, строка 37 · prototype

```
FReply SLiveLinkOpenTrackIOSourceFactory::OnSettingsAccepted()
```

[Разбор связанной реализации](symbols-0887.md#sym-886553)

<a id="sym-886558"></a>

## UE::OpenTrackIO::Tests::GetSampleFile

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/Tests/OpenTrackIOTestHelpers.cpp, строка 12 · function

```
FString UE::OpenTrackIO::Tests::GetSampleFile(const FString & InName)
```

AST · строки 12–22

```
14 Объявляет — TSharedPtr<IPlugin> Plugin = IPluginManager::Get().FindPlugin(UE_PLUGIN_NAME);
15 Вызывает check(Plugin.IsValid())
17 Объявляет — FString FilePath = FPaths::Combine(Plugin->GetBaseDir(), TEXT("Source"), TEXT("LiveLinkOpenTrackIO"), TEXT("Private"), TEXT("Tests"), TEXT("Samples"), InName);
20 Вызывает ensure(FPaths::FileExists(FilePath))
21 Возвращает FilePath
```

<a id="sym-886559"></a>

## UE::OpenTrackIO::Tests::GetSampleFile

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/Tests/OpenTrackIOTestHelpers.h, строка 9 · prototype

```
FString UE::OpenTrackIO::Tests::GetSampleFile(const FString & InName)
```

[Разбор связанной реализации](symbols-0887.md#sym-886558)

<a id="sym-886560"></a>

## UE::OpenTrackIO::Tests::END_DEFINE_SPEC

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/Tests/OpenTrackReaderTests.spec.cpp, строка 29 · function

```
UE::OpenTrackIO::Tests::END_DEFINE_SPEC(FOpenTrackIOReaderTests)
```

Границы Ctags · строки 29–76

```
33 Объявляет — using namespace UE::OpenTrackIO::Tests;
35 Вызывает BeforeEach([this] { // Nothing right now. })
38 Вызывает Describe("CanonicalCases", [this] { It("Parses JSON", [this] { for (const FString& TestName : Tests) { FString JsonTestName = TestName + TEXT(".json"); FString FullPath = GetSampleFile(TestName + TEXT(".json")); FString JsonBlob; if (TestTrue("Parsed JSON -> " + JsonTestName, FFileHelper::LoadFileToString(JsonBlob, *FullPath))) { TOptional<FLiveLinkOpenTrackIOData> Data = UE::OpenTrackIO::Private::ParseJsonBlob(JsonBlob); TestTrue(JsonTestName + " JSON should be successful.", Data.IsSet()); } } }); It("Fails with invalid JSON", [this] { FString InvalidJson = TEXT("{\"not opentrack\" : {}}"); TOptional<FLiveLinkOpenTrackIOData> Data = UE::OpenTrackIO::Private::ParseJsonBlob(InvalidJson); TestTrue("Should have failed with bogus data", !Data.IsSet()); }); It("Parses CBOR", [this] { for (const FString& TestName : Tests) { FString CborTestName = TestName + TEXT(".cbor"); FString FullPath = GetSampleFile(TestName + TEXT(".cbor")); TArray<uint8> BinaryBlob; if (TestTrue("Parsed CBOR -> " + CborTestName, FFileHelper::LoadFileToArray(BinaryBlob, *FullPath))) { TOptional<FLiveLinkOpenTrackIOData> Data = UE::OpenTrackIO::Private::ParseCborBlob(BinaryBlob); TestTrue(CborTestName + " CBOR should be successful.", Data.IsSet()); } } }); })
```

<a id="sym-886561"></a>

## UE::OpenTrackIO::Tests::END_DEFINE_SPEC::__anonca14280e0102

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/Tests/OpenTrackReaderTests.spec.cpp, строка 35 · function

```
UE::OpenTrackIO::Tests::END_DEFINE_SPEC::__anonca14280e0102
```

Лямбда AST · строки 35–37

```
35 Захват лямбды — [this]
35 Пустое тело функции.
```

<a id="sym-886562"></a>

## UE::OpenTrackIO::Tests::END_DEFINE_SPEC::__anonca14280e0202

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/Tests/OpenTrackReaderTests.spec.cpp, строка 38 · function

```
UE::OpenTrackIO::Tests::END_DEFINE_SPEC::__anonca14280e0202
```

Лямбда AST · строки 38–75

```
38 Захват лямбды — [this]
39 Вызывает It("Parses JSON", [this] { for (const FString& TestName : Tests) { FString JsonTestName = TestName + TEXT(".json"); FString FullPath = GetSampleFile(TestName + TEXT(".json")); FString JsonBlob; if (TestTrue("Parsed JSON -> " + JsonTestName, FFileHelper::LoadFileToString(JsonBlob, *FullPath))) { TOptional<FLiveLinkOpenTrackIOData> Data = UE::OpenTrackIO::Private::ParseJsonBlob(JsonBlob); TestTrue(JsonTestName + " JSON should be successful.", Data.IsSet()); } } })
54 Вызывает It("Fails with invalid JSON", [this] { FString InvalidJson = TEXT("{\"not opentrack\" : {}}"); TOptional<FLiveLinkOpenTrackIOData> Data = UE::OpenTrackIO::Private::ParseJsonBlob(InvalidJson); TestTrue("Should have failed with bogus data", !Data.IsSet()); })
61 Вызывает It("Parses CBOR", [this] { for (const FString& TestName : Tests) { FString CborTestName = TestName + TEXT(".cbor"); FString FullPath = GetSampleFile(TestName + TEXT(".cbor")); TArray<uint8> BinaryBlob; if (TestTrue("Parsed CBOR -> " + CborTestName, FFileHelper::LoadFileToArray(BinaryBlob, *FullPath))) { TOptional<FLiveLinkOpenTrackIOData> Data = UE::OpenTrackIO::Private::ParseCborBlob(BinaryBlob); TestTrue(CborTestName + " CBOR should be successful.", Data.IsSet()); } } })
```

<a id="sym-886563"></a>

## UE::OpenTrackIO::Tests::END_DEFINE_SPEC::__anonca14280e0202::__anonca14280e0302

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/Tests/OpenTrackReaderTests.spec.cpp, строка 39 · function

```
UE::OpenTrackIO::Tests::END_DEFINE_SPEC::__anonca14280e0202::__anonca14280e0302
```

Лямбда AST · строки 39–52

```
39 Захват лямбды — [this]
40 Перебор — for (const FString& TestName : Tests)
42   Объявляет — FString JsonTestName = TestName + TEXT(".json");
43   Объявляет — FString FullPath = GetSampleFile(TestName + TEXT(".json"));
45   Объявляет — FString JsonBlob;
46   Если (TestTrue("Parsed JSON -> " + JsonTestName, FFileHelper::LoadFileToString(JsonBlob, *FullPath)))
48     Объявляет — TOptional<FLiveLinkOpenTrackIOData> Data = UE::OpenTrackIO::Private::ParseJsonBlob(JsonBlob);
49     Вызывает TestTrue(JsonTestName + " JSON should be successful.", Data.IsSet())
```

<a id="sym-886564"></a>

## UE::OpenTrackIO::Tests::END_DEFINE_SPEC::__anonca14280e0202::__anonca14280e0402

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/Tests/OpenTrackReaderTests.spec.cpp, строка 54 · function

```
UE::OpenTrackIO::Tests::END_DEFINE_SPEC::__anonca14280e0202::__anonca14280e0402
```

Лямбда AST · строки 54–59

```
54 Захват лямбды — [this]
55 Объявляет — FString InvalidJson = TEXT("{\"not opentrack\" : {}}");
56 Объявляет — TOptional<FLiveLinkOpenTrackIOData> Data = UE::OpenTrackIO::Private::ParseJsonBlob(InvalidJson);
58 Вызывает TestTrue("Should have failed with bogus data", !Data.IsSet())
```

<a id="sym-886565"></a>

## UE::OpenTrackIO::Tests::END_DEFINE_SPEC::__anonca14280e0202::__anonca14280e0502

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Private/Tests/OpenTrackReaderTests.spec.cpp, строка 61 · function

```
UE::OpenTrackIO::Tests::END_DEFINE_SPEC::__anonca14280e0202::__anonca14280e0502
```

Лямбда AST · строки 61–74

```
61 Захват лямбды — [this]
62 Перебор — for (const FString& TestName : Tests)
64   Объявляет — FString CborTestName = TestName + TEXT(".cbor");
65   Объявляет — FString FullPath = GetSampleFile(TestName + TEXT(".cbor"));
67   Объявляет — TArray<uint8> BinaryBlob;
68   Если (TestTrue("Parsed CBOR -> " + CborTestName, FFileHelper::LoadFileToArray(BinaryBlob, *FullPath)))
70     Объявляет — TOptional<FLiveLinkOpenTrackIOData> Data = UE::OpenTrackIO::Private::ParseCborBlob(BinaryBlob);
71     Вызывает TestTrue(CborTestName + " CBOR should be successful.", Data.IsSet())
```

<a id="sym-886566"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Public/LiveLinkOpenTrackIO.h, строка 8 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogLiveLinkOpenTrackIO,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-886567"></a>

## FLiveLinkOpenTrackIOModule::Get

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Public/LiveLinkOpenTrackIO.h, строка 17 · function

```
FLiveLinkOpenTrackIOModule & FLiveLinkOpenTrackIOModule::Get()
```

Границы Ctags · строки 17–20

```
19 Возвращает FModuleManager::Get().LoadModuleChecked<FLiveLinkOpenTrackIOModule>(TEXT("LiveLinkOpenTrackIO"))
```

<a id="sym-886568"></a>

## FLiveLinkOpenTrackIOModule::StartupModule

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Public/LiveLinkOpenTrackIO.h, строка 23 · prototype

```
void FLiveLinkOpenTrackIOModule::StartupModule()
```

[Разбор связанной реализации](symbols-0887.md#sym-886280)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-886569"></a>

## FLiveLinkOpenTrackIOModule::ShutdownModule

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Public/LiveLinkOpenTrackIO.h, строка 24 · prototype

```
void FLiveLinkOpenTrackIOModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0887.md#sym-886281)

<a id="sym-886570"></a>

## ULiveLinkOpenTrackIOSourceSettings::ShouldExtractTransformSubjects

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Public/LiveLinkOpenTrackIOSourceSettings.h, строка 58 · function

```
bool ULiveLinkOpenTrackIOSourceSettings::ShouldExtractTransformSubjects() const
```

Результат определяет оператор != для левого операнда SubjectsPerTransform и правого операнда ELiveLinkOpenTrackIOTransformSubjects::NoTransformSubjects.

AST · строки 58–61

```
60 Возвращает SubjectsPerTransform != ELiveLinkOpenTrackIOTransformSubjects::NoTransformSubjects
```

<a id="sym-886571"></a>

## ULiveLinkOpenTrackIOSourceSettings::ShouldApplyXformToCamera

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/Public/LiveLinkOpenTrackIOSourceSettings.h, строка 63 · function

```
bool ULiveLinkOpenTrackIOSourceSettings::ShouldApplyXformToCamera() const
```

Результат определяет оператор != для левого операнда SubjectsPerTransform и правого операнда ELiveLinkOpenTrackIOTransformSubjects::EnableTransformSubjectsNoCameraXForm.

AST · строки 63–66

```
65 Возвращает SubjectsPerTransform != ELiveLinkOpenTrackIOTransformSubjects::EnableTransformSubjectsNoCameraXForm
```

<a id="sym-886572"></a>

## ULiveLinkPrestonMDRSourceFactory::GetSourceDisplayName

Plugins/VirtualProduction/LiveLinkPrestonMDR/Source/LiveLinkPrestonMDR/Private/LiveLinkPrestonMDRFactory.cpp, строка 11 · function

```
FText ULiveLinkPrestonMDRSourceFactory::GetSourceDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "SourceDisplayName", "PrestonMDR". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 11–14

```
13 Возвращает LOCTEXT("SourceDisplayName", "PrestonMDR")
```

<a id="sym-886573"></a>

## ULiveLinkPrestonMDRSourceFactory::GetSourceTooltip

Plugins/VirtualProduction/LiveLinkPrestonMDR/Source/LiveLinkPrestonMDR/Private/LiveLinkPrestonMDRFactory.cpp, строка 16 · function

```
FText ULiveLinkPrestonMDRSourceFactory::GetSourceTooltip() const
```

Возвращает результат LOCTEXT с аргументами "SourceTooltip", "Creates a connection to a Preston MDR motor driver". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 16–19

```
18 Возвращает LOCTEXT("SourceTooltip", "Creates a connection to a Preston MDR motor driver")
```

<a id="sym-886574"></a>

## ULiveLinkPrestonMDRSourceFactory::BuildCreationPanel

Plugins/VirtualProduction/LiveLinkPrestonMDR/Source/LiveLinkPrestonMDR/Private/LiveLinkPrestonMDRFactory.cpp, строка 21 · function

```
TSharedPtr<SWidget> ULiveLinkPrestonMDRSourceFactory::BuildCreationPanel(FOnLiveLinkSourceCreated InOnLiveLinkSourceCreated) const
```

AST · строки 21–28

```
23 Если (OnBuildCreationPanel.IsBound())
25   Возвращает OnBuildCreationPanel.Execute(this, InOnLiveLinkSourceCreated)
27 Возвращает TSharedPtr<SWidget>()
```

<a id="sym-886575"></a>

## ULiveLinkPrestonMDRSourceFactory::CreateSource

Plugins/VirtualProduction/LiveLinkPrestonMDR/Source/LiveLinkPrestonMDR/Private/LiveLinkPrestonMDRFactory.cpp, строка 30 · function

```
TSharedPtr<ILiveLinkSource> ULiveLinkPrestonMDRSourceFactory::CreateSource(const FString & ConnectionString) const
```

AST · строки 30–38

```
32 Объявляет — FLiveLinkPrestonMDRConnectionSettings Settings;
33 Если (!ConnectionString.IsEmpty())
35   Вызывает FLiveLinkPrestonMDRConnectionSettings::StaticStruct()->ImportText(*ConnectionString, &Settings, nullptr, EPropertyPortFlags::PPF_None, nullptr, FLiveLinkPrestonMDRConnectionSettings::StaticStruct()->GetName(), true)
37 Возвращает MakeShared<FLiveLinkPrestonMDRSource>(Settings)
```

<a id="sym-886576"></a>

## ULiveLinkPrestonMDRSourceFactory::CreateConnectionString

Plugins/VirtualProduction/LiveLinkPrestonMDR/Source/LiveLinkPrestonMDR/Private/LiveLinkPrestonMDRFactory.cpp, строка 40 · function

```
FString ULiveLinkPrestonMDRSourceFactory::CreateConnectionString(const FLiveLinkPrestonMDRConnectionSettings & Settings)
```

AST · строки 40–45

```
42 Объявляет — FString ConnectionString;
43 Вызывает FLiveLinkPrestonMDRConnectionSettings::StaticStruct()->ExportText(ConnectionString, &Settings, nullptr, nullptr, EPropertyPortFlags::PPF_None, nullptr, true)
44 Возвращает ConnectionString
```

<a id="sym-886577"></a>

## ULiveLinkPrestonMDRRole::GetStaticDataStruct

Plugins/VirtualProduction/LiveLinkPrestonMDR/Source/LiveLinkPrestonMDR/Private/LiveLinkPrestonMDRRole.cpp, строка 8 · function

```
UScriptStruct * ULiveLinkPrestonMDRRole::GetStaticDataStruct() const
```

Возвращает результат FLiveLinkPrestonMDRStaticData::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 8–11

```
10 Возвращает FLiveLinkPrestonMDRStaticData::StaticStruct()
```

<a id="sym-886578"></a>

## ULiveLinkPrestonMDRRole::GetFrameDataStruct

Plugins/VirtualProduction/LiveLinkPrestonMDR/Source/LiveLinkPrestonMDR/Private/LiveLinkPrestonMDRRole.cpp, строка 13 · function

```
UScriptStruct * ULiveLinkPrestonMDRRole::GetFrameDataStruct() const
```

Возвращает результат FLiveLinkPrestonMDRFrameData::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 13–16

```
15 Возвращает FLiveLinkPrestonMDRFrameData::StaticStruct()
```

<a id="sym-886579"></a>

## ULiveLinkPrestonMDRRole::GetBlueprintDataStruct

Plugins/VirtualProduction/LiveLinkPrestonMDR/Source/LiveLinkPrestonMDR/Private/LiveLinkPrestonMDRRole.cpp, строка 18 · function

```
UScriptStruct * ULiveLinkPrestonMDRRole::GetBlueprintDataStruct() const
```

Возвращает результат FLiveLinkPrestonMDRBlueprintData::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–21

```
20 Возвращает FLiveLinkPrestonMDRBlueprintData::StaticStruct()
```

<a id="sym-886580"></a>

## ULiveLinkPrestonMDRRole::InitializeBlueprintData

Plugins/VirtualProduction/LiveLinkPrestonMDR/Source/LiveLinkPrestonMDR/Private/LiveLinkPrestonMDRRole.cpp, строка 23 · function

```
bool ULiveLinkPrestonMDRRole::InitializeBlueprintData(const FLiveLinkSubjectFrameData & InSourceData,FLiveLinkBlueprintDataStruct & OutBlueprintData) const
```

AST · строки 23–38

```
25 Объявляет — bool bSuccess = false;
27 Объявляет — FLiveLinkPrestonMDRBlueprintData* BlueprintData = OutBlueprintData.Cast<FLiveLinkPrestonMDRBlueprintData>();
28 Объявляет — const FLiveLinkPrestonMDRStaticData* StaticData = InSourceData.StaticData.Cast<FLiveLinkPrestonMDRStaticData>();
29 Объявляет — const FLiveLinkPrestonMDRFrameData* FrameData = InSourceData.FrameData.Cast<FLiveLinkPrestonMDRFrameData>();
30 Если (BlueprintData && StaticData && FrameData)
32   Вызывает GetStaticDataStruct()->CopyScriptStruct(&BlueprintData->StaticData, StaticData)
33   Вызывает GetFrameDataStruct()->CopyScriptStruct(&BlueprintData->FrameData, FrameData)
34   Записывает в bSuccess значение true
37 Возвращает bSuccess
```

<a id="sym-886581"></a>

## ULiveLinkPrestonMDRRole::GetDisplayName

Plugins/VirtualProduction/LiveLinkPrestonMDR/Source/LiveLinkPrestonMDR/Private/LiveLinkPrestonMDRRole.cpp, строка 40 · function

```
FText ULiveLinkPrestonMDRRole::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "Preston MDR Role", "Preston MDR". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–43

```
42 Возвращает LOCTEXT("Preston MDR Role", "Preston MDR")
```

<a id="sym-886582"></a>

## ULiveLinkPrestonMDRRole::GetStaticDataStruct

Plugins/VirtualProduction/LiveLinkPrestonMDR/Source/LiveLinkPrestonMDR/Private/LiveLinkPrestonMDRRole.h, строка 19 · prototype

```
UScriptStruct * ULiveLinkPrestonMDRRole::GetStaticDataStruct() const
```

[Разбор связанной реализации](symbols-0887.md#sym-886577)

Комментарий исходника

```
~ Begin ULiveLinkRole interface
```

<a id="sym-886583"></a>

## ULiveLinkPrestonMDRRole::GetFrameDataStruct

Plugins/VirtualProduction/LiveLinkPrestonMDR/Source/LiveLinkPrestonMDR/Private/LiveLinkPrestonMDRRole.h, строка 20 · prototype

```
UScriptStruct * ULiveLinkPrestonMDRRole::GetFrameDataStruct() const
```

[Разбор связанной реализации](symbols-0887.md#sym-886578)

<a id="sym-886584"></a>

## ULiveLinkPrestonMDRRole::GetBlueprintDataStruct

Plugins/VirtualProduction/LiveLinkPrestonMDR/Source/LiveLinkPrestonMDR/Private/LiveLinkPrestonMDRRole.h, строка 21 · prototype

```
UScriptStruct * ULiveLinkPrestonMDRRole::GetBlueprintDataStruct() const
```

[Разбор связанной реализации](symbols-0887.md#sym-886579)

<a id="sym-886585"></a>

## ULiveLinkPrestonMDRRole::InitializeBlueprintData

Plugins/VirtualProduction/LiveLinkPrestonMDR/Source/LiveLinkPrestonMDR/Private/LiveLinkPrestonMDRRole.h, строка 23 · prototype

```
bool ULiveLinkPrestonMDRRole::InitializeBlueprintData(const FLiveLinkSubjectFrameData & InSourceData,FLiveLinkBlueprintDataStruct & OutBlueprintData) const
```

[Разбор связанной реализации](symbols-0887.md#sym-886580)

<a id="sym-886586"></a>

## ULiveLinkPrestonMDRRole::GetDisplayName

Plugins/VirtualProduction/LiveLinkPrestonMDR/Source/LiveLinkPrestonMDR/Private/LiveLinkPrestonMDRRole.h, строка 25 · prototype

```
FText ULiveLinkPrestonMDRRole::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0887.md#sym-886581)

<a id="sym-886587"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/VirtualProduction/LiveLinkPrestonMDR/Source/LiveLinkPrestonMDR/Private/LiveLinkPrestonMDRSource.cpp, строка 16 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogLiveLinkPrestonMDRSource,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-886588"></a>

## FLiveLinkPrestonMDRSource::FLiveLinkPrestonMDRSource

Plugins/VirtualProduction/LiveLinkPrestonMDR/Source/LiveLinkPrestonMDR/Private/LiveLinkPrestonMDRSource.cpp, строка 18 · function

```
FLiveLinkPrestonMDRSource::FLiveLinkPrestonMDRSource(FLiveLinkPrestonMDRConnectionSettings InConnectionSettings)
```

AST · строки 18–26

```
19 Инициализирует — : SocketSubsystem(ISocketSubsystem::Get(PLATFORM_SOCKETSUBSYSTEM)) , ConnectionSettings(MoveTemp(InConnectionSettings)) , LastTimeDataReceived(0.0) , MessageThreadShutdownTime(0.0) , SourceStatus(EPrestonSourceStatus::NotConnected)
25 Записывает в SourceMachineName значение FText::Format(LOCTEXT("PrestonMDRMachineName", "{0}:{1}"), FText::FromString(ConnectionSettings.IPAddress), FText::AsNumber(ConnectionSettings.PortNumber, &FNumberFormattingOptions::DefaultNoGrouping()))
```

<a id="sym-886589"></a>

## FLiveLinkPrestonMDRSource::~FLiveLinkPrestonMDRSource

Plugins/VirtualProduction/LiveLinkPrestonMDR/Source/LiveLinkPrestonMDR/Private/LiveLinkPrestonMDRSource.cpp, строка 28 · function

```
FLiveLinkPrestonMDRSource::~FLiveLinkPrestonMDRSource()
```

AST · строки 28–35

```
30 Объявляет — bool bIsReadyToShutdown = false;
31 Цикл с условием — while (!bIsReadyToShutdown)
33   Записывает в bIsReadyToShutdown значение ShutdownMessageThreadAndSocket()
```

<a id="sym-886590"></a>

## FLiveLinkPrestonMDRSource::ReceiveClient

Plugins/VirtualProduction/LiveLinkPrestonMDR/Source/LiveLinkPrestonMDR/Private/LiveLinkPrestonMDRSource.cpp, строка 37 · function

```
void FLiveLinkPrestonMDRSource::ReceiveClient(ILiveLinkClient * InClient,FGuid InSourceGuid)
```

AST · строки 37–43

```
39 Записывает в Client значение InClient
40 Записывает в SubjectKey значение FLiveLinkSubjectKey(InSourceGuid, ConnectionSettings.SubjectName)
42 Вызывает OpenConnection()
```

<a id="sym-886591"></a>

## FLiveLinkPrestonMDRSource::InitializeSettings

Plugins/VirtualProduction/LiveLinkPrestonMDR/Source/LiveLinkPrestonMDR/Private/LiveLinkPrestonMDRSource.cpp, строка 45 · function

```
void FLiveLinkPrestonMDRSource::InitializeSettings(ULiveLinkSourceSettings * Settings)
```

AST · строки 45–62

```
47 Вызывает ILiveLinkSource::InitializeSettings(Settings)
49 Если (ULiveLinkPrestonMDRSourceSettings* MDRSettings = Cast<ULiveLinkPrestonMDRSourceSettings>(Settings))
51   Записывает в SavedSourceSettings значение MDRSettings
53   Если (MessageThread)
55     Вызывает MessageThread->SetIncomingDataMode_GameThread(SavedSourceSettings->IncomingDataMode)
58 Иначе
60   Вызывает UE_LOGF(LogLiveLinkPrestonMDRSource, Warning, "Preston MDR Source coming from Preset is outdated. Consider recreating a Preston MDR Source. Configure it and resave as preset")
```

<a id="sym-886592"></a>

## FLiveLinkPrestonMDRSource::OnSettingsChanged

Plugins/VirtualProduction/LiveLinkPrestonMDR/Source/LiveLinkPrestonMDR/Private/LiveLinkPrestonMDRSource.cpp, строка 64 · function

```
void FLiveLinkPrestonMDRSource::OnSettingsChanged(ULiveLinkSourceSettings * Settings,const FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 64–123

```
66 Вызывает ILiveLinkSource::OnSettingsChanged(Settings, PropertyChangedEvent)
68 Объявляет — const FProperty* const MemberProperty = PropertyChangedEvent.MemberProperty;
69 Объявляет — const FProperty* const Property = PropertyChangedEvent.Property;
70 Если (Property && MemberProperty && (PropertyChangedEvent.ChangeType != EPropertyChangeType::Interactive))
72   Если (SavedSourceSettings != nullptr)
74     Объявляет — const FName PropertyName = Property->GetFName();
75     Объявляет — const FName MemberPropertyName = MemberProperty->GetFName();
77     Если (PropertyName == GET_MEMBER_NAME_CHECKED(ULiveLinkPrestonMDRSourceSettings, IncomingDataMode))
79       Если (MessageThread)
81         Вызывает MessageThread->SetIncomingDataMode_GameThread(SavedSourceSettings->IncomingDataMode)
84     Иначе
84       Если (MemberPropertyName == GET_MEMBER_NAME_CHECKED(ULiveLinkPrestonMDRSourceSettings, FocusEncoderRange))
86         Если (PropertyName == GET_MEMBER_NAME_CHECKED(FEncoderRange, Min))
88           Записывает в SavedSourceSettings->FocusEncoderRange.Min значение FMath::Clamp(SavedSourceSettings->FocusEncoderRange.Min, (uint16)0, SavedSourceSettings->FocusEncoderRange.Max)
90         Иначе
90           Если (PropertyName == GET_MEMBER_NAME_CHECKED(FEncoderRange, Max))
92             Записывает в SavedSourceSettings->FocusEncoderRange.Max значение FMath::Clamp(SavedSourceSettings->FocusEncoderRange.Max, SavedSourceSettings->FocusEncoderRange.Min, (uint16)0xFFFF)
95       Иначе
95         Если (MemberPropertyName == GET_MEMBER_NAME_CHECKED(ULiveLinkPrestonMDRSourceSettings, IrisEncoderRange))
97           Если (PropertyName == GET_MEMBER_NAME_CHECKED(FEncoderRange, Min))
99             Записывает в SavedSourceSettings->IrisEncoderRange.Min значение FMath::Clamp(SavedSourceSettings->IrisEncoderRange.Min, (uint16)0, SavedSourceSettings->IrisEncoderRange.Max)
101           Иначе
101             Если (PropertyName == GET_MEMBER_NAME_CHECKED(FEncoderRange, Max))
103               Записывает в SavedSourceSettings->IrisEncoderRange.Max значение FMath::Clamp(SavedSourceSettings->IrisEncoderRange.Max, SavedSourceSettings->IrisEncoderRange.Min, (uint16)0xFFFF)
106         Иначе
106           Если (MemberPropertyName == GET_MEMBER_NAME_CHECKED(ULiveLinkPrestonMDRSourceSettings, ZoomEncoderRange))
108             Если (PropertyName == GET_MEMBER_NAME_CHECKED(FEncoderRange, Min))
110               Записывает в SavedSourceSettings->ZoomEncoderRange.Min значение FMath::Clamp(SavedSourceSettings->ZoomEncoderRange.Min, (uint16)0, SavedSourceSettings->ZoomEncoderRange.Max)
112             Иначе
112               Если (PropertyName == GET_MEMBER_NAME_CHECKED(FEncoderRange, Max))
114                 Записывает в SavedSourceSettings->ZoomEncoderRange.Max значение FMath::Clamp(SavedSourceSettings->ZoomEncoderRange.Max, SavedSourceSettings->ZoomEncoderRange.Min, (uint16)0xFFFF)
118   Иначе
120     Вызывает UE_LOGF(LogLiveLinkPrestonMDRSource, Warning, "Preston MDR Source coming from Preset is outdated. Consider recreating a Preston MDR Source. Configure it and resave as preset")
```

<a id="sym-886593"></a>

## FLiveLinkPrestonMDRSource::IsSourceStillValid

Plugins/VirtualProduction/LiveLinkPrestonMDR/Source/LiveLinkPrestonMDR/Private/LiveLinkPrestonMDRSource.cpp, строка 125 · function

```
bool FLiveLinkPrestonMDRSource::IsSourceStillValid() const
```

AST · строки 125–128

```
127 Возвращает (SourceStatus == EPrestonSourceStatus::ConnectedActive || SourceStatus == EPrestonSourceStatus::ConnectedIdle)
```

<a id="sym-886594"></a>

## FLiveLinkPrestonMDRSource::RequestSourceShutdown

Plugins/VirtualProduction/LiveLinkPrestonMDR/Source/LiveLinkPrestonMDR/Private/LiveLinkPrestonMDRSource.cpp, строка 130 · function

```
bool FLiveLinkPrestonMDRSource::RequestSourceShutdown()
```

AST · строки 130–138

```
133 Объявляет — FScopeLock Lock(&PrestonSourceCriticalSection);
134 Записывает в SourceStatus значение EPrestonSourceStatus::ShuttingDown
137 Возвращает ShutdownMessageThreadAndSocket()
```

<a id="sym-886595"></a>

## FLiveLinkPrestonMDRSource::ShutdownMessageThreadAndSocket

Plugins/VirtualProduction/LiveLinkPrestonMDR/Source/LiveLinkPrestonMDR/Private/LiveLinkPrestonMDRSource.cpp, строка 140 · function

```
bool FLiveLinkPrestonMDRSource::ShutdownMessageThreadAndSocket()
```

AST · строки 140–177

```
142 Если (MessageThread.IsValid())
145   Если (MessageThread->IsThreadRunning())
147     Записывает в MessageThreadShutdownTime значение FPlatformTime::Seconds()
148     Вызывает MessageThread->Stop()
151   Если ((FPlatformTime::Seconds() - MessageThreadShutdownTime) > MessageThreadShutdownTimeout)
153     Вызывает MessageThread->ForceKill()
157   Если (!MessageThread->IsFinished())
159     Возвращает false
162   Вызывает MessageThread.Reset()
165 Если (Socket)
167   Если (!Socket->Close())
169     Вызывает UE_LOGF(LogLiveLinkPrestonMDRSource, Warning, "Preston MDR Source socket failed to close.")
172   Вызывает SocketSubsystem->DestroySocket(Socket)
173   Записывает в Socket значение nullptr
176 Возвращает true
```

<a id="sym-886596"></a>

## FLiveLinkPrestonMDRSource::GetSourceType

Plugins/VirtualProduction/LiveLinkPrestonMDR/Source/LiveLinkPrestonMDR/Private/LiveLinkPrestonMDRSource.cpp, строка 179 · function

```
FText FLiveLinkPrestonMDRSource::GetSourceType() const
```

Возвращает результат LOCTEXT с аргументами "PrestonMDRSourceType", "PrestonMDR". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 179–182

```
181 Возвращает LOCTEXT("PrestonMDRSourceType", "PrestonMDR")
```

<a id="sym-886597"></a>

## FLiveLinkPrestonMDRSource::Update

Plugins/VirtualProduction/LiveLinkPrestonMDR/Source/LiveLinkPrestonMDR/Private/LiveLinkPrestonMDRSource.cpp, строка 184 · function

```
void FLiveLinkPrestonMDRSource::Update()
```

AST · строки 184–202

```
186 Если (SourceStatus == EPrestonSourceStatus::ConnectedActive && (FPlatformTime::Seconds() - LastTimeDataReceived > DataReceivedTimeout))
189   Объявляет — FScopeLock Lock(&PrestonSourceCriticalSection);
190   Записывает в SourceStatus значение EPrestonSourceStatus::ConnectedIdle
193 Иначе
193   Если (SourceStatus == EPrestonSourceStatus::ConnectionLost)
196     Если (ShutdownMessageThreadAndSocket())
198       Записывает в SourceStatus значение EPrestonSourceStatus::NotConnected
199       Вызывает OpenConnection()
```

<a id="sym-886598"></a>

## FLiveLinkPrestonMDRSource::GetSourceStatus

Plugins/VirtualProduction/LiveLinkPrestonMDR/Source/LiveLinkPrestonMDR/Private/LiveLinkPrestonMDRSource.cpp, строка 204 · function

```
FText FLiveLinkPrestonMDRSource::GetSourceStatus() const
```

AST · строки 204–241

```
206 Выбор ветви — switch (SourceStatus)
208   Ветка EPrestonSourceStatus::NotConnected
210     Возвращает LOCTEXT("NotConnectedStatus", "Not Connected")
212   Ветка EPrestonSourceStatus::WaitingToConnect
214     Возвращает LOCTEXT("WaitingToConnectStatus", "Waiting To Connect...")
216   Ветка EPrestonSourceStatus::ConnectedActive
218     Возвращает LOCTEXT("ConnectedActiveStatus", "Active")
220   Ветка EPrestonSourceStatus::ConnectedIdle
222     Возвращает LOCTEXT("ConnectedIdleStatus", "Idle")
224   Ветка EPrestonSourceStatus::ConnectionFailed
226     Возвращает LOCTEXT("ConnectionFailedStatus", "Failed To Connect")
228   Ветка EPrestonSourceStatus::ConnectionLost
230     Возвращает LOCTEXT("ConnectionLostStatus", "Connection Lost")
232   Ветка EPrestonSourceStatus::ShuttingDown
234     Возвращает LOCTEXT("ShuttingDownStatus", "Shutting Down...")
236   Ветка default
238     Возвращает LOCTEXT("UnknownStatus", "Unknown")
```

<a id="sym-886599"></a>

## FLiveLinkPrestonMDRSource::OpenConnection

Plugins/VirtualProduction/LiveLinkPrestonMDR/Source/LiveLinkPrestonMDR/Private/LiveLinkPrestonMDRSource.cpp, строка 243 · function

```
void FLiveLinkPrestonMDRSource::OpenConnection()
```

AST · строки 243–289

```
246 Записывает в Socket значение SocketSubsystem->CreateSocket(NAME_Stream, TEXT("Preston MDR Socket"), FNetworkProtocolTypes::IPv4)
247 Вызывает Socket->SetNonBlocking(true)
248 Вызывает Socket->SetNoDelay(true)
249 Вызывает Socket->SetRecvErr(true)
251 Объявляет — FIPv4Address IPAddr;
252 Если (!FIPv4Address::Parse(ConnectionSettings.IPAddress, IPAddr))
254   Записывает в SourceStatus значение EPrestonSourceStatus::ConnectionFailed
255   Вызывает UE_LOGF(LogLiveLinkPrestonMDRSource, Error, "Ill-formed IP Address")
256   Завершает вызов без значения
259 Объявляет — FIPv4Endpoint Endpoint = FIPv4Endpoint(IPAddr, ConnectionSettings.PortNumber);
260 Объявляет — TSharedRef<FInternetAddr> Addr = Endpoint.ToInternetAddr();
262 Вызывает UE_LOGF(LogLiveLinkPrestonMDRSource, VeryVerbose, "Connecting to the MDR server at %ls", *Endpoint.ToString())
264 Если (!Socket->Connect(*Addr))
266   Записывает в SourceStatus значение EPrestonSourceStatus::ConnectionFailed
267   Вызывает UE_LOGF(LogLiveLinkPrestonMDRSource, Error, "Could not connect to the MDR server at %ls", *Endpoint.ToString())
268   Завершает вызов без значения
271 Если (Socket->GetConnectionState() == ESocketConnectionState::SCS_ConnectionError)
273   Записывает в SourceStatus значение EPrestonSourceStatus::ConnectionFailed
274   Вызывает UE_LOGF(LogLiveLinkPrestonMDRSource, Error, "Could not connect to the MDR server at %ls", *Endpoint.ToString())
275   Завершает вызов без значения
279 Записывает в SourceStatus значение EPrestonSourceStatus::WaitingToConnect
281 Записывает в MessageThread значение MakeUnique<FPrestonMDRMessageThread>(Socket)
283 Вызывает MessageThread->OnFrameDataReady().BindRaw(this, &FLiveLinkPrestonMDRSource::OnFrameDataReady)
284 Вызывает MessageThread->OnStatusChanged().BindRaw(this, &FLiveLinkPrestonMDRSource::OnStatusChanged)
285 Вызывает MessageThread->OnConnectionLost().BindRaw(this, &FLiveLinkPrestonMDRSource::OnConnectionLost)
286 Вызывает MessageThread->OnConnectionFailed().BindRaw(this, &FLiveLinkPrestonMDRSource::OnConnectionFailed)
288 Вызывает MessageThread->Start()
```

<a id="sym-886600"></a>

## FLiveLinkPrestonMDRSource::OnConnectionLost

Plugins/VirtualProduction/LiveLinkPrestonMDR/Source/LiveLinkPrestonMDR/Private/LiveLinkPrestonMDRSource.cpp, строка 291 · function

```
void FLiveLinkPrestonMDRSource::OnConnectionLost()
```

AST · строки 291–299

```
294 Объявляет — FScopeLock Lock(&PrestonSourceCriticalSection);
295 Записывает в SourceStatus значение EPrestonSourceStatus::ConnectionLost
298 Вызывает UE_LOGF(LogLiveLinkPrestonMDRSource, Error, "Connection to the MDR device was lost")
```

<a id="sym-886601"></a>

## FLiveLinkPrestonMDRSource::OnConnectionFailed

Plugins/VirtualProduction/LiveLinkPrestonMDR/Source/LiveLinkPrestonMDR/Private/LiveLinkPrestonMDRSource.cpp, строка 301 · function

```
void FLiveLinkPrestonMDRSource::OnConnectionFailed()
```

AST · строки 301–309

```
304 Объявляет — FScopeLock Lock(&PrestonSourceCriticalSection);
305 Записывает в SourceStatus значение EPrestonSourceStatus::ConnectionFailed
308 Вызывает UE_LOGF(LogLiveLinkPrestonMDRSource, Error, "Could not connect to the MDR server at %ls:%d", *ConnectionSettings.IPAddress, ConnectionSettings.PortNumber)
```

<a id="sym-886602"></a>

## FLiveLinkPrestonMDRSource::OnStatusChanged

Plugins/VirtualProduction/LiveLinkPrestonMDR/Source/LiveLinkPrestonMDR/Private/LiveLinkPrestonMDRSource.cpp, строка 311 · function

```
void FLiveLinkPrestonMDRSource::OnStatusChanged(FMDR3Status InStatus)
```

AST · строки 311–315

```
313 Записывает в LatestMDRStatus значение InStatus
314 Вызывает UpdateStaticData()
```

<a id="sym-886603"></a>

## FLiveLinkPrestonMDRSource::UpdateStaticData

Plugins/VirtualProduction/LiveLinkPrestonMDR/Source/LiveLinkPrestonMDR/Private/LiveLinkPrestonMDRSource.cpp, строка 317 · function

```
void FLiveLinkPrestonMDRSource::UpdateStaticData()
```

AST · строки 317–331

```
319 Объявляет — FLiveLinkStaticDataStruct PrestonMDRStaticDataStruct(FLiveLinkPrestonMDRStaticData::StaticStruct());
320 Объявляет — FLiveLinkPrestonMDRStaticData* PrestonMDRStaticData = PrestonMDRStaticDataStruct.Cast<FLiveLinkPrestonMDRStaticData>();
322 Записывает в PrestonMDRStaticData->bIsFocalLengthSupported значение LatestMDRStatus.bIsZoomMotorSet
323 Записывает в PrestonMDRStaticData->bIsApertureSupported значение LatestMDRStatus.bIsIrisMotorSet
324 Записывает в PrestonMDRStaticData->bIsFocusDistanceSupported значение LatestMDRStatus.bIsFocusMotorSet
326 Записывает в PrestonMDRStaticData->bIsFieldOfViewSupported значение false
327 Записывает в PrestonMDRStaticData->bIsAspectRatioSupported значение false
328 Записывает в PrestonMDRStaticData->bIsProjectionModeSupported значение false
330 Вызывает Client->PushSubjectStaticData_AnyThread(SubjectKey, ULiveLinkPrestonMDRRole::StaticClass(), MoveTemp(PrestonMDRStaticDataStruct))
```

<a id="sym-886604"></a>

## FLiveLinkPrestonMDRSource::OnFrameDataReady

Plugins/VirtualProduction/LiveLinkPrestonMDR/Source/LiveLinkPrestonMDR/Private/LiveLinkPrestonMDRSource.cpp, строка 333 · function

```
void FLiveLinkPrestonMDRSource::OnFrameDataReady(FLensDataPacket InData)
```

AST · строки 333–374

```
336 Объявляет — FScopeLock Lock(&PrestonSourceCriticalSection);
337 Записывает в SourceStatus значение EPrestonSourceStatus::ConnectedActive
340 Объявляет — FLiveLinkFrameDataStruct LensFrameDataStruct(FLiveLinkPrestonMDRFrameData::StaticStruct());
341 Объявляет — FLiveLinkPrestonMDRFrameData* LensFrameData = LensFrameDataStruct.Cast<FLiveLinkPrestonMDRFrameData>();
343 Записывает в LastTimeDataReceived значение FPlatformTime::Seconds()
344 Записывает в LensFrameData->WorldTime значение LastTimeDataReceived.load()
345 Записывает в LensFrameData->MetaData.SceneTime значение InData.FrameTime
347 Если (SavedSourceSettings->IncomingDataMode == EFIZDataMode::CalibratedData)
349   Записывает в LensFrameData->RawFocusEncoderValue значение 0
350   Записывает в LensFrameData->RawIrisEncoderValue значение 0
351   Записывает в LensFrameData->RawZoomEncoderValue значение 0
353   Записывает в LensFrameData->FocusDistance значение InData.Focus
354   Записывает в LensFrameData->Aperture значение InData.Iris
355   Записывает в LensFrameData->FocalLength значение InData.Zoom
357 Иначе
359   Записывает в LensFrameData->RawFocusEncoderValue значение InData.Focus
360   Записывает в LensFrameData->RawIrisEncoderValue значение InData.Iris
361   Записывает в LensFrameData->RawZoomEncoderValue значение InData.Zoom
363   Объявляет — const uint16 FocusDelta = SavedSourceSettings->FocusEncoderRange.Max - SavedSourceSettings->FocusEncoderRange.Min;
364   Записывает в LensFrameData->FocusDistance значение (FocusDelta != 0) ? FMath::Clamp((InData.Focus - SavedSourceSettings->FocusEncoderRange.Min) / (float)FocusDelta, 0.0f, 1.0f) : 0.0f
366   Объявляет — const uint16 IrisDelta = SavedSourceSettings->IrisEncoderRange.Max - SavedSourceSettings->IrisEncoderRange.Min;
367   Записывает в LensFrameData->Aperture значение (IrisDelta != 0) ? FMath::Clamp((InData.Iris - SavedSourceSettings->IrisEncoderRange.Min) / (float)IrisDelta, 0.0f, 1.0f) : 0.0f
369   Объявляет — const uint16 ZoomDelta = SavedSourceSettings->ZoomEncoderRange.Max - SavedSourceSettings->ZoomEncoderRange.Min;
370   Записывает в LensFrameData->FocalLength значение (ZoomDelta != 0) ? FMath::Clamp((InData.Zoom - SavedSourceSettings->ZoomEncoderRange.Min) / (float)ZoomDelta, 0.0f, 1.0f) : 0.0f
373 Вызывает Client->PushSubjectFrameData_AnyThread(SubjectKey, MoveTemp(LensFrameDataStruct))
```

<a id="sym-886605"></a>

## FLiveLinkPrestonMDRSource::FLiveLinkPrestonMDRSource

Plugins/VirtualProduction/LiveLinkPrestonMDR/Source/LiveLinkPrestonMDR/Private/LiveLinkPrestonMDRSource.h, строка 31 · prototype

```
FLiveLinkPrestonMDRSource::FLiveLinkPrestonMDRSource(FLiveLinkPrestonMDRConnectionSettings ConnectionSettings)
```

[Разбор связанной реализации](symbols-0887.md#sym-886588)

<a id="sym-886606"></a>

## FLiveLinkPrestonMDRSource::~FLiveLinkPrestonMDRSource

Plugins/VirtualProduction/LiveLinkPrestonMDR/Source/LiveLinkPrestonMDR/Private/LiveLinkPrestonMDRSource.h, строка 32 · prototype

```
FLiveLinkPrestonMDRSource::~FLiveLinkPrestonMDRSource()
```

[Разбор связанной реализации](symbols-0887.md#sym-886589)

<a id="sym-886607"></a>

## FLiveLinkPrestonMDRSource::ReceiveClient

Plugins/VirtualProduction/LiveLinkPrestonMDR/Source/LiveLinkPrestonMDR/Private/LiveLinkPrestonMDRSource.h, строка 35 · prototype

```
void FLiveLinkPrestonMDRSource::ReceiveClient(ILiveLinkClient * InClient,FGuid InSourceGuid)
```

[Разбор связанной реализации](symbols-0887.md#sym-886590)

Комментарий исходника

```
Begin ILiveLinkSource Implementation
```

<a id="sym-886608"></a>

## FLiveLinkPrestonMDRSource::Update

Plugins/VirtualProduction/LiveLinkPrestonMDR/Source/LiveLinkPrestonMDR/Private/LiveLinkPrestonMDRSource.h, строка 36 · prototype

```
void FLiveLinkPrestonMDRSource::Update()
```

[Разбор связанной реализации](symbols-0887.md#sym-886597)

<a id="sym-886609"></a>

## FLiveLinkPrestonMDRSource::IsSourceStillValid

Plugins/VirtualProduction/LiveLinkPrestonMDR/Source/LiveLinkPrestonMDR/Private/LiveLinkPrestonMDRSource.h, строка 37 · prototype

```
bool FLiveLinkPrestonMDRSource::IsSourceStillValid() const
```

[Разбор связанной реализации](symbols-0887.md#sym-886593)

<a id="sym-886610"></a>

## FLiveLinkPrestonMDRSource::RequestSourceShutdown

Plugins/VirtualProduction/LiveLinkPrestonMDR/Source/LiveLinkPrestonMDR/Private/LiveLinkPrestonMDRSource.h, строка 39 · prototype

```
bool FLiveLinkPrestonMDRSource::RequestSourceShutdown()
```

[Разбор связанной реализации](symbols-0887.md#sym-886594)

<a id="sym-886611"></a>

## FLiveLinkPrestonMDRSource::GetSourceType

Plugins/VirtualProduction/LiveLinkPrestonMDR/Source/LiveLinkPrestonMDR/Private/LiveLinkPrestonMDRSource.h, строка 41 · prototype

```
FText FLiveLinkPrestonMDRSource::GetSourceType() const
```

[Разбор связанной реализации](symbols-0887.md#sym-886596)

<a id="sym-886612"></a>

## FLiveLinkPrestonMDRSource::GetSourceMachineName

Plugins/VirtualProduction/LiveLinkPrestonMDR/Source/LiveLinkPrestonMDR/Private/LiveLinkPrestonMDRSource.h, строка 42 · function

```
FText FLiveLinkPrestonMDRSource::GetSourceMachineName() const
```

AST · строки 42–42

```
42 Возвращает SourceMachineName
```

<a id="sym-886613"></a>

## FLiveLinkPrestonMDRSource::GetSourceStatus

Plugins/VirtualProduction/LiveLinkPrestonMDR/Source/LiveLinkPrestonMDR/Private/LiveLinkPrestonMDRSource.h, строка 43 · prototype

```
FText FLiveLinkPrestonMDRSource::GetSourceStatus() const
```

[Разбор связанной реализации](symbols-0887.md#sym-886598)

<a id="sym-886614"></a>

## FLiveLinkPrestonMDRSource::GetSettingsClass

Plugins/VirtualProduction/LiveLinkPrestonMDR/Source/LiveLinkPrestonMDR/Private/LiveLinkPrestonMDRSource.h, строка 45 · function

```
TSubclassOf<ULiveLinkSourceSettings> FLiveLinkPrestonMDRSource::GetSettingsClass() const
```

Возвращает результат ULiveLinkPrestonMDRSourceSettings::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–45

```
45 Возвращает ULiveLinkPrestonMDRSourceSettings::StaticClass()
```

<a id="sym-886615"></a>

## FLiveLinkPrestonMDRSource::InitializeSettings

Plugins/VirtualProduction/LiveLinkPrestonMDR/Source/LiveLinkPrestonMDR/Private/LiveLinkPrestonMDRSource.h, строка 47 · prototype

```
void FLiveLinkPrestonMDRSource::InitializeSettings(ULiveLinkSourceSettings * Settings)
```

[Разбор связанной реализации](symbols-0887.md#sym-886591)

<a id="sym-886616"></a>

## FLiveLinkPrestonMDRSource::OnSettingsChanged

Plugins/VirtualProduction/LiveLinkPrestonMDR/Source/LiveLinkPrestonMDR/Private/LiveLinkPrestonMDRSource.h, строка 48 · prototype

```
void FLiveLinkPrestonMDRSource::OnSettingsChanged(ULiveLinkSourceSettings * Settings,const FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0887.md#sym-886592)

<a id="sym-886617"></a>

## FLiveLinkPrestonMDRSource::OpenConnection

Plugins/VirtualProduction/LiveLinkPrestonMDR/Source/LiveLinkPrestonMDR/Private/LiveLinkPrestonMDRSource.h, строка 52 · prototype

```
void FLiveLinkPrestonMDRSource::OpenConnection()
```

[Разбор связанной реализации](symbols-0887.md#sym-886599)

<a id="sym-886618"></a>

## FLiveLinkPrestonMDRSource::OnFrameDataReady

Plugins/VirtualProduction/LiveLinkPrestonMDR/Source/LiveLinkPrestonMDR/Private/LiveLinkPrestonMDRSource.h, строка 53 · prototype

```
void FLiveLinkPrestonMDRSource::OnFrameDataReady(FLensDataPacket InData)
```

[Разбор связанной реализации](symbols-0887.md#sym-886604)

<a id="sym-886619"></a>

## FLiveLinkPrestonMDRSource::OnStatusChanged

Plugins/VirtualProduction/LiveLinkPrestonMDR/Source/LiveLinkPrestonMDR/Private/LiveLinkPrestonMDRSource.h, строка 54 · prototype

```
void FLiveLinkPrestonMDRSource::OnStatusChanged(FMDR3Status InStatus)
```

[Разбор связанной реализации](symbols-0887.md#sym-886602)

<a id="sym-886620"></a>

## FLiveLinkPrestonMDRSource::OnConnectionLost

Plugins/VirtualProduction/LiveLinkPrestonMDR/Source/LiveLinkPrestonMDR/Private/LiveLinkPrestonMDRSource.h, строка 55 · prototype

```
void FLiveLinkPrestonMDRSource::OnConnectionLost()
```

[Разбор связанной реализации](symbols-0887.md#sym-886600)

<a id="sym-886621"></a>

## FLiveLinkPrestonMDRSource::OnConnectionFailed

Plugins/VirtualProduction/LiveLinkPrestonMDR/Source/LiveLinkPrestonMDR/Private/LiveLinkPrestonMDRSource.h, строка 56 · prototype

```
void FLiveLinkPrestonMDRSource::OnConnectionFailed()
```

[Разбор связанной реализации](symbols-0887.md#sym-886601)

<a id="sym-886622"></a>

## FLiveLinkPrestonMDRSource::UpdateStaticData

Plugins/VirtualProduction/LiveLinkPrestonMDR/Source/LiveLinkPrestonMDR/Private/LiveLinkPrestonMDRSource.h, строка 57 · prototype

```
void FLiveLinkPrestonMDRSource::UpdateStaticData()
```

[Разбор связанной реализации](symbols-0887.md#sym-886603)

<a id="sym-886623"></a>

## FLiveLinkPrestonMDRSource::ShutdownMessageThreadAndSocket

Plugins/VirtualProduction/LiveLinkPrestonMDR/Source/LiveLinkPrestonMDR/Private/LiveLinkPrestonMDRSource.h, строка 58 · prototype

```
bool FLiveLinkPrestonMDRSource::ShutdownMessageThreadAndSocket()
```

[Разбор связанной реализации](symbols-0887.md#sym-886595)

<a id="sym-886624"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/VirtualProduction/LiveLinkPrestonMDR/Source/LiveLinkPrestonMDR/Private/PrestonMDRMessageThread.cpp, строка 10 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogPrestonMDRMessageThread,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-886625"></a>

## FPrestonMDRMessageThread::FPrestonMDRMessageThread

Plugins/VirtualProduction/LiveLinkPrestonMDR/Source/LiveLinkPrestonMDR/Private/PrestonMDRMessageThread.cpp, строка 21 · function

```
FPrestonMDRMessageThread::FPrestonMDRMessageThread(FSocket * InSocket)
```

AST · строки 21–24

```
21 Инициализирует — : Socket(InSocket)
23 Пустое тело функции.
```

<a id="sym-886626"></a>

## FPrestonMDRMessageThread::~FPrestonMDRMessageThread

Plugins/VirtualProduction/LiveLinkPrestonMDR/Source/LiveLinkPrestonMDR/Private/PrestonMDRMessageThread.cpp, строка 26 · function

```
FPrestonMDRMessageThread::~FPrestonMDRMessageThread()
```

AST · строки 26–32

```
28 Если (Thread != nullptr)
30   Вызывает Thread->Kill(true)
```

<a id="sym-886627"></a>

## FPrestonMDRMessageThread::SetSocket

Plugins/VirtualProduction/LiveLinkPrestonMDR/Source/LiveLinkPrestonMDR/Private/PrestonMDRMessageThread.cpp, строка 34 · function

```
void FPrestonMDRMessageThread::SetSocket(FSocket * InSocket)
```

AST · строки 34–40

```
36 Записывает в Socket значение InSocket
37 Записывает в bSoftResetTriggered значение false
38 Записывает в bHardResetTriggered значение false
39 Записывает в LastTimeDataReceived значение FPlatformTime::Seconds()
```

<a id="sym-886628"></a>

## FPrestonMDRMessageThread::SetIncomingDataMode_GameThread

Plugins/VirtualProduction/LiveLinkPrestonMDR/Source/LiveLinkPrestonMDR/Private/PrestonMDRMessageThread.cpp, строка 42 · function

```
void FPrestonMDRMessageThread::SetIncomingDataMode_GameThread(EFIZDataMode InDataMode)
```

AST · строки 42–46

```
44 Записывает в DataDescriptionSettings.LensDataMode значение InDataMode
45 Вызывает UpdateDataDescriptionMessage_AnyThread()
```

<a id="sym-886629"></a>

## FPrestonMDRMessageThread::Start

Plugins/VirtualProduction/LiveLinkPrestonMDR/Source/LiveLinkPrestonMDR/Private/PrestonMDRMessageThread.cpp, строка 48 · function

```
void FPrestonMDRMessageThread::Start()
```

AST · строки 48–53

```
50 Записывает в bIsFinished значение false
52 Вызывает Thread.Reset(FRunnableThread::Create(this, TEXT("Preston MDR Message Thread"), ThreadStackSize, TPri_AboveNormal))
```

<a id="sym-886630"></a>

## FPrestonMDRMessageThread::Init

Plugins/VirtualProduction/LiveLinkPrestonMDR/Source/LiveLinkPrestonMDR/Private/PrestonMDRMessageThread.cpp, строка 55 · function

```
bool FPrestonMDRMessageThread::Init()
```

AST · строки 55–59

```
57 Записывает в bIsThreadRunning значение true
58 Возвращает true
```

<a id="sym-886631"></a>

## FPrestonMDRMessageThread::Stop

Plugins/VirtualProduction/LiveLinkPrestonMDR/Source/LiveLinkPrestonMDR/Private/PrestonMDRMessageThread.cpp, строка 61 · function

```
void FPrestonMDRMessageThread::Stop()
```

Выполняет присваивание bIsThreadRunning из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 61–64

```
63 Записывает в bIsThreadRunning значение false
```

<a id="sym-886632"></a>

## FPrestonMDRMessageThread::Run

Plugins/VirtualProduction/LiveLinkPrestonMDR/Source/LiveLinkPrestonMDR/Private/PrestonMDRMessageThread.cpp, строка 66 · function

```
uint32 FPrestonMDRMessageThread::Run()
```

AST · строки 66–197

```
69 Вызывает BuildStaticMessages()
72 Вызывает InitializeCommandQueue()
75 Объявляет — constexpr uint8 MaxNumFIZDataPoints = 4;
76 Вызывает ParsedFIZData.SetNumZeroed(MaxNumFIZDataPoints)
79 Объявляет — TArray<uint8> ReceiveBuffer;
80 Вызывает ReceiveBuffer.SetNumZeroed(MaximumMDRMessageLength)
83 Записывает в LastTimeDataReceived значение FPlatformTime::Seconds()
86 Цикл с условием — while (Socket->GetConnectionState() != ESocketConnectionState::SCS_Connected)
88   Если ((FPlatformTime::Seconds() - LastTimeDataReceived) > ConnectionTimeout)
90     Вызывает ConnectionFailedDelegate.ExecuteIfBound()
91     Записывает в bIsFinished значение true
92     Возвращает 0
96   Вызывает FPlatformProcess::Sleep(ConnectionWaitInterval)
99 Записывает в LastTimeDataReceived значение FPlatformTime::Seconds()
101 Объявляет — int32 TotalBytesRead = 0;
102 Объявляет — uint32 NumBytesOnSocket = 0;
104 Объявляет — uint32 NumCommandsSent = 0;
105 Объявляет — uint32 NumRepliedReceived = 0;
107 Цикл с условием — while ((bIsThreadRunning || !bReadyToSendCommandToServer) && !bForceKillThread)
109   Если (bReadyToSendCommandToServer)
111     Записывает в bReadyToSendCommandToServer значение false
112     Вызывает SendNextCommandToServer()
113     Операция — NumCommandsSent++
116   Объявляет — int32 NumBytesRead = 0;
117   Если (Socket->Recv(ReceiveBuffer.GetData() + TotalBytesRead, MaximumMDRMessageLength - TotalBytesRead, NumBytesRead))
119     Обновляет TotalBytesRead операцией += с NumBytesRead
122     Цикл с условием — while (true)
125       Объявляет — uint8 PacketLength = FMDRProtocol::HeaderSize + FMDRProtocol::FooterSize;
128       Если (TotalBytesRead < PacketLength)
130         Выходит из ближайшего цикла или switch — break;
134       Объявляет — uint8 NumPayloadBytes = 2 * AsciiToHex(&ReceiveBuffer[FMDRProtocol::PayloadLengthByte]);
135       Обновляет PacketLength операцией += с NumPayloadBytes
138       Если (TotalBytesRead < PacketLength)
140         Выходит из ближайшего цикла или switch — break;
144       Записывает в LastTimeDataReceived значение FPlatformTime::Seconds()
146       Вызывает ParseMessageFromServer(ReceiveBuffer.GetData(), PacketLength)
147       Операция — NumRepliedReceived++
150       Если (bIsFrameTimeReady && bIsFrameDataReady)
152         Записывает в bIsFrameTimeReady значение false
153         Записывает в bIsFrameDataReady значение false
154         Вызывает FrameDataReadyDelegate.ExecuteIfBound(LensData)
158       Вызывает SendMessageToServer(&FMDRProtocol::ACK, 1)
159       Записывает в bReadyToSendCommandToServer значение true
161       Вызывает ReceiveBuffer.RemoveAt(0, PacketLength, EAllowShrinking::No)
162       Вызывает ReceiveBuffer.AddZeroed(PacketLength)
164       Обновляет TotalBytesRead операцией -= с PacketLength
167   Иначе
167     Если (Socket->GetConnectionState() != ESocketConnectionState::SCS_Connected)
169       Вызывает ConnectionLostDelegate.ExecuteIfBound()
170       Выходит из ближайшего цикла или switch — break;
174   Если ((FPlatformTime::Seconds() - LastTimeDataReceived) > DataReceivedTimeout)
177     Если (bSoftResetTriggered == false)
179       Записывает в bSoftResetTriggered значение true
180       Вызывает SoftReset()
183     Иначе
183       Если (bHardResetTriggered == false)
185         Записывает в bHardResetTriggered значение true
186         Вызывает HardReset()
191 Вызывает UE_LOGF(LogPrestonMDRMessageThread, Verbose, "Commands Sent   : %d", NumCommandsSent)
192 Вызывает UE_LOGF(LogPrestonMDRMessageThread, Verbose, "Replies Received: %d", NumRepliedReceived)
194 Записывает в bIsFinished значение true
196 Возвращает 0
```

<a id="sym-886633"></a>

## FPrestonMDRMessageThread::BuildStaticMessages

Plugins/VirtualProduction/LiveLinkPrestonMDR/Source/LiveLinkPrestonMDR/Private/PrestonMDRMessageThread.cpp, строка 199 · function

```
void FPrestonMDRMessageThread::BuildStaticMessages()
```

AST · строки 199–300

```
202 Вызывает StatusRequestMessage.Reserve(FMDRProtocol::StatusMessageLength)
204 Вызывает StatusRequestMessage.Add(FMDRProtocol::STX)
206 Объявляет — FAsciiByte StatusCommand = HexToAscii(static_cast<const uint8>(EMDRCommand::Status));
207 Вызывает StatusRequestMessage.Add(StatusCommand.ByteHigh)
208 Вызывает StatusRequestMessage.Add(StatusCommand.ByteLow)
210 Объявляет — constexpr uint8 NumDataBytesInStatusRequest = 0;
211 Объявляет — FAsciiByte NumStatusDataBytes = HexToAscii(NumDataBytesInStatusRequest);
212 Вызывает StatusRequestMessage.Add(NumStatusDataBytes.ByteHigh)
213 Вызывает StatusRequestMessage.Add(NumStatusDataBytes.ByteLow)
215 Объявляет — FAsciiByte StatusChecksum = HexToAscii(ComputeChecksum(StatusRequestMessage.GetData(), StatusRequestMessage.Num()));
216 Вызывает StatusRequestMessage.Add(StatusChecksum.ByteHigh)
217 Вызывает StatusRequestMessage.Add(StatusChecksum.ByteLow)
219 Вызывает StatusRequestMessage.Add(FMDRProtocol::ETX)
225 Объявляет — FScopeLock Lock(&PrestonCriticalSection);
227 Вызывает DataRequestMessage.Reserve(FMDRProtocol::DataMessageLength)
229 Вызывает DataRequestMessage.Add(FMDRProtocol::STX)
231 Объявляет — FAsciiByte DataCommand = HexToAscii(static_cast<const uint8>(EMDRCommand::Data));
232 Вызывает DataRequestMessage.Add(DataCommand.ByteHigh)
233 Вызывает DataRequestMessage.Add(DataCommand.ByteLow)
235 Объявляет — constexpr uint8 NumDataBytesInDataRequest = 1;
236 Объявляет — FAsciiByte NumDataBytes = HexToAscii(NumDataBytesInDataRequest);
237 Вызывает DataRequestMessage.Add(NumDataBytes.ByteHigh)
238 Вызывает DataRequestMessage.Add(NumDataBytes.ByteLow)
242 Объявляет — FAsciiByte DataDescription = HexToAscii(GetDataDescritionSettings());
243 Вызывает DataRequestMessage.Add(DataDescription.ByteHigh)
244 Вызывает DataRequestMessage.Add(DataDescription.ByteLow)
246 Объявляет — FAsciiByte DataChecksum = HexToAscii(ComputeChecksum(DataRequestMessage.GetData(), DataRequestMessage.Num()));
247 Вызывает DataRequestMessage.Add(DataChecksum.ByteHigh)
248 Вызывает DataRequestMessage.Add(DataChecksum.ByteLow)
250 Вызывает DataRequestMessage.Add(FMDRProtocol::ETX)
255 Вызывает TimeRequestMessage.Reserve(FMDRProtocol::TimeMessageLength)
257 Вызывает TimeRequestMessage.Add(FMDRProtocol::STX)
259 Объявляет — FAsciiByte TimeCommand = HexToAscii(static_cast<const uint8>(EMDRCommand::Time));
260 Вызывает TimeRequestMessage.Add(TimeCommand.ByteHigh)
261 Вызывает TimeRequestMessage.Add(TimeCommand.ByteLow)
263 Объявляет — constexpr uint8 NumDataBytesInTimeRequest = 1;
264 Объявляет — FAsciiByte NumTimeDataBytes = HexToAscii(NumDataBytesInTimeRequest);
265 Вызывает TimeRequestMessage.Add(NumTimeDataBytes.ByteHigh)
266 Вызывает TimeRequestMessage.Add(NumTimeDataBytes.ByteLow)
268 Объявляет — constexpr uint8 TimeDataDescription = 0x01;
269 Объявляет — FAsciiByte TimeDescription = HexToAscii(TimeDataDescription);
270 Вызывает TimeRequestMessage.Add(TimeDescription.ByteHigh)
271 Вызывает TimeRequestMessage.Add(TimeDescription.ByteLow)
273 Объявляет — FAsciiByte TimeChecksum = HexToAscii(ComputeChecksum(TimeRequestMessage.GetData(), TimeRequestMessage.Num()));
274 Вызывает TimeRequestMessage.Add(TimeChecksum.ByteHigh)
275 Вызывает TimeRequestMessage.Add(TimeChecksum.ByteLow)
277 Вызывает TimeRequestMessage.Add(FMDRProtocol::ETX)
281 Вызывает TimecodeRequestMessage.Reserve(FMDRProtocol::TimecodeMessageLength)
283 Вызывает TimecodeRequestMessage.Add(FMDRProtocol::STX)
285 Объявляет — FAsciiByte TimecodeCommand = HexToAscii(static_cast<const uint8>(EMDRCommand::TimeCodeStatus));
286 Вызывает TimecodeRequestMessage.Add(TimecodeCommand.ByteHigh)
287 Вызывает TimecodeRequestMessage.Add(TimecodeCommand.ByteLow)
289 Объявляет — constexpr uint8 NumDataBytesInTimecodeRequest = 0;
290 Объявляет — FAsciiByte NumTimecodeDataBytes = HexToAscii(NumDataBytesInTimecodeRequest);
291 Вызывает TimecodeRequestMessage.Add(NumTimecodeDataBytes.ByteHigh)
292 Вызывает TimecodeRequestMessage.Add(NumTimecodeDataBytes.ByteLow)
294 Объявляет — FAsciiByte TimecodeChecksum = HexToAscii(ComputeChecksum(TimecodeRequestMessage.GetData(), TimecodeRequestMessage.Num()));
295 Вызывает TimecodeRequestMessage.Add(TimecodeChecksum.ByteHigh)
296 Вызывает TimecodeRequestMessage.Add(TimecodeChecksum.ByteLow)
298 Вызывает TimecodeRequestMessage.Add(FMDRProtocol::ETX)
```

<a id="sym-886634"></a>

## FPrestonMDRMessageThread::UpdateDataDescriptionMessage_AnyThread

Plugins/VirtualProduction/LiveLinkPrestonMDR/Source/LiveLinkPrestonMDR/Private/PrestonMDRMessageThread.cpp, строка 302 · function

```
void FPrestonMDRMessageThread::UpdateDataDescriptionMessage_AnyThread()
```

AST · строки 302–317

```
304 Объявляет — FScopeLock Lock(&PrestonCriticalSection);
306 Если (DataRequestMessage.Num() == FMDRProtocol::DataMessageLength)
308   Объявляет — constexpr uint32 DataDescriptionByte = FMDRProtocol::FirstPayloadByte - 1;
309   Объявляет — FAsciiByte DataDescription = HexToAscii(GetDataDescritionSettings());
310   Записывает в DataRequestMessage[DataDescriptionByte + 0] значение DataDescription.ByteHigh
311   Записывает в DataRequestMessage[DataDescriptionByte + 1] значение DataDescription.ByteLow
313   Объявляет — FAsciiByte DataChecksum = HexToAscii(ComputeChecksum(DataRequestMessage.GetData(), DataRequestMessage.Num() - FMDRProtocol::FooterSize));
314   Записывает в DataRequestMessage[DataRequestMessage.Num() + FMDRProtocol::ChecksumByte + 0] значение DataChecksum.ByteHigh
315   Записывает в DataRequestMessage[DataRequestMessage.Num() + FMDRProtocol::ChecksumByte + 1] значение DataChecksum.ByteLow
```

<a id="sym-886635"></a>

## FPrestonMDRMessageThread::InitializeCommandQueue

Plugins/VirtualProduction/LiveLinkPrestonMDR/Source/LiveLinkPrestonMDR/Private/PrestonMDRMessageThread.cpp, строка 319 · function

```
void FPrestonMDRMessageThread::InitializeCommandQueue()
```

AST · строки 319–339

```
321 Вызывает CommandQueue.Empty()
324 Вызывает CommandQueue.Enqueue(EMDRCommand::Status)
325 Вызывает CommandQueue.Enqueue(EMDRCommand::TimeCodeStatus)
335 Вызывает CommandQueue.Enqueue(EMDRCommand::Data)
336 Вызывает CommandQueue.Enqueue(EMDRCommand::Time)
338 Записывает в bReadyToSendCommandToServer значение true
```

<a id="sym-886636"></a>

## FPrestonMDRMessageThread::SendNextCommandToServer

Plugins/VirtualProduction/LiveLinkPrestonMDR/Source/LiveLinkPrestonMDR/Private/PrestonMDRMessageThread.cpp, строка 341 · function

```
void FPrestonMDRMessageThread::SendNextCommandToServer()
```

AST · строки 341–369

```
343 Объявляет — EMDRCommand NextCommand = EMDRCommand::Null;
345 Если (CommandQueue.Dequeue(NextCommand) == false)
347   Вызывает UE_LOGF(LogPrestonMDRMessageThread, VeryVerbose, "Could not send any new requests to the MDR because the command queue was empty.")
348   Завершает вызов без значения
351 Если (NextCommand == EMDRCommand::Data)
354   Объявляет — FScopeLock Lock(&PrestonCriticalSection);
355   Вызывает SendMessageToServer(DataRequestMessage.GetData(), DataRequestMessage.Num())
357 Иначе
357   Если (NextCommand == EMDRCommand::Status)
359     Вызывает SendMessageToServer(StatusRequestMessage.GetData(), StatusRequestMessage.Num())
361   Иначе
361     Если (NextCommand == EMDRCommand::Time)
363       Вызывает SendMessageToServer(TimeRequestMessage.GetData(), TimeRequestMessage.Num())
365     Иначе
365       Если (NextCommand == EMDRCommand::TimeCodeStatus)
367         Вызывает SendMessageToServer(TimecodeRequestMessage.GetData(), TimecodeRequestMessage.Num())
```

<a id="sym-886637"></a>

## FPrestonMDRMessageThread::SendMessageToServer

Plugins/VirtualProduction/LiveLinkPrestonMDR/Source/LiveLinkPrestonMDR/Private/PrestonMDRMessageThread.cpp, строка 371 · function

```
void FPrestonMDRMessageThread::SendMessageToServer(const uint8 * const InMessageToSend,const int32 InNumBytesToSend)
```

AST · строки 371–389

```
373 Объявляет — int32 NumBytesSent = 0;
374 Вызывает Socket->Send(InMessageToSend, InNumBytesToSend, NumBytesSent)
377 Если (NumBytesSent != InNumBytesToSend)
379   Объявляет — int32 NumBytesSentOnSecondAttempt = 0;
380   Вызывает Socket->Send(InMessageToSend + NumBytesSent, InNumBytesToSend - NumBytesSent, NumBytesSentOnSecondAttempt)
381   Обновляет NumBytesSent операцией += с NumBytesSentOnSecondAttempt
384   Если (NumBytesSent != InNumBytesToSend)
386     Вызывает HardReset()
```

<a id="sym-886638"></a>

## FPrestonMDRMessageThread::ParseMessageFromServer

Plugins/VirtualProduction/LiveLinkPrestonMDR/Source/LiveLinkPrestonMDR/Private/PrestonMDRMessageThread.cpp, строка 391 · function

```
void FPrestonMDRMessageThread::ParseMessageFromServer(const uint8 * const InPacketData,const uint32 InNumPacketBytes)
```

AST · строки 391–460

```
393 Вызывает ensureMsgf((InPacketData[FMDRProtocol::ACKByte] == FMDRProtocol::ACK), TEXT("Error Parsing Packet from MDR: The first byte was expected to be ACK, but was %#x instead."), InPacketData[FMDRProtocol::ACKByte])
396 Вызывает ensureMsgf((InPacketData[FMDRProtocol::STXByte] == FMDRProtocol::STX), TEXT("Error Parsing Packet from MDR: The second byte was expected to be STX, but was %#x instead."), InPacketData[FMDRProtocol::STXByte])
399 Объявляет — EMDRCommand Command = EMDRCommand(AsciiToHex(&InPacketData[FMDRProtocol::CommandByte]));
400 Объявляет — uint8 NumPayloadBytes = AsciiToHex(&InPacketData[FMDRProtocol::PayloadLengthByte]);
402 Выбор ветви — switch (Command)
404   Ветка EMDRCommand::Status
406     Вызывает ensureMsgf((NumPayloadBytes == FMDRProtocol::NumPayloadBytesInStatusMessage), TEXT("Error Parsing Status Message from MDR: Incorrect number of data bytes"))
409     Вызывает ParseStatusMessage(InPacketData)
413     Вызывает UpdateDataDescriptionMessage_AnyThread()
416     Вызывает StatusChangedDelegate.ExecuteIfBound(MDR3Status)
417     Выходит из ближайшего цикла или switch — break;
419   Ветка EMDRCommand::Data
421     Вызывает ParseDataMessage(InPacketData, NumPayloadBytes)
424     Записывает в bIsFrameDataReady значение true
427     Вызывает CommandQueue.Enqueue(Command)
428     Выходит из ближайшего цикла или switch — break;
430   Ветка EMDRCommand::Time
432     Вызывает ensureMsgf((NumPayloadBytes == FMDRProtocol::NumPayloadBytesInTimeMessage), TEXT("Error Parsing Time Message from MDR: Incorrect number of data bytes"))
435     Вызывает ParseTimeMessage(InPacketData)
438     Записывает в bIsFrameTimeReady значение true
441     Вызывает CommandQueue.Enqueue(Command)
442     Выходит из ближайшего цикла или switch — break;
444   Ветка EMDRCommand::TimeCodeStatus
446     Вызывает ensureMsgf((NumPayloadBytes == FMDRProtocol::NumPayloadBytesInTimecodeMessage), TEXT("Error Parsing Timecode Status Message from MDR: Incorrect number of data bytes"))
449     Вызывает ParseTimecodeStatusMessage(InPacketData)
450     Выходит из ближайшего цикла или switch — break;
454 Объявляет — uint8 Checksum = AsciiToHex(&InPacketData[InNumPacketBytes + FMDRProtocol::ChecksumByte]);
455 Вызывает ensureMsgf((Checksum == ComputeChecksum(InPacketData + 1, InNumPacketBytes - FMDRProtocol::FooterSize - 1)), TEXT("Error Parsing Packet from MDR: Checksum failed"))
458 Вызывает ensureMsgf((InPacketData[InNumPacketBytes + FMDRProtocol::ETXByte] == FMDRProtocol::ETX), TEXT("Error Parsing Packet from MDR: The last byte was expected to be ETX, but instead was %x"), InPacketData[InNumPacketBytes + FMDRProtocol::ETXByte])
```

<a id="sym-886639"></a>

## FPrestonMDRMessageThread::ParseStatusMessage

Plugins/VirtualProduction/LiveLinkPrestonMDR/Source/LiveLinkPrestonMDR/Private/PrestonMDRMessageThread.cpp, строка 462 · function

```
void FPrestonMDRMessageThread::ParseStatusMessage(const uint8 * const InData)
```

AST · строки 462–482

```
464 Объявляет — uint8 StatusByte0 = AsciiToHex(&InData[FMDRProtocol::FirstPayloadByte]);
465 Объявляет — uint8 StatusByte1 = AsciiToHex(&InData[FMDRProtocol::FirstPayloadByte + 2]);
467 Записывает в MDR3Status.bIsAuxMotorSet значение StatusByte0 & 0x80
468 Записывает в MDR3Status.ZoomControl значение ((StatusByte0 & 0x08) > 0) ? EZoomControl::Position : EZoomControl::Velocity
469 Записывает в MDR3Status.AuxMotorAssignment значение static_cast<EAuxMotorAssignment>(((StatusByte0 & 0x10) >> 1) + (StatusByte0 & 0x07))
471 Записывает в MDR3Status.bIsFocusCalibrated значение StatusByte1 & 0x80
472 Записывает в MDR3Status.bIsFocusAssistDetected значение StatusByte1 & 0x20
473 Записывает в MDR3Status.CameraRunStop значение ((StatusByte1 & 0x10) > 0) ? ECameraRunStop::Run : ECameraRunStop::Stop
474 Записывает в MDR3Status.bIsCameraSelected значение StatusByte1 & 0x08
475 Записывает в MDR3Status.bIsZoomMotorSet значение StatusByte1 & 0x04
476 Записывает в MDR3Status.bIsFocusMotorSet значение StatusByte1 & 0x02
477 Записывает в MDR3Status.bIsIrisMotorSet значение StatusByte1 & 0x01
479 Записывает в DataDescriptionSettings.bContainsZoom значение MDR3Status.bIsZoomMotorSet
480 Записывает в DataDescriptionSettings.bContainsFocus значение MDR3Status.bIsFocusMotorSet
481 Записывает в DataDescriptionSettings.bContainsIris значение MDR3Status.bIsIrisMotorSet
```

<a id="sym-886640"></a>

## FPrestonMDRMessageThread::ParseDataMessage

Plugins/VirtualProduction/LiveLinkPrestonMDR/Source/LiveLinkPrestonMDR/Private/PrestonMDRMessageThread.cpp, строка 484 · function

```
void FPrestonMDRMessageThread::ParseDataMessage(const uint8 * const InData,const uint8 InNumDataBytes)
```

AST · строки 484–556

```
486 Объявляет — uint8 DataDescription = AsciiToHex(&InData[FMDRProtocol::FirstPayloadByte]);
489 Объявляет — const uint32 NumDataFields = FGenericPlatformMath::CountBits(DataDescription & 0x3F);
490 Объявляет — constexpr uint32 NumBytesPerDataField = 2;
492 Вызывает ensureMsgf((NumDataFields * NumBytesPerDataField) == (InNumDataBytes - 1), TEXT("Error Parsing Data Message from MDR: Incorrect number of data bytes"))
496 Объявляет — uint32 DataPosition = FMDRProtocol::FirstPayloadByte + 2;
497 Цикл — for (uint32 Index = 0; Index < NumDataFields; ++Index)
499   Объявляет — const uint8 DataByte0 = AsciiToHex(&InData[DataPosition + 0]);
500   Объявляет — const uint8 DataByte1 = AsciiToHex(&InData[DataPosition + 2]);
501   Записывает в ParsedFIZData[Index] значение (DataByte0 << 8) + DataByte1
502   Обновляет DataPosition операцией += с 4
505 Объявляет — uint32 ParsedDataIndex = 0;
508 Если (DataDescription & static_cast<uint8>(EDataMessageBitmask::Mode))
510   Если (DataDescription & static_cast<uint8>(EDataMessageBitmask::Iris))
512     Записывает в LensData.Iris значение ParsedFIZData[ParsedDataIndex]
513     Операция — ParsedDataIndex++
515   Если (DataDescription & static_cast<uint8>(EDataMessageBitmask::Focus))
517     Записывает в LensData.Focus значение ParsedFIZData[ParsedDataIndex]
518     Операция — ParsedDataIndex++
520   Если (DataDescription & static_cast<uint8>(EDataMessageBitmask::Zoom))
522     Записывает в LensData.Zoom значение ParsedFIZData[ParsedDataIndex]
523     Операция — ParsedDataIndex++
525   Если (DataDescription & static_cast<uint8>(EDataMessageBitmask::AUX))
527     Записывает в LensData.Aux значение ParsedFIZData[ParsedDataIndex]
528     Операция — ParsedDataIndex++
532 Иначе
534   Если (DataDescription & static_cast<uint8>(EDataMessageBitmask::Iris))
536     Записывает в LensData.Iris значение (ParsedFIZData[ParsedDataIndex] / 100.0f)
537     Операция — ParsedDataIndex++
539   Если (DataDescription & static_cast<uint8>(EDataMessageBitmask::Focus))
541     Объявляет — float FocusFeet = ParsedFIZData[ParsedDataIndex] / 100.0f;
542     Записывает в LensData.Focus значение FocusFeet * 30.48
543     Операция — ParsedDataIndex++
545   Если (DataDescription & static_cast<uint8>(EDataMessageBitmask::Zoom))
547     Записывает в LensData.Zoom значение ParsedFIZData[ParsedDataIndex]
548     Операция — ParsedDataIndex++
550   Если (DataDescription & static_cast<uint8>(EDataMessageBitmask::AUX))
552     Записывает в LensData.Aux значение ParsedFIZData[ParsedDataIndex]
553     Операция — ParsedDataIndex++
```

<a id="sym-886641"></a>

## FPrestonMDRMessageThread::ParseTimeMessage

Plugins/VirtualProduction/LiveLinkPrestonMDR/Source/LiveLinkPrestonMDR/Private/PrestonMDRMessageThread.cpp, строка 558 · function

```
void FPrestonMDRMessageThread::ParseTimeMessage(const uint8 * const InData)
```

AST · строки 558–572

```
560 Объявляет — constexpr uint32 FrameNumberBytePosition = FMDRProtocol::FirstPayloadByte + 2;
561 Объявляет — constexpr uint32 SecondsBytePosition = FMDRProtocol::FirstPayloadByte + 4;
562 Объявляет — constexpr uint32 MinutesBytePosition = FMDRProtocol::FirstPayloadByte + 6;
563 Объявляет — constexpr uint32 HoursBytePosition = FMDRProtocol::FirstPayloadByte + 8;
565 Объявляет — uint8 Frames = AsciiToDec(&InData[FrameNumberBytePosition]);
566 Объявляет — uint8 Seconds = AsciiToDec(&InData[SecondsBytePosition]);
567 Объявляет — uint8 Minutes = AsciiToDec(&InData[MinutesBytePosition]);
568 Объявляет — uint8 Hours = AsciiToDec(&InData[HoursBytePosition]);
570 Объявляет — FTimecode Timecode = FTimecode(Hours, Minutes, Seconds, Frames, bIsDropFrameRate);
571 Записывает в LensData.FrameTime значение FQualifiedFrameTime(Timecode, MDRFrameRate)
```

<a id="sym-886642"></a>

## FPrestonMDRMessageThread::ParseTimecodeStatusMessage

Plugins/VirtualProduction/LiveLinkPrestonMDR/Source/LiveLinkPrestonMDR/Private/PrestonMDRMessageThread.cpp, строка 574 · function

```
void FPrestonMDRMessageThread::ParseTimecodeStatusMessage(const uint8 * const InData)
```

AST · строки 574–587

```
576 Объявляет — uint8 TimecodeStatus = AsciiToHex(&InData[FMDRProtocol::FirstPayloadByte]);
578 Объявляет — uint8 FrameRate = (TimecodeStatus & 0x07);
579 Если (FrameRate == 0)
579   Записывает в MDRFrameRate значение FFrameRate(24, 1)
580 Иначе
580   Если (FrameRate == 1)
580     Записывает в MDRFrameRate значение FFrameRate(24000, 1001)
581   Иначе
581     Если (FrameRate == 2)
581       Записывает в MDRFrameRate значение FFrameRate(24, 1)
582     Иначе
582       Если (FrameRate == 3)
582         Записывает в MDRFrameRate значение FFrameRate(25, 1)
583       Иначе
583         Если (FrameRate == 4)
583           Записывает в MDRFrameRate значение FFrameRate(30000, 1001)
584         Иначе
584           Если (FrameRate == 5)
584             Записывает в MDRFrameRate значение FFrameRate(30, 1)
586 Записывает в bIsDropFrameRate значение (TimecodeStatus & 0x80) > 0
```

<a id="sym-886643"></a>

## FPrestonMDRMessageThread::SoftReset

Plugins/VirtualProduction/LiveLinkPrestonMDR/Source/LiveLinkPrestonMDR/Private/PrestonMDRMessageThread.cpp, строка 589 · function

```
void FPrestonMDRMessageThread::SoftReset()
```

AST · строки 589–595

```
591 Вызывает InitializeCommandQueue()
594 Записывает в LastTimeDataReceived значение FPlatformTime::Seconds()
```

<a id="sym-886644"></a>

## FPrestonMDRMessageThread::HardReset

Plugins/VirtualProduction/LiveLinkPrestonMDR/Source/LiveLinkPrestonMDR/Private/PrestonMDRMessageThread.cpp, строка 597 · function

```
void FPrestonMDRMessageThread::HardReset()
```

AST · строки 597–604

```
600 Записывает в bForceKillThread значение true
603 Вызывает ConnectionLostDelegate.ExecuteIfBound()
```

<a id="sym-886645"></a>

## FPrestonMDRMessageThread::ForceKill

Plugins/VirtualProduction/LiveLinkPrestonMDR/Source/LiveLinkPrestonMDR/Private/PrestonMDRMessageThread.cpp, строка 606 · function

```
void FPrestonMDRMessageThread::ForceKill()
```

Выполняет присваивание bForceKillThread из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 606–610

```
609 Записывает в bForceKillThread значение true
```

<a id="sym-886646"></a>

## FPrestonMDRMessageThread::HexToAscii

Plugins/VirtualProduction/LiveLinkPrestonMDR/Source/LiveLinkPrestonMDR/Private/PrestonMDRMessageThread.cpp, строка 613 · function

```
FAsciiByte FPrestonMDRMessageThread::HexToAscii(const uint8 InHexByte)
```

AST · строки 613–639

```
615 Объявляет — FAsciiByte AsciiResult;
617 Объявляет — uint8 HexByteHigh = (InHexByte >> 4);
618 Объявляет — uint8 HexByteLow = (InHexByte & 0x0F);
620 Если ((HexByteHigh >= 0) && (HexByteHigh <= 9))
622   Записывает в AsciiResult.ByteHigh значение HexByteHigh + 0x30
624 Иначе
624   Если ((HexByteHigh >= 0x0A) && (HexByteHigh <= 0x0F))
626     Записывает в AsciiResult.ByteHigh значение HexByteHigh + 0x37
629 Если ((HexByteLow >= 0) && (HexByteLow <= 9))
631   Записывает в AsciiResult.ByteLow значение HexByteLow + 0x30
633 Иначе
633   Если ((HexByteLow >= 0x0A) && (HexByteLow <= 0x0F))
635     Записывает в AsciiResult.ByteLow значение HexByteLow + 0x37
638 Возвращает AsciiResult
```

<a id="sym-886647"></a>

## FPrestonMDRMessageThread::AsciiToHex

Plugins/VirtualProduction/LiveLinkPrestonMDR/Source/LiveLinkPrestonMDR/Private/PrestonMDRMessageThread.cpp, строка 641 · function

```
uint8 FPrestonMDRMessageThread::AsciiToHex(const FAsciiByte InAsciiByte)
```

AST · строки 641–665

```
643 Объявляет — uint8 HexByteHigh = 0x00;
644 Объявляет — uint8 HexByteLow = 0x00;
646 Если ((InAsciiByte.ByteHigh >= '0') && (InAsciiByte.ByteHigh <= '9'))
648   Записывает в HexByteHigh значение InAsciiByte.ByteHigh - 0x30
650 Иначе
650   Если ((InAsciiByte.ByteHigh >= 'A') && (InAsciiByte.ByteHigh <= 'F'))
652     Записывает в HexByteHigh значение InAsciiByte.ByteHigh - 0x37
655 Если ((InAsciiByte.ByteLow >= '0') && (InAsciiByte.ByteLow <= '9'))
657   Записывает в HexByteLow значение InAsciiByte.ByteLow - 0x30
659 Иначе
659   Если ((InAsciiByte.ByteLow >= 'A') && (InAsciiByte.ByteLow <= 'F'))
661     Записывает в HexByteLow значение InAsciiByte.ByteLow - 0x37
664 Возвращает (HexByteHigh << 4) + HexByteLow
```

<a id="sym-886648"></a>

## FPrestonMDRMessageThread::AsciiToDec

Plugins/VirtualProduction/LiveLinkPrestonMDR/Source/LiveLinkPrestonMDR/Private/PrestonMDRMessageThread.cpp, строка 667 · function

```
uint8 FPrestonMDRMessageThread::AsciiToDec(const FAsciiByte InAsciiByte)
```

AST · строки 667–691

```
669 Объявляет — uint8 DecByteHigh = 0x00;
670 Объявляет — uint8 DecByteLow = 0x00;
672 Если ((InAsciiByte.ByteHigh >= '0') && (InAsciiByte.ByteHigh <= '9'))
674   Записывает в DecByteHigh значение InAsciiByte.ByteHigh - 0x30
676 Иначе
676   Если ((InAsciiByte.ByteHigh >= 'A') && (InAsciiByte.ByteHigh <= 'F'))
678     Записывает в DecByteHigh значение InAsciiByte.ByteHigh - 0x37
681 Если ((InAsciiByte.ByteLow >= '0') && (InAsciiByte.ByteLow <= '9'))
683   Записывает в DecByteLow значение InAsciiByte.ByteLow - 0x30
685 Иначе
685   Если ((InAsciiByte.ByteLow >= 'A') && (InAsciiByte.ByteLow <= 'F'))
687     Записывает в DecByteLow значение InAsciiByte.ByteLow - 0x37
690 Возвращает (DecByteHigh * 10) + DecByteLow
```

<a id="sym-886649"></a>

## FPrestonMDRMessageThread::ComputeChecksum

Plugins/VirtualProduction/LiveLinkPrestonMDR/Source/LiveLinkPrestonMDR/Private/PrestonMDRMessageThread.cpp, строка 693 · function

```
uint8 FPrestonMDRMessageThread::ComputeChecksum(const uint8 * const InData,const uint8 InDataLength)
```

AST · строки 693–701

```
695 Объявляет — uint8 Checksum = 0;
696 Цикл — for (uint32 Index = 0; Index < InDataLength; ++Index)
698   Обновляет Checksum операцией += с InData[Index]
700 Возвращает Checksum
```

<a id="sym-886650"></a>

## FPrestonMDRMessageThread::GetDataDescritionSettings

Plugins/VirtualProduction/LiveLinkPrestonMDR/Source/LiveLinkPrestonMDR/Private/PrestonMDRMessageThread.cpp, строка 703 · function

```
uint8 FPrestonMDRMessageThread::GetDataDescritionSettings()
```

AST · строки 703–715

```
705 Объявляет — uint8 Result = 0;
706 Записывает в Result значение DataDescriptionSettings.bContainsMDRStatus ? Result | static_cast<uint8>(EDataMessageBitmask::Status) : Result
707 Записывает в Result значение (DataDescriptionSettings.LensDataMode == EFIZDataMode::EncoderData) ? Result | static_cast<uint8>(EDataMessageBitmask::Mode) : Result
708 Записывает в Result значение DataDescriptionSettings.bContainsDistance ? Result | static_cast<uint8>(EDataMessageBitmask::Distance) : Result
709 Записывает в Result значение DataDescriptionSettings.bContainsSpeed ? Result | static_cast<uint8>(EDataMessageBitmask::Speed) : Result
710 Записывает в Result значение DataDescriptionSettings.bContainsAux ? Result | static_cast<uint8>(EDataMessageBitmask::AUX) : Result
711 Записывает в Result значение DataDescriptionSettings.bContainsZoom ? Result | static_cast<uint8>(EDataMessageBitmask::Zoom) : Result
712 Записывает в Result значение DataDescriptionSettings.bContainsFocus ? Result | static_cast<uint8>(EDataMessageBitmask::Focus) : Result
713 Записывает в Result значение DataDescriptionSettings.bContainsIris ? Result | static_cast<uint8>(EDataMessageBitmask::Iris) : Result
714 Возвращает Result
```

<a id="sym-886651"></a>

## DECLARE_DELEGATE_OneParam

Plugins/VirtualProduction/LiveLinkPrestonMDR/Source/LiveLinkPrestonMDR/Private/PrestonMDRMessageThread.h, строка 15 · prototype

```
DECLARE_DELEGATE_OneParam(FOnFrameDataReady,FLensDataPacket InData)
```

Явное объявление · строки 15–15

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnFrameDataReady,FLensDataPacket InData). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-886652"></a>

## DECLARE_DELEGATE_OneParam

Plugins/VirtualProduction/LiveLinkPrestonMDR/Source/LiveLinkPrestonMDR/Private/PrestonMDRMessageThread.h, строка 16 · prototype

```
DECLARE_DELEGATE_OneParam(FOnStatusChanged,FMDR3Status InStatus)
```

Явное объявление · строки 16–16

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnStatusChanged,FMDR3Status InStatus). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-886653"></a>

## FAsciiByte::FAsciiByte

Plugins/VirtualProduction/LiveLinkPrestonMDR/Source/LiveLinkPrestonMDR/Private/PrestonMDRMessageThread.h, строка 148 · function

```
FAsciiByte::FAsciiByte()
```

AST · строки 148–148

```
148 Пустое тело функции.
```

<a id="sym-886654"></a>

## FAsciiByte::FAsciiByte

Plugins/VirtualProduction/LiveLinkPrestonMDR/Source/LiveLinkPrestonMDR/Private/PrestonMDRMessageThread.h, строка 150 · function

```
FAsciiByte::FAsciiByte(const uint8 * const InData)
```

AST · строки 150–154

```
152 Записывает в ByteHigh значение InData[0]
153 Записывает в ByteLow значение InData[1]
```

<a id="sym-886655"></a>

## FPrestonMDRMessageThread::FPrestonMDRMessageThread

Plugins/VirtualProduction/LiveLinkPrestonMDR/Source/LiveLinkPrestonMDR/Private/PrestonMDRMessageThread.h, строка 161 · prototype

```
FPrestonMDRMessageThread::FPrestonMDRMessageThread(FSocket * InSocket)
```

[Разбор связанной реализации](symbols-0887.md#sym-886625)

<a id="sym-886656"></a>

## FPrestonMDRMessageThread::~FPrestonMDRMessageThread

Plugins/VirtualProduction/LiveLinkPrestonMDR/Source/LiveLinkPrestonMDR/Private/PrestonMDRMessageThread.h, строка 162 · prototype

```
FPrestonMDRMessageThread::~FPrestonMDRMessageThread()
```

[Разбор связанной реализации](symbols-0887.md#sym-886626)

<a id="sym-886657"></a>

## FPrestonMDRMessageThread::Start

Plugins/VirtualProduction/LiveLinkPrestonMDR/Source/LiveLinkPrestonMDR/Private/PrestonMDRMessageThread.h, строка 164 · prototype

```
void FPrestonMDRMessageThread::Start()
```

[Разбор связанной реализации](symbols-0887.md#sym-886629)

<a id="sym-886658"></a>

## FPrestonMDRMessageThread::IsThreadRunning

Plugins/VirtualProduction/LiveLinkPrestonMDR/Source/LiveLinkPrestonMDR/Private/PrestonMDRMessageThread.h, строка 166 · function

```
bool FPrestonMDRMessageThread::IsThreadRunning() const
```

AST · строки 166–166

```
166 Возвращает bIsThreadRunning
```

<a id="sym-886659"></a>

## FPrestonMDRMessageThread::IsFinished

Plugins/VirtualProduction/LiveLinkPrestonMDR/Source/LiveLinkPrestonMDR/Private/PrestonMDRMessageThread.h, строка 167 · function

```
bool FPrestonMDRMessageThread::IsFinished() const
```

AST · строки 167–167

```
167 Возвращает bIsFinished
```

<a id="sym-886660"></a>

## FPrestonMDRMessageThread::OnFrameDataReady

Plugins/VirtualProduction/LiveLinkPrestonMDR/Source/LiveLinkPrestonMDR/Private/PrestonMDRMessageThread.h, строка 174 · function

```
FOnFrameDataReady & FPrestonMDRMessageThread::OnFrameDataReady()
```

Границы Ctags · строки 174–177

```
176 Возвращает FrameDataReadyDelegate
```

<a id="sym-886661"></a>

## FPrestonMDRMessageThread::OnStatusChanged

Plugins/VirtualProduction/LiveLinkPrestonMDR/Source/LiveLinkPrestonMDR/Private/PrestonMDRMessageThread.h, строка 179 · function

```
FOnStatusChanged & FPrestonMDRMessageThread::OnStatusChanged()
```

Границы Ctags · строки 179–182

```
181 Возвращает StatusChangedDelegate
```

<a id="sym-886662"></a>

## FPrestonMDRMessageThread::OnConnectionLost

Plugins/VirtualProduction/LiveLinkPrestonMDR/Source/LiveLinkPrestonMDR/Private/PrestonMDRMessageThread.h, строка 184 · function

```
FOnConnectionLost & FPrestonMDRMessageThread::OnConnectionLost()
```

Границы Ctags · строки 184–187

```
186 Возвращает ConnectionLostDelegate
```

<a id="sym-886663"></a>

## FPrestonMDRMessageThread::OnConnectionFailed

Plugins/VirtualProduction/LiveLinkPrestonMDR/Source/LiveLinkPrestonMDR/Private/PrestonMDRMessageThread.h, строка 189 · function

```
FOnConnectionFailed & FPrestonMDRMessageThread::OnConnectionFailed()
```

Границы Ctags · строки 189–192

```
191 Возвращает ConnectionFailedDelegate
```

<a id="sym-886664"></a>

## FPrestonMDRMessageThread::Init

Plugins/VirtualProduction/LiveLinkPrestonMDR/Source/LiveLinkPrestonMDR/Private/PrestonMDRMessageThread.h, строка 197 · prototype

```
bool FPrestonMDRMessageThread::Init()
```

[Разбор связанной реализации](symbols-0887.md#sym-886630)

Комментарий исходника

```
~ FRunnable Interface
```

<a id="sym-886665"></a>

## FPrestonMDRMessageThread::Run

Plugins/VirtualProduction/LiveLinkPrestonMDR/Source/LiveLinkPrestonMDR/Private/PrestonMDRMessageThread.h, строка 198 · prototype

```
uint32 FPrestonMDRMessageThread::Run()
```

[Разбор связанной реализации](symbols-0887.md#sym-886632)

<a id="sym-886666"></a>

## FPrestonMDRMessageThread::Stop

Plugins/VirtualProduction/LiveLinkPrestonMDR/Source/LiveLinkPrestonMDR/Private/PrestonMDRMessageThread.h, строка 199 · prototype

```
void FPrestonMDRMessageThread::Stop()
```

[Разбор связанной реализации](symbols-0887.md#sym-886631)

<a id="sym-886667"></a>

## FPrestonMDRMessageThread::SetSocket

Plugins/VirtualProduction/LiveLinkPrestonMDR/Source/LiveLinkPrestonMDR/Private/PrestonMDRMessageThread.h, строка 202 · prototype

```
void FPrestonMDRMessageThread::SetSocket(FSocket * InSocket)
```

[Разбор связанной реализации](symbols-0887.md#sym-886627)

<a id="sym-886668"></a>

## FPrestonMDRMessageThread::SoftReset

Plugins/VirtualProduction/LiveLinkPrestonMDR/Source/LiveLinkPrestonMDR/Private/PrestonMDRMessageThread.h, строка 204 · prototype

```
void FPrestonMDRMessageThread::SoftReset()
```

[Разбор связанной реализации](symbols-0887.md#sym-886643)

<a id="sym-886669"></a>

## FPrestonMDRMessageThread::ForceKill

Plugins/VirtualProduction/LiveLinkPrestonMDR/Source/LiveLinkPrestonMDR/Private/PrestonMDRMessageThread.h, строка 206 · prototype

```
void FPrestonMDRMessageThread::ForceKill()
```

[Разбор связанной реализации](symbols-0887.md#sym-886645)

<a id="sym-886670"></a>

## FPrestonMDRMessageThread::SetIncomingDataMode_GameThread

Plugins/VirtualProduction/LiveLinkPrestonMDR/Source/LiveLinkPrestonMDR/Private/PrestonMDRMessageThread.h, строка 208 · prototype

```
void FPrestonMDRMessageThread::SetIncomingDataMode_GameThread(EFIZDataMode InDataMode)
```

[Разбор связанной реализации](symbols-0887.md#sym-886628)

<a id="sym-886671"></a>

## FPrestonMDRMessageThread::SendNextCommandToServer

Plugins/VirtualProduction/LiveLinkPrestonMDR/Source/LiveLinkPrestonMDR/Private/PrestonMDRMessageThread.h, строка 212 · prototype

```
void FPrestonMDRMessageThread::SendNextCommandToServer()
```

[Разбор связанной реализации](symbols-0887.md#sym-886636)

<a id="sym-886672"></a>

## FPrestonMDRMessageThread::ParseMessageFromServer

Plugins/VirtualProduction/LiveLinkPrestonMDR/Source/LiveLinkPrestonMDR/Private/PrestonMDRMessageThread.h, строка 214 · prototype

```
void FPrestonMDRMessageThread::ParseMessageFromServer(const uint8 * const InPacketData,const uint32 InNumPacketBytes)
```

[Разбор связанной реализации](symbols-0887.md#sym-886638)

<a id="sym-886673"></a>

## FPrestonMDRMessageThread::SendMessageToServer

Plugins/VirtualProduction/LiveLinkPrestonMDR/Source/LiveLinkPrestonMDR/Private/PrestonMDRMessageThread.h, строка 215 · prototype

```
void FPrestonMDRMessageThread::SendMessageToServer(const uint8 * const InMessageToSend,const int32 InNumBytesToSend)
```

[Разбор связанной реализации](symbols-0887.md#sym-886637)

<a id="sym-886674"></a>

## FPrestonMDRMessageThread::ParseStatusMessage

Plugins/VirtualProduction/LiveLinkPrestonMDR/Source/LiveLinkPrestonMDR/Private/PrestonMDRMessageThread.h, строка 217 · prototype

```
void FPrestonMDRMessageThread::ParseStatusMessage(const uint8 * const InData)
```

[Разбор связанной реализации](symbols-0887.md#sym-886639)

<a id="sym-886675"></a>

## FPrestonMDRMessageThread::ParseDataMessage

Plugins/VirtualProduction/LiveLinkPrestonMDR/Source/LiveLinkPrestonMDR/Private/PrestonMDRMessageThread.h, строка 218 · prototype

```
void FPrestonMDRMessageThread::ParseDataMessage(const uint8 * const InData,const uint8 InNumDataBytes)
```

[Разбор связанной реализации](symbols-0887.md#sym-886640)

<a id="sym-886676"></a>

## FPrestonMDRMessageThread::ParseTimeMessage

Plugins/VirtualProduction/LiveLinkPrestonMDR/Source/LiveLinkPrestonMDR/Private/PrestonMDRMessageThread.h, строка 219 · prototype

```
void FPrestonMDRMessageThread::ParseTimeMessage(const uint8 * const InData)
```

[Разбор связанной реализации](symbols-0887.md#sym-886641)

<a id="sym-886677"></a>

## FPrestonMDRMessageThread::ParseTimecodeStatusMessage

Plugins/VirtualProduction/LiveLinkPrestonMDR/Source/LiveLinkPrestonMDR/Private/PrestonMDRMessageThread.h, строка 220 · prototype

```
void FPrestonMDRMessageThread::ParseTimecodeStatusMessage(const uint8 * const InData)
```

[Разбор связанной реализации](symbols-0887.md#sym-886642)

<a id="sym-886678"></a>

## FPrestonMDRMessageThread::BuildStaticMessages

Plugins/VirtualProduction/LiveLinkPrestonMDR/Source/LiveLinkPrestonMDR/Private/PrestonMDRMessageThread.h, строка 222 · prototype

```
void FPrestonMDRMessageThread::BuildStaticMessages()
```

[Разбор связанной реализации](symbols-0887.md#sym-886633)

<a id="sym-886679"></a>

## FPrestonMDRMessageThread::UpdateDataDescriptionMessage_AnyThread

Plugins/VirtualProduction/LiveLinkPrestonMDR/Source/LiveLinkPrestonMDR/Private/PrestonMDRMessageThread.h, строка 223 · prototype

```
void FPrestonMDRMessageThread::UpdateDataDescriptionMessage_AnyThread()
```

[Разбор связанной реализации](symbols-0887.md#sym-886634)

<a id="sym-886680"></a>

## FPrestonMDRMessageThread::InitializeCommandQueue

Plugins/VirtualProduction/LiveLinkPrestonMDR/Source/LiveLinkPrestonMDR/Private/PrestonMDRMessageThread.h, строка 224 · prototype

```
void FPrestonMDRMessageThread::InitializeCommandQueue()
```

[Разбор связанной реализации](symbols-0887.md#sym-886635)

<a id="sym-886681"></a>

## FPrestonMDRMessageThread::HardReset

Plugins/VirtualProduction/LiveLinkPrestonMDR/Source/LiveLinkPrestonMDR/Private/PrestonMDRMessageThread.h, строка 225 · prototype

```
void FPrestonMDRMessageThread::HardReset()
```

[Разбор связанной реализации](symbols-0887.md#sym-886644)

<a id="sym-886682"></a>

## FPrestonMDRMessageThread::HexToAscii

Plugins/VirtualProduction/LiveLinkPrestonMDR/Source/LiveLinkPrestonMDR/Private/PrestonMDRMessageThread.h, строка 228 · prototype

```
FAsciiByte FPrestonMDRMessageThread::HexToAscii(const uint8 InHexByte)
```

[Разбор связанной реализации](symbols-0887.md#sym-886646)

Комментарий исходника

```
Conversion functions to translate between data bytes and ASCII-encoded bytes
```

<a id="sym-886683"></a>

## FPrestonMDRMessageThread::AsciiToHex

Plugins/VirtualProduction/LiveLinkPrestonMDR/Source/LiveLinkPrestonMDR/Private/PrestonMDRMessageThread.h, строка 229 · prototype

```
uint8 FPrestonMDRMessageThread::AsciiToHex(const FAsciiByte InAsciiByte)
```

[Разбор связанной реализации](symbols-0887.md#sym-886647)

<a id="sym-886684"></a>

## FPrestonMDRMessageThread::AsciiToDec

Plugins/VirtualProduction/LiveLinkPrestonMDR/Source/LiveLinkPrestonMDR/Private/PrestonMDRMessageThread.h, строка 230 · prototype

```
uint8 FPrestonMDRMessageThread::AsciiToDec(const FAsciiByte InAsciiByte)
```

[Разбор связанной реализации](symbols-0887.md#sym-886648)

<a id="sym-886685"></a>

## FPrestonMDRMessageThread::ComputeChecksum

Plugins/VirtualProduction/LiveLinkPrestonMDR/Source/LiveLinkPrestonMDR/Private/PrestonMDRMessageThread.h, строка 232 · prototype

```
uint8 FPrestonMDRMessageThread::ComputeChecksum(const uint8 * const InData,const uint8 InDataLength)
```

[Разбор связанной реализации](symbols-0887.md#sym-886649)

<a id="sym-886686"></a>

## FPrestonMDRMessageThread::GetDataDescritionSettings

Plugins/VirtualProduction/LiveLinkPrestonMDR/Source/LiveLinkPrestonMDR/Private/PrestonMDRMessageThread.h, строка 233 · prototype

```
uint8 FPrestonMDRMessageThread::GetDataDescritionSettings()
```

[Разбор связанной реализации](symbols-0887.md#sym-886650)

<a id="sym-886687"></a>

## ULiveLinkPrestonMDRSourceFactory::DECLARE_DELEGATE_RetVal_TwoParams

Plugins/VirtualProduction/LiveLinkPrestonMDR/Source/LiveLinkPrestonMDR/Public/LiveLinkPrestonMDRFactory.h, строка 16 · prototype

```
ULiveLinkPrestonMDRSourceFactory::DECLARE_DELEGATE_RetVal_TwoParams(TSharedPtr<SWidget>,FBuildCreationPanelDelegate,const ULiveLinkPrestonMDRSourceFactory *,FOnLiveLinkSourceCreated)
```

Явное объявление · строки 16–16

```
Объявляет одноадресный делегат. Аргументы объявления — (TSharedPtr<SWidget>,FBuildCreationPanelDelegate,const ULiveLinkPrestonMDRSourceFactory *,FOnLiveLinkSourceCreated). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-886688"></a>

## ULiveLinkPrestonMDRSourceFactory::GetSourceDisplayName

Plugins/VirtualProduction/LiveLinkPrestonMDR/Source/LiveLinkPrestonMDR/Public/LiveLinkPrestonMDRFactory.h, строка 23 · prototype

```
FText ULiveLinkPrestonMDRSourceFactory::GetSourceDisplayName() const
```

[Разбор связанной реализации](symbols-0887.md#sym-886572)

Комментарий исходника

```
~ Begin ULiveLinkSourceFactory interface
```

<a id="sym-886689"></a>

## ULiveLinkPrestonMDRSourceFactory::GetSourceTooltip

Plugins/VirtualProduction/LiveLinkPrestonMDR/Source/LiveLinkPrestonMDR/Public/LiveLinkPrestonMDRFactory.h, строка 24 · prototype

```
FText ULiveLinkPrestonMDRSourceFactory::GetSourceTooltip() const
```

[Разбор связанной реализации](symbols-0887.md#sym-886573)

<a id="sym-886690"></a>

## ULiveLinkPrestonMDRSourceFactory::GetMenuType

Plugins/VirtualProduction/LiveLinkPrestonMDR/Source/LiveLinkPrestonMDR/Public/LiveLinkPrestonMDRFactory.h, строка 26 · function

```
EMenuType ULiveLinkPrestonMDRSourceFactory::GetMenuType() const
```

AST · строки 26–26

```
26 Возвращает EMenuType::SubPanel
```

<a id="sym-886691"></a>

## ULiveLinkPrestonMDRSourceFactory::BuildCreationPanel

Plugins/VirtualProduction/LiveLinkPrestonMDR/Source/LiveLinkPrestonMDR/Public/LiveLinkPrestonMDRFactory.h, строка 27 · prototype

```
TSharedPtr<SWidget> ULiveLinkPrestonMDRSourceFactory::BuildCreationPanel(FOnLiveLinkSourceCreated OnLiveLinkSourceCreated) const
```

[Разбор связанной реализации](symbols-0887.md#sym-886574)

<a id="sym-886692"></a>

## ULiveLinkPrestonMDRSourceFactory::CreateSource

Plugins/VirtualProduction/LiveLinkPrestonMDR/Source/LiveLinkPrestonMDR/Public/LiveLinkPrestonMDRFactory.h, строка 28 · prototype

```
TSharedPtr<ILiveLinkSource> ULiveLinkPrestonMDRSourceFactory::CreateSource(const FString & ConnectionString) const
```

[Разбор связанной реализации](symbols-0887.md#sym-886575)

<a id="sym-886693"></a>

## ULiveLinkPrestonMDRSourceFactory::CreateConnectionString

Plugins/VirtualProduction/LiveLinkPrestonMDR/Source/LiveLinkPrestonMDR/Public/LiveLinkPrestonMDRFactory.h, строка 31 · prototype

```
FString ULiveLinkPrestonMDRSourceFactory::CreateConnectionString(const FLiveLinkPrestonMDRConnectionSettings & Settings)
```

[Разбор связанной реализации](symbols-0887.md#sym-886576)

<a id="sym-886694"></a>

## FLiveLinkPrestonMDREditorModule::StartupModule

Plugins/VirtualProduction/LiveLinkPrestonMDR/Source/LiveLinkPrestonMDREditor/Private/LiveLinkPrestonMDREditorModule.cpp, строка 11 · function

```
void FLiveLinkPrestonMDREditorModule::StartupModule()
```

AST · строки 11–22

```
14 Объявляет — auto BuildCreationPanel = [](const ULiveLinkPrestonMDRSourceFactory* Factory, ULiveLinkSourceFactory::FOnLiveLinkSourceCreated OnSourceCreated) -> TSharedPtr<SWidget> { return SNew(SLiveLinkPrestonMDRSourcePanel) .Factory(Factory) .OnSourceCreated(OnSourceCreated); };
21 Вызывает ULiveLinkPrestonMDRSourceFactory::OnBuildCreationPanel.BindLambda(BuildCreationPanel)
```

<a id="sym-886695"></a>

## FLiveLinkPrestonMDREditorModule::StartupModule::__anon7c673fa40102

Plugins/VirtualProduction/LiveLinkPrestonMDR/Source/LiveLinkPrestonMDREditor/Private/LiveLinkPrestonMDREditorModule.cpp, строка 16 · function

```
TSharedPtr<SWidget> FLiveLinkPrestonMDREditorModule::StartupModule::__anon7c673fa40102(const ULiveLinkPrestonMDRSourceFactory* Factory, ULiveLinkSourceFactory::FOnLiveLinkSourceCreated OnSourceCreated)
```

Лямбда AST · строки 16–20

```
14 Захват лямбды — []
17 Возвращает SNew(SLiveLinkPrestonMDRSourcePanel) .Factory(Factory) .OnSourceCreated(OnSourceCreated)
```

<a id="sym-886696"></a>

## FLiveLinkPrestonMDREditorModule::ShutdownModule

Plugins/VirtualProduction/LiveLinkPrestonMDR/Source/LiveLinkPrestonMDREditor/Private/LiveLinkPrestonMDREditorModule.cpp, строка 24 · function

```
void FLiveLinkPrestonMDREditorModule::ShutdownModule()
```

Передаёт управление ULiveLinkPrestonMDRSourceFactory::OnBuildCreationPanel.Unbind без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 24–27

```
26 Вызывает ULiveLinkPrestonMDRSourceFactory::OnBuildCreationPanel.Unbind()
```

<a id="sym-886697"></a>

## FLiveLinkPrestonMDREditorModule::StartupModule

Plugins/VirtualProduction/LiveLinkPrestonMDR/Source/LiveLinkPrestonMDREditor/Private/LiveLinkPrestonMDREditorModule.h, строка 12 · prototype

```
void FLiveLinkPrestonMDREditorModule::StartupModule()
```

[Разбор связанной реализации](symbols-0887.md#sym-886694)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-886698"></a>

## FLiveLinkPrestonMDREditorModule::ShutdownModule

Plugins/VirtualProduction/LiveLinkPrestonMDR/Source/LiveLinkPrestonMDREditor/Private/LiveLinkPrestonMDREditorModule.h, строка 13 · prototype

```
void FLiveLinkPrestonMDREditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0887.md#sym-886696)

<a id="sym-886699"></a>

## SLiveLinkPrestonMDRSourcePanel::Construct

Plugins/VirtualProduction/LiveLinkPrestonMDR/Source/LiveLinkPrestonMDREditor/Private/LiveLinkPrestonMDRSourcePanel.cpp, строка 18 · function

```
void SLiveLinkPrestonMDRSourcePanel::Construct(const FArguments & Args)
```

AST · строки 18–72

```
20 Записывает в SourceFactory значение Args._Factory
21 Записывает в OnSourceCreated значение Args._OnSourceCreated
23 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
25 Объявляет — FDetailsViewArgs DetailsViewArgs;
26 Записывает в DetailsViewArgs.bUpdatesFromSelection значение false
27 Записывает в DetailsViewArgs.bLockable значение false
28 Записывает в DetailsViewArgs.bAllowSearch значение false
29 Записывает в DetailsViewArgs.bShowPropertyMatrixButton значение false
30 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
31 Записывает в DetailsViewArgs.ViewIdentifier значение NAME_None
32 Записывает в DetailsViewArgs.bShowCustomFilterOption значение false
33 Записывает в DetailsViewArgs.bShowOptions значение false
35 Объявляет — FStructureDetailsViewArgs StructViewArgs;
37 Объявляет — TSharedRef<FStructOnScope> StructOnScope = MakeShared<FStructOnScope>(FLiveLinkPrestonMDRConnectionSettings::StaticStruct(), reinterpret_cast<uint8*>(&ConnectionSettings));
38 Объявляет — TSharedRef<IStructureDetailsView> StructureDetailsView = PropertyEditorModule.CreateStructureDetailView(DetailsViewArgs, StructViewArgs, StructOnScope);
40 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .FillHeight(1.f) [ StructureDetailsView->GetWidget().ToSharedRef() ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.f) + SHorizontalBox::Slot() .AutoWidth() .HAlign(EHorizontalAlignment::HAlign_Right) [ SNew(SButton) .Text(LOCTEXT("OkButton", "Ok")) .OnClicked(this, &SLiveLinkPrestonMDRSourcePanel::CreateNewSource, true) ] + SHorizontalBox::Slot() .AutoWidth() .HAlign(EHorizontalAlignment::HAlign_Right) [ SNew(SButton) .Text(LOCTEXT("CancelButton", "Cancel")) .OnClicked(this, &SLiveLinkPrestonMDRSourcePanel::CreateNewSource, false) ] ] ]
```

<a id="sym-886700"></a>

## SLiveLinkPrestonMDRSourcePanel::CreateNewSource

Plugins/VirtualProduction/LiveLinkPrestonMDR/Source/LiveLinkPrestonMDREditor/Private/LiveLinkPrestonMDRSourcePanel.cpp, строка 74 · function

```
FReply SLiveLinkPrestonMDRSourcePanel::CreateNewSource(bool bShouldCreateSource)
```

AST · строки 74–90

```
76 Объявляет — TSharedPtr<ILiveLinkSource> Source;
77 Объявляет — FString ConnectionString;
78 Если (bShouldCreateSource)
80   Объявляет — const ULiveLinkPrestonMDRSourceFactory* SourceFactoryPtr = SourceFactory.Get();
81   Если (SourceFactoryPtr)
83     Записывает в ConnectionString значение ULiveLinkPrestonMDRSourceFactory::CreateConnectionString(ConnectionSettings)
84     Записывает в Source значение SourceFactoryPtr->CreateSource(ConnectionString)
88 Вызывает OnSourceCreated.ExecuteIfBound(Source, ConnectionString)
89 Возвращает FReply::Handled()
```

<a id="sym-886701"></a>

## SLiveLinkPrestonMDRSourcePanel::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/LiveLinkPrestonMDR/Source/LiveLinkPrestonMDREditor/Private/LiveLinkPrestonMDRSourcePanel.h, строка 14 · function

```
SLiveLinkPrestonMDRSourcePanel::SLATE_BEGIN_ARGS(SLiveLinkPrestonMDRSourcePanel)
```

AST · строки 14–14

```
14 Пустое тело функции.
```

<a id="sym-886702"></a>

## SLiveLinkPrestonMDRSourcePanel::SLATE_ARGUMENT

Plugins/VirtualProduction/LiveLinkPrestonMDR/Source/LiveLinkPrestonMDREditor/Private/LiveLinkPrestonMDRSourcePanel.h, строка 15 · prototype

```
SLiveLinkPrestonMDRSourcePanel::SLATE_ARGUMENT(const ULiveLinkPrestonMDRSourceFactory *,Factory)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-886703"></a>

## SLiveLinkPrestonMDRSourcePanel::CreateNewSource

Plugins/VirtualProduction/LiveLinkPrestonMDR/Source/LiveLinkPrestonMDREditor/Private/LiveLinkPrestonMDRSourcePanel.h, строка 22 · prototype

```
FReply SLiveLinkPrestonMDRSourcePanel::CreateNewSource(bool bShouldCreateSource)
```

[Разбор связанной реализации](symbols-0887.md#sym-886700)

<a id="sym-886704"></a>

## FHttpDigestAuthHelper::ParseDigestChallenge

Plugins/VirtualProduction/LiveLinkSoundDevice/Source/LiveLinkSoundDevice/Private/HttpDigestAuth.cpp, строка 7 · function

```
bool FHttpDigestAuthHelper::ParseDigestChallenge(const FString & AuthHeader,FDigestChallenge & OutChallenge)
```

AST · строки 7–72

```
12 Объявляет — FString Header = AuthHeader;
13 Если (Header.StartsWith(TEXT("Digest "), ESearchCase::IgnoreCase))
15   Записывает в Header значение Header.RightChop(7).TrimStart()
19 Объявляет — TArray<FString> Parts;
20 Объявляет — int32 Start = 0;
21 Объявляет — bool bInQuotes = false;
23 Цикл — for (int32 i = 0; i < Header.Len(); i++)
25   Если (Header[i] == '"')
27     Записывает в bInQuotes значение !bInQuotes
29   Иначе
29     Если (Header[i] == ',' && !bInQuotes)
31       Вызывает Parts.Add(Header.Mid(Start, i - Start).TrimStartAndEnd())
32       Записывает в Start значение i + 1
36 Если (Start < Header.Len())
38   Вызывает Parts.Add(Header.Mid(Start).TrimStartAndEnd())
42 Перебор — for (const FString& Part : Parts)
44   Объявляет — FString Key, Value;
45   Если (ParseHeaderPair(Part, Key, Value))
47     Если (Key.Equals(TEXT("realm"), ESearchCase::IgnoreCase))
49       Записывает в OutChallenge.Realm значение Value
51     Иначе
51       Если (Key.Equals(TEXT("nonce"), ESearchCase::IgnoreCase))
53         Записывает в OutChallenge.Nonce значение Value
55       Иначе
55         Если (Key.Equals(TEXT("qop"), ESearchCase::IgnoreCase))
57           Записывает в OutChallenge.Qop значение Value
59         Иначе
59           Если (Key.Equals(TEXT("opaque"), ESearchCase::IgnoreCase))
61             Записывает в OutChallenge.Opaque значение Value
63           Иначе
63             Если (Key.Equals(TEXT("algorithm"), ESearchCase::IgnoreCase))
65               Записывает в OutChallenge.Algorithm значение Value
71 Возвращает !OutChallenge.Realm.IsEmpty() && !OutChallenge.Nonce.IsEmpty()
```

<a id="sym-886705"></a>

## FHttpDigestAuthHelper::GenerateDigestResponse

Plugins/VirtualProduction/LiveLinkSoundDevice/Source/LiveLinkSoundDevice/Private/HttpDigestAuth.cpp, строка 74 · function

```
FString FHttpDigestAuthHelper::GenerateDigestResponse(const FString & Username,const FString & Password,const FString & Method,const FString & URI,const FDigestChallenge & Challenge)
```

AST с фрагментами · строки 74–132

```
82 Объявляет — FString HA1Input = FString::Printf(TEXT("%s:%s:%s"), *Username, *Challenge.Realm, *Password);
83 Объявляет — FString HA1 = ComputeMD5Hash(HA1Input);
86 Объявляет — FString HA2Input = FString::Printf(TEXT("%s:%s"), *Method, *URI);
87 Объявляет — FString HA2 = ComputeMD5Hash(HA2Input);
89 Объявляет — FString Response;
90 Объявляет — FString AuthValue;
93 Если (!Challenge.Qop.IsEmpty())
96   Объявляет — FString CNonce = GenerateNonce();
97   Объявляет — FString NonceCount = TEXT("00000001");
100   Объявляет — FString ResponseInput = FString::Printf( TEXT("%s:%s:%s:%s:%s:%s"), *HA1, *Challenge.Nonce, *NonceCount, *CNonce, *Challenge.Qop, *HA2);
103   Записывает в Response значение ComputeMD5Hash(ResponseInput)
106   Записывает в AuthValue значение FString::Printf( TEXT("Digest username=\"%s\", realm=\"%s\", nonce=\"%s\", uri=\"%s\", ") TEXT("qop=%s, nc=%s, cnonce=\"%s\", response=\"%s\""), *Username, *Challenge.Realm, *Challenge.Nonce, *URI, *Challenge.Qop, *NonceCount, *CNonce, *Response)
112 Иначе
116   Объявляет — FString ResponseInput = FString::Printf(TEXT("%s:%s:%s"), *HA1, *Challenge.Nonce, *HA2);
117   Записывает в Response значение ComputeMD5Hash(ResponseInput)
120   Записывает в AuthValue значение FString::Printf( TEXT("Digest username=\"%s\", realm=\"%s\", nonce=\"%s\", uri=\"%s\", response=\"%s\""), *Username, *Challenge.Realm, *Challenge.Nonce, *URI, *Response)
126 Если (!Challenge.Opaque.IsEmpty())
128   Обновляет AuthValue операцией += с FString::Printf(TEXT(", opaque=\"%s\""), *Challenge.Opaque)
131 Возвращает AuthValue
```

<a id="sym-886706"></a>

## FHttpDigestAuthHelper::ComputeMD5Hash

Plugins/VirtualProduction/LiveLinkSoundDevice/Source/LiveLinkSoundDevice/Private/HttpDigestAuth.cpp, строка 134 · function

```
FString FHttpDigestAuthHelper::ComputeMD5Hash(const FString & Input)
```

AST · строки 134–154

```
137 Объявляет — FMD5 MD5Gen;
140 Объявляет — FTCHARToUTF8 UTF8String(*Input);
141 Вызывает MD5Gen.Update(reinterpret_cast<const uint8*>(UTF8String.Get()), UTF8String.Length())
143 Объявляет — uint8 Digest[16];
144 Вызывает MD5Gen.Final(Digest)
147 Объявляет — FString Result;
148 Цикл — for (int32 i = 0; i < 16; i++)
150   Обновляет Result операцией += с FString::Printf(TEXT("%02x"), Digest[i])
153 Возвращает Result
```

<a id="sym-886707"></a>

## FHttpDigestAuthHelper::GenerateNonce

Plugins/VirtualProduction/LiveLinkSoundDevice/Source/LiveLinkSoundDevice/Private/HttpDigestAuth.cpp, строка 156 · function

```
FString FHttpDigestAuthHelper::GenerateNonce()
```

AST · строки 156–161

```
159 Объявляет — FGuid Guid = FGuid::NewGuid();
160 Возвращает Guid.ToString(EGuidFormats::Digits)
```

<a id="sym-886708"></a>

## FHttpDigestAuthHelper::ParseHeaderPair

Plugins/VirtualProduction/LiveLinkSoundDevice/Source/LiveLinkSoundDevice/Private/HttpDigestAuth.cpp, строка 163 · function

```
bool FHttpDigestAuthHelper::ParseHeaderPair(const FString & Pair,FString & OutKey,FString & OutValue)
```

AST · строки 163–181

```
165 Объявляет — int32 EqualPos;
166 Если (!Pair.FindChar('=', EqualPos))
168   Возвращает false
171 Записывает в OutKey значение Pair.Left(EqualPos).TrimStartAndEnd()
172 Записывает в OutValue значение Pair.Mid(EqualPos + 1).TrimStartAndEnd()
175 Если (OutValue.StartsWith(TEXT("\"")) && OutValue.EndsWith(TEXT("\"")))
177   Записывает в OutValue значение OutValue.Mid(1, OutValue.Len() - 2)
180 Возвращает true
```

<a id="sym-886709"></a>

## ULiveLinkSoundDeviceBase::GetSettingsClass

Plugins/VirtualProduction/LiveLinkSoundDevice/Source/LiveLinkSoundDevice/Private/LiveLinkSoundDeviceBase.cpp, строка 19 · function

```
TSubclassOf<ULiveLinkDeviceSettings> ULiveLinkSoundDeviceBase::GetSettingsClass() const
```

AST · строки 19–22

```
21 Возвращает SettingsClass ? SettingsClass : TSubclassOf<ULiveLinkDeviceSettings>(ULiveLinkSoundDeviceSettings::StaticClass())
```

<a id="sym-886710"></a>

## ULiveLinkSoundDeviceBase::GetDeviceHealth

Plugins/VirtualProduction/LiveLinkSoundDevice/Source/LiveLinkSoundDevice/Private/LiveLinkSoundDeviceBase.cpp, строка 24 · function

```
EDeviceHealth ULiveLinkSoundDeviceBase::GetDeviceHealth() const
```

AST · строки 24–38

```
26 Выбор ветви — switch (ConnectionStatus)
28   Ветка ELiveLinkDeviceConnectionStatus::Connected
29     Возвращает bIsRecording ? EDeviceHealth::Good : EDeviceHealth::Nominal
30   Ветка ELiveLinkDeviceConnectionStatus::Connecting
31     Возвращает EDeviceHealth::Info
32   Ветка ELiveLinkDeviceConnectionStatus::Disconnecting
33     Возвращает EDeviceHealth::Warning
34   Ветка ELiveLinkDeviceConnectionStatus::Disconnected
35   Ветка default
36     Возвращает EDeviceHealth::Error
```

<a id="sym-886711"></a>

## ULiveLinkSoundDeviceBase::GetHealthText

Plugins/VirtualProduction/LiveLinkSoundDevice/Source/LiveLinkSoundDevice/Private/LiveLinkSoundDeviceBase.cpp, строка 40 · function

```
FText ULiveLinkSoundDeviceBase::GetHealthText() const
```

AST · строки 40–54

```
42 Выбор ветви — switch (ConnectionStatus)
44   Ветка ELiveLinkDeviceConnectionStatus::Connected
45     Возвращает bIsRecording ? LOCTEXT("Recording", "Recording") : LOCTEXT("Connected", "Connected - Ready")
46   Ветка ELiveLinkDeviceConnectionStatus::Connecting
47     Возвращает LOCTEXT("Connecting", "Connecting...")
48   Ветка ELiveLinkDeviceConnectionStatus::Disconnecting
49     Возвращает LOCTEXT("Disconnecting", "Disconnecting...")
50   Ветка ELiveLinkDeviceConnectionStatus::Disconnected
51   Ветка default
52     Возвращает LOCTEXT("Disconnected", "Disconnected")
```

<a id="sym-886712"></a>

## ULiveLinkSoundDeviceBase::OnDeviceAdded

Plugins/VirtualProduction/LiveLinkSoundDevice/Source/LiveLinkSoundDevice/Private/LiveLinkSoundDeviceBase.cpp, строка 56 · function

```
void ULiveLinkSoundDeviceBase::OnDeviceAdded()
```

AST · строки 56–71

```
59 Объявляет — ILiveLinkRecordingSession& Session = ILiveLinkRecordingSession::Get();
60 Вызывает Session.OnSlateNameChanged().AddUObject(this, &ULiveLinkSoundDeviceBase::HandleSlateNameChanged)
61 Вызывает Session.OnTakeNumberChanged().AddUObject(this, &ULiveLinkSoundDeviceBase::HandleTakeNumberChanged)
64 Записывает в DeviceTickerHandle значение FTSTicker::GetCoreTicker().AddTicker( FTickerDelegate::CreateUObject(this, &ULiveLinkSoundDeviceBase::DeviceTick), PollingIntervalSeconds )
69 Объявляет — ULiveLinkSoundDeviceSettings* DeviceSettings = GetDeviceSettings<ULiveLinkSoundDeviceSettings>();
70 Записывает в DeviceSettings->DisplayName значение FString::Printf(TEXT("Sound Devices (%s)"), *DeviceSettings->IpAddress)
```

<a id="sym-886713"></a>

## ULiveLinkSoundDeviceBase::OnDeviceRemoved

Plugins/VirtualProduction/LiveLinkSoundDevice/Source/LiveLinkSoundDevice/Private/LiveLinkSoundDeviceBase.cpp, строка 73 · function

```
void ULiveLinkSoundDeviceBase::OnDeviceRemoved()
```

AST · строки 73–91

```
76 Объявляет — ILiveLinkRecordingSession& Session = ILiveLinkRecordingSession::Get();
77 Вызывает Session.OnSlateNameChanged().RemoveAll(this)
78 Вызывает Session.OnTakeNumberChanged().RemoveAll(this)
81 Если (DeviceTickerHandle.IsValid())
83   Вызывает FTSTicker::GetCoreTicker().RemoveTicker(DeviceTickerHandle)
84   Вызывает DeviceTickerHandle.Reset()
87 Если (ConnectionStatus != ELiveLinkDeviceConnectionStatus::Disconnected)
89   Вызывает Disconnect_Implementation()
```

<a id="sym-886714"></a>

## ULiveLinkSoundDeviceBase::OnSettingChanged

Plugins/VirtualProduction/LiveLinkSoundDevice/Source/LiveLinkSoundDevice/Private/LiveLinkSoundDeviceBase.cpp, строка 93 · function

```
void ULiveLinkSoundDeviceBase::OnSettingChanged(const FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 93–106

```
95 Если (InPropertyChangedEvent.GetPropertyName() == GET_MEMBER_NAME_CHECKED(ULiveLinkDeviceSettings, DisplayName))
97   Завершает вызов без значения
101 Если (ConnectionStatus == ELiveLinkDeviceConnectionStatus::Disconnected)
103   Вызывает UE_LOGF(LogTemp, Log, "Settings changed, attempting connection to Sound Devices...")
104   Вызывает AttemptReconnection()
```

<a id="sym-886715"></a>

## ULiveLinkSoundDeviceBase::GetConnectionStatus_Implementation

Plugins/VirtualProduction/LiveLinkSoundDevice/Source/LiveLinkSoundDevice/Private/LiveLinkSoundDeviceBase.cpp, строка 112 · function

```
ELiveLinkDeviceConnectionStatus ULiveLinkSoundDeviceBase::GetConnectionStatus_Implementation() const
```

AST · строки 112–115

```
114 Возвращает ConnectionStatus
```

<a id="sym-886716"></a>

## ULiveLinkSoundDeviceBase::GetHardwareId_Implementation

Plugins/VirtualProduction/LiveLinkSoundDevice/Source/LiveLinkSoundDevice/Private/LiveLinkSoundDeviceBase.cpp, строка 117 · function

```
FString ULiveLinkSoundDeviceBase::GetHardwareId_Implementation() const
```

AST · строки 117–121

```
119 Объявляет — const ULiveLinkSoundDeviceSettings* DeviceSettings = GetDeviceSettings<ULiveLinkSoundDeviceSettings>();
120 Возвращает FString::Printf(TEXT("%s:%d"), *DeviceSettings->IpAddress, DeviceSettings->Port)
```

<a id="sym-886717"></a>

## ULiveLinkSoundDeviceBase::SetHardwareId_Implementation

Plugins/VirtualProduction/LiveLinkSoundDevice/Source/LiveLinkSoundDevice/Private/LiveLinkSoundDeviceBase.cpp, строка 123 · function

```
bool ULiveLinkSoundDeviceBase::SetHardwareId_Implementation(const FString & HardwareID)
```

AST · строки 123–135

```
125 Объявляет — ULiveLinkSoundDeviceSettings* DeviceSettings = GetDeviceSettings<ULiveLinkSoundDeviceSettings>();
127 Объявляет — FIPv4Endpoint OutEndpoint;
128 Если (FIPv4Endpoint::Parse(HardwareID, OutEndpoint))
130   Записывает в DeviceSettings->IpAddress значение OutEndpoint.Address.ToString()
131   Записывает в DeviceSettings->Port значение OutEndpoint.Port
134 Возвращает true
```

<a id="sym-886718"></a>

## ULiveLinkSoundDeviceBase::CanSetHardwareId_Implementation

Plugins/VirtualProduction/LiveLinkSoundDevice/Source/LiveLinkSoundDevice/Private/LiveLinkSoundDeviceBase.cpp, строка 137 · function

```
bool ULiveLinkSoundDeviceBase::CanSetHardwareId_Implementation()
```

Результат определяет оператор == для левого операнда ConnectionStatus и правого операнда ELiveLinkDeviceConnectionStatus::Disconnected.

AST · строки 137–140

```
139 Возвращает ConnectionStatus == ELiveLinkDeviceConnectionStatus::Disconnected
```

<a id="sym-886719"></a>

## ULiveLinkSoundDeviceBase::Connect_Implementation

Plugins/VirtualProduction/LiveLinkSoundDevice/Source/LiveLinkSoundDevice/Private/LiveLinkSoundDeviceBase.cpp, строка 142 · function

```
bool ULiveLinkSoundDeviceBase::Connect_Implementation()
```

AST · строки 142–183

```
144 Если (ConnectionStatus != ELiveLinkDeviceConnectionStatus::Disconnected)
146   Возвращает false
149 Записывает в ConnectionStatus значение ELiveLinkDeviceConnectionStatus::Connecting
150 Вызывает SetConnectionStatus(ConnectionStatus)
153 Вызывает SendCommand(TEXT("tmcode"), [this](bool bSuccess, const FString& Response) { if (!bSuccess) { UE_LOGF(LogTemp, Warning, "Failed to connect to Sound Devices"); ConnectionStatus = ELiveLinkDeviceConnectionStatus::Disconnected; SetConnectionStatus(ConnectionStatus); return; } UE_LOGF(LogTemp, Log, "Connected to Sound Devices, timecode: %ls", *Response); // Set filename format to Scene-Take SetSetting(TEXT("FileNameFormat"), TEXT("Scene-Take"), [](bool bSuccess) {}); // Set reel to today's date FString DateStr = FDateTime::Now().ToString(TEXT("%Y%m%d")); SetSetting(TEXT("ReelName"), DateStr, [](bool bSuccess) {}); // Configure all drives for recording ConfigureDrivesForRecording(); // Mark as connected ConnectionStatus = ELiveLinkDeviceConnectionStatus::Connected; SetConnectionStatus(ConnectionStatus); UE_LOGF(LogTemp, Log, "Sound Devices configured and ready"); })
182 Возвращает true
```

<a id="sym-886720"></a>

## ULiveLinkSoundDeviceBase::Connect_Implementation::__anon7931ee2c0102

Plugins/VirtualProduction/LiveLinkSoundDevice/Source/LiveLinkSoundDevice/Private/LiveLinkSoundDeviceBase.cpp, строка 154 · function

```
ULiveLinkSoundDeviceBase::Connect_Implementation::__anon7931ee2c0102(bool bSuccess, const FString& Response)
```

Лямбда AST · строки 154–180

```
153 Захват лямбды — [this]
155 Если (!bSuccess)
157   Вызывает UE_LOGF(LogTemp, Warning, "Failed to connect to Sound Devices")
158   Записывает в ConnectionStatus значение ELiveLinkDeviceConnectionStatus::Disconnected
159   Вызывает SetConnectionStatus(ConnectionStatus)
160   Завершает вызов без значения
163 Вызывает UE_LOGF(LogTemp, Log, "Connected to Sound Devices, timecode: %ls", *Response)
166 Вызывает SetSetting(TEXT("FileNameFormat"), TEXT("Scene-Take"), [](bool bSuccess) {})
169 Объявляет — FString DateStr = FDateTime::Now().ToString(TEXT("%Y%m%d"));
170 Вызывает SetSetting(TEXT("ReelName"), DateStr, [](bool bSuccess) {})
173 Вызывает ConfigureDrivesForRecording()
176 Записывает в ConnectionStatus значение ELiveLinkDeviceConnectionStatus::Connected
177 Вызывает SetConnectionStatus(ConnectionStatus)
179 Вызывает UE_LOGF(LogTemp, Log, "Sound Devices configured and ready")
```

<a id="sym-886721"></a>

## ULiveLinkSoundDeviceBase::Connect_Implementation::__anon7931ee2c0102::__anon7931ee2c0202

Plugins/VirtualProduction/LiveLinkSoundDevice/Source/LiveLinkSoundDevice/Private/LiveLinkSoundDeviceBase.cpp, строка 166 · function

```
ULiveLinkSoundDeviceBase::Connect_Implementation::__anon7931ee2c0102::__anon7931ee2c0202(bool bSuccess)
```

Лямбда AST · строки 166–166

```
166 Захват лямбды — []
166 Пустое тело функции.
```

<a id="sym-886722"></a>

## ULiveLinkSoundDeviceBase::Connect_Implementation::__anon7931ee2c0102::__anon7931ee2c0302

Plugins/VirtualProduction/LiveLinkSoundDevice/Source/LiveLinkSoundDevice/Private/LiveLinkSoundDeviceBase.cpp, строка 170 · function

```
ULiveLinkSoundDeviceBase::Connect_Implementation::__anon7931ee2c0102::__anon7931ee2c0302(bool bSuccess)
```

Лямбда AST · строки 170–170

```
170 Захват лямбды — []
170 Пустое тело функции.
```

<a id="sym-886723"></a>

## ULiveLinkSoundDeviceBase::Disconnect_Implementation

Plugins/VirtualProduction/LiveLinkSoundDevice/Source/LiveLinkSoundDevice/Private/LiveLinkSoundDeviceBase.cpp, строка 185 · function

```
bool ULiveLinkSoundDeviceBase::Disconnect_Implementation()
```

AST · строки 185–214

```
187 Если (ConnectionStatus == ELiveLinkDeviceConnectionStatus::Disconnected)
189   Возвращает false
192 Записывает в ConnectionStatus значение ELiveLinkDeviceConnectionStatus::Disconnecting
193 Вызывает SetConnectionStatus(ConnectionStatus)
196 Если (bIsRecording)
198   Вызывает StopRecording_Implementation()
202 Записывает в CurrentPollingOperation значение EPollingOperation::None
203 Записывает в bPollingRequestInFlight значение false
206 Записывает в bHasCachedChallenge значение false
208 Записывает в ConnectionStatus значение ELiveLinkDeviceConnectionStatus::Disconnected
209 Вызывает SetConnectionStatus(ConnectionStatus)
211 Вызывает UE_LOGF(LogTemp, Log, "Disconnected from Sound Devices")
213 Возвращает true
```

<a id="sym-886724"></a>

## ULiveLinkSoundDeviceBase::StartRecording_Implementation

Plugins/VirtualProduction/LiveLinkSoundDevice/Source/LiveLinkSoundDevice/Private/LiveLinkSoundDeviceBase.cpp, строка 220 · function

```
bool ULiveLinkSoundDeviceBase::StartRecording_Implementation()
```

AST · строки 220–253

```
222 Если (ConnectionStatus != ELiveLinkDeviceConnectionStatus::Connected || bIsRecording)
224   Возвращает false
227 Объявляет — ILiveLinkRecordingSession& Session = ILiveLinkRecordingSession::Get();
228 Объявляет — const FString Slate = Session.GetSlateName();
229 Объявляет — const int32 Take = Session.GetTakeNumber();
231 Вызывает UE_LOGF(LogTemp, Log, "Starting recording: %ls Take %d", *Slate, Take)
234 Объявляет — FString DateStr = FDateTime::Now().ToString(TEXT("%Y%m%d"));
235 Вызывает SetSetting(TEXT("ReelName"), DateStr, [](bool) {})
238 Вызывает SetSetting(TEXT("SceneName"), Slate, [](bool) {})
239 Вызывает SetSetting(TEXT("TakeNumber"), FString::FromInt(Take), [](bool) {})
242 Вызывает ConfigureDrivesForRecording()
245 Вызывает SendCommand(TEXT("settransport/rec"), [](bool, const FString&) {})
248 Записывает в CurrentPollingOperation значение EPollingOperation::WaitingForRecording
249 Записывает в PollingStartTime значение FPlatformTime::Seconds()
250 Записывает в bPollingRequestInFlight значение false
252 Возвращает true
```

<a id="sym-886725"></a>

## ULiveLinkSoundDeviceBase::StartRecording_Implementation::__anon7931ee2c0402

Plugins/VirtualProduction/LiveLinkSoundDevice/Source/LiveLinkSoundDevice/Private/LiveLinkSoundDeviceBase.cpp, строка 235 · function

```
ULiveLinkSoundDeviceBase::StartRecording_Implementation::__anon7931ee2c0402(bool)
```

Лямбда AST · строки 235–235

```
235 Захват лямбды — []
235 Пустое тело функции.
```

<a id="sym-886726"></a>

## ULiveLinkSoundDeviceBase::StartRecording_Implementation::__anon7931ee2c0502

Plugins/VirtualProduction/LiveLinkSoundDevice/Source/LiveLinkSoundDevice/Private/LiveLinkSoundDeviceBase.cpp, строка 238 · function

```
ULiveLinkSoundDeviceBase::StartRecording_Implementation::__anon7931ee2c0502(bool)
```

Лямбда AST · строки 238–238

```
238 Захват лямбды — []
238 Пустое тело функции.
```

<a id="sym-886727"></a>

## ULiveLinkSoundDeviceBase::StartRecording_Implementation::__anon7931ee2c0602

Plugins/VirtualProduction/LiveLinkSoundDevice/Source/LiveLinkSoundDevice/Private/LiveLinkSoundDeviceBase.cpp, строка 239 · function

```
ULiveLinkSoundDeviceBase::StartRecording_Implementation::__anon7931ee2c0602(bool)
```

Лямбда AST · строки 239–239

```
239 Захват лямбды — []
239 Пустое тело функции.
```

<a id="sym-886728"></a>

## ULiveLinkSoundDeviceBase::StartRecording_Implementation::__anon7931ee2c0702

Plugins/VirtualProduction/LiveLinkSoundDevice/Source/LiveLinkSoundDevice/Private/LiveLinkSoundDeviceBase.cpp, строка 245 · function

```
ULiveLinkSoundDeviceBase::StartRecording_Implementation::__anon7931ee2c0702(bool, const FString&)
```

Лямбда AST · строки 245–245

```
245 Захват лямбды — []
245 Пустое тело функции.
```

<a id="sym-886729"></a>

## ULiveLinkSoundDeviceBase::StopRecording_Implementation

Plugins/VirtualProduction/LiveLinkSoundDevice/Source/LiveLinkSoundDevice/Private/LiveLinkSoundDeviceBase.cpp, строка 255 · function

```
bool ULiveLinkSoundDeviceBase::StopRecording_Implementation()
```

AST · строки 255–273

```
257 Если (ConnectionStatus != ELiveLinkDeviceConnectionStatus::Connected || !bIsRecording)
259   Возвращает false
262 Вызывает UE_LOGF(LogTemp, Log, "Stopping recording...")
265 Вызывает SendCommand(TEXT("settransport/stop"), [](bool, const FString&) {})
268 Записывает в CurrentPollingOperation значение EPollingOperation::WaitingForIdle
269 Записывает в PollingStartTime значение FPlatformTime::Seconds()
270 Записывает в bPollingRequestInFlight значение false
272 Возвращает true
```

<a id="sym-886730"></a>

## ULiveLinkSoundDeviceBase::StopRecording_Implementation::__anon7931ee2c0802

Plugins/VirtualProduction/LiveLinkSoundDevice/Source/LiveLinkSoundDevice/Private/LiveLinkSoundDeviceBase.cpp, строка 265 · function

```
ULiveLinkSoundDeviceBase::StopRecording_Implementation::__anon7931ee2c0802(bool, const FString&)
```

Лямбда AST · строки 265–265

```
265 Захват лямбды — []
265 Пустое тело функции.
```

<a id="sym-886731"></a>

## ULiveLinkSoundDeviceBase::IsRecording_Implementation

Plugins/VirtualProduction/LiveLinkSoundDevice/Source/LiveLinkSoundDevice/Private/LiveLinkSoundDeviceBase.cpp, строка 275 · function

```
bool ULiveLinkSoundDeviceBase::IsRecording_Implementation() const
```

AST · строки 275–278

```
277 Возвращает bIsRecording
```

<a id="sym-886732"></a>

## ULiveLinkSoundDeviceBase::GetBaseUrl

Plugins/VirtualProduction/LiveLinkSoundDevice/Source/LiveLinkSoundDevice/Private/LiveLinkSoundDeviceBase.cpp, строка 284 · function

```
FString ULiveLinkSoundDeviceBase::GetBaseUrl() const
```

AST · строки 284–288

```
286 Объявляет — const ULiveLinkSoundDeviceSettings* DeviceSettings = GetDeviceSettings<ULiveLinkSoundDeviceSettings>();
287 Возвращает FString::Printf(TEXT("http://%s:%d/sounddevices"), *DeviceSettings->IpAddress, DeviceSettings->Port)
```

<a id="sym-886733"></a>

## ULiveLinkSoundDeviceBase::GetCommandUrl

Plugins/VirtualProduction/LiveLinkSoundDevice/Source/LiveLinkSoundDevice/Private/LiveLinkSoundDeviceBase.cpp, строка 290 · function

```
FString ULiveLinkSoundDeviceBase::GetCommandUrl(const FString & Command) const
```

AST · строки 290–293

```
292 Возвращает GetBaseUrl() + TEXT("/") + Command
```

<a id="sym-886734"></a>

## ULiveLinkSoundDeviceBase::GetRequestURI

Plugins/VirtualProduction/LiveLinkSoundDevice/Source/LiveLinkSoundDevice/Private/LiveLinkSoundDeviceBase.cpp, строка 295 · function

```
FString ULiveLinkSoundDeviceBase::GetRequestURI(const FString & Command) const
```

AST · строки 295–298

```
297 Возвращает TEXT("/sounddevices/") + Command
```

<a id="sym-886735"></a>

## ULiveLinkSoundDeviceBase::CreateRequest

Plugins/VirtualProduction/LiveLinkSoundDevice/Source/LiveLinkSoundDevice/Private/LiveLinkSoundDeviceBase.cpp, строка 300 · function

```
TSharedRef<IHttpRequest> ULiveLinkSoundDeviceBase::CreateRequest(const FString & Command)
```

AST · строки 300–309

```
303 Объявляет — const float HttpRequestTimeout = 1.0f;
304 Объявляет — TSharedRef<IHttpRequest> Request = FHttpModule::Get().CreateRequest();
305 Вызывает Request->SetURL(GetCommandUrl(Command))
306 Вызывает Request->SetVerb(TEXT("GET"))
307 Вызывает Request->SetTimeout(HttpRequestTimeout)
308 Возвращает Request
```

<a id="sym-886736"></a>

## ULiveLinkSoundDeviceBase::SendCommand

Plugins/VirtualProduction/LiveLinkSoundDevice/Source/LiveLinkSoundDevice/Private/LiveLinkSoundDeviceBase.cpp, строка 311 · function

```
void ULiveLinkSoundDeviceBase::SendCommand(const FString & Command,TFunction<void (bool bSuccess,const FString & Response)> OnComplete)
```

AST · строки 311–385

```
313 Объявляет — TWeakObjectPtr<ULiveLinkSoundDeviceBase> WeakThis(this);
316 Если (bHasCachedChallenge)
318   Вызывает RetryWithAuth(Command, CachedChallenge, OnComplete)
319   Завершает вызов без значения
323 Объявляет — TSharedRef<IHttpRequest> Request = CreateRequest(Command);
324 Вызывает Request->OnProcessRequestComplete().BindLambda( [WeakThis, Command, OnComplete](FHttpRequestPtr Req, FHttpResponsePtr Resp, bool bWasSuccessful) { if (!WeakThis.IsValid()) { return; } if (bWasSuccessful && Resp.IsValid()) { if (Resp->GetResponseCode() == 401) { // Phase 2: Parse challenge and retry with auth FString AuthHeader = Resp->GetHeader(TEXT("WWW-Authenticate")); FDigestChallenge Challenge; if (FHttpDigestAuthHelper::ParseDigestChallenge(AuthHeader, Challenge)) { // Cache challenge for future requests WeakThis->CachedChallenge = Challenge; WeakThis->bHasCachedChallenge = true; WeakThis->RetryWithAuth(Command, Challenge, OnComplete); } else { UE_LOGF(LogTemp, Warning, "Failed to parse Digest challenge"); if (OnComplete) { OnComplete(false, FString()); } } } else if (Resp->GetResponseCode() == 200) { // Success without auth (unlikely for Sound Devices) if (OnComplete) { OnComplete(true, Resp->GetContentAsString()); } } else { UE_LOGF(LogTemp, Warning, "HTTP error: %d", Resp->GetResponseCode()); if (OnComplete) { OnComplete(false, FString()); } } } else { UE_LOGF(LogTemp, Warning, "HTTP request failed for command: %ls", *Command); if (OnComplete) { OnComplete(false, FString()); } } })
384 Вызывает Request->ProcessRequest()
```

<a id="sym-886737"></a>

## ULiveLinkSoundDeviceBase::SendCommand::__anon7931ee2c0902

Plugins/VirtualProduction/LiveLinkSoundDevice/Source/LiveLinkSoundDevice/Private/LiveLinkSoundDeviceBase.cpp, строка 326 · function

```
ULiveLinkSoundDeviceBase::SendCommand::__anon7931ee2c0902(FHttpRequestPtr Req, FHttpResponsePtr Resp, bool bWasSuccessful)
```

Лямбда AST · строки 326–382

```
325 Захват лямбды — [WeakThis, Command, OnComplete]
327 Если (!WeakThis.IsValid())
329   Завершает вызов без значения
332 Если (bWasSuccessful && Resp.IsValid())
334   Если (Resp->GetResponseCode() == 401)
337     Объявляет — FString AuthHeader = Resp->GetHeader(TEXT("WWW-Authenticate"));
338     Объявляет — FDigestChallenge Challenge;
340     Если (FHttpDigestAuthHelper::ParseDigestChallenge(AuthHeader, Challenge))
343       Записывает в WeakThis->CachedChallenge значение Challenge
344       Записывает в WeakThis->bHasCachedChallenge значение true
346       Вызывает WeakThis->RetryWithAuth(Command, Challenge, OnComplete)
348     Иначе
350       Вызывает UE_LOGF(LogTemp, Warning, "Failed to parse Digest challenge")
351       Если (OnComplete)
353         Вызывает OnComplete(false, FString())
357   Иначе
357     Если (Resp->GetResponseCode() == 200)
360       Если (OnComplete)
362         Вызывает OnComplete(true, Resp->GetContentAsString())
365     Иначе
367       Вызывает UE_LOGF(LogTemp, Warning, "HTTP error: %d", Resp->GetResponseCode())
368       Если (OnComplete)
370         Вызывает OnComplete(false, FString())
374 Иначе
376   Вызывает UE_LOGF(LogTemp, Warning, "HTTP request failed for command: %ls", *Command)
377   Если (OnComplete)
379     Вызывает OnComplete(false, FString())
```

<a id="sym-886738"></a>

## ULiveLinkSoundDeviceBase::RetryWithAuth

Plugins/VirtualProduction/LiveLinkSoundDevice/Source/LiveLinkSoundDevice/Private/LiveLinkSoundDeviceBase.cpp, строка 387 · function

```
void ULiveLinkSoundDeviceBase::RetryWithAuth(const FString & Command,const FDigestChallenge & Challenge,TFunction<void (bool,const FString &)> OnComplete)
```

AST · строки 387–431

```
389 Объявляет — const ULiveLinkSoundDeviceSettings* DeviceSettings = GetDeviceSettings<ULiveLinkSoundDeviceSettings>();
390 Объявляет — TWeakObjectPtr<ULiveLinkSoundDeviceBase> WeakThis(this);
392 Объявляет — TSharedRef<IHttpRequest> Request = CreateRequest(Command);
394 Объявляет — FString AuthValue = FHttpDigestAuthHelper::GenerateDigestResponse( DeviceSettings->Username, DeviceSettings->Password, Request->GetVerb(), GetRequestURI(Command), Challenge);
401 Вызывает Request->SetHeader(TEXT("Authorization"), AuthValue)
402 Вызывает Request->OnProcessRequestComplete().BindLambda( [WeakThis, OnComplete](FHttpRequestPtr Req, FHttpResponsePtr Resp, bool bWasSuccessful) { if (!WeakThis.IsValid()) { return; } if (bWasSuccessful && Resp.IsValid() && Resp->GetResponseCode() == 200) { if (OnComplete) { OnComplete(true, Resp->GetContentAsString()); } } else { if (Resp.IsValid()) { UE_LOGF(LogTemp, Warning, "Authenticated request failed: %d", Resp->GetResponseCode()); } if (OnComplete) { OnComplete(false, FString()); } } })
430 Вызывает Request->ProcessRequest()
```

<a id="sym-886739"></a>

## ULiveLinkSoundDeviceBase::RetryWithAuth::__anon7931ee2c0a02

Plugins/VirtualProduction/LiveLinkSoundDevice/Source/LiveLinkSoundDevice/Private/LiveLinkSoundDeviceBase.cpp, строка 404 · function

```
ULiveLinkSoundDeviceBase::RetryWithAuth::__anon7931ee2c0a02(FHttpRequestPtr Req, FHttpResponsePtr Resp, bool bWasSuccessful)
```

Лямбда AST · строки 404–428

```
403 Захват лямбды — [WeakThis, OnComplete]
405 Если (!WeakThis.IsValid())
407   Завершает вызов без значения
410 Если (bWasSuccessful && Resp.IsValid() && Resp->GetResponseCode() == 200)
412   Если (OnComplete)
414     Вызывает OnComplete(true, Resp->GetContentAsString())
417 Иначе
419   Если (Resp.IsValid())
421     Вызывает UE_LOGF(LogTemp, Warning, "Authenticated request failed: %d", Resp->GetResponseCode())
423   Если (OnComplete)
425     Вызывает OnComplete(false, FString())
```

<a id="sym-886740"></a>

## ULiveLinkSoundDeviceBase::GetTransportState

Plugins/VirtualProduction/LiveLinkSoundDevice/Source/LiveLinkSoundDevice/Private/LiveLinkSoundDeviceBase.cpp, строка 433 · function

```
void ULiveLinkSoundDeviceBase::GetTransportState(TFunction<void (bool bSuccess,const FString & StateText)> OnComplete)
```

AST · строки 433–469

```
435 Вызывает SendCommand(TEXT("transport"), [OnComplete](bool bSuccess, const FString& Response) { if (!bSuccess) { if (OnComplete) { OnComplete(false, FString()); } return; } // Parse JSON: {"Transport": "rec"|"stop"} TSharedPtr<FJsonObject> JsonObject; TSharedRef<TJsonReader<>> Reader = TJsonReaderFactory<>::Create(Response); if (FJsonSerializer::Deserialize(Reader, JsonObject) && JsonObject.IsValid()) { FString TransportState; if (JsonObject->TryGetStringField(TEXT("Transport"), TransportState)) { if (OnComplete) { OnComplete(true, TransportState); } return; } } UE_LOGF(LogTemp, Warning, "Failed to parse transport state from response: %ls", *Response); if (OnComplete) { OnComplete(false, FString()); } })
```

<a id="sym-886741"></a>

## ULiveLinkSoundDeviceBase::GetTransportState::__anon7931ee2c0b02

Plugins/VirtualProduction/LiveLinkSoundDevice/Source/LiveLinkSoundDevice/Private/LiveLinkSoundDeviceBase.cpp, строка 436 · function

```
ULiveLinkSoundDeviceBase::GetTransportState::__anon7931ee2c0b02(bool bSuccess, const FString& Response)
```

Лямбда AST · строки 436–468

```
435 Захват лямбды — [OnComplete]
437 Если (!bSuccess)
439   Если (OnComplete)
441     Вызывает OnComplete(false, FString())
443   Завершает вызов без значения
447 Объявляет — TSharedPtr<FJsonObject> JsonObject;
448 Объявляет — TSharedRef<TJsonReader<>> Reader = TJsonReaderFactory<>::Create(Response);
450 Если (FJsonSerializer::Deserialize(Reader, JsonObject) && JsonObject.IsValid())
452   Объявляет — FString TransportState;
453   Если (JsonObject->TryGetStringField(TEXT("Transport"), TransportState))
455     Если (OnComplete)
457       Вызывает OnComplete(true, TransportState)
459     Завершает вызов без значения
463 Вызывает UE_LOGF(LogTemp, Warning, "Failed to parse transport state from response: %ls", *Response)
464 Если (OnComplete)
466   Вызывает OnComplete(false, FString())
```

<a id="sym-886742"></a>

## ULiveLinkSoundDeviceBase::SetSetting

Plugins/VirtualProduction/LiveLinkSoundDevice/Source/LiveLinkSoundDevice/Private/LiveLinkSoundDeviceBase.cpp, строка 471 · function

```
void ULiveLinkSoundDeviceBase::SetSetting(const FString & Key,const FString & Value,TFunction<void (bool bSuccess)> OnComplete)
```

AST · строки 471–484

```
474 Объявляет — FString EncodedValue = FGenericPlatformHttp::UrlEncode(Value);
475 Объявляет — FString Command = FString::Printf(TEXT("setsetting/%s=%s"), *Key, *EncodedValue);
477 Вызывает SendCommand(Command, [OnComplete](bool bSuccess, const FString& Response) { if (OnComplete) { OnComplete(bSuccess); } })
```

<a id="sym-886743"></a>

## ULiveLinkSoundDeviceBase::SetSetting::__anon7931ee2c0c02

Plugins/VirtualProduction/LiveLinkSoundDevice/Source/LiveLinkSoundDevice/Private/LiveLinkSoundDeviceBase.cpp, строка 478 · function

```
ULiveLinkSoundDeviceBase::SetSetting::__anon7931ee2c0c02(bool bSuccess, const FString& Response)
```

Лямбда AST · строки 478–483

```
477 Захват лямбды — [OnComplete]
479 Если (OnComplete)
481   Вызывает OnComplete(bSuccess)
```

<a id="sym-886744"></a>

## ULiveLinkSoundDeviceBase::ConfigureDrivesForRecording

Plugins/VirtualProduction/LiveLinkSoundDevice/Source/LiveLinkSoundDevice/Private/LiveLinkSoundDeviceBase.cpp, строка 486 · function

```
void ULiveLinkSoundDeviceBase::ConfigureDrivesForRecording()
```

AST · строки 486–494

```
489 Цикл — for (int32 i = 1; i <= 4; i++)
491   Объявляет — FString Key = FString::Printf(TEXT("RecordToDrive%d"), i);
492   Вызывает SetSetting(Key, TEXT("Record"), [](bool) {})
```

<a id="sym-886745"></a>

## ULiveLinkSoundDeviceBase::ConfigureDrivesForRecording::__anon7931ee2c0d02

Plugins/VirtualProduction/LiveLinkSoundDevice/Source/LiveLinkSoundDevice/Private/LiveLinkSoundDeviceBase.cpp, строка 492 · function

```
ULiveLinkSoundDeviceBase::ConfigureDrivesForRecording::__anon7931ee2c0d02(bool)
```

Лямбда AST · строки 492–492

```
492 Захват лямбды — []
492 Пустое тело функции.
```

<a id="sym-886746"></a>

## ULiveLinkSoundDeviceBase::PollTransportState

Plugins/VirtualProduction/LiveLinkSoundDevice/Source/LiveLinkSoundDevice/Private/LiveLinkSoundDeviceBase.cpp, строка 496 · function

```
void ULiveLinkSoundDeviceBase::PollTransportState()
```

AST · строки 496–524

```
498 Если (bPollingRequestInFlight)
500   Завершает вызов без значения
504 Если (FPlatformTime::Seconds() - PollingStartTime > PollingTimeoutSeconds)
506   Вызывает UE_LOGF(LogTemp, Warning, "Transport state polling timeout")
507   Записывает в CurrentPollingOperation значение EPollingOperation::None
508   Записывает в bPollingRequestInFlight значение false
509   Завершает вызов без значения
512 Записывает в bPollingRequestInFlight значение true
514 Объявляет — TWeakObjectPtr<ULiveLinkSoundDeviceBase> WeakThis(this);
515 Вызывает GetTransportState([WeakThis](bool bSuccess, const FString& StateText) { if (!WeakThis.IsValid()) { return; } WeakThis->OnTransportStateReceived(bSuccess, StateText); })
```

<a id="sym-886747"></a>

## ULiveLinkSoundDeviceBase::PollTransportState::__anon7931ee2c0e02

Plugins/VirtualProduction/LiveLinkSoundDevice/Source/LiveLinkSoundDevice/Private/LiveLinkSoundDeviceBase.cpp, строка 516 · function

```
ULiveLinkSoundDeviceBase::PollTransportState::__anon7931ee2c0e02(bool bSuccess, const FString& StateText)
```

Лямбда AST · строки 516–523

```
515 Захват лямбды — [WeakThis]
517 Если (!WeakThis.IsValid())
519   Завершает вызов без значения
522 Вызывает WeakThis->OnTransportStateReceived(bSuccess, StateText)
```

<a id="sym-886748"></a>

## ULiveLinkSoundDeviceBase::OnTransportStateReceived

Plugins/VirtualProduction/LiveLinkSoundDevice/Source/LiveLinkSoundDevice/Private/LiveLinkSoundDeviceBase.cpp, строка 526 · function

```
void ULiveLinkSoundDeviceBase::OnTransportStateReceived(bool bSuccess,const FString & StateText)
```

AST · строки 526–561

```
528 Записывает в bPollingRequestInFlight значение false
530 Если (!bSuccess)
532   Записывает в CurrentPollingOperation значение EPollingOperation::None
533   Завершает вызов без значения
536 Объявляет — bool bComplete = false;
538 Если (CurrentPollingOperation == EPollingOperation::WaitingForRecording)
540   Если (StateText.Equals(TEXT("rec"), ESearchCase::IgnoreCase))
542     Записывает в bIsRecording значение true
543     Записывает в bComplete значение true
544     Вызывает UE_LOGF(LogTemp, Log, "Recording started")
547 Иначе
547   Если (CurrentPollingOperation == EPollingOperation::WaitingForIdle)
549     Если (StateText.Equals(TEXT("stop"), ESearchCase::IgnoreCase))
551       Записывает в bIsRecording значение false
552       Записывает в bComplete значение true
553       Вызывает OnRecordingStopped()
557 Если (bComplete)
559   Записывает в CurrentPollingOperation значение EPollingOperation::None
```

<a id="sym-886749"></a>

## ULiveLinkSoundDeviceBase::OnRecordingStopped

Plugins/VirtualProduction/LiveLinkSoundDevice/Source/LiveLinkSoundDevice/Private/LiveLinkSoundDeviceBase.cpp, строка 563 · function

```
void ULiveLinkSoundDeviceBase::OnRecordingStopped()
```

AST · строки 563–595

```
565 Вызывает UE_LOGF(LogTemp, Log, "Recording stopped, retrieving file metadata...")
567 Объявляет — TWeakObjectPtr<ULiveLinkSoundDeviceBase> WeakThis(this);
570 Вызывает SendCommand(TEXT("invoke/RemoteApi/currentRecordTake()"), [WeakThis](bool bSuccess, const FString& Response) { if (!WeakThis.IsValid() || !bSuccess) { return; } // Parse JSON: {"String": "/HD1/..."} TSharedPtr<FJsonObject> JsonObject; TSharedRef<TJsonReader<>> Reader = TJsonReaderFactory<>::Create(Response); if (FJsonSerializer::Deserialize(Reader, JsonObject) && JsonObject.IsValid()) { FString Path; if (JsonObject->TryGetStringField(TEXT("String"), Path)) { // Normalize path FString NormalizedPath = NormalizeFilePath(Path); UE_LOGF(LogTemp, Log, "Recording path: %ls", *NormalizedPath); // Retrieve file metadata WeakThis->RetrieveFileMetadata(Path); } } })
```

<a id="sym-886750"></a>

## ULiveLinkSoundDeviceBase::OnRecordingStopped::__anon7931ee2c0f02

Plugins/VirtualProduction/LiveLinkSoundDevice/Source/LiveLinkSoundDevice/Private/LiveLinkSoundDeviceBase.cpp, строка 571 · function

```
ULiveLinkSoundDeviceBase::OnRecordingStopped::__anon7931ee2c0f02(bool bSuccess, const FString& Response)
```

Лямбда AST · строки 571–594

```
570 Захват лямбды — [WeakThis]
572 Если (!WeakThis.IsValid() || !bSuccess)
574   Завершает вызов без значения
578 Объявляет — TSharedPtr<FJsonObject> JsonObject;
579 Объявляет — TSharedRef<TJsonReader<>> Reader = TJsonReaderFactory<>::Create(Response);
581 Если (FJsonSerializer::Deserialize(Reader, JsonObject) && JsonObject.IsValid())
583   Объявляет — FString Path;
584   Если (JsonObject->TryGetStringField(TEXT("String"), Path))
587     Объявляет — FString NormalizedPath = NormalizeFilePath(Path);
588     Вызывает UE_LOGF(LogTemp, Log, "Recording path: %ls", *NormalizedPath)
591     Вызывает WeakThis->RetrieveFileMetadata(Path)
```

<a id="sym-886751"></a>

## ULiveLinkSoundDeviceBase::RetrieveFileMetadata

Plugins/VirtualProduction/LiveLinkSoundDevice/Source/LiveLinkSoundDevice/Private/LiveLinkSoundDeviceBase.cpp, строка 597 · function

```
void ULiveLinkSoundDeviceBase::RetrieveFileMetadata(const FString & FilePath)
```

AST · строки 597–630

```
599 Объявляет — FString Command = FString::Printf(TEXT("filedetails%s"), *FilePath);
601 Вызывает SendCommand(Command, [FilePath](bool bSuccess, const FString& Response) { if (!bSuccess) { return; } // Parse JSON: {"FileDetails": {"timecodeStart": "...", "duration": ...}} TSharedPtr<FJsonObject> JsonObject; TSharedRef<TJsonReader<>> Reader = TJsonReaderFactory<>::Create(Response); if (FJsonSerializer::Deserialize(Reader, JsonObject) && JsonObject.IsValid()) { const TSharedPtr<FJsonObject>* FileDetailsPtr; if (JsonObject->TryGetObjectField(TEXT("FileDetails"), FileDetailsPtr)) { const TSharedPtr<FJsonObject>& FileDetails = *FileDetailsPtr; FString TimecodeStart; double Duration = 0.0; FileDetails->TryGetStringField(TEXT("timecodeStart"), TimecodeStart); FileDetails->TryGetNumberField(TEXT("duration"), Duration); UE_LOGF(LogTemp, Log, "File metadata - TC Start: %ls, Duration: %.2fs", *TimecodeStart, Duration); } } })
```

<a id="sym-886752"></a>

## ULiveLinkSoundDeviceBase::RetrieveFileMetadata::__anon7931ee2c1002

Plugins/VirtualProduction/LiveLinkSoundDevice/Source/LiveLinkSoundDevice/Private/LiveLinkSoundDeviceBase.cpp, строка 602 · function

```
ULiveLinkSoundDeviceBase::RetrieveFileMetadata::__anon7931ee2c1002(bool bSuccess, const FString& Response)
```

Лямбда AST · строки 602–629

```
601 Захват лямбды — [FilePath]
603 Если (!bSuccess)
605   Завершает вызов без значения
609 Объявляет — TSharedPtr<FJsonObject> JsonObject;
610 Объявляет — TSharedRef<TJsonReader<>> Reader = TJsonReaderFactory<>::Create(Response);
612 Если (FJsonSerializer::Deserialize(Reader, JsonObject) && JsonObject.IsValid())
614   Объявляет — const TSharedPtr<FJsonObject>* FileDetailsPtr;
615   Если (JsonObject->TryGetObjectField(TEXT("FileDetails"), FileDetailsPtr))
617     Объявляет — const TSharedPtr<FJsonObject>& FileDetails = *FileDetailsPtr;
619     Объявляет — FString TimecodeStart;
620     Объявляет — double Duration = 0.0;
622     Вызывает FileDetails->TryGetStringField(TEXT("timecodeStart"), TimecodeStart)
623     Вызывает FileDetails->TryGetNumberField(TEXT("duration"), Duration)
625     Вызывает UE_LOGF(LogTemp, Log, "File metadata - TC Start: %ls, Duration: %.2fs", *TimecodeStart, Duration)
```

<a id="sym-886753"></a>

## ULiveLinkSoundDeviceBase::NormalizeFilePath

Plugins/VirtualProduction/LiveLinkSoundDevice/Source/LiveLinkSoundDevice/Private/LiveLinkSoundDeviceBase.cpp, строка 632 · function

```
FString ULiveLinkSoundDeviceBase::NormalizeFilePath(const FString & Path)
```

AST · строки 632–645

```
634 Объявляет — FString Result = Path;
637 Цикл — for (int32 i = 1; i <= 4; i++)
639   Объявляет — FString OldPattern = FString::Printf(TEXT("/HD%d/"), i);
640   Объявляет — FString NewPattern = FString::Printf(TEXT("/Drive_%d/"), i);
641   Записывает в Result значение Result.Replace(*OldPattern, *NewPattern)
644 Возвращает Result
```

<a id="sym-886754"></a>

## ULiveLinkSoundDeviceBase::DeviceTick

Plugins/VirtualProduction/LiveLinkSoundDevice/Source/LiveLinkSoundDevice/Private/LiveLinkSoundDeviceBase.cpp, строка 647 · function

```
bool ULiveLinkSoundDeviceBase::DeviceTick(float DeltaTime)
```

AST · строки 647–667

```
650 Если (ConnectionStatus == ELiveLinkDeviceConnectionStatus::Disconnected)
652   Обновляет ReconnectionTimeAccumulator операцией += с DeltaTime
653   Если (ReconnectionTimeAccumulator >= ReconnectionIntervalSeconds)
655     Записывает в ReconnectionTimeAccumulator значение 0.0f
656     Вызывает AttemptReconnection()
661 Если (CurrentPollingOperation != EPollingOperation::None)
663   Вызывает PollTransportState()
666 Возвращает true
```

<a id="sym-886755"></a>

## ULiveLinkSoundDeviceBase::AttemptReconnection

Plugins/VirtualProduction/LiveLinkSoundDevice/Source/LiveLinkSoundDevice/Private/LiveLinkSoundDeviceBase.cpp, строка 669 · function

```
void ULiveLinkSoundDeviceBase::AttemptReconnection()
```

AST · строки 669–676

```
671 Если (ConnectionStatus == ELiveLinkDeviceConnectionStatus::Disconnected)
673   Вызывает UE_LOGF(LogTemp, Log, "Attempting reconnection to Sound Devices...")
674   Вызывает Connect_Implementation()
```

<a id="sym-886756"></a>

## ULiveLinkSoundDeviceBase::HandleSlateNameChanged

Plugins/VirtualProduction/LiveLinkSoundDevice/Source/LiveLinkSoundDevice/Private/LiveLinkSoundDeviceBase.cpp, строка 678 · function

```
void ULiveLinkSoundDeviceBase::HandleSlateNameChanged(FStringView InSlateName)
```

AST · строки 678–686

```
680 Если (ConnectionStatus == ELiveLinkDeviceConnectionStatus::Connected)
682   Объявляет — FString Slate(InSlateName);
683   Вызывает UE_LOGF(LogTemp, Log, "Slate name changed to: %ls", *Slate)
684   Вызывает SetSetting(TEXT("SceneName"), Slate, [](bool) {})
```

<a id="sym-886757"></a>

## ULiveLinkSoundDeviceBase::HandleSlateNameChanged::__anon7931ee2c1102

Plugins/VirtualProduction/LiveLinkSoundDevice/Source/LiveLinkSoundDevice/Private/LiveLinkSoundDeviceBase.cpp, строка 684 · function

```
ULiveLinkSoundDeviceBase::HandleSlateNameChanged::__anon7931ee2c1102(bool)
```

Лямбда AST · строки 684–684

```
684 Захват лямбды — []
684 Пустое тело функции.
```

<a id="sym-886758"></a>

## ULiveLinkSoundDeviceBase::HandleTakeNumberChanged

Plugins/VirtualProduction/LiveLinkSoundDevice/Source/LiveLinkSoundDevice/Private/LiveLinkSoundDeviceBase.cpp, строка 688 · function

```
void ULiveLinkSoundDeviceBase::HandleTakeNumberChanged(int32 InTakeNumber)
```

AST · строки 688–695

```
690 Если (ConnectionStatus == ELiveLinkDeviceConnectionStatus::Connected)
692   Вызывает UE_LOGF(LogTemp, Log, "Take number changed to: %d", InTakeNumber)
693   Вызывает SetSetting(TEXT("TakeNumber"), FString::FromInt(InTakeNumber), [](bool) {})
```

<a id="sym-886759"></a>

## ULiveLinkSoundDeviceBase::HandleTakeNumberChanged::__anon7931ee2c1202

Plugins/VirtualProduction/LiveLinkSoundDevice/Source/LiveLinkSoundDevice/Private/LiveLinkSoundDeviceBase.cpp, строка 693 · function

```
ULiveLinkSoundDeviceBase::HandleTakeNumberChanged::__anon7931ee2c1202(bool)
```

Лямбда AST · строки 693–693

```
693 Захват лямбды — []
693 Пустое тело функции.
```

<a id="sym-886760"></a>

## FLiveLinkSoundDeviceModule::StartupModule

Plugins/VirtualProduction/LiveLinkSoundDevice/Source/LiveLinkSoundDevice/Private/LiveLinkSoundDeviceModule.cpp, строка 8 · function

```
void FLiveLinkSoundDeviceModule::StartupModule()
```

AST · строки 8–10

```
9 Пустое тело функции.
```

<a id="sym-886761"></a>

## FLiveLinkSoundDeviceModule::ShutdownModule

Plugins/VirtualProduction/LiveLinkSoundDevice/Source/LiveLinkSoundDevice/Private/LiveLinkSoundDeviceModule.cpp, строка 12 · function

```
void FLiveLinkSoundDeviceModule::ShutdownModule()
```

AST · строки 12–14

```
13 Пустое тело функции.
```

<a id="sym-886762"></a>

## FHttpDigestAuthHelper::ParseDigestChallenge

Plugins/VirtualProduction/LiveLinkSoundDevice/Source/LiveLinkSoundDevice/Public/HttpDigestAuth.h, строка 31 · prototype

```
bool FHttpDigestAuthHelper::ParseDigestChallenge(const FString & AuthHeader,FDigestChallenge & OutChallenge)
```

[Разбор связанной реализации](symbols-0887.md#sym-886704)

Комментарий исходника

```
Parse WWW-Authenticate header from 401 response
@param AuthHeader The WWW-Authenticate header value
@param OutChallenge Parsed challenge data
@return true if parsing succeeded
```

<a id="sym-886763"></a>

## FHttpDigestAuthHelper::GenerateDigestResponse

Plugins/VirtualProduction/LiveLinkSoundDevice/Source/LiveLinkSoundDevice/Public/HttpDigestAuth.h, строка 42 · prototype

```
FString FHttpDigestAuthHelper::GenerateDigestResponse(const FString & Username,const FString & Password,const FString & Method,const FString & URI,const FDigestChallenge & Challenge)
```

[Разбор связанной реализации](symbols-0887.md#sym-886705)

Комментарий исходника

```
Generate Authorization header value for authenticated request
@param Username Username for authentication
@param Password Password for authentication
@param Method HTTP method (GET, POST, etc.)
@param URI Request URI path
@param Challenge Challenge data from server
@return Authorization header value (includes "Digest " prefix)
```

<a id="sym-886764"></a>

## FHttpDigestAuthHelper::ComputeMD5Hash

Plugins/VirtualProduction/LiveLinkSoundDevice/Source/LiveLinkSoundDevice/Public/HttpDigestAuth.h, строка 55 · prototype

```
FString FHttpDigestAuthHelper::ComputeMD5Hash(const FString & Input)
```

[Разбор связанной реализации](symbols-0887.md#sym-886706)

Комментарий исходника

```
Compute MD5 hash of input string
@param Input String to hash
@return Lowercase hex string of MD5 digest
```

<a id="sym-886765"></a>

## FHttpDigestAuthHelper::GenerateNonce

Plugins/VirtualProduction/LiveLinkSoundDevice/Source/LiveLinkSoundDevice/Public/HttpDigestAuth.h, строка 61 · prototype

```
FString FHttpDigestAuthHelper::GenerateNonce()
```

[Разбор связанной реализации](symbols-0887.md#sym-886707)

Комментарий исходника

```
Generate random nonce for client
@return Hex string nonce
```

<a id="sym-886766"></a>

## FHttpDigestAuthHelper::ParseHeaderPair

Plugins/VirtualProduction/LiveLinkSoundDevice/Source/LiveLinkSoundDevice/Public/HttpDigestAuth.h, строка 70 · prototype

```
bool FHttpDigestAuthHelper::ParseHeaderPair(const FString & Pair,FString & OutKey,FString & OutValue)
```

[Разбор связанной реализации](symbols-0887.md#sym-886708)

Комментарий исходника

```
Parse key=value or key="value" pair from header
@param Pair String containing key=value
@param OutKey Extracted key
@param OutValue Extracted value (quotes removed)
@return true if parsing succeeded
```

<a id="sym-886767"></a>

## ULiveLinkSoundDeviceBase::GetSettingsClass

Plugins/VirtualProduction/LiveLinkSoundDevice/Source/LiveLinkSoundDevice/Public/LiveLinkSoundDeviceBase.h, строка 29 · prototype

```
TSubclassOf<ULiveLinkDeviceSettings> ULiveLinkSoundDeviceBase::GetSettingsClass() const
```

[Разбор связанной реализации](symbols-0887.md#sym-886709)

Комментарий исходника

```
~ Begin ULiveLinkDevice interface
```

<a id="sym-886768"></a>

## ULiveLinkSoundDeviceBase::GetDeviceHealth

Plugins/VirtualProduction/LiveLinkSoundDevice/Source/LiveLinkSoundDevice/Public/LiveLinkSoundDeviceBase.h, строка 30 · prototype

```
EDeviceHealth ULiveLinkSoundDeviceBase::GetDeviceHealth() const
```

[Разбор связанной реализации](symbols-0887.md#sym-886710)

<a id="sym-886769"></a>

## ULiveLinkSoundDeviceBase::GetHealthText

Plugins/VirtualProduction/LiveLinkSoundDevice/Source/LiveLinkSoundDevice/Public/LiveLinkSoundDeviceBase.h, строка 31 · prototype

```
FText ULiveLinkSoundDeviceBase::GetHealthText() const
```

[Разбор связанной реализации](symbols-0887.md#sym-886711)

<a id="sym-886770"></a>

## ULiveLinkSoundDeviceBase::OnDeviceAdded

Plugins/VirtualProduction/LiveLinkSoundDevice/Source/LiveLinkSoundDevice/Public/LiveLinkSoundDeviceBase.h, строка 32 · prototype

```
void ULiveLinkSoundDeviceBase::OnDeviceAdded()
```

[Разбор связанной реализации](symbols-0887.md#sym-886712)

<a id="sym-886771"></a>

## ULiveLinkSoundDeviceBase::OnDeviceRemoved

Plugins/VirtualProduction/LiveLinkSoundDevice/Source/LiveLinkSoundDevice/Public/LiveLinkSoundDeviceBase.h, строка 33 · prototype

```
void ULiveLinkSoundDeviceBase::OnDeviceRemoved()
```

[Разбор связанной реализации](symbols-0887.md#sym-886713)

<a id="sym-886772"></a>

## ULiveLinkSoundDeviceBase::OnSettingChanged

Plugins/VirtualProduction/LiveLinkSoundDevice/Source/LiveLinkSoundDevice/Public/LiveLinkSoundDeviceBase.h, строка 34 · prototype

```
void ULiveLinkSoundDeviceBase::OnSettingChanged(const FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0887.md#sym-886714)

<a id="sym-886773"></a>

## ULiveLinkSoundDeviceBase::GetConnectionStatus_Implementation

Plugins/VirtualProduction/LiveLinkSoundDevice/Source/LiveLinkSoundDevice/Public/LiveLinkSoundDeviceBase.h, строка 38 · prototype

```
ELiveLinkDeviceConnectionStatus ULiveLinkSoundDeviceBase::GetConnectionStatus_Implementation() const
```

[Разбор связанной реализации](symbols-0887.md#sym-886715)

Комментарий исходника

```
~ Begin ILiveLinkDeviceCapability_Connection interface
```

<a id="sym-886774"></a>

## ULiveLinkSoundDeviceBase::GetHardwareId_Implementation

Plugins/VirtualProduction/LiveLinkSoundDevice/Source/LiveLinkSoundDevice/Public/LiveLinkSoundDeviceBase.h, строка 39 · prototype

```
FString ULiveLinkSoundDeviceBase::GetHardwareId_Implementation() const
```

[Разбор связанной реализации](symbols-0887.md#sym-886716)

<a id="sym-886775"></a>

## ULiveLinkSoundDeviceBase::SetHardwareId_Implementation

Plugins/VirtualProduction/LiveLinkSoundDevice/Source/LiveLinkSoundDevice/Public/LiveLinkSoundDeviceBase.h, строка 40 · prototype

```
bool ULiveLinkSoundDeviceBase::SetHardwareId_Implementation(const FString & HardwareID)
```

[Разбор связанной реализации](symbols-0887.md#sym-886717)

<a id="sym-886776"></a>

## ULiveLinkSoundDeviceBase::CanSetHardwareId_Implementation

Plugins/VirtualProduction/LiveLinkSoundDevice/Source/LiveLinkSoundDevice/Public/LiveLinkSoundDeviceBase.h, строка 41 · prototype

```
bool ULiveLinkSoundDeviceBase::CanSetHardwareId_Implementation()
```

[Разбор связанной реализации](symbols-0887.md#sym-886718)

<a id="sym-886777"></a>

## ULiveLinkSoundDeviceBase::Connect_Implementation

Plugins/VirtualProduction/LiveLinkSoundDevice/Source/LiveLinkSoundDevice/Public/LiveLinkSoundDeviceBase.h, строка 42 · prototype

```
bool ULiveLinkSoundDeviceBase::Connect_Implementation()
```

[Разбор связанной реализации](symbols-0887.md#sym-886719)

<a id="sym-886778"></a>

## ULiveLinkSoundDeviceBase::Disconnect_Implementation

Plugins/VirtualProduction/LiveLinkSoundDevice/Source/LiveLinkSoundDevice/Public/LiveLinkSoundDeviceBase.h, строка 43 · prototype

```
bool ULiveLinkSoundDeviceBase::Disconnect_Implementation()
```

[Разбор связанной реализации](symbols-0887.md#sym-886723)

<a id="sym-886779"></a>

## ULiveLinkSoundDeviceBase::StartRecording_Implementation

Plugins/VirtualProduction/LiveLinkSoundDevice/Source/LiveLinkSoundDevice/Public/LiveLinkSoundDeviceBase.h, строка 47 · prototype

```
bool ULiveLinkSoundDeviceBase::StartRecording_Implementation()
```

[Разбор связанной реализации](symbols-0887.md#sym-886724)

Комментарий исходника

```
~ Begin ILiveLinkDeviceCapability_Recording interface
```

<a id="sym-886780"></a>

## ULiveLinkSoundDeviceBase::StopRecording_Implementation

Plugins/VirtualProduction/LiveLinkSoundDevice/Source/LiveLinkSoundDevice/Public/LiveLinkSoundDeviceBase.h, строка 48 · prototype

```
bool ULiveLinkSoundDeviceBase::StopRecording_Implementation()
```

[Разбор связанной реализации](symbols-0887.md#sym-886729)

<a id="sym-886781"></a>

## ULiveLinkSoundDeviceBase::IsRecording_Implementation

Plugins/VirtualProduction/LiveLinkSoundDevice/Source/LiveLinkSoundDevice/Public/LiveLinkSoundDeviceBase.h, строка 49 · prototype

```
bool ULiveLinkSoundDeviceBase::IsRecording_Implementation() const
```

[Разбор связанной реализации](symbols-0887.md#sym-886731)

<a id="sym-886782"></a>

## ULiveLinkSoundDeviceBase::GetBaseUrl

Plugins/VirtualProduction/LiveLinkSoundDevice/Source/LiveLinkSoundDevice/Public/LiveLinkSoundDeviceBase.h, строка 54 · prototype

```
FString ULiveLinkSoundDeviceBase::GetBaseUrl() const
```

[Разбор связанной реализации](symbols-0887.md#sym-886732)

Комментарий исходника

```
Build base URL for Sound Devices REST API
```

<a id="sym-886783"></a>

## ULiveLinkSoundDeviceBase::GetCommandUrl

Plugins/VirtualProduction/LiveLinkSoundDevice/Source/LiveLinkSoundDevice/Public/LiveLinkSoundDeviceBase.h, строка 57 · prototype

```
FString ULiveLinkSoundDeviceBase::GetCommandUrl(const FString & Command) const
```

[Разбор связанной реализации](symbols-0887.md#sym-886733)

Комментарий исходника

```
Build full command URL
```

<a id="sym-886784"></a>

## ULiveLinkSoundDeviceBase::GetRequestURI

Plugins/VirtualProduction/LiveLinkSoundDevice/Source/LiveLinkSoundDevice/Public/LiveLinkSoundDeviceBase.h, строка 60 · prototype

```
FString ULiveLinkSoundDeviceBase::GetRequestURI(const FString & Command) const
```

[Разбор связанной реализации](symbols-0887.md#sym-886734)

Комментарий исходника

```
Get URI path for authentication (without host/port)
```

<a id="sym-886785"></a>

## ULiveLinkSoundDeviceBase::SendCommand

Plugins/VirtualProduction/LiveLinkSoundDevice/Source/LiveLinkSoundDevice/Public/LiveLinkSoundDeviceBase.h, строка 63 · prototype

```
void ULiveLinkSoundDeviceBase::SendCommand(const FString & Command,TFunction<void (bool bSuccess,const FString & Response)> OnComplete)
```

[Разбор связанной реализации](symbols-0887.md#sym-886736)

Комментарий исходника

```
Send authenticated command to device
```

<a id="sym-886786"></a>

## ULiveLinkSoundDeviceBase::CreateRequest

Plugins/VirtualProduction/LiveLinkSoundDevice/Source/LiveLinkSoundDevice/Public/LiveLinkSoundDeviceBase.h, строка 66 · prototype

```
TSharedRef<class IHttpRequest> ULiveLinkSoundDeviceBase::CreateRequest(const FString & Command)
```

[Разбор связанной реализации](symbols-0887.md#sym-886735)

Комментарий исходника

```
Create HTTP request for a command
```

<a id="sym-886787"></a>

## ULiveLinkSoundDeviceBase::RetryWithAuth

Plugins/VirtualProduction/LiveLinkSoundDevice/Source/LiveLinkSoundDevice/Public/LiveLinkSoundDeviceBase.h, строка 69 · prototype

```
void ULiveLinkSoundDeviceBase::RetryWithAuth(const FString & Command,const FDigestChallenge & Challenge,TFunction<void (bool,const FString &)> OnComplete)
```

[Разбор связанной реализации](symbols-0887.md#sym-886738)

Комментарий исходника

```
Retry request with Digest authentication
```

<a id="sym-886788"></a>

## ULiveLinkSoundDeviceBase::GetTransportState

Plugins/VirtualProduction/LiveLinkSoundDevice/Source/LiveLinkSoundDevice/Public/LiveLinkSoundDeviceBase.h, строка 72 · prototype

```
void ULiveLinkSoundDeviceBase::GetTransportState(TFunction<void (bool bSuccess,const FString & StateText)> OnComplete)
```

[Разбор связанной реализации](symbols-0887.md#sym-886740)

Комментарий исходника

```
Get transport state from device
```

<a id="sym-886789"></a>

## ULiveLinkSoundDeviceBase::SetSetting

Plugins/VirtualProduction/LiveLinkSoundDevice/Source/LiveLinkSoundDevice/Public/LiveLinkSoundDeviceBase.h, строка 75 · prototype

```
void ULiveLinkSoundDeviceBase::SetSetting(const FString & Key,const FString & Value,TFunction<void (bool bSuccess)> OnComplete)
```

[Разбор связанной реализации](symbols-0887.md#sym-886742)

Комментарий исходника

```
Set device parameter (slate, take, etc.)
```

<a id="sym-886790"></a>

## ULiveLinkSoundDeviceBase::ConfigureDrivesForRecording

Plugins/VirtualProduction/LiveLinkSoundDevice/Source/LiveLinkSoundDevice/Public/LiveLinkSoundDeviceBase.h, строка 78 · prototype

```
void ULiveLinkSoundDeviceBase::ConfigureDrivesForRecording()
```

[Разбор связанной реализации](symbols-0887.md#sym-886744)

Комментарий исходника

```
Ensure all drives are in Record mode (not File Transfer)
```

<a id="sym-886791"></a>

## ULiveLinkSoundDeviceBase::PollTransportState

Plugins/VirtualProduction/LiveLinkSoundDevice/Source/LiveLinkSoundDevice/Public/LiveLinkSoundDeviceBase.h, строка 81 · prototype

```
void ULiveLinkSoundDeviceBase::PollTransportState()
```

[Разбор связанной реализации](symbols-0887.md#sym-886746)

Комментарий исходника

```
Poll transport state until target state is reached
```

<a id="sym-886792"></a>

## ULiveLinkSoundDeviceBase::OnTransportStateReceived

Plugins/VirtualProduction/LiveLinkSoundDevice/Source/LiveLinkSoundDevice/Public/LiveLinkSoundDeviceBase.h, строка 84 · prototype

```
void ULiveLinkSoundDeviceBase::OnTransportStateReceived(bool bSuccess,const FString & StateText)
```

[Разбор связанной реализации](symbols-0887.md#sym-886748)

Комментарий исходника

```
Called when transport state polling completes
```

<a id="sym-886793"></a>

## ULiveLinkSoundDeviceBase::OnRecordingStopped

Plugins/VirtualProduction/LiveLinkSoundDevice/Source/LiveLinkSoundDevice/Public/LiveLinkSoundDeviceBase.h, строка 87 · prototype

```
void ULiveLinkSoundDeviceBase::OnRecordingStopped()
```

[Разбор связанной реализации](symbols-0887.md#sym-886749)

Комментарий исходника

```
Called when recording stop is confirmed
```

<a id="sym-886794"></a>

## ULiveLinkSoundDeviceBase::RetrieveFileMetadata

Plugins/VirtualProduction/LiveLinkSoundDevice/Source/LiveLinkSoundDevice/Public/LiveLinkSoundDeviceBase.h, строка 90 · prototype

```
void ULiveLinkSoundDeviceBase::RetrieveFileMetadata(const FString & FilePath)
```

[Разбор связанной реализации](symbols-0887.md#sym-886751)

Комментарий исходника

```
Retrieve file metadata after recording
```

<a id="sym-886795"></a>

## ULiveLinkSoundDeviceBase::NormalizeFilePath

Plugins/VirtualProduction/LiveLinkSoundDevice/Source/LiveLinkSoundDevice/Public/LiveLinkSoundDeviceBase.h, строка 93 · prototype

```
FString ULiveLinkSoundDeviceBase::NormalizeFilePath(const FString & Path)
```

[Разбор связанной реализации](symbols-0887.md#sym-886753)

Комментарий исходника

```
Normalize file path from HD{i} format to Drive_{i} format
```

<a id="sym-886796"></a>

## ULiveLinkSoundDeviceBase::DeviceTick

Plugins/VirtualProduction/LiveLinkSoundDevice/Source/LiveLinkSoundDevice/Public/LiveLinkSoundDeviceBase.h, строка 96 · prototype

```
bool ULiveLinkSoundDeviceBase::DeviceTick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0887.md#sym-886754)

Комментарий исходника

```
Main device tick function (handles reconnection and polling)
```

<a id="sym-886797"></a>

## ULiveLinkSoundDeviceBase::AttemptReconnection

Plugins/VirtualProduction/LiveLinkSoundDevice/Source/LiveLinkSoundDevice/Public/LiveLinkSoundDeviceBase.h, строка 99 · prototype

```
void ULiveLinkSoundDeviceBase::AttemptReconnection()
```

[Разбор связанной реализации](symbols-0887.md#sym-886755)

Комментарий исходника

```
Attempt reconnection if disconnected
```

<a id="sym-886798"></a>

## ULiveLinkSoundDeviceBase::HandleSlateNameChanged

Plugins/VirtualProduction/LiveLinkSoundDevice/Source/LiveLinkSoundDevice/Public/LiveLinkSoundDeviceBase.h, строка 102 · prototype

```
void ULiveLinkSoundDeviceBase::HandleSlateNameChanged(FStringView InSlateName)
```

[Разбор связанной реализации](symbols-0887.md#sym-886756)

Комментарий исходника

```
Handle slate name changes from recording session
```

<a id="sym-886799"></a>

## ULiveLinkSoundDeviceBase::HandleTakeNumberChanged

Plugins/VirtualProduction/LiveLinkSoundDevice/Source/LiveLinkSoundDevice/Public/LiveLinkSoundDeviceBase.h, строка 105 · prototype

```
void ULiveLinkSoundDeviceBase::HandleTakeNumberChanged(int32 InTakeNumber)
```

[Разбор связанной реализации](symbols-0887.md#sym-886758)

Комментарий исходника

```
Handle take number changes from recording session
```

<a id="sym-886800"></a>

## DEFINE_LOG_CATEGORY

Plugins/VirtualProduction/LiveLinkVRPN/Source/LiveLinkVRPN/Private/LiveLinkVRPN.cpp, строка 7 · prototype

```
DEFINE_LOG_CATEGORY(LogLiveLinkVRPN)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-886801"></a>

## FLiveLinkVRPNModule::StartupModule

Plugins/VirtualProduction/LiveLinkVRPN/Source/LiveLinkVRPN/Private/LiveLinkVRPN.cpp, строка 9 · function

```
void FLiveLinkVRPNModule::StartupModule()
```

AST · строки 9–11

```
10 Пустое тело функции.
```

<a id="sym-886802"></a>

## FLiveLinkVRPNModule::ShutdownModule

Plugins/VirtualProduction/LiveLinkVRPN/Source/LiveLinkVRPN/Private/LiveLinkVRPN.cpp, строка 13 · function

```
void FLiveLinkVRPNModule::ShutdownModule()
```

AST · строки 13–15

```
14 Пустое тело функции.
```

<a id="sym-886803"></a>

## FLiveLinkVRPNSource::FLiveLinkVRPNSource

Plugins/VirtualProduction/LiveLinkVRPN/Source/LiveLinkVRPN/Private/LiveLinkVRPNSource.cpp, строка 14 · function

```
FLiveLinkVRPNSource::FLiveLinkVRPNSource(const FLiveLinkVRPNConnectionSettings & ConnectionSettings)
```

AST · строки 14–100

```
15 Инициализирует — : Client(nullptr) , Stopping(false) , Thread(nullptr) , IPAddress(ConnectionSettings.IPAddress) , LocalUpdateRateInHz(ConnectionSettings.LocalUpdateRateInHz) , DeviceType(ConnectionSettings.Type) , DeviceName(ConnectionSettings.DeviceName) , SubjectName(FName(ConnectionSettings.SubjectName))
24 Записывает в SourceStatus значение LOCTEXT("SourceStatus_NoData", "No data")
25 Записывает в SourceType значение LOCTEXT("SourceType_VRPN", "VRPN")
27 Объявляет — FString NewDeviceString = ConnectionSettings.DeviceName + TEXT("@") + ConnectionSettings.IPAddress;
28 Объявляет — FString NewSourceNameString = ConnectionSettings.DeviceName + TEXT("(") + DeviceTypeToString(ConnectionSettings.Type) + TEXT(")@") + ConnectionSettings.IPAddress;
29 Записывает в SourceMachineName значение FText::Format(LOCTEXT("VRPNSourceMachineName", "{0}"), FText::FromString(NewSourceNameString))
31 Записывает в VRPNDevice.RawPointer значение nullptr
33 Выбор ветви — switch (DeviceType)
35   Ветка EVRPNDeviceType::Analog
35     Если (vrpn_Analog_Remote* NewDevice = new vrpn_Analog_Remote(TCHAR_TO_ANSI(*NewDeviceString)))
37       Если (NewDevice->register_change_handler(this, &FLiveLinkVRPNSource::OnAnalogChange) != 0)
39         Операция — delete NewDevice
41       Иначе
43         Записывает в VRPNDevice.Analog значение NewDevice
46     Выходит из ближайшего цикла или switch — break;
48   Ветка EVRPNDeviceType::Dial
48     Если (vrpn_Dial_Remote* NewDevice = new vrpn_Dial_Remote(TCHAR_TO_ANSI(*NewDeviceString)))
50       Если (NewDevice->register_change_handler(this, &FLiveLinkVRPNSource::OnDialChange) != 0)
52         Операция — delete NewDevice
54       Иначе
56         Записывает в VRPNDevice.Dial значение NewDevice
59     Выходит из ближайшего цикла или switch — break;
61   Ветка EVRPNDeviceType::Button
61     Если (vrpn_Button_Remote* NewDevice = new vrpn_Button_Remote(TCHAR_TO_ANSI(*NewDeviceString)))
63       Если (NewDevice->register_change_handler(this, &FLiveLinkVRPNSource::OnButtonChange) != 0)
65         Операция — delete NewDevice
67       Иначе
69         Записывает в VRPNDevice.Button значение NewDevice
72     Выходит из ближайшего цикла или switch — break;
74   Ветка EVRPNDeviceType::Tracker
74     Если (vrpn_Tracker_Remote* NewDevice = new vrpn_Tracker_Remote(TCHAR_TO_ANSI(*NewDeviceString)))
76       Если (NewDevice->register_change_handler(this, &FLiveLinkVRPNSource::OnTrackerChange) != 0)
78         Операция — delete NewDevice
80       Иначе
82         Записывает в VRPNDevice.Tracker значение NewDevice
85     Выходит из ближайшего цикла или switch — break;
87   Ветка default
87     Вызывает UE_LOGF(LogLiveLinkVRPN, Error, "LiveLinkVRPNSource: Device type %d is invalid - this should never happen!", int(DeviceType))
88     Выходит из ближайшего цикла или switch — break;
91 Если (VRPNDevice.RawPointer != nullptr)
93   Записывает в DeferredStartDelegateHandle значение FCoreDelegates::OnEndFrame.AddRaw(this, &FLiveLinkVRPNSource::Start)
94   Вызывает UE_LOGF(LogLiveLinkVRPN, Log, "LiveLinkVRPNSource: Opened device %ls as type %ls (%d)", *DeviceName, *DeviceTypeToString(DeviceType), int(DeviceType))
96 Иначе
98   Вызывает UE_LOGF(LogLiveLinkVRPN, Error, "LiveLinkVRPNSource: Failed to create device or register change handler for device %ls as type %ls (%d)", *DeviceName, *DeviceTypeToString(DeviceType), int(DeviceType))
```

<a id="sym-886804"></a>

## FLiveLinkVRPNSource::~FLiveLinkVRPNSource

Plugins/VirtualProduction/LiveLinkVRPN/Source/LiveLinkVRPN/Private/LiveLinkVRPNSource.cpp, строка 102 · function

```
FLiveLinkVRPNSource::~FLiveLinkVRPNSource()
```

AST · строки 102–164

```
105 Если (DeferredStartDelegateHandle.IsValid())
107   Вызывает FCoreDelegates::OnEndFrame.Remove(DeferredStartDelegateHandle)
110 Вызывает Stop()
112 Если (Thread != nullptr)
114   Вызывает Thread->WaitForCompletion()
115   Операция — delete Thread
116   Записывает в Thread значение nullptr
119 Если (VRPNDevice.RawPointer != nullptr)
121   Объявляет — bool bUnregisterFailed = false;
122   Выбор ветви — switch (DeviceType)
124     Ветка EVRPNDeviceType::Analog
124       Если (VRPNDevice.Analog->unregister_change_handler(this, &FLiveLinkVRPNSource::OnAnalogChange) != 0)
126         Записывает в bUnregisterFailed значение true
128       Операция — delete VRPNDevice.Analog
129       Выходит из ближайшего цикла или switch — break;
131     Ветка EVRPNDeviceType::Dial
131       Если (VRPNDevice.Dial->unregister_change_handler(this, &FLiveLinkVRPNSource::OnDialChange) != 0)
133         Записывает в bUnregisterFailed значение true
135       Операция — delete VRPNDevice.Dial
136       Выходит из ближайшего цикла или switch — break;
138     Ветка EVRPNDeviceType::Button
138       Если (VRPNDevice.Button->unregister_change_handler(this, &FLiveLinkVRPNSource::OnButtonChange) != 0)
140         Записывает в bUnregisterFailed значение true
142       Операция — delete VRPNDevice.Button
143       Выходит из ближайшего цикла или switch — break;
145     Ветка EVRPNDeviceType::Tracker
145       Если (VRPNDevice.Tracker->unregister_change_handler(this, &FLiveLinkVRPNSource::OnTrackerChange) != 0)
147         Записывает в bUnregisterFailed значение true
149       Операция — delete VRPNDevice.Tracker
150       Выходит из ближайшего цикла или switch — break;
152     Ветка default
152       Вызывает UE_LOGF(LogLiveLinkVRPN, Error, "LiveLinkVRPNSource: Delete device type %d is invalid - this should never happen!", int(DeviceType))
153       Выходит из ближайшего цикла или switch — break;
156   Если (bUnregisterFailed)
158     Вызывает UE_LOGF(LogLiveLinkVRPN, Error, "LiveLinkVRPNSource: Failed to unregister change handler for device %ls as type %ls (%d)", *DeviceName, *DeviceTypeToString(DeviceType), int(DeviceType))
161   Записывает в VRPNDevice.RawPointer значение nullptr
162   Вызывает UE_LOGF(LogLiveLinkVRPN, Log, "LiveLinkVRPNSource: Closed device %ls as type %ls (%d)", *DeviceName, *DeviceTypeToString(DeviceType), int(DeviceType))
```

<a id="sym-886805"></a>

## FLiveLinkVRPNSource::ReceiveClient

Plugins/VirtualProduction/LiveLinkVRPN/Source/LiveLinkVRPN/Private/LiveLinkVRPNSource.cpp, строка 166 · function

```
void FLiveLinkVRPNSource::ReceiveClient(ILiveLinkClient * InClient,FGuid InSourceGuid)
```

AST · строки 166–170

```
168 Записывает в Client значение InClient
169 Записывает в SourceGuid значение InSourceGuid
```

<a id="sym-886806"></a>

## FLiveLinkVRPNSource::IsSourceStillValid

Plugins/VirtualProduction/LiveLinkVRPN/Source/LiveLinkVRPN/Private/LiveLinkVRPNSource.cpp, строка 172 · function

```
bool FLiveLinkVRPNSource::IsSourceStillValid() const
```

AST · строки 172–177

```
175 Объявляет — bool bIsSourceValid = !Stopping && (Thread != nullptr);
176 Возвращает bIsSourceValid
```

<a id="sym-886807"></a>

## FLiveLinkVRPNSource::RequestSourceShutdown

Plugins/VirtualProduction/LiveLinkVRPN/Source/LiveLinkVRPN/Private/LiveLinkVRPNSource.cpp, строка 179 · function

```
bool FLiveLinkVRPNSource::RequestSourceShutdown()
```

AST · строки 179–184

```
181 Вызывает Stop()
183 Возвращает true
```

<a id="sym-886808"></a>

## FLiveLinkVRPNSource::DeviceTypeToString

Plugins/VirtualProduction/LiveLinkVRPN/Source/LiveLinkVRPN/Private/LiveLinkVRPNSource.cpp, строка 186 · function

```
const FString & FLiveLinkVRPNSource::DeviceTypeToString(const EVRPNDeviceType InDeviceType)
```

Границы Ctags · строки 186–203

```
188 Объявляет — static const FString DeviceTypeString_Analog(TEXT("Analog"));
189 Объявляет — static const FString DeviceTypeString_Dial(TEXT("Dial"));
190 Объявляет — static const FString DeviceTypeString_Button(TEXT("Button"));
191 Объявляет — static const FString DeviceTypeString_Tracker(TEXT("Tracker"));
192 Объявляет — static const FString DeviceTypeString_Invalid(TEXT("Invalid"));
194 Выбор ветви — switch (InDeviceType)
196   Ветка EVRPNDeviceType::Analog
196     Возвращает DeviceTypeString_Analog
197   Ветка EVRPNDeviceType::Dial
197     Возвращает DeviceTypeString_Dial
198   Ветка EVRPNDeviceType::Button
198     Возвращает DeviceTypeString_Button
199   Ветка EVRPNDeviceType::Tracker
199     Возвращает DeviceTypeString_Tracker
202 Возвращает DeviceTypeString_Invalid
```

<a id="sym-886809"></a>

## FLiveLinkVRPNSource::OnAnalogChange

Plugins/VirtualProduction/LiveLinkVRPN/Source/LiveLinkVRPN/Private/LiveLinkVRPNSource.cpp, строка 205 · function

```
void VRPN_CALLBACK FLiveLinkVRPNSource::OnAnalogChange(void * UserData,vrpn_ANALOGCB const AnalogData)
```

Границы Ctags · строки 205–221

```
207 Объявляет — FLiveLinkVRPNSource* This = reinterpret_cast<FLiveLinkVRPNSource*>(UserData);
209 Если (This != nullptr)
211   Объявляет — FLiveLinkFrameDataStruct FrameData(FLiveLinkBaseFrameData::StaticStruct());
212   Объявляет — FLiveLinkBaseFrameData* BaseFrameData = FrameData.Cast<FLiveLinkBaseFrameData>();
213   Цикл — for (int32 Index = 0; Index < AnalogData.num_channel; Index++)
215     Вызывает BaseFrameData->PropertyValues.Add((float)AnalogData.channel[Index])
218   Объявляет — const int32 NumProperties = AnalogData.num_channel;
219   Вызывает This->Send(&FrameData, NumProperties)
```

<a id="sym-886810"></a>

## FLiveLinkVRPNSource::OnDialChange

Plugins/VirtualProduction/LiveLinkVRPN/Source/LiveLinkVRPN/Private/LiveLinkVRPNSource.cpp, строка 223 · function

```
void VRPN_CALLBACK FLiveLinkVRPNSource::OnDialChange(void * UserData,vrpn_DIALCB const DialData)
```

Границы Ctags · строки 223–237

```
225 Объявляет — FLiveLinkVRPNSource* This = reinterpret_cast<FLiveLinkVRPNSource*>(UserData);
227 Если (This != nullptr)
229   Объявляет — FLiveLinkFrameDataStruct FrameData(FLiveLinkBaseFrameData::StaticStruct());
230   Объявляет — FLiveLinkBaseFrameData* BaseFrameData = FrameData.Cast<FLiveLinkBaseFrameData>();
231   Вызывает BaseFrameData->PropertyValues.Add((float)DialData.dial)
232   Вызывает BaseFrameData->PropertyValues.Add((float)DialData.change)
234   Объявляет — const int32 NumProperties = 2;
235   Вызывает This->Send(&FrameData, NumProperties)
```

<a id="sym-886811"></a>

## FLiveLinkVRPNSource::OnButtonChange

Plugins/VirtualProduction/LiveLinkVRPN/Source/LiveLinkVRPN/Private/LiveLinkVRPNSource.cpp, строка 239 · function

```
void VRPN_CALLBACK FLiveLinkVRPNSource::OnButtonChange(void * UserData,vrpn_BUTTONCB const ButtonData)
```

Границы Ctags · строки 239–253

```
241 Объявляет — FLiveLinkVRPNSource* This = reinterpret_cast<FLiveLinkVRPNSource*>(UserData);
243 Если (This != nullptr)
245   Объявляет — FLiveLinkFrameDataStruct FrameData(FLiveLinkBaseFrameData::StaticStruct());
246   Объявляет — FLiveLinkBaseFrameData* BaseFrameData = FrameData.Cast<FLiveLinkBaseFrameData>();
247   Вызывает BaseFrameData->PropertyValues.Add((float)ButtonData.button)
248   Вызывает BaseFrameData->PropertyValues.Add((float)ButtonData.state)
250   Объявляет — const int32 NumProperties = 2;
251   Вызывает This->Send(&FrameData, NumProperties)
```

<a id="sym-886812"></a>

## FLiveLinkVRPNSource::OnTrackerChange

Plugins/VirtualProduction/LiveLinkVRPN/Source/LiveLinkVRPN/Private/LiveLinkVRPNSource.cpp, строка 255 · function

```
void VRPN_CALLBACK FLiveLinkVRPNSource::OnTrackerChange(void * UserData,vrpn_TRACKERCB const TrackerData)
```

Границы Ctags · строки 255–273

```
257 Объявляет — FLiveLinkVRPNSource* This = reinterpret_cast<FLiveLinkVRPNSource*>(UserData);
259 Если (This != nullptr)
261   Объявляет — FLiveLinkFrameDataStruct FrameData(FLiveLinkTransformFrameData::StaticStruct());
262   Объявляет — FLiveLinkTransformFrameData* TransformFrameData = FrameData.Cast<FLiveLinkTransformFrameData>();
264   Объявляет — const float MetersToUnrealUnits = 100.0f;
265   Объявляет — FVector NewPosition(TrackerData.pos[0] * MetersToUnrealUnits, TrackerData.pos[1] * MetersToUnrealUnits, TrackerData.pos[2] * MetersToUnrealUnits);
266   Объявляет — FQuat NewRotation(TrackerData.quat[0], TrackerData.quat[1], TrackerData.quat[2], TrackerData.quat[3]);
268   Записывает в TransformFrameData->Transform значение FTransform(NewRotation, NewPosition)
270   Объявляет — const int32 NumProperties = 0;
271   Вызывает This->Send(&FrameData, NumProperties)
```

<a id="sym-886813"></a>

## FLiveLinkVRPNSource::Start

Plugins/VirtualProduction/LiveLinkVRPN/Source/LiveLinkVRPN/Private/LiveLinkVRPNSource.cpp, строка 277 · function

```
void FLiveLinkVRPNSource::Start()
```

AST · строки 277–290

```
279 Вызывает check(DeferredStartDelegateHandle.IsValid())
281 Вызывает FCoreDelegates::OnEndFrame.Remove(DeferredStartDelegateHandle)
282 Вызывает DeferredStartDelegateHandle.Reset()
284 Записывает в SourceStatus значение LOCTEXT("SourceStatus_Receiving", "Receiving")
286 Записывает в ThreadName значение "LiveLinkVRPN Receiver "
287 Вызывает ThreadName.AppendInt(FAsyncThreadIndex::GetNext())
289 Записывает в Thread значение FRunnableThread::Create(this, *ThreadName, 128 * 1024, TPri_AboveNormal, FPlatformAffinity::GetPoolThreadMask())
```

<a id="sym-886814"></a>

## FLiveLinkVRPNSource::Stop

Plugins/VirtualProduction/LiveLinkVRPN/Source/LiveLinkVRPN/Private/LiveLinkVRPNSource.cpp, строка 292 · function

```
void FLiveLinkVRPNSource::Stop()
```

Выполняет присваивание Stopping из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 292–295

```
294 Записывает в Stopping значение true
```

<a id="sym-886815"></a>

## FLiveLinkVRPNSource::Run

Plugins/VirtualProduction/LiveLinkVRPN/Source/LiveLinkVRPN/Private/LiveLinkVRPNSource.cpp, строка 297 · function

```
uint32 FLiveLinkVRPNSource::Run()
```

AST · строки 297–331

```
299 Объявляет — const double SleepDeltaTime = 1.0 / (double)LocalUpdateRateInHz;
301 Цикл с условием — while (!Stopping)
303   Если (VRPNDevice.RawPointer != nullptr)
305     Объявляет — static FCriticalSection VRPNDeviceCriticalSection;
306     Объявляет — FScopeLock VRPNLock(&VRPNDeviceCriticalSection);
308     Выбор ветви — switch (DeviceType)
310       Ветка EVRPNDeviceType::Analog
310         Вызывает VRPNDevice.Analog->mainloop()
311         Выходит из ближайшего цикла или switch — break;
313       Ветка EVRPNDeviceType::Dial
313         Вызывает VRPNDevice.Dial->mainloop()
314         Выходит из ближайшего цикла или switch — break;
316       Ветка EVRPNDeviceType::Button
316         Вызывает VRPNDevice.Button->mainloop()
317         Выходит из ближайшего цикла или switch — break;
319       Ветка EVRPNDeviceType::Tracker
319         Вызывает VRPNDevice.Tracker->mainloop()
320         Выходит из ближайшего цикла или switch — break;
322       Ветка default
322         Вызывает UE_LOGF(LogLiveLinkVRPN, Error, "LiveLinkVRPNSource: Run device type %d is invalid - this should never happen!", int(DeviceType))
323         Выходит из ближайшего цикла или switch — break;
327   Вызывает FPlatformProcess::Sleep(SleepDeltaTime)
330 Возвращает 0
```

<a id="sym-886816"></a>

## FLiveLinkVRPNSource::Send

Plugins/VirtualProduction/LiveLinkVRPN/Source/LiveLinkVRPN/Private/LiveLinkVRPNSource.cpp, строка 333 · function

```
void FLiveLinkVRPNSource::Send(FLiveLinkFrameDataStruct * FrameDataToSend,int32 NumProperties)
```

AST · строки 333–388

```
335 Объявляет — static const FName PropertyName_Dial(TEXT("Dial"));
336 Объявляет — static const FName PropertyName_Change(TEXT("Change"));
337 Объявляет — static const FName PropertyName_Button(TEXT("Button"));
338 Объявляет — static const FName PropertyName_State(TEXT("State"));
340 Если (Stopping || (Client == nullptr))
342   Завершает вызов без значения
345 Если (!EncounteredSubjects.Contains(SubjectName))
347   Если (NumProperties > 0)
349     Объявляет — FLiveLinkStaticDataStruct StaticData(FLiveLinkBaseStaticData::StaticStruct());
350     Объявляет — FLiveLinkBaseStaticData& BaseData = *StaticData.Cast<FLiveLinkBaseStaticData>();
352     Выбор ветви — switch (DeviceType)
354       Ветка EVRPNDeviceType::Analog
354         Цикл — for (int32 Index = 0; Index < NumProperties; Index++)
356           Вызывает BaseData.PropertyNames.Add(FName(FString::Printf(TEXT("Channel%d"), Index)))
358         Выходит из ближайшего цикла или switch — break;
360       Ветка EVRPNDeviceType::Dial
360         Вызывает BaseData.PropertyNames.Add(PropertyName_Dial)
361         Вызывает BaseData.PropertyNames.Add(PropertyName_Change)
362         Выходит из ближайшего цикла или switch — break;
364       Ветка EVRPNDeviceType::Button
364         Вызывает BaseData.PropertyNames.Add(PropertyName_Button)
365         Вызывает BaseData.PropertyNames.Add(PropertyName_State)
366         Выходит из ближайшего цикла или switch — break;
368       Ветка EVRPNDeviceType::Tracker
368         Вызывает UE_LOGF(LogLiveLinkVRPN, Error, "LiveLinkVRPNSource: Send device type Tracker should not have any properties - this should never happen!")
369         Выходит из ближайшего цикла или switch — break;
371       Ветка default
371         Вызывает UE_LOGF(LogLiveLinkVRPN, Error, "LiveLinkVRPNSource: Send invalid device type %d - this should never happen!", int(DeviceType))
372         Выходит из ближайшего цикла или switch — break;
375     Вызывает Client->PushSubjectStaticData_AnyThread({ SourceGuid, SubjectName }, ULiveLinkBasicRole::StaticClass(), MoveTemp(StaticData))
377   Иначе
380     Объявляет — FLiveLinkStaticDataStruct StaticData(FLiveLinkTransformStaticData::StaticStruct());
381     Вызывает Client->PushSubjectStaticData_AnyThread({ SourceGuid, SubjectName }, ULiveLinkTransformRole::StaticClass(), MoveTemp(StaticData))
384   Вызывает EncounteredSubjects.Add(SubjectName)
387 Вызывает Client->PushSubjectFrameData_AnyThread({ SourceGuid, SubjectName }, MoveTemp(*FrameDataToSend))
```

<a id="sym-886817"></a>

## ULiveLinkVRPNSourceFactory::GetSourceDisplayName

Plugins/VirtualProduction/LiveLinkVRPN/Source/LiveLinkVRPN/Private/LiveLinkVRPNSourceFactory.cpp, строка 13 · function

```
FText ULiveLinkVRPNSourceFactory::GetSourceDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "SourceDisplayName", "LiveLinkVRPN Source". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 13–16

```
15 Возвращает LOCTEXT("SourceDisplayName", "LiveLinkVRPN Source")
```

<a id="sym-886818"></a>

## ULiveLinkVRPNSourceFactory::GetSourceTooltip

Plugins/VirtualProduction/LiveLinkVRPN/Source/LiveLinkVRPN/Private/LiveLinkVRPNSourceFactory.cpp, строка 18 · function

```
FText ULiveLinkVRPNSourceFactory::GetSourceTooltip() const
```

Возвращает результат LOCTEXT с аргументами "SourceTooltip", "Allows creation of multiple LiveLink sources using the VRPN protocol". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–21

```
20 Возвращает LOCTEXT("SourceTooltip", "Allows creation of multiple LiveLink sources using the VRPN protocol")
```

<a id="sym-886819"></a>

## ULiveLinkVRPNSourceFactory::BuildCreationPanel

Plugins/VirtualProduction/LiveLinkVRPN/Source/LiveLinkVRPN/Private/LiveLinkVRPNSourceFactory.cpp, строка 23 · function

```
TSharedPtr<SWidget> ULiveLinkVRPNSourceFactory::BuildCreationPanel(FOnLiveLinkSourceCreated InOnLiveLinkSourceCreated) const
```

AST · строки 23–27

```
25 Возвращает SNew(SLiveLinkVRPNSourceFactory) .OnConnectionSettingsAccepted(FOnLiveLinkVRPNConnectionSettingsAccepted::CreateUObject(this, &ULiveLinkVRPNSourceFactory::CreateSourceFromSettings, InOnLiveLinkSourceCreated))
```

<a id="sym-886820"></a>

## ULiveLinkVRPNSourceFactory::CreateSource

Plugins/VirtualProduction/LiveLinkVRPN/Source/LiveLinkVRPN/Private/LiveLinkVRPNSourceFactory.cpp, строка 29 · function

```
TSharedPtr<ILiveLinkSource> ULiveLinkVRPNSourceFactory::CreateSource(const FString & ConnectionString) const
```

AST · строки 29–37

```
31 Объявляет — FLiveLinkVRPNConnectionSettings ConnectionSettings;
32 Если (!ConnectionString.IsEmpty())
34   Вызывает FLiveLinkVRPNConnectionSettings::StaticStruct()->ImportText(*ConnectionString, &ConnectionSettings, nullptr, PPF_None, GLog, TEXT("ULiveLinkVRPNSourceFactory"))
36 Возвращает MakeShared<FLiveLinkVRPNSource>(ConnectionSettings)
```

<a id="sym-886821"></a>

## ULiveLinkVRPNSourceFactory::CreateSourceFromSettings

Plugins/VirtualProduction/LiveLinkVRPN/Source/LiveLinkVRPN/Private/LiveLinkVRPNSourceFactory.cpp, строка 39 · function

```
void ULiveLinkVRPNSourceFactory::CreateSourceFromSettings(FLiveLinkVRPNConnectionSettings InConnectionSettings,FOnLiveLinkSourceCreated OnSourceCreated) const
```

AST · строки 39–46

```
41 Объявляет — FString ConnectionString;
42 Вызывает FLiveLinkVRPNConnectionSettings::StaticStruct()->ExportText(ConnectionString, &InConnectionSettings, nullptr, nullptr, PPF_None, nullptr)
44 Объявляет — TSharedPtr<FLiveLinkVRPNSource> SharedPtr = MakeShared<FLiveLinkVRPNSource>(InConnectionSettings);
45 Вызывает OnSourceCreated.ExecuteIfBound(SharedPtr, MoveTemp(ConnectionString))
```

<a id="sym-886822"></a>

## SLiveLinkVRPNSourceFactory::Construct

Plugins/VirtualProduction/LiveLinkVRPN/Source/LiveLinkVRPN/Private/SLiveLinkVRPNSourceFactory.cpp, строка 16 · function

```
void SLiveLinkVRPNSourceFactory::Construct(const FArguments & Args)
```

AST · строки 16–50

```
18 Ветка препроцессора — #if WITH_EDITOR
19   Записывает в OnConnectionSettingsAccepted значение Args._OnConnectionSettingsAccepted
21   Объявляет — FStructureDetailsViewArgs StructureViewArgs;
22   Объявляет — FDetailsViewArgs DetailArgs;
23   Записывает в DetailArgs.bAllowSearch значение false
24   Записывает в DetailArgs.bShowScrollBar значение false
26   Объявляет — FPropertyEditorModule& PropertyEditor = FModuleManager::Get().LoadModuleChecked<FPropertyEditorModule>(TEXT("PropertyEditor"));
28   Записывает в StructOnScope значение MakeShared<FStructOnScope>(FLiveLinkVRPNConnectionSettings::StaticStruct())
29   Вызывает CastChecked<UScriptStruct>(StructOnScope->GetStruct())->CopyScriptStruct(StructOnScope->GetStructMemory(), &ConnectionSettings)
30   Записывает в StructureDetailsView значение PropertyEditor.CreateStructureDetailView(DetailArgs, StructureViewArgs, StructOnScope)
32   Операция — ChildSlot [ SNew(SVerticalBox) +SVerticalBox::Slot() .FillHeight(1.f) [ StructureDetailsView->GetWidget().ToSharedRef() ] + SVerticalBox::Slot() .HAlign(HAlign_Right) .AutoHeight() [ SNew(SButton) .OnClicked(this, &SLiveLinkVRPNSourceFactory::OnSettingsAccepted) .Text(LOCTEXT("AddSource", "Add")) ] ]
```

<a id="sym-886823"></a>

## SLiveLinkVRPNSourceFactory::OnSettingsAccepted

Plugins/VirtualProduction/LiveLinkVRPN/Source/LiveLinkVRPN/Private/SLiveLinkVRPNSourceFactory.cpp, строка 52 · function

```
FReply SLiveLinkVRPNSourceFactory::OnSettingsAccepted()
```

AST · строки 52–60

```
54 Ветка препроцессора — #if WITH_EDITOR
55   Вызывает CastChecked<UScriptStruct>(StructOnScope->GetStruct())->CopyScriptStruct(&ConnectionSettings, StructOnScope->GetStructMemory())
56   Вызывает OnConnectionSettingsAccepted.ExecuteIfBound(ConnectionSettings)
59 Возвращает FReply::Handled()
```

<a id="sym-886824"></a>

## DECLARE_DELEGATE_OneParam

Plugins/VirtualProduction/LiveLinkVRPN/Source/LiveLinkVRPN/Private/SLiveLinkVRPNSourceFactory.h, строка 17 · prototype

```
DECLARE_DELEGATE_OneParam(FOnLiveLinkVRPNConnectionSettingsAccepted,FLiveLinkVRPNConnectionSettings)
```

Явное объявление · строки 17–17

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnLiveLinkVRPNConnectionSettingsAccepted,FLiveLinkVRPNConnectionSettings). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-886825"></a>

## SLiveLinkVRPNSourceFactory::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/LiveLinkVRPN/Source/LiveLinkVRPN/Private/SLiveLinkVRPNSourceFactory.h, строка 21 · function

```
SLiveLinkVRPNSourceFactory::SLATE_BEGIN_ARGS(SLiveLinkVRPNSourceFactory)
```

AST · строки 21–22

```
22 Пустое тело функции.
```

<a id="sym-886826"></a>

## SLiveLinkVRPNSourceFactory::SLATE_EVENT

Plugins/VirtualProduction/LiveLinkVRPN/Source/LiveLinkVRPN/Private/SLiveLinkVRPNSourceFactory.h, строка 23 · prototype

```
SLiveLinkVRPNSourceFactory::SLATE_EVENT(FOnLiveLinkVRPNConnectionSettingsAccepted,OnConnectionSettingsAccepted)
```

[Одноимённые определения макроса](macros.md#macro-1810)

<a id="sym-886827"></a>

## SLiveLinkVRPNSourceFactory::OnSettingsAccepted

Plugins/VirtualProduction/LiveLinkVRPN/Source/LiveLinkVRPN/Private/SLiveLinkVRPNSourceFactory.h, строка 37 · prototype

```
FReply SLiveLinkVRPNSourceFactory::OnSettingsAccepted()
```

[Разбор связанной реализации](symbols-0887.md#sym-886823)

<a id="sym-886828"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/VirtualProduction/LiveLinkVRPN/Source/LiveLinkVRPN/Public/LiveLinkVRPN.h, строка 8 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogLiveLinkVRPN,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-886829"></a>

## FLiveLinkVRPNModule::Get

Plugins/VirtualProduction/LiveLinkVRPN/Source/LiveLinkVRPN/Public/LiveLinkVRPN.h, строка 14 · function

```
FLiveLinkVRPNModule & FLiveLinkVRPNModule::Get()
```

Границы Ctags · строки 14–17

```
16 Возвращает FModuleManager::Get().LoadModuleChecked<FLiveLinkVRPNModule>(TEXT("LiveLinkVRPN"))
```

<a id="sym-886830"></a>

## FLiveLinkVRPNModule::StartupModule

Plugins/VirtualProduction/LiveLinkVRPN/Source/LiveLinkVRPN/Public/LiveLinkVRPN.h, строка 20 · prototype

```
void FLiveLinkVRPNModule::StartupModule()
```

[Разбор связанной реализации](symbols-0887.md#sym-886801)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-886831"></a>

## FLiveLinkVRPNModule::ShutdownModule

Plugins/VirtualProduction/LiveLinkVRPN/Source/LiveLinkVRPN/Public/LiveLinkVRPN.h, строка 21 · prototype

```
void FLiveLinkVRPNModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0887.md#sym-886802)

<a id="sym-886832"></a>

## FLiveLinkVRPNSource::FLiveLinkVRPNSource

Plugins/VirtualProduction/LiveLinkVRPN/Source/LiveLinkVRPN/Public/LiveLinkVRPNSource.h, строка 46 · prototype

```
FLiveLinkVRPNSource::FLiveLinkVRPNSource(const FLiveLinkVRPNConnectionSettings & ConnectionSettings)
```

[Разбор связанной реализации](symbols-0887.md#sym-886803)

<a id="sym-886833"></a>

## FLiveLinkVRPNSource::~FLiveLinkVRPNSource

Plugins/VirtualProduction/LiveLinkVRPN/Source/LiveLinkVRPN/Public/LiveLinkVRPNSource.h, строка 48 · prototype

```
FLiveLinkVRPNSource::~FLiveLinkVRPNSource()
```

[Разбор связанной реализации](symbols-0887.md#sym-886804)

<a id="sym-886834"></a>

## FLiveLinkVRPNSource::ReceiveClient

Plugins/VirtualProduction/LiveLinkVRPN/Source/LiveLinkVRPN/Public/LiveLinkVRPNSource.h, строка 52 · prototype

```
void FLiveLinkVRPNSource::ReceiveClient(ILiveLinkClient * InClient,FGuid InSourceGuid)
```

[Разбор связанной реализации](symbols-0887.md#sym-886805)

<a id="sym-886835"></a>

## FLiveLinkVRPNSource::IsSourceStillValid

Plugins/VirtualProduction/LiveLinkVRPN/Source/LiveLinkVRPN/Public/LiveLinkVRPNSource.h, строка 54 · prototype

```
bool FLiveLinkVRPNSource::IsSourceStillValid() const
```

[Разбор связанной реализации](symbols-0887.md#sym-886806)

<a id="sym-886836"></a>

## FLiveLinkVRPNSource::RequestSourceShutdown

Plugins/VirtualProduction/LiveLinkVRPN/Source/LiveLinkVRPN/Public/LiveLinkVRPNSource.h, строка 56 · prototype

```
bool FLiveLinkVRPNSource::RequestSourceShutdown()
```

[Разбор связанной реализации](symbols-0887.md#sym-886807)

<a id="sym-886837"></a>

## FLiveLinkVRPNSource::GetSourceType

Plugins/VirtualProduction/LiveLinkVRPN/Source/LiveLinkVRPN/Public/LiveLinkVRPNSource.h, строка 58 · function

```
FText FLiveLinkVRPNSource::GetSourceType() const
```

AST · строки 58–58

```
58 Возвращает SourceType
```

<a id="sym-886838"></a>

## FLiveLinkVRPNSource::GetSourceMachineName

Plugins/VirtualProduction/LiveLinkVRPN/Source/LiveLinkVRPN/Public/LiveLinkVRPNSource.h, строка 59 · function

```
FText FLiveLinkVRPNSource::GetSourceMachineName() const
```

AST · строки 59–59

```
59 Возвращает SourceMachineName
```

<a id="sym-886839"></a>

## FLiveLinkVRPNSource::GetSourceStatus

Plugins/VirtualProduction/LiveLinkVRPN/Source/LiveLinkVRPN/Public/LiveLinkVRPNSource.h, строка 60 · function

```
FText FLiveLinkVRPNSource::GetSourceStatus() const
```

AST · строки 60–60

```
60 Возвращает SourceStatus
```

<a id="sym-886840"></a>

## FLiveLinkVRPNSource::GetSettingsClass

Plugins/VirtualProduction/LiveLinkVRPN/Source/LiveLinkVRPN/Public/LiveLinkVRPNSource.h, строка 62 · function

```
TSubclassOf<ULiveLinkSourceSettings> FLiveLinkVRPNSource::GetSettingsClass() const
```

Возвращает результат ULiveLinkVRPNSourceSettings::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 62–62

```
62 Возвращает ULiveLinkVRPNSourceSettings::StaticClass()
```

<a id="sym-886841"></a>

## FLiveLinkVRPNSource::Init

Plugins/VirtualProduction/LiveLinkVRPN/Source/LiveLinkVRPN/Public/LiveLinkVRPNSource.h, строка 68 · function

```
bool FLiveLinkVRPNSource::Init()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 68–68

```
68 Возвращает true
```

<a id="sym-886842"></a>

## FLiveLinkVRPNSource::Run

Plugins/VirtualProduction/LiveLinkVRPN/Source/LiveLinkVRPN/Public/LiveLinkVRPNSource.h, строка 69 · prototype

```
uint32 FLiveLinkVRPNSource::Run()
```

[Разбор связанной реализации](symbols-0887.md#sym-886815)

<a id="sym-886843"></a>

## FLiveLinkVRPNSource::Start

Plugins/VirtualProduction/LiveLinkVRPN/Source/LiveLinkVRPN/Public/LiveLinkVRPNSource.h, строка 70 · prototype

```
void FLiveLinkVRPNSource::Start()
```

[Разбор связанной реализации](symbols-0887.md#sym-886813)

<a id="sym-886844"></a>

## FLiveLinkVRPNSource::Stop

Plugins/VirtualProduction/LiveLinkVRPN/Source/LiveLinkVRPN/Public/LiveLinkVRPNSource.h, строка 71 · prototype

```
void FLiveLinkVRPNSource::Stop()
```

[Разбор связанной реализации](symbols-0887.md#sym-886814)

<a id="sym-886845"></a>

## FLiveLinkVRPNSource::Exit

Plugins/VirtualProduction/LiveLinkVRPN/Source/LiveLinkVRPN/Public/LiveLinkVRPNSource.h, строка 72 · function

```
void FLiveLinkVRPNSource::Exit()
```

AST · строки 72–72

```
72 Пустое тело функции.
```

<a id="sym-886846"></a>

## FLiveLinkVRPNSource::DeviceTypeToString

Plugins/VirtualProduction/LiveLinkVRPN/Source/LiveLinkVRPN/Public/LiveLinkVRPNSource.h, строка 77 · prototype

```
const FString & FLiveLinkVRPNSource::DeviceTypeToString(const EVRPNDeviceType InDeviceType)
```

[Разбор связанной реализации](symbols-0887.md#sym-886808)

<a id="sym-886847"></a>

## FLiveLinkVRPNSource::Send

Plugins/VirtualProduction/LiveLinkVRPN/Source/LiveLinkVRPN/Public/LiveLinkVRPNSource.h, строка 79 · prototype

```
void FLiveLinkVRPNSource::Send(FLiveLinkFrameDataStruct * FrameDataToSend,const int32 NumProperties)
```

[Разбор связанной реализации](symbols-0887.md#sym-886816)

<a id="sym-886848"></a>

## FLiveLinkVRPNSource::OnAnalogChange

Plugins/VirtualProduction/LiveLinkVRPN/Source/LiveLinkVRPN/Public/LiveLinkVRPNSource.h, строка 123 · prototype

```
void VRPN_CALLBACK FLiveLinkVRPNSource::OnAnalogChange(void * UserData,vrpn_ANALOGCB const AnalogData)
```

[Разбор связанной реализации](symbols-0887.md#sym-886809)

Комментарий исходника

```
Callbacks for VRPN change handlers
```

<a id="sym-886849"></a>

## FLiveLinkVRPNSource::OnDialChange

Plugins/VirtualProduction/LiveLinkVRPN/Source/LiveLinkVRPN/Public/LiveLinkVRPNSource.h, строка 124 · prototype

```
void VRPN_CALLBACK FLiveLinkVRPNSource::OnDialChange(void * UserData,vrpn_DIALCB const DialData)
```

[Разбор связанной реализации](symbols-0887.md#sym-886810)

<a id="sym-886850"></a>

## FLiveLinkVRPNSource::OnButtonChange

Plugins/VirtualProduction/LiveLinkVRPN/Source/LiveLinkVRPN/Public/LiveLinkVRPNSource.h, строка 125 · prototype

```
void VRPN_CALLBACK FLiveLinkVRPNSource::OnButtonChange(void * UserData,vrpn_BUTTONCB const ButtonData)
```

[Разбор связанной реализации](symbols-0887.md#sym-886811)

<a id="sym-886851"></a>

## FLiveLinkVRPNSource::OnTrackerChange

Plugins/VirtualProduction/LiveLinkVRPN/Source/LiveLinkVRPN/Public/LiveLinkVRPNSource.h, строка 126 · prototype

```
void VRPN_CALLBACK FLiveLinkVRPNSource::OnTrackerChange(void * UserData,vrpn_TRACKERCB const TrackerData)
```

[Разбор связанной реализации](symbols-0887.md#sym-886812)

<a id="sym-886852"></a>

## ULiveLinkVRPNSourceFactory::GetSourceDisplayName

Plugins/VirtualProduction/LiveLinkVRPN/Source/LiveLinkVRPN/Public/LiveLinkVRPNSourceFactory.h, строка 15 · prototype

```
FText ULiveLinkVRPNSourceFactory::GetSourceDisplayName() const
```

[Разбор связанной реализации](symbols-0887.md#sym-886817)

<a id="sym-886853"></a>

## ULiveLinkVRPNSourceFactory::GetSourceTooltip

Plugins/VirtualProduction/LiveLinkVRPN/Source/LiveLinkVRPN/Public/LiveLinkVRPNSourceFactory.h, строка 16 · prototype

```
FText ULiveLinkVRPNSourceFactory::GetSourceTooltip() const
```

[Разбор связанной реализации](symbols-0887.md#sym-886818)

<a id="sym-886854"></a>

## ULiveLinkVRPNSourceFactory::GetMenuType

Plugins/VirtualProduction/LiveLinkVRPN/Source/LiveLinkVRPN/Public/LiveLinkVRPNSourceFactory.h, строка 18 · function

```
EMenuType ULiveLinkVRPNSourceFactory::GetMenuType() const
```

AST · строки 18–18

```
18 Возвращает EMenuType::SubPanel
```

<a id="sym-886855"></a>

## ULiveLinkVRPNSourceFactory::BuildCreationPanel

Plugins/VirtualProduction/LiveLinkVRPN/Source/LiveLinkVRPN/Public/LiveLinkVRPNSourceFactory.h, строка 19 · prototype

```
TSharedPtr<SWidget> ULiveLinkVRPNSourceFactory::BuildCreationPanel(FOnLiveLinkSourceCreated OnLiveLinkSourceCreated) const
```

[Разбор связанной реализации](symbols-0887.md#sym-886819)

<a id="sym-886856"></a>

## ULiveLinkVRPNSourceFactory::CreateSource

Plugins/VirtualProduction/LiveLinkVRPN/Source/LiveLinkVRPN/Public/LiveLinkVRPNSourceFactory.h, строка 20 · prototype

```
TSharedPtr<ILiveLinkSource> ULiveLinkVRPNSourceFactory::CreateSource(const FString & ConnectionString) const
```

[Разбор связанной реализации](symbols-0887.md#sym-886820)

<a id="sym-886857"></a>

## ULiveLinkVRPNSourceFactory::CreateSourceFromSettings

Plugins/VirtualProduction/LiveLinkVRPN/Source/LiveLinkVRPN/Public/LiveLinkVRPNSourceFactory.h, строка 23 · prototype

```
void ULiveLinkVRPNSourceFactory::CreateSourceFromSettings(FLiveLinkVRPNConnectionSettings ConnectionSettings,FOnLiveLinkSourceCreated OnSourceCreated) const
```

[Разбор связанной реализации](symbols-0887.md#sym-886821)

<a id="sym-886858"></a>

## q_print

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/quat.h, строка 228 · prototype

```
BEGIN_EXTERN_BLOCK void q_print(const q_type quat)
```

Комментарий исходника

```
prints a quaternion
```

<a id="sym-886859"></a>

## q_make

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/quat.h, строка 238 · prototype

```
void q_make(q_type destQuat,double x,double y,double z,double angle)
```

Комментарий исходника

```
make a quaternion given an axis and an angle;  x,y,z is axis of 
 rotation;  angle is angle of rotation in radians (see also q_from_two_vecs)

 rotation is counter-clockwise when rotation axis vector is 
      pointing at you

if angle or vector are 0, the identity quaternion is returned.
```

<a id="sym-886860"></a>

## q_from_axis_angle

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/quat.h, строка 241 · prototype

```
void q_from_axis_angle(q_type destQuat,double x,double y,double z,double angle)
```

Реализация для этой записи пока не установлена.

<a id="sym-886861"></a>

## q_to_axis_angle

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/quat.h, строка 254 · prototype

```
void q_to_axis_angle(double * x,double * y,double * z,double * angle,const q_type srcQuat)
```

Комментарий исходника

```
Turn a quaternion into an axis and an angle;  x,y,z is axis of 
 rotation;  angle is angle of rotation in radians.

 rotation is counter-clockwise when rotation axis vector is 
      pointing at you

 if the identity quaternion is passed in, the angle will be
 zero and the axis will be the Z axis.
```

<a id="sym-886862"></a>

## q_copy

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/quat.h, строка 258 · prototype

```
void q_copy(q_type destQuat,const q_type srcQuat)
```

Комментарий исходника

```
copy srcQuat to destQuat
```

<a id="sym-886863"></a>

## q_normalize

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/quat.h, строка 261 · prototype

```
void q_normalize(q_type destQuat,const q_type srcQuat)
```

Комментарий исходника

```
normalizes quaternion;  src and dest can be same
```

<a id="sym-886864"></a>

## q_invert

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/quat.h, строка 264 · prototype

```
void q_invert(q_type destQuat,const q_type srcQuat)
```

Комментарий исходника

```
invert quat;  src and dest can be the same
```

<a id="sym-886865"></a>

## q_mult

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/quat.h, строка 270 · prototype

```
void q_mult(q_type destQuat,const q_type qLeft,const q_type qRight)
```

Комментарий исходника

```
computes quaternion product destQuat = qLeft * qRight.
       destQuat can be same as either qLeft or qRight or both.
```

<a id="sym-886866"></a>

## q_conjugate

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/quat.h, строка 273 · prototype

```
void q_conjugate(q_type destQuat,const q_type srcQuat)
```

Комментарий исходника

```
conjugate quat; src and dest can be same
```

<a id="sym-886867"></a>

## q_log

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/quat.h, строка 276 · prototype

```
void q_log(q_type destQuat,const q_type srcQuat)
```

Комментарий исходника

```
take natural log of unit quat; src and dest can be same
```

<a id="sym-886868"></a>

## q_exp

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/quat.h, строка 279 · prototype

```
void q_exp(q_type destQuat,const q_type srcQuat)
```

Комментарий исходника

```
exponentiate quaternion, assuming scalar part 0.  src can be same as dest
```

<a id="sym-886869"></a>

## q_slerp

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/quat.h, строка 293 · prototype

```
void q_slerp(q_type destQuat,const q_type startQuat,const q_type endQuat,double t)
```

Комментарий исходника

```
q_slerp: Spherical linear interpolation of unit quaternions.

   As t goes from 0 to 1, destQuat goes from startQ to endQuat.
     This routine should always return a point along the shorter
   of the two paths between the two.  That is why the vector may be
   negated in the end.
   
   src == dest should be ok, although that doesn't seem to make much
   sense here.
```

<a id="sym-886870"></a>

## q_from_euler

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/quat.h, строка 308 · prototype

```
void q_from_euler(q_type destQuat,double yaw,double pitch,double roll)
```

Комментарий исходника

```
***************************************************************************
 
q_from_euler - converts 3 euler angles (in radians) to a quaternion

Assumes roll is rotation about X, pitch
is rotation about Y, yaw is about Z.  Assumes order of 
yaw, pitch, roll applied as follows:

p' = roll( pitch( yaw(p) ) )

See comments for q_euler_to_col_matrix for more on this.

***************************************************************************
```

<a id="sym-886871"></a>

## q_to_euler

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/quat.h, строка 318 · prototype

```
void q_to_euler(q_vec_type yawPitchRoll,const q_type q)
```

Комментарий исходника

```
converts quat to euler angles (yaw, pitch, roll).  see
q_col_matrix_to_euler() for conventions.  Note that you
cannot use Q_X, Q_Y, and Q_Z to pull the elements out of
the Euler as if they were rotations about these angles --
this will invert X and Z.  You need to instead use Q_YAW
(rotation about Z), Q_PITCH (rotation about Y) and Q_ROLL
(rotation about X) to get them.
```

<a id="sym-886872"></a>

## q_xform

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/quat.h, строка 327 · prototype

```
void q_xform(q_vec_type destVec,const q_type q,const q_vec_type vec)
```

Комментарий исходника

```
destVec = q * vec * q(inverse);  vec can be same storage as destVec
```

<a id="sym-886873"></a>

## q_from_two_vecs

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/quat.h, строка 333 · prototype

```
void q_from_two_vecs(q_type destQuat,const q_vec_type v1,const q_vec_type v2)
```

Комментарий исходника

```
create a quaternion from two vectors that rotates v1 to v2 
  about an axis perpendicular to both
```

<a id="sym-886874"></a>

## q_from_vec

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/quat.h, строка 336 · prototype

```
void q_from_vec(q_type destQuat,const q_vec_type srcVec)
```

Комментарий исходника

```
simple conversion
```

<a id="sym-886875"></a>

## q_to_vec

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/quat.h, строка 337 · prototype

```
void q_to_vec(q_vec_type destVec,const q_type srcQuat)
```

Реализация для этой записи пока не установлена.

<a id="sym-886876"></a>

## q_from_row_matrix

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/quat.h, строка 340 · prototype

```
void q_from_row_matrix(q_type destQuat,const q_matrix_type matrix)
```

Комментарий исходника

```
quaternion/4x4 matrix conversions
```

<a id="sym-886877"></a>

## q_from_col_matrix

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/quat.h, строка 341 · prototype

```
void q_from_col_matrix(q_type destQuat,const q_matrix_type matrix)
```

Реализация для этой записи пока не установлена.

<a id="sym-886878"></a>

## q_to_row_matrix

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/quat.h, строка 342 · prototype

```
void q_to_row_matrix(q_matrix_type destMatrix,const q_type srcQuat)
```

Реализация для этой записи пока не установлена.

<a id="sym-886879"></a>

## q_to_col_matrix

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/quat.h, строка 343 · prototype

```
void q_to_col_matrix(q_matrix_type destMatrix,const q_type srcQuat)
```

Реализация для этой записи пока не установлена.

<a id="sym-886880"></a>

## q_from_ogl_matrix

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/quat.h, строка 346 · prototype

```
void q_from_ogl_matrix(q_type destQuat,const qogl_matrix_type matrix)
```

Комментарий исходника

```
quat/ogl conversion
```

<a id="sym-886881"></a>

## q_to_ogl_matrix

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/quat.h, строка 347 · prototype

```
void q_to_ogl_matrix(qogl_matrix_type matrix,const q_type srcQuat)
```

Реализация для этой записи пока не установлена.

<a id="sym-886882"></a>

## q_vec_print

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/quat.h, строка 357 · prototype

```
void q_vec_print(const q_vec_type vec)
```

Комментарий исходника

```
prints a vector to stdout
```

<a id="sym-886883"></a>

## q_vec_set

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/quat.h, строка 363 · prototype

```
void q_vec_set(q_vec_type vec,double x,double y,double z)
```

Комментарий исходника

```
sets vector equal to 3 values given
```

<a id="sym-886884"></a>

## q_vec_copy

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/quat.h, строка 366 · prototype

```
void q_vec_copy(q_vec_type destVec,const q_vec_type srcVec)
```

Комментарий исходника

```
copies srcVec to destVec
```

<a id="sym-886885"></a>

## q_vec_add

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/quat.h, строка 369 · prototype

```
void q_vec_add(q_vec_type destVec,const q_vec_type aVec,const q_vec_type bVec)
```

Комментарий исходника

```
adds two vectors
```

<a id="sym-886886"></a>

## q_vec_subtract

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/quat.h, строка 372 · prototype

```
void q_vec_subtract(q_vec_type destVec,const q_vec_type v1,const q_vec_type v2)
```

Комментарий исходника

```
destVec = v1 - v2 (v1, v2, destVec need not be distinct storage)
```

<a id="sym-886887"></a>

## q_vec_dot_product

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/quat.h, строка 375 · prototype

```
double q_vec_dot_product(const q_vec_type v1,const q_vec_type v2)
```

Комментарий исходника

```
returns value of dot product of v1 and v2
```

<a id="sym-886888"></a>

## q_vec_scale

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/quat.h, строка 378 · prototype

```
void q_vec_scale(q_vec_type destVec,double scaleFactor,const q_vec_type srcVec)
```

Комментарий исходника

```
scale a vector  (src and dest need not be distinct)
```

<a id="sym-886889"></a>

## q_vec_invert

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/quat.h, строка 382 · prototype

```
void q_vec_invert(q_vec_type destVec,const q_vec_type srcVec)
```

Комментарий исходника

```
negate a vector to point in the opposite direction
```

<a id="sym-886890"></a>

## q_vec_normalize

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/quat.h, строка 385 · prototype

```
void q_vec_normalize(q_vec_type destVec,const q_vec_type srcVec)
```

Комментарий исходника

```
normalize a vector  (destVec and srcVec may be the same)
```

<a id="sym-886891"></a>

## q_vec_magnitude

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/quat.h, строка 388 · prototype

```
double q_vec_magnitude(const q_vec_type vec)
```

Комментарий исходника

```
returns magnitude of vector
```

<a id="sym-886892"></a>

## q_vec_distance

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/quat.h, строка 391 · prototype

```
double q_vec_distance(const q_vec_type vec1,const q_vec_type vec2)
```

Комментарий исходника

```
returns distance between two points/vectors
```

<a id="sym-886893"></a>

## q_vec_cross_product

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/quat.h, строка 395 · prototype

```
void q_vec_cross_product(q_vec_type destVec,const q_vec_type aVec,const q_vec_type bVec)
```

Комментарий исходника

```
computes cross product of two vectors:  destVec = aVec X bVec
   destVec same as aVec or bVec ok
```

<a id="sym-886894"></a>

## q_matrix_copy

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/quat.h, строка 406 · prototype

```
void q_matrix_copy(q_matrix_type destMatrix,const q_matrix_type srcMatrix)
```

Комментарий исходника

```
q_matrix_copy - copies srcMatrix to destMatrix (both matrices are 4x4)
```

<a id="sym-886895"></a>

## qogl_matrix_copy

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/quat.h, строка 408 · prototype

```
void qogl_matrix_copy(qogl_matrix_type dest,const qogl_matrix_type src)
```

Реализация для этой записи пока не установлена.

<a id="sym-886896"></a>

## q_matrix_mult

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/quat.h, строка 413 · prototype

```
void q_matrix_mult(q_matrix_type resultMatrix,const q_matrix_type leftMatrix,const q_matrix_type rightMatrix)
```

Комментарий исходника

```
does a 4x4 matrix multiply (the input matrices are 4x4) and
           puts the result in a 4x4 matrix.  src == dest ok.
```

<a id="sym-886897"></a>

## qogl_matrix_mult

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/quat.h, строка 425 · prototype

```
void qogl_matrix_mult(qogl_matrix_type result,const qogl_matrix_type left,const qogl_matrix_type right)
```

Комментарий исходника

```
Computes result=left*right
Used to be called qogl_matrix_mult_fixed because the old version
did not compute the correct result.
```

<a id="sym-886898"></a>

## q_euler_to_col_matrix

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/quat.h, строка 456 · prototype

```
void q_euler_to_col_matrix(q_matrix_type destMatrix,double yaw,double pitch,double roll)
```

Комментарий исходника

```
***************************************************************************

q_euler_to_col_matrix - euler angles should be in radians
computed assuming the order of rotation is: yaw, pitch, roll.

This means the following:

p' = roll( pitch( yaw(p) ) )

or

p' = Mr * Mp * My * p

Yaw is rotation about Z axis, pitch is rotation about Y axis, and roll
is rotation about X axis.  In terms of these axes, then, the process is:

p' = Mx * My * Mz * p

where Mx = the standard Foley and van Dam column matrix for rotation
about the X axis, and similarly for Y and Z.

Thus the calling sequence in terms of X, Y, Z is:

q_euler_to_col_matrix(destMatrix, zRot, yRot, xRot);

***************************************************************************
```

<a id="sym-886899"></a>

## q_col_matrix_to_euler

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/quat.h, строка 481 · prototype

```
void q_col_matrix_to_euler(q_vec_type yawpitchroll,const q_matrix_type colMatrix)
```

Комментарий исходника

```
***************************************************************************

q_col_matrix_to_euler- convert a column matrix to euler angles    

input:
- vector to hold euler angles
- src column matrix

output:
- euler angles in radians in the range -pi to pi;
vec[0] = yaw, vec[1] = pitch, vec[2] = roll
yaw is rotation about Z axis, pitch is about Y, roll -> X rot.

notes:
- written by Gary Bishop
- you cannot use Q_X, Q_Y, and Q_Z to pull the elements out of
the Euler as if they were rotations about these angles --
this will invert X and Z.  You need to instead use Q_YAW
(rotation about Z), Q_PITCH (rotation about Y) and Q_ROLL
(rotation about X) to get them.

***************************************************************************
```

<a id="sym-886900"></a>

## q_print_matrix

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/quat.h, строка 484 · prototype

```
void q_print_matrix(const q_matrix_type matrix)
```

Комментарий исходника

```
prints 4x4 matrix
```

<a id="sym-886901"></a>

## qogl_print_matrix

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/quat.h, строка 486 · prototype

```
void qogl_print_matrix(const qogl_matrix_type)
```

Реализация для этой записи пока не установлена.

<a id="sym-886902"></a>

## q_xyz_quat_invert

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/quat.h, строка 496 · prototype

```
void q_xyz_quat_invert(q_xyz_quat_type * destPtr,const q_xyz_quat_type * srcPtr)
```

Комментарий исходника

```
invert a vector/quaternion transformation pair
```

<a id="sym-886903"></a>

## q_row_matrix_to_xyz_quat

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/quat.h, строка 500 · prototype

```
void q_row_matrix_to_xyz_quat(q_xyz_quat_type * xyzQuatPtr,const q_matrix_type rowMatrix)
```

Комментарий исходника

```
converts a row matrix to an xyz_quat
```

<a id="sym-886904"></a>

## q_xyz_quat_to_row_matrix

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/quat.h, строка 504 · prototype

```
void q_xyz_quat_to_row_matrix(q_matrix_type rowMatrix,const q_xyz_quat_type * xyzQuatPtr)
```

Комментарий исходника

```
convert an xyz_quat to a row matrix
```

<a id="sym-886905"></a>

## q_ogl_matrix_to_xyz_quat

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/quat.h, строка 507 · prototype

```
void q_ogl_matrix_to_xyz_quat(q_xyz_quat_type * xyzQuatPtr,const qogl_matrix_type matrix)
```

Реализация для этой записи пока не установлена.

<a id="sym-886906"></a>

## q_xyz_quat_to_ogl_matrix

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/quat.h, строка 510 · prototype

```
void q_xyz_quat_to_ogl_matrix(qogl_matrix_type matrix,const q_xyz_quat_type * xyzQuatPtr)
```

Реализация для этой записи пока не установлена.

<a id="sym-886907"></a>

## q_xyz_quat_compose

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/quat.h, строка 515 · prototype

```
void q_xyz_quat_compose(q_xyz_quat_type * C_from_A_ptr,const q_xyz_quat_type * C_from_B_ptr,const q_xyz_quat_type * B_from_A_ptr)
```

Комментарий исходника

```
C_from_A_ptr may be = to either C_from_B_ptr or B_from_A_ptr (or both)
```

<a id="sym-886908"></a>

## q_xyz_quat_xform

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/quat.h, строка 519 · prototype

```
void q_xyz_quat_xform(q_vec_type dest,const q_xyz_quat_type * xf,const q_vec_type src)
```

Реализация для этой записи пока не установлена.

<a id="sym-886909"></a>

## qgl_to_matrix

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/quat.h, строка 528 · prototype

```
void qgl_to_matrix(qgl_matrix_type destMatrix,const q_type srcQuat)
```

Комментарий исходника

```
convert from quat to GL 4x4 float row matrix
```

<a id="sym-886910"></a>

## qgl_from_matrix

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/quat.h, строка 535 · prototype

```
void qgl_from_matrix(q_type destQuat,const qgl_matrix_type srcMatrix)
```

Комментарий исходника

```
qgl_from_matrix- Convert GL 4x4 row-major rotation matrix to 
unit quaternion.
   - same as q_from_row_matrix, except basic type is float, not double
```

<a id="sym-886911"></a>

## qgl_print_matrix

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/quat.h, строка 538 · prototype

```
void qgl_print_matrix(const qgl_matrix_type matrix)
```

Комментарий исходника

```
print gl-style matrix
```

<a id="sym-886912"></a>

## vrpn_Analog::vrpn_Analog

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Analog.h, строка 30 · prototype

```
vrpn_Analog::vrpn_Analog(const char * name,vrpn_Connection * c=NULL)
```

Вхождение вызова · строки 30–30

```
30 В теле другой функции вызывается vrpn_Analog(const char *name, vrpn_Connection *c = NULL). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-886913"></a>

## vrpn_Analog::print

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Analog.h, строка 33 · prototype

```
void vrpn_Analog::print(void)
```

Комментарий исходника

```
Print the status of the analog device
```

<a id="sym-886914"></a>

## vrpn_Analog::getNumChannels

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Analog.h, строка 35 · prototype

```
vrpn_int32 vrpn_Analog::getNumChannels(void) const
```

Реализация для этой записи пока не установлена.

<a id="sym-886915"></a>

## vrpn_Analog::register_types

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Analog.h, строка 45 · prototype

```
int vrpn_Analog::register_types(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-886916"></a>

## vrpn_Analog::encode_to

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Analog.h, строка 49 · prototype

```
vrpn_int32 vrpn_Analog::encode_to(char * buf)
```

Комментарий исходника

```
------------------------------------------------------------------
Routines used to send data from the server
```

<a id="sym-886917"></a>

## vrpn_Analog::report_changes

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Analog.h, строка 53 · prototype

```
void vrpn_Analog::report_changes(vrpn_uint32 class_of_service=vrpn_CONNECTION_LOW_LATENCY,const struct timeval time=vrpn_ANALOG_NOW)
```

Реализация для этой записи пока не установлена.

<a id="sym-886918"></a>

## vrpn_Analog::report

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Analog.h, строка 58 · prototype

```
void vrpn_Analog::report(vrpn_uint32 class_of_service=vrpn_CONNECTION_LOW_LATENCY,const struct timeval time=vrpn_ANALOG_NOW)
```

Реализация для этой записи пока не установлена.

<a id="sym-886919"></a>

## vrpn_Serial_Analog::vrpn_Serial_Analog

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Analog.h, строка 65 · prototype

```
vrpn_Serial_Analog::vrpn_Serial_Analog(const char * name,vrpn_Connection * connection,const char * port,int baud=9600,int bits=8,vrpn_SER_PARITY parity=vrpn_SER_PARITY_NONE,bool rts_flow=false)
```

Вхождение вызова · строки 65–68

```
65 В теле другой функции вызывается vrpn_Serial_Analog(const char *name, vrpn_Connection *connection, const char *port, int baud = 9600, int bits = 8, vrpn_SER_PARITY parity = vrpn_SER_PARITY_NONE, bool rts_flow = false). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-886920"></a>

## vrpn_Serial_Analog::~vrpn_Serial_Analog

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Analog.h, строка 69 · prototype

```
vrpn_Serial_Analog::~vrpn_Serial_Analog()
```

Реализация для этой записи пока не установлена.

<a id="sym-886921"></a>

## vrpn_Serial_Analog::read_available_characters

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Analog.h, строка 78 · prototype

```
int vrpn_Serial_Analog::read_available_characters(char * buffer,int bytes)
```

Реализация для этой записи пока не установлена.

<a id="sym-886922"></a>

## vrpn_Analog_Server::vrpn_Analog_Server

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Analog.h, строка 98 · prototype

```
vrpn_Analog_Server::vrpn_Analog_Server(const char * name,vrpn_Connection * c,vrpn_int32 numChannels=vrpn_CHANNEL_MAX)
```

Вхождение вызова · строки 98–99

```
98 В теле другой функции вызывается vrpn_Analog_Server(const char *name, vrpn_Connection *c, vrpn_int32 numChannels = vrpn_CHANNEL_MAX). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-886923"></a>

## vrpn_Analog_Server::report_changes

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Analog.h, строка 103 · prototype

```
void vrpn_Analog_Server::report_changes(vrpn_uint32 class_of_service=vrpn_CONNECTION_LOW_LATENCY,const struct timeval time=vrpn_ANALOG_NOW)
```

Реализация для этой записи пока не установлена.

<a id="sym-886924"></a>

## vrpn_Analog_Server::report

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Analog.h, строка 108 · prototype

```
void vrpn_Analog_Server::report(vrpn_uint32 class_of_service=vrpn_CONNECTION_LOW_LATENCY,const struct timeval time=vrpn_ANALOG_NOW)
```

Реализация для этой записи пока не установлена.

<a id="sym-886925"></a>

## vrpn_Analog_Server::mainloop

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Analog.h, строка 114 · function

```
void vrpn_Analog_Server::mainloop()
```

Передаёт управление server_mainloop без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 114–114

```
114 Вызывает server_mainloop()
```

<a id="sym-886926"></a>

## vrpn_Analog_Server::channels

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Analog.h, строка 117 · function

```
vrpn_float64 * vrpn_Analog_Server::channels(void)
```

AST · строки 117–117

```
117 Возвращает channel
```

<a id="sym-886927"></a>

## vrpn_Analog_Server::setNumChannels

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Analog.h, строка 122 · prototype

```
vrpn_int32 vrpn_Analog_Server::setNumChannels(vrpn_int32 sizeRequested)
```

Комментарий исходника

```
Sets the size of the array;  returns the size actually set.
(May be clamped to vrpn_CHANNEL_MAX)
This should be used before mainloop is ever called.
```

<a id="sym-886928"></a>

## vrpn_Clipping_Analog_Server::vrpn_Clipping_Analog_Server

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Analog.h, строка 132 · prototype

```
vrpn_Clipping_Analog_Server::vrpn_Clipping_Analog_Server(const char * name,vrpn_Connection * c,vrpn_int32 numChannels=vrpn_CHANNEL_MAX)
```

Вхождение вызова · строки 132–133

```
132 В теле другой функции вызывается vrpn_Clipping_Analog_Server(const char *name, vrpn_Connection *c, vrpn_int32 numChannels = vrpn_CHANNEL_MAX). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-886929"></a>

## vrpn_Clipping_Analog_Server::setClipValues

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Analog.h, строка 142 · prototype

```
int vrpn_Clipping_Analog_Server::setClipValues(int channel,double min,double lowzero,double highzero,double max)
```

Комментарий исходника

```
Set the clipping values for the specified channel.
min maps to -1, values between lowzero and highzero map to 0,
max maps to 1.  Values less than min map to -1, values larger
than max map to 1. Default for each channel is -1,0,0,1
It is possible to compress the range to [0..1] by setting the
minimum equal to the lowzero.
Returns 0 on success, -1 on failure.
```

<a id="sym-886930"></a>

## vrpn_Clipping_Analog_Server::setChannelValue

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Analog.h, строка 148 · prototype

```
int vrpn_Clipping_Analog_Server::setChannelValue(int channel,double value)
```

Комментарий исходника

```
This method should be used to set the value of a channel.
It will be scaled and clipped as described in setClipValues.
It returns 0 on success and -1 on failure.
```

<a id="sym-886931"></a>

## vrpn_Analog_Remote::vrpn_Analog_Remote

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Analog.h, строка 186 · prototype

```
vrpn_Analog_Remote::vrpn_Analog_Remote(const char * name,vrpn_Connection * c=NULL)
```

Комментарий исходника

```
The name of the analog device to connect to
Optional argument to be used when the Remote should listen on
a connection that is already open.
```

<a id="sym-886932"></a>

## vrpn_Analog_Remote::mainloop

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Analog.h, строка 189 · prototype

```
void vrpn_Analog_Remote::mainloop()
```

Комментарий исходника

```
This routine calls the mainloop of the connection it's on
```

<a id="sym-886933"></a>

## vrpn_Analog_Remote::register_change_handler

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Analog.h, строка 192 · function

```
int vrpn_Analog_Remote::register_change_handler(void * userdata,vrpn_ANALOGCHANGEHANDLER handler)
```

Возвращает результат d_callback_list.register_handler с аргументами userdata, handler. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 192–196

```
195 Возвращает d_callback_list.register_handler(userdata, handler)
```

<a id="sym-886934"></a>

## vrpn_Analog_Remote::unregister_change_handler

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Analog.h, строка 197 · function

```
int vrpn_Analog_Remote::unregister_change_handler(void * userdata,vrpn_ANALOGCHANGEHANDLER handler)
```

Возвращает результат d_callback_list.unregister_handler с аргументами userdata, handler. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 197–201

```
200 Возвращает d_callback_list.unregister_handler(userdata, handler)
```

<a id="sym-886935"></a>

## vrpn_Analog_Remote::handle_change_message

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Analog.h, строка 207 · prototype

```
int VRPN_CALLBACK vrpn_Analog_Remote::handle_change_message(void * userdata,vrpn_HANDLERPARAM p)
```

Реализация для этой записи пока не установлена.

<a id="sym-886936"></a>

## vrpn_Analog_Output::vrpn_Analog_Output

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Analog_Output.h, строка 28 · prototype

```
vrpn_Analog_Output::vrpn_Analog_Output(const char * name,vrpn_Connection * c=NULL)
```

Вхождение вызова · строки 28–28

```
28 В теле другой функции вызывается vrpn_Analog_Output(const char* name, vrpn_Connection* c = NULL). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-886937"></a>

## vrpn_Analog_Output::o_print

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Analog_Output.h, строка 31 · prototype

```
void vrpn_Analog_Output::o_print(void)
```

Комментарий исходника

```
Print the status of the analog output device
```

<a id="sym-886938"></a>

## vrpn_Analog_Output::getNumChannels

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Analog_Output.h, строка 33 · function

```
vrpn_int32 vrpn_Analog_Output::getNumChannels() const
```

AST · строки 33–33

```
33 Возвращает o_num_channel
```

<a id="sym-886939"></a>

## vrpn_Analog_Output::register_types

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Analog_Output.h, строка 47 · prototype

```
int vrpn_Analog_Output::register_types(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-886940"></a>

## vrpn_Analog_Output_Server::vrpn_Analog_Output_Server

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Analog_Output.h, строка 58 · prototype

```
vrpn_Analog_Output_Server::vrpn_Analog_Output_Server(const char * name,vrpn_Connection * c,vrpn_int32 numChannels=vrpn_CHANNEL_MAX)
```

Вхождение вызова · строки 58–59

```
58 В теле другой функции вызывается vrpn_Analog_Output_Server(const char* name, vrpn_Connection* c, vrpn_int32 numChannels = vrpn_CHANNEL_MAX). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-886941"></a>

## vrpn_Analog_Output_Server::~vrpn_Analog_Output_Server

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Analog_Output.h, строка 60 · prototype

```
vrpn_Analog_Output_Server::~vrpn_Analog_Output_Server(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-886942"></a>

## vrpn_Analog_Output_Server::mainloop

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Analog_Output.h, строка 62 · function

```
void vrpn_Analog_Output_Server::mainloop()
```

Передаёт управление server_mainloop без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 62–62

```
62 Вызывает server_mainloop()
```

<a id="sym-886943"></a>

## vrpn_Analog_Output_Server::setNumChannels

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Analog_Output.h, строка 67 · prototype

```
vrpn_int32 vrpn_Analog_Output_Server::setNumChannels(vrpn_int32 sizeRequested)
```

Комментарий исходника

```
Sets the size of the array;  returns the size actually set.
(May be clamped to vrpn_CHANNEL_MAX)
This should be used before mainloop is ever called.
```

<a id="sym-886944"></a>

## vrpn_Analog_Output_Server::o_channels

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Analog_Output.h, строка 70 · function

```
const vrpn_float64 * vrpn_Analog_Output_Server::o_channels(void) const
```

AST · строки 70–70

```
70 Возвращает o_channel
```

<a id="sym-886945"></a>

## vrpn_Analog_Output_Server::report_num_channels

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Analog_Output.h, строка 73 · prototype

```
bool vrpn_Analog_Output_Server::report_num_channels(vrpn_uint32 class_of_service=vrpn_CONNECTION_RELIABLE)
```

Реализация для этой записи пока не установлена.

<a id="sym-886946"></a>

## vrpn_Analog_Output_Server::encode_num_channels_to

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Analog_Output.h, строка 75 · prototype

```
vrpn_int32 vrpn_Analog_Output_Server::encode_num_channels_to(char * buf,vrpn_int32 num)
```

Реализация для этой записи пока не установлена.

<a id="sym-886947"></a>

## vrpn_Analog_Output_Server::handle_request_message

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Analog_Output.h, строка 82 · prototype

```
int VRPN_CALLBACK vrpn_Analog_Output_Server::handle_request_message(void * userdata,vrpn_HANDLERPARAM p)
```

Реализация для этой записи пока не установлена.

<a id="sym-886948"></a>

## vrpn_Analog_Output_Server::handle_request_channels_message

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Analog_Output.h, строка 89 · prototype

```
int VRPN_CALLBACK vrpn_Analog_Output_Server::handle_request_channels_message(void * userdata,vrpn_HANDLERPARAM p)
```

Реализация для этой записи пока не установлена.

<a id="sym-886949"></a>

## vrpn_Analog_Output_Server::handle_got_connection

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Analog_Output.h, строка 94 · prototype

```
int VRPN_CALLBACK vrpn_Analog_Output_Server::handle_got_connection(void * userdata,vrpn_HANDLERPARAM p)
```

Реализация для этой записи пока не установлена.

<a id="sym-886950"></a>

## vrpn_Analog_Output_Callback_Server::vrpn_Analog_Output_Callback_Server

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Analog_Output.h, строка 116 · prototype

```
vrpn_Analog_Output_Callback_Server::vrpn_Analog_Output_Callback_Server(const char * name,vrpn_Connection * c,vrpn_int32 numChannels=vrpn_CHANNEL_MAX)
```

Вхождение вызова · строки 116–118

```
116 В теле другой функции вызывается vrpn_Analog_Output_Callback_Server( const char* name, vrpn_Connection* c, vrpn_int32 numChannels = vrpn_CHANNEL_MAX). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-886951"></a>

## vrpn_Analog_Output_Callback_Server::~vrpn_Analog_Output_Callback_Server

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Analog_Output.h, строка 119 · prototype

```
vrpn_Analog_Output_Callback_Server::~vrpn_Analog_Output_Callback_Server(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-886952"></a>

## vrpn_Analog_Output_Callback_Server::register_change_handler

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Analog_Output.h, строка 126 · function

```
int vrpn_Analog_Output_Callback_Server::register_change_handler(void * userdata,vrpn_ANALOGOUTPUTCHANGEHANDLER handler)
```

Возвращает результат d_callback_list.register_handler с аргументами userdata, handler. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 126–130

```
129 Возвращает d_callback_list.register_handler(userdata, handler)
```

<a id="sym-886953"></a>

## vrpn_Analog_Output_Callback_Server::unregister_change_handler

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Analog_Output.h, строка 132 · function

```
int vrpn_Analog_Output_Callback_Server::unregister_change_handler(void * userdata,vrpn_ANALOGOUTPUTCHANGEHANDLER handler)
```

Возвращает результат d_callback_list.unregister_handler с аргументами userdata, handler. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 132–136

```
135 Возвращает d_callback_list.unregister_handler(userdata, handler)
```

<a id="sym-886954"></a>

## vrpn_Analog_Output_Callback_Server::handle_change_message

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Analog_Output.h, строка 144 · prototype

```
int VRPN_CALLBACK vrpn_Analog_Output_Callback_Server::handle_change_message(void * userdata,vrpn_HANDLERPARAM p)
```

Реализация для этой записи пока не установлена.

<a id="sym-886955"></a>

## vrpn_Analog_Output_Remote::vrpn_Analog_Output_Remote

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Analog_Output.h, строка 159 · prototype

```
vrpn_Analog_Output_Remote::vrpn_Analog_Output_Remote(const char * name,vrpn_Connection * c=NULL)
```

Комментарий исходника

```
The name of the analog device to connect to
Optional argument to be used when the Remote should listen on
a connection that is already open.
```

<a id="sym-886956"></a>

## vrpn_Analog_Output_Remote::~vrpn_Analog_Output_Remote

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Analog_Output.h, строка 160 · prototype

```
vrpn_Analog_Output_Remote::~vrpn_Analog_Output_Remote(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-886957"></a>

## vrpn_Analog_Output_Remote::mainloop

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Analog_Output.h, строка 163 · prototype

```
void vrpn_Analog_Output_Remote::mainloop()
```

Комментарий исходника

```
This routine calls the mainloop of the connection it's on
```

<a id="sym-886958"></a>

## vrpn_Analog_Output_Remote::request_change_channel_value

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Analog_Output.h, строка 167 · prototype

```
bool vrpn_Analog_Output_Remote::request_change_channel_value(unsigned int chan,vrpn_float64 val,vrpn_uint32 class_of_service=vrpn_CONNECTION_RELIABLE)
```

Комментарий исходника

```
Request the analog to change its value to the one specified.
Returns false on failure.
```

<a id="sym-886959"></a>

## vrpn_Analog_Output_Remote::request_change_channels

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Analog_Output.h, строка 177 · prototype

```
bool vrpn_Analog_Output_Remote::request_change_channels(int num,vrpn_float64 * vals,vrpn_uint32 class_of_service=vrpn_CONNECTION_RELIABLE)
```

Комментарий исходника

```
Request the analog to change values all at once.  If more values are
given
than we have channels, the extra values are discarded.  If less values
are
given than we have channels, the extra channels are set to 0.
Returns false on failure
```

<a id="sym-886960"></a>

## vrpn_Analog_Output_Remote::handle_report_num_channels

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Analog_Output.h, строка 184 · prototype

```
int VRPN_CALLBACK vrpn_Analog_Output_Remote::handle_report_num_channels(void * userdata,vrpn_HANDLERPARAM p)
```

Реализация для этой записи пока не установлена.

<a id="sym-886961"></a>

## vrpn_Analog_Output_Remote::encode_change_to

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Analog_Output.h, строка 187 · prototype

```
vrpn_int32 vrpn_Analog_Output_Remote::encode_change_to(char * buf,vrpn_int32 chan,vrpn_float64 val)
```

Комментарий исходника

```
Routines used to send requests from the client
```

<a id="sym-886962"></a>

## vrpn_Analog_Output_Remote::encode_change_channels_to

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Analog_Output.h, строка 189 · prototype

```
vrpn_int32 vrpn_Analog_Output_Remote::encode_change_channels_to(char * buf,vrpn_int32 num,vrpn_float64 * vals)
```

Реализация для этой записи пока не установлена.

<a id="sym-886963"></a>

## vrpn::assertion_failed

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Assert.h, строка 138 · prototype

```
VRPN_API void vrpn::assertion_failed(char const * expr,char const * function,char const * file,long line)
```

Реализация для этой записи пока не установлена.

<a id="sym-886964"></a>

## vrpn::assertion_failed_msg

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Assert.h, строка 140 · prototype

```
VRPN_API void vrpn::assertion_failed_msg(char const * expr,char const * msg,char const * function,char const * file,long line)
```

Реализация для этой записи пока не установлена.

<a id="sym-886965"></a>

## vrpn_Auxiliary_Logger::vrpn_Auxiliary_Logger

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Auxiliary_Logger.h, строка 29 · prototype

```
vrpn_Auxiliary_Logger::vrpn_Auxiliary_Logger(const char * name,vrpn_Connection * c)
```

Вхождение вызова · строки 29–29

```
29 В теле другой функции вызывается vrpn_Auxiliary_Logger(const char *name, vrpn_Connection *c). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-886966"></a>

## vrpn_Auxiliary_Logger::register_types

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Auxiliary_Logger.h, строка 33 · prototype

```
int vrpn_Auxiliary_Logger::register_types(void)
```

Комментарий исходника

```
Handle registration of all message types we're going to deal with.
```

<a id="sym-886967"></a>

## vrpn_Auxiliary_Logger::pack_log_message_of_type

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Auxiliary_Logger.h, строка 42 · prototype

```
bool vrpn_Auxiliary_Logger::pack_log_message_of_type(vrpn_int32 type,const char * local_in_logfile_name,const char * local_out_logfile_name,const char * remote_in_logfile_name,const char * remote_out_logfile_name)
```

Комментарий исходника

```
Pack a log description into the message whose type is passed
as the parameter (this is used to pack both the request and
report messages.
```

<a id="sym-886968"></a>

## vrpn_Auxiliary_Logger::unpack_log_message_from_buffer

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Auxiliary_Logger.h, строка 54 · prototype

```
bool vrpn_Auxiliary_Logger::unpack_log_message_from_buffer(const char * buf,vrpn_int32 buflen,char ** local_in_logfile_name,char ** local_out_logfile_name,char ** remote_in_logfile_name,char ** remote_out_logfile_name)
```

Комментарий исходника

```
Unpack a log description from a message into the four strings that
were passed in (this is used to unpack both the request and the
report messages).
NOTE: This routine will allocate space for the strings.  The caller
must delete [] this space when they are done with it to avoid
memory leaks.
```

<a id="sym-886969"></a>

## vrpn_Auxiliary_Logger_Server::vrpn_Auxiliary_Logger_Server

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Auxiliary_Logger.h, строка 67 · prototype

```
vrpn_Auxiliary_Logger_Server::vrpn_Auxiliary_Logger_Server(const char * name,vrpn_Connection * c)
```

Вхождение вызова · строки 67–67

```
67 В теле другой функции вызывается vrpn_Auxiliary_Logger_Server(const char *name, vrpn_Connection *c). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-886970"></a>

## vrpn_Auxiliary_Logger_Server::mainloop

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Auxiliary_Logger.h, строка 70 · function

```
void vrpn_Auxiliary_Logger_Server::mainloop(void)
```

Передаёт управление server_mainloop без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 70–70

```
70 Вызывает server_mainloop()
```

<a id="sym-886971"></a>

## vrpn_Auxiliary_Logger_Server::handle_request_logging

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Auxiliary_Logger.h, строка 84 · prototype

```
void vrpn_Auxiliary_Logger_Server::handle_request_logging(const char * local_in_logfile_name,const char * local_out_logfile_name,const char * remote_in_logfile_name,const char * remote_out_logfile_name)
```

Явное объявление · строки 84–84

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-886972"></a>

## vrpn_Auxiliary_Logger_Server::send_report_logging

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Auxiliary_Logger.h, строка 91 · function

```
bool vrpn_Auxiliary_Logger_Server::send_report_logging(const char * local_in_logfile_name,const char * local_out_logfile_name,const char * remote_in_logfile_name,const char * remote_out_logfile_name)
```

AST · строки 91–102

```
96 Если (!d_connection)
97   Возвращает false
99 Возвращает pack_log_message_of_type( report_logging_m_id, local_in_logfile_name, local_out_logfile_name, remote_in_logfile_name, remote_out_logfile_name)
```

<a id="sym-886973"></a>

## vrpn_Auxiliary_Logger_Server::handle_dropped_last_connection

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Auxiliary_Logger.h, строка 110 · prototype

```
void vrpn_Auxiliary_Logger_Server::handle_dropped_last_connection(void)
```

Комментарий исходника

```
Handle dropped last connection on server object by turning off
logging.  The static method basically looks up the this
pointer and calls the virtual method.  A derived class should
re-implement the non-static method below if it doesn't want to drop all
logging or if it wants to do something else in addition.  The static
method basically just calls the non-static method.
```

<a id="sym-886974"></a>

## vrpn_Auxiliary_Logger_Server::static_handle_dropped_last_connection

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Auxiliary_Logger.h, строка 114 · prototype

```
int VRPN_CALLBACK vrpn_Auxiliary_Logger_Server::static_handle_dropped_last_connection(void * userdata,vrpn_HANDLERPARAM p)
```

Реализация для этой записи пока не установлена.

<a id="sym-886975"></a>

## vrpn_Auxiliary_Logger_Server::static_handle_request_logging

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Auxiliary_Logger.h, строка 119 · prototype

```
int VRPN_CALLBACK vrpn_Auxiliary_Logger_Server::static_handle_request_logging(void * userdata,vrpn_HANDLERPARAM p)
```

Реализация для этой записи пока не установлена.

<a id="sym-886976"></a>

## vrpn_Auxiliary_Logger_Server::handle_request_logging_status

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Auxiliary_Logger.h, строка 122 · prototype

```
void vrpn_Auxiliary_Logger_Server::handle_request_logging_status()
```

Явное объявление · строки 122–122

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-886977"></a>

## vrpn_Auxiliary_Logger_Server::static_handle_request_logging_status

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Auxiliary_Logger.h, строка 124 · prototype

```
int VRPN_CALLBACK vrpn_Auxiliary_Logger_Server::static_handle_request_logging_status(void * userdata,vrpn_HANDLERPARAM p)
```

Реализация для этой записи пока не установлена.

<a id="sym-886978"></a>

## vrpn_Auxiliary_Logger_Server_Generic::vrpn_Auxiliary_Logger_Server_Generic

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Auxiliary_Logger.h, строка 137 · prototype

```
vrpn_Auxiliary_Logger_Server_Generic::vrpn_Auxiliary_Logger_Server_Generic(const char * logger_name,const char * connection_to_log,vrpn_Connection * c=NULL)
```

Комментарий исходника

```
Does not start logging, just records what to log when it is started.
```

<a id="sym-886979"></a>

## vrpn_Auxiliary_Logger_Server_Generic::~vrpn_Auxiliary_Logger_Server_Generic

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Auxiliary_Logger.h, строка 140 · prototype

```
vrpn_Auxiliary_Logger_Server_Generic::~vrpn_Auxiliary_Logger_Server_Generic()
```

Реализация для этой записи пока не установлена.

<a id="sym-886980"></a>

## vrpn_Auxiliary_Logger_Server_Generic::handle_request_logging

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Auxiliary_Logger.h, строка 148 · prototype

```
void vrpn_Auxiliary_Logger_Server_Generic::handle_request_logging(const char * local_in_logfile_name,const char * local_out_logfile_name,const char * remote_in_logfile_name,const char * remote_out_logfile_name)
```

Комментарий исходника

```
Close an existing logging connection, then (if any of the file
names are non-empty) open a new logging connection to the
connection we are to log (even if this process already has a
connection to it) and then send back the report that we've started
logging if we are able.  If we cannot open it, then fill in all
blank names for the return report.
```

<a id="sym-886981"></a>

## vrpn_Auxiliary_Logger_Server_Generic::handle_request_logging_status

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Auxiliary_Logger.h, строка 153 · prototype

```
void vrpn_Auxiliary_Logger_Server_Generic::handle_request_logging_status()
```

Реализация для этой записи пока не установлена.

<a id="sym-886982"></a>

## vrpn_Auxiliary_Logger_Server_Generic::mainloop

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Auxiliary_Logger.h, строка 158 · function

```
void vrpn_Auxiliary_Logger_Server_Generic::mainloop(void)
```

AST · строки 158–165

```
160 Если (d_logging_connection)
161   Вызывает d_logging_connection->mainloop()
162   Вызывает d_logging_connection->save_log_so_far()
164 Вызывает vrpn_Auxiliary_Logger_Server::mainloop()
```

<a id="sym-886983"></a>

## vrpn_Auxiliary_Logger_Remote::vrpn_Auxiliary_Logger_Remote

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Auxiliary_Logger.h, строка 194 · prototype

```
vrpn_Auxiliary_Logger_Remote::vrpn_Auxiliary_Logger_Remote(const char * name,vrpn_Connection * c=NULL)
```

Вхождение вызова · строки 194–194

```
194 В теле другой функции вызывается vrpn_Auxiliary_Logger_Remote(const char *name, vrpn_Connection *c = NULL). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-886984"></a>

## vrpn_Auxiliary_Logger_Remote::send_logging_request

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Auxiliary_Logger.h, строка 207 · function

```
bool vrpn_Auxiliary_Logger_Remote::send_logging_request(const char * local_in_logfile_name,const char * local_out_logfile_name="",const char * remote_in_logfile_name="",const char * remote_out_logfile_name="")
```

AST · строки 207–218

```
212 Если (!d_connection)
213   Возвращает false
215 Возвращает pack_log_message_of_type( request_logging_m_id, local_in_logfile_name, local_out_logfile_name, remote_in_logfile_name, remote_out_logfile_name)
```

<a id="sym-886985"></a>

## vrpn_Auxiliary_Logger_Remote::send_logging_status_request

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Auxiliary_Logger.h, строка 220 · function

```
bool vrpn_Auxiliary_Logger_Remote::send_logging_status_request()
```

AST · строки 220–227

```
222 Если (!d_connection)
223   Возвращает false
225 Возвращает pack_log_message_of_type(request_logging_status_m_id, NULL, NULL, NULL, NULL)
```

<a id="sym-886986"></a>

## vrpn_Auxiliary_Logger_Remote::register_report_handler

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Auxiliary_Logger.h, строка 230 · function

```
int vrpn_Auxiliary_Logger_Remote::register_report_handler(void * userdata,vrpn_AUXLOGGERREPORTHANDLER handler)
```

Возвращает результат d_callback_list.register_handler с аргументами userdata, handler. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 230–234

```
233 Возвращает d_callback_list.register_handler(userdata, handler)
```

<a id="sym-886987"></a>

## vrpn_Auxiliary_Logger_Remote::unregister_report_handler

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Auxiliary_Logger.h, строка 235 · function

```
int vrpn_Auxiliary_Logger_Remote::unregister_report_handler(void * userdata,vrpn_AUXLOGGERREPORTHANDLER handler)
```

Возвращает результат d_callback_list.unregister_handler с аргументами userdata, handler. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 235–239

```
238 Возвращает d_callback_list.unregister_handler(userdata, handler)
```

<a id="sym-886988"></a>

## vrpn_Auxiliary_Logger_Remote::mainloop

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Auxiliary_Logger.h, строка 242 · prototype

```
void vrpn_Auxiliary_Logger_Remote::mainloop(void)
```

Комментарий исходника

```
This routine calls the mainloop of the connection it's on
```

<a id="sym-886989"></a>

## vrpn_Auxiliary_Logger_Remote::handle_report_message

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_Auxiliary_Logger.h, строка 250 · prototype

```
int VRPN_CALLBACK vrpn_Auxiliary_Logger_Remote::handle_report_message(void * userdata,vrpn_HANDLERPARAM p)
```

Реализация для этой записи пока не установлена.

<a id="sym-886990"></a>

## vrpn_TextPrinter::vrpn_TextPrinter

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_BaseClass.h, строка 126 · prototype

```
vrpn_TextPrinter::vrpn_TextPrinter()
```

Вхождение вызова · строки 126–126

```
126 В теле другой функции вызывается vrpn_TextPrinter(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-886991"></a>

## vrpn_TextPrinter::~vrpn_TextPrinter

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_BaseClass.h, строка 127 · prototype

```
vrpn_TextPrinter::~vrpn_TextPrinter()
```

Реализация для этой записи пока не установлена.

<a id="sym-886992"></a>

## vrpn_TextPrinter::add_object

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_BaseClass.h, строка 135 · prototype

```
int vrpn_TextPrinter::add_object(vrpn_BaseClass * o)
```

Комментарий исходника

```
Adds an object to the list of watched objects (multiple registration
of the same object will result in only one printing for each message
from the object). Returns 0 on success and -1 on failure.
YOU MUST REMOVE any objects from a vrpn_TextPrinter that you create
before destroying the printer if any connection objects survive,
otherwise they may call a callback function on the destroyed object.
```

<a id="sym-886993"></a>

## vrpn_TextPrinter::remove_object

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_BaseClass.h, строка 140 · prototype

```
void vrpn_TextPrinter::remove_object(vrpn_BaseClass * o)
```

Комментарий исходника

```
Remove an object from the list of watched objects (multiple deletions
of the object will not cause any error condition; deletions of
unregistered objects will not cause errors).
```

<a id="sym-886994"></a>

## vrpn_TextPrinter::set_min_level_to_print

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_BaseClass.h, строка 144 · prototype

```
void vrpn_TextPrinter::set_min_level_to_print(vrpn_TEXT_SEVERITY severity,vrpn_uint32 level=0)
```

Комментарий исходника

```
Change the level of printing for the object (sets the minimum level to
print). Default is Warnings and Errors of all levels.
```

<a id="sym-886995"></a>

## vrpn_TextPrinter::set_ostream_to_use

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_BaseClass.h, строка 149 · prototype

```
void vrpn_TextPrinter::set_ostream_to_use(FILE * o)
```

Комментарий исходника

```
Change the ostream that will be used to print messages.  Setting a
NULL ostream results in no printing.
```

<a id="sym-886996"></a>

## vrpn_TextPrinter::text_message_handler

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_BaseClass.h, строка 174 · prototype

```
int VRPN_CALLBACK vrpn_TextPrinter::text_message_handler(void * userdata,vrpn_HANDLERPARAM p)
```

Реализация для этой записи пока не установлена.

<a id="sym-886997"></a>

## vrpn_BaseClassUnique::vrpn_BaseClassUnique

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_BaseClass.h, строка 190 · prototype

```
vrpn_BaseClassUnique::vrpn_BaseClassUnique()
```

Вхождение вызова · строки 190–190

```
190 В теле другой функции вызывается vrpn_BaseClassUnique(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-886998"></a>

## vrpn_BaseClassUnique::~vrpn_BaseClassUnique

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_BaseClass.h, строка 191 · prototype

```
vrpn_BaseClassUnique::~vrpn_BaseClassUnique()
```

Реализация для этой записи пока не установлена.

<a id="sym-886999"></a>

## vrpn_BaseClassUnique::connectionPtr

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_BaseClass.h, строка 194 · function

```
vrpn_Connection * vrpn_BaseClassUnique::connectionPtr()
```

AST · строки 194–194

```
194 Возвращает d_connection
```

<a id="sym-887000"></a>

## vrpn_BaseClassUnique::SendTextMessageBoundCall::SendTextMessageBoundCall

Plugins/VirtualProduction/LiveLinkVRPN/ThirdParty/VRPN/Include/vrpn/vrpn_BaseClass.h, строка 205 · function

```
vrpn_BaseClassUnique::SendTextMessageBoundCall::SendTextMessageBoundCall(vrpn_BaseClassUnique * device,vrpn_TEXT_SEVERITY type)
```

AST · строки 205–210

```
207 Инициализирует — : _p(device) , _severity(type)
209 Пустое тело функции.
```

