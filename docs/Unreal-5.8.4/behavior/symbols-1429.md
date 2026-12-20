# Записи 1428001–1429000

[По модулям](README.md) · [Предыдущий том](symbols-1428.md) · [Следующий том](symbols-1430.md)

<a id="sym-1428001"></a>

## UE::TraceBasedDebuggers::FRecordingControls::ConnectToLiveSession_DirectInternal

Source/Runtime/Experimental/TraceBasedDebuggersAnalysis/Public/Widgets/RecordingControls.h, строка 102 · prototype

```
bool UE::TraceBasedDebuggers::FRecordingControls::ConnectToLiveSession_DirectInternal(const FGuid & InSessionId)
```

Явное объявление · строки 102–102

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1428002"></a>

## UE::TraceBasedDebuggers::FRecordingControls::BuildStartRecordingParamsInternal

Source/Runtime/Experimental/TraceBasedDebuggersAnalysis/Public/Widgets/RecordingControls.h, строка 125 · prototype

```
TNotNull<TUniquePtr<FStartRecordingCommandMessage>> UE::TraceBasedDebuggers::FRecordingControls::BuildStartRecordingParamsInternal()
```

Явное объявление · строки 125–125

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1428003"></a>

## UE::TraceBasedDebuggers::FRecordingControls::SendStartRecordingCommandInternal

Source/Runtime/Experimental/TraceBasedDebuggersAnalysis/Public/Widgets/RecordingControls.h, строка 127 · prototype

```
void UE::TraceBasedDebuggers::FRecordingControls::SendStartRecordingCommandInternal(const FMessageAddress & InAddress,TUniquePtr<FStartRecordingCommandMessage> InStartRecordingCommand)
```

Явное объявление · строки 127–127

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1428004"></a>

## UE::TraceBasedDebuggers::FRecordingControls::SendStopRecordingCommandInternal

Source/Runtime/Experimental/TraceBasedDebuggersAnalysis/Public/Widgets/RecordingControls.h, строка 129 · prototype

```
void UE::TraceBasedDebuggers::FRecordingControls::SendStopRecordingCommandInternal(const FMessageAddress & InAddress)
```

Явное объявление · строки 129–129

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1428005"></a>

## UE::TraceBasedDebuggers::FRecordingControls::IsRecordingAvailableForSessionInternal

Source/Runtime/Experimental/TraceBasedDebuggersAnalysis/Public/Widgets/RecordingControls.h, строка 131 · prototype

```
UE_API bool UE::TraceBasedDebuggers::FRecordingControls::IsRecordingAvailableForSessionInternal(const TSharedRef<FSessionInfo> & InSessionInfo) const
```

[Разбор связанной реализации](symbols-1428.md#sym-1427910)

<a id="sym-1428006"></a>

## UE::TraceBasedDebuggers::FRecordingControls::ShouldFilterOutSessionInternal

Source/Runtime/Experimental/TraceBasedDebuggersAnalysis/Public/Widgets/RecordingControls.h, строка 136 · prototype

```
UE_API bool UE::TraceBasedDebuggers::FRecordingControls::ShouldFilterOutSessionInternal(const TSharedRef<FSessionInfo> & InSessionInfo) const
```

[Разбор связанной реализации](symbols-1428.md#sym-1427911)

Комментарий исходника

```
@return Whether a given session info should be excluded from the list exposed to the user
```

<a id="sym-1428007"></a>

## UE::TraceBasedDebuggers::FRecordingControls::OnToggleRecordingStateInternal

Source/Runtime/Experimental/TraceBasedDebuggersAnalysis/Public/Widgets/RecordingControls.h, строка 138 · prototype

```
void UE::TraceBasedDebuggers::FRecordingControls::OnToggleRecordingStateInternal(const TSharedRef<FSessionInfo> & InSessionInfo)
```

Явное объявление · строки 138–138

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1428008"></a>

## UE::TraceBasedDebuggers::FRecordingControls::CloseSessionByRemoteSessionIDInternal

Source/Runtime/Experimental/TraceBasedDebuggersAnalysis/Public/Widgets/RecordingControls.h, строка 139 · prototype

```
void UE::TraceBasedDebuggers::FRecordingControls::CloseSessionByRemoteSessionIDInternal(const FGuid & InSessionId)
```

Явное объявление · строки 139–139

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1428009"></a>

## UE::TraceBasedDebuggers::FRecordingControls::GetCurrentSessionDescriptorInternal

Source/Runtime/Experimental/TraceBasedDebuggersAnalysis/Public/Widgets/RecordingControls.h, строка 141 · prototype

```
const FTraceSessionDescriptor & UE::TraceBasedDebuggers::FRecordingControls::GetCurrentSessionDescriptorInternal()
```

Явное объявление · строки 141–141

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1428010"></a>

## UE::TraceBasedDebuggers::FRecordingControls::SelectTargetSession

Source/Runtime/Experimental/TraceBasedDebuggersAnalysis/Public/Widgets/RecordingControls.h, строка 143 · prototype

```
UE_API void UE::TraceBasedDebuggers::FRecordingControls::SelectTargetSession(FGuid SessionId)
```

[Разбор связанной реализации](symbols-1428.md#sym-1427866)

<a id="sym-1428011"></a>

## UE::TraceBasedDebuggers::FRecordingControls::ToggleRecordingState

Source/Runtime/Experimental/TraceBasedDebuggersAnalysis/Public/Widgets/RecordingControls.h, строка 145 · prototype

```
UE_API void UE::TraceBasedDebuggers::FRecordingControls::ToggleRecordingState(const TSharedPtr<FSessionInfo> & InSessionInfo)
```

[Разбор связанной реализации](symbols-1428.md#sym-1427892)

<a id="sym-1428012"></a>

## UE::TraceBasedDebuggers::FRecordingControls::ToggleRecordingState

Source/Runtime/Experimental/TraceBasedDebuggersAnalysis/Public/Widgets/RecordingControls.h, строка 146 · function

```
FReply UE::TraceBasedDebuggers::FRecordingControls::ToggleRecordingState()
```

AST · строки 146–150

```
148 Вызывает ToggleRecordingState(GetCurrentSessionInfo())
149 Возвращает FReply::Handled()
```

<a id="sym-1428013"></a>

## UE::TraceBasedDebuggers::FRecordingControls::ToggleSingleSessionRecordingState

Source/Runtime/Experimental/TraceBasedDebuggersAnalysis/Public/Widgets/RecordingControls.h, строка 152 · prototype

```
UE_API void UE::TraceBasedDebuggers::FRecordingControls::ToggleSingleSessionRecordingState(const TSharedRef<FSessionInfo> & InSessionInfo)
```

[Разбор связанной реализации](symbols-1428.md#sym-1427887)

<a id="sym-1428014"></a>

## UE::TraceBasedDebuggers::FRecordingControls::SetSessionRecordingState

Source/Runtime/Experimental/TraceBasedDebuggersAnalysis/Public/Widgets/RecordingControls.h, строка 154 · prototype

```
UE_API void UE::TraceBasedDebuggers::FRecordingControls::SetSessionRecordingState(bool bIsRecording,const TSharedRef<FSessionInfo> & SessionInfoRef)
```

[Разбор связанной реализации](symbols-1428.md#sym-1427888)

<a id="sym-1428015"></a>

## UE::TraceBasedDebuggers::FRecordingControls::IsRecording

Source/Runtime/Experimental/TraceBasedDebuggersAnalysis/Public/Widgets/RecordingControls.h, строка 155 · prototype

```
UE_API bool UE::TraceBasedDebuggers::FRecordingControls::IsRecording() const
```

[Разбор связанной реализации](symbols-1428.md#sym-1427912)

<a id="sym-1428016"></a>

## UE::TraceBasedDebuggers::FRecordingControls::IsRecordingPossibleForSession

Source/Runtime/Experimental/TraceBasedDebuggersAnalysis/Public/Widgets/RecordingControls.h, строка 156 · prototype

```
UE_API bool UE::TraceBasedDebuggers::FRecordingControls::IsRecordingPossibleForSession(const TSharedPtr<FSessionInfo> & InSessionInfo) const
```

[Разбор связанной реализации](symbols-1428.md#sym-1427893)

<a id="sym-1428017"></a>

## UE::TraceBasedDebuggers::FRecordingControls::IsRecordingToggleButtonEnabled

Source/Runtime/Experimental/TraceBasedDebuggersAnalysis/Public/Widgets/RecordingControls.h, строка 157 · function

```
bool UE::TraceBasedDebuggers::FRecordingControls::IsRecordingToggleButtonEnabled() const
```

AST · строки 157–160

```
159 Возвращает IsRecordingPossibleForSession(GetCurrentSessionInfo())
```

<a id="sym-1428018"></a>

## UE::TraceBasedDebuggers::FRecordingControls::GetIconForSession

Source/Runtime/Experimental/TraceBasedDebuggersAnalysis/Public/Widgets/RecordingControls.h, строка 162 · prototype

```
UE_API FSlateIcon UE::TraceBasedDebuggers::FRecordingControls::GetIconForSession(FGuid SessionId) const
```

[Разбор связанной реализации](symbols-1428.md#sym-1427867)

<a id="sym-1428019"></a>

## UE::TraceBasedDebuggers::FRecordingControls::FAsyncConnectionAttemptTask::FAsyncConnectionAttemptTask

Source/Runtime/Experimental/TraceBasedDebuggersAnalysis/Public/Widgets/RecordingControls.h, строка 180 · function

```
UE::TraceBasedDebuggers::FRecordingControls::FAsyncConnectionAttemptTask::FAsyncConnectionAttemptTask(const FGuid InSessionID,const FLogCategoryBase & LogCategory,const TFunction<bool ()> & InRecordingStartAttemptCallback,const TFunction<void ()> & InRecordingFailedCallback,const TWeakPtr<FRecordingControls> & RequestOwner)
```

AST · строки 180–192

```
186 Инициализирует — : RecordingStartAttemptCallback(InRecordingStartAttemptCallback), RecordingFailedCallback(InRecordingFailedCallback), Owner(RequestOwner), SessionID(InSessionID), LogCategory(LogCategory)
191 Пустое тело функции.
```

<a id="sym-1428020"></a>

## UE::TraceBasedDebuggers::FRecordingControls::FAsyncConnectionAttemptTask::~FAsyncConnectionAttemptTask

Source/Runtime/Experimental/TraceBasedDebuggersAnalysis/Public/Widgets/RecordingControls.h, строка 194 · prototype

```
UE::TraceBasedDebuggers::FRecordingControls::FAsyncConnectionAttemptTask::~FAsyncConnectionAttemptTask()
```

[Разбор связанной реализации](symbols-1428.md#sym-1427881)

<a id="sym-1428021"></a>

## UE::TraceBasedDebuggers::FRecordingControls::FAsyncConnectionAttemptTask::Cancel

Source/Runtime/Experimental/TraceBasedDebuggersAnalysis/Public/Widgets/RecordingControls.h, строка 205 · prototype

```
void UE::TraceBasedDebuggers::FRecordingControls::FAsyncConnectionAttemptTask::Cancel()
```

[Разбор связанной реализации](symbols-1428.md#sym-1427882)

<a id="sym-1428022"></a>

## UE::TraceBasedDebuggers::FRecordingControls::FAsyncConnectionAttemptTask::Start

Source/Runtime/Experimental/TraceBasedDebuggersAnalysis/Public/Widgets/RecordingControls.h, строка 207 · prototype

```
void UE::TraceBasedDebuggers::FRecordingControls::FAsyncConnectionAttemptTask::Start(int32 InMaxRetriesAttempts,float InIntervalBetweenAttemptsSeconds)
```

[Разбор связанной реализации](symbols-1428.md#sym-1427885)

<a id="sym-1428023"></a>

## UE::TraceBasedDebuggers::FRecordingControls::FAsyncConnectionAttemptTask::ScheduleRetry

Source/Runtime/Experimental/TraceBasedDebuggersAnalysis/Public/Widgets/RecordingControls.h, строка 208 · prototype

```
void UE::TraceBasedDebuggers::FRecordingControls::FAsyncConnectionAttemptTask::ScheduleRetry()
```

[Разбор связанной реализации](symbols-1428.md#sym-1427883)

<a id="sym-1428024"></a>

## UE::TraceBasedDebuggers::FRecordingControls::FAsyncConnectionAttemptTask::HandleSuccess

Source/Runtime/Experimental/TraceBasedDebuggersAnalysis/Public/Widgets/RecordingControls.h, строка 209 · prototype

```
void UE::TraceBasedDebuggers::FRecordingControls::FAsyncConnectionAttemptTask::HandleSuccess()
```

[Разбор связанной реализации](symbols-1428.md#sym-1427875)

<a id="sym-1428025"></a>

## UE::TraceBasedDebuggers::FRecordingControls::FAsyncConnectionAttemptTask::HandleFailure

Source/Runtime/Experimental/TraceBasedDebuggersAnalysis/Public/Widgets/RecordingControls.h, строка 210 · prototype

```
void UE::TraceBasedDebuggers::FRecordingControls::FAsyncConnectionAttemptTask::HandleFailure()
```

[Разбор связанной реализации](symbols-1428.md#sym-1427876)

<a id="sym-1428026"></a>

## UE::TraceBasedDebuggers::FRecordingControls::FAsyncConnectionAttemptTask::CanExecute

Source/Runtime/Experimental/TraceBasedDebuggersAnalysis/Public/Widgets/RecordingControls.h, строка 214 · prototype

```
bool UE::TraceBasedDebuggers::FRecordingControls::FAsyncConnectionAttemptTask::CanExecute() const
```

[Разбор связанной реализации](symbols-1428.md#sym-1427877)

<a id="sym-1428027"></a>

## UE::TraceBasedDebuggers::FRecordingControls::FAsyncConnectionAttemptTask::Execute

Source/Runtime/Experimental/TraceBasedDebuggersAnalysis/Public/Widgets/RecordingControls.h, строка 216 · prototype

```
void UE::TraceBasedDebuggers::FRecordingControls::FAsyncConnectionAttemptTask::Execute()
```

[Разбор связанной реализации](symbols-1428.md#sym-1427886)

<a id="sym-1428028"></a>

## UE::TraceBasedDebuggers::FRecordingControls::GenerateToggleRecordingStateButton

Source/Runtime/Experimental/TraceBasedDebuggersAnalysis/Public/Widgets/RecordingControls.h, строка 231 · prototype

```
TSharedRef<SWidget> UE::TraceBasedDebuggers::FRecordingControls::GenerateToggleRecordingStateButton(const FText & StartRecordingTooltip)
```

[Разбор связанной реализации](symbols-1428.md#sym-1427853)

<a id="sym-1428029"></a>

## UE::TraceBasedDebuggers::FRecordingControls::GenerateRecordingTimeTextBlock

Source/Runtime/Experimental/TraceBasedDebuggersAnalysis/Public/Widgets/RecordingControls.h, строка 232 · prototype

```
TSharedRef<SWidget> UE::TraceBasedDebuggers::FRecordingControls::GenerateRecordingTimeTextBlock()
```

[Разбор связанной реализации](symbols-1428.md#sym-1427864)

<a id="sym-1428030"></a>

## UE::TraceBasedDebuggers::FRecordingControls::GetRecordingTimeTextBlockVisibility

Source/Runtime/Experimental/TraceBasedDebuggersAnalysis/Public/Widgets/RecordingControls.h, строка 234 · prototype

```
EVisibility UE::TraceBasedDebuggers::FRecordingControls::GetRecordingTimeTextBlockVisibility() const
```

[Разбор связанной реализации](symbols-1428.md#sym-1427865)

<a id="sym-1428031"></a>

## UE::TraceBasedDebuggers::FRecordingControls::GetSessionInfo

Source/Runtime/Experimental/TraceBasedDebuggersAnalysis/Public/Widgets/RecordingControls.h, строка 236 · prototype

```
TSharedPtr<FSessionInfo> UE::TraceBasedDebuggers::FRecordingControls::GetSessionInfo(FGuid Id) const
```

[Разбор связанной реализации](symbols-1428.md#sym-1427869)

<a id="sym-1428032"></a>

## UE::TraceBasedDebuggers::FRecordingControls::HandleRemoteSessionsUpdated

Source/Runtime/Experimental/TraceBasedDebuggersAnalysis/Public/Widgets/RecordingControls.h, строка 238 · prototype

```
void UE::TraceBasedDebuggers::FRecordingControls::HandleRemoteSessionsUpdated()
```

[Разбор связанной реализации](symbols-1428.md#sym-1427879)

<a id="sym-1428033"></a>

## UE::TraceBasedDebuggers::FRecordingControls::GetRecordOrStopButton

Source/Runtime/Experimental/TraceBasedDebuggersAnalysis/Public/Widgets/RecordingControls.h, строка 240 · prototype

```
const FSlateBrush * UE::TraceBasedDebuggers::FRecordingControls::GetRecordOrStopButton() const
```

[Разбор связанной реализации](symbols-1428.md#sym-1427870)

<a id="sym-1428034"></a>

## UE::TraceBasedDebuggers::FRecordingControls::HandleRecordingStop

Source/Runtime/Experimental/TraceBasedDebuggersAnalysis/Public/Widgets/RecordingControls.h, строка 242 · prototype

```
void UE::TraceBasedDebuggers::FRecordingControls::HandleRecordingStop(const TSharedPtr<FSessionInfo> & InSessionInfo)
```

[Разбор связанной реализации](symbols-1428.md#sym-1427871)

<a id="sym-1428035"></a>

## UE::TraceBasedDebuggers::FRecordingControls::HandleRecordingStart

Source/Runtime/Experimental/TraceBasedDebuggersAnalysis/Public/Widgets/RecordingControls.h, строка 243 · prototype

```
void UE::TraceBasedDebuggers::FRecordingControls::HandleRecordingStart(const TSharedPtr<FSessionInfo> & InSessionInfo)
```

[Разбор связанной реализации](symbols-1428.md#sym-1427872)

<a id="sym-1428036"></a>

## UE::TraceBasedDebuggers::FRecordingControls::ExecuteAsyncConnectionAttemptTaskWithRetry

Source/Runtime/Experimental/TraceBasedDebuggersAnalysis/Public/Widgets/RecordingControls.h, строка 245 · prototype

```
void UE::TraceBasedDebuggers::FRecordingControls::ExecuteAsyncConnectionAttemptTaskWithRetry(FGuid SessionID,int32 RemainingRetries,const TFunction<bool ()> & InRecordingStartAttemptCallback,const TFunction<void ()> & InRecordingFailedCallback)
```

[Разбор связанной реализации](symbols-1428.md#sym-1427874)

<a id="sym-1428037"></a>

## UE::TraceBasedDebuggers::FRecordingControls::IsRecordingToggleButtonVisible

Source/Runtime/Experimental/TraceBasedDebuggersAnalysis/Public/Widgets/RecordingControls.h, строка 247 · prototype

```
EVisibility UE::TraceBasedDebuggers::FRecordingControls::IsRecordingToggleButtonVisible()
```

[Разбор связанной реализации](symbols-1428.md#sym-1427894)

<a id="sym-1428038"></a>

## UE::TraceBasedDebuggers::FRecordingControls::GetRecordingTimeText

Source/Runtime/Experimental/TraceBasedDebuggersAnalysis/Public/Widgets/RecordingControls.h, строка 249 · prototype

```
FText UE::TraceBasedDebuggers::FRecordingControls::GetRecordingTimeText() const
```

[Разбор связанной реализации](symbols-1428.md#sym-1427913)

<a id="sym-1428039"></a>

## UE::TraceBasedDebuggers::FRecordingControls::PushConnectionAttemptNotification

Source/Runtime/Experimental/TraceBasedDebuggersAnalysis/Public/Widgets/RecordingControls.h, строка 251 · prototype

```
TSharedPtr<SNotificationItem> UE::TraceBasedDebuggers::FRecordingControls::PushConnectionAttemptNotification(const FNotificationInfo & InNotificationInfo)
```

[Разбор связанной реализации](symbols-1428.md#sym-1427914)

<a id="sym-1428040"></a>

## UE::TraceBasedDebuggers::FRecordingControls::UpdateConnectionAttemptNotification

Source/Runtime/Experimental/TraceBasedDebuggersAnalysis/Public/Widgets/RecordingControls.h, строка 252 · prototype

```
void UE::TraceBasedDebuggers::FRecordingControls::UpdateConnectionAttemptNotification(const TSharedPtr<SNotificationItem> & InNotification,int32 AttemptsRemaining)
```

[Разбор связанной реализации](symbols-1428.md#sym-1427915)

<a id="sym-1428041"></a>

## UE::TraceBasedDebuggers::FRecordingControls::HandleConnectionAttemptResult

Source/Runtime/Experimental/TraceBasedDebuggersAnalysis/Public/Widgets/RecordingControls.h, строка 253 · prototype

```
void UE::TraceBasedDebuggers::FRecordingControls::HandleConnectionAttemptResult(FGuid SessionGUID,ELiveConnectionAttemptResult Result,const TSharedPtr<SNotificationItem> & InNotification)
```

[Разбор связанной реализации](symbols-1428.md#sym-1427916)

<a id="sym-1428042"></a>

## UE::TraceBasedDebuggers::FRecordingControls::CancelInFlightConnectionAttempt

Source/Runtime/Experimental/TraceBasedDebuggersAnalysis/Public/Widgets/RecordingControls.h, строка 254 · prototype

```
void UE::TraceBasedDebuggers::FRecordingControls::CancelInFlightConnectionAttempt(const TSharedPtr<FSessionInfo> & SessionInfo)
```

[Разбор связанной реализации](symbols-1428.md#sym-1427878)

<a id="sym-1428043"></a>

## UE::TraceBasedDebuggers::FRecordingControls::GetCurrentSelectedSessionName

Source/Runtime/Experimental/TraceBasedDebuggersAnalysis/Public/Widgets/RecordingControls.h, строка 256 · prototype

```
FText UE::TraceBasedDebuggers::FRecordingControls::GetCurrentSelectedSessionName() const
```

[Разбор связанной реализации](symbols-1428.md#sym-1427859)

<a id="sym-1428044"></a>

## UE::TraceBasedDebuggers::SConnectionStatusBar::SLATE_DECLARE_WIDGET_API

Source/Runtime/Experimental/TraceBasedDebuggersAnalysis/Public/Widgets/SConnectionStatusBar.h, строка 21 · function

```
UE::TraceBasedDebuggers::SConnectionStatusBar::SLATE_DECLARE_WIDGET_API(SConnectionStatusBar,SCompoundWidget,UE_API)
```

Границы Ctags · строки 21–25

```
24 Пустое тело функции.
```

<a id="sym-1428045"></a>

## UE::TraceBasedDebuggers::SConnectionStatusBar::SLATE_END_ARGS

Source/Runtime/Experimental/TraceBasedDebuggersAnalysis/Public/Widgets/SConnectionStatusBar.h, строка 26 · prototype

```
UE::TraceBasedDebuggers::SConnectionStatusBar::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1428046"></a>

## UE::TraceBasedDebuggers::SConnectionStatusBar::GetStateBackgroundIcon

Source/Runtime/Experimental/TraceBasedDebuggersAnalysis/Public/Widgets/SConnectionStatusBar.h, строка 32 · prototype

```
const FSlateBrush * UE::TraceBasedDebuggers::SConnectionStatusBar::GetStateBackgroundIcon() const
```

[Разбор связанной реализации](symbols-1428.md#sym-1427919)

<a id="sym-1428047"></a>

## UE::TraceBasedDebuggers::SConnectionStatusBar::GetTitleText

Source/Runtime/Experimental/TraceBasedDebuggersAnalysis/Public/Widgets/SConnectionStatusBar.h, строка 33 · prototype

```
FText UE::TraceBasedDebuggers::SConnectionStatusBar::GetTitleText() const
```

[Разбор связанной реализации](symbols-1428.md#sym-1427920)

<a id="sym-1428048"></a>

## UE::TraceBasedDebuggers::SConnectionStatusBar::GetTitleToolTipText

Source/Runtime/Experimental/TraceBasedDebuggersAnalysis/Public/Widgets/SConnectionStatusBar.h, строка 34 · prototype

```
FText UE::TraceBasedDebuggers::SConnectionStatusBar::GetTitleToolTipText() const
```

[Разбор связанной реализации](symbols-1428.md#sym-1427921)

<a id="sym-1428049"></a>

## UE::TraceBasedDebuggers::SConnectionStatusBar::GetDownloadIconColor

Source/Runtime/Experimental/TraceBasedDebuggersAnalysis/Public/Widgets/SConnectionStatusBar.h, строка 35 · prototype

```
FSlateColor UE::TraceBasedDebuggers::SConnectionStatusBar::GetDownloadIconColor() const
```

[Разбор связанной реализации](symbols-1428.md#sym-1427922)

<a id="sym-1428050"></a>

## UE::TraceBasedDebuggers::SConnectionStatusBar::GetUploadingIconColor

Source/Runtime/Experimental/TraceBasedDebuggersAnalysis/Public/Widgets/SConnectionStatusBar.h, строка 36 · prototype

```
FSlateColor UE::TraceBasedDebuggers::SConnectionStatusBar::GetUploadingIconColor() const
```

[Разбор связанной реализации](symbols-1428.md#sym-1427923)

<a id="sym-1428051"></a>

## UE::TraceBasedDebuggers::SConnectionStatusBar::GetWaitingIconColor

Source/Runtime/Experimental/TraceBasedDebuggersAnalysis/Public/Widgets/SConnectionStatusBar.h, строка 37 · prototype

```
FSlateColor UE::TraceBasedDebuggers::SConnectionStatusBar::GetWaitingIconColor() const
```

[Разбор связанной реализации](symbols-1428.md#sym-1427924)

<a id="sym-1428052"></a>

## UE::TraceBasedDebuggers::SConnectionStatusBar::GetReadyIconColor

Source/Runtime/Experimental/TraceBasedDebuggersAnalysis/Public/Widgets/SConnectionStatusBar.h, строка 38 · prototype

```
FSlateColor UE::TraceBasedDebuggers::SConnectionStatusBar::GetReadyIconColor() const
```

[Разбор связанной реализации](symbols-1428.md#sym-1427925)

<a id="sym-1428053"></a>

## UE::TraceBasedDebuggers::SConnectionStatusBar::Tick

Source/Runtime/Experimental/TraceBasedDebuggersAnalysis/Public/Widgets/SConnectionStatusBar.h, строка 40 · prototype

```
UE_API void UE::TraceBasedDebuggers::SConnectionStatusBar::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-1428.md#sym-1427926)

<a id="sym-1428054"></a>

## UE::TraceBasedDebuggers::SConnectionStatusBar::UpdateConnectionStatus

Source/Runtime/Experimental/TraceBasedDebuggersAnalysis/Public/Widgets/SConnectionStatusBar.h, строка 42 · prototype

```
void UE::TraceBasedDebuggers::SConnectionStatusBar::UpdateConnectionStatus(double DeltaTime)
```

[Разбор связанной реализации](symbols-1428.md#sym-1427927)

<a id="sym-1428055"></a>

## __anonbf346b520111::SafeInitBounds

Source/Runtime/Experimental/Voronoi/Private/Voronoi/Voronoi.cpp, строка 15 · function

```
FBox __anonbf346b520111::SafeInitBounds(const TArrayView<const FVector> & Points)
```

AST · строки 15–27

```
17 Объявляет — FBox BoundingBox;
18 Вызывает BoundingBox.Init()
19 Перебор — for (const FVector &V : Points)
21   Если (!V.ContainsNaN())
23     Обновляет BoundingBox операцией += с V
26 Возвращает BoundingBox
```

<a id="sym-1428056"></a>

## __anonbf346b520111::PutSites

Source/Runtime/Experimental/Voronoi/Private/Voronoi/Voronoi.cpp, строка 30 · function

```
void __anonbf346b520111::PutSites(voro::container * Container,const TArrayView<const FVector> & Sites,int32 Offset)
```

AST · строки 30–44

```
32 Цикл — for (int i = 0; i < Sites.Num(); i++)
34   Объявляет — const FVector &V = Sites[i];
35   Если (V.ContainsNaN())
37     Вызывает ensureMsgf(false, TEXT("Cannot construct voronoi neighbor for site w/ NaNs in position vector"))
39   Иначе
41     Вызывает Container->put(Offset + i, V.X, V.Y, V.Z)
```

<a id="sym-1428057"></a>

## __anonbf346b520111::PutSitesWithDistanceCheck

Source/Runtime/Experimental/Voronoi/Private/Voronoi/Voronoi.cpp, строка 47 · function

```
int32 __anonbf346b520111::PutSitesWithDistanceCheck(voro::container * Container,const TArrayView<const FVector> & Sites,int32 Offset,double SquaredDistThreshold=1e-4)
```

AST · строки 47–78

```
49 Объявляет — int32 SkippedPts = 0;
50 Объявляет — voro::voro_compute<voro::container> VoroCompute = Container->make_compute();
51 Цикл — for (int i = 0; i < Sites.Num(); i++)
53   Объявляет — const FVector &V = Sites[i];
54   Если (V.ContainsNaN())
56     Операция — SkippedPts++
57     Вызывает ensureMsgf(false, TEXT("Cannot construct voronoi neighbor for site w/ NaNs in position vector"))
59   Иначе
61     Объявляет — double EX, EY, EZ;
62     Объявляет — int ExistingPtID;
63     Если (Container->find_voronoi_cell(V.X, V.Y, V.Z, EX, EY, EZ, ExistingPtID, VoroCompute))
65       Объявляет — double dx = V.X - EX;
66       Объявляет — double dy = V.Y - EY;
67       Объявляет — double dz = V.Z - EZ;
68       Если (dx*dx + dy * dy + dz * dz < SquaredDistThreshold)
70         Операция — SkippedPts++
71         Переходит к следующей итерации — continue;
74     Вызывает Container->put(Offset + i, V.X, V.Y, V.Z)
77 Возвращает SkippedPts
```

<a id="sym-1428058"></a>

## __anonbf346b520111::EmptyVoroContainerInit

Source/Runtime/Experimental/Voronoi/Private/Voronoi/Voronoi.cpp, строка 80 · function

```
TPimplPtr<voro::container> __anonbf346b520111::EmptyVoroContainerInit(int32 ExpectedNumSites,FBox & BoundingBox,double BoundingBoxSlack=VoronoiDefaultBoundingBoxSlack)
```

AST · строки 80–100

```
83 Записывает в BoundingBox значение BoundingBox.ExpandBy(BoundingBoxSlack)
84 Объявляет — FVector BoundingBoxSize = BoundingBox.GetSize();
88 Вызывает ensure(BoundingBoxSize.GetMax() < HUGE_VALF)
90 Объявляет — int GridCellsX, GridCellsY, GridCellsZ;
91 Вызывает voro::guess_optimal(ExpectedNumSites, BoundingBoxSize.X, BoundingBoxSize.Y, BoundingBoxSize.Z, GridCellsX, GridCellsY, GridCellsZ)
93 Объявляет — TPimplPtr<voro::container> Container = MakePimpl<voro::container>( BoundingBox.Min.X, BoundingBox.Max.X, BoundingBox.Min.Y, BoundingBox.Max.Y, BoundingBox.Min.Z, BoundingBox.Max.Z, GridCellsX, GridCellsY, GridCellsZ, false, false, false, 10 );
99 Возвращает Container
```

<a id="sym-1428059"></a>

## __anonbf346b520111::StandardVoroContainerInit

Source/Runtime/Experimental/Voronoi/Private/Voronoi/Voronoi.cpp, строка 102 · function

```
TPimplPtr<voro::container> __anonbf346b520111::StandardVoroContainerInit(const TArrayView<const FVector> & Sites,FBox & BoundingBox,double BoundingBoxSlack=VoronoiDefaultBoundingBoxSlack,double SquaredDistSkipPtThreshold=0.0f)
```

AST · строки 102–117

```
105 Объявляет — TPimplPtr<voro::container> Container = EmptyVoroContainerInit(Sites.Num(), BoundingBox, BoundingBoxSlack);
107 Если (SquaredDistSkipPtThreshold > 0)
109   Вызывает PutSitesWithDistanceCheck(Container.Get(), Sites, 0, SquaredDistSkipPtThreshold)
111 Иначе
113   Вызывает PutSites(Container.Get(), Sites, 0)
116 Возвращает Container
```

<a id="sym-1428060"></a>

## FVoronoiDiagram::~FVoronoiDiagram

Source/Runtime/Experimental/Voronoi/Private/Voronoi/Voronoi.cpp, строка 122 · prototype

```
FVoronoiDiagram::~FVoronoiDiagram()
```

Явное объявление · строки 122–122

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1428061"></a>

## FVoronoiDiagram::FVoronoiDiagram

Source/Runtime/Experimental/Voronoi/Private/Voronoi/Voronoi.cpp, строка 124 · function

```
FVoronoiDiagram::FVoronoiDiagram(const TArrayView<const FVector> & Sites,double ExtraBoundingSpace,double SquaredDistSkipPtThreshold)
```

AST · строки 124–130

```
124 Инициализирует — : NumSites(0), Container(nullptr)
126 Объявляет — FBox BoundingBox = SafeInitBounds(Sites).ExpandBy(FMath::Max(0, ExtraBoundingSpace));
127 Записывает в Container значение StandardVoroContainerInit(Sites, BoundingBox, 0, SquaredDistSkipPtThreshold)
128 Записывает в this->Bounds значение BoundingBox
129 Записывает в NumSites значение Sites.Num()
```

<a id="sym-1428062"></a>

## FVoronoiDiagram::FVoronoiDiagram

Source/Runtime/Experimental/Voronoi/Private/Voronoi/Voronoi.cpp, строка 132 · function

```
FVoronoiDiagram::FVoronoiDiagram(const TArrayView<const FVector> & Sites,const FBox & Bounds,double ExtraBoundingSpace,double SquaredDistSkipPtThreshold)
```

AST · строки 132–138

```
132 Инициализирует — : NumSites(0), Container(nullptr)
134 Объявляет — FBox BoundingBox = Bounds.ExpandBy(FMath::Max(0, ExtraBoundingSpace));
135 Записывает в Container значение StandardVoroContainerInit(Sites, BoundingBox, 0, SquaredDistSkipPtThreshold)
136 Записывает в this->Bounds значение BoundingBox
137 Записывает в NumSites значение Sites.Num()
```

<a id="sym-1428063"></a>

## FVoronoiDiagram::FVoronoiDiagram

Source/Runtime/Experimental/Voronoi/Private/Voronoi/Voronoi.cpp, строка 140 · function

```
FVoronoiDiagram::FVoronoiDiagram(int32 ExpectedNumSites,const FBox & Bounds,double ExtraBoundingSpace)
```

AST · строки 140–145

```
140 Инициализирует — : NumSites(0), Container(nullptr)
142 Объявляет — FBox BoundingBox = Bounds.ExpandBy(FMath::Max(0, ExtraBoundingSpace));
143 Записывает в Container значение EmptyVoroContainerInit(ExpectedNumSites, BoundingBox, 0)
144 Записывает в this->Bounds значение BoundingBox
```

<a id="sym-1428064"></a>

## FVoronoiDiagram::GetBounds

Source/Runtime/Experimental/Voronoi/Private/Voronoi/Voronoi.cpp, строка 148 · function

```
FBox FVoronoiDiagram::GetBounds(const TArrayView<const FVector> & Sites,double ExtraBoundingSpace)
```

AST · строки 148–152

```
150 Объявляет — FBox Bounds = SafeInitBounds(Sites);
151 Возвращает Bounds.ExpandBy(ExtraBoundingSpace)
```

<a id="sym-1428065"></a>

## FVoronoiDiagram::Initialize

Source/Runtime/Experimental/Voronoi/Private/Voronoi/Voronoi.cpp, строка 154 · function

```
void FVoronoiDiagram::Initialize(const TArrayView<const FVector> & Sites,const FBox & BoundsIn,double ExtraBoundingSpace,double SquaredDistSkipPtThreshold)
```

AST · строки 154–160

```
156 Объявляет — FBox BoundingBox = BoundsIn.ExpandBy(FMath::Max(0, ExtraBoundingSpace));
157 Записывает в Container значение StandardVoroContainerInit(Sites, BoundingBox, 0, SquaredDistSkipPtThreshold)
158 Записывает в Bounds значение BoundingBox
159 Записывает в NumSites значение Sites.Num()
```

<a id="sym-1428066"></a>

## VoronoiNeighbors

Source/Runtime/Experimental/Voronoi/Private/Voronoi/Voronoi.cpp, строка 163 · function

```
bool VoronoiNeighbors(const TArrayView<const FVector> & Sites,TArray<TArray<int>> & Neighbors,bool bExcludeBounds,double SquaredDistSkipPtThreshold)
```

AST · строки 163–191

```
165 Объявляет — FBox BoundingBox = SafeInitBounds(Sites);
166 Объявляет — auto Container = StandardVoroContainerInit(Sites, BoundingBox, VoronoiDefaultBoundingBoxSlack, SquaredDistSkipPtThreshold);
167 Объявляет — int32 NumSites = Sites.Num();
169 Вызывает Neighbors.Empty(NumSites)
170 Вызывает Neighbors.SetNum(NumSites, EAllowShrinking::Yes)
172 Объявляет — voro::voro_compute<voro::container> VoroCompute = Container->make_compute();
173 Объявляет — voro::c_loop_all CellIterator(*Container);
174 Объявляет — voro::voronoicell_neighbor cell;
175 Если (CellIterator.start())
177   Тело цикла — do
179     Объявляет — bool bCouldComputeCell = Container->compute_cell(cell, CellIterator, VoroCompute);
180     Вызывает ensureMsgf(bCouldComputeCell, TEXT("Failed to compute a Voronoi cell -- this may indicate sites positioned directly on top of other sites, which is not valid for a Voronoi diagram"))
181     Если (bCouldComputeCell)
183       Объявляет — int id = CellIterator.pid();
185       Вызывает cell.neighborsTArray(Neighbors[id], bExcludeBounds)
177   Условие продолжения — (CellIterator.inc())
190 Возвращает true
```

<a id="sym-1428067"></a>

## GetVoronoiEdges

Source/Runtime/Experimental/Voronoi/Private/Voronoi/Voronoi.cpp, строка 193 · function

```
bool GetVoronoiEdges(const TArrayView<const FVector> & Sites,const FBox & Bounds,TArray<TTuple<FVector,FVector>> & Edges,TArray<int32> & CellMember,double SquaredDistSkipPtThreshold)
```

AST · строки 193–200

```
195 Объявляет — int32 NumSites = Sites.Num();
196 Объявляет — FBox BoundingBox(Bounds);
197 Объявляет — FVoronoiDiagram Diagram(Sites, Bounds, VoronoiDefaultBoundingBoxSlack, SquaredDistSkipPtThreshold);
198 Вызывает Diagram.ComputeCellEdges(Edges, CellMember, Diagram.ApproxSitesPerThreadWithDefault(-1))
199 Возвращает true
```

<a id="sym-1428068"></a>

## FVoronoiDiagram::AddSites

Source/Runtime/Experimental/Voronoi/Private/Voronoi/Voronoi.cpp, строка 204 · function

```
void FVoronoiDiagram::AddSites(const TArrayView<const FVector> & AddSites,double SquaredDistSkipPtThreshold)
```

AST · строки 204–216

```
206 Объявляет — int32 OrigSitesNum = NumSites;
207 Если (SquaredDistSkipPtThreshold > 0)
209   Вызывает PutSitesWithDistanceCheck(Container.Get(), AddSites, OrigSitesNum, SquaredDistSkipPtThreshold)
211 Иначе
213   Вызывает PutSites(Container.Get(), AddSites, OrigSitesNum)
215 Обновляет NumSites операцией += с AddSites.Num()
```

<a id="sym-1428069"></a>

## FVoronoiDiagram::ComputeAllCellsSerial

Source/Runtime/Experimental/Voronoi/Private/Voronoi/Voronoi.cpp, строка 218 · function

```
void FVoronoiDiagram::ComputeAllCellsSerial(TArray<FVoronoiCellInfo> & AllCells)
```

AST · строки 218–245

```
220 Вызывает check(Container)
221 Объявляет — voro::voro_compute<voro::container> VoroCompute = Container->make_compute();
223 Вызывает AllCells.SetNum(NumSites)
225 Объявляет — voro::c_loop_all CellIterator(*Container);
226 Объявляет — voro::voronoicell_neighbor cell;
228 Если (CellIterator.start())
230   Тело цикла — do
232     Объявляет — bool bCouldComputeCell = Container->compute_cell(cell, CellIterator, VoroCompute);
233     Вызывает ensureMsgf(bCouldComputeCell, TEXT("Failed to compute a Voronoi cell -- this may indicate sites positioned directly on top of other sites, which is not valid for a Voronoi diagram"))
234     Если (bCouldComputeCell)
236       Объявляет — int32 id = CellIterator.pid();
237       Объявляет — double x, y, z;
238       Вызывает CellIterator.pos(x, y, z)
240       Объявляет — FVoronoiCellInfo& Cell = AllCells[id];
241       Вызывает cell.extractCellInfo(FVector(x,y,z), Cell.Vertices, Cell.Faces, Cell.Neighbors, Cell.Normals)
230   Условие продолжения — (CellIterator.inc())
```

<a id="sym-1428070"></a>

## FVoronoiDiagram::GetParallelBlockRanges

Source/Runtime/Experimental/Voronoi/Private/Voronoi/Voronoi.cpp, строка 247 · function

```
TArray<int32> FVoronoiDiagram::GetParallelBlockRanges(int32 ApproxSitesPerThread)
```

AST · строки 247–281

```
249 Объявляет — TArray<int32> BlockBounds;
251 Записывает в ApproxSitesPerThread значение ApproxSitesPerThreadWithDefault(ApproxSitesPerThread)
252 Если (ApproxSitesPerThread >= NumSites * 1.5)
254   Вызывает BlockBounds.Add(0)
255   Вызывает BlockBounds.Add(Container->nxyz)
256   Возвращает BlockBounds
259 Вызывает BlockBounds.Reserve(2 + NumSites / ApproxSitesPerThread)
260 Вызывает BlockBounds.Add(0)
261 Объявляет — int32 AccumSites = 0;
262 Цикл — for (int32 ijk = 0; ijk < Container->nxyz; ijk++)
264   Если (AccumSites >= ApproxSitesPerThread)
266     Вызывает BlockBounds.Add(ijk)
267     Записывает в AccumSites значение 0
269   Обновляет AccumSites операцией += с Container->co[ijk]
272 Если (AccumSites < ApproxSitesPerThread * .5)
274   Записывает в BlockBounds.Last() значение Container->nxyz
276 Иначе
278   Вызывает BlockBounds.Add(Container->nxyz)
280 Возвращает BlockBounds
```

<a id="sym-1428071"></a>

## FVoronoiDiagram::ComputeAllCells

Source/Runtime/Experimental/Voronoi/Private/Voronoi/Voronoi.cpp, строка 283 · function

```
void FVoronoiDiagram::ComputeAllCells(TArray<FVoronoiCellInfo> & AllCells,int32 ApproxSitesPerThread)
```

AST · строки 283–322

```
285 Вызывает check(Container)
287 Объявляет — TArray<int32> ChunkBounds = GetParallelBlockRanges(ApproxSitesPerThread);
288 Если (ChunkBounds.Num() < 3)
290   Вызывает ComputeAllCellsSerial(AllCells)
291   Завершает вызов без значения
294 Вызывает AllCells.SetNum(NumSites)
296 Вызывает ParallelFor(ChunkBounds.Num() - 1, [&](int ChunkIdx) { voro::voro_compute<voro::container> VoroCompute = Container->make_compute(); voro::c_loop_block_range CellIterator(*Container); CellIterator.setup_range(ChunkBounds[ChunkIdx], ChunkBounds[ChunkIdx + 1]); voro::voronoicell_neighbor cell; if (!CellIterator.start()) { return; } do { bool bCouldComputeCell = Container->compute_cell(cell, CellIterator, VoroCompute); ensureMsgf(bCouldComputeCell, TEXT("Failed to compute a Voronoi cell -- this may indicate sites positioned directly on top of other sites, which is not valid for a Voronoi diagram")); if (bCouldComputeCell) { int32 id = CellIterator.pid(); double x, y, z; CellIterator.pos(x, y, z); FVoronoiCellInfo& Cell = AllCells[id]; check(Cell.Faces.Num() == 0); // TODO RM cell.extractCellInfo(FVector(x,y,z), Cell.Vertices, Cell.Faces, Cell.Neighbors, Cell.Normals); } } while (CellIterator.inc()); })
```

<a id="sym-1428072"></a>

## FVoronoiDiagram::ComputeAllCells::__anonbf346b520202

Source/Runtime/Experimental/Voronoi/Private/Voronoi/Voronoi.cpp, строка 297 · function

```
FVoronoiDiagram::ComputeAllCells::__anonbf346b520202(int ChunkIdx)
```

Лямбда AST · строки 297–321

```
296 Захват лямбды — [&]
298 Объявляет — voro::voro_compute<voro::container> VoroCompute = Container->make_compute();
299 Объявляет — voro::c_loop_block_range CellIterator(*Container);
300 Вызывает CellIterator.setup_range(ChunkBounds[ChunkIdx], ChunkBounds[ChunkIdx + 1])
301 Объявляет — voro::voronoicell_neighbor cell;
302 Если (!CellIterator.start())
304   Завершает вызов без значения
306 Тело цикла — do
308   Объявляет — bool bCouldComputeCell = Container->compute_cell(cell, CellIterator, VoroCompute);
309   Вызывает ensureMsgf(bCouldComputeCell, TEXT("Failed to compute a Voronoi cell -- this may indicate sites positioned directly on top of other sites, which is not valid for a Voronoi diagram"))
310   Если (bCouldComputeCell)
312     Объявляет — int32 id = CellIterator.pid();
313     Объявляет — double x, y, z;
314     Вызывает CellIterator.pos(x, y, z)
316     Объявляет — FVoronoiCellInfo& Cell = AllCells[id];
317     Вызывает check(Cell.Faces.Num() == 0)
318     Вызывает cell.extractCellInfo(FVector(x,y,z), Cell.Vertices, Cell.Faces, Cell.Neighbors, Cell.Normals)
306 Условие продолжения — (CellIterator.inc())
```

<a id="sym-1428073"></a>

## FVoronoiDiagram::ComputeAllNeighbors

Source/Runtime/Experimental/Voronoi/Private/Voronoi/Voronoi.cpp, строка 324 · function

```
void FVoronoiDiagram::ComputeAllNeighbors(TArray<TArray<int32>> & AllNeighbors,bool bExcludeBounds,int32 ApproxSitesPerThread)
```

AST · строки 324–354

```
326 Вызывает check(Container)
328 Объявляет — TArray<int32> ChunkBounds = GetParallelBlockRanges(ApproxSitesPerThread);
330 Вызывает AllNeighbors.SetNum(NumSites)
332 Вызывает ParallelFor(ChunkBounds.Num() - 1, [&](int ChunkIdx) { voro::voro_compute<voro::container> VoroCompute = Container->make_compute(); voro::c_loop_block_range CellIterator(*Container); CellIterator.setup_range(ChunkBounds[ChunkIdx], ChunkBounds[ChunkIdx + 1]); voro::voronoicell_neighbor cell; if (!CellIterator.start()) { return; } do { bool bCouldComputeCell = Container->compute_cell(cell, CellIterator, VoroCompute); ensureMsgf(bCouldComputeCell, TEXT("Failed to compute a Voronoi cell -- this may indicate sites positioned directly on top of other sites, which is not valid for a Voronoi diagram")); if (bCouldComputeCell) { int32 id = CellIterator.pid(); cell.neighborsTArray(AllNeighbors[id], bExcludeBounds); } } while (CellIterator.inc()); })
```

<a id="sym-1428074"></a>

## FVoronoiDiagram::ComputeAllNeighbors::__anonbf346b520302

Source/Runtime/Experimental/Voronoi/Private/Voronoi/Voronoi.cpp, строка 333 · function

```
FVoronoiDiagram::ComputeAllNeighbors::__anonbf346b520302(int ChunkIdx)
```

Лямбда AST · строки 333–353

```
332 Захват лямбды — [&]
334 Объявляет — voro::voro_compute<voro::container> VoroCompute = Container->make_compute();
335 Объявляет — voro::c_loop_block_range CellIterator(*Container);
336 Вызывает CellIterator.setup_range(ChunkBounds[ChunkIdx], ChunkBounds[ChunkIdx + 1])
337 Объявляет — voro::voronoicell_neighbor cell;
338 Если (!CellIterator.start())
340   Завершает вызов без значения
342 Тело цикла — do
344   Объявляет — bool bCouldComputeCell = Container->compute_cell(cell, CellIterator, VoroCompute);
345   Вызывает ensureMsgf(bCouldComputeCell, TEXT("Failed to compute a Voronoi cell -- this may indicate sites positioned directly on top of other sites, which is not valid for a Voronoi diagram"))
346   Если (bCouldComputeCell)
348     Объявляет — int32 id = CellIterator.pid();
350     Вызывает cell.neighborsTArray(AllNeighbors[id], bExcludeBounds)
342 Условие продолжения — (CellIterator.inc())
```

<a id="sym-1428075"></a>

## FVoronoiDiagram::ComputeCellEdgesSerial

Source/Runtime/Experimental/Voronoi/Private/Voronoi/Voronoi.cpp, строка 356 · function

```
void FVoronoiDiagram::ComputeCellEdgesSerial(TArray<TTuple<FVector,FVector>> & Edges,TArray<int32> & CellMember)
```

AST · строки 356–402

```
358 Вызывает check(Container)
360 Объявляет — TArray<FVector> Vertices;
361 Объявляет — TArray<int32> FacesVertices;
363 Объявляет — voro::c_loop_all CellIterator(*Container);
364 Объявляет — voro::voronoicell cell;
365 Объявляет — voro::voro_compute<voro::container> VoroCompute = Container->make_compute();
367 Если (CellIterator.start())
369   Если (!CellIterator.start())
371     Завершает вызов без значения
373   Тело цикла — do
375     Объявляет — bool bCouldComputeCell = Container->compute_cell(cell, CellIterator, VoroCompute);
376     Вызывает ensureMsgf(bCouldComputeCell, TEXT("Failed to compute a Voronoi cell -- this may indicate sites positioned directly on top of other sites, which is not valid for a Voronoi diagram"))
377     Если (bCouldComputeCell)
379       Объявляет — int32 ID = CellIterator.pid();
380       Объявляет — double X, Y, Z;
381       Вызывает CellIterator.pos(X, Y, Z)
382       Вызывает cell.extractCellInfo(FVector(X, Y, Z), Vertices, FacesVertices)
384       Объявляет — int32 FaceOffset = 0;
385       Цикл — for (size_t ii = 0, ni = FacesVertices.Num(); ii < ni; ii += FacesVertices[ii] + 1)
387         Объявляет — int32 VertCount = FacesVertices[ii];
388         Объявляет — int32 PreviousVertexIndex = FacesVertices[FaceOffset + VertCount];
389         Цикл — for (int32 kk = 0; kk < VertCount; ++kk)
391           Вызывает CellMember.Emplace(ID)
392           Объявляет — int32 VertexIndex = FacesVertices[1 + FaceOffset + kk];
394           Вызывает Edges.Emplace(Vertices[PreviousVertexIndex], Vertices[VertexIndex])
395           Записывает в PreviousVertexIndex значение VertexIndex
397         Обновляет FaceOffset операцией += с VertCount + 1
373   Условие продолжения — (CellIterator.inc())
```

<a id="sym-1428076"></a>

## FVoronoiDiagram::ComputeCellEdges

Source/Runtime/Experimental/Voronoi/Private/Voronoi/Voronoi.cpp, строка 404 · function

```
void FVoronoiDiagram::ComputeCellEdges(TArray<TTuple<FVector,FVector>> & Edges,TArray<int32> & CellMember,int32 ApproxSitesPerThread)
```

AST · строки 404–481

```
406 Вызывает check(Container)
408 Объявляет — TArray<int32> ChunkBounds = GetParallelBlockRanges(ApproxSitesPerThread);
410 Если (ChunkBounds.Num() < 3)
412   Вызывает ComputeCellEdgesSerial(Edges, CellMember)
413   Завершает вызов без значения
416 Операция — struct FChunkOutput { TArray<TTuple<FVector, FVector>> Edges; TArray<int32> CellMember; }
421 Объявляет — TArray<FChunkOutput> ChunkOutputs;
422 Вызывает ChunkOutputs.SetNum(ChunkBounds.Num() - 1)
424 Вызывает ParallelFor(ChunkBounds.Num() - 1, [this, &ChunkOutputs, &ChunkBounds](int ChunkIdx) { FChunkOutput& Chunk = ChunkOutputs[ChunkIdx]; TArray<FVector> Vertices; TArray<int32> FacesVertices; voro::voro_compute<voro::container> VoroCompute = Container->make_compute(); voro::c_loop_block_range CellIterator(*Container); CellIterator.setup_range(ChunkBounds[ChunkIdx], ChunkBounds[ChunkIdx + 1]); voro::voronoicell cell; if (!CellIterator.start()) { return; } do { bool bCouldComputeCell = Container->compute_cell(cell, CellIterator, VoroCompute); ensureMsgf(bCouldComputeCell, TEXT("Failed to compute a Voronoi cell -- this may indicate sites positioned directly on top of other sites, which is not valid for a Voronoi diagram")); if (bCouldComputeCell) { int32 ID = CellIterator.pid(); double X, Y, Z; CellIterator.pos(X, Y, Z); cell.extractCellInfo(FVector(X, Y, Z), Vertices, FacesVertices); int32 FaceOffset = 0; for (size_t ii = 0, ni = FacesVertices.Num(); ii < ni; ii += FacesVertices[ii] + 1) { int32 VertCount = FacesVertices[ii]; int32 PreviousVertexIndex = FacesVertices[FaceOffset + VertCount]; for (int32 kk = 0; kk < VertCount; ++kk) { Chunk.CellMember.Emplace(ID); int32 VertexIndex = FacesVertices[1 + FaceOffset + kk]; // Index of vertex X coordinate in raw coordinates array Chunk.Edges.Emplace(Vertices[PreviousVertexIndex], Vertices[VertexIndex]); PreviousVertexIndex = VertexIndex; } FaceOffset += VertCount + 1; } } } while (CellIterator.inc()); })
468 Объявляет — int ToReserve = 0;
469 Перебор — for (const FChunkOutput& Chunk : ChunkOutputs)
471   Обновляет ToReserve операцией += с Chunk.Edges.Num()
473 Вызывает Edges.Reset(ToReserve)
474 Вызывает CellMember.Reset(ToReserve)
476 Перебор — for (const FChunkOutput& Chunk : ChunkOutputs)
478   Вызывает Edges.Append(Chunk.Edges)
479   Вызывает CellMember.Append(Chunk.CellMember)
```

<a id="sym-1428077"></a>

## FVoronoiDiagram::ComputeCellEdges::__anonbf346b520402

Source/Runtime/Experimental/Voronoi/Private/Voronoi/Voronoi.cpp, строка 425 · function

```
FVoronoiDiagram::ComputeCellEdges::__anonbf346b520402(int ChunkIdx)
```

Лямбда AST · строки 425–466

```
424 Захват лямбды — [this, &ChunkOutputs, &ChunkBounds]
426 Объявляет — FChunkOutput& Chunk = ChunkOutputs[ChunkIdx];
427 Объявляет — TArray<FVector> Vertices;
428 Объявляет — TArray<int32> FacesVertices;
430 Объявляет — voro::voro_compute<voro::container> VoroCompute = Container->make_compute();
431 Объявляет — voro::c_loop_block_range CellIterator(*Container);
432 Вызывает CellIterator.setup_range(ChunkBounds[ChunkIdx], ChunkBounds[ChunkIdx + 1])
433 Объявляет — voro::voronoicell cell;
434 Если (!CellIterator.start())
436   Завершает вызов без значения
438 Тело цикла — do
440   Объявляет — bool bCouldComputeCell = Container->compute_cell(cell, CellIterator, VoroCompute);
441   Вызывает ensureMsgf(bCouldComputeCell, TEXT("Failed to compute a Voronoi cell -- this may indicate sites positioned directly on top of other sites, which is not valid for a Voronoi diagram"))
442   Если (bCouldComputeCell)
444     Объявляет — int32 ID = CellIterator.pid();
445     Объявляет — double X, Y, Z;
446     Вызывает CellIterator.pos(X, Y, Z)
447     Вызывает cell.extractCellInfo(FVector(X, Y, Z), Vertices, FacesVertices)
449     Объявляет — int32 FaceOffset = 0;
450     Цикл — for (size_t ii = 0, ni = FacesVertices.Num(); ii < ni; ii += FacesVertices[ii] + 1)
452       Объявляет — int32 VertCount = FacesVertices[ii];
453       Объявляет — int32 PreviousVertexIndex = FacesVertices[FaceOffset + VertCount];
454       Цикл — for (int32 kk = 0; kk < VertCount; ++kk)
456         Вызывает Chunk.CellMember.Emplace(ID)
457         Объявляет — int32 VertexIndex = FacesVertices[1 + FaceOffset + kk];
459         Вызывает Chunk.Edges.Emplace(Vertices[PreviousVertexIndex], Vertices[VertexIndex])
460         Записывает в PreviousVertexIndex значение VertexIndex
462       Обновляет FaceOffset операцией += с VertCount + 1
438 Условие продолжения — (CellIterator.inc())
```

<a id="sym-1428078"></a>

## FVoronoiDiagram::FindCell

Source/Runtime/Experimental/Voronoi/Private/Voronoi/Voronoi.cpp, строка 483 · function

```
int32 FVoronoiDiagram::FindCell(const FVector & Pos,FVoronoiComputeHelper & ComputeHelper,FVector & OutFoundSite) const
```

AST · строки 483–491

```
485 Вызывает check(Container && ComputeHelper.Compute && &ComputeHelper.Compute->con == Container.Get())
487 Объявляет — int pid;
488 Объявляет — bool found = Container->find_voronoi_cell(Pos.X, Pos.Y, Pos.Z, OutFoundSite.X, OutFoundSite.Y, OutFoundSite.Z, pid, *ComputeHelper.Compute.Get());
490 Возвращает found ? pid : -1
```

<a id="sym-1428079"></a>

## FVoronoiDiagram::GetComputeHelper

Source/Runtime/Experimental/Voronoi/Private/Voronoi/Voronoi.cpp, строка 493 · function

```
FVoronoiComputeHelper FVoronoiDiagram::GetComputeHelper() const
```

AST · строки 493–498

```
495 Объявляет — FVoronoiComputeHelper Helper;
496 Записывает в Helper.Compute значение MakePimpl<voro::voro_compute<voro::container>>(Container->make_compute())
497 Возвращает Helper
```

<a id="sym-1428080"></a>

## FVoronoiPlugin::StartupModule

Source/Runtime/Experimental/Voronoi/Private/Voronoi/VoronoiPlugin.cpp, строка 14 · prototype

```
void FVoronoiPlugin::StartupModule()
```

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-1428081"></a>

## FVoronoiPlugin::ShutdownModule

Source/Runtime/Experimental/Voronoi/Private/Voronoi/VoronoiPlugin.cpp, строка 15 · prototype

```
void FVoronoiPlugin::ShutdownModule()
```

[Разбор связанной реализации](symbols-1429.md#sym-1428083)

<a id="sym-1428082"></a>

## IMPLEMENT_MODULE

Source/Runtime/Experimental/Voronoi/Private/Voronoi/VoronoiPlugin.cpp, строка 18 · function

```
IMPLEMENT_MODULE(FVoronoiPlugin,Voronoi)
```

Границы Ctags · строки 18–23

```
21 Пустое тело функции.
```

<a id="sym-1428083"></a>

## FVoronoiPlugin::ShutdownModule

Source/Runtime/Experimental/Voronoi/Private/Voronoi/VoronoiPlugin.cpp, строка 26 · function

```
void FVoronoiPlugin::ShutdownModule()
```

AST · строки 26–29

```
27 Пустое тело функции.
```

<a id="sym-1428084"></a>

## voro::c_loop_subset::setup_sphere

Source/Runtime/Experimental/Voronoi/Private/voro++/src/c_loops.cc, строка 27 · function

```
void voro::c_loop_subset::setup_sphere(double vx,double vy,double vz,double r,bool bounds_test)
```

AST · строки 27–36

```
28 Если (bounds_test)
28   Записывает в mode значение sphere
28   Записывает в v0 значение vx
28   Записывает в v1 значение vy
28   Записывает в v2 значение vz
28   Записывает в v3 значение r*r
28 Иначе
28   Записывает в mode значение no_check
29 Записывает в ai значение step_int((vx-ax-r)*xsp)
30 Записывает в bi значение step_int((vx-ax+r)*xsp)
31 Записывает в aj значение step_int((vy-ay-r)*ysp)
32 Записывает в bj значение step_int((vy-ay+r)*ysp)
33 Записывает в ak значение step_int((vz-az-r)*zsp)
34 Записывает в bk значение step_int((vz-az+r)*zsp)
35 Вызывает setup_common()
```

<a id="sym-1428085"></a>

## voro::c_loop_subset::setup_intbox

Source/Runtime/Experimental/Voronoi/Private/voro++/src/c_loops.cc, строка 47 · function

```
void voro::c_loop_subset::setup_intbox(int ai_,int bi_,int aj_,int bj_,int ak_,int bk_)
```

AST · строки 47–51

```
48 Записывает в ai значение ai_
48 Записывает в bi значение bi_
48 Записывает в aj значение aj_
48 Записывает в bj значение bj_
48 Записывает в ak значение ak_
48 Записывает в bk значение bk_
49 Записывает в mode значение no_check
50 Вызывает setup_common()
```

<a id="sym-1428086"></a>

## voro::c_loop_subset::setup_common

Source/Runtime/Experimental/Voronoi/Private/voro++/src/c_loops.cc, строка 55 · function

```
void voro::c_loop_subset::setup_common()
```

AST · строки 55–77

```
56 Если (!xperiodic)
57   Если (ai<0)
57     Записывает в ai значение 0
57     Если (bi<0)
57       Записывает в bi значение 0
58   Если (bi>=nx)
58     Записывает в bi значение nx-1
58     Если (ai>=nx)
58       Записывает в ai значение nx-1
60 Если (!yperiodic)
61   Если (aj<0)
61     Записывает в aj значение 0
61     Если (bj<0)
61       Записывает в bj значение 0
62   Если (bj>=ny)
62     Записывает в bj значение ny-1
62     Если (aj>=ny)
62       Записывает в aj значение ny-1
64 Если (!zperiodic)
65   Если (ak<0)
65     Записывает в ak значение 0
65     Если (bk<0)
65       Записывает в bk значение 0
66   Если (bk>=nz)
66     Записывает в bk значение nz-1
66     Если (ak>=nz)
66       Записывает в ak значение nz-1
68 Записывает в ci значение ai
68 Записывает в cj значение aj
68 Записывает в ck значение ak
69 Записывает в di значение i=step_mod(ci,nx)
69 Записывает в apx значение px=step_div(ci,nx)*sx
70 Записывает в dj значение j=step_mod(cj,ny)
70 Записывает в apy значение py=step_div(cj,ny)*sy
71 Записывает в dk значение k=step_mod(ck,nz)
71 Записывает в apz значение pz=step_div(ck,nz)*sz
72 Записывает в inc1 значение di-step_mod(bi,nx)
73 Записывает в inc2 значение nx*(ny+dj-step_mod(bj,ny))+inc1
74 Обновляет inc1 операцией += с nx
75 Записывает в ijk значение di+nx*(dj+ny*dk)
76 Записывает в q значение 0
```

<a id="sym-1428087"></a>

## voro::c_loop_subset::start

Source/Runtime/Experimental/Voronoi/Private/voro++/src/c_loops.cc, строка 82 · function

```
bool voro::c_loop_subset::start()
```

AST · строки 82–89

```
83 Цикл с условием — while(co[ijk]==0)
83   Если (!next_block())
83     Возвращает false
84 Цикл с условием — while(mode!=no_check&&out_of_bounds())
85   Операция — q++
86   Цикл с условием — while(q>=co[ijk])
86     Записывает в q значение 0
86     Если (!next_block())
86       Возвращает false
88 Возвращает true
```

<a id="sym-1428088"></a>

## voro::c_loop_subset::setup_box

Source/Runtime/Experimental/Voronoi/Private/voro++/src/c_loops.cc, строка 101 · function

```
void voro::c_loop_subset::setup_box(double xmin,double xmax,double ymin,double ymax,double zmin,double zmax,bool bounds_test)
```

AST · строки 101–110

```
102 Если (bounds_test)
102   Записывает в mode значение box
102   Записывает в v0 значение xmin
102   Записывает в v1 значение xmax
102   Записывает в v2 значение ymin
102   Записывает в v3 значение ymax
102   Записывает в v4 значение zmin
102   Записывает в v5 значение zmax
102 Иначе
102   Записывает в mode значение no_check
103 Записывает в ai значение step_int((xmin-ax)*xsp)
104 Записывает в bi значение step_int((xmax-ax)*xsp)
105 Записывает в aj значение step_int((ymin-ay)*ysp)
106 Записывает в bj значение step_int((ymax-ay)*ysp)
107 Записывает в ak значение step_int((zmin-az)*zsp)
108 Записывает в bk значение step_int((zmax-az)*zsp)
109 Вызывает setup_common()
```

<a id="sym-1428089"></a>

## voro::c_loop_subset::out_of_bounds

Source/Runtime/Experimental/Voronoi/Private/voro++/src/c_loops.cc, строка 115 · function

```
bool voro::c_loop_subset::out_of_bounds()
```

AST · строки 115–125

```
116 Объявляет — double *pp=p[ijk]+ps*q;
117 Если (mode==sphere)
118   Объявляет — double fx(*pp+px-v0),fy(pp[1]+py-v1),fz(pp[2]+pz-v2);
119   Возвращает fx*fx+fy*fy+fz*fz>v3
120 Иначе
121   Объявляет — double f(*pp+px);
121   Если (f<v0||f>v1)
121     Возвращает true
122   Записывает в f значение pp[1]+py
122   Если (f<v2||f>v3)
122     Возвращает true
123   Записывает в f значение pp[2]+pz
123   Возвращает f<v4||f>v5
```

<a id="sym-1428090"></a>

## voro::c_loop_subset::next_block

Source/Runtime/Experimental/Voronoi/Private/voro++/src/c_loops.cc, строка 129 · function

```
bool voro::c_loop_subset::next_block()
```

AST · строки 129–143

```
130 Если (i<bi)
131   Операция — i++
132   Если (ci<nx-1)
132     Операция — ci++
132     Операция — ijk++
132   Иначе
132     Записывает в ci значение 0
132     Обновляет ijk операцией += с 1-nx
132     Обновляет px операцией += с sx
133   Возвращает true
134 Иначе
134   Если (j<bj)
135     Записывает в i значение ai
135     Записывает в ci значение di
135     Записывает в px значение apx
135     Операция — j++
136     Если (cj<ny-1)
136       Операция — cj++
136       Обновляет ijk операцией += с inc1
136     Иначе
136       Записывает в cj значение 0
136       Обновляет ijk операцией += с inc1-nxy
136       Обновляет py операцией += с sy
137     Возвращает true
138   Иначе
138     Если (k<bk)
139       Записывает в i значение ai
139       Записывает в ci значение di
139       Записывает в j значение aj
139       Записывает в cj значение dj
139       Записывает в px значение apx
139       Записывает в py значение apy
139       Операция — k++
140       Если (ck<nz-1)
140         Операция — ck++
140         Обновляет ijk операцией += с inc2
140       Иначе
140         Записывает в ck значение 0
140         Обновляет ijk операцией += с inc2-nxyz
140         Обновляет pz операцией += с sz
141       Возвращает true
142     Иначе
142       Возвращает false
```

<a id="sym-1428091"></a>

## voro::particle_order::add_ordering_memory

Source/Runtime/Experimental/Voronoi/Private/voro++/src/c_loops.cc, строка 146 · function

```
void voro::particle_order::add_ordering_memory()
```

AST · строки 146–151

```
147 Объявляет — int *no=new int[size_t(size)<<2],*nop=no,*opp=o;
148 Цикл с условием — while(opp<op)
148   Записывает в *(nop++) значение *(opp++)
149 Операция — delete [] o
150 Обновляет size операцией <<= с 1
150 Записывает в o значение no
150 Записывает в op значение nop
```

<a id="sym-1428092"></a>

## voro::particle_order::particle_order

Source/Runtime/Experimental/Voronoi/Private/voro++/src/c_loops.hh, строка 58 · function

```
voro::particle_order::particle_order(int init_size=init_ordering_size)
```

AST · строки 58–59

```
59 Инициализирует — : o(new int[size_t(init_size)<<1]),op(o),size(init_size)
59 Пустое тело функции.
```

<a id="sym-1428093"></a>

## voro::particle_order::~particle_order

Source/Runtime/Experimental/Voronoi/Private/voro++/src/c_loops.hh, строка 62 · function

```
voro::particle_order::~particle_order()
```

AST · строки 62–64

```
63 Операция — delete [] o
```

<a id="sym-1428094"></a>

## voro::particle_order::add

Source/Runtime/Experimental/Voronoi/Private/voro++/src/c_loops.hh, строка 70 · function

```
void voro::particle_order::add(int ijk,int q)
```

AST · строки 70–73

```
71 Если (op==o+size)
71   Вызывает add_ordering_memory()
72 Записывает в *(op++) значение ijk
72 Записывает в *(op++) значение q
```

<a id="sym-1428095"></a>

## voro::particle_order::add_ordering_memory

Source/Runtime/Experimental/Voronoi/Private/voro++/src/c_loops.hh, строка 75 · prototype

```
void voro::particle_order::add_ordering_memory()
```

[Разбор связанной реализации](symbols-1429.md#sym-1428091)

<a id="sym-1428096"></a>

## voro::c_loop_base::c_loop_base

Source/Runtime/Experimental/Voronoi/Private/voro++/src/c_loops.hh, строка 131 · function

```
voro::c_loop_base::c_loop_base(c_class & con)
```

AST · строки 131–133

```
131 Инициализирует — : nx(con.nx), ny(con.ny), nz(con.nz), nxy(con.nxy), nxyz(con.nxyz), ps(con.ps), p(con.p), id(con.id), co(con.co)
133 Пустое тело функции.
```

<a id="sym-1428097"></a>

## voro::c_loop_base::pos

Source/Runtime/Experimental/Voronoi/Private/voro++/src/c_loops.hh, строка 137 · function

```
void voro::c_loop_base::pos(double & x,double & y,double & z)
```

AST · строки 137–140

```
138 Объявляет — double *pp=p[ijk]+ps*q;
139 Записывает в x значение *(pp++)
139 Записывает в y значение *(pp++)
139 Записывает в z значение *pp
```

<a id="sym-1428098"></a>

## voro::c_loop_base::pos

Source/Runtime/Experimental/Voronoi/Private/voro++/src/c_loops.hh, строка 148 · function

```
void voro::c_loop_base::pos(int & pid,double & x,double & y,double & z,double & r)
```

AST · строки 148–153

```
149 Записывает в pid значение id[ijk][q]
150 Объявляет — double *pp=p[ijk]+ps*q;
151 Записывает в x значение *(pp++)
151 Записывает в y значение *(pp++)
151 Записывает в z значение *pp
152 Записывает в r значение ps==3?default_radius:*(++pp)
```

<a id="sym-1428099"></a>

## voro::c_loop_base::x

Source/Runtime/Experimental/Voronoi/Private/voro++/src/c_loops.hh, строка 156 · function

```
double voro::c_loop_base::x()
```

AST · строки 156–156

```
156 Возвращает p[ijk][ps*q]
```

<a id="sym-1428100"></a>

## voro::c_loop_base::y

Source/Runtime/Experimental/Voronoi/Private/voro++/src/c_loops.hh, строка 159 · function

```
double voro::c_loop_base::y()
```

AST · строки 159–159

```
159 Возвращает p[ijk][ps*q+1]
```

<a id="sym-1428101"></a>

## voro::c_loop_base::z

Source/Runtime/Experimental/Voronoi/Private/voro++/src/c_loops.hh, строка 162 · function

```
double voro::c_loop_base::z()
```

AST · строки 162–162

```
162 Возвращает p[ijk][ps*q+2]
```

<a id="sym-1428102"></a>

## voro::c_loop_base::pid

Source/Runtime/Experimental/Voronoi/Private/voro++/src/c_loops.hh, строка 165 · function

```
int voro::c_loop_base::pid()
```

AST · строки 165–165

```
165 Возвращает id[ijk][q]
```

<a id="sym-1428103"></a>

## voro::c_loop_all::c_loop_all

Source/Runtime/Experimental/Voronoi/Private/voro++/src/c_loops.hh, строка 178 · function

```
voro::c_loop_all::c_loop_all(c_class & con)
```

AST · строки 178–178

```
178 Инициализирует — : c_loop_base(con)
178 Пустое тело функции.
```

<a id="sym-1428104"></a>

## voro::c_loop_all::start

Source/Runtime/Experimental/Voronoi/Private/voro++/src/c_loops.hh, строка 182 · function

```
bool voro::c_loop_all::start()
```

AST · строки 182–186

```
183 Записывает в i значение j=k=ijk=q=0
184 Цикл с условием — while(co[ijk]==0)
184   Если (!next_block())
184     Возвращает false
185 Возвращает true
```

<a id="sym-1428105"></a>

## voro::c_loop_all::inc

Source/Runtime/Experimental/Voronoi/Private/voro++/src/c_loops.hh, строка 190 · function

```
bool voro::c_loop_all::inc()
```

AST · строки 190–199

```
191 Операция — q++
192 Если (q>=co[ijk])
193   Записывает в q значение 0
194   Тело цикла — do
195     Если (!next_block())
195       Возвращает false
194   Условие продолжения — (co[ijk]==0)
198 Возвращает true
```

<a id="sym-1428106"></a>

## voro::c_loop_all::next_block

Source/Runtime/Experimental/Voronoi/Private/voro++/src/c_loops.hh, строка 205 · function

```
bool voro::c_loop_all::next_block()
```

AST · строки 205–216

```
206 Операция — ijk++
207 Операция — i++
208 Если (i==nx)
209   Записывает в i значение 0
209   Операция — j++
210   Если (j==ny)
211     Записывает в j значение 0
211     Операция — k++
212     Если (ijk==nxyz)
212       Возвращает false
215 Возвращает true
```

<a id="sym-1428107"></a>

## voro::c_loop_block_range::c_loop_block_range

Source/Runtime/Experimental/Voronoi/Private/voro++/src/c_loops.hh, строка 228 · function

```
voro::c_loop_block_range::c_loop_block_range(c_class & con)
```

AST · строки 228–228

```
228 Инициализирует — : c_loop_base(con)
228 Пустое тело функции.
```

<a id="sym-1428108"></a>

## voro::c_loop_block_range::start

Source/Runtime/Experimental/Voronoi/Private/voro++/src/c_loops.hh, строка 232 · function

```
bool voro::c_loop_block_range::start()
```

AST · строки 232–242

```
233 Записывает в ijk значение ijk_start
234 Вызывает checkSlow(ijk >= 0 && ijk < nxyz)
235 Записывает в k значение ijk / nxy
236 Объявляет — int ijkt = ijk - nxy * k;
237 Записывает в j значение ijkt / nx
238 Записывает в i значение ijkt - j * nx
239 Записывает в q значение 0
240 Цикл с условием — while(co[ijk]==0)
240   Если (!next_block())
240     Возвращает false
241 Возвращает true
```

<a id="sym-1428109"></a>

## voro::c_loop_block_range::setup_range

Source/Runtime/Experimental/Voronoi/Private/voro++/src/c_loops.hh, строка 243 · function

```
void voro::c_loop_block_range::setup_range(int ijk_start_in,int ijk_stop_in)
```

AST · строки 243–250

```
245 Записывает в ijk_start значение ijk_start_in
246 Записывает в ijk_stop значение ijk_stop_in
248 Вызывает check(ijk_start >= 0 && ijk_start < nxyz && ijk_stop >= 0 && ijk_stop <= nxyz)
249 Вызывает checkSlow(ijk_start < ijk_stop)
```

<a id="sym-1428110"></a>

## voro::c_loop_block_range::inc

Source/Runtime/Experimental/Voronoi/Private/voro++/src/c_loops.hh, строка 254 · function

```
bool voro::c_loop_block_range::inc()
```

AST · строки 254–263

```
255 Операция — q++
256 Если (q>=co[ijk])
257   Записывает в q значение 0
258   Тело цикла — do
259     Если (!next_block())
259       Возвращает false
258   Условие продолжения — (co[ijk]==0)
262 Возвращает true
```

<a id="sym-1428111"></a>

## voro::c_loop_block_range::next_block

Source/Runtime/Experimental/Voronoi/Private/voro++/src/c_loops.hh, строка 271 · function

```
bool voro::c_loop_block_range::next_block()
```

AST · строки 271–282

```
272 Операция — ijk++
273 Если (ijk >= ijk_stop)
273   Возвращает false
274 Операция — i++
275 Если (i==nx)
276   Записывает в i значение 0
276   Операция — j++
277   Если (j==ny)
278     Записывает в j значение 0
278     Операция — k++
281 Возвращает true
```

<a id="sym-1428112"></a>

## voro::c_loop_subset::c_loop_subset

Source/Runtime/Experimental/Voronoi/Private/voro++/src/c_loops.hh, строка 301 · function

```
voro::c_loop_subset::c_loop_subset(c_class & con)
```

AST · строки 301–303

```
301 Инициализирует — : c_loop_base(con), ax(con.ax), ay(con.ay), az(con.az), sx(con.bx-ax), sy(con.by-ay), sz(con.bz-az), xsp(con.xsp), ysp(con.ysp), zsp(con.zsp), xperiodic(con.xperiodic), yperiodic(con.yperiodic), zperiodic(con.zperiodic)
303 Пустое тело функции.
```

<a id="sym-1428113"></a>

## voro::c_loop_subset::setup_sphere

Source/Runtime/Experimental/Voronoi/Private/voro++/src/c_loops.hh, строка 304 · prototype

```
void voro::c_loop_subset::setup_sphere(double vx,double vy,double vz,double r,bool bounds_test=true)
```

[Разбор связанной реализации](symbols-1429.md#sym-1428084)

<a id="sym-1428114"></a>

## voro::c_loop_subset::setup_box

Source/Runtime/Experimental/Voronoi/Private/voro++/src/c_loops.hh, строка 305 · prototype

```
void voro::c_loop_subset::setup_box(double xmin,double xmax,double ymin,double ymax,double zmin,double zmax,bool bounds_test=true)
```

[Разбор связанной реализации](symbols-1429.md#sym-1428088)

<a id="sym-1428115"></a>

## voro::c_loop_subset::setup_intbox

Source/Runtime/Experimental/Voronoi/Private/voro++/src/c_loops.hh, строка 306 · prototype

```
void voro::c_loop_subset::setup_intbox(int ai_,int bi_,int aj_,int bj_,int ak_,int bk_)
```

[Разбор связанной реализации](symbols-1429.md#sym-1428085)

<a id="sym-1428116"></a>

## voro::c_loop_subset::start

Source/Runtime/Experimental/Voronoi/Private/voro++/src/c_loops.hh, строка 307 · prototype

```
bool voro::c_loop_subset::start()
```

[Разбор связанной реализации](symbols-1429.md#sym-1428087)

<a id="sym-1428117"></a>

## voro::c_loop_subset::inc

Source/Runtime/Experimental/Voronoi/Private/voro++/src/c_loops.hh, строка 311 · function

```
bool voro::c_loop_subset::inc()
```

AST · строки 311–317

```
312 Тело цикла — do
313   Операция — q++
314   Цикл с условием — while(q>=co[ijk])
314     Записывает в q значение 0
314     Если (!next_block())
314       Возвращает false
312 Условие продолжения — (mode!=no_check&&out_of_bounds())
316 Возвращает true
```

<a id="sym-1428118"></a>

## voro::c_loop_subset::step_mod

Source/Runtime/Experimental/Voronoi/Private/voro++/src/c_loops.hh, строка 325 · function

```
int voro::c_loop_subset::step_mod(int a,int b) const
```

AST · строки 325–325

```
325 Возвращает a>=0?a%b:b-1-(b-1-a)%b
```

<a id="sym-1428119"></a>

## voro::c_loop_subset::step_div

Source/Runtime/Experimental/Voronoi/Private/voro++/src/c_loops.hh, строка 326 · function

```
int voro::c_loop_subset::step_div(int a,int b) const
```

AST · строки 326–326

```
326 Возвращает a>=0?a/b:-1+(a+1)/b
```

<a id="sym-1428120"></a>

## voro::c_loop_subset::step_int

Source/Runtime/Experimental/Voronoi/Private/voro++/src/c_loops.hh, строка 327 · function

```
int voro::c_loop_subset::step_int(double a) const
```

AST · строки 327–327

```
327 Возвращает a<0?int(a)-1:int(a)
```

<a id="sym-1428121"></a>

## voro::c_loop_subset::setup_common

Source/Runtime/Experimental/Voronoi/Private/voro++/src/c_loops.hh, строка 328 · prototype

```
void voro::c_loop_subset::setup_common()
```

[Разбор связанной реализации](symbols-1429.md#sym-1428086)

<a id="sym-1428122"></a>

## voro::c_loop_subset::next_block

Source/Runtime/Experimental/Voronoi/Private/voro++/src/c_loops.hh, строка 329 · prototype

```
bool voro::c_loop_subset::next_block()
```

[Разбор связанной реализации](symbols-1429.md#sym-1428090)

<a id="sym-1428123"></a>

## voro::c_loop_subset::out_of_bounds

Source/Runtime/Experimental/Voronoi/Private/voro++/src/c_loops.hh, строка 330 · prototype

```
bool voro::c_loop_subset::out_of_bounds()
```

[Разбор связанной реализации](symbols-1429.md#sym-1428089)

<a id="sym-1428124"></a>

## voro::c_loop_order::c_loop_order

Source/Runtime/Experimental/Voronoi/Private/voro++/src/c_loops.hh, строка 355 · function

```
voro::c_loop_order::c_loop_order(c_class & con,particle_order & vo_)
```

AST · строки 355–356

```
356 Инициализирует — : c_loop_base(con), vo(vo_), nx(con.nx), nxy(con.nxy)
356 Пустое тело функции.
```

<a id="sym-1428125"></a>

## voro::c_loop_order::start

Source/Runtime/Experimental/Voronoi/Private/voro++/src/c_loops.hh, строка 360 · function

```
bool voro::c_loop_order::start()
```

AST · строки 360–367

```
361 Записывает в cp значение vo.o
361 Записывает в op значение vo.op
362 Если (cp!=op)
363   Записывает в ijk значение *(cp++)
363   Вызывает decode()
364   Записывает в q значение *(cp++)
365   Возвращает true
366 Иначе
366   Возвращает false
```

<a id="sym-1428126"></a>

## voro::c_loop_order::inc

Source/Runtime/Experimental/Voronoi/Private/voro++/src/c_loops.hh, строка 371 · function

```
bool voro::c_loop_order::inc()
```

AST · строки 371–376

```
372 Если (cp==op)
372   Возвращает false
373 Записывает в ijk значение *(cp++)
373 Вызывает decode()
374 Записывает в q значение *(cp++)
375 Возвращает true
```

<a id="sym-1428127"></a>

## voro::c_loop_order::decode

Source/Runtime/Experimental/Voronoi/Private/voro++/src/c_loops.hh, строка 384 · function

```
void voro::c_loop_order::decode()
```

AST · строки 384–389

```
385 Записывает в k значение ijk/nxy
386 Объявляет — int ijkt=ijk-nxy*k;
387 Записывает в j значение ijkt/nx
388 Записывает в i значение ijkt-j*nx
```

<a id="sym-1428128"></a>

## voro::c_loop_all_periodic::c_loop_all_periodic

Source/Runtime/Experimental/Voronoi/Private/voro++/src/c_loops.hh, строка 404 · function

```
voro::c_loop_all_periodic::c_loop_all_periodic(c_class & con)
```

AST · строки 404–405

```
404 Инициализирует — : c_loop_base(con), ey(con.ey), ez(con.ez), wy(con.wy), wz(con.wz), ijk0(nx*(ey+con.oy*ez)), inc2(2*nx*con.ey+1)
405 Пустое тело функции.
```

<a id="sym-1428129"></a>

## voro::c_loop_all_periodic::start

Source/Runtime/Experimental/Voronoi/Private/voro++/src/c_loops.hh, строка 409 · function

```
bool voro::c_loop_all_periodic::start()
```

AST · строки 409–417

```
410 Записывает в i значение 0
411 Записывает в j значение ey
412 Записывает в k значение ez
413 Записывает в ijk значение ijk0
414 Записывает в q значение 0
415 Цикл с условием — while(co[ijk]==0)
415   Если (!next_block())
415     Возвращает false
416 Возвращает true
```

<a id="sym-1428130"></a>

## voro::c_loop_all_periodic::inc

Source/Runtime/Experimental/Voronoi/Private/voro++/src/c_loops.hh, строка 421 · function

```
bool voro::c_loop_all_periodic::inc()
```

AST · строки 421–430

```
422 Операция — q++
423 Если (q>=co[ijk])
424   Записывает в q значение 0
425   Тело цикла — do
426     Если (!next_block())
426       Возвращает false
425   Условие продолжения — (co[ijk]==0)
429 Возвращает true
```

<a id="sym-1428131"></a>

## voro::c_loop_all_periodic::next_block

Source/Runtime/Experimental/Voronoi/Private/voro++/src/c_loops.hh, строка 454 · function

```
bool voro::c_loop_all_periodic::next_block()
```

AST · строки 454–465

```
455 Операция — i++
456 Если (i==nx)
457   Записывает в i значение 0
457   Операция — j++
458   Если (j==wy)
459     Записывает в j значение ey
459     Операция — k++
460     Если (k==wz)
460       Возвращает false
461     Обновляет ijk операцией += с inc2
462   Иначе
462     Операция — ijk++
463 Иначе
463   Операция — ijk++
464 Возвращает true
```

<a id="sym-1428132"></a>

## voro::c_loop_order_periodic::c_loop_order_periodic

Source/Runtime/Experimental/Voronoi/Private/voro++/src/c_loops.hh, строка 490 · function

```
voro::c_loop_order_periodic::c_loop_order_periodic(c_class & con,particle_order & vo_)
```

AST · строки 490–491

```
491 Инициализирует — : c_loop_base(con), vo(vo_), nx(con.nx), oxy(con.nx*con.oy)
491 Пустое тело функции.
```

<a id="sym-1428133"></a>

## voro::c_loop_order_periodic::start

Source/Runtime/Experimental/Voronoi/Private/voro++/src/c_loops.hh, строка 495 · function

```
bool voro::c_loop_order_periodic::start()
```

AST · строки 495–502

```
496 Записывает в cp значение vo.o
496 Записывает в op значение vo.op
497 Если (cp!=op)
498   Записывает в ijk значение *(cp++)
498   Вызывает decode()
499   Записывает в q значение *(cp++)
500   Возвращает true
501 Иначе
501   Возвращает false
```

<a id="sym-1428134"></a>

## voro::c_loop_order_periodic::inc

Source/Runtime/Experimental/Voronoi/Private/voro++/src/c_loops.hh, строка 506 · function

```
bool voro::c_loop_order_periodic::inc()
```

AST · строки 506–511

```
507 Если (cp==op)
507   Возвращает false
508 Записывает в ijk значение *(cp++)
508 Вызывает decode()
509 Записывает в q значение *(cp++)
510 Возвращает true
```

<a id="sym-1428135"></a>

## voro::c_loop_order_periodic::decode

Source/Runtime/Experimental/Voronoi/Private/voro++/src/c_loops.hh, строка 519 · function

```
void voro::c_loop_order_periodic::decode()
```

AST · строки 519–524

```
520 Записывает в k значение ijk/oxy
521 Объявляет — int ijkt=ijk-oxy*k;
522 Записывает в j значение ijkt/nx
523 Записывает в i значение ijkt-j*nx
```

<a id="sym-1428136"></a>

## voro::voronoicell_base::voronoicell_base

Source/Runtime/Experimental/Voronoi/Private/voro++/src/cell.cc, строка 27 · function

```
voro::voronoicell_base::voronoicell_base()
```

AST · строки 27–47

```
27 Инициализирует — : current_vertices(init_vertices), current_vertex_order(init_vertex_order), current_delete_size(init_delete_size), current_delete2_size(init_delete2_size), ed(new int*[current_vertices]), nu(new int[current_vertices]), pts(new double[3*current_vertices]), mem(new int[current_vertex_order]), mec(new int[current_vertex_order]), mep(new int*[current_vertex_order]), ds(new int[current_delete_size]), stacke(ds+current_delete_size), ds2(new int[current_delete2_size]), stacke2(ds2+current_delete_size), current_marginal(init_marginal), marg(new int[current_marginal])
36 Объявляет — int i;
37 Цикл — for(i=0;i<3;i++)
38   Записывает в mem[i] значение init_n_vertices
38   Записывает в mec[i] значение 0
39   Записывает в mep[i] значение new int[init_n_vertices*((i<<1)+1)]
41 Записывает в mem[3] значение init_3_vertices
41 Записывает в mec[3] значение 0
42 Записывает в mep[3] значение new int[init_3_vertices*7]
43 Цикл — for(i=4;i<current_vertex_order;i++)
44   Записывает в mem[i] значение init_n_vertices
44   Записывает в mec[i] значение 0
45   Записывает в mep[i] значение new int[init_n_vertices*((i<<1)+1)]
```

<a id="sym-1428137"></a>

## voro::voronoicell_base::~voronoicell_base

Source/Runtime/Experimental/Voronoi/Private/voro++/src/cell.cc, строка 50 · function

```
voro::voronoicell_base::~voronoicell_base()
```

AST · строки 50–57

```
51 Цикл — for(int i=current_vertex_order-1;i>=0;i--)
51   Если (mem[i]>0)
51     Операция — delete [] mep[i]
52 Операция — delete [] marg
53 Операция — delete [] ds2
53 Операция — delete [] ds
54 Операция — delete [] mep
54 Операция — delete [] mec
55 Операция — delete [] mem
55 Операция — delete [] pts
56 Операция — delete [] nu
56 Операция — delete [] ed
```

<a id="sym-1428138"></a>

## voro::voronoicell_base::check_memory_for_copy

Source/Runtime/Experimental/Voronoi/Private/voro++/src/cell.cc, строка 63 · function

```
void voro::voronoicell_base::check_memory_for_copy(vc_class & vc,voronoicell_base * vb)
```

AST · строки 63–67

```
64 Цикл с условием — while(current_vertex_order<vb->current_vertex_order)
64   Вызывает add_memory_vorder(vc)
65 Цикл — for(int i=0;i<current_vertex_order;i++)
65   Цикл с условием — while(mem[i]<vb->mec[i])
65     Вызывает add_memory(vc,i,ds2)
66 Цикл с условием — while(current_vertices<vb->p)
66   Вызывает add_memory_vertices(vc)
```

<a id="sym-1428139"></a>

## voro::voronoicell_base::copy

Source/Runtime/Experimental/Voronoi/Private/voro++/src/cell.cc, строка 72 · function

```
void voro::voronoicell_base::copy(voronoicell_base * vb)
```

AST · строки 72–82

```
73 Объявляет — int i,j;
74 Записывает в p значение vb->p
74 Записывает в up значение 0
75 Цикл — for(i=0;i<current_vertex_order;i++)
76   Записывает в mec[i] значение vb->mec[i]
77   Цикл — for(j=0;j<mec[i]*(2*i+1);j++)
77     Записывает в mep[i][j] значение vb->mep[i][j]
78   Цикл — for(j=0;j<mec[i]*(2*i+1);j+=2*i+1)
78     Записывает в ed[mep[i][j+2*i]] значение mep[i]+j
80 Цикл — for(i=0;i<p;i++)
80   Записывает в nu[i] значение vb->nu[i]
81 Цикл — for(i=0;i<3*p;i++)
81   Записывает в pts[i] значение vb->pts[i]
```

<a id="sym-1428140"></a>

## voro::voronoicell_neighbor::operator =

Source/Runtime/Experimental/Voronoi/Private/voro++/src/cell.cc, строка 87 · function

```
void voro::voronoicell_neighbor::operator =(voronoicell & c)
```

AST · строки 87–95

```
88 Объявляет — voronoicell_base *vb=((voronoicell_base*) &c);
89 Вызывает check_memory_for_copy(*this,vb)
89 Вызывает copy(vb)
90 Объявляет — int i,j;
91 Цикл — for(i=0;i<c.current_vertex_order;i++)
92   Цикл — for(j=0;j<c.mec[i]*i;j++)
92     Записывает в mne[i][j] значение 0
93   Цикл — for(j=0;j<c.mec[i];j++)
93     Записывает в ne[c.mep[i][(2*i+1)*j+2*i]] значение mne[i]+(j*i)
```

<a id="sym-1428141"></a>

## voro::voronoicell_neighbor::operator =

Source/Runtime/Experimental/Voronoi/Private/voro++/src/cell.cc, строка 100 · function

```
void voro::voronoicell_neighbor::operator =(voronoicell_neighbor & c)
```

AST · строки 100–108

```
101 Объявляет — voronoicell_base *vb=((voronoicell_base*) &c);
102 Вызывает check_memory_for_copy(*this,vb)
102 Вызывает copy(vb)
103 Объявляет — int i,j;
104 Цикл — for(i=0;i<c.current_vertex_order;i++)
105   Цикл — for(j=0;j<c.mec[i]*i;j++)
105     Записывает в mne[i][j] значение c.mne[i][j]
106   Цикл — for(j=0;j<c.mec[i];j++)
106     Записывает в ne[c.mep[i][(2*i+1)*j+2*i]] значение mne[i]+(j*i)
```

<a id="sym-1428142"></a>

## voro::voronoicell_base::translate

Source/Runtime/Experimental/Voronoi/Private/voro++/src/cell.cc, строка 112 · function

```
void voro::voronoicell_base::translate(double x,double y,double z)
```

AST · строки 112–118

```
113 Обновляет x операцией *= с 2
113 Обновляет y операцией *= с 2
113 Обновляет z операцией *= с 2
114 Объявляет — double *ptsp=pts;
115 Цикл с условием — while(ptsp<pts+3*p)
116   Записывает в *(ptsp++) значение x
116   Записывает в *(ptsp++) значение y
116   Записывает в *(ptsp++) значение z
```

<a id="sym-1428143"></a>

## voro::voronoicell_base::add_memory

Source/Runtime/Experimental/Voronoi/Private/voro++/src/cell.cc, строка 132 · function

```
void voro::voronoicell_base::add_memory(vc_class & vc,int i,int * stackp2)
```

AST · строки 132–178

```
133 Объявляет — int s=(i<<1)+1;
134 Если (mem[i]==0)
135   Вызывает vc.n_allocate(i,init_n_vertices)
136   Записывает в mep[i] значение new int[init_n_vertices*s]
137   Записывает в mem[i] значение init_n_vertices
138   Ветка препроцессора — #if VOROPP_VERBOSE >=2
139     Вызывает fprintf(stderr,"Order %d vertex memory created\n",i)
141 Иначе
142   Объявляет — int j=0,k,*l;
143   Обновляет mem[i] операцией <<= с 1
144   Если (mem[i]>max_n_vertices)
144     Вызывает voro_fatal_error("Point memory allocation exceeded absolute maximum",VOROPP_MEMORY_ERROR)
145   Ветка препроцессора — #if VOROPP_VERBOSE >=2
146     Вызывает fprintf(stderr,"Order %d vertex memory scaled up to %d\n",i,mem[i])
148   Вызывает check(mem[i] > 1 && s > 1)
149   Записывает в l значение new int[s*mem[i]]
150   Объявляет — int m=0;
151   Вызывает vc.n_allocate_aux1(i)
152   Цикл с условием — while(j<s*mec[i])
153     Записывает в k значение mep[i][j+(i<<1)]
154     Если (k>=0)
155       Записывает в ed[k] значение l+j
156       Вызывает vc.n_set_to_aux1_offset(k,m)
157     Иначе
158       Объявляет — int *dsp;
159       Цикл — for(dsp=ds2;dsp<stackp2;dsp++)
160         Если (ed[*dsp]==mep[i]+j)
161           Записывает в ed[*dsp] значение l+j
162           Вызывает vc.n_set_to_aux1_offset(*dsp,m)
163           Выходит из ближайшего цикла или switch — break;
166       Если (dsp==stackp2)
166         Вызывает voro_fatal_error("Couldn't relocate dangling pointer",VOROPP_INTERNAL_ERROR)
167       Ветка препроцессора — #if VOROPP_VERBOSE >=3
168         Вызывает fputs("Relocated dangling pointer",stderr)
171     Цикл — for(k=0;k<s;k++,j++)
171       Записывает в l[j] значение mep[i][j]
172     Цикл — for(k=0;k<i;k++,m++)
172       Вызывает vc.n_copy_to_aux1(i,m)
174   Операция — delete [] mep[i]
175   Записывает в mep[i] значение l
176   Вызывает vc.n_switch_to_aux1(i)
```

<a id="sym-1428144"></a>

## voro::voronoicell_base::add_memory_vertices

Source/Runtime/Experimental/Voronoi/Private/voro++/src/cell.cc, строка 186 · function

```
void voro::voronoicell_base::add_memory_vertices(vc_class & vc)
```

AST с фрагментами · строки 186–204

```
187 Объявляет — int i=(current_vertices<<1),j,**pp,*pnu;
188 Если (i>max_vertices)
188   Вызывает voro_fatal_error("Vertex memory allocation exceeded absolute maximum",VOROPP_MEMORY_ERROR)
189 Ветка препроцессора — #if VOROPP_VERBOSE >=2
190   Вызывает fprintf(stderr,"Vertex memory scaled up to %d\n",i)
192 Объявляет — double *ppts;
193 Записывает в pp значение new int
194 Цикл — for(j=0;j<current_vertices;j++)
194   Записывает в pp[j] значение ed[j]
195 Операция — delete [] ed
195 Записывает в ed значение pp
196 Вызывает vc.n_add_memory_vertices(i)
197 Записывает в pnu значение new int[i]
198 Цикл — for(j=0;j<current_vertices;j++)
198   Записывает в pnu[j] значение nu[j]
199 Операция — delete [] nu
199 Записывает в nu значение pnu
200 Записывает в ppts значение new double[3*i]
201 Цикл — for(j=0;j<3*current_vertices;j++)
201   Записывает в ppts[j] значение pts[j]
202 Операция — delete [] pts
202 Записывает в pts значение ppts
203 Записывает в current_vertices значение i
```

<a id="sym-1428145"></a>

## voro::voronoicell_base::add_memory_vorder

Source/Runtime/Experimental/Voronoi/Private/voro++/src/cell.cc, строка 212 · function

```
void voro::voronoicell_base::add_memory_vorder(vc_class & vc)
```

AST с фрагментами · строки 212–229

```
213 Объявляет — int i=(current_vertex_order<<1),j,*p1,**p2;
214 Если (i>max_vertex_order)
214   Вызывает voro_fatal_error("Vertex order memory allocation exceeded absolute maximum",VOROPP_MEMORY_ERROR)
215 Ветка препроцессора — #if VOROPP_VERBOSE >=2
216   Вызывает fprintf(stderr,"Vertex order memory scaled up to %d\n",i)
218 Записывает в p1 значение new int[i]
219 Цикл — for(j=0;j<current_vertex_order;j++)
219   Записывает в p1[j] значение mem[j]
219 Цикл с условием — while(j<i)
219   Записывает в p1[j++] значение 0
220 Операция — delete [] mem
220 Записывает в mem значение p1
221 Записывает в p2 значение new int
222 Цикл — for(j=0;j<current_vertex_order;j++)
222   Записывает в p2[j] значение mep[j]
223 Операция — delete [] mep
223 Записывает в mep значение p2
224 Записывает в p1 значение new int[i]
225 Цикл — for(j=0;j<current_vertex_order;j++)
225   Записывает в p1[j] значение mec[j]
225 Цикл с условием — while(j<i)
225   Записывает в p1[j++] значение 0
226 Операция — delete [] mec
226 Записывает в mec значение p1
227 Вызывает vc.n_add_memory_vorder(i)
228 Записывает в current_vertex_order значение i
```

<a id="sym-1428146"></a>

## voro::voronoicell_base::add_memory_ds

Source/Runtime/Experimental/Voronoi/Private/voro++/src/cell.cc, строка 234 · function

```
void voro::voronoicell_base::add_memory_ds(int * & stackp)
```

AST · строки 234–244

```
235 Обновляет current_delete_size операцией <<= с 1
236 Если (current_delete_size>max_delete_size)
236   Вызывает voro_fatal_error("Delete stack 1 memory allocation exceeded absolute maximum",VOROPP_MEMORY_ERROR)
237 Ветка препроцессора — #if VOROPP_VERBOSE >=2
238   Вызывает fprintf(stderr,"Delete stack 1 memory scaled up to %d\n",current_delete_size)
240 Объявляет — int *dsn=new int[current_delete_size],*dsnp=dsn,*dsp=ds;
241 Цикл с условием — while(dsp<stackp)
241   Записывает в *(dsnp++) значение *(dsp++)
242 Операция — delete [] ds
242 Записывает в ds значение dsn
242 Записывает в stackp значение dsnp
243 Записывает в stacke значение ds+current_delete_size
```

<a id="sym-1428147"></a>

## voro::voronoicell_base::add_memory_ds2

Source/Runtime/Experimental/Voronoi/Private/voro++/src/cell.cc, строка 249 · function

```
void voro::voronoicell_base::add_memory_ds2(int * & stackp2)
```

AST · строки 249–259

```
250 Обновляет current_delete2_size операцией <<= с 1
251 Если (current_delete2_size>max_delete2_size)
251   Вызывает voro_fatal_error("Delete stack 2 memory allocation exceeded absolute maximum",VOROPP_MEMORY_ERROR)
252 Ветка препроцессора — #if VOROPP_VERBOSE >=2
253   Вызывает fprintf(stderr,"Delete stack 2 memory scaled up to %d\n",current_delete2_size)
255 Объявляет — int *dsn=new int[current_delete2_size],*dsnp=dsn,*dsp=ds2;
256 Цикл с условием — while(dsp<stackp2)
256   Записывает в *(dsnp++) значение *(dsp++)
257 Операция — delete [] ds2
257 Записывает в ds2 значение dsn
257 Записывает в stackp2 значение dsnp
258 Записывает в stacke2 значение ds2+current_delete2_size
```

<a id="sym-1428148"></a>

## voro::voronoicell_base::init_base

Source/Runtime/Experimental/Voronoi/Private/voro++/src/cell.cc, строка 265 · function

```
void voro::voronoicell_base::init_base(double xmin,double xmax,double ymin,double ymax,double zmin,double zmax)
```

AST · строки 265–288

```
266 Цикл — for(int i=0;i<current_vertex_order;i++)
266   Записывает в mec[i] значение 0
266 Записывает в up значение 0
267 Записывает в mec[3] значение p=8
267 Обновляет xmin операцией *= с 2
267 Обновляет xmax операцией *= с 2
267 Обновляет ymin операцией *= с 2
267 Обновляет ymax операцией *= с 2
267 Обновляет zmin операцией *= с 2
267 Обновляет zmax операцией *= с 2
268 Записывает в *pts значение xmin
268 Записывает в pts[1] значение ymin
268 Записывает в pts[2] значение zmin
269 Записывает в pts[3] значение xmax
269 Записывает в pts[4] значение ymin
269 Записывает в pts[5] значение zmin
270 Записывает в pts[6] значение xmin
270 Записывает в pts[7] значение ymax
270 Записывает в pts[8] значение zmin
271 Записывает в pts[9] значение xmax
271 Записывает в pts[10] значение ymax
271 Записывает в pts[11] значение zmin
272 Записывает в pts[12] значение xmin
272 Записывает в pts[13] значение ymin
272 Записывает в pts[14] значение zmax
273 Записывает в pts[15] значение xmax
273 Записывает в pts[16] значение ymin
273 Записывает в pts[17] значение zmax
274 Записывает в pts[18] значение xmin
274 Записывает в pts[19] значение ymax
274 Записывает в pts[20] значение zmax
275 Записывает в pts[21] значение xmax
275 Записывает в pts[22] значение ymax
275 Записывает в pts[23] значение zmax
276 Объявляет — int *q=mep[3];
277 Записывает в *q значение 1
277 Записывает в q[1] значение 4
277 Записывает в q[2] значение 2
277 Записывает в q[3] значение 2
277 Записывает в q[4] значение 1
277 Записывает в q[5] значение 0
277 Записывает в q[6] значение 0
278 Записывает в q[7] значение 3
278 Записывает в q[8] значение 5
278 Записывает в q[9] значение 0
278 Записывает в q[10] значение 2
278 Записывает в q[11] значение 1
278 Записывает в q[12] значение 0
278 Записывает в q[13] значение 1
279 Записывает в q[14] значение 0
279 Записывает в q[15] значение 6
279 Записывает в q[16] значение 3
279 Записывает в q[17] значение 2
279 Записывает в q[18] значение 1
279 Записывает в q[19] значение 0
279 Записывает в q[20] значение 2
280 Записывает в q[21] значение 2
280 Записывает в q[22] значение 7
280 Записывает в q[23] значение 1
280 Записывает в q[24] значение 2
280 Записывает в q[25] значение 1
280 Записывает в q[26] значение 0
280 Записывает в q[27] значение 3
281 Записывает в q[28] значение 6
281 Записывает в q[29] значение 0
281 Записывает в q[30] значение 5
281 Записывает в q[31] значение 2
281 Записывает в q[32] значение 1
281 Записывает в q[33] значение 0
281 Записывает в q[34] значение 4
282 Записывает в q[35] значение 4
282 Записывает в q[36] значение 1
282 Записывает в q[37] значение 7
282 Записывает в q[38] значение 2
282 Записывает в q[39] значение 1
282 Записывает в q[40] значение 0
282 Записывает в q[41] значение 5
283 Записывает в q[42] значение 7
283 Записывает в q[43] значение 2
283 Записывает в q[44] значение 4
283 Записывает в q[45] значение 2
283 Записывает в q[46] значение 1
283 Записывает в q[47] значение 0
283 Записывает в q[48] значение 6
284 Записывает в q[49] значение 5
284 Записывает в q[50] значение 3
284 Записывает в q[51] значение 6
284 Записывает в q[52] значение 2
284 Записывает в q[53] значение 1
284 Записывает в q[54] значение 0
284 Записывает в q[55] значение 7
285 Записывает в *ed значение q
285 Записывает в ed[1] значение q+7
285 Записывает в ed[2] значение q+14
285 Записывает в ed[3] значение q+21
286 Записывает в ed[4] значение q+28
286 Записывает в ed[5] значение q+35
286 Записывает в ed[6] значение q+42
286 Записывает в ed[7] значение q+49
287 Записывает в *nu значение nu[1]=nu[2]=nu[3]=nu[4]=nu[5]=nu[6]=nu[7]=3
```

<a id="sym-1428149"></a>

## voro::voronoicell_base::init_octahedron_base

Source/Runtime/Experimental/Voronoi/Private/voro++/src/cell.cc, строка 294 · function

```
void voro::voronoicell_base::init_octahedron_base(double l)
```

AST · строки 294–312

```
295 Цикл — for(int i=0;i<current_vertex_order;i++)
295   Записывает в mec[i] значение 0
295 Записывает в up значение 0
296 Записывает в mec[4] значение p=6
296 Обновляет l операцией *= с 2
297 Записывает в *pts значение -l
297 Записывает в pts[1] значение 0
297 Записывает в pts[2] значение 0
298 Записывает в pts[3] значение l
298 Записывает в pts[4] значение 0
298 Записывает в pts[5] значение 0
299 Записывает в pts[6] значение 0
299 Записывает в pts[7] значение -l
299 Записывает в pts[8] значение 0
300 Записывает в pts[9] значение 0
300 Записывает в pts[10] значение l
300 Записывает в pts[11] значение 0
301 Записывает в pts[12] значение 0
301 Записывает в pts[13] значение 0
301 Записывает в pts[14] значение -l
302 Записывает в pts[15] значение 0
302 Записывает в pts[16] значение 0
302 Записывает в pts[17] значение l
303 Объявляет — int *q=mep[4];
304 Записывает в *q значение 2
304 Записывает в q[1] значение 5
304 Записывает в q[2] значение 3
304 Записывает в q[3] значение 4
304 Записывает в q[4] значение 0
304 Записывает в q[5] значение 0
304 Записывает в q[6] значение 0
304 Записывает в q[7] значение 0
304 Записывает в q[8] значение 0
305 Записывает в q[9] значение 2
305 Записывает в q[10] значение 4
305 Записывает в q[11] значение 3
305 Записывает в q[12] значение 5
305 Записывает в q[13] значение 2
305 Записывает в q[14] значение 2
305 Записывает в q[15] значение 2
305 Записывает в q[16] значение 2
305 Записывает в q[17] значение 1
306 Записывает в q[18] значение 0
306 Записывает в q[19] значение 4
306 Записывает в q[20] значение 1
306 Записывает в q[21] значение 5
306 Записывает в q[22] значение 0
306 Записывает в q[23] значение 3
306 Записывает в q[24] значение 0
306 Записывает в q[25] значение 1
306 Записывает в q[26] значение 2
307 Записывает в q[27] значение 0
307 Записывает в q[28] значение 5
307 Записывает в q[29] значение 1
307 Записывает в q[30] значение 4
307 Записывает в q[31] значение 2
307 Записывает в q[32] значение 3
307 Записывает в q[33] значение 2
307 Записывает в q[34] значение 1
307 Записывает в q[35] значение 3
308 Записывает в q[36] значение 0
308 Записывает в q[37] значение 3
308 Записывает в q[38] значение 1
308 Записывает в q[39] значение 2
308 Записывает в q[40] значение 3
308 Записывает в q[41] значение 3
308 Записывает в q[42] значение 1
308 Записывает в q[43] значение 1
308 Записывает в q[44] значение 4
309 Записывает в q[45] значение 0
309 Записывает в q[46] значение 2
309 Записывает в q[47] значение 1
309 Записывает в q[48] значение 3
309 Записывает в q[49] значение 1
309 Записывает в q[50] значение 3
309 Записывает в q[51] значение 3
309 Записывает в q[52] значение 1
309 Записывает в q[53] значение 5
310 Записывает в *ed значение q
310 Записывает в ed[1] значение q+9
310 Записывает в ed[2] значение q+18
310 Записывает в ed[3] значение q+27
310 Записывает в ed[4] значение q+36
310 Записывает в ed[5] значение q+45
311 Записывает в *nu значение nu[1]=nu[2]=nu[3]=nu[4]=nu[5]=4
```

<a id="sym-1428150"></a>

## voro::voronoicell_base::init_tetrahedron_base

Source/Runtime/Experimental/Voronoi/Private/voro++/src/cell.cc, строка 320 · function

```
void voro::voronoicell_base::init_tetrahedron_base(double x0,double y0,double z0,double x1,double y1,double z1,double x2,double y2,double z2,double x3,double y3,double z3)
```

AST · строки 320–334

```
321 Цикл — for(int i=0;i<current_vertex_order;i++)
321   Записывает в mec[i] значение 0
321 Записывает в up значение 0
322 Записывает в mec[3] значение p=4
323 Записывает в *pts значение x0*2
323 Записывает в pts[1] значение y0*2
323 Записывает в pts[2] значение z0*2
324 Записывает в pts[3] значение x1*2
324 Записывает в pts[4] значение y1*2
324 Записывает в pts[5] значение z1*2
325 Записывает в pts[6] значение x2*2
325 Записывает в pts[7] значение y2*2
325 Записывает в pts[8] значение z2*2
326 Записывает в pts[9] значение x3*2
326 Записывает в pts[10] значение y3*2
326 Записывает в pts[11] значение z3*2
327 Объявляет — int *q=mep[3];
328 Записывает в *q значение 1
328 Записывает в q[1] значение 3
328 Записывает в q[2] значение 2
328 Записывает в q[3] значение 0
328 Записывает в q[4] значение 0
328 Записывает в q[5] значение 0
328 Записывает в q[6] значение 0
329 Записывает в q[7] значение 0
329 Записывает в q[8] значение 2
329 Записывает в q[9] значение 3
329 Записывает в q[10] значение 0
329 Записывает в q[11] значение 2
329 Записывает в q[12] значение 1
329 Записывает в q[13] значение 1
330 Записывает в q[14] значение 0
330 Записывает в q[15] значение 3
330 Записывает в q[16] значение 1
330 Записывает в q[17] значение 2
330 Записывает в q[18] значение 2
330 Записывает в q[19] значение 1
330 Записывает в q[20] значение 2
331 Записывает в q[21] значение 0
331 Записывает в q[22] значение 1
331 Записывает в q[23] значение 2
331 Записывает в q[24] значение 1
331 Записывает в q[25] значение 2
331 Записывает в q[26] значение 1
331 Записывает в q[27] значение 3
332 Записывает в *ed значение q
332 Записывает в ed[1] значение q+7
332 Записывает в ed[2] значение q+14
332 Записывает в ed[3] значение q+21
333 Записывает в *nu значение nu[1]=nu[2]=nu[3]=3
```

<a id="sym-1428151"></a>

## voro::voronoicell_base::check_relations

Source/Runtime/Experimental/Voronoi/Private/voro++/src/cell.cc, строка 339 · function

```
void voro::voronoicell_base::check_relations()
```

AST · строки 339–343

```
340 Объявляет — int i,j;
341 Цикл — for(i=0;i<p;i++)
341   Цикл — for(j=0;j<nu[i];j++)
341     Если (ed[ed[i][j]][ed[i][nu[i]+j]]!=i)
342       Вызывает printf("Relational error at point %d, edge %d.\n",i,j)
```

<a id="sym-1428152"></a>

## voro::voronoicell_base::check_duplicates

Source/Runtime/Experimental/Voronoi/Private/voro++/src/cell.cc, строка 350 · function

```
void voro::voronoicell_base::check_duplicates()
```

AST · строки 350–354

```
351 Объявляет — int i,j,k;
352 Цикл — for(i=0;i<p;i++)
352   Цикл — for(j=1;j<nu[i];j++)
352     Цикл — for(k=0;k<j;k++)
352       Если (ed[i][j]==ed[i][k])
353         Вызывает printf("Duplicate edges: (%d,%d) and (%d,%d) [%d]\n",i,j,i,k,ed[i][j])
```

<a id="sym-1428153"></a>

## voro::voronoicell_base::construct_relations

Source/Runtime/Experimental/Voronoi/Private/voro++/src/cell.cc, строка 357 · function

```
void voro::voronoicell_base::construct_relations()
```

AST · строки 357–368

```
358 Объявляет — int i,j,k,l;
359 Цикл — for(i=0;i<p;i++)
359   Цикл — for(j=0;j<nu[i];j++)
360     Записывает в k значение ed[i][j]
361     Записывает в l значение 0
362     Цикл с условием — while(ed[k][l]!=i)
363       Операция — l++
364       Если (l==nu[k])
364         Вызывает voro_fatal_error("Relation table construction failed",VOROPP_INTERNAL_ERROR)
366     Записывает в ed[i][nu[i]+j] значение l
```

<a id="sym-1428154"></a>

## voro::voronoicell_base::search_for_outside_edge

Source/Runtime/Experimental/Voronoi/Private/voro++/src/cell.cc, строка 377 · function

```
bool voro::voronoicell_base::search_for_outside_edge(vc_class & vc,int & upRef)
```

AST · строки 377–391

```
378 Объявляет — int i,lp,lw,*j(ds2),*stackp2(ds2);
379 Объявляет — double l;
380 Записывает в *(stackp2++) значение upRef
381 Цикл с условием — while(j<stackp2)
382   Записывает в upRef значение *(j++)
383   Цикл — for(i=0;i<nu[upRef];i++)
384     Записывает в lp значение ed[upRef][i]
385     Записывает в lw значение m_test(lp,l)
386     Если (lw==-1)
386       Возвращает true
387     Иначе
387       Если (lw==0)
387         Вызывает add_to_stack(vc,lp,stackp2)
390 Возвращает false
```

<a id="sym-1428155"></a>

## voro::voronoicell_base::add_to_stack

Source/Runtime/Experimental/Voronoi/Private/voro++/src/cell.cc, строка 398 · function

```
void voro::voronoicell_base::add_to_stack(vc_class & vc,int lp,int * & stackp2)
```

AST · строки 398–402

```
399 Цикл — for(int *k(ds2);k<stackp2;k++)
399   Если (*k==lp)
399     Завершает вызов без значения
400 Если (stackp2==stacke2)
400   Вызывает add_memory_ds2(stackp2)
401 Записывает в *(stackp2++) значение lp
```

<a id="sym-1428156"></a>

## voro::voronoicell_base::nplane

Source/Runtime/Experimental/Voronoi/Private/voro++/src/cell.cc, строка 413 · function

```
bool voro::voronoicell_base::nplane(vc_class & vc,double x,double y,double z,double rsq,int p_id)
```

AST · строки 413–1165

```
414 Объявляет — int count=0,i,j,k,lp=up,cp,qp,rp,*stackp(ds),*stackp2(ds2),*dsp;
415 Объявляет — int us=0,ls=0,qs,iqs,cs,uw,qw,lw;
416 Объявляет — int *edp,*edd;
417 Объявляет — double u,l=0,r,q;
417 Объявляет — bool complicated_setup=false,new_double_edge=false,double_edge=false;
420 Записывает в n_marg значение 0
420 Записывает в px значение x
420 Записывает в py значение y
420 Записывает в pz значение z
420 Записывает в prsq значение rsq
424 Записывает в uw значение m_test(up,u)
429 Объявляет — bool failed = false;
430 Если (uw==1)
433   Записывает в us значение 0
434   Тело цикла — do
435     Записывает в lp значение ed[up][us]
436     Записывает в lw значение m_test(lp,l)
437     Если (l<u)
437       Выходит из ближайшего цикла или switch — break;
438     Операция — us++
434   Условие продолжения — (us<nu[up])
441   Если (us==nu[up])
442     Возвращает false
445   Записывает в ls значение ed[up][nu[up]+us]
446   Цикл с условием — while(lw==1)
447     Если (++count >= p)
448       Записывает в failed значение true
449       Выходит из ближайшего цикла или switch — break;
451     Записывает в u значение l
451     Записывает в up значение lp
452     Цикл — for(us=0;us<ls;us++)
453       Записывает в lp значение ed[up][us]
454       Записывает в lw значение m_test(lp,l)
455       Если (l<u)
455         Выходит из ближайшего цикла или switch — break;
457     Если (us==ls)
458       Операция — us++
459       Цикл с условием — while(us<nu[up])
460         Записывает в lp значение ed[up][us]
461         Записывает в lw значение m_test(lp,l)
462         Если (l<u)
462           Выходит из ближайшего цикла или switch — break;
463         Операция — us++
465       Если (us==nu[up])
466         Возвращает false
469     Записывает в ls значение ed[up][nu[up]+us]
475   Если (!failed)
476     Если (lw == 0)
477       Записывает в up значение lp
478       Записывает в complicated_setup значение true
480     Иначе
480       Записывает в complicated_setup значение false
482 Иначе
482   Если (uw==-1)
483     Записывает в us значение 0
484     Тело цикла — do
485       Записывает в qp значение ed[up][us]
486       Записывает в qw значение m_test(qp,q)
487       Если (u<q)
487         Выходит из ближайшего цикла или switch — break;
488       Операция — us++
484     Условие продолжения — (us<nu[up])
490     Если (us==nu[up])
490       Возвращает true
492     Цикл с условием — while(qw==-1)
493       Записывает в qs значение ed[up][nu[up]+us]
494       Если (++count >= p)
495         Записывает в failed значение true
496         Выходит из ближайшего цикла или switch — break;
498       Записывает в u значение q
498       Записывает в up значение qp
499       Цикл — for(us=0;us<qs;us++)
500         Записывает в qp значение ed[up][us]
501         Записывает в qw значение m_test(qp,q)
502         Если (u<q)
502           Выходит из ближайшего цикла или switch — break;
504       Если (us==qs)
505         Операция — us++
506         Цикл с условием — while(us<nu[up])
507           Записывает в qp значение ed[up][us]
508           Записывает в qw значение m_test(qp,q)
509           Если (u<q)
509             Выходит из ближайшего цикла или switch — break;
510           Операция — us++
512         Если (us==nu[up])
512           Возвращает true
515     Если (!failed)
516       Если (qw == 1)
517         Записывает в lp значение up
517         Записывает в ls значение us
517         Записывает в l значение u
518         Записывает в up значение qp
518         Записывает в us значение ed[lp][nu[lp] + ls]
518         Записывает в u значение q
519         Записывает в complicated_setup значение false
521       Иначе
522         Записывает в up значение qp
523         Записывает в complicated_setup значение true
526   Иначе
531     Записывает в complicated_setup значение true
534 Если (failed)
539   Ветка препроцессора — #if VOROPP_VERBOSE >=1
540     Вызывает fputs("Bailed out of convex calculation\n",stderr)
542   Записывает в qw значение 1
542   Записывает в lw значение 0
543   Цикл — for(qp=0;qp<p;qp++)
544     Записывает в qw значение m_test(qp,q)
545     Если (qw==1)
549       Цикл — for(us=0;us<nu[qp];us++)
550         Записывает в lp значение ed[qp][us]
551         Если (lp<qp)
552           Записывает в lw значение m_test(lp,l)
553           Если (lw!=1)
553             Выходит из ближайшего цикла или switch — break;
556       Если (us<nu[qp])
557         Записывает в up значение qp
558         Если (lw==0)
559           Записывает в complicated_setup значение true
560         Иначе
561           Записывает в complicated_setup значение false
562           Записывает в u значение q
563           Записывает в ls значение ed[up][nu[up]+us]
565         Выходит из ближайшего цикла или switch — break;
567     Иначе
567       Если (qw==-1)
571         Цикл — for(ls=0;ls<nu[qp];ls++)
572           Записывает в up значение ed[qp][ls]
573           Если (up<qp)
574             Записывает в uw значение m_test(up,u)
575             Если (uw!=-1)
575               Выходит из ближайшего цикла или switch — break;
578         Если (ls<nu[qp])
579           Если (uw==0)
580             Записывает в up значение qp
581             Записывает в complicated_setup значение true
582           Иначе
583             Записывает в complicated_setup значение false
584             Записывает в lp значение qp
584             Записывает в l значение q
585             Записывает в us значение ed[lp][nu[lp]+ls]
587           Выходит из ближайшего цикла или switch — break;
589       Иначе
593         Записывает в up значение qp
594         Записывает в complicated_setup значение true
595         Выходит из ближайшего цикла или switch — break;
598   Если (qp==p)
598     Возвращает qw==-1?true:false
604 Если (p==current_vertices)
604   Вызывает add_memory_vertices(vc)
606 Если (complicated_setup)
613   Если (!search_for_outside_edge(vc,up))
613     Возвращает false
618   Записывает в pts[3*p] значение pts[3*up]
619   Записывает в pts[3*p+1] значение pts[3*up+1]
620   Записывает в pts[3*p+2] значение pts[3*up+2]
625   Записывает в i значение 0
626   Записывает в lp значение *ed[up]
627   Записывает в lw значение m_test(lp,l)
628   Если (lw!=-1)
633     Записывает в rp значение lw
634     Тело цикла — do
635       Операция — i++
641       Если (i==nu[up])
641         Возвращает false
642       Записывает в lp значение ed[up][i]
643       Записывает в lw значение m_test(lp,l)
634     Условие продолжения — (lw!=-1)
645     Записывает в j значение i+1
650     Цикл с условием — while(j<nu[up])
651       Записывает в lp значение ed[up][j]
652       Записывает в lw значение m_test(lp,l)
653       Если (lw!=-1)
653         Выходит из ближайшего цикла или switch — break;
654       Операция — j++
664     Если (j==nu[up]&&i==1&&rp==0)
665       Записывает в nu[p] значение nu[up]
666       Записывает в double_edge значение true
667     Иначе
667       Записывает в nu[p] значение j-i+2
668     Записывает в k значение 1
672     Цикл с условием — while (nu[p]>=current_vertex_order)
672       Вызывает add_memory_vorder(vc)
673     Если (mec[nu[p]]==mem[nu[p]])
673       Вызывает add_memory(vc,nu[p],stackp2)
674     Вызывает vc.n_set_pointer(p,nu[p])
675     Записывает в ed[p] значение mep[nu[p]]+((nu[p]<<1)+1)*mec[nu[p]]++
676     Записывает в ed[p][nu[p]<<1] значение p
681     Записывает в us значение cycle_down(i,up)
682     Цикл с условием — while(i<j)
683       Записывает в qp значение ed[up][i]
684       Записывает в qs значение ed[up][nu[up]+i]
685       Вызывает vc.n_copy(p,k,up,i)
686       Записывает в ed[p][k] значение qp
687       Записывает в ed[p][nu[p]+k] значение qs
688       Записывает в ed[qp][qs] значение p
689       Записывает в ed[qp][nu[qp]+qs] значение k
690       Записывает в ed[up][i] значение -1
691       Операция — i++
691       Операция — k++
693     Записывает в qs значение i==nu[up]?0:i
694   Иначе
699     Записывает в i значение nu[up]-1
700     Записывает в lp значение ed[up][i]
701     Записывает в lw значение m_test(lp,l)
702     Цикл с условием — while(lw==-1)
703       Операция — i--
708       Если (i==0)
708         Возвращает true
709       Записывает в lp значение ed[up][i]
710       Записывает в lw значение m_test(lp,l)
714     Записывает в j значение 1
715     Записывает в qp значение ed[up][j]
716     Записывает в qw значение m_test(qp,q)
717     Цикл с условием — while(qw==-1)
718       Операция — j++
719       Записывает в qp значение ed[up][j]
720       Записывает в qw значение m_test(qp,l)
730     Если (i==j&&qw==0)
731       Записывает в double_edge значение true
732       Записывает в nu[p] значение nu[up]
733     Иначе
734       Записывает в nu[p] значение nu[up]-i+j+1
739     Записывает в k значение 1
740     Цикл с условием — while(nu[p]>=current_vertex_order)
740       Вызывает add_memory_vorder(vc)
741     Если (mec[nu[p]]==mem[nu[p]])
741       Вызывает add_memory(vc,nu[p],stackp2)
746     Вызывает vc.n_set_pointer(p,nu[p])
747     Записывает в ed[p] значение mep[nu[p]]+((nu[p]<<1)+1)*mec[nu[p]]++
748     Записывает в ed[p][nu[p]<<1] значение p
749     Записывает в us значение i++
750     Цикл с условием — while(i<nu[up])
751       Записывает в qp значение ed[up][i]
752       Записывает в qs значение ed[up][nu[up]+i]
753       Вызывает vc.n_copy(p,k,up,i)
754       Записывает в ed[p][k] значение qp
755       Записывает в ed[p][nu[p]+k] значение qs
756       Записывает в ed[qp][qs] значение p
757       Записывает в ed[qp][nu[qp]+qs] значение k
758       Записывает в ed[up][i] значение -1
759       Операция — i++
759       Операция — k++
761     Записывает в i значение 0
762     Цикл с условием — while(i<j)
763       Записывает в qp значение ed[up][i]
764       Записывает в qs значение ed[up][nu[up]+i]
765       Вызывает vc.n_copy(p,k,up,i)
766       Записывает в ed[p][k] значение qp
767       Записывает в ed[p][nu[p]+k] значение qs
768       Записывает в ed[qp][qs] значение p
769       Записывает в ed[qp][nu[qp]+qs] значение k
770       Записывает в ed[up][i] значение -1
771       Операция — i++
771       Операция — k++
773     Записывает в qs значение j
775   Если (!double_edge)
776     Вызывает vc.n_copy(p,k,up,qs)
777     Вызывает vc.n_set(p,0,p_id)
778   Иначе
778     Вызывает vc.n_copy(p,0,up,qs)
781   Если (stackp2==stacke2)
781     Вызывает add_memory_ds2(stackp2)
782   Записывает в *(stackp2++) значение up
788   Записывает в cs значение k
789   Записывает в qp значение up
789   Записывает в q значение u
790   Записывает в i значение ed[up][us]
791   Записывает в us значение ed[up][nu[up]+us]
792   Записывает в up значение i
793   Записывает в ed[qp][nu[qp]<<1] значение -p
795 Иначе
801   Если (stackp==stacke)
801     Вызывает add_memory_ds(stackp)
802   Записывает в *(stackp++) значение up
803   Записывает в r значение u/(u-l)
803   Записывает в l значение 1-r
804   Записывает в pts[3*p] значение pts[3*lp]*r+pts[3*up]*l
805   Записывает в pts[3*p+1] значение pts[3*lp+1]*r+pts[3*up+1]*l
806   Записывает в pts[3*p+2] значение pts[3*lp+2]*r+pts[3*up+2]*l
810   Записывает в nu[p] значение 3
811   Если (mec[3]==mem[3])
811     Вызывает add_memory(vc,3,stackp2)
812   Вызывает vc.n_set_pointer(p,3)
813   Вызывает vc.n_set(p,0,p_id)
814   Вызывает vc.n_copy(p,1,up,us)
815   Вызывает vc.n_copy(p,2,lp,ls)
816   Записывает в ed[p] значение mep[3]+7*mec[3]++
817   Записывает в ed[p][6] значение p
818   Записывает в ed[up][us] значение -1
819   Записывает в ed[lp][ls] значение p
820   Записывает в ed[lp][nu[lp]+ls] значение 1
821   Записывает в ed[p][1] значение lp
822   Записывает в ed[p][nu[p]+1] значение ls
823   Записывает в cs значение 2
826   Записывает в qs значение cycle_up(us,up)
827   Записывает в qp значение up
827   Записывает в q значение u
832 Записывает в cp значение p
832 Записывает в rp значение p
832 Операция — p++
833 Цикл с условием — while(qp!=up||qs!=us)
838   Записывает в lp значение ed[qp][qs]
839   Записывает в lw значение m_test(lp,l)
841   Если (lw==1)
845     Записывает в qs значение cycle_up(ed[qp][nu[qp]+qs],lp)
846     Записывает в qp значение lp
847     Записывает в q значение l
848     Если (stackp==stacke)
848       Вызывает add_memory_ds(stackp)
849     Записывает в *(stackp++) значение qp
851   Иначе
851     Если (lw==-1)
858       Если (p==current_vertices)
858         Вызывает add_memory_vertices(vc)
859       Записывает в r значение q/(q-l)
859       Записывает в l значение 1-r
860       Записывает в pts[3*p] значение pts[3*lp]*r+pts[3*qp]*l
861       Записывает в pts[3*p+1] значение pts[3*lp+1]*r+pts[3*qp+1]*l
862       Записывает в pts[3*p+2] значение pts[3*lp+2]*r+pts[3*qp+2]*l
863       Записывает в nu[p] значение 3
864       Если (mec[3]==mem[3])
864         Вызывает add_memory(vc,3,stackp2)
865       Записывает в ls значение ed[qp][qs+nu[qp]]
866       Вызывает vc.n_set_pointer(p,3)
867       Вызывает vc.n_set(p,0,p_id)
868       Вызывает vc.n_copy(p,1,qp,qs)
869       Вызывает vc.n_copy(p,2,lp,ls)
870       Записывает в ed[p] значение mep[3]+7*mec[3]++
871       Записывает в *ed[p] значение cp
872       Записывает в ed[p][1] значение lp
873       Записывает в ed[p][3] значение cs
874       Записывает в ed[p][4] значение ls
875       Записывает в ed[p][6] значение p
876       Записывает в ed[lp][ls] значение p
877       Записывает в ed[lp][nu[lp]+ls] значение 1
878       Записывает в ed[cp][cs] значение p
879       Записывает в ed[cp][nu[cp]+cs] значение 0
880       Записывает в ed[qp][qs] значение -1
881       Записывает в qs значение cycle_up(qs,qp)
882       Записывает в cp значение p++
883       Записывает в cs значение 2
884     Иначе
890       Если (p==current_vertices)
890         Вызывает add_memory_vertices(vc)
894       Записывает в k значение double_edge?0:1
895       Записывает в qs значение ed[qp][nu[qp]+qs]
896       Записывает в qp значение lp
897       Записывает в iqs значение qs
901       Тело цикла — do
902         Операция — k++
903         Записывает в qs значение cycle_up(qs,qp)
904         Записывает в lp значение ed[qp][qs]
905         Записывает в lw значение m_test(lp,l)
901       Условие продолжения — (lw==-1)
914       Записывает в j значение -ed[qp][nu[qp]<<1]
915       Если (qp==up&&qs==us)
920         Записывает в new_double_edge значение false
921         Если (j>0)
921           Обновляет k операцией += с nu[j]
922       Иначе
923         Если (j>0)
928           Обновляет k операцией += с nu[j]
935           Если (lw==0)
939             Записывает в i значение -ed[lp][nu[lp]<<1]
940             Если (i>0)
944               Если (ed[i][nu[i]-1]==j)
945                 Записывает в new_double_edge значение true
946                 Обновляет k операцией -= с 1
947               Иначе
947                 Записывает в new_double_edge значение false
948             Иначе
956               Если (j==rp&&lp==up&&ed[qp][nu[qp]+qs]==us)
957                 Записывает в new_double_edge значение true
958                 Обновляет k операцией -= с 1
959               Иначе
959                 Записывает в new_double_edge значение false
961           Иначе
961             Записывает в new_double_edge значение false
962         Иначе
967           Если (lw==0)
974             Записывает в i значение -ed[lp][nu[lp]<<1]
975             Если (i==cp)
976               Записывает в new_double_edge значение true
977               Обновляет k операцией -= с 1
978             Иначе
978               Записывает в new_double_edge значение false
979           Иначе
979             Записывает в new_double_edge значение false
986       Цикл с условием — while(k>=current_vertex_order)
986         Вызывает add_memory_vorder(vc)
987       Если (mec[k]==mem[k])
987         Вызывает add_memory(vc,k,stackp2)
991       Если (j>0)
996         Если (nu[j]!=k)
999           Вызывает vc.n_set_aux1(k)
1000           Записывает в edp значение mep[k]+((k<<1)+1)*mec[k]++
1001           Записывает в i значение 0
1002           Цикл с условием — while(i<nu[j])
1003             Вызывает vc.n_copy_aux1(j,i)
1004             Записывает в edp[i] значение ed[j][i]
1005             Записывает в edp[k+i] значение ed[j][nu[j]+i]
1006             Операция — i++
1008           Записывает в edp[k<<1] значение j
1013           Записывает в edd значение mep[nu[j]]+((nu[j]<<1)+1)*--mec[nu[j]]
1014           Если (edd!=ed[j])
1015             Цикл — for(lw=0;lw<=(nu[j]<<1);lw++)
1015               Записывает в ed[j][lw] значение edd[lw]
1016             Вызывает vc.n_set_aux2_copy(j,nu[j])
1017             Вызывает vc.n_copy_pointer(edd[nu[j]<<1],j)
1018             Записывает в ed[edd[nu[j]<<1]] значение ed[j]
1020           Вызывает vc.n_set_to_aux1(j)
1021           Записывает в ed[j] значение edp
1022         Иначе
1022           Записывает в i значение nu[j]
1023       Иначе
1026         Вызывает vc.n_set_pointer(p,k)
1027         Записывает в ed[p] значение mep[k]+((k<<1)+1)*mec[k]++
1028         Записывает в ed[p][k<<1] значение p
1029         Если (stackp2==stacke2)
1029           Вызывает add_memory_ds2(stackp2)
1030         Записывает в *(stackp2++) значение qp
1031         Записывает в pts[3*p] значение pts[3*qp]
1032         Записывает в pts[3*p+1] значение pts[3*qp+1]
1033         Записывает в pts[3*p+2] значение pts[3*qp+2]
1034         Записывает в ed[qp][nu[qp]<<1] значение -p
1035         Записывает в j значение p++
1036         Записывает в i значение 0
1038       Записывает в nu[j] значение k
1043       Если (!double_edge)
1044         Записывает в ed[j][i] значение cp
1045         Записывает в ed[j][nu[j]+i] значение cs
1046         Вызывает vc.n_set(j,i,p_id)
1047         Записывает в ed[cp][cs] значение j
1048         Записывает в ed[cp][nu[cp]+cs] значение i
1049         Операция — i++
1054       Записывает в qs значение iqs
1055       Цикл с условием — while(i<(new_double_edge?k:k-1))
1056         Записывает в qs значение cycle_up(qs,qp)
1057         Записывает в lp значение ed[qp][qs]
1057         Записывает в ls значение ed[qp][nu[qp]+qs]
1058         Вызывает vc.n_copy(j,i,qp,qs)
1059         Записывает в ed[j][i] значение lp
1060         Записывает в ed[j][nu[j]+i] значение ls
1061         Записывает в ed[lp][ls] значение j
1062         Записывает в ed[lp][nu[lp]+ls] значение i
1063         Записывает в ed[qp][qs] значение -1
1064         Операция — i++
1066       Записывает в qs значение cycle_up(qs,qp)
1067       Записывает в cs значение i
1068       Записывает в cp значение j
1069       Вызывает vc.n_copy(j,new_double_edge?0:cs,qp,qs)
1073       Записывает в double_edge значение new_double_edge
1078 Записывает в ed[cp][cs] значение rp
1079 Записывает в *ed[rp] значение cp
1080 Записывает в ed[cp][nu[cp]+cs] значение 0
1081 Записывает в ed[rp][nu[rp]] значение cs
1084 Записывает в dsp значение ds
1085 Цикл с условием — while(dsp<stackp)
1086   Записывает в j значение *dsp
1087   Если (ed[j][nu[j]]!=-1)
1088     Записывает в ed[j][nu[j]] значение -1
1089     Операция — dsp++
1090   Иначе
1090     Записывает в *dsp значение *(--stackp)
1095 Цикл — for(dsp=ds2;dsp<stackp2;dsp++)
1096   Записывает в j значение *dsp
1097   Записывает в ed[j][nu[j]<<1] значение j
1098   Если (ed[j][nu[j]]!=-1)
1099     Записывает в ed[j][nu[j]] значение -1
1100     Если (stackp==stacke)
1100       Вызывает add_memory_ds(stackp)
1101     Записывает в *(stackp++) значение j
1106 Цикл — for(dsp=ds;dsp<stackp;dsp++)
1107   Записывает в cp значение *dsp
1108   Цикл — for(edp=ed[cp];edp<ed[cp]+nu[cp];edp++)
1109     Записывает в qp значение *edp
1110     Если (qp!=-1&&ed[qp][nu[qp]]!=-1)
1111       Если (stackp==stacke)
1112         Объявляет — int dis=stackp-dsp;
1113         Вызывает add_memory_ds(stackp)
1114         Записывает в dsp значение ds+dis
1116       Записывает в *(stackp++) значение qp
1117       Записывает в ed[qp][nu[qp]] значение -1
1121 Записывает в up значение 0
1124 Цикл с условием — while(stackp>ds)
1125   Операция — --p
1126   Цикл с условием — while(ed[p][nu[p]]==-1)
1127     Записывает в j значение nu[p]
1128     Записывает в edp значение ed[p]
1128     Записывает в edd значение (mep[j]+((j<<1)+1)*--mec[j])
1129     Цикл с условием — while(edp<ed[p]+(size_t(j)<<1)+1)
1129       Записывает в *(edp++) значение *(edd++)
1130     Вызывает vc.n_set_aux2_copy(p,j)
1131     Вызывает vc.n_copy_pointer(ed[p][(j<<1)],p)
1132     Записывает в ed[ed[p][(j<<1)]] значение ed[p]
1133     Операция — --p
1135   Записывает в up значение *(--stackp)
1136   Если (up<p)
1139     Записывает в pts[3*up] значение pts[3*p]
1140     Записывает в pts[3*up+1] значение pts[3*p+1]
1141     Записывает в pts[3*up+2] значение pts[3*p+2]
1144     Записывает в j значение nu[up]
1145     Записывает в edp значение ed[up]
1145     Записывает в edd значение (mep[j]+((j<<1)+1)*--mec[j])
1146     Цикл с условием — while(edp<ed[up]+(size_t(j)<<1)+1)
1146       Записывает в *(edp++) значение *(edd++)
1147     Вызывает vc.n_set_aux2_copy(up,j)
1148     Вызывает vc.n_copy_pointer(ed[up][j<<1],up)
1149     Вызывает vc.n_copy_pointer(up,p)
1150     Записывает в ed[ed[up][j<<1]] значение ed[up]
1153     Записывает в ed[up] значение ed[p]
1154     Записывает в nu[up] значение nu[p]
1155     Цикл — for(i=0;i<nu[up];i++)
1155       Записывает в ed[ed[up][i]][ed[up][nu[up]+i]] значение up
1156     Записывает в ed[up][nu[up]<<1] значение up
1157   Иначе
1157     Записывает в up значение p++
1161 Если (*mec>0)
1161   Вызывает voro_fatal_error("Zero order vertex formed",VOROPP_INTERNAL_ERROR)
1164 Возвращает collapse_order2(vc)
```

<a id="sym-1428157"></a>

## voro::voronoicell_base::collapse_order2

Source/Runtime/Experimental/Voronoi/Private/voro++/src/cell.cc, строка 1178 · function

```
bool voro::voronoicell_base::collapse_order2(vc_class & vc)
```

AST · строки 1178–1231

```
1179 Если (!collapse_order1(vc))
1179   Возвращает false
1180 Объявляет — int a,b,i,j,k,l;
1181 Цикл с условием — while(mec[2]>0)
1184   Записывает в i значение --mec[2]
1185   Записывает в j значение mep[2][5*i]
1185   Записывает в k значение mep[2][5*i+1]
1186   Если (j==k)
1187     Ветка препроцессора — #if VOROPP_VERBOSE >=1
1188       Вызывает fputs("Order two vertex joins itself",stderr)
1190     Возвращает false
1194   Цикл — for(l=0;l<nu[j];l++)
1195     Если (ed[j][l]==k)
1195       Выходит из ближайшего цикла или switch — break;
1201   Записывает в a значение mep[2][5*i+2]
1201   Записывает в b значение mep[2][5*i+3]
1201   Записывает в i значение mep[2][5*i+4]
1202   Если (l==nu[j])
1203     Записывает в ed[j][a] значение k
1204     Записывает в ed[k][b] значение j
1205     Записывает в ed[j][nu[j]+a] значение b
1206     Записывает в ed[k][nu[k]+b] значение a
1207   Иначе
1208     Если (!delete_connection(vc,j,a,false))
1208       Возвращает false
1209     Если (!delete_connection(vc,k,b,true))
1209       Возвращает false
1213   Операция — --p
1214   Если (up==i)
1214     Записывает в up значение 0
1215   Если (p!=i)
1216     Если (up==p)
1216       Записывает в up значение i
1217     Записывает в pts[3*i] значение pts[3*p]
1218     Записывает в pts[3*i+1] значение pts[3*p+1]
1219     Записывает в pts[3*i+2] значение pts[3*p+2]
1220     Цикл — for(k=0;k<nu[p];k++)
1220       Записывает в ed[ed[p][k]][ed[p][nu[p]+k]] значение i
1221     Вызывает vc.n_copy_pointer(i,p)
1222     Записывает в ed[i] значение ed[p]
1223     Записывает в nu[i] значение nu[p]
1224     Записывает в ed[i][nu[i]<<1] значение i
1228   Если (!collapse_order1(vc))
1228     Возвращает false
1230 Возвращает true
```

<a id="sym-1428158"></a>

## voro::voronoicell_base::collapse_order1

Source/Runtime/Experimental/Voronoi/Private/voro++/src/cell.cc, строка 1239 · function

```
bool voro::voronoicell_base::collapse_order1(vc_class & vc)
```

AST · строки 1239–1265

```
1240 Объявляет — int i,j,k;
1241 Цикл с условием — while(mec[1]>0)
1242   Записывает в up значение 0
1243   Ветка препроцессора — #if VOROPP_VERBOSE >=1
1244     Вызывает fputs("Order one collapse\n",stderr)
1246   Записывает в i значение --mec[1]
1247   Записывает в j значение mep[1][3*i]
1247   Записывает в k значение mep[1][3*i+1]
1248   Записывает в i значение mep[1][3*i+2]
1249   Если (!delete_connection(vc,j,k,false))
1249     Возвращает false
1250   Операция — --p
1251   Если (up==i)
1251     Записывает в up значение 0
1252   Если (p!=i)
1253     Если (up==p)
1253       Записывает в up значение i
1254     Записывает в pts[3*i] значение pts[3*p]
1255     Записывает в pts[3*i+1] значение pts[3*p+1]
1256     Записывает в pts[3*i+2] значение pts[3*p+2]
1257     Цикл — for(k=0;k<nu[p];k++)
1257       Записывает в ed[ed[p][k]][ed[p][nu[p]+k]] значение i
1258     Вызывает vc.n_copy_pointer(i,p)
1259     Записывает в ed[i] значение ed[p]
1260     Записывает в nu[i] значение nu[p]
1261     Записывает в ed[i][nu[i]<<1] значение i
1264 Возвращает true
```

<a id="sym-1428159"></a>

## voro::voronoicell_base::delete_connection

Source/Runtime/Experimental/Voronoi/Private/voro++/src/cell.cc, строка 1274 · function

```
bool voro::voronoicell_base::delete_connection(vc_class & vc,int j,int k,bool hand)
```

AST · строки 1274–1314

```
1275 Объявляет — int q=hand?k:cycle_up(k,j);
1276 Объявляет — int i=nu[j]-1,l,*edp,*edd,m;
1277 Ветка препроцессора — #if VOROPP_VERBOSE >=1
1278   Если (i<1)
1279     Вызывает fputs("Zero order vertex formed\n",stderr)
1280     Возвращает false
1283 Если (mec[i]==mem[i])
1283   Вызывает add_memory(vc,i,ds2)
1284 Вызывает vc.n_set_aux1(i)
1285 Цикл — for(l=0;l<q;l++)
1285   Вызывает vc.n_copy_aux1(j,l)
1286 Цикл с условием — while(l<i)
1287   Вызывает vc.n_copy_aux1_shift(j,l)
1288   Операция — l++
1290 Записывает в edp значение mep[i]+((i<<1)+1)*mec[i]++
1291 Записывает в edp[i<<1] значение j
1292 Цикл — for(l=0;l<k;l++)
1293   Записывает в edp[l] значение ed[j][l]
1294   Записывает в edp[l+i] значение ed[j][l+nu[j]]
1296 Цикл с условием — while(l<i)
1297   Записывает в m значение ed[j][l+1]
1298   Записывает в edp[l] значение m
1299   Записывает в k значение ed[j][l+nu[j]+1]
1300   Записывает в edp[l+i] значение k
1301   Операция — ed[m][nu[m]+k]--
1302   Операция — l++
1305 Записывает в edd значение mep[nu[j]]+((nu[j]<<1)+1)*--mec[nu[j]]
1306 Цикл — for(l=0;l<=(nu[j]<<1);l++)
1306   Записывает в ed[j][l] значение edd[l]
1307 Вызывает vc.n_set_aux2_copy(j,nu[j])
1308 Вызывает vc.n_set_to_aux2(edd[nu[j]<<1])
1309 Вызывает vc.n_set_to_aux1(j)
1310 Записывает в ed[edd[nu[j]<<1]] значение edd
1311 Записывает в ed[j] значение edp
1312 Записывает в nu[j] значение i
1313 Возвращает true
```

<a id="sym-1428160"></a>

## voro::voronoicell_base::volume

Source/Runtime/Experimental/Voronoi/Private/voro++/src/cell.cc, строка 1320 · function

```
double voro::voronoicell_base::volume()
```

AST · строки 1320–1352

```
1321 Объявляет — const double fe=1/48.0;
1322 Объявляет — double vol=0;
1323 Объявляет — int i,j,k,l,m,n;
1324 Объявляет — double ux,uy,uz,vx,vy,vz,wx,wy,wz;
1325 Цикл — for(i=1;i<p;i++)
1326   Записывает в ux значение *pts-pts[3*i]
1327   Записывает в uy значение pts[1]-pts[3*i+1]
1328   Записывает в uz значение pts[2]-pts[3*i+2]
1329   Цикл — for(j=0;j<nu[i];j++)
1330     Записывает в k значение ed[i][j]
1331     Если (k>=0)
1332       Записывает в ed[i][j] значение -1-k
1333       Записывает в l значение cycle_up(ed[i][nu[i]+j],k)
1334       Записывает в vx значение pts[3*k]-*pts
1335       Записывает в vy значение pts[3*k+1]-pts[1]
1336       Записывает в vz значение pts[3*k+2]-pts[2]
1337       Записывает в m значение ed[k][l]
1337       Записывает в ed[k][l] значение -1-m
1338       Цикл с условием — while(m!=i)
1339         Записывает в n значение cycle_up(ed[k][nu[k]+l],m)
1340         Записывает в wx значение pts[3*m]-*pts
1341         Записывает в wy значение pts[3*m+1]-pts[1]
1342         Записывает в wz значение pts[3*m+2]-pts[2]
1343         Обновляет vol операцией += с ux*vy*wz+uy*vz*wx+uz*vx*wy-uz*vy*wx-uy*vx*wz-ux*vz*wy
1344         Записывает в k значение m
1344         Записывает в l значение n
1344         Записывает в vx значение wx
1344         Записывает в vy значение wy
1344         Записывает в vz значение wz
1345         Записывает в m значение ed[k][l]
1345         Записывает в ed[k][l] значение -1-m
1350 Вызывает reset_edges()
1351 Возвращает vol*fe
```

<a id="sym-1428161"></a>

## voro::voronoicell_base::face_areas

Source/Runtime/Experimental/Voronoi/Private/voro++/src/cell.cc, строка 1357 · function

```
void voro::voronoicell_base::face_areas(std::vector<double> & v)
```

AST · строки 1357–1388

```
1358 Объявляет — double area;
1359 Вызывает v.clear()
1360 Объявляет — int i,j,k,l,m,n;
1361 Объявляет — double ux,uy,uz,vx,vy,vz,wx,wy,wz;
1362 Цикл — for(i=1;i<p;i++)
1362   Цикл — for(j=0;j<nu[i];j++)
1363     Записывает в k значение ed[i][j]
1364     Если (k>=0)
1365       Записывает в area значение 0
1366       Записывает в ed[i][j] значение -1-k
1367       Записывает в l значение cycle_up(ed[i][nu[i]+j],k)
1368       Записывает в m значение ed[k][l]
1368       Записывает в ed[k][l] значение -1-m
1369       Цикл с условием — while(m!=i)
1370         Записывает в n значение cycle_up(ed[k][nu[k]+l],m)
1371         Записывает в ux значение pts[3*k]-pts[3*i]
1372         Записывает в uy значение pts[3*k+1]-pts[3*i+1]
1373         Записывает в uz значение pts[3*k+2]-pts[3*i+2]
1374         Записывает в vx значение pts[3*m]-pts[3*i]
1375         Записывает в vy значение pts[3*m+1]-pts[3*i+1]
1376         Записывает в vz значение pts[3*m+2]-pts[3*i+2]
1377         Записывает в wx значение uy*vz-uz*vy
1378         Записывает в wy значение uz*vx-ux*vz
1379         Записывает в wz значение ux*vy-uy*vx
1380         Обновляет area операцией += с sqrt(wx*wx+wy*wy+wz*wz)
1381         Записывает в k значение m
1381         Записывает в l значение n
1382         Записывает в m значение ed[k][l]
1382         Записывает в ed[k][l] значение -1-m
1384       Вызывает v.push_back(0.125*area)
1387 Вызывает reset_edges()
```

<a id="sym-1428162"></a>

## voro::voronoicell_base::surface_area

Source/Runtime/Experimental/Voronoi/Private/voro++/src/cell.cc, строка 1393 · function

```
double voro::voronoicell_base::surface_area()
```

AST · строки 1393–1422

```
1394 Объявляет — double area=0;
1395 Объявляет — int i,j,k,l,m,n;
1396 Объявляет — double ux,uy,uz,vx,vy,vz,wx,wy,wz;
1397 Цикл — for(i=1;i<p;i++)
1397   Цикл — for(j=0;j<nu[i];j++)
1398     Записывает в k значение ed[i][j]
1399     Если (k>=0)
1400       Записывает в ed[i][j] значение -1-k
1401       Записывает в l значение cycle_up(ed[i][nu[i]+j],k)
1402       Записывает в m значение ed[k][l]
1402       Записывает в ed[k][l] значение -1-m
1403       Цикл с условием — while(m!=i)
1404         Записывает в n значение cycle_up(ed[k][nu[k]+l],m)
1405         Записывает в ux значение pts[3*k]-pts[3*i]
1406         Записывает в uy значение pts[3*k+1]-pts[3*i+1]
1407         Записывает в uz значение pts[3*k+2]-pts[3*i+2]
1408         Записывает в vx значение pts[3*m]-pts[3*i]
1409         Записывает в vy значение pts[3*m+1]-pts[3*i+1]
1410         Записывает в vz значение pts[3*m+2]-pts[3*i+2]
1411         Записывает в wx значение uy*vz-uz*vy
1412         Записывает в wy значение uz*vx-ux*vz
1413         Записывает в wz значение ux*vy-uy*vx
1414         Обновляет area операцией += с sqrt(wx*wx+wy*wy+wz*wz)
1415         Записывает в k значение m
1415         Записывает в l значение n
1416         Записывает в m значение ed[k][l]
1416         Записывает в ed[k][l] значение -1-m
1420 Вызывает reset_edges()
1421 Возвращает 0.125*area
```

<a id="sym-1428163"></a>

## voro::voronoicell_base::centroid

Source/Runtime/Experimental/Voronoi/Private/voro++/src/cell.cc, строка 1429 · function

```
void voro::voronoicell_base::centroid(double & cx,double & cy,double & cz)
```

AST · строки 1429–1469

```
1430 Объявляет — double tvol,vol=0;
1430 Записывает в cx значение cy=cz=0
1431 Объявляет — int i,j,k,l,m,n;
1432 Объявляет — double ux,uy,uz,vx,vy,vz,wx,wy,wz;
1433 Цикл — for(i=1;i<p;i++)
1434   Записывает в ux значение *pts-pts[3*i]
1435   Записывает в uy значение pts[1]-pts[3*i+1]
1436   Записывает в uz значение pts[2]-pts[3*i+2]
1437   Цикл — for(j=0;j<nu[i];j++)
1438     Записывает в k значение ed[i][j]
1439     Если (k>=0)
1440       Записывает в ed[i][j] значение -1-k
1441       Записывает в l значение cycle_up(ed[i][nu[i]+j],k)
1442       Записывает в vx значение pts[3*k]-*pts
1443       Записывает в vy значение pts[3*k+1]-pts[1]
1444       Записывает в vz значение pts[3*k+2]-pts[2]
1445       Записывает в m значение ed[k][l]
1445       Записывает в ed[k][l] значение -1-m
1446       Цикл с условием — while(m!=i)
1447         Записывает в n значение cycle_up(ed[k][nu[k]+l],m)
1448         Записывает в wx значение pts[3*m]-*pts
1449         Записывает в wy значение pts[3*m+1]-pts[1]
1450         Записывает в wz значение pts[3*m+2]-pts[2]
1451         Записывает в tvol значение ux*vy*wz+uy*vz*wx+uz*vx*wy-uz*vy*wx-uy*vx*wz-ux*vz*wy
1452         Обновляет vol операцией += с tvol
1453         Обновляет cx операцией += с (wx+vx-ux)*tvol
1454         Обновляет cy операцией += с (wy+vy-uy)*tvol
1455         Обновляет cz операцией += с (wz+vz-uz)*tvol
1456         Записывает в k значение m
1456         Записывает в l значение n
1456         Записывает в vx значение wx
1456         Записывает в vy значение wy
1456         Записывает в vz значение wz
1457         Записывает в m значение ed[k][l]
1457         Записывает в ed[k][l] значение -1-m
1462 Вызывает reset_edges()
1463 Если (vol>tolerance_sq)
1464   Записывает в vol значение 0.125/vol
1465   Записывает в cx значение cx*vol+0.5*(*pts)
1466   Записывает в cy значение cy*vol+0.5*pts[1]
1467   Записывает в cz значение cz*vol+0.5*pts[2]
1468 Иначе
1468   Записывает в cx значение cy=cz=0
```

<a id="sym-1428164"></a>

## voro::voronoicell_base::max_radius_squared

Source/Runtime/Experimental/Voronoi/Private/voro++/src/cell.cc, строка 1475 · function

```
double voro::voronoicell_base::max_radius_squared()
```

AST · строки 1475–1485

```
1476 Объявляет — double r,s,*ptsp=pts+3,*ptse=pts+3*p;
1477 Записывает в r значение *pts*(*pts)+pts[1]*pts[1]+pts[2]*pts[2]
1478 Цикл с условием — while(ptsp<ptse)
1479   Записывает в s значение *ptsp*(*ptsp)
1479   Операция — ptsp++
1480   Обновляет s операцией += с *ptsp*(*ptsp)
1480   Операция — ptsp++
1481   Обновляет s операцией += с *ptsp*(*ptsp)
1481   Операция — ptsp++
1482   Если (s>r)
1482     Записывает в r значение s
1484 Возвращает r
```

<a id="sym-1428165"></a>

## voro::voronoicell_base::total_edge_distance

Source/Runtime/Experimental/Voronoi/Private/voro++/src/cell.cc, строка 1489 · function

```
double voro::voronoicell_base::total_edge_distance()
```

AST · строки 1489–1502

```
1490 Объявляет — int i,j,k;
1491 Объявляет — double dis=0,dx,dy,dz;
1492 Цикл — for(i=0;i<p-1;i++)
1492   Цикл — for(j=0;j<nu[i];j++)
1493     Записывает в k значение ed[i][j]
1494     Если (k>i)
1495       Записывает в dx значение pts[3*k]-pts[3*i]
1496       Записывает в dy значение pts[3*k+1]-pts[3*i+1]
1497       Записывает в dz значение pts[3*k+2]-pts[3*i+2]
1498       Обновляет dis операцией += с sqrt(dx*dx+dy*dy+dz*dz)
1501 Возвращает 0.5*dis
```

<a id="sym-1428166"></a>

## voro::voronoicell_base::search_edge

Source/Runtime/Experimental/Voronoi/Private/voro++/src/cell.cc, строка 1504 · function

```
bool voro::voronoicell_base::search_edge(int l,int & m,int & k)
```

AST · строки 1504–1510

```
1505 Цикл — for(m=0;m<nu[l];m++)
1506   Записывает в k значение ed[l][m]
1507   Если (k>=0)
1507     Возвращает true
1509 Возвращает false
```

<a id="sym-1428167"></a>

## voro::voronoicell_base::reset_edges

Source/Runtime/Experimental/Voronoi/Private/voro++/src/cell.cc, строка 1518 · function

```
void voro::voronoicell_base::reset_edges()
```

AST · строки 1518–1524

```
1519 Объявляет — int i,j;
1520 Цикл — for(i=0;i<p;i++)
1520   Цикл — for(j=0;j<nu[i];j++)
1521     Если (ed[i][j]>=0)
1521       Вызывает voro_fatal_error("Edge reset routine found a previously untested edge",VOROPP_INTERNAL_ERROR)
1522     Записывает в ed[i][j] значение -1-ed[i][j]
```

<a id="sym-1428168"></a>

## voro::voronoicell_base::m_test

Source/Runtime/Experimental/Voronoi/Private/voro++/src/cell.cc, строка 1536 · function

```
int voro::voronoicell_base::m_test(int n,double & ans)
```

AST · строки 1536–1547

```
1537 Объявляет — double *pp=pts+n+(size_t(n)<<1);
1538 Записывает в ans значение *(pp++)*px
1539 Обновляет ans операцией += с *(pp++)*py
1540 Обновляет ans операцией += с *pp*pz-prsq
1541 Если (ans<-tolerance2)
1542   Возвращает -1
1543 Иначе
1543   Если (ans>tolerance2)
1544     Возвращает 1
1546 Возвращает check_marginal(n,ans)
```

<a id="sym-1428169"></a>

## voro::voronoicell_base::check_marginal

Source/Runtime/Experimental/Voronoi/Private/voro++/src/cell.cc, строка 1561 · function

```
int voro::voronoicell_base::check_marginal(int n,double & ans)
```

AST · строки 1561–1579

```
1562 Объявляет — int i;
1563 Цикл — for(i=0;i<n_marg;i+=2)
1563   Если (marg[i]==n)
1563     Возвращает marg[i+1]
1564 Если (n_marg==current_marginal)
1565   Обновляет current_marginal операцией <<= с 1
1566   Если (current_marginal>max_marginal)
1567     Вызывает voro_fatal_error("Marginal case buffer allocation exceeded absolute maximum",VOROPP_MEMORY_ERROR)
1568   Ветка препроцессора — #if VOROPP_VERBOSE >=2
1569     Вызывает fprintf(stderr,"Marginal cases buffer scaled up to %d\n",i)
1571   Объявляет — int *pmarg=new int[current_marginal];
1572   Цикл — for(int j=0;j<n_marg;j++)
1572     Записывает в pmarg[j] значение marg[j]
1573   Операция — delete [] marg
1574   Записывает в marg значение pmarg
1576 Записывает в marg[n_marg++] значение n
1577 Записывает в marg[n_marg++] значение ans>tolerance?1:(ans<-tolerance?-1:0)
1578 Возвращает marg[n_marg-1]
```

<a id="sym-1428170"></a>

## voro::voronoicell_base::normals

Source/Runtime/Experimental/Voronoi/Private/voro++/src/cell.cc, строка 1585 · function

```
void voro::voronoicell_base::normals(std::vector<double> & v)
```

AST · строки 1585–1593

```
1586 Объявляет — int i,j,k;
1587 Вызывает v.clear()
1588 Цикл — for(i=1;i<p;i++)
1588   Цикл — for(j=0;j<nu[i];j++)
1589     Записывает в k значение ed[i][j]
1590     Если (k>=0)
1590       Вызывает normals_search(v,i,j,k)
1592 Вызывает reset_edges()
```

<a id="sym-1428171"></a>

## voro::voronoicell_base::normals_search

Source/Runtime/Experimental/Voronoi/Private/voro++/src/cell.cc, строка 1606 · function

```
void voro::voronoicell_base::normals_search(std::vector<double> & v,int i,int j,int k)
```

AST · строки 1606–1662

```
1607 Записывает в ed[i][j] значение -1-k
1608 Объявляет — int l=cycle_up(ed[i][nu[i]+j],k),m;
1609 Объявляет — double ux,uy,uz,vx,vy,vz,wx,wy,wz,wmag;
1610 Тело цикла — do
1611   Записывает в m значение ed[k][l]
1611   Записывает в ed[k][l] значение -1-m
1612   Записывает в ux значение pts[3*m]-pts[3*k]
1613   Записывает в uy значение pts[3*m+1]-pts[3*k+1]
1614   Записывает в uz значение pts[3*m+2]-pts[3*k+2]
1617   Если (ux*ux+uy*uy+uz*uz>tolerance_sq)
1618     Цикл с условием — while(m!=i)
1619       Записывает в l значение cycle_up(ed[k][nu[k]+l],m)
1620       Записывает в k значение m
1620       Записывает в m значение ed[k][l]
1620       Записывает в ed[k][l] значение -1-m
1621       Записывает в vx значение pts[3*m]-pts[3*k]
1622       Записывает в vy значение pts[3*m+1]-pts[3*k+1]
1623       Записывает в vz значение pts[3*m+2]-pts[3*k+2]
1627       Записывает в wx значение uz*vy-uy*vz
1628       Записывает в wy значение ux*vz-uz*vx
1629       Записывает в wz значение uy*vx-ux*vy
1630       Записывает в wmag значение wx*wx+wy*wy+wz*wz
1634       Если (wmag>tolerance_sq)
1637         Записывает в wmag значение 1/sqrt(wmag)
1638         Вызывает v.push_back(wx*wmag)
1639         Вызывает v.push_back(wy*wmag)
1640         Вызывает v.push_back(wz*wmag)
1644         Цикл с условием — while(m!=i)
1645           Записывает в l значение cycle_up(ed[k][nu[k]+l],m)
1646           Записывает в k значение m
1646           Записывает в m значение ed[k][l]
1646           Записывает в ed[k][l] значение -1-m
1648         Завершает вызов без значения
1651     Вызывает v.push_back(0)
1652     Вызывает v.push_back(0)
1653     Вызывает v.push_back(0)
1654     Завершает вызов без значения
1656   Записывает в l значение cycle_up(ed[k][nu[k]+l],m)
1657   Записывает в k значение m
1610 Условие продолжения — (k!=i)
1659 Вызывает v.push_back(0)
1660 Вызывает v.push_back(0)
1661 Вызывает v.push_back(0)
```

<a id="sym-1428172"></a>

## voro::voronoicell_base::number_of_faces

Source/Runtime/Experimental/Voronoi/Private/voro++/src/cell.cc, строка 1667 · function

```
int voro::voronoicell_base::number_of_faces()
```

AST · строки 1667–1686

```
1668 Объявляет — int i,j,k,l,m,s=0;
1669 Цикл — for(i=1;i<p;i++)
1669   Цикл — for(j=0;j<nu[i];j++)
1670     Записывает в k значение ed[i][j]
1671     Если (k>=0)
1672       Операция — s++
1673       Записывает в ed[i][j] значение -1-k
1674       Записывает в l значение cycle_up(ed[i][nu[i]+j],k)
1675       Тело цикла — do
1676         Записывает в m значение ed[k][l]
1677         Записывает в ed[k][l] значение -1-m
1678         Записывает в l значение cycle_up(ed[k][nu[k]+l],m)
1679         Записывает в k значение m
1675       Условие продолжения — (k!=i)
1684 Вызывает reset_edges()
1685 Возвращает s
```

<a id="sym-1428173"></a>

## voro::voronoicell_base::vertex_orders

Source/Runtime/Experimental/Voronoi/Private/voro++/src/cell.cc, строка 1690 · function

```
void voro::voronoicell_base::vertex_orders(std::vector<int> & v)
```

AST · строки 1690–1693

```
1691 Вызывает v.resize(p)
1692 Цикл — for(int i=0;i<p;i++)
1692   Записывает в v[i] значение nu[i]
```

<a id="sym-1428174"></a>

## voro::voronoicell_base::vertices

Source/Runtime/Experimental/Voronoi/Private/voro++/src/cell.cc, строка 1697 · function

```
void voro::voronoicell_base::vertices(std::vector<double> & v)
```

AST · строки 1697–1705

```
1698 Вызывает v.resize(3*p)
1699 Объявляет — double *ptsp=pts;
1700 Цикл — for(int i=0;i<3*p;i+=3)
1701   Записывает в v[i] значение *(ptsp++)*0.5
1702   Записывает в v[i+1] значение *(ptsp++)*0.5
1703   Записывает в v[i+2] значение *(ptsp++)*0.5
```

<a id="sym-1428175"></a>

## voro::voronoicell_base::vertices

Source/Runtime/Experimental/Voronoi/Private/voro++/src/cell.cc, строка 1712 · function

```
void voro::voronoicell_base::vertices(double x,double y,double z,std::vector<double> & v)
```

AST · строки 1712–1720

```
1713 Вызывает v.resize(3*p)
1714 Объявляет — double *ptsp=pts;
1715 Цикл — for(int i=0;i<3*p;i+=3)
1716   Записывает в v[i] значение x+*(ptsp++)*0.5
1717   Записывает в v[i+1] значение y+*(ptsp++)*0.5
1718   Записывает в v[i+2] значение z+*(ptsp++)*0.5
```

<a id="sym-1428176"></a>

## voro::voronoicell_base::face_perimeters

Source/Runtime/Experimental/Voronoi/Private/voro++/src/cell.cc, строка 1724 · function

```
void voro::voronoicell_base::face_perimeters(std::vector<double> & v)
```

AST · строки 1724–1751

```
1725 Вызывает v.clear()
1726 Объявляет — int i,j,k,l,m;
1727 Объявляет — double dx,dy,dz,perim;
1728 Цикл — for(i=1;i<p;i++)
1728   Цикл — for(j=0;j<nu[i];j++)
1729     Записывает в k значение ed[i][j]
1730     Если (k>=0)
1731       Записывает в dx значение pts[3*k]-pts[3*i]
1732       Записывает в dy значение pts[3*k+1]-pts[3*i+1]
1733       Записывает в dz значение pts[3*k+2]-pts[3*i+2]
1734       Записывает в perim значение sqrt(dx*dx+dy*dy+dz*dz)
1735       Записывает в ed[i][j] значение -1-k
1736       Записывает в l значение cycle_up(ed[i][nu[i]+j],k)
1737       Тело цикла — do
1738         Записывает в m значение ed[k][l]
1739         Записывает в dx значение pts[3*m]-pts[3*k]
1740         Записывает в dy значение pts[3*m+1]-pts[3*k+1]
1741         Записывает в dz значение pts[3*m+2]-pts[3*k+2]
1742         Обновляет perim операцией += с sqrt(dx*dx+dy*dy+dz*dz)
1743         Записывает в ed[k][l] значение -1-m
1744         Записывает в l значение cycle_up(ed[k][nu[k]+l],m)
1745         Записывает в k значение m
1737       Условие продолжения — (k!=i)
1747       Вызывает v.push_back(0.5*perim)
1750 Вызывает reset_edges()
```

<a id="sym-1428177"></a>

## voro::voronoicell_base::face_vertices

Source/Runtime/Experimental/Voronoi/Private/voro++/src/cell.cc, строка 1756 · function

```
void voro::voronoicell_base::face_vertices(std::vector<int> & v)
```

AST · строки 1756–1779

```
1757 Объявляет — int i,j,k,l,m,vp(0),vn;
1758 Вызывает v.clear()
1759 Цикл — for(i=1;i<p;i++)
1759   Цикл — for(j=0;j<nu[i];j++)
1760     Записывает в k значение ed[i][j]
1761     Если (k>=0)
1762       Вызывает v.push_back(0)
1763       Вызывает v.push_back(i)
1764       Записывает в ed[i][j] значение -1-k
1765       Записывает в l значение cycle_up(ed[i][nu[i]+j],k)
1766       Тело цикла — do
1767         Вызывает v.push_back(k)
1768         Записывает в m значение ed[k][l]
1769         Записывает в ed[k][l] значение -1-m
1770         Записывает в l значение cycle_up(ed[k][nu[k]+l],m)
1771         Записывает в k значение m
1766       Условие продолжения — (k!=i)
1773       Записывает в vn значение v.size()
1774       Записывает в v[vp] значение vn-vp-1
1775       Записывает в vp значение vn
1778 Вызывает reset_edges()
```

<a id="sym-1428178"></a>

## voro::voronoicell_base::face_orders

Source/Runtime/Experimental/Voronoi/Private/voro++/src/cell.cc, строка 1783 · function

```
void voro::voronoicell_base::face_orders(std::vector<int> & v)
```

AST · строки 1783–1803

```
1784 Объявляет — int i,j,k,l,m,q;
1785 Вызывает v.clear()
1786 Цикл — for(i=1;i<p;i++)
1786   Цикл — for(j=0;j<nu[i];j++)
1787     Записывает в k значение ed[i][j]
1788     Если (k>=0)
1789       Записывает в q значение 1
1790       Записывает в ed[i][j] значение -1-k
1791       Записывает в l значение cycle_up(ed[i][nu[i]+j],k)
1792       Тело цикла — do
1793         Операция — q++
1794         Записывает в m значение ed[k][l]
1795         Записывает в ed[k][l] значение -1-m
1796         Записывает в l значение cycle_up(ed[k][nu[k]+l],m)
1797         Записывает в k значение m
1792       Условие продолжения — (k!=i)
1799       Вызывает v.push_back(q)
1799       Операция — ;
1802 Вызывает reset_edges()
```

<a id="sym-1428179"></a>

## voro::voronoicell_base::face_freq_table

Source/Runtime/Experimental/Voronoi/Private/voro++/src/cell.cc, строка 1808 · function

```
void voro::voronoicell_base::face_freq_table(std::vector<int> & v)
```

AST · строки 1808–1829

```
1809 Объявляет — int i,j,k,l,m,q;
1810 Вызывает v.clear()
1811 Цикл — for(i=1;i<p;i++)
1811   Цикл — for(j=0;j<nu[i];j++)
1812     Записывает в k значение ed[i][j]
1813     Если (k>=0)
1814       Записывает в q значение 1
1815       Записывает в ed[i][j] значение -1-k
1816       Записывает в l значение cycle_up(ed[i][nu[i]+j],k)
1817       Тело цикла — do
1818         Операция — q++
1819         Записывает в m значение ed[k][l]
1820         Записывает в ed[k][l] значение -1-m
1821         Записывает в l значение cycle_up(ed[k][nu[k]+l],m)
1822         Записывает в k значение m
1817       Условие продолжения — (k!=i)
1824       Если ((unsigned int) q>=v.size())
1824         Вызывает v.resize(q+1,0)
1825       Операция — v[q]++
1828 Вызывает reset_edges()
```

<a id="sym-1428180"></a>

## voro::voronoicell_base::plane_intersects

Source/Runtime/Experimental/Voronoi/Private/voro++/src/cell.cc, строка 1837 · function

```
bool voro::voronoicell_base::plane_intersects(double x,double y,double z,double rsq)
```

AST · строки 1837–1841

```
1838 Объявляет — double g=x*pts[3*up]+y*pts[3*up+1]+z*pts[3*up+2];
1839 Если (g<rsq)
1839   Возвращает plane_intersects_track(x,y,z,rsq,g)
1840 Возвращает true
```

<a id="sym-1428181"></a>

## voro::voronoicell_base::plane_intersects_guess

Source/Runtime/Experimental/Voronoi/Private/voro++/src/cell.cc, строка 1850 · function

```
bool voro::voronoicell_base::plane_intersects_guess(double x,double y,double z,double rsq)
```

AST · строки 1850–1867

```
1851 Записывает в up значение 0
1852 Объявляет — double g=x*pts[3*up]+y*pts[3*up+1]+z*pts[3*up+2];
1853 Если (g<rsq)
1854   Объявляет — int ca=1,cc=p>>3,mp=1;
1855   Объявляет — double m;
1856   Цикл с условием — while(ca<cc)
1857     Записывает в m значение x*pts[3*mp]+y*pts[3*mp+1]+z*pts[3*mp+2]
1858     Если (m>g)
1859       Если (m>rsq)
1859         Возвращает true
1860       Записывает в g значение m
1860       Записывает в up значение mp
1862     Обновляет ca операцией += с mp++
1864   Возвращает plane_intersects_track(x,y,z,rsq,g)
1866 Возвращает true
```

<a id="sym-1428182"></a>

## voro::voronoicell_base::plane_intersects_track

Source/Runtime/Experimental/Voronoi/Private/voro++/src/cell.cc, строка 1876 · function

```
bool voro::voronoicell_base::plane_intersects_track(double x,double y,double z,double rsq,double g)
```

AST · строки 1876–1921

```
1877 Объявляет — int count=0,ls,usOuter,tp;
1878 Объявляет — double t;
1881 Цикл — for(usOuter=0;usOuter<nu[up];usOuter++)
1882   Записывает в tp значение ed[up][usOuter]
1883   Записывает в t значение x*pts[3*tp]+y*pts[3*tp+1]+z*pts[3*tp+2]
1884   Если (t>g)
1885     Записывает в ls значение ed[up][nu[up]+usOuter]
1886     Записывает в up значение tp
1887     Цикл с условием — while (t<rsq)
1888       Если (++count>=p)
1889         Ветка препроцессора — #if VOROPP_VERBOSE >=1
1890           Вызывает fputs("Bailed out of convex calculation",stderr)
1892         Цикл — for(tp=0;tp<p;tp++)
1892           Если (x*pts[3*tp]+y*pts[3*tp+1]+z*pts[3*tp+2]>rsq)
1892             Возвращает true
1893         Возвращает false
1899       Объявляет — int usInner;
1900       Цикл — for(usInner=0;usInner<ls;usInner++)
1901         Записывает в tp значение ed[up][usInner]
1902         Записывает в g значение x*pts[3*tp]+y*pts[3*tp+1]+z*pts[3*tp+2]
1903         Если (g>t)
1903           Выходит из ближайшего цикла или switch — break;
1905       Если (usInner==ls)
1906         Операция — usInner++
1907         Цикл с условием — while(usInner<nu[up])
1908           Записывает в tp значение ed[up][usInner]
1909           Записывает в g значение x*pts[3*tp]+y*pts[3*tp+1]+z*pts[3*tp+2]
1910           Если (g>t)
1910             Выходит из ближайшего цикла или switch — break;
1911           Операция — usInner++
1913         Если (usInner==nu[up])
1913           Возвращает false
1915       Записывает в ls значение ed[up][nu[up]+usInner]
1915       Записывает в up значение tp
1915       Записывает в t значение g
1917     Возвращает true
1920 Возвращает false
```

<a id="sym-1428183"></a>

## voro::voronoicell_base::number_of_edges

Source/Runtime/Experimental/Voronoi/Private/voro++/src/cell.cc, строка 1925 · function

```
int voro::voronoicell_base::number_of_edges()
```

AST · строки 1925–1929

```
1926 Объявляет — int edges=0,*nup=nu;
1927 Цикл с условием — while(nup<nu+p)
1927   Обновляет edges операцией += с *(nup++)
1928 Возвращает edges>>1
```

<a id="sym-1428184"></a>

## voro::voronoicell_neighbor::init

Source/Runtime/Experimental/Voronoi/Private/voro++/src/cell.cc, строка 1938 · function

```
void voro::voronoicell_neighbor::init(double xmin,double xmax,double ymin,double ymax,double zmin,double zmax)
```

AST · строки 1938–1951

```
1939 Вызывает init_base(xmin,xmax,ymin,ymax,zmin,zmax)
1940 Объявляет — int *q=mne[3];
1941 Записывает в *q значение -5
1941 Записывает в q[1] значение -3
1941 Записывает в q[2] значение -1
1942 Записывает в q[3] значение -5
1942 Записывает в q[4] значение -2
1942 Записывает в q[5] значение -3
1943 Записывает в q[6] значение -5
1943 Записывает в q[7] значение -1
1943 Записывает в q[8] значение -4
1944 Записывает в q[9] значение -5
1944 Записывает в q[10] значение -4
1944 Записывает в q[11] значение -2
1945 Записывает в q[12] значение -6
1945 Записывает в q[13] значение -1
1945 Записывает в q[14] значение -3
1946 Записывает в q[15] значение -6
1946 Записывает в q[16] значение -3
1946 Записывает в q[17] значение -2
1947 Записывает в q[18] значение -6
1947 Записывает в q[19] значение -4
1947 Записывает в q[20] значение -1
1948 Записывает в q[21] значение -6
1948 Записывает в q[22] значение -2
1948 Записывает в q[23] значение -4
1949 Записывает в *ne значение q
1949 Записывает в ne[1] значение q+3
1949 Записывает в ne[2] значение q+6
1949 Записывает в ne[3] значение q+9
1950 Записывает в ne[4] значение q+12
1950 Записывает в ne[5] значение q+15
1950 Записывает в ne[6] значение q+18
1950 Записывает в ne[7] значение q+21
```

<a id="sym-1428185"></a>

## voro::voronoicell_neighbor::init_octahedron

Source/Runtime/Experimental/Voronoi/Private/voro++/src/cell.cc, строка 1960 · function

```
void voro::voronoicell_neighbor::init_octahedron(double l)
```

AST · строки 1960–1970

```
1961 Вызывает init_octahedron_base(l)
1962 Объявляет — int *q=mne[4];
1963 Записывает в *q значение -5
1963 Записывает в q[1] значение -6
1963 Записывает в q[2] значение -7
1963 Записывает в q[3] значение -8
1964 Записывает в q[4] значение -1
1964 Записывает в q[5] значение -2
1964 Записывает в q[6] значение -3
1964 Записывает в q[7] значение -4
1965 Записывает в q[8] значение -6
1965 Записывает в q[9] значение -5
1965 Записывает в q[10] значение -2
1965 Записывает в q[11] значение -1
1966 Записывает в q[12] значение -8
1966 Записывает в q[13] значение -7
1966 Записывает в q[14] значение -4
1966 Записывает в q[15] значение -3
1967 Записывает в q[16] значение -5
1967 Записывает в q[17] значение -8
1967 Записывает в q[18] значение -3
1967 Записывает в q[19] значение -2
1968 Записывает в q[20] значение -7
1968 Записывает в q[21] значение -6
1968 Записывает в q[22] значение -1
1968 Записывает в q[23] значение -4
1969 Записывает в *ne значение q
1969 Записывает в ne[1] значение q+4
1969 Записывает в ne[2] значение q+8
1969 Записывает в ne[3] значение q+12
1969 Записывает в ne[4] значение q+16
1969 Записывает в ne[5] значение q+20
```

<a id="sym-1428186"></a>

## voro::voronoicell_neighbor::init_tetrahedron

Source/Runtime/Experimental/Voronoi/Private/voro++/src/cell.cc, строка 1980 · function

```
void voro::voronoicell_neighbor::init_tetrahedron(double x0,double y0,double z0,double x1,double y1,double z1,double x2,double y2,double z2,double x3,double y3,double z3)
```

AST · строки 1980–1988

```
1981 Вызывает init_tetrahedron_base(x0,y0,z0,x1,y1,z1,x2,y2,z2,x3,y3,z3)
1982 Объявляет — int *q=mne[3];
1983 Записывает в *q значение -4
1983 Записывает в q[1] значение -3
1983 Записывает в q[2] значение -2
1984 Записывает в q[3] значение -3
1984 Записывает в q[4] значение -4
1984 Записывает в q[5] значение -1
1985 Записывает в q[6] значение -4
1985 Записывает в q[7] значение -2
1985 Записывает в q[8] значение -1
1986 Записывает в q[9] значение -2
1986 Записывает в q[10] значение -3
1986 Записывает в q[11] значение -1
1987 Записывает в *ne значение q
1987 Записывает в ne[1] значение q+3
1987 Записывает в ne[2] значение q+6
1987 Записывает в ne[3] значение q+9
```

<a id="sym-1428187"></a>

## voro::voronoicell_neighbor::check_facets

Source/Runtime/Experimental/Voronoi/Private/voro++/src/cell.cc, строка 1992 · function

```
void voro::voronoicell_neighbor::check_facets()
```

AST · строки 1992–2010

```
1993 Объявляет — int i,j,k,l,m,q;
1994 Цикл — for(i=1;i<p;i++)
1994   Цикл — for(j=0;j<nu[i];j++)
1995     Записывает в k значение ed[i][j]
1996     Если (k>=0)
1997       Записывает в ed[i][j] значение -1-k
1998       Записывает в q значение ne[i][j]
1999       Записывает в l значение cycle_up(ed[i][nu[i]+j],k)
2000       Тело цикла — do
2001         Записывает в m значение ed[k][l]
2002         Записывает в ed[k][l] значение -1-m
2003         Если (ne[k][l]!=q)
2003           Вызывает fprintf(stderr,"Facet error at (%d,%d)=%d, started from (%d,%d)=%d\n",k,l,ne[k][l],i,j,q)
2004         Записывает в l значение cycle_up(ed[k][nu[k]+l],m)
2005         Записывает в k значение m
2000       Условие продолжения — (k!=i)
2009 Вызывает reset_edges()
```

<a id="sym-1428188"></a>

## voro::voronoicell_neighbor::voronoicell_neighbor

Source/Runtime/Experimental/Voronoi/Private/voro++/src/cell.cc, строка 2013 · function

```
voro::voronoicell_neighbor::voronoicell_neighbor()
```

AST с фрагментами · строки 2013–2021

```
2014 Объявляет — int i;
2015 Вызывает check(current_vertex_order >= 4)
2016 Записывает в mne значение new int
2017 Записывает в ne значение new int
2018 Цикл — for(i=0;i<3;i++)
2018   Записывает в mne[i] значение new int[init_n_vertices*i]
2019 Записывает в mne[3] значение new int[init_3_vertices*3]
2020 Цикл — for(i=4;i<current_vertex_order;i++)
2020   Записывает в mne[i] значение new int[init_n_vertices*i]
```

<a id="sym-1428189"></a>

## voro::voronoicell_neighbor::~voronoicell_neighbor

Source/Runtime/Experimental/Voronoi/Private/voro++/src/cell.cc, строка 2025 · function

```
voro::voronoicell_neighbor::~voronoicell_neighbor()
```

AST · строки 2025–2029

```
2026 Цикл — for(int i=current_vertex_order-1;i>=0;i--)
2026   Если (mem[i]>0)
2026     Операция — delete [] mne[i]
2027 Операция — delete [] mne
2028 Операция — delete [] ne
```

<a id="sym-1428190"></a>

## voro::voronoicell_neighbor::neighbors

Source/Runtime/Experimental/Voronoi/Private/voro++/src/cell.cc, строка 2032 · function

```
void voro::voronoicell_neighbor::neighbors(std::vector<int> & v)
```

AST · строки 2032–2050

```
2033 Вызывает v.clear()
2034 Объявляет — int i,j,k,l,m;
2035 Цикл — for(i=1;i<p;i++)
2035   Цикл — for(j=0;j<nu[i];j++)
2036     Записывает в k значение ed[i][j]
2037     Если (k>=0)
2038       Вызывает v.push_back(ne[i][j])
2039       Записывает в ed[i][j] значение -1-k
2040       Записывает в l значение cycle_up(ed[i][nu[i]+j],k)
2041       Тело цикла — do
2042         Записывает в m значение ed[k][l]
2043         Записывает в ed[k][l] значение -1-m
2044         Записывает в l значение cycle_up(ed[k][nu[k]+l],m)
2045         Записывает в k значение m
2041       Условие продолжения — (k!=i)
2049 Вызывает reset_edges()
```

<a id="sym-1428191"></a>

## voro::voronoicell_neighbor::neighborsTArray

Source/Runtime/Experimental/Voronoi/Private/voro++/src/cell.cc, строка 2052 · function

```
void voro::voronoicell_neighbor::neighborsTArray(TArray<int> & nbrs,bool excludeBounds)
```

AST · строки 2052–2072

```
2053 Вызывает nbrs.Empty()
2054 Объявляет — int i, j, k, l, m;
2055 Цикл — for (i = 1; i < p; i++)
2055   Цикл — for (j = 0; j < nu[i]; j++)
2056     Записывает в k значение ed[i][j]
2057     Если (k >= 0)
2058       Если (!excludeBounds || ne[i][j] >= 0)
2059         Вызывает nbrs.Add(ne[i][j])
2061       Записывает в ed[i][j] значение -1 - k
2062       Записывает в l значение cycle_up(ed[i][nu[i] + j], k)
2063       Тело цикла — do
2064         Записывает в m значение ed[k][l]
2065         Записывает в ed[k][l] значение -1 - m
2066         Записывает в l значение cycle_up(ed[k][nu[k] + l], m)
2067         Записывает в k значение m
2063       Условие продолжения — (k != i)
2071 Вызывает reset_edges()
```

<a id="sym-1428192"></a>

## voro::voronoicell_neighbor::extractCellInfo

Source/Runtime/Experimental/Voronoi/Private/voro++/src/cell.cc, строка 2074 · function

```
void voro::voronoicell_neighbor::extractCellInfo(const FVector & CellPosition,TArray<FVector> & Vertices,TArray<int32> & FaceVertexIndices,TArray<int32> & Nbrs,TArray<FVector> & Normals)
```

AST · строки 2074–2152

```
2076 Вызывает Vertices.SetNumUninitialized(p)
2077 Объявляет — double *ptsp = pts;
2078 Цикл — for (int i = 0; i < p; i++)
2080   Записывает в Vertices[i].X значение CellPosition.X + *(ptsp++)*0.5
2081   Записывает в Vertices[i].Y значение CellPosition.Y + *(ptsp++)*0.5
2082   Записывает в Vertices[i].Z значение CellPosition.Z + *(ptsp++)*0.5
2086 Вызывает FaceVertexIndices.Reset()
2086 Вызывает Nbrs.Reset()
2086 Вызывает Normals.Reset()
2089 Объявляет — int i, j, k, l, m, vp(0), vn;
2090 Цикл — for (i = 1; i < p; i++)
2090   Цикл — for (j = 0; j < nu[i]; j++)
2091     Записывает в k значение ed[i][j]
2092     Если (k >= 0)
2093       Вызывает Nbrs.Add(ne[i][j])
2094       Вызывает FaceVertexIndices.Add(0)
2095       Вызывает FaceVertexIndices.Add(i)
2096       Объявляет — FVector Normal(0,0,0);
2097       Объявляет — double foundEdgeMag = 0;
2098       Объявляет — double ux = 0, uy = 0, uz = 0, vx, vy, vz, wx, wy, wz, wmag = 0;
2100       Записывает в ed[i][j] значение -1 - k
2101       Записывает в l значение cycle_up(ed[i][nu[i] + j], k)
2102       Тело цикла — do
2103         Вызывает FaceVertexIndices.Add(k)
2104         Записывает в m значение ed[k][l]
2105         Записывает в ed[k][l] значение -1 - m
2107         Если (wmag <= tolerance_sq)
2109           Если (foundEdgeMag <= tolerance_sq)
2111             Записывает в ux значение pts[3 * m] - pts[3 * k]
2112             Записывает в uy значение pts[3 * m + 1] - pts[3 * k + 1]
2113             Записывает в uz значение pts[3 * m + 2] - pts[3 * k + 2]
2114             Записывает в foundEdgeMag значение ux * ux + uy * uy + uz * uz
2116           Иначе
2118             Записывает в vx значение pts[3 * m] - pts[3 * k]
2119             Записывает в vy значение pts[3 * m + 1] - pts[3 * k + 1]
2120             Записывает в vz значение pts[3 * m + 2] - pts[3 * k + 2]
2124             Записывает в wx значение uz * vy - uy * vz
2125             Записывает в wy значение ux * vz - uz * vx
2126             Записывает в wz значение uy * vx - ux * vy
2127             Записывает в wmag значение wx * wx + wy * wy + wz * wz
2131             Если (wmag > tolerance_sq)
2133               Объявляет — double wmagInv = 1.0 / sqrt(wmag);
2134               Записывает в Normal.X значение wx * wmagInv
2135               Записывает в Normal.Y значение wy * wmagInv
2136               Записывает в Normal.Z значение wz * wmagInv
2141         Записывает в l значение cycle_up(ed[k][nu[k] + l], m)
2142         Записывает в k значение m
2102       Условие продолжения — (k != i)
2145       Вызывает Normals.Add(Normal)
2146       Записывает в vn значение FaceVertexIndices.Num()
2147       Записывает в FaceVertexIndices[vp] значение vn - vp - 1
2148       Записывает в vp значение vn
2151 Вызывает reset_edges()
```

<a id="sym-1428193"></a>

## voro::voronoicell::extractCellInfo

Source/Runtime/Experimental/Voronoi/Private/voro++/src/cell.cc, строка 2154 · function

```
void voro::voronoicell::extractCellInfo(const FVector & CellPosition,TArray<FVector> & Vertices,TArray<int32> & FaceVertexIndices)
```

AST · строки 2154–2192

```
2156 Вызывает Vertices.SetNumUninitialized(p)
2157 Объявляет — double* ptsp = pts;
2158 Цикл — for (int i = 0; i < p; i++)
2160   Записывает в Vertices[i].X значение CellPosition.X + *(ptsp++) * 0.5
2161   Записывает в Vertices[i].Y значение CellPosition.Y + *(ptsp++) * 0.5
2162   Записывает в Vertices[i].Z значение CellPosition.Z + *(ptsp++) * 0.5
2165 Вызывает FaceVertexIndices.Reset()
2168 Объявляет — int i, j, k, l, m, vp(0), vn;
2169 Цикл — for (i = 1; i < p; i++)
2169   Цикл — for (j = 0; j < nu[i]; j++)
2170     Записывает в k значение ed[i][j]
2171     Если (k >= 0)
2172       Вызывает FaceVertexIndices.Add(0)
2173       Вызывает FaceVertexIndices.Add(i)
2175       Записывает в ed[i][j] значение -1 - k
2176       Записывает в l значение cycle_up(ed[i][nu[i] + j], k)
2177       Тело цикла — do
2178         Вызывает FaceVertexIndices.Add(k)
2179         Записывает в m значение ed[k][l]
2180         Записывает в ed[k][l] значение -1 - m
2182         Записывает в l значение cycle_up(ed[k][nu[k] + l], m)
2183         Записывает в k значение m
2177       Условие продолжения — (k != i)
2186       Записывает в vn значение FaceVertexIndices.Num()
2187       Записывает в FaceVertexIndices[vp] значение vn - vp - 1
2188       Записывает в vp значение vn
2191 Вызывает reset_edges()
```

<a id="sym-1428194"></a>

## voro::voronoicell_base::print_edges

Source/Runtime/Experimental/Voronoi/Private/voro++/src/cell.cc, строка 2196 · function

```
void voro::voronoicell_base::print_edges()
```

AST · строки 2196–2210

```
2197 Объявляет — int j;
2198 Объявляет — double *ptsp=pts;
2199 Цикл — for(int i=0;i<p;i++,ptsp+=3)
2200   Вызывает printf("%d %d  ",i,nu[i])
2201   Цикл — for(j=0;j<nu[i];j++)
2201     Вызывает printf(" %d",ed[i][j])
2202   Вызывает printf("  ")
2203   Цикл с условием — while(j<(nu[i]<<1))
2203     Вызывает printf(" %d",ed[i][j])
2204   Вызывает printf("   %d",ed[i][j])
2205   Вызывает print_edges_neighbors(i)
2206   Вызывает printf("  %g %g %g %p",*ptsp,ptsp[1],ptsp[2],(void*) ed[i])
2207   Если (ed[i]>=mep[nu[i]]+mec[nu[i]]*((nu[i]<<1)+1))
2207     Вызывает puts(" Memory error")
2208   Иначе
2208     Вызывает puts("")
```

<a id="sym-1428195"></a>

## voro::voronoicell_neighbor::print_edges_neighbors

Source/Runtime/Experimental/Voronoi/Private/voro++/src/cell.cc, строка 2213 · function

```
void voro::voronoicell_neighbor::print_edges_neighbors(int i)
```

AST · строки 2213–2220

```
2214 Если (nu[i]>0)
2215   Объявляет — int j=0;
2216   Вызывает printf("     (")
2217   Цикл с условием — while(j<nu[i]-1)
2217     Вызывает printf("%d,",ne[i][j++])
2218   Вызывает printf("%d)",ne[i][j])
2219 Иначе
2219   Вызывает printf("     ()")
```

<a id="sym-1428196"></a>

## voro::voronoicell_base::voronoicell_base

Source/Runtime/Experimental/Voronoi/Private/voro++/src/cell.hh, строка 90 · prototype

```
voro::voronoicell_base::voronoicell_base()
```

[Разбор связанной реализации](symbols-1429.md#sym-1428136)

<a id="sym-1428197"></a>

## voro::voronoicell_base::~voronoicell_base

Source/Runtime/Experimental/Voronoi/Private/voro++/src/cell.hh, строка 91 · prototype

```
voro::voronoicell_base::~voronoicell_base()
```

[Разбор связанной реализации](symbols-1429.md#sym-1428137)

<a id="sym-1428198"></a>

## voro::voronoicell_base::init_base

Source/Runtime/Experimental/Voronoi/Private/voro++/src/cell.hh, строка 92 · prototype

```
void voro::voronoicell_base::init_base(double xmin,double xmax,double ymin,double ymax,double zmin,double zmax)
```

[Разбор связанной реализации](symbols-1429.md#sym-1428148)

<a id="sym-1428199"></a>

## voro::voronoicell_base::init_octahedron_base

Source/Runtime/Experimental/Voronoi/Private/voro++/src/cell.hh, строка 93 · prototype

```
void voro::voronoicell_base::init_octahedron_base(double l)
```

[Разбор связанной реализации](symbols-1429.md#sym-1428149)

<a id="sym-1428200"></a>

## voro::voronoicell_base::init_tetrahedron_base

Source/Runtime/Experimental/Voronoi/Private/voro++/src/cell.hh, строка 94 · prototype

```
void voro::voronoicell_base::init_tetrahedron_base(double x0,double y0,double z0,double x1,double y1,double z1,double x2,double y2,double z2,double x3,double y3,double z3)
```

[Разбор связанной реализации](symbols-1429.md#sym-1428150)

<a id="sym-1428201"></a>

## voro::voronoicell_base::translate

Source/Runtime/Experimental/Voronoi/Private/voro++/src/cell.hh, строка 95 · prototype

```
void voro::voronoicell_base::translate(double x,double y,double z)
```

[Разбор связанной реализации](symbols-1429.md#sym-1428142)

<a id="sym-1428202"></a>

## voro::voronoicell_base::volume

Source/Runtime/Experimental/Voronoi/Private/voro++/src/cell.hh, строка 96 · prototype

```
double voro::voronoicell_base::volume()
```

[Разбор связанной реализации](symbols-1429.md#sym-1428160)

<a id="sym-1428203"></a>

## voro::voronoicell_base::max_radius_squared

Source/Runtime/Experimental/Voronoi/Private/voro++/src/cell.hh, строка 97 · prototype

```
double voro::voronoicell_base::max_radius_squared()
```

[Разбор связанной реализации](symbols-1429.md#sym-1428164)

<a id="sym-1428204"></a>

## voro::voronoicell_base::total_edge_distance

Source/Runtime/Experimental/Voronoi/Private/voro++/src/cell.hh, строка 98 · prototype

```
double voro::voronoicell_base::total_edge_distance()
```

[Разбор связанной реализации](symbols-1429.md#sym-1428165)

<a id="sym-1428205"></a>

## voro::voronoicell_base::surface_area

Source/Runtime/Experimental/Voronoi/Private/voro++/src/cell.hh, строка 99 · prototype

```
double voro::voronoicell_base::surface_area()
```

[Разбор связанной реализации](symbols-1429.md#sym-1428162)

<a id="sym-1428206"></a>

## voro::voronoicell_base::centroid

Source/Runtime/Experimental/Voronoi/Private/voro++/src/cell.hh, строка 100 · prototype

```
void voro::voronoicell_base::centroid(double & cx,double & cy,double & cz)
```

[Разбор связанной реализации](symbols-1429.md#sym-1428163)

<a id="sym-1428207"></a>

## voro::voronoicell_base::number_of_faces

Source/Runtime/Experimental/Voronoi/Private/voro++/src/cell.hh, строка 101 · prototype

```
int voro::voronoicell_base::number_of_faces()
```

[Разбор связанной реализации](symbols-1429.md#sym-1428172)

<a id="sym-1428208"></a>

## voro::voronoicell_base::number_of_edges

Source/Runtime/Experimental/Voronoi/Private/voro++/src/cell.hh, строка 102 · prototype

```
int voro::voronoicell_base::number_of_edges()
```

[Разбор связанной реализации](symbols-1429.md#sym-1428183)

<a id="sym-1428209"></a>

## voro::voronoicell_base::vertex_orders

Source/Runtime/Experimental/Voronoi/Private/voro++/src/cell.hh, строка 103 · prototype

```
void voro::voronoicell_base::vertex_orders(std::vector<int> & v)
```

[Разбор связанной реализации](symbols-1429.md#sym-1428173)

<a id="sym-1428210"></a>

## voro::voronoicell_base::vertices

Source/Runtime/Experimental/Voronoi/Private/voro++/src/cell.hh, строка 104 · prototype

```
void voro::voronoicell_base::vertices(std::vector<double> & v)
```

[Разбор связанной реализации](symbols-1429.md#sym-1428174)

<a id="sym-1428211"></a>

## voro::voronoicell_base::vertices

Source/Runtime/Experimental/Voronoi/Private/voro++/src/cell.hh, строка 105 · prototype

```
void voro::voronoicell_base::vertices(double x,double y,double z,std::vector<double> & v)
```

[Разбор связанной реализации](symbols-1429.md#sym-1428175)

<a id="sym-1428212"></a>

## voro::voronoicell_base::face_areas

Source/Runtime/Experimental/Voronoi/Private/voro++/src/cell.hh, строка 106 · prototype

```
void voro::voronoicell_base::face_areas(std::vector<double> & v)
```

[Разбор связанной реализации](symbols-1429.md#sym-1428161)

<a id="sym-1428213"></a>

## voro::voronoicell_base::face_orders

Source/Runtime/Experimental/Voronoi/Private/voro++/src/cell.hh, строка 107 · prototype

```
void voro::voronoicell_base::face_orders(std::vector<int> & v)
```

[Разбор связанной реализации](symbols-1429.md#sym-1428178)

<a id="sym-1428214"></a>

## voro::voronoicell_base::face_freq_table

Source/Runtime/Experimental/Voronoi/Private/voro++/src/cell.hh, строка 108 · prototype

```
void voro::voronoicell_base::face_freq_table(std::vector<int> & v)
```

[Разбор связанной реализации](symbols-1429.md#sym-1428179)

<a id="sym-1428215"></a>

## voro::voronoicell_base::face_vertices

Source/Runtime/Experimental/Voronoi/Private/voro++/src/cell.hh, строка 109 · prototype

```
void voro::voronoicell_base::face_vertices(std::vector<int> & v)
```

[Разбор связанной реализации](symbols-1429.md#sym-1428177)

<a id="sym-1428216"></a>

## voro::voronoicell_base::face_perimeters

Source/Runtime/Experimental/Voronoi/Private/voro++/src/cell.hh, строка 110 · prototype

```
void voro::voronoicell_base::face_perimeters(std::vector<double> & v)
```

[Разбор связанной реализации](symbols-1429.md#sym-1428176)

<a id="sym-1428217"></a>

## voro::voronoicell_base::normals

Source/Runtime/Experimental/Voronoi/Private/voro++/src/cell.hh, строка 111 · prototype

```
void voro::voronoicell_base::normals(std::vector<double> & v)
```

[Разбор связанной реализации](symbols-1429.md#sym-1428170)

<a id="sym-1428218"></a>

## voro::voronoicell_base::nplane

Source/Runtime/Experimental/Voronoi/Private/voro++/src/cell.hh, строка 113 · prototype

```
bool voro::voronoicell_base::nplane(vc_class & vc,double x,double y,double z,double rsq,int p_id)
```

[Разбор связанной реализации](symbols-1429.md#sym-1428156)

<a id="sym-1428219"></a>

## voro::voronoicell_base::plane_intersects

Source/Runtime/Experimental/Voronoi/Private/voro++/src/cell.hh, строка 114 · prototype

```
bool voro::voronoicell_base::plane_intersects(double x,double y,double z,double rsq)
```

[Разбор связанной реализации](symbols-1429.md#sym-1428180)

<a id="sym-1428220"></a>

## voro::voronoicell_base::plane_intersects_guess

Source/Runtime/Experimental/Voronoi/Private/voro++/src/cell.hh, строка 115 · prototype

```
bool voro::voronoicell_base::plane_intersects_guess(double x,double y,double z,double rsq)
```

[Разбор связанной реализации](symbols-1429.md#sym-1428181)

<a id="sym-1428221"></a>

## voro::voronoicell_base::construct_relations

Source/Runtime/Experimental/Voronoi/Private/voro++/src/cell.hh, строка 116 · prototype

```
void voro::voronoicell_base::construct_relations()
```

[Разбор связанной реализации](symbols-1429.md#sym-1428153)

<a id="sym-1428222"></a>

## voro::voronoicell_base::check_relations

Source/Runtime/Experimental/Voronoi/Private/voro++/src/cell.hh, строка 117 · prototype

```
void voro::voronoicell_base::check_relations()
```

[Разбор связанной реализации](symbols-1429.md#sym-1428151)

<a id="sym-1428223"></a>

## voro::voronoicell_base::check_duplicates

Source/Runtime/Experimental/Voronoi/Private/voro++/src/cell.hh, строка 118 · prototype

```
void voro::voronoicell_base::check_duplicates()
```

[Разбор связанной реализации](symbols-1429.md#sym-1428152)

<a id="sym-1428224"></a>

## voro::voronoicell_base::print_edges

Source/Runtime/Experimental/Voronoi/Private/voro++/src/cell.hh, строка 119 · prototype

```
void voro::voronoicell_base::print_edges()
```

[Разбор связанной реализации](symbols-1429.md#sym-1428194)

<a id="sym-1428225"></a>

## voro::voronoicell_base::neighbors

Source/Runtime/Experimental/Voronoi/Private/voro++/src/cell.hh, строка 125 · function

```
void voro::voronoicell_base::neighbors(std::vector<int> & v)
```

Передаёт управление v.clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 125–125

```
125 Вызывает v.clear()
```

<a id="sym-1428226"></a>

## voro::voronoicell_base::print_edges_neighbors

Source/Runtime/Experimental/Voronoi/Private/voro++/src/cell.hh, строка 131 · function

```
void voro::voronoicell_base::print_edges_neighbors(int i)
```

Границы Ctags · строки 131–131

```
131 Пустое тело функции.
```

<a id="sym-1428227"></a>

## voro::voronoicell_base::cycle_up

Source/Runtime/Experimental/Voronoi/Private/voro++/src/cell.hh, строка 137 · function

```
int voro::voronoicell_base::cycle_up(int a,int vertexIndex)
```

AST · строки 137–137

```
137 Возвращает a==nu[vertexIndex]-1?0:a+1
```

<a id="sym-1428228"></a>

## voro::voronoicell_base::cycle_down

Source/Runtime/Experimental/Voronoi/Private/voro++/src/cell.hh, строка 143 · function

```
int voro::voronoicell_base::cycle_down(int a,int vertexIndex)
```

AST · строки 143–143

```
143 Возвращает a==0?nu[vertexIndex]-1:a-1
```

<a id="sym-1428229"></a>

## voro::voronoicell_base::reset_edges

Source/Runtime/Experimental/Voronoi/Private/voro++/src/cell.hh, строка 160 · prototype

```
void voro::voronoicell_base::reset_edges()
```

[Разбор связанной реализации](symbols-1429.md#sym-1428167)

<a id="sym-1428230"></a>

## voro::voronoicell_base::check_memory_for_copy

Source/Runtime/Experimental/Voronoi/Private/voro++/src/cell.hh, строка 162 · prototype

```
void voro::voronoicell_base::check_memory_for_copy(vc_class & vc,voronoicell_base * vb)
```

[Разбор связанной реализации](symbols-1429.md#sym-1428138)

<a id="sym-1428231"></a>

## voro::voronoicell_base::copy

Source/Runtime/Experimental/Voronoi/Private/voro++/src/cell.hh, строка 163 · prototype

```
void voro::voronoicell_base::copy(voronoicell_base * vb)
```

[Разбор связанной реализации](symbols-1429.md#sym-1428139)

<a id="sym-1428232"></a>

## voro::voronoicell_base::add_memory

Source/Runtime/Experimental/Voronoi/Private/voro++/src/cell.hh, строка 190 · prototype

```
void voro::voronoicell_base::add_memory(vc_class & vc,int i,int * stackp2)
```

[Разбор связанной реализации](symbols-1429.md#sym-1428143)

<a id="sym-1428233"></a>

## voro::voronoicell_base::add_memory_vertices

Source/Runtime/Experimental/Voronoi/Private/voro++/src/cell.hh, строка 192 · prototype

```
void voro::voronoicell_base::add_memory_vertices(vc_class & vc)
```

[Разбор связанной реализации](symbols-1429.md#sym-1428144)

<a id="sym-1428234"></a>

## voro::voronoicell_base::add_memory_vorder

Source/Runtime/Experimental/Voronoi/Private/voro++/src/cell.hh, строка 194 · prototype

```
void voro::voronoicell_base::add_memory_vorder(vc_class & vc)
```

[Разбор связанной реализации](symbols-1429.md#sym-1428145)

<a id="sym-1428235"></a>

## voro::voronoicell_base::add_memory_ds

Source/Runtime/Experimental/Voronoi/Private/voro++/src/cell.hh, строка 195 · prototype

```
void voro::voronoicell_base::add_memory_ds(int * & stackp)
```

[Разбор связанной реализации](symbols-1429.md#sym-1428146)

<a id="sym-1428236"></a>

## voro::voronoicell_base::add_memory_ds2

Source/Runtime/Experimental/Voronoi/Private/voro++/src/cell.hh, строка 196 · prototype

```
void voro::voronoicell_base::add_memory_ds2(int * & stackp2)
```

[Разбор связанной реализации](symbols-1429.md#sym-1428147)

<a id="sym-1428237"></a>

## voro::voronoicell_base::collapse_order1

Source/Runtime/Experimental/Voronoi/Private/voro++/src/cell.hh, строка 198 · prototype

```
bool voro::voronoicell_base::collapse_order1(vc_class & vc)
```

[Разбор связанной реализации](symbols-1429.md#sym-1428158)

<a id="sym-1428238"></a>

## voro::voronoicell_base::collapse_order2

Source/Runtime/Experimental/Voronoi/Private/voro++/src/cell.hh, строка 200 · prototype

```
bool voro::voronoicell_base::collapse_order2(vc_class & vc)
```

[Разбор связанной реализации](symbols-1429.md#sym-1428157)

<a id="sym-1428239"></a>

## voro::voronoicell_base::delete_connection

Source/Runtime/Experimental/Voronoi/Private/voro++/src/cell.hh, строка 202 · prototype

```
bool voro::voronoicell_base::delete_connection(vc_class & vc,int j,int k,bool hand)
```

[Разбор связанной реализации](symbols-1429.md#sym-1428159)

<a id="sym-1428240"></a>

## voro::voronoicell_base::search_for_outside_edge

Source/Runtime/Experimental/Voronoi/Private/voro++/src/cell.hh, строка 204 · prototype

```
bool voro::voronoicell_base::search_for_outside_edge(vc_class & vc,int & upRef)
```

[Разбор связанной реализации](symbols-1429.md#sym-1428154)

<a id="sym-1428241"></a>

## voro::voronoicell_base::add_to_stack

Source/Runtime/Experimental/Voronoi/Private/voro++/src/cell.hh, строка 206 · prototype

```
void voro::voronoicell_base::add_to_stack(vc_class & vc,int lp,int * & stackp2)
```

[Разбор связанной реализации](symbols-1429.md#sym-1428155)

<a id="sym-1428242"></a>

## voro::voronoicell_base::plane_intersects_track

Source/Runtime/Experimental/Voronoi/Private/voro++/src/cell.hh, строка 207 · prototype

```
bool voro::voronoicell_base::plane_intersects_track(double x,double y,double z,double rs,double g)
```

[Разбор связанной реализации](symbols-1429.md#sym-1428182)

<a id="sym-1428243"></a>

## voro::voronoicell_base::normals_search

Source/Runtime/Experimental/Voronoi/Private/voro++/src/cell.hh, строка 208 · prototype

```
void voro::voronoicell_base::normals_search(std::vector<double> & v,int i,int j,int k)
```

[Разбор связанной реализации](symbols-1429.md#sym-1428171)

<a id="sym-1428244"></a>

## voro::voronoicell_base::search_edge

Source/Runtime/Experimental/Voronoi/Private/voro++/src/cell.hh, строка 209 · prototype

```
bool voro::voronoicell_base::search_edge(int l,int & m,int & k)
```

[Разбор связанной реализации](symbols-1429.md#sym-1428166)

<a id="sym-1428245"></a>

## voro::voronoicell_base::m_test

Source/Runtime/Experimental/Voronoi/Private/voro++/src/cell.hh, строка 210 · prototype

```
int voro::voronoicell_base::m_test(int n,double & ans)
```

[Разбор связанной реализации](symbols-1429.md#sym-1428168)

<a id="sym-1428246"></a>

## voro::voronoicell_base::check_marginal

Source/Runtime/Experimental/Voronoi/Private/voro++/src/cell.hh, строка 211 · prototype

```
int voro::voronoicell_base::check_marginal(int n,double & ans)
```

[Разбор связанной реализации](symbols-1429.md#sym-1428169)

<a id="sym-1428247"></a>

## voro::voronoicell::operator =

Source/Runtime/Experimental/Voronoi/Private/voro++/src/cell.hh, строка 228 · function

```
void voro::voronoicell::operator =(voronoicell & c)
```

AST · строки 228–231

```
229 Операция — voronoicell_base* vb((voronoicell_base*) &c)
230 Вызывает check_memory_for_copy(*this,vb)
230 Вызывает copy(vb)
```

<a id="sym-1428248"></a>

## voro::voronoicell::nplane

Source/Runtime/Experimental/Voronoi/Private/voro++/src/cell.hh, строка 240 · function

```
bool voro::voronoicell::nplane(double x,double y,double z,double rsq,int p_id)
```

Возвращает результат nplane с аргументами *this,x,y,z,rsq,0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 240–242

```
241 Возвращает nplane(*this,x,y,z,rsq,0)
```

<a id="sym-1428249"></a>

## voro::voronoicell::nplane

Source/Runtime/Experimental/Voronoi/Private/voro++/src/cell.hh, строка 250 · function

```
bool voro::voronoicell::nplane(double x,double y,double z,int p_id)
```

AST · строки 250–253

```
251 Объявляет — double rsq=x*x+y*y+z*z;
252 Возвращает nplane(*this,x,y,z,rsq,0)
```

<a id="sym-1428250"></a>

## voro::voronoicell::plane

Source/Runtime/Experimental/Voronoi/Private/voro++/src/cell.hh, строка 260 · function

```
bool voro::voronoicell::plane(double x,double y,double z,double rsq)
```

Возвращает результат nplane с аргументами *this,x,y,z,rsq,0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 260–262

```
261 Возвращает nplane(*this,x,y,z,rsq,0)
```

<a id="sym-1428251"></a>

## voro::voronoicell::plane

Source/Runtime/Experimental/Voronoi/Private/voro++/src/cell.hh, строка 268 · function

```
bool voro::voronoicell::plane(double x,double y,double z)
```

AST · строки 268–271

```
269 Объявляет — double rsq=x*x+y*y+z*z;
270 Возвращает nplane(*this,x,y,z,rsq,0)
```

<a id="sym-1428252"></a>

## voro::voronoicell::init

Source/Runtime/Experimental/Voronoi/Private/voro++/src/cell.hh, строка 277 · function

```
void voro::voronoicell::init(double xmin,double xmax,double ymin,double ymax,double zmin,double zmax)
```

Передаёт управление init_base с аргументами xmin,xmax,ymin,ymax,zmin,zmax. Сам вызов записан как отдельная инструкция.

AST · строки 277–279

```
278 Вызывает init_base(xmin,xmax,ymin,ymax,zmin,zmax)
```

<a id="sym-1428253"></a>

## voro::voronoicell::init_octahedron

Source/Runtime/Experimental/Voronoi/Private/voro++/src/cell.hh, строка 284 · function

```
void voro::voronoicell::init_octahedron(double l)
```

Передаёт управление init_octahedron_base с аргументами l. Сам вызов записан как отдельная инструкция.

AST · строки 284–286

```
285 Вызывает init_octahedron_base(l)
```

<a id="sym-1428254"></a>

## voro::voronoicell::init_tetrahedron

Source/Runtime/Experimental/Voronoi/Private/voro++/src/cell.hh, строка 293 · function

```
void voro::voronoicell::init_tetrahedron(double x0,double y0,double z0,double x1,double y1,double z1,double x2,double y2,double z2,double x3,double y3,double z3)
```

Передаёт управление init_tetrahedron_base с аргументами x0,y0,z0,x1,y1,z1,x2,y2,z2,x3,y3,z3. Сам вызов записан как отдельная инструкция.

AST · строки 293–295

```
294 Вызывает init_tetrahedron_base(x0,y0,z0,x1,y1,z1,x2,y2,z2,x3,y3,z3)
```

<a id="sym-1428255"></a>

## voro::voronoicell::extractCellInfo

Source/Runtime/Experimental/Voronoi/Private/voro++/src/cell.hh, строка 297 · prototype

```
void voro::voronoicell::extractCellInfo(const FVector & CellPosition,TArray<FVector> & Vertices,TArray<int32> & FaceVertexIndices)
```

[Разбор связанной реализации](symbols-1429.md#sym-1428193)

Комментарий исходника

```
extract cell info in to Unreal arrays
```

<a id="sym-1428256"></a>

## voro::voronoicell::n_allocate

Source/Runtime/Experimental/Voronoi/Private/voro++/src/cell.hh, строка 299 · function

```
void voro::voronoicell::n_allocate(int i,int m)
```

Границы Ctags · строки 299–299

```
299 Пустое тело функции.
```

<a id="sym-1428257"></a>

## voro::voronoicell::n_add_memory_vertices

Source/Runtime/Experimental/Voronoi/Private/voro++/src/cell.hh, строка 300 · function

```
void voro::voronoicell::n_add_memory_vertices(int i)
```

Границы Ctags · строки 300–300

```
300 Пустое тело функции.
```

<a id="sym-1428258"></a>

## voro::voronoicell::n_add_memory_vorder

Source/Runtime/Experimental/Voronoi/Private/voro++/src/cell.hh, строка 301 · function

```
void voro::voronoicell::n_add_memory_vorder(int i)
```

Границы Ctags · строки 301–301

```
301 Пустое тело функции.
```

<a id="sym-1428259"></a>

## voro::voronoicell::n_set_pointer

Source/Runtime/Experimental/Voronoi/Private/voro++/src/cell.hh, строка 302 · function

```
void voro::voronoicell::n_set_pointer(int neIndex,int n)
```

Границы Ctags · строки 302–302

```
302 Пустое тело функции.
```

<a id="sym-1428260"></a>

## voro::voronoicell::n_copy

Source/Runtime/Experimental/Voronoi/Private/voro++/src/cell.hh, строка 303 · function

```
void voro::voronoicell::n_copy(int a,int b,int c,int d)
```

Границы Ctags · строки 303–303

```
303 Пустое тело функции.
```

<a id="sym-1428261"></a>

## voro::voronoicell::n_set

Source/Runtime/Experimental/Voronoi/Private/voro++/src/cell.hh, строка 304 · function

```
void voro::voronoicell::n_set(int a,int b,int c)
```

Границы Ctags · строки 304–304

```
304 Пустое тело функции.
```

<a id="sym-1428262"></a>

## voro::voronoicell::n_set_aux1

Source/Runtime/Experimental/Voronoi/Private/voro++/src/cell.hh, строка 305 · function

```
void voro::voronoicell::n_set_aux1(int k)
```

Границы Ctags · строки 305–305

```
305 Пустое тело функции.
```

<a id="sym-1428263"></a>

## voro::voronoicell::n_copy_aux1

Source/Runtime/Experimental/Voronoi/Private/voro++/src/cell.hh, строка 306 · function

```
void voro::voronoicell::n_copy_aux1(int a,int b)
```

Границы Ctags · строки 306–306

```
306 Пустое тело функции.
```

<a id="sym-1428264"></a>

## voro::voronoicell::n_copy_aux1_shift

Source/Runtime/Experimental/Voronoi/Private/voro++/src/cell.hh, строка 307 · function

```
void voro::voronoicell::n_copy_aux1_shift(int a,int b)
```

Границы Ctags · строки 307–307

```
307 Пустое тело функции.
```

<a id="sym-1428265"></a>

## voro::voronoicell::n_set_aux2_copy

Source/Runtime/Experimental/Voronoi/Private/voro++/src/cell.hh, строка 308 · function

```
void voro::voronoicell::n_set_aux2_copy(int a,int b)
```

Границы Ctags · строки 308–308

```
308 Пустое тело функции.
```

<a id="sym-1428266"></a>

## voro::voronoicell::n_copy_pointer

Source/Runtime/Experimental/Voronoi/Private/voro++/src/cell.hh, строка 309 · function

```
void voro::voronoicell::n_copy_pointer(int a,int b)
```

Границы Ctags · строки 309–309

```
309 Пустое тело функции.
```

<a id="sym-1428267"></a>

## voro::voronoicell::n_set_to_aux1

Source/Runtime/Experimental/Voronoi/Private/voro++/src/cell.hh, строка 310 · function

```
void voro::voronoicell::n_set_to_aux1(int j)
```

Границы Ctags · строки 310–310

```
310 Пустое тело функции.
```

<a id="sym-1428268"></a>

## voro::voronoicell::n_set_to_aux2

Source/Runtime/Experimental/Voronoi/Private/voro++/src/cell.hh, строка 311 · function

```
void voro::voronoicell::n_set_to_aux2(int j)
```

Границы Ctags · строки 311–311

```
311 Пустое тело функции.
```

<a id="sym-1428269"></a>

## voro::voronoicell::n_allocate_aux1

Source/Runtime/Experimental/Voronoi/Private/voro++/src/cell.hh, строка 312 · function

```
void voro::voronoicell::n_allocate_aux1(int i)
```

Границы Ctags · строки 312–312

```
312 Пустое тело функции.
```

<a id="sym-1428270"></a>

## voro::voronoicell::n_switch_to_aux1

Source/Runtime/Experimental/Voronoi/Private/voro++/src/cell.hh, строка 313 · function

```
void voro::voronoicell::n_switch_to_aux1(int i)
```

Границы Ctags · строки 313–313

```
313 Пустое тело функции.
```

<a id="sym-1428271"></a>

## voro::voronoicell::n_copy_to_aux1

Source/Runtime/Experimental/Voronoi/Private/voro++/src/cell.hh, строка 314 · function

```
void voro::voronoicell::n_copy_to_aux1(int i,int m)
```

Границы Ctags · строки 314–314

```
314 Пустое тело функции.
```

<a id="sym-1428272"></a>

## voro::voronoicell::n_set_to_aux1_offset

Source/Runtime/Experimental/Voronoi/Private/voro++/src/cell.hh, строка 315 · function

```
void voro::voronoicell::n_set_to_aux1_offset(int k,int m)
```

Границы Ctags · строки 315–315

```
315 Пустое тело функции.
```

<a id="sym-1428273"></a>

## voro::voronoicell::n_neighbors

Source/Runtime/Experimental/Voronoi/Private/voro++/src/cell.hh, строка 316 · function

```
void voro::voronoicell::n_neighbors(std::vector<int> & v)
```

Передаёт управление v.clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 316–316

```
316 Вызывает v.clear()
```

<a id="sym-1428274"></a>

## voro::voronoicell_neighbor::voronoicell_neighbor

Source/Runtime/Experimental/Voronoi/Private/voro++/src/cell.hh, строка 342 · prototype

```
voro::voronoicell_neighbor::voronoicell_neighbor()
```

[Разбор связанной реализации](symbols-1429.md#sym-1428188)

<a id="sym-1428275"></a>

## voro::voronoicell_neighbor::~voronoicell_neighbor

Source/Runtime/Experimental/Voronoi/Private/voro++/src/cell.hh, строка 343 · prototype

```
voro::voronoicell_neighbor::~voronoicell_neighbor()
```

[Разбор связанной реализации](symbols-1429.md#sym-1428189)

<a id="sym-1428276"></a>

## voro::voronoicell_neighbor::operator =

Source/Runtime/Experimental/Voronoi/Private/voro++/src/cell.hh, строка 344 · prototype

```
void voro::voronoicell_neighbor::operator =(voronoicell & c)
```

[Разбор связанной реализации](symbols-1429.md#sym-1428140)

<a id="sym-1428277"></a>

## voro::voronoicell_neighbor::operator =

Source/Runtime/Experimental/Voronoi/Private/voro++/src/cell.hh, строка 345 · prototype

```
void voro::voronoicell_neighbor::operator =(voronoicell_neighbor & c)
```

[Разбор связанной реализации](symbols-1429.md#sym-1428141)

<a id="sym-1428278"></a>

## voro::voronoicell_neighbor::nplane

Source/Runtime/Experimental/Voronoi/Private/voro++/src/cell.hh, строка 354 · function

```
bool voro::voronoicell_neighbor::nplane(double x,double y,double z,double rsq,int p_id)
```

Возвращает результат nplane с аргументами *this,x,y,z,rsq,p_id. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 354–356

```
355 Возвращает nplane(*this,x,y,z,rsq,p_id)
```

<a id="sym-1428279"></a>

## voro::voronoicell_neighbor::nplane

Source/Runtime/Experimental/Voronoi/Private/voro++/src/cell.hh, строка 364 · function

```
bool voro::voronoicell_neighbor::nplane(double x,double y,double z,int p_id)
```

AST · строки 364–367

```
365 Объявляет — double rsq=x*x+y*y+z*z;
366 Возвращает nplane(*this,x,y,z,rsq,p_id)
```

<a id="sym-1428280"></a>

## voro::voronoicell_neighbor::plane

Source/Runtime/Experimental/Voronoi/Private/voro++/src/cell.hh, строка 375 · function

```
bool voro::voronoicell_neighbor::plane(double x,double y,double z,double rsq)
```

Возвращает результат nplane с аргументами *this,x,y,z,rsq,0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 375–377

```
376 Возвращает nplane(*this,x,y,z,rsq,0)
```

<a id="sym-1428281"></a>

## voro::voronoicell_neighbor::plane

Source/Runtime/Experimental/Voronoi/Private/voro++/src/cell.hh, строка 386 · function

```
bool voro::voronoicell_neighbor::plane(double x,double y,double z)
```

AST · строки 386–389

```
387 Объявляет — double rsq=x*x+y*y+z*z;
388 Возвращает nplane(*this,x,y,z,rsq,0)
```

<a id="sym-1428282"></a>

## voro::voronoicell_neighbor::init

Source/Runtime/Experimental/Voronoi/Private/voro++/src/cell.hh, строка 390 · prototype

```
void voro::voronoicell_neighbor::init(double xmin,double xmax,double ymin,double ymax,double zmin,double zmax)
```

[Разбор связанной реализации](symbols-1429.md#sym-1428184)

<a id="sym-1428283"></a>

## voro::voronoicell_neighbor::init_octahedron

Source/Runtime/Experimental/Voronoi/Private/voro++/src/cell.hh, строка 391 · prototype

```
void voro::voronoicell_neighbor::init_octahedron(double l)
```

[Разбор связанной реализации](symbols-1429.md#sym-1428185)

<a id="sym-1428284"></a>

## voro::voronoicell_neighbor::init_tetrahedron

Source/Runtime/Experimental/Voronoi/Private/voro++/src/cell.hh, строка 392 · prototype

```
void voro::voronoicell_neighbor::init_tetrahedron(double x0,double y0,double z0,double x1,double y1,double z1,double x2,double y2,double z2,double x3,double y3,double z3)
```

[Разбор связанной реализации](symbols-1429.md#sym-1428186)

<a id="sym-1428285"></a>

## voro::voronoicell_neighbor::check_facets

Source/Runtime/Experimental/Voronoi/Private/voro++/src/cell.hh, строка 393 · prototype

```
void voro::voronoicell_neighbor::check_facets()
```

[Разбор связанной реализации](symbols-1429.md#sym-1428187)

<a id="sym-1428286"></a>

## voro::voronoicell_neighbor::neighbors

Source/Runtime/Experimental/Voronoi/Private/voro++/src/cell.hh, строка 394 · prototype

```
void voro::voronoicell_neighbor::neighbors(std::vector<int> & v)
```

[Разбор связанной реализации](symbols-1429.md#sym-1428190)

<a id="sym-1428287"></a>

## voro::voronoicell_neighbor::neighborsTArray

Source/Runtime/Experimental/Voronoi/Private/voro++/src/cell.hh, строка 395 · prototype

```
void voro::voronoicell_neighbor::neighborsTArray(TArray<int> & nbrs,bool excludeBounds)
```

[Разбор связанной реализации](symbols-1429.md#sym-1428191)

<a id="sym-1428288"></a>

## voro::voronoicell_neighbor::extractCellInfo

Source/Runtime/Experimental/Voronoi/Private/voro++/src/cell.hh, строка 396 · prototype

```
void voro::voronoicell_neighbor::extractCellInfo(const FVector & CellPosition,TArray<FVector> & Vertices,TArray<int32> & FaceVertexIndices,TArray<int32> & Nbrs,TArray<FVector> & Normals)
```

[Разбор связанной реализации](symbols-1429.md#sym-1428192)

<a id="sym-1428289"></a>

## voro::voronoicell_neighbor::print_edges_neighbors

Source/Runtime/Experimental/Voronoi/Private/voro++/src/cell.hh, строка 397 · prototype

```
void voro::voronoicell_neighbor::print_edges_neighbors(int i)
```

[Разбор связанной реализации](symbols-1429.md#sym-1428195)

<a id="sym-1428290"></a>

## voro::voronoicell_neighbor::n_allocate

Source/Runtime/Experimental/Voronoi/Private/voro++/src/cell.hh, строка 401 · function

```
void voro::voronoicell_neighbor::n_allocate(int i,int m)
```

AST · строки 401–401

```
401 Записывает в mne[i] значение new int[m*i]
```

<a id="sym-1428291"></a>

## voro::voronoicell_neighbor::n_add_memory_vertices

Source/Runtime/Experimental/Voronoi/Private/voro++/src/cell.hh, строка 402 · function

```
void voro::voronoicell_neighbor::n_add_memory_vertices(int i)
```

AST с фрагментами · строки 402–407

```
403 Объявляет — int **pp=new int*[i]; check(current_vertices <= i);
405 Цикл — for(int j=0;j<current_vertices;j++)
405   Записывает в pp[j] значение ne[j]
406 Операция — delete [] ne
406 Записывает в ne значение pp
```

<a id="sym-1428292"></a>

## voro::voronoicell_neighbor::n_add_memory_vorder

Source/Runtime/Experimental/Voronoi/Private/voro++/src/cell.hh, строка 408 · function

```
void voro::voronoicell_neighbor::n_add_memory_vorder(int i)
```

AST с фрагментами · строки 408–413

```
409 Объявляет — int **p2=new int*[i]; check(current_vertex_order <= i);
411 Цикл — for(int j=0;j<current_vertex_order;j++)
411   Записывает в p2[j] значение mne[j]
412 Операция — delete [] mne
412 Записывает в mne значение p2
```

<a id="sym-1428293"></a>

## voro::voronoicell_neighbor::n_set_pointer

Source/Runtime/Experimental/Voronoi/Private/voro++/src/cell.hh, строка 414 · function

```
void voro::voronoicell_neighbor::n_set_pointer(int neIndex,int n)
```

AST · строки 414–416

```
415 Записывает в ne[neIndex] значение mne[n]+n*mec[n]
```

<a id="sym-1428294"></a>

## voro::voronoicell_neighbor::n_copy

Source/Runtime/Experimental/Voronoi/Private/voro++/src/cell.hh, строка 417 · function

```
void voro::voronoicell_neighbor::n_copy(int a,int b,int c,int d)
```

AST · строки 417–417

```
417 Записывает в ne[a][b] значение ne[c][d]
```

<a id="sym-1428295"></a>

## voro::voronoicell_neighbor::n_set

Source/Runtime/Experimental/Voronoi/Private/voro++/src/cell.hh, строка 418 · function

```
void voro::voronoicell_neighbor::n_set(int a,int b,int c)
```

AST · строки 418–418

```
418 Записывает в ne[a][b] значение c
```

<a id="sym-1428296"></a>

## voro::voronoicell_neighbor::n_set_aux1

Source/Runtime/Experimental/Voronoi/Private/voro++/src/cell.hh, строка 419 · function

```
void voro::voronoicell_neighbor::n_set_aux1(int k)
```

AST · строки 419–419

```
419 Записывает в paux1 значение mne[k]+k*mec[k]
```

<a id="sym-1428297"></a>

## voro::voronoicell_neighbor::n_copy_aux1

Source/Runtime/Experimental/Voronoi/Private/voro++/src/cell.hh, строка 420 · function

```
void voro::voronoicell_neighbor::n_copy_aux1(int a,int b)
```

AST · строки 420–420

```
420 Записывает в paux1[b] значение ne[a][b]
```

<a id="sym-1428298"></a>

## voro::voronoicell_neighbor::n_copy_aux1_shift

Source/Runtime/Experimental/Voronoi/Private/voro++/src/cell.hh, строка 421 · function

```
void voro::voronoicell_neighbor::n_copy_aux1_shift(int a,int b)
```

AST · строки 421–421

```
421 Записывает в paux1[b] значение ne[a][b+1]
```

<a id="sym-1428299"></a>

## voro::voronoicell_neighbor::n_set_aux2_copy

Source/Runtime/Experimental/Voronoi/Private/voro++/src/cell.hh, строка 422 · function

```
void voro::voronoicell_neighbor::n_set_aux2_copy(int a,int b)
```

AST · строки 422–425

```
423 Записывает в paux2 значение mne[b]+b*mec[b]
424 Цикл — for(int i=0;i<b;i++)
424   Записывает в ne[a][i] значение paux2[i]
```

<a id="sym-1428300"></a>

## voro::voronoicell_neighbor::n_copy_pointer

Source/Runtime/Experimental/Voronoi/Private/voro++/src/cell.hh, строка 426 · function

```
void voro::voronoicell_neighbor::n_copy_pointer(int a,int b)
```

AST · строки 426–426

```
426 Записывает в ne[a] значение ne[b]
```

<a id="sym-1428301"></a>

## voro::voronoicell_neighbor::n_set_to_aux1

Source/Runtime/Experimental/Voronoi/Private/voro++/src/cell.hh, строка 427 · function

```
void voro::voronoicell_neighbor::n_set_to_aux1(int j)
```

AST · строки 427–427

```
427 Записывает в ne[j] значение paux1
```

<a id="sym-1428302"></a>

## voro::voronoicell_neighbor::n_set_to_aux2

Source/Runtime/Experimental/Voronoi/Private/voro++/src/cell.hh, строка 428 · function

```
void voro::voronoicell_neighbor::n_set_to_aux2(int j)
```

AST · строки 428–428

```
428 Записывает в ne[j] значение paux2
```

<a id="sym-1428303"></a>

## voro::voronoicell_neighbor::n_allocate_aux1

Source/Runtime/Experimental/Voronoi/Private/voro++/src/cell.hh, строка 429 · function

```
void voro::voronoicell_neighbor::n_allocate_aux1(int i)
```

AST · строки 429–429

```
429 Записывает в paux1 значение new int[i*mem[i]]
```

<a id="sym-1428304"></a>

## voro::voronoicell_neighbor::n_switch_to_aux1

Source/Runtime/Experimental/Voronoi/Private/voro++/src/cell.hh, строка 430 · function

```
void voro::voronoicell_neighbor::n_switch_to_aux1(int i)
```

AST · строки 430–430

```
430 Операция — delete [] mne[i]
430 Записывает в mne[i] значение paux1
```

<a id="sym-1428305"></a>

## voro::voronoicell_neighbor::n_copy_to_aux1

Source/Runtime/Experimental/Voronoi/Private/voro++/src/cell.hh, строка 431 · function

```
void voro::voronoicell_neighbor::n_copy_to_aux1(int i,int m)
```

AST · строки 431–431

```
431 Записывает в paux1[m] значение mne[i][m]
```

<a id="sym-1428306"></a>

## voro::voronoicell_neighbor::n_set_to_aux1_offset

Source/Runtime/Experimental/Voronoi/Private/voro++/src/cell.hh, строка 432 · function

```
void voro::voronoicell_neighbor::n_set_to_aux1_offset(int k,int m)
```

AST · строки 432–432

```
432 Записывает в ne[k] значение paux1+m
```

<a id="sym-1428307"></a>

## voro::voro_fatal_error

Source/Runtime/Experimental/Voronoi/Private/voro++/src/common.hh, строка 31 · function

```
void voro::voro_fatal_error(const char * p,int status)
```

AST · строки 31–33

```
32 Вызывает checkf(false, TEXT("voro++ failure: %s (status code: %d)"), ANSI_TO_TCHAR(p), status)
```

<a id="sym-1428308"></a>

## voro::container_base::container_base

Source/Runtime/Experimental/Voronoi/Private/voro++/src/container.cc, строка 33 · function

```
voro::container_base::container_base(double ax_,double bx_,double ay_,double by_,double az_,double bz_,int nx_,int ny_,int nz_,bool xperiodic_,bool yperiodic_,bool zperiodic_,int init_mem,int ps_)
```

AST · строки 33–44

```
35 Инициализирует — : voro_base(nx_,ny_,nz_,(bx_-ax_)/nx_,(by_-ay_)/ny_,(bz_-az_)/nz_), ax(ax_), bx(bx_), ay(ay_), by(by_), az(az_), bz(bz_), xperiodic(xperiodic_), yperiodic(yperiodic_), zperiodic(zperiodic_), id(new int*[nxyz]), p(new double*[nxyz]), co(new int[nxyz]), mem(new int[nxyz]), ps(ps_)
39 Объявляет — int l;
40 Цикл — for(l=0;l<nxyz;l++)
40   Записывает в co[l] значение 0
41 Цикл — for(l=0;l<nxyz;l++)
41   Записывает в mem[l] значение init_mem
42 Цикл — for(l=0;l<nxyz;l++)
42   Записывает в id[l] значение new int[init_mem]
43 Цикл — for(l=0;l<nxyz;l++)
43   Записывает в p[l] значение new double[ps*init_mem]
```

<a id="sym-1428309"></a>

## voro::container_base::~container_base

Source/Runtime/Experimental/Voronoi/Private/voro++/src/container.cc, строка 47 · function

```
voro::container_base::~container_base()
```

AST · строки 47–61

```
48 Объявляет — int l;
49 Если (p)
51   Цикл — for (l = 0; l < nxyz; l++)
51     Операция — delete[] p[l]
52   Операция — delete[] p
54 Если (id)
56   Цикл — for (l = 0; l < nxyz; l++)
56     Операция — delete[] id[l]
57   Операция — delete[] id
59 Операция — delete [] co
60 Операция — delete [] mem
```

<a id="sym-1428310"></a>

## voro::container::make_compute

Source/Runtime/Experimental/Voronoi/Private/voro++/src/container.cc, строка 63 · function

```
voro_compute<container> voro::container::make_compute() const
```

AST · строки 63–66

```
65 Возвращает voro_compute<container>((container&)*this, xperiodic ? 2 * nx + 1 : nx, yperiodic ? 2 * ny + 1 : ny, zperiodic ? 2 * nz + 1 : nz)
```

<a id="sym-1428311"></a>

## voro::container_poly::make_compute

Source/Runtime/Experimental/Voronoi/Private/voro++/src/container.cc, строка 69 · function

```
voro_compute<container_poly> voro::container_poly::make_compute() const
```

AST · строки 69–72

```
71 Возвращает voro_compute<container_poly>((container_poly&)*this, xperiodic ? 2 * nx + 1 : nx, yperiodic ? 2 * ny + 1 : ny, zperiodic ? 2 * nz + 1 : nz)
```

<a id="sym-1428312"></a>

## voro::container::container

Source/Runtime/Experimental/Voronoi/Private/voro++/src/container.cc, строка 84 · function

```
voro::container::container(double ax_,double bx_,double ay_,double by_,double az_,double bz_,int nx_,int ny_,int nz_,bool xperiodic_,bool yperiodic_,bool zperiodic_,int init_mem)
```

AST · строки 84–86

```
86 Инициализирует — : container_base(ax_,bx_,ay_,by_,az_,bz_,nx_,ny_,nz_,xperiodic_,yperiodic_,zperiodic_,init_mem,3)
86 Пустое тело функции.
```

<a id="sym-1428313"></a>

## voro::container_poly::container_poly

Source/Runtime/Experimental/Voronoi/Private/voro++/src/container.cc, строка 98 · function

```
voro::container_poly::container_poly(double ax_,double bx_,double ay_,double by_,double az_,double bz_,int nx_,int ny_,int nz_,bool xperiodic_,bool yperiodic_,bool zperiodic_,int init_mem)
```

AST · строки 98–100

```
100 Инициализирует — : container_base(ax_,bx_,ay_,by_,az_,bz_,nx_,ny_,nz_,xperiodic_,yperiodic_,zperiodic_,init_mem,4)
100 Записывает в ppr значение p
```

<a id="sym-1428314"></a>

## voro::container::put

Source/Runtime/Experimental/Voronoi/Private/voro++/src/container.cc, строка 105 · function

```
void voro::container::put(int n,double x,double y,double z)
```

AST · строки 105–112

```
106 Объявляет — int ijk;
107 Если (put_locate_block(ijk,x,y,z))
108   Записывает в id[ijk][co[ijk]] значение n
109   Объявляет — double *pp=p[ijk]+3*co[ijk]++;
110   Записывает в *(pp++) значение x
110   Записывает в *(pp++) значение y
110   Записывает в *pp значение z
```

<a id="sym-1428315"></a>

## voro::container_poly::put

Source/Runtime/Experimental/Voronoi/Private/voro++/src/container.cc, строка 118 · function

```
void voro::container_poly::put(int n,double x,double y,double z,double r)
```

AST · строки 118–126

```
119 Объявляет — int ijk;
120 Если (put_locate_block(ijk,x,y,z))
121   Записывает в id[ijk][co[ijk]] значение n
122   Объявляет — double *pp=p[ijk]+4*co[ijk]++;
123   Записывает в *(pp++) значение x
123   Записывает в *(pp++) значение y
123   Записывает в *(pp++) значение z
123   Записывает в *pp значение r
124   Если (max_radius<r)
124     Записывает в max_radius значение r
```

<a id="sym-1428316"></a>

## voro::container::put

Source/Runtime/Experimental/Voronoi/Private/voro++/src/container.cc, строка 133 · function

```
void voro::container::put(particle_order & vo,int n,double x,double y,double z)
```

AST · строки 133–141

```
134 Объявляет — int ijk;
135 Если (put_locate_block(ijk,x,y,z))
136   Записывает в id[ijk][co[ijk]] значение n
137   Вызывает vo.add(ijk,co[ijk])
138   Объявляет — double *pp=p[ijk]+3*co[ijk]++;
139   Записывает в *(pp++) значение x
139   Записывает в *(pp++) значение y
139   Записывает в *pp значение z
```

<a id="sym-1428317"></a>

## voro::container_poly::put

Source/Runtime/Experimental/Voronoi/Private/voro++/src/container.cc, строка 149 · function

```
void voro::container_poly::put(particle_order & vo,int n,double x,double y,double z,double r)
```

AST · строки 149–158

```
150 Объявляет — int ijk;
151 Если (put_locate_block(ijk,x,y,z))
152   Записывает в id[ijk][co[ijk]] значение n
153   Вызывает vo.add(ijk,co[ijk])
154   Объявляет — double *pp=p[ijk]+4*co[ijk]++;
155   Записывает в *(pp++) значение x
155   Записывает в *(pp++) значение y
155   Записывает в *(pp++) значение z
155   Записывает в *pp значение r
156   Если (max_radius<r)
156     Записывает в max_radius значение r
```

<a id="sym-1428318"></a>

## voro::container_base::put_locate_block

Source/Runtime/Experimental/Voronoi/Private/voro++/src/container.cc, строка 169 · function

```
bool voro::container_base::put_locate_block(int & ijk,double & x,double & y,double & z)
```

AST · строки 169–178

```
170 Если (put_remap(ijk,x,y,z))
171   Если (co[ijk]==mem[ijk])
171     Вызывает add_particle_memory(ijk)
172   Возвращает true
174 Ветка препроцессора — #if VOROPP_REPORT_OUT_OF_BOUNDS ==1
175   Вызывает fprintf(stderr,"Out of bounds: (x,y,z)=(%g,%g,%g)\n",x,y,z)
177 Возвращает false
```

<a id="sym-1428319"></a>

## voro::container_base::put_remap

Source/Runtime/Experimental/Voronoi/Private/voro++/src/container.cc, строка 189 · function

```
bool voro::container_base::put_remap(int & ijk,double & x,double & y,double & z) const
```

AST · строки 189–206

```
190 Объявляет — int l;
192 Записывает в ijk значение step_int((x-ax)*xsp)
193 Если (xperiodic)
193   Записывает в l значение step_mod(ijk,nx)
193   Обновляет x операцией += с boxx*(l-ijk)
193   Записывает в ijk значение l
194 Иначе
194   Если (ijk<0||ijk>=nx)
194     Возвращает false
196 Объявляет — int j=step_int((y-ay)*ysp);
197 Если (yperiodic)
197   Записывает в l значение step_mod(j,ny)
197   Обновляет y операцией += с boxy*(l-j)
197   Записывает в j значение l
198 Иначе
198   Если (j<0||j>=ny)
198     Возвращает false
200 Объявляет — int k=step_int((z-az)*zsp);
201 Если (zperiodic)
201   Записывает в l значение step_mod(k,nz)
201   Обновляет z операцией += с boxz*(l-k)
201   Записывает в k значение l
202 Иначе
202   Если (k<0||k>=nz)
202     Возвращает false
204 Обновляет ijk операцией += с nx*j+nxy*k
205 Возвращает true
```

<a id="sym-1428320"></a>

## voro::container_base::remap

Source/Runtime/Experimental/Voronoi/Private/voro++/src/container.cc, строка 218 · function

```
bool voro::container_base::remap(int & ai,int & aj,int & ak,int & ci,int & cj,int & ck,double & x,double & y,double & z,int & ijk) const
```

AST · строки 218–239

```
219 Записывает в ci значение step_int((x-ax)*xsp)
220 Если (ci<0||ci>=nx)
221   Если (xperiodic)
221     Записывает в ai значение step_div(ci,nx)
221     Обновляет x операцией -= с ai*(bx-ax)
221     Обновляет ci операцией -= с ai*nx
222   Иначе
222     Возвращает false
223 Иначе
223   Записывает в ai значение 0
225 Записывает в cj значение step_int((y-ay)*ysp)
226 Если (cj<0||cj>=ny)
227   Если (yperiodic)
227     Записывает в aj значение step_div(cj,ny)
227     Обновляет y операцией -= с aj*(by-ay)
227     Обновляет cj операцией -= с aj*ny
228   Иначе
228     Возвращает false
229 Иначе
229   Записывает в aj значение 0
231 Записывает в ck значение step_int((z-az)*zsp)
232 Если (ck<0||ck>=nz)
233   Если (zperiodic)
233     Записывает в ak значение step_div(ck,nz)
233     Обновляет z операцией -= с ak*(bz-az)
233     Обновляет ck операцией -= с ak*nz
234   Иначе
234     Возвращает false
235 Иначе
235   Записывает в ak значение 0
237 Записывает в ijk значение ci+nx*cj+nxy*ck
238 Возвращает true
```

<a id="sym-1428321"></a>

## voro::container::find_voronoi_cell

Source/Runtime/Experimental/Voronoi/Private/voro++/src/container.cc, строка 252 · function

```
bool voro::container::find_voronoi_cell(double x,double y,double z,double & rx,double & ry,double & rz,int & pid,voro_compute<container> & vc) const
```

AST · строки 252–278

```
253 Объявляет — int ai,aj,ak,ci,cj,ck,ijk;
254 Объявляет — particle_record w;
255 Объявляет — double mrs;
259 Если (!remap(ai,aj,ak,ci,cj,ck,x,y,z,ijk))
259   Возвращает false
260 Вызывает vc.find_voronoi_cell(x,y,z,ci,cj,ck,ijk,w,mrs)
262 Если (w.ijk!=-1)
266   Если (xperiodic)
266     Обновляет ci операцией += с w.di
266     Если (ci<0||ci>=nx)
266       Обновляет ai операцией += с step_div(ci,nx)
267   Если (yperiodic)
267     Обновляет cj операцией += с w.dj
267     Если (cj<0||cj>=ny)
267       Обновляет aj операцией += с step_div(cj,ny)
268   Если (zperiodic)
268     Обновляет ck операцией += с w.dk
268     Если (ck<0||ck>=nz)
268       Обновляет ak операцией += с step_div(ck,nz)
269   Записывает в rx значение p[w.ijk][3*w.l]+ai*(bx-ax)
270   Записывает в ry значение p[w.ijk][3*w.l+1]+aj*(by-ay)
271   Записывает в rz значение p[w.ijk][3*w.l+2]+ak*(bz-az)
272   Записывает в pid значение id[w.ijk][w.l]
273   Возвращает true
277 Возвращает false
```

<a id="sym-1428322"></a>

## voro::container_poly::find_voronoi_cell

Source/Runtime/Experimental/Voronoi/Private/voro++/src/container.cc, строка 290 · function

```
bool voro::container_poly::find_voronoi_cell(double x,double y,double z,double & rx,double & ry,double & rz,int & pid,voro_compute<container> & vc) const
```

AST · строки 290–316

```
291 Объявляет — int ai,aj,ak,ci,cj,ck,ijk;
292 Объявляет — particle_record w;
293 Объявляет — double mrs;
297 Если (!remap(ai,aj,ak,ci,cj,ck,x,y,z,ijk))
297   Возвращает false
298 Вызывает vc.find_voronoi_cell(x,y,z,ci,cj,ck,ijk,w,mrs)
300 Если (w.ijk!=-1)
304   Если (xperiodic)
304     Обновляет ci операцией += с w.di
304     Если (ci<0||ci>=nx)
304       Обновляет ai операцией += с step_div(ci,nx)
305   Если (yperiodic)
305     Обновляет cj операцией += с w.dj
305     Если (cj<0||cj>=ny)
305       Обновляет aj операцией += с step_div(cj,ny)
306   Если (zperiodic)
306     Обновляет ck операцией += с w.dk
306     Если (ck<0||ck>=nz)
306       Обновляет ak операцией += с step_div(ck,nz)
307   Записывает в rx значение p[w.ijk][4*w.l]+ai*(bx-ax)
308   Записывает в ry значение p[w.ijk][4*w.l+1]+aj*(by-ay)
309   Записывает в rz значение p[w.ijk][4*w.l+2]+ak*(bz-az)
310   Записывает в pid значение id[w.ijk][w.l]
311   Возвращает true
315 Возвращает false
```

<a id="sym-1428323"></a>

## voro::container_base::add_particle_memory

Source/Runtime/Experimental/Voronoi/Private/voro++/src/container.cc, строка 320 · function

```
void voro::container_base::add_particle_memory(int i)
```

AST · строки 320–341

```
321 Объявляет — int l,nmem=mem[i]<<1;
325 Если (nmem>max_particle_memory)
326   Вызывает voro_fatal_error("Absolute maximum memory allocation exceeded",VOROPP_MEMORY_ERROR)
327 Ветка препроцессора — #if VOROPP_VERBOSE >=3
328   Вызывает fprintf(stderr,"Particle memory in region %d scaled up to %d\n",i,nmem)
332 Объявляет — int *idp=new int[nmem];
333 Цикл — for(l=0;l<co[i];l++)
333   Записывает в idp[l] значение id[i][l]
334 Объявляет — double *pp=new double[ps*nmem];
335 Цикл — for(l=0;l<ps*co[i];l++)
335   Записывает в pp[l] значение p[i][l]
338 Записывает в mem[i] значение nmem
339 Операция — delete [] id[i]
339 Записывает в id[i] значение idp
340 Операция — delete [] p[i]
340 Записывает в p[i] значение pp
```

<a id="sym-1428324"></a>

## voro::container_base::region_count

Source/Runtime/Experimental/Voronoi/Private/voro++/src/container.cc, строка 345 · function

```
void voro::container_base::region_count() const
```

AST · строки 345–349

```
346 Объявляет — int i,j,k,*cop=co;
347 Цикл — for(k=0;k<nz;k++)
347   Цикл — for(j=0;j<ny;j++)
347     Цикл — for(i=0;i<nx;i++)
348       Вызывает printf("Region (%d,%d,%d): %d particles\n",i,j,k,*(cop++))
```

<a id="sym-1428325"></a>

## voro::container::clear

Source/Runtime/Experimental/Voronoi/Private/voro++/src/container.cc, строка 352 · function

```
void voro::container::clear()
```

AST · строки 352–354

```
353 Цикл — for(int *cop=co;cop<co+nxyz;cop++)
353   Записывает в *cop значение 0
```

<a id="sym-1428326"></a>

## voro::container_poly::clear

Source/Runtime/Experimental/Voronoi/Private/voro++/src/container.cc, строка 358 · function

```
void voro::container_poly::clear()
```

AST · строки 358–361

```
359 Цикл — for(int *cop=co;cop<co+nxyz;cop++)
359   Записывает в *cop значение 0
360 Записывает в max_radius значение 0
```

<a id="sym-1428327"></a>

## voro::container::compute_all_cells

Source/Runtime/Experimental/Voronoi/Private/voro++/src/container.cc, строка 367 · function

```
void voro::container::compute_all_cells(voro_compute<container> & vc)
```

AST · строки 367–372

```
368 Объявляет — voronoicell c;
369 Объявляет — c_loop_all vl(*this);
370 Если (vl.start())
370   Тело цикла — do
370     Вызывает compute_cell(c,vl,vc)
370   Условие продолжения — (vl.inc())
```

<a id="sym-1428328"></a>

## voro::container_poly::compute_all_cells

Source/Runtime/Experimental/Voronoi/Private/voro++/src/container.cc, строка 378 · function

```
void voro::container_poly::compute_all_cells(voro_compute<container> & vc)
```

AST · строки 378–382

```
379 Объявляет — voronoicell c;
380 Объявляет — c_loop_all vl(*this);
381 Если (vl.start())
381   Тело цикла — do
381     Вызывает compute_cell(c,vl,vc)
381   Условие продолжения — (vl.inc())
```

<a id="sym-1428329"></a>

## voro::container::sum_cell_volumes

Source/Runtime/Experimental/Voronoi/Private/voro++/src/container.cc, строка 388 · function

```
double voro::container::sum_cell_volumes(voro_compute<container> & vc)
```

AST · строки 388–394

```
389 Объявляет — voronoicell c;
390 Объявляет — double vol=0;
391 Объявляет — c_loop_all vl(*this);
392 Если (vl.start())
392   Тело цикла — do
392     Если (compute_cell(c,vl,vc))
392       Обновляет vol операцией += с c.volume()
392   Условие продолжения — (vl.inc())
393 Возвращает vol
```

<a id="sym-1428330"></a>

## voro::container_poly::sum_cell_volumes

Source/Runtime/Experimental/Voronoi/Private/voro++/src/container.cc, строка 400 · function

```
double voro::container_poly::sum_cell_volumes(voro_compute<container> & vc)
```

AST · строки 400–406

```
401 Объявляет — voronoicell c;
402 Объявляет — double vol=0;
403 Объявляет — c_loop_all vl(*this);
404 Если (vl.start())
404   Тело цикла — do
404     Если (compute_cell(c,vl,vc))
404       Обновляет vol операцией += с c.volume()
404   Условие продолжения — (vl.inc())
405 Возвращает vol
```

<a id="sym-1428331"></a>

## voro::container_base::point_inside

Source/Runtime/Experimental/Voronoi/Private/voro++/src/container.cc, строка 413 · function

```
bool voro::container_base::point_inside(double x,double y,double z) const
```

AST · строки 413–416

```
414 Если (x<ax||x>bx||y<ay||y>by||z<az||z>bz)
414   Возвращает false
415 Возвращает point_inside_walls(x,y,z)
```

<a id="sym-1428332"></a>

## voro::wall_list::wall_list

Source/Runtime/Experimental/Voronoi/Private/voro++/src/container.cc, строка 419 · function

```
voro::wall_list::wall_list()
```

AST · строки 419–420

```
419 Инициализирует — : walls(new wall*[init_wall_size]), wep(walls), wel(walls+init_wall_size), current_wall_size(init_wall_size)
420 Пустое тело функции.
```

<a id="sym-1428333"></a>

## voro::wall_list::~wall_list

Source/Runtime/Experimental/Voronoi/Private/voro++/src/container.cc, строка 424 · function

```
voro::wall_list::~wall_list()
```

AST · строки 424–426

```
425 Операция — delete [] walls
```

<a id="sym-1428334"></a>

## voro::wall_list::add_wall

Source/Runtime/Experimental/Voronoi/Private/voro++/src/container.cc, строка 430 · function

```
void voro::wall_list::add_wall(wall_list & wl)
```

AST · строки 430–432

```
431 Цикл — for(wall **wp=wl.walls;wp<wl.wep;wp++)
431   Вызывает add_wall(*wp)
```

<a id="sym-1428335"></a>

## voro::wall_list::deallocate

Source/Runtime/Experimental/Voronoi/Private/voro++/src/container.cc, строка 435 · function

```
void voro::wall_list::deallocate()
```

AST · строки 435–437

```
436 Цикл — for(wall **wp=walls;wp<wep;wp++)
436   Операция — delete *wp
```

<a id="sym-1428336"></a>

## voro::wall_list::increase_wall_memory

Source/Runtime/Experimental/Voronoi/Private/voro++/src/container.cc, строка 440 · function

```
void voro::wall_list::increase_wall_memory()
```

AST с фрагментами · строки 440–448

```
441 Обновляет current_wall_size операцией <<= с 1
442 Если (current_wall_size>max_wall_size)
443   Вызывает voro_fatal_error("Wall memory allocation exceeded absolute maximum",VOROPP_MEMORY_ERROR)
444 Объявляет — wall **nwalls=new wall*[current_wall_size],**nwp=nwalls,**wp=walls;
445 Цикл с условием — while(wp<wep)
445   Записывает в *(nwp++) значение *(wp++)
446 Операция — delete [] walls
447 Записывает в walls значение nwalls
447 Записывает в wel значение walls+current_wall_size
447 Записывает в wep значение nwp
```

<a id="sym-1428337"></a>

## voro::wall::~wall

Source/Runtime/Experimental/Voronoi/Private/voro++/src/container.hh, строка 36 · function

```
voro::wall::~wall()
```

AST · строки 36–36

```
36 Пустое тело функции.
```

<a id="sym-1428338"></a>

## voro::wall::point_inside

Source/Runtime/Experimental/Voronoi/Private/voro++/src/container.hh, строка 39 · prototype

```
bool voro::wall::point_inside(double x,double y,double z) const
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1428339"></a>

## voro::wall::cut_cell

Source/Runtime/Experimental/Voronoi/Private/voro++/src/container.hh, строка 42 · prototype

```
bool voro::wall::cut_cell(voronoicell & c,double x,double y,double z) const
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1428340"></a>

## voro::wall::cut_cell

Source/Runtime/Experimental/Voronoi/Private/voro++/src/container.hh, строка 45 · prototype

```
bool voro::wall::cut_cell(voronoicell_neighbor & c,double x,double y,double z) const
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1428341"></a>

## voro::wall_list::wall_list

Source/Runtime/Experimental/Voronoi/Private/voro++/src/container.hh, строка 62 · prototype

```
voro::wall_list::wall_list()
```

[Разбор связанной реализации](symbols-1429.md#sym-1428332)

<a id="sym-1428342"></a>

## voro::wall_list::wall_list

Source/Runtime/Experimental/Voronoi/Private/voro++/src/container.hh, строка 63 · prototype

```
voro::wall_list::wall_list(const wall_list & Other)
```

Явное объявление · строки 63–63

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1428343"></a>

## voro::wall_list::operator =

Source/Runtime/Experimental/Voronoi/Private/voro++/src/container.hh, строка 64 · prototype

```
wall_list & voro::wall_list::operator =(const wall_list & Other)
```

Явное объявление · строки 64–64

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1428344"></a>

## voro::wall_list::wall_list

Source/Runtime/Experimental/Voronoi/Private/voro++/src/container.hh, строка 65 · function

```
voro::wall_list::wall_list(wall_list && Other)
```

AST · строки 65–68

```
65 Инициализирует — : walls(Other.walls), wep(Other.wep), wel(Other.wel), current_wall_size(Other.current_wall_size)
67 Записывает в Other.walls значение nullptr
```

<a id="sym-1428345"></a>

## voro::wall_list::operator =

Source/Runtime/Experimental/Voronoi/Private/voro++/src/container.hh, строка 69 · function

```
wall_list & voro::wall_list::operator =(wall_list && Other)
```

Границы Ctags · строки 69–80

```
71 Если (this != &Other)
73   Записывает в walls значение Other.walls
74   Записывает в wep значение Other.wep
75   Записывает в wel значение Other.wel
76   Записывает в current_wall_size значение Other.current_wall_size
77   Записывает в Other.walls значение nullptr
79 Возвращает *this
```

<a id="sym-1428346"></a>

## voro::wall_list::~wall_list

Source/Runtime/Experimental/Voronoi/Private/voro++/src/container.hh, строка 81 · prototype

```
voro::wall_list::~wall_list()
```

[Разбор связанной реализации](symbols-1429.md#sym-1428333)

<a id="sym-1428347"></a>

## voro::wall_list::add_wall

Source/Runtime/Experimental/Voronoi/Private/voro++/src/container.hh, строка 84 · function

```
void voro::wall_list::add_wall(wall * w)
```

AST · строки 84–87

```
85 Если (wep==wel)
85   Вызывает increase_wall_memory()
86 Записывает в *(wep++) значение w
```

<a id="sym-1428348"></a>

## voro::wall_list::add_wall

Source/Runtime/Experimental/Voronoi/Private/voro++/src/container.hh, строка 90 · function

```
void voro::wall_list::add_wall(wall & w)
```

Передаёт управление add_wall с аргументами &w. Сам вызов записан как отдельная инструкция.

AST · строки 90–90

```
90 Вызывает add_wall(&w)
```

<a id="sym-1428349"></a>

## voro::wall_list::add_wall

Source/Runtime/Experimental/Voronoi/Private/voro++/src/container.hh, строка 91 · prototype

```
void voro::wall_list::add_wall(wall_list & wl)
```

[Разбор связанной реализации](symbols-1429.md#sym-1428334)

<a id="sym-1428350"></a>

## voro::wall_list::point_inside_walls

Source/Runtime/Experimental/Voronoi/Private/voro++/src/container.hh, строка 96 · function

```
bool voro::wall_list::point_inside_walls(double x,double y,double z) const
```

AST · строки 96–99

```
97 Цикл — for(wall **wp=walls;wp<wep;wp++)
97   Если (!((*wp)->point_inside(x,y,z)))
97     Возвращает false
98 Возвращает true
```

<a id="sym-1428351"></a>

## voro::wall_list::apply_walls

Source/Runtime/Experimental/Voronoi/Private/voro++/src/container.hh, строка 107 · function

```
bool voro::wall_list::apply_walls(c_class & c,double x,double y,double z) const
```

AST · строки 107–110

```
108 Цикл — for(wall **wp=walls;wp<wep;wp++)
108   Если (!((*wp)->cut_cell(c,x,y,z)))
108     Возвращает false
109 Возвращает true
```

<a id="sym-1428352"></a>

## voro::wall_list::deallocate

Source/Runtime/Experimental/Voronoi/Private/voro++/src/container.hh, строка 111 · prototype

```
void voro::wall_list::deallocate()
```

[Разбор связанной реализации](symbols-1429.md#sym-1428335)

<a id="sym-1428353"></a>

## voro::wall_list::increase_wall_memory

Source/Runtime/Experimental/Voronoi/Private/voro++/src/container.hh, строка 113 · prototype

```
void voro::wall_list::increase_wall_memory()
```

[Разбор связанной реализации](symbols-1429.md#sym-1428336)

<a id="sym-1428354"></a>

## voro::container_base::container_base

Source/Runtime/Experimental/Voronoi/Private/voro++/src/container.hh, строка 182 · prototype

```
voro::container_base::container_base(double ax_,double bx_,double ay_,double by_,double az_,double bz_,int nx_,int ny_,int nz_,bool xperiodic_,bool yperiodic_,bool zperiodic_,int init_mem,int ps_)
```

[Разбор связанной реализации](symbols-1429.md#sym-1428308)

<a id="sym-1428355"></a>

## voro::container_base::container_base

Source/Runtime/Experimental/Voronoi/Private/voro++/src/container.hh, строка 185 · prototype

```
voro::container_base::container_base(container_base & Other)
```

Явное объявление · строки 185–185

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1428356"></a>

## voro::container_base::operator =

Source/Runtime/Experimental/Voronoi/Private/voro++/src/container.hh, строка 186 · prototype

```
container_base & voro::container_base::operator =(const container_base & Other)
```

Явное объявление · строки 186–186

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1428357"></a>

## voro::container_base::container_base

Source/Runtime/Experimental/Voronoi/Private/voro++/src/container.hh, строка 187 · function

```
voro::container_base::container_base(container_base && Other)
```

AST · строки 187–196

```
187 Инициализирует — : voro_base(MoveTemp(Other)), wall_list(MoveTemp(Other)), ax(Other.ax), bx(Other.bx), ay(Other.ay), by(Other.by), az(Other.az), bz(Other.bz), xperiodic(Other.xperiodic), yperiodic(Other.yperiodic), zperiodic(Other.zperiodic), id(Other.id), p(Other.p), co(Other.co), mem(Other.mem), ps(Other.ps)
192 Записывает в Other.id значение nullptr
193 Записывает в Other.p значение nullptr
194 Записывает в Other.co значение nullptr
195 Записывает в Other.mem значение nullptr
```

<a id="sym-1428358"></a>

## voro::container_base::operator =

Source/Runtime/Experimental/Voronoi/Private/voro++/src/container.hh, строка 198 · prototype

```
container_base & voro::container_base::operator =(container_base && Other)
```

Явное объявление · строки 198–198

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1428359"></a>

## voro::container_base::~container_base

Source/Runtime/Experimental/Voronoi/Private/voro++/src/container.hh, строка 200 · prototype

```
voro::container_base::~container_base()
```

[Разбор связанной реализации](symbols-1429.md#sym-1428309)

<a id="sym-1428360"></a>

## voro::container_base::point_inside

Source/Runtime/Experimental/Voronoi/Private/voro++/src/container.hh, строка 201 · prototype

```
bool voro::container_base::point_inside(double x,double y,double z) const
```

[Разбор связанной реализации](symbols-1429.md#sym-1428331)

<a id="sym-1428361"></a>

## voro::container_base::region_count

Source/Runtime/Experimental/Voronoi/Private/voro++/src/container.hh, строка 202 · prototype

```
void voro::container_base::region_count() const
```

[Разбор связанной реализации](symbols-1429.md#sym-1428324)

<a id="sym-1428362"></a>

## voro::container_base::initialize_voronoicell

Source/Runtime/Experimental/Voronoi/Private/voro++/src/container.hh, строка 225 · function

```
bool voro::container_base::initialize_voronoicell(v_cell & c,int ijk,int q,int ci,int cj,int ck,int & i,int & j,int & k,double & x,double & y,double & z,int & disp) const
```

AST · строки 225–236

```
227 Объявляет — double x1,x2,y1,y2,z1,z2,*pp=p[ijk]+ps*q;
228 Записывает в x значение *(pp++)
228 Записывает в y значение *(pp++)
228 Записывает в z значение *pp
229 Если (xperiodic)
229   Записывает в x1 значение -(x2=0.5*(bx-ax))
229   Записывает в i значение nx
229 Иначе
229   Записывает в x1 значение ax-x
229   Записывает в x2 значение bx-x
229   Записывает в i значение ci
230 Если (yperiodic)
230   Записывает в y1 значение -(y2=0.5*(by-ay))
230   Записывает в j значение ny
230 Иначе
230   Записывает в y1 значение ay-y
230   Записывает в y2 значение by-y
230   Записывает в j значение cj
231 Если (zperiodic)
231   Записывает в z1 значение -(z2=0.5*(bz-az))
231   Записывает в k значение nz
231 Иначе
231   Записывает в z1 значение az-z
231   Записывает в z2 значение bz-z
231   Записывает в k значение ck
232 Вызывает c.init(x1,x2,y1,y2,z1,z2)
233 Если (!apply_walls(c,x,y,z))
233   Возвращает false
234 Записывает в disp значение ijk-i-nx*(j+ny*k)
235 Возвращает true
```

<a id="sym-1428363"></a>

## voro::container_base::initialize_search

Source/Runtime/Experimental/Voronoi/Private/voro++/src/container.hh, строка 247 · function

```
void voro::container_base::initialize_search(int ci,int cj,int ck,int ijk,int & i,int & j,int & k,int & disp) const
```

AST · строки 247–252

```
248 Записывает в i значение xperiodic?nx:ci
249 Записывает в j значение yperiodic?ny:cj
250 Записывает в k значение zperiodic?nz:ck
251 Записывает в disp значение ijk-i-nx*(j+ny*k)
```

<a id="sym-1428364"></a>

## voro::container_base::frac_pos

Source/Runtime/Experimental/Voronoi/Private/voro++/src/container.hh, строка 260 · function

```
void voro::container_base::frac_pos(double x,double y,double z,double ci,double cj,double ck,double & fx,double & fy,double & fz) const
```

AST · строки 260–265

```
262 Записывает в fx значение x-ax-boxx*ci
263 Записывает в fy значение y-ay-boxy*cj
264 Записывает в fz значение z-az-boxz*ck
```

<a id="sym-1428365"></a>

## voro::container_base::region_index

Source/Runtime/Experimental/Voronoi/Private/voro++/src/container.hh, строка 279 · function

```
int voro::container_base::region_index(int ci,int cj,int ck,int ei,int ej,int ek,double & qx,double & qy,double & qz,int & disp) const
```

AST · строки 279–284

```
280 Если (xperiodic)
280   Если (ci+ei<nx)
280     Обновляет ei операцией += с nx
280     Записывает в qx значение -(bx-ax)
280   Иначе
280     Если (ci+ei>=(nx<<1))
280       Обновляет ei операцией -= с nx
280       Записывает в qx значение bx-ax
280     Иначе
280       Записывает в qx значение 0
281 Если (yperiodic)
281   Если (cj+ej<ny)
281     Обновляет ej операцией += с ny
281     Записывает в qy значение -(by-ay)
281   Иначе
281     Если (cj+ej>=(ny<<1))
281       Обновляет ej операцией -= с ny
281       Записывает в qy значение by-ay
281     Иначе
281       Записывает в qy значение 0
282 Если (zperiodic)
282   Если (ck+ek<nz)
282     Обновляет ek операцией += с nz
282     Записывает в qz значение -(bz-az)
282   Иначе
282     Если (ck+ek>=(nz<<1))
282       Обновляет ek операцией -= с nz
282       Записывает в qz значение bz-az
282     Иначе
282       Записывает в qz значение 0
283 Возвращает disp+ei+nx*(ej+ny*ek)
```

<a id="sym-1428366"></a>

## voro::container_base::total_particles

Source/Runtime/Experimental/Voronoi/Private/voro++/src/container.hh, строка 287 · function

```
int voro::container_base::total_particles() const
```

AST · строки 287–291

```
288 Объявляет — int tp=*co;
289 Цикл — for(int *cop=co+1;cop<co+nxyz;cop++)
289   Обновляет tp операцией += с *cop
290 Возвращает tp
```

<a id="sym-1428367"></a>

## voro::container_base::add_particle_memory

Source/Runtime/Experimental/Voronoi/Private/voro++/src/container.hh, строка 293 · prototype

```
void voro::container_base::add_particle_memory(int i)
```

[Разбор связанной реализации](symbols-1429.md#sym-1428323)

<a id="sym-1428368"></a>

## voro::container_base::put_locate_block

Source/Runtime/Experimental/Voronoi/Private/voro++/src/container.hh, строка 294 · prototype

```
bool voro::container_base::put_locate_block(int & ijk,double & x,double & y,double & z)
```

[Разбор связанной реализации](symbols-1429.md#sym-1428318)

<a id="sym-1428369"></a>

## voro::container_base::put_remap

Source/Runtime/Experimental/Voronoi/Private/voro++/src/container.hh, строка 295 · prototype

```
bool voro::container_base::put_remap(int & ijk,double & x,double & y,double & z) const
```

[Разбор связанной реализации](symbols-1429.md#sym-1428319)

<a id="sym-1428370"></a>

## voro::container_base::remap

Source/Runtime/Experimental/Voronoi/Private/voro++/src/container.hh, строка 296 · prototype

```
bool voro::container_base::remap(int & ai,int & aj,int & ak,int & ci,int & cj,int & ck,double & x,double & y,double & z,int & ijk) const
```

[Разбор связанной реализации](symbols-1429.md#sym-1428320)

<a id="sym-1428371"></a>

## voro::container::container

Source/Runtime/Experimental/Voronoi/Private/voro++/src/container.hh, строка 307 · prototype

```
voro::container::container(double ax_,double bx_,double ay_,double by_,double az_,double bz_,int nx_,int ny_,int nz_,bool xperiodic_,bool yperiodic_,bool zperiodic_,int init_mem)
```

[Разбор связанной реализации](symbols-1429.md#sym-1428312)

<a id="sym-1428372"></a>

## voro::container::make_compute

Source/Runtime/Experimental/Voronoi/Private/voro++/src/container.hh, строка 309 · prototype

```
voro_compute<container> voro::container::make_compute() const
```

[Разбор связанной реализации](symbols-1429.md#sym-1428310)

<a id="sym-1428373"></a>

## voro::container::clear

Source/Runtime/Experimental/Voronoi/Private/voro++/src/container.hh, строка 311 · prototype

```
void voro::container::clear()
```

[Разбор связанной реализации](symbols-1429.md#sym-1428325)

<a id="sym-1428374"></a>

## voro::container::put

Source/Runtime/Experimental/Voronoi/Private/voro++/src/container.hh, строка 312 · prototype

```
void voro::container::put(int n,double x,double y,double z)
```

[Разбор связанной реализации](symbols-1429.md#sym-1428314)

<a id="sym-1428375"></a>

## voro::container::put

Source/Runtime/Experimental/Voronoi/Private/voro++/src/container.hh, строка 313 · prototype

```
void voro::container::put(particle_order & vo,int n,double x,double y,double z)
```

[Разбор связанной реализации](symbols-1429.md#sym-1428316)

<a id="sym-1428376"></a>

## voro::container::compute_all_cells

Source/Runtime/Experimental/Voronoi/Private/voro++/src/container.hh, строка 314 · prototype

```
void voro::container::compute_all_cells(voro_compute<container> & vc)
```

[Разбор связанной реализации](symbols-1429.md#sym-1428327)

<a id="sym-1428377"></a>

## voro::container::sum_cell_volumes

Source/Runtime/Experimental/Voronoi/Private/voro++/src/container.hh, строка 315 · prototype

```
double voro::container::sum_cell_volumes(voro_compute<container> & vc)
```

[Разбор связанной реализации](symbols-1429.md#sym-1428329)

<a id="sym-1428378"></a>

## voro::container::find_voronoi_cell

Source/Runtime/Experimental/Voronoi/Private/voro++/src/container.hh, строка 316 · prototype

```
bool voro::container::find_voronoi_cell(double x,double y,double z,double & rx,double & ry,double & rz,int & pid,voro_compute<container> & vc) const
```

[Разбор связанной реализации](symbols-1429.md#sym-1428321)

<a id="sym-1428379"></a>

## voro::container::compute_cell

Source/Runtime/Experimental/Voronoi/Private/voro++/src/container.hh, строка 327 · function

```
bool voro::container::compute_cell(v_cell & c,c_loop & vl,voro_compute<container> & vc) const
```

Возвращает результат vc.compute_cell с аргументами c,vl.ijk,vl.q,vl.i,vl.j,vl.k. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 327–329

```
328 Возвращает vc.compute_cell(c,vl.ijk,vl.q,vl.i,vl.j,vl.k)
```

<a id="sym-1428380"></a>

## voro::container::compute_cell

Source/Runtime/Experimental/Voronoi/Private/voro++/src/container.hh, строка 339 · function

```
bool voro::container::compute_cell(v_cell & c,int ijk,int q,voro_compute<container> & vc) const
```

AST · строки 339–342

```
340 Объявляет — int k=ijk/nxy,ijkt=ijk-nxy*k,j=ijkt/nx,i=ijkt-j*nx;
341 Возвращает vc.compute_cell(c,ijk,q,i,j,k)
```

<a id="sym-1428381"></a>

## voro::container::compute_ghost_cell

Source/Runtime/Experimental/Voronoi/Private/voro++/src/container.hh, строка 352 · function

```
bool voro::container::compute_ghost_cell(v_cell & c,double x,double y,double z,voro_compute<container> & vc)
```

AST · строки 352–362

```
353 Объявляет — int ijk;
354 Если (put_locate_block(ijk,x,y,z))
355   Объявляет — double *pp=p[ijk]+3*co[ijk]++;
356   Записывает в *(pp++) значение x
356   Записывает в *(pp++) значение y
356   Записывает в *pp значение z
357   Объявляет — bool q=compute_cell(c,ijk,co[ijk]-1,vc);
358   Операция — co[ijk]--
359   Возвращает q
361 Возвращает false
```

<a id="sym-1428382"></a>

## voro::container_poly::container_poly

Source/Runtime/Experimental/Voronoi/Private/voro++/src/container.hh, строка 375 · prototype

```
voro::container_poly::container_poly(double ax_,double bx_,double ay_,double by_,double az_,double bz_,int nx_,int ny_,int nz_,bool xperiodic_,bool yperiodic_,bool zperiodic_,int init_mem)
```

[Разбор связанной реализации](symbols-1429.md#sym-1428313)

<a id="sym-1428383"></a>

## voro::container_poly::make_compute

Source/Runtime/Experimental/Voronoi/Private/voro++/src/container.hh, строка 377 · prototype

```
voro_compute<container_poly> voro::container_poly::make_compute() const
```

[Разбор связанной реализации](symbols-1429.md#sym-1428311)

<a id="sym-1428384"></a>

## voro::container_poly::clear

Source/Runtime/Experimental/Voronoi/Private/voro++/src/container.hh, строка 379 · prototype

```
void voro::container_poly::clear()
```

[Разбор связанной реализации](symbols-1429.md#sym-1428326)

<a id="sym-1428385"></a>

## voro::container_poly::put

Source/Runtime/Experimental/Voronoi/Private/voro++/src/container.hh, строка 380 · prototype

```
void voro::container_poly::put(int n,double x,double y,double z,double r)
```

[Разбор связанной реализации](symbols-1429.md#sym-1428315)

<a id="sym-1428386"></a>

## voro::container_poly::put

Source/Runtime/Experimental/Voronoi/Private/voro++/src/container.hh, строка 381 · prototype

```
void voro::container_poly::put(particle_order & vo,int n,double x,double y,double z,double r)
```

[Разбор связанной реализации](symbols-1429.md#sym-1428317)

<a id="sym-1428387"></a>

## voro::container_poly::compute_all_cells

Source/Runtime/Experimental/Voronoi/Private/voro++/src/container.hh, строка 382 · prototype

```
void voro::container_poly::compute_all_cells(voro_compute<container> & vc)
```

[Разбор связанной реализации](symbols-1429.md#sym-1428328)

<a id="sym-1428388"></a>

## voro::container_poly::sum_cell_volumes

Source/Runtime/Experimental/Voronoi/Private/voro++/src/container.hh, строка 383 · prototype

```
double voro::container_poly::sum_cell_volumes(voro_compute<container> & vc)
```

[Разбор связанной реализации](symbols-1429.md#sym-1428330)

<a id="sym-1428389"></a>

## voro::container_poly::compute_cell

Source/Runtime/Experimental/Voronoi/Private/voro++/src/container.hh, строка 393 · function

```
bool voro::container_poly::compute_cell(v_cell & c,c_loop & vl,voro_compute<container> & vc) const
```

Возвращает результат vc.compute_cell с аргументами c,vl.ijk,vl.q,vl.i,vl.j,vl.k. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 393–395

```
394 Возвращает vc.compute_cell(c,vl.ijk,vl.q,vl.i,vl.j,vl.k)
```

<a id="sym-1428390"></a>

## voro::container_poly::compute_cell

Source/Runtime/Experimental/Voronoi/Private/voro++/src/container.hh, строка 405 · function

```
bool voro::container_poly::compute_cell(v_cell & c,int ijk,int q,voro_compute<container> & vc) const
```

AST · строки 405–408

```
406 Объявляет — int k=ijk/nxy,ijkt=ijk-nxy*k,j=ijkt/nx,i=ijkt-j*nx;
407 Возвращает vc.compute_cell(c,ijk,q,i,j,k)
```

<a id="sym-1428391"></a>

## voro::container_poly::compute_ghost_cell

Source/Runtime/Experimental/Voronoi/Private/voro++/src/container.hh, строка 419 · function

```
bool voro::container_poly::compute_ghost_cell(v_cell & c,double x,double y,double z,double r,voro_compute<container> & vc)
```

AST · строки 419–430

```
420 Объявляет — int ijk;
421 Если (put_locate_block(ijk,x,y,z))
422   Объявляет — double *pp=p[ijk]+4*co[ijk]++,tm=max_radius;
423   Записывает в *(pp++) значение x
423   Записывает в *(pp++) значение y
423   Записывает в *(pp++) значение z
423   Записывает в *pp значение r
424   Если (r>max_radius)
424     Записывает в max_radius значение r
425   Объявляет — bool q=compute_cell(c,ijk,co[ijk]-1);
426   Операция — co[ijk]--
426   Записывает в max_radius значение tm
427   Возвращает q
429 Возвращает false
```

<a id="sym-1428392"></a>

## voro::container_poly::find_voronoi_cell

Source/Runtime/Experimental/Voronoi/Private/voro++/src/container.hh, строка 431 · prototype

```
bool voro::container_poly::find_voronoi_cell(double x,double y,double z,double & rx,double & ry,double & rz,int & pid,voro_compute<container> & vc) const
```

[Разбор связанной реализации](symbols-1429.md#sym-1428322)

<a id="sym-1428393"></a>

## voro::guess_optimal

Source/Runtime/Experimental/Voronoi/Private/voro++/src/pre_container.cc, строка 22 · function

```
void voro::guess_optimal(int siteCount,double sizeX,double sizeY,double sizeZ,int & nx,int & ny,int & nz)
```

AST · строки 22–27

```
23 Объявляет — double ilscale = pow(siteCount / (voro::optimal_particles*sizeX*sizeY*sizeZ), 1 / 3.0);
24 Записывает в nx значение int(sizeX*ilscale + 1)
25 Записывает в ny значение int(sizeY*ilscale + 1)
26 Записывает в nz значение int(sizeZ*ilscale + 1)
```

<a id="sym-1428394"></a>

## voro::pre_container_base::pre_container_base

Source/Runtime/Experimental/Voronoi/Private/voro++/src/pre_container.cc, строка 40 · function

```
voro::pre_container_base::pre_container_base(double ax_,double bx_,double ay_,double by_,double az_,double bz_,bool xperiodic_,bool yperiodic_,bool zperiodic_,int ps_)
```

AST · строки 40–49

```
41 Инициализирует — : ax(ax_), bx(bx_), ay(ay_), by(by_), az(az_), bz(bz_), xperiodic(xperiodic_), yperiodic(yperiodic_), zperiodic(zperiodic_), ps(ps_), index_sz(init_chunk_size), pre_id(new int*[index_sz]), end_id(pre_id), pre_p(new double*[index_sz]), end_p(pre_p)
46 Записывает в ch_id значение *end_id=new int[pre_container_chunk_size]
47 Записывает в l_id значение end_id+index_sz
47 Записывает в e_id значение ch_id+pre_container_chunk_size
48 Записывает в ch_p значение *end_p=new double[ps*pre_container_chunk_size]
```

<a id="sym-1428395"></a>

## voro::pre_container_base::~pre_container_base

Source/Runtime/Experimental/Voronoi/Private/voro++/src/pre_container.cc, строка 52 · function

```
voro::pre_container_base::~pre_container_base()
```

AST с фрагментами · строки 52–63

```
53 Операция — delete [] *end_p
54 Операция — delete [] *end_id
55 Цикл с условием — while (end_id!=pre_id)
56   Операция — end_p--
57   Операция — delete [] *end_p
58   Операция — end_id--
59   Операция — delete [] *end_id
61 Операция — delete [] pre_p
62 Операция — delete [] pre_id
```

<a id="sym-1428396"></a>

## voro::pre_container_base::guess_optimal

Source/Runtime/Experimental/Voronoi/Private/voro++/src/pre_container.cc, строка 68 · function

```
void voro::pre_container_base::guess_optimal(int & nx,int & ny,int & nz)
```

AST · строки 68–74

```
69 Объявляет — double dx=bx-ax,dy=by-ay,dz=bz-az;
70 Объявляет — double ilscale=pow(total_particles()/(optimal_particles*dx*dy*dz),1/3.0);
71 Записывает в nx значение int(dx*ilscale+1)
72 Записывает в ny значение int(dy*ilscale+1)
73 Записывает в nz значение int(dz*ilscale+1)
```

<a id="sym-1428397"></a>

## voro::pre_container::put

Source/Runtime/Experimental/Voronoi/Private/voro++/src/pre_container.cc, строка 82 · function

```
void voro::pre_container::put(int n,double x,double y,double z)
```

AST · строки 82–91

```
83 Если ((xperiodic||(x>=ax&&x<=bx))&&(yperiodic||(y>=ay&&y<=by))&&(zperiodic||(z>=az&&z<=bz)))
84   Если (ch_id==e_id)
84     Вызывает new_chunk()
85   Записывает в *(ch_id++) значение n
86   Записывает в *(ch_p++) значение x
86   Записывает в *(ch_p++) значение y
86   Записывает в *(ch_p++) значение z
88 Ветка препроцессора — #if VOROPP_REPORT_OUT_OF_BOUNDS ==1
89   Объявляет — else fprintf(stderr,"Out of bounds: (x,y,z)=(%g,%g,%g)\n",x,y,z);
```

<a id="sym-1428398"></a>

## voro::pre_container_poly::put

Source/Runtime/Experimental/Voronoi/Private/voro++/src/pre_container.cc, строка 97 · function

```
void voro::pre_container_poly::put(int n,double x,double y,double z,double r)
```

AST · строки 97–106

```
98 Если ((xperiodic||(x>=ax&&x<=bx))&&(yperiodic||(y>=ay&&y<=by))&&(zperiodic||(z>=az&&z<=bz)))
99   Если (ch_id==e_id)
99     Вызывает new_chunk()
100   Записывает в *(ch_id++) значение n
101   Записывает в *(ch_p++) значение x
101   Записывает в *(ch_p++) значение y
101   Записывает в *(ch_p++) значение z
101   Записывает в *(ch_p++) значение r
103 Ветка препроцессора — #if VOROPP_REPORT_OUT_OF_BOUNDS ==1
104   Объявляет — else fprintf(stderr,"Out of bounds: (x,y,z)=(%g,%g,%g)\n",x,y,z);
```

<a id="sym-1428399"></a>

## voro::pre_container::setup

Source/Runtime/Experimental/Voronoi/Private/voro++/src/pre_container.cc, строка 110 · function

```
void voro::pre_container::setup(container & con)
```

AST · строки 110–127

```
111 Объявляет — int **c_id=pre_id,*idp,*ide,n;
112 Объявляет — double **c_p=pre_p,*pp,x,y,z;
113 Цикл с условием — while(c_id<end_id)
114   Записывает в idp значение *(c_id++)
114   Записывает в ide значение idp+pre_container_chunk_size
115   Записывает в pp значение *(c_p++)
116   Цикл с условием — while(idp<ide)
117     Записывает в n значение *(idp++)
117     Записывает в x значение *(pp++)
117     Записывает в y значение *(pp++)
117     Записывает в z значение *(pp++)
118     Вызывает con.put(n,x,y,z)
121 Записывает в idp значение *c_id
122 Записывает в pp значение *c_p
123 Цикл с условием — while(idp<ch_id)
124   Записывает в n значение *(idp++)
124   Записывает в x значение *(pp++)
124   Записывает в y значение *(pp++)
124   Записывает в z значение *(pp++)
125   Вызывает con.put(n,x,y,z)
```

<a id="sym-1428400"></a>

## voro::pre_container_poly::setup

Source/Runtime/Experimental/Voronoi/Private/voro++/src/pre_container.cc, строка 131 · function

```
void voro::pre_container_poly::setup(container_poly & con)
```

AST · строки 131–148

```
132 Объявляет — int **c_id=pre_id,*idp,*ide,n;
133 Объявляет — double **c_p=pre_p,*pp,x,y,z,r;
134 Цикл с условием — while(c_id<end_id)
135   Записывает в idp значение *(c_id++)
135   Записывает в ide значение idp+pre_container_chunk_size
136   Записывает в pp значение *(c_p++)
137   Цикл с условием — while(idp<ide)
138     Записывает в n значение *(idp++)
138     Записывает в x значение *(pp++)
138     Записывает в y значение *(pp++)
138     Записывает в z значение *(pp++)
138     Записывает в r значение *(pp++)
139     Вызывает con.put(n,x,y,z,r)
142 Записывает в idp значение *c_id
143 Записывает в pp значение *c_p
144 Цикл с условием — while(idp<ch_id)
145   Записывает в n значение *(idp++)
145   Записывает в x значение *(pp++)
145   Записывает в y значение *(pp++)
145   Записывает в z значение *(pp++)
145   Записывает в r значение *(pp++)
146   Вызывает con.put(n,x,y,z,r)
```

<a id="sym-1428401"></a>

## voro::pre_container::setup

Source/Runtime/Experimental/Voronoi/Private/voro++/src/pre_container.cc, строка 154 · function

```
void voro::pre_container::setup(particle_order & vo,container & con)
```

AST · строки 154–171

```
155 Объявляет — int **c_id=pre_id,*idp,*ide,n;
156 Объявляет — double **c_p=pre_p,*pp,x,y,z;
157 Цикл с условием — while(c_id<end_id)
158   Записывает в idp значение *(c_id++)
158   Записывает в ide значение idp+pre_container_chunk_size
159   Записывает в pp значение *(c_p++)
160   Цикл с условием — while(idp<ide)
161     Записывает в n значение *(idp++)
161     Записывает в x значение *(pp++)
161     Записывает в y значение *(pp++)
161     Записывает в z значение *(pp++)
162     Вызывает con.put(vo,n,x,y,z)
165 Записывает в idp значение *c_id
166 Записывает в pp значение *c_p
167 Цикл с условием — while(idp<ch_id)
168   Записывает в n значение *(idp++)
168   Записывает в x значение *(pp++)
168   Записывает в y значение *(pp++)
168   Записывает в z значение *(pp++)
169   Вызывает con.put(vo,n,x,y,z)
```

<a id="sym-1428402"></a>

## voro::pre_container_poly::setup

Source/Runtime/Experimental/Voronoi/Private/voro++/src/pre_container.cc, строка 177 · function

```
void voro::pre_container_poly::setup(particle_order & vo,container_poly & con)
```

AST · строки 177–194

```
178 Объявляет — int **c_id=pre_id,*idp,*ide,n;
179 Объявляет — double **c_p=pre_p,*pp,x,y,z,r;
180 Цикл с условием — while(c_id<end_id)
181   Записывает в idp значение *(c_id++)
181   Записывает в ide значение idp+pre_container_chunk_size
182   Записывает в pp значение *(c_p++)
183   Цикл с условием — while(idp<ide)
184     Записывает в n значение *(idp++)
184     Записывает в x значение *(pp++)
184     Записывает в y значение *(pp++)
184     Записывает в z значение *(pp++)
184     Записывает в r значение *(pp++)
185     Вызывает con.put(vo,n,x,y,z,r)
188 Записывает в idp значение *c_id
189 Записывает в pp значение *c_p
190 Цикл с условием — while(idp<ch_id)
191   Записывает в n значение *(idp++)
191   Записывает в x значение *(pp++)
191   Записывает в y значение *(pp++)
191   Записывает в z значение *(pp++)
191   Записывает в r значение *(pp++)
192   Вызывает con.put(vo,n,x,y,z,r)
```

<a id="sym-1428403"></a>

## voro::pre_container_base::new_chunk

Source/Runtime/Experimental/Voronoi/Private/voro++/src/pre_container.cc, строка 197 · function

```
void voro::pre_container_base::new_chunk()
```

AST · строки 197–203

```
198 Операция — end_id++
198 Операция — end_p++
199 Если (end_id==l_id)
199   Вызывает extend_chunk_index()
200 Записывает в ch_id значение *end_id=new int[pre_container_chunk_size]
201 Записывает в e_id значение ch_id+pre_container_chunk_size
202 Записывает в ch_p значение *end_p=new double[ps*pre_container_chunk_size]
```

<a id="sym-1428404"></a>

## voro::pre_container_base::extend_chunk_index

Source/Runtime/Experimental/Voronoi/Private/voro++/src/pre_container.cc, строка 206 · function

```
void voro::pre_container_base::extend_chunk_index()
```

AST с фрагментами · строки 206–221

```
207 Обновляет index_sz операцией <<= с 1
208 Если (index_sz>max_chunk_size)
209   Вызывает voro_fatal_error("Absolute memory limit on chunk index reached",VOROPP_MEMORY_ERROR)
210 Ветка препроцессора — #if VOROPP_VERBOSE >=2
211   Вызывает fprintf(stderr,"Pre-container chunk index scaled up to %d\n",index_sz)
213 Объявляет — int **n_id=new int*[index_sz],**p_id=n_id,**c_id=pre_id;
214 Объявляет — double **n_p=new double*[index_sz],**p_p=n_p,**c_p=pre_p;
215 Цикл с условием — while(c_id<end_id)
216   Записывает в *(p_id++) значение *(c_id++)
217   Записывает в *(p_p++) значение *(c_p++)
219 Операция — delete [] pre_id
219 Записывает в pre_id значение n_id
219 Записывает в end_id значение p_id
219 Записывает в l_id значение pre_id+index_sz
220 Операция — delete [] pre_p
220 Записывает в pre_p значение n_p
220 Записывает в end_p значение p_p
```

<a id="sym-1428405"></a>

## voro::guess_optimal

Source/Runtime/Experimental/Voronoi/Private/voro++/src/pre_container.hh, строка 25 · prototype

```
void voro::guess_optimal(int siteCount,double sizeX,double sizeY,double sizeZ,int & nx,int & ny,int & nz)
```

[Разбор связанной реализации](symbols-1429.md#sym-1428393)

<a id="sym-1428406"></a>

## voro::pre_container_base::guess_optimal

Source/Runtime/Experimental/Voronoi/Private/voro++/src/pre_container.hh, строка 61 · prototype

```
void voro::pre_container_base::guess_optimal(int & nx,int & ny,int & nz)
```

[Разбор связанной реализации](symbols-1429.md#sym-1428396)

<a id="sym-1428407"></a>

## voro::pre_container_base::pre_container_base

Source/Runtime/Experimental/Voronoi/Private/voro++/src/pre_container.hh, строка 62 · prototype

```
voro::pre_container_base::pre_container_base(double ax_,double bx_,double ay_,double by_,double az_,double bz_,bool xperiodic_,bool yperiodic_,bool zperiodic_,int ps_)
```

[Разбор связанной реализации](symbols-1429.md#sym-1428394)

<a id="sym-1428408"></a>

## voro::pre_container_base::~pre_container_base

Source/Runtime/Experimental/Voronoi/Private/voro++/src/pre_container.hh, строка 63 · prototype

```
voro::pre_container_base::~pre_container_base()
```

[Разбор связанной реализации](symbols-1429.md#sym-1428395)

<a id="sym-1428409"></a>

## voro::pre_container_base::total_particles

Source/Runtime/Experimental/Voronoi/Private/voro++/src/pre_container.hh, строка 68 · function

```
PRAGMA_DISABLE_UNSAFE_TYPECAST_WARNINGS int voro::pre_container_base::total_particles()
```

AST · строки 68–70

```
69 Возвращает (end_id-pre_id)*pre_container_chunk_size+(ch_id-*end_id)
```

<a id="sym-1428410"></a>

## voro::pre_container_base::new_chunk

Source/Runtime/Experimental/Voronoi/Private/voro++/src/pre_container.hh, строка 77 · prototype

```
void voro::pre_container_base::new_chunk()
```

[Разбор связанной реализации](symbols-1429.md#sym-1428403)

<a id="sym-1428411"></a>

## voro::pre_container_base::extend_chunk_index

Source/Runtime/Experimental/Voronoi/Private/voro++/src/pre_container.hh, строка 78 · prototype

```
void voro::pre_container_base::extend_chunk_index()
```

[Разбор связанной реализации](symbols-1429.md#sym-1428404)

<a id="sym-1428412"></a>

## voro::pre_container::pre_container

Source/Runtime/Experimental/Voronoi/Private/voro++/src/pre_container.hh, строка 121 · function

```
voro::pre_container::pre_container(double ax_,double bx_,double ay_,double by_,double az_,double bz_,bool xperiodic_,bool yperiodic_,bool zperiodic_)
```

AST · строки 121–123

```
123 Инициализирует — : pre_container_base(ax_,bx_,ay_,by_,az_,bz_,xperiodic_,yperiodic_,zperiodic_,3)
123 Пустое тело функции.
```

<a id="sym-1428413"></a>

## voro::pre_container::put

Source/Runtime/Experimental/Voronoi/Private/voro++/src/pre_container.hh, строка 124 · prototype

```
void voro::pre_container::put(int n,double x,double y,double z)
```

[Разбор связанной реализации](symbols-1429.md#sym-1428397)

<a id="sym-1428414"></a>

## voro::pre_container::setup

Source/Runtime/Experimental/Voronoi/Private/voro++/src/pre_container.hh, строка 125 · prototype

```
void voro::pre_container::setup(container & con)
```

[Разбор связанной реализации](symbols-1429.md#sym-1428399)

<a id="sym-1428415"></a>

## voro::pre_container::setup

Source/Runtime/Experimental/Voronoi/Private/voro++/src/pre_container.hh, строка 126 · prototype

```
void voro::pre_container::setup(particle_order & vo,container & con)
```

[Разбор связанной реализации](symbols-1429.md#sym-1428401)

<a id="sym-1428416"></a>

## voro::pre_container_poly::pre_container_poly

Source/Runtime/Experimental/Voronoi/Private/voro++/src/pre_container.hh, строка 145 · function

```
voro::pre_container_poly::pre_container_poly(double ax_,double bx_,double ay_,double by_,double az_,double bz_,bool xperiodic_,bool yperiodic_,bool zperiodic_)
```

AST · строки 145–147

```
147 Инициализирует — : pre_container_base(ax_,bx_,ay_,by_,az_,bz_,xperiodic_,yperiodic_,zperiodic_,4)
147 Пустое тело функции.
```

<a id="sym-1428417"></a>

## voro::pre_container_poly::put

Source/Runtime/Experimental/Voronoi/Private/voro++/src/pre_container.hh, строка 148 · prototype

```
void voro::pre_container_poly::put(int n,double x,double y,double z,double r)
```

[Разбор связанной реализации](symbols-1429.md#sym-1428398)

<a id="sym-1428418"></a>

## voro::pre_container_poly::setup

Source/Runtime/Experimental/Voronoi/Private/voro++/src/pre_container.hh, строка 149 · prototype

```
void voro::pre_container_poly::setup(container_poly & con)
```

[Разбор связанной реализации](symbols-1429.md#sym-1428400)

<a id="sym-1428419"></a>

## voro::pre_container_poly::setup

Source/Runtime/Experimental/Voronoi/Private/voro++/src/pre_container.hh, строка 150 · prototype

```
void voro::pre_container_poly::setup(particle_order & vo,container_poly & con)
```

[Разбор связанной реализации](symbols-1429.md#sym-1428402)

<a id="sym-1428420"></a>

## voro::radius_mono::r_init

Source/Runtime/Experimental/Voronoi/Private/voro++/src/rad_option.hh, строка 37 · function

```
void voro::radius_mono::r_init(int ijk,int s,radius_info & radius_out) const
```

AST · строки 37–37

```
37 Пустое тело функции.
```

<a id="sym-1428421"></a>

## voro::radius_mono::r_prime

Source/Runtime/Experimental/Voronoi/Private/voro++/src/rad_option.hh, строка 40 · function

```
void voro::radius_mono::r_prime(double rv,radius_info & radius_out) const
```

AST · строки 40–40

```
40 Пустое тело функции.
```

<a id="sym-1428422"></a>

## voro::radius_mono::r_ctest

Source/Runtime/Experimental/Voronoi/Private/voro++/src/rad_option.hh, строка 47 · function

```
bool voro::radius_mono::r_ctest(double crs,double mrs,const radius_info & rad_info) const
```

Результат определяет оператор > для левого операнда crs и правого операнда mrs.

AST · строки 47–47

```
47 Возвращает crs>mrs
```

<a id="sym-1428423"></a>

## voro::radius_mono::r_cutoff

Source/Runtime/Experimental/Voronoi/Private/voro++/src/rad_option.hh, строка 51 · function

```
double voro::radius_mono::r_cutoff(double lrs,const radius_info & rad_info) const
```

AST · строки 51–51

```
51 Возвращает lrs
```

<a id="sym-1428424"></a>

## voro::radius_mono::r_max_add

Source/Runtime/Experimental/Voronoi/Private/voro++/src/rad_option.hh, строка 55 · function

```
double voro::radius_mono::r_max_add(double rs) const
```

AST · строки 55–55

```
55 Возвращает rs
```

<a id="sym-1428425"></a>

## voro::radius_mono::r_current_sub

Source/Runtime/Experimental/Voronoi/Private/voro++/src/rad_option.hh, строка 62 · function

```
double voro::radius_mono::r_current_sub(double rs,int ijk,int q) const
```

AST · строки 62–62

```
62 Возвращает rs
```

<a id="sym-1428426"></a>

## voro::radius_mono::r_scale

Source/Runtime/Experimental/Voronoi/Private/voro++/src/rad_option.hh, строка 69 · function

```
double voro::radius_mono::r_scale(double rs,int ijk,int q,const radius_info & rad_info) const
```

AST · строки 69–69

```
69 Возвращает rs
```

<a id="sym-1428427"></a>

## voro::radius_mono::r_scale_check

Source/Runtime/Experimental/Voronoi/Private/voro++/src/rad_option.hh, строка 80 · function

```
bool voro::radius_mono::r_scale_check(double & rs,double mrs,int ijk,int q,const radius_info & rad_info) const
```

Результат определяет оператор < для левого операнда rs и правого операнда mrs.

AST · строки 80–80

```
80 Возвращает rs<mrs
```

<a id="sym-1428428"></a>

## voro::radius_poly::radius_poly

Source/Runtime/Experimental/Voronoi/Private/voro++/src/rad_option.hh, строка 103 · function

```
voro::radius_poly::radius_poly()
```

AST · строки 103–103

```
103 Инициализирует — : max_radius(0)
103 Пустое тело функции.
```

<a id="sym-1428429"></a>

## voro::radius_poly::r_init

Source/Runtime/Experimental/Voronoi/Private/voro++/src/rad_option.hh, строка 109 · function

```
void voro::radius_poly::r_init(int ijk,int s,radius_info & radius_out) const
```

AST · строки 109–112

```
110 Записывает в radius_out.r_rad значение ppr[ijk][4*s+3]*ppr[ijk][4*s+3]
111 Записывает в radius_out.r_mul значение radius_out.r_rad-max_radius*max_radius
```

<a id="sym-1428430"></a>

## voro::radius_poly::r_prime

Source/Runtime/Experimental/Voronoi/Private/voro++/src/rad_option.hh, строка 115 · function

```
void voro::radius_poly::r_prime(double rv,radius_info & radius_out) const
```

AST · строки 115–117

```
116 Записывает в radius_out.r_val значение 1 + radius_out.r_mul / rv
```

<a id="sym-1428431"></a>

## voro::radius_poly::r_ctest

Source/Runtime/Experimental/Voronoi/Private/voro++/src/rad_option.hh, строка 124 · function

```
bool voro::radius_poly::r_ctest(double crs,double mrs,const radius_info & rad_info) const
```

AST · строки 124–124

```
124 Возвращает crs+ rad_info.r_mul>sqrt(mrs*crs)
```

<a id="sym-1428432"></a>

## voro::radius_poly::r_cutoff

Source/Runtime/Experimental/Voronoi/Private/voro++/src/rad_option.hh, строка 128 · function

```
double voro::radius_poly::r_cutoff(double lrs,const radius_info & rad_info) const
```

AST · строки 128–128

```
128 Возвращает lrs* rad_info.r_val
```

<a id="sym-1428433"></a>

## voro::radius_poly::r_max_add

Source/Runtime/Experimental/Voronoi/Private/voro++/src/rad_option.hh, строка 132 · function

```
double voro::radius_poly::r_max_add(double rs) const
```

AST · строки 132–132

```
132 Возвращает rs+max_radius*max_radius
```

<a id="sym-1428434"></a>

## voro::radius_poly::r_current_sub

Source/Runtime/Experimental/Voronoi/Private/voro++/src/rad_option.hh, строка 139 · function

```
double voro::radius_poly::r_current_sub(double rs,int ijk,int q) const
```

AST · строки 139–141

```
140 Возвращает rs-ppr[ijk][4*q+3]*ppr[ijk][4*q+3]
```

<a id="sym-1428435"></a>

## voro::radius_poly::r_scale

Source/Runtime/Experimental/Voronoi/Private/voro++/src/rad_option.hh, строка 148 · function

```
double voro::radius_poly::r_scale(double rs,int ijk,int q,const radius_info & rad_info) const
```

AST · строки 148–150

```
149 Возвращает rs+ rad_info.r_rad-ppr[ijk][4*q+3]*ppr[ijk][4*q+3]
```

<a id="sym-1428436"></a>

## voro::radius_poly::r_scale_check

Source/Runtime/Experimental/Voronoi/Private/voro++/src/rad_option.hh, строка 161 · function

```
bool voro::radius_poly::r_scale_check(double & rs,double mrs,int ijk,int q,const radius_info & rad_info) const
```

AST · строки 161–165

```
162 Объявляет — double trs=rs;
163 Обновляет rs операцией += с rad_info.r_rad-ppr[ijk][4*q+3]*ppr[ijk][4*q+3]
164 Возвращает rs<sqrt(mrs*trs)
```

<a id="sym-1428437"></a>

## voro::unitcell::unitcell

Source/Runtime/Experimental/Voronoi/Private/voro++/src/unitcell.cc, строка 29 · function

```
voro::unitcell::unitcell(double bx_,double bxy_,double by_,double bxz_,double byz_,double bz_)
```

AST · строки 29–87

```
30 Инициализирует — : bx(bx_), bxy(bxy_), by(by_), bxz(bxz_), byz(byz_), bz(bz_)
31 Объявляет — int i,j,l=1;
34 Объявляет — const double ucx=max_unit_voro_shells*bx,ucy=max_unit_voro_shells*by,ucz=max_unit_voro_shells*bz;
35 Вызывает unit_voro.init(-ucx,ucx,-ucy,ucy,-ucz,ucz)
38 Цикл с условием — while(l<2*max_unit_voro_shells)
42   Если (unit_voro_intersect(l))
46     Вызывает unit_voro_apply(l,0,0)
47     Цикл — for(i=1;i<l;i++)
48       Вызывает unit_voro_apply(l,i,0)
49       Вызывает unit_voro_apply(-l,i,0)
51     Цикл — for(i=-l;i<=l;i++)
51       Вызывает unit_voro_apply(i,l,0)
52     Цикл — for(i=1;i<l;i++)
52       Цикл — for(j=-l+1;j<=l;j++)
53         Вызывает unit_voro_apply(l,j,i)
54         Вызывает unit_voro_apply(-j,l,i)
55         Вызывает unit_voro_apply(-l,-j,i)
56         Вызывает unit_voro_apply(j,-l,i)
58     Цикл — for(i=-l;i<=l;i++)
58       Цикл — for(j=-l;j<=l;j++)
58         Вызывает unit_voro_apply(i,j,l)
59   Иначе
68     Записывает в max_uv_y значение max_uv_z=0
69     Объявляет — double y,z,q,*pts=unit_voro.pts,*pp=pts;
70     Цикл с условием — while(pp<pts+3*unit_voro.p)
71       Записывает в q значение *(pp++)
71       Записывает в y значение *(pp++)
71       Записывает в z значение *(pp++)
71       Записывает в q значение sqrt(q*q+y*y+z*z)
72       Если (y+q>max_uv_y)
72         Записывает в max_uv_y значение y+q
73       Если (z+q>max_uv_z)
73         Записывает в max_uv_z значение z+q
75     Обновляет max_uv_z операцией *= с 0.5
76     Обновляет max_uv_y операцией *= с 0.5
77     Завершает вызов без значения
79   Операция — l++
86 Вызывает voro_fatal_error("Periodic cell computation failed",VOROPP_MEMORY_ERROR)
```

<a id="sym-1428438"></a>

## voro::unitcell::unit_voro_apply

Source/Runtime/Experimental/Voronoi/Private/voro++/src/unitcell.cc, строка 92 · function

```
void voro::unitcell::unit_voro_apply(int i,int j,int k)
```

AST · строки 92–96

```
93 Объявляет — double x=i*bx+j*bxy+k*bxz,y=j*by+k*byz,z=k*bz;
94 Вызывает unit_voro.plane(x,y,z)
95 Вызывает unit_voro.plane(-x,-y,-z)
```

<a id="sym-1428439"></a>

## voro::unitcell::intersects_image

Source/Runtime/Experimental/Voronoi/Private/voro++/src/unitcell.cc, строка 104 · function

```
bool voro::unitcell::intersects_image(double dx,double dy,double dz,double & vol)
```

AST · строки 104–117

```
105 Объявляет — const double bxinv=1/bx,byinv=1/by,bzinv=1/bz,ivol=bxinv*byinv*bzinv;
106 Объявляет — voronoicell c;
107 Записывает в c значение unit_voro
108 Обновляет dx операцией *= с 2
108 Обновляет dy операцией *= с 2
108 Обновляет dz операцией *= с 2
109 Если (!c.plane(0,0,bzinv,dz+1))
109   Возвращает false
110 Если (!c.plane(0,0,-bzinv,-dz+1))
110   Возвращает false
111 Если (!c.plane(0,byinv,-byz*byinv*bzinv,dy+1))
111   Возвращает false
112 Если (!c.plane(0,-byinv,byz*byinv*bzinv,-dy+1))
112   Возвращает false
113 Если (!c.plane(bxinv,-bxy*bxinv*byinv,(bxy*byz-by*bxz)*ivol,dx+1))
113   Возвращает false
114 Если (!c.plane(-bxinv,bxy*bxinv*byinv,(-bxy*byz+by*bxz)*ivol,-dx+1))
114   Возвращает false
115 Записывает в vol значение c.volume()*ivol
116 Возвращает true
```

<a id="sym-1428440"></a>

## voro::unitcell::images

Source/Runtime/Experimental/Voronoi/Private/voro++/src/unitcell.cc, строка 125 · function

```
void voro::unitcell::images(std::vector<int> & vi,std::vector<double> & vd)
```

AST · строки 125–170

```
126 Объявляет — const int ms2=max_unit_voro_shells*2+1,mss=ms2*ms2*ms2;
127 Объявляет — bool *a=new bool[mss],*ac=a+max_unit_voro_shells*(1+ms2*(1+ms2)),*ap=a;
128 Объявляет — int i,j,k;
129 Объявляет — double vol;
132 Цикл с условием — while(ap<ac)
132   Записывает в *(ap++) значение true
133 Записывает в *(ap++) значение false
134 Цикл с условием — while(ap<a+mss)
134   Записывает в *(ap++) значение true
137 Объявляет — std::queue<int> q;
138 Вызывает q.push(0)
138 Вызывает q.push(0)
138 Вызывает q.push(0)
140 Цикл с условием — while(!q.empty())
143   Записывает в i значение q.front()
143   Вызывает q.pop()
144   Записывает в j значение q.front()
144   Вызывает q.pop()
145   Записывает в k значение q.front()
145   Вызывает q.pop()
148   Если (intersects_image(i,j,k,vol))
151     Вызывает vi.push_back(i)
152     Вызывает vi.push_back(j)
153     Вызывает vi.push_back(k)
154     Вызывает vd.push_back(vol)
158     Записывает в ap значение ac+i+ms2*(j+ms2*k)
159     Если (k>-max_unit_voro_shells&&*(ap-ms2*ms2))
159       Вызывает q.push(i)
159       Вызывает q.push(j)
159       Вызывает q.push(k-1)
159       Записывает в *(ap-ms2*ms2) значение false
160     Если (j>-max_unit_voro_shells&&*(ap-ms2))
160       Вызывает q.push(i)
160       Вызывает q.push(j-1)
160       Вызывает q.push(k)
160       Записывает в *(ap-ms2) значение false
161     Если (i>-max_unit_voro_shells&&*(ap-1))
161       Вызывает q.push(i-1)
161       Вызывает q.push(j)
161       Вызывает q.push(k)
161       Записывает в *(ap-1) значение false
162     Если (i<max_unit_voro_shells&&*(ap+1))
162       Вызывает q.push(i+1)
162       Вызывает q.push(j)
162       Вызывает q.push(k)
162       Записывает в *(ap+1) значение false
163     Если (j<max_unit_voro_shells&&*(ap+ms2))
163       Вызывает q.push(i)
163       Вызывает q.push(j+1)
163       Вызывает q.push(k)
163       Записывает в *(ap+ms2) значение false
164     Если (k<max_unit_voro_shells&&*(ap+ms2*ms2))
164       Вызывает q.push(i)
164       Вызывает q.push(j)
164       Вызывает q.push(k+1)
164       Записывает в *(ap+ms2*ms2) значение false
169 Операция — delete [] a
```

<a id="sym-1428441"></a>

## voro::unitcell::unit_voro_intersect

Source/Runtime/Experimental/Voronoi/Private/voro++/src/unitcell.cc, строка 176 · function

```
bool voro::unitcell::unit_voro_intersect(int l)
```

AST · строки 176–192

```
177 Объявляет — int i,j;
178 Если (unit_voro_test(l,0,0))
178   Возвращает true
179 Цикл — for(i=1;i<l;i++)
180   Если (unit_voro_test(l,i,0))
180     Возвращает true
181   Если (unit_voro_test(-l,i,0))
181     Возвращает true
183 Цикл — for(i=-l;i<=l;i++)
183   Если (unit_voro_test(i,l,0))
183     Возвращает true
184 Цикл — for(i=1;i<l;i++)
184   Цикл — for(j=-l+1;j<=l;j++)
185     Если (unit_voro_test(l,j,i))
185       Возвращает true
186     Если (unit_voro_test(-j,l,i))
186       Возвращает true
187     Если (unit_voro_test(-l,-j,i))
187       Возвращает true
188     Если (unit_voro_test(j,-l,i))
188       Возвращает true
190 Цикл — for(i=-l;i<=l;i++)
190   Цикл — for(j=-l;j<=l;j++)
190     Если (unit_voro_test(i,j,l))
190       Возвращает true
191 Возвращает false
```

<a id="sym-1428442"></a>

## voro::unitcell::unit_voro_test

Source/Runtime/Experimental/Voronoi/Private/voro++/src/unitcell.cc, строка 198 · function

```
bool voro::unitcell::unit_voro_test(int i,int j,int k)
```

AST · строки 198–202

```
199 Объявляет — double x=i*bx+j*bxy+k*bxz,y=j*by+k*byz,z=k*bz;
200 Объявляет — double rsq=x*x+y*y+z*z;
201 Возвращает unit_voro.plane_intersects(x,y,z,rsq)
```

<a id="sym-1428443"></a>

## voro::unitcell::unitcell

Source/Runtime/Experimental/Voronoi/Private/voro++/src/unitcell.hh, строка 48 · prototype

```
voro::unitcell::unitcell(double bx_,double bxy_,double by_,double bxz_,double byz_,double bz_)
```

[Разбор связанной реализации](symbols-1429.md#sym-1428437)

<a id="sym-1428444"></a>

## voro::unitcell::intersects_image

Source/Runtime/Experimental/Voronoi/Private/voro++/src/unitcell.hh, строка 49 · prototype

```
bool voro::unitcell::intersects_image(double dx,double dy,double dz,double & vol)
```

[Разбор связанной реализации](symbols-1429.md#sym-1428439)

<a id="sym-1428445"></a>

## voro::unitcell::images

Source/Runtime/Experimental/Voronoi/Private/voro++/src/unitcell.hh, строка 50 · prototype

```
void voro::unitcell::images(std::vector<int> & vi,std::vector<double> & vd)
```

[Разбор связанной реализации](symbols-1429.md#sym-1428440)

<a id="sym-1428446"></a>

## voro::unitcell::unit_voro_apply

Source/Runtime/Experimental/Voronoi/Private/voro++/src/unitcell.hh, строка 59 · prototype

```
void voro::unitcell::unit_voro_apply(int i,int j,int k)
```

[Разбор связанной реализации](symbols-1429.md#sym-1428438)

<a id="sym-1428447"></a>

## voro::unitcell::unit_voro_intersect

Source/Runtime/Experimental/Voronoi/Private/voro++/src/unitcell.hh, строка 60 · prototype

```
bool voro::unitcell::unit_voro_intersect(int l)
```

[Разбор связанной реализации](symbols-1429.md#sym-1428441)

<a id="sym-1428448"></a>

## voro::unitcell::unit_voro_test

Source/Runtime/Experimental/Voronoi/Private/voro++/src/unitcell.hh, строка 61 · prototype

```
bool voro::unitcell::unit_voro_test(int i,int j,int k)
```

[Разбор связанной реализации](symbols-1429.md#sym-1428442)

<a id="sym-1428449"></a>

## voro::voro_base::voro_base

Source/Runtime/Experimental/Voronoi/Private/voro++/src/v_base.cc, строка 26 · function

```
voro::voro_base::voro_base(int nx_,int ny_,int nz_,double boxx_,double boxy_,double boxz_)
```

AST · строки 26–72

```
26 Инициализирует — : nx(nx_), ny(ny_), nz(nz_), nxy(nx_*ny_), nxyz(nxy*nz_), boxx(boxx_), boxy(boxy_), boxz(boxz_), xsp(1/boxx_), ysp(1/boxy_), zsp(1/boxz_), mrad(new double[wl_hgridcu*wl_seq_length])
29 Объявляет — const unsigned int b1=1<<21,b2=1<<22,b3=1<<24,b4=1<<25,b5=1<<27,b6=1<<28;
30 Объявляет — const double xstep=boxx/wl_fgrid,ystep=boxy/wl_fgrid,zstep=boxz/wl_fgrid;
31 Объявляет — int i,j,k,lx,ly,lz,q;
32 Объявляет — unsigned int f,*e=const_cast<unsigned int*> (wl);
33 Объявляет — double xlo,ylo,zlo,xhi,yhi,zhi,minr,*radp=mrad;
34 Цикл — for(zlo=0,zhi=zstep,lz=0;lz<wl_hgrid;zlo=zhi,zhi+=zstep,lz++)
35   Цикл — for(ylo=0,yhi=ystep,ly=0;ly<wl_hgrid;ylo=yhi,yhi+=ystep,ly++)
36     Цикл — for(xlo=0,xhi=xstep,lx=0;lx<wl_hgrid;xlo=xhi,xhi+=xstep,lx++)
37       Записывает в minr значение large_number
38       Цикл — for(q=e[0]+1;q<wl_seq_length;q++)
39         Записывает в f значение e[q]
40         Записывает в i значение (f&127)-64
41         Записывает в j значение (f>>7&127)-64
42         Записывает в k значение (f>>14&127)-64
43         Если ((f&b2)==b2)
44           Вызывает compute_minimum(minr,xlo,xhi,ylo,yhi,zlo,zhi,i-1,j,k)
45           Если ((f&b1)==0)
45             Вызывает compute_minimum(minr,xlo,xhi,ylo,yhi,zlo,zhi,i+1,j,k)
46         Иначе
46           Если ((f&b1)==b1)
46             Вызывает compute_minimum(minr,xlo,xhi,ylo,yhi,zlo,zhi,i+1,j,k)
47         Если ((f&b4)==b4)
48           Вызывает compute_minimum(minr,xlo,xhi,ylo,yhi,zlo,zhi,i,j-1,k)
49           Если ((f&b3)==0)
49             Вызывает compute_minimum(minr,xlo,xhi,ylo,yhi,zlo,zhi,i,j+1,k)
50         Иначе
50           Если ((f&b3)==b3)
50             Вызывает compute_minimum(minr,xlo,xhi,ylo,yhi,zlo,zhi,i,j+1,k)
51         Если ((f&b6)==b6)
52           Вызывает compute_minimum(minr,xlo,xhi,ylo,yhi,zlo,zhi,i,j,k-1)
53           Если ((f&b5)==0)
53             Вызывает compute_minimum(minr,xlo,xhi,ylo,yhi,zlo,zhi,i,j,k+1)
54         Иначе
54           Если ((f&b5)==b5)
54             Вызывает compute_minimum(minr,xlo,xhi,ylo,yhi,zlo,zhi,i,j,k+1)
56       Операция — q--
57       Цикл с условием — while(q>0)
58         Записывает в radp[q] значение minr
59         Записывает в f значение e[q]
60         Записывает в i значение (f&127)-64
61         Записывает в j значение (f>>7&127)-64
62         Записывает в k значение (f>>14&127)-64
63         Вызывает compute_minimum(minr,xlo,xhi,ylo,yhi,zlo,zhi,i,j,k)
64         Операция — q--
66       Записывает в *radp значение minr
67       Обновляет e операцией += с wl_seq_length
68       Обновляет radp операцией += с wl_seq_length
```

<a id="sym-1428450"></a>

## voro::voro_base::compute_minimum

Source/Runtime/Experimental/Voronoi/Private/voro++/src/v_base.cc, строка 84 · function

```
void voro::voro_base::compute_minimum(double & minr,double & xlo,double & xhi,double & ylo,double & yhi,double & zlo,double & zhi,int ti,int tj,int tk)
```

AST · строки 84–97

```
85 Объявляет — double radsq,temp;
86 Если (ti>0)
86   Записывает в temp значение boxx*ti-xhi
86   Записывает в radsq значение temp*temp
87 Иначе
87   Если (ti<0)
87     Записывает в temp значение xlo-boxx*(1+ti)
87     Записывает в radsq значение temp*temp
88   Иначе
88     Записывает в radsq значение 0
90 Если (tj>0)
90   Записывает в temp значение boxy*tj-yhi
90   Обновляет radsq операцией += с temp*temp
91 Иначе
91   Если (tj<0)
91     Записывает в temp значение ylo-boxy*(1+tj)
91     Обновляет radsq операцией += с temp*temp
93 Если (tk>0)
93   Записывает в temp значение boxz*tk-zhi
93   Обновляет radsq операцией += с temp*temp
94 Иначе
94   Если (tk<0)
94     Записывает в temp значение zlo-boxz*(1+tk)
94     Обновляет radsq операцией += с temp*temp
96 Если (radsq<minr)
96   Записывает в minr значение radsq
```

<a id="sym-1428451"></a>

## voro::voro_base::contains_neighbor

Source/Runtime/Experimental/Voronoi/Private/voro++/src/v_base.cc, строка 103 · function

```
bool voro::voro_base::contains_neighbor(const char * format) const
```

AST · строки 103–117

```
104 Объявляет — char *fmp=(const_cast<char*>(format));
107 Цикл с условием — while(*fmp!=0)
108   Если (*fmp=='%')
109     Операция — fmp++
110     Если (*fmp=='n')
110       Возвращает true
111     Иначе
111       Если (*fmp==0)
111         Возвращает false
113   Операция — fmp++
116 Возвращает false
```

<a id="sym-1428452"></a>

## voro::voro_base::contains_neighbor

Source/Runtime/Experimental/Voronoi/Private/voro++/src/v_base.hh, строка 61 · prototype

```
bool voro::voro_base::contains_neighbor(const char * format) const
```

[Разбор связанной реализации](symbols-1429.md#sym-1428451)

<a id="sym-1428453"></a>

## voro::voro_base::voro_base

Source/Runtime/Experimental/Voronoi/Private/voro++/src/v_base.hh, строка 62 · prototype

```
voro::voro_base::voro_base(int nx_,int ny_,int nz_,double boxx_,double boxy_,double boxz_)
```

[Разбор связанной реализации](symbols-1429.md#sym-1428449)

<a id="sym-1428454"></a>

## voro::voro_base::voro_base

Source/Runtime/Experimental/Voronoi/Private/voro++/src/v_base.hh, строка 63 · prototype

```
voro::voro_base::voro_base(const voro_base & Other)
```

Явное объявление · строки 63–63

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1428455"></a>

## voro::voro_base::operator =

Source/Runtime/Experimental/Voronoi/Private/voro++/src/v_base.hh, строка 64 · prototype

```
voro_base & voro::voro_base::operator =(const voro_base & Other)
```

Явное объявление · строки 64–64

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1428456"></a>

## voro::voro_base::voro_base

Source/Runtime/Experimental/Voronoi/Private/voro++/src/v_base.hh, строка 65 · function

```
voro::voro_base::voro_base(voro_base && Other)
```

AST · строки 65–69

```
65 Инициализирует — : nx(Other.nx), ny(Other.ny), nz(Other.nz), nxy(Other.nxy), nxyz(Other.nxyz), boxx(Other.boxx), boxy(Other.boxy), boxz(Other.boxz), xsp(Other.xsp), ysp(Other.ysp), zsp(Other.zsp), mrad(Other.mrad)
68 Записывает в Other.mrad значение nullptr
```

<a id="sym-1428457"></a>

## voro::voro_base::operator =

Source/Runtime/Experimental/Voronoi/Private/voro++/src/v_base.hh, строка 71 · prototype

```
voro_base & voro::voro_base::operator =(voro_base && Other)
```

Явное объявление · строки 71–71

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1428458"></a>

## voro::voro_base::~voro_base

Source/Runtime/Experimental/Voronoi/Private/voro++/src/v_base.hh, строка 73 · function

```
voro::voro_base::~voro_base()
```

AST · строки 73–73

```
73 Операция — delete [] mrad
```

<a id="sym-1428459"></a>

## voro::voro_base::step_int

Source/Runtime/Experimental/Voronoi/Private/voro++/src/v_base.hh, строка 80 · function

```
int voro::voro_base::step_int(double a) const
```

AST · строки 80–80

```
80 Возвращает a<0?int(a)-1:int(a)
```

<a id="sym-1428460"></a>

## voro::voro_base::step_mod

Source/Runtime/Experimental/Voronoi/Private/voro++/src/v_base.hh, строка 87 · function

```
int voro::voro_base::step_mod(int a,int b) const
```

AST · строки 87–87

```
87 Возвращает a>=0?a%b:b-1-(b-1-a)%b
```

<a id="sym-1428461"></a>

## voro::voro_base::step_div

Source/Runtime/Experimental/Voronoi/Private/voro++/src/v_base.hh, строка 94 · function

```
int voro::voro_base::step_div(int a,int b) const
```

AST · строки 94–94

```
94 Возвращает a>=0?a/b:-1+(a+1)/b
```

<a id="sym-1428462"></a>

## voro::voro_base::compute_minimum

Source/Runtime/Experimental/Voronoi/Private/voro++/src/v_base.hh, строка 96 · prototype

```
void voro::voro_base::compute_minimum(double & minr,double & xlo,double & xhi,double & ylo,double & yhi,double & zlo,double & zhi,int ti,int tj,int tk)
```

[Разбор связанной реализации](symbols-1429.md#sym-1428450)

<a id="sym-1428463"></a>

## voro::voro_compute::voro_compute

Source/Runtime/Experimental/Voronoi/Private/voro++/src/v_compute.cc, строка 25 · function

```
voro::voro_compute::voro_compute(c_class & con_,int hx_,int hy_,int hz_)
```

AST · строки 25–33

```
25 Инициализирует — : con(con_), boxx(con_.boxx), boxy(con_.boxy), boxz(con_.boxz), xsp(con_.xsp), ysp(con_.ysp), zsp(con_.zsp), hx(hx_), hy(hy_), hz(hz_), hxy(hx_*hy_), hxyz(hxy*hz_), ps(con_.ps), id(con_.id), p(con_.p), co(con_.co), bxsq(boxx*boxx+boxy*boxy+boxz*boxz), mv(0), qu_size(3*(3+hxy+hz*(hx+hy))), wl(con_.wl), mrad(con_.mrad), mask(new unsigned int[hxyz]), qu(new int[qu_size]), qu_l(qu+qu_size)
32 Вызывает reset_mask()
```

<a id="sym-1428464"></a>

## voro::voro_compute::scan_all

Source/Runtime/Experimental/Voronoi/Private/voro++/src/v_compute.cc, строка 49 · function

```
void voro::voro_compute::scan_all(int ijk,double x,double y,double z,int di,int dj,int dk,particle_record & w,double & mrs)
```

AST · строки 49–59

```
50 Объявляет — double x1,y1,z1,rs;
50 Объявляет — bool in_block=false;
51 Цикл — for(int l=0;l<co[ijk];l++)
52   Записывает в x1 значение p[ijk][ps*l]-x
53   Записывает в y1 значение p[ijk][ps*l+1]-y
54   Записывает в z1 значение p[ijk][ps*l+2]-z
55   Записывает в rs значение con.r_current_sub(x1*x1+y1*y1+z1*z1,ijk,l)
56   Если (rs<mrs)
56     Записывает в mrs значение rs
56     Записывает в w.l значение l
56     Записывает в in_block значение true
58 Если (in_block)
58   Записывает в w.ijk значение ijk
58   Записывает в w.di значение di
58   Операция — w.dj=dj,w.dk=dk
```

<a id="sym-1428465"></a>

## voro::voro_compute::find_voronoi_cell

Source/Runtime/Experimental/Voronoi/Private/voro++/src/v_compute.cc, строка 73 · function

```
void voro::voro_compute::find_voronoi_cell(double x,double y,double z,int ci,int cj,int ck,int ijk,particle_record & w,double & mrs)
```

AST · строки 73–230

```
74 Объявляет — double qx=0,qy=0,qz=0,rs;
75 Объявляет — int i,j,k,di,dj,dk,ei,ej,ek,f,g,disp;
76 Объявляет — double fx,fy,fz,mxs,mys,mzs,*radp;
77 Объявляет — unsigned int q,*e,*mijk;
80 Записывает в w.ijk значение -1
80 Записывает в mrs значение large_number
82 Вызывает con.initialize_search(ci,cj,ck,ijk,i,j,k,disp)
85 Вызывает scan_all(ijk,x,y,z,0,0,0,w,mrs)
90 Объявляет — unsigned int m1,m2;
91 Вызывает con.frac_pos(x,y,z,ci,cj,ck,fx,fy,fz)
92 Записывает в di значение int(fx*xsp*wl_fgrid)
92 Записывает в dj значение int(fy*ysp*wl_fgrid)
92 Записывает в dk значение int(fz*zsp*wl_fgrid)
101 Если (di>=wl_hgrid)
102   Записывает в mxs значение boxx-fx
103   Записывает в m1 значение 127+(3<<21)
103   Записывает в m2 значение 1+(1<<21)
103   Записывает в di значение wl_fgrid-1-di
103   Если (di<0)
103     Записывает в di значение 0
104 Иначе
104   Записывает в m1 значение m2=0
104   Записывает в mxs значение fx
105 Если (dj>=wl_hgrid)
106   Записывает в mys значение boxy-fy
107   Обновляет m1 операцией |= с (127<<7)+(3<<24)
107   Обновляет m2 операцией |= с (1<<7)+(1<<24)
107   Записывает в dj значение wl_fgrid-1-dj
107   Если (dj<0)
107     Записывает в dj значение 0
108 Иначе
108   Записывает в mys значение fy
109 Если (dk>=wl_hgrid)
110   Записывает в mzs значение boxz-fz
111   Обновляет m1 операцией |= с (127<<14)+(3<<27)
111   Обновляет m2 операцией |= с (1<<14)+(1<<27)
111   Записывает в dk значение wl_fgrid-1-dk
111   Если (dk<0)
111     Записывает в dk значение 0
112 Иначе
112   Записывает в mzs значение fz
116 Записывает в rs значение con.r_max_add(mrs)
117 Если (mxs*mxs>rs&&mys*mys>rs&&mzs*mzs>rs)
117   Завершает вызов без значения
121 Записывает в ijk значение di+wl_hgrid*(dj+wl_hgrid*dk)
122 Записывает в radp значение mrad+ijk*wl_seq_length
123 Записывает в e значение (const_cast<unsigned int*> (wl))+ijk*wl_seq_length
127 Записывает в f значение e[0]
127 Записывает в g значение 0
128 Тело цикла — do
132   Если (con.r_max_add(mrs)<radp[g])
132     Завершает вызов без значения
133   Операция — g++
138   Записывает в q значение e[g]
138   Обновляет q операцией ^= с m1
138   Обновляет q операцией += с m2
139   Записывает в di значение q&127
139   Обновляет di операцией -= с 64
140   Записывает в dj значение (q>>7)&127
140   Обновляет dj операцией -= с 64
141   Записывает в dk значение (q>>14)&127
141   Обновляет dk операцией -= с 64
144   Записывает в ei значение di+i
144   Если (ei<0||ei>=hx)
144     Переходит к следующей итерации — continue;
145   Записывает в ej значение dj+j
145   Если (ej<0||ej>=hy)
145     Переходит к следующей итерации — continue;
146   Записывает в ek значение dk+k
146   Если (ek<0||ek>=hz)
146     Переходит к следующей итерации — continue;
153   Если (compute_min_radius(di,dj,dk,fx,fy,fz,mrs))
153     Переходит к следующей итерации — continue;
157   Записывает в ijk значение con.region_index(ci,cj,ck,ei,ej,ek,qx,qy,qz,disp)
163   Вызывает scan_all(ijk,x-qx,y-qy,z-qz,di,dj,dk,w,mrs)
128 Условие продолжения — (g<f)
167 Операция — mv++
168 Если (mv==0)
168   Вызывает reset_mask()
168   Записывает в mv значение 1
169 Объявляет — int *qu_s=qu,*qu_e=qu;
171 Цикл с условием — while(g<wl_seq_length-1)
175   Если (con.r_max_add(mrs)<radp[g])
175     Завершает вызов без значения
176   Операция — g++
181   Записывает в q значение e[g]
181   Обновляет q операцией ^= с m1
181   Обновляет q операцией += с m2
182   Записывает в di значение q&127
182   Обновляет di операцией -= с 64
183   Записывает в dj значение (q>>7)&127
183   Обновляет dj операцией -= с 64
184   Записывает в dk значение (q>>14)&127
184   Обновляет dk операцией -= с 64
189   Записывает в ei значение di+i
189   Если (ei<0||ei>=hx)
189     Переходит к следующей итерации — continue;
190   Записывает в ej значение dj+j
190   Если (ej<0||ej>=hy)
190     Переходит к следующей итерации — continue;
191   Записывает в ek значение dk+k
191   Если (ek<0||ek>=hz)
191     Переходит к следующей итерации — continue;
192   Записывает в mijk значение mask+ei+hx*(ej+hy*ek)
193   Записывает в *mijk значение mv
197   Если (compute_min_radius(di,dj,dk,fx,fy,fz,mrs))
197     Переходит к следующей итерации — continue;
201   Записывает в ijk значение con.region_index(ci,cj,ck,ei,ej,ek,qx,qy,qz,disp)
202   Вызывает scan_all(ijk,x-qx,y-qy,z-qz,di,dj,dk,w,mrs)
204   Если (qu_e>qu_l-18)
204     Вызывает add_list_memory(qu_s,qu_e)
205   Вызывает scan_bits_mask_add(q,mijk,ei,ej,ek,qu_e)
209 Если (con.r_max_add(mrs)<radp[g])
209   Завершает вызов без значения
214 Цикл с условием — while(qu_s!=qu_e)
217   Если (qu_s==qu_l)
217     Записывает в qu_s значение qu
218   Записывает в ei значение *(qu_s++)
218   Записывает в ej значение *(qu_s++)
218   Записывает в ek значение *(qu_s++)
219   Записывает в di значение ei-i
219   Записывает в dj значение ej-j
219   Записывает в dk значение ek-k
220   Если (compute_min_radius(di,dj,dk,fx,fy,fz,mrs))
220     Переходит к следующей итерации — continue;
222   Записывает в ijk значение con.region_index(ci,cj,ck,ei,ej,ek,qx,qy,qz,disp)
223   Вызывает scan_all(ijk,x-qx,y-qy,z-qz,di,dj,dk,w,mrs)
227   Если ((qu_s<=qu_e?(qu_l-qu_e)+(qu_s-qu):qu_s-qu_e)<18)
227     Вызывает add_list_memory(qu_s,qu_e)
228   Вызывает add_to_mask(ei,ej,ek,qu_e)
```

<a id="sym-1428466"></a>

## voro::voro_compute::add_to_mask

Source/Runtime/Experimental/Voronoi/Private/voro++/src/v_compute.cc, строка 238 · function

```
void voro::voro_compute::add_to_mask(int ei,int ej,int ek,int * & qu_e)
```

AST · строки 238–246

```
239 Объявляет — unsigned int *mijk=mask+ei+hx*(ej+hy*ek);
240 Если (ek>0)
240   Если (*(mijk-hxy)!=mv)
240     Если (qu_e==qu_l)
240       Записывает в qu_e значение qu
240     Записывает в *(mijk-hxy) значение mv
240     Записывает в *(qu_e++) значение ei
240     Записывает в *(qu_e++) значение ej
240     Записывает в *(qu_e++) значение ek-1
241 Если (ej>0)
241   Если (*(mijk-hx)!=mv)
241     Если (qu_e==qu_l)
241       Записывает в qu_e значение qu
241     Записывает в *(mijk-hx) значение mv
241     Записывает в *(qu_e++) значение ei
241     Записывает в *(qu_e++) значение ej-1
241     Записывает в *(qu_e++) значение ek
242 Если (ei>0)
242   Если (*(mijk-1)!=mv)
242     Если (qu_e==qu_l)
242       Записывает в qu_e значение qu
242     Записывает в *(mijk-1) значение mv
242     Записывает в *(qu_e++) значение ei-1
242     Записывает в *(qu_e++) значение ej
242     Записывает в *(qu_e++) значение ek
243 Если (ei<hx-1)
243   Если (*(mijk+1)!=mv)
243     Если (qu_e==qu_l)
243       Записывает в qu_e значение qu
243     Записывает в *(mijk+1) значение mv
243     Записывает в *(qu_e++) значение ei+1
243     Записывает в *(qu_e++) значение ej
243     Записывает в *(qu_e++) значение ek
244 Если (ej<hy-1)
244   Если (*(mijk+hx)!=mv)
244     Если (qu_e==qu_l)
244       Записывает в qu_e значение qu
244     Записывает в *(mijk+hx) значение mv
244     Записывает в *(qu_e++) значение ei
244     Записывает в *(qu_e++) значение ej+1
244     Записывает в *(qu_e++) значение ek
245 Если (ek<hz-1)
245   Если (*(mijk+hxy)!=mv)
245     Если (qu_e==qu_l)
245       Записывает в qu_e значение qu
245     Записывает в *(mijk+hxy) значение mv
245     Записывает в *(qu_e++) значение ei
245     Записывает в *(qu_e++) значение ej
245     Записывает в *(qu_e++) значение ek+1
```

<a id="sym-1428467"></a>

## voro::voro_compute::scan_bits_mask_add

Source/Runtime/Experimental/Voronoi/Private/voro++/src/v_compute.cc, строка 252 · function

```
void voro::voro_compute::scan_bits_mask_add(unsigned int q,unsigned int * mijk,int ei,int ej,int ek,int * & qu_e)
```

AST · строки 252–266

```
253 Объявляет — const unsigned int b1=1<<21,b2=1<<22,b3=1<<24,b4=1<<25,b5=1<<27,b6=1<<28;
254 Если ((q&b2)==b2)
255   Если (ei>0)
255     Записывает в *(mijk-1) значение mv
255     Записывает в *(qu_e++) значение ei-1
255     Записывает в *(qu_e++) значение ej
255     Записывает в *(qu_e++) значение ek
256   Если ((q&b1)==0&&ei<hx-1)
256     Записывает в *(mijk+1) значение mv
256     Записывает в *(qu_e++) значение ei+1
256     Записывает в *(qu_e++) значение ej
256     Записывает в *(qu_e++) значение ek
257 Иначе
257   Если ((q&b1)==b1&&ei<hx-1)
257     Записывает в *(mijk+1) значение mv
257     Записывает в *(qu_e++) значение ei+1
257     Записывает в *(qu_e++) значение ej
257     Записывает в *(qu_e++) значение ek
258 Если ((q&b4)==b4)
259   Если (ej>0)
259     Записывает в *(mijk-hx) значение mv
259     Записывает в *(qu_e++) значение ei
259     Записывает в *(qu_e++) значение ej-1
259     Записывает в *(qu_e++) значение ek
260   Если ((q&b3)==0&&ej<hy-1)
260     Записывает в *(mijk+hx) значение mv
260     Записывает в *(qu_e++) значение ei
260     Записывает в *(qu_e++) значение ej+1
260     Записывает в *(qu_e++) значение ek
261 Иначе
261   Если ((q&b3)==b3&&ej<hy-1)
261     Записывает в *(mijk+hx) значение mv
261     Записывает в *(qu_e++) значение ei
261     Записывает в *(qu_e++) значение ej+1
261     Записывает в *(qu_e++) значение ek
262 Если ((q&b6)==b6)
263   Если (ek>0)
263     Записывает в *(mijk-hxy) значение mv
263     Записывает в *(qu_e++) значение ei
263     Записывает в *(qu_e++) значение ej
263     Записывает в *(qu_e++) значение ek-1
264   Если ((q&b5)==0&&ek<hz-1)
264     Записывает в *(mijk+hxy) значение mv
264     Записывает в *(qu_e++) значение ei
264     Записывает в *(qu_e++) значение ej
264     Записывает в *(qu_e++) значение ek+1
265 Иначе
265   Если ((q&b5)==b5&&ek<hz-1)
265     Записывает в *(mijk+hxy) значение mv
265     Записывает в *(qu_e++) значение ei
265     Записывает в *(qu_e++) значение ej
265     Записывает в *(qu_e++) значение ek+1
```

<a id="sym-1428468"></a>

## voro::voro_compute::compute_cell

Source/Runtime/Experimental/Voronoi/Private/voro++/src/v_compute.cc, строка 293 · function

```
bool voro::voro_compute::compute_cell(v_cell & c,int ijk,int s,int ci,int cj,int ck)
```

AST · строки 293–624

```
294 Объявляет — static const int count_list[8]={7,11,15,19,26,35,45,59},*count_e=count_list+8;
295 Объявляет — double x,y,z,x1,y1,z1,qx=0,qy=0,qz=0;
296 Объявляет — double xlo,ylo,zlo,xhi,yhi,zhi,x2,y2,z2,rs;
297 Объявляет — int i,j,k,di,dj,dk,ei,ej,ek,f,g,l,disp;
298 Объявляет — double fx,fy,fz,gxs,gys,gzs,*radp;
299 Объявляет — unsigned int q,*e,*mijk;
301 Если (!con.initialize_voronoicell(c,ijk,s,ci,cj,ck,i,j,k,x,y,z,disp))
301   Возвращает false
302 Объявляет — typename c_class::radius_info radi;
303 Вызывает con.r_init(ijk,s,radi)
306 Объявляет — double crs,mrs;
308 Объявляет — int next_count=3,*count_p=(const_cast<int*> (count_list));
311 Цикл — for(l=0;l<s;l++)
312   Записывает в x1 значение p[ijk][ps*l]-x
313   Записывает в y1 значение p[ijk][ps*l+1]-y
314   Записывает в z1 значение p[ijk][ps*l+2]-z
315   Записывает в rs значение con.r_scale(x1*x1+y1*y1+z1*z1,ijk,l,radi)
316   Если (!c.nplane(x1,y1,z1,rs,id[ijk][l]))
316     Возвращает false
318 Операция — l++
319 Цикл с условием — while(l<co[ijk])
320   Записывает в x1 значение p[ijk][ps*l]-x
321   Записывает в y1 значение p[ijk][ps*l+1]-y
322   Записывает в z1 значение p[ijk][ps*l+2]-z
323   Записывает в rs значение con.r_scale(x1*x1+y1*y1+z1*z1,ijk,l,radi)
324   Если (!c.nplane(x1,y1,z1,rs,id[ijk][l]))
324     Возвращает false
325   Операция — l++
331 Записывает в mrs значение c.max_radius_squared()
336 Объявляет — unsigned int m1,m2;
337 Вызывает con.frac_pos(x,y,z,ci,cj,ck,fx,fy,fz)
338 Записывает в di значение int(fx*xsp*wl_fgrid)
338 Записывает в dj значение int(fy*ysp*wl_fgrid)
338 Записывает в dk значение int(fz*zsp*wl_fgrid)
347 Если (di>=wl_hgrid)
348   Записывает в gxs значение fx
349   Записывает в m1 значение 127+(3<<21)
349   Записывает в m2 значение 1+(1<<21)
349   Записывает в di значение wl_fgrid-1-di
349   Если (di<0)
349     Записывает в di значение 0
350 Иначе
350   Записывает в m1 значение m2=0
350   Записывает в gxs значение boxx-fx
351 Если (dj>=wl_hgrid)
352   Записывает в gys значение fy
353   Обновляет m1 операцией |= с (127<<7)+(3<<24)
353   Обновляет m2 операцией |= с (1<<7)+(1<<24)
353   Записывает в dj значение wl_fgrid-1-dj
353   Если (dj<0)
353     Записывает в dj значение 0
354 Иначе
354   Записывает в gys значение boxy-fy
355 Если (dk>=wl_hgrid)
356   Записывает в gzs значение fz
357   Обновляет m1 операцией |= с (127<<14)+(3<<27)
357   Обновляет m2 операцией |= с (1<<14)+(1<<27)
357   Записывает в dk значение wl_fgrid-1-dk
357   Если (dk<0)
357     Записывает в dk значение 0
358 Иначе
358   Записывает в gzs значение boxz-fz
359 Обновляет gxs операцией *= с gxs
359 Обновляет gys операцией *= с gys
359 Обновляет gzs операцией *= с gzs
363 Записывает в ijk значение di+wl_hgrid*(dj+wl_hgrid*dk)
364 Записывает в radp значение mrad+ijk*wl_seq_length
365 Записывает в e значение (const_cast<unsigned int*> (wl))+ijk*wl_seq_length
369 Записывает в f значение e[0]
369 Записывает в g значение 0
370 Тело цикла — do
374   Если (g==next_count)
375     Записывает в mrs значение c.max_radius_squared()
376     Если (count_p!=count_e)
376       Записывает в next_count значение *(count_p++)
381   Если (con.r_ctest(radp[g],mrs,radi))
381     Возвращает true
382   Операция — g++
387   Записывает в q значение e[g]
387   Обновляет q операцией ^= с m1
387   Обновляет q операцией += с m2
388   Записывает в di значение q&127
388   Обновляет di операцией -= с 64
389   Записывает в dj значение (q>>7)&127
389   Обновляет dj операцией -= с 64
390   Записывает в dk значение (q>>14)&127
390   Обновляет dk операцией -= с 64
393   Записывает в ei значение di+i
393   Если (ei<0||ei>=hx)
393     Переходит к следующей итерации — continue;
394   Записывает в ej значение dj+j
394   Если (ej<0||ej>=hy)
394     Переходит к следующей итерации — continue;
395   Записывает в ek значение dk+k
395   Если (ek<0||ek>=hz)
395     Переходит к следующей итерации — continue;
402   Если (compute_min_max_radius(di,dj,dk,fx,fy,fz,gxs,gys,gzs,crs,mrs,radi))
402     Переходит к следующей итерации — continue;
406   Записывает в ijk значение con.region_index(ci,cj,ck,ei,ej,ek,qx,qy,qz,disp)
412   Если (co[ijk]>0)
413     Записывает в l значение 0
413     Записывает в x2 значение x-qx
413     Записывает в y2 значение y-qy
413     Записывает в z2 значение z-qz
414     Если (!con.r_ctest(crs,mrs,radi))
415       Тело цикла — do
416         Записывает в x1 значение p[ijk][ps*l]-x2
417         Записывает в y1 значение p[ijk][ps*l+1]-y2
418         Записывает в z1 значение p[ijk][ps*l+2]-z2
419         Записывает в rs значение con.r_scale(x1*x1+y1*y1+z1*z1,ijk,l,radi)
420         Если (!c.nplane(x1,y1,z1,rs,id[ijk][l]))
420           Возвращает false
421         Операция — l++
415       Условие продолжения — (l<co[ijk])
423     Иначе
424       Тело цикла — do
425         Записывает в x1 значение p[ijk][ps*l]-x2
426         Записывает в y1 значение p[ijk][ps*l+1]-y2
427         Записывает в z1 значение p[ijk][ps*l+2]-z2
428         Записывает в rs значение x1*x1+y1*y1+z1*z1
429         Если (con.r_scale_check(rs,mrs,ijk,l,radi)&&!c.nplane(x1,y1,z1,rs,id[ijk][l]))
429           Возвращает false
430         Операция — l++
424       Условие продолжения — (l<co[ijk])
370 Условие продолжения — (g<f)
446 Операция — mv++
447 Если (mv==0)
447   Вызывает reset_mask()
447   Записывает в mv значение 1
450 Объявляет — int *qu_s=qu,*qu_e=qu;
452 Цикл с условием — while(g<wl_seq_length-1)
456   Если (g==next_count)
457     Записывает в mrs значение c.max_radius_squared()
458     Если (count_p!=count_e)
458       Записывает в next_count значение *(count_p++)
463   Если (con.r_ctest(radp[g],mrs,radi))
463     Возвращает true
464   Операция — g++
469   Записывает в q значение e[g]
469   Обновляет q операцией ^= с m1
469   Обновляет q операцией += с m2
470   Записывает в di значение q&127
470   Обновляет di операцией -= с 64
471   Записывает в dj значение (q>>7)&127
471   Обновляет dj операцией -= с 64
472   Записывает в dk значение (q>>14)&127
472   Обновляет dk операцией -= с 64
477   Записывает в ei значение di+i
477   Если (ei<0||ei>=hx)
477     Переходит к следующей итерации — continue;
478   Записывает в ej значение dj+j
478   Если (ej<0||ej>=hy)
478     Переходит к следующей итерации — continue;
479   Записывает в ek значение dk+k
479   Если (ek<0||ek>=hz)
479     Переходит к следующей итерации — continue;
480   Записывает в mijk значение mask+ei+hx*(ej+hy*ek)
481   Записывает в *mijk значение mv
488   Если (compute_min_max_radius(di,dj,dk,fx,fy,fz,gxs,gys,gzs,crs,mrs,radi))
488     Переходит к следующей итерации — continue;
492   Записывает в ijk значение con.region_index(ci,cj,ck,ei,ej,ek,qx,qy,qz,disp)
498   Если (co[ijk]>0)
499     Записывает в l значение 0
499     Записывает в x2 значение x-qx
499     Записывает в y2 значение y-qy
499     Записывает в z2 значение z-qz
500     Если (!con.r_ctest(crs,mrs,radi))
501       Тело цикла — do
502         Записывает в x1 значение p[ijk][ps*l]-x2
503         Записывает в y1 значение p[ijk][ps*l+1]-y2
504         Записывает в z1 значение p[ijk][ps*l+2]-z2
505         Записывает в rs значение con.r_scale(x1*x1+y1*y1+z1*z1,ijk,l,radi)
506         Если (!c.nplane(x1,y1,z1,rs,id[ijk][l]))
506           Возвращает false
507         Операция — l++
501       Условие продолжения — (l<co[ijk])
509     Иначе
510       Тело цикла — do
511         Записывает в x1 значение p[ijk][ps*l]-x2
512         Записывает в y1 значение p[ijk][ps*l+1]-y2
513         Записывает в z1 значение p[ijk][ps*l+2]-z2
514         Записывает в rs значение x1*x1+y1*y1+z1*z1
515         Если (con.r_scale_check(rs,mrs,ijk,l,radi)&&!c.nplane(x1,y1,z1,rs,id[ijk][l]))
515           Возвращает false
516         Операция — l++
510       Условие продолжения — (l<co[ijk])
523   Если (qu_e>qu_l-18)
523     Вызывает add_list_memory(qu_s,qu_e)
528   Вызывает scan_bits_mask_add(q,mijk,ei,ej,ek,qu_e)
532 Если (con.r_ctest(radp[g],mrs,radi))
532   Возвращает true
537 Цикл с условием — while(qu_s!=qu_e)
541   Если (qu_s==qu_l)
541     Записывает в qu_s значение qu
545   Записывает в ei значение *(qu_s++)
545   Записывает в ej значение *(qu_s++)
545   Записывает в ek значение *(qu_s++)
546   Записывает в xlo значение (ei-i)*boxx-fx
546   Записывает в xhi значение xlo+boxx
547   Записывает в ylo значение (ej-j)*boxy-fy
547   Записывает в yhi значение ylo+boxy
548   Записывает в zlo значение (ek-k)*boxz-fz
548   Записывает в zhi значение zlo+boxz
552   Если (ei>i)
553     Если (ej>j)
554       Если (ek>k)
554         Если (corner_test(c,xlo,ylo,zlo,xhi,yhi,zhi,radi))
554           Переходит к следующей итерации — continue;
555       Иначе
555         Если (ek<k)
555           Если (corner_test(c,xlo,ylo,zhi,xhi,yhi,zlo,radi))
555             Переходит к следующей итерации — continue;
556         Иначе
556           Если (edge_z_test(c,xlo,ylo,zlo,xhi,yhi,zhi,radi))
556             Переходит к следующей итерации — continue;
557     Иначе
557       Если (ej<j)
558         Если (ek>k)
558           Если (corner_test(c,xlo,yhi,zlo,xhi,ylo,zhi,radi))
558             Переходит к следующей итерации — continue;
559         Иначе
559           Если (ek<k)
559             Если (corner_test(c,xlo,yhi,zhi,xhi,ylo,zlo,radi))
559               Переходит к следующей итерации — continue;
560           Иначе
560             Если (edge_z_test(c,xlo,yhi,zlo,xhi,ylo,zhi,radi))
560               Переходит к следующей итерации — continue;
561       Иначе
562         Если (ek>k)
562           Если (edge_y_test(c,xlo,ylo,zlo,xhi,yhi,zhi,radi))
562             Переходит к следующей итерации — continue;
563         Иначе
563           Если (ek<k)
563             Если (edge_y_test(c,xlo,ylo,zhi,xhi,yhi,zlo,radi))
563               Переходит к следующей итерации — continue;
564           Иначе
564             Если (face_x_test(c,xlo,ylo,zlo,yhi,zhi,radi))
564               Переходит к следующей итерации — continue;
566   Иначе
566     Если (ei<i)
567       Если (ej>j)
568         Если (ek>k)
568           Если (corner_test(c,xhi,ylo,zlo,xlo,yhi,zhi,radi))
568             Переходит к следующей итерации — continue;
569         Иначе
569           Если (ek<k)
569             Если (corner_test(c,xhi,ylo,zhi,xlo,yhi,zlo,radi))
569               Переходит к следующей итерации — continue;
570           Иначе
570             Если (edge_z_test(c,xhi,ylo,zlo,xlo,yhi,zhi,radi))
570               Переходит к следующей итерации — continue;
571       Иначе
571         Если (ej<j)
572           Если (ek>k)
572             Если (corner_test(c,xhi,yhi,zlo,xlo,ylo,zhi,radi))
572               Переходит к следующей итерации — continue;
573           Иначе
573             Если (ek<k)
573               Если (corner_test(c,xhi,yhi,zhi,xlo,ylo,zlo,radi))
573                 Переходит к следующей итерации — continue;
574             Иначе
574               Если (edge_z_test(c,xhi,yhi,zlo,xlo,ylo,zhi,radi))
574                 Переходит к следующей итерации — continue;
575         Иначе
576           Если (ek>k)
576             Если (edge_y_test(c,xhi,ylo,zlo,xlo,yhi,zhi,radi))
576               Переходит к следующей итерации — continue;
577           Иначе
577             Если (ek<k)
577               Если (edge_y_test(c,xhi,ylo,zhi,xlo,yhi,zlo,radi))
577                 Переходит к следующей итерации — continue;
578             Иначе
578               Если (face_x_test(c,xhi,ylo,zlo,yhi,zhi,radi))
578                 Переходит к следующей итерации — continue;
580     Иначе
581       Если (ej>j)
582         Если (ek>k)
582           Если (edge_x_test(c,xlo,ylo,zlo,xhi,yhi,zhi,radi))
582             Переходит к следующей итерации — continue;
583         Иначе
583           Если (ek<k)
583             Если (edge_x_test(c,xlo,ylo,zhi,xhi,yhi,zlo,radi))
583               Переходит к следующей итерации — continue;
584           Иначе
584             Если (face_y_test(c,xlo,ylo,zlo,xhi,zhi,radi))
584               Переходит к следующей итерации — continue;
585       Иначе
585         Если (ej<j)
586           Если (ek>k)
586             Если (edge_x_test(c,xlo,yhi,zlo,xhi,ylo,zhi,radi))
586               Переходит к следующей итерации — continue;
587           Иначе
587             Если (ek<k)
587               Если (edge_x_test(c,xlo,yhi,zhi,xhi,ylo,zlo,radi))
587                 Переходит к следующей итерации — continue;
588             Иначе
588               Если (face_y_test(c,xlo,yhi,zlo,xhi,zhi,radi))
588                 Переходит к следующей итерации — continue;
589         Иначе
590           Если (ek>k)
590             Если (face_z_test(c,xlo,ylo,zlo,xhi,yhi,radi))
590               Переходит к следующей итерации — continue;
591           Иначе
591             Если (ek<k)
591               Если (face_z_test(c,xlo,ylo,zhi,xhi,yhi,radi))
591                 Переходит к следующей итерации — continue;
592             Иначе
592               Вызывает voro_fatal_error("Compute cell routine revisiting central block, which should never\nhappen.",VOROPP_INTERNAL_ERROR)
598   Записывает в ijk значение con.region_index(ci,cj,ck,ei,ej,ek,qx,qy,qz,disp)
603   Если (co[ijk]>0)
604     Записывает в l значение 0
604     Записывает в x2 значение x-qx
604     Записывает в y2 значение y-qy
604     Записывает в z2 значение z-qz
605     Тело цикла — do
606       Записывает в x1 значение p[ijk][ps*l]-x2
607       Записывает в y1 значение p[ijk][ps*l+1]-y2
608       Записывает в z1 значение p[ijk][ps*l+2]-z2
609       Записывает в rs значение con.r_scale(x1*x1+y1*y1+z1*z1,ijk,l,radi)
610       Если (!c.nplane(x1,y1,z1,rs,id[ijk][l]))
610         Возвращает false
611       Операция — l++
605     Условие продолжения — (l<co[ijk])
616   Если ((qu_s<=qu_e?(qu_l-qu_e)+(qu_s-qu):qu_s-qu_e)<18)
616     Вызывает add_list_memory(qu_s,qu_e)
620   Вызывает add_to_mask(ei,ej,ek,qu_e)
623 Возвращает true
```

<a id="sym-1428469"></a>

## voro::voro_compute::corner_test

Source/Runtime/Experimental/Voronoi/Private/voro++/src/v_compute.cc, строка 637 · function

```
bool voro::voro_compute::corner_test(v_cell & c,double xl,double yl,double zl,double xh,double yh,double zh,typename c_class::radius_info & radi) const
```

AST · строки 637–646

```
638 Вызывает con.r_prime(xl*xl+yl*yl+zl*zl,radi)
639 Если (c.plane_intersects_guess(xh,yl,zl,con.r_cutoff(xl*xh+yl*yl+zl*zl,radi)))
639   Возвращает false
640 Если (c.plane_intersects(xh,yh,zl,con.r_cutoff(xl*xh+yl*yh+zl*zl,radi)))
640   Возвращает false
641 Если (c.plane_intersects(xl,yh,zl,con.r_cutoff(xl*xl+yl*yh+zl*zl,radi)))
641   Возвращает false
642 Если (c.plane_intersects(xl,yh,zh,con.r_cutoff(xl*xl+yl*yh+zl*zh,radi)))
642   Возвращает false
643 Если (c.plane_intersects(xl,yl,zh,con.r_cutoff(xl*xl+yl*yl+zl*zh,radi)))
643   Возвращает false
644 Если (c.plane_intersects(xh,yl,zh,con.r_cutoff(xl*xh+yl*yl+zl*zh,radi)))
644   Возвращает false
645 Возвращает true
```

<a id="sym-1428470"></a>

## voro::voro_compute::edge_x_test

Source/Runtime/Experimental/Voronoi/Private/voro++/src/v_compute.cc, строка 662 · function

```
bool voro::voro_compute::edge_x_test(v_cell & c,double x0,double yl,double zl,double x1,double yh,double zh,typename c_class::radius_info & radi) const
```

AST · строки 662–671

```
663 Вызывает con.r_prime(yl*yl+zl*zl,radi)
664 Если (c.plane_intersects_guess(x0,yl,zh,con.r_cutoff(yl*yl+zl*zh,radi)))
664   Возвращает false
665 Если (c.plane_intersects(x1,yl,zh,con.r_cutoff(yl*yl+zl*zh,radi)))
665   Возвращает false
666 Если (c.plane_intersects(x1,yl,zl,con.r_cutoff(yl*yl+zl*zl,radi)))
666   Возвращает false
667 Если (c.plane_intersects(x0,yl,zl,con.r_cutoff(yl*yl+zl*zl,radi)))
667   Возвращает false
668 Если (c.plane_intersects(x0,yh,zl,con.r_cutoff(yl*yh+zl*zl,radi)))
668   Возвращает false
669 Если (c.plane_intersects(x1,yh,zl,con.r_cutoff(yl*yh+zl*zl,radi)))
669   Возвращает false
670 Возвращает true
```

<a id="sym-1428471"></a>

## voro::voro_compute::edge_y_test

Source/Runtime/Experimental/Voronoi/Private/voro++/src/v_compute.cc, строка 687 · function

```
bool voro::voro_compute::edge_y_test(v_cell & c,double xl,double y0,double zl,double xh,double y1,double zh,typename c_class::radius_info & radi) const
```

AST · строки 687–696

```
688 Вызывает con.r_prime(xl*xl+zl*zl,radi)
689 Если (c.plane_intersects_guess(xl,y0,zh,con.r_cutoff(xl*xl+zl*zh,radi)))
689   Возвращает false
690 Если (c.plane_intersects(xl,y1,zh,con.r_cutoff(xl*xl+zl*zh,radi)))
690   Возвращает false
691 Если (c.plane_intersects(xl,y1,zl,con.r_cutoff(xl*xl+zl*zl,radi)))
691   Возвращает false
692 Если (c.plane_intersects(xl,y0,zl,con.r_cutoff(xl*xl+zl*zl,radi)))
692   Возвращает false
693 Если (c.plane_intersects(xh,y0,zl,con.r_cutoff(xl*xh+zl*zl,radi)))
693   Возвращает false
694 Если (c.plane_intersects(xh,y1,zl,con.r_cutoff(xl*xh+zl*zl,radi)))
694   Возвращает false
695 Возвращает true
```

<a id="sym-1428472"></a>

## voro::voro_compute::edge_z_test

Source/Runtime/Experimental/Voronoi/Private/voro++/src/v_compute.cc, строка 711 · function

```
bool voro::voro_compute::edge_z_test(v_cell & c,double xl,double yl,double z0,double xh,double yh,double z1,typename c_class::radius_info & radi) const
```

AST · строки 711–720

```
712 Вызывает con.r_prime(xl*xl+yl*yl,radi)
713 Если (c.plane_intersects_guess(xl,yh,z0,con.r_cutoff(xl*xl+yl*yh,radi)))
713   Возвращает false
714 Если (c.plane_intersects(xl,yh,z1,con.r_cutoff(xl*xl+yl*yh,radi)))
714   Возвращает false
715 Если (c.plane_intersects(xl,yl,z1,con.r_cutoff(xl*xl+yl*yl,radi)))
715   Возвращает false
716 Если (c.plane_intersects(xl,yl,z0,con.r_cutoff(xl*xl+yl*yl,radi)))
716   Возвращает false
717 Если (c.plane_intersects(xh,yl,z0,con.r_cutoff(xl*xh+yl*yl,radi)))
717   Возвращает false
718 Если (c.plane_intersects(xh,yl,z1,con.r_cutoff(xl*xh+yl*yl,radi)))
718   Возвращает false
719 Возвращает true
```

<a id="sym-1428473"></a>

## voro::voro_compute::face_x_test

Source/Runtime/Experimental/Voronoi/Private/voro++/src/v_compute.cc, строка 734 · function

```
bool voro::voro_compute::face_x_test(v_cell & c,double xl,double y0,double z0,double y1,double z1,typename c_class::radius_info & radi) const
```

AST · строки 734–741

```
735 Вызывает con.r_prime(xl*xl,radi)
736 Если (c.plane_intersects_guess(xl,y0,z0,con.r_cutoff(xl*xl,radi)))
736   Возвращает false
737 Если (c.plane_intersects(xl,y0,z1,con.r_cutoff(xl*xl,radi)))
737   Возвращает false
738 Если (c.plane_intersects(xl,y1,z1,con.r_cutoff(xl*xl,radi)))
738   Возвращает false
739 Если (c.plane_intersects(xl,y1,z0,con.r_cutoff(xl*xl,radi)))
739   Возвращает false
740 Возвращает true
```

<a id="sym-1428474"></a>

## voro::voro_compute::face_y_test

Source/Runtime/Experimental/Voronoi/Private/voro++/src/v_compute.cc, строка 755 · function

```
bool voro::voro_compute::face_y_test(v_cell & c,double x0,double yl,double z0,double x1,double z1,typename c_class::radius_info & radi) const
```

AST · строки 755–762

```
756 Вызывает con.r_prime(yl*yl,radi)
757 Если (c.plane_intersects_guess(x0,yl,z0,con.r_cutoff(yl*yl,radi)))
757   Возвращает false
758 Если (c.plane_intersects(x0,yl,z1,con.r_cutoff(yl*yl,radi)))
758   Возвращает false
759 Если (c.plane_intersects(x1,yl,z1,con.r_cutoff(yl*yl,radi)))
759   Возвращает false
760 Если (c.plane_intersects(x1,yl,z0,con.r_cutoff(yl*yl,radi)))
760   Возвращает false
761 Возвращает true
```

<a id="sym-1428475"></a>

## voro::voro_compute::face_z_test

Source/Runtime/Experimental/Voronoi/Private/voro++/src/v_compute.cc, строка 776 · function

```
bool voro::voro_compute::face_z_test(v_cell & c,double x0,double y0,double zl,double x1,double y1,typename c_class::radius_info & radi) const
```

AST · строки 776–783

```
777 Вызывает con.r_prime(zl*zl,radi)
778 Если (c.plane_intersects_guess(x0,y0,zl,con.r_cutoff(zl*zl,radi)))
778   Возвращает false
779 Если (c.plane_intersects(x0,y1,zl,con.r_cutoff(zl*zl,radi)))
779   Возвращает false
780 Если (c.plane_intersects(x1,y1,zl,con.r_cutoff(zl*zl,radi)))
780   Возвращает false
781 Если (c.plane_intersects(x1,y0,zl,con.r_cutoff(zl*zl,radi)))
781   Возвращает false
782 Возвращает true
```

<a id="sym-1428476"></a>

## voro::voro_compute::compute_min_max_radius

Source/Runtime/Experimental/Voronoi/Private/voro++/src/v_compute.cc, строка 801 · function

```
bool voro::voro_compute::compute_min_max_radius(int di,int dj,int dk,double fx,double fy,double fz,double gxs,double gys,double gzs,double & crs,double mrs,const typename c_class::radius_info & radi) const
```

AST · строки 801–948

```
802 Объявляет — double xlo,ylo,zlo;
803 Если (di>0)
804   Записывает в xlo значение di*boxx-fx
805   Записывает в crs значение xlo*xlo
806   Если (dj>0)
807     Записывает в ylo значение dj*boxy-fy
808     Обновляет crs операцией += с ylo*ylo
809     Если (dk>0)
810       Записывает в zlo значение dk*boxz-fz
811       Обновляет crs операцией += с zlo*zlo
811       Если (con.r_ctest(crs,mrs,radi))
811         Возвращает true
812       Обновляет crs операцией += с bxsq+2*(boxx*xlo+boxy*ylo+boxz*zlo)
813     Иначе
813       Если (dk<0)
814         Записывает в zlo значение (dk+1)*boxz-fz
815         Обновляет crs операцией += с zlo*zlo
815         Если (con.r_ctest(crs,mrs,radi))
815           Возвращает true
816         Обновляет crs операцией += с bxsq+2*(boxx*xlo+boxy*ylo-boxz*zlo)
817       Иначе
818         Если (con.r_ctest(crs,mrs,radi))
818           Возвращает true
819         Обновляет crs операцией += с boxx*(2*xlo+boxx)+boxy*(2*ylo+boxy)+gzs
821   Иначе
821     Если (dj<0)
822       Записывает в ylo значение (dj+1)*boxy-fy
823       Обновляет crs операцией += с ylo*ylo
824       Если (dk>0)
825         Записывает в zlo значение dk*boxz-fz
826         Обновляет crs операцией += с zlo*zlo
826         Если (con.r_ctest(crs,mrs,radi))
826           Возвращает true
827         Обновляет crs операцией += с bxsq+2*(boxx*xlo-boxy*ylo+boxz*zlo)
828       Иначе
828         Если (dk<0)
829           Записывает в zlo значение (dk+1)*boxz-fz
830           Обновляет crs операцией += с zlo*zlo
830           Если (con.r_ctest(crs,mrs,radi))
830             Возвращает true
831           Обновляет crs операцией += с bxsq+2*(boxx*xlo-boxy*ylo-boxz*zlo)
832         Иначе
833           Если (con.r_ctest(crs,mrs,radi))
833             Возвращает true
834           Обновляет crs операцией += с boxx*(2*xlo+boxx)+boxy*(-2*ylo+boxy)+gzs
836     Иначе
837       Если (dk>0)
838         Записывает в zlo значение dk*boxz-fz
839         Обновляет crs операцией += с zlo*zlo
839         Если (con.r_ctest(crs,mrs,radi))
839           Возвращает true
840         Обновляет crs операцией += с boxz*(2*zlo+boxz)
841       Иначе
841         Если (dk<0)
842           Записывает в zlo значение (dk+1)*boxz-fz
843           Обновляет crs операцией += с zlo*zlo
843           Если (con.r_ctest(crs,mrs,radi))
843             Возвращает true
844           Обновляет crs операцией += с boxz*(-2*zlo+boxz)
845         Иначе
846           Если (con.r_ctest(crs,mrs,radi))
846             Возвращает true
847           Обновляет crs операцией += с gzs
849       Обновляет crs операцией += с gys+boxx*(2*xlo+boxx)
851 Иначе
851   Если (di<0)
852     Записывает в xlo значение (di+1)*boxx-fx
853     Записывает в crs значение xlo*xlo
854     Если (dj>0)
855       Записывает в ylo значение dj*boxy-fy
856       Обновляет crs операцией += с ylo*ylo
857       Если (dk>0)
858         Записывает в zlo значение dk*boxz-fz
859         Обновляет crs операцией += с zlo*zlo
859         Если (con.r_ctest(crs,mrs,radi))
859           Возвращает true
860         Обновляет crs операцией += с bxsq+2*(-boxx*xlo+boxy*ylo+boxz*zlo)
861       Иначе
861         Если (dk<0)
862           Записывает в zlo значение (dk+1)*boxz-fz
863           Обновляет crs операцией += с zlo*zlo
863           Если (con.r_ctest(crs,mrs,radi))
863             Возвращает true
864           Обновляет crs операцией += с bxsq+2*(-boxx*xlo+boxy*ylo-boxz*zlo)
865         Иначе
866           Если (con.r_ctest(crs,mrs,radi))
866             Возвращает true
867           Обновляет crs операцией += с boxx*(-2*xlo+boxx)+boxy*(2*ylo+boxy)+gzs
869     Иначе
869       Если (dj<0)
870         Записывает в ylo значение (dj+1)*boxy-fy
871         Обновляет crs операцией += с ylo*ylo
872         Если (dk>0)
873           Записывает в zlo значение dk*boxz-fz
874           Обновляет crs операцией += с zlo*zlo
874           Если (con.r_ctest(crs,mrs,radi))
874             Возвращает true
875           Обновляет crs операцией += с bxsq+2*(-boxx*xlo-boxy*ylo+boxz*zlo)
876         Иначе
876           Если (dk<0)
877             Записывает в zlo значение (dk+1)*boxz-fz
878             Обновляет crs операцией += с zlo*zlo
878             Если (con.r_ctest(crs,mrs,radi))
878               Возвращает true
879             Обновляет crs операцией += с bxsq+2*(-boxx*xlo-boxy*ylo-boxz*zlo)
880           Иначе
881             Если (con.r_ctest(crs,mrs,radi))
881               Возвращает true
882             Обновляет crs операцией += с boxx*(-2*xlo+boxx)+boxy*(-2*ylo+boxy)+gzs
884       Иначе
885         Если (dk>0)
886           Записывает в zlo значение dk*boxz-fz
887           Обновляет crs операцией += с zlo*zlo
887           Если (con.r_ctest(crs,mrs,radi))
887             Возвращает true
888           Обновляет crs операцией += с boxz*(2*zlo+boxz)
889         Иначе
889           Если (dk<0)
890             Записывает в zlo значение (dk+1)*boxz-fz
891             Обновляет crs операцией += с zlo*zlo
891             Если (con.r_ctest(crs,mrs,radi))
891               Возвращает true
892             Обновляет crs операцией += с boxz*(-2*zlo+boxz)
893           Иначе
894             Если (con.r_ctest(crs,mrs,radi))
894               Возвращает true
895             Обновляет crs операцией += с gzs
897         Обновляет crs операцией += с gys+boxx*(-2*xlo+boxx)
899   Иначе
900     Если (dj>0)
901       Записывает в ylo значение dj*boxy-fy
902       Записывает в crs значение ylo*ylo
903       Если (dk>0)
904         Записывает в zlo значение dk*boxz-fz
905         Обновляет crs операцией += с zlo*zlo
905         Если (con.r_ctest(crs,mrs,radi))
905           Возвращает true
906         Обновляет crs операцией += с boxz*(2*zlo+boxz)
907       Иначе
907         Если (dk<0)
908           Записывает в zlo значение (dk+1)*boxz-fz
909           Обновляет crs операцией += с zlo*zlo
909           Если (con.r_ctest(crs,mrs,radi))
909             Возвращает true
910           Обновляет crs операцией += с boxz*(-2*zlo+boxz)
911         Иначе
912           Если (con.r_ctest(crs,mrs,radi))
912             Возвращает true
913           Обновляет crs операцией += с gzs
915       Обновляет crs операцией += с boxy*(2*ylo+boxy)
916     Иначе
916       Если (dj<0)
917         Записывает в ylo значение (dj+1)*boxy-fy
918         Записывает в crs значение ylo*ylo
919         Если (dk>0)
920           Записывает в zlo значение dk*boxz-fz
921           Обновляет crs операцией += с zlo*zlo
921           Если (con.r_ctest(crs,mrs,radi))
921             Возвращает true
922           Обновляет crs операцией += с boxz*(2*zlo+boxz)
923         Иначе
923           Если (dk<0)
924             Записывает в zlo значение (dk+1)*boxz-fz
925             Обновляет crs операцией += с zlo*zlo
925             Если (con.r_ctest(crs,mrs,radi))
925               Возвращает true
926             Обновляет crs операцией += с boxz*(-2*zlo+boxz)
927           Иначе
928             Если (con.r_ctest(crs,mrs,radi))
928               Возвращает true
929             Обновляет crs операцией += с gzs
931         Обновляет crs операцией += с boxy*(-2*ylo+boxy)
932       Иначе
933         Если (dk>0)
934           Записывает в zlo значение dk*boxz-fz
934           Записывает в crs значение zlo*zlo
934           Если (con.r_ctest(crs,mrs,radi))
934             Возвращает true
935           Обновляет crs операцией += с boxz*(2*zlo+boxz)
936         Иначе
936           Если (dk<0)
937             Записывает в zlo значение (dk+1)*boxz-fz
937             Записывает в crs значение zlo*zlo
937             Если (con.r_ctest(crs,mrs,radi))
937               Возвращает true
938             Обновляет crs операцией += с boxz*(-2*zlo+boxz)
939           Иначе
940             Записывает в crs значение 0
941             Вызывает voro_fatal_error("Min/max radius function called for central block, which should never\nhappen.",VOROPP_INTERNAL_ERROR)
943         Обновляет crs операцией += с gys
945     Обновляет crs операцией += с gxs
947 Возвращает false
```

<a id="sym-1428477"></a>

## voro::voro_compute::compute_min_radius

Source/Runtime/Experimental/Voronoi/Private/voro++/src/v_compute.cc, строка 951 · function

```
bool voro::voro_compute::compute_min_radius(int di,int dj,int dk,double fx,double fy,double fz,double mrs) const
```

AST · строки 951–965

```
952 Объявляет — double t,crs;
954 Если (di>0)
954   Записывает в t значение di*boxx-fx
954   Записывает в crs значение t*t
955 Иначе
955   Если (di<0)
955     Записывает в t значение (di+1)*boxx-fx
955     Записывает в crs значение t*t
956   Иначе
956     Записывает в crs значение 0
958 Если (dj>0)
958   Записывает в t значение dj*boxy-fy
958   Обновляет crs операцией += с t*t
959 Иначе
959   Если (dj<0)
959     Записывает в t значение (dj+1)*boxy-fy
959     Обновляет crs операцией += с t*t
961 Если (dk>0)
961   Записывает в t значение dk*boxz-fz
961   Обновляет crs операцией += с t*t
962 Иначе
962   Если (dk<0)
962     Записывает в t значение (dk+1)*boxz-fz
962     Обновляет crs операцией += с t*t
964 Возвращает crs>con.r_max_add(mrs)
```

<a id="sym-1428478"></a>

## voro::voro_compute::add_list_memory

Source/Runtime/Experimental/Voronoi/Private/voro++/src/v_compute.cc, строка 971 · function

```
void voro::voro_compute::add_list_memory(int * & qu_s,int * & qu_e)
```

AST · строки 971–987

```
972 Обновляет qu_size операцией <<= с 1
973 Объявляет — int *qu_n=new int[qu_size],*qu_c=qu_n;
974 Ветка препроцессора — #if VOROPP_VERBOSE >=2
975   Вызывает fprintf(stderr,"List memory scaled up to %d\n",qu_size)
977 Если (qu_s<=qu_e)
978   Цикл с условием — while(qu_s<qu_e)
978     Записывает в *(qu_c++) значение *(qu_s++)
979 Иначе
980   Цикл с условием — while(qu_s<qu_l)
980     Записывает в *(qu_c++) значение *(qu_s++)
980   Записывает в qu_s значение qu
981   Цикл с условием — while(qu_s<qu_e)
981     Записывает в *(qu_c++) значение *(qu_s++)
983 Операция — delete [] qu
984 Записывает в qu_s значение qu=qu_n
985 Записывает в qu_l значение qu+qu_size
986 Записывает в qu_e значение qu_c
```

<a id="sym-1428479"></a>

## voro::voro_compute::voro_compute

Source/Runtime/Experimental/Voronoi/Private/voro++/src/v_compute.cc, строка 990 · prototype

```
voro::voro_compute::voro_compute(container &,int,int,int)
```

Комментарий исходника

```
Explicit template instantiation
```

<a id="sym-1428480"></a>

## voro::voro_compute::voro_compute

Source/Runtime/Experimental/Voronoi/Private/voro++/src/v_compute.cc, строка 991 · prototype

```
voro::voro_compute::voro_compute(container_poly &,int,int,int)
```

Реализация для этой записи пока не установлена.

<a id="sym-1428481"></a>

## voro::voro_compute::compute_cell

Source/Runtime/Experimental/Voronoi/Private/voro++/src/v_compute.cc, строка 992 · prototype

```
bool voro::voro_compute::compute_cell(voronoicell &,int,int,int,int,int)
```

Реализация для этой записи пока не установлена.

<a id="sym-1428482"></a>

## voro::voro_compute::compute_cell

Source/Runtime/Experimental/Voronoi/Private/voro++/src/v_compute.cc, строка 993 · prototype

```
bool voro::voro_compute::compute_cell(voronoicell_neighbor &,int,int,int,int,int)
```

Реализация для этой записи пока не установлена.

<a id="sym-1428483"></a>

## voro::voro_compute::find_voronoi_cell

Source/Runtime/Experimental/Voronoi/Private/voro++/src/v_compute.cc, строка 994 · prototype

```
void voro::voro_compute::find_voronoi_cell(double,double,double,int,int,int,int,particle_record &,double &)
```

[Разбор связанной реализации](symbols-1429.md#sym-1428465)

<a id="sym-1428484"></a>

## voro::voro_compute::compute_cell

Source/Runtime/Experimental/Voronoi/Private/voro++/src/v_compute.cc, строка 995 · prototype

```
bool voro::voro_compute::compute_cell(voronoicell &,int,int,int,int,int)
```

Реализация для этой записи пока не установлена.

<a id="sym-1428485"></a>

## voro::voro_compute::compute_cell

Source/Runtime/Experimental/Voronoi/Private/voro++/src/v_compute.cc, строка 996 · prototype

```
bool voro::voro_compute::compute_cell(voronoicell_neighbor &,int,int,int,int,int)
```

Реализация для этой записи пока не установлена.

<a id="sym-1428486"></a>

## voro::voro_compute::find_voronoi_cell

Source/Runtime/Experimental/Voronoi/Private/voro++/src/v_compute.cc, строка 997 · prototype

```
void voro::voro_compute::find_voronoi_cell(double,double,double,int,int,int,int,particle_record &,double &)
```

[Разбор связанной реализации](symbols-1429.md#sym-1428465)

<a id="sym-1428487"></a>

## voro::voro_compute::voro_compute

Source/Runtime/Experimental/Voronoi/Private/voro++/src/v_compute.hh, строка 93 · prototype

```
voro::voro_compute::voro_compute(c_class & con_,int hx_,int hy_,int hz_)
```

[Разбор связанной реализации](symbols-1429.md#sym-1428463)

<a id="sym-1428488"></a>

## voro::voro_compute::~voro_compute

Source/Runtime/Experimental/Voronoi/Private/voro++/src/v_compute.hh, строка 96 · function

```
voro::voro_compute::~voro_compute()
```

AST · строки 96–99

```
97 Операция — delete [] qu
98 Операция — delete [] mask
```

<a id="sym-1428489"></a>

## voro::voro_compute::voro_compute

Source/Runtime/Experimental/Voronoi/Private/voro++/src/v_compute.hh, строка 100 · prototype

```
voro::voro_compute::voro_compute(const voro_compute<c_class> & Other)
```

Явное объявление · строки 100–100

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1428490"></a>

## voro::voro_compute::operator =

Source/Runtime/Experimental/Voronoi/Private/voro++/src/v_compute.hh, строка 101 · prototype

```
voro_compute<c_class> & voro::voro_compute::operator =(const voro_compute<c_class> & Other)
```

Явное объявление · строки 101–101

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1428491"></a>

## voro::voro_compute::voro_compute

Source/Runtime/Experimental/Voronoi/Private/voro++/src/v_compute.hh, строка 102 · function

```
voro::voro_compute::voro_compute(voro_compute<c_class> && Other)
```

AST · строки 102–111

```
102 Инициализирует — : con(Other.con), boxx(Other.boxx), boxy(Other.boxy), boxz(Other.boxz), xsp(Other.xsp), ysp(Other.ysp), zsp(Other.zsp), hx(Other.hx), hy(Other.hy), hz(Other.hz), hxy(Other.hxy), hxyz(Other.hxyz), ps(Other.ps), id(Other.id), p(Other.p), co(Other.co), bxsq(Other.bxsq), mv(Other.mv), qu_size(Other.qu_size), wl(Other.wl), mrad(Other.mrad), mask(Other.mask), qu(Other.qu), qu_l(Other.qu_l)
109 Записывает в Other.qu значение nullptr
110 Записывает в Other.mask значение nullptr
```

<a id="sym-1428492"></a>

## voro::voro_compute::operator =

Source/Runtime/Experimental/Voronoi/Private/voro++/src/v_compute.hh, строка 113 · prototype

```
voro_compute<c_class> & voro::voro_compute::operator =(voro_compute<c_class> && Other)
```

Явное объявление · строки 113–113

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1428493"></a>

## voro::voro_compute::compute_cell

Source/Runtime/Experimental/Voronoi/Private/voro++/src/v_compute.hh, строка 116 · prototype

```
bool voro::voro_compute::compute_cell(v_cell & c,int ijk,int s,int ci,int cj,int ck)
```

[Разбор связанной реализации](symbols-1429.md#sym-1428468)

<a id="sym-1428494"></a>

## voro::voro_compute::find_voronoi_cell

Source/Runtime/Experimental/Voronoi/Private/voro++/src/v_compute.hh, строка 117 · prototype

```
void voro::voro_compute::find_voronoi_cell(double x,double y,double z,int ci,int cj,int ck,int ijk,particle_record & w,double & mrs)
```

[Разбор связанной реализации](symbols-1429.md#sym-1428465)

<a id="sym-1428495"></a>

## voro::voro_compute::corner_test

Source/Runtime/Experimental/Voronoi/Private/voro++/src/v_compute.hh, строка 144 · prototype

```
bool voro::voro_compute::corner_test(v_cell & c,double xl,double yl,double zl,double xh,double yh,double zh,typename c_class::radius_info & radi) const
```

[Разбор связанной реализации](symbols-1429.md#sym-1428469)

<a id="sym-1428496"></a>

## voro::voro_compute::edge_x_test

Source/Runtime/Experimental/Voronoi/Private/voro++/src/v_compute.hh, строка 146 · prototype

```
bool voro::voro_compute::edge_x_test(v_cell & c,double x0,double yl,double zl,double x1,double yh,double zh,typename c_class::radius_info & radi) const
```

[Разбор связанной реализации](symbols-1429.md#sym-1428470)

<a id="sym-1428497"></a>

## voro::voro_compute::edge_y_test

Source/Runtime/Experimental/Voronoi/Private/voro++/src/v_compute.hh, строка 148 · prototype

```
bool voro::voro_compute::edge_y_test(v_cell & c,double xl,double y0,double zl,double xh,double y1,double zh,typename c_class::radius_info & radi) const
```

[Разбор связанной реализации](symbols-1429.md#sym-1428471)

<a id="sym-1428498"></a>

## voro::voro_compute::edge_z_test

Source/Runtime/Experimental/Voronoi/Private/voro++/src/v_compute.hh, строка 150 · prototype

```
bool voro::voro_compute::edge_z_test(v_cell & c,double xl,double yl,double z0,double xh,double yh,double z1,typename c_class::radius_info & radi) const
```

[Разбор связанной реализации](symbols-1429.md#sym-1428472)

<a id="sym-1428499"></a>

## voro::voro_compute::face_x_test

Source/Runtime/Experimental/Voronoi/Private/voro++/src/v_compute.hh, строка 152 · prototype

```
bool voro::voro_compute::face_x_test(v_cell & c,double xl,double y0,double z0,double y1,double z1,typename c_class::radius_info & radi) const
```

[Разбор связанной реализации](symbols-1429.md#sym-1428473)

<a id="sym-1428500"></a>

## voro::voro_compute::face_y_test

Source/Runtime/Experimental/Voronoi/Private/voro++/src/v_compute.hh, строка 154 · prototype

```
bool voro::voro_compute::face_y_test(v_cell & c,double x0,double yl,double z0,double x1,double z1,typename c_class::radius_info & radi) const
```

[Разбор связанной реализации](symbols-1429.md#sym-1428474)

<a id="sym-1428501"></a>

## voro::voro_compute::face_z_test

Source/Runtime/Experimental/Voronoi/Private/voro++/src/v_compute.hh, строка 156 · prototype

```
bool voro::voro_compute::face_z_test(v_cell & c,double x0,double y0,double zl,double x1,double y1,typename c_class::radius_info & radi) const
```

[Разбор связанной реализации](symbols-1429.md#sym-1428475)

<a id="sym-1428502"></a>

## voro::voro_compute::compute_min_max_radius

Source/Runtime/Experimental/Voronoi/Private/voro++/src/v_compute.hh, строка 157 · prototype

```
bool voro::voro_compute::compute_min_max_radius(int di,int dj,int dk,double fx,double fy,double fz,double gx,double gy,double gz,double & crs,double mrs,const typename c_class::radius_info & radi) const
```

[Разбор связанной реализации](symbols-1429.md#sym-1428476)

<a id="sym-1428503"></a>

## voro::voro_compute::compute_min_radius

Source/Runtime/Experimental/Voronoi/Private/voro++/src/v_compute.hh, строка 158 · prototype

```
bool voro::voro_compute::compute_min_radius(int di,int dj,int dk,double fx,double fy,double fz,double mrs) const
```

[Разбор связанной реализации](symbols-1429.md#sym-1428477)

<a id="sym-1428504"></a>

## voro::voro_compute::add_to_mask

Source/Runtime/Experimental/Voronoi/Private/voro++/src/v_compute.hh, строка 159 · prototype

```
void voro::voro_compute::add_to_mask(int ei,int ej,int ek,int * & qu_e)
```

[Разбор связанной реализации](symbols-1429.md#sym-1428466)

<a id="sym-1428505"></a>

## voro::voro_compute::scan_bits_mask_add

Source/Runtime/Experimental/Voronoi/Private/voro++/src/v_compute.hh, строка 160 · prototype

```
void voro::voro_compute::scan_bits_mask_add(unsigned int q,unsigned int * mijk,int ei,int ej,int ek,int * & qu_e)
```

[Разбор связанной реализации](symbols-1429.md#sym-1428467)

<a id="sym-1428506"></a>

## voro::voro_compute::scan_all

Source/Runtime/Experimental/Voronoi/Private/voro++/src/v_compute.hh, строка 161 · prototype

```
void voro::voro_compute::scan_all(int ijk,double x,double y,double z,int di,int dj,int dk,particle_record & w,double & mrs)
```

[Разбор связанной реализации](symbols-1429.md#sym-1428464)

<a id="sym-1428507"></a>

## voro::voro_compute::add_list_memory

Source/Runtime/Experimental/Voronoi/Private/voro++/src/v_compute.hh, строка 162 · prototype

```
void voro::voro_compute::add_list_memory(int * & qu_s,int * & qu_e)
```

[Разбор связанной реализации](symbols-1429.md#sym-1428478)

<a id="sym-1428508"></a>

## voro::voro_compute::reset_mask

Source/Runtime/Experimental/Voronoi/Private/voro++/src/v_compute.hh, строка 165 · function

```
void voro::voro_compute::reset_mask()
```

AST · строки 165–167

```
166 Цикл — for(unsigned int *mp(mask);mp<mask+hxyz;mp++)
166   Записывает в *mp значение 0
```

<a id="sym-1428509"></a>

## voro::wall_sphere::point_inside

Source/Runtime/Experimental/Voronoi/Private/voro++/src/wall.cc, строка 20 · function

```
bool voro::wall_sphere::point_inside(double x,double y,double z) const
```

AST · строки 20–22

```
21 Возвращает (x-xc)*(x-xc)+(y-yc)*(y-yc)+(z-zc)*(z-zc)<rc*rc
```

<a id="sym-1428510"></a>

## voro::wall_sphere::cut_cell_base

Source/Runtime/Experimental/Voronoi/Private/voro++/src/wall.cc, строка 32 · function

```
bool voro::wall_sphere::cut_cell_base(v_cell & c,double x,double y,double z) const
```

AST · строки 32–39

```
33 Объявляет — double xd=x-xc,yd=y-yc,zd=z-zc,dq=xd*xd+yd*yd+zd*zd;
34 Если (dq>1e-5)
35   Записывает в dq значение 2*(sqrt(dq)*rc-dq)
36   Возвращает c.nplane(xd,yd,zd,dq,w_id)
38 Возвращает true
```

<a id="sym-1428511"></a>

## voro::wall_plane::point_inside

Source/Runtime/Experimental/Voronoi/Private/voro++/src/wall.cc, строка 44 · function

```
bool voro::wall_plane::point_inside(double x,double y,double z) const
```

AST · строки 44–46

```
45 Возвращает x*xc+y*yc+z*zc<ac
```

<a id="sym-1428512"></a>

## voro::wall_plane::cut_cell_base

Source/Runtime/Experimental/Voronoi/Private/voro++/src/wall.cc, строка 53 · function

```
bool voro::wall_plane::cut_cell_base(v_cell & c,double x,double y,double z) const
```

AST · строки 53–56

```
54 Объявляет — double dq=2*(ac-x*xc-y*yc-z*zc);
55 Возвращает c.nplane(xc,yc,zc,dq,w_id)
```

<a id="sym-1428513"></a>

## voro::wall_cylinder::point_inside

Source/Runtime/Experimental/Voronoi/Private/voro++/src/wall.cc, строка 61 · function

```
bool voro::wall_cylinder::point_inside(double x,double y,double z) const
```

AST · строки 61–66

```
62 Объявляет — double xd=x-xc,yd=y-yc,zd=z-zc;
63 Объявляет — double pa=(xd*xa+yd*ya+zd*za)*asi;
64 Обновляет xd операцией -= с xa*pa
64 Обновляет yd операцией -= с ya*pa
64 Обновляет zd операцией -= с za*pa
65 Возвращает xd*xd+yd*yd+zd*zd<rc*rc
```

<a id="sym-1428514"></a>

## voro::wall_cylinder::cut_cell_base

Source/Runtime/Experimental/Voronoi/Private/voro++/src/wall.cc, строка 77 · function

```
bool voro::wall_cylinder::cut_cell_base(v_cell & c,double x,double y,double z) const
```

AST · строки 77–86

```
78 Объявляет — double xd=x-xc,yd=y-yc,zd=z-zc,pa=(xd*xa+yd*ya+zd*za)*asi;
79 Обновляет xd операцией -= с xa*pa
79 Обновляет yd операцией -= с ya*pa
79 Обновляет zd операцией -= с za*pa
80 Записывает в pa значение xd*xd+yd*yd+zd*zd
81 Если (pa>1e-5)
82   Записывает в pa значение 2*(sqrt(pa)*rc-pa)
83   Возвращает c.nplane(xd,yd,zd,pa,w_id)
85 Возвращает true
```

<a id="sym-1428515"></a>

## voro::wall_cone::point_inside

Source/Runtime/Experimental/Voronoi/Private/voro++/src/wall.cc, строка 91 · function

```
bool voro::wall_cone::point_inside(double x,double y,double z) const
```

AST · строки 91–98

```
92 Объявляет — double xd=x-xc,yd=y-yc,zd=z-zc,pa=(xd*xa+yd*ya+zd*za)*asi;
93 Обновляет xd операцией -= с xa*pa
93 Обновляет yd операцией -= с ya*pa
93 Обновляет zd операцией -= с za*pa
94 Обновляет pa операцией *= с gra
95 Если (pa<0)
95   Возвращает false
96 Обновляет pa операцией *= с pa
97 Возвращает xd*xd+yd*yd+zd*zd<pa
```

<a id="sym-1428516"></a>

## voro::wall_cone::cut_cell_base

Source/Runtime/Experimental/Voronoi/Private/voro++/src/wall.cc, строка 109 · function

```
bool voro::wall_cone::cut_cell_base(v_cell & c,double x,double y,double z) const
```

AST · строки 109–123

```
110 Объявляет — double xd=x-xc,yd=y-yc,zd=z-zc,xf,yf,zf,q,pa=(xd*xa+yd*ya+zd*za)*asi;
111 Обновляет xd операцией -= с xa*pa
111 Обновляет yd операцией -= с ya*pa
111 Обновляет zd операцией -= с za*pa
112 Записывает в pa значение xd*xd+yd*yd+zd*zd
113 Если (pa>1e-5)
114   Записывает в pa значение 1/sqrt(pa)
115   Записывает в q значение sqrt(asi)
116   Записывает в xf значение -sang*q*xa+cang*pa*xd
117   Записывает в yf значение -sang*q*ya+cang*pa*yd
118   Записывает в zf значение -sang*q*za+cang*pa*zd
119   Записывает в pa значение 2*(xf*(xc-x)+yf*(yc-y)+zf*(zc-z))
120   Возвращает c.nplane(xf,yf,zf,pa,w_id)
122 Возвращает true
```

<a id="sym-1428517"></a>

## voro::wall_sphere::wall_sphere

Source/Runtime/Experimental/Voronoi/Private/voro++/src/wall.hh, строка 32 · function

```
voro::wall_sphere::wall_sphere(double xc_,double yc_,double zc_,double rc_,int w_id_=-99)
```

AST · строки 32–33

```
33 Инициализирует — : w_id(w_id_), xc(xc_), yc(yc_), zc(zc_), rc(rc_)
33 Пустое тело функции.
```

<a id="sym-1428518"></a>

## voro::wall_sphere::point_inside

Source/Runtime/Experimental/Voronoi/Private/voro++/src/wall.hh, строка 34 · prototype

```
bool voro::wall_sphere::point_inside(double x,double y,double z) const
```

[Разбор связанной реализации](symbols-1429.md#sym-1428509)

<a id="sym-1428519"></a>

## voro::wall_sphere::cut_cell_base

Source/Runtime/Experimental/Voronoi/Private/voro++/src/wall.hh, строка 36 · prototype

```
bool voro::wall_sphere::cut_cell_base(v_cell & c,double x,double y,double z) const
```

[Разбор связанной реализации](symbols-1429.md#sym-1428510)

<a id="sym-1428520"></a>

## voro::wall_sphere::cut_cell

Source/Runtime/Experimental/Voronoi/Private/voro++/src/wall.hh, строка 37 · function

```
bool voro::wall_sphere::cut_cell(voronoicell & c,double x,double y,double z) const
```

Возвращает результат cut_cell_base с аргументами c,x,y,z. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–37

```
37 Возвращает cut_cell_base(c,x,y,z)
```

<a id="sym-1428521"></a>

## voro::wall_sphere::cut_cell

Source/Runtime/Experimental/Voronoi/Private/voro++/src/wall.hh, строка 38 · function

```
bool voro::wall_sphere::cut_cell(voronoicell_neighbor & c,double x,double y,double z) const
```

Возвращает результат cut_cell_base с аргументами c,x,y,z. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–38

```
38 Возвращает cut_cell_base(c,x,y,z)
```

<a id="sym-1428522"></a>

## voro::wall_plane::wall_plane

Source/Runtime/Experimental/Voronoi/Private/voro++/src/wall.hh, строка 54 · function

```
voro::wall_plane::wall_plane(double xc_,double yc_,double zc_,double ac_,int w_id_=-99)
```

AST · строки 54–55

```
55 Инициализирует — : w_id(w_id_), xc(xc_), yc(yc_), zc(zc_), ac(ac_)
55 Пустое тело функции.
```

<a id="sym-1428523"></a>

## voro::wall_plane::point_inside

Source/Runtime/Experimental/Voronoi/Private/voro++/src/wall.hh, строка 56 · prototype

```
bool voro::wall_plane::point_inside(double x,double y,double z) const
```

[Разбор связанной реализации](symbols-1429.md#sym-1428511)

<a id="sym-1428524"></a>

## voro::wall_plane::cut_cell_base

Source/Runtime/Experimental/Voronoi/Private/voro++/src/wall.hh, строка 58 · prototype

```
bool voro::wall_plane::cut_cell_base(v_cell & c,double x,double y,double z) const
```

[Разбор связанной реализации](symbols-1429.md#sym-1428512)

<a id="sym-1428525"></a>

## voro::wall_plane::cut_cell

Source/Runtime/Experimental/Voronoi/Private/voro++/src/wall.hh, строка 59 · function

```
bool voro::wall_plane::cut_cell(voronoicell & c,double x,double y,double z) const
```

Возвращает результат cut_cell_base с аргументами c,x,y,z. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 59–59

```
59 Возвращает cut_cell_base(c,x,y,z)
```

<a id="sym-1428526"></a>

## voro::wall_plane::cut_cell

Source/Runtime/Experimental/Voronoi/Private/voro++/src/wall.hh, строка 60 · function

```
bool voro::wall_plane::cut_cell(voronoicell_neighbor & c,double x,double y,double z) const
```

Возвращает результат cut_cell_base с аргументами c,x,y,z. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 60–60

```
60 Возвращает cut_cell_base(c,x,y,z)
```

<a id="sym-1428527"></a>

## voro::wall_cylinder::wall_cylinder

Source/Runtime/Experimental/Voronoi/Private/voro++/src/wall.hh, строка 79 · function

```
voro::wall_cylinder::wall_cylinder(double xc_,double yc_,double zc_,double xa_,double ya_,double za_,double rc_,int w_id_=-99)
```

AST · строки 79–81

```
80 Инициализирует — : w_id(w_id_), xc(xc_), yc(yc_), zc(zc_), xa(xa_), ya(ya_), za(za_), asi(1/(xa_*xa_+ya_*ya_+za_*za_)), rc(rc_)
81 Пустое тело функции.
```

<a id="sym-1428528"></a>

## voro::wall_cylinder::point_inside

Source/Runtime/Experimental/Voronoi/Private/voro++/src/wall.hh, строка 82 · prototype

```
bool voro::wall_cylinder::point_inside(double x,double y,double z) const
```

[Разбор связанной реализации](symbols-1429.md#sym-1428513)

<a id="sym-1428529"></a>

## voro::wall_cylinder::cut_cell_base

Source/Runtime/Experimental/Voronoi/Private/voro++/src/wall.hh, строка 84 · prototype

```
bool voro::wall_cylinder::cut_cell_base(v_cell & c,double x,double y,double z) const
```

[Разбор связанной реализации](symbols-1429.md#sym-1428514)

<a id="sym-1428530"></a>

## voro::wall_cylinder::cut_cell

Source/Runtime/Experimental/Voronoi/Private/voro++/src/wall.hh, строка 85 · function

```
bool voro::wall_cylinder::cut_cell(voronoicell & c,double x,double y,double z) const
```

Возвращает результат cut_cell_base с аргументами c,x,y,z. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 85–85

```
85 Возвращает cut_cell_base(c,x,y,z)
```

<a id="sym-1428531"></a>

## voro::wall_cylinder::cut_cell

Source/Runtime/Experimental/Voronoi/Private/voro++/src/wall.hh, строка 86 · function

```
bool voro::wall_cylinder::cut_cell(voronoicell_neighbor & c,double x,double y,double z) const
```

Возвращает результат cut_cell_base с аргументами c,x,y,z. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 86–86

```
86 Возвращает cut_cell_base(c,x,y,z)
```

<a id="sym-1428532"></a>

## voro::wall_cone::wall_cone

Source/Runtime/Experimental/Voronoi/Private/voro++/src/wall.hh, строка 106 · function

```
voro::wall_cone::wall_cone(double xc_,double yc_,double zc_,double xa_,double ya_,double za_,double ang,int w_id_=-99)
```

AST · строки 106–109

```
107 Инициализирует — : w_id(w_id_), xc(xc_), yc(yc_), zc(zc_), xa(xa_), ya(ya_), za(za_), asi(1/(xa_*xa_+ya_*ya_+za_*za_)), gra(tan(ang)), sang(sin(ang)), cang(cos(ang))
109 Пустое тело функции.
```

<a id="sym-1428533"></a>

## voro::wall_cone::point_inside

Source/Runtime/Experimental/Voronoi/Private/voro++/src/wall.hh, строка 110 · prototype

```
bool voro::wall_cone::point_inside(double x,double y,double z) const
```

[Разбор связанной реализации](symbols-1429.md#sym-1428515)

<a id="sym-1428534"></a>

## voro::wall_cone::cut_cell_base

Source/Runtime/Experimental/Voronoi/Private/voro++/src/wall.hh, строка 112 · prototype

```
bool voro::wall_cone::cut_cell_base(v_cell & c,double x,double y,double z) const
```

[Разбор связанной реализации](symbols-1429.md#sym-1428516)

<a id="sym-1428535"></a>

## voro::wall_cone::cut_cell

Source/Runtime/Experimental/Voronoi/Private/voro++/src/wall.hh, строка 113 · function

```
bool voro::wall_cone::cut_cell(voronoicell & c,double x,double y,double z) const
```

Возвращает результат cut_cell_base с аргументами c,x,y,z. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 113–113

```
113 Возвращает cut_cell_base(c,x,y,z)
```

<a id="sym-1428536"></a>

## voro::wall_cone::cut_cell

Source/Runtime/Experimental/Voronoi/Private/voro++/src/wall.hh, строка 114 · function

```
bool voro::wall_cone::cut_cell(voronoicell_neighbor & c,double x,double y,double z) const
```

Возвращает результат cut_cell_base с аргументами c,x,y,z. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 114–114

```
114 Возвращает cut_cell_base(c,x,y,z)
```

<a id="sym-1428537"></a>

## VoronoiNeighbors

Source/Runtime/Experimental/Voronoi/Public/Voronoi/Voronoi.h, строка 16 · prototype

```
bool VoronoiNeighbors(const TArrayView<const FVector> & Sites,TArray<TArray<int>> & Neighbors,bool bExcludeBounds=true,double SquaredDistSkipPtThreshold=UE_KINDA_SMALL_NUMBER)
```

[Разбор связанной реализации](symbols-1429.md#sym-1428066)

<a id="sym-1428538"></a>

## GetVoronoiEdges

Source/Runtime/Experimental/Voronoi/Public/Voronoi/Voronoi.h, строка 17 · prototype

```
bool GetVoronoiEdges(const TArrayView<const FVector> & Sites,const FBox & Bounds,TArray<TTuple<FVector,FVector>> & Edges,TArray<int32> & CellMember,double SquaredDistSkipPtThreshold=UE_KINDA_SMALL_NUMBER)
```

[Разбор связанной реализации](symbols-1429.md#sym-1428067)

<a id="sym-1428539"></a>

## FVoronoiComputeHelper::FVoronoiComputeHelper

Source/Runtime/Experimental/Voronoi/Public/Voronoi/Voronoi.h, строка 43 · function

```
FVoronoiComputeHelper::FVoronoiComputeHelper()
```

AST · строки 43–43

```
43 Пустое тело функции.
```

<a id="sym-1428540"></a>

## FVoronoiComputeHelper::FVoronoiComputeHelper

Source/Runtime/Experimental/Voronoi/Public/Voronoi/Voronoi.h, строка 44 · prototype

```
FVoronoiComputeHelper::FVoronoiComputeHelper(const FVoronoiComputeHelper & Other)
```

Явное объявление · строки 44–44

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1428541"></a>

## FVoronoiComputeHelper::operator =

Source/Runtime/Experimental/Voronoi/Public/Voronoi/Voronoi.h, строка 45 · prototype

```
FVoronoiComputeHelper & FVoronoiComputeHelper::operator =(const FVoronoiComputeHelper & Other)
```

Явное объявление · строки 45–45

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1428542"></a>

## FVoronoiComputeHelper::FVoronoiComputeHelper

Source/Runtime/Experimental/Voronoi/Public/Voronoi/Voronoi.h, строка 46 · prototype

```
FVoronoiComputeHelper::FVoronoiComputeHelper(FVoronoiComputeHelper && Other)
```

Явное объявление · строки 46–46

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1428543"></a>

## FVoronoiComputeHelper::operator =

Source/Runtime/Experimental/Voronoi/Public/Voronoi/Voronoi.h, строка 47 · prototype

```
FVoronoiComputeHelper & FVoronoiComputeHelper::operator =(FVoronoiComputeHelper && Other)
```

Явное объявление · строки 47–47

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1428544"></a>

## FVoronoiComputeHelper::Init

Source/Runtime/Experimental/Voronoi/Public/Voronoi/Voronoi.h, строка 49 · prototype

```
void FVoronoiComputeHelper::Init()
```

Реализация для этой записи пока не установлена.

<a id="sym-1428545"></a>

## FVoronoiDiagram::FVoronoiDiagram

Source/Runtime/Experimental/Voronoi/Public/Voronoi/Voronoi.h, строка 71 · prototype

```
FVoronoiDiagram::FVoronoiDiagram(const TArrayView<const FVector> & Sites,double ExtraBoundingSpace,double SquaredDistSkipPtThreshold=UE_KINDA_SMALL_NUMBER)
```

[Разбор связанной реализации](symbols-1429.md#sym-1428061)

Комментарий исходника

```
Create a Voronoi diagram with the given sites, in a box bounding containing those sites

@param Sites							Voronoi sites for the diagram
@param ExtraBoundingSpace			Voronoi diagram will be computed within the bounding box of the sites + this amount of extra space in each dimension
@param SquaredDistSkipPtThreshold	A safety threshold to avoid creating invalid cells: sites that are within this distance of an already-added site will not be added
									(If you know there will be no duplicate sites, can set to zero for faster perf.)
```

<a id="sym-1428546"></a>

## FVoronoiDiagram::FVoronoiDiagram

Source/Runtime/Experimental/Voronoi/Public/Voronoi/Voronoi.h, строка 81 · prototype

```
FVoronoiDiagram::FVoronoiDiagram(const TArrayView<const FVector> & Sites,const FBox & Bounds,double ExtraBoundingSpace,double SquaredDistSkipPtThreshold=UE_KINDA_SMALL_NUMBER)
```

[Разбор связанной реализации](symbols-1429.md#sym-1428062)

Комментарий исходника

```
Create a Voronoi diagram with the given sites, in a given bounding box

@param Sites							Voronoi sites for the diagram
@param Bounds						Bounding box within which to compute the Voronoi diagram
@param ExtraBoundingSpace			Voronoi diagram will be computed within the input Bounds + this amount of extra space in each dimension
@param SquaredDistSkipPtThreshold	A safety threshold to avoid creating invalid cells: sites that are within this distance of an already-added site will not be added.
									(If you know there will be no duplicate sites, can set to zero for faster perf.)
```

<a id="sym-1428547"></a>

## FVoronoiDiagram::FVoronoiDiagram

Source/Runtime/Experimental/Voronoi/Public/Voronoi/Voronoi.h, строка 90 · prototype

```
FVoronoiDiagram::FVoronoiDiagram(int32 ExpectedNumSites,const FBox & Bounds,double ExtraBoundingSpace)
```

[Разбор связанной реализации](symbols-1429.md#sym-1428063)

Комментарий исходника

```
Make a container for a Voronoi diagram without any points.  Call AddSites() after to finish creating the diagram.

@param ExpectedNumSites		How many sites you expect to add in total
@param Bounds				Bounding box within which to compute the Voronoi diagram
@param ExtraBoundingSpace	Amount to expand the bounding box before computing the Voronoi diagram
```

<a id="sym-1428548"></a>

## FVoronoiDiagram::FVoronoiDiagram

Source/Runtime/Experimental/Voronoi/Public/Voronoi/Voronoi.h, строка 95 · function

```
FVoronoiDiagram::FVoronoiDiagram()
```

AST · строки 95–96

```
95 Инициализирует — : NumSites(0), Container(nullptr), Bounds(EForceInit::ForceInit)
96 Пустое тело функции.
```

<a id="sym-1428549"></a>

## FVoronoiDiagram::FVoronoiDiagram

Source/Runtime/Experimental/Voronoi/Public/Voronoi/Voronoi.h, строка 98 · prototype

```
FVoronoiDiagram::FVoronoiDiagram(const FVoronoiDiagram & Other)
```

Явное объявление · строки 98–98

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1428550"></a>

## FVoronoiDiagram::operator =

Source/Runtime/Experimental/Voronoi/Public/Voronoi/Voronoi.h, строка 99 · prototype

```
FVoronoiDiagram & FVoronoiDiagram::operator =(const FVoronoiDiagram & Other)
```

Явное объявление · строки 99–99

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1428551"></a>

## FVoronoiDiagram::FVoronoiDiagram

Source/Runtime/Experimental/Voronoi/Public/Voronoi/Voronoi.h, строка 100 · prototype

```
FVoronoiDiagram::FVoronoiDiagram(FVoronoiDiagram && Other)
```

Явное объявление · строки 100–100

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1428552"></a>

## FVoronoiDiagram::operator =

Source/Runtime/Experimental/Voronoi/Public/Voronoi/Voronoi.h, строка 101 · prototype

```
FVoronoiDiagram & FVoronoiDiagram::operator =(FVoronoiDiagram && Other)
```

Явное объявление · строки 101–101

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1428553"></a>

## FVoronoiDiagram::Initialize

Source/Runtime/Experimental/Voronoi/Public/Voronoi/Voronoi.h, строка 112 · prototype

```
void FVoronoiDiagram::Initialize(const TArrayView<const FVector> & Sites,const FBox & Bounds,double ExtraBoundingSpace,double SquaredDistSkipPtThreshold=UE_KINDA_SMALL_NUMBER)
```

[Разбор связанной реализации](symbols-1429.md#sym-1428065)

Комментарий исходника

```
Create a Voronoi diagram with the given sites, in a given bounding box.  Any previous data is discarded.

@param Sites							Voronoi sites for the diagram
@param Bounds						Bounding box within which to compute the Voronoi diagram
@param ExtraBoundingSpace			Voronoi diagram will be computed within the input Bounds + this amount of extra space in each dimension
@param SquaredDistSkipPtThreshold	A safety threshold to avoid creating invalid cells: sites that are within this distance of an already-added site will not be added.
									(If you know there will be no duplicate sites, can set to zero for faster perf.)
```

<a id="sym-1428554"></a>

## FVoronoiDiagram::~FVoronoiDiagram

Source/Runtime/Experimental/Voronoi/Public/Voronoi/Voronoi.h, строка 114 · prototype

```
FVoronoiDiagram::~FVoronoiDiagram()
```

[Разбор связанной реализации](symbols-1429.md#sym-1428060)

<a id="sym-1428555"></a>

## FVoronoiDiagram::GetBounds

Source/Runtime/Experimental/Voronoi/Public/Voronoi/Voronoi.h, строка 116 · prototype

```
FBox FVoronoiDiagram::GetBounds(const TArrayView<const FVector> & Sites,double ExtraBoundingSpace=UE_DOUBLE_KINDA_SMALL_NUMBER)
```

[Разбор связанной реализации](symbols-1429.md#sym-1428064)

<a id="sym-1428556"></a>

## FVoronoiDiagram::Num

Source/Runtime/Experimental/Voronoi/Public/Voronoi/Voronoi.h, строка 118 · function

```
int32 FVoronoiDiagram::Num() const
```

AST · строки 118–121

```
120 Возвращает NumSites
```

<a id="sym-1428557"></a>

## FVoronoiDiagram::AddSites

Source/Runtime/Experimental/Voronoi/Public/Voronoi/Voronoi.h, строка 123 · prototype

```
void FVoronoiDiagram::AddSites(const TArrayView<const FVector> & Sites,double SquaredDistSkipPtThreshold=0.0f)
```

[Разбор связанной реализации](symbols-1429.md#sym-1428068)

<a id="sym-1428558"></a>

## FVoronoiDiagram::ComputeAllCellsSerial

Source/Runtime/Experimental/Voronoi/Public/Voronoi/Voronoi.h, строка 125 · prototype

```
void FVoronoiDiagram::ComputeAllCellsSerial(TArray<FVoronoiCellInfo> & AllCells)
```

[Разбор связанной реализации](symbols-1429.md#sym-1428069)

<a id="sym-1428559"></a>

## FVoronoiDiagram::ComputeAllCells

Source/Runtime/Experimental/Voronoi/Public/Voronoi/Voronoi.h, строка 126 · prototype

```
void FVoronoiDiagram::ComputeAllCells(TArray<FVoronoiCellInfo> & AllCells,int32 ApproxSitesPerThread=-1)
```

[Разбор связанной реализации](symbols-1429.md#sym-1428071)

<a id="sym-1428560"></a>

## FVoronoiDiagram::ComputeAllNeighbors

Source/Runtime/Experimental/Voronoi/Public/Voronoi/Voronoi.h, строка 128 · prototype

```
void FVoronoiDiagram::ComputeAllNeighbors(TArray<TArray<int32>> & AllNeighbors,bool bExcludeBounds=true,int32 ApproxSitesPerThread=-1)
```

[Разбор связанной реализации](symbols-1429.md#sym-1428073)

<a id="sym-1428561"></a>

## FVoronoiDiagram::ComputeCellEdgesSerial

Source/Runtime/Experimental/Voronoi/Public/Voronoi/Voronoi.h, строка 130 · prototype

```
void FVoronoiDiagram::ComputeCellEdgesSerial(TArray<TTuple<FVector,FVector>> & Edges,TArray<int32> & CellMember)
```

[Разбор связанной реализации](symbols-1429.md#sym-1428075)

<a id="sym-1428562"></a>

## FVoronoiDiagram::ComputeCellEdges

Source/Runtime/Experimental/Voronoi/Public/Voronoi/Voronoi.h, строка 131 · prototype

```
void FVoronoiDiagram::ComputeCellEdges(TArray<TTuple<FVector,FVector>> & Edges,TArray<int32> & CellMember,int32 ApproxSitesPerThread=-1)
```

[Разбор связанной реализации](symbols-1429.md#sym-1428076)

<a id="sym-1428563"></a>

## FVoronoiDiagram::FindCell

Source/Runtime/Experimental/Voronoi/Public/Voronoi/Voronoi.h, строка 141 · prototype

```
int32 FVoronoiDiagram::FindCell(const FVector & Pos,FVoronoiComputeHelper & ComputeHelper,FVector & OutFoundSite) const
```

[Разбор связанной реализации](symbols-1429.md#sym-1428078)

Комментарий исходника

```
Find the closest Voronoi cell to a given position

@param Pos				Position to query for closest point
@param ComputeHelper		A valid helper as returned by GetComputeHelper() for this voronoi diagram
@param OutFoundSite		The position of the closest Voronoi site, if any
@return					The id of the Voronoi cell containing the given position, or -1 if position is outside diagram
```

<a id="sym-1428564"></a>

## FVoronoiDiagram::FindCell

Source/Runtime/Experimental/Voronoi/Public/Voronoi/Voronoi.h, строка 143 · function

```
int32 FVoronoiDiagram::FindCell(const FVector & Pos,FVoronoiComputeHelper & ComputeHelper) const
```

AST · строки 143–147

```
145 Объявляет — FVector OutFoundSite;
146 Возвращает FindCell(Pos, ComputeHelper, OutFoundSite)
```

<a id="sym-1428565"></a>

## FVoronoiDiagram::GetComputeHelper

Source/Runtime/Experimental/Voronoi/Public/Voronoi/Voronoi.h, строка 149 · prototype

```
FVoronoiComputeHelper FVoronoiDiagram::GetComputeHelper() const
```

[Разбор связанной реализации](symbols-1429.md#sym-1428079)

<a id="sym-1428566"></a>

## FVoronoiDiagram::ApproxSitesPerThreadWithDefault

Source/Runtime/Experimental/Voronoi/Public/Voronoi/Voronoi.h, строка 151 · function

```
int32 FVoronoiDiagram::ApproxSitesPerThreadWithDefault(int32 ApproxSitesPerThreadIn)
```

AST · строки 151–158

```
153 Если (ApproxSitesPerThreadIn < 0)
155   Возвращает FMath::Max(MinDefaultSitesPerThread, NumSites / 64)
157 Возвращает ApproxSitesPerThreadIn
```

<a id="sym-1428567"></a>

## FVoronoiDiagram::GetParallelBlockRanges

Source/Runtime/Experimental/Voronoi/Public/Voronoi/Voronoi.h, строка 161 · prototype

```
TArray<int32> FVoronoiDiagram::GetParallelBlockRanges(int32 ApproxSitesPerThread)
```

[Разбор связанной реализации](symbols-1429.md#sym-1428070)

<a id="sym-1428568"></a>

## FVoronoiDiagramField::FVoronoiDiagramField

Source/Runtime/Experimental/Voronoi/Public/Voronoi/Voronoi.h, строка 180 · prototype

```
FVoronoiDiagramField::FVoronoiDiagramField()
```

Явное объявление · строки 180–180

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1428569"></a>

## FVoronoiDiagramField::FVoronoiDiagramField

Source/Runtime/Experimental/Voronoi/Public/Voronoi/Voronoi.h, строка 182 · function

```
FVoronoiDiagramField::FVoronoiDiagramField(const TArray<FVector> & SitesIn,const FBox & Bounds,double SquaredDistSkipPtThreshold=DBL_EPSILON)
```

Передаёт управление Initialize с аргументами SitesIn, Bounds, SquaredDistSkipPtThreshold. Сам вызов записан как отдельная инструкция.

AST · строки 182–185

```
184 Вызывает Initialize(SitesIn, Bounds, SquaredDistSkipPtThreshold)
```

<a id="sym-1428570"></a>

## FVoronoiDiagramField::Initialize

Source/Runtime/Experimental/Voronoi/Public/Voronoi/Voronoi.h, строка 187 · function

```
void FVoronoiDiagramField::Initialize(const TArray<FVector> & SitesIn,const FBox & Bounds,double SquaredDistSkipPtThreshold=DBL_EPSILON)
```

AST · строки 187–192

```
189 Записывает в Sites значение SitesIn
190 Вызывает Diagram.Initialize(Sites, Bounds, 0, SquaredDistSkipPtThreshold)
191 Вызывает Diagram.ComputeAllNeighbors(Neighbors, true)
```

<a id="sym-1428571"></a>

## FVoronoiDiagramField::FVoronoiDiagramField

Source/Runtime/Experimental/Voronoi/Public/Voronoi/Voronoi.h, строка 194 · prototype

```
FVoronoiDiagramField::FVoronoiDiagramField(const FVoronoiDiagramField & Other)
```

Явное объявление · строки 194–194

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1428572"></a>

## FVoronoiDiagramField::operator =

Source/Runtime/Experimental/Voronoi/Public/Voronoi/Voronoi.h, строка 195 · prototype

```
FVoronoiDiagramField & FVoronoiDiagramField::operator =(const FVoronoiDiagramField & Other)
```

Явное объявление · строки 195–195

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1428573"></a>

## FVoronoiDiagramField::FVoronoiDiagramField

Source/Runtime/Experimental/Voronoi/Public/Voronoi/Voronoi.h, строка 196 · prototype

```
FVoronoiDiagramField::FVoronoiDiagramField(FVoronoiDiagramField && Other)
```

Явное объявление · строки 196–196

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1428574"></a>

## FVoronoiDiagramField::operator =

Source/Runtime/Experimental/Voronoi/Public/Voronoi/Voronoi.h, строка 197 · prototype

```
FVoronoiDiagramField & FVoronoiDiagramField::operator =(FVoronoiDiagramField && Other)
```

Явное объявление · строки 197–197

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1428575"></a>

## FVoronoiDiagramField::GetComputeHelper

Source/Runtime/Experimental/Voronoi/Public/Voronoi/Voronoi.h, строка 199 · function

```
FVoronoiComputeHelper FVoronoiDiagramField::GetComputeHelper() const
```

Возвращает результат Diagram.GetComputeHelper без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 199–202

```
201 Возвращает Diagram.GetComputeHelper()
```

<a id="sym-1428576"></a>

## FVoronoiDiagramField::DistanceToCellWall

Source/Runtime/Experimental/Voronoi/Public/Voronoi/Voronoi.h, строка 205 · function

```
double FVoronoiDiagramField::DistanceToCellWall(const FVector & Sample,FVoronoiComputeHelper & ComputeHelper,double InvalidValue=TNumericLimits<double>::Lowest ())
```

AST · строки 205–235

```
207 Объявляет — FVector CloseSite;
208 Объявляет — int32 Cell = Diagram.FindCell(Sample, ComputeHelper, CloseSite);
209 Если (Cell < 0)
211   Возвращает InvalidValue
213 Объявляет — double BestDistSq = DBL_MAX;
214 Объявляет — int32 BestNbr = -1;
215 Перебор — for (int32 NbrCell : Neighbors[Cell])
217   Объявляет — double DistSq = FVector::DistSquared(Sample, Sites[NbrCell]);
218   Если (DistSq < BestDistSq)
220     Записывает в BestNbr значение NbrCell
221     Записывает в BestDistSq значение DistSq
224 Если (BestNbr == -1)
226   Возвращает InvalidValue
228 Объявляет — FVector NbrPos = Sites[BestNbr];
229 Объявляет — FVector Mid = (NbrPos + CloseSite) * .5;
230 Объявляет — FVector Normal = NbrPos - CloseSite;
231 Объявляет — bool bNormalizeSuccess = Normal.Normalize();
232 Вызывает checkSlow(bNormalizeSuccess)
234 Возвращает (Mid - Sample).Dot(Normal)
```

<a id="sym-1428577"></a>

## FVoronoiDiagramField::ClosestTwoIDs

Source/Runtime/Experimental/Voronoi/Public/Voronoi/Voronoi.h, строка 237 · function

```
TPair<int32,int32> FVoronoiDiagramField::ClosestTwoIDs(const FVector & Sample,FVoronoiComputeHelper & ComputeHelper)
```

AST · строки 237–258

```
239 Объявляет — TPair<int32, int32> ToRet(-1, -1);
240 Объявляет — FVector CloseSite;
241 Записывает в ToRet.Key значение Diagram.FindCell(Sample, ComputeHelper, CloseSite)
242 Если (ToRet.Key < 0)
244   Возвращает ToRet
246 Объявляет — double BestDistSq = DBL_MAX;
247 Записывает в ToRet.Value значение -1
248 Перебор — for (int32 NbrCell : Neighbors[ToRet.Key])
250   Объявляет — double DistSq = FVector::DistSquared(Sample, Sites[NbrCell]);
251   Если (DistSq < BestDistSq)
253     Записывает в ToRet.Value значение NbrCell
254     Записывает в BestDistSq значение DistSq
257 Возвращает ToRet
```

<a id="sym-1428578"></a>

## FVoronoiDiagramField::DistanceToClosest

Source/Runtime/Experimental/Voronoi/Public/Voronoi/Voronoi.h, строка 261 · function

```
double FVoronoiDiagramField::DistanceToClosest(const FVector & Sample,FVoronoiComputeHelper & ComputeHelper,double InvalidValue=TNumericLimits<double>::Lowest ())
```

AST · строки 261–270

```
263 Объявляет — FVector CloseSite;
264 Объявляет — int32 Cell = Diagram.FindCell(Sample, ComputeHelper, CloseSite);
265 Если (Cell < 0)
267   Возвращает InvalidValue
269 Возвращает FVector::Distance(Sample, CloseSite)
```

<a id="sym-1428579"></a>

## FVoronoiDiagramField::ClosestID

Source/Runtime/Experimental/Voronoi/Public/Voronoi/Voronoi.h, строка 272 · function

```
int32 FVoronoiDiagramField::ClosestID(const FVector & Sample,FVoronoiComputeHelper & ComputeHelper)
```

Возвращает результат Diagram.FindCell с аргументами Sample, ComputeHelper. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 272–275

```
274 Возвращает Diagram.FindCell(Sample, ComputeHelper)
```

<a id="sym-1428580"></a>

## IVoronoiPlugin::Get

Source/Runtime/Experimental/Voronoi/Public/Voronoi/VoronoiPlugin.h, строка 24 · function

```
IVoronoiPlugin & IVoronoiPlugin::Get()
```

Границы Ctags · строки 24–27

```
26 Возвращает FModuleManager::LoadModuleChecked< IVoronoiPlugin >( "IVoronoiPlugin" )
```

<a id="sym-1428581"></a>

## IVoronoiPlugin::IsAvailable

Source/Runtime/Experimental/Voronoi/Public/Voronoi/VoronoiPlugin.h, строка 34 · function

```
bool IVoronoiPlugin::IsAvailable()
```

AST · строки 34–37

```
36 Возвращает FModuleManager::Get().IsModuleLoaded( "IVoronoiPlugin" )
```

<a id="sym-1428582"></a>

## UExternalRpcRegistrationComponent::UExternalRpcRegistrationComponent

Source/Runtime/ExternalRPCRegistry/Private/ExternalRpcRegistrationComponent.cpp, строка 21 · function

```
UExternalRpcRegistrationComponent::UExternalRpcRegistrationComponent()
```

AST · строки 21–25

```
23 Вызывает FParse::Value(FCommandLine::Get(), TEXT("externalrpclistenaddress="), ListenerAddress)
24 Вызывает FParse::Value(FCommandLine::Get(), TEXT("rpcsenderid="), SenderID)
```

<a id="sym-1428583"></a>

## UExternalRpcRegistrationComponent::GetJsonObjectFromRequestBody

Source/Runtime/ExternalRPCRegistry/Private/ExternalRpcRegistrationComponent.cpp, строка 27 · function

```
TSharedPtr<FJsonObject> UExternalRpcRegistrationComponent::GetJsonObjectFromRequestBody(const TArray<uint8> & InRequestBody)
```

AST · строки 27–42

```
29 Ветка препроцессора — #if WITH_RPC_REGISTRY
30   Объявляет — FUTF8ToTCHAR WByteBuffer(reinterpret_cast<const ANSICHAR*>(InRequestBody.GetData()), InRequestBody.Num());
31   Объявляет — const FString IncomingRequestBody = FString::ConstructFromPtrSize(WByteBuffer.Get(), WByteBuffer.Length());
32   Объявляет — TSharedPtr<FJsonObject> BodyObject = MakeShareable(new FJsonObject());
33   Объявляет — TSharedRef<TJsonReader<>> JsonReader = TJsonReaderFactory<>::Create(IncomingRequestBody);
35   Если (FJsonSerializer::Deserialize(JsonReader, BodyObject) && BodyObject.IsValid())
37     Возвращает BodyObject
41 Возвращает nullptr
```

<a id="sym-1428584"></a>

## UExternalRpcRegistrationComponent::DeregisterHttpCallbacks

Source/Runtime/ExternalRPCRegistry/Private/ExternalRpcRegistrationComponent.cpp, строка 44 · function

```
void UExternalRpcRegistrationComponent::DeregisterHttpCallbacks()
```

AST · строки 44–54

```
46 Ветка препроцессора — #if WITH_RPC_REGISTRY
47   Перебор — for (const FName& RouteName : RegisteredRoutes)
49     Вызывает UExternalRpcRegistry::GetInstance()->CleanUpRoute(RouteName)
51   Вызывает RegisteredRoutes.Empty()
52   Вызывает BroadcastRpcListChanged()
```

<a id="sym-1428585"></a>

## UExternalRpcRegistrationComponent::RegisterAlwaysOnHttpCallbacks

Source/Runtime/ExternalRPCRegistry/Private/ExternalRpcRegistrationComponent.cpp, строка 56 · function

```
void UExternalRpcRegistrationComponent::RegisterAlwaysOnHttpCallbacks()
```

AST · строки 56–61

```
58 Ветка препроцессора — #if WITH_RPC_REGISTRY
59   Вызывает BroadcastRpcListChanged()
```

<a id="sym-1428586"></a>

## UExternalRpcRegistrationComponent::HttpSendMessageToListener

Source/Runtime/ExternalRPCRegistry/Private/ExternalRpcRegistrationComponent.cpp, строка 63 · function

```
bool UExternalRpcRegistrationComponent::HttpSendMessageToListener(FString MessageCategory,FString MessagePayload)
```

AST · строки 63–106

```
65 Ветка препроцессора — #if WITH_RPC_REGISTRY
66   Если (ListenerAddress == TEXT("") || SenderID == TEXT(""))
69     Возвращает false
72   Объявляет — FString RequestUri = FString::Printf(TEXT("http://%s/sendmessage"), *ListenerAddress);
73   Объявляет — FHttpModule& HttpModule = FHttpModule::Get();
75   Объявляет — FString RequestString;
77   Объявляет — TSharedRef<IHttpRequest, ESPMode::ThreadSafe> MessageRequest = HttpModule.CreateRequest();
79   Объявляет — TSharedRef<TJsonWriter<>> JsonWriter = TJsonWriterFactory<>::Create(&RequestString);
80   Вызывает JsonWriter->WriteObjectStart()
81   Вызывает JsonWriter->WriteValue(TEXT("senderid"), SenderID)
82   Вызывает JsonWriter->WriteValue(TEXT("category"), MessageCategory)
83   Вызывает JsonWriter->WriteValue(TEXT("payload"), MessagePayload)
84   Вызывает JsonWriter->WriteObjectEnd()
85   Вызывает JsonWriter->Close()
87   Вызывает MessageRequest->SetVerb(TEXT("POST"))
88   Вызывает MessageRequest->SetHeader(TEXT("Content-Type"), TEXT("application/json"))
89   Вызывает MessageRequest->SetContentAsString(RequestString)
90   Вызывает MessageRequest->SetURL(RequestUri)
92   Объявляет — bool bRequestProcessed = MessageRequest->ProcessRequest();
94   Если (bRequestProcessed)
96     Вызывает GLog->Log(TEXT("BotRPC"), ELogVerbosity::Log, FString::Printf(TEXT("Successfully sent message to %s from SenderID %s! body: %s"), *MessageRequest->GetURL(), *SenderID, *RequestString))
98   Иначе
100     Вызывает GLog->Log(TEXT("BotRPC"), ELogVerbosity::Error, FString::Printf(TEXT("Failed to send message to %s from SenderID %s!"), *MessageRequest->GetURL(), *SenderID))
102   Возвращает bRequestProcessed
103   Ветка препроцессора — #else
104     Возвращает false
```

<a id="sym-1428587"></a>

## UExternalRpcRegistrationComponent::BroadcastRpcListChanged

Source/Runtime/ExternalRPCRegistry/Private/ExternalRpcRegistrationComponent.cpp, строка 107 · function

```
void UExternalRpcRegistrationComponent::BroadcastRpcListChanged()
```

AST · строки 107–112

```
109 Ветка препроцессора — #if WITH_RPC_REGISTRY
110   Вызывает HttpSendMessageToListener(TEXT("RpcRegistry"), TEXT("RpcListUpdated"))
```

<a id="sym-1428588"></a>

## UExternalRpcRegistrationComponent::CreateSimpleResponse

Source/Runtime/ExternalRPCRegistry/Private/ExternalRpcRegistrationComponent.cpp, строка 113 · function

```
TUniquePtr<FHttpServerResponse> UExternalRpcRegistrationComponent::CreateSimpleResponse(bool bInWasSuccessful,FString InValue,bool bInFatal)
```

AST · строки 113–124

```
115 Объявляет — FString ResponseStr;
116 Объявляет — TSharedRef<TJsonWriter<>> JsonWriter = TJsonWriterFactory<>::Create(&ResponseStr);
117 Вызывает JsonWriter->WriteObjectStart()
118 Вызывает JsonWriter->WriteValue(TEXT("succeeded"), bInWasSuccessful)
119 Вызывает JsonWriter->WriteValue(TEXT("value"), InValue)
120 Вызывает JsonWriter->WriteValue(TEXT("fatal"), bInFatal)
121 Вызывает JsonWriter->WriteObjectEnd()
122 Вызывает JsonWriter->Close()
123 Возвращает FHttpServerResponse::Create(ResponseStr, TEXT("application/json"))
```

<a id="sym-1428589"></a>

## UExternalRpcRegistrationComponent::CreateRouteHandle

Source/Runtime/ExternalRPCRegistry/Private/ExternalRpcRegistrationComponent.cpp, строка 126 · function

```
FHttpRequestHandler UExternalRpcRegistrationComponent::CreateRouteHandle(TDelegate<bool (const FHttpServerRequest & Request,const FHttpResultCallback & OnComplete)> InFunc)
```

AST · строки 126–180

```
128 Объявляет — FHttpRequestHandler OutHandler = nullptr;
129 Ветка препроцессора — #if WITH_RPC_REGISTRY
130   Записывает в OutHandler значение FHttpRequestHandler::CreateLambda([this, InFunc](const FHttpServerRequest& Request, const FHttpResultCallback& OnComplete) { // If we have a security token enabled, make sure we're honoring it. if (SecuritySecret != "") { if (!Request.Headers.Find(TEXT("authToken"))) { TUniquePtr<FHttpServerResponse> Response = CreateSimpleResponse(false, TEXT("Missing authToken header")); Response->Code = EHttpServerResponseCodes::Forbidden; OnComplete(MoveTemp(Response)); return true; } TArray<FString> ExistingHeader = Request.Headers[TEXT("authToken")]; if (ExistingHeader[0] != SecuritySecret) { TUniquePtr<FHttpServerResponse> Response = CreateSimpleResponse(false, TEXT("Incorrect authToken header value")); Response->Code = EHttpServerResponseCodes::Forbidden; OnComplete(MoveTemp(Response)); return true; } } UExternalRpcRegistry::GetInstance()->AddRequestToLedger(Request); FHttpResultCallback CompletionCallback; TSharedPtr<FJsonObject> RequestJson = GetJsonObjectFromRequestBody(Request.Body); if (RequestJson.IsValid() && RequestJson->HasField(TEXT("CaptureExecutionTime")) && RequestJson->GetBoolField(TEXT("CaptureExecutionTime"))) { FRpcTimingContext TimingContext; TimingContext.StartTiming(); CompletionCallback = [this, OnComplete, TimingContext](TUniquePtr<FHttpServerResponse> Response) mutable { TimingContext.StopTiming(); // Inject timing into response JSON AppendTimingContextToResponse(Response, TimingContext); // Call original OnComplete to send response OnComplete(MoveTemp(Response)); }; } else { CompletionCallback = OnComplete; } return InFunc.Execute(Request, CompletionCallback); })
179 Возвращает OutHandler
```

<a id="sym-1428590"></a>

## UExternalRpcRegistrationComponent::CreateRouteHandle::__anon97910eb90102

Source/Runtime/ExternalRPCRegistry/Private/ExternalRpcRegistrationComponent.cpp, строка 131 · function

```
UExternalRpcRegistrationComponent::CreateRouteHandle::__anon97910eb90102(const FHttpServerRequest& Request, const FHttpResultCallback& OnComplete)
```

Лямбда AST · строки 131–177

```
130 Захват лямбды — [this, InFunc]
133 Если (SecuritySecret != "")
135   Если (!Request.Headers.Find(TEXT("authToken")))
137     Объявляет — TUniquePtr<FHttpServerResponse> Response = CreateSimpleResponse(false, TEXT("Missing authToken header"));
138     Записывает в Response->Code значение EHttpServerResponseCodes::Forbidden
139     Вызывает OnComplete(MoveTemp(Response))
140     Возвращает true
142   Объявляет — TArray<FString> ExistingHeader = Request.Headers[TEXT("authToken")];
143   Если (ExistingHeader[0] != SecuritySecret)
145     Объявляет — TUniquePtr<FHttpServerResponse> Response = CreateSimpleResponse(false, TEXT("Incorrect authToken header value"));
146     Записывает в Response->Code значение EHttpServerResponseCodes::Forbidden
147     Вызывает OnComplete(MoveTemp(Response))
148     Возвращает true
152 Вызывает UExternalRpcRegistry::GetInstance()->AddRequestToLedger(Request)
154 Объявляет — FHttpResultCallback CompletionCallback;
155 Объявляет — TSharedPtr<FJsonObject> RequestJson = GetJsonObjectFromRequestBody(Request.Body);
156 Если (RequestJson.IsValid() && RequestJson->HasField(TEXT("CaptureExecutionTime")) && RequestJson->GetBoolField(TEXT("CaptureExecutionTime")))
158   Объявляет — FRpcTimingContext TimingContext;
159   Вызывает TimingContext.StartTiming()
161   Записывает в CompletionCallback значение [this, OnComplete, TimingContext](TUniquePtr<FHttpServerResponse> Response) mutable { TimingContext.StopTiming(); // Inject timing into response JSON AppendTimingContextToResponse(Response, TimingContext); // Call original OnComplete to send response OnComplete(MoveTemp(Response)); }
171 Иначе
173   Записывает в CompletionCallback значение OnComplete
176 Возвращает InFunc.Execute(Request, CompletionCallback)
```

<a id="sym-1428591"></a>

## UExternalRpcRegistrationComponent::CreateRouteHandle::__anon97910eb90102::__anon97910eb90202

Source/Runtime/ExternalRPCRegistry/Private/ExternalRpcRegistrationComponent.cpp, строка 162 · function

```
UExternalRpcRegistrationComponent::CreateRouteHandle::__anon97910eb90102::__anon97910eb90202(TUniquePtr<FHttpServerResponse> Response)
```

Лямбда AST · строки 162–169

```
161 Захват лямбды — [this, OnComplete, TimingContext]
163 Вызывает TimingContext.StopTiming()
165 Вызывает AppendTimingContextToResponse(Response, TimingContext)
168 Вызывает OnComplete(MoveTemp(Response))
```

<a id="sym-1428592"></a>

## UExternalRpcRegistrationComponent::RegisterHttpCallback

Source/Runtime/ExternalRPCRegistry/Private/ExternalRpcRegistrationComponent.cpp, строка 183 · function

```
void UExternalRpcRegistrationComponent::RegisterHttpCallback(FExternalRouteInfo InRouteInfo,const FHttpRequestHandler & Handler,bool bOverrideIfBound)
```

AST · строки 183–190

```
185 Ветка препроцессора — #if WITH_RPC_REGISTRY
186   Объявляет — const FName RouteName = InRouteInfo.RouteName;
187   Вызывает UExternalRpcRegistry::GetInstance()->RegisterNewRoute(MoveTemp(InRouteInfo), Handler, bOverrideIfBound)
188   Вызывает RegisteredRoutes.Add(RouteName)
```

<a id="sym-1428593"></a>

## UExternalRpcRegistrationComponent::RegisterHttpCallback

Source/Runtime/ExternalRPCRegistry/Private/ExternalRpcRegistrationComponent.cpp, строка 192 · function

```
void UExternalRpcRegistrationComponent::RegisterHttpCallback(FName RouteName,const FHttpPath & HttpPath,const EHttpServerRequestVerbs & RequestVerbs,const FHttpRequestHandler & Handler,bool bOverrideIfBound,FString OptionalCategory,FString OptionalContentType,TArray<FExternalRpcArgumentDesc> OptionalInArguments)
```

AST · строки 192–204

```
194 Ветка препроцессора — #if WITH_RPC_REGISTRY
195   Объявляет — FExternalRouteInfo NewRouteInfo;
196   Записывает в NewRouteInfo.RouteName значение RouteName
197   Записывает в NewRouteInfo.RoutePath значение HttpPath
198   Записывает в NewRouteInfo.RequestVerbs значение RequestVerbs
199   Записывает в NewRouteInfo.InputContentType значение MoveTemp(OptionalContentType)
200   Записывает в NewRouteInfo.ExpectedArguments значение MoveTemp(OptionalInArguments)
201   Записывает в NewRouteInfo.RpcCategory значение OptionalCategory
202   Вызывает RegisterHttpCallback(MoveTemp(NewRouteInfo), Handler, bOverrideIfBound)
```

<a id="sym-1428594"></a>

## UExternalRpcRegistrationComponent::HttpUpdateIpOnListener

Source/Runtime/ExternalRPCRegistry/Private/ExternalRpcRegistrationComponent.cpp, строка 205 · function

```
bool UExternalRpcRegistrationComponent::HttpUpdateIpOnListener(FString TargetName,FString NewIP)
```

AST · строки 205–247

```
207 Ветка препроцессора — #if WITH_RPC_REGISTRY && !PLATFORM_WINDOWS
208   Если (TargetName == TEXT("") || NewIP == TEXT(""))
211     Вызывает GLog->Log(TEXT("BotRPC"), ELogVerbosity::Error, FString::Printf(TEXT("UpdateTargetIp Failed to send TargetName:  %s   NewIP: %s"), *TargetName, *NewIP))
212     Возвращает false
214   Объявляет — FString RequestUri = FString::Printf(TEXT("http://%s/updateip"), *ListenerAddress);
215   Объявляет — FHttpModule& HttpModule = FHttpModule::Get();
217   Объявляет — FString RequestString;
219   Объявляет — TSharedRef<IHttpRequest, ESPMode::ThreadSafe> MessageRequest = HttpModule.CreateRequest();
221   Объявляет — TSharedRef<TJsonWriter<>> JsonWriter = TJsonWriterFactory<>::Create(&RequestString);
222   Вызывает JsonWriter->WriteObjectStart()
223   Вызывает JsonWriter->WriteValue(TEXT("target"), TargetName)
224   Вызывает JsonWriter->WriteValue(TEXT("newip"), NewIP)
225   Вызывает JsonWriter->WriteObjectEnd()
226   Вызывает JsonWriter->Close()
228   Вызывает MessageRequest->SetVerb(TEXT("POST"))
229   Вызывает MessageRequest->SetHeader(TEXT("Content-Type"), TEXT("application/json"))
230   Вызывает MessageRequest->SetContentAsString(RequestString)
231   Вызывает MessageRequest->SetURL(RequestUri)
233   Объявляет — bool bRequestProcessed = MessageRequest->ProcessRequest();
235   Если (bRequestProcessed)
237     Вызывает GLog->Log(TEXT("BotRPC"), ELogVerbosity::Log, FString::Printf(TEXT("UpdateTargetIp: Successfully sent message to %s from SenderID %s! body: %s"), *MessageRequest->GetURL(), *SenderID, *RequestString))
239   Иначе
241     Вызывает GLog->Log(TEXT("BotRPC"), ELogVerbosity::Error, FString::Printf(TEXT("UpdateTargetIp Failed to send message to %s from SenderID %s!"), *MessageRequest->GetURL(), *SenderID))
243   Возвращает bRequestProcessed
244   Ветка препроцессора — #else
245     Возвращает false
```

<a id="sym-1428595"></a>

## UExternalRpcRegistrationComponent::AppendTimingContextToResponse

Source/Runtime/ExternalRPCRegistry/Private/ExternalRpcRegistrationComponent.cpp, строка 249 · function

```
void UExternalRpcRegistrationComponent::AppendTimingContextToResponse(TUniquePtr<FHttpServerResponse> & InResponse,FRpcTimingContext & InTimingContext)
```

AST · строки 249–289

```
251 Ветка препроцессора — #if WITH_RPC_REGISTRY
252   Если (!InResponse.IsValid() || InResponse->Body.IsEmpty())
254     Завершает вызов без значения
258   Объявляет — bool bIsJson = false;
259   Если (const TArray<FString>* ContentTypeHeaders = InResponse->Headers.Find(TEXT("Content-Type")))
261     Перебор — for (const FString& ContentType : *ContentTypeHeaders)
263       Если (ContentType.Contains(TEXT("application/json"), ESearchCase::IgnoreCase))
265         Записывает в bIsJson значение true
266         Выходит из ближайшего цикла или switch — break;
270   Если (!bIsJson)
272     Завершает вызов без значения
275   Объявляет — TSharedPtr<FJsonObject> ResponseJson = GetJsonObjectFromRequestBody(InResponse->Body);
276   Вызывает ResponseJson->SetNumberField(TEXT("ExecutionTimeMs"), InTimingContext.ExecutionTimeMs)
279   Объявляет — FString ResponseStr;
280   Объявляет — TSharedRef<TJsonWriter<>> Writer = TJsonWriterFactory<>::Create(&ResponseStr);
281   Вызывает FJsonSerializer::Serialize(ResponseJson.ToSharedRef(), Writer)
284   Объявляет — FTCHARToUTF8 ConvertToUtf8(*ResponseStr);
285   Объявляет — const uint8* ConvertToUtf8Bytes = (reinterpret_cast<const uint8*>(ConvertToUtf8.Get()));
286   Вызывает InResponse->Body.Empty()
287   Вызывает InResponse->Body.Append(ConvertToUtf8Bytes, ConvertToUtf8.Length())
```

<a id="sym-1428596"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/ExternalRPCRegistry/Private/ExternalRpcRegistry.cpp, строка 22 · prototype

```
DEFINE_LOG_CATEGORY(LogExternalRpcRegistry)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1428597"></a>

## GetHttpRouteVerbString

Source/Runtime/ExternalRPCRegistry/Private/ExternalRpcRegistry.cpp, строка 27 · function

```
FString GetHttpRouteVerbString(EHttpServerRequestVerbs InVerbs)
```

AST · строки 27–59

```
29 Ветка препроцессора — #if WITH_RPC_REGISTRY
30   Выбор ветви — switch (InVerbs)
32     Ветка EHttpServerRequestVerbs::VERB_POST
34       Возвращает TEXT("POST")
36     Ветка EHttpServerRequestVerbs::VERB_PUT
38       Возвращает TEXT("PUT")
40     Ветка EHttpServerRequestVerbs::VERB_GET
42       Возвращает TEXT("GET")
44     Ветка EHttpServerRequestVerbs::VERB_PATCH
46       Возвращает TEXT("PATCH")
48     Ветка EHttpServerRequestVerbs::VERB_DELETE
50       Возвращает TEXT("DELETE")
52     Ветка EHttpServerRequestVerbs::VERB_NONE
54       Возвращает TEXT("NONE")
58 Возвращает TEXT("UNKNOWN")
```

<a id="sym-1428598"></a>

## UExternalRpcRegistry::IsActiveRpcCategory

Source/Runtime/ExternalRPCRegistry/Private/ExternalRpcRegistry.cpp, строка 61 · function

```
bool UExternalRpcRegistry::IsActiveRpcCategory(FString InCategory)
```

AST · строки 61–70

```
63 Ветка препроцессора — #if WITH_RPC_REGISTRY
64   Если (!ActiveRpcCategories.Num() || ActiveRpcCategories.Contains(InCategory))
66     Возвращает true
69 Возвращает false
```

<a id="sym-1428599"></a>

## UExternalRpcRegistry::~UExternalRpcRegistry

Source/Runtime/ExternalRPCRegistry/Private/ExternalRpcRegistry.cpp, строка 72 · function

```
UExternalRpcRegistry::~UExternalRpcRegistry()
```

Передаёт управление CleanUpAllRoutes без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 72–75

```
74 Вызывает CleanUpAllRoutes()
```

<a id="sym-1428600"></a>

## UExternalRpcRegistry::GetRpcConfig

Source/Runtime/ExternalRPCRegistry/Private/ExternalRpcRegistry.cpp, строка 78 · function

```
const FRpcConfig & UExternalRpcRegistry::GetRpcConfig()
```

Границы Ctags · строки 78–162

```
80 Объявляет — static FRpcConfig Config;
81 Объявляет — static bool bHasInitialized = false;
83 Если (bHasInitialized)
85   Возвращает Config
87 Записывает в bHasInitialized значение true
91 Объявляет — int PortNum;
92 Цикл — for (const TCHAR* Cursor = FCommandLine::Get(); (Cursor != nullptr) && FParse::Value(Cursor, TEXT("-rpcport="), PortNum, &Cursor); )
94   Вызывает Config.ActiveHostPorts.AddUnique(PortNum)
96   Если (!Config.PortMapping.Contains(TEXT("Default")))
98     Вызывает Config.PortMapping.Add(TEXT("Default"), PortNum)
103 Объявляет — FString ConfigName;
104 Цикл — for (const TCHAR* Cursor = FCommandLine::Get(); (Cursor != nullptr) && FParse::Value(Cursor, TEXT("-rpcconfig="), ConfigName, false, &Cursor); )
106   Объявляет — const FConfigSection* Section = GConfig->GetSection(*ConfigName, false, GEngineIni);
107   Если (Section)
109     Объявляет — FString SelectorType;
111     Перебор — for (const TPair<FName, FConfigValue>& Pair : *Section)
114       Если (Pair.Key == TEXT("__Selector"))
116         Записывает в SelectorType значение Pair.Value.GetValue()
117         Переходит к следующей итерации — continue;
120       Объявляет — int Port = FCString::Atoi(*Pair.Value.GetValue());
121       Если (Port > 0)
123         Вызывает Config.PortMapping.Add(Pair.Key.ToString(), Port)
128     Объявляет — FString ActiveName = "Default";
130     Если (SelectorType == TEXT("RuntimeMode"))
132       Записывает в ActiveName значение GIsEditor ? TEXT("Editor") : GIsServer ? TEXT("Server") : TEXT("Client")
135     Иначе
138       Вызывает FParse::Value(FCommandLine::Get(), TEXT("-rpcname="), ActiveName)
142     Записывает в PortNum значение Config.PortMapping.FindRef(ActiveName)
144     Если (PortNum > 0)
147       Если (ActiveName == TEXT("Client"))
149         Объявляет — int ClientNum = 0;
150         Если (FParse::Value(FCommandLine::Get(), TEXT("-RpcClientNum="), ClientNum) && ClientNum >= 0 && ClientNum < 1000)
152           Обновляет PortNum операцией += с ClientNum
156       Вызывает Config.ActiveHostPorts.AddUnique(PortNum)
161 Возвращает Config
```

<a id="sym-1428601"></a>

## UExternalRpcRegistry::IsEnabled

Source/Runtime/ExternalRPCRegistry/Private/ExternalRpcRegistry.cpp, строка 164 · function

```
bool UExternalRpcRegistry::IsEnabled()
```

AST · строки 164–173

```
166 Ветка препроцессора — #if WITH_RPC_REGISTRY
167   Если (GetRpcConfig().ActiveHostPorts.Num() > 0)
169     Возвращает true
172 Возвращает false
```

<a id="sym-1428602"></a>

## UExternalRpcRegistry::GetInstance

Source/Runtime/ExternalRPCRegistry/Private/ExternalRpcRegistry.cpp, строка 175 · function

```
UExternalRpcRegistry * UExternalRpcRegistry::GetInstance()
```

AST · строки 175–231

```
177 Ветка препроцессора — #if WITH_RPC_REGISTRY
178   Если (ObjectInstance == nullptr)
180     Записывает в ObjectInstance значение NewObject<UExternalRpcRegistry>()
181     Объявляет — FString InCommandLineValue;
182     Если (FParse::Value(FCommandLine::Get(), TEXT("enabledrpccategories="), InCommandLineValue))
184       Объявляет — TArray<FString> Substrings;
185       Вызывает InCommandLineValue.ParseIntoArray(Substrings, TEXT(","))
186       Цикл — for (int i = 0; i < Substrings.Num(); i++)
188         Если (!ObjectInstance->ActiveRpcCategories.Contains(Substrings[i]))
190           Вызывает ObjectInstance->ActiveRpcCategories.Add(Substrings[i])
197     Записывает в ObjectInstance->PortsToUse значение GetRpcConfig().ActiveHostPorts
198     Если (ObjectInstance->PortsToUse.Num() == 0)
200       Вызывает ObjectInstance->PortsToUse.Add(0)
203     Вызывает FParse::Value(FCommandLine::Get(), TEXT("rpcledgersize="), ObjectInstance->RequestLedgerCapacity)
207     Объявляет — FHttpRequestHandler ListRoutesRequestHandler = FHttpRequestHandler::CreateUObject(ObjectInstance, &ThisClass::HttpListOpenRoutes);
208     Вызывает ObjectInstance->RegisterNewRoute(TEXT("ListRegisteredRpcs"), FHttpPath("/listrpcs"), EHttpServerRequestVerbs::VERB_GET, ListRoutesRequestHandler, true, true)
211     Объявляет — FHttpRequestHandler PrintLedgerRequestHandler = FHttpRequestHandler::CreateUObject(ObjectInstance, &ThisClass::HttpPrintRequestLedger);
213     Вызывает ObjectInstance->RegisterNewRoute(TEXT("GetRequestHistory"), FHttpPath("/requesthistory"), EHttpServerRequestVerbs::VERB_GET, PrintLedgerRequestHandler, true, true)
216     Объявляет — FHttpRequestHandler ListOASv3RequestHandler = FHttpRequestHandler::CreateUObject(ObjectInstance, &ThisClass::HttpListOASv3JSONRoutes);
218     Вызывает ObjectInstance->RegisterNewRoute(TEXT("ListSwaggerJson"), FHttpPath("/swagger.json"), EHttpServerRequestVerbs::VERB_GET, ListOASv3RequestHandler, true, true)
221     Объявляет — FHttpRequestHandler SwaggerUIHandler = FHttpRequestHandler::CreateUObject(ObjectInstance, &ThisClass::HttpSwaggerUI);
222     Вызывает ObjectInstance->RegisterNewRoute(TEXT("SwaggerUIHTML"), FHttpPath("/swagger/index.html"), EHttpServerRequestVerbs::VERB_GET, SwaggerUIHandler, true, true)
225     Вызывает FHttpServerModule::Get().StartAllListeners()
227     Вызывает ObjectInstance->AddToRoot()
230 Возвращает ObjectInstance
```

<a id="sym-1428603"></a>

## UExternalRpcRegistry::GetRegisteredRoute

Source/Runtime/ExternalRPCRegistry/Private/ExternalRpcRegistry.cpp, строка 233 · function

```
bool UExternalRpcRegistry::GetRegisteredRoute(FName RouteName,FExternalRouteInfo & OutRouteInfo)
```

AST · строки 233–247

```
235 Ветка препроцессора — #if WITH_RPC_REGISTRY
236   Если (RegisteredRoutes.Find(RouteName))
238     Записывает в OutRouteInfo.RouteName значение RouteName
239     Записывает в OutRouteInfo.RoutePath значение RegisteredRoutes[RouteName].Handle->Path
240     Записывает в OutRouteInfo.RequestVerbs значение RegisteredRoutes[RouteName].Handle->Verbs
241     Записывает в OutRouteInfo.InputContentType значение RegisteredRoutes[RouteName].InputContentType
242     Записывает в OutRouteInfo.ExpectedArguments значение RegisteredRoutes[RouteName].ExpectedArguments
243     Возвращает true
246 Возвращает false
```

<a id="sym-1428604"></a>

## UExternalRpcRegistry::RegisterNewRouteWithArguments

Source/Runtime/ExternalRPCRegistry/Private/ExternalRpcRegistry.cpp, строка 249 · function

```
void UExternalRpcRegistry::RegisterNewRouteWithArguments(FName RouteName,const FHttpPath & HttpPath,const EHttpServerRequestVerbs & RequestVerbs,const FHttpRequestHandler & Handler,TArray<FExternalRpcArgumentDesc> InArguments,bool bOverrideIfBound,bool bIsAlwaysOn,FString OptionalCategory,FString OptionalContentType)
```

AST · строки 249–266

```
251 Ветка препроцессора — #if WITH_RPC_REGISTRY
252   Если (!IsEnabled())
254     Завершает вызов без значения
256   Объявляет — FExternalRouteInfo InRouteInfo;
257   Записывает в InRouteInfo.RouteName значение RouteName
258   Записывает в InRouteInfo.RoutePath значение HttpPath
259   Записывает в InRouteInfo.RequestVerbs значение RequestVerbs
260   Записывает в InRouteInfo.InputContentType значение OptionalContentType
261   Записывает в InRouteInfo.ExpectedArguments значение MoveTemp(InArguments)
262   Записывает в InRouteInfo.RpcCategory значение OptionalCategory
263   Записывает в InRouteInfo.bAlwaysOn значение bIsAlwaysOn
264   Вызывает RegisterNewRoute(MoveTemp(InRouteInfo), Handler, bOverrideIfBound)
```

<a id="sym-1428605"></a>

## UExternalRpcRegistry::RegisterNewRoute

Source/Runtime/ExternalRPCRegistry/Private/ExternalRpcRegistry.cpp, строка 269 · function

```
void UExternalRpcRegistry::RegisterNewRoute(FName RouteName,const FHttpPath & HttpPath,const EHttpServerRequestVerbs & RequestVerbs,const FHttpRequestHandler & Handler,bool bOverrideIfBound,bool bIsAlwaysOn,FString OptionalCategory,FString OptionalContentType,FString OptionalExpectedFormat)
```

AST · строки 269–285

```
271 Ветка препроцессора — #if WITH_RPC_REGISTRY
272   Если (!IsEnabled())
274     Завершает вызов без значения
276   Объявляет — FExternalRouteInfo InRouteInfo;
277   Записывает в InRouteInfo.RouteName значение RouteName
278   Записывает в InRouteInfo.RoutePath значение HttpPath
279   Записывает в InRouteInfo.RequestVerbs значение RequestVerbs
280   Записывает в InRouteInfo.InputContentType значение OptionalContentType
281   Записывает в InRouteInfo.RpcCategory значение OptionalCategory
282   Записывает в InRouteInfo.bAlwaysOn значение bIsAlwaysOn
283   Вызывает RegisterNewRoute(MoveTemp(InRouteInfo), Handler, bOverrideIfBound)
```

<a id="sym-1428606"></a>

## UExternalRpcRegistry::RegisterNewRoute

Source/Runtime/ExternalRPCRegistry/Private/ExternalRpcRegistry.cpp, строка 287 · function

```
void UExternalRpcRegistry::RegisterNewRoute(FExternalRouteInfo InRouteInfo,const FHttpRequestHandler & Handler,bool bOverrideIfBound)
```

AST · строки 287–339

```
289 Ветка препроцессора — #if WITH_RPC_REGISTRY
290   Если (!IsEnabled())
292     Завершает вызов без значения
295   Если (!InRouteInfo.bAlwaysOn && !IsActiveRpcCategory(InRouteInfo.RpcCategory))
297     Завершает вызов без значения
303   Перебор — for (int PortToUse : PortsToUse)
305     Объявляет — TSharedPtr<IHttpRouter> HttpRouter = FHttpServerModule::Get().GetHttpRouter(PortToUse);
308     Объявляет — FName RoutePortName = InRouteInfo.RouteName;
309     Если (PortsToUse.Num() > 1)
311       Записывает в RoutePortName значение *FString::Printf(TEXT("%s.%d"), *InRouteInfo.RouteName.ToString(), PortToUse)
314     Если (RegisteredRoutes.Find(RoutePortName))
316       Если (!bOverrideIfBound)
318         Вызывает UE_LOGF(LogExternalRpcRegistry, Warning, "Route with friendly key %ls already exists at location %ls - skipping duplicate registration.", *RoutePortName.ToString(), *InRouteInfo.RoutePath.GetPath())
319         Завершает вызов без значения
321       Вызывает UE_LOGF(LogExternalRpcRegistry, Log, "Overwriting route at friendly key %ls - from %ls to %ls ", *RoutePortName.ToString(), *RegisteredRoutes[RoutePortName].Handle->Path, *InRouteInfo.RoutePath.GetPath())
323       Вызывает HttpRouter->UnbindRoute(RegisteredRoutes[RoutePortName].Handle)
327     Вызывает MultiPortRouteMapping.Add(RoutePortName, InRouteInfo.RouteName)
329     Объявляет — FExternalRouteDesc RouteDesc;
330     Записывает в RouteDesc.Handle значение HttpRouter->BindRoute(InRouteInfo.RoutePath, InRouteInfo.RequestVerbs, Handler)
331     Записывает в RouteDesc.InputContentType значение InRouteInfo.InputContentType
332     Записывает в RouteDesc.ExpectedArguments значение InRouteInfo.ExpectedArguments
333     Записывает в RouteDesc.RpcCategory значение InRouteInfo.RpcCategory
334     Вызывает RegisteredRoutes.Add(RoutePortName, RouteDesc)
335     Вызывает UE_LOGF(LogExternalRpcRegistry, Log, "Route name %ls was bound!", *RoutePortName.ToString())
```

<a id="sym-1428607"></a>

## UExternalRpcRegistry::CleanUpAllRoutes

Source/Runtime/ExternalRPCRegistry/Private/ExternalRpcRegistry.cpp, строка 341 · function

```
void UExternalRpcRegistry::CleanUpAllRoutes()
```

AST · строки 341–351

```
343 Ветка препроцессора — #if WITH_RPC_REGISTRY
344   Объявляет — TArray<FName> OutRouteKeys;
345   Вызывает RegisteredRoutes.GetKeys(OutRouteKeys)
346   Перебор — for (const FName& RouteKey : OutRouteKeys)
348     Вызывает CleanUpRoute(RouteKey)
```

<a id="sym-1428608"></a>

## UExternalRpcRegistry::CleanUpRoute

Source/Runtime/ExternalRPCRegistry/Private/ExternalRpcRegistry.cpp, строка 353 · function

```
void UExternalRpcRegistry::CleanUpRoute(FName RouteName,bool bFailIfUnbound)
```

AST · строки 353–392

```
355 Ветка препроцессора — #if WITH_RPC_REGISTRY
356   Если (RegisteredRoutes.Find(RouteName))
359     Объявляет — int Port = 0;
360     Если (PortsToUse.Num() > 1)
362       Объявляет — FString RouteNameString = RouteName.ToString();
363       Объявляет — int DotIndex;
364       Если (!RouteNameString.FindLastChar('.', DotIndex))
366         Вызывает UE_LOGF(LogExternalRpcRegistry, Warning, "Expected a .portnum in the route name %ls when using multiport", *RouteNameString)
367         Вызывает check(!bFailIfUnbound)
368         Завершает вызов без значения
370       Записывает в Port значение FCString::Atoi(*RouteNameString.Mid(DotIndex + 1))
372     Иначе
374       Записывает в Port значение PortsToUse[0]
378     Вызывает MultiPortRouteMapping.Remove(RouteName)
380     Объявляет — TSharedPtr<IHttpRouter> HttpRouter = FHttpServerModule::Get().GetHttpRouter(Port);
381     Вызывает HttpRouter->UnbindRoute(RegisteredRoutes[RouteName].Handle)
382     Вызывает RegisteredRoutes.Remove(RouteName)
383     Вызывает UE_LOGF(LogExternalRpcRegistry, Log, "Route name %ls was unbound!", *RouteName.ToString())
385   Иначе
387     Вызывает UE_LOGF(LogExternalRpcRegistry, Warning, "Route name %ls does not exist, could not unbind.", *RouteName.ToString())
388     Вызывает check(!bFailIfUnbound)
```

<a id="sym-1428609"></a>

## UExternalRpcRegistry::HttpListOpenRoutes

Source/Runtime/ExternalRPCRegistry/Private/ExternalRpcRegistry.cpp, строка 394 · function

```
bool UExternalRpcRegistry::HttpListOpenRoutes(const FHttpServerRequest & Request,const FHttpResultCallback & OnComplete)
```

AST · строки 394–434

```
396 Ветка препроцессора — #if WITH_RPC_REGISTRY
397   Объявляет — FString ResponseStr;
398   Объявляет — TSharedRef<TJsonWriter<>> JsonWriter = TJsonWriterFactory<>::Create(&ResponseStr);
399   Вызывает JsonWriter->WriteArrayStart()
400   Перебор — for (const TPair<FName, FName>& RouteKeyPair : MultiPortRouteMapping)
402     Объявляет — FName RouteKey = RouteKeyPair.Key;
403     Вызывает JsonWriter->WriteObjectStart()
404     Вызывает JsonWriter->WriteValue(TEXT("name"), RouteKeyPair.Value.ToString())
405     Вызывает JsonWriter->WriteValue(TEXT("route"), RegisteredRoutes[RouteKey].Handle->Path)
406     Вызывает JsonWriter->WriteValue(TEXT("verb"), GetHttpRouteVerbString(RegisteredRoutes[RouteKey].Handle->Verbs))
407     Если (!RegisteredRoutes[RouteKey].InputContentType.IsEmpty())
409       Вызывает JsonWriter->WriteValue(TEXT("inputContentType"), RegisteredRoutes[RouteKey].InputContentType)
411     Если (!RegisteredRoutes[RouteKey].ExpectedArguments.IsEmpty())
413       Вызывает JsonWriter->WriteArrayStart(TEXT("args"))
414       Перебор — for (const FExternalRpcArgumentDesc& ArgDesc : RegisteredRoutes[RouteKey].ExpectedArguments)
416         Вызывает JsonWriter->WriteObjectStart()
417         Вызывает JsonWriter->WriteValue(TEXT("name"), ArgDesc.Name)
418         Вызывает JsonWriter->WriteValue(TEXT("type"), ArgDesc.Type)
419         Вызывает JsonWriter->WriteValue(TEXT("desc"), ArgDesc.Desc)
420         Вызывает JsonWriter->WriteValue(TEXT("optional"), ArgDesc.bIsOptional)
421         Вызывает JsonWriter->WriteObjectEnd()
423       Вызывает JsonWriter->WriteArrayEnd()
425     Вызывает JsonWriter->WriteObjectEnd()
427   Вызывает JsonWriter->WriteArrayEnd()
428   Вызывает JsonWriter->Close()
429   Объявляет — auto Response = FHttpServerResponse::Create(ResponseStr, TEXT("application/json"));
430   Вызывает Response->Headers.Add(TEXT("Access-Control-Allow-Origin"), { TEXT("*") })
431   Вызывает OnComplete(MoveTemp(Response))
433 Возвращает true
```

<a id="sym-1428610"></a>

## UExternalRpcRegistry::AddRequestToLedger

Source/Runtime/ExternalRPCRegistry/Private/ExternalRpcRegistry.cpp, строка 435 · function

```
void UExternalRpcRegistry::AddRequestToLedger(const FHttpServerRequest & Request)
```

AST · строки 435–453

```
437 Ветка препроцессора — #if WITH_RPC_REGISTRY
438   Если (Request.Headers.Find(TEXT("rpcname")))
440     Объявляет — FRpcLedgerEntry NewEntry;
441     Записывает в NewEntry.RpcName значение Request.Headers[TEXT("rpcname")][0]
442     Объявляет — FUTF8ToTCHAR WByteBuffer(reinterpret_cast<const ANSICHAR*>(Request.Body.GetData()), Request.Body.Num());
443     Записывает в NewEntry.RequestBody значение FString::ConstructFromPtrSize(WByteBuffer.Get(), WByteBuffer.Length())
444     Записывает в NewEntry.RequestTime значение FDateTime::UtcNow()
445     Вызывает RequestLedger.Add(NewEntry)
448   Цикл с условием — while (RequestLedger.Num() > RequestLedgerCapacity)
450     Вызывает RequestLedger.RemoveAt(0)
```

<a id="sym-1428611"></a>

## UExternalRpcRegistry::HttpPrintRequestLedger

Source/Runtime/ExternalRPCRegistry/Private/ExternalRpcRegistry.cpp, строка 455 · function

```
bool UExternalRpcRegistry::HttpPrintRequestLedger(const FHttpServerRequest & Request,const FHttpResultCallback & OnComplete)
```

AST · строки 455–477

```
457 Ветка препроцессора — #if WITH_RPC_REGISTRY
458   Объявляет — FString ResponseStr;
459   Объявляет — TSharedRef<TJsonWriter<>> JsonWriter = TJsonWriterFactory<>::Create(&ResponseStr);
460   Вызывает JsonWriter->WriteArrayStart()
461   Перебор — for (const FRpcLedgerEntry& LoggedRequest : RequestLedger)
463     Вызывает JsonWriter->WriteObjectStart()
464     Вызывает JsonWriter->WriteValue(TEXT("rpcname"), LoggedRequest.RpcName)
465     Вызывает JsonWriter->WriteValue(TEXT("requesttimestamp"), LoggedRequest.RequestTime.ToString())
466     Вызывает JsonWriter->WriteValue(TEXT("requestbody"), LoggedRequest.RequestBody)
468     Вызывает JsonWriter->WriteObjectEnd()
470   Вызывает JsonWriter->WriteArrayEnd()
471   Вызывает JsonWriter->Close()
472   Объявляет — auto Response = FHttpServerResponse::Create(ResponseStr, TEXT("application/json"));
473   Вызывает Response->Headers.Add(TEXT("Access-Control-Allow-Origin"), { TEXT("*") })
474   Вызывает OnComplete(MoveTemp(Response))
476 Возвращает true
```

<a id="sym-1428612"></a>

## UExternalRpcRegistry::HttpSwaggerUI

Source/Runtime/ExternalRPCRegistry/Private/ExternalRpcRegistry.cpp, строка 479 · function

```
bool UExternalRpcRegistry::HttpSwaggerUI(const FHttpServerRequest & Request,const FHttpResultCallback & OnComplete)
```

AST · строки 479–529

```
481 Ветка препроцессора — #if WITH_RPC_REGISTRY
483   Объявляет — FString ResponseStr = R"(<!DOCTYPE html>
<html lang="en">
<head>
  <meta charset="utf-8" />
  <meta name="viewport" content="width=device-width, initial-scale=1" />
  <meta
    name="description"
    content="SwaggerUI"
  />
  <title>SwaggerUI</title>
  <link rel="stylesheet" href="https://unpkg.com/swagger-ui-dist@4.4.1/swagger-ui.css" />
</head>
<body>
  <div id="swagger-ui"></div>
  <script src="https://unpkg.com/swagger-ui-dist@4.4.1/swagger-ui-bundle.js" crossorigin></script>
  <script src="https://unpkg.com/swagger-ui-dist@4.4.1/swagger-ui-standalone-preset.js" crossorigin></script>
  <script>
    window.onload = () => {
      window.ui = SwaggerUIBundle({
        url: 'http://{0}:{1}/swagger.json',
        dom_id: '#swagger-ui',
      });
    };
  </script>
</body>
</html>)";
511   Объявляет — FString Address;
512   Если (FParse::Value(FCommandLine::Get(), TEXT("MULTIHOMEHTTP="), Address))
514   Иначе
514     Если (FParse::Value(FCommandLine::Get(), TEXT("MULTIHOME="), Address))
516     Иначе
518       Записывает в Address значение TEXT("127.0.0.1")
522   Объявляет — FStringFormatOrderedArguments Args{ Address, PortsToUse[0]};
523   Объявляет — FString ListFormat = FString::Format(*ResponseStr, Args);
524   Объявляет — auto Response = FHttpServerResponse::Create(ListFormat, TEXT("text/html"));
525   Вызывает Response->Headers.Add(TEXT("Access-Control-Allow-Origin"), { TEXT("*") })
526   Вызывает OnComplete(MoveTemp(Response))
528 Возвращает true
```

<a id="sym-1428613"></a>

## UExternalRpcRegistry::HttpListOASv3JSONRoutes

Source/Runtime/ExternalRPCRegistry/Private/ExternalRpcRegistry.cpp, строка 531 · function

```
bool UExternalRpcRegistry::HttpListOASv3JSONRoutes(const FHttpServerRequest & Request,const FHttpResultCallback & OnComplete)
```

AST · строки 531–669

```
533 Ветка препроцессора — #if WITH_RPC_REGISTRY
534   Объявляет — FString ResponseStr;
535   Объявляет — TArray<FName> OutRouteKeys;
536   Вызывает RegisteredRoutes.GetKeys(OutRouteKeys)
537   Объявляет — TSharedRef<TJsonWriter<>> JsonWriter = TJsonWriterFactory<>::Create(&ResponseStr);
540   Вызывает JsonWriter->WriteObjectStart()
544   Вызывает JsonWriter->WriteValue(TEXT("openapi"), TEXT("3.0.0"))
546   Вызывает JsonWriter->WriteObjectStart(TEXT("info"))
547   Вызывает JsonWriter->WriteValue(TEXT("title"), FString::Printf(TEXT("UE-%s - RPC API"), FApp::GetProjectName()))
548   Вызывает JsonWriter->WriteValue(TEXT("description"), TEXT("Auto-generated Swagger API"))
549   Вызывает JsonWriter->WriteValue(TEXT("version"), FApp::GetBuildVersion())
550   Вызывает JsonWriter->WriteObjectEnd()
552   Вызывает JsonWriter->WriteArrayStart(TEXT("servers"))
555   Объявляет — TArray<FString> Addresses;
557   Объявляет — FString MultiHomeFromCommandLine;
558   Если (FParse::Value(FCommandLine::Get(), TEXT("MULTIHOMEHTTP="), MultiHomeFromCommandLine))
560     Вызывает Addresses.Push(MultiHomeFromCommandLine)
561   Иначе
561     Если (FParse::Value(FCommandLine::Get(), TEXT("MULTIHOME="), MultiHomeFromCommandLine))
563       Вызывает Addresses.Push(MultiHomeFromCommandLine)
566   Вызывает Addresses.Push(TEXT("127.0.0.1"))
567   Вызывает Addresses.Push(TEXT("localhost"))
569   Перебор — for (FString InternetAddr : Addresses)
571     Вызывает JsonWriter->WriteObjectStart()
573     Вызывает JsonWriter->WriteValue(TEXT("url"), FString::Printf(TEXT("http://%s:%d"), *InternetAddr, PortsToUse[0]))
574     Вызывает JsonWriter->WriteValue(TEXT("description"), TEXT("Default server access ip"))
575     Вызывает JsonWriter->WriteObjectEnd()
579   Вызывает JsonWriter->WriteArrayEnd()
581   Вызывает JsonWriter->WriteObjectStart(TEXT("paths"))
582   Перебор — for (const FName& RouteKey : OutRouteKeys)
584     Вызывает JsonWriter->WriteObjectStart(RegisteredRoutes[RouteKey].Handle->Path)
585     Вызывает JsonWriter->WriteObjectStart(GetHttpRouteVerbString(RegisteredRoutes[RouteKey].Handle->Verbs).ToLower())
586     Вызывает JsonWriter->WriteValue(TEXT("summary"), RouteKey.ToString())
587     Вызывает JsonWriter->WriteValue(TEXT("operationId"), RouteKey.ToString())
589     Если (!RegisteredRoutes[RouteKey].RpcCategory.IsEmpty())
591       Вызывает JsonWriter->WriteArrayStart(TEXT("tags"))
592       Вызывает JsonWriter->WriteValue(RegisteredRoutes[RouteKey].RpcCategory)
593       Вызывает JsonWriter->WriteArrayEnd()
598     Если (!RegisteredRoutes[RouteKey].InputContentType.IsEmpty())
600       Вызывает JsonWriter->WriteValue(TEXT("description"), RegisteredRoutes[RouteKey].InputContentType)
602     Иначе
604       Вызывает JsonWriter->WriteValue(TEXT("description"), TEXT("No content type required to call this."))
607     Если (!RegisteredRoutes[RouteKey].ExpectedArguments.IsEmpty())
609       Вызывает JsonWriter->WriteObjectStart(TEXT("requestBody"))
610       Вызывает JsonWriter->WriteObjectStart(TEXT("content"))
611       Вызывает JsonWriter->WriteObjectStart(TEXT("application/json"))
613       Вызывает JsonWriter->WriteObjectStart(TEXT("schema"))
614       Вызывает JsonWriter->WriteValue(TEXT("type"), TEXT("object"))
616       Вызывает JsonWriter->WriteObjectStart(TEXT("properties"))
617       Объявляет — TArray<FString> RequiredObjects;
618       Перебор — for (const FExternalRpcArgumentDesc& ArgDesc : RegisteredRoutes[RouteKey].ExpectedArguments)
620         Вызывает JsonWriter->WriteObjectStart(ArgDesc.Name)
623         Вызывает JsonWriter->WriteValue(TEXT("description"), ArgDesc.Desc)
625         Вызывает JsonWriter->WriteValue(TEXT("type"), TEXT("string"))
627         Если (!ArgDesc.bIsOptional)
629           Вызывает RequiredObjects.Push(ArgDesc.Name)
632         Вызывает JsonWriter->WriteObjectEnd()
634       Вызывает JsonWriter->WriteObjectEnd()
636       Если (RequiredObjects.Num() > 0)
638         Вызывает JsonWriter->WriteArrayStart("required")
639         Перебор — for (FString RequiredName : RequiredObjects)
641           Вызывает JsonWriter->WriteValue(RequiredName)
643         Вызывает JsonWriter->WriteArrayEnd()
645       Вызывает JsonWriter->WriteObjectEnd()
647       Вызывает JsonWriter->WriteObjectEnd()
648       Вызывает JsonWriter->WriteObjectEnd()
649       Вызывает JsonWriter->WriteObjectEnd()
652     Вызывает JsonWriter->WriteObjectStart(TEXT("responses"))
653     Вызывает JsonWriter->WriteObjectStart(TEXT("200"))
654     Вызывает JsonWriter->WriteValue(TEXT("description"), TEXT("Successful return."))
655     Вызывает JsonWriter->WriteObjectEnd()
656     Вызывает JsonWriter->WriteObjectEnd()
658     Вызывает JsonWriter->WriteObjectEnd()
659     Вызывает JsonWriter->WriteObjectEnd()
661   Вызывает JsonWriter->WriteObjectEnd()
662   Вызывает JsonWriter->WriteObjectEnd()
663   Вызывает JsonWriter->Close()
664   Объявляет — auto Response = FHttpServerResponse::Create(ResponseStr, TEXT("application/json"));
665   Вызывает Response->Headers.Add(TEXT("Access-Control-Allow-Origin"), { TEXT("*") })
666   Вызывает OnComplete(MoveTemp(Response))
668 Возвращает true
```

<a id="sym-1428614"></a>

## IMPLEMENT_MODULE

Source/Runtime/ExternalRPCRegistry/Private/ExternalRpcRegistry.cpp, строка 671 · prototype

```
IMPLEMENT_MODULE(FDefaultModuleImpl,ExternalRpcRegistry)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1428615"></a>

## UExternalRpcRegistrationComponent::UExternalRpcRegistrationComponent

Source/Runtime/ExternalRPCRegistry/Public/ExternalRpcRegistrationComponent.h, строка 39 · prototype

```
UE_API UExternalRpcRegistrationComponent::UExternalRpcRegistrationComponent()
```

[Разбор связанной реализации](symbols-1429.md#sym-1428582)

<a id="sym-1428616"></a>

## UExternalRpcRegistrationComponent::GetJsonObjectFromRequestBody

Source/Runtime/ExternalRPCRegistry/Public/ExternalRpcRegistrationComponent.h, строка 48 · prototype

```
UE_API TSharedPtr<FJsonObject> UExternalRpcRegistrationComponent::GetJsonObjectFromRequestBody(const TArray<uint8> & InRequestBody)
```

[Разбор связанной реализации](symbols-1429.md#sym-1428583)

Комментарий исходника

```
Deserializes the incoming request body into a JSON object

@param  InRequestBody  Incoming array of bytes from the request

@return Valid JSON object on a successful deserialization; otherwise returns a nullptr
```

<a id="sym-1428617"></a>

## UExternalRpcRegistrationComponent::DeregisterHttpCallbacks

Source/Runtime/ExternalRPCRegistry/Public/ExternalRpcRegistrationComponent.h, строка 53 · prototype

```
UE_API void UExternalRpcRegistrationComponent::DeregisterHttpCallbacks()
```

[Разбор связанной реализации](symbols-1429.md#sym-1428584)

Комментарий исходника

```
Deregisters and cleans up all routes managed by this component.
```

<a id="sym-1428618"></a>

## UExternalRpcRegistrationComponent::RegisterAlwaysOnHttpCallbacks

Source/Runtime/ExternalRPCRegistry/Public/ExternalRpcRegistrationComponent.h, строка 58 · prototype

```
UE_API void UExternalRpcRegistrationComponent::RegisterAlwaysOnHttpCallbacks()
```

[Разбор связанной реализации](symbols-1429.md#sym-1428585)

Комментарий исходника

```
Registration function for RPCs that should always be enabled as long as this Registration Component is active.
```

<a id="sym-1428619"></a>

## UExternalRpcRegistrationComponent::BroadcastRpcListChanged

Source/Runtime/ExternalRPCRegistry/Public/ExternalRpcRegistrationComponent.h, строка 63 · prototype

```
UE_API void UExternalRpcRegistrationComponent::BroadcastRpcListChanged()
```

[Разбор связанной реализации](symbols-1429.md#sym-1428587)

Комментарий исходника

```
Function called when RPCs are registered or deregistered to notify any listeners that they need to refresh their RPC list.
```

<a id="sym-1428620"></a>

## UExternalRpcRegistrationComponent::RegisterHttpCallback

Source/Runtime/ExternalRPCRegistry/Public/ExternalRpcRegistrationComponent.h, строка 71 · prototype

```
UE_API void UExternalRpcRegistrationComponent::RegisterHttpCallback(FExternalRouteInfo InRouteInfo,const FHttpRequestHandler & Handler,bool bOverrideIfBound=false)
```

[Разбор связанной реализации](symbols-1429.md#sym-1428592)

Комментарий исходника

```
Hooks up a given delegate to the assigned route for external access. Use if you already have an FExternalRouteInfo object.

@param  InRouteInfo A fully initialized FExternalRouteInfo object that describes the overall endpoint.
@param  Handler  The function delegate to call when this route is accessed.
@param  bOverrideIfBound  Whether or not this registry should override any previously registered route.
```

<a id="sym-1428621"></a>

## UExternalRpcRegistrationComponent::RegisterHttpCallback

Source/Runtime/ExternalRPCRegistry/Public/ExternalRpcRegistrationComponent.h, строка 84 · prototype

```
UE_API void UExternalRpcRegistrationComponent::RegisterHttpCallback(FName RouteName,const FHttpPath & HttpPath,const EHttpServerRequestVerbs & RequestVerbs,const FHttpRequestHandler & Handler,bool bOverrideIfBound=false,FString OptionalCategory=TEXT (""),FString OptionalContentType={},TArray<FExternalRpcArgumentDesc> OptionalInArguments=TArray<FExternalRpcArgumentDesc> ())
```

[Разбор связанной реализации](symbols-1429.md#sym-1428593)

Комментарий исходника

```
Hooks up a given delegate to the assigned route for external access. Handles creation of FExternalRouteInfo from its core parts.

@param  RouteName   The friendly name of the route - used frequently in gauntlet for easier use.
@param  HttpPath  Desired route for this delegate. Will be appended onto http://<host>:<listenport>
@param  RequestVerbs  Verbs that should be accepted on this route.
@param  Handler  The function delegate to call when this route is accessed.
@param  bOverrideIfBound  Whether or not this registry should override any previously registered delegate at this route.
@param  OptionalCategory  An optional category that can be added for organizational purposes
@param  OptionalContentType  The sort of content type that is expected for the request body
@param  OptionalInArguments  A list of arguments expected by this route. Can be set to optional or mandatory.
```

<a id="sym-1428622"></a>

## UExternalRpcRegistrationComponent::HttpSendMessageToListener

Source/Runtime/ExternalRPCRegistry/Public/ExternalRpcRegistrationComponent.h, строка 95 · prototype

```
UE_API bool UExternalRpcRegistrationComponent::HttpSendMessageToListener(FString MessageCategory,FString MessagePayload)
```

[Разбор связанной реализации](symbols-1429.md#sym-1428586)

Комментарий исходника

```
Send a message to all listeners with a custom category and payload for consumption by external processes.

@param  MessageCategory   The category of the message to be sent.
@param  MessagePayload  The payload of the message to be sent.

@return Always needs to return true because of how the HttpRequest works.
```

<a id="sym-1428623"></a>

## UExternalRpcRegistrationComponent::HttpUpdateIpOnListener

Source/Runtime/ExternalRPCRegistry/Public/ExternalRpcRegistrationComponent.h, строка 105 · prototype

```
UE_API bool UExternalRpcRegistrationComponent::HttpUpdateIpOnListener(FString TargetName,FString MessagePayload)
```

[Разбор связанной реализации](symbols-1429.md#sym-1428594)

Комментарий исходника

```
Send a message to all listeners describing the game IP of the current process.
Mostly used when dealing with devices that have more than one IP to signify what its hostname should be.

@param  TargetName   The name of the target process updating its ip.
@param  MessagePayload  The IP of the process.

@return Always needs to return true because of how the HttpRequest works.
```

<a id="sym-1428624"></a>

## UExternalRpcRegistrationComponent::CreateRouteHandle

Source/Runtime/ExternalRPCRegistry/Public/ExternalRpcRegistrationComponent.h, строка 111 · prototype

```
UE_API FHttpRequestHandler UExternalRpcRegistrationComponent::CreateRouteHandle(TDelegate<bool (const FHttpServerRequest & Request,const FHttpResultCallback & OnComplete)> InFunc)
```

[Разбор связанной реализации](symbols-1429.md#sym-1428589)

Комментарий исходника

```
Creates an Http Request Handler that gets routed through the additional handling of the ExternalRpcRegistry
@param  InFunc   A delegate to be prepared for attachment to a route.
@return An FHttpRequestHandler delegate object that can be assigned a route in RegisterHttpCallback
```

<a id="sym-1428625"></a>

## UExternalRpcRegistrationComponent::CreateSimpleResponse

Source/Runtime/ExternalRPCRegistry/Public/ExternalRpcRegistrationComponent.h, строка 120 · prototype

```
UE_API TUniquePtr<FHttpServerResponse> UExternalRpcRegistrationComponent::CreateSimpleResponse(bool bInWasSuccessful,FString InValue="",bool bInFatal=false)
```

[Разбор связанной реализации](symbols-1429.md#sym-1428588)

Комментарий исходника

```
Generates a simple Json response object with success and reason for use when returning a response.

@param  bInWasSuccessful   Whether or not the Rpc completed successfully
@param  InValue  Optional result description string that will be returned with the success bool
@param  bInFatal  Whether or not the response should be considered fatal and not worth retrying.
```

<a id="sym-1428626"></a>

## UExternalRpcRegistrationComponent::AppendTimingContextToResponse

Source/Runtime/ExternalRPCRegistry/Public/ExternalRpcRegistrationComponent.h, строка 130 · prototype

```
UE_API void UExternalRpcRegistrationComponent::AppendTimingContextToResponse(TUniquePtr<FHttpServerResponse> & InResponse,FRpcTimingContext & InTimingContext)
```

[Разбор связанной реализации](symbols-1429.md#sym-1428595)

Комментарий исходника

```
Appends timing context information to a response 

@param  InResponse		The response to append execution time to
@param  InTimingContext  Handle to the timing context that was used to measure the execution time
```

<a id="sym-1428627"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/ExternalRPCRegistry/Public/ExternalRpcRegistry.h, строка 22 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogExternalRpcRegistry,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1428628"></a>

## FExternalRpcArgumentDesc::FExternalRpcArgumentDesc

Source/Runtime/ExternalRPCRegistry/Public/ExternalRpcRegistry.h, строка 34 · prototype

```
FExternalRpcArgumentDesc::FExternalRpcArgumentDesc()
```

Явное объявление · строки 34–34

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1428629"></a>

## FExternalRpcArgumentDesc::FExternalRpcArgumentDesc

Source/Runtime/ExternalRPCRegistry/Public/ExternalRpcRegistry.h, строка 35 · function

```
FExternalRpcArgumentDesc::FExternalRpcArgumentDesc(FString InName,FString InType,FString InDesc,bool bInIsOptional=false)
```

AST · строки 35–41

```
37 Записывает в Name значение InName
38 Записывает в Type значение InType
39 Записывает в Desc значение InDesc
40 Записывает в bIsOptional значение bInIsOptional
```

<a id="sym-1428630"></a>

## FExternalRpcArgumentDesc::operator ==

Source/Runtime/ExternalRPCRegistry/Public/ExternalRpcRegistry.h, строка 43 · function

```
bool FExternalRpcArgumentDesc::operator ==(const FExternalRpcArgumentDesc & Other) const
```

AST · строки 43–50

```
45 Возвращает Name == Other.Name && Type == Other.Type && Desc == Other.Desc && bIsOptional == Other.bIsOptional
```

<a id="sym-1428631"></a>

## FExternalRpcArgumentDesc::operator !=

Source/Runtime/ExternalRPCRegistry/Public/ExternalRpcRegistry.h, строка 52 · function

```
bool FExternalRpcArgumentDesc::operator !=(const FExternalRpcArgumentDesc & Other) const
```

AST · строки 52–55

```
54 Возвращает !(*this == Other)
```

<a id="sym-1428632"></a>

## FExternalRouteInfo::FExternalRouteInfo

Source/Runtime/ExternalRPCRegistry/Public/ExternalRpcRegistry.h, строка 71 · prototype

```
FExternalRouteInfo::FExternalRouteInfo()
```

Явное объявление · строки 71–71

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1428633"></a>

## FExternalRouteInfo::FExternalRouteInfo

Source/Runtime/ExternalRPCRegistry/Public/ExternalRpcRegistry.h, строка 73 · function

```
FExternalRouteInfo::FExternalRouteInfo(FName InRouteName,FHttpPath InRoutePath,EHttpServerRequestVerbs InRequestVerbs,FString InCategory=TEXT ("Unknown"),bool bInAlwaysOn=false,FString InContentType={},TArray<FExternalRpcArgumentDesc> InArguments=TArray<FExternalRpcArgumentDesc> ())
```

AST · строки 73–82

```
75 Записывает в RouteName значение InRouteName
76 Записывает в RoutePath значение InRoutePath
77 Записывает в RequestVerbs значение InRequestVerbs
78 Записывает в InputContentType значение InContentType
79 Записывает в ExpectedArguments значение InArguments
80 Записывает в RpcCategory значение InCategory
81 Записывает в bAlwaysOn значение false
```

<a id="sym-1428634"></a>

## FExternalRouteInfo::operator ==

Source/Runtime/ExternalRPCRegistry/Public/ExternalRpcRegistry.h, строка 84 · function

```
bool FExternalRouteInfo::operator ==(const FExternalRouteInfo & Other) const
```

AST · строки 84–94

```
86 Возвращает RouteName == Other.RouteName && RoutePath == Other.RoutePath && RequestVerbs == Other.RequestVerbs && InputContentType == Other.InputContentType && ExpectedArguments == Other.ExpectedArguments && RpcCategory == Other.RpcCategory && bAlwaysOn == Other.bAlwaysOn
```

<a id="sym-1428635"></a>

## FExternalRouteInfo::operator !=

Source/Runtime/ExternalRPCRegistry/Public/ExternalRpcRegistry.h, строка 96 · function

```
bool FExternalRouteInfo::operator !=(const FExternalRouteInfo & Other) const
```

AST · строки 96–99

```
98 Возвращает !(*this == Other)
```

<a id="sym-1428636"></a>

## FExternalRouteDesc::FExternalRouteDesc

Source/Runtime/ExternalRPCRegistry/Public/ExternalRpcRegistry.h, строка 111 · prototype

```
FExternalRouteDesc::FExternalRouteDesc()
```

Явное объявление · строки 111–111

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1428637"></a>

## FExternalRouteDesc::FExternalRouteDesc

Source/Runtime/ExternalRPCRegistry/Public/ExternalRpcRegistry.h, строка 112 · function

```
FExternalRouteDesc::FExternalRouteDesc(FHttpRouteHandle InHandle,FString InContentType,TArray<FExternalRpcArgumentDesc> InArguments,FString InCategory="")
```

AST · строки 112–118

```
114 Записывает в Handle значение InHandle
115 Записывает в InputContentType значение InContentType
116 Записывает в ExpectedArguments значение InArguments
117 Записывает в RpcCategory значение InCategory
```

<a id="sym-1428638"></a>

## FRpcLedgerEntry::FRpcLedgerEntry

Source/Runtime/ExternalRPCRegistry/Public/ExternalRpcRegistry.h, строка 129 · prototype

```
FRpcLedgerEntry::FRpcLedgerEntry()
```

Явное объявление · строки 129–129

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1428639"></a>

## FRpcLedgerEntry::FRpcLedgerEntry

Source/Runtime/ExternalRPCRegistry/Public/ExternalRpcRegistry.h, строка 130 · function

```
FRpcLedgerEntry::FRpcLedgerEntry(FString InName,FString InBody)
```

AST · строки 130–135

```
132 Записывает в RpcName значение InName
133 Записывает в RequestBody значение InBody
134 Записывает в RequestTime значение FDateTime::UtcNow()
```

<a id="sym-1428640"></a>

## FRpcConfig::FRpcConfig

Source/Runtime/ExternalRPCRegistry/Public/ExternalRpcRegistry.h, строка 143 · prototype

```
FRpcConfig::FRpcConfig()
```

Явное объявление · строки 143–143

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1428641"></a>

## FRpcTimingContext::FRpcTimingContext

Source/Runtime/ExternalRPCRegistry/Public/ExternalRpcRegistry.h, строка 163 · function

```
FRpcTimingContext::FRpcTimingContext()
```

AST · строки 163–165

```
164 Инициализирует — : ExecutionTimeMs(-1.0)
165 Пустое тело функции.
```

<a id="sym-1428642"></a>

## FRpcTimingContext::StartTiming

Source/Runtime/ExternalRPCRegistry/Public/ExternalRpcRegistry.h, строка 167 · function

```
void FRpcTimingContext::StartTiming()
```

AST · строки 167–170

```
169 Записывает в StartTime значение FDateTime::Now()
```

<a id="sym-1428643"></a>

## FRpcTimingContext::StopTiming

Source/Runtime/ExternalRPCRegistry/Public/ExternalRpcRegistry.h, строка 172 · function

```
double FRpcTimingContext::StopTiming()
```

AST · строки 172–176

```
174 Записывает в ExecutionTimeMs значение (FDateTime::Now() - StartTime).GetTotalMilliseconds()
175 Возвращает ExecutionTimeMs
```

<a id="sym-1428644"></a>

## UExternalRpcRegistry::GetInstance

Source/Runtime/ExternalRPCRegistry/Public/ExternalRpcRegistry.h, строка 200 · prototype

```
UExternalRpcRegistry * UExternalRpcRegistry::GetInstance()
```

[Разбор связанной реализации](symbols-1429.md#sym-1428602)

<a id="sym-1428645"></a>

## UExternalRpcRegistry::IsEnabled

Source/Runtime/ExternalRPCRegistry/Public/ExternalRpcRegistry.h, строка 201 · prototype

```
bool UExternalRpcRegistry::IsEnabled()
```

[Разбор связанной реализации](symbols-1429.md#sym-1428601)

<a id="sym-1428646"></a>

## UExternalRpcRegistry::GetRpcConfig

Source/Runtime/ExternalRPCRegistry/Public/ExternalRpcRegistry.h, строка 202 · prototype

```
const FRpcConfig & UExternalRpcRegistry::GetRpcConfig()
```

[Разбор связанной реализации](symbols-1429.md#sym-1428600)

<a id="sym-1428647"></a>

## UExternalRpcRegistry::~UExternalRpcRegistry

Source/Runtime/ExternalRPCRegistry/Public/ExternalRpcRegistry.h, строка 203 · prototype

```
UExternalRpcRegistry::~UExternalRpcRegistry()
```

[Разбор связанной реализации](symbols-1429.md#sym-1428599)

<a id="sym-1428648"></a>

## UExternalRpcRegistry::GetPortToUse

Source/Runtime/ExternalRPCRegistry/Public/ExternalRpcRegistry.h, строка 207 · function

```
int UExternalRpcRegistry::GetPortToUse()
```

AST · строки 207–210

```
209 Возвращает PortsToUse.Num() ? PortsToUse[0] : 0
```

<a id="sym-1428649"></a>

## UExternalRpcRegistry::IsActiveRpcCategory

Source/Runtime/ExternalRPCRegistry/Public/ExternalRpcRegistry.h, строка 215 · prototype

```
bool UExternalRpcRegistry::IsActiveRpcCategory(FString InCategory)
```

[Разбор связанной реализации](symbols-1429.md#sym-1428598)

Комментарий исходника

```
Check if this Rpc is from a category that is meant to be enabled.
```

<a id="sym-1428650"></a>

## UExternalRpcRegistry::GetRegisteredRoute

Source/Runtime/ExternalRPCRegistry/Public/ExternalRpcRegistry.h, строка 220 · prototype

```
bool UExternalRpcRegistry::GetRegisteredRoute(FName RouteName,FExternalRouteInfo & OutRouteInfo)
```

[Разбор связанной реализации](symbols-1429.md#sym-1428603)

Комментарий исходника

```
Try to get a route registered under given friendly name. Returns false if could not be found.
```

<a id="sym-1428651"></a>

## UExternalRpcRegistry::RegisterNewRoute

Source/Runtime/ExternalRPCRegistry/Public/ExternalRpcRegistry.h, строка 222 · prototype

```
void UExternalRpcRegistry::RegisterNewRoute(FExternalRouteInfo InRouteInfo,const FHttpRequestHandler & Handler,bool bOverrideIfBound=false)
```

[Разбор связанной реализации](symbols-1429.md#sym-1428606)

<a id="sym-1428652"></a>

## UExternalRpcRegistry::RegisterNewRouteWithArguments

Source/Runtime/ExternalRPCRegistry/Public/ExternalRpcRegistry.h, строка 228 · prototype

```
void UExternalRpcRegistry::RegisterNewRouteWithArguments(FName RouteName,const FHttpPath & HttpPath,const EHttpServerRequestVerbs & RequestVerbs,const FHttpRequestHandler & Handler,TArray<FExternalRpcArgumentDesc> InArguments,bool bOverrideIfBound=false,bool bIsAlwaysOn=false,FString OptionalCategory=TEXT ("Unknown"),FString OptionalContentType={})
```

[Разбор связанной реализации](symbols-1429.md#sym-1428604)

Комментарий исходника

```
Register a new route.
Will override existing routes if option is set, otherwise will error and fail to bind.
```

<a id="sym-1428653"></a>

## UExternalRpcRegistry::RegisterNewRoute

Source/Runtime/ExternalRPCRegistry/Public/ExternalRpcRegistry.h, строка 234 · prototype

```
void UExternalRpcRegistry::RegisterNewRoute(FName RouteName,const FHttpPath & HttpPath,const EHttpServerRequestVerbs & RequestVerbs,const FHttpRequestHandler & Handler,bool bOverrideIfBound=false,bool bIsAlwaysOn=false,FString OptionalCategory=TEXT ("Unknown"),FString OptionalContentType={},FString OptionalExpectedFormat={})
```

[Разбор связанной реализации](symbols-1429.md#sym-1428605)

Комментарий исходника

```
Deprecated way to register a new route.
Will override existing routes if option is set, otherwise will error and fail to bind.
```

<a id="sym-1428654"></a>

## UExternalRpcRegistry::CleanUpAllRoutes

Source/Runtime/ExternalRPCRegistry/Public/ExternalRpcRegistry.h, строка 239 · prototype

```
void UExternalRpcRegistry::CleanUpAllRoutes()
```

[Разбор связанной реализации](symbols-1429.md#sym-1428607)

Комментарий исходника

```
Clean up all routes - generally called as part of the destructor to make sure we don't have any function pointers dangling around.
```

<a id="sym-1428655"></a>

## UExternalRpcRegistry::CleanUpRoute

Source/Runtime/ExternalRPCRegistry/Public/ExternalRpcRegistry.h, строка 245 · prototype

```
void UExternalRpcRegistry::CleanUpRoute(FName RouteName,bool bFailIfUnbound=false)
```

[Разбор связанной реализации](symbols-1429.md#sym-1428608)

Комментарий исходника

```
Clean up a route.
Can be set to fail if trying to unbind an unbound route.
```

<a id="sym-1428656"></a>

## UExternalRpcRegistry::HttpListOpenRoutes

Source/Runtime/ExternalRPCRegistry/Public/ExternalRpcRegistry.h, строка 251 · prototype

```
bool UExternalRpcRegistry::HttpListOpenRoutes(const FHttpServerRequest & Request,const FHttpResultCallback & OnComplete)
```

[Разбор связанной реализации](symbols-1429.md#sym-1428609)

Комментарий исходника

```
Default Route Listing http call. Spits out all registered routes and describes them via a REST API call.
Always registered at /listrpcs GET by default
```

<a id="sym-1428657"></a>

## UExternalRpcRegistry::AddRequestToLedger

Source/Runtime/ExternalRPCRegistry/Public/ExternalRpcRegistry.h, строка 255 · prototype

```
void UExternalRpcRegistry::AddRequestToLedger(const FHttpServerRequest & Request)
```

[Разбор связанной реализации](symbols-1429.md#sym-1428610)

Комментарий исходника

```
Records an RPC call into the ledger, plus trims the ledger if it is too large.
```

<a id="sym-1428658"></a>

## UExternalRpcRegistry::HttpPrintRequestLedger

Source/Runtime/ExternalRPCRegistry/Public/ExternalRpcRegistry.h, строка 261 · prototype

```
bool UExternalRpcRegistry::HttpPrintRequestLedger(const FHttpServerRequest & Request,const FHttpResultCallback & OnComplete)
```

[Разбор связанной реализации](symbols-1429.md#sym-1428611)

Комментарий исходника

```
Default request history call. Lists all calls recorded in the ledger, showing RPC name, request time, request body
Always registered at /requesthistory GET by default
```

<a id="sym-1428659"></a>

## UExternalRpcRegistry::HttpListOASv3JSONRoutes

Source/Runtime/ExternalRPCRegistry/Public/ExternalRpcRegistry.h, строка 267 · prototype

```
bool UExternalRpcRegistry::HttpListOASv3JSONRoutes(const FHttpServerRequest & Request,const FHttpResultCallback & OnComplete)
```

[Разбор связанной реализации](symbols-1429.md#sym-1428613)

Комментарий исходника

```
Route Listing http, formatted for Swagger OASv3. Spits out all registered routes and describes them via a REST API call.
Always registered at /swagger.json GET by default
```

<a id="sym-1428660"></a>

## UExternalRpcRegistry::HttpSwaggerUI

Source/Runtime/ExternalRPCRegistry/Public/ExternalRpcRegistry.h, строка 274 · prototype

```
bool UExternalRpcRegistry::HttpSwaggerUI(const FHttpServerRequest & Request,const FHttpResultCallback & OnComplete)
```

[Разбор связанной реализации](symbols-1429.md#sym-1428612)

Комментарий исходника

```
Route Showing SwaggerUI using /swagger.json to describe the current REST API.
Always registered at /swagger/html.index GET by default
```

<a id="sym-1428661"></a>

## UEyeTrackerFunctionLibrary::IsEyeTrackerConnected

Source/Runtime/EyeTracker/Private/EyeTrackerFunctionLibrary.cpp, строка 9 · function

```
bool UEyeTrackerFunctionLibrary::IsEyeTrackerConnected()
```

AST · строки 9–19

```
11 Объявляет — IEyeTracker const* const ET = GEngine ? GEngine->EyeTrackingDevice.Get() : nullptr;
12 Если (ET)
14   Объявляет — EEyeTrackerStatus const Status = ET->GetEyeTrackerStatus();
15   Возвращает (Status != EEyeTrackerStatus::NotConnected)
18 Возвращает false
```

<a id="sym-1428662"></a>

## UEyeTrackerFunctionLibrary::IsStereoGazeDataAvailable

Source/Runtime/EyeTracker/Private/EyeTrackerFunctionLibrary.cpp, строка 21 · function

```
bool UEyeTrackerFunctionLibrary::IsStereoGazeDataAvailable()
```

AST · строки 21–30

```
23 Объявляет — IEyeTracker const* const ET = GEngine ? GEngine->EyeTrackingDevice.Get() : nullptr;
24 Если (ET)
26   Возвращает ET->IsStereoGazeDataAvailable()
29 Возвращает false
```

<a id="sym-1428663"></a>

## UEyeTrackerFunctionLibrary::GetGazeData

Source/Runtime/EyeTracker/Private/EyeTrackerFunctionLibrary.cpp, строка 32 · function

```
bool UEyeTrackerFunctionLibrary::GetGazeData(FEyeTrackerGazeData & OutGazeData)
```

AST · строки 32–42

```
34 Объявляет — IEyeTracker const* const ET = GEngine ? GEngine->EyeTrackingDevice.Get() : nullptr;
35 Если (ET)
37   Возвращает ET->GetEyeTrackerGazeData(OutGazeData)
40 Записывает в OutGazeData значение FEyeTrackerGazeData()
41 Возвращает false
```

<a id="sym-1428664"></a>

## UEyeTrackerFunctionLibrary::GetStereoGazeData

Source/Runtime/EyeTracker/Private/EyeTrackerFunctionLibrary.cpp, строка 44 · function

```
bool UEyeTrackerFunctionLibrary::GetStereoGazeData(FEyeTrackerStereoGazeData & OutGazeData)
```

AST · строки 44–54

```
46 Объявляет — IEyeTracker const* const ET = GEngine ? GEngine->EyeTrackingDevice.Get() : nullptr;
47 Если (ET)
49   Возвращает ET->GetEyeTrackerStereoGazeData(OutGazeData)
52 Записывает в OutGazeData значение FEyeTrackerStereoGazeData()
53 Возвращает false
```

<a id="sym-1428665"></a>

## UEyeTrackerFunctionLibrary::SetEyeTrackedPlayer

Source/Runtime/EyeTracker/Private/EyeTrackerFunctionLibrary.cpp, строка 56 · function

```
void UEyeTrackerFunctionLibrary::SetEyeTrackedPlayer(APlayerController * PlayerController)
```

AST · строки 56–63

```
58 Объявляет — IEyeTracker* const ET = GEngine ? GEngine->EyeTrackingDevice.Get() : nullptr;
59 Если (ET)
61   Вызывает ET->SetEyeTrackedPlayer(PlayerController)
```

<a id="sym-1428666"></a>

## IEyeTrackerModule::GetModularFeatureName

Source/Runtime/EyeTracker/Private/EyeTrackerModule.cpp, строка 6 · function

```
FName IEyeTrackerModule::GetModularFeatureName()
```

AST · строки 6–10

```
8 Объявляет — static const FName EyeTrackerModularFeatureName("EyeTracker");
9 Возвращает EyeTrackerModularFeatureName
```

<a id="sym-1428667"></a>

## FEyeTrackerModule::CreateEyeTracker

Source/Runtime/EyeTracker/Private/EyeTrackerModule.cpp, строка 15 · function

```
TSharedPtr<class IEyeTracker,ESPMode::ThreadSafe> FEyeTrackerModule::CreateEyeTracker()
```

AST · строки 15–19

```
17 Объявляет — TSharedPtr<IEyeTracker, ESPMode::ThreadSafe> DummyVal = nullptr;
18 Возвращает DummyVal
```

<a id="sym-1428668"></a>

## FEyeTrackerModule::GetModuleKeyName

Source/Runtime/EyeTracker/Private/EyeTrackerModule.cpp, строка 21 · function

```
FString FEyeTrackerModule::GetModuleKeyName() const
```

Возвращает результат FString с аргументами "Default". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–24

```
23 Возвращает FString("Default")
```

<a id="sym-1428669"></a>

## FEyeTrackerModule::IsEyeTrackerConnected

Source/Runtime/EyeTracker/Private/EyeTrackerModule.cpp, строка 26 · function

```
bool FEyeTrackerModule::IsEyeTrackerConnected() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 26–26

```
26 Возвращает false
```

<a id="sym-1428670"></a>

## IMPLEMENT_MODULE

Source/Runtime/EyeTracker/Private/EyeTrackerModule.cpp, строка 29 · prototype

```
IMPLEMENT_MODULE(FEyeTrackerModule,EyeTracker)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1428671"></a>

## UEyeTrackerFunctionLibrary::IsEyeTrackerConnected

Source/Runtime/EyeTracker/Public/EyeTrackerFunctionLibrary.h, строка 26 · prototype

```
UE_API bool UEyeTrackerFunctionLibrary::IsEyeTrackerConnected()
```

[Разбор связанной реализации](symbols-1429.md#sym-1428661)

Комментарий исходника

```
Returns whether or not the eye-tracking hardware is connected and ready to use. It may or may not actually be in use.
@return (Boolean)  true if eye tracker is connected and ready to use, false otherwise
```

<a id="sym-1428672"></a>

## UEyeTrackerFunctionLibrary::IsStereoGazeDataAvailable

Source/Runtime/EyeTracker/Public/EyeTrackerFunctionLibrary.h, строка 33 · prototype

```
UE_API bool UEyeTrackerFunctionLibrary::IsStereoGazeDataAvailable()
```

[Разбор связанной реализации](symbols-1429.md#sym-1428662)

Комментарий исходника

```
Returns whether or not the eye-tracking hardware is connected and ready to use. It may or may not actually be in use.
@return true if the connected eye tracker supports per-eye gaze data, false otherwise
```

<a id="sym-1428673"></a>

## UEyeTrackerFunctionLibrary::GetGazeData

Source/Runtime/EyeTracker/Public/EyeTrackerFunctionLibrary.h, строка 41 · prototype

```
UE_API bool UEyeTrackerFunctionLibrary::GetGazeData(FEyeTrackerGazeData & OutGazeData)
```

[Разбор связанной реализации](symbols-1429.md#sym-1428663)

Комментарий исходника

```
Returns unfied gaze data from the eye tracker. This is a single gaze ray, representing the fusion of both eyes.
@param PlayerController		The player for whom we are tracking. Null can be ok for some devices, but this may be necessary for others to determine viewport properties, etc.
@return						True if the returned gaze data is valid, false otherwise. A false return is likely to be common (e.g. the when user blinks).
```

<a id="sym-1428674"></a>

## UEyeTrackerFunctionLibrary::GetStereoGazeData

Source/Runtime/EyeTracker/Public/EyeTrackerFunctionLibrary.h, строка 49 · prototype

```
UE_API bool UEyeTrackerFunctionLibrary::GetStereoGazeData(FEyeTrackerStereoGazeData & OutGazeData)
```

[Разбор связанной реализации](symbols-1429.md#sym-1428664)

Комментарий исходника

```
Returns stereo gaze data from the eye tracker. This includes a gaze ray per eye, as well as a fixation point.
@param PlayerController		The player for whom we are tracking. Null can be ok for some devices, but this may be necessary for others to determine viewport properties, etc.
@return						True if the returned gaze data is valid, false otherwise. A false return is likely to be common (e.g. the when user blinks).
```

<a id="sym-1428675"></a>

## UEyeTrackerFunctionLibrary::SetEyeTrackedPlayer

Source/Runtime/EyeTracker/Public/EyeTrackerFunctionLibrary.h, строка 56 · prototype

```
UE_API void UEyeTrackerFunctionLibrary::SetEyeTrackedPlayer(APlayerController * PlayerController)
```

[Разбор связанной реализации](symbols-1429.md#sym-1428665)

Комментарий исходника

```
Specifies player being eye-tracked. This is not necessary for all devices, but is necessary for some to determine viewport properties, etc.
@param PlayerController		The player for whom we are tracking. Null can be ok for some devices, but this may be necessary for others to determine viewport properties, etc.
```

<a id="sym-1428676"></a>

## FEyeTrackerGazeData::FEyeTrackerGazeData

Source/Runtime/EyeTracker/Public/EyeTrackerTypes.h, строка 29 · function

```
FEyeTrackerGazeData::FEyeTrackerGazeData()
```

AST · строки 29–38

```
30 Инициализирует — : GazeOrigin(ForceInitToZero) , GazeDirection(ForceInitToZero) , FixationPoint(ForceInitToZero) , ConfidenceValue(0.f) , bIsLeftEyeBlink(false) , bIsRightEyeBlink(false) , LeftPupilDiameter(0.0f) , RightPupilDiameter(0.0f)
38 Пустое тело функции.
```

<a id="sym-1428677"></a>

## FEyeTrackerStereoGazeData::FEyeTrackerStereoGazeData

Source/Runtime/EyeTracker/Public/EyeTrackerTypes.h, строка 85 · function

```
FEyeTrackerStereoGazeData::FEyeTrackerStereoGazeData()
```

AST · строки 85–92

```
86 Инициализирует — : LeftEyeOrigin(ForceInitToZero) , LeftEyeDirection(ForceInitToZero) , RightEyeOrigin(ForceInitToZero) , RightEyeDirection(ForceInitToZero) , FixationPoint(ForceInitToZero) , ConfidenceValue(0.f)
92 Пустое тело функции.
```

<a id="sym-1428678"></a>

## IEyeTracker::SetEyeTrackedPlayer

Source/Runtime/EyeTracker/Public/IEyeTracker.h, строка 19 · prototype

```
void IEyeTracker::SetEyeTrackedPlayer(APlayerController * PlayerController)
```

Явное объявление · строки 19–19

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1428679"></a>

## IEyeTracker::GetEyeTrackerGazeData

Source/Runtime/EyeTracker/Public/IEyeTracker.h, строка 25 · prototype

```
bool IEyeTracker::GetEyeTrackerGazeData(FEyeTrackerGazeData & OutGazeData) const
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1428680"></a>

## IEyeTracker::GetEyeTrackerStereoGazeData

Source/Runtime/EyeTracker/Public/IEyeTracker.h, строка 31 · prototype

```
bool IEyeTracker::GetEyeTrackerStereoGazeData(FEyeTrackerStereoGazeData & OutGazeData) const
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1428681"></a>

## IEyeTracker::GetEyeTrackerStatus

Source/Runtime/EyeTracker/Public/IEyeTracker.h, строка 34 · prototype

```
EEyeTrackerStatus IEyeTracker::GetEyeTrackerStatus() const
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1428682"></a>

## IEyeTracker::IsStereoGazeDataAvailable

Source/Runtime/EyeTracker/Public/IEyeTracker.h, строка 37 · prototype

```
bool IEyeTracker::IsStereoGazeDataAvailable() const
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1428683"></a>

## IEyeTrackerModule::GetModularFeatureName

Source/Runtime/EyeTracker/Public/IEyeTrackerModule.h, строка 18 · prototype

```
FName IEyeTrackerModule::GetModularFeatureName()
```

[Разбор связанной реализации](symbols-1429.md#sym-1428666)

Комментарий исходника

```
Returns modular feature name for this module
```

<a id="sym-1428684"></a>

## IEyeTrackerModule::GetModuleKeyName

Source/Runtime/EyeTracker/Public/IEyeTrackerModule.h, строка 20 · prototype

```
FString IEyeTrackerModule::GetModuleKeyName() const
```

Явное объявление · строки 20–20

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1428685"></a>

## IEyeTrackerModule::GetModulePriority

Source/Runtime/EyeTracker/Public/IEyeTrackerModule.h, строка 25 · function

```
float IEyeTrackerModule::GetModulePriority() const
```

AST · строки 25–31

```
27 Объявляет — float ModulePriority = 0.f;
28 Объявляет — FString KeyName = GetModuleKeyName();
29 Вызывает GConfig->GetFloat(TEXT("EyeTrackerPluginPriority"), (!KeyName.IsEmpty() ? *KeyName : TEXT("Default")), ModulePriority, GEngineIni)
30 Возвращает ModulePriority
```

<a id="sym-1428686"></a>

## IEyeTrackerModule::FCompareModulePriority::operator ()

Source/Runtime/EyeTracker/Public/IEyeTrackerModule.h, строка 36 · function

```
bool IEyeTrackerModule::FCompareModulePriority::operator ()(IEyeTrackerModule & A,IEyeTrackerModule & B) const
```

AST · строки 36–39

```
38 Возвращает A.GetModulePriority() > B.GetModulePriority()
```

<a id="sym-1428687"></a>

## IEyeTrackerModule::Get

Source/Runtime/EyeTracker/Public/IEyeTrackerModule.h, строка 47 · function

```
IEyeTrackerModule & IEyeTrackerModule::Get()
```

Границы Ctags · строки 47–52

```
49 Объявляет — TArray<IEyeTrackerModule*> ETModules = IModularFeatures::Get().GetModularFeatureImplementations<IEyeTrackerModule>(GetModularFeatureName());
50 Вызывает ETModules.Sort(FCompareModulePriority())
51 Возвращает *ETModules[0]
```

<a id="sym-1428688"></a>

## IEyeTrackerModule::IsAvailable

Source/Runtime/EyeTracker/Public/IEyeTrackerModule.h, строка 59 · function

```
bool IEyeTrackerModule::IsAvailable()
```

AST · строки 59–62

```
61 Возвращает IModularFeatures::Get().IsModularFeatureAvailable(GetModularFeatureName())
```

<a id="sym-1428689"></a>

## IEyeTrackerModule::StartupModule

Source/Runtime/EyeTracker/Public/IEyeTrackerModule.h, строка 67 · function

```
void IEyeTrackerModule::StartupModule()
```

AST · строки 67–70

```
69 Вызывает IModularFeatures::Get().RegisterModularFeature(GetModularFeatureName(), this)
```

<a id="sym-1428690"></a>

## IEyeTrackerModule::IsEyeTrackerConnected

Source/Runtime/EyeTracker/Public/IEyeTrackerModule.h, строка 72 · prototype

```
bool IEyeTrackerModule::IsEyeTrackerConnected() const
```

Явное объявление · строки 72–72

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1428691"></a>

## IEyeTrackerModule::CreateEyeTracker

Source/Runtime/EyeTracker/Public/IEyeTrackerModule.h, строка 79 · prototype

```
TSharedPtr<class IEyeTracker,ESPMode::ThreadSafe> IEyeTrackerModule::CreateEyeTracker()
```

Явное объявление · строки 79–79

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1428692"></a>

## UE::FieldNotification::FFieldMulticastDelegate::Add

Source/Runtime/FieldNotification/Private/FieldNotificationDelegate.cpp, строка 11 · function

```
FDelegateHandle UE::FieldNotification::FFieldMulticastDelegate::Add(const UObject * InObject,FFieldId InFieldId,FDelegate InNewDelegate)
```

AST · строки 11–31

```
13 Если (!InNewDelegate.IsBound())
15   Возвращает FDelegateHandle()
18 Объявляет — FDelegateHandle Result = InNewDelegate.GetHandle();
19 Объявляет — FInvocationKey InvocationKey{ InObject, InFieldId, NAME_None };
20 Если (DelegateLockCount > 0)
22   Объявляет — const int32 Index = Delegates.Emplace(FInvocationElement{ InvocationKey, MoveTemp(InNewDelegate) });
23   Записывает в AddedEmplaceAt значение FMath::Min(AddedEmplaceAt, (uint16)Index)
25 Иначе
27   Объявляет — const int32 FoundIndex = UpperBound(InvocationKey);
28   Вызывает Delegates.EmplaceAt(FoundIndex, FInvocationElement{ InvocationKey, MoveTemp(InNewDelegate) })
30 Возвращает Result
```

<a id="sym-1428693"></a>

## UE::FieldNotification::FFieldMulticastDelegate::Add

Source/Runtime/FieldNotification/Private/FieldNotificationDelegate.cpp, строка 34 · function

```
FDelegateHandle UE::FieldNotification::FFieldMulticastDelegate::Add(const UObject * InObject,FFieldId InFieldId,const FDynamicDelegate & InDynamicDelegate)
```

AST · строки 34–55

```
36 Если (!InDynamicDelegate.IsBound())
38   Возвращает FDelegateHandle()
41 Объявляет — FDelegate NewDelegate = FDelegate::CreateUFunction(const_cast<UObject*>(InDynamicDelegate.GetUObject()), InDynamicDelegate.GetFunctionName());
42 Объявляет — FDelegateHandle Result = NewDelegate.GetHandle();
43 Объявляет — FInvocationKey InvocationKey{ InObject, InFieldId, InDynamicDelegate.GetFunctionName()};
44 Если (DelegateLockCount > 0)
46   Объявляет — const int32 Index = Delegates.Emplace(FInvocationElement{ InvocationKey, MoveTemp(NewDelegate) });
47   Записывает в AddedEmplaceAt значение FMath::Min(AddedEmplaceAt, (uint16)Index)
49 Иначе
51   Объявляет — const int32 FoundIndex = UpperBound(InvocationKey);
52   Вызывает Delegates.EmplaceAt(FoundIndex, FInvocationElement{ InvocationKey, MoveTemp(NewDelegate) })
54 Возвращает Result
```

<a id="sym-1428694"></a>

## UE::FieldNotification::FFieldMulticastDelegate::RemoveElement

Source/Runtime/FieldNotification/Private/FieldNotificationDelegate.cpp, строка 58 · function

```
void UE::FieldNotification::FFieldMulticastDelegate::RemoveElement(FInvocationElement & Element,int32 Index,FRemoveResult & Result)
```

AST · строки 58–72

```
60 Записывает в Result.Object значение Element.Key.Object.Get()
61 Записывает в Result.FieldId значение Element.Key.Id
62 Записывает в Result.bRemoved значение Element.Delegate.IsBound()
63 Если (DelegateLockCount > 0)
65   Вызывает Element.Delegate.Unbind()
66   Операция — ++CompactionCount
68 Иначе
70   Вызывает Delegates.RemoveAt(Index)
```

<a id="sym-1428695"></a>

## UE::FieldNotification::FFieldMulticastDelegate::CompleteRemove

Source/Runtime/FieldNotification/Private/FieldNotificationDelegate.cpp, строка 75 · function

```
void UE::FieldNotification::FFieldMulticastDelegate::CompleteRemove(FRemoveResult & Result) const
```

AST · строки 75–111

```
77 Если (Result.FieldId.IsValid())
80   Объявляет — const int32 FoundIndex = UpperBound(Result.FieldId) - 1;
81   Если (Delegates.IsValidIndex(FoundIndex))
83     Цикл — for (int32 Index = FoundIndex; Index >= 0; --Index)
85       Объявляет — const FInvocationElement& Element = Delegates[Index];
86       Если (Element.Key.Id != Result.FieldId)
88         Выходит из ближайшего цикла или switch — break;
90       Иначе
90         Если (Element.Key.Object == Result.Object && Element.Delegate.IsBound())
92           Записывает в Result.bHasOtherBoundDelegates значение true
93           Выходит из ближайшего цикла или switch — break;
98   Если (!Result.bHasOtherBoundDelegates)
100     Цикл — for (int32 Index = AddedEmplaceAt; Index < Delegates.Num(); ++Index)
102       Объявляет — const FInvocationElement& Element = Delegates[Index];
103       Если (Element.Key.Id == Result.FieldId && Element.Key.Object == Result.Object && Element.Delegate.IsBound())
105         Записывает в Result.bHasOtherBoundDelegates значение true
106         Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1428696"></a>

## UE::FieldNotification::FFieldMulticastDelegate::Remove

Source/Runtime/FieldNotification/Private/FieldNotificationDelegate.cpp, строка 114 · function

```
FFieldMulticastDelegate::FRemoveResult UE::FieldNotification::FFieldMulticastDelegate::Remove(FDelegateHandle InDelegate)
```

AST · строки 114–136

```
116 Объявляет — FRemoveResult Result;
118 Если (!InDelegate.IsValid())
120   Возвращает Result
123 Цикл — for (int32 Index = Delegates.Num() - 1; Index >= 0; --Index)
125   Объявляет — FInvocationElement& Element = Delegates[Index];
126   Если (Element.Delegate.GetHandle() == InDelegate)
128     Вызывает RemoveElement(Element, Index, Result)
129     Выходит из ближайшего цикла или switch — break;
133 Вызывает CompleteRemove(Result)
135 Возвращает Result
```

<a id="sym-1428697"></a>

## UE::FieldNotification::FFieldMulticastDelegate::Remove

Source/Runtime/FieldNotification/Private/FieldNotificationDelegate.cpp, строка 139 · function

```
FFieldMulticastDelegate::FRemoveResult UE::FieldNotification::FFieldMulticastDelegate::Remove(const FDynamicDelegate & InDynamicDelegate)
```

AST · строки 139–166

```
141 Объявляет — FRemoveResult Result;
143 Если (!InDynamicDelegate.IsBound())
147   Возвращает Result
150 Цикл — for (int32 Index = Delegates.Num() - 1; Index >= 0; --Index)
152   Объявляет — FInvocationElement& Element = Delegates[Index];
153   Если (Element.Key.DynamicName == InDynamicDelegate.GetFunctionName())
155     Если (Element.Delegate.IsBoundToObject(InDynamicDelegate.GetUObject()))
157       Вызывает RemoveElement(Element, Index, Result)
158       Выходит из ближайшего цикла или switch — break;
163 Вызывает CompleteRemove(Result)
165 Возвращает Result
```

<a id="sym-1428698"></a>

## UE::FieldNotification::FFieldMulticastDelegate::RemoveFrom

Source/Runtime/FieldNotification/Private/FieldNotificationDelegate.cpp, строка 170 · function

```
void UE::FieldNotification::FFieldMulticastDelegate::RemoveFrom(TRemoveOrUnbind & RemoveOrUnbind,FFieldId InFieldId,bool & bFieldPresent)
```

AST · строки 170–205

```
173 Объявляет — const int32 FoundIndex = UpperBound(InFieldId) - 1;
174 Если (Delegates.IsValidIndex(FoundIndex))
176   Цикл — for (int32 Index = FoundIndex; Index >= 0; --Index)
178     Объявляет — FInvocationElement& Element = Delegates[Index];
179     Если (Element.Key.Id != InFieldId)
181       Выходит из ближайшего цикла или switch — break;
183     Если (!RemoveOrUnbind(Element, Index))
185       Выходит из ближайшего цикла или switch — break;
191 Если (!bFieldPresent)
193   Цикл — for (int32 Index = Delegates.Num() - 1; Index >= AddedEmplaceAt; --Index)
195     Объявляет — FInvocationElement& Element = Delegates[Index];
196     Если (Element.Key.Id == InFieldId)
198       Если (!RemoveOrUnbind(Element, Index))
200         Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1428699"></a>

## UE::FieldNotification::FFieldMulticastDelegate::RemoveFrom

Source/Runtime/FieldNotification/Private/FieldNotificationDelegate.cpp, строка 208 · function

```
FFieldMulticastDelegate::FRemoveFromResult UE::FieldNotification::FFieldMulticastDelegate::RemoveFrom(const UObject * InObject,FFieldId InFieldId,FDelegateHandle InDelegate)
```

AST · строки 208–246

```
210 Объявляет — bool bRemoved = false;
211 Объявляет — bool bFieldPresent = false;
213 Если (!InDelegate.IsValid())
215   Возвращает FRemoveFromResult{ bRemoved, bFieldPresent }
218 Объявляет — FFieldMulticastDelegate* Self = this;
219 Объявляет — auto RemoveOrUnbind = [Self, &InDelegate, &bRemoved, &bFieldPresent, InObject](FInvocationElement& Element, int32 Index) { if (Element.Delegate.GetHandle() == InDelegate) { if (Self->DelegateLockCount > 0) { Element.Delegate.Unbind(); ++Self->CompactionCount; } else { Self->Delegates.RemoveAt(Index); } bRemoved = true; return !bFieldPresent; } if (Element.Key.Object == InObject && Element.Delegate.IsBound()) { bFieldPresent = true; return !bRemoved; } return true; };
243 Вызывает RemoveFrom(RemoveOrUnbind, InFieldId, bFieldPresent)
245 Возвращает FRemoveFromResult{ bRemoved, bFieldPresent }
```

<a id="sym-1428700"></a>

## UE::FieldNotification::FFieldMulticastDelegate::RemoveFrom::__anon09969c130102

Source/Runtime/FieldNotification/Private/FieldNotificationDelegate.cpp, строка 220 · function

```
UE::FieldNotification::FFieldMulticastDelegate::RemoveFrom::__anon09969c130102(FInvocationElement& Element, int32 Index)
```

Лямбда AST · строки 220–241

```
219 Захват лямбды — [Self, &InDelegate, &bRemoved, &bFieldPresent, InObject]
221 Если (Element.Delegate.GetHandle() == InDelegate)
223   Если (Self->DelegateLockCount > 0)
225     Вызывает Element.Delegate.Unbind()
226     Операция — ++Self->CompactionCount
228   Иначе
230     Вызывает Self->Delegates.RemoveAt(Index)
232   Записывает в bRemoved значение true
233   Возвращает !bFieldPresent
235 Если (Element.Key.Object == InObject && Element.Delegate.IsBound())
237   Записывает в bFieldPresent значение true
238   Возвращает !bRemoved
240 Возвращает true
```

<a id="sym-1428701"></a>

## UE::FieldNotification::FFieldMulticastDelegate::RemoveFrom

Source/Runtime/FieldNotification/Private/FieldNotificationDelegate.cpp, строка 249 · function

```
FFieldMulticastDelegate::FRemoveFromResult UE::FieldNotification::FFieldMulticastDelegate::RemoveFrom(const UObject * InObject,FFieldId InFieldId,const FDynamicDelegate & InDynamicDelegate)
```

AST · строки 249–290

```
251 Объявляет — bool bRemoved = false;
252 Объявляет — bool bFieldPresent = false;
254 Если (!InDynamicDelegate.IsBound())
256   Возвращает FRemoveFromResult{ bRemoved, bFieldPresent }
259 Объявляет — FFieldMulticastDelegate* Self = this;
260 Объявляет — auto RemoveOrUnbind = [Self, &InDynamicDelegate, &bRemoved, &bFieldPresent, InObject](FInvocationElement& Element, int32 Index) { if (Element.Key.DynamicName == InDynamicDelegate.GetFunctionName()) { if (Element.Delegate.IsBoundToObject(InDynamicDelegate.GetUObject())) { if (Self->DelegateLockCount > 0) { Element.Delegate.Unbind(); ++Self->CompactionCount; } else { Self->Delegates.RemoveAt(Index); } bRemoved = true; return !bFieldPresent; } } if (Element.Key.Object == InObject && Element.Delegate.IsBound()) { bFieldPresent = true; return !bRemoved; } return true; };
287 Вызывает RemoveFrom(RemoveOrUnbind, InFieldId, bFieldPresent)
289 Возвращает FRemoveFromResult{ bRemoved, bFieldPresent }
```

<a id="sym-1428702"></a>

## UE::FieldNotification::FFieldMulticastDelegate::RemoveFrom::__anon09969c130202

Source/Runtime/FieldNotification/Private/FieldNotificationDelegate.cpp, строка 261 · function

```
UE::FieldNotification::FFieldMulticastDelegate::RemoveFrom::__anon09969c130202(FInvocationElement& Element, int32 Index)
```

Лямбда AST · строки 261–285

```
260 Захват лямбды — [Self, &InDynamicDelegate, &bRemoved, &bFieldPresent, InObject]
262 Если (Element.Key.DynamicName == InDynamicDelegate.GetFunctionName())
264   Если (Element.Delegate.IsBoundToObject(InDynamicDelegate.GetUObject()))
266     Если (Self->DelegateLockCount > 0)
268       Вызывает Element.Delegate.Unbind()
269       Операция — ++Self->CompactionCount
271     Иначе
273       Вызывает Self->Delegates.RemoveAt(Index)
275     Записывает в bRemoved значение true
276     Возвращает !bFieldPresent
279 Если (Element.Key.Object == InObject && Element.Delegate.IsBound())
281   Записывает в bFieldPresent значение true
282   Возвращает !bRemoved
284 Возвращает true
```

<a id="sym-1428703"></a>

## UE::FieldNotification::FFieldMulticastDelegate::RemoveAll

Source/Runtime/FieldNotification/Private/FieldNotificationDelegate.cpp, строка 293 · function

```
FFieldMulticastDelegate::FRemoveAllResult UE::FieldNotification::FFieldMulticastDelegate::RemoveAll(const UObject * InObject,FDelegateUserObjectConst InUserObject)
```

AST · строки 293–348

```
295 Объявляет — FRemoveAllResult Result;
297 Объявляет — auto SetHasFields = [&Result, InObject](FInvocationElement& Element) { Result.HasFields.PadToNum(Element.Key.Id.GetIndex() + 1, false); Result.HasFields[Element.Key.Id.GetIndex()] = true; };
303 Если (DelegateLockCount > 0)
305   Перебор — for (FInvocationElement& Element : Delegates)
307     Если (Element.Key.Object == InObject)
309       Если (Element.Delegate.IsBoundToObject(InUserObject))
311         Вызывает Element.Delegate.Unbind()
312         Операция — ++CompactionCount
313         Операция — ++Result.RemoveCount
315       Иначе
315         Если (!Element.Delegate.IsCompactable())
317           Вызывает SetHasFields(Element)
322 Иначе
324   Цикл — for (int32 Index = Delegates.Num() - 1; Index >= 0; --Index)
326     Объявляет — FInvocationElement& Element = Delegates[Index];
327     Если (Element.Delegate.IsCompactable())
329       Вызывает Delegates.RemoveAt(Index)
331     Иначе
331       Если (Element.Key.Object == InObject)
333         Если (Element.Delegate.IsBoundToObject(InUserObject))
335           Вызывает Delegates.RemoveAt(Index)
336           Операция — ++Result.RemoveCount
338         Иначе
340           Вызывает SetHasFields(Element)
344   Записывает в CompactionCount значение 0
347 Возвращает Result
```

<a id="sym-1428704"></a>

## UE::FieldNotification::FFieldMulticastDelegate::RemoveAll::__anon09969c130302

Source/Runtime/FieldNotification/Private/FieldNotificationDelegate.cpp, строка 298 · function

```
UE::FieldNotification::FFieldMulticastDelegate::RemoveAll::__anon09969c130302(FInvocationElement& Element)
```

Лямбда AST · строки 298–301

```
297 Захват лямбды — [&Result, InObject]
299 Вызывает Result.HasFields.PadToNum(Element.Key.Id.GetIndex() + 1, false)
300 Записывает в Result.HasFields[Element.Key.Id.GetIndex()] значение true
```

<a id="sym-1428705"></a>

## UE::FieldNotification::FFieldMulticastDelegate::RemoveAll

Source/Runtime/FieldNotification/Private/FieldNotificationDelegate.cpp, строка 351 · function

```
FFieldMulticastDelegate::FRemoveAllResult UE::FieldNotification::FFieldMulticastDelegate::RemoveAll(const UObject * InObject,FFieldId InFieldId,FDelegateUserObjectConst InUserObject)
```

AST · строки 351–406

```
353 Объявляет — FRemoveAllResult Result;
355 Объявляет — auto SetHasFields = [&Result, InObject](FInvocationElement& Element) { Result.HasFields.PadToNum(Element.Key.Id.GetIndex() + 1, false); Result.HasFields[Element.Key.Id.GetIndex()] = true; };
361 Если (DelegateLockCount > 0)
363   Перебор — for (FInvocationElement& Element : Delegates)
365     Если (Element.Key.Object == InObject)
367       Если (Element.Key.Id == InFieldId && Element.Delegate.IsBoundToObject(InUserObject))
369         Вызывает Element.Delegate.Unbind()
370         Операция — ++CompactionCount
371         Операция — ++Result.RemoveCount
373       Иначе
373         Если (!Element.Delegate.IsCompactable())
375           Вызывает SetHasFields(Element)
380 Иначе
382   Цикл — for (int32 Index = Delegates.Num() - 1; Index >= 0; --Index)
384     Объявляет — FInvocationElement& Element = Delegates[Index];
385     Если (Element.Delegate.IsCompactable())
387       Вызывает Delegates.RemoveAt(Index)
389     Иначе
389       Если (Element.Key.Object == InObject)
391         Если (Element.Key.Id == InFieldId && Element.Delegate.IsBoundToObject(InUserObject))
393           Вызывает Delegates.RemoveAt(Index)
394           Операция — ++Result.RemoveCount
396         Иначе
398           Вызывает SetHasFields(Element)
402   Записывает в CompactionCount значение 0
405 Возвращает Result
```

<a id="sym-1428706"></a>

## UE::FieldNotification::FFieldMulticastDelegate::RemoveAll::__anon09969c130402

Source/Runtime/FieldNotification/Private/FieldNotificationDelegate.cpp, строка 356 · function

```
UE::FieldNotification::FFieldMulticastDelegate::RemoveAll::__anon09969c130402(FInvocationElement& Element)
```

Лямбда AST · строки 356–359

```
355 Захват лямбды — [&Result, InObject]
357 Вызывает Result.HasFields.PadToNum(Element.Key.Id.GetIndex() + 1, false)
358 Записывает в Result.HasFields[Element.Key.Id.GetIndex()] значение true
```

<a id="sym-1428707"></a>

## UE::FieldNotification::FFieldMulticastDelegate::Broadcast

Source/Runtime/FieldNotification/Private/FieldNotificationDelegate.cpp, строка 409 · function

```
void UE::FieldNotification::FFieldMulticastDelegate::Broadcast(UObject * InObject,UE::FieldNotification::FFieldId InFieldId)
```

AST · строки 409–443

```
411 Операция — ++DelegateLockCount
414 Объявляет — const int32 FoundIndex = UpperBound(InFieldId) - 1;
415 Если (Delegates.IsValidIndex(FoundIndex))
417   Цикл — for (int32 Index = FoundIndex; Index >= 0; --Index)
419     Объявляет — FInvocationElement& Element = Delegates[Index];
420     Если (Element.Key.Id != InFieldId)
422       Выходит из ближайшего цикла или switch — break;
424     Если (Element.Key.Object == InObject)
426       Вызывает Element.Delegate.ExecuteIfBound(InObject, InFieldId)
432 Цикл — for (int32 Index = Delegates.Num() - 1; Index >= AddedEmplaceAt; --Index)
434   Объявляет — FInvocationElement& Element = Delegates[Index];
435   Если (Element.Key.Id == InFieldId && Element.Key.Object == InObject)
437     Вызывает Element.Delegate.ExecuteIfBound(InObject, InFieldId)
441 Операция — --DelegateLockCount
442 Вызывает ExecuteLockOperations()
```

<a id="sym-1428708"></a>

## UE::FieldNotification::FFieldMulticastDelegate::Reset

Source/Runtime/FieldNotification/Private/FieldNotificationDelegate.cpp, строка 446 · function

```
void UE::FieldNotification::FFieldMulticastDelegate::Reset()
```

AST · строки 446–463

```
448 Если (DelegateLockCount > 0)
450   Перебор — for (FInvocationElement& Element : Delegates)
452     Обновляет CompactionCount операцией += с Element.Delegate.IsBound() ? 1 : 0
453     Вызывает Element.Delegate.Unbind()
456 Иначе
458   Вызывает Delegates.Reset()
459   Записывает в DelegateLockCount значение 0
460   Записывает в CompactionCount значение 0
461   Записывает в AddedEmplaceAt значение std::numeric_limits<uint16>::max()
```

<a id="sym-1428709"></a>

## UE::FieldNotification::FFieldMulticastDelegate::ExecuteLockOperations

Source/Runtime/FieldNotification/Private/FieldNotificationDelegate.cpp, строка 466 · function

```
void UE::FieldNotification::FFieldMulticastDelegate::ExecuteLockOperations()
```

AST · строки 466–512

```
468 Если (DelegateLockCount <= 0)
471   Если (CompactionCount > 2)
473     Цикл — for (int32 Index = Delegates.Num() - 1; Index >= 0; --Index)
475       Объявляет — FInvocationElement& Element = Delegates[Index];
476       Если (Element.Delegate.IsCompactable())
478         Вызывает Delegates.RemoveAt(Index)
479         Если (AddedEmplaceAt != std::numeric_limits<uint16>::max() && Index < AddedEmplaceAt)
481           Вызывает check(AddedEmplaceAt > 0)
482           Операция — --AddedEmplaceAt
486     Записывает в CompactionCount значение 0
490   Цикл — for (; AddedEmplaceAt < Delegates.Num();)
492     Если (Delegates[AddedEmplaceAt].Delegate.IsBound())
494       Объявляет — const int32 FoundIndex = UpperBound(Delegates[AddedEmplaceAt].Key);
495       Если (FoundIndex != AddedEmplaceAt)
497         Объявляет — FInvocationElement Element = MoveTemp(Delegates[AddedEmplaceAt]);
498         Вызывает Delegates.RemoveAtSwap(AddedEmplaceAt)
499         Вызывает Delegates.EmplaceAt(FoundIndex, MoveTemp(Element))
501       Операция — ++AddedEmplaceAt
503     Иначе
505       Вызывает Delegates.RemoveAtSwap(AddedEmplaceAt)
508   Записывает в AddedEmplaceAt значение std::numeric_limits<uint16>::max()
510   Записывает в DelegateLockCount значение 0
```

<a id="sym-1428710"></a>

## UE::FieldNotification::FFieldMulticastDelegate::GetView

Source/Runtime/FieldNotification/Private/FieldNotificationDelegate.cpp, строка 515 · function

```
TArray<FFieldMulticastDelegate::FDelegateView> UE::FieldNotification::FFieldMulticastDelegate::GetView() const
```

AST · строки 515–527

```
517 Объявляет — TArray<FFieldMulticastDelegate::FDelegateView> Result;
518 Вызывает Result.Reserve(Delegates.Num())
519 Перебор — for (const FInvocationElement& Element : Delegates)
521   Если (Element.Delegate.IsBound())
523     Вызывает Result.Emplace(Element.Key.Object.Get(), Element.Key.Id, Element.Delegate.GetUObject(), Element.Key.DynamicName)
526 Возвращает Result
```

<a id="sym-1428711"></a>

## IMPLEMENT_MODULE

Source/Runtime/FieldNotification/Private/FieldNotificationModule.cpp, строка 5 · prototype

```
IMPLEMENT_MODULE(FDefaultModuleImpl,FieldNotification)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1428712"></a>

## FFieldNotificationMulticastDelegateTest::RunTest

Source/Runtime/FieldNotification/Private/Tests/FieldNotificationMulticastDelegateTest.cpp, строка 14 · function

```
bool FFieldNotificationMulticastDelegateTest::RunTest(const FString & Parameters)
```

AST · строки 14–152

```
16 Операция — struct FLocal { FLocal(FFieldNotificationMulticastDelegateTest* Value) : Self(Value) {} FFieldNotificationMulticastDelegateTest* Self = nullptr; UE::FieldNotification::FFieldMulticastDelegate Delegate; int32 FooACount = 0; int32 FooBCount = 0; int32 FooCCount = 0; UE::FieldNotification::FFieldId ExpectFieldA; UE::FieldNotification::FFieldId ExpectFieldB; UE::FieldNotification::FFieldId ExpectFieldC; void Reset() { FooACount = 0; FooBCount = 0; FooCCount = 0; ExpectFieldA = UE::FieldNotification::FFieldId(); ExpectFieldB = UE::FieldNotification::FFieldId(); ExpectFieldC = UE::FieldNotification::FFieldId(); } void FooA(UObject* InObject, UE::FieldNotification::FFieldId Id) { ++FooACount; if (ExpectFieldA.IsValid() && Id != ExpectFieldA) { Self->AddError(TEXT("The expected field A is not valid.")); } } void FooB(UObject* InObject, UE::FieldNotification::FFieldId Id) { ++FooBCount; if (ExpectFieldB.IsValid() && Id != ExpectFieldB) { Self->AddError(TEXT("The expected field B is not valid.")); } } void FooC(UObject* InObject, UE::FieldNotification::FFieldId Id) { ++FooCCount; if (ExpectFieldC.IsValid() && Id != ExpectFieldC) { Self->AddError(TEXT("The expected field C is not valid.")); } } }
65 Объявляет — UE::FieldNotification::FFieldId FieldA{ "FieldA", 0 };
66 Объявляет — UE::FieldNotification::FFieldId FieldB{ "FieldB", 1 };
67 Объявляет — UE::FieldNotification::FFieldId FieldC{ "FieldC", 2 };
68 Объявляет — UE::FieldNotification::FFieldId FieldD{ "FieldD", 3 };
70 Объявляет — FLocal Local{ this };
71 Объявляет — auto RunTest1 = [&Local, &FieldA, &FieldB, &FieldC, this]() { { Local.Reset(); FDelegateHandle Handle1 = Local.Delegate.Add(UObject::StaticClass(), FieldA, UE::FieldNotification::FFieldMulticastDelegate::FDelegate::CreateRaw(&Local, &FLocal::FooA)); Local.ExpectFieldA = FieldA; Local.Delegate.Broadcast(UObject::StaticClass(), FieldA); AddErrorIfFalse(Local.FooACount == 1, TEXT("Bad amount of FooA")); AddErrorIfFalse(Local.FooBCount == 0, TEXT("Bad amount of FooB")); Local.Reset(); FDelegateHandle Handle2 = Local.Delegate.Add(UObject::StaticClass(), FieldA, UE::FieldNotification::FFieldMulticastDelegate::FDelegate::CreateRaw(&Local, &FLocal::FooA)); Local.ExpectFieldA = FieldA; Local.Delegate.Broadcast(UObject::StaticClass(), FieldA); AddErrorIfFalse(Local.FooACount == 2, TEXT("Bad amount of FooA")); AddErrorIfFalse(Local.FooBCount == 0, TEXT("Bad amount of FooB")); UE::FieldNotification::FFieldMulticastDelegate::FRemoveFromResult Result1 = Local.Delegate.RemoveFrom(UObject::StaticClass(), FieldA, Handle1); AddErrorIfFalse(Result1.bRemoved, TEXT("Bad Remove of Handle1")); AddErrorIfFalse(Result1.bHasOtherBoundDelegates, TEXT("Remove of Handle1 should have other bound delegates.")); UE::FieldNotification::FFieldMulticastDelegate::FRemoveFromResult Result2 = Local.Delegate.RemoveFrom(UObject::StaticClass(), FieldA, Handle1); AddErrorIfFalse(!Result2.bRemoved, TEXT("Bad Remove of Handle1")); AddErrorIfFalse(Result2.bHasOtherBoundDelegates, TEXT("Remove of Handle1 should not have other bound delegates.")); UE::FieldNotification::FFieldMulticastDelegate::FRemoveFromResult Result3 = Local.Delegate.RemoveFrom(UObject::StaticClass(), FieldA, Handle2); AddErrorIfFalse(Result3.bRemoved, TEXT("Bad Remove of Handle2")); AddErrorIfFalse(!Result3.bHasOtherBoundDelegates, TEXT("Remove of Handle2 should not have other bound delegates.")); } { Local.Reset(); FDelegateHandle Handle1 = Local.Delegate.Add(UObject::StaticClass(), FieldA, UE::FieldNotification::FFieldMulticastDelegate::FDelegate::CreateRaw(&Local, &FLocal::FooA)); FDelegateHandle Handle2 = Local.Delegate.Add(UClass::StaticClass(), FieldA, UE::FieldNotification::FFieldMulticastDelegate::FDelegate::CreateRaw(&Local, &FLocal::FooA)); Local.Delegate.Add(UClass::StaticClass(), FieldB, UE::FieldNotification::FFieldMulticastDelegate::FDelegate::CreateRaw(&Local, &FLocal::FooB)); Local.Delegate.Add(UClass::StaticClass(), FieldC, UE::FieldNotification::FFieldMulticastDelegate::FDelegate::CreateRaw(&Local, &FLocal::FooC)); Local.ExpectFieldA = FieldA; Local.ExpectFieldB = FieldB; Local.ExpectFieldC = FieldC; Local.Delegate.Broadcast(UObject::StaticClass(), FieldA); AddErrorIfFalse(Local.FooACount == 1, TEXT("Bad amount of FooA")); AddErrorIfFalse(Local.FooBCount == 0, TEXT("Bad amount of FooB")); AddErrorIfFalse(Local.FooCCount == 0, TEXT("Bad amount of FooC")); Local.Delegate.Broadcast(UClass::StaticClass(), FieldA); AddErrorIfFalse(Local.FooACount == 2, TEXT("Bad amount of FooA")); AddErrorIfFalse(Local.FooBCount == 0, TEXT("Bad amount of FooB")); AddErrorIfFalse(Local.FooCCount == 0, TEXT("Bad amount of FooC")); Local.Delegate.Broadcast(UClass::StaticClass(), FieldB); AddErrorIfFalse(Local.FooACount == 2, TEXT("Bad amount of FooA")); AddErrorIfFalse(Local.FooBCount == 1, TEXT("Bad amount of FooB")); AddErrorIfFalse(Local.FooCCount == 0, TEXT("Bad amount of FooC")); Local.Delegate.Broadcast(UClass::StaticClass(), FieldC); AddErrorIfFalse(Local.FooACount == 2, TEXT("Bad amount of FooA")); AddErrorIfFalse(Local.FooBCount == 1, TEXT("Bad amount of FooB")); AddErrorIfFalse(Local.FooCCount == 1, TEXT("Bad amount of FooC")); UE::FieldNotification::FFieldMulticastDelegate::FRemoveResult Result1 = Local.Delegate.Remove(Handle2); AddErrorIfFalse(Result1.Object == UClass::StaticClass(), TEXT("Failed Remove Handle2, bad Object")); AddErrorIfFalse(Result1.FieldId == FieldA, TEXT("Failed Remove Handle2, bad FieldId")); AddErrorIfFalse(Result1.bRemoved, TEXT("Failed Remove Handle2, bad bRemoved")); AddErrorIfFalse(!Result1.bHasOtherBoundDelegates, TEXT("Failed Remove Handle2, bad bHasOtherBoundDelegates")); UE::FieldNotification::FFieldMulticastDelegate::FRemoveAllResult Result2 = Local.Delegate.RemoveAll(UClass::StaticClass(), &Local); AddErrorIfFalse(Result2.RemoveCount == 2, TEXT("Failed RemoveAll, bad count")); AddErrorIfFalse(Result2.HasFields.CountSetBits() == 0, TEXT("Failed RemoveAll, bad HasFields")); UE::FieldNotification::FFieldMulticastDelegate::FRemoveFromResult Result3 = Local.Delegate.RemoveFrom(UObject::StaticClass(), FieldA, Handle1); AddErrorIfFalse(Result3.bRemoved, TEXT("Bad Remove of FieldA")); AddErrorIfFalse(!Result3.bHasOtherBoundDelegates, TEXT("Remove of Handle1 should have other bound delegates.")); } };
140 Вызывает RunTest1()
142 Вызывает Local.Delegate.Add( UObject::StaticClass(), FieldD, UE::FieldNotification::FFieldMulticastDelegate::FDelegate::CreateLambda([&RunTest1](UObject* InObject, UE::FieldNotification::FFieldId Id) { RunTest1(); }))
149 Вызывает Local.Delegate.Broadcast(UObject::StaticClass(), FieldD)
151 Возвращает true
```

<a id="sym-1428713"></a>

## FFieldNotificationMulticastDelegateTest::RunTest::FLocal::FLocal

Source/Runtime/FieldNotification/Private/Tests/FieldNotificationMulticastDelegateTest.cpp, строка 18 · function

```
FFieldNotificationMulticastDelegateTest::RunTest::FLocal::FLocal(FFieldNotificationMulticastDelegateTest * Value)
```

AST · строки 18–20

```
19 Инициализирует — : Self(Value)
20 Пустое тело функции.
```

<a id="sym-1428714"></a>

## FFieldNotificationMulticastDelegateTest::RunTest::FLocal::Reset

Source/Runtime/FieldNotification/Private/Tests/FieldNotificationMulticastDelegateTest.cpp, строка 30 · function

```
void FFieldNotificationMulticastDelegateTest::RunTest::FLocal::Reset()
```

AST · строки 30–38

```
32 Записывает в FooACount значение 0
33 Записывает в FooBCount значение 0
34 Записывает в FooCCount значение 0
35 Записывает в ExpectFieldA значение UE::FieldNotification::FFieldId()
36 Записывает в ExpectFieldB значение UE::FieldNotification::FFieldId()
37 Записывает в ExpectFieldC значение UE::FieldNotification::FFieldId()
```

<a id="sym-1428715"></a>

## FFieldNotificationMulticastDelegateTest::RunTest::FLocal::FooA

Source/Runtime/FieldNotification/Private/Tests/FieldNotificationMulticastDelegateTest.cpp, строка 39 · function

```
void FFieldNotificationMulticastDelegateTest::RunTest::FLocal::FooA(UObject * InObject,UE::FieldNotification::FFieldId Id)
```

AST · строки 39–46

```
41 Операция — ++FooACount
42 Если (ExpectFieldA.IsValid() && Id != ExpectFieldA)
44   Вызывает Self->AddError(TEXT("The expected field A is not valid."))
```

<a id="sym-1428716"></a>

## FFieldNotificationMulticastDelegateTest::RunTest::FLocal::FooB

Source/Runtime/FieldNotification/Private/Tests/FieldNotificationMulticastDelegateTest.cpp, строка 47 · function

```
void FFieldNotificationMulticastDelegateTest::RunTest::FLocal::FooB(UObject * InObject,UE::FieldNotification::FFieldId Id)
```

AST · строки 47–54

```
49 Операция — ++FooBCount
50 Если (ExpectFieldB.IsValid() && Id != ExpectFieldB)
52   Вызывает Self->AddError(TEXT("The expected field B is not valid."))
```

<a id="sym-1428717"></a>

## FFieldNotificationMulticastDelegateTest::RunTest::FLocal::FooC

Source/Runtime/FieldNotification/Private/Tests/FieldNotificationMulticastDelegateTest.cpp, строка 55 · function

```
void FFieldNotificationMulticastDelegateTest::RunTest::FLocal::FooC(UObject * InObject,UE::FieldNotification::FFieldId Id)
```

AST · строки 55–62

```
57 Операция — ++FooCCount
58 Если (ExpectFieldC.IsValid() && Id != ExpectFieldC)
60   Вызывает Self->AddError(TEXT("The expected field C is not valid."))
```

<a id="sym-1428718"></a>

## FFieldNotificationMulticastDelegateTest::RunTest::__anon3b81b9cb0102

Source/Runtime/FieldNotification/Private/Tests/FieldNotificationMulticastDelegateTest.cpp, строка 72 · function

```
FFieldNotificationMulticastDelegateTest::RunTest::__anon3b81b9cb0102()
```

Лямбда AST · строки 72–139

```
71 Захват лямбды — [&Local, &FieldA, &FieldB, &FieldC, this]
74 Вызывает Local.Reset()
75 Объявляет — FDelegateHandle Handle1 = Local.Delegate.Add(UObject::StaticClass(), FieldA, UE::FieldNotification::FFieldMulticastDelegate::FDelegate::CreateRaw(&Local, &FLocal::FooA));
76 Записывает в Local.ExpectFieldA значение FieldA
77 Вызывает Local.Delegate.Broadcast(UObject::StaticClass(), FieldA)
78 Вызывает AddErrorIfFalse(Local.FooACount == 1, TEXT("Bad amount of FooA"))
79 Вызывает AddErrorIfFalse(Local.FooBCount == 0, TEXT("Bad amount of FooB"))
81 Вызывает Local.Reset()
82 Объявляет — FDelegateHandle Handle2 = Local.Delegate.Add(UObject::StaticClass(), FieldA, UE::FieldNotification::FFieldMulticastDelegate::FDelegate::CreateRaw(&Local, &FLocal::FooA));
83 Записывает в Local.ExpectFieldA значение FieldA
84 Вызывает Local.Delegate.Broadcast(UObject::StaticClass(), FieldA)
85 Вызывает AddErrorIfFalse(Local.FooACount == 2, TEXT("Bad amount of FooA"))
86 Вызывает AddErrorIfFalse(Local.FooBCount == 0, TEXT("Bad amount of FooB"))
88 Объявляет — UE::FieldNotification::FFieldMulticastDelegate::FRemoveFromResult Result1 = Local.Delegate.RemoveFrom(UObject::StaticClass(), FieldA, Handle1);
89 Вызывает AddErrorIfFalse(Result1.bRemoved, TEXT("Bad Remove of Handle1"))
90 Вызывает AddErrorIfFalse(Result1.bHasOtherBoundDelegates, TEXT("Remove of Handle1 should have other bound delegates."))
91 Объявляет — UE::FieldNotification::FFieldMulticastDelegate::FRemoveFromResult Result2 = Local.Delegate.RemoveFrom(UObject::StaticClass(), FieldA, Handle1);
92 Вызывает AddErrorIfFalse(!Result2.bRemoved, TEXT("Bad Remove of Handle1"))
93 Вызывает AddErrorIfFalse(Result2.bHasOtherBoundDelegates, TEXT("Remove of Handle1 should not have other bound delegates."))
94 Объявляет — UE::FieldNotification::FFieldMulticastDelegate::FRemoveFromResult Result3 = Local.Delegate.RemoveFrom(UObject::StaticClass(), FieldA, Handle2);
95 Вызывает AddErrorIfFalse(Result3.bRemoved, TEXT("Bad Remove of Handle2"))
96 Вызывает AddErrorIfFalse(!Result3.bHasOtherBoundDelegates, TEXT("Remove of Handle2 should not have other bound delegates."))
100 Вызывает Local.Reset()
101 Объявляет — FDelegateHandle Handle1 = Local.Delegate.Add(UObject::StaticClass(), FieldA, UE::FieldNotification::FFieldMulticastDelegate::FDelegate::CreateRaw(&Local, &FLocal::FooA));
102 Объявляет — FDelegateHandle Handle2 = Local.Delegate.Add(UClass::StaticClass(), FieldA, UE::FieldNotification::FFieldMulticastDelegate::FDelegate::CreateRaw(&Local, &FLocal::FooA));
103 Вызывает Local.Delegate.Add(UClass::StaticClass(), FieldB, UE::FieldNotification::FFieldMulticastDelegate::FDelegate::CreateRaw(&Local, &FLocal::FooB))
104 Вызывает Local.Delegate.Add(UClass::StaticClass(), FieldC, UE::FieldNotification::FFieldMulticastDelegate::FDelegate::CreateRaw(&Local, &FLocal::FooC))
105 Записывает в Local.ExpectFieldA значение FieldA
106 Записывает в Local.ExpectFieldB значение FieldB
107 Записывает в Local.ExpectFieldC значение FieldC
108 Вызывает Local.Delegate.Broadcast(UObject::StaticClass(), FieldA)
109 Вызывает AddErrorIfFalse(Local.FooACount == 1, TEXT("Bad amount of FooA"))
110 Вызывает AddErrorIfFalse(Local.FooBCount == 0, TEXT("Bad amount of FooB"))
111 Вызывает AddErrorIfFalse(Local.FooCCount == 0, TEXT("Bad amount of FooC"))
112 Вызывает Local.Delegate.Broadcast(UClass::StaticClass(), FieldA)
113 Вызывает AddErrorIfFalse(Local.FooACount == 2, TEXT("Bad amount of FooA"))
114 Вызывает AddErrorIfFalse(Local.FooBCount == 0, TEXT("Bad amount of FooB"))
115 Вызывает AddErrorIfFalse(Local.FooCCount == 0, TEXT("Bad amount of FooC"))
116 Вызывает Local.Delegate.Broadcast(UClass::StaticClass(), FieldB)
117 Вызывает AddErrorIfFalse(Local.FooACount == 2, TEXT("Bad amount of FooA"))
118 Вызывает AddErrorIfFalse(Local.FooBCount == 1, TEXT("Bad amount of FooB"))
119 Вызывает AddErrorIfFalse(Local.FooCCount == 0, TEXT("Bad amount of FooC"))
120 Вызывает Local.Delegate.Broadcast(UClass::StaticClass(), FieldC)
121 Вызывает AddErrorIfFalse(Local.FooACount == 2, TEXT("Bad amount of FooA"))
122 Вызывает AddErrorIfFalse(Local.FooBCount == 1, TEXT("Bad amount of FooB"))
123 Вызывает AddErrorIfFalse(Local.FooCCount == 1, TEXT("Bad amount of FooC"))
125 Объявляет — UE::FieldNotification::FFieldMulticastDelegate::FRemoveResult Result1 = Local.Delegate.Remove(Handle2);
126 Вызывает AddErrorIfFalse(Result1.Object == UClass::StaticClass(), TEXT("Failed Remove Handle2, bad Object"))
127 Вызывает AddErrorIfFalse(Result1.FieldId == FieldA, TEXT("Failed Remove Handle2, bad FieldId"))
128 Вызывает AddErrorIfFalse(Result1.bRemoved, TEXT("Failed Remove Handle2, bad bRemoved"))
129 Вызывает AddErrorIfFalse(!Result1.bHasOtherBoundDelegates, TEXT("Failed Remove Handle2, bad bHasOtherBoundDelegates"))
131 Объявляет — UE::FieldNotification::FFieldMulticastDelegate::FRemoveAllResult Result2 = Local.Delegate.RemoveAll(UClass::StaticClass(), &Local);
132 Вызывает AddErrorIfFalse(Result2.RemoveCount == 2, TEXT("Failed RemoveAll, bad count"))
133 Вызывает AddErrorIfFalse(Result2.HasFields.CountSetBits() == 0, TEXT("Failed RemoveAll, bad HasFields"))
135 Объявляет — UE::FieldNotification::FFieldMulticastDelegate::FRemoveFromResult Result3 = Local.Delegate.RemoveFrom(UObject::StaticClass(), FieldA, Handle1);
136 Вызывает AddErrorIfFalse(Result3.bRemoved, TEXT("Bad Remove of FieldA"))
137 Вызывает AddErrorIfFalse(!Result3.bHasOtherBoundDelegates, TEXT("Remove of Handle1 should have other bound delegates."))
```

<a id="sym-1428719"></a>

## FFieldNotificationMulticastDelegateTest::RunTest::__anon3b81b9cb0202

Source/Runtime/FieldNotification/Private/Tests/FieldNotificationMulticastDelegateTest.cpp, строка 146 · function

```
FFieldNotificationMulticastDelegateTest::RunTest::__anon3b81b9cb0202(UObject* InObject, UE::FieldNotification::FFieldId Id)
```

Лямбда AST · строки 146–148

```
145 Захват лямбды — [&RunTest1]
147 Вызывает RunTest1()
```

<a id="sym-1428720"></a>

## UE::FieldNotification::FFieldMulticastDelegate::FInvocationKey::operator <

Source/Runtime/FieldNotification/Public/FieldNotificationDelegate.h, строка 37 · function

```
bool UE::FieldNotification::FFieldMulticastDelegate::FInvocationKey::operator <(const FInvocationKey & Element) const
```

AST · строки 37–40

```
39 Возвращает Id.GetName().FastLess(Element.Id.GetName())
```

<a id="sym-1428721"></a>

## UE::FieldNotification::FFieldMulticastDelegate::FInvocationElement::operator <

Source/Runtime/FieldNotification/Public/FieldNotificationDelegate.h, строка 47 · function

```
bool UE::FieldNotification::FFieldMulticastDelegate::FInvocationElement::operator <(const FInvocationElement & InElement) const
```

Результат определяет оператор < для левого операнда Key и правого операнда InElement.Key.

AST · строки 47–50

```
49 Возвращает Key < InElement.Key
```

<a id="sym-1428722"></a>

## UE::FieldNotification::operator <

Source/Runtime/FieldNotification/Public/FieldNotificationDelegate.h, строка 53 · function

```
bool UE::FieldNotification::operator <(const FInvocationElement & A,const FInvocationKey & B)
```

Результат определяет оператор < для левого операнда A.Key и правого операнда B.

AST · строки 53–56

```
55 Возвращает A.Key < B
```

<a id="sym-1428723"></a>

## UE::FieldNotification::operator <

Source/Runtime/FieldNotification/Public/FieldNotificationDelegate.h, строка 57 · function

```
bool UE::FieldNotification::operator <(const FInvocationKey & A,const FInvocationElement & B)
```

Результат определяет оператор < для левого операнда A и правого операнда B.Key.

AST · строки 57–60

```
59 Возвращает A < B.Key
```

<a id="sym-1428724"></a>

## UE::FieldNotification::operator <

Source/Runtime/FieldNotification/Public/FieldNotificationDelegate.h, строка 61 · function

```
bool UE::FieldNotification::operator <(const FInvocationElement & A,const FFieldId & B)
```

AST · строки 61–64

```
63 Возвращает A.Key.Id.GetName().FastLess(B.GetName())
```

<a id="sym-1428725"></a>

## UE::FieldNotification::operator <

Source/Runtime/FieldNotification/Public/FieldNotificationDelegate.h, строка 65 · function

```
bool UE::FieldNotification::operator <(const FFieldId & A,const FInvocationElement & B)
```

AST · строки 65–68

```
67 Возвращает A.GetName().FastLess(B.Key.Id.GetName())
```

<a id="sym-1428726"></a>

## UE::FieldNotification::FFieldMulticastDelegate::Add

Source/Runtime/FieldNotification/Public/FieldNotificationDelegate.h, строка 73 · prototype

```
FDelegateHandle UE::FieldNotification::FFieldMulticastDelegate::Add(const UObject * InObject,FFieldId InFieldId,FDelegate InNewDelegate)
```

[Разбор связанной реализации](symbols-1429.md#sym-1428692)

<a id="sym-1428727"></a>

## UE::FieldNotification::FFieldMulticastDelegate::Add

Source/Runtime/FieldNotification/Public/FieldNotificationDelegate.h, строка 74 · prototype

```
FDelegateHandle UE::FieldNotification::FFieldMulticastDelegate::Add(const UObject * InObject,FFieldId InFieldId,const FDynamicDelegate & InDynamicDelegate)
```

[Разбор связанной реализации](symbols-1429.md#sym-1428693)

<a id="sym-1428728"></a>

## UE::FieldNotification::FFieldMulticastDelegate::Remove

Source/Runtime/FieldNotification/Public/FieldNotificationDelegate.h, строка 83 · prototype

```
FRemoveResult UE::FieldNotification::FFieldMulticastDelegate::Remove(FDelegateHandle InDelegate)
```

[Разбор связанной реализации](symbols-1429.md#sym-1428696)

<a id="sym-1428729"></a>

## UE::FieldNotification::FFieldMulticastDelegate::Remove

Source/Runtime/FieldNotification/Public/FieldNotificationDelegate.h, строка 84 · prototype

```
FRemoveResult UE::FieldNotification::FFieldMulticastDelegate::Remove(const FDynamicDelegate & InDynamicDelegate)
```

[Разбор связанной реализации](symbols-1429.md#sym-1428697)

<a id="sym-1428730"></a>

## UE::FieldNotification::FFieldMulticastDelegate::RemoveFrom

Source/Runtime/FieldNotification/Public/FieldNotificationDelegate.h, строка 91 · prototype

```
FRemoveFromResult UE::FieldNotification::FFieldMulticastDelegate::RemoveFrom(const UObject * InObject,FFieldId InFieldId,FDelegateHandle InDelegate)
```

[Разбор связанной реализации](symbols-1429.md#sym-1428699)

<a id="sym-1428731"></a>

## UE::FieldNotification::FFieldMulticastDelegate::RemoveFrom

Source/Runtime/FieldNotification/Public/FieldNotificationDelegate.h, строка 92 · prototype

```
FRemoveFromResult UE::FieldNotification::FFieldMulticastDelegate::RemoveFrom(const UObject * InObject,FFieldId InFieldId,const FDynamicDelegate & InDynamicDelegate)
```

[Разбор связанной реализации](symbols-1429.md#sym-1428701)

<a id="sym-1428732"></a>

## UE::FieldNotification::FFieldMulticastDelegate::RemoveAll

Source/Runtime/FieldNotification/Public/FieldNotificationDelegate.h, строка 99 · prototype

```
FRemoveAllResult UE::FieldNotification::FFieldMulticastDelegate::RemoveAll(const UObject * InObject,FDelegateUserObjectConst InUserObject)
```

[Разбор связанной реализации](symbols-1429.md#sym-1428703)

<a id="sym-1428733"></a>

## UE::FieldNotification::FFieldMulticastDelegate::RemoveAll

Source/Runtime/FieldNotification/Public/FieldNotificationDelegate.h, строка 100 · prototype

```
FRemoveAllResult UE::FieldNotification::FFieldMulticastDelegate::RemoveAll(const UObject * InObject,FFieldId InFieldId,FDelegateUserObjectConst InUserObject)
```

[Разбор связанной реализации](symbols-1429.md#sym-1428705)

<a id="sym-1428734"></a>

## UE::FieldNotification::FFieldMulticastDelegate::Broadcast

Source/Runtime/FieldNotification/Public/FieldNotificationDelegate.h, строка 102 · prototype

```
void UE::FieldNotification::FFieldMulticastDelegate::Broadcast(UObject * InObject,FFieldId InFieldId)
```

Реализация для этой записи пока не установлена.

<a id="sym-1428735"></a>

## UE::FieldNotification::FFieldMulticastDelegate::Reset

Source/Runtime/FieldNotification/Public/FieldNotificationDelegate.h, строка 104 · prototype

```
void UE::FieldNotification::FFieldMulticastDelegate::Reset()
```

[Разбор связанной реализации](symbols-1429.md#sym-1428708)

<a id="sym-1428736"></a>

## UE::FieldNotification::FFieldMulticastDelegate::FDelegateView::FDelegateView

Source/Runtime/FieldNotification/Public/FieldNotificationDelegate.h, строка 108 · function

```
UE::FieldNotification::FFieldMulticastDelegate::FDelegateView::FDelegateView(const UObject * InKeyObj,FFieldId InKeyId,const UObject * InObj,FName InFunction)
```

AST · строки 108–110

```
109 Инициализирует — : KeyObject(InKeyObj), KeyField(InKeyId), BindingObject(InObj), BindingFunctionName(InFunction)
110 Пустое тело функции.
```

<a id="sym-1428737"></a>

## UE::FieldNotification::FFieldMulticastDelegate::GetView

Source/Runtime/FieldNotification/Public/FieldNotificationDelegate.h, строка 116 · prototype

```
TArray<FDelegateView> UE::FieldNotification::FFieldMulticastDelegate::GetView() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1428738"></a>

## UE::FieldNotification::FFieldMulticastDelegate::LowerBound

Source/Runtime/FieldNotification/Public/FieldNotificationDelegate.h, строка 119 · function

```
int32 UE::FieldNotification::FFieldMulticastDelegate::LowerBound(FFieldId InFieldId) const
```

AST · строки 119–123

```
121 Объявляет — int32 Num = AddedEmplaceAt > GetNum(Delegates) ? GetNum(Delegates) : AddedEmplaceAt;
122 Возвращает AlgoImpl::LowerBoundInternal(GetData(Delegates), Num, InFieldId, FIdentityFunctor(), TLess<>())
```

<a id="sym-1428739"></a>

## UE::FieldNotification::FFieldMulticastDelegate::LowerBound

Source/Runtime/FieldNotification/Public/FieldNotificationDelegate.h, строка 125 · function

```
int32 UE::FieldNotification::FFieldMulticastDelegate::LowerBound(const FInvocationKey & InKey) const
```

AST · строки 125–129

```
127 Объявляет — int32 Num = AddedEmplaceAt > GetNum(Delegates) ? GetNum(Delegates) : AddedEmplaceAt;
128 Возвращает AlgoImpl::LowerBoundInternal(GetData(Delegates), Num, InKey, FIdentityFunctor(), TLess<>())
```

<a id="sym-1428740"></a>

## UE::FieldNotification::FFieldMulticastDelegate::UpperBound

Source/Runtime/FieldNotification/Public/FieldNotificationDelegate.h, строка 131 · function

```
int32 UE::FieldNotification::FFieldMulticastDelegate::UpperBound(FFieldId InFieldId) const
```

AST · строки 131–135

```
133 Объявляет — int32 Num = AddedEmplaceAt > GetNum(Delegates) ? GetNum(Delegates) : AddedEmplaceAt;
134 Возвращает AlgoImpl::UpperBoundInternal(GetData(Delegates), Num, InFieldId, FIdentityFunctor(), TLess<>())
```

<a id="sym-1428741"></a>

## UE::FieldNotification::FFieldMulticastDelegate::UpperBound

Source/Runtime/FieldNotification/Public/FieldNotificationDelegate.h, строка 137 · function

```
int32 UE::FieldNotification::FFieldMulticastDelegate::UpperBound(const FInvocationKey & InKey) const
```

AST · строки 137–141

```
139 Объявляет — int32 Num = AddedEmplaceAt > GetNum(Delegates) ? GetNum(Delegates) : AddedEmplaceAt;
140 Возвращает AlgoImpl::UpperBoundInternal(GetData(Delegates), Num, InKey, FIdentityFunctor(), TLess<>())
```

<a id="sym-1428742"></a>

## UE::FieldNotification::FFieldMulticastDelegate::ExecuteLockOperations

Source/Runtime/FieldNotification/Public/FieldNotificationDelegate.h, строка 143 · prototype

```
void UE::FieldNotification::FFieldMulticastDelegate::ExecuteLockOperations()
```

[Разбор связанной реализации](symbols-1429.md#sym-1428709)

<a id="sym-1428743"></a>

## UE::FieldNotification::FFieldMulticastDelegate::RemoveElement

Source/Runtime/FieldNotification/Public/FieldNotificationDelegate.h, строка 144 · prototype

```
void UE::FieldNotification::FFieldMulticastDelegate::RemoveElement(FInvocationElement & Element,int32 Index,FRemoveResult & Result)
```

[Разбор связанной реализации](symbols-1429.md#sym-1428694)

<a id="sym-1428744"></a>

## UE::FieldNotification::FFieldMulticastDelegate::CompleteRemove

Source/Runtime/FieldNotification/Public/FieldNotificationDelegate.h, строка 145 · prototype

```
void UE::FieldNotification::FFieldMulticastDelegate::CompleteRemove(FRemoveResult & Result) const
```

[Разбор связанной реализации](symbols-1429.md#sym-1428695)

<a id="sym-1428745"></a>

## UE::FieldNotification::FFieldMulticastDelegate::RemoveFrom

Source/Runtime/FieldNotification/Public/FieldNotificationDelegate.h, строка 147 · prototype

```
void UE::FieldNotification::FFieldMulticastDelegate::RemoveFrom(TRemoveOrUnbind & RemoveOrUnbind,FFieldId FieldId,bool & bFieldPresent)
```

[Разбор связанной реализации](symbols-1429.md#sym-1428698)

<a id="sym-1428746"></a>

## UE::FieldNotification::Helpers::IsValidAsField

Source/Runtime/FieldNotification/Public/FieldNotificationHelpers.h, строка 10 · function

```
bool UE::FieldNotification::Helpers::IsValidAsField(const UFunction * InFunction)
```

AST · строки 10–17

```
12 Возвращает InFunction != nullptr && !InFunction->HasAnyFunctionFlags(FUNC_Net | FUNC_Event) && InFunction->HasAllFunctionFlags(FUNC_BlueprintCallable | FUNC_Const) && InFunction->NumParms == 1 && InFunction->GetReturnProperty() != nullptr
```

<a id="sym-1428747"></a>

## UE::FieldNotification::FFieldId::FFieldId

Source/Runtime/FieldNotification/Public/FieldNotificationId.h, строка 18 · prototype

```
UE::FieldNotification::FFieldId::FFieldId()
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1428748"></a>

## UE::FieldNotification::FFieldId::FFieldId

Source/Runtime/FieldNotification/Public/FieldNotificationId.h, строка 20 · function

```
UE::FieldNotification::FFieldId::FFieldId(FName InFieldName,int32 InBitNumber)
```

AST · строки 20–24

```
21 Инициализирует — : FieldName(InFieldName) , BitNumber(InBitNumber)
23 Пустое тело функции.
```

<a id="sym-1428749"></a>

## UE::FieldNotification::FFieldId::IsValid

Source/Runtime/FieldNotification/Public/FieldNotificationId.h, строка 28 · function

```
bool UE::FieldNotification::FFieldId::IsValid() const
```

AST · строки 28–31

```
30 Возвращает !FieldName.IsNone()
```

<a id="sym-1428750"></a>

## UE::FieldNotification::FFieldId::GetIndex

Source/Runtime/FieldNotification/Public/FieldNotificationId.h, строка 33 · function

```
int32 UE::FieldNotification::FFieldId::GetIndex() const
```

AST · строки 33–36

```
35 Возвращает BitNumber
```

<a id="sym-1428751"></a>

## UE::FieldNotification::FFieldId::GetName

Source/Runtime/FieldNotification/Public/FieldNotificationId.h, строка 38 · function

```
FName UE::FieldNotification::FFieldId::GetName() const
```

AST · строки 38–41

```
40 Возвращает FieldName
```

<a id="sym-1428752"></a>

## UE::FieldNotification::FFieldId::ToVariant

Source/Runtime/FieldNotification/Public/FieldNotificationId.h, строка 43 · function

```
FFieldVariant UE::FieldNotification::FFieldId::ToVariant(UObject * InContainer) const
```

AST · строки 43–57

```
45 Если (InContainer && IsValid())
47   Если (UFunction* Function = InContainer->GetClass()->FindFunctionByName(FieldName))
49     Возвращает FFieldVariant(Function)
51   Иначе
51     Если (FProperty* Property = InContainer->GetClass()->FindPropertyByName(FieldName))
53       Возвращает FFieldVariant(Property)
56 Возвращает FFieldVariant()
```

<a id="sym-1428753"></a>

## UE::FieldNotification::FFieldId::operator ==

Source/Runtime/FieldNotification/Public/FieldNotificationId.h, строка 59 · function

```
bool UE::FieldNotification::FFieldId::operator ==(const FFieldId & Other) const
```

Результат определяет оператор == для левого операнда FieldName и правого операнда Other.FieldName.

AST · строки 59–62

```
61 Возвращает FieldName == Other.FieldName
```

<a id="sym-1428754"></a>

## UE::FieldNotification::FFieldId::operator !=

Source/Runtime/FieldNotification/Public/FieldNotificationId.h, строка 64 · function

```
bool UE::FieldNotification::FFieldId::operator !=(const FFieldId & Other) const
```

Результат определяет оператор != для левого операнда FieldName и правого операнда Other.FieldName.

AST · строки 64–67

```
66 Возвращает FieldName != Other.FieldName
```

<a id="sym-1428755"></a>

## UE::FieldNotification::GetTypeHash

Source/Runtime/FieldNotification/Public/FieldNotificationId.h, строка 69 · function

```
int32 UE::FieldNotification::GetTypeHash(const FFieldId & Value)
```

Возвращает результат GetTypeHash с аргументами Value.FieldName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 69–72

```
71 Возвращает GetTypeHash(Value.FieldName)
```

<a id="sym-1428756"></a>

## FFieldNotificationId::FFieldNotificationId

Source/Runtime/FieldNotification/Public/FieldNotificationId.h, строка 90 · prototype

```
FFieldNotificationId::FFieldNotificationId()
```

Явное объявление · строки 90–90

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1428757"></a>

## FFieldNotificationId::FFieldNotificationId

Source/Runtime/FieldNotification/Public/FieldNotificationId.h, строка 92 · function

```
FFieldNotificationId::FFieldNotificationId(FName InFieldName)
```

AST · строки 92–96

```
93 Инициализирует — : FieldName(InFieldName)
94 Пустое тело функции.
```

<a id="sym-1428758"></a>

## FFieldNotificationId::IsValid

Source/Runtime/FieldNotification/Public/FieldNotificationId.h, строка 99 · function

```
bool FFieldNotificationId::IsValid() const
```

AST · строки 99–102

```
101 Возвращает !FieldName.IsNone()
```

<a id="sym-1428759"></a>

## FFieldNotificationId::GetFieldName

Source/Runtime/FieldNotification/Public/FieldNotificationId.h, строка 104 · function

```
FName FFieldNotificationId::GetFieldName() const
```

AST · строки 104–107

```
106 Возвращает FieldName
```

<a id="sym-1428760"></a>

## FFieldNotificationId::operator ==

Source/Runtime/FieldNotification/Public/FieldNotificationId.h, строка 109 · function

```
bool FFieldNotificationId::operator ==(const FFieldNotificationId & Other) const
```

Результат определяет оператор == для левого операнда FieldName и правого операнда Other.FieldName.

AST · строки 109–112

```
111 Возвращает FieldName == Other.FieldName
```

<a id="sym-1428761"></a>

## FFieldNotificationId::operator !=

Source/Runtime/FieldNotification/Public/FieldNotificationId.h, строка 114 · function

```
bool FFieldNotificationId::operator !=(const FFieldNotificationId & Other) const
```

Результат определяет оператор != для левого операнда FieldName и правого операнда Other.FieldName.

AST · строки 114–117

```
116 Возвращает FieldName != Other.FieldName
```

<a id="sym-1428762"></a>

## GetTypeHash

Source/Runtime/FieldNotification/Public/FieldNotificationId.h, строка 119 · function

```
int32 GetTypeHash(const FFieldNotificationId & Value)
```

Возвращает результат GetTypeHash с аргументами Value.FieldName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 119–122

```
121 Возвращает GetTypeHash(Value.FieldName)
```

<a id="sym-1428763"></a>

## UE::FieldNotification::FFieldVariant::FFieldVariant

Source/Runtime/FieldNotification/Public/FieldNotificationVariant.h, строка 16 · prototype

```
UE::FieldNotification::FFieldVariant::FFieldVariant()
```

Явное объявление · строки 16–16

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1428764"></a>

## UE::FieldNotification::FFieldVariant::FFieldVariant

Source/Runtime/FieldNotification/Public/FieldNotificationVariant.h, строка 18 · function

```
UE::FieldNotification::FFieldVariant::FFieldVariant(const FProperty * InProperty)
```

AST · строки 18–21

```
19 Инициализирует — : ::FFieldVariant(InProperty)
20 Пустое тело функции.
```

<a id="sym-1428765"></a>

## UE::FieldNotification::FFieldVariant::FFieldVariant

Source/Runtime/FieldNotification/Public/FieldNotificationVariant.h, строка 23 · function

```
UE::FieldNotification::FFieldVariant::FFieldVariant(const UFunction * InFunction)
```

AST · строки 23–26

```
24 Инициализирует — : ::FFieldVariant(InFunction)
25 Пустое тело функции.
```

<a id="sym-1428766"></a>

## UE::FieldNotification::FFieldVariant::IsProperty

Source/Runtime/FieldNotification/Public/FieldNotificationVariant.h, строка 39 · function

```
bool UE::FieldNotification::FFieldVariant::IsProperty() const
```

AST · строки 39–42

```
41 Возвращает IsValid() && !IsUObject()
```

<a id="sym-1428767"></a>

## UE::FieldNotification::FFieldVariant::IsFunction

Source/Runtime/FieldNotification/Public/FieldNotificationVariant.h, строка 44 · function

```
bool UE::FieldNotification::FFieldVariant::IsFunction() const
```

AST · строки 44–47

```
46 Возвращает IsValid() && IsUObject()
```

<a id="sym-1428768"></a>

## UE::FieldNotification::FFieldVariant::GetProperty

Source/Runtime/FieldNotification/Public/FieldNotificationVariant.h, строка 49 · function

```
FProperty * UE::FieldNotification::FFieldVariant::GetProperty()
```

AST · строки 49–52

```
51 Возвращает IsProperty() ? static_cast<FProperty*>(ToFieldUnsafe()) : nullptr
```

<a id="sym-1428769"></a>

## UE::FieldNotification::FFieldVariant::GetProperty

Source/Runtime/FieldNotification/Public/FieldNotificationVariant.h, строка 54 · function

```
const FProperty * UE::FieldNotification::FFieldVariant::GetProperty() const
```

AST · строки 54–57

```
56 Возвращает IsProperty() ? static_cast<const FProperty*>(ToFieldUnsafe()) : nullptr
```

<a id="sym-1428770"></a>

## UE::FieldNotification::FFieldVariant::GetFunction

Source/Runtime/FieldNotification/Public/FieldNotificationVariant.h, строка 59 · function

```
UFunction * UE::FieldNotification::FFieldVariant::GetFunction()
```

AST · строки 59–62

```
61 Возвращает IsFunction() ? static_cast<UFunction*>(ToUObjectUnsafe()) : nullptr
```

<a id="sym-1428771"></a>

## UE::FieldNotification::FFieldVariant::GetFunction

Source/Runtime/FieldNotification/Public/FieldNotificationVariant.h, строка 64 · function

```
const UFunction * UE::FieldNotification::FFieldVariant::GetFunction() const
```

AST · строки 64–67

```
66 Возвращает IsFunction() ? static_cast<const UFunction*>(ToUObjectUnsafe()) : nullptr
```

<a id="sym-1428772"></a>

## UE::FieldNotification::IClassDescriptor::GetField

Source/Runtime/FieldNotification/Public/IFieldNotificationClassDescriptor.h, строка 19 · function

```
FFieldId UE::FieldNotification::IClassDescriptor::GetField(const UClass * Class,FName InFieldName) const
```

AST · строки 19–32

```
21 Объявляет — FFieldId FoundId;
22 Вызывает ForEachField(Class, [&FoundId, InFieldName](const FFieldId Other) { if (Other.GetName() == InFieldName) { FoundId = Other; return false; } return true; })
31 Возвращает FoundId
```

<a id="sym-1428773"></a>

## UE::FieldNotification::IClassDescriptor::GetField::__anon312e0a7f0202

Source/Runtime/FieldNotification/Public/IFieldNotificationClassDescriptor.h, строка 23 · function

```
UE::FieldNotification::IClassDescriptor::GetField::__anon312e0a7f0202(const FFieldId Other)
```

Лямбда AST · строки 23–30

```
22 Захват лямбды — [&FoundId, InFieldName]
24 Если (Other.GetName() == InFieldName)
26   Записывает в FoundId значение Other
27   Возвращает false
29 Возвращает true
```

<a id="sym-1428774"></a>

## UE::FieldNotification::IClassDescriptor::ForEachField

Source/Runtime/FieldNotification/Public/IFieldNotificationClassDescriptor.h, строка 35 · function

```
void UE::FieldNotification::IClassDescriptor::ForEachField(const UClass * Class,TFunctionRef<bool (FFieldId FielId)> Callback) const
```

AST · строки 35–38

```
36 Пустое тело функции.
```

<a id="sym-1428775"></a>

## UE::FieldNotification::IClassDescriptor::~IClassDescriptor

Source/Runtime/FieldNotification/Public/IFieldNotificationClassDescriptor.h, строка 41 · prototype

```
UE::FieldNotification::IClassDescriptor::~IClassDescriptor()
```

Явное объявление · строки 41–41

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1428776"></a>

## DECLARE_DYNAMIC_DELEGATE_TwoParams

Source/Runtime/FieldNotification/Public/INotifyFieldValueChanged.h, строка 12 · prototype

```
DECLARE_DYNAMIC_DELEGATE_TwoParams(FFieldValueChangedDynamicDelegate,UObject *,Object,FFieldNotificationId,Field)
```

Явное объявление · строки 12–12

```
Объявляет одноадресный делегат. Аргументы объявления — (FFieldValueChangedDynamicDelegate,UObject *,Object,FFieldNotificationId,Field). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:61  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name))
```

<a id="sym-1428777"></a>

## INotifyFieldValueChanged::AddFieldValueChangedDelegate

Source/Runtime/FieldNotification/Public/INotifyFieldValueChanged.h, строка 33 · prototype

```
FDelegateHandle INotifyFieldValueChanged::AddFieldValueChangedDelegate(UE::FieldNotification::FFieldId InFieldId,FFieldValueChangedDelegate InNewDelegate)
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1428778"></a>

## INotifyFieldValueChanged::RemoveFieldValueChangedDelegate

Source/Runtime/FieldNotification/Public/INotifyFieldValueChanged.h, строка 36 · prototype

```
bool INotifyFieldValueChanged::RemoveFieldValueChangedDelegate(UE::FieldNotification::FFieldId InFieldId,FDelegateHandle InHandle)
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1428779"></a>

## INotifyFieldValueChanged::RemoveAllFieldValueChangedDelegates

Source/Runtime/FieldNotification/Public/INotifyFieldValueChanged.h, строка 39 · prototype

```
int32 INotifyFieldValueChanged::RemoveAllFieldValueChangedDelegates(FDelegateUserObjectConst InUserObject)
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1428780"></a>

## INotifyFieldValueChanged::RemoveAllFieldValueChangedDelegates

Source/Runtime/FieldNotification/Public/INotifyFieldValueChanged.h, строка 42 · prototype

```
int32 INotifyFieldValueChanged::RemoveAllFieldValueChangedDelegates(UE::FieldNotification::FFieldId InFieldId,FDelegateUserObjectConst InUserObject)
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1428781"></a>

## INotifyFieldValueChanged::GetFieldNotificationDescriptor

Source/Runtime/FieldNotification/Public/INotifyFieldValueChanged.h, строка 45 · prototype

```
const UE::FieldNotification::IClassDescriptor & INotifyFieldValueChanged::GetFieldNotificationDescriptor() const
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1428782"></a>

## INotifyFieldValueChanged::BroadcastFieldValueChanged

Source/Runtime/FieldNotification/Public/INotifyFieldValueChanged.h, строка 48 · prototype

```
void INotifyFieldValueChanged::BroadcastFieldValueChanged(UE::FieldNotification::FFieldId InFieldId)
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1428783"></a>

## FFoliageActor::AddReferencedObjects

Source/Runtime/Foliage/Private/FoliageActor.cpp, строка 12 · function

```
void FFoliageActor::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

AST · строки 12–21

```
14 Перебор — for (auto& Actor : ActorInstances)
16   Если (Actor != nullptr)
18     Вызывает Collector.AddReferencedObject(Actor, InThis)
```

<a id="sym-1428784"></a>

## FFoliageActor::Serialize

Source/Runtime/Foliage/Private/FoliageActor.cpp, строка 23 · function

```
void FFoliageActor::Serialize(FArchive & Ar)
```

AST с фрагментами · строки 23–38

```
25 Ветка препроцессора — #if WITH_EDITORONLY_DATA
26   Если (Ar.CustomVer(FFoliageCustomVersion::GUID) < FFoliageCustomVersion::FoliageActorSupportNoWeakPtr)
28     Операция — Ar << ActorInstances_Deprecated
30   Фрагмент с неоднозначным синтаксисом — else
33 Операция — Ar << ActorInstances
37 Операция — Ar << ActorClass
```

<a id="sym-1428785"></a>

## FFoliageActor::DestroyActors

Source/Runtime/Foliage/Private/FoliageActor.cpp, строка 40 · function

```
void FFoliageActor::DestroyActors(bool bOnLoad)
```

AST · строки 40–55

```
42 Объявляет — TArray<AActor*> CopyActorInstances(ActorInstances);
43 Вызывает ActorInstances.Empty()
44 Перебор — for (AActor* Actor : CopyActorInstances)
46   Если (Actor != nullptr)
48     Если (bOnLoad)
50       Вызывает Actor->ConditionalPostLoad()
52     Вызывает Actor->GetWorld()->DestroyActor(Actor)
```

<a id="sym-1428786"></a>

## FFoliageActor::IsInitialized

Source/Runtime/Foliage/Private/FoliageActor.cpp, строка 58 · function

```
bool FFoliageActor::IsInitialized() const
```

Результат определяет оператор != для левого операнда ActorClass и правого операнда nullptr.

AST · строки 58–61

```
60 Возвращает ActorClass != nullptr
```

<a id="sym-1428787"></a>

## FFoliageActor::Initialize

Source/Runtime/Foliage/Private/FoliageActor.cpp, строка 63 · function

```
void FFoliageActor::Initialize(const UFoliageType * FoliageType)
```

AST · строки 63–69

```
65 Вызывает check(!IsInitialized())
66 Объявляет — const UFoliageType_Actor* FoliageType_Actor = Cast<UFoliageType_Actor>(FoliageType);
67 Записывает в ActorClass значение FoliageType_Actor->ActorClass ? FoliageType_Actor->ActorClass.Get() : AActor::StaticClass()
68 Записывает в bShouldAttachToBaseComponent значение FoliageType_Actor->bShouldAttachToBaseComponent
```

<a id="sym-1428788"></a>

## FFoliageActor::Uninitialize

Source/Runtime/Foliage/Private/FoliageActor.cpp, строка 71 · function

```
void FFoliageActor::Uninitialize()
```

AST · строки 71–76

```
73 Вызывает check(IsInitialized())
74 Вызывает DestroyActors(false)
75 Записывает в ActorClass значение nullptr
```

<a id="sym-1428789"></a>

## FFoliageActor::Spawn

Source/Runtime/Foliage/Private/FoliageActor.cpp, строка 78 · function

```
AActor * FFoliageActor::Spawn(const FFoliageInstance & Instance)
```

AST · строки 78–100

```
80 Если (ActorClass == nullptr)
82   Возвращает nullptr
85 Объявляет — AInstancedFoliageActor* IFA = GetIFA();
87 Объявляет — FEditorScriptExecutionGuard ScriptGuard;
88 Объявляет — FActorSpawnParameters SpawnParameters;
89 Записывает в SpawnParameters.ObjectFlags значение RF_Transactional
90 Записывает в SpawnParameters.bHideFromSceneOutliner значение true
91 Записывает в SpawnParameters.bCreateActorPackage значение false
92 Записывает в SpawnParameters.OverrideLevel значение IFA->GetLevel()
93 Объявляет — AActor* NewActor = IFA->GetWorld()->SpawnActor(ActorClass, nullptr, nullptr, SpawnParameters);
94 Если (NewActor)
96   Вызывает NewActor->SetActorTransform(Instance.GetInstanceWorldTransform())
97   Вызывает FFoliageHelper::SetIsOwnedByFoliage(NewActor)
99 Возвращает NewActor
```

<a id="sym-1428790"></a>

## FFoliageActor::GetActorsFromSelectedIndices

Source/Runtime/Foliage/Private/FoliageActor.cpp, строка 102 · function

```
TArray<AActor * > FFoliageActor::GetActorsFromSelectedIndices(const TSet<int32> & SelectedIndices) const
```

AST · строки 102–116

```
104 Объявляет — TArray<AActor*> Selection;
105 Вызывает Selection.Reserve(SelectedIndices.Num())
106 Перебор — for (int32 i : SelectedIndices)
108   Вызывает check(i < ActorInstances.Num())
109   Если (ActorInstances[i] != nullptr)
111     Вызывает Selection.Add(ActorInstances[i])
115 Возвращает Selection
```

<a id="sym-1428791"></a>

## FFoliageActor::GetInstanceCount

Source/Runtime/Foliage/Private/FoliageActor.cpp, строка 118 · function

```
int32 FFoliageActor::GetInstanceCount() const
```

Возвращает результат ActorInstances.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 118–121

```
120 Возвращает ActorInstances.Num()
```

<a id="sym-1428792"></a>

## FFoliageActor::PreAddInstances

Source/Runtime/Foliage/Private/FoliageActor.cpp, строка 123 · function

```
void FFoliageActor::PreAddInstances(const UFoliageType * FoliageType,int32 Count)
```

AST · строки 123–130

```
125 Если (!IsInitialized())
127   Вызывает Initialize(FoliageType)
128   Вызывает check(IsInitialized())
```

<a id="sym-1428793"></a>

## FFoliageActor::AddInstance

Source/Runtime/Foliage/Private/FoliageActor.cpp, строка 132 · function

```
void FFoliageActor::AddInstance(const FFoliageInstance & NewInstance)
```

AST · строки 132–135

```
134 Вызывает ActorInstances.Add(Spawn(NewInstance))
```

<a id="sym-1428794"></a>

## FFoliageActor::AddExistingInstance

Source/Runtime/Foliage/Private/FoliageActor.cpp, строка 137 · function

```
void FFoliageActor::AddExistingInstance(const FFoliageInstance & ExistingInstance,UObject * InstanceImplementation)
```

AST · строки 137–146

```
139 Объявляет — AActor* Actor = Cast<AActor>(InstanceImplementation);
140 Вызывает check(Actor)
141 Вызывает check(Actor->GetClass() == ActorClass)
142 Вызывает Actor->SetActorTransform(ExistingInstance.GetInstanceWorldTransform())
143 Вызывает FFoliageHelper::SetIsOwnedByFoliage(Actor)
144 Вызывает check(GetIFA()->GetLevel() == Actor->GetLevel())
145 Вызывает ActorInstances.Add(Actor)
```

<a id="sym-1428795"></a>

## FFoliageActor::RemoveInstance

Source/Runtime/Foliage/Private/FoliageActor.cpp, строка 148 · function

```
void FFoliageActor::RemoveInstance(int32 InstanceIndex)
```

AST · строки 148–161

```
150 Если (ActorInstances.IsValidIndex(InstanceIndex))
152   Объявляет — AActor* Actor = ActorInstances[InstanceIndex];
153   Вызывает ActorInstances.RemoveAtSwap(InstanceIndex)
155   Если (Actor)
157     Вызывает Actor->GetWorld()->DestroyActor(Actor, true)
158     Записывает в bActorsDestroyed значение true
```

<a id="sym-1428796"></a>

## FFoliageActor::MoveInstance

Source/Runtime/Foliage/Private/FoliageActor.cpp, строка 163 · function

```
void FFoliageActor::MoveInstance(int32 InstanceIndex,UObject * & OutInstanceImplementation)
```

AST · строки 163–176

```
165 Записывает в OutInstanceImplementation значение nullptr
167 Если (ActorInstances.IsValidIndex(InstanceIndex))
169   Если (AActor* Actor = ActorInstances[InstanceIndex])
171     Записывает в OutInstanceImplementation значение Actor
174   Вызывает ActorInstances.RemoveAtSwap(InstanceIndex)
```

<a id="sym-1428797"></a>

## FFoliageActor::BeginUpdate

Source/Runtime/Foliage/Private/FoliageActor.cpp, строка 178 · function

```
void FFoliageActor::BeginUpdate()
```

Выполняет присваивание bActorsDestroyed из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 178–181

```
180 Записывает в bActorsDestroyed значение false
```

<a id="sym-1428798"></a>

## FFoliageActor::EndUpdate

Source/Runtime/Foliage/Private/FoliageActor.cpp, строка 183 · function

```
void FFoliageActor::EndUpdate()
```

AST · строки 183–193

```
185 Если (bActorsDestroyed)
190   Вызывает CollectGarbage(GARBAGE_COLLECTION_KEEPFLAGS)
192 Записывает в bActorsDestroyed значение false
```

<a id="sym-1428799"></a>

## FFoliageActor::SetInstanceWorldTransform

Source/Runtime/Foliage/Private/FoliageActor.cpp, строка 195 · function

```
void FFoliageActor::SetInstanceWorldTransform(int32 InstanceIndex,const FTransform & Transform,bool bTeleport)
```

AST · строки 195–204

```
197 Если (ActorInstances.IsValidIndex(InstanceIndex))
199   Если (AActor* Actor = ActorInstances[InstanceIndex])
201     Вызывает Actor->SetActorTransform(Transform)
```

<a id="sym-1428800"></a>

## FFoliageActor::GetInstanceWorldTransform

Source/Runtime/Foliage/Private/FoliageActor.cpp, строка 206 · function

```
FTransform FFoliageActor::GetInstanceWorldTransform(int32 InstanceIndex) const
```

AST · строки 206–217

```
208 Если (ActorInstances.IsValidIndex(InstanceIndex))
210   Если (AActor* Actor = ActorInstances[InstanceIndex])
212     Возвращает Actor->GetTransform()
216 Возвращает FTransform::Identity
```

<a id="sym-1428801"></a>

## FFoliageActor::IsOwnedComponent

Source/Runtime/Foliage/Private/FoliageActor.cpp, строка 219 · function

```
bool FFoliageActor::IsOwnedComponent(const UPrimitiveComponent * PrimitiveComponent) const
```

AST · строки 219–224

```
221 Объявляет — const AActor* Owner = PrimitiveComponent->GetOwner();
223 Возвращает ActorInstances.Contains(Owner)
```

<a id="sym-1428802"></a>

## FFoliageActor::FindIndex

Source/Runtime/Foliage/Private/FoliageActor.cpp, строка 226 · function

```
int32 FFoliageActor::FindIndex(const AActor * InActor) const
```

Возвращает результат ActorInstances.IndexOfByKey с аргументами InActor. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 226–229

```
228 Возвращает ActorInstances.IndexOfByKey(InActor)
```

<a id="sym-1428803"></a>

## FFoliageActor::GetInstanceIndexFrom

Source/Runtime/Foliage/Private/FoliageActor.cpp, строка 231 · function

```
int32 FFoliageActor::GetInstanceIndexFrom(const UPrimitiveComponent * PrimitiveComponent,int32 ComponentIndex) const
```

AST · строки 231–234

```
233 Возвращает FindIndex(PrimitiveComponent->GetOwner())
```

<a id="sym-1428804"></a>

## FFoliageActor::Refresh

Source/Runtime/Foliage/Private/FoliageActor.cpp, строка 236 · function

```
void FFoliageActor::Refresh(bool Async,bool Force)
```

AST · строки 236–245

```
238 Цикл — for (int32 i = 0; i < Info->Instances.Num(); ++i)
240   Если (!IsValid(ActorInstances[i]))
242     Записывает в ActorInstances[i] значение Spawn(Info->Instances[i])
```

<a id="sym-1428805"></a>

## FFoliageActor::OnHiddenEditorViewMaskChanged

Source/Runtime/Foliage/Private/FoliageActor.cpp, строка 247 · function

```
void FFoliageActor::OnHiddenEditorViewMaskChanged(uint64 InHiddenEditorViews)
```

AST · строки 247–260

```
249 Перебор — for (AActor* Actor : ActorInstances)
251   Если (Actor != nullptr)
253     Если (Actor->HiddenEditorViews != InHiddenEditorViews)
255       Записывает в Actor->HiddenEditorViews значение InHiddenEditorViews
256       Вызывает Actor->MarkComponentsRenderStateDirty()
```

<a id="sym-1428806"></a>

## FFoliageActor::UpdateActorTransforms

Source/Runtime/Foliage/Private/FoliageActor.cpp, строка 262 · function

```
void FFoliageActor::UpdateActorTransforms(const TArray<FFoliageInstance> & Instances)
```

AST · строки 262–268

```
264 Цикл — for (int32 i = 0; i < Instances.Num(); ++i)
266   Вызывает SetInstanceWorldTransform(i, Instances[i].GetInstanceWorldTransform(), true)
```

<a id="sym-1428807"></a>

## FFoliageActor::PostEditUndo

Source/Runtime/Foliage/Private/FoliageActor.cpp, строка 270 · function

```
void FFoliageActor::PostEditUndo(FFoliageInfo * InInfo,UFoliageType * FoliageType)
```

AST · строки 270–276

```
273 Вызывает FFoliageImpl::PostEditUndo(InInfo, FoliageType)
274 Вызывает check(Info == InInfo)
275 Вызывает UpdateActorTransforms(Info->Instances)
```

<a id="sym-1428808"></a>

## FFoliageActor::PreMoveInstances

Source/Runtime/Foliage/Private/FoliageActor.cpp, строка 278 · function

```
void FFoliageActor::PreMoveInstances(TArrayView<const int32> InInstancesMoved)
```

AST · строки 278–287

```
280 Перебор — for (int32 Index : InInstancesMoved)
282   Если (AActor* Actor = ActorInstances[Index])
284     Вызывает Actor->Modify()
```

<a id="sym-1428809"></a>

## FFoliageActor::PostMoveInstances

Source/Runtime/Foliage/Private/FoliageActor.cpp, строка 289 · function

```
void FFoliageActor::PostMoveInstances(TArrayView<const int32> InInstancesMoved,bool bFinished)
```

AST · строки 289–307

```
292 Объявляет — TArray<AActor*> MovedActors;
293 Вызывает MovedActors.Reserve(InInstancesMoved.Num())
294 Перебор — for (int32 Index : InInstancesMoved)
296   Если (AActor * Actor = ActorInstances[Index])
298     Вызывает MovedActors.Add(Actor)
299     Вызывает Actor->PostEditMove(bFinished)
303 Если (GIsEditor && GEngine && MovedActors.Num() && bFinished)
305   Вызывает GEngine->BroadcastActorsMoved(MovedActors)
```

<a id="sym-1428810"></a>

## FFoliageActor::NotifyFoliageTypeChanged

Source/Runtime/Foliage/Private/FoliageActor.cpp, строка 309 · function

```
bool FFoliageActor::NotifyFoliageTypeChanged(UFoliageType * FoliageType,bool bSourceChanged)
```

AST · строки 309–342

```
311 Если (!IsInitialized())
313   Возвращает false
316 Если (UFoliageType_Actor* FoliageTypeActor = Cast<UFoliageType_Actor>(FoliageType))
318   Если (FoliageTypeActor->bStaticMeshOnly)
321     Возвращает true
324   Объявляет — AInstancedFoliageActor* IFA = GetIFA();
325   Если (bShouldAttachToBaseComponent != FoliageTypeActor->bShouldAttachToBaseComponent)
327     Записывает в bShouldAttachToBaseComponent значение FoliageTypeActor->bShouldAttachToBaseComponent
328     Если (!bShouldAttachToBaseComponent)
330       Вызывает IFA->RemoveBaseComponentOnFoliageTypeInstances(FoliageType)
335 Если (bSourceChanged)
337   Вызывает Reapply(FoliageType)
338   Вызывает ApplySelection(true, Info->SelectedIndices)
341 Возвращает false
```

<a id="sym-1428811"></a>

## FFoliageActor::Reapply

Source/Runtime/Foliage/Private/FoliageActor.cpp, строка 344 · function

```
void FFoliageActor::Reapply(const UFoliageType * FoliageType)
```

AST · строки 344–360

```
346 Объявляет — AInstancedFoliageActor* IFA = GetIFA();
347 Вызывает IFA->Modify()
348 Вызывает DestroyActors(false)
350 Если (IsInitialized())
352   Вызывает Uninitialize()
354 Вызывает Initialize(FoliageType)
356 Цикл — for (int32 i = 0; i < Info->Instances.Num(); ++i)
358   Вызывает ActorInstances.Add(Spawn(Info->Instances[i]))
```

<a id="sym-1428812"></a>

## FFoliageActor::SelectAllInstances

Source/Runtime/Foliage/Private/FoliageActor.cpp, строка 362 · function

```
void FFoliageActor::SelectAllInstances(bool bSelect)
```

AST · строки 362–365

```
364 Вызывает AInstancedFoliageActor::SelectionChanged.Broadcast(bSelect, ObjectPtrDecay(ActorInstances))
```

<a id="sym-1428813"></a>

## FFoliageActor::SelectInstance

Source/Runtime/Foliage/Private/FoliageActor.cpp, строка 367 · function

```
void FFoliageActor::SelectInstance(bool bSelect,int32 Index)
```

AST · строки 367–378

```
369 Если (ActorInstances.IsValidIndex(Index))
371   Если (AActor* Actor = ActorInstances[Index])
373     Объявляет — TArray<AActor*> SingleInstance;
374     Вызывает SingleInstance.Add(Actor)
375     Вызывает AInstancedFoliageActor::SelectionChanged.Broadcast(bSelect, SingleInstance)
```

<a id="sym-1428814"></a>

## FFoliageActor::SelectInstances

Source/Runtime/Foliage/Private/FoliageActor.cpp, строка 380 · function

```
void FFoliageActor::SelectInstances(bool bSelect,const TSet<int32> & SelectedIndices)
```

AST · строки 380–383

```
382 Вызывает AInstancedFoliageActor::SelectionChanged.Broadcast(bSelect, GetActorsFromSelectedIndices(SelectedIndices))
```

<a id="sym-1428815"></a>

## FFoliageActor::GetSelectionBoundingBox

Source/Runtime/Foliage/Private/FoliageActor.cpp, строка 385 · function

```
FBox FFoliageActor::GetSelectionBoundingBox(const TSet<int32> & SelectedIndices) const
```

AST · строки 385–394

```
387 Объявляет — FBox BoundingBox(EForceInit::ForceInit);
388 Объявляет — TArray<AActor*> SelectedActors = GetActorsFromSelectedIndices(SelectedIndices);
389 Перебор — for (auto Actor : SelectedActors)
391   Обновляет BoundingBox операцией += с Actor->GetComponentsBoundingBox()
393 Возвращает BoundingBox
```

<a id="sym-1428816"></a>

## FFoliageActor::ApplySelection

Source/Runtime/Foliage/Private/FoliageActor.cpp, строка 395 · function

```
void FFoliageActor::ApplySelection(bool bApply,const TSet<int32> & SelectedIndices)
```

AST · строки 395–401

```
397 Если (bApply && SelectedIndices.Num() > 0)
399   Вызывает AInstancedFoliageActor::SelectionChanged.Broadcast(true, GetActorsFromSelectedIndices(SelectedIndices))
```

<a id="sym-1428817"></a>

## FFoliageActor::ClearSelection

Source/Runtime/Foliage/Private/FoliageActor.cpp, строка 403 · function

```
void FFoliageActor::ClearSelection(const TSet<int32> & SelectedIndices)
```

AST · строки 403–406

```
405 Вызывает AInstancedFoliageActor::SelectionChanged.Broadcast(false, GetActorsFromSelectedIndices(SelectedIndices))
```

<a id="sym-1428818"></a>

## FFoliageActor::UpdateInstanceFromActor

Source/Runtime/Foliage/Private/FoliageActor.cpp, строка 408 · function

```
bool FFoliageActor::UpdateInstanceFromActor(int32 Index,FFoliageInfo & FoliageInfo)
```

AST · строки 408–431

```
410 Если (ActorInstances.IsValidIndex(Index))
412   Если (AActor* Actor = ActorInstances[Index])
414     Объявляет — AInstancedFoliageActor* IFA = GetIFA();
415     Вызывает IFA->Modify()
416     Объявляет — const bool bChecked = false;
417     Вызывает FoliageInfo.InstanceHash->RemoveInstance(FoliageInfo.Instances[Index].Location, Index, bChecked)
419     Объявляет — FTransform ActorTransform = Actor->GetTransform();
420     Записывает в FoliageInfo.Instances[Index].Location значение ActorTransform.GetLocation()
421     Записывает в FoliageInfo.Instances[Index].Rotation значение FRotator(ActorTransform.GetRotation())
422     Записывает в FoliageInfo.Instances[Index].PreAlignRotation значение FoliageInfo.Instances[Index].Rotation
423     Записывает в FoliageInfo.Instances[Index].DrawScale3D значение (FVector3f)Actor->GetActorScale3D()
424     Вызывает FoliageInfo.InstanceHash->InsertInstance(FoliageInfo.Instances[Index].Location, Index)
426     Возвращает true
430 Возвращает false
```

<a id="sym-1428819"></a>

## FFoliageActor::GetInvalidInstances

Source/Runtime/Foliage/Private/FoliageActor.cpp, строка 433 · function

```
void FFoliageActor::GetInvalidInstances(TArray<int32> & InvalidInstances)
```

AST · строки 433–442

```
435 Цикл — for (int32 Index = 0; Index < ActorInstances.Num(); ++Index)
437   Если (ActorInstances[Index] == nullptr)
439     Вызывает InvalidInstances.Add(Index)
```

<a id="sym-1428820"></a>

## FFoliageActor::FFoliageActor

Source/Runtime/Foliage/Private/FoliageActor.h, строка 16 · function

```
FFoliageActor::FFoliageActor(FFoliageInfo * Info)
```

AST · строки 16–24

```
17 Инициализирует — : FFoliageImpl(Info) , ActorClass(nullptr) , bShouldAttachToBaseComponent(true) #if WITH_EDITOR , bActorsDestroyed(false)
23 Пустое тело функции.
```

<a id="sym-1428821"></a>

## FFoliageActor::AddReferencedObjects

Source/Runtime/Foliage/Private/FoliageActor.h, строка 26 · prototype

```
void FFoliageActor::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1429.md#sym-1428783)

<a id="sym-1428822"></a>

## FFoliageActor::Serialize

Source/Runtime/Foliage/Private/FoliageActor.h, строка 27 · prototype

```
void FFoliageActor::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1429.md#sym-1428784)

<a id="sym-1428823"></a>

## FFoliageActor::DestroyActors

Source/Runtime/Foliage/Private/FoliageActor.h, строка 28 · prototype

```
void FFoliageActor::DestroyActors(bool bOnLoad)
```

[Разбор связанной реализации](symbols-1429.md#sym-1428785)

<a id="sym-1428824"></a>

## FFoliageActor::IsInitialized

Source/Runtime/Foliage/Private/FoliageActor.h, строка 31 · prototype

```
bool FFoliageActor::IsInitialized() const
```

[Разбор связанной реализации](symbols-1429.md#sym-1428786)

<a id="sym-1428825"></a>

## FFoliageActor::Initialize

Source/Runtime/Foliage/Private/FoliageActor.h, строка 32 · prototype

```
void FFoliageActor::Initialize(const UFoliageType * FoliageType)
```

[Разбор связанной реализации](symbols-1429.md#sym-1428787)

<a id="sym-1428826"></a>

## FFoliageActor::Uninitialize

Source/Runtime/Foliage/Private/FoliageActor.h, строка 33 · prototype

```
void FFoliageActor::Uninitialize()
```

[Разбор связанной реализации](symbols-1429.md#sym-1428788)

<a id="sym-1428827"></a>

## FFoliageActor::GetInstanceCount

Source/Runtime/Foliage/Private/FoliageActor.h, строка 34 · prototype

```
int32 FFoliageActor::GetInstanceCount() const
```

[Разбор связанной реализации](symbols-1429.md#sym-1428791)

<a id="sym-1428828"></a>

## FFoliageActor::PreAddInstances

Source/Runtime/Foliage/Private/FoliageActor.h, строка 35 · prototype

```
void FFoliageActor::PreAddInstances(const UFoliageType * FoliageType,int32 Count)
```

[Разбор связанной реализации](symbols-1429.md#sym-1428792)

<a id="sym-1428829"></a>

## FFoliageActor::AddInstance

Source/Runtime/Foliage/Private/FoliageActor.h, строка 36 · prototype

```
void FFoliageActor::AddInstance(const FFoliageInstance & NewInstance)
```

[Разбор связанной реализации](symbols-1429.md#sym-1428793)

<a id="sym-1428830"></a>

## FFoliageActor::AddExistingInstance

Source/Runtime/Foliage/Private/FoliageActor.h, строка 37 · prototype

```
void FFoliageActor::AddExistingInstance(const FFoliageInstance & ExistingInstance,UObject * InstanceImplementation)
```

[Разбор связанной реализации](symbols-1429.md#sym-1428794)

<a id="sym-1428831"></a>

## FFoliageActor::RemoveInstance

Source/Runtime/Foliage/Private/FoliageActor.h, строка 38 · prototype

```
void FFoliageActor::RemoveInstance(int32 InstanceIndex)
```

[Разбор связанной реализации](symbols-1429.md#sym-1428795)

<a id="sym-1428832"></a>

## FFoliageActor::MoveInstance

Source/Runtime/Foliage/Private/FoliageActor.h, строка 39 · prototype

```
void FFoliageActor::MoveInstance(int32 InstanceIndex,UObject * & OutInstanceImplementation)
```

[Разбор связанной реализации](symbols-1429.md#sym-1428796)

<a id="sym-1428833"></a>

## FFoliageActor::SetInstanceWorldTransform

Source/Runtime/Foliage/Private/FoliageActor.h, строка 40 · prototype

```
void FFoliageActor::SetInstanceWorldTransform(int32 InstanceIndex,const FTransform & Transform,bool bTeleport)
```

[Разбор связанной реализации](symbols-1429.md#sym-1428799)

<a id="sym-1428834"></a>

## FFoliageActor::GetInstanceWorldTransform

Source/Runtime/Foliage/Private/FoliageActor.h, строка 41 · prototype

```
FTransform FFoliageActor::GetInstanceWorldTransform(int32 InstanceIndex) const
```

[Разбор связанной реализации](symbols-1429.md#sym-1428800)

<a id="sym-1428835"></a>

## FFoliageActor::IsOwnedComponent

Source/Runtime/Foliage/Private/FoliageActor.h, строка 42 · prototype

```
bool FFoliageActor::IsOwnedComponent(const UPrimitiveComponent * PrimitiveComponent) const
```

[Разбор связанной реализации](symbols-1429.md#sym-1428801)

<a id="sym-1428836"></a>

## FFoliageActor::FindIndex

Source/Runtime/Foliage/Private/FoliageActor.h, строка 43 · prototype

```
int32 FFoliageActor::FindIndex(const AActor * InActor) const
```

[Разбор связанной реализации](symbols-1429.md#sym-1428802)

<a id="sym-1428837"></a>

## FFoliageActor::GetInstanceIndexFrom

Source/Runtime/Foliage/Private/FoliageActor.h, строка 44 · prototype

```
int32 FFoliageActor::GetInstanceIndexFrom(const UPrimitiveComponent * PrimitiveComponent,int32 ComponentIndex) const
```

[Разбор связанной реализации](symbols-1429.md#sym-1428803)

<a id="sym-1428838"></a>

## FFoliageActor::SelectAllInstances

Source/Runtime/Foliage/Private/FoliageActor.h, строка 46 · prototype

```
void FFoliageActor::SelectAllInstances(bool bSelect)
```

[Разбор связанной реализации](symbols-1429.md#sym-1428812)

<a id="sym-1428839"></a>

## FFoliageActor::SelectInstance

Source/Runtime/Foliage/Private/FoliageActor.h, строка 47 · prototype

```
void FFoliageActor::SelectInstance(bool bSelect,int32 Index)
```

[Разбор связанной реализации](symbols-1429.md#sym-1428813)

<a id="sym-1428840"></a>

## FFoliageActor::SelectInstances

Source/Runtime/Foliage/Private/FoliageActor.h, строка 48 · prototype

```
void FFoliageActor::SelectInstances(bool bSelect,const TSet<int32> & SelectedIndices)
```

[Разбор связанной реализации](symbols-1429.md#sym-1428814)

<a id="sym-1428841"></a>

## FFoliageActor::GetSelectionBoundingBox

Source/Runtime/Foliage/Private/FoliageActor.h, строка 49 · prototype

```
FBox FFoliageActor::GetSelectionBoundingBox(const TSet<int32> & SelectedIndices) const
```

[Разбор связанной реализации](symbols-1429.md#sym-1428815)

<a id="sym-1428842"></a>

## FFoliageActor::ApplySelection

Source/Runtime/Foliage/Private/FoliageActor.h, строка 50 · prototype

```
void FFoliageActor::ApplySelection(bool bApply,const TSet<int32> & SelectedIndices)
```

[Разбор связанной реализации](symbols-1429.md#sym-1428816)

<a id="sym-1428843"></a>

## FFoliageActor::ClearSelection

Source/Runtime/Foliage/Private/FoliageActor.h, строка 51 · prototype

```
void FFoliageActor::ClearSelection(const TSet<int32> & SelectedIndices)
```

[Разбор связанной реализации](symbols-1429.md#sym-1428817)

<a id="sym-1428844"></a>

## FFoliageActor::BeginUpdate

Source/Runtime/Foliage/Private/FoliageActor.h, строка 53 · prototype

```
void FFoliageActor::BeginUpdate()
```

[Разбор связанной реализации](symbols-1429.md#sym-1428797)

<a id="sym-1428845"></a>

## FFoliageActor::EndUpdate

Source/Runtime/Foliage/Private/FoliageActor.h, строка 54 · prototype

```
void FFoliageActor::EndUpdate()
```

[Разбор связанной реализации](symbols-1429.md#sym-1428798)

<a id="sym-1428846"></a>

## FFoliageActor::Refresh

Source/Runtime/Foliage/Private/FoliageActor.h, строка 55 · prototype

```
void FFoliageActor::Refresh(bool Async,bool Force)
```

[Разбор связанной реализации](symbols-1429.md#sym-1428804)

<a id="sym-1428847"></a>

## FFoliageActor::OnHiddenEditorViewMaskChanged

Source/Runtime/Foliage/Private/FoliageActor.h, строка 56 · prototype

```
void FFoliageActor::OnHiddenEditorViewMaskChanged(uint64 InHiddenEditorViews)
```

[Разбор связанной реализации](symbols-1429.md#sym-1428805)

<a id="sym-1428848"></a>

## FFoliageActor::PostEditUndo

Source/Runtime/Foliage/Private/FoliageActor.h, строка 57 · prototype

```
void FFoliageActor::PostEditUndo(FFoliageInfo * InInfo,UFoliageType * FoliageType)
```

[Разбор связанной реализации](symbols-1429.md#sym-1428807)

<a id="sym-1428849"></a>

## FFoliageActor::PreMoveInstances

Source/Runtime/Foliage/Private/FoliageActor.h, строка 58 · prototype

```
void FFoliageActor::PreMoveInstances(TArrayView<const int32> InInstancesMoved)
```

[Разбор связанной реализации](symbols-1429.md#sym-1428808)

<a id="sym-1428850"></a>

## FFoliageActor::PostMoveInstances

Source/Runtime/Foliage/Private/FoliageActor.h, строка 59 · prototype

```
void FFoliageActor::PostMoveInstances(TArrayView<const int32> InInstancesMoved,bool bFinished)
```

[Разбор связанной реализации](symbols-1429.md#sym-1428809)

<a id="sym-1428851"></a>

## FFoliageActor::NotifyFoliageTypeChanged

Source/Runtime/Foliage/Private/FoliageActor.h, строка 60 · prototype

```
bool FFoliageActor::NotifyFoliageTypeChanged(UFoliageType * FoliageType,bool bSourceChanged)
```

[Разбор связанной реализации](symbols-1429.md#sym-1428810)

<a id="sym-1428852"></a>

## FFoliageActor::Reapply

Source/Runtime/Foliage/Private/FoliageActor.h, строка 61 · prototype

```
void FFoliageActor::Reapply(const UFoliageType * FoliageType)
```

[Разбор связанной реализации](symbols-1429.md#sym-1428811)

<a id="sym-1428853"></a>

## FFoliageActor::Spawn

Source/Runtime/Foliage/Private/FoliageActor.h, строка 62 · prototype

```
AActor * FFoliageActor::Spawn(const FFoliageInstance & Instance)
```

[Разбор связанной реализации](symbols-1429.md#sym-1428789)

<a id="sym-1428854"></a>

## FFoliageActor::GetActorsFromSelectedIndices

Source/Runtime/Foliage/Private/FoliageActor.h, строка 63 · prototype

```
TArray<AActor * > FFoliageActor::GetActorsFromSelectedIndices(const TSet<int32> & SelectedIndices) const
```

[Разбор связанной реализации](symbols-1429.md#sym-1428790)

<a id="sym-1428855"></a>

## FFoliageActor::ShouldAttachToBaseComponent

Source/Runtime/Foliage/Private/FoliageActor.h, строка 64 · function

```
bool FFoliageActor::ShouldAttachToBaseComponent() const
```

AST · строки 64–64

```
64 Возвращает bShouldAttachToBaseComponent
```

<a id="sym-1428856"></a>

## FFoliageActor::UpdateInstanceFromActor

Source/Runtime/Foliage/Private/FoliageActor.h, строка 65 · prototype

```
bool FFoliageActor::UpdateInstanceFromActor(int32 Index,FFoliageInfo & FoliageInfo)
```

[Разбор связанной реализации](symbols-1429.md#sym-1428818)

<a id="sym-1428857"></a>

## FFoliageActor::GetInvalidInstances

Source/Runtime/Foliage/Private/FoliageActor.h, строка 66 · prototype

```
void FFoliageActor::GetInvalidInstances(TArray<int32> & InvalidInstances)
```

[Разбор связанной реализации](symbols-1429.md#sym-1428819)

<a id="sym-1428858"></a>

## FFoliageActor::UpdateActorTransforms

Source/Runtime/Foliage/Private/FoliageActor.h, строка 69 · prototype

```
void FFoliageActor::UpdateActorTransforms(const TArray<FFoliageInstance> & Instances)
```

[Разбор связанной реализации](symbols-1429.md#sym-1428806)

<a id="sym-1428859"></a>

## FInteractiveFoliageSceneProxy::GetTypeHash

Source/Runtime/Foliage/Private/FoliageComponent.cpp, строка 24 · function

```
SIZE_T FInteractiveFoliageSceneProxy::GetTypeHash() const
```

AST · строки 24–28

```
26 Объявляет — static size_t UniquePointer;
27 Возвращает reinterpret_cast<size_t>(&UniquePointer)
```

<a id="sym-1428860"></a>

## FInteractiveFoliageSceneProxy::FInteractiveFoliageSceneProxy

Source/Runtime/Foliage/Private/FoliageComponent.cpp, строка 30 · function

```
FInteractiveFoliageSceneProxy::FInteractiveFoliageSceneProxy(UInteractiveFoliageComponent * InComponent)
```

AST · строки 30–34

```
30 Инициализирует — : FStaticMeshSceneProxy(InComponent, false), FoliageImpluseDirection(0,0,0), FoliageNormalizedRotationAxisAndAngle(0,0,1,0)
34 Пустое тело функции.
```

<a id="sym-1428861"></a>

## FInteractiveFoliageSceneProxy::GetFoliageParameters

Source/Runtime/Foliage/Private/FoliageComponent.cpp, строка 37 · function

```
void FInteractiveFoliageSceneProxy::GetFoliageParameters(FVector & OutFoliageImpluseDirection,FVector4 & OutFoliageNormalizedRotationAxisAndAngle) const
```

AST · строки 37–41

```
39 Записывает в OutFoliageImpluseDirection значение FoliageImpluseDirection
40 Записывает в OutFoliageNormalizedRotationAxisAndAngle значение FoliageNormalizedRotationAxisAndAngle
```

<a id="sym-1428862"></a>

## FInteractiveFoliageSceneProxy::UpdateParameters_GameThread

Source/Runtime/Foliage/Private/FoliageComponent.cpp, строка 44 · function

```
void FInteractiveFoliageSceneProxy::UpdateParameters_GameThread(const FVector & NewFoliageImpluseDirection,const FVector4 & NewFoliageNormalizedRotationAxisAndAngle)
```

AST · строки 44–54

```
46 Вызывает checkSlow(IsInGameThread())
47 Объявляет — FInteractiveFoliageSceneProxy* FoliageProxy = this;
48 Вызывает ENQUEUE_RENDER_COMMAND(UpdateFoliageParameters)( [FoliageProxy, NewFoliageImpluseDirection, NewFoliageNormalizedRotationAxisAndAngle](FRHICommandListImmediate& RHICmdList) { FoliageProxy->FoliageImpluseDirection = NewFoliageImpluseDirection; FoliageProxy->FoliageNormalizedRotationAxisAndAngle = NewFoliageNormalizedRotationAxisAndAngle; })
```

<a id="sym-1428863"></a>

## FInteractiveFoliageSceneProxy::UpdateParameters_GameThread::__anon2f332fe30102

Source/Runtime/Foliage/Private/FoliageComponent.cpp, строка 50 · function

```
FInteractiveFoliageSceneProxy::UpdateParameters_GameThread::__anon2f332fe30102(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 50–53

```
49 Захват лямбды — [FoliageProxy, NewFoliageImpluseDirection, NewFoliageNormalizedRotationAxisAndAngle]
51 Записывает в FoliageProxy->FoliageImpluseDirection значение NewFoliageImpluseDirection
52 Записывает в FoliageProxy->FoliageNormalizedRotationAxisAndAngle значение NewFoliageNormalizedRotationAxisAndAngle
```

<a id="sym-1428864"></a>

## UInteractiveFoliageComponent::UInteractiveFoliageComponent

Source/Runtime/Foliage/Private/FoliageComponent.cpp, строка 62 · function

```
UInteractiveFoliageComponent::UInteractiveFoliageComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 62–65

```
63 Инициализирует — : Super(ObjectInitializer)
64 Пустое тело функции.
```

<a id="sym-1428865"></a>

## UInteractiveFoliageComponent::CreateSceneProxy

Source/Runtime/Foliage/Private/FoliageComponent.cpp, строка 67 · function

```
FPrimitiveSceneProxy * UInteractiveFoliageComponent::CreateSceneProxy()
```

AST · строки 67–81

```
70 Если (GetStaticMesh() == NULL || GetStaticMesh()->GetRenderData() == NULL || GetStaticMesh()->GetRenderData()->LODResources.Num() == 0 || GetStaticMesh()->GetRenderData()->LODResources[0].VertexBuffers.StaticMeshVertexBuffer.GetNumVertices() == 0)
75   Возвращает NULL
79 Записывает в FoliageSceneProxy значение new FInteractiveFoliageSceneProxy(this)
80 Возвращает FoliageSceneProxy
```

<a id="sym-1428866"></a>

## UInteractiveFoliageComponent::DestroyRenderState_Concurrent

Source/Runtime/Foliage/Private/FoliageComponent.cpp, строка 83 · function

```
void UInteractiveFoliageComponent::DestroyRenderState_Concurrent()
```

AST · строки 83–87

```
85 Вызывает Super::DestroyRenderState_Concurrent()
86 Записывает в FoliageSceneProxy значение NULL
```

<a id="sym-1428867"></a>

## AInteractiveFoliageActor::TakeDamage

Source/Runtime/Foliage/Private/FoliageComponent.cpp, строка 89 · function

```
float AInteractiveFoliageActor::TakeDamage(float DamageAmount,FDamageEvent const & DamageEvent,AController * EventInstigator,AActor * DamageCauser)
```

AST · строки 89–109

```
91 Объявляет — FHitResult Hit;
92 Объявляет — FVector ImpulseDir;
93 Вызывает DamageEvent.GetBestHitInfo(this, (EventInstigator ? EventInstigator->GetPawn() : NULL), Hit, ImpulseDir)
96 Объявляет — FVector DamageImpulse = ImpulseDir.GetSafeNormal() * DamageAmount * FoliageDamageImpulseScale;
99 Записывает в DamageImpulse.X значение FMath::Clamp<FVector::FReal>(DamageImpulse.X, -MaxDamageImpulse, MaxDamageImpulse)
100 Записывает в DamageImpulse.Y значение FMath::Clamp<FVector::FReal>(DamageImpulse.Y, -MaxDamageImpulse, MaxDamageImpulse)
101 Записывает в DamageImpulse.Z значение FMath::Clamp<FVector::FReal>(DamageImpulse.Z, -MaxDamageImpulse, MaxDamageImpulse)
103 Обновляет FoliageForce операцией += с DamageImpulse
106 Вызывает SetActorTickEnabled(true)
108 Возвращает 0.f
```

<a id="sym-1428868"></a>

## AInteractiveFoliageActor::CapsuleTouched

Source/Runtime/Foliage/Private/FoliageComponent.cpp, строка 111 · function

```
void AInteractiveFoliageActor::CapsuleTouched(UPrimitiveComponent * OverlappedComp,AActor * Other,UPrimitiveComponent * OtherComp,int32 OtherBodyIndex,bool bFromSweep,const FHitResult & SweepResult)
```

AST · строки 111–126

```
113 Если (Other != NULL && OtherComp != NULL)
115   Объявляет — UCapsuleComponent* const TouchingActorCapsule = Cast<UCapsuleComponent>(OtherComp);
116   Если (TouchingActorCapsule && CapsuleComponent)
118     Объявляет — const FVector CenterToTouching = FVector(TouchingActorCapsule->Bounds.Origin.X, TouchingActorCapsule->Bounds.Origin.Y, CapsuleComponent->Bounds.Origin.Z) - CapsuleComponent->Bounds.Origin;
121     Записывает в TouchingActorEntryPosition значение GetRootComponent()->Bounds.Origin + CenterToTouching.GetSafeNormal() * CapsuleComponent->GetScaledCapsuleRadius()
124   Вызывает SetActorTickEnabled(true)
```

<a id="sym-1428869"></a>

## AInteractiveFoliageActor::SetupCollisionCylinder

Source/Runtime/Foliage/Private/FoliageComponent.cpp, строка 128 · function

```
void AInteractiveFoliageActor::SetupCollisionCylinder()
```

AST · строки 128–143

```
130 Если (GetStaticMeshComponent()->GetStaticMesh())
132   Объявляет — const FBoxSphereBounds MeshBounds = GetStaticMeshComponent()->GetStaticMesh()->GetBounds();
133   Объявляет — const FVector Scale3D = GetStaticMeshComponent()->GetRelativeScale3D();
136   Вызывает CapsuleComponent->SetCapsuleSize(static_cast<float>(MeshBounds.SphereRadius * .7f * FMath::Max(Scale3D.X, Scale3D.Y)), static_cast<float>(MeshBounds.BoxExtent.Z * Scale3D.Z))
140   Вызывает CapsuleComponent->OnComponentBeginOverlap.RemoveDynamic(this, &AInteractiveFoliageActor::CapsuleTouched)
141   Вызывает CapsuleComponent->OnComponentBeginOverlap.AddDynamic(this, &AInteractiveFoliageActor::CapsuleTouched)
```

<a id="sym-1428870"></a>

## AInteractiveFoliageActor::Tick

Source/Runtime/Foliage/Private/FoliageComponent.cpp, строка 145 · function

```
void AInteractiveFoliageActor::Tick(float DeltaSeconds)
```

AST · строки 145–239

```
147 Объявляет — UInteractiveFoliageComponent* const FoliageComponent = CastChecked<UInteractiveFoliageComponent>(GetStaticMeshComponent());
150 Если (FoliageComponent->IsRegistered() && FoliageComponent->FoliageSceneProxy)
152   Объявляет — TSet<AActor*> Touching;
153   Вызывает GetOverlappingActors(Touching)
155   Перебор — for (AActor* TouchingActor : Touching)
157     Если (TouchingActor != NULL && TouchingActor->GetRootComponent() != NULL)
159       Объявляет — const FVector TouchingActorPosition(TouchingActor->GetRootComponent()->Bounds.Origin.X, TouchingActor->GetRootComponent()->Bounds.Origin.Y, GetRootComponent()->Bounds.Origin.Z);
163       Объявляет — UCapsuleComponent* TouchingActorCapsule = Cast<UCapsuleComponent>(TouchingActor->GetRootComponent());
164       Если (TouchingActorCapsule && CapsuleComponent)
166         Объявляет — FVector TouchingToCenter = GetRootComponent()->Bounds.Origin - TouchingActorPosition;
168         Записывает в TouchingToCenter.Z значение 0
170         Объявляет — const FVector OppositeTouchingEntryPosition = GetRootComponent()->Bounds.Origin + GetRootComponent()->Bounds.Origin - TouchingActorEntryPosition;
175         Объявляет — const FVector ProjectedTouchingActorPosition = (TouchingActorPosition - OppositeTouchingEntryPosition).ProjectOnTo(TouchingActorEntryPosition - OppositeTouchingEntryPosition) + OppositeTouchingEntryPosition;
177         Объявляет — const FVector TouchingActorFurthestPosition = ProjectedTouchingActorPosition + (TouchingActorEntryPosition - OppositeTouchingEntryPosition).GetSafeNormal() * TouchingActorCapsule->GetScaledCapsuleRadius();
179         Объявляет — const FVector ImpulseDirection = - (OppositeTouchingEntryPosition - TouchingActorFurthestPosition - (OppositeTouchingEntryPosition - TouchingActorFurthestPosition).GetSafeNormal() * 2.0f * (TouchingActorCapsule->GetScaledCapsuleRadius() + CapsuleComponent->GetScaledCapsuleRadius()));
186         Объявляет — FVector Impulse = ImpulseDirection * FoliageTouchImpulseScale;
187         Записывает в Impulse.X значение FMath::Clamp<FVector::FReal>(Impulse.X, -MaxTouchImpulse, MaxTouchImpulse)
188         Записывает в Impulse.Y значение FMath::Clamp<FVector::FReal>(Impulse.Y, -MaxTouchImpulse, MaxTouchImpulse)
189         Записывает в Impulse.Z значение FMath::Clamp<FVector::FReal>(Impulse.Z, -MaxTouchImpulse, MaxTouchImpulse)
190         Обновляет FoliageForce операцией += с Impulse
196   Обновляет FoliageForce операцией += с -FoliageStiffness * FoliagePosition
199   Обновляет FoliageForce операцией += с -FoliageStiffnessQuadratic * FoliagePosition.SizeSquared() * FoliagePosition.GetSafeNormal()
201   Обновляет FoliageForce операцией += с -FoliageDamping * FoliageVelocity
203   Записывает в FoliageForce.X значение FMath::Clamp<FVector::FReal>(FoliageForce.X, -MaxForce, MaxForce)
204   Записывает в FoliageForce.Y значение FMath::Clamp<FVector::FReal>(FoliageForce.Y, -MaxForce, MaxForce)
205   Записывает в FoliageForce.Z значение FMath::Clamp<FVector::FReal>(FoliageForce.Z, -MaxForce, MaxForce)
207   Обновляет FoliageVelocity операцией += с FoliageForce * DeltaSeconds
208   Записывает в FoliageForce значение FVector::ZeroVector
210   Объявляет — const float MaxVelocity = 1000.0f;
211   Записывает в FoliageVelocity.X значение FMath::Clamp<FVector::FReal>(FoliageVelocity.X, -MaxVelocity, MaxVelocity)
212   Записывает в FoliageVelocity.Y значение FMath::Clamp<FVector::FReal>(FoliageVelocity.Y, -MaxVelocity, MaxVelocity)
213   Записывает в FoliageVelocity.Z значение FMath::Clamp<FVector::FReal>(FoliageVelocity.Z, -MaxVelocity, MaxVelocity)
215   Обновляет FoliagePosition операцией += с FoliageVelocity * DeltaSeconds
220   Объявляет — const float IntersectionHeight = 100.0f;
222   Объявляет — const FVector::FReal RotationAngle = -FMath::Asin(FoliagePosition.Size() / IntersectionHeight);
224   Объявляет — const FVector NormalizedRotationAxis = FoliagePosition.SizeSquared() > KINDA_SMALL_NUMBER ? (FoliagePosition ^ FVector(0,0,1)).GetSafeNormal() : FVector(0,0,1);
229   Вызывает FoliageComponent->FoliageSceneProxy->UpdateParameters_GameThread(FoliagePosition, FVector4(NormalizedRotationAxis, RotationAngle))
231   Если (FoliagePosition.SizeSquared() < FMath::Square(KINDA_SMALL_NUMBER * 10.0f) && FoliageVelocity.SizeSquared() < FMath::Square(KINDA_SMALL_NUMBER * 10.0f))
235     Вызывает SetActorTickEnabled(false)
238 Вызывает Super::Tick(DeltaSeconds)
```

<a id="sym-1428871"></a>

## AInteractiveFoliageActor::PostActorCreated

Source/Runtime/Foliage/Private/FoliageComponent.cpp, строка 241 · function

```
void AInteractiveFoliageActor::PostActorCreated()
```

AST · строки 241–245

```
243 Вызывает Super::PostActorCreated()
244 Вызывает SetupCollisionCylinder()
```

<a id="sym-1428872"></a>

## AInteractiveFoliageActor::PostLoad

Source/Runtime/Foliage/Private/FoliageComponent.cpp, строка 247 · function

```
void AInteractiveFoliageActor::PostLoad()
```

AST · строки 247–251

```
249 Вызывает Super::PostLoad()
250 Вызывает SetupCollisionCylinder()
```

<a id="sym-1428873"></a>

## FFoliageISMActor::~FFoliageISMActor

Source/Runtime/Foliage/Private/FoliageISMActor.cpp, строка 18 · function

```
FFoliageISMActor::~FFoliageISMActor()
```

AST · строки 18–23

```
20 Ветка препроцессора — #if WITH_EDITOR
21   Вызывает UnregisterDelegates()
```

<a id="sym-1428874"></a>

## FFoliageISMActor::Serialize

Source/Runtime/Foliage/Private/FoliageISMActor.cpp, строка 25 · function

```
void FFoliageISMActor::Serialize(FArchive & Ar)
```

AST · строки 25–33

```
27 Ветка препроцессора — #if WITH_EDITORONLY_DATA
28   Операция — Ar << Guid
29   Вызывает ClientHandle.Serialize(Ar)
30   Операция — Ar << ISMDefinition
31   Операция — Ar << ActorClass
```

<a id="sym-1428875"></a>

## FFoliageISMActor::PostSerialize

Source/Runtime/Foliage/Private/FoliageISMActor.cpp, строка 35 · function

```
void FFoliageISMActor::PostSerialize(FArchive & Ar)
```

AST · строки 35–44

```
37 Вызывает FFoliageImpl::PostSerialize(Ar)
38 Ветка препроцессора — #if WITH_EDITOR
39   Если (GIsEditor && IsInitialized() && Ar.IsLoading())
41     Вызывает GetIFA()->RegisterClientInstanceManager(ClientHandle, this)
```

<a id="sym-1428876"></a>

## FFoliageISMActor::PostLoad

Source/Runtime/Foliage/Private/FoliageISMActor.cpp, строка 46 · function

```
void FFoliageISMActor::PostLoad()
```

AST · строки 46–55

```
48 Вызывает FFoliageImpl::PostLoad()
49 Ветка препроцессора — #if WITH_EDITOR
50   Если (GIsEditor && IsInitialized())
52     Вызывает RegisterDelegates()
```

<a id="sym-1428877"></a>

## FFoliageISMActor::AddReferencedObjects

Source/Runtime/Foliage/Private/FoliageISMActor.cpp, строка 58 · function

```
void FFoliageISMActor::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

Передаёт управление Collector.AddReferencedObject с аргументами ActorClass, InThis. Сам вызов записан как отдельная инструкция.

AST · строки 58–61

```
60 Вызывает Collector.AddReferencedObject(ActorClass, InThis)
```

<a id="sym-1428878"></a>

## FFoliageISMActor::IsInitialized

Source/Runtime/Foliage/Private/FoliageISMActor.cpp, строка 63 · function

```
bool FFoliageISMActor::IsInitialized() const
```

Возвращает результат ClientHandle.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 63–66

```
65 Возвращает ClientHandle.IsValid()
```

<a id="sym-1428879"></a>

## InitDescriptorFromFoliageType

Source/Runtime/Foliage/Private/FoliageISMActor.cpp, строка 68 · function

```
void InitDescriptorFromFoliageType(FISMComponentDescriptor & Descriptor,const UFoliageType * FoliageType)
```

AST · строки 68–103

```
70 Объявляет — const UFoliageType_Actor* FoliageTypeActor = Cast<UFoliageType_Actor>(FoliageType);
71 Записывает в Descriptor.ComponentClass значение FoliageTypeActor->StaticMeshOnlyComponentClass != nullptr ? FoliageTypeActor->StaticMeshOnlyComponentClass.Get() : UFoliageInstancedStaticMeshComponent::StaticClass()
73 Записывает в Descriptor.Mobility значение FoliageType->Mobility
74 Записывает в Descriptor.InstanceStartCullDistance значение FoliageType->CullDistance.Min
75 Записывает в Descriptor.InstanceEndCullDistance значение FoliageType->CullDistance.Max
76 Записывает в Descriptor.bCastShadow значение FoliageType->CastShadow
77 Записывает в Descriptor.bCastDynamicShadow значение FoliageType->bCastDynamicShadow
78 Записывает в Descriptor.bCastStaticShadow значение FoliageType->bCastStaticShadow
79 Записывает в Descriptor.bCastContactShadow значение FoliageType->bCastContactShadow
80 Записывает в Descriptor.RuntimeVirtualTextures значение FoliageType->RuntimeVirtualTextures
81 Записывает в Descriptor.VirtualTextureRenderPassType значение FoliageType->VirtualTextureRenderPassType
82 Записывает в Descriptor.VirtualTextureCullMips значение FoliageType->VirtualTextureCullMips
83 Записывает в Descriptor.TranslucencySortPriority значение FoliageType->TranslucencySortPriority
84 Записывает в Descriptor.bAffectDynamicIndirectLighting значение FoliageType->bAffectDynamicIndirectLighting
85 Записывает в Descriptor.bAffectDistanceFieldLighting значение FoliageType->bAffectDistanceFieldLighting
86 Записывает в Descriptor.bCastShadowAsTwoSided значение FoliageType->bCastShadowAsTwoSided
87 Записывает в Descriptor.bReceivesDecals значение FoliageType->bReceivesDecals
88 Записывает в Descriptor.bOverrideLightMapRes значение FoliageType->bOverrideLightMapRes
89 Записывает в Descriptor.OverriddenLightMapRes значение FoliageType->OverriddenLightMapRes
90 Записывает в Descriptor.LightmapType значение FoliageType->LightmapType
91 Записывает в Descriptor.bUseAsOccluder значение FoliageType->bUseAsOccluder
92 Записывает в Descriptor.bEnableDensityScaling значение FoliageType->bEnableDensityScaling
93 Записывает в Descriptor.LightingChannels значение FoliageType->LightingChannels
94 Записывает в Descriptor.bRenderCustomDepth значение FoliageType->bRenderCustomDepth
95 Записывает в Descriptor.CustomDepthStencilWriteMask значение FoliageType->CustomDepthStencilWriteMask
96 Записывает в Descriptor.CustomDepthStencilValue значение FoliageType->CustomDepthStencilValue
97 Записывает в Descriptor.bIncludeInHLOD значение FoliageType->bIncludeInHLOD
98 Вызывает Descriptor.BodyInstance.CopyBodyInstancePropertiesFrom(&FoliageType->BodyInstance)
100 Записывает в Descriptor.bHasCustomNavigableGeometry значение FoliageType->CustomNavigableGeometry
101 Записывает в Descriptor.bEnableDiscardOnLoad значение FoliageType->bEnableDiscardOnLoad
102 Записывает в Descriptor.ShadowCacheInvalidationBehavior значение FoliageType->ShadowCacheInvalidationBehavior
```

<a id="sym-1428880"></a>

## FFoliageISMActor::Initialize

Source/Runtime/Foliage/Private/FoliageISMActor.cpp, строка 105 · function

```
void FFoliageISMActor::Initialize(const UFoliageType * FoliageType)
```

AST · строки 105–161

```
107 Вызывает check(!IsInitialized())
109 Объявляет — AInstancedFoliageActor* IFA = GetIFA();
111 Объявляет — const UFoliageType_Actor* FoliageTypeActor = Cast<const UFoliageType_Actor>(FoliageType);
112 Записывает в ActorClass значение FoliageTypeActor->ActorClass ? FoliageTypeActor->ActorClass.Get() : AActor::StaticClass()
114 Объявляет — FActorSpawnParameters SpawnParams;
115 Записывает в SpawnParams.bCreateActorPackage значение false
116 Записывает в SpawnParams.bNoFail значение true
117 Записывает в SpawnParams.bHideFromSceneOutliner значение true
118 Записывает в SpawnParams.bTemporaryEditorActor значение true
119 Обновляет SpawnParams.ObjectFlags операцией &= с ~RF_Transactional
120 Обновляет SpawnParams.ObjectFlags операцией |= с RF_Transient
121 Объявляет — AActor* SpawnedActor = IFA->GetWorld()->SpawnActor<AActor>(ActorClass, SpawnParams);
122 Объявляет — FTransform ActorTransform = SpawnedActor->GetActorTransform();
123 Объявляет — TArray<UStaticMeshComponent*> StaticMeshComponents;
124 Вызывает SpawnedActor->GetComponents(StaticMeshComponents)
126 Записывает в ClientHandle значение IFA->RegisterClient(Guid)
127 Вызывает IFA->RegisterClientInstanceManager(ClientHandle, this)
129 Перебор — for (UStaticMeshComponent* StaticMeshComponent : StaticMeshComponents)
131   Объявляет — FISMComponentDescriptor Descriptor;
133   Вызывает Descriptor.InitFrom(StaticMeshComponent, /*bInitBodyInstance*/ false)
134   Вызывает InitDescriptorFromFoliageType(Descriptor, FoliageTypeActor)
135   Вызывает Descriptor.ComputeHash()
137   Объявляет — int32 DescriptorIndex = IFA->RegisterISMComponentDescriptor(Descriptor);
138   Объявляет — TArray<FTransform>& Transforms = ISMDefinition.FindOrAdd(DescriptorIndex);
139   Если (UInstancedStaticMeshComponent* ISMComponent = Cast<UInstancedStaticMeshComponent>(StaticMeshComponent))
141     Цикл — for (int32 InstanceIndex = 0; InstanceIndex < ISMComponent->GetInstanceCount(); ++InstanceIndex)
143       Объявляет — FTransform InstanceTransform;
144       Если (ensure(ISMComponent->GetInstanceTransform(InstanceIndex, InstanceTransform, /*bWorldSpace=*/ true)))
146         Объявляет — FTransform LocalTransform = InstanceTransform.GetRelativeTransform(ActorTransform);
147         Вызывает Transforms.Add(LocalTransform)
151   Иначе
153     Объявляет — FTransform LocalTransform = StaticMeshComponent->GetComponentTransform().GetRelativeTransform(ActorTransform);
154     Вызывает Transforms.Add(LocalTransform)
158 Вызывает IFA->GetWorld()->DestroyActor(SpawnedActor)
160 Вызывает RegisterDelegates()
```

<a id="sym-1428881"></a>

## FFoliageISMActor::Uninitialize

Source/Runtime/Foliage/Private/FoliageISMActor.cpp, строка 163 · function

```
void FFoliageISMActor::Uninitialize()
```

AST · строки 163–169

```
165 Вызывает check(IsInitialized())
166 Вызывает UnregisterDelegates()
167 Вызывает GetIFA()->UnregisterClient(ClientHandle)
168 Вызывает ISMDefinition.Empty()
```

<a id="sym-1428882"></a>

## FFoliageISMActor::RegisterDelegates

Source/Runtime/Foliage/Private/FoliageISMActor.cpp, строка 171 · function

```
void FFoliageISMActor::RegisterDelegates()
```

AST · строки 171–180

```
173 Если (ActorClass)
175   Если (UBlueprint* Blueprint = Cast<UBlueprint>(ActorClass->ClassGeneratedBy))
177     Вызывает Blueprint->OnCompiled().AddRaw(this, &FFoliageISMActor::OnBlueprintChanged)
```

<a id="sym-1428883"></a>

## FFoliageISMActor::UnregisterDelegates

Source/Runtime/Foliage/Private/FoliageISMActor.cpp, строка 182 · function

```
void FFoliageISMActor::UnregisterDelegates()
```

AST · строки 182–191

```
184 Если (ActorClass)
186   Если (UBlueprint* Blueprint = Cast<UBlueprint>(ActorClass->ClassGeneratedBy))
188     Вызывает Blueprint->OnCompiled().RemoveAll(this)
```

<a id="sym-1428884"></a>

## FFoliageISMActor::OnBlueprintChanged

Source/Runtime/Foliage/Private/FoliageISMActor.cpp, строка 193 · function

```
void FFoliageISMActor::OnBlueprintChanged(UBlueprint * InBlueprint)
```

AST · строки 193–204

```
195 Объявляет — const UFoliageType_Actor* FoliageTypeActor = Cast<UFoliageType_Actor>(GetIFA()->GetFoliageTypeForInfo(Info));
196 Если (FoliageTypeActor)
198   Вызывает Reapply(FoliageTypeActor)
200 Иначе
200   Если (IsInitialized())
202     Вызывает Uninitialize()
```

<a id="sym-1428885"></a>

## FFoliageISMActor::Reapply

Source/Runtime/Foliage/Private/FoliageISMActor.cpp, строка 206 · function

```
void FFoliageISMActor::Reapply(const UFoliageType * FoliageType)
```

AST · строки 206–235

```
208 Если (IsInitialized())
215   Объявляет — TMap<FSMInstanceId, FSMInstanceId> ReplacementSMInstanceIds;
216   Вызывает GetIFA()->ForEachClientSMInstance(ClientHandle, [&ReplacementSMInstanceIds](FSMInstanceId OldSMInstanceId) { ReplacementSMInstanceIds.Add(OldSMInstanceId, FSMInstanceId()); return true; })
221   Вызывает UEngineElementsLibrary::ReplaceEditorSMInstanceElementHandles(ReplacementSMInstanceIds)
224   Вызывает Uninitialize()
226 Вызывает Initialize(FoliageType)
227 Вызывает check(IsInitialized())
229 Вызывает BeginUpdate()
230 Перебор — for (const FFoliageInstance& Instance : Info->Instances)
232   Вызывает AddInstance(Instance)
234 Вызывает EndUpdate()
```

<a id="sym-1428886"></a>

## FFoliageISMActor::Reapply::__anoncca4f1d20102

Source/Runtime/Foliage/Private/FoliageISMActor.cpp, строка 217 · function

```
FFoliageISMActor::Reapply::__anoncca4f1d20102(FSMInstanceId OldSMInstanceId)
```

Лямбда AST · строки 217–220

```
216 Захват лямбды — [&ReplacementSMInstanceIds]
218 Вызывает ReplacementSMInstanceIds.Add(OldSMInstanceId, FSMInstanceId())
219 Возвращает true
```

<a id="sym-1428887"></a>

## FFoliageISMActor::GetInstanceCount

Source/Runtime/Foliage/Private/FoliageISMActor.cpp, строка 237 · function

```
int32 FFoliageISMActor::GetInstanceCount() const
```

Возвращает результат Info->Instances.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 237–240

```
239 Возвращает Info->Instances.Num()
```

<a id="sym-1428888"></a>

## FFoliageISMActor::PreAddInstances

Source/Runtime/Foliage/Private/FoliageISMActor.cpp, строка 242 · function

```
void FFoliageISMActor::PreAddInstances(const UFoliageType * FoliageType,int32 AddedInstanceCount)
```

AST · строки 242–251

```
244 Если (!IsInitialized())
246   Вызывает Initialize(FoliageType)
247   Вызывает check(IsInitialized())
250 Вызывает GetIFA()->ReserveISMInstances(ClientHandle, AddedInstanceCount, ISMDefinition)
```

<a id="sym-1428889"></a>

## FFoliageISMActor::AddInstance

Source/Runtime/Foliage/Private/FoliageISMActor.cpp, строка 253 · function

```
void FFoliageISMActor::AddInstance(const FFoliageInstance & NewInstance)
```

AST · строки 253–256

```
255 Вызывает GetIFA()->AddISMInstance(ClientHandle, NewInstance.GetInstanceWorldTransform(), ISMDefinition)
```

<a id="sym-1428890"></a>

## FFoliageISMActor::RemoveInstance

Source/Runtime/Foliage/Private/FoliageISMActor.cpp, строка 258 · function

```
void FFoliageISMActor::RemoveInstance(int32 InstanceIndex)
```

AST · строки 258–267

```
260 Объявляет — bool bOutIsEmpty = false;
261 Вызывает GetIFA()->RemoveISMInstance(ClientHandle, InstanceIndex, &bOutIsEmpty)
263 Если (bOutIsEmpty)
265   Вызывает Uninitialize()
```

<a id="sym-1428891"></a>

## FFoliageISMActor::BeginUpdate

Source/Runtime/Foliage/Private/FoliageISMActor.cpp, строка 269 · function

```
void FFoliageISMActor::BeginUpdate()
```

AST · строки 269–272

```
271 Вызывает GetIFA()->BeginUpdate()
```

<a id="sym-1428892"></a>

## FFoliageISMActor::EndUpdate

Source/Runtime/Foliage/Private/FoliageISMActor.cpp, строка 274 · function

```
void FFoliageISMActor::EndUpdate()
```

AST · строки 274–277

```
276 Вызывает GetIFA()->EndUpdate()
```

<a id="sym-1428893"></a>

## FFoliageISMActor::SetInstanceWorldTransform

Source/Runtime/Foliage/Private/FoliageISMActor.cpp, строка 279 · function

```
void FFoliageISMActor::SetInstanceWorldTransform(int32 InstanceIndex,const FTransform & Transform,bool bTeleport)
```

AST · строки 279–282

```
281 Вызывает GetIFA()->SetISMInstanceTransform(ClientHandle, InstanceIndex, Transform, bTeleport, ISMDefinition)
```

<a id="sym-1428894"></a>

## FFoliageISMActor::GetInstanceWorldTransform

Source/Runtime/Foliage/Private/FoliageISMActor.cpp, строка 284 · function

```
FTransform FFoliageISMActor::GetInstanceWorldTransform(int32 InstanceIndex) const
```

AST · строки 284–287

```
286 Возвращает Info->Instances[InstanceIndex].GetInstanceWorldTransform()
```

<a id="sym-1428895"></a>

## FFoliageISMActor::IsOwnedComponent

Source/Runtime/Foliage/Private/FoliageISMActor.cpp, строка 289 · function

```
bool FFoliageISMActor::IsOwnedComponent(const UPrimitiveComponent * Component) const
```

AST · строки 289–292

```
291 Возвращает GetIFA()->IsISMComponent(Component)
```

<a id="sym-1428896"></a>

## FFoliageISMActor::Refresh

Source/Runtime/Foliage/Private/FoliageISMActor.cpp, строка 294 · function

```
void FFoliageISMActor::Refresh(bool bAsync,bool bForce)
```

AST · строки 294–297

```
296 Вызывает GetIFA()->UpdateHISMTrees(bAsync, bForce)
```

<a id="sym-1428897"></a>

## FFoliageISMActor::OnHiddenEditorViewMaskChanged

Source/Runtime/Foliage/Private/FoliageISMActor.cpp, строка 299 · function

```
void FFoliageISMActor::OnHiddenEditorViewMaskChanged(uint64 InHiddenEditorViews)
```

AST · строки 299–316

```
301 Если (!IsInitialized())
303   Завершает вызов без значения
307 Вызывает GetIFA()->ForEachClientComponent(ClientHandle, [InHiddenEditorViews](UInstancedStaticMeshComponent* Component) { if (UFoliageInstancedStaticMeshComponent* FoliageComponent = Cast<UFoliageInstancedStaticMeshComponent>(Component)) { FoliageComponent->FoliageHiddenEditorViews = InHiddenEditorViews; FoliageComponent->MarkRenderStateDirty(); } return true; })
```

<a id="sym-1428898"></a>

## FFoliageISMActor::OnHiddenEditorViewMaskChanged::__anoncca4f1d20202

Source/Runtime/Foliage/Private/FoliageISMActor.cpp, строка 308 · function

```
FFoliageISMActor::OnHiddenEditorViewMaskChanged::__anoncca4f1d20202(UInstancedStaticMeshComponent* Component)
```

Лямбда AST · строки 308–315

```
307 Захват лямбды — [InHiddenEditorViews]
309 Если (UFoliageInstancedStaticMeshComponent* FoliageComponent = Cast<UFoliageInstancedStaticMeshComponent>(Component))
311   Записывает в FoliageComponent->FoliageHiddenEditorViews значение InHiddenEditorViews
312   Вызывает FoliageComponent->MarkRenderStateDirty()
314 Возвращает true
```

<a id="sym-1428899"></a>

## FFoliageISMActor::PreEditUndo

Source/Runtime/Foliage/Private/FoliageISMActor.cpp, строка 318 · function

```
void FFoliageISMActor::PreEditUndo(UFoliageType * FoliageType)
```

AST · строки 318–322

```
320 Вызывает FFoliageImpl::PreEditUndo(FoliageType)
321 Вызывает UnregisterDelegates()
```

<a id="sym-1428900"></a>

## FFoliageISMActor::PostEditUndo

Source/Runtime/Foliage/Private/FoliageISMActor.cpp, строка 324 · function

```
void FFoliageISMActor::PostEditUndo(FFoliageInfo * InInfo,UFoliageType * FoliageType)
```

AST · строки 324–328

```
326 Вызывает FFoliageImpl::PostEditUndo(InInfo, FoliageType)
327 Вызывает RegisterDelegates()
```

<a id="sym-1428901"></a>

## FFoliageISMActor::NotifyFoliageTypeWillChange

Source/Runtime/Foliage/Private/FoliageISMActor.cpp, строка 330 · function

```
void FFoliageISMActor::NotifyFoliageTypeWillChange(UFoliageType * FoliageType)
```

Передаёт управление UnregisterDelegates без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 330–333

```
332 Вызывает UnregisterDelegates()
```

<a id="sym-1428902"></a>

## FFoliageISMActor::NotifyFoliageTypeChanged

Source/Runtime/Foliage/Private/FoliageISMActor.cpp, строка 335 · function

```
bool FFoliageISMActor::NotifyFoliageTypeChanged(UFoliageType * FoliageType,bool bSourceChanged)
```

AST · строки 335–382

```
337 Если (!IsInitialized())
339   Возвращает false
342 Если (UFoliageType_Actor* InFoliageTypeActor = Cast<UFoliageType_Actor>(FoliageType))
344   Если (!InFoliageTypeActor->bStaticMeshOnly)
347     Возвращает true
351 Объявляет — AInstancedFoliageActor* IFA = GetIFA();
354 Если (!bSourceChanged)
356   Перебор — for (const auto& Pair : ISMDefinition)
358     Объявляет — const FISMComponentDescriptor& RegisteredDescriptor = IFA->GetISMComponentDescriptor(Pair.Key);
359     Объявляет — FISMComponentDescriptor NewDescriptor(RegisteredDescriptor);
360     Вызывает InitDescriptorFromFoliageType(NewDescriptor, FoliageType)
361     Вызывает NewDescriptor.ComputeHash()
363     Если (RegisteredDescriptor != NewDescriptor)
365       Записывает в bSourceChanged значение true
366       Выходит из ближайшего цикла или switch — break;
371 Если (bSourceChanged)
373   Вызывает Reapply(FoliageType)
374   Вызывает ApplySelection(true, Info->SelectedIndices)
376 Иначе
378   Вызывает RegisterDelegates()
381 Возвращает false
```

<a id="sym-1428903"></a>

## FFoliageISMActor::SelectAllInstances

Source/Runtime/Foliage/Private/FoliageISMActor.cpp, строка 384 · function

```
void FFoliageISMActor::SelectAllInstances(bool bSelect)
```

AST · строки 384–393

```
386 Объявляет — TSet<int32> Indices;
387 Вызывает Indices.Reserve(Info->Instances.Num())
388 Цикл — for (int32 i = 0; i < Info->Instances.Num(); ++i)
390   Вызывает Indices.Add(i)
392 Вызывает SelectInstances(bSelect, Indices)
```

<a id="sym-1428904"></a>

## FFoliageISMActor::SelectInstance

Source/Runtime/Foliage/Private/FoliageISMActor.cpp, строка 395 · function

```
void FFoliageISMActor::SelectInstance(bool bSelect,int32 Index)
```

Передаёт управление SelectInstances с аргументами bSelect, { Index }. Сам вызов записан как отдельная инструкция.

AST · строки 395–398

```
397 Вызывает SelectInstances(bSelect, { Index })
```

<a id="sym-1428905"></a>

## FFoliageISMActor::SelectInstances

Source/Runtime/Foliage/Private/FoliageISMActor.cpp, строка 400 · function

```
void FFoliageISMActor::SelectInstances(bool bSelect,const TSet<int32> & SelectedIndices)
```

AST · строки 400–403

```
402 Вызывает GetIFA()->SelectISMInstances(ClientHandle, bSelect, SelectedIndices)
```

<a id="sym-1428906"></a>

## FFoliageISMActor::GetInstanceIndexFrom

Source/Runtime/Foliage/Private/FoliageISMActor.cpp, строка 405 · function

```
int32 FFoliageISMActor::GetInstanceIndexFrom(const UPrimitiveComponent * PrimitiveComponent,int32 ComponentIndex) const
```

AST · строки 405–415

```
407 Если (IsInitialized() && ComponentIndex != INDEX_NONE)
409   Если (const UInstancedStaticMeshComponent* ISMComponent = Cast<UInstancedStaticMeshComponent>(PrimitiveComponent))
411     Возвращает GetIFA()->GetISMInstanceIndex(ClientHandle, ISMComponent, ComponentIndex)
414 Возвращает INDEX_NONE
```

<a id="sym-1428907"></a>

## FFoliageISMActor::GetSelectionBoundingBox

Source/Runtime/Foliage/Private/FoliageISMActor.cpp, строка 417 · function

```
FBox FFoliageISMActor::GetSelectionBoundingBox(const TSet<int32> & SelectedIndices) const
```

AST · строки 417–420

```
419 Возвращает GetIFA()->GetISMInstanceBounds(ClientHandle, SelectedIndices)
```

<a id="sym-1428908"></a>

## FFoliageISMActor::ApplySelection

Source/Runtime/Foliage/Private/FoliageISMActor.cpp, строка 421 · function

```
void FFoliageISMActor::ApplySelection(bool bApply,const TSet<int32> & SelectedIndices)
```

AST · строки 421–434

```
424 Если (!IsInitialized())
426   Завершает вызов без значения
429 Вызывает SelectAllInstances(false)
430 Если (bApply)
432   Вызывает SelectInstances(true, SelectedIndices)
```

<a id="sym-1428909"></a>

## FFoliageISMActor::ClearSelection

Source/Runtime/Foliage/Private/FoliageISMActor.cpp, строка 436 · function

```
void FFoliageISMActor::ClearSelection(const TSet<int32> & SelectedIndices)
```

Передаёт управление SelectAllInstances с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 436–439

```
438 Вызывает SelectAllInstances(false)
```

<a id="sym-1428910"></a>

## FFoliageISMActor::ForEachSMInstance

Source/Runtime/Foliage/Private/FoliageISMActor.cpp, строка 441 · function

```
void FFoliageISMActor::ForEachSMInstance(TFunctionRef<bool (FSMInstanceId)> Callback) const
```

AST · строки 441–447

```
443 Если (ClientHandle)
445   Вызывает GetIFA()->ForEachClientSMInstance(ClientHandle, Callback)
```

<a id="sym-1428911"></a>

## FFoliageISMActor::ForEachSMInstance

Source/Runtime/Foliage/Private/FoliageISMActor.cpp, строка 449 · function

```
void FFoliageISMActor::ForEachSMInstance(int32 InstanceIndex,TFunctionRef<bool (FSMInstanceId)> Callback) const
```

AST · строки 449–455

```
451 Если (ClientHandle)
453   Вызывает GetIFA()->ForEachClientSMInstance(ClientHandle, InstanceIndex, Callback)
```

<a id="sym-1428912"></a>

## FFoliageISMActor::GetISMPartitionInstanceDisplayName

Source/Runtime/Foliage/Private/FoliageISMActor.cpp, строка 459 · function

```
FText FFoliageISMActor::GetISMPartitionInstanceDisplayName(const FISMClientInstanceId & InstanceId) const
```

AST · строки 459–468

```
461 Ветка препроцессора — #if WITH_EDITOR
462   Объявляет — const FFoliageInstanceId FoliageInstanceId = ISMClientInstanceIdToFoliageInstanceId(InstanceId);
463   Объявляет — const FText OwnerDisplayName = FText::FromString(ActorClass ? ActorClass->GetName() : GetIFA()->GetName());
464   Возвращает FText::Format(NSLOCTEXT("FoliageISMActor", "DisplayNameFmt", "{0} - Instance {1}"), OwnerDisplayName, FoliageInstanceId.Index)
465   Ветка препроцессора — #else
466     Возвращает FText()
```

<a id="sym-1428913"></a>

## FFoliageISMActor::GetISMPartitionInstanceTooltip

Source/Runtime/Foliage/Private/FoliageISMActor.cpp, строка 470 · function

```
FText FFoliageISMActor::GetISMPartitionInstanceTooltip(const FISMClientInstanceId & InstanceId) const
```

AST · строки 470–479

```
472 Ветка препроцессора — #if WITH_EDITOR
473   Объявляет — const FFoliageInstanceId FoliageInstanceId = ISMClientInstanceIdToFoliageInstanceId(InstanceId);
474   Объявляет — const FText OwnerDisplayPath = FText::FromString(GetIFA()->GetPathName(GetIFA()->GetWorld()));
475   Возвращает FText::Format(NSLOCTEXT("FoliageISMActor", "TooltipFmt", "Instance {0} on {1}"), FoliageInstanceId.Index, OwnerDisplayPath)
476   Ветка препроцессора — #else
477     Возвращает FText()
```

<a id="sym-1428914"></a>

## FFoliageISMActor::CanEditISMPartitionInstance

Source/Runtime/Foliage/Private/FoliageISMActor.cpp, строка 481 · function

```
bool FFoliageISMActor::CanEditISMPartitionInstance(const FISMClientInstanceId & InstanceId) const
```

AST · строки 481–489

```
483 Ветка препроцессора — #if WITH_EDITOR
484   Объявляет — const FFoliageInstanceId FoliageInstanceId = ISMClientInstanceIdToFoliageInstanceId(InstanceId);
485   Возвращает GetIFA()->CanEditFoliageInstance(FoliageInstanceId)
486   Ветка препроцессора — #else
487     Возвращает false
```

<a id="sym-1428915"></a>

## FFoliageISMActor::CanMoveISMPartitionInstance

Source/Runtime/Foliage/Private/FoliageISMActor.cpp, строка 491 · function

```
bool FFoliageISMActor::CanMoveISMPartitionInstance(const FISMClientInstanceId & InstanceId,const ETypedElementWorldType InWorldType) const
```

AST · строки 491–499

```
493 Ветка препроцессора — #if WITH_EDITOR
494   Объявляет — const FFoliageInstanceId FoliageInstanceId = ISMClientInstanceIdToFoliageInstanceId(InstanceId);
495   Возвращает GetIFA()->CanMoveFoliageInstance(FoliageInstanceId, InWorldType)
496   Ветка препроцессора — #else
497     Возвращает false
```

<a id="sym-1428916"></a>

## FFoliageISMActor::GetISMPartitionInstanceTransform

Source/Runtime/Foliage/Private/FoliageISMActor.cpp, строка 501 · function

```
bool FFoliageISMActor::GetISMPartitionInstanceTransform(const FISMClientInstanceId & InstanceId,FTransform & OutInstanceTransform,bool bWorldSpace) const
```

AST · строки 501–509

```
503 Ветка препроцессора — #if WITH_EDITOR
504   Объявляет — const FFoliageInstanceId FoliageInstanceId = ISMClientInstanceIdToFoliageInstanceId(InstanceId);
505   Возвращает GetIFA()->GetFoliageInstanceTransform(FoliageInstanceId, OutInstanceTransform, bWorldSpace)
506   Ветка препроцессора — #else
507     Возвращает false
```

<a id="sym-1428917"></a>

## FFoliageISMActor::SetISMPartitionInstanceTransform

Source/Runtime/Foliage/Private/FoliageISMActor.cpp, строка 511 · function

```
bool FFoliageISMActor::SetISMPartitionInstanceTransform(const FISMClientInstanceId & InstanceId,const FTransform & InstanceTransform,bool bWorldSpace,bool bTeleport)
```

AST · строки 511–519

```
513 Ветка препроцессора — #if WITH_EDITOR
514   Объявляет — const FFoliageInstanceId FoliageInstanceId = ISMClientInstanceIdToFoliageInstanceId(InstanceId);
515   Возвращает GetIFA()->SetFoliageInstanceTransform(FoliageInstanceId, InstanceTransform, bWorldSpace, bTeleport)
516   Ветка препроцессора — #else
517     Возвращает false
```

<a id="sym-1428918"></a>

## FFoliageISMActor::NotifyISMPartitionInstanceMovementStarted

Source/Runtime/Foliage/Private/FoliageISMActor.cpp, строка 521 · function

```
void FFoliageISMActor::NotifyISMPartitionInstanceMovementStarted(const FISMClientInstanceId & InstanceId)
```

AST · строки 521–527

```
523 Ветка препроцессора — #if WITH_EDITOR
524   Объявляет — const FFoliageInstanceId FoliageInstanceId = ISMClientInstanceIdToFoliageInstanceId(InstanceId);
525   Вызывает GetIFA()->NotifyFoliageInstanceMovementStarted(FoliageInstanceId)
```

<a id="sym-1428919"></a>

## FFoliageISMActor::NotifyISMPartitionInstanceMovementOngoing

Source/Runtime/Foliage/Private/FoliageISMActor.cpp, строка 529 · function

```
void FFoliageISMActor::NotifyISMPartitionInstanceMovementOngoing(const FISMClientInstanceId & InstanceId)
```

AST · строки 529–535

```
531 Ветка препроцессора — #if WITH_EDITOR
532   Объявляет — const FFoliageInstanceId FoliageInstanceId = ISMClientInstanceIdToFoliageInstanceId(InstanceId);
533   Вызывает GetIFA()->NotifyFoliageInstanceMovementOngoing(FoliageInstanceId)
```

<a id="sym-1428920"></a>

## FFoliageISMActor::NotifyISMPartitionInstanceMovementEnded

Source/Runtime/Foliage/Private/FoliageISMActor.cpp, строка 537 · function

```
void FFoliageISMActor::NotifyISMPartitionInstanceMovementEnded(const FISMClientInstanceId & InstanceId)
```

AST · строки 537–543

```
539 Ветка препроцессора — #if WITH_EDITOR
540   Объявляет — const FFoliageInstanceId FoliageInstanceId = ISMClientInstanceIdToFoliageInstanceId(InstanceId);
541   Вызывает GetIFA()->NotifyFoliageInstanceMovementEnded(FoliageInstanceId)
```

<a id="sym-1428921"></a>

## FFoliageISMActor::NotifyISMPartitionInstanceSelectionChanged

Source/Runtime/Foliage/Private/FoliageISMActor.cpp, строка 545 · function

```
void FFoliageISMActor::NotifyISMPartitionInstanceSelectionChanged(const FISMClientInstanceId & InstanceId,const bool bIsSelected)
```

AST · строки 545–551

```
547 Ветка препроцессора — #if WITH_EDITOR
548   Объявляет — const FFoliageInstanceId FoliageInstanceId = ISMClientInstanceIdToFoliageInstanceId(InstanceId);
549   Вызывает GetIFA()->NotifyFoliageInstanceSelectionChanged(FoliageInstanceId, bIsSelected)
```

<a id="sym-1428922"></a>

## FFoliageISMActor::DeleteISMPartitionInstances

Source/Runtime/Foliage/Private/FoliageISMActor.cpp, строка 553 · function

```
bool FFoliageISMActor::DeleteISMPartitionInstances(TArrayView<const FISMClientInstanceId> InstanceIds)
```

AST · строки 553–561

```
555 Ветка препроцессора — #if WITH_EDITOR
556   Объявляет — const TArray<FFoliageInstanceId> FoliageInstanceIds = ISMClientInstanceIdsToFoliageInstanceIds(InstanceIds);
557   Возвращает GetIFA()->DeleteFoliageInstances(FoliageInstanceIds)
558   Ветка препроцессора — #else
559     Возвращает false
```

<a id="sym-1428923"></a>

## FFoliageISMActor::DuplicateISMPartitionInstances

Source/Runtime/Foliage/Private/FoliageISMActor.cpp, строка 563 · function

```
bool FFoliageISMActor::DuplicateISMPartitionInstances(TArrayView<const FISMClientInstanceId> InstanceIds,TArray<FISMClientInstanceId> & OutNewInstanceIds)
```

AST · строки 563–581

```
565 Ветка препроцессора — #if WITH_EDITOR
566   Объявляет — const TArray<FFoliageInstanceId> FoliageInstanceIds = ISMClientInstanceIdsToFoliageInstanceIds(InstanceIds);
568   Объявляет — TArray<FFoliageInstanceId> NewFoliageInstanceIds;
569   Объявляет — const bool bDidDuplicate = GetIFA()->DuplicateFoliageInstances(FoliageInstanceIds, NewFoliageInstanceIds);
571   Вызывает OutNewInstanceIds.Reset(NewFoliageInstanceIds.Num())
572   Перебор — for (const FFoliageInstanceId& NewFoliageInstanceId : NewFoliageInstanceIds)
574     Вызывает OutNewInstanceIds.Add(FISMClientInstanceId{ static_cast<FFoliageISMActor&>(*NewFoliageInstanceId.Info->Implementation).ClientHandle, NewFoliageInstanceId.Index })
577   Возвращает bDidDuplicate
578   Ветка препроцессора — #else
579     Возвращает false
```

<a id="sym-1428924"></a>

## FFoliageISMActor::ISMClientInstanceIdToFoliageInstanceId

Source/Runtime/Foliage/Private/FoliageISMActor.cpp, строка 584 · function

```
FFoliageInstanceId FFoliageISMActor::ISMClientInstanceIdToFoliageInstanceId(const FISMClientInstanceId & InstanceId) const
```

AST · строки 584–588

```
586 Вызывает check(InstanceId.Handle == ClientHandle)
587 Возвращает FFoliageInstanceId{ Info, InstanceId.Index }
```

<a id="sym-1428925"></a>

## FFoliageISMActor::ISMClientInstanceIdsToFoliageInstanceIds

Source/Runtime/Foliage/Private/FoliageISMActor.cpp, строка 590 · function

```
TArray<FFoliageInstanceId> FFoliageISMActor::ISMClientInstanceIdsToFoliageInstanceIds(TArrayView<const FISMClientInstanceId> InstanceIds) const
```

AST · строки 590–599

```
592 Объявляет — TArray<FFoliageInstanceId> FoliageInstanceIds;
593 Вызывает FoliageInstanceIds.Reserve(InstanceIds.Num())
594 Перебор — for (const FISMClientInstanceId& InstanceId : InstanceIds)
596   Вызывает FoliageInstanceIds.Add(ISMClientInstanceIdToFoliageInstanceId(InstanceId))
598 Возвращает FoliageInstanceIds
```

<a id="sym-1428926"></a>

## FFoliageISMActor::FFoliageISMActor

Source/Runtime/Foliage/Private/FoliageISMActor.h, строка 18 · function

```
FFoliageISMActor::FFoliageISMActor(FFoliageInfo * Info)
```

AST · строки 18–25

```
19 Инициализирует — : FFoliageImpl(Info) #if WITH_EDITORONLY_DATA , Guid(FGuid::NewGuid()) , ActorClass(nullptr)
24 Пустое тело функции.
```

<a id="sym-1428927"></a>

## FFoliageISMActor::~FFoliageISMActor

Source/Runtime/Foliage/Private/FoliageISMActor.h, строка 27 · prototype

```
FFoliageISMActor::~FFoliageISMActor()
```

[Разбор связанной реализации](symbols-1429.md#sym-1428873)

<a id="sym-1428928"></a>

## FFoliageISMActor::Serialize

Source/Runtime/Foliage/Private/FoliageISMActor.h, строка 35 · prototype

```
void FFoliageISMActor::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1429.md#sym-1428874)

<a id="sym-1428929"></a>

## FFoliageISMActor::PostSerialize

Source/Runtime/Foliage/Private/FoliageISMActor.h, строка 36 · prototype

```
void FFoliageISMActor::PostSerialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1429.md#sym-1428875)

<a id="sym-1428930"></a>

## FFoliageISMActor::PostLoad

Source/Runtime/Foliage/Private/FoliageISMActor.h, строка 37 · prototype

```
void FFoliageISMActor::PostLoad()
```

[Разбор связанной реализации](symbols-1429.md#sym-1428876)

<a id="sym-1428931"></a>

## FFoliageISMActor::AddReferencedObjects

Source/Runtime/Foliage/Private/FoliageISMActor.h, строка 40 · prototype

```
void FFoliageISMActor::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1429.md#sym-1428877)

<a id="sym-1428932"></a>

## FFoliageISMActor::IsInitialized

Source/Runtime/Foliage/Private/FoliageISMActor.h, строка 41 · prototype

```
bool FFoliageISMActor::IsInitialized() const
```

[Разбор связанной реализации](symbols-1429.md#sym-1428878)

<a id="sym-1428933"></a>

## FFoliageISMActor::Initialize

Source/Runtime/Foliage/Private/FoliageISMActor.h, строка 42 · prototype

```
void FFoliageISMActor::Initialize(const UFoliageType * FoliageType)
```

[Разбор связанной реализации](symbols-1429.md#sym-1428880)

<a id="sym-1428934"></a>

## FFoliageISMActor::Uninitialize

Source/Runtime/Foliage/Private/FoliageISMActor.h, строка 43 · prototype

```
void FFoliageISMActor::Uninitialize()
```

[Разбор связанной реализации](symbols-1429.md#sym-1428881)

<a id="sym-1428935"></a>

## FFoliageISMActor::Reapply

Source/Runtime/Foliage/Private/FoliageISMActor.h, строка 44 · prototype

```
void FFoliageISMActor::Reapply(const UFoliageType * FoliageType)
```

[Разбор связанной реализации](symbols-1429.md#sym-1428885)

<a id="sym-1428936"></a>

## FFoliageISMActor::GetInstanceCount

Source/Runtime/Foliage/Private/FoliageISMActor.h, строка 45 · prototype

```
int32 FFoliageISMActor::GetInstanceCount() const
```

[Разбор связанной реализации](symbols-1429.md#sym-1428887)

<a id="sym-1428937"></a>

## FFoliageISMActor::PreAddInstances

Source/Runtime/Foliage/Private/FoliageISMActor.h, строка 46 · prototype

```
void FFoliageISMActor::PreAddInstances(const UFoliageType * FoliageType,int32 AddedInstanceCount)
```

[Разбор связанной реализации](symbols-1429.md#sym-1428888)

<a id="sym-1428938"></a>

## FFoliageISMActor::AddInstance

Source/Runtime/Foliage/Private/FoliageISMActor.h, строка 47 · prototype

```
void FFoliageISMActor::AddInstance(const FFoliageInstance & NewInstance)
```

[Разбор связанной реализации](symbols-1429.md#sym-1428889)

<a id="sym-1428939"></a>

## FFoliageISMActor::RemoveInstance

Source/Runtime/Foliage/Private/FoliageISMActor.h, строка 48 · prototype

```
void FFoliageISMActor::RemoveInstance(int32 InstanceIndex)
```

[Разбор связанной реализации](symbols-1429.md#sym-1428890)

<a id="sym-1428940"></a>

## FFoliageISMActor::SetInstanceWorldTransform

Source/Runtime/Foliage/Private/FoliageISMActor.h, строка 49 · prototype

```
void FFoliageISMActor::SetInstanceWorldTransform(int32 InstanceIndex,const FTransform & Transform,bool bTeleport)
```

[Разбор связанной реализации](symbols-1429.md#sym-1428893)

<a id="sym-1428941"></a>

## FFoliageISMActor::GetInstanceWorldTransform

Source/Runtime/Foliage/Private/FoliageISMActor.h, строка 50 · prototype

```
FTransform FFoliageISMActor::GetInstanceWorldTransform(int32 InstanceIndex) const
```

[Разбор связанной реализации](symbols-1429.md#sym-1428894)

<a id="sym-1428942"></a>

## FFoliageISMActor::IsOwnedComponent

Source/Runtime/Foliage/Private/FoliageISMActor.h, строка 51 · prototype

```
bool FFoliageISMActor::IsOwnedComponent(const UPrimitiveComponent * Component) const
```

[Разбор связанной реализации](symbols-1429.md#sym-1428895)

<a id="sym-1428943"></a>

## FFoliageISMActor::SelectAllInstances

Source/Runtime/Foliage/Private/FoliageISMActor.h, строка 53 · prototype

```
void FFoliageISMActor::SelectAllInstances(bool bSelect)
```

[Разбор связанной реализации](symbols-1429.md#sym-1428903)

<a id="sym-1428944"></a>

## FFoliageISMActor::SelectInstance

Source/Runtime/Foliage/Private/FoliageISMActor.h, строка 54 · prototype

```
void FFoliageISMActor::SelectInstance(bool bSelect,int32 Index)
```

[Разбор связанной реализации](symbols-1429.md#sym-1428904)

<a id="sym-1428945"></a>

## FFoliageISMActor::SelectInstances

Source/Runtime/Foliage/Private/FoliageISMActor.h, строка 55 · prototype

```
void FFoliageISMActor::SelectInstances(bool bSelect,const TSet<int32> & SelectedIndices)
```

[Разбор связанной реализации](symbols-1429.md#sym-1428905)

<a id="sym-1428946"></a>

## FFoliageISMActor::GetInstanceIndexFrom

Source/Runtime/Foliage/Private/FoliageISMActor.h, строка 56 · prototype

```
int32 FFoliageISMActor::GetInstanceIndexFrom(const UPrimitiveComponent * Component,int32 ComponentIndex) const
```

[Разбор связанной реализации](symbols-1429.md#sym-1428906)

<a id="sym-1428947"></a>

## FFoliageISMActor::GetSelectionBoundingBox

Source/Runtime/Foliage/Private/FoliageISMActor.h, строка 57 · prototype

```
FBox FFoliageISMActor::GetSelectionBoundingBox(const TSet<int32> & SelectedIndices) const
```

[Разбор связанной реализации](symbols-1429.md#sym-1428907)

<a id="sym-1428948"></a>

## FFoliageISMActor::ApplySelection

Source/Runtime/Foliage/Private/FoliageISMActor.h, строка 58 · prototype

```
void FFoliageISMActor::ApplySelection(bool bApply,const TSet<int32> & SelectedIndices)
```

[Разбор связанной реализации](symbols-1429.md#sym-1428908)

<a id="sym-1428949"></a>

## FFoliageISMActor::ClearSelection

Source/Runtime/Foliage/Private/FoliageISMActor.h, строка 59 · prototype

```
void FFoliageISMActor::ClearSelection(const TSet<int32> & SelectedIndices)
```

[Разбор связанной реализации](symbols-1429.md#sym-1428909)

<a id="sym-1428950"></a>

## FFoliageISMActor::ForEachSMInstance

Source/Runtime/Foliage/Private/FoliageISMActor.h, строка 61 · prototype

```
void FFoliageISMActor::ForEachSMInstance(TFunctionRef<bool (FSMInstanceId)> Callback) const
```

[Разбор связанной реализации](symbols-1429.md#sym-1428910)

<a id="sym-1428951"></a>

## FFoliageISMActor::ForEachSMInstance

Source/Runtime/Foliage/Private/FoliageISMActor.h, строка 62 · prototype

```
void FFoliageISMActor::ForEachSMInstance(int32 InstanceIndex,TFunctionRef<bool (FSMInstanceId)> Callback) const
```

[Разбор связанной реализации](symbols-1429.md#sym-1428911)

<a id="sym-1428952"></a>

## FFoliageISMActor::BeginUpdate

Source/Runtime/Foliage/Private/FoliageISMActor.h, строка 64 · prototype

```
void FFoliageISMActor::BeginUpdate()
```

[Разбор связанной реализации](symbols-1429.md#sym-1428891)

<a id="sym-1428953"></a>

## FFoliageISMActor::EndUpdate

Source/Runtime/Foliage/Private/FoliageISMActor.h, строка 65 · prototype

```
void FFoliageISMActor::EndUpdate()
```

[Разбор связанной реализации](symbols-1429.md#sym-1428892)

<a id="sym-1428954"></a>

## FFoliageISMActor::Refresh

Source/Runtime/Foliage/Private/FoliageISMActor.h, строка 66 · prototype

```
void FFoliageISMActor::Refresh(bool bAsync,bool bForce)
```

[Разбор связанной реализации](symbols-1429.md#sym-1428896)

<a id="sym-1428955"></a>

## FFoliageISMActor::OnHiddenEditorViewMaskChanged

Source/Runtime/Foliage/Private/FoliageISMActor.h, строка 67 · prototype

```
void FFoliageISMActor::OnHiddenEditorViewMaskChanged(uint64 InHiddenEditorViews)
```

[Разбор связанной реализации](symbols-1429.md#sym-1428897)

<a id="sym-1428956"></a>

## FFoliageISMActor::PreEditUndo

Source/Runtime/Foliage/Private/FoliageISMActor.h, строка 68 · prototype

```
void FFoliageISMActor::PreEditUndo(UFoliageType * FoliageType)
```

[Разбор связанной реализации](symbols-1429.md#sym-1428899)

<a id="sym-1428957"></a>

## FFoliageISMActor::PostEditUndo

Source/Runtime/Foliage/Private/FoliageISMActor.h, строка 69 · prototype

```
void FFoliageISMActor::PostEditUndo(FFoliageInfo * InInfo,UFoliageType * FoliageType)
```

[Разбор связанной реализации](symbols-1429.md#sym-1428900)

<a id="sym-1428958"></a>

## FFoliageISMActor::NotifyFoliageTypeWillChange

Source/Runtime/Foliage/Private/FoliageISMActor.h, строка 70 · prototype

```
void FFoliageISMActor::NotifyFoliageTypeWillChange(UFoliageType * FoliageType)
```

[Разбор связанной реализации](symbols-1429.md#sym-1428901)

<a id="sym-1428959"></a>

## FFoliageISMActor::NotifyFoliageTypeChanged

Source/Runtime/Foliage/Private/FoliageISMActor.h, строка 71 · prototype

```
bool FFoliageISMActor::NotifyFoliageTypeChanged(UFoliageType * FoliageType,bool bSourceChanged)
```

[Разбор связанной реализации](symbols-1429.md#sym-1428902)

<a id="sym-1428960"></a>

## FFoliageISMActor::RegisterDelegates

Source/Runtime/Foliage/Private/FoliageISMActor.h, строка 74 · prototype

```
void FFoliageISMActor::RegisterDelegates()
```

[Разбор связанной реализации](symbols-1429.md#sym-1428882)

<a id="sym-1428961"></a>

## FFoliageISMActor::UnregisterDelegates

Source/Runtime/Foliage/Private/FoliageISMActor.h, строка 75 · prototype

```
void FFoliageISMActor::UnregisterDelegates()
```

[Разбор связанной реализации](symbols-1429.md#sym-1428883)

<a id="sym-1428962"></a>

## FFoliageISMActor::OnBlueprintChanged

Source/Runtime/Foliage/Private/FoliageISMActor.h, строка 76 · prototype

```
void FFoliageISMActor::OnBlueprintChanged(UBlueprint * InBlueprint)
```

[Разбор связанной реализации](symbols-1429.md#sym-1428884)

<a id="sym-1428963"></a>

## FFoliageISMActor::GetISMPartitionInstanceDisplayName

Source/Runtime/Foliage/Private/FoliageISMActor.h, строка 81 · prototype

```
FText FFoliageISMActor::GetISMPartitionInstanceDisplayName(const FISMClientInstanceId & InstanceId) const
```

[Разбор связанной реализации](symbols-1429.md#sym-1428912)

Комментарий исходника

```
~ IISMPartitionInstanceManager interface
```

<a id="sym-1428964"></a>

## FFoliageISMActor::GetISMPartitionInstanceTooltip

Source/Runtime/Foliage/Private/FoliageISMActor.h, строка 82 · prototype

```
FText FFoliageISMActor::GetISMPartitionInstanceTooltip(const FISMClientInstanceId & InstanceId) const
```

[Разбор связанной реализации](symbols-1429.md#sym-1428913)

<a id="sym-1428965"></a>

## FFoliageISMActor::CanEditISMPartitionInstance

Source/Runtime/Foliage/Private/FoliageISMActor.h, строка 83 · prototype

```
bool FFoliageISMActor::CanEditISMPartitionInstance(const FISMClientInstanceId & InstanceId) const
```

[Разбор связанной реализации](symbols-1429.md#sym-1428914)

<a id="sym-1428966"></a>

## FFoliageISMActor::CanMoveISMPartitionInstance

Source/Runtime/Foliage/Private/FoliageISMActor.h, строка 84 · prototype

```
bool FFoliageISMActor::CanMoveISMPartitionInstance(const FISMClientInstanceId & InstanceId,const ETypedElementWorldType InWorldType) const
```

[Разбор связанной реализации](symbols-1429.md#sym-1428915)

<a id="sym-1428967"></a>

## FFoliageISMActor::GetISMPartitionInstanceTransform

Source/Runtime/Foliage/Private/FoliageISMActor.h, строка 85 · prototype

```
bool FFoliageISMActor::GetISMPartitionInstanceTransform(const FISMClientInstanceId & InstanceId,FTransform & OutInstanceTransform,bool bWorldSpace=false) const
```

[Разбор связанной реализации](symbols-1429.md#sym-1428916)

<a id="sym-1428968"></a>

## FFoliageISMActor::SetISMPartitionInstanceTransform

Source/Runtime/Foliage/Private/FoliageISMActor.h, строка 86 · prototype

```
bool FFoliageISMActor::SetISMPartitionInstanceTransform(const FISMClientInstanceId & InstanceId,const FTransform & InstanceTransform,bool bWorldSpace=false,bool bTeleport=false)
```

[Разбор связанной реализации](symbols-1429.md#sym-1428917)

<a id="sym-1428969"></a>

## FFoliageISMActor::NotifyISMPartitionInstanceMovementStarted

Source/Runtime/Foliage/Private/FoliageISMActor.h, строка 87 · prototype

```
void FFoliageISMActor::NotifyISMPartitionInstanceMovementStarted(const FISMClientInstanceId & InstanceId)
```

[Разбор связанной реализации](symbols-1429.md#sym-1428918)

<a id="sym-1428970"></a>

## FFoliageISMActor::NotifyISMPartitionInstanceMovementOngoing

Source/Runtime/Foliage/Private/FoliageISMActor.h, строка 88 · prototype

```
void FFoliageISMActor::NotifyISMPartitionInstanceMovementOngoing(const FISMClientInstanceId & InstanceId)
```

[Разбор связанной реализации](symbols-1429.md#sym-1428919)

<a id="sym-1428971"></a>

## FFoliageISMActor::NotifyISMPartitionInstanceMovementEnded

Source/Runtime/Foliage/Private/FoliageISMActor.h, строка 89 · prototype

```
void FFoliageISMActor::NotifyISMPartitionInstanceMovementEnded(const FISMClientInstanceId & InstanceId)
```

[Разбор связанной реализации](symbols-1429.md#sym-1428920)

<a id="sym-1428972"></a>

## FFoliageISMActor::NotifyISMPartitionInstanceSelectionChanged

Source/Runtime/Foliage/Private/FoliageISMActor.h, строка 90 · prototype

```
void FFoliageISMActor::NotifyISMPartitionInstanceSelectionChanged(const FISMClientInstanceId & InstanceId,const bool bIsSelected)
```

[Разбор связанной реализации](symbols-1429.md#sym-1428921)

<a id="sym-1428973"></a>

## FFoliageISMActor::DeleteISMPartitionInstances

Source/Runtime/Foliage/Private/FoliageISMActor.h, строка 91 · prototype

```
bool FFoliageISMActor::DeleteISMPartitionInstances(TArrayView<const FISMClientInstanceId> InstanceIds)
```

[Разбор связанной реализации](symbols-1429.md#sym-1428922)

<a id="sym-1428974"></a>

## FFoliageISMActor::DuplicateISMPartitionInstances

Source/Runtime/Foliage/Private/FoliageISMActor.h, строка 92 · prototype

```
bool FFoliageISMActor::DuplicateISMPartitionInstances(TArrayView<const FISMClientInstanceId> InstanceIds,TArray<FISMClientInstanceId> & OutNewInstanceIds)
```

[Разбор связанной реализации](symbols-1429.md#sym-1428923)

<a id="sym-1428975"></a>

## FFoliageISMActor::ISMClientInstanceIdToFoliageInstanceId

Source/Runtime/Foliage/Private/FoliageISMActor.h, строка 95 · prototype

```
FFoliageInstanceId FFoliageISMActor::ISMClientInstanceIdToFoliageInstanceId(const FISMClientInstanceId & InstanceId) const
```

[Разбор связанной реализации](symbols-1429.md#sym-1428924)

<a id="sym-1428976"></a>

## FFoliageISMActor::ISMClientInstanceIdsToFoliageInstanceIds

Source/Runtime/Foliage/Private/FoliageISMActor.h, строка 96 · prototype

```
TArray<FFoliageInstanceId> FFoliageISMActor::ISMClientInstanceIdsToFoliageInstanceIds(TArrayView<const FISMClientInstanceId> InstanceIds) const
```

[Разбор связанной реализации](symbols-1429.md#sym-1428925)

<a id="sym-1428977"></a>

## FFoliageInstanceBaseInfo::FFoliageInstanceBaseInfo

Source/Runtime/Foliage/Private/FoliageInstanceBase.cpp, строка 15 · function

```
FFoliageInstanceBaseInfo::FFoliageInstanceBaseInfo()
```

AST · строки 15–19

```
16 Инициализирует — : CachedLocation(FVector::ZeroVector) , CachedRotation(FRotator::ZeroRotator) , CachedDrawScale(1.0f, 1.0f, 1.0f)
19 Пустое тело функции.
```

<a id="sym-1428978"></a>

## FFoliageInstanceBaseInfo::FFoliageInstanceBaseInfo

Source/Runtime/Foliage/Private/FoliageInstanceBase.cpp, строка 21 · function

```
FFoliageInstanceBaseInfo::FFoliageInstanceBaseInfo(UActorComponent * InComponent)
```

AST · строки 21–28

```
22 Инициализирует — : BasePtr(InComponent) , CachedLocation(FVector::ZeroVector) , CachedRotation(FRotator::ZeroRotator) , CachedDrawScale(1.0f, 1.0f, 1.0f)
27 Вызывает UpdateLocationFromComponent(InComponent)
```

<a id="sym-1428979"></a>

## FFoliageInstanceBaseInfo::UpdateLocationFromComponent

Source/Runtime/Foliage/Private/FoliageInstanceBase.cpp, строка 30 · function

```
void FFoliageInstanceBaseInfo::UpdateLocationFromComponent(UActorComponent * InComponent)
```

AST · строки 30–46

```
32 Если (InComponent)
34   Объявляет — AActor* Owner = Cast<AActor>(InComponent->GetOuter());
35   Если (Owner)
37     Объявляет — const USceneComponent* RootComponent = Owner->GetRootComponent();
38     Если (RootComponent)
40       Записывает в CachedLocation значение RootComponent->GetRelativeLocation()
41       Записывает в CachedRotation значение RootComponent->GetRelativeRotation()
42       Записывает в CachedDrawScale значение RootComponent->GetRelativeScale3D()
```

<a id="sym-1428980"></a>

## operator <<

Source/Runtime/Foliage/Private/FoliageInstanceBase.cpp, строка 48 · function

```
FArchive & operator <<(FArchive & Ar,FFoliageInstanceBaseInfo & BaseInfo)
```

Границы Ctags · строки 48–68

```
50 Вызывает Ar.UsingCustomVersion(FFortniteMainBranchObjectVersion::GUID)
52 Если (Ar.IsLoading() && Ar.CustomVer(FFortniteMainBranchObjectVersion::GUID) < FFortniteMainBranchObjectVersion::FoliageLazyObjPtrToSoftObjPtr)
54   Операция — Ar << BaseInfo.BasePtr_DEPRECATED
56 Иначе
59   Объявляет — FSoftObjectPathSerializationScope SerializationScope(NAME_None, NAME_None, ESoftObjectPathCollectType::NeverCollect, ESoftObjectPathSerializeType::AlwaysSerialize);
60   Операция — Ar << BaseInfo.BasePtr
63 Операция — Ar << BaseInfo.CachedLocation
64 Операция — Ar << BaseInfo.CachedRotation
65 Операция — Ar << BaseInfo.CachedDrawScale
67 Возвращает Ar
```

<a id="sym-1428981"></a>

## FFoliageInstanceBaseCache::FFoliageInstanceBaseCache

Source/Runtime/Foliage/Private/FoliageInstanceBase.cpp, строка 75 · function

```
FFoliageInstanceBaseCache::FFoliageInstanceBaseCache()
```

AST · строки 75–78

```
76 Инициализирует — : NextBaseId(1)
77 Пустое тело функции.
```

<a id="sym-1428982"></a>

## operator <<

Source/Runtime/Foliage/Private/FoliageInstanceBase.cpp, строка 80 · function

```
FArchive & operator <<(FArchive & Ar,FFoliageInstanceBaseCache & InstanceBaseCache)
```

Границы Ctags · строки 80–124

```
82 Вызывает Ar.UsingCustomVersion(FFortniteMainBranchObjectVersion::GUID)
84 Операция — Ar << InstanceBaseCache.NextBaseId
85 Операция — Ar << InstanceBaseCache.InstanceBaseMap
87 Если (Ar.IsLoading() && Ar.CustomVer(FFortniteMainBranchObjectVersion::GUID) < FFortniteMainBranchObjectVersion::FoliageLazyObjPtrToSoftObjPtr)
89   Операция — Ar << InstanceBaseCache.InstanceBaseLevelMap_DEPRECATED
91 Иначе
94   Объявляет — FSoftObjectPathSerializationScope SerializationScope(NAME_None, NAME_None, ESoftObjectPathCollectType::NeverCollect, ESoftObjectPathSerializeType::AlwaysSerialize);
96   Операция — Ar << InstanceBaseCache.InstanceBaseLevelMap
98   Если (Ar.IsTransacting())
100     Операция — Ar << InstanceBaseCache.InstanceBaseInvMap
102   Иначе
102     Если (Ar.IsLoading())
104       Вызывает InstanceBaseCache.InstanceBaseInvMap.Empty()
105       Перебор — for (const auto& Pair : InstanceBaseCache.InstanceBaseMap)
107         Объявляет — const FFoliageInstanceBaseInfo& BaseInfo = Pair.Value;
108         Если (InstanceBaseCache.InstanceBaseInvMap.Contains(BaseInfo.BasePtr))
111           Вызывает UE_LOGF(LogInstancedFoliage, Warning, "Instance base cache - integrity verification(3): Counter: %d Size: %d, InvSize: %d (Key: %ls)", (int32)InstanceBaseCache.NextBaseId, InstanceBaseCache.InstanceBaseMap.Num(), InstanceBaseCache.InstanceBaseInvMap.Num(), *BaseInfo.BasePtr.GetUniqueID().ToString())
115         Иначе
117           Вызывает InstanceBaseCache.InstanceBaseInvMap.Add(BaseInfo.BasePtr, Pair.Key)
123 Возвращает Ar
```

<a id="sym-1428983"></a>

## FFoliageInstanceBaseCache::AddInstanceBaseId

Source/Runtime/Foliage/Private/FoliageInstanceBase.cpp, строка 126 · function

```
FFoliageInstanceBaseId FFoliageInstanceBaseCache::AddInstanceBaseId(UActorComponent * InComponent)
```

AST · строки 126–180

```
128 Объявляет — FFoliageInstanceBaseId BaseId = FFoliageInstanceBaseCache::InvalidBaseId;
129 Объявляет — bool bIgnoreComponentClass = false;
130 Ветка препроцессора — #if WITH_EDITOR
131   Если (IFoliageEditModuleBase* FoliageModule = IFoliageEditModuleBase::Get(); ensure(FoliageModule))
133     Записывает в bIgnoreComponentClass значение FoliageModule->ShouldIgnoreComponentForBaseID(InComponent)
137 Если (InComponent && !InComponent->IsCreatedByConstructionScript() && !bIgnoreComponentClass)
139   Записывает в BaseId значение GetInstanceBaseId(InComponent)
140   Объявляет — FFoliageInstanceBaseInfo BaseInfo(InComponent);
141   Если (BaseId == FFoliageInstanceBaseCache::InvalidBaseId)
144     Тело цикла — do
146       Записывает в BaseId значение NextBaseId++
144     Условие продолжения — (InstanceBaseMap.Contains(BaseId))
151     Если (InstanceBaseInvMap.Contains(BaseInfo.BasePtr))
153       Объявляет — FSoftObjectPath BaseUID = BaseInfo.BasePtr.GetUniqueID();
154       Вызывает UE_LOGF(LogInstancedFoliage, Error, "Instance base cache - integrity verification(2): Counter: %d Size: %d, InvSize: %d, BaseUID: %ls, BaseName: %ls", (int32)BaseId, InstanceBaseMap.Num(), InstanceBaseInvMap.Num(), *BaseUID.ToString(), *InComponent->GetFullName())
158     Вызывает InstanceBaseMap.Add(BaseId, BaseInfo)
159     Вызывает InstanceBaseInvMap.Add(BaseInfo.BasePtr, BaseId)
161     Объявляет — ULevel* ComponentLevel = InComponent->GetComponentLevel();
162     Если (ComponentLevel)
164       Объявляет — UWorld* ComponentWorld = Cast<UWorld>(ComponentLevel->GetOuter());
165       Если (ComponentWorld)
167         Объявляет — auto WorldKey = TSoftObjectPtr<UWorld>(ComponentWorld);
168         Вызывает InstanceBaseLevelMap.FindOrAdd(WorldKey).Add(BaseInfo.BasePtr)
172   Иначе
175     Записывает в InstanceBaseMap[BaseId] значение MoveTemp(BaseInfo)
179 Возвращает BaseId
```

<a id="sym-1428984"></a>

## FFoliageInstanceBaseCache::GetInstanceBaseId

Source/Runtime/Foliage/Private/FoliageInstanceBase.cpp, строка 182 · function

```
FFoliageInstanceBaseId FFoliageInstanceBaseCache::GetInstanceBaseId(UActorComponent * InComponent) const
```

AST · строки 182–194

```
184 Если (InComponent && (InstanceBaseInvMap.Num() > 0))
186   Объявляет — FFoliageInstanceBasePtr BasePtr(InComponent);
187   Если (BasePtr.IsValid())
189     Возвращает GetInstanceBaseId(BasePtr)
193 Возвращает InvalidBaseId
```

<a id="sym-1428985"></a>

## FFoliageInstanceBaseCache::GetInstanceBaseId

Source/Runtime/Foliage/Private/FoliageInstanceBase.cpp, строка 197 · function

```
FFoliageInstanceBaseId FFoliageInstanceBaseCache::GetInstanceBaseId(const FFoliageInstanceBasePtr & BasePtr) const
```

AST · строки 197–206

```
199 Объявляет — const FFoliageInstanceBaseId* BaseId = InstanceBaseInvMap.Find(BasePtr);
200 Если (!BaseId)
202   Возвращает FFoliageInstanceBaseCache::InvalidBaseId
205 Возвращает *BaseId
```

<a id="sym-1428986"></a>

## FFoliageInstanceBaseCache::GetInstanceBasePtr

Source/Runtime/Foliage/Private/FoliageInstanceBase.cpp, строка 208 · function

```
FFoliageInstanceBasePtr FFoliageInstanceBaseCache::GetInstanceBasePtr(FFoliageInstanceBaseId BaseId) const
```

AST · строки 208–211

```
210 Возвращает GetInstanceBaseInfo(BaseId).BasePtr
```

<a id="sym-1428987"></a>

## FFoliageInstanceBaseCache::GetInstanceBaseInfo

Source/Runtime/Foliage/Private/FoliageInstanceBase.cpp, строка 213 · function

```
FFoliageInstanceBaseInfo FFoliageInstanceBaseCache::GetInstanceBaseInfo(FFoliageInstanceBaseId BaseId) const
```

Возвращает результат InstanceBaseMap.FindRef с аргументами BaseId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 213–216

```
215 Возвращает InstanceBaseMap.FindRef(BaseId)
```

<a id="sym-1428988"></a>

## FFoliageInstanceBaseCache::UpdateInstanceBaseInfoTransform

Source/Runtime/Foliage/Private/FoliageInstanceBase.cpp, строка 218 · function

```
FFoliageInstanceBaseInfo FFoliageInstanceBaseCache::UpdateInstanceBaseInfoTransform(UActorComponent * InComponent)
```

AST · строки 218–230

```
220 Объявляет — auto BaseId = GetInstanceBaseId(InComponent);
221 Если (BaseId != FFoliageInstanceBaseCache::InvalidBaseId)
223   Объявляет — auto* BaseInfo = InstanceBaseMap.Find(BaseId);
224   Вызывает check(BaseInfo)
225   Вызывает BaseInfo->UpdateLocationFromComponent(InComponent)
226   Возвращает *BaseInfo
229 Возвращает FFoliageInstanceBaseInfo()
```

<a id="sym-1428989"></a>

## FFoliageInstanceBaseCache::CompactInstanceBaseCache

Source/Runtime/Foliage/Private/FoliageInstanceBase.cpp, строка 232 · function

```
void FFoliageInstanceBaseCache::CompactInstanceBaseCache(AInstancedFoliageActor * IFA)
```

AST · строки 232–343

```
234 Объявляет — FFoliageInstanceBaseCache& Cache = IFA->InstanceBaseCache;
236 Объявляет — UWorld* World = IFA->GetWorld();
237 Если (World != nullptr)
239   Объявляет — TSet<FFoliageInstanceBaseId> BasesInUse;
240   Перебор — for (auto& FoliagePair : IFA->FoliageInfos)
242     Перебор — for (const auto& Pair : FoliagePair.Value->ComponentHash)
244       Если (Pair.Key != FFoliageInstanceBaseCache::InvalidBaseId)
246         Вызывает BasesInUse.Add(Pair.Key)
252   Объявляет — TSet<FFoliageInstanceBasePtr> InvalidBasePtrs;
253   Цикл — for (auto Iter = Cache.InstanceBaseLevelMap.CreateIterator(); Iter; ++Iter)
255     Объявляет — TPair<TSoftObjectPtr<UWorld>, TArray<FFoliageInstanceBasePtr>>& Pair = *Iter;
257     Объявляет — const auto& WorldAsset = Pair.Key;
259     Объявляет — bool bExists = (WorldAsset == World);
261     Если (!bExists)
263       Объявляет — const FName PackageName = FName(*FPackageName::ObjectPathToPackageName(WorldAsset.ToString()));
264       Если (World->WorldComposition)
266         Записывает в bExists значение World->WorldComposition->DoesTileExists(PackageName)
268       Иначе
270         Записывает в bExists значение (World->GetLevelStreamingForPackageName(PackageName) != nullptr)
274     Если (!bExists)
276       Вызывает InvalidBasePtrs.Append(Pair.Value)
277       Вызывает Iter.RemoveCurrent()
279     Иначе
282       Цикл — for (int32 i = Pair.Value.Num() - 1; i >= 0; --i)
285         Если (Pair.Value[i].IsNull() || !BasesInUse.Contains(Cache.GetInstanceBaseId(Pair.Value[i])))
287           Вызывает InvalidBasePtrs.Add(Pair.Value[i])
288           Вызывает Pair.Value.RemoveAt(i)
292       Если (Pair.Value.Num() == 0)
294         Вызывает Iter.RemoveCurrent()
299   Объявляет — TSet<FFoliageInstanceBaseId> InvalidBaseIds;
300   Вызывает Cache.InstanceBaseInvMap.Empty()
302   Цикл — for (auto Iter = Cache.InstanceBaseMap.CreateIterator(); Iter; ++Iter)
304     Объявляет — const TPair<FFoliageInstanceBaseId, FFoliageInstanceBaseInfo>& Pair = *Iter;
306     Объявляет — const FFoliageInstanceBaseInfo& BaseInfo = Pair.Value;
307     Если (InvalidBasePtrs.Contains(BaseInfo.BasePtr))
309       Вызывает InvalidBaseIds.Add(Pair.Key)
310       Вызывает Iter.RemoveCurrent()
312     Иначе
315       Вызывает Cache.InstanceBaseInvMap.Add(BaseInfo.BasePtr, Pair.Key)
319   Если (InvalidBaseIds.Num())
321     Перебор — for (auto& Pair : IFA->FoliageInfos)
323       Объявляет — auto& MeshInfo = Pair.Value;
324       Вызывает MeshInfo->ComponentHash.Empty()
325       Объявляет — int32 InstanceIdx = 0;
327       Перебор — for (FFoliageInstance& Instance : MeshInfo->Instances)
329         Если (InvalidBaseIds.Contains(Instance.BaseId))
331           Записывает в Instance.BaseId значение FFoliageInstanceBaseCache::InvalidBaseId
334         Вызывает MeshInfo->ComponentHash.FindOrAdd(Instance.BaseId).Add(InstanceIdx)
335         Операция — InstanceIdx++
339     Вызывает Cache.InstanceBaseMap.Compact()
340     Вызывает Cache.InstanceBaseLevelMap.Compact()
```

<a id="sym-1428990"></a>

## FFoliageInstanceBaseCache::UpdateInstanceBaseCachedTransforms

Source/Runtime/Foliage/Private/FoliageInstanceBase.cpp, строка 345 · function

```
void FFoliageInstanceBaseCache::UpdateInstanceBaseCachedTransforms()
```

AST · строки 345–352

```
347 Перебор — for (auto& Pair : InstanceBaseMap)
349   Объявляет — FFoliageInstanceBaseInfo& BaseInfo = Pair.Value;
350   Вызывает BaseInfo.UpdateLocationFromComponent(BaseInfo.BasePtr.Get())
```

<a id="sym-1428991"></a>

## IMPLEMENT_MODULE

Source/Runtime/Foliage/Private/FoliageModule.cpp, строка 6 · prototype

```
IMPLEMENT_MODULE(IFoliageModule,Foliage)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1428992"></a>

## IFoliageEditModuleBase::Get

Source/Runtime/Foliage/Private/FoliageModule.cpp, строка 11 · function

```
IFoliageEditModuleBase * IFoliageEditModuleBase::Get()
```

AST · строки 11–14

```
13 Возвращает FoliageEditModulePtr
```

<a id="sym-1428993"></a>

## IFoliageEditModuleBase::SetFoliageEditModulePtr

Source/Runtime/Foliage/Private/FoliageModule.cpp, строка 16 · function

```
void IFoliageEditModuleBase::SetFoliageEditModulePtr(IFoliageEditModuleBase * InFoliageEditModulePtr)
```

Выполняет присваивание FoliageEditModulePtr из InFoliageEditModulePtr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 16–19

```
18 Записывает в FoliageEditModulePtr значение InFoliageEditModulePtr
```

<a id="sym-1428994"></a>

## UFoliageStatistics::UFoliageStatistics

Source/Runtime/Foliage/Private/FoliageStatistics.cpp, строка 15 · function

```
UFoliageStatistics::UFoliageStatistics(const FObjectInitializer & ObjectInitializer)
```

AST · строки 15–18

```
16 Инициализирует — : Super(ObjectInitializer)
17 Пустое тело функции.
```

<a id="sym-1428995"></a>

## UFoliageStatistics::FoliageOverlappingSphereCount

Source/Runtime/Foliage/Private/FoliageStatistics.cpp, строка 20 · function

```
int32 UFoliageStatistics::FoliageOverlappingSphereCount(UObject * WorldContextObject,const UStaticMesh * StaticMesh,FVector CenterPosition,float Radius)
```

AST · строки 20–45

```
22 Объявляет — int32 Count = 0;
23 Если (UWorld* World = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull))
25   Объявляет — const UObject* Source = Cast<UObject>(StaticMesh);
26   Объявляет — const FSphere Sphere(CenterPosition, Radius);
28   Цикл — for (TActorIterator<AInstancedFoliageActor> It(World); It; ++It)
30     Объявляет — AInstancedFoliageActor* IFA = *It;
31     Если (IsValid(IFA))
33       Объявляет — TArray<const UFoliageType*> FoliageTypes;
34       Вызывает IFA->GetAllFoliageTypesForSource(Source, FoliageTypes)
36       Перебор — for (const auto Type : FoliageTypes)
38         Обновляет Count операцией += с IFA->GetOverlappingSphereCount(Type, Sphere)
44 Возвращает Count
```

<a id="sym-1428996"></a>

## UFoliageStatistics::FoliageOverlappingBoxCount

Source/Runtime/Foliage/Private/FoliageStatistics.cpp, строка 47 · function

```
int32 UFoliageStatistics::FoliageOverlappingBoxCount(UObject * WorldContextObject,const UStaticMesh * StaticMesh,FBox Box)
```

AST · строки 47–70

```
49 Объявляет — int32 Count = 0;
50 Объявляет — const UObject* Source = Cast<UObject>(StaticMesh);
51 Если (UWorld* World = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull))
53   Цикл — for (TActorIterator<AInstancedFoliageActor> It(World); It; ++It)
55     Объявляет — AInstancedFoliageActor* IFA = *It;
56     Если (IsValid(IFA))
58       Объявляет — TArray<const UFoliageType*> FoliageTypes;
59       Вызывает IFA->GetAllFoliageTypesForSource(Source, FoliageTypes)
61       Перебор — for (const auto Type : FoliageTypes)
63         Обновляет Count операцией += с IFA->GetOverlappingBoxCount(Type, Box)
69 Возвращает Count
```

<a id="sym-1428997"></a>

## UFoliageStatistics::FoliageOverlappingBoxTransforms

Source/Runtime/Foliage/Private/FoliageStatistics.cpp, строка 72 · function

```
void UFoliageStatistics::FoliageOverlappingBoxTransforms(UObject * WorldContextObject,const UStaticMesh * StaticMesh,FBox Box,TArray<FTransform> & OutTransforms)
```

AST · строки 72–92

```
74 Если (UWorld* World = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull))
76   Объявляет — const UObject* Source = Cast<UObject>(StaticMesh);
77   Цикл — for (TActorIterator<AInstancedFoliageActor> It(World); It; ++It)
79     Объявляет — AInstancedFoliageActor* IFA = *It;
80     Если (IsValid(IFA))
82       Объявляет — TArray<const UFoliageType*> FoliageTypes;
83       Вызывает IFA->GetAllFoliageTypesForSource(Source, FoliageTypes)
85       Перебор — for (const auto Type : FoliageTypes)
87         Вызывает IFA->GetOverlappingBoxTransforms(Type, Box, OutTransforms)
```

<a id="sym-1428998"></a>

## UFoliageStatistics::FoliageOverlappingMeshCounts_Debug

Source/Runtime/Foliage/Private/FoliageStatistics.cpp, строка 94 · function

```
void UFoliageStatistics::FoliageOverlappingMeshCounts_Debug(UObject * WorldContextObject,FVector CenterPosition,float Radius,TMap<UStaticMesh *,int32> & OutMeshCounts)
```

AST · строки 94–110

```
96 Если (UWorld* World = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull))
98   Объявляет — const FSphere Sphere(CenterPosition, Radius);
100   Вызывает OutMeshCounts.Reset()
101   Цикл — for (TActorIterator<AInstancedFoliageActor> It(World); It; ++It)
103     Объявляет — AInstancedFoliageActor* IFA = *It;
104     Если (IsValid(IFA))
106       Вызывает IFA->GetOverlappingMeshCounts(Sphere, OutMeshCounts)
```

<a id="sym-1428999"></a>

## FFoliageTypeObject::RefreshInstance

Source/Runtime/Foliage/Private/FoliageTypeObject.cpp, строка 9 · function

```
void FFoliageTypeObject::RefreshInstance()
```

AST · строки 9–29

```
12 Записывает в TypeInstance значение nullptr
15 Если (auto FoliageTypeAsAsset = Cast<UFoliageType>(FoliageTypeObject))
17   Записывает в bIsAsset значение true
18   Записывает в TypeInstance значение FoliageTypeAsAsset
20 Иначе
20   Если (auto FoliageTypeAsBP = Cast<UBlueprint>(FoliageTypeObject))
23     Если (FoliageTypeAsBP->ParentClass->IsChildOf<UFoliageType_InstancedStaticMesh>())
25       Записывает в bIsAsset значение false
26       Записывает в TypeInstance значение NewObject<UFoliageType_InstancedStaticMesh>(GetTransientPackage(), *FoliageTypeAsBP->GeneratedClass, NAME_None, RF_Transactional)
```

<a id="sym-1429000"></a>

## FFoliageTypeObject::GetInstance

Source/Runtime/Foliage/Private/FoliageTypeObject.cpp, строка 31 · function

```
const UFoliageType * FFoliageTypeObject::GetInstance()
```

AST · строки 31–40

```
33 Если (!TypeInstance)
36   Вызывает RefreshInstance()
39 Возвращает TypeInstance
```

