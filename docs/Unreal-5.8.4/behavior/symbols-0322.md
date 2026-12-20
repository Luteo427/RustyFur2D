# Записи 321001–322000

[По модулям](README.md) · [Предыдущий том](symbols-0321.md) · [Следующий том](symbols-0323.md)

<a id="sym-321001"></a>

## FRuntimeTelemetryModule::StartupModule

Plugins/Experimental/RuntimeTelemetry/Source/Public/RuntimeTelemetryModule.h, строка 14 · prototype

```
UE_API void FRuntimeTelemetryModule::StartupModule()
```

[Разбор связанной реализации](symbols-0321.md#sym-320991)

Комментарий исходника

```
IModuleInterface
```

<a id="sym-321002"></a>

## FRuntimeTelemetryModule::ShutdownModule

Plugins/Experimental/RuntimeTelemetry/Source/Public/RuntimeTelemetryModule.h, строка 15 · prototype

```
UE_API void FRuntimeTelemetryModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0321.md#sym-320992)

<a id="sym-321003"></a>

## FScreenReaderAnnouncementInfo::FScreenReaderAnnouncementInfo

Plugins/Experimental/ScreenReader/Source/ScreenReader/Private/Announcement/ScreenReaderAnnouncement.cpp, строка 6 · function

```
FScreenReaderAnnouncementInfo::FScreenReaderAnnouncementInfo(bool bInShouldQueue,bool bInInterruptable,EScreenReaderAnnouncementPriority InPriority)
```

AST · строки 6–13

```
7 Инициализирует — : bShouldQueue( bInShouldQueue) , bInterruptable(bInInterruptable) , Priority(InPriority) , Timestamp(FPlatformTime::Seconds())
11 Пустое тело функции.
```

<a id="sym-321004"></a>

## FScreenReaderAnnouncementInfo::ToString

Plugins/Experimental/ScreenReader/Source/ScreenReader/Private/Announcement/ScreenReaderAnnouncement.cpp, строка 15 · function

```
FString FScreenReaderAnnouncementInfo::ToString() const
```

AST · строки 15–44

```
17 Объявляет — TStringBuilder<128> Builder;
18 Вызывает Builder.Append(TEXT("Announcement info: Should queue = "))
19 Объявляет — const FString ShouldQueueValue = ShouldQueue() ? "true" : "false";
20 Вызывает Builder.Append(ShouldQueueValue)
21 Вызывает Builder.Append(TEXT(". Is interruptable = "))
22 Объявляет — const FString IsInterruptableValue = IsInterruptable() ? "true" : "false";
23 Вызывает Builder.Append(IsInterruptableValue)
24 Вызывает Builder.Append(TEXT(". Priority = "))
25 Выбор ветви — switch (GetPriority())
27   Ветка EScreenReaderAnnouncementPriority::High
28     Вызывает Builder.Append(TEXT("High."))
29     Выходит из ближайшего цикла или switch — break;
30   Ветка EScreenReaderAnnouncementPriority::Medium
31     Вызывает Builder.Append(TEXT("Medium"))
32     Выходит из ближайшего цикла или switch — break;
33   Ветка EScreenReaderAnnouncementPriority::Low
34     Вызывает Builder.Append(TEXT("Low"))
35     Выходит из ближайшего цикла или switch — break;
36   Ветка default
37     Вызывает UE_LOGF(LogScreenReaderAnnouncement, Error, "Unknown priorityannouncement priority level.")
38     Выходит из ближайшего цикла или switch — break;
40 Вызывает Builder.Append(TEXT(". Timestamp = "))
43 Возвращает Builder.ToString()
```

<a id="sym-321005"></a>

## FScreenReaderAnnouncement::FScreenReaderAnnouncement

Plugins/Experimental/ScreenReader/Source/ScreenReader/Private/Announcement/ScreenReaderAnnouncement.cpp, строка 46 · function

```
FScreenReaderAnnouncement::FScreenReaderAnnouncement(FString InAnnouncementString,FScreenReaderAnnouncementInfo InAnnouncementInfo)
```

AST · строки 46–51

```
47 Инициализирует — : AnnouncementString(MoveTemp(InAnnouncementString)) , AnnouncementInfo(MoveTemp(InAnnouncementInfo))
49 Пустое тело функции.
```

<a id="sym-321006"></a>

## FScreenReaderAnnouncement::ToString

Plugins/Experimental/ScreenReader/Source/ScreenReader/Private/Announcement/ScreenReaderAnnouncement.cpp, строка 53 · function

```
FString FScreenReaderAnnouncement::ToString() const
```

AST · строки 53–61

```
55 Объявляет — TStringBuilder<256> Builder;
56 Вызывает Builder.Append(TEXT("AnnouncementString = "))
57 Вызывает Builder.Append(GetAnnouncementString())
58 Вызывает Builder.Append(TEXT(". \n"))
59 Вызывает Builder.Append(GetAnnouncementInfo().ToString())
60 Возвращает Builder.ToString()
```

<a id="sym-321007"></a>

## FScreenReaderAnnouncementChannel::FScreenReaderAnnouncementChannel

Plugins/Experimental/ScreenReader/Source/ScreenReader/Private/Announcement/ScreenReaderAnnouncementChannel.cpp, строка 14 · function

```
FScreenReaderAnnouncementChannel::FScreenReaderAnnouncementChannel(const TSharedRef<FTextToSpeechBase> & InTextToSpeech)
```

AST · строки 14–18

```
15 Инициализирует — : TextToSpeech(InTextToSpeech)
17 Вызывает InTextToSpeech->SetTextToSpeechFinishedSpeakingDelegate(FTextToSpeechBase::FOnTextToSpeechFinishSpeaking::CreateRaw(this, &FScreenReaderAnnouncementChannel::OnTextToSpeechFinishSpeaking))
```

<a id="sym-321008"></a>

## FScreenReaderAnnouncementChannel::~FScreenReaderAnnouncementChannel

Plugins/Experimental/ScreenReader/Source/ScreenReader/Private/Announcement/ScreenReaderAnnouncementChannel.cpp, строка 20 · function

```
FScreenReaderAnnouncementChannel::~FScreenReaderAnnouncementChannel()
```

Передаёт управление Deactivate без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 20–23

```
22 Вызывает Deactivate()
```

<a id="sym-321009"></a>

## FScreenReaderAnnouncementChannel::Activate

Plugins/Experimental/ScreenReader/Source/ScreenReader/Private/Announcement/ScreenReaderAnnouncementChannel.cpp, строка 25 · function

```
void FScreenReaderAnnouncementChannel::Activate()
```

AST · строки 25–29

```
27 Вызывает ClearAllAnnouncements()
28 Вызывает TextToSpeech->Activate()
```

<a id="sym-321010"></a>

## FScreenReaderAnnouncementChannel::Deactivate

Plugins/Experimental/ScreenReader/Source/ScreenReader/Private/Announcement/ScreenReaderAnnouncementChannel.cpp, строка 31 · function

```
void FScreenReaderAnnouncementChannel::Deactivate()
```

AST · строки 31–35

```
33 Вызывает TextToSpeech->Deactivate()
34 Вызывает ClearAllAnnouncements()
```

<a id="sym-321011"></a>

## FScreenReaderAnnouncementChannel::RequestSpeak

Plugins/Experimental/ScreenReader/Source/ScreenReader/Private/Announcement/ScreenReaderAnnouncementChannel.cpp, строка 37 · function

```
FScreenReaderReply FScreenReaderAnnouncementChannel::RequestSpeak(FScreenReaderAnnouncement InAnnouncement)
```

AST · строки 37–74

```
39 Если (InAnnouncement.GetAnnouncementString().IsEmpty() || !TextToSpeech->IsActive())
41   Возвращает FScreenReaderReply::Unhandled()
44 Вызывает UE_LOGF(LogScreenReaderAnnouncement, VeryVerbose, "Requesting to speak announcement %ls.", *InAnnouncement.ToString())
45 Если (IsSpeaking())
47   Вызывает ensureMsgf(!CurrentAnnouncement.GetAnnouncementString().IsEmpty(), TEXT("Channel is Current announcement should have a valid string if announcement is being spoken. Check this algorithm."))
48   Вызывает UE_LOGF(LogScreenReaderAnnouncement, VeryVerbose, "Announcement currently being spoken.")
51   Если (FScreenReaderAnnouncement::CanBeInterruptedBy(CurrentAnnouncement, InAnnouncement, FScreenReaderAnnouncement::FDefaultInterruptionPolicy()))
53     Если (CurrentAnnouncement.GetAnnouncementInfo().ShouldQueue())
55       Вызывает AnnouncementQueue.HeapPush(MoveTemp(CurrentAnnouncement), FScreenReaderAnnouncement::FDefaultComparator())
57     Записывает в CurrentAnnouncement значение MoveTemp(InAnnouncement)
58     Вызывает TextToSpeech->Speak(CurrentAnnouncement.GetAnnouncementString())
60   Иначе
60     Если (InAnnouncement.GetAnnouncementInfo().ShouldQueue())
62       Вызывает AnnouncementQueue.HeapPush(MoveTemp(InAnnouncement), FScreenReaderAnnouncement::FDefaultComparator())
65 Иначе
67   Вызывает ensureMsgf(CurrentAnnouncement.GetAnnouncementString().IsEmpty(), TEXT("No announcement is being spoken, but current announcement has a valid string. Check your algorithm."))
68   Вызывает UE_LOGF(LogScreenReaderAnnouncement, VeryVerbose, "Nothing being spoken. Speaking immediately.")
70   Записывает в CurrentAnnouncement значение MoveTemp(InAnnouncement)
71   Вызывает TextToSpeech->Speak(CurrentAnnouncement.GetAnnouncementString())
73 Возвращает FScreenReaderReply::Handled()
```

<a id="sym-321012"></a>

## FScreenReaderAnnouncementChannel::StopSpeaking

Plugins/Experimental/ScreenReader/Source/ScreenReader/Private/Announcement/ScreenReaderAnnouncementChannel.cpp, строка 76 · function

```
FScreenReaderReply FScreenReaderAnnouncementChannel::StopSpeaking()
```

AST · строки 76–80

```
78 Вызывает TextToSpeech->StopSpeaking()
79 Возвращает FScreenReaderReply::Handled()
```

<a id="sym-321013"></a>

## FScreenReaderAnnouncementChannel::IsSpeaking

Plugins/Experimental/ScreenReader/Source/ScreenReader/Private/Announcement/ScreenReaderAnnouncementChannel.cpp, строка 82 · function

```
bool FScreenReaderAnnouncementChannel::IsSpeaking() const
```

Возвращает результат TextToSpeech->IsSpeaking без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 82–85

```
84 Возвращает TextToSpeech->IsSpeaking()
```

<a id="sym-321014"></a>

## FScreenReaderAnnouncementChannel::ClearAllAnnouncements

Plugins/Experimental/ScreenReader/Source/ScreenReader/Private/Announcement/ScreenReaderAnnouncementChannel.cpp, строка 87 · function

```
FScreenReaderReply FScreenReaderAnnouncementChannel::ClearAllAnnouncements()
```

AST · строки 87–94

```
89 Записывает в CurrentAnnouncement значение FScreenReaderAnnouncement()
90 Вызывает AnnouncementQueue.Empty()
91 Вызывает ensure(CurrentAnnouncement.GetAnnouncementString().IsEmpty())
92 Вызывает ensure(AnnouncementQueue.Num() == 0)
93 Возвращает FScreenReaderReply::Handled()
```

<a id="sym-321015"></a>

## FScreenReaderAnnouncementChannel::RequestSpeakWidget

Plugins/Experimental/ScreenReader/Source/ScreenReader/Private/Announcement/ScreenReaderAnnouncementChannel.cpp, строка 96 · function

```
FScreenReaderReply FScreenReaderAnnouncementChannel::RequestSpeakWidget(const TSharedRef<IAccessibleWidget> & InWidget)
```

AST · строки 96–100

```
98 Объявляет — FString WidgetAnnouncement = ScreenReaderAnnouncementChannel_Private::WidgetAnnouncementBuilder.BuildWidgetAnnouncement(InWidget);
99 Возвращает RequestSpeak(FScreenReaderAnnouncement(WidgetAnnouncement, FScreenReaderAnnouncementInfo::DefaultWidgetAnnouncement()))
```

<a id="sym-321016"></a>

## FScreenReaderAnnouncementChannel::GetSpeechVolume

Plugins/Experimental/ScreenReader/Source/ScreenReader/Private/Announcement/ScreenReaderAnnouncementChannel.cpp, строка 102 · function

```
float FScreenReaderAnnouncementChannel::GetSpeechVolume() const
```

Возвращает результат TextToSpeech->GetVolume без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 102–105

```
104 Возвращает TextToSpeech->GetVolume()
```

<a id="sym-321017"></a>

## FScreenReaderAnnouncementChannel::SetSpeechVolume

Plugins/Experimental/ScreenReader/Source/ScreenReader/Private/Announcement/ScreenReaderAnnouncementChannel.cpp, строка 107 · function

```
FScreenReaderReply FScreenReaderAnnouncementChannel::SetSpeechVolume(float InVolume)
```

AST · строки 107–112

```
110 Вызывает TextToSpeech->SetVolume(InVolume)
111 Возвращает FScreenReaderReply::Handled()
```

<a id="sym-321018"></a>

## FScreenReaderAnnouncementChannel::GetSpeechRate

Plugins/Experimental/ScreenReader/Source/ScreenReader/Private/Announcement/ScreenReaderAnnouncementChannel.cpp, строка 114 · function

```
float FScreenReaderAnnouncementChannel::GetSpeechRate() const
```

Возвращает результат TextToSpeech->GetRate без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 114–117

```
116 Возвращает TextToSpeech->GetRate()
```

<a id="sym-321019"></a>

## FScreenReaderAnnouncementChannel::SetSpeechRate

Plugins/Experimental/ScreenReader/Source/ScreenReader/Private/Announcement/ScreenReaderAnnouncementChannel.cpp, строка 119 · function

```
FScreenReaderReply FScreenReaderAnnouncementChannel::SetSpeechRate(float InRate)
```

AST · строки 119–124

```
122 Вызывает TextToSpeech->SetRate(InRate)
123 Возвращает FScreenReaderReply::Handled()
```

<a id="sym-321020"></a>

## FScreenReaderAnnouncementChannel::MuteSpeech

Plugins/Experimental/ScreenReader/Source/ScreenReader/Private/Announcement/ScreenReaderAnnouncementChannel.cpp, строка 126 · function

```
FScreenReaderReply FScreenReaderAnnouncementChannel::MuteSpeech()
```

AST · строки 126–130

```
128 Вызывает TextToSpeech->Mute()
129 Возвращает FScreenReaderReply::Handled()
```

<a id="sym-321021"></a>

## FScreenReaderAnnouncementChannel::UnmuteSpeech

Plugins/Experimental/ScreenReader/Source/ScreenReader/Private/Announcement/ScreenReaderAnnouncementChannel.cpp, строка 132 · function

```
FScreenReaderReply FScreenReaderAnnouncementChannel::UnmuteSpeech()
```

AST · строки 132–136

```
134 Вызывает TextToSpeech->Unmute()
135 Возвращает FScreenReaderReply::Handled()
```

<a id="sym-321022"></a>

## FScreenReaderAnnouncementChannel::IsSpeechMuted

Plugins/Experimental/ScreenReader/Source/ScreenReader/Private/Announcement/ScreenReaderAnnouncementChannel.cpp, строка 138 · function

```
bool FScreenReaderAnnouncementChannel::IsSpeechMuted() const
```

Возвращает результат TextToSpeech->IsMuted без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 138–141

```
140 Возвращает TextToSpeech->IsMuted()
```

<a id="sym-321023"></a>

## FScreenReaderAnnouncementChannel::OnTextToSpeechFinishSpeaking

Plugins/Experimental/ScreenReader/Source/ScreenReader/Private/Announcement/ScreenReaderAnnouncementChannel.cpp, строка 143 · function

```
void FScreenReaderAnnouncementChannel::OnTextToSpeechFinishSpeaking()
```

AST · строки 143–156

```
146 Записывает в CurrentAnnouncement значение FScreenReaderAnnouncement()
148 Если (AnnouncementQueue.Num() > 0)
150   Вызывает UE_LOGF(LogScreenReaderAnnouncement, VeryVerbose, "Announcing next queued announcement.")
152   Объявляет — FScreenReaderAnnouncement NextAnnouncement;
153   Вызывает AnnouncementQueue.HeapPop(NextAnnouncement, FScreenReaderAnnouncement::FDefaultComparator())
154   Вызывает RequestSpeak(MoveTemp(NextAnnouncement))
```

<a id="sym-321024"></a>

## FScreenReaderWidgetAnnouncementBuilder::BuildWidgetAnnouncement

Plugins/Experimental/ScreenReader/Source/ScreenReader/Private/Announcement/ScreenReaderWidgetAnnouncementBuilder.cpp, строка 36 · function

```
FString FScreenReaderWidgetAnnouncementBuilder::BuildWidgetAnnouncement(const TSharedRef<IAccessibleWidget> & InWidget)
```

AST · строки 36–53

```
40 Объявляет — TStringBuilder<256> Announcement;
41 Вызывает Announcement.Append(BuildLabel(InWidget))
42 Вызывает Announcement.Append(TEXT(", "))
43 Вызывает Announcement.Append(BuildValue(InWidget))
44 Вызывает Announcement.Append(TEXT(", "))
45 Вызывает Announcement.Append(BuildRole(InWidget))
46 Вызывает Announcement.Append(TEXT(". "))
47 Вызывает Announcement.Append(BuildHelpText(InWidget))
48 Вызывает Announcement.Append(TEXT(". "))
49 Вызывает Announcement.Append(BuildInteractionDescription(InWidget))
50 Вызывает Announcement.Append(TEXT("."))
52 Возвращает Announcement.ToString()
```

<a id="sym-321025"></a>

## FScreenReaderWidgetAnnouncementBuilder::BuildLabel

Plugins/Experimental/ScreenReader/Source/ScreenReader/Private/Announcement/ScreenReaderWidgetAnnouncementBuilder.cpp, строка 55 · function

```
FString FScreenReaderWidgetAnnouncementBuilder::BuildLabel(const TSharedRef<IAccessibleWidget> & InWidget) const
```

Возвращает результат InWidget->GetWidgetName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–58

```
57 Возвращает InWidget->GetWidgetName()
```

<a id="sym-321026"></a>

## FScreenReaderWidgetAnnouncementBuilder::BuildRole

Plugins/Experimental/ScreenReader/Source/ScreenReader/Private/Announcement/ScreenReaderWidgetAnnouncementBuilder.cpp, строка 60 · function

```
FString FScreenReaderWidgetAnnouncementBuilder::BuildRole(const TSharedRef<IAccessibleWidget> & InWidget) const
```

AST · строки 60–65

```
62 Объявляет — static const FText UnknownAccessibleRole = LOCTEXT("ControlTypeUnknown", "Unknown");
63 Объявляет — const FText* LocalizedAccessibleRole = FScreenReaderWidgetAnnouncementBuilder::WidgetTypeToAccessibleRoleMap.Find(InWidget->GetWidgetType());
64 Возвращает LocalizedAccessibleRole ? LocalizedAccessibleRole->ToString() : UnknownAccessibleRole .ToString()
```

<a id="sym-321027"></a>

## FScreenReaderWidgetAnnouncementBuilder::BuildValue

Plugins/Experimental/ScreenReader/Source/ScreenReader/Private/Announcement/ScreenReaderWidgetAnnouncementBuilder.cpp, строка 67 · function

```
FString FScreenReaderWidgetAnnouncementBuilder::BuildValue(const TSharedRef<IAccessibleWidget> & InWidget) const
```

AST · строки 67–104

```
69 Если (!InWidget->AsProperty())
71   Возвращает FString()
73 Выбор ветви — switch (InWidget->GetWidgetType())
75   Ветка EAccessibleWidgetType::CheckBox
77     Если (InWidget->AsActivatable()->GetCheckedState())
79       Объявляет — static const FText CheckedState= LOCTEXT("CheckBoxChecked", "Checked");
80       Возвращает CheckedState.ToString()
82     Иначе
84       Объявляет — static const FText UncheckedState = LOCTEXT("CheckBoxUnchecked", "Unchecked");
85       Возвращает UncheckedState.ToString()
88   Ветка EAccessibleWidgetType::TextEdit
91     Если (!InWidget->AsProperty()->IsPassword())
93       Возвращает InWidget->AsProperty()->GetValue()
95     Иначе
97       Объявляет — static const FText PasswordHidden= LOCTEXT("TextFieldPasswordHidden", "Hidden");
98       Возвращает PasswordHidden.ToString()
101   Ветка default
102     Возвращает InWidget->AsProperty()->GetValue()
```

<a id="sym-321028"></a>

## FScreenReaderWidgetAnnouncementBuilder::BuildHelpText

Plugins/Experimental/ScreenReader/Source/ScreenReader/Private/Announcement/ScreenReaderWidgetAnnouncementBuilder.cpp, строка 106 · function

```
FString FScreenReaderWidgetAnnouncementBuilder::BuildHelpText(const TSharedRef<IAccessibleWidget> & InWidget) const
```

Возвращает результат InWidget->GetHelpText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 106–109

```
108 Возвращает InWidget->GetHelpText()
```

<a id="sym-321029"></a>

## FScreenReaderWidgetAnnouncementBuilder::BuildInteractionDescription

Plugins/Experimental/ScreenReader/Source/ScreenReader/Private/Announcement/ScreenReaderWidgetAnnouncementBuilder.cpp, строка 110 · function

```
FString FScreenReaderWidgetAnnouncementBuilder::BuildInteractionDescription(const TSharedRef<IAccessibleWidget> & InWidget) const
```

AST · строки 110–114

```
112 Объявляет — const FText* LocalizedInteractionDescription = FScreenReaderWidgetAnnouncementBuilder::WidgetTypeToInteractionDescriptionMap.Find(InWidget->GetWidgetType());
113 Возвращает LocalizedInteractionDescription ? LocalizedInteractionDescription->ToString() : FString()
```

<a id="sym-321030"></a>

## FScreenReaderWidgetAnnouncementBuilder::FScreenReaderWidgetAnnouncementBuilder

Plugins/Experimental/ScreenReader/Source/ScreenReader/Private/Announcement/ScreenReaderWidgetAnnouncementBuilder.h, строка 13 · prototype

```
FScreenReaderWidgetAnnouncementBuilder::FScreenReaderWidgetAnnouncementBuilder()
```

Явное объявление · строки 13–13

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-321031"></a>

## FScreenReaderWidgetAnnouncementBuilder::~FScreenReaderWidgetAnnouncementBuilder

Plugins/Experimental/ScreenReader/Source/ScreenReader/Private/Announcement/ScreenReaderWidgetAnnouncementBuilder.h, строка 14 · prototype

```
FScreenReaderWidgetAnnouncementBuilder::~FScreenReaderWidgetAnnouncementBuilder()
```

Явное объявление · строки 14–14

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-321032"></a>

## FScreenReaderWidgetAnnouncementBuilder::BuildWidgetAnnouncement

Plugins/Experimental/ScreenReader/Source/ScreenReader/Private/Announcement/ScreenReaderWidgetAnnouncementBuilder.h, строка 15 · prototype

```
FString FScreenReaderWidgetAnnouncementBuilder::BuildWidgetAnnouncement(const TSharedRef<IAccessibleWidget> & InWidget)
```

[Разбор связанной реализации](symbols-0322.md#sym-321024)

<a id="sym-321033"></a>

## FScreenReaderWidgetAnnouncementBuilder::BuildLabel

Plugins/Experimental/ScreenReader/Source/ScreenReader/Private/Announcement/ScreenReaderWidgetAnnouncementBuilder.h, строка 18 · prototype

```
FString FScreenReaderWidgetAnnouncementBuilder::BuildLabel(const TSharedRef<IAccessibleWidget> & InWidget) const
```

[Разбор связанной реализации](symbols-0322.md#sym-321025)

<a id="sym-321034"></a>

## FScreenReaderWidgetAnnouncementBuilder::BuildRole

Plugins/Experimental/ScreenReader/Source/ScreenReader/Private/Announcement/ScreenReaderWidgetAnnouncementBuilder.h, строка 19 · prototype

```
FString FScreenReaderWidgetAnnouncementBuilder::BuildRole(const TSharedRef<IAccessibleWidget> & InWidget) const
```

[Разбор связанной реализации](symbols-0322.md#sym-321026)

<a id="sym-321035"></a>

## FScreenReaderWidgetAnnouncementBuilder::BuildValue

Plugins/Experimental/ScreenReader/Source/ScreenReader/Private/Announcement/ScreenReaderWidgetAnnouncementBuilder.h, строка 20 · prototype

```
FString FScreenReaderWidgetAnnouncementBuilder::BuildValue(const TSharedRef<IAccessibleWidget> & InWidget) const
```

[Разбор связанной реализации](symbols-0322.md#sym-321027)

<a id="sym-321036"></a>

## FScreenReaderWidgetAnnouncementBuilder::BuildHelpText

Plugins/Experimental/ScreenReader/Source/ScreenReader/Private/Announcement/ScreenReaderWidgetAnnouncementBuilder.h, строка 21 · prototype

```
FString FScreenReaderWidgetAnnouncementBuilder::BuildHelpText(const TSharedRef<IAccessibleWidget> & InWidget) const
```

[Разбор связанной реализации](symbols-0322.md#sym-321028)

<a id="sym-321037"></a>

## FScreenReaderWidgetAnnouncementBuilder::BuildInteractionDescription

Plugins/Experimental/ScreenReader/Source/ScreenReader/Private/Announcement/ScreenReaderWidgetAnnouncementBuilder.h, строка 22 · prototype

```
FString FScreenReaderWidgetAnnouncementBuilder::BuildInteractionDescription(const TSharedRef<IAccessibleWidget> & InWidget) const
```

[Разбор связанной реализации](symbols-0322.md#sym-321029)

<a id="sym-321038"></a>

## FScreenReaderApplicationMessageHandlerBase::FScreenReaderApplicationMessageHandlerBase

Plugins/Experimental/ScreenReader/Source/ScreenReader/Private/GenericPlatform/ScreenReaderApplicationMessageHandlerBase.cpp, строка 5 · function

```
FScreenReaderApplicationMessageHandlerBase::FScreenReaderApplicationMessageHandlerBase(const TSharedRef<FGenericApplicationMessageHandler> & InTargetMessageHandler,FScreenReaderBase & InOwningScreenReader)
```

AST · строки 5–12

```
6 Инициализирует — : OwningScreenReader(InOwningScreenReader) , TargetMessageHandler(InTargetMessageHandler) , bProcessMouseInput(false) , bProcessKeyInput(true)
10 Пустое тело функции.
```

<a id="sym-321039"></a>

## FScreenReaderApplicationMessageHandlerBase::ShouldProcessUserInputMessages

Plugins/Experimental/ScreenReader/Source/ScreenReader/Private/GenericPlatform/ScreenReaderApplicationMessageHandlerBase.cpp, строка 15 · function

```
bool FScreenReaderApplicationMessageHandlerBase::ShouldProcessUserInputMessages(const TSharedPtr<FGenericWindow> & PlatformWindow) const
```

Возвращает результат TargetMessageHandler->ShouldProcessUserInputMessages с аргументами PlatformWindow. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 15–18

```
17 Возвращает TargetMessageHandler->ShouldProcessUserInputMessages(PlatformWindow)
```

<a id="sym-321040"></a>

## FScreenReaderApplicationMessageHandlerBase::OnKeyChar

Plugins/Experimental/ScreenReader/Source/ScreenReader/Private/GenericPlatform/ScreenReaderApplicationMessageHandlerBase.cpp, строка 20 · function

```
bool FScreenReaderApplicationMessageHandlerBase::OnKeyChar(const TCHAR Character,const bool IsRepeat)
```

Возвращает результат TargetMessageHandler->OnKeyChar с аргументами Character, IsRepeat. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–23

```
22 Возвращает TargetMessageHandler->OnKeyChar(Character, IsRepeat)
```

<a id="sym-321041"></a>

## FScreenReaderApplicationMessageHandlerBase::OnKeyDown

Plugins/Experimental/ScreenReader/Source/ScreenReader/Private/GenericPlatform/ScreenReaderApplicationMessageHandlerBase.cpp, строка 25 · function

```
bool FScreenReaderApplicationMessageHandlerBase::OnKeyDown(const int32 KeyCode,const uint32 CharacterCode,const bool IsRepeat)
```

Возвращает результат TargetMessageHandler->OnKeyDown с аргументами KeyCode, CharacterCode, IsRepeat. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–28

```
27 Возвращает TargetMessageHandler->OnKeyDown(KeyCode, CharacterCode, IsRepeat)
```

<a id="sym-321042"></a>

## FScreenReaderApplicationMessageHandlerBase::OnKeyUp

Plugins/Experimental/ScreenReader/Source/ScreenReader/Private/GenericPlatform/ScreenReaderApplicationMessageHandlerBase.cpp, строка 30 · function

```
bool FScreenReaderApplicationMessageHandlerBase::OnKeyUp(const int32 KeyCode,const uint32 CharacterCode,const bool IsRepeat)
```

Возвращает результат TargetMessageHandler->OnKeyUp с аргументами KeyCode, CharacterCode, IsRepeat. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–33

```
32 Возвращает TargetMessageHandler->OnKeyUp(KeyCode, CharacterCode, IsRepeat)
```

<a id="sym-321043"></a>

## FScreenReaderApplicationMessageHandlerBase::OnMouseDown

Plugins/Experimental/ScreenReader/Source/ScreenReader/Private/GenericPlatform/ScreenReaderApplicationMessageHandlerBase.cpp, строка 35 · function

```
bool FScreenReaderApplicationMessageHandlerBase::OnMouseDown(const TSharedPtr<FGenericWindow> & Window,const EMouseButtons::Type Button)
```

Возвращает результат TargetMessageHandler->OnMouseDown с аргументами Window, Button. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–38

```
37 Возвращает TargetMessageHandler->OnMouseDown(Window, Button)
```

<a id="sym-321044"></a>

## FScreenReaderApplicationMessageHandlerBase::OnMouseDown

Plugins/Experimental/ScreenReader/Source/ScreenReader/Private/GenericPlatform/ScreenReaderApplicationMessageHandlerBase.cpp, строка 40 · function

```
bool FScreenReaderApplicationMessageHandlerBase::OnMouseDown(const TSharedPtr<FGenericWindow> & Window,const EMouseButtons::Type Button,const FVector2D CursorPos)
```

Возвращает результат TargetMessageHandler->OnMouseDown с аргументами Window, Button, CursorPos. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–43

```
42 Возвращает TargetMessageHandler->OnMouseDown(Window, Button, CursorPos)
```

<a id="sym-321045"></a>

## FScreenReaderApplicationMessageHandlerBase::OnMouseUp

Plugins/Experimental/ScreenReader/Source/ScreenReader/Private/GenericPlatform/ScreenReaderApplicationMessageHandlerBase.cpp, строка 45 · function

```
bool FScreenReaderApplicationMessageHandlerBase::OnMouseUp(const EMouseButtons::Type Button)
```

Возвращает результат TargetMessageHandler->OnMouseUp с аргументами Button. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–48

```
47 Возвращает TargetMessageHandler->OnMouseUp(Button)
```

<a id="sym-321046"></a>

## FScreenReaderApplicationMessageHandlerBase::OnMouseUp

Plugins/Experimental/ScreenReader/Source/ScreenReader/Private/GenericPlatform/ScreenReaderApplicationMessageHandlerBase.cpp, строка 50 · function

```
bool FScreenReaderApplicationMessageHandlerBase::OnMouseUp(const EMouseButtons::Type Button,const FVector2D CursorPos)
```

Возвращает результат TargetMessageHandler->OnMouseUp с аргументами Button, CursorPos. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 50–53

```
52 Возвращает TargetMessageHandler->OnMouseUp(Button, CursorPos)
```

<a id="sym-321047"></a>

## FScreenReaderApplicationMessageHandlerBase::OnMouseDoubleClick

Plugins/Experimental/ScreenReader/Source/ScreenReader/Private/GenericPlatform/ScreenReaderApplicationMessageHandlerBase.cpp, строка 55 · function

```
bool FScreenReaderApplicationMessageHandlerBase::OnMouseDoubleClick(const TSharedPtr<FGenericWindow> & Window,const EMouseButtons::Type Button)
```

Возвращает результат TargetMessageHandler->OnMouseDoubleClick с аргументами Window, Button. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–58

```
57 Возвращает TargetMessageHandler->OnMouseDoubleClick(Window, Button)
```

<a id="sym-321048"></a>

## FScreenReaderApplicationMessageHandlerBase::OnMouseDoubleClick

Plugins/Experimental/ScreenReader/Source/ScreenReader/Private/GenericPlatform/ScreenReaderApplicationMessageHandlerBase.cpp, строка 60 · function

```
bool FScreenReaderApplicationMessageHandlerBase::OnMouseDoubleClick(const TSharedPtr<FGenericWindow> & Window,const EMouseButtons::Type Button,const FVector2D CursorPos)
```

Возвращает результат TargetMessageHandler->OnMouseDoubleClick с аргументами Window, Button, CursorPos. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 60–63

```
62 Возвращает TargetMessageHandler->OnMouseDoubleClick(Window, Button, CursorPos)
```

<a id="sym-321049"></a>

## FScreenReaderApplicationMessageHandlerBase::OnMouseWheel

Plugins/Experimental/ScreenReader/Source/ScreenReader/Private/GenericPlatform/ScreenReaderApplicationMessageHandlerBase.cpp, строка 65 · function

```
bool FScreenReaderApplicationMessageHandlerBase::OnMouseWheel(const float Delta)
```

Возвращает результат TargetMessageHandler->OnMouseWheel с аргументами Delta. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 65–68

```
67 Возвращает TargetMessageHandler->OnMouseWheel(Delta)
```

<a id="sym-321050"></a>

## FScreenReaderApplicationMessageHandlerBase::OnMouseWheel

Plugins/Experimental/ScreenReader/Source/ScreenReader/Private/GenericPlatform/ScreenReaderApplicationMessageHandlerBase.cpp, строка 70 · function

```
bool FScreenReaderApplicationMessageHandlerBase::OnMouseWheel(const float Delta,const FVector2D CursorPos)
```

Возвращает результат TargetMessageHandler->OnMouseWheel с аргументами Delta, CursorPos. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 70–73

```
72 Возвращает TargetMessageHandler->OnMouseWheel(Delta, CursorPos)
```

<a id="sym-321051"></a>

## FScreenReaderApplicationMessageHandlerBase::OnMouseMove

Plugins/Experimental/ScreenReader/Source/ScreenReader/Private/GenericPlatform/ScreenReaderApplicationMessageHandlerBase.cpp, строка 75 · function

```
bool FScreenReaderApplicationMessageHandlerBase::OnMouseMove()
```

Возвращает результат TargetMessageHandler->OnMouseMove без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 75–78

```
77 Возвращает TargetMessageHandler->OnMouseMove()
```

<a id="sym-321052"></a>

## FScreenReaderApplicationMessageHandlerBase::OnRawMouseMove

Plugins/Experimental/ScreenReader/Source/ScreenReader/Private/GenericPlatform/ScreenReaderApplicationMessageHandlerBase.cpp, строка 80 · function

```
bool FScreenReaderApplicationMessageHandlerBase::OnRawMouseMove(const int32 X,const int32 Y)
```

Возвращает результат TargetMessageHandler->OnRawMouseMove с аргументами X, Y. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 80–83

```
82 Возвращает TargetMessageHandler->OnRawMouseMove(X, Y)
```

<a id="sym-321053"></a>

## FScreenReaderApplicationMessageHandlerBase::OnCursorSet

Plugins/Experimental/ScreenReader/Source/ScreenReader/Private/GenericPlatform/ScreenReaderApplicationMessageHandlerBase.cpp, строка 85 · function

```
bool FScreenReaderApplicationMessageHandlerBase::OnCursorSet()
```

Возвращает результат TargetMessageHandler->OnCursorSet без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 85–88

```
87 Возвращает TargetMessageHandler->OnCursorSet()
```

<a id="sym-321054"></a>

## FScreenReaderApplicationMessageHandlerBase::OnControllerAnalog

Plugins/Experimental/ScreenReader/Source/ScreenReader/Private/GenericPlatform/ScreenReaderApplicationMessageHandlerBase.cpp, строка 90 · function

```
bool FScreenReaderApplicationMessageHandlerBase::OnControllerAnalog(FGamepadKeyNames::Type KeyName,FPlatformUserId PlatformUserId,FInputDeviceId InputDeviceId,float AnalogValue)
```

Возвращает результат TargetMessageHandler->OnControllerAnalog с аргументами KeyName, PlatformUserId, InputDeviceId, AnalogValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 90–93

```
92 Возвращает TargetMessageHandler->OnControllerAnalog(KeyName, PlatformUserId, InputDeviceId, AnalogValue)
```

<a id="sym-321055"></a>

## FScreenReaderApplicationMessageHandlerBase::OnControllerButtonPressed

Plugins/Experimental/ScreenReader/Source/ScreenReader/Private/GenericPlatform/ScreenReaderApplicationMessageHandlerBase.cpp, строка 95 · function

```
bool FScreenReaderApplicationMessageHandlerBase::OnControllerButtonPressed(FGamepadKeyNames::Type KeyName,FPlatformUserId PlatformUserId,FInputDeviceId InputDeviceId,bool IsRepeat)
```

Возвращает результат TargetMessageHandler->OnControllerButtonPressed с аргументами KeyName, PlatformUserId, InputDeviceId, IsRepeat. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 95–98

```
97 Возвращает TargetMessageHandler->OnControllerButtonPressed(KeyName, PlatformUserId, InputDeviceId, IsRepeat)
```

<a id="sym-321056"></a>

## FScreenReaderApplicationMessageHandlerBase::OnControllerButtonReleased

Plugins/Experimental/ScreenReader/Source/ScreenReader/Private/GenericPlatform/ScreenReaderApplicationMessageHandlerBase.cpp, строка 100 · function

```
bool FScreenReaderApplicationMessageHandlerBase::OnControllerButtonReleased(FGamepadKeyNames::Type KeyName,FPlatformUserId PlatformUserId,FInputDeviceId InputDeviceId,bool IsRepeat)
```

Возвращает результат TargetMessageHandler->OnControllerButtonReleased с аргументами KeyName, PlatformUserId, InputDeviceId, IsRepeat. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 100–103

```
102 Возвращает TargetMessageHandler->OnControllerButtonReleased(KeyName, PlatformUserId, InputDeviceId, IsRepeat)
```

<a id="sym-321057"></a>

## FScreenReaderApplicationMessageHandlerBase::OnBeginGesture

Plugins/Experimental/ScreenReader/Source/ScreenReader/Private/GenericPlatform/ScreenReaderApplicationMessageHandlerBase.cpp, строка 105 · function

```
void FScreenReaderApplicationMessageHandlerBase::OnBeginGesture()
```

Передаёт управление TargetMessageHandler->OnBeginGesture без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 105–108

```
107 Вызывает TargetMessageHandler->OnBeginGesture()
```

<a id="sym-321058"></a>

## FScreenReaderApplicationMessageHandlerBase::OnTouchGesture

Plugins/Experimental/ScreenReader/Source/ScreenReader/Private/GenericPlatform/ScreenReaderApplicationMessageHandlerBase.cpp, строка 110 · function

```
bool FScreenReaderApplicationMessageHandlerBase::OnTouchGesture(EGestureEvent GestureType,const FVector2D & Delta,float WheelDelta,bool bIsDirectionInvertedFromDevice)
```

Возвращает результат TargetMessageHandler->OnTouchGesture с аргументами GestureType, Delta, WheelDelta, bIsDirectionInvertedFromDevice. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 110–113

```
112 Возвращает TargetMessageHandler->OnTouchGesture(GestureType, Delta, WheelDelta, bIsDirectionInvertedFromDevice)
```

<a id="sym-321059"></a>

## FScreenReaderApplicationMessageHandlerBase::OnEndGesture

Plugins/Experimental/ScreenReader/Source/ScreenReader/Private/GenericPlatform/ScreenReaderApplicationMessageHandlerBase.cpp, строка 115 · function

```
void FScreenReaderApplicationMessageHandlerBase::OnEndGesture()
```

Передаёт управление TargetMessageHandler->OnEndGesture без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 115–118

```
117 Вызывает TargetMessageHandler->OnEndGesture()
```

<a id="sym-321060"></a>

## FScreenReaderApplicationMessageHandlerBase::OnTouchStarted

Plugins/Experimental/ScreenReader/Source/ScreenReader/Private/GenericPlatform/ScreenReaderApplicationMessageHandlerBase.cpp, строка 120 · function

```
bool FScreenReaderApplicationMessageHandlerBase::OnTouchStarted(const TSharedPtr<FGenericWindow> & Window,const FVector2D & Location,float Force,int32 TouchIndex,int32 ControllerId)
```

Возвращает результат TargetMessageHandler->OnTouchStarted с аргументами Window, Location, Force, TouchIndex, ControllerId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 120–123

```
122 Возвращает TargetMessageHandler->OnTouchStarted(Window, Location, Force, TouchIndex, ControllerId)
```

<a id="sym-321061"></a>

## FScreenReaderApplicationMessageHandlerBase::OnTouchMoved

Plugins/Experimental/ScreenReader/Source/ScreenReader/Private/GenericPlatform/ScreenReaderApplicationMessageHandlerBase.cpp, строка 125 · function

```
bool FScreenReaderApplicationMessageHandlerBase::OnTouchMoved(const FVector2D & Location,float Force,int32 TouchIndex,int32 ControllerId)
```

Возвращает результат TargetMessageHandler->OnTouchMoved с аргументами Location, Force, TouchIndex, ControllerId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 125–128

```
127 Возвращает TargetMessageHandler->OnTouchMoved(Location, Force, TouchIndex, ControllerId)
```

<a id="sym-321062"></a>

## FScreenReaderApplicationMessageHandlerBase::OnTouchEnded

Plugins/Experimental/ScreenReader/Source/ScreenReader/Private/GenericPlatform/ScreenReaderApplicationMessageHandlerBase.cpp, строка 130 · function

```
bool FScreenReaderApplicationMessageHandlerBase::OnTouchEnded(const FVector2D & Location,int32 TouchIndex,int32 ControllerId)
```

Возвращает результат TargetMessageHandler->OnTouchEnded с аргументами Location, TouchIndex, ControllerId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 130–133

```
132 Возвращает TargetMessageHandler->OnTouchEnded(Location, TouchIndex, ControllerId)
```

<a id="sym-321063"></a>

## FScreenReaderApplicationMessageHandlerBase::OnTouchForceChanged

Plugins/Experimental/ScreenReader/Source/ScreenReader/Private/GenericPlatform/ScreenReaderApplicationMessageHandlerBase.cpp, строка 135 · function

```
bool FScreenReaderApplicationMessageHandlerBase::OnTouchForceChanged(const FVector2D & Location,float Force,int32 TouchIndex,int32 ControllerId)
```

Возвращает результат TargetMessageHandler->OnTouchForceChanged с аргументами Location, Force, TouchIndex, ControllerId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 135–138

```
137 Возвращает TargetMessageHandler->OnTouchForceChanged(Location, Force, TouchIndex, ControllerId)
```

<a id="sym-321064"></a>

## FScreenReaderApplicationMessageHandlerBase::OnTouchFirstMove

Plugins/Experimental/ScreenReader/Source/ScreenReader/Private/GenericPlatform/ScreenReaderApplicationMessageHandlerBase.cpp, строка 140 · function

```
bool FScreenReaderApplicationMessageHandlerBase::OnTouchFirstMove(const FVector2D & Location,float Force,int32 TouchIndex,int32 ControllerId)
```

Возвращает результат TargetMessageHandler->OnTouchFirstMove с аргументами Location, Force, TouchIndex, ControllerId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 140–143

```
142 Возвращает TargetMessageHandler->OnTouchFirstMove(Location, Force, TouchIndex, ControllerId)
```

<a id="sym-321065"></a>

## FScreenReaderApplicationMessageHandlerBase::ShouldSimulateGesture

Plugins/Experimental/ScreenReader/Source/ScreenReader/Private/GenericPlatform/ScreenReaderApplicationMessageHandlerBase.cpp, строка 145 · function

```
void FScreenReaderApplicationMessageHandlerBase::ShouldSimulateGesture(EGestureEvent Gesture,bool bEnable)
```

Возвращает результат TargetMessageHandler->ShouldSimulateGesture с аргументами Gesture, bEnable. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 145–148

```
147 Возвращает TargetMessageHandler->ShouldSimulateGesture(Gesture, bEnable)
```

<a id="sym-321066"></a>

## FScreenReaderApplicationMessageHandlerBase::OnMotionDetected

Plugins/Experimental/ScreenReader/Source/ScreenReader/Private/GenericPlatform/ScreenReaderApplicationMessageHandlerBase.cpp, строка 150 · function

```
bool FScreenReaderApplicationMessageHandlerBase::OnMotionDetected(const FVector & Tilt,const FVector & RotationRate,const FVector & Gravity,const FVector & Acceleration,int32 ControllerId)
```

Возвращает результат TargetMessageHandler->OnMotionDetected с аргументами Tilt, RotationRate, Gravity, Acceleration, ControllerId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 150–153

```
152 Возвращает TargetMessageHandler->OnMotionDetected(Tilt, RotationRate, Gravity, Acceleration, ControllerId)
```

<a id="sym-321067"></a>

## FScreenReaderApplicationMessageHandlerBase::OnSizeChanged

Plugins/Experimental/ScreenReader/Source/ScreenReader/Private/GenericPlatform/ScreenReaderApplicationMessageHandlerBase.cpp, строка 155 · function

```
bool FScreenReaderApplicationMessageHandlerBase::OnSizeChanged(const TSharedRef<FGenericWindow> & Window,const int32 Width,const int32 Height,bool bWasMinimized)
```

Возвращает результат TargetMessageHandler->OnSizeChanged с аргументами Window, Width, Height, bWasMinimized. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 155–158

```
157 Возвращает TargetMessageHandler->OnSizeChanged(Window, Width, Height, bWasMinimized)
```

<a id="sym-321068"></a>

## FScreenReaderApplicationMessageHandlerBase::OnOSPaint

Plugins/Experimental/ScreenReader/Source/ScreenReader/Private/GenericPlatform/ScreenReaderApplicationMessageHandlerBase.cpp, строка 160 · function

```
void FScreenReaderApplicationMessageHandlerBase::OnOSPaint(const TSharedRef<FGenericWindow> & Window)
```

Возвращает результат TargetMessageHandler->OnOSPaint с аргументами Window. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 160–163

```
162 Возвращает TargetMessageHandler->OnOSPaint(Window)
```

<a id="sym-321069"></a>

## FScreenReaderApplicationMessageHandlerBase::GetSizeLimitsForWindow

Plugins/Experimental/ScreenReader/Source/ScreenReader/Private/GenericPlatform/ScreenReaderApplicationMessageHandlerBase.cpp, строка 165 · function

```
FWindowSizeLimits FScreenReaderApplicationMessageHandlerBase::GetSizeLimitsForWindow(const TSharedRef<FGenericWindow> & Window) const
```

Возвращает результат TargetMessageHandler->GetSizeLimitsForWindow с аргументами Window. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 165–168

```
167 Возвращает TargetMessageHandler->GetSizeLimitsForWindow(Window)
```

<a id="sym-321070"></a>

## FScreenReaderApplicationMessageHandlerBase::OnResizingWindow

Plugins/Experimental/ScreenReader/Source/ScreenReader/Private/GenericPlatform/ScreenReaderApplicationMessageHandlerBase.cpp, строка 170 · function

```
void FScreenReaderApplicationMessageHandlerBase::OnResizingWindow(const TSharedRef<FGenericWindow> & Window)
```

Передаёт управление TargetMessageHandler->OnResizingWindow с аргументами Window. Сам вызов записан как отдельная инструкция.

AST · строки 170–173

```
172 Вызывает TargetMessageHandler->OnResizingWindow(Window)
```

<a id="sym-321071"></a>

## FScreenReaderApplicationMessageHandlerBase::BeginReshapingWindow

Plugins/Experimental/ScreenReader/Source/ScreenReader/Private/GenericPlatform/ScreenReaderApplicationMessageHandlerBase.cpp, строка 175 · function

```
bool FScreenReaderApplicationMessageHandlerBase::BeginReshapingWindow(const TSharedRef<FGenericWindow> & Window)
```

Возвращает результат TargetMessageHandler->BeginReshapingWindow с аргументами Window. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 175–178

```
177 Возвращает TargetMessageHandler->BeginReshapingWindow(Window)
```

<a id="sym-321072"></a>

## FScreenReaderApplicationMessageHandlerBase::FinishedReshapingWindow

Plugins/Experimental/ScreenReader/Source/ScreenReader/Private/GenericPlatform/ScreenReaderApplicationMessageHandlerBase.cpp, строка 180 · function

```
void FScreenReaderApplicationMessageHandlerBase::FinishedReshapingWindow(const TSharedRef<FGenericWindow> & Window)
```

Возвращает результат TargetMessageHandler->FinishedReshapingWindow с аргументами Window. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 180–183

```
182 Возвращает TargetMessageHandler->FinishedReshapingWindow(Window)
```

<a id="sym-321073"></a>

## FScreenReaderApplicationMessageHandlerBase::HandleDPIScaleChanged

Plugins/Experimental/ScreenReader/Source/ScreenReader/Private/GenericPlatform/ScreenReaderApplicationMessageHandlerBase.cpp, строка 185 · function

```
void FScreenReaderApplicationMessageHandlerBase::HandleDPIScaleChanged(const TSharedRef<FGenericWindow> & Window)
```

Передаёт управление TargetMessageHandler->HandleDPIScaleChanged с аргументами Window. Сам вызов записан как отдельная инструкция.

AST · строки 185–188

```
187 Вызывает TargetMessageHandler->HandleDPIScaleChanged(Window)
```

<a id="sym-321074"></a>

## FScreenReaderApplicationMessageHandlerBase::OnMovedWindow

Plugins/Experimental/ScreenReader/Source/ScreenReader/Private/GenericPlatform/ScreenReaderApplicationMessageHandlerBase.cpp, строка 190 · function

```
void FScreenReaderApplicationMessageHandlerBase::OnMovedWindow(const TSharedRef<FGenericWindow> & Window,const int32 X,const int32 Y)
```

Передаёт управление TargetMessageHandler->OnMovedWindow с аргументами Window, X, Y. Сам вызов записан как отдельная инструкция.

AST · строки 190–193

```
192 Вызывает TargetMessageHandler->OnMovedWindow(Window, X, Y)
```

<a id="sym-321075"></a>

## FScreenReaderApplicationMessageHandlerBase::OnWindowActivationChanged

Plugins/Experimental/ScreenReader/Source/ScreenReader/Private/GenericPlatform/ScreenReaderApplicationMessageHandlerBase.cpp, строка 195 · function

```
bool FScreenReaderApplicationMessageHandlerBase::OnWindowActivationChanged(const TSharedRef<FGenericWindow> & Window,const EWindowActivation ActivationType)
```

Возвращает результат TargetMessageHandler->OnWindowActivationChanged с аргументами Window, ActivationType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 195–198

```
197 Возвращает TargetMessageHandler->OnWindowActivationChanged(Window, ActivationType)
```

<a id="sym-321076"></a>

## FScreenReaderApplicationMessageHandlerBase::OnApplicationActivationChanged

Plugins/Experimental/ScreenReader/Source/ScreenReader/Private/GenericPlatform/ScreenReaderApplicationMessageHandlerBase.cpp, строка 200 · function

```
bool FScreenReaderApplicationMessageHandlerBase::OnApplicationActivationChanged(const bool IsActive)
```

Возвращает результат TargetMessageHandler->OnApplicationActivationChanged с аргументами IsActive. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 200–203

```
202 Возвращает TargetMessageHandler->OnApplicationActivationChanged(IsActive)
```

<a id="sym-321077"></a>

## FScreenReaderApplicationMessageHandlerBase::OnConvertibleLaptopModeChanged

Plugins/Experimental/ScreenReader/Source/ScreenReader/Private/GenericPlatform/ScreenReaderApplicationMessageHandlerBase.cpp, строка 205 · function

```
bool FScreenReaderApplicationMessageHandlerBase::OnConvertibleLaptopModeChanged()
```

Возвращает результат TargetMessageHandler->OnConvertibleLaptopModeChanged без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 205–208

```
207 Возвращает TargetMessageHandler->OnConvertibleLaptopModeChanged()
```

<a id="sym-321078"></a>

## FScreenReaderApplicationMessageHandlerBase::GetWindowZoneForPoint

Plugins/Experimental/ScreenReader/Source/ScreenReader/Private/GenericPlatform/ScreenReaderApplicationMessageHandlerBase.cpp, строка 210 · function

```
EWindowZone::Type FScreenReaderApplicationMessageHandlerBase::GetWindowZoneForPoint(const TSharedRef<FGenericWindow> & Window,const int32 X,const int32 Y)
```

Возвращает результат TargetMessageHandler->GetWindowZoneForPoint с аргументами Window, X, Y. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 210–213

```
212 Возвращает TargetMessageHandler->GetWindowZoneForPoint(Window, X, Y)
```

<a id="sym-321079"></a>

## FScreenReaderApplicationMessageHandlerBase::OnWindowClose

Plugins/Experimental/ScreenReader/Source/ScreenReader/Private/GenericPlatform/ScreenReaderApplicationMessageHandlerBase.cpp, строка 215 · function

```
void FScreenReaderApplicationMessageHandlerBase::OnWindowClose(const TSharedRef<FGenericWindow> & Window)
```

Передаёт управление TargetMessageHandler->OnWindowClose с аргументами Window. Сам вызов записан как отдельная инструкция.

AST · строки 215–218

```
217 Вызывает TargetMessageHandler->OnWindowClose(Window)
```

<a id="sym-321080"></a>

## FScreenReaderApplicationMessageHandlerBase::OnDragEnterText

Plugins/Experimental/ScreenReader/Source/ScreenReader/Private/GenericPlatform/ScreenReaderApplicationMessageHandlerBase.cpp, строка 220 · function

```
EDropEffect::Type FScreenReaderApplicationMessageHandlerBase::OnDragEnterText(const TSharedRef<FGenericWindow> & Window,const FString & Text)
```

Возвращает результат TargetMessageHandler->OnDragEnterText с аргументами Window, Text. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 220–223

```
222 Возвращает TargetMessageHandler->OnDragEnterText(Window, Text)
```

<a id="sym-321081"></a>

## FScreenReaderApplicationMessageHandlerBase::OnDragEnterFiles

Plugins/Experimental/ScreenReader/Source/ScreenReader/Private/GenericPlatform/ScreenReaderApplicationMessageHandlerBase.cpp, строка 225 · function

```
EDropEffect::Type FScreenReaderApplicationMessageHandlerBase::OnDragEnterFiles(const TSharedRef<FGenericWindow> & Window,const TArray<FString> & Files)
```

Возвращает результат TargetMessageHandler->OnDragEnterFiles с аргументами Window, Files. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 225–228

```
227 Возвращает TargetMessageHandler->OnDragEnterFiles(Window, Files)
```

<a id="sym-321082"></a>

## FScreenReaderApplicationMessageHandlerBase::OnDragEnterExternal

Plugins/Experimental/ScreenReader/Source/ScreenReader/Private/GenericPlatform/ScreenReaderApplicationMessageHandlerBase.cpp, строка 230 · function

```
EDropEffect::Type FScreenReaderApplicationMessageHandlerBase::OnDragEnterExternal(const TSharedRef<FGenericWindow> & Window,const FString & Text,const TArray<FString> & Files)
```

Возвращает результат TargetMessageHandler->OnDragEnterExternal с аргументами Window, Text, Files. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 230–233

```
232 Возвращает TargetMessageHandler->OnDragEnterExternal(Window, Text, Files)
```

<a id="sym-321083"></a>

## FScreenReaderApplicationMessageHandlerBase::OnDragOver

Plugins/Experimental/ScreenReader/Source/ScreenReader/Private/GenericPlatform/ScreenReaderApplicationMessageHandlerBase.cpp, строка 235 · function

```
EDropEffect::Type FScreenReaderApplicationMessageHandlerBase::OnDragOver(const TSharedPtr<FGenericWindow> & Window)
```

Возвращает результат TargetMessageHandler->OnDragOver с аргументами Window. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 235–238

```
237 Возвращает TargetMessageHandler->OnDragOver(Window)
```

<a id="sym-321084"></a>

## FScreenReaderApplicationMessageHandlerBase::OnDragLeave

Plugins/Experimental/ScreenReader/Source/ScreenReader/Private/GenericPlatform/ScreenReaderApplicationMessageHandlerBase.cpp, строка 240 · function

```
void FScreenReaderApplicationMessageHandlerBase::OnDragLeave(const TSharedPtr<FGenericWindow> & Window)
```

Передаёт управление TargetMessageHandler->OnDragLeave с аргументами Window. Сам вызов записан как отдельная инструкция.

AST · строки 240–243

```
242 Вызывает TargetMessageHandler->OnDragLeave(Window)
```

<a id="sym-321085"></a>

## FScreenReaderApplicationMessageHandlerBase::OnDragDrop

Plugins/Experimental/ScreenReader/Source/ScreenReader/Private/GenericPlatform/ScreenReaderApplicationMessageHandlerBase.cpp, строка 245 · function

```
EDropEffect::Type FScreenReaderApplicationMessageHandlerBase::OnDragDrop(const TSharedPtr<FGenericWindow> & Window)
```

Возвращает результат TargetMessageHandler->OnDragDrop с аргументами Window. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 245–248

```
247 Возвращает TargetMessageHandler->OnDragDrop(Window)
```

<a id="sym-321086"></a>

## FScreenReaderApplicationMessageHandlerBase::OnWindowAction

Plugins/Experimental/ScreenReader/Source/ScreenReader/Private/GenericPlatform/ScreenReaderApplicationMessageHandlerBase.cpp, строка 250 · function

```
bool FScreenReaderApplicationMessageHandlerBase::OnWindowAction(const TSharedRef<FGenericWindow> & Window,const EWindowAction::Type InActionType)
```

Возвращает результат TargetMessageHandler->OnWindowAction с аргументами Window, InActionType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 250–253

```
252 Возвращает TargetMessageHandler->OnWindowAction(Window, InActionType)
```

<a id="sym-321087"></a>

## FScreenReaderBase::FScreenReaderBase

Plugins/Experimental/ScreenReader/Source/ScreenReader/Private/GenericPlatform/ScreenReaderBase.cpp, строка 10 · function

```
FScreenReaderBase::FScreenReaderBase(const TSharedRef<GenericApplication> & InPlatformApplication)
```

AST · строки 10–16

```
11 Инициализирует — : ScreenReaderApplicationMessageHandler(MakeShared<FScreenReaderApplicationMessageHandlerBase>(InPlatformApplication->GetMessageHandler(), *this)) , PlatformApplication(InPlatformApplication) , bActive(false)
14 Пустое тело функции.
```

<a id="sym-321088"></a>

## FScreenReaderBase::~FScreenReaderBase

Plugins/Experimental/ScreenReader/Source/ScreenReader/Private/GenericPlatform/ScreenReaderBase.cpp, строка 18 · function

```
FScreenReaderBase::~FScreenReaderBase()
```

AST · строки 18–21

```
19 Пустое тело функции.
```

<a id="sym-321089"></a>

## FScreenReaderBase::Activate

Plugins/Experimental/ScreenReader/Source/ScreenReader/Private/GenericPlatform/ScreenReaderBase.cpp, строка 23 · function

```
void FScreenReaderBase::Activate()
```

AST · строки 23–39

```
25 Если (!IsActive())
27   Вызывает checkf(PlatformApplication.IsValid(), TEXT("Trying to activate the screen reader with an invalid platform aplication."))
28   Вызывает UE_LOGF(LogScreenReader, Verbose, "Activating screen reader.")
31   Вызывает PlatformApplication.Pin()->SetMessageHandler(ScreenReaderApplicationMessageHandler)
32   Объявляет — TSharedRef<FGenericAccessibleMessageHandler> AccessibleMessageHandler = PlatformApplication.Pin()->GetAccessibleMessageHandler();
34   Вызывает AccessibleMessageHandler->UnbindAccessibleEventDelegate()
35   Вызывает AccessibleMessageHandler->SetAccessibleEventDelegate(FGenericAccessibleMessageHandler::FAccessibleEvent::CreateRaw(this, &FScreenReaderBase::OnAccessibleEventRaised))
36   Вызывает OnActivate()
37   Записывает в bActive значение true
```

<a id="sym-321090"></a>

## FScreenReaderBase::Deactivate

Plugins/Experimental/ScreenReader/Source/ScreenReader/Private/GenericPlatform/ScreenReaderBase.cpp, строка 41 · function

```
void FScreenReaderBase::Deactivate()
```

AST · строки 41–53

```
43 Если (IsActive())
45   Вызывает UE_LOGF(LogScreenReader, Verbose, "Deactivating screen reader.")
46   Вызывает OnDeactivate()
47   Объявляет — TSharedRef<FGenericAccessibleMessageHandler> AccessibleMessageHandler = PlatformApplication.Pin()->GetAccessibleMessageHandler();
48   Вызывает AccessibleMessageHandler->UnbindAccessibleEventDelegate()
50   Вызывает PlatformApplication.Pin()->SetMessageHandler(ScreenReaderApplicationMessageHandler->GetTargetMessageHandler())
51   Записывает в bActive значение false
```

<a id="sym-321091"></a>

## FScreenReaderBase::RegisterUser

Plugins/Experimental/ScreenReader/Source/ScreenReader/Private/GenericPlatform/ScreenReaderBase.cpp, строка 55 · function

```
bool FScreenReaderBase::RegisterUser(int32 InUserId)
```

AST · строки 55–61

```
57 Объявляет — FGenericAccessibleUserRegistry& UserRegistry = PlatformApplication.Pin()->GetAccessibleMessageHandler()->GetAccessibleUserRegistry();
59 Объявляет — TSharedRef<FScreenReaderUser> ScreenReaderUser = MakeShared<FScreenReaderUser>(InUserId);
60 Возвращает UserRegistry.RegisterUser(ScreenReaderUser)
```

<a id="sym-321092"></a>

## FScreenReaderBase::UnregisterUser

Plugins/Experimental/ScreenReader/Source/ScreenReader/Private/GenericPlatform/ScreenReaderBase.cpp, строка 63 · function

```
bool FScreenReaderBase::UnregisterUser(int32 InUserId)
```

AST · строки 63–67

```
65 Объявляет — FGenericAccessibleUserRegistry& UserRegistry = PlatformApplication.Pin()->GetAccessibleMessageHandler()->GetAccessibleUserRegistry();
66 Возвращает UserRegistry.UnregisterUser(InUserId)
```

<a id="sym-321093"></a>

## FScreenReaderBase::IsUserRegistered

Plugins/Experimental/ScreenReader/Source/ScreenReader/Private/GenericPlatform/ScreenReaderBase.cpp, строка 69 · function

```
bool FScreenReaderBase::IsUserRegistered(int32 InUserId) const
```

AST · строки 69–73

```
71 Объявляет — const FGenericAccessibleUserRegistry& UserRegistry = PlatformApplication.Pin()->GetAccessibleMessageHandler()->GetAccessibleUserRegistry();
72 Возвращает UserRegistry.IsUserRegistered(InUserId)
```

<a id="sym-321094"></a>

## FScreenReaderBase::UnregisterAllUsers

Plugins/Experimental/ScreenReader/Source/ScreenReader/Private/GenericPlatform/ScreenReaderBase.cpp, строка 75 · function

```
void FScreenReaderBase::UnregisterAllUsers()
```

AST · строки 75–79

```
77 Объявляет — FGenericAccessibleUserRegistry& UserRegistry = PlatformApplication.Pin()->GetAccessibleMessageHandler()->GetAccessibleUserRegistry();
78 Вызывает UserRegistry.UnregisterAllUsers()
```

<a id="sym-321095"></a>

## FScreenReaderBase::GetUserChecked

Plugins/Experimental/ScreenReader/Source/ScreenReader/Private/GenericPlatform/ScreenReaderBase.cpp, строка 81 · function

```
TSharedRef<FScreenReaderUser> FScreenReaderBase::GetUserChecked(int32 InUserId) const
```

AST · строки 81–86

```
83 Объявляет — const FGenericAccessibleUserRegistry& UserRegistry = PlatformApplication.Pin()->GetAccessibleMessageHandler()->GetAccessibleUserRegistry();
84 Вызывает checkf(UserRegistry.IsUserRegistered(InUserId), TEXT("User Id %d is not registered. Did you forget to register the user with RegisterUser()?"), InUserId)
85 Возвращает StaticCastSharedRef<FScreenReaderUser>(UserRegistry.GetUser(InUserId).ToSharedRef())
```

<a id="sym-321096"></a>

## FScreenReaderBase::GetUser

Plugins/Experimental/ScreenReader/Source/ScreenReader/Private/GenericPlatform/ScreenReaderBase.cpp, строка 88 · function

```
TSharedPtr<FScreenReaderUser> FScreenReaderBase::GetUser(int32 InUserId) const
```

AST · строки 88–92

```
90 Объявляет — const FGenericAccessibleUserRegistry& UserRegistry = PlatformApplication.Pin()->GetAccessibleMessageHandler()->GetAccessibleUserRegistry();
91 Возвращает StaticCastSharedPtr<FScreenReaderUser>(UserRegistry.GetUser(InUserId))
```

<a id="sym-321097"></a>

## FScreenReaderUser::FScreenReaderUser

Plugins/Experimental/ScreenReader/Source/ScreenReader/Private/GenericPlatform/ScreenReaderUser.cpp, строка 11 · function

```
FScreenReaderUser::FScreenReaderUser(FAccessibleUserIndex InUserIndex)
```

AST · строки 11–18

```
12 Инициализирует — : FGenericAccessibleUser(InUserIndex) , NavigationPolicy(MakeShared<FScreenReaderDefaultNavigationPolicy>()) , bActive(false)
17 Записывает в AnnouncementChannel значение MakeUnique<FScreenReaderAnnouncementChannel>(ITextToSpeechModule::Get().GetPlatformFactory()->Create())
```

<a id="sym-321098"></a>

## FScreenReaderUser::~FScreenReaderUser

Plugins/Experimental/ScreenReader/Source/ScreenReader/Private/GenericPlatform/ScreenReaderUser.cpp, строка 20 · function

```
FScreenReaderUser::~FScreenReaderUser()
```

Передаёт управление Deactivate без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 20–23

```
22 Вызывает Deactivate()
```

<a id="sym-321099"></a>

## FScreenReaderUser::Activate

Plugins/Experimental/ScreenReader/Source/ScreenReader/Private/GenericPlatform/ScreenReaderUser.cpp, строка 25 · function

```
void FScreenReaderUser::Activate()
```

AST · строки 25–32

```
27 Если (!IsActive())
29   Записывает в bActive значение true
30   Вызывает AnnouncementChannel->Activate()
```

<a id="sym-321100"></a>

## FScreenReaderUser::Deactivate

Plugins/Experimental/ScreenReader/Source/ScreenReader/Private/GenericPlatform/ScreenReaderUser.cpp, строка 34 · function

```
void FScreenReaderUser::Deactivate()
```

AST · строки 34–41

```
36 Если (IsActive())
38   Записывает в bActive значение false
39   Вызывает AnnouncementChannel->Deactivate()
```

<a id="sym-321101"></a>

## FScreenReaderUser::RequestSpeak

Plugins/Experimental/ScreenReader/Source/ScreenReader/Private/GenericPlatform/ScreenReaderUser.cpp, строка 43 · function

```
FScreenReaderReply FScreenReaderUser::RequestSpeak(FScreenReaderAnnouncement InAnnouncement)
```

AST · строки 43–50

```
45 Если (IsActive())
47   Возвращает AnnouncementChannel->RequestSpeak(MoveTemp(InAnnouncement))
49 Возвращает FScreenReaderReply::Unhandled()
```

<a id="sym-321102"></a>

## FScreenReaderUser::StopSpeaking

Plugins/Experimental/ScreenReader/Source/ScreenReader/Private/GenericPlatform/ScreenReaderUser.cpp, строка 52 · function

```
FScreenReaderReply FScreenReaderUser::StopSpeaking()
```

AST · строки 52–59

```
54 Если (IsActive())
56   Возвращает AnnouncementChannel->StopSpeaking()
58 Возвращает FScreenReaderReply::Unhandled()
```

<a id="sym-321103"></a>

## FScreenReaderUser::IsSpeaking

Plugins/Experimental/ScreenReader/Source/ScreenReader/Private/GenericPlatform/ScreenReaderUser.cpp, строка 61 · function

```
bool FScreenReaderUser::IsSpeaking() const
```

AST · строки 61–68

```
63 Если (IsActive())
65   Возвращает AnnouncementChannel->IsSpeaking()
67 Возвращает false
```

<a id="sym-321104"></a>

## FScreenReaderUser::RequestSpeakWidget

Plugins/Experimental/ScreenReader/Source/ScreenReader/Private/GenericPlatform/ScreenReaderUser.cpp, строка 70 · function

```
FScreenReaderReply FScreenReaderUser::RequestSpeakWidget(const TSharedRef<IAccessibleWidget> & InWidget)
```

AST · строки 70–77

```
72 Если (IsActive())
74   Возвращает AnnouncementChannel->RequestSpeakWidget(InWidget)
76 Возвращает FScreenReaderReply::Unhandled()
```

<a id="sym-321105"></a>

## FScreenReaderUser::GetSpeechVolume

Plugins/Experimental/ScreenReader/Source/ScreenReader/Private/GenericPlatform/ScreenReaderUser.cpp, строка 79 · function

```
float FScreenReaderUser::GetSpeechVolume() const
```

Возвращает результат AnnouncementChannel->GetSpeechVolume без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 79–82

```
81 Возвращает AnnouncementChannel->GetSpeechVolume()
```

<a id="sym-321106"></a>

## FScreenReaderUser::SetSpeechVolume

Plugins/Experimental/ScreenReader/Source/ScreenReader/Private/GenericPlatform/ScreenReaderUser.cpp, строка 84 · function

```
FScreenReaderReply FScreenReaderUser::SetSpeechVolume(float InVolume)
```

Возвращает результат AnnouncementChannel->SetSpeechVolume с аргументами InVolume. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 84–87

```
86 Возвращает AnnouncementChannel->SetSpeechVolume(InVolume)
```

<a id="sym-321107"></a>

## FScreenReaderUser::GetSpeechRate

Plugins/Experimental/ScreenReader/Source/ScreenReader/Private/GenericPlatform/ScreenReaderUser.cpp, строка 89 · function

```
float FScreenReaderUser::GetSpeechRate() const
```

Возвращает результат AnnouncementChannel->GetSpeechRate без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 89–92

```
91 Возвращает AnnouncementChannel->GetSpeechRate()
```

<a id="sym-321108"></a>

## FScreenReaderUser::SetSpeechRate

Plugins/Experimental/ScreenReader/Source/ScreenReader/Private/GenericPlatform/ScreenReaderUser.cpp, строка 94 · function

```
FScreenReaderReply FScreenReaderUser::SetSpeechRate(float InRate)
```

Возвращает результат AnnouncementChannel->SetSpeechRate с аргументами InRate. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 94–97

```
96 Возвращает AnnouncementChannel->SetSpeechRate(InRate)
```

<a id="sym-321109"></a>

## FScreenReaderUser::MuteSpeech

Plugins/Experimental/ScreenReader/Source/ScreenReader/Private/GenericPlatform/ScreenReaderUser.cpp, строка 99 · function

```
FScreenReaderReply FScreenReaderUser::MuteSpeech()
```

AST · строки 99–106

```
101 Если (IsActive())
103   Возвращает AnnouncementChannel->MuteSpeech()
105 Возвращает FScreenReaderReply::Unhandled()
```

<a id="sym-321110"></a>

## FScreenReaderUser::UnmuteSpeech

Plugins/Experimental/ScreenReader/Source/ScreenReader/Private/GenericPlatform/ScreenReaderUser.cpp, строка 108 · function

```
FScreenReaderReply FScreenReaderUser::UnmuteSpeech()
```

AST · строки 108–116

```
110 Если (IsActive())
112   Возвращает AnnouncementChannel->UnmuteSpeech()
115 Возвращает FScreenReaderReply::Unhandled()
```

<a id="sym-321111"></a>

## FScreenReaderUser::IsSpeechMuted

Plugins/Experimental/ScreenReader/Source/ScreenReader/Private/GenericPlatform/ScreenReaderUser.cpp, строка 118 · function

```
bool FScreenReaderUser::IsSpeechMuted() const
```

Возвращает результат AnnouncementChannel->IsSpeechMuted без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 118–121

```
120 Возвращает AnnouncementChannel->IsSpeechMuted()
```

<a id="sym-321112"></a>

## FScreenReaderUser::OnUnregistered

Plugins/Experimental/ScreenReader/Source/ScreenReader/Private/GenericPlatform/ScreenReaderUser.cpp, строка 123 · function

```
void FScreenReaderUser::OnUnregistered()
```

Передаёт управление Deactivate без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 123–126

```
125 Вызывает Deactivate()
```

<a id="sym-321113"></a>

## FScreenReaderUser::SetNavigationPolicy

Plugins/Experimental/ScreenReader/Source/ScreenReader/Private/GenericPlatform/ScreenReaderUser.cpp, строка 128 · function

```
void FScreenReaderUser::SetNavigationPolicy(const TSharedRef<IScreenReaderNavigationPolicy> & InNavigationPolicy)
```

Выполняет присваивание NavigationPolicy из InNavigationPolicy. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 128–131

```
130 Записывает в NavigationPolicy значение InNavigationPolicy
```

<a id="sym-321114"></a>

## FScreenReaderUser::NavigateToNextSibling

Plugins/Experimental/ScreenReader/Source/ScreenReader/Private/GenericPlatform/ScreenReaderUser.cpp, строка 133 · function

```
FScreenReaderReply FScreenReaderUser::NavigateToNextSibling()
```

AST · строки 133–146

```
135 Объявляет — TSharedPtr<IAccessibleWidget> CurrentFocusedAccessibleWidget = GetFocusedAccessibleWidget();
136 Если (CurrentFocusedAccessibleWidget)
138   Объявляет — TSharedPtr<IAccessibleWidget> NextSibling = NavigationPolicy->GetNextSiblingFrom(CurrentFocusedAccessibleWidget.ToSharedRef());
139   Если (NextSibling && NextSibling->SetUserFocus(GetIndex()))
141     Вызывает UE_LOGF(LogScreenReaderNavigation, Verbose, "User %d now focused on next sibling %ls.", GetIndex(), *NextSibling->ToString())
142     Возвращает FScreenReaderReply::Handled()
145 Возвращает FScreenReaderReply::Unhandled()
```

<a id="sym-321115"></a>

## FScreenReaderUser::NavigateToPreviousSibling

Plugins/Experimental/ScreenReader/Source/ScreenReader/Private/GenericPlatform/ScreenReaderUser.cpp, строка 148 · function

```
FScreenReaderReply FScreenReaderUser::NavigateToPreviousSibling()
```

AST · строки 148–161

```
150 Объявляет — TSharedPtr<IAccessibleWidget> CurrentFocusedAccessibleWidget = GetFocusedAccessibleWidget();
151 Если (CurrentFocusedAccessibleWidget)
153   Объявляет — TSharedPtr<IAccessibleWidget> PreviousSibling = NavigationPolicy->GetPreviousSiblingFrom(CurrentFocusedAccessibleWidget.ToSharedRef());
154   Если (PreviousSibling && PreviousSibling->SetUserFocus(GetIndex()))
156     Вызывает UE_LOGF(LogScreenReaderNavigation, Verbose, "User %d now focused on previous sibling %ls.", GetIndex(), *PreviousSibling->ToString())
157     Возвращает FScreenReaderReply::Handled()
160 Возвращает FScreenReaderReply::Unhandled()
```

<a id="sym-321116"></a>

## FScreenReaderUser::NavigateToFirstAncestor

Plugins/Experimental/ScreenReader/Source/ScreenReader/Private/GenericPlatform/ScreenReaderUser.cpp, строка 163 · function

```
FScreenReaderReply FScreenReaderUser::NavigateToFirstAncestor()
```

AST · строки 163–176

```
165 Объявляет — TSharedPtr<IAccessibleWidget> CurrentFocusedAccessibleWidget = GetFocusedAccessibleWidget();
166 Если (CurrentFocusedAccessibleWidget)
168   Объявляет — TSharedPtr<IAccessibleWidget> Ancestor = NavigationPolicy->GetFirstAncestorFrom(CurrentFocusedAccessibleWidget.ToSharedRef());
169   Если (Ancestor && Ancestor->SetUserFocus(GetIndex()))
171     Вызывает UE_LOGF(LogScreenReaderNavigation, Verbose, "User %d now focused on ancestor %ls.", GetIndex(), *Ancestor->ToString())
172     Возвращает FScreenReaderReply::Handled()
175 Возвращает FScreenReaderReply::Unhandled()
```

<a id="sym-321117"></a>

## FScreenReaderUser::NavigateToFirstChild

Plugins/Experimental/ScreenReader/Source/ScreenReader/Private/GenericPlatform/ScreenReaderUser.cpp, строка 178 · function

```
FScreenReaderReply FScreenReaderUser::NavigateToFirstChild()
```

AST · строки 178–191

```
180 Объявляет — TSharedPtr<IAccessibleWidget> CurrentFocusedAccessibleWidget = GetFocusedAccessibleWidget();
181 Если (CurrentFocusedAccessibleWidget)
183   Объявляет — TSharedPtr<IAccessibleWidget> Child = NavigationPolicy->GetFirstChildFrom(CurrentFocusedAccessibleWidget.ToSharedRef());
184   Если (Child && Child->SetUserFocus(GetIndex()))
186     Вызывает UE_LOGF(LogScreenReaderNavigation, Verbose, "User %d now focused on first child %ls.", GetIndex(), *Child->ToString())
187     Возвращает FScreenReaderReply::Handled()
190 Возвращает FScreenReaderReply::Unhandled()
```

<a id="sym-321118"></a>

## FScreenReaderUser::NavigateToNextWidgetInHierarchy

Plugins/Experimental/ScreenReader/Source/ScreenReader/Private/GenericPlatform/ScreenReaderUser.cpp, строка 193 · function

```
FScreenReaderReply FScreenReaderUser::NavigateToNextWidgetInHierarchy()
```

AST · строки 193–206

```
195 Объявляет — TSharedPtr<IAccessibleWidget> CurrentFocusedAccessibleWidget = GetFocusedAccessibleWidget();
196 Если (CurrentFocusedAccessibleWidget)
198   Объявляет — TSharedPtr<IAccessibleWidget> NextWidget = NavigationPolicy->GetNextWidgetInHierarchyFrom(CurrentFocusedAccessibleWidget.ToSharedRef());
199   Если (NextWidget && NextWidget->SetUserFocus(GetIndex()))
201     Вызывает UE_LOGF(LogScreenReaderNavigation, Verbose, "User %d now focused on next widget %ls.", GetIndex(), *NextWidget->ToString())
202     Возвращает FScreenReaderReply::Handled()
205 Возвращает FScreenReaderReply::Unhandled()
```

<a id="sym-321119"></a>

## FScreenReaderUser::NavigateToPreviousWidgetInHierarchy

Plugins/Experimental/ScreenReader/Source/ScreenReader/Private/GenericPlatform/ScreenReaderUser.cpp, строка 208 · function

```
FScreenReaderReply FScreenReaderUser::NavigateToPreviousWidgetInHierarchy()
```

AST · строки 208–221

```
210 Объявляет — TSharedPtr<IAccessibleWidget> CurrentFocusedAccessibleWidget = GetFocusedAccessibleWidget();
211 Если (CurrentFocusedAccessibleWidget)
213   Объявляет — TSharedPtr<IAccessibleWidget> PreviousWidget = NavigationPolicy->GetPreviousWidgetInHierarchyFrom(CurrentFocusedAccessibleWidget.ToSharedRef());
214   Если (PreviousWidget && PreviousWidget->SetUserFocus(GetIndex()))
216     Вызывает UE_LOGF(LogScreenReaderNavigation, Verbose, "User %d now focused on previous widget %ls.", GetIndex(), *PreviousWidget->ToString())
217     Возвращает FScreenReaderReply::Handled()
220 Возвращает FScreenReaderReply::Unhandled()
```

<a id="sym-321120"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Experimental/ScreenReader/Source/ScreenReader/Private/ScreenReaderLog.h, строка 6 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogScreenReader,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-321121"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Experimental/ScreenReader/Source/ScreenReader/Private/ScreenReaderLog.h, строка 8 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogScreenReaderInput,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-321122"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Experimental/ScreenReader/Source/ScreenReader/Private/ScreenReaderLog.h, строка 9 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogScreenReaderAnnouncement,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-321123"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Experimental/ScreenReader/Source/ScreenReader/Private/ScreenReaderLog.h, строка 10 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogScreenReaderNavigation,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-321124"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Experimental/ScreenReader/Source/ScreenReader/Private/ScreenReaderLog.h, строка 11 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogScreenReaderAction,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-321125"></a>

## IMPLEMENT_MODULE

Plugins/Experimental/ScreenReader/Source/ScreenReader/Private/ScreenReaderModule.cpp, строка 9 · prototype

```
IMPLEMENT_MODULE(FDefaultModuleImpl,ScreenReader)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-321126"></a>

## DEFINE_LOG_CATEGORY

Plugins/Experimental/ScreenReader/Source/ScreenReader/Private/ScreenReaderModule.cpp, строка 11 · prototype

```
DEFINE_LOG_CATEGORY(LogScreenReader)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-321127"></a>

## DEFINE_LOG_CATEGORY

Plugins/Experimental/ScreenReader/Source/ScreenReader/Private/ScreenReaderModule.cpp, строка 12 · prototype

```
DEFINE_LOG_CATEGORY(LogScreenReaderInput)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-321128"></a>

## DEFINE_LOG_CATEGORY

Plugins/Experimental/ScreenReader/Source/ScreenReader/Private/ScreenReaderModule.cpp, строка 13 · prototype

```
DEFINE_LOG_CATEGORY(LogScreenReaderAnnouncement)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-321129"></a>

## DEFINE_LOG_CATEGORY

Plugins/Experimental/ScreenReader/Source/ScreenReader/Private/ScreenReaderModule.cpp, строка 14 · prototype

```
DEFINE_LOG_CATEGORY(LogScreenReaderNavigation)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-321130"></a>

## DEFINE_LOG_CATEGORY

Plugins/Experimental/ScreenReader/Source/ScreenReader/Private/ScreenReaderModule.cpp, строка 15 · prototype

```
DEFINE_LOG_CATEGORY(LogScreenReaderAction)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-321131"></a>

## FScreenReaderAnnouncementInfo::FScreenReaderAnnouncementInfo

Plugins/Experimental/ScreenReader/Source/ScreenReader/Public/Announcement/ScreenReaderAnnouncement.h, строка 36 · prototype

```
FScreenReaderAnnouncementInfo::FScreenReaderAnnouncementInfo()
```

Явное объявление · строки 36–36

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-321132"></a>

## FScreenReaderAnnouncementInfo::FScreenReaderAnnouncementInfo

Plugins/Experimental/ScreenReader/Source/ScreenReader/Public/Announcement/ScreenReaderAnnouncement.h, строка 37 · prototype

```
FScreenReaderAnnouncementInfo::FScreenReaderAnnouncementInfo(bool bInShouldQueue,bool bInInterruptable,EScreenReaderAnnouncementPriority InPriority)
```

[Разбор связанной реализации](symbols-0322.md#sym-321003)

<a id="sym-321133"></a>

## FScreenReaderAnnouncementInfo::ShouldQueue

Plugins/Experimental/ScreenReader/Source/ScreenReader/Public/Announcement/ScreenReaderAnnouncement.h, строка 38 · function

```
bool FScreenReaderAnnouncementInfo::ShouldQueue() const
```

AST · строки 38–41

```
40 Возвращает bShouldQueue
```

<a id="sym-321134"></a>

## FScreenReaderAnnouncementInfo::IsInterruptable

Plugins/Experimental/ScreenReader/Source/ScreenReader/Public/Announcement/ScreenReaderAnnouncement.h, строка 42 · function

```
bool FScreenReaderAnnouncementInfo::IsInterruptable() const
```

AST · строки 42–45

```
44 Возвращает bInterruptable
```

<a id="sym-321135"></a>

## FScreenReaderAnnouncementInfo::GetPriority

Plugins/Experimental/ScreenReader/Source/ScreenReader/Public/Announcement/ScreenReaderAnnouncement.h, строка 46 · function

```
EScreenReaderAnnouncementPriority FScreenReaderAnnouncementInfo::GetPriority() const
```

AST · строки 46–49

```
48 Возвращает Priority
```

<a id="sym-321136"></a>

## FScreenReaderAnnouncementInfo::GetTimestamp

Plugins/Experimental/ScreenReader/Source/ScreenReader/Public/Announcement/ScreenReaderAnnouncement.h, строка 50 · function

```
double FScreenReaderAnnouncementInfo::GetTimestamp() const
```

AST · строки 50–53

```
52 Возвращает Timestamp
```

<a id="sym-321137"></a>

## FScreenReaderAnnouncementInfo::ToString

Plugins/Experimental/ScreenReader/Source/ScreenReader/Public/Announcement/ScreenReaderAnnouncement.h, строка 55 · prototype

```
FString FScreenReaderAnnouncementInfo::ToString() const
```

[Разбор связанной реализации](symbols-0322.md#sym-321004)

Комментарий исходника

```
Returns a string that represents all of the data reflected in this struct.
```

<a id="sym-321138"></a>

## FScreenReaderAnnouncementInfo::DefaultWidgetAnnouncement

Plugins/Experimental/ScreenReader/Source/ScreenReader/Public/Announcement/ScreenReaderAnnouncement.h, строка 64 · function

```
FScreenReaderAnnouncementInfo FScreenReaderAnnouncementInfo::DefaultWidgetAnnouncement()
```

Возвращает результат FScreenReaderAnnouncementInfo с аргументами false, true, EScreenReaderAnnouncementPriority::Low. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 64–67

```
66 Возвращает FScreenReaderAnnouncementInfo(false, true, EScreenReaderAnnouncementPriority::Low)
```

<a id="sym-321139"></a>

## FScreenReaderAnnouncementInfo::Important

Plugins/Experimental/ScreenReader/Source/ScreenReader/Public/Announcement/ScreenReaderAnnouncement.h, строка 74 · function

```
FScreenReaderAnnouncementInfo FScreenReaderAnnouncementInfo::Important()
```

Возвращает результат FScreenReaderAnnouncementInfo с аргументами true, false, EScreenReaderAnnouncementPriority::High. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 74–77

```
76 Возвращает FScreenReaderAnnouncementInfo(true, false, EScreenReaderAnnouncementPriority::High)
```

<a id="sym-321140"></a>

## FScreenReaderAnnouncementInfo::UserFeedback

Plugins/Experimental/ScreenReader/Source/ScreenReader/Public/Announcement/ScreenReaderAnnouncement.h, строка 85 · function

```
FScreenReaderAnnouncementInfo FScreenReaderAnnouncementInfo::UserFeedback()
```

Возвращает результат FScreenReaderAnnouncementInfo с аргументами false, true, EScreenReaderAnnouncementPriority::Medium. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 85–88

```
87 Возвращает FScreenReaderAnnouncementInfo(false, true, EScreenReaderAnnouncementPriority::Medium)
```

<a id="sym-321141"></a>

## FScreenReaderAnnouncement::FScreenReaderAnnouncement

Plugins/Experimental/ScreenReader/Source/ScreenReader/Public/Announcement/ScreenReaderAnnouncement.h, строка 118 · prototype

```
FScreenReaderAnnouncement::FScreenReaderAnnouncement()
```

Явное объявление · строки 118–118

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-321142"></a>

## FScreenReaderAnnouncement::FScreenReaderAnnouncement

Plugins/Experimental/ScreenReader/Source/ScreenReader/Public/Announcement/ScreenReaderAnnouncement.h, строка 126 · prototype

```
FScreenReaderAnnouncement::FScreenReaderAnnouncement(FString InAnnouncementString,FScreenReaderAnnouncementInfo)
```

[Разбор связанной реализации](symbols-0322.md#sym-321005)

Комментарий исходника

```
The constructor that should be used in most cases.
@param InAnnouncementString The localized string that a user wishes to rquest to speak to a user
FScreenReaderAnnouncement(FString InAnnouncementString, FScreenReaderAnnouncementInfo );
@param The announcement info associated with the announcement string to control if this announcement can be interrupted or queued
when a request the speak this announcement is made.
```

<a id="sym-321143"></a>

## FScreenReaderAnnouncement::GetAnnouncementString

Plugins/Experimental/ScreenReader/Source/ScreenReader/Public/Announcement/ScreenReaderAnnouncement.h, строка 127 · function

```
const FString & FScreenReaderAnnouncement::GetAnnouncementString() const
```

Границы Ctags · строки 127–127

```
127 Возвращает AnnouncementString
```

<a id="sym-321144"></a>

## FScreenReaderAnnouncement::GetAnnouncementInfo

Plugins/Experimental/ScreenReader/Source/ScreenReader/Public/Announcement/ScreenReaderAnnouncement.h, строка 128 · function

```
const FScreenReaderAnnouncementInfo & FScreenReaderAnnouncement::GetAnnouncementInfo() const
```

Границы Ctags · строки 128–128

```
128 Возвращает AnnouncementInfo
```

<a id="sym-321145"></a>

## FScreenReaderAnnouncement::ToString

Plugins/Experimental/ScreenReader/Source/ScreenReader/Public/Announcement/ScreenReaderAnnouncement.h, строка 130 · prototype

```
FString FScreenReaderAnnouncement::ToString() const
```

[Разбор связанной реализации](symbols-0322.md#sym-321006)

Комментарий исходника

```
Converts the contents of the announcement to a string for easy printing. Useful for debugging.
```

<a id="sym-321146"></a>

## FScreenReaderAnnouncement::FDefaultComparator::operator ()

Plugins/Experimental/ScreenReader/Source/ScreenReader/Public/Announcement/ScreenReaderAnnouncement.h, строка 139 · function

```
bool FScreenReaderAnnouncement::FDefaultComparator::operator ()(const FScreenReaderAnnouncement & A,const FScreenReaderAnnouncement & B) const
```

AST · строки 139–146

```
143 Возвращает A.GetAnnouncementInfo().GetPriority() == B.GetAnnouncementInfo().GetPriority() ? A.GetAnnouncementInfo().GetTimestamp() < B.GetAnnouncementInfo().GetTimestamp() : A.GetAnnouncementInfo().GetPriority() < B.GetAnnouncementInfo().GetPriority()
```

<a id="sym-321147"></a>

## FScreenReaderAnnouncement::FDefaultInterruptionPolicy::CanBeInterruptedBy

Plugins/Experimental/ScreenReader/Source/ScreenReader/Public/Announcement/ScreenReaderAnnouncement.h, строка 156 · function

```
bool FScreenReaderAnnouncement::FDefaultInterruptionPolicy::CanBeInterruptedBy(const FScreenReaderAnnouncement & Interruptee,const FScreenReaderAnnouncement & Interrupter) const
```

AST · строки 156–162

```
159 Возвращает Interruptee.GetAnnouncementInfo().IsInterruptable() ? Interruptee.GetAnnouncementInfo().GetPriority() >= Interrupter.GetAnnouncementInfo().GetPriority() : false
```

<a id="sym-321148"></a>

## FScreenReaderAnnouncement::CanBeInterruptedBy

Plugins/Experimental/ScreenReader/Source/ScreenReader/Public/Announcement/ScreenReaderAnnouncement.h, строка 175 · function

```
bool FScreenReaderAnnouncement::CanBeInterruptedBy(const FScreenReaderAnnouncement & Interruptee,const FScreenReaderAnnouncement & Interrupter,const InterruptionPolicy & InInterruptionPolicy)
```

Возвращает результат InInterruptionPolicy.CanBeInterruptedBy с аргументами Interruptee, Interrupter. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 175–178

```
177 Возвращает InInterruptionPolicy.CanBeInterruptedBy(Interruptee, Interrupter)
```

<a id="sym-321149"></a>

## FScreenReaderAnnouncementChannel::FScreenReaderAnnouncementChannel

Plugins/Experimental/ScreenReader/Source/ScreenReader/Public/Announcement/ScreenReaderAnnouncementChannel.h, строка 21 · prototype

```
FScreenReaderAnnouncementChannel::FScreenReaderAnnouncementChannel(const TSharedRef<FTextToSpeechBase> & InTextToSpeech)
```

[Разбор связанной реализации](symbols-0322.md#sym-321007)

<a id="sym-321150"></a>

## FScreenReaderAnnouncementChannel::~FScreenReaderAnnouncementChannel

Plugins/Experimental/ScreenReader/Source/ScreenReader/Public/Announcement/ScreenReaderAnnouncementChannel.h, строка 22 · prototype

```
FScreenReaderAnnouncementChannel::~FScreenReaderAnnouncementChannel()
```

[Разбор связанной реализации](symbols-0322.md#sym-321008)

<a id="sym-321151"></a>

## FScreenReaderAnnouncementChannel::FScreenReaderAnnouncementChannel

Plugins/Experimental/ScreenReader/Source/ScreenReader/Public/Announcement/ScreenReaderAnnouncementChannel.h, строка 23 · prototype

```
FScreenReaderAnnouncementChannel::FScreenReaderAnnouncementChannel(const FScreenReaderAnnouncementChannel & OtherAnnouncementChannel)
```

Явное объявление · строки 23–23

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-321152"></a>

## FScreenReaderAnnouncementChannel::operator =

Plugins/Experimental/ScreenReader/Source/ScreenReader/Public/Announcement/ScreenReaderAnnouncementChannel.h, строка 24 · prototype

```
FScreenReaderAnnouncementChannel & FScreenReaderAnnouncementChannel::operator =(const FScreenReaderAnnouncementChannel & OtherAnnouncementChannel)
```

Явное объявление · строки 24–24

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-321153"></a>

## FScreenReaderAnnouncementChannel::Activate

Plugins/Experimental/ScreenReader/Source/ScreenReader/Public/Announcement/ScreenReaderAnnouncementChannel.h, строка 26 · prototype

```
void FScreenReaderAnnouncementChannel::Activate()
```

[Разбор связанной реализации](symbols-0322.md#sym-321009)

<a id="sym-321154"></a>

## FScreenReaderAnnouncementChannel::Deactivate

Plugins/Experimental/ScreenReader/Source/ScreenReader/Public/Announcement/ScreenReaderAnnouncementChannel.h, строка 27 · prototype

```
void FScreenReaderAnnouncementChannel::Deactivate()
```

[Разбор связанной реализации](symbols-0322.md#sym-321010)

<a id="sym-321155"></a>

## FScreenReaderAnnouncementChannel::RequestSpeak

Plugins/Experimental/ScreenReader/Source/ScreenReader/Public/Announcement/ScreenReaderAnnouncementChannel.h, строка 29 · prototype

```
FScreenReaderReply FScreenReaderAnnouncementChannel::RequestSpeak(FScreenReaderAnnouncement InAnnouncement)
```

[Разбор связанной реализации](symbols-0322.md#sym-321011)

<a id="sym-321156"></a>

## FScreenReaderAnnouncementChannel::StopSpeaking

Plugins/Experimental/ScreenReader/Source/ScreenReader/Public/Announcement/ScreenReaderAnnouncementChannel.h, строка 30 · prototype

```
FScreenReaderReply FScreenReaderAnnouncementChannel::StopSpeaking()
```

[Разбор связанной реализации](symbols-0322.md#sym-321012)

<a id="sym-321157"></a>

## FScreenReaderAnnouncementChannel::IsSpeaking

Plugins/Experimental/ScreenReader/Source/ScreenReader/Public/Announcement/ScreenReaderAnnouncementChannel.h, строка 31 · prototype

```
bool FScreenReaderAnnouncementChannel::IsSpeaking() const
```

[Разбор связанной реализации](symbols-0322.md#sym-321013)

<a id="sym-321158"></a>

## FScreenReaderAnnouncementChannel::ClearAllAnnouncements

Plugins/Experimental/ScreenReader/Source/ScreenReader/Public/Announcement/ScreenReaderAnnouncementChannel.h, строка 32 · prototype

```
FScreenReaderReply FScreenReaderAnnouncementChannel::ClearAllAnnouncements()
```

[Разбор связанной реализации](symbols-0322.md#sym-321014)

<a id="sym-321159"></a>

## FScreenReaderAnnouncementChannel::RequestSpeakWidget

Plugins/Experimental/ScreenReader/Source/ScreenReader/Public/Announcement/ScreenReaderAnnouncementChannel.h, строка 33 · prototype

```
FScreenReaderReply FScreenReaderAnnouncementChannel::RequestSpeakWidget(const TSharedRef<IAccessibleWidget> & InWidget)
```

[Разбор связанной реализации](symbols-0322.md#sym-321015)

<a id="sym-321160"></a>

## FScreenReaderAnnouncementChannel::GetSpeechVolume

Plugins/Experimental/ScreenReader/Source/ScreenReader/Public/Announcement/ScreenReaderAnnouncementChannel.h, строка 35 · prototype

```
float FScreenReaderAnnouncementChannel::GetSpeechVolume() const
```

[Разбор связанной реализации](symbols-0322.md#sym-321016)

<a id="sym-321161"></a>

## FScreenReaderAnnouncementChannel::SetSpeechVolume

Plugins/Experimental/ScreenReader/Source/ScreenReader/Public/Announcement/ScreenReaderAnnouncementChannel.h, строка 36 · prototype

```
FScreenReaderReply FScreenReaderAnnouncementChannel::SetSpeechVolume(float InVolume)
```

[Разбор связанной реализации](symbols-0322.md#sym-321017)

<a id="sym-321162"></a>

## FScreenReaderAnnouncementChannel::GetSpeechRate

Plugins/Experimental/ScreenReader/Source/ScreenReader/Public/Announcement/ScreenReaderAnnouncementChannel.h, строка 37 · prototype

```
float FScreenReaderAnnouncementChannel::GetSpeechRate() const
```

[Разбор связанной реализации](symbols-0322.md#sym-321018)

<a id="sym-321163"></a>

## FScreenReaderAnnouncementChannel::SetSpeechRate

Plugins/Experimental/ScreenReader/Source/ScreenReader/Public/Announcement/ScreenReaderAnnouncementChannel.h, строка 38 · prototype

```
FScreenReaderReply FScreenReaderAnnouncementChannel::SetSpeechRate(float InRate)
```

[Разбор связанной реализации](symbols-0322.md#sym-321019)

<a id="sym-321164"></a>

## FScreenReaderAnnouncementChannel::MuteSpeech

Plugins/Experimental/ScreenReader/Source/ScreenReader/Public/Announcement/ScreenReaderAnnouncementChannel.h, строка 39 · prototype

```
FScreenReaderReply FScreenReaderAnnouncementChannel::MuteSpeech()
```

[Разбор связанной реализации](symbols-0322.md#sym-321020)

<a id="sym-321165"></a>

## FScreenReaderAnnouncementChannel::UnmuteSpeech

Plugins/Experimental/ScreenReader/Source/ScreenReader/Public/Announcement/ScreenReaderAnnouncementChannel.h, строка 40 · prototype

```
FScreenReaderReply FScreenReaderAnnouncementChannel::UnmuteSpeech()
```

[Разбор связанной реализации](symbols-0322.md#sym-321021)

<a id="sym-321166"></a>

## FScreenReaderAnnouncementChannel::IsSpeechMuted

Plugins/Experimental/ScreenReader/Source/ScreenReader/Public/Announcement/ScreenReaderAnnouncementChannel.h, строка 41 · prototype

```
bool FScreenReaderAnnouncementChannel::IsSpeechMuted() const
```

[Разбор связанной реализации](symbols-0322.md#sym-321022)

<a id="sym-321167"></a>

## FScreenReaderAnnouncementChannel::OnTextToSpeechFinishSpeaking

Plugins/Experimental/ScreenReader/Source/ScreenReader/Public/Announcement/ScreenReaderAnnouncementChannel.h, строка 48 · prototype

```
void FScreenReaderAnnouncementChannel::OnTextToSpeechFinishSpeaking()
```

[Разбор связанной реализации](symbols-0322.md#sym-321023)

Комментарий исходника

```
A callback that is bound to the text to speech delegate. The delegate fires when a string
is fully synthesized and played to an end userwithout any interruption or stopping.
This function i sused to respond to that event and speak the next queued announcement.
```

<a id="sym-321168"></a>

## IScreenReaderBuilder::IScreenReaderBuilder

Plugins/Experimental/ScreenReader/Source/ScreenReader/Public/GenericPlatform/IScreenReaderBuilder.h, строка 17 · prototype

```
IScreenReaderBuilder::IScreenReaderBuilder()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-321169"></a>

## IScreenReaderBuilder::~IScreenReaderBuilder

Plugins/Experimental/ScreenReader/Source/ScreenReader/Public/GenericPlatform/IScreenReaderBuilder.h, строка 18 · prototype

```
IScreenReaderBuilder::~IScreenReaderBuilder()
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-321170"></a>

## IScreenReaderBuilder::FArgs::FArgs

Plugins/Experimental/ScreenReader/Source/ScreenReader/Public/GenericPlatform/IScreenReaderBuilder.h, строка 24 · prototype

```
IScreenReaderBuilder::FArgs::FArgs()
```

Явное объявление · строки 24–24

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-321171"></a>

## IScreenReaderBuilder::FArgs::FArgs

Plugins/Experimental/ScreenReader/Source/ScreenReader/Public/GenericPlatform/IScreenReaderBuilder.h, строка 25 · function

```
IScreenReaderBuilder::FArgs::FArgs(const TSharedRef<GenericApplication> & InPlatformApplication)
```

AST · строки 25–27

```
26 Инициализирует — : PlatformApplication(InPlatformApplication)
27 Пустое тело функции.
```

<a id="sym-321172"></a>

## IScreenReaderBuilder::FArgs::~FArgs

Plugins/Experimental/ScreenReader/Source/ScreenReader/Public/GenericPlatform/IScreenReaderBuilder.h, строка 28 · prototype

```
IScreenReaderBuilder::FArgs::~FArgs()
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-321173"></a>

## IScreenReaderBuilder::Create

Plugins/Experimental/ScreenReader/Source/ScreenReader/Public/GenericPlatform/IScreenReaderBuilder.h, строка 38 · prototype

```
TSharedRef<FScreenReaderBase> IScreenReaderBuilder::Create(const IScreenReaderBuilder::FArgs & InArgs)
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-321174"></a>

## FScreenReaderApplicationMessageHandlerBase::FScreenReaderApplicationMessageHandlerBase

Plugins/Experimental/ScreenReader/Source/ScreenReader/Public/GenericPlatform/ScreenReaderApplicationMessageHandlerBase.h, строка 20 · prototype

```
FScreenReaderApplicationMessageHandlerBase::FScreenReaderApplicationMessageHandlerBase()
```

Явное объявление · строки 20–20

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-321175"></a>

## FScreenReaderApplicationMessageHandlerBase::FScreenReaderApplicationMessageHandlerBase

Plugins/Experimental/ScreenReader/Source/ScreenReader/Public/GenericPlatform/ScreenReaderApplicationMessageHandlerBase.h, строка 21 · prototype

```
FScreenReaderApplicationMessageHandlerBase::FScreenReaderApplicationMessageHandlerBase(const TSharedRef<FGenericApplicationMessageHandler> & InTargetMessageHandler,FScreenReaderBase & InOwningScreenReader)
```

[Разбор связанной реализации](symbols-0322.md#sym-321038)

<a id="sym-321176"></a>

## FScreenReaderApplicationMessageHandlerBase::~FScreenReaderApplicationMessageHandlerBase

Plugins/Experimental/ScreenReader/Source/ScreenReader/Public/GenericPlatform/ScreenReaderApplicationMessageHandlerBase.h, строка 22 · prototype

```
FScreenReaderApplicationMessageHandlerBase::~FScreenReaderApplicationMessageHandlerBase()
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-321177"></a>

## FScreenReaderApplicationMessageHandlerBase::ShouldProcessMouseInput

Plugins/Experimental/ScreenReader/Source/ScreenReader/Public/GenericPlatform/ScreenReaderApplicationMessageHandlerBase.h, строка 25 · function

```
bool FScreenReaderApplicationMessageHandlerBase::ShouldProcessMouseInput() const
```

AST · строки 25–25

```
25 Возвращает bProcessMouseInput
```

<a id="sym-321178"></a>

## FScreenReaderApplicationMessageHandlerBase::SetProcessMouseInput

Plugins/Experimental/ScreenReader/Source/ScreenReader/Public/GenericPlatform/ScreenReaderApplicationMessageHandlerBase.h, строка 27 · function

```
void FScreenReaderApplicationMessageHandlerBase::SetProcessMouseInput(bool bInProcessMouseInput)
```

Выполняет присваивание bProcessMouseInput из bInProcessMouseInput. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 27–27

```
27 Записывает в bProcessMouseInput значение bInProcessMouseInput
```

<a id="sym-321179"></a>

## FScreenReaderApplicationMessageHandlerBase::ShouldProcessKeyInput

Plugins/Experimental/ScreenReader/Source/ScreenReader/Public/GenericPlatform/ScreenReaderApplicationMessageHandlerBase.h, строка 30 · function

```
bool FScreenReaderApplicationMessageHandlerBase::ShouldProcessKeyInput() const
```

AST · строки 30–30

```
30 Возвращает bProcessKeyInput
```

<a id="sym-321180"></a>

## FScreenReaderApplicationMessageHandlerBase::SetProcessKeyInput

Plugins/Experimental/ScreenReader/Source/ScreenReader/Public/GenericPlatform/ScreenReaderApplicationMessageHandlerBase.h, строка 32 · function

```
void FScreenReaderApplicationMessageHandlerBase::SetProcessKeyInput(bool bInProcessKeyInput)
```

Выполняет присваивание bProcessKeyInput из bInProcessKeyInput. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 32–32

```
32 Записывает в bProcessKeyInput значение bInProcessKeyInput
```

<a id="sym-321181"></a>

## FScreenReaderApplicationMessageHandlerBase::GetTargetMessageHandler

Plugins/Experimental/ScreenReader/Source/ScreenReader/Public/GenericPlatform/ScreenReaderApplicationMessageHandlerBase.h, строка 35 · function

```
TSharedRef<FGenericApplicationMessageHandler> FScreenReaderApplicationMessageHandlerBase::GetTargetMessageHandler() const
```

AST · строки 35–35

```
35 Возвращает TargetMessageHandler
```

<a id="sym-321182"></a>

## FScreenReaderApplicationMessageHandlerBase::ShouldProcessUserInputMessages

Plugins/Experimental/ScreenReader/Source/ScreenReader/Public/GenericPlatform/ScreenReaderApplicationMessageHandlerBase.h, строка 41 · prototype

```
bool FScreenReaderApplicationMessageHandlerBase::ShouldProcessUserInputMessages(const TSharedPtr<FGenericWindow> & PlatformWindow) const
```

[Разбор связанной реализации](symbols-0322.md#sym-321039)

Комментарий исходника

```
FGenericApplicationMessageHandler
By default all the following functions just forward the call to the underlying message handler.
Child classes should only override functions where they want to intercept the message first and perform pre-processing or handling
@see TargetMessageHandler
```

<a id="sym-321183"></a>

## FScreenReaderApplicationMessageHandlerBase::OnKeyChar

Plugins/Experimental/ScreenReader/Source/ScreenReader/Public/GenericPlatform/ScreenReaderApplicationMessageHandlerBase.h, строка 42 · prototype

```
bool FScreenReaderApplicationMessageHandlerBase::OnKeyChar(const TCHAR Character,const bool IsRepeat)
```

[Разбор связанной реализации](symbols-0322.md#sym-321040)

<a id="sym-321184"></a>

## FScreenReaderApplicationMessageHandlerBase::OnKeyDown

Plugins/Experimental/ScreenReader/Source/ScreenReader/Public/GenericPlatform/ScreenReaderApplicationMessageHandlerBase.h, строка 43 · prototype

```
bool FScreenReaderApplicationMessageHandlerBase::OnKeyDown(const int32 KeyCode,const uint32 CharacterCode,const bool IsRepeat)
```

[Разбор связанной реализации](symbols-0322.md#sym-321041)

<a id="sym-321185"></a>

## FScreenReaderApplicationMessageHandlerBase::OnKeyUp

Plugins/Experimental/ScreenReader/Source/ScreenReader/Public/GenericPlatform/ScreenReaderApplicationMessageHandlerBase.h, строка 44 · prototype

```
bool FScreenReaderApplicationMessageHandlerBase::OnKeyUp(const int32 KeyCode,const uint32 CharacterCode,const bool IsRepeat)
```

[Разбор связанной реализации](symbols-0322.md#sym-321042)

<a id="sym-321186"></a>

## FScreenReaderApplicationMessageHandlerBase::OnMouseDown

Plugins/Experimental/ScreenReader/Source/ScreenReader/Public/GenericPlatform/ScreenReaderApplicationMessageHandlerBase.h, строка 45 · prototype

```
bool FScreenReaderApplicationMessageHandlerBase::OnMouseDown(const TSharedPtr<FGenericWindow> & Window,const EMouseButtons::Type Button)
```

[Разбор связанной реализации](symbols-0322.md#sym-321043)

<a id="sym-321187"></a>

## FScreenReaderApplicationMessageHandlerBase::OnMouseDown

Plugins/Experimental/ScreenReader/Source/ScreenReader/Public/GenericPlatform/ScreenReaderApplicationMessageHandlerBase.h, строка 46 · prototype

```
bool FScreenReaderApplicationMessageHandlerBase::OnMouseDown(const TSharedPtr<FGenericWindow> & Window,const EMouseButtons::Type Button,const FVector2D CursorPos)
```

[Разбор связанной реализации](symbols-0322.md#sym-321044)

<a id="sym-321188"></a>

## FScreenReaderApplicationMessageHandlerBase::OnMouseUp

Plugins/Experimental/ScreenReader/Source/ScreenReader/Public/GenericPlatform/ScreenReaderApplicationMessageHandlerBase.h, строка 47 · prototype

```
bool FScreenReaderApplicationMessageHandlerBase::OnMouseUp(const EMouseButtons::Type Button)
```

[Разбор связанной реализации](symbols-0322.md#sym-321045)

<a id="sym-321189"></a>

## FScreenReaderApplicationMessageHandlerBase::OnMouseUp

Plugins/Experimental/ScreenReader/Source/ScreenReader/Public/GenericPlatform/ScreenReaderApplicationMessageHandlerBase.h, строка 48 · prototype

```
bool FScreenReaderApplicationMessageHandlerBase::OnMouseUp(const EMouseButtons::Type Button,const FVector2D CursorPos)
```

[Разбор связанной реализации](symbols-0322.md#sym-321046)

<a id="sym-321190"></a>

## FScreenReaderApplicationMessageHandlerBase::OnMouseDoubleClick

Plugins/Experimental/ScreenReader/Source/ScreenReader/Public/GenericPlatform/ScreenReaderApplicationMessageHandlerBase.h, строка 49 · prototype

```
bool FScreenReaderApplicationMessageHandlerBase::OnMouseDoubleClick(const TSharedPtr<FGenericWindow> & Window,const EMouseButtons::Type Button)
```

[Разбор связанной реализации](symbols-0322.md#sym-321047)

<a id="sym-321191"></a>

## FScreenReaderApplicationMessageHandlerBase::OnMouseDoubleClick

Plugins/Experimental/ScreenReader/Source/ScreenReader/Public/GenericPlatform/ScreenReaderApplicationMessageHandlerBase.h, строка 50 · prototype

```
bool FScreenReaderApplicationMessageHandlerBase::OnMouseDoubleClick(const TSharedPtr<FGenericWindow> & Window,const EMouseButtons::Type Button,const FVector2D CursorPos)
```

[Разбор связанной реализации](symbols-0322.md#sym-321048)

<a id="sym-321192"></a>

## FScreenReaderApplicationMessageHandlerBase::OnMouseWheel

Plugins/Experimental/ScreenReader/Source/ScreenReader/Public/GenericPlatform/ScreenReaderApplicationMessageHandlerBase.h, строка 51 · prototype

```
bool FScreenReaderApplicationMessageHandlerBase::OnMouseWheel(const float Delta)
```

[Разбор связанной реализации](symbols-0322.md#sym-321049)

<a id="sym-321193"></a>

## FScreenReaderApplicationMessageHandlerBase::OnMouseWheel

Plugins/Experimental/ScreenReader/Source/ScreenReader/Public/GenericPlatform/ScreenReaderApplicationMessageHandlerBase.h, строка 52 · prototype

```
bool FScreenReaderApplicationMessageHandlerBase::OnMouseWheel(const float Delta,const FVector2D CursorPos)
```

[Разбор связанной реализации](symbols-0322.md#sym-321050)

<a id="sym-321194"></a>

## FScreenReaderApplicationMessageHandlerBase::OnMouseMove

Plugins/Experimental/ScreenReader/Source/ScreenReader/Public/GenericPlatform/ScreenReaderApplicationMessageHandlerBase.h, строка 53 · prototype

```
bool FScreenReaderApplicationMessageHandlerBase::OnMouseMove()
```

[Разбор связанной реализации](symbols-0322.md#sym-321051)

<a id="sym-321195"></a>

## FScreenReaderApplicationMessageHandlerBase::OnRawMouseMove

Plugins/Experimental/ScreenReader/Source/ScreenReader/Public/GenericPlatform/ScreenReaderApplicationMessageHandlerBase.h, строка 54 · prototype

```
bool FScreenReaderApplicationMessageHandlerBase::OnRawMouseMove(const int32 X,const int32 Y)
```

[Разбор связанной реализации](symbols-0322.md#sym-321052)

<a id="sym-321196"></a>

## FScreenReaderApplicationMessageHandlerBase::OnCursorSet

Plugins/Experimental/ScreenReader/Source/ScreenReader/Public/GenericPlatform/ScreenReaderApplicationMessageHandlerBase.h, строка 55 · prototype

```
bool FScreenReaderApplicationMessageHandlerBase::OnCursorSet()
```

[Разбор связанной реализации](symbols-0322.md#sym-321053)

<a id="sym-321197"></a>

## FScreenReaderApplicationMessageHandlerBase::OnControllerAnalog

Plugins/Experimental/ScreenReader/Source/ScreenReader/Public/GenericPlatform/ScreenReaderApplicationMessageHandlerBase.h, строка 56 · prototype

```
bool FScreenReaderApplicationMessageHandlerBase::OnControllerAnalog(FGamepadKeyNames::Type KeyName,FPlatformUserId PlatformUserId,FInputDeviceId InputDeviceId,float AnalogValue)
```

[Разбор связанной реализации](symbols-0322.md#sym-321054)

<a id="sym-321198"></a>

## FScreenReaderApplicationMessageHandlerBase::OnControllerButtonPressed

Plugins/Experimental/ScreenReader/Source/ScreenReader/Public/GenericPlatform/ScreenReaderApplicationMessageHandlerBase.h, строка 57 · prototype

```
bool FScreenReaderApplicationMessageHandlerBase::OnControllerButtonPressed(FGamepadKeyNames::Type KeyName,FPlatformUserId PlatformUserId,FInputDeviceId InputDeviceId,bool IsRepeat)
```

[Разбор связанной реализации](symbols-0322.md#sym-321055)

<a id="sym-321199"></a>

## FScreenReaderApplicationMessageHandlerBase::OnControllerButtonReleased

Plugins/Experimental/ScreenReader/Source/ScreenReader/Public/GenericPlatform/ScreenReaderApplicationMessageHandlerBase.h, строка 58 · prototype

```
bool FScreenReaderApplicationMessageHandlerBase::OnControllerButtonReleased(FGamepadKeyNames::Type KeyName,FPlatformUserId PlatformUserId,FInputDeviceId InputDeviceId,bool IsRepeat)
```

[Разбор связанной реализации](symbols-0322.md#sym-321056)

<a id="sym-321200"></a>

## FScreenReaderApplicationMessageHandlerBase::OnBeginGesture

Plugins/Experimental/ScreenReader/Source/ScreenReader/Public/GenericPlatform/ScreenReaderApplicationMessageHandlerBase.h, строка 59 · prototype

```
void FScreenReaderApplicationMessageHandlerBase::OnBeginGesture()
```

[Разбор связанной реализации](symbols-0322.md#sym-321057)

<a id="sym-321201"></a>

## FScreenReaderApplicationMessageHandlerBase::OnTouchGesture

Plugins/Experimental/ScreenReader/Source/ScreenReader/Public/GenericPlatform/ScreenReaderApplicationMessageHandlerBase.h, строка 60 · prototype

```
bool FScreenReaderApplicationMessageHandlerBase::OnTouchGesture(EGestureEvent GestureType,const FVector2D & Delta,float WheelDelta,bool bIsDirectionInvertedFromDevice)
```

[Разбор связанной реализации](symbols-0322.md#sym-321058)

<a id="sym-321202"></a>

## FScreenReaderApplicationMessageHandlerBase::OnEndGesture

Plugins/Experimental/ScreenReader/Source/ScreenReader/Public/GenericPlatform/ScreenReaderApplicationMessageHandlerBase.h, строка 61 · prototype

```
void FScreenReaderApplicationMessageHandlerBase::OnEndGesture()
```

[Разбор связанной реализации](symbols-0322.md#sym-321059)

<a id="sym-321203"></a>

## FScreenReaderApplicationMessageHandlerBase::OnTouchStarted

Plugins/Experimental/ScreenReader/Source/ScreenReader/Public/GenericPlatform/ScreenReaderApplicationMessageHandlerBase.h, строка 62 · prototype

```
bool FScreenReaderApplicationMessageHandlerBase::OnTouchStarted(const TSharedPtr<FGenericWindow> & Window,const FVector2D & Location,float Force,int32 TouchIndex,int32 ControllerId)
```

[Разбор связанной реализации](symbols-0322.md#sym-321060)

<a id="sym-321204"></a>

## FScreenReaderApplicationMessageHandlerBase::OnTouchMoved

Plugins/Experimental/ScreenReader/Source/ScreenReader/Public/GenericPlatform/ScreenReaderApplicationMessageHandlerBase.h, строка 63 · prototype

```
bool FScreenReaderApplicationMessageHandlerBase::OnTouchMoved(const FVector2D & Location,float Force,int32 TouchIndex,int32 ControllerId)
```

[Разбор связанной реализации](symbols-0322.md#sym-321061)

<a id="sym-321205"></a>

## FScreenReaderApplicationMessageHandlerBase::OnTouchEnded

Plugins/Experimental/ScreenReader/Source/ScreenReader/Public/GenericPlatform/ScreenReaderApplicationMessageHandlerBase.h, строка 64 · prototype

```
bool FScreenReaderApplicationMessageHandlerBase::OnTouchEnded(const FVector2D & Location,int32 TouchIndex,int32 ControllerId)
```

[Разбор связанной реализации](symbols-0322.md#sym-321062)

<a id="sym-321206"></a>

## FScreenReaderApplicationMessageHandlerBase::OnTouchForceChanged

Plugins/Experimental/ScreenReader/Source/ScreenReader/Public/GenericPlatform/ScreenReaderApplicationMessageHandlerBase.h, строка 65 · prototype

```
bool FScreenReaderApplicationMessageHandlerBase::OnTouchForceChanged(const FVector2D & Location,float Force,int32 TouchIndex,int32 ControllerId)
```

[Разбор связанной реализации](symbols-0322.md#sym-321063)

<a id="sym-321207"></a>

## FScreenReaderApplicationMessageHandlerBase::OnTouchFirstMove

Plugins/Experimental/ScreenReader/Source/ScreenReader/Public/GenericPlatform/ScreenReaderApplicationMessageHandlerBase.h, строка 66 · prototype

```
bool FScreenReaderApplicationMessageHandlerBase::OnTouchFirstMove(const FVector2D & Location,float Force,int32 TouchIndex,int32 ControllerId)
```

[Разбор связанной реализации](symbols-0322.md#sym-321064)

<a id="sym-321208"></a>

## FScreenReaderApplicationMessageHandlerBase::ShouldSimulateGesture

Plugins/Experimental/ScreenReader/Source/ScreenReader/Public/GenericPlatform/ScreenReaderApplicationMessageHandlerBase.h, строка 67 · prototype

```
void FScreenReaderApplicationMessageHandlerBase::ShouldSimulateGesture(EGestureEvent Gesture,bool bEnable)
```

[Разбор связанной реализации](symbols-0322.md#sym-321065)

<a id="sym-321209"></a>

## FScreenReaderApplicationMessageHandlerBase::OnMotionDetected

Plugins/Experimental/ScreenReader/Source/ScreenReader/Public/GenericPlatform/ScreenReaderApplicationMessageHandlerBase.h, строка 68 · prototype

```
bool FScreenReaderApplicationMessageHandlerBase::OnMotionDetected(const FVector & Tilt,const FVector & RotationRate,const FVector & Gravity,const FVector & Acceleration,int32 ControllerId)
```

[Разбор связанной реализации](symbols-0322.md#sym-321066)

<a id="sym-321210"></a>

## FScreenReaderApplicationMessageHandlerBase::OnSizeChanged

Plugins/Experimental/ScreenReader/Source/ScreenReader/Public/GenericPlatform/ScreenReaderApplicationMessageHandlerBase.h, строка 69 · prototype

```
bool FScreenReaderApplicationMessageHandlerBase::OnSizeChanged(const TSharedRef<FGenericWindow> & Window,const int32 Width,const int32 Height,bool bWasMinimized=false)
```

[Разбор связанной реализации](symbols-0322.md#sym-321067)

<a id="sym-321211"></a>

## FScreenReaderApplicationMessageHandlerBase::OnOSPaint

Plugins/Experimental/ScreenReader/Source/ScreenReader/Public/GenericPlatform/ScreenReaderApplicationMessageHandlerBase.h, строка 70 · prototype

```
void FScreenReaderApplicationMessageHandlerBase::OnOSPaint(const TSharedRef<FGenericWindow> & Window)
```

[Разбор связанной реализации](symbols-0322.md#sym-321068)

<a id="sym-321212"></a>

## FScreenReaderApplicationMessageHandlerBase::GetSizeLimitsForWindow

Plugins/Experimental/ScreenReader/Source/ScreenReader/Public/GenericPlatform/ScreenReaderApplicationMessageHandlerBase.h, строка 71 · prototype

```
FWindowSizeLimits FScreenReaderApplicationMessageHandlerBase::GetSizeLimitsForWindow(const TSharedRef<FGenericWindow> & Window) const
```

[Разбор связанной реализации](symbols-0322.md#sym-321069)

<a id="sym-321213"></a>

## FScreenReaderApplicationMessageHandlerBase::OnResizingWindow

Plugins/Experimental/ScreenReader/Source/ScreenReader/Public/GenericPlatform/ScreenReaderApplicationMessageHandlerBase.h, строка 72 · prototype

```
void FScreenReaderApplicationMessageHandlerBase::OnResizingWindow(const TSharedRef<FGenericWindow> & Window)
```

[Разбор связанной реализации](symbols-0322.md#sym-321070)

<a id="sym-321214"></a>

## FScreenReaderApplicationMessageHandlerBase::BeginReshapingWindow

Plugins/Experimental/ScreenReader/Source/ScreenReader/Public/GenericPlatform/ScreenReaderApplicationMessageHandlerBase.h, строка 73 · prototype

```
bool FScreenReaderApplicationMessageHandlerBase::BeginReshapingWindow(const TSharedRef<FGenericWindow> & Window)
```

[Разбор связанной реализации](symbols-0322.md#sym-321071)

<a id="sym-321215"></a>

## FScreenReaderApplicationMessageHandlerBase::FinishedReshapingWindow

Plugins/Experimental/ScreenReader/Source/ScreenReader/Public/GenericPlatform/ScreenReaderApplicationMessageHandlerBase.h, строка 74 · prototype

```
void FScreenReaderApplicationMessageHandlerBase::FinishedReshapingWindow(const TSharedRef<FGenericWindow> & Window)
```

[Разбор связанной реализации](symbols-0322.md#sym-321072)

<a id="sym-321216"></a>

## FScreenReaderApplicationMessageHandlerBase::HandleDPIScaleChanged

Plugins/Experimental/ScreenReader/Source/ScreenReader/Public/GenericPlatform/ScreenReaderApplicationMessageHandlerBase.h, строка 75 · prototype

```
void FScreenReaderApplicationMessageHandlerBase::HandleDPIScaleChanged(const TSharedRef<FGenericWindow> & Window)
```

[Разбор связанной реализации](symbols-0322.md#sym-321073)

<a id="sym-321217"></a>

## FScreenReaderApplicationMessageHandlerBase::OnMovedWindow

Plugins/Experimental/ScreenReader/Source/ScreenReader/Public/GenericPlatform/ScreenReaderApplicationMessageHandlerBase.h, строка 76 · prototype

```
void FScreenReaderApplicationMessageHandlerBase::OnMovedWindow(const TSharedRef<FGenericWindow> & Window,const int32 X,const int32 Y)
```

[Разбор связанной реализации](symbols-0322.md#sym-321074)

<a id="sym-321218"></a>

## FScreenReaderApplicationMessageHandlerBase::OnWindowActivationChanged

Plugins/Experimental/ScreenReader/Source/ScreenReader/Public/GenericPlatform/ScreenReaderApplicationMessageHandlerBase.h, строка 77 · prototype

```
bool FScreenReaderApplicationMessageHandlerBase::OnWindowActivationChanged(const TSharedRef<FGenericWindow> & Window,const EWindowActivation ActivationType)
```

[Разбор связанной реализации](symbols-0322.md#sym-321075)

<a id="sym-321219"></a>

## FScreenReaderApplicationMessageHandlerBase::OnApplicationActivationChanged

Plugins/Experimental/ScreenReader/Source/ScreenReader/Public/GenericPlatform/ScreenReaderApplicationMessageHandlerBase.h, строка 78 · prototype

```
bool FScreenReaderApplicationMessageHandlerBase::OnApplicationActivationChanged(const bool IsActive)
```

[Разбор связанной реализации](symbols-0322.md#sym-321076)

<a id="sym-321220"></a>

## FScreenReaderApplicationMessageHandlerBase::OnConvertibleLaptopModeChanged

Plugins/Experimental/ScreenReader/Source/ScreenReader/Public/GenericPlatform/ScreenReaderApplicationMessageHandlerBase.h, строка 79 · prototype

```
bool FScreenReaderApplicationMessageHandlerBase::OnConvertibleLaptopModeChanged()
```

[Разбор связанной реализации](symbols-0322.md#sym-321077)

<a id="sym-321221"></a>

## FScreenReaderApplicationMessageHandlerBase::GetWindowZoneForPoint

Plugins/Experimental/ScreenReader/Source/ScreenReader/Public/GenericPlatform/ScreenReaderApplicationMessageHandlerBase.h, строка 80 · prototype

```
EWindowZone::Type FScreenReaderApplicationMessageHandlerBase::GetWindowZoneForPoint(const TSharedRef<FGenericWindow> & Window,const int32 X,const int32 Y)
```

[Разбор связанной реализации](symbols-0322.md#sym-321078)

<a id="sym-321222"></a>

## FScreenReaderApplicationMessageHandlerBase::OnWindowClose

Plugins/Experimental/ScreenReader/Source/ScreenReader/Public/GenericPlatform/ScreenReaderApplicationMessageHandlerBase.h, строка 81 · prototype

```
void FScreenReaderApplicationMessageHandlerBase::OnWindowClose(const TSharedRef<FGenericWindow> & Window)
```

[Разбор связанной реализации](symbols-0322.md#sym-321079)

<a id="sym-321223"></a>

## FScreenReaderApplicationMessageHandlerBase::OnDragEnterText

Plugins/Experimental/ScreenReader/Source/ScreenReader/Public/GenericPlatform/ScreenReaderApplicationMessageHandlerBase.h, строка 82 · prototype

```
EDropEffect::Type FScreenReaderApplicationMessageHandlerBase::OnDragEnterText(const TSharedRef<FGenericWindow> & Window,const FString & Text)
```

[Разбор связанной реализации](symbols-0322.md#sym-321080)

<a id="sym-321224"></a>

## FScreenReaderApplicationMessageHandlerBase::OnDragEnterFiles

Plugins/Experimental/ScreenReader/Source/ScreenReader/Public/GenericPlatform/ScreenReaderApplicationMessageHandlerBase.h, строка 83 · prototype

```
EDropEffect::Type FScreenReaderApplicationMessageHandlerBase::OnDragEnterFiles(const TSharedRef<FGenericWindow> & Window,const TArray<FString> & Files)
```

[Разбор связанной реализации](symbols-0322.md#sym-321081)

<a id="sym-321225"></a>

## FScreenReaderApplicationMessageHandlerBase::OnDragEnterExternal

Plugins/Experimental/ScreenReader/Source/ScreenReader/Public/GenericPlatform/ScreenReaderApplicationMessageHandlerBase.h, строка 84 · prototype

```
EDropEffect::Type FScreenReaderApplicationMessageHandlerBase::OnDragEnterExternal(const TSharedRef<FGenericWindow> & Window,const FString & Text,const TArray<FString> & Files)
```

[Разбор связанной реализации](symbols-0322.md#sym-321082)

<a id="sym-321226"></a>

## FScreenReaderApplicationMessageHandlerBase::OnDragOver

Plugins/Experimental/ScreenReader/Source/ScreenReader/Public/GenericPlatform/ScreenReaderApplicationMessageHandlerBase.h, строка 85 · prototype

```
EDropEffect::Type FScreenReaderApplicationMessageHandlerBase::OnDragOver(const TSharedPtr<FGenericWindow> & Window)
```

[Разбор связанной реализации](symbols-0322.md#sym-321083)

<a id="sym-321227"></a>

## FScreenReaderApplicationMessageHandlerBase::OnDragLeave

Plugins/Experimental/ScreenReader/Source/ScreenReader/Public/GenericPlatform/ScreenReaderApplicationMessageHandlerBase.h, строка 86 · prototype

```
void FScreenReaderApplicationMessageHandlerBase::OnDragLeave(const TSharedPtr<FGenericWindow> & Window)
```

[Разбор связанной реализации](symbols-0322.md#sym-321084)

<a id="sym-321228"></a>

## FScreenReaderApplicationMessageHandlerBase::OnDragDrop

Plugins/Experimental/ScreenReader/Source/ScreenReader/Public/GenericPlatform/ScreenReaderApplicationMessageHandlerBase.h, строка 87 · prototype

```
EDropEffect::Type FScreenReaderApplicationMessageHandlerBase::OnDragDrop(const TSharedPtr<FGenericWindow> & Window)
```

[Разбор связанной реализации](symbols-0322.md#sym-321085)

<a id="sym-321229"></a>

## FScreenReaderApplicationMessageHandlerBase::OnWindowAction

Plugins/Experimental/ScreenReader/Source/ScreenReader/Public/GenericPlatform/ScreenReaderApplicationMessageHandlerBase.h, строка 88 · prototype

```
bool FScreenReaderApplicationMessageHandlerBase::OnWindowAction(const TSharedRef<FGenericWindow> & Window,const EWindowAction::Type InActionType)
```

[Разбор связанной реализации](symbols-0322.md#sym-321086)

<a id="sym-321230"></a>

## FScreenReaderBase::FScreenReaderBase

Plugins/Experimental/ScreenReader/Source/ScreenReader/Public/GenericPlatform/ScreenReaderBase.h, строка 25 · prototype

```
FScreenReaderBase::FScreenReaderBase()
```

Явное объявление · строки 25–25

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-321231"></a>

## FScreenReaderBase::FScreenReaderBase

Plugins/Experimental/ScreenReader/Source/ScreenReader/Public/GenericPlatform/ScreenReaderBase.h, строка 26 · prototype

```
FScreenReaderBase::FScreenReaderBase(const TSharedRef<GenericApplication> & InPlatformApplication)
```

[Разбор связанной реализации](symbols-0322.md#sym-321087)

<a id="sym-321232"></a>

## FScreenReaderBase::FScreenReaderBase

Plugins/Experimental/ScreenReader/Source/ScreenReader/Public/GenericPlatform/ScreenReaderBase.h, строка 28 · prototype

```
FScreenReaderBase::FScreenReaderBase(const FScreenReaderBase & Other)
```

Явное объявление · строки 28–28

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-321233"></a>

## FScreenReaderBase::operator =

Plugins/Experimental/ScreenReader/Source/ScreenReader/Public/GenericPlatform/ScreenReaderBase.h, строка 29 · prototype

```
FScreenReaderBase & FScreenReaderBase::operator =(const FScreenReaderBase & Other)
```

Явное объявление · строки 29–29

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-321234"></a>

## FScreenReaderBase::~FScreenReaderBase

Plugins/Experimental/ScreenReader/Source/ScreenReader/Public/GenericPlatform/ScreenReaderBase.h, строка 30 · prototype

```
FScreenReaderBase::~FScreenReaderBase()
```

[Разбор связанной реализации](symbols-0322.md#sym-321088)

<a id="sym-321235"></a>

## FScreenReaderBase::SetScreenReaderApplicationMessageHandler

Plugins/Experimental/ScreenReader/Source/ScreenReader/Public/GenericPlatform/ScreenReaderBase.h, строка 32 · function

```
void FScreenReaderBase::SetScreenReaderApplicationMessageHandler(const TSharedRef<FScreenReaderApplicationMessageHandlerBase> & InScreenReaderApplicationMessageHandler)
```

Выполняет присваивание ScreenReaderApplicationMessageHandler из InScreenReaderApplicationMessageHandler. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 32–32

```
32 Записывает в ScreenReaderApplicationMessageHandler значение InScreenReaderApplicationMessageHandler
```

<a id="sym-321236"></a>

## FScreenReaderBase::Activate

Plugins/Experimental/ScreenReader/Source/ScreenReader/Public/GenericPlatform/ScreenReaderBase.h, строка 39 · prototype

```
void FScreenReaderBase::Activate()
```

[Разбор связанной реализации](symbols-0322.md#sym-321089)

Комментарий исходника

```
Activates the screen reader and sets up the screen reader framework if the screen reader is inactive.
Once this is called, the screen reader can intercept application messages, perform input pre-processing and dispatch accessibility events to the registered screen reader users.
OnActivated() is called at the end of the function. Users can override the function to perform additional setup.
@see OnActivated()
```

<a id="sym-321237"></a>

## FScreenReaderBase::Deactivate

Plugins/Experimental/ScreenReader/Source/ScreenReader/Public/GenericPlatform/ScreenReaderBase.h, строка 46 · prototype

```
void FScreenReaderBase::Deactivate()
```

[Разбор связанной реализации](symbols-0322.md#sym-321090)

Комментарий исходника

```
Deactivates the screen reader and tears down the screen reading framework if the screen reader is active.
The screen reader will no longer intercept application input messages and no accessible events will be dispatched to the registered screen reader users. 
OnDeactivated() is called at the start of this function. Users can override the function to perform additional teardown.
@see OnDeactivated()
```

<a id="sym-321238"></a>

## FScreenReaderBase::IsActive

Plugins/Experimental/ScreenReader/Source/ScreenReader/Public/GenericPlatform/ScreenReaderBase.h, строка 48 · function

```
bool FScreenReaderBase::IsActive() const
```

AST · строки 48–48

```
48 Возвращает bActive
```

<a id="sym-321239"></a>

## FScreenReaderBase::RegisterUser

Plugins/Experimental/ScreenReader/Source/ScreenReader/Public/GenericPlatform/ScreenReaderBase.h, строка 54 · prototype

```
bool FScreenReaderBase::RegisterUser(int32 InUserId)
```

[Разбор связанной реализации](symbols-0322.md#sym-321091)

Комментарий исходника

```
Registers a provided user Id to the screen reader framework and allows the user to receive and respond to accessible events and accessible input.
Does nothing if the passed in Id is already registered.
@ return Returns true if the Id is successfully registered with the screen reader. Else returns false.
```

<a id="sym-321240"></a>

## FScreenReaderBase::UnregisterUser

Plugins/Experimental/ScreenReader/Source/ScreenReader/Public/GenericPlatform/ScreenReaderBase.h, строка 61 · prototype

```
bool FScreenReaderBase::UnregisterUser(int32 InUserId)
```

[Разбор связанной реализации](symbols-0322.md#sym-321092)

Комментарий исходника

```
Unregisters a provided user Id from the screen reader framework and deactivates the user. The unregistered user will no longer receive or respond to accessible events and input.
Nothing will happen if the provided user Id has not been registered with the screen reader. 
@param InUserId The user Id to unregister from the screen reader framework.
@return Returns true if the provided user Id has been successfully unregistered. Else returns false.
```

<a id="sym-321241"></a>

## FScreenReaderBase::IsUserRegistered

Plugins/Experimental/ScreenReader/Source/ScreenReader/Public/GenericPlatform/ScreenReaderBase.h, строка 66 · prototype

```
bool FScreenReaderBase::IsUserRegistered(int32 InUserId) const
```

[Разбор связанной реализации](symbols-0322.md#sym-321093)

Комментарий исходника

```
Returns true if the passed in user Id is already registered. Else returns false.
@param InUserId The user Id to check for registration.
```

<a id="sym-321242"></a>

## FScreenReaderBase::UnregisterAllUsers

Plugins/Experimental/ScreenReader/Source/ScreenReader/Public/GenericPlatform/ScreenReaderBase.h, строка 68 · prototype

```
void FScreenReaderBase::UnregisterAllUsers()
```

[Разбор связанной реализации](symbols-0322.md#sym-321094)

Комментарий исходника

```
Unregisteres all screen reader users. No users can receive or respond to accessible events or accessible input upon calling this function.
```

<a id="sym-321243"></a>

## FScreenReaderBase::GetUserChecked

Plugins/Experimental/ScreenReader/Source/ScreenReader/Public/GenericPlatform/ScreenReaderBase.h, строка 75 · prototype

```
TSharedRef<FScreenReaderUser> FScreenReaderBase::GetUserChecked(int32 InUserId) const
```

[Разбор связанной реализации](symbols-0322.md#sym-321095)

Комментарий исходника

```
Returns the screen reader user associated with the passed in Id. An assertion will trigger if the User Id is not registered. 
It is up to the user to ensure that the Id is valid and mapped to a valid screen reader user.
@param InUserId The Id of the screen reader user to be retrieved.
@return The screen reader user associated with the passed in Id
```

<a id="sym-321244"></a>

## FScreenReaderBase::GetUser

Plugins/Experimental/ScreenReader/Source/ScreenReader/Public/GenericPlatform/ScreenReaderBase.h, строка 81 · prototype

```
TSharedPtr<FScreenReaderUser> FScreenReaderBase::GetUser(int32 InUserId) const
```

[Разбор связанной реализации](symbols-0322.md#sym-321096)

Комментарий исходника

```
Returns a screen reader user associated with the passed in Id if the Id is registered. Otherwise, a nullptr is returned.
@param InUserId The user Id of the screen reader to be retrieved.
@return The screen reader user associated with the Id if the user is registered. Else nullptr.
```

<a id="sym-321245"></a>

## FScreenReaderBase::OnActivate

Plugins/Experimental/ScreenReader/Source/ScreenReader/Public/GenericPlatform/ScreenReaderBase.h, строка 89 · function

```
void FScreenReaderBase::OnActivate()
```

AST · строки 89–89

```
89 Пустое тело функции.
```

<a id="sym-321246"></a>

## FScreenReaderBase::OnDeactivate

Plugins/Experimental/ScreenReader/Source/ScreenReader/Public/GenericPlatform/ScreenReaderBase.h, строка 94 · function

```
void FScreenReaderBase::OnDeactivate()
```

AST · строки 94–94

```
94 Пустое тело функции.
```

<a id="sym-321247"></a>

## FScreenReaderBase::OnAccessibleEventRaised

Plugins/Experimental/ScreenReader/Source/ScreenReader/Public/GenericPlatform/ScreenReaderBase.h, строка 101 · prototype

```
void FScreenReaderBase::OnAccessibleEventRaised(const FAccessibleEventArgs & Args)
```

Явное объявление · строки 101–101

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-321248"></a>

## FScreenReaderBase::GetPlatformApplicationWeak

Plugins/Experimental/ScreenReader/Source/ScreenReader/Public/GenericPlatform/ScreenReaderBase.h, строка 103 · function

```
TWeakPtr<GenericApplication> FScreenReaderBase::GetPlatformApplicationWeak() const
```

AST · строки 103–106

```
105 Возвращает PlatformApplication
```

<a id="sym-321249"></a>

## FScreenReaderReply::FScreenReaderReply

Plugins/Experimental/ScreenReader/Source/ScreenReader/Public/GenericPlatform/ScreenReaderReply.h, строка 17 · prototype

```
FScreenReaderReply::FScreenReaderReply()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-321250"></a>

## FScreenReaderReply::~FScreenReaderReply

Plugins/Experimental/ScreenReader/Source/ScreenReader/Public/GenericPlatform/ScreenReaderReply.h, строка 18 · prototype

```
FScreenReaderReply::~FScreenReaderReply()
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-321251"></a>

## FScreenReaderReply::Handled

Plugins/Experimental/ScreenReader/Source/ScreenReader/Public/GenericPlatform/ScreenReaderReply.h, строка 20 · function

```
FScreenReaderReply FScreenReaderReply::Handled()
```

Возвращает результат FScreenReaderReply с аргументами true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–23

```
22 Возвращает FScreenReaderReply(true)
```

<a id="sym-321252"></a>

## FScreenReaderReply::Unhandled

Plugins/Experimental/ScreenReader/Source/ScreenReader/Public/GenericPlatform/ScreenReaderReply.h, строка 25 · function

```
FScreenReaderReply FScreenReaderReply::Unhandled()
```

Возвращает результат FScreenReaderReply с аргументами false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–28

```
27 Возвращает FScreenReaderReply(false)
```

<a id="sym-321253"></a>

## FScreenReaderReply::IsHandled

Plugins/Experimental/ScreenReader/Source/ScreenReader/Public/GenericPlatform/ScreenReaderReply.h, строка 30 · function

```
bool FScreenReaderReply::IsHandled() const
```

AST · строки 30–33

```
32 Возвращает bHandled
```

<a id="sym-321254"></a>

## FScreenReaderReply::FScreenReaderReply

Plugins/Experimental/ScreenReader/Source/ScreenReader/Public/GenericPlatform/ScreenReaderReply.h, строка 35 · function

```
FScreenReaderReply::FScreenReaderReply(bool bInHandled)
```

AST · строки 35–39

```
36 Инициализирует — : bHandled(bInHandled)
37 Пустое тело функции.
```

<a id="sym-321255"></a>

## FScreenReaderUser::FScreenReaderUser

Plugins/Experimental/ScreenReader/Source/ScreenReader/Public/GenericPlatform/ScreenReaderUser.h, строка 28 · prototype

```
FScreenReaderUser::FScreenReaderUser(FAccessibleUserIndex InUserIndex)
```

[Разбор связанной реализации](symbols-0322.md#sym-321097)

<a id="sym-321256"></a>

## FScreenReaderUser::~FScreenReaderUser

Plugins/Experimental/ScreenReader/Source/ScreenReader/Public/GenericPlatform/ScreenReaderUser.h, строка 29 · prototype

```
FScreenReaderUser::~FScreenReaderUser()
```

[Разбор связанной реализации](symbols-0322.md#sym-321098)

<a id="sym-321257"></a>

## FScreenReaderUser::RequestSpeak

Plugins/Experimental/ScreenReader/Source/ScreenReader/Public/GenericPlatform/ScreenReaderUser.h, строка 52 · prototype

```
FScreenReaderReply FScreenReaderUser::RequestSpeak(FScreenReaderAnnouncement InAnnouncement)
```

[Разбор связанной реализации](symbols-0322.md#sym-321101)

Комментарий исходника

```
Requests an announcement to be spoken to the screen reader user. This is the main mechanism to provide text to speech auditory feedback
to users.
Calling this function does not guarantee that the announcement will be spoken via text to speech and be 
heard by a user.
All announcements spoken via text to speech will be asynchronous and iwll not block the game thread. 
If the screen reader user is active and no announcements are currently spoken, the announcement will be spoken immediately.
If another announcement is currently being spoken, the passed in announcement could be queued or interrupt the currently spoken announcement.
Examples:
TSharedRef<FScreenReaderUser> MyUser = ScreenReader->GetUser(MyScreenReaderUserIndex);
// All announcements to be spoken should be localized to provide language support for the text to speech system.
static const FText MyText = LOCTEXT("ExampleUserFeedback", "Feedback to user.");
// This makes the announcement interrupt any currently spoken announcement with lower priority and is played immediately. The announcement will be uninterruptable and guarantees the user will hear the announcement.
// Use this sparingly for only critical information that the user needs to hear such as registration to the screen reader or important in game events.
MyUser->RequestSpeak(FScreenReaderAnnouncement(MyText.ToString(), FScreenReaderAnnouncementInfo::Important()));
// This makes the announcement a feedback for a user action or event. It is interruptable.
// Use this to alert users to an action they performed 
MyUser->RequestSpeak(FScreenReaderAnnouncement(MyText.ToString(), FScreenReaderAnnouncementInfo::UserFeedback()));
@param InAnnouncement - The announcement requested to be spoken to the screen reader user
@return FScreenReaderReply::Handled() if the request was successfully processed. Else return FScreenReader::Unhandled()
@see FScreenReaderAnnouncement, FScreenReaderAnnouncementInfo
```

<a id="sym-321258"></a>

## FScreenReaderUser::StopSpeaking

Plugins/Experimental/ScreenReader/Source/ScreenReader/Public/GenericPlatform/ScreenReaderUser.h, строка 58 · prototype

```
FScreenReaderReply FScreenReaderUser::StopSpeaking()
```

[Разбор связанной реализации](symbols-0322.md#sym-321102)

Комментарий исходника

```
Immediately stops speaking any currently spoken announcement.
Does nothing if there is no announcement currently being spoken. 
@return FScreenReader::Handled() if the request to stop speaking is successfully processed. Else returns FScreenReaderReply::Unhandled()
```

<a id="sym-321259"></a>

## FScreenReaderUser::IsSpeaking

Plugins/Experimental/ScreenReader/Source/ScreenReader/Public/GenericPlatform/ScreenReaderUser.h, строка 60 · prototype

```
bool FScreenReaderUser::IsSpeaking() const
```

[Разбор связанной реализации](symbols-0322.md#sym-321103)

Комментарий исходника

```
Returns true if an announcement is currently being spoken. Else returns false.
```

<a id="sym-321260"></a>

## FScreenReaderUser::RequestSpeakWidget

Plugins/Experimental/ScreenReader/Source/ScreenReader/Public/GenericPlatform/ScreenReaderUser.h, строка 67 · prototype

```
FScreenReaderReply FScreenReaderUser::RequestSpeakWidget(const TSharedRef<IAccessibleWidget> & InWidget)
```

[Разбор связанной реализации](symbols-0322.md#sym-321104)

Комментарий исходника

```
Requests the information about an accessibility widget to be read out to a user.
The same guarantees about the announcement being spoken in RequestSpeak() apply for this function.
@param InWidget The widget to ahve its contents spoken to a user.
@return FScreenReaderReply::Handled() if the widget's information is successfully spoken. Else returns FScreenReaderReply::Unhandled();
```

<a id="sym-321261"></a>

## FScreenReaderUser::GetSpeechVolume

Plugins/Experimental/ScreenReader/Source/ScreenReader/Public/GenericPlatform/ScreenReaderUser.h, строка 69 · prototype

```
float FScreenReaderUser::GetSpeechVolume() const
```

[Разбор связанной реализации](symbols-0322.md#sym-321105)

Комментарий исходника

```
Returns the speech volume for text to speech. Value will be between 0.0f and 1.0f.
```

<a id="sym-321262"></a>

## FScreenReaderUser::SetSpeechVolume

Plugins/Experimental/ScreenReader/Source/ScreenReader/Public/GenericPlatform/ScreenReaderUser.h, строка 74 · prototype

```
FScreenReaderReply FScreenReaderUser::SetSpeechVolume(float InVolume)
```

[Разбор связанной реализации](symbols-0322.md#sym-321106)

Комментарий исходника

```
Sets the speech volume for text to speech to speak at. The passed in value will be clamped between 0.0f and 1.0f.
@return FScreenReaderReply::Handled() if the volume is successfully set. Else FScreenReader::Unhandled() is returned.
```

<a id="sym-321263"></a>

## FScreenReaderUser::GetSpeechRate

Plugins/Experimental/ScreenReader/Source/ScreenReader/Public/GenericPlatform/ScreenReaderUser.h, строка 76 · prototype

```
float FScreenReaderUser::GetSpeechRate() const
```

[Разбор связанной реализации](symbols-0322.md#sym-321107)

Комментарий исходника

```
Returns the speech rate text to speech is speaking at for this user. Value will be between 0.0f and 1.0f.
```

<a id="sym-321264"></a>

## FScreenReaderUser::SetSpeechRate

Plugins/Experimental/ScreenReader/Source/ScreenReader/Public/GenericPlatform/ScreenReaderUser.h, строка 81 · prototype

```
FScreenReaderReply FScreenReaderUser::SetSpeechRate(float InRate)
```

[Разбор связанной реализации](symbols-0322.md#sym-321108)

Комментарий исходника

```
Sets the speech rate text to speech will speak at for this user. Passed in value is clamped between 0.0f and 1.0f.
@return FScreenReaderReply::Handled() if the speech rate is successfully set. Else, FScreenReaderReply::Unhandled() is returned.
```

<a id="sym-321265"></a>

## FScreenReaderUser::MuteSpeech

Plugins/Experimental/ScreenReader/Source/ScreenReader/Public/GenericPlatform/ScreenReaderUser.h, строка 86 · prototype

```
FScreenReaderReply FScreenReaderUser::MuteSpeech()
```

[Разбор связанной реализации](symbols-0322.md#sym-321109)

Комментарий исходника

```
Mutes the text to speech for this user so requests to speak strings will be inaudible.
@return FScreenReaderReply::Handled() if the text to speech is successfully muted. Else, FScreenReaderReply::Unhandled() is returned.
```

<a id="sym-321266"></a>

## FScreenReaderUser::UnmuteSpeech

Plugins/Experimental/ScreenReader/Source/ScreenReader/Public/GenericPlatform/ScreenReaderUser.h, строка 91 · prototype

```
FScreenReaderReply FScreenReaderUser::UnmuteSpeech()
```

[Разбор связанной реализации](symbols-0322.md#sym-321110)

Комментарий исходника

```
Unmutes the text to speech for this user so that requests to speak strings will be audible again.
@return FScreenReaderReply::Handled() if the text to speech si successfully unmuted. Else, FScreenReaderReply::Unhandled() is returned.
```

<a id="sym-321267"></a>

## FScreenReaderUser::IsSpeechMuted

Plugins/Experimental/ScreenReader/Source/ScreenReader/Public/GenericPlatform/ScreenReaderUser.h, строка 93 · prototype

```
bool FScreenReaderUser::IsSpeechMuted() const
```

[Разбор связанной реализации](symbols-0322.md#sym-321111)

Комментарий исходника

```
Returns true if the text to speech for this user is muted. Else returns false.
```

<a id="sym-321268"></a>

## FScreenReaderUser::SetNavigationPolicy

Plugins/Experimental/ScreenReader/Source/ScreenReader/Public/GenericPlatform/ScreenReaderUser.h, строка 98 · prototype

```
void FScreenReaderUser::SetNavigationPolicy(const TSharedRef<IScreenReaderNavigationPolicy> & InNavigationPolicy)
```

[Разбор связанной реализации](symbols-0322.md#sym-321113)

Комментарий исходника

```
Sets the navigation policy this screen reader user will be using. The screen reader navigation policy will affect all functionality to do with shifting focus to the next available widget.
```

<a id="sym-321269"></a>

## FScreenReaderUser::NavigateToNextSibling

Plugins/Experimental/ScreenReader/Source/ScreenReader/Public/GenericPlatform/ScreenReaderUser.h, строка 103 · prototype

```
FScreenReaderReply FScreenReaderUser::NavigateToNextSibling()
```

[Разбор связанной реализации](symbols-0322.md#sym-321114)

Комментарий исходника

```
Shifts focus to the next sibling from the user's currently focused accessible widget based on the current navigation policy.
@return FScreenReaderReply::Handled() if focus has successfully shifted to a next sibling from the currently focused accessible widget. Else returns FScreenReaderReply::Unhandled()
```

<a id="sym-321270"></a>

## FScreenReaderUser::NavigateToPreviousSibling

Plugins/Experimental/ScreenReader/Source/ScreenReader/Public/GenericPlatform/ScreenReaderUser.h, строка 108 · prototype

```
FScreenReaderReply FScreenReaderUser::NavigateToPreviousSibling()
```

[Разбор связанной реализации](symbols-0322.md#sym-321115)

Комментарий исходника

```
Shifts focus to the previous sibling from the user's currently focused accessible widget based on the current navigation policy.
@return FScreenReaderReply::Handled() if focus has successfully shifted to a previous sibling from the currently focused accessible widget. Else returns FScreenReaderReply::Unhandled()
```

<a id="sym-321271"></a>

## FScreenReaderUser::NavigateToFirstAncestor

Plugins/Experimental/ScreenReader/Source/ScreenReader/Public/GenericPlatform/ScreenReaderUser.h, строка 113 · prototype

```
FScreenReaderReply FScreenReaderUser::NavigateToFirstAncestor()
```

[Разбор связанной реализации](symbols-0322.md#sym-321116)

Комментарий исходника

```
Shifts focus to the first ancestor of the user's currently focused accessible widget based on the current navigation policy.
@return FScreenReaderReply::Handled() if focus has successfully shifted to the first ancestor of the currently focused accessible widget. Else returns FScreenReaderReply::Unhandled()
```

<a id="sym-321272"></a>

## FScreenReaderUser::NavigateToFirstChild

Plugins/Experimental/ScreenReader/Source/ScreenReader/Public/GenericPlatform/ScreenReaderUser.h, строка 119 · prototype

```
FScreenReaderReply FScreenReaderUser::NavigateToFirstChild()
```

[Разбор связанной реализации](symbols-0322.md#sym-321117)

Комментарий исходника

```
Shifts focus to the first child from the user's currently focused accessible widget based on the current navigation policy.
Focus is unaffected if the user's currently focused accessible widget has no children.
@return FScreenReaderReply::Handled() if focus has successfully shifted to the first child from the currently focused accessible widget based on the navigation policy. Else returns FScreenReaderReply::Unhandled()
```

<a id="sym-321273"></a>

## FScreenReaderUser::NavigateToNextWidgetInHierarchy

Plugins/Experimental/ScreenReader/Source/ScreenReader/Public/GenericPlatform/ScreenReaderUser.h, строка 125 · prototype

```
FScreenReaderReply FScreenReaderUser::NavigateToNextWidgetInHierarchy()
```

[Разбор связанной реализации](symbols-0322.md#sym-321118)

Комментарий исходника

```
Shifts focus to the logical next widget in the accessible widget hierarchy from the user's currently focused accessible widget based on the current navigation policy.
See IAccessibleWidget::GetNextWidgetInHierarchy for an explanation of what the logical next widget in the accessible hierarchy means.
@return FScreenReaderReply::Handled() if focus has successfully shifted to a next widget from the currently focused accessible widget. Else returns FScreenReaderReply::Unhandled()
```

<a id="sym-321274"></a>

## FScreenReaderUser::NavigateToPreviousWidgetInHierarchy

Plugins/Experimental/ScreenReader/Source/ScreenReader/Public/GenericPlatform/ScreenReaderUser.h, строка 131 · prototype

```
FScreenReaderReply FScreenReaderUser::NavigateToPreviousWidgetInHierarchy()
```

[Разбор связанной реализации](symbols-0322.md#sym-321119)

Комментарий исходника

```
Shifts focus to the logical previous widget in the accessible widget hierarchy from the user's currently focused accessible widget based on the current navigation policy.
See IAccessibleWidget::GetPreviousWidgetInHierarchy for an explanation of what the logical previous widget in the accessible hierarchy means.
@return FScreenReaderReply::Handled() if focus has successfully shifted to a logical previous widget from the currently focused accessible widget. Else returns FScreenReaderReply::Unhandled()
```

<a id="sym-321275"></a>

## FScreenReaderUser::Activate

Plugins/Experimental/ScreenReader/Source/ScreenReader/Public/GenericPlatform/ScreenReaderUser.h, строка 136 · prototype

```
void FScreenReaderUser::Activate()
```

[Разбор связанной реализации](symbols-0322.md#sym-321099)

Комментарий исходника

```
Activates the screen reader user and fulfill requests for accessibility services such as text to speech that clients can make.
When screen reader users are firstr registered with a screen reader, they are deactivated by default. Users must explicitly activate the screen reader user.
```

<a id="sym-321276"></a>

## FScreenReaderUser::Deactivate

Plugins/Experimental/ScreenReader/Source/ScreenReader/Public/GenericPlatform/ScreenReaderUser.h, строка 141 · prototype

```
void FScreenReaderUser::Deactivate()
```

[Разбор связанной реализации](symbols-0322.md#sym-321100)

Комментарий исходника

```
Deactivates the screen reader and disables all announcement and text to speech services
making them do nothing.
```

<a id="sym-321277"></a>

## FScreenReaderUser::IsActive

Plugins/Experimental/ScreenReader/Source/ScreenReader/Public/GenericPlatform/ScreenReaderUser.h, строка 143 · function

```
bool FScreenReaderUser::IsActive() const
```

AST · строки 143–146

```
145 Возвращает bActive
```

<a id="sym-321278"></a>

## FScreenReaderUser::OnUnregistered

Plugins/Experimental/ScreenReader/Source/ScreenReader/Public/GenericPlatform/ScreenReaderUser.h, строка 150 · prototype

```
void FScreenReaderUser::OnUnregistered()
```

[Разбор связанной реализации](symbols-0322.md#sym-321112)

Комментарий исходника

```
~ Begin FGenericAccessibleUser interface
```

<a id="sym-321279"></a>

## IScreenReaderNavigationPolicy::~IScreenReaderNavigationPolicy

Plugins/Experimental/ScreenReader/Source/ScreenReader/Public/Navigation/ScreenReaderNavigationPolicy.h, строка 17 · prototype

```
IScreenReaderNavigationPolicy::~IScreenReaderNavigationPolicy()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-321280"></a>

## IScreenReaderNavigationPolicy::GetNextSiblingFrom

Plugins/Experimental/ScreenReader/Source/ScreenReader/Public/Navigation/ScreenReaderNavigationPolicy.h, строка 19 · prototype

```
TSharedPtr<IAccessibleWidget> IScreenReaderNavigationPolicy::GetNextSiblingFrom(const TSharedRef<IAccessibleWidget> & Source) const
```

Явное объявление · строки 19–19

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-321281"></a>

## IScreenReaderNavigationPolicy::GetPreviousSiblingFrom

Plugins/Experimental/ScreenReader/Source/ScreenReader/Public/Navigation/ScreenReaderNavigationPolicy.h, строка 21 · prototype

```
TSharedPtr<IAccessibleWidget> IScreenReaderNavigationPolicy::GetPreviousSiblingFrom(const TSharedRef<IAccessibleWidget> & Source) const
```

Явное объявление · строки 21–21

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-321282"></a>

## IScreenReaderNavigationPolicy::GetFirstAncestorFrom

Plugins/Experimental/ScreenReader/Source/ScreenReader/Public/Navigation/ScreenReaderNavigationPolicy.h, строка 23 · prototype

```
TSharedPtr<IAccessibleWidget> IScreenReaderNavigationPolicy::GetFirstAncestorFrom(const TSharedRef<IAccessibleWidget> & Source) const
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-321283"></a>

## IScreenReaderNavigationPolicy::GetFirstChildFrom

Plugins/Experimental/ScreenReader/Source/ScreenReader/Public/Navigation/ScreenReaderNavigationPolicy.h, строка 25 · prototype

```
TSharedPtr<IAccessibleWidget> IScreenReaderNavigationPolicy::GetFirstChildFrom(const TSharedRef<IAccessibleWidget> & Source) const
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-321284"></a>

## IScreenReaderNavigationPolicy::GetNextWidgetInHierarchyFrom

Plugins/Experimental/ScreenReader/Source/ScreenReader/Public/Navigation/ScreenReaderNavigationPolicy.h, строка 31 · prototype

```
TSharedPtr<IAccessibleWidget> IScreenReaderNavigationPolicy::GetNextWidgetInHierarchyFrom(const TSharedRef<IAccessibleWidget> & Source) const
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-321285"></a>

## IScreenReaderNavigationPolicy::GetPreviousWidgetInHierarchyFrom

Plugins/Experimental/ScreenReader/Source/ScreenReader/Public/Navigation/ScreenReaderNavigationPolicy.h, строка 37 · prototype

```
TSharedPtr<IAccessibleWidget> IScreenReaderNavigationPolicy::GetPreviousWidgetInHierarchyFrom(const TSharedRef<IAccessibleWidget> & Source) const
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-321286"></a>

## FScreenReaderDefaultNavigationPolicy::FScreenReaderDefaultNavigationPredicate::operator ()

Plugins/Experimental/ScreenReader/Source/ScreenReader/Public/Navigation/ScreenReaderNavigationPolicy.h, строка 45 · function

```
bool FScreenReaderDefaultNavigationPolicy::FScreenReaderDefaultNavigationPredicate::operator ()(const TSharedRef<IAccessibleWidget> & InWidget) const
```

Возвращает результат InWidget->CanCurrentlyAcceptAccessibleFocus без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–48

```
47 Возвращает InWidget->CanCurrentlyAcceptAccessibleFocus()
```

<a id="sym-321287"></a>

## FScreenReaderDefaultNavigationPolicy::~FScreenReaderDefaultNavigationPolicy

Plugins/Experimental/ScreenReader/Source/ScreenReader/Public/Navigation/ScreenReaderNavigationPolicy.h, строка 50 · prototype

```
FScreenReaderDefaultNavigationPolicy::~FScreenReaderDefaultNavigationPolicy()
```

Явное объявление · строки 50–50

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-321288"></a>

## FScreenReaderDefaultNavigationPolicy::GetNextSiblingFrom

Plugins/Experimental/ScreenReader/Source/ScreenReader/Public/Navigation/ScreenReaderNavigationPolicy.h, строка 52 · function

```
TSharedPtr<IAccessibleWidget> FScreenReaderDefaultNavigationPolicy::GetNextSiblingFrom(const TSharedRef<IAccessibleWidget> & Source) const
```

AST · строки 52–55

```
54 Возвращает IAccessibleWidget::SearchForNextSiblingFrom(Source, FScreenReaderDefaultNavigationPredicate())
```

<a id="sym-321289"></a>

## FScreenReaderDefaultNavigationPolicy::GetPreviousSiblingFrom

Plugins/Experimental/ScreenReader/Source/ScreenReader/Public/Navigation/ScreenReaderNavigationPolicy.h, строка 56 · function

```
TSharedPtr<IAccessibleWidget> FScreenReaderDefaultNavigationPolicy::GetPreviousSiblingFrom(const TSharedRef<IAccessibleWidget> & Source) const
```

AST · строки 56–59

```
58 Возвращает IAccessibleWidget::SearchForPreviousSiblingFrom(Source, FScreenReaderDefaultNavigationPredicate())
```

<a id="sym-321290"></a>

## FScreenReaderDefaultNavigationPolicy::GetFirstAncestorFrom

Plugins/Experimental/ScreenReader/Source/ScreenReader/Public/Navigation/ScreenReaderNavigationPolicy.h, строка 60 · function

```
TSharedPtr<IAccessibleWidget> FScreenReaderDefaultNavigationPolicy::GetFirstAncestorFrom(const TSharedRef<IAccessibleWidget> & Source) const
```

AST · строки 60–63

```
62 Возвращает IAccessibleWidget::SearchForAncestorFrom(Source, FScreenReaderDefaultNavigationPredicate())
```

<a id="sym-321291"></a>

## FScreenReaderDefaultNavigationPolicy::GetFirstChildFrom

Plugins/Experimental/ScreenReader/Source/ScreenReader/Public/Navigation/ScreenReaderNavigationPolicy.h, строка 64 · function

```
TSharedPtr<IAccessibleWidget> FScreenReaderDefaultNavigationPolicy::GetFirstChildFrom(const TSharedRef<IAccessibleWidget> & Source) const
```

AST · строки 64–67

```
66 Возвращает IAccessibleWidget::SearchForFirstChildFrom(Source, FScreenReaderDefaultNavigationPredicate())
```

<a id="sym-321292"></a>

## FScreenReaderDefaultNavigationPolicy::GetNextWidgetInHierarchyFrom

Plugins/Experimental/ScreenReader/Source/ScreenReader/Public/Navigation/ScreenReaderNavigationPolicy.h, строка 68 · function

```
TSharedPtr<IAccessibleWidget> FScreenReaderDefaultNavigationPolicy::GetNextWidgetInHierarchyFrom(const TSharedRef<IAccessibleWidget> & Source) const
```

AST · строки 68–71

```
70 Возвращает IAccessibleWidget::SearchForNextWidgetInHierarchyFrom(Source, FScreenReaderDefaultNavigationPredicate())
```

<a id="sym-321293"></a>

## FScreenReaderDefaultNavigationPolicy::GetPreviousWidgetInHierarchyFrom

Plugins/Experimental/ScreenReader/Source/ScreenReader/Public/Navigation/ScreenReaderNavigationPolicy.h, строка 72 · function

```
TSharedPtr<IAccessibleWidget> FScreenReaderDefaultNavigationPolicy::GetPreviousWidgetInHierarchyFrom(const TSharedRef<IAccessibleWidget> & Source) const
```

AST · строки 72–75

```
74 Возвращает IAccessibleWidget::SearchForPreviousWidgetInHierarchyFrom(Source, FScreenReaderDefaultNavigationPredicate())
```

<a id="sym-321294"></a>

## FGenericPlatformSecuritySandbox::Init

Plugins/Experimental/SecuritySandbox/Source/SecuritySandbox/Private/GenericPlatform/GenericPlatformSecuritySandbox.cpp, строка 8 · function

```
void FGenericPlatformSecuritySandbox::Init()
```

AST · строки 8–17

```
10 Записывает в bIsSandboxEnabled значение InitIsSandboxEnabled()
13 Если (IsEnabled())
15   Вызывает FCoreDelegates::OnFEngineLoopInitComplete.AddThreadSafeSP(AsShared(), &FGenericPlatformSecuritySandbox::OnEngineInitComplete)
```

<a id="sym-321295"></a>

## FGenericPlatformSecuritySandbox::RestrictSelf

Plugins/Experimental/SecuritySandbox/Source/SecuritySandbox/Private/GenericPlatform/GenericPlatformSecuritySandbox.cpp, строка 19 · function

```
void FGenericPlatformSecuritySandbox::RestrictSelf()
```

AST · строки 19–34

```
22 Если (!IsEnabled())
24   Вызывает UE_LOGF(LogSecuritySandbox, Warning, "SecuritySandbox is disabled by config or command line param. Skipping self restrictions.")
25   Завершает вызов без значения
28 Если (ensureMsgf(!bHasRestrictedSelf, TEXT("RestrictSelf must be called exactly once.")))
30   Вызывает UE_LOGF(LogSecuritySandbox, Log, "Restricting self.")
31   Вызывает PlatformRestrictSelf()
32   Записывает в bHasRestrictedSelf значение true
```

<a id="sym-321296"></a>

## FGenericPlatformSecuritySandbox::IsEnabled

Plugins/Experimental/SecuritySandbox/Source/SecuritySandbox/Private/GenericPlatform/GenericPlatformSecuritySandbox.cpp, строка 36 · function

```
bool FGenericPlatformSecuritySandbox::IsEnabled()
```

AST · строки 36–39

```
38 Возвращает bIsSandboxEnabled
```

<a id="sym-321297"></a>

## FGenericPlatformSecuritySandbox::OnEngineInitComplete

Plugins/Experimental/SecuritySandbox/Source/SecuritySandbox/Private/GenericPlatform/GenericPlatformSecuritySandbox.cpp, строка 41 · function

```
void FGenericPlatformSecuritySandbox::OnEngineInitComplete()
```

AST · строки 41–49

```
43 Объявляет — const USecuritySandboxSettings* Settings = GetDefault<USecuritySandboxSettings>();
44 Если (Settings && Settings->bAutoRestrictSelf)
46   Вызывает UE_LOGF(LogSecuritySandbox, Verbose, "Engine init complete - triggering RestrictSelf.")
47   Вызывает RestrictSelf()
```

<a id="sym-321298"></a>

## FGenericPlatformSecuritySandbox::InitIsSandboxEnabled

Plugins/Experimental/SecuritySandbox/Source/SecuritySandbox/Private/GenericPlatform/GenericPlatformSecuritySandbox.cpp, строка 51 · function

```
bool FGenericPlatformSecuritySandbox::InitIsSandboxEnabled()
```

AST · строки 51–82

```
54 Объявляет — const USecuritySandboxSettings* Settings = GetDefault<USecuritySandboxSettings>();
55 Объявляет — bool bEnabled = (Settings && Settings->bIsEnabledByDefault);
61 Записывает в bEnabled значение (bEnabled && !FParse::Param(FCommandLine::Get(), TEXT("NoSecuritySandbox")))
62 Записывает в bEnabled значение (bEnabled || FParse::Param(FCommandLine::Get(), TEXT("WithSecuritySandbox")))
64 Выбор ветви — switch (FApp::GetBuildTargetType())
67   Ветка EBuildTargetType::Client
68   Ветка EBuildTargetType::Game
69     Выходит из ближайшего цикла или switch — break;
72   Ветка EBuildTargetType::Editor
73     Записывает в bEnabled значение (bEnabled && Settings && Settings->bAllowSandboxInEditor)
74     Выходит из ближайшего цикла или switch — break;
77   Ветка default
78     Записывает в bEnabled значение false
79     Выходит из ближайшего цикла или switch — break;
81 Возвращает bEnabled
```

<a id="sym-321299"></a>

## FGenericPlatformSecuritySandbox::~FGenericPlatformSecuritySandbox

Plugins/Experimental/SecuritySandbox/Source/SecuritySandbox/Private/GenericPlatform/GenericPlatformSecuritySandbox.h, строка 11 · function

```
FGenericPlatformSecuritySandbox::~FGenericPlatformSecuritySandbox()
```

AST · строки 11–11

```
11 Пустое тело функции.
```

<a id="sym-321300"></a>

## FGenericPlatformSecuritySandbox::FGenericPlatformSecuritySandbox

Plugins/Experimental/SecuritySandbox/Source/SecuritySandbox/Private/GenericPlatform/GenericPlatformSecuritySandbox.h, строка 12 · function

```
FGenericPlatformSecuritySandbox::FGenericPlatformSecuritySandbox()
```

AST · строки 12–12

```
12 Пустое тело функции.
```

<a id="sym-321301"></a>

## FGenericPlatformSecuritySandbox::Init

Plugins/Experimental/SecuritySandbox/Source/SecuritySandbox/Private/GenericPlatform/GenericPlatformSecuritySandbox.h, строка 15 · prototype

```
void FGenericPlatformSecuritySandbox::Init()
```

[Разбор связанной реализации](symbols-0322.md#sym-321294)

Комментарий исходника

```
Initialize the sandbox, will be called exactly once.
```

<a id="sym-321302"></a>

## FGenericPlatformSecuritySandbox::RestrictSelf

Plugins/Experimental/SecuritySandbox/Source/SecuritySandbox/Private/GenericPlatform/GenericPlatformSecuritySandbox.h, строка 18 · prototype

```
void FGenericPlatformSecuritySandbox::RestrictSelf()
```

[Разбор связанной реализации](symbols-0322.md#sym-321295)

Комментарий исходника

```
Public interface function from ISecuritySandbox that user code can call without validation.
```

<a id="sym-321303"></a>

## FGenericPlatformSecuritySandbox::IsEnabled

Plugins/Experimental/SecuritySandbox/Source/SecuritySandbox/Private/GenericPlatform/GenericPlatformSecuritySandbox.h, строка 21 · prototype

```
bool FGenericPlatformSecuritySandbox::IsEnabled()
```

[Разбор связанной реализации](symbols-0322.md#sym-321296)

Комментарий исходника

```
True if restriction can be attempted. If false, RestrictSelf does nothing.
```

<a id="sym-321304"></a>

## FGenericPlatformSecuritySandbox::PlatformRestrictSelf

Plugins/Experimental/SecuritySandbox/Source/SecuritySandbox/Private/GenericPlatform/GenericPlatformSecuritySandbox.h, строка 25 · function

```
void FGenericPlatformSecuritySandbox::PlatformRestrictSelf()
```

Границы Ctags · строки 25–25

```
25 Пустое тело функции.
```

<a id="sym-321305"></a>

## FGenericPlatformSecuritySandbox::InitIsSandboxEnabled

Plugins/Experimental/SecuritySandbox/Source/SecuritySandbox/Private/GenericPlatform/GenericPlatformSecuritySandbox.h, строка 35 · prototype

```
bool FGenericPlatformSecuritySandbox::InitIsSandboxEnabled()
```

[Разбор связанной реализации](symbols-0322.md#sym-321298)

Комментарий исходника

```
Set the initial value of bIsSandboxEnabled based on config and command line.
```

<a id="sym-321306"></a>

## FGenericPlatformSecuritySandbox::OnEngineInitComplete

Plugins/Experimental/SecuritySandbox/Source/SecuritySandbox/Private/GenericPlatform/GenericPlatformSecuritySandbox.h, строка 38 · prototype

```
void FGenericPlatformSecuritySandbox::OnEngineInitComplete()
```

[Разбор связанной реализации](symbols-0322.md#sym-321297)

Комментарий исходника

```
Used for automatic RestrictSelf if configured in the plugin's settings.
```

<a id="sym-321307"></a>

## DEFINE_LOG_CATEGORY

Plugins/Experimental/SecuritySandbox/Source/SecuritySandbox/Private/SecuritySandboxModule.cpp, строка 7 · prototype

```
DEFINE_LOG_CATEGORY(LogSecuritySandbox)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-321308"></a>

## FSecuritySandboxModule::StartupModule

Plugins/Experimental/SecuritySandbox/Source/SecuritySandbox/Private/SecuritySandboxModule.cpp, строка 12 · prototype

```
void FSecuritySandboxModule::StartupModule()
```

[Разбор связанной реализации](symbols-0322.md#sym-321312)

<a id="sym-321309"></a>

## FSecuritySandboxModule::ShutdownModule

Plugins/Experimental/SecuritySandbox/Source/SecuritySandbox/Private/SecuritySandboxModule.cpp, строка 13 · prototype

```
void FSecuritySandboxModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0322.md#sym-321313)

<a id="sym-321310"></a>

## FSecuritySandboxModule::RestrictSelf

Plugins/Experimental/SecuritySandbox/Source/SecuritySandbox/Private/SecuritySandboxModule.cpp, строка 14 · prototype

```
void FSecuritySandboxModule::RestrictSelf()
```

[Разбор связанной реализации](symbols-0322.md#sym-321314)

<a id="sym-321311"></a>

## FSecuritySandboxModule::IsEnabled

Plugins/Experimental/SecuritySandbox/Source/SecuritySandbox/Private/SecuritySandboxModule.cpp, строка 15 · prototype

```
bool FSecuritySandboxModule::IsEnabled()
```

[Разбор связанной реализации](symbols-0322.md#sym-321315)

<a id="sym-321312"></a>

## FSecuritySandboxModule::StartupModule

Plugins/Experimental/SecuritySandbox/Source/SecuritySandbox/Private/SecuritySandboxModule.cpp, строка 21 · function

```
void FSecuritySandboxModule::StartupModule()
```

AST · строки 21–28

```
23 Если (!PlatformSecuritySandbox)
25   Записывает в PlatformSecuritySandbox значение MakeShared<FPlatformSecuritySandbox>()
26   Вызывает PlatformSecuritySandbox->Init()
```

<a id="sym-321313"></a>

## FSecuritySandboxModule::ShutdownModule

Plugins/Experimental/SecuritySandbox/Source/SecuritySandbox/Private/SecuritySandboxModule.cpp, строка 30 · function

```
void FSecuritySandboxModule::ShutdownModule()
```

Выполняет присваивание PlatformSecuritySandbox из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 30–33

```
32 Записывает в PlatformSecuritySandbox значение nullptr
```

<a id="sym-321314"></a>

## FSecuritySandboxModule::RestrictSelf

Plugins/Experimental/SecuritySandbox/Source/SecuritySandbox/Private/SecuritySandboxModule.cpp, строка 35 · function

```
void FSecuritySandboxModule::RestrictSelf()
```

AST · строки 35–46

```
37 Если (!PlatformSecuritySandbox)
40   Вызывает UE_LOGF(LogSecuritySandbox, Error, "RestrictSelf called with no PlatformSecuritySandbox instance available")
41   Вызывает checkNoEntry()
42   Завершает вызов без значения
45 Вызывает PlatformSecuritySandbox->RestrictSelf()
```

<a id="sym-321315"></a>

## FSecuritySandboxModule::IsEnabled

Plugins/Experimental/SecuritySandbox/Source/SecuritySandbox/Private/SecuritySandboxModule.cpp, строка 48 · function

```
bool FSecuritySandboxModule::IsEnabled()
```

Возвращает результат PlatformSecuritySandbox->IsEnabled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–51

```
50 Возвращает PlatformSecuritySandbox->IsEnabled()
```

<a id="sym-321316"></a>

## SidContainer::SidContainer

Plugins/Experimental/SecuritySandbox/Source/SecuritySandbox/Private/Windows/WindowsPlatformSecuritySandbox.cpp, строка 21 · function

```
SidContainer::SidContainer()
```

AST · строки 21–24

```
21 Инициализирует — : Sid(reinterpret_cast<SID*>(Buffer)), Size(sizeof(Buffer))
23 Вызывает FMemory::Memzero(Buffer)
```

<a id="sym-321317"></a>

## FWindowsPlatformSecuritySandbox::PlatformRestrictSelf

Plugins/Experimental/SecuritySandbox/Source/SecuritySandbox/Private/Windows/WindowsPlatformSecuritySandbox.cpp, строка 32 · function

```
void FWindowsPlatformSecuritySandbox::PlatformRestrictSelf()
```

AST · строки 32–50

```
34 Вызывает ApplyJobRestrictions()
35 Вызывает SetProcessMitigations()
36 Вызывает SetLowIntegrityLevel()
38 Если (bNeedsCustomHandlerForURL)
40   Если (ensure(!FCoreDelegates::LaunchCustomHandlerForURL.IsBound()))
42     Вызывает FCoreDelegates::LaunchCustomHandlerForURL.BindThreadSafeSP(SharedThis(this), &FWindowsPlatformSecuritySandbox::CustomHandlerForURL)
43     Вызывает UE_LOGF(LogSecuritySandbox, Verbose, "Registered FCoreDelegates::LaunchCustomHandlerForURL")
45   Иначе
47     Вызывает UE_LOGF(LogSecuritySandbox, Warning, "FCoreDelegates::LaunchCustomHandlerForURL is already bound. Skipping.")
```

<a id="sym-321318"></a>

## FWindowsPlatformSecuritySandbox::SetLowIntegrityLevel

Plugins/Experimental/SecuritySandbox/Source/SecuritySandbox/Private/Windows/WindowsPlatformSecuritySandbox.cpp, строка 52 · function

```
void FWindowsPlatformSecuritySandbox::SetLowIntegrityLevel()
```

AST · строки 52–119

```
54 Объявляет — const USecuritySandboxSettings* Settings = GetDefault<USecuritySandboxSettings>();
55 Если (Settings)
57   Если (Settings->bUseLowIntegrityLevel)
59     Если (FPaths::ShouldSaveToUserDir())
64       Вызывает ensureMsgf(FWindowsPlatformProcess::ShouldExpectLowIntegrityLevel(), TEXT("Setting low integrity level but FWindowsPlatformProcess is not configured for it. Pass -ExpectLowIntegrityLevel or update Target.cs."))
67       Объявляет — HANDLE hProcessToken = INVALID_HANDLE_VALUE;
68       Если (OpenProcessToken(GetCurrentProcess(), TOKEN_ADJUST_DEFAULT, &hProcessToken))
70         Объявляет — SidContainer Sid = {};
71         Объявляет — DWORD SidSize = Sid.Size;
72         Если (CreateWellKnownSid(WinLowLabelSid, nullptr, Sid.Sid, &SidSize))
74           Объявляет — TOKEN_MANDATORY_LABEL LowIntegrity = {};
75           Записывает в LowIntegrity.Label.Sid значение Sid.Sid
76           Если (SetTokenInformation(hProcessToken, TokenIntegrityLevel, &LowIntegrity, sizeof(LowIntegrity)))
78             Вызывает UE_LOGF(LogSecuritySandbox, Log, "Set low integrity level")
81             Записывает в bNeedsCustomHandlerForURL значение true
83           Иначе
85             Вызывает UE_LOG_WINAPIFAIL(Warning, TEXT("SetTokenInformation"))
88         Иначе
90           Вызывает UE_LOG_WINAPIFAIL(Warning, TEXT("CreateWellKnownSid"))
92         Вызывает CloseHandle(hProcessToken)
94       Иначе
96         Вызывает UE_LOG_WINAPIFAIL(Warning, TEXT("OpenProcessToken"))
99     Иначе
102       Ветка препроцессора — #if UE_BUILD_SHIPPING
103         Вызывает UE_LOGF(LogSecuritySandbox, Error, "Low integrity level is configured but ShouldSaveToUserDir returned false. Low integrity level will not be set.")
104         Ветка препроцессора — #else
105           Вызывает UE_LOGF(LogSecuritySandbox, Log, "Low integrity level is configured but ShouldSaveToUserDir returned false. Low integrity level will not be set. " "This is normal for Development and Test builds. If you want to test with low integrity, pass -SaveToUserDir on the command line.")
110   Иначе
112     Вызывает UE_LOGF(LogSecuritySandbox, Log, "Low integrity level disabled by config, skipping")
115 Иначе
117   Вызывает UE_LOGF(LogSecuritySandbox, Warning, "Config is not available, skipping integrity level change")
```

<a id="sym-321319"></a>

## FWindowsPlatformSecuritySandbox::SetProcessMitigations

Plugins/Experimental/SecuritySandbox/Source/SecuritySandbox/Private/Windows/WindowsPlatformSecuritySandbox.cpp, строка 121 · function

```
void FWindowsPlatformSecuritySandbox::SetProcessMitigations()
```

AST с фрагментами · строки 121–187

```
125 Операция — typedef bool(WINAPI*pfnGetProcessMitigationPolicy)(HANDLE hProcess, PROCESS_MITIGATION_POLICY MitigationPolicy, PVOID lpBuffer, SIZE_T dwLength);
126 Операция — typedef bool(WINAPI*pfnSetProcessMitigationPolicy)(PROCESS_MITIGATION_POLICY MitigationPolicy, PVOID lpBuffer, SIZE_T dwLength);
128 Объявляет — const USecuritySandboxSettings* Settings = GetDefault<USecuritySandboxSettings>();
129 Если (Settings)
131   Если (Settings->bDisallowLowIntegrityLibraries)
133     Объявляет — HMODULE hKernel32 = nullptr;
134     Если (GetModuleHandleEx(0, TEXT("kernel32.dll"), &hKernel32))
136       Объявляет — const pfnGetProcessMitigationPolicy fnGetProcessMitigationPolicy = reinterpret_cast<pfnGetProcessMitigationPolicy>((void*)GetProcAddress(hKernel32, "GetProcessMitigationPolicy"));
137       Объявляет — const pfnSetProcessMitigationPolicy fnSetProcessMitigationPolicy = reinterpret_cast<pfnSetProcessMitigationPolicy>((void*)GetProcAddress(hKernel32, "SetProcessMitigationPolicy"));
138       Если (fnGetProcessMitigationPolicy && fnSetProcessMitigationPolicy)
140         Объявляет — PROCESS_MITIGATION_IMAGE_LOAD_POLICY ImageLoadPolicy = {};
141         Если (fnGetProcessMitigationPolicy(GetCurrentProcess(), ProcessImageLoadPolicy, &ImageLoadPolicy, sizeof(ImageLoadPolicy)))
143           Если (ImageLoadPolicy.NoLowMandatoryLabelImages != 1)
147             Записывает в ImageLoadPolicy.NoLowMandatoryLabelImages значение 1
148             Если (fnSetProcessMitigationPolicy(ProcessImageLoadPolicy, &ImageLoadPolicy, sizeof(ImageLoadPolicy)))
150               Вызывает UE_LOGF(LogSecuritySandbox, Log, "Set process mitigations")
152             Иначе
154               Вызывает UE_LOG_WINAPIFAIL(Warning, TEXT("SetProcessMitigationPolicy"))
157           Иначе
159             Вызывает UE_LOGF(LogSecuritySandbox, Verbose, "NoLowMandatoryLabelImages already set, skipping")
162         Иначе
164           Вызывает UE_LOG_WINAPIFAIL(Warning, TEXT("GetProcessMitigationPolicy"))
167       Иначе
169         Вызывает UE_LOGF(LogSecuritySandbox, Error, "Failed to resolve process mitigation exports")
171       Вызывает FreeLibrary(hKernel32)
173     Иначе
175       Вызывает UE_LOGF(LogSecuritySandbox, Error, "Failed to find kernel32.dll")
178   Иначе
180     Вызывает UE_LOGF(LogSecuritySandbox, Verbose, "Process mitigations disabled by config, skipping")
183 Иначе
185   Вызывает UE_LOGF(LogSecuritySandbox, Warning, "Config is not available, skipping process mitigations")
```

<a id="sym-321320"></a>

## FWindowsPlatformSecuritySandbox::ApplyJobRestrictions

Plugins/Experimental/SecuritySandbox/Source/SecuritySandbox/Private/Windows/WindowsPlatformSecuritySandbox.cpp, строка 189 · function

```
void FWindowsPlatformSecuritySandbox::ApplyJobRestrictions()
```

AST · строки 189–254

```
191 Объявляет — const USecuritySandboxSettings* Settings = GetDefault<USecuritySandboxSettings>();
192 Если (Settings)
194   Если (Settings->bDisallowChildProcesses || Settings->bDisallowSystemOperations)
196     Объявляет — HANDLE hJob = CreateJobObject(nullptr, nullptr);
197     Если (hJob)
200       Если (Settings->bDisallowChildProcesses)
202         Объявляет — JOBOBJECT_BASIC_LIMIT_INFORMATION BasicInfo = {};
203         Записывает в BasicInfo.ActiveProcessLimit значение 1
204         Записывает в BasicInfo.LimitFlags значение JOB_OBJECT_LIMIT_ACTIVE_PROCESS
205         Если (SetInformationJobObject(hJob, JobObjectBasicLimitInformation, &BasicInfo, sizeof(BasicInfo)))
207           Вызывает UE_LOGF(LogSecuritySandbox, Log, "Set job basic limits: 0x%X", BasicInfo.LimitFlags)
210           Записывает в bNeedsCustomHandlerForURL значение true
212         Иначе
214           Вызывает UE_LOG_WINAPIFAIL(Warning, TEXT("SetInformationJobObject Basic"))
219       Если (Settings->bDisallowSystemOperations)
221         Объявляет — JOBOBJECT_BASIC_UI_RESTRICTIONS BasicUi = {};
222         Записывает в BasicUi.UIRestrictionsClass значение JOB_OBJECT_UILIMIT_EXITWINDOWS | JOB_OBJECT_UILIMIT_GLOBALATOMS | JOB_OBJECT_UILIMIT_HANDLES | JOB_OBJECT_UILIMIT_SYSTEMPARAMETERS
223         Если (SetInformationJobObject(hJob, JobObjectBasicUIRestrictions, &BasicUi, sizeof(BasicUi)))
225           Вызывает UE_LOGF(LogSecuritySandbox, Log, "Set job UI limits: 0x%X", BasicUi.UIRestrictionsClass)
227         Иначе
229           Вызывает UE_LOG_WINAPIFAIL(Warning, TEXT("SetInformationJobObject UI"))
234       Если (!AssignProcessToJobObject(hJob, GetCurrentProcess()))
236         Вызывает UE_LOG_WINAPIFAIL(Warning, TEXT("AssignProcessToJobObject"))
238       Вызывает CloseHandle(hJob)
240     Иначе
242       Вызывает UE_LOG_WINAPIFAIL(Warning, TEXT("CreateJobObject"))
245   Иначе
247     Вызывает UE_LOGF(LogSecuritySandbox, Verbose, "Job restrictions disabled by config, skipping")
250 Иначе
252   Вызывает UE_LOGF(LogSecuritySandbox, Warning, "Config is not available, skipping job restrictions")
```

<a id="sym-321321"></a>

## FWindowsPlatformSecuritySandbox::CustomHandlerForURL

Plugins/Experimental/SecuritySandbox/Source/SecuritySandbox/Private/Windows/WindowsPlatformSecuritySandbox.cpp, строка 256 · function

```
void FWindowsPlatformSecuritySandbox::CustomHandlerForURL(const FString & URL,FString * ErrorMsg)
```

AST · строки 256–319

```
258 Объявляет — using namespace Microsoft::WRL;
259 Объявляет — using namespace Microsoft::WRL::Wrappers;
260 Объявляет — using namespace ABI::Windows::System;
261 Объявляет — using namespace ABI::Windows::Foundation;
263 Вызывает UE_LOGF(LogSecuritySandbox, Log, "CustomHandlerForURL %ls", *URL)
265 Объявляет — FString LocalError;
266 Если (FWindowsPlatformMisc::CoInitialize())
268   Объявляет — ComPtr<ILauncherStatics> launcherStatics;
269   Объявляет — HRESULT hr = GetActivationFactory(HStringReference(RuntimeClass_Windows_System_Launcher).Get(), &launcherStatics);
270   Если (SUCCEEDED(hr))
272     Объявляет — ComPtr<IUriRuntimeClassFactory> uriFactory;
273     Записывает в hr значение GetActivationFactory(HStringReference(RuntimeClass_Windows_Foundation_Uri).Get(), &uriFactory)
274     Если (SUCCEEDED(hr))
276       Объявляет — HString uriHString;
277       Записывает в hr значение uriHString.Set(*URL)
278       Если (SUCCEEDED(hr))
280         Объявляет — ComPtr<IUriRuntimeClass> uri;
281         Записывает в hr значение uriFactory->CreateUri(uriHString.Get(), &uri)
282         Если (SUCCEEDED(hr))
284           Объявляет — ComPtr<IAsyncOperation<bool>> asyncOp;
285           Записывает в hr значение launcherStatics->LaunchUriAsync(uri.Get(), &asyncOp)
286           Если (!SUCCEEDED(hr))
286             Записывает в LocalError значение FString::Printf(TEXT("LaunchUriAsync failed (HRESULT: 0x%08X)"), hr)
288         Иначе
290           Записывает в LocalError значение FString::Printf(TEXT("Failed to create Uri (HRESULT: 0x%08X)"), hr)
293       Иначе
295         Записывает в LocalError значение FString::Printf(TEXT("Failed to set HString (HRESULT: 0x%08X)"), hr)
298     Иначе
300       Записывает в LocalError значение FString::Printf(TEXT("Failed to get IUriRuntimeClassFactory (HRESULT: 0x%08X)"), hr)
303   Иначе
305     Записывает в LocalError значение FString::Printf(TEXT("Failed to get ILauncherStatics (HRESULT: 0x%08X)"), hr)
307   Вызывает FWindowsPlatformMisc::CoUninitialize()
309 Иначе
311   Записывает в LocalError значение TEXT("CoInitialize failed")
314 Если (!LocalError.IsEmpty())
316   Вызывает UE_LOGF(LogSecuritySandbox, Warning, "CustomHandlerForURL failed: %ls", *LocalError)
318 Если (ErrorMsg)
318   Записывает в *ErrorMsg значение LocalError
```

<a id="sym-321322"></a>

## FWindowsPlatformSecuritySandbox::~FWindowsPlatformSecuritySandbox

Plugins/Experimental/SecuritySandbox/Source/SecuritySandbox/Private/Windows/WindowsPlatformSecuritySandbox.h, строка 9 · function

```
FWindowsPlatformSecuritySandbox::~FWindowsPlatformSecuritySandbox()
```

AST · строки 9–9

```
9 Пустое тело функции.
```

<a id="sym-321323"></a>

## FWindowsPlatformSecuritySandbox::PlatformRestrictSelf

Plugins/Experimental/SecuritySandbox/Source/SecuritySandbox/Private/Windows/WindowsPlatformSecuritySandbox.h, строка 10 · prototype

```
void FWindowsPlatformSecuritySandbox::PlatformRestrictSelf()
```

[Разбор связанной реализации](symbols-0322.md#sym-321317)

<a id="sym-321324"></a>

## FWindowsPlatformSecuritySandbox::SetLowIntegrityLevel

Plugins/Experimental/SecuritySandbox/Source/SecuritySandbox/Private/Windows/WindowsPlatformSecuritySandbox.h, строка 13 · prototype

```
void FWindowsPlatformSecuritySandbox::SetLowIntegrityLevel()
```

[Разбор связанной реализации](symbols-0322.md#sym-321318)

<a id="sym-321325"></a>

## FWindowsPlatformSecuritySandbox::SetProcessMitigations

Plugins/Experimental/SecuritySandbox/Source/SecuritySandbox/Private/Windows/WindowsPlatformSecuritySandbox.h, строка 14 · prototype

```
void FWindowsPlatformSecuritySandbox::SetProcessMitigations()
```

[Разбор связанной реализации](symbols-0322.md#sym-321319)

<a id="sym-321326"></a>

## FWindowsPlatformSecuritySandbox::ApplyJobRestrictions

Plugins/Experimental/SecuritySandbox/Source/SecuritySandbox/Private/Windows/WindowsPlatformSecuritySandbox.h, строка 15 · prototype

```
void FWindowsPlatformSecuritySandbox::ApplyJobRestrictions()
```

[Разбор связанной реализации](symbols-0322.md#sym-321320)

<a id="sym-321327"></a>

## FWindowsPlatformSecuritySandbox::CustomHandlerForURL

Plugins/Experimental/SecuritySandbox/Source/SecuritySandbox/Private/Windows/WindowsPlatformSecuritySandbox.h, строка 17 · prototype

```
void FWindowsPlatformSecuritySandbox::CustomHandlerForURL(const FString & URL,FString * ErrorMsg)
```

[Разбор связанной реализации](symbols-0322.md#sym-321321)

<a id="sym-321328"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Experimental/SecuritySandbox/Source/SecuritySandbox/Public/ISecuritySandbox.h, строка 6 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogSecuritySandbox,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-321329"></a>

## ISecuritySandbox::RestrictSelf

Plugins/Experimental/SecuritySandbox/Source/SecuritySandbox/Public/ISecuritySandbox.h, строка 23 · prototype

```
void ISecuritySandbox::RestrictSelf()
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-321330"></a>

## ISecuritySandbox::IsEnabled

Plugins/Experimental/SecuritySandbox/Source/SecuritySandbox/Public/ISecuritySandbox.h, строка 32 · prototype

```
bool ISecuritySandbox::IsEnabled()
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-321331"></a>

## ISecuritySandboxModule::Get

Plugins/Experimental/SecuritySandbox/Source/SecuritySandbox/Public/ISecuritySandboxModule.h, строка 20 · function

```
ISecuritySandboxModule & ISecuritySandboxModule::Get()
```

Границы Ctags · строки 20–31

```
24 Объявляет — ISecuritySandboxModule* ModulePtr = FModuleManager::GetModulePtr<ISecuritySandboxModule>("SecuritySandbox");
25 Если (ModulePtr)
27   Возвращает *ModulePtr
30 Возвращает FModuleManager::LoadModuleChecked<ISecuritySandboxModule>("SecuritySandbox")
```

<a id="sym-321332"></a>

## ISecuritySandboxModule::IsAvailable

Plugins/Experimental/SecuritySandbox/Source/SecuritySandbox/Public/ISecuritySandboxModule.h, строка 38 · function

```
bool ISecuritySandboxModule::IsAvailable()
```

AST · строки 38–41

```
40 Возвращает FModuleManager::Get().IsModuleLoaded("SecuritySandbox")
```

<a id="sym-321333"></a>

## ISecuritySandboxModule::IsSandboxEnabled

Plugins/Experimental/SecuritySandbox/Source/SecuritySandbox/Public/ISecuritySandboxModule.h, строка 48 · function

```
bool ISecuritySandboxModule::IsSandboxEnabled()
```

AST · строки 48–51

```
50 Возвращает IsAvailable() && Get().IsEnabled()
```

<a id="sym-321334"></a>

## USecuritySandboxSettings::USecuritySandboxSettings

Plugins/Experimental/SecuritySandbox/Source/SecuritySandbox/Public/SecuritySandboxSettings.h, строка 16 · function

```
USecuritySandboxSettings::USecuritySandboxSettings()
```

AST · строки 16–16

```
16 Пустое тело функции.
```

<a id="sym-321335"></a>

## USecuritySandboxSettings::GetCategoryName

Plugins/Experimental/SecuritySandbox/Source/SecuritySandbox/Public/SecuritySandboxSettings.h, строка 18 · function

```
FName USecuritySandboxSettings::GetCategoryName() const
```

AST · строки 18–18

```
18 Возвращает FName(TEXT("Plugins"))
```

<a id="sym-321336"></a>

## UE::SemanticSearch::FAssetProcessorManager::Get

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/AssetProcessorManager.cpp, строка 18 · function

```
FAssetProcessorManager & UE::SemanticSearch::FAssetProcessorManager::Get()
```

Границы Ctags · строки 18–22

```
20 Объявляет — static FAssetProcessorManager ManagerSingleton;
21 Возвращает ManagerSingleton
```

<a id="sym-321337"></a>

## UE::SemanticSearch::FAssetProcessorManager::FAssetProcessorManager

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/AssetProcessorManager.cpp, строка 24 · function

```
UE::SemanticSearch::FAssetProcessorManager::FAssetProcessorManager()
```

AST · строки 24–36

```
26 Записывает в OnObjectsReinstancedHandle значение FCoreUObjectDelegates::OnObjectsReinstanced.AddRaw(this, &FAssetProcessorManager::OnObjectsReinstanced)
27 Записывает в OnModuleUnloadedHandle значение FCoreUObjectDelegates::CompiledInUObjectsRemovedDelegate.AddRaw(this, &FAssetProcessorManager::OnModuleUnloaded)
28 Записывает в OnHotReloadCompleteHandle значение FCoreUObjectDelegates::ReloadReinstancingCompleteDelegate.AddRaw(this, &FAssetProcessorManager::OnHotReloadComplete)
30 Если (FAssetRegistryModule* ARM = FModuleManager::GetModulePtr<FAssetRegistryModule>(TEXT("AssetRegistry")))
32   Объявляет — IAssetRegistry& AR = ARM->Get();
33   Записывает в OnAssetAddedHandle значение AR.OnAssetAdded().AddRaw(this, &FAssetProcessorManager::InvalidateSupportedAssetCount)
34   Записывает в OnAssetRemovedHandle значение AR.OnAssetRemoved().AddRaw(this, &FAssetProcessorManager::InvalidateSupportedAssetCount)
```

<a id="sym-321338"></a>

## UE::SemanticSearch::FAssetProcessorManager::~FAssetProcessorManager

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/AssetProcessorManager.cpp, строка 38 · function

```
UE::SemanticSearch::FAssetProcessorManager::~FAssetProcessorManager()
```

AST · строки 38–50

```
40 Вызывает FCoreUObjectDelegates::OnObjectsReinstanced.Remove(OnObjectsReinstancedHandle)
41 Вызывает FCoreUObjectDelegates::CompiledInUObjectsRemovedDelegate.Remove(OnModuleUnloadedHandle)
42 Вызывает FCoreUObjectDelegates::ReloadReinstancingCompleteDelegate.Remove(OnHotReloadCompleteHandle)
44 Если (FAssetRegistryModule* ARM = FModuleManager::GetModulePtr<FAssetRegistryModule>(TEXT("AssetRegistry")))
46   Объявляет — IAssetRegistry& AR = ARM->Get();
47   Вызывает AR.OnAssetAdded().Remove(OnAssetAddedHandle)
48   Вызывает AR.OnAssetRemoved().Remove(OnAssetRemovedHandle)
```

<a id="sym-321339"></a>

## UE::SemanticSearch::FAssetProcessorManager::GetProcessorForAsset

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/AssetProcessorManager.cpp, строка 52 · function

```
TSharedPtr<IAssetProcessor> UE::SemanticSearch::FAssetProcessorManager::GetProcessorForAsset(const FAssetData & InAssetData) const
```

AST · строки 52–60

```
54 Объявляет — FReadScopeLock ReadLock(AssetTypeToProcessorLock);
55 Если (const TSharedPtr<IAssetProcessor>* Ptr = AssetTypeToProcessor.Find(InAssetData.AssetClassPath))
57   Возвращает *Ptr
59 Возвращает nullptr
```

<a id="sym-321340"></a>

## UE::SemanticSearch::FAssetProcessorManager::GetSupportedClassNames

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/AssetProcessorManager.cpp, строка 62 · function

```
TSet<FName> UE::SemanticSearch::FAssetProcessorManager::GetSupportedClassNames() const
```

AST · строки 62–75

```
64 Объявляет — FReadScopeLock ReadLock(AssetTypeToProcessorLock);
65 Объявляет — TSet<FName> Out;
66 Вызывает Out.Reserve(AssetTypeToProcessor.Num())
67 Перебор — for (const TPair<FTopLevelAssetPath, TSharedPtr<IAssetProcessor>>& Pair : AssetTypeToProcessor)
69   Если (Pair.Value)
71     Вызывает Out.Add(Pair.Key.GetAssetName())
74 Возвращает Out
```

<a id="sym-321341"></a>

## UE::SemanticSearch::FAssetProcessorManager::GetSupportedAssetCount

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/AssetProcessorManager.cpp, строка 77 · function

```
int32 UE::SemanticSearch::FAssetProcessorManager::GetSupportedAssetCount() const
```

AST · строки 77–84

```
79 Если (CachedSupportedAssetCount < 0)
81   Записывает в CachedSupportedAssetCount значение ComputeSupportedAssetCount()
83 Возвращает CachedSupportedAssetCount
```

<a id="sym-321342"></a>

## UE::SemanticSearch::FAssetProcessorManager::InvalidateSupportedAssetCount

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/AssetProcessorManager.cpp, строка 86 · function

```
void UE::SemanticSearch::FAssetProcessorManager::InvalidateSupportedAssetCount(const FAssetData &)
```

Выполняет присваивание CachedSupportedAssetCount из -1. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 86–89

```
88 Записывает в CachedSupportedAssetCount значение -1
```

<a id="sym-321343"></a>

## UE::SemanticSearch::FAssetProcessorManager::InvalidateSupportedAssetCount

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/AssetProcessorManager.cpp, строка 91 · function

```
void UE::SemanticSearch::FAssetProcessorManager::InvalidateSupportedAssetCount()
```

Выполняет присваивание CachedSupportedAssetCount из -1. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 91–94

```
93 Записывает в CachedSupportedAssetCount значение -1
```

<a id="sym-321344"></a>

## UE::SemanticSearch::FAssetProcessorManager::ClearBuildCache

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/AssetProcessorManager.cpp, строка 96 · function

```
void UE::SemanticSearch::FAssetProcessorManager::ClearBuildCache()
```

Передаёт управление BuildsJobs.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 96–99

```
98 Вызывает BuildsJobs.Empty()
```

<a id="sym-321345"></a>

## UE::SemanticSearch::FAssetProcessorManager::ComputeSupportedAssetCount

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/AssetProcessorManager.cpp, строка 101 · function

```
int32 UE::SemanticSearch::FAssetProcessorManager::ComputeSupportedAssetCount() const
```

AST · строки 101–132

```
105 Объявляет — TSet<FTopLevelAssetPath> SupportedClassPaths;
107 Объявляет — FReadScopeLock ReadLock(AssetTypeToProcessorLock);
108 Перебор — for (const auto& Pair : AssetTypeToProcessor)
110   Если (Pair.Value)
112     Вызывает SupportedClassPaths.Add(Pair.Key)
117 Объявляет — int32 Total = 0;
118 Объявляет — IAssetRegistry& AR = IAssetRegistry::GetChecked();
119 Перебор — for (const FTopLevelAssetPath& ClassPath : SupportedClassPaths)
121   Объявляет — TArray<FAssetData> Assets;
122   Вызывает AR.GetAssetsByClass(ClassPath, Assets, /*bSearchSubClasses=*/false)
123   Перебор — for (const FAssetData& Asset : Assets)
125     Если (!Asset.IsRedirector() && ISemanticSearchModule::IsInIndexedFolder(Asset))
127       Операция — ++Total
131 Возвращает Total
```

<a id="sym-321346"></a>

## UE::SemanticSearch::FAssetProcessorManager::CancelAllTasks

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/AssetProcessorManager.cpp, строка 134 · function

```
void UE::SemanticSearch::FAssetProcessorManager::CancelAllTasks()
```

AST · строки 134–140

```
136 Вызывает BuildsJobs.ForEach([](auto& Pair) { Pair.Value->KeepAlive(); })
137 Вызывает BuildsJobs.ForEach([](auto& Pair) { Pair.Value->Cancel(); })
138 Вызывает BuildsJobs.ForEach([](auto& Pair) { Pair.Value->Wait(); })
139 Вызывает BuildsJobs.Empty()
```

<a id="sym-321347"></a>

## UE::SemanticSearch::FAssetProcessorManager::CancelAllTasks::__anon0799381b0102

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/AssetProcessorManager.cpp, строка 136 · function

```
UE::SemanticSearch::FAssetProcessorManager::CancelAllTasks::__anon0799381b0102(auto& Pair)
```

Лямбда AST · строки 136–136

```
136 Захват лямбды — []
136 Вызывает Pair.Value->KeepAlive()
```

<a id="sym-321348"></a>

## UE::SemanticSearch::FAssetProcessorManager::CancelAllTasks::__anon0799381b0202

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/AssetProcessorManager.cpp, строка 137 · function

```
UE::SemanticSearch::FAssetProcessorManager::CancelAllTasks::__anon0799381b0202(auto& Pair)
```

Лямбда AST · строки 137–137

```
137 Захват лямбды — []
137 Вызывает Pair.Value->Cancel()
```

<a id="sym-321349"></a>

## UE::SemanticSearch::FAssetProcessorManager::CancelAllTasks::__anon0799381b0302

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/AssetProcessorManager.cpp, строка 138 · function

```
UE::SemanticSearch::FAssetProcessorManager::CancelAllTasks::__anon0799381b0302(auto& Pair)
```

Лямбда AST · строки 138–138

```
138 Захват лямбды — []
138 Вызывает Pair.Value->Wait()
```

<a id="sym-321350"></a>

## UE::SemanticSearch::FAssetProcessorManager::GetOrCreateTask

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/AssetProcessorManager.cpp, строка 142 · function

```
bool UE::SemanticSearch::FAssetProcessorManager::GetOrCreateTask(const FAssetData & InAssetData,TFunctionRef<void (const TSharedRef<Private::FSemanticSearchBuildCacheTask> &)> InApply)
```

AST · строки 142–165

```
144 Объявляет — TSharedPtr<IAssetProcessor> AssetProcessor = GetProcessorForAsset(InAssetData);
145 Если (!AssetProcessor)
147   Возвращает false
150 Объявляет — FCacheKey CacheKey = Private::FSemanticSearchBuildCacheTask::GenerateCacheKey(InAssetData, AssetProcessor.ToSharedRef());
151 Если (CacheKey == FCacheKey::Empty)
153   Возвращает false
156 Вызывает BuildsJobs.FindOrProduceAndApply( CacheKey, [&InAssetData, &AssetProcessor, &CacheKey]() -> TSharedRef<Private::FSemanticSearchBuildCacheTask> { return Private::FSemanticSearchBuildCacheTask::Create(InAssetData, AssetProcessor.ToSharedRef(), MoveTemp(CacheKey)).ToSharedRef(); }, InApply)
164 Возвращает true
```

<a id="sym-321351"></a>

## UE::SemanticSearch::FAssetProcessorManager::GetOrCreateTask::__anon0799381b0402

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/AssetProcessorManager.cpp, строка 159 · function

```
TSharedRef<Private::FSemanticSearchBuildCacheTask> UE::SemanticSearch::FAssetProcessorManager::GetOrCreateTask::__anon0799381b0402()
```

Лямбда AST · строки 159–161

```
158 Захват лямбды — [&InAssetData, &AssetProcessor, &CacheKey]
160 Возвращает Private::FSemanticSearchBuildCacheTask::Create(InAssetData, AssetProcessor.ToSharedRef(), MoveTemp(CacheKey)).ToSharedRef()
```

<a id="sym-321352"></a>

## UE::SemanticSearch::FAssetProcessorManager::GetCaptionData

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/AssetProcessorManager.cpp, строка 167 · function

```
bool UE::SemanticSearch::FAssetProcessorManager::GetCaptionData(const FAssetData & InAssetData,TUniqueFunction<void (FAssetCaptionResult &&,FString &&,EAssetIndexFailureReason)> && InOnDataAvailable)
```

AST · строки 167–179

```
169 Возвращает GetOrCreateTask(InAssetData, [&InOnDataAvailable](const TSharedRef<Private::FSemanticSearchBuildCacheTask>& Task) { Task->GetCaptionData([OnDataAvailable = MoveTemp(InOnDataAvailable)](Private::FCaptionDerivedData&& CaptionData, FString&& ErrorMessage, EAssetIndexFailureReason Reason) mutable { FAssetCaptionResult Result; Result.Caption = MoveTemp(CaptionData.Caption); Result.Keywords = MoveTemp(CaptionData.Keywords); OnDataAvailable(MoveTemp(Result), MoveTemp(ErrorMessage), Reason); }); })
```

<a id="sym-321353"></a>

## UE::SemanticSearch::FAssetProcessorManager::GetCaptionData::__anon0799381b0502

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/AssetProcessorManager.cpp, строка 170 · function

```
UE::SemanticSearch::FAssetProcessorManager::GetCaptionData::__anon0799381b0502(const TSharedRef<Private::FSemanticSearchBuildCacheTask>& Task)
```

Лямбда AST · строки 170–178

```
169 Захват лямбды — [&InOnDataAvailable]
171 Вызывает Task->GetCaptionData([OnDataAvailable = MoveTemp(InOnDataAvailable)](Private::FCaptionDerivedData&& CaptionData, FString&& ErrorMessage, EAssetIndexFailureReason Reason) mutable { FAssetCaptionResult Result; Result.Caption = MoveTemp(CaptionData.Caption); Result.Keywords = MoveTemp(CaptionData.Keywords); OnDataAvailable(MoveTemp(Result), MoveTemp(ErrorMessage), Reason); })
```

<a id="sym-321354"></a>

## UE::SemanticSearch::FAssetProcessorManager::GetCaptionData::__anon0799381b0502::__anon0799381b0602

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/AssetProcessorManager.cpp, строка 172 · function

```
UE::SemanticSearch::FAssetProcessorManager::GetCaptionData::__anon0799381b0502::__anon0799381b0602(Private::FCaptionDerivedData&& CaptionData, FString&& ErrorMessage, EAssetIndexFailureReason Reason)
```

Лямбда AST · строки 172–177

```
171 Захват лямбды — [OnDataAvailable = MoveTemp(InOnDataAvailable)]
173 Объявляет — FAssetCaptionResult Result;
174 Записывает в Result.Caption значение MoveTemp(CaptionData.Caption)
175 Записывает в Result.Keywords значение MoveTemp(CaptionData.Keywords)
176 Вызывает OnDataAvailable(MoveTemp(Result), MoveTemp(ErrorMessage), Reason)
```

<a id="sym-321355"></a>

## UE::SemanticSearch::FAssetProcessorManager::GetQuantizedEmbeddingData

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/AssetProcessorManager.cpp, строка 181 · function

```
bool UE::SemanticSearch::FAssetProcessorManager::GetQuantizedEmbeddingData(const FAssetData & InAssetData,const FIoHash & CodebookHash,TUniqueFunction<void (FAssetQuantizedEmbeddingResult &&,FString &&,EAssetIndexFailureReason)> && InOnDataAvailable,bool bBuildOnMiss)
```

AST · строки 181–194

```
184 Возвращает GetOrCreateTask(InAssetData, [&InOnDataAvailable, &CodebookHash, bBuildOnMiss](const TSharedRef<Private::FSemanticSearchBuildCacheTask>& Task) { Task->GetQuantizedEmbeddingData(CodebookHash, [OnDataAvailable = MoveTemp(InOnDataAvailable)](Private::FQuantizedEmbeddingDerivedData&& QuantizedData, FString&& ErrorMessage, EAssetIndexFailureReason Reason) mutable { FAssetQuantizedEmbeddingResult Result; Result.QuantizedCodes = MoveTemp(QuantizedData.QuantizedEmbedding); OnDataAvailable(MoveTemp(Result), MoveTemp(ErrorMessage), Reason); }, bBuildOnMiss); })
```

<a id="sym-321356"></a>

## UE::SemanticSearch::FAssetProcessorManager::GetQuantizedEmbeddingData::__anon0799381b0702

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/AssetProcessorManager.cpp, строка 185 · function

```
UE::SemanticSearch::FAssetProcessorManager::GetQuantizedEmbeddingData::__anon0799381b0702(const TSharedRef<Private::FSemanticSearchBuildCacheTask>& Task)
```

Лямбда AST · строки 185–193

```
184 Захват лямбды — [&InOnDataAvailable, &CodebookHash, bBuildOnMiss]
186 Вызывает Task->GetQuantizedEmbeddingData(CodebookHash, [OnDataAvailable = MoveTemp(InOnDataAvailable)](Private::FQuantizedEmbeddingDerivedData&& QuantizedData, FString&& ErrorMessage, EAssetIndexFailureReason Reason) mutable { FAssetQuantizedEmbeddingResult Result; Result.QuantizedCodes = MoveTemp(QuantizedData.QuantizedEmbedding); OnDataAvailable(MoveTemp(Result), MoveTemp(ErrorMessage), Reason); }, bBuildOnMiss)
```

<a id="sym-321357"></a>

## UE::SemanticSearch::FAssetProcessorManager::GetQuantizedEmbeddingData::__anon0799381b0702::__anon0799381b0802

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/AssetProcessorManager.cpp, строка 188 · function

```
UE::SemanticSearch::FAssetProcessorManager::GetQuantizedEmbeddingData::__anon0799381b0702::__anon0799381b0802(Private::FQuantizedEmbeddingDerivedData&& QuantizedData, FString&& ErrorMessage, EAssetIndexFailureReason Reason)
```

Лямбда AST · строки 188–192

```
187 Захват лямбды — [OnDataAvailable = MoveTemp(InOnDataAvailable)]
189 Объявляет — FAssetQuantizedEmbeddingResult Result;
190 Записывает в Result.QuantizedCodes значение MoveTemp(QuantizedData.QuantizedEmbedding)
191 Вызывает OnDataAvailable(MoveTemp(Result), MoveTemp(ErrorMessage), Reason)
```

<a id="sym-321358"></a>

## UE::SemanticSearch::FAssetProcessorManager::GetEmbeddingData

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/AssetProcessorManager.cpp, строка 196 · function

```
bool UE::SemanticSearch::FAssetProcessorManager::GetEmbeddingData(const FAssetData & InAssetData,TUniqueFunction<void (FAssetEmbeddingResult &&,FString &&,EAssetIndexFailureReason)> && InOnDataAvailable,bool bBuildOnMiss)
```

AST · строки 196–207

```
198 Возвращает GetOrCreateTask(InAssetData, [&InOnDataAvailable, bBuildOnMiss](const TSharedRef<Private::FSemanticSearchBuildCacheTask>& Task) { Task->GetEmbeddingData([OnDataAvailable = MoveTemp(InOnDataAvailable)](Private::FEmbeddingDerivedData&& EmbeddingData, FString&& ErrorMessage, EAssetIndexFailureReason Reason) mutable { FAssetEmbeddingResult Result; Result.Embedding = MoveTemp(EmbeddingData.Embedding); OnDataAvailable(MoveTemp(Result), MoveTemp(ErrorMessage), Reason); }, bBuildOnMiss); })
```

<a id="sym-321359"></a>

## UE::SemanticSearch::FAssetProcessorManager::GetEmbeddingData::__anon0799381b0902

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/AssetProcessorManager.cpp, строка 199 · function

```
UE::SemanticSearch::FAssetProcessorManager::GetEmbeddingData::__anon0799381b0902(const TSharedRef<Private::FSemanticSearchBuildCacheTask>& Task)
```

Лямбда AST · строки 199–206

```
198 Захват лямбды — [&InOnDataAvailable, bBuildOnMiss]
200 Вызывает Task->GetEmbeddingData([OnDataAvailable = MoveTemp(InOnDataAvailable)](Private::FEmbeddingDerivedData&& EmbeddingData, FString&& ErrorMessage, EAssetIndexFailureReason Reason) mutable { FAssetEmbeddingResult Result; Result.Embedding = MoveTemp(EmbeddingData.Embedding); OnDataAvailable(MoveTemp(Result), MoveTemp(ErrorMessage), Reason); }, bBuildOnMiss)
```

<a id="sym-321360"></a>

## UE::SemanticSearch::FAssetProcessorManager::GetEmbeddingData::__anon0799381b0902::__anon0799381b0a02

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/AssetProcessorManager.cpp, строка 201 · function

```
UE::SemanticSearch::FAssetProcessorManager::GetEmbeddingData::__anon0799381b0902::__anon0799381b0a02(Private::FEmbeddingDerivedData&& EmbeddingData, FString&& ErrorMessage, EAssetIndexFailureReason Reason)
```

Лямбда AST · строки 201–205

```
200 Захват лямбды — [OnDataAvailable = MoveTemp(InOnDataAvailable)]
202 Объявляет — FAssetEmbeddingResult Result;
203 Записывает в Result.Embedding значение MoveTemp(EmbeddingData.Embedding)
204 Вызывает OnDataAvailable(MoveTemp(Result), MoveTemp(ErrorMessage), Reason)
```

<a id="sym-321361"></a>

## UE::SemanticSearch::FIndexingDataTracker::FIndexingDataTracker

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/AssetProcessorManager.cpp, строка 223 · function

```
UE::SemanticSearch::FIndexingDataTracker::FIndexingDataTracker(TUniqueFunction<void (FAssetIndexingResult &&,FString &&,EAssetIndexFailureReason)> && InCallback)
```

AST · строки 223–224

```
224 Инициализирует — : Callback(MoveTemp(InCallback))
224 Пустое тело функции.
```

<a id="sym-321362"></a>

## UE::SemanticSearch::FIndexingDataTracker::OnCaptionComplete

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/AssetProcessorManager.cpp, строка 226 · function

```
void UE::SemanticSearch::FIndexingDataTracker::OnCaptionComplete(FAssetCaptionResult && InCaption,FString && InError,EAssetIndexFailureReason InReason)
```

AST · строки 226–235

```
229 Объявляет — FScopeLock ScopeLock(&Lock);
230 Записывает в Result.Caption значение MoveTemp(InCaption.Caption)
231 Записывает в Result.Keywords значение MoveTemp(InCaption.Keywords)
232 Если (!InError.IsEmpty() && Error.IsEmpty())
232   Записывает в Error значение MoveTemp(InError)
232   Записывает в Reason значение InReason
234 Вызывает TryFireCallback()
```

<a id="sym-321363"></a>

## UE::SemanticSearch::FIndexingDataTracker::OnEmbeddingComplete

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/AssetProcessorManager.cpp, строка 237 · function

```
void UE::SemanticSearch::FIndexingDataTracker::OnEmbeddingComplete(FAssetEmbeddingResult && InEmbedding,FString && InError,EAssetIndexFailureReason InReason)
```

AST · строки 237–245

```
240 Объявляет — FScopeLock ScopeLock(&Lock);
241 Записывает в Result.Embedding значение MoveTemp(InEmbedding.Embedding)
242 Если (!InError.IsEmpty() && Error.IsEmpty())
242   Записывает в Error значение MoveTemp(InError)
242   Записывает в Reason значение InReason
244 Вызывает TryFireCallback()
```

<a id="sym-321364"></a>

## UE::SemanticSearch::FIndexingDataTracker::OnQuantizedComplete

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/AssetProcessorManager.cpp, строка 247 · function

```
void UE::SemanticSearch::FIndexingDataTracker::OnQuantizedComplete(FAssetQuantizedEmbeddingResult && InQuantized,FString && InError,EAssetIndexFailureReason InReason)
```

AST · строки 247–255

```
250 Объявляет — FScopeLock ScopeLock(&Lock);
251 Записывает в Result.QuantizedCodes значение MoveTemp(InQuantized.QuantizedCodes)
252 Если (!InError.IsEmpty() && Error.IsEmpty())
252   Записывает в Error значение MoveTemp(InError)
252   Записывает в Reason значение InReason
254 Вызывает TryFireCallback()
```

<a id="sym-321365"></a>

## UE::SemanticSearch::FIndexingDataTracker::TryFireCallback

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/AssetProcessorManager.cpp, строка 258 · function

```
void UE::SemanticSearch::FIndexingDataTracker::TryFireCallback()
```

AST · строки 258–264

```
260 Если (CompletedCount.fetch_add(1, std::memory_order_acq_rel) == 1)
262   Вызывает Callback(MoveTemp(Result), MoveTemp(Error), Reason)
```

<a id="sym-321366"></a>

## UE::SemanticSearch::FAssetProcessorManager::GetIndexingData

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/AssetProcessorManager.cpp, строка 267 · function

```
bool UE::SemanticSearch::FAssetProcessorManager::GetIndexingData(const FAssetData & InAssetData,TUniqueFunction<void (FAssetIndexingResult &&,FString &&,EAssetIndexFailureReason)> && InOnDataAvailable,bool bBuildOnMiss)
```

AST · строки 267–287

```
270 Возвращает GetOrCreateTask(InAssetData, [&InOnDataAvailable, bBuildOnMiss](const TSharedRef<Private::FSemanticSearchBuildCacheTask>& Task) { Task->GetRecordData( [OnDataAvailable = MoveTemp(InOnDataAvailable)]( Private::FEmbeddingDerivedData&& EmbeddingData, Private::FCaptionDerivedData&& CaptionData, FString&& ErrorMessage, EAssetIndexFailureReason Reason) mutable { FAssetIndexingResult Result; Result.Caption = MoveTemp(CaptionData.Caption); Result.Keywords = MoveTemp(CaptionData.Keywords); Result.Embedding = MoveTemp(EmbeddingData.Embedding); OnDataAvailable(MoveTemp(Result), MoveTemp(ErrorMessage), Reason); }, bBuildOnMiss); })
```

<a id="sym-321367"></a>

## UE::SemanticSearch::FAssetProcessorManager::GetIndexingData::__anon0799381b0b02

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/AssetProcessorManager.cpp, строка 272 · function

```
UE::SemanticSearch::FAssetProcessorManager::GetIndexingData::__anon0799381b0b02(const TSharedRef<Private::FSemanticSearchBuildCacheTask>& Task)
```

Лямбда AST · строки 272–286

```
271 Захват лямбды — [&InOnDataAvailable, bBuildOnMiss]
273 Вызывает Task->GetRecordData( [OnDataAvailable = MoveTemp(InOnDataAvailable)]( Private::FEmbeddingDerivedData&& EmbeddingData, Private::FCaptionDerivedData&& CaptionData, FString&& ErrorMessage, EAssetIndexFailureReason Reason) mutable { FAssetIndexingResult Result; Result.Caption = MoveTemp(CaptionData.Caption); Result.Keywords = MoveTemp(CaptionData.Keywords); Result.Embedding = MoveTemp(EmbeddingData.Embedding); OnDataAvailable(MoveTemp(Result), MoveTemp(ErrorMessage), Reason); }, bBuildOnMiss)
```

<a id="sym-321368"></a>

## UE::SemanticSearch::FAssetProcessorManager::GetIndexingData::__anon0799381b0b02::__anon0799381b0c02

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/AssetProcessorManager.cpp, строка 279 · function

```
UE::SemanticSearch::FAssetProcessorManager::GetIndexingData::__anon0799381b0b02::__anon0799381b0c02( Private::FEmbeddingDerivedData&& EmbeddingData, Private::FCaptionDerivedData&& CaptionData, FString&& ErrorMessage, EAssetIndexFailureReason Reason)
```

Лямбда AST · строки 279–285

```
274 Захват лямбды — [OnDataAvailable = MoveTemp(InOnDataAvailable)]
280 Объявляет — FAssetIndexingResult Result;
281 Записывает в Result.Caption значение MoveTemp(CaptionData.Caption)
282 Записывает в Result.Keywords значение MoveTemp(CaptionData.Keywords)
283 Записывает в Result.Embedding значение MoveTemp(EmbeddingData.Embedding)
284 Вызывает OnDataAvailable(MoveTemp(Result), MoveTemp(ErrorMessage), Reason)
```

<a id="sym-321369"></a>

## UE::SemanticSearch::FAssetProcessorManager::GetQuantizedIndexingData

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/AssetProcessorManager.cpp, строка 289 · function

```
bool UE::SemanticSearch::FAssetProcessorManager::GetQuantizedIndexingData(const FAssetData & InAssetData,const FIoHash & CodebookHash,TUniqueFunction<void (FAssetIndexingResult &&,FString &&,EAssetIndexFailureReason)> && InOnDataAvailable,bool bBuildOnMiss)
```

AST · строки 289–314

```
292 Объявляет — TSharedRef<FIndexingDataTracker> Tracker = MakeShared<FIndexingDataTracker>(MoveTemp(InOnDataAvailable));
294 Возвращает GetOrCreateTask(InAssetData, [&Tracker, &CodebookHash, bBuildOnMiss](const TSharedRef<Private::FSemanticSearchBuildCacheTask>& Task) { Task->GetCaptionData( [Tracker](Private::FCaptionDerivedData&& CaptionData, FString&& ErrorMessage, EAssetIndexFailureReason Reason) mutable { FAssetCaptionResult Result; Result.Caption = MoveTemp(CaptionData.Caption); Result.Keywords = MoveTemp(CaptionData.Keywords); Tracker->OnCaptionComplete(MoveTemp(Result), MoveTemp(ErrorMessage), Reason); }); Task->GetQuantizedEmbeddingData(CodebookHash, [Tracker](Private::FQuantizedEmbeddingDerivedData&& QuantizedData, FString&& ErrorMessage, EAssetIndexFailureReason Reason) mutable { FAssetQuantizedEmbeddingResult Result; Result.QuantizedCodes = MoveTemp(QuantizedData.QuantizedEmbedding); Tracker->OnQuantizedComplete(MoveTemp(Result), MoveTemp(ErrorMessage), Reason); }, bBuildOnMiss); })
```

<a id="sym-321370"></a>

## UE::SemanticSearch::FAssetProcessorManager::GetQuantizedIndexingData::__anon0799381b0d02

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/AssetProcessorManager.cpp, строка 296 · function

```
UE::SemanticSearch::FAssetProcessorManager::GetQuantizedIndexingData::__anon0799381b0d02(const TSharedRef<Private::FSemanticSearchBuildCacheTask>& Task)
```

Лямбда AST · строки 296–313

```
295 Захват лямбды — [&Tracker, &CodebookHash, bBuildOnMiss]
297 Вызывает Task->GetCaptionData( [Tracker](Private::FCaptionDerivedData&& CaptionData, FString&& ErrorMessage, EAssetIndexFailureReason Reason) mutable { FAssetCaptionResult Result; Result.Caption = MoveTemp(CaptionData.Caption); Result.Keywords = MoveTemp(CaptionData.Keywords); Tracker->OnCaptionComplete(MoveTemp(Result), MoveTemp(ErrorMessage), Reason); })
306 Вызывает Task->GetQuantizedEmbeddingData(CodebookHash, [Tracker](Private::FQuantizedEmbeddingDerivedData&& QuantizedData, FString&& ErrorMessage, EAssetIndexFailureReason Reason) mutable { FAssetQuantizedEmbeddingResult Result; Result.QuantizedCodes = MoveTemp(QuantizedData.QuantizedEmbedding); Tracker->OnQuantizedComplete(MoveTemp(Result), MoveTemp(ErrorMessage), Reason); }, bBuildOnMiss)
```

<a id="sym-321371"></a>

## UE::SemanticSearch::FAssetProcessorManager::GetQuantizedIndexingData::__anon0799381b0d02::__anon0799381b0e02

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/AssetProcessorManager.cpp, строка 299 · function

```
UE::SemanticSearch::FAssetProcessorManager::GetQuantizedIndexingData::__anon0799381b0d02::__anon0799381b0e02(Private::FCaptionDerivedData&& CaptionData, FString&& ErrorMessage, EAssetIndexFailureReason Reason)
```

Лямбда AST · строки 299–304

```
298 Захват лямбды — [Tracker]
300 Объявляет — FAssetCaptionResult Result;
301 Записывает в Result.Caption значение MoveTemp(CaptionData.Caption)
302 Записывает в Result.Keywords значение MoveTemp(CaptionData.Keywords)
303 Вызывает Tracker->OnCaptionComplete(MoveTemp(Result), MoveTemp(ErrorMessage), Reason)
```

<a id="sym-321372"></a>

## UE::SemanticSearch::FAssetProcessorManager::GetQuantizedIndexingData::__anon0799381b0d02::__anon0799381b0f02

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/AssetProcessorManager.cpp, строка 308 · function

```
UE::SemanticSearch::FAssetProcessorManager::GetQuantizedIndexingData::__anon0799381b0d02::__anon0799381b0f02(Private::FQuantizedEmbeddingDerivedData&& QuantizedData, FString&& ErrorMessage, EAssetIndexFailureReason Reason)
```

Лямбда AST · строки 308–312

```
307 Захват лямбды — [Tracker]
309 Объявляет — FAssetQuantizedEmbeddingResult Result;
310 Записывает в Result.QuantizedCodes значение MoveTemp(QuantizedData.QuantizedEmbedding)
311 Вызывает Tracker->OnQuantizedComplete(MoveTemp(Result), MoveTemp(ErrorMessage), Reason)
```

<a id="sym-321373"></a>

## UE::SemanticSearch::FAssetProcessorManager::BatchGetIndexingData

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/AssetProcessorManager.cpp, строка 316 · function

```
void UE::SemanticSearch::FAssetProcessorManager::BatchGetIndexingData(TConstArrayView<FAssetData> Assets,TFunction<void (const FAssetData & Asset,FAssetIndexingResult &&,FString &&,EAssetIndexFailureReason)> OnAssetResult,bool bBuildOnMiss)
```

AST · строки 316–367

```
321 Объявляет — using namespace DerivedData;
323 Объявляет — TArray<Private::FBatchDDCEntry> Entries;
324 Вызывает Entries.Reserve(Assets.Num())
326 Перебор — for (const FAssetData& Asset : Assets)
328   Объявляет — TSharedPtr<IAssetProcessor> Processor = GetProcessorForAsset(Asset);
329   Если (!Processor)
331     Вызывает OnAssetResult(Asset, FAssetIndexingResult(), FString(TEXT("No processor")), EAssetIndexFailureReason::None)
332     Переходит к следующей итерации — continue;
335   Объявляет — FCacheKey CacheKey = Private::FSemanticSearchBuildCacheTask::GenerateCacheKey(Asset, Processor.ToSharedRef());
336   Если (CacheKey == FCacheKey::Empty)
338     Вызывает OnAssetResult(Asset, FAssetIndexingResult(), FString(TEXT("Invalid cache key")), EAssetIndexFailureReason::None)
339     Переходит к следующей итерации — continue;
342   Объявляет — TSharedPtr<Private::FSemanticSearchBuildCacheTask> Task;
343   Вызывает BuildsJobs.FindOrProduceAndApply( CacheKey, [&Asset, &Processor, &CacheKey]() -> TSharedRef<Private::FSemanticSearchBuildCacheTask> { return Private::FSemanticSearchBuildCacheTask::Create(Asset, Processor.ToSharedRef(), FCacheKey(CacheKey)).ToSharedRef(); }, [&Task](const TSharedRef<Private::FSemanticSearchBuildCacheTask>& InTask) { Task = InTask; })
354   Вызывает Entries.Add({ FAssetData(Asset), Task, MoveTemp(CacheKey) })
357 Вызывает Private::FSemanticSearchBuildCacheTask::BatchGetRecordData(MoveTemp(Entries), [OnAssetResult](const FAssetData& Asset, Private::FEmbeddingDerivedData&& EmbData, Private::FCaptionDerivedData&& CapData, FString&& Error, EAssetIndexFailureReason Reason) { FAssetIndexingResult Result; Result.Embedding = MoveTemp(EmbData.Embedding); Result.Caption = MoveTemp(CapData.Caption); Result.Keywords = MoveTemp(CapData.Keywords); OnAssetResult(Asset, MoveTemp(Result), MoveTemp(Error), Reason); }, bBuildOnMiss)
```

<a id="sym-321374"></a>

## UE::SemanticSearch::FAssetProcessorManager::BatchGetIndexingData::__anon0799381b1002

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/AssetProcessorManager.cpp, строка 346 · function

```
TSharedRef<Private::FSemanticSearchBuildCacheTask> UE::SemanticSearch::FAssetProcessorManager::BatchGetIndexingData::__anon0799381b1002()
```

Лямбда AST · строки 346–348

```
345 Захват лямбды — [&Asset, &Processor, &CacheKey]
347 Возвращает Private::FSemanticSearchBuildCacheTask::Create(Asset, Processor.ToSharedRef(), FCacheKey(CacheKey)).ToSharedRef()
```

<a id="sym-321375"></a>

## UE::SemanticSearch::FAssetProcessorManager::BatchGetIndexingData::__anon0799381b1102

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/AssetProcessorManager.cpp, строка 350 · function

```
UE::SemanticSearch::FAssetProcessorManager::BatchGetIndexingData::__anon0799381b1102(const TSharedRef<Private::FSemanticSearchBuildCacheTask>& InTask)
```

Лямбда AST · строки 350–352

```
349 Захват лямбды — [&Task]
351 Записывает в Task значение InTask
```

<a id="sym-321376"></a>

## UE::SemanticSearch::FAssetProcessorManager::BatchGetIndexingData::__anon0799381b1202

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/AssetProcessorManager.cpp, строка 360 · function

```
UE::SemanticSearch::FAssetProcessorManager::BatchGetIndexingData::__anon0799381b1202(const FAssetData& Asset, Private::FEmbeddingDerivedData&& EmbData, Private::FCaptionDerivedData&& CapData, FString&& Error, EAssetIndexFailureReason Reason)
```

Лямбда AST · строки 360–366

```
358 Захват лямбды — [OnAssetResult]
361 Объявляет — FAssetIndexingResult Result;
362 Записывает в Result.Embedding значение MoveTemp(EmbData.Embedding)
363 Записывает в Result.Caption значение MoveTemp(CapData.Caption)
364 Записывает в Result.Keywords значение MoveTemp(CapData.Keywords)
365 Вызывает OnAssetResult(Asset, MoveTemp(Result), MoveTemp(Error), Reason)
```

<a id="sym-321377"></a>

## UE::SemanticSearch::FAssetProcessorManager::BatchGetQuantizedIndexingData

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/AssetProcessorManager.cpp, строка 369 · function

```
void UE::SemanticSearch::FAssetProcessorManager::BatchGetQuantizedIndexingData(TConstArrayView<FAssetData> Assets,const FIoHash & CodebookHash,TFunction<void (const FAssetData & Asset,FAssetIndexingResult &&,FString &&,EAssetIndexFailureReason)> OnAssetResult,bool bBuildOnMiss)
```

AST · строки 369–421

```
375 Объявляет — using namespace DerivedData;
377 Объявляет — TArray<Private::FBatchDDCEntry> Entries;
378 Вызывает Entries.Reserve(Assets.Num())
380 Перебор — for (const FAssetData& Asset : Assets)
382   Объявляет — TSharedPtr<IAssetProcessor> Processor = GetProcessorForAsset(Asset);
383   Если (!Processor)
385     Вызывает OnAssetResult(Asset, FAssetIndexingResult(), FString(TEXT("No processor")), EAssetIndexFailureReason::None)
386     Переходит к следующей итерации — continue;
389   Объявляет — FCacheKey CacheKey = Private::FSemanticSearchBuildCacheTask::GenerateCacheKey(Asset, Processor.ToSharedRef());
390   Если (CacheKey == FCacheKey::Empty)
392     Вызывает OnAssetResult(Asset, FAssetIndexingResult(), FString(TEXT("Invalid cache key")), EAssetIndexFailureReason::None)
393     Переходит к следующей итерации — continue;
396   Объявляет — TSharedPtr<Private::FSemanticSearchBuildCacheTask> Task;
397   Вызывает BuildsJobs.FindOrProduceAndApply( CacheKey, [&Asset, &Processor, &CacheKey]() -> TSharedRef<Private::FSemanticSearchBuildCacheTask> { return Private::FSemanticSearchBuildCacheTask::Create(Asset, Processor.ToSharedRef(), FCacheKey(CacheKey)).ToSharedRef(); }, [&Task](const TSharedRef<Private::FSemanticSearchBuildCacheTask>& InTask) { Task = InTask; })
408   Вызывает Entries.Add({ FAssetData(Asset), Task, MoveTemp(CacheKey) })
411 Вызывает Private::FSemanticSearchBuildCacheTask::BatchGetQuantizedRecordData(MoveTemp(Entries), CodebookHash, [OnAssetResult](const FAssetData& Asset, Private::FCaptionDerivedData&& CapData, Private::FQuantizedEmbeddingDerivedData&& QData, FString&& Error, EAssetIndexFailureReason Reason) { FAssetIndexingResult Result; Result.Caption = MoveTemp(CapData.Caption); Result.Keywords = MoveTemp(CapData.Keywords); Result.QuantizedCodes = MoveTemp(QData.QuantizedEmbedding); OnAssetResult(Asset, MoveTemp(Result), MoveTemp(Error), Reason); }, bBuildOnMiss)
```

<a id="sym-321378"></a>

## UE::SemanticSearch::FAssetProcessorManager::BatchGetQuantizedIndexingData::__anon0799381b1302

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/AssetProcessorManager.cpp, строка 400 · function

```
TSharedRef<Private::FSemanticSearchBuildCacheTask> UE::SemanticSearch::FAssetProcessorManager::BatchGetQuantizedIndexingData::__anon0799381b1302()
```

Лямбда AST · строки 400–402

```
399 Захват лямбды — [&Asset, &Processor, &CacheKey]
401 Возвращает Private::FSemanticSearchBuildCacheTask::Create(Asset, Processor.ToSharedRef(), FCacheKey(CacheKey)).ToSharedRef()
```

<a id="sym-321379"></a>

## UE::SemanticSearch::FAssetProcessorManager::BatchGetQuantizedIndexingData::__anon0799381b1402

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/AssetProcessorManager.cpp, строка 404 · function

```
UE::SemanticSearch::FAssetProcessorManager::BatchGetQuantizedIndexingData::__anon0799381b1402(const TSharedRef<Private::FSemanticSearchBuildCacheTask>& InTask)
```

Лямбда AST · строки 404–406

```
403 Захват лямбды — [&Task]
405 Записывает в Task значение InTask
```

<a id="sym-321380"></a>

## UE::SemanticSearch::FAssetProcessorManager::BatchGetQuantizedIndexingData::__anon0799381b1502

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/AssetProcessorManager.cpp, строка 414 · function

```
UE::SemanticSearch::FAssetProcessorManager::BatchGetQuantizedIndexingData::__anon0799381b1502(const FAssetData& Asset, Private::FCaptionDerivedData&& CapData, Private::FQuantizedEmbeddingDerivedData&& QData, FString&& Error, EAssetIndexFailureReason Reason)
```

Лямбда AST · строки 414–420

```
412 Захват лямбды — [OnAssetResult]
415 Объявляет — FAssetIndexingResult Result;
416 Записывает в Result.Caption значение MoveTemp(CapData.Caption)
417 Записывает в Result.Keywords значение MoveTemp(CapData.Keywords)
418 Записывает в Result.QuantizedCodes значение MoveTemp(QData.QuantizedEmbedding)
419 Вызывает OnAssetResult(Asset, MoveTemp(Result), MoveTemp(Error), Reason)
```

<a id="sym-321381"></a>

## UE::SemanticSearch::FAssetProcessorManager::RegisterAssetProcessor

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/AssetProcessorManager.cpp, строка 423 · function

```
void UE::SemanticSearch::FAssetProcessorManager::RegisterAssetProcessor(TSharedRef<IAssetProcessor> && AssetProcessor)
```

AST · строки 423–452

```
425 Объявляет — UClass& AssetClass = AssetProcessor->GetSupportedClass();
427 Если (!ensureMsgf(AssetClass.HasAnyClassFlags(CLASS_Native), TEXT("The asset processor only support native asset type. The unreal is not really made to properly support non native asset types.")))
429   Завершает вызов без значения
432 Объявляет — const FTopLevelAssetPath ClassPath = AssetClass.GetClassPathName();
434 Объявляет — TSharedPtr<IAssetProcessor> ExistingAssetProcessor;
436 Объявляет — FReadScopeLock ReadLock(AssetTypeToProcessorLock);
437 Записывает в ExistingAssetProcessor значение AssetTypeToProcessor.FindRef(ClassPath)
440 Если (ExistingAssetProcessor)
442   Вызывает UnregisterAssetProcessor(AssetClass)
445 Объявляет — TSharedPtr<IAssetProcessor> ProcessorPtr = AssetProcessor;
447 Объявляет — FWriteScopeLock WriteLock(AssetTypeToProcessorLock);
448 Вызывает AssetTypeToProcessor.Add(ClassPath, MoveTemp(AssetProcessor))
451 Вызывает PopulateChildClassesCache(AssetClass, ProcessorPtr)
```

<a id="sym-321382"></a>

## UE::SemanticSearch::FAssetProcessorManager::UnregisterAssetProcessor

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/AssetProcessorManager.cpp, строка 454 · function

```
void UE::SemanticSearch::FAssetProcessorManager::UnregisterAssetProcessor(UClass & Class)
```

AST · строки 454–462

```
457 Объявляет — FWriteScopeLock WriteLock(AssetTypeToProcessorLock);
458 Вызывает AssetTypeToProcessor.Remove(Class.GetClassPathName())
461 Вызывает PopulateChildClassesCache(Class, nullptr)
```

<a id="sym-321383"></a>

## UE::SemanticSearch::FAssetProcessorManager::PopulateChildClassesCache

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/AssetProcessorManager.cpp, строка 464 · function

```
void UE::SemanticSearch::FAssetProcessorManager::PopulateChildClassesCache(UClass & Class,TSharedPtr<IAssetProcessor> Processor)
```

AST · строки 464–485

```
466 Объявляет — constexpr bool bRecursive = true;
467 Объявляет — TArray<UClass*> DerivedClasses;
468 Вызывает GetDerivedClasses(&Class, DerivedClasses, bRecursive)
470 Объявляет — FWriteScopeLock WriteLock(AssetTypeToProcessorLock);
471 Перебор — for (UClass* ChildClass : DerivedClasses)
473   Если (ChildClass && ChildClass->HasAnyClassFlags(CLASS_Native))
475     Если (Processor && Processor->SupportDerivedClasses())
477       Вызывает AssetTypeToProcessor.Add(ChildClass->GetClassPathName(), Processor)
479     Иначе
481       Вызывает AssetTypeToProcessor.Remove(ChildClass->GetClassPathName())
```

<a id="sym-321384"></a>

## UE::SemanticSearch::FAssetProcessorManager::OnObjectsReinstanced

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/AssetProcessorManager.cpp, строка 487 · function

```
void UE::SemanticSearch::FAssetProcessorManager::OnObjectsReinstanced(const TMap<UObject *,UObject * > & InReplacementObjects)
```

AST · строки 487–514

```
489 Объявляет — FWriteScopeLock WriteLock(AssetTypeToProcessorLock);
490 Объявляет — TChunkedArray<TPair<FTopLevelAssetPath, TSharedPtr<IAssetProcessor>>> ProcessorsToAdd;
491 Цикл — for (auto It = AssetTypeToProcessor.CreateIterator(); It; ++It)
493   Если (UObject* const* NewObject = InReplacementObjects.Find(FindObject<UClass>(nullptr, *It->Key.ToString())))
495     Если (*NewObject)
497       Если (const UClass* NewClass = Cast<const UClass>(*NewObject))
499         Если (NewClass->HasAnyClassFlags(CLASS_Native))
501           Вызывает ProcessorsToAdd.AddElement(TPair<FTopLevelAssetPath, TSharedPtr<IAssetProcessor>>(NewClass->GetClassPathName(), MoveTemp(It->Value)))
505     Вызывает It.RemoveCurrent()
509 Вызывает AssetTypeToProcessor.Reserve(AssetTypeToProcessor.Num() + ProcessorsToAdd.Num())
510 Перебор — for (TPair<FTopLevelAssetPath, TSharedPtr<IAssetProcessor>>& Pair : ProcessorsToAdd)
512   Вызывает AssetTypeToProcessor.Add(MoveTemp(Pair.Key), MoveTemp(Pair.Value))
```

<a id="sym-321385"></a>

## UE::SemanticSearch::FAssetProcessorManager::OnModuleUnloaded

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/AssetProcessorManager.cpp, строка 516 · function

```
void UE::SemanticSearch::FAssetProcessorManager::OnModuleUnloaded(TConstArrayView<UPackage * > UnloadingPackages)
```

AST · строки 516–529

```
518 Объявляет — FWriteScopeLock WriteLock(AssetTypeToProcessorLock);
519 Цикл — for (auto It = AssetTypeToProcessor.CreateIterator(); It ; ++It)
521   Если (const UClass* Class = FindObject<UClass>(nullptr, *It->Key.ToString()))
523     Если (UnloadingPackages.Contains(Class->GetPackage()))
525       Вызывает It.RemoveCurrent()
```

<a id="sym-321386"></a>

## UE::SemanticSearch::FAssetProcessorManager::OnHotReloadComplete

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/AssetProcessorManager.cpp, строка 531 · function

```
void UE::SemanticSearch::FAssetProcessorManager::OnHotReloadComplete()
```

AST · строки 531–541

```
533 Объявляет — FWriteScopeLock WriteLock(AssetTypeToProcessorLock);
534 Цикл — for (auto It = AssetTypeToProcessor.CreateIterator(); It; ++It)
536   Если (!FindObject<UClass>(nullptr, *It->Key.ToString()))
538     Вызывает It.RemoveCurrent()
```

<a id="sym-321387"></a>

## UE::SemanticSearch::Private::SetMetadata

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/AssetProcessors/AssetProcessorUtils.cpp, строка 20 · function

```
void UE::SemanticSearch::Private::SetMetadata(const TSharedPtr<FJsonObject> & Metadata,const TSharedRef<const FAssetData> & InAsset,FName AssetDataTag,FStringView CaptionMetadataKey)
```

AST · строки 20–31

```
26 Объявляет — FString Value;
27 Если (InAsset->GetTagValue(AssetDataTag, Value))
29   Вызывает Metadata->SetStringField(FString(CaptionMetadataKey), MoveTemp(Value))
```

<a id="sym-321388"></a>

## UE::SemanticSearch::Private::SetMetadataWithDisplayString

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/AssetProcessors/AssetProcessorUtils.cpp, строка 33 · function

```
void UE::SemanticSearch::Private::SetMetadataWithDisplayString(const TSharedPtr<FJsonObject> & Metadata,const TSharedRef<const FAssetData> & InAsset,FName AssetDataTag,FStringView CaptionMetadataKey,const TMap<FString,FString> & DisplayMap)
```

AST · строки 33–46

```
40 Объявляет — FString Value;
41 Если (InAsset->GetTagValue(AssetDataTag, Value))
43   Объявляет — const FString* DisplayValue = DisplayMap.Find(Value);
44   Вызывает Metadata->SetStringField(FString(CaptionMetadataKey), DisplayValue ? *DisplayValue : MoveTemp(Value))
```

<a id="sym-321389"></a>

## UE::SemanticSearch::Private::PopulateFromEnum

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/AssetProcessors/AssetProcessorUtils.cpp, строка 48 · function

```
void UE::SemanticSearch::Private::PopulateFromEnum(TMap<FString,FString> & OutMap,const UEnum * Enum)
```

AST · строки 48–61

```
51 Вызывает check(IsInGameThread())
53 Цикл — for (int32 Index = 0; Index < Enum->NumEnums() - 1; ++Index)
55   Объявляет — FString Key = Enum->GetNameStringByIndex(Index);
58   Объявляет — FString DisplayValue = Enum->GetDisplayNameTextByIndex(Index).BuildSourceString();
59   Вызывает OutMap.Add(MoveTemp(Key), MoveTemp(DisplayValue))
```

<a id="sym-321390"></a>

## UE::SemanticSearch::Private::RegisterDefaultAssetProcessors

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/AssetProcessors/AssetProcessorUtils.cpp, строка 63 · function

```
void UE::SemanticSearch::Private::RegisterDefaultAssetProcessors()
```

AST · строки 63–72

```
65 Объявляет — UE::SemanticSearch::FAssetProcessorManager& Manager = UE::SemanticSearch::FAssetProcessorManager::Get();
66 Вызывает Manager.RegisterAssetProcessor<FMaterialProcessor>()
67 Вызывает Manager.RegisterAssetProcessor<FMaterialInstanceProcessor>()
68 Вызывает Manager.RegisterAssetProcessor<FStaticMeshProcessor>()
69 Вызывает Manager.RegisterAssetProcessor<FSkeletalMeshProcessor>()
70 Вызывает Manager.RegisterAssetProcessor<FTextureProcessor>()
71 Вызывает Manager.RegisterAssetProcessor<FBlueprintProcessor>()
```

<a id="sym-321391"></a>

## UE::SemanticSearch::Private::SetMetadata

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/AssetProcessors/AssetProcessorUtils.h, строка 22 · prototype

```
void UE::SemanticSearch::Private::SetMetadata(const TSharedPtr<FJsonObject> & Metadata,const TSharedRef<const FAssetData> & InAsset,FName AssetDataTag,FStringView CaptionMetadataKey)
```

[Разбор связанной реализации](symbols-0322.md#sym-321387)

Комментарий исходника

```
Reads AssetDataTag from InAsset and, if present, writes the raw value into Metadata under CaptionMetadataKey.

@param Metadata              JSON object to write the field into
@param InAsset               Asset whose tag store is queried
@param AssetDataTag          Tag name to look up on the asset
@param CaptionMetadataKey    Key used when writing the field into Metadata
```

<a id="sym-321392"></a>

## UE::SemanticSearch::Private::SetMetadataWithDisplayString

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/AssetProcessors/AssetProcessorUtils.h, строка 38 · prototype

```
void UE::SemanticSearch::Private::SetMetadataWithDisplayString(const TSharedPtr<FJsonObject> & Metadata,const TSharedRef<const FAssetData> & InAsset,FName AssetDataTag,FStringView CaptionMetadataKey,const TMap<FString,FString> & DisplayMap)
```

[Разбор связанной реализации](symbols-0322.md#sym-321388)

Комментарий исходника

```
Reads AssetDataTag from InAsset and, if present, writes the value into Metadata under CaptionMetadataKey.
If DisplayMap contains an entry for the raw value, the mapped display string is written instead.

@param Metadata              JSON object to write the field into
@param InAsset               Asset whose tag store is queried
@param AssetDataTag          Tag name to look up on the asset
@param CaptionMetadataKey    Key used when writing the field into Metadata
@param DisplayMap            Optional remapping from raw enum name strings to human-readable display strings
```

<a id="sym-321393"></a>

## UE::SemanticSearch::Private::PopulateFromEnum

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/AssetProcessors/AssetProcessorUtils.h, строка 52 · prototype

```
void UE::SemanticSearch::Private::PopulateFromEnum(TMap<FString,FString> & OutMap,const UEnum * Enum)
```

[Разбор связанной реализации](symbols-0322.md#sym-321389)

Комментарий исходника

```
Populates OutMap with name-to-display-string entries for every enumerator in Enum.
Must be called on the game thread as reflection data is not thread safe in the editor.

@param OutMap    Map to populate with enumerator name to display string pairs
@param Enum      Enum whose enumerators are iterated
```

<a id="sym-321394"></a>

## UE::SemanticSearch::Private::RegisterDefaultAssetProcessors

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/AssetProcessors/AssetProcessorUtils.h, строка 57 · prototype

```
void UE::SemanticSearch::Private::RegisterDefaultAssetProcessors()
```

[Разбор связанной реализации](symbols-0322.md#sym-321390)

Комментарий исходника

```
Register the build in asset processor that ship with this plugin
```

<a id="sym-321395"></a>

## UE::SemanticSearch::Private::FBlueprintProcessor::GetSupportedClass

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/AssetProcessors/BlueprintAssetProcessor.cpp, строка 14 · function

```
UClass & UE::SemanticSearch::Private::FBlueprintProcessor::GetSupportedClass() const
```

Границы Ctags · строки 14–17

```
16 Возвращает *UBlueprint::StaticClass()
```

<a id="sym-321396"></a>

## UE::SemanticSearch::Private::FBlueprintProcessor::SupportDerivedClasses

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/AssetProcessors/BlueprintAssetProcessor.cpp, строка 19 · function

```
bool UE::SemanticSearch::Private::FBlueprintProcessor::SupportDerivedClasses() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 19–22

```
21 Возвращает true
```

<a id="sym-321397"></a>

## UE::SemanticSearch::Private::FBlueprintProcessor::GetMetadata

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/AssetProcessors/BlueprintAssetProcessor.cpp, строка 24 · function

```
TSharedPtr<FJsonObject> UE::SemanticSearch::Private::FBlueprintProcessor::GetMetadata(const TSharedRef<const FAssetData> & InAsset) const
```

AST · строки 24–40

```
26 Объявляет — TSharedPtr<FJsonObject> Metadata = MakeShared<FJsonObject>();
28 Вызывает SetMetadata(Metadata, InAsset, FBlueprintTags::ParentClassPath, TEXTVIEW("Parent Class"))
29 Вызывает SetMetadata(Metadata, InAsset, FBlueprintTags::NativeParentClassPath, TEXTVIEW("Native Parent Class"))
30 Вызывает SetMetadata(Metadata, InAsset, FBlueprintTags::BlueprintType, TEXTVIEW("Blueprint Type"))
31 Вызывает SetMetadata(Metadata, InAsset, FBlueprintTags::BlueprintDescription, TEXTVIEW("Description"))
32 Вызывает SetMetadata(Metadata, InAsset, FBlueprintTags::BlueprintCategory, TEXTVIEW("Category"))
33 Вызывает SetMetadata(Metadata, InAsset, FBlueprintTags::IsDataOnly, TEXTVIEW("Is Data Only"))
34 Вызывает SetMetadata(Metadata, InAsset, FBlueprintTags::NumReplicatedProperties, TEXTVIEW("Replicated Properties"))
35 Вызывает SetMetadata(Metadata, InAsset, FBlueprintTags::NumNativeComponents, TEXTVIEW("Native Components"))
36 Вызывает SetMetadata(Metadata, InAsset, FBlueprintTags::NumBlueprintComponents, TEXTVIEW("Blueprint Components"))
37 Вызывает SetMetadata(Metadata, InAsset, FBlueprintTags::ImplementedInterfaces, TEXTVIEW("Implemented Interfaces"))
39 Возвращает Metadata
```

<a id="sym-321398"></a>

## UE::SemanticSearch::Private::FBlueprintProcessor::GetProcessSubBucketName

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/AssetProcessors/BlueprintAssetProcessor.h, строка 13 · function

```
FStringView UE::SemanticSearch::Private::FBlueprintProcessor::GetProcessSubBucketName() const
```

Возвращает результат TEXTVIEW с аргументами "FBlueprintProcessor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 13–16

```
15 Возвращает TEXTVIEW("FBlueprintProcessor")
```

<a id="sym-321399"></a>

## UE::SemanticSearch::Private::FBlueprintProcessor::GetSupportedClass

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/AssetProcessors/BlueprintAssetProcessor.h, строка 19 · prototype

```
UClass & UE::SemanticSearch::Private::FBlueprintProcessor::GetSupportedClass() const
```

[Разбор связанной реализации](symbols-0322.md#sym-321395)

Комментарий исходника

```
Thread safe
```

<a id="sym-321400"></a>

## UE::SemanticSearch::Private::FBlueprintProcessor::SupportDerivedClasses

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/AssetProcessors/BlueprintAssetProcessor.h, строка 20 · prototype

```
bool UE::SemanticSearch::Private::FBlueprintProcessor::SupportDerivedClasses() const
```

[Разбор связанной реализации](symbols-0322.md#sym-321396)

<a id="sym-321401"></a>

## UE::SemanticSearch::Private::FBlueprintProcessor::GetMetadata

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/AssetProcessors/BlueprintAssetProcessor.h, строка 22 · prototype

```
TSharedPtr<FJsonObject> UE::SemanticSearch::Private::FBlueprintProcessor::GetMetadata(const TSharedRef<const FAssetData> & InAsset) const
```

[Разбор связанной реализации](symbols-0322.md#sym-321397)

<a id="sym-321402"></a>

## UE::SemanticSearch::Private::FMaterialProcessor::GetSupportedClass

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/AssetProcessors/MaterialAssetProcessor.cpp, строка 15 · function

```
UClass & UE::SemanticSearch::Private::FMaterialProcessor::GetSupportedClass() const
```

Границы Ctags · строки 15–18

```
17 Возвращает *UMaterial::StaticClass()
```

<a id="sym-321403"></a>

## UE::SemanticSearch::Private::FMaterialProcessor::SupportDerivedClasses

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/AssetProcessors/MaterialAssetProcessor.cpp, строка 20 · function

```
bool UE::SemanticSearch::Private::FMaterialProcessor::SupportDerivedClasses() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 20–23

```
22 Возвращает false
```

<a id="sym-321404"></a>

## UE::SemanticSearch::Private::FMaterialProcessor::DecodeShadingModelsBitmask

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/AssetProcessors/MaterialAssetProcessor.cpp, строка 25 · function

```
FString UE::SemanticSearch::Private::FMaterialProcessor::DecodeShadingModelsBitmask(const FString & BitmaskStr) const
```

AST · строки 25–51

```
28 Объявляет — constexpr FStringView Prefix = TEXTVIEW("(ShadingModelField=");
29 Объявляет — constexpr FStringView Suffix = TEXTVIEW(")");
30 Если (!ensureMsgf(BitmaskStr.StartsWith(Prefix) && BitmaskStr.EndsWith(Suffix), TEXT("FMaterialProcessor::DecodeShadingModelsBitmask: unexpected format '%s'"), *BitmaskStr))
33   Возвращает FString()
36 Объявляет — const FString NumberStr = BitmaskStr.Mid(Prefix.Len(), BitmaskStr.Len() - Prefix.Len() - 1);
37 Объявляет — const int32 Bitmask = FCString::Atoi(*NumberStr);
39 Объявляет — TArray<FString> ActiveModels;
40 Цикл — for (int32 Index = 0; Index < ShadingModelIndexToName.Num(); ++Index)
42   Если (Bitmask & (1 << Index))
44     Объявляет — const FString& EnumName = ShadingModelIndexToName[Index];
45     Объявляет — const FString* Display = MetaDataValueStringToDisplayString.Find(EnumName);
46     Вызывает ActiveModels.Add(Display ? *Display : EnumName)
50 Возвращает FString::Join(ActiveModels, TEXT(", "))
```

<a id="sym-321405"></a>

## UE::SemanticSearch::Private::FMaterialProcessor::GetMetadata

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/AssetProcessors/MaterialAssetProcessor.cpp, строка 53 · function

```
TSharedPtr<FJsonObject> UE::SemanticSearch::Private::FMaterialProcessor::GetMetadata(const TSharedRef<const FAssetData> & InAsset) const
```

AST · строки 53–98

```
55 Объявляет — TSharedPtr<FJsonObject> Metadata = MakeShared<FJsonObject>();
57 Объявляет — static const FName MaterialDomainTag(TEXT("MaterialDomain"));
58 Вызывает SetMetadataWithDisplayString(Metadata, InAsset, MaterialDomainTag, TEXTVIEW("Material Domain"), MetaDataValueStringToDisplayString)
60 Объявляет — static const FName BlendModeTag(TEXT("BlendMode"));
61 Вызывает SetMetadataWithDisplayString(Metadata, InAsset, BlendModeTag, TEXTVIEW("Blend Mode"), MetaDataValueStringToDisplayString)
63 Объявляет — static const FName ShadingModelTag(TEXT("ShadingModel"));
64 Вызывает SetMetadataWithDisplayString(Metadata, InAsset, ShadingModelTag, TEXTVIEW("Shading Model"), MetaDataValueStringToDisplayString)
66 Объявляет — static const FName ShadingModelsTag(TEXT("ShadingModels"));
68 Объявляет — FString Value;
69 Если (InAsset->GetTagValue(ShadingModelsTag, Value))
71   Объявляет — FString Decoded = DecodeShadingModelsBitmask(Value);
72   Если (!Decoded.IsEmpty())
74     Вызывает Metadata->SetStringField(FString(TEXTVIEW("Shading Models")), MoveTemp(Decoded))
79 Объявляет — static const FName DecalResponseTag(TEXT("MaterialDecalResponse"));
80 Вызывает SetMetadataWithDisplayString(Metadata, InAsset, DecalResponseTag, TEXTVIEW("Decal Response"), MetaDataValueStringToDisplayString)
82 Объявляет — static const FName TranslucencyLightingModeTag(TEXT("TranslucencyLightingMode"));
83 Вызывает SetMetadataWithDisplayString(Metadata, InAsset, TranslucencyLightingModeTag, TEXTVIEW("Translucency Lighting Mode"), MetaDataValueStringToDisplayString)
85 Объявляет — static const FName HasSceneColorTag(TEXT("HasSceneColor"));
86 Вызывает SetMetadata(Metadata, InAsset, HasSceneColorTag, TEXTVIEW("Has Scene Color"))
88 Объявляет — static const FName HasPerInstanceRandomTag(TEXT("HasPerInstanceRandom"));
89 Вызывает SetMetadata(Metadata, InAsset, HasPerInstanceRandomTag, TEXTVIEW("Has Per Instance Random"))
91 Объявляет — static const FName HasPerInstanceCustomDataTag(TEXT("HasPerInstanceCustomData"));
92 Вызывает SetMetadata(Metadata, InAsset, HasPerInstanceCustomDataTag, TEXTVIEW("Has Per Instance Custom Data"))
94 Объявляет — static const FName HasVertexInterpolatorTag(TEXT("HasVertexInterpolator"));
95 Вызывает SetMetadata(Metadata, InAsset, HasVertexInterpolatorTag, TEXTVIEW("Has Vertex Interpolator"))
97 Возвращает Metadata
```

<a id="sym-321406"></a>

## UE::SemanticSearch::Private::FMaterialProcessor::FMaterialProcessor

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/AssetProcessors/MaterialAssetProcessor.cpp, строка 100 · function

```
UE::SemanticSearch::Private::FMaterialProcessor::FMaterialProcessor()
```

AST · строки 100–116

```
102 Вызывает check(IsInGameThread())
104 Объявляет — const UEnum* ShadingModelEnum = StaticEnum<EMaterialShadingModel>();
105 Вызывает ShadingModelIndexToName.SetNum(MSM_NUM)
106 Цикл — for (int32 Index = 0; Index < MSM_NUM; ++Index)
108   Записывает в ShadingModelIndexToName[Index] значение ShadingModelEnum->GetNameStringByIndex(Index)
111 Вызывает PopulateFromEnum(MetaDataValueStringToDisplayString, StaticEnum<EMaterialDomain>())
112 Вызывает PopulateFromEnum(MetaDataValueStringToDisplayString, StaticEnum<EBlendMode>())
113 Вызывает PopulateFromEnum(MetaDataValueStringToDisplayString, StaticEnum<EMaterialShadingModel>())
114 Вызывает PopulateFromEnum(MetaDataValueStringToDisplayString, StaticEnum<EMaterialDecalResponse>())
115 Вызывает PopulateFromEnum(MetaDataValueStringToDisplayString, StaticEnum<ETranslucencyLightingMode>())
```

<a id="sym-321407"></a>

## UE::SemanticSearch::Private::FMaterialProcessor::FMaterialProcessor

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/AssetProcessors/MaterialAssetProcessor.h, строка 14 · prototype

```
UE::SemanticSearch::Private::FMaterialProcessor::FMaterialProcessor()
```

[Разбор связанной реализации](symbols-0322.md#sym-321406)

Комментарий исходника

```
Must be created on the game thread
```

<a id="sym-321408"></a>

## UE::SemanticSearch::Private::FMaterialProcessor::GetProcessSubBucketName

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/AssetProcessors/MaterialAssetProcessor.h, строка 16 · function

```
FStringView UE::SemanticSearch::Private::FMaterialProcessor::GetProcessSubBucketName() const
```

Возвращает результат TEXTVIEW с аргументами "FMaterialProcessor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 16–19

```
18 Возвращает TEXTVIEW("FMaterialProcessor")
```

<a id="sym-321409"></a>

## UE::SemanticSearch::Private::FMaterialProcessor::GetSupportedClass

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/AssetProcessors/MaterialAssetProcessor.h, строка 22 · prototype

```
UClass & UE::SemanticSearch::Private::FMaterialProcessor::GetSupportedClass() const
```

[Разбор связанной реализации](symbols-0322.md#sym-321402)

Комментарий исходника

```
Thread safe
```

<a id="sym-321410"></a>

## UE::SemanticSearch::Private::FMaterialProcessor::SupportDerivedClasses

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/AssetProcessors/MaterialAssetProcessor.h, строка 23 · prototype

```
bool UE::SemanticSearch::Private::FMaterialProcessor::SupportDerivedClasses() const
```

[Разбор связанной реализации](symbols-0322.md#sym-321403)

<a id="sym-321411"></a>

## UE::SemanticSearch::Private::FMaterialProcessor::GetMetadata

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/AssetProcessors/MaterialAssetProcessor.h, строка 25 · prototype

```
TSharedPtr<FJsonObject> UE::SemanticSearch::Private::FMaterialProcessor::GetMetadata(const TSharedRef<const FAssetData> & InAsset) const
```

[Разбор связанной реализации](symbols-0322.md#sym-321405)

<a id="sym-321412"></a>

## UE::SemanticSearch::Private::FMaterialProcessor::DecodeShadingModelsBitmask

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/AssetProcessors/MaterialAssetProcessor.h, строка 28 · prototype

```
FString UE::SemanticSearch::Private::FMaterialProcessor::DecodeShadingModelsBitmask(const FString & BitmaskStr) const
```

[Разбор связанной реализации](symbols-0322.md#sym-321404)

<a id="sym-321413"></a>

## UE::SemanticSearch::Private::FMaterialInstanceProcessor::FMaterialInstanceProcessor

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/AssetProcessors/MaterialInstanceAssetProcessor.cpp, строка 13 · prototype

```
UE::SemanticSearch::Private::FMaterialInstanceProcessor::FMaterialInstanceProcessor()
```

Явное объявление · строки 13–13

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-321414"></a>

## UE::SemanticSearch::Private::FMaterialInstanceProcessor::GetSupportedClass

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/AssetProcessors/MaterialInstanceAssetProcessor.cpp, строка 15 · function

```
UClass & UE::SemanticSearch::Private::FMaterialInstanceProcessor::GetSupportedClass() const
```

Границы Ctags · строки 15–18

```
17 Возвращает *UMaterialInstance::StaticClass()
```

<a id="sym-321415"></a>

## UE::SemanticSearch::Private::FMaterialInstanceProcessor::SupportDerivedClasses

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/AssetProcessors/MaterialInstanceAssetProcessor.cpp, строка 20 · function

```
bool UE::SemanticSearch::Private::FMaterialInstanceProcessor::SupportDerivedClasses() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 20–23

```
22 Возвращает true
```

<a id="sym-321416"></a>

## UE::SemanticSearch::Private::FMaterialInstanceProcessor::GetMetadata

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/AssetProcessors/MaterialInstanceAssetProcessor.cpp, строка 25 · function

```
TSharedPtr<FJsonObject> UE::SemanticSearch::Private::FMaterialInstanceProcessor::GetMetadata(const TSharedRef<const FAssetData> & InAsset) const
```

AST · строки 25–45

```
27 Объявляет — TSharedPtr<FJsonObject> Metadata = MakeShared<FJsonObject>();
29 Объявляет — static const FName ParentTag(TEXT("Parent"));
30 Вызывает SetMetadata(Metadata, InAsset, ParentTag, TEXTVIEW("Parent"))
32 Объявляет — static const FName HasSceneColorTag(TEXT("HasSceneColor"));
33 Вызывает SetMetadata(Metadata, InAsset, HasSceneColorTag, TEXTVIEW("Has Scene Color"))
35 Объявляет — static const FName HasPerInstanceRandomTag(TEXT("HasPerInstanceRandom"));
36 Вызывает SetMetadata(Metadata, InAsset, HasPerInstanceRandomTag, TEXTVIEW("Has Per Instance Random"))
38 Объявляет — static const FName HasPerInstanceCustomDataTag(TEXT("HasPerInstanceCustomData"));
39 Вызывает SetMetadata(Metadata, InAsset, HasPerInstanceCustomDataTag, TEXTVIEW("Has Per Instance Custom Data"))
41 Объявляет — static const FName HasVertexInterpolatorTag(TEXT("HasVertexInterpolator"));
42 Вызывает SetMetadata(Metadata, InAsset, HasVertexInterpolatorTag, TEXTVIEW("Has Vertex Interpolator"))
44 Возвращает Metadata
```

<a id="sym-321417"></a>

## UE::SemanticSearch::Private::FMaterialInstanceProcessor::FMaterialInstanceProcessor

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/AssetProcessors/MaterialInstanceAssetProcessor.h, строка 13 · prototype

```
UE::SemanticSearch::Private::FMaterialInstanceProcessor::FMaterialInstanceProcessor()
```

[Разбор связанной реализации](symbols-0322.md#sym-321413)

<a id="sym-321418"></a>

## UE::SemanticSearch::Private::FMaterialInstanceProcessor::GetProcessSubBucketName

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/AssetProcessors/MaterialInstanceAssetProcessor.h, строка 15 · function

```
FStringView UE::SemanticSearch::Private::FMaterialInstanceProcessor::GetProcessSubBucketName() const
```

Возвращает результат TEXTVIEW с аргументами "FMaterialInstanceProcessor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 15–18

```
17 Возвращает TEXTVIEW("FMaterialInstanceProcessor")
```

<a id="sym-321419"></a>

## UE::SemanticSearch::Private::FMaterialInstanceProcessor::GetSupportedClass

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/AssetProcessors/MaterialInstanceAssetProcessor.h, строка 21 · prototype

```
UClass & UE::SemanticSearch::Private::FMaterialInstanceProcessor::GetSupportedClass() const
```

[Разбор связанной реализации](symbols-0322.md#sym-321414)

Комментарий исходника

```
Thread safe
```

<a id="sym-321420"></a>

## UE::SemanticSearch::Private::FMaterialInstanceProcessor::SupportDerivedClasses

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/AssetProcessors/MaterialInstanceAssetProcessor.h, строка 22 · prototype

```
bool UE::SemanticSearch::Private::FMaterialInstanceProcessor::SupportDerivedClasses() const
```

[Разбор связанной реализации](symbols-0322.md#sym-321415)

<a id="sym-321421"></a>

## UE::SemanticSearch::Private::FMaterialInstanceProcessor::GetMetadata

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/AssetProcessors/MaterialInstanceAssetProcessor.h, строка 24 · prototype

```
TSharedPtr<FJsonObject> UE::SemanticSearch::Private::FMaterialInstanceProcessor::GetMetadata(const TSharedRef<const FAssetData> & InAsset) const
```

[Разбор связанной реализации](symbols-0322.md#sym-321416)

<a id="sym-321422"></a>

## UE::SemanticSearch::Private::FSkeletalMeshProcessor::FSkeletalMeshProcessor

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/AssetProcessors/SkeletalMeshAssetProcessor.cpp, строка 13 · prototype

```
UE::SemanticSearch::Private::FSkeletalMeshProcessor::FSkeletalMeshProcessor()
```

Явное объявление · строки 13–13

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-321423"></a>

## UE::SemanticSearch::Private::FSkeletalMeshProcessor::GetSupportedClass

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/AssetProcessors/SkeletalMeshAssetProcessor.cpp, строка 15 · function

```
UClass & UE::SemanticSearch::Private::FSkeletalMeshProcessor::GetSupportedClass() const
```

Границы Ctags · строки 15–18

```
17 Возвращает *USkeletalMesh::StaticClass()
```

<a id="sym-321424"></a>

## UE::SemanticSearch::Private::FSkeletalMeshProcessor::SupportDerivedClasses

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/AssetProcessors/SkeletalMeshAssetProcessor.cpp, строка 20 · function

```
bool UE::SemanticSearch::Private::FSkeletalMeshProcessor::SupportDerivedClasses() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 20–23

```
22 Возвращает false
```

<a id="sym-321425"></a>

## UE::SemanticSearch::Private::FSkeletalMeshProcessor::GetMetadata

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/AssetProcessors/SkeletalMeshAssetProcessor.cpp, строка 25 · function

```
TSharedPtr<FJsonObject> UE::SemanticSearch::Private::FSkeletalMeshProcessor::GetMetadata(const TSharedRef<const FAssetData> & InAsset) const
```

AST · строки 25–57

```
27 Объявляет — TSharedPtr<FJsonObject> Metadata = MakeShared<FJsonObject>();
29 Объявляет — static const FName BonesTag(TEXT("Bones"));
30 Вызывает SetMetadata(Metadata, InAsset, BonesTag, TEXTVIEW("Bones"))
32 Объявляет — static const FName MorphTargetsTag(TEXT("MorphTargets"));
33 Вызывает SetMetadata(Metadata, InAsset, MorphTargetsTag, TEXTVIEW("Morph Targets"))
35 Объявляет — static const FName NaniteEnabledTag(TEXT("NaniteEnabled"));
36 Вызывает SetMetadata(Metadata, InAsset, NaniteEnabledTag, TEXTVIEW("Nanite Enabled"))
38 Объявляет — static const FName NaniteTrianglesTag(TEXT("NaniteTriangles"));
39 Вызывает SetMetadata(Metadata, InAsset, NaniteTrianglesTag, TEXTVIEW("Nanite Triangles"))
41 Объявляет — static const FName NaniteVerticesTag(TEXT("NaniteVertices"));
42 Вызывает SetMetadata(Metadata, InAsset, NaniteVerticesTag, TEXTVIEW("Nanite Vertices"))
44 Объявляет — static const FName TrianglesTag(TEXT("Triangles"));
45 Вызывает SetMetadata(Metadata, InAsset, TrianglesTag, TEXTVIEW("Triangles"))
47 Объявляет — static const FName VerticesTag(TEXT("Vertices"));
48 Вызывает SetMetadata(Metadata, InAsset, VerticesTag, TEXTVIEW("Vertices"))
50 Объявляет — static const FName PhysicsAssetTag(TEXT("PhysicsAsset"));
51 Вызывает SetMetadata(Metadata, InAsset, PhysicsAssetTag, TEXTVIEW("Physics Asset"))
53 Объявляет — static const FName SkeletonTag(TEXT("Skeleton"));
54 Вызывает SetMetadata(Metadata, InAsset, SkeletonTag, TEXTVIEW("Skeleton"))
56 Возвращает Metadata
```

<a id="sym-321426"></a>

## UE::SemanticSearch::Private::FSkeletalMeshProcessor::FSkeletalMeshProcessor

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/AssetProcessors/SkeletalMeshAssetProcessor.h, строка 13 · prototype

```
UE::SemanticSearch::Private::FSkeletalMeshProcessor::FSkeletalMeshProcessor()
```

[Разбор связанной реализации](symbols-0322.md#sym-321422)

<a id="sym-321427"></a>

## UE::SemanticSearch::Private::FSkeletalMeshProcessor::GetProcessSubBucketName

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/AssetProcessors/SkeletalMeshAssetProcessor.h, строка 15 · function

```
FStringView UE::SemanticSearch::Private::FSkeletalMeshProcessor::GetProcessSubBucketName() const
```

Возвращает результат TEXTVIEW с аргументами "FSkeletalMeshProcessor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 15–18

```
17 Возвращает TEXTVIEW("FSkeletalMeshProcessor")
```

<a id="sym-321428"></a>

## UE::SemanticSearch::Private::FSkeletalMeshProcessor::GetSupportedClass

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/AssetProcessors/SkeletalMeshAssetProcessor.h, строка 21 · prototype

```
UClass & UE::SemanticSearch::Private::FSkeletalMeshProcessor::GetSupportedClass() const
```

[Разбор связанной реализации](symbols-0322.md#sym-321423)

Комментарий исходника

```
Thread safe
```

<a id="sym-321429"></a>

## UE::SemanticSearch::Private::FSkeletalMeshProcessor::SupportDerivedClasses

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/AssetProcessors/SkeletalMeshAssetProcessor.h, строка 22 · prototype

```
bool UE::SemanticSearch::Private::FSkeletalMeshProcessor::SupportDerivedClasses() const
```

[Разбор связанной реализации](symbols-0322.md#sym-321424)

<a id="sym-321430"></a>

## UE::SemanticSearch::Private::FSkeletalMeshProcessor::GetMetadata

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/AssetProcessors/SkeletalMeshAssetProcessor.h, строка 24 · prototype

```
TSharedPtr<FJsonObject> UE::SemanticSearch::Private::FSkeletalMeshProcessor::GetMetadata(const TSharedRef<const FAssetData> & InAsset) const
```

[Разбор связанной реализации](symbols-0322.md#sym-321425)

<a id="sym-321431"></a>

## UE::SemanticSearch::Private::FStaticMeshProcessor::GetSupportedClass

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/AssetProcessors/StaticMeshAssetProcessor.cpp, строка 15 · function

```
UClass & UE::SemanticSearch::Private::FStaticMeshProcessor::GetSupportedClass() const
```

Границы Ctags · строки 15–18

```
17 Возвращает *UStaticMesh::StaticClass()
```

<a id="sym-321432"></a>

## UE::SemanticSearch::Private::FStaticMeshProcessor::SupportDerivedClasses

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/AssetProcessors/StaticMeshAssetProcessor.cpp, строка 20 · function

```
bool UE::SemanticSearch::Private::FStaticMeshProcessor::SupportDerivedClasses() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 20–23

```
22 Возвращает false
```

<a id="sym-321433"></a>

## UE::SemanticSearch::Private::FStaticMeshProcessor::GetMetadata

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/AssetProcessors/StaticMeshAssetProcessor.cpp, строка 25 · function

```
TSharedPtr<FJsonObject> UE::SemanticSearch::Private::FStaticMeshProcessor::GetMetadata(const TSharedRef<const FAssetData> & InAsset) const
```

AST · строки 25–54

```
27 Объявляет — TSharedPtr<FJsonObject> Metadata = MakeShared<FJsonObject>();
29 Объявляет — static const FName CollisionComplexityTag(TEXT("CollisionComplexity"));
30 Вызывает SetMetadataWithDisplayString(Metadata, InAsset, CollisionComplexityTag, TEXTVIEW("Collision Complexity"), MetaDataValueStringToDisplayString)
32 Объявляет — static const FName CollisionPrimsTag(TEXT("CollisionPrims"));
33 Вызывает SetMetadata(Metadata, InAsset, CollisionPrimsTag, TEXTVIEW("Collision Primitives"))
35 Объявляет — static const FName DefaultCollisionTag(TEXT("DefaultCollision"));
36 Вызывает SetMetadata(Metadata, InAsset, DefaultCollisionTag, TEXTVIEW("Default Collision"))
38 Объявляет — static const FName NaniteEnabledTag(TEXT("NaniteEnabled"));
39 Вызывает SetMetadata(Metadata, InAsset, NaniteEnabledTag, TEXTVIEW("Nanite Enabled"))
41 Объявляет — static const FName NaniteTrianglesTag(TEXT("NaniteTriangles"));
42 Вызывает SetMetadata(Metadata, InAsset, NaniteTrianglesTag, TEXTVIEW("Nanite Triangles"))
44 Объявляет — static const FName NaniteVerticesTag(TEXT("NaniteVertices"));
45 Вызывает SetMetadata(Metadata, InAsset, NaniteVerticesTag, TEXTVIEW("Nanite Vertices"))
47 Объявляет — static const FName TrianglesTag(TEXT("Triangles"));
48 Вызывает SetMetadata(Metadata, InAsset, TrianglesTag, TEXTVIEW("Triangles"))
50 Объявляет — static const FName VerticesTag(TEXT("Vertices"));
51 Вызывает SetMetadata(Metadata, InAsset, VerticesTag, TEXTVIEW("Vertices"))
53 Возвращает Metadata
```

<a id="sym-321434"></a>

## UE::SemanticSearch::Private::FStaticMeshProcessor::FStaticMeshProcessor

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/AssetProcessors/StaticMeshAssetProcessor.cpp, строка 56 · function

```
UE::SemanticSearch::Private::FStaticMeshProcessor::FStaticMeshProcessor()
```

AST · строки 56–59

```
58 Вызывает PopulateFromEnum(MetaDataValueStringToDisplayString, StaticEnum<ECollisionTraceFlag>())
```

<a id="sym-321435"></a>

## UE::SemanticSearch::Private::FStaticMeshProcessor::FStaticMeshProcessor

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/AssetProcessors/StaticMeshAssetProcessor.h, строка 14 · prototype

```
UE::SemanticSearch::Private::FStaticMeshProcessor::FStaticMeshProcessor()
```

[Разбор связанной реализации](symbols-0322.md#sym-321434)

Комментарий исходника

```
Must be created on the game thread
```

<a id="sym-321436"></a>

## UE::SemanticSearch::Private::FStaticMeshProcessor::GetProcessSubBucketName

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/AssetProcessors/StaticMeshAssetProcessor.h, строка 16 · function

```
FStringView UE::SemanticSearch::Private::FStaticMeshProcessor::GetProcessSubBucketName() const
```

Возвращает результат TEXTVIEW с аргументами "FStaticMeshProcessor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 16–19

```
18 Возвращает TEXTVIEW("FStaticMeshProcessor")
```

<a id="sym-321437"></a>

## UE::SemanticSearch::Private::FStaticMeshProcessor::GetSupportedClass

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/AssetProcessors/StaticMeshAssetProcessor.h, строка 22 · prototype

```
UClass & UE::SemanticSearch::Private::FStaticMeshProcessor::GetSupportedClass() const
```

[Разбор связанной реализации](symbols-0322.md#sym-321431)

Комментарий исходника

```
Thread safe
```

<a id="sym-321438"></a>

## UE::SemanticSearch::Private::FStaticMeshProcessor::SupportDerivedClasses

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/AssetProcessors/StaticMeshAssetProcessor.h, строка 23 · prototype

```
bool UE::SemanticSearch::Private::FStaticMeshProcessor::SupportDerivedClasses() const
```

[Разбор связанной реализации](symbols-0322.md#sym-321432)

<a id="sym-321439"></a>

## UE::SemanticSearch::Private::FStaticMeshProcessor::GetMetadata

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/AssetProcessors/StaticMeshAssetProcessor.h, строка 25 · prototype

```
TSharedPtr<FJsonObject> UE::SemanticSearch::Private::FStaticMeshProcessor::GetMetadata(const TSharedRef<const FAssetData> & InAsset) const
```

[Разбор связанной реализации](symbols-0322.md#sym-321433)

<a id="sym-321440"></a>

## UE::SemanticSearch::Private::FTextureProcessor::GetSupportedClass

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/AssetProcessors/TextureAssetProcessor.cpp, строка 15 · function

```
UClass & UE::SemanticSearch::Private::FTextureProcessor::GetSupportedClass() const
```

Границы Ctags · строки 15–18

```
17 Возвращает *UTexture::StaticClass()
```

<a id="sym-321441"></a>

## UE::SemanticSearch::Private::FTextureProcessor::SupportDerivedClasses

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/AssetProcessors/TextureAssetProcessor.cpp, строка 20 · function

```
bool UE::SemanticSearch::Private::FTextureProcessor::SupportDerivedClasses() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 20–23

```
22 Возвращает true
```

<a id="sym-321442"></a>

## UE::SemanticSearch::Private::FTextureProcessor::GetMetadata

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/AssetProcessors/TextureAssetProcessor.cpp, строка 25 · function

```
TSharedPtr<FJsonObject> UE::SemanticSearch::Private::FTextureProcessor::GetMetadata(const TSharedRef<const FAssetData> & InAsset) const
```

AST · строки 25–65

```
27 Объявляет — TSharedPtr<FJsonObject> Metadata = MakeShared<FJsonObject>();
29 Объявляет — static const FName DimensionsTag(TEXT("Dimensions"));
30 Вызывает SetMetadata(Metadata, InAsset, DimensionsTag, TEXTVIEW("Dimensions"))
32 Объявляет — static const FName MaxTextureSizeTag(TEXT("MaxTextureSize"));
34 Объявляет — FString Value;
35 Если (InAsset->GetTagValue(MaxTextureSizeTag, Value) && Value != TEXTVIEW("0"))
37   Вызывает Metadata->SetStringField(FString(TEXTVIEW("MaxTextureSize")), MoveTemp(Value))
41 Объявляет — static const FName WrappingX(TEXT("AddressX"));
42 Вызывает SetMetadataWithDisplayString(Metadata, InAsset, WrappingX, TEXTVIEW("X-axis Tiling Method"), MetaDataValueStringToDisplayString)
44 Объявляет — static const FName WrappingY(TEXT("AddressY"));
45 Вызывает SetMetadataWithDisplayString(Metadata, InAsset, WrappingY, TEXTVIEW("Y-axis Tiling Method"), MetaDataValueStringToDisplayString)
48 Объявляет — static const FName WrappingZ(TEXT("AddressZ"));
49 Вызывает SetMetadataWithDisplayString(Metadata, InAsset, WrappingZ, TEXTVIEW("Z-axis Tiling Method"), MetaDataValueStringToDisplayString)
52 Объявляет — static const FName WrappingMode(TEXT("AddressMode"));
53 Вызывает SetMetadataWithDisplayString(Metadata, InAsset, WrappingMode, TEXTVIEW("Tiling Method"), MetaDataValueStringToDisplayString)
55 Объявляет — static const FName CompressionSettings(TEXT("CompressionSettings"));
56 Вызывает SetMetadataWithDisplayString(Metadata, InAsset, CompressionSettings, TEXTVIEW("Compression Settings"), MetaDataValueStringToDisplayString)
58 Объявляет — static const FName SRGBTag(TEXT("SRGB"));
59 Вызывает SetMetadata(Metadata, InAsset, SRGBTag, TEXTVIEW("sRGB"))
61 Объявляет — static const FName VirtualTextureStreamingTag(TEXT("VirtualTextureStreaming"));
62 Вызывает SetMetadata(Metadata, InAsset, VirtualTextureStreamingTag, TEXTVIEW("Virtual Texture Streaming"))
64 Возвращает Metadata
```

<a id="sym-321443"></a>

## UE::SemanticSearch::Private::FTextureProcessor::FTextureProcessor

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/AssetProcessors/TextureAssetProcessor.cpp, строка 67 · function

```
UE::SemanticSearch::Private::FTextureProcessor::FTextureProcessor()
```

AST · строки 67–71

```
69 Вызывает PopulateFromEnum(MetaDataValueStringToDisplayString, StaticEnum<TextureAddress>())
70 Вызывает PopulateFromEnum(MetaDataValueStringToDisplayString, StaticEnum<TextureCompressionSettings>())
```

<a id="sym-321444"></a>

## UE::SemanticSearch::Private::FTextureProcessor::FTextureProcessor

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/AssetProcessors/TextureAssetProcessor.h, строка 14 · prototype

```
UE::SemanticSearch::Private::FTextureProcessor::FTextureProcessor()
```

[Разбор связанной реализации](symbols-0322.md#sym-321443)

Комментарий исходника

```
Must be created on the game thread
```

<a id="sym-321445"></a>

## UE::SemanticSearch::Private::FTextureProcessor::GetProcessSubBucketName

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/AssetProcessors/TextureAssetProcessor.h, строка 16 · function

```
FStringView UE::SemanticSearch::Private::FTextureProcessor::GetProcessSubBucketName() const
```

Возвращает результат TEXTVIEW с аргументами "FTextureProcessor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 16–19

```
18 Возвращает TEXTVIEW("FTextureProcessor")
```

<a id="sym-321446"></a>

## UE::SemanticSearch::Private::FTextureProcessor::GetSupportedClass

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/AssetProcessors/TextureAssetProcessor.h, строка 22 · prototype

```
UClass & UE::SemanticSearch::Private::FTextureProcessor::GetSupportedClass() const
```

[Разбор связанной реализации](symbols-0322.md#sym-321440)

Комментарий исходника

```
Thread safe
```

<a id="sym-321447"></a>

## UE::SemanticSearch::Private::FTextureProcessor::SupportDerivedClasses

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/AssetProcessors/TextureAssetProcessor.h, строка 23 · prototype

```
bool UE::SemanticSearch::Private::FTextureProcessor::SupportDerivedClasses() const
```

[Разбор связанной реализации](symbols-0322.md#sym-321441)

<a id="sym-321448"></a>

## UE::SemanticSearch::Private::FTextureProcessor::GetMetadata

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/AssetProcessors/TextureAssetProcessor.h, строка 25 · prototype

```
TSharedPtr<FJsonObject> UE::SemanticSearch::Private::FTextureProcessor::GetMetadata(const TSharedRef<const FAssetData> & InAsset) const
```

[Разбор связанной реализации](symbols-0322.md#sym-321442)

<a id="sym-321449"></a>

## UE::SemanticSearch::Private::FOpenAIConfig::GetHash

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/EmbeddingProviders/OpenAIEmbeddingProvider.cpp, строка 50 · function

```
uint32 UE::SemanticSearch::Private::FOpenAIConfig::GetHash() const
```

AST · строки 50–57

```
52 Объявляет — uint32 Hash = FCrc::StrCrc32(*EmbeddingModel);
53 Записывает в Hash значение HashCombine(Hash, static_cast<uint32>(EmbeddingDimension))
55 Записывает в Hash значение HashCombine(Hash, FCrc::StrCrc32(TEXT("openai")))
56 Возвращает Hash
```

<a id="sym-321450"></a>

## UE::SemanticSearch::Private::JoinUrl

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/EmbeddingProviders/OpenAIEmbeddingProvider.cpp, строка 60 · function

```
FString UE::SemanticSearch::Private::JoinUrl(const FString & BaseUrl,const TCHAR * Path)
```

AST · строки 60–68

```
62 Объявляет — FString Trimmed = BaseUrl;
63 Цикл с условием — while (Trimmed.EndsWith(TEXT("/")))
65   Вызывает Trimmed.LeftChopInline(1, EAllowShrinking::No)
67 Возвращает Trimmed + Path
```

<a id="sym-321451"></a>

## UE::SemanticSearch::Private::ReadConfigFromSettings

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/EmbeddingProviders/OpenAIEmbeddingProvider.cpp, строка 70 · function

```
FOpenAIConfig UE::SemanticSearch::Private::ReadConfigFromSettings()
```

AST · строки 70–84

```
72 Объявляет — FOpenAIConfig OutConfig;
73 Если (const USemanticSearchSettings* Settings = USemanticSearchSettings::Get())
75   Записывает в OutConfig.CaptioningBaseUrl значение Settings->CaptioningBaseUrl
76   Записывает в OutConfig.CaptioningApiKey значение Settings->CaptioningApiKey
77   Записывает в OutConfig.CaptioningModel значение Settings->CaptioningModel
78   Записывает в OutConfig.EmbeddingBaseUrl значение Settings->EmbeddingBaseUrl
79   Записывает в OutConfig.EmbeddingApiKey значение Settings->EmbeddingApiKey
80   Записывает в OutConfig.EmbeddingModel значение Settings->EmbeddingModel
81   Записывает в OutConfig.EmbeddingDimension значение Settings->EmbeddingDimension
83 Возвращает OutConfig
```

<a id="sym-321452"></a>

## UE::SemanticSearch::Private::FOpenAIEmbeddingProvider::FOpenAIEmbeddingProvider

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/EmbeddingProviders/OpenAIEmbeddingProvider.cpp, строка 86 · function

```
UE::SemanticSearch::Private::FOpenAIEmbeddingProvider::FOpenAIEmbeddingProvider()
```

AST · строки 86–99

```
87 Инициализирует — : HttpClient(FSemanticHttpClient::CreateFromSettings())
89 Записывает в Config значение ReadConfigFromSettings()
90 Объявляет — const bool bMissingCaptionKey = Config.CaptioningApiKey.IsEmpty();
91 Объявляет — const bool bMissingEmbeddingKey = Config.EmbeddingApiKey.IsEmpty();
92 Вызывает UE_LOGF(LogSemanticSearch, Log, "OpenAIEmbeddingProvider created (CaptionModel: %ls @ %ls, EmbedModel: %ls @ %ls, Dim: %d%ls%ls)", *Config.CaptioningModel, *Config.CaptioningBaseUrl, *Config.EmbeddingModel, *Config.EmbeddingBaseUrl, Config.EmbeddingDimension, bMissingCaptionKey ? TEXT(", CAPTION API KEY MISSING") : TEXT(""), bMissingEmbeddingKey ? TEXT(", EMBED API KEY MISSING") : TEXT(""))
```

<a id="sym-321453"></a>

## UE::SemanticSearch::Private::FOpenAIEmbeddingProvider::GetEmbeddingDimension

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/EmbeddingProviders/OpenAIEmbeddingProvider.cpp, строка 101 · function

```
int32 UE::SemanticSearch::Private::FOpenAIEmbeddingProvider::GetEmbeddingDimension() const
```

AST · строки 101–104

```
103 Возвращает Config.EmbeddingDimension
```

<a id="sym-321454"></a>

## UE::SemanticSearch::Private::FOpenAIEmbeddingProvider::GetConfigHash

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/EmbeddingProviders/OpenAIEmbeddingProvider.cpp, строка 106 · function

```
uint32 UE::SemanticSearch::Private::FOpenAIEmbeddingProvider::GetConfigHash() const
```

Возвращает результат Config.GetHash без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 106–109

```
108 Возвращает Config.GetHash()
```

<a id="sym-321455"></a>

## UE::SemanticSearch::Private::MakeTextPart

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/EmbeddingProviders/OpenAIEmbeddingProvider.cpp, строка 112 · function

```
TSharedRef<FJsonObject> UE::SemanticSearch::Private::MakeTextPart(const FString & Text)
```

AST · строки 112–118

```
114 Объявляет — TSharedRef<FJsonObject> Part = MakeShared<FJsonObject>();
115 Вызывает Part->SetStringField(TEXT("type"), TEXT("text"))
116 Вызывает Part->SetStringField(TEXT("text"), Text)
117 Возвращает Part
```

<a id="sym-321456"></a>

## UE::SemanticSearch::Private::MakeImageUrlPart

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/EmbeddingProviders/OpenAIEmbeddingProvider.cpp, строка 121 · function

```
TSharedRef<FJsonObject> UE::SemanticSearch::Private::MakeImageUrlPart(const FAssetMedia & Media)
```

AST · строки 121–134

```
123 Объявляет — const FString Base64 = FBase64::Encode(Media.Data);
124 Объявляет — const FString DataUrl = FString::Printf(TEXT("data:%s;base64,%s"), *Media.MimeType, *Base64);
126 Объявляет — TSharedRef<FJsonObject> ImageUrlObj = MakeShared<FJsonObject>();
127 Вызывает ImageUrlObj->SetStringField(TEXT("url"), DataUrl)
128 Вызывает ImageUrlObj->SetStringField(TEXT("detail"), TEXT("auto"))
130 Объявляет — TSharedRef<FJsonObject> Part = MakeShared<FJsonObject>();
131 Вызывает Part->SetStringField(TEXT("type"), TEXT("image_url"))
132 Вызывает Part->SetObjectField(TEXT("image_url"), ImageUrlObj)
133 Возвращает Part
```

<a id="sym-321457"></a>

## UE::SemanticSearch::Private::MakeTagAndCaptionResponseFormat

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/EmbeddingProviders/OpenAIEmbeddingProvider.cpp, строка 137 · function

```
TSharedRef<FJsonObject> UE::SemanticSearch::Private::MakeTagAndCaptionResponseFormat()
```

AST · строки 137–172

```
139 Объявляет — TSharedRef<FJsonObject> TagsItems = MakeShared<FJsonObject>();
140 Вызывает TagsItems->SetStringField(TEXT("type"), TEXT("string"))
142 Объявляет — TSharedRef<FJsonObject> TagsProp = MakeShared<FJsonObject>();
143 Вызывает TagsProp->SetStringField(TEXT("type"), TEXT("array"))
144 Вызывает TagsProp->SetObjectField(TEXT("items"), TagsItems)
146 Объявляет — TSharedRef<FJsonObject> CaptionProp = MakeShared<FJsonObject>();
147 Вызывает CaptionProp->SetStringField(TEXT("type"), TEXT("string"))
149 Объявляет — TSharedRef<FJsonObject> Properties = MakeShared<FJsonObject>();
150 Вызывает Properties->SetObjectField(TEXT("tags"), TagsProp)
151 Вызывает Properties->SetObjectField(TEXT("caption"), CaptionProp)
153 Объявляет — TArray<TSharedPtr<FJsonValue>> Required;
154 Вызывает Required.Add(MakeShared<FJsonValueString>(TEXT("tags")))
155 Вызывает Required.Add(MakeShared<FJsonValueString>(TEXT("caption")))
157 Объявляет — TSharedRef<FJsonObject> Schema = MakeShared<FJsonObject>();
158 Вызывает Schema->SetStringField(TEXT("type"), TEXT("object"))
159 Вызывает Schema->SetObjectField(TEXT("properties"), Properties)
160 Вызывает Schema->SetArrayField(TEXT("required"), Required)
161 Вызывает Schema->SetBoolField(TEXT("additionalProperties"), false)
163 Объявляет — TSharedRef<FJsonObject> JsonSchema = MakeShared<FJsonObject>();
164 Вызывает JsonSchema->SetStringField(TEXT("name"), TEXT("TagAndCaptionOutput"))
165 Вызывает JsonSchema->SetBoolField(TEXT("strict"), true)
166 Вызывает JsonSchema->SetObjectField(TEXT("schema"), Schema)
168 Объявляет — TSharedRef<FJsonObject> ResponseFormat = MakeShared<FJsonObject>();
169 Вызывает ResponseFormat->SetStringField(TEXT("type"), TEXT("json_schema"))
170 Вызывает ResponseFormat->SetObjectField(TEXT("json_schema"), JsonSchema)
171 Возвращает ResponseFormat
```

<a id="sym-321458"></a>

## UE::SemanticSearch::Private::FOpenAIEmbeddingProvider::GenerateCaptionAsync

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/EmbeddingProviders/OpenAIEmbeddingProvider.cpp, строка 174 · function

```
void UE::SemanticSearch::Private::FOpenAIEmbeddingProvider::GenerateCaptionAsync(FCaptionRequest && Request,FOnCaptionComplete && InOnComplete,DerivedData::FRequestOwner * RequestOwner)
```

AST · строки 174–335

```
181 Объявляет — TArray<TSharedPtr<FJsonValue>> UserContent;
183 Перебор — for (const FAssetMedia& Media : Request.AssetMedia)
185   Если (Media.Data.Num() == 0)
187     Переходит к следующей итерации — continue;
190   Если (Media.MimeType.StartsWith(TEXT("image/")))
192     Вызывает UserContent.Add(MakeShared<FJsonValueObject>(MakeImageUrlPart(Media)))
194   Иначе
194     Если (Media.MimeType.StartsWith(TEXT("text/")) || Media.MimeType == TEXT("application/json"))
196       Объявляет — const FUTF8ToTCHAR Converter(reinterpret_cast<const ANSICHAR*>(Media.Data.GetData()), Media.Data.Num());
197       Объявляет — const FString Text(Converter.Length(), Converter.Get());
198       Вызывает UserContent.Add(MakeShared<FJsonValueObject>(MakeTextPart(Text)))
200     Иначе
202       Вызывает UE_LOGF(LogSemanticSearch, Verbose, "Skipping unsupported media type: %ls", *Media.MimeType)
208 Объявляет — TSharedPtr<FJsonObject> MetadataJson = Request.Metadata.IsValid() ? MakeShared<FJsonObject>(*Request.Metadata) : MakeShared<FJsonObject>();
212 Если (!Request.AssetPath.IsEmpty())
214   Вызывает MetadataJson->SetStringField(TEXT("asset_path"), Request.AssetPath)
216 Если (!Request.AssetType.IsEmpty())
218   Вызывает MetadataJson->SetStringField(TEXT("asset_class"), Request.AssetType)
221 Если (MetadataJson->Values.Num() > 0)
223   Объявляет — FString MetaStr;
224   Объявляет — TSharedRef<TJsonWriter<TCHAR, TCondensedJsonPrintPolicy<TCHAR>>> MetaWriter = TJsonWriterFactory<TCHAR, TCondensedJsonPrintPolicy<TCHAR>>::Create(&MetaStr);
226   Вызывает FJsonSerializer::Serialize(MetadataJson.ToSharedRef(), MetaWriter)
227   Вызывает UserContent.Add(MakeShared<FJsonValueObject>( MakeTextPart(FString::Printf(TEXT("Asset metadata: %s"), *MetaStr))))
233 Объявляет — TSharedRef<FJsonObject> SystemMessage = MakeShared<FJsonObject>();
234 Вызывает SystemMessage->SetStringField(TEXT("role"), TEXT("system"))
235 Вызывает SystemMessage->SetStringField(TEXT("content"), GUEAssetTagAndCaptionSystemPrompt)
237 Объявляет — TSharedRef<FJsonObject> UserMessage = MakeShared<FJsonObject>();
238 Вызывает UserMessage->SetStringField(TEXT("role"), TEXT("user"))
239 Вызывает UserMessage->SetArrayField(TEXT("content"), UserContent)
241 Объявляет — TArray<TSharedPtr<FJsonValue>> Messages;
242 Вызывает Messages.Add(MakeShared<FJsonValueObject>(SystemMessage))
243 Вызывает Messages.Add(MakeShared<FJsonValueObject>(UserMessage))
245 Объявляет — TSharedRef<FJsonObject> Payload = MakeShared<FJsonObject>();
246 Вызывает Payload->SetStringField(TEXT("model"), Config.CaptioningModel)
247 Вызывает Payload->SetArrayField(TEXT("messages"), Messages)
248 Вызывает Payload->SetObjectField(TEXT("response_format"), MakeTagAndCaptionResponseFormat())
250 Объявляет — FString PayloadStr;
251 Объявляет — TSharedRef<TJsonWriter<TCHAR, TCondensedJsonPrintPolicy<TCHAR>>> Writer = TJsonWriterFactory<TCHAR, TCondensedJsonPrintPolicy<TCHAR>>::Create(&PayloadStr);
253 Вызывает FJsonSerializer::Serialize(Payload, Writer)
255 Объявляет — TSharedRef<IHttpRequest, ESPMode::ThreadSafe> Http = HttpClient.CreateRetryRequest();
256 Вызывает ConfigureJsonPostRequest(Http, JoinUrl(Config.CaptioningBaseUrl, TEXT("/chat/completions")))
257 Вызывает Http->SetHeader(TEXT("Content-Type"), TEXT("application/json"))
258 Вызывает Http->SetHeader(TEXT("Authorization"), FString::Printf(TEXT("Bearer %s"), *Config.CaptioningApiKey))
259 Вызывает Http->SetContentAsString(PayloadStr)
261 Вызывает DispatchHttpJsonRequest<FCaptionResponse>(Http, HttpClient.GetCaptionQueue(), RequestOwner, MoveTemp(InOnComplete), [](const TSharedRef<FJsonObject>& Json, FCaptionResponse& Response) { const TArray<TSharedPtr<FJsonValue>>* ChoicesArray = nullptr; if (!Json->TryGetArrayField(TEXT("choices"), ChoicesArray) || ChoicesArray->Num() == 0) { Response.ErrorMessage = TEXT("Missing 'choices' in response"); return; } const TSharedPtr<FJsonObject> ChoiceObj = (*ChoicesArray)[0]->AsObject(); if (!ChoiceObj.IsValid()) { Response.ErrorMessage = TEXT("Invalid choice object in response"); return; } // Surface refusal/truncation/safety failures so the caller can mark the asset failed // rather than silently indexing a half-formed response. FString FinishReason; if (ChoiceObj->TryGetStringField(TEXT("finish_reason"), FinishReason) && FinishReason != TEXT("stop")) { Response.ErrorMessage = FString::Printf(TEXT("Non-stop finish_reason: %s"), *FinishReason); return; } const TSharedPtr<FJsonObject>* MessageObj = nullptr; if (!ChoiceObj->TryGetObjectField(TEXT("message"), MessageObj)) { Response.ErrorMessage = TEXT("Missing 'message' in choice"); return; } FString MessageContent; if (!(*MessageObj)->TryGetStringField(TEXT("content"), MessageContent) || MessageContent.IsEmpty()) { // Some servers signal refusals here. FString Refusal; if ((*MessageObj)->TryGetStringField(TEXT("refusal"), Refusal) && !Refusal.IsEmpty()) { Response.ErrorMessage = FString::Printf(TEXT("Model refused: %s"), *Refusal); } else { Response.ErrorMessage = TEXT("Empty 'content' in message"); } return; } // content is a JSON string conforming to the schema we requested. Parse it. TSharedPtr<FJsonObject> StructuredJson; TSharedRef<TJsonReader<>> Reader = TJsonReaderFactory<>::Create(MessageContent); if (!FJsonSerializer::Deserialize(Reader, StructuredJson) || !StructuredJson.IsValid()) { Response.ErrorMessage = FString::Printf(TEXT("Failed to parse structured content: %s"), *MessageContent.Left(200)); return; } StructuredJson->TryGetStringField(TEXT("caption"), Response.Caption); const TArray<TSharedPtr<FJsonValue>>* TagsArray = nullptr; if (StructuredJson->TryGetArrayField(TEXT("tags"), TagsArray)) { for (const TSharedPtr<FJsonValue>& Val : *TagsArray) { FString Tag; if (Val->TryGetString(Tag)) { Response.Keywords.Add(MoveTemp(Tag)); } } } })
```

<a id="sym-321459"></a>

## UE::SemanticSearch::Private::FOpenAIEmbeddingProvider::GenerateCaptionAsync::__anon2241d7120102

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/EmbeddingProviders/OpenAIEmbeddingProvider.cpp, строка 263 · function

```
UE::SemanticSearch::Private::FOpenAIEmbeddingProvider::GenerateCaptionAsync::__anon2241d7120102(const TSharedRef<FJsonObject>& Json, FCaptionResponse& Response)
```

Лямбда AST · строки 263–334

```
262 Захват лямбды — []
264 Объявляет — const TArray<TSharedPtr<FJsonValue>>* ChoicesArray = nullptr;
265 Если (!Json->TryGetArrayField(TEXT("choices"), ChoicesArray) || ChoicesArray->Num() == 0)
267   Записывает в Response.ErrorMessage значение TEXT("Missing 'choices' in response")
268   Завершает вызов без значения
270 Объявляет — const TSharedPtr<FJsonObject> ChoiceObj = (*ChoicesArray)[0]->AsObject();
271 Если (!ChoiceObj.IsValid())
273   Записывает в Response.ErrorMessage значение TEXT("Invalid choice object in response")
274   Завершает вызов без значения
279 Объявляет — FString FinishReason;
280 Если (ChoiceObj->TryGetStringField(TEXT("finish_reason"), FinishReason) && FinishReason != TEXT("stop"))
283   Записывает в Response.ErrorMessage значение FString::Printf(TEXT("Non-stop finish_reason: %s"), *FinishReason)
284   Завершает вызов без значения
287 Объявляет — const TSharedPtr<FJsonObject>* MessageObj = nullptr;
288 Если (!ChoiceObj->TryGetObjectField(TEXT("message"), MessageObj))
290   Записывает в Response.ErrorMessage значение TEXT("Missing 'message' in choice")
291   Завершает вызов без значения
294 Объявляет — FString MessageContent;
295 Если (!(*MessageObj)->TryGetStringField(TEXT("content"), MessageContent) || MessageContent.IsEmpty())
298   Объявляет — FString Refusal;
299   Если ((*MessageObj)->TryGetStringField(TEXT("refusal"), Refusal) && !Refusal.IsEmpty())
301     Записывает в Response.ErrorMessage значение FString::Printf(TEXT("Model refused: %s"), *Refusal)
303   Иначе
305     Записывает в Response.ErrorMessage значение TEXT("Empty 'content' in message")
307   Завершает вызов без значения
311 Объявляет — TSharedPtr<FJsonObject> StructuredJson;
312 Объявляет — TSharedRef<TJsonReader<>> Reader = TJsonReaderFactory<>::Create(MessageContent);
313 Если (!FJsonSerializer::Deserialize(Reader, StructuredJson) || !StructuredJson.IsValid())
315   Записывает в Response.ErrorMessage значение FString::Printf(TEXT("Failed to parse structured content: %s"), *MessageContent.Left(200))
317   Завершает вызов без значения
320 Вызывает StructuredJson->TryGetStringField(TEXT("caption"), Response.Caption)
322 Объявляет — const TArray<TSharedPtr<FJsonValue>>* TagsArray = nullptr;
323 Если (StructuredJson->TryGetArrayField(TEXT("tags"), TagsArray))
325   Перебор — for (const TSharedPtr<FJsonValue>& Val : *TagsArray)
327     Объявляет — FString Tag;
328     Если (Val->TryGetString(Tag))
330       Вызывает Response.Keywords.Add(MoveTemp(Tag))
```

<a id="sym-321460"></a>

## UE::SemanticSearch::Private::FOpenAIEmbeddingProvider::GenerateEmbeddingAsync

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/EmbeddingProviders/OpenAIEmbeddingProvider.cpp, строка 337 · function

```
void UE::SemanticSearch::Private::FOpenAIEmbeddingProvider::GenerateEmbeddingAsync(const FStringView Text,FOnEmbeddingComplete && InOnComplete,DerivedData::FRequestOwner * RequestOwner)
```

AST · строки 337–398

```
342 Объявляет — TSharedRef<FJsonObject> Payload = MakeShared<FJsonObject>();
343 Вызывает Payload->SetStringField(TEXT("model"), Config.EmbeddingModel)
344 Вызывает Payload->SetStringField(TEXT("input"), FString(Text))
345 Вызывает Payload->SetNumberField(TEXT("dimensions"), Config.EmbeddingDimension)
347 Объявляет — FString PayloadStr;
348 Объявляет — TSharedRef<TJsonWriter<>> Writer = TJsonWriterFactory<>::Create(&PayloadStr);
349 Вызывает FJsonSerializer::Serialize(Payload, Writer)
351 Объявляет — TSharedRef<IHttpRequest, ESPMode::ThreadSafe> Http = HttpClient.CreateRetryRequest();
352 Вызывает ConfigureJsonPostRequest(Http, JoinUrl(Config.EmbeddingBaseUrl, TEXT("/embeddings")))
353 Вызывает Http->SetHeader(TEXT("Content-Type"), TEXT("application/json"))
354 Вызывает Http->SetHeader(TEXT("Authorization"), FString::Printf(TEXT("Bearer %s"), *Config.EmbeddingApiKey))
355 Вызывает Http->SetContentAsString(PayloadStr)
357 Вызывает DispatchHttpJsonRequest<FEmbeddingResponse>(Http, HttpClient.GetEmbedQueue(), RequestOwner, MoveTemp(InOnComplete), [](const TSharedRef<FJsonObject>& Json, FEmbeddingResponse& Response) { const TArray<TSharedPtr<FJsonValue>>* DataArray = nullptr; if (!Json->TryGetArrayField(TEXT("data"), DataArray) || DataArray->Num() == 0) { Response.ErrorMessage = TEXT("Missing 'data' in embeddings response"); return; } const TSharedPtr<FJsonObject> Item = (*DataArray)[0]->AsObject(); if (!Item.IsValid()) { Response.ErrorMessage = TEXT("Invalid embedding item"); return; } const TArray<TSharedPtr<FJsonValue>>* EmbArray = nullptr; if (!Item->TryGetArrayField(TEXT("embedding"), EmbArray)) { Response.ErrorMessage = TEXT("Missing 'embedding' in data[0]"); return; } Response.Embedding.Reserve(EmbArray->Num()); for (const TSharedPtr<FJsonValue>& Val : *EmbArray) { double Num; if (Val->TryGetNumber(Num)) { Response.Embedding.Add(static_cast<float>(Num)); } else { Response.Embedding.Empty(); Response.ErrorMessage = TEXT("Invalid value in embedding array"); return; } } Json->TryGetStringField(TEXT("model"), Response.ModelVersion); })
```

<a id="sym-321461"></a>

## UE::SemanticSearch::Private::FOpenAIEmbeddingProvider::GenerateEmbeddingAsync::__anon2241d7120202

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/EmbeddingProviders/OpenAIEmbeddingProvider.cpp, строка 359 · function

```
UE::SemanticSearch::Private::FOpenAIEmbeddingProvider::GenerateEmbeddingAsync::__anon2241d7120202(const TSharedRef<FJsonObject>& Json, FEmbeddingResponse& Response)
```

Лямбда AST · строки 359–397

```
358 Захват лямбды — []
360 Объявляет — const TArray<TSharedPtr<FJsonValue>>* DataArray = nullptr;
361 Если (!Json->TryGetArrayField(TEXT("data"), DataArray) || DataArray->Num() == 0)
363   Записывает в Response.ErrorMessage значение TEXT("Missing 'data' in embeddings response")
364   Завершает вызов без значения
366 Объявляет — const TSharedPtr<FJsonObject> Item = (*DataArray)[0]->AsObject();
367 Если (!Item.IsValid())
369   Записывает в Response.ErrorMessage значение TEXT("Invalid embedding item")
370   Завершает вызов без значения
373 Объявляет — const TArray<TSharedPtr<FJsonValue>>* EmbArray = nullptr;
374 Если (!Item->TryGetArrayField(TEXT("embedding"), EmbArray))
376   Записывает в Response.ErrorMessage значение TEXT("Missing 'embedding' in data[0]")
377   Завершает вызов без значения
380 Вызывает Response.Embedding.Reserve(EmbArray->Num())
381 Перебор — for (const TSharedPtr<FJsonValue>& Val : *EmbArray)
383   Объявляет — double Num;
384   Если (Val->TryGetNumber(Num))
386     Вызывает Response.Embedding.Add(static_cast<float>(Num))
388   Иначе
390     Вызывает Response.Embedding.Empty()
391     Записывает в Response.ErrorMessage значение TEXT("Invalid value in embedding array")
392     Завершает вызов без значения
396 Вызывает Json->TryGetStringField(TEXT("model"), Response.ModelVersion)
```

<a id="sym-321462"></a>

## UE::SemanticSearch::Private::FOpenAIEmbeddingProvider::CancelAllPendingRequests

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/EmbeddingProviders/OpenAIEmbeddingProvider.cpp, строка 400 · function

```
void UE::SemanticSearch::Private::FOpenAIEmbeddingProvider::CancelAllPendingRequests()
```

Передаёт управление HttpClient.CancelAllPendingRequests без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 400–403

```
402 Вызывает HttpClient.CancelAllPendingRequests()
```

<a id="sym-321463"></a>

## UE::SemanticSearch::Private::FOpenAIConfig::GetHash

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/EmbeddingProviders/OpenAIEmbeddingProvider.h, строка 30 · prototype

```
uint32 UE::SemanticSearch::Private::FOpenAIConfig::GetHash() const
```

[Разбор связанной реализации](symbols-0322.md#sym-321449)

Комментарий исходника

```
Hash of the embedding model + dimension. Affects DDC cache key.
```

<a id="sym-321464"></a>

## UE::SemanticSearch::Private::FOpenAIEmbeddingProvider::FOpenAIEmbeddingProvider

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/EmbeddingProviders/OpenAIEmbeddingProvider.h, строка 43 · prototype

```
UE::SemanticSearch::Private::FOpenAIEmbeddingProvider::FOpenAIEmbeddingProvider()
```

[Разбор связанной реализации](symbols-0322.md#sym-321452)

<a id="sym-321465"></a>

## UE::SemanticSearch::Private::FOpenAIEmbeddingProvider::GetEmbeddingDimension

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/EmbeddingProviders/OpenAIEmbeddingProvider.h, строка 45 · prototype

```
int32 UE::SemanticSearch::Private::FOpenAIEmbeddingProvider::GetEmbeddingDimension() const
```

[Разбор связанной реализации](symbols-0322.md#sym-321453)

<a id="sym-321466"></a>

## UE::SemanticSearch::Private::FOpenAIEmbeddingProvider::GenerateCaptionAsync

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/EmbeddingProviders/OpenAIEmbeddingProvider.h, строка 46 · prototype

```
void UE::SemanticSearch::Private::FOpenAIEmbeddingProvider::GenerateCaptionAsync(FCaptionRequest && Request,FOnCaptionComplete && OnComplete,DerivedData::FRequestOwner * RequestOwner)
```

[Разбор связанной реализации](symbols-0322.md#sym-321458)

<a id="sym-321467"></a>

## UE::SemanticSearch::Private::FOpenAIEmbeddingProvider::GenerateEmbeddingAsync

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/EmbeddingProviders/OpenAIEmbeddingProvider.h, строка 47 · prototype

```
void UE::SemanticSearch::Private::FOpenAIEmbeddingProvider::GenerateEmbeddingAsync(const FStringView Text,FOnEmbeddingComplete && OnComplete,DerivedData::FRequestOwner * RequestOwner)
```

[Разбор связанной реализации](symbols-0322.md#sym-321460)

<a id="sym-321468"></a>

## UE::SemanticSearch::Private::FOpenAIEmbeddingProvider::GetConfigHash

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/EmbeddingProviders/OpenAIEmbeddingProvider.h, строка 49 · prototype

```
uint32 UE::SemanticSearch::Private::FOpenAIEmbeddingProvider::GetConfigHash() const
```

[Разбор связанной реализации](symbols-0322.md#sym-321454)

<a id="sym-321469"></a>

## UE::SemanticSearch::Private::FOpenAIEmbeddingProvider::CancelAllPendingRequests

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/EmbeddingProviders/OpenAIEmbeddingProvider.h, строка 50 · prototype

```
void UE::SemanticSearch::Private::FOpenAIEmbeddingProvider::CancelAllPendingRequests()
```

[Разбор связанной реализации](symbols-0322.md#sym-321462)

<a id="sym-321470"></a>

## UE::SemanticSearch::Private::FThrottledRequestQueue::Enqueue

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/EmbeddingProviders/SemanticHttpUtils.h, строка 37 · function

```
void UE::SemanticSearch::Private::FThrottledRequestQueue::Enqueue(TFunction<void ()> && DispatchFn)
```

AST · строки 37–49

```
39 Объявляет — FScopeLock ScopeLock(&Lock);
40 Если (InFlightCount < MaxConcurrent)
42   Операция — ++InFlightCount
43   Вызывает DispatchFn()
45 Иначе
47   Вызывает PendingRequests.Enqueue(MoveTemp(DispatchFn))
```

<a id="sym-321471"></a>

## UE::SemanticSearch::Private::FThrottledRequestQueue::OnRequestComplete

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/EmbeddingProviders/SemanticHttpUtils.h, строка 52 · function

```
void UE::SemanticSearch::Private::FThrottledRequestQueue::OnRequestComplete()
```

AST · строки 52–67

```
54 Объявляет — TFunction<void()> Next;
56 Объявляет — FScopeLock ScopeLock(&Lock);
57 Если (!PendingRequests.Dequeue(Next))
59   Операция — --InFlightCount
63 Если (Next)
65   Вызывает Next()
```

<a id="sym-321472"></a>

## UE::SemanticSearch::Private::FThrottledRequestQueue::CancelPending

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/EmbeddingProviders/SemanticHttpUtils.h, строка 70 · function

```
void UE::SemanticSearch::Private::FThrottledRequestQueue::CancelPending()
```

AST · строки 70–75

```
72 Объявляет — FScopeLock ScopeLock(&Lock);
73 Вызывает PendingRequests.Empty()
74 Вызывает UE_LOGF(LogSemanticSearch, Log, "Cancelled pending HTTP requests (InFlight: %d)", InFlightCount)
```

<a id="sym-321473"></a>

## UE::SemanticSearch::Private::FSemanticHttpClient::FSemanticHttpClient

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/EmbeddingProviders/SemanticHttpUtils.h, строка 88 · function

```
UE::SemanticSearch::Private::FSemanticHttpClient::FSemanticHttpClient(int32 MaxRetries,double RetryTimeoutSeconds,int32 MaxConcurrentCaption,int32 MaxConcurrentEmbed)
```

AST · строки 88–95

```
89 Инициализирует — : RetryManager(MakeShared<FHttpRetrySystem::FManager>( FHttpRetrySystem::RetryLimitCount(MaxRetries), FHttpRetrySystem::RetryTimeoutRelativeSeconds(RetryTimeoutSeconds)))
93 Записывает в CaptionQueue.MaxConcurrent значение MaxConcurrentCaption
94 Записывает в EmbedQueue.MaxConcurrent значение MaxConcurrentEmbed
```

<a id="sym-321474"></a>

## UE::SemanticSearch::Private::FSemanticHttpClient::CreateFromSettings

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/EmbeddingProviders/SemanticHttpUtils.h, строка 98 · function

```
FSemanticHttpClient UE::SemanticSearch::Private::FSemanticHttpClient::CreateFromSettings()
```

AST · строки 98–106

```
100 Объявляет — const USemanticSearchSettings* Settings = USemanticSearchSettings::Get();
101 Объявляет — const int32 MaxRetries = Settings ? Settings->MaxRetries : 1;
102 Объявляет — const float RetryTimeoutSecs = Settings ? Settings->RetryTimeoutSeconds : 300.0f;
103 Объявляет — const int32 MaxCaptionInFlight = Settings ? Settings->MaxConcurrentCaptionRequests : 2000;
104 Объявляет — const int32 MaxEmbedInFlight = Settings ? Settings->MaxConcurrentEmbedRequests : 2000;
105 Возвращает FSemanticHttpClient(MaxRetries, static_cast<double>(RetryTimeoutSecs), MaxCaptionInFlight, MaxEmbedInFlight)
```

<a id="sym-321475"></a>

## UE::SemanticSearch::Private::FSemanticHttpClient::CreateRetryRequest

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/EmbeddingProviders/SemanticHttpUtils.h, строка 109 · function

```
TSharedRef<IHttpRequest,ESPMode::ThreadSafe> UE::SemanticSearch::Private::FSemanticHttpClient::CreateRetryRequest() const
```

AST · строки 109–120

```
111 Объявляет — FHttpRetrySystem::FRetryResponseCodes RetryResponseCodes({429, 500, 502, 503, 504});
112 Объявляет — FHttpRetrySystem::FRetryVerbs RetryVerbs;
113 Вызывает RetryVerbs.Add(FName(TEXT("POST")))
115 Возвращает RetryManager->CreateRequest( FHttpRetrySystem::FRetryLimitCountSetting(), FHttpRetrySystem::FRetryTimeoutRelativeSecondsSetting(), RetryResponseCodes, RetryVerbs)
```

<a id="sym-321476"></a>

## UE::SemanticSearch::Private::FSemanticHttpClient::GetCaptionQueue

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/EmbeddingProviders/SemanticHttpUtils.h, строка 122 · function

```
FThrottledRequestQueue & UE::SemanticSearch::Private::FSemanticHttpClient::GetCaptionQueue()
```

Границы Ctags · строки 122–122

```
122 Возвращает CaptionQueue
```

<a id="sym-321477"></a>

## UE::SemanticSearch::Private::FSemanticHttpClient::GetEmbedQueue

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/EmbeddingProviders/SemanticHttpUtils.h, строка 123 · function

```
FThrottledRequestQueue & UE::SemanticSearch::Private::FSemanticHttpClient::GetEmbedQueue()
```

Границы Ctags · строки 123–123

```
123 Возвращает EmbedQueue
```

<a id="sym-321478"></a>

## UE::SemanticSearch::Private::FSemanticHttpClient::CancelAllPendingRequests

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/EmbeddingProviders/SemanticHttpUtils.h, строка 126 · function

```
void UE::SemanticSearch::Private::FSemanticHttpClient::CancelAllPendingRequests()
```

AST · строки 126–130

```
128 Вызывает CaptionQueue.CancelPending()
129 Вызывает EmbedQueue.CancelPending()
```

<a id="sym-321479"></a>

## UE::SemanticSearch::Private::FSemanticHttpRequest::FSemanticHttpRequest

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/EmbeddingProviders/SemanticHttpUtils.h, строка 146 · function

```
UE::SemanticSearch::Private::FSemanticHttpRequest::FSemanticHttpRequest(const TSharedRef<IHttpRequest,ESPMode::ThreadSafe> & InHttpRequest,DerivedData::FRequestOwner & InRequestOwner,TSharedRef<std::atomic<bool>,ESPMode::ThreadSafe> InCanceledBeforeSendFlag)
```

AST · строки 146–158

```
150 Инициализирует — : FRequestBase() , HttpRequest(InHttpRequest) , RequestOwner(&static_cast<DerivedData::IRequestOwner&>(InRequestOwner)) , CanceledBeforeSendFlag(MoveTemp(InCanceledBeforeSendFlag))
155 Записывает в RequestCompleteDelegate значение MoveTemp(HttpRequest->OnProcessRequestComplete())
156 Вызывает HttpRequest->OnProcessRequestComplete().BindRaw(this, &FSemanticHttpRequest::OnRequestComplete)
157 Вызывает RequestOwner->Begin(this)
```

<a id="sym-321480"></a>

## UE::SemanticSearch::Private::FSemanticHttpRequest::Start

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/EmbeddingProviders/SemanticHttpUtils.h, строка 165 · function

```
bool UE::SemanticSearch::Private::FSemanticHttpRequest::Start()
```

AST · строки 165–174

```
167 Объявляет — EState Expected = EState::Pending;
168 Если (State.compare_exchange_strong(Expected, EState::Started))
170   Вызывает HttpRequest->ProcessRequest()
171   Возвращает true
173 Возвращает false
```

<a id="sym-321481"></a>

## UE::SemanticSearch::Private::FSemanticHttpRequest::~FSemanticHttpRequest

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/EmbeddingProviders/SemanticHttpUtils.h, строка 176 · function

```
UE::SemanticSearch::Private::FSemanticHttpRequest::~FSemanticHttpRequest()
```

AST · строки 176–179

```
178 Вызывает HttpRequest->OnProcessRequestComplete().Unbind()
```

<a id="sym-321482"></a>

## UE::SemanticSearch::Private::FSemanticHttpRequest::SetPriority

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/EmbeddingProviders/SemanticHttpUtils.h, строка 181 · function

```
void UE::SemanticSearch::Private::FSemanticHttpRequest::SetPriority(DerivedData::EPriority Priority)
```

AST · строки 181–210

```
184 Объявляет — EHttpRequestPriority HttpPriority = EHttpRequestPriority::Lowest;
185 Выбор ветви — switch (Priority)
187   Ветка DerivedData::EPriority::Lowest
188     Записывает в HttpPriority значение EHttpRequestPriority::Lowest
189     Выходит из ближайшего цикла или switch — break;
190   Ветка DerivedData::EPriority::Low
191     Записывает в HttpPriority значение EHttpRequestPriority::Lowest
192     Выходит из ближайшего цикла или switch — break;
193   Ветка DerivedData::EPriority::Normal
194     Записывает в HttpPriority значение EHttpRequestPriority::Low
195     Выходит из ближайшего цикла или switch — break;
196   Ветка DerivedData::EPriority::High
197     Записывает в HttpPriority значение EHttpRequestPriority::Normal
198     Выходит из ближайшего цикла или switch — break;
199   Ветка DerivedData::EPriority::Highest
200     Записывает в HttpPriority значение EHttpRequestPriority::High
201   Ветка DerivedData::EPriority::Blocking
202     Записывает в HttpPriority значение EHttpRequestPriority::Highest
203     Выходит из ближайшего цикла или switch — break;
205   Ветка default
206     Выходит из ближайшего цикла или switch — break;
209 Вызывает HttpRequest->SetPriority(HttpPriority)
```

<a id="sym-321483"></a>

## UE::SemanticSearch::Private::FSemanticHttpRequest::Cancel

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/EmbeddingProviders/SemanticHttpUtils.h, строка 213 · function

```
void UE::SemanticSearch::Private::FSemanticHttpRequest::Cancel()
```

AST · строки 213–231

```
215 Объявляет — EState Expected = EState::Pending;
216 Если (State.compare_exchange_strong(Expected, EState::Canceled))
222   Вызывает CanceledBeforeSendFlag->store(true, std::memory_order_release)
223   Вызывает OnRequestComplete(HttpRequest, nullptr, false)
224   Завершает вызов без значения
226 Если (Expected == EState::Started)
228   Вызывает HttpRequest->CancelRequest()
```

<a id="sym-321484"></a>

## UE::SemanticSearch::Private::FSemanticHttpRequest::Wait

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/EmbeddingProviders/SemanticHttpUtils.h, строка 233 · function

```
void UE::SemanticSearch::Private::FSemanticHttpRequest::Wait()
```

Передаёт управление HttpRequest->ProcessRequestUntilComplete без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 233–236

```
235 Вызывает HttpRequest->ProcessRequestUntilComplete()
```

<a id="sym-321485"></a>

## UE::SemanticSearch::Private::FSemanticHttpRequest::OnRequestComplete

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/EmbeddingProviders/SemanticHttpUtils.h, строка 239 · function

```
void UE::SemanticSearch::Private::FSemanticHttpRequest::OnRequestComplete(FHttpRequestPtr Request,FHttpResponsePtr Response,bool bConnected)
```

AST · строки 239–253

```
242 Вызывает State.store(EState::Completed, std::memory_order_release)
245 Вызывает RequestOwner->End(this, [this, &Request, &Response, bConnected]() { // Free the http request thread asap RequestOwner->LaunchTask(TEXT("SemanticSearch_RemoteRequestComplete"), [InRequestCompleteDelegate = MoveTemp(RequestCompleteDelegate), Request, Response, bConnected]() { InRequestCompleteDelegate.ExecuteIfBound(Request, Response, bConnected); }); })
```

<a id="sym-321486"></a>

## UE::SemanticSearch::Private::FSemanticHttpRequest::OnRequestComplete::__anon41710d960102

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/EmbeddingProviders/SemanticHttpUtils.h, строка 246 · function

```
UE::SemanticSearch::Private::FSemanticHttpRequest::OnRequestComplete::__anon41710d960102()
```

Лямбда AST · строки 246–252

```
245 Захват лямбды — [this, &Request, &Response, bConnected]
248 Вызывает RequestOwner->LaunchTask(TEXT("SemanticSearch_RemoteRequestComplete"), [InRequestCompleteDelegate = MoveTemp(RequestCompleteDelegate), Request, Response, bConnected]() { InRequestCompleteDelegate.ExecuteIfBound(Request, Response, bConnected); })
```

<a id="sym-321487"></a>

## UE::SemanticSearch::Private::FSemanticHttpRequest::OnRequestComplete::__anon41710d960102::__anon41710d960202

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/EmbeddingProviders/SemanticHttpUtils.h, строка 249 · function

```
UE::SemanticSearch::Private::FSemanticHttpRequest::OnRequestComplete::__anon41710d960102::__anon41710d960202()
```

Лямбда AST · строки 249–251

```
248 Захват лямбды — [InRequestCompleteDelegate = MoveTemp(RequestCompleteDelegate), Request, Response, bConnected]
250 Вызывает InRequestCompleteDelegate.ExecuteIfBound(Request, Response, bConnected)
```

<a id="sym-321488"></a>

## UE::SemanticSearch::Private::ParseHttpJsonResponse

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/EmbeddingProviders/SemanticHttpUtils.h, строка 270 · function

```
ResponseT UE::SemanticSearch::Private::ParseHttpJsonResponse(FHttpResponsePtr Resp,bool bConnected,BodyParserT && ParseBody)
```

AST · строки 270–308

```
272 Объявляет — ResponseT Response;
273 Если (!bConnected || !Resp.IsValid())
275   Записывает в Response.ErrorMessage значение TEXT("Connection failed")
276   Записывает в Response.FailureReason значение EAssetIndexFailureReason::Provider
277   Возвращает Response
279 Если (Resp->GetResponseCode() != 200)
281   Записывает в Response.ErrorMessage значение FString::Printf(TEXT("HTTP %d: %s"), Resp->GetResponseCode(), *Resp->GetContentAsString().Left(200))
283   Записывает в Response.FailureReason значение EAssetIndexFailureReason::Provider
284   Возвращает Response
286 Объявляет — TSharedPtr<FJsonObject> Json;
287 Объявляет — TSharedRef<TJsonReader<>> Reader = TJsonReaderFactory<>::Create(Resp->GetContentAsString());
288 Если (!FJsonSerializer::Deserialize(Reader, Json) || !Json.IsValid())
290   Записывает в Response.ErrorMessage значение TEXT("Failed to parse JSON response")
291   Записывает в Response.FailureReason значение EAssetIndexFailureReason::Provider
292   Возвращает Response
294 Объявляет — FString ServerError;
295 Если (Json->TryGetStringField(TEXT("error"), ServerError))
297   Записывает в Response.ErrorMessage значение FString::Printf(TEXT("Server error: %s"), *ServerError)
298   Записывает в Response.FailureReason значение EAssetIndexFailureReason::Provider
299   Возвращает Response
301 Вызывает ParseBody(Json.ToSharedRef(), Response)
303 Если (!Response.ErrorMessage.IsEmpty() && Response.FailureReason == EAssetIndexFailureReason::None)
305   Записывает в Response.FailureReason значение EAssetIndexFailureReason::Provider
307 Возвращает Response
```

<a id="sym-321489"></a>

## UE::SemanticSearch::Private::DispatchHttpJsonRequest

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/EmbeddingProviders/SemanticHttpUtils.h, строка 316 · function

```
void UE::SemanticSearch::Private::DispatchHttpJsonRequest(const TSharedRef<IHttpRequest,ESPMode::ThreadSafe> & Http,FThrottledRequestQueue & Queue,DerivedData::FRequestOwner * RequestOwner,OnCompleteT && InOnComplete,BodyParserT && ParseBody)
```

AST · строки 316–376

```
324 Если (RequestOwner && RequestOwner->IsCanceled())
326   Объявляет — ResponseT Response;
327   Записывает в Response.ErrorMessage значение TEXT("Request canceled")
328   Вызывает InOnComplete(MoveTemp(Response))
329   Завершает вызов без значения
332 Объявляет — TSharedRef<std::atomic<bool>, ESPMode::ThreadSafe> CanceledBeforeSendFlag = MakeShared<std::atomic<bool>, ESPMode::ThreadSafe>(false);
335 Объявляет — auto OnComplete = MakeShared<OnCompleteT>(MoveTemp(InOnComplete));
337 Вызывает Http->OnProcessRequestComplete().BindLambda( [&Queue, OnComplete, CanceledBeforeSendFlag, ParseBody = Forward<BodyParserT>(ParseBody)] (FHttpRequestPtr /*Req*/, FHttpResponsePtr Resp, bool bConnected) { if (CanceledBeforeSendFlag->load(std::memory_order_acquire)) { // Request was canceled before it hit the wire. The throttled queue slot // is released separately by the enqueued dispatch lambda when Start() no-ops. // Reason stays None — cancellation isn't a failure to mark; the module // callback skips MarkFailed when Reason == None. ResponseT Response; Response.ErrorMessage = TEXT("Request canceled"); (*OnComplete)(MoveTemp(Response)); return; } Queue.OnRequestComplete(); (*OnComplete)(ParseHttpJsonResponse<ResponseT>(Resp, bConnected, ParseBody)); })
357 Если (RequestOwner)
360   Объявляет — TRefCountPtr<FSemanticHttpRequest> DdcRequest = new FSemanticHttpRequest(Http, *RequestOwner, CanceledBeforeSendFlag);
362   Вызывает Queue.Enqueue([&Queue, DdcRequest]() { if (!DdcRequest->Start()) { // Start was a no-op because Cancel() already fired; release the slot // the queue handed to us so pending requests can dispatch. Queue.OnRequestComplete(); } })
372 Иначе
374   Вызывает Queue.Enqueue([Http]() { Http->ProcessRequest(); })
```

<a id="sym-321490"></a>

## UE::SemanticSearch::Private::DispatchHttpJsonRequest::__anon41710d960302

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/EmbeddingProviders/SemanticHttpUtils.h, строка 340 · function

```
UE::SemanticSearch::Private::DispatchHttpJsonRequest::__anon41710d960302(FHttpRequestPtr , FHttpResponsePtr Resp, bool bConnected)
```

Лямбда AST · строки 340–355

```
338 Захват лямбды — [&Queue, OnComplete, CanceledBeforeSendFlag, ParseBody = Forward<BodyParserT>(ParseBody)]
341 Если (CanceledBeforeSendFlag->load(std::memory_order_acquire))
347   Объявляет — ResponseT Response;
348   Записывает в Response.ErrorMessage значение TEXT("Request canceled")
349   Вызывает (*OnComplete)(MoveTemp(Response))
350   Завершает вызов без значения
353 Вызывает Queue.OnRequestComplete()
354 Вызывает (*OnComplete)(ParseHttpJsonResponse<ResponseT>(Resp, bConnected, ParseBody))
```

<a id="sym-321491"></a>

## UE::SemanticSearch::Private::DispatchHttpJsonRequest::__anon41710d960402

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/EmbeddingProviders/SemanticHttpUtils.h, строка 363 · function

```
UE::SemanticSearch::Private::DispatchHttpJsonRequest::__anon41710d960402()
```

Лямбда AST · строки 363–370

```
362 Захват лямбды — [&Queue, DdcRequest]
364 Если (!DdcRequest->Start())
368   Вызывает Queue.OnRequestComplete()
```

<a id="sym-321492"></a>

## UE::SemanticSearch::Private::DispatchHttpJsonRequest::__anon41710d960502

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/EmbeddingProviders/SemanticHttpUtils.h, строка 374 · function

```
UE::SemanticSearch::Private::DispatchHttpJsonRequest::__anon41710d960502()
```

Лямбда AST · строки 374–374

```
374 Захват лямбды — [Http]
374 Вызывает Http->ProcessRequest()
```

<a id="sym-321493"></a>

## UE::SemanticSearch::Private::ConfigureJsonPostRequest

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/EmbeddingProviders/SemanticHttpUtils.h, строка 379 · function

```
void UE::SemanticSearch::Private::ConfigureJsonPostRequest(const TSharedRef<IHttpRequest,ESPMode::ThreadSafe> & Http,const FString & URL)
```

AST · строки 379–385

```
381 Вызывает Http->SetURL(URL)
382 Вызывает Http->SetVerb(TEXT("POST"))
383 Вызывает Http->SetTimeout(120.0f)
384 Вызывает Http->SetDelegateThreadPolicy(EHttpRequestDelegateThreadPolicy::CompleteOnHttpThread)
```

<a id="sym-321494"></a>

## UE::SemanticSearch::FHybridSearchIndex::Get

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/HybridSearchIndex.cpp, строка 201 · function

```
FHybridSearchIndex & UE::SemanticSearch::FHybridSearchIndex::Get()
```

Границы Ctags · строки 201–205

```
203 Объявляет — static FHybridSearchIndex Instance;
204 Возвращает Instance
```

<a id="sym-321495"></a>

## UE::SemanticSearch::FHybridSearchIndex::FHybridSearchIndex

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/HybridSearchIndex.cpp, строка 207 · function

```
UE::SemanticSearch::FHybridSearchIndex::FHybridSearchIndex()
```

AST · строки 207–211

```
208 Инициализирует — : BM25Index(MakeUnique<FBM25Index>()) , QueueData(MakeUnique<FCommandQueueData>())
210 Пустое тело функции.
```

<a id="sym-321496"></a>

## UE::SemanticSearch::FHybridSearchIndex::~FHybridSearchIndex

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/HybridSearchIndex.cpp, строка 213 · function

```
UE::SemanticSearch::FHybridSearchIndex::~FHybridSearchIndex()
```

Передаёт управление StopCommandQueue без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 213–216

```
215 Вызывает StopCommandQueue()
```

<a id="sym-321497"></a>

## UE::SemanticSearch::FHybridSearchIndex::StartCommandQueue

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/HybridSearchIndex.cpp, строка 220 · function

```
void UE::SemanticSearch::FHybridSearchIndex::StartCommandQueue()
```

Передаёт управление QueueData->bShutdownRequested.store с аргументами false, std::memory_order_release. Сам вызов записан как отдельная инструкция.

AST · строки 220–223

```
222 Вызывает QueueData->bShutdownRequested.store(false, std::memory_order_release)
```

<a id="sym-321498"></a>

## UE::SemanticSearch::FHybridSearchIndex::StopCommandQueue

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/HybridSearchIndex.cpp, строка 225 · function

```
void UE::SemanticSearch::FHybridSearchIndex::StopCommandQueue()
```

AST · строки 225–235

```
227 Вызывает QueueData->bShutdownRequested.store(true, std::memory_order_release)
228 Цикл с условием — while (QueueData->bTaskInFlight.load(std::memory_order_acquire))
230   Вызывает FPlatformProcess::YieldThread()
234 Вызывает QueueData->SavePipe.WaitUntilEmpty()
```

<a id="sym-321499"></a>

## UE::SemanticSearch::FHybridSearchIndex::EnsureProcessingTask

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/HybridSearchIndex.cpp, строка 237 · function

```
void UE::SemanticSearch::FHybridSearchIndex::EnsureProcessingTask(UE::Tasks::ETaskPriority Priority)
```

AST · строки 237–256

```
239 Если (QueueData->bShutdownRequested.load(std::memory_order_acquire) || IsEngineExitRequested())
241   Завершает вызов без значения
244 Объявляет — bool bExpected = false;
245 Если (QueueData->bTaskInFlight.compare_exchange_strong(bExpected, true, std::memory_order_acq_rel))
247   Вызывает UE::Tasks::Launch(TEXT("HybridSearchProcess"), [this]() { ProcessCommandBatch(); }, Priority)
251 Иначе
251   Если (Priority < UE::Tasks::ETaskPriority::BackgroundNormal)
254     Вызывает QueueData->bPriorityBoostRequested.store(true, std::memory_order_release)
```

<a id="sym-321500"></a>

## UE::SemanticSearch::FHybridSearchIndex::EnsureProcessingTask::__anon490d22700102

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/HybridSearchIndex.cpp, строка 248 · function

```
UE::SemanticSearch::FHybridSearchIndex::EnsureProcessingTask::__anon490d22700102()
```

Лямбда AST · строки 248–248

```
248 Захват лямбды — [this]
248 Вызывает ProcessCommandBatch()
```

<a id="sym-321501"></a>

## UE::SemanticSearch::FHybridSearchIndex::Add

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/HybridSearchIndex.cpp, строка 258 · function

```
void UE::SemanticSearch::FHybridSearchIndex::Add(FAssetData Asset,TArray<float> Embedding,FString Caption,TArray<FString> Keywords,uint32 InIndexId)
```

AST · строки 258–271

```
263 Если (InIndexId != GetIndexId())
265   Завершает вызов без значения
267 Вызывает QueueData->PendingMutations.Enqueue( FPendingMutation(TInPlaceType<FMutationAdd>{}, MoveTemp(Asset), MoveTemp(Embedding), MoveTemp(Caption), MoveTemp(Keywords), InIndexId))
270 Вызывает EnsureProcessingTask()
```

<a id="sym-321502"></a>

## UE::SemanticSearch::FHybridSearchIndex::AddQuantized

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/HybridSearchIndex.cpp, строка 273 · function

```
void UE::SemanticSearch::FHybridSearchIndex::AddQuantized(FAssetData Asset,TArray<uint8> QuantizedCodes,FString Caption,TArray<FString> Keywords,uint32 InIndexId)
```

AST · строки 273–284

```
276 Если (InIndexId != GetIndexId())
278   Завершает вызов без значения
280 Вызывает QueueData->PendingMutations.Enqueue( FPendingMutation(TInPlaceType<FMutationAddQuantized>{}, MoveTemp(Asset), MoveTemp(QuantizedCodes), MoveTemp(Caption), MoveTemp(Keywords), InIndexId))
283 Вызывает EnsureProcessingTask()
```

<a id="sym-321503"></a>

## UE::SemanticSearch::FHybridSearchIndex::MarkFailed

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/HybridSearchIndex.cpp, строка 286 · function

```
void UE::SemanticSearch::FHybridSearchIndex::MarkFailed(int64 AssetId,EAssetIndexFailureReason Reason,uint32 InIndexId)
```

AST · строки 286–295

```
288 Если (InIndexId != GetIndexId())
290   Завершает вызов без значения
292 Вызывает QueueData->PendingMutations.Enqueue( FPendingMutation(TInPlaceType<FMutationMarkFailed>{}, AssetId, Reason, InIndexId))
294 Вызывает EnsureProcessingTask()
```

<a id="sym-321504"></a>

## UE::SemanticSearch::FHybridSearchIndex::ClearFailedState

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/HybridSearchIndex.cpp, строка 297 · function

```
void UE::SemanticSearch::FHybridSearchIndex::ClearFailedState(int64 AssetId)
```

AST · строки 297–302

```
299 Вызывает QueueData->PendingMutations.Enqueue( FPendingMutation(TInPlaceType<FMutationClearFailed>{}, AssetId))
301 Вызывает EnsureProcessingTask()
```

<a id="sym-321505"></a>

## UE::SemanticSearch::FHybridSearchIndex::PurgePreProcessorFailedNotIn

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/HybridSearchIndex.cpp, строка 304 · function

```
void UE::SemanticSearch::FHybridSearchIndex::PurgePreProcessorFailedNotIn(TSet<int64> ValidIDs)
```

AST · строки 304–309

```
306 Вызывает QueueData->PendingMutations.Enqueue( FPendingMutation(TInPlaceType<FMutationPurgePreProcessorFailedNotIn>{}, MoveTemp(ValidIDs)))
308 Вызывает EnsureProcessingTask()
```

<a id="sym-321506"></a>

## UE::SemanticSearch::FHybridSearchIndex::Remove

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/HybridSearchIndex.cpp, строка 311 · function

```
void UE::SemanticSearch::FHybridSearchIndex::Remove(FAssetData Asset)
```

AST · строки 311–316

```
313 Вызывает QueueData->PendingMutations.Enqueue( FPendingMutation(TInPlaceType<FMutationRemoveAsset>{}, MoveTemp(Asset)))
315 Вызывает EnsureProcessingTask()
```

<a id="sym-321507"></a>

## UE::SemanticSearch::FHybridSearchIndex::RemoveByPath

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/HybridSearchIndex.cpp, строка 318 · function

```
void UE::SemanticSearch::FHybridSearchIndex::RemoveByPath(FString AssetPath)
```

AST · строки 318–323

```
320 Вызывает QueueData->PendingMutations.Enqueue( FPendingMutation(TInPlaceType<FMutationRemovePath>{}, MoveTemp(AssetPath)))
322 Вызывает EnsureProcessingTask()
```

<a id="sym-321508"></a>

## UE::SemanticSearch::FHybridSearchIndex::RemoveById

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/HybridSearchIndex.cpp, строка 325 · function

```
void UE::SemanticSearch::FHybridSearchIndex::RemoveById(int64 AssetId)
```

AST · строки 325–330

```
327 Вызывает QueueData->PendingMutations.Enqueue( FPendingMutation(TInPlaceType<FMutationRemoveId>{}, AssetId))
329 Вызывает EnsureProcessingTask()
```

<a id="sym-321509"></a>

## UE::SemanticSearch::FHybridSearchIndex::SetVectorIndex

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/HybridSearchIndex.cpp, строка 332 · function

```
void UE::SemanticSearch::FHybridSearchIndex::SetVectorIndex(TSharedPtr<IVectorIndex> NewIndex)
```

AST · строки 332–337

```
334 Вызывает QueueData->PendingMutations.Enqueue( FPendingMutation(TInPlaceType<FMutationSetVectorIndex>{}, MoveTemp(NewIndex)))
336 Вызывает EnsureProcessingTask()
```

<a id="sym-321510"></a>

## UE::SemanticSearch::FHybridSearchIndex::ClearBM25

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/HybridSearchIndex.cpp, строка 339 · function

```
void UE::SemanticSearch::FHybridSearchIndex::ClearBM25()
```

AST · строки 339–344

```
341 Вызывает QueueData->PendingMutations.Enqueue( FPendingMutation(TInPlaceType<FMutationClearBM25>{}))
343 Вызывает EnsureProcessingTask()
```

<a id="sym-321511"></a>

## UE::SemanticSearch::FHybridSearchIndex::Save

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/HybridSearchIndex.cpp, строка 346 · function

```
void UE::SemanticSearch::FHybridSearchIndex::Save(FString FilePath,FString PreProcessorFailedPath,TMap<int64,FIoHash> InPackageHashes)
```

AST · строки 346–352

```
348 Вызывает QueueData->PendingMutations.Enqueue( FPendingMutation(TInPlaceType<FMutationSave>{}, MoveTemp(FilePath), MoveTemp(PreProcessorFailedPath), MoveTemp(InPackageHashes)))
351 Вызывает EnsureProcessingTask()
```

<a id="sym-321512"></a>

## UE::SemanticSearch::FHybridSearchIndex::SearchAsync

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/HybridSearchIndex.cpp, строка 354 · function

```
void UE::SemanticSearch::FHybridSearchIndex::SearchAsync(FString QueryText,TArray<float> QueryEmbedding,int32 K,TArray<int64> IDFilter,float DistanceCutoff,TFunction<void (TArray<FHybridSearchResult> &&)> Callback)
```

AST · строки 354–368

```
358 Объявляет — FPendingSearch PendingSearch;
359 Записывает в PendingSearch.QueryText значение MoveTemp(QueryText)
360 Записывает в PendingSearch.QueryEmbedding значение MoveTemp(QueryEmbedding)
361 Записывает в PendingSearch.K значение K
362 Записывает в PendingSearch.IDFilter значение MoveTemp(IDFilter)
363 Записывает в PendingSearch.DistanceCutoff значение DistanceCutoff
364 Записывает в PendingSearch.Callback значение MoveTemp(Callback)
366 Вызывает QueueData->PendingQueries.Enqueue(FPendingQuery(TInPlaceType<FPendingSearch>{}, MoveTemp(PendingSearch)))
367 Вызывает EnsureProcessingTask(UE::Tasks::ETaskPriority::Normal)
```

<a id="sym-321513"></a>

## UE::SemanticSearch::FHybridSearchIndex::QuantizeAsync

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/HybridSearchIndex.cpp, строка 370 · function

```
void UE::SemanticSearch::FHybridSearchIndex::QuantizeAsync(TArray<float> Embedding,TFunction<void (TArray<uint8> &&,bool)> Callback)
```

AST · строки 370–379

```
373 Объявляет — FPendingQuantize Pending;
374 Записывает в Pending.Embedding значение MoveTemp(Embedding)
375 Записывает в Pending.Callback значение MoveTemp(Callback)
377 Вызывает QueueData->PendingQueries.Enqueue(FPendingQuery(TInPlaceType<FPendingQuantize>{}, MoveTemp(Pending)))
378 Вызывает EnsureProcessingTask(UE::Tasks::ETaskPriority::Normal)
```

<a id="sym-321514"></a>

## UE::SemanticSearch::FHybridSearchIndex::ContainsAsync

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/HybridSearchIndex.cpp, строка 381 · function

```
void UE::SemanticSearch::FHybridSearchIndex::ContainsAsync(TArray<int64> IDs,TFunction<void (TSet<int64> &&)> Callback)
```

AST · строки 381–390

```
384 Объявляет — FPendingContains Pending;
385 Записывает в Pending.IDs значение MoveTemp(IDs)
386 Записывает в Pending.Callback значение MoveTemp(Callback)
388 Вызывает QueueData->PendingQueries.Enqueue(FPendingQuery(TInPlaceType<FPendingContains>{}, MoveTemp(Pending)))
389 Вызывает EnsureProcessingTask(UE::Tasks::ETaskPriority::Normal)
```

<a id="sym-321515"></a>

## UE::SemanticSearch::FHybridSearchIndex::ExtractEmbeddingsAsync

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/HybridSearchIndex.cpp, строка 392 · function

```
void UE::SemanticSearch::FHybridSearchIndex::ExtractEmbeddingsAsync(TArray<int64> CandidateIDs,TFunction<void (TArray<int64> &&,TArray<float> &&,int32)> Callback)
```

AST · строки 392–401

```
395 Объявляет — FPendingExtractTraining Pending;
396 Записывает в Pending.CandidateIDs значение MoveTemp(CandidateIDs)
397 Записывает в Pending.Callback значение MoveTemp(Callback)
399 Вызывает QueueData->PendingQueries.Enqueue(FPendingQuery(TInPlaceType<FPendingExtractTraining>{}, MoveTemp(Pending)))
400 Вызывает EnsureProcessingTask(UE::Tasks::ETaskPriority::Normal)
```

<a id="sym-321516"></a>

## UE::SemanticSearch::FHybridSearchIndex::IsFailedAsync

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/HybridSearchIndex.cpp, строка 403 · function

```
void UE::SemanticSearch::FHybridSearchIndex::IsFailedAsync(TArray<int64> IDs,TFunction<void (TSet<int64> &&)> Callback)
```

AST · строки 403–412

```
406 Объявляет — FPendingIsFailed Pending;
407 Записывает в Pending.IDs значение MoveTemp(IDs)
408 Записывает в Pending.Callback значение MoveTemp(Callback)
410 Вызывает QueueData->PendingQueries.Enqueue(FPendingQuery(TInPlaceType<FPendingIsFailed>{}, MoveTemp(Pending)))
411 Вызывает EnsureProcessingTask(UE::Tasks::ETaskPriority::Normal)
```

<a id="sym-321517"></a>

## UE::SemanticSearch::FHybridSearchIndex::IsRetryableFailedAsync

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/HybridSearchIndex.cpp, строка 414 · function

```
void UE::SemanticSearch::FHybridSearchIndex::IsRetryableFailedAsync(TArray<int64> IDs,TFunction<void (TSet<int64> &&)> Callback)
```

AST · строки 414–423

```
417 Объявляет — FPendingIsRetryableFailed Pending;
418 Записывает в Pending.IDs значение MoveTemp(IDs)
419 Записывает в Pending.Callback значение MoveTemp(Callback)
421 Вызывает QueueData->PendingQueries.Enqueue(FPendingQuery(TInPlaceType<FPendingIsRetryableFailed>{}, MoveTemp(Pending)))
422 Вызывает EnsureProcessingTask(UE::Tasks::ETaskPriority::Normal)
```

<a id="sym-321518"></a>

## UE::SemanticSearch::FHybridSearchIndex::DiscardPendingMutations

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/HybridSearchIndex.cpp, строка 425 · function

```
void UE::SemanticSearch::FHybridSearchIndex::DiscardPendingMutations()
```

Передаёт управление QueueData->bDiscardMutations.store с аргументами true, std::memory_order_release. Сам вызов записан как отдельная инструкция.

AST · строки 425–428

```
427 Вызывает QueueData->bDiscardMutations.store(true, std::memory_order_release)
```

<a id="sym-321519"></a>

## UE::SemanticSearch::FHybridSearchIndex::ProcessCommandBatch

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/HybridSearchIndex.cpp, строка 430 · function

```
void UE::SemanticSearch::FHybridSearchIndex::ProcessCommandBatch()
```

AST · строки 430–828

```
432 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FHybridSearchIndex::ProcessCommandBatch)
434 Если (QueueData->bShutdownRequested.load(std::memory_order_acquire) || IsEngineExitRequested())
436   Объявляет — FPendingQuery DiscardedQuery;
437   Цикл с условием — while (QueueData->PendingQueries.Dequeue(DiscardedQuery))
440   Объявляет — FPendingMutation DiscardedMutation;
441   Цикл с условием — while (QueueData->PendingMutations.Dequeue(DiscardedMutation))
444   Вызывает QueueData->bTaskInFlight.store(false, std::memory_order_release)
445   Завершает вызов без значения
449 Объявляет — FGraphEventArray PendingIndexReadEvents;
453 Объявляет — FPendingQuery Query;
454 Цикл с условием — while (QueueData->PendingQueries.Dequeue(Query))
456   Если (FPendingSearch* Search = Query.TryGet<FPendingSearch>())
458     Вызывает SearchDirect( MoveTemp(Search->QueryText), MoveTemp(Search->QueryEmbedding), Search->K, MoveTemp(Search->IDFilter), Search->DistanceCutoff, &PendingIndexReadEvents, [Callback = MoveTemp(Search->Callback)](TArray<FHybridSearchResult>&& Results) mutable { AsyncTask(ENamedThreads::GameThread, [Callback = MoveTemp(Callback), Results = MoveTemp(Results)]() mutable { Callback(MoveTemp(Results)); }); })
474   Иначе
474     Если (FPendingQuantize* Quantize = Query.TryGet<FPendingQuantize>())
476       Объявляет — TArray<uint8> QuantizedCodes;
477       Объявляет — bool bSuccess = false;
479       Если (VectorIndex && VectorIndex->SupportsQuantization() && VectorIndex->IsTrained())
481         Объявляет — auto* QuantizedIdx = static_cast<IQuantizedVectorIndex*>(VectorIndex.Get());
482         Записывает в QuantizedCodes значение QuantizedIdx->Quantize(Quantize->Embedding)
483         Записывает в bSuccess значение true
486       Вызывает Quantize->Callback(MoveTemp(QuantizedCodes), bSuccess)
488     Иначе
488       Если (FPendingContains* ContainsReq = Query.TryGet<FPendingContains>())
490         Объявляет — TSet<int64> ContainedIDs;
491         Перебор — for (int64 ID : ContainsReq->IDs)
493           Объявляет — const bool bInVector = VectorIndex && VectorIndex->Contains(ID);
494           Если (!IsHybridEnabled())
496             Если (bInVector)
496               Вызывает ContainedIDs.Add(ID)
498           Иначе
500             Если (bInVector && BM25Index->Contains(ID))
500               Вызывает ContainedIDs.Add(ID)
504         Объявляет — TFunction<void(TSet<int64>&&)> Callback = MoveTemp(ContainsReq->Callback);
505         Вызывает AsyncTask(ENamedThreads::GameThread, [Callback = MoveTemp(Callback), ContainedIDs = MoveTemp(ContainedIDs)]() mutable { Callback(MoveTemp(ContainedIDs)); })
511       Иначе
511         Если (FPendingExtractTraining* Extract = Query.TryGet<FPendingExtractTraining>())
513           Объявляет — TArray<int64> FoundIDs;
514           Объявляет — TArray<float> FoundVectors;
515           Объявляет — int32 Dim = VectorIndex ? VectorIndex->GetDimension() : 0;
517           Если (VectorIndex)
519             Перебор — for (int64 ID : Extract->CandidateIDs)
521               Если (!VectorIndex->Contains(ID))
521                 Переходит к следующей итерации — continue;
523               Объявляет — TArray<float> Embedding;
524               Если (VectorIndex->TryGetEmbedding(ID, Embedding))
526                 Вызывает FoundIDs.Add(ID)
527                 Вызывает FoundVectors.Append(Embedding)
532           Объявляет — TFunction<void(TArray<int64>&&, TArray<float>&&, int32)> Callback = MoveTemp(Extract->Callback);
533           Вызывает AsyncTask(ENamedThreads::GameThread, [Callback = MoveTemp(Callback), FoundIDs = MoveTemp(FoundIDs), FoundVectors = MoveTemp(FoundVectors), Dim]() mutable { Callback(MoveTemp(FoundIDs), MoveTemp(FoundVectors), Dim); })
539         Иначе
539           Если (FPendingIsFailed* IsFailedReq = Query.TryGet<FPendingIsFailed>())
543             Объявляет — TSet<int64> FailedIDs;
544             Перебор — for (int64 ID : IsFailedReq->IDs)
546               Если (FailedAssets.Contains(ID) || PreProcessorFailedAssets.Contains(ID))
548                 Вызывает FailedIDs.Add(ID)
552             Объявляет — TFunction<void(TSet<int64>&&)> Callback = MoveTemp(IsFailedReq->Callback);
553             Вызывает AsyncTask(ENamedThreads::GameThread, [Callback = MoveTemp(Callback), FailedIDs = MoveTemp(FailedIDs)]() mutable { Callback(MoveTemp(FailedIDs)); })
559           Иначе
559             Если (FPendingIsRetryableFailed* IsRetryableReq = Query.TryGet<FPendingIsRetryableFailed>())
563               Объявляет — TSet<int64> FailedIDs;
564               Перебор — for (int64 ID : IsRetryableReq->IDs)
566                 Если (FailedAssets.Contains(ID))
568                   Вызывает FailedIDs.Add(ID)
572               Объявляет — TFunction<void(TSet<int64>&&)> Callback = MoveTemp(IsRetryableReq->Callback);
573               Вызывает AsyncTask(ENamedThreads::GameThread, [Callback = MoveTemp(Callback), FailedIDs = MoveTemp(FailedIDs)]() mutable { Callback(MoveTemp(FailedIDs)); })
584 Если (PendingIndexReadEvents.Num() > 0)
587   Вызывает FTaskGraphInterface::Get().WaitUntilTasksComplete(PendingIndexReadEvents, ENamedThreads::AnyBackgroundHiPriTask)
588   Вызывает PendingIndexReadEvents.Reset()
592 Если (QueueData->bDiscardMutations.exchange(false, std::memory_order_acquire))
594   Объявляет — FPendingMutation Discarded;
595   Цикл с условием — while (QueueData->PendingMutations.Dequeue(Discarded))
597 Иначе
599   Объявляет — TArray<FPendingMutation, TInlineAllocator<64>> Mutations;
601   Объявляет — FPendingMutation Mutation;
602   Цикл с условием — while (QueueData->PendingMutations.Dequeue(Mutation))
604     Вызывает Mutations.Add(MoveTemp(Mutation))
608   Если (Mutations.Num() > 0)
610     Объявляет — const uint32 CurrentIndexId = GetIndexId();
611     Объявляет — bool bChanged = false;
615     Объявляет — TArray<int64> BatchRemoveIDs;
616     Объявляет — TArray<FAssetData> BatchAddAssets;
617     Объявляет — TArray<float> BatchAddEmbeddings;
618     Объявляет — TArray<FString> BatchAddCaptions;
619     Объявляет — TArray<TArray<FString>> BatchAddKeywords;
620     Объявляет — TArray<FAssetData> BatchAddQuantizedAssets;
621     Объявляет — TArray<TArray<uint8>> BatchAddQuantizedCodes;
622     Объявляет — TArray<FString> BatchAddQuantizedCaptions;
623     Объявляет — TArray<TArray<FString>> BatchAddQuantizedKeywords;
625     Объявляет — TArray<TPair<int64, EAssetIndexFailureReason>> BatchMarkFailed;
626     Объявляет — TArray<int64> BatchClearFailedIDs;
627     Объявляет — TArray<TSet<int64>> BatchPurgePreProcValidSets;
628     Объявляет — TArray<FMutationSave> DeferredSaves;
630     Объявляет — auto ResetBatches = [&]() { BatchRemoveIDs.Reset(); BatchAddAssets.Reset(); BatchAddEmbeddings.Reset(); BatchAddCaptions.Reset(); BatchAddKeywords.Reset(); BatchAddQuantizedAssets.Reset(); BatchAddQuantizedCodes.Reset(); BatchAddQuantizedCaptions.Reset(); BatchAddQuantizedKeywords.Reset(); BatchMarkFailed.Reset(); BatchClearFailedIDs.Reset(); BatchPurgePreProcValidSets.Reset(); };
646     Перебор — for (FPendingMutation& MutationCommand : Mutations)
648       Если (FMutationSetVectorIndex* SetVectorIdx = MutationCommand.TryGet<FMutationSetVectorIndex>())
651         Вызывает ResetBatches()
652         Вызывает SetVectorIndexDirect(MoveTemp(SetVectorIdx->NewVectorIndex))
653         Записывает в bChanged значение true
655       Иначе
655         Если (MutationCommand.IsType<FMutationClearBM25>())
657           Вызывает GetBM25Index().Clear()
658           Записывает в bChanged значение true
660         Иначе
660           Если (MutationCommand.IsType<FMutationResetBM25AndFailed>())
664             Вызывает ResetBatches()
665             Вызывает GetBM25Index().Clear()
666             Вызывает FailedAssets.Empty()
667             Вызывает PreProcessorFailedAssets.Empty()
668             Записывает в bChanged значение true
670           Иначе
670             Если (FMutationSave* SaveCmd = MutationCommand.TryGet<FMutationSave>())
673               Вызывает DeferredSaves.Add(MoveTemp(*SaveCmd))
675             Иначе
675               Если (FMutationRemoveAsset* RemoveAsset = MutationCommand.TryGet<FMutationRemoveAsset>())
677                 Вызывает BatchRemoveIDs.Add(GetAssetIndexID(RemoveAsset->Asset))
679               Иначе
679                 Если (FMutationRemovePath* RemovePath = MutationCommand.TryGet<FMutationRemovePath>())
681                   Вызывает BatchRemoveIDs.Add(GetAssetIndexID(RemovePath->AssetPath))
683                 Иначе
683                   Если (FMutationRemoveId* RemoveId = MutationCommand.TryGet<FMutationRemoveId>())
685                     Вызывает BatchRemoveIDs.Add(RemoveId->AssetId)
687                   Иначе
687                     Если (FMutationAdd* AddCmd = MutationCommand.TryGet<FMutationAdd>())
689                       Если (AddCmd->IndexId == CurrentIndexId)
691                         Вызывает BatchRemoveIDs.Add(GetAssetIndexID(AddCmd->Asset))
692                         Вызывает BatchAddAssets.Add(MoveTemp(AddCmd->Asset))
693                         Вызывает BatchAddEmbeddings.Append(MoveTemp(AddCmd->Embedding))
694                         Вызывает BatchAddCaptions.Add(MoveTemp(AddCmd->Caption))
695                         Вызывает BatchAddKeywords.Add(MoveTemp(AddCmd->Keywords))
698                     Иначе
698                       Если (FMutationAddQuantized* AddQuantized = MutationCommand.TryGet<FMutationAddQuantized>())
700                         Если (AddQuantized->IndexId == CurrentIndexId)
702                           Вызывает BatchRemoveIDs.Add(GetAssetIndexID(AddQuantized->Asset))
703                           Вызывает BatchAddQuantizedAssets.Add(MoveTemp(AddQuantized->Asset))
704                           Вызывает BatchAddQuantizedCodes.Add(MoveTemp(AddQuantized->QuantizedCodes))
705                           Вызывает BatchAddQuantizedCaptions.Add(MoveTemp(AddQuantized->Caption))
706                           Вызывает BatchAddQuantizedKeywords.Add(MoveTemp(AddQuantized->Keywords))
709                       Иначе
709                         Если (FMutationMarkFailed* MarkFailed = MutationCommand.TryGet<FMutationMarkFailed>())
711                           Если (MarkFailed->IndexId == CurrentIndexId)
713                             Вызывает BatchMarkFailed.Emplace(MarkFailed->AssetId, MarkFailed->Reason)
716                         Иначе
716                           Если (FMutationClearFailed* ClearFailed = MutationCommand.TryGet<FMutationClearFailed>())
718                             Вызывает BatchClearFailedIDs.Add(ClearFailed->AssetId)
720                           Иначе
720                             Если (FMutationPurgePreProcessorFailedNotIn* Purge = MutationCommand.TryGet<FMutationPurgePreProcessorFailedNotIn>())
722                               Вызывает BatchPurgePreProcValidSets.Add(MoveTemp(Purge->ValidIDs))
729     Если (QueueData->bShutdownRequested.load(std::memory_order_acquire) || IsEngineExitRequested())
731       Вызывает QueueData->bTaskInFlight.store(false, std::memory_order_release)
732       Завершает вызов без значения
736     Если (BatchRemoveIDs.Num() > 0)
738       Вызывает RemoveDirect(BatchRemoveIDs)
739       Записывает в bChanged значение true
742     Если (BatchAddAssets.Num() > 0)
744       Вызывает AddDirect(BatchAddAssets, BatchAddEmbeddings, BatchAddCaptions, BatchAddKeywords)
745       Записывает в bChanged значение true
748     Если (BatchAddQuantizedAssets.Num() > 0)
750       Вызывает AddQuantizedDirect(BatchAddQuantizedAssets, BatchAddQuantizedCodes, BatchAddQuantizedCaptions, BatchAddQuantizedKeywords)
752       Записывает в bChanged значение true
755     Если (BatchMarkFailed.Num() > 0)
757       Перебор — for (const TPair<int64, EAssetIndexFailureReason>& Pair : BatchMarkFailed)
759         Вызывает MarkFailedDirect(Pair.Key, Pair.Value)
761       Записывает в bChanged значение true
764     Если (BatchClearFailedIDs.Num() > 0)
766       Перебор — for (int64 ID : BatchClearFailedIDs)
768         Вызывает ClearFailedStateDirect(ID)
770       Записывает в bChanged значение true
773     Если (BatchPurgePreProcValidSets.Num() > 0)
775       Перебор — for (const TSet<int64>& ValidIDs : BatchPurgePreProcValidSets)
777         Вызывает PurgePreProcessorFailedNotInDirect(ValidIDs)
779       Записывает в bChanged значение true
783     Если (DeferredSaves.Num() > 0)
785       Объявляет — FMutationSave& SaveCmd = DeferredSaves.Last();
787       Объявляет — TArray64<uint8> IndexBytes = SerializeIndexForSave(SaveCmd.PackageHashes);
788       Объявляет — FString IndexPath = MoveTemp(SaveCmd.FilePath);
789       Вызывает QueueData->SavePipe.Launch(TEXT("HybridSearchSaveIndex"), [Path = MoveTemp(IndexPath), Bytes = MoveTemp(IndexBytes)]() mutable { WriteBytesToFile(Path, MoveTemp(Bytes)); }, UE::Tasks::ETaskPriority::BackgroundNormal)
796       Если (!SaveCmd.PreProcessorFailedPath.IsEmpty())
798         Объявляет — TArray64<uint8> FailedBytes = SerializePreProcessorFailedForSave();
799         Объявляет — FString FailedPath = MoveTemp(SaveCmd.PreProcessorFailedPath);
800         Вызывает QueueData->SavePipe.Launch(TEXT("HybridSearchSaveFailed"), [Path = MoveTemp(FailedPath), Bytes = MoveTemp(FailedBytes)]() mutable { WriteBytesToFile(Path, MoveTemp(Bytes)); }, UE::Tasks::ETaskPriority::BackgroundNormal)
810     Если (bChanged)
812       Вызывает UpdateCachedStats()
818 Объявляет — const bool bBoost = QueueData->bPriorityBoostRequested.exchange(false, std::memory_order_acquire);
821 Вызывает QueueData->bTaskInFlight.store(false, std::memory_order_release)
824 Если (!QueueData->PendingMutations.IsEmpty() || !QueueData->PendingQueries.IsEmpty() || bBoost)
826   Вызывает EnsureProcessingTask(bBoost ? UE::Tasks::ETaskPriority::Normal : UE::Tasks::ETaskPriority::BackgroundNormal)
```

<a id="sym-321520"></a>

## UE::SemanticSearch::FHybridSearchIndex::ProcessCommandBatch::__anon490d22700202

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/HybridSearchIndex.cpp, строка 466 · function

```
UE::SemanticSearch::FHybridSearchIndex::ProcessCommandBatch::__anon490d22700202(TArray<FHybridSearchResult>&& Results)
```

Лямбда AST · строки 466–472

```
465 Захват лямбды — [Callback = MoveTemp(Search->Callback)]
467 Вызывает AsyncTask(ENamedThreads::GameThread, [Callback = MoveTemp(Callback), Results = MoveTemp(Results)]() mutable { Callback(MoveTemp(Results)); })
```

<a id="sym-321521"></a>

## UE::SemanticSearch::FHybridSearchIndex::ProcessCommandBatch::__anon490d22700202::__anon490d22700302

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/HybridSearchIndex.cpp, строка 469 · function

```
UE::SemanticSearch::FHybridSearchIndex::ProcessCommandBatch::__anon490d22700202::__anon490d22700302()
```

Лямбда AST · строки 469–471

```
468 Захват лямбды — [Callback = MoveTemp(Callback), Results = MoveTemp(Results)]
470 Вызывает Callback(MoveTemp(Results))
```

<a id="sym-321522"></a>

## UE::SemanticSearch::FHybridSearchIndex::ProcessCommandBatch::__anon490d22700402

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/HybridSearchIndex.cpp, строка 507 · function

```
UE::SemanticSearch::FHybridSearchIndex::ProcessCommandBatch::__anon490d22700402()
```

Лямбда AST · строки 507–509

```
506 Захват лямбды — [Callback = MoveTemp(Callback), ContainedIDs = MoveTemp(ContainedIDs)]
508 Вызывает Callback(MoveTemp(ContainedIDs))
```

<a id="sym-321523"></a>

## UE::SemanticSearch::FHybridSearchIndex::ProcessCommandBatch::__anon490d22700502

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/HybridSearchIndex.cpp, строка 535 · function

```
UE::SemanticSearch::FHybridSearchIndex::ProcessCommandBatch::__anon490d22700502()
```

Лямбда AST · строки 535–537

```
534 Захват лямбды — [Callback = MoveTemp(Callback), FoundIDs = MoveTemp(FoundIDs), FoundVectors = MoveTemp(FoundVectors), Dim]
536 Вызывает Callback(MoveTemp(FoundIDs), MoveTemp(FoundVectors), Dim)
```

<a id="sym-321524"></a>

## UE::SemanticSearch::FHybridSearchIndex::ProcessCommandBatch::__anon490d22700602

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/HybridSearchIndex.cpp, строка 555 · function

```
UE::SemanticSearch::FHybridSearchIndex::ProcessCommandBatch::__anon490d22700602()
```

Лямбда AST · строки 555–557

```
554 Захват лямбды — [Callback = MoveTemp(Callback), FailedIDs = MoveTemp(FailedIDs)]
556 Вызывает Callback(MoveTemp(FailedIDs))
```

<a id="sym-321525"></a>

## UE::SemanticSearch::FHybridSearchIndex::ProcessCommandBatch::__anon490d22700702

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/HybridSearchIndex.cpp, строка 575 · function

```
UE::SemanticSearch::FHybridSearchIndex::ProcessCommandBatch::__anon490d22700702()
```

Лямбда AST · строки 575–577

```
574 Захват лямбды — [Callback = MoveTemp(Callback), FailedIDs = MoveTemp(FailedIDs)]
576 Вызывает Callback(MoveTemp(FailedIDs))
```

<a id="sym-321526"></a>

## UE::SemanticSearch::FHybridSearchIndex::ProcessCommandBatch::__anon490d22700802

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/HybridSearchIndex.cpp, строка 631 · function

```
UE::SemanticSearch::FHybridSearchIndex::ProcessCommandBatch::__anon490d22700802()
```

Лямбда AST · строки 631–644

```
630 Захват лямбды — [&]
632 Вызывает BatchRemoveIDs.Reset()
633 Вызывает BatchAddAssets.Reset()
634 Вызывает BatchAddEmbeddings.Reset()
635 Вызывает BatchAddCaptions.Reset()
636 Вызывает BatchAddKeywords.Reset()
637 Вызывает BatchAddQuantizedAssets.Reset()
638 Вызывает BatchAddQuantizedCodes.Reset()
639 Вызывает BatchAddQuantizedCaptions.Reset()
640 Вызывает BatchAddQuantizedKeywords.Reset()
641 Вызывает BatchMarkFailed.Reset()
642 Вызывает BatchClearFailedIDs.Reset()
643 Вызывает BatchPurgePreProcValidSets.Reset()
```

<a id="sym-321527"></a>

## UE::SemanticSearch::FHybridSearchIndex::ProcessCommandBatch::__anon490d22700902

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/HybridSearchIndex.cpp, строка 791 · function

```
UE::SemanticSearch::FHybridSearchIndex::ProcessCommandBatch::__anon490d22700902()
```

Лямбда AST · строки 791–793

```
790 Захват лямбды — [Path = MoveTemp(IndexPath), Bytes = MoveTemp(IndexBytes)]
792 Вызывает WriteBytesToFile(Path, MoveTemp(Bytes))
```

<a id="sym-321528"></a>

## UE::SemanticSearch::FHybridSearchIndex::ProcessCommandBatch::__anon490d22700a02

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/HybridSearchIndex.cpp, строка 802 · function

```
UE::SemanticSearch::FHybridSearchIndex::ProcessCommandBatch::__anon490d22700a02()
```

Лямбда AST · строки 802–804

```
801 Захват лямбды — [Path = MoveTemp(FailedPath), Bytes = MoveTemp(FailedBytes)]
803 Вызывает WriteBytesToFile(Path, MoveTemp(Bytes))
```

<a id="sym-321529"></a>

## UE::SemanticSearch::FHybridSearchIndex::EnsureInitialized

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/HybridSearchIndex.cpp, строка 832 · function

```
void UE::SemanticSearch::FHybridSearchIndex::EnsureInitialized(int32 EmbeddingDimension)
```

AST · строки 832–867

```
834 Если (bInitialized.load(std::memory_order_relaxed) || EmbeddingDimension <= 0)
836   Завершает вызов без значения
839 Объявляет — const USemanticSearchSettings* Settings = USemanticSearchSettings::Get();
841 Объявляет — ESemanticSearchIndexType Type = Settings ? Settings->IndexType : ESemanticSearchIndexType::Flat;
842 Объявляет — const FString CodebookPath = GetCodebookPath(Type);
844 Если (!CodebookPath.IsEmpty())
846   Объявляет — TArray<uint8> CodebookData;
847   Если (FPaths::FileExists(CodebookPath) && FFileHelper::LoadFileToArray(CodebookData, *CodebookPath))
850     Записывает в VectorIndex значение DeserializeCodebook(Type, CodebookData, EmbeddingDimension)
851     Если (VectorIndex)
853       Вызывает UE_LOGF(LogSemanticSearch, Log, "Loaded codebook from %ls", *CodebookPath)
854       Вызывает bInitialized.store(true, std::memory_order_release)
855       Завершает вызов без значения
860 Вызывает UE_LOGF(LogSemanticSearch, Display, "No codebook found, creating flat index")
861 Записывает в Type значение ESemanticSearchIndexType::Flat
862 Записывает в VectorIndex значение CreateVectorIndex(Type, EmbeddingDimension, Settings)
863 Объявляет — USemanticSearchSettings* MutableSettings = GetMutableDefault<USemanticSearchSettings>();
864 Записывает в MutableSettings->IndexType значение Type
865 Вызывает MutableSettings->SaveConfig()
866 Вызывает bInitialized.store(true, std::memory_order_release)
```

<a id="sym-321530"></a>

## UE::SemanticSearch::FHybridSearchIndex::GetVectorIndex

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/HybridSearchIndex.cpp, строка 869 · function

```
TSharedPtr<IVectorIndex> UE::SemanticSearch::FHybridSearchIndex::GetVectorIndex() const
```

AST · строки 869–872

```
871 Возвращает VectorIndex
```

<a id="sym-321531"></a>

## UE::SemanticSearch::FHybridSearchIndex::SetVectorIndexDirect

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/HybridSearchIndex.cpp, строка 874 · function

```
void UE::SemanticSearch::FHybridSearchIndex::SetVectorIndexDirect(TSharedPtr<IVectorIndex> NewIndex)
```

AST · строки 874–884

```
876 Записывает в VectorIndex значение MoveTemp(NewIndex)
877 Если (VectorIndex)
879   Вызывает bInitialized.store(true, std::memory_order_release)
```

<a id="sym-321532"></a>

## UE::SemanticSearch::FHybridSearchIndex::GetIndexId

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/HybridSearchIndex.cpp, строка 886 · function

```
uint32 UE::SemanticSearch::FHybridSearchIndex::GetIndexId() const
```

Возвращает результат IndexId.load с аргументами std::memory_order_acquire. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 886–889

```
888 Возвращает IndexId.load(std::memory_order_acquire)
```

<a id="sym-321533"></a>

## UE::SemanticSearch::FHybridSearchIndex::InvalidateIndexId

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/HybridSearchIndex.cpp, строка 891 · function

```
void UE::SemanticSearch::FHybridSearchIndex::InvalidateIndexId()
```

AST · строки 891–894

```
893 Вызывает IndexId.store(FGuid::NewGuid().A, std::memory_order_release)
```

<a id="sym-321534"></a>

## UE::SemanticSearch::FHybridSearchIndex::IsHybridEnabled

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/HybridSearchIndex.cpp, строка 896 · function

```
bool UE::SemanticSearch::FHybridSearchIndex::IsHybridEnabled() const
```

AST · строки 896–900

```
898 Объявляет — const USemanticSearchSettings* Settings = USemanticSearchSettings::Get();
899 Возвращает Settings && Settings->bEnableHybridSearch
```

<a id="sym-321535"></a>

## UE::SemanticSearch::FHybridSearchIndex::GetBM25Index

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/HybridSearchIndex.cpp, строка 902 · function

```
FBM25Index & UE::SemanticSearch::FHybridSearchIndex::GetBM25Index()
```

Границы Ctags · строки 902–905

```
904 Возвращает *BM25Index
```

<a id="sym-321536"></a>

## UE::SemanticSearch::FHybridSearchIndex::ResetBM25AndFailedState

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/HybridSearchIndex.cpp, строка 907 · function

```
void UE::SemanticSearch::FHybridSearchIndex::ResetBM25AndFailedState()
```

AST · строки 907–912

```
909 Вызывает QueueData->PendingMutations.Enqueue( FPendingMutation(TInPlaceType<FMutationResetBM25AndFailed>{}))
911 Вызывает EnsureProcessingTask()
```

<a id="sym-321537"></a>

## UE::SemanticSearch::FHybridSearchIndex::UpdateCachedStats

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/HybridSearchIndex.cpp, строка 914 · function

```
void UE::SemanticSearch::FHybridSearchIndex::UpdateCachedStats()
```

AST · строки 914–939

```
916 Объявляет — TSharedRef<FCachedIndexStats, ESPMode::ThreadSafe> NewStats = MakeShared<FCachedIndexStats, ESPMode::ThreadSafe>();
917 Записывает в NewStats->bIsInitialized значение bInitialized.load(std::memory_order_relaxed)
918 Если (VectorIndex)
920   Записывает в NewStats->VectorCount значение static_cast<int32>(VectorIndex->GetCount())
921   Записывает в NewStats->Dimension значение VectorIndex->GetDimension()
922   Записывает в NewStats->bIsTrained значение VectorIndex->IsTrained()
923   Записывает в NewStats->EstimatedVectorMemoryBytes значение VectorIndex->EstimateMemoryBytes()
924   Записывает в NewStats->bSupportsQuantization значение VectorIndex->SupportsQuantization()
925   Если (VectorIndex->SupportsQuantization() && VectorIndex->IsTrained())
927     Записывает в NewStats->CodebookHash значение static_cast<IQuantizedVectorIndex*>(VectorIndex.Get())->GetCodebookHash()
930 Записывает в NewStats->BM25Count значение static_cast<int32>(BM25Index->GetCount())
931 Записывает в NewStats->EstimatedBM25MemoryBytes значение BM25Index->EstimateMemoryBytes()
932 Записывает в NewStats->FailedCount значение FailedAssets.Num()
933 Записывает в NewStats->PreProcessorFailedCount значение PreProcessorFailedAssets.Num()
936 Объявляет — FScopeLock Lock(&QueueData->CachedStatsLock);
937 Записывает в QueueData->CachedStats значение NewStats
```

<a id="sym-321538"></a>

## UE::SemanticSearch::FHybridSearchIndex::GetCachedIndexStats

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/HybridSearchIndex.cpp, строка 941 · function

```
FSemanticSearchIndexStats UE::SemanticSearch::FHybridSearchIndex::GetCachedIndexStats() const
```

AST · строки 941–963

```
943 Объявляет — TSharedPtr<const FCachedIndexStats, ESPMode::ThreadSafe> Cached;
945 Объявляет — FScopeLock Lock(&QueueData->CachedStatsLock);
946 Записывает в Cached значение QueueData->CachedStats
948 Объявляет — FSemanticSearchIndexStats Stats;
949 Если (Cached)
951   Записывает в Stats.VectorCount значение Cached->VectorCount
952   Записывает в Stats.BM25Count значение Cached->BM25Count
953   Записывает в Stats.Dimension значение Cached->Dimension
954   Записывает в Stats.EstimatedVectorMemoryBytes значение Cached->EstimatedVectorMemoryBytes
955   Записывает в Stats.EstimatedBM25MemoryBytes значение Cached->EstimatedBM25MemoryBytes
956   Записывает в Stats.bIsTrained значение Cached->bIsTrained
957   Записывает в Stats.bSupportsQuantization значение Cached->bSupportsQuantization
958   Записывает в Stats.bIsInitialized значение Cached->bIsInitialized
959   Записывает в Stats.FailedCount значение Cached->FailedCount
960   Записывает в Stats.PreProcessorFailedCount значение Cached->PreProcessorFailedCount
962 Возвращает Stats
```

<a id="sym-321539"></a>

## UE::SemanticSearch::FHybridSearchIndex::GetCachedCodebookHash

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/HybridSearchIndex.cpp, строка 965 · function

```
FIoHash UE::SemanticSearch::FHybridSearchIndex::GetCachedCodebookHash() const
```

AST · строки 965–973

```
967 Объявляет — TSharedPtr<const FCachedIndexStats, ESPMode::ThreadSafe> Cached;
969 Объявляет — FScopeLock Lock(&QueueData->CachedStatsLock);
970 Записывает в Cached значение QueueData->CachedStats
972 Возвращает Cached ? Cached->CodebookHash : FIoHash()
```

<a id="sym-321540"></a>

## UE::SemanticSearch::FHybridSearchIndex::MarkFailedDirect

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/HybridSearchIndex.cpp, строка 975 · function

```
void UE::SemanticSearch::FHybridSearchIndex::MarkFailedDirect(int64 AssetID,EAssetIndexFailureReason Reason)
```

AST · строки 975–987

```
977 Если (IsPreProcessorFailure(Reason))
979   Вызывает PreProcessorFailedAssets.Add(AssetID)
981   Вызывает FailedAssets.Remove(AssetID)
983 Иначе
985   Вызывает FailedAssets.Add(AssetID)
```

<a id="sym-321541"></a>

## UE::SemanticSearch::FHybridSearchIndex::ClearFailedStateDirect

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/HybridSearchIndex.cpp, строка 989 · function

```
void UE::SemanticSearch::FHybridSearchIndex::ClearFailedStateDirect(int64 AssetID)
```

AST · строки 989–993

```
991 Вызывает FailedAssets.Remove(AssetID)
992 Вызывает PreProcessorFailedAssets.Remove(AssetID)
```

<a id="sym-321542"></a>

## UE::SemanticSearch::FHybridSearchIndex::PurgePreProcessorFailedNotInDirect

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/HybridSearchIndex.cpp, строка 995 · function

```
void UE::SemanticSearch::FHybridSearchIndex::PurgePreProcessorFailedNotInDirect(const TSet<int64> & ValidIDs)
```

AST · строки 995–1004

```
997 Цикл — for (auto It = PreProcessorFailedAssets.CreateIterator(); It; ++It)
999   Если (!ValidIDs.Contains(*It))
1001     Вызывает It.RemoveCurrent()
```

<a id="sym-321543"></a>

## UE::SemanticSearch::GetAssetIndexID

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/HybridSearchIndex.cpp, строка 1006 · function

```
int64 UE::SemanticSearch::GetAssetIndexID(FStringView AssetPath)
```

AST · строки 1006–1015

```
1008 Объявляет — FBlake3 Hasher;
1009 Вызывает Hasher.Update(AssetPath.GetData(), AssetPath.Len() * sizeof(TCHAR))
1010 Объявляет — FBlake3Hash Hash = Hasher.Finalize();
1011 Объявляет — int64 Result;
1012 Вызывает FMemory::Memcpy(&Result, Hash.GetBytes(), sizeof(int64))
1014 Возвращает Result & 0x7FFFFFFFFFFFFFFF
```

<a id="sym-321544"></a>

## UE::SemanticSearch::GetAssetIndexID

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/HybridSearchIndex.cpp, строка 1017 · function

```
int64 UE::SemanticSearch::GetAssetIndexID(const FAssetData & Asset)
```

AST · строки 1017–1020

```
1019 Возвращает GetAssetIndexID(Asset.GetObjectPathString())
```

<a id="sym-321545"></a>

## UE::SemanticSearch::FHybridSearchIndex::AddDirect

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/HybridSearchIndex.cpp, строка 1022 · function

```
void UE::SemanticSearch::FHybridSearchIndex::AddDirect(const FAssetData & Asset,TConstArrayView<float> Embedding,FStringView Caption,TConstArrayView<FString> Keywords)
```

AST · строки 1022–1051

```
1028 Объявляет — const int64 ID = GetAssetIndexID(Asset);
1031 Если (Embedding.Num() > 0)
1033   Вызывает EnsureInitialized(Embedding.Num())
1037 Если (VectorIndex && Embedding.Num() > 0)
1039   Вызывает VectorIndex->Add(ID, Embedding)
1043 Если (IsHybridEnabled())
1045   Вызывает BM25Index->Add(ID, Asset.GetObjectPathString(), Caption, Keywords)
1049 Вызывает FailedAssets.Remove(ID)
1050 Вызывает PreProcessorFailedAssets.Remove(ID)
```

<a id="sym-321546"></a>

## UE::SemanticSearch::FHybridSearchIndex::AddDirect

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/HybridSearchIndex.cpp, строка 1053 · function

```
void UE::SemanticSearch::FHybridSearchIndex::AddDirect(TConstArrayView<FAssetData> Assets,TConstArrayView<float> AllEmbeddings,TConstArrayView<FString> Captions,const TArray<TArray<FString>> & AllKeywords)
```

AST · строки 1053–1104

```
1059 Если (Assets.Num() == 0)
1061   Завершает вызов без значения
1065 Объявляет — TArray<int64> IDs;
1066 Вызывает IDs.SetNum(Assets.Num())
1067 Цикл — for (int32 i = 0; i < Assets.Num(); ++i)
1069   Записывает в IDs[i] значение GetAssetIndexID(Assets[i])
1073 Объявляет — const int32 Dim = Assets.Num() > 0 && AllEmbeddings.Num() > 0 ? AllEmbeddings.Num() / Assets.Num() : 0;
1075 Если (Dim > 0)
1077   Вызывает EnsureInitialized(Dim)
1081 Если (VectorIndex && AllEmbeddings.Num() > 0)
1083   Вызывает VectorIndex->Add(IDs, AllEmbeddings)
1087 Если (IsHybridEnabled())
1089   Объявляет — TArray<FString> Paths;
1090   Вызывает Paths.SetNum(Assets.Num())
1091   Цикл — for (int32 i = 0; i < Assets.Num(); ++i)
1093     Записывает в Paths[i] значение Assets[i].GetObjectPathString()
1095   Вызывает BM25Index->Add(IDs, Paths, Captions, AllKeywords)
1099 Перебор — for (int64 ID : IDs)
1101   Вызывает FailedAssets.Remove(ID)
1102   Вызывает PreProcessorFailedAssets.Remove(ID)
```

<a id="sym-321547"></a>

## UE::SemanticSearch::FHybridSearchIndex::AddQuantizedDirect

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/HybridSearchIndex.cpp, строка 1106 · function

```
void UE::SemanticSearch::FHybridSearchIndex::AddQuantizedDirect(const FAssetData & Asset,TConstArrayView<uint8> QuantizedCodes,FStringView Caption,TConstArrayView<FString> Keywords)
```

AST · строки 1106–1125

```
1112 Объявляет — const int64 ID = GetAssetIndexID(Asset);
1114 Вызывает check(VectorIndex && VectorIndex->SupportsQuantization() && VectorIndex->IsTrained())
1116 Вызывает static_cast<IQuantizedVectorIndex*>(VectorIndex.Get())->AddQuantized(ID, QuantizedCodes)
1118 Если (IsHybridEnabled())
1120   Вызывает BM25Index->Add(ID, Asset.GetObjectPathString(), Caption, Keywords)
1123 Вызывает FailedAssets.Remove(ID)
1124 Вызывает PreProcessorFailedAssets.Remove(ID)
```

<a id="sym-321548"></a>

## UE::SemanticSearch::FHybridSearchIndex::AddQuantizedDirect

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/HybridSearchIndex.cpp, строка 1127 · function

```
void UE::SemanticSearch::FHybridSearchIndex::AddQuantizedDirect(TConstArrayView<FAssetData> Assets,const TArray<TArray<uint8>> & AllQuantizedCodes,TConstArrayView<FString> Captions,const TArray<TArray<FString>> & AllKeywords)
```

AST · строки 1127–1171

```
1133 Если (Assets.Num() == 0)
1135   Завершает вызов без значения
1138 Вызывает check(VectorIndex && VectorIndex->SupportsQuantization() && VectorIndex->IsTrained())
1141 Объявляет — TArray<int64> IDs;
1142 Вызывает IDs.SetNum(Assets.Num())
1143 Объявляет — TArray<uint8> ConcatenatedCodes;
1144 Цикл — for (int32 i = 0; i < Assets.Num(); ++i)
1146   Записывает в IDs[i] значение GetAssetIndexID(Assets[i])
1147   Вызывает ConcatenatedCodes.Append(AllQuantizedCodes[i])
1151 Вызывает static_cast<IQuantizedVectorIndex*>(VectorIndex.Get())->AddQuantized(IDs, ConcatenatedCodes)
1154 Если (IsHybridEnabled())
1156   Объявляет — TArray<FString> Paths;
1157   Вызывает Paths.SetNum(Assets.Num())
1158   Цикл — for (int32 i = 0; i < Assets.Num(); ++i)
1160     Записывает в Paths[i] значение Assets[i].GetObjectPathString()
1162   Вызывает BM25Index->Add(IDs, Paths, Captions, AllKeywords)
1166 Перебор — for (int64 ID : IDs)
1168   Вызывает FailedAssets.Remove(ID)
1169   Вызывает PreProcessorFailedAssets.Remove(ID)
```

<a id="sym-321549"></a>

## UE::SemanticSearch::FHybridSearchIndex::RemoveDirect

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/HybridSearchIndex.cpp, строка 1173 · function

```
void UE::SemanticSearch::FHybridSearchIndex::RemoveDirect(const FAssetData & Asset)
```

AST · строки 1173–1176

```
1175 Вызывает RemoveDirect(Asset.GetObjectPathString())
```

<a id="sym-321550"></a>

## UE::SemanticSearch::FHybridSearchIndex::RemoveDirect

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/HybridSearchIndex.cpp, строка 1178 · function

```
void UE::SemanticSearch::FHybridSearchIndex::RemoveDirect(FStringView AssetPath)
```

AST · строки 1178–1181

```
1180 Вызывает RemoveDirect(GetAssetIndexID(AssetPath))
```

<a id="sym-321551"></a>

## UE::SemanticSearch::FHybridSearchIndex::RemoveDirect

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/HybridSearchIndex.cpp, строка 1183 · function

```
void UE::SemanticSearch::FHybridSearchIndex::RemoveDirect(int64 AssetID)
```

AST · строки 1183–1192

```
1185 Если (VectorIndex)
1187   Вызывает VectorIndex->Remove(AssetID)
1189 Вызывает BM25Index->Remove(AssetID)
1190 Вызывает FailedAssets.Remove(AssetID)
1191 Вызывает PreProcessorFailedAssets.Remove(AssetID)
```

<a id="sym-321552"></a>

## UE::SemanticSearch::FHybridSearchIndex::RemoveDirect

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/HybridSearchIndex.cpp, строка 1194 · function

```
void UE::SemanticSearch::FHybridSearchIndex::RemoveDirect(TConstArrayView<int64> IDs)
```

AST · строки 1194–1211

```
1196 Если (IDs.Num() == 0)
1198   Завершает вызов без значения
1201 Если (VectorIndex)
1203   Вызывает VectorIndex->Remove(IDs)
1205 Вызывает BM25Index->Remove(IDs)
1206 Перебор — for (int64 ID : IDs)
1208   Вызывает FailedAssets.Remove(ID)
1209   Вызывает PreProcessorFailedAssets.Remove(ID)
```

<a id="sym-321553"></a>

## UE::SemanticSearch::FHybridSearchIndex::Contains

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/HybridSearchIndex.cpp, строка 1213 · function

```
bool UE::SemanticSearch::FHybridSearchIndex::Contains(const FAssetData & Asset) const
```

AST · строки 1213–1224

```
1215 Объявляет — const int64 ID = GetAssetIndexID(Asset);
1216 Объявляет — const bool bInVector = VectorIndex && VectorIndex->Contains(ID);
1218 Если (!IsHybridEnabled())
1220   Возвращает bInVector
1223 Возвращает bInVector && BM25Index->Contains(ID)
```

<a id="sym-321554"></a>

## UE::SemanticSearch::FHybridSearchIndex::SearchDirect

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/HybridSearchIndex.cpp, строка 1226 · function

```
void UE::SemanticSearch::FHybridSearchIndex::SearchDirect(FString QueryText,TArray<float> QueryEmbedding,int32 K,TArray<int64> IDFilter,float DistanceCutoff,FGraphEventArray * OutIndexReadEvents,TFunction<void (TArray<FHybridSearchResult> &&)> Continuation) const
```

AST · строки 1226–1615

```
1235 Объявляет — const USemanticSearchSettings* Settings = USemanticSearchSettings::Get();
1236 Объявляет — const int32 RRFk = Settings ? Settings->RRFConstant : 60;
1237 Объявляет — const int32 Oversample = Settings ? Settings->RRFOversample : 3;
1240 Объявляет — const int32 FetchK = K * Oversample;
1242 Объявляет — const bool bWantsVector = VectorIndex && QueryEmbedding.Num() > 0;
1243 Объявляет — const bool bWantsText = IsHybridEnabled() && QueryText.Len() > 0;
1245 Если (!bWantsVector && !bWantsText)
1247   Вызывает Continuation(TArray<FHybridSearchResult>{})
1248   Завершает вызов без значения
1251 Операция — struct FSearchState { TArray<FSearchResult> VectorResults; TArray<FBM25Result> TextResults; // The search try to reuse the larger buffer when doing the sort of the fusion ranking to reduce the physical page miss TArray<uint32> VectorScratch; TArray<uint32> TextScratch; TFunction<void(TArray<FHybridSearchResult>&&)> Continuation; int32 K = 0; int32 RRFk = 0; int32 NumDispatch = 0; // Populated by the first search that finished bool bFirstWasVector = false; int32 N1 = 0; TArray<FHybridSearchResult> Results; FHashTable IDTable; // Pre-created in the dispatch code below so it exists before either // continuation runs. First arriver dispatches SeedFusionTable task that calls // DispatchSubsequents() at end. Second arriver passes this in prereqs. FGraphEventRef FusionTableSeededEvent; std::atomic<int32> Pending{0}; }
1277 Операция — using FSharedState = TSharedPtr<FSearchState, ESPMode::ThreadSafe>;
1280 Объявляет — auto EmitSingleSourceResults = [](FSharedState State) { const int32 LocalK = State->K; const int32 LocalRRFk = State->RRFk; TArray<FSearchResult>& VectorResults = State->VectorResults; TArray<FBM25Result>& TextResults = State->TextResults; if (VectorResults.Num() == 0 && TextResults.Num() == 0) { State->Continuation(TArray<FHybridSearchResult>{}); return; } if (TextResults.Num() == 0) { TArray<FHybridSearchResult> Results; Results.Reserve(FMath::Min(LocalK, VectorResults.Num())); for (int32 i = 0; i < VectorResults.Num() && i < LocalK; ++i) { FHybridSearchResult R; R.ID = VectorResults[i].ID; R.VectorDistance = VectorResults[i].Distance; R.RRFScore = 1.0f / (LocalRRFk + i + 1); Results.Add(R); } State->Continuation(MoveTemp(Results)); return; } // VectorResults empty, TextResults non-empty. TArray<FHybridSearchResult> Results; Results.Reserve(FMath::Min(LocalK, TextResults.Num())); for (int32 i = 0; i < TextResults.Num() && i < LocalK; ++i) { FHybridSearchResult R; R.ID = TextResults[i].ID; R.BM25Score = TextResults[i].Score; R.RRFScore = 1.0f / (LocalRRFk + i + 1); Results.Add(R); } State->Continuation(MoveTemp(Results)); };
1324 Объявляет — auto SeedFusionTable = [](FSharedState State) { const int32 N1 = State->N1; const int32 LocalRRFk = State->RRFk; const bool bFirstIsVector = State->bFirstWasVector; // IDTable sized for exactly N1 writers const uint32 IDTableHashSize = FMath::Max(32u, FMath::RoundUpToPowerOfTwo(static_cast<uint32>(FMath::Max(N1, 1)))); State->IDTable.Clear(IDTableHashSize, static_cast<uint32>(N1)); // Reserve up to N1 + N2 in MergeAndRank (we don't know N2 here yet). // For now size to N1; MergeAndRank will grow once second arriver lands. State->Results.SetNumUninitialized(N1); if (N1 == 0) { // Nothing to do — MergeAndRank will rebuild Results from second list. State->FusionTableSeededEvent->DispatchSubsequents(); return; } constexpr int32 FusionMinBatchSize = 8192; TArray<FHybridSearchResult>& Results = State->Results; FHashTable& IDTable = State->IDTable; if (bFirstIsVector) { TArray<FSearchResult>& VectorResults = State->VectorResults; ParallelFor(TEXT("FHybridSearchIndex::SearchDirect Fusion: Seed (vector)"), N1, FusionMinBatchSize, [&Results, &IDTable, &VectorResults, LocalRRFk](int32 i) { const int64 ID = VectorResults[i].ID; FHybridSearchResult& R = Results[i]; R.ID = ID; R.VectorDistance = VectorResults[i].Distance; R.BM25Score = -1.0f; R.RRFScore = 1.0f / (LocalRRFk + i + 1); IDTable.Add_Concurrent(::GetTypeHash(ID), static_cast<uint32>(i)); }); } else { TArray<FBM25Result>& TextResults = State->TextResults; ParallelFor(TEXT("FHybridSearchIndex::SearchDirect Fusion: Seed (text)"), N1, FusionMinBatchSize, [&Results, &IDTable, &TextResults, LocalRRFk](int32 i) { const int64 ID = TextResults[i].ID; FHybridSearchResult& R = Results[i]; R.ID = ID; R.VectorDistance = -1.0f; R.BM25Score = TextResults[i].Score; R.RRFScore = 1.0f / (LocalRRFk + i + 1); IDTable.Add_Concurrent(::GetTypeHash(ID), static_cast<uint32>(i)); }); } State->FusionTableSeededEvent->DispatchSubsequents(); };
1387 Объявляет — auto MergeAndRank = [](FSharedState State) { const int32 LocalK = State->K; const int32 LocalRRFk = State->RRFk; const int32 N1 = State->N1; const bool bSecondIsVector = !State->bFirstWasVector; const int32 N2 = bSecondIsVector ? State->VectorResults.Num() : State->TextResults.Num(); // Edge case: second arriver was empty if (N2 == 0) { TArray<FHybridSearchResult>& Results = State->Results; if (Results.Num() > LocalK) { Results.SetNum(LocalK); } State->Continuation(MoveTemp(Results)); return; } TArray<FHybridSearchResult>& Results = State->Results; FHashTable& IDTable = State->IDTable; TArray<int32> MissL2Idx; MissL2Idx.SetNumUninitialized(N2); std::atomic<int32> MissCount{0}; constexpr int32 FusionMinBatchSize = 8192; // Merge result that are present for both search if (bSecondIsVector) { TArray<FSearchResult>& VectorResults = State->VectorResults; ParallelFor(TEXT("FHybridSearchIndex::SearchDirect Fusion: phase 2 (vector find)"), N2, FusionMinBatchSize, [&Results, &IDTable, &VectorResults, &MissL2Idx, &MissCount, LocalRRFk](int32 i) { const int64 ID = VectorResults[i].ID; const uint32 Key = ::GetTypeHash(ID); int32 HitIdx = -1; for (uint32 j = IDTable.First(Key); IDTable.IsValid(j); j = IDTable.Next(j)) { if (Results[j].ID == ID) { HitIdx = static_cast<int32>(j); break; } } if (HitIdx >= 0) { FHybridSearchResult& R = Results[HitIdx]; R.VectorDistance = VectorResults[i].Distance; R.RRFScore += 1.0f / (LocalRRFk + i + 1); } else { const int32 Slot = MissCount.fetch_add(1, std::memory_order_relaxed); MissL2Idx[Slot] = i; } }); } else { TArray<FBM25Result>& TextResults = State->TextResults; ParallelFor(TEXT("FHybridSearchIndex::SearchDirect Fusion: phase 2 (text find)"), N2, FusionMinBatchSize, [&Results, &IDTable, &TextResults, &MissL2Idx, &MissCount, LocalRRFk](int32 i) { const int64 ID = TextResults[i].ID; const uint32 Key = ::GetTypeHash(ID); int32 HitIdx = -1; for (uint32 j = IDTable.First(Key); IDTable.IsValid(j); j = IDTable.Next(j)) { if (Results[j].ID == ID) { HitIdx = static_cast<int32>(j); break; } } if (HitIdx >= 0) { FHybridSearchResult& R = Results[HitIdx]; R.BM25Score = TextResults[i].Score; R.RRFScore += 1.0f / (LocalRRFk + i + 1); } else { const int32 Slot = MissCount.fetch_add(1, std::memory_order_relaxed); MissL2Idx[Slot] = i; } }); } const int32 ActualMissCount = MissCount.load(std::memory_order_relaxed); Results.SetNumUninitialized(N1 + ActualMissCount); // Write the search result that are unique to the second search if (bSecondIsVector) { TArray<FSearchResult>& VectorResults = State->VectorResults; ParallelFor(TEXT("FHybridSearchIndex::SearchDirect Fusion: phase 3 (vector miss)"), ActualMissCount, FusionMinBatchSize, [&Results, &VectorResults, &MissL2Idx, N1, LocalRRFk](int32 m) { const int32 i = MissL2Idx[m]; FHybridSearchResult& R = Results[N1 + m]; R.ID = VectorResults[i].ID; R.VectorDistance = VectorResults[i].Distance; R.BM25Score = -1.0f; R.RRFScore = 1.0f / (LocalRRFk + i + 1); }); } else { TArray<FBM25Result>& TextResults = State->TextResults; ParallelFor(TEXT("FHybridSearchIndex::SearchDirect Fusion: phase 3 (text miss)"), ActualMissCount, FusionMinBatchSize, [&Results, &TextResults, &MissL2Idx, N1, LocalRRFk](int32 m) { const int32 i = MissL2Idx[m]; FHybridSearchResult& R = Results[N1 + m]; R.ID = TextResults[i].ID; R.VectorDistance = -1.0f; R.BM25Score = TextResults[i].Score; R.RRFScore = 1.0f / (LocalRRFk + i + 1); }); } // Sort descending by RRF score. Reuse the biggest buffer TArray<uint32>& FusionScratch = (State->VectorScratch.Num() >= State->TextScratch.Num()) ? State->VectorScratch : State->TextScratch; Private::RadixSort(Results, FusionScratch, [](const FHybridSearchResult& R) { return R.RRFScore; }, /*bDescending*/ true); if (Results.Num() > LocalK) { Results.SetNum(LocalK); } State->Continuation(MoveTemp(Results)); };
1532 Объявляет — FSharedState State = MakeShared<FSearchState, ESPMode::ThreadSafe>();
1533 Записывает в State->Continuation значение MoveTemp(Continuation)
1534 Записывает в State->K значение K
1535 Записывает в State->RRFk значение RRFk
1536 Записывает в State->NumDispatch значение (bWantsVector ? 1 : 0) + (bWantsText ? 1 : 0)
1539 Если (State->NumDispatch >= 2)
1541   Записывает в State->FusionTableSeededEvent значение FGraphEvent::CreateGraphEvent()
1544 Вызывает State->Pending.store(State->NumDispatch, std::memory_order_release)
1545 Объявляет — const TSharedRef<const TArray<int64>> SharedIDFilter = MakeShared<TArray<int64>>(MoveTemp(IDFilter));
1548 Объявляет — auto OnArrival = [EmitSingleSourceResults, SeedFusionTable, MergeAndRank](FSharedState State, bool bIsVector) { const int32 PrevPending = State->Pending.fetch_sub(1, std::memory_order_acq_rel); if (State->NumDispatch == 1) { // Only one source dispatched — single-source fast path, no fusion. EmitSingleSourceResults(State); return; } // NumDispatch == 2. if (PrevPending == 2) { State->bFirstWasVector = bIsVector; State->N1 = bIsVector ? State->VectorResults.Num() : State->TextResults.Num(); Private::RunOrDispatchIndexWorker( [State, SeedFusionTable]() { SeedFusionTable(State); }); } else { FGraphEventArray Prereqs; Prereqs.Add(State->FusionTableSeededEvent); Private::RunOrDispatchIndexWorker( [State, MergeAndRank]() { MergeAndRank(State); }, &Prereqs); } };
1579 Если (bWantsVector)
1581   Объявляет — FGraphEventRef VectorIndexReadEvent;
1582   Если (OutIndexReadEvents)
1584     Записывает в VectorIndexReadEvent значение FGraphEvent::CreateGraphEvent()
1585     Вызывает OutIndexReadEvents->Add(VectorIndexReadEvent)
1587   Вызывает VectorIndex->Search(QueryEmbedding, FetchK, SharedIDFilter, DistanceCutoff, State->VectorScratch, MoveTemp(VectorIndexReadEvent), [State, OnArrival](TArray<FSearchResult>&& Out) { State->VectorResults = MoveTemp(Out); OnArrival(State, /*bIsVector*/ true); })
1596 Если (bWantsText)
1598   Объявляет — FGraphEventRef BM25IndexReadEvent;
1599   Если (OutIndexReadEvents)
1601     Записывает в BM25IndexReadEvent значение FGraphEvent::CreateGraphEvent()
1602     Вызывает OutIndexReadEvents->Add(BM25IndexReadEvent)
1605   Объявляет — const int32 MinShouldMatchPercent = Settings ? Settings->BM25MinShouldMatchPercent : 75;
1606   Вызывает BM25Index->Search(QueryText, FetchK, SharedIDFilter, State->TextScratch, MoveTemp(BM25IndexReadEvent), MinShouldMatchPercent, [State, OnArrival](TArray<FBM25Result>&& Out) { State->TextResults = MoveTemp(Out); OnArrival(State, /*bIsVector*/ false); })
```

<a id="sym-321555"></a>

## UE::SemanticSearch::FHybridSearchIndex::SearchDirect::__anon490d22700b02

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/HybridSearchIndex.cpp, строка 1281 · function

```
UE::SemanticSearch::FHybridSearchIndex::SearchDirect::__anon490d22700b02(FSharedState State)
```

Лямбда AST · строки 1281–1321

```
1280 Захват лямбды — []
1282 Объявляет — const int32 LocalK = State->K;
1283 Объявляет — const int32 LocalRRFk = State->RRFk;
1284 Объявляет — TArray<FSearchResult>& VectorResults = State->VectorResults;
1285 Объявляет — TArray<FBM25Result>& TextResults = State->TextResults;
1287 Если (VectorResults.Num() == 0 && TextResults.Num() == 0)
1289   Вызывает State->Continuation(TArray<FHybridSearchResult>{})
1290   Завершает вызов без значения
1293 Если (TextResults.Num() == 0)
1295   Объявляет — TArray<FHybridSearchResult> Results;
1296   Вызывает Results.Reserve(FMath::Min(LocalK, VectorResults.Num()))
1297   Цикл — for (int32 i = 0; i < VectorResults.Num() && i < LocalK; ++i)
1299     Объявляет — FHybridSearchResult R;
1300     Записывает в R.ID значение VectorResults[i].ID
1301     Записывает в R.VectorDistance значение VectorResults[i].Distance
1302     Записывает в R.RRFScore значение 1.0f / (LocalRRFk + i + 1)
1303     Вызывает Results.Add(R)
1305   Вызывает State->Continuation(MoveTemp(Results))
1306   Завершает вызов без значения
1310 Объявляет — TArray<FHybridSearchResult> Results;
1311 Вызывает Results.Reserve(FMath::Min(LocalK, TextResults.Num()))
1312 Цикл — for (int32 i = 0; i < TextResults.Num() && i < LocalK; ++i)
1314   Объявляет — FHybridSearchResult R;
1315   Записывает в R.ID значение TextResults[i].ID
1316   Записывает в R.BM25Score значение TextResults[i].Score
1317   Записывает в R.RRFScore значение 1.0f / (LocalRRFk + i + 1)
1318   Вызывает Results.Add(R)
1320 Вызывает State->Continuation(MoveTemp(Results))
```

<a id="sym-321556"></a>

## UE::SemanticSearch::FHybridSearchIndex::SearchDirect::__anon490d22700c02

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/HybridSearchIndex.cpp, строка 1325 · function

```
UE::SemanticSearch::FHybridSearchIndex::SearchDirect::__anon490d22700c02(FSharedState State)
```

Лямбда AST · строки 1325–1384

```
1324 Захват лямбды — []
1326 Объявляет — const int32 N1 = State->N1;
1327 Объявляет — const int32 LocalRRFk = State->RRFk;
1328 Объявляет — const bool bFirstIsVector = State->bFirstWasVector;
1331 Объявляет — const uint32 IDTableHashSize = FMath::Max(32u, FMath::RoundUpToPowerOfTwo(static_cast<uint32>(FMath::Max(N1, 1))));
1332 Вызывает State->IDTable.Clear(IDTableHashSize, static_cast<uint32>(N1))
1336 Вызывает State->Results.SetNumUninitialized(N1)
1338 Если (N1 == 0)
1341   Вызывает State->FusionTableSeededEvent->DispatchSubsequents()
1342   Завершает вызов без значения
1345 Объявляет — constexpr int32 FusionMinBatchSize = 8192;
1347 Объявляет — TArray<FHybridSearchResult>& Results = State->Results;
1348 Объявляет — FHashTable& IDTable = State->IDTable;
1350 Если (bFirstIsVector)
1352   Объявляет — TArray<FSearchResult>& VectorResults = State->VectorResults;
1353   Вызывает ParallelFor(TEXT("FHybridSearchIndex::SearchDirect Fusion: Seed (vector)"), N1, FusionMinBatchSize, [&Results, &IDTable, &VectorResults, LocalRRFk](int32 i) { const int64 ID = VectorResults[i].ID; FHybridSearchResult& R = Results[i]; R.ID = ID; R.VectorDistance = VectorResults[i].Distance; R.BM25Score = -1.0f; R.RRFScore = 1.0f / (LocalRRFk + i + 1); IDTable.Add_Concurrent(::GetTypeHash(ID), static_cast<uint32>(i)); })
1366 Иначе
1368   Объявляет — TArray<FBM25Result>& TextResults = State->TextResults;
1369   Вызывает ParallelFor(TEXT("FHybridSearchIndex::SearchDirect Fusion: Seed (text)"), N1, FusionMinBatchSize, [&Results, &IDTable, &TextResults, LocalRRFk](int32 i) { const int64 ID = TextResults[i].ID; FHybridSearchResult& R = Results[i]; R.ID = ID; R.VectorDistance = -1.0f; R.BM25Score = TextResults[i].Score; R.RRFScore = 1.0f / (LocalRRFk + i + 1); IDTable.Add_Concurrent(::GetTypeHash(ID), static_cast<uint32>(i)); })
1383 Вызывает State->FusionTableSeededEvent->DispatchSubsequents()
```

<a id="sym-321557"></a>

## UE::SemanticSearch::FHybridSearchIndex::SearchDirect::__anon490d22700c02::__anon490d22700d02

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/HybridSearchIndex.cpp, строка 1356 · function

```
UE::SemanticSearch::FHybridSearchIndex::SearchDirect::__anon490d22700c02::__anon490d22700d02(int32 i)
```

Лямбда AST · строки 1356–1364

```
1355 Захват лямбды — [&Results, &IDTable, &VectorResults, LocalRRFk]
1357 Объявляет — const int64 ID = VectorResults[i].ID;
1358 Объявляет — FHybridSearchResult& R = Results[i];
1359 Записывает в R.ID значение ID
1360 Записывает в R.VectorDistance значение VectorResults[i].Distance
1361 Записывает в R.BM25Score значение -1.0f
1362 Записывает в R.RRFScore значение 1.0f / (LocalRRFk + i + 1)
1363 Вызывает IDTable.Add_Concurrent(::GetTypeHash(ID), static_cast<uint32>(i))
```

<a id="sym-321558"></a>

## UE::SemanticSearch::FHybridSearchIndex::SearchDirect::__anon490d22700c02::__anon490d22700e02

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/HybridSearchIndex.cpp, строка 1372 · function

```
UE::SemanticSearch::FHybridSearchIndex::SearchDirect::__anon490d22700c02::__anon490d22700e02(int32 i)
```

Лямбда AST · строки 1372–1380

```
1371 Захват лямбды — [&Results, &IDTable, &TextResults, LocalRRFk]
1373 Объявляет — const int64 ID = TextResults[i].ID;
1374 Объявляет — FHybridSearchResult& R = Results[i];
1375 Записывает в R.ID значение ID
1376 Записывает в R.VectorDistance значение -1.0f
1377 Записывает в R.BM25Score значение TextResults[i].Score
1378 Записывает в R.RRFScore значение 1.0f / (LocalRRFk + i + 1)
1379 Вызывает IDTable.Add_Concurrent(::GetTypeHash(ID), static_cast<uint32>(i))
```

<a id="sym-321559"></a>

## UE::SemanticSearch::FHybridSearchIndex::SearchDirect::__anon490d22700f02

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/HybridSearchIndex.cpp, строка 1388 · function

```
UE::SemanticSearch::FHybridSearchIndex::SearchDirect::__anon490d22700f02(FSharedState State)
```

Лямбда AST · строки 1388–1530

```
1387 Захват лямбды — []
1389 Объявляет — const int32 LocalK = State->K;
1390 Объявляет — const int32 LocalRRFk = State->RRFk;
1391 Объявляет — const int32 N1 = State->N1;
1392 Объявляет — const bool bSecondIsVector = !State->bFirstWasVector;
1393 Объявляет — const int32 N2 = bSecondIsVector ? State->VectorResults.Num() : State->TextResults.Num();
1396 Если (N2 == 0)
1398   Объявляет — TArray<FHybridSearchResult>& Results = State->Results;
1399   Если (Results.Num() > LocalK)
1401     Вызывает Results.SetNum(LocalK)
1403   Вызывает State->Continuation(MoveTemp(Results))
1404   Завершает вызов без значения
1408 Объявляет — TArray<FHybridSearchResult>& Results = State->Results;
1409 Объявляет — FHashTable& IDTable = State->IDTable;
1411 Объявляет — TArray<int32> MissL2Idx;
1412 Вызывает MissL2Idx.SetNumUninitialized(N2)
1413 Объявляет — std::atomic<int32> MissCount{0};
1415 Объявляет — constexpr int32 FusionMinBatchSize = 8192;
1418 Если (bSecondIsVector)
1420   Объявляет — TArray<FSearchResult>& VectorResults = State->VectorResults;
1421   Вызывает ParallelFor(TEXT("FHybridSearchIndex::SearchDirect Fusion: phase 2 (vector find)"), N2, FusionMinBatchSize, [&Results, &IDTable, &VectorResults, &MissL2Idx, &MissCount, LocalRRFk](int32 i) { const int64 ID = VectorResults[i].ID; const uint32 Key = ::GetTypeHash(ID); int32 HitIdx = -1; for (uint32 j = IDTable.First(Key); IDTable.IsValid(j); j = IDTable.Next(j)) { if (Results[j].ID == ID) { HitIdx = static_cast<int32>(j); break; } } if (HitIdx >= 0) { FHybridSearchResult& R = Results[HitIdx]; R.VectorDistance = VectorResults[i].Distance; R.RRFScore += 1.0f / (LocalRRFk + i + 1); } else { const int32 Slot = MissCount.fetch_add(1, std::memory_order_relaxed); MissL2Idx[Slot] = i; } })
1449 Иначе
1451   Объявляет — TArray<FBM25Result>& TextResults = State->TextResults;
1452   Вызывает ParallelFor(TEXT("FHybridSearchIndex::SearchDirect Fusion: phase 2 (text find)"), N2, FusionMinBatchSize, [&Results, &IDTable, &TextResults, &MissL2Idx, &MissCount, LocalRRFk](int32 i) { const int64 ID = TextResults[i].ID; const uint32 Key = ::GetTypeHash(ID); int32 HitIdx = -1; for (uint32 j = IDTable.First(Key); IDTable.IsValid(j); j = IDTable.Next(j)) { if (Results[j].ID == ID) { HitIdx = static_cast<int32>(j); break; } } if (HitIdx >= 0) { FHybridSearchResult& R = Results[HitIdx]; R.BM25Score = TextResults[i].Score; R.RRFScore += 1.0f / (LocalRRFk + i + 1); } else { const int32 Slot = MissCount.fetch_add(1, std::memory_order_relaxed); MissL2Idx[Slot] = i; } })
1483 Объявляет — const int32 ActualMissCount = MissCount.load(std::memory_order_relaxed);
1484 Вызывает Results.SetNumUninitialized(N1 + ActualMissCount)
1487 Если (bSecondIsVector)
1489   Объявляет — TArray<FSearchResult>& VectorResults = State->VectorResults;
1490   Вызывает ParallelFor(TEXT("FHybridSearchIndex::SearchDirect Fusion: phase 3 (vector miss)"), ActualMissCount, FusionMinBatchSize, [&Results, &VectorResults, &MissL2Idx, N1, LocalRRFk](int32 m) { const int32 i = MissL2Idx[m]; FHybridSearchResult& R = Results[N1 + m]; R.ID = VectorResults[i].ID; R.VectorDistance = VectorResults[i].Distance; R.BM25Score = -1.0f; R.RRFScore = 1.0f / (LocalRRFk + i + 1); })
1502 Иначе
1504   Объявляет — TArray<FBM25Result>& TextResults = State->TextResults;
1505   Вызывает ParallelFor(TEXT("FHybridSearchIndex::SearchDirect Fusion: phase 3 (text miss)"), ActualMissCount, FusionMinBatchSize, [&Results, &TextResults, &MissL2Idx, N1, LocalRRFk](int32 m) { const int32 i = MissL2Idx[m]; FHybridSearchResult& R = Results[N1 + m]; R.ID = TextResults[i].ID; R.VectorDistance = -1.0f; R.BM25Score = TextResults[i].Score; R.RRFScore = 1.0f / (LocalRRFk + i + 1); })
1519 Объявляет — TArray<uint32>& FusionScratch = (State->VectorScratch.Num() >= State->TextScratch.Num()) ? State->VectorScratch : State->TextScratch;
1522 Вызывает Private::RadixSort(Results, FusionScratch, [](const FHybridSearchResult& R) { return R.RRFScore; }, /*bDescending*/ true)
1524 Если (Results.Num() > LocalK)
1526   Вызывает Results.SetNum(LocalK)
1529 Вызывает State->Continuation(MoveTemp(Results))
```

<a id="sym-321560"></a>

## UE::SemanticSearch::FHybridSearchIndex::SearchDirect::__anon490d22700f02::__anon490d22701002

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/HybridSearchIndex.cpp, строка 1424 · function

```
UE::SemanticSearch::FHybridSearchIndex::SearchDirect::__anon490d22700f02::__anon490d22701002(int32 i)
```

Лямбда AST · строки 1424–1447

```
1423 Захват лямбды — [&Results, &IDTable, &VectorResults, &MissL2Idx, &MissCount, LocalRRFk]
1425 Объявляет — const int64 ID = VectorResults[i].ID;
1426 Объявляет — const uint32 Key = ::GetTypeHash(ID);
1427 Объявляет — int32 HitIdx = -1;
1428 Цикл — for (uint32 j = IDTable.First(Key); IDTable.IsValid(j); j = IDTable.Next(j))
1430   Если (Results[j].ID == ID)
1432     Записывает в HitIdx значение static_cast<int32>(j)
1433     Выходит из ближайшего цикла или switch — break;
1436 Если (HitIdx >= 0)
1438   Объявляет — FHybridSearchResult& R = Results[HitIdx];
1439   Записывает в R.VectorDistance значение VectorResults[i].Distance
1440   Обновляет R.RRFScore операцией += с 1.0f / (LocalRRFk + i + 1)
1442 Иначе
1444   Объявляет — const int32 Slot = MissCount.fetch_add(1, std::memory_order_relaxed);
1445   Записывает в MissL2Idx[Slot] значение i
```

<a id="sym-321561"></a>

## UE::SemanticSearch::FHybridSearchIndex::SearchDirect::__anon490d22700f02::__anon490d22701102

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/HybridSearchIndex.cpp, строка 1455 · function

```
UE::SemanticSearch::FHybridSearchIndex::SearchDirect::__anon490d22700f02::__anon490d22701102(int32 i)
```

Лямбда AST · строки 1455–1478

```
1454 Захват лямбды — [&Results, &IDTable, &TextResults, &MissL2Idx, &MissCount, LocalRRFk]
1456 Объявляет — const int64 ID = TextResults[i].ID;
1457 Объявляет — const uint32 Key = ::GetTypeHash(ID);
1458 Объявляет — int32 HitIdx = -1;
1459 Цикл — for (uint32 j = IDTable.First(Key); IDTable.IsValid(j); j = IDTable.Next(j))
1461   Если (Results[j].ID == ID)
1463     Записывает в HitIdx значение static_cast<int32>(j)
1464     Выходит из ближайшего цикла или switch — break;
1467 Если (HitIdx >= 0)
1469   Объявляет — FHybridSearchResult& R = Results[HitIdx];
1470   Записывает в R.BM25Score значение TextResults[i].Score
1471   Обновляет R.RRFScore операцией += с 1.0f / (LocalRRFk + i + 1)
1473 Иначе
1475   Объявляет — const int32 Slot = MissCount.fetch_add(1, std::memory_order_relaxed);
1476   Записывает в MissL2Idx[Slot] значение i
```

<a id="sym-321562"></a>

## UE::SemanticSearch::FHybridSearchIndex::SearchDirect::__anon490d22700f02::__anon490d22701202

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/HybridSearchIndex.cpp, строка 1493 · function

```
UE::SemanticSearch::FHybridSearchIndex::SearchDirect::__anon490d22700f02::__anon490d22701202(int32 m)
```

Лямбда AST · строки 1493–1500

```
1492 Захват лямбды — [&Results, &VectorResults, &MissL2Idx, N1, LocalRRFk]
1494 Объявляет — const int32 i = MissL2Idx[m];
1495 Объявляет — FHybridSearchResult& R = Results[N1 + m];
1496 Записывает в R.ID значение VectorResults[i].ID
1497 Записывает в R.VectorDistance значение VectorResults[i].Distance
1498 Записывает в R.BM25Score значение -1.0f
1499 Записывает в R.RRFScore значение 1.0f / (LocalRRFk + i + 1)
```

<a id="sym-321563"></a>

## UE::SemanticSearch::FHybridSearchIndex::SearchDirect::__anon490d22700f02::__anon490d22701302

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/HybridSearchIndex.cpp, строка 1508 · function

```
UE::SemanticSearch::FHybridSearchIndex::SearchDirect::__anon490d22700f02::__anon490d22701302(int32 m)
```

Лямбда AST · строки 1508–1515

```
1507 Захват лямбды — [&Results, &TextResults, &MissL2Idx, N1, LocalRRFk]
1509 Объявляет — const int32 i = MissL2Idx[m];
1510 Объявляет — FHybridSearchResult& R = Results[N1 + m];
1511 Записывает в R.ID значение TextResults[i].ID
1512 Записывает в R.VectorDistance значение -1.0f
1513 Записывает в R.BM25Score значение TextResults[i].Score
1514 Записывает в R.RRFScore значение 1.0f / (LocalRRFk + i + 1)
```

<a id="sym-321564"></a>

## UE::SemanticSearch::FHybridSearchIndex::SearchDirect::__anon490d22700f02::__anon490d22701402

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/HybridSearchIndex.cpp, строка 1522 · function

```
UE::SemanticSearch::FHybridSearchIndex::SearchDirect::__anon490d22700f02::__anon490d22701402(const FHybridSearchResult& R)
```

Лямбда AST · строки 1522–1522

```
1522 Захват лямбды — []
1522 Возвращает R.RRFScore
```

<a id="sym-321565"></a>

## UE::SemanticSearch::FHybridSearchIndex::SearchDirect::__anon490d22701502

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/HybridSearchIndex.cpp, строка 1549 · function

```
UE::SemanticSearch::FHybridSearchIndex::SearchDirect::__anon490d22701502(FSharedState State, bool bIsVector)
```

Лямбда AST · строки 1549–1576

```
1548 Захват лямбды — [EmitSingleSourceResults, SeedFusionTable, MergeAndRank]
1550 Объявляет — const int32 PrevPending = State->Pending.fetch_sub(1, std::memory_order_acq_rel);
1552 Если (State->NumDispatch == 1)
1555   Вызывает EmitSingleSourceResults(State)
1556   Завершает вызов без значения
1560 Если (PrevPending == 2)
1562   Записывает в State->bFirstWasVector значение bIsVector
1563   Записывает в State->N1 значение bIsVector ? State->VectorResults.Num() : State->TextResults.Num()
1565   Вызывает Private::RunOrDispatchIndexWorker( [State, SeedFusionTable]() { SeedFusionTable(State); })
1568 Иначе
1570   Объявляет — FGraphEventArray Prereqs;
1571   Вызывает Prereqs.Add(State->FusionTableSeededEvent)
1572   Вызывает Private::RunOrDispatchIndexWorker( [State, MergeAndRank]() { MergeAndRank(State); }, &Prereqs)
```

<a id="sym-321566"></a>

## UE::SemanticSearch::FHybridSearchIndex::SearchDirect::__anon490d22701502::__anon490d22701602

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/HybridSearchIndex.cpp, строка 1566 · function

```
UE::SemanticSearch::FHybridSearchIndex::SearchDirect::__anon490d22701502::__anon490d22701602()
```

Лямбда AST · строки 1566–1566

```
1566 Захват лямбды — [State, SeedFusionTable]
1566 Вызывает SeedFusionTable(State)
```

<a id="sym-321567"></a>

## UE::SemanticSearch::FHybridSearchIndex::SearchDirect::__anon490d22701502::__anon490d22701702

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/HybridSearchIndex.cpp, строка 1573 · function

```
UE::SemanticSearch::FHybridSearchIndex::SearchDirect::__anon490d22701502::__anon490d22701702()
```

Лямбда AST · строки 1573–1573

```
1573 Захват лямбды — [State, MergeAndRank]
1573 Вызывает MergeAndRank(State)
```

<a id="sym-321568"></a>

## UE::SemanticSearch::FHybridSearchIndex::SearchDirect::__anon490d22701802

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/HybridSearchIndex.cpp, строка 1590 · function

```
UE::SemanticSearch::FHybridSearchIndex::SearchDirect::__anon490d22701802(TArray<FSearchResult>&& Out)
```

Лямбда AST · строки 1590–1593

```
1589 Захват лямбды — [State, OnArrival]
1591 Записывает в State->VectorResults значение MoveTemp(Out)
1592 Вызывает OnArrival(State, /*bIsVector*/ true)
```

<a id="sym-321569"></a>

## UE::SemanticSearch::FHybridSearchIndex::SearchDirect::__anon490d22701902

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/HybridSearchIndex.cpp, строка 1610 · function

```
UE::SemanticSearch::FHybridSearchIndex::SearchDirect::__anon490d22701902(TArray<FBM25Result>&& Out)
```

Лямбда AST · строки 1610–1613

```
1609 Захват лямбды — [State, OnArrival]
1611 Записывает в State->TextResults значение MoveTemp(Out)
1612 Вызывает OnArrival(State, /*bIsVector*/ false)
```

<a id="sym-321570"></a>

## UE::SemanticSearch::FHybridSearchIndex::GetCodebookPath

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/HybridSearchIndex.cpp, строка 1617 · function

```
FString UE::SemanticSearch::FHybridSearchIndex::GetCodebookPath(ESemanticSearchIndexType Type)
```

AST · строки 1617–1625

```
1619 Объявляет — const FString Filename = GetCodebookFilename(Type);
1620 Если (Filename.IsEmpty())
1622   Возвращает FString()
1624 Возвращает FPaths::ProjectConfigDir() / TEXT("SemanticSearch") / Filename
```

<a id="sym-321571"></a>

## UE::SemanticSearch::FHybridSearchIndex::SerializeIndexForSave

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/HybridSearchIndex.cpp, строка 1627 · function

```
TArray64<uint8> UE::SemanticSearch::FHybridSearchIndex::SerializeIndexForSave(const TMap<int64,FIoHash> & PackageHashes) const
```

AST · строки 1627–1679

```
1629 Объявляет — TArray64<uint8> FileData;
1630 Объявляет — FMemoryWriter64 Ar(FileData);
1632 Объявляет — uint32 WriteMagic = FHybridIndexHeader::Magic;
1633 Объявляет — uint32 WriteVersion = FHybridIndexHeader::Version;
1634 Операция — Ar << WriteMagic << WriteVersion
1636 Объявляет — bool bWriteInitialized = bInitialized.load(std::memory_order_relaxed);
1637 Операция — Ar << bWriteInitialized
1640 Объявляет — const bool bInit = bInitialized.load(std::memory_order_relaxed);
1642 Объявляет — const USemanticSearchSettings* Settings = USemanticSearchSettings::Get();
1643 Объявляет — uint8 IndexType = (bInit && VectorIndex && Settings) ? static_cast<uint8>(Settings->IndexType) : static_cast<uint8>(ESemanticSearchIndexType::Flat);
1646 Операция — Ar << IndexType
1648 Объявляет — FIoHash CodebookHash;
1649 Если (bInit && VectorIndex && VectorIndex->SupportsQuantization() && VectorIndex->IsTrained())
1651   Записывает в CodebookHash значение static_cast<IQuantizedVectorIndex*>(VectorIndex.Get())->GetCodebookHash()
1653 Операция — Ar << CodebookHash
1656 Если (bInit && VectorIndex)
1658   Объявляет — int32 VectorDim = VectorIndex->GetDimension();
1659   Объявляет — TArray<uint8> VectorData = VectorIndex->Serialize();
1660   Операция — Ar << VectorDim
1661   Операция — Ar << VectorData
1663 Иначе
1665   Объявляет — int32 VectorDim = 0;
1666   Объявляет — TArray<uint8> VectorData;
1667   Операция — Ar << VectorDim
1668   Операция — Ar << VectorData
1672 Вызывает BM25Index->Serialize(Ar)
1675 Объявляет — TMap<int64, FIoHash> PackageHashesCopy = PackageHashes;
1676 Операция — Ar << PackageHashesCopy
1678 Возвращает FileData
```

<a id="sym-321572"></a>

## UE::SemanticSearch::FHybridSearchIndex::SerializePreProcessorFailedForSave

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/HybridSearchIndex.cpp, строка 1681 · function

```
TArray64<uint8> UE::SemanticSearch::FHybridSearchIndex::SerializePreProcessorFailedForSave() const
```

AST · строки 1681–1690

```
1683 Объявляет — TArray<int64> Array = PreProcessorFailedAssets.Array();
1685 Объявляет — TArray64<uint8> FileData;
1686 Объявляет — FMemoryWriter64 Ar(FileData);
1687 Операция — Ar << Array
1689 Возвращает FileData
```

<a id="sym-321573"></a>

## UE::SemanticSearch::FHybridSearchIndex::WriteBytesToFile

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/HybridSearchIndex.cpp, строка 1692 · function

```
void UE::SemanticSearch::FHybridSearchIndex::WriteBytesToFile(const FString & FilePath,TArray64<uint8> Bytes)
```

AST · строки 1692–1709

```
1694 Объявляет — FString Directory = FPaths::GetPath(FilePath);
1695 Вызывает IFileManager::Get().MakeDirectory(*Directory, /*bTree=*/true)
1697 Объявляет — TUniquePtr<FArchive> Writer(IFileManager::Get().CreateFileWriter(*FilePath));
1698 Если (!Writer)
1700   Вызывает UE_LOGF(LogSemanticSearch, Warning, "Failed to open semantic-search file for write: %ls", *FilePath)
1701   Завершает вызов без значения
1704 Вызывает Writer->Serialize(Bytes.GetData(), Bytes.Num())
1705 Если (!Writer->Close())
1707   Вызывает UE_LOGF(LogSemanticSearch, Warning, "Failed to write semantic-search file: %ls", *FilePath)
```

<a id="sym-321574"></a>

## UE::SemanticSearch::FHybridSearchIndex::LoadPreProcessorFailedFromFile

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/HybridSearchIndex.cpp, строка 1711 · function

```
void UE::SemanticSearch::FHybridSearchIndex::LoadPreProcessorFailedFromFile(const FString & FilePath)
```

AST · строки 1711–1744

```
1714 Если (!IFileManager::Get().FileExists(*FilePath))
1716   Вызывает PreProcessorFailedAssets.Empty()
1717   Завершает вызов без значения
1720 Объявляет — TArray<uint8> FileData;
1721 Если (!FFileHelper::LoadFileToArray(FileData, *FilePath))
1723   Вызывает UE_LOGF(LogSemanticSearch, Warning, "Failed to read pre-processor failed sidecar file: %ls", *FilePath)
1724   Вызывает PreProcessorFailedAssets.Empty()
1725   Завершает вызов без значения
1728 Объявляет — FMemoryReader Ar(FileData);
1729 Объявляет — TArray<int64> Array;
1730 Операция — Ar << Array
1731 Если (Ar.IsError())
1733   Вызывает UE_LOGF(LogSemanticSearch, Warning, "Pre-processor failed sidecar file is corrupt, ignoring: %ls", *FilePath)
1734   Вызывает PreProcessorFailedAssets.Empty()
1735   Завершает вызов без значения
1738 Вызывает PreProcessorFailedAssets.Empty(Array.Num())
1739 Перебор — for (int64 ID : Array)
1741   Вызывает PreProcessorFailedAssets.Add(ID)
1743 Вызывает UpdateCachedStats()
```

<a id="sym-321575"></a>

## UE::SemanticSearch::FHybridSearchIndex::LoadFromFile

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/HybridSearchIndex.cpp, строка 1746 · function

```
bool UE::SemanticSearch::FHybridSearchIndex::LoadFromFile(const FString & FilePath,TMap<int64,FIoHash> & OutPackageHashes)
```

AST · строки 1746–1856

```
1748 Если (!FPaths::FileExists(FilePath))
1750   Возвращает false
1753 Объявляет — TUniquePtr<FArchive> ArPtr(IFileManager::Get().CreateFileReader(*FilePath));
1754 Если (!ArPtr)
1756   Возвращает false
1758 Объявляет — FArchive& Ar = *ArPtr;
1760 Объявляет — uint32 Magic = 0;
1761 Объявляет — uint32 Version = 0;
1762 Операция — Ar << Magic << Version
1763 Если (Magic != FHybridIndexHeader::Magic || Version != FHybridIndexHeader::Version)
1765   Возвращает false
1769 Объявляет — bool bLoadedInitialized = false;
1770 Операция — Ar << bLoadedInitialized
1772 Объявляет — uint8 IndexType = 0;
1773 Операция — Ar << IndexType
1775 Объявляет — FIoHash SavedCodebookHash;
1776 Операция — Ar << SavedCodebookHash
1778 Объявляет — int32 VectorDim = 0;
1779 Объявляет — TArray<uint8> VectorData;
1780 Операция — Ar << VectorDim
1781 Операция — Ar << VectorData
1783 Если (Ar.IsError())
1785   Возвращает false
1788 Объявляет — TSharedPtr<IVectorIndex> LoadedVectorIndex;
1789 Если (bLoadedInitialized && VectorDim > 0 && VectorData.Num() > 0)
1791   Объявляет — const USemanticSearchSettings* Settings = USemanticSearchSettings::Get();
1792   Объявляет — const ESemanticSearchIndexType SavedType = static_cast<ESemanticSearchIndexType>(IndexType);
1793   Объявляет — const ESemanticSearchIndexType CurrentType = Settings ? Settings->IndexType : ESemanticSearchIndexType::Flat;
1795   Если (SavedType != CurrentType)
1797     Вызывает UE_LOGF(LogSemanticSearch, Warning, "Saved index type (%d) does not match current settings (%d), discarding", IndexType, static_cast<uint8>(CurrentType))
1799     Возвращает false
1803   Если (SavedType != ESemanticSearchIndexType::Flat && SavedCodebookHash != FIoHash())
1805     Объявляет — const FString CodebookPath = GetCodebookPath(SavedType);
1806     Объявляет — TArray<uint8> CodebookData;
1807     Если (FFileHelper::LoadFileToArray(CodebookData, *CodebookPath))
1809       Объявляет — TSharedPtr<IVectorIndex> TempIndex = DeserializeCodebook(SavedType, CodebookData, VectorDim);
1810       Если (TempIndex && TempIndex->SupportsQuantization())
1812         Объявляет — FIoHash CurrentCodebookHash = static_cast<IQuantizedVectorIndex*>(TempIndex.Get())->GetCodebookHash();
1813         Если (SavedCodebookHash != CurrentCodebookHash)
1815           Вызывает UE_LOGF(LogSemanticSearch, Warning, "Saved index codebook hash does not match current codebook, discarding saved index")
1817           Возвращает false
1823   Записывает в LoadedVectorIndex значение DeserializeVectorIndex(SavedType, VectorData, VectorDim)
1825   Если (!LoadedVectorIndex)
1827     Возвращает false
1832 Объявляет — TUniquePtr<FBM25Index> LoadedBM25 = FBM25Index::Deserialize(Ar);
1833 Если (!LoadedBM25)
1835   Возвращает false
1839 Объявляет — TMap<int64, FIoHash> LoadedHashes;
1840 Операция — Ar << LoadedHashes
1842 Если (Ar.IsError())
1844   Возвращает false
1848 Вызывает bInitialized.store(bLoadedInitialized, std::memory_order_release)
1849 Записывает в VectorIndex значение MoveTemp(LoadedVectorIndex)
1850 Записывает в BM25Index значение MoveTemp(LoadedBM25)
1851 Записывает в OutPackageHashes значение MoveTemp(LoadedHashes)
1853 Вызывает UpdateCachedStats()
1855 Возвращает true
```

<a id="sym-321576"></a>

## UE::SemanticSearch::Private::ShouldForceSequentialIndexWorker

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/Implementations/SemanticSearchImplementationUtils.cpp, строка 67 · function

```
bool UE::SemanticSearch::Private::ShouldForceSequentialIndexWorker()
```

AST · строки 67–70

```
69 Возвращает CVarForceSequentialIndexWorker.GetValueOnAnyThread() != 0
```

<a id="sym-321577"></a>

## UE::SemanticSearch::Private::ShouldKeepParallelFor

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/Implementations/SemanticSearchImplementationUtils.cpp, строка 72 · function

```
bool UE::SemanticSearch::Private::ShouldKeepParallelFor()
```

AST · строки 72–75

```
74 Возвращает CVarKeepParallelFor.GetValueOnAnyThread() != 0
```

<a id="sym-321578"></a>

## UE::SemanticSearch::Private::GetSearchParallelForFlags

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/Implementations/SemanticSearchImplementationUtils.cpp, строка 77 · function

```
EParallelForFlags UE::SemanticSearch::Private::GetSearchParallelForFlags(EParallelForFlags BaseFlags)
```

AST · строки 77–84

```
79 Если (!ShouldKeepParallelFor())
81   Обновляет BaseFlags операцией |= с EParallelForFlags::ForceSingleThread
83 Возвращает BaseFlags
```

<a id="sym-321579"></a>

## UE::SemanticSearch::Private::RunOrDispatchIndexWorker

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/Implementations/SemanticSearchImplementationUtils.cpp, строка 86 · function

```
void UE::SemanticSearch::Private::RunOrDispatchIndexWorker(TUniqueFunction<void ()> Body,const FGraphEventArray * Prereqs,ENamedThreads::Type DesiredThread)
```

AST · строки 86–103

```
91 Если (ShouldForceSequentialIndexWorker())
93   Вызывает Body()
95 Иначе
97   Вызывает FFunctionGraphTask::CreateAndDispatchWhenReady( MoveTemp(Body), TStatId{}, Prereqs, DesiredThread)
```

<a id="sym-321580"></a>

## UE::SemanticSearch::Private::ShouldForceSequentialIndexWorker

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/Implementations/SemanticSearchImplementationUtils.h, строка 36 · prototype

```
bool UE::SemanticSearch::Private::ShouldForceSequentialIndexWorker()
```

[Разбор связанной реализации](symbols-0322.md#sym-321576)

Комментарий исходника

```
Returns true while SemanticSearch.ForceSequentialSemanticSearchIndexWorker is non-zero.
```

<a id="sym-321581"></a>

## UE::SemanticSearch::Private::ShouldKeepParallelFor

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/Implementations/SemanticSearchImplementationUtils.h, строка 39 · prototype

```
bool UE::SemanticSearch::Private::ShouldKeepParallelFor()
```

[Разбор связанной реализации](symbols-0322.md#sym-321577)

Комментарий исходника

```
Returns true while SemanticSearch.KeepParallelFor is non-zero (the default).
```

<a id="sym-321582"></a>

## UE::SemanticSearch::Private::GetSearchParallelForFlags

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/Implementations/SemanticSearchImplementationUtils.h, строка 46 · prototype

```
EParallelForFlags UE::SemanticSearch::Private::GetSearchParallelForFlags(EParallelForFlags BaseFlags=EParallelForFlags::None)
```

[Разбор связанной реализации](symbols-0322.md#sym-321578)

Комментарий исходника

```
Returns BaseFlags with EParallelForFlags::ForceSingleThread OR'd in when
SemanticSearch.KeepParallelFor is off. Use at every ParallelFor call site
in the search path so the CVar can flatten the trace.
```

<a id="sym-321583"></a>

## UE::SemanticSearch::Private::RunOrDispatchIndexWorker

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/Implementations/SemanticSearchImplementationUtils.h, строка 56 · prototype

```
void UE::SemanticSearch::Private::RunOrDispatchIndexWorker(TUniqueFunction<void ()> Body,const FGraphEventArray * Prereqs=nullptr,ENamedThreads::Type DesiredThread=ENamedThreads::AnyBackgroundHiPriTask)
```

[Разбор связанной реализации](symbols-0322.md#sym-321579)

Комментарий исходника

```
Either runs Body inline (when SemanticSearch.ForceSequentialSemanticSearchIndexWorker
is non-zero) or dispatches it onto the task graph with the supplied prereqs.

In force-sequential mode Prereqs is ignored by design: upstream stages have
already run synchronously on the calling thread, so the dependency is
trivially satisfied.
```

<a id="sym-321584"></a>

## UE::SemanticSearch::Private::RadixSort

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/Implementations/SemanticSearchImplementationUtils.h, строка 81 · function

```
void UE::SemanticSearch::Private::RadixSort(TArray<TItem> & InOut,TArray<uint32> & Scratch,auto KeyAccessor,bool bDescending=false)
```

AST · строки 81–237

```
86 Операция — static_assert(std::is_trivially_copyable_v<TItem>, "RadixSort scatters items via byte copy. TItem must be trivially copyable.");
88 Операция — static_assert(std::is_trivially_destructible_v<TItem>, "RadixSort overwrites items via byte copy without running destructors. " "TItem must be trivially destructible.");
94 Операция — static_assert(alignof(TItem) <= 16, "RadixSort's ItemsScratch region is 16-byte aligned. " "TItem alignof exceeds that — extend the layout to add padding.");
98 Объявляет — const int32 N = InOut.Num();
100 Объявляет — constexpr int32 RadixThreshold = 1024;
101 Если (N < RadixThreshold)
103   Если (bDescending)
105     Вызывает InOut.Sort([&KeyAccessor](const TItem& A, const TItem& B) { return KeyAccessor(A) > KeyAccessor(B); })
110   Иначе
112     Вызывает InOut.Sort([&KeyAccessor](const TItem& A, const TItem& B) { return KeyAccessor(A) < KeyAccessor(B); })
117   Завершает вызов без значения
122 Объявляет — const int32 NumWorkers = FMath::Max(1, static_cast<int32>(LowLevelTasks::FScheduler::Get().GetNumWorkers()));
123 Объявляет — const int32 StripeSize = FMath::Max(8192, FMath::DivideAndRoundUp(N, NumWorkers));
124 Объявляет — const int32 NumStripes = FMath::Max(1, FMath::DivideAndRoundUp(N, StripeSize));
129 Объявляет — const size_t ItemUInt32CountWide = (static_cast<size_t>(N) * sizeof(TItem) + sizeof(uint32) - 1) / sizeof(uint32);
131 Объявляет — const size_t RequiredScratchSizeWide = static_cast<size_t>(256) * static_cast<size_t>(NumStripes) + ItemUInt32CountWide;
133 Вызывает checkf(RequiredScratchSizeWide <= static_cast<size_t>(MAX_int32), TEXT("RadixSort scratch size %llu uint32s exceeds int32 (N=%d, sizeof(TItem)=%llu, NumStripes=%d)."), static_cast<uint64>(RequiredScratchSizeWide), N, static_cast<uint64>(sizeof(TItem)), NumStripes)
139 Объявляет — const int32 ItemUInt32Count = static_cast<int32>(ItemUInt32CountWide);
140 Объявляет — const int32 RequiredScratchSize = static_cast<int32>(RequiredScratchSizeWide);
141 Вызывает Scratch.SetNumUninitialized(RequiredScratchSize, EAllowShrinking::No)
142 Объявляет — const TArrayView<uint32> ScratchView(Scratch);
143 Объявляет — TArrayView<uint32> LocalCounts = ScratchView.Slice(0, 256 * NumStripes);
147 Объявляет — TItem* const ItemsScratchPtr = reinterpret_cast<TItem*>(Scratch.GetData() + 256 * NumStripes);
150 Объявляет — TItem* SrcItems = InOut.GetData();
151 Объявляет — TItem* DstItems = ItemsScratchPtr;
155 Объявляет — const uint32 KeyXor = bDescending ? 0xFFFFFFFFu : 0u;
166 Вызывает check(LocalCounts.Num() == 256 * NumStripes)
167 Цикл — for (int32 Pass = 0; Pass < 4; ++Pass)
169   Объявляет — const int32 Shift = Pass * 8;
172   Объявляет — TItem* const SrcItemsData = SrcItems;
173   Объявляет — TItem* const DstItemsData = DstItems;
174   Объявляет — uint32* const LocalCountsData = LocalCounts.GetData();
175   Объявляет — const int32 LocalCountsNum = LocalCounts.Num();
177   Вызывает FMemory::Memzero(LocalCountsData, LocalCountsNum * sizeof(uint32))
179   Вызывает ParallelFor( TEXT("RadixSort Histogram"), NumStripes, 1, [N, Shift, StripeSize, SrcItemsData, &KeyAccessor, LocalCountsData, KeyXor](int32 s) { const int32 Begin = s * StripeSize; const int32 End = FMath::Min(Begin + StripeSize, N); uint32* const C = LocalCountsData + 256 * s; for (int32 i = Begin; i < End; ++i) { const float Key = KeyAccessor(SrcItemsData[i]); uint32 KeyBits; FMemory::Memcpy(&KeyBits, &Key, sizeof(uint32)); KeyBits ^= KeyXor; ++C[(KeyBits >> Shift) & 0xFFu]; } }, GetSearchParallelForFlags())
199   Объявляет — uint32 Sum = 0;
200   Цикл — for (int32 d = 0; d < 256; ++d)
202     Цикл — for (int32 s = 0; s < NumStripes; ++s)
204       Объявляет — uint32& Slot = LocalCountsData[s * 256 + d];
205       Объявляет — const uint32 c = Slot;
206       Записывает в Slot значение Sum
207       Обновляет Sum операцией += с c
211   Вызывает ParallelFor( TEXT("RadixSort Scatter"), NumStripes, 1, [N, Shift, StripeSize, SrcItemsData, DstItemsData, &KeyAccessor, LocalCountsData, KeyXor](int32 s) { const int32 Begin = s * StripeSize; const int32 End = FMath::Min(Begin + StripeSize, N); uint32* const C = LocalCountsData + 256 * s; for (int32 i = Begin; i < End; ++i) { const float Key = KeyAccessor(SrcItemsData[i]); uint32 KeyBits; FMemory::Memcpy(&KeyBits, &Key, sizeof(uint32)); KeyBits ^= KeyXor; const uint32 d = (KeyBits >> Shift) & 0xFFu; const uint32 Pos = C[d]++; DstItemsData[Pos] = SrcItemsData[i]; } }, GetSearchParallelForFlags())
233   Вызывает Swap(SrcItems, DstItems)
```

<a id="sym-321585"></a>

## UE::SemanticSearch::Private::RadixSort::__anondf3e472e0102

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/Implementations/SemanticSearchImplementationUtils.h, строка 106 · function

```
UE::SemanticSearch::Private::RadixSort::__anondf3e472e0102(const TItem& A, const TItem& B)
```

Лямбда AST · строки 106–108

```
105 Захват лямбды — [&KeyAccessor]
107 Возвращает KeyAccessor(A) > KeyAccessor(B)
```

<a id="sym-321586"></a>

## UE::SemanticSearch::Private::RadixSort::__anondf3e472e0202

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/Implementations/SemanticSearchImplementationUtils.h, строка 113 · function

```
UE::SemanticSearch::Private::RadixSort::__anondf3e472e0202(const TItem& A, const TItem& B)
```

Лямбда AST · строки 113–115

```
112 Захват лямбды — [&KeyAccessor]
114 Возвращает KeyAccessor(A) < KeyAccessor(B)
```

<a id="sym-321587"></a>

## UE::SemanticSearch::Private::RadixSort::__anondf3e472e0302

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/Implementations/SemanticSearchImplementationUtils.h, строка 184 · function

```
UE::SemanticSearch::Private::RadixSort::__anondf3e472e0302(int32 s)
```

Лямбда AST · строки 184–196

```
183 Захват лямбды — [N, Shift, StripeSize, SrcItemsData, &KeyAccessor, LocalCountsData, KeyXor]
185 Объявляет — const int32 Begin = s * StripeSize;
186 Объявляет — const int32 End = FMath::Min(Begin + StripeSize, N);
187 Объявляет — uint32* const C = LocalCountsData + 256 * s;
188 Цикл — for (int32 i = Begin; i < End; ++i)
190   Объявляет — const float Key = KeyAccessor(SrcItemsData[i]);
191   Объявляет — uint32 KeyBits;
192   Вызывает FMemory::Memcpy(&KeyBits, &Key, sizeof(uint32))
193   Обновляет KeyBits операцией ^= с KeyXor
194   Операция — ++C[(KeyBits >> Shift) & 0xFFu]
```

<a id="sym-321588"></a>

## UE::SemanticSearch::Private::RadixSort::__anondf3e472e0402

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/Implementations/SemanticSearchImplementationUtils.h, строка 216 · function

```
UE::SemanticSearch::Private::RadixSort::__anondf3e472e0402(int32 s)
```

Лямбда AST · строки 216–230

```
215 Захват лямбды — [N, Shift, StripeSize, SrcItemsData, DstItemsData, &KeyAccessor, LocalCountsData, KeyXor]
217 Объявляет — const int32 Begin = s * StripeSize;
218 Объявляет — const int32 End = FMath::Min(Begin + StripeSize, N);
219 Объявляет — uint32* const C = LocalCountsData + 256 * s;
220 Цикл — for (int32 i = Begin; i < End; ++i)
222   Объявляет — const float Key = KeyAccessor(SrcItemsData[i]);
223   Объявляет — uint32 KeyBits;
224   Вызывает FMemory::Memcpy(&KeyBits, &Key, sizeof(uint32))
225   Обновляет KeyBits операцией ^= с KeyXor
226   Объявляет — const uint32 d = (KeyBits >> Shift) & 0xFFu;
227   Объявляет — const uint32 Pos = C[d]++;
228   Записывает в DstItemsData[Pos] значение SrcItemsData[i]
```

<a id="sym-321589"></a>

## UE::SemanticSearch::FThumbnailBaseAssetProcessor::GenerateAssetHash

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/Implementations/ThumbnailBaseProcessor.cpp, строка 15 · function

```
bool UE::SemanticSearch::FThumbnailBaseAssetProcessor::GenerateAssetHash(const FAssetData & Asset,FMemoryHasherBlake3 & InHasher) const
```

AST · строки 15–46

```
17 Если (Asset.HasAnyPackageFlags(PKG_Cooked))
19   Возвращает false
22 Объявляет — FAssetPackageData AssetPackageData;
23 Если (IAssetRegistry::GetChecked().TryGetAssetPackageData(Asset.PackageName, AssetPackageData) != AssetRegistry::EExists::Exists)
25   Возвращает false
28 Объявляет — constexpr FGuid DerivedDataGuid = FGuid(0x47702F04, 0x21B445B6, 0x96DE9103, 0xC16D689E);
31 Операция — InHasher << const_cast<FGuid&>(DerivedDataGuid)
33 Объявляет — FName PackageName(Asset.PackageName);
34 Операция — InHasher << PackageName
36 Объявляет — FName AssetName(Asset.AssetName);
37 Операция — InHasher << AssetName
39 Объявляет — FIoHash PackageHash = AssetPackageData.GetPackageSavedHash();
40 Операция — InHasher << PackageHash
42 Объявляет — int32 Revision = GetRevision();
43 Операция — InHasher << Revision
45 Возвращает true
```

<a id="sym-321590"></a>

## UE::SemanticSearch::FThumbnailBaseAssetProcessor::GenerateCaptionRequest

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/Implementations/ThumbnailBaseProcessor.cpp, строка 48 · function

```
void UE::SemanticSearch::FThumbnailBaseAssetProcessor::GenerateCaptionRequest(const TSharedRef<const FAssetData> & InAsset,bool bCanDisruptUser,DerivedData::FRequestOwner & RequestOwner,FOnRequestComplete OnRequestComplete) const
```

AST · строки 48–111

```
50 Если (IsEngineExitRequested())
52   Вызывает OnRequestComplete(false, FCaptionRequest(), FString(), EAssetIndexFailureReason::None)
53   Завершает вызов без значения
56 Объявляет — FString PackagePath;
57 Если (FPackageName::DoesPackageExist(InAsset->PackageName.ToString(), &PackagePath))
59   Объявляет — TSet<FName> ObjectsFullName;
60   Объявляет — FName ObjectFullName = *InAsset->GetFullName();
61   Вызывает ObjectsFullName.Add(ObjectFullName)
63   Объявляет — FThumbnailMap ThumbnailMap;
65   Если (ThumbnailTools::LoadThumbnailsFromPackageDirectly(PackagePath, ObjectsFullName, ThumbnailMap, PackagePath))
67     Если (FObjectThumbnail* Thumbnail = ThumbnailMap.Find(ObjectFullName))
69       Объявляет — FCaptionRequest CaptionRequest;
72       Вызывает Thumbnail->DecompressImageData()
73       Если (!ensure(Thumbnail->GetImage().Format == ERawImageFormat::BGRA8))
75         Вызывает OnRequestComplete(false, FCaptionRequest(), FString(TEXT("Thumbnail was using an unexpected data format.")), EAssetIndexFailureReason::PreProcessor)
76         Завершает вызов без значения
78       Объявляет — TArrayView<uint8> UncompressedImage = Thumbnail->AccessImageData();
79       Цикл — for (int32 PixelIndex = 0; PixelIndex < UncompressedImage.Num(); PixelIndex += 4)
81         Объявляет — constexpr int32 RedOffsetInBGRA8 = 2;
82         Вызывает Swap(UncompressedImage[PixelIndex], UncompressedImage[PixelIndex + RedOffsetInBGRA8])
84       Вызывает Thumbnail->CompressImageData()
85       Вызывает Thumbnail->AccessImageData().Empty()
87       Объявляет — FThumbnailCompressionInterface* Compressor = Thumbnail->GetCompressor();
88       Если (!Compressor)
90         Вызывает OnRequestComplete(false, FCaptionRequest(), FString(TEXT("Thumbnail compressor is null")), EAssetIndexFailureReason::PreProcessor)
91         Завершает вызов без значения
94       Объявляет — FAssetMedia Media;
95       Записывает в Media.MimeType значение Compressor->GetMimeType()
96       Записывает в Media.Data значение MoveTemp(Thumbnail->AccessCompressedImageData())
97       Вызывает CaptionRequest.AssetMedia.Add(MoveTemp(Media))
99       Записывает в CaptionRequest.AssetPath значение InAsset->GetObjectPathString()
100       Записывает в CaptionRequest.AssetType значение InAsset->AssetClassPath.ToString()
102       Записывает в CaptionRequest.Metadata значение GetMetadata(InAsset)
104       Вызывает OnRequestComplete(true, MoveTemp(CaptionRequest), FString(), EAssetIndexFailureReason::None)
105       Завершает вызов без значения
110 Вызывает OnRequestComplete(false, FCaptionRequest(), FString(TEXT("Couldn't fetch an on-disk thumbnail for the asset")), EAssetIndexFailureReason::PreProcessor)
```

<a id="sym-321591"></a>

## UE::SemanticSearch::Private::GetEmbeddingDatachunkId

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchDerivedDataBuilder.cpp, строка 29 · function

```
DerivedData::FValueId UE::SemanticSearch::Private::GetEmbeddingDatachunkId()
```

AST · строки 29–32

```
31 Возвращает DerivedData::FValueId::FromName(TEXT("EmbeddingData"))
```

<a id="sym-321592"></a>

## UE::SemanticSearch::Private::GetCaptionDatachunkId

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchDerivedDataBuilder.cpp, строка 34 · function

```
DerivedData::FValueId UE::SemanticSearch::Private::GetCaptionDatachunkId()
```

AST · строки 34–37

```
36 Возвращает DerivedData::FValueId::FromName(TEXT("CaptionData"))
```

<a id="sym-321593"></a>

## UE::SemanticSearch::Private::GetQuantizedEmbeddingDatachunkId

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchDerivedDataBuilder.cpp, строка 39 · function

```
DerivedData::FValueId UE::SemanticSearch::Private::GetQuantizedEmbeddingDatachunkId()
```

AST · строки 39–42

```
41 Возвращает DerivedData::FValueId::FromName(TEXT("QuantizedEmbeddingData"))
```

<a id="sym-321594"></a>

## UE::SemanticSearch::Private::SerializeEmbedding

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchDerivedDataBuilder.cpp, строка 44 · function

```
void UE::SemanticSearch::Private::SerializeEmbedding(FEmbeddingDerivedData & Embedding,FArchive & Archive)
```

AST · строки 44–47

```
46 Операция — Archive << Embedding.Embedding
```

<a id="sym-321595"></a>

## UE::SemanticSearch::Private::SerializeQuantizedEmbedding

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchDerivedDataBuilder.cpp, строка 49 · function

```
void UE::SemanticSearch::Private::SerializeQuantizedEmbedding(FQuantizedEmbeddingDerivedData & QuantizedEmbedding,FArchive & Archive)
```

AST · строки 49–52

```
51 Операция — Archive << QuantizedEmbedding.QuantizedEmbedding
```

<a id="sym-321596"></a>

## UE::SemanticSearch::Private::SerializeCaption

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchDerivedDataBuilder.cpp, строка 54 · function

```
void UE::SemanticSearch::Private::SerializeCaption(FCaptionDerivedData & Caption,FArchive & Archive)
```

AST · строки 54–58

```
56 Операция — Archive << Caption.Caption
57 Операция — Archive << Caption.Keywords
```

<a id="sym-321597"></a>

## UE::SemanticSearch::Private::GetCachePolicy

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchDerivedDataBuilder.cpp, строка 60 · function

```
DerivedData::ECachePolicy UE::SemanticSearch::Private::GetCachePolicy()
```

AST · строки 60–65

```
62 Объявляет — using namespace DerivedData;
64 Возвращает ECachePolicy::Default | ECachePolicy::NonDeterministic
```

<a id="sym-321598"></a>

## UE::SemanticSearch::Private::FSemanticSearchBuildCacheTask::Create

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchDerivedDataBuilder.cpp, строка 67 · function

```
TSharedPtr<FSemanticSearchBuildCacheTask> UE::SemanticSearch::Private::FSemanticSearchBuildCacheTask::Create(const FAssetData & InAssetData,const TSharedRef<IAssetProcessor> & InAssetProcessor,DerivedData::FCacheKey && InKey)
```

AST · строки 67–70

```
69 Возвращает MakeShared<FSemanticSearchBuildCacheTask>(FAssetData(InAssetData), InAssetProcessor, MoveTemp(InKey))
```

<a id="sym-321599"></a>

## UE::SemanticSearch::Private::FSemanticSearchBuildCacheTask::Create

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchDerivedDataBuilder.cpp, строка 72 · function

```
TSharedPtr<FSemanticSearchBuildCacheTask> UE::SemanticSearch::Private::FSemanticSearchBuildCacheTask::Create(FAssetData && InAssetData,const TSharedRef<IAssetProcessor> & InAssetProcessor,DerivedData::FCacheKey && InKey)
```

AST · строки 72–75

```
74 Возвращает MakeShared<FSemanticSearchBuildCacheTask>(MoveTemp(InAssetData), InAssetProcessor, MoveTemp(InKey))
```

<a id="sym-321600"></a>

## UE::SemanticSearch::Private::FSemanticSearchBuildCacheTask::FSemanticSearchBuildCacheTask

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchDerivedDataBuilder.cpp, строка 78 · function

```
UE::SemanticSearch::Private::FSemanticSearchBuildCacheTask::FSemanticSearchBuildCacheTask(FAssetData && InAssetData,const TSharedRef<IAssetProcessor> & InAssetProcessor,DerivedData::FCacheKey && InAssetKey)
```

AST · строки 78–85

```
79 Инициализирует — : DerivedData::FRequestOwner(DerivedData::EPriority::Low) , Asset(MakeShared<FAssetData>(MoveTemp(InAssetData))) , AssetProcessor(InAssetProcessor) , AssetKey(MoveTemp(InAssetKey)) , DDCRequestName(FString::Format(TEXT("DDCSemanticSearch:%s"), {FStringFormatArg(Asset->GetObjectPathString())}))
84 Пустое тело функции.
```

<a id="sym-321601"></a>

## UE::SemanticSearch::Private::FSemanticSearchBuildCacheTask::GetEmbeddingData

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchDerivedDataBuilder.cpp, строка 87 · function

```
void UE::SemanticSearch::Private::FSemanticSearchBuildCacheTask::GetEmbeddingData(TUniqueFunction<void (FEmbeddingDerivedData && EmbeddingData,FString && ErrorMessage,EAssetIndexFailureReason Reason)> && InOnDataAvailable,bool bBuildOnMiss)
```

AST · строки 87–142

```
89 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_STR("SemanticSearch::GetEmbeddingData")
91 Объявляет — FReadScopeLock ReadLock(IsBuildingDerivedDataLock);
92 Вызывает QueuedEmbeddingRequests.Enqueue(MoveTemp(InOnDataAvailable))
93 Объявляет — bool bPreviousValue = false;
94 Вызывает HasActiveEmbeddingRequest.compare_exchange_strong(bPreviousValue, true)
95 Если (bIsBuildingDerivedData || bPreviousValue)
97   Завершает вызов без значения
101 Объявляет — using namespace DerivedData;
103 Объявляет — FCacheGetChunkRequest Request;
104 Записывает в Request.Name значение DDCRequestName
105 Записывает в Request.Key значение AssetKey
106 Записывает в Request.Id значение GetEmbeddingDatachunkId()
107 Записывает в Request.Policy значение GetCachePolicy()
109 Объявляет — FRequestBarrier Barrier(*this);
110 Вызывает GetCache().GetChunks({ Request }, *this, [this, bBuildOnMiss, SelfKeepAlive = AsShared()](FCacheGetChunkResponse&& Response) mutable { if (Response.Status == EStatus::Ok && Response.RawData.GetSize() > 0) { TRACE_CPUPROFILER_EVENT_SCOPE_STR("SemanticSearch::GetEmbeddingData::DDCHit"); FEmbeddingDerivedData Data; FMemoryReaderView Reader(Response.RawData.GetView(), true); SerializeEmbedding(Data, Reader); Response.RawData.Reset(); BroadcastQueuedEmbeddingRequest(MoveTemp(Data), FString(), EAssetIndexFailureReason::None); } else if (Response.Status != EStatus::Canceled) { TRACE_CPUPROFILER_EVENT_SCOPE_STR("SemanticSearch::GetEmbeddingData::DDCMiss"); if (bBuildOnMiss) { this->BuildDerivedData(); } else { // Cache miss without a build fallback — not a failure to mark. BroadcastQueuedEmbeddingRequest(FEmbeddingDerivedData(), FString(TEXT("Not cached")), EAssetIndexFailureReason::None); } } else { TRACE_CPUPROFILER_EVENT_SCOPE_STR("SemanticSearch::GetEmbeddingData::DDCCanceled"); BroadcastQueuedEmbeddingRequest(FEmbeddingDerivedData(), FString(TEXT("The data request was cancelled")), EAssetIndexFailureReason::None); } })
```

<a id="sym-321602"></a>

## UE::SemanticSearch::Private::FSemanticSearchBuildCacheTask::GetEmbeddingData::__anon6f08568e0102

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchDerivedDataBuilder.cpp, строка 111 · function

```
UE::SemanticSearch::Private::FSemanticSearchBuildCacheTask::GetEmbeddingData::__anon6f08568e0102(FCacheGetChunkResponse&& Response)
```

Лямбда AST · строки 111–141

```
110 Захват лямбды — [this, bBuildOnMiss, SelfKeepAlive = AsShared()]
112 Если (Response.Status == EStatus::Ok && Response.RawData.GetSize() > 0)
114   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_STR("SemanticSearch::GetEmbeddingData::DDCHit")
115   Объявляет — FEmbeddingDerivedData Data;
117   Объявляет — FMemoryReaderView Reader(Response.RawData.GetView(), true);
118   Вызывает SerializeEmbedding(Data, Reader)
119   Вызывает Response.RawData.Reset()
121   Вызывает BroadcastQueuedEmbeddingRequest(MoveTemp(Data), FString(), EAssetIndexFailureReason::None)
123 Иначе
123   Если (Response.Status != EStatus::Canceled)
125     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_STR("SemanticSearch::GetEmbeddingData::DDCMiss")
126     Если (bBuildOnMiss)
128       Вызывает this->BuildDerivedData()
130     Иначе
133       Вызывает BroadcastQueuedEmbeddingRequest(FEmbeddingDerivedData(), FString(TEXT("Not cached")), EAssetIndexFailureReason::None)
136   Иначе
138     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_STR("SemanticSearch::GetEmbeddingData::DDCCanceled")
139     Вызывает BroadcastQueuedEmbeddingRequest(FEmbeddingDerivedData(), FString(TEXT("The data request was cancelled")), EAssetIndexFailureReason::None)
```

<a id="sym-321603"></a>

## UE::SemanticSearch::Private::FSemanticSearchBuildCacheTask::GetCaptionData

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchDerivedDataBuilder.cpp, строка 144 · function

```
void UE::SemanticSearch::Private::FSemanticSearchBuildCacheTask::GetCaptionData(TUniqueFunction<void (FCaptionDerivedData && CaptionData,FString && ErrorMessage,EAssetIndexFailureReason Reason)> && InOnDataAvailable)
```

AST · строки 144–189

```
146 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_STR("SemanticSearch::GetCaptionData")
148 Объявляет — FReadScopeLock ReadLock(IsBuildingDerivedDataLock);
149 Вызывает QueuedCaptionRequests.Enqueue(MoveTemp(InOnDataAvailable))
150 Объявляет — bool bPreviousValue = false;
151 Вызывает HasActiveCaptionRequest.compare_exchange_strong(bPreviousValue, true)
152 Если (bIsBuildingDerivedData || bPreviousValue)
154   Завершает вызов без значения
158 Объявляет — using namespace DerivedData;
159 Объявляет — FCacheGetChunkRequest Request;
160 Записывает в Request.Name значение DDCRequestName
161 Записывает в Request.Key значение AssetKey
162 Записывает в Request.Id значение GetCaptionDatachunkId()
163 Записывает в Request.Policy значение GetCachePolicy()
165 Объявляет — FRequestBarrier Barrier(*this);
166 Вызывает GetCache().GetChunks({ Request }, *this, [this, SelfKeepAlive = AsShared()](FCacheGetChunkResponse&& Response) mutable { if (Response.Status == EStatus::Ok && Response.RawData.GetSize() > 0) { TRACE_CPUPROFILER_EVENT_SCOPE_STR("SemanticSearch::GetCaptionData::DDCHit"); FCaptionDerivedData Data; FMemoryReaderView Reader(Response.RawData.GetView(), true); SerializeCaption(Data, Reader); Response.RawData.Reset(); BroadcastQueuedCaptionRequest(MoveTemp(Data), FString(), EAssetIndexFailureReason::None); } else if (Response.Status != EStatus::Canceled) { TRACE_CPUPROFILER_EVENT_SCOPE_STR("SemanticSearch::GetCaptionData::DDCMiss"); BuildDerivedData(); } else { TRACE_CPUPROFILER_EVENT_SCOPE_STR("SemanticSearch::GetCaptionData::DDCCanceled"); BroadcastQueuedCaptionRequest(FCaptionDerivedData(), FString(TEXT("The data request was cancelled")), EAssetIndexFailureReason::None); } })
```

<a id="sym-321604"></a>

## UE::SemanticSearch::Private::FSemanticSearchBuildCacheTask::GetCaptionData::__anon6f08568e0202

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchDerivedDataBuilder.cpp, строка 167 · function

```
UE::SemanticSearch::Private::FSemanticSearchBuildCacheTask::GetCaptionData::__anon6f08568e0202(FCacheGetChunkResponse&& Response)
```

Лямбда AST · строки 167–188

```
166 Захват лямбды — [this, SelfKeepAlive = AsShared()]
168 Если (Response.Status == EStatus::Ok && Response.RawData.GetSize() > 0)
170   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_STR("SemanticSearch::GetCaptionData::DDCHit")
171   Объявляет — FCaptionDerivedData Data;
172   Объявляет — FMemoryReaderView Reader(Response.RawData.GetView(), true);
173   Вызывает SerializeCaption(Data, Reader)
174   Вызывает Response.RawData.Reset()
176   Вызывает BroadcastQueuedCaptionRequest(MoveTemp(Data), FString(), EAssetIndexFailureReason::None)
178 Иначе
178   Если (Response.Status != EStatus::Canceled)
180     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_STR("SemanticSearch::GetCaptionData::DDCMiss")
181     Вызывает BuildDerivedData()
183   Иначе
185     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_STR("SemanticSearch::GetCaptionData::DDCCanceled")
186     Вызывает BroadcastQueuedCaptionRequest(FCaptionDerivedData(), FString(TEXT("The data request was cancelled")), EAssetIndexFailureReason::None)
```

<a id="sym-321605"></a>

## UE::SemanticSearch::Private::FSemanticSearchBuildCacheTask::BuildCaptionData

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchDerivedDataBuilder.cpp, строка 191 · function

```
void UE::SemanticSearch::Private::FSemanticSearchBuildCacheTask::BuildCaptionData(TUniqueFunction<void (FCaptionDerivedData &&,FString &&,EAssetIndexFailureReason)> && InOnDataAvailable)
```

AST · строки 191–206

```
193 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_STR("SemanticSearch::BuildCaptionData")
195 Объявляет — FReadScopeLock ReadLock(IsBuildingDerivedDataLock);
196 Вызывает QueuedCaptionRequests.Enqueue(MoveTemp(InOnDataAvailable))
197 Объявляет — bool bPreviousValue = false;
198 Вызывает HasActiveCaptionRequest.compare_exchange_strong(bPreviousValue, true)
199 Если (bIsBuildingDerivedData || bPreviousValue)
201   Завершает вызов без значения
205 Вызывает BuildDerivedData()
```

<a id="sym-321606"></a>

## UE::SemanticSearch::Private::FSemanticSearchBuildCacheTask::BuildRecordData

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchDerivedDataBuilder.cpp, строка 208 · function

```
void UE::SemanticSearch::Private::FSemanticSearchBuildCacheTask::BuildRecordData(TUniqueFunction<void (FEmbeddingDerivedData &&,FCaptionDerivedData &&,FString &&,EAssetIndexFailureReason)> && InOnDataAvailable)
```

AST · строки 208–223

```
210 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_STR("SemanticSearch::BuildRecordData")
212 Объявляет — FReadScopeLock ReadLock(IsBuildingDerivedDataLock);
213 Вызывает QueuedRecordRequests.Enqueue(MoveTemp(InOnDataAvailable))
214 Объявляет — bool bPreviousValue = false;
215 Вызывает HasActiveRecordRequest.compare_exchange_strong(bPreviousValue, true)
216 Если (bIsBuildingDerivedData || bPreviousValue)
218   Завершает вызов без значения
222 Вызывает BuildDerivedData()
```

<a id="sym-321607"></a>

## UE::SemanticSearch::Private::FSemanticSearchBuildCacheTask::BuildQuantizedEmbeddingData

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchDerivedDataBuilder.cpp, строка 225 · function

```
void UE::SemanticSearch::Private::FSemanticSearchBuildCacheTask::BuildQuantizedEmbeddingData(const FIoHash & CodebookHash,TUniqueFunction<void (FQuantizedEmbeddingDerivedData &&,FString &&,EAssetIndexFailureReason)> && InOnDataAvailable)
```

AST · строки 225–239

```
227 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_STR("SemanticSearch::BuildQuantizedEmbeddingData")
229 Вызывает QueuedQuantizedRequests.Enqueue(MoveTemp(InOnDataAvailable))
230 Объявляет — bool bPreviousValue = false;
231 Вызывает HasActiveQuantizedRequest.compare_exchange_strong(bPreviousValue, true)
232 Если (bPreviousValue)
234   Завершает вызов без значения
238 Вызывает BuildQuantizedDerivedData(CodebookHash, /*bBuildOnMiss=*/true)
```

<a id="sym-321608"></a>

## UE::SemanticSearch::Private::FSemanticSearchBuildCacheTask::GetQuantizedEmbeddingData

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchDerivedDataBuilder.cpp, строка 241 · function

```
void UE::SemanticSearch::Private::FSemanticSearchBuildCacheTask::GetQuantizedEmbeddingData(const FIoHash & CodebookHash,TUniqueFunction<void (FQuantizedEmbeddingDerivedData &&,FString &&,EAssetIndexFailureReason)> && InOnDataAvailable,bool bBuildOnMiss)
```

AST · строки 241–287

```
246 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_STR("SemanticSearch::GetQuantizedEmbeddingData")
249 Вызывает QueuedQuantizedRequests.Enqueue(MoveTemp(InOnDataAvailable))
250 Объявляет — bool bPreviousValue = false;
251 Вызывает HasActiveQuantizedRequest.compare_exchange_strong(bPreviousValue, true)
252 Если (bPreviousValue)
254   Завершает вызов без значения
258 Объявляет — DerivedData::FCacheKey QuantizedKey = GenerateQuantizedCacheKey(AssetKey, CodebookHash);
260 Объявляет — using namespace DerivedData;
262 Объявляет — FCacheGetChunkRequest Request;
263 Записывает в Request.Name значение DDCRequestName
264 Записывает в Request.Key значение QuantizedKey
265 Записывает в Request.Id значение GetQuantizedEmbeddingDatachunkId()
266 Записывает в Request.Policy значение GetCachePolicy()
268 Объявляет — FRequestBarrier Barrier(*this);
269 Вызывает GetCache().GetChunks({ Request }, *this, [this, CodebookHash, bBuildOnMiss, SelfKeepAlive = AsShared()](FCacheGetChunkResponse&& Response) mutable { if (Response.Status == EStatus::Ok && Response.RawData.GetSize() > 0) { TRACE_CPUPROFILER_EVENT_SCOPE_STR("SemanticSearch::GetQuantizedEmbeddingData::DDCHit"); FQuantizedEmbeddingDerivedData Data; FMemoryReaderView Reader(Response.RawData.GetView(), true); SerializeQuantizedEmbedding(Data, Reader); Response.RawData.Reset(); BroadcastQueuedQuantizedRequest(MoveTemp(Data), FString(), EAssetIndexFailureReason::None); } else { TRACE_CPUPROFILER_EVENT_SCOPE_STR("SemanticSearch::GetQuantizedEmbeddingData::DDCMiss"); BuildQuantizedDerivedData(CodebookHash, bBuildOnMiss); } })
```

<a id="sym-321609"></a>

## UE::SemanticSearch::Private::FSemanticSearchBuildCacheTask::GetQuantizedEmbeddingData::__anon6f08568e0302

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchDerivedDataBuilder.cpp, строка 271 · function

```
UE::SemanticSearch::Private::FSemanticSearchBuildCacheTask::GetQuantizedEmbeddingData::__anon6f08568e0302(FCacheGetChunkResponse&& Response)
```

Лямбда AST · строки 271–286

```
270 Захват лямбды — [this, CodebookHash, bBuildOnMiss, SelfKeepAlive = AsShared()]
272 Если (Response.Status == EStatus::Ok && Response.RawData.GetSize() > 0)
274   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_STR("SemanticSearch::GetQuantizedEmbeddingData::DDCHit")
275   Объявляет — FQuantizedEmbeddingDerivedData Data;
276   Объявляет — FMemoryReaderView Reader(Response.RawData.GetView(), true);
277   Вызывает SerializeQuantizedEmbedding(Data, Reader)
278   Вызывает Response.RawData.Reset()
279   Вызывает BroadcastQueuedQuantizedRequest(MoveTemp(Data), FString(), EAssetIndexFailureReason::None)
281 Иначе
283   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_STR("SemanticSearch::GetQuantizedEmbeddingData::DDCMiss")
284   Вызывает BuildQuantizedDerivedData(CodebookHash, bBuildOnMiss)
```

<a id="sym-321610"></a>

## UE::SemanticSearch::Private::FSemanticSearchBuildCacheTask::GetRecordData

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchDerivedDataBuilder.cpp, строка 289 · function

```
void UE::SemanticSearch::Private::FSemanticSearchBuildCacheTask::GetRecordData(TUniqueFunction<void (FEmbeddingDerivedData &&,FCaptionDerivedData &&,FString &&,EAssetIndexFailureReason)> && InOnDataAvailable,bool bBuildOnMiss)
```

AST · строки 289–361

```
293 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_STR("SemanticSearch::GetRecordData")
295 Объявляет — FReadScopeLock ReadLock(IsBuildingDerivedDataLock);
296 Вызывает QueuedRecordRequests.Enqueue(MoveTemp(InOnDataAvailable))
297 Объявляет — bool bPreviousValue = false;
298 Вызывает HasActiveRecordRequest.compare_exchange_strong(bPreviousValue, true)
299 Если (bIsBuildingDerivedData || bPreviousValue)
301   Завершает вызов без значения
305 Объявляет — using namespace DerivedData;
307 Объявляет — FCacheGetRequest Request;
308 Записывает в Request.Name значение DDCRequestName
309 Записывает в Request.Key значение AssetKey
310 Записывает в Request.Policy значение GetCachePolicy()
312 Объявляет — FRequestBarrier Barrier(*this);
313 Вызывает GetCache().Get({ Request }, *this, [this, bBuildOnMiss, SelfKeepAlive = AsShared()](FCacheGetResponse&& Response) mutable { if (Response.Status == EStatus::Ok) { TRACE_CPUPROFILER_EVENT_SCOPE_STR("SemanticSearch::GetRecordData::DDCHit"); FEmbeddingDerivedData EmbeddingData; const FValueWithId& EmbeddingValue = Response.Record.GetValue(GetEmbeddingDatachunkId()); if (EmbeddingValue.HasData()) { FSharedBuffer RawBuffer = EmbeddingValue.GetData().Decompress(); FMemoryReaderView Reader(RawBuffer.GetView(), true); SerializeEmbedding(EmbeddingData, Reader); } FCaptionDerivedData CaptionData; const FValueWithId& CaptionValue = Response.Record.GetValue(GetCaptionDatachunkId()); if (CaptionValue.HasData()) { FSharedBuffer RawBuffer = CaptionValue.GetData().Decompress(); FMemoryReaderView Reader(RawBuffer.GetView(), true); SerializeCaption(CaptionData, Reader); } BroadcastQueuedRecordRequest(MoveTemp(EmbeddingData), MoveTemp(CaptionData), FString(), EAssetIndexFailureReason::None); } else if (Response.Status != EStatus::Canceled) { TRACE_CPUPROFILER_EVENT_SCOPE_STR("SemanticSearch::GetRecordData::DDCMiss"); if (bBuildOnMiss) { this->BuildDerivedData(); } else { // Cache miss without a build fallback — not a failure to mark. BroadcastQueuedRecordRequest( FEmbeddingDerivedData(), FCaptionDerivedData(), FString(TEXT("Not cached")), EAssetIndexFailureReason::None); } } else { TRACE_CPUPROFILER_EVENT_SCOPE_STR("SemanticSearch::GetRecordData::DDCCanceled"); BroadcastQueuedRecordRequest( FEmbeddingDerivedData(), FCaptionDerivedData(), FString(TEXT("The data request was cancelled")), EAssetIndexFailureReason::None); } })
```

<a id="sym-321611"></a>

## UE::SemanticSearch::Private::FSemanticSearchBuildCacheTask::GetRecordData::__anon6f08568e0402

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchDerivedDataBuilder.cpp, строка 315 · function

```
UE::SemanticSearch::Private::FSemanticSearchBuildCacheTask::GetRecordData::__anon6f08568e0402(FCacheGetResponse&& Response)
```

Лямбда AST · строки 315–360

```
314 Захват лямбды — [this, bBuildOnMiss, SelfKeepAlive = AsShared()]
316 Если (Response.Status == EStatus::Ok)
318   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_STR("SemanticSearch::GetRecordData::DDCHit")
320   Объявляет — FEmbeddingDerivedData EmbeddingData;
321   Объявляет — const FValueWithId& EmbeddingValue = Response.Record.GetValue(GetEmbeddingDatachunkId());
322   Если (EmbeddingValue.HasData())
324     Объявляет — FSharedBuffer RawBuffer = EmbeddingValue.GetData().Decompress();
325     Объявляет — FMemoryReaderView Reader(RawBuffer.GetView(), true);
326     Вызывает SerializeEmbedding(EmbeddingData, Reader)
329   Объявляет — FCaptionDerivedData CaptionData;
330   Объявляет — const FValueWithId& CaptionValue = Response.Record.GetValue(GetCaptionDatachunkId());
331   Если (CaptionValue.HasData())
333     Объявляет — FSharedBuffer RawBuffer = CaptionValue.GetData().Decompress();
334     Объявляет — FMemoryReaderView Reader(RawBuffer.GetView(), true);
335     Вызывает SerializeCaption(CaptionData, Reader)
338   Вызывает BroadcastQueuedRecordRequest(MoveTemp(EmbeddingData), MoveTemp(CaptionData), FString(), EAssetIndexFailureReason::None)
340 Иначе
340   Если (Response.Status != EStatus::Canceled)
342     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_STR("SemanticSearch::GetRecordData::DDCMiss")
343     Если (bBuildOnMiss)
345       Вызывает this->BuildDerivedData()
347     Иначе
350       Вызывает BroadcastQueuedRecordRequest( FEmbeddingDerivedData(), FCaptionDerivedData(), FString(TEXT("Not cached")), EAssetIndexFailureReason::None)
354   Иначе
356     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_STR("SemanticSearch::GetRecordData::DDCCanceled")
357     Вызывает BroadcastQueuedRecordRequest( FEmbeddingDerivedData(), FCaptionDerivedData(), FString(TEXT("The data request was cancelled")), EAssetIndexFailureReason::None)
```

<a id="sym-321612"></a>

## UE::SemanticSearch::Private::FSemanticSearchBuildCacheTask::CacheData

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchDerivedDataBuilder.cpp, строка 363 · function

```
void UE::SemanticSearch::Private::FSemanticSearchBuildCacheTask::CacheData()
```

AST · строки 363–390

```
365 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_STR("SemanticSearch::CacheData")
367 Объявляет — FReadScopeLock ReadLock(IsBuildingDerivedDataLock);
368 Если (bIsBuildingDerivedData)
370   Завершает вызов без значения
374 Объявляет — using namespace DerivedData;
376 Объявляет — FCacheGetRequest Request;
377 Записывает в Request.Name значение DDCRequestName
378 Записывает в Request.Key значение AssetKey
379 Записывает в Request.Policy значение GetCachePolicy() | ECachePolicy::SkipData
381 Объявляет — FRequestBarrier Barrier(*this);
382 Вызывает GetCache().Get({ Request }, *this, [this, SelfKeepAlive = AsShared()](FCacheGetResponse&& Response) mutable { if (Response.Status != EStatus::Ok && Response.Status != EStatus::Canceled) { TRACE_CPUPROFILER_EVENT_SCOPE_STR("SemanticSearch::CachedData::DDCMiss"); BuildDerivedData(); } })
```

<a id="sym-321613"></a>

## UE::SemanticSearch::Private::FSemanticSearchBuildCacheTask::CacheData::__anon6f08568e0502

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchDerivedDataBuilder.cpp, строка 383 · function

```
UE::SemanticSearch::Private::FSemanticSearchBuildCacheTask::CacheData::__anon6f08568e0502(FCacheGetResponse&& Response)
```

Лямбда AST · строки 383–389

```
382 Захват лямбды — [this, SelfKeepAlive = AsShared()]
384 Если (Response.Status != EStatus::Ok && Response.Status != EStatus::Canceled)
386   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_STR("SemanticSearch::CachedData::DDCMiss")
387   Вызывает BuildDerivedData()
```

<a id="sym-321614"></a>

## UE::SemanticSearch::Private::FSemanticSearchBuildCacheTask::GenerateCacheKey

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchDerivedDataBuilder.cpp, строка 392 · function

```
DerivedData::FCacheKey UE::SemanticSearch::Private::FSemanticSearchBuildCacheTask::GenerateCacheKey(const FAssetData & InAssetData,const TSharedRef<IAssetProcessor> & InAssetProcessor)
```

AST · строки 392–417

```
394 Объявляет — constexpr FGuid SemanticSearchDerivedDataGuid(0x538A7DB0, 0x80304195, 0x84016942, 0xD8879E0A);
395 Объявляет — FMemoryHasherBlake3 HashWriter;
398 Операция — HashWriter << const_cast<FGuid&>(SemanticSearchDerivedDataGuid)
399 Если (!InAssetProcessor->GenerateAssetHash(InAssetData, HashWriter))
402   Возвращает DerivedData::FCacheKey{}
405 Объявляет — TSharedPtr<IEmbeddingProvider> EmbeddingProvider = FSemanticSearchModule::Get().GetEmbeddingProvider();
406 Если (!EmbeddingProvider)
408   Возвращает DerivedData::FCacheKey{}
410 Объявляет — uint32 ConfigHash = EmbeddingProvider->GetConfigHash();
411 Операция — HashWriter << ConfigHash
413 Объявляет — DerivedData::FCacheKey CacheKey;
414 Записывает в CacheKey.Hash значение HashWriter.Finalize()
415 Записывает в CacheKey.Bucket значение GetCacheKeyBucket(InAssetProcessor)
416 Возвращает CacheKey
```

<a id="sym-321615"></a>

## UE::SemanticSearch::Private::FSemanticSearchBuildCacheTask::GenerateQuantizedCacheKey

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchDerivedDataBuilder.cpp, строка 419 · function

```
DerivedData::FCacheKey UE::SemanticSearch::Private::FSemanticSearchBuildCacheTask::GenerateQuantizedCacheKey(const DerivedData::FCacheKey & BaseCacheKey,const FIoHash & CodebookHash)
```

AST · строки 419–434

```
422 Объявляет — FMemoryHasherBlake3 HashWriter;
425 Объявляет — FIoHash BaseHash = BaseCacheKey.Hash;
426 Операция — HashWriter << BaseHash
427 Объявляет — FIoHash MutableCodebookHash = CodebookHash;
428 Операция — HashWriter << MutableCodebookHash
430 Объявляет — DerivedData::FCacheKey QuantizedKey;
431 Записывает в QuantizedKey.Hash значение HashWriter.Finalize()
432 Записывает в QuantizedKey.Bucket значение BaseCacheKey.Bucket
433 Возвращает QuantizedKey
```

<a id="sym-321616"></a>

## UE::SemanticSearch::Private::FSemanticSearchBuildCacheTask::GetCacheKeyBucket

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchDerivedDataBuilder.cpp, строка 436 · function

```
DerivedData::FCacheBucket UE::SemanticSearch::Private::FSemanticSearchBuildCacheTask::GetCacheKeyBucket(const TSharedRef<IAssetProcessor> & InAssetProcessor)
```

AST · строки 436–442

```
438 Объявляет — TStringBuilder<256> Builder;
439 Вызывает Builder.Append(TEXTVIEW("SemanticSearch"))
440 Вызывает Builder.Append(InAssetProcessor->GetProcessSubBucketName())
441 Возвращает DerivedData::FCacheBucket(FStringView(Builder))
```

<a id="sym-321617"></a>

## UE::SemanticSearch::Private::FSemanticSearchBuildCacheTask::BuildDerivedData

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchDerivedDataBuilder.cpp, строка 445 · function

```
void UE::SemanticSearch::Private::FSemanticSearchBuildCacheTask::BuildDerivedData()
```

AST · строки 445–559

```
447 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_STR("SemanticSearch::BuildDerivedData")
449 Объявляет — FWriteScopeLock WriteLock(IsBuildingDerivedDataLock);
450 Если (bIsBuildingDerivedData)
452   Завершает вызов без значения
455 Записывает в bIsBuildingDerivedData значение true
458 Объявляет — DerivedData::FRequestBarrier Barrier(*this);
459 Вызывает AssetProcessor->GenerateCaptionRequest(Asset, false, *this, [this, SelfKeepAlive = AsShared()](bool bHasGeneratedRequest, FCaptionRequest&& CaptionRequest, FString&& ErrorMessage, EAssetIndexFailureReason ProcessorReason) { TRACE_CPUPROFILER_EVENT_SCOPE_STR("SemanticSearch::BuildDerivedData::CaptionRequestReady"); if (bHasGeneratedRequest) { if (TSharedPtr<IEmbeddingProvider> EmbeddingProvider = FSemanticSearchModule::Get().GetEmbeddingProvider()) { EmbeddingProvider->GenerateCaptionAsync(MoveTemp(CaptionRequest), [this, EmbeddingProvider, SelfKeepAlive = AsShared()](FCaptionResponse&& Caption) { TRACE_CPUPROFILER_EVENT_SCOPE_STR("SemanticSearch::BuildDerivedData::CaptionResponseReceived"); if (Caption.ErrorMessage.IsEmpty()) { FString CaptionString = Caption.Caption; EmbeddingProvider->GenerateEmbeddingAsync(CaptionString, [this, UsedCaption = MoveTemp(Caption), SelfKeepAlive = AsShared()](FEmbeddingResponse&& Embedding) mutable { TRACE_CPUPROFILER_EVENT_SCOPE_STR("SemanticSearch::BuildDerivedData::EmbeddingResponseReceived"); if (Embedding.ErrorMessage.IsEmpty()) { FCaptionDerivedData CaptionDerivedData; CaptionDerivedData.Caption = MoveTemp(UsedCaption.Caption); CaptionDerivedData.Keywords = MoveTemp(UsedCaption.Keywords); FEmbeddingDerivedData EmbeddingDerivedData; EmbeddingDerivedData.Embedding = Embedding.Embedding; if (AssetKey == GenerateCacheKey(*Asset, AssetProcessor)) { using namespace DerivedData; FCacheRecordBuilder RecordBuilder(AssetKey); // Save the caption and keywords { TArray<uint8> Buffer; FMemoryWriter Writer(Buffer); SerializeCaption(CaptionDerivedData, Writer); RecordBuilder.AddValue(GetCaptionDatachunkId(), MakeSharedBufferFromArray(MoveTemp(Buffer))); } // Save the embeddings { TArray<uint8> Buffer; FMemoryWriter Writer(Buffer); SerializeEmbedding(EmbeddingDerivedData, Writer); RecordBuilder.AddValue(GetEmbeddingDatachunkId(), MakeSharedBufferFromArray(MoveTemp(Buffer))); } DerivedData::FCachePutRequest PutRequest{ DDCRequestName, RecordBuilder.Build(), GetCachePolicy() | ECachePolicy::SkipData }; FRequestBarrier Barrier(*this); DerivedData::GetCache().Put( { PutRequest }, *this, [AssetPtr = Asset](DerivedData::FCachePutResponse&& Response) { TRACE_CPUPROFILER_EVENT_SCOPE_STR("SemanticSearch::BuildDerivedData::DDCPutResponse"); if (Response.Status == EStatus::Ok) { UE_LOGF(LogSemanticSearch, Verbose, "Successfully stored semantic data in DDC for: %ls", *AssetPtr->GetObjectPathString()); } else { UE_LOGF(LogSemanticSearch, Verbose, "Failed to store data in DDC for: %ls (%ls)", *AssetPtr->GetObjectPathString(), *WriteToString<256>(Response.Status)); } }); BroadcastQueuedRequests(MoveTemp(EmbeddingDerivedData), MoveTemp(CaptionDerivedData), FString(), EAssetIndexFailureReason::None); } else { UE_LOGF(LogSemanticSearch, Verbose, "Data used to generate the semantic data changed while building it for: %ls, Result won't be saved to DDC since they might be inaccurate", *Asset->GetObjectPathString()); BroadcastQueuedRequests(MoveTemp(EmbeddingDerivedData), MoveTemp(CaptionDerivedData), FString(), EAssetIndexFailureReason::None); } } else { // Embedding-step failure (provider). BroadcastQueuedRequests({}, {}, MoveTemp(Embedding.ErrorMessage), Embedding.FailureReason); } }, this); } else { // Caption-step failure (provider). BroadcastQueuedRequests({}, {}, MoveTemp(Caption.ErrorMessage), Caption.FailureReason); } }, this); } else { BroadcastQueuedRequests({}, {}, FString(TEXT("No Embedding provider is active")), EAssetIndexFailureReason::Provider); } } else { // Pre-processor failure — processor couldn't prepare the caption request. BroadcastQueuedRequests({}, {}, MoveTemp(ErrorMessage), ProcessorReason); } })
```

<a id="sym-321618"></a>

## UE::SemanticSearch::Private::FSemanticSearchBuildCacheTask::BuildDerivedData::__anon6f08568e0602

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchDerivedDataBuilder.cpp, строка 461 · function

```
UE::SemanticSearch::Private::FSemanticSearchBuildCacheTask::BuildDerivedData::__anon6f08568e0602(bool bHasGeneratedRequest, FCaptionRequest&& CaptionRequest, FString&& ErrorMessage, EAssetIndexFailureReason ProcessorReason)
```

Лямбда AST · строки 461–558

```
459 Захват лямбды — [this, SelfKeepAlive = AsShared()]
462 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_STR("SemanticSearch::BuildDerivedData::CaptionRequestReady")
463 Если (bHasGeneratedRequest)
465   Если (TSharedPtr<IEmbeddingProvider> EmbeddingProvider = FSemanticSearchModule::Get().GetEmbeddingProvider())
467     Вызывает EmbeddingProvider->GenerateCaptionAsync(MoveTemp(CaptionRequest), [this, EmbeddingProvider, SelfKeepAlive = AsShared()](FCaptionResponse&& Caption) { TRACE_CPUPROFILER_EVENT_SCOPE_STR("SemanticSearch::BuildDerivedData::CaptionResponseReceived"); if (Caption.ErrorMessage.IsEmpty()) { FString CaptionString = Caption.Caption; EmbeddingProvider->GenerateEmbeddingAsync(CaptionString, [this, UsedCaption = MoveTemp(Caption), SelfKeepAlive = AsShared()](FEmbeddingResponse&& Embedding) mutable { TRACE_CPUPROFILER_EVENT_SCOPE_STR("SemanticSearch::BuildDerivedData::EmbeddingResponseReceived"); if (Embedding.ErrorMessage.IsEmpty()) { FCaptionDerivedData CaptionDerivedData; CaptionDerivedData.Caption = MoveTemp(UsedCaption.Caption); CaptionDerivedData.Keywords = MoveTemp(UsedCaption.Keywords); FEmbeddingDerivedData EmbeddingDerivedData; EmbeddingDerivedData.Embedding = Embedding.Embedding; if (AssetKey == GenerateCacheKey(*Asset, AssetProcessor)) { using namespace DerivedData; FCacheRecordBuilder RecordBuilder(AssetKey); // Save the caption and keywords { TArray<uint8> Buffer; FMemoryWriter Writer(Buffer); SerializeCaption(CaptionDerivedData, Writer); RecordBuilder.AddValue(GetCaptionDatachunkId(), MakeSharedBufferFromArray(MoveTemp(Buffer))); } // Save the embeddings { TArray<uint8> Buffer; FMemoryWriter Writer(Buffer); SerializeEmbedding(EmbeddingDerivedData, Writer); RecordBuilder.AddValue(GetEmbeddingDatachunkId(), MakeSharedBufferFromArray(MoveTemp(Buffer))); } DerivedData::FCachePutRequest PutRequest{ DDCRequestName, RecordBuilder.Build(), GetCachePolicy() | ECachePolicy::SkipData }; FRequestBarrier Barrier(*this); DerivedData::GetCache().Put( { PutRequest }, *this, [AssetPtr = Asset](DerivedData::FCachePutResponse&& Response) { TRACE_CPUPROFILER_EVENT_SCOPE_STR("SemanticSearch::BuildDerivedData::DDCPutResponse"); if (Response.Status == EStatus::Ok) { UE_LOGF(LogSemanticSearch, Verbose, "Successfully stored semantic data in DDC for: %ls", *AssetPtr->GetObjectPathString()); } else { UE_LOGF(LogSemanticSearch, Verbose, "Failed to store data in DDC for: %ls (%ls)", *AssetPtr->GetObjectPathString(), *WriteToString<256>(Response.Status)); } }); BroadcastQueuedRequests(MoveTemp(EmbeddingDerivedData), MoveTemp(CaptionDerivedData), FString(), EAssetIndexFailureReason::None); } else { UE_LOGF(LogSemanticSearch, Verbose, "Data used to generate the semantic data changed while building it for: %ls, Result won't be saved to DDC since they might be inaccurate", *Asset->GetObjectPathString()); BroadcastQueuedRequests(MoveTemp(EmbeddingDerivedData), MoveTemp(CaptionDerivedData), FString(), EAssetIndexFailureReason::None); } } else { // Embedding-step failure (provider). BroadcastQueuedRequests({}, {}, MoveTemp(Embedding.ErrorMessage), Embedding.FailureReason); } }, this); } else { // Caption-step failure (provider). BroadcastQueuedRequests({}, {}, MoveTemp(Caption.ErrorMessage), Caption.FailureReason); } }, this)
548   Иначе
550     Вызывает BroadcastQueuedRequests({}, {}, FString(TEXT("No Embedding provider is active")), EAssetIndexFailureReason::Provider)
553 Иначе
556   Вызывает BroadcastQueuedRequests({}, {}, MoveTemp(ErrorMessage), ProcessorReason)
```

<a id="sym-321619"></a>

## UE::SemanticSearch::Private::FSemanticSearchBuildCacheTask::BuildDerivedData::__anon6f08568e0602::__anon6f08568e0702

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchDerivedDataBuilder.cpp, строка 468 · function

```
UE::SemanticSearch::Private::FSemanticSearchBuildCacheTask::BuildDerivedData::__anon6f08568e0602::__anon6f08568e0702(FCaptionResponse&& Caption)
```

Лямбда AST · строки 468–546

```
467 Захват лямбды — [this, EmbeddingProvider, SelfKeepAlive = AsShared()]
469 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_STR("SemanticSearch::BuildDerivedData::CaptionResponseReceived")
470 Если (Caption.ErrorMessage.IsEmpty())
472   Объявляет — FString CaptionString = Caption.Caption;
473   Вызывает EmbeddingProvider->GenerateEmbeddingAsync(CaptionString, [this, UsedCaption = MoveTemp(Caption), SelfKeepAlive = AsShared()](FEmbeddingResponse&& Embedding) mutable { TRACE_CPUPROFILER_EVENT_SCOPE_STR("SemanticSearch::BuildDerivedData::EmbeddingResponseReceived"); if (Embedding.ErrorMessage.IsEmpty()) { FCaptionDerivedData CaptionDerivedData; CaptionDerivedData.Caption = MoveTemp(UsedCaption.Caption); CaptionDerivedData.Keywords = MoveTemp(UsedCaption.Keywords); FEmbeddingDerivedData EmbeddingDerivedData; EmbeddingDerivedData.Embedding = Embedding.Embedding; if (AssetKey == GenerateCacheKey(*Asset, AssetProcessor)) { using namespace DerivedData; FCacheRecordBuilder RecordBuilder(AssetKey); // Save the caption and keywords { TArray<uint8> Buffer; FMemoryWriter Writer(Buffer); SerializeCaption(CaptionDerivedData, Writer); RecordBuilder.AddValue(GetCaptionDatachunkId(), MakeSharedBufferFromArray(MoveTemp(Buffer))); } // Save the embeddings { TArray<uint8> Buffer; FMemoryWriter Writer(Buffer); SerializeEmbedding(EmbeddingDerivedData, Writer); RecordBuilder.AddValue(GetEmbeddingDatachunkId(), MakeSharedBufferFromArray(MoveTemp(Buffer))); } DerivedData::FCachePutRequest PutRequest{ DDCRequestName, RecordBuilder.Build(), GetCachePolicy() | ECachePolicy::SkipData }; FRequestBarrier Barrier(*this); DerivedData::GetCache().Put( { PutRequest }, *this, [AssetPtr = Asset](DerivedData::FCachePutResponse&& Response) { TRACE_CPUPROFILER_EVENT_SCOPE_STR("SemanticSearch::BuildDerivedData::DDCPutResponse"); if (Response.Status == EStatus::Ok) { UE_LOGF(LogSemanticSearch, Verbose, "Successfully stored semantic data in DDC for: %ls", *AssetPtr->GetObjectPathString()); } else { UE_LOGF(LogSemanticSearch, Verbose, "Failed to store data in DDC for: %ls (%ls)", *AssetPtr->GetObjectPathString(), *WriteToString<256>(Response.Status)); } }); BroadcastQueuedRequests(MoveTemp(EmbeddingDerivedData), MoveTemp(CaptionDerivedData), FString(), EAssetIndexFailureReason::None); } else { UE_LOGF(LogSemanticSearch, Verbose, "Data used to generate the semantic data changed while building it for: %ls, Result won't be saved to DDC since they might be inaccurate", *Asset->GetObjectPathString()); BroadcastQueuedRequests(MoveTemp(EmbeddingDerivedData), MoveTemp(CaptionDerivedData), FString(), EAssetIndexFailureReason::None); } } else { // Embedding-step failure (provider). BroadcastQueuedRequests({}, {}, MoveTemp(Embedding.ErrorMessage), Embedding.FailureReason); } }, this)
541 Иначе
544   Вызывает BroadcastQueuedRequests({}, {}, MoveTemp(Caption.ErrorMessage), Caption.FailureReason)
```

<a id="sym-321620"></a>

## UE::SemanticSearch::Private::FSemanticSearchBuildCacheTask::BuildDerivedData::__anon6f08568e0602::__anon6f08568e0702::__anon6f08568e0802

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchDerivedDataBuilder.cpp, строка 474 · function

```
UE::SemanticSearch::Private::FSemanticSearchBuildCacheTask::BuildDerivedData::__anon6f08568e0602::__anon6f08568e0702::__anon6f08568e0802(FEmbeddingResponse&& Embedding)
```

Лямбда AST · строки 474–539

```
473 Захват лямбды — [this, UsedCaption = MoveTemp(Caption), SelfKeepAlive = AsShared()]
475 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_STR("SemanticSearch::BuildDerivedData::EmbeddingResponseReceived")
476 Если (Embedding.ErrorMessage.IsEmpty())
478   Объявляет — FCaptionDerivedData CaptionDerivedData;
479   Записывает в CaptionDerivedData.Caption значение MoveTemp(UsedCaption.Caption)
480   Записывает в CaptionDerivedData.Keywords значение MoveTemp(UsedCaption.Keywords)
481   Объявляет — FEmbeddingDerivedData EmbeddingDerivedData;
482   Записывает в EmbeddingDerivedData.Embedding значение Embedding.Embedding
484   Если (AssetKey == GenerateCacheKey(*Asset, AssetProcessor))
486     Объявляет — using namespace DerivedData;
488     Объявляет — FCacheRecordBuilder RecordBuilder(AssetKey);
492     Объявляет — TArray<uint8> Buffer;
493     Объявляет — FMemoryWriter Writer(Buffer);
494     Вызывает SerializeCaption(CaptionDerivedData, Writer)
495     Вызывает RecordBuilder.AddValue(GetCaptionDatachunkId(), MakeSharedBufferFromArray(MoveTemp(Buffer)))
500     Объявляет — TArray<uint8> Buffer;
501     Объявляет — FMemoryWriter Writer(Buffer);
502     Вызывает SerializeEmbedding(EmbeddingDerivedData, Writer)
503     Вызывает RecordBuilder.AddValue(GetEmbeddingDatachunkId(), MakeSharedBufferFromArray(MoveTemp(Buffer)))
506     Объявляет — DerivedData::FCachePutRequest PutRequest{ DDCRequestName, RecordBuilder.Build(), GetCachePolicy() | ECachePolicy::SkipData };
508     Объявляет — FRequestBarrier Barrier(*this);
509     Вызывает DerivedData::GetCache().Put( { PutRequest }, *this, [AssetPtr = Asset](DerivedData::FCachePutResponse&& Response) { TRACE_CPUPROFILER_EVENT_SCOPE_STR("SemanticSearch::BuildDerivedData::DDCPutResponse"); if (Response.Status == EStatus::Ok) { UE_LOGF(LogSemanticSearch, Verbose, "Successfully stored semantic data in DDC for: %ls", *AssetPtr->GetObjectPathString()); } else { UE_LOGF(LogSemanticSearch, Verbose, "Failed to store data in DDC for: %ls (%ls)", *AssetPtr->GetObjectPathString(), *WriteToString<256>(Response.Status)); } })
525     Вызывает BroadcastQueuedRequests(MoveTemp(EmbeddingDerivedData), MoveTemp(CaptionDerivedData), FString(), EAssetIndexFailureReason::None)
527   Иначе
529     Вызывает UE_LOGF(LogSemanticSearch, Verbose, "Data used to generate the semantic data changed while building it for: %ls, Result won't be saved to DDC since they might be inaccurate", *Asset->GetObjectPathString())
530     Вызывает BroadcastQueuedRequests(MoveTemp(EmbeddingDerivedData), MoveTemp(CaptionDerivedData), FString(), EAssetIndexFailureReason::None)
533 Иначе
536   Вызывает BroadcastQueuedRequests({}, {}, MoveTemp(Embedding.ErrorMessage), Embedding.FailureReason)
```

<a id="sym-321621"></a>

## UE::SemanticSearch::Private::FSemanticSearchBuildCacheTask::BuildDerivedData::__anon6f08568e0602::__anon6f08568e0702::__anon6f08568e0802::__anon6f08568e0902

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchDerivedDataBuilder.cpp, строка 513 · function

```
UE::SemanticSearch::Private::FSemanticSearchBuildCacheTask::BuildDerivedData::__anon6f08568e0602::__anon6f08568e0702::__anon6f08568e0802::__anon6f08568e0902(DerivedData::FCachePutResponse&& Response)
```

Лямбда AST · строки 513–523

```
512 Захват лямбды — [AssetPtr = Asset]
514 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_STR("SemanticSearch::BuildDerivedData::DDCPutResponse")
515 Если (Response.Status == EStatus::Ok)
517   Вызывает UE_LOGF(LogSemanticSearch, Verbose, "Successfully stored semantic data in DDC for: %ls", *AssetPtr->GetObjectPathString())
519 Иначе
521   Вызывает UE_LOGF(LogSemanticSearch, Verbose, "Failed to store data in DDC for: %ls (%ls)", *AssetPtr->GetObjectPathString(), *WriteToString<256>(Response.Status))
```

<a id="sym-321622"></a>

## UE::SemanticSearch::Private::FSemanticSearchBuildCacheTask::NoLock_GetEmbeddingRequest

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchDerivedDataBuilder.cpp, строка 562 · function

```
TUniqueFunction<void (FEmbeddingDerivedData &&,FString &&,EAssetIndexFailureReason)> UE::SemanticSearch::Private::FSemanticSearchBuildCacheTask::NoLock_GetEmbeddingRequest()
```

AST · строки 562–598

```
564 Объявляет — TArray<TUniqueFunction<void(FEmbeddingDerivedData&&, FString&&, EAssetIndexFailureReason)>, TInlineAllocator<4>> Callbacks;
565 Объявляет — bool bPreviousValue = true;
566 Вызывает HasActiveEmbeddingRequest.compare_exchange_strong(bPreviousValue, false)
567 Если (bPreviousValue)
569   Объявляет — TUniqueFunction<void(FEmbeddingDerivedData&&, FString&&, EAssetIndexFailureReason)> Callback;
570   Цикл с условием — while (QueuedEmbeddingRequests.Dequeue(Callback))
572     Вызывает Callbacks.Add(MoveTemp(Callback))
576 Если (Callbacks.IsEmpty())
578   Возвращает {}
581 Возвращает [Callbacks = MoveTemp(Callbacks)](FEmbeddingDerivedData&& EmbeddingData, FString&& ErrorMessage, EAssetIndexFailureReason Reason) mutable { for (int32 Index = 0; Index < Callbacks.Num(); ++Index) { if (Callbacks[Index]) { if (Index < Callbacks.Num() - 1) { Callbacks[Index](FEmbeddingDerivedData(EmbeddingData), FString(ErrorMessage), Reason); } else { Callbacks[Index](MoveTemp(EmbeddingData), MoveTemp(ErrorMessage), Reason); } } } }
```

<a id="sym-321623"></a>

## UE::SemanticSearch::Private::FSemanticSearchBuildCacheTask::NoLock_GetEmbeddingRequest::__anon6f08568e0a02

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchDerivedDataBuilder.cpp, строка 582 · function

```
UE::SemanticSearch::Private::FSemanticSearchBuildCacheTask::NoLock_GetEmbeddingRequest::__anon6f08568e0a02(FEmbeddingDerivedData&& EmbeddingData, FString&& ErrorMessage, EAssetIndexFailureReason Reason)
```

Лямбда AST · строки 582–597

```
581 Захват лямбды — [Callbacks = MoveTemp(Callbacks)]
583 Цикл — for (int32 Index = 0; Index < Callbacks.Num(); ++Index)
585   Если (Callbacks[Index])
587     Если (Index < Callbacks.Num() - 1)
589       Объявляет — Callbacks[Index](FEmbeddingDerivedData(EmbeddingData), FString(ErrorMessage), Reason);
591     Иначе
593       Объявляет — Callbacks[Index](MoveTemp(EmbeddingData), MoveTemp(ErrorMessage), Reason);
```

<a id="sym-321624"></a>

## UE::SemanticSearch::Private::FSemanticSearchBuildCacheTask::NoLock_GetCaptionRequests

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchDerivedDataBuilder.cpp, строка 600 · function

```
TUniqueFunction<void (FCaptionDerivedData &&,FString &&,EAssetIndexFailureReason)> UE::SemanticSearch::Private::FSemanticSearchBuildCacheTask::NoLock_GetCaptionRequests()
```

AST · строки 600–636

```
602 Объявляет — TArray<TUniqueFunction<void(FCaptionDerivedData&&, FString&&, EAssetIndexFailureReason)>, TInlineAllocator<4>> Callbacks;
603 Объявляет — bool bPreviousValue = true;
604 Вызывает HasActiveCaptionRequest.compare_exchange_strong(bPreviousValue, false)
605 Если (bPreviousValue)
607   Объявляет — TUniqueFunction<void(FCaptionDerivedData&&, FString&&, EAssetIndexFailureReason)> Callback;
608   Цикл с условием — while (QueuedCaptionRequests.Dequeue(Callback))
610     Вызывает Callbacks.Add(MoveTemp(Callback))
614 Если (Callbacks.IsEmpty())
616   Возвращает {}
619 Возвращает [Callbacks = MoveTemp(Callbacks)](FCaptionDerivedData&& CaptionData, FString&& ErrorMessage, EAssetIndexFailureReason Reason) mutable { for (int32 Index = 0; Index < Callbacks.Num(); ++Index) { if (Callbacks[Index]) { if (Index < Callbacks.Num() - 1) { Callbacks[Index](FCaptionDerivedData(CaptionData), FString(ErrorMessage), Reason); } else { Callbacks[Index](MoveTemp(CaptionData), MoveTemp(ErrorMessage), Reason); } } } }
```

<a id="sym-321625"></a>

## UE::SemanticSearch::Private::FSemanticSearchBuildCacheTask::NoLock_GetCaptionRequests::__anon6f08568e0b02

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchDerivedDataBuilder.cpp, строка 620 · function

```
UE::SemanticSearch::Private::FSemanticSearchBuildCacheTask::NoLock_GetCaptionRequests::__anon6f08568e0b02(FCaptionDerivedData&& CaptionData, FString&& ErrorMessage, EAssetIndexFailureReason Reason)
```

Лямбда AST · строки 620–635

```
619 Захват лямбды — [Callbacks = MoveTemp(Callbacks)]
621 Цикл — for (int32 Index = 0; Index < Callbacks.Num(); ++Index)
623   Если (Callbacks[Index])
625     Если (Index < Callbacks.Num() - 1)
627       Объявляет — Callbacks[Index](FCaptionDerivedData(CaptionData), FString(ErrorMessage), Reason);
629     Иначе
631       Объявляет — Callbacks[Index](MoveTemp(CaptionData), MoveTemp(ErrorMessage), Reason);
```

<a id="sym-321626"></a>

## UE::SemanticSearch::Private::FSemanticSearchBuildCacheTask::BroadcastQueuedEmbeddingRequest

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchDerivedDataBuilder.cpp, строка 638 · function

```
void UE::SemanticSearch::Private::FSemanticSearchBuildCacheTask::BroadcastQueuedEmbeddingRequest(FEmbeddingDerivedData && EmbeddingData,FString && ErrorMessage,EAssetIndexFailureReason Reason)
```

AST · строки 638–652

```
640 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_STR("SemanticSearch::BroadcastEmbeddingRequest")
641 Объявляет — TUniqueFunction<void(FEmbeddingDerivedData&&, FString&&, EAssetIndexFailureReason)> EmbeddingCallback;
643 Объявляет — FWriteScopeLock WriteLock(IsBuildingDerivedDataLock);
644 Записывает в EmbeddingCallback значение NoLock_GetEmbeddingRequest()
647 Если (EmbeddingCallback)
649   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_STR("SemanticSearch::BroadcastEmbeddingRequest::Dispatch")
650   Вызывает EmbeddingCallback(MoveTemp(EmbeddingData), MoveTemp(ErrorMessage), Reason)
```

<a id="sym-321627"></a>

## UE::SemanticSearch::Private::FSemanticSearchBuildCacheTask::BroadcastQueuedCaptionRequest

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchDerivedDataBuilder.cpp, строка 654 · function

```
void UE::SemanticSearch::Private::FSemanticSearchBuildCacheTask::BroadcastQueuedCaptionRequest(FCaptionDerivedData && CaptionData,FString && ErrorMessage,EAssetIndexFailureReason Reason)
```

AST · строки 654–668

```
656 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_STR("SemanticSearch::BroadcastCaptionRequest")
657 Объявляет — TUniqueFunction<void(FCaptionDerivedData&&, FString&&, EAssetIndexFailureReason)> CaptionCallback;
659 Объявляет — FWriteScopeLock WriteLock(IsBuildingDerivedDataLock);
660 Записывает в CaptionCallback значение NoLock_GetCaptionRequests()
663 Если (CaptionCallback)
665   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_STR("SemanticSearch::BroadcastCaptionRequest::Dispatch")
666   Вызывает CaptionCallback(MoveTemp(CaptionData), MoveTemp(ErrorMessage), Reason)
```

<a id="sym-321628"></a>

## UE::SemanticSearch::Private::FSemanticSearchBuildCacheTask::BroadcastQueuedRequests

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchDerivedDataBuilder.cpp, строка 670 · function

```
void UE::SemanticSearch::Private::FSemanticSearchBuildCacheTask::BroadcastQueuedRequests(FEmbeddingDerivedData && EmbeddingData,FCaptionDerivedData && CaptionData,FString && ErrorMessage,EAssetIndexFailureReason Reason)
```

AST · строки 670–721

```
672 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_STR("SemanticSearch::BroadcastAllRequests")
673 Объявляет — TUniqueFunction<void(FEmbeddingDerivedData&&, FString&&, EAssetIndexFailureReason)> EmbeddingCallback;
674 Объявляет — TUniqueFunction<void(FCaptionDerivedData&&, FString&&, EAssetIndexFailureReason)> CaptionCallback;
675 Объявляет — TUniqueFunction<void(FEmbeddingDerivedData&&, FCaptionDerivedData&&, FString&&, EAssetIndexFailureReason)> RecordCallback;
678 Объявляет — FWriteScopeLock WriteLock(IsBuildingDerivedDataLock);
679 Записывает в bIsBuildingDerivedData значение false
680 Записывает в EmbeddingCallback значение NoLock_GetEmbeddingRequest()
681 Записывает в CaptionCallback значение NoLock_GetCaptionRequests()
682 Записывает в RecordCallback значение NoLock_GetRecordRequests()
686 Объявляет — int32 RemainingConsumers = !!EmbeddingCallback + !!CaptionCallback + !!RecordCallback;
688 Если (EmbeddingCallback)
690   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_STR("SemanticSearch::BroadcastAllRequests::DispatchEmbedding")
691   Операция — --RemainingConsumers
692   Если (RemainingConsumers > 0)
694     Вызывает EmbeddingCallback(FEmbeddingDerivedData(EmbeddingData), FString(ErrorMessage), Reason)
696   Иначе
698     Вызывает EmbeddingCallback(MoveTemp(EmbeddingData), MoveTemp(ErrorMessage), Reason)
702 Если (RecordCallback)
704   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_STR("SemanticSearch::BroadcastAllRequests::DispatchRecord")
705   Операция — --RemainingConsumers
706   Если (RemainingConsumers > 0)
708     Вызывает RecordCallback(FEmbeddingDerivedData(EmbeddingData), FCaptionDerivedData(CaptionData), FString(ErrorMessage), Reason)
710   Иначе
712     Вызывает RecordCallback(MoveTemp(EmbeddingData), MoveTemp(CaptionData), MoveTemp(ErrorMessage), Reason)
716 Если (CaptionCallback)
718   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_STR("SemanticSearch::BroadcastAllRequests::DispatchCaption")
719   Вызывает CaptionCallback(MoveTemp(CaptionData), MoveTemp(ErrorMessage), Reason)
```

<a id="sym-321629"></a>

## UE::SemanticSearch::Private::FSemanticSearchBuildCacheTask::NoLock_GetQuantizedRequests

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchDerivedDataBuilder.cpp, строка 723 · function

```
TUniqueFunction<void (FQuantizedEmbeddingDerivedData &&,FString &&,EAssetIndexFailureReason)> UE::SemanticSearch::Private::FSemanticSearchBuildCacheTask::NoLock_GetQuantizedRequests()
```

AST · строки 723–759

```
725 Объявляет — TArray<TUniqueFunction<void(FQuantizedEmbeddingDerivedData&&, FString&&, EAssetIndexFailureReason)>, TInlineAllocator<4>> Callbacks;
726 Объявляет — bool bPreviousValue = true;
727 Вызывает HasActiveQuantizedRequest.compare_exchange_strong(bPreviousValue, false)
728 Если (bPreviousValue)
730   Объявляет — TUniqueFunction<void(FQuantizedEmbeddingDerivedData&&, FString&&, EAssetIndexFailureReason)> Callback;
731   Цикл с условием — while (QueuedQuantizedRequests.Dequeue(Callback))
733     Вызывает Callbacks.Add(MoveTemp(Callback))
737 Если (Callbacks.IsEmpty())
739   Возвращает {}
742 Возвращает [Callbacks = MoveTemp(Callbacks)](FQuantizedEmbeddingDerivedData&& Data, FString&& ErrorMessage, EAssetIndexFailureReason Reason) mutable { for (int32 Index = 0; Index < Callbacks.Num(); ++Index) { if (Callbacks[Index]) { if (Index < Callbacks.Num() - 1) { Callbacks[Index](FQuantizedEmbeddingDerivedData(Data), FString(ErrorMessage), Reason); } else { Callbacks[Index](MoveTemp(Data), MoveTemp(ErrorMessage), Reason); } } } }
```

<a id="sym-321630"></a>

## UE::SemanticSearch::Private::FSemanticSearchBuildCacheTask::NoLock_GetQuantizedRequests::__anon6f08568e0c02

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchDerivedDataBuilder.cpp, строка 743 · function

```
UE::SemanticSearch::Private::FSemanticSearchBuildCacheTask::NoLock_GetQuantizedRequests::__anon6f08568e0c02(FQuantizedEmbeddingDerivedData&& Data, FString&& ErrorMessage, EAssetIndexFailureReason Reason)
```

Лямбда AST · строки 743–758

```
742 Захват лямбды — [Callbacks = MoveTemp(Callbacks)]
744 Цикл — for (int32 Index = 0; Index < Callbacks.Num(); ++Index)
746   Если (Callbacks[Index])
748     Если (Index < Callbacks.Num() - 1)
750       Объявляет — Callbacks[Index](FQuantizedEmbeddingDerivedData(Data), FString(ErrorMessage), Reason);
752     Иначе
754       Объявляет — Callbacks[Index](MoveTemp(Data), MoveTemp(ErrorMessage), Reason);
```

<a id="sym-321631"></a>

## UE::SemanticSearch::Private::FSemanticSearchBuildCacheTask::BroadcastQueuedQuantizedRequest

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchDerivedDataBuilder.cpp, строка 761 · function

```
void UE::SemanticSearch::Private::FSemanticSearchBuildCacheTask::BroadcastQueuedQuantizedRequest(FQuantizedEmbeddingDerivedData && QuantizedData,FString && ErrorMessage,EAssetIndexFailureReason Reason)
```

AST · строки 761–770

```
763 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_STR("SemanticSearch::BroadcastQuantizedRequest")
764 Объявляет — TUniqueFunction<void(FQuantizedEmbeddingDerivedData&&, FString&&, EAssetIndexFailureReason)> QuantizedCallback = NoLock_GetQuantizedRequests();
766 Если (QuantizedCallback)
768   Вызывает QuantizedCallback(MoveTemp(QuantizedData), MoveTemp(ErrorMessage), Reason)
```

<a id="sym-321632"></a>

## UE::SemanticSearch::Private::FSemanticSearchBuildCacheTask::NoLock_GetRecordRequests

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchDerivedDataBuilder.cpp, строка 772 · function

```
TUniqueFunction<void (FEmbeddingDerivedData &&,FCaptionDerivedData &&,FString &&,EAssetIndexFailureReason)> UE::SemanticSearch::Private::FSemanticSearchBuildCacheTask::NoLock_GetRecordRequests()
```

AST · строки 772–808

```
774 Объявляет — TArray<TUniqueFunction<void(FEmbeddingDerivedData&&, FCaptionDerivedData&&, FString&&, EAssetIndexFailureReason)>, TInlineAllocator<4>> Callbacks;
775 Объявляет — bool bPreviousValue = true;
776 Вызывает HasActiveRecordRequest.compare_exchange_strong(bPreviousValue, false)
777 Если (bPreviousValue)
779   Объявляет — TUniqueFunction<void(FEmbeddingDerivedData&&, FCaptionDerivedData&&, FString&&, EAssetIndexFailureReason)> Callback;
780   Цикл с условием — while (QueuedRecordRequests.Dequeue(Callback))
782     Вызывает Callbacks.Add(MoveTemp(Callback))
786 Если (Callbacks.IsEmpty())
788   Возвращает {}
791 Возвращает [Callbacks = MoveTemp(Callbacks)](FEmbeddingDerivedData&& EmbeddingData, FCaptionDerivedData&& CaptionData, FString&& ErrorMessage, EAssetIndexFailureReason Reason) mutable { for (int32 Index = 0; Index < Callbacks.Num(); ++Index) { if (Callbacks[Index]) { if (Index < Callbacks.Num() - 1) { Callbacks[Index](FEmbeddingDerivedData(EmbeddingData), FCaptionDerivedData(CaptionData), FString(ErrorMessage), Reason); } else { Callbacks[Index](MoveTemp(EmbeddingData), MoveTemp(CaptionData), MoveTemp(ErrorMessage), Reason); } } } }
```

<a id="sym-321633"></a>

## UE::SemanticSearch::Private::FSemanticSearchBuildCacheTask::NoLock_GetRecordRequests::__anon6f08568e0d02

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchDerivedDataBuilder.cpp, строка 792 · function

```
UE::SemanticSearch::Private::FSemanticSearchBuildCacheTask::NoLock_GetRecordRequests::__anon6f08568e0d02(FEmbeddingDerivedData&& EmbeddingData, FCaptionDerivedData&& CaptionData, FString&& ErrorMessage, EAssetIndexFailureReason Reason)
```

Лямбда AST · строки 792–807

```
791 Захват лямбды — [Callbacks = MoveTemp(Callbacks)]
793 Цикл — for (int32 Index = 0; Index < Callbacks.Num(); ++Index)
795   Если (Callbacks[Index])
797     Если (Index < Callbacks.Num() - 1)
799       Объявляет — Callbacks[Index](FEmbeddingDerivedData(EmbeddingData), FCaptionDerivedData(CaptionData), FString(ErrorMessage), Reason);
801     Иначе
803       Объявляет — Callbacks[Index](MoveTemp(EmbeddingData), MoveTemp(CaptionData), MoveTemp(ErrorMessage), Reason);
```

<a id="sym-321634"></a>

## UE::SemanticSearch::Private::FSemanticSearchBuildCacheTask::BroadcastQueuedRecordRequest

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchDerivedDataBuilder.cpp, строка 810 · function

```
void UE::SemanticSearch::Private::FSemanticSearchBuildCacheTask::BroadcastQueuedRecordRequest(FEmbeddingDerivedData && EmbeddingData,FCaptionDerivedData && CaptionData,FString && ErrorMessage,EAssetIndexFailureReason Reason)
```

AST · строки 810–824

```
812 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_STR("SemanticSearch::BroadcastRecordRequest")
813 Объявляет — TUniqueFunction<void(FEmbeddingDerivedData&&, FCaptionDerivedData&&, FString&&, EAssetIndexFailureReason)> RecordCallback;
815 Объявляет — FWriteScopeLock WriteLock(IsBuildingDerivedDataLock);
816 Записывает в RecordCallback значение NoLock_GetRecordRequests()
819 Если (RecordCallback)
821   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_STR("SemanticSearch::BroadcastRecordRequest::Dispatch")
822   Вызывает RecordCallback(MoveTemp(EmbeddingData), MoveTemp(CaptionData), MoveTemp(ErrorMessage), Reason)
```

<a id="sym-321635"></a>

## UE::SemanticSearch::Private::FSemanticSearchBuildCacheTask::BuildQuantizedDerivedData

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchDerivedDataBuilder.cpp, строка 826 · function

```
void UE::SemanticSearch::Private::FSemanticSearchBuildCacheTask::BuildQuantizedDerivedData(const FIoHash & CodebookHash,bool bBuildOnMiss)
```

AST · строки 826–881

```
828 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_STR("SemanticSearch::BuildQuantizedDerivedData")
834 Вызывает GetEmbeddingData([this, CodebookHash, SelfKeepAlive = AsShared()](FEmbeddingDerivedData&& EmbeddingData, FString&& Error, EAssetIndexFailureReason Reason) { if (!Error.IsEmpty() || EmbeddingData.Embedding.IsEmpty()) { BroadcastQueuedQuantizedRequest(FQuantizedEmbeddingDerivedData(), MoveTemp(Error), Reason); return; } // Quantize on the consumer thread to avoid racing with index mutations (Need to revisit the pattern for that one) // SelfKeepAlive pins `this` until after the FRequestBarrier below exits — broadcasting can release the last // strong ref (held by batch state) and self-destruct this FRequestOwner mid-callback otherwise. FHybridSearchIndex::Get().QuantizeAsync(MoveTemp(EmbeddingData.Embedding), [this, CodebookHash, SelfKeepAlive = AsShared()](TArray<uint8>&& QuantizedCodes, bool bSuccess) { if (!bSuccess || QuantizedCodes.IsEmpty()) { // Quantized index isn't trained — treat as retryable (once trained, the next attempt will succeed). BroadcastQueuedQuantizedRequest(FQuantizedEmbeddingDerivedData(), FString(TEXT("No trained quantized index")), EAssetIndexFailureReason::Provider); return; } FQuantizedEmbeddingDerivedData QuantizedData; QuantizedData.QuantizedEmbedding = MoveTemp(QuantizedCodes); // Write to DDC using namespace DerivedData; FCacheKey QuantizedKey = GenerateQuantizedCacheKey(AssetKey, CodebookHash); FCacheRecordBuilder RecordBuilder(QuantizedKey); TArray<uint8> Buffer; FMemoryWriter Writer(Buffer); SerializeQuantizedEmbedding(QuantizedData, Writer); RecordBuilder.AddValue(GetQuantizedEmbeddingDatachunkId(), MakeSharedBufferFromArray(MoveTemp(Buffer))); FCachePutRequest PutRequest{ DDCRequestName, RecordBuilder.Build(), GetCachePolicy() | ECachePolicy::SkipData }; FRequestBarrier Barrier(*this); GetCache().Put({ PutRequest }, *this, [AssetPtr = Asset](FCachePutResponse&& Response) { if (Response.Status != DerivedData::EStatus::Ok) { UE_LOGF(LogSemanticSearch, Verbose, "Failed to store quantized codes in DDC for: %ls", *AssetPtr->GetObjectPathString()); } }); BroadcastQueuedQuantizedRequest(MoveTemp(QuantizedData), FString(), EAssetIndexFailureReason::None); }); }, bBuildOnMiss)
```

<a id="sym-321636"></a>

## UE::SemanticSearch::Private::FSemanticSearchBuildCacheTask::BuildQuantizedDerivedData::__anon6f08568e0e02

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchDerivedDataBuilder.cpp, строка 835 · function

```
UE::SemanticSearch::Private::FSemanticSearchBuildCacheTask::BuildQuantizedDerivedData::__anon6f08568e0e02(FEmbeddingDerivedData&& EmbeddingData, FString&& Error, EAssetIndexFailureReason Reason)
```

Лямбда AST · строки 835–880

```
834 Захват лямбды — [this, CodebookHash, SelfKeepAlive = AsShared()]
836 Если (!Error.IsEmpty() || EmbeddingData.Embedding.IsEmpty())
838   Вызывает BroadcastQueuedQuantizedRequest(FQuantizedEmbeddingDerivedData(), MoveTemp(Error), Reason)
839   Завершает вызов без значения
845 Вызывает FHybridSearchIndex::Get().QuantizeAsync(MoveTemp(EmbeddingData.Embedding), [this, CodebookHash, SelfKeepAlive = AsShared()](TArray<uint8>&& QuantizedCodes, bool bSuccess) { if (!bSuccess || QuantizedCodes.IsEmpty()) { // Quantized index isn't trained — treat as retryable (once trained, the next attempt will succeed). BroadcastQueuedQuantizedRequest(FQuantizedEmbeddingDerivedData(), FString(TEXT("No trained quantized index")), EAssetIndexFailureReason::Provider); return; } FQuantizedEmbeddingDerivedData QuantizedData; QuantizedData.QuantizedEmbedding = MoveTemp(QuantizedCodes); // Write to DDC using namespace DerivedData; FCacheKey QuantizedKey = GenerateQuantizedCacheKey(AssetKey, CodebookHash); FCacheRecordBuilder RecordBuilder(QuantizedKey); TArray<uint8> Buffer; FMemoryWriter Writer(Buffer); SerializeQuantizedEmbedding(QuantizedData, Writer); RecordBuilder.AddValue(GetQuantizedEmbeddingDatachunkId(), MakeSharedBufferFromArray(MoveTemp(Buffer))); FCachePutRequest PutRequest{ DDCRequestName, RecordBuilder.Build(), GetCachePolicy() | ECachePolicy::SkipData }; FRequestBarrier Barrier(*this); GetCache().Put({ PutRequest }, *this, [AssetPtr = Asset](FCachePutResponse&& Response) { if (Response.Status != DerivedData::EStatus::Ok) { UE_LOGF(LogSemanticSearch, Verbose, "Failed to store quantized codes in DDC for: %ls", *AssetPtr->GetObjectPathString()); } }); BroadcastQueuedQuantizedRequest(MoveTemp(QuantizedData), FString(), EAssetIndexFailureReason::None); })
```

<a id="sym-321637"></a>

## UE::SemanticSearch::Private::FSemanticSearchBuildCacheTask::BuildQuantizedDerivedData::__anon6f08568e0e02::__anon6f08568e0f02

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchDerivedDataBuilder.cpp, строка 847 · function

```
UE::SemanticSearch::Private::FSemanticSearchBuildCacheTask::BuildQuantizedDerivedData::__anon6f08568e0e02::__anon6f08568e0f02(TArray<uint8>&& QuantizedCodes, bool bSuccess)
```

Лямбда AST · строки 847–879

```
846 Захват лямбды — [this, CodebookHash, SelfKeepAlive = AsShared()]
848 Если (!bSuccess || QuantizedCodes.IsEmpty())
851   Вызывает BroadcastQueuedQuantizedRequest(FQuantizedEmbeddingDerivedData(), FString(TEXT("No trained quantized index")), EAssetIndexFailureReason::Provider)
852   Завершает вызов без значения
855 Объявляет — FQuantizedEmbeddingDerivedData QuantizedData;
856 Записывает в QuantizedData.QuantizedEmbedding значение MoveTemp(QuantizedCodes)
859 Объявляет — using namespace DerivedData;
860 Объявляет — FCacheKey QuantizedKey = GenerateQuantizedCacheKey(AssetKey, CodebookHash);
861 Объявляет — FCacheRecordBuilder RecordBuilder(QuantizedKey);
862 Объявляет — TArray<uint8> Buffer;
863 Объявляет — FMemoryWriter Writer(Buffer);
864 Вызывает SerializeQuantizedEmbedding(QuantizedData, Writer)
865 Вызывает RecordBuilder.AddValue(GetQuantizedEmbeddingDatachunkId(), MakeSharedBufferFromArray(MoveTemp(Buffer)))
867 Объявляет — FCachePutRequest PutRequest{ DDCRequestName, RecordBuilder.Build(), GetCachePolicy() | ECachePolicy::SkipData };
868 Объявляет — FRequestBarrier Barrier(*this);
869 Вызывает GetCache().Put({ PutRequest }, *this, [AssetPtr = Asset](FCachePutResponse&& Response) { if (Response.Status != DerivedData::EStatus::Ok) { UE_LOGF(LogSemanticSearch, Verbose, "Failed to store quantized codes in DDC for: %ls", *AssetPtr->GetObjectPathString()); } })
878 Вызывает BroadcastQueuedQuantizedRequest(MoveTemp(QuantizedData), FString(), EAssetIndexFailureReason::None)
```

<a id="sym-321638"></a>

## UE::SemanticSearch::Private::FSemanticSearchBuildCacheTask::BuildQuantizedDerivedData::__anon6f08568e0e02::__anon6f08568e0f02::__anon6f08568e1002

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchDerivedDataBuilder.cpp, строка 871 · function

```
UE::SemanticSearch::Private::FSemanticSearchBuildCacheTask::BuildQuantizedDerivedData::__anon6f08568e0e02::__anon6f08568e0f02::__anon6f08568e1002(FCachePutResponse&& Response)
```

Лямбда AST · строки 871–876

```
870 Захват лямбды — [AssetPtr = Asset]
872 Если (Response.Status != DerivedData::EStatus::Ok)
874   Вызывает UE_LOGF(LogSemanticSearch, Verbose, "Failed to store quantized codes in DDC for: %ls", *AssetPtr->GetObjectPathString())
```

<a id="sym-321639"></a>

## UE::SemanticSearch::Private::FBatchGetRecordState::FBatchGetRecordState

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchDerivedDataBuilder.cpp, строка 898 · function

```
UE::SemanticSearch::Private::FBatchGetRecordState::FBatchGetRecordState(TFunction<void (const FAssetData &,FEmbeddingDerivedData &&,FCaptionDerivedData &&,FString &&,EAssetIndexFailureReason)> && InCallback,bool bInBuildOnMiss)
```

AST · строки 898–904

```
901 Инициализирует — : Callback(MoveTemp(InCallback)) , bBuildOnMiss(bInBuildOnMiss)
903 Пустое тело функции.
```

<a id="sym-321640"></a>

## UE::SemanticSearch::Private::FSemanticSearchBuildCacheTask::BatchGetRecordData

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchDerivedDataBuilder.cpp, строка 907 · function

```
void UE::SemanticSearch::Private::FSemanticSearchBuildCacheTask::BatchGetRecordData(TArray<FBatchDDCEntry> && Entries,TFunction<void (const FAssetData &,FEmbeddingDerivedData &&,FCaptionDerivedData &&,FString &&,EAssetIndexFailureReason)> OnAssetResult,bool bBuildOnMiss)
```

AST · строки 907–1009

```
912 Объявляет — using namespace DerivedData;
914 Если (Entries.IsEmpty())
916   Завершает вызов без значения
919 Объявляет — TSharedRef<FBatchGetRecordState> BatchState = MakeShared<FBatchGetRecordState>(MoveTemp(OnAssetResult), bBuildOnMiss);
920 Объявляет — TArray<FCacheGetRequest> Requests;
921 Вызывает Requests.Reserve(Entries.Num())
923 Записывает в BatchState->Entries значение MoveTemp(Entries)
925 Цикл — for (int32 i = 0; i < BatchState->Entries.Num(); ++i)
927   Объявляет — const FBatchDDCEntry& Entry = BatchState->Entries[i];
929   Объявляет — FCacheGetRequest Request;
930   Записывает в Request.Name значение Entry.Task->GetDDCRequestName()
931   Записывает в Request.Key значение Entry.CacheKey
932   Записывает в Request.Policy значение GetCachePolicy()
933   Записывает в Request.UserData значение static_cast<uint64>(i)
934   Вызывает Requests.Add(MoveTemp(Request))
937 Объявляет — auto OnResponse = [BatchState](FCacheGetResponse&& Response) { const int32 EntryIndex = static_cast<int32>(Response.UserData); FBatchDDCEntry& Entry = BatchState->Entries[EntryIndex]; if (Response.Status == EStatus::Ok) { FEmbeddingDerivedData EmbData; const FValueWithId& EmbVal = Response.Record.GetValue(GetEmbeddingDatachunkId()); if (EmbVal.HasData()) { FSharedBuffer Buf = EmbVal.GetData().Decompress(); FMemoryReaderView Reader(Buf.GetView(), true); SerializeEmbedding(EmbData, Reader); } FCaptionDerivedData CapData; const FValueWithId& CapVal = Response.Record.GetValue(GetCaptionDatachunkId()); if (CapVal.HasData()) { FSharedBuffer Buf = CapVal.GetData().Decompress(); FMemoryReaderView Reader(Buf.GetView(), true); SerializeCaption(CapData, Reader); } BatchState->Callback(Entry.Asset, MoveTemp(EmbData), MoveTemp(CapData), FString(), EAssetIndexFailureReason::None); } else if (Response.Status != EStatus::Canceled) { // The chunk owner is separate from the per-task FRequestOwner cancelled by CancelAllTasks, // so a miss can still land after cancel. so Early exit before dispatching a build. if (Entry.Task && Entry.Task->IsCanceled()) { BatchState->Callback(Entry.Asset, FEmbeddingDerivedData(), FCaptionDerivedData(), FString(TEXT("Cancelled")), EAssetIndexFailureReason::None); } // We already know DDC missed from the batch Get, so skip the redundant lookup and go straight to a build. else if (BatchState->bBuildOnMiss && Entry.Task) { Entry.Task->BuildRecordData( [Asset = FAssetData(Entry.Asset), Callback = BatchState->Callback]( FEmbeddingDerivedData&& EmbData, FCaptionDerivedData&& CapData, FString&& Error, EAssetIndexFailureReason Reason) mutable { Callback(Asset, MoveTemp(EmbData), MoveTemp(CapData), MoveTemp(Error), Reason); }); } else { // Cache miss without a build fallback — not a failure to mark. BatchState->Callback(Entry.Asset, FEmbeddingDerivedData(), FCaptionDerivedData(), FString(TEXT("Not cached")), EAssetIndexFailureReason::None); } } else { // Cancel — not a failure to mark. BatchState->Callback(Entry.Asset, FEmbeddingDerivedData(), FCaptionDerivedData(), FString(TEXT("Cancelled")), EAssetIndexFailureReason::None); } };
999 Объявляет — const int32 NumRequests = Requests.Num();
1000 Вызывает BatchState->ChunkOwners.Reserve(FMath::DivideAndRoundUp(NumRequests, MaxDDCBatchSize))
1001 Цикл — for (int32 ChunkStart = 0; ChunkStart < NumRequests; ChunkStart += MaxDDCBatchSize)
1003   Объявляет — const int32 ChunkCount = FMath::Min(MaxDDCBatchSize, NumRequests - ChunkStart);
1004   Объявляет — FRequestOwner& ChunkOwner = *BatchState->ChunkOwners.Add_GetRef(MakeUnique<FRequestOwner>(EPriority::Low));
1005   Вызывает ChunkOwner.KeepAlive()
1006   Объявляет — FRequestBarrier Barrier(ChunkOwner);
1007   Вызывает GetCache().Get(MakeArrayView(Requests.GetData() + ChunkStart, ChunkCount), ChunkOwner, OnResponse)
```

<a id="sym-321641"></a>

## UE::SemanticSearch::Private::FSemanticSearchBuildCacheTask::BatchGetRecordData::__anon6f08568e1102

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchDerivedDataBuilder.cpp, строка 938 · function

```
UE::SemanticSearch::Private::FSemanticSearchBuildCacheTask::BatchGetRecordData::__anon6f08568e1102(FCacheGetResponse&& Response)
```

Лямбда AST · строки 938–996

```
937 Захват лямбды — [BatchState]
939 Объявляет — const int32 EntryIndex = static_cast<int32>(Response.UserData);
940 Объявляет — FBatchDDCEntry& Entry = BatchState->Entries[EntryIndex];
942 Если (Response.Status == EStatus::Ok)
944   Объявляет — FEmbeddingDerivedData EmbData;
945   Объявляет — const FValueWithId& EmbVal = Response.Record.GetValue(GetEmbeddingDatachunkId());
946   Если (EmbVal.HasData())
948     Объявляет — FSharedBuffer Buf = EmbVal.GetData().Decompress();
949     Объявляет — FMemoryReaderView Reader(Buf.GetView(), true);
950     Вызывает SerializeEmbedding(EmbData, Reader)
953   Объявляет — FCaptionDerivedData CapData;
954   Объявляет — const FValueWithId& CapVal = Response.Record.GetValue(GetCaptionDatachunkId());
955   Если (CapVal.HasData())
957     Объявляет — FSharedBuffer Buf = CapVal.GetData().Decompress();
958     Объявляет — FMemoryReaderView Reader(Buf.GetView(), true);
959     Вызывает SerializeCaption(CapData, Reader)
962   Вызывает BatchState->Callback(Entry.Asset, MoveTemp(EmbData), MoveTemp(CapData), FString(), EAssetIndexFailureReason::None)
964 Иначе
964   Если (Response.Status != EStatus::Canceled)
968     Если (Entry.Task && Entry.Task->IsCanceled())
970       Вызывает BatchState->Callback(Entry.Asset, FEmbeddingDerivedData(), FCaptionDerivedData(), FString(TEXT("Cancelled")), EAssetIndexFailureReason::None)
973     Иначе
973       Если (BatchState->bBuildOnMiss && Entry.Task)
975         Вызывает Entry.Task->BuildRecordData( [Asset = FAssetData(Entry.Asset), Callback = BatchState->Callback]( FEmbeddingDerivedData&& EmbData, FCaptionDerivedData&& CapData, FString&& Error, EAssetIndexFailureReason Reason) mutable { Callback(Asset, MoveTemp(EmbData), MoveTemp(CapData), MoveTemp(Error), Reason); })
985       Иначе
988         Вызывает BatchState->Callback(Entry.Asset, FEmbeddingDerivedData(), FCaptionDerivedData(), FString(TEXT("Not cached")), EAssetIndexFailureReason::None)
991   Иначе
994     Вызывает BatchState->Callback(Entry.Asset, FEmbeddingDerivedData(), FCaptionDerivedData(), FString(TEXT("Cancelled")), EAssetIndexFailureReason::None)
```

<a id="sym-321642"></a>

## UE::SemanticSearch::Private::FSemanticSearchBuildCacheTask::BatchGetRecordData::__anon6f08568e1102::__anon6f08568e1202

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchDerivedDataBuilder.cpp, строка 981 · function

```
UE::SemanticSearch::Private::FSemanticSearchBuildCacheTask::BatchGetRecordData::__anon6f08568e1102::__anon6f08568e1202( FEmbeddingDerivedData&& EmbData, FCaptionDerivedData&& CapData, FString&& Error, EAssetIndexFailureReason Reason)
```

Лямбда AST · строки 981–983

```
976 Захват лямбды — [Asset = FAssetData(Entry.Asset), Callback = BatchState->Callback]
982 Вызывает Callback(Asset, MoveTemp(EmbData), MoveTemp(CapData), MoveTemp(Error), Reason)
```

<a id="sym-321643"></a>

## UE::SemanticSearch::Private::FBatchGetQuantizedState::FBatchGetQuantizedState

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchDerivedDataBuilder.cpp, строка 1046 · function

```
UE::SemanticSearch::Private::FBatchGetQuantizedState::FBatchGetQuantizedState(TFunction<void (const FAssetData &,FCaptionDerivedData &&,FQuantizedEmbeddingDerivedData &&,FString &&,EAssetIndexFailureReason)> && InCallback,bool bInBuildOnMiss,const FIoHash & InCodebookHash)
```

AST · строки 1046–1053

```
1049 Инициализирует — : Callback(MoveTemp(InCallback)) , bBuildOnMiss(bInBuildOnMiss) , CodebookHash(InCodebookHash)
1052 Пустое тело функции.
```

<a id="sym-321644"></a>

## UE::SemanticSearch::Private::FSemanticSearchBuildCacheTask::BatchGetQuantizedRecordData

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchDerivedDataBuilder.cpp, строка 1056 · function

```
void UE::SemanticSearch::Private::FSemanticSearchBuildCacheTask::BatchGetQuantizedRecordData(TArray<FBatchDDCEntry> && Entries,const FIoHash & CodebookHash,TFunction<void (const FAssetData &,FCaptionDerivedData &&,FQuantizedEmbeddingDerivedData &&,FString &&,EAssetIndexFailureReason)> OnAssetResult,bool bBuildOnMiss)
```

AST · строки 1056–1254

```
1062 Объявляет — using namespace DerivedData;
1064 Если (Entries.IsEmpty())
1066   Завершает вызов без значения
1069 Объявляет — TSharedRef<FBatchGetQuantizedState> BatchState = MakeShared<FBatchGetQuantizedState>(MoveTemp(OnAssetResult), bBuildOnMiss, CodebookHash);
1070 Объявляет — TArray<FCacheGetChunkRequest> BaseRequests;
1071 Объявляет — TArray<FCacheGetRequest> QuantizedRequests;
1072 Вызывает BaseRequests.Reserve(Entries.Num())
1073 Вызывает QuantizedRequests.Reserve(Entries.Num())
1074 Вызывает BatchState->Entries.Reserve(Entries.Num())
1076 Цикл — for (int32 i = 0; i < Entries.Num(); ++i)
1078   Объявляет — FBatchDDCEntry& Entry = Entries[i];
1079   Объявляет — FCacheKey QuantizedKey = GenerateQuantizedCacheKey(Entry.CacheKey, CodebookHash);
1081   Объявляет — const uint64 EntryIdx = static_cast<uint64>(BatchState->Entries.Num());
1085   Объявляет — FCacheGetChunkRequest Request;
1086   Записывает в Request.Name значение Entry.Task->GetDDCRequestName()
1087   Записывает в Request.Key значение Entry.CacheKey
1088   Записывает в Request.Id значение GetCaptionDatachunkId()
1089   Записывает в Request.Policy значение GetCachePolicy()
1090   Записывает в Request.UserData значение EntryIdx
1091   Вызывает BaseRequests.Add(MoveTemp(Request))
1096   Объявляет — FCacheGetRequest Request;
1097   Записывает в Request.Name значение Entry.Task->GetDDCRequestName()
1098   Записывает в Request.Key значение QuantizedKey
1099   Записывает в Request.Policy значение GetCachePolicy()
1100   Записывает в Request.UserData значение EntryIdx
1101   Вызывает QuantizedRequests.Add(MoveTemp(Request))
1104   Вызывает BatchState->Entries.Add({ MoveTemp(Entry.Asset), MoveTemp(Entry.Task), MoveTemp(Entry.CacheKey), MoveTemp(QuantizedKey) })
1105   Вызывает BatchState->Trackers.Add(MakeUnique<FBatchGetQuantizedState::FPerAssetTracker>())
1108 Объявляет — auto TryFireCallback = [BatchState](int32 EntryIndex) { FBatchGetQuantizedState::FPerAssetTracker& Tracker = *BatchState->Trackers[EntryIndex]; if (Tracker.CompletedCount.fetch_add(1, std::memory_order_acq_rel) == 1) { // Fix this. FScopeLock ScopeLock(&Tracker.Lock); BatchState->Callback(BatchState->Entries[EntryIndex].Asset, MoveTemp(Tracker.CaptionResult), MoveTemp(Tracker.QuantizedResult), MoveTemp(Tracker.Error), Tracker.Reason); } };
1121 Объявляет — auto OnBaseResponse = [BatchState, TryFireCallback](FCacheGetChunkResponse&& Response) { const int32 EntryIndex = static_cast<int32>(Response.UserData); FBatchGetQuantizedState::FPerAssetTracker& Tracker = *BatchState->Trackers[EntryIndex]; FBatchGetQuantizedState::FEntry& Entry = BatchState->Entries[EntryIndex]; if (Response.Status == EStatus::Ok && Response.RawData.GetSize() > 0) { FCaptionDerivedData CapData; FMemoryReaderView Reader(Response.RawData.GetView(), true); SerializeCaption(CapData, Reader); Response.RawData.Reset(); FScopeLock ScopeLock(&Tracker.Lock); Tracker.CaptionResult = MoveTemp(CapData); } else if (Response.Status != EStatus::Canceled && BatchState->bBuildOnMiss && Entry.Task && !Entry.Task->IsCanceled()) { // We already know DDC missed from the batch Get, so skip the redundant lookup and go straight to a build. Entry.Task->BuildCaptionData( [BatchState, EntryIndex, TryFireCallback]( FCaptionDerivedData&& CapData, FString&& Error, EAssetIndexFailureReason Reason) mutable { FBatchGetQuantizedState::FPerAssetTracker& FallbackTracker = *BatchState->Trackers[EntryIndex]; { FScopeLock ScopeLock(&FallbackTracker.Lock); FallbackTracker.CaptionResult = MoveTemp(CapData); if (!Error.IsEmpty() && FallbackTracker.Error.IsEmpty()) { FallbackTracker.Error = MoveTemp(Error); FallbackTracker.Reason = Reason; } } TryFireCallback(EntryIndex); }); return; // TryFireCallback will be invoked by the nested callback } else if (Response.Status != EStatus::Canceled) { // Cache miss without a build fallback — not a failure to mark. FScopeLock ScopeLock(&Tracker.Lock); if (Tracker.Error.IsEmpty()) { Tracker.Error = TEXT("Caption cache miss"); } } else { // Cancel — not a failure to mark. FScopeLock ScopeLock(&Tracker.Lock); Tracker.Error = TEXT("Cancelled"); } TryFireCallback(EntryIndex); };
1178 Объявляет — auto OnQuantizedResponse = [BatchState, TryFireCallback](FCacheGetResponse&& Response) { const int32 EntryIndex = static_cast<int32>(Response.UserData); FBatchGetQuantizedState::FPerAssetTracker& Tracker = *BatchState->Trackers[EntryIndex]; FBatchGetQuantizedState::FEntry& Entry = BatchState->Entries[EntryIndex]; if (Response.Status == EStatus::Ok) { const FValueWithId& QVal = Response.Record.GetValue(GetQuantizedEmbeddingDatachunkId()); if (QVal.HasData()) { FQuantizedEmbeddingDerivedData QData; FSharedBuffer Buf = QVal.GetData().Decompress(); FMemoryReaderView Reader(Buf.GetView(), true); SerializeQuantizedEmbedding(QData, Reader); FScopeLock ScopeLock(&Tracker.Lock); Tracker.QuantizedResult = MoveTemp(QData); } } else if (Response.Status != EStatus::Canceled && BatchState->bBuildOnMiss && Entry.Task && !Entry.Task->IsCanceled()) { // We already know DDC missed from the batch Get, so skip the redundant lookup and go straight to a build. Entry.Task->BuildQuantizedEmbeddingData(BatchState->CodebookHash, [BatchState, EntryIndex, TryFireCallback]( FQuantizedEmbeddingDerivedData&& QData, FString&& Error, EAssetIndexFailureReason Reason) mutable { FBatchGetQuantizedState::FPerAssetTracker& FallbackTracker = *BatchState->Trackers[EntryIndex]; { FScopeLock ScopeLock(&FallbackTracker.Lock); FallbackTracker.QuantizedResult = MoveTemp(QData); if (!Error.IsEmpty() && FallbackTracker.Error.IsEmpty()) { FallbackTracker.Error = MoveTemp(Error); FallbackTracker.Reason = Reason; } } TryFireCallback(EntryIndex); }); return; // TryFireCallback called by the nested callback } else { // Cache miss / cancel — not a failure to mark. FScopeLock ScopeLock(&Tracker.Lock); if (Tracker.Error.IsEmpty()) { Tracker.Error = Response.Status == EStatus::Canceled ? TEXT("Cancelled") : TEXT("Not cached"); } } TryFireCallback(EntryIndex); };
1234 Объявляет — const int32 NumBaseRequests = BaseRequests.Num();
1235 Вызывает check(QuantizedRequests.Num() == BaseRequests.Num())
1236 Объявляет — const int32 NumChunks = FMath::DivideAndRoundUp(NumBaseRequests, MaxDDCBatchSize);
1237 Вызывает BatchState->BaseChunkOwners.Reserve(NumChunks)
1238 Вызывает BatchState->QuantizedChunkOwners.Reserve(NumChunks)
1239 Цикл — for (int32 ChunkStart = 0; ChunkStart < NumBaseRequests; ChunkStart += MaxDDCBatchSize)
1241   Объявляет — const int32 ChunkCount = FMath::Min(MaxDDCBatchSize, NumBaseRequests - ChunkStart);
1243   Объявляет — FRequestOwner& BaseChunkOwner = *BatchState->BaseChunkOwners.Add_GetRef(MakeUnique<FRequestOwner>(EPriority::Low));
1244   Вызывает BaseChunkOwner.KeepAlive()
1245   Объявляет — FRequestOwner& QuantizedChunkOwner = *BatchState->QuantizedChunkOwners.Add_GetRef(MakeUnique<FRequestOwner>(EPriority::Low));
1246   Вызывает QuantizedChunkOwner.KeepAlive()
1248   Объявляет — FRequestBarrier BaseBarrier(BaseChunkOwner);
1249   Объявляет — FRequestBarrier QuantizedBarrier(QuantizedChunkOwner);
1250   Вызывает GetCache().GetChunks(MakeArrayView(BaseRequests.GetData() + ChunkStart, ChunkCount), BaseChunkOwner, OnBaseResponse)
1251   Вызывает GetCache().Get(MakeArrayView(QuantizedRequests.GetData() + ChunkStart, ChunkCount), QuantizedChunkOwner, OnQuantizedResponse)
```

<a id="sym-321645"></a>

## UE::SemanticSearch::Private::FSemanticSearchBuildCacheTask::BatchGetQuantizedRecordData::__anon6f08568e1302

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchDerivedDataBuilder.cpp, строка 1109 · function

```
UE::SemanticSearch::Private::FSemanticSearchBuildCacheTask::BatchGetQuantizedRecordData::__anon6f08568e1302(int32 EntryIndex)
```

Лямбда AST · строки 1109–1118

```
1108 Захват лямбды — [BatchState]
1110 Объявляет — FBatchGetQuantizedState::FPerAssetTracker& Tracker = *BatchState->Trackers[EntryIndex];
1111 Если (Tracker.CompletedCount.fetch_add(1, std::memory_order_acq_rel) == 1)
1115   Объявляет — FScopeLock ScopeLock(&Tracker.Lock);
1116   Вызывает BatchState->Callback(BatchState->Entries[EntryIndex].Asset, MoveTemp(Tracker.CaptionResult), MoveTemp(Tracker.QuantizedResult), MoveTemp(Tracker.Error), Tracker.Reason)
```

<a id="sym-321646"></a>

## UE::SemanticSearch::Private::FSemanticSearchBuildCacheTask::BatchGetQuantizedRecordData::__anon6f08568e1402

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchDerivedDataBuilder.cpp, строка 1122 · function

```
UE::SemanticSearch::Private::FSemanticSearchBuildCacheTask::BatchGetQuantizedRecordData::__anon6f08568e1402(FCacheGetChunkResponse&& Response)
```

Лямбда AST · строки 1122–1175

```
1121 Захват лямбды — [BatchState, TryFireCallback]
1123 Объявляет — const int32 EntryIndex = static_cast<int32>(Response.UserData);
1124 Объявляет — FBatchGetQuantizedState::FPerAssetTracker& Tracker = *BatchState->Trackers[EntryIndex];
1125 Объявляет — FBatchGetQuantizedState::FEntry& Entry = BatchState->Entries[EntryIndex];
1127 Если (Response.Status == EStatus::Ok && Response.RawData.GetSize() > 0)
1129   Объявляет — FCaptionDerivedData CapData;
1130   Объявляет — FMemoryReaderView Reader(Response.RawData.GetView(), true);
1131   Вызывает SerializeCaption(CapData, Reader)
1132   Вызывает Response.RawData.Reset()
1134   Объявляет — FScopeLock ScopeLock(&Tracker.Lock);
1135   Записывает в Tracker.CaptionResult значение MoveTemp(CapData)
1137 Иначе
1137   Если (Response.Status != EStatus::Canceled && BatchState->bBuildOnMiss && Entry.Task && !Entry.Task->IsCanceled())
1140     Вызывает Entry.Task->BuildCaptionData( [BatchState, EntryIndex, TryFireCallback]( FCaptionDerivedData&& CapData, FString&& Error, EAssetIndexFailureReason Reason) mutable { FBatchGetQuantizedState::FPerAssetTracker& FallbackTracker = *BatchState->Trackers[EntryIndex]; { FScopeLock ScopeLock(&FallbackTracker.Lock); FallbackTracker.CaptionResult = MoveTemp(CapData); if (!Error.IsEmpty() && FallbackTracker.Error.IsEmpty()) { FallbackTracker.Error = MoveTemp(Error); FallbackTracker.Reason = Reason; } } TryFireCallback(EntryIndex); })
1156     Завершает вызов без значения
1158   Иначе
1158     Если (Response.Status != EStatus::Canceled)
1161       Объявляет — FScopeLock ScopeLock(&Tracker.Lock);
1162       Если (Tracker.Error.IsEmpty())
1164         Записывает в Tracker.Error значение TEXT("Caption cache miss")
1167     Иначе
1170       Объявляет — FScopeLock ScopeLock(&Tracker.Lock);
1171       Записывает в Tracker.Error значение TEXT("Cancelled")
1174 Вызывает TryFireCallback(EntryIndex)
```

<a id="sym-321647"></a>

## UE::SemanticSearch::Private::FSemanticSearchBuildCacheTask::BatchGetQuantizedRecordData::__anon6f08568e1402::__anon6f08568e1502

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchDerivedDataBuilder.cpp, строка 1143 · function

```
UE::SemanticSearch::Private::FSemanticSearchBuildCacheTask::BatchGetQuantizedRecordData::__anon6f08568e1402::__anon6f08568e1502( FCaptionDerivedData&& CapData, FString&& Error, EAssetIndexFailureReason Reason)
```

Лямбда AST · строки 1143–1155

```
1141 Захват лямбды — [BatchState, EntryIndex, TryFireCallback]
1144 Объявляет — FBatchGetQuantizedState::FPerAssetTracker& FallbackTracker = *BatchState->Trackers[EntryIndex];
1146 Объявляет — FScopeLock ScopeLock(&FallbackTracker.Lock);
1147 Записывает в FallbackTracker.CaptionResult значение MoveTemp(CapData)
1148 Если (!Error.IsEmpty() && FallbackTracker.Error.IsEmpty())
1150   Записывает в FallbackTracker.Error значение MoveTemp(Error)
1151   Записывает в FallbackTracker.Reason значение Reason
1154 Вызывает TryFireCallback(EntryIndex)
```

<a id="sym-321648"></a>

## UE::SemanticSearch::Private::FSemanticSearchBuildCacheTask::BatchGetQuantizedRecordData::__anon6f08568e1602

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchDerivedDataBuilder.cpp, строка 1179 · function

```
UE::SemanticSearch::Private::FSemanticSearchBuildCacheTask::BatchGetQuantizedRecordData::__anon6f08568e1602(FCacheGetResponse&& Response)
```

Лямбда AST · строки 1179–1230

```
1178 Захват лямбды — [BatchState, TryFireCallback]
1180 Объявляет — const int32 EntryIndex = static_cast<int32>(Response.UserData);
1181 Объявляет — FBatchGetQuantizedState::FPerAssetTracker& Tracker = *BatchState->Trackers[EntryIndex];
1182 Объявляет — FBatchGetQuantizedState::FEntry& Entry = BatchState->Entries[EntryIndex];
1184 Если (Response.Status == EStatus::Ok)
1186   Объявляет — const FValueWithId& QVal = Response.Record.GetValue(GetQuantizedEmbeddingDatachunkId());
1187   Если (QVal.HasData())
1189     Объявляет — FQuantizedEmbeddingDerivedData QData;
1190     Объявляет — FSharedBuffer Buf = QVal.GetData().Decompress();
1191     Объявляет — FMemoryReaderView Reader(Buf.GetView(), true);
1192     Вызывает SerializeQuantizedEmbedding(QData, Reader)
1194     Объявляет — FScopeLock ScopeLock(&Tracker.Lock);
1195     Записывает в Tracker.QuantizedResult значение MoveTemp(QData)
1198 Иначе
1198   Если (Response.Status != EStatus::Canceled && BatchState->bBuildOnMiss && Entry.Task && !Entry.Task->IsCanceled())
1201     Вызывает Entry.Task->BuildQuantizedEmbeddingData(BatchState->CodebookHash, [BatchState, EntryIndex, TryFireCallback]( FQuantizedEmbeddingDerivedData&& QData, FString&& Error, EAssetIndexFailureReason Reason) mutable { FBatchGetQuantizedState::FPerAssetTracker& FallbackTracker = *BatchState->Trackers[EntryIndex]; { FScopeLock ScopeLock(&FallbackTracker.Lock); FallbackTracker.QuantizedResult = MoveTemp(QData); if (!Error.IsEmpty() && FallbackTracker.Error.IsEmpty()) { FallbackTracker.Error = MoveTemp(Error); FallbackTracker.Reason = Reason; } } TryFireCallback(EntryIndex); })
1217     Завершает вызов без значения
1219   Иначе
1222     Объявляет — FScopeLock ScopeLock(&Tracker.Lock);
1223     Если (Tracker.Error.IsEmpty())
1225       Записывает в Tracker.Error значение Response.Status == EStatus::Canceled ? TEXT("Cancelled") : TEXT("Not cached")
1229 Вызывает TryFireCallback(EntryIndex)
```

<a id="sym-321649"></a>

## UE::SemanticSearch::Private::FSemanticSearchBuildCacheTask::BatchGetQuantizedRecordData::__anon6f08568e1602::__anon6f08568e1702

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchDerivedDataBuilder.cpp, строка 1204 · function

```
UE::SemanticSearch::Private::FSemanticSearchBuildCacheTask::BatchGetQuantizedRecordData::__anon6f08568e1602::__anon6f08568e1702( FQuantizedEmbeddingDerivedData&& QData, FString&& Error, EAssetIndexFailureReason Reason)
```

Лямбда AST · строки 1204–1216

```
1202 Захват лямбды — [BatchState, EntryIndex, TryFireCallback]
1205 Объявляет — FBatchGetQuantizedState::FPerAssetTracker& FallbackTracker = *BatchState->Trackers[EntryIndex];
1207 Объявляет — FScopeLock ScopeLock(&FallbackTracker.Lock);
1208 Записывает в FallbackTracker.QuantizedResult значение MoveTemp(QData)
1209 Если (!Error.IsEmpty() && FallbackTracker.Error.IsEmpty())
1211   Записывает в FallbackTracker.Error значение MoveTemp(Error)
1212   Записывает в FallbackTracker.Reason значение Reason
1215 Вызывает TryFireCallback(EntryIndex)
```

<a id="sym-321650"></a>

## UE::SemanticSearch::Private::GetEmbeddingDatachunkId

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchDerivedDataBuilder.h, строка 48 · prototype

```
DerivedData::FValueId UE::SemanticSearch::Private::GetEmbeddingDatachunkId()
```

[Разбор связанной реализации](symbols-0322.md#sym-321591)

Комментарий исходника

```
DDC value IDs, serialization, and cache policy helpers (defined in SemanticSearchDerivedDataBuilder.cpp)
```

<a id="sym-321651"></a>

## UE::SemanticSearch::Private::GetCaptionDatachunkId

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchDerivedDataBuilder.h, строка 49 · prototype

```
DerivedData::FValueId UE::SemanticSearch::Private::GetCaptionDatachunkId()
```

[Разбор связанной реализации](symbols-0322.md#sym-321592)

<a id="sym-321652"></a>

## UE::SemanticSearch::Private::GetQuantizedEmbeddingDatachunkId

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchDerivedDataBuilder.h, строка 50 · prototype

```
DerivedData::FValueId UE::SemanticSearch::Private::GetQuantizedEmbeddingDatachunkId()
```

[Разбор связанной реализации](symbols-0322.md#sym-321593)

<a id="sym-321653"></a>

## UE::SemanticSearch::Private::SerializeEmbedding

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchDerivedDataBuilder.h, строка 51 · prototype

```
void UE::SemanticSearch::Private::SerializeEmbedding(FEmbeddingDerivedData & Embedding,FArchive & Archive)
```

[Разбор связанной реализации](symbols-0322.md#sym-321594)

<a id="sym-321654"></a>

## UE::SemanticSearch::Private::SerializeQuantizedEmbedding

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchDerivedDataBuilder.h, строка 52 · prototype

```
void UE::SemanticSearch::Private::SerializeQuantizedEmbedding(FQuantizedEmbeddingDerivedData & QuantizedEmbedding,FArchive & Archive)
```

[Разбор связанной реализации](symbols-0322.md#sym-321595)

<a id="sym-321655"></a>

## UE::SemanticSearch::Private::SerializeCaption

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchDerivedDataBuilder.h, строка 53 · prototype

```
void UE::SemanticSearch::Private::SerializeCaption(FCaptionDerivedData & Caption,FArchive & Archive)
```

[Разбор связанной реализации](symbols-0322.md#sym-321596)

<a id="sym-321656"></a>

## UE::SemanticSearch::Private::GetCachePolicy

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchDerivedDataBuilder.h, строка 54 · prototype

```
DerivedData::ECachePolicy UE::SemanticSearch::Private::GetCachePolicy()
```

[Разбор связанной реализации](symbols-0322.md#sym-321597)

<a id="sym-321657"></a>

## UE::SemanticSearch::Private::FSemanticSearchBuildCacheTask::Create

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchDerivedDataBuilder.h, строка 72 · prototype

```
TSharedPtr<FSemanticSearchBuildCacheTask> UE::SemanticSearch::Private::FSemanticSearchBuildCacheTask::Create(const FAssetData & InAssetData,const TSharedRef<IAssetProcessor> & InAssetProcessor,DerivedData::FCacheKey && InKey)
```

[Разбор связанной реализации](symbols-0322.md#sym-321598)

Комментарий исходника

```
InKey must not be empty — passing an empty key will crash. Use GenerateCacheKey and validate before calling.
```

<a id="sym-321658"></a>

## UE::SemanticSearch::Private::FSemanticSearchBuildCacheTask::Create

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchDerivedDataBuilder.h, строка 73 · prototype

```
TSharedPtr<FSemanticSearchBuildCacheTask> UE::SemanticSearch::Private::FSemanticSearchBuildCacheTask::Create(FAssetData && InAssetData,const TSharedRef<IAssetProcessor> & InAssetProcessor,DerivedData::FCacheKey && InKey)
```

[Разбор связанной реализации](symbols-0322.md#sym-321599)

<a id="sym-321659"></a>

## UE::SemanticSearch::Private::FSemanticSearchBuildCacheTask::FSemanticSearchBuildCacheTask

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchDerivedDataBuilder.h, строка 75 · prototype

```
UE::SemanticSearch::Private::FSemanticSearchBuildCacheTask::FSemanticSearchBuildCacheTask(FAssetData && InAssetData,const TSharedRef<IAssetProcessor> & InAssetProcessor,DerivedData::FCacheKey && InAssetKey)
```

[Разбор связанной реализации](symbols-0322.md#sym-321600)

<a id="sym-321660"></a>

## UE::SemanticSearch::Private::FSemanticSearchBuildCacheTask::GetEmbeddingData

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchDerivedDataBuilder.h, строка 77 · prototype

```
void UE::SemanticSearch::Private::FSemanticSearchBuildCacheTask::GetEmbeddingData(TUniqueFunction<void (FEmbeddingDerivedData && EmbeddingData,FString && ErrorMessage,EAssetIndexFailureReason Reason)> && InOnDataAvailable,bool bBuildOnMiss=true)
```

[Разбор связанной реализации](symbols-0322.md#sym-321601)

<a id="sym-321661"></a>

## UE::SemanticSearch::Private::FSemanticSearchBuildCacheTask::GetCaptionData

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchDerivedDataBuilder.h, строка 78 · prototype

```
void UE::SemanticSearch::Private::FSemanticSearchBuildCacheTask::GetCaptionData(TUniqueFunction<void (FCaptionDerivedData && CaptionData,FString && ErrorMessage,EAssetIndexFailureReason Reason)> && InOnDataAvailable)
```

[Разбор связанной реализации](symbols-0322.md#sym-321603)

<a id="sym-321662"></a>

## UE::SemanticSearch::Private::FSemanticSearchBuildCacheTask::GetQuantizedEmbeddingData

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchDerivedDataBuilder.h, строка 81 · prototype

```
void UE::SemanticSearch::Private::FSemanticSearchBuildCacheTask::GetQuantizedEmbeddingData(const FIoHash & CodebookHash,TUniqueFunction<void (FQuantizedEmbeddingDerivedData &&,FString &&,EAssetIndexFailureReason)> && InOnDataAvailable,bool bBuildOnMiss=true)
```

[Разбор связанной реализации](symbols-0322.md#sym-321608)

Комментарий исходника

```
Retrieve quantized embedding data from DDC. On miss, builds by fetching the float embedding and quantizing.
```

<a id="sym-321663"></a>

## UE::SemanticSearch::Private::FSemanticSearchBuildCacheTask::GetRecordData

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchDerivedDataBuilder.h, строка 86 · prototype

```
void UE::SemanticSearch::Private::FSemanticSearchBuildCacheTask::GetRecordData(TUniqueFunction<void (FEmbeddingDerivedData &&,FCaptionDerivedData &&,FString &&,EAssetIndexFailureReason)> && InOnDataAvailable,bool bBuildOnMiss=true)
```

[Разбор связанной реализации](symbols-0322.md#sym-321610)

Комментарий исходника

```
Retrieve both embedding and caption in a single DDC Get() call instead of 2x GetChunks().
```

<a id="sym-321664"></a>

## UE::SemanticSearch::Private::FSemanticSearchBuildCacheTask::CacheData

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchDerivedDataBuilder.h, строка 90 · prototype

```
void UE::SemanticSearch::Private::FSemanticSearchBuildCacheTask::CacheData()
```

[Разбор связанной реализации](symbols-0322.md#sym-321612)

<a id="sym-321665"></a>

## UE::SemanticSearch::Private::FSemanticSearchBuildCacheTask::GetAssetKey

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchDerivedDataBuilder.h, строка 92 · function

```
const DerivedData::FCacheKey & UE::SemanticSearch::Private::FSemanticSearchBuildCacheTask::GetAssetKey() const
```

Границы Ctags · строки 92–92

```
92 Возвращает AssetKey
```

<a id="sym-321666"></a>

## UE::SemanticSearch::Private::FSemanticSearchBuildCacheTask::GetDDCRequestName

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchDerivedDataBuilder.h, строка 93 · function

```
const FSharedString & UE::SemanticSearch::Private::FSemanticSearchBuildCacheTask::GetDDCRequestName() const
```

Границы Ctags · строки 93–93

```
93 Возвращает DDCRequestName
```

<a id="sym-321667"></a>

## UE::SemanticSearch::Private::FSemanticSearchBuildCacheTask::GenerateCacheKey

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchDerivedDataBuilder.h, строка 95 · prototype

```
DerivedData::FCacheKey UE::SemanticSearch::Private::FSemanticSearchBuildCacheTask::GenerateCacheKey(const FAssetData & InAssetData,const TSharedRef<IAssetProcessor> & InAssetProcessor)
```

[Разбор связанной реализации](symbols-0322.md#sym-321614)

<a id="sym-321668"></a>

## UE::SemanticSearch::Private::FSemanticSearchBuildCacheTask::GenerateQuantizedCacheKey

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchDerivedDataBuilder.h, строка 96 · prototype

```
DerivedData::FCacheKey UE::SemanticSearch::Private::FSemanticSearchBuildCacheTask::GenerateQuantizedCacheKey(const DerivedData::FCacheKey & BaseCacheKey,const FIoHash & CodebookHash)
```

[Разбор связанной реализации](symbols-0322.md#sym-321615)

<a id="sym-321669"></a>

## UE::SemanticSearch::Private::FSemanticSearchBuildCacheTask::GetCacheKeyBucket

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchDerivedDataBuilder.h, строка 97 · prototype

```
DerivedData::FCacheBucket UE::SemanticSearch::Private::FSemanticSearchBuildCacheTask::GetCacheKeyBucket(const TSharedRef<IAssetProcessor> & InAssetProcessor)
```

[Разбор связанной реализации](symbols-0322.md#sym-321616)

<a id="sym-321670"></a>

## UE::SemanticSearch::Private::FSemanticSearchBuildCacheTask::BatchGetRecordData

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchDerivedDataBuilder.h, строка 100 · prototype

```
void UE::SemanticSearch::Private::FSemanticSearchBuildCacheTask::BatchGetRecordData(TArray<FBatchDDCEntry> && Entries,TFunction<void (const FAssetData &,FEmbeddingDerivedData &&,FCaptionDerivedData &&,FString &&,EAssetIndexFailureReason)> OnAssetResult,bool bBuildOnMiss=true)
```

[Разбор связанной реализации](symbols-0322.md#sym-321640)

Комментарий исходника

```
Batch-fetch embedding + caption from DDC for multiple assets. Falls back to per-asset GetRecordData on miss.
```

<a id="sym-321671"></a>

## UE::SemanticSearch::Private::FSemanticSearchBuildCacheTask::BatchGetQuantizedRecordData

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchDerivedDataBuilder.h, строка 106 · prototype

```
void UE::SemanticSearch::Private::FSemanticSearchBuildCacheTask::BatchGetQuantizedRecordData(TArray<FBatchDDCEntry> && Entries,const FIoHash & CodebookHash,TFunction<void (const FAssetData &,FCaptionDerivedData &&,FQuantizedEmbeddingDerivedData &&,FString &&,EAssetIndexFailureReason)> OnAssetResult,bool bBuildOnMiss=true)
```

[Разбор связанной реализации](symbols-0322.md#sym-321644)

Комментарий исходника

```
Batch-fetch caption + quantized codes from DDC for multiple assets (two parallel batch Get calls).
```

<a id="sym-321672"></a>

## UE::SemanticSearch::Private::FSemanticSearchBuildCacheTask::BuildDerivedData

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchDerivedDataBuilder.h, строка 114 · prototype

```
void UE::SemanticSearch::Private::FSemanticSearchBuildCacheTask::BuildDerivedData()
```

[Разбор связанной реализации](symbols-0322.md#sym-321617)

<a id="sym-321673"></a>

## UE::SemanticSearch::Private::FSemanticSearchBuildCacheTask::BuildQuantizedDerivedData

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchDerivedDataBuilder.h, строка 115 · prototype

```
void UE::SemanticSearch::Private::FSemanticSearchBuildCacheTask::BuildQuantizedDerivedData(const FIoHash & CodebookHash,bool bBuildOnMiss)
```

[Разбор связанной реализации](symbols-0322.md#sym-321635)

<a id="sym-321674"></a>

## UE::SemanticSearch::Private::FSemanticSearchBuildCacheTask::BuildCaptionData

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchDerivedDataBuilder.h, строка 118 · prototype

```
void UE::SemanticSearch::Private::FSemanticSearchBuildCacheTask::BuildCaptionData(TUniqueFunction<void (FCaptionDerivedData &&,FString &&,EAssetIndexFailureReason)> && InOnDataAvailable)
```

[Разбор связанной реализации](symbols-0322.md#sym-321605)

Комментарий исходника

```
Like GetCaptionData, but skips the DDC lookup. Use when a prior batch Get has already confirmed a miss.
```

<a id="sym-321675"></a>

## UE::SemanticSearch::Private::FSemanticSearchBuildCacheTask::BuildRecordData

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchDerivedDataBuilder.h, строка 121 · prototype

```
void UE::SemanticSearch::Private::FSemanticSearchBuildCacheTask::BuildRecordData(TUniqueFunction<void (FEmbeddingDerivedData &&,FCaptionDerivedData &&,FString &&,EAssetIndexFailureReason)> && InOnDataAvailable)
```

[Разбор связанной реализации](symbols-0322.md#sym-321606)

Комментарий исходника

```
Like GetRecordData, but skips the DDC lookup. Use when a prior batch Get has already confirmed a miss.
```

<a id="sym-321676"></a>

## UE::SemanticSearch::Private::FSemanticSearchBuildCacheTask::BuildQuantizedEmbeddingData

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchDerivedDataBuilder.h, строка 124 · prototype

```
void UE::SemanticSearch::Private::FSemanticSearchBuildCacheTask::BuildQuantizedEmbeddingData(const FIoHash & CodebookHash,TUniqueFunction<void (FQuantizedEmbeddingDerivedData &&,FString &&,EAssetIndexFailureReason)> && InOnDataAvailable)
```

[Разбор связанной реализации](symbols-0322.md#sym-321607)

Комментарий исходника

```
Like GetQuantizedEmbeddingData, but skips the DDC lookup. Use when a prior batch Get has already confirmed a miss.
```

<a id="sym-321677"></a>

## UE::SemanticSearch::Private::FSemanticSearchBuildCacheTask::BroadcastQueuedRequests

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchDerivedDataBuilder.h, строка 125 · prototype

```
void UE::SemanticSearch::Private::FSemanticSearchBuildCacheTask::BroadcastQueuedRequests(FEmbeddingDerivedData && EmbeddingData,FCaptionDerivedData && CaptionData,FString && ErrorMessage,EAssetIndexFailureReason Reason)
```

[Разбор связанной реализации](symbols-0322.md#sym-321628)

<a id="sym-321678"></a>

## UE::SemanticSearch::Private::FSemanticSearchBuildCacheTask::BroadcastQueuedCaptionRequest

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchDerivedDataBuilder.h, строка 126 · prototype

```
void UE::SemanticSearch::Private::FSemanticSearchBuildCacheTask::BroadcastQueuedCaptionRequest(FCaptionDerivedData && CaptionData,FString && ErrorMessage,EAssetIndexFailureReason Reason)
```

[Разбор связанной реализации](symbols-0322.md#sym-321627)

<a id="sym-321679"></a>

## UE::SemanticSearch::Private::FSemanticSearchBuildCacheTask::BroadcastQueuedEmbeddingRequest

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchDerivedDataBuilder.h, строка 127 · prototype

```
void UE::SemanticSearch::Private::FSemanticSearchBuildCacheTask::BroadcastQueuedEmbeddingRequest(FEmbeddingDerivedData && EmbeddingData,FString && ErrorMessage,EAssetIndexFailureReason Reason)
```

[Разбор связанной реализации](symbols-0322.md#sym-321626)

<a id="sym-321680"></a>

## UE::SemanticSearch::Private::FSemanticSearchBuildCacheTask::BroadcastQueuedQuantizedRequest

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchDerivedDataBuilder.h, строка 128 · prototype

```
void UE::SemanticSearch::Private::FSemanticSearchBuildCacheTask::BroadcastQueuedQuantizedRequest(FQuantizedEmbeddingDerivedData && QuantizedData,FString && ErrorMessage,EAssetIndexFailureReason Reason)
```

[Разбор связанной реализации](symbols-0322.md#sym-321631)

<a id="sym-321681"></a>

## UE::SemanticSearch::Private::FSemanticSearchBuildCacheTask::BroadcastQueuedRecordRequest

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchDerivedDataBuilder.h, строка 129 · prototype

```
void UE::SemanticSearch::Private::FSemanticSearchBuildCacheTask::BroadcastQueuedRecordRequest(FEmbeddingDerivedData && EmbeddingData,FCaptionDerivedData && CaptionData,FString && ErrorMessage,EAssetIndexFailureReason Reason)
```

[Разбор связанной реализации](symbols-0322.md#sym-321634)

<a id="sym-321682"></a>

## UE::SemanticSearch::Private::FSemanticSearchBuildCacheTask::NoLock_GetCaptionRequests

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchDerivedDataBuilder.h, строка 131 · prototype

```
TUniqueFunction<void (FCaptionDerivedData &&,FString &&,EAssetIndexFailureReason)> UE::SemanticSearch::Private::FSemanticSearchBuildCacheTask::NoLock_GetCaptionRequests()
```

[Разбор связанной реализации](symbols-0322.md#sym-321624)

<a id="sym-321683"></a>

## UE::SemanticSearch::Private::FSemanticSearchBuildCacheTask::NoLock_GetEmbeddingRequest

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchDerivedDataBuilder.h, строка 132 · prototype

```
TUniqueFunction<void (FEmbeddingDerivedData &&,FString &&,EAssetIndexFailureReason)> UE::SemanticSearch::Private::FSemanticSearchBuildCacheTask::NoLock_GetEmbeddingRequest()
```

[Разбор связанной реализации](symbols-0322.md#sym-321622)

<a id="sym-321684"></a>

## UE::SemanticSearch::Private::FSemanticSearchBuildCacheTask::NoLock_GetQuantizedRequests

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchDerivedDataBuilder.h, строка 133 · prototype

```
TUniqueFunction<void (FQuantizedEmbeddingDerivedData &&,FString &&,EAssetIndexFailureReason)> UE::SemanticSearch::Private::FSemanticSearchBuildCacheTask::NoLock_GetQuantizedRequests()
```

[Разбор связанной реализации](symbols-0322.md#sym-321629)

<a id="sym-321685"></a>

## UE::SemanticSearch::Private::FSemanticSearchBuildCacheTask::NoLock_GetRecordRequests

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchDerivedDataBuilder.h, строка 134 · prototype

```
TUniqueFunction<void (FEmbeddingDerivedData &&,FCaptionDerivedData &&,FString &&,EAssetIndexFailureReason)> UE::SemanticSearch::Private::FSemanticSearchBuildCacheTask::NoLock_GetRecordRequests()
```

[Разбор связанной реализации](symbols-0322.md#sym-321632)

<a id="sym-321686"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchIndexCommandlet.cpp, строка 22 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogSemanticSearchCommandlet,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-321687"></a>

## USemanticSearchIndexCommandlet::USemanticSearchIndexCommandlet

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchIndexCommandlet.cpp, строка 24 · function

```
USemanticSearchIndexCommandlet::USemanticSearchIndexCommandlet()
```

AST · строки 24–30

```
26 Записывает в IsClient значение false
27 Записывает в IsEditor значение true
28 Записывает в IsServer значение false
29 Записывает в LogToConsole значение true
```

<a id="sym-321688"></a>

## USemanticSearchIndexCommandlet::Main

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchIndexCommandlet.cpp, строка 32 · function

```
int32 USemanticSearchIndexCommandlet::Main(const FString & Params)
```

AST · строки 32–94

```
34 Объявляет — using namespace UE::SemanticSearch;
36 Вызывает LogSemanticSearch.SetVerbosity(ELogVerbosity::Verbose)
37 Вызывает LogSemanticSearchCommandlet.SetVerbosity(ELogVerbosity::Verbose)
40 Объявляет — int32 TimeoutSeconds = 14400;
41 Вызывает FParse::Value(*Params, TEXT("-Timeout="), TimeoutSeconds)
43 Вызывает UE_LOG(LogSemanticSearchCommandlet, Log, TEXT("SemanticSearchIndex commandlet starting (timeout=%ds)"), TimeoutSeconds)
46 Вызывает UE_LOG(LogSemanticSearchCommandlet, Log, TEXT("Waiting for asset registry..."))
47 Объявляет — IAssetRegistry& AssetRegistry = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry")).Get();
48 Вызывает AssetRegistry.SearchAllAssets(/*bSynchronousSearch=*/true)
49 Вызывает UE_LOG(LogSemanticSearchCommandlet, Log, TEXT("Asset registry loaded"))
52 Объявляет — ISemanticSearchModule& Module = ISemanticSearchModule::Get();
53 Вызывает Module.IndexAllAssets(/*bForceBuild=*/true)
56 Объявляет — const double StartTime = FPlatformTime::Seconds();
57 Объявляет — const float DeltaTime = 0.05f;
59 Вызывает UE_LOG(LogSemanticSearchCommandlet, Log, TEXT("Indexing in progress, pumping engine systems..."))
61 Цикл с условием — while (Module.IsIndexingInProgress())
63   Объявляет — const double Elapsed = FPlatformTime::Seconds() - StartTime;
64   Если (Elapsed > static_cast<double>(TimeoutSeconds))
66     Вызывает UE_LOG(LogSemanticSearchCommandlet, Error, TEXT("Indexing timed out after %d seconds"), TimeoutSeconds)
67     Вызывает Module.CancelIndexing()
68     Вызывает FHybridSearchIndex::Get().StopCommandQueue()
69     Возвращает 1
73   Вызывает FHttpModule::Get().GetHttpManager().Tick(DeltaTime)
76   Вызывает FTSTicker::GetCoreTicker().Tick(DeltaTime)
79   Вызывает FTaskGraphInterface::Get().ProcessThreadUntilIdle(ENamedThreads::GameThread)
81   Вызывает FPlatformProcess::Sleep(DeltaTime)
84 Объявляет — const double ElapsedTotal = FPlatformTime::Seconds() - StartTime;
87 Объявляет — FSemanticSearchIndexStats Stats = FHybridSearchIndex::Get().GetCachedIndexStats();
88 Вызывает UE_LOG(LogSemanticSearchCommandlet, Log, TEXT("Indexing complete in %.1fs (vector: %d, BM25: %d, failed: %d)"), ElapsedTotal, Stats.VectorCount, Stats.BM25Count, Stats.FailedCount)
92 Вызывает FHybridSearchIndex::Get().StopCommandQueue()
93 Возвращает 0
```

<a id="sym-321689"></a>

## USemanticSearchIndexCommandlet::USemanticSearchIndexCommandlet

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchIndexCommandlet.h, строка 23 · prototype

```
USemanticSearchIndexCommandlet::USemanticSearchIndexCommandlet()
```

[Разбор связанной реализации](symbols-0322.md#sym-321687)

<a id="sym-321690"></a>

## USemanticSearchIndexCommandlet::Main

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchIndexCommandlet.h, строка 24 · prototype

```
int32 USemanticSearchIndexCommandlet::Main(const FString & Params)
```

[Разбор связанной реализации](symbols-0322.md#sym-321688)

<a id="sym-321691"></a>

## DEFINE_LOG_CATEGORY

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchModule.cpp, строка 27 · prototype

```
DEFINE_LOG_CATEGORY(LogSemanticSearch)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-321692"></a>

## GetCVarInt

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchModule.cpp, строка 38 · function

```
int32 GetCVarInt(const TCHAR * Name)
```

AST · строки 38–42

```
40 Объявляет — IConsoleVariable* CVar = IConsoleManager::Get().FindConsoleVariable(Name);
41 Возвращает CVar ? CVar->GetInt() : -1
```

<a id="sym-321693"></a>

## SetCVarInt

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchModule.cpp, строка 44 · function

```
void SetCVarInt(const TCHAR * Name,int32 Value)
```

AST · строки 44–55

```
46 Если (IConsoleVariable* CVar = IConsoleManager::Get().FindConsoleVariable(Name))
48   Вызывает CVar->Set(Value, ECVF_SetByCode)
49   Вызывает UE_LOG(LogSemanticSearch, Log, TEXT("  %s = %d"), Name, Value)
51 Иначе
53   Вызывает UE_LOG(LogSemanticSearch, Log, TEXT("  CVar %s not found"), Name)
```

<a id="sym-321694"></a>

## ResetHttpOverrides

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchModule.cpp, строка 57 · function

```
void ResetHttpOverrides()
```

AST · строки 57–68

```
59 Если (!GHttpSettingsOverridden)
61   Завершает вызов без значения
64 Вызывает SetCVarInt(TEXT("HTTP.Curl.MaxHostConnections"), GOriginalHttpSettings.MaxHostConnections)
65 Вызывает SetCVarInt(TEXT("http.MaxConcurrentRequests"), GOriginalHttpSettings.MaxConcurrentRequests)
67 Записывает в GHttpSettingsOverridden значение false
```

<a id="sym-321695"></a>

## ApplyHttpOverrides

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchModule.cpp, строка 70 · function

```
void ApplyHttpOverrides()
```

AST · строки 70–84

```
72 Если (GHttpSettingsOverridden)
74   Завершает вызов без значения
77 Записывает в GOriginalHttpSettings.MaxHostConnections значение GetCVarInt(TEXT("HTTP.Curl.MaxHostConnections"))
78 Записывает в GOriginalHttpSettings.MaxConcurrentRequests значение GetCVarInt(TEXT("http.MaxConcurrentRequests"))
80 Вызывает SetCVarInt(TEXT("HTTP.Curl.MaxHostConnections"), 0)
81 Вызывает SetCVarInt(TEXT("http.MaxConcurrentRequests"), 9999)
83 Записывает в GHttpSettingsOverridden значение true
```

<a id="sym-321696"></a>

## CreateConfiguredEmbeddingProvider

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchModule.cpp, строка 87 · function

```
TUniquePtr<UE::SemanticSearch::IEmbeddingProvider> CreateConfiguredEmbeddingProvider()
```

AST · строки 87–101

```
89 Объявляет — using namespace UE::SemanticSearch;
90 Объявляет — using namespace UE::SemanticSearch::Private;
92 Объявляет — const ESemanticSearchEmbeddingProvider ProviderType = USemanticSearchSettings::Get() ? USemanticSearchSettings::Get()->Provider : ESemanticSearchEmbeddingProvider::OpenAI;
95 Выбор ветви — switch (ProviderType)
97   Ветка ESemanticSearchEmbeddingProvider::OpenAI
98   Ветка default
99     Возвращает MakeUnique<FOpenAIEmbeddingProvider>()
```

<a id="sym-321697"></a>

## USemanticSearchSettings::PostEditChangeProperty

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchModule.cpp, строка 103 · function

```
void USemanticSearchSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 103–139

```
105 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
106 Если (!PropertyChangedEvent.MemberProperty)
108   Вызывает UE::SemanticSearch::FAssetProcessorManager::Get().InvalidateSupportedAssetCount()
109   Вызывает UE::SemanticSearch::ISemanticSearchModule::Get().RegisterEmbeddingProvider(CreateConfiguredEmbeddingProvider(), true)
110   Завершает вызов без значения
113 Объявляет — const FName PropertyName = PropertyChangedEvent.MemberProperty->GetFName();
114 Если (PropertyName == GET_MEMBER_NAME_CHECKED(USemanticSearchSettings, IndexedPaths))
116   Вызывает UE::SemanticSearch::FAssetProcessorManager::Get().InvalidateSupportedAssetCount()
118 Иначе
118   Если (PropertyName == GET_MEMBER_NAME_CHECKED(USemanticSearchSettings, Provider) || PropertyName == GET_MEMBER_NAME_CHECKED(USemanticSearchSettings, EmbeddingModel) || PropertyName == GET_MEMBER_NAME_CHECKED(USemanticSearchSettings, EmbeddingDimension))
123     Вызывает UE::SemanticSearch::ISemanticSearchModule::Get().RegisterEmbeddingProvider(CreateConfiguredEmbeddingProvider(), true)
124     Вызывает UE_LOGF(LogSemanticSearch, Log, "Re-registered embedding provider after settings change (%ls).", PropertyName == GET_MEMBER_NAME_CHECKED(USemanticSearchSettings, Provider) ? TEXT("provider switched") : TEXT("config field edited"))
129   Иначе
129     Если (PropertyChangedEvent.MemberProperty->GetMetaData(TEXT("Category")) == TEXT("Provider") || PropertyChangedEvent.MemberProperty->GetMetaData(TEXT("Category")) == TEXT("HTTP"))
133       Вызывает UE::SemanticSearch::ISemanticSearchModule::Get().RegisterEmbeddingProvider(CreateConfiguredEmbeddingProvider(), false)
134       Вызывает UE_LOGF(LogSemanticSearch, Log, "Re-registered embedding provider after settings change (%ls).", PropertyName == GET_MEMBER_NAME_CHECKED(USemanticSearchSettings, Provider) ? TEXT("provider switched") : TEXT("config field edited"))
```

<a id="sym-321698"></a>

## UE::SemanticSearch::ISemanticSearchModule::IsInIndexedFolder

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchModule.cpp, строка 141 · function

```
bool UE::SemanticSearch::ISemanticSearchModule::IsInIndexedFolder(FStringView PackagePath)
```

Границы Ctags · строки 141–153

```
143 Объявляет — const USemanticSearchSettings* Settings = USemanticSearchSettings::Get();
144 Если (!Settings)
144   Возвращает false
145 Перебор — for (const FDirectoryPath& Dir : Settings->IndexedPaths)
147   Если (PackagePath.StartsWith(Dir.Path))
149     Возвращает true
152 Возвращает false
```

<a id="sym-321699"></a>

## UE::SemanticSearch::ISemanticSearchModule::IsInIndexedFolder

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchModule.cpp, строка 155 · function

```
bool UE::SemanticSearch::ISemanticSearchModule::IsInIndexedFolder(const FAssetData & AssetData)
```

Границы Ctags · строки 155–158

```
157 Возвращает IsInIndexedFolder(AssetData.PackageName.ToString())
```

<a id="sym-321700"></a>

## UE::SemanticSearch::Private::IMPLEMENT_MODULE

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchModule.cpp, строка 162 · function

```
UE::SemanticSearch::Private::IMPLEMENT_MODULE(FSemanticSearchModule,SemanticSearch)
```

Границы Ctags · строки 162–169

```
166 Объявляет — IAssetRegistry& AssetRegistry = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry")).Get();
167 Объявляет — TOptional<FAssetPackageData> PkgData = AssetRegistry.GetAssetPackageDataCopy(AssetData.PackageName);
168 Возвращает PkgData ? PkgData->GetPackageSavedHash() : FIoHash()
```

<a id="sym-321701"></a>

## UE::SemanticSearch::Private::FSemanticSearchModule::GetSavedIndexPath

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchModule.cpp, строка 171 · function

```
FString UE::SemanticSearch::Private::FSemanticSearchModule::GetSavedIndexPath()
```

AST · строки 171–174

```
173 Возвращает FPaths::ProjectSavedDir() / TEXT("SemanticSearch") / TEXT("SearchIndex.bin")
```

<a id="sym-321702"></a>

## UE::SemanticSearch::Private::FSemanticSearchModule::GetPreProcessorFailedPath

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchModule.cpp, строка 176 · function

```
FString UE::SemanticSearch::Private::FSemanticSearchModule::GetPreProcessorFailedPath()
```

AST · строки 176–179

```
178 Возвращает FPaths::ProjectSavedDir() / TEXT("SemanticSearch") / TEXT("PreProcessorFailed.bin")
```

<a id="sym-321703"></a>

## UE::SemanticSearch::Private::FSemanticSearchModule::IsIndexingInProgress

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchModule.cpp, строка 181 · function

```
bool UE::SemanticSearch::Private::FSemanticSearchModule::IsIndexingInProgress() const
```

Возвращает результат bIndexingInProgress.load с аргументами std::memory_order_acquire. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 181–184

```
183 Возвращает bIndexingInProgress.load(std::memory_order_acquire)
```

<a id="sym-321704"></a>

## UE::SemanticSearch::Private::FSemanticSearchModule::Get

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchModule.cpp, строка 186 · function

```
FSemanticSearchModule & UE::SemanticSearch::Private::FSemanticSearchModule::Get()
```

Границы Ctags · строки 186–190

```
188 Объявляет — static const FName ModuleName(TEXT("SemanticSearch"));
189 Возвращает FModuleManager::Get().GetModuleChecked<FSemanticSearchModule>(ModuleName)
```

<a id="sym-321705"></a>

## UE::SemanticSearch::Private::FSemanticSearchModule::StartupModule

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchModule.cpp, строка 205 · function

```
void UE::SemanticSearch::Private::FSemanticSearchModule::StartupModule()
```

AST · строки 205–220

```
207 Вызывает UE_LOGF(LogSemanticSearch, Verbose, "SemanticSearch module starting up")
208 Объявляет — TUniquePtr<IEmbeddingProvider> Provider = CreateConfiguredEmbeddingProvider();
209 Записывает в RegisteredEmbeddingProvider значение MakeShareable<IEmbeddingProvider>(Provider.Release())
210 Вызывает RegisterDefaultAssetProcessors()
212 Если (!GSemanticSearchDelayInitialization)
214   Вызывает Initialize()
216 Иначе
218   Вызывает UE_LOGF(LogSemanticSearch, Log, "SemanticSearch.DelayInitialization=1; waiting for explicit Initialize() call")
```

<a id="sym-321706"></a>

## UE::SemanticSearch::Private::FSemanticSearchModule::Initialize

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchModule.cpp, строка 222 · function

```
void UE::SemanticSearch::Private::FSemanticSearchModule::Initialize()
```

AST · строки 222–278

```
224 Вызывает check(IsInGameThread())
226 Если (bIsInitialized)
228   Вызывает UE_LOGF(LogSemanticSearch, Verbose, "Initialize: already initialized; ignoring")
229   Завершает вызов без значения
233 Объявляет — FHybridSearchIndex& Index = FHybridSearchIndex::Get();
234 Объявляет — const FString IndexPath = GetSavedIndexPath();
235 Объявляет — const int32 ProviderDimension = RegisteredEmbeddingProvider->GetEmbeddingDimension();
236 Если (Index.LoadFromFile(IndexPath, LoadedPackageHashes))
238   Объявляет — FSemanticSearchIndexStats Stats = Index.GetCachedIndexStats();
239   Вызывает UE_LOGF(LogSemanticSearch, Log, "Loaded saved index from %ls (vector: %d, BM25: %d, hashes: %d)", *IndexPath, Stats.VectorCount, Stats.BM25Count, LoadedPackageHashes.Num())
246   Если (ProviderDimension > 0 && Stats.Dimension > 0 && Stats.Dimension != ProviderDimension)
248     Вызывает UE_LOGF(LogSemanticSearch, Log, "Saved index dimension %d differs from registered provider dimension %d; rebuilding as Flat", Stats.Dimension, ProviderDimension)
251     Вызывает RebuildVectorIndexAsFlat(ProviderDimension)
253     Вызывает LoadedPackageHashes.Empty()
256 Иначе
258   Вызывает Index.EnsureInitialized(ProviderDimension)
262 Вызывает Index.LoadPreProcessorFailedFromFile(GetPreProcessorFailedPath())
264 Вызывает Index.StartCommandQueue()
266 Объявляет — IAssetRegistry& AssetRegistry = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry")).Get();
270 Записывает в PackageSavedDelegateHandle значение UPackage::PackageSavedWithContextEvent.AddRaw(this, &FSemanticSearchModule::OnPackageSaved)
271 Записывает в AssetRenamedDelegateHandle значение AssetRegistry.OnAssetRenamed().AddRaw(this, &FSemanticSearchModule::OnAssetRenamed)
272 Записывает в AssetRemovedDelegateHandle значение AssetRegistry.OnAssetRemoved().AddRaw(this, &FSemanticSearchModule::OnAssetRemoved)
273 Записывает в FilesLoadedDelegateHandle значение AssetRegistry.OnFilesLoaded().AddRaw(this, &FSemanticSearchModule::OnFilesLoaded)
275 Записывает в PreExitDelegateHandle значение FCoreDelegates::OnEnginePreExit.AddRaw(this, &FSemanticSearchModule::SaveIndex)
277 Записывает в bIsInitialized значение true
```

<a id="sym-321707"></a>

## UE::SemanticSearch::Private::FSemanticSearchModule::ShutdownModule

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchModule.cpp, строка 280 · function

```
void UE::SemanticSearch::Private::FSemanticSearchModule::ShutdownModule()
```

AST · строки 280–322

```
282 Вызывает UE_LOGF(LogSemanticSearch, Verbose, "SemanticSearch module shutting down")
284 Если (!bIsInitialized)
288   Завершает вызов без значения
291 Вызывает CancelIndexing()
293 Вызывает FHybridSearchIndex::Get().StopCommandQueue()
295 Если (GEditor)
297   Вызывает GEditor->GetTimerManager()->ClearTimer(DismissTimerHandle)
298   Вызывает GEditor->GetTimerManager()->ClearTimer(PeriodicSaveTimerHandle)
299   Вызывает GEditor->GetTimerManager()->ClearTimer(PendingOpTimeoutHandle)
300   Перебор — for (TPair<FName, FTimerHandle>& Pair : PendingPackageSavedTimers)
302     Вызывает GEditor->GetTimerManager()->ClearTimer(Pair.Value)
304   Вызывает PendingPackageSavedTimers.Empty()
307 Вызывает FCoreDelegates::OnEnginePreExit.Remove(PreExitDelegateHandle)
309 Если (FAssetRegistryModule* AssetRegistryModule = FModuleManager::GetModulePtr<FAssetRegistryModule>(TEXT("AssetRegistry")))
311   Объявляет — IAssetRegistry& AssetRegistry = AssetRegistryModule->Get();
315   Вызывает UPackage::PackageSavedWithContextEvent.Remove(PackageSavedDelegateHandle)
316   Вызывает AssetRegistry.OnAssetRenamed().Remove(AssetRenamedDelegateHandle)
317   Вызывает AssetRegistry.OnAssetRemoved().Remove(AssetRemovedDelegateHandle)
318   Вызывает AssetRegistry.OnFilesLoaded().Remove(FilesLoadedDelegateHandle)
321 Записывает в bIsInitialized значение false
```

<a id="sym-321708"></a>

## UE::SemanticSearch::Private::FSemanticSearchModule::TriggerIndexing

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchModule.cpp, строка 324 · function

```
void UE::SemanticSearch::Private::FSemanticSearchModule::TriggerIndexing(const FAssetData & AssetData,bool bBuildOnMiss)
```

AST · строки 324–399

```
326 Если (!FAssetProcessorManager::Get().GetProcessorForAsset(AssetData))
328   Завершает вызов без значения
330 Вызывает OnIndexingStarted()
332 Объявляет — const uint32 CurIndexId = FHybridSearchIndex::Get().GetIndexId();
333 Объявляет — const uint32 CapturedEpoch = IndexingEpoch;
335 Объявляет — FHybridSearchIndex& Index = FHybridSearchIndex::Get();
336 Объявляет — FSemanticSearchIndexStats Stats = Index.GetCachedIndexStats();
337 Объявляет — const bool bQuantized = Stats.bSupportsQuantization && Stats.bIsTrained;
339 Объявляет — bool bStarted;
340 Если (bQuantized)
342   Объявляет — FIoHash CodebookHash = Index.GetCachedCodebookHash();
344   Записывает в bStarted значение FAssetProcessorManager::Get().GetQuantizedIndexingData(AssetData, CodebookHash, [Asset = FAssetData(AssetData), CurIndexId, CapturedEpoch](FAssetIndexingResult&& Result, FString&& Error, EAssetIndexFailureReason Reason) mutable { if (!Error.IsEmpty() || Result.QuantizedCodes.IsEmpty()) { // Only mark failed when we have a classified reason. None = cancel / cache miss — not a failure. if (Reason != EAssetIndexFailureReason::None) { UE_LOGF(LogSemanticSearch, Verbose, "Failed to get quantized codes for %ls: %ls", *Asset.GetObjectPathString(), Error.IsEmpty() ? TEXT("empty result") : *Error); FHybridSearchIndex::Get().MarkFailed(GetAssetIndexID(Asset), Reason, CurIndexId); } FSemanticSearchModule::Get().OnIndexingFinished(false, CapturedEpoch, Reason); return; } FHybridSearchIndex::Get().AddQuantized( MoveTemp(Asset), MoveTemp(Result.QuantizedCodes), MoveTemp(Result.Caption), MoveTemp(Result.Keywords), CurIndexId); FSemanticSearchModule::Get().OnIndexingFinished(true, CapturedEpoch); }, bBuildOnMiss)
366 Иначе
368   Записывает в bStarted значение FAssetProcessorManager::Get().GetIndexingData(AssetData, [Asset = FAssetData(AssetData), bBuildOnMiss, CurIndexId, CapturedEpoch](FAssetIndexingResult&& Result, FString&& Error, EAssetIndexFailureReason Reason) mutable { if (!Error.IsEmpty() || Result.Embedding.IsEmpty()) { // Only mark failed when we have a classified reason. None = cancel / cache miss — not a failure. if (Reason != EAssetIndexFailureReason::None) { if (bBuildOnMiss) { UE_LOGF(LogSemanticSearch, Verbose, "Indexing failed for %ls: %ls", *Asset.GetObjectPathString(), Error.IsEmpty() ? TEXT("empty embedding") : *Error); } FHybridSearchIndex::Get().MarkFailed(GetAssetIndexID(Asset), Reason, CurIndexId); } FSemanticSearchModule::Get().OnIndexingFinished(false, CapturedEpoch, Reason); return; } FHybridSearchIndex::Get().Add( MoveTemp(Asset), MoveTemp(Result.Embedding), MoveTemp(Result.Caption), MoveTemp(Result.Keywords), CurIndexId); FSemanticSearchModule::Get().OnIndexingFinished(true, CapturedEpoch); }, bBuildOnMiss)
395 Если (!bStarted)
397   Вызывает OnIndexingFinished(false, CapturedEpoch)
```

<a id="sym-321709"></a>

## UE::SemanticSearch::Private::FSemanticSearchModule::TriggerIndexing::__anonb14808500102

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchModule.cpp, строка 346 · function

```
UE::SemanticSearch::Private::FSemanticSearchModule::TriggerIndexing::__anonb14808500102(FAssetIndexingResult&& Result, FString&& Error, EAssetIndexFailureReason Reason)
```

Лямбда AST · строки 346–364

```
345 Захват лямбды — [Asset = FAssetData(AssetData), CurIndexId, CapturedEpoch]
347 Если (!Error.IsEmpty() || Result.QuantizedCodes.IsEmpty())
350   Если (Reason != EAssetIndexFailureReason::None)
352     Вызывает UE_LOGF(LogSemanticSearch, Verbose, "Failed to get quantized codes for %ls: %ls", *Asset.GetObjectPathString(), Error.IsEmpty() ? TEXT("empty result") : *Error)
354     Вызывает FHybridSearchIndex::Get().MarkFailed(GetAssetIndexID(Asset), Reason, CurIndexId)
356   Вызывает FSemanticSearchModule::Get().OnIndexingFinished(false, CapturedEpoch, Reason)
357   Завершает вызов без значения
360 Вызывает FHybridSearchIndex::Get().AddQuantized( MoveTemp(Asset), MoveTemp(Result.QuantizedCodes), MoveTemp(Result.Caption), MoveTemp(Result.Keywords), CurIndexId)
363 Вызывает FSemanticSearchModule::Get().OnIndexingFinished(true, CapturedEpoch)
```

<a id="sym-321710"></a>

## UE::SemanticSearch::Private::FSemanticSearchModule::TriggerIndexing::__anonb14808500202

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchModule.cpp, строка 370 · function

```
UE::SemanticSearch::Private::FSemanticSearchModule::TriggerIndexing::__anonb14808500202(FAssetIndexingResult&& Result, FString&& Error, EAssetIndexFailureReason Reason)
```

Лямбда AST · строки 370–392

```
369 Захват лямбды — [Asset = FAssetData(AssetData), bBuildOnMiss, CurIndexId, CapturedEpoch]
371 Если (!Error.IsEmpty() || Result.Embedding.IsEmpty())
374   Если (Reason != EAssetIndexFailureReason::None)
376     Если (bBuildOnMiss)
378       Вызывает UE_LOGF(LogSemanticSearch, Verbose, "Indexing failed for %ls: %ls", *Asset.GetObjectPathString(), Error.IsEmpty() ? TEXT("empty embedding") : *Error)
382     Вызывает FHybridSearchIndex::Get().MarkFailed(GetAssetIndexID(Asset), Reason, CurIndexId)
384   Вызывает FSemanticSearchModule::Get().OnIndexingFinished(false, CapturedEpoch, Reason)
385   Завершает вызов без значения
388 Вызывает FHybridSearchIndex::Get().Add( MoveTemp(Asset), MoveTemp(Result.Embedding), MoveTemp(Result.Caption), MoveTemp(Result.Keywords), CurIndexId)
391 Вызывает FSemanticSearchModule::Get().OnIndexingFinished(true, CapturedEpoch)
```

<a id="sym-321711"></a>

## UE::SemanticSearch::Private::FSemanticSearchModule::OnAssetAdded

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchModule.cpp, строка 401 · function

```
void UE::SemanticSearch::Private::FSemanticSearchModule::OnAssetAdded(const FAssetData & AssetData)
```

AST · строки 401–449

```
403 Если (AssetData.IsRedirector() || !IsInIndexedFolder(AssetData))
403   Завершает вызов без значения
405 Объявляет — const int64 ID = GetAssetIndexID(AssetData);
410 Вызывает FHybridSearchIndex::Get().IsFailedAsync({ID}, [this, AssetData = FAssetData(AssetData), ID](TSet<int64>&& FailedIDs) { if (FailedIDs.Contains(ID)) { return; } if (LoadedPackageHashes.IsEmpty()) { const USemanticSearchSettings* Settings = USemanticSearchSettings::Get(); UE_LOGF(LogSemanticSearch, Verbose, "OnAssetAdded: %ls", *AssetData.GetObjectPathString()); TriggerIndexing(AssetData, Settings && Settings->bAutoIndexUncachedOnStartup); return; } // Check staleness asynchronously via consumer thread FHybridSearchIndex::Get().ContainsAsync({ID}, [this, AssetData, ID](TSet<int64>&& ContainedIDs) { if (ContainedIDs.Contains(ID)) { // Already in index — check staleness via loaded hashes FIoHash StoredHash; if (LoadedPackageHashes.RemoveAndCopyValue(ID, StoredHash)) { FIoHash CurrentHash = GetPackageSavedHash(AssetData); if (StoredHash == CurrentHash) { return; // Up to date, skip } } } const USemanticSearchSettings* Settings = USemanticSearchSettings::Get(); UE_LOGF(LogSemanticSearch, Verbose, "OnAssetAdded: %ls", *AssetData.GetObjectPathString()); TriggerIndexing(AssetData, Settings && Settings->bAutoIndexUncachedOnStartup); }); })
```

<a id="sym-321712"></a>

## UE::SemanticSearch::Private::FSemanticSearchModule::OnAssetAdded::__anonb14808500302

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchModule.cpp, строка 412 · function

```
UE::SemanticSearch::Private::FSemanticSearchModule::OnAssetAdded::__anonb14808500302(TSet<int64>&& FailedIDs)
```

Лямбда AST · строки 412–448

```
411 Захват лямбды — [this, AssetData = FAssetData(AssetData), ID]
413 Если (FailedIDs.Contains(ID))
415   Завершает вызов без значения
418 Если (LoadedPackageHashes.IsEmpty())
420   Объявляет — const USemanticSearchSettings* Settings = USemanticSearchSettings::Get();
421   Вызывает UE_LOGF(LogSemanticSearch, Verbose, "OnAssetAdded: %ls", *AssetData.GetObjectPathString())
422   Вызывает TriggerIndexing(AssetData, Settings && Settings->bAutoIndexUncachedOnStartup)
423   Завершает вызов без значения
427 Вызывает FHybridSearchIndex::Get().ContainsAsync({ID}, [this, AssetData, ID](TSet<int64>&& ContainedIDs) { if (ContainedIDs.Contains(ID)) { // Already in index — check staleness via loaded hashes FIoHash StoredHash; if (LoadedPackageHashes.RemoveAndCopyValue(ID, StoredHash)) { FIoHash CurrentHash = GetPackageSavedHash(AssetData); if (StoredHash == CurrentHash) { return; // Up to date, skip } } } const USemanticSearchSettings* Settings = USemanticSearchSettings::Get(); UE_LOGF(LogSemanticSearch, Verbose, "OnAssetAdded: %ls", *AssetData.GetObjectPathString()); TriggerIndexing(AssetData, Settings && Settings->bAutoIndexUncachedOnStartup); })
```

<a id="sym-321713"></a>

## UE::SemanticSearch::Private::FSemanticSearchModule::OnAssetAdded::__anonb14808500302::__anonb14808500402

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchModule.cpp, строка 429 · function

```
UE::SemanticSearch::Private::FSemanticSearchModule::OnAssetAdded::__anonb14808500302::__anonb14808500402(TSet<int64>&& ContainedIDs)
```

Лямбда AST · строки 429–447

```
428 Захват лямбды — [this, AssetData, ID]
430 Если (ContainedIDs.Contains(ID))
433   Объявляет — FIoHash StoredHash;
434   Если (LoadedPackageHashes.RemoveAndCopyValue(ID, StoredHash))
436     Объявляет — FIoHash CurrentHash = GetPackageSavedHash(AssetData);
437     Если (StoredHash == CurrentHash)
439       Завершает вызов без значения
444 Объявляет — const USemanticSearchSettings* Settings = USemanticSearchSettings::Get();
445 Вызывает UE_LOGF(LogSemanticSearch, Verbose, "OnAssetAdded: %ls", *AssetData.GetObjectPathString())
446 Вызывает TriggerIndexing(AssetData, Settings && Settings->bAutoIndexUncachedOnStartup)
```

<a id="sym-321714"></a>

## UE::SemanticSearch::Private::FSemanticSearchModule::OnPackageSaved

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchModule.cpp, строка 451 · function

```
void UE::SemanticSearch::Private::FSemanticSearchModule::OnPackageSaved(const FString & PackageFileName,UPackage * Package,FObjectPostSaveContext ObjectSaveContext)
```

AST · строки 451–479

```
453 Объявляет — const USemanticSearchSettings* Settings = USemanticSearchSettings::Get();
454 Если (!Settings || !Settings->bAutoIndexOnSave)
456   Завершает вызов без значения
459 Если (!IsInIndexedFolder(Package->GetName()))
461   Завершает вызов без значения
464 Объявляет — FName PackageName = Package->GetFName();
465 Объявляет — FIoHash SavedHash = Package->GetSavedHash();
466 Вызывает UE_LOGF(LogSemanticSearch, Verbose, "OnPackageSaved: %ls (deferring until AR matches hash)", *PackageName.ToString())
470 Если (!GEditor)
472   Завершает вызов без значения
474 Объявляет — constexpr int32 InitialRetryCount = 0;
475 Объявляет — FTimerHandle& Handle = PendingPackageSavedTimers.FindOrAdd(PackageName);
476 Вызывает GEditor->GetTimerManager()->SetTimer(Handle, FTimerDelegate::CreateRaw(this, &FSemanticSearchModule::OnPackageSavedDeferred, PackageName, SavedHash, InitialRetryCount), 0.1f, /*bLoop=*/false)
```

<a id="sym-321715"></a>

## UE::SemanticSearch::Private::FSemanticSearchModule::OnPackageSavedDeferred

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchModule.cpp, строка 481 · function

```
void UE::SemanticSearch::Private::FSemanticSearchModule::OnPackageSavedDeferred(FName PackageName,FIoHash ExpectedHash,int32 RetryCount)
```

AST · строки 481–526

```
483 Вызывает check(IsInGameThread())
484 Объявляет — static constexpr int32 MaxRetries = 10;
486 Объявляет — IAssetRegistry& AssetRegistry = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry")).Get();
488 Объявляет — FAssetPackageData AssetPackageData;
489 Объявляет — UE::AssetRegistry::EExists Result = AssetRegistry.TryGetAssetPackageData(PackageName, AssetPackageData);
490 Если (Result != UE::AssetRegistry::EExists::Exists || AssetPackageData.GetPackageSavedHash() != ExpectedHash)
492   Если (RetryCount < MaxRetries)
494     Вызывает UE_LOGF(LogSemanticSearch, Verbose, "OnPackageSavedDeferred: AR not up to date for %ls yet, retrying (%d/%d)", *PackageName.ToString(), RetryCount + 1, MaxRetries)
496     Если (GEditor)
498       Объявляет — FTimerHandle& Handle = PendingPackageSavedTimers.FindOrAdd(PackageName);
499       Вызывает GEditor->GetTimerManager()->SetTimer(Handle, FTimerDelegate::CreateRaw(this, &FSemanticSearchModule::OnPackageSavedDeferred, PackageName, ExpectedHash, RetryCount + 1), 0.1f, /*bLoop=*/false)
504   Иначе
506     Вызывает UE_LOGF(LogSemanticSearch, Verbose, "OnPackageSavedDeferred: AR hash never matched for %ls after %d retries, giving up", *PackageName.ToString(), MaxRetries)
508     Вызывает PendingPackageSavedTimers.Remove(PackageName)
511   Завершает вызов без значения
514 Вызывает PendingPackageSavedTimers.Remove(PackageName)
516 Объявляет — TArray<FAssetData> Assets;
517 Вызывает AssetRegistry.GetAssetsByPackageName(PackageName, Assets)
518 Перебор — for (const FAssetData& AssetData : Assets)
520   Если (IsInIndexedFolder(AssetData))
522     Вызывает UE_LOGF(LogSemanticSearch, Verbose, "OnPackageSavedDeferred: indexing %ls", *AssetData.GetObjectPathString())
523     Вызывает TriggerIndexing(AssetData, /*bBuildOnMiss=*/true)
```

<a id="sym-321716"></a>

## UE::SemanticSearch::Private::FSemanticSearchModule::OnAssetRenamed

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchModule.cpp, строка 528 · function

```
void UE::SemanticSearch::Private::FSemanticSearchModule::OnAssetRenamed(const FAssetData & NewAssetData,const FString & OldObjectPath)
```

AST · строки 528–563

```
530 Объявляет — const USemanticSearchSettings* Settings = USemanticSearchSettings::Get();
531 Объявляет — const bool bOldInFolder = IsInIndexedFolder(OldObjectPath);
532 Объявляет — const bool bNewInFolder = IsInIndexedFolder(NewAssetData);
534 Вызывает UE_LOGF(LogSemanticSearch, Verbose, "OnAssetRenamed: %ls -> %ls (OldInFolder=%d, NewInFolder=%d)", *OldObjectPath, *NewAssetData.GetObjectPathString(), bOldInFolder, bNewInFolder)
537 Если (!bOldInFolder && !bNewInFolder)
539   Завершает вызов без значения
542 Если (bOldInFolder && bNewInFolder)
546   Вызывает UE_LOGF(LogSemanticSearch, Verbose, "OnAssetRenamed: enqueuing update for %ls -> %ls", *OldObjectPath, *NewAssetData.GetObjectPathString())
548   Вызывает FHybridSearchIndex::Get().RemoveByPath(FString(OldObjectPath))
549   Вызывает TriggerIndexing(NewAssetData, Settings && Settings->bAutoIndexOnSave)
551 Иначе
551   Если (bOldInFolder)
553     Вызывает UE_LOGF(LogSemanticSearch, Verbose, "OnAssetRenamed: removed %ls from index (moved out of indexed folder)", *OldObjectPath)
555     Вызывает FHybridSearchIndex::Get().RemoveByPath(FString(OldObjectPath))
557   Иначе
559     Вызывает UE_LOGF(LogSemanticSearch, Verbose, "OnAssetRenamed: moved into indexed folder, indexing %ls", *NewAssetData.GetObjectPathString())
561     Вызывает TriggerIndexing(NewAssetData, Settings && Settings->bAutoIndexOnSave)
```

<a id="sym-321717"></a>

## UE::SemanticSearch::Private::FSemanticSearchModule::OnAssetRemoved

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchModule.cpp, строка 565 · function

```
void UE::SemanticSearch::Private::FSemanticSearchModule::OnAssetRemoved(const FAssetData & AssetData)
```

AST · строки 565–571

```
567 Если (ISemanticSearchModule::IsInIndexedFolder(AssetData))
569   Вызывает FHybridSearchIndex::Get().Remove(FAssetData(AssetData))
```

<a id="sym-321718"></a>

## UE::SemanticSearch::Private::FSemanticSearchModule::GetEmbeddingProvider

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchModule.cpp, строка 573 · function

```
TSharedPtr<IEmbeddingProvider> UE::SemanticSearch::Private::FSemanticSearchModule::GetEmbeddingProvider() const
```

AST · строки 573–576

```
575 Возвращает RegisteredEmbeddingProvider
```

<a id="sym-321719"></a>

## UE::SemanticSearch::Private::FSemanticSearchModule::RegisterEmbeddingProvider

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchModule.cpp, строка 578 · function

```
void UE::SemanticSearch::Private::FSemanticSearchModule::RegisterEmbeddingProvider(TUniquePtr<IEmbeddingProvider> && EmbeddingProvider,bool bRebuildIndex)
```

AST · строки 578–614

```
580 Вызывает check(IsInGameThread())
582 Если (!EmbeddingProvider)
584   Вызывает UE_LOGF(LogSemanticSearch, Warning, "RegisterEmbeddingProvider: ignoring null provider")
585   Завершает вызов без значения
589 Вызывает CancelIndexing()
591 Объявляет — const int32 NewDimension = EmbeddingProvider->GetEmbeddingDimension();
593 Если (NewDimension > 0)
595   Объявляет — const int32 OldDimension = FHybridSearchIndex::Get().GetCachedIndexStats().Dimension;
596   Записывает в RegisteredEmbeddingProvider значение MakeShareable<IEmbeddingProvider>(EmbeddingProvider.Release())
598   Если (bIsInitialized && bRebuildIndex)
600     Вызывает RebuildVectorIndexAsFlat(NewDimension)
601     Вызывает UE_LOGF(LogSemanticSearch, Log, "Embedding provider replaced (NewDim=%d, OldDim=%d): rebuilt vector index as Flat", NewDimension, OldDimension)
608 Иначе
610   Вызывает UE_LOGF(LogSemanticSearch, Warning, "RegisterEmbeddingProvider: new provider reports dimension %d; leaving hybrid index untouched and keep the previous provider", NewDimension)
```

<a id="sym-321720"></a>

## UE::SemanticSearch::Private::FSemanticSearchModule::RebuildVectorIndexAsFlat

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchModule.cpp, строка 616 · function

```
void UE::SemanticSearch::Private::FSemanticSearchModule::RebuildVectorIndexAsFlat(int32 NewDimension)
```

AST · строки 616–640

```
618 Вызывает check(IsInGameThread())
619 Вызывает check(NewDimension > 0)
621 Объявляет — FHybridSearchIndex& Index = FHybridSearchIndex::Get();
622 Объявляет — const USemanticSearchSettings* Settings = USemanticSearchSettings::Get();
623 Объявляет — TSharedPtr<IVectorIndex> NewIndex = CreateVectorIndex( ESemanticSearchIndexType::Flat, NewDimension, Settings);
629 Вызывает Index.InvalidateIndexId()
630 Вызывает Index.SetVectorIndex(NewIndex)
631 Вызывает Index.ClearBM25()
632 Вызывает Index.ResetBM25AndFailedState()
634 Объявляет — USemanticSearchSettings* MutableSettings = GetMutableDefault<USemanticSearchSettings>();
635 Если (MutableSettings && MutableSettings->IndexType != ESemanticSearchIndexType::Flat)
637   Записывает в MutableSettings->IndexType значение ESemanticSearchIndexType::Flat
638   Вызывает MutableSettings->SaveConfig()
```

<a id="sym-321721"></a>

## UE::SemanticSearch::Private::FSemanticSearchModule::IndexAsset

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchModule.cpp, строка 642 · function

```
void UE::SemanticSearch::Private::FSemanticSearchModule::IndexAsset(const FAssetData & AssetData)
```

Передаёт управление TriggerIndexing с аргументами AssetData, /*bBuildOnMiss=*/true. Сам вызов записан как отдельная инструкция.

AST · строки 642–645

```
644 Вызывает TriggerIndexing(AssetData, /*bBuildOnMiss=*/true)
```

<a id="sym-321722"></a>

## UE::SemanticSearch::Private::FSemanticSearchModule::IndexAssets

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchModule.cpp, строка 647 · function

```
void UE::SemanticSearch::Private::FSemanticSearchModule::IndexAssets(TConstArrayView<FAssetData> Assets)
```

AST · строки 647–724

```
650 Объявляет — TArray<FAssetData> Filtered;
651 Вызывает Filtered.Reserve(Assets.Num())
652 Перебор — for (const FAssetData& Asset : Assets)
654   Если (FAssetProcessorManager::Get().GetProcessorForAsset(Asset))
656     Вызывает Filtered.Add(Asset)
660 Если (Filtered.IsEmpty())
663   Вызывает ClearIndexingPending()
664   Завершает вызов без значения
666 Вызывает ApplyHttpOverrides()
667 Объявляет — const uint32 CurIndexId = FHybridSearchIndex::Get().GetIndexId();
668 Объявляет — const uint32 CapturedEpoch = IndexingEpoch;
669 Вызывает OnBatchIndexingStarted(Filtered.Num())
671 Объявляет — FHybridSearchIndex& Index = FHybridSearchIndex::Get();
672 Объявляет — FSemanticSearchIndexStats Stats = Index.GetCachedIndexStats();
673 Объявляет — const bool bQuantized = Stats.bSupportsQuantization && Stats.bIsTrained;
675 Если (bQuantized)
677   Объявляет — FIoHash CodebookHash = Index.GetCachedCodebookHash();
679   Вызывает FAssetProcessorManager::Get().BatchGetQuantizedIndexingData(Filtered, CodebookHash, [this, CurIndexId, CapturedEpoch](const FAssetData& Asset, FAssetIndexingResult&& Result, FString&& Error, EAssetIndexFailureReason Reason) { if (!Error.IsEmpty() || Result.QuantizedCodes.IsEmpty()) { if (Reason != EAssetIndexFailureReason::None) { UE_LOGF(LogSemanticSearch, Verbose, "Failed to get quantized codes for %ls: %ls", *Asset.GetObjectPathString(), Error.IsEmpty() ? TEXT("empty result") : *Error); FHybridSearchIndex::Get().MarkFailed(GetAssetIndexID(Asset), Reason, CurIndexId); } OnIndexingFinished(false, CapturedEpoch, Reason); return; } FHybridSearchIndex::Get().AddQuantized( FAssetData(Asset), MoveTemp(Result.QuantizedCodes), MoveTemp(Result.Caption), MoveTemp(Result.Keywords), CurIndexId); OnIndexingFinished(true, CapturedEpoch); }, /*bBuildOnMiss=*/true)
700 Иначе
702   Вызывает FAssetProcessorManager::Get().BatchGetIndexingData(Filtered, [this, CurIndexId, CapturedEpoch](const FAssetData& Asset, FAssetIndexingResult&& Result, FString&& Error, EAssetIndexFailureReason Reason) { if (!Error.IsEmpty() || Result.Embedding.IsEmpty()) { if (Reason != EAssetIndexFailureReason::None) { UE_LOGF(LogSemanticSearch, Verbose, "Indexing failed for %ls: %ls", *Asset.GetObjectPathString(), Error.IsEmpty() ? TEXT("empty embedding") : *Error); FHybridSearchIndex::Get().MarkFailed(GetAssetIndexID(Asset), Reason, CurIndexId); } OnIndexingFinished(false, CapturedEpoch, Reason); return; } FHybridSearchIndex::Get().Add( FAssetData(Asset), MoveTemp(Result.Embedding), MoveTemp(Result.Caption), MoveTemp(Result.Keywords), CurIndexId); OnIndexingFinished(true, CapturedEpoch); }, /*bBuildOnMiss=*/true)
```

<a id="sym-321723"></a>

## UE::SemanticSearch::Private::FSemanticSearchModule::IndexAssets::__anonb14808500502

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchModule.cpp, строка 681 · function

```
UE::SemanticSearch::Private::FSemanticSearchModule::IndexAssets::__anonb14808500502(const FAssetData& Asset, FAssetIndexingResult&& Result, FString&& Error, EAssetIndexFailureReason Reason)
```

Лямбда AST · строки 681–698

```
680 Захват лямбды — [this, CurIndexId, CapturedEpoch]
682 Если (!Error.IsEmpty() || Result.QuantizedCodes.IsEmpty())
684   Если (Reason != EAssetIndexFailureReason::None)
686     Вызывает UE_LOGF(LogSemanticSearch, Verbose, "Failed to get quantized codes for %ls: %ls", *Asset.GetObjectPathString(), Error.IsEmpty() ? TEXT("empty result") : *Error)
688     Вызывает FHybridSearchIndex::Get().MarkFailed(GetAssetIndexID(Asset), Reason, CurIndexId)
690   Вызывает OnIndexingFinished(false, CapturedEpoch, Reason)
691   Завершает вызов без значения
694 Вызывает FHybridSearchIndex::Get().AddQuantized( FAssetData(Asset), MoveTemp(Result.QuantizedCodes), MoveTemp(Result.Caption), MoveTemp(Result.Keywords), CurIndexId)
697 Вызывает OnIndexingFinished(true, CapturedEpoch)
```

<a id="sym-321724"></a>

## UE::SemanticSearch::Private::FSemanticSearchModule::IndexAssets::__anonb14808500602

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchModule.cpp, строка 704 · function

```
UE::SemanticSearch::Private::FSemanticSearchModule::IndexAssets::__anonb14808500602(const FAssetData& Asset, FAssetIndexingResult&& Result, FString&& Error, EAssetIndexFailureReason Reason)
```

Лямбда AST · строки 704–722

```
703 Захват лямбды — [this, CurIndexId, CapturedEpoch]
705 Если (!Error.IsEmpty() || Result.Embedding.IsEmpty())
707   Если (Reason != EAssetIndexFailureReason::None)
709     Вызывает UE_LOGF(LogSemanticSearch, Verbose, "Indexing failed for %ls: %ls", *Asset.GetObjectPathString(), Error.IsEmpty() ? TEXT("empty embedding") : *Error)
712     Вызывает FHybridSearchIndex::Get().MarkFailed(GetAssetIndexID(Asset), Reason, CurIndexId)
714   Вызывает OnIndexingFinished(false, CapturedEpoch, Reason)
715   Завершает вызов без значения
718 Вызывает FHybridSearchIndex::Get().Add( FAssetData(Asset), MoveTemp(Result.Embedding), MoveTemp(Result.Caption), MoveTemp(Result.Keywords), CurIndexId)
721 Вызывает OnIndexingFinished(true, CapturedEpoch)
```

<a id="sym-321725"></a>

## UE::SemanticSearch::Private::FSemanticSearchModule::OnIndexingStarted

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchModule.cpp, строка 726 · function

```
void UE::SemanticSearch::Private::FSemanticSearchModule::OnIndexingStarted()
```

AST · строки 726–752

```
728 Вызывает ClearIndexingPending()
729 Операция — ++IndexingTotal
730 Вызывает bIndexingInProgress.store(true, std::memory_order_release)
732 Если (!IsRunningCommandlet())
734   Если (!ProgressHandle.IsValid())
736     Записывает в ProgressHandle значение FSlateNotificationManager::Get().StartProgressNotification( FText::FromString(FString::Printf(TEXT("Processed 0/%d"), IndexingTotal)), IndexingTotal)
739     Если (GEditor && !ProgressUpdateTimerHandle.IsValid())
741       Вызывает GEditor->GetTimerManager()->SetTimer(ProgressUpdateTimerHandle, FTimerDelegate::CreateRaw(this, &FSemanticSearchModule::UpdateProgressNotification), 0.1f, /*bLoop=*/true)
747   Если (DismissTimerHandle.IsValid() && GEditor)
749     Вызывает GEditor->GetTimerManager()->ClearTimer(DismissTimerHandle)
```

<a id="sym-321726"></a>

## UE::SemanticSearch::Private::FSemanticSearchModule::OnBatchIndexingStarted

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchModule.cpp, строка 754 · function

```
void UE::SemanticSearch::Private::FSemanticSearchModule::OnBatchIndexingStarted(int32 Count)
```

AST · строки 754–780

```
756 Вызывает ClearIndexingPending()
757 Обновляет IndexingTotal операцией += с Count
758 Вызывает bIndexingInProgress.store(true, std::memory_order_release)
760 Если (!IsRunningCommandlet())
762   Если (!ProgressHandle.IsValid())
764     Записывает в ProgressHandle значение FSlateNotificationManager::Get().StartProgressNotification( FText::FromString(FString::Printf(TEXT("Processed 0/%d"), IndexingTotal)), IndexingTotal)
767     Если (GEditor && !ProgressUpdateTimerHandle.IsValid())
769       Вызывает GEditor->GetTimerManager()->SetTimer(ProgressUpdateTimerHandle, FTimerDelegate::CreateRaw(this, &FSemanticSearchModule::UpdateProgressNotification), 0.1f, /*bLoop=*/true)
775   Если (DismissTimerHandle.IsValid() && GEditor)
777     Вызывает GEditor->GetTimerManager()->ClearTimer(DismissTimerHandle)
```

<a id="sym-321727"></a>

## UE::SemanticSearch::Private::FSemanticSearchModule::OnIndexingFinished

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchModule.cpp, строка 782 · function

```
void UE::SemanticSearch::Private::FSemanticSearchModule::OnIndexingFinished(bool bSuccess,uint32 Epoch,EAssetIndexFailureReason Reason)
```

AST · строки 782–827

```
784 Вызывает AsyncTask(ENamedThreads::GameThread, [this, bSuccess, Epoch, Reason]() { if (Epoch != IndexingEpoch) { return; } if (bSuccess) { ++IndexingCompleted; } else if (Reason == EAssetIndexFailureReason::PreProcessor) { ++IndexingPreProcessorFailed; } else if (Reason == EAssetIndexFailureReason::Provider) { ++IndexingFailed; } else { // Reason == None: cancellation or cache-miss-without-buildOnMiss. --IndexingTotal; } const int32 DoneCount = IndexingCompleted + IndexingFailed + IndexingPreProcessorFailed; if (DoneCount % 50 == 0) { FHybridSearchIndex::Get().OnIndexChanged().Broadcast(true); } if (DoneCount >= IndexingTotal) { ResetHttpOverrides(); bIndexingInProgress.store(false, std::memory_order_release); if (GEditor) { GEditor->GetTimerManager()->SetTimer(DismissTimerHandle, FTimerDelegate::CreateRaw(this, &FSemanticSearchModule::DismissProgressNotification), 5.0f, /*bLoop=*/false); } } })
```

<a id="sym-321728"></a>

## UE::SemanticSearch::Private::FSemanticSearchModule::OnIndexingFinished::__anonb14808500702

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchModule.cpp, строка 785 · function

```
UE::SemanticSearch::Private::FSemanticSearchModule::OnIndexingFinished::__anonb14808500702()
```

Лямбда AST · строки 785–826

```
784 Захват лямбды — [this, bSuccess, Epoch, Reason]
786 Если (Epoch != IndexingEpoch)
788   Завершает вызов без значения
791 Если (bSuccess)
793   Операция — ++IndexingCompleted
795 Иначе
795   Если (Reason == EAssetIndexFailureReason::PreProcessor)
797     Операция — ++IndexingPreProcessorFailed
799   Иначе
799     Если (Reason == EAssetIndexFailureReason::Provider)
801       Операция — ++IndexingFailed
803     Иначе
806       Операция — --IndexingTotal
809 Объявляет — const int32 DoneCount = IndexingCompleted + IndexingFailed + IndexingPreProcessorFailed;
810 Если (DoneCount % 50 == 0)
812   Вызывает FHybridSearchIndex::Get().OnIndexChanged().Broadcast(true)
815 Если (DoneCount >= IndexingTotal)
817   Вызывает ResetHttpOverrides()
818   Вызывает bIndexingInProgress.store(false, std::memory_order_release)
819   Если (GEditor)
821     Вызывает GEditor->GetTimerManager()->SetTimer(DismissTimerHandle, FTimerDelegate::CreateRaw(this, &FSemanticSearchModule::DismissProgressNotification), 5.0f, /*bLoop=*/false)
```

<a id="sym-321729"></a>

## UE::SemanticSearch::Private::FSemanticSearchModule::UpdateProgressNotification

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchModule.cpp, строка 829 · function

```
void UE::SemanticSearch::Private::FSemanticSearchModule::UpdateProgressNotification()
```

AST · строки 829–843

```
831 Если (!ProgressHandle.IsValid() || IsRunningCommandlet())
833   Завершает вызов без значения
836 Объявляет — const int32 DoneCount = IndexingCompleted + IndexingFailed + IndexingPreProcessorFailed;
838 Объявляет — FString Text = FString::Printf(TEXT("Processed %d/%d"), DoneCount, IndexingTotal);
840 Вызывает FSlateNotificationManager::Get().UpdateProgressNotification( ProgressHandle, DoneCount, IndexingTotal, FText::FromString(Text))
```

<a id="sym-321730"></a>

## UE::SemanticSearch::Private::FSemanticSearchModule::DismissProgressNotification

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchModule.cpp, строка 845 · function

```
void UE::SemanticSearch::Private::FSemanticSearchModule::DismissProgressNotification()
```

AST · строки 845–880

```
847 Если (IsRunningCommandlet())
849   Записывает в IndexingTotal значение 0
850   Записывает в IndexingCompleted значение 0
851   Записывает в IndexingFailed значение 0
852   Записывает в IndexingPreProcessorFailed значение 0
853   Вызывает FHybridSearchIndex::Get().OnIndexChanged().Broadcast(true)
854   Завершает вызов без значения
857 Если (ProgressUpdateTimerHandle.IsValid() && GEditor)
859   Вызывает GEditor->GetTimerManager()->ClearTimer(ProgressUpdateTimerHandle)
862 Если (ProgressHandle.IsValid())
864   Вызывает FSlateNotificationManager::Get().CancelProgressNotification(ProgressHandle)
865   Записывает в ProgressHandle значение FProgressNotificationHandle()
868 Объявляет — const int32 PersistableOutcomes = IndexingCompleted + IndexingPreProcessorFailed;
869 Если (PersistableOutcomes >= SaveIndexThreshold)
871   Вызывает SaveIndex()
874 Записывает в IndexingTotal значение 0
875 Записывает в IndexingCompleted значение 0
876 Записывает в IndexingFailed значение 0
877 Записывает в IndexingPreProcessorFailed значение 0
879 Вызывает FHybridSearchIndex::Get().OnIndexChanged().Broadcast(true)
```

<a id="sym-321731"></a>

## UE::SemanticSearch::Private::FSemanticSearchModule::ResetProgressState

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchModule.cpp, строка 882 · function

```
void UE::SemanticSearch::Private::FSemanticSearchModule::ResetProgressState()
```

AST · строки 882–903

```
884 Операция — ++IndexingEpoch
885 Вызывает bIndexingInProgress.store(false, std::memory_order_release)
887 Если (GEditor)
889   Вызывает GEditor->GetTimerManager()->ClearTimer(DismissTimerHandle)
892 Если (ProgressHandle.IsValid())
894   Вызывает FSlateNotificationManager::Get().CancelProgressNotification(ProgressHandle)
895   Записывает в ProgressHandle значение FProgressNotificationHandle()
898 Записывает в IndexingTotal значение 0
899 Записывает в IndexingCompleted значение 0
900 Записывает в IndexingFailed значение 0
901 Вызывает ResetHttpOverrides()
902 Записывает в IndexingPreProcessorFailed значение 0
```

<a id="sym-321732"></a>

## UE::SemanticSearch::Private::FSemanticSearchModule::OnFilesLoaded

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchModule.cpp, строка 905 · function

```
void UE::SemanticSearch::Private::FSemanticSearchModule::OnFilesLoaded()
```

AST · строки 905–944

```
908 Если (bFilesLoaded)
910   Завершает вызов без значения
912 Записывает в bFilesLoaded значение true
927 Вызывает SaveIndex()
929 Если (GEditor)
931   Объявляет — static constexpr float PeriodicSaveIntervalSeconds = 3600.0f;
932   Вызывает GEditor->GetTimerManager()->SetTimer(PeriodicSaveTimerHandle, FTimerDelegate::CreateRaw(this, &FSemanticSearchModule::SaveIndex), PeriodicSaveIntervalSeconds, /*bLoop=*/true)
938 Объявляет — const USemanticSearchSettings* Settings = USemanticSearchSettings::Get();
939 Если (Settings && Settings->bAutoIndexCachedOnStartup)
941   Вызывает UE_LOGF(LogSemanticSearch, Log, "Auto-indexing on startup (bBuildUncached=%d)", Settings->bAutoIndexUncachedOnStartup)
942   Вызывает IndexAllAssets(/*bForceBuild=*/false)
```

<a id="sym-321733"></a>

## UE::SemanticSearch::Private::FSemanticSearchModule::GetIndexStats

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchModule.cpp, строка 946 · function

```
FSemanticSearchIndexStats UE::SemanticSearch::Private::FSemanticSearchModule::GetIndexStats() const
```

AST · строки 946–960

```
948 Объявляет — FSemanticSearchIndexStats Stats = FHybridSearchIndex::Get().GetCachedIndexStats();
950 Объявляет — const USemanticSearchSettings* Settings = USemanticSearchSettings::Get();
951 Записывает в Stats.IndexType значение Settings ? Settings->IndexType : ESemanticSearchIndexType::Flat
952 Записывает в Stats.SupportedAssetCount значение FAssetProcessorManager::Get().GetSupportedAssetCount()
953 Объявляет — const bool bActivelyIndexing = ProgressHandle.IsValid() && IndexingTotal > 0 && (IndexingCompleted + IndexingFailed + IndexingPreProcessorFailed) < IndexingTotal;
957 Записывает в Stats.bIsIndexing значение bActivelyIndexing || bHasPendingIndexingOp
959 Возвращает Stats
```

<a id="sym-321734"></a>

## UE::SemanticSearch::Private::FSemanticSearchModule::SetIndexingPending

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchModule.cpp, строка 962 · function

```
void UE::SemanticSearch::Private::FSemanticSearchModule::SetIndexingPending()
```

AST · строки 962–979

```
964 Вызывает check(IsInGameThread())
965 Записывает в bHasPendingIndexingOp значение true
969 Если (GEditor)
971   Вызывает GEditor->GetTimerManager()->ClearTimer(PendingOpTimeoutHandle)
972   Вызывает GEditor->GetTimerManager()->SetTimer(PendingOpTimeoutHandle, FTimerDelegate::CreateRaw(this, &FSemanticSearchModule::ClearIndexingPending), 5.0f, /*bLoop=*/false)
978 Вызывает FHybridSearchIndex::Get().OnIndexChanged().Broadcast(true)
```

<a id="sym-321735"></a>

## UE::SemanticSearch::Private::FSemanticSearchModule::ClearIndexingPending

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchModule.cpp, строка 981 · function

```
void UE::SemanticSearch::Private::FSemanticSearchModule::ClearIndexingPending()
```

AST · строки 981–994

```
983 Вызывает check(IsInGameThread())
984 Если (!bHasPendingIndexingOp)
986   Завершает вызов без значения
988 Записывает в bHasPendingIndexingOp значение false
989 Если (GEditor)
991   Вызывает GEditor->GetTimerManager()->ClearTimer(PendingOpTimeoutHandle)
993 Вызывает FHybridSearchIndex::Get().OnIndexChanged().Broadcast(true)
```

<a id="sym-321736"></a>

## UE::SemanticSearch::Private::FSemanticSearchModule::CancelIndexing

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchModule.cpp, строка 996 · function

```
void UE::SemanticSearch::Private::FSemanticSearchModule::CancelIndexing()
```

AST · строки 996–1041

```
998 Вызывает check(IsInGameThread())
999 Вызывает FHybridSearchIndex::Get().InvalidateIndexId()
1001 Вызывает FHybridSearchIndex::Get().DiscardPendingMutations()
1003 Вызывает FAssetProcessorManager::Get().CancelAllTasks()
1007 Если (RegisteredEmbeddingProvider)
1009   Вызывает RegisteredEmbeddingProvider->CancelAllPendingRequests()
1012 Если (GEditor)
1014   Вызывает GEditor->GetTimerManager()->ClearTimer(DismissTimerHandle)
1015   Вызывает GEditor->GetTimerManager()->ClearTimer(ProgressUpdateTimerHandle)
1018 Если (ProgressHandle.IsValid())
1020   Вызывает FSlateNotificationManager::Get().CancelProgressNotification(ProgressHandle)
1021   Записывает в ProgressHandle значение FProgressNotificationHandle()
1024 Объявляет — const int32 PersistableOutcomes = IndexingCompleted + IndexingPreProcessorFailed;
1025 Если (PersistableOutcomes > 0 && !IsEngineExitRequested())
1027   Вызывает SaveIndex()
1030 Записывает в IndexingTotal значение 0
1031 Записывает в IndexingCompleted значение 0
1032 Записывает в IndexingFailed значение 0
1033 Вызывает ResetHttpOverrides()
1034 Записывает в IndexingPreProcessorFailed значение 0
1035 Вызывает ClearIndexingPending()
1037 Вызывает bIndexingInProgress.store(false, std::memory_order_release)
1039 Вызывает UE_LOG(LogSemanticSearch, Log, TEXT("CancelIndexing: Canceled all tasks (IndexId=%u)"), FHybridSearchIndex::Get().GetIndexId())
```

<a id="sym-321737"></a>

## UE::SemanticSearch::Private::FSemanticSearchModule::SwitchIndexType

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchModule.cpp, строка 1043 · function

```
void UE::SemanticSearch::Private::FSemanticSearchModule::SwitchIndexType(ESemanticSearchIndexType NewType)
```

AST · строки 1043–1067

```
1045 Если (bIsSwitchingIndexType)
1047   Вызывает UE_LOGF(LogSemanticSearch, Warning, "SwitchIndexType: Already switching, ignoring request")
1048   Завершает вызов без значения
1051 Объявляет — const USemanticSearchSettings* Settings = USemanticSearchSettings::Get();
1052 Если (!Settings || Settings->IndexType == NewType)
1054   Завершает вызов без значения
1057 Записывает в bIsSwitchingIndexType значение true
1059 Если (NewType == ESemanticSearchIndexType::Flat)
1061   Вызывает SwitchToFlatIndex()
1063 Иначе
1065   Вызывает SwitchToQuantizedIndex(NewType)
```

<a id="sym-321738"></a>

## UE::SemanticSearch::Private::FSemanticSearchModule::SwitchToFlatIndex

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchModule.cpp, строка 1069 · function

```
void UE::SemanticSearch::Private::FSemanticSearchModule::SwitchToFlatIndex()
```

AST · строки 1069–1089

```
1071 Объявляет — const USemanticSearchSettings* Settings = USemanticSearchSettings::Get();
1072 Объявляет — const int32 Dimension = FHybridSearchIndex::Get().GetCachedIndexStats().Dimension;
1074 Вызывает CancelIndexing()
1076 Объявляет — TSharedPtr<IVectorIndex> NewIndex = CreateVectorIndex(ESemanticSearchIndexType::Flat, Dimension, Settings);
1077 Вызывает FHybridSearchIndex::Get().SetVectorIndex(NewIndex)
1078 Вызывает FHybridSearchIndex::Get().ClearBM25()
1080 Объявляет — USemanticSearchSettings* MutableSettings = GetMutableDefault<USemanticSearchSettings>();
1081 Записывает в MutableSettings->IndexType значение ESemanticSearchIndexType::Flat
1082 Вызывает MutableSettings->SaveConfig()
1084 Вызывает UE_LOGF(LogSemanticSearch, Log, "Switched to Flat index, re-indexing all assets from DDC...")
1085 Записывает в bIsSwitchingIndexType значение false
1088 Вызывает IndexAllAssets(/*bForceBuild=*/true)
```

<a id="sym-321739"></a>

## UE::SemanticSearch::Private::FSemanticSearchModule::SwitchToQuantizedIndex

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchModule.cpp, строка 1091 · function

```
void UE::SemanticSearch::Private::FSemanticSearchModule::SwitchToQuantizedIndex(ESemanticSearchIndexType NewType,bool bForceTrain)
```

AST · строки 1091–1232

```
1093 Объявляет — const USemanticSearchSettings* Settings = USemanticSearchSettings::Get();
1094 Объявляет — FHybridSearchIndex& Index = FHybridSearchIndex::Get();
1095 Объявляет — FSemanticSearchIndexStats Stats = Index.GetCachedIndexStats();
1096 Объявляет — const int32 Dimension = Stats.Dimension;
1098 Если (Dimension == 0)
1100   Вызывает UE_LOGF(LogSemanticSearch, Warning, "SwitchToQuantizedIndex: Current index dimension zero, cannot switch")
1101   Записывает в bIsSwitchingIndexType значение false
1102   Вызывает FHybridSearchIndex::Get().OnIndexChanged().Broadcast(false)
1103   Завершает вызов без значения
1107 Объявляет — TSharedPtr<IVectorIndex> NewIndex;
1108 Если (!bForceTrain)
1110   Объявляет — const FString CodebookPath = FHybridSearchIndex::GetCodebookPath(NewType);
1111   Объявляет — TArray<uint8> CodebookData;
1112   Если (FFileHelper::LoadFileToArray(CodebookData, *CodebookPath))
1114     Записывает в NewIndex значение DeserializeCodebook(NewType, CodebookData, Dimension)
1115     Если (NewIndex)
1117       Вызывает UE_LOGF(LogSemanticSearch, Log, "Loaded existing codebook from %ls, skipping training", *CodebookPath)
1122 Если (NewIndex)
1124   Вызывает CancelIndexing()
1126   Вызывает FHybridSearchIndex::Get().SetVectorIndex(NewIndex)
1127   Вызывает FHybridSearchIndex::Get().ClearBM25()
1129   Объявляет — USemanticSearchSettings* MutableSettings = GetMutableDefault<USemanticSearchSettings>();
1130   Записывает в MutableSettings->IndexType значение NewType
1131   Вызывает MutableSettings->SaveConfig()
1133   Вызывает UE_LOGF(LogSemanticSearch, Log, "Switched to quantized index with existing codebook, re-indexing from DDC...")
1134   Записывает в bIsSwitchingIndexType значение false
1137   Вызывает IndexAllAssets(/*bForceBuild=*/true)
1139 Иначе
1142   Если (Stats.VectorCount == 0)
1144     Вызывает UE_LOGF(LogSemanticSearch, Warning, "SwitchToQuantizedIndex: No vectors available for training")
1145     Записывает в bIsSwitchingIndexType значение false
1146     Вызывает FHybridSearchIndex::Get().OnIndexChanged().Broadcast(false)
1147     Завершает вызов без значения
1152   Объявляет — IAssetRegistry& AssetRegistry = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry")).Get();
1153   Объявляет — TArray<FAssetData> AllAssets;
1154   Вызывает AssetRegistry.GetAllAssets(AllAssets, /*bIncludeOnlyOnDiskAssets=*/true)
1156   Объявляет — TArray<int64> CandidateIDs;
1157   Вызывает CandidateIDs.Reserve(AllAssets.Num())
1158   Перебор — for (const FAssetData& Asset : AllAssets)
1160     Если (!Asset.IsRedirector() && IsInIndexedFolder(Asset))
1162       Вызывает CandidateIDs.Add(GetAssetIndexID(Asset))
1166   Вызывает Index.ExtractEmbeddingsAsync(MoveTemp(CandidateIDs), [this, NewType, Dimension, Settings](TArray<int64>&& AllIDs, TArray<float>&& TrainingVectors, int32 Dim) { if (AllIDs.Num() == 0) { UE_LOGF(LogSemanticSearch, Warning, "SwitchToQuantizedIndex: Could not retrieve any vectors for training"); bIsSwitchingIndexType = false; FHybridSearchIndex::Get().OnIndexChanged().Broadcast(false); return; } TSharedPtr<IVectorIndex> TrainedIndex = CreateVectorIndex(NewType, Dimension, Settings); UE_LOGF(LogSemanticSearch, Log, "Training quantized index (type=%d) with %d vectors (dim=%d)...", static_cast<uint8>(NewType), AllIDs.Num(), Dimension); FProgressNotificationHandle SwitchProgress = FSlateNotificationManager::Get().StartProgressNotification( NSLOCTEXT("SemanticSearch", "TrainingIndex", "Training quantized index..."), 0); // Train on background thread, then swap and re-index from DDC on game thread Async(EAsyncExecution::ThreadPool, [this, NewType, TrainedIndex, TrainingVectors = MoveTemp(TrainingVectors), NumVectors = AllIDs.Num(), SwitchProgress]() mutable { TrainedIndex->Train(TrainingVectors, NumVectors); auto* QuantizedIndex = static_cast<IQuantizedVectorIndex*>(TrainedIndex.Get()); // Save codebook const FString CodebookPath = FHybridSearchIndex::GetCodebookPath(NewType); if (!CodebookPath.IsEmpty()) { TArray<uint8> CodebookData = QuantizedIndex->SerializeCodebook(); FString CodebookDir = FPaths::GetPath(CodebookPath); IFileManager::Get().MakeDirectory(*CodebookDir, /*bTree=*/true); if (FFileHelper::SaveArrayToFile(CodebookData, *CodebookPath)) { UE_LOGF(LogSemanticSearch, Log, "Saved codebook to %ls", *CodebookPath); } else { UE_LOGF(LogSemanticSearch, Warning, "Failed to save codebook to %ls", *CodebookPath); } } // Finalize on game thread — swap index and re-index all assets from DDC AsyncTask(ENamedThreads::GameThread, [this, NewType, TrainedIndex = MoveTemp(TrainedIndex), NumVectors, SwitchProgress]() mutable { CancelIndexing(); FHybridSearchIndex::Get().SetVectorIndex(MoveTemp(TrainedIndex)); FHybridSearchIndex::Get().ClearBM25(); USemanticSearchSettings* MutableSettings = GetMutableDefault<USemanticSearchSettings>(); MutableSettings->IndexType = NewType; MutableSettings->SaveConfig(); FSlateNotificationManager::Get().CancelProgressNotification(SwitchProgress); bIsSwitchingIndexType = false; UE_LOGF(LogSemanticSearch, Log, "Quantized index trained, re-indexing %d assets from DDC...", NumVectors); IndexAllAssets(/*bForceBuild=*/true); }); }); })
```

<a id="sym-321740"></a>

## UE::SemanticSearch::Private::FSemanticSearchModule::SwitchToQuantizedIndex::__anonb14808500802

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchModule.cpp, строка 1168 · function

```
UE::SemanticSearch::Private::FSemanticSearchModule::SwitchToQuantizedIndex::__anonb14808500802(TArray<int64>&& AllIDs, TArray<float>&& TrainingVectors, int32 Dim)
```

Лямбда AST · строки 1168–1230

```
1167 Захват лямбды — [this, NewType, Dimension, Settings]
1169 Если (AllIDs.Num() == 0)
1171   Вызывает UE_LOGF(LogSemanticSearch, Warning, "SwitchToQuantizedIndex: Could not retrieve any vectors for training")
1172   Записывает в bIsSwitchingIndexType значение false
1173   Вызывает FHybridSearchIndex::Get().OnIndexChanged().Broadcast(false)
1174   Завершает вызов без значения
1177 Объявляет — TSharedPtr<IVectorIndex> TrainedIndex = CreateVectorIndex(NewType, Dimension, Settings);
1179 Вызывает UE_LOGF(LogSemanticSearch, Log, "Training quantized index (type=%d) with %d vectors (dim=%d)...", static_cast<uint8>(NewType), AllIDs.Num(), Dimension)
1182 Объявляет — FProgressNotificationHandle SwitchProgress = FSlateNotificationManager::Get().StartProgressNotification( NSLOCTEXT("SemanticSearch", "TrainingIndex", "Training quantized index..."), 0);
1186 Вызывает Async(EAsyncExecution::ThreadPool, [this, NewType, TrainedIndex, TrainingVectors = MoveTemp(TrainingVectors), NumVectors = AllIDs.Num(), SwitchProgress]() mutable { TrainedIndex->Train(TrainingVectors, NumVectors); auto* QuantizedIndex = static_cast<IQuantizedVectorIndex*>(TrainedIndex.Get()); // Save codebook const FString CodebookPath = FHybridSearchIndex::GetCodebookPath(NewType); if (!CodebookPath.IsEmpty()) { TArray<uint8> CodebookData = QuantizedIndex->SerializeCodebook(); FString CodebookDir = FPaths::GetPath(CodebookPath); IFileManager::Get().MakeDirectory(*CodebookDir, /*bTree=*/true); if (FFileHelper::SaveArrayToFile(CodebookData, *CodebookPath)) { UE_LOGF(LogSemanticSearch, Log, "Saved codebook to %ls", *CodebookPath); } else { UE_LOGF(LogSemanticSearch, Warning, "Failed to save codebook to %ls", *CodebookPath); } } // Finalize on game thread — swap index and re-index all assets from DDC AsyncTask(ENamedThreads::GameThread, [this, NewType, TrainedIndex = MoveTemp(TrainedIndex), NumVectors, SwitchProgress]() mutable { CancelIndexing(); FHybridSearchIndex::Get().SetVectorIndex(MoveTemp(TrainedIndex)); FHybridSearchIndex::Get().ClearBM25(); USemanticSearchSettings* MutableSettings = GetMutableDefault<USemanticSearchSettings>(); MutableSettings->IndexType = NewType; MutableSettings->SaveConfig(); FSlateNotificationManager::Get().CancelProgressNotification(SwitchProgress); bIsSwitchingIndexType = false; UE_LOGF(LogSemanticSearch, Log, "Quantized index trained, re-indexing %d assets from DDC...", NumVectors); IndexAllAssets(/*bForceBuild=*/true); }); })
```

<a id="sym-321741"></a>

## UE::SemanticSearch::Private::FSemanticSearchModule::SwitchToQuantizedIndex::__anonb14808500802::__anonb14808500902

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchModule.cpp, строка 1188 · function

```
UE::SemanticSearch::Private::FSemanticSearchModule::SwitchToQuantizedIndex::__anonb14808500802::__anonb14808500902()
```

Лямбда AST · строки 1188–1229

```
1187 Захват лямбды — [this, NewType, TrainedIndex, TrainingVectors = MoveTemp(TrainingVectors), NumVectors = AllIDs.Num(), SwitchProgress]
1189 Вызывает TrainedIndex->Train(TrainingVectors, NumVectors)
1191 Объявляет — auto* QuantizedIndex = static_cast<IQuantizedVectorIndex*>(TrainedIndex.Get());
1194 Объявляет — const FString CodebookPath = FHybridSearchIndex::GetCodebookPath(NewType);
1195 Если (!CodebookPath.IsEmpty())
1197   Объявляет — TArray<uint8> CodebookData = QuantizedIndex->SerializeCodebook();
1198   Объявляет — FString CodebookDir = FPaths::GetPath(CodebookPath);
1199   Вызывает IFileManager::Get().MakeDirectory(*CodebookDir, /*bTree=*/true)
1200   Если (FFileHelper::SaveArrayToFile(CodebookData, *CodebookPath))
1202     Вызывает UE_LOGF(LogSemanticSearch, Log, "Saved codebook to %ls", *CodebookPath)
1204   Иначе
1206     Вызывает UE_LOGF(LogSemanticSearch, Warning, "Failed to save codebook to %ls", *CodebookPath)
1211 Вызывает AsyncTask(ENamedThreads::GameThread, [this, NewType, TrainedIndex = MoveTemp(TrainedIndex), NumVectors, SwitchProgress]() mutable { CancelIndexing(); FHybridSearchIndex::Get().SetVectorIndex(MoveTemp(TrainedIndex)); FHybridSearchIndex::Get().ClearBM25(); USemanticSearchSettings* MutableSettings = GetMutableDefault<USemanticSearchSettings>(); MutableSettings->IndexType = NewType; MutableSettings->SaveConfig(); FSlateNotificationManager::Get().CancelProgressNotification(SwitchProgress); bIsSwitchingIndexType = false; UE_LOGF(LogSemanticSearch, Log, "Quantized index trained, re-indexing %d assets from DDC...", NumVectors); IndexAllAssets(/*bForceBuild=*/true); })
```

<a id="sym-321742"></a>

## UE::SemanticSearch::Private::FSemanticSearchModule::SwitchToQuantizedIndex::__anonb14808500802::__anonb14808500902::__anonb14808500a02

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchModule.cpp, строка 1213 · function

```
UE::SemanticSearch::Private::FSemanticSearchModule::SwitchToQuantizedIndex::__anonb14808500802::__anonb14808500902::__anonb14808500a02()
```

Лямбда AST · строки 1213–1228

```
1212 Захват лямбды — [this, NewType, TrainedIndex = MoveTemp(TrainedIndex), NumVectors, SwitchProgress]
1214 Вызывает CancelIndexing()
1216 Вызывает FHybridSearchIndex::Get().SetVectorIndex(MoveTemp(TrainedIndex))
1217 Вызывает FHybridSearchIndex::Get().ClearBM25()
1219 Объявляет — USemanticSearchSettings* MutableSettings = GetMutableDefault<USemanticSearchSettings>();
1220 Записывает в MutableSettings->IndexType значение NewType
1221 Вызывает MutableSettings->SaveConfig()
1222 Вызывает FSlateNotificationManager::Get().CancelProgressNotification(SwitchProgress)
1223 Записывает в bIsSwitchingIndexType значение false
1225 Вызывает UE_LOGF(LogSemanticSearch, Log, "Quantized index trained, re-indexing %d assets from DDC...", NumVectors)
1227 Вызывает IndexAllAssets(/*bForceBuild=*/true)
```

<a id="sym-321743"></a>

## UE::SemanticSearch::Private::FSemanticSearchModule::IndexAllAssets

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchModule.cpp, строка 1234 · function

```
void UE::SemanticSearch::Private::FSemanticSearchModule::IndexAllAssets(bool bForceBuild)
```

AST · строки 1234–1331

```
1236 Вызывает ResetProgressState()
1238 Если (bForceBuild)
1240   Вызывает FHybridSearchIndex::Get().ResetBM25AndFailedState()
1243   Вызывает FAssetProcessorManager::Get().ClearBuildCache()
1246   Объявляет — FHybridSearchIndex& Index = FHybridSearchIndex::Get();
1247   Объявляет — const int32 Dimension = Index.GetCachedIndexStats().Dimension;
1248   Если (Dimension > 0)
1250     Объявляет — const USemanticSearchSettings* Settings = USemanticSearchSettings::Get();
1251     Объявляет — const ESemanticSearchIndexType Type = Settings ? Settings->IndexType : ESemanticSearchIndexType::Flat;
1254     Объявляет — TSharedPtr<IVectorIndex> NewIndex;
1255     Объявляет — const FString CodebookPath = FHybridSearchIndex::GetCodebookPath(Type);
1256     Если (!CodebookPath.IsEmpty())
1258       Объявляет — TArray<uint8> CodebookData;
1259       Если (FFileHelper::LoadFileToArray(CodebookData, *CodebookPath))
1261         Записывает в NewIndex значение DeserializeCodebook(Type, CodebookData, Dimension)
1264     Если (!NewIndex)
1266       Записывает в NewIndex значение CreateVectorIndex(Type, Dimension, Settings)
1268     Вызывает Index.SetVectorIndex(NewIndex)
1272 Объявляет — IAssetRegistry& AssetRegistry = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry")).Get();
1273 Объявляет — TArray<FAssetData> AllAssets;
1274 Вызывает AssetRegistry.GetAllAssets(AllAssets, /*bIncludeOnlyOnDiskAssets=*/true)
1276 Объявляет — const USemanticSearchSettings* Settings = USemanticSearchSettings::Get();
1277 Объявляет — const bool bBuildOnMiss = bForceBuild || (Settings && Settings->bAutoIndexUncachedOnStartup);
1280 Объявляет — TArray<FAssetData> AssetsToIndex;
1281 Вызывает AssetsToIndex.Reserve(AllAssets.Num())
1282 Перебор — for (const FAssetData& Asset : AllAssets)
1284   Если (!Asset.IsRedirector() && IsInIndexedFolder(Asset) && FAssetProcessorManager::Get().GetProcessorForAsset(Asset))
1287     Вызывает AssetsToIndex.Add(Asset)
1291 Если (AssetsToIndex.IsEmpty())
1293   Вызывает ClearIndexingPending()
1294   Вызывает FHybridSearchIndex::Get().OnIndexChanged().Broadcast(true)
1295   Завершает вызов без значения
1297 Вызывает ApplyHttpOverrides()
1304 Если (!bForceBuild)
1306   Объявляет — TArray<int64> CandidateIDs;
1307   Вызывает CandidateIDs.Reserve(AssetsToIndex.Num())
1308   Перебор — for (const FAssetData& Asset : AssetsToIndex)
1310     Вызывает CandidateIDs.Add(GetAssetIndexID(Asset))
1313   Вызывает FHybridSearchIndex::Get().IsFailedAsync(MoveTemp(CandidateIDs), [this, AssetsToIndex = MoveTemp(AssetsToIndex), bBuildOnMiss](TSet<int64>&& FailedIDs) mutable { TArray<FAssetData> Remaining; Remaining.Reserve(AssetsToIndex.Num() - FailedIDs.Num()); for (const FAssetData& Asset : AssetsToIndex) { if (!FailedIDs.Contains(GetAssetIndexID(Asset))) { Remaining.Add(Asset); } } IndexAssetsBatch(MoveTemp(Remaining), bBuildOnMiss); })
1327   Завершает вызов без значения
1330 Вызывает IndexAssetsBatch(MoveTemp(AssetsToIndex), bBuildOnMiss)
```

<a id="sym-321744"></a>

## UE::SemanticSearch::Private::FSemanticSearchModule::IndexAllAssets::__anonb14808500b02

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchModule.cpp, строка 1315 · function

```
UE::SemanticSearch::Private::FSemanticSearchModule::IndexAllAssets::__anonb14808500b02(TSet<int64>&& FailedIDs)
```

Лямбда AST · строки 1315–1326

```
1314 Захват лямбды — [this, AssetsToIndex = MoveTemp(AssetsToIndex), bBuildOnMiss]
1316 Объявляет — TArray<FAssetData> Remaining;
1317 Вызывает Remaining.Reserve(AssetsToIndex.Num() - FailedIDs.Num())
1318 Перебор — for (const FAssetData& Asset : AssetsToIndex)
1320   Если (!FailedIDs.Contains(GetAssetIndexID(Asset)))
1322     Вызывает Remaining.Add(Asset)
1325 Вызывает IndexAssetsBatch(MoveTemp(Remaining), bBuildOnMiss)
```

<a id="sym-321745"></a>

## UE::SemanticSearch::Private::FSemanticSearchModule::IndexAssetsBatch

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchModule.cpp, строка 1333 · function

```
void UE::SemanticSearch::Private::FSemanticSearchModule::IndexAssetsBatch(TArray<FAssetData> AssetsToIndex,bool bBuildOnMiss)
```

AST · строки 1333–1411

```
1335 Если (AssetsToIndex.IsEmpty())
1337   Вызывает ClearIndexingPending()
1338   Вызывает FHybridSearchIndex::Get().OnIndexChanged().Broadcast(true)
1339   Завершает вызов без значения
1342 Объявляет — const uint32 CurIndexId = FHybridSearchIndex::Get().GetIndexId();
1343 Объявляет — const uint32 CurEpoch = IndexingEpoch;
1344 Вызывает OnBatchIndexingStarted(AssetsToIndex.Num())
1346 Объявляет — FHybridSearchIndex& Index = FHybridSearchIndex::Get();
1347 Объявляет — FSemanticSearchIndexStats IndexStats = Index.GetCachedIndexStats();
1348 Объявляет — const bool bQuantized = IndexStats.bSupportsQuantization && IndexStats.bIsTrained;
1350 Если (bQuantized)
1352   Объявляет — FIoHash CodebookHash = Index.GetCachedCodebookHash();
1354   Вызывает FAssetProcessorManager::Get().BatchGetQuantizedIndexingData(AssetsToIndex, CodebookHash, [this, CurIndexId, CurEpoch](const FAssetData& Asset, FAssetIndexingResult&& Result, FString&& Error, EAssetIndexFailureReason Reason) { if (!Error.IsEmpty() || Result.QuantizedCodes.IsEmpty()) { if (Reason != EAssetIndexFailureReason::None) { UE_LOGF(LogSemanticSearch, Verbose, "Failed to get quantized codes for %ls: %ls", *Asset.GetObjectPathString(), Error.IsEmpty() ? TEXT("empty result") : *Error); FHybridSearchIndex::Get().MarkFailed(GetAssetIndexID(Asset), Reason, CurIndexId); } OnIndexingFinished(false, CurEpoch, Reason); return; } FHybridSearchIndex::Get().AddQuantized( FAssetData(Asset), MoveTemp(Result.QuantizedCodes), MoveTemp(Result.Caption), MoveTemp(Result.Keywords), CurIndexId); OnIndexingFinished(true, CurEpoch); }, bBuildOnMiss)
1375 Иначе
1377   Вызывает FAssetProcessorManager::Get().BatchGetIndexingData(AssetsToIndex, [this, CurIndexId, bBuildOnMiss, CurEpoch](const FAssetData& Asset, FAssetIndexingResult&& Result, FString&& Error, EAssetIndexFailureReason Reason) { if (!Error.IsEmpty() || Result.Embedding.IsEmpty()) { if (Reason != EAssetIndexFailureReason::None) { if (bBuildOnMiss) { if (IsPreProcessorFailure(Reason)) { UE_LOG(LogSemanticSearch, Verbose, TEXT("Indexing failed for %s: %s"), *Asset.GetObjectPathString(), Error.IsEmpty() ? TEXT("empty embedding") : *Error); } else { UE_LOG(LogSemanticSearch, Warning, TEXT("Indexing failed for %s: %s"), *Asset.GetObjectPathString(), Error.IsEmpty() ? TEXT("empty embedding") : *Error); } } FHybridSearchIndex::Get().MarkFailed(GetAssetIndexID(Asset), Reason, CurIndexId); } OnIndexingFinished(false, CurEpoch, Reason); return; } FHybridSearchIndex::Get().Add( FAssetData(Asset), MoveTemp(Result.Embedding), MoveTemp(Result.Caption), MoveTemp(Result.Keywords), CurIndexId); OnIndexingFinished(true, CurEpoch); }, bBuildOnMiss)
```

<a id="sym-321746"></a>

## UE::SemanticSearch::Private::FSemanticSearchModule::IndexAssetsBatch::__anonb14808500c02

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchModule.cpp, строка 1356 · function

```
UE::SemanticSearch::Private::FSemanticSearchModule::IndexAssetsBatch::__anonb14808500c02(const FAssetData& Asset, FAssetIndexingResult&& Result, FString&& Error, EAssetIndexFailureReason Reason)
```

Лямбда AST · строки 1356–1373

```
1355 Захват лямбды — [this, CurIndexId, CurEpoch]
1357 Если (!Error.IsEmpty() || Result.QuantizedCodes.IsEmpty())
1359   Если (Reason != EAssetIndexFailureReason::None)
1361     Вызывает UE_LOGF(LogSemanticSearch, Verbose, "Failed to get quantized codes for %ls: %ls", *Asset.GetObjectPathString(), Error.IsEmpty() ? TEXT("empty result") : *Error)
1363     Вызывает FHybridSearchIndex::Get().MarkFailed(GetAssetIndexID(Asset), Reason, CurIndexId)
1365   Вызывает OnIndexingFinished(false, CurEpoch, Reason)
1366   Завершает вызов без значения
1369 Вызывает FHybridSearchIndex::Get().AddQuantized( FAssetData(Asset), MoveTemp(Result.QuantizedCodes), MoveTemp(Result.Caption), MoveTemp(Result.Keywords), CurIndexId)
1372 Вызывает OnIndexingFinished(true, CurEpoch)
```

<a id="sym-321747"></a>

## UE::SemanticSearch::Private::FSemanticSearchModule::IndexAssetsBatch::__anonb14808500d02

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchModule.cpp, строка 1379 · function

```
UE::SemanticSearch::Private::FSemanticSearchModule::IndexAssetsBatch::__anonb14808500d02(const FAssetData& Asset, FAssetIndexingResult&& Result, FString&& Error, EAssetIndexFailureReason Reason)
```

Лямбда AST · строки 1379–1409

```
1378 Захват лямбды — [this, CurIndexId, bBuildOnMiss, CurEpoch]
1380 Если (!Error.IsEmpty() || Result.Embedding.IsEmpty())
1382   Если (Reason != EAssetIndexFailureReason::None)
1384     Если (bBuildOnMiss)
1386       Если (IsPreProcessorFailure(Reason))
1388         Вызывает UE_LOG(LogSemanticSearch, Verbose, TEXT("Indexing failed for %s: %s"), *Asset.GetObjectPathString(), Error.IsEmpty() ? TEXT("empty embedding") : *Error)
1392       Иначе
1394         Вызывает UE_LOG(LogSemanticSearch, Warning, TEXT("Indexing failed for %s: %s"), *Asset.GetObjectPathString(), Error.IsEmpty() ? TEXT("empty embedding") : *Error)
1399     Вызывает FHybridSearchIndex::Get().MarkFailed(GetAssetIndexID(Asset), Reason, CurIndexId)
1401   Вызывает OnIndexingFinished(false, CurEpoch, Reason)
1402   Завершает вызов без значения
1405 Вызывает FHybridSearchIndex::Get().Add( FAssetData(Asset), MoveTemp(Result.Embedding), MoveTemp(Result.Caption), MoveTemp(Result.Keywords), CurIndexId)
1408 Вызывает OnIndexingFinished(true, CurEpoch)
```

<a id="sym-321748"></a>

## UE::SemanticSearch::Private::FSemanticSearchModule::RetrainIndex

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchModule.cpp, строка 1413 · function

```
void UE::SemanticSearch::Private::FSemanticSearchModule::RetrainIndex()
```

AST · строки 1413–1430

```
1415 Объявляет — const USemanticSearchSettings* Settings = USemanticSearchSettings::Get();
1416 Если (!Settings || Settings->IndexType == ESemanticSearchIndexType::Flat)
1418   Вызывает UE_LOGF(LogSemanticSearch, Warning, "RetrainIndex: Current index is Flat, nothing to retrain")
1419   Завершает вызов без значения
1422 Если (bIsSwitchingIndexType)
1424   Вызывает UE_LOGF(LogSemanticSearch, Warning, "RetrainIndex: Already switching/retraining, ignoring request")
1425   Завершает вызов без значения
1428 Записывает в bIsSwitchingIndexType значение true
1429 Вызывает SwitchToQuantizedIndex(Settings->IndexType, /*bForceTrain=*/true)
```

<a id="sym-321749"></a>

## UE::SemanticSearch::Private::FSemanticSearchModule::SaveIndex

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchModule.cpp, строка 1432 · function

```
void UE::SemanticSearch::Private::FSemanticSearchModule::SaveIndex()
```

AST · строки 1432–1496

```
1435 Если (IsRunningCommandlet())
1437   Завершает вызов без значения
1440 Объявляет — FHybridSearchIndex& Index = FHybridSearchIndex::Get();
1441 Если (!Index.GetCachedIndexStats().bIsInitialized)
1443   Завершает вызов без значения
1448 Объявляет — IAssetRegistry& AssetRegistry = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry")).Get();
1450 Объявляет — TArray<int64> CandidateIDs;
1451 Объявляет — TMap<int64, FIoHash> AllHashes;
1454 Объявляет — TSet<int64> IndexedFolderIDs;
1455 Вызывает AssetRegistry.EnumerateAllAssets([&CandidateIDs, &AllHashes, &IndexedFolderIDs, &AssetRegistry](const FAssetData& AssetData) { const int64 ID = GetAssetIndexID(AssetData); CandidateIDs.Add(ID); TOptional<FAssetPackageData> PkgData = AssetRegistry.GetAssetPackageDataCopy(AssetData.PackageName); if (PkgData) { AllHashes.Add(ID, PkgData->GetPackageSavedHash()); } if (!AssetData.IsRedirector() && ISemanticSearchModule::IsInIndexedFolder(AssetData)) { IndexedFolderIDs.Add(ID); } return true; })
1477 Вызывает FHybridSearchIndex::Get().PurgePreProcessorFailedNotIn(MoveTemp(IndexedFolderIDs))
1479 Вызывает Index.ContainsAsync(MoveTemp(CandidateIDs), [AllHashes = MoveTemp(AllHashes)](TSet<int64>&& ContainedIDs) { TMap<int64, FIoHash> PackageHashes; PackageHashes.Reserve(ContainedIDs.Num()); for (int64 ID : ContainedIDs) { if (const FIoHash* Hash = AllHashes.Find(ID)) { PackageHashes.Add(ID, *Hash); } } const FString IndexPath = GetSavedIndexPath(); const FString FailedPath = GetPreProcessorFailedPath(); FHybridSearchIndex::Get().Save(IndexPath, FailedPath, MoveTemp(PackageHashes)); })
```

<a id="sym-321750"></a>

## UE::SemanticSearch::Private::FSemanticSearchModule::SaveIndex::__anonb14808500e02

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchModule.cpp, строка 1456 · function

```
UE::SemanticSearch::Private::FSemanticSearchModule::SaveIndex::__anonb14808500e02(const FAssetData& AssetData)
```

Лямбда AST · строки 1456–1469

```
1455 Захват лямбды — [&CandidateIDs, &AllHashes, &IndexedFolderIDs, &AssetRegistry]
1457 Объявляет — const int64 ID = GetAssetIndexID(AssetData);
1458 Вызывает CandidateIDs.Add(ID)
1459 Объявляет — TOptional<FAssetPackageData> PkgData = AssetRegistry.GetAssetPackageDataCopy(AssetData.PackageName);
1460 Если (PkgData)
1462   Вызывает AllHashes.Add(ID, PkgData->GetPackageSavedHash())
1464 Если (!AssetData.IsRedirector() && ISemanticSearchModule::IsInIndexedFolder(AssetData))
1466   Вызывает IndexedFolderIDs.Add(ID)
1468 Возвращает true
```

<a id="sym-321751"></a>

## UE::SemanticSearch::Private::FSemanticSearchModule::SaveIndex::__anonb14808500f02

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchModule.cpp, строка 1481 · function

```
UE::SemanticSearch::Private::FSemanticSearchModule::SaveIndex::__anonb14808500f02(TSet<int64>&& ContainedIDs)
```

Лямбда AST · строки 1481–1495

```
1480 Захват лямбды — [AllHashes = MoveTemp(AllHashes)]
1482 Объявляет — TMap<int64, FIoHash> PackageHashes;
1483 Вызывает PackageHashes.Reserve(ContainedIDs.Num())
1484 Перебор — for (int64 ID : ContainedIDs)
1486   Если (const FIoHash* Hash = AllHashes.Find(ID))
1488     Вызывает PackageHashes.Add(ID, *Hash)
1492 Объявляет — const FString IndexPath = GetSavedIndexPath();
1493 Объявляет — const FString FailedPath = GetPreProcessorFailedPath();
1494 Вызывает FHybridSearchIndex::Get().Save(IndexPath, FailedPath, MoveTemp(PackageHashes))
```

<a id="sym-321752"></a>

## UE::SemanticSearch::Private::FSemanticSearchModule::SearchAsync

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchModule.cpp, строка 1498 · function

```
void UE::SemanticSearch::Private::FSemanticSearchModule::SearchAsync(const FString & QueryText,TConstArrayView<float> QueryEmbedding,int32 K,TConstArrayView<int64> IDFilter,float DistanceCutoff,TFunction<void (TArray<FHybridSearchResult> &&)> Callback)
```

AST · строки 1498–1513

```
1506 Вызывает FHybridSearchIndex::Get().SearchAsync( FString(QueryText), TArray<float>(QueryEmbedding), K, TArray<int64>(IDFilter), DistanceCutoff, MoveTemp(Callback))
```

<a id="sym-321753"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchModule.h, строка 21 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogSemanticSearch,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-321754"></a>

## UE::SemanticSearch::Private::FSemanticSearchModule::Get

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchModule.h, строка 29 · prototype

```
FSemanticSearchModule & UE::SemanticSearch::Private::FSemanticSearchModule::Get()
```

[Разбор связанной реализации](symbols-0322.md#sym-321704)

<a id="sym-321755"></a>

## UE::SemanticSearch::Private::FSemanticSearchModule::GetEmbeddingProvider

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchModule.h, строка 30 · prototype

```
TSharedPtr<IEmbeddingProvider> UE::SemanticSearch::Private::FSemanticSearchModule::GetEmbeddingProvider() const
```

[Разбор связанной реализации](symbols-0322.md#sym-321718)

<a id="sym-321756"></a>

## UE::SemanticSearch::Private::FSemanticSearchModule::StartupModule

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchModule.h, строка 32 · prototype

```
void UE::SemanticSearch::Private::FSemanticSearchModule::StartupModule()
```

[Разбор связанной реализации](symbols-0322.md#sym-321705)

<a id="sym-321757"></a>

## UE::SemanticSearch::Private::FSemanticSearchModule::ShutdownModule

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchModule.h, строка 33 · prototype

```
void UE::SemanticSearch::Private::FSemanticSearchModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0322.md#sym-321707)

<a id="sym-321758"></a>

## UE::SemanticSearch::Private::FSemanticSearchModule::RegisterEmbeddingProvider

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchModule.h, строка 35 · prototype

```
void UE::SemanticSearch::Private::FSemanticSearchModule::RegisterEmbeddingProvider(TUniquePtr<IEmbeddingProvider> && EmbeddingProvider,bool bRebuildIndex)
```

[Разбор связанной реализации](symbols-0322.md#sym-321719)

<a id="sym-321759"></a>

## UE::SemanticSearch::Private::FSemanticSearchModule::Initialize

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchModule.h, строка 36 · prototype

```
void UE::SemanticSearch::Private::FSemanticSearchModule::Initialize()
```

[Разбор связанной реализации](symbols-0322.md#sym-321706)

<a id="sym-321760"></a>

## UE::SemanticSearch::Private::FSemanticSearchModule::IsInitialized

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchModule.h, строка 37 · function

```
bool UE::SemanticSearch::Private::FSemanticSearchModule::IsInitialized() const
```

AST · строки 37–37

```
37 Возвращает bIsInitialized
```

<a id="sym-321761"></a>

## UE::SemanticSearch::Private::FSemanticSearchModule::IndexAsset

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchModule.h, строка 38 · prototype

```
void UE::SemanticSearch::Private::FSemanticSearchModule::IndexAsset(const FAssetData & AssetData)
```

[Разбор связанной реализации](symbols-0322.md#sym-321721)

<a id="sym-321762"></a>

## UE::SemanticSearch::Private::FSemanticSearchModule::IndexAssets

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchModule.h, строка 39 · prototype

```
void UE::SemanticSearch::Private::FSemanticSearchModule::IndexAssets(TConstArrayView<FAssetData> Assets)
```

[Разбор связанной реализации](symbols-0322.md#sym-321722)

<a id="sym-321763"></a>

## UE::SemanticSearch::Private::FSemanticSearchModule::GetIndexStats

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchModule.h, строка 40 · prototype

```
FSemanticSearchIndexStats UE::SemanticSearch::Private::FSemanticSearchModule::GetIndexStats() const
```

[Разбор связанной реализации](symbols-0322.md#sym-321733)

<a id="sym-321764"></a>

## UE::SemanticSearch::Private::FSemanticSearchModule::SwitchIndexType

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchModule.h, строка 41 · prototype

```
void UE::SemanticSearch::Private::FSemanticSearchModule::SwitchIndexType(ESemanticSearchIndexType NewType)
```

[Разбор связанной реализации](symbols-0322.md#sym-321737)

<a id="sym-321765"></a>

## UE::SemanticSearch::Private::FSemanticSearchModule::IndexAllAssets

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchModule.h, строка 42 · prototype

```
void UE::SemanticSearch::Private::FSemanticSearchModule::IndexAllAssets(bool bForceBuild=false)
```

[Разбор связанной реализации](symbols-0322.md#sym-321743)

<a id="sym-321766"></a>

## UE::SemanticSearch::Private::FSemanticSearchModule::RetrainIndex

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchModule.h, строка 43 · prototype

```
void UE::SemanticSearch::Private::FSemanticSearchModule::RetrainIndex()
```

[Разбор связанной реализации](symbols-0322.md#sym-321748)

<a id="sym-321767"></a>

## UE::SemanticSearch::Private::FSemanticSearchModule::CancelIndexing

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchModule.h, строка 44 · prototype

```
void UE::SemanticSearch::Private::FSemanticSearchModule::CancelIndexing()
```

[Разбор связанной реализации](symbols-0322.md#sym-321736)

<a id="sym-321768"></a>

## UE::SemanticSearch::Private::FSemanticSearchModule::SetIndexingPending

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchModule.h, строка 45 · prototype

```
void UE::SemanticSearch::Private::FSemanticSearchModule::SetIndexingPending()
```

[Разбор связанной реализации](symbols-0322.md#sym-321734)

<a id="sym-321769"></a>

## UE::SemanticSearch::Private::FSemanticSearchModule::IsIndexingInProgress

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchModule.h, строка 46 · prototype

```
bool UE::SemanticSearch::Private::FSemanticSearchModule::IsIndexingInProgress() const
```

[Разбор связанной реализации](symbols-0322.md#sym-321703)

<a id="sym-321770"></a>

## UE::SemanticSearch::Private::FSemanticSearchModule::SearchAsync

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchModule.h, строка 47 · prototype

```
void UE::SemanticSearch::Private::FSemanticSearchModule::SearchAsync(const FString & QueryText,TConstArrayView<float> QueryEmbedding,int32 K,TConstArrayView<int64> IDFilter,float DistanceCutoff,TFunction<void (TArray<FHybridSearchResult> &&)> Callback)
```

[Разбор связанной реализации](symbols-0322.md#sym-321752)

<a id="sym-321771"></a>

## UE::SemanticSearch::Private::FSemanticSearchModule::SwitchToFlatIndex

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchModule.h, строка 52 · prototype

```
void UE::SemanticSearch::Private::FSemanticSearchModule::SwitchToFlatIndex()
```

[Разбор связанной реализации](symbols-0322.md#sym-321738)

<a id="sym-321772"></a>

## UE::SemanticSearch::Private::FSemanticSearchModule::SwitchToQuantizedIndex

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchModule.h, строка 53 · prototype

```
void UE::SemanticSearch::Private::FSemanticSearchModule::SwitchToQuantizedIndex(ESemanticSearchIndexType NewType,bool bForceTrain=false)
```

[Разбор связанной реализации](symbols-0322.md#sym-321739)

<a id="sym-321773"></a>

## UE::SemanticSearch::Private::FSemanticSearchModule::TriggerIndexing

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchModule.h, строка 54 · prototype

```
void UE::SemanticSearch::Private::FSemanticSearchModule::TriggerIndexing(const FAssetData & AssetData,bool bBuildOnMiss)
```

[Разбор связанной реализации](symbols-0322.md#sym-321708)

<a id="sym-321774"></a>

## UE::SemanticSearch::Private::FSemanticSearchModule::RebuildVectorIndexAsFlat

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchModule.h, строка 59 · prototype

```
void UE::SemanticSearch::Private::FSemanticSearchModule::RebuildVectorIndexAsFlat(int32 NewDimension)
```

[Разбор связанной реализации](symbols-0322.md#sym-321720)

Комментарий исходника

```
Discard the current vector index and BM25 state and create a fresh Flat index sized to
 NewDimension. Pins USemanticSearchSettings::IndexType to Flat so the choice survives a
 restart. Caller is responsible for clearing LoadedPackageHashes when those no longer apply.
```

<a id="sym-321775"></a>

## UE::SemanticSearch::Private::FSemanticSearchModule::IndexAssetsBatch

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchModule.h, строка 63 · prototype

```
void UE::SemanticSearch::Private::FSemanticSearchModule::IndexAssetsBatch(TArray<FAssetData> AssetsToIndex,bool bBuildOnMiss)
```

[Разбор связанной реализации](symbols-0322.md#sym-321745)

Комментарий исходника

```
Dispatch a filtered batch to the processor manager (flat or quantized). Extracted from IndexAllAssets
 so the async failed-set filter can call it after the IsFailedAsync callback fires.
```

<a id="sym-321776"></a>

## UE::SemanticSearch::Private::FSemanticSearchModule::OnAssetAdded

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchModule.h, строка 65 · prototype

```
void UE::SemanticSearch::Private::FSemanticSearchModule::OnAssetAdded(const FAssetData & AssetData)
```

[Разбор связанной реализации](symbols-0322.md#sym-321711)

<a id="sym-321777"></a>

## UE::SemanticSearch::Private::FSemanticSearchModule::OnPackageSaved

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchModule.h, строка 66 · prototype

```
void UE::SemanticSearch::Private::FSemanticSearchModule::OnPackageSaved(const FString & PackageFileName,UPackage * Package,FObjectPostSaveContext ObjectSaveContext)
```

[Разбор связанной реализации](symbols-0322.md#sym-321714)

<a id="sym-321778"></a>

## UE::SemanticSearch::Private::FSemanticSearchModule::OnPackageSavedDeferred

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchModule.h, строка 67 · prototype

```
void UE::SemanticSearch::Private::FSemanticSearchModule::OnPackageSavedDeferred(FName PackageName,FIoHash ExpectedHash,int32 RetryCount)
```

[Разбор связанной реализации](symbols-0322.md#sym-321715)

<a id="sym-321779"></a>

## UE::SemanticSearch::Private::FSemanticSearchModule::OnAssetRenamed

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchModule.h, строка 68 · prototype

```
void UE::SemanticSearch::Private::FSemanticSearchModule::OnAssetRenamed(const FAssetData & NewAssetData,const FString & OldObjectPath)
```

[Разбор связанной реализации](symbols-0322.md#sym-321716)

<a id="sym-321780"></a>

## UE::SemanticSearch::Private::FSemanticSearchModule::OnAssetRemoved

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchModule.h, строка 69 · prototype

```
void UE::SemanticSearch::Private::FSemanticSearchModule::OnAssetRemoved(const FAssetData & AssetData)
```

[Разбор связанной реализации](symbols-0322.md#sym-321717)

<a id="sym-321781"></a>

## UE::SemanticSearch::Private::FSemanticSearchModule::OnFilesLoaded

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchModule.h, строка 70 · prototype

```
void UE::SemanticSearch::Private::FSemanticSearchModule::OnFilesLoaded()
```

[Разбор связанной реализации](symbols-0322.md#sym-321732)

<a id="sym-321782"></a>

## UE::SemanticSearch::Private::FSemanticSearchModule::OnIndexingStarted

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchModule.h, строка 72 · prototype

```
void UE::SemanticSearch::Private::FSemanticSearchModule::OnIndexingStarted()
```

[Разбор связанной реализации](symbols-0322.md#sym-321725)

<a id="sym-321783"></a>

## UE::SemanticSearch::Private::FSemanticSearchModule::OnBatchIndexingStarted

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchModule.h, строка 73 · prototype

```
void UE::SemanticSearch::Private::FSemanticSearchModule::OnBatchIndexingStarted(int32 Count)
```

[Разбор связанной реализации](symbols-0322.md#sym-321726)

<a id="sym-321784"></a>

## UE::SemanticSearch::Private::FSemanticSearchModule::OnIndexingFinished

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchModule.h, строка 77 · prototype

```
void UE::SemanticSearch::Private::FSemanticSearchModule::OnIndexingFinished(bool bSuccess,uint32 Epoch,EAssetIndexFailureReason Reason=EAssetIndexFailureReason::None)
```

[Разбор связанной реализации](symbols-0322.md#sym-321727)

Комментарий исходника

```
Reason is None on success and on "not-really-failed" outcomes (cancel, cache miss without build);
 PreProcessor / Provider on actual failures. The progress notification splits PreProcessor out of
 "Failed" so the progress chip reconciles with the persistent retryable-only FailedCount.
```

<a id="sym-321785"></a>

## UE::SemanticSearch::Private::FSemanticSearchModule::UpdateProgressNotification

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchModule.h, строка 78 · prototype

```
void UE::SemanticSearch::Private::FSemanticSearchModule::UpdateProgressNotification()
```

[Разбор связанной реализации](symbols-0322.md#sym-321729)

<a id="sym-321786"></a>

## UE::SemanticSearch::Private::FSemanticSearchModule::DismissProgressNotification

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchModule.h, строка 79 · prototype

```
void UE::SemanticSearch::Private::FSemanticSearchModule::DismissProgressNotification()
```

[Разбор связанной реализации](symbols-0322.md#sym-321730)

<a id="sym-321787"></a>

## UE::SemanticSearch::Private::FSemanticSearchModule::ResetProgressState

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchModule.h, строка 80 · prototype

```
void UE::SemanticSearch::Private::FSemanticSearchModule::ResetProgressState()
```

[Разбор связанной реализации](symbols-0322.md#sym-321731)

<a id="sym-321788"></a>

## UE::SemanticSearch::Private::FSemanticSearchModule::SaveIndex

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchModule.h, строка 81 · prototype

```
void UE::SemanticSearch::Private::FSemanticSearchModule::SaveIndex()
```

[Разбор связанной реализации](symbols-0322.md#sym-321749)

<a id="sym-321789"></a>

## UE::SemanticSearch::Private::FSemanticSearchModule::GetSavedIndexPath

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchModule.h, строка 83 · prototype

```
FString UE::SemanticSearch::Private::FSemanticSearchModule::GetSavedIndexPath()
```

[Разбор связанной реализации](symbols-0322.md#sym-321701)

<a id="sym-321790"></a>

## UE::SemanticSearch::Private::FSemanticSearchModule::GetPreProcessorFailedPath

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchModule.h, строка 84 · prototype

```
FString UE::SemanticSearch::Private::FSemanticSearchModule::GetPreProcessorFailedPath()
```

[Разбор связанной реализации](symbols-0322.md#sym-321702)

<a id="sym-321791"></a>

## UE::SemanticSearch::Private::FSemanticSearchModule::ClearIndexingPending

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchModule.h, строка 116 · prototype

```
void UE::SemanticSearch::Private::FSemanticSearchModule::ClearIndexingPending()
```

[Разбор связанной реализации](symbols-0322.md#sym-321735)

<a id="sym-321792"></a>

## UE::SemanticSearch::Private::GetAssetsInIndexedFolders

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchTestCommands.cpp, строка 19 · function

```
TArray<FAssetData> UE::SemanticSearch::Private::GetAssetsInIndexedFolders(IAssetRegistry & AssetRegistry)
```

AST · строки 19–47

```
21 Объявляет — const USemanticSearchSettings* Settings = USemanticSearchSettings::Get();
22 Если (!Settings || Settings->IndexedPaths.IsEmpty())
24   Вызывает UE_LOGF(LogSemanticSearch, Warning, "GetAssetsInIndexedFolders: no indexed paths configured in Semantic Search settings")
25   Возвращает {}
28 Объявляет — TArray<FAssetData> Result;
29 Объявляет — TSet<FSoftObjectPath> Seen;
30 Перебор — for (const FDirectoryPath& Dir : Settings->IndexedPaths)
32   Объявляет — TArray<FAssetData> FolderAssets;
33   Вызывает AssetRegistry.GetAssetsByPath(FName(*Dir.Path), FolderAssets, /*bRecursive=*/true)
34   Объявляет — int32 Added = 0;
35   Перебор — for (FAssetData& Asset : FolderAssets)
37     Если (!Seen.Contains(Asset.GetSoftObjectPath()))
39       Вызывает Seen.Add(Asset.GetSoftObjectPath())
40       Вызывает Result.Add(MoveTemp(Asset))
41       Операция — ++Added
44   Вызывает UE_LOGF(LogSemanticSearch, Log, "GetAssetsInIndexedFolders: '%ls' -> %d assets (%d new)", *Dir.Path, FolderAssets.Num(), Added)
46 Возвращает Result
```

<a id="sym-321793"></a>

## UE::SemanticSearch::Private::GetOrCreateProvider

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchTestCommands.cpp, строка 50 · function

```
TSharedPtr<IEmbeddingProvider> UE::SemanticSearch::Private::GetOrCreateProvider()
```

AST · строки 50–53

```
52 Возвращает ISemanticSearchModule::Get().GetEmbeddingProvider()
```

<a id="sym-321794"></a>

## UE::SemanticSearch::Private::__anonef3a379c0102

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchTestCommands.cpp, строка 60 · function

```
UE::SemanticSearch::Private::__anonef3a379c0102()
```

Лямбда AST · строки 60–87

```
59 Захват лямбды — []
61 Объявляет — FHybridSearchIndex& Searcher = FHybridSearchIndex::Get();
62 Объявляет — FSemanticSearchIndexStats Stats = Searcher.GetCachedIndexStats();
63 Если (!Stats.bIsInitialized)
65   Вызывает UE_LOGF(LogSemanticSearch, Warning, "No vector index is registered.")
66   Завершает вызов без значения
69 Объявляет — IAssetRegistry& AssetRegistry = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry")).Get();
70 Объявляет — TArray<FAssetData> Assets = GetAssetsInIndexedFolders(AssetRegistry);
72 Объявляет — TArray<int64> IDs;
73 Вызывает IDs.Reserve(Assets.Num())
74 Перебор — for (const FAssetData& Asset : Assets)
76   Вызывает IDs.Add(GetAssetIndexID(Asset))
78 Объявляет — const int32 Total = Assets.Num();
80 Вызывает Searcher.ContainsAsync(MoveTemp(IDs), [Total, Stats](TSet<int64>&& ContainedIDs) { const int32 Indexed = ContainedIDs.Num(); UE_LOGF(LogSemanticSearch, Log, "Index: %d entries | Folder assets: %d total, %d indexed, %d not indexed (%d dims)", Stats.VectorCount, Total, Indexed, Total - Indexed, Stats.Dimension); })
```

<a id="sym-321795"></a>

## UE::SemanticSearch::Private::__anonef3a379c0102::__anonef3a379c0202

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchTestCommands.cpp, строка 82 · function

```
UE::SemanticSearch::Private::__anonef3a379c0102::__anonef3a379c0202(TSet<int64>&& ContainedIDs)
```

Лямбда AST · строки 82–86

```
81 Захват лямбды — [Total, Stats]
83 Объявляет — const int32 Indexed = ContainedIDs.Num();
84 Вызывает UE_LOGF(LogSemanticSearch, Log, "Index: %d entries | Folder assets: %d total, %d indexed, %d not indexed (%d dims)", Stats.VectorCount, Total, Indexed, Total - Indexed, Stats.Dimension)
```

<a id="sym-321796"></a>

## UE::SemanticSearch::Private::__anonef3a379c0302

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchTestCommands.cpp, строка 95 · function

```
UE::SemanticSearch::Private::__anonef3a379c0302()
```

Лямбда AST · строки 95–134

```
94 Захват лямбды — []
96 Объявляет — FHybridSearchIndex& Searcher = FHybridSearchIndex::Get();
97 Если (!Searcher.GetCachedIndexStats().bIsInitialized)
99   Вызывает UE_LOGF(LogSemanticSearch, Warning, "No vector index is registered.")
100   Завершает вызов без значения
103 Объявляет — IAssetRegistry& AssetRegistry = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry")).Get();
104 Объявляет — TArray<FAssetData> Assets = GetAssetsInIndexedFolders(AssetRegistry);
105 Вызывает UE_LOGF(LogSemanticSearch, Log, "IndexAll: found %d assets in indexed folders", Assets.Num())
107 Объявляет — TArray<int64> IDs;
108 Вызывает IDs.Reserve(Assets.Num())
109 Перебор — for (const FAssetData& Asset : Assets)
111   Вызывает IDs.Add(GetAssetIndexID(Asset))
114 Вызывает Searcher.ContainsAsync(MoveTemp(IDs), [Assets = MoveTemp(Assets)](TSet<int64>&& ContainedIDs) { TArray<FAssetData> ToIndex; int32 AlreadyIndexed = 0; for (const FAssetData& Asset : Assets) { if (ContainedIDs.Contains(GetAssetIndexID(Asset))) { ++AlreadyIndexed; } else { ToIndex.Add(Asset); } } UE_LOGF(LogSemanticSearch, Log, "IndexAll: queuing %d assets for indexing, %d already indexed", ToIndex.Num(), AlreadyIndexed); ISemanticSearchModule::Get().IndexAssets(ToIndex); })
```

<a id="sym-321797"></a>

## UE::SemanticSearch::Private::__anonef3a379c0302::__anonef3a379c0402

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchTestCommands.cpp, строка 116 · function

```
UE::SemanticSearch::Private::__anonef3a379c0302::__anonef3a379c0402(TSet<int64>&& ContainedIDs)
```

Лямбда AST · строки 116–133

```
115 Захват лямбды — [Assets = MoveTemp(Assets)]
117 Объявляет — TArray<FAssetData> ToIndex;
118 Объявляет — int32 AlreadyIndexed = 0;
119 Перебор — for (const FAssetData& Asset : Assets)
121   Если (ContainedIDs.Contains(GetAssetIndexID(Asset)))
123     Операция — ++AlreadyIndexed
125   Иначе
127     Вызывает ToIndex.Add(Asset)
130 Вызывает UE_LOGF(LogSemanticSearch, Log, "IndexAll: queuing %d assets for indexing, %d already indexed", ToIndex.Num(), AlreadyIndexed)
132 Вызывает ISemanticSearchModule::Get().IndexAssets(ToIndex)
```

<a id="sym-321798"></a>

## UE::SemanticSearch::Private::__anonef3a379c0502

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchTestCommands.cpp, строка 142 · function

```
UE::SemanticSearch::Private::__anonef3a379c0502(const TArray<FString>& Args)
```

Лямбда AST · строки 142–206

```
141 Захват лямбды — []
143 Если (Args.Num() < 1)
145   Вызывает UE_LOGF(LogSemanticSearch, Warning, "Usage: SemanticSearch.TestSearch <query text> [K=10]")
146   Завершает вызов без значения
150 Объявляет — int32 K = 10;
151 Объявляет — int32 QueryArgCount = Args.Num();
152 Если (Args.Num() >= 2)
154   Объявляет — const int32 MaybeK = FCString::Atoi(*Args.Last());
155   Если (MaybeK > 0 && Args.Last() == FString::FromInt(MaybeK))
157     Записывает в K значение MaybeK
158     Записывает в QueryArgCount значение Args.Num() - 1
162 Объявляет — const FString QueryText = FString::Join(TConstArrayView<FString>(Args).Left(QueryArgCount), TEXT(" "));
163 Вызывает UE_LOGF(LogSemanticSearch, Log, "Searching for: \"%ls\" (K=%d)", *QueryText, K)
166 Объявляет — TMap<int64, FString> IDToPath;
167 Объявляет — IAssetRegistry& AssetRegistry = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry")).Get();
168 Объявляет — TArray<FAssetData> Assets = GetAssetsInIndexedFolders(AssetRegistry);
169 Перебор — for (const FAssetData& AssetData : Assets)
171   Вызывает IDToPath.Add(GetAssetIndexID(AssetData), AssetData.GetObjectPathString())
174 Объявляет — TSharedPtr<IEmbeddingProvider> Provider = GetOrCreateProvider();
175 Если (!Provider.IsValid())
177   Вызывает UE_LOGF(LogSemanticSearch, Warning, "No embedding provider registered.")
178   Завершает вызов без значения
180 Вызывает Provider->GenerateEmbeddingAsync(QueryText, [K, QueryText, IDToPath = MoveTemp(IDToPath)](const FEmbeddingResponse& Response) { if (!Response.ErrorMessage.IsEmpty()) { UE_LOGF(LogSemanticSearch, Error, "Embedding failed: %ls", *Response.ErrorMessage); return; } FHybridSearchIndex::Get().SearchAsync( FString(QueryText), TArray<float>(Response.Embedding), K, {}, TNumericLimits<float>::Max(), [IDToPath](TArray<FHybridSearchResult>&& Results) { UE_LOGF(LogSemanticSearch, Log, "Top %d results:", Results.Num()); for (int32 i = 0; i < Results.Num(); ++i) { const FString* Path = IDToPath.Find(Results[i].ID); UE_LOGF(LogSemanticSearch, Log, "  [%d] rrf=%.4f  vec_dist=%.4f  bm25=%.4f  %ls", i + 1, Results[i].RRFScore, Results[i].VectorDistance, Results[i].BM25Score, Path ? **Path : TEXT("<unknown>")); } }); }, nullptr)
```

<a id="sym-321799"></a>

## UE::SemanticSearch::Private::__anonef3a379c0502::__anonef3a379c0602

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchTestCommands.cpp, строка 182 · function

```
UE::SemanticSearch::Private::__anonef3a379c0502::__anonef3a379c0602(const FEmbeddingResponse& Response)
```

Лямбда AST · строки 182–205

```
181 Захват лямбды — [K, QueryText, IDToPath = MoveTemp(IDToPath)]
183 Если (!Response.ErrorMessage.IsEmpty())
185   Вызывает UE_LOGF(LogSemanticSearch, Error, "Embedding failed: %ls", *Response.ErrorMessage)
186   Завершает вызов без значения
189 Вызывает FHybridSearchIndex::Get().SearchAsync( FString(QueryText), TArray<float>(Response.Embedding), K, {}, TNumericLimits<float>::Max(), [IDToPath](TArray<FHybridSearchResult>&& Results) { UE_LOGF(LogSemanticSearch, Log, "Top %d results:", Results.Num()); for (int32 i = 0; i < Results.Num(); ++i) { const FString* Path = IDToPath.Find(Results[i].ID); UE_LOGF(LogSemanticSearch, Log, "  [%d] rrf=%.4f  vec_dist=%.4f  bm25=%.4f  %ls", i + 1, Results[i].RRFScore, Results[i].VectorDistance, Results[i].BM25Score, Path ? **Path : TEXT("<unknown>")); } })
```

<a id="sym-321800"></a>

## UE::SemanticSearch::Private::__anonef3a379c0502::__anonef3a379c0602::__anonef3a379c0702

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchTestCommands.cpp, строка 192 · function

```
UE::SemanticSearch::Private::__anonef3a379c0502::__anonef3a379c0602::__anonef3a379c0702(TArray<FHybridSearchResult>&& Results)
```

Лямбда AST · строки 192–204

```
191 Захват лямбды — [IDToPath]
193 Вызывает UE_LOGF(LogSemanticSearch, Log, "Top %d results:", Results.Num())
194 Цикл — for (int32 i = 0; i < Results.Num(); ++i)
196   Объявляет — const FString* Path = IDToPath.Find(Results[i].ID);
197   Вызывает UE_LOGF(LogSemanticSearch, Log, "  [%d] rrf=%.4f  vec_dist=%.4f  bm25=%.4f  %ls", i + 1, Results[i].RRFScore, Results[i].VectorDistance, Results[i].BM25Score, Path ? **Path : TEXT("<unknown>"))
```

<a id="sym-321801"></a>

## UE::SemanticSearch::Private::__anonef3a379c0802

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchTestCommands.cpp, строка 214 · function

```
UE::SemanticSearch::Private::__anonef3a379c0802(const TArray<FString>& Args)
```

Лямбда AST · строки 214–270

```
213 Захват лямбды — []
215 Если (Args.Num() < 1)
217   Вызывает UE_LOGF(LogSemanticSearch, Warning, "Usage: SemanticSearch.TestCaption <image_file_path>")
218   Завершает вызов без значения
221 Объявляет — const FString FilePath = Args[0];
222 Если (!FPaths::FileExists(FilePath))
224   Вызывает UE_LOGF(LogSemanticSearch, Error, "File not found: %ls", *FilePath)
225   Завершает вызов без значения
228 Объявляет — TArray<uint8> FileData;
229 Если (!FFileHelper::LoadFileToArray(FileData, *FilePath))
231   Вызывает UE_LOGF(LogSemanticSearch, Error, "Failed to load file: %ls", *FilePath)
232   Завершает вызов без значения
235 Объявляет — const FString Ext = FPaths::GetExtension(FilePath).ToLower();
236 Объявляет — FString MimeType = TEXT("application/octet-stream");
237 Если (Ext == TEXT("png"))
237   Записывает в MimeType значение TEXT("image/png")
238 Иначе
238   Если (Ext == TEXT("jpg") || Ext == TEXT("jpeg"))
238     Записывает в MimeType значение TEXT("image/jpeg")
239   Иначе
239     Если (Ext == TEXT("bmp"))
239       Записывает в MimeType значение TEXT("image/bmp")
241 Объявляет — FCaptionRequest Request;
242 Объявляет — FAssetMedia Media;
243 Записывает в Media.MimeType значение MimeType
244 Записывает в Media.Data значение MoveTemp(FileData)
245 Вызывает Request.AssetMedia.Add(MoveTemp(Media))
247 Вызывает UE_LOGF(LogSemanticSearch, Log, "Sending caption request (%ls, %d bytes)...", *MimeType, Request.AssetMedia[0].Data.Num())
249 Объявляет — TSharedPtr<IEmbeddingProvider> Provider = GetOrCreateProvider();
250 Если (!Provider.IsValid())
252   Вызывает UE_LOGF(LogSemanticSearch, Warning, "No embedding provider registered.")
253   Завершает вызов без значения
255 Вызывает Provider->GenerateCaptionAsync(MoveTemp(Request), [](const FCaptionResponse& Response) { if (!Response.ErrorMessage.IsEmpty()) { UE_LOGF(LogSemanticSearch, Error, "Caption failed: %ls", *Response.ErrorMessage); return; } UE_LOGF(LogSemanticSearch, Log, "Caption: %ls", *Response.Caption); if (Response.Keywords.Num() > 0) { UE_LOGF(LogSemanticSearch, Log, "Keywords: %ls", *FString::Join(Response.Keywords, TEXT(", "))); } }, nullptr)
```

<a id="sym-321802"></a>

## UE::SemanticSearch::Private::__anonef3a379c0802::__anonef3a379c0902

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchTestCommands.cpp, строка 257 · function

```
UE::SemanticSearch::Private::__anonef3a379c0802::__anonef3a379c0902(const FCaptionResponse& Response)
```

Лямбда AST · строки 257–269

```
256 Захват лямбды — []
258 Если (!Response.ErrorMessage.IsEmpty())
260   Вызывает UE_LOGF(LogSemanticSearch, Error, "Caption failed: %ls", *Response.ErrorMessage)
261   Завершает вызов без значения
264 Вызывает UE_LOGF(LogSemanticSearch, Log, "Caption: %ls", *Response.Caption)
265 Если (Response.Keywords.Num() > 0)
267   Вызывает UE_LOGF(LogSemanticSearch, Log, "Keywords: %ls", *FString::Join(Response.Keywords, TEXT(", ")))
```

<a id="sym-321803"></a>

## UE::SemanticSearch::Private::__anonef3a379c0a02

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchTestCommands.cpp, строка 278 · function

```
UE::SemanticSearch::Private::__anonef3a379c0a02(const TArray<FString>& Args)
```

Лямбда AST · строки 278–324

```
277 Захват лямбды — []
279 Объявляет — FString Text;
280 Если (Args.Num() > 0)
282   Записывает в Text значение FString::Join(Args, TEXT(" "))
284 Иначе
286   Записывает в Text значение TEXT("A red wooden chair with four legs")
289 Вызывает UE_LOGF(LogSemanticSearch, Log, "Generating embedding for: \"%ls\"", *Text)
291 Объявляет — TSharedPtr<IEmbeddingProvider> Provider = GetOrCreateProvider();
292 Если (!Provider.IsValid())
294   Вызывает UE_LOGF(LogSemanticSearch, Warning, "No embedding provider registered.")
295   Завершает вызов без значения
297 Вызывает Provider->GenerateEmbeddingAsync(Text, [](const FEmbeddingResponse& Response) { if (!Response.ErrorMessage.IsEmpty()) { UE_LOGF(LogSemanticSearch, Error, "Embedding failed: %ls", *Response.ErrorMessage); return; } UE_LOGF(LogSemanticSearch, Log, "Embedding: %d dimensions", Response.Embedding.Num()); if (!Response.ModelVersion.IsEmpty()) { UE_LOGF(LogSemanticSearch, Log, "Model: %ls", *Response.ModelVersion); } if (Response.Embedding.Num() > 0) { const int32 Preview = FMath::Min(Response.Embedding.Num(), 5); FString Vals; for (int32 i = 0; i < Preview; ++i) { if (i > 0) Vals += TEXT(", "); Vals += FString::Printf(TEXT("%.6f"), Response.Embedding[i]); } UE_LOGF(LogSemanticSearch, Log, "First %d values: [%ls, ...]", Preview, *Vals); } }, nullptr)
```

<a id="sym-321804"></a>

## UE::SemanticSearch::Private::__anonef3a379c0a02::__anonef3a379c0b02

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchTestCommands.cpp, строка 299 · function

```
UE::SemanticSearch::Private::__anonef3a379c0a02::__anonef3a379c0b02(const FEmbeddingResponse& Response)
```

Лямбда AST · строки 299–323

```
298 Захват лямбды — []
300 Если (!Response.ErrorMessage.IsEmpty())
302   Вызывает UE_LOGF(LogSemanticSearch, Error, "Embedding failed: %ls", *Response.ErrorMessage)
303   Завершает вызов без значения
306 Вызывает UE_LOGF(LogSemanticSearch, Log, "Embedding: %d dimensions", Response.Embedding.Num())
307 Если (!Response.ModelVersion.IsEmpty())
309   Вызывает UE_LOGF(LogSemanticSearch, Log, "Model: %ls", *Response.ModelVersion)
312 Если (Response.Embedding.Num() > 0)
314   Объявляет — const int32 Preview = FMath::Min(Response.Embedding.Num(), 5);
315   Объявляет — FString Vals;
316   Цикл — for (int32 i = 0; i < Preview; ++i)
318     Если (i > 0)
318       Обновляет Vals операцией += с TEXT(", ")
319     Обновляет Vals операцией += с FString::Printf(TEXT("%.6f"), Response.Embedding[i])
321   Вызывает UE_LOGF(LogSemanticSearch, Log, "First %d values: [%ls, ...]", Preview, *Vals)
```

<a id="sym-321805"></a>

## UE::SemanticSearch::Private::__anonef3a379c0c02

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchTestCommands.cpp, строка 332 · function

```
UE::SemanticSearch::Private::__anonef3a379c0c02(const TArray<FString>& Args)
```

Лямбда AST · строки 332–366

```
331 Захват лямбды — []
333 Если (Args.Num() != 1)
335   Вызывает UE_LOGF(LogSemanticSearch, Warning, "Usage: SemanticSearch.ShowAssetCaption <asset object path>")
336   Завершает вызов без значения
339 Объявляет — IAssetRegistry& AssetRegistry = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry")).Get();
340 Объявляет — const FAssetData AssetData = AssetRegistry.GetAssetByObjectPath(FSoftObjectPath(Args[0]));
341 Если (!AssetData.IsValid())
343   Вызывает UE_LOGF(LogSemanticSearch, Warning, "Asset not found: %ls", *Args[0])
344   Завершает вызов без значения
347 Объявляет — const bool bDispatched = FAssetProcessorManager::Get().GetIndexingData(AssetData, [AssetPath = Args[0]](FAssetIndexingResult&& Result, FString&& Error, EAssetIndexFailureReason Reason) mutable { if (!Error.IsEmpty()) { UE_LOGF(LogSemanticSearch, Warning, "No indexed caption for %ls (%ls)", *AssetPath, *Error); return; } UE_LOGF(LogSemanticSearch, Log, "Caption: %ls", Result.Caption.IsEmpty() ? TEXT("<empty>") : *Result.Caption); if (Result.Keywords.Num() > 0) { UE_LOGF(LogSemanticSearch, Log, "Keywords: %ls", *FString::Join(Result.Keywords, TEXT(", "))); } }, /*bBuildOnMiss=*/false);
362 Если (!bDispatched)
364   Вызывает UE_LOGF(LogSemanticSearch, Warning, "No processor for asset type '%ls'", *AssetData.AssetClassPath.ToString())
```

<a id="sym-321806"></a>

## UE::SemanticSearch::Private::__anonef3a379c0c02::__anonef3a379c0d02

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/SemanticSearchTestCommands.cpp, строка 349 · function

```
UE::SemanticSearch::Private::__anonef3a379c0c02::__anonef3a379c0d02(FAssetIndexingResult&& Result, FString&& Error, EAssetIndexFailureReason Reason)
```

Лямбда AST · строки 349–360

```
348 Захват лямбды — [AssetPath = Args[0]]
350 Если (!Error.IsEmpty())
352   Вызывает UE_LOGF(LogSemanticSearch, Warning, "No indexed caption for %ls (%ls)", *AssetPath, *Error)
353   Завершает вызов без значения
355 Вызывает UE_LOGF(LogSemanticSearch, Log, "Caption: %ls", Result.Caption.IsEmpty() ? TEXT("<empty>") : *Result.Caption)
356 Если (Result.Keywords.Num() > 0)
358   Вызывает UE_LOGF(LogSemanticSearch, Log, "Keywords: %ls", *FString::Join(Result.Keywords, TEXT(", ")))
```

<a id="sym-321807"></a>

## UE::SemanticSearch::Varint::Write

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/TextIndex/BM25Index.cpp, строка 29 · function

```
void UE::SemanticSearch::Varint::Write(TArray<uint8> & Buffer,uint64 Value)
```

AST · строки 29–37

```
31 Цикл с условием — while (Value >= 0x80)
33   Вызывает Buffer.Add(static_cast<uint8>(Value & 0x7F) | 0x80)
34   Обновляет Value операцией >>= с 7
36 Вызывает Buffer.Add(static_cast<uint8>(Value))
```

<a id="sym-321808"></a>

## UE::SemanticSearch::Varint::WritePtr

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/TextIndex/BM25Index.cpp, строка 43 · function

```
uint8 * UE::SemanticSearch::Varint::WritePtr(uint8 * Cursor,uint64 Value)
```

AST · строки 43–52

```
45 Цикл с условием — while (Value >= 0x80)
47   Записывает в *Cursor++ значение static_cast<uint8>(Value & 0x7F) | 0x80
48   Обновляет Value операцией >>= с 7
50 Записывает в *Cursor++ значение static_cast<uint8>(Value)
51 Возвращает Cursor
```

<a id="sym-321809"></a>

## UE::SemanticSearch::Varint::Read

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/TextIndex/BM25Index.cpp, строка 54 · function

```
uint64 UE::SemanticSearch::Varint::Read(const uint8 * & Cursor,const uint8 * End)
```

AST · строки 54–69

```
56 Объявляет — uint64 Result = 0;
57 Объявляет — uint32 Shift = 0;
58 Цикл с условием — while (Cursor < End)
60   Объявляет — uint8 Byte = *Cursor++;
61   Обновляет Result операцией |= с static_cast<uint64>(Byte & 0x7F) << Shift
62   Если ((Byte & 0x80) == 0)
64     Возвращает Result
66   Обновляет Shift операцией += с 7
68 Возвращает Result
```

<a id="sym-321810"></a>

## UE::SemanticSearch::PostingCodec::SortBucketByDocID

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/TextIndex/BM25Index.cpp, строка 92 · function

```
void UE::SemanticSearch::PostingCodec::SortBucketByDocID(FPostingEntry * Data,int32 NumEntries,FPostingEntry * Scratch)
```

AST · строки 92–139

```
96 Объявляет — constexpr int32 RadixThreshold = 128;
98 Если (NumEntries < RadixThreshold)
100   Вызывает Algo::Sort(MakeArrayView(Data, NumEntries), [](const FPostingEntry& Lhs, const FPostingEntry& Rhs) { return Lhs.DocID < Rhs.DocID; })
105   Завершает вызов без значения
108 Объявляет — FPostingEntry* Source = Data;
109 Объявляет — FPostingEntry* Dest = Scratch;
111 Цикл — for (int32 Pass = 0; Pass < 8; ++Pass)
113   Объявляет — const int32 Shift = Pass * 8;
115   Объявляет — uint32 PassCounts[256] = {};
116   Цикл — for (int32 EntryIndex = 0; EntryIndex < NumEntries; ++EntryIndex)
118     Объявляет — const uint32 Digit = static_cast<uint32>((static_cast<uint64>(Source[EntryIndex].DocID) >> Shift) & 0xFFu);
119     Операция — ++PassCounts[Digit]
122   Объявляет — uint32 Sum = 0;
123   Цикл — for (int32 DigitIndex = 0; DigitIndex < 256; ++DigitIndex)
125     Объявляет — const uint32 DigitCount = PassCounts[DigitIndex];
126     Записывает в PassCounts[DigitIndex] значение Sum
127     Обновляет Sum операцией += с DigitCount
130   Цикл — for (int32 EntryIndex = 0; EntryIndex < NumEntries; ++EntryIndex)
132     Объявляет — const uint32 Digit = static_cast<uint32>((static_cast<uint64>(Source[EntryIndex].DocID) >> Shift) & 0xFFu);
133     Записывает в Dest[PassCounts[Digit]++] значение Source[EntryIndex]
136   Вызывает Swap(Source, Dest)
```

<a id="sym-321811"></a>

## UE::SemanticSearch::PostingCodec::SortBucketByDocID::__anon15aade9a0102

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/TextIndex/BM25Index.cpp, строка 102 · function

```
UE::SemanticSearch::PostingCodec::SortBucketByDocID::__anon15aade9a0102(const FPostingEntry& Lhs, const FPostingEntry& Rhs)
```

Лямбда AST · строки 102–104

```
101 Захват лямбды — []
103 Возвращает Lhs.DocID < Rhs.DocID
```

<a id="sym-321812"></a>

## UE::SemanticSearch::PostingCodec::Encode

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/TextIndex/BM25Index.cpp, строка 141 · function

```
void UE::SemanticSearch::PostingCodec::Encode(TArray<uint8> & Buffer,TConstArrayView<FPostingEntry> Entries,TArray<FPostingEntry> & SortScratch,TArray<FPostingEntry> & RadixScratch)
```

AST · строки 141–228

```
146 Объявляет — const int32 NumEntries = Entries.Num();
147 Если (NumEntries == 0)
149   Завершает вызов без значения
153 Объявляет — const int64 Required = static_cast<int64>(Buffer.Num()) + static_cast<int64>(NumEntries) * 10 + 256 * 11;
156 Если (Buffer.Max() < Required)
158   Вызывает Buffer.Reserve(FMath::Max<int64>(Buffer.Max() * 2, Required))
162 Объявляет — uint32 Counts[256] = {};
163 Цикл — for (int32 EntryIndex = 0; EntryIndex < NumEntries; ++EntryIndex)
165   Операция — ++Counts[Entries[EntryIndex].TermFreq]
169 Объявляет — uint32 Offsets[256];
171 Объявляет — uint32 Sum = 0;
172 Цикл — for (int32 TFValue = 0; TFValue < 256; ++TFValue)
174   Записывает в Offsets[TFValue] значение Sum
175   Обновляет Sum операцией += с Counts[TFValue]
180 Вызывает SortScratch.SetNumUninitialized(NumEntries, EAllowShrinking::No)
181 Вызывает RadixScratch.SetNumUninitialized(NumEntries, EAllowShrinking::No)
182 Объявляет — uint32 PartitionCursor[256];
183 Вызывает FMemory::Memcpy(PartitionCursor, Offsets, sizeof(PartitionCursor))
184 Цикл — for (int32 EntryIndex = 0; EntryIndex < NumEntries; ++EntryIndex)
186   Объявляет — const FPostingEntry& Entry = Entries[EntryIndex];
187   Записывает в SortScratch[PartitionCursor[Entry.TermFreq]++] значение Entry
190 Объявляет — FPostingEntry* const RadixScratchBase = RadixScratch.GetData();
193 Цикл — for (int32 TFValue = 0; TFValue < 256; ++TFValue)
195   Объявляет — const uint32 GroupCount = Counts[TFValue];
196   Если (GroupCount == 0)
198     Переходит к следующей итерации — continue;
201   Объявляет — FPostingEntry* GroupBegin = SortScratch.GetData() + Offsets[TFValue];
202   Вызывает SortBucketByDocID(GroupBegin, static_cast<int32>(GroupCount), RadixScratchBase + Offsets[TFValue])
208   Объявляет — const int32 WorstCaseBytes = 11 + 10 * static_cast<int32>(GroupCount);
209   Объявляет — const int32 WriteStart = Buffer.AddUninitialized(WorstCaseBytes);
210   Объявляет — uint8* const BufferBegin = Buffer.GetData();
211   Объявляет — uint8* WriteCursor = BufferBegin + WriteStart;
213   Записывает в *WriteCursor++ значение static_cast<uint8>(TFValue)
214   Записывает в WriteCursor значение Varint::WritePtr(WriteCursor, static_cast<uint64>(GroupCount))
216   Объявляет — int64 PrevDocID = 0;
217   Цикл — for (uint32 EntryIndex = 0; EntryIndex < GroupCount; ++EntryIndex)
219     Объявляет — const int64 Delta = GroupBegin[EntryIndex].DocID - PrevDocID;
220     Вызывает check(Delta >= 0)
221     Записывает в WriteCursor значение Varint::WritePtr(WriteCursor, static_cast<uint64>(Delta))
222     Записывает в PrevDocID значение GroupBegin[EntryIndex].DocID
225   Объявляет — const int32 ActualBytes = static_cast<int32>(WriteCursor - (BufferBegin + WriteStart));
226   Вызывает Buffer.SetNum(WriteStart + ActualBytes, EAllowShrinking::No)
```

<a id="sym-321813"></a>

## UE::SemanticSearch::PostingCodec::DecodeAndApply

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/TextIndex/BM25Index.cpp, строка 240 · function

```
void UE::SemanticSearch::PostingCodec::DecodeAndApply(const uint8 * Data,uint32 Length,FuncType && Apply)
```

AST · строки 240–262

```
242 Объявляет — const uint8* Cursor = Data;
243 Объявляет — const uint8* End = Data + Length;
245 Цикл с условием — while (Cursor < End)
247   Объявляет — const uint8 TF = *Cursor++;
248   Объявляет — const uint64 GroupCount = Varint::Read(Cursor, End);
250   Объявляет — int64 PrevDocID = 0;
251   Цикл — for (uint64 EntryIndex = 0; EntryIndex < GroupCount && Cursor < End; ++EntryIndex)
253     Объявляет — const int64 Delta = static_cast<int64>(Varint::Read(Cursor, End));
254     Обновляет PrevDocID операцией += с Delta
256     Объявляет — FPostingEntry Entry;
257     Записывает в Entry.DocID значение PrevDocID
258     Записывает в Entry.TermFreq значение TF
259     Вызывает Apply(Entry)
```

<a id="sym-321814"></a>

## UE::SemanticSearch::PostingCodec::CountEntries

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/TextIndex/BM25Index.cpp, строка 273 · function

```
uint32 UE::SemanticSearch::PostingCodec::CountEntries(const uint8 * Data,uint32 Length)
```

AST · строки 273–304

```
275 Объявляет — const uint8* Cursor = Data;
276 Объявляет — const uint8* End = Data + Length;
277 Объявляет — uint32 Total = 0;
279 Цикл с условием — while (Cursor < End)
281   Операция — ++Cursor
282   Если (Cursor >= End)
284     Выходит из ближайшего цикла или switch — break;
286   Объявляет — const uint64 GroupCount = Varint::Read(Cursor, End);
287   Обновляет Total операцией += с static_cast<uint32>(GroupCount)
291   Цикл — for (uint64 i = 0; i < GroupCount && Cursor < End; ++i)
293     Цикл с условием — while (Cursor < End && (*Cursor & 0x80))
295       Операция — ++Cursor
297     Если (Cursor < End)
299       Операция — ++Cursor
303 Возвращает Total
```

<a id="sym-321815"></a>

## UE::SemanticSearch::PostingCodec::Decode

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/TextIndex/BM25Index.cpp, строка 306 · function

```
void UE::SemanticSearch::PostingCodec::Decode(const uint8 * Data,uint32 Length,TArray<FPostingEntry> & OutEntries)
```

AST · строки 306–312

```
308 Вызывает DecodeAndApply(Data, Length, [&OutEntries](const FPostingEntry& Entry) { OutEntries.Add(Entry); })
```

<a id="sym-321816"></a>

## UE::SemanticSearch::PostingCodec::Decode::__anon15aade9a0202

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/TextIndex/BM25Index.cpp, строка 309 · function

```
UE::SemanticSearch::PostingCodec::Decode::__anon15aade9a0202(const FPostingEntry& Entry)
```

Лямбда AST · строки 309–311

```
308 Захват лямбды — [&OutEntries]
310 Вызывает OutEntries.Add(Entry)
```

<a id="sym-321817"></a>

## UE::SemanticSearch::FMergedPostingSet::FMergedPostingSet

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/TextIndex/BM25Index.cpp, строка 325 · prototype

```
UE::SemanticSearch::FMergedPostingSet::FMergedPostingSet()
```

Явное объявление · строки 325–325

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-321818"></a>

## UE::SemanticSearch::FMergedPostingSet::Reserve

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/TextIndex/BM25Index.cpp, строка 334 · function

```
void UE::SemanticSearch::FMergedPostingSet::Reserve(int32 Capacity)
```

AST · строки 334–342

```
336 Вызывает Entries.Reserve(Capacity)
337 Если (Capacity > 0)
339   Объявляет — const uint32 HashSize = FMath::Max(32u, FMath::RoundUpToPowerOfTwo(static_cast<uint32>(Capacity)));
340   Вызывает HashTable.Clear(HashSize, static_cast<uint32>(Capacity))
```

<a id="sym-321819"></a>

## UE::SemanticSearch::FMergedPostingSet::Num

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/TextIndex/BM25Index.cpp, строка 345 · function

```
int32 UE::SemanticSearch::FMergedPostingSet::Num() const
```

Возвращает результат Entries.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 345–345

```
345 Возвращает Entries.Num()
```

<a id="sym-321820"></a>

## UE::SemanticSearch::FMergedPostingSet::Add

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/TextIndex/BM25Index.cpp, строка 354 · function

```
void UE::SemanticSearch::FMergedPostingSet::Add(const FPostingEntry & Entry)
```

AST · строки 354–359

```
356 Объявляет — const uint32 Index = static_cast<uint32>(Entries.Num());
357 Вызывает Entries.Add(Entry)
358 Вызывает HashTable.Add(::GetTypeHash(Entry.DocID), Index)
```

<a id="sym-321821"></a>

## UE::SemanticSearch::FMergedPostingSet::Find

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/TextIndex/BM25Index.cpp, строка 368 · function

```
const FPostingEntry * UE::SemanticSearch::FMergedPostingSet::Find(int64 DocID) const
```

AST · строки 368–379

```
370 Объявляет — const uint32 Key = ::GetTypeHash(DocID);
371 Цикл — for (uint32 i = HashTable.First(Key); HashTable.IsValid(i); i = HashTable.Next(i))
373   Если (Entries[i].DocID == DocID)
375     Возвращает &Entries[i]
378 Возвращает nullptr
```

<a id="sym-321822"></a>

## UE::SemanticSearch::FMergedPostingSet::Contains

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/TextIndex/BM25Index.cpp, строка 385 · function

```
bool UE::SemanticSearch::FMergedPostingSet::Contains(int64 DocID) const
```

AST · строки 385–388

```
387 Возвращает Find(DocID) != nullptr
```

<a id="sym-321823"></a>

## UE::SemanticSearch::FMergedPostingSet::begin

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/TextIndex/BM25Index.cpp, строка 390 · function

```
const FPostingEntry * UE::SemanticSearch::FMergedPostingSet::begin() const
```

Возвращает результат Entries.GetData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 390–393

```
392 Возвращает Entries.GetData()
```

<a id="sym-321824"></a>

## UE::SemanticSearch::FMergedPostingSet::end

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/TextIndex/BM25Index.cpp, строка 394 · function

```
const FPostingEntry * UE::SemanticSearch::FMergedPostingSet::end() const
```

AST · строки 394–397

```
396 Возвращает Entries.GetData() + Entries.Num()
```

<a id="sym-321825"></a>

## UE::SemanticSearch::Tokenizer::HashToken

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/TextIndex/BM25Index.cpp, строка 411 · function

```
uint32 UE::SemanticSearch::Tokenizer::HashToken(FStringView Token)
```

AST · строки 411–414

```
413 Возвращает FCrc::StrCrc32(Token.GetData(), Token.Len())
```

<a id="sym-321826"></a>

## UE::SemanticSearch::Tokenizer::GetStopWordHashes

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/TextIndex/BM25Index.cpp, строка 416 · function

```
const TSet<uint32> & UE::SemanticSearch::Tokenizer::GetStopWordHashes()
```

Границы Ctags · строки 416–437

```
418 Объявляет — static TSet<uint32> Hashes;
419 Если (Hashes.Num() == 0)
421   Объявляет — static const TCHAR* StopWords[] = { TEXT("the"), TEXT("is"), TEXT("in"), TEXT("on"), TEXT("at"), TEXT("to"), TEXT("a"), TEXT("an"), TEXT("and"), TEXT("or"), TEXT("of"), TEXT("for"), TEXT("with"), TEXT("this"), TEXT("that"), TEXT("by"), TEXT("be"), TEXT("was"), TEXT("were"), TEXT("it"), TEXT("as"), TEXT("from"), TEXT("but"), TEXT("if"), TEXT("then"), TEXT("out"), TEXT("so"), TEXT("such"), TEXT("when"), TEXT("which"), TEXT("while"), TEXT("are"), TEXT("has"), TEXT("have"), TEXT("had"), TEXT("not"), TEXT("no"), TEXT("can"), TEXT("will"), TEXT("do"), };
431   Перебор — for (const TCHAR* Word : StopWords)
433     Вызывает Hashes.Add(HashToken(FStringView(Word)))
436 Возвращает Hashes
```

<a id="sym-321827"></a>

## UE::SemanticSearch::Tokenizer::SplitCamelCase

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/TextIndex/BM25Index.cpp, строка 440 · function

```
void UE::SemanticSearch::Tokenizer::SplitCamelCase(FStringView Part,TArray<uint32> & OutHashes,const TSet<uint32> & StopHashes)
```

AST · строки 440–505

```
442 Объявляет — const int32 Len = Part.Len();
443 Если (Len == 0)
445   Завершает вызов без значения
448 Объявляет — const TCHAR* Data = Part.GetData();
449 Объявляет — int32 Start = 0;
451 Объявляет — auto EmitToken = [Data, &OutHashes, &StopHashes](int32 TokenStart, int32 TokenEnd) { if (TokenEnd <= TokenStart) { return; } // Build lowercase token and hash it FString Lower; Lower.Reserve(TokenEnd - TokenStart); for (int32 j = TokenStart; j < TokenEnd; ++j) { Lower.AppendChar(FChar::ToLower(Data[j])); } uint32 Hash = HashToken(Lower); if (!StopHashes.Contains(Hash)) { OutHashes.Add(Hash); } };
471 Цикл — for (int32 i = 1; i <= Len; ++i)
473   Объявляет — bool bSplit = (i == Len);
475   Если (!bSplit)
477     Объявляет — const TCHAR Prev = Data[i - 1];
478     Объявляет — const TCHAR Curr = Data[i];
481     Если (FChar::IsUpper(Prev) && FChar::IsLower(Curr) && (i - Start) > 1)
483       Вызывает EmitToken(Start, i - 1)
484       Записывает в Start значение i - 1
485       Переходит к следующей итерации — continue;
488     Если (FChar::IsLower(Prev) && FChar::IsUpper(Curr))
490       Записывает в bSplit значение true
493     Если (FChar::IsDigit(Prev) != FChar::IsDigit(Curr))
495       Записывает в bSplit значение true
499   Если (bSplit && i > Start)
501     Вызывает EmitToken(Start, i)
502     Записывает в Start значение i
```

<a id="sym-321828"></a>

## UE::SemanticSearch::Tokenizer::SplitCamelCase::__anon15aade9a0302

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/TextIndex/BM25Index.cpp, строка 452 · function

```
UE::SemanticSearch::Tokenizer::SplitCamelCase::__anon15aade9a0302(int32 TokenStart, int32 TokenEnd)
```

Лямбда AST · строки 452–469

```
451 Захват лямбды — [Data, &OutHashes, &StopHashes]
453 Если (TokenEnd <= TokenStart)
455   Завершает вызов без значения
458 Объявляет — FString Lower;
459 Вызывает Lower.Reserve(TokenEnd - TokenStart)
460 Цикл — for (int32 j = TokenStart; j < TokenEnd; ++j)
462   Вызывает Lower.AppendChar(FChar::ToLower(Data[j]))
464 Объявляет — uint32 Hash = HashToken(Lower);
465 Если (!StopHashes.Contains(Hash))
467   Вызывает OutHashes.Add(Hash)
```

<a id="sym-321829"></a>

## UE::SemanticSearch::Tokenizer::Tokenize

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/TextIndex/BM25Index.cpp, строка 507 · function

```
TArray<uint32> UE::SemanticSearch::Tokenizer::Tokenize(FStringView Text)
```

AST · строки 507–537

```
509 Объявляет — TArray<uint32> TokenHashes;
510 Объявляет — const TSet<uint32>& StopHashes = GetStopWordHashes();
512 Объявляет — const int32 Len = Text.Len();
513 Объявляет — const TCHAR* Data = Text.GetData();
514 Объявляет — int32 Start = -1;
517 Цикл — for (int32 i = 0; i <= Len; ++i)
519   Объявляет — bool bIsWordChar = (i < Len) && FChar::IsAlnum(Data[i]);
521   Если (bIsWordChar)
523     Если (Start < 0)
525       Записывает в Start значение i
528   Иначе
528     Если (Start >= 0)
531       Вызывает SplitCamelCase(FStringView(Data + Start, i - Start), TokenHashes, StopHashes)
532       Записывает в Start значение -1
536 Возвращает TokenHashes
```

<a id="sym-321830"></a>

## UE::SemanticSearch::FBM25Index::DecodePostingList

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/TextIndex/BM25Index.cpp, строка 545 · function

```
void UE::SemanticSearch::FBM25Index::DecodePostingList(const uint8 * Data,uint32 Length,TArray<FPostingEntry> & OutEntries)
```

Передаёт управление PostingCodec::Decode с аргументами Data, Length, OutEntries. Сам вызов записан как отдельная инструкция.

AST · строки 545–548

```
547 Вызывает PostingCodec::Decode(Data, Length, OutEntries)
```

<a id="sym-321831"></a>

## UE::SemanticSearch::FBM25Index::GetMergedPostingList

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/TextIndex/BM25Index.cpp, строка 550 · function

```
void UE::SemanticSearch::FBM25Index::GetMergedPostingList(uint32 TokenHash,FMergedPostingSet & OutEntries) const
```

AST · строки 550–592

```
555 Объявляет — const TArray<FPostingEntry>* Staging = StagingPostings.Find(TokenHash);
556 Объявляет — const FPostingListRef* Ref = PostingIndex.Find(TokenHash);
558 Объявляет — const int32 StagingNum = Staging ? Staging->Num() : 0;
559 Объявляет — const uint32 CompactedCount = Ref ? PostingCodec::CountEntries(PostingData.GetData() + Ref->Offset, Ref->Length) : 0;
563 Вызывает OutEntries.Reserve(StagingNum + static_cast<int32>(CompactedCount))
565 Если (Staging)
567   Перебор — for (const FPostingEntry& E : *Staging)
569     Вызывает OutEntries.Add(E)
575 Если (Ref)
577   Объявляет — const bool bHasStaging = StagingNum > 0;
578   Вызывает PostingCodec::DecodeAndApply(PostingData.GetData() + Ref->Offset, Ref->Length, [this, bHasStaging, &OutEntries](const FPostingEntry& E) { if (RemovedIDs.Contains(E.DocID)) { return; } if (bHasStaging && OutEntries.Contains(E.DocID)) { return; } OutEntries.Add(E); })
```

<a id="sym-321832"></a>

## UE::SemanticSearch::FBM25Index::GetMergedPostingList::__anon15aade9a0402

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/TextIndex/BM25Index.cpp, строка 580 · function

```
UE::SemanticSearch::FBM25Index::GetMergedPostingList::__anon15aade9a0402(const FPostingEntry& E)
```

Лямбда AST · строки 580–590

```
579 Захват лямбды — [this, bHasStaging, &OutEntries]
581 Если (RemovedIDs.Contains(E.DocID))
583   Завершает вызов без значения
585 Если (bHasStaging && OutEntries.Contains(E.DocID))
587   Завершает вызов без значения
589 Вызывает OutEntries.Add(E)
```

<a id="sym-321833"></a>

## UE::SemanticSearch::FBM25Index::Add

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/TextIndex/BM25Index.cpp, строка 594 · function

```
void UE::SemanticSearch::FBM25Index::Add(int64 ID,FStringView AssetPath,FStringView Caption,TConstArrayView<FString> Keywords)
```

AST · строки 594–652

```
597 Объявляет — TArray<uint32> AllTokens;
598 Вызывает AllTokens.Append(Tokenizer::Tokenize(AssetPath))
599 Вызывает AllTokens.Append(Tokenizer::Tokenize(Caption))
600 Перебор — for (const FString& Keyword : Keywords)
602   Вызывает AllTokens.Append(Tokenizer::Tokenize(Keyword))
605 Если (AllTokens.Num() == 0)
607   Завершает вызов без значения
611 Объявляет — TMap<uint32, uint8> TermFreqs;
612 Перебор — for (uint32 Hash : AllTokens)
614   Объявляет — uint8& Freq = TermFreqs.FindOrAdd(Hash, 0);
615   Если (Freq < 255)
617     Операция — Freq++
622 Если (DocLengths.Contains(ID))
624   Если (uint16* OldLen = DocLengths.Find(ID))
626     Обновляет TotalTokenCount операцией -= с *OldLen
628   Вызывает DocLengths.Remove(ID)
631   Вызывает RemovedIDs.Add(ID)
634   Перебор — for (auto& [Hash, Entries] : StagingPostings)
636     Вызывает Entries.RemoveAll([ID](const FPostingEntry& E) { return E.DocID == ID; })
641 Перебор — for (const auto& Pair : TermFreqs)
643   Объявляет — FPostingEntry Entry;
644   Записывает в Entry.DocID значение ID
645   Записывает в Entry.TermFreq значение Pair.Value
646   Вызывает StagingPostings.FindOrAdd(Pair.Key).Add(Entry)
649 Объявляет — const uint16 DocLen = static_cast<uint16>(FMath::Min(AllTokens.Num(), (int32)MAX_uint16));
650 Вызывает DocLengths.Add(ID, DocLen)
651 Обновляет TotalTokenCount операцией += с DocLen
```

<a id="sym-321834"></a>

## UE::SemanticSearch::FBM25Index::Add::__anon15aade9a0502

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/TextIndex/BM25Index.cpp, строка 636 · function

```
UE::SemanticSearch::FBM25Index::Add::__anon15aade9a0502(const FPostingEntry& E)
```

Лямбда AST · строки 636–636

```
636 Захват лямбды — [ID]
636 Возвращает E.DocID == ID
```

<a id="sym-321835"></a>

## UE::SemanticSearch::FBM25Index::Remove

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/TextIndex/BM25Index.cpp, строка 654 · function

```
void UE::SemanticSearch::FBM25Index::Remove(int64 ID)
```

AST · строки 654–675

```
656 Если (!DocLengths.Contains(ID))
658   Завершает вызов без значения
661 Если (uint16* Len = DocLengths.Find(ID))
663   Обновляет TotalTokenCount операцией -= с *Len
665 Вызывает DocLengths.Remove(ID)
668 Вызывает RemovedIDs.Add(ID)
671 Перебор — for (auto& [Hash, Entries] : StagingPostings)
673   Вызывает Entries.RemoveAll([ID](const FPostingEntry& E) { return E.DocID == ID; })
```

<a id="sym-321836"></a>

## UE::SemanticSearch::FBM25Index::Remove::__anon15aade9a0602

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/TextIndex/BM25Index.cpp, строка 673 · function

```
UE::SemanticSearch::FBM25Index::Remove::__anon15aade9a0602(const FPostingEntry& E)
```

Лямбда AST · строки 673–673

```
673 Захват лямбды — [ID]
673 Возвращает E.DocID == ID
```

<a id="sym-321837"></a>

## UE::SemanticSearch::FBM25Index::Remove

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/TextIndex/BM25Index.cpp, строка 677 · function

```
void UE::SemanticSearch::FBM25Index::Remove(TConstArrayView<int64> IDs)
```

AST · строки 677–683

```
679 Перебор — for (int64 ID : IDs)
681   Вызывает Remove(ID)
```

<a id="sym-321838"></a>

## UE::SemanticSearch::FBM25Index::Add

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/TextIndex/BM25Index.cpp, строка 685 · function

```
void UE::SemanticSearch::FBM25Index::Add(TConstArrayView<int64> IDs,TConstArrayView<FString> Paths,TConstArrayView<FString> Captions,const TArray<TArray<FString>> & AllKeywords)
```

AST · строки 685–785

```
688 Вызывает check(IDs.Num() == Paths.Num() && IDs.Num() == Captions.Num() && IDs.Num() == AllKeywords.Num())
690 Если (IDs.Num() == 0)
692   Завершает вызов без значения
696 Операция — struct FDocData { TMap<uint32, uint8> TermFreqs; uint16 DocLen = 0; }
701 Объявляет — TArray<FDocData> AllDocs;
702 Вызывает AllDocs.SetNum(IDs.Num())
704 Цикл — for (int32 i = 0; i < IDs.Num(); ++i)
706   Объявляет — TArray<uint32> AllTokens;
707   Вызывает AllTokens.Append(Tokenizer::Tokenize(Paths[i]))
708   Вызывает AllTokens.Append(Tokenizer::Tokenize(Captions[i]))
709   Перебор — for (const FString& Kw : AllKeywords[i])
711     Вызывает AllTokens.Append(Tokenizer::Tokenize(Kw))
714   Если (AllTokens.Num() == 0)
716     Переходит к следующей итерации — continue;
720   Перебор — for (uint32 Hash : AllTokens)
722     Объявляет — uint8& Freq = AllDocs[i].TermFreqs.FindOrAdd(Hash, 0);
723     Если (Freq < 255)
725       Операция — Freq++
729   Записывает в AllDocs[i].DocLen значение static_cast<uint16>(FMath::Min(AllTokens.Num(), (int32)MAX_uint16))
733 Объявляет — TSet<int64> ReAddedIDs;
734 Перебор — for (int64 ID : IDs)
736   Если (DocLengths.Contains(ID))
738     Если (uint16* OldLen = DocLengths.Find(ID))
740       Обновляет TotalTokenCount операцией -= с *OldLen
742     Вызывает DocLengths.Remove(ID)
743     Вызывает RemovedIDs.Add(ID)
744     Вызывает ReAddedIDs.Add(ID)
749 Если (ReAddedIDs.Num() > 0)
751   Перебор — for (auto& [Hash, Entries] : StagingPostings)
753     Вызывает Entries.RemoveAll([&ReAddedIDs](const FPostingEntry& E) { return ReAddedIDs.Contains(E.DocID); })
758 Объявляет — TMap<uint32, TArray<FPostingEntry>> BatchPostings;
759 Цикл — for (int32 i = 0; i < IDs.Num(); ++i)
761   Перебор — for (const auto& [Hash, Freq] : AllDocs[i].TermFreqs)
763     Объявляет — FPostingEntry Entry;
764     Записывает в Entry.DocID значение IDs[i]
765     Записывает в Entry.TermFreq значение Freq
766     Вызывает BatchPostings.FindOrAdd(Hash).Add(Entry)
771 Перебор — for (auto& [Hash, Entries] : BatchPostings)
773   Вызывает StagingPostings.FindOrAdd(Hash).Append(MoveTemp(Entries))
777 Цикл — for (int32 i = 0; i < IDs.Num(); ++i)
779   Если (AllDocs[i].DocLen > 0 || AllDocs[i].TermFreqs.Num() > 0)
781     Вызывает DocLengths.Add(IDs[i], AllDocs[i].DocLen)
782     Обновляет TotalTokenCount операцией += с AllDocs[i].DocLen
```

<a id="sym-321839"></a>

## UE::SemanticSearch::FBM25Index::Add::__anon15aade9a0702

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/TextIndex/BM25Index.cpp, строка 753 · function

```
UE::SemanticSearch::FBM25Index::Add::__anon15aade9a0702(const FPostingEntry& E)
```

Лямбда AST · строки 753–753

```
753 Захват лямбды — [&ReAddedIDs]
753 Возвращает ReAddedIDs.Contains(E.DocID)
```

<a id="sym-321840"></a>

## UE::SemanticSearch::FBM25Index::Search

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/TextIndex/BM25Index.cpp, строка 787 · function

```
void UE::SemanticSearch::FBM25Index::Search(FStringView Query,int32 K,const TSharedRef<const TArray<int64>> & IDFilter,TArray<uint32> & Scratch,FGraphEventRef IndexReadCompleteEvent,int32 MinShouldMatchPercent,TFunction<void (TArray<FBM25Result> &&)> Continuation) const
```

AST · строки 787–1060

```
796 Объявляет — TArray<uint32> QueryTokenHashes = Tokenizer::Tokenize(Query);
797 Если (QueryTokenHashes.Num() == 0)
799   Если (IndexReadCompleteEvent.IsValid())
801     Вызывает IndexReadCompleteEvent->DispatchSubsequents()
803   Вызывает Continuation(TArray<FBM25Result>{})
804   Завершает вызов без значения
807 Объявляет — const int32 NumDocs = DocLengths.Num();
808 Если (NumDocs == 0)
810   Если (IndexReadCompleteEvent.IsValid())
812     Вызывает IndexReadCompleteEvent->DispatchSubsequents()
814   Вызывает Continuation(TArray<FBM25Result>{})
815   Завершает вызов без значения
819 Операция — struct FSearchTaskState { const FBM25Index* Index = nullptr; TArray<uint32> QueryTokenHashes; TSharedPtr<const TArray<int64>, ESPMode::ThreadSafe> IDFilter; TFunction<void(TArray<FBM25Result>&&)> Continuation; TArray<uint32>* Scratch = nullptr; FGraphEventRef IndexReadCompleteEvent; int32 K = 0; int32 NumDocs = 0; int32 MinShouldMatchPercent = 0; }
831 Операция — using FSharedState = TSharedPtr<FSearchTaskState, ESPMode::ThreadSafe>;
833 Объявляет — FSharedState State = MakeShared<FSearchTaskState, ESPMode::ThreadSafe>();
834 Записывает в State->Index значение this
835 Записывает в State->QueryTokenHashes значение MoveTemp(QueryTokenHashes)
836 Записывает в State->IDFilter значение IDFilter.ToSharedPtr()
837 Записывает в State->Continuation значение MoveTemp(Continuation)
838 Записывает в State->Scratch значение &Scratch
839 Записывает в State->IndexReadCompleteEvent значение MoveTemp(IndexReadCompleteEvent)
840 Записывает в State->K значение K
841 Записывает в State->NumDocs значение NumDocs
842 Записывает в State->MinShouldMatchPercent значение FMath::Clamp(MinShouldMatchPercent, 0, 100)
844 Объявляет — auto SearchBody = [State]() { const FBM25Index* const This = State->Index; const int32 NumDocs = State->NumDocs; const int32 K = State->K; const TArray<int64>& IDFilter = *State->IDFilter; TArray<uint32>& Scratch = *State->Scratch; const TArray<uint32>& QueryTokenHashes = State->QueryTokenHashes; // Build merged posting lists per query token. Two phases: // 1. Pre-create one TMap slot per unique token // 2. ParallelFor over snapshot pointers to fill each slot. Per-token merge // work varies dramatically (a posting list can be tens of thousands of // compacted entries or empty), so Unbalanced/work-stealing keeps cores // busy and avoids stragglers TMap<uint32, FMergedPostingSet> MergedLists; MergedLists.Reserve(QueryTokenHashes.Num()); for (uint32 Hash : QueryTokenHashes) { MergedLists.FindOrAdd(Hash); } struct FMergeWork { uint32 Hash; FMergedPostingSet* Merged; }; TArray<FMergeWork, TInlineAllocator<8>> MergeWorkItems; MergeWorkItems.Reserve(MergedLists.Num()); for (TPair<uint32, FMergedPostingSet>& Pair : MergedLists) { MergeWorkItems.Add({Pair.Key, &Pair.Value}); } ParallelFor( TEXT("FBM25Index::Search Merge"), MergeWorkItems.Num(), /*MinBatchSize*/ 1, [This, &MergeWorkItems](int32 Idx) { const FMergeWork& Work = MergeWorkItems[Idx]; This->GetMergedPostingList(Work.Hash, *Work.Merged); }, Private::GetSearchParallelForFlags(EParallelForFlags::Unbalanced)); // Hoist per-token constants out of the per-doc loop. Tokens with no merged // entries are dropped here so the inner loop only iterates productive tokens. // Iterating MergedLists (deduped) instead of QueryTokenHashes also avoids // double-counting IDF when a query repeats a term (e.g. "cat cat"). struct FTokenContext { const FMergedPostingSet* Merged; float IDFScore; }; TArray<FTokenContext, TInlineAllocator<8>> TokenCtx; TokenCtx.Reserve(MergedLists.Num()); const float N = static_cast<float>(NumDocs); const float AvgDL = static_cast<float>(This->TotalTokenCount) / N; for (const TPair<uint32, FMergedPostingSet>& Pair : MergedLists) { const FMergedPostingSet& Merged = Pair.Value; if (Merged.Num() == 0) { continue; } const float Df = static_cast<float>(Merged.Num()); const float IDFScore = FMath::Loge((N - Df + 0.5f) / (Df + 0.5f) + 1.0f); TokenCtx.Add({&Merged, IDFScore}); } if (TokenCtx.Num() == 0) { // Merge ParallelFor finished but every token's posting list is empty.
			if (State->IndexReadCompleteEvent.IsValid())
			{
				State->IndexReadCompleteEvent->DispatchSubsequents();
			}
			State->Continuation(TArray<FBM25Result>{});
			return;
		}

		// Min-should-match: require docs to hit at least this many of the productive
		// query tokens. Denominator is TokenCtx.Num() (terms present in the corpus),
		// not the raw query length, so a typo / unindexed word doesn't suppress all // results. const int32 RequiredMatches = (State->MinShouldMatchPercent <= 0) ? 1 : FMath::Max(1, FMath::CeilToInt(TokenCtx.Num() * (State->MinShouldMatchPercent / 100.0f))); // Per-doc scorer. struct FTokenHit { float TermFreq; float IDFScore; }; using FHitsScratch = TArray<FTokenHit, TInlineAllocator<8>>; auto ScoreOneInto = [&](int64 DocID, FHitsScratch& HitsScratch, float& OutScore) -> bool { HitsScratch.Reset(); for (const FTokenContext& Ctx : TokenCtx) { if (const FPostingEntry* E = Ctx.Merged->Find(DocID)) { if (E->TermFreq > 0) { HitsScratch.Add({static_cast<float>(E->TermFreq), Ctx.IDFScore}); } } } if (HitsScratch.Num() < RequiredMatches) { return false; } const uint16* DocLenPtr = This->DocLengths.Find(DocID); if (!DocLenPtr) { return false; } const float DL = static_cast<float>(*DocLenPtr); // DL-dependent denominator term — same for every token of this doc. const float DenomDLPart = K1 * (1.0f - B + B * (DL / AvgDL)); float Score = 0.0f; for (const FTokenHit& Hit : HitsScratch) { const float Numerator = Hit.IDFScore * Hit.TermFreq * (K1 + 1.0f); const float Denominator = Hit.TermFreq + DenomDLPart; Score += Numerator / Denominator; } OutScore = Score; return true; }; // Choose the doc-id source for scoring: // - Filtered: IDFilter is the authoritative set (callers pass unique IDs). // - Unfiltered: candidates are the union of DocIDs across merged posting lists. // Both paths feed the same parallel scoring loop below. TConstArrayView<int64> DocIDsToScore; TArray<int64> UnfilteredCandidates; if (IDFilter.Num() > 0) { DocIDsToScore = IDFilter; } else { TSet<int64> CandidatesSet; for (const FTokenContext& Ctx : TokenCtx) { for (const FPostingEntry& Entry : *Ctx.Merged) { CandidatesSet.Add(Entry.DocID); } } UnfilteredCandidates = CandidatesSet.Array(); DocIDsToScore = UnfilteredCandidates; } // Parallel per-doc scoring. Workers read TokenCtx and DocLengths only // (no shared mutable state), accumulate into per-task buffers, and we // concatenate at the end. constexpr int32 ScoreMinBatchSize = 8192; struct FScoreTaskContext { TArray<FBM25Result> Results; FHitsScratch HitsScratch; }; TArray<FScoreTaskContext> TaskContexts; ParallelForWithTaskContext( TEXT("FBM25Index::Search Score"), TaskContexts, DocIDsToScore.Num(), ScoreMinBatchSize, [&](FScoreTaskContext& Ctx, int32 Idx) { const int64 DocID = DocIDsToScore[Idx]; float Score = 0.0f; if (ScoreOneInto(DocID, Ctx.HitsScratch, Score) && Score > 0.0f) { FBM25Result Result; Result.ID = DocID; Result.Score = Score; Ctx.Results.Add(Result); } }, Private::GetSearchParallelForFlags()); if (State->IndexReadCompleteEvent.IsValid()) { State->IndexReadCompleteEvent->DispatchSubsequents(); } TArray<FBM25Result> Results; int32 TotalResults = 0; for (const FScoreTaskContext& Ctx : TaskContexts) { TotalResults += Ctx.Results.Num(); } Results.Reserve(TotalResults); for (FScoreTaskContext& Ctx : TaskContexts) { Results.Append(MoveTemp(Ctx.Results)); } // Sort descending by score. Private::RadixSort(Results, Scratch, [](const FBM25Result& R) { return R.Score; }, /*bDescending*/ true); if (Results.Num() > K) { Results.SetNum(K); } State->Continuation(MoveTemp(Results)); };
1059 Вызывает Private::RunOrDispatchIndexWorker(MoveTemp(SearchBody))
```

<a id="sym-321841"></a>

## UE::SemanticSearch::FBM25Index::Search::__anon15aade9a0802

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/TextIndex/BM25Index.cpp, строка 845 · function

```
UE::SemanticSearch::FBM25Index::Search::__anon15aade9a0802()
```

Лямбда AST · строки 845–1057

```
844 Захват лямбды — [State]
846 Объявляет — const FBM25Index* const This = State->Index;
847 Объявляет — const int32 NumDocs = State->NumDocs;
848 Объявляет — const int32 K = State->K;
849 Объявляет — const TArray<int64>& IDFilter = *State->IDFilter;
850 Объявляет — TArray<uint32>& Scratch = *State->Scratch;
851 Объявляет — const TArray<uint32>& QueryTokenHashes = State->QueryTokenHashes;
859 Объявляет — TMap<uint32, FMergedPostingSet> MergedLists;
860 Вызывает MergedLists.Reserve(QueryTokenHashes.Num())
861 Перебор — for (uint32 Hash : QueryTokenHashes)
863   Вызывает MergedLists.FindOrAdd(Hash)
866 Операция — struct FMergeWork { uint32 Hash; FMergedPostingSet* Merged; }
871 Объявляет — TArray<FMergeWork, TInlineAllocator<8>> MergeWorkItems;
872 Вызывает MergeWorkItems.Reserve(MergedLists.Num())
873 Перебор — for (TPair<uint32, FMergedPostingSet>& Pair : MergedLists)
875   Вызывает MergeWorkItems.Add({Pair.Key, &Pair.Value})
878 Вызывает ParallelFor( TEXT("FBM25Index::Search Merge"), MergeWorkItems.Num(), /*MinBatchSize*/ 1, [This, &MergeWorkItems](int32 Idx) { const FMergeWork& Work = MergeWorkItems[Idx]; This->GetMergedPostingList(Work.Hash, *Work.Merged); }, Private::GetSearchParallelForFlags(EParallelForFlags::Unbalanced))
893 Операция — struct FTokenContext { const FMergedPostingSet* Merged; float IDFScore; }
898 Объявляет — TArray<FTokenContext, TInlineAllocator<8>> TokenCtx;
899 Вызывает TokenCtx.Reserve(MergedLists.Num())
901 Объявляет — const float N = static_cast<float>(NumDocs);
902 Объявляет — const float AvgDL = static_cast<float>(This->TotalTokenCount) / N;
903 Перебор — for (const TPair<uint32, FMergedPostingSet>& Pair : MergedLists)
905   Объявляет — const FMergedPostingSet& Merged = Pair.Value;
906   Если (Merged.Num() == 0)
908     Переходит к следующей итерации — continue;
910   Объявляет — const float Df = static_cast<float>(Merged.Num());
911   Объявляет — const float IDFScore = FMath::Loge((N - Df + 0.5f) / (Df + 0.5f) + 1.0f);
912   Вызывает TokenCtx.Add({&Merged, IDFScore})
914 Если (TokenCtx.Num() == 0)
917   Если (State->IndexReadCompleteEvent.IsValid())
919     Вызывает State->IndexReadCompleteEvent->DispatchSubsequents()
921   Вызывает State->Continuation(TArray<FBM25Result>{})
922   Завершает вызов без значения
929 Объявляет — const int32 RequiredMatches = (State->MinShouldMatchPercent <= 0) ? 1 : FMath::Max(1, FMath::CeilToInt(TokenCtx.Num() * (State->MinShouldMatchPercent / 100.0f)));
934 Операция — struct FTokenHit { float TermFreq; float IDFScore; }
939 Операция — using FHitsScratch = TArray<FTokenHit, TInlineAllocator<8>>;
940 Объявляет — auto ScoreOneInto = [&](int64 DocID, FHitsScratch& HitsScratch, float& OutScore) -> bool { HitsScratch.Reset(); for (const FTokenContext& Ctx : TokenCtx) { if (const FPostingEntry* E = Ctx.Merged->Find(DocID)) { if (E->TermFreq > 0) { HitsScratch.Add({static_cast<float>(E->TermFreq), Ctx.IDFScore}); } } } if (HitsScratch.Num() < RequiredMatches) { return false; } const uint16* DocLenPtr = This->DocLengths.Find(DocID); if (!DocLenPtr) { return false; } const float DL = static_cast<float>(*DocLenPtr); // DL-dependent denominator term — same for every token of this doc. const float DenomDLPart = K1 * (1.0f - B + B * (DL / AvgDL)); float Score = 0.0f; for (const FTokenHit& Hit : HitsScratch) { const float Numerator = Hit.IDFScore * Hit.TermFreq * (K1 + 1.0f); const float Denominator = Hit.TermFreq + DenomDLPart; Score += Numerator / Denominator; } OutScore = Score; return true; };
982 Объявляет — TConstArrayView<int64> DocIDsToScore;
983 Объявляет — TArray<int64> UnfilteredCandidates;
984 Если (IDFilter.Num() > 0)
986   Записывает в DocIDsToScore значение IDFilter
988 Иначе
990   Объявляет — TSet<int64> CandidatesSet;
991   Перебор — for (const FTokenContext& Ctx : TokenCtx)
993     Перебор — for (const FPostingEntry& Entry : *Ctx.Merged)
995       Вызывает CandidatesSet.Add(Entry.DocID)
998   Записывает в UnfilteredCandidates значение CandidatesSet.Array()
999   Записывает в DocIDsToScore значение UnfilteredCandidates
1005 Объявляет — constexpr int32 ScoreMinBatchSize = 8192;
1006 Операция — struct FScoreTaskContext { TArray<FBM25Result> Results; FHitsScratch HitsScratch; }
1011 Объявляет — TArray<FScoreTaskContext> TaskContexts;
1012 Вызывает ParallelForWithTaskContext( TEXT("FBM25Index::Search Score"), TaskContexts, DocIDsToScore.Num(), ScoreMinBatchSize, [&](FScoreTaskContext& Ctx, int32 Idx) { const int64 DocID = DocIDsToScore[Idx]; float Score = 0.0f; if (ScoreOneInto(DocID, Ctx.HitsScratch, Score) && Score > 0.0f) { FBM25Result Result; Result.ID = DocID; Result.Score = Score; Ctx.Results.Add(Result); } }, Private::GetSearchParallelForFlags())
1031 Если (State->IndexReadCompleteEvent.IsValid())
1033   Вызывает State->IndexReadCompleteEvent->DispatchSubsequents()
1036 Объявляет — TArray<FBM25Result> Results;
1037 Объявляет — int32 TotalResults = 0;
1038 Перебор — for (const FScoreTaskContext& Ctx : TaskContexts)
1040   Обновляет TotalResults операцией += с Ctx.Results.Num()
1042 Вызывает Results.Reserve(TotalResults)
1043 Перебор — for (FScoreTaskContext& Ctx : TaskContexts)
1045   Вызывает Results.Append(MoveTemp(Ctx.Results))
1049 Вызывает Private::RadixSort(Results, Scratch, [](const FBM25Result& R) { return R.Score; }, /*bDescending*/ true)
1051 Если (Results.Num() > K)
1053   Вызывает Results.SetNum(K)
1056 Вызывает State->Continuation(MoveTemp(Results))
```

<a id="sym-321842"></a>

## UE::SemanticSearch::FBM25Index::Search::__anon15aade9a0802::__anon15aade9a0902

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/TextIndex/BM25Index.cpp, строка 883 · function

```
UE::SemanticSearch::FBM25Index::Search::__anon15aade9a0802::__anon15aade9a0902(int32 Idx)
```

Лямбда AST · строки 883–886

```
882 Захват лямбды — [This, &MergeWorkItems]
884 Объявляет — const FMergeWork& Work = MergeWorkItems[Idx];
885 Вызывает This->GetMergedPostingList(Work.Hash, *Work.Merged)
```

<a id="sym-321843"></a>

## UE::SemanticSearch::FBM25Index::Search::__anon15aade9a0802::__anon15aade9a0a02

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/TextIndex/BM25Index.cpp, строка 941 · function

```
bool UE::SemanticSearch::FBM25Index::Search::__anon15aade9a0802::__anon15aade9a0a02(int64 DocID, FHitsScratch& HitsScratch, float& OutScore)
```

Лямбда AST · строки 941–976

```
940 Захват лямбды — [&]
942 Вызывает HitsScratch.Reset()
943 Перебор — for (const FTokenContext& Ctx : TokenCtx)
945   Если (const FPostingEntry* E = Ctx.Merged->Find(DocID))
947     Если (E->TermFreq > 0)
949       Вызывает HitsScratch.Add({static_cast<float>(E->TermFreq), Ctx.IDFScore})
953 Если (HitsScratch.Num() < RequiredMatches)
955   Возвращает false
958 Объявляет — const uint16* DocLenPtr = This->DocLengths.Find(DocID);
959 Если (!DocLenPtr)
961   Возвращает false
963 Объявляет — const float DL = static_cast<float>(*DocLenPtr);
965 Объявляет — const float DenomDLPart = K1 * (1.0f - B + B * (DL / AvgDL));
967 Объявляет — float Score = 0.0f;
968 Перебор — for (const FTokenHit& Hit : HitsScratch)
970   Объявляет — const float Numerator = Hit.IDFScore * Hit.TermFreq * (K1 + 1.0f);
971   Объявляет — const float Denominator = Hit.TermFreq + DenomDLPart;
972   Обновляет Score операцией += с Numerator / Denominator
974 Записывает в OutScore значение Score
975 Возвращает true
```

<a id="sym-321844"></a>

## UE::SemanticSearch::FBM25Index::Search::__anon15aade9a0802::__anon15aade9a0b02

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/TextIndex/BM25Index.cpp, строка 1018 · function

```
UE::SemanticSearch::FBM25Index::Search::__anon15aade9a0802::__anon15aade9a0b02(FScoreTaskContext& Ctx, int32 Idx)
```

Лямбда AST · строки 1018–1028

```
1017 Захват лямбды — [&]
1019 Объявляет — const int64 DocID = DocIDsToScore[Idx];
1020 Объявляет — float Score = 0.0f;
1021 Если (ScoreOneInto(DocID, Ctx.HitsScratch, Score) && Score > 0.0f)
1023   Объявляет — FBM25Result Result;
1024   Записывает в Result.ID значение DocID
1025   Записывает в Result.Score значение Score
1026   Вызывает Ctx.Results.Add(Result)
```

<a id="sym-321845"></a>

## UE::SemanticSearch::FBM25Index::Search::__anon15aade9a0802::__anon15aade9a0c02

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/TextIndex/BM25Index.cpp, строка 1049 · function

```
UE::SemanticSearch::FBM25Index::Search::__anon15aade9a0802::__anon15aade9a0c02(const FBM25Result& R)
```

Лямбда AST · строки 1049–1049

```
1049 Захват лямбды — []
1049 Возвращает R.Score
```

<a id="sym-321846"></a>

## UE::SemanticSearch::FBM25Index::GetCount

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/TextIndex/BM25Index.cpp, строка 1062 · function

```
int64 UE::SemanticSearch::FBM25Index::GetCount() const
```

Возвращает результат DocLengths.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1062–1065

```
1064 Возвращает DocLengths.Num()
```

<a id="sym-321847"></a>

## UE::SemanticSearch::FBM25Index::EstimateMemoryBytes

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/TextIndex/BM25Index.cpp, строка 1067 · function

```
int64 UE::SemanticSearch::FBM25Index::EstimateMemoryBytes() const
```

AST · строки 1067–1089

```
1069 Объявляет — int64 Bytes = 0;
1072 Обновляет Bytes операцией += с PostingData.GetAllocatedSize()
1073 Обновляет Bytes операцией += с PostingIndex.GetAllocatedSize()
1076 Обновляет Bytes операцией += с StagingPostings.GetAllocatedSize()
1077 Перебор — for (const auto& [Hash, Postings] : StagingPostings)
1079   Обновляет Bytes операцией += с Postings.GetAllocatedSize()
1083 Обновляет Bytes операцией += с RemovedIDs.GetAllocatedSize()
1086 Обновляет Bytes операцией += с DocLengths.GetAllocatedSize()
1088 Возвращает Bytes
```

<a id="sym-321848"></a>

## UE::SemanticSearch::FBM25Index::Clear

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/TextIndex/BM25Index.cpp, строка 1091 · function

```
void UE::SemanticSearch::FBM25Index::Clear()
```

AST · строки 1091–1099

```
1093 Вызывает PostingData.Empty()
1094 Вызывает PostingIndex.Empty()
1095 Вызывает StagingPostings.Empty()
1096 Вызывает RemovedIDs.Empty()
1097 Вызывает DocLengths.Empty()
1098 Записывает в TotalTokenCount значение 0
```

<a id="sym-321849"></a>

## UE::SemanticSearch::FBM25Index::Contains

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/TextIndex/BM25Index.cpp, строка 1101 · function

```
bool UE::SemanticSearch::FBM25Index::Contains(int64 ID) const
```

Возвращает результат DocLengths.Contains с аргументами ID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1101–1104

```
1103 Возвращает DocLengths.Contains(ID)
```

<a id="sym-321850"></a>

## UE::SemanticSearch::FBM25Index::Compact

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/TextIndex/BM25Index.cpp, строка 1110 · function

```
void UE::SemanticSearch::FBM25Index::Compact()
```

AST · строки 1110–1274

```
1112 Объявляет — TArray<uint8> NewPostingData;
1113 Объявляет — TMap<uint32, FPostingListRef> NewPostingIndex;
1120 Объявляет — int64 TotalStagingEntries = 0;
1121 Перебор — for (const TPair<uint32, TArray<FPostingEntry>>& StagingPair : StagingPostings)
1123   Обновляет TotalStagingEntries операцией += с StagingPair.Value.Num()
1125 Объявляет — const int64 DesiredBytes = static_cast<int64>(PostingData.Num()) + TotalStagingEntries * 10 + static_cast<int64>(StagingPostings.Num()) * 16;
1129 Вызывает NewPostingData.Reserve(DesiredBytes)
1131 Объявляет — const bool bHasRemovals = RemovedIDs.Num() > 0;
1136 Операция — struct FEncodeWork { uint32 Hash = 0; TArray<FPostingEntry> Entries; TArray<uint8> Output; uint32 FastCopyOffset = 0; uint32 FastCopyLength = 0; bool bFastCopy = false; }
1146 Объявляет — TArray<FEncodeWork> WorkItems;
1147 Вызывает WorkItems.Reserve(PostingIndex.Num() + StagingPostings.Num())
1150 Объявляет — TArray<FPostingEntry> Decoded;
1151 Объявляет — TSet<int64> StagingDocIDs;
1153 Перебор — for (const TPair<uint32, FPostingListRef>& PostingPair : PostingIndex)
1155   Объявляет — const uint32 Hash = PostingPair.Key;
1156   Объявляет — const FPostingListRef& Ref = PostingPair.Value;
1158   Объявляет — const TArray<FPostingEntry>* Staging = StagingPostings.Find(Hash);
1160   Объявляет — FEncodeWork& Work = WorkItems.AddDefaulted_GetRef();
1161   Записывает в Work.Hash значение Hash
1164   Если (Staging == nullptr && !bHasRemovals)
1166     Записывает в Work.bFastCopy значение true
1167     Записывает в Work.FastCopyOffset значение Ref.Offset
1168     Записывает в Work.FastCopyLength значение Ref.Length
1169     Переходит к следующей итерации — continue;
1172   Вызывает Decoded.Reset()
1173   Вызывает StagingDocIDs.Reset()
1175   Если (Staging != nullptr)
1177     Перебор — for (const FPostingEntry& E : *Staging)
1179       Вызывает StagingDocIDs.Add(E.DocID)
1183   Вызывает DecodePostingList(PostingData.GetData() + Ref.Offset, Ref.Length, Decoded)
1184   Объявляет — const bool bCheckStaging = StagingDocIDs.Num() > 0;
1185   Вызывает Work.Entries.Reserve(Decoded.Num() + (Staging ? Staging->Num() : 0))
1186   Перебор — for (const FPostingEntry& E : Decoded)
1188     Если (bCheckStaging && StagingDocIDs.Contains(E.DocID))
1190       Переходит к следующей итерации — continue;
1192     Если (bHasRemovals && RemovedIDs.Contains(E.DocID))
1194       Переходит к следующей итерации — continue;
1196     Вызывает Work.Entries.Add(E)
1199   Если (Staging != nullptr)
1201     Вызывает Work.Entries.Append(*Staging)
1206 Перебор — for (TPair<uint32, TArray<FPostingEntry>>& StagingPair : StagingPostings)
1208   Объявляет — const uint32 Hash = StagingPair.Key;
1209   Объявляет — TArray<FPostingEntry>& Staging = StagingPair.Value;
1211   Если (Staging.Num() == 0 || PostingIndex.Contains(Hash))
1213     Переходит к следующей итерации — continue;
1216   Объявляет — FEncodeWork& Work = WorkItems.AddDefaulted_GetRef();
1217   Записывает в Work.Hash значение Hash
1220   Записывает в Work.Entries значение MoveTemp(Staging)
1225 Операция — struct FEncodeTaskContext { TArray<FPostingEntry> SortScratch; TArray<FPostingEntry> RadixScratch; }
1230 Объявляет — TArray<FEncodeTaskContext> TaskContexts;
1232 Вызывает ParallelForWithTaskContext(TaskContexts, WorkItems.Num(), [&WorkItems](FEncodeTaskContext& Context, int32 Idx) { FEncodeWork& Work = WorkItems[Idx]; if (Work.bFastCopy || Work.Entries.Num() == 0) { return; } PostingCodec::Encode(Work.Output, Work.Entries, Context.SortScratch, Context.RadixScratch); }, EParallelForFlags::Unbalanced)
1245 Вызывает NewPostingIndex.Reserve(WorkItems.Num())
1246 Перебор — for (const FEncodeWork& Work : WorkItems)
1248   Объявляет — FPostingListRef NewRef;
1249   Записывает в NewRef.Offset значение static_cast<uint32>(NewPostingData.Num())
1251   Если (Work.bFastCopy)
1253     Записывает в NewRef.Length значение Work.FastCopyLength
1254     Вызывает NewPostingData.Append(PostingData.GetData() + Work.FastCopyOffset, Work.FastCopyLength)
1256   Иначе
1256     Если (Work.Output.Num() > 0)
1258       Записывает в NewRef.Length значение static_cast<uint32>(Work.Output.Num())
1259       Вызывает NewPostingData.Append(Work.Output)
1261     Иначе
1264       Переходит к следующей итерации — continue;
1267   Вызывает NewPostingIndex.Add(Work.Hash, NewRef)
1270 Записывает в PostingData значение MoveTemp(NewPostingData)
1271 Записывает в PostingIndex значение MoveTemp(NewPostingIndex)
1272 Вызывает StagingPostings.Reset()
1273 Вызывает RemovedIDs.Reset()
```

<a id="sym-321851"></a>

## UE::SemanticSearch::FBM25Index::Compact::__anon15aade9a0d02

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/TextIndex/BM25Index.cpp, строка 1234 · function

```
UE::SemanticSearch::FBM25Index::Compact::__anon15aade9a0d02(FEncodeTaskContext& Context, int32 Idx)
```

Лямбда AST · строки 1234–1241

```
1233 Захват лямбды — [&WorkItems]
1235 Объявляет — FEncodeWork& Work = WorkItems[Idx];
1236 Если (Work.bFastCopy || Work.Entries.Num() == 0)
1238   Завершает вызов без значения
1240 Вызывает PostingCodec::Encode(Work.Output, Work.Entries, Context.SortScratch, Context.RadixScratch)
```

<a id="sym-321852"></a>

## UE::SemanticSearch::FBM25Index::IsCompacted

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/TextIndex/BM25Index.cpp, строка 1276 · function

```
bool UE::SemanticSearch::FBM25Index::IsCompacted() const
```

AST · строки 1276–1279

```
1278 Возвращает StagingPostings.Num() == 0 && RemovedIDs.Num() == 0
```

<a id="sym-321853"></a>

## UE::SemanticSearch::FBM25Index::Serialize

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/TextIndex/BM25Index.cpp, строка 1285 · function

```
void UE::SemanticSearch::FBM25Index::Serialize(FArchive & Ar)
```

AST · строки 1285–1308

```
1288 Вызывает Compact()
1290 Объявляет — uint32 WriteMagic = FBM25IndexHeader::Magic;
1291 Объявляет — uint32 WriteVersion = FBM25IndexHeader::Version;
1292 Операция — Ar << WriteMagic << WriteVersion
1295 Операция — Ar << PostingData
1298 Объявляет — int32 NumEntries = PostingIndex.Num();
1299 Операция — Ar << NumEntries
1300 Перебор — for (auto& [Hash, Ref] : PostingIndex)
1302   Объявляет — uint32 MutableHash = Hash;
1303   Операция — Ar << MutableHash << Ref.Offset << Ref.Length
1306 Операция — Ar << DocLengths
1307 Операция — Ar << TotalTokenCount
```

<a id="sym-321854"></a>

## UE::SemanticSearch::FBM25Index::Deserialize

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/TextIndex/BM25Index.cpp, строка 1310 · function

```
TUniquePtr<FBM25Index> UE::SemanticSearch::FBM25Index::Deserialize(FArchive & Ar)
```

AST · строки 1310–1343

```
1312 Объявляет — uint32 Magic = 0;
1313 Объявляет — uint32 Version = 0;
1314 Операция — Ar << Magic << Version
1315 Если (Magic != FBM25IndexHeader::Magic || Version != FBM25IndexHeader::Version)
1317   Возвращает nullptr
1320 Объявляет — TUniquePtr<FBM25Index> Index = MakeUnique<FBM25Index>();
1322 Операция — Ar << Index->PostingData
1324 Объявляет — int32 NumEntries = 0;
1325 Операция — Ar << NumEntries
1326 Вызывает Index->PostingIndex.Reserve(NumEntries)
1327 Цикл — for (int32 i = 0; i < NumEntries; ++i)
1329   Объявляет — uint32 Hash = 0;
1330   Объявляет — FPostingListRef Ref;
1331   Операция — Ar << Hash << Ref.Offset << Ref.Length
1332   Вызывает Index->PostingIndex.Add(Hash, Ref)
1335 Операция — Ar << Index->DocLengths
1336 Операция — Ar << Index->TotalTokenCount
1338 Если (Ar.IsError())
1340   Возвращает nullptr
1342 Возвращает Index
```

<a id="sym-321855"></a>

## UE::SemanticSearch::operator <<

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/TextIndex/BM25Index.h, строка 29 · function

```
FArchive & UE::SemanticSearch::operator <<(FArchive & Ar,FPostingEntry & Entry)
```

Границы Ctags · строки 29–32

```
31 Возвращает Ar << Entry.DocID << Entry.TermFreq
```

<a id="sym-321856"></a>

## UE::SemanticSearch::FBM25Index::FBM25Index

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/TextIndex/BM25Index.h, строка 44 · prototype

```
UE::SemanticSearch::FBM25Index::FBM25Index()
```

Явное объявление · строки 44–44

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-321857"></a>

## UE::SemanticSearch::FBM25Index::Add

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/TextIndex/BM25Index.h, строка 47 · prototype

```
void UE::SemanticSearch::FBM25Index::Add(int64 ID,FStringView AssetPath,FStringView Caption,TConstArrayView<FString> Keywords)
```

[Разбор связанной реализации](symbols-0322.md#sym-321833)

Комментарий исходника

```
Add a document to the index. Tokenizes path, caption, and keywords.
```

<a id="sym-321858"></a>

## UE::SemanticSearch::FBM25Index::Remove

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/TextIndex/BM25Index.h, строка 50 · prototype

```
void UE::SemanticSearch::FBM25Index::Remove(int64 ID)
```

[Разбор связанной реализации](symbols-0322.md#sym-321835)

Комментарий исходника

```
Remove a document from the index.
```

<a id="sym-321859"></a>

## UE::SemanticSearch::FBM25Index::Remove

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/TextIndex/BM25Index.h, строка 53 · prototype

```
void UE::SemanticSearch::FBM25Index::Remove(TConstArrayView<int64> IDs)
```

[Разбор связанной реализации](symbols-0322.md#sym-321837)

Комментарий исходника

```
Batch remove multiple documents. Single sweep through affected posting lists.
```

<a id="sym-321860"></a>

## UE::SemanticSearch::FBM25Index::Add

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/TextIndex/BM25Index.h, строка 56 · prototype

```
void UE::SemanticSearch::FBM25Index::Add(TConstArrayView<int64> IDs,TConstArrayView<FString> Paths,TConstArrayView<FString> Captions,const TArray<TArray<FString>> & AllKeywords)
```

[Разбор связанной реализации](symbols-0322.md#sym-321838)

Комментарий исходника

```
Batch add multiple documents. Groups posting list insertions for efficiency.
```

<a id="sym-321861"></a>

## UE::SemanticSearch::FBM25Index::Search

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/TextIndex/BM25Index.h, строка 88 · prototype

```
void UE::SemanticSearch::FBM25Index::Search(FStringView Query,int32 K,const TSharedRef<const TArray<int64>> & IDFilter,TArray<uint32> & Scratch,FGraphEventRef IndexReadCompleteEvent,int32 MinShouldMatchPercent,TFunction<void (TArray<FBM25Result> &&)> Continuation) const
```

[Разбор связанной реализации](symbols-0322.md#sym-321840)

Комментарий исходника

```
Search for documents matching the query. Continuation receives the top K
results sorted by score descending. The continuation is owned (by-value
TFunction) so the implementation may move it into a deferred task and
invoke it asynchronously off the calling thread.

@param Query                    Text query to tokenize and score against the index.
@param K                        Maximum number of results to return.
@param IDFilter                 Shared, immutable list of IDs to restrict the search
                                to. Empty array means "no filter". Passed by
                                TSharedRef so the deferred task body can keep
                                ownership without copying — IDFilter can be large
                                (the whole post-filter set of a previous query,
                                hundreds of thousands of int64s) and the deep copy
                                used to dominate setup time.
@param Scratch                  Caller-owned scratch buffer reused across calls.
@param IndexReadCompleteEvent   Optional event fired after the index-touching
                                phase finishes (before sort + continuation),
                                letting waiters release index mutations early.
                                Pass an unset FGraphEventRef when not needed.
@param MinShouldMatchPercent    Minimum percentage of unique productive query
                                tokens a document must match to be eligible.
                                0 = pure OR (any single term match returns the
                                doc). 100 = strict AND. Required match count
                                is computed via ceiling against the number of
                                query tokens that appear in at least one doc,
                                e.g. 75% of 4 terms = 3.
@param Continuation             Invoked exactly once with the result array.
```

<a id="sym-321862"></a>

## UE::SemanticSearch::FBM25Index::Clear

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/TextIndex/BM25Index.h, строка 98 · prototype

```
void UE::SemanticSearch::FBM25Index::Clear()
```

[Разбор связанной реализации](symbols-0322.md#sym-321848)

Комментарий исходника

```
Remove all documents from the index.
```

<a id="sym-321863"></a>

## UE::SemanticSearch::FBM25Index::GetCount

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/TextIndex/BM25Index.h, строка 101 · prototype

```
int64 UE::SemanticSearch::FBM25Index::GetCount() const
```

[Разбор связанной реализации](symbols-0322.md#sym-321846)

Комментарий исходника

```
Number of documents in the index.
```

<a id="sym-321864"></a>

## UE::SemanticSearch::FBM25Index::Contains

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/TextIndex/BM25Index.h, строка 104 · prototype

```
bool UE::SemanticSearch::FBM25Index::Contains(int64 ID) const
```

[Разбор связанной реализации](symbols-0322.md#sym-321849)

Комментарий исходника

```
Check if a document is already indexed.
```

<a id="sym-321865"></a>

## UE::SemanticSearch::FBM25Index::Serialize

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/TextIndex/BM25Index.h, строка 107 · prototype

```
void UE::SemanticSearch::FBM25Index::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0322.md#sym-321853)

Комментарий исходника

```
Serialize the index to an archive. Compacts before writing.
```

<a id="sym-321866"></a>

## UE::SemanticSearch::FBM25Index::Deserialize

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/TextIndex/BM25Index.h, строка 110 · prototype

```
TUniquePtr<FBM25Index> UE::SemanticSearch::FBM25Index::Deserialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0322.md#sym-321854)

Комментарий исходника

```
Deserialize a BM25 index from an archive. Returns null on version mismatch or corrupt data.
```

<a id="sym-321867"></a>

## UE::SemanticSearch::FBM25Index::EstimateMemoryBytes

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/TextIndex/BM25Index.h, строка 113 · prototype

```
int64 UE::SemanticSearch::FBM25Index::EstimateMemoryBytes() const
```

[Разбор связанной реализации](symbols-0322.md#sym-321847)

Комментарий исходника

```
Estimate the memory footprint of this index in bytes.
```

<a id="sym-321868"></a>

## UE::SemanticSearch::FBM25Index::Compact

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/TextIndex/BM25Index.h, строка 120 · prototype

```
void UE::SemanticSearch::FBM25Index::Compact()
```

[Разбор связанной реализации](symbols-0322.md#sym-321850)

Комментарий исходника

```
Compact the index: encode all staging posting lists into a consolidated
byte buffer with frequency grouping + delta + varint encoding.
Purges RemovedIDs. Call after bulk indexing completes.
```

<a id="sym-321869"></a>

## UE::SemanticSearch::FBM25Index::IsCompacted

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/TextIndex/BM25Index.h, строка 123 · prototype

```
bool UE::SemanticSearch::FBM25Index::IsCompacted() const
```

[Разбор связанной реализации](symbols-0322.md#sym-321852)

Комментарий исходника

```
True if the index has been compacted and staging is empty.
```

<a id="sym-321870"></a>

## UE::SemanticSearch::FBM25Index::DecodePostingList

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/TextIndex/BM25Index.h, строка 133 · prototype

```
void UE::SemanticSearch::FBM25Index::DecodePostingList(const uint8 * Data,uint32 Length,TArray<FPostingEntry> & OutEntries)
```

[Разбор связанной реализации](symbols-0322.md#sym-321830)

Комментарий исходника

```
Decode a compacted posting list, appending entries to OutEntries.
```

<a id="sym-321871"></a>

## UE::SemanticSearch::FBM25Index::GetMergedPostingList

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/TextIndex/BM25Index.h, строка 136 · prototype

```
void UE::SemanticSearch::FBM25Index::GetMergedPostingList(uint32 TokenHash,FMergedPostingSet & OutEntries) const
```

[Разбор связанной реализации](symbols-0322.md#sym-321831)

Комментарий исходника

```
Get the combined (compacted + staging) posting list for a token hash, keyed by DocID.
```

<a id="sym-321872"></a>

## UE::SemanticSearch::FFlatVectorIndex::FFlatVectorIndex

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/VectorIndex/FlatVectorIndex.cpp, строка 13 · function

```
UE::SemanticSearch::FFlatVectorIndex::FFlatVectorIndex(int32 InDimension)
```

AST · строки 13–18

```
14 Инициализирует — : Dimension(InDimension)
16 Объявляет — faiss::IndexFlatL2* FlatIndex = new faiss::IndexFlatL2(Dimension);
17 Записывает в IndexWithIDs значение new faiss::IndexIDMap2(FlatIndex)
```

<a id="sym-321873"></a>

## UE::SemanticSearch::FFlatVectorIndex::FFlatVectorIndex

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/VectorIndex/FlatVectorIndex.cpp, строка 20 · function

```
UE::SemanticSearch::FFlatVectorIndex::FFlatVectorIndex(int32 InDimension,faiss::IndexIDMap2 * InIndex)
```

AST · строки 20–24

```
21 Инициализирует — : Dimension(InDimension) , IndexWithIDs(InIndex)
23 Пустое тело функции.
```

<a id="sym-321874"></a>

## UE::SemanticSearch::FFlatVectorIndex::~FFlatVectorIndex

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/VectorIndex/FlatVectorIndex.cpp, строка 26 · function

```
UE::SemanticSearch::FFlatVectorIndex::~FFlatVectorIndex()
```

AST · строки 26–29

```
28 Операция — delete IndexWithIDs
```

<a id="sym-321875"></a>

## UE::SemanticSearch::FFlatVectorIndex::Train

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/VectorIndex/FlatVectorIndex.cpp, строка 31 · function

```
void UE::SemanticSearch::FFlatVectorIndex::Train(TConstArrayView<float> Vectors,int64 NumVectors)
```

AST · строки 31–34

```
32 Пустое тело функции.
```

<a id="sym-321876"></a>

## UE::SemanticSearch::FFlatVectorIndex::Add

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/VectorIndex/FlatVectorIndex.cpp, строка 36 · function

```
void UE::SemanticSearch::FFlatVectorIndex::Add(TConstArrayView<int64> IDs,TConstArrayView<float> Vectors)
```

AST · строки 36–46

```
38 Объявляет — const int64 Count = IDs.Num();
39 Вызывает check(Vectors.Num() == Count * Dimension)
40 Операция — static_assert(sizeof(faiss::idx_t) == sizeof(int64), "FAISS idx_t size mismatch");
42 Вызывает IndexWithIDs->add_with_ids( Count, Vectors.GetData(), reinterpret_cast<const faiss::idx_t*>(IDs.GetData()))
```

<a id="sym-321877"></a>

## UE::SemanticSearch::FFlatVectorIndex::Remove

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/VectorIndex/FlatVectorIndex.cpp, строка 48 · function

```
void UE::SemanticSearch::FFlatVectorIndex::Remove(TConstArrayView<int64> IDs)
```

AST · строки 48–58

```
50 Если (IDs.Num() == 0)
52   Завершает вызов без значения
54 Операция — static_assert(sizeof(faiss::idx_t) == sizeof(int64), "FAISS idx_t size mismatch");
55 Объявляет — faiss::IDSelectorBatch Selector(IDs.Num(), reinterpret_cast<const faiss::idx_t*>(IDs.GetData()));
57 Вызывает IndexWithIDs->remove_ids(Selector)
```

<a id="sym-321878"></a>

## UE::SemanticSearch::FFlatVectorIndex::Search

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/VectorIndex/FlatVectorIndex.cpp, строка 60 · function

```
void UE::SemanticSearch::FFlatVectorIndex::Search(TConstArrayView<float> QueryVector,int32 K,const TSharedRef<const TArray<int64>> & IDFilterRef,float DistanceCutoff,TArray<uint32> &,FGraphEventRef IndexReadCompleteEvent,TFunction<void (TArray<FSearchResult> &&)> Continuation) const
```

AST · строки 60–144

```
69 Объявляет — const TArray<int64>& IDFilter = *IDFilterRef;
70 Вызывает check(QueryVector.Num() == Dimension)
74 Объявляет — auto SignalIndexReadComplete = [&IndexReadCompleteEvent] { if (IndexReadCompleteEvent.IsValid()) { IndexReadCompleteEvent->DispatchSubsequents(); } };
83 Объявляет — int32 EffectiveK = K;
84 Если (IDFilter.Num() > 0)
87   Записывает в EffectiveK значение FMath::Min(FMath::Min(K, IDFilter.Num()),static_cast<int32>(IndexWithIDs->ntotal))
89 Иначе
92   Записывает в EffectiveK значение FMath::Min(K, static_cast<int32>(IndexWithIDs->ntotal))
96 Если (EffectiveK <= 0)
98   Вызывает SignalIndexReadComplete()
99   Вызывает Continuation(TArray<FSearchResult>{})
100   Завершает вызов без значения
103 Объявляет — TArray<float> Distances;
104 Объявляет — TArray<faiss::idx_t> Labels;
105 Вызывает Distances.SetNumUninitialized(EffectiveK)
106 Вызывает Labels.SetNumUninitialized(EffectiveK)
108 Если (IDFilter.Num() > 0)
110   Операция — static_assert(sizeof(faiss::idx_t) == sizeof(int64), "FAISS idx_t size mismatch");
111   Объявляет — faiss::IDSelectorBatch Selector(IDFilter.Num(), reinterpret_cast<const faiss::idx_t*>(IDFilter.GetData()));
112   Объявляет — faiss::SearchParameters Params;
113   Записывает в Params.sel значение &Selector
114   Вызывает IndexWithIDs->search(1, QueryVector.GetData(), EffectiveK, Distances.GetData(), Labels.GetData(), &Params)
116 Иначе
118   Вызывает IndexWithIDs->search(1, QueryVector.GetData(), EffectiveK, Distances.GetData(), Labels.GetData())
121 Вызывает SignalIndexReadComplete()
126 Объявляет — TArray<FSearchResult> Results;
127 Вызывает Results.Reserve(EffectiveK)
128 Цикл — for (int32 i = 0; i < EffectiveK; ++i)
130   Если (Labels[i] < 0)
132     Переходит к следующей итерации — continue;
134   Если (Distances[i] >= DistanceCutoff)
136     Выходит из ближайшего цикла или switch — break;
138   Объявляет — FSearchResult Result;
139   Записывает в Result.ID значение static_cast<int64>(Labels[i])
140   Записывает в Result.Distance значение Distances[i]
141   Вызывает Results.Add(Result)
143 Вызывает Continuation(MoveTemp(Results))
```

<a id="sym-321879"></a>

## UE::SemanticSearch::FFlatVectorIndex::Search::__anona93fc7cc0102

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/VectorIndex/FlatVectorIndex.cpp, строка 75 · function

```
UE::SemanticSearch::FFlatVectorIndex::Search::__anona93fc7cc0102
```

Лямбда AST · строки 75–80

```
74 Захват лямбды — [&IndexReadCompleteEvent]
76 Если (IndexReadCompleteEvent.IsValid())
78   Вызывает IndexReadCompleteEvent->DispatchSubsequents()
```

<a id="sym-321880"></a>

## UE::SemanticSearch::FFlatVectorIndex::GetCount

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/VectorIndex/FlatVectorIndex.cpp, строка 146 · function

```
int64 UE::SemanticSearch::FFlatVectorIndex::GetCount() const
```

AST · строки 146–150

```
149 Возвращает IndexWithIDs->ntotal
```

<a id="sym-321881"></a>

## UE::SemanticSearch::FFlatVectorIndex::Contains

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/VectorIndex/FlatVectorIndex.cpp, строка 152 · function

```
bool UE::SemanticSearch::FFlatVectorIndex::Contains(int64 ID) const
```

AST · строки 152–156

```
155 Возвращает IndexWithIDs->rev_map.find(ID) != IndexWithIDs->rev_map.end()
```

<a id="sym-321882"></a>

## UE::SemanticSearch::FFlatVectorIndex::TryGetEmbedding

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/VectorIndex/FlatVectorIndex.cpp, строка 158 · function

```
bool UE::SemanticSearch::FFlatVectorIndex::TryGetEmbedding(int64 ID,TArray<float> & OutEmbedding) const
```

AST · строки 158–169

```
161 Если (IndexWithIDs->rev_map.find(ID) == IndexWithIDs->rev_map.end())
163   Возвращает false
166 Вызывает OutEmbedding.SetNumUninitialized(Dimension)
167 Вызывает IndexWithIDs->reconstruct(static_cast<faiss::idx_t>(ID), OutEmbedding.GetData())
168 Возвращает true
```

<a id="sym-321883"></a>

## UE::SemanticSearch::FFlatVectorIndex::EstimateMemoryBytes

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/VectorIndex/FlatVectorIndex.cpp, строка 171 · function

```
int64 UE::SemanticSearch::FFlatVectorIndex::EstimateMemoryBytes() const
```

AST · строки 171–178

```
174 Объявляет — const int64 Count = IndexWithIDs->ntotal;
177 Возвращает Count * Dimension * sizeof(float) + Count * 24
```

<a id="sym-321884"></a>

## UE::SemanticSearch::FFlatVectorIndex::Serialize

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/VectorIndex/FlatVectorIndex.cpp, строка 180 · function

```
TArray<uint8> UE::SemanticSearch::FFlatVectorIndex::Serialize() const
```

AST · строки 180–191

```
183 Объявляет — faiss::VectorIOWriter Writer;
184 Вызывает faiss::write_index(IndexWithIDs, &Writer)
186 Объявляет — TArray<uint8> Result;
187 Вызывает Result.Append( reinterpret_cast<const uint8*>(Writer.data.data()), static_cast<int32>(Writer.data.size()))
190 Возвращает Result
```

<a id="sym-321885"></a>

## UE::SemanticSearch::FFlatVectorIndex::Deserialize

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/VectorIndex/FlatVectorIndex.cpp, строка 193 · function

```
TUniquePtr<FFlatVectorIndex> UE::SemanticSearch::FFlatVectorIndex::Deserialize(TConstArrayView<uint8> Data,int32 ExpectedDimension)
```

AST · строки 193–207

```
195 Объявляет — faiss::VectorIOReader Reader;
196 Вызывает Reader.data.assign(Data.GetData(), Data.GetData() + Data.Num())
198 Объявляет — faiss::Index* LoadedIndex = faiss::read_index(&Reader);
199 Если (!LoadedIndex || LoadedIndex->d != ExpectedDimension)
201   Операция — delete LoadedIndex
202   Возвращает nullptr
205 Объявляет — faiss::IndexIDMap2* IDMapIndex = static_cast<faiss::IndexIDMap2*>(LoadedIndex);
206 Возвращает TUniquePtr<FFlatVectorIndex>(new FFlatVectorIndex(ExpectedDimension, IDMapIndex))
```

<a id="sym-321886"></a>

## UE::SemanticSearch::FFlatVectorIndex::FFlatVectorIndex

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/VectorIndex/FlatVectorIndex.h, строка 25 · prototype

```
UE::SemanticSearch::FFlatVectorIndex::FFlatVectorIndex(int32 InDimension)
```

[Разбор связанной реализации](symbols-0322.md#sym-321872)

<a id="sym-321887"></a>

## UE::SemanticSearch::FFlatVectorIndex::FFlatVectorIndex

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/VectorIndex/FlatVectorIndex.h, строка 28 · prototype

```
UE::SemanticSearch::FFlatVectorIndex::FFlatVectorIndex(const FFlatVectorIndex &)
```

Явное объявление · строки 28–28

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-321888"></a>

## UE::SemanticSearch::FFlatVectorIndex::operator =

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/VectorIndex/FlatVectorIndex.h, строка 29 · prototype

```
FFlatVectorIndex & UE::SemanticSearch::FFlatVectorIndex::operator =(const FFlatVectorIndex &)
```

Явное объявление · строки 29–29

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-321889"></a>

## UE::SemanticSearch::FFlatVectorIndex::Train

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/VectorIndex/FlatVectorIndex.h, строка 32 · prototype

```
void UE::SemanticSearch::FFlatVectorIndex::Train(TConstArrayView<float> Vectors,int64 NumVectors)
```

[Разбор связанной реализации](symbols-0322.md#sym-321875)

Комментарий исходника

```
IVectorIndex batch overrides
```

<a id="sym-321890"></a>

## UE::SemanticSearch::FFlatVectorIndex::IsTrained

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/VectorIndex/FlatVectorIndex.h, строка 33 · function

```
bool UE::SemanticSearch::FFlatVectorIndex::IsTrained() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 33–33

```
33 Возвращает true
```

<a id="sym-321891"></a>

## UE::SemanticSearch::FFlatVectorIndex::Add

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/VectorIndex/FlatVectorIndex.h, строка 34 · prototype

```
void UE::SemanticSearch::FFlatVectorIndex::Add(TConstArrayView<int64> IDs,TConstArrayView<float> Vectors)
```

[Разбор связанной реализации](symbols-0322.md#sym-321876)

<a id="sym-321892"></a>

## UE::SemanticSearch::FFlatVectorIndex::Remove

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/VectorIndex/FlatVectorIndex.h, строка 35 · prototype

```
void UE::SemanticSearch::FFlatVectorIndex::Remove(TConstArrayView<int64> IDs)
```

[Разбор связанной реализации](symbols-0322.md#sym-321877)

<a id="sym-321893"></a>

## UE::SemanticSearch::FFlatVectorIndex::Search

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/VectorIndex/FlatVectorIndex.h, строка 36 · prototype

```
void UE::SemanticSearch::FFlatVectorIndex::Search(TConstArrayView<float> QueryVector,int32 K,const TSharedRef<const TArray<int64>> & IDFilter,float DistanceCutoff,TArray<uint32> & Scratch,FGraphEventRef IndexReadCompleteEvent,TFunction<void (TArray<FSearchResult> &&)> Continuation) const
```

[Разбор связанной реализации](symbols-0322.md#sym-321878)

<a id="sym-321894"></a>

## UE::SemanticSearch::FFlatVectorIndex::GetCount

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/VectorIndex/FlatVectorIndex.h, строка 44 · prototype

```
int64 UE::SemanticSearch::FFlatVectorIndex::GetCount() const
```

[Разбор связанной реализации](symbols-0322.md#sym-321880)

<a id="sym-321895"></a>

## UE::SemanticSearch::FFlatVectorIndex::GetDimension

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/VectorIndex/FlatVectorIndex.h, строка 45 · function

```
int32 UE::SemanticSearch::FFlatVectorIndex::GetDimension() const
```

AST · строки 45–45

```
45 Возвращает Dimension
```

<a id="sym-321896"></a>

## UE::SemanticSearch::FFlatVectorIndex::Serialize

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/VectorIndex/FlatVectorIndex.h, строка 46 · prototype

```
TArray<uint8> UE::SemanticSearch::FFlatVectorIndex::Serialize() const
```

[Разбор связанной реализации](symbols-0322.md#sym-321884)

<a id="sym-321897"></a>

## UE::SemanticSearch::FFlatVectorIndex::Contains

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/VectorIndex/FlatVectorIndex.h, строка 47 · prototype

```
bool UE::SemanticSearch::FFlatVectorIndex::Contains(int64 ID) const
```

[Разбор связанной реализации](symbols-0322.md#sym-321881)

<a id="sym-321898"></a>

## UE::SemanticSearch::FFlatVectorIndex::TryGetEmbedding

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/VectorIndex/FlatVectorIndex.h, строка 48 · prototype

```
bool UE::SemanticSearch::FFlatVectorIndex::TryGetEmbedding(int64 ID,TArray<float> & OutEmbedding) const
```

[Разбор связанной реализации](symbols-0322.md#sym-321882)

<a id="sym-321899"></a>

## UE::SemanticSearch::FFlatVectorIndex::EstimateMemoryBytes

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/VectorIndex/FlatVectorIndex.h, строка 49 · prototype

```
int64 UE::SemanticSearch::FFlatVectorIndex::EstimateMemoryBytes() const
```

[Разбор связанной реализации](symbols-0322.md#sym-321883)

<a id="sym-321900"></a>

## UE::SemanticSearch::FFlatVectorIndex::Deserialize

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/VectorIndex/FlatVectorIndex.h, строка 51 · prototype

```
TUniquePtr<FFlatVectorIndex> UE::SemanticSearch::FFlatVectorIndex::Deserialize(TConstArrayView<uint8> Data,int32 ExpectedDimension)
```

[Разбор связанной реализации](symbols-0322.md#sym-321885)

Комментарий исходника

```
Deserialize a full flat index.
```

<a id="sym-321901"></a>

## UE::SemanticSearch::FFlatVectorIndex::FFlatVectorIndex

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/VectorIndex/FlatVectorIndex.h, строка 54 · prototype

```
UE::SemanticSearch::FFlatVectorIndex::FFlatVectorIndex(int32 InDimension,faiss::IndexIDMap2 * InIndex)
```

[Разбор связанной реализации](symbols-0322.md#sym-321873)

<a id="sym-321902"></a>

## UE::SemanticSearch::FPQVectorIndex::FPQVectorIndex

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/VectorIndex/PQVectorIndex.cpp, строка 23 · function

```
UE::SemanticSearch::FPQVectorIndex::FPQVectorIndex(int32 InDimension,int32 InSubvectorSize,int32 InNBits)
```

AST · строки 23–32

```
24 Инициализирует — : Dimension(InDimension) , SubvectorSize(InSubvectorSize) , NumSubquantizers(InDimension / InSubvectorSize) , NBits(InNBits)
29 Вызывает check(Dimension % SubvectorSize == 0)
30 Объявляет — faiss::IndexPQ* PQIndex = new faiss::IndexPQ(Dimension, NumSubquantizers, NBits);
31 Записывает в IndexWithIDs значение new faiss::IndexIDMap2(PQIndex)
```

<a id="sym-321903"></a>

## UE::SemanticSearch::FPQVectorIndex::FPQVectorIndex

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/VectorIndex/PQVectorIndex.cpp, строка 34 · function

```
UE::SemanticSearch::FPQVectorIndex::FPQVectorIndex(int32 InDimension,int32 InSubvectorSize,int32 InNBits,faiss::IndexIDMap2 * InIndex)
```

AST · строки 34–41

```
35 Инициализирует — : Dimension(InDimension) , SubvectorSize(InSubvectorSize) , NumSubquantizers(InDimension / InSubvectorSize) , NBits(InNBits) , IndexWithIDs(InIndex)
40 Пустое тело функции.
```

<a id="sym-321904"></a>

## UE::SemanticSearch::FPQVectorIndex::~FPQVectorIndex

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/VectorIndex/PQVectorIndex.cpp, строка 43 · function

```
UE::SemanticSearch::FPQVectorIndex::~FPQVectorIndex()
```

AST · строки 43–46

```
45 Операция — delete IndexWithIDs
```

<a id="sym-321905"></a>

## UE::SemanticSearch::FPQVectorIndex::Train

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/VectorIndex/PQVectorIndex.cpp, строка 48 · function

```
void UE::SemanticSearch::FPQVectorIndex::Train(TConstArrayView<float> Vectors,int64 NumVectors)
```

AST · строки 48–55

```
50 Вызывает check(Vectors.Num() == NumVectors * Dimension)
52 Вызывает IndexWithIDs->train(NumVectors, Vectors.GetData())
54 Записывает в bCodebookHashCached значение false
```

<a id="sym-321906"></a>

## UE::SemanticSearch::FPQVectorIndex::IsTrained

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/VectorIndex/PQVectorIndex.cpp, строка 57 · function

```
bool UE::SemanticSearch::FPQVectorIndex::IsTrained() const
```

AST · строки 57–60

```
59 Возвращает IndexWithIDs->is_trained
```

<a id="sym-321907"></a>

## UE::SemanticSearch::FPQVectorIndex::Add

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/VectorIndex/PQVectorIndex.cpp, строка 62 · function

```
void UE::SemanticSearch::FPQVectorIndex::Add(TConstArrayView<int64> IDs,TConstArrayView<float> Vectors)
```

AST · строки 62–73

```
64 Вызывает check(IsTrained())
65 Объявляет — const int64 Count = IDs.Num();
66 Вызывает check(Vectors.Num() == Count * Dimension)
67 Операция — static_assert(sizeof(faiss::idx_t) == sizeof(int64), "FAISS idx_t size mismatch");
69 Вызывает IndexWithIDs->add_with_ids( Count, Vectors.GetData(), reinterpret_cast<const faiss::idx_t*>(IDs.GetData()))
```

<a id="sym-321908"></a>

## UE::SemanticSearch::FPQVectorIndex::Remove

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/VectorIndex/PQVectorIndex.cpp, строка 75 · function

```
void UE::SemanticSearch::FPQVectorIndex::Remove(TConstArrayView<int64> IDs)
```

AST · строки 75–85

```
77 Если (IDs.Num() == 0)
79   Завершает вызов без значения
81 Операция — static_assert(sizeof(faiss::idx_t) == sizeof(int64), "FAISS idx_t size mismatch");
82 Объявляет — faiss::IDSelectorBatch Selector(IDs.Num(), reinterpret_cast<const faiss::idx_t*>(IDs.GetData()));
84 Вызывает IndexWithIDs->remove_ids(Selector)
```

<a id="sym-321909"></a>

## UE::SemanticSearch::FPQVectorIndex::AddQuantized

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/VectorIndex/PQVectorIndex.cpp, строка 87 · function

```
void UE::SemanticSearch::FPQVectorIndex::AddQuantized(TConstArrayView<int64> IDs,TConstArrayView<uint8> Codes)
```

AST · строки 87–114

```
89 Вызывает check(IsTrained())
90 Объявляет — const int64 Count = IDs.Num();
91 Объявляет — faiss::IndexPQ* PQIndex = static_cast<faiss::IndexPQ*>(IndexWithIDs->index);
92 Объявляет — const int64 CodeSize = PQIndex->pq.code_size;
93 Вызывает check(Codes.Num() == Count * CodeSize)
97 Объявляет — const int64 BasePosition = PQIndex->ntotal;
100 Вызывает PQIndex->codes.insert(PQIndex->codes.end(), Codes.GetData(), Codes.GetData() + Codes.Num())
101 Обновляет PQIndex->ntotal операцией += с Count
104 Операция — static_assert(sizeof(faiss::idx_t) == sizeof(int64), "FAISS idx_t size mismatch");
105 Объявляет — const faiss::idx_t* IDsPtr = reinterpret_cast<const faiss::idx_t*>(IDs.GetData());
106 Вызывает IndexWithIDs->id_map.insert(IndexWithIDs->id_map.end(), IDsPtr, IDsPtr + Count)
107 Обновляет IndexWithIDs->ntotal операцией += с Count
110 Цикл — for (int64 i = 0; i < Count; ++i)
112   Записывает в IndexWithIDs->rev_map[IDsPtr[i]] значение BasePosition + i
```

<a id="sym-321910"></a>

## UE::SemanticSearch::FPQVectorIndex::Contains

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/VectorIndex/PQVectorIndex.cpp, строка 116 · function

```
bool UE::SemanticSearch::FPQVectorIndex::Contains(int64 ID) const
```

AST · строки 116–120

```
119 Возвращает IndexWithIDs->rev_map.count(static_cast<faiss::idx_t>(ID)) > 0
```

<a id="sym-321911"></a>

## UE::SemanticSearch::FPQVectorIndex::TryGetEmbedding

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/VectorIndex/PQVectorIndex.cpp, строка 122 · function

```
bool UE::SemanticSearch::FPQVectorIndex::TryGetEmbedding(int64 ID,TArray<float> & OutEmbedding) const
```

AST · строки 122–134

```
125 Если (IndexWithIDs->rev_map.count(static_cast<faiss::idx_t>(ID)) == 0)
127   Возвращает false
130 Вызывает OutEmbedding.SetNumUninitialized(Dimension)
132 Вызывает IndexWithIDs->reconstruct(static_cast<faiss::idx_t>(ID), OutEmbedding.GetData())
133 Возвращает true
```

<a id="sym-321912"></a>

## UE::SemanticSearch::FPQVectorIndex::Update

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/VectorIndex/PQVectorIndex.cpp, строка 136 · function

```
bool UE::SemanticSearch::FPQVectorIndex::Update(int64 OldID,int64 NewID)
```

AST · строки 136–156

```
140 Объявляет — auto It = IndexWithIDs->rev_map.find(static_cast<faiss::idx_t>(OldID));
141 Если (It == IndexWithIDs->rev_map.end())
143   Возвращает false
146 Объявляет — const int64 Position = It->second;
149 Записывает в IndexWithIDs->id_map[Position] значение static_cast<faiss::idx_t>(NewID)
152 Вызывает IndexWithIDs->rev_map.erase(It)
153 Записывает в IndexWithIDs->rev_map[static_cast<faiss::idx_t>(NewID)] значение Position
155 Возвращает true
```

<a id="sym-321913"></a>

## UE::SemanticSearch::FPQVectorIndex::EstimateMemoryBytes

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/VectorIndex/PQVectorIndex.cpp, строка 158 · function

```
int64 UE::SemanticSearch::FPQVectorIndex::EstimateMemoryBytes() const
```

AST · строки 158–178

```
161 Объявляет — const faiss::IndexPQ* PQIndex = static_cast<const faiss::IndexPQ*>(IndexWithIDs->index);
162 Объявляет — const int64 Count = IndexWithIDs->ntotal;
163 Объявляет — const int64 CodeSize = PQIndex->pq.code_size;
166 Объявляет — const int64 CodesBytes = Count * CodeSize;
169 Объявляет — const int64 M = PQIndex->pq.M;
170 Объявляет — const int64 Ksub = 1LL << PQIndex->pq.nbits;
171 Объявляет — const int64 Dsub = PQIndex->pq.dsub;
172 Объявляет — const int64 CodebookBytes = M * Ksub * Dsub * sizeof(float);
175 Объявляет — const int64 IDOverhead = Count * 24;
177 Возвращает CodesBytes + CodebookBytes + IDOverhead
```

<a id="sym-321914"></a>

## UE::SemanticSearch::FPQVectorIndex::Search

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/VectorIndex/PQVectorIndex.cpp, строка 180 · function

```
void UE::SemanticSearch::FPQVectorIndex::Search(TConstArrayView<float> QueryVector,int32 K,const TSharedRef<const TArray<int64>> & IDFilter,float DistanceCutoff,TArray<uint32> & Scratch,FGraphEventRef IndexReadCompleteEvent,TFunction<void (TArray<FSearchResult> &&)> Continuation) const
```

AST · строки 180–346

```
189 Вызывает check(QueryVector.Num() == Dimension)
191 Объявляет — const bool bHasFilter = IDFilter->Num() > 0;
192 Объявляет — const int32 NTotal = static_cast<int32>(IndexWithIDs->ntotal);
193 Объявляет — int32 EffectiveK = K;
194 Если (bHasFilter)
196   Записывает в EffectiveK значение FMath::Min(FMath::Min(K, IDFilter->Num()), NTotal)
198 Иначе
200   Записывает в EffectiveK значение FMath::Min(K, NTotal)
203 Если (EffectiveK <= 0)
205   Если (IndexReadCompleteEvent.IsValid())
207     Вызывает IndexReadCompleteEvent->DispatchSubsequents()
209   Вызывает Continuation(TArray<FSearchResult>{})
210   Завершает вызов без значения
213 Операция — struct FSearchTaskState { TArray<float> QueryVector; TSharedPtr<const TArray<int64>> IDFilter; TFunction<void(TArray<FSearchResult>&&)> Continuation; faiss::IndexIDMap2* IndexWithIDs = nullptr; TArray<uint32>* Scratch = nullptr; // Optional event the body fires after the parallel scan finishes FGraphEventRef IndexReadCompleteEvent; int32 K = 0; int32 EffectiveK = 0; float DistanceCutoff = TNumericLimits<float>::Max(); bool bHasFilter = false; }
227 Операция — using FSharedState = TSharedPtr<FSearchTaskState, ESPMode::ThreadSafe>;
229 Объявляет — FSharedState State = MakeShared<FSearchTaskState, ESPMode::ThreadSafe>();
230 Вызывает State->QueryVector.Append(QueryVector.GetData(), QueryVector.Num())
231 Записывает в State->IDFilter значение IDFilter.ToSharedPtr()
232 Записывает в State->Continuation значение MoveTemp(Continuation)
233 Записывает в State->IndexWithIDs значение IndexWithIDs
234 Записывает в State->Scratch значение &Scratch
235 Записывает в State->IndexReadCompleteEvent значение MoveTemp(IndexReadCompleteEvent)
236 Записывает в State->K значение K
237 Записывает в State->EffectiveK значение EffectiveK
238 Записывает в State->DistanceCutoff значение DistanceCutoff
239 Записывает в State->bHasFilter значение bHasFilter
241 Объявляет — auto SearchBody = [State]() { faiss::IndexPQ* PQIndex = static_cast<faiss::IndexPQ*>(State->IndexWithIDs->index); const faiss::ProductQuantizer& PQ = PQIndex->pq; const int32 PQ_M = static_cast<int32>(PQ.M); const int32 PQ_ksub = static_cast<int32>(PQ.ksub); const int32 CodeSize = static_cast<int32>(PQ.code_size); // Per-query LUT: DisTable[m * ksub + c] = distance(query subvec m, centroid c). TArray<float> DisTable; DisTable.SetNumUninitialized(PQ_M * PQ_ksub); PQ.compute_distance_table(State->QueryVector.GetData(), DisTable.GetData()); const uint8_t* Codes = PQIndex->codes.data(); const auto& RevMap = State->IndexWithIDs->rev_map; const faiss::idx_t* IDMap = State->IndexWithIDs->id_map.data(); const int32 NTotal = static_cast<int32>(State->IndexWithIDs->ntotal); // Iteration source: // filtered → walk IDFilter, resolve user-ID to internal Pos via rev_map. // unfiltered → walk every Pos in [0, ntotal), translate Pos to user-ID via id_map. const int32 ScanCount = State->bHasFilter ? State->IDFilter->Num() : NTotal; struct FScanTaskContext { TChunkedArray<FSearchResult> Hits; }; TArray<FScanTaskContext> TaskContexts; constexpr int32 ScanMinBatchSize = 8192; ParallelForWithTaskContext( TEXT("FPQVectorIndex::Search Scan"), TaskContexts, ScanCount, ScanMinBatchSize, [State, &DisTable, Codes, &RevMap, IDMap, PQ_M, PQ_ksub, CodeSize] (FScanTaskContext& Ctx, int32 Idx) { int64 UserID; int64 Pos; if (State->bHasFilter) { UserID = (*State->IDFilter)[Idx]; const auto It = RevMap.find(static_cast<faiss::idx_t>(UserID)); if (It == RevMap.end()) { return; } Pos = It->second; } else { Pos = Idx; UserID = static_cast<int64>(IDMap[Pos]); } const uint8_t* Code = Codes + Pos * CodeSize; float Dist = 0.0f; for (int32 M = 0; M < PQ_M; ++M) { Dist += DisTable[M * PQ_ksub + Code[M]]; } if (Dist >= State->DistanceCutoff) { return; } FSearchResult R; R.ID = UserID; R.Distance = Dist; Ctx.Hits.AddElement(R); }, Private::GetSearchParallelForFlags() ); if (State->IndexReadCompleteEvent.IsValid()) { State->IndexReadCompleteEvent->DispatchSubsequents(); } // Concatenate per-task hits. int32 TotalHits = 0; for (const FScanTaskContext& Ctx : TaskContexts) { TotalHits += Ctx.Hits.Num(); } TArray<FSearchResult> Results; Results.Reserve(TotalHits); for (FScanTaskContext& Ctx : TaskContexts) { Ctx.Hits.MoveToLinearArray(Results); } // Sort ascending by distance and truncate to K. Private::RadixSort(Results, *State->Scratch, [](const FSearchResult& R) { return R.Distance; }); if (Results.Num() > State->K) { Results.SetNum(State->K); } State->Continuation(MoveTemp(Results)); };
345 Вызывает Private::RunOrDispatchIndexWorker(MoveTemp(SearchBody))
```

<a id="sym-321915"></a>

## UE::SemanticSearch::FPQVectorIndex::Search::__anonc181ee060102

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/VectorIndex/PQVectorIndex.cpp, строка 242 · function

```
UE::SemanticSearch::FPQVectorIndex::Search::__anonc181ee060102()
```

Лямбда AST · строки 242–343

```
241 Захват лямбды — [State]
243 Объявляет — faiss::IndexPQ* PQIndex = static_cast<faiss::IndexPQ*>(State->IndexWithIDs->index);
244 Объявляет — const faiss::ProductQuantizer& PQ = PQIndex->pq;
245 Объявляет — const int32 PQ_M = static_cast<int32>(PQ.M);
246 Объявляет — const int32 PQ_ksub = static_cast<int32>(PQ.ksub);
247 Объявляет — const int32 CodeSize = static_cast<int32>(PQ.code_size);
250 Объявляет — TArray<float> DisTable;
251 Вызывает DisTable.SetNumUninitialized(PQ_M * PQ_ksub)
252 Вызывает PQ.compute_distance_table(State->QueryVector.GetData(), DisTable.GetData())
254 Объявляет — const uint8_t* Codes = PQIndex->codes.data();
255 Объявляет — const auto& RevMap = State->IndexWithIDs->rev_map;
256 Объявляет — const faiss::idx_t* IDMap = State->IndexWithIDs->id_map.data();
257 Объявляет — const int32 NTotal = static_cast<int32>(State->IndexWithIDs->ntotal);
262 Объявляет — const int32 ScanCount = State->bHasFilter ? State->IDFilter->Num() : NTotal;
265 Операция — struct FScanTaskContext { TChunkedArray<FSearchResult> Hits; }
269 Объявляет — TArray<FScanTaskContext> TaskContexts;
270 Объявляет — constexpr int32 ScanMinBatchSize = 8192;
271 Вызывает ParallelForWithTaskContext( TEXT("FPQVectorIndex::Search Scan"), TaskContexts, ScanCount, ScanMinBatchSize, [State, &DisTable, Codes, &RevMap, IDMap, PQ_M, PQ_ksub, CodeSize] (FScanTaskContext& Ctx, int32 Idx) { int64 UserID; int64 Pos; if (State->bHasFilter) { UserID = (*State->IDFilter)[Idx]; const auto It = RevMap.find(static_cast<faiss::idx_t>(UserID)); if (It == RevMap.end()) { return; } Pos = It->second; } else { Pos = Idx; UserID = static_cast<int64>(IDMap[Pos]); } const uint8_t* Code = Codes + Pos * CodeSize; float Dist = 0.0f; for (int32 M = 0; M < PQ_M; ++M) { Dist += DisTable[M * PQ_ksub + Code[M]]; } if (Dist >= State->DistanceCutoff) { return; } FSearchResult R; R.ID = UserID; R.Distance = Dist; Ctx.Hits.AddElement(R); }, Private::GetSearchParallelForFlags() )
317 Если (State->IndexReadCompleteEvent.IsValid())
319   Вызывает State->IndexReadCompleteEvent->DispatchSubsequents()
323 Объявляет — int32 TotalHits = 0;
324 Перебор — for (const FScanTaskContext& Ctx : TaskContexts)
326   Обновляет TotalHits операцией += с Ctx.Hits.Num()
328 Объявляет — TArray<FSearchResult> Results;
329 Вызывает Results.Reserve(TotalHits)
330 Перебор — for (FScanTaskContext& Ctx : TaskContexts)
332   Вызывает Ctx.Hits.MoveToLinearArray(Results)
336 Вызывает Private::RadixSort(Results, *State->Scratch, [](const FSearchResult& R) { return R.Distance; })
337 Если (Results.Num() > State->K)
339   Вызывает Results.SetNum(State->K)
342 Вызывает State->Continuation(MoveTemp(Results))
```

<a id="sym-321916"></a>

## UE::SemanticSearch::FPQVectorIndex::Search::__anonc181ee060102::__anonc181ee060202

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/VectorIndex/PQVectorIndex.cpp, строка 278 · function

```
UE::SemanticSearch::FPQVectorIndex::Search::__anonc181ee060102::__anonc181ee060202(FScanTaskContext& Ctx, int32 Idx)
```

Лямбда AST · строки 278–313

```
276 Захват лямбды — [State, &DisTable, Codes, &RevMap, IDMap, PQ_M, PQ_ksub, CodeSize]
279 Объявляет — int64 UserID;
280 Объявляет — int64 Pos;
281 Если (State->bHasFilter)
283   Записывает в UserID значение (*State->IDFilter)[Idx]
284   Объявляет — const auto It = RevMap.find(static_cast<faiss::idx_t>(UserID));
285   Если (It == RevMap.end())
287     Завершает вызов без значения
289   Записывает в Pos значение It->second
291 Иначе
293   Записывает в Pos значение Idx
294   Записывает в UserID значение static_cast<int64>(IDMap[Pos])
297 Объявляет — const uint8_t* Code = Codes + Pos * CodeSize;
298 Объявляет — float Dist = 0.0f;
299 Цикл — for (int32 M = 0; M < PQ_M; ++M)
301   Обновляет Dist операцией += с DisTable[M * PQ_ksub + Code[M]]
304 Если (Dist >= State->DistanceCutoff)
306   Завершает вызов без значения
309 Объявляет — FSearchResult R;
310 Записывает в R.ID значение UserID
311 Записывает в R.Distance значение Dist
312 Вызывает Ctx.Hits.AddElement(R)
```

<a id="sym-321917"></a>

## UE::SemanticSearch::FPQVectorIndex::Search::__anonc181ee060102::__anonc181ee060302

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/VectorIndex/PQVectorIndex.cpp, строка 336 · function

```
UE::SemanticSearch::FPQVectorIndex::Search::__anonc181ee060102::__anonc181ee060302(const FSearchResult& R)
```

Лямбда AST · строки 336–336

```
336 Захват лямбды — []
336 Возвращает R.Distance
```

<a id="sym-321918"></a>

## UE::SemanticSearch::FPQVectorIndex::Quantize

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/VectorIndex/PQVectorIndex.cpp, строка 348 · function

```
TArray<uint8> UE::SemanticSearch::FPQVectorIndex::Quantize(TConstArrayView<float> Vectors,int64 NumVectors) const
```

AST · строки 348–361

```
350 Вызывает check(IsTrained())
351 Вызывает check(Vectors.Num() == NumVectors * Dimension)
354 Объявляет — faiss::IndexPQ* PQIndex = static_cast<faiss::IndexPQ*>(IndexWithIDs->index);
355 Объявляет — const int64 CodeSize = PQIndex->pq.code_size;
357 Объявляет — TArray<uint8> Codes;
358 Вызывает Codes.SetNumUninitialized(NumVectors * CodeSize)
359 Вызывает PQIndex->pq.compute_codes(Vectors.GetData(), Codes.GetData(), NumVectors)
360 Возвращает Codes
```

<a id="sym-321919"></a>

## UE::SemanticSearch::FPQVectorIndex::GetCount

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/VectorIndex/PQVectorIndex.cpp, строка 363 · function

```
int64 UE::SemanticSearch::FPQVectorIndex::GetCount() const
```

AST · строки 363–367

```
366 Возвращает IndexWithIDs->ntotal
```

<a id="sym-321920"></a>

## UE::SemanticSearch::FPQVectorIndex::Serialize

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/VectorIndex/PQVectorIndex.cpp, строка 369 · function

```
TArray<uint8> UE::SemanticSearch::FPQVectorIndex::Serialize() const
```

AST · строки 369–380

```
372 Объявляет — faiss::VectorIOWriter Writer;
373 Вызывает faiss::write_index(IndexWithIDs, &Writer)
375 Объявляет — TArray<uint8> Result;
376 Вызывает Result.Append( reinterpret_cast<const uint8*>(Writer.data.data()), static_cast<int32>(Writer.data.size()))
379 Возвращает Result
```

<a id="sym-321921"></a>

## UE::SemanticSearch::FPQVectorIndex::SerializeCodebook

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/VectorIndex/PQVectorIndex.cpp, строка 382 · function

```
TArray<uint8> UE::SemanticSearch::FPQVectorIndex::SerializeCodebook() const
```

AST · строки 382–396

```
384 Вызывает check(IsTrained())
386 Объявляет — faiss::IndexPQ* PQIndex = static_cast<faiss::IndexPQ*>(IndexWithIDs->index);
388 Объявляет — faiss::VectorIOWriter Writer;
389 Вызывает faiss::write_ProductQuantizer(&PQIndex->pq, &Writer)
391 Объявляет — TArray<uint8> Result;
392 Вызывает Result.Append( reinterpret_cast<const uint8*>(Writer.data.data()), static_cast<int32>(Writer.data.size()))
395 Возвращает Result
```

<a id="sym-321922"></a>

## UE::SemanticSearch::FPQVectorIndex::GetCodebookHash

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/VectorIndex/PQVectorIndex.cpp, строка 398 · function

```
FIoHash UE::SemanticSearch::FPQVectorIndex::GetCodebookHash() const
```

AST · строки 398–418

```
402 Если (bCodebookHashCached)
404   Возвращает CachedCodebookHash
408 Объявляет — TArray<uint8> CodebookData = SerializeCodebook();
410 Объявляет — FBlake3 Hasher;
411 Вызывает Hasher.Update(CodebookData.GetData(), CodebookData.Num())
412 Объявляет — FBlake3Hash Hash = Hasher.Finalize();
415 Записывает в CachedCodebookHash значение FIoHash(Hash)
416 Записывает в bCodebookHashCached значение true
417 Возвращает CachedCodebookHash
```

<a id="sym-321923"></a>

## UE::SemanticSearch::FPQVectorIndex::DeserializeCodebook

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/VectorIndex/PQVectorIndex.cpp, строка 420 · function

```
TUniquePtr<FPQVectorIndex> UE::SemanticSearch::FPQVectorIndex::DeserializeCodebook(TConstArrayView<uint8> Data,int32 ExpectedDimension)
```

AST · строки 420–443

```
422 Объявляет — faiss::VectorIOReader Reader;
423 Вызывает Reader.data.assign(Data.GetData(), Data.GetData() + Data.Num())
425 Объявляет — faiss::ProductQuantizer* PQ = faiss::read_ProductQuantizer(&Reader);
426 Если (!PQ || static_cast<int32>(PQ->d) != ExpectedDimension)
428   Операция — delete PQ
429   Возвращает nullptr
432 Объявляет — const int32 LoadedM = static_cast<int32>(PQ->M);
433 Объявляет — const int32 LoadedNBits = static_cast<int32>(PQ->nbits);
434 Объявляет — const int32 LoadedSubvectorSize = ExpectedDimension / LoadedM;
436 Объявляет — faiss::IndexPQ* PQIndex = new faiss::IndexPQ(ExpectedDimension, LoadedM, LoadedNBits);
437 Записывает в PQIndex->pq значение std::move(*PQ)
438 Записывает в PQIndex->is_trained значение true
439 Операция — delete PQ
441 Объявляет — faiss::IndexIDMap2* IDMapIndex = new faiss::IndexIDMap2(PQIndex);
442 Возвращает TUniquePtr<FPQVectorIndex>(new FPQVectorIndex(ExpectedDimension, LoadedSubvectorSize, LoadedNBits, IDMapIndex))
```

<a id="sym-321924"></a>

## UE::SemanticSearch::FPQVectorIndex::Deserialize

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/VectorIndex/PQVectorIndex.cpp, строка 445 · function

```
TUniquePtr<FPQVectorIndex> UE::SemanticSearch::FPQVectorIndex::Deserialize(TConstArrayView<uint8> Data,int32 ExpectedDimension)
```

AST · строки 445–466

```
447 Объявляет — faiss::VectorIOReader Reader;
448 Вызывает Reader.data.assign(Data.GetData(), Data.GetData() + Data.Num())
450 Объявляет — faiss::Index* LoadedIndex = faiss::read_index(&Reader);
451 Если (!LoadedIndex || LoadedIndex->d != ExpectedDimension)
453   Операция — delete LoadedIndex
454   Возвращает nullptr
457 Объявляет — faiss::IndexIDMap2* IDMapIndex = static_cast<faiss::IndexIDMap2*>(LoadedIndex);
458 Вызывает IDMapIndex->construct_rev_map()
460 Объявляет — faiss::IndexPQ* PQIndex = static_cast<faiss::IndexPQ*>(IDMapIndex->index);
461 Объявляет — const int32 LoadedM = static_cast<int32>(PQIndex->pq.M);
462 Объявляет — const int32 LoadedNBits = static_cast<int32>(PQIndex->pq.nbits);
463 Объявляет — const int32 LoadedSubvectorSize = ExpectedDimension / LoadedM;
465 Возвращает TUniquePtr<FPQVectorIndex>(new FPQVectorIndex(ExpectedDimension, LoadedSubvectorSize, LoadedNBits, IDMapIndex))
```

<a id="sym-321925"></a>

## UE::SemanticSearch::FPQVectorIndex::FPQVectorIndex

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/VectorIndex/PQVectorIndex.h, строка 31 · prototype

```
UE::SemanticSearch::FPQVectorIndex::FPQVectorIndex(int32 InDimension,int32 InSubvectorSize=8,int32 InNBits=8)
```

[Разбор связанной реализации](symbols-0322.md#sym-321902)

<a id="sym-321926"></a>

## UE::SemanticSearch::FPQVectorIndex::FPQVectorIndex

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/VectorIndex/PQVectorIndex.h, строка 34 · prototype

```
UE::SemanticSearch::FPQVectorIndex::FPQVectorIndex(const FPQVectorIndex &)
```

Явное объявление · строки 34–34

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-321927"></a>

## UE::SemanticSearch::FPQVectorIndex::operator =

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/VectorIndex/PQVectorIndex.h, строка 35 · prototype

```
FPQVectorIndex & UE::SemanticSearch::FPQVectorIndex::operator =(const FPQVectorIndex &)
```

Явное объявление · строки 35–35

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-321928"></a>

## UE::SemanticSearch::FPQVectorIndex::Train

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/VectorIndex/PQVectorIndex.h, строка 38 · prototype

```
void UE::SemanticSearch::FPQVectorIndex::Train(TConstArrayView<float> Vectors,int64 NumVectors)
```

[Разбор связанной реализации](symbols-0322.md#sym-321905)

Комментарий исходника

```
IVectorIndex batch overrides
```

<a id="sym-321929"></a>

## UE::SemanticSearch::FPQVectorIndex::IsTrained

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/VectorIndex/PQVectorIndex.h, строка 39 · prototype

```
bool UE::SemanticSearch::FPQVectorIndex::IsTrained() const
```

[Разбор связанной реализации](symbols-0322.md#sym-321906)

<a id="sym-321930"></a>

## UE::SemanticSearch::FPQVectorIndex::Add

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/VectorIndex/PQVectorIndex.h, строка 40 · prototype

```
void UE::SemanticSearch::FPQVectorIndex::Add(TConstArrayView<int64> IDs,TConstArrayView<float> Vectors)
```

[Разбор связанной реализации](symbols-0322.md#sym-321907)

<a id="sym-321931"></a>

## UE::SemanticSearch::FPQVectorIndex::Remove

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/VectorIndex/PQVectorIndex.h, строка 41 · prototype

```
void UE::SemanticSearch::FPQVectorIndex::Remove(TConstArrayView<int64> IDs)
```

[Разбор связанной реализации](symbols-0322.md#sym-321908)

<a id="sym-321932"></a>

## UE::SemanticSearch::FPQVectorIndex::Search

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/VectorIndex/PQVectorIndex.h, строка 42 · prototype

```
void UE::SemanticSearch::FPQVectorIndex::Search(TConstArrayView<float> QueryVector,int32 K,const TSharedRef<const TArray<int64>> & IDFilter,float DistanceCutoff,TArray<uint32> & Scratch,FGraphEventRef IndexReadCompleteEvent,TFunction<void (TArray<FSearchResult> &&)> Continuation) const
```

[Разбор связанной реализации](symbols-0322.md#sym-321914)

<a id="sym-321933"></a>

## UE::SemanticSearch::FPQVectorIndex::GetCount

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/VectorIndex/PQVectorIndex.h, строка 50 · prototype

```
int64 UE::SemanticSearch::FPQVectorIndex::GetCount() const
```

[Разбор связанной реализации](symbols-0322.md#sym-321919)

<a id="sym-321934"></a>

## UE::SemanticSearch::FPQVectorIndex::GetDimension

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/VectorIndex/PQVectorIndex.h, строка 51 · function

```
int32 UE::SemanticSearch::FPQVectorIndex::GetDimension() const
```

AST · строки 51–51

```
51 Возвращает Dimension
```

<a id="sym-321935"></a>

## UE::SemanticSearch::FPQVectorIndex::Serialize

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/VectorIndex/PQVectorIndex.h, строка 52 · prototype

```
TArray<uint8> UE::SemanticSearch::FPQVectorIndex::Serialize() const
```

[Разбор связанной реализации](symbols-0322.md#sym-321920)

<a id="sym-321936"></a>

## UE::SemanticSearch::FPQVectorIndex::Quantize

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/VectorIndex/PQVectorIndex.h, строка 53 · prototype

```
TArray<uint8> UE::SemanticSearch::FPQVectorIndex::Quantize(TConstArrayView<float> Vectors,int64 NumVectors) const
```

[Разбор связанной реализации](symbols-0322.md#sym-321918)

<a id="sym-321937"></a>

## UE::SemanticSearch::FPQVectorIndex::AddQuantized

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/VectorIndex/PQVectorIndex.h, строка 54 · prototype

```
void UE::SemanticSearch::FPQVectorIndex::AddQuantized(TConstArrayView<int64> IDs,TConstArrayView<uint8> Codes)
```

[Разбор связанной реализации](symbols-0322.md#sym-321909)

<a id="sym-321938"></a>

## UE::SemanticSearch::FPQVectorIndex::Contains

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/VectorIndex/PQVectorIndex.h, строка 55 · prototype

```
bool UE::SemanticSearch::FPQVectorIndex::Contains(int64 ID) const
```

[Разбор связанной реализации](symbols-0322.md#sym-321910)

<a id="sym-321939"></a>

## UE::SemanticSearch::FPQVectorIndex::TryGetEmbedding

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/VectorIndex/PQVectorIndex.h, строка 56 · prototype

```
bool UE::SemanticSearch::FPQVectorIndex::TryGetEmbedding(int64 ID,TArray<float> & OutEmbedding) const
```

[Разбор связанной реализации](symbols-0322.md#sym-321911)

<a id="sym-321940"></a>

## UE::SemanticSearch::FPQVectorIndex::Update

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/VectorIndex/PQVectorIndex.h, строка 57 · prototype

```
bool UE::SemanticSearch::FPQVectorIndex::Update(int64 OldID,int64 NewID)
```

[Разбор связанной реализации](symbols-0322.md#sym-321912)

<a id="sym-321941"></a>

## UE::SemanticSearch::FPQVectorIndex::EstimateMemoryBytes

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/VectorIndex/PQVectorIndex.h, строка 58 · prototype

```
int64 UE::SemanticSearch::FPQVectorIndex::EstimateMemoryBytes() const
```

[Разбор связанной реализации](symbols-0322.md#sym-321913)

<a id="sym-321942"></a>

## UE::SemanticSearch::FPQVectorIndex::GetNumSubquantizers

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/VectorIndex/PQVectorIndex.h, строка 60 · function

```
int32 UE::SemanticSearch::FPQVectorIndex::GetNumSubquantizers() const
```

AST · строки 60–60

```
60 Возвращает NumSubquantizers
```

<a id="sym-321943"></a>

## UE::SemanticSearch::FPQVectorIndex::GetSubvectorSize

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/VectorIndex/PQVectorIndex.h, строка 63 · function

```
int32 UE::SemanticSearch::FPQVectorIndex::GetSubvectorSize() const
```

AST · строки 63–63

```
63 Возвращает SubvectorSize
```

<a id="sym-321944"></a>

## UE::SemanticSearch::FPQVectorIndex::GetNBits

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/VectorIndex/PQVectorIndex.h, строка 66 · function

```
int32 UE::SemanticSearch::FPQVectorIndex::GetNBits() const
```

AST · строки 66–66

```
66 Возвращает NBits
```

<a id="sym-321945"></a>

## UE::SemanticSearch::FPQVectorIndex::SerializeCodebook

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/VectorIndex/PQVectorIndex.h, строка 69 · prototype

```
TArray<uint8> UE::SemanticSearch::FPQVectorIndex::SerializeCodebook() const
```

[Разбор связанной реализации](symbols-0322.md#sym-321921)

Комментарий исходника

```
IQuantizedVectorIndex overrides
```

<a id="sym-321946"></a>

## UE::SemanticSearch::FPQVectorIndex::GetCodebookHash

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/VectorIndex/PQVectorIndex.h, строка 70 · prototype

```
FIoHash UE::SemanticSearch::FPQVectorIndex::GetCodebookHash() const
```

[Разбор связанной реализации](symbols-0322.md#sym-321922)

<a id="sym-321947"></a>

## UE::SemanticSearch::FPQVectorIndex::DeserializeCodebook

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/VectorIndex/PQVectorIndex.h, строка 73 · prototype

```
TUniquePtr<FPQVectorIndex> UE::SemanticSearch::FPQVectorIndex::DeserializeCodebook(TConstArrayView<uint8> Data,int32 ExpectedDimension)
```

[Разбор связанной реализации](symbols-0322.md#sym-321923)

Комментарий исходника

```
Create a trained empty index from a serialized codebook.
```

<a id="sym-321948"></a>

## UE::SemanticSearch::FPQVectorIndex::Deserialize

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/VectorIndex/PQVectorIndex.h, строка 76 · prototype

```
TUniquePtr<FPQVectorIndex> UE::SemanticSearch::FPQVectorIndex::Deserialize(TConstArrayView<uint8> Data,int32 ExpectedDimension)
```

[Разбор связанной реализации](symbols-0322.md#sym-321924)

Комментарий исходника

```
Deserialize a full index.
```

<a id="sym-321949"></a>

## UE::SemanticSearch::FPQVectorIndex::FPQVectorIndex

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/VectorIndex/PQVectorIndex.h, строка 79 · prototype

```
UE::SemanticSearch::FPQVectorIndex::FPQVectorIndex(int32 InDimension,int32 InSubvectorSize,int32 InNBits,faiss::IndexIDMap2 * InIndex)
```

[Разбор связанной реализации](symbols-0322.md#sym-321903)

<a id="sym-321950"></a>

## UE::SemanticSearch::CreateVectorIndex

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/VectorIndex/VectorIndexFactory.cpp, строка 12 · function

```
TSharedPtr<IVectorIndex> UE::SemanticSearch::CreateVectorIndex(ESemanticSearchIndexType Type,int32 Dimension,const USemanticSearchSettings * Settings)
```

AST · строки 12–31

```
14 Если (Dimension <= 0)
16   Возвращает nullptr
18 Выбор ветви — switch (Type)
20   Ветка ESemanticSearchIndexType::PQ
22     Объявляет — const int32 SubvectorSize = Settings ? Settings->PQSubvectorSize : 8;
23     Объявляет — const int32 NBits = Settings ? Settings->PQNBits : 8;
24     Возвращает MakeShared<FPQVectorIndex>(Dimension, SubvectorSize, NBits)
27   Ветка ESemanticSearchIndexType::Flat
28   Ветка default
29     Возвращает MakeShared<FFlatVectorIndex>(Dimension)
```

<a id="sym-321951"></a>

## UE::SemanticSearch::DeserializeVectorIndex

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/VectorIndex/VectorIndexFactory.cpp, строка 33 · function

```
TSharedPtr<IVectorIndex> UE::SemanticSearch::DeserializeVectorIndex(ESemanticSearchIndexType Type,TConstArrayView<uint8> Data,int32 Dimension)
```

AST · строки 33–47

```
35 Выбор ветви — switch (Type)
37   Ветка ESemanticSearchIndexType::PQ
38     Возвращает TSharedPtr<IVectorIndex>(FPQVectorIndex::Deserialize(Data, Dimension).Release())
40   Ветка ESemanticSearchIndexType::Flat
41     Возвращает TSharedPtr<IVectorIndex>(FFlatVectorIndex::Deserialize(Data, Dimension).Release())
43   Ветка default
44     Вызывает UE_LOGF(LogSemanticSearch, Warning, "DeserializeVectorIndex: unsupported index type %d", static_cast<uint8>(Type))
45     Возвращает nullptr
```

<a id="sym-321952"></a>

## UE::SemanticSearch::DeserializeCodebook

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/VectorIndex/VectorIndexFactory.cpp, строка 49 · function

```
TSharedPtr<IVectorIndex> UE::SemanticSearch::DeserializeCodebook(ESemanticSearchIndexType Type,TConstArrayView<uint8> Data,int32 Dimension)
```

AST · строки 49–63

```
51 Выбор ветви — switch (Type)
53   Ветка ESemanticSearchIndexType::PQ
54     Возвращает TSharedPtr<IVectorIndex>(FPQVectorIndex::DeserializeCodebook(Data, Dimension).Release())
56   Ветка ESemanticSearchIndexType::Flat
57     Возвращает nullptr
59   Ветка default
60     Вызывает UE_LOGF(LogSemanticSearch, Warning, "DeserializeCodebook: unsupported index type %d", static_cast<uint8>(Type))
61     Возвращает nullptr
```

<a id="sym-321953"></a>

## UE::SemanticSearch::GetCodebookFilename

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/VectorIndex/VectorIndexFactory.cpp, строка 65 · function

```
FString UE::SemanticSearch::GetCodebookFilename(ESemanticSearchIndexType Type)
```

AST · строки 65–76

```
67 Выбор ветви — switch (Type)
69   Ветка ESemanticSearchIndexType::PQ
70     Возвращает TEXT("PQCodebook.bin")
72   Ветка ESemanticSearchIndexType::Flat
73   Ветка default
74     Возвращает FString()
```

<a id="sym-321954"></a>

## UE::SemanticSearch::CreateVectorIndex

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/VectorIndex/VectorIndexFactory.h, строка 13 · prototype

```
TSharedPtr<IVectorIndex> UE::SemanticSearch::CreateVectorIndex(ESemanticSearchIndexType Type,int32 Dimension,const USemanticSearchSettings * Settings)
```

[Разбор связанной реализации](symbols-0322.md#sym-321950)

Комментарий исходника

```
Create a fresh vector index for the given type. Quantized types start untrained.
```

<a id="sym-321955"></a>

## UE::SemanticSearch::DeserializeVectorIndex

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/VectorIndex/VectorIndexFactory.h, строка 16 · prototype

```
TSharedPtr<IVectorIndex> UE::SemanticSearch::DeserializeVectorIndex(ESemanticSearchIndexType Type,TConstArrayView<uint8> Data,int32 Dimension)
```

[Разбор связанной реализации](symbols-0322.md#sym-321951)

Комментарий исходника

```
Deserialize a full index (with vectors) from bytes. Returns nullptr on failure.
```

<a id="sym-321956"></a>

## UE::SemanticSearch::DeserializeCodebook

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/VectorIndex/VectorIndexFactory.h, строка 19 · prototype

```
TSharedPtr<IVectorIndex> UE::SemanticSearch::DeserializeCodebook(ESemanticSearchIndexType Type,TConstArrayView<uint8> Data,int32 Dimension)
```

[Разбор связанной реализации](symbols-0322.md#sym-321952)

Комментарий исходника

```
Deserialize a trained-but-empty codebook. Returns nullptr for Flat or on failure.
```

<a id="sym-321957"></a>

## UE::SemanticSearch::GetCodebookFilename

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Private/VectorIndex/VectorIndexFactory.h, строка 22 · prototype

```
FString UE::SemanticSearch::GetCodebookFilename(ESemanticSearchIndexType Type)
```

[Разбор связанной реализации](symbols-0322.md#sym-321953)

Комментарий исходника

```
Get the codebook filename for an index type (e.g. "PQCodebook.bin"). Returns empty for types without codebooks.
```

<a id="sym-321958"></a>

## UE::SemanticSearch::FAssetProcessorManager::Get

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Public/AssetProcessorManager.h, строка 56 · prototype

```
FAssetProcessorManager & UE::SemanticSearch::FAssetProcessorManager::Get()
```

[Разбор связанной реализации](symbols-0322.md#sym-321336)

<a id="sym-321959"></a>

## UE::SemanticSearch::FAssetProcessorManager::GetCaptionData

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Public/AssetProcessorManager.h, строка 58 · prototype

```
bool UE::SemanticSearch::FAssetProcessorManager::GetCaptionData(const FAssetData & InAssetData,TUniqueFunction<void (FAssetCaptionResult &&,FString &&,EAssetIndexFailureReason)> && InOnDataAvailable)
```

[Разбор связанной реализации](symbols-0322.md#sym-321352)

<a id="sym-321960"></a>

## UE::SemanticSearch::FAssetProcessorManager::GetEmbeddingData

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Public/AssetProcessorManager.h, строка 59 · prototype

```
bool UE::SemanticSearch::FAssetProcessorManager::GetEmbeddingData(const FAssetData & InAssetData,TUniqueFunction<void (FAssetEmbeddingResult &&,FString &&,EAssetIndexFailureReason)> && InOnDataAvailable,bool bBuildOnMiss=true)
```

[Разбор связанной реализации](symbols-0322.md#sym-321358)

<a id="sym-321961"></a>

## UE::SemanticSearch::FAssetProcessorManager::GetQuantizedEmbeddingData

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Public/AssetProcessorManager.h, строка 60 · prototype

```
bool UE::SemanticSearch::FAssetProcessorManager::GetQuantizedEmbeddingData(const FAssetData & InAssetData,const FIoHash & CodebookHash,TUniqueFunction<void (FAssetQuantizedEmbeddingResult &&,FString &&,EAssetIndexFailureReason)> && InOnDataAvailable,bool bBuildOnMiss=true)
```

[Разбор связанной реализации](symbols-0322.md#sym-321355)

<a id="sym-321962"></a>

## UE::SemanticSearch::FAssetProcessorManager::GetIndexingData

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Public/AssetProcessorManager.h, строка 67 · prototype

```
bool UE::SemanticSearch::FAssetProcessorManager::GetIndexingData(const FAssetData & InAssetData,TUniqueFunction<void (FAssetIndexingResult &&,FString &&,EAssetIndexFailureReason)> && InOnDataAvailable,bool bBuildOnMiss=true)
```

[Разбор связанной реализации](symbols-0322.md#sym-321366)

Комментарий исходника

```
Fetch caption + float embedding in a single call (both DDC requests issued in parallel).
The callback fires once, after both have completed. Reason classifies any failure.
```

<a id="sym-321963"></a>

## UE::SemanticSearch::FAssetProcessorManager::GetQuantizedIndexingData

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Public/AssetProcessorManager.h, строка 74 · prototype

```
bool UE::SemanticSearch::FAssetProcessorManager::GetQuantizedIndexingData(const FAssetData & InAssetData,const FIoHash & CodebookHash,TUniqueFunction<void (FAssetIndexingResult &&,FString &&,EAssetIndexFailureReason)> && InOnDataAvailable,bool bBuildOnMiss=true)
```

[Разбор связанной реализации](symbols-0322.md#sym-321369)

Комментарий исходника

```
Fetch caption + quantized codes in a single call (both DDC requests issued in parallel).
The callback fires once, after both have completed. Reason classifies any failure.
```

<a id="sym-321964"></a>

## UE::SemanticSearch::FAssetProcessorManager::BatchGetIndexingData

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Public/AssetProcessorManager.h, строка 82 · prototype

```
void UE::SemanticSearch::FAssetProcessorManager::BatchGetIndexingData(TConstArrayView<FAssetData> Assets,TFunction<void (const FAssetData & Asset,FAssetIndexingResult &&,FString &&,EAssetIndexFailureReason)> OnAssetResult,bool bBuildOnMiss=true)
```

[Разбор связанной реализации](symbols-0322.md#sym-321373)

Комментарий исходника

```
Batch-fetch indexing data for multiple assets in a single DDC Get() call.
On cache hit, the per-asset callback fires with the result.
On cache miss, falls back to per-asset BuildDerivedData().
```

<a id="sym-321965"></a>

## UE::SemanticSearch::FAssetProcessorManager::BatchGetQuantizedIndexingData

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Public/AssetProcessorManager.h, строка 88 · prototype

```
void UE::SemanticSearch::FAssetProcessorManager::BatchGetQuantizedIndexingData(TConstArrayView<FAssetData> Assets,const FIoHash & CodebookHash,TFunction<void (const FAssetData & Asset,FAssetIndexingResult &&,FString &&,EAssetIndexFailureReason)> OnAssetResult,bool bBuildOnMiss=true)
```

[Разбор связанной реализации](symbols-0322.md#sym-321377)

Комментарий исходника

```
Same as BatchGetIndexingData but for the quantized path.
```

<a id="sym-321966"></a>

## UE::SemanticSearch::FAssetProcessorManager::CancelAllTasks

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Public/AssetProcessorManager.h, строка 95 · prototype

```
void UE::SemanticSearch::FAssetProcessorManager::CancelAllTasks()
```

[Разбор связанной реализации](symbols-0322.md#sym-321346)

Комментарий исходника

```
Cancel all in-flight build tasks and clear the jobs map.
```

<a id="sym-321967"></a>

## UE::SemanticSearch::FAssetProcessorManager::GetProcessorForAsset

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Public/AssetProcessorManager.h, строка 98 · prototype

```
TSharedPtr<IAssetProcessor> UE::SemanticSearch::FAssetProcessorManager::GetProcessorForAsset(const FAssetData & InAssetData) const
```

[Разбор связанной реализации](symbols-0322.md#sym-321339)

Комментарий исходника

```
Returns the processor for the asset's class. May return null.
```

<a id="sym-321968"></a>

## UE::SemanticSearch::FAssetProcessorManager::GetSupportedClassNames

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Public/AssetProcessorManager.h, строка 103 · prototype

```
TSet<FName> UE::SemanticSearch::FAssetProcessorManager::GetSupportedClassNames() const
```

[Разбор связанной реализации](symbols-0322.md#sym-321340)

Комментарий исходника

```
Returns short class names of every asset class currently handled by a registered processor,
 including derived subclasses populated via PopulateChildClassesCache.
```

<a id="sym-321969"></a>

## UE::SemanticSearch::FAssetProcessorManager::GetSupportedAssetCount

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Public/AssetProcessorManager.h, строка 106 · prototype

```
int32 UE::SemanticSearch::FAssetProcessorManager::GetSupportedAssetCount() const
```

[Разбор связанной реализации](symbols-0322.md#sym-321341)

Комментарий исходника

```
Returns the total number of supported assets in indexed folders. Cached; invalidated on asset registry changes.
```

<a id="sym-321970"></a>

## UE::SemanticSearch::FAssetProcessorManager::InvalidateSupportedAssetCount

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Public/AssetProcessorManager.h, строка 109 · prototype

```
void UE::SemanticSearch::FAssetProcessorManager::InvalidateSupportedAssetCount()
```

[Разбор связанной реализации](symbols-0322.md#sym-321343)

Комментарий исходника

```
Force-invalidate the supported asset count cache (e.g. when IndexedPaths changes).
```

<a id="sym-321971"></a>

## UE::SemanticSearch::FAssetProcessorManager::ClearBuildCache

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Public/AssetProcessorManager.h, строка 112 · prototype

```
void UE::SemanticSearch::FAssetProcessorManager::ClearBuildCache()
```

[Разбор связанной реализации](symbols-0322.md#sym-321344)

Комментарий исходника

```
Clear all cached build tasks. Necessary before re-indexing to ensure fresh DDC lookups.
```

<a id="sym-321972"></a>

## UE::SemanticSearch::FAssetProcessorManager::RegisterAssetProcessor

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Public/AssetProcessorManager.h, строка 115 · prototype

```
void UE::SemanticSearch::FAssetProcessorManager::RegisterAssetProcessor()
```

[Разбор связанной реализации](symbols-0322.md#sym-321985)

<a id="sym-321973"></a>

## UE::SemanticSearch::FAssetProcessorManager::UnregisterAssetProcessor

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Public/AssetProcessorManager.h, строка 118 · prototype

```
void UE::SemanticSearch::FAssetProcessorManager::UnregisterAssetProcessor()
```

[Разбор связанной реализации](symbols-0322.md#sym-321986)

<a id="sym-321974"></a>

## UE::SemanticSearch::FAssetProcessorManager::FAssetProcessorManager

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Public/AssetProcessorManager.h, строка 122 · prototype

```
UE::SemanticSearch::FAssetProcessorManager::FAssetProcessorManager()
```

[Разбор связанной реализации](symbols-0322.md#sym-321337)

<a id="sym-321975"></a>

## UE::SemanticSearch::FAssetProcessorManager::~FAssetProcessorManager

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Public/AssetProcessorManager.h, строка 123 · prototype

```
UE::SemanticSearch::FAssetProcessorManager::~FAssetProcessorManager()
```

[Разбор связанной реализации](symbols-0322.md#sym-321338)

<a id="sym-321976"></a>

## UE::SemanticSearch::FAssetProcessorManager::RegisterAssetProcessor

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Public/AssetProcessorManager.h, строка 125 · prototype

```
void UE::SemanticSearch::FAssetProcessorManager::RegisterAssetProcessor(TSharedRef<IAssetProcessor> && AssetProcessor)
```

[Разбор связанной реализации](symbols-0322.md#sym-321381)

<a id="sym-321977"></a>

## UE::SemanticSearch::FAssetProcessorManager::UnregisterAssetProcessor

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Public/AssetProcessorManager.h, строка 126 · prototype

```
void UE::SemanticSearch::FAssetProcessorManager::UnregisterAssetProcessor(UClass & Class)
```

[Разбор связанной реализации](symbols-0322.md#sym-321382)

<a id="sym-321978"></a>

## UE::SemanticSearch::FAssetProcessorManager::PopulateChildClassesCache

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Public/AssetProcessorManager.h, строка 127 · prototype

```
void UE::SemanticSearch::FAssetProcessorManager::PopulateChildClassesCache(UClass & Class,TSharedPtr<IAssetProcessor> Processor)
```

[Разбор связанной реализации](symbols-0322.md#sym-321383)

<a id="sym-321979"></a>

## UE::SemanticSearch::FAssetProcessorManager::ComputeSupportedAssetCount

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Public/AssetProcessorManager.h, строка 128 · prototype

```
int32 UE::SemanticSearch::FAssetProcessorManager::ComputeSupportedAssetCount() const
```

[Разбор связанной реализации](symbols-0322.md#sym-321345)

<a id="sym-321980"></a>

## UE::SemanticSearch::FAssetProcessorManager::InvalidateSupportedAssetCount

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Public/AssetProcessorManager.h, строка 129 · prototype

```
void UE::SemanticSearch::FAssetProcessorManager::InvalidateSupportedAssetCount(const FAssetData &)
```

[Разбор связанной реализации](symbols-0322.md#sym-321342)

<a id="sym-321981"></a>

## UE::SemanticSearch::FAssetProcessorManager::GetOrCreateTask

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Public/AssetProcessorManager.h, строка 131 · prototype

```
bool UE::SemanticSearch::FAssetProcessorManager::GetOrCreateTask(const FAssetData & InAssetData,TFunctionRef<void (const TSharedRef<Private::FSemanticSearchBuildCacheTask> &)> InApply)
```

[Разбор связанной реализации](symbols-0322.md#sym-321350)

<a id="sym-321982"></a>

## UE::SemanticSearch::FAssetProcessorManager::OnObjectsReinstanced

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Public/AssetProcessorManager.h, строка 133 · prototype

```
void UE::SemanticSearch::FAssetProcessorManager::OnObjectsReinstanced(const TMap<UObject *,UObject * > & InReplacementObjects)
```

[Разбор связанной реализации](symbols-0322.md#sym-321384)

<a id="sym-321983"></a>

## UE::SemanticSearch::FAssetProcessorManager::OnModuleUnloaded

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Public/AssetProcessorManager.h, строка 134 · prototype

```
void UE::SemanticSearch::FAssetProcessorManager::OnModuleUnloaded(TConstArrayView<UPackage * > UnloadingPackages)
```

[Разбор связанной реализации](symbols-0322.md#sym-321385)

<a id="sym-321984"></a>

## UE::SemanticSearch::FAssetProcessorManager::OnHotReloadComplete

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Public/AssetProcessorManager.h, строка 135 · prototype

```
void UE::SemanticSearch::FAssetProcessorManager::OnHotReloadComplete()
```

[Разбор связанной реализации](symbols-0322.md#sym-321386)

<a id="sym-321985"></a>

## UE::SemanticSearch::FAssetProcessorManager::RegisterAssetProcessor

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Public/AssetProcessorManager.h, строка 151 · function

```
void UE::SemanticSearch::FAssetProcessorManager::RegisterAssetProcessor()
```

AST · строки 151–155

```
153 Операция — static_assert(TIsDerivedFrom<FAssetProcessor, IAssetProcessor>::Value, "Asset Processors must derive from IAssetProcessor");
154 Вызывает RegisterAssetProcessor(MakeShared<FAssetProcessor>())
```

<a id="sym-321986"></a>

## UE::SemanticSearch::FAssetProcessorManager::UnregisterAssetProcessor

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Public/AssetProcessorManager.h, строка 158 · function

```
void UE::SemanticSearch::FAssetProcessorManager::UnregisterAssetProcessor()
```

AST · строки 158–163

```
160 Операция — static_assert(TIsDerivedFrom<FAssetProcessor, IAssetProcessor>::Value, "Asset Processors must derive from IAssetProcessor");
161 Объявляет — FAssetProcessor AssetProcessor;
162 Вызывает UnregisterAssetProcessor(AssetProcessor.GetSupportedClass())
```

<a id="sym-321987"></a>

## UE::SemanticSearch::IsPreProcessorFailure

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Public/HybridSearchIndex.h, строка 45 · function

```
bool UE::SemanticSearch::IsPreProcessorFailure(EAssetIndexFailureReason Reason)
```

Результат определяет оператор == для левого операнда Reason и правого операнда EAssetIndexFailureReason::PreProcessor.

AST · строки 45–48

```
47 Возвращает Reason == EAssetIndexFailureReason::PreProcessor
```

<a id="sym-321988"></a>

## UE::SemanticSearch::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Public/HybridSearchIndex.h, строка 72 · prototype

```
UE::SemanticSearch::DECLARE_MULTICAST_DELEGATE_OneParam(FOnIndexChanged,bool)
```

Явное объявление · строки 72–72

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnIndexChanged,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-321989"></a>

## UE::SemanticSearch::FHybridSearchIndex::Get

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Public/HybridSearchIndex.h, строка 87 · prototype

```
FHybridSearchIndex & UE::SemanticSearch::FHybridSearchIndex::Get()
```

[Разбор связанной реализации](symbols-0322.md#sym-321494)

<a id="sym-321990"></a>

## UE::SemanticSearch::FHybridSearchIndex::StartCommandQueue

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Public/HybridSearchIndex.h, строка 92 · prototype

```
void UE::SemanticSearch::FHybridSearchIndex::StartCommandQueue()
```

[Разбор связанной реализации](symbols-0322.md#sym-321497)

Комментарий исходника

```
Start the background consumer thread.
```

<a id="sym-321991"></a>

## UE::SemanticSearch::FHybridSearchIndex::StopCommandQueue

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Public/HybridSearchIndex.h, строка 95 · prototype

```
void UE::SemanticSearch::FHybridSearchIndex::StopCommandQueue()
```

[Разбор связанной реализации](symbols-0322.md#sym-321498)

Комментарий исходника

```
Stop the background consumer thread and join.
```

<a id="sym-321992"></a>

## UE::SemanticSearch::FHybridSearchIndex::DiscardPendingMutations

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Public/HybridSearchIndex.h, строка 98 · prototype

```
void UE::SemanticSearch::FHybridSearchIndex::DiscardPendingMutations()
```

[Разбор связанной реализации](symbols-0322.md#sym-321518)

Комментарий исходника

```
Discard all pending mutations (used during cancel).
```

<a id="sym-321993"></a>

## UE::SemanticSearch::FHybridSearchIndex::Add

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Public/HybridSearchIndex.h, строка 103 · prototype

```
void UE::SemanticSearch::FHybridSearchIndex::Add(FAssetData Asset,TArray<float> Embedding,FString Caption,TArray<FString> Keywords,uint32 IndexId)
```

[Разбор связанной реализации](symbols-0322.md#sym-321501)

Комментарий исходника

```
Add a single asset to both indices. Lazily creates vector index on first call.
```

<a id="sym-321994"></a>

## UE::SemanticSearch::FHybridSearchIndex::AddQuantized

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Public/HybridSearchIndex.h, строка 107 · prototype

```
void UE::SemanticSearch::FHybridSearchIndex::AddQuantized(FAssetData Asset,TArray<uint8> QuantizedCodes,FString Caption,TArray<FString> Keywords,uint32 IndexId)
```

[Разбор связанной реализации](symbols-0322.md#sym-321502)

Комментарий исходника

```
Add a single asset using pre-quantized codes (no float embedding).
```

<a id="sym-321995"></a>

## UE::SemanticSearch::FHybridSearchIndex::MarkFailed

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Public/HybridSearchIndex.h, строка 115 · prototype

```
void UE::SemanticSearch::FHybridSearchIndex::MarkFailed(int64 AssetId,EAssetIndexFailureReason Reason,uint32 IndexId)
```

[Разбор связанной реализации](symbols-0322.md#sym-321503)

Комментарий исходника

```
Record that an asset failed to index. The reason decides which bucket it lands in:
- EAssetIndexFailureReason::PreProcessor  → permanent bucket (persisted; not auto-retried).
- EAssetIndexFailureReason::Provider      → retryable bucket (in-session; cleared by "Retry failed").
```

<a id="sym-321996"></a>

## UE::SemanticSearch::FHybridSearchIndex::ClearFailedState

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Public/HybridSearchIndex.h, строка 118 · prototype

```
void UE::SemanticSearch::FHybridSearchIndex::ClearFailedState(int64 AssetId)
```

[Разбор связанной реализации](symbols-0322.md#sym-321504)

Комментарий исходника

```
Remove an asset ID from both failed sets. Used by the retry button.
```

<a id="sym-321997"></a>

## UE::SemanticSearch::FHybridSearchIndex::PurgePreProcessorFailedNotIn

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Public/HybridSearchIndex.h, строка 125 · prototype

```
void UE::SemanticSearch::FHybridSearchIndex::PurgePreProcessorFailedNotIn(TSet<int64> ValidIDs)
```

[Разбор связанной реализации](symbols-0322.md#sym-321505)

Комментарий исходника

```
Purge pre-processor-failed IDs that are not in the given set of currently-valid IDs.
Called after OnFilesLoaded to drop stale entries left over from deletions or re-saves
(where the DDC key changed and the old ID is no longer meaningful).
```

<a id="sym-321998"></a>

## UE::SemanticSearch::FHybridSearchIndex::Remove

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Public/HybridSearchIndex.h, строка 128 · prototype

```
void UE::SemanticSearch::FHybridSearchIndex::Remove(FAssetData Asset)
```

[Разбор связанной реализации](symbols-0322.md#sym-321506)

Комментарий исходника

```
Remove a single asset from both indices.
```

<a id="sym-321999"></a>

## UE::SemanticSearch::FHybridSearchIndex::RemoveByPath

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Public/HybridSearchIndex.h, строка 131 · prototype

```
void UE::SemanticSearch::FHybridSearchIndex::RemoveByPath(FString AssetPath)
```

[Разбор связанной реализации](symbols-0322.md#sym-321507)

Комментарий исходника

```
Remove by path string (for when the asset has already been deleted).
```

<a id="sym-322000"></a>

## UE::SemanticSearch::FHybridSearchIndex::RemoveById

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Public/HybridSearchIndex.h, строка 134 · prototype

```
void UE::SemanticSearch::FHybridSearchIndex::RemoveById(int64 AssetId)
```

[Разбор связанной реализации](symbols-0322.md#sym-321508)

Комментарий исходника

```
Remove by pre-computed ID.
```

