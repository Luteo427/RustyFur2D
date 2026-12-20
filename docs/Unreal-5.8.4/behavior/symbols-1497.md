# Записи 1496001–1497000

[По модулям](README.md) · [Предыдущий том](symbols-1496.md) · [Следующий том](symbols-1498.md)

<a id="sym-1496001"></a>

## INetworkReplayStreamer::IsLoadingCheckpoint

Source/Runtime/NetworkReplayStreaming/NetworkReplayStreaming/Public/NetworkReplayStreaming.h, строка 544 · prototype

```
bool INetworkReplayStreamer::IsLoadingCheckpoint() const
```

Явное объявление · строки 544–544

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1496002"></a>

## INetworkReplayStreamer::AddEvent

Source/Runtime/NetworkReplayStreaming/NetworkReplayStreaming/Public/NetworkReplayStreaming.h, строка 545 · prototype

```
void INetworkReplayStreamer::AddEvent(const uint32 TimeInMS,const FString & Group,const FString & Meta,const TArray<uint8> & Data)
```

Явное объявление · строки 545–545

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1496003"></a>

## INetworkReplayStreamer::AddOrUpdateEvent

Source/Runtime/NetworkReplayStreaming/NetworkReplayStreaming/Public/NetworkReplayStreaming.h, строка 546 · prototype

```
void INetworkReplayStreamer::AddOrUpdateEvent(const FString & Name,const uint32 TimeInMS,const FString & Group,const FString & Meta,const TArray<uint8> & Data)
```

Явное объявление · строки 546–546

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1496004"></a>

## INetworkReplayStreamer::EnumerateEvents

Source/Runtime/NetworkReplayStreaming/NetworkReplayStreaming/Public/NetworkReplayStreaming.h, строка 548 · prototype

```
void INetworkReplayStreamer::EnumerateEvents(const FString & Group,const FEnumerateEventsCallback & Delegate)
```

Явное объявление · строки 548–548

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1496005"></a>

## INetworkReplayStreamer::EnumerateEvents

Source/Runtime/NetworkReplayStreaming/NetworkReplayStreaming/Public/NetworkReplayStreaming.h, строка 550 · prototype

```
void INetworkReplayStreamer::EnumerateEvents(const FString & ReplayName,const FString & Group,const FEnumerateEventsCallback & Delegate)
```

Явное объявление · строки 550–550

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1496006"></a>

## INetworkReplayStreamer::EnumerateEvents

Source/Runtime/NetworkReplayStreaming/NetworkReplayStreaming/Public/NetworkReplayStreaming.h, строка 551 · prototype

```
void INetworkReplayStreamer::EnumerateEvents(const FString & ReplayName,const FString & Group,const int32 UserIndex,const FEnumerateEventsCallback & Delegate)
```

Явное объявление · строки 551–551

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1496007"></a>

## INetworkReplayStreamer::RequestEventData

Source/Runtime/NetworkReplayStreaming/NetworkReplayStreaming/Public/NetworkReplayStreaming.h, строка 553 · prototype

```
void INetworkReplayStreamer::RequestEventData(const FString & EventID,const FRequestEventDataCallback & Delegate)
```

Явное объявление · строки 553–553

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1496008"></a>

## INetworkReplayStreamer::RequestEventData

Source/Runtime/NetworkReplayStreaming/NetworkReplayStreaming/Public/NetworkReplayStreaming.h, строка 554 · prototype

```
void INetworkReplayStreamer::RequestEventData(const FString & ReplayName,const FString & EventID,const FRequestEventDataCallback & Delegate)
```

Явное объявление · строки 554–554

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1496009"></a>

## INetworkReplayStreamer::RequestEventData

Source/Runtime/NetworkReplayStreaming/NetworkReplayStreaming/Public/NetworkReplayStreaming.h, строка 555 · prototype

```
void INetworkReplayStreamer::RequestEventData(const FString & ReplayName,const FString & EventID,const int32 UserIndex,const FRequestEventDataCallback & Delegate)
```

Явное объявление · строки 555–555

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1496010"></a>

## INetworkReplayStreamer::RequestEventGroupData

Source/Runtime/NetworkReplayStreaming/NetworkReplayStreaming/Public/NetworkReplayStreaming.h, строка 557 · prototype

```
void INetworkReplayStreamer::RequestEventGroupData(const FString & Group,const FRequestEventGroupDataCallback & Delegate)
```

Явное объявление · строки 557–557

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1496011"></a>

## INetworkReplayStreamer::RequestEventGroupData

Source/Runtime/NetworkReplayStreaming/NetworkReplayStreaming/Public/NetworkReplayStreaming.h, строка 558 · prototype

```
void INetworkReplayStreamer::RequestEventGroupData(const FString & ReplayName,const FString & Group,const FRequestEventGroupDataCallback & Delegate)
```

Явное объявление · строки 558–558

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1496012"></a>

## INetworkReplayStreamer::RequestEventGroupData

Source/Runtime/NetworkReplayStreaming/NetworkReplayStreaming/Public/NetworkReplayStreaming.h, строка 559 · prototype

```
void INetworkReplayStreamer::RequestEventGroupData(const FString & ReplayName,const FString & Group,const int32 UserIndex,const FRequestEventGroupDataCallback & Delegate)
```

Явное объявление · строки 559–559

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1496013"></a>

## INetworkReplayStreamer::SearchEvents

Source/Runtime/NetworkReplayStreaming/NetworkReplayStreaming/Public/NetworkReplayStreaming.h, строка 561 · prototype

```
void INetworkReplayStreamer::SearchEvents(const FString & EventGroup,const FSearchEventsCallback & Delegate)
```

Явное объявление · строки 561–561

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1496014"></a>

## INetworkReplayStreamer::RefreshHeader

Source/Runtime/NetworkReplayStreaming/NetworkReplayStreaming/Public/NetworkReplayStreaming.h, строка 562 · prototype

```
void INetworkReplayStreamer::RefreshHeader()
```

Явное объявление · строки 562–562

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1496015"></a>

## INetworkReplayStreamer::DownloadHeader

Source/Runtime/NetworkReplayStreaming/NetworkReplayStreaming/Public/NetworkReplayStreaming.h, строка 564 · prototype

```
void INetworkReplayStreamer::DownloadHeader(const FDownloadHeaderCallback & Delegate)
```

Явное объявление · строки 564–564

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1496016"></a>

## INetworkReplayStreamer::KeepReplay

Source/Runtime/NetworkReplayStreaming/NetworkReplayStreaming/Public/NetworkReplayStreaming.h, строка 572 · prototype

```
void INetworkReplayStreamer::KeepReplay(const FString & ReplayName,const bool bKeep,const FKeepReplayCallback & Delegate)
```

Явное объявление · строки 572–572

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1496017"></a>

## INetworkReplayStreamer::KeepReplay

Source/Runtime/NetworkReplayStreaming/NetworkReplayStreaming/Public/NetworkReplayStreaming.h, строка 573 · prototype

```
void INetworkReplayStreamer::KeepReplay(const FString & ReplayName,const bool bKeep,const int32 UserIndex,const FKeepReplayCallback & Delegate)
```

Явное объявление · строки 573–573

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1496018"></a>

## INetworkReplayStreamer::RenameReplayFriendlyName

Source/Runtime/NetworkReplayStreaming/NetworkReplayStreaming/Public/NetworkReplayStreaming.h, строка 582 · prototype

```
void INetworkReplayStreamer::RenameReplayFriendlyName(const FString & ReplayName,const FString & NewFriendlyName,const FRenameReplayCallback & Delegate)
```

Явное объявление · строки 582–582

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1496019"></a>

## INetworkReplayStreamer::RenameReplayFriendlyName

Source/Runtime/NetworkReplayStreaming/NetworkReplayStreaming/Public/NetworkReplayStreaming.h, строка 583 · prototype

```
void INetworkReplayStreamer::RenameReplayFriendlyName(const FString & ReplayName,const FString & NewFriendlyName,const int32 UserIndex,const FRenameReplayCallback & Delegate)
```

Явное объявление · строки 583–583

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1496020"></a>

## INetworkReplayStreamer::RenameReplay

Source/Runtime/NetworkReplayStreaming/NetworkReplayStreaming/Public/NetworkReplayStreaming.h, строка 592 · prototype

```
void INetworkReplayStreamer::RenameReplay(const FString & ReplayName,const FString & NewName,const FRenameReplayCallback & Delegate)
```

Явное объявление · строки 592–592

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1496021"></a>

## INetworkReplayStreamer::RenameReplay

Source/Runtime/NetworkReplayStreaming/NetworkReplayStreaming/Public/NetworkReplayStreaming.h, строка 593 · prototype

```
void INetworkReplayStreamer::RenameReplay(const FString & ReplayName,const FString & NewName,const int32 UserIndex,const FRenameReplayCallback & Delegate)
```

Явное объявление · строки 593–593

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1496022"></a>

## INetworkReplayStreamer::IsLive

Source/Runtime/NetworkReplayStreaming/NetworkReplayStreaming/Public/NetworkReplayStreaming.h, строка 596 · prototype

```
bool INetworkReplayStreamer::IsLive() const
```

Явное объявление · строки 596–596

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1496023"></a>

## INetworkReplayStreamer::GetReplayID

Source/Runtime/NetworkReplayStreaming/NetworkReplayStreaming/Public/NetworkReplayStreaming.h, строка 599 · prototype

```
FString INetworkReplayStreamer::GetReplayID() const
```

Явное объявление · строки 599–599

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1496024"></a>

## INetworkReplayStreamer::GetReplayStreamerState

Source/Runtime/NetworkReplayStreaming/NetworkReplayStreaming/Public/NetworkReplayStreaming.h, строка 602 · function

```
EReplayStreamerState INetworkReplayStreamer::GetReplayStreamerState() const
```

AST · строки 602–602

```
602 Возвращает EReplayStreamerState::Idle
```

<a id="sym-1496025"></a>

## INetworkReplayStreamer::DeleteFinishedStream

Source/Runtime/NetworkReplayStreaming/NetworkReplayStreaming/Public/NetworkReplayStreaming.h, строка 610 · prototype

```
void INetworkReplayStreamer::DeleteFinishedStream(const FString & StreamName,const FDeleteFinishedStreamCallback & Delegate)
```

Явное объявление · строки 610–610

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1496026"></a>

## INetworkReplayStreamer::DeleteFinishedStream

Source/Runtime/NetworkReplayStreaming/NetworkReplayStreaming/Public/NetworkReplayStreaming.h, строка 611 · prototype

```
void INetworkReplayStreamer::DeleteFinishedStream(const FString & StreamName,const int32 UserIndex,const FDeleteFinishedStreamCallback & Delegate)
```

Явное объявление · строки 611–611

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1496027"></a>

## INetworkReplayStreamer::EnumerateStreams

Source/Runtime/NetworkReplayStreaming/NetworkReplayStreaming/Public/NetworkReplayStreaming.h, строка 617 · prototype

```
void INetworkReplayStreamer::EnumerateStreams(const FNetworkReplayVersion & ReplayVersion,const int32 UserIndex,const FString & MetaString,const TArray<FString> & ExtraParms,const FEnumerateStreamsCallback & Delegate)
```

Явное объявление · строки 617–617

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1496028"></a>

## INetworkReplayStreamer::EnumerateRecentStreams

Source/Runtime/NetworkReplayStreaming/NetworkReplayStreaming/Public/NetworkReplayStreaming.h, строка 624 · prototype

```
void INetworkReplayStreamer::EnumerateRecentStreams(const FNetworkReplayVersion & ReplayVersion,const int32 UserIndex,const FEnumerateStreamsCallback & Delegate)
```

Явное объявление · строки 624–624

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1496029"></a>

## INetworkReplayStreamer::GetLastError

Source/Runtime/NetworkReplayStreaming/NetworkReplayStreaming/Public/NetworkReplayStreaming.h, строка 629 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS ENetworkReplayError::Type INetworkReplayStreamer::GetLastError() const
```

[Разбор связанной реализации](symbols-1496.md#sym-1495935)

Комментарий исходника

```
Returns the last error that occurred while streaming replays
```

<a id="sym-1496030"></a>

## INetworkReplayStreamer::HasError

Source/Runtime/NetworkReplayStreaming/NetworkReplayStreaming/Public/NetworkReplayStreaming.h, строка 632 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS bool INetworkReplayStreamer::HasError() const
```

[Разбор связанной реализации](symbols-1496.md#sym-1495938)

<a id="sym-1496031"></a>

## INetworkReplayStreamer::HandleLastError

Source/Runtime/NetworkReplayStreaming/NetworkReplayStreaming/Public/NetworkReplayStreaming.h, строка 634 · prototype

```
UE::Net::EHandleNetResult INetworkReplayStreamer::HandleLastError(UE::Net::FNetResultManager & ResultManager)
```

[Разбор связанной реализации](symbols-1496.md#sym-1495940)

<a id="sym-1496032"></a>

## INetworkReplayStreamer::SetExtendedError

Source/Runtime/NetworkReplayStreaming/NetworkReplayStreaming/Public/NetworkReplayStreaming.h, строка 636 · prototype

```
void INetworkReplayStreamer::SetExtendedError(UE::Net::FNetResult && Result)
```

[Разбор связанной реализации](symbols-1496.md#sym-1495939)

<a id="sym-1496033"></a>

## INetworkReplayStreamer::AddUserToReplay

Source/Runtime/NetworkReplayStreaming/NetworkReplayStreaming/Public/NetworkReplayStreaming.h, строка 643 · prototype

```
void INetworkReplayStreamer::AddUserToReplay(const FString & UserString)
```

Явное объявление · строки 643–643

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1496034"></a>

## INetworkReplayStreamer::SetTimeBufferHintSeconds

Source/Runtime/NetworkReplayStreaming/NetworkReplayStreaming/Public/NetworkReplayStreaming.h, строка 650 · prototype

```
void INetworkReplayStreamer::SetTimeBufferHintSeconds(const float InTimeBufferHintSeconds)
```

Явное объявление · строки 650–650

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1496035"></a>

## INetworkReplayStreamer::GetMaxFriendlyNameSize

Source/Runtime/NetworkReplayStreaming/NetworkReplayStreaming/Public/NetworkReplayStreaming.h, строка 653 · prototype

```
uint32 INetworkReplayStreamer::GetMaxFriendlyNameSize() const
```

Явное объявление · строки 653–653

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1496036"></a>

## INetworkReplayStreamer::SetDemoPath

Source/Runtime/NetworkReplayStreaming/NetworkReplayStreaming/Public/NetworkReplayStreaming.h, строка 661 · prototype

```
EStreamingOperationResult INetworkReplayStreamer::SetDemoPath(const FString & DemoPath)
```

Явное объявление · строки 661–661

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1496037"></a>

## INetworkReplayStreamer::GetDemoPath

Source/Runtime/NetworkReplayStreaming/NetworkReplayStreaming/Public/NetworkReplayStreaming.h, строка 667 · prototype

```
EStreamingOperationResult INetworkReplayStreamer::GetDemoPath(FString & DemoPath) const
```

Явное объявление · строки 667–667

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1496038"></a>

## INetworkReplayStreamer::SetAnalyticsProvider

Source/Runtime/NetworkReplayStreaming/NetworkReplayStreaming/Public/NetworkReplayStreaming.h, строка 669 · function

```
void INetworkReplayStreamer::SetAnalyticsProvider(TSharedPtr<IAnalyticsProvider> & InProvider)
```

AST · строки 669–669

```
669 Пустое тело функции.
```

<a id="sym-1496039"></a>

## INetworkReplayStreamer::AppendCommonReplayAttributes

Source/Runtime/NetworkReplayStreaming/NetworkReplayStreaming/Public/NetworkReplayStreaming.h, строка 671 · prototype

```
TArray<FAnalyticsEventAttribute> INetworkReplayStreamer::AppendCommonReplayAttributes(TArray<FAnalyticsEventAttribute> && Attrs) const
```

[Разбор связанной реализации](symbols-1496.md#sym-1495934)

<a id="sym-1496040"></a>

## INetworkReplayStreamer::Exec

Source/Runtime/NetworkReplayStreaming/NetworkReplayStreaming/Public/NetworkReplayStreaming.h, строка 673 · function

```
void INetworkReplayStreamer::Exec(const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 673–673

```
673 Пустое тело функции.
```

<a id="sym-1496041"></a>

## INetworkReplayStreamingFactory::CreateReplayStreamer

Source/Runtime/NetworkReplayStreaming/NetworkReplayStreaming/Public/NetworkReplayStreaming.h, строка 686 · prototype

```
TSharedPtr<INetworkReplayStreamer> INetworkReplayStreamingFactory::CreateReplayStreamer()
```

Явное объявление · строки 686–686

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1496042"></a>

## INetworkReplayStreamingFactory::Flush

Source/Runtime/NetworkReplayStreaming/NetworkReplayStreaming/Public/NetworkReplayStreaming.h, строка 687 · function

```
void INetworkReplayStreamingFactory::Flush()
```

AST · строки 687–687

```
687 Пустое тело функции.
```

<a id="sym-1496043"></a>

## FNetworkReplayStreaming::FNetworkReplayStreaming

Source/Runtime/NetworkReplayStreaming/NetworkReplayStreaming/Public/NetworkReplayStreaming.h, строка 694 · function

```
FNetworkReplayStreaming::FNetworkReplayStreaming()
```

AST · строки 694–694

```
694 Пустое тело функции.
```

<a id="sym-1496044"></a>

## FNetworkReplayStreaming::~FNetworkReplayStreaming

Source/Runtime/NetworkReplayStreaming/NetworkReplayStreaming/Public/NetworkReplayStreaming.h, строка 695 · prototype

```
FNetworkReplayStreaming::~FNetworkReplayStreaming()
```

Явное объявление · строки 695–695

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1496045"></a>

## FNetworkReplayStreaming::Get

Source/Runtime/NetworkReplayStreaming/NetworkReplayStreaming/Public/NetworkReplayStreaming.h, строка 697 · function

```
FNetworkReplayStreaming & FNetworkReplayStreaming::Get()
```

Границы Ctags · строки 697–700

```
699 Возвращает FModuleManager::LoadModuleChecked<FNetworkReplayStreaming>("NetworkReplayStreaming")
```

<a id="sym-1496046"></a>

## FNetworkReplayStreaming::Flush

Source/Runtime/NetworkReplayStreaming/NetworkReplayStreaming/Public/NetworkReplayStreaming.h, строка 702 · prototype

```
void FNetworkReplayStreaming::Flush()
```

[Разбор связанной реализации](symbols-1496.md#sym-1495931)

<a id="sym-1496047"></a>

## FNetworkReplayStreaming::GetFactory

Source/Runtime/NetworkReplayStreaming/NetworkReplayStreaming/Public/NetworkReplayStreaming.h, строка 704 · prototype

```
INetworkReplayStreamingFactory & FNetworkReplayStreaming::GetFactory(const TCHAR * FactoryNameOverride=nullptr)
```

[Разбор связанной реализации](symbols-1496.md#sym-1495924)

<a id="sym-1496048"></a>

## FNetworkReplayStreaming::GetAutomaticReplayPrefixExtern

Source/Runtime/NetworkReplayStreaming/NetworkReplayStreaming/Public/NetworkReplayStreaming.h, строка 706 · prototype

```
const FString FNetworkReplayStreaming::GetAutomaticReplayPrefixExtern() const
```

[Разбор связанной реализации](symbols-1496.md#sym-1495929)

<a id="sym-1496049"></a>

## FNetworkReplayStreaming::GetMaxNumberOfAutomaticReplaysExtern

Source/Runtime/NetworkReplayStreaming/NetworkReplayStreaming/Public/NetworkReplayStreaming.h, строка 707 · prototype

```
const int32 FNetworkReplayStreaming::GetMaxNumberOfAutomaticReplaysExtern() const
```

[Разбор связанной реализации](symbols-1496.md#sym-1495930)

<a id="sym-1496050"></a>

## FNetworkReplayStreaming::GetMaxNumberOfAutomaticReplays

Source/Runtime/NetworkReplayStreaming/NetworkReplayStreaming/Public/NetworkReplayStreaming.h, строка 711 · prototype

```
int32 FNetworkReplayStreaming::GetMaxNumberOfAutomaticReplays()
```

[Разбор связанной реализации](symbols-1496.md#sym-1495925)

Комментарий исходника

```
Gets the configured max value for the number of automatic replays to support.
0 indicates no limit.
```

<a id="sym-1496051"></a>

## FNetworkReplayStreaming::GetAutomaticReplayPrefix

Source/Runtime/NetworkReplayStreaming/NetworkReplayStreaming/Public/NetworkReplayStreaming.h, строка 716 · prototype

```
FString FNetworkReplayStreaming::GetAutomaticReplayPrefix()
```

[Разбор связанной реализации](symbols-1496.md#sym-1495926)

Комментарий исходника

```
Gets the configured automatic replay name prefix.
The prefix should always be a non-empty string.
If using streamers that store replays on disk, this must also be comprised of only valid file name characters.
```

<a id="sym-1496052"></a>

## FNetworkReplayStreaming::UseDateTimeAsAutomaticReplayPostfix

Source/Runtime/NetworkReplayStreaming/NetworkReplayStreaming/Public/NetworkReplayStreaming.h, строка 720 · prototype

```
bool FNetworkReplayStreaming::UseDateTimeAsAutomaticReplayPostfix()
```

[Разбор связанной реализации](symbols-1496.md#sym-1495928)

Комментарий исходника

```
Gets the configured value for whether or not we should use FDateTime::Now as the automatic replay postfix.
If false, it's up to the streamer to determine a proper postfix.
```

<a id="sym-1496053"></a>

## FNetworkReplayStreaming::GetReplayFileExtension

Source/Runtime/NetworkReplayStreaming/NetworkReplayStreaming/Public/NetworkReplayStreaming.h, строка 724 · prototype

```
FString FNetworkReplayStreaming::GetReplayFileExtension()
```

[Разбор связанной реализации](symbols-1496.md#sym-1495927)

Комментарий исходника

```
Gets the file extension for replay streamers to use when recording replay files to the local file system.
Includes the "." prefix
```

<a id="sym-1496054"></a>

## FNetworkReplayStreaming::Exec

Source/Runtime/NetworkReplayStreaming/NetworkReplayStreaming/Public/NetworkReplayStreaming.h, строка 728 · prototype

```
bool FNetworkReplayStreaming::Exec(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1496.md#sym-1495932)

<a id="sym-1496055"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/NetworkReplayStreaming/NullNetworkReplayStreaming/Private/NullNetworkReplayStreaming.cpp, строка 11 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogNullReplay,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1496056"></a>

## FNullCheckpointListItem::FNullCheckpointListItem

Source/Runtime/NetworkReplayStreaming/NullNetworkReplayStreaming/Private/NullNetworkReplayStreaming.cpp, строка 17 · function

```
FNullCheckpointListItem::FNullCheckpointListItem()
```

AST · строки 17–17

```
17 Инициализирует — : Time1(0), Time2(0)
17 Пустое тело функции.
```

<a id="sym-1496057"></a>

## GetStreamBaseFilename

Source/Runtime/NetworkReplayStreaming/NullNetworkReplayStreaming/Private/NullNetworkReplayStreaming.cpp, строка 40 · function

```
FString GetStreamBaseFilename(const FString & StreamName)
```

AST · строки 40–60

```
42 Объявляет — int32 Year, Month, DayOfWeek, Day, Hour, Min, Sec, MSec;
43 Вызывает FPlatformTime::SystemTime( Year, Month, DayOfWeek, Day, Hour, Min, Sec, MSec )
45 Объявляет — FString DemoName = StreamName;
47 Вызывает DemoName.ReplaceInline( TEXT( "%td" ), *FDateTime::Now().ToString() )
48 Вызывает DemoName.ReplaceInline( TEXT( "%d" ), *FString::Printf( TEXT( "%i-%i-%i" ), Month, Day, Year ) )
49 Вызывает DemoName.ReplaceInline( TEXT( "%t" ), *FString::Printf( TEXT( "%i" ), ( ( Hour * 3600 ) + ( Min * 60 ) + Sec ) * 1000 + MSec ) )
50 Вызывает DemoName.ReplaceInline( TEXT( "%v" ), *FString::Printf( TEXT( "%i" ), FEngineVersion::Current().GetChangelist() ) )
53 Вызывает DemoName.ReplaceInline( TEXT( "\\" ), TEXT( "_" ) )
54 Вызывает DemoName.ReplaceInline( TEXT( "/" ), TEXT( "_" ) )
55 Вызывает DemoName.ReplaceInline( TEXT( "." ), TEXT( "_" ) )
56 Вызывает DemoName.ReplaceInline( TEXT( " " ), TEXT( "_" ) )
57 Вызывает DemoName.ReplaceInline( TEXT( "%" ), TEXT( "_" ) )
59 Возвращает DemoName
```

<a id="sym-1496058"></a>

## GetDemoPath

Source/Runtime/NetworkReplayStreaming/NullNetworkReplayStreaming/Private/NullNetworkReplayStreaming.cpp, строка 62 · function

```
FString GetDemoPath()
```

AST · строки 62–65

```
64 Возвращает FPaths::Combine(*FPaths::ProjectSavedDir(), TEXT( "Demos/" ))
```

<a id="sym-1496059"></a>

## GetStreamDirectory

Source/Runtime/NetworkReplayStreaming/NullNetworkReplayStreaming/Private/NullNetworkReplayStreaming.cpp, строка 67 · function

```
FString GetStreamDirectory(const FString & StreamName)
```

AST · строки 67–75

```
69 Объявляет — const FString DemoName = GetStreamBaseFilename(StreamName);
72 Объявляет — const FString DemoDir = FPaths::Combine(*GetDemoPath(), *DemoName);
74 Возвращает DemoDir
```

<a id="sym-1496060"></a>

## GetStreamFullBaseFilename

Source/Runtime/NetworkReplayStreaming/NullNetworkReplayStreaming/Private/NullNetworkReplayStreaming.cpp, строка 77 · function

```
FString GetStreamFullBaseFilename(const FString & StreamName)
```

AST · строки 77–80

```
79 Возвращает FPaths::Combine(*GetStreamDirectory(StreamName), *GetStreamBaseFilename(StreamName))
```

<a id="sym-1496061"></a>

## GetHeaderFilename

Source/Runtime/NetworkReplayStreaming/NullNetworkReplayStreaming/Private/NullNetworkReplayStreaming.cpp, строка 82 · function

```
FString GetHeaderFilename(const FString & StreamName)
```

AST · строки 82–85

```
84 Возвращает GetStreamFullBaseFilename(StreamName) + TEXT(".header")
```

<a id="sym-1496062"></a>

## GetDemoFilename

Source/Runtime/NetworkReplayStreaming/NullNetworkReplayStreaming/Private/NullNetworkReplayStreaming.cpp, строка 87 · function

```
FString GetDemoFilename(const FString & StreamName)
```

AST · строки 87–90

```
89 Возвращает GetStreamFullBaseFilename(StreamName) + TEXT(".demo")
```

<a id="sym-1496063"></a>

## GetFinalFilename

Source/Runtime/NetworkReplayStreaming/NullNetworkReplayStreaming/Private/NullNetworkReplayStreaming.cpp, строка 92 · function

```
FString GetFinalFilename(const FString & StreamName)
```

AST · строки 92–95

```
94 Возвращает GetStreamFullBaseFilename(StreamName) + TEXT(".final")
```

<a id="sym-1496064"></a>

## GetCheckpointFilename

Source/Runtime/NetworkReplayStreaming/NullNetworkReplayStreaming/Private/NullNetworkReplayStreaming.cpp, строка 97 · function

```
FString GetCheckpointFilename(const FString & StreamName,int32 Index)
```

AST · строки 97–100

```
99 Возвращает FPaths::Combine(*GetStreamDirectory(StreamName), TEXT("checkpoints"), *FString::Printf( TEXT("checkpoint%d"), Index ) )
```

<a id="sym-1496065"></a>

## GetEventFilename

Source/Runtime/NetworkReplayStreaming/NullNetworkReplayStreaming/Private/NullNetworkReplayStreaming.cpp, строка 102 · function

```
FString GetEventFilename(const FString & StreamName,int32 Index)
```

AST · строки 102–105

```
104 Возвращает FPaths::Combine(*GetStreamDirectory(StreamName), TEXT("events"), *FString::Printf( TEXT("event%d"), Index ) )
```

<a id="sym-1496066"></a>

## GetInfoFilename

Source/Runtime/NetworkReplayStreaming/NullNetworkReplayStreaming/Private/NullNetworkReplayStreaming.cpp, строка 107 · function

```
FString GetInfoFilename(const FString & StreamName)
```

AST · строки 107–110

```
109 Возвращает GetStreamFullBaseFilename(StreamName) + TEXT(".replayinfo")
```

<a id="sym-1496067"></a>

## ReadReplayInfo

Source/Runtime/NetworkReplayStreaming/NullNetworkReplayStreaming/Private/NullNetworkReplayStreaming.cpp, строка 112 · function

```
FNullReplayInfo ReadReplayInfo(const FString & StreamName)
```

AST · строки 112–129

```
114 Объявляет — FNullReplayInfo Info;
116 Объявляет — const FString InfoFilename = GetInfoFilename(StreamName);
117 Объявляет — TUniquePtr<FArchive> InfoFileArchive( IFileManager::Get().CreateFileReader( *InfoFilename ) );
119 Если ( InfoFileArchive.IsValid() && InfoFileArchive->TotalSize() != 0)
121   Объявляет — FString JsonString;
122   Операция — *InfoFileArchive << JsonString
124   Вызывает Info.FromJson(JsonString)
125   Записывает в Info.bIsValid значение true
128 Возвращает Info
```

<a id="sym-1496068"></a>

## WriteReplayInfo

Source/Runtime/NetworkReplayStreaming/NullNetworkReplayStreaming/Private/NullNetworkReplayStreaming.cpp, строка 131 · function

```
void WriteReplayInfo(const FString & StreamName,const FNullReplayInfo & ReplayInfo)
```

AST · строки 131–141

```
134 Объявляет — TUniquePtr<FArchive> ReplayInfoFileAr(IFileManager::Get().CreateFileWriter(*GetInfoFilename(StreamName)));
136 Если (ReplayInfoFileAr.IsValid())
138   Объявляет — FString JsonString = ReplayInfo.ToJson();
139   Операция — *ReplayInfoFileAr << JsonString
```

<a id="sym-1496069"></a>

## GetAutomaticDemoName

Source/Runtime/NetworkReplayStreaming/NullNetworkReplayStreaming/Private/NullNetworkReplayStreaming.cpp, строка 146 · function

```
FString GetAutomaticDemoName()
```

AST · строки 146–179

```
148 Объявляет — const int MaxDemos = FNetworkReplayStreaming::GetMaxNumberOfAutomaticReplays();
149 Объявляет — const bool bUnlimitedDemos = MaxDemos == 0;
151 Объявляет — FString FinalDemoName;
152 Объявляет — FDateTime BestDateTime = FDateTime::MaxValue();
154 Объявляет — int32 i = 1;
155 Цикл с условием — while(bUnlimitedDemos || i <= MaxDemos)
157   Объявляет — const FString DemoName = FString::Printf(TEXT("demo%i"), i);
158   Объявляет — const FString FullDemoName = GetDemoFilename(DemoName);
160   Объявляет — FDateTime DateTime = IFileManager::Get().GetTimeStamp(*FullDemoName);
162   Если (DateTime == FDateTime::MinValue())
165     Записывает в FinalDemoName значение DemoName
166     Выходит из ближайшего цикла или switch — break;
168   Иначе
168     Если (!bUnlimitedDemos && DateTime < BestDateTime)
171       Записывает в FinalDemoName значение DemoName
172       Записывает в BestDateTime значение DateTime
175   Операция — ++i
178 Возвращает FinalDemoName
```

<a id="sym-1496070"></a>

## FNullNetworkReplayStreamer::StartStreaming

Source/Runtime/NetworkReplayStreaming/NullNetworkReplayStreaming/Private/NullNetworkReplayStreaming.cpp, строка 181 · function

```
void FNullNetworkReplayStreamer::StartStreaming(const FStartStreamingParameters & Params,const FStartStreamingCallback & Delegate)
```

AST · строки 181–250

```
183 Объявляет — FString FinalDemoName = Params.CustomName;
185 Объявляет — FStartStreamingResult Result;
186 Записывает в Result.bRecording значение Params.bRecord
188 Если ( Params.CustomName.IsEmpty() )
190   Если ( Params.bRecord )
193     Записывает в FinalDemoName значение GetAutomaticDemoName()
195   Иначе
198     Записывает в Result.Result значение EStreamingOperationResult::ReplayNotFound
199     Вызывает Delegate.ExecuteIfBound( Result )
200     Завершает вызов без значения
204 Объявляет — const FString DemoDir = GetStreamDirectory(FinalDemoName);
206 Объявляет — const FString FullHeaderFilename = GetHeaderFilename(FinalDemoName);
207 Объявляет — const FString FullDemoFilename = GetDemoFilename(FinalDemoName);
209 Записывает в CurrentStreamName значение FinalDemoName
211 Если ( !Params.bRecord )
214   Записывает в ReplayInfo значение ReadReplayInfo( CurrentStreamName )
217   Вызывает ReopenStreamFileForReading()
218   Вызывает HeaderAr.Reset( IFileManager::Get().CreateFileReader( *FullHeaderFilename, FILEREAD_AllowWrite ) )
219   Записывает в StreamerState значение EReplayStreamerState::Playback
221 Иначе
224   Вызывает IFileManager::Get().DeleteDirectory( *DemoDir, false, true )
227   Вызывает IFileManager::Get().MakeDirectory( *DemoDir, true )
230   Вызывает FileAr.Reset( IFileManager::Get().CreateFileWriter( *FullDemoFilename, FILEWRITE_AllowRead ) )
231   Вызывает HeaderAr.Reset( IFileManager::Get().CreateFileWriter( *FullHeaderFilename, FILEWRITE_AllowRead ) )
232   Записывает в StreamerState значение EReplayStreamerState::Recording
234   Записывает в CurrentCheckpointIndex значение 0
237   Записывает в ReplayInfo.NetworkVersion значение Params.ReplayVersion.NetworkVersion
238   Записывает в ReplayInfo.Changelist значение Params.ReplayVersion.Changelist
239   Записывает в ReplayInfo.FriendlyName значение Params.FriendlyName
241   Вызывает WriteReplayInfo(CurrentStreamName, ReplayInfo)
245 Если (FileAr.Get() != nullptr && HeaderAr.Get() != nullptr)
247   Записывает в Result.Result значение EStreamingOperationResult::Success
249 Вызывает Delegate.ExecuteIfBound(Result)
```

<a id="sym-1496071"></a>

## FNullNetworkReplayStreamer::StopStreaming

Source/Runtime/NetworkReplayStreaming/NullNetworkReplayStreaming/Private/NullNetworkReplayStreaming.cpp, строка 252 · function

```
void FNullNetworkReplayStreamer::StopStreaming()
```

AST · строки 252–266

```
254 Если (StreamerState == EReplayStreamerState::Recording)
256   Вызывает WriteReplayInfo(CurrentStreamName, ReplayInfo)
259 Объявляет — TUniquePtr<FArchive> FinalFile( IFileManager::Get().CreateFileWriter( *GetFinalFilename( CurrentStreamName ) ) );
261 Вызывает HeaderAr.Reset()
262 Вызывает FileAr.Reset()
264 Вызывает CurrentStreamName.Empty()
265 Записывает в StreamerState значение EReplayStreamerState::Idle
```

<a id="sym-1496072"></a>

## FNullNetworkReplayStreamer::GetHeaderArchive

Source/Runtime/NetworkReplayStreaming/NullNetworkReplayStreaming/Private/NullNetworkReplayStreaming.cpp, строка 268 · function

```
FArchive * FNullNetworkReplayStreamer::GetHeaderArchive()
```

Возвращает результат HeaderAr.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 268–271

```
270 Возвращает HeaderAr.Get()
```

<a id="sym-1496073"></a>

## FNullNetworkReplayStreamer::GetStreamingArchive

Source/Runtime/NetworkReplayStreaming/NullNetworkReplayStreaming/Private/NullNetworkReplayStreaming.cpp, строка 273 · function

```
FArchive * FNullNetworkReplayStreamer::GetStreamingArchive()
```

Возвращает результат FileAr.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 273–276

```
275 Возвращает FileAr.Get()
```

<a id="sym-1496074"></a>

## FNullNetworkReplayStreamer::UpdateTotalDemoTime

Source/Runtime/NetworkReplayStreaming/NullNetworkReplayStreaming/Private/NullNetworkReplayStreaming.cpp, строка 278 · function

```
void FNullNetworkReplayStreamer::UpdateTotalDemoTime(uint32 TimeInMS)
```

AST · строки 278–283

```
280 Вызывает check(StreamerState == EReplayStreamerState::Recording)
282 Записывает в ReplayInfo.LengthInMS значение TimeInMS
```

<a id="sym-1496075"></a>

## FNullNetworkReplayStreamer::IsDataAvailable

Source/Runtime/NetworkReplayStreaming/NullNetworkReplayStreaming/Private/NullNetworkReplayStreaming.cpp, строка 285 · function

```
bool FNullNetworkReplayStreamer::IsDataAvailable() const
```

AST · строки 285–290

```
287 Вызывает check(StreamerState == EReplayStreamerState::Playback)
289 Возвращает FileAr.IsValid() && FileAr->Tell() < ReplayInfo.DemoFileLastOffset
```

<a id="sym-1496076"></a>

## FNullNetworkReplayStreamer::IsLive

Source/Runtime/NetworkReplayStreaming/NullNetworkReplayStreaming/Private/NullNetworkReplayStreaming.cpp, строка 292 · function

```
bool FNullNetworkReplayStreamer::IsLive() const
```

Возвращает результат IsNamedStreamLive с аргументами CurrentStreamName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 292–295

```
294 Возвращает IsNamedStreamLive(CurrentStreamName)
```

<a id="sym-1496077"></a>

## FNullNetworkReplayStreamer::IsNamedStreamLive

Source/Runtime/NetworkReplayStreaming/NullNetworkReplayStreaming/Private/NullNetworkReplayStreaming.cpp, строка 297 · function

```
bool FNullNetworkReplayStreamer::IsNamedStreamLive(const FString & StreamName) const
```

AST · строки 297–301

```
300 Возвращает !IFileManager::Get().FileExists(*GetFinalFilename(StreamName))
```

<a id="sym-1496078"></a>

## FNullNetworkReplayStreamer::DeleteFinishedStream

Source/Runtime/NetworkReplayStreaming/NullNetworkReplayStreaming/Private/NullNetworkReplayStreaming.cpp, строка 303 · function

```
void FNullNetworkReplayStreamer::DeleteFinishedStream(const FString & StreamName,const int32 UserIndex,const FDeleteFinishedStreamCallback & Delegate)
```

Передаёт управление DeleteFinishedStream с аргументами StreamName, Delegate. Сам вызов записан как отдельная инструкция.

AST · строки 303–306

```
305 Вызывает DeleteFinishedStream(StreamName, Delegate)
```

<a id="sym-1496079"></a>

## FNullNetworkReplayStreamer::DeleteFinishedStream

Source/Runtime/NetworkReplayStreaming/NullNetworkReplayStreaming/Private/NullNetworkReplayStreaming.cpp, строка 308 · function

```
void FNullNetworkReplayStreamer::DeleteFinishedStream(const FString & StreamName,const FDeleteFinishedStreamCallback & Delegate)
```

AST · строки 308–332

```
310 Объявляет — FDeleteFinishedStreamResult Result;
313 Если (IsNamedStreamLive(StreamName))
315   Вызывает UE_LOGF(LogNullReplay, Log, "Can't delete network replay stream %ls because it is live!", *StreamName)
317 Иначе
320   Объявляет — const FString DemoName = GetStreamDirectory(StreamName);
321   Если (!FPaths::DirectoryExists(DemoName))
323     Записывает в Result.Result значение EStreamingOperationResult::ReplayNotFound
325   Иначе
325     Если (IFileManager::Get().DeleteDirectory(*DemoName, false, true))
327       Записывает в Result.Result значение EStreamingOperationResult::Success
331 Вызывает Delegate.ExecuteIfBound(Result)
```

<a id="sym-1496080"></a>

## FNullNetworkReplayStreamer::EnumerateStreams

Source/Runtime/NetworkReplayStreaming/NullNetworkReplayStreaming/Private/NullNetworkReplayStreaming.cpp, строка 334 · function

```
void FNullNetworkReplayStreamer::EnumerateStreams(const FNetworkReplayVersion & ReplayVersion,const int32 UserIndex,const FString & MetaString,const TArray<FString> & ExtraParms,const FEnumerateStreamsCallback & Delegate)
```

AST · строки 334–382

```
337 Объявляет — const FString WildCardPath = ::GetDemoPath() + TEXT( "*" );
339 Объявляет — TArray<FString> DirectoryNames;
340 Вызывает IFileManager::Get().FindFiles( DirectoryNames, *WildCardPath, false, true )
342 Объявляет — FEnumerateStreamsResult Result;
344 Перебор — for ( const FString& Directory : DirectoryNames )
347   Объявляет — const FString FullDemoFilePath = GetDemoFilename( Directory );
349   Объявляет — FNetworkReplayStreamInfo Info;
350   Записывает в Info.SizeInBytes значение IFileManager::Get().FileSize( *FullDemoFilePath )
353   Объявляет — FNullReplayInfo StoredReplayInfo = ReadReplayInfo( Directory );
355   Если ( !StoredReplayInfo.bIsValid )
357     Переходит к следующей итерации — continue;
361   Объявляет — const bool NetworkVersionMatches = ReplayVersion.NetworkVersion == StoredReplayInfo.NetworkVersion;
362   Объявляет — const bool ChangelistMatches = ReplayVersion.Changelist == StoredReplayInfo.Changelist;
364   Объявляет — const bool NetworkVersionPasses = ReplayVersion.NetworkVersion == 0 || NetworkVersionMatches;
365   Объявляет — const bool ChangelistPasses = ReplayVersion.Changelist == 0 || ChangelistMatches;
367   Если ( NetworkVersionPasses && ChangelistPasses )
369     Записывает в Info.Name значение Directory
370     Записывает в Info.Timestamp значение IFileManager::Get().GetTimeStamp( *FullDemoFilePath )
371     Записывает в Info.bIsLive значение IsNamedStreamLive( Directory )
372     Записывает в Info.Changelist значение StoredReplayInfo.Changelist
373     Записывает в Info.LengthInMS значение StoredReplayInfo.LengthInMS
374     Записывает в Info.FriendlyName значение StoredReplayInfo.FriendlyName
376     Вызывает Result.FoundStreams.Add( Info )
380 Записывает в Result.Result значение EStreamingOperationResult::Success
381 Вызывает Delegate.ExecuteIfBound( Result )
```

<a id="sym-1496081"></a>

## FNullNetworkReplayStreamer::AddUserToReplay

Source/Runtime/NetworkReplayStreaming/NullNetworkReplayStreaming/Private/NullNetworkReplayStreaming.cpp, строка 384 · function

```
void FNullNetworkReplayStreamer::AddUserToReplay(const FString & UserString)
```

Передаёт управление UE_LOGF с аргументами LogNullReplay, Log, "FNullNetworkReplayStreamer::AddUserToReplay is currently unsupported.". Сам вызов записан как отдельная инструкция.

AST · строки 384–387

```
386 Вызывает UE_LOGF(LogNullReplay, Log, "FNullNetworkReplayStreamer::AddUserToReplay is currently unsupported.")
```

<a id="sym-1496082"></a>

## FNullNetworkReplayStreamer::AddEvent

Source/Runtime/NetworkReplayStreaming/NullNetworkReplayStreaming/Private/NullNetworkReplayStreaming.cpp, строка 389 · function

```
void FNullNetworkReplayStreamer::AddEvent(const uint32 TimeInMS,const FString & Group,const FString & Meta,const TArray<uint8> & Data)
```

Передаёт управление UE_LOGF с аргументами LogNullReplay, Log, "FNullNetworkReplayStreamer::AddEvent is currently unsupported.". Сам вызов записан как отдельная инструкция.

AST · строки 389–392

```
391 Вызывает UE_LOGF(LogNullReplay, Log, "FNullNetworkReplayStreamer::AddEvent is currently unsupported.")
```

<a id="sym-1496083"></a>

## FNullNetworkReplayStreamer::EnumerateEvents

Source/Runtime/NetworkReplayStreaming/NullNetworkReplayStreaming/Private/NullNetworkReplayStreaming.cpp, строка 394 · function

```
void FNullNetworkReplayStreamer::EnumerateEvents(const FString & ReplayName,const FString & Group,const int32 UserIndex,const FEnumerateEventsCallback & Delegate)
```

Передаёт управление EnumerateEvents с аргументами Group, Delegate. Сам вызов записан как отдельная инструкция.

AST · строки 394–397

```
396 Вызывает EnumerateEvents(Group, Delegate)
```

<a id="sym-1496084"></a>

## FNullNetworkReplayStreamer::EnumerateEvents

Source/Runtime/NetworkReplayStreaming/NullNetworkReplayStreaming/Private/NullNetworkReplayStreaming.cpp, строка 399 · function

```
void FNullNetworkReplayStreamer::EnumerateEvents(const FString & ReplayName,const FString & Group,const FEnumerateEventsCallback & Delegate)
```

Передаёт управление EnumerateEvents с аргументами Group, Delegate. Сам вызов записан как отдельная инструкция.

AST · строки 399–402

```
401 Вызывает EnumerateEvents(Group, Delegate)
```

<a id="sym-1496085"></a>

## FNullNetworkReplayStreamer::EnumerateEvents

Source/Runtime/NetworkReplayStreaming/NullNetworkReplayStreaming/Private/NullNetworkReplayStreaming.cpp, строка 404 · function

```
void FNullNetworkReplayStreamer::EnumerateEvents(const FString & Group,const FEnumerateEventsCallback & Delegate)
```

AST · строки 404–410

```
406 Вызывает UE_LOGF(LogNullReplay, Log, "FNullNetworkReplayStreamer::EnumerateEvents is currently unsupported.")
407 Объявляет — FEnumerateEventsResult Result;
408 Записывает в Result.Result значение EStreamingOperationResult::Unsupported
409 Вызывает Delegate.Execute(Result)
```

<a id="sym-1496086"></a>

## FNullNetworkReplayStreamer::RequestEventData

Source/Runtime/NetworkReplayStreaming/NullNetworkReplayStreaming/Private/NullNetworkReplayStreaming.cpp, строка 412 · function

```
void FNullNetworkReplayStreamer::RequestEventData(const FString & ReplayName,const FString & EventID,const int32 UserIndex,const FRequestEventDataCallback & Delegate)
```

Передаёт управление RequestEventData с аргументами EventID, Delegate. Сам вызов записан как отдельная инструкция.

AST · строки 412–415

```
414 Вызывает RequestEventData(EventID, Delegate)
```

<a id="sym-1496087"></a>

## FNullNetworkReplayStreamer::RequestEventData

Source/Runtime/NetworkReplayStreaming/NullNetworkReplayStreaming/Private/NullNetworkReplayStreaming.cpp, строка 417 · function

```
void FNullNetworkReplayStreamer::RequestEventData(const FString & ReplayName,const FString & EventID,const FRequestEventDataCallback & Delegate)
```

Передаёт управление RequestEventData с аргументами EventID, Delegate. Сам вызов записан как отдельная инструкция.

AST · строки 417–420

```
419 Вызывает RequestEventData(EventID, Delegate)
```

<a id="sym-1496088"></a>

## FNullNetworkReplayStreamer::RequestEventData

Source/Runtime/NetworkReplayStreaming/NullNetworkReplayStreaming/Private/NullNetworkReplayStreaming.cpp, строка 422 · function

```
void FNullNetworkReplayStreamer::RequestEventData(const FString & EventID,const FRequestEventDataCallback & Delegate)
```

AST · строки 422–428

```
424 Вызывает UE_LOGF(LogNullReplay, Log, "FNullNetworkReplayStreamer::RequestEventData is currently unsupported.")
425 Объявляет — FRequestEventDataResult Result;
426 Записывает в Result.Result значение EStreamingOperationResult::Unsupported
427 Вызывает Delegate.Execute(Result)
```

<a id="sym-1496089"></a>

## FNullNetworkReplayStreamer::RequestEventGroupData

Source/Runtime/NetworkReplayStreaming/NullNetworkReplayStreaming/Private/NullNetworkReplayStreaming.cpp, строка 430 · function

```
void FNullNetworkReplayStreamer::RequestEventGroupData(const FString & Group,const FRequestEventGroupDataCallback & Delegate)
```

AST · строки 430–436

```
432 Вызывает UE_LOGF(LogNullReplay, Log, "FNullNetworkReplayStreamer::RequestEventGroupData is currently unsupported.")
433 Объявляет — FRequestEventGroupDataResult Result;
434 Записывает в Result.Result значение EStreamingOperationResult::Unsupported
435 Вызывает Delegate.Execute(Result)
```

<a id="sym-1496090"></a>

## FNullNetworkReplayStreamer::RequestEventGroupData

Source/Runtime/NetworkReplayStreaming/NullNetworkReplayStreaming/Private/NullNetworkReplayStreaming.cpp, строка 438 · function

```
void FNullNetworkReplayStreamer::RequestEventGroupData(const FString & ReplayName,const FString & Group,const FRequestEventGroupDataCallback & Delegate)
```

Передаёт управление RequestEventGroupData с аргументами Group, Delegate. Сам вызов записан как отдельная инструкция.

AST · строки 438–441

```
440 Вызывает RequestEventGroupData(Group, Delegate)
```

<a id="sym-1496091"></a>

## FNullNetworkReplayStreamer::RequestEventGroupData

Source/Runtime/NetworkReplayStreaming/NullNetworkReplayStreaming/Private/NullNetworkReplayStreaming.cpp, строка 443 · function

```
void FNullNetworkReplayStreamer::RequestEventGroupData(const FString & ReplayName,const FString & Group,const int32 UserIndex,const FRequestEventGroupDataCallback & Delegate)
```

Передаёт управление RequestEventGroupData с аргументами Group, Delegate. Сам вызов записан как отдельная инструкция.

AST · строки 443–446

```
445 Вызывает RequestEventGroupData(Group, Delegate)
```

<a id="sym-1496092"></a>

## FNullNetworkReplayStreamer::SearchEvents

Source/Runtime/NetworkReplayStreaming/NullNetworkReplayStreaming/Private/NullNetworkReplayStreaming.cpp, строка 448 · function

```
void FNullNetworkReplayStreamer::SearchEvents(const FString & EventGroup,const FSearchEventsCallback & Delegate)
```

AST · строки 448–454

```
450 Вызывает UE_LOGF(LogNullReplay, Log, "FNullNetworkReplayStreamer::SearchEvents is currently unsupported.")
451 Объявляет — FSearchEventsResult Result;
452 Записывает в Result.Result значение EStreamingOperationResult::Unsupported
453 Вызывает Delegate.Execute(Result)
```

<a id="sym-1496093"></a>

## FNullNetworkReplayStreamer::KeepReplay

Source/Runtime/NetworkReplayStreaming/NullNetworkReplayStreaming/Private/NullNetworkReplayStreaming.cpp, строка 456 · function

```
void FNullNetworkReplayStreamer::KeepReplay(const FString & ReplayName,const bool bKeep,const int32 UserIndex,const FKeepReplayCallback & Delegate)
```

Передаёт управление KeepReplay с аргументами ReplayName, bKeep, Delegate. Сам вызов записан как отдельная инструкция.

AST · строки 456–459

```
458 Вызывает KeepReplay(ReplayName, bKeep, Delegate)
```

<a id="sym-1496094"></a>

## FNullNetworkReplayStreamer::KeepReplay

Source/Runtime/NetworkReplayStreaming/NullNetworkReplayStreaming/Private/NullNetworkReplayStreaming.cpp, строка 461 · function

```
void FNullNetworkReplayStreamer::KeepReplay(const FString & ReplayName,const bool bKeep,const FKeepReplayCallback & Delegate)
```

AST · строки 461–477

```
465 Объявляет — FKeepReplayResult Result;
466 Если (!FPaths::DirectoryExists(GetStreamDirectory(ReplayName)))
468   Записывает в Result.Result значение EStreamingOperationResult::ReplayNotFound
470 Иначе
472   Записывает в Result.Result значение EStreamingOperationResult::Success
473   Записывает в Result.NewReplayName значение ReplayName
476 Вызывает Delegate.Execute(Result)
```

<a id="sym-1496095"></a>

## FNullNetworkReplayStreamer::RenameReplayFriendlyName

Source/Runtime/NetworkReplayStreaming/NullNetworkReplayStreaming/Private/NullNetworkReplayStreaming.cpp, строка 479 · function

```
void FNullNetworkReplayStreamer::RenameReplayFriendlyName(const FString & ReplayName,const FString & NewFriendlyName,const int32 UserIndex,const FRenameReplayCallback & Delegate)
```

Передаёт управление RenameReplayFriendlyName с аргументами ReplayName, NewFriendlyName, Delegate. Сам вызов записан как отдельная инструкция.

AST · строки 479–482

```
481 Вызывает RenameReplayFriendlyName(ReplayName, NewFriendlyName, Delegate)
```

<a id="sym-1496096"></a>

## FNullNetworkReplayStreamer::RenameReplayFriendlyName

Source/Runtime/NetworkReplayStreaming/NullNetworkReplayStreaming/Private/NullNetworkReplayStreaming.cpp, строка 484 · function

```
void FNullNetworkReplayStreamer::RenameReplayFriendlyName(const FString & ReplayName,const FString & NewFriendlyName,const FRenameReplayCallback & Delegate)
```

AST · строки 484–490

```
486 Вызывает UE_LOGF(LogNullReplay, Log, "FNullNetworkReplayStreamer::RenameReplayFriendlyName is currently unsupported.")
487 Объявляет — FRenameReplayResult Result;
488 Записывает в Result.Result значение EStreamingOperationResult::Unsupported
489 Вызывает Delegate.Execute(Result)
```

<a id="sym-1496097"></a>

## FNullNetworkReplayStreamer::RenameReplay

Source/Runtime/NetworkReplayStreaming/NullNetworkReplayStreaming/Private/NullNetworkReplayStreaming.cpp, строка 492 · function

```
void FNullNetworkReplayStreamer::RenameReplay(const FString & ReplayName,const FString & NewName,const int32 UserIndex,const FRenameReplayCallback & Delegate)
```

Передаёт управление RenameReplay с аргументами ReplayName, NewName, Delegate. Сам вызов записан как отдельная инструкция.

AST · строки 492–495

```
494 Вызывает RenameReplay(ReplayName, NewName, Delegate)
```

<a id="sym-1496098"></a>

## FNullNetworkReplayStreamer::RenameReplay

Source/Runtime/NetworkReplayStreaming/NullNetworkReplayStreaming/Private/NullNetworkReplayStreaming.cpp, строка 497 · function

```
void FNullNetworkReplayStreamer::RenameReplay(const FString & ReplayName,const FString & NewName,const FRenameReplayCallback & Delegate)
```

AST · строки 497–503

```
499 Вызывает UE_LOGF(LogNullReplay, Log, "FNullNetworkReplayStreamer::RenameReplay is currently unsupported.")
500 Объявляет — FRenameReplayResult Result;
501 Записывает в Result.Result значение EStreamingOperationResult::Unsupported
502 Вызывает Delegate.Execute(Result)
```

<a id="sym-1496099"></a>

## FNullNetworkReplayStreamer::EnumerateRecentStreams

Source/Runtime/NetworkReplayStreaming/NullNetworkReplayStreaming/Private/NullNetworkReplayStreaming.cpp, строка 505 · function

```
void FNullNetworkReplayStreamer::EnumerateRecentStreams(const FNetworkReplayVersion & ReplayVersion,const int32 UserIndex,const FEnumerateStreamsCallback & Delegate)
```

AST · строки 505–512

```
507 Вызывает UE_LOGF(LogNullReplay, Log, "FNullNetworkReplayStreamer::EnumerateRecentStreams is currently unsupported.")
509 Объявляет — FEnumerateStreamsResult Result;
510 Записывает в Result.Result значение EStreamingOperationResult::Unsupported
511 Вызывает Delegate.Execute(Result)
```

<a id="sym-1496100"></a>

## FNullNetworkReplayStreamer::GetCheckpointArchive

Source/Runtime/NetworkReplayStreaming/NullNetworkReplayStreaming/Private/NullNetworkReplayStreaming.cpp, строка 514 · function

```
FArchive * FNullNetworkReplayStreamer::GetCheckpointArchive()
```

AST · строки 514–530

```
517 Если ( CheckpointAr.Get() == nullptr )
520   Вызывает check(StreamerState != EReplayStreamerState::Playback)
522   Объявляет — FString NextCheckpointFileName = FString::Printf( TEXT( "checkpoint%d" ), CurrentCheckpointIndex );
524   Вызывает UE_LOGF(LogNullReplay, Log, "FNullNetworkReplayStreamer::GetCheckpointArchive. Creating new checkpoint file.")
526   Вызывает CheckpointAr.Reset( IFileManager::Get().CreateFileWriter( *GetCheckpointFilename(CurrentStreamName, CurrentCheckpointIndex) ) )
529 Возвращает CheckpointAr.Get()
```

<a id="sym-1496101"></a>

## FNullNetworkReplayStreamer::FlushCheckpoint

Source/Runtime/NetworkReplayStreaming/NullNetworkReplayStreaming/Private/NullNetworkReplayStreaming.cpp, строка 532 · function

```
void FNullNetworkReplayStreamer::FlushCheckpoint(const uint32 TimeInMS)
```

AST с фрагментами · строки 532–559

```
534 Вызывает UE_LOGF(LogNullReplay, Log, "FNullNetworkReplayStreamer::FlushCheckpoint. TimeInMS: %u", TimeInMS)
536 Вызывает check(FileAr.Get() != nullptr)
540 Вызывает CheckpointAr.Reset()
543 Объявляет — TUniquePtr<FArchive> EventFileAr(IFileManager::Get().CreateFileWriter(*GetEventFilename(CurrentStreamName, CurrentCheckpointIndex)));
546 Если (EventFileAr.Get() != nullptr)
548   Объявляет — FNullCheckpointListItem CheckpointEvent;
549   Записывает в CheckpointEvent.Group значение TEXT("checkpoint")
550   Записывает в CheckpointEvent.Metadata значение FString::Printf( TEXT("%" INT64_FMT), FileAr->Tell() )
551   Записывает в CheckpointEvent.Time1 значение TimeInMS
552   Записывает в CheckpointEvent.Time2 значение TimeInMS
554   Объявляет — FString EventJsonString = CheckpointEvent.ToJson();
555   Операция — *EventFileAr << EventJsonString
558 Операция — ++CurrentCheckpointIndex
```

<a id="sym-1496102"></a>

## FNullNetworkReplayStreamer::GotoCheckpointIndex

Source/Runtime/NetworkReplayStreaming/NullNetworkReplayStreaming/Private/NullNetworkReplayStreaming.cpp, строка 561 · function

```
void FNullNetworkReplayStreamer::GotoCheckpointIndex(const int32 CheckpointIndex,const FGotoCallback & Delegate,EReplayCheckpointType CheckpointType)
```

Передаёт управление GotoCheckpointIndexInternal с аргументами CheckpointIndex, Delegate, -1. Сам вызов записан как отдельная инструкция.

AST · строки 561–564

```
563 Вызывает GotoCheckpointIndexInternal(CheckpointIndex, Delegate, -1)
```

<a id="sym-1496103"></a>

## FNullNetworkReplayStreamer::GotoCheckpointIndexInternal

Source/Runtime/NetworkReplayStreaming/NullNetworkReplayStreaming/Private/NullNetworkReplayStreaming.cpp, строка 566 · function

```
void FNullNetworkReplayStreamer::GotoCheckpointIndexInternal(int32 CheckpointIndex,const FGotoCallback & Delegate,int32 ExtraTimeInMS)
```

AST · строки 566–622

```
568 Вызывает check( FileAr.Get() != nullptr)
570 Объявляет — FGotoResult Result;
571 Если ( CheckpointIndex == -1 )
574   Вызывает CheckpointAr.Reset(new FArchive)
576   Вызывает FileAr->Seek(0)
577   Записывает в Result.ExtraTimeMS значение ExtraTimeInMS
578   Записывает в Result.Result значение EStreamingOperationResult::Success
579   Записывает в Result.CheckpointInfo.CheckpointIndex значение FReplayCheckpointInfo::NO_CHECKPOINT
580   Записывает в Result.CheckpointInfo.CheckpointStartTime значение FReplayCheckpointInfo::NO_CHECKPOINT
582 Иначе
585   Объявляет — const FString CheckpointFilename = GetCheckpointFilename(CurrentStreamName, CheckpointIndex);
586   Вызывает CheckpointAr.Reset(IFileManager::Get().CreateFileReader(*CheckpointFilename))
588   Если (CheckpointAr.Get() == nullptr)
590     Вызывает UE_LOGF(LogNullReplay, Log, "FNullNetworkReplayStreamer::GotoCheckpointIndex. Index: %i. Couldn't open checkpoint file %ls", CheckpointIndex, *CheckpointFilename)
592   Иначе
594     Записывает в Result.ExtraTimeMS значение ExtraTimeInMS
595     Записывает в Result.Result значение EStreamingOperationResult::Success
596     Записывает в Result.CheckpointInfo.CheckpointIndex значение CheckpointIndex
600     Объявляет — const FString EventFilename = GetEventFilename(CurrentStreamName, CheckpointIndex);
601     Объявляет — TUniquePtr<FArchive> EventFile(IFileManager::Get().CreateFileReader(*EventFilename));
602     Если (EventFile.Get() != nullptr)
604       Объявляет — FString JsonString;
605       Операция — *EventFile << JsonString
607       Объявляет — FNullCheckpointListItem Item;
608       Вызывает Item.FromJson(JsonString)
609       Записывает в Result.CheckpointInfo.CheckpointStartTime значение Item.Time1
614       Вызывает ReopenStreamFileForReading()
616       Вызывает FileAr->Seek(FCString::Atoi64(*Item.Metadata))
621 Вызывает Delegate.ExecuteIfBound( Result )
```

<a id="sym-1496104"></a>

## FNullNetworkReplayStreamer::ReopenStreamFileForReading

Source/Runtime/NetworkReplayStreaming/NullNetworkReplayStreaming/Private/NullNetworkReplayStreaming.cpp, строка 624 · function

```
void FNullNetworkReplayStreamer::ReopenStreamFileForReading()
```

AST · строки 624–632

```
626 Объявляет — const FString FullName = GetDemoFilename(CurrentStreamName);
627 Вызывает FileAr.Reset( IFileManager::Get().CreateFileReader( *FullName, FILEREAD_AllowWrite ) )
628 Если (FileAr.IsValid())
630   Записывает в LastKnownFileSize значение FileAr->TotalSize()
```

<a id="sym-1496105"></a>

## FNullNetworkReplayStreamer::UpdateReplayInfoIfValid

Source/Runtime/NetworkReplayStreaming/NullNetworkReplayStreaming/Private/NullNetworkReplayStreaming.cpp, строка 634 · function

```
void FNullNetworkReplayStreamer::UpdateReplayInfoIfValid()
```

AST · строки 634–642

```
636 Объявляет — FNullReplayInfo LatestInfo = ReadReplayInfo(CurrentStreamName);
638 Если (LatestInfo.bIsValid)
640   Записывает в ReplayInfo значение LatestInfo
```

<a id="sym-1496106"></a>

## FNullNetworkReplayStreamer::GotoTimeInMS

Source/Runtime/NetworkReplayStreaming/NullNetworkReplayStreaming/Private/NullNetworkReplayStreaming.cpp, строка 644 · function

```
void FNullNetworkReplayStreamer::GotoTimeInMS(const uint32 TimeInMS,const FGotoCallback & Delegate,EReplayCheckpointType CheckpointType)
```

AST · строки 644–709

```
647 Объявляет — TArray<FNullCheckpointListItem> Checkpoints;
649 Объявляет — const FString EventBaseName = FPaths::Combine( *GetStreamDirectory(CurrentStreamName), TEXT( "events" ), TEXT( "event" ) );
651 Объявляет — int CurrentEventIndex = 0;
654 Цикл с условием — while ( true )
656   Объявляет — const FString CheckEventName = EventBaseName + FString::FromInt(CurrentEventIndex);
658   Объявляет — TUniquePtr<FArchive> EventFile( IFileManager::Get().CreateFileReader(*CheckEventName) );
660   Если ( EventFile.Get() != nullptr )
662     Объявляет — FString JsonString;
663     Операция — *EventFile << JsonString
665     Объявляет — FNullCheckpointListItem Item;
666     Вызывает Item.FromJson(JsonString)
668     Вызывает Checkpoints.Add(Item)
670   Иначе
672     Выходит из ближайшего цикла или switch — break;
675   Операция — CurrentEventIndex++
678 Объявляет — int32 CheckpointIndex = -1;
680 Если ( Checkpoints.Num() > 0 && TimeInMS >= Checkpoints[ Checkpoints.Num() - 1 ].Time1 )
683   Записывает в CheckpointIndex значение Checkpoints.Num() - 1
685 Иначе
690   Цикл — for ( int i = 0; i < Checkpoints.Num(); i++ )
692     Если ( TimeInMS < Checkpoints[i].Time1 )
694       Записывает в CheckpointIndex значение i - 1
695       Выходит из ближайшего цикла или switch — break;
700 Объявляет — int32 ExtraSkipTimeInMS = TimeInMS;
702 Если ( CheckpointIndex >= 0 )
705   Записывает в ExtraSkipTimeInMS значение TimeInMS - Checkpoints[ CheckpointIndex ].Time1
708 Вызывает GotoCheckpointIndexInternal( CheckpointIndex, Delegate, ExtraSkipTimeInMS )
```

<a id="sym-1496107"></a>

## FNullNetworkReplayStreamer::Tick

Source/Runtime/NetworkReplayStreaming/NullNetworkReplayStreaming/Private/NullNetworkReplayStreaming.cpp, строка 711 · function

```
void FNullNetworkReplayStreamer::Tick(float DeltaSeconds)
```

AST · строки 711–742

```
715 Если (StreamerState == EReplayStreamerState::Playback)
718   Вызывает UpdateReplayInfoIfValid()
721   Если (ReplayInfo.DemoFileLastOffset > LastKnownFileSize)
723     Объявляет — const int64 OldLocation = FileAr->Tell();
724     Вызывает ReopenStreamFileForReading()
725     Если (FileAr.IsValid())
727       Вызывает FileAr->Seek(OldLocation)
731 Иначе
731   Если (StreamerState == EReplayStreamerState::Recording)
734     Если (FileAr.IsValid() && ReplayInfo.DemoFileLastOffset < FileAr->Tell())
736       Записывает в ReplayInfo.DemoFileLastOffset значение IntCastChecked<int32>(FileAr->Tell())
737       Вызывает FileAr->Flush()
739       Вызывает WriteReplayInfo(CurrentStreamName, ReplayInfo)
```

<a id="sym-1496108"></a>

## FNullNetworkReplayStreamer::GetStatId

Source/Runtime/NetworkReplayStreaming/NullNetworkReplayStreaming/Private/NullNetworkReplayStreaming.cpp, строка 744 · function

```
TStatId FNullNetworkReplayStreamer::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FNullNetworkReplayStreamer, STATGROUP_Tickables. Сам вызов записан как отдельная инструкция.

AST · строки 744–747

```
746 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FNullNetworkReplayStreamer, STATGROUP_Tickables)
```

<a id="sym-1496109"></a>

## FNullNetworkReplayStreamer::GetDemoPath

Source/Runtime/NetworkReplayStreaming/NullNetworkReplayStreaming/Private/NullNetworkReplayStreaming.cpp, строка 749 · function

```
EStreamingOperationResult FNullNetworkReplayStreamer::GetDemoPath(FString & DemoPath) const
```

AST · строки 749–753

```
751 Записывает в DemoPath значение ::GetDemoPath()
752 Возвращает EStreamingOperationResult::Success
```

<a id="sym-1496110"></a>

## FNullNetworkReplayStreamingFactory::CreateReplayStreamer

Source/Runtime/NetworkReplayStreaming/NullNetworkReplayStreaming/Private/NullNetworkReplayStreaming.cpp, строка 755 · function

```
TSharedPtr<INetworkReplayStreamer> FNullNetworkReplayStreamingFactory::CreateReplayStreamer()
```

AST · строки 755–758

```
757 Возвращает TSharedPtr< INetworkReplayStreamer >( new FNullNetworkReplayStreamer )
```

<a id="sym-1496111"></a>

## FNullReplayInfo::FNullReplayInfo

Source/Runtime/NetworkReplayStreaming/NullNetworkReplayStreaming/Public/NullNetworkReplayStreaming.h, строка 17 · function

```
FNullReplayInfo::FNullReplayInfo()
```

AST · строки 17–17

```
17 Инициализирует — : LengthInMS(0), NetworkVersion(0), Changelist(0), DemoFileLastOffset(0), bIsValid(false)
17 Пустое тело функции.
```

<a id="sym-1496112"></a>

## FNullNetworkReplayStreamer::FNullNetworkReplayStreamer

Source/Runtime/NetworkReplayStreaming/NullNetworkReplayStreaming/Public/NullNetworkReplayStreaming.h, строка 40 · function

```
FNullNetworkReplayStreamer::FNullNetworkReplayStreamer()
```

AST · строки 40–44

```
40 Инициализирует — : StreamerState(EReplayStreamerState::Idle), CurrentCheckpointIndex( 0 ), LastKnownFileSize( 0 )
44 Пустое тело функции.
```

<a id="sym-1496113"></a>

## FNullNetworkReplayStreamer::StartStreaming

Source/Runtime/NetworkReplayStreaming/NullNetworkReplayStreaming/Public/NullNetworkReplayStreaming.h, строка 47 · prototype

```
void FNullNetworkReplayStreamer::StartStreaming(const FStartStreamingParameters & Params,const FStartStreamingCallback & Delegate)
```

[Разбор связанной реализации](symbols-1497.md#sym-1496070)

Комментарий исходника

```
INetworkReplayStreamer implementation
```

<a id="sym-1496114"></a>

## FNullNetworkReplayStreamer::StopStreaming

Source/Runtime/NetworkReplayStreaming/NullNetworkReplayStreaming/Public/NullNetworkReplayStreaming.h, строка 48 · prototype

```
void FNullNetworkReplayStreamer::StopStreaming()
```

[Разбор связанной реализации](symbols-1497.md#sym-1496071)

<a id="sym-1496115"></a>

## FNullNetworkReplayStreamer::GetHeaderArchive

Source/Runtime/NetworkReplayStreaming/NullNetworkReplayStreaming/Public/NullNetworkReplayStreaming.h, строка 49 · prototype

```
FArchive * FNullNetworkReplayStreamer::GetHeaderArchive()
```

[Разбор связанной реализации](symbols-1497.md#sym-1496072)

<a id="sym-1496116"></a>

## FNullNetworkReplayStreamer::GetStreamingArchive

Source/Runtime/NetworkReplayStreaming/NullNetworkReplayStreaming/Public/NullNetworkReplayStreaming.h, строка 50 · prototype

```
FArchive * FNullNetworkReplayStreamer::GetStreamingArchive()
```

[Разбор связанной реализации](symbols-1497.md#sym-1496073)

<a id="sym-1496117"></a>

## FNullNetworkReplayStreamer::GetCheckpointArchive

Source/Runtime/NetworkReplayStreaming/NullNetworkReplayStreaming/Public/NullNetworkReplayStreaming.h, строка 51 · prototype

```
FArchive * FNullNetworkReplayStreamer::GetCheckpointArchive()
```

[Разбор связанной реализации](symbols-1497.md#sym-1496100)

<a id="sym-1496118"></a>

## FNullNetworkReplayStreamer::FlushCheckpoint

Source/Runtime/NetworkReplayStreaming/NullNetworkReplayStreaming/Public/NullNetworkReplayStreaming.h, строка 52 · prototype

```
void FNullNetworkReplayStreamer::FlushCheckpoint(const uint32 TimeInMS)
```

[Разбор связанной реализации](symbols-1497.md#sym-1496101)

<a id="sym-1496119"></a>

## FNullNetworkReplayStreamer::GotoCheckpointIndex

Source/Runtime/NetworkReplayStreaming/NullNetworkReplayStreaming/Public/NullNetworkReplayStreaming.h, строка 53 · prototype

```
void FNullNetworkReplayStreamer::GotoCheckpointIndex(const int32 CheckpointIndex,const FGotoCallback & Delegate,EReplayCheckpointType CheckpointType)
```

[Разбор связанной реализации](symbols-1497.md#sym-1496102)

<a id="sym-1496120"></a>

## FNullNetworkReplayStreamer::GotoTimeInMS

Source/Runtime/NetworkReplayStreaming/NullNetworkReplayStreaming/Public/NullNetworkReplayStreaming.h, строка 54 · prototype

```
void FNullNetworkReplayStreamer::GotoTimeInMS(const uint32 TimeInMS,const FGotoCallback & Delegate,EReplayCheckpointType CheckpointType)
```

[Разбор связанной реализации](symbols-1497.md#sym-1496106)

<a id="sym-1496121"></a>

## FNullNetworkReplayStreamer::UpdateTotalDemoTime

Source/Runtime/NetworkReplayStreaming/NullNetworkReplayStreaming/Public/NullNetworkReplayStreaming.h, строка 55 · prototype

```
void FNullNetworkReplayStreamer::UpdateTotalDemoTime(uint32 TimeInMS)
```

[Разбор связанной реализации](symbols-1497.md#sym-1496074)

<a id="sym-1496122"></a>

## FNullNetworkReplayStreamer::UpdatePlaybackTime

Source/Runtime/NetworkReplayStreaming/NullNetworkReplayStreaming/Public/NullNetworkReplayStreaming.h, строка 56 · function

```
void FNullNetworkReplayStreamer::UpdatePlaybackTime(uint32 TimeInMS)
```

AST · строки 56–56

```
56 Пустое тело функции.
```

<a id="sym-1496123"></a>

## FNullNetworkReplayStreamer::GetTotalDemoTime

Source/Runtime/NetworkReplayStreaming/NullNetworkReplayStreaming/Public/NullNetworkReplayStreaming.h, строка 57 · function

```
uint32 FNullNetworkReplayStreamer::GetTotalDemoTime() const
```

AST · строки 57–57

```
57 Возвращает ReplayInfo.LengthInMS
```

<a id="sym-1496124"></a>

## FNullNetworkReplayStreamer::IsDataAvailable

Source/Runtime/NetworkReplayStreaming/NullNetworkReplayStreaming/Public/NullNetworkReplayStreaming.h, строка 58 · prototype

```
bool FNullNetworkReplayStreamer::IsDataAvailable() const
```

[Разбор связанной реализации](symbols-1497.md#sym-1496075)

<a id="sym-1496125"></a>

## FNullNetworkReplayStreamer::SetHighPriorityTimeRange

Source/Runtime/NetworkReplayStreaming/NullNetworkReplayStreaming/Public/NullNetworkReplayStreaming.h, строка 59 · function

```
void FNullNetworkReplayStreamer::SetHighPriorityTimeRange(const uint32 StartTimeInMS,const uint32 EndTimeInMS)
```

AST · строки 59–59

```
59 Пустое тело функции.
```

<a id="sym-1496126"></a>

## FNullNetworkReplayStreamer::IsDataAvailableForTimeRange

Source/Runtime/NetworkReplayStreaming/NullNetworkReplayStreaming/Public/NullNetworkReplayStreaming.h, строка 60 · function

```
bool FNullNetworkReplayStreamer::IsDataAvailableForTimeRange(const uint32 StartTimeInMS,const uint32 EndTimeInMS)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 60–60

```
60 Возвращает true
```

<a id="sym-1496127"></a>

## FNullNetworkReplayStreamer::IsLoadingCheckpoint

Source/Runtime/NetworkReplayStreaming/NullNetworkReplayStreaming/Public/NullNetworkReplayStreaming.h, строка 61 · function

```
bool FNullNetworkReplayStreamer::IsLoadingCheckpoint() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 61–61

```
61 Возвращает false
```

<a id="sym-1496128"></a>

## FNullNetworkReplayStreamer::IsLive

Source/Runtime/NetworkReplayStreaming/NullNetworkReplayStreaming/Public/NullNetworkReplayStreaming.h, строка 62 · prototype

```
bool FNullNetworkReplayStreamer::IsLive() const
```

[Разбор связанной реализации](symbols-1497.md#sym-1496076)

<a id="sym-1496129"></a>

## FNullNetworkReplayStreamer::DeleteFinishedStream

Source/Runtime/NetworkReplayStreaming/NullNetworkReplayStreaming/Public/NullNetworkReplayStreaming.h, строка 63 · prototype

```
void FNullNetworkReplayStreamer::DeleteFinishedStream(const FString & StreamName,const FDeleteFinishedStreamCallback & Delegate)
```

[Разбор связанной реализации](symbols-1497.md#sym-1496079)

<a id="sym-1496130"></a>

## FNullNetworkReplayStreamer::DeleteFinishedStream

Source/Runtime/NetworkReplayStreaming/NullNetworkReplayStreaming/Public/NullNetworkReplayStreaming.h, строка 64 · prototype

```
void FNullNetworkReplayStreamer::DeleteFinishedStream(const FString & StreamName,const int32 UserIndex,const FDeleteFinishedStreamCallback & Delegate)
```

[Разбор связанной реализации](symbols-1497.md#sym-1496078)

<a id="sym-1496131"></a>

## FNullNetworkReplayStreamer::EnumerateStreams

Source/Runtime/NetworkReplayStreaming/NullNetworkReplayStreaming/Public/NullNetworkReplayStreaming.h, строка 65 · prototype

```
void FNullNetworkReplayStreamer::EnumerateStreams(const FNetworkReplayVersion & InReplayVersion,const int32 UserIndex,const FString & MetaString,const TArray<FString> & ExtraParms,const FEnumerateStreamsCallback & Delegate)
```

[Разбор связанной реализации](symbols-1497.md#sym-1496080)

<a id="sym-1496132"></a>

## FNullNetworkReplayStreamer::EnumerateRecentStreams

Source/Runtime/NetworkReplayStreaming/NullNetworkReplayStreaming/Public/NullNetworkReplayStreaming.h, строка 66 · prototype

```
void FNullNetworkReplayStreamer::EnumerateRecentStreams(const FNetworkReplayVersion & ReplayVersion,const int32 UserIndex,const FEnumerateStreamsCallback & Delegate)
```

[Разбор связанной реализации](symbols-1497.md#sym-1496099)

<a id="sym-1496133"></a>

## FNullNetworkReplayStreamer::AddUserToReplay

Source/Runtime/NetworkReplayStreaming/NullNetworkReplayStreaming/Public/NullNetworkReplayStreaming.h, строка 67 · prototype

```
void FNullNetworkReplayStreamer::AddUserToReplay(const FString & UserString)
```

[Разбор связанной реализации](symbols-1497.md#sym-1496081)

<a id="sym-1496134"></a>

## FNullNetworkReplayStreamer::AddEvent

Source/Runtime/NetworkReplayStreaming/NullNetworkReplayStreaming/Public/NullNetworkReplayStreaming.h, строка 68 · prototype

```
void FNullNetworkReplayStreamer::AddEvent(const uint32 TimeInMS,const FString & Group,const FString & Meta,const TArray<uint8> & Data)
```

[Разбор связанной реализации](symbols-1497.md#sym-1496082)

<a id="sym-1496135"></a>

## FNullNetworkReplayStreamer::AddOrUpdateEvent

Source/Runtime/NetworkReplayStreaming/NullNetworkReplayStreaming/Public/NullNetworkReplayStreaming.h, строка 69 · function

```
void FNullNetworkReplayStreamer::AddOrUpdateEvent(const FString & Name,const uint32 TimeInMS,const FString & Group,const FString & Meta,const TArray<uint8> & Data)
```

AST · строки 69–69

```
69 Пустое тело функции.
```

<a id="sym-1496136"></a>

## FNullNetworkReplayStreamer::EnumerateEvents

Source/Runtime/NetworkReplayStreaming/NullNetworkReplayStreaming/Public/NullNetworkReplayStreaming.h, строка 71 · prototype

```
void FNullNetworkReplayStreamer::EnumerateEvents(const FString & Group,const FEnumerateEventsCallback & EnumerationCompleteDelegate)
```

[Разбор связанной реализации](symbols-1497.md#sym-1496085)

<a id="sym-1496137"></a>

## FNullNetworkReplayStreamer::EnumerateEvents

Source/Runtime/NetworkReplayStreaming/NullNetworkReplayStreaming/Public/NullNetworkReplayStreaming.h, строка 72 · prototype

```
void FNullNetworkReplayStreamer::EnumerateEvents(const FString & ReplayName,const FString & Group,const FEnumerateEventsCallback & EnumerationCompleteDelegate)
```

[Разбор связанной реализации](symbols-1497.md#sym-1496084)

<a id="sym-1496138"></a>

## FNullNetworkReplayStreamer::EnumerateEvents

Source/Runtime/NetworkReplayStreaming/NullNetworkReplayStreaming/Public/NullNetworkReplayStreaming.h, строка 73 · prototype

```
void FNullNetworkReplayStreamer::EnumerateEvents(const FString & ReplayName,const FString & Group,const int32 UserIndex,const FEnumerateEventsCallback & Delegate)
```

[Разбор связанной реализации](symbols-1497.md#sym-1496083)

<a id="sym-1496139"></a>

## FNullNetworkReplayStreamer::RequestEventData

Source/Runtime/NetworkReplayStreaming/NullNetworkReplayStreaming/Public/NullNetworkReplayStreaming.h, строка 75 · prototype

```
void FNullNetworkReplayStreamer::RequestEventData(const FString & EventID,const FRequestEventDataCallback & Delegate)
```

[Разбор связанной реализации](symbols-1497.md#sym-1496088)

<a id="sym-1496140"></a>

## FNullNetworkReplayStreamer::RequestEventData

Source/Runtime/NetworkReplayStreaming/NullNetworkReplayStreaming/Public/NullNetworkReplayStreaming.h, строка 76 · prototype

```
void FNullNetworkReplayStreamer::RequestEventData(const FString & ReplayName,const FString & EventID,const FRequestEventDataCallback & Delegate)
```

[Разбор связанной реализации](symbols-1497.md#sym-1496087)

<a id="sym-1496141"></a>

## FNullNetworkReplayStreamer::RequestEventData

Source/Runtime/NetworkReplayStreaming/NullNetworkReplayStreaming/Public/NullNetworkReplayStreaming.h, строка 77 · prototype

```
void FNullNetworkReplayStreamer::RequestEventData(const FString & ReplayName,const FString & EventId,const int32 UserIndex,const FRequestEventDataCallback & Delegate)
```

[Разбор связанной реализации](symbols-1497.md#sym-1496086)

<a id="sym-1496142"></a>

## FNullNetworkReplayStreamer::RequestEventGroupData

Source/Runtime/NetworkReplayStreaming/NullNetworkReplayStreaming/Public/NullNetworkReplayStreaming.h, строка 78 · prototype

```
void FNullNetworkReplayStreamer::RequestEventGroupData(const FString & Group,const FRequestEventGroupDataCallback & Delegate)
```

[Разбор связанной реализации](symbols-1497.md#sym-1496089)

<a id="sym-1496143"></a>

## FNullNetworkReplayStreamer::RequestEventGroupData

Source/Runtime/NetworkReplayStreaming/NullNetworkReplayStreaming/Public/NullNetworkReplayStreaming.h, строка 79 · prototype

```
void FNullNetworkReplayStreamer::RequestEventGroupData(const FString & ReplayName,const FString & Group,const FRequestEventGroupDataCallback & Delegate)
```

[Разбор связанной реализации](symbols-1497.md#sym-1496090)

<a id="sym-1496144"></a>

## FNullNetworkReplayStreamer::RequestEventGroupData

Source/Runtime/NetworkReplayStreaming/NullNetworkReplayStreaming/Public/NullNetworkReplayStreaming.h, строка 80 · prototype

```
void FNullNetworkReplayStreamer::RequestEventGroupData(const FString & ReplayName,const FString & Group,const int32 UserIndex,const FRequestEventGroupDataCallback & Delegate)
```

[Разбор связанной реализации](symbols-1497.md#sym-1496091)

<a id="sym-1496145"></a>

## FNullNetworkReplayStreamer::SearchEvents

Source/Runtime/NetworkReplayStreaming/NullNetworkReplayStreaming/Public/NullNetworkReplayStreaming.h, строка 81 · prototype

```
void FNullNetworkReplayStreamer::SearchEvents(const FString & EventGroup,const FSearchEventsCallback & Delegate)
```

[Разбор связанной реализации](symbols-1497.md#sym-1496092)

<a id="sym-1496146"></a>

## FNullNetworkReplayStreamer::KeepReplay

Source/Runtime/NetworkReplayStreaming/NullNetworkReplayStreaming/Public/NullNetworkReplayStreaming.h, строка 82 · prototype

```
void FNullNetworkReplayStreamer::KeepReplay(const FString & ReplayName,const bool bKeep,const FKeepReplayCallback & Delegate)
```

[Разбор связанной реализации](symbols-1497.md#sym-1496094)

<a id="sym-1496147"></a>

## FNullNetworkReplayStreamer::KeepReplay

Source/Runtime/NetworkReplayStreaming/NullNetworkReplayStreaming/Public/NullNetworkReplayStreaming.h, строка 83 · prototype

```
void FNullNetworkReplayStreamer::KeepReplay(const FString & ReplayName,const bool bKeep,const int32 UserIndex,const FKeepReplayCallback & Delegate)
```

[Разбор связанной реализации](symbols-1497.md#sym-1496093)

<a id="sym-1496148"></a>

## FNullNetworkReplayStreamer::RenameReplayFriendlyName

Source/Runtime/NetworkReplayStreaming/NullNetworkReplayStreaming/Public/NullNetworkReplayStreaming.h, строка 84 · prototype

```
void FNullNetworkReplayStreamer::RenameReplayFriendlyName(const FString & ReplayName,const FString & NewFriendlyName,const FRenameReplayCallback & Delegate)
```

[Разбор связанной реализации](symbols-1497.md#sym-1496096)

<a id="sym-1496149"></a>

## FNullNetworkReplayStreamer::RenameReplayFriendlyName

Source/Runtime/NetworkReplayStreaming/NullNetworkReplayStreaming/Public/NullNetworkReplayStreaming.h, строка 85 · prototype

```
void FNullNetworkReplayStreamer::RenameReplayFriendlyName(const FString & ReplayName,const FString & NewFriendlyName,const int32 UserIndex,const FRenameReplayCallback & Delegate)
```

[Разбор связанной реализации](symbols-1497.md#sym-1496095)

<a id="sym-1496150"></a>

## FNullNetworkReplayStreamer::RenameReplay

Source/Runtime/NetworkReplayStreaming/NullNetworkReplayStreaming/Public/NullNetworkReplayStreaming.h, строка 86 · prototype

```
void FNullNetworkReplayStreamer::RenameReplay(const FString & ReplayName,const FString & NewName,const FRenameReplayCallback & Delegate)
```

[Разбор связанной реализации](symbols-1497.md#sym-1496098)

<a id="sym-1496151"></a>

## FNullNetworkReplayStreamer::RenameReplay

Source/Runtime/NetworkReplayStreaming/NullNetworkReplayStreaming/Public/NullNetworkReplayStreaming.h, строка 87 · prototype

```
void FNullNetworkReplayStreamer::RenameReplay(const FString & ReplayName,const FString & NewName,const int32 UserIndex,const FRenameReplayCallback & Delegate)
```

[Разбор связанной реализации](symbols-1497.md#sym-1496097)

<a id="sym-1496152"></a>

## FNullNetworkReplayStreamer::GetReplayID

Source/Runtime/NetworkReplayStreaming/NullNetworkReplayStreaming/Public/NullNetworkReplayStreaming.h, строка 88 · function

```
FString FNullNetworkReplayStreamer::GetReplayID() const
```

AST · строки 88–88

```
88 Возвращает CurrentStreamName
```

<a id="sym-1496153"></a>

## FNullNetworkReplayStreamer::GetReplayStreamerState

Source/Runtime/NetworkReplayStreaming/NullNetworkReplayStreaming/Public/NullNetworkReplayStreaming.h, строка 89 · function

```
EReplayStreamerState FNullNetworkReplayStreamer::GetReplayStreamerState() const
```

AST · строки 89–89

```
89 Возвращает StreamerState
```

<a id="sym-1496154"></a>

## FNullNetworkReplayStreamer::SetTimeBufferHintSeconds

Source/Runtime/NetworkReplayStreaming/NullNetworkReplayStreaming/Public/NullNetworkReplayStreaming.h, строка 90 · function

```
void FNullNetworkReplayStreamer::SetTimeBufferHintSeconds(const float InTimeBufferHintSeconds)
```

AST · строки 90–90

```
90 Пустое тело функции.
```

<a id="sym-1496155"></a>

## FNullNetworkReplayStreamer::RefreshHeader

Source/Runtime/NetworkReplayStreaming/NullNetworkReplayStreaming/Public/NullNetworkReplayStreaming.h, строка 91 · function

```
void FNullNetworkReplayStreamer::RefreshHeader()
```

Границы Ctags · строки 91–91

```
91 Пустое тело функции.
```

<a id="sym-1496156"></a>

## FNullNetworkReplayStreamer::DownloadHeader

Source/Runtime/NetworkReplayStreaming/NullNetworkReplayStreaming/Public/NullNetworkReplayStreaming.h, строка 92 · function

```
void FNullNetworkReplayStreamer::DownloadHeader(const FDownloadHeaderCallback & Delegate)
```

AST · строки 92–97

```
94 Объявляет — FDownloadHeaderResult Result;
95 Записывает в Result.Result значение EStreamingOperationResult::Success
96 Вызывает Delegate.Execute(Result)
```

<a id="sym-1496157"></a>

## FNullNetworkReplayStreamer::Tick

Source/Runtime/NetworkReplayStreaming/NullNetworkReplayStreaming/Public/NullNetworkReplayStreaming.h, строка 100 · prototype

```
void FNullNetworkReplayStreamer::Tick(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-1497.md#sym-1496107)

Комментарий исходника

```
FTickableObjectBase implementation
```

<a id="sym-1496158"></a>

## FNullNetworkReplayStreamer::GetTickableTickType

Source/Runtime/NetworkReplayStreaming/NullNetworkReplayStreaming/Public/NullNetworkReplayStreaming.h, строка 101 · function

```
ETickableTickType FNullNetworkReplayStreamer::GetTickableTickType() const
```

AST · строки 101–101

```
101 Возвращает ETickableTickType::Always
```

<a id="sym-1496159"></a>

## FNullNetworkReplayStreamer::GetStatId

Source/Runtime/NetworkReplayStreaming/NullNetworkReplayStreaming/Public/NullNetworkReplayStreaming.h, строка 102 · prototype

```
TStatId FNullNetworkReplayStreamer::GetStatId() const
```

[Разбор связанной реализации](symbols-1497.md#sym-1496108)

<a id="sym-1496160"></a>

## FNullNetworkReplayStreamer::IsTickableWhenPaused

Source/Runtime/NetworkReplayStreaming/NullNetworkReplayStreaming/Public/NullNetworkReplayStreaming.h, строка 105 · function

```
bool FNullNetworkReplayStreamer::IsTickableWhenPaused() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 105–105

```
105 Возвращает true
```

<a id="sym-1496161"></a>

## FNullNetworkReplayStreamer::GetMaxFriendlyNameSize

Source/Runtime/NetworkReplayStreaming/NullNetworkReplayStreaming/Public/NullNetworkReplayStreaming.h, строка 107 · function

```
uint32 FNullNetworkReplayStreamer::GetMaxFriendlyNameSize() const
```

AST · строки 107–107

```
107 Возвращает 0
```

<a id="sym-1496162"></a>

## FNullNetworkReplayStreamer::SetDemoPath

Source/Runtime/NetworkReplayStreaming/NullNetworkReplayStreaming/Public/NullNetworkReplayStreaming.h, строка 109 · function

```
EStreamingOperationResult FNullNetworkReplayStreamer::SetDemoPath(const FString & DemoPath)
```

AST · строки 109–112

```
111 Возвращает EStreamingOperationResult::Unsupported
```

<a id="sym-1496163"></a>

## FNullNetworkReplayStreamer::GetDemoPath

Source/Runtime/NetworkReplayStreaming/NullNetworkReplayStreaming/Public/NullNetworkReplayStreaming.h, строка 114 · prototype

```
EStreamingOperationResult FNullNetworkReplayStreamer::GetDemoPath(FString & DemoPath) const
```

[Разбор связанной реализации](symbols-1497.md#sym-1496109)

<a id="sym-1496164"></a>

## FNullNetworkReplayStreamer::IsCheckpointTypeSupported

Source/Runtime/NetworkReplayStreaming/NullNetworkReplayStreaming/Public/NullNetworkReplayStreaming.h, строка 116 · function

```
bool FNullNetworkReplayStreamer::IsCheckpointTypeSupported(EReplayCheckpointType CheckpointType) const
```

AST · строки 116–116

```
116 Возвращает (CheckpointType == EReplayCheckpointType::Full)
```

<a id="sym-1496165"></a>

## FNullNetworkReplayStreamer::IsNamedStreamLive

Source/Runtime/NetworkReplayStreaming/NullNetworkReplayStreaming/Public/NullNetworkReplayStreaming.h, строка 119 · prototype

```
bool FNullNetworkReplayStreamer::IsNamedStreamLive(const FString & StreamName) const
```

[Разбор связанной реализации](symbols-1497.md#sym-1496077)

<a id="sym-1496166"></a>

## FNullNetworkReplayStreamer::GotoCheckpointIndexInternal

Source/Runtime/NetworkReplayStreaming/NullNetworkReplayStreaming/Public/NullNetworkReplayStreaming.h, строка 122 · prototype

```
void FNullNetworkReplayStreamer::GotoCheckpointIndexInternal(int32 CheckpointIndex,const FGotoCallback & Delegate,int32 TimeInMS)
```

[Разбор связанной реализации](symbols-1497.md#sym-1496103)

Комментарий исходника

```
Handles the details of loading a checkpoint
```

<a id="sym-1496167"></a>

## FNullNetworkReplayStreamer::ReopenStreamFileForReading

Source/Runtime/NetworkReplayStreaming/NullNetworkReplayStreaming/Public/NullNetworkReplayStreaming.h, строка 125 · prototype

```
void FNullNetworkReplayStreamer::ReopenStreamFileForReading()
```

[Разбор связанной реализации](symbols-1497.md#sym-1496104)

Комментарий исходника

```
Reopen the file to refresh it's size, since file-based FArchives do not appear to update their size if they're being written to.
```

<a id="sym-1496168"></a>

## FNullNetworkReplayStreamer::UpdateReplayInfoIfValid

Source/Runtime/NetworkReplayStreaming/NullNetworkReplayStreaming/Public/NullNetworkReplayStreaming.h, строка 128 · prototype

```
void FNullNetworkReplayStreamer::UpdateReplayInfoIfValid()
```

[Разбор связанной реализации](symbols-1497.md#sym-1496105)

Комментарий исходника

```
Overwrites the cached ReplayInfo only if the read succeeded
```

<a id="sym-1496169"></a>

## FNullNetworkReplayStreamingFactory::CreateReplayStreamer

Source/Runtime/NetworkReplayStreaming/NullNetworkReplayStreaming/Public/NullNetworkReplayStreaming.h, строка 158 · prototype

```
TSharedPtr<INetworkReplayStreamer> FNullNetworkReplayStreamingFactory::CreateReplayStreamer()
```

[Разбор связанной реализации](symbols-1497.md#sym-1496110)

<a id="sym-1496170"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/NetworkReplayStreaming/SaveGameNetworkReplayStreaming/Private/SaveGameNetworkReplayStreaming.cpp, строка 19 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogSaveGameReplay,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1496171"></a>

## SaveGameReplay::TAsyncTypes::MakeSharedResult

Source/Runtime/NetworkReplayStreaming/SaveGameNetworkReplayStreaming/Private/SaveGameNetworkReplayStreaming.cpp, строка 57 · function

```
TSharedResult SaveGameReplay::TAsyncTypes::MakeSharedResult()
```

AST · строки 57–61

```
60 Возвращает TSharedResult(new TResult())
```

<a id="sym-1496172"></a>

## SaveGameReplay::IsSaveGameFileName

Source/Runtime/NetworkReplayStreaming/SaveGameNetworkReplayStreaming/Private/SaveGameNetworkReplayStreaming.cpp, строка 64 · function

```
bool SaveGameReplay::IsSaveGameFileName(const FString & ReplayName)
```

Возвращает результат ReplayName.EndsWith с аргументами SaveReplayExt. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 64–67

```
66 Возвращает ReplayName.EndsWith(SaveReplayExt)
```

<a id="sym-1496173"></a>

## SaveGameReplay::GetReplayIndexFromName

Source/Runtime/NetworkReplayStreaming/SaveGameNetworkReplayStreaming/Private/SaveGameNetworkReplayStreaming.cpp, строка 69 · function

```
int32 SaveGameReplay::GetReplayIndexFromName(const FString & ReplayName)
```

AST · строки 69–92

```
74 Если (ensureMsgf(IsSaveGameFileName(ReplayName), TEXT("GetReplayIndexFromName called with non-save name %s"), *ReplayName))
76   Объявляет — const int32 EndIndexPos = ReplayName.Len() - SaveReplayExt.Len();
77   Если (EndIndexPos > 0)
79     Объявляет — const int32 StartIndexPos = ReplayName.Find(TEXT("_"), ESearchCase::CaseSensitive, ESearchDir::FromEnd, EndIndexPos) + 1;
80     Если (StartIndexPos > 0 && EndIndexPos > StartIndexPos)
82       Объявляет — int32 ReplayIndex = 0;
83       Если (LexTryParseString(ReplayIndex, *ReplayName.Mid(StartIndexPos, EndIndexPos - StartIndexPos)))
85         Возвращает ReplayIndex
91 Возвращает INDEX_NONE
```

<a id="sym-1496174"></a>

## SaveGameReplay::FAsyncTaskManager::FAsyncTaskBase::FAsyncTaskBase

Source/Runtime/NetworkReplayStreaming/SaveGameNetworkReplayStreaming/Private/SaveGameNetworkReplayStreaming.cpp, строка 102 · function

```
SaveGameReplay::FAsyncTaskManager::FAsyncTaskBase::FAsyncTaskBase(const FStreamer & OwningStreamer,const FString & InDescription)
```

AST · строки 102–106

```
102 Инициализирует — : StreamerSharedRef(OwningStreamer.AsShared()), Description(InDescription)
105 Пустое тело функции.
```

<a id="sym-1496175"></a>

## SaveGameReplay::FAsyncTaskManager::FAsyncTaskBase::~FAsyncTaskBase

Source/Runtime/NetworkReplayStreaming/SaveGameNetworkReplayStreaming/Private/SaveGameNetworkReplayStreaming.cpp, строка 108 · function

```
SaveGameReplay::FAsyncTaskManager::FAsyncTaskBase::~FAsyncTaskBase()
```

AST · строки 108–108

```
108 Пустое тело функции.
```

<a id="sym-1496176"></a>

## SaveGameReplay::FAsyncTaskManager::FAsyncTaskBase::HasFinished

Source/Runtime/NetworkReplayStreaming/SaveGameNetworkReplayStreaming/Private/SaveGameNetworkReplayStreaming.cpp, строка 110 · prototype

```
bool SaveGameReplay::FAsyncTaskManager::FAsyncTaskBase::HasFinished() const
```

Явное объявление · строки 110–110

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1496177"></a>

## SaveGameReplay::FAsyncTaskManager::FAsyncTaskBase::Finalize

Source/Runtime/NetworkReplayStreaming/SaveGameNetworkReplayStreaming/Private/SaveGameNetworkReplayStreaming.cpp, строка 112 · prototype

```
void SaveGameReplay::FAsyncTaskManager::FAsyncTaskBase::Finalize()
```

Явное объявление · строки 112–112

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1496178"></a>

## SaveGameReplay::FAsyncTaskManager::FAsyncTaskBase::GetDescription

Source/Runtime/NetworkReplayStreaming/SaveGameNetworkReplayStreaming/Private/SaveGameNetworkReplayStreaming.cpp, строка 114 · function

```
const FString & SaveGameReplay::FAsyncTaskManager::FAsyncTaskBase::GetDescription()
```

Границы Ctags · строки 114–117

```
116 Возвращает Description
```

<a id="sym-1496179"></a>

## SaveGameReplay::FAsyncTaskManager::TAsyncTask::TAsyncTask

Source/Runtime/NetworkReplayStreaming/SaveGameNetworkReplayStreaming/Private/SaveGameNetworkReplayStreaming.cpp, строка 136 · function

```
SaveGameReplay::FAsyncTaskManager::TAsyncTask::TAsyncTask(const FStreamer & OwningStreamer,const FString & Description,TAsyncFunc InAsyncWork,TPostAsyncFunc InPostAsyncWork)
```

AST · строки 136–141

```
136 Инициализирует — : FAsyncTaskBase(OwningStreamer, Description), Future(Async(EAsyncExecution::Thread, InAsyncWork)), PostAsyncWork(InPostAsyncWork)
140 Пустое тело функции.
```

<a id="sym-1496180"></a>

## SaveGameReplay::FAsyncTaskManager::TAsyncTask::HasFinished

Source/Runtime/NetworkReplayStreaming/SaveGameNetworkReplayStreaming/Private/SaveGameNetworkReplayStreaming.cpp, строка 143 · function

```
bool SaveGameReplay::FAsyncTaskManager::TAsyncTask::HasFinished() const
```

Возвращает результат Future.IsReady без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 143–146

```
145 Возвращает Future.IsReady()
```

<a id="sym-1496181"></a>

## SaveGameReplay::FAsyncTaskManager::TAsyncTask::Finalize

Source/Runtime/NetworkReplayStreaming/SaveGameNetworkReplayStreaming/Private/SaveGameNetworkReplayStreaming.cpp, строка 148 · function

```
void SaveGameReplay::FAsyncTaskManager::TAsyncTask::Finalize()
```

AST · строки 148–151

```
150 Вызывает PostAsyncWork(*Future.Get().Get())
```

<a id="sym-1496182"></a>

## SaveGameReplay::FAsyncTaskManager::Get

Source/Runtime/NetworkReplayStreaming/SaveGameNetworkReplayStreaming/Private/SaveGameNetworkReplayStreaming.cpp, строка 159 · function

```
FAsyncTaskManager & SaveGameReplay::FAsyncTaskManager::Get()
```

Границы Ctags · строки 159–163

```
161 Объявляет — static FAsyncTaskManager TaskManager;
162 Возвращает TaskManager
```

<a id="sym-1496183"></a>

## SaveGameReplay::FAsyncTaskManager::StartTask

Source/Runtime/NetworkReplayStreaming/SaveGameNetworkReplayStreaming/Private/SaveGameNetworkReplayStreaming.cpp, строка 166 · function

```
void SaveGameReplay::FAsyncTaskManager::StartTask(const FStreamer & OwningStreamer,const FString & Description,typename TAsyncTypes<TResult>::TAsyncFunc InAsyncWork,typename TAsyncTypes<TResult>::TPostAsyncFunc InPostAsyncWork)
```

AST · строки 166–194

```
168 Если (ensureMsgf(IsInGameThread(), TEXT("SaveGameReplay::FAsyncTaskManager::StartTask - Called from outside the GameThread.")))
170   Если (AreAnyTasksOutstanding())
172     Вызывает UE_LOGF(LogSaveGameReplay, Warning, "SaveGameReplay::FAsyncTaskManager::StartTask - New task attempted while processing pending task (NewTask = %ls PendingTask = %ls)", *Description, *(OutstandingTask->GetDescription()))
174     Объявляет — TResult Result;
175     Записывает в Result.Result значение EStreamingOperationResult::UnfinishedTask
176     Вызывает InPostAsyncWork(Result)
178   Иначе
180     Если (InAsyncWork)
182       Записывает в OutstandingTask значение MakeUnique<TAsyncTask<TResult>>(OwningStreamer, Description, InAsyncWork, InPostAsyncWork)
184     Иначе
186       Вызывает UE_LOGF(LogSaveGameReplay, Warning, "SaveGameReplay::FAsyncTaskManager::StartTask - Async work function was invalid (NewTask = %ls)", *Description)
188       Объявляет — TResult Result;
189       Записывает в Result.Result значение EStreamingOperationResult::UnfinishedTask
190       Вызывает InPostAsyncWork(Result)
```

<a id="sym-1496184"></a>

## SaveGameReplay::FAsyncTaskManager::AreAnyTasksOutstanding

Source/Runtime/NetworkReplayStreaming/SaveGameNetworkReplayStreaming/Private/SaveGameNetworkReplayStreaming.cpp, строка 196 · function

```
const bool SaveGameReplay::FAsyncTaskManager::AreAnyTasksOutstanding() const
```

Возвращает результат OutstandingTask.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 196–199

```
198 Возвращает OutstandingTask.IsValid()
```

<a id="sym-1496185"></a>

## SaveGameReplay::FAsyncTaskManager::FAsyncTaskManager

Source/Runtime/NetworkReplayStreaming/SaveGameNetworkReplayStreaming/Private/SaveGameNetworkReplayStreaming.cpp, строка 203 · function

```
SaveGameReplay::FAsyncTaskManager::FAsyncTaskManager()
```

AST · строки 203–203

```
203 Пустое тело функции.
```

<a id="sym-1496186"></a>

## SaveGameReplay::FAsyncTaskManager::~FAsyncTaskManager

Source/Runtime/NetworkReplayStreaming/SaveGameNetworkReplayStreaming/Private/SaveGameNetworkReplayStreaming.cpp, строка 204 · function

```
SaveGameReplay::FAsyncTaskManager::~FAsyncTaskManager()
```

AST · строки 204–204

```
204 Пустое тело функции.
```

<a id="sym-1496187"></a>

## SaveGameReplay::FAsyncTaskManager::FAsyncTaskManager

Source/Runtime/NetworkReplayStreaming/SaveGameNetworkReplayStreaming/Private/SaveGameNetworkReplayStreaming.cpp, строка 205 · prototype

```
SaveGameReplay::FAsyncTaskManager::FAsyncTaskManager(const FAsyncTaskManager &)
```

Явное объявление · строки 205–205

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1496188"></a>

## SaveGameReplay::FAsyncTaskManager::Tick

Source/Runtime/NetworkReplayStreaming/SaveGameNetworkReplayStreaming/Private/SaveGameNetworkReplayStreaming.cpp, строка 207 · function

```
void SaveGameReplay::FAsyncTaskManager::Tick(float DeltaTime)
```

AST · строки 207–216

```
209 Если (OutstandingTask.IsValid() && OutstandingTask->HasFinished())
213   Объявляет — TUniquePtr<FAsyncTaskBase> LocalTask(OutstandingTask.Release());
214   Вызывает LocalTask->Finalize()
```

<a id="sym-1496189"></a>

## SaveGameReplay::FAsyncTaskManager::IsTickable

Source/Runtime/NetworkReplayStreaming/SaveGameNetworkReplayStreaming/Private/SaveGameNetworkReplayStreaming.cpp, строка 218 · function

```
bool SaveGameReplay::FAsyncTaskManager::IsTickable() const
```

Возвращает результат OutstandingTask.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 218–221

```
220 Возвращает OutstandingTask.IsValid()
```

<a id="sym-1496190"></a>

## SaveGameReplay::FAsyncTaskManager::GetStatId

Source/Runtime/NetworkReplayStreaming/SaveGameNetworkReplayStreaming/Private/SaveGameNetworkReplayStreaming.cpp, строка 224 · function

```
TStatId SaveGameReplay::FAsyncTaskManager::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами SaveGameReplayAsyncTaskManager, STATGROUP_Tickables. Сам вызов записан как отдельная инструкция.

AST · строки 224–227

```
226 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(SaveGameReplayAsyncTaskManager, STATGROUP_Tickables)
```

<a id="sym-1496191"></a>

## SaveGameReplay::FSaveGameReplayMoveFileHelper::FSaveGameReplayMoveFileHelper

Source/Runtime/NetworkReplayStreaming/SaveGameNetworkReplayStreaming/Private/SaveGameNetworkReplayStreaming.cpp, строка 236 · prototype

```
SaveGameReplay::FSaveGameReplayMoveFileHelper::FSaveGameReplayMoveFileHelper()
```

Явное объявление · строки 236–236

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1496192"></a>

## SaveGameReplay::FSaveGameReplayMoveFileHelper::~FSaveGameReplayMoveFileHelper

Source/Runtime/NetworkReplayStreaming/SaveGameNetworkReplayStreaming/Private/SaveGameNetworkReplayStreaming.cpp, строка 237 · prototype

```
SaveGameReplay::FSaveGameReplayMoveFileHelper::~FSaveGameReplayMoveFileHelper()
```

Явное объявление · строки 237–237

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1496193"></a>

## SaveGameReplay::FSaveGameReplayMoveFileHelper::FMoveContext::FMoveContext

Source/Runtime/NetworkReplayStreaming/SaveGameNetworkReplayStreaming/Private/SaveGameNetworkReplayStreaming.cpp, строка 241 · function

```
SaveGameReplay::FSaveGameReplayMoveFileHelper::FMoveContext::FMoveContext(const TSharedPtr<INetworkReplayStreamer> & InStreamer,const FString & InSourceDirectory,const FString & InDestinationDirectory,const int32 InUserIndex)
```

AST · строки 241–247

```
241 Инициализирует — : Streamer(InStreamer), SourceDirectory(InSourceDirectory), DestinationDirectory(InDestinationDirectory), UserIndex(InUserIndex)
246 Пустое тело функции.
```

<a id="sym-1496194"></a>

## SaveGameReplay::FSaveGameReplayMoveFileHelper::RunCommand

Source/Runtime/NetworkReplayStreaming/SaveGameNetworkReplayStreaming/Private/SaveGameNetworkReplayStreaming.cpp, строка 258 · function

```
void SaveGameReplay::FSaveGameReplayMoveFileHelper::RunCommand(const TArray<FString> & Params,const TFunction<void (const TSharedPtr<INetworkReplayStreamer> &,const FString &,const int32)> CommandToRun)
```

AST · строки 258–295

```
260 Если (IsRunningDedicatedServer())
262   Вызывает UE_LOGF(LogSaveGameReplay, Warning, "FSaveGameReplayMoveFileHelper commands are client only.")
263   Завершает вызов без значения
266 Объявляет — const TCHAR* StreamerOverride = nullptr;
267 Если (Params.Num() == 1)
269   Записывает в StreamerOverride значение *Params[0]
271 Иначе
271   Если (Params.Num() != 0)
273     Вызывает UE_LOGF(LogSaveGameReplay, Warning, "FSaveGameReplayMoveFileHelper commands take either a Streamer Override or no arguments.")
274     Завершает вызов без значения
281 Объявляет — TSharedPtr<INetworkReplayStreamer> Streamer = FNetworkReplayStreaming::Get().GetFactory(StreamerOverride).CreateReplayStreamer();
283 Если (ensureMsgf(Streamer.IsValid(), TEXT("FSaveGameReplayMoveFileHelper Invalid local streamer")))
285   Объявляет — FString DemoPath;
286   Если (ensureMsgf(EStreamingOperationResult::Success == Streamer->GetDemoPath(DemoPath), TEXT("FSaveGameReplayMoveFileHelper Streamer not supported.")))
288     Объявляет — const int32 UserIndex = GetFirstPlayerIndex();
289     Если (ensureMsgf(INDEX_NONE != UserIndex, TEXT("FSaveGameReplayMoveFileHelper Unable to get UserIndex")))
291       Вызывает CommandToRun(Streamer, DemoPath, UserIndex)
```

<a id="sym-1496195"></a>

## SaveGameReplay::FSaveGameReplayMoveFileHelper::GetFirstPlayerIndex

Source/Runtime/NetworkReplayStreaming/SaveGameNetworkReplayStreaming/Private/SaveGameNetworkReplayStreaming.cpp, строка 297 · function

```
int32 SaveGameReplay::FSaveGameReplayMoveFileHelper::GetFirstPlayerIndex()
```

AST · строки 297–314

```
299 Если (GEngine)
301   Если (UWorld* World = GWorld.GetReference())
303     Если (APlayerController* Controller = GEngine->GetFirstLocalPlayerController(World))
305       Если (ULocalPlayer* Player = Controller->GetLocalPlayer())
307         Возвращает Player->GetControllerId()
313 Возвращает INDEX_NONE
```

<a id="sym-1496196"></a>

## SaveGameReplay::FSaveGameReplayMoveFileHelper::SanitizeUnsavedNames

Source/Runtime/NetworkReplayStreaming/SaveGameNetworkReplayStreaming/Private/SaveGameNetworkReplayStreaming.cpp, строка 316 · function

```
void SaveGameReplay::FSaveGameReplayMoveFileHelper::SanitizeUnsavedNames(const TArray<FString> & Params)
```

AST · строки 316–322

```
318 Вызывает RunCommand(Params, [](const TSharedPtr<INetworkReplayStreamer>& Streamer, const FString& DemoPath, const int32 UserIndex) { FSaveGameReplayMoveFileHelper::SanitizeNames(DemoPath); })
```

<a id="sym-1496197"></a>

## SaveGameReplay::FSaveGameReplayMoveFileHelper::SanitizeUnsavedNames::__anon22859ec60102

Source/Runtime/NetworkReplayStreaming/SaveGameNetworkReplayStreaming/Private/SaveGameNetworkReplayStreaming.cpp, строка 319 · function

```
SaveGameReplay::FSaveGameReplayMoveFileHelper::SanitizeUnsavedNames::__anon22859ec60102(const TSharedPtr<INetworkReplayStreamer>& Streamer, const FString& DemoPath, const int32 UserIndex)
```

Лямбда AST · строки 319–321

```
318 Захват лямбды — []
320 Вызывает FSaveGameReplayMoveFileHelper::SanitizeNames(DemoPath)
```

<a id="sym-1496198"></a>

## SaveGameReplay::FSaveGameReplayMoveFileHelper::ImportReplayFiles

Source/Runtime/NetworkReplayStreaming/SaveGameNetworkReplayStreaming/Private/SaveGameNetworkReplayStreaming.cpp, строка 324 · function

```
void SaveGameReplay::FSaveGameReplayMoveFileHelper::ImportReplayFiles(const TArray<FString> & Params)
```

AST · строки 324–330

```
326 Вызывает RunCommand(Params, [](const TSharedPtr<INetworkReplayStreamer>& Streamer, const FString& DemoPath, const int32 UserIndex) { FSaveGameReplayMoveFileHelper::MoveFilesFromTemp(DemoPath, UserIndex); })
```

<a id="sym-1496199"></a>

## SaveGameReplay::FSaveGameReplayMoveFileHelper::ImportReplayFiles::__anon22859ec60202

Source/Runtime/NetworkReplayStreaming/SaveGameNetworkReplayStreaming/Private/SaveGameNetworkReplayStreaming.cpp, строка 327 · function

```
SaveGameReplay::FSaveGameReplayMoveFileHelper::ImportReplayFiles::__anon22859ec60202(const TSharedPtr<INetworkReplayStreamer>& Streamer, const FString& DemoPath, const int32 UserIndex)
```

Лямбда AST · строки 327–329

```
326 Захват лямбды — []
328 Вызывает FSaveGameReplayMoveFileHelper::MoveFilesFromTemp(DemoPath, UserIndex)
```

<a id="sym-1496200"></a>

## SaveGameReplay::FSaveGameReplayMoveFileHelper::ExportReplayFiles

Source/Runtime/NetworkReplayStreaming/SaveGameNetworkReplayStreaming/Private/SaveGameNetworkReplayStreaming.cpp, строка 332 · function

```
void SaveGameReplay::FSaveGameReplayMoveFileHelper::ExportReplayFiles(const TArray<FString> & Params)
```

AST · строки 332–338

```
334 Вызывает RunCommand(Params, [](const TSharedPtr<INetworkReplayStreamer>& Streamer, const FString& DemoPath, const int32 UserIndex) { FSaveGameReplayMoveFileHelper::MoveFilesToTemp(Streamer, DemoPath, UserIndex); })
```

<a id="sym-1496201"></a>

## SaveGameReplay::FSaveGameReplayMoveFileHelper::ExportReplayFiles::__anon22859ec60302

Source/Runtime/NetworkReplayStreaming/SaveGameNetworkReplayStreaming/Private/SaveGameNetworkReplayStreaming.cpp, строка 335 · function

```
SaveGameReplay::FSaveGameReplayMoveFileHelper::ExportReplayFiles::__anon22859ec60302(const TSharedPtr<INetworkReplayStreamer>& Streamer, const FString& DemoPath, const int32 UserIndex)
```

Лямбда AST · строки 335–337

```
334 Захват лямбды — []
336 Вызывает FSaveGameReplayMoveFileHelper::MoveFilesToTemp(Streamer, DemoPath, UserIndex)
```

<a id="sym-1496202"></a>

## SaveGameReplay::FSaveGameReplayMoveFileHelper::SanitizeNames

Source/Runtime/NetworkReplayStreaming/SaveGameNetworkReplayStreaming/Private/SaveGameNetworkReplayStreaming.cpp, строка 340 · function

```
void SaveGameReplay::FSaveGameReplayMoveFileHelper::SanitizeNames(const FString & DemoPath)
```

AST · строки 340–363

```
342 Объявляет — IFileManager& FileManager = IFileManager::Get();
344 Объявляет — const FString LocalFileExt = FNetworkReplayStreaming::GetReplayFileExtension();
345 Объявляет — const FString WildCard(FPaths::Combine(DemoPath, FString::Printf(TEXT("*%s%s"), *SaveReplayExt, *LocalFileExt)));
346 Объявляет — TArray<FString> FoundFiles;
348 Вызывает FileManager.FindFiles(FoundFiles, *WildCard, /*bFiles=*/true, /*bDirectories=*/false)
350 Перебор — for (const FString& CurrentName : FoundFiles)
352   Вызывает UE_LOGF(LogSaveGameReplay, Log, "FSaveGameReplayMoveFileHelper::SanitizeNames - Handling %ls", *CurrentName)
354   Объявляет — FString NewName(CurrentName);
355   Вызывает NewName.RemoveFromEnd(LocalFileExt)
356   Вызывает MakeUniqueReplayName(NewName)
358   Если (!FileManager.Move(*FPaths::Combine(DemoPath, NewName), *FPaths::Combine(DemoPath, CurrentName)))
360     Вызывает UE_LOGF(LogSaveGameReplay, Warning, "FSaveGameReplayMoveFileHelper::SanitizeNames - Failed to sanitize %ls", *CurrentName)
```

<a id="sym-1496203"></a>

## SaveGameReplay::FSaveGameReplayMoveFileHelper::MakeUniqueReplayName

Source/Runtime/NetworkReplayStreaming/SaveGameNetworkReplayStreaming/Private/SaveGameNetworkReplayStreaming.cpp, строка 365 · function

```
void SaveGameReplay::FSaveGameReplayMoveFileHelper::MakeUniqueReplayName(FString & Name)
```

AST · строки 365–383

```
367 Объявляет — IFileManager& FileManager = IFileManager::Get();
371 Вызывает Name.RemoveFromEnd(SaveReplayExt)
373 Объявляет — const FString LocalFileExt = FNetworkReplayStreaming::GetReplayFileExtension();
375 Объявляет — int32 Index = 1;
376 Объявляет — FString UseName = FString::Printf(TEXT("%s%s"), *Name, *LocalFileExt);
377 Цикл с условием — while (FileManager.FileExists(*UseName))
379   Записывает в UseName значение FString::Printf(TEXT("%s - %d%s"), *Name, ++Index, *LocalFileExt)
382 Записывает в Name значение MoveTemp(UseName)
```

<a id="sym-1496204"></a>

## SaveGameReplay::FSaveGameReplayMoveFileHelper::MoveFilesInternal

Source/Runtime/NetworkReplayStreaming/SaveGameNetworkReplayStreaming/Private/SaveGameNetworkReplayStreaming.cpp, строка 385 · function

```
void SaveGameReplay::FSaveGameReplayMoveFileHelper::MoveFilesInternal(const TSharedPtr<FMoveContext> & Context)
```

AST · строки 385–388

```
387 Вызывает Context->Streamer->EnumerateStreams(FNetworkReplayVersion(), Context->UserIndex, FString(), TArray<FString>(), FEnumerateStreamsCallback::CreateStatic(FSaveGameReplayMoveFileHelper::OnEnumerateStreamsComplete, Context))
```

<a id="sym-1496205"></a>

## SaveGameReplay::FSaveGameReplayMoveFileHelper::MoveFilesInternal_PostEnumerate

Source/Runtime/NetworkReplayStreaming/SaveGameNetworkReplayStreaming/Private/SaveGameNetworkReplayStreaming.cpp, строка 390 · function

```
void SaveGameReplay::FSaveGameReplayMoveFileHelper::MoveFilesInternal_PostEnumerate(const TSharedPtr<FMoveContext> & Context)
```

AST · строки 390–393

```
392 Вызывает Context->Streamer->EnumerateRecentStreams(FNetworkReplayVersion(), Context->UserIndex, FEnumerateStreamsCallback::CreateStatic(FSaveGameReplayMoveFileHelper::OnEnumerateRecentStreamsComplete, Context))
```

<a id="sym-1496206"></a>

## SaveGameReplay::FSaveGameReplayMoveFileHelper::CopyFile

Source/Runtime/NetworkReplayStreaming/SaveGameNetworkReplayStreaming/Private/SaveGameNetworkReplayStreaming.cpp, строка 395 · function

```
void SaveGameReplay::FSaveGameReplayMoveFileHelper::CopyFile(const TSharedPtr<FMoveContext> & Context,const FString & BaseFileName)
```

AST · строки 395–410

```
397 Объявляет — const FString LocalFileExt = FNetworkReplayStreaming::GetReplayFileExtension();
398 Объявляет — const FString SourceFileName = FPaths::Combine(Context->SourceDirectory, BaseFileName) + LocalFileExt;
400 Объявляет — FString DestinationFileName = FPaths::Combine(Context->DestinationDirectory, BaseFileName);
401 Вызывает MakeUniqueReplayName(DestinationFileName)
403 Объявляет — const uint32 Result = IFileManager::Get().Copy(*DestinationFileName, *SourceFileName);
404 Если (0 != Result)
406   Вызывает UE_LOGF(LogSaveGameReplay, Warning, "FSaveGameReplayMoveFileHelper::CopyFile: Failed - from '%ls' to '%ls' error = %lu", *SourceFileName, *DestinationFileName, Result)
409 Вызывает UE_LOGF(LogSaveGameReplay, Log, "FSaveGameReplayMoveFileHelper::CopyFile - from '%ls' to '%ls': Result = %d", *SourceFileName, *DestinationFileName, Result)
```

<a id="sym-1496207"></a>

## SaveGameReplay::FSaveGameReplayMoveFileHelper::SaveFile

Source/Runtime/NetworkReplayStreaming/SaveGameNetworkReplayStreaming/Private/SaveGameNetworkReplayStreaming.cpp, строка 412 · function

```
void SaveGameReplay::FSaveGameReplayMoveFileHelper::SaveFile(const TSharedPtr<FMoveContext> & Context,const FString & SaveGameName,ISaveGameSystem * SaveGameSystem)
```

AST с фрагментами · строки 412–431

```
414 Объявляет — TArray<uint8> SaveData;
415 Если (!SaveGameSystem->LoadGame(false, *SaveGameName, Context->UserIndex, SaveData))
417   Вызывает UE_LOGF(LogSaveGameReplay, Warning, "FSaveGameReplayMoveFileHelper::SaveFile: Failed to load save game %ls", *SaveGameName)
421 Объявляет — FString DestinationFileName = FPaths::Combine(Context->DestinationDirectory, SaveGameName);
422 Вызывает MakeUniqueReplayName(DestinationFileName)
424 Объявляет — TUniquePtr<FArchive> FileAR(IFileManager::Get().CreateFileWriter(*DestinationFileName));
425 Вызывает FileAR->Serialize(SaveData.GetData(), SaveData.Num())
427 Если (FileAR->IsError())
429   Вызывает UE_LOGF(LogSaveGameReplay, Warning, "FSaveGameReplayMoveFileHelper::SaveFile: Failed to save game %ls to %ls", *SaveGameName, *DestinationFileName)
```

<a id="sym-1496208"></a>

## SaveGameReplay::FSaveGameReplayMoveFileHelper::OnEnumerateStreamsComplete

Source/Runtime/NetworkReplayStreaming/SaveGameNetworkReplayStreaming/Private/SaveGameNetworkReplayStreaming.cpp, строка 433 · function

```
void SaveGameReplay::FSaveGameReplayMoveFileHelper::OnEnumerateStreamsComplete(const FEnumerateStreamsResult & Result,const TSharedPtr<FMoveContext> Context)
```

AST · строки 433–488

```
435 Объявляет — const FCoreTexts& CoreTexts = FCoreTexts::Get();
437 Вызывает UE_LOGF(LogSaveGameReplay, Log, "FSaveGameReplayMoveFileHelper::OnEnumerateStreamsComplete: Success=%ls NumFiles=%d", *(Result.WasSuccessful() ? CoreTexts.True : CoreTexts.False).ToString(), Result.FoundStreams.Num())
439 Если (Result.WasSuccessful())
441   Если (Result.FoundStreams.Num() > 0)
443     Если (IsSaveGameFileName(Result.FoundStreams[0].Name))
445       Если (ISaveGameSystem* SaveGameSystem = IPlatformFeaturesModule::Get().GetSaveGameSystem())
447         Перебор — for (const FNetworkReplayStreamInfo& StreamInfo : Result.FoundStreams)
449           Вызывает SaveFile(Context, StreamInfo.Name, SaveGameSystem)
452       Иначе
454         Вызывает UE_LOGF(LogSaveGameReplay, Warning, "FSaveGameReplayMoveFileHelper::OnEnumerateRecentStreamsComplete: Unable to get SaveGameSystem")
457     Иначе
459       Вызывает Async(EAsyncExecution::TaskGraph, [Result, Context]() { for (const FNetworkReplayStreamInfo& StreamInfo : Result.FoundStreams) { CopyFile(Context, StreamInfo.Name); } }, [Context]() { UE_LOGF(LogSaveGameReplay, Log, "FSaveGameReplayMoveFileHelper::OnEnumerateStreamsComplete: Async copy complete."); AsyncTask(ENamedThreads::GameThread, [Context]() { MoveFilesInternal_PostEnumerate(Context); }); })
478       Завершает вызов без значения
482 Иначе
484   Вызывает UE_LOGF(LogSaveGameReplay, Warning, "FSaveGameReplayMoveFileHelper::OnEnumerateRecentStreamsComplete: Enumerate failed")
487 Вызывает MoveFilesInternal_PostEnumerate(Context)
```

<a id="sym-1496209"></a>

## SaveGameReplay::FSaveGameReplayMoveFileHelper::OnEnumerateStreamsComplete::__anon22859ec60402

Source/Runtime/NetworkReplayStreaming/SaveGameNetworkReplayStreaming/Private/SaveGameNetworkReplayStreaming.cpp, строка 461 · function

```
SaveGameReplay::FSaveGameReplayMoveFileHelper::OnEnumerateStreamsComplete::__anon22859ec60402()
```

Лямбда AST · строки 461–466

```
460 Захват лямбды — [Result, Context]
462 Перебор — for (const FNetworkReplayStreamInfo& StreamInfo : Result.FoundStreams)
464   Вызывает CopyFile(Context, StreamInfo.Name)
```

<a id="sym-1496210"></a>

## SaveGameReplay::FSaveGameReplayMoveFileHelper::OnEnumerateStreamsComplete::__anon22859ec60502

Source/Runtime/NetworkReplayStreaming/SaveGameNetworkReplayStreaming/Private/SaveGameNetworkReplayStreaming.cpp, строка 468 · function

```
SaveGameReplay::FSaveGameReplayMoveFileHelper::OnEnumerateStreamsComplete::__anon22859ec60502()
```

Лямбда AST · строки 468–476

```
467 Захват лямбды — [Context]
469 Вызывает UE_LOGF(LogSaveGameReplay, Log, "FSaveGameReplayMoveFileHelper::OnEnumerateStreamsComplete: Async copy complete.")
471 Вызывает AsyncTask(ENamedThreads::GameThread, [Context]() { MoveFilesInternal_PostEnumerate(Context); })
```

<a id="sym-1496211"></a>

## SaveGameReplay::FSaveGameReplayMoveFileHelper::OnEnumerateStreamsComplete::__anon22859ec60502::__anon22859ec60602

Source/Runtime/NetworkReplayStreaming/SaveGameNetworkReplayStreaming/Private/SaveGameNetworkReplayStreaming.cpp, строка 473 · function

```
SaveGameReplay::FSaveGameReplayMoveFileHelper::OnEnumerateStreamsComplete::__anon22859ec60502::__anon22859ec60602()
```

Лямбда AST · строки 473–475

```
472 Захват лямбды — [Context]
474 Вызывает MoveFilesInternal_PostEnumerate(Context)
```

<a id="sym-1496212"></a>

## SaveGameReplay::FSaveGameReplayMoveFileHelper::OnEnumerateRecentStreamsComplete

Source/Runtime/NetworkReplayStreaming/SaveGameNetworkReplayStreaming/Private/SaveGameNetworkReplayStreaming.cpp, строка 490 · function

```
void SaveGameReplay::FSaveGameReplayMoveFileHelper::OnEnumerateRecentStreamsComplete(const FEnumerateStreamsResult & Result,const TSharedPtr<FMoveContext> Context)
```

AST с фрагментами · строки 490–513

```
492 Если (Result.WasSuccessful())
494   Вызывает Async(EAsyncExecution::TaskGraph, [Result, Context]() { // Currently, the LocalFileStreamer doesn't support EnumerateRecentStreams // and the SaveGameStreamer will just return non-Saved replays. for (const FNetworkReplayStreamInfo& StreamInfo : Result.FoundStreams) { CopyFile(Context, StreamInfo.Name); } }, []() { UE_LOGF(LogSaveGameReplay, Log, "FSaveGameReplayMoveFileHelper::OnEnumerateRecentStreamsComplete: Async copy complete.") })
509 Иначе
511   Вызывает UE_LOGF(LogSaveGameReplay, Warning, "FSaveGameReplayMoveFileHelper::OnEnumerateRecentStreamsComplete: Enumerate failed")
```

<a id="sym-1496213"></a>

## SaveGameReplay::FSaveGameReplayMoveFileHelper::OnEnumerateRecentStreamsComplete::__anon22859ec60702

Source/Runtime/NetworkReplayStreaming/SaveGameNetworkReplayStreaming/Private/SaveGameNetworkReplayStreaming.cpp, строка 496 · function

```
SaveGameReplay::FSaveGameReplayMoveFileHelper::OnEnumerateRecentStreamsComplete::__anon22859ec60702()
```

Лямбда AST · строки 496–503

```
495 Захват лямбды — [Result, Context]
499 Перебор — for (const FNetworkReplayStreamInfo& StreamInfo : Result.FoundStreams)
501   Вызывает CopyFile(Context, StreamInfo.Name)
```

<a id="sym-1496214"></a>

## SaveGameReplay::FSaveGameReplayMoveFileHelper::OnEnumerateRecentStreamsComplete::__anon22859ec60802

Source/Runtime/NetworkReplayStreaming/SaveGameNetworkReplayStreaming/Private/SaveGameNetworkReplayStreaming.cpp, строка 505 · function

```
SaveGameReplay::FSaveGameReplayMoveFileHelper::OnEnumerateRecentStreamsComplete::__anon22859ec60802()
```

Лямбда AST с фрагментами · строки 505–507

```
504 Захват лямбды — []
506 Вызывает UE_LOGF(LogSaveGameReplay, Log, "FSaveGameReplayMoveFileHelper::OnEnumerateRecentStreamsComplete: Async copy complete.")
```

<a id="sym-1496215"></a>

## SaveGameReplay::FSaveGameReplayMoveFileHelper::GetTempDemoDirectory

Source/Runtime/NetworkReplayStreaming/SaveGameNetworkReplayStreaming/Private/SaveGameNetworkReplayStreaming.cpp, строка 515 · function

```
FString & SaveGameReplay::FSaveGameReplayMoveFileHelper::GetTempDemoDirectory()
```

Границы Ctags · строки 515–519

```
517 Объявляет — static FString TempDemoDir = FPaths::Combine(FPaths::ProjectLogDir(), TEXT("Demos/"));
518 Возвращает TempDemoDir
```

<a id="sym-1496216"></a>

## SaveGameReplay::FSaveGameReplayMoveFileHelper::MoveFilesLocalInternal

Source/Runtime/NetworkReplayStreaming/SaveGameNetworkReplayStreaming/Private/SaveGameNetworkReplayStreaming.cpp, строка 521 · function

```
void SaveGameReplay::FSaveGameReplayMoveFileHelper::MoveFilesLocalInternal(const TSharedPtr<FMoveContext> & MoveContext)
```

AST · строки 521–541

```
523 Объявляет — const FString LocalFileExt = FNetworkReplayStreaming::GetReplayFileExtension();
525 Объявляет — TArray<FString> ReplayFiles;
526 Вызывает IFileManager::Get().FindFiles(ReplayFiles, *MoveContext->SourceDirectory, *LocalFileExt)
528 Перебор — for (FString& ReplayFileName : ReplayFiles)
530   Вызывает ReplayFileName.RemoveFromEnd(LocalFileExt)
532   Ветка препроцессора — #if PLATFORM_MOVE_REQUIRES_LOWERCASE
533     Если (ReplayFileName.Compare(ReplayFileName.ToLower(), ESearchCase::CaseSensitive) != 0)
535       Вызывает UE_LOGF(LogSaveGameReplay, Warning, "FSaveGameReplayMoveFileHelper::MoveFilesLocalInternal - Replay file %ls is not lowercase, import will fail.", *ReplayFileName)
539   Вызывает CopyFile(MoveContext, ReplayFileName)
```

<a id="sym-1496217"></a>

## SaveGameReplay::FSaveGameReplayMoveFileHelper::MoveFiles

Source/Runtime/NetworkReplayStreaming/SaveGameNetworkReplayStreaming/Private/SaveGameNetworkReplayStreaming.cpp, строка 545 · function

```
void SaveGameReplay::FSaveGameReplayMoveFileHelper::MoveFiles(const TSharedPtr<INetworkReplayStreamer> & Streamer,const FString & DestinationDirectory,const FString & SourceDirectory,const int32 UserIndex)
```

AST · строки 545–550

```
547 Вызывает UE_LOGF(LogSaveGameReplay, Log, "FSaveGameReplayMoveFileHelper::MoveFiles: Moving files from %ls to %ls", *FPaths::ConvertRelativePathToFull(SourceDirectory), *FPaths::ConvertRelativePathToFull(DestinationDirectory))
549 Вызывает MoveFilesInternal(MakeShareable(new FMoveContext(Streamer, SourceDirectory, DestinationDirectory, UserIndex)))
```

<a id="sym-1496218"></a>

## SaveGameReplay::FSaveGameReplayMoveFileHelper::MoveFilesToTemp

Source/Runtime/NetworkReplayStreaming/SaveGameNetworkReplayStreaming/Private/SaveGameNetworkReplayStreaming.cpp, строка 552 · function

```
void SaveGameReplay::FSaveGameReplayMoveFileHelper::MoveFilesToTemp(const TSharedPtr<INetworkReplayStreamer> & Streamer,const FString & SourceDirectory,const int32 UserIndex)
```

AST · строки 552–555

```
554 Вызывает MoveFiles(Streamer, GetTempDemoDirectory(), SourceDirectory, UserIndex)
```

<a id="sym-1496219"></a>

## SaveGameReplay::FSaveGameReplayMoveFileHelper::MoveFilesFromTemp

Source/Runtime/NetworkReplayStreaming/SaveGameNetworkReplayStreaming/Private/SaveGameNetworkReplayStreaming.cpp, строка 557 · function

```
void SaveGameReplay::FSaveGameReplayMoveFileHelper::MoveFilesFromTemp(const FString & DestinationDirectory,const int32 UserIndex)
```

AST с фрагментами · строки 557–570

```
559 Объявляет — TSharedPtr<FMoveContext> MoveContext(MakeShareable(new FMoveContext(nullptr, GetTempDemoDirectory(), DestinationDirectory, UserIndex)));
561 Вызывает Async(EAsyncExecution::TaskGraph, [MoveContext]() { MoveFilesLocalInternal(MoveContext); }, []() { UE_LOGF(LogSaveGameReplay, Log, "FSaveGameReplayMoveFileHelper::MoveFilesFromTemp: Async copy complete.") })
```

<a id="sym-1496220"></a>

## SaveGameReplay::FSaveGameReplayMoveFileHelper::MoveFilesFromTemp::__anon22859ec60902

Source/Runtime/NetworkReplayStreaming/SaveGameNetworkReplayStreaming/Private/SaveGameNetworkReplayStreaming.cpp, строка 563 · function

```
SaveGameReplay::FSaveGameReplayMoveFileHelper::MoveFilesFromTemp::__anon22859ec60902()
```

Лямбда AST · строки 563–565

```
562 Захват лямбды — [MoveContext]
564 Вызывает MoveFilesLocalInternal(MoveContext)
```

<a id="sym-1496221"></a>

## SaveGameReplay::FSaveGameReplayMoveFileHelper::MoveFilesFromTemp::__anon22859ec60a02

Source/Runtime/NetworkReplayStreaming/SaveGameNetworkReplayStreaming/Private/SaveGameNetworkReplayStreaming.cpp, строка 567 · function

```
SaveGameReplay::FSaveGameReplayMoveFileHelper::MoveFilesFromTemp::__anon22859ec60a02()
```

Лямбда AST с фрагментами · строки 567–569

```
566 Захват лямбды — []
568 Вызывает UE_LOGF(LogSaveGameReplay, Log, "FSaveGameReplayMoveFileHelper::MoveFilesFromTemp: Async copy complete.")
```

<a id="sym-1496222"></a>

## SaveGameReplay::FScopedBindExtendedSaveDelegate::FScopedBindExtendedSaveDelegate

Source/Runtime/NetworkReplayStreaming/SaveGameNetworkReplayStreaming/Private/SaveGameNetworkReplayStreaming.cpp, строка 601 · function

```
SaveGameReplay::FScopedBindExtendedSaveDelegate::FScopedBindExtendedSaveDelegate(FDelegateFunction Func)
```

AST · строки 601–613

```
601 Инициализирует — : Function(Func)
604 Объявляет — FExtendedSaveGameInfoDelegate& ExtendedSaveGameInfoDelegate = FGameDelegates::Get().GetExtendedSaveGameInfoDelegate();
606 Если (ExtendedSaveGameInfoDelegate.IsBound())
608   Записывает в OldDelegate значение ExtendedSaveGameInfoDelegate
611 Вызывает ExtendedSaveGameInfoDelegate.BindRaw(this, &FScopedBindExtendedSaveDelegate::Execute)
612 Записывает в Handle значение ExtendedSaveGameInfoDelegate.GetHandle()
```

<a id="sym-1496223"></a>

## SaveGameReplay::FScopedBindExtendedSaveDelegate::~FScopedBindExtendedSaveDelegate

Source/Runtime/NetworkReplayStreaming/SaveGameNetworkReplayStreaming/Private/SaveGameNetworkReplayStreaming.cpp, строка 615 · function

```
SaveGameReplay::FScopedBindExtendedSaveDelegate::~FScopedBindExtendedSaveDelegate()
```

AST · строки 615–628

```
617 Объявляет — FExtendedSaveGameInfoDelegate& ExtendedSaveGameInfoDelegate = FGameDelegates::Get().GetExtendedSaveGameInfoDelegate();
619 Если (ensureMsgf(Handle == ExtendedSaveGameInfoDelegate.GetHandle(), TEXT("FScopedBindExtendedSaveDelegate: Delegate binding was changed within scope lifecycle.")) && OldDelegate.IsSet() && OldDelegate->IsBound())
622   Записывает в ExtendedSaveGameInfoDelegate значение OldDelegate.GetValue()
624 Иначе
626   Вызывает ExtendedSaveGameInfoDelegate.Unbind()
```

<a id="sym-1496224"></a>

## SaveGameReplay::FScopedBindExtendedSaveDelegate::Execute

Source/Runtime/NetworkReplayStreaming/SaveGameNetworkReplayStreaming/Private/SaveGameNetworkReplayStreaming.cpp, строка 630 · function

```
void SaveGameReplay::FScopedBindExtendedSaveDelegate::Execute(const TCHAR * FileName,EGameDelegates_SaveGame Option,FString & OptionValue)
```

AST · строки 630–636

```
632 Если (!Function(FileName, Option, OptionValue) && OldDelegate.IsSet())
634   Вызывает OldDelegate->ExecuteIfBound(FileName, Option, OptionValue)
```

<a id="sym-1496225"></a>

## SaveGameReplay::FScopedBindExtendedSaveDelegate::FScopedBindExtendedSaveDelegate

Source/Runtime/NetworkReplayStreaming/SaveGameNetworkReplayStreaming/Private/SaveGameNetworkReplayStreaming.cpp, строка 640 · prototype

```
SaveGameReplay::FScopedBindExtendedSaveDelegate::FScopedBindExtendedSaveDelegate(const FScopedBindExtendedSaveDelegate &)
```

Явное объявление · строки 640–640

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1496226"></a>

## SaveGameReplay::FScopedBindExtendedSaveDelegate::FScopedBindExtendedSaveDelegate

Source/Runtime/NetworkReplayStreaming/SaveGameNetworkReplayStreaming/Private/SaveGameNetworkReplayStreaming.cpp, строка 641 · prototype

```
SaveGameReplay::FScopedBindExtendedSaveDelegate::FScopedBindExtendedSaveDelegate(FScopedBindExtendedSaveDelegate &&)
```

Явное объявление · строки 641–641

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1496227"></a>

## FConstConsoleVars::GetMaxNumReplaySlots

Source/Runtime/NetworkReplayStreaming/SaveGameNetworkReplayStreaming/Private/SaveGameNetworkReplayStreaming.cpp, строка 657 · function

```
const int32 FConstConsoleVars::GetMaxNumReplaySlots()
```

AST · строки 657–660

```
659 Возвращает MaxNumReplaySlots
```

<a id="sym-1496228"></a>

## PopulateStreamingResultFromSaveExistsResult

Source/Runtime/NetworkReplayStreaming/SaveGameNetworkReplayStreaming/Private/SaveGameNetworkReplayStreaming.cpp, строка 671 · function

```
void PopulateStreamingResultFromSaveExistsResult(const ISaveGameSystem::ESaveExistsResult SaveExistsResult,FStreamingResultBase & StreamingResult)
```

AST · строки 671–691

```
673 Операция — using ESaveExistsResult = ISaveGameSystem::ESaveExistsResult;
675 Если (ESaveExistsResult::Corrupt == SaveExistsResult)
677   Записывает в StreamingResult.Result значение EStreamingOperationResult::ReplayCorrupt
679 Иначе
679   Если (ESaveExistsResult::DoesNotExist == SaveExistsResult)
681     Записывает в StreamingResult.Result значение EStreamingOperationResult::ReplayNotFound
683   Иначе
683     Если (ESaveExistsResult::OK == SaveExistsResult)
685       Записывает в StreamingResult.Result значение EStreamingOperationResult::Success
687     Иначе
689       Записывает в StreamingResult.Result значение EStreamingOperationResult::Unspecified
```

<a id="sym-1496229"></a>

## FSaveGameNetworkReplayStreamer::FSaveGameNetworkReplayStreamer

Source/Runtime/NetworkReplayStreaming/SaveGameNetworkReplayStreaming/Private/SaveGameNetworkReplayStreaming.cpp, строка 693 · function

```
FSaveGameNetworkReplayStreamer::FSaveGameNetworkReplayStreamer()
```

AST · строки 693–697

```
693 Инициализирует — : FLocalFileNetworkReplayStreamer(GetDefaultDemoSavePath()), PlaybackReplayName(GetDefaultPlaybackName())
696 Пустое тело функции.
```

<a id="sym-1496230"></a>

## FSaveGameNetworkReplayStreamer::FSaveGameNetworkReplayStreamer

Source/Runtime/NetworkReplayStreaming/SaveGameNetworkReplayStreaming/Private/SaveGameNetworkReplayStreaming.cpp, строка 699 · function

```
FSaveGameNetworkReplayStreamer::FSaveGameNetworkReplayStreamer(const FString & InDemoPath,const FString & InPlaybackReplayName)
```

AST · строки 699–703

```
699 Инициализирует — : FLocalFileNetworkReplayStreamer(InDemoPath), PlaybackReplayName(ensureMsgf(!InPlaybackReplayName.IsEmpty(), TEXT("FSaveGameNetworkReplayStreamer: InPlaybackReplayName was empty, using default.")) ? InPlaybackReplayName : GetDefaultPlaybackName())
702 Пустое тело функции.
```

<a id="sym-1496231"></a>

## FSaveGameNetworkReplayStreamer::StartStreaming

Source/Runtime/NetworkReplayStreaming/SaveGameNetworkReplayStreaming/Private/SaveGameNetworkReplayStreaming.cpp, строка 705 · function

```
void FSaveGameNetworkReplayStreamer::StartStreaming(const FStartStreamingParameters & Params,const FStartStreamingCallback & Delegate)
```

AST · строки 705–721

```
708 Если (!IsSaveGameFileName(Params.CustomName))
710   Вызывает FLocalFileNetworkReplayStreamer::StartStreaming(Params, Delegate)
712 Иначе
712   Если (Params.UserIndices.Num() > 0)
714     Вызывает StartStreamingSaved(Params, Delegate)
716   Иначе
718     Вызывает UE_LOGF(LogSaveGameReplay, Warning, "FSaveGameNetworkReplayStreamer::StartStreaming - Invalid UserString")
719     Вызывает Delegate.ExecuteIfBound(FStartStreamingResult())
```

<a id="sym-1496232"></a>

## FSaveGameNetworkReplayStreamer::StartStreamingSaved

Source/Runtime/NetworkReplayStreaming/SaveGameNetworkReplayStreaming/Private/SaveGameNetworkReplayStreaming.cpp, строка 723 · function

```
void FSaveGameNetworkReplayStreamer::StartStreamingSaved(const FStartStreamingParameters & Params,const FStartStreamingCallback & Delegate)
```

AST · строки 723–754

```
726 Вызывает check(!Params.bRecord)
728 Операция — using TAsyncTypes = SaveGameReplay::TAsyncTypes<FStartStreamingResult>;
730 Объявляет — auto AsyncWork = [this, Params]() { auto SharedResult = TAsyncTypes::MakeSharedResult(); StartStreaming_Internal(Params, *SharedResult.Get()); return SharedResult; };
737 Объявляет — auto PostAsyncWork = [this, Params, Delegate](const FStartStreamingResult& Result) { if (Result.WasSuccessful()) { FStartStreamingParameters LocalParams = Params; LocalParams.CustomName = GetLocalPlaybackName(); LocalParams.FriendlyName = FString(); FLocalFileNetworkReplayStreamer::StartStreaming(LocalParams, Delegate); } else { Delegate.ExecuteIfBound(Result); } };
753 Вызывает SaveGameReplay::FAsyncTaskManager::Get().StartTask<FStartStreamingResult>(*this, TEXT("StartStreaming"), AsyncWork, PostAsyncWork)
```

<a id="sym-1496233"></a>

## FSaveGameNetworkReplayStreamer::StartStreamingSaved::__anon22859ec60b02

Source/Runtime/NetworkReplayStreaming/SaveGameNetworkReplayStreaming/Private/SaveGameNetworkReplayStreaming.cpp, строка 731 · function

```
FSaveGameNetworkReplayStreamer::StartStreamingSaved::__anon22859ec60b02()
```

Лямбда AST · строки 731–735

```
730 Захват лямбды — [this, Params]
732 Объявляет — auto SharedResult = TAsyncTypes::MakeSharedResult();
733 Вызывает StartStreaming_Internal(Params, *SharedResult.Get())
734 Возвращает SharedResult
```

<a id="sym-1496234"></a>

## FSaveGameNetworkReplayStreamer::StartStreamingSaved::__anon22859ec60c02

Source/Runtime/NetworkReplayStreaming/SaveGameNetworkReplayStreaming/Private/SaveGameNetworkReplayStreaming.cpp, строка 738 · function

```
FSaveGameNetworkReplayStreamer::StartStreamingSaved::__anon22859ec60c02(const FStartStreamingResult& Result)
```

Лямбда AST · строки 738–751

```
737 Захват лямбды — [this, Params, Delegate]
739 Если (Result.WasSuccessful())
741   Объявляет — FStartStreamingParameters LocalParams = Params;
742   Записывает в LocalParams.CustomName значение GetLocalPlaybackName()
743   Записывает в LocalParams.FriendlyName значение FString()
745   Вызывает FLocalFileNetworkReplayStreamer::StartStreaming(LocalParams, Delegate)
747 Иначе
749   Вызывает Delegate.ExecuteIfBound(Result)
```

<a id="sym-1496235"></a>

## FSaveGameNetworkReplayStreamer::StartStreaming_Internal

Source/Runtime/NetworkReplayStreaming/SaveGameNetworkReplayStreaming/Private/SaveGameNetworkReplayStreaming.cpp, строка 756 · function

```
void FSaveGameNetworkReplayStreamer::StartStreaming_Internal(const FStartStreamingParameters & Params,FStartStreamingResult & Result)
```

AST · строки 756–808

```
758 Операция — using ESaveExistsResult = ISaveGameSystem::ESaveExistsResult;
760 Записывает в Result.bRecording значение Params.bRecord
763 Объявляет — ISaveGameSystem* SaveGameSystem = IPlatformFeaturesModule::Get().GetSaveGameSystem();
764 Если (!ensureMsgf(SaveGameSystem, TEXT("FSaveGameNetworkReplayStreamer::StartStreaming: Unable to retrieve save game system")))
766   Завершает вызов без значения
769 Если (Params.bRecord)
771   Вызывает UE_LOGF(LogSaveGameReplay, Warning, "FSaveGameNetworkReplayStreamer::StartStreaming: Cannot record directly to a save game, use KeepReplay() instead.")
772   Завершает вызов без значения
775 Объявляет — const int32 UserIndex = Params.UserIndices.Num() > 0 ? Params.UserIndices[0] : INDEX_NONE;
778 Объявляет — const ESaveExistsResult SaveExistsResult = SaveGameSystem->DoesSaveGameExistWithResult(*Params.CustomName, UserIndex);
779 Если (SaveExistsResult != ESaveExistsResult::OK)
781   Вызывает PopulateStreamingResultFromSaveExistsResult(SaveExistsResult, Result)
782   Вызывает UE_LOGF(LogSaveGameReplay, Warning, "FSaveGameNetworkReplayStreamer::StartStreaming: Replay does not exist or is invalid.")
783   Завершает вызов без значения
787 Объявляет — TArray<uint8> ReplayData;
788 Если (!SaveGameSystem->LoadGame(/*bAttemptToUseUI=*/false, *Params.CustomName, UserIndex, ReplayData))
790   Вызывает UE_LOGF(LogSaveGameReplay, Warning, "FSaveGameNetworkReplayStreamer::StartStreaming: Failed to load replay data.")
791   Завершает вызов без значения
795 Объявляет — TSharedPtr<FArchive> CopyAr = CreateLocalFileWriterForOverwrite(GetFullPlaybackName());
796 Если (CopyAr.IsValid())
798   Вызывает CopyAr->Serialize(ReplayData.GetData(), ReplayData.Num())
801 Если (!CopyAr.IsValid() || CopyAr->IsError())
803   Вызывает UE_LOGF(LogSaveGameReplay, Warning, "FSaveGameNetworkReplayStreamer::StartStreaming: Failed to copy replay to local file.")
804   Завершает вызов без значения
807 Записывает в Result.Result значение EStreamingOperationResult::Success
```

<a id="sym-1496236"></a>

## FSaveGameNetworkReplayStreamer::DeleteFinishedStream

Source/Runtime/NetworkReplayStreaming/SaveGameNetworkReplayStreaming/Private/SaveGameNetworkReplayStreaming.cpp, строка 810 · function

```
void FSaveGameNetworkReplayStreamer::DeleteFinishedStream(const FString & ReplayName,const FDeleteFinishedStreamCallback & Delegate)
```

AST · строки 810–821

```
812 Если (!IsSaveGameFileName(ReplayName))
814   Вызывает FLocalFileNetworkReplayStreamer::DeleteFinishedStream(ReplayName, INDEX_NONE, Delegate)
816 Иначе
818   Вызывает UE_LOGF(LogSaveGameReplay, Warning, "FSaveGameNetworkReplayStreamer::DeleteFinishedStream - Invalid UserIndex.")
819   Вызывает Delegate.ExecuteIfBound(FDeleteFinishedStreamResult())
```

<a id="sym-1496237"></a>

## FSaveGameNetworkReplayStreamer::DeleteFinishedStream

Source/Runtime/NetworkReplayStreaming/SaveGameNetworkReplayStreaming/Private/SaveGameNetworkReplayStreaming.cpp, строка 823 · function

```
void FSaveGameNetworkReplayStreamer::DeleteFinishedStream(const FString & ReplayName,const int32 UserIndex,const FDeleteFinishedStreamCallback & Delegate)
```

AST · строки 823–839

```
826 Если (!IsSaveGameFileName(ReplayName))
828   Вызывает FLocalFileNetworkReplayStreamer::DeleteFinishedStream(ReplayName, UserIndex, Delegate)
830 Иначе
830   Если (UserIndex != INDEX_NONE)
832     Вызывает DeleteFinishedStreamSaved(ReplayName, UserIndex, Delegate)
834   Иначе
836     Вызывает UE_LOGF(LogSaveGameReplay, Warning, "FSaveGameNetworkReplayStreamer::DeleteFinishedStream - Invalid UserIndex.")
837     Вызывает Delegate.ExecuteIfBound(FDeleteFinishedStreamResult())
```

<a id="sym-1496238"></a>

## FSaveGameNetworkReplayStreamer::DeleteFinishedStreamSaved

Source/Runtime/NetworkReplayStreaming/SaveGameNetworkReplayStreaming/Private/SaveGameNetworkReplayStreaming.cpp, строка 841 · function

```
void FSaveGameNetworkReplayStreamer::DeleteFinishedStreamSaved(const FString & ReplayName,const int32 UserIndex,const FDeleteFinishedStreamCallback & Delegate) const
```

AST · строки 841–858

```
843 Операция — using TAsyncTypes = SaveGameReplay::TAsyncTypes<FDeleteFinishedStreamResult>;
845 Объявляет — auto AsyncWork = [this, ReplayName, UserIndex]() { auto SharedResult = TAsyncTypes::MakeSharedResult(); DeleteFinishedStream_Internal(ReplayName, UserIndex, *SharedResult.Get()); return SharedResult; };
852 Объявляет — auto PostAsyncWork = [Delegate](const FDeleteFinishedStreamResult& Result) { Delegate.ExecuteIfBound(Result); };
857 Вызывает SaveGameReplay::FAsyncTaskManager::Get().StartTask<FDeleteFinishedStreamResult>(*this, TEXT("DeleteFinishedStream"), AsyncWork, PostAsyncWork)
```

<a id="sym-1496239"></a>

## FSaveGameNetworkReplayStreamer::DeleteFinishedStreamSaved::__anon22859ec60d02

Source/Runtime/NetworkReplayStreaming/SaveGameNetworkReplayStreaming/Private/SaveGameNetworkReplayStreaming.cpp, строка 846 · function

```
FSaveGameNetworkReplayStreamer::DeleteFinishedStreamSaved::__anon22859ec60d02()
```

Лямбда AST · строки 846–850

```
845 Захват лямбды — [this, ReplayName, UserIndex]
847 Объявляет — auto SharedResult = TAsyncTypes::MakeSharedResult();
848 Вызывает DeleteFinishedStream_Internal(ReplayName, UserIndex, *SharedResult.Get())
849 Возвращает SharedResult
```

<a id="sym-1496240"></a>

## FSaveGameNetworkReplayStreamer::DeleteFinishedStreamSaved::__anon22859ec60e02

Source/Runtime/NetworkReplayStreaming/SaveGameNetworkReplayStreaming/Private/SaveGameNetworkReplayStreaming.cpp, строка 853 · function

```
FSaveGameNetworkReplayStreamer::DeleteFinishedStreamSaved::__anon22859ec60e02(const FDeleteFinishedStreamResult& Result)
```

Лямбда AST · строки 853–855

```
852 Захват лямбды — [Delegate]
854 Вызывает Delegate.ExecuteIfBound(Result)
```

<a id="sym-1496241"></a>

## FSaveGameNetworkReplayStreamer::DeleteFinishedStream_Internal

Source/Runtime/NetworkReplayStreaming/SaveGameNetworkReplayStreaming/Private/SaveGameNetworkReplayStreaming.cpp, строка 860 · function

```
void FSaveGameNetworkReplayStreamer::DeleteFinishedStream_Internal(const FString & InReplayName,const int32 UserIndex,FDeleteFinishedStreamResult & Result) const
```

AST · строки 860–909

```
862 Операция — using ESaveExistsResult = ISaveGameSystem::ESaveExistsResult;
864 Объявляет — ISaveGameSystem* SaveGameSystem = IPlatformFeaturesModule::Get().GetSaveGameSystem();
865 Если (!ensureMsgf(SaveGameSystem, TEXT("FSaveGameNetworkReplayStreamer::DeleteFinishedStream: Unable to retrieve save game systems")))
867   Завершает вызов без значения
870 Объявляет — FSaveGameSanitizedNames SanitizedNames;
871 Если (!StreamNameToSanitizedNames(InReplayName, SanitizedNames))
873   Завершает вызов без значения
876 Объявляет — const FString& ReplayMetaName = SanitizedNames.ReplayMetaName;
877 Объявляет — const FString& ReplayName = SanitizedNames.ReplayName;
880 Объявляет — const bool bIsMetaName = ReplayMetaName.Equals(InReplayName);
881 Объявляет — const bool bIsReplayName = ReplayName.Equals(InReplayName);
882 Если (!bIsMetaName && !bIsReplayName)
884   Вызывает UE_LOGF(LogSaveGameReplay, Warning, "FSaveGameNetworkReplayStreamer::DeleteFinishedStream: Invalid Replay name %ls", *InReplayName)
885   Записывает в Result.Result значение EStreamingOperationResult::ReplayNotFound
886   Завершает вызов без значения
889 Объявляет — bool bDeletedMeta = SaveGameSystem->DeleteGame(/*bAttemptToUseUI=*/false, *ReplayMetaName, UserIndex);
890 Объявляет — bool bDeletedReplay = SaveGameSystem->DeleteGame(/*bAttemptToUseUI=*/false, *ReplayName, UserIndex);
893 Если (!bDeletedMeta)
895   Записывает в bDeletedMeta значение (SaveGameSystem->DoesSaveGameExistWithResult(*ReplayMetaName, UserIndex) == ESaveExistsResult::DoesNotExist)
897 Если (!bDeletedReplay)
899   Записывает в bDeletedReplay значение (SaveGameSystem->DoesSaveGameExistWithResult(*ReplayName, UserIndex) == ESaveExistsResult::DoesNotExist)
902 Если (!bDeletedMeta || !bDeletedReplay)
904   Вызывает UE_LOGF(LogSaveGameReplay, Warning, "FSaveGameNetworkReplayStreamer::DeleteFinishedStream: Unable to delete replay or metadata %ls (meta deleted = %d, replay deleted = %d)", *InReplayName, bDeletedMeta, bDeletedReplay)
905   Завершает вызов без значения
908 Записывает в Result.Result значение EStreamingOperationResult::Success
```

<a id="sym-1496242"></a>

## FSaveGameNetworkReplayStreamer::KeepReplay

Source/Runtime/NetworkReplayStreaming/SaveGameNetworkReplayStreaming/Private/SaveGameNetworkReplayStreaming.cpp, строка 911 · function

```
void FSaveGameNetworkReplayStreamer::KeepReplay(const FString & ReplayName,const bool bKeep,const FKeepReplayCallback & Delegate)
```

AST · строки 911–915

```
913 Вызывает UE_LOGF(LogSaveGameReplay, Warning, "FSaveGameNetworkReplayStreamer::KeepReplay - Invalid UserIndex.")
914 Вызывает Delegate.ExecuteIfBound(FKeepReplayResult())
```

<a id="sym-1496243"></a>

## FSaveGameNetworkReplayStreamer::KeepReplay

Source/Runtime/NetworkReplayStreaming/SaveGameNetworkReplayStreaming/Private/SaveGameNetworkReplayStreaming.cpp, строка 917 · function

```
void FSaveGameNetworkReplayStreamer::KeepReplay(const FString & ReplayName,const bool bKeep,const int32 UserIndex,const FKeepReplayCallback & Delegate)
```

Передаёт управление KeepReplaySaved с аргументами ReplayName, bKeep, UserIndex, Delegate. Сам вызов записан как отдельная инструкция.

AST · строки 917–920

```
919 Вызывает KeepReplaySaved(ReplayName, bKeep, UserIndex, Delegate)
```

<a id="sym-1496244"></a>

## FSaveGameNetworkReplayStreamer::KeepReplaySaved

Source/Runtime/NetworkReplayStreaming/SaveGameNetworkReplayStreaming/Private/SaveGameNetworkReplayStreaming.cpp, строка 922 · function

```
void FSaveGameNetworkReplayStreamer::KeepReplaySaved(const FString & ReplayName,const bool bKeep,const int32 UserIndex,const FKeepReplayCallback & Delegate)
```

AST · строки 922–950

```
924 Операция — using TAsyncTypes = SaveGameReplay::TAsyncTypes<FKeepReplayResult>;
925 Операция — using FScopedSaveGameDelegate = SaveGameReplay::FScopedBindExtendedSaveDelegate;
927 Если (UserIndex == INDEX_NONE)
929   Вызывает UE_LOGF(LogSaveGameReplay, Warning, "FSaveGameNetworkReplayStreamer::KeepReplay - Invalid UserIndex.")
930   Вызывает Delegate.ExecuteIfBound(FKeepReplayResult())
931   Завершает вызов без значения
934 Объявляет — auto AsyncWork = [this, ReplayName, bKeep, UserIndex]() { auto SharedResult = TAsyncTypes::MakeSharedResult(); KeepReplay_Internal(ReplayName, bKeep, UserIndex, *SharedResult.Get()); return SharedResult; };
941 Объявляет — TSharedPtr<FScopedSaveGameDelegate> ScopedBindExtendedSaveDelegate = MakeShareable<FScopedSaveGameDelegate>(new FScopedSaveGameDelegate(WrapGetSaveGameOption()));
942 Объявляет — auto PostAsyncWork = [Delegate, ScopedBindExtendedSaveDelegate](const FKeepReplayResult& Result) mutable { // Want to release the delegate before sending the result, in case another event is triggered. ScopedBindExtendedSaveDelegate.Reset(); Delegate.ExecuteIfBound(Result); };
949 Вызывает SaveGameReplay::FAsyncTaskManager::Get().StartTask<FKeepReplayResult>(*this, TEXT("KeepReplay"), AsyncWork, PostAsyncWork)
```

<a id="sym-1496245"></a>

## FSaveGameNetworkReplayStreamer::KeepReplaySaved::__anon22859ec60f02

Source/Runtime/NetworkReplayStreaming/SaveGameNetworkReplayStreaming/Private/SaveGameNetworkReplayStreaming.cpp, строка 935 · function

```
FSaveGameNetworkReplayStreamer::KeepReplaySaved::__anon22859ec60f02()
```

Лямбда AST · строки 935–939

```
934 Захват лямбды — [this, ReplayName, bKeep, UserIndex]
936 Объявляет — auto SharedResult = TAsyncTypes::MakeSharedResult();
937 Вызывает KeepReplay_Internal(ReplayName, bKeep, UserIndex, *SharedResult.Get())
938 Возвращает SharedResult
```

<a id="sym-1496246"></a>

## FSaveGameNetworkReplayStreamer::KeepReplaySaved::__anon22859ec61002

Source/Runtime/NetworkReplayStreaming/SaveGameNetworkReplayStreaming/Private/SaveGameNetworkReplayStreaming.cpp, строка 943 · function

```
FSaveGameNetworkReplayStreamer::KeepReplaySaved::__anon22859ec61002(const FKeepReplayResult& Result)
```

Лямбда AST · строки 943–947

```
942 Захват лямбды — [Delegate, ScopedBindExtendedSaveDelegate]
945 Вызывает ScopedBindExtendedSaveDelegate.Reset()
946 Вызывает Delegate.ExecuteIfBound(Result)
```

<a id="sym-1496247"></a>

## FSaveGameNetworkReplayStreamer::KeepReplay_Internal

Source/Runtime/NetworkReplayStreaming/SaveGameNetworkReplayStreaming/Private/SaveGameNetworkReplayStreaming.cpp, строка 952 · function

```
void FSaveGameNetworkReplayStreamer::KeepReplay_Internal(const FString & ReplayName,const bool bKeep,const int32 UserIndex,FKeepReplayResult & Result)
```

AST · строки 952–1105

```
954 Операция — using ESaveExistsResult = ISaveGameSystem::ESaveExistsResult;
956 Объявляет — ISaveGameSystem* SaveGameSystem = IPlatformFeaturesModule::Get().GetSaveGameSystem();
957 Если (!ensureMsgf(SaveGameSystem, TEXT("FSaveGameNetworkReplayStreamer::KeepReplay: Unable to retrieve save game systems")))
959   Завершает вызов без значения
962 Если (IsSaveGameFileName(ReplayName))
965   Вызывает UE_LOGF(LogSaveGameReplay, Warning, "FSaveGameNetworkReplayStreamer::KeepReplay: Requested to keep an already kept replay %ls", *ReplayName)
966   Завершает вызов без значения
972 Если (!bKeep)
974   Записывает в Result.Result значение EStreamingOperationResult::Success
975   Записывает в Result.NewReplayName значение ReplayName
976   Завершает вызов без значения
980 Объявляет — const FString FullDemoFileName = GetDemoFullFilename(ReplayName);
981 Если (!FPaths::FileExists(FullDemoFileName))
983   Вызывает UE_LOGF(LogSaveGameReplay, Warning, "FSaveGameNetworkReplayStreamer::KeepReplay: Requested replay does not exist %ls", *ReplayName)
984   Записывает в Result.Result значение EStreamingOperationResult::ReplayNotFound
985   Завершает вызов без значения
989 Объявляет — int32 SaveSlot = 0;
990 Объявляет — FSaveGameSanitizedNames SanitizedNames;
991 Объявляет — const int32 MaxNumReplays = FConstConsoleVars::GetMaxNumReplaySlots();
993 Цикл — for (; SaveSlot < MaxNumReplays; ++SaveSlot)
995   Вызывает ReplayIndexToSanitizedNames(SaveSlot, SanitizedNames)
997   Объявляет — const ESaveExistsResult ReplaySaveFileStatus = SaveGameSystem->DoesSaveGameExistWithResult(*SanitizedNames.ReplayName, UserIndex);
998   Объявляет — const ESaveExistsResult MetaSaveFileStatus = SaveGameSystem->DoesSaveGameExistWithResult(*SanitizedNames.ReplayMetaName, UserIndex);
1002   Если (ReplaySaveFileStatus != MetaSaveFileStatus)
1004     Вызывает UE_LOGF(LogSaveGameReplay, Warning, "FSaveGameNetworkReplayStreamer::KeepReplay: Mismatched save file statuses Index=%d ReplayStatus=%d MetaStatus=%d", SaveSlot, static_cast<int32>(ReplaySaveFileStatus), static_cast<int32>(MetaSaveFileStatus))
1005     Переходит к следующей итерации — continue;
1008   Иначе
1008     Если (ReplaySaveFileStatus == ESaveExistsResult::DoesNotExist)
1010       Выходит из ближайшего цикла или switch — break;
1014 Если (SaveSlot == MaxNumReplays)
1016   Вызывает UE_LOGF(LogSaveGameReplay, Warning, "FSaveGameNetworkReplayStreamer::KeepReplay: No available save slots remain %ls", *ReplayName)
1017   Записывает в Result.Result значение EStreamingOperationResult::NotEnoughSlots
1018   Записывает в Result.RequiredSpace значение MaxNumReplays
1019   Завершает вызов без значения
1025 Объявляет — const FString& ReplaySaveFileName = SanitizedNames.ReplayName;
1026 Объявляет — const FString& ReplayMetaSaveFileName = SanitizedNames.ReplayMetaName;
1030 Объявляет — TSharedPtr<FArchive> ReplayFileAr = CreateLocalFileReader(FullDemoFileName);
1031 Если (ReplayFileAr.IsValid() && ReplayFileAr->TotalSize() > 0)
1034   Объявляет — TArray<uint8> ReplayData;
1035   Вызывает ReplayData.SetNumUninitialized(IntCastChecked<int32>(ReplayFileAr->TotalSize()))
1036   Вызывает ReplayFileAr->Serialize(ReplayData.GetData(), ReplayData.Num())
1039   Объявляет — FSaveGameMetaData MetaData;
1040   Объявляет — FMemoryReader MetaDataReader(ReplayData);
1041   Если (ReadMetaDataFromLocalStream(MetaDataReader, MetaData))
1044     Записывает в MetaData.ReplayName значение ReplaySaveFileName
1047     Если (MetaData.ReplayInfo.Timestamp == FDateTime::MinValue())
1049       Записывает в MetaData.ReplayInfo.Timestamp значение IFileManager::Get().GetTimeStamp(*FullDemoFileName)
1052     Объявляет — TArray<uint8> MetaDataBytes;
1053     Объявляет — FMemoryWriter MetaDataWriter(MetaDataBytes);
1054     Если (SerializeMetaData(MetaDataWriter, MetaData))
1061       Объявляет — TSharedPtr<FSaveGameOptionInfo> OptionInfo = MakeShareable(new FSaveGameOptionInfo());
1062       Записывает в WeakOptionInfo значение OptionInfo
1064       Записывает в OptionInfo->bIsForRename значение false
1065       Записывает в OptionInfo->bIsSavingMetaData значение false
1066       Записывает в OptionInfo->ReplayFriendlyName значение MetaData.ReplayInfo.FriendlyName
1067       Записывает в OptionInfo->SaveDataSize значение ReplayData.Num()
1069       Если (SaveGameSystem->SaveGame(/*bAttemptToUseUI=*/false, *ReplaySaveFileName, UserIndex, ReplayData))
1072         Записывает в OptionInfo->bIsSavingMetaData значение true
1073         Записывает в OptionInfo->SaveDataSize значение MetaDataBytes.Num()
1075         Если (SaveGameSystem->SaveGame(/*bAttemptToUseUI=*/false, *ReplayMetaSaveFileName, UserIndex, MetaDataBytes))
1077           Записывает в Result.Result значение EStreamingOperationResult::Success
1078           Записывает в Result.NewReplayName значение ReplayMetaSaveFileName
1080         Иначе
1082           Вызывает UE_LOGF(LogSaveGameReplay, Warning, "FSaveGameNetworkReplayStreamer::KeepReplay: Failed to save replay meta data to slot %ls", *ReplayName)
1085       Иначе
1087         Вызывает UE_LOGF(LogSaveGameReplay, Warning, "FSaveGameNetworkReplayStreamer::KeepReplay: Failed to save replay to slot %ls", *ReplayName)
1090     Иначе
1092       Вызывает UE_LOGF(LogSaveGameReplay, Warning, "FSaveGameNetworkReplayStreamer::KeepReplay: Unable to generate meta data %ls", *ReplayName)
1095   Иначе
1097     Вызывает UE_LOGF(LogSaveGameReplay, Warning, "FSaveGameNetworkReplayStreamer::KeepReplay: Unable to grab meta data from replay %ls", *ReplayName)
1100 Иначе
1102   Вызывает UE_LOGF(LogSaveGameReplay, Warning, "FSaveGameNetworkReplayStreamer::KeepReplay: Unable to read StreamInfo")
```

<a id="sym-1496248"></a>

## FSaveGameNetworkReplayStreamer::RenameReplayFriendlyName

Source/Runtime/NetworkReplayStreaming/SaveGameNetworkReplayStreaming/Private/SaveGameNetworkReplayStreaming.cpp, строка 1107 · function

```
void FSaveGameNetworkReplayStreamer::RenameReplayFriendlyName(const FString & ReplayName,const FString & NewFriendlyName,const FRenameReplayCallback & Delegate)
```

AST · строки 1107–1118

```
1109 Если (!IsSaveGameFileName(ReplayName))
1111   Вызывает FLocalFileNetworkReplayStreamer::RenameReplayFriendlyName(ReplayName, NewFriendlyName, Delegate)
1113 Иначе
1115   Вызывает UE_LOGF(LogSaveGameReplay, Warning, "FSaveGameNetworkReplayStreamer::RenameReplayFriendlyName - Invalid UserIndex.")
1116   Вызывает Delegate.ExecuteIfBound(FRenameReplayResult())
```

<a id="sym-1496249"></a>

## FSaveGameNetworkReplayStreamer::RenameReplayFriendlyName

Source/Runtime/NetworkReplayStreaming/SaveGameNetworkReplayStreaming/Private/SaveGameNetworkReplayStreaming.cpp, строка 1120 · function

```
void FSaveGameNetworkReplayStreamer::RenameReplayFriendlyName(const FString & ReplayName,const FString & NewFriendlyName,const int32 UserIndex,const FRenameReplayCallback & Delegate)
```

AST · строки 1120–1135

```
1122 Если (!IsSaveGameFileName(ReplayName))
1124   Вызывает FLocalFileNetworkReplayStreamer::RenameReplayFriendlyName(ReplayName, NewFriendlyName, Delegate)
1126 Иначе
1126   Если (UserIndex != INDEX_NONE)
1128     Вызывает RenameReplayFriendlyNameSaved(ReplayName, NewFriendlyName, UserIndex, Delegate)
1130   Иначе
1132     Вызывает UE_LOGF(LogSaveGameReplay, Warning, "FSaveGameNetworkReplayStreamer::RenameReplayFriendlyName - Invalid UserIndex.")
1133     Вызывает Delegate.ExecuteIfBound(FRenameReplayResult())
```

<a id="sym-1496250"></a>

## FSaveGameNetworkReplayStreamer::RenameReplayFriendlyNameSaved

Source/Runtime/NetworkReplayStreaming/SaveGameNetworkReplayStreaming/Private/SaveGameNetworkReplayStreaming.cpp, строка 1137 · function

```
void FSaveGameNetworkReplayStreamer::RenameReplayFriendlyNameSaved(const FString & ReplayName,const FString & NewFriendlyName,const int32 UserIndex,const FRenameReplayCallback & Delegate) const
```

AST · строки 1137–1157

```
1139 Операция — using TAsyncTypes = SaveGameReplay::TAsyncTypes<FRenameReplayResult>;
1140 Операция — using FScopedSaveGameDelegate = SaveGameReplay::FScopedBindExtendedSaveDelegate;
1142 Объявляет — auto AsyncWork = [this, ReplayName, NewFriendlyName, UserIndex]() { auto SharedResult = TAsyncTypes::MakeSharedResult(); RenameReplayFriendlyName_Internal(ReplayName, NewFriendlyName, UserIndex, *SharedResult.Get()); return SharedResult; };
1149 Объявляет — TSharedPtr<FScopedSaveGameDelegate> ScopedBindExtendedSaveDelegate = MakeShareable<FScopedSaveGameDelegate>(new FScopedSaveGameDelegate(WrapGetSaveGameOption()));
1150 Объявляет — auto PostAsyncWork = [Delegate, ScopedBindExtendedSaveDelegate](const FRenameReplayResult& Result) mutable { ScopedBindExtendedSaveDelegate.Reset(); Delegate.ExecuteIfBound(Result); };
1156 Вызывает SaveGameReplay::FAsyncTaskManager::Get().StartTask<FRenameReplayResult>(*this, TEXT("RenameReplayFriendlyName"), AsyncWork, PostAsyncWork)
```

<a id="sym-1496251"></a>

## FSaveGameNetworkReplayStreamer::RenameReplayFriendlyNameSaved::__anon22859ec61102

Source/Runtime/NetworkReplayStreaming/SaveGameNetworkReplayStreaming/Private/SaveGameNetworkReplayStreaming.cpp, строка 1143 · function

```
FSaveGameNetworkReplayStreamer::RenameReplayFriendlyNameSaved::__anon22859ec61102()
```

Лямбда AST · строки 1143–1147

```
1142 Захват лямбды — [this, ReplayName, NewFriendlyName, UserIndex]
1144 Объявляет — auto SharedResult = TAsyncTypes::MakeSharedResult();
1145 Вызывает RenameReplayFriendlyName_Internal(ReplayName, NewFriendlyName, UserIndex, *SharedResult.Get())
1146 Возвращает SharedResult
```

<a id="sym-1496252"></a>

## FSaveGameNetworkReplayStreamer::RenameReplayFriendlyNameSaved::__anon22859ec61202

Source/Runtime/NetworkReplayStreaming/SaveGameNetworkReplayStreaming/Private/SaveGameNetworkReplayStreaming.cpp, строка 1151 · function

```
FSaveGameNetworkReplayStreamer::RenameReplayFriendlyNameSaved::__anon22859ec61202(const FRenameReplayResult& Result)
```

Лямбда AST · строки 1151–1154

```
1150 Захват лямбды — [Delegate, ScopedBindExtendedSaveDelegate]
1152 Вызывает ScopedBindExtendedSaveDelegate.Reset()
1153 Вызывает Delegate.ExecuteIfBound(Result)
```

<a id="sym-1496253"></a>

## FSaveGameNetworkReplayStreamer::RenameReplayFriendlyName_Internal

Source/Runtime/NetworkReplayStreaming/SaveGameNetworkReplayStreaming/Private/SaveGameNetworkReplayStreaming.cpp, строка 1159 · function

```
void FSaveGameNetworkReplayStreamer::RenameReplayFriendlyName_Internal(const FString & ReplayName,const FString & NewFriendlyName,const int32 UserIndex,FRenameReplayResult & Result) const
```

AST · строки 1159–1206

```
1161 Операция — using ESaveExistsResult = ISaveGameSystem::ESaveExistsResult;
1163 Объявляет — ISaveGameSystem* SaveGameSystem = IPlatformFeaturesModule::Get().GetSaveGameSystem();
1164 Если (!ensureMsgf(SaveGameSystem, TEXT("FSaveGameNetworkReplayStreamer::RenameReplayFriendlyNameSaved: Unable to retrieve save game systems")))
1166   Завершает вызов без значения
1169 Объявляет — FSaveGameSanitizedNames SanitizedNames;
1170 Если (!StreamNameToSanitizedNames(ReplayName, SanitizedNames))
1172   Завершает вызов без значения
1175 Объявляет — FSaveGameMetaData MetaData;
1176 Если (!ReadMetaDataFromSaveGame(*SaveGameSystem, SanitizedNames, UserIndex, MetaData, Result))
1178   Завершает вызов без значения
1181 Записывает в MetaData.ReplayInfo.FriendlyName значение NewFriendlyName
1183 Объявляет — TArray<uint8> MetaDataBytes;
1184 Объявляет — FMemoryWriter MetaDataWriter(MetaDataBytes);
1185 Если (!SerializeMetaData(MetaDataWriter, MetaData))
1187   Вызывает UE_LOGF(LogSaveGameReplay, Warning, "FSaveGameNetworkReplayStreamer::RenameReplayFriendlyNameSaved: Failed to write meta data %ls", *ReplayName)
1188   Завершает вызов без значения
1191 Объявляет — TSharedPtr<FSaveGameOptionInfo> OptionInfo = MakeShareable(new FSaveGameOptionInfo());
1192 Записывает в WeakOptionInfo значение OptionInfo
1194 Записывает в OptionInfo->bIsForRename значение true
1195 Записывает в OptionInfo->bIsSavingMetaData значение true
1196 Записывает в OptionInfo->SaveDataSize значение MetaDataBytes.Num()
1197 Записывает в OptionInfo->ReplayFriendlyName значение MetaData.ReplayInfo.FriendlyName
1199 Если (!SaveGameSystem->SaveGame(/*bAttemptToUseUI=*/ false, *SanitizedNames.ReplayMetaName, UserIndex, MetaDataBytes))
1201   Вызывает UE_LOGF(LogSaveGameReplay, Warning, "FSaveGameNetworkReplayStreamer::RenameReplayFriendlyNameSaved: Failed to save meta data %lss", *ReplayName)
1202   Завершает вызов без значения
1205 Записывает в Result.Result значение EStreamingOperationResult::Success
```

<a id="sym-1496254"></a>

## FSaveGameNetworkReplayStreamer::RenameReplay

Source/Runtime/NetworkReplayStreaming/SaveGameNetworkReplayStreaming/Private/SaveGameNetworkReplayStreaming.cpp, строка 1208 · function

```
void FSaveGameNetworkReplayStreamer::RenameReplay(const FString & ReplayName,const FString & NewName,const int32 UserIndex,const FRenameReplayCallback & Delegate)
```

Передаёт управление RenameReplaySaved с аргументами ReplayName, NewName, UserIndex, Delegate. Сам вызов записан как отдельная инструкция.

AST · строки 1208–1211

```
1210 Вызывает RenameReplaySaved(ReplayName, NewName, UserIndex, Delegate)
```

<a id="sym-1496255"></a>

## FSaveGameNetworkReplayStreamer::RenameReplay

Source/Runtime/NetworkReplayStreaming/SaveGameNetworkReplayStreaming/Private/SaveGameNetworkReplayStreaming.cpp, строка 1213 · function

```
void FSaveGameNetworkReplayStreamer::RenameReplay(const FString & ReplayName,const FString & NewName,const FRenameReplayCallback & Delegate)
```

Передаёт управление RenameReplaySaved с аргументами ReplayName, NewName, INDEX_NONE, Delegate. Сам вызов записан как отдельная инструкция.

AST · строки 1213–1216

```
1215 Вызывает RenameReplaySaved(ReplayName, NewName, INDEX_NONE, Delegate)
```

<a id="sym-1496256"></a>

## FSaveGameNetworkReplayStreamer::RenameReplaySaved

Source/Runtime/NetworkReplayStreaming/SaveGameNetworkReplayStreaming/Private/SaveGameNetworkReplayStreaming.cpp, строка 1218 · function

```
void FSaveGameNetworkReplayStreamer::RenameReplaySaved(const FString & ReplayName,const FString & NewName,const int32 UserIndex,const FRenameReplayCallback & Delegate)
```

AST · строки 1218–1224

```
1220 Вызывает UE_LOGF(LogSaveGameReplay, Warning, "FSaveGameNetworkReplayStreamer::RenameReplay: Is currently unsupported")
1221 Объявляет — FRenameReplayResult Result;
1222 Записывает в Result.Result значение EStreamingOperationResult::Unsupported
1223 Вызывает Delegate.ExecuteIfBound(Result)
```

<a id="sym-1496257"></a>

## FSaveGameNetworkReplayStreamer::EnumerateStreams

Source/Runtime/NetworkReplayStreaming/SaveGameNetworkReplayStreaming/Private/SaveGameNetworkReplayStreaming.cpp, строка 1226 · function

```
void FSaveGameNetworkReplayStreamer::EnumerateStreams(const FNetworkReplayVersion & ReplayVersion,const int32 UserIndex,const FString & MetaString,const TArray<FString> & ExtraParms,const FEnumerateStreamsCallback & Delegate)
```

AST · строки 1226–1250

```
1228 Операция — using TAsyncTypes = SaveGameReplay::TAsyncTypes<FEnumerateStreamsResult>;
1230 Если (UserIndex == INDEX_NONE)
1232   Вызывает UE_LOGF(LogSaveGameReplay, Warning, "FSaveGameNetworkReplayStreamer::EnumerateStreams - Invalid UserIndex.")
1233   Вызывает Delegate.ExecuteIfBound(FEnumerateStreamsResult())
1234   Завершает вызов без значения
1237 Объявляет — auto AsyncWork = [this, ReplayVersion, UserIndex, MetaString, ExtraParms]() { auto SharedResult = TAsyncTypes::MakeSharedResult(); EnumerateStreams_Internal(ReplayVersion, UserIndex, MetaString, ExtraParms, *SharedResult.Get()); return SharedResult; };
1244 Объявляет — auto PostAsyncWork = [Delegate](const FEnumerateStreamsResult& Result) { Delegate.ExecuteIfBound(Result); };
1249 Вызывает SaveGameReplay::FAsyncTaskManager::Get().StartTask<FEnumerateStreamsResult>(*this, TEXT("EnumerateStreams"), AsyncWork, PostAsyncWork)
```

<a id="sym-1496258"></a>

## FSaveGameNetworkReplayStreamer::EnumerateStreams::__anon22859ec61302

Source/Runtime/NetworkReplayStreaming/SaveGameNetworkReplayStreaming/Private/SaveGameNetworkReplayStreaming.cpp, строка 1238 · function

```
FSaveGameNetworkReplayStreamer::EnumerateStreams::__anon22859ec61302()
```

Лямбда AST · строки 1238–1242

```
1237 Захват лямбды — [this, ReplayVersion, UserIndex, MetaString, ExtraParms]
1239 Объявляет — auto SharedResult = TAsyncTypes::MakeSharedResult();
1240 Вызывает EnumerateStreams_Internal(ReplayVersion, UserIndex, MetaString, ExtraParms, *SharedResult.Get())
1241 Возвращает SharedResult
```

<a id="sym-1496259"></a>

## FSaveGameNetworkReplayStreamer::EnumerateStreams::__anon22859ec61402

Source/Runtime/NetworkReplayStreaming/SaveGameNetworkReplayStreaming/Private/SaveGameNetworkReplayStreaming.cpp, строка 1245 · function

```
FSaveGameNetworkReplayStreamer::EnumerateStreams::__anon22859ec61402(const FEnumerateStreamsResult& Result)
```

Лямбда AST · строки 1245–1247

```
1244 Захват лямбды — [Delegate]
1246 Вызывает Delegate.ExecuteIfBound(Result)
```

<a id="sym-1496260"></a>

## FSaveGameNetworkReplayStreamer::EnumerateStreams_Internal

Source/Runtime/NetworkReplayStreaming/SaveGameNetworkReplayStreaming/Private/SaveGameNetworkReplayStreaming.cpp, строка 1252 · function

```
void FSaveGameNetworkReplayStreamer::EnumerateStreams_Internal(const FNetworkReplayVersion & ReplayVersion,const int32 UserIndex,const FString & MetaString,const TArray<FString> & ExtraParms,FEnumerateStreamsResult & Result)
```

AST · строки 1252–1318

```
1254 Объявляет — ISaveGameSystem* SaveGameSystem = IPlatformFeaturesModule::Get().GetSaveGameSystem();
1255 Если (ensureMsgf(SaveGameSystem, TEXT("FSaveGameNetworkReplayStreamer::EnumerateStreams: Unable to retrieve save game systems")))
1257   Объявляет — const int32 MaxNumReplays = FConstConsoleVars::GetMaxNumReplaySlots();
1259   Записывает в Result.Result значение EStreamingOperationResult::Success
1260   Вызывает Result.FoundStreams.Reserve(MaxNumReplays)
1263   Объявляет — FStreamingResultBase SaveFileStatus;
1264   Объявляет — FStreamingResultBase MetaFileStatus;
1265   Объявляет — FSaveGameSanitizedNames SanitizedNames;
1267   Цикл — for (int32 i = 0; i < MaxNumReplays; ++i)
1269     Вызывает ReplayIndexToSanitizedNames(i, SanitizedNames)
1270     Объявляет — const FString& ReplaySaveFileName = SanitizedNames.ReplayName;
1271     Объявляет — const FString& ReplayMetaSaveFileName = SanitizedNames.ReplayMetaName;
1273     Объявляет — const auto ReplaySaveFileStatus = SaveGameSystem->DoesSaveGameExistWithResult(*ReplaySaveFileName, UserIndex);
1274     Объявляет — const auto ReplayMetaSaveFileStatus = SaveGameSystem->DoesSaveGameExistWithResult(*ReplayMetaSaveFileName, UserIndex);
1276     Вызывает PopulateStreamingResultFromSaveExistsResult(ReplaySaveFileStatus, SaveFileStatus)
1277     Вызывает PopulateStreamingResultFromSaveExistsResult(ReplayMetaSaveFileStatus, MetaFileStatus)
1279     Если (EStreamingOperationResult::ReplayCorrupt == SaveFileStatus.Result || EStreamingOperationResult::ReplayCorrupt == MetaFileStatus.Result)
1281       Вызывает UE_LOGF(LogSaveGameReplay, Warning, "FSaveGameNetworkReplayStreamer::EnumerateStreams: Found corrupted stream Index=%d", i)
1284       Вызывает Result.CorruptedStreams.Add(ReplaySaveFileName)
1285       Переходит к следующей итерации — continue;
1287     Иначе
1287       Если (SaveFileStatus.Result != MetaFileStatus.Result)
1289         Вызывает UE_LOGF(LogSaveGameReplay, Warning, "FSaveGameNetworkReplayStreamer::EnumerateStreams: Mismatched result Index=%d ReplayResult=%d MetaResult=%d", i, static_cast<int32>(SaveFileStatus.Result), static_cast<int32>(MetaFileStatus.Result))
1290         Переходит к следующей итерации — continue;
1293       Иначе
1293         Если (EStreamingOperationResult::ReplayNotFound == SaveFileStatus.Result)
1295           Переходит к следующей итерации — continue;
1298         Иначе
1298           Если (!SaveFileStatus.WasSuccessful())
1300             Вызывает UE_LOGF(LogSaveGameReplay, Log, "FSaveGameNetworkReplayStreamer::EnumerateStreams: Error reading save files Index=%d Status=%d", i, static_cast<int32>(SaveFileStatus.Result))
1301             Переходит к следующей итерации — continue;
1305     Объявляет — FSaveGameMetaData MetaData;
1306     Если (ReadMetaDataFromSaveGame(*SaveGameSystem, SanitizedNames, UserIndex, MetaData, MetaFileStatus))
1308       Объявляет — FNetworkReplayStreamInfo& StreamInfo = Result.FoundStreams.Emplace_GetRef();
1309       Вызывает PopulateStreamInfoFromMetaData(MetaData, StreamInfo)
1310       Записывает в StreamInfo.Name значение ReplaySaveFileName
1312     Иначе
1312       Если (EStreamingOperationResult::ReplayCorrupt == MetaFileStatus.Result)
1314         Вызывает Result.CorruptedStreams.Add(ReplaySaveFileName)
```

<a id="sym-1496261"></a>

## FSaveGameNetworkReplayStreamer::EnumerateRecentStreams

Source/Runtime/NetworkReplayStreaming/SaveGameNetworkReplayStreaming/Private/SaveGameNetworkReplayStreaming.cpp, строка 1320 · function

```
void FSaveGameNetworkReplayStreamer::EnumerateRecentStreams(const FNetworkReplayVersion & ReplayVersion,const int32 UserIndex,const FEnumerateStreamsCallback & Delegate)
```

AST · строки 1320–1323

```
1322 Вызывает FLocalFileNetworkReplayStreamer::EnumerateStreams(ReplayVersion, UserIndex, FString(), TArray<FString>(), Delegate)
```

<a id="sym-1496262"></a>

## FSaveGameNetworkReplayStreamer::EnumerateEvents

Source/Runtime/NetworkReplayStreaming/SaveGameNetworkReplayStreaming/Private/SaveGameNetworkReplayStreaming.cpp, строка 1325 · function

```
void FSaveGameNetworkReplayStreamer::EnumerateEvents(const FString & ReplayName,const FString & Group,const FEnumerateEventsCallback & Delegate)
```

AST · строки 1325–1336

```
1327 Если (!IsSaveGameFileName(ReplayName))
1329   Вызывает FLocalFileNetworkReplayStreamer::EnumerateEvents(ReplayName, Group, INDEX_NONE, Delegate)
1331 Иначе
1333   Вызывает UE_LOGF(LogSaveGameReplay, Warning, "FSaveGameNetworkReplayStreamer::EnumerateEvents - Invalid UserIndex.")
1334   Вызывает Delegate.ExecuteIfBound(FEnumerateEventsResult())
```

<a id="sym-1496263"></a>

## FSaveGameNetworkReplayStreamer::EnumerateEvents

Source/Runtime/NetworkReplayStreaming/SaveGameNetworkReplayStreaming/Private/SaveGameNetworkReplayStreaming.cpp, строка 1338 · function

```
void FSaveGameNetworkReplayStreamer::EnumerateEvents(const FString & ReplayName,const FString & Group,const int32 UserIndex,const FEnumerateEventsCallback & Delegate)
```

AST · строки 1338–1353

```
1340 Если (!IsSaveGameFileName(ReplayName))
1342   Вызывает FLocalFileNetworkReplayStreamer::EnumerateEvents(ReplayName, Group, UserIndex, Delegate)
1344 Иначе
1344   Если (UserIndex != INDEX_NONE)
1346     Вызывает EnumerateEventsSaved(ReplayName, Group, UserIndex, Delegate)
1348   Иначе
1350     Вызывает UE_LOGF(LogSaveGameReplay, Warning, "FSaveGameNetworkReplayStreamer::EnumerateEvents - Invalid UserIndex.")
1351     Вызывает Delegate.ExecuteIfBound(FEnumerateEventsResult())
```

<a id="sym-1496264"></a>

## FSaveGameNetworkReplayStreamer::EnumerateEventsSaved

Source/Runtime/NetworkReplayStreaming/SaveGameNetworkReplayStreaming/Private/SaveGameNetworkReplayStreaming.cpp, строка 1355 · function

```
void FSaveGameNetworkReplayStreamer::EnumerateEventsSaved(const FString & ReplayName,const FString & Group,const int32 UserIndex,const FEnumerateEventsCallback & Delegate) const
```

AST · строки 1355–1372

```
1357 Операция — using TAsyncTypes = SaveGameReplay::TAsyncTypes<FEnumerateEventsResult>;
1359 Объявляет — auto AsyncWork = [this, ReplayName, Group, UserIndex]() { auto SharedResult = TAsyncTypes::MakeSharedResult(); EnumerateEvents_Internal(ReplayName, Group, UserIndex, *SharedResult.Get()); return SharedResult; };
1366 Объявляет — auto PostAsyncWork = [Delegate](const FEnumerateEventsResult& Result) { Delegate.ExecuteIfBound(Result); };
1371 Вызывает SaveGameReplay::FAsyncTaskManager::Get().StartTask<FEnumerateEventsResult>(*this, TEXT("EnumerateEvents"), AsyncWork, PostAsyncWork)
```

<a id="sym-1496265"></a>

## FSaveGameNetworkReplayStreamer::EnumerateEventsSaved::__anon22859ec61502

Source/Runtime/NetworkReplayStreaming/SaveGameNetworkReplayStreaming/Private/SaveGameNetworkReplayStreaming.cpp, строка 1360 · function

```
FSaveGameNetworkReplayStreamer::EnumerateEventsSaved::__anon22859ec61502()
```

Лямбда AST · строки 1360–1364

```
1359 Захват лямбды — [this, ReplayName, Group, UserIndex]
1361 Объявляет — auto SharedResult = TAsyncTypes::MakeSharedResult();
1362 Вызывает EnumerateEvents_Internal(ReplayName, Group, UserIndex, *SharedResult.Get())
1363 Возвращает SharedResult
```

<a id="sym-1496266"></a>

## FSaveGameNetworkReplayStreamer::EnumerateEventsSaved::__anon22859ec61602

Source/Runtime/NetworkReplayStreaming/SaveGameNetworkReplayStreaming/Private/SaveGameNetworkReplayStreaming.cpp, строка 1367 · function

```
FSaveGameNetworkReplayStreamer::EnumerateEventsSaved::__anon22859ec61602(const FEnumerateEventsResult& Result)
```

Лямбда AST · строки 1367–1369

```
1366 Захват лямбды — [Delegate]
1368 Вызывает Delegate.ExecuteIfBound(Result)
```

<a id="sym-1496267"></a>

## FSaveGameNetworkReplayStreamer::EnumerateEvents_Internal

Source/Runtime/NetworkReplayStreaming/SaveGameNetworkReplayStreaming/Private/SaveGameNetworkReplayStreaming.cpp, строка 1374 · function

```
void FSaveGameNetworkReplayStreamer::EnumerateEvents_Internal(const FString & ReplayName,const FString & Group,const int32 UserIndex,FEnumerateEventsResult & Result) const
```

AST · строки 1374–1420

```
1377 Объявляет — const FString ConfigFilterGroup = CVarSaveGameFilterEventGroup.GetValueOnAnyThread();
1378 Если (!Group.IsEmpty() && !ConfigFilterGroup.IsEmpty() && Group.Equals(ConfigFilterGroup))
1380   Вызывает UE_LOGF(LogSaveGameReplay, Warning, "FSaveGameNetworkReplayStreamer::EnumerateEvents: Passed in group conflicts with configured value. CVar=%ls | Group=%ls", *ConfigFilterGroup, *Group)
1383 Объявляет — const FString& UseGroup = Group.IsEmpty() ? ConfigFilterGroup : Group;
1385 Объявляет — ISaveGameSystem* SaveGameSystem = IPlatformFeaturesModule::Get().GetSaveGameSystem();
1386 Если (!ensureMsgf(SaveGameSystem, TEXT("FSaveGameNetworkReplayStreamer::EnumerateEventsSaved: Unable to retrieve save game systems")))
1388   Завершает вызов без значения
1391 Объявляет — FSaveGameSanitizedNames SanitizedNames;
1392 Если (!StreamNameToSanitizedNames(ReplayName, SanitizedNames))
1394   Завершает вызов без значения
1397 Объявляет — FSaveGameMetaData MetaData;
1398 Если (ReadMetaDataFromSaveGame(*SaveGameSystem, SanitizedNames, UserIndex, MetaData, Result))
1400   Записывает в Result.Result значение EStreamingOperationResult::Success
1402   Если (UseGroup.IsEmpty())
1404     Записывает в Result.ReplayEventList значение MoveTemp(MetaData.VersionedInfo.Events)
1406   Иначе
1408     Объявляет — TArray<FReplayEventListItem>& InReplayEvents = MetaData.VersionedInfo.Events.ReplayEvents;
1409     Объявляет — TArray<FReplayEventListItem>& OutReplayEvents = Result.ReplayEventList.ReplayEvents;
1411     Перебор — for (FReplayEventListItem& ReplayEvent : InReplayEvents)
1413       Если (UseGroup.Equals(ReplayEvent.Group))
1415         Вызывает OutReplayEvents.Add(MoveTemp(ReplayEvent))
```

<a id="sym-1496268"></a>

## FSaveGameNetworkReplayStreamer::RequestEventData

Source/Runtime/NetworkReplayStreaming/SaveGameNetworkReplayStreaming/Private/SaveGameNetworkReplayStreaming.cpp, строка 1422 · function

```
void FSaveGameNetworkReplayStreamer::RequestEventData(const FString & EventID,const FRequestEventDataCallback & Delegate)
```

AST · строки 1422–1429

```
1427 Вызывает UE_LOGF(LogSaveGameReplay, Warning, "FSaveGameNetworkReplayStreamer::RequestEventData: No replay name available, defaulting to FLocalFileStreamFArchive::RequestEventData")
1428 Вызывает FLocalFileNetworkReplayStreamer::RequestEventData(EventID, Delegate)
```

<a id="sym-1496269"></a>

## FSaveGameNetworkReplayStreamer::RequestEventData

Source/Runtime/NetworkReplayStreaming/SaveGameNetworkReplayStreaming/Private/SaveGameNetworkReplayStreaming.cpp, строка 1431 · function

```
void FSaveGameNetworkReplayStreamer::RequestEventData(const FString & ReplayName,const FString & EventID,const FRequestEventDataCallback & Delegate)
```

AST · строки 1431–1442

```
1433 Если (!IsSaveGameFileName(ReplayName))
1435   Вызывает FLocalFileNetworkReplayStreamer::RequestEventData(ReplayName, EventID, INDEX_NONE, Delegate)
1437 Иначе
1439   Вызывает UE_LOGF(LogSaveGameReplay, Warning, "FSaveGameNetworkReplayStreamer::RequestEventData - Invalid UserIndex.")
1440   Вызывает Delegate.ExecuteIfBound(FRequestEventDataResult())
```

<a id="sym-1496270"></a>

## FSaveGameNetworkReplayStreamer::RequestEventData

Source/Runtime/NetworkReplayStreaming/SaveGameNetworkReplayStreaming/Private/SaveGameNetworkReplayStreaming.cpp, строка 1444 · function

```
void FSaveGameNetworkReplayStreamer::RequestEventData(const FString & ReplayName,const FString & EventID,const int32 UserIndex,const FRequestEventDataCallback & Delegate)
```

AST · строки 1444–1459

```
1446 Если (!IsSaveGameFileName(ReplayName))
1448   Вызывает FLocalFileNetworkReplayStreamer::RequestEventData(ReplayName, EventID, UserIndex, Delegate)
1450 Иначе
1450   Если (UserIndex != INDEX_NONE)
1452     Вызывает RequestEventDataSaved(ReplayName, EventID, UserIndex, Delegate)
1454   Иначе
1456     Вызывает UE_LOGF(LogSaveGameReplay, Warning, "FSaveGameNetworkReplayStreamer::RequestEventData - Invalid UserIndex.")
1457     Вызывает Delegate.ExecuteIfBound(FRequestEventDataResult())
```

<a id="sym-1496271"></a>

## FSaveGameNetworkReplayStreamer::RequestEventDataSaved

Source/Runtime/NetworkReplayStreaming/SaveGameNetworkReplayStreaming/Private/SaveGameNetworkReplayStreaming.cpp, строка 1461 · function

```
void FSaveGameNetworkReplayStreamer::RequestEventDataSaved(const FString & ReplayName,const FString & EventID,const int32 UserIndex,const FRequestEventDataCallback & Delegate)
```

AST · строки 1461–1478

```
1463 Операция — using TAsyncTypes = SaveGameReplay::TAsyncTypes<FRequestEventDataResult>;
1465 Объявляет — auto AsyncWork = [this, ReplayName, EventID, UserIndex]() { auto SharedResult = TAsyncTypes::MakeSharedResult(); RequestEventData_Internal(ReplayName, EventID, UserIndex, *SharedResult.Get()); return SharedResult; };
1472 Объявляет — auto PostAsyncWork = [Delegate](const FRequestEventDataResult& Result) { Delegate.ExecuteIfBound(Result); };
1477 Вызывает SaveGameReplay::FAsyncTaskManager::Get().StartTask<FRequestEventDataResult>(*this, TEXT("RequestEventData"), AsyncWork, PostAsyncWork)
```

<a id="sym-1496272"></a>

## FSaveGameNetworkReplayStreamer::RequestEventDataSaved::__anon22859ec61702

Source/Runtime/NetworkReplayStreaming/SaveGameNetworkReplayStreaming/Private/SaveGameNetworkReplayStreaming.cpp, строка 1466 · function

```
FSaveGameNetworkReplayStreamer::RequestEventDataSaved::__anon22859ec61702()
```

Лямбда AST · строки 1466–1470

```
1465 Захват лямбды — [this, ReplayName, EventID, UserIndex]
1467 Объявляет — auto SharedResult = TAsyncTypes::MakeSharedResult();
1468 Вызывает RequestEventData_Internal(ReplayName, EventID, UserIndex, *SharedResult.Get())
1469 Возвращает SharedResult
```

<a id="sym-1496273"></a>

## FSaveGameNetworkReplayStreamer::RequestEventDataSaved::__anon22859ec61802

Source/Runtime/NetworkReplayStreaming/SaveGameNetworkReplayStreaming/Private/SaveGameNetworkReplayStreaming.cpp, строка 1473 · function

```
FSaveGameNetworkReplayStreamer::RequestEventDataSaved::__anon22859ec61802(const FRequestEventDataResult& Result)
```

Лямбда AST · строки 1473–1475

```
1472 Захват лямбды — [Delegate]
1474 Вызывает Delegate.ExecuteIfBound(Result)
```

<a id="sym-1496274"></a>

## FSaveGameNetworkReplayStreamer::RequestEventData_Internal

Source/Runtime/NetworkReplayStreaming/SaveGameNetworkReplayStreaming/Private/SaveGameNetworkReplayStreaming.cpp, строка 1480 · function

```
void FSaveGameNetworkReplayStreamer::RequestEventData_Internal(const FString & ReplayName,const FString & EventID,const int32 UserIndex,FRequestEventDataResult & Result)
```

AST · строки 1480–1513

```
1482 Объявляет — ISaveGameSystem* SaveGameSystem = IPlatformFeaturesModule::Get().GetSaveGameSystem();
1483 Если (!ensureMsgf(SaveGameSystem, TEXT("FSaveGameNetworkReplayStreamer::RequestEventDataSaved: Unable to retrieve save game systems")))
1485   Завершает вызов без значения
1488 Объявляет — FSaveGameSanitizedNames SanitizedNames;
1489 Если (!StreamNameToSanitizedNames(ReplayName, SanitizedNames))
1491   Завершает вызов без значения
1494 Объявляет — FSaveGameMetaData MetaData;
1495 Если (ReadMetaDataFromSaveGame(*SaveGameSystem, SanitizedNames, UserIndex, MetaData, Result))
1497   Цикл — for (int32 i = 0; i < MetaData.VersionedInfo.Events.ReplayEvents.Num(); ++i)
1499     Если (MetaData.VersionedInfo.Events.ReplayEvents[i].ID.Equals(EventID))
1501       Записывает в Result.Result значение EStreamingOperationResult::Success
1502       Записывает в Result.ReplayEventListItem значение MoveTemp(MetaData.VersionedInfo.EventData[i])
1503       Выходит из ближайшего цикла или switch — break;
1508   Если (Result.Result != EStreamingOperationResult::Success)
1510     Записывает в Result.Result значение EStreamingOperationResult::EventNotFound
```

<a id="sym-1496275"></a>

## FSaveGameNetworkReplayStreamer::RequestEventGroupData

Source/Runtime/NetworkReplayStreaming/SaveGameNetworkReplayStreaming/Private/SaveGameNetworkReplayStreaming.cpp, строка 1515 · function

```
void FSaveGameNetworkReplayStreamer::RequestEventGroupData(const FString & Group,const FRequestEventGroupDataCallback & Delegate)
```

AST · строки 1515–1519

```
1517 Вызывает UE_LOGF(LogSaveGameReplay, Warning, "FSaveGameNetworkReplayStreamer::RequestEventGroupData: No replay name available, defaulting to FLocalFileStreamFArchive::RequestEventData")
1518 Вызывает FLocalFileNetworkReplayStreamer::RequestEventGroupData(Group, Delegate)
```

<a id="sym-1496276"></a>

## FSaveGameNetworkReplayStreamer::RequestEventGroupData

Source/Runtime/NetworkReplayStreaming/SaveGameNetworkReplayStreaming/Private/SaveGameNetworkReplayStreaming.cpp, строка 1521 · function

```
void FSaveGameNetworkReplayStreamer::RequestEventGroupData(const FString & ReplayName,const FString & Group,const FRequestEventGroupDataCallback & Delegate)
```

AST · строки 1521–1532

```
1523 Если (!IsSaveGameFileName(ReplayName))
1525   Вызывает FLocalFileNetworkReplayStreamer::RequestEventGroupData(ReplayName, Group, INDEX_NONE, Delegate)
1527 Иначе
1529   Вызывает UE_LOGF(LogSaveGameReplay, Warning, "FSaveGameNetworkReplayStreamer::RequestEventGroupData - Invalid UserIndex.")
1530   Вызывает Delegate.ExecuteIfBound(FRequestEventGroupDataResult())
```

<a id="sym-1496277"></a>

## FSaveGameNetworkReplayStreamer::RequestEventGroupData

Source/Runtime/NetworkReplayStreaming/SaveGameNetworkReplayStreaming/Private/SaveGameNetworkReplayStreaming.cpp, строка 1534 · function

```
void FSaveGameNetworkReplayStreamer::RequestEventGroupData(const FString & ReplayName,const FString & Group,const int32 UserIndex,const FRequestEventGroupDataCallback & Delegate)
```

AST · строки 1534–1549

```
1536 Если (!IsSaveGameFileName(ReplayName))
1538   Вызывает FLocalFileNetworkReplayStreamer::RequestEventGroupData(ReplayName, Group, UserIndex, Delegate)
1540 Иначе
1540   Если (UserIndex != INDEX_NONE)
1542     Вызывает RequestEventGroupDataSaved(ReplayName, Group, UserIndex, Delegate)
1544   Иначе
1546     Вызывает UE_LOGF(LogSaveGameReplay, Warning, "FSaveGameNetworkReplayStreamer::RequestEventGroupData - Invalid UserIndex.")
1547     Вызывает Delegate.ExecuteIfBound(FRequestEventGroupDataResult())
```

<a id="sym-1496278"></a>

## FSaveGameNetworkReplayStreamer::RequestEventGroupDataSaved

Source/Runtime/NetworkReplayStreaming/SaveGameNetworkReplayStreaming/Private/SaveGameNetworkReplayStreaming.cpp, строка 1551 · function

```
void FSaveGameNetworkReplayStreamer::RequestEventGroupDataSaved(const FString & ReplayName,const FString & Group,const int32 UserIndex,const FRequestEventGroupDataCallback & Delegate)
```

AST · строки 1551–1568

```
1553 Операция — using TAsyncTypes = SaveGameReplay::TAsyncTypes<FRequestEventGroupDataResult>;
1555 Объявляет — auto AsyncWork = [this, ReplayName, Group, UserIndex]() { auto SharedResult = TAsyncTypes::MakeSharedResult(); RequestEventGroupData_Internal(ReplayName, Group, UserIndex, *SharedResult.Get()); return SharedResult; };
1562 Объявляет — auto PostAsyncWork = [Delegate](const FRequestEventGroupDataResult& Result) { Delegate.ExecuteIfBound(Result); };
1567 Вызывает SaveGameReplay::FAsyncTaskManager::Get().StartTask<FRequestEventGroupDataResult>(*this, TEXT("RequestEventGroupData"), AsyncWork, PostAsyncWork)
```

<a id="sym-1496279"></a>

## FSaveGameNetworkReplayStreamer::RequestEventGroupDataSaved::__anon22859ec61902

Source/Runtime/NetworkReplayStreaming/SaveGameNetworkReplayStreaming/Private/SaveGameNetworkReplayStreaming.cpp, строка 1556 · function

```
FSaveGameNetworkReplayStreamer::RequestEventGroupDataSaved::__anon22859ec61902()
```

Лямбда AST · строки 1556–1560

```
1555 Захват лямбды — [this, ReplayName, Group, UserIndex]
1557 Объявляет — auto SharedResult = TAsyncTypes::MakeSharedResult();
1558 Вызывает RequestEventGroupData_Internal(ReplayName, Group, UserIndex, *SharedResult.Get())
1559 Возвращает SharedResult
```

<a id="sym-1496280"></a>

## FSaveGameNetworkReplayStreamer::RequestEventGroupDataSaved::__anon22859ec61a02

Source/Runtime/NetworkReplayStreaming/SaveGameNetworkReplayStreaming/Private/SaveGameNetworkReplayStreaming.cpp, строка 1563 · function

```
FSaveGameNetworkReplayStreamer::RequestEventGroupDataSaved::__anon22859ec61a02(const FRequestEventGroupDataResult& Result)
```

Лямбда AST · строки 1563–1565

```
1562 Захват лямбды — [Delegate]
1564 Вызывает Delegate.ExecuteIfBound(Result)
```

<a id="sym-1496281"></a>

## FSaveGameNetworkReplayStreamer::RequestEventGroupData_Internal

Source/Runtime/NetworkReplayStreaming/SaveGameNetworkReplayStreaming/Private/SaveGameNetworkReplayStreaming.cpp, строка 1570 · function

```
void FSaveGameNetworkReplayStreamer::RequestEventGroupData_Internal(const FString & ReplayName,const FString & Group,const int32 UserIndex,FRequestEventGroupDataResult & Result)
```

AST · строки 1570–1614

```
1572 Объявляет — ISaveGameSystem* SaveGameSystem = IPlatformFeaturesModule::Get().GetSaveGameSystem();
1573 Если (!ensureMsgf(SaveGameSystem, TEXT("FSaveGameNetworkReplayStreamer::RequestEventGroupDataSaved: Unable to retrieve save game systems")))
1575   Завершает вызов без значения
1578 Объявляет — FSaveGameSanitizedNames SanitizedNames;
1579 Если (!StreamNameToSanitizedNames(ReplayName, SanitizedNames))
1581   Завершает вызов без значения
1584 Объявляет — FSaveGameMetaData MetaData;
1585 Если (ReadMetaDataFromSaveGame(*SaveGameSystem, SanitizedNames, UserIndex, MetaData, Result))
1587   Цикл — for (int32 i = 0; i < MetaData.VersionedInfo.Events.ReplayEvents.Num(); ++i)
1589     Объявляет — const FReplayEventListItem& EventInfo = MetaData.VersionedInfo.Events.ReplayEvents[i];
1591     Если (EventInfo.Group == Group)
1593       Записывает в Result.Result значение EStreamingOperationResult::Success
1595       Объявляет — FReplayEventListItem& EventItem = Result.ReplayEventListItems.AddDefaulted_GetRef();
1596       Записывает в EventItem.ID значение EventInfo.ID
1597       Записывает в EventItem.Group значение EventInfo.Group
1598       Записывает в EventItem.Metadata значение EventInfo.Metadata
1599       Записывает в EventItem.Time1 значение EventInfo.Time1
1600       Записывает в EventItem.Time2 значение EventInfo.Time2
1602       Объявляет — FRequestEventDataResult& EventDataResult = Result.ReplayEventListResults.AddDefaulted_GetRef();
1603       Записывает в EventDataResult.Result значение EStreamingOperationResult::Success
1604       Записывает в EventDataResult.ReplayEventListItem значение MoveTemp(MetaData.VersionedInfo.EventData[i])
1609   Если (Result.Result != EStreamingOperationResult::Success)
1611     Записывает в Result.Result значение EStreamingOperationResult::EventNotFound
```

<a id="sym-1496282"></a>

## FSaveGameNetworkReplayStreamer::ReadMetaDataFromLocalStream

Source/Runtime/NetworkReplayStreaming/SaveGameNetworkReplayStreaming/Private/SaveGameNetworkReplayStreaming.cpp, строка 1616 · function

```
bool FSaveGameNetworkReplayStreamer::ReadMetaDataFromLocalStream(FArchive & StreamArchive,FSaveGameMetaData & OutMetaData) const
```

AST · строки 1616–1699

```
1618 Вызывает check(StreamArchive.IsLoading())
1620 Объявляет — FLocalFileReplayInfo FileReplayInfo;
1621 Если (!ReadReplayInfo(StreamArchive, FileReplayInfo, EReadReplayInfoFlags::None) || !FileReplayInfo.bIsValid)
1623   Возвращает false
1626 Объявляет — const FString FilterGroup = CVarSaveGameFilterEventGroup.GetValueOnAnyThread();
1627 Объявляет — const bool bShouldFilter = !FilterGroup.IsEmpty();
1629 Объявляет — TArray<FReplayEventListItem> EventList;
1630 Объявляет — TArray<TArray<uint8>> EventData;
1632 Цикл — for (int32 i = 0; i < FileReplayInfo.Events.Num() && !StreamArchive.IsError(); ++i)
1634   Объявляет — FLocalFileEventInfo& LocalEvent = FileReplayInfo.Events[i];
1635   Если (bShouldFilter && !LocalEvent.Group.Equals(FilterGroup))
1637     Переходит к следующей итерации — continue;
1640   Объявляет — FReplayEventListItem ReplayEvent;
1641   Объявляет — TArray<uint8> ReplayEventData;
1643   Записывает в ReplayEvent.ID значение MoveTemp(LocalEvent.Id)
1644   Записывает в ReplayEvent.Group значение MoveTemp(LocalEvent.Group)
1645   Записывает в ReplayEvent.Metadata значение MoveTemp(LocalEvent.Metadata)
1646   Записывает в ReplayEvent.Time1 значение LocalEvent.Time1
1647   Записывает в ReplayEvent.Time2 значение LocalEvent.Time2
1649   Если (LocalEvent.SizeInBytes > 0)
1651     Если (LocalEvent.SizeInBytes > SaveGameReplay::MaxEventSize)
1653       Вызывает UE_LOGF(LogSaveGameReplay, Error, "ReadMetaDataFromLocalStream: Event SizeInBytes > MaxEventSize (%d / %d)", LocalEvent.SizeInBytes, SaveGameReplay::MaxEventSize)
1654       Возвращает false
1657     Вызывает ReplayEventData.SetNumUninitialized(LocalEvent.SizeInBytes)
1658     Вызывает StreamArchive.Seek(LocalEvent.EventDataOffset)
1659     Вызывает StreamArchive.Serialize(ReplayEventData.GetData(), ReplayEventData.Num())
1661     Если (FileReplayInfo.bEncrypted)
1663       Если (SupportsEncryption())
1665         Объявляет — TArray<uint8> PlaintextData;
1667         Если (!DecryptBuffer(ReplayEventData, PlaintextData, FileReplayInfo.EncryptionKey))
1669           Вызывает UE_LOGF(LogSaveGameReplay, Error, "FSaveGameNetworkReplayStreamer::ReadMetaDataFromLocalStream. DecryptBuffer failed.")
1670           Возвращает false
1673         Записывает в ReplayEventData значение MoveTemp(PlaintextData)
1675       Иначе
1677         Вызывает UE_LOGF(LogSaveGameReplay, Error, "FSaveGameNetworkReplayStreamer::ReadMetaDataFromLocalStream. Encrypted event but streamer does not support encryption.")
1678         Возвращает false
1683   Вызывает EventList.Add(MoveTemp(ReplayEvent))
1684   Вызывает EventData.Add(MoveTemp(ReplayEventData))
1687 Объявляет — const bool bSuccess = !StreamArchive.IsError();
1689 Если (bSuccess)
1691   Записывает в OutMetaData.VersionedInfo.FileVersion значение SaveGameReplay::HISTORY_LATEST
1692   Записывает в OutMetaData.VersionedInfo.EventData значение MoveTemp(EventData)
1693   Записывает в OutMetaData.VersionedInfo.Events.ReplayEvents значение MoveTemp(EventList)
1695   Записывает в OutMetaData.ReplayInfo значение MoveTemp(FileReplayInfo)
1698 Возвращает bSuccess
```

<a id="sym-1496283"></a>

## FSaveGameNetworkReplayStreamer::ReadMetaDataFromSaveGame

Source/Runtime/NetworkReplayStreaming/SaveGameNetworkReplayStreaming/Private/SaveGameNetworkReplayStreaming.cpp, строка 1701 · function

```
bool FSaveGameNetworkReplayStreamer::ReadMetaDataFromSaveGame(class ISaveGameSystem & SaveGameSystem,const FSaveGameSanitizedNames & SanitizedNames,const int32 UserIndex,FSaveGameMetaData & OutMetaData,FStreamingResultBase & OutResult) const
```

AST · строки 1701–1729

```
1703 Операция — using ESaveExistsResult = ISaveGameSystem::ESaveExistsResult;
1705 Объявляет — const ESaveExistsResult ReplayMetaSaveFileStatus = SaveGameSystem.DoesSaveGameExistWithResult(*SanitizedNames.ReplayMetaName, UserIndex);
1707 Если (ESaveExistsResult::OK != ReplayMetaSaveFileStatus)
1709   Вызывает PopulateStreamingResultFromSaveExistsResult(ReplayMetaSaveFileStatus, OutResult)
1710   Вызывает UE_LOGF(LogSaveGameReplay, Warning, "FSaveGameNetworkReplayStreamer::ReadMetaDataFromSaveGame: Replay does not exist or is invalid.")
1711   Возвращает false
1714 Объявляет — TArray<uint8> MetaDataBytes;
1715 Если (!SaveGameSystem.LoadGame(/** bAttemptToUseUI= */ false, *SanitizedNames.ReplayMetaName, UserIndex, MetaDataBytes))
1717   Вызывает UE_LOGF(LogSaveGameReplay, Warning, "FSaveGameNetworkReplayStreamer::ReadMetaDataFromSaveGame: Failed to load replay.")
1718   Возвращает false
1721 Объявляет — FMemoryReader MetaDataReader(MetaDataBytes);
1722 Если (!SerializeMetaData(MetaDataReader, OutMetaData))
1724   Вызывает UE_LOGF(LogSaveGameReplay, Warning, "FSaveGameNetworkReplayStreamer::EnumerateEvents: Failed to read meta data.")
1725   Возвращает false
1728 Возвращает true
```

<a id="sym-1496284"></a>

## FSaveGameNetworkReplayStreamer::PopulateStreamInfoFromMetaData

Source/Runtime/NetworkReplayStreaming/SaveGameNetworkReplayStreaming/Private/SaveGameNetworkReplayStreaming.cpp, строка 1731 · function

```
void FSaveGameNetworkReplayStreamer::PopulateStreamInfoFromMetaData(const FSaveGameMetaData & MetaData,FNetworkReplayStreamInfo & OutStreamInfo) const
```

AST · строки 1731–1742

```
1733 Записывает в OutStreamInfo.Name значение MetaData.ReplayName
1734 Записывает в OutStreamInfo.Timestamp значение MetaData.ReplayInfo.Timestamp
1735 Записывает в OutStreamInfo.LengthInMS значение MetaData.ReplayInfo.LengthInMS
1736 Записывает в OutStreamInfo.FriendlyName значение MetaData.ReplayInfo.FriendlyName
1737 Записывает в OutStreamInfo.SizeInBytes значение MetaData.ReplayInfo.TotalDataSizeInBytes
1738 Записывает в OutStreamInfo.Changelist значение MetaData.ReplayInfo.Changelist
1740 Записывает в OutStreamInfo.bIsLive значение false
1741 Записывает в OutStreamInfo.NumViewers значение 0
```

<a id="sym-1496285"></a>

## FSaveGameNetworkReplayStreamer::SerializeMetaData

Source/Runtime/NetworkReplayStreaming/SaveGameNetworkReplayStreaming/Private/SaveGameNetworkReplayStreaming.cpp, строка 1744 · function

```
bool FSaveGameNetworkReplayStreamer::SerializeMetaData(FArchive & Archive,FSaveGameMetaData & MetaData) const
```

AST · строки 1744–1766

```
1746 Если (Archive.IsSaving())
1750   Вызывает FixupFriendlyNameLength(MetaData.ReplayInfo.FriendlyName, MetaData.ReplayInfo.FriendlyName)
1753 Операция — Archive << MetaData.ReplayName
1754 Операция — Archive << MetaData.ReplayInfo.FriendlyName
1755 Операция — Archive << MetaData.ReplayInfo.Timestamp
1756 Операция — Archive << MetaData.ReplayInfo.TotalDataSizeInBytes
1757 Операция — Archive << MetaData.ReplayInfo.LengthInMS
1758 Операция — Archive << MetaData.ReplayInfo.Changelist
1760 Если (Archive.IsLoading())
1762   Вызывает MetaData.ReplayInfo.FriendlyName.TrimStartAndEndInline()
1765 Возвращает !Archive.IsError() && SerializeVersionedMetaData(Archive, MetaData)
```

<a id="sym-1496286"></a>

## FSaveGameNetworkReplayStreamer::SerializeVersionedMetaData

Source/Runtime/NetworkReplayStreaming/SaveGameNetworkReplayStreaming/Private/SaveGameNetworkReplayStreaming.cpp, строка 1768 · function

```
bool FSaveGameNetworkReplayStreamer::SerializeVersionedMetaData(FArchive & Archive,FSaveGameMetaData & MetaData) const
```

AST · строки 1768–1827

```
1770 Если ((Archive.IsLoading() && Archive.AtEnd()) || (Archive.IsSaving() && SaveGameReplay::HISTORY_INITIAL == MetaData.VersionedInfo.FileVersion))
1773   Записывает в MetaData.VersionedInfo.FileVersion значение SaveGameReplay::HISTORY_INITIAL
1774   Возвращает true
1777 Операция — Archive << MetaData.VersionedInfo.FileVersion
1779 Если (MetaData.VersionedInfo.FileVersion >= SaveGameReplay::HISTORY_EVENTS)
1781   Объявляет — TArray<FReplayEventListItem>& Events = MetaData.VersionedInfo.Events.ReplayEvents;
1782   Объявляет — TArray<TArray<uint8>>& EventData = MetaData.VersionedInfo.EventData;
1784   Объявляет — int32 NumEvents = Events.Num();
1785   Операция — Archive << NumEvents
1787   Если (NumEvents > SaveGameReplay::MaxEvents)
1789     Вызывает UE_LOGF(LogSaveGameReplay, Error, "SerializeVersionedMetaData: NumEvents > MaxEvents (%d / %d)", NumEvents, SaveGameReplay::MaxEvents)
1790     Вызывает Archive.SetError()
1791     Возвращает false
1794   Вызывает Events.SetNum(NumEvents)
1795   Вызывает EventData.SetNum(NumEvents)
1797   Цикл — for (int32 i = 0; i < NumEvents && !Archive.IsError(); ++i)
1799     Объявляет — FReplayEventListItem& ReplayEvent = Events[i];
1800     Объявляет — TArray<uint8>& ReplayEventData = EventData[i];
1802     Операция — Archive << ReplayEvent.Group
1803     Операция — Archive << ReplayEvent.ID
1804     Операция — Archive << ReplayEvent.Metadata
1805     Операция — Archive << ReplayEvent.Time1
1806     Операция — Archive << ReplayEvent.Time2
1808     Объявляет — int32 EventDataSize = ReplayEventData.Num();
1809     Операция — Archive << EventDataSize
1811     Если (EventDataSize > 0)
1813       Если (EventDataSize > SaveGameReplay::MaxEventSize)
1815         Вызывает UE_LOGF(LogSaveGameReplay, Error, "SerializeVersionedMetaData: EventDataSize > MaxEventSize (%d / %d)", EventDataSize, SaveGameReplay::MaxEventSize)
1816         Вызывает Archive.SetError()
1817         Возвращает false
1820       Вызывает ReplayEventData.SetNum(EventDataSize)
1821       Вызывает Archive.Serialize(ReplayEventData.GetData(), ReplayEventData.Num())
1826 Возвращает !Archive.IsError()
```

<a id="sym-1496287"></a>

## FSaveGameNetworkReplayStreamer::IsSaveGameFileName

Source/Runtime/NetworkReplayStreaming/SaveGameNetworkReplayStreaming/Private/SaveGameNetworkReplayStreaming.cpp, строка 1829 · function

```
bool FSaveGameNetworkReplayStreamer::IsSaveGameFileName(const FString & ReplayName) const
```

Возвращает результат SaveGameReplay::IsSaveGameFileName с аргументами ReplayName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1829–1832

```
1831 Возвращает SaveGameReplay::IsSaveGameFileName(ReplayName)
```

<a id="sym-1496288"></a>

## FSaveGameNetworkReplayStreamer::StreamNameToSanitizedNames

Source/Runtime/NetworkReplayStreaming/SaveGameNetworkReplayStreaming/Private/SaveGameNetworkReplayStreaming.cpp, строка 1834 · function

```
bool FSaveGameNetworkReplayStreamer::StreamNameToSanitizedNames(const FString & StreamName,FSaveGameSanitizedNames & OutSanitizedNames) const
```

AST · строки 1834–1845

```
1836 Объявляет — const int32 ReplayIndex = GetReplayIndexFromName(StreamName);
1837 Если (INDEX_NONE == ReplayIndex)
1839   Вызывает UE_LOGF(LogSaveGameReplay, Warning, "FSaveGameNetworkReplayStreamer::StreamNameToSanitizedNames: Failed to parse replay index from name %ls", *StreamName)
1840   Возвращает false
1843 Вызывает ReplayIndexToSanitizedNames(ReplayIndex, OutSanitizedNames)
1844 Возвращает true
```

<a id="sym-1496289"></a>

## FSaveGameNetworkReplayStreamer::ReplayIndexToSanitizedNames

Source/Runtime/NetworkReplayStreaming/SaveGameNetworkReplayStreaming/Private/SaveGameNetworkReplayStreaming.cpp, строка 1847 · function

```
void FSaveGameNetworkReplayStreamer::ReplayIndexToSanitizedNames(const int32 ReplayIndex,FSaveGameSanitizedNames & OutSanitizedNames) const
```

AST · строки 1847–1852

```
1849 Записывает в OutSanitizedNames.ReplayIndex значение ReplayIndex
1850 Записывает в OutSanitizedNames.ReplayName значение FString::Printf(ReplaySaveFileFormat, ReplayIndex)
1851 Записывает в OutSanitizedNames.ReplayMetaName значение FString::Printf(ReplayMetaSaveFileFormat, ReplayIndex)
```

<a id="sym-1496290"></a>

## FSaveGameNetworkReplayStreamer::GetReplayIndexFromName

Source/Runtime/NetworkReplayStreaming/SaveGameNetworkReplayStreaming/Private/SaveGameNetworkReplayStreaming.cpp, строка 1854 · function

```
int32 FSaveGameNetworkReplayStreamer::GetReplayIndexFromName(const FString & ReplayName) const
```

Возвращает результат SaveGameReplay::GetReplayIndexFromName с аргументами ReplayName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1854–1857

```
1856 Возвращает SaveGameReplay::GetReplayIndexFromName(ReplayName)
```

<a id="sym-1496291"></a>

## FSaveGameNetworkReplayStreamer::GetFullPlaybackName

Source/Runtime/NetworkReplayStreaming/SaveGameNetworkReplayStreaming/Private/SaveGameNetworkReplayStreaming.cpp, строка 1859 · function

```
FString FSaveGameNetworkReplayStreamer::GetFullPlaybackName() const
```

AST · строки 1859–1866

```
1865 Возвращает GetDemoFullFilename(GetLocalPlaybackName())
```

<a id="sym-1496292"></a>

## FSaveGameNetworkReplayStreamer::GetLocalPlaybackName

Source/Runtime/NetworkReplayStreaming/SaveGameNetworkReplayStreaming/Private/SaveGameNetworkReplayStreaming.cpp, строка 1868 · function

```
FString FSaveGameNetworkReplayStreamer::GetLocalPlaybackName() const
```

AST · строки 1868–1871

```
1870 Возвращает FPaths::Combine(GetTempDemoRelativeSavePath(), PlaybackReplayName)
```

<a id="sym-1496293"></a>

## FSaveGameNetworkReplayStreamer::GetAdditionalRelativeDemoPaths

Source/Runtime/NetworkReplayStreaming/SaveGameNetworkReplayStreaming/Private/SaveGameNetworkReplayStreaming.cpp, строка 1873 · function

```
TArrayView<const FString> FSaveGameNetworkReplayStreamer::GetAdditionalRelativeDemoPaths() const
```

AST · строки 1873–1876

```
1875 Возвращает MakeArrayView(&GetTempDemoRelativeSavePath(), 1)
```

<a id="sym-1496294"></a>

## FSaveGameNetworkReplayStreamer::GetDefaultDemoSavePath

Source/Runtime/NetworkReplayStreaming/SaveGameNetworkReplayStreaming/Private/SaveGameNetworkReplayStreaming.cpp, строка 1878 · function

```
const FString & FSaveGameNetworkReplayStreamer::GetDefaultDemoSavePath()
```

Границы Ctags · строки 1878–1882

```
1880 Объявляет — static const FString DefaultDemoSavePath = FPaths::Combine(*FPaths::ProjectPersistentDownloadDir(), TEXT("Demos/"));
1881 Возвращает DefaultDemoSavePath
```

<a id="sym-1496295"></a>

## FSaveGameNetworkReplayStreamer::GetTempDemoRelativeSavePath

Source/Runtime/NetworkReplayStreaming/SaveGameNetworkReplayStreaming/Private/SaveGameNetworkReplayStreaming.cpp, строка 1884 · function

```
const FString & FSaveGameNetworkReplayStreamer::GetTempDemoRelativeSavePath()
```

Границы Ctags · строки 1884–1889

```
1887 Объявляет — static const FString TempDemoSavePath("Temp/");
1888 Возвращает TempDemoSavePath
```

<a id="sym-1496296"></a>

## FSaveGameNetworkReplayStreamer::GetDefaultPlaybackName

Source/Runtime/NetworkReplayStreaming/SaveGameNetworkReplayStreaming/Private/SaveGameNetworkReplayStreaming.cpp, строка 1891 · function

```
const FString & FSaveGameNetworkReplayStreamer::GetDefaultPlaybackName()
```

Границы Ctags · строки 1891–1895

```
1893 Объявляет — static const FString DefaultPlaybackName("Playback");
1894 Возвращает DefaultPlaybackName
```

<a id="sym-1496297"></a>

## FSaveGameNetworkReplayStreamer::WrapGetSaveGameOption

Source/Runtime/NetworkReplayStreaming/SaveGameNetworkReplayStreaming/Private/SaveGameNetworkReplayStreaming.cpp, строка 1897 · function

```
TFunction<bool (const TCHAR *,EGameDelegates_SaveGame,FString &)> FSaveGameNetworkReplayStreamer::WrapGetSaveGameOption() const
```

AST · строки 1897–1908

```
1899 Возвращает [this](const TCHAR* FileName, EGameDelegates_SaveGame Option, FString& OptionValue) { check(WeakOptionInfo.IsValid()); TSharedPtr<FSaveGameOptionInfo> OptionInfo = WeakOptionInfo.Pin(); OptionInfo->Option = Option; OptionInfo->ReplaySaveName = FString(FileName); return GetSaveGameOption(*OptionInfo.Get(), OptionValue); }
```

<a id="sym-1496298"></a>

## FSaveGameNetworkReplayStreamer::WrapGetSaveGameOption::__anon22859ec61b02

Source/Runtime/NetworkReplayStreaming/SaveGameNetworkReplayStreaming/Private/SaveGameNetworkReplayStreaming.cpp, строка 1900 · function

```
FSaveGameNetworkReplayStreamer::WrapGetSaveGameOption::__anon22859ec61b02(const TCHAR* FileName, EGameDelegates_SaveGame Option, FString& OptionValue)
```

Лямбда AST · строки 1900–1907

```
1899 Захват лямбды — [this]
1901 Вызывает check(WeakOptionInfo.IsValid())
1903 Объявляет — TSharedPtr<FSaveGameOptionInfo> OptionInfo = WeakOptionInfo.Pin();
1904 Записывает в OptionInfo->Option значение Option
1905 Записывает в OptionInfo->ReplaySaveName значение FString(FileName)
1906 Возвращает GetSaveGameOption(*OptionInfo.Get(), OptionValue)
```

<a id="sym-1496299"></a>

## IMPLEMENT_MODULE

Source/Runtime/NetworkReplayStreaming/SaveGameNetworkReplayStreaming/Private/SaveGameNetworkReplayStreaming.cpp, строка 1910 · function

```
IMPLEMENT_MODULE(FSaveGameNetworkReplayStreamingFactory,SaveGameNetworkReplayStreaming)
```

Границы Ctags · строки 1910–1917

```
1914 Вызывает FSaveGameNetworkReplayStreamer::CleanUpOldReplays( FSaveGameNetworkReplayStreamer::GetDefaultDemoSavePath(), MakeArrayView(&FSaveGameNetworkReplayStreamer::GetTempDemoRelativeSavePath(), 1))
```

<a id="sym-1496300"></a>

## FSaveGameNetworkReplayStreamingFactory::CreateReplayStreamer

Source/Runtime/NetworkReplayStreaming/SaveGameNetworkReplayStreaming/Private/SaveGameNetworkReplayStreaming.cpp, строка 1919 · function

```
TSharedPtr<INetworkReplayStreamer> FSaveGameNetworkReplayStreamingFactory::CreateReplayStreamer()
```

AST · строки 1919–1930

```
1921 Если (IPlatformFeaturesModule::Get().GetSaveGameSystem() == nullptr)
1923   Вызывает UE_LOGF(LogSaveGameReplay, Error, "FSaveGameNetworkReplayStreamingFactory: Unable to get SaveGameSystem.")
1924   Возвращает nullptr
1927 Объявляет — TSharedPtr<FSaveGameNetworkReplayStreamer> Streamer = MakeShared<FSaveGameNetworkReplayStreamer>();
1928 Вызывает LocalFileStreamers.Add(Streamer)
1929 Возвращает Streamer
```

<a id="sym-1496301"></a>

## FSaveGameNetworkReplayStreamer::FSaveGameNetworkReplayStreamer

Source/Runtime/NetworkReplayStreaming/SaveGameNetworkReplayStreaming/Public/SaveGameNetworkReplayStreaming.h, строка 36 · prototype

```
FSaveGameNetworkReplayStreamer::FSaveGameNetworkReplayStreamer()
```

[Разбор связанной реализации](symbols-1497.md#sym-1496229)

<a id="sym-1496302"></a>

## FSaveGameNetworkReplayStreamer::FSaveGameNetworkReplayStreamer

Source/Runtime/NetworkReplayStreaming/SaveGameNetworkReplayStreaming/Public/SaveGameNetworkReplayStreaming.h, строка 37 · prototype

```
FSaveGameNetworkReplayStreamer::FSaveGameNetworkReplayStreamer(const FString & DemoSavePath,const FString & PlaybackReplayName)
```

[Разбор связанной реализации](symbols-1497.md#sym-1496230)

<a id="sym-1496303"></a>

## FSaveGameNetworkReplayStreamer::StartStreaming

Source/Runtime/NetworkReplayStreaming/SaveGameNetworkReplayStreaming/Public/SaveGameNetworkReplayStreaming.h, строка 40 · prototype

```
void FSaveGameNetworkReplayStreamer::StartStreaming(const FStartStreamingParameters & Params,const FStartStreamingCallback & Delegate)
```

[Разбор связанной реализации](symbols-1497.md#sym-1496231)

Комментарий исходника

```
INetworkReplayStreamer implementation
```

<a id="sym-1496304"></a>

## FSaveGameNetworkReplayStreamer::DeleteFinishedStream

Source/Runtime/NetworkReplayStreaming/SaveGameNetworkReplayStreaming/Public/SaveGameNetworkReplayStreaming.h, строка 41 · prototype

```
void FSaveGameNetworkReplayStreamer::DeleteFinishedStream(const FString & ReplayName,const FDeleteFinishedStreamCallback & Delegate)
```

[Разбор связанной реализации](symbols-1497.md#sym-1496236)

<a id="sym-1496305"></a>

## FSaveGameNetworkReplayStreamer::DeleteFinishedStream

Source/Runtime/NetworkReplayStreaming/SaveGameNetworkReplayStreaming/Public/SaveGameNetworkReplayStreaming.h, строка 42 · prototype

```
void FSaveGameNetworkReplayStreamer::DeleteFinishedStream(const FString & StreamName,const int32 UserIndex,const FDeleteFinishedStreamCallback & Delegate)
```

[Разбор связанной реализации](symbols-1497.md#sym-1496237)

<a id="sym-1496306"></a>

## FSaveGameNetworkReplayStreamer::EnumerateStreams

Source/Runtime/NetworkReplayStreaming/SaveGameNetworkReplayStreaming/Public/SaveGameNetworkReplayStreaming.h, строка 43 · prototype

```
void FSaveGameNetworkReplayStreamer::EnumerateStreams(const FNetworkReplayVersion & InReplayVersion,const int32 UserIndex,const FString & MetaString,const TArray<FString> & ExtraParms,const FEnumerateStreamsCallback & Delegate)
```

[Разбор связанной реализации](symbols-1497.md#sym-1496257)

<a id="sym-1496307"></a>

## FSaveGameNetworkReplayStreamer::EnumerateRecentStreams

Source/Runtime/NetworkReplayStreaming/SaveGameNetworkReplayStreaming/Public/SaveGameNetworkReplayStreaming.h, строка 44 · prototype

```
void FSaveGameNetworkReplayStreamer::EnumerateRecentStreams(const FNetworkReplayVersion & ReplayVersion,const int32 UserIndex,const FEnumerateStreamsCallback & Delegate)
```

[Разбор связанной реализации](symbols-1497.md#sym-1496261)

<a id="sym-1496308"></a>

## FSaveGameNetworkReplayStreamer::KeepReplay

Source/Runtime/NetworkReplayStreaming/SaveGameNetworkReplayStreaming/Public/SaveGameNetworkReplayStreaming.h, строка 45 · prototype

```
void FSaveGameNetworkReplayStreamer::KeepReplay(const FString & ReplayName,const bool bKeep,const FKeepReplayCallback & Delegate)
```

[Разбор связанной реализации](symbols-1497.md#sym-1496242)

<a id="sym-1496309"></a>

## FSaveGameNetworkReplayStreamer::KeepReplay

Source/Runtime/NetworkReplayStreaming/SaveGameNetworkReplayStreaming/Public/SaveGameNetworkReplayStreaming.h, строка 46 · prototype

```
void FSaveGameNetworkReplayStreamer::KeepReplay(const FString & ReplayName,const bool bKeep,const int32 UserIndex,const FKeepReplayCallback & Delegate)
```

[Разбор связанной реализации](symbols-1497.md#sym-1496243)

<a id="sym-1496310"></a>

## FSaveGameNetworkReplayStreamer::RenameReplayFriendlyName

Source/Runtime/NetworkReplayStreaming/SaveGameNetworkReplayStreaming/Public/SaveGameNetworkReplayStreaming.h, строка 47 · prototype

```
void FSaveGameNetworkReplayStreamer::RenameReplayFriendlyName(const FString & ReplayName,const FString & NewFriendlyName,const FRenameReplayCallback & Delegate)
```

[Разбор связанной реализации](symbols-1497.md#sym-1496248)

<a id="sym-1496311"></a>

## FSaveGameNetworkReplayStreamer::RenameReplayFriendlyName

Source/Runtime/NetworkReplayStreaming/SaveGameNetworkReplayStreaming/Public/SaveGameNetworkReplayStreaming.h, строка 48 · prototype

```
void FSaveGameNetworkReplayStreamer::RenameReplayFriendlyName(const FString & ReplayName,const FString & NewFriendlyName,const int32 UserIndex,const FRenameReplayCallback & Delegate)
```

[Разбор связанной реализации](symbols-1497.md#sym-1496249)

<a id="sym-1496312"></a>

## FSaveGameNetworkReplayStreamer::RenameReplay

Source/Runtime/NetworkReplayStreaming/SaveGameNetworkReplayStreaming/Public/SaveGameNetworkReplayStreaming.h, строка 49 · prototype

```
void FSaveGameNetworkReplayStreamer::RenameReplay(const FString & ReplayName,const FString & NewName,const FRenameReplayCallback & Delegate)
```

[Разбор связанной реализации](symbols-1497.md#sym-1496255)

<a id="sym-1496313"></a>

## FSaveGameNetworkReplayStreamer::RenameReplay

Source/Runtime/NetworkReplayStreaming/SaveGameNetworkReplayStreaming/Public/SaveGameNetworkReplayStreaming.h, строка 50 · prototype

```
void FSaveGameNetworkReplayStreamer::RenameReplay(const FString & ReplayName,const FString & NewName,const int32 UserIndex,const FRenameReplayCallback & Delegate)
```

[Разбор связанной реализации](symbols-1497.md#sym-1496254)

<a id="sym-1496314"></a>

## FSaveGameNetworkReplayStreamer::EnumerateEvents

Source/Runtime/NetworkReplayStreaming/SaveGameNetworkReplayStreaming/Public/SaveGameNetworkReplayStreaming.h, строка 52 · prototype

```
void FSaveGameNetworkReplayStreamer::EnumerateEvents(const FString & ReplayName,const FString & Group,const FEnumerateEventsCallback & Delegate)
```

[Разбор связанной реализации](symbols-1497.md#sym-1496262)

<a id="sym-1496315"></a>

## FSaveGameNetworkReplayStreamer::EnumerateEvents

Source/Runtime/NetworkReplayStreaming/SaveGameNetworkReplayStreaming/Public/SaveGameNetworkReplayStreaming.h, строка 53 · prototype

```
void FSaveGameNetworkReplayStreamer::EnumerateEvents(const FString & ReplayName,const FString & Group,const int32 UserIndex,const FEnumerateEventsCallback & Delegate)
```

[Разбор связанной реализации](symbols-1497.md#sym-1496263)

<a id="sym-1496316"></a>

## FSaveGameNetworkReplayStreamer::RequestEventData

Source/Runtime/NetworkReplayStreaming/SaveGameNetworkReplayStreaming/Public/SaveGameNetworkReplayStreaming.h, строка 54 · prototype

```
void FSaveGameNetworkReplayStreamer::RequestEventData(const FString & EventID,const FRequestEventDataCallback & Delegate)
```

[Разбор связанной реализации](symbols-1497.md#sym-1496268)

<a id="sym-1496317"></a>

## FSaveGameNetworkReplayStreamer::RequestEventData

Source/Runtime/NetworkReplayStreaming/SaveGameNetworkReplayStreaming/Public/SaveGameNetworkReplayStreaming.h, строка 55 · prototype

```
void FSaveGameNetworkReplayStreamer::RequestEventData(const FString & ReplayName,const FString & EventID,const FRequestEventDataCallback & Delegate)
```

[Разбор связанной реализации](symbols-1497.md#sym-1496269)

<a id="sym-1496318"></a>

## FSaveGameNetworkReplayStreamer::RequestEventData

Source/Runtime/NetworkReplayStreaming/SaveGameNetworkReplayStreaming/Public/SaveGameNetworkReplayStreaming.h, строка 56 · prototype

```
void FSaveGameNetworkReplayStreamer::RequestEventData(const FString & ReplayName,const FString & EventId,const int32 UserIndex,const FRequestEventDataCallback & Delegate)
```

[Разбор связанной реализации](symbols-1497.md#sym-1496270)

<a id="sym-1496319"></a>

## FSaveGameNetworkReplayStreamer::RequestEventGroupData

Source/Runtime/NetworkReplayStreaming/SaveGameNetworkReplayStreaming/Public/SaveGameNetworkReplayStreaming.h, строка 57 · prototype

```
void FSaveGameNetworkReplayStreamer::RequestEventGroupData(const FString & Group,const FRequestEventGroupDataCallback & Delegate)
```

[Разбор связанной реализации](symbols-1497.md#sym-1496275)

<a id="sym-1496320"></a>

## FSaveGameNetworkReplayStreamer::RequestEventGroupData

Source/Runtime/NetworkReplayStreaming/SaveGameNetworkReplayStreaming/Public/SaveGameNetworkReplayStreaming.h, строка 58 · prototype

```
void FSaveGameNetworkReplayStreamer::RequestEventGroupData(const FString & ReplayName,const FString & Group,const FRequestEventGroupDataCallback & Delegate)
```

[Разбор связанной реализации](symbols-1497.md#sym-1496276)

<a id="sym-1496321"></a>

## FSaveGameNetworkReplayStreamer::RequestEventGroupData

Source/Runtime/NetworkReplayStreaming/SaveGameNetworkReplayStreaming/Public/SaveGameNetworkReplayStreaming.h, строка 59 · prototype

```
void FSaveGameNetworkReplayStreamer::RequestEventGroupData(const FString & ReplayName,const FString & Group,const int32 UserIndex,const FRequestEventGroupDataCallback & Delegate)
```

[Разбор связанной реализации](symbols-1497.md#sym-1496277)

<a id="sym-1496322"></a>

## FSaveGameNetworkReplayStreamer::StartStreamingSaved

Source/Runtime/NetworkReplayStreaming/SaveGameNetworkReplayStreaming/Public/SaveGameNetworkReplayStreaming.h, строка 62 · prototype

```
void FSaveGameNetworkReplayStreamer::StartStreamingSaved(const FStartStreamingParameters & Params,const FStartStreamingCallback & Delegate)
```

[Разбор связанной реализации](symbols-1497.md#sym-1496232)

<a id="sym-1496323"></a>

## FSaveGameNetworkReplayStreamer::DeleteFinishedStreamSaved

Source/Runtime/NetworkReplayStreaming/SaveGameNetworkReplayStreaming/Public/SaveGameNetworkReplayStreaming.h, строка 63 · prototype

```
void FSaveGameNetworkReplayStreamer::DeleteFinishedStreamSaved(const FString & ReplayName,const int32 UserIndex,const FDeleteFinishedStreamCallback & Delegate) const
```

[Разбор связанной реализации](symbols-1497.md#sym-1496238)

<a id="sym-1496324"></a>

## FSaveGameNetworkReplayStreamer::KeepReplaySaved

Source/Runtime/NetworkReplayStreaming/SaveGameNetworkReplayStreaming/Public/SaveGameNetworkReplayStreaming.h, строка 64 · prototype

```
void FSaveGameNetworkReplayStreamer::KeepReplaySaved(const FString & ReplayName,const bool bKeep,const int32 UserIndex,const FKeepReplayCallback & Result)
```

[Разбор связанной реализации](symbols-1497.md#sym-1496244)

<a id="sym-1496325"></a>

## FSaveGameNetworkReplayStreamer::RenameReplayFriendlyNameSaved

Source/Runtime/NetworkReplayStreaming/SaveGameNetworkReplayStreaming/Public/SaveGameNetworkReplayStreaming.h, строка 65 · prototype

```
void FSaveGameNetworkReplayStreamer::RenameReplayFriendlyNameSaved(const FString & ReplayName,const FString & NewFriendlyName,const int32 UserIndex,const FRenameReplayCallback & Delegate) const
```

[Разбор связанной реализации](symbols-1497.md#sym-1496250)

<a id="sym-1496326"></a>

## FSaveGameNetworkReplayStreamer::RenameReplaySaved

Source/Runtime/NetworkReplayStreaming/SaveGameNetworkReplayStreaming/Public/SaveGameNetworkReplayStreaming.h, строка 66 · prototype

```
void FSaveGameNetworkReplayStreamer::RenameReplaySaved(const FString & ReplayName,const FString & NewName,const int32 UserIndex,const FRenameReplayCallback & Delegate)
```

[Разбор связанной реализации](symbols-1497.md#sym-1496256)

<a id="sym-1496327"></a>

## FSaveGameNetworkReplayStreamer::EnumerateEventsSaved

Source/Runtime/NetworkReplayStreaming/SaveGameNetworkReplayStreaming/Public/SaveGameNetworkReplayStreaming.h, строка 67 · prototype

```
void FSaveGameNetworkReplayStreamer::EnumerateEventsSaved(const FString & ReplayName,const FString & Group,const int32 UserIndex,const FEnumerateEventsCallback & Delegate) const
```

[Разбор связанной реализации](symbols-1497.md#sym-1496264)

<a id="sym-1496328"></a>

## FSaveGameNetworkReplayStreamer::RequestEventDataSaved

Source/Runtime/NetworkReplayStreaming/SaveGameNetworkReplayStreaming/Public/SaveGameNetworkReplayStreaming.h, строка 68 · prototype

```
void FSaveGameNetworkReplayStreamer::RequestEventDataSaved(const FString & ReplayName,const FString & EventID,const int32 UserIndex,const FRequestEventDataCallback & Delegate)
```

[Разбор связанной реализации](symbols-1497.md#sym-1496271)

<a id="sym-1496329"></a>

## FSaveGameNetworkReplayStreamer::RequestEventGroupDataSaved

Source/Runtime/NetworkReplayStreaming/SaveGameNetworkReplayStreaming/Public/SaveGameNetworkReplayStreaming.h, строка 69 · prototype

```
void FSaveGameNetworkReplayStreamer::RequestEventGroupDataSaved(const FString & ReplayName,const FString & Group,const int32 UserIndex,const FRequestEventGroupDataCallback & Delegate)
```

[Разбор связанной реализации](symbols-1497.md#sym-1496278)

<a id="sym-1496330"></a>

## FSaveGameNetworkReplayStreamer::StartStreaming_Internal

Source/Runtime/NetworkReplayStreaming/SaveGameNetworkReplayStreaming/Public/SaveGameNetworkReplayStreaming.h, строка 71 · prototype

```
void FSaveGameNetworkReplayStreamer::StartStreaming_Internal(const FStartStreamingParameters & Params,FStartStreamingResult & Result)
```

[Разбор связанной реализации](symbols-1497.md#sym-1496235)

<a id="sym-1496331"></a>

## FSaveGameNetworkReplayStreamer::DeleteFinishedStream_Internal

Source/Runtime/NetworkReplayStreaming/SaveGameNetworkReplayStreaming/Public/SaveGameNetworkReplayStreaming.h, строка 72 · prototype

```
void FSaveGameNetworkReplayStreamer::DeleteFinishedStream_Internal(const FString & ReplayName,const int32 UserIndex,FDeleteFinishedStreamResult & Result) const
```

[Разбор связанной реализации](symbols-1497.md#sym-1496241)

<a id="sym-1496332"></a>

## FSaveGameNetworkReplayStreamer::EnumerateStreams_Internal

Source/Runtime/NetworkReplayStreaming/SaveGameNetworkReplayStreaming/Public/SaveGameNetworkReplayStreaming.h, строка 73 · prototype

```
void FSaveGameNetworkReplayStreamer::EnumerateStreams_Internal(const FNetworkReplayVersion & ReplayVersion,const int32 UserIndex,const FString & MetaString,const TArray<FString> & ExtraParms,FEnumerateStreamsResult & Result)
```

[Разбор связанной реализации](symbols-1497.md#sym-1496260)

<a id="sym-1496333"></a>

## FSaveGameNetworkReplayStreamer::KeepReplay_Internal

Source/Runtime/NetworkReplayStreaming/SaveGameNetworkReplayStreaming/Public/SaveGameNetworkReplayStreaming.h, строка 74 · prototype

```
void FSaveGameNetworkReplayStreamer::KeepReplay_Internal(const FString & ReplayName,const bool bKeep,const int32 UserIndex,FKeepReplayResult & Result)
```

[Разбор связанной реализации](symbols-1497.md#sym-1496247)

<a id="sym-1496334"></a>

## FSaveGameNetworkReplayStreamer::RenameReplayFriendlyName_Internal

Source/Runtime/NetworkReplayStreaming/SaveGameNetworkReplayStreaming/Public/SaveGameNetworkReplayStreaming.h, строка 75 · prototype

```
void FSaveGameNetworkReplayStreamer::RenameReplayFriendlyName_Internal(const FString & ReplayName,const FString & NewFriendlyName,const int32 UserIndex,FRenameReplayResult & Result) const
```

[Разбор связанной реализации](symbols-1497.md#sym-1496253)

<a id="sym-1496335"></a>

## FSaveGameNetworkReplayStreamer::EnumerateEvents_Internal

Source/Runtime/NetworkReplayStreaming/SaveGameNetworkReplayStreaming/Public/SaveGameNetworkReplayStreaming.h, строка 76 · prototype

```
void FSaveGameNetworkReplayStreamer::EnumerateEvents_Internal(const FString & ReplayName,const FString & Group,const int32 UserIndex,FEnumerateEventsResult & Result) const
```

[Разбор связанной реализации](symbols-1497.md#sym-1496267)

<a id="sym-1496336"></a>

## FSaveGameNetworkReplayStreamer::RequestEventData_Internal

Source/Runtime/NetworkReplayStreaming/SaveGameNetworkReplayStreaming/Public/SaveGameNetworkReplayStreaming.h, строка 77 · prototype

```
void FSaveGameNetworkReplayStreamer::RequestEventData_Internal(const FString & ReplayName,const FString & EventID,const int32 UserIndex,FRequestEventDataResult & Result)
```

[Разбор связанной реализации](symbols-1497.md#sym-1496274)

<a id="sym-1496337"></a>

## FSaveGameNetworkReplayStreamer::RequestEventGroupData_Internal

Source/Runtime/NetworkReplayStreaming/SaveGameNetworkReplayStreaming/Public/SaveGameNetworkReplayStreaming.h, строка 78 · prototype

```
void FSaveGameNetworkReplayStreamer::RequestEventGroupData_Internal(const FString & ReplayName,const FString & Group,const int32 UserIndex,FRequestEventGroupDataResult & Result)
```

[Разбор связанной реализации](symbols-1497.md#sym-1496281)

<a id="sym-1496338"></a>

## FSaveGameNetworkReplayStreamer::StreamNameToSanitizedNames

Source/Runtime/NetworkReplayStreaming/SaveGameNetworkReplayStreaming/Public/SaveGameNetworkReplayStreaming.h, строка 108 · prototype

```
bool FSaveGameNetworkReplayStreamer::StreamNameToSanitizedNames(const FString & StreamName,FSaveGameSanitizedNames & OutSanitizedNames) const
```

[Разбор связанной реализации](symbols-1497.md#sym-1496288)

<a id="sym-1496339"></a>

## FSaveGameNetworkReplayStreamer::ReplayIndexToSanitizedNames

Source/Runtime/NetworkReplayStreaming/SaveGameNetworkReplayStreaming/Public/SaveGameNetworkReplayStreaming.h, строка 109 · prototype

```
void FSaveGameNetworkReplayStreamer::ReplayIndexToSanitizedNames(const int32 ReplayIndex,FSaveGameSanitizedNames & OutSanitizedNames) const
```

[Разбор связанной реализации](symbols-1497.md#sym-1496289)

<a id="sym-1496340"></a>

## FSaveGameNetworkReplayStreamer::ReadMetaDataFromLocalStream

Source/Runtime/NetworkReplayStreaming/SaveGameNetworkReplayStreaming/Public/SaveGameNetworkReplayStreaming.h, строка 111 · prototype

```
bool FSaveGameNetworkReplayStreamer::ReadMetaDataFromLocalStream(FArchive & Archive,FSaveGameMetaData & OutMetaData) const
```

[Разбор связанной реализации](symbols-1497.md#sym-1496282)

<a id="sym-1496341"></a>

## FSaveGameNetworkReplayStreamer::ReadMetaDataFromSaveGame

Source/Runtime/NetworkReplayStreaming/SaveGameNetworkReplayStreaming/Public/SaveGameNetworkReplayStreaming.h, строка 112 · prototype

```
bool FSaveGameNetworkReplayStreamer::ReadMetaDataFromSaveGame(class ISaveGameSystem & SaveGameSystem,const FSaveGameSanitizedNames & SanitizedNames,const int32 UserIndex,FSaveGameMetaData & OutMetaData,FStreamingResultBase & OutResult) const
```

[Разбор связанной реализации](symbols-1497.md#sym-1496283)

<a id="sym-1496342"></a>

## FSaveGameNetworkReplayStreamer::PopulateStreamInfoFromMetaData

Source/Runtime/NetworkReplayStreaming/SaveGameNetworkReplayStreaming/Public/SaveGameNetworkReplayStreaming.h, строка 113 · prototype

```
void FSaveGameNetworkReplayStreamer::PopulateStreamInfoFromMetaData(const FSaveGameMetaData & MetaData,FNetworkReplayStreamInfo & OutStreamInfo) const
```

[Разбор связанной реализации](symbols-1497.md#sym-1496284)

<a id="sym-1496343"></a>

## FSaveGameNetworkReplayStreamer::SerializeMetaData

Source/Runtime/NetworkReplayStreaming/SaveGameNetworkReplayStreaming/Public/SaveGameNetworkReplayStreaming.h, строка 115 · prototype

```
bool FSaveGameNetworkReplayStreamer::SerializeMetaData(FArchive & Archive,FSaveGameMetaData & MetaData) const
```

[Разбор связанной реализации](symbols-1497.md#sym-1496285)

<a id="sym-1496344"></a>

## FSaveGameNetworkReplayStreamer::SerializeVersionedMetaData

Source/Runtime/NetworkReplayStreaming/SaveGameNetworkReplayStreaming/Public/SaveGameNetworkReplayStreaming.h, строка 116 · prototype

```
bool FSaveGameNetworkReplayStreamer::SerializeVersionedMetaData(FArchive & Archive,FSaveGameMetaData & MetaData) const
```

[Разбор связанной реализации](symbols-1497.md#sym-1496286)

<a id="sym-1496345"></a>

## FSaveGameNetworkReplayStreamer::IsSaveGameFileName

Source/Runtime/NetworkReplayStreaming/SaveGameNetworkReplayStreaming/Public/SaveGameNetworkReplayStreaming.h, строка 119 · prototype

```
bool FSaveGameNetworkReplayStreamer::IsSaveGameFileName(const FString & ReplayName) const
```

[Разбор связанной реализации](symbols-1497.md#sym-1496287)

Комментарий исходника

```
Returns whether the input name corresponds to a save game.
```

<a id="sym-1496346"></a>

## FSaveGameNetworkReplayStreamer::GetReplayIndexFromName

Source/Runtime/NetworkReplayStreaming/SaveGameNetworkReplayStreaming/Public/SaveGameNetworkReplayStreaming.h, строка 121 · prototype

```
int32 FSaveGameNetworkReplayStreamer::GetReplayIndexFromName(const FString & ReplayName) const
```

[Разбор связанной реализации](symbols-1497.md#sym-1496290)

<a id="sym-1496347"></a>

## FSaveGameNetworkReplayStreamer::GetFullPlaybackName

Source/Runtime/NetworkReplayStreaming/SaveGameNetworkReplayStreaming/Public/SaveGameNetworkReplayStreaming.h, строка 123 · prototype

```
FString FSaveGameNetworkReplayStreamer::GetFullPlaybackName() const
```

[Разбор связанной реализации](symbols-1497.md#sym-1496291)

<a id="sym-1496348"></a>

## FSaveGameNetworkReplayStreamer::GetLocalPlaybackName

Source/Runtime/NetworkReplayStreaming/SaveGameNetworkReplayStreaming/Public/SaveGameNetworkReplayStreaming.h, строка 124 · prototype

```
FString FSaveGameNetworkReplayStreamer::GetLocalPlaybackName() const
```

[Разбор связанной реализации](symbols-1497.md#sym-1496292)

<a id="sym-1496349"></a>

## FSaveGameNetworkReplayStreamer::GetAdditionalRelativeDemoPaths

Source/Runtime/NetworkReplayStreaming/SaveGameNetworkReplayStreaming/Public/SaveGameNetworkReplayStreaming.h, строка 126 · prototype

```
TArrayView<const FString> FSaveGameNetworkReplayStreamer::GetAdditionalRelativeDemoPaths() const
```

[Разбор связанной реализации](symbols-1497.md#sym-1496293)

<a id="sym-1496350"></a>

## FSaveGameNetworkReplayStreamer::GetSaveGameOption

Source/Runtime/NetworkReplayStreaming/SaveGameNetworkReplayStreaming/Public/SaveGameNetworkReplayStreaming.h, строка 149 · function

```
bool FSaveGameNetworkReplayStreamer::GetSaveGameOption(const FSaveGameOptionInfo & OptionInfo,FString & OptionValue) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 149–149

```
149 Возвращает false
```

<a id="sym-1496351"></a>

## FSaveGameNetworkReplayStreamer::GetDefaultDemoSavePath

Source/Runtime/NetworkReplayStreaming/SaveGameNetworkReplayStreaming/Public/SaveGameNetworkReplayStreaming.h, строка 155 · prototype

```
const FString & FSaveGameNetworkReplayStreamer::GetDefaultDemoSavePath()
```

[Разбор связанной реализации](symbols-1497.md#sym-1496294)

<a id="sym-1496352"></a>

## FSaveGameNetworkReplayStreamer::GetTempDemoRelativeSavePath

Source/Runtime/NetworkReplayStreaming/SaveGameNetworkReplayStreaming/Public/SaveGameNetworkReplayStreaming.h, строка 156 · prototype

```
const FString & FSaveGameNetworkReplayStreamer::GetTempDemoRelativeSavePath()
```

[Разбор связанной реализации](symbols-1497.md#sym-1496295)

<a id="sym-1496353"></a>

## FSaveGameNetworkReplayStreamer::GetDefaultPlaybackName

Source/Runtime/NetworkReplayStreaming/SaveGameNetworkReplayStreaming/Public/SaveGameNetworkReplayStreaming.h, строка 157 · prototype

```
const FString & FSaveGameNetworkReplayStreamer::GetDefaultPlaybackName()
```

[Разбор связанной реализации](symbols-1497.md#sym-1496296)

<a id="sym-1496354"></a>

## FSaveGameNetworkReplayStreamer::WrapGetSaveGameOption

Source/Runtime/NetworkReplayStreaming/SaveGameNetworkReplayStreaming/Public/SaveGameNetworkReplayStreaming.h, строка 161 · prototype

```
TFunction<bool (const TCHAR *,EGameDelegates_SaveGame,FString &)> FSaveGameNetworkReplayStreamer::WrapGetSaveGameOption() const
```

[Разбор связанной реализации](symbols-1497.md#sym-1496297)

<a id="sym-1496355"></a>

## FSaveGameNetworkReplayStreamingFactory::StartupModule

Source/Runtime/NetworkReplayStreaming/SaveGameNetworkReplayStreaming/Public/SaveGameNetworkReplayStreaming.h, строка 173 · prototype

```
void FSaveGameNetworkReplayStreamingFactory::StartupModule()
```

Реализация для этой записи пока не установлена.

<a id="sym-1496356"></a>

## FSaveGameNetworkReplayStreamingFactory::CreateReplayStreamer

Source/Runtime/NetworkReplayStreaming/SaveGameNetworkReplayStreaming/Public/SaveGameNetworkReplayStreaming.h, строка 175 · prototype

```
TSharedPtr<INetworkReplayStreamer> FSaveGameNetworkReplayStreamingFactory::CreateReplayStreamer()
```

[Разбор связанной реализации](symbols-1497.md#sym-1496300)

<a id="sym-1496357"></a>

## FIPv4Address::ToString

Source/Runtime/Networking/Private/IPv4/IPv4Address.cpp, строка 17 · function

```
FString FIPv4Address::ToString() const
```

AST · строки 17–20

```
19 Возвращает FString::Printf(TEXT("%i.%i.%i.%i"), A, B, C, D)
```

<a id="sym-1496358"></a>

## FIPv4Address::Parse

Source/Runtime/Networking/Private/IPv4/IPv4Address.cpp, строка 26 · function

```
bool FIPv4Address::Parse(const FString & AddressString,FIPv4Address & OutAddress)
```

AST · строки 26–52

```
28 Объявляет — TArray<FString> Tokens;
30 Если (AddressString.ParseIntoArray(Tokens, TEXT("."), false) == 4)
32   Объявляет — const int32 A = FCString::Atoi(*Tokens[0]);
33   Объявляет — const int32 B = FCString::Atoi(*Tokens[1]);
34   Объявляет — const int32 C = FCString::Atoi(*Tokens[2]);
35   Объявляет — const int32 D = FCString::Atoi(*Tokens[3]);
37   Если (A < 0 || A > MAX_uint8 || B < 0 || B > MAX_uint8 || C < 0 || C > MAX_uint8 || D < 0 || D > MAX_uint8)
40     Возвращает false
43   Записывает в OutAddress.A значение static_cast<uint8>(A)
44   Записывает в OutAddress.B значение static_cast<uint8>(B)
45   Записывает в OutAddress.C значение static_cast<uint8>(C)
46   Записывает в OutAddress.D значение static_cast<uint8>(D)
48   Возвращает true
51 Возвращает false
```

<a id="sym-1496359"></a>

## FIPv4Endpoint::ToString

Source/Runtime/Networking/Private/IPv4/IPv4Endpoint.cpp, строка 17 · function

```
FString FIPv4Endpoint::ToString() const
```

AST · строки 17–20

```
19 Возвращает FString::Printf(TEXT("%s:%i"), *Address.ToString(), Port)
```

<a id="sym-1496360"></a>

## FIPv4Endpoint::Initialize

Source/Runtime/Networking/Private/IPv4/IPv4Endpoint.cpp, строка 26 · function

```
void FIPv4Endpoint::Initialize()
```

AST · строки 26–29

```
28 Записывает в CachedSocketSubsystem значение ISocketSubsystem::Get(PLATFORM_SOCKETSUBSYSTEM)
```

<a id="sym-1496361"></a>

## FIPv4Endpoint::Parse

Source/Runtime/Networking/Private/IPv4/IPv4Endpoint.cpp, строка 32 · function

```
bool FIPv4Endpoint::Parse(const FString & EndpointString,FIPv4Endpoint & OutEndpoint)
```

AST · строки 32–54

```
34 Объявляет — TArray<FString> Tokens;
36 Если (EndpointString.ParseIntoArray(Tokens, TEXT(":"), false) == 2)
38   Если (FIPv4Address::Parse(Tokens[0], OutEndpoint.Address))
40     Объявляет — const int32 Port = FCString::Atoi(*Tokens[1]);
42     Если (Port < 0 || Port > MAX_uint16)
44       Возвращает false
47     Записывает в OutEndpoint.Port значение static_cast<uint16>(Port)
49     Возвращает true
53 Возвращает false
```

<a id="sym-1496362"></a>

## FIPv4Endpoint::FromHostAndPort

Source/Runtime/Networking/Private/IPv4/IPv4Endpoint.cpp, строка 56 · function

```
bool FIPv4Endpoint::FromHostAndPort(const FString & HostAndPortString,FIPv4Endpoint & OutEndpoint)
```

AST · строки 56–86

```
58 Объявляет — FString Host;
59 Объявляет — FString Port;
60 Если (!HostAndPortString.Split(TEXT(":"), &Host, &Port, ESearchCase::IgnoreCase, ESearchDir::FromEnd))
62   Возвращает false
65 Вызывает Host.TrimStartAndEndInline()
66 Вызывает Port.TrimStartAndEndInline()
67 Если (Host.IsEmpty() || Port.IsEmpty())
69   Возвращает false
72 Объявляет — const FAddressInfoResult AddressInfo = ISocketSubsystem::Get(PLATFORM_SOCKETSUBSYSTEM)->GetAddressInfo( *Host, *Port, EAddressInfoFlags::NoResolveService, FNetworkProtocolTypes::IPv4, SOCKTYPE_Unknown);
78 Если (AddressInfo.ReturnCode != SE_NO_ERROR || AddressInfo.Results.Num() == 0)
80   Возвращает false
83 Объявляет — const FAddressInfoResultData& Result = AddressInfo.Results[0];
84 Записывает в OutEndpoint значение FIPv4Endpoint(Result.Address)
85 Возвращает true
```

<a id="sym-1496363"></a>

## FIPv4Subnet::ToString

Source/Runtime/Networking/Private/IPv4/IPv4Subnet.cpp, строка 9 · function

```
FString FIPv4Subnet::ToString() const
```

AST · строки 9–12

```
11 Возвращает FString::Printf(TEXT("%s/%s"), *Address.ToString(), *Mask.ToString())
```

<a id="sym-1496364"></a>

## FIPv4Subnet::Parse

Source/Runtime/Networking/Private/IPv4/IPv4Subnet.cpp, строка 18 · function

```
bool FIPv4Subnet::Parse(const FString & SubnetString,FIPv4Subnet & OutSubnet)
```

AST · строки 18–28

```
20 Объявляет — TArray<FString> Tokens;
22 Если (SubnetString.ParseIntoArray(Tokens, TEXT("/"), false) == 2)
24   Возвращает (FIPv4Address::Parse(Tokens[0], OutSubnet.Address) && FIPv4SubnetMask::Parse(Tokens[1], OutSubnet.Mask))
27 Возвращает false
```

<a id="sym-1496365"></a>

## FIPv4SubnetMask::ToString

Source/Runtime/Networking/Private/IPv4/IPv4SubnetMask.cpp, строка 9 · function

```
FString FIPv4SubnetMask::ToString() const
```

AST · строки 9–12

```
11 Возвращает FString::Printf(TEXT("%i.%i.%i.%i"), A, B, C, D)
```

<a id="sym-1496366"></a>

## FIPv4SubnetMask::Parse

Source/Runtime/Networking/Private/IPv4/IPv4SubnetMask.cpp, строка 18 · function

```
bool FIPv4SubnetMask::Parse(const FString & MaskString,FIPv4SubnetMask & OutMask)
```

AST · строки 18–44

```
20 Объявляет — TArray<FString> Tokens;
22 Если (MaskString.ParseIntoArray(Tokens, TEXT("."), false) == 4)
24   Объявляет — const int32 A = FCString::Atoi(*Tokens[0]);
25   Объявляет — const int32 B = FCString::Atoi(*Tokens[1]);
26   Объявляет — const int32 C = FCString::Atoi(*Tokens[2]);
27   Объявляет — const int32 D = FCString::Atoi(*Tokens[3]);
29   Если (A < 0 || A > MAX_uint8 || B < 0 || B > MAX_uint8 || C < 0 || C > MAX_uint8 || D < 0 || D > MAX_uint8)
32     Возвращает false
35   Записывает в OutMask.A значение static_cast<uint8>(A)
36   Записывает в OutMask.B значение static_cast<uint8>(B)
37   Записывает в OutMask.C значение static_cast<uint8>(C)
38   Записывает в OutMask.D значение static_cast<uint8>(D)
40   Возвращает true
43 Возвращает false
```

<a id="sym-1496367"></a>

## IMPLEMENT_MODULE

Source/Runtime/Networking/Private/NetworkingModule.cpp, строка 8 · prototype

```
IMPLEMENT_MODULE(FNetworkingModule,Networking)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1496368"></a>

## FNetworkingModule::StartupModule

Source/Runtime/Networking/Private/NetworkingModule.cpp, строка 14 · function

```
void FNetworkingModule::StartupModule()
```

Передаёт управление FIPv4Endpoint::Initialize без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 14–17

```
16 Вызывает FIPv4Endpoint::Initialize()
```

<a id="sym-1496369"></a>

## FNetworkingModule::ShutdownModule

Source/Runtime/Networking/Private/NetworkingModule.cpp, строка 20 · function

```
void FNetworkingModule::ShutdownModule()
```

AST · строки 20–22

```
21 Пустое тело функции.
```

<a id="sym-1496370"></a>

## FNetworkingModule::SupportsDynamicReloading

Source/Runtime/Networking/Private/NetworkingModule.cpp, строка 25 · function

```
bool FNetworkingModule::SupportsDynamicReloading()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 25–28

```
27 Возвращает false
```

<a id="sym-1496371"></a>

## FNetworkingModule::StartupModule

Source/Runtime/Networking/Private/NetworkingModule.h, строка 18 · prototype

```
void FNetworkingModule::StartupModule()
```

[Разбор связанной реализации](symbols-1497.md#sym-1496368)

<a id="sym-1496372"></a>

## FNetworkingModule::ShutdownModule

Source/Runtime/Networking/Private/NetworkingModule.h, строка 19 · prototype

```
void FNetworkingModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-1497.md#sym-1496369)

<a id="sym-1496373"></a>

## FNetworkingModule::SupportsDynamicReloading

Source/Runtime/Networking/Private/NetworkingModule.h, строка 20 · prototype

```
bool FNetworkingModule::SupportsDynamicReloading()
```

[Разбор связанной реализации](symbols-1497.md#sym-1496370)

<a id="sym-1496374"></a>

## FSteamEndpoint::ToString

Source/Runtime/Networking/Private/Steam/SteamEndpoint.cpp, строка 9 · function

```
FString FSteamEndpoint::ToString() const
```

AST · строки 9–12

```
11 Возвращает FString::Printf(TEXT("0x%llX:%i"), UniqueNetId, SteamChannel)
```

<a id="sym-1496375"></a>

## FIPv4AddressTest::RunTest

Source/Runtime/Networking/Private/Tests/IPv4AddressTest.cpp, строка 12 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FIPv4AddressTest,"System.Engine.Networking.IPv4.IPv4Address",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool FIPv4AddressTest::RunTest(const FString & Parameters)
```

AST · строки 12–105

```
15 Объявляет — FIPv4Address a1_1 = FIPv4Address(1, 2, 3, 4);
17 Вызывает TestEqual<uint8>(TEXT("Component A of 1.2.3.4 must be 1"), a1_1.A, 1)
18 Вызывает TestEqual<uint8>(TEXT("Component B of 1.2.3.4 must be 2"), a1_1.B, 2)
19 Вызывает TestEqual<uint8>(TEXT("Component C of 1.2.3.4 must be 3"), a1_1.C, 3)
20 Вызывает TestEqual<uint8>(TEXT("Component D of 1.2.3.4 must be 4"), a1_1.D, 4)
23 Объявляет — FIPv4Address a2_1 = FIPv4Address(169, 254, 0, 1);
24 Объявляет — FIPv4Address a2_2 = FIPv4Address(168, 254, 0, 1);
25 Объявляет — FIPv4Address a2_3 = FIPv4Address(169, 253, 0, 1);
27 Вызывает TestTrue(TEXT("169.254.0.1 must be a link local address"), a2_1.IsLinkLocal())
28 Вызывает TestFalse(TEXT("168.254.0.1 must not be a link local address"), a2_2.IsLinkLocal())
29 Вызывает TestFalse(TEXT("169.253.0.1 must not be a link local address"), a2_3.IsLinkLocal())
32 Объявляет — FIPv4Address a3_1 = FIPv4Address(127, 0, 0, 1);
33 Объявляет — FIPv4Address a3_2 = FIPv4Address(128, 0, 0, 1);
35 Вызывает TestTrue(TEXT("127.0.0.1 must be a loopback address"), a3_1.IsLoopbackAddress())
36 Вызывает TestFalse(TEXT("128.0.0.1 must not be a loopback address"), a3_2.IsLoopbackAddress())
39 Объявляет — FIPv4Address a4_1 = FIPv4Address(223, 255, 255, 255);
40 Объявляет — FIPv4Address a4_2 = FIPv4Address(224, 0, 0, 0);
41 Объявляет — FIPv4Address a4_3 = FIPv4Address(239, 255, 255, 255);
42 Объявляет — FIPv4Address a4_4 = FIPv4Address(240, 0, 0, 0);
44 Вызывает TestFalse(TEXT("223.255.255.255 must not be a multicast address"), a4_1.IsMulticastAddress())
45 Вызывает TestTrue(TEXT("224.0.0.0 must be a multicast address"), a4_2.IsMulticastAddress())
46 Вызывает TestTrue(TEXT("239.255.255.255 must be a multicast address"), a4_3.IsMulticastAddress())
47 Вызывает TestFalse(TEXT("240.0.0.0 must not be a multicast address"), a4_4.IsMulticastAddress())
50 Объявляет — FIPv4Address a5_1 = FIPv4Address(1, 2, 3, 4);
52 Вызывает TestEqual<FString>(TEXT("String conversion (1.2.3.4)"), a5_1.ToString(), TEXT("1.2.3.4"))
55 Объявляет — FIPv4Address a6_1 = FIPv4Address(1, 2, 3, 4);
56 Объявляет — FIPv4Address a6_2;
58 Вызывает TestTrue(TEXT("Parsing valid strings must succeed (1.2.3.4)"), FIPv4Address::Parse(TEXT("1.2.3.4"), a6_2))
59 Вызывает TestEqual(TEXT("Parsing valid strings must result in correct value (1.2.3.4)"), a6_2, a6_1)
62 Объявляет — FIPv4Address a7_1;
64 Вызывает TestFalse(TEXT("Parsing invalid strings must fail (empty)"), FIPv4Address::Parse(TEXT(""), a7_1))
66 Вызывает TestFalse(TEXT("Parsing invalid strings must fail (1.2.3)"), FIPv4Address::Parse(TEXT("1.2.3"), a7_1))
68 Вызывает TestFalse(TEXT("Parsing invalid strings must fail (1.2.3.4.)"), FIPv4Address::Parse(TEXT("1.2.3.4."), a7_1))
69 Вызывает TestFalse(TEXT("Parsing invalid strings must fail (.1.2.3.4)"), FIPv4Address::Parse(TEXT(".1.2.3.4"), a7_1))
72 Объявляет — FIPv4Address a8_1 = FIPv4Address(10, 0, 0, 1);
73 Объявляет — FIPv4Address a8_2 = FIPv4Address(172, 16, 0, 1);
74 Объявляет — FIPv4Address a8_3 = FIPv4Address(172, 31, 0, 1);
75 Объявляет — FIPv4Address a8_4 = FIPv4Address(192, 168, 0, 1);
77 Вызывает TestTrue(TEXT("10.0.0.1 must be a site local address"), a8_1.IsSiteLocalAddress())
78 Вызывает TestTrue(TEXT("172.16.0.1 must be a site local address"), a8_2.IsSiteLocalAddress())
79 Вызывает TestTrue(TEXT("172.31.0.1 must be a site local address"), a8_3.IsSiteLocalAddress())
80 Вызывает TestTrue(TEXT("192.168.0.1 must be a site local address"), a8_4.IsSiteLocalAddress())
82 Объявляет — FIPv4Address a8_5 = FIPv4Address(11, 0, 0, 1);
83 Объявляет — FIPv4Address a8_6 = FIPv4Address(173, 16, 0, 1);
84 Объявляет — FIPv4Address a8_7 = FIPv4Address(172, 32, 0, 1);
85 Объявляет — FIPv4Address a8_8 = FIPv4Address(193, 168, 0, 1);
86 Объявляет — FIPv4Address a8_9 = FIPv4Address(192, 169, 0, 1);
88 Вызывает TestFalse(TEXT("11.0.0.1 must not be a site local address"), a8_5.IsSiteLocalAddress())
89 Вызывает TestFalse(TEXT("173.16.0.1 must not be a site local address"), a8_6.IsSiteLocalAddress())
90 Вызывает TestFalse(TEXT("172.32.0.1 must not be a site local address"), a8_7.IsSiteLocalAddress())
91 Вызывает TestFalse(TEXT("193.168.0.1 must not be a site local address"), a8_8.IsSiteLocalAddress())
92 Вызывает TestFalse(TEXT("192.169.0.1 must not be a site local address"), a8_9.IsSiteLocalAddress())
95 Ветка препроцессора — #if PLATFORM_LITTLE_ENDIAN
96   Объявляет — FIPv4Address a9_1(3232235521);
97   Ветка препроцессора — #else
98     Объявляет — FIPv4Address a9_1(16820416);
100 Объявляет — FIPv4Address a9_2(192, 168, 0, 1);
102 Вызывает TestEqual<FIPv4Address>(TEXT("Host byte order constructor must yield correct components"), a9_1, a9_2)
104 Возвращает true
```

<a id="sym-1496376"></a>

## FTcpListener::FTcpListener

Source/Runtime/Networking/Public/Common/TcpListener.h, строка 39 · function

```
FTcpListener::FTcpListener(const FIPv4Endpoint & LocalEndpoint,const FTimespan & InSleepTime=FTimespan::FromSeconds (1),bool bInReusable=true)
```

AST · строки 39–48

```
40 Инициализирует — : bDeleteSocket(true) , Endpoint(LocalEndpoint) , SleepTime(InSleepTime) , Socket(nullptr) , bStopping(false) , bSocketReusable(bInReusable)
47 Записывает в Thread значение FRunnableThread::Create(this, TEXT("FTcpListener"), 8 * 1024, TPri_Normal)
```

<a id="sym-1496377"></a>

## FTcpListener::FTcpListener

Source/Runtime/Networking/Public/Common/TcpListener.h, строка 57 · function

```
FTcpListener::FTcpListener(FSocket & InSocket,const FTimespan & InSleepTime=FTimespan::FromSeconds (1),bool bInReusable=true)
```

AST · строки 57–69

```
58 Инициализирует — : bDeleteSocket(false) , SleepTime(InSleepTime) , Socket(&InSocket) , bStopping(false) , bSocketReusable(bInReusable)
64 Объявляет — TSharedRef<FInternetAddr> LocalAddress = ISocketSubsystem::Get(PLATFORM_SOCKETSUBSYSTEM)->CreateInternetAddr();
65 Вызывает Socket->GetAddress(*LocalAddress)
66 Записывает в Endpoint значение FIPv4Endpoint(LocalAddress)
68 Записывает в Thread значение FRunnableThread::Create(this, TEXT("FTcpListener"), 8 * 1024, TPri_Normal)
```

<a id="sym-1496378"></a>

## FTcpListener::~FTcpListener

Source/Runtime/Networking/Public/Common/TcpListener.h, строка 72 · function

```
FTcpListener::~FTcpListener()
```

AST · строки 72–85

```
74 Если (Thread != nullptr)
76   Вызывает Thread->Kill(true)
77   Операция — delete Thread
80 Если (bDeleteSocket && (Socket != nullptr))
82   Вызывает ISocketSubsystem::Get(PLATFORM_SOCKETSUBSYSTEM)->DestroySocket(Socket)
83   Записывает в Socket значение nullptr
```

<a id="sym-1496379"></a>

## FTcpListener::GetLocalEndpoint

Source/Runtime/Networking/Public/Common/TcpListener.h, строка 94 · function

```
const FIPv4Endpoint & FTcpListener::GetLocalEndpoint() const
```

Границы Ctags · строки 94–97

```
96 Возвращает Endpoint
```

<a id="sym-1496380"></a>

## FTcpListener::GetSocket

Source/Runtime/Networking/Public/Common/TcpListener.h, строка 104 · function

```
FSocket * FTcpListener::GetSocket() const
```

AST · строки 104–107

```
106 Возвращает Socket
```

<a id="sym-1496381"></a>

## FTcpListener::IsActive

Source/Runtime/Networking/Public/Common/TcpListener.h, строка 114 · function

```
bool FTcpListener::IsActive() const
```

AST · строки 114–117

```
116 Возвращает ((Socket != nullptr) && !bStopping)
```

<a id="sym-1496382"></a>

## FTcpListener::OnConnectionAccepted

Source/Runtime/Networking/Public/Common/TcpListener.h, строка 129 · function

```
FOnTcpListenerConnectionAccepted & FTcpListener::OnConnectionAccepted()
```

Границы Ctags · строки 129–132

```
131 Возвращает ConnectionAcceptedDelegate
```

<a id="sym-1496383"></a>

## FTcpListener::Init

Source/Runtime/Networking/Public/Common/TcpListener.h, строка 138 · function

```
bool FTcpListener::Init()
```

AST · строки 138–150

```
140 Если (Socket == nullptr)
142   Записывает в Socket значение FTcpSocketBuilder(TEXT("FTcpListener server")) .AsReusable(bSocketReusable) .BoundToEndpoint(Endpoint) .Listening(8) .WithSendBufferSize(2 * 1024 * 1024)
149 Возвращает (Socket != nullptr)
```

<a id="sym-1496384"></a>

## FTcpListener::Run

Source/Runtime/Networking/Public/Common/TcpListener.h, строка 152 · function

```
uint32 FTcpListener::Run()
```

AST · строки 152–197

```
154 Объявляет — TSharedRef<FInternetAddr> RemoteAddress = ISocketSubsystem::Get(PLATFORM_SOCKETSUBSYSTEM)->CreateInternetAddr();
156 Объявляет — const bool bHasZeroSleepTime = (SleepTime == FTimespan::Zero());
158 Цикл с условием — while (!bStopping)
160   Объявляет — bool Pending = false;
163   Если (Socket->WaitForPendingConnection(Pending, SleepTime))
165     Если (Pending)
167       Объявляет — FSocket* ConnectionSocket = Socket->Accept(*RemoteAddress, TEXT("FTcpListener client"));
169       Если (ConnectionSocket != nullptr)
171         Объявляет — bool Accepted = false;
173         Если (ConnectionAcceptedDelegate.IsBound())
175           Записывает в Accepted значение ConnectionAcceptedDelegate.Execute(ConnectionSocket, FIPv4Endpoint(RemoteAddress))
178         Если (!Accepted)
180           Вызывает ConnectionSocket->Close()
181           Вызывает ISocketSubsystem::Get(PLATFORM_SOCKETSUBSYSTEM)->DestroySocket(ConnectionSocket)
185     Иначе
185       Если (bHasZeroSleepTime)
187         Вызывает FPlatformProcess::Sleep(0.f)
190   Иначе
192     Вызывает FPlatformProcess::Sleep(static_cast<float>(SleepTime.GetSeconds()))
196 Возвращает 0
```

<a id="sym-1496385"></a>

## FTcpListener::Stop

Source/Runtime/Networking/Public/Common/TcpListener.h, строка 199 · function

```
void FTcpListener::Stop()
```

Выполняет присваивание bStopping из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 199–202

```
201 Записывает в bStopping значение true
```

<a id="sym-1496386"></a>

## FTcpListener::Exit

Source/Runtime/Networking/Public/Common/TcpListener.h, строка 204 · function

```
void FTcpListener::Exit()
```

AST · строки 204–204

```
204 Пустое тело функции.
```

<a id="sym-1496387"></a>

## FTcpSocketBuilder::FTcpSocketBuilder

Source/Runtime/Networking/Public/Common/TcpSocketBuilder.h, строка 27 · function

```
FTcpSocketBuilder::FTcpSocketBuilder(const FString & InDescription)
```

AST · строки 27–38

```
28 Инициализирует — : Blocking(false) , Bound(false) , BoundEndpoint(FIPv4Address::Any, 0) , Description(InDescription) , Linger(false) , LingerTimeout(0) , Listen(false) , ReceiveBufferSize(0) , Reusable(false) , SendBufferSize(0)
38 Пустое тело функции.
```

<a id="sym-1496388"></a>

## FTcpSocketBuilder::AsBlocking

Source/Runtime/Networking/Public/Common/TcpSocketBuilder.h, строка 48 · function

```
FTcpSocketBuilder FTcpSocketBuilder::AsBlocking()
```

AST · строки 48–53

```
50 Записывает в Blocking значение true
52 Возвращает *this
```

<a id="sym-1496389"></a>

## FTcpSocketBuilder::AsNonBlocking

Source/Runtime/Networking/Public/Common/TcpSocketBuilder.h, строка 61 · function

```
FTcpSocketBuilder FTcpSocketBuilder::AsNonBlocking()
```

AST · строки 61–66

```
63 Записывает в Blocking значение false
65 Возвращает *this
```

<a id="sym-1496390"></a>

## FTcpSocketBuilder::AsReusable

Source/Runtime/Networking/Public/Common/TcpSocketBuilder.h, строка 74 · function

```
FTcpSocketBuilder FTcpSocketBuilder::AsReusable()
```

AST · строки 74–79

```
76 Записывает в Reusable значение true
78 Возвращает *this
```

<a id="sym-1496391"></a>

## FTcpSocketBuilder::AsReusable

Source/Runtime/Networking/Public/Common/TcpSocketBuilder.h, строка 88 · function

```
FTcpSocketBuilder FTcpSocketBuilder::AsReusable(bool bInReusable)
```

AST · строки 88–93

```
90 Записывает в Reusable значение bInReusable
92 Возвращает *this
```

<a id="sym-1496392"></a>

## FTcpSocketBuilder::BoundToAddress

Source/Runtime/Networking/Public/Common/TcpSocketBuilder.h, строка 105 · function

```
FTcpSocketBuilder FTcpSocketBuilder::BoundToAddress(const FIPv4Address & Address)
```

AST · строки 105–111

```
107 Записывает в BoundEndpoint значение FIPv4Endpoint(Address, BoundEndpoint.Port)
108 Записывает в Bound значение true
110 Возвращает *this
```

<a id="sym-1496393"></a>

## FTcpSocketBuilder::BoundToEndpoint

Source/Runtime/Networking/Public/Common/TcpSocketBuilder.h, строка 120 · function

```
FTcpSocketBuilder FTcpSocketBuilder::BoundToEndpoint(const FIPv4Endpoint & Endpoint)
```

AST · строки 120–126

```
122 Записывает в BoundEndpoint значение Endpoint
123 Записывает в Bound значение true
125 Возвращает *this
```

<a id="sym-1496394"></a>

## FTcpSocketBuilder::BoundToPort

Source/Runtime/Networking/Public/Common/TcpSocketBuilder.h, строка 138 · function

```
FTcpSocketBuilder FTcpSocketBuilder::BoundToPort(uint16 Port)
```

AST · строки 138–144

```
140 Записывает в BoundEndpoint значение FIPv4Endpoint(BoundEndpoint.Address, Port)
141 Записывает в Bound значение true
143 Возвращает *this
```

<a id="sym-1496395"></a>

## FTcpSocketBuilder::Lingering

Source/Runtime/Networking/Public/Common/TcpSocketBuilder.h, строка 152 · function

```
FTcpSocketBuilder FTcpSocketBuilder::Lingering(int32 Timeout)
```

AST · строки 152–158

```
154 Записывает в Linger значение true
155 Записывает в LingerTimeout значение Timeout
157 Возвращает *this
```

<a id="sym-1496396"></a>

## FTcpSocketBuilder::Listening

Source/Runtime/Networking/Public/Common/TcpSocketBuilder.h, строка 166 · function

```
FTcpSocketBuilder FTcpSocketBuilder::Listening(int32 MaxBacklog)
```

AST · строки 166–172

```
168 Записывает в Listen значение true
169 Записывает в ListenBacklog значение MaxBacklog
171 Возвращает *this
```

<a id="sym-1496397"></a>

## FTcpSocketBuilder::WithReceiveBufferSize

Source/Runtime/Networking/Public/Common/TcpSocketBuilder.h, строка 184 · function

```
FTcpSocketBuilder FTcpSocketBuilder::WithReceiveBufferSize(int32 SizeInBytes)
```

AST · строки 184–189

```
186 Записывает в ReceiveBufferSize значение SizeInBytes
188 Возвращает *this
```

<a id="sym-1496398"></a>

## FTcpSocketBuilder::WithSendBufferSize

Source/Runtime/Networking/Public/Common/TcpSocketBuilder.h, строка 201 · function

```
FTcpSocketBuilder FTcpSocketBuilder::WithSendBufferSize(int32 SizeInBytes)
```

AST · строки 201–206

```
203 Записывает в SendBufferSize значение SizeInBytes
205 Возвращает *this
```

<a id="sym-1496399"></a>

## FTcpSocketBuilder::operator FSocket*

Source/Runtime/Networking/Public/Common/TcpSocketBuilder.h, строка 215 · function

```
FTcpSocketBuilder::operator FSocket*() const
```

Возвращает результат Build без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 215–218

```
217 Возвращает Build()
```

<a id="sym-1496400"></a>

## FTcpSocketBuilder::Build

Source/Runtime/Networking/Public/Common/TcpSocketBuilder.h, строка 225 · function

```
FSocket * FTcpSocketBuilder::Build() const
```

AST · строки 225–284

```
227 Объявляет — FSocket* Socket = nullptr;
229 Объявляет — ISocketSubsystem* SocketSubsystem = ISocketSubsystem::Get(PLATFORM_SOCKETSUBSYSTEM);
231 Если (SocketSubsystem != nullptr)
233   Объявляет — TSharedRef<FInternetAddr> BoundEndpointAddr = BoundEndpoint.ToInternetAddr();
234   Записывает в Socket значение SocketSubsystem->CreateSocket(NAME_Stream, *Description, BoundEndpointAddr->GetProtocolType())
236   Если (Socket != nullptr)
238     Объявляет — bool Error = !Socket->SetReuseAddr(Reusable) || !Socket->SetLinger(Linger, LingerTimeout) || !Socket->SetRecvErr();
242     Если (!Error)
244       Записывает в Error значение Bound && !Socket->Bind(*BoundEndpointAddr)
247     Если (!Error)
249       Записывает в Error значение Listen && !Socket->Listen(ListenBacklog)
252     Если (!Error)
254       Записывает в Error значение !Socket->SetNonBlocking(!Blocking)
257     Если (!Error)
259       Объявляет — int32 OutNewSize;
261       Если (ReceiveBufferSize > 0)
263         Вызывает Socket->SetReceiveBufferSize(ReceiveBufferSize, OutNewSize)
266       Если (SendBufferSize > 0)
268         Вызывает Socket->SetSendBufferSize(SendBufferSize, OutNewSize)
272     Если (Error)
274       Вызывает GLog->Logf(TEXT("FTcpSocketBuilder: Failed to create the socket %s as configured"), *Description)
276       Вызывает SocketSubsystem->DestroySocket(Socket)
278       Записывает в Socket значение nullptr
283 Возвращает Socket
```

<a id="sym-1496401"></a>

## FUdpSocketBuilder::FUdpSocketBuilder

Source/Runtime/Networking/Public/Common/UdpSocketBuilder.h, строка 26 · function

```
FUdpSocketBuilder::FUdpSocketBuilder(const FString & InDescription)
```

AST · строки 26–38

```
27 Инициализирует — : AllowBroadcast(false) , Blocking(false) , Bound(false) , BoundEndpoint(FIPv4Address::Any, 0) , Description(InDescription) , MulticastInterface(FIPv4Address::Any) , MulticastLoopback(false) , MulticastTtl(1) , ReceiveBufferSize(0) , Reusable(false) , SendBufferSize(0)
38 Пустое тело функции.
```

<a id="sym-1496402"></a>

## FUdpSocketBuilder::AsBlocking

Source/Runtime/Networking/Public/Common/UdpSocketBuilder.h, строка 48 · function

```
FUdpSocketBuilder & FUdpSocketBuilder::AsBlocking()
```

Границы Ctags · строки 48–53

```
50 Записывает в Blocking значение true
52 Возвращает *this
```

<a id="sym-1496403"></a>

## FUdpSocketBuilder::AsNonBlocking

Source/Runtime/Networking/Public/Common/UdpSocketBuilder.h, строка 61 · function

```
FUdpSocketBuilder & FUdpSocketBuilder::AsNonBlocking()
```

Границы Ctags · строки 61–66

```
63 Записывает в Blocking значение false
65 Возвращает *this
```

<a id="sym-1496404"></a>

## FUdpSocketBuilder::AsReusable

Source/Runtime/Networking/Public/Common/UdpSocketBuilder.h, строка 74 · function

```
FUdpSocketBuilder & FUdpSocketBuilder::AsReusable()
```

Границы Ctags · строки 74–79

```
76 Записывает в Reusable значение true
78 Возвращает *this
```

<a id="sym-1496405"></a>

## FUdpSocketBuilder::BoundToAddress

Source/Runtime/Networking/Public/Common/UdpSocketBuilder.h, строка 91 · function

```
FUdpSocketBuilder & FUdpSocketBuilder::BoundToAddress(const FIPv4Address & Address)
```

Границы Ctags · строки 91–97

```
93 Записывает в BoundEndpoint значение FIPv4Endpoint(Address, BoundEndpoint.Port)
94 Записывает в Bound значение true
96 Возвращает *this
```

<a id="sym-1496406"></a>

## FUdpSocketBuilder::BoundToEndpoint

Source/Runtime/Networking/Public/Common/UdpSocketBuilder.h, строка 106 · function

```
FUdpSocketBuilder & FUdpSocketBuilder::BoundToEndpoint(const FIPv4Endpoint & Endpoint)
```

Границы Ctags · строки 106–112

```
108 Записывает в BoundEndpoint значение Endpoint
109 Записывает в Bound значение true
111 Возвращает *this
```

<a id="sym-1496407"></a>

## FUdpSocketBuilder::BoundToPort

Source/Runtime/Networking/Public/Common/UdpSocketBuilder.h, строка 124 · function

```
FUdpSocketBuilder & FUdpSocketBuilder::BoundToPort(uint16 Port)
```

Границы Ctags · строки 124–130

```
126 Записывает в BoundEndpoint значение FIPv4Endpoint(BoundEndpoint.Address, Port)
127 Записывает в Bound значение true
129 Возвращает *this
```

<a id="sym-1496408"></a>

## FUdpSocketBuilder::JoinedToGroup

Source/Runtime/Networking/Public/Common/UdpSocketBuilder.h, строка 139 · function

```
FUdpSocketBuilder & FUdpSocketBuilder::JoinedToGroup(const FIPv4Address & GroupAddress)
```

Возвращает результат JoinedToGroup с аргументами GroupAddress, FIPv4Address::Any. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 139–142

```
141 Возвращает JoinedToGroup(GroupAddress, FIPv4Address::Any)
```

<a id="sym-1496409"></a>

## FUdpSocketBuilder::JoinedToGroup

Source/Runtime/Networking/Public/Common/UdpSocketBuilder.h, строка 152 · function

```
FUdpSocketBuilder & FUdpSocketBuilder::JoinedToGroup(const FIPv4Address & GroupAddress,const FIPv4Address & InterfaceAddress)
```

Границы Ctags · строки 152–157

```
154 Вызывает JoinedGroups.Add({ GroupAddress, InterfaceAddress })
156 Возвращает *this
```

<a id="sym-1496410"></a>

## FUdpSocketBuilder::WithBroadcast

Source/Runtime/Networking/Public/Common/UdpSocketBuilder.h, строка 164 · function

```
FUdpSocketBuilder & FUdpSocketBuilder::WithBroadcast()
```

Границы Ctags · строки 164–169

```
166 Записывает в AllowBroadcast значение true
168 Возвращает *this
```

<a id="sym-1496411"></a>

## FUdpSocketBuilder::WithMulticastLoopback

Source/Runtime/Networking/Public/Common/UdpSocketBuilder.h, строка 179 · function

```
FUdpSocketBuilder & FUdpSocketBuilder::WithMulticastLoopback()
```

Границы Ctags · строки 179–184

```
181 Записывает в MulticastLoopback значение true
183 Возвращает *this
```

<a id="sym-1496412"></a>

## FUdpSocketBuilder::WithMulticastTtl

Source/Runtime/Networking/Public/Common/UdpSocketBuilder.h, строка 193 · function

```
FUdpSocketBuilder & FUdpSocketBuilder::WithMulticastTtl(uint8 TimeToLive)
```

Границы Ctags · строки 193–198

```
195 Записывает в MulticastTtl значение TimeToLive
197 Возвращает *this
```

<a id="sym-1496413"></a>

## FUdpSocketBuilder::WithMulticastInterface

Source/Runtime/Networking/Public/Common/UdpSocketBuilder.h, строка 207 · function

```
FUdpSocketBuilder & FUdpSocketBuilder::WithMulticastInterface(const FIPv4Address & InterfaceAddress)
```

Границы Ctags · строки 207–212

```
209 Записывает в MulticastInterface значение InterfaceAddress
211 Возвращает *this
```

<a id="sym-1496414"></a>

## FUdpSocketBuilder::WithReceiveBufferSize

Source/Runtime/Networking/Public/Common/UdpSocketBuilder.h, строка 225 · function

```
FUdpSocketBuilder & FUdpSocketBuilder::WithReceiveBufferSize(int32 SizeInBytes)
```

Границы Ctags · строки 225–230

```
227 Записывает в ReceiveBufferSize значение SizeInBytes
229 Возвращает *this
```

<a id="sym-1496415"></a>

## FUdpSocketBuilder::WithSendBufferSize

Source/Runtime/Networking/Public/Common/UdpSocketBuilder.h, строка 242 · function

```
FUdpSocketBuilder & FUdpSocketBuilder::WithSendBufferSize(int32 SizeInBytes)
```

Границы Ctags · строки 242–247

```
244 Записывает в SendBufferSize значение SizeInBytes
246 Возвращает *this
```

<a id="sym-1496416"></a>

## FUdpSocketBuilder::operator FSocket*

Source/Runtime/Networking/Public/Common/UdpSocketBuilder.h, строка 256 · function

```
FUdpSocketBuilder::operator FSocket*() const
```

Возвращает результат Build без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 256–259

```
258 Возвращает Build()
```

<a id="sym-1496417"></a>

## FUdpSocketBuilder::Build

Source/Runtime/Networking/Public/Common/UdpSocketBuilder.h, строка 266 · function

```
FSocket * FUdpSocketBuilder::Build() const
```

AST · строки 266–404

```
269 Объявляет — ISocketSubsystem* SocketSubsystem = ISocketSubsystem::Get(PLATFORM_SOCKETSUBSYSTEM);
271 Если (SocketSubsystem == nullptr)
273   Вызывает GLog->Log(TEXT("FUdpSocketBuilder: Failed to load socket subsystem"))
274   Возвращает nullptr
278 Объявляет — TSharedRef<FInternetAddr> RemoteAddr = BoundEndpoint.ToInternetAddr();
279 Объявляет — FSocket* Socket = SocketSubsystem->CreateSocket(NAME_DGram, *Description, RemoteAddr->GetProtocolType());
281 Если (Socket == nullptr)
283   Вызывает GLog->Logf(TEXT("FUdpSocketBuilder: Failed to create socket %s"), *Description)
284   Возвращает nullptr
289 Если (!Socket->SetNonBlocking(!Blocking) || !Socket->SetReuseAddr(Reusable) || !Socket->SetBroadcast(AllowBroadcast) || !Socket->SetRecvErr())
294   Объявляет — const ESocketErrors SocketError = SocketSubsystem->GetLastErrorCode();
296   Вызывает GLog->Logf(TEXT("FUdpSocketBuilder: Failed to configure %s (blocking: %i, reusable: %i, broadcast: %i). Error code %d."), *Description, Blocking, Reusable, AllowBroadcast, int32(SocketError))
299   Вызывает SocketSubsystem->DestroySocket(Socket)
300   Возвращает nullptr
305 Если (Bound && !Socket->Bind(*RemoteAddr))
307   Объявляет — const ESocketErrors SocketError = SocketSubsystem->GetLastErrorCode();
309   Вызывает GLog->Logf(TEXT("FUdpSocketBuilder: Failed to bind %s to %s. Error code %d."), *Description, *BoundEndpoint.ToString(), int32(SocketError))
312   Вызывает SocketSubsystem->DestroySocket(Socket)
313   Возвращает nullptr
318 Если (!Socket->SetMulticastLoopback(MulticastLoopback) || !Socket->SetMulticastTtl(MulticastTtl))
320   Объявляет — const ESocketErrors SocketError = SocketSubsystem->GetLastErrorCode();
322   Вызывает GLog->Logf(TEXT("FUdpSocketBuilder: Failed to configure multicast for %s (loopback: %i, ttl: %i). Error code %d."), *Description, MulticastLoopback, MulticastTtl, int32(SocketError))
325   Вызывает SocketSubsystem->DestroySocket(Socket)
326   Возвращает nullptr
331 Объявляет — TSharedRef<FInternetAddr> MulticastAddress = SocketSubsystem->CreateInternetAddr(RemoteAddr->GetProtocolType());
332 Вызывает MulticastAddress->SetBroadcastAddress()
333 Объявляет — TSharedPtr<FInternetAddr> AddressToUse = nullptr;
335 Перебор — for (const auto& Group : JoinedGroups)
338   Если (Group.GroupAddress.IsSessionFrontendMulticast() && MulticastAddress->GetProtocolType() != FNetworkProtocolTypes::IPv4)
341     Записывает в AddressToUse значение MulticastAddress
343   Иначе
346     Записывает в AddressToUse значение FIPv4Endpoint(Group.GroupAddress, 0).ToInternetAddr()
349   Если (!Socket->JoinMulticastGroup(*AddressToUse, *FIPv4Endpoint(Group.InterfaceAddress, 0).ToInternetAddr()))
351     Объявляет — const ESocketErrors SocketError = SocketSubsystem->GetLastErrorCode();
353     Вызывает GLog->Logf(TEXT("FUdpSocketBuilder: Failed to subscribe %s to multicast group %s on interface %s. Error code %d."), *Description, *Group.GroupAddress.ToString(), *Group.InterfaceAddress.ToString(), int32(SocketError))
356     Вызывает SocketSubsystem->DestroySocket(Socket)
357     Возвращает nullptr
362 Если (MulticastInterface != FIPv4Address::Any)
364   Если (!Socket->SetMulticastInterface(*FIPv4Endpoint(MulticastInterface, 0).ToInternetAddr()))
366     Объявляет — const ESocketErrors SocketError = SocketSubsystem->GetLastErrorCode();
368     Вызывает GLog->Logf(TEXT("FUdpSocketBuilder: Failed to set multicast outgoing interface for %s to %s. Error code %d."), *Description, *MulticastInterface.ToString(), int32(SocketError))
371     Вызывает SocketSubsystem->DestroySocket(Socket)
372     Возвращает nullptr
378 Объявляет — int32 OutNewSize;
380 Если (ReceiveBufferSize > 0)
382   Если (!Socket->SetReceiveBufferSize(ReceiveBufferSize, OutNewSize))
384     Объявляет — const ESocketErrors SocketError = SocketSubsystem->GetLastErrorCode();
386     Вызывает GLog->Logf(TEXT("FUdpSocketBuilder: Warning - could not set receive buffer size to %d for %s. Error code %d."), ReceiveBufferSize, *Description, int32(SocketError))
391 Если (SendBufferSize > 0)
393   Если (!Socket->SetSendBufferSize(SendBufferSize, OutNewSize))
395     Объявляет — const ESocketErrors SocketError = SocketSubsystem->GetLastErrorCode();
397     Вызывает GLog->Logf(TEXT("FUdpSocketBuilder: Warning - could not set send buffer size to %d for %s. Error code %d."), SendBufferSize, *Description, int32(SocketError))
403 Возвращает Socket
```

<a id="sym-1496418"></a>

## DECLARE_DELEGATE_TwoParams

Source/Runtime/Networking/Public/Common/UdpSocketReceiver.h, строка 29 · prototype

```
DECLARE_DELEGATE_TwoParams(FOnSocketDataReceived,const FArrayReaderPtr &,const FIPv4Endpoint &)
```

Явное объявление · строки 29–29

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnSocketDataReceived,const FArrayReaderPtr &,const FIPv4Endpoint &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1496419"></a>

## FUdpSocketReceiver::FUdpSocketReceiver

Source/Runtime/Networking/Public/Common/UdpSocketReceiver.h, строка 48 · function

```
FUdpSocketReceiver::FUdpSocketReceiver(FSocket * InSocket,const FTimespan & InWaitTime,const TCHAR * InThreadName)
```

AST · строки 48–59

```
49 Инициализирует — : Socket(InSocket) , bStopping(false) , Thread(nullptr) , ThreadName(InThreadName) , WaitTime(InWaitTime)
55 Вызывает check(Socket != nullptr)
56 Вызывает check(Socket->GetSocketType() == SOCKTYPE_Datagram)
58 Записывает в SocketSubsystem значение ISocketSubsystem::Get(PLATFORM_SOCKETSUBSYSTEM)
```

<a id="sym-1496420"></a>

## FUdpSocketReceiver::~FUdpSocketReceiver

Source/Runtime/Networking/Public/Common/UdpSocketReceiver.h, строка 62 · function

```
FUdpSocketReceiver::~FUdpSocketReceiver()
```

AST · строки 62–69

```
64 Если (Thread != nullptr)
66   Вызывает Thread->Kill(true)
67   Операция — delete Thread
```

<a id="sym-1496421"></a>

## FUdpSocketReceiver::SetMaxReadBufferSize

Source/Runtime/Networking/Public/Common/UdpSocketReceiver.h, строка 74 · function

```
void FUdpSocketReceiver::SetMaxReadBufferSize(uint32 InMaxReadBufferSize)
```

Выполняет присваивание MaxReadBufferSize из InMaxReadBufferSize. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 74–77

```
76 Записывает в MaxReadBufferSize значение InMaxReadBufferSize
```

<a id="sym-1496422"></a>

## FUdpSocketReceiver::SetThreadStackSize

Source/Runtime/Networking/Public/Common/UdpSocketReceiver.h, строка 80 · function

```
void FUdpSocketReceiver::SetThreadStackSize(uint32 InTheadStackSize)
```

Выполняет присваивание ThreadStackSize из InTheadStackSize. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 80–83

```
82 Записывает в ThreadStackSize значение InTheadStackSize
```

<a id="sym-1496423"></a>

## FUdpSocketReceiver::Start

Source/Runtime/Networking/Public/Common/UdpSocketReceiver.h, строка 86 · function

```
void FUdpSocketReceiver::Start()
```

AST · строки 86–89

```
88 Записывает в Thread значение FRunnableThread::Create(this, *ThreadName, ThreadStackSize, TPri_AboveNormal, FPlatformAffinity::GetPoolThreadMask())
```

<a id="sym-1496424"></a>

## FUdpSocketReceiver::OnDataReceived

Source/Runtime/Networking/Public/Common/UdpSocketReceiver.h, строка 99 · function

```
FOnSocketDataReceived & FUdpSocketReceiver::OnDataReceived()
```

Границы Ctags · строки 99–103

```
101 Вызывает check(Thread == nullptr)
102 Возвращает DataReceivedDelegate
```

<a id="sym-1496425"></a>

## FUdpSocketReceiver::GetSingleThreadInterface

Source/Runtime/Networking/Public/Common/UdpSocketReceiver.h, строка 109 · function

```
FSingleThreadRunnable * FUdpSocketReceiver::GetSingleThreadInterface()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 109–112

```
111 Возвращает this
```

<a id="sym-1496426"></a>

## FUdpSocketReceiver::Init

Source/Runtime/Networking/Public/Common/UdpSocketReceiver.h, строка 114 · function

```
bool FUdpSocketReceiver::Init()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 114–117

```
116 Возвращает true
```

<a id="sym-1496427"></a>

## FUdpSocketReceiver::Run

Source/Runtime/Networking/Public/Common/UdpSocketReceiver.h, строка 119 · function

```
uint32 FUdpSocketReceiver::Run()
```

AST · строки 119–127

```
121 Цикл с условием — while (!bStopping.load(std::memory_order_acquire))
123   Вызывает Update(WaitTime)
126 Возвращает 0
```

<a id="sym-1496428"></a>

## FUdpSocketReceiver::Stop

Source/Runtime/Networking/Public/Common/UdpSocketReceiver.h, строка 129 · function

```
void FUdpSocketReceiver::Stop()
```

Передаёт управление bStopping.store с аргументами true, std::memory_order_release. Сам вызов записан как отдельная инструкция.

AST · строки 129–132

```
131 Вызывает bStopping.store(true, std::memory_order_release)
```

<a id="sym-1496429"></a>

## FUdpSocketReceiver::Exit

Source/Runtime/Networking/Public/Common/UdpSocketReceiver.h, строка 134 · function

```
void FUdpSocketReceiver::Exit()
```

AST · строки 134–134

```
134 Пустое тело функции.
```

<a id="sym-1496430"></a>

## FUdpSocketReceiver::Update

Source/Runtime/Networking/Public/Common/UdpSocketReceiver.h, строка 139 · function

```
void FUdpSocketReceiver::Update(const FTimespan & SocketWaitTime)
```

AST · строки 139–164

```
141 Если (!Socket->Wait(ESocketWaitConditions::WaitForRead, SocketWaitTime))
143   Завершает вызов без значения
146 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FUdpSocketReceiver_Update)
147 Объявляет — TSharedRef<FInternetAddr> Sender = SocketSubsystem->CreateInternetAddr();
148 Объявляет — uint32 Size;
150 Цикл с условием — while (Socket->HasPendingData(Size))
152   Объявляет — FArrayReaderPtr Reader = MakeShared<FArrayReader, ESPMode::ThreadSafe>(true);
153   Вызывает Reader->SetNumUninitialized(FMath::Min(Size, MaxReadBufferSize))
155   Объявляет — int32 Read = 0;
157   Если (Socket->RecvFrom(Reader->GetData(), Reader->Num(), Read, *Sender))
159     Вызывает ensure((uint32)Read <= MaxReadBufferSize)
160     Вызывает Reader->RemoveAt(Read, Reader->Num() - Read, EAllowShrinking::No)
161     Вызывает DataReceivedDelegate.ExecuteIfBound(Reader, FIPv4Endpoint(Sender))
```

<a id="sym-1496431"></a>

## FUdpSocketReceiver::Tick

Source/Runtime/Networking/Public/Common/UdpSocketReceiver.h, строка 170 · function

```
void FUdpSocketReceiver::Tick()
```

AST · строки 170–173

```
172 Вызывает Update(FTimespan::Zero())
```

<a id="sym-1496432"></a>

## FUdpSocketSender::FPacket::FPacket

Source/Runtime/Networking/Public/Common/UdpSocketSender.h, строка 35 · function

```
FUdpSocketSender::FPacket::FPacket()
```

AST · строки 35–35

```
35 Пустое тело функции.
```

<a id="sym-1496433"></a>

## FUdpSocketSender::FPacket::FPacket

Source/Runtime/Networking/Public/Common/UdpSocketSender.h, строка 38 · function

```
FUdpSocketSender::FPacket::FPacket(const TSharedRef<TArray<uint8>,ESPMode::ThreadSafe> & InData,const FIPv4Endpoint & InRecipient)
```

AST · строки 38–41

```
39 Инициализирует — : Data(InData) , Recipient(InRecipient)
41 Пустое тело функции.
```

<a id="sym-1496434"></a>

## FUdpSocketSender::FUdpSocketSender

Source/Runtime/Networking/Public/Common/UdpSocketSender.h, строка 52 · function

```
FUdpSocketSender::FUdpSocketSender(FSocket * InSocket,const TCHAR * ThreadDescription)
```

AST · строки 52–66

```
53 Инициализирует — : SendRate(0) , Socket(InSocket) , Stopping(false) , WaitTime(FTimespan::FromMilliseconds(100))
58 Вызывает check(Socket != nullptr)
59 Вызывает check(Socket->GetSocketType() == SOCKTYPE_Datagram)
61 Объявляет — int32 NewSize = 0;
62 Вызывает Socket->SetSendBufferSize(512 * 1024, NewSize)
64 Записывает в WorkEvent значение FPlatformProcess::GetSynchEventFromPool()
65 Записывает в Thread значение FRunnableThread::Create(this, ThreadDescription, 128 * 1024, TPri_AboveNormal, FPlatformAffinity::GetPoolThreadMask())
```

<a id="sym-1496435"></a>

## FUdpSocketSender::~FUdpSocketSender

Source/Runtime/Networking/Public/Common/UdpSocketSender.h, строка 69 · function

```
FUdpSocketSender::~FUdpSocketSender()
```

AST · строки 69–79

```
71 Если (Thread != nullptr)
73   Вызывает Thread->Kill(true)
74   Операция — delete Thread
77 Вызывает FPlatformProcess::ReturnSynchEventToPool(WorkEvent)
78 Записывает в WorkEvent значение nullptr
```

<a id="sym-1496436"></a>

## FUdpSocketSender::GetSendRate

Source/Runtime/Networking/Public/Common/UdpSocketSender.h, строка 88 · function

```
uint32 FUdpSocketSender::GetSendRate() const
```

AST · строки 88–91

```
90 Возвращает SendRate
```

<a id="sym-1496437"></a>

## FUdpSocketSender::GetThroughput

Source/Runtime/Networking/Public/Common/UdpSocketSender.h, строка 98 · function

```
uint32 FUdpSocketSender::GetThroughput() const
```

AST · строки 98–101

```
100 Возвращает Throughput
```

<a id="sym-1496438"></a>

## FUdpSocketSender::Send

Source/Runtime/Networking/Public/Common/UdpSocketSender.h, строка 110 · function

```
bool FUdpSocketSender::Send(const TSharedRef<TArray<uint8>,ESPMode::ThreadSafe> & Data,const FIPv4Endpoint & Recipient)
```

AST · строки 110–120

```
112 Если (!Stopping && SendQueue.Enqueue(FPacket(Data, Recipient)))
114   Вызывает WorkEvent->Trigger()
116   Возвращает true
119 Возвращает false
```

<a id="sym-1496439"></a>

## FUdpSocketSender::SetSendRate

Source/Runtime/Networking/Public/Common/UdpSocketSender.h, строка 128 · function

```
void FUdpSocketSender::SetSendRate(uint32 Rate)
```

Выполняет присваивание SendRate из Rate. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 128–131

```
130 Записывает в SendRate значение Rate
```

<a id="sym-1496440"></a>

## FUdpSocketSender::SetWaitTime

Source/Runtime/Networking/Public/Common/UdpSocketSender.h, строка 139 · function

```
void FUdpSocketSender::SetWaitTime(const FTimespan & Timespan)
```

Выполняет присваивание WaitTime из Timespan. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 139–142

```
141 Записывает в WaitTime значение Timespan
```

<a id="sym-1496441"></a>

## FUdpSocketSender::GetSingleThreadInterface

Source/Runtime/Networking/Public/Common/UdpSocketSender.h, строка 148 · function

```
FSingleThreadRunnable * FUdpSocketSender::GetSingleThreadInterface()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 148–151

```
150 Возвращает this
```

<a id="sym-1496442"></a>

## FUdpSocketSender::Init

Source/Runtime/Networking/Public/Common/UdpSocketSender.h, строка 153 · function

```
bool FUdpSocketSender::Init()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 153–156

```
155 Возвращает true
```

<a id="sym-1496443"></a>

## FUdpSocketSender::Run

Source/Runtime/Networking/Public/Common/UdpSocketSender.h, строка 158 · function

```
uint32 FUdpSocketSender::Run()
```

AST · строки 158–173

```
160 Цикл с условием — while (!Stopping)
162   Если (!Update(WaitTime))
164     Записывает в Stopping значение true
166     Возвращает 0
169   Вызывает WorkEvent->Wait(WaitTime)
172 Возвращает 0
```

<a id="sym-1496444"></a>

## FUdpSocketSender::Stop

Source/Runtime/Networking/Public/Common/UdpSocketSender.h, строка 175 · function

```
void FUdpSocketSender::Stop()
```

AST · строки 175–179

```
177 Записывает в Stopping значение true
178 Вызывает WorkEvent->Trigger()
```

<a id="sym-1496445"></a>

## FUdpSocketSender::Exit

Source/Runtime/Networking/Public/Common/UdpSocketSender.h, строка 181 · function

```
void FUdpSocketSender::Exit()
```

AST · строки 181–181

```
181 Пустое тело функции.
```

<a id="sym-1496446"></a>

## FUdpSocketSender::Update

Source/Runtime/Networking/Public/Common/UdpSocketSender.h, строка 191 · function

```
bool FUdpSocketSender::Update(const FTimespan & SocketWaitTime)
```

AST · строки 191–213

```
193 Цикл с условием — while (!SendQueue.IsEmpty())
195   Если (!Socket->Wait(ESocketWaitConditions::WaitForWrite, SocketWaitTime))
197     Выходит из ближайшего цикла или switch — break;
200   Объявляет — FPacket Packet;
201   Объявляет — int32 Sent = 0;
203   Вызывает SendQueue.Dequeue(Packet)
204   Вызывает Socket->SendTo(Packet.Data->GetData(), Packet.Data->Num(), Sent, *Packet.Recipient.ToInternetAddr())
206   Если (Sent != Packet.Data->Num())
208     Возвращает false
212 Возвращает true
```

<a id="sym-1496447"></a>

## FUdpSocketSender::Tick

Source/Runtime/Networking/Public/Common/UdpSocketSender.h, строка 219 · function

```
void FUdpSocketSender::Tick()
```

AST · строки 219–222

```
221 Вызывает Update(FTimespan::Zero())
```

<a id="sym-1496448"></a>

## INetworkingModule::INetworkingModule

Source/Runtime/Networking/Public/Interfaces/INetworkingModule.h, строка 16 · function

```
INetworkingModule::INetworkingModule()
```

AST · строки 16–16

```
16 Пустое тело функции.
```

<a id="sym-1496449"></a>

## FIPv4Address::FIPv4Address

Source/Runtime/Networking/Public/Interfaces/IPv4/IPv4Address.h, строка 41 · function

```
FIPv4Address::FIPv4Address()
```

AST · строки 41–41

```
41 Пустое тело функции.
```

<a id="sym-1496450"></a>

## FIPv4Address::FIPv4Address

Source/Runtime/Networking/Public/Interfaces/IPv4/IPv4Address.h, строка 53 · function

```
FIPv4Address::FIPv4Address(uint8 InA,uint8 InB,uint8 InC,uint8 InD)
```

Границы Ctags · строки 53–65

```
65 Пустое тело функции.
```

<a id="sym-1496451"></a>

## FIPv4Address::FIPv4Address

Source/Runtime/Networking/Public/Interfaces/IPv4/IPv4Address.h, строка 72 · function

```
FIPv4Address::FIPv4Address(uint32 InValue)
```

AST · строки 72–74

```
73 Инициализирует — : Value(InValue)
74 Пустое тело функции.
```

<a id="sym-1496452"></a>

## FIPv4Address::operator ==

Source/Runtime/Networking/Public/Interfaces/IPv4/IPv4Address.h, строка 84 · function

```
bool FIPv4Address::operator ==(const FIPv4Address & Other) const
```

AST · строки 84–87

```
86 Возвращает (Value == Other.Value)
```

<a id="sym-1496453"></a>

## FIPv4Address::operator !=

Source/Runtime/Networking/Public/Interfaces/IPv4/IPv4Address.h, строка 95 · function

```
bool FIPv4Address::operator !=(const FIPv4Address & Other) const
```

AST · строки 95–98

```
97 Возвращает (Value != Other.Value)
```

<a id="sym-1496454"></a>

## FIPv4Address::operator |

Source/Runtime/Networking/Public/Interfaces/IPv4/IPv4Address.h, строка 106 · function

```
FIPv4Address FIPv4Address::operator |(const FIPv4SubnetMask & SubnetMask) const
```

Возвращает результат FIPv4Address с аргументами Value | SubnetMask.Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 106–109

```
108 Возвращает FIPv4Address(Value | SubnetMask.Value)
```

<a id="sym-1496455"></a>

## FIPv4Address::operator &

Source/Runtime/Networking/Public/Interfaces/IPv4/IPv4Address.h, строка 117 · function

```
FIPv4Address FIPv4Address::operator &(const FIPv4SubnetMask & SubnetMask) const
```

Возвращает результат FIPv4Address с аргументами Value & SubnetMask.Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 117–120

```
119 Возвращает FIPv4Address(Value & SubnetMask.Value)
```

<a id="sym-1496456"></a>

## operator <<

Source/Runtime/Networking/Public/Interfaces/IPv4/IPv4Address.h, строка 129 · function

```
FArchive & operator <<(FArchive & Ar,FIPv4Address & IpAddress)
```

Границы Ctags · строки 129–132

```
131 Возвращает Ar << IpAddress.Value
```

<a id="sym-1496457"></a>

## FIPv4Address::IsGlobalMulticast

Source/Runtime/Networking/Public/Interfaces/IPv4/IPv4Address.h, строка 144 · function

```
bool FIPv4Address::IsGlobalMulticast() const
```

AST · строки 144–147

```
146 Возвращает (((A >= 224) && A <= 238) && !((A == 224) && (B == 0) && (C == 0)))
```

<a id="sym-1496458"></a>

## FIPv4Address::IsLinkLocal

Source/Runtime/Networking/Public/Interfaces/IPv4/IPv4Address.h, строка 156 · function

```
bool FIPv4Address::IsLinkLocal() const
```

AST · строки 156–159

```
158 Возвращает ((A == 169) && (B == 254))
```

<a id="sym-1496459"></a>

## FIPv4Address::IsLinkLocalMulticast

Source/Runtime/Networking/Public/Interfaces/IPv4/IPv4Address.h, строка 169 · function

```
bool FIPv4Address::IsLinkLocalMulticast() const
```

AST · строки 169–172

```
171 Возвращает ((A >= 224) && (B == 0) && (C == 0))
```

<a id="sym-1496460"></a>

## FIPv4Address::IsLoopbackAddress

Source/Runtime/Networking/Public/Interfaces/IPv4/IPv4Address.h, строка 182 · function

```
bool FIPv4Address::IsLoopbackAddress() const
```

AST · строки 182–185

```
184 Возвращает (A == 127)
```

<a id="sym-1496461"></a>

## FIPv4Address::IsMulticastAddress

Source/Runtime/Networking/Public/Interfaces/IPv4/IPv4Address.h, строка 195 · function

```
bool FIPv4Address::IsMulticastAddress() const
```

AST · строки 195–198

```
197 Возвращает ((A >= 224) && (A <= 239))
```

<a id="sym-1496462"></a>

## FIPv4Address::IsOrganizationLocalMulticast

Source/Runtime/Networking/Public/Interfaces/IPv4/IPv4Address.h, строка 208 · function

```
bool FIPv4Address::IsOrganizationLocalMulticast() const
```

AST · строки 208–211

```
210 Возвращает ((A == 239) && (B >= 192) && (B <= 195))
```

<a id="sym-1496463"></a>

## FIPv4Address::IsSiteLocalAddress

Source/Runtime/Networking/Public/Interfaces/IPv4/IPv4Address.h, строка 223 · function

```
bool FIPv4Address::IsSiteLocalAddress() const
```

AST · строки 223–226

```
225 Возвращает ((A == 10) || ((A == 172) && ((B >= 16) && (B <= 31))) || ((A == 192) && (B == 168)))
```

<a id="sym-1496464"></a>

## FIPv4Address::IsSiteLocalMulticast

Source/Runtime/Networking/Public/Interfaces/IPv4/IPv4Address.h, строка 236 · function

```
bool FIPv4Address::IsSiteLocalMulticast() const
```

AST · строки 236–239

```
238 Возвращает ((A == 239) && (B == 255))
```

<a id="sym-1496465"></a>

## FIPv4Address::IsSessionFrontendMulticast

Source/Runtime/Networking/Public/Interfaces/IPv4/IPv4Address.h, строка 247 · function

```
bool FIPv4Address::IsSessionFrontendMulticast() const
```

AST · строки 247–250

```
249 Возвращает (A == 230 && B == 0 && C == 0 && D == 1)
```

<a id="sym-1496466"></a>

## FIPv4Address::ToString

Source/Runtime/Networking/Public/Interfaces/IPv4/IPv4Address.h, строка 258 · prototype

```
FString FIPv4Address::ToString() const
```

[Разбор связанной реализации](symbols-1497.md#sym-1496357)

Комментарий исходника

```
Gets the string representation for this address.

@return String representation.
@see Parse, ToText
```

<a id="sym-1496467"></a>

## FIPv4Address::ToText

Source/Runtime/Networking/Public/Interfaces/IPv4/IPv4Address.h, строка 266 · function

```
FText FIPv4Address::ToText() const
```

AST · строки 266–269

```
268 Возвращает FText::FromString(ToString())
```

<a id="sym-1496468"></a>

## GetTypeHash

Source/Runtime/Networking/Public/Interfaces/IPv4/IPv4Address.h, строка 279 · function

```
uint32 GetTypeHash(const FIPv4Address & Address)
```

AST · строки 279–282

```
281 Возвращает Address.Value
```

<a id="sym-1496469"></a>

## FIPv4Address::Parse

Source/Runtime/Networking/Public/Interfaces/IPv4/IPv4Address.h, строка 294 · prototype

```
bool FIPv4Address::Parse(const FString & AddressString,FIPv4Address & OutAddress)
```

[Разбор связанной реализации](symbols-1497.md#sym-1496358)

Комментарий исходника

```
Converts a string to an IPv4 address.

@param AddressString The string to convert.
@param OutAddress Will contain the parsed address.
@return true if the string was converted successfully, false otherwise.
@see ToString
```

<a id="sym-1496470"></a>

## FIPv4Endpoint::FIPv4Endpoint

Source/Runtime/Networking/Public/Interfaces/IPv4/IPv4Endpoint.h, строка 37 · function

```
FIPv4Endpoint::FIPv4Endpoint()
```

AST · строки 37–37

```
37 Пустое тело функции.
```

<a id="sym-1496471"></a>

## FIPv4Endpoint::FIPv4Endpoint

Source/Runtime/Networking/Public/Interfaces/IPv4/IPv4Endpoint.h, строка 45 · function

```
FIPv4Endpoint::FIPv4Endpoint(const FIPv4Address & InAddress,uint16 InPort)
```

AST · строки 45–48

```
46 Инициализирует — : Address(InAddress) , Port(InPort)
48 Пустое тело функции.
```

<a id="sym-1496472"></a>

## FIPv4Endpoint::FIPv4Endpoint

Source/Runtime/Networking/Public/Interfaces/IPv4/IPv4Endpoint.h, строка 57 · function

```
FIPv4Endpoint::FIPv4Endpoint(const TSharedPtr<FInternetAddr> & InternetAddr)
```

AST · строки 57–65

```
59 Вызывает check(InternetAddr.IsValid())
61 Объявляет — int32 OutPort;
62 Вызывает InternetAddr->GetIp(Address.Value)
63 Вызывает InternetAddr->GetPort(OutPort)
64 Записывает в Port значение static_cast<uint16>(OutPort)
```

<a id="sym-1496473"></a>

## FIPv4Endpoint::operator ==

Source/Runtime/Networking/Public/Interfaces/IPv4/IPv4Endpoint.h, строка 75 · function

```
bool FIPv4Endpoint::operator ==(const FIPv4Endpoint & Other) const
```

AST · строки 75–78

```
77 Возвращает ((Address == Other.Address) && (Port == Other.Port))
```

<a id="sym-1496474"></a>

## FIPv4Endpoint::operator !=

Source/Runtime/Networking/Public/Interfaces/IPv4/IPv4Endpoint.h, строка 86 · function

```
bool FIPv4Endpoint::operator !=(const FIPv4Endpoint & Other) const
```

AST · строки 86–89

```
88 Возвращает ((Address != Other.Address) || (Port != Other.Port))
```

<a id="sym-1496475"></a>

## operator <<

Source/Runtime/Networking/Public/Interfaces/IPv4/IPv4Endpoint.h, строка 98 · function

```
FArchive & operator <<(FArchive & Ar,FIPv4Endpoint & Endpoint)
```

Границы Ctags · строки 98–101

```
100 Возвращает Ar << Endpoint.Address << Endpoint.Port
```

<a id="sym-1496476"></a>

## FIPv4Endpoint::ToInternetAddr

Source/Runtime/Networking/Public/Interfaces/IPv4/IPv4Endpoint.h, строка 112 · function

```
TSharedRef<FInternetAddr> FIPv4Endpoint::ToInternetAddr() const
```

AST · строки 112–123

```
114 Вызывает check(CachedSocketSubsystem != nullptr && "Networking module not loaded and initialized")
116 Объявляет — TSharedRef<FInternetAddr> InternetAddr = CachedSocketSubsystem->CreateInternetAddr();
118 Вызывает InternetAddr->SetIp(Address.Value)
119 Вызывает InternetAddr->SetPort(Port)
122 Возвращает InternetAddr
```

<a id="sym-1496477"></a>

## FIPv4Endpoint::ToInternetAddrIPV4

Source/Runtime/Networking/Public/Interfaces/IPv4/IPv4Endpoint.h, строка 132 · function

```
TSharedRef<FInternetAddr> FIPv4Endpoint::ToInternetAddrIPV4() const
```

AST · строки 132–148

```
134 Вызывает check(CachedSocketSubsystem != nullptr && "Networking module not loaded and initialized")
136 Объявляет — TSharedRef<FInternetAddr> InternetAddr = CachedSocketSubsystem->CreateInternetAddr();
138 Объявляет — TArray<uint8> RawAddress;
139 Вызывает RawAddress.Add(Address.A)
140 Вызывает RawAddress.Add(Address.B)
141 Вызывает RawAddress.Add(Address.C)
142 Вызывает RawAddress.Add(Address.D)
143 Вызывает InternetAddr->SetRawIp(RawAddress)
144 Вызывает InternetAddr->SetPort(Port)
147 Возвращает InternetAddr
```

<a id="sym-1496478"></a>

## FIPv4Endpoint::ToString

Source/Runtime/Networking/Public/Interfaces/IPv4/IPv4Endpoint.h, строка 156 · prototype

```
FString FIPv4Endpoint::ToString() const
```

[Разбор связанной реализации](symbols-1497.md#sym-1496359)

Комментарий исходника

```
Gets a string representation for this endpoint.

@return String representation.
@see Parse, ToText
```

<a id="sym-1496479"></a>

## FIPv4Endpoint::ToText

Source/Runtime/Networking/Public/Interfaces/IPv4/IPv4Endpoint.h, строка 164 · function

```
FText FIPv4Endpoint::ToText() const
```

AST · строки 164–167

```
166 Возвращает FText::FromString(ToString())
```

<a id="sym-1496480"></a>

## GetTypeHash

Source/Runtime/Networking/Public/Interfaces/IPv4/IPv4Endpoint.h, строка 177 · function

```
uint32 GetTypeHash(const FIPv4Endpoint & Endpoint)
```

AST · строки 177–180

```
179 Возвращает HashCombine(GetTypeHash(Endpoint.Address), GetTypeHash(Endpoint.Port))
```

<a id="sym-1496481"></a>

## FIPv4Endpoint::Initialize

Source/Runtime/Networking/Public/Interfaces/IPv4/IPv4Endpoint.h, строка 185 · prototype

```
void FIPv4Endpoint::Initialize()
```

[Разбор связанной реализации](symbols-1497.md#sym-1496360)

Комментарий исходника

```
Initializes the IP endpoint functionality.
```

<a id="sym-1496482"></a>

## FIPv4Endpoint::Parse

Source/Runtime/Networking/Public/Interfaces/IPv4/IPv4Endpoint.h, строка 195 · prototype

```
bool FIPv4Endpoint::Parse(const FString & EndpointString,FIPv4Endpoint & OutEndpoint)
```

[Разбор связанной реализации](symbols-1497.md#sym-1496361)

Комментарий исходника

```
Converts a string to an IPv4 endpoint.

@param EndpointString The string to convert.
@param OutEndpoint Will contain the parsed endpoint.
@return true if the string was converted successfully, false otherwise.
@see ToString
```

<a id="sym-1496483"></a>

## FIPv4Endpoint::FromHostAndPort

Source/Runtime/Networking/Public/Interfaces/IPv4/IPv4Endpoint.h, строка 204 · prototype

```
bool FIPv4Endpoint::FromHostAndPort(const FString & HostAndPortString,FIPv4Endpoint & OutEndpoint)
```

[Разбор связанной реализации](symbols-1497.md#sym-1496362)

Комментарий исходника

```
Resolves a hostname and port to an IPv4 endpoint.

@param HostAndPortString The host and port to resolve.
@param OutEndpoint Will contain the resolved endpoint.
@return true if the host and port were parsed and resolved successfully, false otherwise.
```

<a id="sym-1496484"></a>

## FIPv4Subnet::FIPv4Subnet

Source/Runtime/Networking/Public/Interfaces/IPv4/IPv4Subnet.h, строка 30 · function

```
FIPv4Subnet::FIPv4Subnet()
```

AST · строки 30–30

```
30 Пустое тело функции.
```

<a id="sym-1496485"></a>

## FIPv4Subnet::FIPv4Subnet

Source/Runtime/Networking/Public/Interfaces/IPv4/IPv4Subnet.h, строка 38 · function

```
FIPv4Subnet::FIPv4Subnet(const FIPv4Address & InAddress,const FIPv4SubnetMask & InMask)
```

AST · строки 38–41

```
39 Инициализирует — : Address(InAddress) , Mask(InMask)
41 Пустое тело функции.
```

<a id="sym-1496486"></a>

## FIPv4Subnet::operator ==

Source/Runtime/Networking/Public/Interfaces/IPv4/IPv4Subnet.h, строка 51 · function

```
bool FIPv4Subnet::operator ==(const FIPv4Subnet & Other) const
```

AST · строки 51–54

```
53 Возвращает ((Address == Other.Address) && (Mask == Other.Mask))
```

<a id="sym-1496487"></a>

## FIPv4Subnet::operator !=

Source/Runtime/Networking/Public/Interfaces/IPv4/IPv4Subnet.h, строка 62 · function

```
bool FIPv4Subnet::operator !=(const FIPv4Subnet & Other) const
```

AST · строки 62–65

```
64 Возвращает ((Address != Other.Address) || (Mask != Other.Mask))
```

<a id="sym-1496488"></a>

## operator <<

Source/Runtime/Networking/Public/Interfaces/IPv4/IPv4Subnet.h, строка 74 · function

```
FArchive & operator <<(FArchive & Ar,FIPv4Subnet & Subnet)
```

Границы Ctags · строки 74–77

```
76 Возвращает Ar << Subnet.Address << Subnet.Mask
```

<a id="sym-1496489"></a>

## FIPv4Subnet::BroadcastAddress

Source/Runtime/Networking/Public/Interfaces/IPv4/IPv4Subnet.h, строка 86 · function

```
FIPv4Address FIPv4Subnet::BroadcastAddress() const
```

AST · строки 86–89

```
88 Возвращает (Address | ~Mask)
```

<a id="sym-1496490"></a>

## FIPv4Subnet::ContainsAddress

Source/Runtime/Networking/Public/Interfaces/IPv4/IPv4Subnet.h, строка 97 · function

```
bool FIPv4Subnet::ContainsAddress(const FIPv4Address & TestAddress)
```

AST · строки 97–100

```
99 Возвращает ((Address & Mask) == (TestAddress & Mask))
```

<a id="sym-1496491"></a>

## FIPv4Subnet::ToString

Source/Runtime/Networking/Public/Interfaces/IPv4/IPv4Subnet.h, строка 108 · prototype

```
FString FIPv4Subnet::ToString() const
```

[Разбор связанной реализации](symbols-1497.md#sym-1496363)

Комментарий исходника

```
Converts this IP subnet to its string representation.

@return String representation.
@see Parse, ToText
```

<a id="sym-1496492"></a>

## FIPv4Subnet::ToText

Source/Runtime/Networking/Public/Interfaces/IPv4/IPv4Subnet.h, строка 116 · function

```
FText FIPv4Subnet::ToText() const
```

AST · строки 116–119

```
118 Возвращает FText::FromString(ToString())
```

<a id="sym-1496493"></a>

## GetTypeHash

Source/Runtime/Networking/Public/Interfaces/IPv4/IPv4Subnet.h, строка 129 · function

```
uint32 GetTypeHash(const FIPv4Subnet & Subnet)
```

AST · строки 129–132

```
131 Возвращает HashCombine(GetTypeHash(Subnet.Address), GetTypeHash(Subnet.Mask))
```

<a id="sym-1496494"></a>

## FIPv4Subnet::Parse

Source/Runtime/Networking/Public/Interfaces/IPv4/IPv4Subnet.h, строка 144 · prototype

```
bool FIPv4Subnet::Parse(const FString & SubnetString,FIPv4Subnet & OutSubnet)
```

[Разбор связанной реализации](symbols-1497.md#sym-1496364)

Комментарий исходника

```
Converts a string to an IPv4 subnet.

@param SubnetString The string to convert.
@param OutSubnet Will contain the parsed subnet.
@return true if the string was converted successfully, false otherwise.
@see ToString
```

<a id="sym-1496495"></a>

## FIPv4SubnetMask::FIPv4SubnetMask

Source/Runtime/Networking/Public/Interfaces/IPv4/IPv4SubnetMask.h, строка 63 · function

```
FIPv4SubnetMask::FIPv4SubnetMask()
```

AST · строки 63–63

```
63 Пустое тело функции.
```

<a id="sym-1496496"></a>

## FIPv4SubnetMask::FIPv4SubnetMask

Source/Runtime/Networking/Public/Interfaces/IPv4/IPv4SubnetMask.h, строка 75 · function

```
FIPv4SubnetMask::FIPv4SubnetMask(uint8 InA,uint8 InB,uint8 InC,uint8 InD)
```

Границы Ctags · строки 75–87

```
87 Пустое тело функции.
```

<a id="sym-1496497"></a>

## FIPv4SubnetMask::FIPv4SubnetMask

Source/Runtime/Networking/Public/Interfaces/IPv4/IPv4SubnetMask.h, строка 94 · function

```
FIPv4SubnetMask::FIPv4SubnetMask(uint32 InValue)
```

AST · строки 94–96

```
95 Инициализирует — : Value(InValue)
96 Пустое тело функции.
```

<a id="sym-1496498"></a>

## FIPv4SubnetMask::operator ==

Source/Runtime/Networking/Public/Interfaces/IPv4/IPv4SubnetMask.h, строка 106 · function

```
bool FIPv4SubnetMask::operator ==(const FIPv4SubnetMask & Other) const
```

AST · строки 106–109

```
108 Возвращает (Value == Other.Value)
```

<a id="sym-1496499"></a>

## FIPv4SubnetMask::operator !=

Source/Runtime/Networking/Public/Interfaces/IPv4/IPv4SubnetMask.h, строка 117 · function

```
bool FIPv4SubnetMask::operator !=(const FIPv4SubnetMask & Other) const
```

AST · строки 117–120

```
119 Возвращает (Value != Other.Value)
```

<a id="sym-1496500"></a>

## FIPv4SubnetMask::operator ~

Source/Runtime/Networking/Public/Interfaces/IPv4/IPv4SubnetMask.h, строка 127 · function

```
FIPv4SubnetMask FIPv4SubnetMask::operator ~() const
```

Возвращает результат FIPv4SubnetMask с аргументами ~Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 127–130

```
129 Возвращает FIPv4SubnetMask(~Value)
```

<a id="sym-1496501"></a>

## operator <<

Source/Runtime/Networking/Public/Interfaces/IPv4/IPv4SubnetMask.h, строка 139 · function

```
FArchive & operator <<(FArchive & Ar,FIPv4SubnetMask & SubnetMask)
```

Границы Ctags · строки 139–142

```
141 Возвращает Ar << SubnetMask.Value
```

<a id="sym-1496502"></a>

## FIPv4SubnetMask::GetClass

Source/Runtime/Networking/Public/Interfaces/IPv4/IPv4SubnetMask.h, строка 151 · function

```
EIPv4SubnetClasses::Type FIPv4SubnetMask::GetClass() const
```

AST · строки 151–169

```
153 Если (A == 255)
155   Если (B == 255)
157     Если (C == 255)
159       Возвращает EIPv4SubnetClasses::ClassC
162     Возвращает EIPv4SubnetClasses::ClassB
165   Возвращает EIPv4SubnetClasses::ClassA
168 Возвращает EIPv4SubnetClasses::Invalid
```

<a id="sym-1496503"></a>

## FIPv4SubnetMask::ToString

Source/Runtime/Networking/Public/Interfaces/IPv4/IPv4SubnetMask.h, строка 177 · prototype

```
FString FIPv4SubnetMask::ToString() const
```

[Разбор связанной реализации](symbols-1497.md#sym-1496365)

Комментарий исходника

```
Converts this IP address to its string representation.

@return String representation.
@see Parse, ToText
```

<a id="sym-1496504"></a>

## FIPv4SubnetMask::ToText

Source/Runtime/Networking/Public/Interfaces/IPv4/IPv4SubnetMask.h, строка 185 · function

```
FText FIPv4SubnetMask::ToText() const
```

AST · строки 185–188

```
187 Возвращает FText::FromString(ToString())
```

<a id="sym-1496505"></a>

## GetTypeHash

Source/Runtime/Networking/Public/Interfaces/IPv4/IPv4SubnetMask.h, строка 198 · function

```
uint32 GetTypeHash(const FIPv4SubnetMask & SubnetMask)
```

Возвращает результат GetTypeHash с аргументами SubnetMask.Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 198–201

```
200 Возвращает GetTypeHash(SubnetMask.Value)
```

<a id="sym-1496506"></a>

## FIPv4SubnetMask::Parse

Source/Runtime/Networking/Public/Interfaces/IPv4/IPv4SubnetMask.h, строка 213 · prototype

```
bool FIPv4SubnetMask::Parse(const FString & MaskString,FIPv4SubnetMask & OutMask)
```

[Разбор связанной реализации](symbols-1497.md#sym-1496366)

Комментарий исходника

```
Converts a string to an IPv4 subnet mask.

@param MaskString The string to convert.
@param OutMask Will contain the parsed subnet mask.
@return true if the string was converted successfully, false otherwise.
@see ToString
```

<a id="sym-1496507"></a>

## FSteamEndpoint::FSteamEndpoint

Source/Runtime/Networking/Public/Interfaces/Steam/SteamEndpoint.h, строка 19 · function

```
FSteamEndpoint::FSteamEndpoint()
```

AST · строки 19–19

```
19 Пустое тело функции.
```

<a id="sym-1496508"></a>

## FSteamEndpoint::FSteamEndpoint

Source/Runtime/Networking/Public/Interfaces/Steam/SteamEndpoint.h, строка 27 · function

```
FSteamEndpoint::FSteamEndpoint(uint64 InUniqueNetId,int32 InSteamChannel)
```

AST · строки 27–30

```
28 Инициализирует — : SteamChannel(InSteamChannel) , UniqueNetId(InUniqueNetId)
30 Пустое тело функции.
```

<a id="sym-1496509"></a>

## FSteamEndpoint::operator ==

Source/Runtime/Networking/Public/Interfaces/Steam/SteamEndpoint.h, строка 40 · function

```
bool FSteamEndpoint::operator ==(const FSteamEndpoint & Other) const
```

AST · строки 40–43

```
42 Возвращает ((SteamChannel == Other.SteamChannel) && (UniqueNetId == Other.UniqueNetId))
```

<a id="sym-1496510"></a>

## FSteamEndpoint::operator !=

Source/Runtime/Networking/Public/Interfaces/Steam/SteamEndpoint.h, строка 51 · function

```
bool FSteamEndpoint::operator !=(const FSteamEndpoint & Other) const
```

AST · строки 51–54

```
53 Возвращает ((SteamChannel != Other.SteamChannel) || (UniqueNetId != Other.UniqueNetId))
```

<a id="sym-1496511"></a>

## operator <<

Source/Runtime/Networking/Public/Interfaces/Steam/SteamEndpoint.h, строка 63 · function

```
FArchive & operator <<(FArchive & Ar,FSteamEndpoint & SteamEndpoint)
```

Границы Ctags · строки 63–66

```
65 Возвращает Ar << SteamEndpoint.UniqueNetId << SteamEndpoint.SteamChannel
```

<a id="sym-1496512"></a>

## FSteamEndpoint::GetSteamChannel

Source/Runtime/Networking/Public/Interfaces/Steam/SteamEndpoint.h, строка 76 · function

```
int32 FSteamEndpoint::GetSteamChannel() const
```

AST · строки 76–79

```
78 Возвращает SteamChannel
```

<a id="sym-1496513"></a>

## FSteamEndpoint::GetUniqueNetId

Source/Runtime/Networking/Public/Interfaces/Steam/SteamEndpoint.h, строка 87 · function

```
uint64 FSteamEndpoint::GetUniqueNetId() const
```

AST · строки 87–90

```
89 Возвращает UniqueNetId
```

<a id="sym-1496514"></a>

## FSteamEndpoint::ToString

Source/Runtime/Networking/Public/Interfaces/Steam/SteamEndpoint.h, строка 98 · prototype

```
FString FSteamEndpoint::ToString() const
```

[Разбор связанной реализации](symbols-1497.md#sym-1496374)

Комментарий исходника

```
Gets the string representation for this address.

@return String representation.
```

<a id="sym-1496515"></a>

## GetTypeHash

Source/Runtime/Networking/Public/Interfaces/Steam/SteamEndpoint.h, строка 109 · function

```
uint32 GetTypeHash(const FSteamEndpoint & Address)
```

AST · строки 109–112

```
111 Возвращает GetTypeHash(Address.UniqueNetId) + GetTypeHash(Address.SteamChannel) * 23
```

<a id="sym-1496516"></a>

## FAudioMixerModuleNonRealtime::IsAudioMixerModule

Source/Runtime/NonRealtimeAudioRenderer/Private/AudioMixerNonRealtime.cpp, строка 11 · function

```
bool FAudioMixerModuleNonRealtime::IsAudioMixerModule() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 11–11

```
11 Возвращает true
```

<a id="sym-1496517"></a>

## FAudioMixerModuleNonRealtime::CreateAudioDevice

Source/Runtime/NonRealtimeAudioRenderer/Private/AudioMixerNonRealtime.cpp, строка 13 · function

```
FAudioDevice * FAudioMixerModuleNonRealtime::CreateAudioDevice()
```

AST · строки 13–16

```
15 Возвращает new Audio::FMixerDevice(new Audio::FMixerPlatformNonRealtime())
```

<a id="sym-1496518"></a>

## IMPLEMENT_MODULE

Source/Runtime/NonRealtimeAudioRenderer/Private/AudioMixerNonRealtime.cpp, строка 19 · prototype

```
IMPLEMENT_MODULE(FAudioMixerModuleNonRealtime,NonRealtimeAudioRenderer)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1496519"></a>

## Audio::FMixerPlatformNonRealtime::FMixerPlatformNonRealtime

Source/Runtime/NonRealtimeAudioRenderer/Private/AudioMixerPlatformNonRealtime.cpp, строка 40 · function

```
Audio::FMixerPlatformNonRealtime::FMixerPlatformNonRealtime(float InSampleRate,float InNumChannels)
```

AST · строки 40–49

```
41 Инициализирует — : SampleRate(InSampleRate) , NumChannels(InNumChannels) , TotalDurationRendered(0.0) , TotalDesiredRender(0.0) , TickDelta(0.0) , bIsInitialized(false) , bIsDeviceOpen(false)
48 Пустое тело функции.
```

<a id="sym-1496520"></a>

## Audio::FMixerPlatformNonRealtime::~FMixerPlatformNonRealtime

Source/Runtime/NonRealtimeAudioRenderer/Private/AudioMixerPlatformNonRealtime.cpp, строка 51 · function

```
Audio::FMixerPlatformNonRealtime::~FMixerPlatformNonRealtime()
```

AST · строки 51–53

```
52 Пустое тело функции.
```

<a id="sym-1496521"></a>

## Audio::FMixerPlatformNonRealtime::RenderAudio

Source/Runtime/NonRealtimeAudioRenderer/Private/AudioMixerPlatformNonRealtime.cpp, строка 55 · function

```
void Audio::FMixerPlatformNonRealtime::RenderAudio(double NumSecondsToRender)
```

AST · строки 55–75

```
57 Если (!bIsInitialized || !bIsDeviceOpen)
59   Завершает вызов без значения
62 Объявляет — const double TimePerCallback = ((double) AudioStreamInfo.NumOutputFrames) / AudioStreamInfo.DeviceInfo.SampleRate;
65 Обновляет TotalDesiredRender операцией += с NumSecondsToRender
68 Цикл с условием — while (TotalDurationRendered < TotalDesiredRender)
70   Вызывает OutputBuffer.MixNextBuffer()
72   Вызывает ReadNextBuffer()
73   Обновляет TotalDurationRendered операцией += с TimePerCallback
```

<a id="sym-1496522"></a>

## Audio::FMixerPlatformNonRealtime::OpenFileToWriteAudioTo

Source/Runtime/NonRealtimeAudioRenderer/Private/AudioMixerPlatformNonRealtime.cpp, строка 77 · function

```
void Audio::FMixerPlatformNonRealtime::OpenFileToWriteAudioTo(const FString & OutPath)
```

AST · строки 77–103

```
80 Объявляет — FString AbsoluteFilePath;
82 Объявляет — const bool bIsRelativePath = FPaths::IsRelative(OutPath);
83 Если (bIsRelativePath)
85   Записывает в AbsoluteFilePath значение FPaths::ProjectSavedDir() + OutPath
86   Записывает в AbsoluteFilePath значение FPaths::ConvertRelativePathToFull(AbsoluteFilePath)
88 Иначе
90   Записывает в AbsoluteFilePath значение OutPath
93 Объявляет — FSoundQualityInfo QualityInfo;
94 Записывает в QualityInfo.SampleRate значение SampleRate
95 Записывает в QualityInfo.NumChannels значение NumChannels
96 Записывает в QualityInfo.Quality значение 100
99 Записывает в QualityInfo.Duration значение 5.0f
100 Записывает в QualityInfo.SampleDataSize значение 5.0f * SampleRate * NumChannels * sizeof(int16)
102 Вызывает AudioFileWriter.Reset(new FAudioFileWriter(AbsoluteFilePath, QualityInfo))
```

<a id="sym-1496523"></a>

## Audio::FMixerPlatformNonRealtime::CloseFile

Source/Runtime/NonRealtimeAudioRenderer/Private/AudioMixerPlatformNonRealtime.cpp, строка 105 · function

```
void Audio::FMixerPlatformNonRealtime::CloseFile()
```

Передаёт управление AudioFileWriter.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 105–108

```
107 Вызывает AudioFileWriter.Reset()
```

<a id="sym-1496524"></a>

## Audio::FMixerPlatformNonRealtime::InitializeHardware

Source/Runtime/NonRealtimeAudioRenderer/Private/AudioMixerPlatformNonRealtime.cpp, строка 110 · function

```
bool Audio::FMixerPlatformNonRealtime::InitializeHardware()
```

AST · строки 110–122

```
112 Если (bIsInitialized)
114   Возвращает false
117 Записывает в bIsInitialized значение true
119 Записывает в TickDelta значение FApp::GetDeltaTime()
121 Возвращает true
```

<a id="sym-1496525"></a>

## Audio::FMixerPlatformNonRealtime::TeardownHardware

Source/Runtime/NonRealtimeAudioRenderer/Private/AudioMixerPlatformNonRealtime.cpp, строка 124 · function

```
bool Audio::FMixerPlatformNonRealtime::TeardownHardware()
```

AST · строки 124–134

```
126 Если (!bIsInitialized)
128   Возвращает false
131 Записывает в bIsInitialized значение false
133 Возвращает true
```

<a id="sym-1496526"></a>

## Audio::FMixerPlatformNonRealtime::IsInitialized

Source/Runtime/NonRealtimeAudioRenderer/Private/AudioMixerPlatformNonRealtime.cpp, строка 136 · function

```
bool Audio::FMixerPlatformNonRealtime::IsInitialized() const
```

AST · строки 136–139

```
138 Возвращает bIsInitialized
```

<a id="sym-1496527"></a>

## Audio::FMixerPlatformNonRealtime::GetNumOutputDevices

Source/Runtime/NonRealtimeAudioRenderer/Private/AudioMixerPlatformNonRealtime.cpp, строка 141 · function

```
bool Audio::FMixerPlatformNonRealtime::GetNumOutputDevices(uint32 & OutNumOutputDevices)
```

AST · строки 141–151

```
143 Если (!bIsInitialized)
145   Возвращает false
148 Записывает в OutNumOutputDevices значение 1
150 Возвращает true
```

<a id="sym-1496528"></a>

## Audio::FMixerPlatformNonRealtime::GetOutputDeviceInfo

Source/Runtime/NonRealtimeAudioRenderer/Private/AudioMixerPlatformNonRealtime.cpp, строка 153 · function

```
bool Audio::FMixerPlatformNonRealtime::GetOutputDeviceInfo(const uint32 InDeviceIndex,FAudioPlatformDeviceInfo & OutInfo)
```

AST · строки 153–177

```
155 Если (!bIsInitialized)
157   Возвращает false
160 Записывает в OutInfo.bIsSystemDefault значение true
161 Записывает в OutInfo.SampleRate значение SampleRate
162 Записывает в OutInfo.DeviceId значение 0
163 Записывает в OutInfo.Format значение EAudioMixerStreamDataFormat::Float
164 Записывает в OutInfo.Name значение TEXT("Non-realtime Renderer")
165 Записывает в OutInfo.NumChannels значение NumChannels
167 Вызывает OutInfo.OutputChannelArray.Add(EAudioMixerChannel::FrontLeft)
168 Вызывает OutInfo.OutputChannelArray.Add(EAudioMixerChannel::FrontRight)
169 Вызывает OutInfo.OutputChannelArray.Add(EAudioMixerChannel::FrontCenter)
170 Вызывает OutInfo.OutputChannelArray.Add(EAudioMixerChannel::LowFrequency)
171 Вызывает OutInfo.OutputChannelArray.Add(EAudioMixerChannel::BackLeft)
172 Вызывает OutInfo.OutputChannelArray.Add(EAudioMixerChannel::BackRight)
173 Вызывает OutInfo.OutputChannelArray.Add(EAudioMixerChannel::SideLeft)
174 Вызывает OutInfo.OutputChannelArray.Add(EAudioMixerChannel::SideRight)
176 Возвращает true
```

<a id="sym-1496529"></a>

## Audio::FMixerPlatformNonRealtime::GetDefaultOutputDeviceIndex

Source/Runtime/NonRealtimeAudioRenderer/Private/AudioMixerPlatformNonRealtime.cpp, строка 179 · function

```
bool Audio::FMixerPlatformNonRealtime::GetDefaultOutputDeviceIndex(uint32 & OutDefaultDeviceIndex) const
```

AST · строки 179–183

```
181 Записывает в OutDefaultDeviceIndex значение 0
182 Возвращает true
```

<a id="sym-1496530"></a>

## Audio::FMixerPlatformNonRealtime::OpenAudioStream

Source/Runtime/NonRealtimeAudioRenderer/Private/AudioMixerPlatformNonRealtime.cpp, строка 185 · function

```
bool Audio::FMixerPlatformNonRealtime::OpenAudioStream(const FAudioMixerOpenStreamParams & Params)
```

AST · строки 185–218

```
187 Если (!bIsInitialized)
189   Возвращает false
192 Если (bIsDeviceOpen)
194   Возвращает false
197 Записывает в OpenStreamParams значение Params
201 Вызывает AudioStreamInfo.Reset()
203 Записывает в AudioStreamInfo.OutputDeviceIndex значение OpenStreamParams.OutputDeviceIndex
204 Записывает в AudioStreamInfo.NumOutputFrames значение OpenStreamParams.NumFrames
205 Записывает в AudioStreamInfo.NumBuffers значение OpenStreamParams.NumBuffers
206 Записывает в AudioStreamInfo.AudioMixer значение OpenStreamParams.AudioMixer
209 Если (!GetOutputDeviceInfo(AudioStreamInfo.OutputDeviceIndex, AudioStreamInfo.DeviceInfo))
211   Возвращает false
214 Записывает в AudioStreamInfo.StreamState значение EAudioOutputStreamState::Open
215 Записывает в bIsDeviceOpen значение true
217 Возвращает true
```

<a id="sym-1496531"></a>

## Audio::FMixerPlatformNonRealtime::GetPlatformDeviceInfo

Source/Runtime/NonRealtimeAudioRenderer/Private/AudioMixerPlatformNonRealtime.cpp, строка 220 · function

```
FAudioPlatformDeviceInfo Audio::FMixerPlatformNonRealtime::GetPlatformDeviceInfo() const
```

AST · строки 220–223

```
222 Возвращает AudioStreamInfo.DeviceInfo
```

<a id="sym-1496532"></a>

## Audio::FMixerPlatformNonRealtime::CloseAudioStream

Source/Runtime/NonRealtimeAudioRenderer/Private/AudioMixerPlatformNonRealtime.cpp, строка 225 · function

```
bool Audio::FMixerPlatformNonRealtime::CloseAudioStream()
```

AST · строки 225–242

```
227 Если (!bIsInitialized || AudioStreamInfo.StreamState == EAudioOutputStreamState::Closed)
229   Возвращает false
232 Если (bIsDeviceOpen && !StopAudioStream())
234   Возвращает false
237 Записывает в bIsDeviceOpen значение false
239 Записывает в AudioStreamInfo.StreamState значение EAudioOutputStreamState::Closed
241 Возвращает true
```

<a id="sym-1496533"></a>

## Audio::FMixerPlatformNonRealtime::StartAudioStream

Source/Runtime/NonRealtimeAudioRenderer/Private/AudioMixerPlatformNonRealtime.cpp, строка 244 · function

```
bool Audio::FMixerPlatformNonRealtime::StartAudioStream()
```

AST · строки 244–250

```
247 Вызывает BeginGeneratingAudio()
249 Возвращает true
```

<a id="sym-1496534"></a>

## Audio::FMixerPlatformNonRealtime::StopAudioStream

Source/Runtime/NonRealtimeAudioRenderer/Private/AudioMixerPlatformNonRealtime.cpp, строка 252 · function

```
bool Audio::FMixerPlatformNonRealtime::StopAudioStream()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 252–255

```
254 Возвращает true
```

<a id="sym-1496535"></a>

## Audio::FMixerPlatformNonRealtime::CheckAudioDeviceChange

Source/Runtime/NonRealtimeAudioRenderer/Private/AudioMixerPlatformNonRealtime.cpp, строка 257 · function

```
bool Audio::FMixerPlatformNonRealtime::CheckAudioDeviceChange()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 257–260

```
259 Возвращает false
```

<a id="sym-1496536"></a>

## Audio::FMixerPlatformNonRealtime::MoveAudioStreamToNewAudioDevice

Source/Runtime/NonRealtimeAudioRenderer/Private/AudioMixerPlatformNonRealtime.cpp, строка 262 · function

```
bool Audio::FMixerPlatformNonRealtime::MoveAudioStreamToNewAudioDevice(const FString & InNewDeviceId)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 262–265

```
264 Возвращает true
```

<a id="sym-1496537"></a>

## Audio::FMixerPlatformNonRealtime::ResumePlaybackOnNewDevice

Source/Runtime/NonRealtimeAudioRenderer/Private/AudioMixerPlatformNonRealtime.cpp, строка 267 · function

```
void Audio::FMixerPlatformNonRealtime::ResumePlaybackOnNewDevice()
```

AST · строки 267–275

```
269 Объявляет — int32 PoppedSampleCount;
270 Объявляет — TArrayView<const uint8> PoppedAudio = OutputBuffer.PopBufferData(PoppedSampleCount);
271 Вызывает SubmitBuffer(PoppedAudio.GetData())
272 Вызывает check(OpenStreamParams.NumFrames * AudioStreamInfo.DeviceInfo.NumChannels == OutputBuffer.GetNumSamples())
274 Вызывает AudioRenderEvent->Trigger()
```

<a id="sym-1496538"></a>

## Audio::FMixerPlatformNonRealtime::SubmitBuffer

Source/Runtime/NonRealtimeAudioRenderer/Private/AudioMixerPlatformNonRealtime.cpp, строка 277 · function

```
void Audio::FMixerPlatformNonRealtime::SubmitBuffer(const uint8 * Buffer)
```

AST · строки 277–284

```
280 Если (AudioFileWriter.IsValid())
282   Вызывает AudioFileWriter->PushAudio((const float*) Buffer, NumChannels * AudioStreamInfo.NumOutputFrames)
```

<a id="sym-1496539"></a>

## Audio::FMixerPlatformNonRealtime::GetDefaultDeviceName

Source/Runtime/NonRealtimeAudioRenderer/Private/AudioMixerPlatformNonRealtime.cpp, строка 286 · function

```
FString Audio::FMixerPlatformNonRealtime::GetDefaultDeviceName()
```

Возвращает результат FString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 286–290

```
289 Возвращает FString()
```

<a id="sym-1496540"></a>

## Audio::FMixerPlatformNonRealtime::GetPlatformSettings

Source/Runtime/NonRealtimeAudioRenderer/Private/AudioMixerPlatformNonRealtime.cpp, строка 292 · function

```
FAudioPlatformSettings Audio::FMixerPlatformNonRealtime::GetPlatformSettings() const
```

AST · строки 292–295

```
294 Возвращает FAudioPlatformSettings::GetPlatformSettings(FPlatformProperties::GetRuntimeSettingsClassName())
```

<a id="sym-1496541"></a>

## Audio::FMixerPlatformNonRealtime::OnHardwareUpdate

Source/Runtime/NonRealtimeAudioRenderer/Private/AudioMixerPlatformNonRealtime.cpp, строка 297 · function

```
void Audio::FMixerPlatformNonRealtime::OnHardwareUpdate()
```

AST · строки 297–303

```
299 Если (RenderEveryTickCvar)
301   Вызывает RenderAudio(TickDelta)
```

<a id="sym-1496542"></a>

## Audio::FMixerPlatformNonRealtime::IsNonRealtime

Source/Runtime/NonRealtimeAudioRenderer/Private/AudioMixerPlatformNonRealtime.cpp, строка 305 · function

```
bool Audio::FMixerPlatformNonRealtime::IsNonRealtime() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 305–308

```
307 Возвращает true
```

<a id="sym-1496543"></a>

## Audio::FMixerPlatformNonRealtime::FadeOut

Source/Runtime/NonRealtimeAudioRenderer/Private/AudioMixerPlatformNonRealtime.cpp, строка 310 · function

```
void Audio::FMixerPlatformNonRealtime::FadeOut()
```

AST · строки 310–314

```
312 Записывает в bFadedOut значение true
313 Записывает в FadeVolume значение 0.f
```

<a id="sym-1496544"></a>

## Audio::FMixerPlatformNonRealtime::RunInternal

Source/Runtime/NonRealtimeAudioRenderer/Private/AudioMixerPlatformNonRealtime.cpp, строка 316 · function

```
uint32 Audio::FMixerPlatformNonRealtime::RunInternal()
```

AST · строки 316–320

```
319 Возвращает 0
```

<a id="sym-1496545"></a>

## Audio::FMixerPlatformNonRealtime::FadeIn

Source/Runtime/NonRealtimeAudioRenderer/Private/AudioMixerPlatformNonRealtime.cpp, строка 322 · function

```
void Audio::FMixerPlatformNonRealtime::FadeIn()
```

AST · строки 322–326

```
324 Записывает в bFadedOut значение false
325 Записывает в FadeVolume значение 1.0f
```

<a id="sym-1496546"></a>

## Audio::FMixerPlatformNonRealtime::FMixerPlatformNonRealtime

Source/Runtime/NonRealtimeAudioRenderer/Public/AudioMixerPlatformNonRealtime.h, строка 16 · prototype

```
Audio::FMixerPlatformNonRealtime::FMixerPlatformNonRealtime(float InSampleRate=48000,float InNumChannels=2)
```

[Разбор связанной реализации](symbols-1497.md#sym-1496519)

<a id="sym-1496547"></a>

## Audio::FMixerPlatformNonRealtime::~FMixerPlatformNonRealtime

Source/Runtime/NonRealtimeAudioRenderer/Public/AudioMixerPlatformNonRealtime.h, строка 17 · prototype

```
Audio::FMixerPlatformNonRealtime::~FMixerPlatformNonRealtime()
```

[Разбор связанной реализации](symbols-1497.md#sym-1496520)

<a id="sym-1496548"></a>

## Audio::FMixerPlatformNonRealtime::RenderAudio

Source/Runtime/NonRealtimeAudioRenderer/Public/AudioMixerPlatformNonRealtime.h, строка 19 · prototype

```
void Audio::FMixerPlatformNonRealtime::RenderAudio(double NumSecondsToRender)
```

[Разбор связанной реализации](symbols-1497.md#sym-1496521)

<a id="sym-1496549"></a>

## Audio::FMixerPlatformNonRealtime::OpenFileToWriteAudioTo

Source/Runtime/NonRealtimeAudioRenderer/Public/AudioMixerPlatformNonRealtime.h, строка 20 · prototype

```
void Audio::FMixerPlatformNonRealtime::OpenFileToWriteAudioTo(const FString & OutPath)
```

[Разбор связанной реализации](symbols-1497.md#sym-1496522)

<a id="sym-1496550"></a>

## Audio::FMixerPlatformNonRealtime::CloseFile

Source/Runtime/NonRealtimeAudioRenderer/Public/AudioMixerPlatformNonRealtime.h, строка 21 · prototype

```
void Audio::FMixerPlatformNonRealtime::CloseFile()
```

[Разбор связанной реализации](symbols-1497.md#sym-1496523)

<a id="sym-1496551"></a>

## Audio::FMixerPlatformNonRealtime::GetPlatformApi

Source/Runtime/NonRealtimeAudioRenderer/Public/AudioMixerPlatformNonRealtime.h, строка 24 · function

```
FString Audio::FMixerPlatformNonRealtime::GetPlatformApi() const
```

Возвращает результат TEXT с аргументами "NonRealtime". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–24

```
24 Возвращает TEXT("NonRealtime")
```

<a id="sym-1496552"></a>

## Audio::FMixerPlatformNonRealtime::InitializeHardware

Source/Runtime/NonRealtimeAudioRenderer/Public/AudioMixerPlatformNonRealtime.h, строка 25 · prototype

```
bool Audio::FMixerPlatformNonRealtime::InitializeHardware()
```

[Разбор связанной реализации](symbols-1497.md#sym-1496524)

<a id="sym-1496553"></a>

## Audio::FMixerPlatformNonRealtime::CheckAudioDeviceChange

Source/Runtime/NonRealtimeAudioRenderer/Public/AudioMixerPlatformNonRealtime.h, строка 26 · prototype

```
bool Audio::FMixerPlatformNonRealtime::CheckAudioDeviceChange()
```

[Разбор связанной реализации](symbols-1497.md#sym-1496535)

<a id="sym-1496554"></a>

## Audio::FMixerPlatformNonRealtime::TeardownHardware

Source/Runtime/NonRealtimeAudioRenderer/Public/AudioMixerPlatformNonRealtime.h, строка 27 · prototype

```
bool Audio::FMixerPlatformNonRealtime::TeardownHardware()
```

[Разбор связанной реализации](symbols-1497.md#sym-1496525)

<a id="sym-1496555"></a>

## Audio::FMixerPlatformNonRealtime::IsInitialized

Source/Runtime/NonRealtimeAudioRenderer/Public/AudioMixerPlatformNonRealtime.h, строка 28 · prototype

```
bool Audio::FMixerPlatformNonRealtime::IsInitialized() const
```

[Разбор связанной реализации](symbols-1497.md#sym-1496526)

<a id="sym-1496556"></a>

## Audio::FMixerPlatformNonRealtime::GetNumOutputDevices

Source/Runtime/NonRealtimeAudioRenderer/Public/AudioMixerPlatformNonRealtime.h, строка 29 · prototype

```
bool Audio::FMixerPlatformNonRealtime::GetNumOutputDevices(uint32 & OutNumOutputDevices)
```

[Разбор связанной реализации](symbols-1497.md#sym-1496527)

<a id="sym-1496557"></a>

## Audio::FMixerPlatformNonRealtime::GetOutputDeviceInfo

Source/Runtime/NonRealtimeAudioRenderer/Public/AudioMixerPlatformNonRealtime.h, строка 30 · prototype

```
bool Audio::FMixerPlatformNonRealtime::GetOutputDeviceInfo(const uint32 InDeviceIndex,FAudioPlatformDeviceInfo & OutInfo)
```

[Разбор связанной реализации](symbols-1497.md#sym-1496528)

<a id="sym-1496558"></a>

## Audio::FMixerPlatformNonRealtime::GetDefaultOutputDeviceIndex

Source/Runtime/NonRealtimeAudioRenderer/Public/AudioMixerPlatformNonRealtime.h, строка 31 · prototype

```
bool Audio::FMixerPlatformNonRealtime::GetDefaultOutputDeviceIndex(uint32 & OutDefaultDeviceIndex) const
```

[Разбор связанной реализации](symbols-1497.md#sym-1496529)

<a id="sym-1496559"></a>

## Audio::FMixerPlatformNonRealtime::OpenAudioStream

Source/Runtime/NonRealtimeAudioRenderer/Public/AudioMixerPlatformNonRealtime.h, строка 32 · prototype

```
bool Audio::FMixerPlatformNonRealtime::OpenAudioStream(const FAudioMixerOpenStreamParams & Params)
```

[Разбор связанной реализации](symbols-1497.md#sym-1496530)

<a id="sym-1496560"></a>

## Audio::FMixerPlatformNonRealtime::CloseAudioStream

Source/Runtime/NonRealtimeAudioRenderer/Public/AudioMixerPlatformNonRealtime.h, строка 33 · prototype

```
bool Audio::FMixerPlatformNonRealtime::CloseAudioStream()
```

[Разбор связанной реализации](symbols-1497.md#sym-1496532)

<a id="sym-1496561"></a>

## Audio::FMixerPlatformNonRealtime::StartAudioStream

Source/Runtime/NonRealtimeAudioRenderer/Public/AudioMixerPlatformNonRealtime.h, строка 34 · prototype

```
bool Audio::FMixerPlatformNonRealtime::StartAudioStream()
```

[Разбор связанной реализации](symbols-1497.md#sym-1496533)

<a id="sym-1496562"></a>

## Audio::FMixerPlatformNonRealtime::StopAudioStream

Source/Runtime/NonRealtimeAudioRenderer/Public/AudioMixerPlatformNonRealtime.h, строка 35 · prototype

```
bool Audio::FMixerPlatformNonRealtime::StopAudioStream()
```

[Разбор связанной реализации](symbols-1497.md#sym-1496534)

<a id="sym-1496563"></a>

## Audio::FMixerPlatformNonRealtime::MoveAudioStreamToNewAudioDevice

Source/Runtime/NonRealtimeAudioRenderer/Public/AudioMixerPlatformNonRealtime.h, строка 36 · prototype

```
bool Audio::FMixerPlatformNonRealtime::MoveAudioStreamToNewAudioDevice(const FString & InNewDeviceId)
```

[Разбор связанной реализации](symbols-1497.md#sym-1496536)

<a id="sym-1496564"></a>

## Audio::FMixerPlatformNonRealtime::ResumePlaybackOnNewDevice

Source/Runtime/NonRealtimeAudioRenderer/Public/AudioMixerPlatformNonRealtime.h, строка 37 · prototype

```
void Audio::FMixerPlatformNonRealtime::ResumePlaybackOnNewDevice()
```

[Разбор связанной реализации](symbols-1497.md#sym-1496537)

<a id="sym-1496565"></a>

## Audio::FMixerPlatformNonRealtime::GetPlatformDeviceInfo

Source/Runtime/NonRealtimeAudioRenderer/Public/AudioMixerPlatformNonRealtime.h, строка 38 · prototype

```
FAudioPlatformDeviceInfo Audio::FMixerPlatformNonRealtime::GetPlatformDeviceInfo() const
```

[Разбор связанной реализации](symbols-1497.md#sym-1496531)

<a id="sym-1496566"></a>

## Audio::FMixerPlatformNonRealtime::SubmitBuffer

Source/Runtime/NonRealtimeAudioRenderer/Public/AudioMixerPlatformNonRealtime.h, строка 39 · prototype

```
void Audio::FMixerPlatformNonRealtime::SubmitBuffer(const uint8 * Buffer)
```

[Разбор связанной реализации](symbols-1497.md#sym-1496538)

<a id="sym-1496567"></a>

## Audio::FMixerPlatformNonRealtime::GetDefaultDeviceName

Source/Runtime/NonRealtimeAudioRenderer/Public/AudioMixerPlatformNonRealtime.h, строка 40 · prototype

```
FString Audio::FMixerPlatformNonRealtime::GetDefaultDeviceName()
```

[Разбор связанной реализации](symbols-1497.md#sym-1496539)

<a id="sym-1496568"></a>

## Audio::FMixerPlatformNonRealtime::GetPlatformSettings

Source/Runtime/NonRealtimeAudioRenderer/Public/AudioMixerPlatformNonRealtime.h, строка 41 · prototype

```
FAudioPlatformSettings Audio::FMixerPlatformNonRealtime::GetPlatformSettings() const
```

[Разбор связанной реализации](symbols-1497.md#sym-1496540)

<a id="sym-1496569"></a>

## Audio::FMixerPlatformNonRealtime::OnHardwareUpdate

Source/Runtime/NonRealtimeAudioRenderer/Public/AudioMixerPlatformNonRealtime.h, строка 42 · prototype

```
void Audio::FMixerPlatformNonRealtime::OnHardwareUpdate()
```

[Разбор связанной реализации](symbols-1497.md#sym-1496541)

<a id="sym-1496570"></a>

## Audio::FMixerPlatformNonRealtime::IsNonRealtime

Source/Runtime/NonRealtimeAudioRenderer/Public/AudioMixerPlatformNonRealtime.h, строка 43 · prototype

```
bool Audio::FMixerPlatformNonRealtime::IsNonRealtime() const
```

[Разбор связанной реализации](symbols-1497.md#sym-1496542)

<a id="sym-1496571"></a>

## Audio::FMixerPlatformNonRealtime::FadeOut

Source/Runtime/NonRealtimeAudioRenderer/Public/AudioMixerPlatformNonRealtime.h, строка 44 · prototype

```
void Audio::FMixerPlatformNonRealtime::FadeOut()
```

[Разбор связанной реализации](symbols-1497.md#sym-1496543)

<a id="sym-1496572"></a>

## Audio::FMixerPlatformNonRealtime::FadeIn

Source/Runtime/NonRealtimeAudioRenderer/Public/AudioMixerPlatformNonRealtime.h, строка 46 · prototype

```
void Audio::FMixerPlatformNonRealtime::FadeIn()
```

[Разбор связанной реализации](symbols-1497.md#sym-1496545)

<a id="sym-1496573"></a>

## Audio::FMixerPlatformNonRealtime::RunInternal

Source/Runtime/NonRealtimeAudioRenderer/Public/AudioMixerPlatformNonRealtime.h, строка 68 · prototype

```
uint32 Audio::FMixerPlatformNonRealtime::RunInternal()
```

[Разбор связанной реализации](symbols-1497.md#sym-1496544)

<a id="sym-1496574"></a>

## FNullDynamicRHIModule::IsSupported

Source/Runtime/NullDrv/Private/NullDrv.cpp, строка 7 · function

```
bool FNullDynamicRHIModule::IsSupported()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 7–10

```
9 Возвращает true
```

<a id="sym-1496575"></a>

## IMPLEMENT_MODULE

Source/Runtime/NullDrv/Private/NullDrv.cpp, строка 13 · prototype

```
IMPLEMENT_MODULE(FNullDynamicRHIModule,NullDrv)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1496576"></a>

## FNullDynamicRHI::FNullDynamicRHI

Source/Runtime/NullDrv/Private/NullRHI.cpp, строка 14 · function

```
FNullDynamicRHI::FNullDynamicRHI()
```

AST · строки 14–20

```
16 Записывает в GMaxRHIShaderPlatform значение ShaderFormatToLegacyShaderPlatform(FName(FPlatformMisc::GetNullRHIShaderFormat()))
17 Записывает в GMaxTextureDimensions значение 16384
18 Записывает в GMaxTextureMipCount значение FPlatformMath::CeilLogTwo(GMaxTextureDimensions) + 1
19 Записывает в GMaxTextureMipCount значение FPlatformMath::Min<int32>( MAX_TEXTURE_MIP_COUNT, GMaxTextureMipCount )
```

<a id="sym-1496577"></a>

## FNullDynamicRHI::Init

Source/Runtime/NullDrv/Private/NullRHI.cpp, строка 23 · function

```
void FNullDynamicRHI::Init()
```

AST с фрагментами · строки 23–65

```
25 Записывает в GMaxRHIFeatureLevel значение GetMaxSupportedFeatureLevel(GMaxRHIShaderPlatform)
27 Ветка препроцессора — #if PLATFORM_WINDOWS
28   Записывает в GShaderPlatformForFeatureLevel[ERHIFeatureLevel::ES2_REMOVED] значение SP_NumPlatforms
29   Записывает в GShaderPlatformForFeatureLevel[ERHIFeatureLevel::ES3_1] значение SP_PCD3D_ES3_1
30   Записывает в GShaderPlatformForFeatureLevel[ERHIFeatureLevel::SM4_REMOVED] значение SP_NumPlatforms
31   Записывает в GShaderPlatformForFeatureLevel[ERHIFeatureLevel::SM5] значение SP_PCD3D_SM5
32   Записывает в GShaderPlatformForFeatureLevel[ERHIFeatureLevel::SM6] значение SP_PCD3D_SM6
33   Ветка препроцессора — #elif PLATFORM_MAC
34     Записывает в GShaderPlatformForFeatureLevel[ERHIFeatureLevel::ES2_REMOVED] значение SP_NumPlatforms
35     Записывает в GShaderPlatformForFeatureLevel[ERHIFeatureLevel::ES3_1] значение SP_METAL_ES3_1
36     Записывает в GShaderPlatformForFeatureLevel[ERHIFeatureLevel::SM4_REMOVED] значение SP_NumPlatforms
37     Записывает в GShaderPlatformForFeatureLevel[ERHIFeatureLevel::SM5] значение SP_METAL_SM5
38     Записывает в GShaderPlatformForFeatureLevel[ERHIFeatureLevel::SM6] значение SP_METAL_SM6
39     Ветка препроцессора — #elif PLATFORM_LINUX // (see FVulkanGenericPlatform::SetupFeatureLevels)
40       Записывает в GShaderPlatformForFeatureLevel[ERHIFeatureLevel::ES2_REMOVED] значение SP_NumPlatforms
41       Записывает в GShaderPlatformForFeatureLevel[ERHIFeatureLevel::ES3_1] значение SP_VULKAN_PCES3_1
42       Записывает в GShaderPlatformForFeatureLevel[ERHIFeatureLevel::SM4_REMOVED] значение SP_NumPlatforms
43       Записывает в GShaderPlatformForFeatureLevel[ERHIFeatureLevel::SM5] значение SP_VULKAN_SM5
44       Записывает в GShaderPlatformForFeatureLevel[ERHIFeatureLevel::SM6] значение SP_VULKAN_SM6
45       Ветка препроцессора — #else
46         Записывает в GShaderPlatformForFeatureLevel[GMaxRHIFeatureLevel] значение GMaxRHIShaderPlatform
49 Записывает в GRHIVendorId значение 1
51 Вызывает check(!GIsRHIInitialized)
54 Ветка препроцессора — #if !WITH_EDITOR
55   Если (!IsRunningDedicatedServer())
55     Операция — 
58 Вызывает FRenderResource::InitPreRHIResources()
61 Записывает в GIsRHIInitialized значение true
64 Вызывает UE::RHI::GPUProfiler::InitializeQueues(MakeConstArrayView(&NullRHIGPUProfilerQueue, 1))
```

<a id="sym-1496578"></a>

## FNullDynamicRHI::Shutdown

Source/Runtime/NullDrv/Private/NullRHI.cpp, строка 68 · function

```
void FNullDynamicRHI::Shutdown()
```

AST · строки 68–70

```
69 Пустое тело функции.
```

<a id="sym-1496579"></a>

## FNullDynamicRHI::GetStaticBuffer

Source/Runtime/NullDrv/Private/NullRHI.cpp, строка 77 · function

```
void * FNullDynamicRHI::GetStaticBuffer(size_t Size)
```

AST · строки 77–91

```
79 Ветка препроцессора — #if !WITH_EDITOR
80   Объявляет — static bool bLogOnce = false;
82   Если (!bLogOnce && (IsRunningDedicatedServer()))
84     Вызывает UE_LOGF(LogRHI, Log, "NullRHI preferably does not allocate memory on the server. Try to change the caller to avoid doing allocs in when FApp::ShouldUseNullRHI() is true.")
85     Записывает в bLogOnce значение true
89 Вызывает MemoryBuffer.Reserve(Size)
90 Возвращает MemoryBuffer.GetData()
```

<a id="sym-1496580"></a>

## FNullDynamicRHI::GetStaticTextureBuffer

Source/Runtime/NullDrv/Private/NullRHI.cpp, строка 93 · function

```
void * FNullDynamicRHI::GetStaticTextureBuffer(int32 SizeX,int32 SizeY,EPixelFormat Format,uint32 & DestStride,uint64 * OutLockedByteCount)
```

AST · строки 93–102

```
95 Объявляет — size_t Size = CalculateImageBytes(SizeX, SizeY, 0, Format);
96 Если (OutLockedByteCount)
98   Записывает в *OutLockedByteCount значение Size
100 Записывает в DestStride значение Size / SizeY
101 Возвращает GetStaticBuffer(Size)
```

<a id="sym-1496581"></a>

## FNullDynamicRHI::RHIEndFrame

Source/Runtime/NullDrv/Private/NullRHI.cpp, строка 104 · function

```
void FNullDynamicRHI::RHIEndFrame(const FRHIEndFrameArgs & Args)
```

AST · строки 104–112

```
107 Объявляет — UE::RHI::GPUProfiler::FEventStream EventStream(NullRHIGPUProfilerQueue);
109 Вызывает EventStream.Emplace<UE::RHI::GPUProfiler::FEvent::FFrameBoundary>(ERHIPipeline::Graphics, Args, FPlatformTime::Cycles64())
111 Вызывает UE::RHI::GPUProfiler::ProcessEvents(MakeArrayView(&EventStream, 1))
```

<a id="sym-1496582"></a>

## FNullDynamicRHIModule::SupportsDynamicReloading

Source/Runtime/NullDrv/Public/NullDrv.h, строка 19 · function

```
bool FNullDynamicRHIModule::SupportsDynamicReloading()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 19–19

```
19 Возвращает false
```

<a id="sym-1496583"></a>

## FNullDynamicRHIModule::IsSupported

Source/Runtime/NullDrv/Public/NullDrv.h, строка 20 · prototype

```
bool FNullDynamicRHIModule::IsSupported()
```

[Разбор связанной реализации](symbols-1497.md#sym-1496574)

<a id="sym-1496584"></a>

## FNullDynamicRHIModule::CreateRHI

Source/Runtime/NullDrv/Public/NullDrv.h, строка 22 · function

```
FDynamicRHI * FNullDynamicRHIModule::CreateRHI(ERHIFeatureLevel::Type RequestedFeatureLevel=ERHIFeatureLevel::Num)
```

AST · строки 22–25

```
24 Возвращает new FNullDynamicRHI()
```

<a id="sym-1496585"></a>

## FNullDynamicRHI::FNullDynamicRHI

Source/Runtime/NullDrv/Public/NullRHI.h, строка 19 · prototype

```
FNullDynamicRHI::FNullDynamicRHI()
```

[Разбор связанной реализации](symbols-1497.md#sym-1496576)

<a id="sym-1496586"></a>

## FNullDynamicRHI::Init

Source/Runtime/NullDrv/Public/NullRHI.h, строка 22 · prototype

```
void FNullDynamicRHI::Init()
```

[Разбор связанной реализации](symbols-1497.md#sym-1496577)

Комментарий исходника

```
FDynamicRHI interface.
```

<a id="sym-1496587"></a>

## FNullDynamicRHI::Shutdown

Source/Runtime/NullDrv/Public/NullRHI.h, строка 23 · prototype

```
void FNullDynamicRHI::Shutdown()
```

[Разбор связанной реализации](symbols-1497.md#sym-1496578)

<a id="sym-1496588"></a>

## FNullDynamicRHI::GetName

Source/Runtime/NullDrv/Public/NullRHI.h, строка 24 · function

```
const TCHAR * FNullDynamicRHI::GetName()
```

Возвращает результат TEXT с аргументами "Null". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–24

```
24 Возвращает TEXT("Null")
```

<a id="sym-1496589"></a>

## FNullDynamicRHI::GetInterfaceType

Source/Runtime/NullDrv/Public/NullRHI.h, строка 25 · function

```
ERHIInterfaceType FNullDynamicRHI::GetInterfaceType() const
```

AST · строки 25–25

```
25 Возвращает ERHIInterfaceType::Null
```

<a id="sym-1496590"></a>

## FNullDynamicRHI::RHICreateSamplerState

Source/Runtime/NullDrv/Public/NullRHI.h, строка 27 · function

```
FSamplerStateRHIRef FNullDynamicRHI::RHICreateSamplerState(const FSamplerStateInitializerRHI & Initializer)
```

AST · строки 27–30

```
29 Возвращает new FRHISamplerState()
```

<a id="sym-1496591"></a>

## FNullDynamicRHI::RHICreateRasterizerState

Source/Runtime/NullDrv/Public/NullRHI.h, строка 31 · function

```
FRasterizerStateRHIRef FNullDynamicRHI::RHICreateRasterizerState(const FRasterizerStateInitializerRHI & Initializer)
```

AST · строки 31–34

```
33 Возвращает new FRHIRasterizerState()
```

<a id="sym-1496592"></a>

## FNullDynamicRHI::RHICreateDepthStencilState

Source/Runtime/NullDrv/Public/NullRHI.h, строка 35 · function

```
FDepthStencilStateRHIRef FNullDynamicRHI::RHICreateDepthStencilState(const FDepthStencilStateInitializerRHI & Initializer)
```

AST · строки 35–38

```
37 Возвращает new FRHIDepthStencilState()
```

<a id="sym-1496593"></a>

## FNullDynamicRHI::RHICreateBlendState

Source/Runtime/NullDrv/Public/NullRHI.h, строка 39 · function

```
FBlendStateRHIRef FNullDynamicRHI::RHICreateBlendState(const FBlendStateInitializerRHI & Initializer)
```

AST · строки 39–42

```
41 Возвращает new FRHIBlendState()
```

<a id="sym-1496594"></a>

## FNullDynamicRHI::RHICreateVertexDeclaration

Source/Runtime/NullDrv/Public/NullRHI.h, строка 43 · function

```
FVertexDeclarationRHIRef FNullDynamicRHI::RHICreateVertexDeclaration(const FVertexDeclarationElementList & Elements)
```

AST · строки 43–46

```
45 Возвращает new FRHIVertexDeclaration()
```

<a id="sym-1496595"></a>

## FNullDynamicRHI::RHICreatePixelShader

Source/Runtime/NullDrv/Public/NullRHI.h, строка 48 · function

```
FPixelShaderRHIRef FNullDynamicRHI::RHICreatePixelShader(const FRHICreateShaderDesc & CreateShaderDesc)
```

AST · строки 48–51

```
50 Возвращает new FRHIPixelShader()
```

<a id="sym-1496596"></a>

## FNullDynamicRHI::RHICreateVertexShader

Source/Runtime/NullDrv/Public/NullRHI.h, строка 53 · function

```
FVertexShaderRHIRef FNullDynamicRHI::RHICreateVertexShader(const FRHICreateShaderDesc & CreateShaderDesc)
```

AST · строки 53–56

```
55 Возвращает new FRHIVertexShader()
```

<a id="sym-1496597"></a>

## FNullDynamicRHI::RHICreateGeometryShader

Source/Runtime/NullDrv/Public/NullRHI.h, строка 58 · function

```
FGeometryShaderRHIRef FNullDynamicRHI::RHICreateGeometryShader(const FRHICreateShaderDesc & CreateShaderDesc)
```

AST · строки 58–61

```
60 Возвращает new FRHIGeometryShader()
```

<a id="sym-1496598"></a>

## FNullDynamicRHI::RHICreateComputeShader

Source/Runtime/NullDrv/Public/NullRHI.h, строка 63 · function

```
FComputeShaderRHIRef FNullDynamicRHI::RHICreateComputeShader(const FRHICreateShaderDesc & CreateShaderDesc)
```

AST · строки 63–66

```
65 Возвращает new FRHIComputeShader()
```

<a id="sym-1496599"></a>

## FNullDynamicRHI::RHICreateBoundShaderState

Source/Runtime/NullDrv/Public/NullRHI.h, строка 69 · function

```
FBoundShaderStateRHIRef FNullDynamicRHI::RHICreateBoundShaderState(FRHIVertexDeclaration * VertexDeclaration,FRHIVertexShader * VertexShader,FRHIPixelShader * PixelShader,FRHIGeometryShader * GeometryShader)
```

AST · строки 69–72

```
71 Возвращает new FRHIBoundShaderState()
```

<a id="sym-1496600"></a>

## FNullDynamicRHI::RHICreateBoundShaderState

Source/Runtime/NullDrv/Public/NullRHI.h, строка 75 · function

```
FBoundShaderStateRHIRef FNullDynamicRHI::RHICreateBoundShaderState(FRHIAmplificationShader * AmplificationShader,FRHIMeshShader * MeshShader,FRHIPixelShader * PixelShader)
```

AST · строки 75–78

```
77 Возвращает new FRHIBoundShaderState()
```

<a id="sym-1496601"></a>

## FNullDynamicRHI::RHISetComputeShader

Source/Runtime/NullDrv/Public/NullRHI.h, строка 81 · function

```
void FNullDynamicRHI::RHISetComputeShader(FRHIComputeShader * ComputeShader)
```

AST · строки 81–84

```
82 Пустое тело функции.
```

<a id="sym-1496602"></a>

## FNullDynamicRHI::RHIDispatchComputeShader

Source/Runtime/NullDrv/Public/NullRHI.h, строка 86 · function

```
void FNullDynamicRHI::RHIDispatchComputeShader(uint32 ThreadGroupCountX,uint32 ThreadGroupCountY,uint32 ThreadGroupCountZ)
```

AST · строки 86–89

```
87 Пустое тело функции.
```

<a id="sym-1496603"></a>

## FNullDynamicRHI::RHIDispatchIndirectComputeShader

Source/Runtime/NullDrv/Public/NullRHI.h, строка 91 · function

```
void FNullDynamicRHI::RHIDispatchIndirectComputeShader(FRHIBuffer * ArgumentBuffer,uint32 ArgumentOffset)
```

AST · строки 91–94

```
92 Пустое тело функции.
```

<a id="sym-1496604"></a>

## FNullDynamicRHI::RHICreateTransition

Source/Runtime/NullDrv/Public/NullRHI.h, строка 96 · function

```
void FNullDynamicRHI::RHICreateTransition(FRHITransition * Transition,const FRHITransitionCreateInfo & CreateInfo)
```

AST · строки 96–98

```
97 Пустое тело функции.
```

<a id="sym-1496605"></a>

## FNullDynamicRHI::RHIReleaseTransition

Source/Runtime/NullDrv/Public/NullRHI.h, строка 100 · function

```
void FNullDynamicRHI::RHIReleaseTransition(FRHITransition * Transition)
```

AST · строки 100–102

```
101 Пустое тело функции.
```

<a id="sym-1496606"></a>

## FNullDynamicRHI::RHIBeginTransitions

Source/Runtime/NullDrv/Public/NullRHI.h, строка 104 · function

```
void FNullDynamicRHI::RHIBeginTransitions(TArrayView<const FRHITransition * > Transitions)
```

AST · строки 104–106

```
105 Пустое тело функции.
```

<a id="sym-1496607"></a>

## FNullDynamicRHI::RHIEndTransitions

Source/Runtime/NullDrv/Public/NullRHI.h, строка 108 · function

```
void FNullDynamicRHI::RHIEndTransitions(TArrayView<const FRHITransition * > Transitions)
```

AST · строки 108–110

```
109 Пустое тело функции.
```

<a id="sym-1496608"></a>

## FNullDynamicRHI::RHISetMultipleViewports

Source/Runtime/NullDrv/Public/NullRHI.h, строка 112 · function

```
void FNullDynamicRHI::RHISetMultipleViewports(uint32 Count,const FViewportBounds * Data)
```

AST · строки 112–115

```
113 Пустое тело функции.
```

<a id="sym-1496609"></a>

## FNullDynamicRHI::RHICreateUniformBuffer

Source/Runtime/NullDrv/Public/NullRHI.h, строка 117 · function

```
FUniformBufferRHIRef FNullDynamicRHI::RHICreateUniformBuffer(const void * Contents,const FRHIUniformBufferLayout * Layout,EUniformBufferUsage Usage,EUniformBufferValidation Validation)
```

AST · строки 117–120

```
119 Возвращает new FRHIUniformBuffer(Layout)
```

<a id="sym-1496610"></a>

## FNullDynamicRHI::RHIUpdateUniformBuffer

Source/Runtime/NullDrv/Public/NullRHI.h, строка 122 · function

```
void FNullDynamicRHI::RHIUpdateUniformBuffer(FRHICommandListBase & RHICmdList,FRHIUniformBuffer * UniformBufferRHI,const void * Contents)
```

AST · строки 122–125

```
123 Пустое тело функции.
```

<a id="sym-1496611"></a>

## FNullDynamicRHI::FNullBuffer::FNullBuffer

Source/Runtime/NullDrv/Public/NullRHI.h, строка 130 · function

```
FNullDynamicRHI::FNullBuffer::FNullBuffer(const FRHIBufferCreateDesc & CreateDesc)
```

AST · строки 130–133

```
131 Инициализирует — : FRHIBuffer(CreateDesc)
132 Пустое тело функции.
```

<a id="sym-1496612"></a>

## FNullDynamicRHI::FNullBufferInitializer::__anond16af8900102

Source/Runtime/NullDrv/Public/NullRHI.h, строка 141 · function

```
FNullDynamicRHI::FNullBufferInitializer::__anond16af8900102(FRHICommandListBase&)
```

Лямбда AST · строки 141–143

```
140 Захват лямбды — [Buffer = TRefCountPtr<FNullBuffer>(Buffer)]
142 Возвращает TRefCountPtr<FRHIBuffer>(MoveTemp(Buffer))
```

<a id="sym-1496613"></a>

## FNullDynamicRHI::FNullBufferInitializer::FNullBufferInitializer

Source/Runtime/NullDrv/Public/NullRHI.h, строка 138 · function

```
FNullDynamicRHI::FNullBufferInitializer::FNullBufferInitializer(FRHICommandListBase & RHICmdList,FNullBuffer * Buffer,void * InWritableData,uint64 InWritableDataSize)
```

AST · строки 138–146

```
139 Инициализирует — : FRHIBufferInitializer(RHICmdList, Buffer, InWritableData, InWritableDataSize, [Buffer = TRefCountPtr<FNullBuffer>(Buffer)](FRHICommandListBase&) mutable { return TRefCountPtr<FRHIBuffer>(MoveTemp(Buffer)); } )
145 Пустое тело функции.
```

<a id="sym-1496614"></a>

## FNullDynamicRHI::RHICreateBufferInitializer

Source/Runtime/NullDrv/Public/NullRHI.h, строка 150 · function

```
FRHIBufferInitializer FNullDynamicRHI::RHICreateBufferInitializer(FRHICommandListBase & RHICmdList,const FRHIBufferCreateDesc & CreateDesc)
```

AST · строки 150–169

```
152 Если (CreateDesc.InitAction == ERHIBufferInitAction::ResourceArray && CreateDesc.InitialData)
154   Вызывает CreateDesc.InitialData->Discard()
157 Объявляет — void* WritableData = nullptr;
158 Объявляет — uint64 WritableDataSize = 0;
160 Если (CreateDesc.InitAction == ERHIBufferInitAction::Initializer)
162   Записывает в WritableData значение GetStaticBuffer(CreateDesc.Size)
163   Записывает в WritableDataSize значение CreateDesc.Size
166 Объявляет — FNullBuffer* Buffer = new FNullBuffer(CreateDesc);
168 Возвращает FNullBufferInitializer(RHICmdList, Buffer, WritableData, WritableDataSize)
```

<a id="sym-1496615"></a>

## FNullDynamicRHI::LockBuffer_BottomOfPipe

Source/Runtime/NullDrv/Public/NullRHI.h, строка 171 · function

```
void * FNullDynamicRHI::LockBuffer_BottomOfPipe(FRHICommandListBase & RHICmdList,FRHIBuffer * Buffer,uint32 Offset,uint32 SizeRHI,EResourceLockMode LockMode)
```

AST · строки 171–174

```
173 Возвращает GetStaticBuffer(Buffer->GetSize())
```

<a id="sym-1496616"></a>

## FNullDynamicRHI::UnlockBuffer_BottomOfPipe

Source/Runtime/NullDrv/Public/NullRHI.h, строка 176 · function

```
void FNullDynamicRHI::UnlockBuffer_BottomOfPipe(FRHICommandListBase & RHICmdList,FRHIBuffer * Buffer)
```

AST · строки 176–179

```
177 Пустое тело функции.
```

<a id="sym-1496617"></a>

## FNullDynamicRHI::RHIReplaceResources

Source/Runtime/NullDrv/Public/NullRHI.h, строка 181 · function

```
void FNullDynamicRHI::RHIReplaceResources(FRHICommandListBase & RHICmdList,TArray<FRHIResourceReplaceInfo> && ReplaceInfos)
```

AST · строки 181–184

```
182 Пустое тело функции.
```

<a id="sym-1496618"></a>

## FNullDynamicRHI::RHIClearUAVFloat

Source/Runtime/NullDrv/Public/NullRHI.h, строка 186 · function

```
void FNullDynamicRHI::RHIClearUAVFloat(FRHIUnorderedAccessView * UnorderedAccessViewRHI,const FVector4f & Values)
```

AST · строки 186–189

```
187 Пустое тело функции.
```

<a id="sym-1496619"></a>

## FNullDynamicRHI::RHIClearUAVUint

Source/Runtime/NullDrv/Public/NullRHI.h, строка 191 · function

```
void FNullDynamicRHI::RHIClearUAVUint(FRHIUnorderedAccessView * UnorderedAccessViewRHI,const FUintVector4 & Values)
```

AST · строки 191–194

```
192 Пустое тело функции.
```

<a id="sym-1496620"></a>

## FNullDynamicRHI::RHICalcTexturePlatformSize

Source/Runtime/NullDrv/Public/NullRHI.h, строка 196 · function

```
FRHICalcTextureSizeResult FNullDynamicRHI::RHICalcTexturePlatformSize(FRHITextureDesc const & Desc,uint32 FirstMipIndex)
```

AST · строки 196–199

```
198 Возвращает {}
```

<a id="sym-1496621"></a>

## FNullDynamicRHI::RHIGetTextureMemoryStats

Source/Runtime/NullDrv/Public/NullRHI.h, строка 201 · function

```
void FNullDynamicRHI::RHIGetTextureMemoryStats(FTextureMemoryStats & OutStats)
```

AST · строки 201–204

```
202 Пустое тело функции.
```

<a id="sym-1496622"></a>

## FNullDynamicRHI::RHIGetTextureMemoryVisualizeData

Source/Runtime/NullDrv/Public/NullRHI.h, строка 206 · function

```
bool FNullDynamicRHI::RHIGetTextureMemoryVisualizeData(FColor * TextureData,int32 SizeX,int32 SizeY,int32 Pitch,int32 PixelSize)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 206–209

```
208 Возвращает false
```

<a id="sym-1496623"></a>

## FNullDynamicRHI::FNullTexture::FNullTexture

Source/Runtime/NullDrv/Public/NullRHI.h, строка 214 · function

```
FNullDynamicRHI::FNullTexture::FNullTexture(const FRHITextureCreateDesc & InDesc)
```

AST · строки 214–216

```
215 Инициализирует — : FRHITexture(InDesc)
216 Пустое тело функции.
```

<a id="sym-1496624"></a>

## FNullDynamicRHI::FNullTextureInitializer::__anond16af8900202

Source/Runtime/NullDrv/Public/NullRHI.h, строка 224 · function

```
FNullDynamicRHI::FNullTextureInitializer::__anond16af8900202(FRHICommandListBase&)
```

Лямбда AST · строки 224–226

```
223 Захват лямбды — [Texture = TRefCountPtr<FRHITexture>(Texture)]
225 Возвращает MoveTemp(Texture)
```

<a id="sym-1496625"></a>

## FNullDynamicRHI::FNullTextureInitializer::__anond16af8900302

Source/Runtime/NullDrv/Public/NullRHI.h, строка 228 · function

```
FNullDynamicRHI::FNullTextureInitializer::__anond16af8900302(FRHITextureInitializer::FSubresourceIndex SubresourceIndex)
```

Лямбда AST · строки 228–241

```
227 Захват лямбды — [Texture = TRefCountPtr<FRHITexture>(Texture), WritableData = InWritableData]
229 Объявляет — const FRHITextureDesc& TextureDesc = Texture->GetDesc();
231 Объявляет — uint64 SubresourceStride = 0;
232 Объявляет — uint64 SubresourceSize = 0;
233 Объявляет — const uint64 Offset = UE::RHITextureUtils::CalculateSubresourceOffset(TextureDesc, SubresourceIndex.FaceIndex, SubresourceIndex.ArrayIndex, SubresourceIndex.MipIndex, SubresourceStride, SubresourceSize);
235 Объявляет — FRHITextureSubresourceInitializer Result{};
236 Записывает в Result.Data значение reinterpret_cast<uint8*>(WritableData) + Offset
237 Записывает в Result.Stride значение SubresourceStride
238 Записывает в Result.Size значение SubresourceSize
240 Возвращает Result
```

<a id="sym-1496626"></a>

## FNullDynamicRHI::FNullTextureInitializer::FNullTextureInitializer

Source/Runtime/NullDrv/Public/NullRHI.h, строка 221 · function

```
FNullDynamicRHI::FNullTextureInitializer::FNullTextureInitializer(FRHICommandListBase & RHICmdList,FRHITexture * Texture,void * InWritableData,uint64 InWritableDataSize)
```

AST · строки 221–244

```
222 Инициализирует — : FRHITextureInitializer(RHICmdList, Texture, InWritableData, InWritableDataSize, [Texture = TRefCountPtr<FRHITexture>(Texture)](FRHICommandListBase&) mutable { return MoveTemp(Texture); }, [Texture = TRefCountPtr<FRHITexture>(Texture), WritableData = InWritableData](FRHITextureInitializer::FSubresourceIndex SubresourceIndex) { const FRHITextureDesc& TextureDesc = Texture->GetDesc(); uint64 SubresourceStride = 0; uint64 SubresourceSize = 0; const uint64 Offset = UE::RHITextureUtils::CalculateSubresourceOffset(TextureDesc, SubresourceIndex.FaceIndex, SubresourceIndex.ArrayIndex, SubresourceIndex.MipIndex, SubresourceStride, SubresourceSize); FRHITextureSubresourceInitializer Result{}; Result.Data = reinterpret_cast<uint8*>(WritableData) + Offset; Result.Stride = SubresourceStride; Result.Size = SubresourceSize; return Result; } )
243 Пустое тело функции.
```

<a id="sym-1496627"></a>

## FNullDynamicRHI::RHICreateTextureInitializer

Source/Runtime/NullDrv/Public/NullRHI.h, строка 248 · function

```
FRHITextureInitializer FNullDynamicRHI::RHICreateTextureInitializer(FRHICommandListBase & RHICmdList,const FRHITextureCreateDesc & CreateDesc)
```

AST · строки 248–267

```
250 Если (CreateDesc.InitAction == ERHITextureInitAction::BulkData && CreateDesc.BulkData)
252   Вызывает CreateDesc.BulkData->Discard()
255 Объявляет — void* WritableData = nullptr;
256 Объявляет — uint64 WritableDataSize = 0;
258 Если (CreateDesc.InitAction == ERHITextureInitAction::Initializer)
260   Записывает в WritableDataSize значение UE::RHITextureUtils::CalculateTextureSize(CreateDesc)
261   Записывает в WritableData значение GetStaticBuffer(WritableDataSize)
264 Объявляет — FRHITexture* Texture = new FNullTexture(CreateDesc);
266 Возвращает FNullTextureInitializer(RHICmdList, Texture, WritableData, WritableDataSize)
```

<a id="sym-1496628"></a>

## FNullDynamicRHI::RHIAsyncCreateTexture2D

Source/Runtime/NullDrv/Public/NullRHI.h, строка 269 · function

```
FTextureRHIRef FNullDynamicRHI::RHIAsyncCreateTexture2D(uint32 SizeX,uint32 SizeY,uint8 Format,uint32 NumMips,ETextureCreateFlags Flags,ERHIAccess InResourceState,void ** InitialMipData,uint32 NumInitialMips,const TCHAR * DebugName,FGraphEventRef & OutCompletionEvent)
```

AST · строки 269–279

```
271 Объявляет — const FRHITextureCreateDesc Desc = FRHITextureCreateDesc::Create2D(DebugName, SizeX, SizeY, (EPixelFormat)Format) .SetClearValue(FClearValueBinding::None) .SetFlags(Flags) .SetNumMips(NumMips) .SetInitialState(InResourceState);
277 Записывает в OutCompletionEvent значение nullptr
278 Возвращает new FNullTexture(Desc)
```

<a id="sym-1496629"></a>

## FNullDynamicRHI::RHICreateShaderResourceView

Source/Runtime/NullDrv/Public/NullRHI.h, строка 281 · function

```
FShaderResourceViewRHIRef FNullDynamicRHI::RHICreateShaderResourceView(class FRHICommandListBase & RHICmdList,FRHIViewableResource * Resource,FRHIViewDesc const & ViewDesc)
```

AST · строки 281–284

```
283 Возвращает new FRHIShaderResourceView(Resource, ViewDesc)
```

<a id="sym-1496630"></a>

## FNullDynamicRHI::RHICreateUnorderedAccessView

Source/Runtime/NullDrv/Public/NullRHI.h, строка 286 · function

```
FUnorderedAccessViewRHIRef FNullDynamicRHI::RHICreateUnorderedAccessView(class FRHICommandListBase & RHICmdList,FRHIViewableResource * Resource,FRHIViewDesc const & ViewDesc)
```

AST · строки 286–289

```
288 Возвращает new FRHIUnorderedAccessView(Resource, ViewDesc)
```

<a id="sym-1496631"></a>

## FNullDynamicRHI::RHIComputeMemorySize

Source/Runtime/NullDrv/Public/NullRHI.h, строка 291 · function

```
uint32 FNullDynamicRHI::RHIComputeMemorySize(FRHITexture * TextureRHI)
```

AST · строки 291–294

```
293 Возвращает 0
```

<a id="sym-1496632"></a>

## FNullDynamicRHI::RHILockTexture

Source/Runtime/NullDrv/Public/NullRHI.h, строка 296 · function

```
FRHILockTextureResult FNullDynamicRHI::RHILockTexture(FRHICommandListImmediate & RHICmdList,const FRHILockTextureArgs & Arguments)
```

AST · строки 296–304

```
298 Объявляет — FRHITexture* Texture = Arguments.Texture;
300 Объявляет — FRHILockTextureResult Result{};
301 Записывает в Result.Data значение GetStaticTextureBuffer(Texture->GetSizeX(), Texture->GetSizeY(), Texture->GetFormat(), Result.Stride, &Result.ByteCount)
303 Возвращает Result
```

<a id="sym-1496633"></a>

## FNullDynamicRHI::RHIUnlockTexture

Source/Runtime/NullDrv/Public/NullRHI.h, строка 305 · function

```
void FNullDynamicRHI::RHIUnlockTexture(FRHICommandListImmediate & RHICmdList,const FRHILockTextureArgs & Arguments)
```

AST · строки 305–307

```
306 Пустое тело функции.
```

<a id="sym-1496634"></a>

## FNullDynamicRHI::RHIUpdateAllocationTags

Source/Runtime/NullDrv/Public/NullRHI.h, строка 310 · function

```
void FNullDynamicRHI::RHIUpdateAllocationTags(FRHICommandListBase & RHICmdList,FRHIBuffer * Buffer)
```

AST · строки 310–312

```
311 Пустое тело функции.
```

<a id="sym-1496635"></a>

## FNullDynamicRHI::RHIUpdateTexture2D

Source/Runtime/NullDrv/Public/NullRHI.h, строка 315 · function

```
void FNullDynamicRHI::RHIUpdateTexture2D(FRHICommandListBase &,FRHITexture * Texture,uint32 MipIndex,const struct FUpdateTextureRegion2D & UpdateRegion,uint32 SourcePitch,const uint8 * SourceData)
```

AST · строки 315–318

```
316 Пустое тело функции.
```

<a id="sym-1496636"></a>

## FNullDynamicRHI::RHIUpdateTexture3D

Source/Runtime/NullDrv/Public/NullRHI.h, строка 319 · function

```
void FNullDynamicRHI::RHIUpdateTexture3D(FRHICommandListBase &,FRHITexture * Texture,uint32 MipIndex,const struct FUpdateTextureRegion3D & UpdateRegion,uint32 SourceRowPitch,uint32 SourceDepthPitch,const uint8 * SourceData)
```

AST · строки 319–322

```
320 Пустое тело функции.
```

<a id="sym-1496637"></a>

## FNullDynamicRHI::RHICopyTexture

Source/Runtime/NullDrv/Public/NullRHI.h, строка 324 · function

```
void FNullDynamicRHI::RHICopyTexture(FRHITexture * SourceTexture,FRHITexture * DestTexture,const FRHICopyTextureInfo & CopyInfo)
```

AST · строки 324–327

```
325 Пустое тело функции.
```

<a id="sym-1496638"></a>

## FNullDynamicRHI::RHICopyBufferRegion

Source/Runtime/NullDrv/Public/NullRHI.h, строка 329 · function

```
void FNullDynamicRHI::RHICopyBufferRegion(FRHIBuffer * DestBuffer,uint64 DstOffset,FRHIBuffer * SourceBuffer,uint64 SrcOffset,uint64 NumBytes)
```

AST · строки 329–331

```
330 Пустое тело функции.
```

<a id="sym-1496639"></a>

## FNullDynamicRHI::RHIBindDebugLabelName

Source/Runtime/NullDrv/Public/NullRHI.h, строка 333 · function

```
void FNullDynamicRHI::RHIBindDebugLabelName(FRHICommandListBase & RHICmdList,FRHITexture * Texture,const TCHAR * Name)
```

AST · строки 333–336

```
334 Пустое тело функции.
```

<a id="sym-1496640"></a>

## FNullDynamicRHI::RHIReadSurfaceData

Source/Runtime/NullDrv/Public/NullRHI.h, строка 338 · function

```
void FNullDynamicRHI::RHIReadSurfaceData(FRHITexture * Texture,FIntRect Rect,TArray<FColor> & OutData,FReadSurfaceDataFlags InFlags)
```

AST · строки 338–341

```
340 Вызывает OutData.AddZeroed(Rect.Width() * Rect.Height())
```

<a id="sym-1496641"></a>

## FNullDynamicRHI::RHICreateGPUFence

Source/Runtime/NullDrv/Public/NullRHI.h, строка 344 · function

```
FGPUFenceRHIRef FNullDynamicRHI::RHICreateGPUFence(const FName & Name)
```

AST · строки 344–367

```
346 Операция — class FNullGPUFence final : public FRHIGPUFence { public: FNullGPUFence(const FName& Name) : FRHIGPUFence(Name) {} virtual void Clear() override { } virtual bool Poll() const override { return true; } virtual void Wait(FRHICommandListImmediate& RHICmdList, FRHIGPUMask GPUMask) const override { } }
366 Возвращает new FNullGPUFence(Name)
```

<a id="sym-1496642"></a>

## FNullDynamicRHI::RHICreateGPUFence::FNullGPUFence::FNullGPUFence

Source/Runtime/NullDrv/Public/NullRHI.h, строка 349 · function

```
FNullDynamicRHI::RHICreateGPUFence::FNullGPUFence::FNullGPUFence(const FName & Name)
```

AST · строки 349–351

```
350 Инициализирует — : FRHIGPUFence(Name)
351 Пустое тело функции.
```

<a id="sym-1496643"></a>

## FNullDynamicRHI::RHICreateGPUFence::FNullGPUFence::Clear

Source/Runtime/NullDrv/Public/NullRHI.h, строка 353 · function

```
void FNullDynamicRHI::RHICreateGPUFence::FNullGPUFence::Clear()
```

AST · строки 353–355

```
354 Пустое тело функции.
```

<a id="sym-1496644"></a>

## FNullDynamicRHI::RHICreateGPUFence::FNullGPUFence::Poll

Source/Runtime/NullDrv/Public/NullRHI.h, строка 357 · function

```
bool FNullDynamicRHI::RHICreateGPUFence::FNullGPUFence::Poll() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 357–360

```
359 Возвращает true
```

<a id="sym-1496645"></a>

## FNullDynamicRHI::RHICreateGPUFence::FNullGPUFence::Wait

Source/Runtime/NullDrv/Public/NullRHI.h, строка 362 · function

```
void FNullDynamicRHI::RHICreateGPUFence::FNullGPUFence::Wait(FRHICommandListImmediate & RHICmdList,FRHIGPUMask GPUMask) const
```

AST · строки 362–364

```
363 Пустое тело функции.
```

<a id="sym-1496646"></a>

## FNullDynamicRHI::RHIMapStagingSurface

Source/Runtime/NullDrv/Public/NullRHI.h, строка 369 · function

```
void FNullDynamicRHI::RHIMapStagingSurface(FRHITexture * Texture,FRHIGPUFence * Fence,void * & OutData,int32 & OutWidth,int32 & OutHeight,uint32 GPUIndex)
```

AST · строки 369–372

```
370 Пустое тело функции.
```

<a id="sym-1496647"></a>

## FNullDynamicRHI::RHIUnmapStagingSurface

Source/Runtime/NullDrv/Public/NullRHI.h, строка 375 · function

```
void FNullDynamicRHI::RHIUnmapStagingSurface(FRHITexture * Texture,uint32 GPUIndex)
```

AST · строки 375–378

```
376 Пустое тело функции.
```

<a id="sym-1496648"></a>

## FNullDynamicRHI::RHIReadSurfaceFloatData

Source/Runtime/NullDrv/Public/NullRHI.h, строка 380 · function

```
void FNullDynamicRHI::RHIReadSurfaceFloatData(FRHITexture * Texture,FIntRect Rect,TArray<FFloat16Color> & OutData,ECubeFace CubeFace,int32 ArrayIndex,int32 MipIndex)
```

AST · строки 380–383

```
381 Пустое тело функции.
```

<a id="sym-1496649"></a>

## FNullDynamicRHI::RHIRead3DSurfaceFloatData

Source/Runtime/NullDrv/Public/NullRHI.h, строка 385 · function

```
void FNullDynamicRHI::RHIRead3DSurfaceFloatData(FRHITexture * Texture,FIntRect Rect,FIntPoint ZMinMax,TArray<FFloat16Color> & OutData)
```

AST · строки 385–388

```
386 Пустое тело функции.
```

<a id="sym-1496650"></a>

## FNullDynamicRHI::RHICreateRenderQuery

Source/Runtime/NullDrv/Public/NullRHI.h, строка 392 · function

```
FRenderQueryRHIRef FNullDynamicRHI::RHICreateRenderQuery(ERenderQueryType QueryType)
```

AST · строки 392–395

```
394 Возвращает new FRHIRenderQuery()
```

<a id="sym-1496651"></a>

## FNullDynamicRHI::RHIBeginRenderQuery

Source/Runtime/NullDrv/Public/NullRHI.h, строка 397 · function

```
void FNullDynamicRHI::RHIBeginRenderQuery(FRHIRenderQuery * RenderQuery)
```

AST · строки 397–400

```
398 Пустое тело функции.
```

<a id="sym-1496652"></a>

## FNullDynamicRHI::RHIEndRenderQuery

Source/Runtime/NullDrv/Public/NullRHI.h, строка 401 · function

```
void FNullDynamicRHI::RHIEndRenderQuery(FRHIRenderQuery * RenderQuery)
```

AST · строки 401–404

```
402 Пустое тело функции.
```

<a id="sym-1496653"></a>

## FNullDynamicRHI::RHIGetRenderQueryResult

Source/Runtime/NullDrv/Public/NullRHI.h, строка 407 · function

```
bool FNullDynamicRHI::RHIGetRenderQueryResult(FRHIRenderQuery * RenderQuery,uint64 & OutResult,bool bWait,uint32 GPUIndex=INDEX_NONE)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 407–410

```
409 Возвращает true
```

<a id="sym-1496654"></a>

## FNullDynamicRHI::RHIEndDrawingViewport

Source/Runtime/NullDrv/Public/NullRHI.h, строка 412 · function

```
void FNullDynamicRHI::RHIEndDrawingViewport(FRHICommandListImmediate & RHICmdList,FRHIViewport * Viewport,const FRHIPresentArgs & PresentArgs)
```

AST · строки 412–414

```
413 Пустое тело функции.
```

<a id="sym-1496655"></a>

## FNullDynamicRHI::RHIGetViewportBackBuffer

Source/Runtime/NullDrv/Public/NullRHI.h, строка 416 · function

```
FTextureRHIRef FNullDynamicRHI::RHIGetViewportBackBuffer(FRHIViewport * Viewport)
```

AST · строки 416–423

```
418 Объявляет — const FRHITextureCreateDesc Desc = FRHITextureCreateDesc::Create2D(TEXT("FNullDynamicRHI::RHIGetViewportBackBuffer"), 1, 1, PF_B8G8R8A8) .SetFlags(ETextureCreateFlags::RenderTargetable);
422 Возвращает new FNullTexture(Desc)
```

<a id="sym-1496656"></a>

## FNullDynamicRHI::RHIEndFrame

Source/Runtime/NullDrv/Public/NullRHI.h, строка 425 · prototype

```
void FNullDynamicRHI::RHIEndFrame(const FRHIEndFrameArgs & Args)
```

[Разбор связанной реализации](symbols-1497.md#sym-1496581)

<a id="sym-1496657"></a>

## FNullDynamicRHI::RHIAliasTextureResources

Source/Runtime/NullDrv/Public/NullRHI.h, строка 427 · function

```
void FNullDynamicRHI::RHIAliasTextureResources(FTextureRHIRef & DestTexture,FTextureRHIRef & SrcTexture)
```

AST · строки 427–430

```
428 Пустое тело функции.
```

<a id="sym-1496658"></a>

## FNullDynamicRHI::RHICreateViewport

Source/Runtime/NullDrv/Public/NullRHI.h, строка 432 · function

```
FViewportRHIRef FNullDynamicRHI::RHICreateViewport(void * WindowHandle,uint32 SizeX,uint32 SizeY,bool bIsFullscreen,EPixelFormat PixelFormat)
```

AST · строки 432–435

```
434 Возвращает new FRHIViewport()
```

<a id="sym-1496659"></a>

## FNullDynamicRHI::RHIResizeViewport

Source/Runtime/NullDrv/Public/NullRHI.h, строка 437 · function

```
void FNullDynamicRHI::RHIResizeViewport(FRHIViewport * Viewport,uint32 SizeX,uint32 SizeY,bool bIsFullscreen,EPixelFormat PixelFormat)
```

AST · строки 437–440

```
438 Пустое тело функции.
```

<a id="sym-1496660"></a>

## FNullDynamicRHI::RHITick

Source/Runtime/NullDrv/Public/NullRHI.h, строка 442 · function

```
void FNullDynamicRHI::RHITick(float DeltaTime)
```

AST · строки 442–445

```
443 Пустое тело функции.
```

<a id="sym-1496661"></a>

## FNullDynamicRHI::RHISetStreamSource

Source/Runtime/NullDrv/Public/NullRHI.h, строка 447 · function

```
void FNullDynamicRHI::RHISetStreamSource(uint32 StreamIndex,FRHIBuffer * VertexBuffer,uint32 Offset)
```

AST · строки 447–449

```
448 Пустое тело функции.
```

<a id="sym-1496662"></a>

## FNullDynamicRHI::RHISetRasterizerState

Source/Runtime/NullDrv/Public/NullRHI.h, строка 451 · function

```
void FNullDynamicRHI::RHISetRasterizerState(FRHIRasterizerState * NewState)
```

AST · строки 451–454

```
452 Пустое тело функции.
```

<a id="sym-1496663"></a>

## FNullDynamicRHI::RHISetViewport

Source/Runtime/NullDrv/Public/NullRHI.h, строка 456 · function

```
void FNullDynamicRHI::RHISetViewport(float MinX,float MinY,float MinZ,float MaxX,float MaxY,float MaxZ)
```

AST · строки 456–459

```
457 Пустое тело функции.
```

<a id="sym-1496664"></a>

## FNullDynamicRHI::RHISetScissorRect

Source/Runtime/NullDrv/Public/NullRHI.h, строка 461 · function

```
void FNullDynamicRHI::RHISetScissorRect(bool bEnable,uint32 MinX,uint32 MinY,uint32 MaxX,uint32 MaxY)
```

AST · строки 461–463

```
462 Пустое тело функции.
```

<a id="sym-1496665"></a>

## FNullDynamicRHI::RHISetBoundShaderState

Source/Runtime/NullDrv/Public/NullRHI.h, строка 465 · function

```
void FNullDynamicRHI::RHISetBoundShaderState(FRHIBoundShaderState * BoundShaderState)
```

AST · строки 465–467

```
466 Пустое тело функции.
```

<a id="sym-1496666"></a>

## FNullDynamicRHI::RHISetShaderParameters

Source/Runtime/NullDrv/Public/NullRHI.h, строка 469 · function

```
void FNullDynamicRHI::RHISetShaderParameters(FRHIGraphicsShader * Shader,TConstArrayView<uint8> InParametersData,TConstArrayView<FRHIShaderParameter> InParameters,TConstArrayView<FRHIShaderParameterResource> InResourceParameters,TConstArrayView<FRHIShaderParameterResource> InBindlessParameters)
```

AST · строки 469–471

```
470 Пустое тело функции.
```

<a id="sym-1496667"></a>

## FNullDynamicRHI::RHISetShaderParameters

Source/Runtime/NullDrv/Public/NullRHI.h, строка 473 · function

```
void FNullDynamicRHI::RHISetShaderParameters(FRHIComputeShader * Shader,TConstArrayView<uint8> InParametersData,TConstArrayView<FRHIShaderParameter> InParameters,TConstArrayView<FRHIShaderParameterResource> InResourceParameters,TConstArrayView<FRHIShaderParameterResource> InBindlessParameters)
```

AST · строки 473–475

```
474 Пустое тело функции.
```

<a id="sym-1496668"></a>

## FNullDynamicRHI::RHISetDepthStencilState

Source/Runtime/NullDrv/Public/NullRHI.h, строка 477 · function

```
void FNullDynamicRHI::RHISetDepthStencilState(FRHIDepthStencilState * NewState,uint32 StencilRef)
```

AST · строки 477–480

```
478 Пустое тело функции.
```

<a id="sym-1496669"></a>

## FNullDynamicRHI::RHISetBlendState

Source/Runtime/NullDrv/Public/NullRHI.h, строка 482 · function

```
void FNullDynamicRHI::RHISetBlendState(FRHIBlendState * NewState,const FLinearColor & BlendFactor)
```

AST · строки 482–485

```
483 Пустое тело функции.
```

<a id="sym-1496670"></a>

## FNullDynamicRHI::RHIBeginRenderPass

Source/Runtime/NullDrv/Public/NullRHI.h, строка 487 · function

```
void FNullDynamicRHI::RHIBeginRenderPass(const FRHIRenderPassInfo & InInfo,const TCHAR * InName)
```

AST · строки 487–489

```
488 Пустое тело функции.
```

<a id="sym-1496671"></a>

## FNullDynamicRHI::RHIEndRenderPass

Source/Runtime/NullDrv/Public/NullRHI.h, строка 491 · function

```
void FNullDynamicRHI::RHIEndRenderPass()
```

AST · строки 491–493

```
492 Пустое тело функции.
```

<a id="sym-1496672"></a>

## FNullDynamicRHI::RHIDrawPrimitive

Source/Runtime/NullDrv/Public/NullRHI.h, строка 495 · function

```
void FNullDynamicRHI::RHIDrawPrimitive(uint32 BaseVertexIndex,uint32 NumPrimitives,uint32 NumInstances)
```

AST · строки 495–497

```
496 Пустое тело функции.
```

<a id="sym-1496673"></a>

## FNullDynamicRHI::RHIDrawPrimitiveIndirect

Source/Runtime/NullDrv/Public/NullRHI.h, строка 499 · function

```
void FNullDynamicRHI::RHIDrawPrimitiveIndirect(FRHIBuffer * ArgumentBuffer,uint32 ArgumentOffset)
```

AST · строки 499–501

```
500 Пустое тело функции.
```

<a id="sym-1496674"></a>

## FNullDynamicRHI::RHIDrawIndexedPrimitive

Source/Runtime/NullDrv/Public/NullRHI.h, строка 503 · function

```
void FNullDynamicRHI::RHIDrawIndexedPrimitive(FRHIBuffer * IndexBuffer,int32 BaseVertexIndex,uint32 FirstInstance,uint32 NumVertices,uint32 StartIndex,uint32 NumPrimitives,uint32 NumInstances)
```

AST · строки 503–505

```
504 Пустое тело функции.
```

<a id="sym-1496675"></a>

## FNullDynamicRHI::RHIDrawIndexedPrimitiveIndirect

Source/Runtime/NullDrv/Public/NullRHI.h, строка 507 · function

```
void FNullDynamicRHI::RHIDrawIndexedPrimitiveIndirect(FRHIBuffer * IndexBuffer,FRHIBuffer * ArgumentBuffer,uint32 ArgumentOffset)
```

AST · строки 507–509

```
508 Пустое тело функции.
```

<a id="sym-1496676"></a>

## FNullDynamicRHI::RHIMultiDrawIndexedPrimitiveIndirect

Source/Runtime/NullDrv/Public/NullRHI.h, строка 511 · function

```
void FNullDynamicRHI::RHIMultiDrawIndexedPrimitiveIndirect(FRHIBuffer * IndexBuffer,FRHIBuffer * ArgumentBuffer,uint32 ArgumentOffset,FRHIBuffer * CountBuffer,uint32 CountBufferOffset,uint32 MaxDrawArguments)
```

AST · строки 511–513

```
512 Пустое тело функции.
```

<a id="sym-1496677"></a>

## FNullDynamicRHI::RHIBlockUntilGPUIdle

Source/Runtime/NullDrv/Public/NullRHI.h, строка 515 · function

```
void FNullDynamicRHI::RHIBlockUntilGPUIdle()
```

AST · строки 515–517

```
516 Пустое тело функции.
```

<a id="sym-1496678"></a>

## FNullDynamicRHI::RHIGetAvailableResolutions

Source/Runtime/NullDrv/Public/NullRHI.h, строка 518 · function

```
bool FNullDynamicRHI::RHIGetAvailableResolutions(FScreenResolutionArray & Resolutions,bool bIgnoreRefreshRate)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 518–521

```
520 Возвращает false
```

<a id="sym-1496679"></a>

## FNullDynamicRHI::RHIGetSupportedResolution

Source/Runtime/NullDrv/Public/NullRHI.h, строка 522 · function

```
void FNullDynamicRHI::RHIGetSupportedResolution(uint32 & Width,uint32 & Height)
```

AST · строки 522–525

```
523 Пустое тело функции.
```

<a id="sym-1496680"></a>

## FNullDynamicRHI::RHIEnableDepthBoundsTest

Source/Runtime/NullDrv/Public/NullRHI.h, строка 526 · function

```
void FNullDynamicRHI::RHIEnableDepthBoundsTest(bool bEnable)
```

AST · строки 526–528

```
527 Пустое тело функции.
```

<a id="sym-1496681"></a>

## FNullDynamicRHI::RHISetDepthBounds

Source/Runtime/NullDrv/Public/NullRHI.h, строка 529 · function

```
void FNullDynamicRHI::RHISetDepthBounds(float MinDepth,float MaxDepth)
```

AST · строки 529–531

```
530 Пустое тело функции.
```

<a id="sym-1496682"></a>

## FNullDynamicRHI::RHISetShadingRate

Source/Runtime/NullDrv/Public/NullRHI.h, строка 532 · function

```
void FNullDynamicRHI::RHISetShadingRate(EVRSShadingRate ShadingRate,EVRSRateCombiner Combiner)
```

AST · строки 532–534

```
533 Пустое тело функции.
```

<a id="sym-1496683"></a>

## FNullDynamicRHI::RHIGetNativeDevice

Source/Runtime/NullDrv/Public/NullRHI.h, строка 535 · function

```
void * FNullDynamicRHI::RHIGetNativeDevice()
```

AST · строки 535–538

```
537 Возвращает 0
```

<a id="sym-1496684"></a>

## FNullDynamicRHI::RHISetStaticUniformBuffers

Source/Runtime/NullDrv/Public/NullRHI.h, строка 540 · function

```
void FNullDynamicRHI::RHISetStaticUniformBuffers(const FUniformBufferStaticBindings & InUniformBuffers)
```

AST · строки 540–542

```
541 Пустое тело функции.
```

<a id="sym-1496685"></a>

## FNullDynamicRHI::RHISetStaticUniformBuffer

Source/Runtime/NullDrv/Public/NullRHI.h, строка 544 · function

```
void FNullDynamicRHI::RHISetStaticUniformBuffer(FUniformBufferStaticSlot Slot,FRHIUniformBuffer * UniformBuffer)
```

AST · строки 544–546

```
545 Пустое тело функции.
```

<a id="sym-1496686"></a>

## FNullDynamicRHI::RHIBeginBreadcrumbGPU

Source/Runtime/NullDrv/Public/NullRHI.h, строка 549 · function

```
void FNullDynamicRHI::RHIBeginBreadcrumbGPU(FRHIBreadcrumbNode * Breadcrumb)
```

AST · строки 549–551

```
550 Пустое тело функции.
```

<a id="sym-1496687"></a>

## FNullDynamicRHI::RHIEndBreadcrumbGPU

Source/Runtime/NullDrv/Public/NullRHI.h, строка 552 · function

```
void FNullDynamicRHI::RHIEndBreadcrumbGPU(FRHIBreadcrumbNode * Breadcrumb)
```

AST · строки 552–554

```
553 Пустое тело функции.
```

<a id="sym-1496688"></a>

## FNullDynamicRHI::RHIGetDefaultContext

Source/Runtime/NullDrv/Public/NullRHI.h, строка 557 · function

```
class:IRHICommandContext * FNullDynamicRHI::RHIGetDefaultContext()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 557–560

```
559 Возвращает this
```

<a id="sym-1496689"></a>

## FNullDynamicRHI::RHIGetCommandContext

Source/Runtime/NullDrv/Public/NullRHI.h, строка 562 · function

```
IRHIComputeContext * FNullDynamicRHI::RHIGetCommandContext(ERHIPipeline Pipeline)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 562–565

```
564 Возвращает nullptr
```

<a id="sym-1496690"></a>

## FNullDynamicRHI::RHIFinalizeContexts

Source/Runtime/NullDrv/Public/NullRHI.h, строка 567 · function

```
FRHIFinalizeContextsResult FNullDynamicRHI::RHIFinalizeContexts(FRHIFinalizeContextsArgs && Args)
```

AST · строки 567–570

```
569 Возвращает {}
```

<a id="sym-1496691"></a>

## FNullDynamicRHI::RHISubmitCommandLists

Source/Runtime/NullDrv/Public/NullRHI.h, строка 572 · function

```
void FNullDynamicRHI::RHISubmitCommandLists(FRHISubmitCommandListsArgs && Args)
```

AST · строки 572–574

```
573 Пустое тело функции.
```

<a id="sym-1496692"></a>

## FNullDynamicRHI::GetStaticBuffer

Source/Runtime/NullDrv/Public/NullRHI.h, строка 580 · prototype

```
void * FNullDynamicRHI::GetStaticBuffer(size_t Size)
```

[Разбор связанной реализации](symbols-1497.md#sym-1496579)

Комментарий исходника

```
Allocates a static buffer for RHI functions to return as a write destination.
```

<a id="sym-1496693"></a>

## FNullDynamicRHI::GetStaticTextureBuffer

Source/Runtime/NullDrv/Public/NullRHI.h, строка 581 · prototype

```
void * FNullDynamicRHI::GetStaticTextureBuffer(int32 SizeX,int32 SizeY,EPixelFormat Format,uint32 & DestStride,uint64 * OutLockedByteCount=nullptr)
```

[Разбор связанной реализации](symbols-1497.md#sym-1496580)

<a id="sym-1496694"></a>

## FNullInstallBundleManager::HasBundleSource

Source/Runtime/NullInstallBundleManager/Private/NullInstallBundleManager.cpp, строка 9 · function

```
bool FNullInstallBundleManager::HasBundleSource(FInstallBundleSourceType SourceType) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 9–12

```
11 Возвращает false
```

<a id="sym-1496695"></a>

## FNullInstallBundleManager::PushInitErrorCallback

Source/Runtime/NullInstallBundleManager/Private/NullInstallBundleManager.cpp, строка 14 · function

```
FDelegateHandle FNullInstallBundleManager::PushInitErrorCallback(FInstallBundleManagerInitErrorHandler Callback)
```

Возвращает результат FDelegateHandle без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14–17

```
16 Возвращает FDelegateHandle()
```

<a id="sym-1496696"></a>

## FNullInstallBundleManager::PopInitErrorCallback

Source/Runtime/NullInstallBundleManager/Private/NullInstallBundleManager.cpp, строка 19 · function

```
void FNullInstallBundleManager::PopInitErrorCallback()
```

AST · строки 19–21

```
20 Пустое тело функции.
```

<a id="sym-1496697"></a>

## FNullInstallBundleManager::PopInitErrorCallback

Source/Runtime/NullInstallBundleManager/Private/NullInstallBundleManager.cpp, строка 23 · function

```
void FNullInstallBundleManager::PopInitErrorCallback(FDelegateHandle Handle)
```

AST · строки 23–25

```
24 Пустое тело функции.
```

<a id="sym-1496698"></a>

## FNullInstallBundleManager::PopInitErrorCallback

Source/Runtime/NullInstallBundleManager/Private/NullInstallBundleManager.cpp, строка 27 · function

```
void FNullInstallBundleManager::PopInitErrorCallback(FDelegateUserObjectConst InUserObject)
```

AST · строки 27–29

```
28 Пустое тело функции.
```

<a id="sym-1496699"></a>

## FNullInstallBundleManager::GetInitState

Source/Runtime/NullInstallBundleManager/Private/NullInstallBundleManager.cpp, строка 31 · function

```
EInstallBundleManagerInitState FNullInstallBundleManager::GetInitState() const
```

AST · строки 31–34

```
33 Возвращает EInstallBundleManagerInitState::Succeeded
```

<a id="sym-1496700"></a>

## FNullInstallBundleManager::RequestUpdateContent

Source/Runtime/NullInstallBundleManager/Private/NullInstallBundleManager.cpp, строка 36 · function

```
TValueOrError<FInstallBundleRequestInfo,EInstallBundleResult> FNullInstallBundleManager::RequestUpdateContent(TArrayView<const FName> BundleNames,EInstallBundleRequestFlags Flags,ELogVerbosity::Type LogVerbosityOverride=ELogVerbosity::NoLogging,InstallBundleUtil::FContentRequestSharedContextPtr RequestSharedContext=nullptr)
```

AST · строки 36–39

```
38 Возвращает MakeValue(FInstallBundleRequestInfo())
```

<a id="sym-1496701"></a>

## FNullInstallBundleManager::GetContentState

Source/Runtime/NullInstallBundleManager/Private/NullInstallBundleManager.cpp, строка 41 · function

```
FDelegateHandle FNullInstallBundleManager::GetContentState(TArrayView<const FName> BundleNames,EInstallBundleGetContentStateFlags Flags,bool bAddDependencies,FInstallBundleGetContentStateDelegate Callback,FName RequestTag)
```

AST · строки 41–46

```
43 Объявляет — FInstallBundleCombinedContentState State;
44 Вызывает Callback.ExecuteIfBound(State)
45 Возвращает Callback.GetHandle()
```

<a id="sym-1496702"></a>

## FNullInstallBundleManager::CancelAllGetContentStateRequestsForTag

Source/Runtime/NullInstallBundleManager/Private/NullInstallBundleManager.cpp, строка 48 · function

```
void FNullInstallBundleManager::CancelAllGetContentStateRequestsForTag(FName RequestTag)
```

AST · строки 48–50

```
49 Пустое тело функции.
```

<a id="sym-1496703"></a>

## FNullInstallBundleManager::CancelAllGetContentStateRequests

Source/Runtime/NullInstallBundleManager/Private/NullInstallBundleManager.cpp, строка 52 · function

```
void FNullInstallBundleManager::CancelAllGetContentStateRequests(FDelegateHandle Handle)
```

AST · строки 52–54

```
53 Пустое тело функции.
```

<a id="sym-1496704"></a>

## FNullInstallBundleManager::GetInstallState

Source/Runtime/NullInstallBundleManager/Private/NullInstallBundleManager.cpp, строка 56 · function

```
FDelegateHandle FNullInstallBundleManager::GetInstallState(TArrayView<const FName> BundleNames,bool bAddDependencies,FInstallBundleGetInstallStateDelegate Callback,FName RequestTag=NAME_None)
```

AST · строки 56–61

```
58 Объявляет — FInstallBundleCombinedInstallState State;
59 Вызывает Callback.ExecuteIfBound(State)
60 Возвращает Callback.GetHandle()
```

<a id="sym-1496705"></a>

## FNullInstallBundleManager::GetInstallStateSynchronous

Source/Runtime/NullInstallBundleManager/Private/NullInstallBundleManager.cpp, строка 63 · function

```
TValueOrError<FInstallBundleCombinedInstallState,EInstallBundleResult> FNullInstallBundleManager::GetInstallStateSynchronous(TArrayView<const FName> BundleNames,bool bAddDependencies) const
```

AST · строки 63–66

```
65 Возвращает MakeValue(FInstallBundleCombinedInstallState())
```

<a id="sym-1496706"></a>

## FNullInstallBundleManager::GetAllMountedBundles

Source/Runtime/NullInstallBundleManager/Private/NullInstallBundleManager.cpp, строка 68 · function

```
EInstallBundleResult FNullInstallBundleManager::GetAllMountedBundles(TArray<FName> & OutBundleNames) const
```

AST · строки 68–71

```
70 Возвращает EInstallBundleResult::OK
```

<a id="sym-1496707"></a>

## FNullInstallBundleManager::GetAllBundlesWithState

Source/Runtime/NullInstallBundleManager/Private/NullInstallBundleManager.cpp, строка 73 · function

```
EInstallBundleResult FNullInstallBundleManager::GetAllBundlesWithState(EInstallBundleInstallState InstallState,TArray<FName> & OutBundleNames) const
```

AST · строки 73–76

```
75 Возвращает EInstallBundleResult::OK
```

<a id="sym-1496708"></a>

## FNullInstallBundleManager::CancelAllGetInstallStateRequestsForTag

Source/Runtime/NullInstallBundleManager/Private/NullInstallBundleManager.cpp, строка 78 · function

```
void FNullInstallBundleManager::CancelAllGetInstallStateRequestsForTag(FName RequestTag)
```

AST · строки 78–80

```
79 Пустое тело функции.
```

<a id="sym-1496709"></a>

## FNullInstallBundleManager::CancelAllGetInstallStateRequests

Source/Runtime/NullInstallBundleManager/Private/NullInstallBundleManager.cpp, строка 82 · function

```
void FNullInstallBundleManager::CancelAllGetInstallStateRequests(FDelegateHandle Handle)
```

AST · строки 82–84

```
83 Пустое тело функции.
```

<a id="sym-1496710"></a>

## FNullInstallBundleManager::RequestReleaseContent

Source/Runtime/NullInstallBundleManager/Private/NullInstallBundleManager.cpp, строка 86 · function

```
TValueOrError<FInstallBundleReleaseRequestInfo,EInstallBundleResult> FNullInstallBundleManager::RequestReleaseContent(TArrayView<const FName> ReleaseNames,EInstallBundleReleaseRequestFlags Flags,TArrayView<const FName> KeepNames=TArrayView<const FName> (),ELogVerbosity::Type LogVerbosityOverride=ELogVerbosity::NoLogging)
```

AST · строки 86–89

```
88 Возвращает MakeValue(FInstallBundleReleaseRequestInfo())
```

<a id="sym-1496711"></a>

## FNullInstallBundleManager::FlushCache

Source/Runtime/NullInstallBundleManager/Private/NullInstallBundleManager.cpp, строка 91 · function

```
EInstallBundleResult FNullInstallBundleManager::FlushCache(FInstallBundleSourceOrCache SourceOrCache,FInstallBundleManagerFlushCacheCompleteDelegate Callback,ELogVerbosity::Type LogVerbosityOverride=ELogVerbosity::NoLogging)
```

AST · строки 91–95

```
93 Вызывает Callback.ExecuteIfBound()
94 Возвращает EInstallBundleResult::OK
```

<a id="sym-1496712"></a>

## FNullInstallBundleManager::GetCacheStats

Source/Runtime/NullInstallBundleManager/Private/NullInstallBundleManager.cpp, строка 98 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS TArray<FInstallBundleCacheStats> FNullInstallBundleManager::GetCacheStats(EInstallBundleCacheDumpToLog DumpToLog,ELogVerbosity::Type LogVerbosityOverride=ELogVerbosity::NoLogging)
```

AST · строки 98–101

```
100 Возвращает TArray<FInstallBundleCacheStats>()
```

<a id="sym-1496713"></a>

## FNullInstallBundleManager::GetCacheStats

Source/Runtime/NullInstallBundleManager/Private/NullInstallBundleManager.cpp, строка 103 · function

```
TOptional<FInstallBundleCacheStats> FNullInstallBundleManager::GetCacheStats(FInstallBundleSourceOrCache SourceOrCache,EInstallBundleCacheDumpToLog DumpToLog,ELogVerbosity::Type LogVerbosityOverride=ELogVerbosity::NoLogging)
```

AST · строки 103–106

```
105 Возвращает TOptional<FInstallBundleCacheStats>()
```

<a id="sym-1496714"></a>

## FNullInstallBundleManager::GetCacheStats

Source/Runtime/NullInstallBundleManager/Private/NullInstallBundleManager.cpp, строка 109 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS TArray<FInstallBundleCacheStats> FNullInstallBundleManager::GetCacheStats(EInstallBundleCacheStatsFlags Flags=EInstallBundleCacheStatsFlags::None,ELogVerbosity::Type LogVerbosityOverride=ELogVerbosity::NoLogging)
```

AST · строки 109–112

```
111 Возвращает TArray<FInstallBundleCacheStats>()
```

<a id="sym-1496715"></a>

## FNullInstallBundleManager::GetCacheStats

Source/Runtime/NullInstallBundleManager/Private/NullInstallBundleManager.cpp, строка 114 · function

```
TOptional<FInstallBundleCacheStats> FNullInstallBundleManager::GetCacheStats(FInstallBundleSourceOrCache SourceOrCache,EInstallBundleCacheStatsFlags Flags=EInstallBundleCacheStatsFlags::None,ELogVerbosity::Type LogVerbosityOverride=ELogVerbosity::NoLogging)
```

AST · строки 114–117

```
116 Возвращает TOptional<FInstallBundleCacheStats>()
```

<a id="sym-1496716"></a>

## FNullInstallBundleManager::RequestRemoveContentOnNextInit

Source/Runtime/NullInstallBundleManager/Private/NullInstallBundleManager.cpp, строка 119 · function

```
void FNullInstallBundleManager::RequestRemoveContentOnNextInit(TArrayView<const FName> RemoveNames,TArrayView<const FName> KeepNames=TArrayView<const FName> ())
```

AST · строки 119–121

```
120 Пустое тело функции.
```

<a id="sym-1496717"></a>

## FNullInstallBundleManager::CancelRequestRemoveContentOnNextInit

Source/Runtime/NullInstallBundleManager/Private/NullInstallBundleManager.cpp, строка 123 · function

```
void FNullInstallBundleManager::CancelRequestRemoveContentOnNextInit(TArrayView<const FName> BundleNames)
```

AST · строки 123–125

```
124 Пустое тело функции.
```

<a id="sym-1496718"></a>

## FNullInstallBundleManager::GetRequestedRemoveContentOnNextInit

Source/Runtime/NullInstallBundleManager/Private/NullInstallBundleManager.cpp, строка 127 · function

```
TArray<FName> FNullInstallBundleManager::GetRequestedRemoveContentOnNextInit() const
```

AST · строки 127–130

```
129 Возвращает TArray<FName>()
```

<a id="sym-1496719"></a>

## FNullInstallBundleManager::CancelUpdateContent

Source/Runtime/NullInstallBundleManager/Private/NullInstallBundleManager.cpp, строка 132 · function

```
void FNullInstallBundleManager::CancelUpdateContent(TArrayView<const FName> BundleNames)
```

AST · строки 132–134

```
133 Пустое тело функции.
```

<a id="sym-1496720"></a>

## FNullInstallBundleManager::PauseUpdateContent

Source/Runtime/NullInstallBundleManager/Private/NullInstallBundleManager.cpp, строка 136 · function

```
void FNullInstallBundleManager::PauseUpdateContent(TArrayView<const FName> BundleNames)
```

AST · строки 136–139

```
137 Пустое тело функции.
```

<a id="sym-1496721"></a>

## FNullInstallBundleManager::ResumeUpdateContent

Source/Runtime/NullInstallBundleManager/Private/NullInstallBundleManager.cpp, строка 141 · function

```
void FNullInstallBundleManager::ResumeUpdateContent(TArrayView<const FName> BundleNames)
```

AST · строки 141–143

```
142 Пустое тело функции.
```

<a id="sym-1496722"></a>

## FNullInstallBundleManager::RequestPausedBundleCallback

Source/Runtime/NullInstallBundleManager/Private/NullInstallBundleManager.cpp, строка 145 · function

```
void FNullInstallBundleManager::RequestPausedBundleCallback()
```

AST · строки 145–147

```
146 Пустое тело функции.
```

<a id="sym-1496723"></a>

## FNullInstallBundleManager::GetBundleProgress

Source/Runtime/NullInstallBundleManager/Private/NullInstallBundleManager.cpp, строка 149 · function

```
TOptional<FInstallBundleProgress> FNullInstallBundleManager::GetBundleProgress(FName BundleName) const
```

AST · строки 149–152

```
151 Возвращает TOptional<FInstallBundleProgress>()
```

<a id="sym-1496724"></a>

## FNullInstallBundleManager::GetModifyableContentRequestFlags

Source/Runtime/NullInstallBundleManager/Private/NullInstallBundleManager.cpp, строка 154 · function

```
EInstallBundleRequestFlags FNullInstallBundleManager::GetModifyableContentRequestFlags() const
```

AST · строки 154–157

```
156 Возвращает EInstallBundleRequestFlags::None
```

<a id="sym-1496725"></a>

## FNullInstallBundleManager::UpdateContentRequestFlags

Source/Runtime/NullInstallBundleManager/Private/NullInstallBundleManager.cpp, строка 159 · function

```
void FNullInstallBundleManager::UpdateContentRequestFlags(TArrayView<const FName> BundleNames,EInstallBundleRequestFlags AddFlags,EInstallBundleRequestFlags RemoveFlags)
```

AST · строки 159–161

```
160 Пустое тело функции.
```

<a id="sym-1496726"></a>

## FNullInstallBundleManager::SetCellularPreference

Source/Runtime/NullInstallBundleManager/Private/NullInstallBundleManager.cpp, строка 163 · function

```
void FNullInstallBundleManager::SetCellularPreference(int32 Value)
```

AST · строки 163–165

```
164 Пустое тело функции.
```

<a id="sym-1496727"></a>

## FNullInstallBundleManager::SetLimitedDataPreference

Source/Runtime/NullInstallBundleManager/Private/NullInstallBundleManager.cpp, строка 167 · function

```
void FNullInstallBundleManager::SetLimitedDataPreference(int32 Value)
```

AST · строки 167–169

```
168 Пустое тело функции.
```

<a id="sym-1496728"></a>

## FNullInstallBundleManager::SetCacheSize

Source/Runtime/NullInstallBundleManager/Private/NullInstallBundleManager.cpp, строка 171 · function

```
void FNullInstallBundleManager::SetCacheSize(FName CacheName,uint64 CacheSize)
```

AST · строки 171–173

```
172 Пустое тело функции.
```

<a id="sym-1496729"></a>

## FNullInstallBundleManager::SupportsEarlyStartupPatching

Source/Runtime/NullInstallBundleManager/Private/NullInstallBundleManager.cpp, строка 175 · function

```
bool FNullInstallBundleManager::SupportsEarlyStartupPatching() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 175–178

```
177 Возвращает false
```

<a id="sym-1496730"></a>

## FNullInstallBundleManager::IsNullInterface

Source/Runtime/NullInstallBundleManager/Private/NullInstallBundleManager.cpp, строка 180 · function

```
bool FNullInstallBundleManager::IsNullInterface() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 180–183

```
182 Возвращает true
```

<a id="sym-1496731"></a>

## IMPLEMENT_MODULE

Source/Runtime/NullInstallBundleManager/Private/NullInstallBundleManager.cpp, строка 193 · prototype

```
IMPLEMENT_MODULE(FNullInstallBundleManagerModule,NullInstallBundleManager)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1496732"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Online/BackgroundHTTP/Private/BackgroundHttpManagerImpl.cpp, строка 22 · prototype

```
DEFINE_LOG_CATEGORY(LogBackgroundHttpManager)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1496733"></a>

## CSV_DEFINE_CATEGORY

Source/Runtime/Online/BackgroundHTTP/Private/BackgroundHttpManagerImpl.cpp, строка 24 · prototype

```
CSV_DEFINE_CATEGORY(BackgroundDownload,true)
```

[Одноимённые определения макроса](macros.md#macro-200)

<a id="sym-1496734"></a>

## FBackgroundHttpManagerImpl::FBackgroundHttpManagerImpl

Source/Runtime/Online/BackgroundHTTP/Private/BackgroundHttpManagerImpl.cpp, строка 26 · function

```
FBackgroundHttpManagerImpl::FBackgroundHttpManagerImpl()
```

AST · строки 26–35

```
27 Инициализирует — : PendingStartRequests() , PendingRequestLock() , ActiveRequests() , ActiveRequestLock() , NumCurrentlyActiveRequests(0) , MaxActiveDownloads(4) , FileHashHelper(MakeShared<FBackgroundHttpFileHashHelper, ESPMode::ThreadSafe>())
34 Пустое тело функции.
```

<a id="sym-1496735"></a>

## FBackgroundHttpManagerImpl::~FBackgroundHttpManagerImpl

Source/Runtime/Online/BackgroundHTTP/Private/BackgroundHttpManagerImpl.cpp, строка 37 · function

```
FBackgroundHttpManagerImpl::~FBackgroundHttpManagerImpl()
```

AST · строки 37–39

```
38 Пустое тело функции.
```

<a id="sym-1496736"></a>

## FBackgroundHttpManagerImpl::Initialize

Source/Runtime/Online/BackgroundHTTP/Private/BackgroundHttpManagerImpl.cpp, строка 41 · function

```
void FBackgroundHttpManagerImpl::Initialize(bool bClearPreExistingRequestsAtStartup)
```

AST · строки 41–52

```
44 Вызывает GetFileHashHelper()->LoadData()
46 Вызывает DeleteStaleTempFiles()
49 Объявляет — int MaxActiveDownloadsConfig = 4;
50 Вызывает ensureAlwaysMsgf(GConfig->GetInt(TEXT("BackgroundHttp"), TEXT("MaxActiveDownloads"), MaxActiveDownloadsConfig, GEngineIni), TEXT("No value found for MaxActiveDownloads! Defaulting to 4!"))
51 Записывает в MaxActiveDownloads значение MaxActiveDownloadsConfig
```

<a id="sym-1496737"></a>

## FBackgroundHttpManagerImpl::Shutdown

Source/Runtime/Online/BackgroundHTTP/Private/BackgroundHttpManagerImpl.cpp, строка 54 · function

```
void FBackgroundHttpManagerImpl::Shutdown()
```

AST · строки 54–68

```
58 Объявляет — FRWScopeLock ScopeLock(PendingRequestLock, SLT_Write);
59 Вызывает PendingStartRequests.Empty()
64 Объявляет — FRWScopeLock ScopeLock(ActiveRequestLock, SLT_Write);
65 Вызывает ActiveRequests.Empty()
66 Записывает в NumCurrentlyActiveRequests значение 0
```

<a id="sym-1496738"></a>

## FBackgroundHttpManagerImpl::DeleteStaleTempFiles

Source/Runtime/Online/BackgroundHTTP/Private/BackgroundHttpManagerImpl.cpp, строка 70 · function

```
void FBackgroundHttpManagerImpl::DeleteStaleTempFiles()
```

AST · строки 70–165

```
73 Объявляет — double FileAgeTimeOutSettings = -1;
74 Объявляет — bool bDeleteTimedOutFiles = (FileAgeTimeOutSettings >= 0);
75 Объявляет — bool bDeleteTempFilesWithoutURLMappings = false;
76 Объявляет — bool bRemoveURLMappingEntriesWithoutPhysicalTempFiles = false;
78 Вызывает GConfig->GetDouble(TEXT("BackgroundHttp"), TEXT("TempFileTimeOutSeconds"), FileAgeTimeOutSettings, GEngineIni)
79 Записывает в bDeleteTimedOutFiles значение (FileAgeTimeOutSettings >= 0)
81 Вызывает GConfig->GetBool(TEXT("BackgroundHttp"), TEXT("DeleteTempFilesWithoutURLMappingEntries"), bDeleteTempFilesWithoutURLMappings, GEngineIni)
83 Вызывает GConfig->GetBool(TEXT("BackgroundHttp"), TEXT("RemoveURLMappingEntriesWithoutPhysicalTempFiles"), bRemoveURLMappingEntriesWithoutPhysicalTempFiles, GEngineIni)
85 Вызывает UE_LOGF(LogBackgroundHttpManager, Log, "Stale Settings -- TempFileTimeOutSeconds:%f DeleteTempFilesWithoutURLMappingEntries:%d RemoveURLMappingEntriesWithoutPhysicalTempFiles:%d", static_cast<float>(FileAgeTimeOutSettings),static_cast<int>(bDeleteTempFilesWithoutURLMappings),static_cast<int>(bRemoveURLMappingEntriesWithoutPhysicalTempFiles))
87 Объявляет — const bool bWillDoAnyWork = bDeleteTimedOutFiles || bDeleteTempFilesWithoutURLMappings || bRemoveURLMappingEntriesWithoutPhysicalTempFiles;
90 Объявляет — TArray<FString> AllTempFilesToCheck;
91 Если (bWillDoAnyWork)
93   Вызывает GatherAllTempFilenames(AllTempFilesToCheck)
94   Вызывает UE_LOGF(LogBackgroundHttpManager, Display, "Found %d temp download files.", AllTempFilesToCheck.Num())
99 Если (bDeleteTimedOutFiles)
101   Объявляет — TArray<FString> TimedOutFiles;
102   Вызывает GatherTempFilesOlderThen(TimedOutFiles, FileAgeTimeOutSettings, &AllTempFilesToCheck)
104   Объявляет — TArray<FString> TimeOutDeleteFullPaths;
105   Вызывает ConvertAllTempFilenamesToFullPaths(TimeOutDeleteFullPaths, TimedOutFiles)
107   Перебор — for (const FString& FullFilePath : TimeOutDeleteFullPaths)
109     Если (IFileManager::Get().Delete(*FullFilePath))
111       Вызывает UE_LOGF(LogBackgroundHttpManager, Log, "Successfully deleted %ls due to time out settings", *FullFilePath)
113     Иначе
115       Вызывает UE_LOGF(LogBackgroundHttpManager, Error, "Failed to delete timed out file %ls", *FullFilePath)
120   Перебор — for(const FString& RemovedFile : TimedOutFiles)
122     Вызывает AllTempFilesToCheck.Remove(RemovedFile)
127 Если (bDeleteTempFilesWithoutURLMappings)
129   Объявляет — TArray<FString> MissingURLMappingFiles;
130   Вызывает GatherTempFilesWithoutURLMappings(MissingURLMappingFiles, &AllTempFilesToCheck)
132   Объявляет — TArray<FString> MissingURLDeleteFullPaths;
133   Вызывает ConvertAllTempFilenamesToFullPaths(MissingURLDeleteFullPaths, MissingURLMappingFiles)
135   Перебор — for (const FString& FullFilePath : MissingURLDeleteFullPaths)
137     Если (IFileManager::Get().Delete(*FullFilePath))
139       Вызывает UE_LOGF(LogBackgroundHttpManager, Log, "Successfully deleted %ls due to missing a URL mapping for this temp data", *FullFilePath)
141     Иначе
143       Вызывает UE_LOGF(LogBackgroundHttpManager, Error, "Failed to delete file %ls that was being deleted due to a missing URL mapping", *FullFilePath)
148   Перебор — for(const FString& RemovedFile : MissingURLMappingFiles)
150     Вызывает AllTempFilesToCheck.Remove(RemovedFile)
154 Если (bRemoveURLMappingEntriesWithoutPhysicalTempFiles)
157   Вызывает GetFileHashHelper()->DeleteURLMappingsWithoutTempFiles()
160 Вызывает UE_LOGF(LogBackgroundHttpManager, Log, "Kept %d temp download files:", AllTempFilesToCheck.Num())
161 Перебор — for (const FString& ValidFile : AllTempFilesToCheck)
163   Вызывает UE_LOGF(LogBackgroundHttpManager, Verbose, "Kept: %ls", *ValidFile)
```

<a id="sym-1496739"></a>

## FBackgroundHttpManagerImpl::GatherTempFilesOlderThen

Source/Runtime/Online/BackgroundHTTP/Private/BackgroundHttpManagerImpl.cpp, строка 167 · function

```
void FBackgroundHttpManagerImpl::GatherTempFilesOlderThen(TArray<FString> & OutTimedOutTempFilenames,double SecondsToConsiderOld,TArray<FString> * OptionalFileList) const
```

AST · строки 167–204

```
169 Вызывает OutTimedOutTempFilenames.Empty()
171 Объявляет — TArray<FString> GatheredFullFilePathFiles;
174 Если (nullptr == OptionalFileList)
176   Вызывает GatherAllTempFilenames(GatheredFullFilePathFiles, true)
179 Иначе
181   Вызывает ConvertAllTempFilenamesToFullPaths(GatheredFullFilePathFiles, *OptionalFileList)
184 Если (SecondsToConsiderOld >= 0)
186   Вызывает UE_LOGF(LogBackgroundHttpManager, Verbose, "Checking for BackgroundHTTP temp files that are older then: %lf", SecondsToConsiderOld)
188   Перебор — for (const FString& FullFilePath : GatheredFullFilePathFiles)
190     Объявляет — FFileStatData FileData = IFileManager::Get().GetStatData(*FullFilePath);
191     Объявляет — FTimespan TimeSinceCreate = FDateTime::UtcNow() - FileData.CreationTime;
193     Объявляет — const double FileAge = TimeSinceCreate.GetTotalSeconds();
194     Объявляет — const bool bShouldReturn = (FileAge > SecondsToConsiderOld);
195     Если (bShouldReturn)
197       Вызывает UE_LOGF(LogBackgroundHttpManager, Verbose, "FoundTempFile: %ls with age %lf", *FullFilePath, FileAge)
200       Вызывает OutTimedOutTempFilenames.Add(FPaths::GetCleanFilename(FullFilePath))
```

<a id="sym-1496740"></a>

## FBackgroundHttpManagerImpl::GatherTempFilesWithoutURLMappings

Source/Runtime/Online/BackgroundHTTP/Private/BackgroundHttpManagerImpl.cpp, строка 206 · function

```
void FBackgroundHttpManagerImpl::GatherTempFilesWithoutURLMappings(TArray<FString> & OutTempFilesMissingURLMappings,TArray<FString> * OptionalFileList) const
```

AST · строки 206–229

```
208 Вызывает OutTempFilesMissingURLMappings.Empty()
210 Объявляет — TArray<FString>* FileListToCheckPtr = OptionalFileList;
213 Объявляет — TArray<FString> GatheredFiles;
214 Если (nullptr == FileListToCheckPtr)
216   Вызывает GatherAllTempFilenames(GatheredFiles, false)
217   Записывает в FileListToCheckPtr значение &GatheredFiles
220 Объявляет — TArray<FString>& FilesToCheckRef = *FileListToCheckPtr;
221 Перебор — for (const FString& File : FilesToCheckRef)
223   Объявляет — FString FoundURL = {};
224   Если (!GetFileHashHelper()->FindMappedURLForTempFilename(File, FoundURL))
226     Вызывает OutTempFilesMissingURLMappings.Add(File)
```

<a id="sym-1496741"></a>

## FBackgroundHttpManagerImpl::DeleteAllTemporaryFiles

Source/Runtime/Online/BackgroundHTTP/Private/BackgroundHttpManagerImpl.cpp, строка 231 · function

```
int FBackgroundHttpManagerImpl::DeleteAllTemporaryFiles(bool Recursively,const TCHAR * FileExtension)
```

AST · строки 231–252

```
233 Объявляет — TArray<FString> FilesToDelete;
235 Объявляет — IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
236 Если (Recursively)
237   Вызывает PlatformFile.FindFilesRecursively(FilesToDelete, *FBackgroundHttpFileHashHelper::GetTemporaryDownloadPath(), FileExtension)
238 Иначе
239   Вызывает PlatformFile.FindFiles(FilesToDelete, *FBackgroundHttpFileHashHelper::GetTemporaryRootPath(), FileExtension)
241 Перебор — for (const FString& File : FilesToDelete)
243   Вызывает UE_LOGF(LogBackgroundHttpManager, Log, "Deleting File:%ls", *File)
244   Объявляет — const bool bDidDelete = PlatformFile.DeleteFile(*File);
246   Если (!bDidDelete)
248     Вызывает UE_LOGF(LogBackgroundHttpManager, Warning, "Failure to Delete Temp File:%ls", *File)
251 Возвращает FilesToDelete.Num()
```

<a id="sym-1496742"></a>

## FBackgroundHttpManagerImpl::GatherAllTempFilenames

Source/Runtime/Online/BackgroundHTTP/Private/BackgroundHttpManagerImpl.cpp, строка 254 · function

```
void FBackgroundHttpManagerImpl::GatherAllTempFilenames(TArray<FString> & OutAllTempFilenames,bool bOutputAsFullPaths) const
```

AST · строки 254–275

```
256 Вызывает OutAllTempFilenames.Empty()
258 Объявляет — const FString& DirectoryToCheck = FBackgroundHttpFileHashHelper::GetTemporaryDownloadPath();
260 Объявляет — TArray<FString> AllFilenames;
261 Вызывает IFileManager::Get().FindFiles(AllFilenames, *DirectoryToCheck, *FBackgroundHttpFileHashHelper::GetTempFileExtension())
264 Перебор — for (const FString& Filename : AllFilenames)
266   Если (bOutputAsFullPaths)
268     Вызывает OutAllTempFilenames.Add(FPaths::Combine(DirectoryToCheck, Filename))
270   Иначе
272     Вызывает OutAllTempFilenames.Add(Filename)
```

<a id="sym-1496743"></a>

## FBackgroundHttpManagerImpl::ConvertAllTempFilenamesToFullPaths

Source/Runtime/Online/BackgroundHTTP/Private/BackgroundHttpManagerImpl.cpp, строка 277 · function

```
void FBackgroundHttpManagerImpl::ConvertAllTempFilenamesToFullPaths(TArray<FString> & OutFilenamesAsFullPaths,const TArray<FString> & FilenamesToConvertToFullPaths) const
```

AST · строки 277–288

```
280 Объявляет — TArray<FString> FilenamesToOutput;
282 Перебор — for(const FString& ExistingFilename : FilenamesToConvertToFullPaths)
284   Вызывает FilenamesToOutput.Add(FBackgroundHttpFileHashHelper::GetFullPathOfTempFilename(ExistingFilename))
287 Записывает в OutFilenamesAsFullPaths значение FilenamesToOutput
```

<a id="sym-1496744"></a>

## FBackgroundHttpManagerImpl::DeleteAllTemporaryFiles

Source/Runtime/Online/BackgroundHTTP/Private/BackgroundHttpManagerImpl.cpp, строка 290 · function

```
void FBackgroundHttpManagerImpl::DeleteAllTemporaryFiles()
```

AST · строки 290–296

```
292 Вызывает UE_LOGF(LogBackgroundHttpManager, Log, "Cleaning Up Temporary Files")
295 Вызывает DeleteAllTemporaryFiles(false, *FBackgroundHttpFileHashHelper::GetTempFileExtension())
```

<a id="sym-1496745"></a>

## FBackgroundHttpManagerImpl::GetMaxActiveDownloads

Source/Runtime/Online/BackgroundHTTP/Private/BackgroundHttpManagerImpl.cpp, строка 298 · function

```
int FBackgroundHttpManagerImpl::GetMaxActiveDownloads() const
```

AST · строки 298–301

```
300 Возвращает MaxActiveDownloads
```

<a id="sym-1496746"></a>

## FBackgroundHttpManagerImpl::SetMaxActiveDownloads

Source/Runtime/Online/BackgroundHTTP/Private/BackgroundHttpManagerImpl.cpp, строка 303 · function

```
void FBackgroundHttpManagerImpl::SetMaxActiveDownloads(int InMaxActiveDownloads)
```

Выполняет присваивание MaxActiveDownloads из InMaxActiveDownloads. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 303–306

```
305 Записывает в MaxActiveDownloads значение InMaxActiveDownloads
```

<a id="sym-1496747"></a>

## FBackgroundHttpManagerImpl::AddRequest

Source/Runtime/Online/BackgroundHTTP/Private/BackgroundHttpManagerImpl.cpp, строка 308 · function

```
void FBackgroundHttpManagerImpl::AddRequest(const FBackgroundHttpRequestPtr Request)
```

AST · строки 308–320

```
310 Вызывает UE_LOGF(LogBackgroundHttpManager, VeryVerbose, "AddRequest Called - RequestID:%ls", *Request->GetRequestID())
313 Если (!AssociateWithAnyExistingRequest(Request))
315   Объявляет — FRWScopeLock ScopeLock(PendingRequestLock, SLT_Write);
316   Вызывает PendingStartRequests.Add(Request)
318   Вызывает UE_LOGF(LogBackgroundHttpManager, Verbose, "Adding BackgroundHttpRequest to PendingStartRequests - RequestID:%ls", *Request->GetRequestID())
```

<a id="sym-1496748"></a>

## FBackgroundHttpManagerImpl::RemoveRequest

Source/Runtime/Online/BackgroundHTTP/Private/BackgroundHttpManagerImpl.cpp, строка 322 · function

```
void FBackgroundHttpManagerImpl::RemoveRequest(const FBackgroundHttpRequestPtr Request)
```

AST · строки 322–346

```
324 Объявляет — int NumRequestsRemoved = 0;
328 Объявляет — FRWScopeLock ScopeLock(ActiveRequestLock, SLT_Write);
329 Записывает в NumRequestsRemoved значение ActiveRequests.Remove(Request)
332 Если (NumRequestsRemoved != 0)
334   Записывает в NumCurrentlyActiveRequests значение NumCurrentlyActiveRequests - NumRequestsRemoved
339 Если (NumRequestsRemoved == 0)
341   Объявляет — FRWScopeLock ScopeLock(PendingRequestLock, SLT_Write);
342   Записывает в NumRequestsRemoved значение PendingStartRequests.Remove(Request)
345 Вызывает UE_LOGF(LogBackgroundHttpManager, Verbose, "FGenericPlatformBackgroundHttpManager::RemoveRequest Called - RequestID:%ls | NumRequestsActuallyRemoved:%d | NumCurrentlyActiveRequests:%d", *Request->GetRequestID(), NumRequestsRemoved, NumCurrentlyActiveRequests)
```

<a id="sym-1496749"></a>

## FBackgroundHttpManagerImpl::CleanUpDataAfterCompletingRequest

Source/Runtime/Online/BackgroundHTTP/Private/BackgroundHttpManagerImpl.cpp, строка 348 · function

```
void FBackgroundHttpManagerImpl::CleanUpDataAfterCompletingRequest(const FBackgroundHttpRequestPtr Request)
```

AST · строки 348–357

```
351 Объявляет — BackgroundHttpFileHashHelperRef OurFileHashHelper = GetFileHashHelper();
352 Объявляет — const TArray<FString>& URLList = Request->GetURLList();
353 Перебор — for (const FString& URL : URLList)
355   Вызывает OurFileHashHelper->RemoveURLMapping(URL, Request->GetRequestID())
```

<a id="sym-1496750"></a>

## FBackgroundHttpManagerImpl::SetCellularPreference

Source/Runtime/Online/BackgroundHTTP/Private/BackgroundHttpManagerImpl.cpp, строка 359 · function

```
void FBackgroundHttpManagerImpl::SetCellularPreference(int32 Value)
```

AST · строки 359–362

```
360 Пустое тело функции.
```

<a id="sym-1496751"></a>

## FBackgroundHttpManagerImpl::SetLimitedDataPreference

Source/Runtime/Online/BackgroundHTTP/Private/BackgroundHttpManagerImpl.cpp, строка 364 · function

```
void FBackgroundHttpManagerImpl::SetLimitedDataPreference(int32 Value)
```

AST · строки 364–367

```
365 Пустое тело функции.
```

<a id="sym-1496752"></a>

## FBackgroundHttpManagerImpl::AssociateWithAnyExistingRequest

Source/Runtime/Online/BackgroundHTTP/Private/BackgroundHttpManagerImpl.cpp, строка 369 · function

```
bool FBackgroundHttpManagerImpl::AssociateWithAnyExistingRequest(const FBackgroundHttpRequestPtr Request)
```

AST · строки 369–400

```
371 Объявляет — bool bDidAssociateWithExistingRequest = false;
373 Объявляет — FString ExistingFilePath;
374 Объявляет — int64 ExistingFileSize;
375 Если (CheckForExistingCompletedDownload(Request, ExistingFilePath, ExistingFileSize))
377   Объявляет — FBackgroundHttpResponsePtr NewResponseWithExistingFile = FPlatformBackgroundHttp::ConstructBackgroundResponse(EHttpResponseCodes::Ok, ExistingFilePath);
378   Если (ensureAlwaysMsgf(NewResponseWithExistingFile.IsValid(), TEXT("Failure to create FBackgroundHttpResponsePtr in FPlatformBackgroundHttp::ConstructBackgroundResponse! Can not associate new download with found finished download!")))
380     Записывает в bDidAssociateWithExistingRequest значение true
381     Вызывает UE_LOGF(LogBackgroundHttpManager, Display, "Found existing background task to associate with! RequestID:%ls | ExistingFileSize:%lld | ExistingFilePath:%ls", *Request->GetRequestID(), ExistingFileSize, *ExistingFilePath)
384     Вызывает Request->OnProgressUpdated().ExecuteIfBound(Request, ExistingFileSize, ExistingFileSize)
387     Объявляет — FBackgroundHttpRequestMetricsExtended MetricsExtended;
389     Записывает в MetricsExtended.TotalBytesDownloaded значение ExistingFileSize
390     Записывает в MetricsExtended.DownloadDuration значение 0.0f
391     Записывает в MetricsExtended.FetchStartTimeUTC значение FDateTime::FromUnixTimestamp(0)
392     Записывает в MetricsExtended.FetchEndTimeUTC значение FDateTime::FromUnixTimestamp(0)
394     Вызывает Request->SetMetricsExtended(MetricsExtended)
395     Вызывает Request->CompleteWithExistingResponseData(NewResponseWithExistingFile)
399 Возвращает bDidAssociateWithExistingRequest
```

<a id="sym-1496753"></a>

## FBackgroundHttpManagerImpl::CheckForExistingCompletedDownload

Source/Runtime/Online/BackgroundHTTP/Private/BackgroundHttpManagerImpl.cpp, строка 402 · function

```
bool FBackgroundHttpManagerImpl::CheckForExistingCompletedDownload(const FBackgroundHttpRequestPtr Request,FString & ExistingFilePathOut,int64 & ExistingFileSizeOut)
```

AST · строки 402–427

```
404 Объявляет — bool bDidFindExistingDownload = false;
406 Объявляет — IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
408 Объявляет — const TArray<FString>& URLList = Request->GetURLList();
409 Перебор — for (const FString& URL : URLList)
411   Объявляет — FString FoundTempFilename = {};
412   Если (GetFileHashHelper()->FindTempFilenameMappingForURL(URL, Request->GetRequestID(), FoundTempFilename))
414     Объявляет — const FString& FileDestination = FBackgroundHttpFileHashHelper::GetFullPathOfTempFilename(FoundTempFilename);
415     Если (PlatformFile.FileExists(*FileDestination))
417       Записывает в bDidFindExistingDownload значение true
418       Записывает в ExistingFilePathOut значение FileDestination
420       Записывает в ExistingFileSizeOut значение PlatformFile.FileSize(*FileDestination)
421       Выходит из ближайшего цикла или switch — break;
426 Возвращает bDidFindExistingDownload
```

<a id="sym-1496754"></a>

## FBackgroundHttpManagerImpl::Tick

Source/Runtime/Online/BackgroundHTTP/Private/BackgroundHttpManagerImpl.cpp, строка 429 · function

```
bool FBackgroundHttpManagerImpl::Tick(float DeltaTime)
```

AST · строки 429–444

```
431 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FBackgroundHttpManagerImpl_Tick)
433 Вызывает ensureAlwaysMsgf(IsInGameThread(), TEXT("Called from un-expected thread! Potential error in an implementation of background downloads!"))
434 Вызывает CSV_CUSTOM_STAT(BackgroundDownload, MaxActiveDownloads, MaxActiveDownloads, ECsvCustomStatOp::Set)
435 Вызывает CSV_CUSTOM_STAT(BackgroundDownload, PendingStartRequests, PendingStartRequests.Num(), ECsvCustomStatOp::Set)
436 Вызывает CSV_CUSTOM_STAT(BackgroundDownload, NumCurrentlyActiveRequests, NumCurrentlyActiveRequests, ECsvCustomStatOp::Set)
437 Вызывает ActivatePendingRequests()
440 Вызывает GetFileHashHelper()->SaveData()
443 Возвращает true
```

<a id="sym-1496755"></a>

## FBackgroundHttpManagerImpl::ActivatePendingRequests

Source/Runtime/Online/BackgroundHTTP/Private/BackgroundHttpManagerImpl.cpp, строка 446 · function

```
void FBackgroundHttpManagerImpl::ActivatePendingRequests()
```

AST · строки 446–499

```
448 Объявляет — FBackgroundHttpRequestPtr HighestPriorityRequestToStart = nullptr;
449 Объявляет — EBackgroundHTTPPriority HighestRequestPriority = EBackgroundHTTPPriority::Num;
453 Объявляет — FRWScopeLock ActiveScopeLock(ActiveRequestLock, SLT_ReadOnly);
454 Объявляет — FRWScopeLock PendingScopeLock(PendingRequestLock, SLT_ReadOnly);
455 Объявляет — const int NumRequestsWeCanProcess = (MaxActiveDownloads - NumCurrentlyActiveRequests);
456 Если (NumRequestsWeCanProcess > 0)
458   Если (PendingStartRequests.Num() > 0)
460     Вызывает UE_LOGF(LogBackgroundHttpManager, Verbose, "Populating Requests to Start from PendingStartRequests - MaxActiveDownloads:%d | NumCurrentlyActiveRequests:%d | NumPendingStartRequests:%d", MaxActiveDownloads.Load(), NumCurrentlyActiveRequests, PendingStartRequests.Num())
462     Записывает в HighestPriorityRequestToStart значение PendingStartRequests[0]
463     Записывает в HighestRequestPriority значение HighestPriorityRequestToStart.IsValid() ? HighestPriorityRequestToStart->GetRequestPriority() : EBackgroundHTTPPriority::Num
467     Цикл — for (int RequestIndex = 1; RequestIndex < PendingStartRequests.Num(); ++RequestIndex)
469       Объявляет — FBackgroundHttpRequestPtr PendingRequestToCheck = PendingStartRequests[RequestIndex];
470       Объявляет — EBackgroundHTTPPriority PendingRequestPriority = PendingRequestToCheck.IsValid() ? PendingRequestToCheck->GetRequestPriority() : EBackgroundHTTPPriority::Num;
473       Если (PendingRequestPriority < HighestRequestPriority)
475         Записывает в HighestPriorityRequestToStart значение PendingRequestToCheck
476         Записывает в HighestRequestPriority значение PendingRequestPriority
484 Если (HighestPriorityRequestToStart.IsValid())
486   Вызывает UE_LOGF(LogBackgroundHttpManager, Display, "Activating Request: %ls Priority:%ls", *HighestPriorityRequestToStart->GetRequestID(), LexToString(HighestRequestPriority))
489   Объявляет — FRWScopeLock ActiveScopeLock(ActiveRequestLock, SLT_Write);
490   Объявляет — FRWScopeLock PendingScopeLock(PendingRequestLock, SLT_Write);
491   Вызывает ActiveRequests.Add(HighestPriorityRequestToStart)
492   Вызывает PendingStartRequests.RemoveSingle(HighestPriorityRequestToStart)
494   Операция — ++NumCurrentlyActiveRequests
497   Вызывает HighestPriorityRequestToStart->HandleDelayedProcess()
```

<a id="sym-1496756"></a>

## FBackgroundHttpManagerImpl::GetTempFileLocationForURL

Source/Runtime/Online/BackgroundHTTP/Private/BackgroundHttpManagerImpl.cpp, строка 501 · function

```
FString FBackgroundHttpManagerImpl::GetTempFileLocationForURL(const FString & URL,const FString & RequestID)
```

AST · строки 501–510

```
503 Если (ensureAlwaysMsgf(IsInGameThread(), TEXT("Should only call GetTempFileLocationForURL from the GameThread as this is not thread-safe otherwise!")))
505   Объявляет — const FString& TempLocation = GetFileHashHelper()->FindOrAddTempFilenameMappingForURL(URL, RequestID);
506   Возвращает FBackgroundHttpFileHashHelper::GetFullPathOfTempFilename(TempLocation)
509 Возвращает TEXT("")
```

<a id="sym-1496757"></a>

## IMPLEMENT_MODULE

Source/Runtime/Online/BackgroundHTTP/Private/BackgroundHttpModule.cpp, строка 9 · prototype

```
IMPLEMENT_MODULE(FBackgroundHttpModule,BackgroundHTTP)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1496758"></a>

## FBackgroundHttpModule::StartupModule

Source/Runtime/Online/BackgroundHTTP/Private/BackgroundHttpModule.cpp, строка 14 · function

```
void FBackgroundHttpModule::StartupModule()
```

AST · строки 14–25

```
16 Записывает в Singleton значение this
18 Вызывает FPlatformBackgroundHttp::Initialize()
20 Записывает в BackgroundHttpManager значение FPlatformBackgroundHttp::CreatePlatformBackgroundHttpManager()
21 Если (ensureAlwaysMsgf(BackgroundHttpManager.IsValid(), TEXT("Invalid result from FPlatformBackgroundHttp::CreatePlatformBackgroundHttpManager! Ensure this platform has an implementation supplied!")))
23   Вызывает BackgroundHttpManager->Initialize(bClearPreExistingRequestsAtStartup)
```

<a id="sym-1496759"></a>

## FBackgroundHttpModule::ShutdownModule

Source/Runtime/Online/BackgroundHTTP/Private/BackgroundHttpModule.cpp, строка 27 · function

```
void FBackgroundHttpModule::ShutdownModule()
```

AST · строки 27–33

```
29 Вызывает FPlatformBackgroundHttp::Shutdown()
31 Вызывает BackgroundHttpManager.Reset()
32 Записывает в Singleton значение nullptr
```

<a id="sym-1496760"></a>

## FBackgroundHttpModule::Get

Source/Runtime/Online/BackgroundHTTP/Private/BackgroundHttpModule.cpp, строка 35 · function

```
FBackgroundHttpModule & FBackgroundHttpModule::Get()
```

Границы Ctags · строки 35–44

```
37 Если (Singleton == NULL)
39   Вызывает check(IsInGameThread())
40   Вызывает FModuleManager::LoadModuleChecked<FBackgroundHttpModule>("BackgroundHTTP")
42 Вызывает check(Singleton != NULL)
43 Возвращает *Singleton
```

<a id="sym-1496761"></a>

## FBackgroundHttpModule::CreateBackgroundRequest

Source/Runtime/Online/BackgroundHTTP/Private/BackgroundHttpModule.cpp, строка 46 · function

```
FBackgroundHttpRequestPtr FBackgroundHttpModule::CreateBackgroundRequest()
```

Возвращает результат FPlatformBackgroundHttp::ConstructBackgroundRequest без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 46–50

```
49 Возвращает FPlatformBackgroundHttp::ConstructBackgroundRequest()
```

<a id="sym-1496762"></a>

## FBackgroundHttpModule::GetBackgroundHttpManager

Source/Runtime/Online/BackgroundHTTP/Private/BackgroundHttpModule.cpp, строка 52 · function

```
FBackgroundHttpManagerPtr FBackgroundHttpModule::GetBackgroundHttpManager()
```

AST · строки 52–55

```
54 Возвращает BackgroundHttpManager
```

<a id="sym-1496763"></a>

## FBackgroundHttpModule::ClearPreExistingRequestsAtStartup

Source/Runtime/Online/BackgroundHTTP/Private/BackgroundHttpModule.cpp, строка 57 · function

```
void FBackgroundHttpModule::ClearPreExistingRequestsAtStartup(bool bEnable)
```

AST · строки 57–62

```
60 Вызывает ensure(!Singleton)
61 Записывает в bClearPreExistingRequestsAtStartup значение bEnable
```

<a id="sym-1496764"></a>

## FBackgroundHttpNotificationObject::FBackgroundHttpNotificationObject

Source/Runtime/Online/BackgroundHTTP/Private/BackgroundHttpNotificationObject.cpp, строка 17 · function

```
FBackgroundHttpNotificationObject::FBackgroundHttpNotificationObject(FText InNotificationTitle,FText InNotificationBody,FText InNotificationAction,const FString & InNotificationActivationString,bool InNotifyOnlyOnFullSuccess)
```

AST · строки 17–20

```
18 Инициализирует — : FBackgroundHttpNotificationObject(InNotificationTitle, InNotificationBody, InNotificationAction, InNotificationActivationString, InNotifyOnlyOnFullSuccess, true, -1)
19 Пустое тело функции.
```

<a id="sym-1496765"></a>

## FBackgroundHttpNotificationObject::FBackgroundHttpNotificationObject

Source/Runtime/Online/BackgroundHTTP/Private/BackgroundHttpNotificationObject.cpp, строка 22 · function

```
FBackgroundHttpNotificationObject::FBackgroundHttpNotificationObject(FText InNotificationTitle,FText InNotificationBody,FText InNotificationAction,const FString & InNotificationActivationString,bool InNotifyOnlyOnFullSuccess,bool InbOnlySendNotificationInBackground,int32 InIdOverride,bool bUnused)
```

AST · строки 22–57

```
23 Инициализирует — : NotificationTitle(InNotificationTitle) , NotificationAction(InNotificationAction) , NotificationBody(InNotificationBody) , NotificationActivationString(InNotificationActivationString) , bOnlySendNotificationInBackground(InbOnlySendNotificationInBackground) , bNotifyOnlyOnFullSuccess(InNotifyOnlyOnFullSuccess) , bIsInBackground(false) , NumFailedDownloads(0) , IdOverride(InIdOverride) , PlatformNotificationService(nullptr) , OnApp_EnteringForegroundHandle() , OnApp_EnteringBackgroundHandle()
36 Если (GConfig)
38   Объявляет — FString ModuleName;
39   Вызывает GConfig->GetString(TEXT("LocalNotification"), TEXT("DefaultPlatformService"), ModuleName, GEngineIni)
41   Если (ModuleName.Len() > 0)
44     Если (ILocalNotificationModule* Module = FModuleManager::LoadModulePtr<ILocalNotificationModule>(*ModuleName))
46       Записывает в PlatformNotificationService значение Module->GetLocalNotificationService()
52 Если (bOnlySendNotificationInBackground)
54   Записывает в OnApp_EnteringBackgroundHandle значение FCoreDelegates::ApplicationWillEnterBackgroundDelegate.AddRaw(this, &FBackgroundHttpNotificationObject::OnApp_EnteringBackground)
55   Записывает в OnApp_EnteringForegroundHandle значение FCoreDelegates::ApplicationHasEnteredForegroundDelegate.AddRaw(this, &FBackgroundHttpNotificationObject::OnApp_EnteringForeground)
```

<a id="sym-1496766"></a>

## FBackgroundHttpNotificationObject::OnApp_EnteringForeground

Source/Runtime/Online/BackgroundHTTP/Private/BackgroundHttpNotificationObject.cpp, строка 59 · function

```
void FBackgroundHttpNotificationObject::OnApp_EnteringForeground()
```

Выполняет присваивание bIsInBackground из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 59–62

```
61 Записывает в bIsInBackground значение false
```

<a id="sym-1496767"></a>

## FBackgroundHttpNotificationObject::OnApp_EnteringBackground

Source/Runtime/Online/BackgroundHTTP/Private/BackgroundHttpNotificationObject.cpp, строка 64 · function

```
void FBackgroundHttpNotificationObject::OnApp_EnteringBackground()
```

Выполняет присваивание bIsInBackground из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 64–67

```
66 Записывает в bIsInBackground значение true
```

<a id="sym-1496768"></a>

## FBackgroundHttpNotificationObject::~FBackgroundHttpNotificationObject

Source/Runtime/Online/BackgroundHTTP/Private/BackgroundHttpNotificationObject.cpp, строка 69 · function

```
FBackgroundHttpNotificationObject::~FBackgroundHttpNotificationObject()
```

AST с фрагментами · строки 69–103

```
71 Если (bOnlySendNotificationInBackground)
74   Вызывает FCoreDelegates::ApplicationWillEnterBackgroundDelegate.Remove(OnApp_EnteringBackgroundHandle)
75   Вызывает FCoreDelegates::ApplicationHasEnteredForegroundDelegate.Remove(OnApp_EnteringForegroundHandle)
77   Ветка препроцессора — #if PLATFORM_IOS || PLATFORM_TVOS
80     Обновляет bIsInBackground операцией = [UIApplication sharedApplication]. с applicationState != UIApplicationStateActive
85   Если (!bIsInBackground)
87     Завершает вызов без значения
91 Если (nullptr != PlatformNotificationService)
93   Если (!bNotifyOnlyOnFullSuccess || (NumFailedDownloads == 0))
96     Объявляет — FDateTime TargetTime = FDateTime::Now() + FTimespan::FromSeconds(1);
97     Если (nullptr != PlatformNotificationService)
99       Вызывает PlatformNotificationService->ScheduleLocalNotificationAtTimeOverrideId(TargetTime, true, NotificationTitle, NotificationBody, NotificationAction, NotificationActivationString, IdOverride)
```

<a id="sym-1496769"></a>

## FBackgroundHttpNotificationObject::NotifyOfDownloadResult

Source/Runtime/Online/BackgroundHTTP/Private/BackgroundHttpNotificationObject.cpp, строка 105 · function

```
void FBackgroundHttpNotificationObject::NotifyOfDownloadResult(bool bWasSuccess)
```

AST · строки 105–111

```
107 Если (!bWasSuccess)
109   Вызывает FPlatformAtomics::InterlockedIncrement(&NumFailedDownloads)
```

<a id="sym-1496770"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Online/BackgroundHTTP/Private/BackgroundHttpRequestImpl.cpp, строка 8 · prototype

```
DEFINE_LOG_CATEGORY(LogBackgroundHttpRequest)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1496771"></a>

## FBackgroundHttpRequestImpl::FBackgroundHttpRequestImpl

Source/Runtime/Online/BackgroundHTTP/Private/BackgroundHttpRequestImpl.cpp, строка 10 · function

```
FBackgroundHttpRequestImpl::FBackgroundHttpRequestImpl()
```

AST · строки 10–17

```
11 Инициализирует — : DownloadCompleteNotificationObject(nullptr) , Response(nullptr) , NumberOfTotalRetries(0) , RequestPriority(EBackgroundHTTPPriority::Normal) , ExpectedResultSize{0}
16 Пустое тело функции.
```

<a id="sym-1496772"></a>

## FBackgroundHttpRequestImpl::ProcessRequest

Source/Runtime/Online/BackgroundHTTP/Private/BackgroundHttpRequestImpl.cpp, строка 19 · function

```
bool FBackgroundHttpRequestImpl::ProcessRequest()
```

AST · строки 19–25

```
21 Вызывает UE_LOGF(LogBackgroundHttpRequest, Verbose, "Processing Request - RequestID:%ls", *GetRequestID())
22 Вызывает FBackgroundHttpModule::Get().GetBackgroundHttpManager()->AddRequest(SharedThis(this))
24 Возвращает true
```

<a id="sym-1496773"></a>

## FBackgroundHttpRequestImpl::CancelRequest

Source/Runtime/Online/BackgroundHTTP/Private/BackgroundHttpRequestImpl.cpp, строка 27 · function

```
void FBackgroundHttpRequestImpl::CancelRequest()
```

AST · строки 27–31

```
29 Вызывает UE_LOGF(LogBackgroundHttpRequest, Display, "Cancelling Request - RequestID:%ls", *GetRequestID())
30 Вызывает FBackgroundHttpModule::Get().GetBackgroundHttpManager()->RemoveRequest(SharedThis(this))
```

<a id="sym-1496774"></a>

## FBackgroundHttpRequestImpl::RequeueRequest

Source/Runtime/Online/BackgroundHTTP/Private/BackgroundHttpRequestImpl.cpp, строка 33 · function

```
void FBackgroundHttpRequestImpl::RequeueRequest()
```

AST · строки 33–37

```
35 Вызывает UE_LOGF(LogBackgroundHttpRequest, Display, "RequeueRequest - RequestID:%ls", *GetRequestID())
36 Вызывает FBackgroundHttpModule::Get().GetBackgroundHttpManager()->RequeueRequest(SharedThis(this))
```

<a id="sym-1496775"></a>

## FBackgroundHttpRequestImpl::PauseRequest

Source/Runtime/Online/BackgroundHTTP/Private/BackgroundHttpRequestImpl.cpp, строка 39 · function

```
void FBackgroundHttpRequestImpl::PauseRequest()
```

AST · строки 39–44

```
42 Вызывает UE_LOGF(LogBackgroundHttpRequest, Display, "Pausing Request (through cancel) - RequestID:%ls", *GetRequestID())
43 Вызывает CancelRequest()
```

<a id="sym-1496776"></a>

## FBackgroundHttpRequestImpl::ResumeRequest

Source/Runtime/Online/BackgroundHTTP/Private/BackgroundHttpRequestImpl.cpp, строка 46 · function

```
void FBackgroundHttpRequestImpl::ResumeRequest()
```

AST · строки 46–51

```
49 Вызывает UE_LOGF(LogBackgroundHttpRequest, Display, "Resuming Request (through restart) - RequestID:%ls", *GetRequestID())
50 Вызывает ProcessRequest()
```

<a id="sym-1496777"></a>

## FBackgroundHttpRequestImpl::OnBackgroundDownloadComplete

Source/Runtime/Online/BackgroundHTTP/Private/BackgroundHttpRequestImpl.cpp, строка 53 · function

```
void FBackgroundHttpRequestImpl::OnBackgroundDownloadComplete()
```

AST с фрагментами · строки 53–97

```
57 Вызывает ensureAlwaysMsgf(IsInGameThread(), TEXT("Called from un-expected thread! Potential error in an implementation of background downloads!"))
59 Вызывает FBackgroundHttpModule::Get().GetBackgroundHttpManager()->RemoveRequest(SharedThis(this))
62 Объявляет — FBackgroundHttpResponsePtr SetResponse = GetResponse();
63 Объявляет — const bool bWasSuccess = SetResponse.IsValid() ? EHttpResponseCodes::IsOk(SetResponse->GetResponseCode()) : false;
64 Объявляет — const FString ResponseTempLocation = Response.IsValid() ? Response->GetTempContentFilePath() : TEXT("None");
66 Вызывает UE_LOGF(LogBackgroundHttpRequest, Display, "Download Complete - RequestID:%ls | bWasSuccess:%d | ResponseTempLocation:%ls", *GetRequestID(), (int)(bWasSuccess), *ResponseTempLocation)
69 Вызывает OnProcessRequestComplete().ExecuteIfBound(SharedThis(this), bWasSuccess)
75 Вызывает NotifyNotificationObjectOfComplete(bWasSuccess ? EBackgroundHttpRequestCompletionResult::Success : EBackgroundHttpRequestCompletionResult::GenericError)
78 Вызывает FBackgroundHttpModule::Get().GetBackgroundHttpManager()->CleanUpDataAfterCompletingRequest(SharedThis(this))
80 Если (OptionalMetricsInfo.IsSet())
82   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS if (!OnRequestMetrics().IsBound() && !OnRequestMetricsExtended().IsBound())
85   Вызывает UE_LOGF(LogBackgroundHttpRequest, Warning, "OptionalMetricsInfo neither OnRequestMetrics() or OnRequestMetricsExtended() are bound - RequestID:%ls", *GetRequestID())
88   Вызывает OnRequestMetrics().ExecuteIfBound(SharedThis(this), OptionalMetricsInfo->TotalBytesDownloaded, OptionalMetricsInfo->DownloadDuration)
89   Вызывает OnRequestMetricsExtended().ExecuteIfBound(SharedThis(this), OptionalMetricsInfo.GetValue())
90   Вызывает OptionalMetricsInfo.Reset()
91   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
93 Иначе
95   Вызывает UE_LOGF(LogBackgroundHttpRequest, Warning, "OptionalMetricsInfo missing, possibly iOS not yet didFinishCollectingMetrics: RequestID:%ls", *GetRequestID())
```

<a id="sym-1496778"></a>

## FBackgroundHttpRequestImpl::NotifyNotificationObjectOfComplete

Source/Runtime/Online/BackgroundHTTP/Private/BackgroundHttpRequestImpl.cpp, строка 99 · function

```
void FBackgroundHttpRequestImpl::NotifyNotificationObjectOfComplete(bool bSuccess)
```

Передаёт управление NotifyNotificationObjectOfComplete с аргументами bSuccess ? EBackgroundHttpRequestCompletionResult::Success : EBackgroundHttpRequestCompletionResult::GenericError. Сам вызов записан как отдельная инструкция.

AST · строки 99–102

```
101 Вызывает NotifyNotificationObjectOfComplete(bSuccess ? EBackgroundHttpRequestCompletionResult::Success : EBackgroundHttpRequestCompletionResult::GenericError)
```

<a id="sym-1496779"></a>

## FBackgroundHttpRequestImpl::NotifyNotificationObjectOfComplete

Source/Runtime/Online/BackgroundHTTP/Private/BackgroundHttpRequestImpl.cpp, строка 104 · function

```
void FBackgroundHttpRequestImpl::NotifyNotificationObjectOfComplete(EBackgroundHttpRequestCompletionResult Result)
```

AST · строки 104–122

```
107 Объявляет — TSharedPtr<FBackgroundHttpNotificationObject, ESPMode::ThreadSafe> LocalDownloadCompleteNotificationObject;
108 Вызывает DownloadCompleteMutex.Lock()
109 Вызывает Swap(DownloadCompleteNotificationObject, LocalDownloadCompleteNotificationObject)
110 Вызывает DownloadCompleteMutex.Unlock()
113 Если (Result == EBackgroundHttpRequestCompletionResult::OutOfDiskSpaceError)
115   Записывает в bHasSeenOutOfDiskSpaceError значение true
118 Если (LocalDownloadCompleteNotificationObject.IsValid())
120   Вызывает LocalDownloadCompleteNotificationObject->NotifyOfDownloadResult(Result == EBackgroundHttpRequestCompletionResult::Success)
```

<a id="sym-1496780"></a>

## FBackgroundHttpRequestImpl::SetMetrics

Source/Runtime/Online/BackgroundHTTP/Private/BackgroundHttpRequestImpl.cpp, строка 124 · function

```
void FBackgroundHttpRequestImpl::SetMetrics(const int32 TotalBytesDownloaded,const float DownloadDuration)
```

AST с фрагментами · строки 124–129

```
126 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS NotifyRequestMetricsAvailable(TotalBytesDownloaded, DownloadDuration);
128 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1496781"></a>

## FBackgroundHttpRequestImpl::NotifyRequestMetricsAvailable

Source/Runtime/Online/BackgroundHTTP/Private/BackgroundHttpRequestImpl.cpp, строка 131 · function

```
void FBackgroundHttpRequestImpl::NotifyRequestMetricsAvailable(const int32 TotalBytesDownloaded,const float DownloadDuration)
```

AST · строки 131–138

```
133 Вызывает ensureAlwaysMsgf(!OptionalMetricsInfo.IsSet(), TEXT("Overwriting metrics data!!!"))
134 Записывает в OptionalMetricsInfo значение { .TotalBytesDownloaded = TotalBytesDownloaded, .DownloadDuration = DownloadDuration, }
```

<a id="sym-1496782"></a>

## FBackgroundHttpRequestImpl::SetMetricsExtended

Source/Runtime/Online/BackgroundHTTP/Private/BackgroundHttpRequestImpl.cpp, строка 140 · function

```
void FBackgroundHttpRequestImpl::SetMetricsExtended(const FBackgroundHttpRequestMetricsExtended ExtendedMetrics)
```

Передаёт управление NotifyRequestMetricsExtendedAvailable с аргументами ExtendedMetrics. Сам вызов записан как отдельная инструкция.

AST · строки 140–143

```
142 Вызывает NotifyRequestMetricsExtendedAvailable(ExtendedMetrics)
```

<a id="sym-1496783"></a>

## FBackgroundHttpRequestImpl::NotifyRequestMetricsExtendedAvailable

Source/Runtime/Online/BackgroundHTTP/Private/BackgroundHttpRequestImpl.cpp, строка 145 · function

```
void FBackgroundHttpRequestImpl::NotifyRequestMetricsExtendedAvailable(const FBackgroundHttpRequestMetricsExtended ExtendedMetrics)
```

AST · строки 145–149

```
147 Вызывает ensureAlwaysMsgf(!OptionalMetricsInfo.IsSet(), TEXT("Overwriting metrics data!!!"))
148 Записывает в OptionalMetricsInfo значение ExtendedMetrics
```

<a id="sym-1496784"></a>

## FBackgroundHttpRequestImpl::SetURLAsList

Source/Runtime/Online/BackgroundHTTP/Private/BackgroundHttpRequestImpl.cpp, строка 152 · function

```
void FBackgroundHttpRequestImpl::SetURLAsList(const TArray<FString> & URLs,int NumRetriesIn)
```

AST · строки 152–159

```
154 Записывает в NumberOfTotalRetries значение NumRetriesIn
155 Перебор — for (const FString& URL : URLs)
157   Вызывает URLList.Add(URL)
```

<a id="sym-1496785"></a>

## FBackgroundHttpRequestImpl::GetURLList

Source/Runtime/Online/BackgroundHTTP/Private/BackgroundHttpRequestImpl.cpp, строка 161 · function

```
const TArray<FString> & FBackgroundHttpRequestImpl::GetURLList() const
```

Границы Ctags · строки 161–164

```
163 Возвращает URLList
```

<a id="sym-1496786"></a>

## FBackgroundHttpRequestImpl::SetExpectedResultSize

Source/Runtime/Online/BackgroundHTTP/Private/BackgroundHttpRequestImpl.cpp, строка 166 · function

```
void FBackgroundHttpRequestImpl::SetExpectedResultSize(const uint64 ExpectedSize)
```

Выполняет присваивание ExpectedResultSize из ExpectedSize. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 166–169

```
168 Записывает в ExpectedResultSize значение ExpectedSize
```

<a id="sym-1496787"></a>

## FBackgroundHttpRequestImpl::GetExpectedResultSize

Source/Runtime/Online/BackgroundHTTP/Private/BackgroundHttpRequestImpl.cpp, строка 171 · function

```
uint64 FBackgroundHttpRequestImpl::GetExpectedResultSize() const
```

AST · строки 171–174

```
173 Возвращает ExpectedResultSize
```

<a id="sym-1496788"></a>

## FBackgroundHttpRequestImpl::SetCompleteNotification

Source/Runtime/Online/BackgroundHTTP/Private/BackgroundHttpRequestImpl.cpp, строка 176 · function

```
void FBackgroundHttpRequestImpl::SetCompleteNotification(FBackgroundHttpNotificationObjectPtr DownloadCompleteNotificationObjectIn)
```

Выполняет присваивание DownloadCompleteNotificationObject из DownloadCompleteNotificationObjectIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 176–179

```
178 Записывает в DownloadCompleteNotificationObject значение DownloadCompleteNotificationObjectIn
```

<a id="sym-1496789"></a>

## FBackgroundHttpRequestImpl::CompleteWithExistingResponseData

Source/Runtime/Online/BackgroundHTTP/Private/BackgroundHttpRequestImpl.cpp, строка 181 · function

```
void FBackgroundHttpRequestImpl::CompleteWithExistingResponseData(FBackgroundHttpResponsePtr BackgroundResponse)
```

AST · строки 181–191

```
183 Записывает в Response значение BackgroundResponse
185 Объявляет — const bool bHasValidResponse = Response.IsValid();
186 Объявляет — const FString ResponseTempLocation = Response.IsValid() ? Response->GetTempContentFilePath() : TEXT("None");
188 Вызывает UE_LOGF(LogBackgroundHttpRequest, Verbose, "Completing Download With Existing Response Data - RequestID:%ls | bHasValidResponse:%d | ResponseTempDownloadLocation:%ls", *GetRequestID(), (int)(bHasValidResponse), *ResponseTempLocation)
190 Вызывает OnBackgroundDownloadComplete()
```

<a id="sym-1496790"></a>

## FBackgroundHttpRequestImpl::OnProcessRequestComplete

Source/Runtime/Online/BackgroundHTTP/Private/BackgroundHttpRequestImpl.cpp, строка 193 · function

```
FBackgroundHttpRequestCompleteDelegate & FBackgroundHttpRequestImpl::OnProcessRequestComplete()
```

Границы Ctags · строки 193–196

```
195 Возвращает HttpRequestCompleteDelegate
```

<a id="sym-1496791"></a>

## FBackgroundHttpRequestImpl::OnProgressUpdated

Source/Runtime/Online/BackgroundHTTP/Private/BackgroundHttpRequestImpl.cpp, строка 198 · function

```
FBackgroundHttpProgressUpdateDelegate & FBackgroundHttpRequestImpl::OnProgressUpdated()
```

Границы Ctags · строки 198–201

```
200 Возвращает HttpProgressUpdateDelegate
```

<a id="sym-1496792"></a>

## FBackgroundHttpRequestImpl::OnRequestMetrics

Source/Runtime/Online/BackgroundHTTP/Private/BackgroundHttpRequestImpl.cpp, строка 203 · function

```
FBackgroundHttpRequestMetricsDelegate & FBackgroundHttpRequestImpl::OnRequestMetrics()
```

Границы Ctags · строки 203–206

```
205 Возвращает HttpRequestMetricsDelegate
```

<a id="sym-1496793"></a>

## FBackgroundHttpRequestImpl::OnRequestMetricsExtended

Source/Runtime/Online/BackgroundHTTP/Private/BackgroundHttpRequestImpl.cpp, строка 208 · function

```
FBackgroundHttpRequestMetricsExtendedDelegate & FBackgroundHttpRequestImpl::OnRequestMetricsExtended()
```

Границы Ctags · строки 208–211

```
210 Возвращает HttpRequestMetricsExtendedDelegate
```

<a id="sym-1496794"></a>

## FBackgroundHttpRequestImpl::GetResponse

Source/Runtime/Online/BackgroundHTTP/Private/BackgroundHttpRequestImpl.cpp, строка 213 · function

```
const FBackgroundHttpResponsePtr FBackgroundHttpRequestImpl::GetResponse() const
```

AST · строки 213–216

```
215 Возвращает Response
```

<a id="sym-1496795"></a>

## FBackgroundHttpRequestImpl::GetRequestID

Source/Runtime/Online/BackgroundHTTP/Private/BackgroundHttpRequestImpl.cpp, строка 218 · function

```
const FString & FBackgroundHttpRequestImpl::GetRequestID() const
```

Границы Ctags · строки 218–221

```
220 Возвращает RequestID
```

<a id="sym-1496796"></a>

## FBackgroundHttpRequestImpl::SetRequestID

Source/Runtime/Online/BackgroundHTTP/Private/BackgroundHttpRequestImpl.cpp, строка 223 · function

```
void FBackgroundHttpRequestImpl::SetRequestID(const FString & NewRequestID)
```

Выполняет присваивание RequestID из NewRequestID. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 223–226

```
225 Записывает в RequestID значение NewRequestID
```

<a id="sym-1496797"></a>

## FBackgroundHttpRequestImpl::HandleDelayedProcess

Source/Runtime/Online/BackgroundHTTP/Private/BackgroundHttpRequestImpl.cpp, строка 228 · function

```
bool FBackgroundHttpRequestImpl::HandleDelayedProcess()
```

AST · строки 228–233

```
232 Возвращает ensureAlwaysMsgf(false, TEXT("Platform expects an implementation of HandleDelayedProcess on the BackgroundHttpRequest, but none found!"))
```

<a id="sym-1496798"></a>

## FBackgroundHttpRequestImpl::GetRequestPriority

Source/Runtime/Online/BackgroundHTTP/Private/BackgroundHttpRequestImpl.cpp, строка 235 · function

```
EBackgroundHTTPPriority FBackgroundHttpRequestImpl::GetRequestPriority() const
```

AST · строки 235–238

```
237 Возвращает RequestPriority
```

<a id="sym-1496799"></a>

## FBackgroundHttpRequestImpl::SetRequestPriority

Source/Runtime/Online/BackgroundHTTP/Private/BackgroundHttpRequestImpl.cpp, строка 240 · function

```
void FBackgroundHttpRequestImpl::SetRequestPriority(EBackgroundHTTPPriority NewPriority)
```

Выполняет присваивание RequestPriority из NewPriority. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 240–243

```
242 Записывает в RequestPriority значение NewPriority
```

<a id="sym-1496800"></a>

## FBackgroundHttpResponseImpl::FBackgroundHttpResponseImpl

Source/Runtime/Online/BackgroundHTTP/Private/BackgroundHttpResponseImpl.cpp, строка 10 · function

```
FBackgroundHttpResponseImpl::FBackgroundHttpResponseImpl()
```

AST · строки 10–13

```
11 Инициализирует — : ResponseCode(EHttpResponseCodes::Unknown)
12 Пустое тело функции.
```

<a id="sym-1496801"></a>

## FBackgroundHttpResponseImpl::FBackgroundHttpResponseImpl

Source/Runtime/Online/BackgroundHTTP/Private/BackgroundHttpResponseImpl.cpp, строка 15 · function

```
FBackgroundHttpResponseImpl::FBackgroundHttpResponseImpl(FString InTempContentFilePath,int32 InResponseCode)
```

AST · строки 15–19

```
16 Инициализирует — : TempContentFilePath{MoveTemp(InTempContentFilePath)} , ResponseCode{InResponseCode}
18 Пустое тело функции.
```

<a id="sym-1496802"></a>

## FBackgroundHttpResponseImpl::GetResponseCode

Source/Runtime/Online/BackgroundHTTP/Private/BackgroundHttpResponseImpl.cpp, строка 21 · function

```
int32 FBackgroundHttpResponseImpl::GetResponseCode() const
```

AST · строки 21–24

```
23 Возвращает ResponseCode
```

<a id="sym-1496803"></a>

## FBackgroundHttpResponseImpl::GetTempContentFilePath

Source/Runtime/Online/BackgroundHTTP/Private/BackgroundHttpResponseImpl.cpp, строка 26 · function

```
const FString & FBackgroundHttpResponseImpl::GetTempContentFilePath() const
```

Границы Ctags · строки 26–29

```
28 Возвращает TempContentFilePath
```

<a id="sym-1496804"></a>

## FGenericPlatformBackgroundHttp::Initialize

Source/Runtime/Online/BackgroundHTTP/Private/GenericPlatform/GenericPlatformBackgroundHttp.cpp, строка 10 · function

```
void FGenericPlatformBackgroundHttp::Initialize()
```

AST · строки 10–12

```
11 Пустое тело функции.
```

<a id="sym-1496805"></a>

## FGenericPlatformBackgroundHttp::Shutdown

Source/Runtime/Online/BackgroundHTTP/Private/GenericPlatform/GenericPlatformBackgroundHttp.cpp, строка 14 · function

```
void FGenericPlatformBackgroundHttp::Shutdown()
```

AST · строки 14–16

```
15 Пустое тело функции.
```

<a id="sym-1496806"></a>

## FGenericPlatformBackgroundHttp::CreatePlatformBackgroundHttpManager

Source/Runtime/Online/BackgroundHTTP/Private/GenericPlatform/GenericPlatformBackgroundHttp.cpp, строка 18 · function

```
FBackgroundHttpManagerPtr FGenericPlatformBackgroundHttp::CreatePlatformBackgroundHttpManager()
```

AST · строки 18–21

```
20 Возвращает MakeShared<FGenericPlatformBackgroundHttpManager, ESPMode::ThreadSafe>()
```

<a id="sym-1496807"></a>

## FGenericPlatformBackgroundHttp::ConstructBackgroundRequest

Source/Runtime/Online/BackgroundHTTP/Private/GenericPlatform/GenericPlatformBackgroundHttp.cpp, строка 23 · function

```
FBackgroundHttpRequestPtr FGenericPlatformBackgroundHttp::ConstructBackgroundRequest()
```

AST · строки 23–26

```
25 Возвращает MakeShared<FGenericPlatformBackgroundHttpRequest, ESPMode::ThreadSafe>()
```

<a id="sym-1496808"></a>

## FGenericPlatformBackgroundHttp::ConstructBackgroundResponse

Source/Runtime/Online/BackgroundHTTP/Private/GenericPlatform/GenericPlatformBackgroundHttp.cpp, строка 28 · function

```
FBackgroundHttpResponsePtr FGenericPlatformBackgroundHttp::ConstructBackgroundResponse(int32 ResponseCode,const FString & TempFilePath)
```

AST · строки 28–31

```
30 Возвращает MakeShared<FGenericPlatformBackgroundHttpResponse, ESPMode::ThreadSafe>(ResponseCode, TempFilePath)
```

<a id="sym-1496809"></a>

## FGenericPlatformBackgroundHttpManager::~FGenericPlatformBackgroundHttpManager

Source/Runtime/Online/BackgroundHTTP/Private/GenericPlatform/GenericPlatformBackgroundHttpManager.cpp, строка 5 · function

```
FGenericPlatformBackgroundHttpManager::~FGenericPlatformBackgroundHttpManager()
```

AST · строки 5–7

```
6 Пустое тело функции.
```

<a id="sym-1496810"></a>

## FGenericPlatformBackgroundHttpRequest::FGenericPlatformBackgroundHttpRequest

Source/Runtime/Online/BackgroundHTTP/Private/GenericPlatform/GenericPlatformBackgroundHttpRequest.cpp, строка 10 · function

```
FGenericPlatformBackgroundHttpRequest::FGenericPlatformBackgroundHttpRequest()
```

AST · строки 10–13

```
11 Инициализирует — : RequestWrapper(nullptr)
12 Пустое тело функции.
```

<a id="sym-1496811"></a>

## FGenericPlatformBackgroundHttpRequest::~FGenericPlatformBackgroundHttpRequest

Source/Runtime/Online/BackgroundHTTP/Private/GenericPlatform/GenericPlatformBackgroundHttpRequest.cpp, строка 15 · function

```
FGenericPlatformBackgroundHttpRequest::~FGenericPlatformBackgroundHttpRequest()
```

Передаёт управление RequestWrapper.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 15–18

```
17 Вызывает RequestWrapper.Reset()
```

<a id="sym-1496812"></a>

## FGenericPlatformBackgroundHttpRequest::HandleDelayedProcess

Source/Runtime/Online/BackgroundHTTP/Private/GenericPlatform/GenericPlatformBackgroundHttpRequest.cpp, строка 20 · function

```
bool FGenericPlatformBackgroundHttpRequest::HandleDelayedProcess()
```

AST · строки 20–39

```
23 Если (!GetResponse().IsValid())
26   Если (!RequestWrapper.IsValid())
28     Вызывает RequestWrapper.Reset(new FGenericPlatformBackgroundHttpWrapper(SharedThis(this), NumberOfTotalRetries))
31   Если (ensureAlwaysMsgf(RequestWrapper.IsValid(), TEXT("Failure creating FGenericPlatformBackgroundHttpWrapper! Can not process BackgroundHttp request! RequestID:%s"), *GetRequestID()))
34     Вызывает RequestWrapper->MakeRequest()
38 Возвращает RequestWrapper.IsValid() || GetResponse().IsValid()
```

<a id="sym-1496813"></a>

## FGenericPlatformBackgroundHttpRequest::CancelRequest

Source/Runtime/Online/BackgroundHTTP/Private/GenericPlatform/GenericPlatformBackgroundHttpRequest.cpp, строка 41 · function

```
void FGenericPlatformBackgroundHttpRequest::CancelRequest()
```

AST · строки 41–45

```
43 Вызывает RequestWrapper.Reset()
44 Вызывает FBackgroundHttpRequestImpl::CancelRequest()
```

<a id="sym-1496814"></a>

## FGenericPlatformBackgroundHttpRequest::FGenericPlatformBackgroundHttpRequest::CompleteWithExistingResponseData

Source/Runtime/Online/BackgroundHTTP/Private/GenericPlatform/GenericPlatformBackgroundHttpRequest.cpp, строка 47 · function

```
void FGenericPlatformBackgroundHttpRequest::FGenericPlatformBackgroundHttpRequest::CompleteWithExistingResponseData(FBackgroundHttpResponsePtr BackgroundResponse)
```

Границы Ctags · строки 47–53

```
50 Вызывает RequestWrapper.Reset()
52 Вызывает FBackgroundHttpRequestImpl::CompleteWithExistingResponseData(BackgroundResponse)
```

<a id="sym-1496815"></a>

## FGenericPlatformBackgroundHttpRequest::FGenericPlatformBackgroundHttpWrapper::FGenericPlatformBackgroundHttpWrapper

Source/Runtime/Online/BackgroundHTTP/Private/GenericPlatform/GenericPlatformBackgroundHttpRequest.cpp, строка 55 · function

```
FGenericPlatformBackgroundHttpRequest::FGenericPlatformBackgroundHttpWrapper::FGenericPlatformBackgroundHttpWrapper(FBackgroundHttpRequestPtr Request,int MaxRetriesToAttempt)
```

Границы Ctags · строки 55–61

```
60 Пустое тело функции.
```

<a id="sym-1496816"></a>

## FGenericPlatformBackgroundHttpRequest::FGenericPlatformBackgroundHttpWrapper::~FGenericPlatformBackgroundHttpWrapper

Source/Runtime/Online/BackgroundHTTP/Private/GenericPlatform/GenericPlatformBackgroundHttpRequest.cpp, строка 63 · function

```
FGenericPlatformBackgroundHttpRequest::FGenericPlatformBackgroundHttpWrapper::~FGenericPlatformBackgroundHttpWrapper()
```

Передаёт управление CleanUpHttpRequest без аргументов. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 63–66

```
65 Вызывает CleanUpHttpRequest()
```

<a id="sym-1496817"></a>

## FGenericPlatformBackgroundHttpRequest::FGenericPlatformBackgroundHttpWrapper::MakeRequest

Source/Runtime/Online/BackgroundHTTP/Private/GenericPlatform/GenericPlatformBackgroundHttpRequest.cpp, строка 68 · function

```
void FGenericPlatformBackgroundHttpRequest::FGenericPlatformBackgroundHttpWrapper::MakeRequest()
```

Границы Ctags · строки 68–98

```
70 Если (ensureAlwaysMsgf(OriginalRequest.IsValid(), TEXT("Call to MakeRequest in BackgroundHttpWrapper without associating it to a valid BackgroundHttpRequest! Should never happen!")))
73   Вызывает CleanUpHttpRequest()
76   Записывает в HttpRequest значение FHttpModule::Get().CreateRequest()
77   Вызывает HttpRequest->OnProcessRequestComplete().BindRaw(this, &FGenericPlatformBackgroundHttpRequest::FGenericPlatformBackgroundHttpWrapper::HttpRequestComplete)
78   Вызывает HttpRequest->OnRequestProgress64().BindRaw(this, &FGenericPlatformBackgroundHttpRequest::FGenericPlatformBackgroundHttpWrapper::UpdateHttpProgress)
80   Объявляет — const FString& RequestURL = GetURLForCurrentRetryNumber();
81   Если (!RequestURL.IsEmpty())
84     Записывает в LastProgressUpdateBytes значение 0
86     Вызывает HttpRequest->SetVerb(TEXT("GET"))
87     Вызывает HttpRequest->SetURL(RequestURL)
88     Вызывает HttpRequest->ProcessRequest()
90   Иначе
92     Вызывает UE_LOGF(LogBackgroundHttpRequest, Display, "No valid URL for Request. (No valid URL, or out of Retries) - RequestID:%ls | RetryNumber:%d | MaxRetries:%d", *OriginalRequest.Pin()->GetRequestID(), CurrentRetryNumber, MaxRetries)
95     Вызывает HttpRequestComplete(HttpRequest, nullptr, false)
```

<a id="sym-1496818"></a>

## FGenericPlatformBackgroundHttpRequest::FGenericPlatformBackgroundHttpWrapper::CleanUpHttpRequest

Source/Runtime/Online/BackgroundHTTP/Private/GenericPlatform/GenericPlatformBackgroundHttpRequest.cpp, строка 100 · function

```
void FGenericPlatformBackgroundHttpRequest::FGenericPlatformBackgroundHttpWrapper::CleanUpHttpRequest()
```

Границы Ctags · строки 100–110

```
102 Если (HttpRequest.IsValid())
104   Вызывает HttpRequest->OnProcessRequestComplete().Unbind()
105   Вызывает HttpRequest->OnRequestProgress64().Unbind()
106   Вызывает HttpRequest->CancelRequest()
108   Вызывает HttpRequest.Reset()
```

<a id="sym-1496819"></a>

## FGenericPlatformBackgroundHttpRequest::FGenericPlatformBackgroundHttpWrapper::GetURLForCurrentRetryNumber

Source/Runtime/Online/BackgroundHTTP/Private/GenericPlatform/GenericPlatformBackgroundHttpRequest.cpp, строка 112 · function

```
const FString FGenericPlatformBackgroundHttpRequest::FGenericPlatformBackgroundHttpWrapper::GetURLForCurrentRetryNumber()
```

Границы Ctags · строки 112–138

```
114 Объявляет — FString ReturnedURL = FString();
116 Объявляет — int URLIndexToUse = CurrentRetryNumber;
119 Если (HasRetriesRemaining())
121   Объявляет — const TArray<FString>& RequestURLList = OriginalRequest.IsValid() ? OriginalRequest.Pin()->GetURLList() : TArray<FString>();
122   Если (RequestURLList.Num() > 0)
125     Цикл с условием — while ((URLIndexToUse >= 0) && (!RequestURLList.IsValidIndex(URLIndexToUse)))
127       Обновляет URLIndexToUse операцией -= с RequestURLList.Num()
131   Если (RequestURLList.IsValidIndex(URLIndexToUse))
133     Записывает в ReturnedURL значение RequestURLList[URLIndexToUse]
137 Возвращает ReturnedURL
```

<a id="sym-1496820"></a>

## FGenericPlatformBackgroundHttpRequest::FGenericPlatformBackgroundHttpWrapper::HttpRequestComplete

Source/Runtime/Online/BackgroundHTTP/Private/GenericPlatform/GenericPlatformBackgroundHttpRequest.cpp, строка 140 · function

```
void FGenericPlatformBackgroundHttpRequest::FGenericPlatformBackgroundHttpWrapper::HttpRequestComplete(FHttpRequestPtr HttpRequestIn,FHttpResponsePtr HttpResponse,bool bSuccess)
```

Границы Ctags · строки 140–164

```
142 Если (ensureAlwaysMsgf(OriginalRequest.IsValid(), TEXT("Received HttpRequestComplete callback with invalid OriginalRequest pointer! Can not complete request!")))
145   Объявляет — FBackgroundHttpResponsePtr ConstructedResponse = MakeShareable(new FGenericPlatformBackgroundHttpResponse(HttpRequestIn, HttpResponse, bSuccess));
148   Объявляет — const bool bRequestWasSuccessful = EHttpResponseCodes::IsOk(ConstructedResponse->GetResponseCode());
150   Вызывает UE_LOGF(LogBackgroundHttpRequest, Display, "Underlying HttpRequest complete - RequestID:%ls | bRequestWasSuccessfull:%d | CurrentRetryNumber:%d | MaxRetries:%d", *OriginalRequest.Pin()->GetRequestID(), (int)(bRequestWasSuccessful), CurrentRetryNumber, MaxRetries)
153   Если (!bRequestWasSuccessful && HasRetriesRemaining())
155     Операция — ++CurrentRetryNumber
156     Вызывает MakeRequest()
158   Иначе
161     Вызывает OriginalRequest.Pin()->CompleteWithExistingResponseData(ConstructedResponse)
```

<a id="sym-1496821"></a>

## FGenericPlatformBackgroundHttpRequest::FGenericPlatformBackgroundHttpWrapper::HasRetriesRemaining

Source/Runtime/Online/BackgroundHTTP/Private/GenericPlatform/GenericPlatformBackgroundHttpRequest.cpp, строка 166 · function

```
bool FGenericPlatformBackgroundHttpRequest::FGenericPlatformBackgroundHttpWrapper::HasRetriesRemaining() const
```

Границы Ctags · строки 166–169

```
168 Возвращает (CurrentRetryNumber <= MaxRetries)
```

<a id="sym-1496822"></a>

## FGenericPlatformBackgroundHttpRequest::FGenericPlatformBackgroundHttpWrapper::UpdateHttpProgress

Source/Runtime/Online/BackgroundHTTP/Private/GenericPlatform/GenericPlatformBackgroundHttpRequest.cpp, строка 171 · function

```
void FGenericPlatformBackgroundHttpRequest::FGenericPlatformBackgroundHttpWrapper::UpdateHttpProgress(FHttpRequestPtr UnderlyingHttpRequest,uint64 BytesSent,uint64 BytesReceived)
```

Границы Ctags · строки 171–183

```
173 Если (ensureAlwaysMsgf(OriginalRequest.IsValid(), TEXT("Received UpdateHttpProgress callback with invalid OriginalRequest pointer! Can not update request progress!")))
175   Вызывает ensureAlwaysMsgf((BytesReceived >= LastProgressUpdateBytes), TEXT("Invalid Byte Difference in UpdateHttpProgress -- LastProgressUpdateBytes:%llu | BytesSent:%llu | BytesReceived:%llu"), LastProgressUpdateBytes, BytesSent, BytesReceived)
176   Объявляет — const uint64 ByteDifference = BytesReceived - LastProgressUpdateBytes;
177   Записывает в LastProgressUpdateBytes значение BytesReceived
179   Вызывает UE_LOGF(LogBackgroundHttpRequest, VeryVerbose, "HttpRequest Progress Update- RequestID:%ls | BytesSent: %llu | BytesReceived:%llu | BytesReceivedSinceLastUpdate:%llu", *OriginalRequest.Pin()->GetRequestID(), BytesSent, BytesReceived, ByteDifference)
181   Вызывает OriginalRequest.Pin()->OnProgressUpdated().ExecuteIfBound(OriginalRequest.Pin(), BytesReceived, ByteDifference)
```

<a id="sym-1496823"></a>

## FGenericPlatformBackgroundHttpResponse::FGenericPlatformBackgroundHttpResponse

Source/Runtime/Online/BackgroundHTTP/Private/GenericPlatform/GenericPlatformBackgroundHttpResponse.cpp, строка 14 · function

```
FGenericPlatformBackgroundHttpResponse::FGenericPlatformBackgroundHttpResponse(int32 InResponseCode,const FString & InTempContentFilePath)
```

AST · строки 14–18

```
16 Записывает в ResponseCode значение InResponseCode
17 Записывает в TempContentFilePath значение InTempContentFilePath
```

<a id="sym-1496824"></a>

## FGenericPlatformBackgroundHttpResponse::FGenericPlatformBackgroundHttpResponse

Source/Runtime/Online/BackgroundHTTP/Private/GenericPlatform/GenericPlatformBackgroundHttpResponse.cpp, строка 20 · function

```
FGenericPlatformBackgroundHttpResponse::FGenericPlatformBackgroundHttpResponse(FHttpRequestPtr HttpRequestIn,FHttpResponsePtr HttpResponse,bool bSuccess)
```

AST · строки 20–44

```
22 Записывает в ResponseCode значение EHttpResponseCodes::Unknown
25 Если (bSuccess && HttpResponse.IsValid())
28   Записывает в ResponseCode значение HttpResponse->GetResponseCode()
31   Если (EHttpResponseCodes::IsOk(ResponseCode))
33     Объявляет — const TArray<uint8>& ContentBuffer = HttpResponse->GetContent();
34     Если (ContentBuffer.Num() > 0)
36       Объявляет — const FString RequestURL = HttpRequestIn->GetURL();
37       Объявляет — const FString& FileDestination = FBackgroundHttpModule::Get().GetBackgroundHttpManager()->GetTempFileLocationForURL(RequestURL, {});
39       Вызывает FFileHelper::SaveArrayToFile(ContentBuffer, *FileDestination)
40       Записывает в TempContentFilePath значение FileDestination
```

<a id="sym-1496825"></a>

## FApplePlatformBackgroundHttp::Initialize

Source/Runtime/Online/BackgroundHTTP/Private/IOS/ApplePlatformBackgroundHttp.cpp, строка 10 · function

```
void FApplePlatformBackgroundHttp::Initialize()
```

AST · строки 10–12

```
11 Пустое тело функции.
```

<a id="sym-1496826"></a>

## FApplePlatformBackgroundHttp::Shutdown

Source/Runtime/Online/BackgroundHTTP/Private/IOS/ApplePlatformBackgroundHttp.cpp, строка 14 · function

```
void FApplePlatformBackgroundHttp::Shutdown()
```

AST · строки 14–16

```
15 Пустое тело функции.
```

<a id="sym-1496827"></a>

## FApplePlatformBackgroundHttp::CreatePlatformBackgroundHttpManager

Source/Runtime/Online/BackgroundHTTP/Private/IOS/ApplePlatformBackgroundHttp.cpp, строка 18 · function

```
FBackgroundHttpManagerPtr FApplePlatformBackgroundHttp::CreatePlatformBackgroundHttpManager()
```

AST · строки 18–21

```
20 Возвращает MakeShared<FApplePlatformBackgroundHttpManager, ESPMode::ThreadSafe>()
```

<a id="sym-1496828"></a>

## FApplePlatformBackgroundHttp::ConstructBackgroundRequest

Source/Runtime/Online/BackgroundHTTP/Private/IOS/ApplePlatformBackgroundHttp.cpp, строка 23 · function

```
FBackgroundHttpRequestPtr FApplePlatformBackgroundHttp::ConstructBackgroundRequest()
```

AST · строки 23–26

```
25 Возвращает MakeShared<FApplePlatformBackgroundHttpRequest, ESPMode::ThreadSafe>()
```

<a id="sym-1496829"></a>

## FApplePlatformBackgroundHttp::ConstructBackgroundResponse

Source/Runtime/Online/BackgroundHTTP/Private/IOS/ApplePlatformBackgroundHttp.cpp, строка 28 · function

```
FBackgroundHttpResponsePtr FApplePlatformBackgroundHttp::ConstructBackgroundResponse(int32 ResponseCode,const FString & TempFilePath)
```

AST · строки 28–31

```
30 Возвращает MakeShared<FApplePlatformBackgroundHttpResponse, ESPMode::ThreadSafe>(ResponseCode, TempFilePath)
```

<a id="sym-1496830"></a>

## FApplePlatformBackgroundHttpManager::FApplePlatformBackgroundHttpManager

Source/Runtime/Online/BackgroundHTTP/Private/IOS/ApplePlatformBackgroundHttpManager.cpp, строка 21 · function

```
FApplePlatformBackgroundHttpManager::FApplePlatformBackgroundHttpManager()
```

AST · строки 21–30

```
22 Инициализирует — : FBackgroundHttpManagerImpl() , PendingRemoveRequests() , PendingRemoveRequestLock()
26 Записывает в OnDownloadCompletedHandle значение FBackgroundURLSessionHandler::OnDownloadCompletedExtended.AddRaw(this, &FApplePlatformBackgroundHttpManager::OnDownloadCompletedExtended)
27 Записывает в OnDownloadMetricsExtendedHandle значение FBackgroundURLSessionHandler::OnDownloadMetricsExtended.AddRaw(this, &FApplePlatformBackgroundHttpManager::OnDownloadMetricsExtended)
29 Вызывает FBackgroundURLSessionHandler::CleanupOldTempDownloads()
```

<a id="sym-1496831"></a>

## FApplePlatformBackgroundHttpManager::~FApplePlatformBackgroundHttpManager

Source/Runtime/Online/BackgroundHTTP/Private/IOS/ApplePlatformBackgroundHttpManager.cpp, строка 32 · function

```
FApplePlatformBackgroundHttpManager::~FApplePlatformBackgroundHttpManager()
```

AST · строки 32–36

```
34 Вызывает FBackgroundURLSessionHandler::OnDownloadCompletedExtended.Remove(OnDownloadCompletedHandle)
35 Вызывает FBackgroundURLSessionHandler::OnDownloadMetricsExtended.Remove(OnDownloadMetricsExtendedHandle)
```

<a id="sym-1496832"></a>

## FApplePlatformBackgroundHttpManager::Initialize

Source/Runtime/Online/BackgroundHTTP/Private/IOS/ApplePlatformBackgroundHttpManager.cpp, строка 38 · function

```
void FApplePlatformBackgroundHttpManager::Initialize(bool bClearPreExistingRequestsAtStartup)
```

AST · строки 38–42

```
40 Вызывает FBackgroundURLSessionHandler::ClearPreExistingRequestsAtStartup(bClearPreExistingRequestsAtStartup)
41 Вызывает FBackgroundHttpManagerImpl::Initialize(bClearPreExistingRequestsAtStartup)
```

<a id="sym-1496833"></a>

## FApplePlatformBackgroundHttpManager::AddRequest

Source/Runtime/Online/BackgroundHTTP/Private/IOS/ApplePlatformBackgroundHttpManager.cpp, строка 44 · function

```
void FApplePlatformBackgroundHttpManager::AddRequest(const FBackgroundHttpRequestPtr GenericRequest)
```

AST · строки 44–74

```
46 Объявляет — FAppleBackgroundHttpRequestPtr Request = StaticCastSharedPtr<FApplePlatformBackgroundHttpRequest>(GenericRequest);
47 Если (!ensureAlwaysMsgf(Request.IsValid(), TEXT("Adding a non-Apple background request to our Apple Background Http Manager2! This is not supported or expected!")))
49   Завершает вызов без значения
52 Если (AssociateWithAnyExistingRequest(Request))
54   Завершает вызов без значения
57 Объявляет — const uint64 DownloadId = FBackgroundURLSessionHandler::CreateOrFindDownload(Request->GetURLList(), Request->GetNSURLSessionPriority(), GetFileHashHelper(), Request->GetExpectedResultSize(), Request->GetRequestID());
58 Вызывает Request->SetInternalDownloadId(DownloadId)
61 Если (DownloadId == FBackgroundURLSessionHandler::InvalidDownloadId)
63   Объявляет — FBackgroundHttpResponsePtr Response = FPlatformBackgroundHttp::ConstructBackgroundResponse(EHttpResponseCodes::ServerError, FString());
64   Вызывает Request->CompleteWithExistingResponseData(Response)
65   Завершает вызов без значения
69 Объявляет — FRWScopeLock ActiveScopeLock(ActiveRequestLock, SLT_Write);
70 Вызывает ActiveRequests.Add(Request)
73 Операция — ++NumCurrentlyActiveRequests
```

<a id="sym-1496834"></a>

## FApplePlatformBackgroundHttpManager::RemoveRequest

Source/Runtime/Online/BackgroundHTTP/Private/IOS/ApplePlatformBackgroundHttpManager.cpp, строка 76 · function

```
void FApplePlatformBackgroundHttpManager::RemoveRequest(const FBackgroundHttpRequestPtr GenericRequest)
```

AST · строки 76–81

```
79 Объявляет — FRWScopeLock PendingScopeRemoveRequestLock(PendingRemoveRequestLock, SLT_Write);
80 Вызывает PendingRemoveRequests.Add(GenericRequest)
```

<a id="sym-1496835"></a>

## FApplePlatformBackgroundHttpManager::RequeueRequest

Source/Runtime/Online/BackgroundHTTP/Private/IOS/ApplePlatformBackgroundHttpManager.cpp, строка 83 · function

```
void FApplePlatformBackgroundHttpManager::RequeueRequest(const FBackgroundHttpRequestPtr GenericRequest)
```

AST · строки 83–123

```
85 Вызывает ensureAlwaysMsgf(IsInGameThread(), TEXT("RequeueRequest called from unexpected thread!"))
87 Объявляет — FAppleBackgroundHttpRequestPtr Request = StaticCastSharedPtr<FApplePlatformBackgroundHttpRequest>(GenericRequest);
88 Если (!ensureAlwaysMsgf(Request.IsValid(), TEXT("Re-queuing a non-Apple background request! This is not supported.")))
90   Завершает вызов без значения
95 Объявляет — const uint64 OldDownloadId = Request->GetInternalDownloadId();
96 Если (OldDownloadId != FBackgroundURLSessionHandler::InvalidDownloadId)
98   Вызывает FBackgroundURLSessionHandler::CancelDownload(OldDownloadId)
102 Вызывает Request->RotateURLList()
105 Объявляет — const uint64 NewDownloadId = FBackgroundURLSessionHandler::CreateOrFindDownload( Request->GetURLList(), Request->GetNSURLSessionPriority(), GetFileHashHelper(), Request->GetExpectedResultSize(), Request->GetRequestID());
111 Вызывает Request->SetInternalDownloadId(NewDownloadId)
113 Если (NewDownloadId == FBackgroundURLSessionHandler::InvalidDownloadId)
115   Вызывает UE_LOGF(LogBackgroundHttpManager, Error, "RequeueRequest failed to create new download for RequestID:%ls", *Request->GetRequestID())
116   Завершает вызов без значения
120 Вызывает Request->ResetProgressTracking()
122 Вызывает UE_LOGF(LogBackgroundHttpManager, Display, "RequeueRequest succeeded - RequestID:%ls OldDownloadId:%llu NewDownloadId:%llu", *Request->GetRequestID(), OldDownloadId, NewDownloadId)
```

<a id="sym-1496836"></a>

## FApplePlatformBackgroundHttpManager::GetActiveDownloadRequestIDs

Source/Runtime/Online/BackgroundHTTP/Private/IOS/ApplePlatformBackgroundHttpManager.cpp, строка 125 · function

```
void FApplePlatformBackgroundHttpManager::GetActiveDownloadRequestIDs(TSet<FString> & OutActiveIDs) const
```

AST · строки 125–141

```
127 Вызывает OutActiveIDs.Reset()
129 Объявляет — TSet<uint64> ActiveDownloadIDs;
130 Вызывает FBackgroundURLSessionHandler::GetActiveDownloadIDs(ActiveDownloadIDs)
132 Объявляет — FRWScopeLock ScopeLock(ActiveRequestLock, SLT_ReadOnly);
133 Перебор — for (const FBackgroundHttpRequestPtr& GenericRequest : ActiveRequests)
135   Объявляет — FAppleBackgroundHttpRequestPtr Request = StaticCastSharedPtr<FApplePlatformBackgroundHttpRequest>(GenericRequest);
136   Если (Request.IsValid() && ActiveDownloadIDs.Contains(Request->GetInternalDownloadId()))
138     Вызывает OutActiveIDs.Add(Request->GetRequestID())
```

<a id="sym-1496837"></a>

## FApplePlatformBackgroundHttpManager::SetCellularPreference

Source/Runtime/Online/BackgroundHTTP/Private/IOS/ApplePlatformBackgroundHttpManager.cpp, строка 143 · function

```
void FApplePlatformBackgroundHttpManager::SetCellularPreference(int32 Value)
```

Передаёт управление FBackgroundURLSessionHandler::AllowCellular с аргументами Value > 0. Сам вызов записан как отдельная инструкция.

AST · строки 143–146

```
145 Вызывает FBackgroundURLSessionHandler::AllowCellular(Value > 0)
```

<a id="sym-1496838"></a>

## FApplePlatformBackgroundHttpManager::SetLimitedDataPreference

Source/Runtime/Online/BackgroundHTTP/Private/IOS/ApplePlatformBackgroundHttpManager.cpp, строка 148 · function

```
void FApplePlatformBackgroundHttpManager::SetLimitedDataPreference(int32 Value)
```

Передаёт управление FBackgroundURLSessionHandler::AllowConstrained с аргументами Value > 0. Сам вызов записан как отдельная инструкция.

AST · строки 148–151

```
150 Вызывает FBackgroundURLSessionHandler::AllowConstrained(Value > 0)
```

<a id="sym-1496839"></a>

## FApplePlatformBackgroundHttpManager::Tick

Source/Runtime/Online/BackgroundHTTP/Private/IOS/ApplePlatformBackgroundHttpManager.cpp, строка 153 · function

```
bool FApplePlatformBackgroundHttpManager::Tick(float DeltaTime)
```

AST · строки 153–192

```
155 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FApplePlatformBackgroundHttpManager_Tick)
157 Вызывает ensureAlwaysMsgf(IsInGameThread(), TEXT("Called from un-expected thread! Potential error in an implementation of background downloads!"))
160 Объявляет — FRWScopeLock ScopeLock(ActiveRequestLock, SLT_ReadOnly);
161 Перебор — for (FBackgroundHttpRequestPtr& GenericRequest : ActiveRequests)
163   Объявляет — FAppleBackgroundHttpRequestPtr Request = StaticCastSharedPtr<FApplePlatformBackgroundHttpRequest>(GenericRequest);
164   Если (ensureAlwaysMsgf(Request.IsValid(), TEXT("Invalid Request Pointer in ActiveRequests list!")))
166     Вызывает Request->UpdateProgress()
172 Объявляет — FRWScopeLock PendingScopeRemoveRequestLock(PendingRemoveRequestLock, SLT_Write);
173 Перебор — for (FBackgroundHttpRequestPtr& GenericRequest : PendingRemoveRequests)
175   Объявляет — FAppleBackgroundHttpRequestPtr Request = StaticCastSharedPtr<FApplePlatformBackgroundHttpRequest>(GenericRequest);
176   Если (ensureAlwaysMsgf(Request.IsValid(), TEXT("Adding a non-Apple background request to our Apple Background Http Manager2! This is not supported or expected!")))
178     Объявляет — const uint64 DownloadId = Request->GetInternalDownloadId();
179     Вызывает FBackgroundURLSessionHandler::CancelDownload(DownloadId)
180     Вызывает Request->SetInternalDownloadId(FBackgroundURLSessionHandler::InvalidDownloadId)
182     Вызывает FBackgroundHttpManagerImpl::RemoveRequest(Request)
186 Вызывает PendingRemoveRequests.Empty()
189 Вызывает FBackgroundURLSessionHandler::SaveBackgroundHttpFileHashHelperState()
191 Возвращает true
```

<a id="sym-1496840"></a>

## FApplePlatformBackgroundHttpManager::OnDownloadCompletedExtended

Source/Runtime/Online/BackgroundHTTP/Private/IOS/ApplePlatformBackgroundHttpManager.cpp, строка 194 · function

```
void FApplePlatformBackgroundHttpManager::OnDownloadCompletedExtended(const uint64 DownloadId,EBackgroundHttpRequestCompletionResult Result)
```

AST · строки 194–212

```
199 Объявляет — FRWScopeLock ScopeLock(ActiveRequestLock, SLT_ReadOnly);
200 Перебор — for (FBackgroundHttpRequestPtr& GenericRequest : ActiveRequests)
202   Объявляет — FAppleBackgroundHttpRequestPtr Request = StaticCastSharedPtr<FApplePlatformBackgroundHttpRequest>(GenericRequest);
203   Если (ensureAlwaysMsgf(Request.IsValid(), TEXT("Invalid Request Pointer in ActiveRequests list!")))
205     Если (Request->GetInternalDownloadId() == DownloadId)
207       Вызывает Request->NotifyNotificationObjectOfComplete(Result)
208       Завершает вызов без значения
```

<a id="sym-1496841"></a>

## FApplePlatformBackgroundHttpManager::OnDownloadMetricsExtended

Source/Runtime/Online/BackgroundHTTP/Private/IOS/ApplePlatformBackgroundHttpManager.cpp, строка 214 · function

```
void FApplePlatformBackgroundHttpManager::OnDownloadMetricsExtended(const uint64 DownloadId,const FBackgroundHttpRequestMetricsExtended MetricsExtended)
```

AST · строки 214–230

```
216 Объявляет — FRWScopeLock ScopeLock(ActiveRequestLock, SLT_ReadOnly);
217 Перебор — for (FBackgroundHttpRequestPtr& GenericRequest : ActiveRequests)
219   Объявляет — FAppleBackgroundHttpRequestPtr Request = StaticCastSharedPtr<FApplePlatformBackgroundHttpRequest>(GenericRequest);
220   Если (ensureAlwaysMsgf(Request.IsValid(), TEXT("Invalid Request Pointer in ActiveRequests list!")))
222     Если (Request->GetInternalDownloadId() == DownloadId)
224       Вызывает Request->NotifyRequestMetricsExtendedAvailable(MetricsExtended)
225       Завершает вызов без значения
229 Вызывает UE_LOGF(LogBackgroundHttpManager, Warning, "Fail to NotifyRequestMetricsExtendedAvailable - RequestID:%llu | TotalBytesDownloaded:%d | DownloadDuration:%f", DownloadId, MetricsExtended.TotalBytesDownloaded, MetricsExtended.DownloadDuration)
```

<a id="sym-1496842"></a>

## FApplePlatformBackgroundHttpRequest::FApplePlatformBackgroundHttpRequest

Source/Runtime/Online/BackgroundHTTP/Private/IOS/ApplePlatformBackgroundHttpRequest.cpp, строка 12 · function

```
FApplePlatformBackgroundHttpRequest::FApplePlatformBackgroundHttpRequest()
```

AST · строки 12–15

```
13 Инициализирует — : DownloadId(FBackgroundURLSessionHandler::InvalidDownloadId)
14 Пустое тело функции.
```

<a id="sym-1496843"></a>

## FApplePlatformBackgroundHttpRequest::PauseRequest

Source/Runtime/Online/BackgroundHTTP/Private/IOS/ApplePlatformBackgroundHttpRequest.cpp, строка 17 · function

```
void FApplePlatformBackgroundHttpRequest::PauseRequest()
```

Передаёт управление FBackgroundURLSessionHandler::PauseDownload с аргументами DownloadId. Сам вызов записан как отдельная инструкция.

AST · строки 17–20

```
19 Вызывает FBackgroundURLSessionHandler::PauseDownload(DownloadId)
```

<a id="sym-1496844"></a>

## FApplePlatformBackgroundHttpRequest::ResumeRequest

Source/Runtime/Online/BackgroundHTTP/Private/IOS/ApplePlatformBackgroundHttpRequest.cpp, строка 22 · function

```
void FApplePlatformBackgroundHttpRequest::ResumeRequest()
```

Передаёт управление FBackgroundURLSessionHandler::ResumeDownload с аргументами DownloadId. Сам вызов записан как отдельная инструкция.

AST · строки 22–25

```
24 Вызывает FBackgroundURLSessionHandler::ResumeDownload(DownloadId)
```

<a id="sym-1496845"></a>

## FApplePlatformBackgroundHttpRequest::GetDebugText

Source/Runtime/Online/BackgroundHTTP/Private/IOS/ApplePlatformBackgroundHttpRequest.cpp, строка 28 · function

```
void FApplePlatformBackgroundHttpRequest::GetDebugText(TArray<FString> & Output)
```

Передаёт управление FBackgroundURLSessionHandler::GetDownloadDebugText с аргументами DownloadId, Output. Сам вызов записан как отдельная инструкция.

AST · строки 28–31

```
30 Вызывает FBackgroundURLSessionHandler::GetDownloadDebugText(DownloadId, Output)
```

<a id="sym-1496846"></a>

## FApplePlatformBackgroundHttpRequest::UpdateProgress

Source/Runtime/Online/BackgroundHTTP/Private/IOS/ApplePlatformBackgroundHttpRequest.cpp, строка 34 · function

```
void FApplePlatformBackgroundHttpRequest::UpdateProgress()
```

AST · строки 34–98

```
36 Если (DownloadId == FBackgroundURLSessionHandler::InvalidDownloadId)
38   Завершает вызов без значения
41 Объявляет — const uint64 CurrentDownloadedBytes = FBackgroundURLSessionHandler::GetCurrentDownloadedBytes(DownloadId);
42 Объявляет — const uint64 BytesSinceLastReport = CurrentDownloadedBytes > LastReportedDownloadedBytes ? CurrentDownloadedBytes - LastReportedDownloadedBytes : 0;
43 Записывает в LastReportedDownloadedBytes значение CurrentDownloadedBytes
45 Если (BytesSinceLastReport > 0)
47   Вызывает OnProgressUpdated().ExecuteIfBound(SharedThis(this), CurrentDownloadedBytes, BytesSinceLastReport)
50 Объявляет — int32 ResultHTTPCode;
51 Объявляет — FString TemporaryFilePath;
52 Если (FBackgroundURLSessionHandler::IsDownloadFinished(DownloadId, ResultHTTPCode, TemporaryFilePath))
54   Если (!OptionalMetricsInfo.IsSet())
57     Если (MetricsWaitCounter == -1)
59       Записывает в MetricsWaitCounter значение 30
60       Завершает вызов без значения
62     Иначе
64       Операция — MetricsWaitCounter--
65       Если (MetricsWaitCounter == 0)
68         Записывает в MetricsWaitCounter значение -1
69         Вызывает UE_LOGF(LogBackgroundHttpRequest, Error, "OptionalMetricsInfo still missing after waiting for 30 cycles: RequestID:%ls", *GetRequestID())
70         Записывает в OptionalMetricsInfo значение { .TotalBytesDownloaded = 0, .DownloadDuration = 0.0f }
75       Иначе
78         Завершает вызов без значения
82   Иначе
84     Записывает в MetricsWaitCounter значение -1
87   Объявляет — const bool bFileExists = !TemporaryFilePath.IsEmpty() && FPlatformFileManager::Get().GetPlatformFile().FileExists(*TemporaryFilePath);
90   Если (!bFileExists)
92     Записывает в ResultHTTPCode значение EHttpResponseCodes::ServerError
95   Объявляет — FBackgroundHttpResponsePtr Response = FPlatformBackgroundHttp::ConstructBackgroundResponse(ResultHTTPCode, TemporaryFilePath);
96   Вызывает CompleteWithExistingResponseData(Response)
```

<a id="sym-1496847"></a>

## FApplePlatformBackgroundHttpRequest::ResetProgressTracking

Source/Runtime/Online/BackgroundHTTP/Private/IOS/ApplePlatformBackgroundHttpRequest.cpp, строка 100 · function

```
void FApplePlatformBackgroundHttpRequest::ResetProgressTracking()
```

AST · строки 100–104

```
102 Записывает в LastReportedDownloadedBytes значение 0
103 Записывает в MetricsWaitCounter значение -1
```

<a id="sym-1496848"></a>

## FApplePlatformBackgroundHttpRequest::RotateURLList

Source/Runtime/Online/BackgroundHTTP/Private/IOS/ApplePlatformBackgroundHttpRequest.cpp, строка 106 · function

```
void FApplePlatformBackgroundHttpRequest::RotateURLList()
```

AST · строки 106–114

```
108 Если (URLList.Num() > 1)
110   Объявляет — FString First = MoveTemp(URLList[0]);
111   Вызывает URLList.RemoveAt(0, EAllowShrinking::No)
112   Вызывает URLList.Add(MoveTemp(First))
```

<a id="sym-1496849"></a>

## FApplePlatformBackgroundHttpRequest::BackgroundRequestPriorityToNSURLSessionPriority

Source/Runtime/Online/BackgroundHTTP/Private/IOS/ApplePlatformBackgroundHttpRequest.cpp, строка 116 · function

```
float FApplePlatformBackgroundHttpRequest::BackgroundRequestPriorityToNSURLSessionPriority(const EBackgroundHTTPPriority Priority)
```

AST · строки 116–128

```
118 Выбор ветви — switch (Priority)
120   Ветка EBackgroundHTTPPriority::High
121     Возвращает NSURLSessionTaskPriorityHigh
122   Ветка EBackgroundHTTPPriority::Low
123     Возвращает NSURLSessionTaskPriorityLow
124   Ветка EBackgroundHTTPPriority::Normal
125   Ветка default
126     Возвращает NSURLSessionTaskPriorityDefault
```

<a id="sym-1496850"></a>

## FApplePlatformBackgroundHttpResponse::FApplePlatformBackgroundHttpResponse

Source/Runtime/Online/BackgroundHTTP/Private/IOS/ApplePlatformBackgroundHttpResponse.cpp, строка 5 · function

```
FApplePlatformBackgroundHttpResponse::FApplePlatformBackgroundHttpResponse(int32 ResponseCodeIn,const FString & TempContentFilePathIn)
```

AST · строки 5–9

```
7 Записывает в TempContentFilePath значение TempContentFilePathIn
8 Записывает в ResponseCode значение ResponseCodeIn
```

<a id="sym-1496851"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Online/BackgroundHTTP/Private/PlatformWithModularFeature/ModularFeaturePlatformBackgroundHttp.cpp, строка 12 · prototype

```
DEFINE_LOG_CATEGORY(LogBackgroundHttpModularFeature)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1496852"></a>

## FModularFeaturePlatformBackgroundHttp::Initialize

Source/Runtime/Online/BackgroundHTTP/Private/PlatformWithModularFeature/ModularFeaturePlatformBackgroundHttp.cpp, строка 17 · function

```
void FModularFeaturePlatformBackgroundHttp::Initialize()
```

AST · строки 17–29

```
19 Вызывает CacheModularFeature()
21 Если (nullptr != CachedModularFeature)
23   Вызывает CachedModularFeature->Initialize()
25 Иначе
27   Вызывает FGenericPlatformBackgroundHttp::Initialize()
```

<a id="sym-1496853"></a>

## FModularFeaturePlatformBackgroundHttp::Shutdown

Source/Runtime/Online/BackgroundHTTP/Private/PlatformWithModularFeature/ModularFeaturePlatformBackgroundHttp.cpp, строка 31 · function

```
void FModularFeaturePlatformBackgroundHttp::Shutdown()
```

AST · строки 31–41

```
33 Если (nullptr != CachedModularFeature)
35   Вызывает CachedModularFeature->Shutdown()
37 Иначе
39   Вызывает FGenericPlatformBackgroundHttp::Shutdown()
```

<a id="sym-1496854"></a>

## FModularFeaturePlatformBackgroundHttp::CreatePlatformBackgroundHttpManager

Source/Runtime/Online/BackgroundHTTP/Private/PlatformWithModularFeature/ModularFeaturePlatformBackgroundHttp.cpp, строка 43 · function

```
FBackgroundHttpManagerPtr FModularFeaturePlatformBackgroundHttp::CreatePlatformBackgroundHttpManager()
```

AST · строки 43–55

```
45 Вызывает CacheModularFeature()
47 Если (nullptr != CachedModularFeature)
49   Возвращает CachedModularFeature->CreatePlatformBackgroundHttpManager()
51 Иначе
53   Возвращает FGenericPlatformBackgroundHttp::CreatePlatformBackgroundHttpManager()
```

<a id="sym-1496855"></a>

## FModularFeaturePlatformBackgroundHttp::ConstructBackgroundRequest

Source/Runtime/Online/BackgroundHTTP/Private/PlatformWithModularFeature/ModularFeaturePlatformBackgroundHttp.cpp, строка 57 · function

```
FBackgroundHttpRequestPtr FModularFeaturePlatformBackgroundHttp::ConstructBackgroundRequest()
```

AST · строки 57–69

```
59 Вызывает CacheModularFeature()
61 Если (nullptr != CachedModularFeature)
63   Возвращает CachedModularFeature->ConstructBackgroundRequest()
65 Иначе
67   Возвращает FGenericPlatformBackgroundHttp::ConstructBackgroundRequest()
```

<a id="sym-1496856"></a>

## FModularFeaturePlatformBackgroundHttp::ConstructBackgroundResponse

Source/Runtime/Online/BackgroundHTTP/Private/PlatformWithModularFeature/ModularFeaturePlatformBackgroundHttp.cpp, строка 71 · function

```
FBackgroundHttpResponsePtr FModularFeaturePlatformBackgroundHttp::ConstructBackgroundResponse(int32 ResponseCode,const FString & TempFilePath)
```

AST · строки 71–83

```
73 Вызывает CacheModularFeature()
75 Если (nullptr != CachedModularFeature)
77   Возвращает CachedModularFeature->ConstructBackgroundResponse(ResponseCode, TempFilePath)
79 Иначе
81   Возвращает FGenericPlatformBackgroundHttp::ConstructBackgroundResponse(ResponseCode, TempFilePath)
```

<a id="sym-1496857"></a>

## FModularFeaturePlatformBackgroundHttp::GetModularFeatureName

Source/Runtime/Online/BackgroundHTTP/Private/PlatformWithModularFeature/ModularFeaturePlatformBackgroundHttp.cpp, строка 85 · function

```
FName FModularFeaturePlatformBackgroundHttp::GetModularFeatureName()
```

AST · строки 85–89

```
87 Объявляет — static FName ModularFeatureName = FName("BackgroundHttpModularFeature");
88 Возвращает ModularFeatureName
```

<a id="sym-1496858"></a>

## FModularFeaturePlatformBackgroundHttp::CacheModularFeature

Source/Runtime/Online/BackgroundHTTP/Private/PlatformWithModularFeature/ModularFeaturePlatformBackgroundHttp.cpp, строка 91 · function

```
void FModularFeaturePlatformBackgroundHttp::CacheModularFeature()
```

AST · строки 91–159

```
93 Если (!bHasCheckedForModularFeature)
95   Записывает в bHasCheckedForModularFeature значение true
97   Объявляет — FString CommandLineOverrideName;
98   Объявляет — const bool bDidCommandLineOverride = FParse::Value(FCommandLine::Get(), TEXT("-BackgroundHttpModularFeatureNameOverride="), CommandLineOverrideName);
101   Объявляет — FString ModuleName;
102   Если (bDidCommandLineOverride)
104     Записывает в ModuleName значение CommandLineOverrideName
106   Иначе
106     Если (!GEngineIni.IsEmpty())
108       Вызывает GConfig->GetString(TEXT("BackgroundHttp"), TEXT("PlatformModularFeatureName"), ModuleName, GEngineIni)
110   Ветка препроцессора — #if PLATFORM_ANDROID
111     Объявляет — const FString* BackgroundModuleConfigVar = FAndroidMisc::GetConfigRulesVariable(TEXT("BackgroundHttpModularFeatureNameOverride"));
112     Если (BackgroundModuleConfigVar)
114       Если (BackgroundModuleConfigVar->Equals("null", ESearchCase::IgnoreCase))
116         Вызывает ModuleName.Empty()
118       Иначе
120         Записывает в ModuleName значение *BackgroundModuleConfigVar
126   Если (ModuleName.IsEmpty())
129     Записывает в CachedModularFeature значение nullptr
130     Вызывает UE_LOGF(LogBackgroundHttpModularFeature, Display, "BackgroundHttpModularFeature module not set, falling back to generic implementation.")
131     Завершает вызов без значения
134   Объявляет — FModuleManager& ModuleManager = FModuleManager::Get();
135   Объявляет — const bool bDesiredModuleExists = ModuleName.IsEmpty() ? false : ModuleManager.ModuleExists(*ModuleName);
136   Если (bDesiredModuleExists)
138     Если (false == ModuleManager.IsModuleLoaded(*ModuleName))
140       Вызывает ModuleManager.LoadModule(*ModuleName)
143     Если (IModularFeatures::Get().IsModularFeatureAvailable(GetModularFeatureName()))
145       Записывает в CachedModularFeature значение &(IModularFeatures::Get().GetModularFeature<IBackgroundHttpModularFeature>(GetModularFeatureName()))
146       Вызывает UE_LOGF(LogBackgroundHttpModularFeature, Display, "Using BackgroundHTTPModularFeature module: %ls for ModularFeatureName: %ls", *CachedModularFeature->GetDebugModuleName(), *(GetModularFeatureName().ToString()))
148     Иначе
150       Вызывает UE_LOGF(LogBackgroundHttpModularFeature, Display, "Module %ls exists but is not available/registered for ModularFeatureName: %ls", *ModuleName, *(GetModularFeatureName().ToString()))
154   Если (nullptr == CachedModularFeature)
156     Вызывает UE_LOGF(LogBackgroundHttpModularFeature, Display, "Using Generic Implementation as ModularFeature: %ls is not registered or available", *(GetModularFeatureName().ToString()))
```

<a id="sym-1496859"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Online/BackgroundHTTP/Public/BackgroundHttp.h, строка 13 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogBackgroundHttp,Display,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1496860"></a>

## FBackgroundHttpManagerImpl::FBackgroundHttpManagerImpl

Source/Runtime/Online/BackgroundHTTP/Public/BackgroundHttpManagerImpl.h, строка 29 · prototype

```
FBackgroundHttpManagerImpl::FBackgroundHttpManagerImpl()
```

[Разбор связанной реализации](symbols-1497.md#sym-1496734)

<a id="sym-1496861"></a>

## FBackgroundHttpManagerImpl::~FBackgroundHttpManagerImpl

Source/Runtime/Online/BackgroundHTTP/Public/BackgroundHttpManagerImpl.h, строка 30 · prototype

```
FBackgroundHttpManagerImpl::~FBackgroundHttpManagerImpl()
```

[Разбор связанной реализации](symbols-1497.md#sym-1496735)

<a id="sym-1496862"></a>

## FBackgroundHttpManagerImpl::AddRequest

Source/Runtime/Online/BackgroundHTTP/Public/BackgroundHttpManagerImpl.h, строка 32 · prototype

```
void FBackgroundHttpManagerImpl::AddRequest(const FBackgroundHttpRequestPtr Request)
```

[Разбор связанной реализации](symbols-1497.md#sym-1496747)

<a id="sym-1496863"></a>

## FBackgroundHttpManagerImpl::RemoveRequest

Source/Runtime/Online/BackgroundHTTP/Public/BackgroundHttpManagerImpl.h, строка 33 · prototype

```
void FBackgroundHttpManagerImpl::RemoveRequest(const FBackgroundHttpRequestPtr Request)
```

[Разбор связанной реализации](symbols-1497.md#sym-1496748)

<a id="sym-1496864"></a>

## FBackgroundHttpManagerImpl::Initialize

Source/Runtime/Online/BackgroundHTTP/Public/BackgroundHttpManagerImpl.h, строка 35 · prototype

```
void FBackgroundHttpManagerImpl::Initialize(bool bClearPreExistingRequestsAtStartup)
```

[Разбор связанной реализации](symbols-1497.md#sym-1496736)

<a id="sym-1496865"></a>

## FBackgroundHttpManagerImpl::Shutdown

Source/Runtime/Online/BackgroundHTTP/Public/BackgroundHttpManagerImpl.h, строка 36 · prototype

```
void FBackgroundHttpManagerImpl::Shutdown()
```

[Разбор связанной реализации](symbols-1497.md#sym-1496737)

<a id="sym-1496866"></a>

## FBackgroundHttpManagerImpl::DeleteAllTemporaryFiles

Source/Runtime/Online/BackgroundHTTP/Public/BackgroundHttpManagerImpl.h, строка 38 · prototype

```
void FBackgroundHttpManagerImpl::DeleteAllTemporaryFiles()
```

[Разбор связанной реализации](symbols-1497.md#sym-1496744)

<a id="sym-1496867"></a>

## FBackgroundHttpManagerImpl::GetMaxActiveDownloads

Source/Runtime/Online/BackgroundHTTP/Public/BackgroundHttpManagerImpl.h, строка 40 · prototype

```
int FBackgroundHttpManagerImpl::GetMaxActiveDownloads() const
```

[Разбор связанной реализации](symbols-1497.md#sym-1496745)

<a id="sym-1496868"></a>

## FBackgroundHttpManagerImpl::SetMaxActiveDownloads

Source/Runtime/Online/BackgroundHTTP/Public/BackgroundHttpManagerImpl.h, строка 41 · prototype

```
void FBackgroundHttpManagerImpl::SetMaxActiveDownloads(int MaxActiveDownloads)
```

[Разбор связанной реализации](symbols-1497.md#sym-1496746)

<a id="sym-1496869"></a>

## FBackgroundHttpManagerImpl::GetTempFileLocationForURL

Source/Runtime/Online/BackgroundHTTP/Public/BackgroundHttpManagerImpl.h, строка 44 · prototype

```
FString FBackgroundHttpManagerImpl::GetTempFileLocationForURL(const FString & URL,const FString & RequestID)
```

[Разбор связанной реализации](symbols-1497.md#sym-1496756)

<a id="sym-1496870"></a>

## FBackgroundHttpManagerImpl::CleanUpDataAfterCompletingRequest

Source/Runtime/Online/BackgroundHTTP/Public/BackgroundHttpManagerImpl.h, строка 46 · prototype

```
void FBackgroundHttpManagerImpl::CleanUpDataAfterCompletingRequest(const FBackgroundHttpRequestPtr Request)
```

[Разбор связанной реализации](symbols-1497.md#sym-1496749)

<a id="sym-1496871"></a>

## FBackgroundHttpManagerImpl::SetCellularPreference

Source/Runtime/Online/BackgroundHTTP/Public/BackgroundHttpManagerImpl.h, строка 48 · prototype

```
void FBackgroundHttpManagerImpl::SetCellularPreference(int32 Value)
```

[Разбор связанной реализации](symbols-1497.md#sym-1496750)

<a id="sym-1496872"></a>

## FBackgroundHttpManagerImpl::SetLimitedDataPreference

Source/Runtime/Online/BackgroundHTTP/Public/BackgroundHttpManagerImpl.h, строка 49 · prototype

```
void FBackgroundHttpManagerImpl::SetLimitedDataPreference(int32 Value)
```

[Разбор связанной реализации](symbols-1497.md#sym-1496751)

<a id="sym-1496873"></a>

## FBackgroundHttpManagerImpl::Tick

Source/Runtime/Online/BackgroundHTTP/Public/BackgroundHttpManagerImpl.h, строка 52 · prototype

```
bool FBackgroundHttpManagerImpl::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-1497.md#sym-1496754)

Комментарий исходника

```
FTSTickerObjectBase implementation
```

<a id="sym-1496874"></a>

## FBackgroundHttpManagerImpl::AssociateWithAnyExistingRequest

Source/Runtime/Online/BackgroundHTTP/Public/BackgroundHttpManagerImpl.h, строка 55 · prototype

```
bool FBackgroundHttpManagerImpl::AssociateWithAnyExistingRequest(const FBackgroundHttpRequestPtr Request)
```

[Разбор связанной реализации](symbols-1497.md#sym-1496752)

<a id="sym-1496875"></a>

## FBackgroundHttpManagerImpl::CheckForExistingCompletedDownload

Source/Runtime/Online/BackgroundHTTP/Public/BackgroundHttpManagerImpl.h, строка 57 · prototype

```
bool FBackgroundHttpManagerImpl::CheckForExistingCompletedDownload(const FBackgroundHttpRequestPtr Request,FString & ExistingFilePathOut,int64 & ExistingFileSizeOut)
```

[Разбор связанной реализации](symbols-1497.md#sym-1496753)

<a id="sym-1496876"></a>

## FBackgroundHttpManagerImpl::ActivatePendingRequests

Source/Runtime/Online/BackgroundHTTP/Public/BackgroundHttpManagerImpl.h, строка 58 · prototype

```
void FBackgroundHttpManagerImpl::ActivatePendingRequests()
```

[Разбор связанной реализации](symbols-1497.md#sym-1496755)

<a id="sym-1496877"></a>

## FBackgroundHttpManagerImpl::DeleteStaleTempFiles

Source/Runtime/Online/BackgroundHTTP/Public/BackgroundHttpManagerImpl.h, строка 61 · prototype

```
void FBackgroundHttpManagerImpl::DeleteStaleTempFiles()
```

[Разбор связанной реализации](symbols-1497.md#sym-1496738)

Комментарий исходника

```
Different from DeleteAllTemporaryFiles as this doesn't delete all files but rather cleans up specific bad files that have gone stale
```

<a id="sym-1496878"></a>

## FBackgroundHttpManagerImpl::GatherAllTempFilenames

Source/Runtime/Online/BackgroundHTTP/Public/BackgroundHttpManagerImpl.h, строка 64 · prototype

```
void FBackgroundHttpManagerImpl::GatherAllTempFilenames(TArray<FString> & OutAllTempFilenames,bool bOutputAsFullPaths=false) const
```

[Разбор связанной реализации](symbols-1497.md#sym-1496742)

Комментарий исходника

```
Gets a list of full filenames for all temp files.
```

<a id="sym-1496879"></a>

## FBackgroundHttpManagerImpl::ConvertAllTempFilenamesToFullPaths

Source/Runtime/Online/BackgroundHTTP/Public/BackgroundHttpManagerImpl.h, строка 67 · prototype

```
void FBackgroundHttpManagerImpl::ConvertAllTempFilenamesToFullPaths(TArray<FString> & OutFilenamesAsFullPaths,const TArray<FString> & FilenamesToConvertToFullPaths) const
```

[Разбор связанной реализации](symbols-1497.md#sym-1496743)

Комментарий исходника

```
Helper function that converts the supplied list of Temp folder filenames to a list that is always all full paths.
```

<a id="sym-1496880"></a>

## FBackgroundHttpManagerImpl::GatherTempFilesOlderThen

Source/Runtime/Online/BackgroundHTTP/Public/BackgroundHttpManagerImpl.h, строка 72 · prototype

```
void FBackgroundHttpManagerImpl::GatherTempFilesOlderThen(TArray<FString> & OutTimedOutTempFilenames,double SecondsToConsiderOld,TArray<FString> * OptionalFileList=nullptr) const
```

[Разбор связанной реализации](symbols-1497.md#sym-1496739)

Комментарий исходника

```
Gather a list of any temp files that have timed out of our BackgroundHTTP settings.
SecondsToConsiderOld should be a double representing how many seconds old a temp file needs to be to be returned by this function
If OptionalFileListToCheck is empty will check all temp files in the backgroundhttp temp file folder. If supplied only the given file paths are checked
```

<a id="sym-1496881"></a>

## FBackgroundHttpManagerImpl::GatherTempFilesWithoutURLMappings

Source/Runtime/Online/BackgroundHTTP/Public/BackgroundHttpManagerImpl.h, строка 76 · prototype

```
void FBackgroundHttpManagerImpl::GatherTempFilesWithoutURLMappings(TArray<FString> & OutTempFilesMissingURLMappings,TArray<FString> * OptionalFileList=nullptr) const
```

[Разбор связанной реализации](symbols-1497.md#sym-1496740)

Комментарий исходника

```
Gather a list of any temp files that have no corresponding URL Mapping entry
If OptionalFileListToCheck is empty will check all temp files in the backgroundhttp temp file folder. If supplied only the given file paths are checked
```

<a id="sym-1496882"></a>

## FBackgroundHttpManagerImpl::GetFileHashHelper

Source/Runtime/Online/BackgroundHTTP/Public/BackgroundHttpManagerImpl.h, строка 79 · function

```
BackgroundHttpFileHashHelperRef FBackgroundHttpManagerImpl::GetFileHashHelper()
```

AST · строки 79–79

```
79 Возвращает FileHashHelper
```

<a id="sym-1496883"></a>

## FBackgroundHttpManagerImpl::GetFileHashHelper

Source/Runtime/Online/BackgroundHTTP/Public/BackgroundHttpManagerImpl.h, строка 80 · function

```
const BackgroundHttpFileHashHelperRef FBackgroundHttpManagerImpl::GetFileHashHelper() const
```

AST · строки 80–80

```
80 Возвращает FileHashHelper
```

<a id="sym-1496884"></a>

## FBackgroundHttpManagerImpl::DeleteAllTemporaryFiles

Source/Runtime/Online/BackgroundHTTP/Public/BackgroundHttpManagerImpl.h, строка 83 · prototype

```
int FBackgroundHttpManagerImpl::DeleteAllTemporaryFiles(bool Recursively,const TCHAR * FileExtension)
```

[Разбор связанной реализации](symbols-1497.md#sym-1496741)

Комментарий исходника

```
Returns number of deleted files
```

<a id="sym-1496885"></a>

## FBackgroundHttpModule::Get

Source/Runtime/Online/BackgroundHTTP/Public/BackgroundHttpModule.h, строка 25 · prototype

```
FBackgroundHttpModule & FBackgroundHttpModule::Get()
```

[Разбор связанной реализации](symbols-1497.md#sym-1496760)

Комментарий исходника

```
Singleton-like access to this module's interface.  This is just for convenience!
Beware of calling this during the shutdown phase, though.  Your module might have been unloaded already.

@return Returns singleton instance, loading the module on demand if needed
```

<a id="sym-1496886"></a>

## FBackgroundHttpModule::CreateBackgroundRequest

Source/Runtime/Online/BackgroundHTTP/Public/BackgroundHttpModule.h, строка 32 · prototype

```
FBackgroundHttpRequestPtr FBackgroundHttpModule::CreateBackgroundRequest()
```

[Разбор связанной реализации](symbols-1497.md#sym-1496761)

Комментарий исходника

```
Creates a BackgroundRequest through the appropriate platform-layer.

@return SharedRef to the new BackgroundRequest.
```

<a id="sym-1496887"></a>

## FBackgroundHttpModule::GetBackgroundHttpManager

Source/Runtime/Online/BackgroundHTTP/Public/BackgroundHttpModule.h, строка 39 · prototype

```
FBackgroundHttpManagerPtr FBackgroundHttpModule::GetBackgroundHttpManager()
```

[Разбор связанной реализации](symbols-1497.md#sym-1496762)

Комментарий исходника

```
Gets the current BackgroundHttpManager from the appropriate platform layer.

@return SharedPtr to the BackgroundHttpManager.
```

<a id="sym-1496888"></a>

## FBackgroundHttpModule::ClearPreExistingRequestsAtStartup

Source/Runtime/Online/BackgroundHTTP/Public/BackgroundHttpModule.h, строка 46 · prototype

```
void FBackgroundHttpModule::ClearPreExistingRequestsAtStartup(bool bEnable)
```

[Разбор связанной реализации](symbols-1497.md#sym-1496763)

Комментарий исходника

```
Sets whether or not the background downloader's temporary files are to be
wiped clean at startup. Can only be set before the first call to
GetBackgroundHttpManager().
```

<a id="sym-1496889"></a>

## FBackgroundHttpModule::StartupModule

Source/Runtime/Online/BackgroundHTTP/Public/BackgroundHttpModule.h, строка 53 · prototype

```
void FBackgroundHttpModule::StartupModule()
```

[Разбор связанной реализации](symbols-1497.md#sym-1496758)

Комментарий исходника

```
Called when Background Http module is loaded
```

<a id="sym-1496890"></a>

## FBackgroundHttpModule::ShutdownModule

Source/Runtime/Online/BackgroundHTTP/Public/BackgroundHttpModule.h, строка 58 · prototype

```
void FBackgroundHttpModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-1497.md#sym-1496759)

Комментарий исходника

```
Called when Background Http module is unloaded
```

<a id="sym-1496891"></a>

## FBackgroundHttpNotificationObject::FBackgroundHttpNotificationObject

Source/Runtime/Online/BackgroundHTTP/Public/BackgroundHttpNotificationObject.h, строка 16 · prototype

```
FBackgroundHttpNotificationObject::FBackgroundHttpNotificationObject(FText InNotificationTitle,FText InNotificationBody,FText InNotificationAction,const FString & InNotificationActivationString,bool InNotifyOnlyOnFullSuccess)
```

[Разбор связанной реализации](symbols-1497.md#sym-1496764)

<a id="sym-1496892"></a>

## FBackgroundHttpNotificationObject::FBackgroundHttpNotificationObject

Source/Runtime/Online/BackgroundHTTP/Public/BackgroundHttpNotificationObject.h, строка 17 · prototype

```
FBackgroundHttpNotificationObject::FBackgroundHttpNotificationObject(FText InNotificationTitle,FText InNotificationBody,FText InNotificationAction,const FString & InNotificationActivationString,bool InNotifyOnlyOnFullSuccess,bool bOnlySendNotificationInBackground,int32 InIdOverride,bool bUnused=false)
```

[Разбор связанной реализации](symbols-1497.md#sym-1496765)

<a id="sym-1496893"></a>

## FBackgroundHttpNotificationObject::~FBackgroundHttpNotificationObject

Source/Runtime/Online/BackgroundHTTP/Public/BackgroundHttpNotificationObject.h, строка 18 · prototype

```
FBackgroundHttpNotificationObject::~FBackgroundHttpNotificationObject()
```

[Разбор связанной реализации](symbols-1497.md#sym-1496768)

<a id="sym-1496894"></a>

## FBackgroundHttpNotificationObject::NotifyOfDownloadResult

Source/Runtime/Online/BackgroundHTTP/Public/BackgroundHttpNotificationObject.h, строка 20 · prototype

```
void FBackgroundHttpNotificationObject::NotifyOfDownloadResult(bool bWasSuccess)
```

[Разбор связанной реализации](symbols-1497.md#sym-1496769)

<a id="sym-1496895"></a>

## FBackgroundHttpNotificationObject::OnApp_EnteringBackground

Source/Runtime/Online/BackgroundHTTP/Public/BackgroundHttpNotificationObject.h, строка 23 · prototype

```
void FBackgroundHttpNotificationObject::OnApp_EnteringBackground()
```

[Разбор связанной реализации](symbols-1497.md#sym-1496767)

<a id="sym-1496896"></a>

## FBackgroundHttpNotificationObject::OnApp_EnteringForeground

Source/Runtime/Online/BackgroundHTTP/Public/BackgroundHttpNotificationObject.h, строка 24 · prototype

```
void FBackgroundHttpNotificationObject::OnApp_EnteringForeground()
```

[Разбор связанной реализации](symbols-1497.md#sym-1496766)

<a id="sym-1496897"></a>

## FBackgroundHttpNotificationObject::FBackgroundHttpNotificationObject

Source/Runtime/Online/BackgroundHTTP/Public/BackgroundHttpNotificationObject.h, строка 46 · function

```
FBackgroundHttpNotificationObject::FBackgroundHttpNotificationObject()
```

AST · строки 46–46

```
46 Пустое тело функции.
```

<a id="sym-1496898"></a>

## FBackgroundHttpRequestImpl::FBackgroundHttpRequestImpl

Source/Runtime/Online/BackgroundHTTP/Public/BackgroundHttpRequestImpl.h, строка 29 · prototype

```
FBackgroundHttpRequestImpl::FBackgroundHttpRequestImpl()
```

[Разбор связанной реализации](symbols-1497.md#sym-1496771)

<a id="sym-1496899"></a>

## FBackgroundHttpRequestImpl::~FBackgroundHttpRequestImpl

Source/Runtime/Online/BackgroundHTTP/Public/BackgroundHttpRequestImpl.h, строка 30 · prototype

```
FBackgroundHttpRequestImpl::~FBackgroundHttpRequestImpl()
```

Явное объявление · строки 30–30

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1496900"></a>

## FBackgroundHttpRequestImpl::OnBackgroundDownloadComplete

Source/Runtime/Online/BackgroundHTTP/Public/BackgroundHttpRequestImpl.h, строка 33 · prototype

```
void FBackgroundHttpRequestImpl::OnBackgroundDownloadComplete()
```

[Разбор связанной реализации](symbols-1497.md#sym-1496777)

Комментарий исходника

```
This should be called from the platform level when a BG download finishes.
```

<a id="sym-1496901"></a>

## FBackgroundHttpRequestImpl::ProcessRequest

Source/Runtime/Online/BackgroundHTTP/Public/BackgroundHttpRequestImpl.h, строка 36 · prototype

```
bool FBackgroundHttpRequestImpl::ProcessRequest()
```

[Разбор связанной реализации](symbols-1497.md#sym-1496772)

Комментарий исходника

```
IBackgroundHttpRequest
```

<a id="sym-1496902"></a>

## FBackgroundHttpRequestImpl::CancelRequest

Source/Runtime/Online/BackgroundHTTP/Public/BackgroundHttpRequestImpl.h, строка 37 · prototype

```
void FBackgroundHttpRequestImpl::CancelRequest()
```

[Разбор связанной реализации](symbols-1497.md#sym-1496773)

<a id="sym-1496903"></a>

## FBackgroundHttpRequestImpl::RequeueRequest

Source/Runtime/Online/BackgroundHTTP/Public/BackgroundHttpRequestImpl.h, строка 38 · prototype

```
void FBackgroundHttpRequestImpl::RequeueRequest()
```

[Разбор связанной реализации](symbols-1497.md#sym-1496774)

<a id="sym-1496904"></a>

## FBackgroundHttpRequestImpl::PauseRequest

Source/Runtime/Online/BackgroundHTTP/Public/BackgroundHttpRequestImpl.h, строка 39 · prototype

```
void FBackgroundHttpRequestImpl::PauseRequest()
```

[Разбор связанной реализации](symbols-1497.md#sym-1496775)

<a id="sym-1496905"></a>

## FBackgroundHttpRequestImpl::ResumeRequest

Source/Runtime/Online/BackgroundHTTP/Public/BackgroundHttpRequestImpl.h, строка 40 · prototype

```
void FBackgroundHttpRequestImpl::ResumeRequest()
```

[Разбор связанной реализации](symbols-1497.md#sym-1496776)

<a id="sym-1496906"></a>

## FBackgroundHttpRequestImpl::SetURLAsList

Source/Runtime/Online/BackgroundHTTP/Public/BackgroundHttpRequestImpl.h, строка 41 · prototype

```
void FBackgroundHttpRequestImpl::SetURLAsList(const TArray<FString> & URLs,int NumRetriesToAttempt)
```

[Разбор связанной реализации](symbols-1497.md#sym-1496784)

<a id="sym-1496907"></a>

## FBackgroundHttpRequestImpl::GetURLList

Source/Runtime/Online/BackgroundHTTP/Public/BackgroundHttpRequestImpl.h, строка 42 · prototype

```
const TArray<FString> & FBackgroundHttpRequestImpl::GetURLList() const
```

[Разбор связанной реализации](symbols-1497.md#sym-1496785)

<a id="sym-1496908"></a>

## FBackgroundHttpRequestImpl::SetExpectedResultSize

Source/Runtime/Online/BackgroundHTTP/Public/BackgroundHttpRequestImpl.h, строка 43 · prototype

```
void FBackgroundHttpRequestImpl::SetExpectedResultSize(const uint64 ExpectedSize)
```

[Разбор связанной реализации](symbols-1497.md#sym-1496786)

<a id="sym-1496909"></a>

## FBackgroundHttpRequestImpl::GetExpectedResultSize

Source/Runtime/Online/BackgroundHTTP/Public/BackgroundHttpRequestImpl.h, строка 44 · prototype

```
uint64 FBackgroundHttpRequestImpl::GetExpectedResultSize() const
```

[Разбор связанной реализации](symbols-1497.md#sym-1496787)

<a id="sym-1496910"></a>

## FBackgroundHttpRequestImpl::SetCompleteNotification

Source/Runtime/Online/BackgroundHTTP/Public/BackgroundHttpRequestImpl.h, строка 45 · prototype

```
void FBackgroundHttpRequestImpl::SetCompleteNotification(FBackgroundHttpNotificationObjectPtr DownloadCompleteNotificationObjectIn)
```

[Разбор связанной реализации](symbols-1497.md#sym-1496788)

<a id="sym-1496911"></a>

## FBackgroundHttpRequestImpl::CompleteWithExistingResponseData

Source/Runtime/Online/BackgroundHTTP/Public/BackgroundHttpRequestImpl.h, строка 46 · prototype

```
void FBackgroundHttpRequestImpl::CompleteWithExistingResponseData(FBackgroundHttpResponsePtr BackgroundResponse)
```

[Разбор связанной реализации](symbols-1497.md#sym-1496789)

<a id="sym-1496912"></a>

## FBackgroundHttpRequestImpl::OnProcessRequestComplete

Source/Runtime/Online/BackgroundHTTP/Public/BackgroundHttpRequestImpl.h, строка 47 · prototype

```
FBackgroundHttpRequestCompleteDelegate & FBackgroundHttpRequestImpl::OnProcessRequestComplete()
```

[Разбор связанной реализации](symbols-1497.md#sym-1496790)

<a id="sym-1496913"></a>

## FBackgroundHttpRequestImpl::OnProgressUpdated

Source/Runtime/Online/BackgroundHTTP/Public/BackgroundHttpRequestImpl.h, строка 48 · prototype

```
FBackgroundHttpProgressUpdateDelegate & FBackgroundHttpRequestImpl::OnProgressUpdated()
```

[Разбор связанной реализации](symbols-1497.md#sym-1496791)

<a id="sym-1496914"></a>

## FBackgroundHttpRequestImpl::OnRequestMetrics

Source/Runtime/Online/BackgroundHTTP/Public/BackgroundHttpRequestImpl.h, строка 50 · prototype

```
FBackgroundHttpRequestMetricsDelegate & FBackgroundHttpRequestImpl::OnRequestMetrics()
```

[Разбор связанной реализации](symbols-1497.md#sym-1496792)

<a id="sym-1496915"></a>

## FBackgroundHttpRequestImpl::OnRequestMetricsExtended

Source/Runtime/Online/BackgroundHTTP/Public/BackgroundHttpRequestImpl.h, строка 51 · prototype

```
FBackgroundHttpRequestMetricsExtendedDelegate & FBackgroundHttpRequestImpl::OnRequestMetricsExtended()
```

[Разбор связанной реализации](symbols-1497.md#sym-1496793)

<a id="sym-1496916"></a>

## FBackgroundHttpRequestImpl::GetResponse

Source/Runtime/Online/BackgroundHTTP/Public/BackgroundHttpRequestImpl.h, строка 52 · prototype

```
const FBackgroundHttpResponsePtr FBackgroundHttpRequestImpl::GetResponse() const
```

[Разбор связанной реализации](symbols-1497.md#sym-1496794)

<a id="sym-1496917"></a>

## FBackgroundHttpRequestImpl::GetRequestID

Source/Runtime/Online/BackgroundHTTP/Public/BackgroundHttpRequestImpl.h, строка 53 · prototype

```
const FString & FBackgroundHttpRequestImpl::GetRequestID() const
```

[Разбор связанной реализации](symbols-1497.md#sym-1496795)

<a id="sym-1496918"></a>

## FBackgroundHttpRequestImpl::SetRequestID

Source/Runtime/Online/BackgroundHTTP/Public/BackgroundHttpRequestImpl.h, строка 54 · prototype

```
void FBackgroundHttpRequestImpl::SetRequestID(const FString & NewRequestID)
```

[Разбор связанной реализации](symbols-1497.md#sym-1496796)

<a id="sym-1496919"></a>

## FBackgroundHttpRequestImpl::HandleDelayedProcess

Source/Runtime/Online/BackgroundHTTP/Public/BackgroundHttpRequestImpl.h, строка 55 · prototype

```
bool FBackgroundHttpRequestImpl::HandleDelayedProcess()
```

[Разбор связанной реализации](symbols-1497.md#sym-1496797)

<a id="sym-1496920"></a>

## FBackgroundHttpRequestImpl::GetRequestPriority

Source/Runtime/Online/BackgroundHTTP/Public/BackgroundHttpRequestImpl.h, строка 56 · prototype

```
EBackgroundHTTPPriority FBackgroundHttpRequestImpl::GetRequestPriority() const
```

[Разбор связанной реализации](symbols-1497.md#sym-1496798)

<a id="sym-1496921"></a>

## FBackgroundHttpRequestImpl::SetRequestPriority

Source/Runtime/Online/BackgroundHTTP/Public/BackgroundHttpRequestImpl.h, строка 57 · prototype

```
void FBackgroundHttpRequestImpl::SetRequestPriority(EBackgroundHTTPPriority NewPriority)
```

[Разбор связанной реализации](symbols-1497.md#sym-1496799)

<a id="sym-1496922"></a>

## FBackgroundHttpRequestImpl::HasSeenOutOfDiskSpaceError

Source/Runtime/Online/BackgroundHTTP/Public/BackgroundHttpRequestImpl.h, строка 58 · function

```
bool FBackgroundHttpRequestImpl::HasSeenOutOfDiskSpaceError() const
```

AST · строки 58–58

```
58 Возвращает bHasSeenOutOfDiskSpaceError
```

<a id="sym-1496923"></a>

## FBackgroundHttpRequestImpl::NotifyNotificationObjectOfComplete

Source/Runtime/Online/BackgroundHTTP/Public/BackgroundHttpRequestImpl.h, строка 61 · prototype

```
void FBackgroundHttpRequestImpl::NotifyNotificationObjectOfComplete(const bool bWasSuccess)
```

[Разбор связанной реализации](symbols-1497.md#sym-1496778)

<a id="sym-1496924"></a>

## FBackgroundHttpRequestImpl::NotifyNotificationObjectOfComplete

Source/Runtime/Online/BackgroundHTTP/Public/BackgroundHttpRequestImpl.h, строка 62 · prototype

```
void FBackgroundHttpRequestImpl::NotifyNotificationObjectOfComplete(EBackgroundHttpRequestCompletionResult Result)
```

[Разбор связанной реализации](symbols-1497.md#sym-1496779)

<a id="sym-1496925"></a>

## FBackgroundHttpRequestImpl::NotifyRequestMetricsAvailable

Source/Runtime/Online/BackgroundHTTP/Public/BackgroundHttpRequestImpl.h, строка 65 · prototype

```
void FBackgroundHttpRequestImpl::NotifyRequestMetricsAvailable(const int32 TotalBytesDownloaded,const float DownloadDuration)
```

[Разбор связанной реализации](symbols-1497.md#sym-1496781)

<a id="sym-1496926"></a>

## FBackgroundHttpRequestImpl::NotifyRequestMetricsExtendedAvailable

Source/Runtime/Online/BackgroundHTTP/Public/BackgroundHttpRequestImpl.h, строка 66 · prototype

```
void FBackgroundHttpRequestImpl::NotifyRequestMetricsExtendedAvailable(const FBackgroundHttpRequestMetricsExtended ExtendedMetrics)
```

[Разбор связанной реализации](symbols-1497.md#sym-1496783)

<a id="sym-1496927"></a>

## FBackgroundHttpRequestImpl::SetMetrics

Source/Runtime/Online/BackgroundHTTP/Public/BackgroundHttpRequestImpl.h, строка 69 · prototype

```
void FBackgroundHttpRequestImpl::SetMetrics(const int32 TotalBytesDownloaded,const float DownloadDuration)
```

[Разбор связанной реализации](symbols-1497.md#sym-1496780)

<a id="sym-1496928"></a>

## FBackgroundHttpRequestImpl::SetMetricsExtended

Source/Runtime/Online/BackgroundHTTP/Public/BackgroundHttpRequestImpl.h, строка 70 · prototype

```
void FBackgroundHttpRequestImpl::SetMetricsExtended(const FBackgroundHttpRequestMetricsExtended ExtendedMetrics)
```

[Разбор связанной реализации](symbols-1497.md#sym-1496782)

<a id="sym-1496929"></a>

## FBackgroundHttpResponseImpl::FBackgroundHttpResponseImpl

Source/Runtime/Online/BackgroundHTTP/Public/BackgroundHttpResponseImpl.h, строка 16 · prototype

```
FBackgroundHttpResponseImpl::FBackgroundHttpResponseImpl()
```

[Разбор связанной реализации](symbols-1497.md#sym-1496800)

<a id="sym-1496930"></a>

## FBackgroundHttpResponseImpl::FBackgroundHttpResponseImpl

Source/Runtime/Online/BackgroundHTTP/Public/BackgroundHttpResponseImpl.h, строка 17 · prototype

```
FBackgroundHttpResponseImpl::FBackgroundHttpResponseImpl(FString InTempContentFilePath,int32 InResponseCode)
```

[Разбор связанной реализации](symbols-1497.md#sym-1496801)

<a id="sym-1496931"></a>

## FBackgroundHttpResponseImpl::~FBackgroundHttpResponseImpl

Source/Runtime/Online/BackgroundHTTP/Public/BackgroundHttpResponseImpl.h, строка 18 · prototype

```
FBackgroundHttpResponseImpl::~FBackgroundHttpResponseImpl()
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1496932"></a>

## FBackgroundHttpResponseImpl::GetResponseCode

Source/Runtime/Online/BackgroundHTTP/Public/BackgroundHttpResponseImpl.h, строка 21 · prototype

```
int32 FBackgroundHttpResponseImpl::GetResponseCode() const
```

[Разбор связанной реализации](symbols-1497.md#sym-1496802)

Комментарий исходника

```
IHttpBackgroundResponse
```

<a id="sym-1496933"></a>

## FBackgroundHttpResponseImpl::GetTempContentFilePath

Source/Runtime/Online/BackgroundHTTP/Public/BackgroundHttpResponseImpl.h, строка 22 · prototype

```
const FString & FBackgroundHttpResponseImpl::GetTempContentFilePath() const
```

[Разбор связанной реализации](symbols-1497.md#sym-1496803)

<a id="sym-1496934"></a>

## FGenericPlatformBackgroundHttp::Initialize

Source/Runtime/Online/BackgroundHTTP/Public/GenericPlatform/GenericPlatformBackgroundHttp.h, строка 24 · prototype

```
void FGenericPlatformBackgroundHttp::Initialize()
```

[Разбор связанной реализации](symbols-1497.md#sym-1496804)

Комментарий исходника

```
Platform initialization step
```

<a id="sym-1496935"></a>

## FGenericPlatformBackgroundHttp::Shutdown

Source/Runtime/Online/BackgroundHTTP/Public/GenericPlatform/GenericPlatformBackgroundHttp.h, строка 29 · prototype

```
void FGenericPlatformBackgroundHttp::Shutdown()
```

[Разбор связанной реализации](symbols-1497.md#sym-1496805)

Комментарий исходника

```
Platform shutdown step
```

<a id="sym-1496936"></a>

## FGenericPlatformBackgroundHttp::CreatePlatformBackgroundHttpManager

Source/Runtime/Online/BackgroundHTTP/Public/GenericPlatform/GenericPlatformBackgroundHttp.h, строка 35 · prototype

```
FBackgroundHttpManagerPtr FGenericPlatformBackgroundHttp::CreatePlatformBackgroundHttpManager()
```

[Разбор связанной реализации](symbols-1497.md#sym-1496806)

Комментарий исходника

```
Creates a platform-specific Background HTTP manager.
Un-implemented platforms should create a FGenericPlatformBackgroundHttpManager
```

<a id="sym-1496937"></a>

## FGenericPlatformBackgroundHttp::ConstructBackgroundRequest

Source/Runtime/Online/BackgroundHTTP/Public/GenericPlatform/GenericPlatformBackgroundHttp.h, строка 43 · prototype

```
FBackgroundHttpRequestPtr FGenericPlatformBackgroundHttp::ConstructBackgroundRequest()
```

[Разбор связанной реализации](symbols-1497.md#sym-1496807)

Комментарий исходника

```
Creates a new Background Http request instance for the current platform
that will continue to download when the application is in the background

@return request object
```

<a id="sym-1496938"></a>

## FGenericPlatformBackgroundHttp::ConstructBackgroundResponse

Source/Runtime/Online/BackgroundHTTP/Public/GenericPlatform/GenericPlatformBackgroundHttp.h, строка 51 · prototype

```
FBackgroundHttpResponsePtr FGenericPlatformBackgroundHttp::ConstructBackgroundResponse(int32 ResponseCode,const FString & TempFilePath)
```

[Разбор связанной реализации](symbols-1497.md#sym-1496808)

Комментарий исходника

```
Creates a new Background Http Response instance for the current platform
This normally is called by the request and associated with itself.

@return response object
```

<a id="sym-1496939"></a>

## FGenericPlatformBackgroundHttpManager::IsGenericImplementation

Source/Runtime/Online/BackgroundHTTP/Public/GenericPlatform/GenericPlatformBackgroundHttpManager.h, строка 17 · function

```
bool FGenericPlatformBackgroundHttpManager::IsGenericImplementation() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 17–17

```
17 Возвращает true
```

<a id="sym-1496940"></a>

## FGenericPlatformBackgroundHttpManager::~FGenericPlatformBackgroundHttpManager

Source/Runtime/Online/BackgroundHTTP/Public/GenericPlatform/GenericPlatformBackgroundHttpManager.h, строка 18 · prototype

```
FGenericPlatformBackgroundHttpManager::~FGenericPlatformBackgroundHttpManager()
```

[Разбор связанной реализации](symbols-1497.md#sym-1496809)

<a id="sym-1496941"></a>

## FGenericPlatformBackgroundHttpRequest::FGenericPlatformBackgroundHttpRequest

Source/Runtime/Online/BackgroundHTTP/Public/GenericPlatform/GenericPlatformBackgroundHttpRequest.h, строка 22 · prototype

```
FGenericPlatformBackgroundHttpRequest::FGenericPlatformBackgroundHttpRequest()
```

[Разбор связанной реализации](symbols-1497.md#sym-1496810)

<a id="sym-1496942"></a>

## FGenericPlatformBackgroundHttpRequest::~FGenericPlatformBackgroundHttpRequest

Source/Runtime/Online/BackgroundHTTP/Public/GenericPlatform/GenericPlatformBackgroundHttpRequest.h, строка 23 · prototype

```
FGenericPlatformBackgroundHttpRequest::~FGenericPlatformBackgroundHttpRequest()
```

[Разбор связанной реализации](symbols-1497.md#sym-1496811)

<a id="sym-1496943"></a>

## FGenericPlatformBackgroundHttpRequest::HandleDelayedProcess

Source/Runtime/Online/BackgroundHTTP/Public/GenericPlatform/GenericPlatformBackgroundHttpRequest.h, строка 26 · prototype

```
bool FGenericPlatformBackgroundHttpRequest::HandleDelayedProcess()
```

[Разбор связанной реализации](symbols-1497.md#sym-1496812)

Комментарий исходника

```
IHttpBackgroundHttpRequest
```

<a id="sym-1496944"></a>

## FGenericPlatformBackgroundHttpRequest::CompleteWithExistingResponseData

Source/Runtime/Online/BackgroundHTTP/Public/GenericPlatform/GenericPlatformBackgroundHttpRequest.h, строка 27 · prototype

```
void FGenericPlatformBackgroundHttpRequest::CompleteWithExistingResponseData(FBackgroundHttpResponsePtr BackgroundResponse)
```

Реализация для этой записи пока не установлена.

<a id="sym-1496945"></a>

## FGenericPlatformBackgroundHttpRequest::CancelRequest

Source/Runtime/Online/BackgroundHTTP/Public/GenericPlatform/GenericPlatformBackgroundHttpRequest.h, строка 28 · prototype

```
void FGenericPlatformBackgroundHttpRequest::CancelRequest()
```

[Разбор связанной реализации](symbols-1497.md#sym-1496813)

<a id="sym-1496946"></a>

## FGenericPlatformBackgroundHttpRequest::FGenericPlatformBackgroundHttpWrapper::FGenericPlatformBackgroundHttpWrapper

Source/Runtime/Online/BackgroundHTTP/Public/GenericPlatform/GenericPlatformBackgroundHttpRequest.h, строка 37 · prototype

```
FGenericPlatformBackgroundHttpRequest::FGenericPlatformBackgroundHttpWrapper::FGenericPlatformBackgroundHttpWrapper(FBackgroundHttpRequestPtr Request,int MaxRetriesToAttempt)
```

[Разбор связанной реализации](symbols-1497.md#sym-1496815)

<a id="sym-1496947"></a>

## FGenericPlatformBackgroundHttpRequest::FGenericPlatformBackgroundHttpWrapper::~FGenericPlatformBackgroundHttpWrapper

Source/Runtime/Online/BackgroundHTTP/Public/GenericPlatform/GenericPlatformBackgroundHttpRequest.h, строка 38 · prototype

```
FGenericPlatformBackgroundHttpRequest::FGenericPlatformBackgroundHttpWrapper::~FGenericPlatformBackgroundHttpWrapper()
```

[Разбор связанной реализации](symbols-1497.md#sym-1496816)

<a id="sym-1496948"></a>

## FGenericPlatformBackgroundHttpRequest::FGenericPlatformBackgroundHttpWrapper::MakeRequest

Source/Runtime/Online/BackgroundHTTP/Public/GenericPlatform/GenericPlatformBackgroundHttpRequest.h, строка 40 · prototype

```
void FGenericPlatformBackgroundHttpRequest::FGenericPlatformBackgroundHttpWrapper::MakeRequest()
```

[Разбор связанной реализации](symbols-1497.md#sym-1496817)

<a id="sym-1496949"></a>

## FGenericPlatformBackgroundHttpRequest::FGenericPlatformBackgroundHttpWrapper::HttpRequestComplete

Source/Runtime/Online/BackgroundHTTP/Public/GenericPlatform/GenericPlatformBackgroundHttpRequest.h, строка 41 · prototype

```
void FGenericPlatformBackgroundHttpRequest::FGenericPlatformBackgroundHttpWrapper::HttpRequestComplete(FHttpRequestPtr HttpRequestIn,FHttpResponsePtr HttpResponse,bool bSuccess)
```

[Разбор связанной реализации](symbols-1497.md#sym-1496820)

<a id="sym-1496950"></a>

## FGenericPlatformBackgroundHttpRequest::FGenericPlatformBackgroundHttpWrapper::HasRetriesRemaining

Source/Runtime/Online/BackgroundHTTP/Public/GenericPlatform/GenericPlatformBackgroundHttpRequest.h, строка 45 · prototype

```
bool FGenericPlatformBackgroundHttpRequest::FGenericPlatformBackgroundHttpWrapper::HasRetriesRemaining() const
```

[Разбор связанной реализации](symbols-1497.md#sym-1496821)

<a id="sym-1496951"></a>

## FGenericPlatformBackgroundHttpRequest::FGenericPlatformBackgroundHttpWrapper::UpdateHttpProgress

Source/Runtime/Online/BackgroundHTTP/Public/GenericPlatform/GenericPlatformBackgroundHttpRequest.h, строка 46 · prototype

```
void FGenericPlatformBackgroundHttpRequest::FGenericPlatformBackgroundHttpWrapper::UpdateHttpProgress(FHttpRequestPtr UnderlyingHttpRequest,uint64 BytesSent,uint64 BytesReceived)
```

[Разбор связанной реализации](symbols-1497.md#sym-1496822)

<a id="sym-1496952"></a>

## FGenericPlatformBackgroundHttpRequest::FGenericPlatformBackgroundHttpWrapper::CleanUpHttpRequest

Source/Runtime/Online/BackgroundHTTP/Public/GenericPlatform/GenericPlatformBackgroundHttpRequest.h, строка 48 · prototype

```
void FGenericPlatformBackgroundHttpRequest::FGenericPlatformBackgroundHttpWrapper::CleanUpHttpRequest()
```

[Разбор связанной реализации](symbols-1497.md#sym-1496818)

<a id="sym-1496953"></a>

## FGenericPlatformBackgroundHttpRequest::FGenericPlatformBackgroundHttpWrapper::GetURLForCurrentRetryNumber

Source/Runtime/Online/BackgroundHTTP/Public/GenericPlatform/GenericPlatformBackgroundHttpRequest.h, строка 52 · prototype

```
const FString FGenericPlatformBackgroundHttpRequest::FGenericPlatformBackgroundHttpWrapper::GetURLForCurrentRetryNumber()
```

[Разбор связанной реализации](symbols-1497.md#sym-1496819)

Комментарий исходника

```
Gets the current URL the HTTP Request should use by comparing the URLList in the background request to the current retry number.
Returns empty FString if we are "out of" retries (CurrentRetryNumber > MaxRetries) or if no valid URL.
```

<a id="sym-1496954"></a>

## FGenericPlatformBackgroundHttpRequest::FGenericPlatformBackgroundHttpWrapper::FGenericPlatformBackgroundHttpWrapper

Source/Runtime/Online/BackgroundHTTP/Public/GenericPlatform/GenericPlatformBackgroundHttpRequest.h, строка 55 · function

```
FGenericPlatformBackgroundHttpRequest::FGenericPlatformBackgroundHttpWrapper::FGenericPlatformBackgroundHttpWrapper()
```

AST · строки 55–55

```
55 Пустое тело функции.
```

<a id="sym-1496955"></a>

## FGenericPlatformBackgroundHttpResponse::FGenericPlatformBackgroundHttpResponse

Source/Runtime/Online/BackgroundHTTP/Public/GenericPlatform/GenericPlatformBackgroundHttpResponse.h, строка 18 · prototype

```
FGenericPlatformBackgroundHttpResponse::FGenericPlatformBackgroundHttpResponse(int32 ResponseCode,const FString & TempContentFilePath)
```

[Разбор связанной реализации](symbols-1497.md#sym-1496823)

Комментарий исходника

```
Provide constructor to create an already
```

<a id="sym-1496956"></a>

## FGenericPlatformBackgroundHttpResponse::FGenericPlatformBackgroundHttpResponse

Source/Runtime/Online/BackgroundHTTP/Public/GenericPlatform/GenericPlatformBackgroundHttpResponse.h, строка 21 · prototype

```
FGenericPlatformBackgroundHttpResponse::FGenericPlatformBackgroundHttpResponse(FHttpRequestPtr HttpRequestIn,FHttpResponsePtr HttpResponse,bool bSuccess)
```

[Разбор связанной реализации](symbols-1497.md#sym-1496824)

Комментарий исходника

```
Provide constuctor to create a request from underlying HttpRequest information
```

<a id="sym-1496957"></a>

## FApplePlatformBackgroundHttp::Initialize

Source/Runtime/Online/BackgroundHTTP/Public/IOS/ApplePlatformBackgroundHttp.h, строка 22 · prototype

```
void FApplePlatformBackgroundHttp::Initialize()
```

[Разбор связанной реализации](symbols-1497.md#sym-1496825)

Комментарий исходника

```
Platform initialization step
```

<a id="sym-1496958"></a>

## FApplePlatformBackgroundHttp::Shutdown

Source/Runtime/Online/BackgroundHTTP/Public/IOS/ApplePlatformBackgroundHttp.h, строка 27 · prototype

```
void FApplePlatformBackgroundHttp::Shutdown()
```

[Разбор связанной реализации](symbols-1497.md#sym-1496826)

Комментарий исходника

```
Platform shutdown step
```

<a id="sym-1496959"></a>

## FApplePlatformBackgroundHttp::CreatePlatformBackgroundHttpManager

Source/Runtime/Online/BackgroundHTTP/Public/IOS/ApplePlatformBackgroundHttp.h, строка 33 · prototype

```
FBackgroundHttpManagerPtr FApplePlatformBackgroundHttp::CreatePlatformBackgroundHttpManager()
```

[Разбор связанной реализации](symbols-1497.md#sym-1496827)

Комментарий исходника

```
Creates a platform-specific Background HTTP manager.
Un-implemented platforms should create a FGenericPlatformBackgroundHttpManager
```

<a id="sym-1496960"></a>

## FApplePlatformBackgroundHttp::ConstructBackgroundRequest

Source/Runtime/Online/BackgroundHTTP/Public/IOS/ApplePlatformBackgroundHttp.h, строка 41 · prototype

```
FBackgroundHttpRequestPtr FApplePlatformBackgroundHttp::ConstructBackgroundRequest()
```

[Разбор связанной реализации](symbols-1497.md#sym-1496828)

Комментарий исходника

```
Creates a new Background Http request instance for the current platform
that will continue to download when the application is in the background

@return request object
```

<a id="sym-1496961"></a>

## FApplePlatformBackgroundHttp::ConstructBackgroundResponse

Source/Runtime/Online/BackgroundHTTP/Public/IOS/ApplePlatformBackgroundHttp.h, строка 49 · prototype

```
FBackgroundHttpResponsePtr FApplePlatformBackgroundHttp::ConstructBackgroundResponse(int32 ResponseCode,const FString & TempFilePath)
```

[Разбор связанной реализации](symbols-1497.md#sym-1496829)

Комментарий исходника

```
Creates a new Background Http Response instance for the current platform
This normally is called by the request and associated with itself.

@return response object
```

<a id="sym-1496962"></a>

## DECLARE_DELEGATE

Source/Runtime/Online/BackgroundHTTP/Public/IOS/ApplePlatformBackgroundHttpManager.h, строка 13 · prototype

```
DECLARE_DELEGATE(FIOSBackgroundHttpPostSessionWorkCallback)
```

Явное объявление · строки 13–13

```
Объявляет одноадресный делегат. Аргументы объявления — (FIOSBackgroundHttpPostSessionWorkCallback). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-1496963"></a>

## FApplePlatformBackgroundHttpManager::FApplePlatformBackgroundHttpManager

Source/Runtime/Online/BackgroundHTTP/Public/IOS/ApplePlatformBackgroundHttpManager.h, строка 22 · prototype

```
FApplePlatformBackgroundHttpManager::FApplePlatformBackgroundHttpManager()
```

[Разбор связанной реализации](symbols-1497.md#sym-1496830)

<a id="sym-1496964"></a>

## FApplePlatformBackgroundHttpManager::~FApplePlatformBackgroundHttpManager

Source/Runtime/Online/BackgroundHTTP/Public/IOS/ApplePlatformBackgroundHttpManager.h, строка 23 · prototype

```
FApplePlatformBackgroundHttpManager::~FApplePlatformBackgroundHttpManager()
```

[Разбор связанной реализации](symbols-1497.md#sym-1496831)

<a id="sym-1496965"></a>

## FApplePlatformBackgroundHttpManager::Initialize

Source/Runtime/Online/BackgroundHTTP/Public/IOS/ApplePlatformBackgroundHttpManager.h, строка 25 · prototype

```
void FApplePlatformBackgroundHttpManager::Initialize(bool bClearPreExistingRequestsAtStartup)
```

[Разбор связанной реализации](symbols-1497.md#sym-1496832)

<a id="sym-1496966"></a>

## FApplePlatformBackgroundHttpManager::AddRequest

Source/Runtime/Online/BackgroundHTTP/Public/IOS/ApplePlatformBackgroundHttpManager.h, строка 26 · prototype

```
void FApplePlatformBackgroundHttpManager::AddRequest(const FBackgroundHttpRequestPtr Request)
```

[Разбор связанной реализации](symbols-1497.md#sym-1496833)

<a id="sym-1496967"></a>

## FApplePlatformBackgroundHttpManager::RemoveRequest

Source/Runtime/Online/BackgroundHTTP/Public/IOS/ApplePlatformBackgroundHttpManager.h, строка 27 · prototype

```
void FApplePlatformBackgroundHttpManager::RemoveRequest(const FBackgroundHttpRequestPtr Request)
```

[Разбор связанной реализации](symbols-1497.md#sym-1496834)

<a id="sym-1496968"></a>

## FApplePlatformBackgroundHttpManager::RequeueRequest

Source/Runtime/Online/BackgroundHTTP/Public/IOS/ApplePlatformBackgroundHttpManager.h, строка 28 · prototype

```
void FApplePlatformBackgroundHttpManager::RequeueRequest(const FBackgroundHttpRequestPtr Request)
```

[Разбор связанной реализации](symbols-1497.md#sym-1496835)

<a id="sym-1496969"></a>

## FApplePlatformBackgroundHttpManager::GetActiveDownloadRequestIDs

Source/Runtime/Online/BackgroundHTTP/Public/IOS/ApplePlatformBackgroundHttpManager.h, строка 29 · prototype

```
void FApplePlatformBackgroundHttpManager::GetActiveDownloadRequestIDs(TSet<FString> & OutActiveIDs) const
```

[Разбор связанной реализации](symbols-1497.md#sym-1496836)

<a id="sym-1496970"></a>

## FApplePlatformBackgroundHttpManager::SetCellularPreference

Source/Runtime/Online/BackgroundHTTP/Public/IOS/ApplePlatformBackgroundHttpManager.h, строка 30 · prototype

```
void FApplePlatformBackgroundHttpManager::SetCellularPreference(int32 Value)
```

[Разбор связанной реализации](symbols-1497.md#sym-1496837)

<a id="sym-1496971"></a>

## FApplePlatformBackgroundHttpManager::SetLimitedDataPreference

Source/Runtime/Online/BackgroundHTTP/Public/IOS/ApplePlatformBackgroundHttpManager.h, строка 31 · prototype

```
void FApplePlatformBackgroundHttpManager::SetLimitedDataPreference(int32 Value)
```

[Разбор связанной реализации](symbols-1497.md#sym-1496838)

<a id="sym-1496972"></a>

## FApplePlatformBackgroundHttpManager::IsGenericImplementation

Source/Runtime/Online/BackgroundHTTP/Public/IOS/ApplePlatformBackgroundHttpManager.h, строка 32 · function

```
bool FApplePlatformBackgroundHttpManager::IsGenericImplementation() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 32–32

```
32 Возвращает false
```

<a id="sym-1496973"></a>

## FApplePlatformBackgroundHttpManager::Tick

Source/Runtime/Online/BackgroundHTTP/Public/IOS/ApplePlatformBackgroundHttpManager.h, строка 33 · prototype

```
bool FApplePlatformBackgroundHttpManager::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-1497.md#sym-1496839)

<a id="sym-1496974"></a>

## FApplePlatformBackgroundHttpManager::OnDownloadCompletedExtended

Source/Runtime/Online/BackgroundHTTP/Public/IOS/ApplePlatformBackgroundHttpManager.h, строка 40 · prototype

```
void FApplePlatformBackgroundHttpManager::OnDownloadCompletedExtended(const uint64 DownloadId,EBackgroundHttpRequestCompletionResult Result)
```

[Разбор связанной реализации](symbols-1497.md#sym-1496840)

<a id="sym-1496975"></a>

## FApplePlatformBackgroundHttpManager::OnDownloadMetricsExtended

Source/Runtime/Online/BackgroundHTTP/Public/IOS/ApplePlatformBackgroundHttpManager.h, строка 41 · prototype

```
void FApplePlatformBackgroundHttpManager::OnDownloadMetricsExtended(const uint64 DownloadId,const FBackgroundHttpRequestMetricsExtended MetricsExtended)
```

[Разбор связанной реализации](symbols-1497.md#sym-1496841)

<a id="sym-1496976"></a>

## FApplePlatformBackgroundHttpRequest::FApplePlatformBackgroundHttpRequest

Source/Runtime/Online/BackgroundHTTP/Public/IOS/ApplePlatformBackgroundHttpRequest.h, строка 15 · prototype

```
FApplePlatformBackgroundHttpRequest::FApplePlatformBackgroundHttpRequest()
```

[Разбор связанной реализации](symbols-1497.md#sym-1496842)

<a id="sym-1496977"></a>

## FApplePlatformBackgroundHttpRequest::~FApplePlatformBackgroundHttpRequest

Source/Runtime/Online/BackgroundHTTP/Public/IOS/ApplePlatformBackgroundHttpRequest.h, строка 16 · prototype

```
FApplePlatformBackgroundHttpRequest::~FApplePlatformBackgroundHttpRequest()
```

Явное объявление · строки 16–16

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1496978"></a>

## FApplePlatformBackgroundHttpRequest::PauseRequest

Source/Runtime/Online/BackgroundHTTP/Public/IOS/ApplePlatformBackgroundHttpRequest.h, строка 18 · prototype

```
void FApplePlatformBackgroundHttpRequest::PauseRequest()
```

[Разбор связанной реализации](symbols-1497.md#sym-1496843)

<a id="sym-1496979"></a>

## FApplePlatformBackgroundHttpRequest::ResumeRequest

Source/Runtime/Online/BackgroundHTTP/Public/IOS/ApplePlatformBackgroundHttpRequest.h, строка 19 · prototype

```
void FApplePlatformBackgroundHttpRequest::ResumeRequest()
```

[Разбор связанной реализации](symbols-1497.md#sym-1496844)

<a id="sym-1496980"></a>

## FApplePlatformBackgroundHttpRequest::GetDebugText

Source/Runtime/Online/BackgroundHTTP/Public/IOS/ApplePlatformBackgroundHttpRequest.h, строка 22 · prototype

```
void FApplePlatformBackgroundHttpRequest::GetDebugText(TArray<FString> & Output)
```

[Разбор связанной реализации](symbols-1497.md#sym-1496845)

<a id="sym-1496981"></a>

## FApplePlatformBackgroundHttpRequest::SetInternalDownloadId

Source/Runtime/Online/BackgroundHTTP/Public/IOS/ApplePlatformBackgroundHttpRequest.h, строка 26 · function

```
void FApplePlatformBackgroundHttpRequest::SetInternalDownloadId(uint64 Id)
```

Выполняет присваивание DownloadId из Id. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 26–26

```
26 Записывает в DownloadId значение Id
```

<a id="sym-1496982"></a>

## FApplePlatformBackgroundHttpRequest::GetInternalDownloadId

Source/Runtime/Online/BackgroundHTTP/Public/IOS/ApplePlatformBackgroundHttpRequest.h, строка 27 · function

```
uint64 FApplePlatformBackgroundHttpRequest::GetInternalDownloadId() const
```

AST · строки 27–27

```
27 Возвращает DownloadId
```

<a id="sym-1496983"></a>

## FApplePlatformBackgroundHttpRequest::UpdateProgress

Source/Runtime/Online/BackgroundHTTP/Public/IOS/ApplePlatformBackgroundHttpRequest.h, строка 29 · prototype

```
void FApplePlatformBackgroundHttpRequest::UpdateProgress()
```

[Разбор связанной реализации](symbols-1497.md#sym-1496846)

<a id="sym-1496984"></a>

## FApplePlatformBackgroundHttpRequest::ResetProgressTracking

Source/Runtime/Online/BackgroundHTTP/Public/IOS/ApplePlatformBackgroundHttpRequest.h, строка 30 · prototype

```
void FApplePlatformBackgroundHttpRequest::ResetProgressTracking()
```

[Разбор связанной реализации](symbols-1497.md#sym-1496847)

<a id="sym-1496985"></a>

## FApplePlatformBackgroundHttpRequest::RotateURLList

Source/Runtime/Online/BackgroundHTTP/Public/IOS/ApplePlatformBackgroundHttpRequest.h, строка 31 · prototype

```
void FApplePlatformBackgroundHttpRequest::RotateURLList()
```

[Разбор связанной реализации](symbols-1497.md#sym-1496848)

<a id="sym-1496986"></a>

## FApplePlatformBackgroundHttpRequest::BackgroundRequestPriorityToNSURLSessionPriority

Source/Runtime/Online/BackgroundHTTP/Public/IOS/ApplePlatformBackgroundHttpRequest.h, строка 33 · prototype

```
float FApplePlatformBackgroundHttpRequest::BackgroundRequestPriorityToNSURLSessionPriority(const EBackgroundHTTPPriority Priority)
```

[Разбор связанной реализации](symbols-1497.md#sym-1496849)

<a id="sym-1496987"></a>

## FApplePlatformBackgroundHttpRequest::GetNSURLSessionPriority

Source/Runtime/Online/BackgroundHTTP/Public/IOS/ApplePlatformBackgroundHttpRequest.h, строка 34 · function

```
float FApplePlatformBackgroundHttpRequest::GetNSURLSessionPriority() const
```

AST · строки 34–37

```
36 Возвращает BackgroundRequestPriorityToNSURLSessionPriority(GetRequestPriority())
```

<a id="sym-1496988"></a>

## FApplePlatformBackgroundHttpResponse::FApplePlatformBackgroundHttpResponse

Source/Runtime/Online/BackgroundHTTP/Public/IOS/ApplePlatformBackgroundHttpResponse.h, строка 16 · prototype

```
FApplePlatformBackgroundHttpResponse::FApplePlatformBackgroundHttpResponse(int32 ResponseCode,const FString & TempContentFilePath)
```

[Разбор связанной реализации](symbols-1497.md#sym-1496850)

Комментарий исходника

```
Provide constructor to create an already
```

<a id="sym-1496989"></a>

## IBackgroundHttpManager::~IBackgroundHttpManager

Source/Runtime/Online/BackgroundHTTP/Public/Interfaces/IBackgroundHttpManager.h, строка 13 · prototype

```
IBackgroundHttpManager::~IBackgroundHttpManager()
```

Явное объявление · строки 13–13

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1496990"></a>

## IBackgroundHttpManager::Initialize

Source/Runtime/Online/BackgroundHTTP/Public/Interfaces/IBackgroundHttpManager.h, строка 18 · prototype

```
void IBackgroundHttpManager::Initialize(bool bClearPreExistingRequestsAtStartup)
```

Явное объявление · строки 18–18

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1496991"></a>

## IBackgroundHttpManager::Shutdown

Source/Runtime/Online/BackgroundHTTP/Public/Interfaces/IBackgroundHttpManager.h, строка 23 · prototype

```
void IBackgroundHttpManager::Shutdown()
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1496992"></a>

## IBackgroundHttpManager::AddRequest

Source/Runtime/Online/BackgroundHTTP/Public/Interfaces/IBackgroundHttpManager.h, строка 31 · prototype

```
void IBackgroundHttpManager::AddRequest(const FBackgroundHttpRequestPtr Request)
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1496993"></a>

## IBackgroundHttpManager::RemoveRequest

Source/Runtime/Online/BackgroundHTTP/Public/Interfaces/IBackgroundHttpManager.h, строка 39 · prototype

```
void IBackgroundHttpManager::RemoveRequest(const FBackgroundHttpRequestPtr Request)
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1496994"></a>

## IBackgroundHttpManager::RequeueRequest

Source/Runtime/Online/BackgroundHTTP/Public/Interfaces/IBackgroundHttpManager.h, строка 48 · function

```
void IBackgroundHttpManager::RequeueRequest(const FBackgroundHttpRequestPtr Request)
```

AST · строки 48–48

```
48 Пустое тело функции.
```

<a id="sym-1496995"></a>

## IBackgroundHttpManager::DeleteAllTemporaryFiles

Source/Runtime/Online/BackgroundHTTP/Public/Interfaces/IBackgroundHttpManager.h, строка 57 · prototype

```
void IBackgroundHttpManager::DeleteAllTemporaryFiles()
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1496996"></a>

## IBackgroundHttpManager::IsGenericImplementation

Source/Runtime/Online/BackgroundHTTP/Public/Interfaces/IBackgroundHttpManager.h, строка 60 · prototype

```
bool IBackgroundHttpManager::IsGenericImplementation() const
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1496997"></a>

## IBackgroundHttpManager::GetMaxActiveDownloads

Source/Runtime/Online/BackgroundHTTP/Public/Interfaces/IBackgroundHttpManager.h, строка 67 · prototype

```
int IBackgroundHttpManager::GetMaxActiveDownloads() const
```

Явное объявление · строки 67–67

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1496998"></a>

## IBackgroundHttpManager::SetMaxActiveDownloads

Source/Runtime/Online/BackgroundHTTP/Public/Interfaces/IBackgroundHttpManager.h, строка 74 · prototype

```
void IBackgroundHttpManager::SetMaxActiveDownloads(int MaxActiveDownloads)
```

Явное объявление · строки 74–74

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1496999"></a>

## IBackgroundHttpManager::GetTempFileLocationForURL

Source/Runtime/Online/BackgroundHTTP/Public/Interfaces/IBackgroundHttpManager.h, строка 80 · prototype

```
FString IBackgroundHttpManager::GetTempFileLocationForURL(const FString & URL,const FString & RequestID)
```

Явное объявление · строки 80–80

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1497000"></a>

## IBackgroundHttpManager::GetTempFileLocationForURL

Source/Runtime/Online/BackgroundHTTP/Public/Interfaces/IBackgroundHttpManager.h, строка 82 · function

```
FString IBackgroundHttpManager::GetTempFileLocationForURL(const FString & URL)
```

Возвращает результат GetTempFileLocationForURL с аргументами URL, {}. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 82–82

```
82 Возвращает GetTempFileLocationForURL(URL, {})
```

