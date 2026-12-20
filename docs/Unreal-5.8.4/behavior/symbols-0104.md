# Записи 103001–104000

[По модулям](README.md) · [Предыдущий том](symbols-0103.md) · [Следующий том](symbols-0105.md)

<a id="sym-103001"></a>

## AudioModulationInsights::FDeactivateModulatorTraceMessage::GetCacheWriteHandler::__anonca3cf6390502

Plugins/AudioModulationInsights/Source/AudioModulationInsights/Private/Messages/AudioModulationTraceMessages.cpp, строка 75 · function

```
uint32 AudioModulationInsights::FDeactivateModulatorTraceMessage::GetCacheWriteHandler::__anonca3cf6390502()
```

Лямбда AST · строки 75–81

```
74 Захват лямбды — []
76 Возвращает Writer.DeclareEvent(ANSITEXTVIEW("Audio"), ANSITEXTVIEW("DeactivateModulatorTraceMessage")) .Field(ANSITEXTVIEW("DeviceId"), UE::Trace::ETraceWriterFieldType::Uint32) .Field(ANSITEXTVIEW("Timestamp"), UE::Trace::ETraceWriterFieldType::Uint64) .Field(ANSITEXTVIEW("ModulatorId"), UE::Trace::ETraceWriterFieldType::Uint32) .End()
```

<a id="sym-103002"></a>

## AudioModulationInsights::FDeactivateModulatorTraceMessage::GetCacheWriteHandler::__anonca3cf6390602

Plugins/AudioModulationInsights/Source/AudioModulationInsights/Private/Messages/AudioModulationTraceMessages.cpp, строка 83 · function

```
AudioModulationInsights::FDeactivateModulatorTraceMessage::GetCacheWriteHandler::__anonca3cf6390602()
```

Лямбда AST · строки 83–91

```
82 Захват лямбды — []
84 Объявляет — const FDeactivateModulatorTraceMessage& Msg = static_cast<const FDeactivateModulatorTraceMessage&>(BaseMsg);
86 Вызывает Writer.WriteEvent(EventId) .Field("DeviceId", Msg.DeviceId) .Field("Timestamp", TimestampCycles) .Field("ModulatorId", static_cast<uint32>(Msg.ModulatorId)) .End()
```

<a id="sym-103003"></a>

## AudioModulationInsights::FModulatorTraceMessageBase::FModulatorTraceMessageBase

Plugins/AudioModulationInsights/Source/AudioModulationInsights/Private/Messages/AudioModulationTraceMessages.h, строка 21 · prototype

```
AudioModulationInsights::FModulatorTraceMessageBase::FModulatorTraceMessageBase()
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-103004"></a>

## AudioModulationInsights::FModulatorTraceMessageBase::FModulatorTraceMessageBase

Plugins/AudioModulationInsights/Source/AudioModulationInsights/Private/Messages/AudioModulationTraceMessages.h, строка 22 · function

```
AudioModulationInsights::FModulatorTraceMessageBase::FModulatorTraceMessageBase(const UE::Trace::IAnalyzer::FOnEventContext & InContext)
```

AST · строки 22–28

```
24 Объявляет — const UE::Trace::IAnalyzer::FEventData& EventData = InContext.EventData;
25 Записывает в Timestamp значение InContext.EventTime.AsSeconds(EventData.GetValue<uint64>("Timestamp"))
26 Записывает в DeviceId значение static_cast<::Audio::FDeviceId>(EventData.GetValue<uint32>("DeviceId"))
27 Записывает в ModulatorId значение EventData.GetValue<FModulatorId>("ModulatorId")
```

<a id="sym-103005"></a>

## AudioModulationInsights::FModulatorTraceMessageBase::GetID

Plugins/AudioModulationInsights/Source/AudioModulationInsights/Private/Messages/AudioModulationTraceMessages.h, строка 31 · function

```
uint64 AudioModulationInsights::FModulatorTraceMessageBase::GetID() const
```

AST · строки 31–31

```
31 Возвращает ModulatorId
```

<a id="sym-103006"></a>

## AudioModulationInsights::FModulatorTraceMessageBase::GetSizeOf

Plugins/AudioModulationInsights/Source/AudioModulationInsights/Private/Messages/AudioModulationTraceMessages.h, строка 32 · function

```
uint32 AudioModulationInsights::FModulatorTraceMessageBase::GetSizeOf() const
```

Возвращает результат sizeof с аргументами FModulatorTraceMessageBase. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–32

```
32 Возвращает sizeof(FModulatorTraceMessageBase)
```

<a id="sym-103007"></a>

## AudioModulationInsights::FActivateModulatorTraceMessage::FActivateModulatorTraceMessage

Plugins/AudioModulationInsights/Source/AudioModulationInsights/Private/Messages/AudioModulationTraceMessages.h, строка 41 · prototype

```
AudioModulationInsights::FActivateModulatorTraceMessage::FActivateModulatorTraceMessage()
```

Явное объявление · строки 41–41

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-103008"></a>

## AudioModulationInsights::FActivateModulatorTraceMessage::FActivateModulatorTraceMessage

Plugins/AudioModulationInsights/Source/AudioModulationInsights/Private/Messages/AudioModulationTraceMessages.h, строка 42 · function

```
AudioModulationInsights::FActivateModulatorTraceMessage::FActivateModulatorTraceMessage(const UE::Trace::IAnalyzer::FOnEventContext & InContext)
```

AST · строки 42–47

```
42 Инициализирует — : FModulatorTraceMessageBase(InContext)
44 Объявляет — const UE::Trace::IAnalyzer::FEventData& EventData = InContext.EventData;
45 Записывает в ModulatorType значение EventData.GetValue<EModulatorTraceType>("ModulatorType")
46 Вызывает EventData.GetString("Name", ModulatorName)
```

<a id="sym-103009"></a>

## AudioModulationInsights::FActivateModulatorTraceMessage::GetSizeOf

Plugins/AudioModulationInsights/Source/AudioModulationInsights/Private/Messages/AudioModulationTraceMessages.h, строка 50 · function

```
uint32 AudioModulationInsights::FActivateModulatorTraceMessage::GetSizeOf() const
```

AST · строки 50–50

```
50 Возвращает (sizeof(FActivateModulatorTraceMessage) + ModulatorName.GetAllocatedSize())
```

<a id="sym-103010"></a>

## AudioModulationInsights::FActivateModulatorTraceMessage::GetMessageName

Plugins/AudioModulationInsights/Source/AudioModulationInsights/Private/Messages/AudioModulationTraceMessages.h, строка 51 · function

```
const FName AudioModulationInsights::FActivateModulatorTraceMessage::GetMessageName() const
```

AST · строки 51–51

```
51 Возвращает ModulatorTraceMessageNames::ActivateModulatorTraceMessage
```

<a id="sym-103011"></a>

## AudioModulationInsights::FActivateModulatorTraceMessage::GetCacheWriteHandler

Plugins/AudioModulationInsights/Source/AudioModulationInsights/Private/Messages/AudioModulationTraceMessages.h, строка 52 · prototype

```
UE::Audio::Insights::FCacheWriteHandler AudioModulationInsights::FActivateModulatorTraceMessage::GetCacheWriteHandler() const
```

[Разбор связанной реализации](symbols-0103.md#sym-102994)

<a id="sym-103012"></a>

## AudioModulationInsights::FUpdateModulatorTraceMessage::FUpdateModulatorTraceMessage

Plugins/AudioModulationInsights/Source/AudioModulationInsights/Private/Messages/AudioModulationTraceMessages.h, строка 61 · prototype

```
AudioModulationInsights::FUpdateModulatorTraceMessage::FUpdateModulatorTraceMessage()
```

Явное объявление · строки 61–61

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-103013"></a>

## AudioModulationInsights::FUpdateModulatorTraceMessage::FUpdateModulatorTraceMessage

Plugins/AudioModulationInsights/Source/AudioModulationInsights/Private/Messages/AudioModulationTraceMessages.h, строка 62 · function

```
AudioModulationInsights::FUpdateModulatorTraceMessage::FUpdateModulatorTraceMessage(const UE::Trace::IAnalyzer::FOnEventContext & InContext)
```

AST · строки 62–80

```
62 Инициализирует — : FModulatorTraceMessageBase(InContext)
64 Объявляет — const UE::Trace::IAnalyzer::FEventData& EventData = InContext.EventData;
66 Записывает в ModulatorValue значение EventData.GetValue<float>("ModulatorValue")
67 Записывает в bIsBypassed значение EventData.GetValue<bool>("IsBypassed")
69 Объявляет — const TArrayView<const FModulatorId> ReadOnlyContributingModulatorIds = EventData.GetArrayView<FModulatorId>("ContributingModulatorIds");
70 Цикл — for (int32 Index = 0; Index < ReadOnlyContributingModulatorIds.Num(); ++Index)
72   Вызывает ContributingModulatorIds.Emplace(ReadOnlyContributingModulatorIds[Index])
75 Объявляет — const TArrayView<const float> ReadOnlyContributingModulatorValues = EventData.GetArrayView<float>("ContributingModulatorValues");
76 Цикл — for (int32 Index = 0; Index < ReadOnlyContributingModulatorValues.Num(); ++Index)
78   Вызывает ContributingModulatorValues.Emplace(ReadOnlyContributingModulatorValues[Index])
```

<a id="sym-103014"></a>

## AudioModulationInsights::FUpdateModulatorTraceMessage::GetSizeOf

Plugins/AudioModulationInsights/Source/AudioModulationInsights/Private/Messages/AudioModulationTraceMessages.h, строка 83 · function

```
uint32 AudioModulationInsights::FUpdateModulatorTraceMessage::GetSizeOf() const
```

AST · строки 83–83

```
83 Возвращает (sizeof(FUpdateModulatorTraceMessage) + ContributingModulatorIds.GetAllocatedSize() + ContributingModulatorValues.GetAllocatedSize())
```

<a id="sym-103015"></a>

## AudioModulationInsights::FUpdateModulatorTraceMessage::GetMessageName

Plugins/AudioModulationInsights/Source/AudioModulationInsights/Private/Messages/AudioModulationTraceMessages.h, строка 84 · function

```
const FName AudioModulationInsights::FUpdateModulatorTraceMessage::GetMessageName() const
```

AST · строки 84–84

```
84 Возвращает ModulatorTraceMessageNames::UpdateModulatorTraceMessage
```

<a id="sym-103016"></a>

## AudioModulationInsights::FUpdateModulatorTraceMessage::GetCacheWriteHandler

Plugins/AudioModulationInsights/Source/AudioModulationInsights/Private/Messages/AudioModulationTraceMessages.h, строка 85 · prototype

```
UE::Audio::Insights::FCacheWriteHandler AudioModulationInsights::FUpdateModulatorTraceMessage::GetCacheWriteHandler() const
```

[Разбор связанной реализации](symbols-0103.md#sym-102997)

<a id="sym-103017"></a>

## AudioModulationInsights::FDeactivateModulatorTraceMessage::FDeactivateModulatorTraceMessage

Plugins/AudioModulationInsights/Source/AudioModulationInsights/Private/Messages/AudioModulationTraceMessages.h, строка 96 · prototype

```
AudioModulationInsights::FDeactivateModulatorTraceMessage::FDeactivateModulatorTraceMessage()
```

Явное объявление · строки 96–96

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-103018"></a>

## AudioModulationInsights::FDeactivateModulatorTraceMessage::FDeactivateModulatorTraceMessage

Plugins/AudioModulationInsights/Source/AudioModulationInsights/Private/Messages/AudioModulationTraceMessages.h, строка 97 · function

```
AudioModulationInsights::FDeactivateModulatorTraceMessage::FDeactivateModulatorTraceMessage(const UE::Trace::IAnalyzer::FOnEventContext & InContext)
```

AST · строки 97–97

```
97 Инициализирует — : FModulatorTraceMessageBase(InContext)
97 Пустое тело функции.
```

<a id="sym-103019"></a>

## AudioModulationInsights::FDeactivateModulatorTraceMessage::GetMessageName

Plugins/AudioModulationInsights/Source/AudioModulationInsights/Private/Messages/AudioModulationTraceMessages.h, строка 100 · function

```
const FName AudioModulationInsights::FDeactivateModulatorTraceMessage::GetMessageName() const
```

AST · строки 100–100

```
100 Возвращает ModulatorTraceMessageNames::DeactivateModulatorTraceMessage
```

<a id="sym-103020"></a>

## AudioModulationInsights::FDeactivateModulatorTraceMessage::GetCacheWriteHandler

Plugins/AudioModulationInsights/Source/AudioModulationInsights/Private/Messages/AudioModulationTraceMessages.h, строка 101 · prototype

```
UE::Audio::Insights::FCacheWriteHandler AudioModulationInsights::FDeactivateModulatorTraceMessage::GetCacheWriteHandler() const
```

[Разбор связанной реализации](symbols-0103.md#sym-103000)

<a id="sym-103021"></a>

## AudioModulationInsights::FAudioModulationDashboardEntry::CastEntry

Plugins/AudioModulationInsights/Source/AudioModulationInsights/Private/Providers/AudioModulationTraceProvider.cpp, строка 10 · function

```
const FAudioModulationDashboardEntry & AudioModulationInsights::FAudioModulationDashboardEntry::CastEntry(const UE::Audio::Insights::IDashboardDataViewEntry & InDataViewEntry)
```

Границы Ctags · строки 10–13

```
12 Возвращает static_cast<const FAudioModulationDashboardEntry&>(InDataViewEntry)
```

<a id="sym-103022"></a>

## AudioModulationInsights::FAudioModulationDashboardEntry::CastEntryMutable

Plugins/AudioModulationInsights/Source/AudioModulationInsights/Private/Providers/AudioModulationTraceProvider.cpp, строка 15 · function

```
FAudioModulationDashboardEntry & AudioModulationInsights::FAudioModulationDashboardEntry::CastEntryMutable(UE::Audio::Insights::IDashboardDataViewEntry & InDataViewEntry)
```

Границы Ctags · строки 15–18

```
17 Возвращает static_cast<FAudioModulationDashboardEntry&>(InDataViewEntry)
```

<a id="sym-103023"></a>

## AudioModulationInsights::FAudioModulationTraceProvider::ConstructAnalyzer

Plugins/AudioModulationInsights/Source/AudioModulationInsights/Private/Providers/AudioModulationTraceProvider.cpp, строка 20 · function

```
UE::Trace::IAnalyzer * AudioModulationInsights::FAudioModulationTraceProvider::ConstructAnalyzer(TraceServices::IAnalysisSession & InSession)
```

AST с фрагментами · строки 20–93

```
22 Операция — class FAudioModulationTraceAnalyzer final : public UE::Audio::Insights::FTraceProviderBase::FTraceAnalyzerBase { public: FAudioModulationTraceAnalyzer(TSharedRef<FAudioModulationTraceProvider> InProvider, TraceServices::IAnalysisSession& InSession) : UE::Audio::Insights::FTraceProviderBase::FTraceAnalyzerBase(InProvider) , Session(InSession) { } virtual void OnAnalysisBegin(const UE::Trace::IAnalyzer::FOnAnalysisContext& Context) override { UE::Audio::Insights::FTraceProviderBase::FTraceAnalyzerBase::OnAnalysisBegin(Context); UE::Trace::IAnalyzer::FInterfaceBuilder& Builder = Context.InterfaceBuilder; Builder.RouteEvent(RouteId_ActivateModulatorTraceMessage, "Audio", "ActivateModulatorTraceMessage"); Builder.RouteEvent(RouteId_UpdateModulatorTraceMessage, "Audio", "UpdateModulatorTraceMessage"); Builder.RouteEvent(RouteId_DeactivateModulatorTraceMessage, "Audio", "DeactivateModulatorTraceMessage"); } virtual bool OnHandleEvent(uint16 RouteId, UE::Trace::IAnalyzer::EStyle Style, const UE::Trace::IAnalyzer::FOnEventContext& Context) override { LLM_SCOPE_BYNAME(TEXT("Insights/FAudioModulationTraceAnalyzer")); FAudioModulationTraceProvider& Provider = GetProvider<FAudioModulationTraceProvider>(); switch (RouteId) { case RouteId_ActivateModulatorTraceMessage: { CacheMessage<FActivateModulatorTraceMessage>(Context, Provider.ActivateModulatorTraceMessages); break; } case RouteId_UpdateModulatorTraceMessage: { CacheMessage<FUpdateModulatorTraceMessage>(Context, Provider.UpdateModulatorTraceMessages); break; } case RouteId_DeactivateModulatorTraceMessage: { CacheMessage<FDeactivateModulatorTraceMessage>(Context, Provider.DeactivateModulatorTraceMessages); break; } default: { return OnEventFailure(RouteId, Style, Context); } } { TraceServices::FAnalysisSessionEditScope SessionEditScope(Session); const double Timestamp = Context.EventTime.AsSeconds(Context.EventData.GetValue<uint64>("Timestamp")); Session.UpdateDurationSeconds(Timestamp); } return OnEventSuccess(RouteId, Style, Context); } private: enum : uint16 { RouteId_ActivateModulatorTraceMessage, RouteId_UpdateModulatorTraceMessage, RouteId_DeactivateModulatorTraceMessage }; TraceServices::IAnalysisSession& Session; }
92 Возвращает new FAudioModulationTraceAnalyzer(AsShared(), InSession)
```

<a id="sym-103024"></a>

## AudioModulationInsights::FAudioModulationTraceProvider::ConstructAnalyzer::FAudioModulationTraceAnalyzer::FAudioModulationTraceAnalyzer

Plugins/AudioModulationInsights/Source/AudioModulationInsights/Private/Providers/AudioModulationTraceProvider.cpp, строка 25 · function

```
AudioModulationInsights::FAudioModulationTraceProvider::ConstructAnalyzer::FAudioModulationTraceAnalyzer::FAudioModulationTraceAnalyzer(TSharedRef<FAudioModulationTraceProvider> InProvider,TraceServices::IAnalysisSession & InSession)
```

AST · строки 25–29

```
26 Инициализирует — : UE::Audio::Insights::FTraceProviderBase::FTraceAnalyzerBase(InProvider) , Session(InSession)
28 Пустое тело функции.
```

<a id="sym-103025"></a>

## AudioModulationInsights::FAudioModulationTraceProvider::ConstructAnalyzer::FAudioModulationTraceAnalyzer::OnAnalysisBegin

Plugins/AudioModulationInsights/Source/AudioModulationInsights/Private/Providers/AudioModulationTraceProvider.cpp, строка 31 · function

```
void AudioModulationInsights::FAudioModulationTraceProvider::ConstructAnalyzer::FAudioModulationTraceAnalyzer::OnAnalysisBegin(const UE::Trace::IAnalyzer::FOnAnalysisContext & Context)
```

AST · строки 31–39

```
33 Вызывает UE::Audio::Insights::FTraceProviderBase::FTraceAnalyzerBase::OnAnalysisBegin(Context)
35 Объявляет — UE::Trace::IAnalyzer::FInterfaceBuilder& Builder = Context.InterfaceBuilder;
36 Вызывает Builder.RouteEvent(RouteId_ActivateModulatorTraceMessage, "Audio", "ActivateModulatorTraceMessage")
37 Вызывает Builder.RouteEvent(RouteId_UpdateModulatorTraceMessage, "Audio", "UpdateModulatorTraceMessage")
38 Вызывает Builder.RouteEvent(RouteId_DeactivateModulatorTraceMessage, "Audio", "DeactivateModulatorTraceMessage")
```

<a id="sym-103026"></a>

## AudioModulationInsights::FAudioModulationTraceProvider::ConstructAnalyzer::FAudioModulationTraceAnalyzer::OnHandleEvent

Plugins/AudioModulationInsights/Source/AudioModulationInsights/Private/Providers/AudioModulationTraceProvider.cpp, строка 41 · function

```
bool AudioModulationInsights::FAudioModulationTraceProvider::ConstructAnalyzer::FAudioModulationTraceAnalyzer::OnHandleEvent(uint16 RouteId,UE::Trace::IAnalyzer::EStyle Style,const UE::Trace::IAnalyzer::FOnEventContext & Context)
```

AST · строки 41–79

```
43 Вызывает LLM_SCOPE_BYNAME(TEXT("Insights/FAudioModulationTraceAnalyzer"))
45 Объявляет — FAudioModulationTraceProvider& Provider = GetProvider<FAudioModulationTraceProvider>();
46 Выбор ветви — switch (RouteId)
48   Ветка RouteId_ActivateModulatorTraceMessage
50     Вызывает CacheMessage<FActivateModulatorTraceMessage>(Context, Provider.ActivateModulatorTraceMessages)
51     Выходит из ближайшего цикла или switch — break;
54   Ветка RouteId_UpdateModulatorTraceMessage
56     Вызывает CacheMessage<FUpdateModulatorTraceMessage>(Context, Provider.UpdateModulatorTraceMessages)
57     Выходит из ближайшего цикла или switch — break;
60   Ветка RouteId_DeactivateModulatorTraceMessage
62     Вызывает CacheMessage<FDeactivateModulatorTraceMessage>(Context, Provider.DeactivateModulatorTraceMessages)
63     Выходит из ближайшего цикла или switch — break;
66   Ветка default
68     Возвращает OnEventFailure(RouteId, Style, Context)
73 Объявляет — TraceServices::FAnalysisSessionEditScope SessionEditScope(Session);
74 Объявляет — const double Timestamp = Context.EventTime.AsSeconds(Context.EventData.GetValue<uint64>("Timestamp"));
75 Вызывает Session.UpdateDurationSeconds(Timestamp)
78 Возвращает OnEventSuccess(RouteId, Style, Context)
```

<a id="sym-103027"></a>

## AudioModulationInsights::FAudioModulationTraceProvider::FindOrAddEntry

Plugins/AudioModulationInsights/Source/AudioModulationInsights/Private/Providers/AudioModulationTraceProvider.cpp, строка 95 · function

```
TSharedPtr<FAudioModulationDashboardEntry> * AudioModulationInsights::FAudioModulationTraceProvider::FindOrAddEntry(const FActivateModulatorTraceMessage & InActivateModulatorTraceMessage)
```

AST · строки 95–107

```
97 Объявляет — TSharedPtr<FAudioModulationDashboardEntry>& FoundEntry = FindOrAddDeviceEntry(InActivateModulatorTraceMessage.DeviceId, InActivateModulatorTraceMessage.ModulatorId);
99 Если (!FoundEntry.IsValid())
101   Записывает в FoundEntry значение MakeShared<FAudioModulationDashboardEntry>()
102   Записывает в FoundEntry->DeviceId значение InActivateModulatorTraceMessage.DeviceId
103   Записывает в FoundEntry->ModulatorId значение InActivateModulatorTraceMessage.ModulatorId
106 Возвращает &FoundEntry
```

<a id="sym-103028"></a>

## AudioModulationInsights::FAudioModulationTraceProvider::ProcessActivateEntry

Plugins/AudioModulationInsights/Source/AudioModulationInsights/Private/Providers/AudioModulationTraceProvider.cpp, строка 109 · function

```
void AudioModulationInsights::FAudioModulationTraceProvider::ProcessActivateEntry(const FActivateModulatorTraceMessage & InActivateModulatorTraceMessage,const TSharedPtr<FAudioModulationDashboardEntry> * const OutAudioModulationDashboardEntry)
```

AST · строки 109–126

```
111 Если (!OutAudioModulationDashboardEntry || !OutAudioModulationDashboardEntry->IsValid())
113   Завершает вызов без значения
116 Объявляет — FAudioModulationDashboardEntry& AudioModulationEntry = *OutAudioModulationDashboardEntry->Get();
118 Записывает в AudioModulationEntry.Timestamp значение InActivateModulatorTraceMessage.Timestamp
119 Записывает в AudioModulationEntry.DeviceId значение InActivateModulatorTraceMessage.DeviceId
120 Записывает в AudioModulationEntry.ModulatorId значение InActivateModulatorTraceMessage.ModulatorId
121 Записывает в AudioModulationEntry.ModulatorType значение InActivateModulatorTraceMessage.ModulatorType
123 Вызывает ensure((!InActivateModulatorTraceMessage.ModulatorName.IsEmpty()))
124 Записывает в AudioModulationEntry.Name значение InActivateModulatorTraceMessage.ModulatorName
125 Записывает в AudioModulationEntry.DisplayName значение UE::Audio::Insights::AudioInsightsUtils::ResolveObjectDisplayName(AudioModulationEntry.Name)
```

<a id="sym-103029"></a>

## AudioModulationInsights::FAudioModulationTraceProvider::ProcessUpdateEntry

Plugins/AudioModulationInsights/Source/AudioModulationInsights/Private/Providers/AudioModulationTraceProvider.cpp, строка 128 · function

```
void AudioModulationInsights::FAudioModulationTraceProvider::ProcessUpdateEntry(const FUpdateModulatorTraceMessage & InUpdateModulatorTraceMessage,const TSharedPtr<FAudioModulationDashboardEntry> * const OutAudioModulationDashboardEntry)
```

AST · строки 128–143

```
130 Если (!OutAudioModulationDashboardEntry || !OutAudioModulationDashboardEntry->IsValid())
132   Завершает вызов без значения
135 Объявляет — FAudioModulationDashboardEntry& AudioModulationEntry = *OutAudioModulationDashboardEntry->Get();
138 Записывает в AudioModulationEntry.Timestamp значение InUpdateModulatorTraceMessage.Timestamp
139 Записывает в AudioModulationEntry.Value значение InUpdateModulatorTraceMessage.ModulatorValue
140 Записывает в AudioModulationEntry.bIsBypassed значение InUpdateModulatorTraceMessage.bIsBypassed
141 Записывает в AudioModulationEntry.ContributingModulatorIds значение InUpdateModulatorTraceMessage.ContributingModulatorIds
142 Записывает в AudioModulationEntry.ContributingModulatorValues значение InUpdateModulatorTraceMessage.ContributingModulatorValues
```

<a id="sym-103030"></a>

## AudioModulationInsights::FAudioModulationTraceProvider::ProcessDeactivateEntry

Plugins/AudioModulationInsights/Source/AudioModulationInsights/Private/Providers/AudioModulationTraceProvider.cpp, строка 145 · function

```
void AudioModulationInsights::FAudioModulationTraceProvider::ProcessDeactivateEntry(const FDeactivateModulatorTraceMessage & InDeactivateModulatorTraceMessage,const TSharedPtr<FAudioModulationDashboardEntry> * const OutAudioModulationDashboardEntry)
```

AST · строки 145–158

```
147 Если (!OutAudioModulationDashboardEntry || !OutAudioModulationDashboardEntry->IsValid())
149   Завершает вызов без значения
152 Объявляет — FAudioModulationDashboardEntry& AudioModulationEntry = *OutAudioModulationDashboardEntry->Get();
154 Если (AudioModulationEntry.Timestamp < InDeactivateModulatorTraceMessage.Timestamp)
156   Вызывает RemoveDeviceEntry(InDeactivateModulatorTraceMessage.DeviceId, InDeactivateModulatorTraceMessage.ModulatorId)
```

<a id="sym-103031"></a>

## AudioModulationInsights::FAudioModulationTraceProvider::ProcessMessages

Plugins/AudioModulationInsights/Source/AudioModulationInsights/Private/Providers/AudioModulationTraceProvider.cpp, строка 160 · function

```
bool AudioModulationInsights::FAudioModulationTraceProvider::ProcessMessages()
```

AST · строки 160–195

```
162 Вызывает ensure(IsInGameThread())
164 Вызывает ProcessMessageQueue<FActivateModulatorTraceMessage>(ActivateModulatorTraceMessages, [this](const FActivateModulatorTraceMessage& InActivateModulatorTraceMessage) { return FindOrAddEntry(InActivateModulatorTraceMessage); }, [this](const FActivateModulatorTraceMessage& InActivateModulatorTraceMessage, TSharedPtr<FAudioModulationDashboardEntry>* const OutAudioModulationDashboardEntry) { ProcessActivateEntry(InActivateModulatorTraceMessage, OutAudioModulationDashboardEntry); })
174 Вызывает ProcessMessageQueue<FUpdateModulatorTraceMessage>(UpdateModulatorTraceMessages, [this](const FUpdateModulatorTraceMessage& InUpdateModulatorTraceMessage) { return FindDeviceEntry(InUpdateModulatorTraceMessage.DeviceId, InUpdateModulatorTraceMessage.ModulatorId); }, [this](const FUpdateModulatorTraceMessage& InUpdateModulatorTraceMessage, TSharedPtr<FAudioModulationDashboardEntry>* const OutAudioModulationDashboardEntry) { ProcessUpdateEntry(InUpdateModulatorTraceMessage, OutAudioModulationDashboardEntry); })
184 Вызывает ProcessMessageQueue<FDeactivateModulatorTraceMessage>(DeactivateModulatorTraceMessages, [this](const FDeactivateModulatorTraceMessage& InDeactivateModulatorTraceMessage) { return FindDeviceEntry(InDeactivateModulatorTraceMessage.DeviceId, InDeactivateModulatorTraceMessage.ModulatorId); }, [this](const FDeactivateModulatorTraceMessage& InDeactivateModulatorTraceMessage, TSharedPtr<FAudioModulationDashboardEntry>* const OutAudioModulationDashboardEntry) { ProcessDeactivateEntry(InDeactivateModulatorTraceMessage, OutAudioModulationDashboardEntry); })
194 Возвращает true
```

<a id="sym-103032"></a>

## AudioModulationInsights::FAudioModulationTraceProvider::ProcessMessages::__anon2a8a7b320202

Plugins/AudioModulationInsights/Source/AudioModulationInsights/Private/Providers/AudioModulationTraceProvider.cpp, строка 166 · function

```
AudioModulationInsights::FAudioModulationTraceProvider::ProcessMessages::__anon2a8a7b320202(const FActivateModulatorTraceMessage& InActivateModulatorTraceMessage)
```

Лямбда AST · строки 166–168

```
165 Захват лямбды — [this]
167 Возвращает FindOrAddEntry(InActivateModulatorTraceMessage)
```

<a id="sym-103033"></a>

## AudioModulationInsights::FAudioModulationTraceProvider::ProcessMessages::__anon2a8a7b320302

Plugins/AudioModulationInsights/Source/AudioModulationInsights/Private/Providers/AudioModulationTraceProvider.cpp, строка 170 · function

```
AudioModulationInsights::FAudioModulationTraceProvider::ProcessMessages::__anon2a8a7b320302(const FActivateModulatorTraceMessage& InActivateModulatorTraceMessage, TSharedPtr<FAudioModulationDashboardEntry>* const OutAudioModulationDashboardEntry)
```

Лямбда AST · строки 170–172

```
169 Захват лямбды — [this]
171 Вызывает ProcessActivateEntry(InActivateModulatorTraceMessage, OutAudioModulationDashboardEntry)
```

<a id="sym-103034"></a>

## AudioModulationInsights::FAudioModulationTraceProvider::ProcessMessages::__anon2a8a7b320402

Plugins/AudioModulationInsights/Source/AudioModulationInsights/Private/Providers/AudioModulationTraceProvider.cpp, строка 176 · function

```
AudioModulationInsights::FAudioModulationTraceProvider::ProcessMessages::__anon2a8a7b320402(const FUpdateModulatorTraceMessage& InUpdateModulatorTraceMessage)
```

Лямбда AST · строки 176–178

```
175 Захват лямбды — [this]
177 Возвращает FindDeviceEntry(InUpdateModulatorTraceMessage.DeviceId, InUpdateModulatorTraceMessage.ModulatorId)
```

<a id="sym-103035"></a>

## AudioModulationInsights::FAudioModulationTraceProvider::ProcessMessages::__anon2a8a7b320502

Plugins/AudioModulationInsights/Source/AudioModulationInsights/Private/Providers/AudioModulationTraceProvider.cpp, строка 180 · function

```
AudioModulationInsights::FAudioModulationTraceProvider::ProcessMessages::__anon2a8a7b320502(const FUpdateModulatorTraceMessage& InUpdateModulatorTraceMessage, TSharedPtr<FAudioModulationDashboardEntry>* const OutAudioModulationDashboardEntry)
```

Лямбда AST · строки 180–182

```
179 Захват лямбды — [this]
181 Вызывает ProcessUpdateEntry(InUpdateModulatorTraceMessage, OutAudioModulationDashboardEntry)
```

<a id="sym-103036"></a>

## AudioModulationInsights::FAudioModulationTraceProvider::ProcessMessages::__anon2a8a7b320602

Plugins/AudioModulationInsights/Source/AudioModulationInsights/Private/Providers/AudioModulationTraceProvider.cpp, строка 186 · function

```
AudioModulationInsights::FAudioModulationTraceProvider::ProcessMessages::__anon2a8a7b320602(const FDeactivateModulatorTraceMessage& InDeactivateModulatorTraceMessage)
```

Лямбда AST · строки 186–188

```
185 Захват лямбды — [this]
187 Возвращает FindDeviceEntry(InDeactivateModulatorTraceMessage.DeviceId, InDeactivateModulatorTraceMessage.ModulatorId)
```

<a id="sym-103037"></a>

## AudioModulationInsights::FAudioModulationTraceProvider::ProcessMessages::__anon2a8a7b320702

Plugins/AudioModulationInsights/Source/AudioModulationInsights/Private/Providers/AudioModulationTraceProvider.cpp, строка 190 · function

```
AudioModulationInsights::FAudioModulationTraceProvider::ProcessMessages::__anon2a8a7b320702(const FDeactivateModulatorTraceMessage& InDeactivateModulatorTraceMessage, TSharedPtr<FAudioModulationDashboardEntry>* const OutAudioModulationDashboardEntry)
```

Лямбда AST · строки 190–192

```
189 Захват лямбды — [this]
191 Вызывает ProcessDeactivateEntry(InDeactivateModulatorTraceMessage, OutAudioModulationDashboardEntry)
```

<a id="sym-103038"></a>

## AudioModulationInsights::FAudioModulationTraceProvider::OnTimingViewTimeMarkerChanged

Plugins/AudioModulationInsights/Source/AudioModulationInsights/Private/Providers/AudioModulationTraceProvider.cpp, строка 197 · function

```
void AudioModulationInsights::FAudioModulationTraceProvider::OnTimingViewTimeMarkerChanged(const double InTimeMarker)
```

AST · строки 197–223

```
199 Вызывает DeviceDataMap.Reset()
201 Объявляет — const UE::Audio::Insights::FAudioInsightsCacheManager& AudioInsightsCacheManager = IAudioInsightsModule::GetChecked().GetCacheManager();
203 Вызывает AudioInsightsCacheManager.IterateTo<FActivateModulatorTraceMessage>(ModulatorTraceMessageNames::ActivateModulatorTraceMessage, InTimeMarker, [this, InTimeMarker](const FActivateModulatorTraceMessage& InActivateModulatorTraceMessage) { TSharedPtr<FAudioModulationDashboardEntry>* const AudioModulationDashboardEntry = FindOrAddEntry(InActivateModulatorTraceMessage); ProcessActivateEntry(InActivateModulatorTraceMessage, AudioModulationDashboardEntry); })
209 Вызывает AudioInsightsCacheManager.IterateOverRange<FUpdateModulatorTraceMessage>(ModulatorTraceMessageNames::UpdateModulatorTraceMessage, InTimeMarker, (InTimeMarker + CacheHistoryLimitSec), [this](const FUpdateModulatorTraceMessage& InUpdateModulatorTraceMessage) { TSharedPtr<FAudioModulationDashboardEntry>* const AudioModulationDashboardEntry = FindDeviceEntry(InUpdateModulatorTraceMessage.DeviceId, InUpdateModulatorTraceMessage.ModulatorId); ProcessUpdateEntry(InUpdateModulatorTraceMessage, AudioModulationDashboardEntry); })
215 Вызывает AudioInsightsCacheManager.IterateTo<FDeactivateModulatorTraceMessage>(ModulatorTraceMessageNames::DeactivateModulatorTraceMessage, InTimeMarker, [this, InTimeMarker](const FDeactivateModulatorTraceMessage& InDeactivateModulatorTraceMessage) { TSharedPtr<FAudioModulationDashboardEntry>* const AudioModulationDashboardEntry = FindDeviceEntry(InDeactivateModulatorTraceMessage.DeviceId, InDeactivateModulatorTraceMessage.ModulatorId); ProcessDeactivateEntry(InDeactivateModulatorTraceMessage, AudioModulationDashboardEntry); })
222 Вызывает FTraceProviderBase::OnTimingViewTimeMarkerChanged(InTimeMarker)
```

<a id="sym-103039"></a>

## AudioModulationInsights::FAudioModulationTraceProvider::OnTimingViewTimeMarkerChanged::__anon2a8a7b320802

Plugins/AudioModulationInsights/Source/AudioModulationInsights/Private/Providers/AudioModulationTraceProvider.cpp, строка 204 · function

```
AudioModulationInsights::FAudioModulationTraceProvider::OnTimingViewTimeMarkerChanged::__anon2a8a7b320802(const FActivateModulatorTraceMessage& InActivateModulatorTraceMessage)
```

Лямбда AST · строки 204–207

```
203 Захват лямбды — [this, InTimeMarker]
205 Объявляет — TSharedPtr<FAudioModulationDashboardEntry>* const AudioModulationDashboardEntry = FindOrAddEntry(InActivateModulatorTraceMessage);
206 Вызывает ProcessActivateEntry(InActivateModulatorTraceMessage, AudioModulationDashboardEntry)
```

<a id="sym-103040"></a>

## AudioModulationInsights::FAudioModulationTraceProvider::OnTimingViewTimeMarkerChanged::__anon2a8a7b320902

Plugins/AudioModulationInsights/Source/AudioModulationInsights/Private/Providers/AudioModulationTraceProvider.cpp, строка 210 · function

```
AudioModulationInsights::FAudioModulationTraceProvider::OnTimingViewTimeMarkerChanged::__anon2a8a7b320902(const FUpdateModulatorTraceMessage& InUpdateModulatorTraceMessage)
```

Лямбда AST · строки 210–213

```
209 Захват лямбды — [this]
211 Объявляет — TSharedPtr<FAudioModulationDashboardEntry>* const AudioModulationDashboardEntry = FindDeviceEntry(InUpdateModulatorTraceMessage.DeviceId, InUpdateModulatorTraceMessage.ModulatorId);
212 Вызывает ProcessUpdateEntry(InUpdateModulatorTraceMessage, AudioModulationDashboardEntry)
```

<a id="sym-103041"></a>

## AudioModulationInsights::FAudioModulationTraceProvider::OnTimingViewTimeMarkerChanged::__anon2a8a7b320a02

Plugins/AudioModulationInsights/Source/AudioModulationInsights/Private/Providers/AudioModulationTraceProvider.cpp, строка 216 · function

```
AudioModulationInsights::FAudioModulationTraceProvider::OnTimingViewTimeMarkerChanged::__anon2a8a7b320a02(const FDeactivateModulatorTraceMessage& InDeactivateModulatorTraceMessage)
```

Лямбда AST · строки 216–219

```
215 Захват лямбды — [this, InTimeMarker]
217 Объявляет — TSharedPtr<FAudioModulationDashboardEntry>* const AudioModulationDashboardEntry = FindDeviceEntry(InDeactivateModulatorTraceMessage.DeviceId, InDeactivateModulatorTraceMessage.ModulatorId);
218 Вызывает ProcessDeactivateEntry(InDeactivateModulatorTraceMessage, AudioModulationDashboardEntry)
```

<a id="sym-103042"></a>

## AudioModulationInsights::FAudioModulationTraceProvider::OnTimeControlMethodReset

Plugins/AudioModulationInsights/Source/AudioModulationInsights/Private/Providers/AudioModulationTraceProvider.cpp, строка 225 · function

```
void AudioModulationInsights::FAudioModulationTraceProvider::OnTimeControlMethodReset()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 225–230

```
229 Вызывает Reset()
```

<a id="sym-103043"></a>

## AudioModulationInsights::FAudioModulationTraceProvider::FindEntry

Plugins/AudioModulationInsights/Source/AudioModulationInsights/Private/Providers/AudioModulationTraceProvider.cpp, строка 232 · function

```
TSharedPtr<FAudioModulationDashboardEntry> AudioModulationInsights::FAudioModulationTraceProvider::FindEntry(const FModulatorId InModulatorId) const
```

AST · строки 232–247

```
234 Объявляет — const FDeviceData* const DeviceData = FindFilteredDeviceData();
235 Если (!DeviceData)
237   Возвращает nullptr
240 Объявляет — const TSharedPtr<FAudioModulationDashboardEntry>* const FoundEntry = DeviceData->Find(InModulatorId);
241 Если (!FoundEntry)
243   Возвращает nullptr
246 Возвращает *FoundEntry
```

<a id="sym-103044"></a>

## AudioModulationInsights::FAudioModulationDashboardEntry::FAudioModulationDashboardEntry

Plugins/AudioModulationInsights/Source/AudioModulationInsights/Private/Providers/AudioModulationTraceProvider.h, строка 15 · prototype

```
AudioModulationInsights::FAudioModulationDashboardEntry::FAudioModulationDashboardEntry()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-103045"></a>

## AudioModulationInsights::FAudioModulationDashboardEntry::~FAudioModulationDashboardEntry

Plugins/AudioModulationInsights/Source/AudioModulationInsights/Private/Providers/AudioModulationTraceProvider.h, строка 16 · prototype

```
AudioModulationInsights::FAudioModulationDashboardEntry::~FAudioModulationDashboardEntry()
```

Явное объявление · строки 16–16

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-103046"></a>

## AudioModulationInsights::FAudioModulationDashboardEntry::CastEntry

Plugins/AudioModulationInsights/Source/AudioModulationInsights/Private/Providers/AudioModulationTraceProvider.h, строка 18 · prototype

```
const FAudioModulationDashboardEntry & AudioModulationInsights::FAudioModulationDashboardEntry::CastEntry(const UE::Audio::Insights::IDashboardDataViewEntry & InDataViewEntry)
```

[Разбор связанной реализации](symbols-0104.md#sym-103021)

<a id="sym-103047"></a>

## AudioModulationInsights::FAudioModulationDashboardEntry::CastEntryMutable

Plugins/AudioModulationInsights/Source/AudioModulationInsights/Private/Providers/AudioModulationTraceProvider.h, строка 19 · prototype

```
FAudioModulationDashboardEntry & AudioModulationInsights::FAudioModulationDashboardEntry::CastEntryMutable(UE::Audio::Insights::IDashboardDataViewEntry & InDataViewEntry)
```

[Разбор связанной реализации](symbols-0104.md#sym-103022)

<a id="sym-103048"></a>

## AudioModulationInsights::FAudioModulationDashboardEntry::GetDisplayNameAsFText

Plugins/AudioModulationInsights/Source/AudioModulationInsights/Private/Providers/AudioModulationTraceProvider.h, строка 21 · function

```
FText AudioModulationInsights::FAudioModulationDashboardEntry::GetDisplayNameAsFText() const
```

Возвращает результат FText::FromString с аргументами DisplayName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–21

```
21 Возвращает FText::FromString(DisplayName)
```

<a id="sym-103049"></a>

## AudioModulationInsights::FAudioModulationTraceProvider::FAudioModulationTraceProvider

Plugins/AudioModulationInsights/Source/AudioModulationInsights/Private/Providers/AudioModulationTraceProvider.h, строка 42 · function

```
AudioModulationInsights::FAudioModulationTraceProvider::FAudioModulationTraceProvider()
```

AST · строки 42–44

```
43 Инициализирует — : UE::Audio::Insights::TDeviceDataMapTraceProvider<uint32, TSharedPtr<FAudioModulationDashboardEntry>>(GetName_Static())
44 Пустое тело функции.
```

<a id="sym-103050"></a>

## AudioModulationInsights::FAudioModulationTraceProvider::GetName_Static

Plugins/AudioModulationInsights/Source/AudioModulationInsights/Private/Providers/AudioModulationTraceProvider.h, строка 46 · function

```
FName AudioModulationInsights::FAudioModulationTraceProvider::GetName_Static()
```

AST · строки 46–46

```
46 Возвращает "AudioModulationTraceProvider"
```

<a id="sym-103051"></a>

## AudioModulationInsights::FAudioModulationTraceProvider::FindEntry

Plugins/AudioModulationInsights/Source/AudioModulationInsights/Private/Providers/AudioModulationTraceProvider.h, строка 47 · prototype

```
TSharedPtr<FAudioModulationDashboardEntry> AudioModulationInsights::FAudioModulationTraceProvider::FindEntry(const FModulatorId InModulatorId) const
```

[Разбор связанной реализации](symbols-0104.md#sym-103043)

<a id="sym-103052"></a>

## AudioModulationInsights::FAudioModulationTraceProvider::ConstructAnalyzer

Plugins/AudioModulationInsights/Source/AudioModulationInsights/Private/Providers/AudioModulationTraceProvider.h, строка 51 · prototype

```
UE::Trace::IAnalyzer * AudioModulationInsights::FAudioModulationTraceProvider::ConstructAnalyzer(TraceServices::IAnalysisSession & InSession)
```

[Разбор связанной реализации](symbols-0104.md#sym-103023)

Комментарий исходника

```
from UE::Audio::Insights::FTraceProviderBase via UE::Audio::Insights::TDeviceDataMapTraceProvider
```

<a id="sym-103053"></a>

## AudioModulationInsights::FAudioModulationTraceProvider::ProcessMessages

Plugins/AudioModulationInsights/Source/AudioModulationInsights/Private/Providers/AudioModulationTraceProvider.h, строка 52 · prototype

```
bool AudioModulationInsights::FAudioModulationTraceProvider::ProcessMessages()
```

[Разбор связанной реализации](symbols-0104.md#sym-103031)

<a id="sym-103054"></a>

## AudioModulationInsights::FAudioModulationTraceProvider::OnTimingViewTimeMarkerChanged

Plugins/AudioModulationInsights/Source/AudioModulationInsights/Private/Providers/AudioModulationTraceProvider.h, строка 53 · prototype

```
void AudioModulationInsights::FAudioModulationTraceProvider::OnTimingViewTimeMarkerChanged(const double InTimeMarker)
```

[Разбор связанной реализации](symbols-0104.md#sym-103038)

<a id="sym-103055"></a>

## AudioModulationInsights::FAudioModulationTraceProvider::OnTimeControlMethodReset

Plugins/AudioModulationInsights/Source/AudioModulationInsights/Private/Providers/AudioModulationTraceProvider.h, строка 54 · prototype

```
void AudioModulationInsights::FAudioModulationTraceProvider::OnTimeControlMethodReset()
```

[Разбор связанной реализации](symbols-0104.md#sym-103042)

<a id="sym-103056"></a>

## AudioModulationInsights::FAudioModulationTraceProvider::FindOrAddEntry

Plugins/AudioModulationInsights/Source/AudioModulationInsights/Private/Providers/AudioModulationTraceProvider.h, строка 56 · prototype

```
TSharedPtr<FAudioModulationDashboardEntry> * AudioModulationInsights::FAudioModulationTraceProvider::FindOrAddEntry(const FActivateModulatorTraceMessage & InActivateModulatorTraceMessage)
```

[Разбор связанной реализации](symbols-0104.md#sym-103027)

<a id="sym-103057"></a>

## AudioModulationInsights::FAudioModulationTraceProvider::ProcessActivateEntry

Plugins/AudioModulationInsights/Source/AudioModulationInsights/Private/Providers/AudioModulationTraceProvider.h, строка 58 · prototype

```
void AudioModulationInsights::FAudioModulationTraceProvider::ProcessActivateEntry(const FActivateModulatorTraceMessage & InActivateModulatorTraceMessage,const TSharedPtr<FAudioModulationDashboardEntry> * const OutAudioModulationDashboardEntry)
```

[Разбор связанной реализации](symbols-0104.md#sym-103028)

<a id="sym-103058"></a>

## AudioModulationInsights::FAudioModulationTraceProvider::ProcessUpdateEntry

Plugins/AudioModulationInsights/Source/AudioModulationInsights/Private/Providers/AudioModulationTraceProvider.h, строка 59 · prototype

```
void AudioModulationInsights::FAudioModulationTraceProvider::ProcessUpdateEntry(const FUpdateModulatorTraceMessage & InUpdateModulatorTraceMessage,const TSharedPtr<FAudioModulationDashboardEntry> * const OutAudioModulationDashboardEntry)
```

[Разбор связанной реализации](symbols-0104.md#sym-103029)

<a id="sym-103059"></a>

## AudioModulationInsights::FAudioModulationTraceProvider::ProcessDeactivateEntry

Plugins/AudioModulationInsights/Source/AudioModulationInsights/Private/Providers/AudioModulationTraceProvider.h, строка 60 · prototype

```
void AudioModulationInsights::FAudioModulationTraceProvider::ProcessDeactivateEntry(const FDeactivateModulatorTraceMessage & InDeactivateModulatorTraceMessage,const TSharedPtr<FAudioModulationDashboardEntry> * const OutAudioModulationDashboardEntry)
```

[Разбор связанной реализации](symbols-0104.md#sym-103030)

<a id="sym-103060"></a>

## AudioModulationInsights::FAudioModulationContributorsDashboardViewFactory::FAudioModulationContributorsDashboardViewFactory

Plugins/AudioModulationInsights/Source/AudioModulationInsights/Private/Views/AudioModulationContributorsDashboardViewFactory.cpp, строка 17 · function

```
AudioModulationInsights::FAudioModulationContributorsDashboardViewFactory::FAudioModulationContributorsDashboardViewFactory()
```

AST · строки 17–21

```
19 Вызывает FAudioModulationInsightsCommands::Register()
20 Вызывает BindCommands()
```

<a id="sym-103061"></a>

## AudioModulationInsights::FAudioModulationContributorsDashboardViewFactory::~FAudioModulationContributorsDashboardViewFactory

Plugins/AudioModulationInsights/Source/AudioModulationInsights/Private/Views/AudioModulationContributorsDashboardViewFactory.cpp, строка 23 · function

```
AudioModulationInsights::FAudioModulationContributorsDashboardViewFactory::~FAudioModulationContributorsDashboardViewFactory()
```

Передаёт управление FAudioModulationInsightsCommands::Unregister без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 23–26

```
25 Вызывает FAudioModulationInsightsCommands::Unregister()
```

<a id="sym-103062"></a>

## AudioModulationInsights::FAudioModulationContributorsDashboardViewFactory::GetName

Plugins/AudioModulationInsights/Source/AudioModulationInsights/Private/Views/AudioModulationContributorsDashboardViewFactory.cpp, строка 28 · function

```
FName AudioModulationInsights::FAudioModulationContributorsDashboardViewFactory::GetName() const
```

AST · строки 28–31

```
30 Возвращает "ModulationContributors"
```

<a id="sym-103063"></a>

## AudioModulationInsights::FAudioModulationContributorsDashboardViewFactory::GetDisplayName

Plugins/AudioModulationInsights/Source/AudioModulationInsights/Private/Views/AudioModulationContributorsDashboardViewFactory.cpp, строка 33 · function

```
FText AudioModulationInsights::FAudioModulationContributorsDashboardViewFactory::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "AudioInsights_AudioModulationContributors_DisplayName", "ModulationContributors". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–36

```
35 Возвращает LOCTEXT("AudioInsights_AudioModulationContributors_DisplayName", "ModulationContributors")
```

<a id="sym-103064"></a>

## AudioModulationInsights::FAudioModulationContributorsDashboardViewFactory::GetIcon

Plugins/AudioModulationInsights/Source/AudioModulationInsights/Private/Views/AudioModulationContributorsDashboardViewFactory.cpp, строка 38 · function

```
FSlateIcon AudioModulationInsights::FAudioModulationContributorsDashboardViewFactory::GetIcon() const
```

AST · строки 38–41

```
40 Возвращает FAudioModulationInsightsStyle::Get().CreateIcon("ControlBusMix")
```

<a id="sym-103065"></a>

## AudioModulationInsights::FAudioModulationContributorsDashboardViewFactory::GetDefaultTabStack

Plugins/AudioModulationInsights/Source/AudioModulationInsights/Private/Views/AudioModulationContributorsDashboardViewFactory.cpp, строка 43 · function

```
UE::Audio::Insights::EDefaultDashboardTabStack AudioModulationInsights::FAudioModulationContributorsDashboardViewFactory::GetDefaultTabStack() const
```

AST · строки 43–46

```
45 Возвращает UE::Audio::Insights::EDefaultDashboardTabStack::Analysis
```

<a id="sym-103066"></a>

## AudioModulationInsights::FAudioModulationContributorsDashboardViewFactory::BindCommands

Plugins/AudioModulationInsights/Source/AudioModulationInsights/Private/Views/AudioModulationContributorsDashboardViewFactory.cpp, строка 48 · function

```
void AudioModulationInsights::FAudioModulationContributorsDashboardViewFactory::BindCommands()
```

AST · строки 48–58

```
50 Записывает в CommandList значение MakeShared<FUICommandList>()
52 Объявляет — const FAudioModulationInsightsCommands& Commands = FAudioModulationInsightsCommands::Get();
54 Ветка препроцессора — #if WITH_EDITOR
55   Вызывает CommandList->MapAction(Commands.GetBrowseCommand(), FExecuteAction::CreateLambda([this]() { BrowseToAsset(); }))
56   Вызывает CommandList->MapAction(Commands.GetEditCommand(), FExecuteAction::CreateLambda([this]() { OpenAsset(); }))
```

<a id="sym-103067"></a>

## AudioModulationInsights::FAudioModulationContributorsDashboardViewFactory::BindCommands::__anoneb1caaf10102

Plugins/AudioModulationInsights/Source/AudioModulationInsights/Private/Views/AudioModulationContributorsDashboardViewFactory.cpp, строка 55 · function

```
AudioModulationInsights::FAudioModulationContributorsDashboardViewFactory::BindCommands::__anoneb1caaf10102()
```

Лямбда AST · строки 55–55

```
55 Захват лямбды — [this]
55 Вызывает BrowseToAsset()
```

<a id="sym-103068"></a>

## AudioModulationInsights::FAudioModulationContributorsDashboardViewFactory::BindCommands::__anoneb1caaf10202

Plugins/AudioModulationInsights/Source/AudioModulationInsights/Private/Views/AudioModulationContributorsDashboardViewFactory.cpp, строка 56 · function

```
AudioModulationInsights::FAudioModulationContributorsDashboardViewFactory::BindCommands::__anoneb1caaf10202()
```

Лямбда AST · строки 56–56

```
56 Захват лямбды — [this]
56 Вызывает OpenAsset()
```

<a id="sym-103069"></a>

## AudioModulationInsights::FAudioModulationContributorsDashboardViewFactory::MakeWidget

Plugins/AudioModulationInsights/Source/AudioModulationInsights/Private/Views/AudioModulationContributorsDashboardViewFactory.cpp, строка 60 · function

```
TSharedRef<SWidget> AudioModulationInsights::FAudioModulationContributorsDashboardViewFactory::MakeWidget(TSharedRef<SDockTab> OwnerTab,const FSpawnTabArgs & SpawnTabArgs)
```

AST · строки 60–72

```
62 Объявляет — TSharedRef<SWidget> TableDashboardWidget = UE::Audio::Insights::FTraceTableDashboardViewFactory::MakeWidget(OwnerTab, SpawnTabArgs);
64 Вызывает SearchBoxWidget->SetVisibility(EVisibility::Hidden)
66 Если (FilteredEntriesListView.IsValid())
68   Вызывает FilteredEntriesListView->SetSelectionMode(ESelectionMode::SingleToggle)
71 Возвращает TableDashboardWidget
```

<a id="sym-103070"></a>

## AudioModulationInsights::FAudioModulationContributorsDashboardViewFactory::GetColumns

Plugins/AudioModulationInsights/Source/AudioModulationInsights/Private/Views/AudioModulationContributorsDashboardViewFactory.cpp, строка 74 · function

```
const TMap<FName,UE::Audio::Insights::FTraceTableDashboardViewFactory::FColumnData> & AudioModulationInsights::FAudioModulationContributorsDashboardViewFactory::GetColumns() const
```

Границы Ctags · строки 74–177

```
88 Объявляет — auto CreateColumnData = [this]() { using namespace UE::Audio::Insights; return TMap<FName, FTraceTableDashboardViewFactory::FColumnData> { { ModulatorColumnNames::ModulatorIDColumnName, { LOCTEXT("AudioModulationContributors_ModulatorIDColumnName", "Modulator ID"), [](const IDashboardDataViewEntry& InData) { return FText::AsNumber(FAudioModulationDashboardEntry::CastEntry(InData).ModulatorId); }, nullptr /* GetIconName */, true /* bDefaultHidden */, 0.08f /* FillWidth */ } }, { ModulatorColumnNames::ModulatorNameColumnName, { LOCTEXT("AudioModulationContributors_ModulatorNameColumnName", "Modulator Name"), [](const IDashboardDataViewEntry& InData) { return FText::FromString(FAudioModulationDashboardEntry::CastEntry(InData).DisplayName); }, nullptr /* GetIconName */, false /* bDefaultHidden */, 0.15f /* FillWidth */ } }, { ModulatorColumnNames::ModulatorTypeColumnName, { LOCTEXT("AudioModulationContributors_ModulatorTypeColumnName", "Modulator Type"), [](const IDashboardDataViewEntry& InData) { return GetModulatorTraceTypeName(FAudioModulationDashboardEntry::CastEntry(InData).ModulatorType); }, [](const IDashboardDataViewEntry& InData) { switch (FAudioModulationDashboardEntry::CastEntry(InData).ModulatorType) { case EModulatorTraceType::ControlBus: return "AudioInsights.Icon.Modulation.ControlBus"; case EModulatorTraceType::ControlBusMix: return "AudioInsights.Icon.Modulation.ControlBusMix"; case EModulatorTraceType::Generator: return "AudioInsights.Icon.Modulation.Generator"; case EModulatorTraceType::ParameterPatch: return "AudioInsights.Icon.Modulation.ParameterPatch"; case EModulatorTraceType::COUNT: break; } return ""; }, false /* bDefaultHidden */, 0.15f /* FillWidth */ } }, { ModulatorColumnNames::ModulatorValueColumnName, { LOCTEXT("AudioModulationContributors_ModulatorValueColumnName", "Modulator Value"), [this](const IDashboardDataViewEntry& InData) { const FAudioModulationDashboardEntry& CastedInData = FAudioModulationDashboardEntry::CastEntry(InData); if (CastedInData.ModulatorId == MainWindowSelectedModulatorId) { const bool bIsControlBusMix = (CastedInData.ModulatorType == EModulatorTraceType::ControlBusMix); return FText::Format(LOCTEXT("AudioModulationContributors_FinalValue", "{0} {1}"), bIsControlBusMix ? FText::GetEmpty() : FText::AsNumber(CastedInData.Value, FSlateStyle::Get().GetLinearVolumeFloatFormat()), bIsControlBusMix ? FText::GetEmpty() : FText::FromString("(Final)")); } return FText::AsNumber(CastedInData.ContributingValue, FSlateStyle::Get().GetLinearVolumeFloatFormat()); }, nullptr /* GetIconName */, false /* bDefaultHidden */, 0.15f /* FillWidth */ } }, { ModulatorColumnNames::ModulatorBypassedColumnName, { LOCTEXT("AudioModulationContributors_ModulatorBypassedColumnName", "Bypassed"), [](const IDashboardDataViewEntry& InData) { return FText::GetEmpty(); }, [](const IDashboardDataViewEntry& InData) { return FAudioModulationDashboardEntry::CastEntry(InData).bIsBypassed ? "AudioInsights.Icon.CheckBoxCheck" : "AudioInsights.Icon.CheckBoxIndeterminate"; }, false /* bDefaultHidden */, 0.08f /* FillWidth */ } } }; };
175 Объявляет — static const TMap<FName, FTraceTableDashboardViewFactory::FColumnData> ColumnData = CreateColumnData();
176 Возвращает ColumnData
```

<a id="sym-103071"></a>

## AudioModulationInsights::FAudioModulationContributorsDashboardViewFactory::GetColumns::__anoneb1caaf10302

Plugins/AudioModulationInsights/Source/AudioModulationInsights/Private/Views/AudioModulationContributorsDashboardViewFactory.cpp, строка 89 · function

```
AudioModulationInsights::FAudioModulationContributorsDashboardViewFactory::GetColumns::__anoneb1caaf10302()
```

Лямбда AST · строки 89–173

```
88 Захват лямбды — [this]
90 Объявляет — using namespace UE::Audio::Insights;
92 Возвращает TMap<FName, FTraceTableDashboardViewFactory::FColumnData> { { ModulatorColumnNames::ModulatorIDColumnName, { LOCTEXT("AudioModulationContributors_ModulatorIDColumnName", "Modulator ID"), [](const IDashboardDataViewEntry& InData) { return FText::AsNumber(FAudioModulationDashboardEntry::CastEntry(InData).ModulatorId); }, nullptr /* GetIconName */, true /* bDefaultHidden */, 0.08f /* FillWidth */ } }, { ModulatorColumnNames::ModulatorNameColumnName, { LOCTEXT("AudioModulationContributors_ModulatorNameColumnName", "Modulator Name"), [](const IDashboardDataViewEntry& InData) { return FText::FromString(FAudioModulationDashboardEntry::CastEntry(InData).DisplayName); }, nullptr /* GetIconName */, false /* bDefaultHidden */, 0.15f /* FillWidth */ } }, { ModulatorColumnNames::ModulatorTypeColumnName, { LOCTEXT("AudioModulationContributors_ModulatorTypeColumnName", "Modulator Type"), [](const IDashboardDataViewEntry& InData) { return GetModulatorTraceTypeName(FAudioModulationDashboardEntry::CastEntry(InData).ModulatorType); }, [](const IDashboardDataViewEntry& InData) { switch (FAudioModulationDashboardEntry::CastEntry(InData).ModulatorType) { case EModulatorTraceType::ControlBus: return "AudioInsights.Icon.Modulation.ControlBus"; case EModulatorTraceType::ControlBusMix: return "AudioInsights.Icon.Modulation.ControlBusMix"; case EModulatorTraceType::Generator: return "AudioInsights.Icon.Modulation.Generator"; case EModulatorTraceType::ParameterPatch: return "AudioInsights.Icon.Modulation.ParameterPatch"; case EModulatorTraceType::COUNT: break; } return ""; }, false /* bDefaultHidden */, 0.15f /* FillWidth */ } }, { ModulatorColumnNames::ModulatorValueColumnName, { LOCTEXT("AudioModulationContributors_ModulatorValueColumnName", "Modulator Value"), [this](const IDashboardDataViewEntry& InData) { const FAudioModulationDashboardEntry& CastedInData = FAudioModulationDashboardEntry::CastEntry(InData); if (CastedInData.ModulatorId == MainWindowSelectedModulatorId) { const bool bIsControlBusMix = (CastedInData.ModulatorType == EModulatorTraceType::ControlBusMix); return FText::Format(LOCTEXT("AudioModulationContributors_FinalValue", "{0} {1}"), bIsControlBusMix ? FText::GetEmpty() : FText::AsNumber(CastedInData.Value, FSlateStyle::Get().GetLinearVolumeFloatFormat()), bIsControlBusMix ? FText::GetEmpty() : FText::FromString("(Final)")); } return FText::AsNumber(CastedInData.ContributingValue, FSlateStyle::Get().GetLinearVolumeFloatFormat()); }, nullptr /* GetIconName */, false /* bDefaultHidden */, 0.15f /* FillWidth */ } }, { ModulatorColumnNames::ModulatorBypassedColumnName, { LOCTEXT("AudioModulationContributors_ModulatorBypassedColumnName", "Bypassed"), [](const IDashboardDataViewEntry& InData) { return FText::GetEmpty(); }, [](const IDashboardDataViewEntry& InData) { return FAudioModulationDashboardEntry::CastEntry(InData).bIsBypassed ? "AudioInsights.Icon.CheckBoxCheck" : "AudioInsights.Icon.CheckBoxIndeterminate"; }, false /* bDefaultHidden */, 0.08f /* FillWidth */ } } }
```

<a id="sym-103072"></a>

## AudioModulationInsights::FAudioModulationContributorsDashboardViewFactory::GetColumns::__anoneb1caaf10302::__anoneb1caaf10402

Plugins/AudioModulationInsights/Source/AudioModulationInsights/Private/Views/AudioModulationContributorsDashboardViewFactory.cpp, строка 98 · function

```
AudioModulationInsights::FAudioModulationContributorsDashboardViewFactory::GetColumns::__anoneb1caaf10302::__anoneb1caaf10402(const IDashboardDataViewEntry& InData)
```

Лямбда AST · строки 98–98

```
98 Захват лямбды — []
98 Возвращает FText::AsNumber(FAudioModulationDashboardEntry::CastEntry(InData).ModulatorId)
```

<a id="sym-103073"></a>

## AudioModulationInsights::FAudioModulationContributorsDashboardViewFactory::GetColumns::__anoneb1caaf10302::__anoneb1caaf10502

Plugins/AudioModulationInsights/Source/AudioModulationInsights/Private/Views/AudioModulationContributorsDashboardViewFactory.cpp, строка 108 · function

```
AudioModulationInsights::FAudioModulationContributorsDashboardViewFactory::GetColumns::__anoneb1caaf10302::__anoneb1caaf10502(const IDashboardDataViewEntry& InData)
```

Лямбда AST · строки 108–108

```
108 Захват лямбды — []
108 Возвращает FText::FromString(FAudioModulationDashboardEntry::CastEntry(InData).DisplayName)
```

<a id="sym-103074"></a>

## AudioModulationInsights::FAudioModulationContributorsDashboardViewFactory::GetColumns::__anoneb1caaf10302::__anoneb1caaf10602

Plugins/AudioModulationInsights/Source/AudioModulationInsights/Private/Views/AudioModulationContributorsDashboardViewFactory.cpp, строка 119 · function

```
AudioModulationInsights::FAudioModulationContributorsDashboardViewFactory::GetColumns::__anoneb1caaf10302::__anoneb1caaf10602(const IDashboardDataViewEntry& InData)
```

Лямбда AST · строки 119–121

```
118 Захват лямбды — []
120 Возвращает GetModulatorTraceTypeName(FAudioModulationDashboardEntry::CastEntry(InData).ModulatorType)
```

<a id="sym-103075"></a>

## AudioModulationInsights::FAudioModulationContributorsDashboardViewFactory::GetColumns::__anoneb1caaf10302::__anoneb1caaf10702

Plugins/AudioModulationInsights/Source/AudioModulationInsights/Private/Views/AudioModulationContributorsDashboardViewFactory.cpp, строка 123 · function

```
AudioModulationInsights::FAudioModulationContributorsDashboardViewFactory::GetColumns::__anoneb1caaf10302::__anoneb1caaf10702(const IDashboardDataViewEntry& InData)
```

Лямбда AST · строки 123–134

```
122 Захват лямбды — []
124 Выбор ветви — switch (FAudioModulationDashboardEntry::CastEntry(InData).ModulatorType)
126   Ветка EModulatorTraceType::ControlBus
126     Возвращает "AudioInsights.Icon.Modulation.ControlBus"
127   Ветка EModulatorTraceType::ControlBusMix
127     Возвращает "AudioInsights.Icon.Modulation.ControlBusMix"
128   Ветка EModulatorTraceType::Generator
128     Возвращает "AudioInsights.Icon.Modulation.Generator"
129   Ветка EModulatorTraceType::ParameterPatch
129     Возвращает "AudioInsights.Icon.Modulation.ParameterPatch"
130   Ветка EModulatorTraceType::COUNT
130     Выходит из ближайшего цикла или switch — break;
133 Возвращает ""
```

<a id="sym-103076"></a>

## AudioModulationInsights::FAudioModulationContributorsDashboardViewFactory::GetColumns::__anoneb1caaf10302::__anoneb1caaf10802

Plugins/AudioModulationInsights/Source/AudioModulationInsights/Private/Views/AudioModulationContributorsDashboardViewFactory.cpp, строка 144 · function

```
AudioModulationInsights::FAudioModulationContributorsDashboardViewFactory::GetColumns::__anoneb1caaf10302::__anoneb1caaf10802(const IDashboardDataViewEntry& InData)
```

Лямбда AST · строки 144–156

```
143 Захват лямбды — [this]
145 Объявляет — const FAudioModulationDashboardEntry& CastedInData = FAudioModulationDashboardEntry::CastEntry(InData);
147 Если (CastedInData.ModulatorId == MainWindowSelectedModulatorId)
149   Объявляет — const bool bIsControlBusMix = (CastedInData.ModulatorType == EModulatorTraceType::ControlBusMix);
150   Возвращает FText::Format(LOCTEXT("AudioModulationContributors_FinalValue", "{0} {1}"), bIsControlBusMix ? FText::GetEmpty() : FText::AsNumber(CastedInData.Value, FSlateStyle::Get().GetLinearVolumeFloatFormat()), bIsControlBusMix ? FText::GetEmpty() : FText::FromString("(Final)"))
155 Возвращает FText::AsNumber(CastedInData.ContributingValue, FSlateStyle::Get().GetLinearVolumeFloatFormat())
```

<a id="sym-103077"></a>

## AudioModulationInsights::FAudioModulationContributorsDashboardViewFactory::GetColumns::__anoneb1caaf10302::__anoneb1caaf10902

Plugins/AudioModulationInsights/Source/AudioModulationInsights/Private/Views/AudioModulationContributorsDashboardViewFactory.cpp, строка 166 · function

```
AudioModulationInsights::FAudioModulationContributorsDashboardViewFactory::GetColumns::__anoneb1caaf10302::__anoneb1caaf10902(const IDashboardDataViewEntry& InData)
```

Лямбда AST · строки 166–166

```
166 Захват лямбды — []
166 Возвращает FText::GetEmpty()
```

<a id="sym-103078"></a>

## AudioModulationInsights::FAudioModulationContributorsDashboardViewFactory::GetColumns::__anoneb1caaf10302::__anoneb1caaf10a02

Plugins/AudioModulationInsights/Source/AudioModulationInsights/Private/Views/AudioModulationContributorsDashboardViewFactory.cpp, строка 167 · function

```
AudioModulationInsights::FAudioModulationContributorsDashboardViewFactory::GetColumns::__anoneb1caaf10302::__anoneb1caaf10a02(const IDashboardDataViewEntry& InData)
```

Лямбда AST · строки 167–167

```
167 Захват лямбды — []
167 Возвращает FAudioModulationDashboardEntry::CastEntry(InData).bIsBypassed ? "AudioInsights.Icon.CheckBoxCheck" : "AudioInsights.Icon.CheckBoxIndeterminate"
```

<a id="sym-103079"></a>

## AudioModulationInsights::FAudioModulationContributorsDashboardViewFactory::ResetEntries

Plugins/AudioModulationInsights/Source/AudioModulationInsights/Private/Views/AudioModulationContributorsDashboardViewFactory.cpp, строка 179 · function

```
void AudioModulationInsights::FAudioModulationContributorsDashboardViewFactory::ResetEntries()
```

AST · строки 179–183

```
181 Вызывает DataViewEntries.Reset()
182 Вызывает RefreshFilteredEntriesListView()
```

<a id="sym-103080"></a>

## AudioModulationInsights::FAudioModulationContributorsDashboardViewFactory::UpdateEntries

Plugins/AudioModulationInsights/Source/AudioModulationInsights/Private/Views/AudioModulationContributorsDashboardViewFactory.cpp, строка 185 · function

```
void AudioModulationInsights::FAudioModulationContributorsDashboardViewFactory::UpdateEntries(TArray<TSharedPtr<UE::Audio::Insights::IDashboardDataViewEntry>> InEntries)
```

AST · строки 185–189

```
187 Записывает в DataViewEntries значение InEntries
188 Вызывает RefreshFilteredEntriesListView()
```

<a id="sym-103081"></a>

## AudioModulationInsights::FAudioModulationContributorsDashboardViewFactory::OnConstructContextMenu

Plugins/AudioModulationInsights/Source/AudioModulationInsights/Private/Views/AudioModulationContributorsDashboardViewFactory.cpp, строка 191 · function

```
TSharedPtr<SWidget> AudioModulationInsights::FAudioModulationContributorsDashboardViewFactory::OnConstructContextMenu()
```

AST · строки 191–207

```
193 Объявляет — const FAudioModulationInsightsCommands& Commands = FAudioModulationInsightsCommands::Get();
195 Объявляет — constexpr bool bShouldCloseWindowAfterMenuSelection = true;
196 Объявляет — FMenuBuilder MenuBuilder(bShouldCloseWindowAfterMenuSelection, CommandList);
198 Вызывает MenuBuilder.BeginSection("AudioModulationContributorsDashboardActions", LOCTEXT("AudioModulationContributorsActions_HeaderText", "Modulation Options"))
200 Вызывает MenuBuilder.AddMenuEntry(Commands.GetBrowseCommand(), NAME_None, TAttribute<FText>(), TAttribute<FText>(), UE::Audio::Insights::FSlateStyle::Get().CreateIcon("AudioInsights.Icon.SoundDashboard.Browse"))
201 Вызывает MenuBuilder.AddMenuEntry(Commands.GetEditCommand(), NAME_None, TAttribute<FText>(), TAttribute<FText>(), UE::Audio::Insights::FSlateStyle::Get().CreateIcon("AudioInsights.Icon.SoundDashboard.Edit"))
204 Вызывает MenuBuilder.EndSection()
206 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-103082"></a>

## AudioModulationInsights::FAudioModulationContributorsDashboardViewFactory::OnSelectionChanged

Plugins/AudioModulationInsights/Source/AudioModulationInsights/Private/Views/AudioModulationContributorsDashboardViewFactory.cpp, строка 209 · function

```
void AudioModulationInsights::FAudioModulationContributorsDashboardViewFactory::OnSelectionChanged(TSharedPtr<UE::Audio::Insights::IDashboardDataViewEntry> SelectedItem,ESelectInfo::Type SelectInfo)
```

AST · строки 209–232

```
211 Вызывает UE::Audio::Insights::FTraceObjectTableDashboardViewFactory::OnSelectionChanged(SelectedItem, SelectInfo)
213 Выбор ветви — switch (SelectInfo)
217   Ветка ESelectInfo::Type::OnKeyPress
218   Ветка ESelectInfo::Type::OnNavigation
219   Ветка ESelectInfo::Type::OnMouseClick
221     Вызывает ResetSelectedModulatorId()
222     Выходит из ближайшего цикла или switch — break;
224   Ветка ESelectInfo::Type::Direct
224     Выходит из ближайшего цикла или switch — break;
227 Если (SelectedItem.IsValid())
229   Объявляет — FAudioModulationDashboardEntry& AudioModulationEntry = FAudioModulationDashboardEntry::CastEntryMutable(*SelectedItem.Get());
230   Записывает в SelectedModulatorId значение AudioModulationEntry.ModulatorId
```

<a id="sym-103083"></a>

## AudioModulationInsights::FAudioModulationContributorsDashboardViewFactory::ResetSelectedModulatorId

Plugins/AudioModulationInsights/Source/AudioModulationInsights/Private/Views/AudioModulationContributorsDashboardViewFactory.cpp, строка 234 · function

```
void AudioModulationInsights::FAudioModulationContributorsDashboardViewFactory::ResetSelectedModulatorId()
```

Выполняет присваивание SelectedModulatorId из InvalidModulatorId. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 234–237

```
236 Записывает в SelectedModulatorId значение InvalidModulatorId
```

<a id="sym-103084"></a>

## AudioModulationInsights::FAudioModulationContributorsDashboardViewFactory::OnMainWindowModulatorSelectionChanged

Plugins/AudioModulationInsights/Source/AudioModulationInsights/Private/Views/AudioModulationContributorsDashboardViewFactory.cpp, строка 239 · function

```
void AudioModulationInsights::FAudioModulationContributorsDashboardViewFactory::OnMainWindowModulatorSelectionChanged(const FModulatorId InSelectedModulatorId)
```

Выполняет присваивание MainWindowSelectedModulatorId из InSelectedModulatorId. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 239–242

```
241 Записывает в MainWindowSelectedModulatorId значение InSelectedModulatorId
```

<a id="sym-103085"></a>

## AudioModulationInsights::FAudioModulationContributorsDashboardViewFactory::GetRowColor

Plugins/AudioModulationInsights/Source/AudioModulationInsights/Private/Views/AudioModulationContributorsDashboardViewFactory.cpp, строка 244 · function

```
FSlateColor AudioModulationInsights::FAudioModulationContributorsDashboardViewFactory::GetRowColor(const TSharedPtr<UE::Audio::Insights::IDashboardDataViewEntry> & InRowDataPtr)
```

AST · строки 244–259

```
246 Объявляет — const FAudioModulationDashboardEntry& CastedInData = FAudioModulationDashboardEntry::CastEntry(*InRowDataPtr);
248 Если (CastedInData.ModulatorId == MainWindowSelectedModulatorId)
250   Возвращает ModulatorColors::SelectedModulator
253 Если (CastedInData.ModulatorId == SelectedModulatorId)
255   Возвращает ModulatorColors::SelectedContributor
258 Возвращает ModulatorColors::Default
```

<a id="sym-103086"></a>

## AudioModulationInsights::FAudioModulationContributorsDashboardViewFactory::FAudioModulationContributorsDashboardViewFactory

Plugins/AudioModulationInsights/Source/AudioModulationInsights/Private/Views/AudioModulationContributorsDashboardViewFactory.h, строка 14 · prototype

```
AudioModulationInsights::FAudioModulationContributorsDashboardViewFactory::FAudioModulationContributorsDashboardViewFactory()
```

[Разбор связанной реализации](symbols-0104.md#sym-103060)

<a id="sym-103087"></a>

## AudioModulationInsights::FAudioModulationContributorsDashboardViewFactory::~FAudioModulationContributorsDashboardViewFactory

Plugins/AudioModulationInsights/Source/AudioModulationInsights/Private/Views/AudioModulationContributorsDashboardViewFactory.h, строка 15 · prototype

```
AudioModulationInsights::FAudioModulationContributorsDashboardViewFactory::~FAudioModulationContributorsDashboardViewFactory()
```

[Разбор связанной реализации](symbols-0104.md#sym-103061)

<a id="sym-103088"></a>

## AudioModulationInsights::FAudioModulationContributorsDashboardViewFactory::MakeWidget

Plugins/AudioModulationInsights/Source/AudioModulationInsights/Private/Views/AudioModulationContributorsDashboardViewFactory.h, строка 17 · prototype

```
TSharedRef<SWidget> AudioModulationInsights::FAudioModulationContributorsDashboardViewFactory::MakeWidget(TSharedRef<SDockTab> OwnerTab,const FSpawnTabArgs & SpawnTabArgs)
```

[Разбор связанной реализации](symbols-0104.md#sym-103069)

<a id="sym-103089"></a>

## AudioModulationInsights::FAudioModulationContributorsDashboardViewFactory::ResetEntries

Plugins/AudioModulationInsights/Source/AudioModulationInsights/Private/Views/AudioModulationContributorsDashboardViewFactory.h, строка 19 · prototype

```
void AudioModulationInsights::FAudioModulationContributorsDashboardViewFactory::ResetEntries()
```

[Разбор связанной реализации](symbols-0104.md#sym-103079)

<a id="sym-103090"></a>

## AudioModulationInsights::FAudioModulationContributorsDashboardViewFactory::UpdateEntries

Plugins/AudioModulationInsights/Source/AudioModulationInsights/Private/Views/AudioModulationContributorsDashboardViewFactory.h, строка 20 · prototype

```
void AudioModulationInsights::FAudioModulationContributorsDashboardViewFactory::UpdateEntries(TArray<TSharedPtr<UE::Audio::Insights::IDashboardDataViewEntry>> InEntries)
```

[Разбор связанной реализации](symbols-0104.md#sym-103080)

<a id="sym-103091"></a>

## AudioModulationInsights::FAudioModulationContributorsDashboardViewFactory::GetSelectedModulatorId

Plugins/AudioModulationInsights/Source/AudioModulationInsights/Private/Views/AudioModulationContributorsDashboardViewFactory.h, строка 21 · function

```
FModulatorId AudioModulationInsights::FAudioModulationContributorsDashboardViewFactory::GetSelectedModulatorId() const
```

AST · строки 21–21

```
21 Возвращает SelectedModulatorId
```

<a id="sym-103092"></a>

## AudioModulationInsights::FAudioModulationContributorsDashboardViewFactory::OnMainWindowModulatorSelectionChanged

Plugins/AudioModulationInsights/Source/AudioModulationInsights/Private/Views/AudioModulationContributorsDashboardViewFactory.h, строка 22 · prototype

```
void AudioModulationInsights::FAudioModulationContributorsDashboardViewFactory::OnMainWindowModulatorSelectionChanged(const FModulatorId InSelectedModulatorId)
```

[Разбор связанной реализации](symbols-0104.md#sym-103084)

<a id="sym-103093"></a>

## AudioModulationInsights::FAudioModulationContributorsDashboardViewFactory::ResetSelectedModulatorId

Plugins/AudioModulationInsights/Source/AudioModulationInsights/Private/Views/AudioModulationContributorsDashboardViewFactory.h, строка 23 · prototype

```
void AudioModulationInsights::FAudioModulationContributorsDashboardViewFactory::ResetSelectedModulatorId()
```

[Разбор связанной реализации](symbols-0104.md#sym-103083)

<a id="sym-103094"></a>

## AudioModulationInsights::FAudioModulationContributorsDashboardViewFactory::GetName

Plugins/AudioModulationInsights/Source/AudioModulationInsights/Private/Views/AudioModulationContributorsDashboardViewFactory.h, строка 26 · prototype

```
FName AudioModulationInsights::FAudioModulationContributorsDashboardViewFactory::GetName() const
```

[Разбор связанной реализации](symbols-0104.md#sym-103062)

<a id="sym-103095"></a>

## AudioModulationInsights::FAudioModulationContributorsDashboardViewFactory::GetDisplayName

Plugins/AudioModulationInsights/Source/AudioModulationInsights/Private/Views/AudioModulationContributorsDashboardViewFactory.h, строка 27 · prototype

```
FText AudioModulationInsights::FAudioModulationContributorsDashboardViewFactory::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0104.md#sym-103063)

<a id="sym-103096"></a>

## AudioModulationInsights::FAudioModulationContributorsDashboardViewFactory::GetIcon

Plugins/AudioModulationInsights/Source/AudioModulationInsights/Private/Views/AudioModulationContributorsDashboardViewFactory.h, строка 28 · prototype

```
FSlateIcon AudioModulationInsights::FAudioModulationContributorsDashboardViewFactory::GetIcon() const
```

[Разбор связанной реализации](symbols-0104.md#sym-103064)

<a id="sym-103097"></a>

## AudioModulationInsights::FAudioModulationContributorsDashboardViewFactory::GetDefaultTabStack

Plugins/AudioModulationInsights/Source/AudioModulationInsights/Private/Views/AudioModulationContributorsDashboardViewFactory.h, строка 29 · prototype

```
UE::Audio::Insights::EDefaultDashboardTabStack AudioModulationInsights::FAudioModulationContributorsDashboardViewFactory::GetDefaultTabStack() const
```

[Разбор связанной реализации](symbols-0104.md#sym-103065)

<a id="sym-103098"></a>

## AudioModulationInsights::FAudioModulationContributorsDashboardViewFactory::OnConstructContextMenu

Plugins/AudioModulationInsights/Source/AudioModulationInsights/Private/Views/AudioModulationContributorsDashboardViewFactory.h, строка 30 · prototype

```
TSharedPtr<SWidget> AudioModulationInsights::FAudioModulationContributorsDashboardViewFactory::OnConstructContextMenu()
```

[Разбор связанной реализации](symbols-0104.md#sym-103081)

<a id="sym-103099"></a>

## AudioModulationInsights::FAudioModulationContributorsDashboardViewFactory::GetColumns

Plugins/AudioModulationInsights/Source/AudioModulationInsights/Private/Views/AudioModulationContributorsDashboardViewFactory.h, строка 31 · prototype

```
const TMap<FName,FColumnData> & AudioModulationInsights::FAudioModulationContributorsDashboardViewFactory::GetColumns() const
```

Реализация для этой записи пока не установлена.

<a id="sym-103100"></a>

## AudioModulationInsights::FAudioModulationContributorsDashboardViewFactory::OnSelectionChanged

Plugins/AudioModulationInsights/Source/AudioModulationInsights/Private/Views/AudioModulationContributorsDashboardViewFactory.h, строка 32 · prototype

```
void AudioModulationInsights::FAudioModulationContributorsDashboardViewFactory::OnSelectionChanged(TSharedPtr<UE::Audio::Insights::IDashboardDataViewEntry> SelectedItem,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0104.md#sym-103082)

<a id="sym-103101"></a>

## AudioModulationInsights::FAudioModulationContributorsDashboardViewFactory::GetRowColor

Plugins/AudioModulationInsights/Source/AudioModulationInsights/Private/Views/AudioModulationContributorsDashboardViewFactory.h, строка 33 · prototype

```
FSlateColor AudioModulationInsights::FAudioModulationContributorsDashboardViewFactory::GetRowColor(const TSharedPtr<UE::Audio::Insights::IDashboardDataViewEntry> & InRowDataPtr)
```

[Разбор связанной реализации](symbols-0104.md#sym-103085)

<a id="sym-103102"></a>

## AudioModulationInsights::FAudioModulationContributorsDashboardViewFactory::SortTable

Plugins/AudioModulationInsights/Source/AudioModulationInsights/Private/Views/AudioModulationContributorsDashboardViewFactory.h, строка 36 · function

```
void AudioModulationInsights::FAudioModulationContributorsDashboardViewFactory::SortTable()
```

Границы Ctags · строки 36–36

```
36 Пустое тело функции.
```

<a id="sym-103103"></a>

## AudioModulationInsights::FAudioModulationContributorsDashboardViewFactory::BindCommands

Plugins/AudioModulationInsights/Source/AudioModulationInsights/Private/Views/AudioModulationContributorsDashboardViewFactory.h, строка 38 · prototype

```
void AudioModulationInsights::FAudioModulationContributorsDashboardViewFactory::BindCommands()
```

[Разбор связанной реализации](symbols-0104.md#sym-103066)

<a id="sym-103104"></a>

## AudioModulationInsights::FAudioModulationDashboardViewFactory::FAudioModulationDashboardViewFactory

Plugins/AudioModulationInsights/Source/AudioModulationInsights/Private/Views/AudioModulationDashboardViewFactory.cpp, строка 22 · function

```
AudioModulationInsights::FAudioModulationDashboardViewFactory::FAudioModulationDashboardViewFactory()
```

AST · строки 22–43

```
24 Объявляет — IAudioInsightsModule& InsightsModule = IAudioInsightsModule::GetChecked();
25 Объявляет — IAudioInsightsTraceModule& InsightsTraceModule = InsightsModule.GetTraceModule();
27 Записывает в ContributorsDashboard значение MakeShared<FAudioModulationContributorsDashboardViewFactory>()
28 Вызывает ensure(ContributorsDashboard.IsValid())
30 Записывает в AudioModulationProvider значение MakeShared<FAudioModulationTraceProvider>()
31 Вызывает ensure(AudioModulationProvider.IsValid())
33 Вызывает InsightsTraceModule.AddTraceProvider(StaticCastSharedPtr<UE::Audio::Insights::FTraceProviderBase>(AudioModulationProvider))
35 Записывает в Providers значение { AudioModulationProvider }
40 Вызывает FAudioModulationInsightsCommands::Register()
42 Вызывает BindCommands()
```

<a id="sym-103105"></a>

## AudioModulationInsights::FAudioModulationDashboardViewFactory::~FAudioModulationDashboardViewFactory

Plugins/AudioModulationInsights/Source/AudioModulationInsights/Private/Views/AudioModulationDashboardViewFactory.cpp, строка 45 · function

```
AudioModulationInsights::FAudioModulationDashboardViewFactory::~FAudioModulationDashboardViewFactory()
```

Передаёт управление FAudioModulationInsightsCommands::Unregister без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 45–48

```
47 Вызывает FAudioModulationInsightsCommands::Unregister()
```

<a id="sym-103106"></a>

## AudioModulationInsights::FAudioModulationDashboardViewFactory::GetName

Plugins/AudioModulationInsights/Source/AudioModulationInsights/Private/Views/AudioModulationDashboardViewFactory.cpp, строка 50 · function

```
FName AudioModulationInsights::FAudioModulationDashboardViewFactory::GetName() const
```

AST · строки 50–53

```
52 Возвращает "Modulation"
```

<a id="sym-103107"></a>

## AudioModulationInsights::FAudioModulationDashboardViewFactory::GetDisplayName

Plugins/AudioModulationInsights/Source/AudioModulationInsights/Private/Views/AudioModulationDashboardViewFactory.cpp, строка 55 · function

```
FText AudioModulationInsights::FAudioModulationDashboardViewFactory::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "AudioInsights_ModulationAudioModulation_DisplayName", "Modulation". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–58

```
57 Возвращает LOCTEXT("AudioInsights_ModulationAudioModulation_DisplayName", "Modulation")
```

<a id="sym-103108"></a>

## AudioModulationInsights::FAudioModulationDashboardViewFactory::ProcessEntries

Plugins/AudioModulationInsights/Source/AudioModulationInsights/Private/Views/AudioModulationDashboardViewFactory.cpp, строка 60 · function

```
void AudioModulationInsights::FAudioModulationDashboardViewFactory::ProcessEntries(UE::Audio::Insights::FTraceTableDashboardViewFactory::EProcessReason Reason)
```

AST · строки 60–89

```
62 Вызывает UpdateContributorWatchWindow()
63 Вызывает FilterByModulatorName()
64 Вызывает FilterByModulatorType()
66 Если (IsModulatorSelected())
68   Объявляет — const bool bSelectedEntryVisible = DataViewEntries.ContainsByPredicate([this](const TSharedPtr<UE::Audio::Insights::IDashboardDataViewEntry>& Entry) { const FAudioModulationDashboardEntry& AudioModulationEntry = FAudioModulationDashboardEntry::CastEntry(*Entry); return (AudioModulationEntry.ModulatorId == SelectedModulatorId); });
74   Если (!bSelectedEntryVisible)
76     Вызывает ResetSelectedModulatorId()
78     Если (FilteredEntriesListView.IsValid())
80       Вызывает FilteredEntriesListView->ClearHighlightedItems()
83     Если (ContributorsDashboard)
85       Вызывает ContributorsDashboard->ResetEntries()
```

<a id="sym-103109"></a>

## AudioModulationInsights::FAudioModulationDashboardViewFactory::ProcessEntries::__anondd1a43030102

Plugins/AudioModulationInsights/Source/AudioModulationInsights/Private/Views/AudioModulationDashboardViewFactory.cpp, строка 69 · function

```
AudioModulationInsights::FAudioModulationDashboardViewFactory::ProcessEntries::__anondd1a43030102(const TSharedPtr<UE::Audio::Insights::IDashboardDataViewEntry>& Entry)
```

Лямбда AST · строки 69–72

```
68 Захват лямбды — [this]
70 Объявляет — const FAudioModulationDashboardEntry& AudioModulationEntry = FAudioModulationDashboardEntry::CastEntry(*Entry);
71 Возвращает (AudioModulationEntry.ModulatorId == SelectedModulatorId)
```

<a id="sym-103110"></a>

## AudioModulationInsights::FAudioModulationDashboardViewFactory::UpdateContributorWatchWindow

Plugins/AudioModulationInsights/Source/AudioModulationInsights/Private/Views/AudioModulationDashboardViewFactory.cpp, строка 91 · function

```
void AudioModulationInsights::FAudioModulationDashboardViewFactory::UpdateContributorWatchWindow()
```

AST · строки 91–164

```
93 Если (FilteredEntriesListView.IsValid())
95   Вызывает FilteredEntriesListView->ClearHighlightedItems()
98 Если (!ContributorsDashboard)
100   Завершает вызов без значения
103 Объявляет — TSharedPtr<FAudioModulationDashboardEntry> SelectedAudioModulationEntry = AudioModulationProvider->FindEntry(SelectedModulatorId);
105 Если (!SelectedAudioModulationEntry)
107   Вызывает ResetSelectedModulatorId()
108   Вызывает ContributorsDashboard->ResetEntries()
109   Завершает вызов без значения
112 Вызывает ContributingEntries.Reset()
113 Вызывает ContributingEntries.Emplace(SelectedAudioModulationEntry)
115 Вызывает ensure(SelectedAudioModulationEntry->ContributingModulatorIds.Num() == SelectedAudioModulationEntry->ContributingModulatorValues.Num())
117 Объявляет — const int32 MinNumContributors = FMath::Min(SelectedAudioModulationEntry->ContributingModulatorIds.Num(), SelectedAudioModulationEntry->ContributingModulatorValues.Num());
119 Цикл — for (int32 ContributingModulatorIndex = 0; ContributingModulatorIndex < MinNumContributors; ++ContributingModulatorIndex)
121   Объявляет — const FModulatorId ContributorModulatorId = SelectedAudioModulationEntry->ContributingModulatorIds[ContributingModulatorIndex];
126   Объявляет — TSharedPtr<FAudioModulationDashboardEntry> ContributorEntry = AudioModulationProvider->FindEntry(ContributorModulatorId);
128   Если (!ContributorEntry)
130     Переходит к следующей итерации — continue;
133   Если (FilteredEntriesListView.IsValid())
135     Вызывает FilteredEntriesListView->SetItemHighlighted(ContributorEntry, true)
138   Записывает в ContributorEntry->ContributingValue значение SelectedAudioModulationEntry->ContributingModulatorValues[ContributingModulatorIndex]
147   Если (ContributingEntries.ContainsByPredicate([ContributorModulatorId](const TSharedPtr<UE::Audio::Insights::IDashboardDataViewEntry>& ExistingEntry) { const FAudioModulationDashboardEntry& ExistingAudioModulationEntry = FAudioModulationDashboardEntry::CastEntry(*ExistingEntry); return (ExistingAudioModulationEntry.ModulatorId == ContributorModulatorId); }))
153     Объявляет — const FAudioModulationDashboardEntry AudioModulationEntryToCopy = FAudioModulationDashboardEntry::CastEntry(*ContributorEntry.Get());
154     Объявляет — TSharedPtr<FAudioModulationDashboardEntry> AudioModulationEntryCopy = MakeShared<FAudioModulationDashboardEntry>(AudioModulationEntryToCopy);
155     Вызывает ContributingEntries.Emplace(AudioModulationEntryCopy)
157   Иначе
159     Вызывает ContributingEntries.Emplace(ContributorEntry)
163 Вызывает ContributorsDashboard->UpdateEntries(ContributingEntries)
```

<a id="sym-103111"></a>

## AudioModulationInsights::FAudioModulationDashboardViewFactory::UpdateContributorWatchWindow::__anondd1a43030202

Plugins/AudioModulationInsights/Source/AudioModulationInsights/Private/Views/AudioModulationDashboardViewFactory.cpp, строка 148 · function

```
AudioModulationInsights::FAudioModulationDashboardViewFactory::UpdateContributorWatchWindow::__anondd1a43030202(const TSharedPtr<UE::Audio::Insights::IDashboardDataViewEntry>& ExistingEntry)
```

Лямбда AST · строки 148–151

```
147 Захват лямбды — [ContributorModulatorId]
149 Объявляет — const FAudioModulationDashboardEntry& ExistingAudioModulationEntry = FAudioModulationDashboardEntry::CastEntry(*ExistingEntry);
150 Возвращает (ExistingAudioModulationEntry.ModulatorId == ContributorModulatorId)
```

<a id="sym-103112"></a>

## AudioModulationInsights::FAudioModulationDashboardViewFactory::FilterByModulatorName

Plugins/AudioModulationInsights/Source/AudioModulationInsights/Private/Views/AudioModulationDashboardViewFactory.cpp, строка 166 · function

```
void AudioModulationInsights::FAudioModulationDashboardViewFactory::FilterByModulatorName()
```

AST · строки 166–175

```
168 Объявляет — const FString FilterString = GetSearchFilterText().ToString();
169 Вызывает FTraceTableDashboardViewFactory::FilterEntries<FAudioModulationTraceProvider>([&FilterString](const UE::Audio::Insights::IDashboardDataViewEntry& Entry) { const FAudioModulationDashboardEntry& AudioModulationEntry = FAudioModulationDashboardEntry::CastEntry(Entry); return AudioModulationEntry.DisplayName.Contains(FilterString); })
```

<a id="sym-103113"></a>

## AudioModulationInsights::FAudioModulationDashboardViewFactory::FilterByModulatorName::__anondd1a43030302

Plugins/AudioModulationInsights/Source/AudioModulationInsights/Private/Views/AudioModulationDashboardViewFactory.cpp, строка 170 · function

```
AudioModulationInsights::FAudioModulationDashboardViewFactory::FilterByModulatorName::__anondd1a43030302(const UE::Audio::Insights::IDashboardDataViewEntry& Entry)
```

Лямбда AST · строки 170–174

```
169 Захват лямбды — [&FilterString]
171 Объявляет — const FAudioModulationDashboardEntry& AudioModulationEntry = FAudioModulationDashboardEntry::CastEntry(Entry);
173 Возвращает AudioModulationEntry.DisplayName.Contains(FilterString)
```

<a id="sym-103114"></a>

## AudioModulationInsights::FAudioModulationDashboardViewFactory::FilterByModulatorType

Plugins/AudioModulationInsights/Source/AudioModulationInsights/Private/Views/AudioModulationDashboardViewFactory.cpp, строка 177 · function

```
void AudioModulationInsights::FAudioModulationDashboardViewFactory::FilterByModulatorType()
```

AST · строки 177–206

```
179 Объявляет — TArray<TSharedPtr<UE::Audio::Insights::IDashboardDataViewEntry>> EntriesToFilterOut;
181 Объявляет — const EModulatorTraceType ComboBoxSelectedModulatorTypesEnum = ComboBoxSelectedModulatorTypes.IsValid() ? ComboBoxSelectedModulatorTypes->Key : EModulatorTraceType::COUNT;
183 Перебор — for (const TSharedPtr<UE::Audio::Insights::IDashboardDataViewEntry>& Entry : DataViewEntries)
185   Если (Entry.IsValid())
187     Объявляет — const FAudioModulationDashboardEntry& AudioModulationEntry = FAudioModulationDashboardEntry::CastEntry(*Entry);
189     Если (ComboBoxSelectedModulatorTypesEnum != EModulatorTraceType::COUNT)
191       Если ((ComboBoxSelectedModulatorTypesEnum == EModulatorTraceType::ControlBus && AudioModulationEntry.ModulatorType != EModulatorTraceType::ControlBus) || (ComboBoxSelectedModulatorTypesEnum == EModulatorTraceType::ControlBusMix && AudioModulationEntry.ModulatorType != EModulatorTraceType::ControlBusMix) || (ComboBoxSelectedModulatorTypesEnum == EModulatorTraceType::Generator && AudioModulationEntry.ModulatorType != EModulatorTraceType::Generator) || (ComboBoxSelectedModulatorTypesEnum == EModulatorTraceType::ParameterPatch && AudioModulationEntry.ModulatorType != EModulatorTraceType::ParameterPatch))
196         Вызывает EntriesToFilterOut.Emplace(Entry)
202 Перебор — for (const TSharedPtr<UE::Audio::Insights::IDashboardDataViewEntry>& Entry : EntriesToFilterOut)
204   Вызывает DataViewEntries.Remove(Entry)
```

<a id="sym-103115"></a>

## AudioModulationInsights::FAudioModulationDashboardViewFactory::GetIcon

Plugins/AudioModulationInsights/Source/AudioModulationInsights/Private/Views/AudioModulationDashboardViewFactory.cpp, строка 208 · function

```
FSlateIcon AudioModulationInsights::FAudioModulationDashboardViewFactory::GetIcon() const
```

AST · строки 208–211

```
210 Возвращает FAudioModulationInsightsStyle::Get().CreateIcon("ControlBusMix")
```

<a id="sym-103116"></a>

## AudioModulationInsights::FAudioModulationDashboardViewFactory::GetDefaultTabStack

Plugins/AudioModulationInsights/Source/AudioModulationInsights/Private/Views/AudioModulationDashboardViewFactory.cpp, строка 213 · function

```
UE::Audio::Insights::EDefaultDashboardTabStack AudioModulationInsights::FAudioModulationDashboardViewFactory::GetDefaultTabStack() const
```

AST · строки 213–216

```
215 Возвращает UE::Audio::Insights::EDefaultDashboardTabStack::Analysis
```

<a id="sym-103117"></a>

## AudioModulationInsights::FAudioModulationDashboardViewFactory::MakeWidget

Plugins/AudioModulationInsights/Source/AudioModulationInsights/Private/Views/AudioModulationDashboardViewFactory.cpp, строка 218 · function

```
TSharedRef<SWidget> AudioModulationInsights::FAudioModulationDashboardViewFactory::MakeWidget(TSharedRef<SDockTab> OwnerTab,const FSpawnTabArgs & SpawnTabArgs)
```

AST · строки 218–278

```
220 Объявляет — TSharedRef<SWidget> TableDashboardWidget = UE::Audio::Insights::FTraceTableDashboardViewFactory::MakeWidget(OwnerTab, SpawnTabArgs);
221 Объявляет — TSharedRef<SWidget> ContributorsDashboardWidget = ContributorsDashboard->MakeWidget(OwnerTab, SpawnTabArgs);
223 Если (FilteredEntriesListView.IsValid())
225   Вызывает FilteredEntriesListView->SetSelectionMode(ESelectionMode::SingleToggle)
228 Возвращает SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Fill) .Padding(0.0f, 0.0f, 0.0f, 6.0f) [ MakeModulatorTypeFilterWidget() ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("WhiteBrush")) .BorderBackgroundColor(FLinearColor::Black) [ SNew(SSpacer) .Size(FVector2D(0.0f, 0.1f)) ] ] + SVerticalBox::Slot() .FillHeight(1.0f) [ // Dashboard and contributors dashboard SNew(SSplitter) .Orientation(Orient_Horizontal) + SSplitter::Slot() .Value(0.5f) [ SNew(SVerticalBox) + SVerticalBox::Slot() [ TableDashboardWidget ] ] + SSplitter::Slot() .Value(0.5f) [ SNew(SVerticalBox) .Visibility_Lambda([this]() { return IsContributorWindowVisible() ? EVisibility::Visible : EVisibility::Collapsed; }) + SVerticalBox::Slot() [ ContributorsDashboardWidget ] ] ]
```

<a id="sym-103118"></a>

## AudioModulationInsights::FAudioModulationDashboardViewFactory::MakeWidget::__anondd1a43030402

Plugins/AudioModulationInsights/Source/AudioModulationInsights/Private/Views/AudioModulationDashboardViewFactory.cpp, строка 269 · function

```
AudioModulationInsights::FAudioModulationDashboardViewFactory::MakeWidget::__anondd1a43030402()
```

Лямбда AST · строки 269–271

```
268 Захват лямбды — [this]
270 Возвращает IsContributorWindowVisible() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-103119"></a>

## AudioModulationInsights::FAudioModulationDashboardViewFactory::GetColumns

Plugins/AudioModulationInsights/Source/AudioModulationInsights/Private/Views/AudioModulationDashboardViewFactory.cpp, строка 280 · function

```
const TMap<FName,UE::Audio::Insights::FTraceTableDashboardViewFactory::FColumnData> & AudioModulationInsights::FAudioModulationDashboardViewFactory::GetColumns() const
```

Границы Ctags · строки 280–366

```
282 Объявляет — auto CreateColumnData = []() { using namespace UE::Audio::Insights; return TMap<FName, FTraceTableDashboardViewFactory::FColumnData> { { ModulatorColumnNames::ModulatorIDColumnName, { LOCTEXT("AudioModulation_ModulatorIDColumnName", "Modulator ID"), [](const IDashboardDataViewEntry& InData) { return FText::AsNumber(FAudioModulationDashboardEntry::CastEntry(InData).ModulatorId); }, nullptr, true /* bDefaultHidden */, 0.08f /* FillWidth */ } }, { ModulatorColumnNames::ModulatorNameColumnName, { LOCTEXT("AudioModulation_ModulatorNameColumnName", "Modulator Name"), [](const IDashboardDataViewEntry& InData) { return FText::FromString(FAudioModulationDashboardEntry::CastEntry(InData).DisplayName); }, nullptr /* GetIconName */, false /* bDefaultHidden */, 0.15f /* FillWidth */ } }, { ModulatorColumnNames::ModulatorTypeColumnName, { LOCTEXT("AudioModulation_ModulatorTypeColumnName", "Modulator Type"), [](const IDashboardDataViewEntry& InData) { return GetModulatorTraceTypeName(FAudioModulationDashboardEntry::CastEntry(InData).ModulatorType); }, [](const IDashboardDataViewEntry& InData) { switch (FAudioModulationDashboardEntry::CastEntry(InData).ModulatorType) { case EModulatorTraceType::ControlBus: return "AudioInsights.Icon.Modulation.ControlBus"; case EModulatorTraceType::ControlBusMix: return "AudioInsights.Icon.Modulation.ControlBusMix"; case EModulatorTraceType::Generator: return "AudioInsights.Icon.Modulation.Generator"; case EModulatorTraceType::ParameterPatch: return "AudioInsights.Icon.Modulation.ParameterPatch"; case EModulatorTraceType::COUNT: break; } return ""; }, false /* bDefaultHidden */, 0.15f /* FillWidth */ } }, { ModulatorColumnNames::ModulatorValueColumnName, { LOCTEXT("AudioModulation_ModulatorValueColumnName", "Modulator Value"), [](const IDashboardDataViewEntry& InData) { const FAudioModulationDashboardEntry& CastedInData = FAudioModulationDashboardEntry::CastEntry(InData); if (CastedInData.ModulatorType == EModulatorTraceType::ControlBusMix) { return FText() /* LOCTEXT("AudioModulation_ModulatorValueBusMix", "") */; } return FText::AsNumber(CastedInData.Value, FSlateStyle::Get().GetLinearVolumeFloatFormat()); }, nullptr /* GetIconName */, false /* bDefaultHidden */, 0.15f /* FillWidth */ } }, { ModulatorColumnNames::ModulatorBypassedColumnName, { LOCTEXT("AudioModulation_ModulatorBypassedColumnName", "Bypassed"), [](const IDashboardDataViewEntry& InData) { return FText::GetEmpty(); }, [](const IDashboardDataViewEntry& InData) { return FAudioModulationDashboardEntry::CastEntry(InData).bIsBypassed ? "AudioInsights.Icon.CheckBoxCheck" : "AudioInsights.Icon.CheckBoxIndeterminate"; }, false /* bDefaultHidden */, 0.08f /* FillWidth */ } } }; };
364 Объявляет — static const TMap<FName, FTraceTableDashboardViewFactory::FColumnData> ColumnData = CreateColumnData();
365 Возвращает ColumnData
```

<a id="sym-103120"></a>

## AudioModulationInsights::FAudioModulationDashboardViewFactory::GetColumns::__anondd1a43030502

Plugins/AudioModulationInsights/Source/AudioModulationInsights/Private/Views/AudioModulationDashboardViewFactory.cpp, строка 283 · function

```
AudioModulationInsights::FAudioModulationDashboardViewFactory::GetColumns::__anondd1a43030502()
```

Лямбда AST · строки 283–363

```
282 Захват лямбды — []
284 Объявляет — using namespace UE::Audio::Insights;
286 Возвращает TMap<FName, FTraceTableDashboardViewFactory::FColumnData> { { ModulatorColumnNames::ModulatorIDColumnName, { LOCTEXT("AudioModulation_ModulatorIDColumnName", "Modulator ID"), [](const IDashboardDataViewEntry& InData) { return FText::AsNumber(FAudioModulationDashboardEntry::CastEntry(InData).ModulatorId); }, nullptr, true /* bDefaultHidden */, 0.08f /* FillWidth */ } }, { ModulatorColumnNames::ModulatorNameColumnName, { LOCTEXT("AudioModulation_ModulatorNameColumnName", "Modulator Name"), [](const IDashboardDataViewEntry& InData) { return FText::FromString(FAudioModulationDashboardEntry::CastEntry(InData).DisplayName); }, nullptr /* GetIconName */, false /* bDefaultHidden */, 0.15f /* FillWidth */ } }, { ModulatorColumnNames::ModulatorTypeColumnName, { LOCTEXT("AudioModulation_ModulatorTypeColumnName", "Modulator Type"), [](const IDashboardDataViewEntry& InData) { return GetModulatorTraceTypeName(FAudioModulationDashboardEntry::CastEntry(InData).ModulatorType); }, [](const IDashboardDataViewEntry& InData) { switch (FAudioModulationDashboardEntry::CastEntry(InData).ModulatorType) { case EModulatorTraceType::ControlBus: return "AudioInsights.Icon.Modulation.ControlBus"; case EModulatorTraceType::ControlBusMix: return "AudioInsights.Icon.Modulation.ControlBusMix"; case EModulatorTraceType::Generator: return "AudioInsights.Icon.Modulation.Generator"; case EModulatorTraceType::ParameterPatch: return "AudioInsights.Icon.Modulation.ParameterPatch"; case EModulatorTraceType::COUNT: break; } return ""; }, false /* bDefaultHidden */, 0.15f /* FillWidth */ } }, { ModulatorColumnNames::ModulatorValueColumnName, { LOCTEXT("AudioModulation_ModulatorValueColumnName", "Modulator Value"), [](const IDashboardDataViewEntry& InData) { const FAudioModulationDashboardEntry& CastedInData = FAudioModulationDashboardEntry::CastEntry(InData); if (CastedInData.ModulatorType == EModulatorTraceType::ControlBusMix) { return FText() /* LOCTEXT("AudioModulation_ModulatorValueBusMix", "") */; } return FText::AsNumber(CastedInData.Value, FSlateStyle::Get().GetLinearVolumeFloatFormat()); }, nullptr /* GetIconName */, false /* bDefaultHidden */, 0.15f /* FillWidth */ } }, { ModulatorColumnNames::ModulatorBypassedColumnName, { LOCTEXT("AudioModulation_ModulatorBypassedColumnName", "Bypassed"), [](const IDashboardDataViewEntry& InData) { return FText::GetEmpty(); }, [](const IDashboardDataViewEntry& InData) { return FAudioModulationDashboardEntry::CastEntry(InData).bIsBypassed ? "AudioInsights.Icon.CheckBoxCheck" : "AudioInsights.Icon.CheckBoxIndeterminate"; }, false /* bDefaultHidden */, 0.08f /* FillWidth */ } } }
```

<a id="sym-103121"></a>

## AudioModulationInsights::FAudioModulationDashboardViewFactory::GetColumns::__anondd1a43030502::__anondd1a43030602

Plugins/AudioModulationInsights/Source/AudioModulationInsights/Private/Views/AudioModulationDashboardViewFactory.cpp, строка 292 · function

```
AudioModulationInsights::FAudioModulationDashboardViewFactory::GetColumns::__anondd1a43030502::__anondd1a43030602(const IDashboardDataViewEntry& InData)
```

Лямбда AST · строки 292–292

```
292 Захват лямбды — []
292 Возвращает FText::AsNumber(FAudioModulationDashboardEntry::CastEntry(InData).ModulatorId)
```

<a id="sym-103122"></a>

## AudioModulationInsights::FAudioModulationDashboardViewFactory::GetColumns::__anondd1a43030502::__anondd1a43030702

Plugins/AudioModulationInsights/Source/AudioModulationInsights/Private/Views/AudioModulationDashboardViewFactory.cpp, строка 302 · function

```
AudioModulationInsights::FAudioModulationDashboardViewFactory::GetColumns::__anondd1a43030502::__anondd1a43030702(const IDashboardDataViewEntry& InData)
```

Лямбда AST · строки 302–302

```
302 Захват лямбды — []
302 Возвращает FText::FromString(FAudioModulationDashboardEntry::CastEntry(InData).DisplayName)
```

<a id="sym-103123"></a>

## AudioModulationInsights::FAudioModulationDashboardViewFactory::GetColumns::__anondd1a43030502::__anondd1a43030802

Plugins/AudioModulationInsights/Source/AudioModulationInsights/Private/Views/AudioModulationDashboardViewFactory.cpp, строка 313 · function

```
AudioModulationInsights::FAudioModulationDashboardViewFactory::GetColumns::__anondd1a43030502::__anondd1a43030802(const IDashboardDataViewEntry& InData)
```

Лямбда AST · строки 313–315

```
312 Захват лямбды — []
314 Возвращает GetModulatorTraceTypeName(FAudioModulationDashboardEntry::CastEntry(InData).ModulatorType)
```

<a id="sym-103124"></a>

## AudioModulationInsights::FAudioModulationDashboardViewFactory::GetColumns::__anondd1a43030502::__anondd1a43030902

Plugins/AudioModulationInsights/Source/AudioModulationInsights/Private/Views/AudioModulationDashboardViewFactory.cpp, строка 317 · function

```
AudioModulationInsights::FAudioModulationDashboardViewFactory::GetColumns::__anondd1a43030502::__anondd1a43030902(const IDashboardDataViewEntry& InData)
```

Лямбда AST · строки 317–328

```
316 Захват лямбды — []
318 Выбор ветви — switch (FAudioModulationDashboardEntry::CastEntry(InData).ModulatorType)
320   Ветка EModulatorTraceType::ControlBus
320     Возвращает "AudioInsights.Icon.Modulation.ControlBus"
321   Ветка EModulatorTraceType::ControlBusMix
321     Возвращает "AudioInsights.Icon.Modulation.ControlBusMix"
322   Ветка EModulatorTraceType::Generator
322     Возвращает "AudioInsights.Icon.Modulation.Generator"
323   Ветка EModulatorTraceType::ParameterPatch
323     Возвращает "AudioInsights.Icon.Modulation.ParameterPatch"
324   Ветка EModulatorTraceType::COUNT
324     Выходит из ближайшего цикла или switch — break;
327 Возвращает ""
```

<a id="sym-103125"></a>

## AudioModulationInsights::FAudioModulationDashboardViewFactory::GetColumns::__anondd1a43030502::__anondd1a43030a02

Plugins/AudioModulationInsights/Source/AudioModulationInsights/Private/Views/AudioModulationDashboardViewFactory.cpp, строка 338 · function

```
AudioModulationInsights::FAudioModulationDashboardViewFactory::GetColumns::__anondd1a43030502::__anondd1a43030a02(const IDashboardDataViewEntry& InData)
```

Лямбда AST · строки 338–346

```
337 Захват лямбды — []
339 Объявляет — const FAudioModulationDashboardEntry& CastedInData = FAudioModulationDashboardEntry::CastEntry(InData);
340 Если (CastedInData.ModulatorType == EModulatorTraceType::ControlBusMix)
342   Возвращает FText() /* LOCTEXT("AudioModulation_ModulatorValueBusMix", "") */
345 Возвращает FText::AsNumber(CastedInData.Value, FSlateStyle::Get().GetLinearVolumeFloatFormat())
```

<a id="sym-103126"></a>

## AudioModulationInsights::FAudioModulationDashboardViewFactory::GetColumns::__anondd1a43030502::__anondd1a43030b02

Plugins/AudioModulationInsights/Source/AudioModulationInsights/Private/Views/AudioModulationDashboardViewFactory.cpp, строка 356 · function

```
AudioModulationInsights::FAudioModulationDashboardViewFactory::GetColumns::__anondd1a43030502::__anondd1a43030b02(const IDashboardDataViewEntry& InData)
```

Лямбда AST · строки 356–356

```
356 Захват лямбды — []
356 Возвращает FText::GetEmpty()
```

<a id="sym-103127"></a>

## AudioModulationInsights::FAudioModulationDashboardViewFactory::GetColumns::__anondd1a43030502::__anondd1a43030c02

Plugins/AudioModulationInsights/Source/AudioModulationInsights/Private/Views/AudioModulationDashboardViewFactory.cpp, строка 357 · function

```
AudioModulationInsights::FAudioModulationDashboardViewFactory::GetColumns::__anondd1a43030502::__anondd1a43030c02(const IDashboardDataViewEntry& InData)
```

Лямбда AST · строки 357–357

```
357 Захват лямбды — []
357 Возвращает FAudioModulationDashboardEntry::CastEntry(InData).bIsBypassed ? "AudioInsights.Icon.CheckBoxCheck" : "AudioInsights.Icon.CheckBoxIndeterminate"
```

<a id="sym-103128"></a>

## AudioModulationInsights::FAudioModulationDashboardViewFactory::MakeModulatorTypeFilterWidget

Plugins/AudioModulationInsights/Source/AudioModulationInsights/Private/Views/AudioModulationDashboardViewFactory.cpp, строка 368 · function

```
TSharedRef<SWidget> AudioModulationInsights::FAudioModulationDashboardViewFactory::MakeModulatorTypeFilterWidget()
```

AST · строки 368–431

```
370 Если (ComboBoxModulatorTypes.IsEmpty())
372   Вызывает ComboBoxModulatorTypes.Emplace(MakeShared<FComboBoxSelectionItem>(EModulatorTraceType::COUNT, LOCTEXT("AudioModulationComboBoxFilter_ModulatorTypeAll", "Modulator Type: All")))
373   Вызывает ComboBoxModulatorTypes.Emplace(MakeShared<FComboBoxSelectionItem>(EModulatorTraceType::ControlBus, LOCTEXT("AudioModulationComboBoxFilter_ModulatorTypeBus", "Modulator Type: Control Bus")))
374   Вызывает ComboBoxModulatorTypes.Emplace(MakeShared<FComboBoxSelectionItem>(EModulatorTraceType::ControlBusMix, LOCTEXT("AudioModulationComboBoxFilter_ModulatorTypeBusMix", "Modulator Type: Bus Mix")))
375   Вызывает ComboBoxModulatorTypes.Emplace(MakeShared<FComboBoxSelectionItem>(EModulatorTraceType::Generator, LOCTEXT("AudioModulationComboBoxFilter_ModulatorTypeGenerator", "Modulator Type: Generator")))
376   Вызывает ComboBoxModulatorTypes.Emplace(MakeShared<FComboBoxSelectionItem>(EModulatorTraceType::ParameterPatch, LOCTEXT("AudioModulationComboBoxFilter_ModulatorTypePatch", "Modulator Type: Parameter Patch")))
378   Записывает в ComboBoxSelectedModulatorTypes значение ComboBoxModulatorTypes[0]
381 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(2.0f, 10.0f, 0.0f, 0.0f) [ SNew(STextBlock) .Margin(FMargin(0.0, 2.0, 0.0, 0.0)) ] + SHorizontalBox::Slot() .MaxWidth(2.0f) .Padding(0.0f, 10.0f, 0.0f, 0.0f) [ SNew(SBox) ] + SHorizontalBox::Slot() .AutoWidth() .HAlign(EHorizontalAlignment::HAlign_Center) .Padding(0.0f, 10.0f, 0.0f, 0.0f) [ SNew(SComboBox<TSharedPtr<FComboBoxSelectionItem>>) .OptionsSource(&ComboBoxModulatorTypes) .OnGenerateWidget_Lambda([this](const TSharedPtr<FComboBoxSelectionItem>& ModulatingSourceTypePtr) { const FText ModulatingSourceTypeDisplayName = ModulatingSourceTypePtr.IsValid() ? ModulatingSourceTypePtr->Value /*DisplayName*/ : FText::GetEmpty(); return SNew(STextBlock) .Text(ModulatingSourceTypeDisplayName); }) .OnSelectionChanged_Lambda([this](TSharedPtr<FComboBoxSelectionItem> InComboBoxSelectedModulatorTypesPtr, ESelectInfo::Type) { if (InComboBoxSelectedModulatorTypesPtr.IsValid()) { ComboBoxSelectedModulatorTypes = InComboBoxSelectedModulatorTypesPtr; UpdateFilterReason = EProcessReason::FilterUpdated; } }) [ SNew(STextBlock) .Text_Lambda([this]() { const int32 FoundIndex = ComboBoxModulatorTypes.Find(ComboBoxSelectedModulatorTypes); if (ComboBoxModulatorTypes.IsValidIndex(FoundIndex) && ComboBoxModulatorTypes[FoundIndex].IsValid()) { return ComboBoxModulatorTypes[FoundIndex]->Value; } return FText::GetEmpty(); }) ] ]
```

<a id="sym-103129"></a>

## AudioModulationInsights::FAudioModulationDashboardViewFactory::MakeModulatorTypeFilterWidget::__anondd1a43030d02

Plugins/AudioModulationInsights/Source/AudioModulationInsights/Private/Views/AudioModulationDashboardViewFactory.cpp, строка 403 · function

```
AudioModulationInsights::FAudioModulationDashboardViewFactory::MakeModulatorTypeFilterWidget::__anondd1a43030d02(const TSharedPtr<FComboBoxSelectionItem>& ModulatingSourceTypePtr)
```

Лямбда AST · строки 403–408

```
402 Захват лямбды — [this]
404 Объявляет — const FText ModulatingSourceTypeDisplayName = ModulatingSourceTypePtr.IsValid() ? ModulatingSourceTypePtr->Value /*DisplayName*/ : FText::GetEmpty();
406 Возвращает SNew(STextBlock) .Text(ModulatingSourceTypeDisplayName)
```

<a id="sym-103130"></a>

## AudioModulationInsights::FAudioModulationDashboardViewFactory::MakeModulatorTypeFilterWidget::__anondd1a43030e02

Plugins/AudioModulationInsights/Source/AudioModulationInsights/Private/Views/AudioModulationDashboardViewFactory.cpp, строка 410 · function

```
AudioModulationInsights::FAudioModulationDashboardViewFactory::MakeModulatorTypeFilterWidget::__anondd1a43030e02(TSharedPtr<FComboBoxSelectionItem> InComboBoxSelectedModulatorTypesPtr, ESelectInfo::Type)
```

Лямбда AST · строки 410–416

```
409 Захват лямбды — [this]
411 Если (InComboBoxSelectedModulatorTypesPtr.IsValid())
413   Записывает в ComboBoxSelectedModulatorTypes значение InComboBoxSelectedModulatorTypesPtr
414   Записывает в UpdateFilterReason значение EProcessReason::FilterUpdated
```

<a id="sym-103131"></a>

## AudioModulationInsights::FAudioModulationDashboardViewFactory::MakeModulatorTypeFilterWidget::__anondd1a43030f02

Plugins/AudioModulationInsights/Source/AudioModulationInsights/Private/Views/AudioModulationDashboardViewFactory.cpp, строка 420 · function

```
AudioModulationInsights::FAudioModulationDashboardViewFactory::MakeModulatorTypeFilterWidget::__anondd1a43030f02()
```

Лямбда AST · строки 420–428

```
419 Захват лямбды — [this]
421 Объявляет — const int32 FoundIndex = ComboBoxModulatorTypes.Find(ComboBoxSelectedModulatorTypes);
422 Если (ComboBoxModulatorTypes.IsValidIndex(FoundIndex) && ComboBoxModulatorTypes[FoundIndex].IsValid())
424   Возвращает ComboBoxModulatorTypes[FoundIndex]->Value
427 Возвращает FText::GetEmpty()
```

<a id="sym-103132"></a>

## AudioModulationInsights::FAudioModulationDashboardViewFactory::SortTable

Plugins/AudioModulationInsights/Source/AudioModulationInsights/Private/Views/AudioModulationDashboardViewFactory.cpp, строка 433 · function

```
void AudioModulationInsights::FAudioModulationDashboardViewFactory::SortTable()
```

AST · строки 433–529

```
435 Объявляет — using namespace UE::Audio::Insights;
437 Если (SortByColumn == ModulatorColumnNames::ModulatorIDColumnName)
439   Если (SortMode == EColumnSortMode::Ascending)
441     Вызывает DataViewEntries.Sort([](const TSharedPtr<IDashboardDataViewEntry>& A, const TSharedPtr<IDashboardDataViewEntry>& B) { const FAudioModulationDashboardEntry& AData = FAudioModulationDashboardEntry::CastEntry(*A.Get()); const FAudioModulationDashboardEntry& BData = FAudioModulationDashboardEntry::CastEntry(*B.Get()); return AData.ModulatorId < BData.ModulatorId; })
449   Иначе
449     Если (SortMode == EColumnSortMode::Descending)
451       Вызывает DataViewEntries.Sort([](const TSharedPtr<IDashboardDataViewEntry>& A, const TSharedPtr<IDashboardDataViewEntry>& B) { const FAudioModulationDashboardEntry& AData = FAudioModulationDashboardEntry::CastEntry(*A.Get()); const FAudioModulationDashboardEntry& BData = FAudioModulationDashboardEntry::CastEntry(*B.Get()); return BData.ModulatorId < AData.ModulatorId; })
460 Иначе
460   Если (SortByColumn == ModulatorColumnNames::ModulatorNameColumnName)
462     Если (SortMode == EColumnSortMode::Ascending)
464       Вызывает DataViewEntries.Sort([](const TSharedPtr<IDashboardDataViewEntry>& A, const TSharedPtr<IDashboardDataViewEntry>& B) { const FAudioModulationDashboardEntry& AData = FAudioModulationDashboardEntry::CastEntry(*A.Get()); const FAudioModulationDashboardEntry& BData = FAudioModulationDashboardEntry::CastEntry(*B.Get()); return AData.DisplayName.ToLower() < BData.DisplayName.ToLower(); })
472     Иначе
472       Если (SortMode == EColumnSortMode::Descending)
474         Вызывает DataViewEntries.Sort([](const TSharedPtr<IDashboardDataViewEntry>& A, const TSharedPtr<IDashboardDataViewEntry>& B) { const FAudioModulationDashboardEntry& AData = FAudioModulationDashboardEntry::CastEntry(*A.Get()); const FAudioModulationDashboardEntry& BData = FAudioModulationDashboardEntry::CastEntry(*B.Get()); return BData.DisplayName.ToLower() < AData.DisplayName.ToLower(); })
483   Иначе
483     Если (SortByColumn == ModulatorColumnNames::ModulatorTypeColumnName)
485       Если (SortMode == EColumnSortMode::Ascending)
487         Вызывает DataViewEntries.Sort([](const TSharedPtr<IDashboardDataViewEntry>& A, const TSharedPtr<IDashboardDataViewEntry>& B) { const FAudioModulationDashboardEntry& AData = FAudioModulationDashboardEntry::CastEntry(*A.Get()); const FAudioModulationDashboardEntry& BData = FAudioModulationDashboardEntry::CastEntry(*B.Get()); return AData.ModulatorType < BData.ModulatorType; })
495       Иначе
495         Если (SortMode == EColumnSortMode::Descending)
497           Вызывает DataViewEntries.Sort([](const TSharedPtr<IDashboardDataViewEntry>& A, const TSharedPtr<IDashboardDataViewEntry>& B) { const FAudioModulationDashboardEntry& AData = FAudioModulationDashboardEntry::CastEntry(*A.Get()); const FAudioModulationDashboardEntry& BData = FAudioModulationDashboardEntry::CastEntry(*B.Get()); return BData.ModulatorType < AData.ModulatorType; })
506     Иначе
506       Если (SortByColumn == ModulatorColumnNames::ModulatorValueColumnName)
508         Если (SortMode == EColumnSortMode::Ascending)
510           Вызывает DataViewEntries.Sort([](const TSharedPtr<IDashboardDataViewEntry>& A, const TSharedPtr<IDashboardDataViewEntry>& B) { const FAudioModulationDashboardEntry& AData = FAudioModulationDashboardEntry::CastEntry(*A.Get()); const FAudioModulationDashboardEntry& BData = FAudioModulationDashboardEntry::CastEntry(*B.Get()); return AData.Value < BData.Value; })
518         Иначе
518           Если (SortMode == EColumnSortMode::Descending)
520             Вызывает DataViewEntries.Sort([](const TSharedPtr<IDashboardDataViewEntry>& A, const TSharedPtr<IDashboardDataViewEntry>& B) { const FAudioModulationDashboardEntry& AData = FAudioModulationDashboardEntry::CastEntry(*A.Get()); const FAudioModulationDashboardEntry& BData = FAudioModulationDashboardEntry::CastEntry(*B.Get()); return BData.Value < AData.Value; })
```

<a id="sym-103133"></a>

## AudioModulationInsights::FAudioModulationDashboardViewFactory::SortTable::__anondd1a43031002

Plugins/AudioModulationInsights/Source/AudioModulationInsights/Private/Views/AudioModulationDashboardViewFactory.cpp, строка 442 · function

```
AudioModulationInsights::FAudioModulationDashboardViewFactory::SortTable::__anondd1a43031002(const TSharedPtr<IDashboardDataViewEntry>& A, const TSharedPtr<IDashboardDataViewEntry>& B)
```

Лямбда AST · строки 442–447

```
441 Захват лямбды — []
443 Объявляет — const FAudioModulationDashboardEntry& AData = FAudioModulationDashboardEntry::CastEntry(*A.Get());
444 Объявляет — const FAudioModulationDashboardEntry& BData = FAudioModulationDashboardEntry::CastEntry(*B.Get());
446 Возвращает AData.ModulatorId < BData.ModulatorId
```

<a id="sym-103134"></a>

## AudioModulationInsights::FAudioModulationDashboardViewFactory::SortTable::__anondd1a43031102

Plugins/AudioModulationInsights/Source/AudioModulationInsights/Private/Views/AudioModulationDashboardViewFactory.cpp, строка 452 · function

```
AudioModulationInsights::FAudioModulationDashboardViewFactory::SortTable::__anondd1a43031102(const TSharedPtr<IDashboardDataViewEntry>& A, const TSharedPtr<IDashboardDataViewEntry>& B)
```

Лямбда AST · строки 452–457

```
451 Захват лямбды — []
453 Объявляет — const FAudioModulationDashboardEntry& AData = FAudioModulationDashboardEntry::CastEntry(*A.Get());
454 Объявляет — const FAudioModulationDashboardEntry& BData = FAudioModulationDashboardEntry::CastEntry(*B.Get());
456 Возвращает BData.ModulatorId < AData.ModulatorId
```

<a id="sym-103135"></a>

## AudioModulationInsights::FAudioModulationDashboardViewFactory::SortTable::__anondd1a43031202

Plugins/AudioModulationInsights/Source/AudioModulationInsights/Private/Views/AudioModulationDashboardViewFactory.cpp, строка 465 · function

```
AudioModulationInsights::FAudioModulationDashboardViewFactory::SortTable::__anondd1a43031202(const TSharedPtr<IDashboardDataViewEntry>& A, const TSharedPtr<IDashboardDataViewEntry>& B)
```

Лямбда AST · строки 465–470

```
464 Захват лямбды — []
466 Объявляет — const FAudioModulationDashboardEntry& AData = FAudioModulationDashboardEntry::CastEntry(*A.Get());
467 Объявляет — const FAudioModulationDashboardEntry& BData = FAudioModulationDashboardEntry::CastEntry(*B.Get());
469 Возвращает AData.DisplayName.ToLower() < BData.DisplayName.ToLower()
```

<a id="sym-103136"></a>

## AudioModulationInsights::FAudioModulationDashboardViewFactory::SortTable::__anondd1a43031302

Plugins/AudioModulationInsights/Source/AudioModulationInsights/Private/Views/AudioModulationDashboardViewFactory.cpp, строка 475 · function

```
AudioModulationInsights::FAudioModulationDashboardViewFactory::SortTable::__anondd1a43031302(const TSharedPtr<IDashboardDataViewEntry>& A, const TSharedPtr<IDashboardDataViewEntry>& B)
```

Лямбда AST · строки 475–480

```
474 Захват лямбды — []
476 Объявляет — const FAudioModulationDashboardEntry& AData = FAudioModulationDashboardEntry::CastEntry(*A.Get());
477 Объявляет — const FAudioModulationDashboardEntry& BData = FAudioModulationDashboardEntry::CastEntry(*B.Get());
479 Возвращает BData.DisplayName.ToLower() < AData.DisplayName.ToLower()
```

<a id="sym-103137"></a>

## AudioModulationInsights::FAudioModulationDashboardViewFactory::SortTable::__anondd1a43031402

Plugins/AudioModulationInsights/Source/AudioModulationInsights/Private/Views/AudioModulationDashboardViewFactory.cpp, строка 488 · function

```
AudioModulationInsights::FAudioModulationDashboardViewFactory::SortTable::__anondd1a43031402(const TSharedPtr<IDashboardDataViewEntry>& A, const TSharedPtr<IDashboardDataViewEntry>& B)
```

Лямбда AST · строки 488–493

```
487 Захват лямбды — []
489 Объявляет — const FAudioModulationDashboardEntry& AData = FAudioModulationDashboardEntry::CastEntry(*A.Get());
490 Объявляет — const FAudioModulationDashboardEntry& BData = FAudioModulationDashboardEntry::CastEntry(*B.Get());
492 Возвращает AData.ModulatorType < BData.ModulatorType
```

<a id="sym-103138"></a>

## AudioModulationInsights::FAudioModulationDashboardViewFactory::SortTable::__anondd1a43031502

Plugins/AudioModulationInsights/Source/AudioModulationInsights/Private/Views/AudioModulationDashboardViewFactory.cpp, строка 498 · function

```
AudioModulationInsights::FAudioModulationDashboardViewFactory::SortTable::__anondd1a43031502(const TSharedPtr<IDashboardDataViewEntry>& A, const TSharedPtr<IDashboardDataViewEntry>& B)
```

Лямбда AST · строки 498–503

```
497 Захват лямбды — []
499 Объявляет — const FAudioModulationDashboardEntry& AData = FAudioModulationDashboardEntry::CastEntry(*A.Get());
500 Объявляет — const FAudioModulationDashboardEntry& BData = FAudioModulationDashboardEntry::CastEntry(*B.Get());
502 Возвращает BData.ModulatorType < AData.ModulatorType
```

<a id="sym-103139"></a>

## AudioModulationInsights::FAudioModulationDashboardViewFactory::SortTable::__anondd1a43031602

Plugins/AudioModulationInsights/Source/AudioModulationInsights/Private/Views/AudioModulationDashboardViewFactory.cpp, строка 511 · function

```
AudioModulationInsights::FAudioModulationDashboardViewFactory::SortTable::__anondd1a43031602(const TSharedPtr<IDashboardDataViewEntry>& A, const TSharedPtr<IDashboardDataViewEntry>& B)
```

Лямбда AST · строки 511–516

```
510 Захват лямбды — []
512 Объявляет — const FAudioModulationDashboardEntry& AData = FAudioModulationDashboardEntry::CastEntry(*A.Get());
513 Объявляет — const FAudioModulationDashboardEntry& BData = FAudioModulationDashboardEntry::CastEntry(*B.Get());
515 Возвращает AData.Value < BData.Value
```

<a id="sym-103140"></a>

## AudioModulationInsights::FAudioModulationDashboardViewFactory::SortTable::__anondd1a43031702

Plugins/AudioModulationInsights/Source/AudioModulationInsights/Private/Views/AudioModulationDashboardViewFactory.cpp, строка 521 · function

```
AudioModulationInsights::FAudioModulationDashboardViewFactory::SortTable::__anondd1a43031702(const TSharedPtr<IDashboardDataViewEntry>& A, const TSharedPtr<IDashboardDataViewEntry>& B)
```

Лямбда AST · строки 521–526

```
520 Захват лямбды — []
522 Объявляет — const FAudioModulationDashboardEntry& AData = FAudioModulationDashboardEntry::CastEntry(*A.Get());
523 Объявляет — const FAudioModulationDashboardEntry& BData = FAudioModulationDashboardEntry::CastEntry(*B.Get());
525 Возвращает BData.Value < AData.Value
```

<a id="sym-103141"></a>

## AudioModulationInsights::FAudioModulationDashboardViewFactory::OnConstructContextMenu

Plugins/AudioModulationInsights/Source/AudioModulationInsights/Private/Views/AudioModulationDashboardViewFactory.cpp, строка 531 · function

```
TSharedPtr<SWidget> AudioModulationInsights::FAudioModulationDashboardViewFactory::OnConstructContextMenu()
```

AST · строки 531–547

```
533 Объявляет — const FAudioModulationInsightsCommands& Commands = FAudioModulationInsightsCommands::Get();
535 Объявляет — constexpr bool bShouldCloseWindowAfterMenuSelection = true;
536 Объявляет — FMenuBuilder MenuBuilder(bShouldCloseWindowAfterMenuSelection, CommandList);
538 Вызывает MenuBuilder.BeginSection("AudioModulationDashboardActions", LOCTEXT("AudioModulationActions_HeaderText", "Modulation Options"))
540 Вызывает MenuBuilder.AddMenuEntry(Commands.GetBrowseCommand(), NAME_None, TAttribute<FText>(), TAttribute<FText>(), UE::Audio::Insights::FSlateStyle::Get().CreateIcon("AudioInsights.Icon.SoundDashboard.Browse"))
541 Вызывает MenuBuilder.AddMenuEntry(Commands.GetEditCommand(), NAME_None, TAttribute<FText>(), TAttribute<FText>(), UE::Audio::Insights::FSlateStyle::Get().CreateIcon("AudioInsights.Icon.SoundDashboard.Edit"))
544 Вызывает MenuBuilder.EndSection()
546 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-103142"></a>

## AudioModulationInsights::FAudioModulationDashboardViewFactory::GetRowColor

Plugins/AudioModulationInsights/Source/AudioModulationInsights/Private/Views/AudioModulationDashboardViewFactory.cpp, строка 549 · function

```
FSlateColor AudioModulationInsights::FAudioModulationDashboardViewFactory::GetRowColor(const TSharedPtr<UE::Audio::Insights::IDashboardDataViewEntry> & InRowDataPtr)
```

AST · строки 549–563

```
551 Объявляет — const FAudioModulationDashboardEntry& CastedInData = FAudioModulationDashboardEntry::CastEntry(*InRowDataPtr);
552 Если (CastedInData.ModulatorId == SelectedModulatorId)
554   Возвращает ModulatorColors::SelectedModulator
557 Если (IsContributorWindowVisible() && (ContributorsDashboard->GetSelectedModulatorId() == CastedInData.ModulatorId))
559   Возвращает ModulatorColors::SelectedContributor
562 Возвращает ModulatorColors::Default
```

<a id="sym-103143"></a>

## AudioModulationInsights::FAudioModulationDashboardViewFactory::OnDataRowKeyInput

Plugins/AudioModulationInsights/Source/AudioModulationInsights/Private/Views/AudioModulationDashboardViewFactory.cpp, строка 565 · function

```
FReply AudioModulationInsights::FAudioModulationDashboardViewFactory::OnDataRowKeyInput(const FGeometry & InGeometry,const FKeyEvent & InKeyEvent) const
```

AST · строки 565–568

```
567 Возвращает (CommandList && CommandList->ProcessCommandBindings(InKeyEvent)) ? FReply::Handled() : FReply::Unhandled()
```

<a id="sym-103144"></a>

## AudioModulationInsights::FAudioModulationDashboardViewFactory::OnSelectionChanged

Plugins/AudioModulationInsights/Source/AudioModulationInsights/Private/Views/AudioModulationDashboardViewFactory.cpp, строка 570 · function

```
void AudioModulationInsights::FAudioModulationDashboardViewFactory::OnSelectionChanged(TSharedPtr<UE::Audio::Insights::IDashboardDataViewEntry> SelectedItem,ESelectInfo::Type SelectInfo)
```

AST · строки 570–602

```
572 Вызывает UE::Audio::Insights::FTraceObjectTableDashboardViewFactory::OnSelectionChanged(SelectedItem, SelectInfo)
574 Выбор ветви — switch (SelectInfo)
578   Ветка ESelectInfo::Type::OnKeyPress
579   Ветка ESelectInfo::Type::OnNavigation
580   Ветка ESelectInfo::Type::OnMouseClick
582     Вызывает ResetSelectedModulatorId()
583     Выходит из ближайшего цикла или switch — break;
585   Ветка ESelectInfo::Type::Direct
585     Выходит из ближайшего цикла или switch — break;
588 Если (SelectedItem.IsValid())
590   Объявляет — FAudioModulationDashboardEntry& AudioModulationEntry = FAudioModulationDashboardEntry::CastEntryMutable(*SelectedItem.Get());
591   Записывает в SelectedModulatorId значение AudioModulationEntry.ModulatorId
593   Если (ContributorsDashboard)
595     Вызывает ContributorsDashboard->OnMainWindowModulatorSelectionChanged(SelectedModulatorId)
601 Вызывает UpdateContributorWatchWindow()
```

<a id="sym-103145"></a>

## AudioModulationInsights::FAudioModulationDashboardViewFactory::IsModulatorSelected

Plugins/AudioModulationInsights/Source/AudioModulationInsights/Private/Views/AudioModulationDashboardViewFactory.cpp, строка 604 · function

```
bool AudioModulationInsights::FAudioModulationDashboardViewFactory::IsModulatorSelected() const
```

AST · строки 604–607

```
606 Возвращает (SelectedModulatorId != InvalidModulatorId)
```

<a id="sym-103146"></a>

## AudioModulationInsights::FAudioModulationDashboardViewFactory::IsContributorWindowVisible

Plugins/AudioModulationInsights/Source/AudioModulationInsights/Private/Views/AudioModulationDashboardViewFactory.cpp, строка 609 · function

```
bool AudioModulationInsights::FAudioModulationDashboardViewFactory::IsContributorWindowVisible() const
```

AST · строки 609–612

```
611 Возвращает (ContributorsDashboard && IsModulatorSelected())
```

<a id="sym-103147"></a>

## AudioModulationInsights::FAudioModulationDashboardViewFactory::ResetSelectedModulatorId

Plugins/AudioModulationInsights/Source/AudioModulationInsights/Private/Views/AudioModulationDashboardViewFactory.cpp, строка 614 · function

```
void AudioModulationInsights::FAudioModulationDashboardViewFactory::ResetSelectedModulatorId()
```

AST · строки 614–622

```
616 Записывает в SelectedModulatorId значение InvalidModulatorId
618 Если (ContributorsDashboard)
620   Вызывает ContributorsDashboard->ResetSelectedModulatorId()
```

<a id="sym-103148"></a>

## AudioModulationInsights::FAudioModulationDashboardViewFactory::BindCommands

Plugins/AudioModulationInsights/Source/AudioModulationInsights/Private/Views/AudioModulationDashboardViewFactory.cpp, строка 624 · function

```
void AudioModulationInsights::FAudioModulationDashboardViewFactory::BindCommands()
```

AST · строки 624–635

```
626 Записывает в CommandList значение MakeShared<FUICommandList>()
627 Вызывает ensure(CommandList.IsValid())
629 Объявляет — const FAudioModulationInsightsCommands& Commands = FAudioModulationInsightsCommands::Get();
631 Ветка препроцессора — #if WITH_EDITOR
632   Вызывает CommandList->MapAction(Commands.GetBrowseCommand(), FExecuteAction::CreateLambda([this]() { BrowseToAsset(); }))
633   Вызывает CommandList->MapAction(Commands.GetEditCommand(), FExecuteAction::CreateLambda([this]() { OpenAsset(); }))
```

<a id="sym-103149"></a>

## AudioModulationInsights::FAudioModulationDashboardViewFactory::BindCommands::__anondd1a43031802

Plugins/AudioModulationInsights/Source/AudioModulationInsights/Private/Views/AudioModulationDashboardViewFactory.cpp, строка 632 · function

```
AudioModulationInsights::FAudioModulationDashboardViewFactory::BindCommands::__anondd1a43031802()
```

Лямбда AST · строки 632–632

```
632 Захват лямбды — [this]
632 Вызывает BrowseToAsset()
```

<a id="sym-103150"></a>

## AudioModulationInsights::FAudioModulationDashboardViewFactory::BindCommands::__anondd1a43031902

Plugins/AudioModulationInsights/Source/AudioModulationInsights/Private/Views/AudioModulationDashboardViewFactory.cpp, строка 633 · function

```
AudioModulationInsights::FAudioModulationDashboardViewFactory::BindCommands::__anondd1a43031902()
```

Лямбда AST · строки 633–633

```
633 Захват лямбды — [this]
633 Вызывает OpenAsset()
```

<a id="sym-103151"></a>

## AudioModulationInsights::FAudioModulationDashboardViewFactory::FAudioModulationDashboardViewFactory

Plugins/AudioModulationInsights/Source/AudioModulationInsights/Private/Views/AudioModulationDashboardViewFactory.h, строка 16 · prototype

```
AudioModulationInsights::FAudioModulationDashboardViewFactory::FAudioModulationDashboardViewFactory()
```

[Разбор связанной реализации](symbols-0104.md#sym-103104)

<a id="sym-103152"></a>

## AudioModulationInsights::FAudioModulationDashboardViewFactory::~FAudioModulationDashboardViewFactory

Plugins/AudioModulationInsights/Source/AudioModulationInsights/Private/Views/AudioModulationDashboardViewFactory.h, строка 17 · prototype

```
AudioModulationInsights::FAudioModulationDashboardViewFactory::~FAudioModulationDashboardViewFactory()
```

[Разбор связанной реализации](symbols-0104.md#sym-103105)

<a id="sym-103153"></a>

## AudioModulationInsights::FAudioModulationDashboardViewFactory::GetName

Plugins/AudioModulationInsights/Source/AudioModulationInsights/Private/Views/AudioModulationDashboardViewFactory.h, строка 19 · prototype

```
FName AudioModulationInsights::FAudioModulationDashboardViewFactory::GetName() const
```

[Разбор связанной реализации](symbols-0104.md#sym-103106)

<a id="sym-103154"></a>

## AudioModulationInsights::FAudioModulationDashboardViewFactory::GetDisplayName

Plugins/AudioModulationInsights/Source/AudioModulationInsights/Private/Views/AudioModulationDashboardViewFactory.h, строка 22 · prototype

```
FText AudioModulationInsights::FAudioModulationDashboardViewFactory::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0104.md#sym-103107)

<a id="sym-103155"></a>

## AudioModulationInsights::FAudioModulationDashboardViewFactory::GetIcon

Plugins/AudioModulationInsights/Source/AudioModulationInsights/Private/Views/AudioModulationDashboardViewFactory.h, строка 23 · prototype

```
FSlateIcon AudioModulationInsights::FAudioModulationDashboardViewFactory::GetIcon() const
```

[Разбор связанной реализации](symbols-0104.md#sym-103115)

<a id="sym-103156"></a>

## AudioModulationInsights::FAudioModulationDashboardViewFactory::GetDefaultTabStack

Plugins/AudioModulationInsights/Source/AudioModulationInsights/Private/Views/AudioModulationDashboardViewFactory.h, строка 24 · prototype

```
UE::Audio::Insights::EDefaultDashboardTabStack AudioModulationInsights::FAudioModulationDashboardViewFactory::GetDefaultTabStack() const
```

[Разбор связанной реализации](symbols-0104.md#sym-103116)

<a id="sym-103157"></a>

## AudioModulationInsights::FAudioModulationDashboardViewFactory::ProcessEntries

Plugins/AudioModulationInsights/Source/AudioModulationInsights/Private/Views/AudioModulationDashboardViewFactory.h, строка 25 · prototype

```
void AudioModulationInsights::FAudioModulationDashboardViewFactory::ProcessEntries(UE::Audio::Insights::FTraceTableDashboardViewFactory::EProcessReason Reason)
```

[Разбор связанной реализации](symbols-0104.md#sym-103108)

<a id="sym-103158"></a>

## AudioModulationInsights::FAudioModulationDashboardViewFactory::MakeWidget

Plugins/AudioModulationInsights/Source/AudioModulationInsights/Private/Views/AudioModulationDashboardViewFactory.h, строка 26 · prototype

```
TSharedRef<SWidget> AudioModulationInsights::FAudioModulationDashboardViewFactory::MakeWidget(TSharedRef<SDockTab> OwnerTab,const FSpawnTabArgs & SpawnTabArgs)
```

[Разбор связанной реализации](symbols-0104.md#sym-103117)

<a id="sym-103159"></a>

## AudioModulationInsights::FAudioModulationDashboardViewFactory::GetColumns

Plugins/AudioModulationInsights/Source/AudioModulationInsights/Private/Views/AudioModulationDashboardViewFactory.h, строка 27 · prototype

```
const TMap<FName,UE::Audio::Insights::FTraceTableDashboardViewFactory::FColumnData> & AudioModulationInsights::FAudioModulationDashboardViewFactory::GetColumns() const
```

[Разбор связанной реализации](symbols-0104.md#sym-103119)

<a id="sym-103160"></a>

## AudioModulationInsights::FAudioModulationDashboardViewFactory::SortTable

Plugins/AudioModulationInsights/Source/AudioModulationInsights/Private/Views/AudioModulationDashboardViewFactory.h, строка 28 · prototype

```
void AudioModulationInsights::FAudioModulationDashboardViewFactory::SortTable()
```

[Разбор связанной реализации](symbols-0104.md#sym-103132)

<a id="sym-103161"></a>

## AudioModulationInsights::FAudioModulationDashboardViewFactory::GetRowColor

Plugins/AudioModulationInsights/Source/AudioModulationInsights/Private/Views/AudioModulationDashboardViewFactory.h, строка 29 · prototype

```
FSlateColor AudioModulationInsights::FAudioModulationDashboardViewFactory::GetRowColor(const TSharedPtr<UE::Audio::Insights::IDashboardDataViewEntry> & InRowDataPtr)
```

[Разбор связанной реализации](symbols-0104.md#sym-103142)

<a id="sym-103162"></a>

## AudioModulationInsights::FAudioModulationDashboardViewFactory::OnConstructContextMenu

Plugins/AudioModulationInsights/Source/AudioModulationInsights/Private/Views/AudioModulationDashboardViewFactory.h, строка 30 · prototype

```
TSharedPtr<SWidget> AudioModulationInsights::FAudioModulationDashboardViewFactory::OnConstructContextMenu()
```

[Разбор связанной реализации](symbols-0104.md#sym-103141)

<a id="sym-103163"></a>

## AudioModulationInsights::FAudioModulationDashboardViewFactory::OnDataRowKeyInput

Plugins/AudioModulationInsights/Source/AudioModulationInsights/Private/Views/AudioModulationDashboardViewFactory.h, строка 31 · prototype

```
FReply AudioModulationInsights::FAudioModulationDashboardViewFactory::OnDataRowKeyInput(const FGeometry & InGeometry,const FKeyEvent & InKeyEvent) const
```

[Разбор связанной реализации](symbols-0104.md#sym-103143)

<a id="sym-103164"></a>

## AudioModulationInsights::FAudioModulationDashboardViewFactory::OnSelectionChanged

Plugins/AudioModulationInsights/Source/AudioModulationInsights/Private/Views/AudioModulationDashboardViewFactory.h, строка 32 · prototype

```
void AudioModulationInsights::FAudioModulationDashboardViewFactory::OnSelectionChanged(TSharedPtr<UE::Audio::Insights::IDashboardDataViewEntry> SelectedItem,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0104.md#sym-103144)

<a id="sym-103165"></a>

## AudioModulationInsights::FAudioModulationDashboardViewFactory::IsModulatorSelected

Plugins/AudioModulationInsights/Source/AudioModulationInsights/Private/Views/AudioModulationDashboardViewFactory.h, строка 34 · prototype

```
bool AudioModulationInsights::FAudioModulationDashboardViewFactory::IsModulatorSelected() const
```

[Разбор связанной реализации](symbols-0104.md#sym-103145)

<a id="sym-103166"></a>

## AudioModulationInsights::FAudioModulationDashboardViewFactory::IsContributorWindowVisible

Plugins/AudioModulationInsights/Source/AudioModulationInsights/Private/Views/AudioModulationDashboardViewFactory.h, строка 35 · prototype

```
bool AudioModulationInsights::FAudioModulationDashboardViewFactory::IsContributorWindowVisible() const
```

[Разбор связанной реализации](symbols-0104.md#sym-103146)

<a id="sym-103167"></a>

## AudioModulationInsights::FAudioModulationDashboardViewFactory::ResetSelectedModulatorId

Plugins/AudioModulationInsights/Source/AudioModulationInsights/Private/Views/AudioModulationDashboardViewFactory.h, строка 36 · prototype

```
void AudioModulationInsights::FAudioModulationDashboardViewFactory::ResetSelectedModulatorId()
```

[Разбор связанной реализации](symbols-0104.md#sym-103147)

<a id="sym-103168"></a>

## AudioModulationInsights::FAudioModulationDashboardViewFactory::UpdateContributorWatchWindow

Plugins/AudioModulationInsights/Source/AudioModulationInsights/Private/Views/AudioModulationDashboardViewFactory.h, строка 37 · prototype

```
void AudioModulationInsights::FAudioModulationDashboardViewFactory::UpdateContributorWatchWindow()
```

[Разбор связанной реализации](symbols-0104.md#sym-103110)

<a id="sym-103169"></a>

## AudioModulationInsights::FAudioModulationDashboardViewFactory::BindCommands

Plugins/AudioModulationInsights/Source/AudioModulationInsights/Private/Views/AudioModulationDashboardViewFactory.h, строка 38 · prototype

```
void AudioModulationInsights::FAudioModulationDashboardViewFactory::BindCommands()
```

[Разбор связанной реализации](symbols-0104.md#sym-103148)

<a id="sym-103170"></a>

## AudioModulationInsights::FAudioModulationDashboardViewFactory::FilterByModulatorName

Plugins/AudioModulationInsights/Source/AudioModulationInsights/Private/Views/AudioModulationDashboardViewFactory.h, строка 39 · prototype

```
void AudioModulationInsights::FAudioModulationDashboardViewFactory::FilterByModulatorName()
```

[Разбор связанной реализации](symbols-0104.md#sym-103112)

<a id="sym-103171"></a>

## AudioModulationInsights::FAudioModulationDashboardViewFactory::FilterByModulatorType

Plugins/AudioModulationInsights/Source/AudioModulationInsights/Private/Views/AudioModulationDashboardViewFactory.h, строка 40 · prototype

```
void AudioModulationInsights::FAudioModulationDashboardViewFactory::FilterByModulatorType()
```

[Разбор связанной реализации](symbols-0104.md#sym-103114)

<a id="sym-103172"></a>

## AudioModulationInsights::FAudioModulationDashboardViewFactory::MakeModulatorTypeFilterWidget

Plugins/AudioModulationInsights/Source/AudioModulationInsights/Private/Views/AudioModulationDashboardViewFactory.h, строка 41 · prototype

```
TSharedRef<SWidget> AudioModulationInsights::FAudioModulationDashboardViewFactory::MakeModulatorTypeFilterWidget()
```

[Разбор связанной реализации](symbols-0104.md#sym-103128)

<a id="sym-103173"></a>

## AudioModulationInsights::FAudioModulationInsightsCommands::FAudioModulationInsightsCommands

Plugins/AudioModulationInsights/Source/AudioModulationInsights/Private/Views/AudioModulationInsightsCommands.cpp, строка 12 · function

```
AudioModulationInsights::FAudioModulationInsightsCommands::FAudioModulationInsightsCommands()
```

AST · строки 12–15

```
13 Инициализирует — : TCommands<FAudioModulationInsightsCommands>("AudioModulationInsightsCommands", LOCTEXT("AudioModulationInsightsCommands_ContextDescText", "Audio Modulation Insights Commands"), NAME_None, UE::Audio::Insights::FSlateStyle::GetStyleName())
14 Пустое тело функции.
```

<a id="sym-103174"></a>

## AudioModulationInsights::FAudioModulationInsightsCommands::RegisterCommands

Plugins/AudioModulationInsights/Source/AudioModulationInsights/Private/Views/AudioModulationInsightsCommands.cpp, строка 17 · function

```
void AudioModulationInsights::FAudioModulationInsightsCommands::RegisterCommands()
```

AST · строки 17–21

```
19 Вызывает UI_COMMAND(Browse, "Browse To Asset", "Browses to the selected sound asset in the content browser.", EUserInterfaceActionType::Button, FInputChord(EKeys::B, EModifierKey::Control))
20 Вызывает UI_COMMAND(Edit, "Edit", "Opens the selected sound for edit.", EUserInterfaceActionType::Button, FInputChord(EKeys::E, EModifierKey::Control))
```

<a id="sym-103175"></a>

## AudioModulationInsights::FAudioModulationInsightsCommands::FAudioModulationInsightsCommands

Plugins/AudioModulationInsights/Source/AudioModulationInsights/Private/Views/AudioModulationInsightsCommands.h, строка 14 · prototype

```
AudioModulationInsights::FAudioModulationInsightsCommands::FAudioModulationInsightsCommands()
```

[Разбор связанной реализации](symbols-0104.md#sym-103173)

<a id="sym-103176"></a>

## AudioModulationInsights::FAudioModulationInsightsCommands::RegisterCommands

Plugins/AudioModulationInsights/Source/AudioModulationInsights/Private/Views/AudioModulationInsightsCommands.h, строка 16 · prototype

```
void AudioModulationInsights::FAudioModulationInsightsCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-0104.md#sym-103174)

<a id="sym-103177"></a>

## AudioModulationInsights::FAudioModulationInsightsCommands::GetBrowseCommand

Plugins/AudioModulationInsights/Source/AudioModulationInsights/Private/Views/AudioModulationInsightsCommands.h, строка 18 · function

```
TSharedPtr<const FUICommandInfo> AudioModulationInsights::FAudioModulationInsightsCommands::GetBrowseCommand() const
```

AST · строки 18–18

```
18 Возвращает Browse
```

<a id="sym-103178"></a>

## AudioModulationInsights::FAudioModulationInsightsCommands::GetEditCommand

Plugins/AudioModulationInsights/Source/AudioModulationInsights/Private/Views/AudioModulationInsightsCommands.h, строка 19 · function

```
TSharedPtr<const FUICommandInfo> AudioModulationInsights::FAudioModulationInsightsCommands::GetEditCommand() const
```

AST · строки 19–19

```
19 Возвращает Edit
```

<a id="sym-103179"></a>

## FAudioModulationInsightsModule::StartupModule

Plugins/AudioModulationInsights/Source/AudioModulationInsights/Public/AudioModulationInsightsModule.h, строка 12 · prototype

```
UE_API void FAudioModulationInsightsModule::StartupModule()
```

[Разбор связанной реализации](symbols-0103.md#sym-102981)

<a id="sym-103180"></a>

## FAudioModulationInsightsModule::ShutdownModule

Plugins/AudioModulationInsights/Source/AudioModulationInsights/Public/AudioModulationInsightsModule.h, строка 13 · prototype

```
UE_API void FAudioModulationInsightsModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0103.md#sym-102982)

<a id="sym-103181"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/AutomationControllerRpc/Source/AutomationControllerRpc/Private/AutomationControllerRpcModule.cpp, строка 10 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogAutomationControllerRpcModule,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-103182"></a>

## FAutomationControllerRpcModule::StartupModule

Plugins/AutomationControllerRpc/Source/AutomationControllerRpc/Private/AutomationControllerRpcModule.cpp, строка 12 · function

```
void FAutomationControllerRpcModule::StartupModule()
```

AST · строки 12–30

```
14 Ветка препроцессора — #if WITH_AUTOMATION_TESTS && WITH_RPC_REGISTRY
15   Объявляет — int32 RpcPort = 0;
16   Если (FParse::Value(FCommandLine::Get(), TEXT("rpcport="), RpcPort))
19     Объявляет — UExternalRpcRegistry* RpcRegistry = UExternalRpcRegistry::GetInstance();
20     Если (RpcRegistry == nullptr)
22       Вызывает UE_LOGF(LogAutomationControllerRpcModule, Warning, "Unable to create RPC Registry Instance. This might lead to issues using the RPC Registry.")
24     Иначе
24       Если (UAutomationControllerRpcRegistrationComponent* ObjectInstance = UAutomationControllerRpcRegistrationComponent::GetInstance())
26         Записывает в AutomationControllerRpcRegistrationComponent значение ObjectInstance
```

<a id="sym-103183"></a>

## FAutomationControllerRpcModule::ShutdownModule

Plugins/AutomationControllerRpc/Source/AutomationControllerRpc/Private/AutomationControllerRpcModule.cpp, строка 32 · function

```
void FAutomationControllerRpcModule::ShutdownModule()
```

Выполняет присваивание AutomationControllerRpcRegistrationComponent из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 32–35

```
34 Записывает в AutomationControllerRpcRegistrationComponent значение nullptr
```

<a id="sym-103184"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/AutomationControllerRpc/Source/AutomationControllerRpc/Private/AutomationControllerRpcRegistrationComponent.cpp, строка 20 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogAutomationControllerRpcRegistrationComponent,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-103185"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/AutomationControllerRpc/Source/AutomationControllerRpc/Private/AutomationControllerRpcRegistrationComponent.cpp, строка 21 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogAutomationControllerRpcBridge,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-103186"></a>

## __anonf2b2a83b0111::CreateSimpleJsonReport

Plugins/AutomationControllerRpc/Source/AutomationControllerRpc/Private/AutomationControllerRpcRegistrationComponent.cpp, строка 42 · function

```
FString __anonf2b2a83b0111::CreateSimpleJsonReport(const FString & Status,const FString & Description)
```

AST · строки 42–52

```
44 Объявляет — FString Report;
45 Объявляет — TSharedRef<TJsonWriter<>> JsonWriter = TJsonWriterFactory<>::Create(&Report);
47 Объявляет — TSharedPtr<FJsonObject> RootObject = MakeShareable(new FJsonObject());
48 Вызывает RootObject->SetStringField(TEXT("Status"), Status)
49 Вызывает RootObject->SetStringField(TEXT("Description"), Description)
50 Вызывает FJsonSerializer::Serialize(RootObject.ToSharedRef(), JsonWriter)
51 Возвращает Report
```

<a id="sym-103187"></a>

## FAutomationControllerRpcBridge::FAutomationControllerRpcBridge

Plugins/AutomationControllerRpc/Source/AutomationControllerRpc/Private/AutomationControllerRpcRegistrationComponent.cpp, строка 60 · prototype

```
FAutomationControllerRpcBridge::FAutomationControllerRpcBridge()
```

Явное объявление · строки 60–60

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-103188"></a>

## FAutomationControllerRpcBridge::~FAutomationControllerRpcBridge

Plugins/AutomationControllerRpc/Source/AutomationControllerRpc/Private/AutomationControllerRpcRegistrationComponent.cpp, строка 62 · function

```
FAutomationControllerRpcBridge::~FAutomationControllerRpcBridge()
```

AST · строки 62–70

```
64 Вызывает ResetInitializationHandles()
66 Если (AutomationController.IsValid() && TestReportGeneratedHandle.IsValid())
68   Вызывает AutomationController->OnTestReportGenerated().Remove(TestReportGeneratedHandle)
```

<a id="sym-103189"></a>

## FAutomationControllerRpcBridge::Init

Plugins/AutomationControllerRpc/Source/AutomationControllerRpc/Private/AutomationControllerRpcRegistrationComponent.cpp, строка 77 · function

```
FString FAutomationControllerRpcBridge::Init()
```

AST · строки 77–126

```
79 Объявляет — const FString InitializingDescription = TEXT("AutomationController is in the process of initializing. Get the AutomationControllerState to determine when tests are ready to be executed.");
82 Если (AutomationController != nullptr && IsPreparingToRun())
84   Возвращает CreateSimpleJsonReport(StatusInitializing, InitializingDescription)
88 Записывает в AutomationControllerState значение EAutomationControllerState::Uninitialized
89 Если (AutomationController == nullptr)
91   Объявляет — IAutomationControllerModule* AutomationControllerModule = FModuleManager::LoadModulePtr<IAutomationControllerModule>("AutomationController");
92   Если (AutomationControllerModule == nullptr)
94     Возвращает CreateSimpleJsonReport(StatusError, TEXT("Failed to load AutomationController module."))
97   Записывает в AutomationController значение AutomationControllerModule->GetAutomationController()
98   Если (AutomationController == nullptr)
100     Возвращает CreateSimpleJsonReport(StatusError, TEXT("Unable to fetch AutomationController from module. No valid AutomationController found."))
105 Записывает в SessionID значение GetSessionId()
107 Вызывает AutomationController->Init()
108 Вызывает FAutomationTestFramework::Get().LoadTestTagMappings()
111 Если (!TestsAvailableHandle.IsValid())
113   Записывает в TestsAvailableHandle значение AutomationController->OnTestsAvailable().AddRaw(this, &FAutomationControllerRpcBridge::HandleAvailableTestCallback)
117 Если (!TestsRefreshedHandle.IsValid())
119   Записывает в TestsRefreshedHandle значение AutomationController->OnTestsRefreshed().AddRaw(this, &FAutomationControllerRpcBridge::HandleRefreshTestCallback)
122 Записывает в AutomationControllerState значение EAutomationControllerState::FindingWorkers
123 Вызывает AutomationController->RequestAvailableWorkers(SessionID)
125 Возвращает CreateSimpleJsonReport(StatusInitializing, InitializingDescription)
```

<a id="sym-103190"></a>

## FAutomationControllerRpcBridge::GetState

Plugins/AutomationControllerRpc/Source/AutomationControllerRpc/Private/AutomationControllerRpcRegistrationComponent.cpp, строка 129 · function

```
EAutomationControllerState FAutomationControllerRpcBridge::GetState()
```

AST · строки 129–132

```
131 Возвращает AutomationControllerState
```

<a id="sym-103191"></a>

## FAutomationControllerRpcBridge::GetAvailableTests

Plugins/AutomationControllerRpc/Source/AutomationControllerRpc/Private/AutomationControllerRpcRegistrationComponent.cpp, строка 142 · function

```
FString FAutomationControllerRpcBridge::GetAvailableTests(const FString & TestFilter,const FString & TagFilter)
```

AST · строки 142–188

```
144 Если (AutomationController == nullptr)
146   Возвращает CreateSimpleJsonReport(StatusError, TEXT("No valid AutomationController found."))
148 Иначе
148   Если (AutomationControllerState == EAutomationControllerState::Uninitialized)
150     Возвращает CreateSimpleJsonReport(StatusError, TEXT("AutomationController has not been initialized. Unable to fetch the list of available tests."))
154 Объявляет — TArray<FString> AllAvailableTests;
155 Объявляет — TSharedPtr<AutomationFilterCollection> AutomationFilters = MakeShareable(new AutomationFilterCollection());
158 Если (!TagFilter.IsEmpty())
160   Объявляет — TSharedPtr<FAutomationGroupFilter> FilterTags = MakeShareable(new FAutomationGroupFilter());
161   Объявляет — TArray<FAutomatedTestTagFilter> TagList;
162   Вызывает TagList.Add(FAutomatedTestTagFilter(TagFilter))
163   Вызывает FilterTags->SetTagFilter(TagList)
164   Вызывает AutomationFilters->Add(FilterTags)
167 Вызывает AutomationController->SetFilter(AutomationFilters)
168 Вызывает AutomationController->SetVisibleTestsEnabled(true)
170 Если (!TestFilter.IsEmpty())
172   Вызывает GenerateTestNames(TestFilter, AutomationFilters, AllAvailableTests)
174 Иначе
176   Вызывает AutomationController->GetEnabledTestNames(AllAvailableTests)
179 Объявляет — FString Report;
180 Объявляет — TSharedRef<TJsonWriter<>> JsonWriter = TJsonWriterFactory<>::Create(&Report);
181 Вызывает JsonWriter->WriteObjectStart()
182 Вызывает JsonWriter->WriteValue("Status", StatusSuccess)
183 Вызывает JsonWriter->WriteValue("AvailableTests", AllAvailableTests)
184 Вызывает JsonWriter->WriteObjectEnd()
185 Вызывает JsonWriter->Close()
187 Возвращает Report
```

<a id="sym-103192"></a>

## FAutomationControllerRpcBridge::RunTests

Plugins/AutomationControllerRpc/Source/AutomationControllerRpc/Private/AutomationControllerRpcRegistrationComponent.cpp, строка 199 · function

```
FString FAutomationControllerRpcBridge::RunTests(const FString & TestFilter,const FString & TagFilter,int32 TestLoops)
```

AST · строки 199–270

```
201 Если (AutomationController == nullptr)
203   Возвращает CreateSimpleJsonReport(StatusError, TEXT("No valid AutomationController found."))
205 Иначе
205   Если (AutomationControllerState == EAutomationControllerState::Uninitialized)
207     Возвращает CreateSimpleJsonReport(StatusError, TEXT("AutomationController has not been initialized. Unable to run tests."))
209   Иначе
209     Если (IsPreparingToRun())
211       Возвращает CreateSimpleJsonReport(StatusInitializing, TEXT("AutomationController is in the process of initializing. Cannot run tests."))
216 Вызывает ResetInitializationHandles()
219 Если (!TestReportGeneratedHandle.IsValid())
221   Записывает в TestReportGeneratedHandle значение AutomationController->OnTestReportGenerated().AddRaw(this, &FAutomationControllerRpcBridge::HandleReportGeneratedTestCallback)
223 Записывает в GeneratedTestReport значение nullptr
225 Вызывает AutomationController->StopTests()
228 Объявляет — TArray<FString> FilteredTestNames;
229 Объявляет — TSharedPtr<AutomationFilterCollection> AutomationFilters = MakeShareable(new AutomationFilterCollection());
232 Если (!TagFilter.IsEmpty())
234   Объявляет — TSharedPtr<FAutomationGroupFilter> FilterTags = MakeShareable(new FAutomationGroupFilter());
235   Объявляет — TArray<FAutomatedTestTagFilter> TagList;
236   Вызывает TagList.Add(FAutomatedTestTagFilter(TagFilter))
237   Вызывает FilterTags->SetTagFilter(TagList)
238   Вызывает AutomationFilters->Add(FilterTags)
241 Вызывает AutomationController->SetFilter(AutomationFilters)
242 Вызывает AutomationController->SetVisibleTestsEnabled(true)
244 Если (!TestFilter.IsEmpty())
246   Вызывает GenerateTestNames(TestFilter, AutomationFilters, FilteredTestNames)
248 Иначе
250   Вызывает AutomationController->GetEnabledTestNames(FilteredTestNames)
253 Объявляет — int32 NumPasses = TestLoops > 0 ? TestLoops : 1;
254 Вызывает AutomationController->SetNumPasses(NumPasses)
255 Вызывает AutomationController->SetEnabledTests(FilteredTestNames)
257 Вызывает UE_LOGF(LogAutomationControllerRpcBridge, Display, "Preparing to execute %d tests.", FilteredTestNames.Num() * TestLoops)
260 Если (!TickHandler.IsValid())
262   Записывает в TickHandler значение FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateRaw(this, &FAutomationControllerRpcBridge::Tick))
265 Вызывает AutomationController->RunTests()
267 Записывает в AutomationControllerState значение EAutomationControllerState::DoingRequestedWork
269 Возвращает CreateSimpleJsonReport(StatusSuccess, TEXT("Tests have successfully been triggered. Get the AutomationControllerState to determine when tests have been completed."))
```

<a id="sym-103193"></a>

## FAutomationControllerRpcBridge::GenerateAutomationReportJson

Plugins/AutomationControllerRpc/Source/AutomationControllerRpc/Private/AutomationControllerRpcRegistrationComponent.cpp, строка 273 · function

```
FString FAutomationControllerRpcBridge::GenerateAutomationReportJson()
```

AST · строки 273–297

```
275 Если (AutomationController == nullptr)
277   Возвращает CreateSimpleJsonReport(StatusError, TEXT("No valid AutomationController found."))
279 Иначе
279   Если (AutomationControllerState == EAutomationControllerState::Uninitialized)
281     Возвращает CreateSimpleJsonReport(StatusError, TEXT("AutomationController has not been initialized. Unable to generate test report."))
283   Иначе
283     Если (!GeneratedTestReport.IsValid())
285       Возвращает CreateSimpleJsonReport(StatusError, TEXT("No tests have been run or tests are still in progress. Unable to generate test report."))
288 Объявляет — FString OutputReport;
289 Объявляет — TSharedRef<TJsonWriter<>> JsonWriter = TJsonWriterFactory<>::Create(&OutputReport);
291 Объявляет — TSharedPtr<FJsonObject> RootObject = MakeShareable(new FJsonObject());
292 Вызывает RootObject->SetStringField(TEXT("Status"), StatusSuccess)
293 Вызывает RootObject->SetObjectField(TEXT("TestReport"), GeneratedTestReport)
295 Вызывает FJsonSerializer::Serialize(RootObject.ToSharedRef(), JsonWriter)
296 Возвращает OutputReport
```

<a id="sym-103194"></a>

## FAutomationControllerRpcBridge::IsPreparingToRun

Plugins/AutomationControllerRpc/Source/AutomationControllerRpc/Private/AutomationControllerRpcRegistrationComponent.cpp, строка 302 · function

```
bool FAutomationControllerRpcBridge::IsPreparingToRun()
```

AST · строки 302–305

```
304 Возвращает (AutomationControllerState == EAutomationControllerState::FindingWorkers || AutomationControllerState == EAutomationControllerState::RequestTests)
```

<a id="sym-103195"></a>

## FAutomationControllerRpcBridge::GetSessionId

Plugins/AutomationControllerRpc/Source/AutomationControllerRpc/Private/AutomationControllerRpcRegistrationComponent.cpp, строка 308 · function

```
FGuid FAutomationControllerRpcBridge::GetSessionId()
```

AST · строки 308–351

```
311 Объявляет — FGuid SessionId = FApp::GetSessionId();
313 Объявляет — ISessionServicesModule* SessionServicesModule = FModuleManager::LoadModulePtr<ISessionServicesModule>("SessionServices");
314 Если (SessionServicesModule == nullptr)
316   Вызывает UE_LOGF(LogAutomationControllerRpcBridge, Display, "No Session Services available.")
317   Возвращает SessionId
320 Объявляет — TSharedPtr<ISessionManager> SessionManager = SessionServicesModule->GetSessionManager();
321 Если (SessionManager == nullptr)
323   Вызывает UE_LOGF(LogAutomationControllerRpcBridge, Display, "No Session Manager available.")
324   Возвращает SessionId
328 Если (TSharedPtr<ISessionInfo> ActiveSession = SessionManager->GetSelectedSession())
330   Объявляет — const bool bSessionIsValid = ActiveSession.IsValid() && (ActiveSession->GetSessionOwner() == FPlatformProcess::UserName(false));
331   Если (bSessionIsValid)
333     Вызывает UE_LOGF(LogAutomationControllerRpcBridge, Display, "Set Session Identifier to '%ls' from the current active session.", *ActiveSession->GetSessionId().ToString())
334     Записывает в SessionId значение ActiveSession->GetSessionId()
337 Иначе
340   Объявляет — TArray<TSharedPtr<ISessionInfo>> AvailableSessions;
341   Вызывает SessionManager->GetSessions(AvailableSessions)
342   Если (AvailableSessions.Num() > 0)
344     Вызывает UE_LOGF(LogAutomationControllerRpcBridge, Display, "Setting session to the first available.")
345     Вызывает SessionManager->SelectSession(AvailableSessions[0])
346     Записывает в SessionId значение AvailableSessions[0]->GetSessionId()
350 Возвращает SessionId
```

<a id="sym-103196"></a>

## FAutomationControllerRpcBridge::ResetInitializationHandles

Plugins/AutomationControllerRpc/Source/AutomationControllerRpc/Private/AutomationControllerRpcRegistrationComponent.cpp, строка 354 · function

```
void FAutomationControllerRpcBridge::ResetInitializationHandles()
```

AST · строки 354–376

```
356 Если (AutomationController != nullptr)
358   Если (TestsAvailableHandle.IsValid())
360     Вызывает AutomationController->OnTestsAvailable().Remove(TestsAvailableHandle)
361     Вызывает TestsAvailableHandle.Reset()
364   Если (TestsRefreshedHandle.IsValid())
366     Вызывает AutomationController->OnTestsRefreshed().Remove(TestsRefreshedHandle)
367     Вызывает TestsRefreshedHandle.Reset()
371 Если (TickHandler.IsValid())
373   Вызывает FTSTicker::RemoveTicker(TickHandler)
374   Вызывает TickHandler.Reset()
```

<a id="sym-103197"></a>

## FAutomationControllerRpcBridge::HandleAvailableTestCallback

Plugins/AutomationControllerRpc/Source/AutomationControllerRpc/Private/AutomationControllerRpcRegistrationComponent.cpp, строка 379 · function

```
void FAutomationControllerRpcBridge::HandleAvailableTestCallback(EAutomationControllerModuleState::Type)
```

AST · строки 379–384

```
381 Вызывает UE_LOGF(LogAutomationControllerRpcBridge, Log, "Tests have been marked as being available")
382 Вызывает AutomationController->RequestTests()
383 Записывает в AutomationControllerState значение EAutomationControllerState::RequestTests
```

<a id="sym-103198"></a>

## FAutomationControllerRpcBridge::HandleRefreshTestCallback

Plugins/AutomationControllerRpc/Source/AutomationControllerRpc/Private/AutomationControllerRpcRegistrationComponent.cpp, строка 387 · function

```
void FAutomationControllerRpcBridge::HandleRefreshTestCallback()
```

AST · строки 387–407

```
389 Объявляет — TArray<FString> FilteredTestNames;
393 Если (AutomationController->GetNumDeviceClusters() == 0 || AutomationControllerState != EAutomationControllerState::RequestTests)
395   Вызывает UE_LOGF(LogAutomationControllerRpcBridge, Log, "Ignoring refresh from ControllerManager. NumDeviceClusters=%d, CurrentState=%ls", AutomationController->GetNumDeviceClusters(), *UEnum::GetValueAsString(AutomationControllerState))
396   Завершает вызов без значения
401 Объявляет — TSharedPtr<AutomationFilterCollection> AutomationFilters = MakeShareable(new AutomationFilterCollection());
402 Вызывает AutomationController->SetFilter(AutomationFilters)
403 Вызывает AutomationController->SetVisibleTestsEnabled(true)
404 Вызывает AutomationController->GetEnabledTestNames(FilteredTestNames)
406 Записывает в AutomationControllerState значение EAutomationControllerState::Idle
```

<a id="sym-103199"></a>

## FAutomationControllerRpcBridge::HandleReportGeneratedTestCallback

Plugins/AutomationControllerRpc/Source/AutomationControllerRpc/Private/AutomationControllerRpcRegistrationComponent.cpp, строка 410 · function

```
void FAutomationControllerRpcBridge::HandleReportGeneratedTestCallback(const FString & TestReportJson)
```

AST · строки 410–425

```
414 Если (TestReportGeneratedHandle.IsValid())
416   Вызывает AutomationController->OnTestReportGenerated().Remove(TestReportGeneratedHandle)
417   Вызывает TestReportGeneratedHandle.Reset()
420 Объявляет — TSharedRef<TJsonReader<>> JsonReader = TJsonReaderFactory<>::Create(TestReportJson);
421 Если (!FJsonSerializer::Deserialize(JsonReader, GeneratedTestReport) || !GeneratedTestReport.IsValid())
423   Вызывает UE_LOGF(LogAutomationControllerRpcBridge, Warning, "Failed to deserialize report:\n%ls", *TestReportJson)
```

<a id="sym-103200"></a>

## FAutomationControllerRpcBridge::Tick

Plugins/AutomationControllerRpc/Source/AutomationControllerRpc/Private/AutomationControllerRpcRegistrationComponent.cpp, строка 434 · function

```
bool FAutomationControllerRpcBridge::Tick(float DeltaTime)
```

AST · строки 434–457

```
436 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FAutomationControllerRpcBridge_Tick)
439 Вызывает AutomationController->Tick()
442 Если (AutomationControllerState == EAutomationControllerState::DoingRequestedWork)
444   Вызывает MonitorTests()
445   Возвращает true
447 Иначе
447   Если (AutomationControllerState != EAutomationControllerState::Complete)
450     Вызывает UE_LOGF(LogAutomationControllerRpcBridge, Warning, "AutomationControllerManager ticking from an invalid state '%ls'.", *UEnum::GetValueAsString(AutomationControllerState))
455 Вызывает ResetInitializationHandles()
456 Возвращает false
```

<a id="sym-103201"></a>

## FAutomationControllerRpcBridge::GenerateTestNames

Plugins/AutomationControllerRpc/Source/AutomationControllerRpc/Private/AutomationControllerRpcRegistrationComponent.cpp, строка 466 · function

```
void FAutomationControllerRpcBridge::GenerateTestNames(const FString & TestFilter,const TSharedPtr<AutomationFilterCollection> & InFilters,TArray<FString> & OutFilteredTestNames)
```

AST · строки 466–562

```
468 Вызывает OutFilteredTestNames.Empty()
471 Объявляет — TArray<FString> ArgumentNames;
472 Вызывает TestFilter.ParseIntoArray(ArgumentNames, TEXT("+"), true)
475 Объявляет — UAutomationControllerSettings* Settings = UAutomationControllerSettings::StaticClass()->GetDefaultObject<UAutomationControllerSettings>();
481 Объявляет — TArray<FAutomatedTestFilter> FiltersList;
482 Цикл — for (int32 ArgumentIndex = 0; ArgumentIndex < ArgumentNames.Num(); ++ArgumentIndex)
484   Объявляет — const FString GroupPrefix = TEXT("Group:");
485   Объявляет — const FString FilterPrefix = TEXT("StartsWith:");
487   Объявляет — FString ArgumentName = ArgumentNames[ArgumentIndex].TrimStartAndEnd();
490   Если (ArgumentName.StartsWith(FilterPrefix))
492     Объявляет — FString FilterName = ArgumentName.RightChop(FilterPrefix.Len()).TrimStart();
494     Если (FilterName.EndsWith(TEXT(".")) == false)
496       Обновляет FilterName операцией += с TEXT(".")
499     Вызывает FiltersList.Add(FAutomatedTestFilter(FilterName, true, false))
501   Иначе
501     Если (ArgumentName.StartsWith(GroupPrefix))
504       Объявляет — FString GroupName = ArgumentName.RightChop(GroupPrefix.Len()).TrimStart();
506       Объявляет — bool FoundGroup = false;
508       Цикл — for (int32 i = 0; i < Settings->Groups.Num(); ++i)
510         Объявляет — FAutomatedTestGroup* GroupEntry = &(Settings->Groups[i]);
511         Если (GroupEntry && GroupEntry->Name == GroupName)
513           Записывает в FoundGroup значение true
515           Если (GroupEntry->Filters.Num() > 0)
517             Вызывает FiltersList.Append(GroupEntry->Filters)
519           Иначе
521             Вызывает UE_LOGF(LogAutomationControllerRpcBridge, Warning, "Group %ls contains no filters", *GroupName)
526       Если (!FoundGroup)
528         Вызывает UE_LOGF(LogAutomationControllerRpcBridge, Error, "No matching group named %ls", *GroupName)
531     Иначе
533       Объявляет — bool bMatchFromStart = false;
534       Объявляет — bool bMatchFromEnd = false;
536       Если (ArgumentName.StartsWith("^"))
538         Записывает в bMatchFromStart значение true
539         Вызывает ArgumentName.RightChopInline(1)
541       Если (ArgumentName.EndsWith("$"))
543         Записывает в bMatchFromEnd значение true
544         Вызывает ArgumentName.LeftChopInline(1)
547       Вызывает FiltersList.Add(FAutomatedTestFilter(ArgumentName, bMatchFromStart, bMatchFromEnd))
551 Если (!FiltersList.IsEmpty())
553   Объявляет — TSharedPtr<FAutomationGroupFilter> FilterAny = MakeShareable(new FAutomationGroupFilter());
554   Вызывает FilterAny->SetFilters(FiltersList)
555   Вызывает InFilters->Add(FilterAny)
558   Вызывает AutomationController->SetFilter(InFilters)
560   Вызывает AutomationController->GetFilteredTestNames(OutFilteredTestNames)
```

<a id="sym-103202"></a>

## FAutomationControllerRpcBridge::MonitorTests

Plugins/AutomationControllerRpc/Source/AutomationControllerRpc/Private/AutomationControllerRpcRegistrationComponent.cpp, строка 565 · function

```
void FAutomationControllerRpcBridge::MonitorTests()
```

AST · строки 565–572

```
567 Если (AutomationController->GetTestState() != EAutomationControllerModuleState::Running)
570   Записывает в AutomationControllerState значение EAutomationControllerState::Complete
```

<a id="sym-103203"></a>

## UAutomationControllerRpcRegistrationComponent::GetInstance

Plugins/AutomationControllerRpc/Source/AutomationControllerRpc/Private/AutomationControllerRpcRegistrationComponent.cpp, строка 602 · function

```
UAutomationControllerRpcRegistrationComponent * UAutomationControllerRpcRegistrationComponent::GetInstance()
```

AST · строки 602–621

```
604 Ветка препроцессора — #if WITH_AUTOMATION_TESTS && WITH_RPC_REGISTRY
605   Если (ObjectInstance == nullptr)
607     Записывает в ObjectInstance значение NewObject<UAutomationControllerRpcRegistrationComponent>()
608     Если (ObjectInstance == nullptr)
610       Вызывает UE_LOGF(LogAutomationControllerRpcRegistrationComponent, Warning, "Unable to register the Rpc component.")
612     Иначе
614       Вызывает ObjectInstance->AddToRoot()
615       Вызывает ObjectInstance->RegisterAlwaysOnHttpCallbacks()
620 Возвращает ObjectInstance
```

<a id="sym-103204"></a>

## UAutomationControllerRpcRegistrationComponent::RegisterAlwaysOnHttpCallbacks

Plugins/AutomationControllerRpc/Source/AutomationControllerRpc/Private/AutomationControllerRpcRegistrationComponent.cpp, строка 623 · function

```
void UAutomationControllerRpcRegistrationComponent::RegisterAlwaysOnHttpCallbacks()
```

AST · строки 623–663

```
625 Вызывает Super::RegisterAlwaysOnHttpCallbacks()
627 Ветка препроцессора — #if WITH_AUTOMATION_TESTS && WITH_RPC_REGISTRY
628   Вызывает RegisterHttpCallback(FName(TEXT("AutomationControllerInitialize")), FHttpPath("/automation/controller/initialize"), EHttpServerRequestVerbs::VERB_POST, FHttpRequestHandler::CreateUObject(this, &ThisClass::HttpAutomationControllerInitializeCommand), true, TEXT("Automation"))
635   Вызывает RegisterHttpCallback(FName(TEXT("AutomationControllerGetState")), FHttpPath("/automation/controller/teststate"), EHttpServerRequestVerbs::VERB_GET, FHttpRequestHandler::CreateUObject(this, &ThisClass::HttpAutomationControllerGetStateCommand), true, TEXT("Automation"))
642   Вызывает RegisterHttpCallback(FName(TEXT("AutomationControllerGetAvailableTests")), FHttpPath("/automation/controller/availabletests"), EHttpServerRequestVerbs::VERB_GET, FHttpRequestHandler::CreateUObject(this, &ThisClass::HttpAutomationControllerGetAvailableTestsCommand), true, TEXT("Automation"))
649   Вызывает RegisterHttpCallback(FName(TEXT("AutomationControllerRunTests")), FHttpPath("/automation/controller/runtests"), EHttpServerRequestVerbs::VERB_POST, FHttpRequestHandler::CreateUObject(this, &ThisClass::HttpAutomationControllerRunTestsCommand), true, TEXT("Automation"))
656   Вызывает RegisterHttpCallback(FName(TEXT("AutomationControllerGenerateReports")), FHttpPath("/automation/controller/generatereports"), EHttpServerRequestVerbs::VERB_GET, FHttpRequestHandler::CreateUObject(this, &ThisClass::HttpAutomationControllerGenerateReportsCommand), true, TEXT("Automation"))
```

<a id="sym-103205"></a>

## UAutomationControllerRpcRegistrationComponent::DeregisterHttpCallbacks

Plugins/AutomationControllerRpc/Source/AutomationControllerRpc/Private/AutomationControllerRpcRegistrationComponent.cpp, строка 665 · function

```
void UAutomationControllerRpcRegistrationComponent::DeregisterHttpCallbacks()
```

Передаёт управление Super::DeregisterHttpCallbacks без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 665–668

```
667 Вызывает Super::DeregisterHttpCallbacks()
```

<a id="sym-103206"></a>

## UAutomationControllerRpcRegistrationComponent::BeginDestroy

Plugins/AutomationControllerRpc/Source/AutomationControllerRpc/Private/AutomationControllerRpcRegistrationComponent.cpp, строка 670 · function

```
void UAutomationControllerRpcRegistrationComponent::BeginDestroy()
```

AST · строки 670–679

```
672 Вызывает DeregisterHttpCallbacks()
673 Если (IsRooted())
675   Вызывает RemoveFromRoot()
678 Вызывает Super::BeginDestroy()
```

<a id="sym-103207"></a>

## UAutomationControllerRpcRegistrationComponent::HttpAutomationControllerInitializeCommand

Plugins/AutomationControllerRpc/Source/AutomationControllerRpc/Private/AutomationControllerRpcRegistrationComponent.cpp, строка 683 · function

```
bool UAutomationControllerRpcRegistrationComponent::HttpAutomationControllerInitializeCommand(const FHttpServerRequest & Request,const FHttpResultCallback & OnComplete)
```

AST · строки 683–695

```
685 Если (!AutomationControllerRpcBridge.IsValid())
687   Записывает в AutomationControllerRpcBridge значение MakeUnique<FAutomationControllerRpcBridge>()
690 Объявляет — FString ResponseStr = AutomationControllerRpcBridge->Init();
692 Объявляет — TUniquePtr<FHttpServerResponse> Response = FHttpServerResponse::Create(ResponseStr, TEXT("application/json"));
693 Вызывает OnComplete(MoveTemp(Response))
694 Возвращает true
```

<a id="sym-103208"></a>

## UAutomationControllerRpcRegistrationComponent::HttpAutomationControllerGetStateCommand

Plugins/AutomationControllerRpc/Source/AutomationControllerRpc/Private/AutomationControllerRpcRegistrationComponent.cpp, строка 697 · function

```
bool UAutomationControllerRpcRegistrationComponent::HttpAutomationControllerGetStateCommand(const FHttpServerRequest & Request,const FHttpResultCallback & OnComplete)
```

AST · строки 697–749

```
699 Если (!AutomationControllerRpcBridge.IsValid())
701   Объявляет — FString ResponseStr = CreateSimpleJsonReport(StatusError, TEXT("AutomationController has not yet been initialized."));
702   Объявляет — TUniquePtr<FHttpServerResponse> Response = FHttpServerResponse::Create(ResponseStr, TEXT("application/json"));
703   Вызывает OnComplete(MoveTemp(Response))
704   Возвращает true
707 Объявляет — FString Status;
708 Объявляет — FString Description;
709 Объявляет — EAutomationControllerState CurrentState = AutomationControllerRpcBridge->GetState();
710 Выбор ветви — switch (CurrentState)
712   Ветка EAutomationControllerState::Idle
713   Ветка EAutomationControllerState::Complete
715     Записывает в Status значение StatusIdle
716     Записывает в Description значение TEXT("AutomationController is ready to run tests.")
717     Выходит из ближайшего цикла или switch — break;
719   Ветка EAutomationControllerState::FindingWorkers
720   Ветка EAutomationControllerState::RequestTests
722     Записывает в Status значение StatusInitializing
723     Записывает в Description значение TEXT("AutomationController is in the process of being setup.")
724     Выходит из ближайшего цикла или switch — break;
726   Ветка EAutomationControllerState::DoingRequestedWork
728     Записывает в Status значение StatusRunning
729     Записывает в Description значение TEXT("AutomationController is currently running tests.")
730     Выходит из ближайшего цикла или switch — break;
732   Ветка default
734     Записывает в Status значение StatusError
735     Записывает в Description значение FString::Format(TEXT("AutomationController is in an invalid state '{0}'. Try initializing first."), { *UEnum::GetValueAsString(CurrentState) })
739 Объявляет — FString ResponseStr;
740 Объявляет — TSharedRef<TJsonWriter<>> JsonWriter = TJsonWriterFactory<>::Create(&ResponseStr);
741 Вызывает JsonWriter->WriteObjectStart()
742 Вызывает JsonWriter->WriteValue("Status", Status)
743 Вызывает JsonWriter->WriteValue("Description", Description)
744 Вызывает JsonWriter->WriteObjectEnd()
745 Вызывает JsonWriter->Close()
746 Объявляет — TUniquePtr<FHttpServerResponse> Response = FHttpServerResponse::Create(ResponseStr, TEXT("application/json"));
747 Вызывает OnComplete(MoveTemp(Response))
748 Возвращает true
```

<a id="sym-103209"></a>

## UAutomationControllerRpcRegistrationComponent::HttpAutomationControllerGetAvailableTestsCommand

Plugins/AutomationControllerRpc/Source/AutomationControllerRpc/Private/AutomationControllerRpcRegistrationComponent.cpp, строка 751 · function

```
bool UAutomationControllerRpcRegistrationComponent::HttpAutomationControllerGetAvailableTestsCommand(const FHttpServerRequest & Request,const FHttpResultCallback & OnComplete)
```

AST · строки 751–772

```
753 Объявляет — FString ResponseStr;
754 Если (!AutomationControllerRpcBridge.IsValid())
756   Записывает в ResponseStr значение CreateSimpleJsonReport(StatusError, TEXT("AutomationController has not yet been initialized."))
757   Объявляет — TUniquePtr<FHttpServerResponse> Response = FHttpServerResponse::Create(ResponseStr, TEXT("application/json"));
758   Вызывает OnComplete(MoveTemp(Response))
759   Возвращает true
762 Объявляет — const FString* TestFilterPtr = Request.QueryParams.Find("testfilter");
763 Объявляет — FString TestFilter = TestFilterPtr != nullptr ? *TestFilterPtr : "";
765 Объявляет — const FString* TagFilterPtr = Request.QueryParams.Find("tagfilter");
766 Объявляет — FString TagFilter = TagFilterPtr != nullptr ? *TagFilterPtr : "";
768 Записывает в ResponseStr значение AutomationControllerRpcBridge->GetAvailableTests(TestFilter, TagFilter)
769 Объявляет — TUniquePtr<FHttpServerResponse> Response = FHttpServerResponse::Create(ResponseStr, TEXT("application/json"));
770 Вызывает OnComplete(MoveTemp(Response))
771 Возвращает true
```

<a id="sym-103210"></a>

## UAutomationControllerRpcRegistrationComponent::HttpAutomationControllerRunTestsCommand

Plugins/AutomationControllerRpc/Source/AutomationControllerRpc/Private/AutomationControllerRpcRegistrationComponent.cpp, строка 774 · function

```
bool UAutomationControllerRpcRegistrationComponent::HttpAutomationControllerRunTestsCommand(const FHttpServerRequest & Request,const FHttpResultCallback & OnComplete)
```

AST · строки 774–801

```
776 Объявляет — FString ResponseStr;
777 Если (!AutomationControllerRpcBridge.IsValid())
779   Записывает в ResponseStr значение CreateSimpleJsonReport(StatusError, TEXT("AutomationController has not yet been initialized."))
780   Объявляет — TUniquePtr<FHttpServerResponse> Response = FHttpServerResponse::Create(ResponseStr, TEXT("application/json"));
781   Вызывает OnComplete(MoveTemp(Response))
782   Возвращает true
785 Объявляет — int32 TestLoops = 1;
786 Объявляет — FString TestFilter;
787 Объявляет — FString TagFilter;
788 Объявляет — TSharedPtr<FJsonObject> BodyObject = GetJsonObjectFromRequestBody(Request.Body);
789 Если (BodyObject.IsValid())
791   Вызывает BodyObject->TryGetNumberField(TEXT("TestLoops"), TestLoops)
792   Вызывает BodyObject->TryGetStringField(TEXT("TestFilter"), TestFilter)
793   Вызывает BodyObject->TryGetStringField(TEXT("TagFilter"), TagFilter)
796 Записывает в ResponseStr значение AutomationControllerRpcBridge->RunTests(TestFilter, TagFilter, TestLoops)
798 Объявляет — TUniquePtr<FHttpServerResponse> Response = FHttpServerResponse::Create(ResponseStr, TEXT("application/json"));
799 Вызывает OnComplete(MoveTemp(Response))
800 Возвращает true
```

<a id="sym-103211"></a>

## UAutomationControllerRpcRegistrationComponent::HttpAutomationControllerGenerateReportsCommand

Plugins/AutomationControllerRpc/Source/AutomationControllerRpc/Private/AutomationControllerRpcRegistrationComponent.cpp, строка 803 · function

```
bool UAutomationControllerRpcRegistrationComponent::HttpAutomationControllerGenerateReportsCommand(const FHttpServerRequest & Request,const FHttpResultCallback & OnComplete)
```

AST · строки 803–819

```
805 Объявляет — FString ResponseStr;
806 Если (!AutomationControllerRpcBridge.IsValid())
808   Записывает в ResponseStr значение CreateSimpleJsonReport(StatusError, TEXT("AutomationController has not yet been initialized."))
809   Объявляет — TUniquePtr<FHttpServerResponse> Response = FHttpServerResponse::Create(ResponseStr, TEXT("application/json"));
810   Вызывает OnComplete(MoveTemp(Response))
811   Возвращает true
814 Записывает в ResponseStr значение AutomationControllerRpcBridge->GenerateAutomationReportJson()
816 Объявляет — TUniquePtr<FHttpServerResponse> Response = FHttpServerResponse::Create(ResponseStr, TEXT("application/json"));
817 Вызывает OnComplete(MoveTemp(Response))
818 Возвращает true
```

<a id="sym-103212"></a>

## FAutomationControllerRpcModule::StartupModule

Plugins/AutomationControllerRpc/Source/AutomationControllerRpc/Public/AutomationControllerRpcModule.h, строка 14 · prototype

```
void FAutomationControllerRpcModule::StartupModule()
```

[Разбор связанной реализации](symbols-0104.md#sym-103182)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-103213"></a>

## FAutomationControllerRpcModule::ShutdownModule

Plugins/AutomationControllerRpc/Source/AutomationControllerRpc/Public/AutomationControllerRpcModule.h, строка 15 · prototype

```
void FAutomationControllerRpcModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0104.md#sym-103183)

<a id="sym-103214"></a>

## UAutomationControllerRpcRegistrationComponent::GetInstance

Plugins/AutomationControllerRpc/Source/AutomationControllerRpc/Public/AutomationControllerRpcRegistrationComponent.h, строка 33 · prototype

```
UAutomationControllerRpcRegistrationComponent * UAutomationControllerRpcRegistrationComponent::GetInstance()
```

[Разбор связанной реализации](symbols-0104.md#sym-103203)

Комментарий исходника

```
Gets the singleton instance of this component.
```

<a id="sym-103215"></a>

## UAutomationControllerRpcRegistrationComponent::RegisterAlwaysOnHttpCallbacks

Plugins/AutomationControllerRpc/Source/AutomationControllerRpc/Public/AutomationControllerRpcRegistrationComponent.h, строка 36 · prototype

```
void UAutomationControllerRpcRegistrationComponent::RegisterAlwaysOnHttpCallbacks()
```

[Разбор связанной реализации](symbols-0104.md#sym-103204)

Комментарий исходника

```
Registers the necessary routes to the AutomationController.
```

<a id="sym-103216"></a>

## UAutomationControllerRpcRegistrationComponent::DeregisterHttpCallbacks

Plugins/AutomationControllerRpc/Source/AutomationControllerRpc/Public/AutomationControllerRpcRegistrationComponent.h, строка 39 · prototype

```
void UAutomationControllerRpcRegistrationComponent::DeregisterHttpCallbacks()
```

[Разбор связанной реализации](symbols-0104.md#sym-103205)

Комментарий исходника

```
Deregisters all previously registered routes.
```

<a id="sym-103217"></a>

## UAutomationControllerRpcRegistrationComponent::BeginDestroy

Plugins/AutomationControllerRpc/Source/AutomationControllerRpc/Public/AutomationControllerRpcRegistrationComponent.h, строка 41 · prototype

```
void UAutomationControllerRpcRegistrationComponent::BeginDestroy()
```

[Разбор связанной реализации](symbols-0104.md#sym-103206)

<a id="sym-103218"></a>

## UAutomationControllerRpcRegistrationComponent::HttpAutomationControllerInitializeCommand

Plugins/AutomationControllerRpc/Source/AutomationControllerRpc/Public/AutomationControllerRpcRegistrationComponent.h, строка 47 · prototype

```
bool UAutomationControllerRpcRegistrationComponent::HttpAutomationControllerInitializeCommand(const FHttpServerRequest & Request,const FHttpResultCallback & OnComplete)
```

[Разбор связанной реализации](symbols-0104.md#sym-103207)

Комментарий исходника

```
Registers the route to initialize the AutomationController.
```

<a id="sym-103219"></a>

## UAutomationControllerRpcRegistrationComponent::HttpAutomationControllerGetStateCommand

Plugins/AutomationControllerRpc/Source/AutomationControllerRpc/Public/AutomationControllerRpcRegistrationComponent.h, строка 50 · prototype

```
bool UAutomationControllerRpcRegistrationComponent::HttpAutomationControllerGetStateCommand(const FHttpServerRequest & Request,const FHttpResultCallback & OnComplete)
```

[Разбор связанной реализации](symbols-0104.md#sym-103208)

Комментарий исходника

```
Registers the route to get the various states of the AutomationController.
```

<a id="sym-103220"></a>

## UAutomationControllerRpcRegistrationComponent::HttpAutomationControllerGetAvailableTestsCommand

Plugins/AutomationControllerRpc/Source/AutomationControllerRpc/Public/AutomationControllerRpcRegistrationComponent.h, строка 53 · prototype

```
bool UAutomationControllerRpcRegistrationComponent::HttpAutomationControllerGetAvailableTestsCommand(const FHttpServerRequest & Request,const FHttpResultCallback & OnComplete)
```

[Разбор связанной реализации](symbols-0104.md#sym-103209)

Комментарий исходника

```
Registers the route to fetch all registered tests from the AutomationController.
```

<a id="sym-103221"></a>

## UAutomationControllerRpcRegistrationComponent::HttpAutomationControllerRunTestsCommand

Plugins/AutomationControllerRpc/Source/AutomationControllerRpc/Public/AutomationControllerRpcRegistrationComponent.h, строка 56 · prototype

```
bool UAutomationControllerRpcRegistrationComponent::HttpAutomationControllerRunTestsCommand(const FHttpServerRequest & Request,const FHttpResultCallback & OnComplete)
```

[Разбор связанной реализации](symbols-0104.md#sym-103210)

Комментарий исходника

```
Registers the route to trigger test execution from the AutomationController.
```

<a id="sym-103222"></a>

## UAutomationControllerRpcRegistrationComponent::HttpAutomationControllerGenerateReportsCommand

Plugins/AutomationControllerRpc/Source/AutomationControllerRpc/Public/AutomationControllerRpcRegistrationComponent.h, строка 59 · prototype

```
bool UAutomationControllerRpcRegistrationComponent::HttpAutomationControllerGenerateReportsCommand(const FHttpServerRequest & Request,const FHttpResultCallback & OnComplete)
```

[Разбор связанной реализации](symbols-0104.md#sym-103211)

Комментарий исходника

```
Registers the route to generate a report from the previous test execution from the AutomationController.
```

<a id="sym-103223"></a>

## FBlueprintFileUtilsModule::StartupModule

Plugins/BlueprintFileUtils/Source/BlueprintFileUtils/Private/BlueprintFileUtils.cpp, строка 8 · function

```
void FBlueprintFileUtilsModule::StartupModule()
```

AST · строки 8–12

```
9 Пустое тело функции.
```

<a id="sym-103224"></a>

## FBlueprintFileUtilsModule::ShutdownModule

Plugins/BlueprintFileUtils/Source/BlueprintFileUtils/Private/BlueprintFileUtils.cpp, строка 14 · function

```
void FBlueprintFileUtilsModule::ShutdownModule()
```

AST · строки 14–19

```
15 Пустое тело функции.
```

<a id="sym-103225"></a>

## UBlueprintFileUtilsBPLibrary::UBlueprintFileUtilsBPLibrary

Plugins/BlueprintFileUtils/Source/BlueprintFileUtils/Private/BlueprintFileUtilsBPLibrary.cpp, строка 6 · function

```
UBlueprintFileUtilsBPLibrary::UBlueprintFileUtilsBPLibrary(const FObjectInitializer & ObjectInitializer)
```

AST · строки 6–10

```
7 Инициализирует — : Super(ObjectInitializer)
8 Пустое тело функции.
```

<a id="sym-103226"></a>

## UBlueprintFileUtilsBPLibrary::FindFiles

Plugins/BlueprintFileUtils/Source/BlueprintFileUtils/Private/BlueprintFileUtilsBPLibrary.cpp, строка 12 · function

```
bool UBlueprintFileUtilsBPLibrary::FindFiles(const FString & Directory,TArray<FString> & FoundFiles,const FString & FileExtension)
```

AST · строки 12–17

```
14 Вызывает IFileManager::Get().FindFiles(FoundFiles, *Directory, *FileExtension)
16 Возвращает FoundFiles.Num() > 0
```

<a id="sym-103227"></a>

## UBlueprintFileUtilsBPLibrary::FindRecursive

Plugins/BlueprintFileUtils/Source/BlueprintFileUtils/Private/BlueprintFileUtilsBPLibrary.cpp, строка 19 · function

```
bool UBlueprintFileUtilsBPLibrary::FindRecursive(const FString & StartDirectory,TArray<FString> & FoundFilenames,const FString & FileExtension,bool bFindFiles,bool bFindDirectories)
```

AST · строки 19–29

```
21 Объявляет — const bool bClearFilenameArray = true;
22 Объявляет — FString Wildcard = FileExtension;
23 Если (Wildcard.IsEmpty())
25   Записывает в Wildcard значение TEXT("*.*")
27 Вызывает IFileManager::Get().FindFilesRecursive(FoundFilenames, *StartDirectory, *Wildcard, bFindFiles, bFindDirectories, bClearFilenameArray)
28 Возвращает FoundFilenames.Num() > 0
```

<a id="sym-103228"></a>

## UBlueprintFileUtilsBPLibrary::FileExists

Plugins/BlueprintFileUtils/Source/BlueprintFileUtils/Private/BlueprintFileUtilsBPLibrary.cpp, строка 31 · function

```
bool UBlueprintFileUtilsBPLibrary::FileExists(const FString & Filename)
```

AST · строки 31–34

```
33 Возвращает IFileManager::Get().FileExists(*Filename)
```

<a id="sym-103229"></a>

## UBlueprintFileUtilsBPLibrary::DirectoryExists

Plugins/BlueprintFileUtils/Source/BlueprintFileUtils/Private/BlueprintFileUtilsBPLibrary.cpp, строка 36 · function

```
bool UBlueprintFileUtilsBPLibrary::DirectoryExists(const FString & Directory)
```

AST · строки 36–39

```
38 Возвращает IFileManager::Get().DirectoryExists(*Directory)
```

<a id="sym-103230"></a>

## UBlueprintFileUtilsBPLibrary::MakeDirectory

Plugins/BlueprintFileUtils/Source/BlueprintFileUtils/Private/BlueprintFileUtilsBPLibrary.cpp, строка 41 · function

```
bool UBlueprintFileUtilsBPLibrary::MakeDirectory(const FString & Path,bool bCreateTree)
```

AST · строки 41–44

```
43 Возвращает IFileManager::Get().MakeDirectory(*Path, bCreateTree)
```

<a id="sym-103231"></a>

## UBlueprintFileUtilsBPLibrary::DeleteDirectory

Plugins/BlueprintFileUtils/Source/BlueprintFileUtils/Private/BlueprintFileUtilsBPLibrary.cpp, строка 46 · function

```
bool UBlueprintFileUtilsBPLibrary::DeleteDirectory(const FString & Directory,bool bMustExist,bool bDeleteRecursively)
```

AST · строки 46–49

```
48 Возвращает IFileManager::Get().DeleteDirectory(*Directory, bMustExist, bDeleteRecursively)
```

<a id="sym-103232"></a>

## UBlueprintFileUtilsBPLibrary::DeleteFile

Plugins/BlueprintFileUtils/Source/BlueprintFileUtils/Private/BlueprintFileUtilsBPLibrary.cpp, строка 51 · function

```
bool UBlueprintFileUtilsBPLibrary::DeleteFile(const FString & Filename,bool bMustExist,bool bEvenIfReadOnly)
```

AST · строки 51–54

```
53 Возвращает IFileManager::Get().Delete(*Filename, bMustExist, bEvenIfReadOnly)
```

<a id="sym-103233"></a>

## UBlueprintFileUtilsBPLibrary::CopyFile

Plugins/BlueprintFileUtils/Source/BlueprintFileUtils/Private/BlueprintFileUtilsBPLibrary.cpp, строка 56 · function

```
bool UBlueprintFileUtilsBPLibrary::CopyFile(const FString & DestFilename,const FString & SrcFilename,bool bReplace,bool bEvenIfReadOnly)
```

AST · строки 56–59

```
58 Возвращает IFileManager::Get().Copy(*DestFilename, *SrcFilename, bReplace, bEvenIfReadOnly) == COPY_OK
```

<a id="sym-103234"></a>

## UBlueprintFileUtilsBPLibrary::MoveFile

Plugins/BlueprintFileUtils/Source/BlueprintFileUtils/Private/BlueprintFileUtilsBPLibrary.cpp, строка 61 · function

```
bool UBlueprintFileUtilsBPLibrary::MoveFile(const FString & DestFilename,const FString & SrcFilename,bool bReplace,bool bEvenIfReadOnly)
```

AST · строки 61–64

```
63 Возвращает IFileManager::Get().Move(*DestFilename, *SrcFilename, bReplace, bEvenIfReadOnly)
```

<a id="sym-103235"></a>

## UBlueprintFileUtilsBPLibrary::GetUserDirectory

Plugins/BlueprintFileUtils/Source/BlueprintFileUtils/Private/BlueprintFileUtilsBPLibrary.cpp, строка 66 · function

```
FString UBlueprintFileUtilsBPLibrary::GetUserDirectory()
```

Возвращает результат FPlatformProcess::UserDir без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 66–69

```
68 Возвращает FPlatformProcess::UserDir()
```

<a id="sym-103236"></a>

## FBlueprintFileUtilsModule::StartupModule

Plugins/BlueprintFileUtils/Source/BlueprintFileUtils/Public/BlueprintFileUtils.h, строка 12 · prototype

```
void FBlueprintFileUtilsModule::StartupModule()
```

[Разбор связанной реализации](symbols-0104.md#sym-103223)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-103237"></a>

## FBlueprintFileUtilsModule::ShutdownModule

Plugins/BlueprintFileUtils/Source/BlueprintFileUtils/Public/BlueprintFileUtils.h, строка 13 · prototype

```
void FBlueprintFileUtilsModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0104.md#sym-103224)

<a id="sym-103238"></a>

## UBlueprintFileUtilsBPLibrary::FindFiles

Plugins/BlueprintFileUtils/Source/BlueprintFileUtils/Public/BlueprintFileUtilsBPLibrary.h, строка 25 · prototype

```
bool UBlueprintFileUtilsBPLibrary::FindFiles(const FString & Directory,TArray<FString> & FoundFiles,const FString & FileExtension=TEXT (""))
```

[Разбор связанной реализации](symbols-0104.md#sym-103226)

Комментарий исходника

```
Finds all the files within the given directory, with optional file extension filter.

@param Directory		The absolute path to the directory to search. Ex: "C:\UnrealEditor\Pictures"
@param FoundFiles	All the files found that matched the optional FileExtension filter, or all files if none was specified.
@param FileExtension	If FileExtension is empty string "" then all files are found.
						Otherwise FileExtension can be of the form .EXT or just EXT and only files with that extension will be returned.
@return				true if anything was found, false otherwise
```

<a id="sym-103239"></a>

## UBlueprintFileUtilsBPLibrary::FindRecursive

Plugins/BlueprintFileUtils/Source/BlueprintFileUtils/Public/BlueprintFileUtilsBPLibrary.h, строка 41 · prototype

```
bool UBlueprintFileUtilsBPLibrary::FindRecursive(const FString & StartDirectory,TArray<FString> & FoundPaths,const FString & Wildcard=TEXT (""),bool bFindFiles=true,bool bFindDirectories=false)
```

[Разбор связанной реализации](symbols-0104.md#sym-103227)

Комментарий исходника

```
Finds all the files and/or directories within the given directory and any sub-directories.  Files can be found with anoptional file extension filter.

@param StartDirectory	The absolute path to the directory to start the search. Ex: "C:\UnrealEditor\Pictures"
@param FoundPaths		All the paths (directories and/or files) found
@param Wildcard			Wildcard that can be used to find files or directories with specific text in their name.  
E.g *.png to find all files ending with the png extension, *images* to find anything with the word "images" in it
							Otherwise FileExtension can be of the form .EXT or just EXT and only files with that extension will be returned.
						Does not apply to directories
@param bFindFiles		Whether or not to find files
@param bFindDirectories	Whether or not to find directories
@return					true if anything was found, false otherwise
```

<a id="sym-103240"></a>

## UBlueprintFileUtilsBPLibrary::FileExists

Plugins/BlueprintFileUtils/Source/BlueprintFileUtils/Public/BlueprintFileUtilsBPLibrary.h, строка 50 · prototype

```
bool UBlueprintFileUtilsBPLibrary::FileExists(const FString & Filename)
```

[Разбор связанной реализации](symbols-0104.md#sym-103228)

Комментарий исходника

```
Checks if a file exists

@param Filename	The filename to check 
@return			true if Filename exists, false otherwise
```

<a id="sym-103241"></a>

## UBlueprintFileUtilsBPLibrary::DirectoryExists

Plugins/BlueprintFileUtils/Source/BlueprintFileUtils/Public/BlueprintFileUtilsBPLibrary.h, строка 59 · prototype

```
bool UBlueprintFileUtilsBPLibrary::DirectoryExists(const FString & Directory)
```

[Разбор связанной реализации](symbols-0104.md#sym-103229)

Комментарий исходника

```
Checks if a directory exists

@param Directory		The directory path to check
@return				true if Directory exists, false otherwise
```

<a id="sym-103242"></a>

## UBlueprintFileUtilsBPLibrary::MakeDirectory

Plugins/BlueprintFileUtils/Source/BlueprintFileUtils/Public/BlueprintFileUtilsBPLibrary.h, строка 69 · prototype

```
bool UBlueprintFileUtilsBPLibrary::MakeDirectory(const FString & Path,bool bCreateTree=false)
```

[Разбор связанной реализации](symbols-0104.md#sym-103230)

Комментарий исходника

```
Makes a new directory, and optionally sub-directories

@param Path			The directory path to make
@param bCreateTree	If true, the entire directory tree will be created if it doesnt exist.  Otherwise only the leaft most directory will be created if possible
@return				true if the directory was created, false otherwise
```

<a id="sym-103243"></a>

## UBlueprintFileUtilsBPLibrary::DeleteDirectory

Plugins/BlueprintFileUtils/Source/BlueprintFileUtils/Public/BlueprintFileUtilsBPLibrary.h, строка 81 · prototype

```
bool UBlueprintFileUtilsBPLibrary::DeleteDirectory(const FString & Directory,bool bMustExist=false,bool bDeleteRecursively=false)
```

[Разбор связанной реализации](symbols-0104.md#sym-103231)

Комментарий исходника

```
Deletes a directory and all the files in it and optionally all sub-directories and files within it

@param Directory				The Directory to delete
@param bMustExist			If true, the directory must exist or the return value will be false
@param bDeleteRecursively	If true, all sub-directories will be deleted as well.  
If false and there are contents in the directory, the delete operation will fail.
@return						true if the directory was succesfully deleted, false otherwise
```

<a id="sym-103244"></a>

## UBlueprintFileUtilsBPLibrary::DeleteFile

Plugins/BlueprintFileUtils/Source/BlueprintFileUtils/Public/BlueprintFileUtilsBPLibrary.h, строка 85 · prototype

```
bool UBlueprintFileUtilsBPLibrary::DeleteFile(const FString & Filename,bool bMustExist=false,bool bEvenIfReadOnly=false)
```

[Разбор связанной реализации](symbols-0104.md#sym-103232)

Комментарий исходника

```
Deletes a file.
```

<a id="sym-103245"></a>

## UBlueprintFileUtilsBPLibrary::CopyFile

Plugins/BlueprintFileUtils/Source/BlueprintFileUtils/Public/BlueprintFileUtilsBPLibrary.h, строка 89 · prototype

```
bool UBlueprintFileUtilsBPLibrary::CopyFile(const FString & DestFilename,const FString & SrcFilename,bool bReplace=true,bool bEvenIfReadOnly=false)
```

[Разбор связанной реализации](symbols-0104.md#sym-103233)

Комментарий исходника

```
Copies a file.
```

<a id="sym-103246"></a>

## UBlueprintFileUtilsBPLibrary::MoveFile

Plugins/BlueprintFileUtils/Source/BlueprintFileUtils/Public/BlueprintFileUtilsBPLibrary.h, строка 92 · prototype

```
bool UBlueprintFileUtilsBPLibrary::MoveFile(const FString & DestFilename,const FString & SrcFilename,bool bReplace=true,bool bEvenIfReadOnly=false)
```

[Разбор связанной реализации](symbols-0104.md#sym-103234)

<a id="sym-103247"></a>

## UBlueprintFileUtilsBPLibrary::GetUserDirectory

Plugins/BlueprintFileUtils/Source/BlueprintFileUtils/Public/BlueprintFileUtilsBPLibrary.h, строка 96 · prototype

```
FString UBlueprintFileUtilsBPLibrary::GetUserDirectory()
```

[Разбор связанной реализации](symbols-0104.md#sym-103235)

Комментарий исходника

```
Get the users directory.  Platform specific (usually something like MyDocuments or the users home directory
```

<a id="sym-103248"></a>

## FBridgeModule::StartupModule

Plugins/Bridge/Source/Bridge/Private/BridgeModule.cpp, строка 12 · function

```
void FBridgeModule::StartupModule()
```

AST · строки 12–18

```
14 Если (GIsEditor && !IsRunningCommandlet())
16   Вызывает FBridgeUIManager::Initialize()
```

<a id="sym-103249"></a>

## FBridgeModule::ShutdownModule

Plugins/Bridge/Source/Bridge/Private/BridgeModule.cpp, строка 20 · function

```
void FBridgeModule::ShutdownModule()
```

AST · строки 20–33

```
22 Вызывает FBridgeUIManager::Shutdown()
25 Объявляет — TArray<NodeProcessRunnableThread*> NodeThreads = FNodeProcessManager::Get()->NodeThreads;
26 Цикл — for (int i = 0; i < NodeThreads.Num(); i++)
28   Если (NodeThreads[i] != nullptr)
30     Вызывает NodeThreads[i]->Exit()
```

<a id="sym-103250"></a>

## IMPLEMENT_MODULE

Plugins/Bridge/Source/Bridge/Private/BridgeModule.cpp, строка 36 · prototype

```
IMPLEMENT_MODULE(FBridgeModule,Bridge)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-103251"></a>

## FNodeCommManager::Get

Plugins/Bridge/Source/Bridge/Private/NodeCommManager.cpp, строка 8 · function

```
TSharedPtr<FNodeCommManager> FNodeCommManager::Get()
```

AST · строки 8–15

```
10 Если (!NodeCommManager.IsValid())
12   Записывает в NodeCommManager значение MakeShareable(new FNodeCommManager)
14 Возвращает NodeCommManager
```

<a id="sym-103252"></a>

## FNodeCommManager::NodeDataReceived

Plugins/Bridge/Source/Bridge/Private/NodeCommManager.cpp, строка 17 · function

```
void FNodeCommManager::NodeDataReceived(const FString & NodeData)
```

Передаёт управление UE_LOGF с аргументами LogTemp, Error, "Data received from Node process". Сам вызов записан как отдельная инструкция.

AST · строки 17–20

```
19 Вызывает UE_LOGF(LogTemp, Error, "Data received from Node process")
```

<a id="sym-103253"></a>

## FNodeCommManager::FNodeCommManager

Plugins/Bridge/Source/Bridge/Private/NodeCommManager.h, строка 8 · prototype

```
FNodeCommManager::FNodeCommManager()
```

Явное объявление · строки 8–8

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-103254"></a>

## FNodeCommManager::Get

Plugins/Bridge/Source/Bridge/Private/NodeCommManager.h, строка 12 · prototype

```
TSharedPtr<FNodeCommManager> FNodeCommManager::Get()
```

[Разбор связанной реализации](symbols-0104.md#sym-103251)

<a id="sym-103255"></a>

## FNodeCommManager::NodeDataReceived

Plugins/Bridge/Source/Bridge/Private/NodeCommManager.h, строка 13 · prototype

```
void FNodeCommManager::NodeDataReceived(const FString & NodeData)
```

[Разбор связанной реализации](symbols-0104.md#sym-103252)

<a id="sym-103256"></a>

## FBifrostNodeInfo::GENERATED_USTRUCT_BODY

Plugins/Bridge/Source/Bridge/Private/NodeCommManager.h, строка 21 · prototype

```
FBifrostNodeInfo::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-103257"></a>

## UNodePort::UNodePort

Plugins/Bridge/Source/Bridge/Private/NodePort.cpp, строка 8 · function

```
UNodePort::UNodePort(const FObjectInitializer & ObjectInitializer)
```

AST · строки 8–11

```
9 Инициализирует — : Super(ObjectInitializer)
10 Пустое тело функции.
```

<a id="sym-103258"></a>

## UNodePort::GetNodePort

Plugins/Bridge/Source/Bridge/Private/NodePort.cpp, строка 13 · function

```
FString UNodePort::GetNodePort()
```

AST · строки 13–22

```
15 Объявляет — FString NodePort;
16 Если (FFileHelper::LoadFileToString(NodePort, *PortFilePath))
18   Возвращает NodePort
21 Возвращает TEXT("0")
```

<a id="sym-103259"></a>

## UNodePort::IsNodeRunning

Plugins/Bridge/Source/Bridge/Private/NodePort.cpp, строка 24 · function

```
bool UNodePort::IsNodeRunning()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 24–27

```
26 Возвращает true
```

<a id="sym-103260"></a>

## UNodePort::GetNodePort

Plugins/Bridge/Source/Bridge/Private/NodePort.h, строка 16 · prototype

```
FString UNodePort::GetNodePort()
```

[Разбор связанной реализации](symbols-0104.md#sym-103258)

<a id="sym-103261"></a>

## UNodePort::IsNodeRunning

Plugins/Bridge/Source/Bridge/Private/NodePort.h, строка 19 · prototype

```
bool UNodePort::IsNodeRunning()
```

[Разбор связанной реализации](symbols-0104.md#sym-103259)

<a id="sym-103262"></a>

## FNodeProcessManager::Get

Plugins/Bridge/Source/Bridge/Private/NodeProcess.cpp, строка 11 · function

```
TSharedPtr<FNodeProcessManager> FNodeProcessManager::Get()
```

AST · строки 11–18

```
13 Если (!NodeProcessManager.IsValid())
15   Записывает в NodeProcessManager значение MakeShareable(new FNodeProcessManager)
17 Возвращает NodeProcessManager
```

<a id="sym-103263"></a>

## FNodeProcessManager::GetPluginPath

Plugins/Bridge/Source/Bridge/Private/NodeProcess.cpp, строка 20 · function

```
const FString FNodeProcessManager::GetPluginPath() const
```

AST · строки 20–23

```
22 Возвращает FPaths::Combine(FPaths::EnginePluginsDir(), BridgePluginName)
```

<a id="sym-103264"></a>

## FNodeProcessManager::GetProcessURL

Plugins/Bridge/Source/Bridge/Private/NodeProcess.cpp, строка 25 · function

```
const FString FNodeProcessManager::GetProcessURL() const
```

AST · строки 25–37

```
27 Ветка препроцессора — #if PLATFORM_WINDOWS
28   Объявляет — FString MainFilePath = FPaths::ConvertRelativePathToFull(FPaths::Combine(GetPluginPath(), TEXT("ThirdParty"), TEXT("Win"), TEXT("node-bifrost.exe")));
29   Возвращает *MainFilePath
30   Ветка препроцессора — #elif PLATFORM_MAC
31     Объявляет — FString MainFilePath = FPaths::ConvertRelativePathToFull(FPaths::Combine(GetPluginPath(), TEXT("ThirdParty"), TEXT("Mac"), TEXT("node-bifrost.app")));
32     Возвращает *MainFilePath
33     Ветка препроцессора — #elif PLATFORM_LINUX
34       Объявляет — FString MainFilePath = FPaths::ConvertRelativePathToFull(FPaths::Combine(GetPluginPath(), TEXT("ThirdParty"), TEXT("Linux"), TEXT("node-bifrost")));
35       Возвращает *MainFilePath
```

<a id="sym-103265"></a>

## FNodeProcessManager::StartNodeProcess

Plugins/Bridge/Source/Bridge/Private/NodeProcess.cpp, строка 39 · function

```
void FNodeProcessManager::StartNodeProcess()
```

AST · строки 39–51

```
41 Объявляет — const FString ProcessURL = GetProcessURL();
43 Ветка препроцессора — #if PLATFORM_WINDOWS || PLATFORM_LINUX
44   Записывает в NodeProcessHandle значение FPlatformProcess::CreateProc(*ProcessURL, TEXT(""), true, true, true, &OutProcessId, 0, NULL, NULL, NULL)
46   Объявляет — int32 ReturnCode;
47   Вызывает FPlatformProcess::GetProcReturnCode(NodeProcessHandle, &ReturnCode)
48   Ветка препроцессора — #elif PLATFORM_MAC
49     Вызывает NodeThreads.Add(new NodeProcessRunnableThread())
```

<a id="sym-103266"></a>

## FNodeProcessManager::RestartNodeProcess

Plugins/Bridge/Source/Bridge/Private/NodeProcess.cpp, строка 53 · function

```
void FNodeProcessManager::RestartNodeProcess()
```

AST · строки 53–56

```
55 Вызывает NodeThreads.Add(new NodeProcessRunnableThread())
```

<a id="sym-103267"></a>

## FNodeProcessManager::FNodeProcessManager

Plugins/Bridge/Source/Bridge/Private/NodeProcess.h, строка 12 · prototype

```
FNodeProcessManager::FNodeProcessManager()
```

Явное объявление · строки 12–12

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-103268"></a>

## FNodeProcessManager::GetProcessURL

Plugins/Bridge/Source/Bridge/Private/NodeProcess.h, строка 19 · prototype

```
const FString FNodeProcessManager::GetProcessURL() const
```

[Разбор связанной реализации](symbols-0104.md#sym-103264)

<a id="sym-103269"></a>

## FNodeProcessManager::GetPluginPath

Plugins/Bridge/Source/Bridge/Private/NodeProcess.h, строка 20 · prototype

```
const FString FNodeProcessManager::GetPluginPath() const
```

[Разбор связанной реализации](symbols-0104.md#sym-103263)

<a id="sym-103270"></a>

## FNodeProcessManager::Get

Plugins/Bridge/Source/Bridge/Private/NodeProcess.h, строка 23 · prototype

```
TSharedPtr<FNodeProcessManager> FNodeProcessManager::Get()
```

[Разбор связанной реализации](symbols-0104.md#sym-103262)

<a id="sym-103271"></a>

## FNodeProcessManager::StartNodeProcess

Plugins/Bridge/Source/Bridge/Private/NodeProcess.h, строка 25 · prototype

```
void FNodeProcessManager::StartNodeProcess()
```

[Разбор связанной реализации](symbols-0104.md#sym-103265)

<a id="sym-103272"></a>

## FNodeProcessManager::RestartNodeProcess

Plugins/Bridge/Source/Bridge/Private/NodeProcess.h, строка 26 · prototype

```
void FNodeProcessManager::RestartNodeProcess()
```

[Разбор связанной реализации](symbols-0104.md#sym-103266)

<a id="sym-103273"></a>

## NodeProcessRunnableThread::NodeProcessRunnableThread

Plugins/Bridge/Source/Bridge/Private/NodeProcessRunnableThread.cpp, строка 7 · function

```
NodeProcessRunnableThread::NodeProcessRunnableThread()
```

AST · строки 7–10

```
9 Записывает в Thread значение FRunnableThread::Create(this, TEXT("Bridge Background Service Thread"))
```

<a id="sym-103274"></a>

## NodeProcessRunnableThread::~NodeProcessRunnableThread

Plugins/Bridge/Source/Bridge/Private/NodeProcessRunnableThread.cpp, строка 12 · function

```
NodeProcessRunnableThread::~NodeProcessRunnableThread()
```

AST · строки 12–19

```
14 Если (Thread != nullptr)
16   Вызывает Thread->Kill(true)
17   Операция — delete Thread
```

<a id="sym-103275"></a>

## NodeProcessRunnableThread::Run

Plugins/Bridge/Source/Bridge/Private/NodeProcessRunnableThread.cpp, строка 21 · function

```
uint32 NodeProcessRunnableThread::Run()
```

AST · строки 21–37

```
24 Объявляет — const FString BridgePluginName = TEXT("Bridge");
25 Объявляет — const FString PluginPath = FPaths::Combine(FPaths::EnginePluginsDir(), BridgePluginName);
26 Ветка препроцессора — #if PLATFORM_WINDOWS
27   Объявляет — FString MainFilePath = FPaths::ConvertRelativePathToFull(FPaths::Combine(PluginPath, TEXT("ThirdParty"), TEXT("Win"), TEXT("node-bifrost.exe")));
28   Ветка препроцессора — #elif PLATFORM_MAC
29     Объявляет — FString MainFilePath = FPaths::ConvertRelativePathToFull(FPaths::Combine(PluginPath, TEXT("ThirdParty"), TEXT("Mac"), TEXT("node-bifrost.app")));
30     Ветка препроцессора — #elif PLATFORM_LINUX
31       Объявляет — FString MainFilePath = FPaths::ConvertRelativePathToFull(FPaths::Combine(PluginPath, TEXT("ThirdParty"), TEXT("Linux"), TEXT("node-bifrost")));
34 Вызывает FPlatformProcess::ExecElevatedProcess(*MainFilePath, NULL, NULL)
36 Возвращает 0
```

<a id="sym-103276"></a>

## NodeProcessRunnableThread::NodeProcessRunnableThread

Plugins/Bridge/Source/Bridge/Private/NodeProcessRunnableThread.h, строка 10 · prototype

```
NodeProcessRunnableThread::NodeProcessRunnableThread()
```

[Разбор связанной реализации](symbols-0104.md#sym-103273)

<a id="sym-103277"></a>

## NodeProcessRunnableThread::~NodeProcessRunnableThread

Plugins/Bridge/Source/Bridge/Private/NodeProcessRunnableThread.h, строка 11 · prototype

```
NodeProcessRunnableThread::~NodeProcessRunnableThread()
```

[Разбор связанной реализации](symbols-0104.md#sym-103274)

<a id="sym-103278"></a>

## NodeProcessRunnableThread::Run

Plugins/Bridge/Source/Bridge/Private/NodeProcessRunnableThread.h, строка 14 · prototype

```
uint32 NodeProcessRunnableThread::Run()
```

[Разбор связанной реализации](symbols-0104.md#sym-103275)

Комментарий исходника

```
FRunnable functions
```

<a id="sym-103279"></a>

## FBridgeStyle::Initialize

Plugins/Bridge/Source/Bridge/Private/UI/BridgeStyle.cpp, строка 13 · function

```
void FBridgeStyle::Initialize()
```

AST · строки 13–20

```
15 Если (!MSStyleInstance.IsValid())
17   Записывает в MSStyleInstance значение Create()
18   Вызывает FSlateStyleRegistry::RegisterSlateStyle(*MSStyleInstance)
```

<a id="sym-103280"></a>

## FBridgeStyle::Shutdown

Plugins/Bridge/Source/Bridge/Private/UI/BridgeStyle.cpp, строка 22 · function

```
void FBridgeStyle::Shutdown()
```

AST · строки 22–30

```
24 Если (MSStyleInstance.IsValid())
27   Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*MSStyleInstance)
28   Вызывает MSStyleInstance.Reset()
```

<a id="sym-103281"></a>

## FBridgeStyle::GetStyleSetName

Plugins/Bridge/Source/Bridge/Private/UI/BridgeStyle.cpp, строка 32 · function

```
FName FBridgeStyle::GetStyleSetName()
```

AST · строки 32–36

```
34 Объявляет — static FName StyleSetName(TEXT("BridgeStyle"));
35 Возвращает StyleSetName
```

<a id="sym-103282"></a>

## FBridgeStyle::GetContextName

Plugins/Bridge/Source/Bridge/Private/UI/BridgeStyle.cpp, строка 38 · function

```
FName FBridgeStyle::GetContextName()
```

AST · строки 38–42

```
41 Возвращает FName(TEXT("Bridge"))
```

<a id="sym-103283"></a>

## FBridgeStyle::Create

Plugins/Bridge/Source/Bridge/Private/UI/BridgeStyle.cpp, строка 49 · function

```
TUniquePtr<FSlateStyleSet> FBridgeStyle::Create()
```

AST · строки 49–54

```
51 Объявляет — TUniquePtr< FSlateStyleSet > Style = MakeUnique<FSlateStyleSet>(GetStyleSetName());
52 Вызывает Style->SetContentRoot(FPaths::EnginePluginsDir() / TEXT("Bridge/Resources"))
53 Возвращает Style
```

<a id="sym-103284"></a>

## FBridgeStyle::SetIcon

Plugins/Bridge/Source/Bridge/Private/UI/BridgeStyle.cpp, строка 56 · function

```
void FBridgeStyle::SetIcon(const FString & StyleName,const FString & ResourcePath)
```

AST · строки 56–66

```
58 Объявляет — FSlateStyleSet* Style = MSStyleInstance.Get();
60 Объявляет — FString Name(GetContextName().ToString());
61 Записывает в Name значение Name + "." + StyleName
62 Вызывает Style->Set(*Name, new IMAGE_BRUSH(ResourcePath, Icon40x40))
64 Обновляет Name операцией += с ".Small"
65 Вызывает Style->Set(*Name, new IMAGE_BRUSH(ResourcePath, Icon20x20))
```

<a id="sym-103285"></a>

## FBridgeStyle::SetSVGIcon

Plugins/Bridge/Source/Bridge/Private/UI/BridgeStyle.cpp, строка 68 · function

```
void FBridgeStyle::SetSVGIcon(const FString & StyleName,const FString & ResourcePath)
```

AST · строки 68–78

```
70 Объявляет — FSlateStyleSet* Style = MSStyleInstance.Get();
72 Объявляет — FString Name(GetContextName().ToString());
73 Записывает в Name значение Name + "." + StyleName
74 Вызывает Style->Set(*Name, new IMAGE_BRUSH_SVG(ResourcePath, Icon40x40))
76 Обновляет Name операцией += с ".Small"
77 Вызывает Style->Set(*Name, new IMAGE_BRUSH_SVG(ResourcePath, Icon20x20))
```

<a id="sym-103286"></a>

## FBridgeStyle::Get

Plugins/Bridge/Source/Bridge/Private/UI/BridgeStyle.cpp, строка 83 · function

```
const ISlateStyle & FBridgeStyle::Get()
```

Границы Ctags · строки 83–87

```
85 Вызывает check(MSStyleInstance)
86 Возвращает *MSStyleInstance
```

<a id="sym-103287"></a>

## FBridgeStyle::Initialize

Plugins/Bridge/Source/Bridge/Private/UI/BridgeStyle.h, строка 10 · prototype

```
void FBridgeStyle::Initialize()
```

[Разбор связанной реализации](symbols-0104.md#sym-103279)

<a id="sym-103288"></a>

## FBridgeStyle::Shutdown

Plugins/Bridge/Source/Bridge/Private/UI/BridgeStyle.h, строка 11 · prototype

```
void FBridgeStyle::Shutdown()
```

[Разбор связанной реализации](symbols-0104.md#sym-103280)

<a id="sym-103289"></a>

## FBridgeStyle::Get

Plugins/Bridge/Source/Bridge/Private/UI/BridgeStyle.h, строка 13 · prototype

```
const ISlateStyle & FBridgeStyle::Get()
```

[Разбор связанной реализации](symbols-0104.md#sym-103286)

<a id="sym-103290"></a>

## FBridgeStyle::GetStyleSetName

Plugins/Bridge/Source/Bridge/Private/UI/BridgeStyle.h, строка 14 · prototype

```
FName FBridgeStyle::GetStyleSetName()
```

[Разбор связанной реализации](symbols-0104.md#sym-103281)

<a id="sym-103291"></a>

## FBridgeStyle::GetContextName

Plugins/Bridge/Source/Bridge/Private/UI/BridgeStyle.h, строка 15 · prototype

```
FName FBridgeStyle::GetContextName()
```

[Разбор связанной реализации](symbols-0104.md#sym-103282)

<a id="sym-103292"></a>

## FBridgeStyle::SetIcon

Plugins/Bridge/Source/Bridge/Private/UI/BridgeStyle.h, строка 17 · prototype

```
void FBridgeStyle::SetIcon(const FString & StyleName,const FString & ResourcePath)
```

[Разбор связанной реализации](symbols-0104.md#sym-103284)

<a id="sym-103293"></a>

## FBridgeStyle::SetSVGIcon

Plugins/Bridge/Source/Bridge/Private/UI/BridgeStyle.h, строка 18 · prototype

```
void FBridgeStyle::SetSVGIcon(const FString & StyleName,const FString & ResourcePath)
```

[Разбор связанной реализации](symbols-0104.md#sym-103285)

<a id="sym-103294"></a>

## FBridgeStyle::Create

Plugins/Bridge/Source/Bridge/Private/UI/BridgeStyle.h, строка 20 · prototype

```
TUniquePtr<FSlateStyleSet> FBridgeStyle::Create()
```

[Разбор связанной реализации](symbols-0104.md#sym-103283)

<a id="sym-103295"></a>

## FBridgeUIManager::Initialize

Plugins/Bridge/Source/Bridge/Private/UI/BridgeUIManager.cpp, строка 37 · function

```
void FBridgeUIManager::Initialize()
```

AST · строки 37–45

```
39 Если (!Instance.IsValid())
42   Записывает в Instance значение MakeShareable(new FBridgeUIManagerImpl)
43   Вызывает Instance->Initialize()
```

<a id="sym-103296"></a>

## FBridgeUIManagerImpl::Initialize

Plugins/Bridge/Source/Bridge/Private/UI/BridgeUIManager.cpp, строка 47 · function

```
void FBridgeUIManagerImpl::Initialize()
```

AST · строки 47–51

```
49 Вызывает FBridgeStyle::Initialize()
50 Вызывает SetupMenuItem()
```

<a id="sym-103297"></a>

## FBridgeUIManagerImpl::SetupMenuItem

Plugins/Bridge/Source/Bridge/Private/UI/BridgeUIManager.cpp, строка 53 · function

```
void FBridgeUIManagerImpl::SetupMenuItem()
```

AST · строки 53–132

```
55 Вызывает FBridgeStyle::SetIcon("Logo", "Logo80x80")
56 Вызывает FBridgeStyle::SetIcon("ContextLogo", "Logo32x32")
57 Вызывает FBridgeStyle::SetSVGIcon("MenuLogo", "QuixelBridgeB")
58 Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::LoadModuleChecked<FLevelEditorModule>(LEVELEDITOR_MODULE_NAME);
59 Объявляет — TSharedPtr<FExtender> ToolbarExtender = MakeShareable(new FExtender);
60 Вызывает ToolbarExtender->AddToolBarExtension("Settings", EExtensionHook::After, nullptr, FToolBarExtensionDelegate::CreateRaw(this, &FBridgeUIManagerImpl::FillToolbar))
61 Вызывает LevelEditorModule.GetToolBarExtensibilityManager()->AddExtender(ToolbarExtender)
75 Объявляет — UToolMenu* AddMenu = UToolMenus::Get()->ExtendMenu("LevelEditor.LevelEditorToolBar.AddQuickMenu");
76 Объявляет — FToolMenuSection& Section = AddMenu->FindOrAddSection("Content");
77 Записывает в Section.AddMenuEntry("OpenBridgeTab", LOCTEXT("OpenBridgeTab_Label", "Quixel Bridge"), LOCTEXT("OpenBridgeTab_Desc", "Opens the Quixel Bridge."), FSlateIcon(FBridgeStyle::GetStyleSetName(), "Bridge.MenuLogo"), FUIAction(FExecuteAction::CreateRaw(this, &FBridgeUIManagerImpl::CreateWindow), FCanExecuteAction()) ).InsertPosition значение FToolMenuInsert("ImportContent", EToolMenuInsertType::After)
85 Объявляет — UToolMenu* WindowMenu = UToolMenus::Get()->ExtendMenu("MainFrame.MainMenu.Window");
86 Объявляет — FToolMenuSection* ContentSectionPtr = WindowMenu->FindSection("GetContent");
87 Если (!ContentSectionPtr)
89   Записывает в ContentSectionPtr значение &WindowMenu->AddSection("GetContent", NSLOCTEXT("MainAppMenu", "GetContentHeader", "Get Content"))
91 Вызывает ContentSectionPtr->AddMenuEntry("OpenBridgeTab", LOCTEXT("OpenBridgeTab_Label", "Quixel Bridge"), LOCTEXT("OpenBridgeTab_Desc", "Opens the Quixel Bridge."), FSlateIcon(FBridgeStyle::GetStyleSetName(), "Bridge.MenuLogo"), FUIAction(FExecuteAction::CreateRaw(this, &FBridgeUIManagerImpl::CreateWindow), FCanExecuteAction()) )
100 Объявляет — UToolMenu* ContextMenu = UToolMenus::Get()->ExtendMenu("ContentBrowser.AddNewContextMenu");
102 Объявляет — FToolMenuSection& ContextMenuSection = ContextMenu->FindOrAddSection("ContentBrowserGetContent");
104 Объявляет — TWeakPtr<FBridgeUIManagerImpl> WeakPtr = AsShared();
105 Вызывает ContextMenuSection.AddDynamicEntry("GetMegascans", FNewToolMenuSectionDelegate::CreateLambda([WeakPtr](FToolMenuSection& InSection) { UContentBrowserDataMenuContext_AddNewMenu* AddNewMenuContext = InSection.FindContext<UContentBrowserDataMenuContext_AddNewMenu>(); if (AddNewMenuContext && AddNewMenuContext->bCanBeModified && AddNewMenuContext->bContainsValidPackagePath && WeakPtr.IsValid()) { InSection.AddMenuEntry( "GetMegascans", LOCTEXT("OpenBridgeTabText", "Add Quixel Content"), LOCTEXT("GetBridgeTooltip", "Add Megascans and DHI assets to project."), FSlateIcon(FBridgeStyle::GetStyleSetName(), "Bridge.MenuLogo"), FUIAction(FExecuteAction::CreateSP(WeakPtr.Pin().ToSharedRef(), &FBridgeUIManagerImpl::CreateWindow), FCanExecuteAction()) ); } }))
127 Вызывает FGlobalTabmanager::Get()->RegisterNomadTabSpawner(BridgeTabName, FOnSpawnTab::CreateRaw(this, &FBridgeUIManagerImpl::CreateBridgeTab)) .SetDisplayName(BridgeTabDisplay) .SetAutoGenerateMenuEntry(false) .SetTooltipText(BridgeToolTip)
```

<a id="sym-103298"></a>

## FBridgeUIManagerImpl::SetupMenuItem::__anonc34f453c0102

Plugins/Bridge/Source/Bridge/Private/UI/BridgeUIManager.cpp, строка 106 · function

```
FBridgeUIManagerImpl::SetupMenuItem::__anonc34f453c0102(FToolMenuSection& InSection)
```

Лямбда AST · строки 106–118

```
105 Захват лямбды — [WeakPtr]
107 Объявляет — UContentBrowserDataMenuContext_AddNewMenu* AddNewMenuContext = InSection.FindContext<UContentBrowserDataMenuContext_AddNewMenu>();
108 Если (AddNewMenuContext && AddNewMenuContext->bCanBeModified && AddNewMenuContext->bContainsValidPackagePath && WeakPtr.IsValid())
110   Вызывает InSection.AddMenuEntry( "GetMegascans", LOCTEXT("OpenBridgeTabText", "Add Quixel Content"), LOCTEXT("GetBridgeTooltip", "Add Megascans and DHI assets to project."), FSlateIcon(FBridgeStyle::GetStyleSetName(), "Bridge.MenuLogo"), FUIAction(FExecuteAction::CreateSP(WeakPtr.Pin().ToSharedRef(), &FBridgeUIManagerImpl::CreateWindow), FCanExecuteAction()) )
```

<a id="sym-103299"></a>

## FBridgeUIManagerImpl::AddPluginMenu

Plugins/Bridge/Source/Bridge/Private/UI/BridgeUIManager.cpp, строка 134 · function

```
void FBridgeUIManagerImpl::AddPluginMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 134–146

```
136 Вызывает MenuBuilder.BeginSection("CustomMenu", TAttribute<FText>(FText::FromString("Quixel")))
138 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("OpenWindow", "Quixel Bridge"), LOCTEXT("ToolTip", "Open Quixel Bridge"), FSlateIcon(FBridgeStyle::GetStyleSetName(), "Bridge.Logo"), FUIAction(FExecuteAction::CreateRaw(this, &FBridgeUIManagerImpl::CreateWindow)) )
145 Вызывает MenuBuilder.EndSection()
```

<a id="sym-103300"></a>

## FBridgeUIManagerImpl::FillToolbar

Plugins/Bridge/Source/Bridge/Private/UI/BridgeUIManager.cpp, строка 148 · function

```
void FBridgeUIManagerImpl::FillToolbar(FToolBarBuilder & ToolbarBuilder)
```

AST · строки 148–163

```
150 Вызывает ToolbarBuilder.BeginSection(TEXT("QuixelBridge"))
152 Вызывает ToolbarBuilder.AddToolBarButton( FUIAction(FExecuteAction::CreateRaw(this, &FBridgeUIManagerImpl::CreateWindow)), FName(TEXT("Quixel Bridge")), LOCTEXT("QMSLiveLink_label", "Bridge"), LOCTEXT("WorldProperties_ToolTipOverride", "Megascans Link with Bridge"), FSlateIcon(FBridgeStyle::GetStyleSetName(), "Bridge.Logo"), EUserInterfaceActionType::Button, FName(TEXT("QuixelBridge")) )
162 Вызывает ToolbarBuilder.EndSection()
```

<a id="sym-103301"></a>

## FBridgeUIManagerImpl::CreateWindow

Plugins/Bridge/Source/Bridge/Private/UI/BridgeUIManager.cpp, строка 165 · function

```
void FBridgeUIManagerImpl::CreateWindow()
```

AST · строки 165–190

```
167 Вызывает FGlobalTabmanager::Get()->TryInvokeTab(BridgeTabName)
171 Объявляет — TArray<TSharedRef<SWindow>> Windows = FSlateApplication::Get().GetTopLevelWindows();
172 Если (Windows.Num() > 0)
174   Объявляет — FVector2D MainWindowSize = Windows[0]->GetSizeInScreen();
175   Объявляет — float DesiredWidth = 1650;
176   Объявляет — float DesiredHeight = 900;
178   Если (DesiredWidth < MainWindowSize.X && DesiredHeight < MainWindowSize.Y && LocalBrowserDock->GetParentWindow().IsValid())
181     Если (LocalBrowserDock->GetParentWindow() == Windows[0])
183       Завершает вызов без значения
186     Вызывает LocalBrowserDock->GetParentWindow()->Resize(FVector2D(DesiredWidth, DesiredHeight))
187     Вызывает LocalBrowserDock->GetParentWindow()->MoveWindowTo(FVector2D((MainWindowSize.X - DesiredWidth) - 17, MainWindowSize.Y - DesiredHeight) / 2)
```

<a id="sym-103302"></a>

## FBridgeUIManager::Shutdown

Plugins/Bridge/Source/Bridge/Private/UI/BridgeUIManager.cpp, строка 192 · function

```
void FBridgeUIManager::Shutdown()
```

AST · строки 192–208

```
194 Если (FBridgeUIManager::Instance.IsValid())
196   Если (FBridgeUIManager::Instance->WebBrowserWidget != NULL && FBridgeUIManager::Instance->WebBrowserWidget.IsValid())
198     Записывает в FBridgeUIManager::Instance->WebBrowserWidget значение NULL
200   Если (FBridgeUIManager::Instance->LocalBrowserDock != NULL && FBridgeUIManager::Instance->LocalBrowserDock.IsValid())
202     Записывает в FBridgeUIManager::Instance->LocalBrowserDock значение NULL
206 Вызывает FBridgeStyle::Shutdown()
207 Вызывает FGlobalTabmanager::Get()->UnregisterNomadTabSpawner(BridgeTabName)
```

<a id="sym-103303"></a>

## FBridgeUIManagerImpl::CreateBridgeTab

Plugins/Bridge/Source/Bridge/Private/UI/BridgeUIManager.cpp, строка 210 · function

```
TSharedRef<SDockTab> FBridgeUIManagerImpl::CreateBridgeTab(const FSpawnTabArgs & Args)
```

AST · строки 210–392

```
212 Объявляет — IWebBrowserModule& WebBrowserModule = IWebBrowserModule::Get();
213 Если (!IWebBrowserModule::IsAvailable() || !WebBrowserModule.IsWebModuleAvailable())
215   Вызывает UE_LOGF(LogTemp, Error, "WebBrowserModule isn't available! Can't display Quixel Bridge tab contents.")
216   Возвращает SAssignNew(LocalBrowserDock, SDockTab) .TabRole(ETabRole::NomadTab) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(FMargin(0, 32, 0, 0)) .HAlign(HAlign_Center) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.Warning")) ] + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Center) [ SNew(STextBlock) .Text(FText::FromString("Unable to display the Quixel Bridge Browser")) .Justification(ETextJustify::Center) ] ]
240 Вызывает FNodeProcessManager::Get()->StartNodeProcess()
243 Ветка препроцессора — #if PLATFORM_MAC
244   Вызывает FGenericPlatformProcess::Sleep(1)
247 Объявляет — FString PluginPath = FPaths::Combine(FPaths::EnginePluginsDir(), TEXT("Bridge"));
248 Объявляет — FString IndexUrl = FPaths::ConvertRelativePathToFull(FPaths::Combine(PluginPath, TEXT("ThirdParty"), TEXT("megascans"), TEXT("index.html")));
249 Объявляет — FString TokenPath = FPaths::ConvertRelativePathToFull(FPaths::Combine(PluginPath, TEXT("ThirdParty"), TEXT("megascans"), TEXT("token")));
251 Объявляет — FString IndexFileContent;
252 Вызывает FFileHelper::LoadFileToString(IndexFileContent, *IndexUrl)
254 Объявляет — FString Token;
255 Вызывает FFileHelper::LoadFileToString(Token, *TokenPath)
257 Объявляет — FString FinalUrl;
258 Если (Token.Len() > 0)
260   Объявляет — TSharedPtr<FJsonObject> JsonParsed;
261   Объявляет — TSharedRef<TJsonReader<TCHAR>> JsonReader = TJsonReaderFactory<TCHAR>::Create(Token);
262   Если (FJsonSerializer::Deserialize(JsonReader, JsonParsed))
264     Объявляет — FString AccessToken = JsonParsed->GetStringField(TEXT("token"));
265     Объявляет — FString RefreshToken = JsonParsed->GetStringField(TEXT("refreshToken"));
266     Объявляет — const FString FileUrl = FPaths::Combine(TEXT("file:///"), IndexUrl);
267     Записывает в FinalUrl значение FString::Printf(TEXT("%s?token=%s&refreshToken=%s"), *FileUrl, *AccessToken, *RefreshToken)
270 Иначе
272   Записывает в FinalUrl значение FPaths::Combine(TEXT("file:///"), IndexUrl)
275 Объявляет — FCreateBrowserWindowSettings WindowSettings;
276 Записывает в WindowSettings.InitialURL значение FinalUrl
278 Ветка препроцессора — #if PLATFORM_MAC
279   Записывает в WindowSettings.bMobileJSReturnInDict значение false
282 Объявляет — IWebBrowserSingleton* WebBrowserSingleton = WebBrowserModule.GetSingleton();
283 Объявляет — TSharedPtr<IWebBrowserWindow> Browser = WebBrowserSingleton->CreateBrowserWindow(WindowSettings);
284 Если (!Browser.IsValid())
286   Вызывает UE_LOGF(LogTemp, Error, "WebBrowserWindow is invalid! Can't display Quixel Bridge tab contents.")
287   Возвращает SAssignNew(LocalBrowserDock, SDockTab) .TabRole(ETabRole::NomadTab) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(FMargin(0, 32, 0, 0)) .HAlign(HAlign_Center) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.Warning")) ] + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Center) [ SNew(STextBlock) .Text(FText::FromString("Unable to display the Quixel Bridge Browser")) .Justification(ETextJustify::Center) ] ]
310 Вызывает SAssignNew(WebBrowserWidget, SWebBrowser, Browser) .ShowAddressBar(false) .ShowControls(false)
314 Ветка препроцессора — #ifdef ENABLE_BROWSER_DEV_TOOLS
315   Вызывает WebBrowserSingleton->SetDevToolsShortcutEnabled(true)
316   Вызывает Browser->OnCreateWindow().BindLambda([](const TWeakPtr<IWebBrowserWindow>& NewBrowserWindow, const TWeakPtr<IWebBrowserPopupFeatures>& PopupFeatures) { // Initialize a dialog auto DialogMainWindow = SNew(SWindow) .Title(FText::FromString(TEXT("Chrome Debugging Tools"))) .ClientSize(FVector2D(700, 700)) .SupportsMaximize(true) .SupportsMinimize(true) [ SNew(SVerticalBox) + SVerticalBox::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ SNew(SWebBrowser, NewBrowserWindow.Pin()) ] ]; FSlateApplication::Get().AddWindow(DialogMainWindow); return true; })
341 Вызывает Browser->OnUnhandledKeyUp().BindLambda([](const FKeyEvent&) { return true; })
342 Вызывает Browser->OnUnhandledKeyDown().BindLambda([](const FKeyEvent&) { return true; })
344 Операция — SAssignNew(LocalBrowserDock, SDockTab) .OnTabClosed_Lambda([](TSharedRef<class SDockTab> InParentTab) { // Kill node process if bound FBridgeUIManager::BrowserBinding->OnExitDelegate.ExecuteIfBound("Plugin Window Closed"); FBridgeUIManager::BrowserBinding = NULL; // Clean up browser FBridgeUIManager::Instance->LocalBrowserDock = NULL; if (FBridgeUIManager::Instance->WebBrowserWidget.IsValid()) { FBridgeUIManager::Instance->WebBrowserWidget.Reset(); } }) .TabRole(ETabRole::NomadTab) [ WebBrowserWidget.ToSharedRef() ]
363 Вызывает LocalBrowserDock->SetOnTabDraggedOverDockArea( FSimpleDelegate::CreateLambda([IndexUrl]() { FBridgeUIManager::Instance->WebBrowserWidget->Invalidate(EInvalidateWidgetReason::Layout); }) )
369 Вызывает LocalBrowserDock->SetOnTabRelocated( FSimpleDelegate::CreateLambda([IndexUrl]() { FBridgeUIManager::Instance->WebBrowserWidget->Invalidate(EInvalidateWidgetReason::Layout); }) )
376 Если (WebBrowserWidget.IsValid())
378   Объявляет — UNodePort* NodePortInfo = NewObject<UNodePort>();
379   Записывает в FBridgeUIManager::BrowserBinding значение NewObject<UBrowserBinding>()
380   Вызывает FBridgeUIManager::Instance->WebBrowserWidget->BindUObject(TEXT("NodePortInfo"), NodePortInfo, true)
381   Вызывает FBridgeUIManager::Instance->WebBrowserWidget->BindUObject(TEXT("BrowserBinding"), FBridgeUIManager::BrowserBinding, true)
384 Если (LocalBrowserDock.IsValid())
386   Возвращает LocalBrowserDock.ToSharedRef()
389 Вызывает SAssignNew(LocalBrowserDock, SDockTab)
391 Возвращает LocalBrowserDock.ToSharedRef()
```

<a id="sym-103304"></a>

## FBridgeUIManagerImpl::CreateBridgeTab::__anonc34f453c0202

Plugins/Bridge/Source/Bridge/Private/UI/BridgeUIManager.cpp, строка 317 · function

```
FBridgeUIManagerImpl::CreateBridgeTab::__anonc34f453c0202(const TWeakPtr<IWebBrowserWindow>& NewBrowserWindow, const TWeakPtr<IWebBrowserPopupFeatures>& PopupFeatures)
```

Лямбда AST · строки 317–335

```
316 Захват лямбды — []
319 Объявляет — auto DialogMainWindow = SNew(SWindow) .Title(FText::FromString(TEXT("Chrome Debugging Tools"))) .ClientSize(FVector2D(700, 700)) .SupportsMaximize(true) .SupportsMinimize(true) [ SNew(SVerticalBox) + SVerticalBox::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ SNew(SWebBrowser, NewBrowserWindow.Pin()) ] ];
333 Вызывает FSlateApplication::Get().AddWindow(DialogMainWindow)
334 Возвращает true
```

<a id="sym-103305"></a>

## FBridgeUIManagerImpl::CreateBridgeTab::__anonc34f453c0302

Plugins/Bridge/Source/Bridge/Private/UI/BridgeUIManager.cpp, строка 341 · function

```
FBridgeUIManagerImpl::CreateBridgeTab::__anonc34f453c0302(const FKeyEvent&)
```

Лямбда AST · строки 341–341

```
341 Захват лямбды — []
341 Возвращает true
```

<a id="sym-103306"></a>

## FBridgeUIManagerImpl::CreateBridgeTab::__anonc34f453c0402

Plugins/Bridge/Source/Bridge/Private/UI/BridgeUIManager.cpp, строка 342 · function

```
FBridgeUIManagerImpl::CreateBridgeTab::__anonc34f453c0402(const FKeyEvent&)
```

Лямбда AST · строки 342–342

```
342 Захват лямбды — []
342 Возвращает true
```

<a id="sym-103307"></a>

## FBridgeUIManagerImpl::CreateBridgeTab::__anonc34f453c0502

Plugins/Bridge/Source/Bridge/Private/UI/BridgeUIManager.cpp, строка 346 · function

```
FBridgeUIManagerImpl::CreateBridgeTab::__anonc34f453c0502(TSharedRef<class SDockTab> InParentTab)
```

Лямбда AST · строки 346–357

```
345 Захват лямбды — []
348 Вызывает FBridgeUIManager::BrowserBinding->OnExitDelegate.ExecuteIfBound("Plugin Window Closed")
349 Записывает в FBridgeUIManager::BrowserBinding значение NULL
352 Записывает в FBridgeUIManager::Instance->LocalBrowserDock значение NULL
353 Если (FBridgeUIManager::Instance->WebBrowserWidget.IsValid())
355   Вызывает FBridgeUIManager::Instance->WebBrowserWidget.Reset()
```

<a id="sym-103308"></a>

## FBridgeUIManagerImpl::CreateBridgeTab::__anonc34f453c0602

Plugins/Bridge/Source/Bridge/Private/UI/BridgeUIManager.cpp, строка 365 · function

```
FBridgeUIManagerImpl::CreateBridgeTab::__anonc34f453c0602()
```

Лямбда AST · строки 365–367

```
364 Захват лямбды — [IndexUrl]
366 Вызывает FBridgeUIManager::Instance->WebBrowserWidget->Invalidate(EInvalidateWidgetReason::Layout)
```

<a id="sym-103309"></a>

## FBridgeUIManagerImpl::CreateBridgeTab::__anonc34f453c0702

Plugins/Bridge/Source/Bridge/Private/UI/BridgeUIManager.cpp, строка 371 · function

```
FBridgeUIManagerImpl::CreateBridgeTab::__anonc34f453c0702()
```

Лямбда AST · строки 371–373

```
370 Захват лямбды — [IndexUrl]
372 Вызывает FBridgeUIManager::Instance->WebBrowserWidget->Invalidate(EInvalidateWidgetReason::Layout)
```

<a id="sym-103310"></a>

## FBridgeUIManagerImpl::Initialize

Plugins/Bridge/Source/Bridge/Private/UI/BridgeUIManager.h, строка 22 · prototype

```
void FBridgeUIManagerImpl::Initialize()
```

[Разбор связанной реализации](symbols-0104.md#sym-103296)

<a id="sym-103311"></a>

## FBridgeUIManagerImpl::Shutdown

Plugins/Bridge/Source/Bridge/Private/UI/BridgeUIManager.h, строка 23 · prototype

```
void FBridgeUIManagerImpl::Shutdown()
```

Реализация для этой записи пока не установлена.

<a id="sym-103312"></a>

## FBridgeUIManagerImpl::HandleBrowserUrlChanged

Plugins/Bridge/Source/Bridge/Private/UI/BridgeUIManager.h, строка 24 · prototype

```
void FBridgeUIManagerImpl::HandleBrowserUrlChanged(const FText & Url)
```

Реализация для этой записи пока не установлена.

<a id="sym-103313"></a>

## FBridgeUIManagerImpl::SetupMenuItem

Plugins/Bridge/Source/Bridge/Private/UI/BridgeUIManager.h, строка 30 · prototype

```
void FBridgeUIManagerImpl::SetupMenuItem()
```

[Разбор связанной реализации](symbols-0104.md#sym-103297)

<a id="sym-103314"></a>

## FBridgeUIManagerImpl::CreateWindow

Plugins/Bridge/Source/Bridge/Private/UI/BridgeUIManager.h, строка 31 · prototype

```
void FBridgeUIManagerImpl::CreateWindow()
```

[Разбор связанной реализации](symbols-0104.md#sym-103301)

<a id="sym-103315"></a>

## FBridgeUIManagerImpl::CreateBridgeTab

Plugins/Bridge/Source/Bridge/Private/UI/BridgeUIManager.h, строка 32 · prototype

```
TSharedRef<SDockTab> FBridgeUIManagerImpl::CreateBridgeTab(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0104.md#sym-103303)

<a id="sym-103316"></a>

## FBridgeUIManagerImpl::FillToolbar

Plugins/Bridge/Source/Bridge/Private/UI/BridgeUIManager.h, строка 33 · prototype

```
void FBridgeUIManagerImpl::FillToolbar(FToolBarBuilder & ToolbarBuilder)
```

[Разбор связанной реализации](symbols-0104.md#sym-103300)

<a id="sym-103317"></a>

## FBridgeUIManagerImpl::AddPluginMenu

Plugins/Bridge/Source/Bridge/Private/UI/BridgeUIManager.h, строка 34 · prototype

```
void FBridgeUIManagerImpl::AddPluginMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0104.md#sym-103299)

<a id="sym-103318"></a>

## FBridgeUIManager::Initialize

Plugins/Bridge/Source/Bridge/Private/UI/BridgeUIManager.h, строка 44 · prototype

```
void FBridgeUIManager::Initialize()
```

[Разбор связанной реализации](symbols-0104.md#sym-103295)

<a id="sym-103319"></a>

## FBridgeUIManager::Shutdown

Plugins/Bridge/Source/Bridge/Private/UI/BridgeUIManager.h, строка 45 · prototype

```
void FBridgeUIManager::Shutdown()
```

[Разбор связанной реализации](symbols-0104.md#sym-103302)

<a id="sym-103320"></a>

## FAssetDragDropCustomOp::DRAG_DROP_OPERATOR_TYPE

Plugins/Bridge/Source/Bridge/Private/UI/BrowserBinding.cpp, строка 40 · prototype

```
FAssetDragDropCustomOp::DRAG_DROP_OPERATOR_TYPE(FAssetDragDropCustomOp,FAssetDragDropOp)
```

[Одноимённые определения макроса](macros.md#macro-470)

<a id="sym-103321"></a>

## FAssetDragDropCustomOp::OnDragged

Plugins/Bridge/Source/Bridge/Private/UI/BrowserBinding.cpp, строка 44 · prototype

```
void FAssetDragDropCustomOp::OnDragged(const class FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-0104.md#sym-103329)

<a id="sym-103322"></a>

## FAssetDragDropCustomOp::Construct

Plugins/Bridge/Source/Bridge/Private/UI/BrowserBinding.cpp, строка 45 · prototype

```
void FAssetDragDropCustomOp::Construct()
```

[Разбор связанной реализации](symbols-0104.md#sym-103330)

<a id="sym-103323"></a>

## FAssetDragDropCustomOp::OnDrop

Plugins/Bridge/Source/Bridge/Private/UI/BrowserBinding.cpp, строка 46 · prototype

```
void FAssetDragDropCustomOp::OnDrop(bool bDropWasHandled,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0104.md#sym-103331)

<a id="sym-103324"></a>

## FAssetDragDropCustomOp::SetCanDropHere

Plugins/Bridge/Source/Bridge/Private/UI/BrowserBinding.cpp, строка 49 · function

```
void FAssetDragDropCustomOp::SetCanDropHere(bool bCanDropHere)
```

AST · строки 49–52

```
51 Записывает в MouseCursor значение bCanDropHere ? EMouseCursor::TextEditBeam : EMouseCursor::SlashedCircle
```

<a id="sym-103325"></a>

## FAssetDragDropCustomOp::New

Plugins/Bridge/Source/Bridge/Private/UI/BrowserBinding.cpp, строка 55 · prototype

```
TSharedRef<FAssetDragDropCustomOp> FAssetDragDropCustomOp::New(TArray<FAssetData> AssetDataArray,UActorFactory * ActorFactory,TArray<FString> ImageUrls,TArray<FString> IDs)
```

[Разбор связанной реализации](symbols-0104.md#sym-103332)

<a id="sym-103326"></a>

## FAssetDragDropCustomOp::FAssetDragDropCustomOp

Plugins/Bridge/Source/Bridge/Private/UI/BrowserBinding.cpp, строка 58 · prototype

```
FAssetDragDropCustomOp::FAssetDragDropCustomOp()
```

[Разбор связанной реализации](symbols-0104.md#sym-103327)

<a id="sym-103327"></a>

## FAssetDragDropCustomOp::FAssetDragDropCustomOp

Plugins/Bridge/Source/Bridge/Private/UI/BrowserBinding.cpp, строка 61 · function

```
FAssetDragDropCustomOp::FAssetDragDropCustomOp()
```

AST · строки 61–62

```
62 Пустое тело функции.
```

<a id="sym-103328"></a>

## FAssetDragDropCustomOp::GetDefaultDecorator

Plugins/Bridge/Source/Bridge/Private/UI/BrowserBinding.cpp, строка 64 · function

```
TSharedPtr<SWidget> FAssetDragDropCustomOp::GetDefaultDecorator() const
```

AST · строки 64–107

```
66 Объявляет — TSharedPtr<SWebBrowser> PopupWebBrowser = SNew(SWebBrowser) .ShowControls(false);
69 Объявляет — FString ImageUrl = ImageUrls[0];
70 Объявляет — int32 Count = ImageUrls.Num();
86 Если (Count > 1)
88   Вызывает PopupWebBrowser->LoadString(FString::Printf(TEXT("<!DOCTYPE html><html lang=\"en\"> <head> <meta charset=\"UTF-8\"/> <meta name=\"viewport\" content=\"width=device-width, initial-scale=1.0\"/> <style>*{padding: 0px;}body{padding: 0px; margin: 0px;}#container{display: flex; position: relative; width: 100%%; height: 100%%; min-width: 120px; min-height: 120px; background: #202020; justify-content: center; align-items: center;}#full-image{max-width: 110px; max-height: 110px; display: block; font-size: 0;}#number-circle{position: absolute; border-radius: 50%%; width: 18px; height: 18px; padding: 4px; background: #fff; color: #666; text-align: center; font: 12px Arial, sans-serif; box-shadow: 1px 1px 1px #888888; opacity: 0.5;}</style> </head> <body> <div id=\"container\"> <img id=\"full-image\" src=\"%s\"/> <div id=\"number-circle\">+%d</div></div></body></html>"), *ImageUrl, Count-1), TEXT(""))
90 Иначе
92   Вызывает PopupWebBrowser->LoadString(FString::Printf(TEXT("<!DOCTYPE html><html lang=\"en\"> <head> <meta charset=\"UTF-8\"/> <meta name=\"viewport\" content=\"width=device-width, initial-scale=1.0\"/> <style>*{padding: 0px;}body{padding: 0px; margin: 0px;}#container{display: flex; position: relative; width: 100%%; height: 100%%; min-width: 120px; min-height: 120px; background: #202020; justify-content: center; align-items: center;}#full-image{max-width: 110px; max-height: 110px; display: block; font-size: 0;}#number-circle{position: absolute; border-radius: 50%%; width: 18px; height: 18px; padding: 4px; background: #fff; color: #666; text-align: center; font: 16px Arial, sans-serif; box-shadow: 1px 1px 1px #888888; opacity: 0.5;}</style> </head> <body> <div id=\"container\"> <img id=\"full-image\" src=\"%s\"/></div></body></html>"), *ImageUrl), TEXT(""))
95 Возвращает SNew(SBox) [ SNew(SBorder) [ SNew(SBox) .HeightOverride(120) .WidthOverride(120) [ PopupWebBrowser.ToSharedRef() ] ] ]
```

<a id="sym-103329"></a>

## FAssetDragDropCustomOp::OnDragged

Plugins/Bridge/Source/Bridge/Private/UI/BrowserBinding.cpp, строка 109 · function

```
void FAssetDragDropCustomOp::OnDragged(const class FDragDropEvent & DragDropEvent)
```

AST · строки 109–115

```
111 Если (CursorDecoratorWindow.IsValid())
113   Вызывает CursorDecoratorWindow->MoveWindowTo(DragDropEvent.GetScreenSpacePosition())
```

<a id="sym-103330"></a>

## FAssetDragDropCustomOp::Construct

Plugins/Bridge/Source/Bridge/Private/UI/BrowserBinding.cpp, строка 118 · function

```
void FAssetDragDropCustomOp::Construct()
```

AST · строки 118–123

```
120 Записывает в MouseCursor значение EMouseCursor::GrabHandClosed
122 Вызывает FDragDropOperation::Construct()
```

<a id="sym-103331"></a>

## FAssetDragDropCustomOp::OnDrop

Plugins/Bridge/Source/Bridge/Private/UI/BrowserBinding.cpp, строка 125 · function

```
void FAssetDragDropCustomOp::OnDrop(bool bDropWasHandled,const FPointerEvent & MouseEvent)
```

AST · строки 125–140

```
130 Записывает в FBridgeUIManager::BrowserBinding->bIsDragging значение false
132 Если (!bDropWasHandled)
134   Если (FBridgeUIManager::BrowserBinding->bWasSwitchDragOperation)
134     Завершает вызов без значения
137   Вызывает FBridgeUIManager::BrowserBinding->OnDropDiscardedDelegate.ExecuteIfBound(TEXT("dropped-discarded"))
138   Завершает вызов без значения
```

<a id="sym-103332"></a>

## FAssetDragDropCustomOp::New

Plugins/Bridge/Source/Bridge/Private/UI/BrowserBinding.cpp, строка 142 · function

```
TSharedRef<FAssetDragDropCustomOp> FAssetDragDropCustomOp::New(TArray<FAssetData> AssetDataArray,UActorFactory * ActorFactory,TArray<FString> ImageUrls,TArray<FString> IDs)
```

AST · строки 142–152

```
145 Объявляет — TSharedRef<FAssetDragDropCustomOp> Operation = MakeShareable(new FAssetDragDropCustomOp);
146 Вызывает Operation->Init(AssetDataArray, TArray<FString>(), ActorFactory)
147 Записывает в Operation->ImageUrls значение ImageUrls
148 Записывает в Operation->IDs значение IDs
149 Вызывает Operation->Construct()
151 Возвращает Operation
```

<a id="sym-103333"></a>

## FBrowserBindingBulkImportHandler::DoBulkImport

Plugins/Bridge/Source/Bridge/Private/UI/BrowserBinding.cpp, строка 162 · function

```
void FBrowserBindingBulkImportHandler::DoBulkImport(const TArray<FString> & MetaHumanIds)
```

Передаёт управление FBridgeUIManager::BrowserBinding->OnBulkExportMetahumansDelegate.ExecuteIfBound с аргументами MetaHumanIds. Сам вызов записан как отдельная инструкция.

AST · строки 162–165

```
164 Вызывает FBridgeUIManager::BrowserBinding->OnBulkExportMetahumansDelegate.ExecuteIfBound(MetaHumanIds)
```

<a id="sym-103334"></a>

## FBrowserBindingBulkImportHandler::Get

Plugins/Bridge/Source/Bridge/Private/UI/BrowserBinding.cpp, строка 167 · function

```
FBrowserBindingBulkImportHandler * FBrowserBindingBulkImportHandler::Get()
```

AST · строки 167–171

```
169 Объявляет — static FBrowserBindingBulkImportHandler TheInstance;
170 Возвращает &TheInstance
```

<a id="sym-103335"></a>

## UBrowserBinding::UBrowserBinding

Plugins/Bridge/Source/Bridge/Private/UI/BrowserBinding.cpp, строка 176 · function

```
UBrowserBinding::UBrowserBinding(const FObjectInitializer & ObjectInitializer)
```

AST · строки 176–180

```
177 Инициализирует — : Super(ObjectInitializer)
179 Вызывает UE::MetaHuman::FMetaHumanProjectUtilities::SetBulkImportHandler(FBrowserBindingBulkImportHandler::Get())
```

<a id="sym-103336"></a>

## UBrowserBinding::DialogSuccessCallback

Plugins/Bridge/Source/Bridge/Private/UI/BrowserBinding.cpp, строка 182 · function

```
void UBrowserBinding::DialogSuccessCallback(FWebJSFunction DialogJSCallback)
```

Передаёт управление DialogSuccessDelegate.BindLambda с аргументами DialogJSCallback. Сам вызов записан как отдельная инструкция.

AST · строки 182–185

```
184 Вызывает DialogSuccessDelegate.BindLambda(DialogJSCallback)
```

<a id="sym-103337"></a>

## UBrowserBinding::DialogFailCallback

Plugins/Bridge/Source/Bridge/Private/UI/BrowserBinding.cpp, строка 187 · function

```
void UBrowserBinding::DialogFailCallback(FWebJSFunction DialogJSCallback)
```

Передаёт управление DialogFailDelegate.BindLambda с аргументами DialogJSCallback. Сам вызов записан как отдельная инструкция.

AST · строки 187–190

```
189 Вызывает DialogFailDelegate.BindLambda(DialogJSCallback)
```

<a id="sym-103338"></a>

## UBrowserBinding::OnDroppedCallback

Plugins/Bridge/Source/Bridge/Private/UI/BrowserBinding.cpp, строка 192 · function

```
void UBrowserBinding::OnDroppedCallback(FWebJSFunction OnDroppedJSCallback)
```

Передаёт управление OnDroppedDelegate.BindLambda с аргументами OnDroppedJSCallback. Сам вызов записан как отдельная инструкция.

AST · строки 192–195

```
194 Вызывает OnDroppedDelegate.BindLambda(OnDroppedJSCallback)
```

<a id="sym-103339"></a>

## UBrowserBinding::OnDropDiscardedCallback

Plugins/Bridge/Source/Bridge/Private/UI/BrowserBinding.cpp, строка 197 · function

```
void UBrowserBinding::OnDropDiscardedCallback(FWebJSFunction OnDropDiscardedJSCallback)
```

Передаёт управление OnDropDiscardedDelegate.BindLambda с аргументами OnDropDiscardedJSCallback. Сам вызов записан как отдельная инструкция.

AST · строки 197–200

```
199 Вызывает OnDropDiscardedDelegate.BindLambda(OnDropDiscardedJSCallback)
```

<a id="sym-103340"></a>

## UBrowserBinding::OnExitCallback

Plugins/Bridge/Source/Bridge/Private/UI/BrowserBinding.cpp, строка 202 · function

```
void UBrowserBinding::OnExitCallback(FWebJSFunction OnExitJSCallback)
```

Передаёт управление OnExitDelegate.BindLambda с аргументами OnExitJSCallback. Сам вызов записан как отдельная инструкция.

AST · строки 202–205

```
204 Вызывает OnExitDelegate.BindLambda(OnExitJSCallback)
```

<a id="sym-103341"></a>

## UBrowserBinding::OnBulkExportMetahumansCallback

Plugins/Bridge/Source/Bridge/Private/UI/BrowserBinding.cpp, строка 207 · function

```
void UBrowserBinding::OnBulkExportMetahumansCallback(FWebJSFunction OnBulkExportMetahumansJSCallback)
```

Передаёт управление OnBulkExportMetahumansDelegate.BindLambda с аргументами OnBulkExportMetahumansJSCallback. Сам вызов записан как отдельная инструкция.

AST · строки 207–210

```
209 Вызывает OnBulkExportMetahumansDelegate.BindLambda(OnBulkExportMetahumansJSCallback)
```

<a id="sym-103342"></a>

## UBrowserBinding::ShowDialog

Plugins/Bridge/Source/Bridge/Private/UI/BrowserBinding.cpp, строка 212 · function

```
void UBrowserBinding::ShowDialog(FString Type,FString Url)
```

AST · строки 212–238

```
214 Объявляет — TSharedPtr<SWebBrowser> MyWebBrowser;
215 Объявляет — TSharedRef<SWebBrowser> MyWebBrowserRef = SAssignNew(MyWebBrowser, SWebBrowser) .InitialURL(Url) .ShowControls(false);
219 Вызывает MyWebBrowser->BindUObject(TEXT("BrowserBinding"), FBridgeUIManager::BrowserBinding, true)
222 Записывает в DialogMainWindow значение SNew(SWindow) .Title(FText::FromString(Type)) .ClientSize(FVector2D(450, 700)) .SupportsMaximize(false) .SupportsMinimize(false) [ SNew(SVerticalBox) + SVerticalBox::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ MyWebBrowserRef ] ]
237 Вызывает FSlateApplication::Get().AddWindow(DialogMainWindow.ToSharedRef())
```

<a id="sym-103343"></a>

## UBrowserBinding::ShowLoginDialog

Plugins/Bridge/Source/Bridge/Private/UI/BrowserBinding.cpp, строка 240 · function

```
void UBrowserBinding::ShowLoginDialog(FString LoginUrl,FString ResponseCodeUrl)
```

AST с фрагментами · строки 240–300

```
245 Вызывает AsyncTask(ENamedThreads::Type::GameThread, [this, LoginUrl, ResponseCodeUrl]() { TSharedRef<SWebBrowser> MyWebBrowserRef = SAssignNew(FBridgeUIManager::BrowserBinding->DialogMainBrowser, SWebBrowser) .InitialURL(LoginUrl) .ShowControls(false) .OnBeforePopup_Lambda([](FString NextUrl, FString Target) { FBridgeUIManager::BrowserBinding->DialogMainBrowser->LoadURL(NextUrl); return true; }) .OnUrlChanged_Lambda([ResponseCodeUrl](const FText& Url) { FString RedirectedUrl = Url.ToString(); if (RedirectedUrl.StartsWith(ResponseCodeUrl)) { // we are constructing this on the game thread, but this lambda is not necessairly // running there and we need this to run on the GameThread because it interacts with // Slate. AsyncTask(ENamedThreads::Type::GameThread, [RedirectedUrl, ResponseCodeUrl] () { FBridgeUIManager::BrowserBinding->DialogMainWindow->RequestDestroyWindow(); FString LoginCode = RedirectedUrl.Replace(*ResponseCodeUrl, TEXT("")); FBridgeUIManager::BrowserBinding->DialogSuccessDelegate.ExecuteIfBound("Login", LoginCode); FBridgeUIManager::BrowserBinding->DialogMainBrowser.Reset(); }); } } ); //Initialize a dialog DialogMainWindow = SNew(SWindow) .Title(FText::FromString(TEXT("Login"))) .ClientSize(FVector2D(450, 700)) .SupportsMaximize(false) #if PLATFORM_MAC && ALPHA_BLENDED_WINDOWS // this is needed to allow Slate-rendered Metal views to show up on XCode's view debugger // and for multi-view rendering to function properly .SupportsTransparency(EWindowTransparency::PerPixel) #endif .SupportsMinimize(false) [ SNew(SVerticalBox) + SVerticalBox::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ MyWebBrowserRef ] ]; FSlateApplication::Get().AddWindow(DialogMainWindow.ToSharedRef()); })
```

<a id="sym-103344"></a>

## UBrowserBinding::ShowLoginDialog::__anon56784f550102

Plugins/Bridge/Source/Bridge/Private/UI/BrowserBinding.cpp, строка 246 · function

```
UBrowserBinding::ShowLoginDialog::__anon56784f550102()
```

Лямбда AST с фрагментами · строки 246–299

```
245 Захват лямбды — [this, LoginUrl, ResponseCodeUrl]
247 Объявляет — TSharedRef<SWebBrowser> MyWebBrowserRef = SAssignNew(FBridgeUIManager::BrowserBinding->DialogMainBrowser, SWebBrowser) .InitialURL(LoginUrl) .ShowControls(false) .OnBeforePopup_Lambda([](FString NextUrl, FString Target) { FBridgeUIManager::BrowserBinding->DialogMainBrowser->LoadURL(NextUrl); return true; }) .OnUrlChanged_Lambda([ResponseCodeUrl](const FText& Url) { FString RedirectedUrl = Url.ToString(); if (RedirectedUrl.StartsWith(ResponseCodeUrl)) { // we are constructing this on the game thread, but this lambda is not necessairly // running there and we need this to run on the GameThread because it interacts with // Slate. AsyncTask(ENamedThreads::Type::GameThread, [RedirectedUrl, ResponseCodeUrl] () { FBridgeUIManager::BrowserBinding->DialogMainWindow->RequestDestroyWindow(); FString LoginCode = RedirectedUrl.Replace(*ResponseCodeUrl, TEXT("")); FBridgeUIManager::BrowserBinding->DialogSuccessDelegate.ExecuteIfBound("Login", LoginCode); FBridgeUIManager::BrowserBinding->DialogMainBrowser.Reset(); }); } } );
278 Записывает в DialogMainWindow значение SNew(SWindow) .Title(FText::FromString(TEXT("Login"))) .ClientSize(FVector2D(450, 700)) .SupportsMaximize(false)
282 Ветка препроцессора — #if PLATFORM_MAC && ALPHA_BLENDED_WINDOWS
285   Фрагмент с неоднозначным синтаксисом — .
285   Операция — SupportsTransparency(EWindowTransparency::PerPixel) #endif .SupportsMinimize(false) [ SNew(SVerticalBox) + SVerticalBox::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ MyWebBrowserRef ] ]
298   Вызывает FSlateApplication::Get().AddWindow(DialogMainWindow.ToSharedRef())
```

<a id="sym-103345"></a>

## UBrowserBinding::ShowLoginDialog::__anon56784f550102::__anon56784f550202

Plugins/Bridge/Source/Bridge/Private/UI/BrowserBinding.cpp, строка 251 · function

```
UBrowserBinding::ShowLoginDialog::__anon56784f550102::__anon56784f550202(FString NextUrl, FString Target)
```

Лямбда AST · строки 251–254

```
250 Захват лямбды — []
252 Вызывает FBridgeUIManager::BrowserBinding->DialogMainBrowser->LoadURL(NextUrl)
253 Возвращает true
```

<a id="sym-103346"></a>

## UBrowserBinding::ShowLoginDialog::__anon56784f550102::__anon56784f550302

Plugins/Bridge/Source/Bridge/Private/UI/BrowserBinding.cpp, строка 256 · function

```
UBrowserBinding::ShowLoginDialog::__anon56784f550102::__anon56784f550302(const FText& Url)
```

Лямбда AST · строки 256–274

```
255 Захват лямбды — [ResponseCodeUrl]
257 Объявляет — FString RedirectedUrl = Url.ToString();
258 Если (RedirectedUrl.StartsWith(ResponseCodeUrl))
263   Вызывает AsyncTask(ENamedThreads::Type::GameThread, [RedirectedUrl, ResponseCodeUrl] () { FBridgeUIManager::BrowserBinding->DialogMainWindow->RequestDestroyWindow(); FString LoginCode = RedirectedUrl.Replace(*ResponseCodeUrl, TEXT("")); FBridgeUIManager::BrowserBinding->DialogSuccessDelegate.ExecuteIfBound("Login", LoginCode); FBridgeUIManager::BrowserBinding->DialogMainBrowser.Reset(); })
```

<a id="sym-103347"></a>

## UBrowserBinding::ShowLoginDialog::__anon56784f550102::__anon56784f550302::__anon56784f550402

Plugins/Bridge/Source/Bridge/Private/UI/BrowserBinding.cpp, строка 264 · function

```
UBrowserBinding::ShowLoginDialog::__anon56784f550102::__anon56784f550302::__anon56784f550402()
```

Лямбда AST · строки 264–272

```
263 Захват лямбды — [RedirectedUrl, ResponseCodeUrl]
265 Вызывает FBridgeUIManager::BrowserBinding->DialogMainWindow->RequestDestroyWindow()
267 Объявляет — FString LoginCode = RedirectedUrl.Replace(*ResponseCodeUrl, TEXT(""));
269 Вызывает FBridgeUIManager::BrowserBinding->DialogSuccessDelegate.ExecuteIfBound("Login", LoginCode)
271 Вызывает FBridgeUIManager::BrowserBinding->DialogMainBrowser.Reset()
```

<a id="sym-103348"></a>

## UBrowserBinding::GetProjectPath

Plugins/Bridge/Source/Bridge/Private/UI/BrowserBinding.cpp, строка 302 · function

```
FString UBrowserBinding::GetProjectPath()
```

Возвращает результат FPaths::GetProjectFilePath без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 302–305

```
304 Возвращает FPaths::GetProjectFilePath()
```

<a id="sym-103349"></a>

## UBrowserBinding::SendSuccess

Plugins/Bridge/Source/Bridge/Private/UI/BrowserBinding.cpp, строка 307 · function

```
void UBrowserBinding::SendSuccess(FString Value)
```

AST · строки 307–311

```
309 Вызывает FBridgeUIManager::BrowserBinding->DialogSuccessDelegate.ExecuteIfBound("Success", Value)
310 Вызывает DialogMainWindow->RequestDestroyWindow()
```

<a id="sym-103350"></a>

## UBrowserBinding::SaveAuthToken

Plugins/Bridge/Source/Bridge/Private/UI/BrowserBinding.cpp, строка 313 · function

```
void UBrowserBinding::SaveAuthToken(FString Value)
```

AST · строки 313–318

```
315 Объявляет — FString PluginPath = FPaths::Combine(FPaths::EnginePluginsDir(), TEXT("Bridge"));
316 Объявляет — FString TokenPath = FPaths::ConvertRelativePathToFull(FPaths::Combine(PluginPath, TEXT("ThirdParty"), TEXT("megascans"), TEXT("token")));
317 Вызывает FFileHelper::SaveStringToFile(Value, *TokenPath)
```

<a id="sym-103351"></a>

## UBrowserBinding::GetAuthToken

Plugins/Bridge/Source/Bridge/Private/UI/BrowserBinding.cpp, строка 320 · function

```
FString UBrowserBinding::GetAuthToken()
```

AST · строки 320–328

```
322 Объявляет — FString PluginPath = FPaths::Combine(FPaths::EnginePluginsDir(), TEXT("Bridge"));
323 Объявляет — FString TokenPath = FPaths::ConvertRelativePathToFull(FPaths::Combine(PluginPath, TEXT("ThirdParty"), TEXT("megascans"), TEXT("token")));
324 Объявляет — FString Cookie;
325 Вызывает FFileHelper::LoadFileToString(Cookie, *TokenPath)
327 Возвращает Cookie
```

<a id="sym-103352"></a>

## UBrowserBinding::SendFailure

Plugins/Bridge/Source/Bridge/Private/UI/BrowserBinding.cpp, строка 330 · function

```
void UBrowserBinding::SendFailure(FString Message)
```

AST · строки 330–334

```
332 Вызывает FBridgeUIManager::BrowserBinding->DialogSuccessDelegate.ExecuteIfBound("Failure", Message)
333 Вызывает DialogMainWindow->RequestDestroyWindow()
```

<a id="sym-103353"></a>

## UBrowserBinding::OpenExternalUrl

Plugins/Bridge/Source/Bridge/Private/UI/BrowserBinding.cpp, строка 336 · function

```
void UBrowserBinding::OpenExternalUrl(FString Url)
```

Передаёт управление FPlatformProcess::LaunchURL с аргументами *Url, nullptr, nullptr. Сам вызов записан как отдельная инструкция.

AST · строки 336–339

```
338 Вызывает FPlatformProcess::LaunchURL(*Url, nullptr, nullptr)
```

<a id="sym-103354"></a>

## UBrowserBinding::SwitchDragDropOp

Plugins/Bridge/Source/Bridge/Private/UI/BrowserBinding.cpp, строка 341 · function

```
void UBrowserBinding::SwitchDragDropOp(TArray<FString> URLs,TSharedRef<FAssetDragDropOp> DragDropOperation)
```

AST · строки 341–378

```
343 Записывает в FBridgeUIManager::BrowserBinding->bWasSwitchDragOperation значение true
344 Вызывает FSlateApplication::Get().CancelDragDrop()
345 Записывает в FBridgeUIManager::BrowserBinding->bWasSwitchDragOperation значение false
346 Записывает в FBridgeUIManager::BrowserBinding->bIsDragging значение true
348 Объявляет — const FVector2D CurrentCursorPosition = FSlateApplication::Get().GetCursorPos();
349 Объявляет — const FVector2D LastCursorPosition = FSlateApplication::Get().GetLastCursorPos();
351 Объявляет — TSet<FKey> PressedMouseButtons;
352 Вызывает PressedMouseButtons.Add(EKeys::LeftMouseButton)
354 Объявляет — FModifierKeysState ModifierKeyState;
357 Объявляет — const int32 UserIndexForMouse = FSlateApplication::Get().GetUserIndexForMouse();
358 Объявляет — const uint32 CursorPointerIndex = FSlateApplicationBase::CursorPointerIndex;
360 Объявляет — FPointerEvent FakePointerEvent( UserIndexForMouse, CursorPointerIndex, CurrentCursorPosition, LastCursorPosition, PressedMouseButtons, EKeys::Invalid, 0, ModifierKeyState);
370 Если (TSharedPtr<SWindow> TopLevelWindow = FSlateApplication::Get().GetActiveTopLevelWindow(); TopLevelWindow.IsValid())
374   Объявляет — FDragDropEvent DragDropEvent(FakePointerEvent, DragDropOperation);
376   Вызывает FSlateApplication::Get().ProcessDragEnterEvent(TopLevelWindow.ToSharedRef(), DragDropEvent)
```

<a id="sym-103355"></a>

## UBrowserBinding::OnNewActorsDropped

Plugins/Bridge/Source/Bridge/Private/UI/BrowserBinding.cpp, строка 380 · function

```
void UBrowserBinding::OnNewActorsDropped(const TArray<UObject * > & DroppedObjects,const TArray<AActor * > & DroppedActors)
```

AST · строки 380–458

```
382 Если (bIsDragging)
385   Объявляет — TArray<UObject*> Filtered3dObjects;
386   Объявляет — TArray<AActor*> Filtered3dActors;
387   Объявляет — TArray<FString> Filtered3dIDs;
389   Цикл — for (int32 i = 0; i < DroppedObjects.Num(); i++)
391     Если (DroppedObjects[i]->IsA(UStaticMesh::StaticClass()) || DroppedObjects[i]->IsA(UMaterialInstanceConstant::StaticClass()))
393       Вызывает Filtered3dObjects.Add(DroppedObjects[i])
398   Цикл — for (int32 i = 0; i < DroppedActors.Num(); i++)
400     Если (DroppedActors[i]->IsA(AStaticMeshActor::StaticClass()) || DroppedActors[i]->IsA(ADecalActor::StaticClass()))
402       Вызывает Filtered3dActors.Add(DroppedActors[i])
406   Цикл — for (int32 i = 0; i < DragDropTypes.Num(); i++)
408     Объявляет — FString Type = DragDropTypes[i];
409     Объявляет — FString ID = DragDropIDs[i];
410     Если (Type == "surface" || Type == "imperfection")
410       Переходит к следующей итерации — continue;
411     Вызывает Filtered3dIDs.Add(ID)
414   Если (Filtered3dActors.Num() != Filtered3dObjects.Num())
416     Завершает вызов без значения
420   Цикл — for (int32 i = 0; i < Filtered3dIDs.Num(); i++)
422     Объявляет — FString ID = Filtered3dIDs[i];
423     Цикл — for (int32 j = 0; j < Filtered3dObjects.Num(); j++)
425       Объявляет — UObject* Object = Filtered3dObjects[j];
426       Объявляет — AActor* Actor = Filtered3dActors[j];
427       Если (Object != nullptr && Object->GetName().Find(ID) != -1)
429         Вызывает AssetToSphereMap.Add(ID, Actor)
430         Записывает в Filtered3dIDs[i] значение "-1"
431         Записывает в Filtered3dObjects[j] значение nullptr
432         Записывает в Filtered3dActors[j] значение nullptr
437   Записывает в Filtered3dIDs значение Filtered3dIDs.FilterByPredicate([](FString ID) { return ID != "-1"; })
438   Записывает в Filtered3dObjects значение Filtered3dObjects.FilterByPredicate([](UObject* Object) { return Object != nullptr; })
439   Записывает в Filtered3dActors значение Filtered3dActors.FilterByPredicate([](AActor* Actor) { return Actor != nullptr; })
441   Если (Filtered3dIDs.Num() != Filtered3dObjects.Num() || Filtered3dObjects.Num() != Filtered3dActors.Num())
443     Завершает вызов без значения
446   Цикл — for (int32 i = 0; i < Filtered3dObjects.Num(); i++)
448     Объявляет — UObject* Object = Filtered3dObjects[i];
449     Объявляет — AActor* Actor = Filtered3dActors[i];
450     Объявляет — FString ID = Filtered3dIDs[i];
452     Если (Object->GetName().Find("Sphere") != -1)
454       Вызывает AssetToSphereMap.Add(ID, Actor)
```

<a id="sym-103356"></a>

## UBrowserBinding::OnNewActorsDropped::__anon56784f550502

Plugins/Bridge/Source/Bridge/Private/UI/BrowserBinding.cpp, строка 437 · function

```
UBrowserBinding::OnNewActorsDropped::__anon56784f550502(FString ID)
```

Лямбда AST · строки 437–437

```
437 Захват лямбды — []
437 Возвращает ID != "-1"
```

<a id="sym-103357"></a>

## UBrowserBinding::OnNewActorsDropped::__anon56784f550602

Plugins/Bridge/Source/Bridge/Private/UI/BrowserBinding.cpp, строка 438 · function

```
UBrowserBinding::OnNewActorsDropped::__anon56784f550602(UObject* Object)
```

Лямбда AST · строки 438–438

```
438 Захват лямбды — []
438 Возвращает Object != nullptr
```

<a id="sym-103358"></a>

## UBrowserBinding::OnNewActorsDropped::__anon56784f550702

Plugins/Bridge/Source/Bridge/Private/UI/BrowserBinding.cpp, строка 439 · function

```
UBrowserBinding::OnNewActorsDropped::__anon56784f550702(AActor* Actor)
```

Лямбда AST · строки 439–439

```
439 Захват лямбды — []
439 Возвращает Actor != nullptr
```

<a id="sym-103359"></a>

## UBrowserBinding::OnApplyObjectToActor

Plugins/Bridge/Source/Bridge/Private/UI/BrowserBinding.cpp, строка 460 · function

```
void UBrowserBinding::OnApplyObjectToActor(UObject * DroppedObj,AActor * TargetActor)
```

AST · строки 460–480

```
462 Если (!bIsDragging)
464   Завершает вызов без значения
467 Цикл — for (int32 i = 0; i < DragDropTypes.Num(); i++)
469   Объявляет — FString Type = DragDropTypes[i];
470   Если (Type == "surface" || Type == "imperfection")
472     Если (FBridgeDragDropHelper::Instance->SurfaceToActorMap.Contains(DragDropIDs[i]))
474       Вызывает FBridgeDragDropHelper::Instance->SurfaceToActorMap.Remove(DragDropIDs[i])
477     Вызывает FBridgeDragDropHelper::Instance->SurfaceToActorMap.Add(DragDropIDs[i], TargetActor)
```

<a id="sym-103360"></a>

## PopuplateInAssetData

Plugins/Bridge/Source/Bridge/Private/UI/BrowserBinding.cpp, строка 483 · function

```
void PopuplateInAssetData()
```

AST · строки 483–506

```
485 Объявляет — TArray<FString> Types = FBridgeUIManager::BrowserBinding->DragDropTypes;
487 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::GetModuleChecked<FAssetRegistryModule>("AssetRegistry");
488 Объявляет — IAssetRegistry& AssetRegistry = AssetRegistryModule.Get();
490 Объявляет — FString SurfaceInstancePath = TEXT("/Game/MSPresets/M_MS_Surface_Material/M_MS_Surface_Material.M_MS_Surface_Material");
491 Объявляет — FAssetData SurfaceInstanceData = AssetRegistry.GetAssetByObjectPath(FSoftObjectPath(SurfaceInstancePath));
493 Цикл — for (int32 i = 0; i < Types.Num(); i++)
495   Если (Types[i] == "surface" || Types[i] == "imperfection")
497     Вызывает FBridgeUIManager::BrowserBinding->InAssetData.Add(SurfaceInstanceData)
499   Иначе
502     Объявляет — FAssetData SphereData = FAssetData(LoadObject<UStaticMesh>(nullptr, *UActorFactoryBasicShape::BasicSphere.ToString()));
503     Вызывает FBridgeUIManager::BrowserBinding->InAssetData.Add(SphereData)
```

<a id="sym-103361"></a>

## HandleDecalHighInstance

Plugins/Bridge/Source/Bridge/Private/UI/BrowserBinding.cpp, строка 508 · function

```
void HandleDecalHighInstance(FString AssetId,FAssetData AssetData)
```

AST · строки 508–528

```
510 Объявляет — ADecalActor* Stage1Actor = Cast<ADecalActor>(FBridgeUIManager::BrowserBinding->AssetToSphereMap[AssetId]);
511 Если (!Stage1Actor)
511   Завершает вызов без значения
513 Объявляет — UWorld* CurrentWorld = GEngine->GetWorldContexts()[0].World();
514 Объявляет — FTransform InitialTransform(Stage1Actor->GetActorLocation());
515 Вызывает CurrentWorld->DestroyActor(Stage1Actor)
516 Объявляет — FViewport* ActiveViewport = GEditor->GetActiveViewport();
517 Объявляет — FEditorViewportClient* EditorViewClient = (FEditorViewportClient*)ActiveViewport->GetClient();
518 Объявляет — ADecalActor* ADActor = Cast<ADecalActor>(CurrentWorld->SpawnActor(ADecalActor::StaticClass(), &InitialTransform));
519 Объявляет — UMaterialInterface* MaterialInstance = Cast<UMaterialInterface>(AssetData.GetAsset());
520 Вызывает ADActor->SetDecalMaterial(MaterialInstance)
521 Вызывает ADActor->SetActorLabel(AssetData.AssetName.ToString())
522 Вызывает GEditor->EditorUpdateComponents()
523 Вызывает CurrentWorld->UpdateWorldComponents(true, false)
524 Вызывает ADActor->RerunConstructionScripts()
525 Вызывает GEditor->SelectActor(ADActor, true, false)
527 Вызывает FBridgeUIManager::BrowserBinding->AssetToSphereMap.Remove(AssetId)
```

<a id="sym-103362"></a>

## IsAssetFoundInDragOperation

Plugins/Bridge/Source/Bridge/Private/UI/BrowserBinding.cpp, строка 530 · function

```
bool IsAssetFoundInDragOperation(FString AssetId,TArray<FString> IDs)
```

AST · строки 530–541

```
532 Объявляет — TArray<FString> AssetsInOperation = FBridgeUIManager::BrowserBinding->DragOperationToAssetsMap[IDs[0]];
533 Цикл — for (int32 i = 0; i < AssetsInOperation.Num(); i++)
535   Если (AssetsInOperation[i] == AssetId)
535     Возвращает true
538 Вызывает UE_LOGF(LogTemp, Error, "AssetId not found in Drag operation: %ls", *AssetId)
540 Возвращает false
```

<a id="sym-103363"></a>

## FilterOutAssetInCurrentDragOperation

Plugins/Bridge/Source/Bridge/Private/UI/BrowserBinding.cpp, строка 543 · function

```
void FilterOutAssetInCurrentDragOperation(FString AssetId,TArray<FString> IDs,FString AssetType)
```

AST · строки 543–561

```
546 Если (AssetType == "decal-stage-1")
546   Завершает вызов без значения
548 Объявляет — TArray<FString> AssetsInOperation = FBridgeUIManager::BrowserBinding->DragOperationToAssetsMap[IDs[0]];
550 Объявляет — TArray<FString> RemainingAssetsInOperation;
552 Цикл — for (int32 i = 0; i < AssetsInOperation.Num(); i++)
554   Если (AssetsInOperation[i] != AssetId)
556     Вызывает RemainingAssetsInOperation.Add(AssetsInOperation[i])
560 Записывает в FBridgeUIManager::BrowserBinding->DragOperationToAssetsMap[IDs[0]] значение RemainingAssetsInOperation
```

<a id="sym-103364"></a>

## RemoveSphereForAsset

Plugins/Bridge/Source/Bridge/Private/UI/BrowserBinding.cpp, строка 563 · function

```
void RemoveSphereForAsset()
```

AST · строки 563–573

```
565 Цикл — for (int32 i = 0; i < FBridgeUIManager::BrowserBinding->InAssetData.Num(); i++)
567   Если (FBridgeUIManager::BrowserBinding->InAssetData[i].GetObjectPathString().Contains("Sphere"))
569     Вызывает FBridgeUIManager::BrowserBinding->InAssetData.RemoveAt(i)
570     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-103365"></a>

## UBrowserBinding::DragStarted

Plugins/Bridge/Source/Bridge/Private/UI/BrowserBinding.cpp, строка 575 · function

```
void UBrowserBinding::DragStarted(TArray<FString> ImageUrls,TArray<FString> IDs,TArray<FString> Types)
```

AST · строки 575–728

```
577 Записывает в FBridgeUIManager::BrowserBinding->bWasSwitchDragOperation значение false
578 Записывает в FBridgeUIManager::BrowserBinding->bIsDragging значение true
579 Записывает в FBridgeUIManager::BrowserBinding->DragDropIDs значение IDs
580 Записывает в FBridgeUIManager::BrowserBinding->DragDropTypes значение Types
582 Если (!bIsDropEventBound)
584   Вызывает FEditorDelegates::OnNewActorsDropped.AddUObject(FBridgeUIManager::BrowserBinding, &UBrowserBinding::OnNewActorsDropped)
585   Вызывает FEditorDelegates::OnApplyObjectToActor.AddUObject(FBridgeUIManager::BrowserBinding, &UBrowserBinding::OnApplyObjectToActor)
587   Записывает в FBridgeUIManager::BrowserBinding->bIsDropEventBound значение true
590 Если (FBridgeUIManager::BrowserBinding->DragOperationToAssetsMap.Contains(IDs[0]))
592   Вызывает FBridgeUIManager::BrowserBinding->DragOperationToAssetsMap.Remove(IDs[0])
595 Вызывает FBridgeUIManager::BrowserBinding->DragOperationToAssetsMap.Add(IDs[0], IDs)
596 Вызывает FBridgeUIManager::BrowserBinding->InAssetData.Empty()
598 Вызывает PopuplateInAssetData()
599 Объявляет — UActorFactory* ActorFactory = GEditor->FindActorFactoryByClass(UActorFactoryStaticMesh::StaticClass());
601 Вызывает AsyncTask(ENamedThreads::Type::GameThread, [this, ImageUrls, IDs, ActorFactory] () { TSharedRef<FAssetDragDropOp> DragDropOperation = FAssetDragDropCustomOp::New(FBridgeUIManager::BrowserBinding->InAssetData, ActorFactory, ImageUrls, IDs); SwitchDragDropOp(ImageUrls, DragDropOperation); // FBridgeUIManager::BrowserBinding->OnDroppedDelegate.ExecuteIfBound(TEXT("dropped")); FBridgeDragDropHelper::Instance->SetOnAddProgressiveStageData(FOnAddProgressiveStageDataCallbackInternal::CreateLambda( [this, ImageUrls, IDs](FAssetData AssetData, FString AssetId, FString AssetType, AStaticMeshActor* SpawnedActor) { // UE_LOGF(LogTemp, Error, "Processing AssetId: %ls", *AssetId); if (AssetType == "decal-stage-4" && !FBridgeUIManager::BrowserBinding->bIsDragging) { HandleDecalHighInstance(AssetId, AssetData); return; } if (!IsAssetFoundInDragOperation(AssetId, IDs)) return; FilterOutAssetInCurrentDragOperation(AssetId, IDs, AssetType); // Remove the Sphere for this asset RemoveSphereForAsset(); UWorld* CurrentWorld = GEngine->GetWorldContexts()[0].World(); if (FBridgeUIManager::BrowserBinding->bIsDragging) { // We continue the d&d operation if (SpawnedActor == nullptr) { if (AssetType == "decal-stage-4") { // Loop over InAssetData for (int32 i = 0; i < FBridgeUIManager::BrowserBinding->InAssetData.Num(); i++) { if (FBridgeUIManager::BrowserBinding->InAssetData[i].GetObjectPathString().Contains(AssetId)) { FBridgeUIManager::BrowserBinding->InAssetData.RemoveAt(i); break; } } } UActorFactory* ActorFactory = GEditor->FindActorFactoryByClass(UActorFactoryStaticMesh::StaticClass()); FBridgeUIManager::BrowserBinding->InAssetData.Add(AssetData); TSharedRef<FAssetDragDropOp> DragDropOperation = FAssetDragDropCustomOp::New(FBridgeUIManager::BrowserBinding->InAssetData, ActorFactory, ImageUrls, IDs); SwitchDragDropOp(ImageUrls, DragDropOperation); } else { if (!FBridgeUIManager::BrowserBinding->AssetToSphereMap.Contains(AssetId)) return; AActor* FoundSphereActor = FBridgeUIManager::BrowserBinding->AssetToSphereMap[AssetId]; if (FoundSphereActor == nullptr) { // UE_LOGF(LogTemp, Error, "FoundSphereActor is null"); return; } FBridgeUIManager::BrowserBinding->AssetToSphereMap.Remove(AssetId); CurrentWorld->DestroyActor(FoundSphereActor); } } else { // Return if AssetToSphereMap is empty if (FBridgeUIManager::BrowserBinding->AssetToSphereMap.Num() == 0) { return; } // This is where we'd want to replace the individual cubes with actual assets // Find the sphere and replace it with the asset if (!FBridgeUIManager::BrowserBinding->AssetToSphereMap.Contains(AssetId)) return; FVector SpawnLocation; AActor* FoundSphereActor = FBridgeUIManager::BrowserBinding->AssetToSphereMap[AssetId]; if (FoundSphereActor == nullptr) return; // Get the spawn location from sphere SpawnLocation = FoundSphereActor->GetActorLocation(); FBridgeUIManager::BrowserBinding->AssetToSphereMap.Remove(AssetId); if (AssetType == "decal-stage-1" || AssetType == "decal-normal") { CurrentWorld->DestroyActor(FoundSphereActor); FViewport* ActiveViewport = GEditor->GetActiveViewport(); FEditorViewportClient* EditorViewClient = (FEditorViewportClient*)ActiveViewport->GetClient(); FTransform InitialTransform(SpawnLocation); ADecalActor* ADActor = Cast<ADecalActor>(CurrentWorld->SpawnActor(ADecalActor::StaticClass(), &InitialTransform)); UMaterialInterface* MaterialInstance = Cast<UMaterialInterface>(AssetData.GetAsset()); ADActor->SetDecalMaterial(MaterialInstance); ADActor->SetActorLabel(AssetData.AssetName.ToString()); GEditor->EditorUpdateComponents(); CurrentWorld->UpdateWorldComponents(true, false); ADActor->RerunConstructionScripts(); GEditor->SelectActor(ADActor, true, false); FBridgeUIManager::BrowserBinding->AssetToSphereMap.Add(AssetId, ADActor); return; } UStaticMesh* SourceMesh = Cast<UStaticMesh>(AssetData.GetAsset()); CurrentWorld->DestroyActor(FoundSphereActor); FViewport* ActiveViewport = GEditor->GetActiveViewport(); FEditorViewportClient* EditorViewClient = (FEditorViewportClient*)ActiveViewport->GetClient(); FTransform InitialTransform(SpawnLocation); AStaticMeshActor* SMActor; if (SpawnedActor == nullptr) { // UE_LOGF(LogTemp, Error, "SpawnedActor is null"); SMActor = Cast<AStaticMeshActor>(CurrentWorld->SpawnActor(AStaticMeshActor::StaticClass(), &InitialTransform)); SMActor->GetStaticMeshComponent()->SetStaticMesh(SourceMesh); SMActor->SetActorLabel(AssetData.AssetName.ToString()); } else { SMActor = SpawnedActor; SMActor->SetActorTransform(InitialTransform); SMActor->SetActorLabel(AssetId); } GEditor->EditorUpdateComponents(); CurrentWorld->UpdateWorldComponents(true, false); SMActor->RerunConstructionScripts(); GEditor->SelectActor(SMActor, true, false); } })); })
```

<a id="sym-103366"></a>

## UBrowserBinding::DragStarted::__anon56784f550802

Plugins/Bridge/Source/Bridge/Private/UI/BrowserBinding.cpp, строка 602 · function

```
UBrowserBinding::DragStarted::__anon56784f550802()
```

Лямбда AST · строки 602–727

```
601 Захват лямбды — [this, ImageUrls, IDs, ActorFactory]
603 Объявляет — TSharedRef<FAssetDragDropOp> DragDropOperation = FAssetDragDropCustomOp::New(FBridgeUIManager::BrowserBinding->InAssetData, ActorFactory, ImageUrls, IDs);
604 Вызывает SwitchDragDropOp(ImageUrls, DragDropOperation)
607 Вызывает FBridgeDragDropHelper::Instance->SetOnAddProgressiveStageData(FOnAddProgressiveStageDataCallbackInternal::CreateLambda( [this, ImageUrls, IDs](FAssetData AssetData, FString AssetId, FString AssetType, AStaticMeshActor* SpawnedActor) { // UE_LOGF(LogTemp, Error, "Processing AssetId: %ls", *AssetId); if (AssetType == "decal-stage-4" && !FBridgeUIManager::BrowserBinding->bIsDragging) { HandleDecalHighInstance(AssetId, AssetData); return; } if (!IsAssetFoundInDragOperation(AssetId, IDs)) return; FilterOutAssetInCurrentDragOperation(AssetId, IDs, AssetType); // Remove the Sphere for this asset RemoveSphereForAsset(); UWorld* CurrentWorld = GEngine->GetWorldContexts()[0].World(); if (FBridgeUIManager::BrowserBinding->bIsDragging) { // We continue the d&d operation if (SpawnedActor == nullptr) { if (AssetType == "decal-stage-4") { // Loop over InAssetData for (int32 i = 0; i < FBridgeUIManager::BrowserBinding->InAssetData.Num(); i++) { if (FBridgeUIManager::BrowserBinding->InAssetData[i].GetObjectPathString().Contains(AssetId)) { FBridgeUIManager::BrowserBinding->InAssetData.RemoveAt(i); break; } } } UActorFactory* ActorFactory = GEditor->FindActorFactoryByClass(UActorFactoryStaticMesh::StaticClass()); FBridgeUIManager::BrowserBinding->InAssetData.Add(AssetData); TSharedRef<FAssetDragDropOp> DragDropOperation = FAssetDragDropCustomOp::New(FBridgeUIManager::BrowserBinding->InAssetData, ActorFactory, ImageUrls, IDs); SwitchDragDropOp(ImageUrls, DragDropOperation); } else { if (!FBridgeUIManager::BrowserBinding->AssetToSphereMap.Contains(AssetId)) return; AActor* FoundSphereActor = FBridgeUIManager::BrowserBinding->AssetToSphereMap[AssetId]; if (FoundSphereActor == nullptr) { // UE_LOGF(LogTemp, Error, "FoundSphereActor is null"); return; } FBridgeUIManager::BrowserBinding->AssetToSphereMap.Remove(AssetId); CurrentWorld->DestroyActor(FoundSphereActor); } } else { // Return if AssetToSphereMap is empty if (FBridgeUIManager::BrowserBinding->AssetToSphereMap.Num() == 0) { return; } // This is where we'd want to replace the individual cubes with actual assets // Find the sphere and replace it with the asset if (!FBridgeUIManager::BrowserBinding->AssetToSphereMap.Contains(AssetId)) return; FVector SpawnLocation; AActor* FoundSphereActor = FBridgeUIManager::BrowserBinding->AssetToSphereMap[AssetId]; if (FoundSphereActor == nullptr) return; // Get the spawn location from sphere SpawnLocation = FoundSphereActor->GetActorLocation(); FBridgeUIManager::BrowserBinding->AssetToSphereMap.Remove(AssetId); if (AssetType == "decal-stage-1" || AssetType == "decal-normal") { CurrentWorld->DestroyActor(FoundSphereActor); FViewport* ActiveViewport = GEditor->GetActiveViewport(); FEditorViewportClient* EditorViewClient = (FEditorViewportClient*)ActiveViewport->GetClient(); FTransform InitialTransform(SpawnLocation); ADecalActor* ADActor = Cast<ADecalActor>(CurrentWorld->SpawnActor(ADecalActor::StaticClass(), &InitialTransform)); UMaterialInterface* MaterialInstance = Cast<UMaterialInterface>(AssetData.GetAsset()); ADActor->SetDecalMaterial(MaterialInstance); ADActor->SetActorLabel(AssetData.AssetName.ToString()); GEditor->EditorUpdateComponents(); CurrentWorld->UpdateWorldComponents(true, false); ADActor->RerunConstructionScripts(); GEditor->SelectActor(ADActor, true, false); FBridgeUIManager::BrowserBinding->AssetToSphereMap.Add(AssetId, ADActor); return; } UStaticMesh* SourceMesh = Cast<UStaticMesh>(AssetData.GetAsset()); CurrentWorld->DestroyActor(FoundSphereActor); FViewport* ActiveViewport = GEditor->GetActiveViewport(); FEditorViewportClient* EditorViewClient = (FEditorViewportClient*)ActiveViewport->GetClient(); FTransform InitialTransform(SpawnLocation); AStaticMeshActor* SMActor; if (SpawnedActor == nullptr) { // UE_LOGF(LogTemp, Error, "SpawnedActor is null"); SMActor = Cast<AStaticMeshActor>(CurrentWorld->SpawnActor(AStaticMeshActor::StaticClass(), &InitialTransform)); SMActor->GetStaticMeshComponent()->SetStaticMesh(SourceMesh); SMActor->SetActorLabel(AssetData.AssetName.ToString()); } else { SMActor = SpawnedActor; SMActor->SetActorTransform(InitialTransform); SMActor->SetActorLabel(AssetId); } GEditor->EditorUpdateComponents(); CurrentWorld->UpdateWorldComponents(true, false); SMActor->RerunConstructionScripts(); GEditor->SelectActor(SMActor, true, false); } }))
```

<a id="sym-103367"></a>

## UBrowserBinding::DragStarted::__anon56784f550802::__anon56784f550902

Plugins/Bridge/Source/Bridge/Private/UI/BrowserBinding.cpp, строка 609 · function

```
UBrowserBinding::DragStarted::__anon56784f550802::__anon56784f550902(FAssetData AssetData, FString AssetId, FString AssetType, AStaticMeshActor* SpawnedActor)
```

Лямбда AST · строки 609–726

```
608 Захват лямбды — [this, ImageUrls, IDs]
611 Если (AssetType == "decal-stage-4" && !FBridgeUIManager::BrowserBinding->bIsDragging)
613   Вызывает HandleDecalHighInstance(AssetId, AssetData)
614   Завершает вызов без значения
617 Если (!IsAssetFoundInDragOperation(AssetId, IDs))
617   Завершает вызов без значения
619 Вызывает FilterOutAssetInCurrentDragOperation(AssetId, IDs, AssetType)
622 Вызывает RemoveSphereForAsset()
624 Объявляет — UWorld* CurrentWorld = GEngine->GetWorldContexts()[0].World();
625 Если (FBridgeUIManager::BrowserBinding->bIsDragging)
628   Если (SpawnedActor == nullptr)
630     Если (AssetType == "decal-stage-4")
633       Цикл — for (int32 i = 0; i < FBridgeUIManager::BrowserBinding->InAssetData.Num(); i++)
635         Если (FBridgeUIManager::BrowserBinding->InAssetData[i].GetObjectPathString().Contains(AssetId))
637           Вызывает FBridgeUIManager::BrowserBinding->InAssetData.RemoveAt(i)
638           Выходит из ближайшего цикла или switch — break;
643     Объявляет — UActorFactory* ActorFactory = GEditor->FindActorFactoryByClass(UActorFactoryStaticMesh::StaticClass());
644     Вызывает FBridgeUIManager::BrowserBinding->InAssetData.Add(AssetData)
645     Объявляет — TSharedRef<FAssetDragDropOp> DragDropOperation = FAssetDragDropCustomOp::New(FBridgeUIManager::BrowserBinding->InAssetData, ActorFactory, ImageUrls, IDs);
646     Вызывает SwitchDragDropOp(ImageUrls, DragDropOperation)
648   Иначе
650     Если (!FBridgeUIManager::BrowserBinding->AssetToSphereMap.Contains(AssetId))
650       Завершает вызов без значения
652     Объявляет — AActor* FoundSphereActor = FBridgeUIManager::BrowserBinding->AssetToSphereMap[AssetId];
653     Если (FoundSphereActor == nullptr)
656       Завершает вызов без значения
659     Вызывает FBridgeUIManager::BrowserBinding->AssetToSphereMap.Remove(AssetId)
661     Вызывает CurrentWorld->DestroyActor(FoundSphereActor)
664 Иначе
667   Если (FBridgeUIManager::BrowserBinding->AssetToSphereMap.Num() == 0)
669     Завершает вызов без значения
674   Если (!FBridgeUIManager::BrowserBinding->AssetToSphereMap.Contains(AssetId))
674     Завершает вызов без значения
676   Объявляет — FVector SpawnLocation;
677   Объявляет — AActor* FoundSphereActor = FBridgeUIManager::BrowserBinding->AssetToSphereMap[AssetId];
678   Если (FoundSphereActor == nullptr)
678     Завершает вызов без значения
681   Записывает в SpawnLocation значение FoundSphereActor->GetActorLocation()
682   Вызывает FBridgeUIManager::BrowserBinding->AssetToSphereMap.Remove(AssetId)
683   Если (AssetType == "decal-stage-1" || AssetType == "decal-normal")
685     Вызывает CurrentWorld->DestroyActor(FoundSphereActor)
686     Объявляет — FViewport* ActiveViewport = GEditor->GetActiveViewport();
687     Объявляет — FEditorViewportClient* EditorViewClient = (FEditorViewportClient*)ActiveViewport->GetClient();
688     Объявляет — FTransform InitialTransform(SpawnLocation);
689     Объявляет — ADecalActor* ADActor = Cast<ADecalActor>(CurrentWorld->SpawnActor(ADecalActor::StaticClass(), &InitialTransform));
690     Объявляет — UMaterialInterface* MaterialInstance = Cast<UMaterialInterface>(AssetData.GetAsset());
691     Вызывает ADActor->SetDecalMaterial(MaterialInstance)
692     Вызывает ADActor->SetActorLabel(AssetData.AssetName.ToString())
693     Вызывает GEditor->EditorUpdateComponents()
694     Вызывает CurrentWorld->UpdateWorldComponents(true, false)
695     Вызывает ADActor->RerunConstructionScripts()
696     Вызывает GEditor->SelectActor(ADActor, true, false)
697     Вызывает FBridgeUIManager::BrowserBinding->AssetToSphereMap.Add(AssetId, ADActor)
698     Завершает вызов без значения
701   Объявляет — UStaticMesh* SourceMesh = Cast<UStaticMesh>(AssetData.GetAsset());
702   Вызывает CurrentWorld->DestroyActor(FoundSphereActor)
703   Объявляет — FViewport* ActiveViewport = GEditor->GetActiveViewport();
704   Объявляет — FEditorViewportClient* EditorViewClient = (FEditorViewportClient*)ActiveViewport->GetClient();
705   Объявляет — FTransform InitialTransform(SpawnLocation);
706   Объявляет — AStaticMeshActor* SMActor;
707   Если (SpawnedActor == nullptr)
710     Записывает в SMActor значение Cast<AStaticMeshActor>(CurrentWorld->SpawnActor(AStaticMeshActor::StaticClass(), &InitialTransform))
711     Вызывает SMActor->GetStaticMeshComponent()->SetStaticMesh(SourceMesh)
712     Вызывает SMActor->SetActorLabel(AssetData.AssetName.ToString())
714   Иначе
716     Записывает в SMActor значение SpawnedActor
717     Вызывает SMActor->SetActorTransform(InitialTransform)
718     Вызывает SMActor->SetActorLabel(AssetId)
721   Вызывает GEditor->EditorUpdateComponents()
722   Вызывает CurrentWorld->UpdateWorldComponents(true, false)
723   Вызывает SMActor->RerunConstructionScripts()
724   Вызывает GEditor->SelectActor(SMActor, true, false)
```

<a id="sym-103368"></a>

## UBrowserBinding::Logout

Plugins/Bridge/Source/Bridge/Private/UI/BrowserBinding.cpp, строка 730 · function

```
void UBrowserBinding::Logout()
```

AST · строки 730–746

```
733 Объявляет — IWebBrowserSingleton* WebBrowserSingleton = IWebBrowserModule::Get().GetSingleton();
734 Если (WebBrowserSingleton)
736   Объявляет — TSharedPtr<IWebBrowserCookieManager> CookieManager = WebBrowserSingleton->GetCookieManager();
737   Если (CookieManager.IsValid())
739     Вызывает CookieManager->DeleteCookies()
743 Объявляет — FString PluginPath = FPaths::Combine(FPaths::EnginePluginsDir(), TEXT("Bridge"));
744 Объявляет — FString TokenPath = FPaths::ConvertRelativePathToFull(FPaths::Combine(PluginPath, TEXT("ThirdParty"), TEXT("megascans"), TEXT("token")));
745 Вызывает FFileHelper::SaveStringToFile(TEXT(""), *TokenPath)
```

<a id="sym-103369"></a>

## UBrowserBinding::StartNodeProcess

Plugins/Bridge/Source/Bridge/Private/UI/BrowserBinding.cpp, строка 748 · function

```
void UBrowserBinding::StartNodeProcess()
```

AST · строки 748–752

```
751 Вызывает FNodeProcessManager::Get()->StartNodeProcess()
```

<a id="sym-103370"></a>

## UBrowserBinding::RestartNodeProcess

Plugins/Bridge/Source/Bridge/Private/UI/BrowserBinding.cpp, строка 754 · function

```
void UBrowserBinding::RestartNodeProcess()
```

AST · строки 754–758

```
757 Вызывает FNodeProcessManager::Get()->RestartNodeProcess()
```

<a id="sym-103371"></a>

## UBrowserBinding::OpenMegascansPluginSettings

Plugins/Bridge/Source/Bridge/Private/UI/BrowserBinding.cpp, строка 760 · function

```
void UBrowserBinding::OpenMegascansPluginSettings()
```

Передаёт управление MegascansSettingsWindow::OpenSettingsWindow без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 760–763

```
762 Вызывает MegascansSettingsWindow::OpenSettingsWindow()
```

<a id="sym-103372"></a>

## UBrowserBinding::ExportDataToMSPlugin

Plugins/Bridge/Source/Bridge/Private/UI/BrowserBinding.cpp, строка 765 · function

```
void UBrowserBinding::ExportDataToMSPlugin(FString Data)
```

Передаёт управление FTCPServer::ImportQueue.Enqueue с аргументами Data. Сам вызов записан как отдельная инструкция.

AST · строки 765–768

```
767 Вызывает FTCPServer::ImportQueue.Enqueue(Data)
```

<a id="sym-103373"></a>

## DECLARE_DELEGATE_TwoParams

Plugins/Bridge/Source/Bridge/Private/UI/BrowserBinding.h, строка 15 · prototype

```
DECLARE_DELEGATE_TwoParams(FOnDialogSuccess,FString,FString)
```

Явное объявление · строки 15–15

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnDialogSuccess,FString,FString). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-103374"></a>

## DECLARE_DELEGATE_TwoParams

Plugins/Bridge/Source/Bridge/Private/UI/BrowserBinding.h, строка 16 · prototype

```
DECLARE_DELEGATE_TwoParams(FOnDialogFail,FString,FString)
```

Явное объявление · строки 16–16

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnDialogFail,FString,FString). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-103375"></a>

## DECLARE_DELEGATE_OneParam

Plugins/Bridge/Source/Bridge/Private/UI/BrowserBinding.h, строка 17 · prototype

```
DECLARE_DELEGATE_OneParam(FOnDropped,FString)
```

Явное объявление · строки 17–17

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnDropped,FString). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-103376"></a>

## DECLARE_DELEGATE_OneParam

Plugins/Bridge/Source/Bridge/Private/UI/BrowserBinding.h, строка 18 · prototype

```
DECLARE_DELEGATE_OneParam(FOnDropDiscarded,FString)
```

Явное объявление · строки 18–18

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnDropDiscarded,FString). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-103377"></a>

## DECLARE_DELEGATE_OneParam

Plugins/Bridge/Source/Bridge/Private/UI/BrowserBinding.h, строка 19 · prototype

```
DECLARE_DELEGATE_OneParam(FOnExit,FString)
```

Явное объявление · строки 19–19

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnExit,FString). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-103378"></a>

## DECLARE_DELEGATE_OneParam

Plugins/Bridge/Source/Bridge/Private/UI/BrowserBinding.h, строка 20 · prototype

```
DECLARE_DELEGATE_OneParam(FOnBulkExportMetahumans,TArray<FString>)
```

Явное объявление · строки 20–20

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnBulkExportMetahumans,TArray<FString>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-103379"></a>

## UBrowserBinding::SwitchDragDropOp

Plugins/Bridge/Source/Bridge/Private/UI/BrowserBinding.h, строка 28 · prototype

```
void UBrowserBinding::SwitchDragDropOp(TArray<FString> URLs,TSharedRef<FAssetDragDropOp> DragDropOperation)
```

[Разбор связанной реализации](symbols-0104.md#sym-103354)

<a id="sym-103380"></a>

## UBrowserBinding::OnNewActorsDropped

Plugins/Bridge/Source/Bridge/Private/UI/BrowserBinding.h, строка 30 · prototype

```
void UBrowserBinding::OnNewActorsDropped(const TArray<UObject * > & DroppedObjects,const TArray<AActor * > & DroppedActors)
```

[Разбор связанной реализации](symbols-0104.md#sym-103355)

<a id="sym-103381"></a>

## UBrowserBinding::OnApplyObjectToActor

Plugins/Bridge/Source/Bridge/Private/UI/BrowserBinding.h, строка 31 · prototype

```
void UBrowserBinding::OnApplyObjectToActor(UObject * DroppedObj,AActor * TargetActor)
```

[Разбор связанной реализации](symbols-0104.md#sym-103359)

<a id="sym-103382"></a>

## UBrowserBinding::DialogSuccessCallback

Plugins/Bridge/Source/Bridge/Private/UI/BrowserBinding.h, строка 45 · prototype

```
void UBrowserBinding::DialogSuccessCallback(FWebJSFunction DialogJSCallback)
```

[Разбор связанной реализации](symbols-0104.md#sym-103336)

<a id="sym-103383"></a>

## UBrowserBinding::DialogFailCallback

Plugins/Bridge/Source/Bridge/Private/UI/BrowserBinding.h, строка 48 · prototype

```
void UBrowserBinding::DialogFailCallback(FWebJSFunction DialogJSCallback)
```

[Разбор связанной реализации](symbols-0104.md#sym-103337)

<a id="sym-103384"></a>

## UBrowserBinding::OnDroppedCallback

Plugins/Bridge/Source/Bridge/Private/UI/BrowserBinding.h, строка 51 · prototype

```
void UBrowserBinding::OnDroppedCallback(FWebJSFunction OnDroppedJSCallback)
```

[Разбор связанной реализации](symbols-0104.md#sym-103338)

<a id="sym-103385"></a>

## UBrowserBinding::OnDropDiscardedCallback

Plugins/Bridge/Source/Bridge/Private/UI/BrowserBinding.h, строка 54 · prototype

```
void UBrowserBinding::OnDropDiscardedCallback(FWebJSFunction OnDropDiscardedJSCallback)
```

[Разбор связанной реализации](symbols-0104.md#sym-103339)

<a id="sym-103386"></a>

## UBrowserBinding::OnExitCallback

Plugins/Bridge/Source/Bridge/Private/UI/BrowserBinding.h, строка 57 · prototype

```
void UBrowserBinding::OnExitCallback(FWebJSFunction OnExitJSCallback)
```

[Разбор связанной реализации](symbols-0104.md#sym-103340)

<a id="sym-103387"></a>

## UBrowserBinding::OnBulkExportMetahumansCallback

Plugins/Bridge/Source/Bridge/Private/UI/BrowserBinding.h, строка 60 · prototype

```
void UBrowserBinding::OnBulkExportMetahumansCallback(FWebJSFunction OnBulkExportMetahumansJSCallback)
```

[Разбор связанной реализации](symbols-0104.md#sym-103341)

<a id="sym-103388"></a>

## UBrowserBinding::SaveAuthToken

Plugins/Bridge/Source/Bridge/Private/UI/BrowserBinding.h, строка 63 · prototype

```
void UBrowserBinding::SaveAuthToken(FString Value)
```

[Разбор связанной реализации](symbols-0104.md#sym-103350)

<a id="sym-103389"></a>

## UBrowserBinding::GetAuthToken

Plugins/Bridge/Source/Bridge/Private/UI/BrowserBinding.h, строка 66 · prototype

```
FString UBrowserBinding::GetAuthToken()
```

[Разбор связанной реализации](symbols-0104.md#sym-103351)

<a id="sym-103390"></a>

## UBrowserBinding::SendSuccess

Plugins/Bridge/Source/Bridge/Private/UI/BrowserBinding.h, строка 69 · prototype

```
void UBrowserBinding::SendSuccess(FString Value)
```

[Разбор связанной реализации](symbols-0104.md#sym-103349)

<a id="sym-103391"></a>

## UBrowserBinding::SendFailure

Plugins/Bridge/Source/Bridge/Private/UI/BrowserBinding.h, строка 72 · prototype

```
void UBrowserBinding::SendFailure(FString Message)
```

[Разбор связанной реализации](symbols-0104.md#sym-103352)

<a id="sym-103392"></a>

## UBrowserBinding::ShowDialog

Plugins/Bridge/Source/Bridge/Private/UI/BrowserBinding.h, строка 75 · prototype

```
void UBrowserBinding::ShowDialog(FString Type,FString Url)
```

[Разбор связанной реализации](symbols-0104.md#sym-103342)

<a id="sym-103393"></a>

## UBrowserBinding::DragStarted

Plugins/Bridge/Source/Bridge/Private/UI/BrowserBinding.h, строка 78 · prototype

```
void UBrowserBinding::DragStarted(TArray<FString> ImageUrl,TArray<FString> IDs,TArray<FString> Types)
```

[Разбор связанной реализации](symbols-0104.md#sym-103365)

<a id="sym-103394"></a>

## UBrowserBinding::ShowLoginDialog

Plugins/Bridge/Source/Bridge/Private/UI/BrowserBinding.h, строка 81 · prototype

```
void UBrowserBinding::ShowLoginDialog(FString LoginUrl,FString ResponseCodeUrl)
```

[Разбор связанной реализации](symbols-0104.md#sym-103343)

<a id="sym-103395"></a>

## UBrowserBinding::OpenExternalUrl

Plugins/Bridge/Source/Bridge/Private/UI/BrowserBinding.h, строка 84 · prototype

```
void UBrowserBinding::OpenExternalUrl(FString Url)
```

[Разбор связанной реализации](symbols-0104.md#sym-103353)

<a id="sym-103396"></a>

## UBrowserBinding::ExportDataToMSPlugin

Plugins/Bridge/Source/Bridge/Private/UI/BrowserBinding.h, строка 87 · prototype

```
void UBrowserBinding::ExportDataToMSPlugin(FString Data)
```

[Разбор связанной реализации](symbols-0104.md#sym-103372)

<a id="sym-103397"></a>

## UBrowserBinding::GetProjectPath

Plugins/Bridge/Source/Bridge/Private/UI/BrowserBinding.h, строка 90 · prototype

```
FString UBrowserBinding::GetProjectPath()
```

[Разбор связанной реализации](symbols-0104.md#sym-103348)

<a id="sym-103398"></a>

## UBrowserBinding::Logout

Plugins/Bridge/Source/Bridge/Private/UI/BrowserBinding.h, строка 93 · prototype

```
void UBrowserBinding::Logout()
```

[Разбор связанной реализации](symbols-0104.md#sym-103368)

<a id="sym-103399"></a>

## UBrowserBinding::StartNodeProcess

Plugins/Bridge/Source/Bridge/Private/UI/BrowserBinding.h, строка 96 · prototype

```
void UBrowserBinding::StartNodeProcess()
```

[Разбор связанной реализации](symbols-0104.md#sym-103369)

<a id="sym-103400"></a>

## UBrowserBinding::RestartNodeProcess

Plugins/Bridge/Source/Bridge/Private/UI/BrowserBinding.h, строка 99 · prototype

```
void UBrowserBinding::RestartNodeProcess()
```

[Разбор связанной реализации](symbols-0104.md#sym-103370)

<a id="sym-103401"></a>

## UBrowserBinding::OpenMegascansPluginSettings

Plugins/Bridge/Source/Bridge/Private/UI/BrowserBinding.h, строка 102 · prototype

```
void UBrowserBinding::OpenMegascansPluginSettings()
```

[Разбор связанной реализации](symbols-0104.md#sym-103371)

<a id="sym-103402"></a>

## IBridgeModule::Get

Plugins/Bridge/Source/Bridge/Public/IBridgeModule.h, строка 12 · function

```
IBridgeModule & IBridgeModule::Get()
```

Границы Ctags · строки 12–15

```
14 Возвращает FModuleManager::LoadModuleChecked<IBridgeModule>(MS_MODULE_NAME)
```

<a id="sym-103403"></a>

## IBridgeModule::IsAvailable

Plugins/Bridge/Source/Bridge/Public/IBridgeModule.h, строка 17 · function

```
bool IBridgeModule::IsAvailable()
```

AST · строки 17–20

```
19 Возвращает FModuleManager::Get().IsModuleLoaded(MS_MODULE_NAME)
```

<a id="sym-103404"></a>

## DECLARE_DELEGATE_FourParams

Plugins/Bridge/Source/MegascansPlugin/Internal/BridgeDragDropHelper.h, строка 13 · prototype

```
DECLARE_DELEGATE_FourParams(FOnAddProgressiveStageDataCallbackInternal,FAssetData AssetData,FString AssetId,FString AssetType,AStaticMeshActor * SpawnedActor)
```

Явное объявление · строки 13–13

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnAddProgressiveStageDataCallbackInternal,FAssetData AssetData,FString AssetId,FString AssetType,AStaticMeshActor * SpawnedActor). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:75  UE_PRIVATE_DECLARE_DELEGATE( DelegateName, void(Param1Type, Param2Type, Param3Type, Param4Type))
```

<a id="sym-103405"></a>

## FBridgeDragDropHelperImpl::SetOnAddProgressiveStageData

Plugins/Bridge/Source/MegascansPlugin/Internal/BridgeDragDropHelper.h, строка 21 · prototype

```
UE_API void FBridgeDragDropHelperImpl::SetOnAddProgressiveStageData(FOnAddProgressiveStageDataCallbackInternal InDelegate)
```

[Разбор связанной реализации](symbols-0104.md#sym-103456)

<a id="sym-103406"></a>

## FBridgeDragDropHelper::Initialize

Plugins/Bridge/Source/MegascansPlugin/Internal/BridgeDragDropHelper.h, строка 27 · prototype

```
UE_API void FBridgeDragDropHelper::Initialize()
```

[Разбор связанной реализации](symbols-0104.md#sym-103455)

<a id="sym-103407"></a>

## IAssetImportFactory::CreateImporter

Plugins/Bridge/Source/MegascansPlugin/Private/AssetImporters/ImportFactory.h, строка 12 · prototype

```
TSharedPtr<IAssetImportFactory> IAssetImportFactory::CreateImporter(EAssetImportType ImporterType)
```

Реализация для этой записи пока не установлена.

<a id="sym-103408"></a>

## IAssetImportFactory::ImportAsset

Plugins/Bridge/Source/MegascansPlugin/Private/AssetImporters/ImportFactory.h, строка 13 · prototype

```
void IAssetImportFactory::ImportAsset(TSharedPtr<FJsonObject> AssetImportJson)
```

Явное объявление · строки 13–13

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-103409"></a>

## FImportProgressive3D::Get

Plugins/Bridge/Source/MegascansPlugin/Private/AssetImporters/ProgressiveImport3D.cpp, строка 33 · function

```
TSharedPtr<FImportProgressive3D> FImportProgressive3D::Get()
```

AST · строки 33–41

```
35 Если (!ImportProgressive3DInst.IsValid())
38   Записывает в ImportProgressive3DInst значение MakeShareable(new FImportProgressive3D)
40 Возвращает ImportProgressive3DInst
```

<a id="sym-103410"></a>

## FImportProgressive3D::SpawnAtCenter

Plugins/Bridge/Source/MegascansPlugin/Private/AssetImporters/ProgressiveImport3D.cpp, строка 44 · function

```
void FImportProgressive3D::SpawnAtCenter(FAssetData AssetData,TSharedPtr<FUAssetData> ImportData,float LocationOffset,bool bIsNormal)
```

AST · строки 44–78

```
46 Объявляет — FViewport* ActiveViewport = GEditor->GetActiveViewport();
47 Объявляет — FEditorViewportClient* EditorViewClient = (FEditorViewportClient*)ActiveViewport->GetClient();
49 Объявляет — FVector ViewPosition = EditorViewClient->GetViewLocation();
50 Объявляет — FVector ViewDirection = EditorViewClient->GetViewRotation().Vector();
51 Объявляет — FRotator InitialRotation(0.0f, 0.0f, 0.0f);
53 Объявляет — FVector SpawnLocation = ViewPosition + (ViewDirection * 300.0f) ;
54 Обновляет SpawnLocation.X операцией += с LocationOffset
56 Объявляет — UWorld* CurrentWorld = GEngine->GetWorldContexts()[0].World();
57 Объявляет — UStaticMesh* SourceMesh = Cast<UStaticMesh>(AssetData.GetAsset());
58 Объявляет — FTransform InitialTransform(SpawnLocation);
61 Объявляет — AStaticMeshActor* SMActor = Cast<AStaticMeshActor>(CurrentWorld->SpawnActor(AStaticMeshActor::StaticClass(), &InitialTransform));
62 Вызывает SMActor->GetStaticMeshComponent()->SetStaticMesh(SourceMesh)
64 Вызывает SMActor->SetActorLabel(AssetData.AssetName.ToString())
66 Вызывает GEditor->EditorUpdateComponents()
67 Вызывает CurrentWorld->UpdateWorldComponents(true, false)
68 Вызывает SMActor->RerunConstructionScripts()
70 Вызывает GEditor->SelectActor(SMActor, true, false)
72 Если (bIsNormal)
72   Завершает вызов без значения
```

<a id="sym-103411"></a>

## FImportProgressive3D::ImportAsset

Plugins/Bridge/Source/MegascansPlugin/Private/AssetImporters/ProgressiveImport3D.cpp, строка 80 · function

```
void FImportProgressive3D::ImportAsset(TSharedPtr<FJsonObject> AssetImportJson,float LocationOffset,bool bIsNormal)
```

AST · строки 80–227

```
83 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::GetModuleChecked<FAssetRegistryModule>("AssetRegistry");
84 Объявляет — IAssetRegistry& AssetRegistry = AssetRegistryModule.Get();
86 Объявляет — FStreamableManager& Streamable = UAssetManager::GetStreamableManager();
88 Объявляет — TSharedPtr<FUAssetData> ImportData = JsonUtils::ParseUassetJson(AssetImportJson);
93 Объявляет — FUAssetMeta AssetMetaData = AssetUtils::GetAssetMetaData(ImportData->ImportJsonPath);
96 Объявляет — FString DestinationPath = AssetMetaData.assetRootPath;
97 Объявляет — FString DestinationFolder = FPaths::Combine(FPaths::ProjectContentDir(), DestinationPath.Replace(TEXT("/Game/"), TEXT("")));
102 Если (AssetMetaData.assetType == TEXT("3dplant"))
104   Вызывает CopyUassetFilesPlants(ImportData->FilePaths, DestinationFolder, AssetMetaData.assetTier)
106 Иначе
107   Вызывает CopyUassetFiles(ImportData->FilePaths, DestinationFolder)
110 Если (bIsNormal)
112   Объявляет — FString MeshPath = AssetMetaData.meshList[0].path;
113   Объявляет — FAssetData AssetMeshData = AssetRegistry.GetAssetByObjectPath(FSoftObjectPath(MeshPath));
114   Объявляет — FSoftObjectPath ItemToStream = AssetMeshData.ToSoftObjectPath();
115   Если (!AssetMeshData.IsValid())
115     Завершает вызов без значения
117   Вызывает FBridgeDragDropHelper::Instance->OnAddProgressiveStageDataDelegate.ExecuteIfBound(AssetMeshData, ImportData->AssetId, AssetMetaData.assetType, nullptr)
119   Вызывает Streamable.RequestAsyncLoad(ItemToStream, FStreamableDelegate::CreateRaw(this, &FImportProgressive3D::HandleNormalAssetLoad, AssetMeshData, AssetMetaData, LocationOffset))
121   Завершает вызов без значения
124 Если (ImportData->ProgressiveStage != 1 && !PreviewDetails.Contains(ImportData->AssetId))
126   Завершает вызов без значения
130 Если (!PreviewDetails.Contains(ImportData->AssetId))
132   Объявляет — TSharedPtr< FProgressiveData> ProgressiveDetails = MakeShareable(new FProgressiveData);
133   Вызывает PreviewDetails.Add(ImportData->AssetId, ProgressiveDetails)
137 Если (ImportData->ProgressiveStage == 1)
140   Объявляет — FString MeshPath = AssetMetaData.meshList[0].path;
141   Записывает в PreviewDetails[ImportData->AssetId]->PreviewMeshPath значение MeshPath
142   Объявляет — FAssetData PreviewMeshData = AssetRegistry.GetAssetByObjectPath(FSoftObjectPath(MeshPath));
143   Объявляет — FString MInstancePath = AssetMetaData.materialInstances[0].instancePath ;
145   Объявляет — FAssetData MInstanceData = AssetRegistry.GetAssetByObjectPath(FSoftObjectPath(MInstancePath));
146   Объявляет — FSoftObjectPath ItemToStream = PreviewMeshData.ToSoftObjectPath();
148   Если (!MInstanceData.IsValid())
148     Завершает вызов без значения
155   Вызывает Streamable.RequestAsyncLoad(ItemToStream, FStreamableDelegate::CreateRaw(this, &FImportProgressive3D::HandlePreviewInstanceLoad, MInstanceData, ImportData->AssetId))
157   Объявляет — FString AssetPath = PreviewMeshData.GetObjectPathString();
158   Объявляет — FAssetData DraggedAssetData = FAssetData(LoadObject<UStaticMesh>(nullptr, *AssetPath));
160   Вызывает FBridgeDragDropHelper::Instance->OnAddProgressiveStageDataDelegate.ExecuteIfBound(DraggedAssetData, ImportData->AssetId, AssetMetaData.assetType, nullptr)
162 Иначе
162   Если (ImportData->ProgressiveStage == 2)
164     Объявляет — FString AlbedoPath = TEXT("");
165     Объявляет — FString TextureType = TEXT("albedo");
167     Перебор — for (FTexturesList TextureMeta : AssetMetaData.textureSets)
169       Если (TextureMeta.type == TEXT("albedo"))
171         Записывает в AlbedoPath значение TextureMeta.path
176     Объявляет — FAssetData AlbedoData = AssetRegistry.GetAssetByObjectPath(FSoftObjectPath(AlbedoPath));
177     Объявляет — FSoftObjectPath ItemToStream = AlbedoData.ToSoftObjectPath();
179     Если (!AlbedoData.IsValid())
179       Завершает вызов без значения
181     Вызывает Streamable.RequestAsyncLoad(ItemToStream, FStreamableDelegate::CreateRaw(this, &FImportProgressive3D::HandlePreviewTextureLoad, AlbedoData, ImportData->AssetId, TextureType))
184   Иначе
184     Если (ImportData->ProgressiveStage == 3)
187       Объявляет — FString NormalPath = TEXT("");
188       Объявляет — FString TextureType = TEXT("normal");
190       Перебор — for (FTexturesList TextureMeta : AssetMetaData.textureSets)
192         Если (TextureMeta.type == TEXT("normal"))
194           Записывает в NormalPath значение TextureMeta.path
199       Объявляет — FAssetData NormalData = AssetRegistry.GetAssetByObjectPath(FSoftObjectPath(NormalPath));
200       Объявляет — FSoftObjectPath ItemToStream = NormalData.ToSoftObjectPath();
202       Если (!NormalData.IsValid())
202         Завершает вызов без значения
204       Вызывает Streamable.RequestAsyncLoad(ItemToStream, FStreamableDelegate::CreateRaw(this, &FImportProgressive3D::HandlePreviewTextureLoad, NormalData, ImportData->AssetId, TextureType))
208     Иначе
208       Если (ImportData->ProgressiveStage == 4)
210         Объявляет — bool bWaitNaniteConversion = false;
211         Объявляет — FString MeshPath = AssetMetaData.meshList[0].path;
213         Объявляет — FAssetData HighMeshData = AssetRegistry.GetAssetByObjectPath(FSoftObjectPath(MeshPath));
214         Если (ImportData->AssetType == TEXT("3d") && ImportData->AssetTier==0 && AssetMetaData.assetSubType == TEXT("singleMesh"))
216           Записывает в bWaitNaniteConversion значение true
219         Объявляет — FSoftObjectPath ItemToStream = HighMeshData.ToSoftObjectPath();
221         Если (!HighMeshData.IsValid())
221           Завершает вызов без значения
223         Объявляет — FAssetData PreviewMeshData = AssetRegistry.GetAssetByObjectPath(FSoftObjectPath(MeshPath));
225         Вызывает Streamable.RequestAsyncLoad(ItemToStream, FStreamableDelegate::CreateRaw(this, &FImportProgressive3D::HandleHighAssetLoad, HighMeshData, ImportData->AssetId, AssetMetaData, bWaitNaniteConversion))
```

<a id="sym-103412"></a>

## FImportProgressive3D::HandlePreviewTextureLoad

Plugins/Bridge/Source/MegascansPlugin/Private/AssetImporters/ProgressiveImport3D.cpp, строка 229 · function

```
void FImportProgressive3D::HandlePreviewTextureLoad(FAssetData TextureData,FString AssetID,FString Type)
```

AST · строки 229–240

```
231 Если (!IsValid(PreviewDetails[AssetID]->PreviewInstance))
233   Завершает вызов без значения
236 Объявляет — UTexture* PreviewTexture = Cast<UTexture>(TextureData.GetAsset());
238 Вызывает UMaterialEditingLibrary::SetMaterialInstanceTextureParameterValue(PreviewDetails[AssetID]->PreviewInstance, FName(*Type), PreviewTexture)
239 Вызывает AssetUtils::SavePackage(PreviewDetails[AssetID]->PreviewInstance)
```

<a id="sym-103413"></a>

## FImportProgressive3D::HandlePreviewInstanceLoad

Plugins/Bridge/Source/MegascansPlugin/Private/AssetImporters/ProgressiveImport3D.cpp, строка 242 · function

```
void FImportProgressive3D::HandlePreviewInstanceLoad(FAssetData PreviewInstanceData,FString AssetID)
```

AST · строки 242–246

```
245 Записывает в PreviewDetails[AssetID]->PreviewInstance значение Cast<UMaterialInstanceConstant>(PreviewInstanceData.GetAsset())
```

<a id="sym-103414"></a>

## FImportProgressive3D::HandleHighAssetLoad

Plugins/Bridge/Source/MegascansPlugin/Private/AssetImporters/ProgressiveImport3D.cpp, строка 250 · function

```
void FImportProgressive3D::HandleHighAssetLoad(FAssetData HighAssetData,FString AssetID,FUAssetMeta AssetMetaData,bool bWaitNaniteConversion)
```

AST · строки 250–284

```
255 Объявляет — UStaticMesh* SourceMesh = Cast<UStaticMesh>(HighAssetData.GetAsset());
261 Если (AssetMetaData.assetType != TEXT("3dplant"))
263   Вызывает AssetUtils::ConvertToVT(AssetMetaData)
266 Если (FMaterialUtils::ShouldOverrideMaterial(AssetMetaData.assetType))
268   Вызывает AssetUtils::DeleteAsset(AssetMetaData.materialInstances[0].instancePath)
269   Объявляет — UMaterialInstanceConstant* OverridenInstance = FMaterialUtils::CreateMaterialOverride(AssetMetaData);
270   Вызывает FMaterialUtils::ApplyMaterialInstance(AssetMetaData, OverridenInstance)
273 Иначе
273   Если (AssetUtils::IsVTEnabled() && AssetMetaData.assetType != TEXT("3dplant"))
275     Объявляет — UMaterialInstanceConstant* OverridenInstance = FMaterialUtils::CreateMaterialOverride(AssetMetaData);
276     Вызывает FMaterialUtils::ApplyMaterialInstance(AssetMetaData, OverridenInstance)
279 Вызывает AssetUtils::ManageImportSettings(AssetMetaData)
281 Вызывает AsyncTask(ENamedThreads::AnyThread, [this, HighAssetData, AssetID, AssetMetaData, bWaitNaniteConversion]() { AsyncCacheData(HighAssetData, AssetID, AssetMetaData, bWaitNaniteConversion); })
```

<a id="sym-103415"></a>

## FImportProgressive3D::HandleHighAssetLoad::__anon8ae9bf3c0102

Plugins/Bridge/Source/MegascansPlugin/Private/AssetImporters/ProgressiveImport3D.cpp, строка 281 · function

```
FImportProgressive3D::HandleHighAssetLoad::__anon8ae9bf3c0102()
```

Лямбда AST · строки 281–283

```
281 Захват лямбды — [this, HighAssetData, AssetID, AssetMetaData, bWaitNaniteConversion]
282 Вызывает AsyncCacheData(HighAssetData, AssetID, AssetMetaData, bWaitNaniteConversion)
```

<a id="sym-103416"></a>

## FImportProgressive3D::AsyncCacheData

Plugins/Bridge/Source/MegascansPlugin/Private/AssetImporters/ProgressiveImport3D.cpp, строка 288 · function

```
void FImportProgressive3D::AsyncCacheData(FAssetData HighAssetData,FString AssetID,FUAssetMeta AssetMetaData,bool bWaitNaniteConversion)
```

AST · строки 288–306

```
291 Объявляет — UStaticMesh* SourceMesh = Cast<UStaticMesh>(HighAssetData.GetAsset());
293 Если (FStaticMeshCompilingManager::Get().IsAsyncCompilationAllowed(SourceMesh) && FStaticMeshCompilingManager::Get().IsAsyncStaticMeshCompilationEnabled())
295   Цикл с условием — while (SourceMesh->IsCompiling())
297     Вызывает FPlatformProcess::Sleep(1.0f)
302 Вызывает AsyncTask(ENamedThreads::GameThread, [this, HighAssetData, AssetID]() { SwitchHigh(HighAssetData, AssetID); })
```

<a id="sym-103417"></a>

## FImportProgressive3D::AsyncCacheData::__anon8ae9bf3c0202

Plugins/Bridge/Source/MegascansPlugin/Private/AssetImporters/ProgressiveImport3D.cpp, строка 302 · function

```
FImportProgressive3D::AsyncCacheData::__anon8ae9bf3c0202()
```

Лямбда AST · строки 302–304

```
302 Захват лямбды — [this, HighAssetData, AssetID]
303 Вызывает SwitchHigh(HighAssetData, AssetID)
```

<a id="sym-103418"></a>

## FImportProgressive3D::SwitchHigh

Plugins/Bridge/Source/MegascansPlugin/Private/AssetImporters/ProgressiveImport3D.cpp, строка 308 · function

```
void FImportProgressive3D::SwitchHigh(FAssetData HighAssetData,FString AssetID)
```

AST · строки 308–341

```
310 Объявляет — TArray<AActor*> FoundActors;
311 Вызывает UGameplayStatics::GetAllActorsOfClass(GEngine->GetWorldContexts()[0].World(), AStaticMeshActor::StaticClass(), FoundActors)
313 Объявляет — UStaticMesh* SourceMesh = Cast<UStaticMesh>(HighAssetData.GetAsset());
315 Если (!IsValid(SourceMesh))
315   Завершает вызов без значения
322 Перебор — for (AActor* StaticMeshActor : FoundActors)
324   Объявляет — TArray<UStaticMeshComponent*> MeshComponents;
325   Вызывает StaticMeshActor->GetComponents(MeshComponents)
326   Объявляет — UStaticMesh* InstanceMesh = MeshComponents[0]->GetStaticMesh();
328   Если (InstanceMesh->GetPathName() == PreviewDetails[AssetID]->PreviewMeshPath)
330     Вызывает MeshComponents[0]->SetStaticMesh(Cast<UStaticMesh>(SourceMesh))
340 Вызывает PreviewDetails.Remove(AssetID)
```

<a id="sym-103419"></a>

## FImportProgressive3D::HandleNormalAssetLoad

Plugins/Bridge/Source/MegascansPlugin/Private/AssetImporters/ProgressiveImport3D.cpp, строка 347 · function

```
void FImportProgressive3D::HandleNormalAssetLoad(FAssetData NormalAssetData,FUAssetMeta AssetMetaData,float LocationOffset)
```

AST · строки 347–364

```
349 Объявляет — UStaticMesh* SourceMesh = Cast<UStaticMesh>(NormalAssetData.GetAsset());
351 Если (FMaterialUtils::ShouldOverrideMaterial(AssetMetaData.assetType))
353   Вызывает AssetUtils::DeleteAsset(AssetMetaData.materialInstances[0].instancePath)
354   Объявляет — UMaterialInstanceConstant* OverridenInstance = FMaterialUtils::CreateMaterialOverride(AssetMetaData);
355   Вызывает FMaterialUtils::ApplyMaterialInstance(AssetMetaData, OverridenInstance)
358 Вызывает AssetUtils::ManageImportSettings(AssetMetaData)
360 Вызывает AsyncTask(ENamedThreads::AnyThread, [this, NormalAssetData, AssetMetaData, LocationOffset]() { AsyncNormalImportCache(NormalAssetData, AssetMetaData, LocationOffset); })
```

<a id="sym-103420"></a>

## FImportProgressive3D::HandleNormalAssetLoad::__anon8ae9bf3c0302

Plugins/Bridge/Source/MegascansPlugin/Private/AssetImporters/ProgressiveImport3D.cpp, строка 360 · function

```
FImportProgressive3D::HandleNormalAssetLoad::__anon8ae9bf3c0302()
```

Лямбда AST · строки 360–362

```
360 Захват лямбды — [this, NormalAssetData, AssetMetaData, LocationOffset]
361 Вызывает AsyncNormalImportCache(NormalAssetData, AssetMetaData, LocationOffset)
```

<a id="sym-103421"></a>

## FImportProgressive3D::AsyncNormalImportCache

Plugins/Bridge/Source/MegascansPlugin/Private/AssetImporters/ProgressiveImport3D.cpp, строка 367 · function

```
void FImportProgressive3D::AsyncNormalImportCache(FAssetData NormalAssetData,FUAssetMeta AssetMetaData,float LocationOffset)
```

AST · строки 367–379

```
369 Объявляет — UStaticMesh* SourceMesh = Cast<UStaticMesh>(NormalAssetData.GetAsset());
371 Если (FStaticMeshCompilingManager::Get().IsAsyncCompilationAllowed(SourceMesh) && FStaticMeshCompilingManager::Get().IsAsyncStaticMeshCompilationEnabled())
373   Цикл с условием — while (SourceMesh->IsCompiling())
375     Вызывает FPlatformProcess::Sleep(1.0f)
```

<a id="sym-103422"></a>

## FImportProgressive3D::FImportProgressive3D

Plugins/Bridge/Source/MegascansPlugin/Private/AssetImporters/ProgressiveImport3D.h, строка 24 · prototype

```
FImportProgressive3D::FImportProgressive3D()
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-103423"></a>

## FImportProgressive3D::SpawnAtCenter

Plugins/Bridge/Source/MegascansPlugin/Private/AssetImporters/ProgressiveImport3D.h, строка 26 · prototype

```
void FImportProgressive3D::SpawnAtCenter(FAssetData AssetData,TSharedPtr<FUAssetData> ImportData,float LocationOffset,bool bIsNormal=false)
```

[Разбор связанной реализации](symbols-0104.md#sym-103410)

<a id="sym-103424"></a>

## FImportProgressive3D::AsyncCacheData

Plugins/Bridge/Source/MegascansPlugin/Private/AssetImporters/ProgressiveImport3D.h, строка 32 · prototype

```
void FImportProgressive3D::AsyncCacheData(FAssetData HighAssetData,FString AssetID,FUAssetMeta AssetMetaData,bool bWaitNaniteConversion=false)
```

[Разбор связанной реализации](symbols-0104.md#sym-103416)

<a id="sym-103425"></a>

## FImportProgressive3D::SwitchHigh

Plugins/Bridge/Source/MegascansPlugin/Private/AssetImporters/ProgressiveImport3D.h, строка 33 · prototype

```
void FImportProgressive3D::SwitchHigh(FAssetData HighAssetData,FString AssetID)
```

[Разбор связанной реализации](symbols-0104.md#sym-103418)

<a id="sym-103426"></a>

## FImportProgressive3D::AsyncNormalImportCache

Plugins/Bridge/Source/MegascansPlugin/Private/AssetImporters/ProgressiveImport3D.h, строка 35 · prototype

```
void FImportProgressive3D::AsyncNormalImportCache(FAssetData HighAssetData,FUAssetMeta AssetMetaData,float LocationOffset)
```

[Разбор связанной реализации](symbols-0104.md#sym-103421)

<a id="sym-103427"></a>

## FImportProgressive3D::Get

Plugins/Bridge/Source/MegascansPlugin/Private/AssetImporters/ProgressiveImport3D.h, строка 39 · prototype

```
TSharedPtr<FImportProgressive3D> FImportProgressive3D::Get()
```

[Разбор связанной реализации](symbols-0104.md#sym-103409)

<a id="sym-103428"></a>

## FImportProgressive3D::ImportAsset

Plugins/Bridge/Source/MegascansPlugin/Private/AssetImporters/ProgressiveImport3D.h, строка 40 · prototype

```
void FImportProgressive3D::ImportAsset(TSharedPtr<FJsonObject> AssetImportJson,float LocationOffset,bool bIsNormal=false)
```

[Разбор связанной реализации](symbols-0104.md#sym-103411)

<a id="sym-103429"></a>

## FImportProgressive3D::HandlePreviewTextureLoad

Plugins/Bridge/Source/MegascansPlugin/Private/AssetImporters/ProgressiveImport3D.h, строка 42 · prototype

```
void FImportProgressive3D::HandlePreviewTextureLoad(FAssetData TextureData,FString AssetID,FString Type)
```

[Разбор связанной реализации](symbols-0104.md#sym-103412)

<a id="sym-103430"></a>

## FImportProgressive3D::HandlePreviewInstanceLoad

Plugins/Bridge/Source/MegascansPlugin/Private/AssetImporters/ProgressiveImport3D.h, строка 43 · prototype

```
void FImportProgressive3D::HandlePreviewInstanceLoad(FAssetData PreviewInstanceData,FString AssetID)
```

[Разбор связанной реализации](symbols-0104.md#sym-103413)

<a id="sym-103431"></a>

## FImportProgressive3D::HandleHighAssetLoad

Plugins/Bridge/Source/MegascansPlugin/Private/AssetImporters/ProgressiveImport3D.h, строка 45 · prototype

```
void FImportProgressive3D::HandleHighAssetLoad(FAssetData HighAssetData,FString AssetID,FUAssetMeta AssetMetaData,bool bWaitNaniteConversion=false)
```

[Разбор связанной реализации](symbols-0104.md#sym-103414)

<a id="sym-103432"></a>

## FImportProgressive3D::HandleNormalAssetLoad

Plugins/Bridge/Source/MegascansPlugin/Private/AssetImporters/ProgressiveImport3D.h, строка 47 · prototype

```
void FImportProgressive3D::HandleNormalAssetLoad(FAssetData NormalAssetData,FUAssetMeta AssetMetaData,float LocationOffset)
```

[Разбор связанной реализации](symbols-0104.md#sym-103419)

<a id="sym-103433"></a>

## FImportProgressiveSurfaces::Get

Plugins/Bridge/Source/MegascansPlugin/Private/AssetImporters/ProgressiveImportSurfaces.cpp, строка 33 · function

```
TSharedPtr<FImportProgressiveSurfaces> FImportProgressiveSurfaces::Get()
```

AST · строки 33–40

```
35 Если (!ImportProgressiveSurfacesInst.IsValid())
37   Записывает в ImportProgressiveSurfacesInst значение MakeShareable(new FImportProgressiveSurfaces)
39 Возвращает ImportProgressiveSurfacesInst
```

<a id="sym-103434"></a>

## FImportProgressiveSurfaces::ImportAsset

Plugins/Bridge/Source/MegascansPlugin/Private/AssetImporters/ProgressiveImportSurfaces.cpp, строка 43 · function

```
void FImportProgressiveSurfaces::ImportAsset(TSharedPtr<FJsonObject> AssetImportJson,float LocationOffset,bool bIsNormal)
```

AST · строки 43–201

```
46 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::GetModuleChecked<FAssetRegistryModule>("AssetRegistry");
47 Объявляет — IAssetRegistry& AssetRegistry = AssetRegistryModule.Get();
49 Объявляет — FStreamableManager& Streamable = UAssetManager::GetStreamableManager();
51 Объявляет — TSharedPtr<FUAssetData> ImportData = JsonUtils::ParseUassetJson(AssetImportJson);
56 Объявляет — FUAssetMeta AssetMetaData = AssetUtils::GetAssetMetaData(ImportData->ImportJsonPath);
59 Объявляет — FString DestinationPath = AssetMetaData.assetRootPath;
60 Объявляет — FString DestinationFolder = FPaths::Combine(FPaths::ProjectContentDir(), DestinationPath.Replace(TEXT("/Game/"), TEXT("")));
62 Вызывает CopyUassetFiles(ImportData->FilePaths, DestinationFolder)
64 Если (AssetMetaData.assetType == TEXT("atlas"))
66   Если (bIsNormal)
68     Объявляет — FString InstancePath = AssetMetaData.materialInstances[0].instancePath;
69     Объявляет — FAssetData AssetData = AssetRegistry.GetAssetByObjectPath(FSoftObjectPath(InstancePath));
70     Вызывает FBridgeDragDropHelper::Instance->OnAddProgressiveStageDataDelegate.ExecuteIfBound(AssetData, ImportData->AssetId, "decal-normal", nullptr)
71     Завершает вызов без значения
74   Если (!PreviewDetails.Contains(ImportData->AssetId))
76     Объявляет — TSharedPtr< FProgressiveSurfaces> ProgressiveDetails = MakeShareable(new FProgressiveSurfaces);
77     Вызывает PreviewDetails.Add(ImportData->AssetId, ProgressiveDetails)
80   Если (ImportData->ProgressiveStage == 1)
82     Объявляет — FString InstancePath = AssetMetaData.materialInstances[0].instancePath;
83     Объявляет — FAssetData AssetData = AssetRegistry.GetAssetByObjectPath(FSoftObjectPath(InstancePath));
84     Вызывает FBridgeDragDropHelper::Instance->OnAddProgressiveStageDataDelegate.ExecuteIfBound(AssetData, ImportData->AssetId, TEXT("decal-stage-1"), nullptr)
86   Если (ImportData->ProgressiveStage == 4)
88     Объявляет — FString MInstanceHighPath = AssetMetaData.materialInstances[0].instancePath;
89     Объявляет — FAssetData MInstanceHighData = AssetRegistry.GetAssetByObjectPath(FSoftObjectPath(MInstanceHighPath));
90     Вызывает FBridgeDragDropHelper::Instance->OnAddProgressiveStageDataDelegate.ExecuteIfBound(MInstanceHighData, ImportData->AssetId, TEXT("decal-stage-4"), nullptr)
93   Завершает вызов без значения
96 Если (bIsNormal)
98   Объявляет — FString MInstancePath = AssetMetaData.materialInstances[0].instancePath;
99   Объявляет — FAssetData MInstanceData = AssetRegistry.GetAssetByObjectPath(FSoftObjectPath(MInstancePath));
101   Если (!MInstanceData.IsValid())
101     Завершает вызов без значения
103   Объявляет — FSoftObjectPath ItemToStream = MInstanceData.ToSoftObjectPath();
104   Вызывает Streamable.RequestAsyncLoad(ItemToStream, FStreamableDelegate::CreateRaw(this, &FImportProgressiveSurfaces::HandleNormalMaterialLoad, MInstanceData, AssetMetaData, LocationOffset))
106   Завершает вызов без значения
109 Если (AssetMetaData.assetSubType == TEXT("imperfection") && ImportData->ProgressiveStage == 3)
111   Записывает в ImportData->ProgressiveStage значение 4
114 Если (ImportData->ProgressiveStage != 1 && !PreviewDetails.Contains(ImportData->AssetId))
116   Завершает вызов без значения
119 Если (!PreviewDetails.Contains(ImportData->AssetId) )
121   Объявляет — TSharedPtr< FProgressiveSurfaces> ProgressiveDetails = MakeShareable(new FProgressiveSurfaces);
122   Вызывает PreviewDetails.Add(ImportData->AssetId, ProgressiveDetails)
125 Если (ImportData->ProgressiveStage == 1)
127   Объявляет — FString MInstancePath = AssetMetaData.materialInstances[0].instancePath;
128   Объявляет — FAssetData MInstanceData = AssetRegistry.GetAssetByObjectPath(FSoftObjectPath(MInstancePath));
130   Если (!MInstanceData.IsValid())
132     Записывает в PreviewDetails[ImportData->AssetId]->PreviewInstance значение nullptr
133     Завершает вызов без значения
136   Объявляет — FSoftObjectPath ItemToStream = MInstanceData.ToSoftObjectPath();
138   Вызывает Streamable.RequestAsyncLoad(ItemToStream, FStreamableDelegate::CreateRaw(this, &FImportProgressiveSurfaces::HandlePreviewInstanceLoad, MInstanceData, ImportData->AssetId, LocationOffset))
140 Иначе
140   Если (ImportData->ProgressiveStage == 2)
142     Объявляет — FString TexturePath = TEXT("");
143     Объявляет — FString TextureType = TEXT("");
144     Если (AssetMetaData.assetSubType == TEXT("imperfection"))
146       Записывает в TextureType значение TEXT("roughness")
148     Иначе
150       Записывает в TextureType значение TEXT("albedo")
153     Перебор — for (FTexturesList TextureMeta : AssetMetaData.textureSets)
155       Если (TextureMeta.type == TextureType)
157         Записывает в TexturePath значение TextureMeta.path
161     Объявляет — FAssetData TextureData = AssetRegistry.GetAssetByObjectPath(FSoftObjectPath(TexturePath));
163     Если (!TextureData.IsValid())
163       Завершает вызов без значения
165     Объявляет — FSoftObjectPath ItemToStream = TextureData.ToSoftObjectPath();
166     Вызывает Streamable.RequestAsyncLoad(ItemToStream, FStreamableDelegate::CreateRaw(this, &FImportProgressiveSurfaces::HandlePreviewTextureLoad, TextureData, ImportData->AssetId, TextureType))
169   Иначе
169     Если (ImportData->ProgressiveStage == 3)
171       Объявляет — FString NormalPath = TEXT("");
172       Объявляет — FString TextureType = TEXT("normal");
174       Перебор — for (FTexturesList TextureMeta : AssetMetaData.textureSets)
176         Если (TextureMeta.type == TextureType)
178           Записывает в NormalPath значение TextureMeta.path
182       Объявляет — FAssetData NormalData = AssetRegistry.GetAssetByObjectPath(FSoftObjectPath(NormalPath));
184       Если (!NormalData.IsValid())
184         Завершает вызов без значения
186       Объявляет — FSoftObjectPath ItemToStream = NormalData.ToSoftObjectPath();
187       Вызывает Streamable.RequestAsyncLoad(ItemToStream, FStreamableDelegate::CreateRaw(this, &FImportProgressiveSurfaces::HandlePreviewTextureLoad, NormalData, ImportData->AssetId, TextureType))
190     Иначе
190       Если (ImportData->ProgressiveStage == 4)
192         Объявляет — FString MInstanceHighPath = AssetMetaData.materialInstances[0].instancePath;
193         Объявляет — FAssetData MInstanceHighData = AssetRegistry.GetAssetByObjectPath(FSoftObjectPath(MInstanceHighPath));
195         Если (!MInstanceHighData.IsValid())
195           Завершает вызов без значения
197         Объявляет — FSoftObjectPath ItemToStream = MInstanceHighData.ToSoftObjectPath();
199         Вызывает Streamable.RequestAsyncLoad(ItemToStream, FStreamableDelegate::CreateRaw(this, &FImportProgressiveSurfaces::HandleHighInstanceLoad, MInstanceHighData, ImportData->AssetId, AssetMetaData))
```

<a id="sym-103435"></a>

## FImportProgressiveSurfaces::HandlePreviewTextureLoad

Plugins/Bridge/Source/MegascansPlugin/Private/AssetImporters/ProgressiveImportSurfaces.cpp, строка 203 · function

```
void FImportProgressiveSurfaces::HandlePreviewTextureLoad(FAssetData TextureData,FString AssetID,FString Type)
```

AST · строки 203–213

```
205 Если (!PreviewDetails.Contains(AssetID) || !IsValid(PreviewDetails[AssetID]->PreviewInstance))
207   Завершает вызов без значения
210 Объявляет — UTexture* PreviewTexture = Cast<UTexture>(TextureData.GetAsset());
211 Вызывает UMaterialEditingLibrary::SetMaterialInstanceTextureParameterValue(PreviewDetails[AssetID]->PreviewInstance, FName(*Type), PreviewTexture)
212 Вызывает AssetUtils::SavePackage(PreviewDetails[AssetID]->PreviewInstance)
```

<a id="sym-103436"></a>

## FImportProgressiveSurfaces::HandlePreviewInstanceLoad

Plugins/Bridge/Source/MegascansPlugin/Private/AssetImporters/ProgressiveImportSurfaces.cpp, строка 215 · function

```
void FImportProgressiveSurfaces::HandlePreviewInstanceLoad(FAssetData PreviewInstanceData,FString AssetID,float LocationOffset)
```

AST · строки 215–219

```
217 Записывает в PreviewDetails[AssetID]->PreviewInstance значение Cast<UMaterialInstanceConstant>(PreviewInstanceData.GetAsset())
218 Вызывает SpawnMaterialPreviewActor(AssetID, LocationOffset)
```

<a id="sym-103437"></a>

## FImportProgressiveSurfaces::SpawnMaterialPreviewActor

Plugins/Bridge/Source/MegascansPlugin/Private/AssetImporters/ProgressiveImportSurfaces.cpp, строка 221 · function

```
void FImportProgressiveSurfaces::SpawnMaterialPreviewActor(FString AssetID,float LocationOffset,bool bIsNormal,FAssetData MInstanceData)
```

AST · строки 221–274

```
223 Объявляет — const UMegascansSettings* MegascansSettings = GetDefault<UMegascansSettings>();
225 Если (MegascansSettings->bApplyToSelection)
227   Если (bIsNormal)
229     Вызывает FMaterialUtils::ApplyMaterialToSelection(MInstanceData.GetPackage()->GetPathName())
232   Иначе
234     Записывает в PreviewDetails[AssetID]->ActorsInLevel значение FMaterialUtils::ApplyMaterialToSelection(PreviewDetails[AssetID]->PreviewInstance->GetPathName())
237   Завершает вызов без значения
241 Если (!FBridgeDragDropHelper::Instance->SurfaceToActorMap.Contains(AssetID))
241   Завершает вызов без значения
243 Объявляет — FViewport* ActiveViewport = GEditor->GetActiveViewport();
244 Объявляет — FEditorViewportClient* EditorViewClient = (FEditorViewportClient*)ActiveViewport->GetClient();
246 Объявляет — AStaticMeshActor* SMActor = Cast<AStaticMeshActor>(FBridgeDragDropHelper::Instance->SurfaceToActorMap[AssetID]);
248 Если (bIsNormal)
250   Объявляет — UMaterialInstanceConstant* MInstance = Cast<UMaterialInstanceConstant>(MInstanceData.GetAsset());
251   Если (SMActor != nullptr)
253     Вызывает SMActor->GetStaticMeshComponent()->SetMaterial(0, MInstance)
256 Иначе
258   Если (SMActor != nullptr)
260     Вызывает SMActor->GetStaticMeshComponent()->SetMaterial(0, CastChecked<UMaterialInterface>(PreviewDetails[AssetID]->PreviewInstance))
264 Если (bIsNormal)
266   Завершает вызов без значения
269 Если (PreviewDetails.Contains(AssetID))
271   Вызывает PreviewDetails[AssetID]->ActorsInLevel.Add(SMActor)
```

<a id="sym-103438"></a>

## FImportProgressiveSurfaces::HandleHighInstanceLoad

Plugins/Bridge/Source/MegascansPlugin/Private/AssetImporters/ProgressiveImportSurfaces.cpp, строка 276 · function

```
void FImportProgressiveSurfaces::HandleHighInstanceLoad(FAssetData HighInstanceData,FString AssetID,FUAssetMeta AssetMetaData)
```

AST · строки 276–313

```
278 Вызывает AssetUtils::ConvertToVT(AssetMetaData)
281 Если (FMaterialUtils::ShouldOverrideMaterial(AssetMetaData.assetType))
283   Вызывает AssetUtils::DeleteAsset(AssetMetaData.materialInstances[0].instancePath)
284   Объявляет — UMaterialInstanceConstant* OverridenInstance = FMaterialUtils::CreateMaterialOverride(AssetMetaData);
285   Вызывает FMaterialUtils::ApplyMaterialInstance(AssetMetaData, OverridenInstance)
287 Иначе
287   Если (AssetUtils::IsVTEnabled() && AssetMetaData.assetType != TEXT("3dplant"))
289     Объявляет — UMaterialInstanceConstant* OverridenInstance = FMaterialUtils::CreateMaterialOverride(AssetMetaData);
290     Вызывает FMaterialUtils::ApplyMaterialInstance(AssetMetaData, OverridenInstance)
293 Если (!PreviewDetails.Contains(AssetID))
293   Завершает вызов без значения
294 Если (PreviewDetails[AssetID]->ActorsInLevel.Num() == 0)
296   Вызывает PreviewDetails.Remove(AssetID)
297   Завершает вызов без значения
300 Перебор — for (AStaticMeshActor* UsedActor : PreviewDetails[AssetID]->ActorsInLevel)
302   Если (!IsValid(UsedActor))
302     Переходит к следующей итерации — continue;
303   Если (!IsValid(UsedActor->GetStaticMeshComponent()))
303     Переходит к следующей итерации — continue;
304   Если (!UsedActor)
304     Переходит к следующей итерации — continue;
305   Если (UsedActor == nullptr)
305     Переходит к следующей итерации — continue;
307   Вызывает AssetUtils::ManageImportSettings(AssetMetaData)
310   Вызывает UsedActor->GetStaticMeshComponent()->SetMaterial(0, CastChecked<UMaterialInterface>(HighInstanceData.GetAsset()))
312 Вызывает PreviewDetails.Remove(AssetID)
```

<a id="sym-103439"></a>

## FImportProgressiveSurfaces::HandleNormalMaterialLoad

Plugins/Bridge/Source/MegascansPlugin/Private/AssetImporters/ProgressiveImportSurfaces.cpp, строка 317 · function

```
void FImportProgressiveSurfaces::HandleNormalMaterialLoad(FAssetData AssetInstanceData,FUAssetMeta AssetMetaData,float LocationOffset)
```

AST · строки 317–343

```
319 Если (FMaterialUtils::ShouldOverrideMaterial(AssetMetaData.assetType))
321   Вызывает AssetUtils::DeleteAsset(AssetMetaData.materialInstances[0].instancePath)
322   Объявляет — UMaterialInstanceConstant* OverridenInstance = FMaterialUtils::CreateMaterialOverride(AssetMetaData);
324   Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::GetModuleChecked<FAssetRegistryModule>("AssetRegistry");
325   Объявляет — IAssetRegistry& AssetRegistry = AssetRegistryModule.Get();
326   Объявляет — FAssetData OverridenInstanceData = AssetRegistry.GetAssetByObjectPath(FSoftObjectPath(OverridenInstance));
327   Вызывает SpawnMaterialPreviewActor(AssetMetaData.assetID, LocationOffset, true, OverridenInstanceData)
328   Завершает вызов без значения
334 Если (FBridgeDragDropHelper::Instance->SurfaceToActorMap.Contains(AssetMetaData.assetID))
336   Объявляет — UMaterialInstanceConstant* MInstance = Cast<UMaterialInstanceConstant>(AssetInstanceData.GetAsset());
337   Объявляет — AStaticMeshActor* Actor = Cast<AStaticMeshActor>(FBridgeDragDropHelper::Instance->SurfaceToActorMap[AssetMetaData.assetID]);
338   Если (Actor != nullptr)
340     Вызывает Actor->GetStaticMeshComponent()->SetMaterial(0, MInstance)
```

<a id="sym-103440"></a>

## FImportProgressiveSurfaces::FImportProgressiveSurfaces

Plugins/Bridge/Source/MegascansPlugin/Private/AssetImporters/ProgressiveImportSurfaces.h, строка 22 · prototype

```
FImportProgressiveSurfaces::FImportProgressiveSurfaces()
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-103441"></a>

## FImportProgressiveSurfaces::SpawnMaterialPreviewActor

Plugins/Bridge/Source/MegascansPlugin/Private/AssetImporters/ProgressiveImportSurfaces.h, строка 26 · prototype

```
void FImportProgressiveSurfaces::SpawnMaterialPreviewActor(FString AssetID,float LocationOffset,bool bIsNormal=false,FAssetData MInstanceData=NULL)
```

[Разбор связанной реализации](symbols-0104.md#sym-103437)

<a id="sym-103442"></a>

## FImportProgressiveSurfaces::Get

Plugins/Bridge/Source/MegascansPlugin/Private/AssetImporters/ProgressiveImportSurfaces.h, строка 30 · prototype

```
TSharedPtr<FImportProgressiveSurfaces> FImportProgressiveSurfaces::Get()
```

[Разбор связанной реализации](symbols-0104.md#sym-103433)

<a id="sym-103443"></a>

## FImportProgressiveSurfaces::ImportAsset

Plugins/Bridge/Source/MegascansPlugin/Private/AssetImporters/ProgressiveImportSurfaces.h, строка 31 · prototype

```
void FImportProgressiveSurfaces::ImportAsset(TSharedPtr<FJsonObject> AssetImportJson,float LocationOffset,bool bIsNormal=false)
```

[Разбор связанной реализации](symbols-0104.md#sym-103434)

<a id="sym-103444"></a>

## FImportProgressiveSurfaces::HandlePreviewInstanceLoad

Plugins/Bridge/Source/MegascansPlugin/Private/AssetImporters/ProgressiveImportSurfaces.h, строка 33 · prototype

```
void FImportProgressiveSurfaces::HandlePreviewInstanceLoad(FAssetData PreviewInstanceData,FString AssetID,float LocationOffset)
```

[Разбор связанной реализации](symbols-0104.md#sym-103436)

<a id="sym-103445"></a>

## FImportProgressiveSurfaces::HandlePreviewTextureLoad

Plugins/Bridge/Source/MegascansPlugin/Private/AssetImporters/ProgressiveImportSurfaces.h, строка 34 · prototype

```
void FImportProgressiveSurfaces::HandlePreviewTextureLoad(FAssetData TextureData,FString AssetID,FString Type)
```

[Разбор связанной реализации](symbols-0104.md#sym-103435)

<a id="sym-103446"></a>

## FImportProgressiveSurfaces::HandleHighInstanceLoad

Plugins/Bridge/Source/MegascansPlugin/Private/AssetImporters/ProgressiveImportSurfaces.h, строка 36 · prototype

```
void FImportProgressiveSurfaces::HandleHighInstanceLoad(FAssetData HighInstanceData,FString AssetID,FUAssetMeta AssetMetaData)
```

[Разбор связанной реализации](symbols-0104.md#sym-103438)

<a id="sym-103447"></a>

## FImportProgressiveSurfaces::HandleNormalMaterialLoad

Plugins/Bridge/Source/MegascansPlugin/Private/AssetImporters/ProgressiveImportSurfaces.h, строка 38 · prototype

```
void FImportProgressiveSurfaces::HandleNormalMaterialLoad(FAssetData AssetInstanceData,FUAssetMeta AssetMetaData,float LocationOffset)
```

[Разбор связанной реализации](symbols-0104.md#sym-103439)

<a id="sym-103448"></a>

## FImportUAssetNormal::Get

Plugins/Bridge/Source/MegascansPlugin/Private/AssetImporters/UAssetNormalImport.cpp, строка 13 · function

```
TSharedPtr<FImportUAssetNormal> FImportUAssetNormal::Get()
```

AST · строки 13–20

```
15 Если (!ImportUassetNormalInst.IsValid())
17   Записывает в ImportUassetNormalInst значение MakeShareable(new FImportUAssetNormal)
19 Возвращает ImportUassetNormalInst
```

<a id="sym-103449"></a>

## FImportUAssetNormal::ImportAsset

Plugins/Bridge/Source/MegascansPlugin/Private/AssetImporters/UAssetNormalImport.cpp, строка 22 · function

```
void FImportUAssetNormal::ImportAsset(TSharedPtr<FJsonObject> AssetImportJson)
```

AST · строки 22–91

```
25 Объявляет — FUAssetMeta AssetMetaData = AssetUtils::GetAssetMetaData(AssetImportJson->GetStringField(TEXT("importJson")));
27 Объявляет — TArray<FString> AssetPaths;
29 Объявляет — FString AssetId = AssetImportJson->GetStringField(TEXT("assetId"));
30 Объявляет — TArray<TSharedPtr<FJsonValue>> FilePathsArray = AssetImportJson->GetArrayField(TEXT("assetPaths"));
32 Перебор — for (TSharedPtr<FJsonValue> FilePath : FilePathsArray)
34   Вызывает AssetPaths.Add(FilePath->AsString())
38 Объявляет — FString DestinationPath = AssetMetaData.assetRootPath;
39 Объявляет — FString DestinationFolder = FPaths::Combine(FPaths::ProjectContentDir(), DestinationPath.Replace(TEXT("/Game/"), TEXT("")));
45 Если (AssetMetaData.assetType == TEXT("3dplant"))
47   Вызывает CopyUassetFilesPlants(AssetPaths, DestinationFolder, AssetMetaData.assetTier)
49 Иначе
51   Вызывает CopyUassetFiles(AssetPaths, DestinationFolder)
54 Если (AssetMetaData.assetType != TEXT("3dplant"))
56   Вызывает AssetUtils::ConvertToVT(AssetMetaData)
59 Если (FMaterialUtils::ShouldOverrideMaterial(AssetMetaData.assetType))
62   Объявляет — UMaterialInstanceConstant* OverridenInstance = FMaterialUtils::CreateMaterialOverride(AssetMetaData);
63   Вызывает FMaterialUtils::ApplyMaterialInstance(AssetMetaData, OverridenInstance)
65 Иначе
65   Если (AssetUtils::IsVTEnabled() && AssetMetaData.assetType != TEXT("3dplant"))
67     Объявляет — UMaterialInstanceConstant* OverridenInstance = FMaterialUtils::CreateMaterialOverride(AssetMetaData);
68     Вызывает FMaterialUtils::ApplyMaterialInstance(AssetMetaData, OverridenInstance)
71 Вызывает AssetUtils::SyncFolder(AssetMetaData.assetRootPath)
73 Объявляет — FString AssetPath = TEXT("");
74 Если (AssetMetaData.assetType == TEXT("3dplant") || AssetMetaData.assetType == TEXT("3d"))
76   Записывает в AssetPath значение AssetMetaData.meshList[0].path
78 Иначе
80   Записывает в AssetPath значение AssetMetaData.materialInstances[0].instancePath
82 Если (AssetPath != TEXT(""))
84   Вызывает AssetUtils::RegisterAsset(AssetPath)
87 Вызывает AssetUtils::ManageImportSettings(AssetMetaData)
88 Вызывает AssetUtils::FocusOnSelected(DestinationPath)
```

<a id="sym-103450"></a>

## FImportUAssetNormal::FImportUAssetNormal

Plugins/Bridge/Source/MegascansPlugin/Private/AssetImporters/UAssetNormalImport.h, строка 15 · prototype

```
FImportUAssetNormal::FImportUAssetNormal()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-103451"></a>

## FImportUAssetNormal::Get

Plugins/Bridge/Source/MegascansPlugin/Private/AssetImporters/UAssetNormalImport.h, строка 19 · prototype

```
TSharedPtr<FImportUAssetNormal> FImportUAssetNormal::Get()
```

[Разбор связанной реализации](symbols-0104.md#sym-103448)

<a id="sym-103452"></a>

## FImportUAssetNormal::ImportAsset

Plugins/Bridge/Source/MegascansPlugin/Private/AssetImporters/UAssetNormalImport.h, строка 20 · prototype

```
void FImportUAssetNormal::ImportAsset(TSharedPtr<FJsonObject> AssetImportJson)
```

[Разбор связанной реализации](symbols-0104.md#sym-103449)

<a id="sym-103453"></a>

## FAssetsImportController::Get

Plugins/Bridge/Source/MegascansPlugin/Private/AssetsImportController.cpp, строка 19 · function

```
TSharedPtr<FAssetsImportController> FAssetsImportController::Get()
```

AST · строки 19–26

```
21 Если (!AssetsImportController.IsValid())
23   Записывает в AssetsImportController значение MakeShareable(new FAssetsImportController)
25 Возвращает AssetsImportController
```

<a id="sym-103454"></a>

## FAssetsImportController::DataReceived

Plugins/Bridge/Source/MegascansPlugin/Private/AssetsImportController.cpp, строка 28 · function

```
void FAssetsImportController::DataReceived(const FString DataFromBridge)
```

AST · строки 28–132

```
30 Объявляет — using namespace UE::MetaHuman;
32 Объявляет — static const FString NormalExportMode = TEXT("normal");
33 Объявляет — static const FString NormalDragExportMode = TEXT("normal_drag");
34 Объявляет — static const FString ProgressiveExportMode = TEXT("progressive");
36 Объявляет — float LocationOffset = 0.0f;
37 Объявляет — TSharedPtr<FJsonObject> ImportDataObject = DeserializeJson(DataFromBridge);
38 Объявляет — const TArray<TSharedPtr<FJsonValue>>& AssetsImportDataArray = ImportDataObject->GetArrayField(TEXT("exportPayload"));
41 Объявляет — TSet<FString> BatchImportCharacters;
42 Перебор — for (const TSharedPtr<FJsonValue>& AssetJson : AssetsImportDataArray)
44   Объявляет — EAssetImportType ImportType = JsonUtils::GetImportType(AssetJson->AsObject());
45   Если (ImportType == EAssetImportType::DHI_CHARACTER)
47     Вызывает BatchImportCharacters.Add(AssetJson->AsObject()->GetStringField(TEXT("folderName")))
51 Перебор — for (const TSharedPtr<FJsonValue>& AssetJson : AssetsImportDataArray)
53   Объявляет — const EAssetImportType ImportType = JsonUtils::GetImportType(AssetJson->AsObject());
54   Объявляет — const FString ExportMode = AssetJson->AsObject()->GetStringField(TEXT("exportMode"));
56   Если (ImportType == EAssetImportType::MEGASCANS_UASSET)
58     Объявляет — const FString AssetType = AssetJson->AsObject()->GetStringField(TEXT("assetType"));
59     Вызывает CopyMSPresets()
62     Если (ExportMode == NormalExportMode)
64       Вызывает FImportUAssetNormal::Get()->ImportAsset(AssetJson->AsObject())
66     Иначе
66       Если (ExportMode == ProgressiveExportMode || ExportMode == NormalDragExportMode)
68         Объявляет — bool bIsNormal = (ExportMode == TEXT("normal_drag")) ? true : false;
70         Если (AssetType == TEXT("3d") || AssetType == TEXT("3dplant"))
72           Вызывает FImportProgressive3D::Get()->ImportAsset(AssetJson->AsObject(), LocationOffset, bIsNormal)
75         Иначе
75           Если (AssetType == TEXT("surface") || AssetType == TEXT("atlas"))
77             Вызывает FImportProgressiveSurfaces::Get()->ImportAsset(AssetJson->AsObject(), LocationOffset, bIsNormal)
80         Если (AssetJson->AsObject()->GetIntegerField(TEXT("progressiveStage")) == 1 || bIsNormal)
82           Обновляет LocationOffset операцией += с 200
86   Иначе
86     Если (ImportType == EAssetImportType::DHI_CHARACTER)
88       Объявляет — const TSharedPtr<FJsonObject>& AssetJsonObject = AssetJson->AsObject();
89       Если (ExportMode == ProgressiveExportMode)
92         Завершает вызов без значения
95       Объявляет — const FString CharacterName = AssetJsonObject->GetStringField(TEXT("folderName"));
98       Объявляет — bool bIsBulkExported = BatchImportCharacters.Num() > 1;
99       Вызывает AssetJsonObject->TryGetBoolField(TEXT("isBulkExported"), bIsBulkExported)
101       Объявляет — FMetaHumanImportDescription AssetImportDescription = { FPaths::Combine(AssetJsonObject->GetStringField(TEXT("characterPath")), CharacterName), AssetJsonObject->GetStringField(TEXT("commonPath")), CharacterName, AssetJsonObject->GetStringField(TEXT("id")), bIsBulkExported };
109       Объявляет — const TArray<TSharedPtr<FJsonValue>>* AvailableMetahumans;
110       Если (ImportDataObject->TryGetArrayField(TEXT("availableMetahumans"), AvailableMetahumans))
112         Перебор — for (const TSharedPtr<FJsonValue>& Entry : *AvailableMetahumans)
114           Объявляет — TSharedPtr<FJsonObject> EntryJsonObject = Entry->AsObject();
117           Объявляет — bool bIsLegacy = false;
118           Вызывает EntryJsonObject->TryGetBoolField(TEXT("isLegacy"), bIsLegacy)
120           Вызывает AssetImportDescription.AccountMetaHumans.Emplace(FQuixelAccountMetaHumanEntry{ EntryJsonObject->GetStringField(TEXT("name")), EntryJsonObject->GetStringField(TEXT("id")), bIsLegacy, EntryJsonObject->GetStringField(TEXT("version")), })
129       Вызывает FMetaHumanProjectUtilities::ImportMetaHuman(AssetImportDescription)
```

<a id="sym-103455"></a>

## FBridgeDragDropHelper::Initialize

Plugins/Bridge/Source/MegascansPlugin/Private/BridgeDragDropHelper.cpp, строка 6 · function

```
void FBridgeDragDropHelper::Initialize()
```

AST · строки 6–12

```
8 Если (!Instance.IsValid())
10   Записывает в Instance значение MakeShareable(new FBridgeDragDropHelperImpl)
```

<a id="sym-103456"></a>

## FBridgeDragDropHelperImpl::SetOnAddProgressiveStageData

Plugins/Bridge/Source/MegascansPlugin/Private/BridgeDragDropHelper.cpp, строка 14 · function

```
void FBridgeDragDropHelperImpl::SetOnAddProgressiveStageData(FOnAddProgressiveStageDataCallbackInternal InDelegate)
```

Выполняет присваивание OnAddProgressiveStageDataDelegate из InDelegate. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 14–17

```
16 Записывает в OnAddProgressiveStageDataDelegate значение InDelegate
```

<a id="sym-103457"></a>

## FBridgeDragDrop::Initialize

Plugins/Bridge/Source/MegascansPlugin/Private/BridgeDragDropUtils.cpp, строка 6 · function

```
void FBridgeDragDrop::Initialize()
```

AST · строки 6–12

```
8 Если (!Instance.IsValid())
10   Записывает в Instance значение MakeShareable(new FBridgeDragDropImpl)
```

<a id="sym-103458"></a>

## FBridgeDragDropImpl::SetOnAddProgressiveStageData

Plugins/Bridge/Source/MegascansPlugin/Private/BridgeDragDropUtils.cpp, строка 14 · function

```
void FBridgeDragDropImpl::SetOnAddProgressiveStageData(FOnAddProgressiveStageDataCallback InDelegate)
```

Выполняет присваивание OnAddProgressiveStageDataDelegate из InDelegate. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 14–17

```
16 Записывает в OnAddProgressiveStageDataDelegate значение InDelegate
```

<a id="sym-103459"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Bridge/Source/MegascansPlugin/Private/MSAssetImportData.h, строка 5 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(MSLiveLinkLog,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-103460"></a>

## FQMSLiveLinkModule::StartupModule

Plugins/Bridge/Source/MegascansPlugin/Private/MegascansLiveLinkModule.cpp, строка 18 · function

```
void FQMSLiveLinkModule::StartupModule()
```

AST · строки 18–34

```
20 Если (SocketListener == NULL)
22   Записывает в SocketListener значение new FTCPServer()
25 Вызывает FBridgeDragDropHelper::Initialize()
27 Объявляет — auto& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
28 Вызывает PropertyModule.RegisterCustomClassLayout( "MaterialBlendSettings", FOnGetDetailCustomizationInstance::CreateStatic(&BlendSettingsCustomization::MakeInstance) )
32 Вызывает PropertyModule.NotifyCustomizationModuleChanged()
```

<a id="sym-103461"></a>

## FQMSLiveLinkModule::ShutdownModule

Plugins/Bridge/Source/MegascansPlugin/Private/MegascansLiveLinkModule.cpp, строка 36 · function

```
void FQMSLiveLinkModule::ShutdownModule()
```

AST · строки 36–49

```
38 Если (SocketListener != nullptr)
40   Вызывает SocketListener->Exit()
41   Операция — delete SocketListener
44 Если (FModuleManager::Get().IsModuleLoaded("PropertyEditor"))
46   Объявляет — auto& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
47   Вызывает PropertyModule.UnregisterCustomClassLayout("MaterialBlendSettings")
```

<a id="sym-103462"></a>

## IMPLEMENT_MODULE

Plugins/Bridge/Source/MegascansPlugin/Private/MegascansLiveLinkModule.cpp, строка 53 · prototype

```
IMPLEMENT_MODULE(FQMSLiveLinkModule,MegascansPlugin)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-103463"></a>

## FDeferredPackageImporter::FDeferredPackageImporter

Plugins/Bridge/Source/MegascansPlugin/Private/TCPServer.cpp, строка 16 · function

```
FDeferredPackageImporter::FDeferredPackageImporter()
```

AST · строки 16–16

```
16 Пустое тело функции.
```

<a id="sym-103464"></a>

## FDeferredPackageImporter::~FDeferredPackageImporter

Plugins/Bridge/Source/MegascansPlugin/Private/TCPServer.cpp, строка 17 · function

```
FDeferredPackageImporter::~FDeferredPackageImporter()
```

AST · строки 17–17

```
17 Пустое тело функции.
```

<a id="sym-103465"></a>

## FDeferredPackageImporter::GetStatId

Plugins/Bridge/Source/MegascansPlugin/Private/TCPServer.cpp, строка 18 · function

```
TStatId FDeferredPackageImporter::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами DeferredPackageImporter, STATGROUP_Tickables. Сам вызов записан как отдельная инструкция.

AST · строки 18–18

```
18 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(DeferredPackageImporter, STATGROUP_Tickables)
```

<a id="sym-103466"></a>

## FDeferredPackageImporter::GetTickableTickType

Plugins/Bridge/Source/MegascansPlugin/Private/TCPServer.cpp, строка 19 · function

```
ETickableTickType FDeferredPackageImporter::GetTickableTickType() const
```

AST · строки 19–19

```
19 Возвращает ETickableTickType::Always
```

<a id="sym-103467"></a>

## FDeferredPackageImporter::Tick

Plugins/Bridge/Source/MegascansPlugin/Private/TCPServer.cpp, строка 21 · function

```
void FDeferredPackageImporter::Tick(float DeltaTime)
```

AST · строки 21–38

```
24 Если (IsGarbageCollecting() || UE::IsSavingPackage())
26   Завершает вызов без значения
29 Если (FTCPServer::ImportQueue.IsEmpty())
31   Завершает вызов без значения
34 Объявляет — FString ImportData;
35 Вызывает FTCPServer::ImportQueue.Dequeue(ImportData)
37 Вызывает FAssetsImportController::Get()->DataReceived(ImportData)
```

<a id="sym-103468"></a>

## FTCPServer::FTCPServer

Plugins/Bridge/Source/MegascansPlugin/Private/TCPServer.cpp, строка 41 · function

```
FTCPServer::FTCPServer()
```

AST · строки 41–47

```
43 Объявляет — FThreadSafeCounter WorkerCounter;
44 Объявляет — FString ThreadName(FString::Printf(TEXT("MegascansPlugin%i"), WorkerCounter.Increment()));
45 Записывает в ClientThread значение FRunnableThread::Create(this, *ThreadName, 8 * 1024, TPri_Normal)
46 Объявляет — static FDeferredPackageImporter PackageImporter;
```

<a id="sym-103469"></a>

## FTCPServer::~FTCPServer

Plugins/Bridge/Source/MegascansPlugin/Private/TCPServer.cpp, строка 49 · function

```
FTCPServer::~FTCPServer()
```

AST · строки 49–58

```
51 Вызывает Stop()
53 Если (ClientThread != NULL)
55   Вызывает ClientThread->Kill(true)
56   Операция — delete ClientThread
```

<a id="sym-103470"></a>

## FTCPServer::Init

Plugins/Bridge/Source/MegascansPlugin/Private/TCPServer.cpp, строка 60 · function

```
bool FTCPServer::Init()
```

AST · строки 60–64

```
62 Записывает в Stopping значение false
63 Возвращает true
```

<a id="sym-103471"></a>

## FTCPServer::Run

Plugins/Bridge/Source/MegascansPlugin/Private/TCPServer.cpp, строка 66 · function

```
uint32 FTCPServer::Run()
```

AST · строки 66–74

```
73 Возвращает 0
```

<a id="sym-103472"></a>

## FTCPServer::HandleListenerConnectionAccepted

Plugins/Bridge/Source/MegascansPlugin/Private/TCPServer.cpp, строка 98 · function

```
bool FTCPServer::HandleListenerConnectionAccepted(class FSocket * ClientSocket,const FIPv4Endpoint & ClientEndpoint)
```

AST · строки 98–104

```
102 Вызывает PendingClients.Enqueue(ClientSocket)
103 Возвращает true
```

<a id="sym-103473"></a>

## FMaterialBlend::Get

Plugins/Bridge/Source/MegascansPlugin/Private/Tools/BlendMaterials.cpp, строка 30 · function

```
TSharedPtr<FMaterialBlend> FMaterialBlend::Get()
```

AST · строки 30–38

```
32 Если (!MaterialBlendInst.IsValid())
35   Записывает в MaterialBlendInst значение MakeShareable(new FMaterialBlend)
37 Возвращает MaterialBlendInst
```

<a id="sym-103474"></a>

## FMaterialBlend::BlendSelectedMaterials

Plugins/Bridge/Source/MegascansPlugin/Private/Tools/BlendMaterials.cpp, строка 40 · function

```
void FMaterialBlend::BlendSelectedMaterials()
```

AST · строки 40–115

```
44 Объявляет — const UMaterialBlendSettings *BlendSettings = GetDefault<UMaterialBlendSettings>();
46 Объявляет — TArray<UMaterialInstanceConstant*> SelectedMaterialInstances = AssetUtils::GetSelectedAssets(FTopLevelAssetPath(TEXT("/Script/Engine"), TEXT("MaterialInstanceConstant")));
48 Если (SelectedMaterialInstances.Num() < 2)
50   Вызывает FMessageDialog::Open(EAppMsgType::Ok, FText(FText::FromString("Select two or more material instances to perform this operation.")))
51   Завершает вызов без значения
53 Если (SelectedMaterialInstances.Num() > 3)
55   Вызывает FMessageDialog::Open(EAppMsgType::Ok, FText(FText::FromString("Current Material Blending setup doesn't support more than 3 material instances.")))
56   Завершает вызов без значения
60 Если (MasterMaterialPath == TEXT(""))
62   Вызывает FMessageDialog::Open(EAppMsgType::Ok, FText(FText::FromString("Master Material for blending was not found. Cancelling operation.")))
63   Завершает вызов без значения
67 Объявляет — FString BlendInstanceName;
68 Объявляет — FString BlendDestinationPath;
70 Если (BlendSettings->BlendedMaterialName != TEXT(""))
72   Записывает в BlendInstanceName значение BlendSettings->BlendedMaterialName
75 Если (BlendSettings->BlendedMaterialPath.Path != "")
77   Записывает в BlendDestinationPath значение BlendSettings->BlendedMaterialPath.Path
80 Если (!FPackageName::IsValidObjectPath(FPaths::Combine(BlendDestinationPath, BlendInstanceName)))
82   Записывает в BlendInstanceName значение DBlendInstanceName
83   Записывает в BlendDestinationPath значение DBlendDestinationPath
87 Если (UEditorAssetLibrary::DoesAssetExist(FPaths::Combine(BlendDestinationPath, BlendInstanceName)))
89   Вызывает FMessageDialog::Open(EAppMsgType::Ok, FText(FText::FromString("A Blend material with same name already exists. Please choose a different name.")))
90   Завершает вызов без значения
93 Объявляет — UMaterialInstanceConstant *InstancedBlendMaterial = FMaterialUtils::CreateInstanceMaterial(MasterMaterialPath, BlendDestinationPath, BlendInstanceName);
95 Если (InstancedBlendMaterial == nullptr)
97   Вызывает FMessageDialog::Open(EAppMsgType::Ok, FText(FText::FromString("An error ocurred while creating Blend material.")))
98   Завершает вызов без значения
101 Объявляет — auto BlendSetIt = BlendSets.CreateConstIterator();
102 Перебор — for (UMaterialInstanceConstant *SelectedInstance : SelectedMaterialInstances)
104   Перебор — for (FString MapType : SupportedMapTypes)
106     Объявляет — UTexture *PluggedMap = UMaterialEditingLibrary::GetMaterialInstanceTextureParameterValue(SelectedInstance, FName(*MapType));
107     Если (PluggedMap)
109       Объявляет — FName TargetParameterName = *(*BlendSetIt + TEXT(" Layer ") + MapType + TEXT(" Map"));
110       Вызывает UMaterialEditingLibrary::SetMaterialInstanceTextureParameterValue(InstancedBlendMaterial, TargetParameterName, PluggedMap)
113   Операция — ++BlendSetIt
```

<a id="sym-103475"></a>

## FMaterialBlend::ValidateSelectedAssets

Plugins/Bridge/Source/MegascansPlugin/Private/Tools/BlendMaterials.cpp, строка 117 · function

```
bool FMaterialBlend::ValidateSelectedAssets(TArray<FString> SelectedMaterials,FString & Failure)
```

AST · строки 117–123

```
119 Перебор — for (FString MaterialPath : SelectedMaterials)
122 Возвращает false
```

<a id="sym-103476"></a>

## FMaterialBlend::HandleTextureLoading

Plugins/Bridge/Source/MegascansPlugin/Private/Tools/BlendMaterials.cpp, строка 125 · function

```
void FMaterialBlend::HandleTextureLoading(FAssetData TextureData)
```

AST · строки 125–136

```
127 Объявляет — UTexture *TextureAsset = Cast<UTexture>(TextureData.GetAsset());
128 Вызывает check( TextureAsset != nullptr )
129 Если ( ! TextureAsset->VirtualTextureStreaming )
131   Вызывает TextureAsset->PreEditChange(nullptr)
132   Записывает в TextureAsset->VirtualTextureStreaming значение 1
134 Вызывает TextureAsset->SetFlags(RF_Standalone)
135 Вызывает TextureAsset->PostEditChange()
```

<a id="sym-103477"></a>

## FMaterialBlend::ConvertToVirtualTextures

Plugins/Bridge/Source/MegascansPlugin/Private/Tools/BlendMaterials.cpp, строка 138 · function

```
void FMaterialBlend::ConvertToVirtualTextures(FUAssetMeta AssetMetaData)
```

AST · строки 138–155

```
141 Объявляет — IAssetRegistry &AssetRegistry = FModuleManager::GetModuleChecked<FAssetRegistryModule>("AssetRegistry").Get();
143 Объявляет — FStreamableManager &Streamable = UAssetManager::GetStreamableManager();
145 Перебор — for (FTexturesList TextureMeta : AssetMetaData.textureSets)
147   Объявляет — FAssetData TextureData = AssetRegistry.GetAssetByObjectPath(FSoftObjectPath(TextureMeta.path));
149   Если (!TextureData.IsValid())
150     Завершает вызов без значения
152   Объявляет — FSoftObjectPath ItemToStream = TextureData.ToSoftObjectPath();
153   Вызывает Streamable.RequestAsyncLoad(ItemToStream, FStreamableDelegate::CreateRaw(this, &FMaterialBlend::HandleTextureLoading, TextureData))
```

<a id="sym-103478"></a>

## FMaterialBlend::FMaterialBlend

Plugins/Bridge/Source/MegascansPlugin/Private/Tools/BlendMaterials.h, строка 12 · prototype

```
FMaterialBlend::FMaterialBlend()
```

Явное объявление · строки 12–12

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-103479"></a>

## FMaterialBlend::ValidateSelectedAssets

Plugins/Bridge/Source/MegascansPlugin/Private/Tools/BlendMaterials.h, строка 23 · prototype

```
bool FMaterialBlend::ValidateSelectedAssets(TArray<FString> SelectedMaterials,FString & Failure)
```

[Разбор связанной реализации](symbols-0104.md#sym-103475)

<a id="sym-103480"></a>

## FMaterialBlend::HandleTextureLoading

Plugins/Bridge/Source/MegascansPlugin/Private/Tools/BlendMaterials.h, строка 26 · prototype

```
void FMaterialBlend::HandleTextureLoading(FAssetData TextureData)
```

[Разбор связанной реализации](symbols-0104.md#sym-103476)

<a id="sym-103481"></a>

## FMaterialBlend::Get

Plugins/Bridge/Source/MegascansPlugin/Private/Tools/BlendMaterials.h, строка 31 · prototype

```
TSharedPtr<FMaterialBlend> FMaterialBlend::Get()
```

[Разбор связанной реализации](symbols-0104.md#sym-103473)

<a id="sym-103482"></a>

## FMaterialBlend::BlendSelectedMaterials

Plugins/Bridge/Source/MegascansPlugin/Private/Tools/BlendMaterials.h, строка 32 · prototype

```
void FMaterialBlend::BlendSelectedMaterials()
```

[Разбор связанной реализации](symbols-0104.md#sym-103474)

<a id="sym-103483"></a>

## FMaterialBlend::ConvertToVirtualTextures

Plugins/Bridge/Source/MegascansPlugin/Private/Tools/BlendMaterials.h, строка 34 · prototype

```
void FMaterialBlend::ConvertToVirtualTextures(FUAssetMeta AssetMetaData)
```

[Разбор связанной реализации](symbols-0104.md#sym-103477)

<a id="sym-103484"></a>

## UMegascansSettings::UMegascansSettings

Plugins/Bridge/Source/MegascansPlugin/Private/UI/MSSettings.cpp, строка 9 · function

```
UMegascansSettings::UMegascansSettings(const FObjectInitializer & ObjectInitializer)
```

AST · строки 9–14

```
10 Инициализирует — : Super(ObjectInitializer) , bCreateFoliage(true), bApplyToSelection(false)
12 Пустое тело функции.
```

<a id="sym-103485"></a>

## UMaterialBlendSettings::UMaterialBlendSettings

Plugins/Bridge/Source/MegascansPlugin/Private/UI/MSSettings.cpp, строка 17 · function

```
UMaterialBlendSettings::UMaterialBlendSettings(const FObjectInitializer & ObjectInitializer)
```

AST · строки 17–22

```
18 Инициализирует — : Super(ObjectInitializer), BlendedMaterialName(TEXT("BlendMaterial"))
21 Записывает в BlendedMaterialPath.Path значение TEXT("/Game/BlendMaterials")
```

<a id="sym-103486"></a>

## UMaterialAssetSettings::UMaterialAssetSettings

Plugins/Bridge/Source/MegascansPlugin/Private/UI/MSSettings.cpp, строка 24 · function

```
UMaterialAssetSettings::UMaterialAssetSettings(const FObjectInitializer & ObjectInitializer)
```

AST · строки 24–28

```
25 Инициализирует — : Super(ObjectInitializer)
26 Пустое тело функции.
```

<a id="sym-103487"></a>

## UMaterialPresetsSettings::UMaterialPresetsSettings

Plugins/Bridge/Source/MegascansPlugin/Private/UI/MSSettings.cpp, строка 30 · function

```
UMaterialPresetsSettings::UMaterialPresetsSettings(const FObjectInitializer & ObjectInitializer)
```

AST · строки 30–35

```
31 Инициализирует — : Super(ObjectInitializer)
32 Пустое тело функции.
```

<a id="sym-103488"></a>

## UMaterialPresetsSettings::PostEditChangeProperty

Plugins/Bridge/Source/MegascansPlugin/Private/UI/MSSettings.cpp, строка 38 · function

```
void UMaterialPresetsSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 38–54

```
40 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
45 Объявляет — UMaterialAssetSettings* MatOverridePathSettings = GetMutableDefault<UMaterialAssetSettings>();
46 Записывает в MatOverridePathSettings->MasterMaterial3d значение MasterMaterial3d.ToSoftObjectPath().ToString()
47 Записывает в MatOverridePathSettings->MasterMaterialPlant значение MasterMaterialPlant.ToSoftObjectPath().ToString()
48 Записывает в MatOverridePathSettings->MasterMaterialSurface значение MasterMaterialSurface.ToSoftObjectPath().ToString()
50 Вызывает MatOverridePathSettings->SaveConfig()
```

<a id="sym-103489"></a>

## BlendSettingsCustomization::CustomizeDetails

Plugins/Bridge/Source/MegascansPlugin/Private/UI/MaterialBlendingDetails.cpp, строка 14 · function

```
void BlendSettingsCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 14–37

```
16 Объявляет — IDetailCategoryBuilder& BlendCategory = DetailBuilder.EditCategory("MaterialBlendSettings");
18 Объявляет — FDetailWidgetRow BlendButton = BlendCategory.AddCustomRow(NSLOCTEXT("MaterialBlendSettings", "CreateMaterialBlend", "Create Material Blend")) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.f) .Padding(0, 5, 10, 5) [ SNew(SButton) .ContentPadding(3) .VAlign(VAlign_Center) .HAlign(HAlign_Center) .IsEnabled(this, &BlendSettingsCustomization::CanCreateMaterialBlend) .OnClicked(this, &BlendSettingsCustomization::CreateMaterialBlend) .Text(NSLOCTEXT("MaterialBlendSettings", "CreateMaterialBlend", "Create Material Blend")) ] ];
```

<a id="sym-103490"></a>

## BlendSettingsCustomization::MakeInstance

Plugins/Bridge/Source/MegascansPlugin/Private/UI/MaterialBlendingDetails.cpp, строка 39 · function

```
TSharedRef<IDetailCustomization> BlendSettingsCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new BlendSettingsCustomization. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–42

```
41 Возвращает MakeShareable(new BlendSettingsCustomization)
```

<a id="sym-103491"></a>

## BlendSettingsCustomization::CanCreateMaterialBlend

Plugins/Bridge/Source/MegascansPlugin/Private/UI/MaterialBlendingDetails.cpp, строка 44 · function

```
bool BlendSettingsCustomization::CanCreateMaterialBlend() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 44–47

```
46 Возвращает true
```

<a id="sym-103492"></a>

## BlendSettingsCustomization::CreateMaterialBlend

Plugins/Bridge/Source/MegascansPlugin/Private/UI/MaterialBlendingDetails.cpp, строка 49 · function

```
FReply BlendSettingsCustomization::CreateMaterialBlend()
```

AST · строки 49–53

```
51 Вызывает FMaterialBlend::Get()->BlendSelectedMaterials()
52 Возвращает FReply::Handled()
```

<a id="sym-103493"></a>

## BlendSettingsCustomization::CustomizeDetails

Plugins/Bridge/Source/MegascansPlugin/Private/UI/MaterialBlendingDetails.h, строка 11 · prototype

```
void BlendSettingsCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0104.md#sym-103489)

<a id="sym-103494"></a>

## BlendSettingsCustomization::MakeInstance

Plugins/Bridge/Source/MegascansPlugin/Private/UI/MaterialBlendingDetails.h, строка 13 · prototype

```
TSharedRef<IDetailCustomization> BlendSettingsCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0104.md#sym-103490)

<a id="sym-103495"></a>

## BlendSettingsCustomization::CanCreateMaterialBlend

Plugins/Bridge/Source/MegascansPlugin/Private/UI/MaterialBlendingDetails.h, строка 16 · prototype

```
bool BlendSettingsCustomization::CanCreateMaterialBlend() const
```

[Разбор связанной реализации](symbols-0104.md#sym-103491)

<a id="sym-103496"></a>

## BlendSettingsCustomization::CreateMaterialBlend

Plugins/Bridge/Source/MegascansPlugin/Private/UI/MaterialBlendingDetails.h, строка 17 · prototype

```
FReply BlendSettingsCustomization::CreateMaterialBlend()
```

[Разбор связанной реализации](symbols-0104.md#sym-103492)

<a id="sym-103497"></a>

## SMegascansSettings::SLATE_BEGIN_ARGS

Plugins/Bridge/Source/MegascansPlugin/Private/UI/SMSWindow.cpp, строка 23 · function

```
SMegascansSettings::SLATE_BEGIN_ARGS(SMegascansSettings)
```

AST · строки 23–23

```
23 Пустое тело функции.
```

<a id="sym-103498"></a>

## SMegascansSettings::SLATE_ARGUMENT

Plugins/Bridge/Source/MegascansPlugin/Private/UI/SMSWindow.cpp, строка 24 · function

```
SMegascansSettings::SLATE_ARGUMENT(UMegascansSettings *,InMegascansSettings)
```

Границы Ctags · строки 24–116

```
35 Объявляет — FPropertyEditorModule& PropertyEditor = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
37 Объявляет — FDetailsViewArgs MiscOptionsDetailsArgs;
38 Записывает в MiscOptionsDetailsArgs.bUpdatesFromSelection значение false
39 Записывает в MiscOptionsDetailsArgs.bLockable значение false
40 Записывает в MiscOptionsDetailsArgs.bAllowSearch значение false
41 Записывает в MiscOptionsDetailsArgs.bShowOptions значение false
42 Записывает в MiscOptionsDetailsArgs.bAllowFavoriteSystem значение false
43 Записывает в MiscOptionsDetailsArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
44 Записывает в MiscOptionsDetailsArgs.ViewIdentifier значение "MegascansSettings"
46 Записывает в MiscOptionsDetails значение PropertyEditor.CreateDetailView(MiscOptionsDetailsArgs)
48 Объявляет — FDetailsViewArgs MatBlendDetailsArgs;
49 Записывает в MatBlendDetailsArgs.bUpdatesFromSelection значение false
50 Записывает в MatBlendDetailsArgs.bLockable значение false
51 Записывает в MatBlendDetailsArgs.bAllowSearch значение false
52 Записывает в MatBlendDetailsArgs.bShowOptions значение false
53 Записывает в MatBlendDetailsArgs.bAllowFavoriteSystem значение false
54 Записывает в MatBlendDetailsArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
55 Записывает в MatBlendDetailsArgs.ViewIdentifier значение "MaterialBlendingSettings"
57 Записывает в MatBlendDetails значение PropertyEditor.CreateDetailView(MatBlendDetailsArgs)
59 Объявляет — FDetailsViewArgs MaterialOverrideArgs;
60 Записывает в MaterialOverrideArgs.bUpdatesFromSelection значение false
61 Записывает в MaterialOverrideArgs.bLockable значение false
62 Записывает в MaterialOverrideArgs.bAllowSearch значение false
63 Записывает в MaterialOverrideArgs.bShowOptions значение false
64 Записывает в MaterialOverrideArgs.bAllowFavoriteSystem значение false
65 Записывает в MaterialOverrideArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
66 Записывает в MaterialOverrideArgs.ViewIdentifier значение "MasterMaterialOverrides"
68 Записывает в MatOverrideDetails значение PropertyEditor.CreateDetailView(MaterialOverrideArgs)
72 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .FillHeight(1.0f) .Padding(4, 4, 4, 4) [ SNew(SScrollBox) +SScrollBox::Slot() [ MiscOptionsDetails.ToSharedRef() ] +SScrollBox::Slot() [ MatOverrideDetails.ToSharedRef() ] + SScrollBox::Slot() [ MatBlendDetails.ToSharedRef() ] ] ]
101 Если (InArgs._InMegascansSettings)
103   Вызывает SetMegascansSettings(InArgs._InMegascansSettings)
106 Если (InArgs._InMaterialBlendSettings)
108   Вызывает SetBlendSettings(InArgs._InMaterialBlendSettings)
111 Если (InArgs._InMaterialOverrideSettings)
113   Вызывает SetMaterialOverrideSettings(InArgs._InMaterialOverrideSettings)
```

<a id="sym-103499"></a>

## SMegascansSettings::SetMegascansSettings

Plugins/Bridge/Source/MegascansPlugin/Private/UI/SMSWindow.cpp, строка 120 · function

```
void SMegascansSettings::SetMegascansSettings(UMegascansSettings * InMegascansSettings)
```

AST · строки 120–125

```
122 Записывает в MegascansSettings значение InMegascansSettings
124 Вызывает MiscOptionsDetails->SetObject(MegascansSettings)
```

<a id="sym-103500"></a>

## SMegascansSettings::SetBlendSettings

Plugins/Bridge/Source/MegascansPlugin/Private/UI/SMSWindow.cpp, строка 127 · function

```
void SMegascansSettings::SetBlendSettings(UMaterialBlendSettings * InBlendSettings)
```

AST · строки 127–132

```
129 Записывает в MaterialBlendSettings значение InBlendSettings
130 Вызывает MatBlendDetails->SetObject(MaterialBlendSettings)
```

<a id="sym-103501"></a>

## SMegascansSettings::SetMaterialOverrideSettings

Plugins/Bridge/Source/MegascansPlugin/Private/UI/SMSWindow.cpp, строка 134 · function

```
void SMegascansSettings::SetMaterialOverrideSettings(UMaterialPresetsSettings * InMaterialOverrideSettings)
```

AST · строки 134–139

```
136 Записывает в MaterialOverrideSettings значение InMaterialOverrideSettings
137 Вызывает MatOverrideDetails->SetObject(MaterialOverrideSettings)
```

<a id="sym-103502"></a>

## SMegascansSettings::AddReferencedObjects

Plugins/Bridge/Source/MegascansPlugin/Private/UI/SMSWindow.cpp, строка 141 · function

```
void SMegascansSettings::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 141–146

```
143 Вызывает Collector.AddReferencedObject(MegascansSettings)
144 Вызывает Collector.AddReferencedObject(MaterialBlendSettings)
145 Вызывает Collector.AddReferencedObject(MaterialOverrideSettings)
```

<a id="sym-103503"></a>

## SMegascansSettings::GetReferencerName

Plugins/Bridge/Source/MegascansPlugin/Private/UI/SMSWindow.cpp, строка 158 · function

```
FString SMegascansSettings::GetReferencerName() const
```

AST · строки 158–158

```
158 Возвращает "MegascanSettings"
```

<a id="sym-103504"></a>

## MegascansSettingsWindow::OpenSettingsWindow

Plugins/Bridge/Source/MegascansPlugin/Private/UI/SMSWindow.cpp, строка 165 · function

```
void MegascansSettingsWindow::OpenSettingsWindow()
```

AST · строки 165–265

```
167 Объявляет — TSharedPtr<SWindow> ExistingWindow = MSSettingsWindow.Pin();
168 Если (ExistingWindow.IsValid())
170   Вызывает ExistingWindow->BringToFront()
172 Иначе
174   Записывает в ExistingWindow значение SNew(SWindow) .Title( LOCTEXT("MegascansSettings", "Megascans") ) .HasCloseButton(true) .SupportsMaximize(false) .SupportsMinimize(false) .ClientSize(FVector2D(600, 600))
190   Вызывает FSlateApplication::Get().AddWindow(ExistingWindow.ToSharedRef())
194 Объявляет — UMegascansSettings* MegascansSettings = GetMutableDefault<UMegascansSettings>();
195 Объявляет — UMaterialBlendSettings* MaterialBlendSettings = GetMutableDefault<UMaterialBlendSettings>();
196 Объявляет — UMaterialPresetsSettings* MaterialOverrideSettings = GetMutableDefault<UMaterialPresetsSettings>();
199 Объявляет — const UMaterialAssetSettings* MatAssetPathsSettings = GetDefault<UMaterialAssetSettings>();
203 Если (MatAssetPathsSettings->MasterMaterial3d != "None" && MatAssetPathsSettings->MasterMaterial3d != "")
205   Если (UEditorAssetLibrary::DoesAssetExist(MatAssetPathsSettings->MasterMaterial3d))
207     Записывает в MaterialOverrideSettings->MasterMaterial3d значение CastChecked<UMaterial>(UEditorAssetLibrary::LoadAsset(MatAssetPathsSettings->MasterMaterial3d))
219 Если (MatAssetPathsSettings->MasterMaterialPlant != "None" && MatAssetPathsSettings->MasterMaterialPlant != "")
221   Если (UEditorAssetLibrary::DoesAssetExist(MatAssetPathsSettings->MasterMaterialPlant))
223     Записывает в MaterialOverrideSettings->MasterMaterialPlant значение CastChecked<UMaterial>(UEditorAssetLibrary::LoadAsset(MatAssetPathsSettings->MasterMaterialPlant))
235 Если (MatAssetPathsSettings->MasterMaterialSurface != "None" && MatAssetPathsSettings->MasterMaterialSurface != "")
237   Если (UEditorAssetLibrary::DoesAssetExist(MatAssetPathsSettings->MasterMaterialSurface))
239     Записывает в MaterialOverrideSettings->MasterMaterialSurface значение CastChecked<UMaterial>(UEditorAssetLibrary::LoadAsset(MatAssetPathsSettings->MasterMaterialSurface))
252 Вызывает ExistingWindow->SetContent( SNew(SMegascansSettings) .InMegascansSettings(MegascansSettings) .InMaterialBlendSettings(MaterialBlendSettings) .InMaterialOverrideSettings(MaterialOverrideSettings) )
263 Записывает в MSSettingsWindow значение ExistingWindow
```

<a id="sym-103505"></a>

## MegascansSettingsWindow::SaveSettings

Plugins/Bridge/Source/MegascansPlugin/Private/UI/SMSWindow.cpp, строка 267 · function

```
void MegascansSettingsWindow::SaveSettings(const TSharedRef<SWindow> & Window,UMegascansSettings * MegascansSettings)
```

AST · строки 267–282

```
269 Вызывает MegascansSettings->SaveConfig()
273 Объявляет — const UMaterialPresetsSettings* MatPresetsSettings = GetDefault<UMaterialPresetsSettings>();
274 Объявляет — UMaterialAssetSettings* MatOverridePathSettings = GetMutableDefault<UMaterialAssetSettings>();
276 Записывает в MatOverridePathSettings->MasterMaterial3d значение MatPresetsSettings->MasterMaterial3d->GetPathName()
277 Записывает в MatOverridePathSettings->MasterMaterialPlant значение MatPresetsSettings->MasterMaterialPlant->GetPathName()
278 Записывает в MatOverridePathSettings->MasterMaterialSurface значение MatPresetsSettings->MasterMaterialSurface->GetPathName()
279 Вызывает MatOverridePathSettings->SaveConfig()
```

<a id="sym-103506"></a>

## FMaterialUtils::CreateInstanceMaterial

Plugins/Bridge/Source/MegascansPlugin/Private/Utilities/MaterialUtils.cpp, строка 25 · function

```
UMaterialInstanceConstant * FMaterialUtils::CreateInstanceMaterial(const FString & MasterMaterialPath,const FString & InstanceDestination,const FString & AssetName)
```

AST · строки 25–42

```
27 Объявляет — UMaterialInterface *MasterMaterial = Cast<UMaterialInterface>(UEditorAssetLibrary::LoadAsset(MasterMaterialPath));
28 Если (MasterMaterial == nullptr)
29   Возвращает nullptr
31 Объявляет — IAssetTools &AssetTools = FModuleManager::GetModuleChecked<FAssetToolsModule>("AssetTools").Get();
32 Объявляет — UMaterialInstanceConstantFactoryNew *Factory = NewObject<UMaterialInstanceConstantFactoryNew>();
33 Объявляет — UMaterialInstanceConstant *MaterialInstance = CastChecked<UMaterialInstanceConstant>(AssetTools.CreateAsset(AssetName, InstanceDestination, UMaterialInstanceConstant::StaticClass(), Factory));
34 Вызывает UMaterialEditingLibrary::SetMaterialInstanceParent(MaterialInstance, MasterMaterial)
35 Если (MaterialInstance)
37   Вызывает MaterialInstance->SetFlags(RF_Standalone)
38   Вызывает MaterialInstance->MarkPackageDirty()
39   Вызывает MaterialInstance->PostEditChange()
41 Возвращает MaterialInstance
```

<a id="sym-103507"></a>

## FMaterialUtils::CreateMaterialOverride

Plugins/Bridge/Source/MegascansPlugin/Private/Utilities/MaterialUtils.cpp, строка 44 · function

```
UMaterialInstanceConstant * FMaterialUtils::CreateMaterialOverride(FUAssetMeta AssetMetaData)
```

AST · строки 44–110

```
46 Объявляет — FString MasterMaterialPath;
48 Объявляет — FString InstanceName = AssetMetaData.materialInstances[0].instanceName;
51 Объявляет — const UMaterialAssetSettings *MatAssetPathsSettings = GetDefault<UMaterialAssetSettings>();
53 Если (FMaterialUtils::ShouldOverrideMaterial(AssetMetaData.assetType))
56   Если (AssetMetaData.assetType == TEXT("3d"))
58     Записывает в MasterMaterialPath значение MatAssetPathsSettings->MasterMaterial3d
60   Иначе
60     Если (AssetMetaData.assetType == TEXT("3dplant"))
62       Записывает в MasterMaterialPath значение MatAssetPathsSettings->MasterMaterialPlant
65     Иначе
65       Если (AssetMetaData.assetType == TEXT("surface"))
67         Записывает в MasterMaterialPath значение MatAssetPathsSettings->MasterMaterialSurface
72 Иначе
74   Записывает в MasterMaterialPath значение AssetMetaData.masterMaterials[0].path
76   Объявляет — FString VTMaterialDirectory = FPaths::GetPath(MasterMaterialPath) + TEXT("_VT");
77   Объявляет — FString MasterMaterialName = FPaths::GetBaseFilename(MasterMaterialPath) + TEXT("_VT");
78   Обновляет MasterMaterialName операцией += с TEXT(".") + MasterMaterialName
80   Записывает в MasterMaterialPath значение FPaths::Combine(VTMaterialDirectory, MasterMaterialName)
83 Вызывает AssetUtils::DeleteAsset(AssetMetaData.materialInstances[0].instancePath)
86 Объявляет — UMaterialInstanceConstant *OverrideInstance = CreateInstanceMaterial(MasterMaterialPath, AssetMetaData.assetRootPath, InstanceName);
88 Объявляет — IAssetRegistry &AssetRegistry = FModuleManager::GetModuleChecked<FAssetRegistryModule>("AssetRegistry").Get();
90 Перебор — for (FTexturesList Texture : AssetMetaData.textureSets)
93   Если (UMaterialEditingLibrary::GetMaterialInstanceTextureParameterValue(OverrideInstance, FName(*Texture.type)))
96     Объявляет — FAssetData TextureData = AssetRegistry.GetAssetByObjectPath(FSoftObjectPath(Texture.path));
98     Объявляет — UTexture *TextureAsset = Cast<UTexture>(TextureData.GetAsset());
99     Если (UMaterialEditingLibrary::SetMaterialInstanceTextureParameterValue(OverrideInstance, FName(*Texture.type), TextureAsset))
101       Вызывает OverrideInstance->SetFlags(RF_Standalone)
102       Вызывает OverrideInstance->MarkPackageDirty()
103       Вызывает OverrideInstance->PostEditChange()
109 Возвращает OverrideInstance
```

<a id="sym-103508"></a>

## FMaterialUtils::ApplyMaterialInstance

Plugins/Bridge/Source/MegascansPlugin/Private/Utilities/MaterialUtils.cpp, строка 112 · function

```
void FMaterialUtils::ApplyMaterialInstance(FUAssetMeta AssetMetaData,UMaterialInstanceConstant * MaterialInstance)
```

AST · строки 112–126

```
114 Объявляет — IAssetRegistry &AssetRegistry = FModuleManager::GetModuleChecked<FAssetRegistryModule>("AssetRegistry").Get();
116 Перебор — for (FMeshInfo MeshMeta : AssetMetaData.meshList)
118   Объявляет — FAssetData MeshData = AssetRegistry.GetAssetByObjectPath(FSoftObjectPath(MeshMeta.path));
119   Объявляет — UStaticMesh *AssetMesh = Cast<UStaticMesh>(MeshData.GetAsset());
120   Вызывает AssetMesh->SetMaterial(0, CastChecked<UMaterialInterface>(MaterialInstance))
122   Вызывает AssetMesh->MarkPackageDirty()
123   Вызывает AssetMesh->PostEditChange()
```

<a id="sym-103509"></a>

## FMaterialUtils::ShouldOverrideMaterial

Plugins/Bridge/Source/MegascansPlugin/Private/Utilities/MaterialUtils.cpp, строка 128 · function

```
bool FMaterialUtils::ShouldOverrideMaterial(const FString & AssetType)
```

AST · строки 128–148

```
130 Объявляет — const UMegascansSettings *MegascansSettings = GetDefault<UMegascansSettings>();
131 Объявляет — const UMaterialAssetSettings *MatAssetPathsSettings = GetDefault<UMaterialAssetSettings>();
133 Если (AssetType == TEXT("3d") && MatAssetPathsSettings->MasterMaterial3d != "None" && MatAssetPathsSettings->MasterMaterial3d != "")
135   Возвращает true
137 Иначе
137   Если (AssetType == TEXT("surface") && MatAssetPathsSettings->MasterMaterialSurface != "None" && MatAssetPathsSettings->MasterMaterialSurface != "")
139     Возвращает true
142   Иначе
142     Если (AssetType == TEXT("3dplant") && MatAssetPathsSettings->MasterMaterialPlant != "None" && MatAssetPathsSettings->MasterMaterialPlant != "")
144       Возвращает true
147 Возвращает false
```

<a id="sym-103510"></a>

## FMaterialUtils::ApplyMaterialToSelection

Plugins/Bridge/Source/MegascansPlugin/Private/Utilities/MaterialUtils.cpp, строка 150 · function

```
TArray<AStaticMeshActor * > FMaterialUtils::ApplyMaterialToSelection(const FString & InstancePath)
```

AST · строки 150–189

```
152 Объявляет — IAssetRegistry &AssetRegistry = FModuleManager::GetModuleChecked<FAssetRegistryModule>("AssetRegistry").Get();
153 Объявляет — FAssetData InstanceData = AssetRegistry.GetAssetByObjectPath(FSoftObjectPath(InstancePath));
154 Объявляет — UMaterialInstanceConstant *MaterialInstance = Cast<UMaterialInstanceConstant>(UEditorAssetLibrary::LoadAsset(InstancePath));
156 Объявляет — USelection *SelectedActors = GEditor->GetSelectedActors();
157 Объявляет — TArray<AActor *> Actors;
158 Объявляет — TArray<AStaticMeshActor *> SelectedStaticMeshes;
160 Объявляет — TArray<ULevel *> UniqueLevels;
161 Цикл — for (FSelectionIterator Iter(*SelectedActors); Iter; ++Iter)
163   Объявляет — AActor *Actor = Cast<AActor>(*Iter);
164   Объявляет — TArray<UStaticMeshComponent *> Components;
165   Вызывает Actor->GetComponents(Components)
167   Если (Components.Num() > 0)
169     Объявляет — AStaticMeshActor *SelectedStaticMesh = Cast<AStaticMeshActor>(Actor);
170     Если (SelectedStaticMesh)
172       Вызывает SelectedStaticMeshes.Add(SelectedStaticMesh)
176   Цикл — for (int32 i = 0; i < Components.Num(); i++)
178     Объявляет — UStaticMeshComponent *MeshComponent = Components[i];
179     Объявляет — int32 mCnt = MeshComponent->GetNumMaterials();
180     Цикл — for (int j = 0; j < mCnt; j++)
183       Вызывает MeshComponent->SetMaterial(j, MaterialInstance)
188 Возвращает SelectedStaticMeshes
```

<a id="sym-103511"></a>

## FMaterialUtils::CreateInstanceMaterial

Plugins/Bridge/Source/MegascansPlugin/Private/Utilities/MaterialUtils.h, строка 13 · prototype

```
UMaterialInstanceConstant * FMaterialUtils::CreateInstanceMaterial(const FString & MasterMaterialPath,const FString & InstanceDestination,const FString & AssetName)
```

[Разбор связанной реализации](symbols-0104.md#sym-103506)

<a id="sym-103512"></a>

## FMaterialUtils::ShouldOverrideMaterial

Plugins/Bridge/Source/MegascansPlugin/Private/Utilities/MaterialUtils.h, строка 14 · prototype

```
bool FMaterialUtils::ShouldOverrideMaterial(const FString & AssetType)
```

[Разбор связанной реализации](symbols-0104.md#sym-103509)

<a id="sym-103513"></a>

## FMaterialUtils::ApplyMaterialToSelection

Plugins/Bridge/Source/MegascansPlugin/Private/Utilities/MaterialUtils.h, строка 15 · prototype

```
TArray<AStaticMeshActor * > FMaterialUtils::ApplyMaterialToSelection(const FString & InstancePath)
```

[Разбор связанной реализации](symbols-0104.md#sym-103510)

<a id="sym-103514"></a>

## FMaterialUtils::CreateMaterialOverride

Plugins/Bridge/Source/MegascansPlugin/Private/Utilities/MaterialUtils.h, строка 16 · prototype

```
UMaterialInstanceConstant * FMaterialUtils::CreateMaterialOverride(FUAssetMeta AssetMetaData)
```

[Разбор связанной реализации](symbols-0104.md#sym-103507)

<a id="sym-103515"></a>

## FMaterialUtils::ApplyMaterialInstance

Plugins/Bridge/Source/MegascansPlugin/Private/Utilities/MaterialUtils.h, строка 17 · prototype

```
void FMaterialUtils::ApplyMaterialInstance(FUAssetMeta AssetMetaData,UMaterialInstanceConstant * MaterialInstance)
```

[Разбор связанной реализации](symbols-0104.md#sym-103508)

<a id="sym-103516"></a>

## DeserializeJson

Plugins/Bridge/Source/MegascansPlugin/Private/Utilities/MiscUtils.cpp, строка 33 · function

```
TSharedPtr<FJsonObject> DeserializeJson(const FString & JsonStringData)
```

AST · строки 33–40

```
35 Объявляет — TSharedPtr<FJsonObject> JsonDataObject;
36 Объявляет — bool bIsDeseriliazeSuccessful = false;
37 Объявляет — TSharedRef<TJsonReader<>> JsonReader = TJsonReaderFactory<>::Create(JsonStringData);
38 Записывает в bIsDeseriliazeSuccessful значение FJsonSerializer::Deserialize(JsonReader, JsonDataObject)
39 Возвращает JsonDataObject
```

<a id="sym-103517"></a>

## GetPluginPath

Plugins/Bridge/Source/MegascansPlugin/Private/Utilities/MiscUtils.cpp, строка 42 · function

```
FString GetPluginPath()
```

AST · строки 42–49

```
44 Объявляет — FString PluginName = TEXT("Bridge");
45 Объявляет — FString PluginsPath = FPaths::EnginePluginsDir();
47 Объявляет — FString MSPluginPath = FPaths::Combine(PluginsPath, PluginName);
48 Возвращает MSPluginPath
```

<a id="sym-103518"></a>

## GetSourceMSPresetsPath

Plugins/Bridge/Source/MegascansPlugin/Private/Utilities/MiscUtils.cpp, строка 51 · function

```
FString GetSourceMSPresetsPath()
```

AST · строки 51–55

```
53 Объявляет — FString MaterialPresetsPath = FPaths::Combine(GetPluginPath(), TEXT("Content"), GetMSPresetsName());
54 Возвращает MaterialPresetsPath
```

<a id="sym-103519"></a>

## GetMSPresetsName

Plugins/Bridge/Source/MegascansPlugin/Private/Utilities/MiscUtils.cpp, строка 57 · function

```
FString GetMSPresetsName()
```

Возвращает результат TEXT с аргументами "MSPresets". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 57–60

```
59 Возвращает TEXT("MSPresets")
```

<a id="sym-103520"></a>

## CopyMaterialPreset

Plugins/Bridge/Source/MegascansPlugin/Private/Utilities/MiscUtils.cpp, строка 62 · function

```
bool CopyMaterialPreset(const FString & MaterialName)
```

AST · строки 62–100

```
64 Объявляет — FString MaterialSourceFolderPath = FPaths::Combine(GetSourceMSPresetsPath(), MaterialName);
65 Записывает в MaterialSourceFolderPath значение FPaths::ConvertRelativePathToFull(MaterialSourceFolderPath)
66 Объявляет — IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
67 Если (!PlatformFile.DirectoryExists(*MaterialSourceFolderPath))
69   Возвращает false
72 Объявляет — FString MaterialDestinationPath = FPaths::ProjectContentDir();
73 Записывает в MaterialDestinationPath значение FPaths::Combine(MaterialDestinationPath, GetMSPresetsName())
74 Записывает в MaterialDestinationPath значение FPaths::Combine(MaterialDestinationPath, MaterialName)
76 Если (!PlatformFile.DirectoryExists(*MaterialDestinationPath))
78   Если (!PlatformFile.CreateDirectoryTree(*MaterialDestinationPath))
80     Возвращает false
83   Если (!PlatformFile.CopyDirectoryTree(*MaterialDestinationPath, *MaterialSourceFolderPath, true))
85     Возвращает false
89 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::GetModuleChecked<FAssetRegistryModule>("AssetRegistry");
90 Объявляет — TArray<FString> MaterialBasePath;
91 Объявляет — FString BasePath = FPaths::Combine(FPaths::ProjectContentDir(), GetMSPresetsName());
92 Вызывает MaterialBasePath.Add("/Game/MSPresets")
93 Вызывает MaterialBasePath.Add(FPaths::Combine(TEXT("/Game/MSPresets"), MaterialName))
94 Если (PlatformFile.DirectoryExists(*FPaths::Combine(TEXT("/Game/MSPresets"), MaterialName, TEXT("Functions"))))
96   Вызывает MaterialBasePath.Add(FPaths::Combine(TEXT("/Game/MSPresets"), MaterialName, TEXT("Functions")))
98 Вызывает AssetRegistryModule.Get().ScanPathsSynchronous(MaterialBasePath, true)
99 Возвращает true
```

<a id="sym-103521"></a>

## CopyPresetTextures

Plugins/Bridge/Source/MegascansPlugin/Private/Utilities/MiscUtils.cpp, строка 102 · function

```
bool CopyPresetTextures()
```

AST · строки 102–124

```
104 Объявляет — FString TexturesDestinationPath = FPaths::ProjectContentDir();
106 Записывает в TexturesDestinationPath значение FPaths::Combine(TexturesDestinationPath, GetMSPresetsName(), TEXT("MSTextures"))
108 Объявляет — FString TexturesSourceFolderPath = FPaths::Combine(GetSourceMSPresetsPath(), TEXT("MSTextures"));
109 Объявляет — IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
110 Если (!PlatformFile.DirectoryExists(*TexturesDestinationPath))
112   Если (!PlatformFile.CreateDirectoryTree(*TexturesDestinationPath))
114     Возвращает false
117   Если (!PlatformFile.CopyDirectoryTree(*TexturesDestinationPath, *TexturesSourceFolderPath, true))
119     Возвращает false
123 Возвращает true
```

<a id="sym-103522"></a>

## CopyMSPresets

Plugins/Bridge/Source/MegascansPlugin/Private/Utilities/MiscUtils.cpp, строка 126 · function

```
void CopyMSPresets()
```

AST · строки 126–154

```
128 Объявляет — FString MaterialsDestination = FPaths::ProjectContentDir();
129 Записывает в MaterialsDestination значение FPaths::Combine(MaterialsDestination, GetMSPresetsName())
130 Объявляет — FString MaterialsSourceFolderPath = GetSourceMSPresetsPath();
131 Объявляет — IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
133 Вызывает PlatformFile.CreateDirectoryTree(*MaterialsDestination)
135 Объявляет — TArray<FString> SourceFiles;
136 Вызывает PlatformFile.FindFilesRecursively(SourceFiles, *MaterialsSourceFolderPath, NULL)
138 Перебор — for (FString SourceFile : SourceFiles)
140   Объявляет — FString DestinationFile = FPaths::Combine(MaterialsDestination, SourceFile.Replace(*MaterialsSourceFolderPath, TEXT("")));
142   Объявляет — FString BaseDestinationDirectory = FPaths::GetPath(DestinationFile);
143   Вызывает PlatformFile.CreateDirectoryTree(*BaseDestinationDirectory)
145   Вызывает PlatformFile.CopyFile(*DestinationFile, *SourceFile)
148 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::GetModuleChecked<FAssetRegistryModule>("AssetRegistry");
149 Объявляет — IAssetRegistry& AssetRegistry = AssetRegistryModule.Get();
151 Объявляет — TArray<FString> SyncPaths;
152 Вызывает SyncPaths.Add(TEXT("/Game/MSPresets"))
153 Вызывает AssetRegistryModule.Get().ScanPathsSynchronous(SyncPaths, true)
```

<a id="sym-103523"></a>

## AssetUtils::FocusOnSelected

Plugins/Bridge/Source/MegascansPlugin/Private/Utilities/MiscUtils.cpp, строка 156 · function

```
void AssetUtils::FocusOnSelected(const FString & Path)
```

AST · строки 156–163

```
158 Объявляет — TArray<FString> Folders;
159 Вызывает Folders.Add(Path)
160 Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser");
161 Объявляет — IContentBrowserSingleton& ContentBrowserSingleton = ContentBrowserModule.Get();
162 Вызывает ContentBrowserSingleton.SyncBrowserToFolders(Folders)
```

<a id="sym-103524"></a>

## AssetUtils::SavePackage

Plugins/Bridge/Source/MegascansPlugin/Private/Utilities/MiscUtils.cpp, строка 165 · function

```
void AssetUtils::SavePackage(UObject * SourceObject)
```

AST · строки 165–174

```
171 Объявляет — TArray<UPackage*> PackagesToSave;
172 Вызывает PackagesToSave.Add(SourceObject->GetPackage())
173 Вызывает UEditorLoadingAndSavingUtils::SavePackages(PackagesToSave, true)
```

<a id="sym-103525"></a>

## AssetUtils::DeleteDirectory

Plugins/Bridge/Source/MegascansPlugin/Private/Utilities/MiscUtils.cpp, строка 176 · function

```
void AssetUtils::DeleteDirectory(FString TargetDirectory)
```

AST · строки 176–186

```
178 Объявляет — TArray<FString> PreviewAssets = UEditorAssetLibrary::ListAssets(TargetDirectory);
180 Перебор — for (FString AssetPath : PreviewAssets)
182   Вызывает DeleteAsset(AssetPath)
185 Вызывает UEditorAssetLibrary::DeleteDirectory(TargetDirectory)
```

<a id="sym-103526"></a>

## AssetUtils::DeleteAsset

Plugins/Bridge/Source/MegascansPlugin/Private/Utilities/MiscUtils.cpp, строка 188 · function

```
bool AssetUtils::DeleteAsset(const FString & AssetPath)
```

AST · строки 188–209

```
190 Объявляет — IAssetRegistry& AssetRegistry = FModuleManager::GetModuleChecked<FAssetRegistryModule>("AssetRegistry").Get();
191 Объявляет — FAssetData AssetData = AssetRegistry.GetAssetByObjectPath(FSoftObjectPath(AssetPath));
193 Если (AssetData.IsAssetLoaded())
195   Если (UEditorAssetLibrary::DeleteLoadedAsset(AssetData.GetAsset()))
197     Возвращает true
200 Иначе
202   Если (UEditorAssetLibrary::DeleteAsset(AssetPath))
204     Возвращает true
208 Возвращает false
```

<a id="sym-103527"></a>

## AssetUtils::GetAssetMetaData

Plugins/Bridge/Source/MegascansPlugin/Private/Utilities/MiscUtils.cpp, строка 211 · function

```
FUAssetMeta AssetUtils::GetAssetMetaData(const FString & JsonPath)
```

AST · строки 211–219

```
213 Объявляет — FString UassetMetaString;
214 Вызывает FFileHelper::LoadFileToString(UassetMetaString, *JsonPath)
215 Объявляет — FUAssetMeta AssetMetaData;
216 Вызывает FJsonObjectConverter::JsonObjectStringToUStruct(UassetMetaString, &AssetMetaData)
218 Возвращает AssetMetaData
```

<a id="sym-103528"></a>

## AssetUtils::GetSelectedAssets

Plugins/Bridge/Source/MegascansPlugin/Private/Utilities/MiscUtils.cpp, строка 221 · function

```
TArray<UMaterialInstanceConstant * > AssetUtils::GetSelectedAssets(const FTopLevelAssetPath & AssetClass)
```

AST · строки 221–245

```
223 Вызывает check(!AssetClass.IsNull())
225 Объявляет — TArray<UMaterialInstanceConstant*> ObjectArray;
227 Объявляет — TArray<FAssetData> AssetDatas;
228 Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser");
229 Объявляет — IContentBrowserSingleton& ContentBrowserSingleton = ContentBrowserModule.Get();
230 Вызывает ContentBrowserSingleton.GetSelectedAssets(AssetDatas)
232 Перебор — for (FAssetData SelectedAsset : AssetDatas)
234   Если (SelectedAsset.AssetClassPath == AssetClass)
236     Вызывает ObjectArray.Add(CastChecked<UMaterialInstanceConstant>(UEditorAssetLibrary::LoadAsset(SelectedAsset.GetObjectPathString())))
239   Если (SelectedAsset.AssetClassPath == AssetClass)
241     Вызывает ObjectArray.Add(CastChecked<UMaterialInstanceConstant>(UEditorAssetLibrary::LoadAsset(SelectedAsset.GetObjectPathString())))
244 Возвращает ObjectArray
```

<a id="sym-103529"></a>

## AssetUtils::AddFoliageTypesToLevel

Plugins/Bridge/Source/MegascansPlugin/Private/Utilities/MiscUtils.cpp, строка 247 · function

```
void AssetUtils::AddFoliageTypesToLevel(TArray<FString> FoliageTypePaths)
```

AST · строки 247–260

```
249 Объявляет — IAssetRegistry& AssetRegistry = FModuleManager::GetModuleChecked<FAssetRegistryModule>("AssetRegistry").Get();
251 Перебор — for (FString FoliageTypePath : FoliageTypePaths)
253   Объявляет — FAssetData AssetData = AssetRegistry.GetAssetByObjectPath(FSoftObjectPath(FoliageTypePath));
254   Если (!AssetData.IsValid())
254     Завершает вызов без значения
256   Объявляет — auto* CurrentWorld = GEditor->GetEditorWorldContext().World();
257   Объявляет — AInstancedFoliageActor* IFA = AInstancedFoliageActor::GetInstancedFoliageActorForCurrentLevel(CurrentWorld, true);
258   Вызывает IFA->AddFoliageType(Cast<UFoliageType_InstancedStaticMesh>(AssetData.GetAsset()))
```

<a id="sym-103530"></a>

## AssetUtils::ManageImportSettings

Plugins/Bridge/Source/MegascansPlugin/Private/Utilities/MiscUtils.cpp, строка 262 · function

```
void AssetUtils::ManageImportSettings(FUAssetMeta AssetMetaData)
```

AST · строки 262–275

```
264 Объявляет — const UMegascansSettings* MegascansSettings = GetDefault<UMegascansSettings>();
266 Если ((AssetMetaData.assetType == TEXT("surface") || AssetMetaData.assetType == TEXT("atlas")) && MegascansSettings->bApplyToSelection)
268   Вызывает FMaterialUtils::ApplyMaterialToSelection(AssetMetaData.materialInstances[0].instancePath)
271 Если (AssetMetaData.assetType == TEXT("3dplant") && MegascansSettings->bCreateFoliage)
273   Вызывает AssetUtils::AddFoliageTypesToLevel(AssetMetaData.foliageAssetPaths)
```

<a id="sym-103531"></a>

## JsonUtils::GetImportType

Plugins/Bridge/Source/MegascansPlugin/Private/Utilities/MiscUtils.cpp, строка 278 · function

```
EAssetImportType JsonUtils::GetImportType(TSharedPtr<FJsonObject> ImportJsonObject)
```

AST · строки 278–290

```
280 Объявляет — FString ExportType;
281 Если (ImportJsonObject->TryGetStringField(TEXT("exportType"), ExportType))
283   Возвращает (ExportType == TEXT("megascans_uasset")) ? EAssetImportType::MEGASCANS_UASSET : (ExportType == TEXT("megascans_source")) ? EAssetImportType::MEGASCANS_SOURCE : (ExportType == TEXT("dhi")) ? EAssetImportType::DHI_CHARACTER : (ExportType == TEXT("template")) ? EAssetImportType::TEMPLATE : EAssetImportType::NONE
286 Иначе
288   Возвращает EAssetImportType::NONE
```

<a id="sym-103532"></a>

## JsonUtils::ParseUassetJson

Plugins/Bridge/Source/MegascansPlugin/Private/Utilities/MiscUtils.cpp, строка 292 · function

```
TSharedPtr<FUAssetData> JsonUtils::ParseUassetJson(TSharedPtr<FJsonObject> ImportJsonObject)
```

AST · строки 292–314

```
294 Объявляет — TSharedPtr<FUAssetData> ImportData = MakeShareable(new FUAssetData);
295 Объявляет — TArray<FString> AssetPaths;
296 Записывает в ImportData->AssetTier значение ImportJsonObject->GetIntegerField(TEXT("assetTier"))
297 Записывает в ImportData->AssetType значение ImportJsonObject->GetStringField(TEXT("assetType"))
298 Записывает в ImportData->ExportMode значение ImportJsonObject->GetStringField(TEXT("exportMode"))
299 Записывает в ImportData->ImportJsonPath значение ImportJsonObject->GetStringField(TEXT("importJson"))
300 Записывает в ImportData->ImportType значение ImportJsonObject->GetStringField(TEXT("exportType"))
301 Записывает в ImportData->AssetId значение ImportJsonObject->GetStringField(TEXT("assetId"))
302 Записывает в ImportData->ProgressiveStage значение ImportJsonObject->GetIntegerField(TEXT("progressiveStage"))
304 Объявляет — TArray<TSharedPtr<FJsonValue>> FilePathsArray = ImportJsonObject->GetArrayField(TEXT("assetPaths"));
306 Перебор — for (TSharedPtr<FJsonValue> FilePath : FilePathsArray)
308   Вызывает AssetPaths.Add(FilePath->AsString())
311 Записывает в ImportData->FilePaths значение AssetPaths
313 Возвращает ImportData
```

<a id="sym-103533"></a>

## CopyUassetFiles

Plugins/Bridge/Source/MegascansPlugin/Private/Utilities/MiscUtils.cpp, строка 316 · function

```
void CopyUassetFiles(TArray<FString> FilesToCopy,FString DestinationDirectory)
```

AST · строки 316–334

```
318 Объявляет — IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
319 Вызывает PlatformFile.CreateDirectoryTree(*DestinationDirectory)
320 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::GetModuleChecked<FAssetRegistryModule>("AssetRegistry");
321 Объявляет — IAssetRegistry& AssetRegistry = AssetRegistryModule.Get();
323 Объявляет — TArray<FString> NewFilePaths;
324 Вызывает NewFilePaths.Reserve(FilesToCopy.Num())
326 Перебор — for (const FString& FileToCopy : FilesToCopy)
328   Объявляет — const FString DestinationFile = FPaths::Combine(DestinationDirectory, FPaths::GetCleanFilename(FileToCopy));
329   Вызывает PlatformFile.CopyFile(*DestinationFile, *FileToCopy)
330   Вызывает NewFilePaths.Add(DestinationFile)
333 Вызывает AssetRegistryModule.Get().ScanFilesSynchronous(NewFilePaths, true)
```

<a id="sym-103534"></a>

## AssetUtils::SyncFolder

Plugins/Bridge/Source/MegascansPlugin/Private/Utilities/MiscUtils.cpp, строка 336 · function

```
void AssetUtils::SyncFolder(const FString & TargetFolder)
```

AST · строки 336–344

```
338 Объявляет — IAssetRegistry& AssetRegistry = FModuleManager::GetModuleChecked<FAssetRegistryModule>("AssetRegistry").Get();
339 Объявляет — TArray<FString> SyncPaths;
340 Вызывает SyncPaths.Add(TargetFolder)
341 Вызывает AssetRegistry.ScanPathsSynchronous(SyncPaths, true)
```

<a id="sym-103535"></a>

## AssetUtils::RegisterAsset

Plugins/Bridge/Source/MegascansPlugin/Private/Utilities/MiscUtils.cpp, строка 346 · function

```
void AssetUtils::RegisterAsset(const FString & PackagePath)
```

AST · строки 346–351

```
348 Объявляет — IAssetRegistry& AssetRegistry = FModuleManager::GetModuleChecked<FAssetRegistryModule>("AssetRegistry").Get();
349 Объявляет — FAssetData CharacterAssetData = AssetRegistry.GetAssetByObjectPath(FSoftObjectPath(PackagePath));
350 Объявляет — UObject* CharacterObject = CharacterAssetData.GetAsset();
```

<a id="sym-103536"></a>

## AssetUtils::ConvertToVT

Plugins/Bridge/Source/MegascansPlugin/Private/Utilities/MiscUtils.cpp, строка 353 · function

```
void AssetUtils::ConvertToVT(FUAssetMeta AssetMetaData)
```

AST · строки 353–365

```
355 Если (IsVTEnabled())
358   Вызывает FMaterialBlend::Get()->ConvertToVirtualTextures(AssetMetaData)
```

<a id="sym-103537"></a>

## AssetUtils::IsVTEnabled

Plugins/Bridge/Source/MegascansPlugin/Private/Utilities/MiscUtils.cpp, строка 367 · function

```
bool AssetUtils::IsVTEnabled()
```

AST · строки 367–383

```
369 Объявляет — static const auto CVarVirtualTexturesEnabled = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.VirtualTextures"));
370 Вызывает check(CVarVirtualTexturesEnabled)
371 Объявляет — static const auto CVarVirtualTexturesImportEnabled = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.VT.EnableAutoImport"));
372 Вызывает check(CVarVirtualTexturesEnabled)
374 Объявляет — const bool bVirtualTextureEnabled = CVarVirtualTexturesEnabled->GetValueOnAnyThread() != 0;
375 Объявляет — const bool bVirtualTextureImportEnabled = CVarVirtualTexturesImportEnabled->GetValueOnAnyThread() != 0;
377 Если (bVirtualTextureEnabled && bVirtualTextureImportEnabled)
379   Возвращает true
382 Возвращает false
```

<a id="sym-103538"></a>

## CopyUassetFilesPlants

Plugins/Bridge/Source/MegascansPlugin/Private/Utilities/MiscUtils.cpp, строка 385 · function

```
void CopyUassetFilesPlants(TArray<FString> FilesToCopy,FString DestinationDirectory,const int8 & AssetTier)
```

AST · строки 385–419

```
387 Объявляет — IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
388 Вызывает PlatformFile.CreateDirectoryTree(*DestinationDirectory)
389 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::GetModuleChecked<FAssetRegistryModule>("AssetRegistry");
390 Объявляет — IAssetRegistry& AssetRegistry = AssetRegistryModule.Get();
392 Объявляет — const FString FoliageDestination = FPaths::Combine(DestinationDirectory, TEXT("Foliage"));
394 Если (AssetTier < 4)
396   Вызывает PlatformFile.CreateDirectoryTree(*FoliageDestination)
399 Объявляет — TArray<FString> NewFilePaths;
400 Вызывает NewFilePaths.Reserve(FilesToCopy.Num())
402 Перебор — for (const FString& FileToCopy : FilesToCopy)
404   Объявляет — FString DestinationFile = TEXT("");
405   Объявляет — const FString TypeConvention = FPaths::GetBaseFilename(FileToCopy).Left(2);
406   Если (TypeConvention == TEXT("FT"))
408     Записывает в DestinationFile значение FPaths::Combine(FoliageDestination, FPaths::GetCleanFilename(FileToCopy))
410   Иначе
412     Записывает в DestinationFile значение FPaths::Combine(DestinationDirectory, FPaths::GetCleanFilename(FileToCopy))
414   Вызывает PlatformFile.CopyFile(*DestinationFile, *FileToCopy)
415   Вызывает NewFilePaths.Add(DestinationFile)
418 Вызывает AssetRegistryModule.Get().ScanFilesSynchronous(NewFilePaths, true)
```

<a id="sym-103539"></a>

## DeserializeJson

Plugins/Bridge/Source/MegascansPlugin/Private/Utilities/MiscUtils.h, строка 13 · prototype

```
TSharedPtr<FJsonObject> DeserializeJson(const FString & JsonStringData)
```

[Разбор связанной реализации](symbols-0104.md#sym-103516)

<a id="sym-103540"></a>

## GetPluginPath

Plugins/Bridge/Source/MegascansPlugin/Private/Utilities/MiscUtils.h, строка 15 · prototype

```
FString GetPluginPath()
```

[Разбор связанной реализации](symbols-0104.md#sym-103517)

<a id="sym-103541"></a>

## GetSourceMSPresetsPath

Plugins/Bridge/Source/MegascansPlugin/Private/Utilities/MiscUtils.h, строка 16 · prototype

```
FString GetSourceMSPresetsPath()
```

[Разбор связанной реализации](symbols-0104.md#sym-103518)

<a id="sym-103542"></a>

## CopyMaterialPreset

Plugins/Bridge/Source/MegascansPlugin/Private/Utilities/MiscUtils.h, строка 18 · prototype

```
bool CopyMaterialPreset(const FString & MaterialName)
```

[Разбор связанной реализации](symbols-0104.md#sym-103520)

<a id="sym-103543"></a>

## GetMSPresetsName

Plugins/Bridge/Source/MegascansPlugin/Private/Utilities/MiscUtils.h, строка 19 · prototype

```
FString GetMSPresetsName()
```

[Разбор связанной реализации](symbols-0104.md#sym-103519)

<a id="sym-103544"></a>

## CopyMSPresets

Plugins/Bridge/Source/MegascansPlugin/Private/Utilities/MiscUtils.h, строка 20 · prototype

```
void CopyMSPresets()
```

[Разбор связанной реализации](symbols-0104.md#sym-103522)

<a id="sym-103545"></a>

## CopyPresetTextures

Plugins/Bridge/Source/MegascansPlugin/Private/Utilities/MiscUtils.h, строка 21 · prototype

```
bool CopyPresetTextures()
```

[Разбор связанной реализации](symbols-0104.md#sym-103521)

<a id="sym-103546"></a>

## CopyUassetFiles

Plugins/Bridge/Source/MegascansPlugin/Private/Utilities/MiscUtils.h, строка 22 · prototype

```
void CopyUassetFiles(TArray<FString> FilesToCopy,FString DestinationDirectory)
```

[Разбор связанной реализации](symbols-0104.md#sym-103533)

<a id="sym-103547"></a>

## CopyUassetFilesPlants

Plugins/Bridge/Source/MegascansPlugin/Private/Utilities/MiscUtils.h, строка 23 · prototype

```
void CopyUassetFilesPlants(TArray<FString> FilesToCopy,FString DestinationDirectory,const int8 & AssetTier)
```

[Разбор связанной реализации](symbols-0104.md#sym-103538)

<a id="sym-103548"></a>

## AssetUtils::FocusOnSelected

Plugins/Bridge/Source/MegascansPlugin/Private/Utilities/MiscUtils.h, строка 28 · prototype

```
void AssetUtils::FocusOnSelected(const FString & Path)
```

[Разбор связанной реализации](symbols-0104.md#sym-103523)

<a id="sym-103549"></a>

## AssetUtils::SavePackage

Plugins/Bridge/Source/MegascansPlugin/Private/Utilities/MiscUtils.h, строка 29 · prototype

```
void AssetUtils::SavePackage(UObject * SourceObject)
```

[Разбор связанной реализации](symbols-0104.md#sym-103524)

<a id="sym-103550"></a>

## AssetUtils::DeleteDirectory

Plugins/Bridge/Source/MegascansPlugin/Private/Utilities/MiscUtils.h, строка 30 · prototype

```
void AssetUtils::DeleteDirectory(FString TargetDirectory)
```

[Разбор связанной реализации](symbols-0104.md#sym-103525)

<a id="sym-103551"></a>

## AssetUtils::DeleteAsset

Plugins/Bridge/Source/MegascansPlugin/Private/Utilities/MiscUtils.h, строка 31 · prototype

```
bool AssetUtils::DeleteAsset(const FString & AssetPath)
```

[Разбор связанной реализации](symbols-0104.md#sym-103526)

<a id="sym-103552"></a>

## AssetUtils::GetAssetMetaData

Plugins/Bridge/Source/MegascansPlugin/Private/Utilities/MiscUtils.h, строка 32 · prototype

```
FUAssetMeta AssetUtils::GetAssetMetaData(const FString & JsonPath)
```

[Разбор связанной реализации](symbols-0104.md#sym-103527)

<a id="sym-103553"></a>

## AssetUtils::GetSelectedAssets

Plugins/Bridge/Source/MegascansPlugin/Private/Utilities/MiscUtils.h, строка 33 · prototype

```
TArray<UMaterialInstanceConstant * > AssetUtils::GetSelectedAssets(const FTopLevelAssetPath & AssetClass)
```

[Разбор связанной реализации](symbols-0104.md#sym-103528)

<a id="sym-103554"></a>

## AssetUtils::AddFoliageTypesToLevel

Plugins/Bridge/Source/MegascansPlugin/Private/Utilities/MiscUtils.h, строка 34 · prototype

```
void AssetUtils::AddFoliageTypesToLevel(TArray<FString> FoliageTypePaths)
```

[Разбор связанной реализации](symbols-0104.md#sym-103529)

<a id="sym-103555"></a>

## AssetUtils::ManageImportSettings

Plugins/Bridge/Source/MegascansPlugin/Private/Utilities/MiscUtils.h, строка 37 · prototype

```
void AssetUtils::ManageImportSettings(FUAssetMeta AssetMetaData)
```

[Разбор связанной реализации](symbols-0104.md#sym-103530)

Комментарий исходника

```
To manage import settings like Auto-Populate Foliage types etc.
```

<a id="sym-103556"></a>

## AssetUtils::SyncFolder

Plugins/Bridge/Source/MegascansPlugin/Private/Utilities/MiscUtils.h, строка 38 · prototype

```
void AssetUtils::SyncFolder(const FString & TargetFolder)
```

[Разбор связанной реализации](symbols-0104.md#sym-103534)

<a id="sym-103557"></a>

## AssetUtils::RegisterAsset

Plugins/Bridge/Source/MegascansPlugin/Private/Utilities/MiscUtils.h, строка 39 · prototype

```
void AssetUtils::RegisterAsset(const FString & PackagePath)
```

[Разбор связанной реализации](symbols-0104.md#sym-103535)

<a id="sym-103558"></a>

## AssetUtils::ConvertToVT

Plugins/Bridge/Source/MegascansPlugin/Private/Utilities/MiscUtils.h, строка 41 · prototype

```
void AssetUtils::ConvertToVT(FUAssetMeta AssetMetaData)
```

[Разбор связанной реализации](symbols-0104.md#sym-103536)

<a id="sym-103559"></a>

## AssetUtils::IsVTEnabled

Plugins/Bridge/Source/MegascansPlugin/Private/Utilities/MiscUtils.h, строка 42 · prototype

```
bool AssetUtils::IsVTEnabled()
```

[Разбор связанной реализации](symbols-0104.md#sym-103537)

<a id="sym-103560"></a>

## JsonUtils::GetImportType

Plugins/Bridge/Source/MegascansPlugin/Private/Utilities/MiscUtils.h, строка 48 · prototype

```
EAssetImportType JsonUtils::GetImportType(TSharedPtr<FJsonObject> ImportJsonObject)
```

[Разбор связанной реализации](symbols-0104.md#sym-103531)

<a id="sym-103561"></a>

## JsonUtils::ParseImportJson

Plugins/Bridge/Source/MegascansPlugin/Private/Utilities/MiscUtils.h, строка 49 · prototype

```
void JsonUtils::ParseImportJson(const FString & InputImportData)
```

Реализация для этой записи пока не установлена.

<a id="sym-103562"></a>

## JsonUtils::ParseUassetJson

Plugins/Bridge/Source/MegascansPlugin/Private/Utilities/MiscUtils.h, строка 50 · prototype

```
TSharedPtr<FUAssetData> JsonUtils::ParseUassetJson(TSharedPtr<FJsonObject> ImportJsonObject)
```

[Разбор связанной реализации](symbols-0104.md#sym-103532)

<a id="sym-103563"></a>

## UVersionInfoHandler::Get

Plugins/Bridge/Source/MegascansPlugin/Private/Utilities/VersionInfoHandler.cpp, строка 6 · function

```
UVersionInfoHandler * UVersionInfoHandler::Get()
```

AST · строки 6–9

```
8 Возвращает GetMutableDefault <UVersionInfoHandler>()
```

<a id="sym-103564"></a>

## UVersionInfoHandler::Get

Plugins/Bridge/Source/MegascansPlugin/Private/Utilities/VersionInfoHandler.h, строка 53 · prototype

```
UVersionInfoHandler * UVersionInfoHandler::Get()
```

[Разбор связанной реализации](symbols-0104.md#sym-103563)

<a id="sym-103565"></a>

## FAssetsImportController::FAssetsImportController

Plugins/Bridge/Source/MegascansPlugin/Public/AssetsImportController.h, строка 11 · prototype

```
FAssetsImportController::FAssetsImportController()
```

Явное объявление · строки 11–11

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-103566"></a>

## FAssetsImportController::Get

Plugins/Bridge/Source/MegascansPlugin/Public/AssetsImportController.h, строка 21 · prototype

```
UE_API TSharedPtr<FAssetsImportController> FAssetsImportController::Get()
```

[Разбор связанной реализации](symbols-0104.md#sym-103453)

<a id="sym-103567"></a>

## FAssetsImportController::DataReceived

Plugins/Bridge/Source/MegascansPlugin/Public/AssetsImportController.h, строка 22 · prototype

```
UE_API void FAssetsImportController::DataReceived(const FString DataFromBridge)
```

[Разбор связанной реализации](symbols-0104.md#sym-103454)

<a id="sym-103568"></a>

## DECLARE_DELEGATE_ThreeParams

Plugins/Bridge/Source/MegascansPlugin/Public/BridgeDragDropUtils.h, строка 12 · prototype

```
DECLARE_DELEGATE_ThreeParams(FOnAddProgressiveStageDataCallback,FAssetData AssetData,FString AssetId,AStaticMeshActor * SpawnedActor)
```

Явное объявление · строки 12–12

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnAddProgressiveStageDataCallback,FAssetData AssetData,FString AssetId,AStaticMeshActor * SpawnedActor). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:66  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-103569"></a>

## FBridgeDragDropImpl::SetOnAddProgressiveStageData

Plugins/Bridge/Source/MegascansPlugin/Public/BridgeDragDropUtils.h, строка 19 · prototype

```
UE_API void FBridgeDragDropImpl::SetOnAddProgressiveStageData(FOnAddProgressiveStageDataCallback InDelegate)
```

[Разбор связанной реализации](symbols-0104.md#sym-103458)

<a id="sym-103570"></a>

## FBridgeDragDrop::Initialize

Plugins/Bridge/Source/MegascansPlugin/Public/BridgeDragDropUtils.h, строка 25 · prototype

```
UE_API void FBridgeDragDrop::Initialize()
```

[Разбор связанной реализации](symbols-0104.md#sym-103457)

<a id="sym-103571"></a>

## IMegascansLiveLinkModule::Get

Plugins/Bridge/Source/MegascansPlugin/Public/IMegascansLiveLinkModule.h, строка 20 · function

```
IMegascansLiveLinkModule & IMegascansLiveLinkModule::Get()
```

Границы Ctags · строки 20–23

```
22 Возвращает FModuleManager::LoadModuleChecked<IMegascansLiveLinkModule>(MS_MODULE_NAME)
```

<a id="sym-103572"></a>

## IMegascansLiveLinkModule::IsAvailable

Plugins/Bridge/Source/MegascansPlugin/Public/IMegascansLiveLinkModule.h, строка 25 · function

```
bool IMegascansLiveLinkModule::IsAvailable()
```

AST · строки 25–28

```
27 Возвращает FModuleManager::Get().IsModuleLoaded(MS_MODULE_NAME)
```

<a id="sym-103573"></a>

## UMaterialPresetsSettings::PostEditChangeProperty

Plugins/Bridge/Source/MegascansPlugin/Public/MSSettings.h, строка 97 · prototype

```
void UMaterialPresetsSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyThatWillChange)
```

[Разбор связанной реализации](symbols-0104.md#sym-103488)

<a id="sym-103574"></a>

## MegascansSettingsWindow::OpenSettingsWindow

Plugins/Bridge/Source/MegascansPlugin/Public/SMSWindow.h, строка 20 · prototype

```
UE_API void MegascansSettingsWindow::OpenSettingsWindow()
```

[Разбор связанной реализации](symbols-0104.md#sym-103504)

<a id="sym-103575"></a>

## MegascansSettingsWindow::SaveSettings

Plugins/Bridge/Source/MegascansPlugin/Public/SMSWindow.h, строка 21 · prototype

```
UE_API void MegascansSettingsWindow::SaveSettings(const TSharedRef<SWindow> & Window,UMegascansSettings * MegascansSettings)
```

[Разбор связанной реализации](symbols-0104.md#sym-103505)

<a id="sym-103576"></a>

## FTCPServer::FTCPServer

Plugins/Bridge/Source/MegascansPlugin/Public/TCPServer.h, строка 21 · prototype

```
UE_API FTCPServer::FTCPServer()
```

[Разбор связанной реализации](symbols-0104.md#sym-103468)

<a id="sym-103577"></a>

## FTCPServer::~FTCPServer

Plugins/Bridge/Source/MegascansPlugin/Public/TCPServer.h, строка 22 · prototype

```
UE_API FTCPServer::~FTCPServer()
```

[Разбор связанной реализации](symbols-0104.md#sym-103469)

<a id="sym-103578"></a>

## FTCPServer::Init

Plugins/Bridge/Source/MegascansPlugin/Public/TCPServer.h, строка 23 · prototype

```
UE_API bool FTCPServer::Init()
```

[Разбор связанной реализации](symbols-0104.md#sym-103470)

<a id="sym-103579"></a>

## FTCPServer::Run

Plugins/Bridge/Source/MegascansPlugin/Public/TCPServer.h, строка 24 · prototype

```
UE_API uint32 FTCPServer::Run()
```

[Разбор связанной реализации](symbols-0104.md#sym-103471)

<a id="sym-103580"></a>

## FTCPServer::Stop

Plugins/Bridge/Source/MegascansPlugin/Public/TCPServer.h, строка 26 · function

```
void FTCPServer::Stop()
```

Выполняет присваивание Stopping из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 26–29

```
28 Записывает в Stopping значение true
```

<a id="sym-103581"></a>

## FTCPServer::RecvMessage

Plugins/Bridge/Source/MegascansPlugin/Public/TCPServer.h, строка 32 · prototype

```
UE_API bool FTCPServer::RecvMessage(FSocket * Socket,uint32 DataSize,FString & Message)
```

Реализация для этой записи пока не установлена.

<a id="sym-103582"></a>

## FTCPServer::HandleListenerConnectionAccepted

Plugins/Bridge/Source/MegascansPlugin/Public/TCPServer.h, строка 33 · prototype

```
UE_API bool FTCPServer::HandleListenerConnectionAccepted(class FSocket * ClientSocket,const FIPv4Endpoint & ClientEndpoint)
```

[Разбор связанной реализации](symbols-0104.md#sym-103472)

<a id="sym-103583"></a>

## FTCPServer::HandleIncomingSocket

Plugins/Bridge/Source/MegascansPlugin/Public/TCPServer.h, строка 41 · prototype

```
UE_API void FTCPServer::HandleIncomingSocket(FSocket * IncomingConnection)
```

Реализация для этой записи пока не установлена.

<a id="sym-103584"></a>

## IMPLEMENT_MODULE

Plugins/Cameras/CameraShakePreviewer/Source/CameraShakePreviewer/Private/CameraShakePreviewerModule.cpp, строка 21 · prototype

```
IMPLEMENT_MODULE(FCameraShakePreviewerModule,CameraShakePreviewer)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-103585"></a>

## UE::CameraShakePreviewer::Private::GetLevelViewport

Plugins/Cameras/CameraShakePreviewer/Source/CameraShakePreviewer/Private/CameraShakePreviewerModule.cpp, строка 28 · function

```
TSharedPtr<SLevelViewport> UE::CameraShakePreviewer::Private::GetLevelViewport()
```

AST · строки 28–38

```
30 Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::LoadModuleChecked<FLevelEditorModule>(LevelEditorModuleName);
32 Если (TSharedPtr<ILevelEditor> LevelEditor = LevelEditorModule.GetLevelEditorInstance().Pin())
34   Возвращает LevelEditor->GetActiveViewportInterface()
37 Возвращает nullptr
```

<a id="sym-103586"></a>

## UE::CameraShakePreviewer::Private::GetPerspectiveLevelEditorViewportClient

Plugins/Cameras/CameraShakePreviewer/Source/CameraShakePreviewer/Private/CameraShakePreviewerModule.cpp, строка 40 · function

```
FLevelEditorViewportClient * UE::CameraShakePreviewer::Private::GetPerspectiveLevelEditorViewportClient()
```

AST · строки 40–52

```
42 Если (TSharedPtr<SLevelViewport> ViewportInterface = GetLevelViewport())
44   Объявляет — FLevelEditorViewportClient* ViewportClient = &ViewportInterface->GetLevelViewportClient();
45   Если (ViewportClient->ViewportType == ELevelViewportType::LVT_Perspective)
47     Возвращает ViewportClient
51 Возвращает nullptr
```

<a id="sym-103587"></a>

## UE::CameraShakePreviewer::Private::GetLevelEditorViewportClient

Plugins/Cameras/CameraShakePreviewer/Source/CameraShakePreviewer/Private/CameraShakePreviewerModule.cpp, строка 54 · function

```
TSharedPtr<FEditorViewportClient> UE::CameraShakePreviewer::Private::GetLevelEditorViewportClient()
```

AST · строки 54–62

```
56 Если (TSharedPtr<SLevelViewport> ViewportInterface = GetLevelViewport())
58   Возвращает ViewportInterface->GetViewportClient()
61 Возвращает nullptr
```

<a id="sym-103588"></a>

## FCameraShakePreviewerCommands::FCameraShakePreviewerCommands

Plugins/Cameras/CameraShakePreviewer/Source/CameraShakePreviewer/Private/CameraShakePreviewerModule.cpp, строка 71 · function

```
FCameraShakePreviewerCommands::FCameraShakePreviewerCommands()
```

AST · строки 71–78

```
72 Инициализирует — : TCommands<FCameraShakePreviewerCommands>( TEXT("CameraShakePreviewer"), LOCTEXT("CameraShakePreviewerContextDescription", "Camera Shake Previewer"), TEXT("EditorViewport"), FAppStyle::GetAppStyleSetName())
77 Пустое тело функции.
```

<a id="sym-103589"></a>

## FCameraShakePreviewerCommands::RegisterCommands

Plugins/Cameras/CameraShakePreviewer/Source/CameraShakePreviewer/Private/CameraShakePreviewerModule.cpp, строка 80 · function

```
void FCameraShakePreviewerCommands::RegisterCommands()
```

AST · строки 80–83

```
82 Вызывает UI_COMMAND(ToggleCameraShakesPreview, "Allow Camera Shakes", "If enabled, allows the camera shakes previewer panel to apply shakes to this viewport", EUserInterfaceActionType::ToggleButton, FInputChord())
```

<a id="sym-103590"></a>

## FCameraShakePreviewerModule::StartupModule

Plugins/Cameras/CameraShakePreviewer/Source/CameraShakePreviewer/Private/CameraShakePreviewerModule.cpp, строка 89 · function

```
void FCameraShakePreviewerModule::StartupModule()
```

AST · строки 89–98

```
91 Вызывает FCameraShakePreviewerCommands::Register()
93 Если (ensure(FModuleManager::Get().IsModuleLoaded(UE::CameraShakePreviewer::Private::LevelEditorModuleName)))
95   Вызывает RegisterEditorTab()
96   Вызывает RegisterViewportOptionMenuExtender()
```

<a id="sym-103591"></a>

## FCameraShakePreviewerModule::ShutdownModule

Plugins/Cameras/CameraShakePreviewer/Source/CameraShakePreviewer/Private/CameraShakePreviewerModule.cpp, строка 100 · function

```
void FCameraShakePreviewerModule::ShutdownModule()
```

AST · строки 100–106

```
102 Вызывает UnregisterViewportOptionMenuExtender()
103 Вызывает UnregisterEditorTab()
105 Вызывает FCameraShakePreviewerCommands::Unregister()
```

<a id="sym-103592"></a>

## FCameraShakePreviewerModule::RegisterEditorTab

Plugins/Cameras/CameraShakePreviewer/Source/CameraShakePreviewer/Private/CameraShakePreviewerModule.cpp, строка 108 · function

```
void FCameraShakePreviewerModule::RegisterEditorTab()
```

AST · строки 108–130

```
110 Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::LoadModuleChecked<FLevelEditorModule>(UE::CameraShakePreviewer::Private::LevelEditorModuleName);
113 Записывает в LevelEditorTabManagerChangedHandle значение LevelEditorModule.OnTabManagerChanged().AddLambda([]() { // Add a new entry in the level editor's "Window" menu, which lets the user open the camera shake preview tool. FLevelEditorModule& LevelEditorModule = FModuleManager::GetModuleChecked<FLevelEditorModule>( UE::CameraShakePreviewer::Private::LevelEditorModuleName ); TSharedPtr<FTabManager> LevelEditorTabManager = LevelEditorModule.GetLevelEditorTabManager(); const IWorkspaceMenuStructure& MenuStructure = WorkspaceMenu::GetMenuStructure(); const FSlateIcon Icon(FAppStyle::GetAppStyleSetName(), "LevelViewport.ToggleActorPilotCameraView"); LevelEditorTabManager->RegisterTabSpawner("CameraShakePreviewer", FOnSpawnTab::CreateStatic(&FCameraShakePreviewerModule::CreateCameraShakePreviewerTab)) .SetDisplayName(LOCTEXT("CameraShakePreviewer", "Camera Shake Previewer")) .SetTooltipText(LOCTEXT("CameraShakePreviewerTooltipText", "Open the camera shake preview panel.")) .SetIcon(Icon) .SetGroup(WorkspaceMenu::GetMenuStructure().GetLevelEditorCinematicsCategory()); })
```

<a id="sym-103593"></a>

## FCameraShakePreviewerModule::RegisterEditorTab::__anon90b851ea0102

Plugins/Cameras/CameraShakePreviewer/Source/CameraShakePreviewer/Private/CameraShakePreviewerModule.cpp, строка 114 · function

```
FCameraShakePreviewerModule::RegisterEditorTab::__anon90b851ea0102()
```

Лямбда AST · строки 114–129

```
113 Захват лямбды — []
116 Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::GetModuleChecked<FLevelEditorModule>( UE::CameraShakePreviewer::Private::LevelEditorModuleName );
119 Объявляет — TSharedPtr<FTabManager> LevelEditorTabManager = LevelEditorModule.GetLevelEditorTabManager();
121 Объявляет — const IWorkspaceMenuStructure& MenuStructure = WorkspaceMenu::GetMenuStructure();
122 Объявляет — const FSlateIcon Icon(FAppStyle::GetAppStyleSetName(), "LevelViewport.ToggleActorPilotCameraView");
124 Вызывает LevelEditorTabManager->RegisterTabSpawner("CameraShakePreviewer", FOnSpawnTab::CreateStatic(&FCameraShakePreviewerModule::CreateCameraShakePreviewerTab)) .SetDisplayName(LOCTEXT("CameraShakePreviewer", "Camera Shake Previewer")) .SetTooltipText(LOCTEXT("CameraShakePreviewerTooltipText", "Open the camera shake preview panel.")) .SetIcon(Icon) .SetGroup(WorkspaceMenu::GetMenuStructure().GetLevelEditorCinematicsCategory())
```

<a id="sym-103594"></a>

## FCameraShakePreviewerModule::UnregisterEditorTab

Plugins/Cameras/CameraShakePreviewer/Source/CameraShakePreviewer/Private/CameraShakePreviewerModule.cpp, строка 132 · function

```
void FCameraShakePreviewerModule::UnregisterEditorTab()
```

AST · строки 132–140

```
134 Если (LevelEditorTabManagerChangedHandle.IsValid())
136   Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::GetModuleChecked<FLevelEditorModule>(UE::CameraShakePreviewer::Private::LevelEditorModuleName);
138   Вызывает LevelEditorModule.OnTabManagerChanged().Remove(LevelEditorTabManagerChangedHandle)
```

<a id="sym-103595"></a>

## FCameraShakePreviewerModule::RegisterViewportOptionMenuExtender

Plugins/Cameras/CameraShakePreviewer/Source/CameraShakePreviewer/Private/CameraShakePreviewerModule.cpp, строка 142 · function

```
void FCameraShakePreviewerModule::RegisterViewportOptionMenuExtender()
```

AST · строки 142–155

```
145 Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::LoadModuleChecked<FLevelEditorModule>(UE::CameraShakePreviewer::Private::LevelEditorModuleName);
148 Объявляет — FLevelEditorModule::FLevelEditorMenuExtender Extender = FLevelEditorModule::FLevelEditorMenuExtender::CreateRaw(this, &FCameraShakePreviewerModule::OnExtendLevelViewportOptionMenu);
149 Вызывает LevelEditorModule.GetAllLevelViewportOptionsMenuExtenders().Add(Extender)
150 Записывает в ViewportOptionsMenuExtenderHandle значение LevelEditorModule.GetAllLevelViewportOptionsMenuExtenders().Last().GetHandle()
152 Вызывает GEditor->OnLevelViewportClientListChanged().AddRaw(this, &FCameraShakePreviewerModule::OnLevelViewportClientListChanged)
154 Вызывает OnLevelViewportClientListChanged()
```

<a id="sym-103596"></a>

## FCameraShakePreviewerModule::UnregisterViewportOptionMenuExtender

Plugins/Cameras/CameraShakePreviewer/Source/CameraShakePreviewer/Private/CameraShakePreviewerModule.cpp, строка 157 · function

```
void FCameraShakePreviewerModule::UnregisterViewportOptionMenuExtender()
```

AST · строки 157–169

```
159 Вызывает UToolMenus::UnregisterOwner(this)
161 Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::GetModuleChecked<FLevelEditorModule>(UE::CameraShakePreviewer::Private::LevelEditorModuleName);
163 Вызывает LevelEditorModule.GetAllLevelViewportOptionsMenuExtenders().RemoveAll([this](const FLevelEditorModule::FLevelEditorMenuExtender& Extender) { return Extender.GetHandle() == ViewportOptionsMenuExtenderHandle; })
165 Если (GEditor)
167   Вызывает GEditor->OnLevelViewportClientListChanged().RemoveAll(this)
```

<a id="sym-103597"></a>

## FCameraShakePreviewerModule::UnregisterViewportOptionMenuExtender::__anon90b851ea0202

Plugins/Cameras/CameraShakePreviewer/Source/CameraShakePreviewer/Private/CameraShakePreviewerModule.cpp, строка 163 · function

```
FCameraShakePreviewerModule::UnregisterViewportOptionMenuExtender::__anon90b851ea0202(const FLevelEditorModule::FLevelEditorMenuExtender& Extender)
```

Лямбда AST · строки 163–163

```
163 Захват лямбды — [this]
163 Возвращает Extender.GetHandle() == ViewportOptionsMenuExtenderHandle
```

<a id="sym-103598"></a>

## FCameraShakePreviewerModule::OnExtendLevelViewportOptionMenu

Plugins/Cameras/CameraShakePreviewer/Source/CameraShakePreviewer/Private/CameraShakePreviewerModule.cpp, строка 171 · function

```
TSharedRef<FExtender> FCameraShakePreviewerModule::OnExtendLevelViewportOptionMenu(const TSharedRef<FUICommandList> CommandList)
```

AST · строки 171–192

```
173 Объявляет — TSharedRef<FExtender> Extender(new FExtender());
176 Вызывает Extender->AddMenuExtension( "LevelViewportViewportOptions2", EExtensionHook::After, nullptr, FMenuExtensionDelegate::CreateRaw(this, &FCameraShakePreviewerModule::CreateCameraShakeToggleOption) )
184 Вызывает Extender->AddMenuExtension( "CameraOptions", EExtensionHook::After, nullptr, FMenuExtensionDelegate::CreateRaw(this, &FCameraShakePreviewerModule::CreateCameraShakeToggleOption) )
191 Возвращает Extender
```

<a id="sym-103599"></a>

## FCameraShakePreviewerModule::OnLevelViewportClientListChanged

Plugins/Cameras/CameraShakePreviewer/Source/CameraShakePreviewer/Private/CameraShakePreviewerModule.cpp, строка 194 · function

```
void FCameraShakePreviewerModule::OnLevelViewportClientListChanged()
```

AST · строки 194–213

```
196 Объявляет — const TArray<FLevelEditorViewportClient*> LevelViewportClients = GEditor->GetLevelViewportClients();
198 Цикл — for (auto It = ViewportInfos.CreateIterator(); It; ++It)
200   Если (!LevelViewportClients.Contains(It.Key()))
202     Вызывает It.RemoveCurrent()
206 Перебор — for (FLevelEditorViewportClient* LevelViewportClient : LevelViewportClients)
208   Если (!ViewportInfos.Contains(LevelViewportClient))
210     Вызывает ViewportInfos.Add(LevelViewportClient, FViewportInfo{ false })
```

<a id="sym-103600"></a>

## FCameraShakePreviewerModule::CreateCameraShakeToggleOption

Plugins/Cameras/CameraShakePreviewer/Source/CameraShakePreviewer/Private/CameraShakePreviewerModule.cpp, строка 215 · function

```
void FCameraShakePreviewerModule::CreateCameraShakeToggleOption(FMenuBuilder & InMenuBuilder)
```

AST · строки 215–261

```
217 Объявляет — FUIAction ToggleCameraShakeAction;
219 Вызывает ToggleCameraShakeAction.ExecuteAction.BindLambda( [this]() { if (FLevelEditorViewportClient* ViewportClient = UE::CameraShakePreviewer::Private::GetPerspectiveLevelEditorViewportClient()) { ToggleCameraShakesPreview(ViewportClient); } } )
230 Вызывает ToggleCameraShakeAction.GetActionCheckState.BindLambda( [this]() -> ECheckBoxState { if (FLevelEditorViewportClient* ViewportClient = UE::CameraShakePreviewer::Private::GetPerspectiveLevelEditorViewportClient()) { if (HasCameraShakesPreview(ViewportClient)) { return ECheckBoxState::Checked; } } return ECheckBoxState::Unchecked; } )
247 Объявляет — TAttribute<EVisibility> VisibilityOverride = UE::UnrealEd::GetPerspectiveOnlyVisibility(UE::CameraShakePreviewer::Private::GetLevelEditorViewportClient());
249 Объявляет — TSharedPtr<FUICommandInfo> ToggleCameraShakesPreview = FCameraShakePreviewerCommands::Get().ToggleCameraShakesPreview;
250 Вызывает InMenuBuilder.AddMenuEntry( ToggleCameraShakesPreview->GetLabel(), ToggleCameraShakesPreview->GetDescription(), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "LevelViewport.ToggleCameraShakePreview"), ToggleCameraShakeAction, NAME_None, EUserInterfaceActionType::ToggleButton, NAME_None, FText(), VisibilityOverride )
```

<a id="sym-103601"></a>

## FCameraShakePreviewerModule::CreateCameraShakeToggleOption::__anon90b851ea0302

Plugins/Cameras/CameraShakePreviewer/Source/CameraShakePreviewer/Private/CameraShakePreviewerModule.cpp, строка 221 · function

```
FCameraShakePreviewerModule::CreateCameraShakeToggleOption::__anon90b851ea0302()
```

Лямбда AST · строки 221–227

```
220 Захват лямбды — [this]
222 Если (FLevelEditorViewportClient* ViewportClient = UE::CameraShakePreviewer::Private::GetPerspectiveLevelEditorViewportClient())
225   Вызывает ToggleCameraShakesPreview(ViewportClient)
```

<a id="sym-103602"></a>

## FCameraShakePreviewerModule::CreateCameraShakeToggleOption::__anon90b851ea0402

Plugins/Cameras/CameraShakePreviewer/Source/CameraShakePreviewer/Private/CameraShakePreviewerModule.cpp, строка 232 · function

```
ECheckBoxState FCameraShakePreviewerModule::CreateCameraShakeToggleOption::__anon90b851ea0402()
```

Лямбда AST · строки 232–243

```
231 Захват лямбды — [this]
233 Если (FLevelEditorViewportClient* ViewportClient = UE::CameraShakePreviewer::Private::GetPerspectiveLevelEditorViewportClient())
236   Если (HasCameraShakesPreview(ViewportClient))
238     Возвращает ECheckBoxState::Checked
242 Возвращает ECheckBoxState::Unchecked
```

<a id="sym-103603"></a>

## FCameraShakePreviewerModule::ToggleCameraShakesPreview

Plugins/Cameras/CameraShakePreviewer/Source/CameraShakePreviewer/Private/CameraShakePreviewerModule.cpp, строка 263 · function

```
void FCameraShakePreviewerModule::ToggleCameraShakesPreview(FLevelEditorViewportClient * ViewportClient)
```

AST · строки 263–270

```
265 Если (FViewportInfo* ViewportInfo = ViewportInfos.Find(ViewportClient))
267   Записывает в ViewportInfo->bPreviewCameraShakes значение !ViewportInfo->bPreviewCameraShakes
268   Вызывает OnTogglePreviewCameraShakes.Broadcast(FTogglePreviewCameraShakesParams{ ViewportClient, ViewportInfo->bPreviewCameraShakes })
```

<a id="sym-103604"></a>

## FCameraShakePreviewerModule::HasCameraShakesPreview

Plugins/Cameras/CameraShakePreviewer/Source/CameraShakePreviewer/Private/CameraShakePreviewerModule.cpp, строка 272 · function

```
bool FCameraShakePreviewerModule::HasCameraShakesPreview(FLevelEditorViewportClient * ViewportClient) const
```

AST · строки 272–276

```
274 Объявляет — const FViewportInfo* ViewportInfo = ViewportInfos.Find(ViewportClient);
275 Возвращает ViewportInfo != nullptr && ViewportInfo->bPreviewCameraShakes
```

<a id="sym-103605"></a>

## FCameraShakePreviewerModule::CreateCameraShakePreviewerTab

Plugins/Cameras/CameraShakePreviewer/Source/CameraShakePreviewer/Private/CameraShakePreviewerModule.cpp, строка 278 · function

```
TSharedRef<SDockTab> FCameraShakePreviewerModule::CreateCameraShakePreviewerTab(const FSpawnTabArgs & Args)
```

AST · строки 278–285

```
280 Возвращает SNew(SDockTab) .TabRole(ETabRole::PanelTab) [ SNew(SCameraShakePreviewer) ]
```

<a id="sym-103606"></a>

## UE::Sequencer::FindCameraShakePreviewerWorld

Plugins/Cameras/CameraShakePreviewer/Source/CameraShakePreviewer/Private/SCameraShakePreviewer.cpp, строка 23 · function

```
UWorld * UE::Sequencer::FindCameraShakePreviewerWorld()
```

AST · строки 23–33

```
25 Перебор — for (const FWorldContext& Context : GEngine->GetWorldContexts())
27   Если (Context.WorldType == EWorldType::Editor)
29     Возвращает Context.World()
32 Возвращает nullptr
```

<a id="sym-103607"></a>

## FCameraShakeData::AddReferencedObjects

Plugins/Cameras/CameraShakePreviewer/Source/CameraShakePreviewer/Private/SCameraShakePreviewer.cpp, строка 51 · function

```
void FCameraShakeData::AddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление Collector.AddReferencedObject с аргументами ShakeInstance. Сам вызов записан как отдельная инструкция.

AST · строки 51–54

```
53 Вызывает Collector.AddReferencedObject(ShakeInstance)
```

<a id="sym-103608"></a>

## FCameraShakeData::GetReferencerName

Plugins/Cameras/CameraShakePreviewer/Source/CameraShakePreviewer/Private/SCameraShakePreviewer.cpp, строка 55 · function

```
FString FCameraShakeData::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FCameraShakeData". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–58

```
57 Возвращает TEXT("FCameraShakeData")
```

<a id="sym-103609"></a>

## FCameraShakePreviewUpdater::FCameraShakePreviewUpdater

Plugins/Cameras/CameraShakePreviewer/Source/CameraShakePreviewer/Private/SCameraShakePreviewer.cpp, строка 61 · function

```
FCameraShakePreviewUpdater::FCameraShakePreviewUpdater(UWorld * InWorld)
```

AST · строки 61–64

```
62 Инициализирует — : Previewer(InWorld)
63 Пустое тело функции.
```

<a id="sym-103610"></a>

## FCameraShakePreviewUpdater::~FCameraShakePreviewUpdater

Plugins/Cameras/CameraShakePreviewer/Source/CameraShakePreviewer/Private/SCameraShakePreviewer.cpp, строка 66 · function

```
FCameraShakePreviewUpdater::~FCameraShakePreviewUpdater()
```

Передаёт управление Previewer.UnRegisterViewModifiers без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 66–69

```
68 Вызывает Previewer.UnRegisterViewModifiers()
```

<a id="sym-103611"></a>

## FCameraShakePreviewUpdater::Tick

Plugins/Cameras/CameraShakePreviewer/Source/CameraShakePreviewer/Private/SCameraShakePreviewer.cpp, строка 71 · function

```
void FCameraShakePreviewUpdater::Tick(float DeltaTime)
```

Передаёт управление Previewer.Update с аргументами DeltaTime, true. Сам вызов записан как отдельная инструкция.

AST · строки 71–74

```
73 Вызывает Previewer.Update(DeltaTime, true)
```

<a id="sym-103612"></a>

## FCameraShakePreviewUpdater::AddCameraShake

Plugins/Cameras/CameraShakePreviewer/Source/CameraShakePreviewer/Private/SCameraShakePreviewer.cpp, строка 76 · function

```
UCameraShakeBase * FCameraShakePreviewUpdater::AddCameraShake(TSubclassOf<UCameraShakeBase> ShakeClass,const FAddCameraShakeParams & Params)
```

AST · строки 76–85

```
78 Объявляет — FCameraShakePreviewerAddParams ActualParams;
79 Записывает в ActualParams.ShakeClass значение ShakeClass
80 Записывает в ActualParams.SourceComponent значение Params.SourceComponent
81 Записывает в ActualParams.Scale значение Params.Scale
82 Записывает в ActualParams.PlaySpace значение Params.PlaySpace
83 Записывает в ActualParams.UserPlaySpaceRot значение Params.UserPlaySpaceRot
84 Возвращает Previewer.AddCameraShake(ActualParams)
```

<a id="sym-103613"></a>

## FCameraShakePreviewUpdater::RemoveAllCameraShakesFromSource

Plugins/Cameras/CameraShakePreviewer/Source/CameraShakePreviewer/Private/SCameraShakePreviewer.cpp, строка 87 · function

```
void FCameraShakePreviewUpdater::RemoveAllCameraShakesFromSource(const UCameraShakeSourceComponent * SourceComponent)
```

Передаёт управление Previewer.RemoveAllCameraShakesFromSource с аргументами SourceComponent. Сам вызов записан как отдельная инструкция.

AST · строки 87–90

```
89 Вызывает Previewer.RemoveAllCameraShakesFromSource(SourceComponent)
```

<a id="sym-103614"></a>

## FCameraShakePreviewUpdater::GetActiveCameraShakes

Plugins/Cameras/CameraShakePreviewer/Source/CameraShakePreviewer/Private/SCameraShakePreviewer.cpp, строка 92 · function

```
void FCameraShakePreviewUpdater::GetActiveCameraShakes(TArray<FActiveCameraShakeInfo> & ActiveCameraShakes) const
```

Передаёт управление Previewer.GetActiveCameraShakes с аргументами ActiveCameraShakes. Сам вызов записан как отдельная инструкция.

AST · строки 92–95

```
94 Вызывает Previewer.GetActiveCameraShakes(ActiveCameraShakes)
```

<a id="sym-103615"></a>

## FCameraShakePreviewUpdater::RemoveCameraShake

Plugins/Cameras/CameraShakePreviewer/Source/CameraShakePreviewer/Private/SCameraShakePreviewer.cpp, строка 97 · function

```
void FCameraShakePreviewUpdater::RemoveCameraShake(UCameraShakeBase * ShakeInstance)
```

Передаёт управление Previewer.RemoveCameraShake с аргументами ShakeInstance. Сам вызов записан как отдельная инструкция.

AST · строки 97–100

```
99 Вызывает Previewer.RemoveCameraShake(ShakeInstance)
```

<a id="sym-103616"></a>

## FCameraShakePreviewUpdater::RemoveAllCameraShakes

Plugins/Cameras/CameraShakePreviewer/Source/CameraShakePreviewer/Private/SCameraShakePreviewer.cpp, строка 102 · function

```
void FCameraShakePreviewUpdater::RemoveAllCameraShakes()
```

Передаёт управление Previewer.RemoveAllCameraShakes без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 102–105

```
104 Вызывает Previewer.RemoveAllCameraShakes()
```

<a id="sym-103617"></a>

## SCameraShakeRow::SLATE_BEGIN_ARGS

Plugins/Cameras/CameraShakePreviewer/Source/CameraShakePreviewer/Private/SCameraShakePreviewer.cpp, строка 113 · function

```
SCameraShakeRow::SLATE_BEGIN_ARGS(SCameraShakeRow)
```

AST · строки 113–113

```
113 Пустое тело функции.
```

<a id="sym-103618"></a>

## SCameraShakeRow::SLATE_ARGUMENT

Plugins/Cameras/CameraShakePreviewer/Source/CameraShakePreviewer/Private/SCameraShakePreviewer.cpp, строка 114 · function

```
SCameraShakeRow::SLATE_ARGUMENT(TSharedPtr<FCameraShakeData>,CameraShake)
```

Границы Ctags · строки 114–124

```
119 Записывает в CameraShake значение Args._CameraShake
121 Вызывает FSuperRowType::Construct( FSuperRowType::FArguments().Padding(1.0f), OwnerTableView)
```

<a id="sym-103619"></a>

## SCameraShakeRow::GenerateWidgetForColumn

Plugins/Cameras/CameraShakePreviewer/Source/CameraShakePreviewer/Private/SCameraShakePreviewer.cpp, строка 126 · function

```
TSharedRef<SWidget> SCameraShakeRow::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 126–165

```
128 Если (ColumnName == TEXT("CameraShakeName"))
130   Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(12.0f, 10.0f) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(this, &SCameraShakeRow::GetCameraShakeName) ]
140 Иначе
140   Если (ColumnName == TEXT("SceneActorName"))
142     Возвращает SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .Padding(12.0f, 10.0f) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(this, &SCameraShakeRow::GetOwnerActorName) ]
152   Иначе
152     Если (ColumnName == TEXT("Status"))
154       Возвращает SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .Padding(12.0f, 10.0f) .VAlign(VAlign_Bottom) [ SNew(STextBlock) .Text(this, &SCameraShakeRow::GetCameraShakeStatus) ]
164 Возвращает SNullWidget::NullWidget
```

<a id="sym-103620"></a>

## SCameraShakeRow::GetCameraShakeName

Plugins/Cameras/CameraShakePreviewer/Source/CameraShakePreviewer/Private/SCameraShakePreviewer.cpp, строка 168 · function

```
FText SCameraShakeRow::GetCameraShakeName() const
```

AST · строки 168–175

```
170 Если (CameraShake->ShakeClass != nullptr)
172   Возвращает FText::FromString(CameraShake->ShakeClass->GetName())
174 Возвращает FText::FromString("<None>")
```

<a id="sym-103621"></a>

## SCameraShakeRow::GetOwnerActorName

Plugins/Cameras/CameraShakePreviewer/Source/CameraShakePreviewer/Private/SCameraShakePreviewer.cpp, строка 177 · function

```
FText SCameraShakeRow::GetOwnerActorName() const
```

AST · строки 177–187

```
179 Если (CameraShake->SourceComponent.IsValid())
181   Если (const AActor* Actor = CameraShake->SourceComponent->GetOwner())
183     Возвращает FText::FromString(Actor->GetName())
186 Возвращает FText::GetEmpty()
```

<a id="sym-103622"></a>

## SCameraShakeRow::GetCameraShakeStatus

Plugins/Cameras/CameraShakePreviewer/Source/CameraShakePreviewer/Private/SCameraShakePreviewer.cpp, строка 189 · function

```
FText SCameraShakeRow::GetCameraShakeStatus() const
```

AST · строки 189–196

```
191 Если (CameraShake->bIsHidden)
193   Возвращает FText::FromString("(Hidden)")
195 Возвращает CameraShake->bIsPlaying ? FText::FromString("Playing") : FText::FromString("Stopped")
```

<a id="sym-103623"></a>

## SCameraShakePreviewer::Construct

Plugins/Cameras/CameraShakePreviewer/Source/CameraShakePreviewer/Private/SCameraShakePreviewer.cpp, строка 201 · function

```
void SCameraShakePreviewer::Construct(const FArguments & InArgs)
```

AST · строки 201–309

```
203 Операция — ChildSlot [ SNew(SVerticalBox) +SVerticalBox::Slot() .FillHeight(1.f) [ SAssignNew(CameraShakesListView, SListView<TSharedPtr<FCameraShakeData>>) .ListItemsSource(&CameraShakes) .OnGenerateRow(this, &SCameraShakePreviewer::OnCameraShakesListGenerateRowWidget) .OnSelectionChanged(this, &SCameraShakePreviewer::OnCameraShakesListSectionChanged) .HeaderRow ( SNew(SHeaderRow) + SHeaderRow::Column("CameraShakeName") .DefaultLabel(LOCTEXT("CameraShakeName", "Camera Shake Name")) .FillWidth(0.3f) +SHeaderRow::Column("SceneActorName") .DefaultLabel(LOCTEXT("SceneActorName", "Scene Actor Name")) .FillWidth(0.3f) +SHeaderRow::Column("Status") .DefaultLabel(LOCTEXT("Status", "Status")) .FillWidth(0.3f) ) ] +SVerticalBox::Slot() .AutoHeight() [ SNew(SBorder) .BorderImage(FCoreStyle::Get().GetBrush("ToolPanel.GroupBorder")) .Padding(1.0f) [ SNew(SWrapBox) .UseAllottedSize(true) +SWrapBox::Slot() .Padding(FMargin(2.0f)) [ SNew(SButton) .OnClicked(this, &SCameraShakePreviewer::OnPlayStopAllShakes) .ButtonStyle(FAppStyle::Get(), "FlatButton.Success") .HAlign(HAlign_Center) .Text(LOCTEXT("PlayStopAllShakes", "Play/Stop All")) .ToolTipText(LOCTEXT("PlayStopAllShakesTooltip", "Play/stop all shakes in the list")) ] +SWrapBox::Slot() .Padding(FMargin(2.0f)) [ SAssignNew(PlayStopSelectedButton, SButton) .OnClicked(this, &SCameraShakePreviewer::OnPlayStopSelectedShake) .IsEnabled(false) .Text(LOCTEXT("PlayStopSelectedShake", "Play/Stop Selected")) .ToolTipText(LOCTEXT("PlayStopSelectedShakeTooltip", "Play/stop select shake")) ] + SWrapBox::Slot() .Padding(FMargin(2.0f)) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("ActiveViewport", "Active Viewport:")) ] +SWrapBox::Slot() .Padding(FMargin(2.0f)) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(this, &SCameraShakePreviewer::GetActiveViewportName) ] + SWrapBox::Slot() .Padding(FMargin(2.0f)) .VAlign(VAlign_Center) [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), TEXT("Log.Warning")) .Text(this, &SCameraShakePreviewer::GetActiveViewportWarnings) ] ] ] ]
283 Записывает в CameraShakePreviewerModule значение &FModuleManager::GetModuleChecked<FCameraShakePreviewerModule>("CameraShakePreviewer")
284 Вызывает CameraShakePreviewerModule->OnTogglePreviewCameraShakes.AddSP(this, &SCameraShakePreviewer::OnTogglePreviewCameraShakes)
287 Вызывает FEditorDelegates::MapChange.AddSP(this, &SCameraShakePreviewer::OnMapChange)
288 Вызывает FEditorDelegates::NewCurrentLevel.AddSP(this, &SCameraShakePreviewer::OnNewCurrentLevel)
290 Вызывает FWorldDelegates::LevelAddedToWorld.AddSP(this, &SCameraShakePreviewer::OnLevelAdded)
291 Вызывает FWorldDelegates::LevelRemovedFromWorld.AddSP(this, &SCameraShakePreviewer::OnLevelRemoved)
293 Если (GEngine != nullptr)
295   Вызывает GEngine->OnLevelActorListChanged().AddSP(this, &SCameraShakePreviewer::OnLevelActorListChanged)
296   Вызывает GEngine->OnLevelActorAdded().AddSP(this, &SCameraShakePreviewer::OnLevelActorsAdded)
297   Вызывает GEngine->OnLevelActorDeleted().AddSP(this, &SCameraShakePreviewer::OnLevelActorsRemoved)
299 Если (GEditor != nullptr)
301   Вызывает GEditor->RegisterForUndo(this)
302   Вызывает GEditor->OnLevelViewportClientListChanged().AddSP(this, &SCameraShakePreviewer::OnLevelViewportClientListChanged)
306 Вызывает UpdateActiveViewportAndWorld()
307 Вызывает Populate()
308 Записывает в bNeedsRefresh значение false
```

<a id="sym-103624"></a>

## SCameraShakePreviewer::~SCameraShakePreviewer

Plugins/Cameras/CameraShakePreviewer/Source/CameraShakePreviewer/Private/SCameraShakePreviewer.cpp, строка 311 · function

```
SCameraShakePreviewer::~SCameraShakePreviewer()
```

AST · строки 311–334

```
313 Записывает в CameraShakePreviewUpdater значение nullptr
315 Вызывает FEditorDelegates::MapChange.RemoveAll(this)
316 Вызывает FEditorDelegates::NewCurrentLevel.RemoveAll(this)
318 Если (GEditor != nullptr)
320   Вызывает GEditor->UnregisterForUndo(this)
321   Вызывает GEditor->OnLevelViewportClientListChanged().RemoveAll(this)
323 Если (GEngine != nullptr)
325   Вызывает GEngine->OnLevelActorListChanged().RemoveAll(this)
326   Вызывает GEngine->OnLevelActorAdded().RemoveAll(this)
327   Вызывает GEngine->OnLevelActorDeleted().RemoveAll(this)
330 Вызывает FWorldDelegates::LevelAddedToWorld.RemoveAll(this)
331 Вызывает FWorldDelegates::LevelRemovedFromWorld.RemoveAll(this)
333 Вызывает CameraShakePreviewerModule->OnTogglePreviewCameraShakes.RemoveAll(this)
```

<a id="sym-103625"></a>

## SCameraShakePreviewer::OnCameraShakesListGenerateRowWidget

Plugins/Cameras/CameraShakePreviewer/Source/CameraShakePreviewer/Private/SCameraShakePreviewer.cpp, строка 336 · function

```
TSharedRef<ITableRow> SCameraShakePreviewer::OnCameraShakesListGenerateRowWidget(TSharedPtr<FCameraShakeData> CameraShake,const TSharedRef<STableViewBase> & OwnerTable) const
```

AST · строки 336–340

```
338 Возвращает SNew(SCameraShakeRow, OwnerTable) .CameraShake(CameraShake)
```

<a id="sym-103626"></a>

## SCameraShakePreviewer::Populate

Plugins/Cameras/CameraShakePreviewer/Source/CameraShakePreviewer/Private/SCameraShakePreviewer.cpp, строка 342 · function

```
void SCameraShakePreviewer::Populate()
```

AST · строки 342–418

```
344 Объявляет — UWorld* CurrentWorld = WeakCurrentWorld.Get();
345 Если (!ensureMsgf(CurrentWorld, TEXT("Could not find current world instance.")))
347   Завершает вызов без значения
351 Объявляет — TArray<UCameraShakeSourceComponent*> ShakeSourceComponents;
352 Перебор — for (ULevel* Level : CurrentWorld->GetLevels())
354   Если (!Level->bIsVisible)
356     Переходит к следующей итерации — continue;
359   Перебор — for (AActor* Actor : Level->Actors)
361     Объявляет — ACameraShakeSourceActor* ShakeSourceActor = Cast<ACameraShakeSourceActor>(Actor);
362     Если (ShakeSourceActor != nullptr)
364       Если (UCameraShakeSourceComponent* ShakeSourceComponent = ShakeSourceActor->GetCameraShakeSourceComponent())
366         Вызывает ShakeSourceComponents.Add(ShakeSourceComponent)
371 Объявляет — TSet<UCameraShakeSourceComponent*> ShakeSourceComponentsSet(ShakeSourceComponents);
374 Объявляет — TSet<TSharedPtr<FCameraShakeData>> RemovedShakes;
375 Объявляет — TSet<UCameraShakeSourceComponent*> PreviousShakeSourceComponentsSet;
376 Перебор — for (TSharedPtr<FCameraShakeData> CameraShake : CameraShakes)
378   Если (CameraShake->SourceComponent.IsValid())
380     Объявляет — UCameraShakeSourceComponent* ShakeSourceComponent = CameraShake->SourceComponent.Get();
381     Если (ShakeSourceComponentsSet.Contains(ShakeSourceComponent))
383       Вызывает PreviousShakeSourceComponentsSet.Add(ShakeSourceComponent)
385     Иначе
387       Вызывает RemovedShakes.Add(CameraShake)
390   Иначе
390     Если (CameraShake->SourceComponent.IsStale())
392       Вызывает RemovedShakes.Add(CameraShake)
398 Перебор — for (TSharedPtr<FCameraShakeData> RemovedShake : RemovedShakes)
400   Если (RemovedShake->SourceComponent.IsValid())
402     Вызывает CameraShakePreviewUpdater->RemoveAllCameraShakesFromSource(RemovedShake->SourceComponent.Get())
404   Вызывает CameraShakes.Remove(RemovedShake)
408 Объявляет — TSet<UCameraShakeSourceComponent*> NewShakeSourceComponents = ShakeSourceComponentsSet.Difference(PreviousShakeSourceComponentsSet);
409 Перебор — for (UCameraShakeSourceComponent* ShakeSourceComponent : NewShakeSourceComponents)
411   Объявляет — TSharedPtr<FCameraShakeData> CameraShake = MakeShared<FCameraShakeData>();
412   Записывает в CameraShake->ShakeClass значение ShakeSourceComponent->CameraShake
413   Записывает в CameraShake->SourceComponent значение ShakeSourceComponent
414   Вызывает CameraShakes.Add(CameraShake)
417 Вызывает CameraShakesListView->RequestListRefresh()
```

<a id="sym-103627"></a>

## SCameraShakePreviewer::Refresh

Plugins/Cameras/CameraShakePreviewer/Source/CameraShakePreviewer/Private/SCameraShakePreviewer.cpp, строка 420 · function

```
void SCameraShakePreviewer::Refresh()
```

Выполняет присваивание bNeedsRefresh из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 420–423

```
422 Записывает в bNeedsRefresh значение true
```

<a id="sym-103628"></a>

## SCameraShakePreviewer::Tick

Plugins/Cameras/CameraShakePreviewer/Source/CameraShakePreviewer/Private/SCameraShakePreviewer.cpp, строка 425 · function

```
void SCameraShakePreviewer::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 425–498

```
427 Вызывает SCompoundWidget::Tick(AllottedGeometry, InCurrentTime, InDeltaTime)
430 Вызывает UpdateActiveViewportAndWorld()
433 Если (bNeedsRefresh)
435   Вызывает Populate()
436   Записывает в bNeedsRefresh значение false
440 Объявляет — TArray<FActiveCameraShakeInfo> ActiveCameraShakes;
441 Вызывает CameraShakePreviewUpdater->GetActiveCameraShakes(ActiveCameraShakes)
442 Перебор — for (TSharedPtr<FCameraShakeData> CameraShake : CameraShakes)
444   Если (CameraShake->SourceComponent.IsValid())
446     Объявляет — UCameraShakeSourceComponent* ShakeSourceComponent = CameraShake->SourceComponent.Get();
449     Если (AActor* ShakeSourceActor = ShakeSourceComponent->GetOwner())
451       Объявляет — const bool bIsHidden = ShakeSourceActor->IsHiddenEd();
452       Записывает в CameraShake->bIsHidden значение bIsHidden
453       Если (bIsHidden && CameraShake->bIsPlaying)
455         Вызывает CameraShakePreviewUpdater->RemoveAllCameraShakesFromSource(ShakeSourceComponent)
456         Записывает в CameraShake->bIsPlaying значение false
461     Если (ShakeSourceComponent->CameraShake != CameraShake->ShakeClass)
466       Записывает в CameraShake->ShakeClass значение ShakeSourceComponent->CameraShake
467       Записывает в CameraShake->ShakeInstance значение nullptr
469       Вызывает CameraShakePreviewUpdater->RemoveAllCameraShakesFromSource(ShakeSourceComponent)
471       Если (CameraShake->bIsPlaying)
473         Если (ShakeSourceComponent->CameraShake != nullptr)
475           Вызывает PlayCameraShake(CameraShake)
477         Иначе
479           Записывает в CameraShake->bIsPlaying значение false
485     Если (CameraShake->bIsPlaying && CameraShake->ShakeInstance != nullptr)
487       Если (!ActiveCameraShakes.ContainsByPredicate( [CameraShake](const FActiveCameraShakeInfo& ShakeInfo) { return ShakeInfo.ShakeInstance == CameraShake->ShakeInstance; }))
493         Записывает в CameraShake->bIsPlaying значение false
```

<a id="sym-103629"></a>

## SCameraShakePreviewer::Tick::__anon7ee16c570102

Plugins/Cameras/CameraShakePreviewer/Source/CameraShakePreviewer/Private/SCameraShakePreviewer.cpp, строка 489 · function

```
SCameraShakePreviewer::Tick::__anon7ee16c570102(const FActiveCameraShakeInfo& ShakeInfo)
```

Лямбда AST · строки 489–491

```
488 Захват лямбды — [CameraShake]
490 Возвращает ShakeInfo.ShakeInstance == CameraShake->ShakeInstance
```

<a id="sym-103630"></a>

## SCameraShakePreviewer::UpdateActiveViewportAndWorld

Plugins/Cameras/CameraShakePreviewer/Source/CameraShakePreviewer/Private/SCameraShakePreviewer.cpp, строка 500 · function

```
void SCameraShakePreviewer::UpdateActiveViewportAndWorld()
```

AST · строки 500–554

```
502 Если (!GEditor)
504   Записывает в ActiveViewportIndex значение INDEX_NONE
505   Записывает в WeakCurrentWorld значение nullptr
506   Вызывает CameraShakePreviewUpdater.Reset()
507   Завершает вызов без значения
511 Записывает в ActiveViewportIndex значение 0
512 Записывает в ActiveViewportClient значение nullptr
513 Объявляет — FViewport* const ActiveViewport = GEditor->GetActiveViewport();
514 Перебор — for (FLevelEditorViewportClient* ViewportClient : GEditor->GetLevelViewportClients())
516   Если (ViewportClient->Viewport == ActiveViewport)
518     Записывает в ActiveViewportClient значение ViewportClient
519     Выходит из ближайшего цикла или switch — break;
521   Операция — ++ActiveViewportIndex
523 Если (!ActiveViewportClient)
525   Записывает в ActiveViewportIndex значение INDEX_NONE
530 Объявляет — UWorld* const PreviousWorld = WeakCurrentWorld.Get();
531 Объявляет — UWorld* const NewWorld = UE::Sequencer::FindCameraShakePreviewerWorld();
532 Если (PreviousWorld != NewWorld)
534   Если (NewWorld)
536     Вызывает CameraShakePreviewUpdater.Reset(new FCameraShakePreviewUpdater(NewWorld))
539     Вызывает CameraShakePreviewUpdater->GetPreviewer().RegisterViewModifiers( [this, NewWorld](FLevelEditorViewportClient* LevelVC) { return LevelVC->GetWorld() == NewWorld && CameraShakePreviewerModule->HasCameraShakesPreview(LevelVC); }, // Pass false to help the Mac compiler along. false)
548   Иначе
550     Вызывает CameraShakePreviewUpdater.Reset()
553 Записывает в WeakCurrentWorld значение NewWorld
```

<a id="sym-103631"></a>

## SCameraShakePreviewer::UpdateActiveViewportAndWorld::__anon7ee16c570202

Plugins/Cameras/CameraShakePreviewer/Source/CameraShakePreviewer/Private/SCameraShakePreviewer.cpp, строка 541 · function

```
SCameraShakePreviewer::UpdateActiveViewportAndWorld::__anon7ee16c570202(FLevelEditorViewportClient* LevelVC)
```

Лямбда AST · строки 541–544

```
540 Захват лямбды — [this, NewWorld]
542 Возвращает LevelVC->GetWorld() == NewWorld && CameraShakePreviewerModule->HasCameraShakesPreview(LevelVC)
```

<a id="sym-103632"></a>

## SCameraShakePreviewer::OnTogglePreviewCameraShakes

Plugins/Cameras/CameraShakePreviewer/Source/CameraShakePreviewer/Private/SCameraShakePreviewer.cpp, строка 556 · function

```
void SCameraShakePreviewer::OnTogglePreviewCameraShakes(const FTogglePreviewCameraShakesParams & Params)
```

AST · строки 556–569

```
558 Если (Params.ViewportClient && Params.ViewportClient->GetWorld() == WeakCurrentWorld)
560   Если (Params.bPreviewCameraShakes)
562     Вызывает CameraShakePreviewUpdater->GetPreviewer().RegisterViewModifier(Params.ViewportClient)
564   Иначе
564     Если (!Params.bPreviewCameraShakes)
566       Вызывает CameraShakePreviewUpdater->GetPreviewer().UnRegisterViewModifier(Params.ViewportClient)
```

<a id="sym-103633"></a>

## SCameraShakePreviewer::OnCameraShakesListSectionChanged

Plugins/Cameras/CameraShakePreviewer/Source/CameraShakePreviewer/Private/SCameraShakePreviewer.cpp, строка 571 · function

```
void SCameraShakePreviewer::OnCameraShakesListSectionChanged(TSharedPtr<FCameraShakeData> Entry,ESelectInfo::Type SelectInfo) const
```

AST · строки 571–581

```
573 Вызывает PlayStopSelectedButton->SetEnabled(Entry != nullptr)
575 Вызывает GEditor->SelectNone(true, true, false)
576 Если (Entry != nullptr && Entry->SourceComponent.IsValid())
578   Объявляет — AActor* SourceActor = Entry->SourceComponent.Get()->GetOwner();
579   Вызывает GEditor->SelectActor(SourceActor, true, true)
```

<a id="sym-103634"></a>

## SCameraShakePreviewer::GetActiveViewportName

Plugins/Cameras/CameraShakePreviewer/Source/CameraShakePreviewer/Private/SCameraShakePreviewer.cpp, строка 583 · function

```
FText SCameraShakePreviewer::GetActiveViewportName() const
```

AST · строки 583–590

```
585 Если (ActiveViewportIndex != INDEX_NONE)
587   Возвращает FText::FromString(LexToString(ActiveViewportIndex + 1))
589 Возвращает FText::FromString("<None>")
```

<a id="sym-103635"></a>

## SCameraShakePreviewer::GetActiveViewportWarnings

Plugins/Cameras/CameraShakePreviewer/Source/CameraShakePreviewer/Private/SCameraShakePreviewer.cpp, строка 592 · function

```
FText SCameraShakePreviewer::GetActiveViewportWarnings() const
```

AST · строки 592–617

```
594 Объявляет — FText Warnings;
595 Если (ActiveViewportClient != nullptr)
597   Объявляет — FText Delimiter = FText::FromString(", ");
598   Если (!CameraShakePreviewerModule->HasCameraShakesPreview(ActiveViewportClient))
601     Объявляет — FText Warning = LOCTEXT("ActiveViewportPreviewShakesOffWarning", "Camera shakes previewing is off");
602     Записывает в Warnings значение Warnings.IsEmpty() ? Warning : FText::Join(Delimiter, Warnings, Warning)
604   Если (!ActiveViewportClient->IsRealtime())
608     Объявляет — FText Warning = LOCTEXT("ActiveViewportRealtimeOffWarning", "Real-time mode is off");
609     Записывает в Warnings значение Warnings.IsEmpty() ? Warning : FText::Join(Delimiter, Warnings, Warning)
612 Иначе
614   Записывает в Warnings значение LOCTEXT("NoActiveViewportWarning", "No active viewport")
616 Возвращает Warnings
```

<a id="sym-103636"></a>

## SCameraShakePreviewer::OnPlayStopAllShakes

Plugins/Cameras/CameraShakePreviewer/Source/CameraShakePreviewer/Private/SCameraShakePreviewer.cpp, строка 619 · function

```
FReply SCameraShakePreviewer::OnPlayStopAllShakes()
```

AST · строки 619–647

```
621 Объявляет — TArray<FActiveCameraShakeInfo> ActiveCameraShakes;
622 Вызывает CameraShakePreviewUpdater->GetActiveCameraShakes(ActiveCameraShakes)
623 Если (ActiveCameraShakes.Num() > 0)
626   Вызывает CameraShakePreviewUpdater->RemoveAllCameraShakes()
628   Перебор — for (TSharedPtr<FCameraShakeData> CameraShake : CameraShakes)
630     Записывает в CameraShake->ShakeInstance значение nullptr
631     Записывает в CameraShake->bIsPlaying значение false
634 Иначе
637   Перебор — for (TSharedPtr<FCameraShakeData> CameraShake : CameraShakes)
639     Если (CameraShake->ShakeClass != nullptr)
641       Вызывает PlayCameraShake(CameraShake)
646 Возвращает FReply::Handled()
```

<a id="sym-103637"></a>

## SCameraShakePreviewer::OnPlayStopSelectedShake

Plugins/Cameras/CameraShakePreviewer/Source/CameraShakePreviewer/Private/SCameraShakePreviewer.cpp, строка 649 · function

```
FReply SCameraShakePreviewer::OnPlayStopSelectedShake()
```

AST · строки 649–666

```
651 Объявляет — TArray<TSharedPtr<FCameraShakeData>> SelectedItems = CameraShakesListView->GetSelectedItems();
652 Перебор — for (TSharedPtr<FCameraShakeData> SelectedItem : SelectedItems)
654   Если (!SelectedItem->bIsPlaying && SelectedItem->ShakeClass != nullptr)
656     Вызывает PlayCameraShake(SelectedItem)
658   Иначе
658     Если (SelectedItem->bIsPlaying && SelectedItem->ShakeInstance != nullptr)
660       Вызывает CameraShakePreviewUpdater->RemoveCameraShake(SelectedItem->ShakeInstance)
661       Записывает в SelectedItem->ShakeInstance значение nullptr
662       Записывает в SelectedItem->bIsPlaying значение false
665 Возвращает FReply::Handled()
```

<a id="sym-103638"></a>

## SCameraShakePreviewer::PlayCameraShake

Plugins/Cameras/CameraShakePreviewer/Source/CameraShakePreviewer/Private/SCameraShakePreviewer.cpp, строка 668 · function

```
void SCameraShakePreviewer::PlayCameraShake(TSharedPtr<FCameraShakeData> CameraShake)
```

AST · строки 668–675

```
670 Объявляет — FAddCameraShakeParams Params;
671 Записывает в Params.SourceComponent значение CameraShake->SourceComponent.Get()
672 Объявляет — UCameraShakeBase* ShakeInstance = CameraShakePreviewUpdater->AddCameraShake(CameraShake->ShakeClass, Params);
673 Записывает в CameraShake->ShakeInstance значение ShakeInstance
674 Записывает в CameraShake->bIsPlaying значение true
```

<a id="sym-103639"></a>

## SCameraShakePreviewer::OnLevelViewportClientListChanged

Plugins/Cameras/CameraShakePreviewer/Source/CameraShakePreviewer/Private/SCameraShakePreviewer.cpp, строка 677 · function

```
void SCameraShakePreviewer::OnLevelViewportClientListChanged()
```

AST · строки 677–692

```
681 Если (UWorld* CurrentWorld = WeakCurrentWorld.Get())
683   Вызывает CameraShakePreviewUpdater->GetPreviewer().RegisterViewModifiers( [this, CurrentWorld](FLevelEditorViewportClient* LevelVC) { return LevelVC->GetWorld() == CurrentWorld && CameraShakePreviewerModule->HasCameraShakesPreview(LevelVC); }, // Ignore duplicate registrations. true)
```

<a id="sym-103640"></a>

## SCameraShakePreviewer::OnLevelViewportClientListChanged::__anon7ee16c570302

Plugins/Cameras/CameraShakePreviewer/Source/CameraShakePreviewer/Private/SCameraShakePreviewer.cpp, строка 685 · function

```
SCameraShakePreviewer::OnLevelViewportClientListChanged::__anon7ee16c570302(FLevelEditorViewportClient* LevelVC)
```

Лямбда AST · строки 685–688

```
684 Захват лямбды — [this, CurrentWorld]
686 Возвращает LevelVC->GetWorld() == CurrentWorld && CameraShakePreviewerModule->HasCameraShakesPreview(LevelVC)
```

<a id="sym-103641"></a>

## SCameraShakePreviewer::OnLevelAdded

Plugins/Cameras/CameraShakePreviewer/Source/CameraShakePreviewer/Private/SCameraShakePreviewer.cpp, строка 694 · function

```
void SCameraShakePreviewer::OnLevelAdded(ULevel * InLevel,UWorld * InWorld)
```

Передаёт управление Refresh без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 694–697

```
696 Вызывает Refresh()
```

<a id="sym-103642"></a>

## SCameraShakePreviewer::OnLevelRemoved

Plugins/Cameras/CameraShakePreviewer/Source/CameraShakePreviewer/Private/SCameraShakePreviewer.cpp, строка 699 · function

```
void SCameraShakePreviewer::OnLevelRemoved(ULevel * InLevel,UWorld * InWorld)
```

Передаёт управление Refresh без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 699–702

```
701 Вызывает Refresh()
```

<a id="sym-103643"></a>

## SCameraShakePreviewer::OnLevelActorsAdded

Plugins/Cameras/CameraShakePreviewer/Source/CameraShakePreviewer/Private/SCameraShakePreviewer.cpp, строка 704 · function

```
void SCameraShakePreviewer::OnLevelActorsAdded(AActor * InActor)
```

Передаёт управление Refresh без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 704–707

```
706 Вызывает Refresh()
```

<a id="sym-103644"></a>

## SCameraShakePreviewer::OnLevelActorsRemoved

Plugins/Cameras/CameraShakePreviewer/Source/CameraShakePreviewer/Private/SCameraShakePreviewer.cpp, строка 709 · function

```
void SCameraShakePreviewer::OnLevelActorsRemoved(AActor * InActor)
```

Передаёт управление Refresh без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 709–712

```
711 Вызывает Refresh()
```

<a id="sym-103645"></a>

## SCameraShakePreviewer::OnLevelActorListChanged

Plugins/Cameras/CameraShakePreviewer/Source/CameraShakePreviewer/Private/SCameraShakePreviewer.cpp, строка 714 · function

```
void SCameraShakePreviewer::OnLevelActorListChanged()
```

Передаёт управление Refresh без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 714–717

```
716 Вызывает Refresh()
```

<a id="sym-103646"></a>

## SCameraShakePreviewer::OnMapChange

Plugins/Cameras/CameraShakePreviewer/Source/CameraShakePreviewer/Private/SCameraShakePreviewer.cpp, строка 719 · function

```
void SCameraShakePreviewer::OnMapChange(uint32 MapFlags)
```

Передаёт управление Refresh без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 719–722

```
721 Вызывает Refresh()
```

<a id="sym-103647"></a>

## SCameraShakePreviewer::OnNewCurrentLevel

Plugins/Cameras/CameraShakePreviewer/Source/CameraShakePreviewer/Private/SCameraShakePreviewer.cpp, строка 724 · function

```
void SCameraShakePreviewer::OnNewCurrentLevel()
```

Передаёт управление Refresh без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 724–727

```
726 Вызывает Refresh()
```

<a id="sym-103648"></a>

## SCameraShakePreviewer::OnMapLoaded

Plugins/Cameras/CameraShakePreviewer/Source/CameraShakePreviewer/Private/SCameraShakePreviewer.cpp, строка 729 · function

```
void SCameraShakePreviewer::OnMapLoaded(const FString & Filename,bool bAsTemplate)
```

Передаёт управление Refresh без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 729–732

```
731 Вызывает Refresh()
```

<a id="sym-103649"></a>

## SCameraShakePreviewer::PostUndo

Plugins/Cameras/CameraShakePreviewer/Source/CameraShakePreviewer/Private/SCameraShakePreviewer.cpp, строка 734 · function

```
void SCameraShakePreviewer::PostUndo(bool bSuccess)
```

Передаёт управление Refresh без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 734–737

```
736 Вызывает Refresh()
```

<a id="sym-103650"></a>

## FCameraShakePreviewUpdater::FCameraShakePreviewUpdater

Plugins/Cameras/CameraShakePreviewer/Source/CameraShakePreviewer/Private/SCameraShakePreviewer.h, строка 43 · prototype

```
FCameraShakePreviewUpdater::FCameraShakePreviewUpdater(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-0104.md#sym-103609)

<a id="sym-103651"></a>

## FCameraShakePreviewUpdater::~FCameraShakePreviewUpdater

Plugins/Cameras/CameraShakePreviewer/Source/CameraShakePreviewer/Private/SCameraShakePreviewer.h, строка 44 · prototype

```
FCameraShakePreviewUpdater::~FCameraShakePreviewUpdater()
```

[Разбор связанной реализации](symbols-0104.md#sym-103610)

<a id="sym-103652"></a>

## FCameraShakePreviewUpdater::GetTickableTickType

Plugins/Cameras/CameraShakePreviewer/Source/CameraShakePreviewer/Private/SCameraShakePreviewer.h, строка 47 · function

```
ETickableTickType FCameraShakePreviewUpdater::GetTickableTickType() const
```

AST · строки 47–47

```
47 Возвращает ETickableTickType::Always
```

<a id="sym-103653"></a>

## FCameraShakePreviewUpdater::GetStatId

Plugins/Cameras/CameraShakePreviewer/Source/CameraShakePreviewer/Private/SCameraShakePreviewer.h, строка 48 · function

```
TStatId FCameraShakePreviewUpdater::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FCameraShakePreviewUpdater, STATGROUP_Tickables. Сам вызов записан как отдельная инструкция.

AST · строки 48–48

```
48 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FCameraShakePreviewUpdater, STATGROUP_Tickables)
```

<a id="sym-103654"></a>

## FCameraShakePreviewUpdater::Tick

Plugins/Cameras/CameraShakePreviewer/Source/CameraShakePreviewer/Private/SCameraShakePreviewer.h, строка 49 · prototype

```
void FCameraShakePreviewUpdater::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0104.md#sym-103611)

<a id="sym-103655"></a>

## FCameraShakePreviewUpdater::AddCameraShake

Plugins/Cameras/CameraShakePreviewer/Source/CameraShakePreviewer/Private/SCameraShakePreviewer.h, строка 51 · prototype

```
UCameraShakeBase * FCameraShakePreviewUpdater::AddCameraShake(TSubclassOf<UCameraShakeBase> ShakeClass,const FAddCameraShakeParams & Params)
```

[Разбор связанной реализации](symbols-0104.md#sym-103612)

<a id="sym-103656"></a>

## FCameraShakePreviewUpdater::GetActiveCameraShakes

Plugins/Cameras/CameraShakePreviewer/Source/CameraShakePreviewer/Private/SCameraShakePreviewer.h, строка 52 · prototype

```
void FCameraShakePreviewUpdater::GetActiveCameraShakes(TArray<FActiveCameraShakeInfo> & ActiveCameraShakes) const
```

[Разбор связанной реализации](symbols-0104.md#sym-103614)

<a id="sym-103657"></a>

## FCameraShakePreviewUpdater::RemoveCameraShake

Plugins/Cameras/CameraShakePreviewer/Source/CameraShakePreviewer/Private/SCameraShakePreviewer.h, строка 53 · prototype

```
void FCameraShakePreviewUpdater::RemoveCameraShake(UCameraShakeBase * ShakeInstance)
```

[Разбор связанной реализации](symbols-0104.md#sym-103615)

<a id="sym-103658"></a>

## FCameraShakePreviewUpdater::RemoveAllCameraShakesFromSource

Plugins/Cameras/CameraShakePreviewer/Source/CameraShakePreviewer/Private/SCameraShakePreviewer.h, строка 54 · prototype

```
void FCameraShakePreviewUpdater::RemoveAllCameraShakesFromSource(const UCameraShakeSourceComponent * SourceComponent)
```

[Разбор связанной реализации](symbols-0104.md#sym-103613)

<a id="sym-103659"></a>

## FCameraShakePreviewUpdater::RemoveAllCameraShakes

Plugins/Cameras/CameraShakePreviewer/Source/CameraShakePreviewer/Private/SCameraShakePreviewer.h, строка 55 · prototype

```
void FCameraShakePreviewUpdater::RemoveAllCameraShakes()
```

[Разбор связанной реализации](symbols-0104.md#sym-103616)

<a id="sym-103660"></a>

## FCameraShakePreviewUpdater::GetPreviewer

Plugins/Cameras/CameraShakePreviewer/Source/CameraShakePreviewer/Private/SCameraShakePreviewer.h, строка 57 · function

```
FCameraShakePreviewer & FCameraShakePreviewUpdater::GetPreviewer()
```

Границы Ctags · строки 57–57

```
57 Возвращает Previewer
```

<a id="sym-103661"></a>

## SCameraShakePreviewer::SLATE_BEGIN_ARGS

Plugins/Cameras/CameraShakePreviewer/Source/CameraShakePreviewer/Private/SCameraShakePreviewer.h, строка 69 · function

```
SCameraShakePreviewer::SLATE_BEGIN_ARGS(SCameraShakePreviewer)
```

AST · строки 69–69

```
69 Пустое тело функции.
```

<a id="sym-103662"></a>

## SCameraShakePreviewer::SLATE_END_ARGS

Plugins/Cameras/CameraShakePreviewer/Source/CameraShakePreviewer/Private/SCameraShakePreviewer.h, строка 70 · prototype

```
SCameraShakePreviewer::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-103663"></a>

## SCameraShakePreviewer::~SCameraShakePreviewer

Plugins/Cameras/CameraShakePreviewer/Source/CameraShakePreviewer/Private/SCameraShakePreviewer.h, строка 73 · prototype

```
SCameraShakePreviewer::~SCameraShakePreviewer()
```

[Разбор связанной реализации](symbols-0104.md#sym-103624)

<a id="sym-103664"></a>

## SCameraShakePreviewer::Tick

Plugins/Cameras/CameraShakePreviewer/Source/CameraShakePreviewer/Private/SCameraShakePreviewer.h, строка 76 · prototype

```
void SCameraShakePreviewer::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0104.md#sym-103628)

Комментарий исходника

```
SWidget interface
```

<a id="sym-103665"></a>

## SCameraShakePreviewer::PostUndo

Plugins/Cameras/CameraShakePreviewer/Source/CameraShakePreviewer/Private/SCameraShakePreviewer.h, строка 79 · prototype

```
void SCameraShakePreviewer::PostUndo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0104.md#sym-103649)

Комментарий исходника

```
FEditorUndoClient Interface
```

<a id="sym-103666"></a>

## SCameraShakePreviewer::PostRedo

Plugins/Cameras/CameraShakePreviewer/Source/CameraShakePreviewer/Private/SCameraShakePreviewer.h, строка 80 · function

```
void SCameraShakePreviewer::PostRedo(bool bSuccess)
```

Передаёт управление PostUndo с аргументами bSuccess. Сам вызов записан как отдельная инструкция.

AST · строки 80–80

```
80 Вызывает PostUndo(bSuccess)
```

<a id="sym-103667"></a>

## SCameraShakePreviewer::Populate

Plugins/Cameras/CameraShakePreviewer/Source/CameraShakePreviewer/Private/SCameraShakePreviewer.h, строка 83 · prototype

```
void SCameraShakePreviewer::Populate()
```

[Разбор связанной реализации](symbols-0104.md#sym-103626)

<a id="sym-103668"></a>

## SCameraShakePreviewer::Refresh

Plugins/Cameras/CameraShakePreviewer/Source/CameraShakePreviewer/Private/SCameraShakePreviewer.h, строка 84 · prototype

```
void SCameraShakePreviewer::Refresh()
```

[Разбор связанной реализации](symbols-0104.md#sym-103627)

<a id="sym-103669"></a>

## SCameraShakePreviewer::UpdateActiveViewportAndWorld

Plugins/Cameras/CameraShakePreviewer/Source/CameraShakePreviewer/Private/SCameraShakePreviewer.h, строка 85 · prototype

```
void SCameraShakePreviewer::UpdateActiveViewportAndWorld()
```

[Разбор связанной реализации](symbols-0104.md#sym-103630)

<a id="sym-103670"></a>

## SCameraShakePreviewer::OnTogglePreviewCameraShakes

Plugins/Cameras/CameraShakePreviewer/Source/CameraShakePreviewer/Private/SCameraShakePreviewer.h, строка 87 · prototype

```
void SCameraShakePreviewer::OnTogglePreviewCameraShakes(const FTogglePreviewCameraShakesParams & Params)
```

[Разбор связанной реализации](symbols-0104.md#sym-103632)

<a id="sym-103671"></a>

## SCameraShakePreviewer::OnCameraShakesListGenerateRowWidget

Plugins/Cameras/CameraShakePreviewer/Source/CameraShakePreviewer/Private/SCameraShakePreviewer.h, строка 89 · prototype

```
TSharedRef<ITableRow> SCameraShakePreviewer::OnCameraShakesListGenerateRowWidget(TSharedPtr<FCameraShakeData> Entry,const TSharedRef<STableViewBase> & OwnerTable) const
```

[Разбор связанной реализации](symbols-0104.md#sym-103625)

<a id="sym-103672"></a>

## SCameraShakePreviewer::OnCameraShakesListSectionChanged

Plugins/Cameras/CameraShakePreviewer/Source/CameraShakePreviewer/Private/SCameraShakePreviewer.h, строка 90 · prototype

```
void SCameraShakePreviewer::OnCameraShakesListSectionChanged(TSharedPtr<FCameraShakeData> Entry,ESelectInfo::Type SelectInfo) const
```

[Разбор связанной реализации](symbols-0104.md#sym-103633)

<a id="sym-103673"></a>

## SCameraShakePreviewer::GetActiveViewportName

Plugins/Cameras/CameraShakePreviewer/Source/CameraShakePreviewer/Private/SCameraShakePreviewer.h, строка 91 · prototype

```
FText SCameraShakePreviewer::GetActiveViewportName() const
```

[Разбор связанной реализации](symbols-0104.md#sym-103634)

<a id="sym-103674"></a>

## SCameraShakePreviewer::GetActiveViewportWarnings

Plugins/Cameras/CameraShakePreviewer/Source/CameraShakePreviewer/Private/SCameraShakePreviewer.h, строка 92 · prototype

```
FText SCameraShakePreviewer::GetActiveViewportWarnings() const
```

[Разбор связанной реализации](symbols-0104.md#sym-103635)

<a id="sym-103675"></a>

## SCameraShakePreviewer::OnPlayStopAllShakes

Plugins/Cameras/CameraShakePreviewer/Source/CameraShakePreviewer/Private/SCameraShakePreviewer.h, строка 94 · prototype

```
FReply SCameraShakePreviewer::OnPlayStopAllShakes()
```

[Разбор связанной реализации](symbols-0104.md#sym-103636)

<a id="sym-103676"></a>

## SCameraShakePreviewer::OnPlayStopSelectedShake

Plugins/Cameras/CameraShakePreviewer/Source/CameraShakePreviewer/Private/SCameraShakePreviewer.h, строка 95 · prototype

```
FReply SCameraShakePreviewer::OnPlayStopSelectedShake()
```

[Разбор связанной реализации](symbols-0104.md#sym-103637)

<a id="sym-103677"></a>

## SCameraShakePreviewer::PlayCameraShake

Plugins/Cameras/CameraShakePreviewer/Source/CameraShakePreviewer/Private/SCameraShakePreviewer.h, строка 96 · prototype

```
void SCameraShakePreviewer::PlayCameraShake(TSharedPtr<FCameraShakeData> CameraShake)
```

[Разбор связанной реализации](symbols-0104.md#sym-103638)

<a id="sym-103678"></a>

## SCameraShakePreviewer::OnLevelViewportClientListChanged

Plugins/Cameras/CameraShakePreviewer/Source/CameraShakePreviewer/Private/SCameraShakePreviewer.h, строка 98 · prototype

```
void SCameraShakePreviewer::OnLevelViewportClientListChanged()
```

[Разбор связанной реализации](symbols-0104.md#sym-103639)

<a id="sym-103679"></a>

## SCameraShakePreviewer::OnLevelAdded

Plugins/Cameras/CameraShakePreviewer/Source/CameraShakePreviewer/Private/SCameraShakePreviewer.h, строка 99 · prototype

```
void SCameraShakePreviewer::OnLevelAdded(ULevel * InLevel,UWorld * InWorld)
```

[Разбор связанной реализации](symbols-0104.md#sym-103641)

<a id="sym-103680"></a>

## SCameraShakePreviewer::OnLevelRemoved

Plugins/Cameras/CameraShakePreviewer/Source/CameraShakePreviewer/Private/SCameraShakePreviewer.h, строка 100 · prototype

```
void SCameraShakePreviewer::OnLevelRemoved(ULevel * InLevel,UWorld * InWorld)
```

[Разбор связанной реализации](symbols-0104.md#sym-103642)

<a id="sym-103681"></a>

## SCameraShakePreviewer::OnLevelActorsAdded

Plugins/Cameras/CameraShakePreviewer/Source/CameraShakePreviewer/Private/SCameraShakePreviewer.h, строка 101 · prototype

```
void SCameraShakePreviewer::OnLevelActorsAdded(AActor * InActor)
```

[Разбор связанной реализации](symbols-0104.md#sym-103643)

<a id="sym-103682"></a>

## SCameraShakePreviewer::OnLevelActorsRemoved

Plugins/Cameras/CameraShakePreviewer/Source/CameraShakePreviewer/Private/SCameraShakePreviewer.h, строка 102 · prototype

```
void SCameraShakePreviewer::OnLevelActorsRemoved(AActor * InActor)
```

[Разбор связанной реализации](symbols-0104.md#sym-103644)

<a id="sym-103683"></a>

## SCameraShakePreviewer::OnLevelActorListChanged

Plugins/Cameras/CameraShakePreviewer/Source/CameraShakePreviewer/Private/SCameraShakePreviewer.h, строка 103 · prototype

```
void SCameraShakePreviewer::OnLevelActorListChanged()
```

[Разбор связанной реализации](symbols-0104.md#sym-103645)

<a id="sym-103684"></a>

## SCameraShakePreviewer::OnMapChange

Plugins/Cameras/CameraShakePreviewer/Source/CameraShakePreviewer/Private/SCameraShakePreviewer.h, строка 104 · prototype

```
void SCameraShakePreviewer::OnMapChange(uint32 MapFlags)
```

[Разбор связанной реализации](symbols-0104.md#sym-103646)

<a id="sym-103685"></a>

## SCameraShakePreviewer::OnNewCurrentLevel

Plugins/Cameras/CameraShakePreviewer/Source/CameraShakePreviewer/Private/SCameraShakePreviewer.h, строка 105 · prototype

```
void SCameraShakePreviewer::OnNewCurrentLevel()
```

[Разбор связанной реализации](symbols-0104.md#sym-103647)

<a id="sym-103686"></a>

## SCameraShakePreviewer::OnMapLoaded

Plugins/Cameras/CameraShakePreviewer/Source/CameraShakePreviewer/Private/SCameraShakePreviewer.h, строка 106 · prototype

```
void SCameraShakePreviewer::OnMapLoaded(const FString & Filename,bool bAsTemplate)
```

[Разбор связанной реализации](symbols-0104.md#sym-103648)

<a id="sym-103687"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Cameras/CameraShakePreviewer/Source/CameraShakePreviewer/Public/CameraShakePreviewerModule.h, строка 21 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnTogglePreviewCameraShakes,const FTogglePreviewCameraShakesParams &)
```

Явное объявление · строки 21–21

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnTogglePreviewCameraShakes,const FTogglePreviewCameraShakesParams &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-103688"></a>

## FCameraShakePreviewerModule::StartupModule

Plugins/Cameras/CameraShakePreviewer/Source/CameraShakePreviewer/Public/CameraShakePreviewerModule.h, строка 30 · prototype

```
void FCameraShakePreviewerModule::StartupModule()
```

[Разбор связанной реализации](symbols-0104.md#sym-103590)

Комментарий исходника

```
IModuleInterface interface
```

<a id="sym-103689"></a>

## FCameraShakePreviewerModule::ShutdownModule

Plugins/Cameras/CameraShakePreviewer/Source/CameraShakePreviewer/Public/CameraShakePreviewerModule.h, строка 31 · prototype

```
void FCameraShakePreviewerModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0104.md#sym-103591)

<a id="sym-103690"></a>

## FCameraShakePreviewerModule::ToggleCameraShakesPreview

Plugins/Cameras/CameraShakePreviewer/Source/CameraShakePreviewer/Public/CameraShakePreviewerModule.h, строка 34 · prototype

```
void FCameraShakePreviewerModule::ToggleCameraShakesPreview(FLevelEditorViewportClient * ViewportClient)
```

[Разбор связанной реализации](symbols-0104.md#sym-103603)

Комментарий исходника

```
Toggles whether the given viewport should show camera shakes.
```

<a id="sym-103691"></a>

## FCameraShakePreviewerModule::HasCameraShakesPreview

Plugins/Cameras/CameraShakePreviewer/Source/CameraShakePreviewer/Public/CameraShakePreviewerModule.h, строка 36 · prototype

```
bool FCameraShakePreviewerModule::HasCameraShakesPreview(FLevelEditorViewportClient * ViewportClient) const
```

[Разбор связанной реализации](symbols-0104.md#sym-103604)

Комментарий исходника

```
Gets whether the given viewport is supporting camera shakes.
```

<a id="sym-103692"></a>

## FCameraShakePreviewerModule::CreateCameraShakePreviewerTab

Plugins/Cameras/CameraShakePreviewer/Source/CameraShakePreviewer/Public/CameraShakePreviewerModule.h, строка 43 · prototype

```
TSharedRef<SDockTab> FCameraShakePreviewerModule::CreateCameraShakePreviewerTab(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0104.md#sym-103605)

<a id="sym-103693"></a>

## FCameraShakePreviewerModule::RegisterEditorTab

Plugins/Cameras/CameraShakePreviewer/Source/CameraShakePreviewer/Public/CameraShakePreviewerModule.h, строка 45 · prototype

```
void FCameraShakePreviewerModule::RegisterEditorTab()
```

[Разбор связанной реализации](symbols-0104.md#sym-103592)

<a id="sym-103694"></a>

## FCameraShakePreviewerModule::RegisterViewportOptionMenuExtender

Plugins/Cameras/CameraShakePreviewer/Source/CameraShakePreviewer/Public/CameraShakePreviewerModule.h, строка 46 · prototype

```
void FCameraShakePreviewerModule::RegisterViewportOptionMenuExtender()
```

[Разбор связанной реализации](symbols-0104.md#sym-103595)

<a id="sym-103695"></a>

## FCameraShakePreviewerModule::UnregisterEditorTab

Plugins/Cameras/CameraShakePreviewer/Source/CameraShakePreviewer/Public/CameraShakePreviewerModule.h, строка 48 · prototype

```
void FCameraShakePreviewerModule::UnregisterEditorTab()
```

[Разбор связанной реализации](symbols-0104.md#sym-103594)

<a id="sym-103696"></a>

## FCameraShakePreviewerModule::UnregisterViewportOptionMenuExtender

Plugins/Cameras/CameraShakePreviewer/Source/CameraShakePreviewer/Public/CameraShakePreviewerModule.h, строка 49 · prototype

```
void FCameraShakePreviewerModule::UnregisterViewportOptionMenuExtender()
```

[Разбор связанной реализации](symbols-0104.md#sym-103596)

<a id="sym-103697"></a>

## FCameraShakePreviewerModule::OnExtendLevelViewportOptionMenu

Plugins/Cameras/CameraShakePreviewer/Source/CameraShakePreviewer/Public/CameraShakePreviewerModule.h, строка 51 · prototype

```
TSharedRef<FExtender> FCameraShakePreviewerModule::OnExtendLevelViewportOptionMenu(const TSharedRef<FUICommandList> CommandList)
```

[Разбор связанной реализации](symbols-0104.md#sym-103598)

<a id="sym-103698"></a>

## FCameraShakePreviewerModule::OnLevelViewportClientListChanged

Plugins/Cameras/CameraShakePreviewer/Source/CameraShakePreviewer/Public/CameraShakePreviewerModule.h, строка 52 · prototype

```
void FCameraShakePreviewerModule::OnLevelViewportClientListChanged()
```

[Разбор связанной реализации](symbols-0104.md#sym-103599)

<a id="sym-103699"></a>

## FCameraShakePreviewerModule::CreateCameraShakeToggleOption

Plugins/Cameras/CameraShakePreviewer/Source/CameraShakePreviewer/Public/CameraShakePreviewerModule.h, строка 54 · prototype

```
void FCameraShakePreviewerModule::CreateCameraShakeToggleOption(FMenuBuilder & InMenuBuilder)
```

[Разбор связанной реализации](symbols-0104.md#sym-103600)

<a id="sym-103700"></a>

## FActiveCameraAnimationInfo::FActiveCameraAnimationInfo

Plugins/Cameras/EngineCameras/Source/EngineCameras/Private/Animations/CameraAnimationCameraModifier.cpp, строка 26 · function

```
FActiveCameraAnimationInfo::FActiveCameraAnimationInfo()
```

AST · строки 26–36

```
27 Инициализирует — : Sequence(nullptr) , Handle(FCameraAnimationHandle::Invalid) , Player(nullptr) , CameraStandIn(nullptr) , EaseInCurrentTime(0) , EaseOutCurrentTime(0) , bIsEasingIn(false) , bIsEasingOut(false)
35 Пустое тело функции.
```

<a id="sym-103701"></a>

## FActiveCameraAnimationInfo::IsValid

Plugins/Cameras/EngineCameras/Source/EngineCameras/Private/Animations/CameraAnimationCameraModifier.cpp, строка 38 · function

```
bool FActiveCameraAnimationInfo::IsValid() const
```

Результат определяет оператор != для левого операнда Sequence и правого операнда nullptr.

AST · строки 38–41

```
40 Возвращает Sequence != nullptr
```

<a id="sym-103702"></a>

## FActiveCameraAnimationInfo::HasValidPlayer

Plugins/Cameras/EngineCameras/Source/EngineCameras/Private/Animations/CameraAnimationCameraModifier.cpp, строка 43 · function

```
bool FActiveCameraAnimationInfo::HasValidPlayer() const
```

AST · строки 43–46

```
45 Возвращает Player && Player->IsValid()
```

<a id="sym-103703"></a>

## CameraAnimationCameraModifierImpl::Sinusoidal

Plugins/Cameras/EngineCameras/Source/EngineCameras/Private/Animations/CameraAnimationCameraModifier.cpp, строка 50 · function

```
float CameraAnimationCameraModifierImpl::Sinusoidal(float InTime)
```

Возвращает результат FMath::Sin с аргументами .5f*PI*InTime. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 50–53

```
52 Возвращает FMath::Sin(.5f*PI*InTime)
```

<a id="sym-103704"></a>

## CameraAnimationCameraModifierImpl::Power

Plugins/Cameras/EngineCameras/Source/EngineCameras/Private/Animations/CameraAnimationCameraModifier.cpp, строка 54 · function

```
float CameraAnimationCameraModifierImpl::Power(float InTime,float Power)
```

Возвращает результат FMath::Pow с аргументами InTime, Power. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 54–57

```
56 Возвращает FMath::Pow(InTime, Power)
```

<a id="sym-103705"></a>

## CameraAnimationCameraModifierImpl::Exponential

Plugins/Cameras/EngineCameras/Source/EngineCameras/Private/Animations/CameraAnimationCameraModifier.cpp, строка 58 · function

```
float CameraAnimationCameraModifierImpl::Exponential(float InTime)
```

AST · строки 58–61

```
60 Возвращает FMath::Pow(2, 10*(InTime - 1.f))
```

<a id="sym-103706"></a>

## CameraAnimationCameraModifierImpl::Circular

Plugins/Cameras/EngineCameras/Source/EngineCameras/Private/Animations/CameraAnimationCameraModifier.cpp, строка 62 · function

```
float CameraAnimationCameraModifierImpl::Circular(float InTime)
```

AST · строки 62–65

```
64 Возвращает 1.f-FMath::Sqrt(1-InTime*InTime)
```

<a id="sym-103707"></a>

## UCameraAnimationCameraModifier::EvaluateEasing

Plugins/Cameras/EngineCameras/Source/EngineCameras/Private/Animations/CameraAnimationCameraModifier.cpp, строка 68 · function

```
float UCameraAnimationCameraModifier::EvaluateEasing(ECameraAnimationEasingType EasingType,float Interp)
```

AST · строки 68–85

```
70 Объявляет — using namespace CameraAnimationCameraModifierImpl;
72 Выбор ветви — switch (EasingType)
74   Ветка ECameraAnimationEasingType::Sinusoidal
74     Возвращает Sinusoidal(Interp)
75   Ветка ECameraAnimationEasingType::Quadratic
75     Возвращает Power(Interp,2)
76   Ветка ECameraAnimationEasingType::Cubic
76     Возвращает Power(Interp,3)
77   Ветка ECameraAnimationEasingType::Quartic
77     Возвращает Power(Interp,4)
78   Ветка ECameraAnimationEasingType::Quintic
78     Возвращает Power(Interp,5)
79   Ветка ECameraAnimationEasingType::Exponential
79     Возвращает Exponential(Interp)
80   Ветка ECameraAnimationEasingType::Circular
80     Возвращает Circular(Interp)
81   Ветка ECameraAnimationEasingType::Linear
82   Ветка default
83     Возвращает Interp
```

<a id="sym-103708"></a>

## UCameraAnimationCameraModifier::UCameraAnimationCameraModifier

Plugins/Cameras/EngineCameras/Source/EngineCameras/Private/Animations/CameraAnimationCameraModifier.cpp, строка 87 · function

```
UCameraAnimationCameraModifier::UCameraAnimationCameraModifier(const FObjectInitializer & ObjectInitializer)
```

AST · строки 87–91

```
88 Инициализирует — : Super(ObjectInitializer) , NextInstanceSerialNumber(1)
90 Пустое тело функции.
```

<a id="sym-103709"></a>

## UCameraAnimationCameraModifier::PlayCameraAnimation

Plugins/Cameras/EngineCameras/Source/EngineCameras/Private/Animations/CameraAnimationCameraModifier.cpp, строка 93 · function

```
FCameraAnimationHandle UCameraAnimationCameraModifier::PlayCameraAnimation(UCameraAnimationSequence * Sequence,FCameraAnimationParams Params)
```

AST · строки 93–132

```
95 Если (!ensure(Sequence))
97   Возвращает FCameraAnimationHandle::Invalid
100 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_TEXT(*FString::Printf(TEXT("PlayCameraAnimation %s"), *Sequence->GetFName().ToString()))
102 Объявляет — int32 NewIndex = FindInactiveCameraAnimation();
103 Вызывает check(NewIndex < MAX_uint16)
105 Объявляет — const uint16 InstanceSerial = NextInstanceSerialNumber++;
106 Объявляет — FCameraAnimationHandle InstanceHandle { (uint16)NewIndex, InstanceSerial };
108 Объявляет — FActiveCameraAnimationInfo& NewCameraAnimation = ActiveAnimations[NewIndex];
109 Записывает в NewCameraAnimation.Sequence значение Sequence
110 Записывает в NewCameraAnimation.Params значение Params
111 Записывает в NewCameraAnimation.Handle значение InstanceHandle
113 Объявляет — const FName PlayerName = MakeUniqueObjectName(this, UCameraAnimationSequencePlayer::StaticClass(), TEXT("CameraAnimationPlayer"));
114 Записывает в NewCameraAnimation.Player значение NewObject<UCameraAnimationSequencePlayer>(this, PlayerName)
115 Объявляет — const FName CameraStandInName = MakeUniqueObjectName(this, UCameraAnimationSequenceCameraStandIn::StaticClass(), TEXT("CameraStandIn"));
116 Записывает в NewCameraAnimation.CameraStandIn значение NewObject<UCameraAnimationSequenceCameraStandIn>(this, CameraStandInName)
119 Записывает в NewCameraAnimation.bIsEasingIn значение (Params.EaseInDuration > 0.f)
122 Вызывает NewCameraAnimation.CameraStandIn->Initialize(Sequence)
125 Вызывает NewCameraAnimation.Player->SetBoundObjectOverride(NewCameraAnimation.CameraStandIn)
128 Вызывает NewCameraAnimation.Player->Initialize(Sequence, Params.StartOffset)
129 Вызывает NewCameraAnimation.Player->Play(Params.bLoop, Params.bRandomStartTime)
131 Возвращает InstanceHandle
```

<a id="sym-103710"></a>

## UCameraAnimationCameraModifier::IsCameraAnimationActive

Plugins/Cameras/EngineCameras/Source/EngineCameras/Private/Animations/CameraAnimationCameraModifier.cpp, строка 134 · function

```
bool UCameraAnimationCameraModifier::IsCameraAnimationActive(const FCameraAnimationHandle & Handle) const
```

AST · строки 134–142

```
136 Объявляет — const FActiveCameraAnimationInfo* CameraAnimation = GetActiveCameraAnimation(Handle);
137 Если (CameraAnimation)
139   Возвращает CameraAnimation->Player->GetPlaybackStatus() == EMovieScenePlayerStatus::Playing
141 Возвращает false
```

<a id="sym-103711"></a>

## UCameraAnimationCameraModifier::StopCameraAnimation

Plugins/Cameras/EngineCameras/Source/EngineCameras/Private/Animations/CameraAnimationCameraModifier.cpp, строка 144 · function

```
void UCameraAnimationCameraModifier::StopCameraAnimation(const FCameraAnimationHandle & Handle,bool bImmediate)
```

AST · строки 144–164

```
146 Объявляет — FActiveCameraAnimationInfo* CameraAnimation = GetActiveCameraAnimation(Handle);
147 Если (CameraAnimation)
149   Вызывает check(CameraAnimation->Sequence && CameraAnimation->Player)
151   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_TEXT(*FString::Printf(TEXT("StopCameraAnimation %s"), *CameraAnimation->Sequence->GetFName().ToString()))
153   Если (bImmediate || CameraAnimation->Params.EaseOutDuration == 0.f)
155     Вызывает CameraAnimation->Player->Stop()
156     Записывает в ActiveAnimations[CameraAnimation->Handle.InstanceID] значение FActiveCameraAnimationInfo()
158   Иначе
158     Если (!CameraAnimation->bIsEasingOut)
160       Записывает в CameraAnimation->bIsEasingOut значение true
161       Записывает в CameraAnimation->EaseOutCurrentTime значение 0.f
```

<a id="sym-103712"></a>

## UCameraAnimationCameraModifier::StopAllCameraAnimationsOf

Plugins/Cameras/EngineCameras/Source/EngineCameras/Private/Animations/CameraAnimationCameraModifier.cpp, строка 166 · function

```
void UCameraAnimationCameraModifier::StopAllCameraAnimationsOf(UCameraAnimationSequence * Sequence,bool bImmediate)
```

AST · строки 166–175

```
168 Перебор — for (FActiveCameraAnimationInfo& CameraAnimation : ActiveAnimations)
170   Если (CameraAnimation.Sequence == Sequence)
172     Вызывает StopCameraAnimation(CameraAnimation.Handle, bImmediate)
```

<a id="sym-103713"></a>

## UCameraAnimationCameraModifier::StopAllCameraAnimations

Plugins/Cameras/EngineCameras/Source/EngineCameras/Private/Animations/CameraAnimationCameraModifier.cpp, строка 177 · function

```
void UCameraAnimationCameraModifier::StopAllCameraAnimations(bool bImmediate)
```

AST · строки 177–183

```
179 Перебор — for (FActiveCameraAnimationInfo& CameraAnimation : ActiveAnimations)
181   Вызывает StopCameraAnimation(CameraAnimation.Handle, bImmediate)
```

<a id="sym-103714"></a>

## UCameraAnimationCameraModifier::GetCameraAnimationCameraModifier

Plugins/Cameras/EngineCameras/Source/EngineCameras/Private/Animations/CameraAnimationCameraModifier.cpp, строка 185 · function

```
UCameraAnimationCameraModifier * UCameraAnimationCameraModifier::GetCameraAnimationCameraModifier(const UObject * WorldContextObject,int32 PlayerIndex)
```

AST · строки 185–189

```
187 Объявляет — APlayerController* PlayerController = UGameplayStatics::GetPlayerController(WorldContextObject, PlayerIndex);
188 Возвращает GetCameraAnimationCameraModifierFromPlayerController(PlayerController)
```

<a id="sym-103715"></a>

## UCameraAnimationCameraModifier::GetCameraAnimationCameraModifierFromID

Plugins/Cameras/EngineCameras/Source/EngineCameras/Private/Animations/CameraAnimationCameraModifier.cpp, строка 191 · function

```
UCameraAnimationCameraModifier * UCameraAnimationCameraModifier::GetCameraAnimationCameraModifierFromID(const UObject * WorldContextObject,int32 ControllerID)
```

AST · строки 191–195

```
193 Объявляет — APlayerController* PlayerController = UGameplayStatics::GetPlayerControllerFromID(WorldContextObject, ControllerID);
194 Возвращает GetCameraAnimationCameraModifierFromPlayerController(PlayerController)
```

<a id="sym-103716"></a>

## UCameraAnimationCameraModifier::GetCameraAnimationCameraModifierFromPlayerController

Plugins/Cameras/EngineCameras/Source/EngineCameras/Private/Animations/CameraAnimationCameraModifier.cpp, строка 197 · function

```
UCameraAnimationCameraModifier * UCameraAnimationCameraModifier::GetCameraAnimationCameraModifierFromPlayerController(const APlayerController * PlayerController)
```

AST · строки 197–205

```
199 Если (PlayerController)
201   Объявляет — UCameraModifier* CameraModifier = PlayerController->PlayerCameraManager->FindCameraModifierByClass(UCameraAnimationCameraModifier::StaticClass());
202   Возвращает CastChecked<UCameraAnimationCameraModifier>(CameraModifier, ECastCheckedType::NullAllowed)
204 Возвращает nullptr
```

<a id="sym-103717"></a>

## UCameraAnimationCameraModifier::ModifyCamera

Plugins/Cameras/EngineCameras/Source/EngineCameras/Private/Animations/CameraAnimationCameraModifier.cpp, строка 207 · function

```
bool UCameraAnimationCameraModifier::ModifyCamera(float DeltaTime,struct FMinimalViewInfo & InOutPOV)
```

AST · строки 207–212

```
209 Вызывает Super::ModifyCamera(DeltaTime, InOutPOV)
210 Вызывает TickAllAnimations(DeltaTime, InOutPOV)
211 Возвращает false
```

<a id="sym-103718"></a>

## UCameraAnimationCameraModifier::DisplayDebug

Plugins/Cameras/EngineCameras/Source/EngineCameras/Private/Animations/CameraAnimationCameraModifier.cpp, строка 214 · function

```
void UCameraAnimationCameraModifier::DisplayDebug(class UCanvas * Canvas,const FDebugDisplayInfo & DebugDisplay,float & YL,float & YPos)
```

AST · строки 214–255

```
216 Вызывает Canvas->SetDrawColor(FColor::Yellow)
217 Объявляет — UFont* DrawFont = GEngine->GetSmallFont();
219 Объявляет — int Indentation = 1;
220 Объявляет — int LineNumber = FMath::CeilToInt(YPos / YL);
222 Вызывает Canvas->DrawText(DrawFont, FString::Printf(TEXT("Modifier_CameraAnimationSequence %s, Alpha:%f"), *GetNameSafe(this), Alpha), Indentation * YL, (LineNumber++) * YL)
224 Записывает в Indentation значение 2
225 Цикл — for (int Index = 0; Index < ActiveAnimations.Num(); Index++)
227   Объявляет — FActiveCameraAnimationInfo& ActiveAnimation = ActiveAnimations[Index];
229   Если (ActiveAnimation.IsValid())
231     Объявляет — const FFrameRate DisplayRate = ActiveAnimation.Player->GetInputRate();
232     Объявляет — const FFrameTime DurationFrames = ActiveAnimation.Player->GetDuration();
233     Объявляет — const FFrameTime CurrentPosition = ActiveAnimation.Player->GetCurrentPosition();
234     Объявляет — const FFrameTime StartFrame = ActiveAnimation.Player->GetStartFrame();
236     Объявляет — const float ElapsedTime = DisplayRate.AsSeconds(CurrentPosition - StartFrame);
237     Объявляет — const float DurationSeconds = DisplayRate.AsSeconds(DurationFrames);
239     Объявляет — const FString LoopString = ActiveAnimation.Params.bLoop ? TEXT(" Looping") : TEXT("");
240     Объявляет — const FString EaseInString = ActiveAnimation.bIsEasingIn ? FString::Printf(TEXT(" Easing In: %f / %f"), ActiveAnimation.EaseInCurrentTime, ActiveAnimation.Params.EaseInDuration) : TEXT("");
241     Объявляет — const FString EaseOutString = ActiveAnimation.bIsEasingOut ? FString::Printf(TEXT(" Easing Out: %f / %f"), ActiveAnimation.EaseOutCurrentTime, ActiveAnimation.Params.EaseOutDuration) : TEXT("");
242     Вызывает Canvas->DrawText( DrawFont, FString::Printf( TEXT("[%d] %s PlayRate: %f Duration: %f Elapsed: %f%s%s"), Index, *GetNameSafe(ActiveAnimation.Sequence), ActiveAnimation.Params.PlayRate, DurationSeconds, ElapsedTime, *EaseInString, *EaseOutString), Indentation* YL, (LineNumber++)* YL)
252 Записывает в YPos значение LineNumber * YL
254 Вызывает Super::DisplayDebug(Canvas, DebugDisplay, YL, YPos)
```

<a id="sym-103719"></a>

## UCameraAnimationCameraModifier::FindInactiveCameraAnimation

Plugins/Cameras/EngineCameras/Source/EngineCameras/Private/Animations/CameraAnimationCameraModifier.cpp, строка 257 · function

```
int32 UCameraAnimationCameraModifier::FindInactiveCameraAnimation()
```

AST · строки 257–271

```
259 Цикл — for (int32 Index = 0; Index < ActiveAnimations.Num(); ++Index)
261   Объявляет — const FActiveCameraAnimationInfo& CameraAnimation(ActiveAnimations[Index]);
262   Если (!CameraAnimation.IsValid())
265     Записывает в ActiveAnimations[Index] значение FActiveCameraAnimationInfo()
266     Возвращает Index
270 Возвращает ActiveAnimations.Emplace()
```

<a id="sym-103720"></a>

## UCameraAnimationCameraModifier::GetActiveCameraAnimation

Plugins/Cameras/EngineCameras/Source/EngineCameras/Private/Animations/CameraAnimationCameraModifier.cpp, строка 273 · function

```
const FActiveCameraAnimationInfo * UCameraAnimationCameraModifier::GetActiveCameraAnimation(const FCameraAnimationHandle & Handle) const
```

AST · строки 273–284

```
275 Если (Handle.IsValid() && ActiveAnimations.IsValidIndex(Handle.InstanceID))
277   Объявляет — const FActiveCameraAnimationInfo& CameraAnimation = ActiveAnimations[Handle.InstanceID];
278   Если (CameraAnimation.Handle.InstanceSerial == Handle.InstanceSerial)
280     Возвращает &CameraAnimation
283 Возвращает nullptr
```

<a id="sym-103721"></a>

## UCameraAnimationCameraModifier::GetActiveCameraAnimation

Plugins/Cameras/EngineCameras/Source/EngineCameras/Private/Animations/CameraAnimationCameraModifier.cpp, строка 286 · function

```
FActiveCameraAnimationInfo * UCameraAnimationCameraModifier::GetActiveCameraAnimation(const FCameraAnimationHandle & Handle)
```

AST · строки 286–297

```
288 Если (Handle.IsValid() && ActiveAnimations.IsValidIndex(Handle.InstanceID))
290   Объявляет — FActiveCameraAnimationInfo& CameraAnimation = ActiveAnimations[Handle.InstanceID];
291   Если (CameraAnimation.Handle.InstanceSerial == Handle.InstanceSerial)
293     Возвращает &CameraAnimation
296 Возвращает nullptr
```

<a id="sym-103722"></a>

## UCameraAnimationCameraModifier::DeactivateCameraAnimation

Plugins/Cameras/EngineCameras/Source/EngineCameras/Private/Animations/CameraAnimationCameraModifier.cpp, строка 299 · function

```
void UCameraAnimationCameraModifier::DeactivateCameraAnimation(int32 Index)
```

AST · строки 299–311

```
301 Вызывает check(ActiveAnimations.IsValidIndex(Index))
302 Объявляет — FActiveCameraAnimationInfo& CameraAnimation = ActiveAnimations[Index];
304 Вызывает check(CameraAnimation.Player)
305 Если (!ensure(CameraAnimation.Player->GetPlaybackStatus() == EMovieScenePlayerStatus::Stopped))
307   Вызывает CameraAnimation.Player->Stop()
310 Записывает в CameraAnimation значение FActiveCameraAnimationInfo()
```

<a id="sym-103723"></a>

## UCameraAnimationCameraModifier::TickAllAnimations

Plugins/Cameras/EngineCameras/Source/EngineCameras/Private/Animations/CameraAnimationCameraModifier.cpp, строка 313 · function

```
void UCameraAnimationCameraModifier::TickAllAnimations(float DeltaTime,FMinimalViewInfo & InOutPOV)
```

AST · строки 313–338

```
315 Перебор — for (FActiveCameraAnimationInfo& ActiveAnimation : ActiveAnimations)
317   Если (ActiveAnimation.IsValid())
319     Если (ActiveAnimation.HasValidPlayer())
321       Вызывает TickAnimation(ActiveAnimation, DeltaTime, InOutPOV)
323       Если (ActiveAnimation.Player->GetPlaybackStatus() == EMovieScenePlayerStatus::Stopped)
325         Вызывает DeactivateCameraAnimation(ActiveAnimation.Handle.InstanceID)
328     Иначе
333       Записывает в ActiveAnimation.Sequence значение nullptr
334       Записывает в ActiveAnimation.Player значение nullptr
```

<a id="sym-103724"></a>

## UCameraAnimationCameraModifier::TickAnimation

Plugins/Cameras/EngineCameras/Source/EngineCameras/Private/Animations/CameraAnimationCameraModifier.cpp, строка 340 · function

```
void UCameraAnimationCameraModifier::TickAnimation(FActiveCameraAnimationInfo & CameraAnimation,float DeltaTime,FMinimalViewInfo & InOutPOV)
```

AST · строки 340–467

```
342 Вызывает SCOPE_CYCLE_COUNTER(CameraAnimationEval_Total)
344 Вызывает check(CameraAnimation.Player)
345 Вызывает check(CameraAnimation.CameraStandIn)
347 Объявляет — const FCameraAnimationParams Params = CameraAnimation.Params;
348 Объявляет — UCameraAnimationSequencePlayer* Player = CameraAnimation.Player;
349 Объявляет — UCameraAnimationSequenceCameraStandIn* CameraStandIn = CameraAnimation.CameraStandIn;
351 Объявляет — const FFrameRate DisplayRate = Player->GetInputRate();
352 Объявляет — const FFrameTime CurrentPosition = Player->GetCurrentPosition();
354 Объявляет — const float ScaledDeltaTime = DeltaTime * Params.PlayRate;
355 Объявляет — const FFrameTime NewPosition = CurrentPosition + ScaledDeltaTime * DisplayRate;
358 Если (CameraAnimation.bIsEasingIn)
360   Обновляет CameraAnimation.EaseInCurrentTime операцией += с DeltaTime
362 Если (CameraAnimation.bIsEasingOut)
364   Обновляет CameraAnimation.EaseOutCurrentTime операцией += с DeltaTime
370 Если (!Player->GetIsLooping())
372   Объявляет — const float ElapsedTime = DisplayRate.AsSeconds(NewPosition - Player->GetStartFrame());
373   Объявляет — const float DurationTime = DisplayRate.AsSeconds(Player->GetDuration()) * Params.PlayRate;
374   Объявляет — const float BlendOutStartTime = DurationTime - Params.EaseOutDuration;
375   Если (ElapsedTime > BlendOutStartTime && !CameraAnimation.bIsEasingOut)
377     Записывает в CameraAnimation.bIsEasingOut значение true
378     Записывает в CameraAnimation.EaseOutCurrentTime значение ElapsedTime - BlendOutStartTime
383 Объявляет — bool bIsDoneEasingOut = false;
384 Если (CameraAnimation.bIsEasingIn)
386   Если (CameraAnimation.EaseInCurrentTime > Params.EaseInDuration || Params.EaseInDuration == 0.f)
388     Записывает в CameraAnimation.bIsEasingIn значение false
391 Если (CameraAnimation.bIsEasingOut)
393   Если (CameraAnimation.EaseOutCurrentTime > Params.EaseOutDuration)
395     Записывает в bIsDoneEasingOut значение true
400 Объявляет — const float EasingInT = FMath::Clamp((CameraAnimation.EaseInCurrentTime / Params.EaseInDuration), 0.f, 1.f);
401 Объявляет — const float EasingInWeight = CameraAnimation.bIsEasingIn ? EvaluateEasing(Params.EaseInType, EasingInT) : 1.f;
404 Объявляет — const float EasingOutT = FMath::Clamp((1.f - CameraAnimation.EaseOutCurrentTime / Params.EaseOutDuration), 0.f, 1.f);
405 Объявляет — const float EasingOutWeight = CameraAnimation.bIsEasingOut ? EvaluateEasing(Params.EaseOutType, EasingOutT) : 1.f;
408 Объявляет — const float TotalEasingWeight = FMath::Min(EasingInWeight, EasingOutWeight);
414 Если (bIsDoneEasingOut || TotalEasingWeight <= 0.f)
416   Вызывает Player->Stop()
417   Завершает вызов без значения
420 Объявляет — UMovieSceneEntitySystemLinker* Linker = Player->GetEvaluationTemplate().GetEntitySystemLinker();
421 Вызывает CameraStandIn->Reset(InOutPOV, Linker)
424 Объявляет — const float OriginalFieldOfView = CameraStandIn->FieldOfView;
427 Вызывает Player->Update(NewPosition)
430 Вызывает CameraStandIn->RecalcDerivedData()
434 Объявляет — const float Scale = Params.Scale * TotalEasingWeight;
435 Объявляет — const FTransform AnimatedTransform = CameraStandIn->GetTransform();
436 Объявляет — FVector AnimatedLocation = AnimatedTransform.GetLocation() * Scale;
437 Объявляет — FRotator AnimatedRotation = AnimatedTransform.GetRotation().Rotator() * Scale;
439 Объявляет — const bool bIsCameraLocal = (Params.PlaySpace == ECameraAnimationPlaySpace::CameraLocal);
440 Объявляет — const FMatrix UserPlaySpaceMatrix = (Params.PlaySpace == ECameraAnimationPlaySpace::UserDefined) ? FRotationMatrix(Params.UserPlaySpaceRot) : FRotationMatrix::Identity;
442 Объявляет — const FCameraAnimationHelperOffset CameraOffset { AnimatedLocation, AnimatedRotation };
443 Если (bIsCameraLocal)
445   Вызывает FCameraAnimationHelper::ApplyOffset(InOutPOV, CameraOffset, AnimatedLocation, AnimatedRotation)
447 Иначе
449   Вызывает FCameraAnimationHelper::ApplyOffset(UserPlaySpaceMatrix, InOutPOV, CameraOffset, AnimatedLocation, AnimatedRotation)
451 Записывает в InOutPOV.Location значение AnimatedLocation
452 Записывает в InOutPOV.Rotation значение AnimatedRotation
456 Объявляет — const float AnimatedFieldOfView = CameraStandIn->FieldOfView;
457 Объявляет — const float DeltaFieldOfView = AnimatedFieldOfView - OriginalFieldOfView;
458 Записывает в InOutPOV.FOV значение OriginalFieldOfView + DeltaFieldOfView * Scale
461 Если (CameraOwner != nullptr && CameraStandIn->PostProcessBlendWeight > 0.f)
463   Объявляет — const float TotalPostProcessBlendWeight = CameraStandIn->PostProcessBlendWeight * Scale;
464   Объявляет — EViewTargetBlendOrder CameraShakeBlendOrder = GCameraAnimationLegacyPostProcessBlending.GetValueOnGameThread() ? VTBlendOrder_Base : VTBlendOrder_Override;
465   Вызывает CameraOwner->AddCachedPPBlend(CameraStandIn->PostProcessSettings, TotalPostProcessBlendWeight, CameraShakeBlendOrder)
```

<a id="sym-103725"></a>

## UEngineCameraAnimationFunctionLibrary::Conv_CameraAnimationCameraModifier

Plugins/Cameras/EngineCameras/Source/EngineCameras/Private/Animations/CameraAnimationCameraModifier.cpp, строка 469 · function

```
UCameraAnimationCameraModifier * UEngineCameraAnimationFunctionLibrary::Conv_CameraAnimationCameraModifier(APlayerCameraManager * PlayerCameraManager)
```

AST · строки 469–472

```
471 Возвращает PlayerCameraManager ? Cast<UCameraAnimationCameraModifier>(PlayerCameraManager->FindCameraModifierByClass(UCameraAnimationCameraModifier::StaticClass())) : nullptr
```

<a id="sym-103726"></a>

## UEngineCameraAnimationFunctionLibrary::Conv_CameraShakePlaySpace

Plugins/Cameras/EngineCameras/Source/EngineCameras/Private/Animations/CameraAnimationCameraModifier.cpp, строка 474 · function

```
ECameraShakePlaySpace UEngineCameraAnimationFunctionLibrary::Conv_CameraShakePlaySpace(ECameraAnimationPlaySpace CameraAnimationPlaySpace)
```

AST · строки 474–483

```
476 Выбор ветви — switch (CameraAnimationPlaySpace)
478   Ветка ECameraAnimationPlaySpace::CameraLocal
478     Возвращает ECameraShakePlaySpace::CameraLocal
479   Ветка ECameraAnimationPlaySpace::World
479     Возвращает ECameraShakePlaySpace::World
480   Ветка ECameraAnimationPlaySpace::UserDefined
480     Возвращает ECameraShakePlaySpace::UserDefined
481   Ветка default
481     Вызывает checkf(false, TEXT("Unsupported ECameraAnimationPlaySpace value"))
481     Возвращает (ECameraShakePlaySpace)CameraAnimationPlaySpace
```

<a id="sym-103727"></a>

## UEngineCameraAnimationFunctionLibrary::Conv_CameraAnimationPlaySpace

Plugins/Cameras/EngineCameras/Source/EngineCameras/Private/Animations/CameraAnimationCameraModifier.cpp, строка 485 · function

```
ECameraAnimationPlaySpace UEngineCameraAnimationFunctionLibrary::Conv_CameraAnimationPlaySpace(ECameraShakePlaySpace CameraShakePlaySpace)
```

AST · строки 485–494

```
487 Выбор ветви — switch (CameraShakePlaySpace)
489   Ветка ECameraShakePlaySpace::CameraLocal
489     Возвращает ECameraAnimationPlaySpace::CameraLocal
490   Ветка ECameraShakePlaySpace::World
490     Возвращает ECameraAnimationPlaySpace::World
491   Ветка ECameraShakePlaySpace::UserDefined
491     Возвращает ECameraAnimationPlaySpace::UserDefined
492   Ветка default
492     Вызывает checkf(false, TEXT("Unsupported ECameraShakePlaySpace value"))
492     Возвращает (ECameraAnimationPlaySpace)CameraShakePlaySpace
```

<a id="sym-103728"></a>

## FEngineCamerasModule::StartupModule

Plugins/Cameras/EngineCameras/Source/EngineCameras/Private/EngineCamerasModule.cpp, строка 15 · function

```
void FEngineCamerasModule::StartupModule()
```

AST · строки 15–22

```
17 Записывает в CameraModularFeature значение MakeShared<FCameraModularFeature>()
18 Если (CameraModularFeature.IsValid())
20   Вызывает IModularFeatures::Get().RegisterModularFeature(ICameraModularFeature::GetModularFeatureName(), CameraModularFeature.Get())
```

<a id="sym-103729"></a>

## FEngineCamerasModule::ShutdownModule

Plugins/Cameras/EngineCameras/Source/EngineCameras/Private/EngineCamerasModule.cpp, строка 24 · function

```
void FEngineCamerasModule::ShutdownModule()
```

AST · строки 24–31

```
26 Если (CameraModularFeature.IsValid())
28   Вызывает IModularFeatures::Get().UnregisterModularFeature(ICameraModularFeature::GetModularFeatureName(), CameraModularFeature.Get())
29   Записывает в CameraModularFeature значение nullptr
```

<a id="sym-103730"></a>

## FEngineCamerasModule::FCameraModularFeature::GetDefaultModifiers

Plugins/Cameras/EngineCameras/Source/EngineCameras/Private/EngineCamerasModule.cpp, строка 38 · function

```
void FEngineCamerasModule::FCameraModularFeature::GetDefaultModifiers(TArray<TSubclassOf<UCameraModifier>> & ModifierClasses) const
```

AST · строки 38–41

```
40 Вызывает ModifierClasses.Add(UCameraAnimationCameraModifier::StaticClass())
```

<a id="sym-103731"></a>

## IMPLEMENT_MODULE

Plugins/Cameras/EngineCameras/Source/EngineCameras/Private/EngineCamerasModule.cpp, строка 47 · prototype

```
IMPLEMENT_MODULE(FEngineCamerasModule,EngineCameras)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-103732"></a>

## UEngineCamerasSubsystem::GetEngineCamerasSubsystem

Plugins/Cameras/EngineCameras/Source/EngineCameras/Private/EngineCamerasSubsystem.cpp, строка 12 · function

```
UEngineCamerasSubsystem * UEngineCamerasSubsystem::GetEngineCamerasSubsystem(const UWorld * InWorld)
```

AST · строки 12–20

```
14 Если (InWorld)
16   Возвращает InWorld->GetSubsystem<UEngineCamerasSubsystem>()
19 Возвращает nullptr
```

<a id="sym-103733"></a>

## UEngineCamerasSubsystem::PlayCameraAnimation

Plugins/Cameras/EngineCameras/Source/EngineCameras/Private/EngineCamerasSubsystem.cpp, строка 22 · function

```
FCameraAnimationHandle UEngineCamerasSubsystem::PlayCameraAnimation(APlayerController * PlayerController,UCameraAnimationSequence * Sequence,FCameraAnimationParams Params)
```

AST · строки 22–31

```
24 Объявляет — UCameraAnimationCameraModifier* CameraModifier = UCameraAnimationCameraModifier::GetCameraAnimationCameraModifierFromPlayerController(PlayerController);
25 Если (ensureMsgf(CameraModifier, TEXT("No camera modifier found on the player controller")))
27   Возвращает CameraModifier->PlayCameraAnimation(Sequence, Params)
29 Вызывает FFrame::KismetExecutionMessage(TEXT("Can't play camera animation: no camera animation modifier found"), ELogVerbosity::Error)
30 Возвращает FCameraAnimationHandle::Invalid
```

<a id="sym-103734"></a>

## UEngineCamerasSubsystem::IsCameraAnimationActive

Plugins/Cameras/EngineCameras/Source/EngineCameras/Private/EngineCamerasSubsystem.cpp, строка 33 · function

```
bool UEngineCamerasSubsystem::IsCameraAnimationActive(APlayerController * PlayerController,const FCameraAnimationHandle & Handle) const
```

AST · строки 33–41

```
35 Объявляет — UCameraAnimationCameraModifier* CameraModifier = UCameraAnimationCameraModifier::GetCameraAnimationCameraModifierFromPlayerController(PlayerController);
36 Если (CameraModifier)
38   Возвращает CameraModifier->IsCameraAnimationActive(Handle)
40 Возвращает false
```

<a id="sym-103735"></a>

## UEngineCamerasSubsystem::StopCameraAnimation

Plugins/Cameras/EngineCameras/Source/EngineCameras/Private/EngineCamerasSubsystem.cpp, строка 43 · function

```
void UEngineCamerasSubsystem::StopCameraAnimation(APlayerController * PlayerController,const FCameraAnimationHandle & Handle,bool bImmediate)
```

AST · строки 43–52

```
45 Объявляет — UCameraAnimationCameraModifier* CameraModifier = UCameraAnimationCameraModifier::GetCameraAnimationCameraModifierFromPlayerController(PlayerController);
46 Если (ensureMsgf(CameraModifier, TEXT("No camera modifier found on the player controller")))
48   Вызывает CameraModifier->StopCameraAnimation(Handle, bImmediate)
49   Завершает вызов без значения
51 Вызывает FFrame::KismetExecutionMessage(TEXT("Can't stop camera animation: no camera animation modifier found"), ELogVerbosity::Error)
```

<a id="sym-103736"></a>

## UEngineCamerasSubsystem::StopAllCameraAnimationsOf

Plugins/Cameras/EngineCameras/Source/EngineCameras/Private/EngineCamerasSubsystem.cpp, строка 54 · function

```
void UEngineCamerasSubsystem::StopAllCameraAnimationsOf(APlayerController * PlayerController,UCameraAnimationSequence * Sequence,bool bImmediate)
```

AST · строки 54–63

```
56 Объявляет — UCameraAnimationCameraModifier* CameraModifier = UCameraAnimationCameraModifier::GetCameraAnimationCameraModifierFromPlayerController(PlayerController);
57 Если (ensureMsgf(CameraModifier, TEXT("No camera modifier found on the player controller")))
59   Вызывает CameraModifier->StopAllCameraAnimationsOf(Sequence, bImmediate)
60   Завершает вызов без значения
62 Вызывает FFrame::KismetExecutionMessage(TEXT("Can't stop camera animations: no camera animation modifier found"), ELogVerbosity::Error)
```

<a id="sym-103737"></a>

## UEngineCamerasSubsystem::StopAllCameraAnimations

Plugins/Cameras/EngineCameras/Source/EngineCameras/Private/EngineCamerasSubsystem.cpp, строка 65 · function

```
void UEngineCamerasSubsystem::StopAllCameraAnimations(APlayerController * PlayerController,bool bImmediate)
```

AST · строки 65–74

```
67 Объявляет — UCameraAnimationCameraModifier* CameraModifier = UCameraAnimationCameraModifier::GetCameraAnimationCameraModifierFromPlayerController(PlayerController);
68 Если (ensureMsgf(CameraModifier, TEXT("No camera modifier found on the player controller")))
70   Вызывает CameraModifier->StopAllCameraAnimations(bImmediate)
71   Завершает вызов без значения
73 Вызывает FFrame::KismetExecutionMessage(TEXT("Can't stop all camera animation: no camera animation modifier found"), ELogVerbosity::Error)
```

<a id="sym-103738"></a>

## UCompositeCameraShakePattern::GetShakePatternInfoImpl

Plugins/Cameras/EngineCameras/Source/EngineCameras/Private/Shakes/CompositeCameraShakePattern.cpp, строка 8 · function

```
void UCompositeCameraShakePattern::GetShakePatternInfoImpl(FCameraShakeInfo & OutInfo) const
```

AST · строки 8–51

```
13 Объявляет — float Duration = 0.f;
14 Объявляет — ECameraShakeDurationType DurationType = ECameraShakeDurationType::Fixed;
16 Перебор — for (UCameraShakePattern* Pattern : ChildPatterns)
18   Если (Pattern != nullptr)
20     Объявляет — FCameraShakeInfo ChildInfo;
21     Вызывает Pattern->GetShakePatternInfo(ChildInfo)
23     Выбор ветви — switch (ChildInfo.Duration.GetDurationType())
25       Ветка ECameraShakeDurationType::Infinite
27         Записывает в Duration значение 0.f
28         Записывает в DurationType значение ECameraShakeDurationType::Infinite
29         Выходит из ближайшего цикла или switch — break;
30       Ветка ECameraShakeDurationType::Custom
33         Записывает в Duration значение FMath::Max(Duration, ChildInfo.Duration.Get())
34         Записывает в DurationType значение ECameraShakeDurationType::Custom
35         Выходит из ближайшего цикла или switch — break;
36       Ветка ECameraShakeDurationType::Fixed
38         Записывает в Duration значение FMath::Max(Duration, ChildInfo.Duration.Get())
39         Выходит из ближайшего цикла или switch — break;
42     Если (DurationType == ECameraShakeDurationType::Infinite)
45       Выходит из ближайшего цикла или switch — break;
50 Записывает в OutInfo.Duration значение FCameraShakeDuration(Duration, DurationType)
```

<a id="sym-103739"></a>

## UCompositeCameraShakePattern::StartShakePatternImpl

Plugins/Cameras/EngineCameras/Source/EngineCameras/Private/Shakes/CompositeCameraShakePattern.cpp, строка 53 · function

```
void UCompositeCameraShakePattern::StartShakePatternImpl(const FCameraShakePatternStartParams & Params)
```

AST · строки 53–63

```
55 Перебор — for (UCameraShakePattern* Pattern : ChildPatterns)
57   Если (Pattern != nullptr)
60     Вызывает Pattern->StartShakePattern(Params)
```

<a id="sym-103740"></a>

## UCompositeCameraShakePattern::UpdateShakePatternImpl

Plugins/Cameras/EngineCameras/Source/EngineCameras/Private/Shakes/CompositeCameraShakePattern.cpp, строка 65 · function

```
void UCompositeCameraShakePattern::UpdateShakePatternImpl(const FCameraShakePatternUpdateParams & Params,FCameraShakePatternUpdateResult & OutResult)
```

AST · строки 65–101

```
67 Объявляет — UCameraShakeBase* ShakeInstance = GetShakeInstance();
68 Вызывает checkf(ShakeInstance, TEXT("Running a shake pattern without an outer shake instance"))
70 Объявляет — FCameraShakePatternUpdateParams ChildParams(Params);
72 Перебор — for (UCameraShakePattern* Pattern : ChildPatterns)
74   Если (Pattern != nullptr && !Pattern->IsFinished())
77     Объявляет — FCameraShakePatternUpdateResult ChildResult;
78     Вызывает Pattern->UpdateShakePattern(ChildParams, ChildResult)
80     Если (!Pattern->IsFinished())
83       Объявляет — FCameraShakeApplyResultParams ApplyParams;
84       Записывает в ApplyParams.Scale значение Params.GetTotalScale()
85       Записывает в ApplyParams.PlaySpace значение ShakeInstance->GetPlaySpace()
86       Записывает в ApplyParams.UserPlaySpaceMatrix значение ShakeInstance->GetUserPlaySpaceMatrix()
87       Записывает в ApplyParams.CameraManager значение ShakeInstance->GetCameraManager()
90       Вызывает UCameraShakeBase::ApplyResult(ApplyParams, ChildResult, ChildParams.POV)
97 Записывает в OutResult.Location значение ChildParams.POV.Location
98 Записывает в OutResult.Rotation значение ChildParams.POV.Rotation
99 Записывает в OutResult.FOV значение ChildParams.POV.FOV
100 Записывает в OutResult.Flags значение ECameraShakePatternUpdateResultFlags::ApplyAsAbsolute
```

<a id="sym-103741"></a>

## UCompositeCameraShakePattern::ScrubShakePatternImpl

Plugins/Cameras/EngineCameras/Source/EngineCameras/Private/Shakes/CompositeCameraShakePattern.cpp, строка 103 · function

```
void UCompositeCameraShakePattern::ScrubShakePatternImpl(const FCameraShakePatternScrubParams & Params,FCameraShakePatternUpdateResult & OutResult)
```

AST · строки 103–141

```
108 Объявляет — UCameraShakeBase* ShakeInstance = GetShakeInstance();
109 Вызывает checkf(ShakeInstance, TEXT("Running a shake pattern without an outer shake instance"))
111 Объявляет — FCameraShakePatternScrubParams ChildParams(Params);
113 Перебор — for (UCameraShakePattern* Pattern : ChildPatterns)
115   Если (Pattern != nullptr)
118     Объявляет — FCameraShakePatternUpdateResult ChildResult;
119     Вызывает Pattern->ScrubShakePattern(Params, ChildResult)
121     Если (!Pattern->IsFinished())
124       Объявляет — FCameraShakeApplyResultParams ApplyParams;
125       Записывает в ApplyParams.Scale значение Params.GetTotalScale()
126       Записывает в ApplyParams.PlaySpace значение ShakeInstance->GetPlaySpace()
127       Записывает в ApplyParams.UserPlaySpaceMatrix значение ShakeInstance->GetUserPlaySpaceMatrix()
130       Вызывает UCameraShakeBase::ApplyResult(ApplyParams, ChildResult, ChildParams.POV)
137 Записывает в OutResult.Location значение ChildParams.POV.Location
138 Записывает в OutResult.Rotation значение ChildParams.POV.Rotation
139 Записывает в OutResult.FOV значение ChildParams.POV.FOV
140 Записывает в OutResult.Flags значение ECameraShakePatternUpdateResultFlags::ApplyAsAbsolute
```

<a id="sym-103742"></a>

## UCompositeCameraShakePattern::IsFinishedImpl

Plugins/Cameras/EngineCameras/Source/EngineCameras/Private/Shakes/CompositeCameraShakePattern.cpp, строка 143 · function

```
bool UCompositeCameraShakePattern::IsFinishedImpl() const
```

AST · строки 143–154

```
146 Перебор — for (UCameraShakePattern* Pattern : ChildPatterns)
148   Если (Pattern != nullptr && !Pattern->IsFinished())
150     Возвращает false
153 Возвращает true
```

<a id="sym-103743"></a>

## UCompositeCameraShakePattern::StopShakePatternImpl

Plugins/Cameras/EngineCameras/Source/EngineCameras/Private/Shakes/CompositeCameraShakePattern.cpp, строка 156 · function

```
void UCompositeCameraShakePattern::StopShakePatternImpl(const FCameraShakePatternStopParams & Params)
```

AST · строки 156–166

```
159 Перебор — for (UCameraShakePattern* Pattern : ChildPatterns)
161   Если (Pattern != nullptr)
163     Вызывает Pattern->StopShakePattern(Params)
```

<a id="sym-103744"></a>

## UCompositeCameraShakePattern::TeardownShakePatternImpl

Plugins/Cameras/EngineCameras/Source/EngineCameras/Private/Shakes/CompositeCameraShakePattern.cpp, строка 168 · function

```
void UCompositeCameraShakePattern::TeardownShakePatternImpl()
```

AST · строки 168–178

```
171 Перебор — for (UCameraShakePattern* Pattern : ChildPatterns)
173   Если (Pattern != nullptr)
175     Вызывает Pattern->TeardownShakePattern()
```

<a id="sym-103745"></a>

## UDefaultCameraShakeBase::UDefaultCameraShakeBase

Plugins/Cameras/EngineCameras/Source/EngineCameras/Private/Shakes/DefaultCameraShakeBase.cpp, строка 8 · function

```
UDefaultCameraShakeBase::UDefaultCameraShakeBase(const FObjectInitializer & ObjInit)
```

AST · строки 8–12

```
9 Инициализирует — : Super(ObjInit .SetDefaultSubobjectClass<UPerlinNoiseCameraShakePattern>(TEXT("RootShakePattern")))
11 Пустое тело функции.
```

<a id="sym-103746"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Cameras/EngineCameras/Source/EngineCameras/Private/Shakes/LegacyCameraShake.cpp, строка 13 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogLegacyCameraShake,Warning,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-103747"></a>

## FFOscillator::UpdateOffset

Plugins/Cameras/EngineCameras/Source/EngineCameras/Private/Shakes/LegacyCameraShake.cpp, строка 19 · function

```
float FFOscillator::UpdateOffset(FFOscillator const & Osc,float & CurrentOffset,float DeltaTime)
```

AST · строки 19–26

```
22 Объявляет — double AsDouble = CurrentOffset;
23 Объявляет — float Result = UpdateOffset(Osc, AsDouble, DeltaTime);
24 Записывает в CurrentOffset значение (float)AsDouble
25 Возвращает Result
```

<a id="sym-103748"></a>

## FFOscillator::UpdateOffset

Plugins/Cameras/EngineCameras/Source/EngineCameras/Private/Shakes/LegacyCameraShake.cpp, строка 29 · function

```
float FFOscillator::UpdateOffset(FFOscillator const & Osc,double & CurrentOffset,float DeltaTime)
```

AST · строки 29–51

```
31 Если (Osc.Amplitude != 0.f)
33   Обновляет CurrentOffset операцией += с DeltaTime * Osc.Frequency
35   Объявляет — float WaveformSample;
36   Выбор ветви — switch (Osc.Waveform)
38     Ветка EOscillatorWaveform::SineWave
39     Ветка default
40       Записывает в WaveformSample значение FMath::Sin(CurrentOffset)
41       Выходит из ближайшего цикла или switch — break;
43     Ветка EOscillatorWaveform::PerlinNoise
44       Записывает в WaveformSample значение FMath::PerlinNoise1D(CurrentOffset)
45       Выходит из ближайшего цикла или switch — break;
48   Возвращает Osc.Amplitude * WaveformSample
50 Возвращает 0.f
```

<a id="sym-103749"></a>

## FFOscillator::GetInitialOffset

Plugins/Cameras/EngineCameras/Source/EngineCameras/Private/Shakes/LegacyCameraShake.cpp, строка 54 · function

```
float FFOscillator::GetInitialOffset(FFOscillator const & Osc)
```

AST · строки 54–59

```
56 Возвращает (Osc.InitialOffset == EOO_OffsetRandom) ? FMath::FRand() * (2.f * PI) : 0.f
```

<a id="sym-103750"></a>

## FFOscillator::GetOffsetAtTime

Plugins/Cameras/EngineCameras/Source/EngineCameras/Private/Shakes/LegacyCameraShake.cpp, строка 62 · function

```
float FFOscillator::GetOffsetAtTime(FFOscillator const & Osc,float InitialOffset,float Time)
```

AST · строки 62–65

```
64 Возвращает InitialOffset + (Time * Osc.Frequency)
```

<a id="sym-103751"></a>

## ULegacyCameraShake::ULegacyCameraShake

Plugins/Cameras/EngineCameras/Source/EngineCameras/Private/Shakes/LegacyCameraShake.cpp, строка 70 · function

```
ULegacyCameraShake::ULegacyCameraShake(const FObjectInitializer & ObjectInitializer)
```

AST · строки 70–80

```
71 Инициализирует — : Super(ObjectInitializer .SetDefaultSubobjectClass<ULegacyCameraShakePattern>(TEXT("RootShakePattern")))
74 Записывает в AnimPlayRate значение 1.0f
75 Записывает в AnimScale значение 1.0f
76 Записывает в AnimBlendInTime значение 0.2f
77 Записывает в AnimBlendOutTime значение 0.2f
78 Записывает в OscillationBlendInTime значение 0.1f
79 Записывает в OscillationBlendOutTime значение 0.2f
```

<a id="sym-103752"></a>

## ULegacyCameraShake::DoStopShake

Plugins/Cameras/EngineCameras/Source/EngineCameras/Private/Shakes/LegacyCameraShake.cpp, строка 82 · function

```
void ULegacyCameraShake::DoStopShake(bool bImmediately)
```

AST · строки 82–112

```
84 Если (bImmediately)
87   Записывает в OscillatorTimeRemaining значение 0.f
89 Иначе
92   Если (OscillatorTimeRemaining > 0.0f)
94     Записывает в OscillatorTimeRemaining значение FMath::Min(OscillatorTimeRemaining, OscillationBlendOutTime)
96   Иначе
98     Записывает в OscillatorTimeRemaining значение OscillationBlendOutTime
102 Если (SequenceShakePattern)
104   Объявляет — FCameraShakePatternStopParams StopParams;
105   Записывает в StopParams.bImmediately значение bImmediately
106   Вызывает SequenceShakePattern->StopShakePattern(StopParams)
109 Вызывает UE_LOGF(LogLegacyCameraShake, Verbose, "ULegacyCameraShake::DoStopShake %ls", *GetNameSafe(this))
111 Вызывает ReceiveStopShake(bImmediately)
```

<a id="sym-103753"></a>

## ULegacyCameraShake::DoStartShake

Plugins/Cameras/EngineCameras/Source/EngineCameras/Private/Shakes/LegacyCameraShake.cpp, строка 114 · function

```
void ULegacyCameraShake::DoStartShake(const FCameraShakePatternStartParams & Params)
```

AST · строки 114–196

```
116 Записывает в ActualOscillationDuration значение Params.bOverrideDuration ? Params.DurationOverride : OscillationDuration
118 Объявляет — const float EffectiveOscillationDuration = (ActualOscillationDuration > 0.f) ? ActualOscillationDuration : TNumericLimits<float>::Max();
121 Если (ActualOscillationDuration != 0.f)
123   Если (OscillatorTimeRemaining > 0.f)
126     Записывает в OscillatorTimeRemaining значение EffectiveOscillationDuration
128     Если (bBlendingOut)
130       Записывает в bBlendingOut значение false
131       Записывает в CurrentBlendOutTime значение 0.f
134       Если (OscillationBlendInTime > 0.f)
136         Записывает в bBlendingIn значение true
137         Записывает в CurrentBlendInTime значение OscillationBlendInTime * (1.f - CurrentBlendOutTime / OscillationBlendOutTime)
139       Иначе
141         Записывает в bBlendingIn значение false
142         Записывает в CurrentBlendInTime значение 0.f
146   Иначе
148     Записывает в RotSinOffset.X значение FFOscillator::GetInitialOffset(RotOscillation.Pitch)
149     Записывает в RotSinOffset.Y значение FFOscillator::GetInitialOffset(RotOscillation.Yaw)
150     Записывает в RotSinOffset.Z значение FFOscillator::GetInitialOffset(RotOscillation.Roll)
152     Записывает в LocSinOffset.X значение FFOscillator::GetInitialOffset(LocOscillation.X)
153     Записывает в LocSinOffset.Y значение FFOscillator::GetInitialOffset(LocOscillation.Y)
154     Записывает в LocSinOffset.Z значение FFOscillator::GetInitialOffset(LocOscillation.Z)
156     Записывает в FOVSinOffset значение FFOscillator::GetInitialOffset(FOVOscillation)
158     Записывает в InitialLocSinOffset значение LocSinOffset
159     Записывает в InitialRotSinOffset значение RotSinOffset
160     Записывает в InitialFOVSinOffset значение FOVSinOffset
162     Записывает в OscillatorTimeRemaining значение EffectiveOscillationDuration
164     Если (OscillationBlendInTime > 0.f)
166       Записывает в bBlendingIn значение true
167       Записывает в CurrentBlendInTime значение 0.f
173 Если (AnimSequence != nullptr)
175   Если (SequenceShakePattern == nullptr)
177     Записывает в SequenceShakePattern значение NewObject<USequenceCameraShakePattern>(this)
181   Записывает в SequenceShakePattern->Sequence значение AnimSequence
182   Записывает в SequenceShakePattern->PlayRate значение AnimPlayRate
183   Записывает в SequenceShakePattern->Scale значение AnimScale
184   Записывает в SequenceShakePattern->BlendInTime значение AnimBlendInTime
185   Записывает в SequenceShakePattern->BlendOutTime значение AnimBlendOutTime
186   Записывает в SequenceShakePattern->RandomSegmentDuration значение RandomAnimSegmentDuration
187   Записывает в SequenceShakePattern->bRandomSegment значение bRandomAnimSegment
190   Вызывает SequenceShakePattern->StartShakePattern(Params)
193 Вызывает UE_LOGF(LogLegacyCameraShake, Verbose, "ULegacyCameraShake::DoStartShake %ls Duration: %f", *GetNameSafe(this), ActualOscillationDuration)
195 Вызывает ReceivePlayShake(ShakeScale)
```

<a id="sym-103754"></a>

## ULegacyCameraShake::DoUpdateShake

Plugins/Cameras/EngineCameras/Source/EngineCameras/Private/Shakes/LegacyCameraShake.cpp, строка 198 · function

```
void ULegacyCameraShake::DoUpdateShake(const FCameraShakePatternUpdateParams & Params,FCameraShakePatternUpdateResult & OutResult)
```

AST · строки 198–341

```
200 Объявляет — const float DeltaTime = Params.DeltaTime;
203 Если (OscillatorTimeRemaining > 0.f)
205   Обновляет OscillatorTimeRemaining операцией -= с DeltaTime
206   Записывает в OscillatorTimeRemaining значение FMath::Max(0.f, OscillatorTimeRemaining)
208 Если (bBlendingIn)
210   Обновляет CurrentBlendInTime операцией += с DeltaTime
212 Если (bBlendingOut)
214   Обновляет CurrentBlendOutTime операцией += с DeltaTime
218 Объявляет — bool bOscillationFinished = false;
220 Если (OscillatorTimeRemaining <= 0.f)
223   Записывает в bOscillationFinished значение true
225 Иначе
225   Если (OscillatorTimeRemaining < OscillationBlendOutTime)
228     Записывает в bBlendingOut значение true
229     Записывает в CurrentBlendOutTime значение OscillationBlendOutTime - OscillatorTimeRemaining
231   Иначе
231     Если (ActualOscillationDuration < 0.f)
234       Записывает в OscillatorTimeRemaining значение TNumericLimits<float>::Max()
237 Если (bBlendingIn)
239   Если (CurrentBlendInTime > OscillationBlendInTime)
242     Записывает в bBlendingIn значение false
245 Если (bBlendingOut)
247   Если (CurrentBlendOutTime > OscillationBlendOutTime)
250     Записывает в CurrentBlendOutTime значение OscillationBlendOutTime
251     Записывает в bOscillationFinished значение true
256 Если (bOscillationFinished == false)
259   Объявляет — float const BlendInWeight = (bBlendingIn) ? (CurrentBlendInTime / OscillationBlendInTime) : 1.f;
260   Объявляет — float const BlendOutWeight = (bBlendingOut) ? (1.f - CurrentBlendOutTime / OscillationBlendOutTime) : 1.f;
261   Объявляет — float const CurrentBlendWeight = FMath::Min(BlendInWeight, BlendOutWeight);
265   Объявляет — float const OscillationScale = CurrentBlendWeight;
267   Если (OscillationScale > 0.f)
270     Объявляет — FVector LocOffset = FVector(0);
271     Записывает в LocOffset.X значение FFOscillator::UpdateOffset(LocOscillation.X, LocSinOffset.X, DeltaTime)
272     Записывает в LocOffset.Y значение FFOscillator::UpdateOffset(LocOscillation.Y, LocSinOffset.Y, DeltaTime)
273     Записывает в LocOffset.Z значение FFOscillator::UpdateOffset(LocOscillation.Z, LocSinOffset.Z, DeltaTime)
274     Обновляет LocOffset операцией *= с OscillationScale
276     Записывает в OutResult.Location значение LocOffset
279     Объявляет — FRotator RotOffset;
280     Записывает в RotOffset.Pitch значение FFOscillator::UpdateOffset(RotOscillation.Pitch, RotSinOffset.X, DeltaTime) * OscillationScale
281     Записывает в RotOffset.Yaw значение FFOscillator::UpdateOffset(RotOscillation.Yaw, RotSinOffset.Y, DeltaTime) * OscillationScale
282     Записывает в RotOffset.Roll значение FFOscillator::UpdateOffset(RotOscillation.Roll, RotSinOffset.Z, DeltaTime) * OscillationScale
285     Объявляет — APlayerCameraManager* CameraOwner = GetCameraManager();
286     Объявляет — UWorld * World = (CameraOwner ? CameraOwner->GetWorld() : nullptr);
287     Если (!GEngine->XRSystem.IsValid() || !(World != nullptr ? GEngine->XRSystem->IsHeadTrackingAllowedForWorld(*World) : GEngine->XRSystem->IsHeadTrackingAllowed()))
291       Объявляет — const float NormalizedInputPitch = FRotator::NormalizeAxis(Params.POV.Rotation.Pitch);
292       Записывает в RotOffset.Pitch значение FRotator::NormalizeAxis(RotOffset.Pitch)
293       Записывает в RotOffset.Pitch значение FMath::ClampAngle(NormalizedInputPitch + RotOffset.Pitch, -89.9f, 89.9f) - NormalizedInputPitch
296     Записывает в OutResult.Rotation значение RotOffset
299     Записывает в OutResult.FOV значение OscillationScale * FFOscillator::UpdateOffset(FOVOscillation, FOVSinOffset, DeltaTime)
304 Если (SequenceShakePattern != nullptr && !SequenceShakePattern->IsFinished())
306   Объявляет — FCameraShakePatternUpdateResult ChildResult;
307   Вызывает SequenceShakePattern->UpdateShakePattern(Params, ChildResult)
311   Обновляет OutResult.Location операцией += с ChildResult.Location
312   Обновляет OutResult.Rotation операцией += с ChildResult.Rotation
313   Обновляет OutResult.FOV операцией += с ChildResult.FOV
315   Записывает в OutResult.PostProcessSettings значение ChildResult.PostProcessSettings
316   Записывает в OutResult.PostProcessBlendWeight значение ChildResult.PostProcessBlendWeight
320 Вызывает check(OutResult.Flags == ECameraShakePatternUpdateResultFlags::Default)
321 Вызывает ApplyScale(Params.GetTotalScale(), OutResult)
322 Вызывает ApplyLimits(Params.POV, OutResult)
323 Вызывает ApplyPlaySpace(Params, OutResult)
324 Вызывает check(EnumHasAnyFlags(OutResult.Flags, ECameraShakePatternUpdateResultFlags::ApplyAsAbsolute))
328 Объявляет — FMinimalViewInfo InOutPOV(Params.POV);
329 Записывает в InOutPOV.Location значение OutResult.Location
330 Записывает в InOutPOV.Rotation значение OutResult.Rotation
331 Записывает в InOutPOV.FOV значение OutResult.FOV
333 Вызывает BlueprintUpdateCameraShake(DeltaTime, Params.DynamicScale, InOutPOV, InOutPOV)
335 Записывает в OutResult.Location значение InOutPOV.Location
336 Записывает в OutResult.Rotation значение InOutPOV.Rotation
337 Записывает в OutResult.FOV значение InOutPOV.FOV
340 Вызывает UE_LOGF(LogLegacyCameraShake, Verbose, "ULegacyCameraShake::DoUpdateShake %ls Finished: %i Duration: %f Remaining: %f", *GetNameSafe(this), bOscillationFinished, ActualOscillationDuration, OscillatorTimeRemaining)
```

<a id="sym-103755"></a>

## ULegacyCameraShake::DoScrubShake

Plugins/Cameras/EngineCameras/Source/EngineCameras/Private/Shakes/LegacyCameraShake.cpp, строка 343 · function

```
void ULegacyCameraShake::DoScrubShake(const FCameraShakePatternScrubParams & Params,FCameraShakePatternUpdateResult & OutResult)
```

AST · строки 343–382

```
345 Объявляет — const float NewTime = Params.AbsoluteTime;
348 Записывает в LocSinOffset значение InitialLocSinOffset
349 Записывает в RotSinOffset значение InitialRotSinOffset
350 Записывает в FOVSinOffset значение InitialFOVSinOffset
352 Объявляет — const float EffectiveOscillationDuration = (ActualOscillationDuration > 0.f) ? ActualOscillationDuration : TNumericLimits<float>::Max();
354 Записывает в OscillatorTimeRemaining значение EffectiveOscillationDuration
356 Если (OscillationBlendInTime > 0.f)
358   Записывает в bBlendingIn значение true
359   Записывает в CurrentBlendInTime значение 0.f
362 Если (OscillationBlendOutTime > 0.f)
364   Записывает в bBlendingOut значение false
365   Записывает в CurrentBlendOutTime значение 0.f
368 Если (ActualOscillationDuration > 0.f)
370   Если ((OscillationBlendOutTime > 0.f) && (NewTime > (ActualOscillationDuration - OscillationBlendOutTime)))
372     Записывает в bBlendingOut значение true
373     Записывает в CurrentBlendOutTime значение OscillationBlendOutTime - (ActualOscillationDuration - NewTime)
377 Объявляет — FCameraShakePatternUpdateParams UpdateParams = Params.ToUpdateParams();
379 Вызывает DoUpdateShake(UpdateParams, OutResult)
381 Вызывает check(EnumHasAnyFlags(OutResult.Flags, ECameraShakePatternUpdateResultFlags::ApplyAsAbsolute))
```

<a id="sym-103756"></a>

## ULegacyCameraShake::DoGetIsFinished

Plugins/Cameras/EngineCameras/Source/EngineCameras/Private/Shakes/LegacyCameraShake.cpp, строка 384 · function

```
bool ULegacyCameraShake::DoGetIsFinished() const
```

AST · строки 384–390

```
386 Возвращает ((OscillatorTimeRemaining <= 0.f) && // oscillator is finished ((SequenceShakePattern == nullptr) || SequenceShakePattern->IsFinished()) && // other anim is finished ReceiveIsFinished() // BP thinks it's finished )
```

<a id="sym-103757"></a>

## ULegacyCameraShake::DoTeardownShake

Plugins/Cameras/EngineCameras/Source/EngineCameras/Private/Shakes/LegacyCameraShake.cpp, строка 392 · function

```
void ULegacyCameraShake::DoTeardownShake()
```

AST · строки 392–398

```
394 Если (SequenceShakePattern)
396   Вызывает SequenceShakePattern->TeardownShakePattern()
```

<a id="sym-103758"></a>

## ULegacyCameraShake::ReceiveIsFinished_Implementation

Plugins/Cameras/EngineCameras/Source/EngineCameras/Private/Shakes/LegacyCameraShake.cpp, строка 402 · function

```
bool ULegacyCameraShake::ReceiveIsFinished_Implementation() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 402–405

```
404 Возвращает true
```

<a id="sym-103759"></a>

## ULegacyCameraShake::IsLooping

Plugins/Cameras/EngineCameras/Source/EngineCameras/Private/Shakes/LegacyCameraShake.cpp, строка 409 · function

```
bool ULegacyCameraShake::IsLooping() const
```

Результат определяет оператор < для левого операнда ActualOscillationDuration и правого операнда 0.0f.

AST · строки 409–412

```
411 Возвращает ActualOscillationDuration < 0.0f
```

<a id="sym-103760"></a>

## ULegacyCameraShake::StartLegacyCameraShake

Plugins/Cameras/EngineCameras/Source/EngineCameras/Private/Shakes/LegacyCameraShake.cpp, строка 414 · function

```
ULegacyCameraShake * ULegacyCameraShake::StartLegacyCameraShake(APlayerCameraManager * PlayerCameraManager,TSubclassOf<ULegacyCameraShake> ShakeClass,float Scale,ECameraShakePlaySpace PlaySpace,FRotator UserPlaySpaceRot)
```

AST · строки 414–422

```
416 Если (PlayerCameraManager)
418   Возвращает Cast<ULegacyCameraShake>(PlayerCameraManager->StartCameraShake(ShakeClass, Scale, PlaySpace, UserPlaySpaceRot))
421 Возвращает nullptr
```

<a id="sym-103761"></a>

## ULegacyCameraShake::StartLegacyCameraShakeFromSource

Plugins/Cameras/EngineCameras/Source/EngineCameras/Private/Shakes/LegacyCameraShake.cpp, строка 424 · function

```
ULegacyCameraShake * ULegacyCameraShake::StartLegacyCameraShakeFromSource(APlayerCameraManager * PlayerCameraManager,TSubclassOf<ULegacyCameraShake> ShakeClass,UCameraShakeSourceComponent * SourceComponent,float Scale,ECameraShakePlaySpace PlaySpace,FRotator UserPlaySpaceRot)
```

AST · строки 424–432

```
426 Если (PlayerCameraManager)
428   Возвращает Cast<ULegacyCameraShake>(PlayerCameraManager->StartCameraShakeFromSource(ShakeClass, SourceComponent, Scale, PlaySpace, UserPlaySpaceRot))
431 Возвращает nullptr
```

<a id="sym-103762"></a>

## ULegacyCameraShakePattern::GetShakePatternInfoImpl

Plugins/Cameras/EngineCameras/Source/EngineCameras/Private/Shakes/LegacyCameraShake.cpp, строка 434 · function

```
void ULegacyCameraShakePattern::GetShakePatternInfoImpl(FCameraShakeInfo & OutInfo) const
```

AST · строки 434–454

```
437 Объявляет — ULegacyCameraShake* Shake = GetShakeInstance<ULegacyCameraShake>();
439 Если (Shake->AnimSequence)
441   Объявляет — float PlaybackSeconds = 0.f;
442   Если (UMovieScene* MovieScene = Shake->AnimSequence->GetMovieScene())
444     Объявляет — const FFrameNumber PlaybackFrames = MovieScene->GetPlaybackRange().Size<FFrameNumber>();
445     Записывает в PlaybackSeconds значение MovieScene->GetTickResolution().AsSeconds(PlaybackFrames)
447   Объявляет — const float Duration = FMath::Max(Shake->OscillationDuration, PlaybackSeconds);
448   Записывает в OutInfo.Duration значение FCameraShakeDuration::Custom(Duration)
450 Иначе
452   Записывает в OutInfo.Duration значение FCameraShakeDuration::Custom(Shake->OscillationDuration)
```

<a id="sym-103763"></a>

## ULegacyCameraShakePattern::StopShakePatternImpl

Plugins/Cameras/EngineCameras/Source/EngineCameras/Private/Shakes/LegacyCameraShake.cpp, строка 456 · function

```
void ULegacyCameraShakePattern::StopShakePatternImpl(const FCameraShakePatternStopParams & Params)
```

AST · строки 456–460

```
458 Объявляет — ULegacyCameraShake* Shake = GetShakeInstance<ULegacyCameraShake>();
459 Вызывает Shake->DoStopShake(Params.bImmediately)
```

<a id="sym-103764"></a>

## ULegacyCameraShakePattern::StartShakePatternImpl

Plugins/Cameras/EngineCameras/Source/EngineCameras/Private/Shakes/LegacyCameraShake.cpp, строка 462 · function

```
void ULegacyCameraShakePattern::StartShakePatternImpl(const FCameraShakePatternStartParams & Params)
```

AST · строки 462–466

```
464 Объявляет — ULegacyCameraShake* Shake = GetShakeInstance<ULegacyCameraShake>();
465 Вызывает Shake->DoStartShake(Params)
```

<a id="sym-103765"></a>

## ULegacyCameraShakePattern::UpdateShakePatternImpl

Plugins/Cameras/EngineCameras/Source/EngineCameras/Private/Shakes/LegacyCameraShake.cpp, строка 468 · function

```
void ULegacyCameraShakePattern::UpdateShakePatternImpl(const FCameraShakePatternUpdateParams & Params,FCameraShakePatternUpdateResult & OutResult)
```

AST · строки 468–472

```
470 Объявляет — ULegacyCameraShake* Shake = GetShakeInstance<ULegacyCameraShake>();
471 Вызывает Shake->DoUpdateShake(Params, OutResult)
```

<a id="sym-103766"></a>

## ULegacyCameraShakePattern::ScrubShakePatternImpl

Plugins/Cameras/EngineCameras/Source/EngineCameras/Private/Shakes/LegacyCameraShake.cpp, строка 474 · function

```
void ULegacyCameraShakePattern::ScrubShakePatternImpl(const FCameraShakePatternScrubParams & Params,FCameraShakePatternUpdateResult & OutResult)
```

AST · строки 474–478

```
476 Объявляет — ULegacyCameraShake* Shake = GetShakeInstance<ULegacyCameraShake>();
477 Вызывает Shake->DoScrubShake(Params, OutResult)
```

<a id="sym-103767"></a>

## ULegacyCameraShakePattern::IsFinishedImpl

Plugins/Cameras/EngineCameras/Source/EngineCameras/Private/Shakes/LegacyCameraShake.cpp, строка 480 · function

```
bool ULegacyCameraShakePattern::IsFinishedImpl() const
```

AST · строки 480–484

```
482 Объявляет — ULegacyCameraShake* Shake = GetShakeInstance<ULegacyCameraShake>();
483 Возвращает Shake->DoGetIsFinished()
```

<a id="sym-103768"></a>

## ULegacyCameraShakePattern::TeardownShakePatternImpl

Plugins/Cameras/EngineCameras/Source/EngineCameras/Private/Shakes/LegacyCameraShake.cpp, строка 486 · function

```
void ULegacyCameraShakePattern::TeardownShakePatternImpl()
```

AST · строки 486–490

```
488 Объявляет — ULegacyCameraShake* Shake = GetShakeInstance<ULegacyCameraShake>();
489 Вызывает Shake->DoTeardownShake()
```

<a id="sym-103769"></a>

## FPerlinNoiseShaker::Update

Plugins/Cameras/EngineCameras/Source/EngineCameras/Private/Shakes/PerlinNoiseCameraShakePattern.cpp, строка 7 · function

```
float FPerlinNoiseShaker::Update(float DeltaTime,float AmplitudeMultiplier,float FrequencyMultiplier,float & InOutCurrentOffset) const
```

AST · строки 7–16

```
9 Объявляет — const float TotalAmplitude = Amplitude * AmplitudeMultiplier;
10 Если (TotalAmplitude != 0.f)
12   Обновляет InOutCurrentOffset операцией += с DeltaTime * Frequency * FrequencyMultiplier
13   Возвращает TotalAmplitude * FMath::PerlinNoise1D(InOutCurrentOffset)
15 Возвращает 0.f
```

<a id="sym-103770"></a>

## UPerlinNoiseCameraShakePattern::UPerlinNoiseCameraShakePattern

Plugins/Cameras/EngineCameras/Source/EngineCameras/Private/Shakes/PerlinNoiseCameraShakePattern.cpp, строка 18 · function

```
UPerlinNoiseCameraShakePattern::UPerlinNoiseCameraShakePattern(const FObjectInitializer & ObjInit)
```

AST · строки 18–24

```
19 Инициализирует — : Super(ObjInit)
22 Записывает в RotationAmplitudeMultiplier значение 0.f
23 Записывает в FOV.Amplitude значение 0.f
```

<a id="sym-103771"></a>

## UPerlinNoiseCameraShakePattern::StartShakePatternImpl

Plugins/Cameras/EngineCameras/Source/EngineCameras/Private/Shakes/PerlinNoiseCameraShakePattern.cpp, строка 26 · function

```
void UPerlinNoiseCameraShakePattern::StartShakePatternImpl(const FCameraShakePatternStartParams & Params)
```

AST · строки 26–43

```
28 Вызывает Super::StartShakePatternImpl(Params)
30 Если (!Params.bIsRestarting)
35   Записывает в InitialLocationOffset значение FVector3f((float)FMath::RandHelper(255), (float)FMath::RandHelper(255), (float)FMath::RandHelper(255))
36   Записывает в InitialRotationOffset значение FVector3f((float)FMath::RandHelper(255), (float)FMath::RandHelper(255), (float)FMath::RandHelper(255))
37   Записывает в InitialFOVOffset значение (float)FMath::RandHelper(255)
39   Записывает в CurrentLocationOffset значение InitialLocationOffset
40   Записывает в CurrentRotationOffset значение InitialRotationOffset
41   Записывает в CurrentFOVOffset значение InitialFOVOffset
```

<a id="sym-103772"></a>

## UPerlinNoiseCameraShakePattern::UpdateShakePatternImpl

Plugins/Cameras/EngineCameras/Source/EngineCameras/Private/Shakes/PerlinNoiseCameraShakePattern.cpp, строка 45 · function

```
void UPerlinNoiseCameraShakePattern::UpdateShakePatternImpl(const FCameraShakePatternUpdateParams & Params,FCameraShakePatternUpdateResult & OutResult)
```

AST · строки 45–51

```
47 Вызывает UpdatePerlinNoise(Params.DeltaTime, OutResult)
49 Объявляет — const float BlendWeight = State.Update(Params.DeltaTime);
50 Вызывает OutResult.ApplyScale(BlendWeight)
```

<a id="sym-103773"></a>

## UPerlinNoiseCameraShakePattern::ScrubShakePatternImpl

Plugins/Cameras/EngineCameras/Source/EngineCameras/Private/Shakes/PerlinNoiseCameraShakePattern.cpp, строка 53 · function

```
void UPerlinNoiseCameraShakePattern::ScrubShakePatternImpl(const FCameraShakePatternScrubParams & Params,FCameraShakePatternUpdateResult & OutResult)
```

AST · строки 53–64

```
56 Записывает в CurrentLocationOffset значение InitialLocationOffset
57 Записывает в CurrentRotationOffset значение InitialRotationOffset
58 Записывает в CurrentFOVOffset значение InitialFOVOffset
60 Вызывает UpdatePerlinNoise(Params.AbsoluteTime, OutResult)
62 Объявляет — const float BlendWeight = State.Scrub(Params.AbsoluteTime);
63 Вызывает OutResult.ApplyScale(BlendWeight)
```

<a id="sym-103774"></a>

## UPerlinNoiseCameraShakePattern::UpdatePerlinNoise

Plugins/Cameras/EngineCameras/Source/EngineCameras/Private/Shakes/PerlinNoiseCameraShakePattern.cpp, строка 66 · function

```
void UPerlinNoiseCameraShakePattern::UpdatePerlinNoise(float DeltaTime,FCameraShakePatternUpdateResult & OutResult)
```

AST · строки 66–77

```
68 Записывает в OutResult.Location.X значение X.Update(DeltaTime, LocationAmplitudeMultiplier, LocationFrequencyMultiplier, CurrentLocationOffset.X)
69 Записывает в OutResult.Location.Y значение Y.Update(DeltaTime, LocationAmplitudeMultiplier, LocationFrequencyMultiplier, CurrentLocationOffset.Y)
70 Записывает в OutResult.Location.Z значение Z.Update(DeltaTime, LocationAmplitudeMultiplier, LocationFrequencyMultiplier, CurrentLocationOffset.Z)
72 Записывает в OutResult.Rotation.Pitch значение Pitch.Update(DeltaTime, RotationAmplitudeMultiplier, RotationFrequencyMultiplier, CurrentRotationOffset.X)
73 Записывает в OutResult.Rotation.Yaw значение Yaw.Update( DeltaTime, RotationAmplitudeMultiplier, RotationFrequencyMultiplier, CurrentRotationOffset.Y)
74 Записывает в OutResult.Rotation.Roll значение Roll.Update( DeltaTime, RotationAmplitudeMultiplier, RotationFrequencyMultiplier, CurrentRotationOffset.Z)
76 Записывает в OutResult.FOV значение FOV.Update(DeltaTime, 1.f, 1.f, CurrentFOVOffset)
```

<a id="sym-103775"></a>

## USimpleCameraShakePattern::GetShakePatternInfoImpl

Plugins/Cameras/EngineCameras/Source/EngineCameras/Private/Shakes/SimpleCameraShakePattern.cpp, строка 7 · function

```
void USimpleCameraShakePattern::GetShakePatternInfoImpl(FCameraShakeInfo & OutInfo) const
```

AST · строки 7–20

```
9 Если (Duration > 0.f)
11   Записывает в OutInfo.Duration значение Duration
13 Иначе
15   Записывает в OutInfo.Duration значение FCameraShakeDuration::Infinite()
18 Записывает в OutInfo.BlendIn значение BlendInTime
19 Записывает в OutInfo.BlendOut значение BlendOutTime
```

<a id="sym-103776"></a>

## USimpleCameraShakePattern::StartShakePatternImpl

Plugins/Cameras/EngineCameras/Source/EngineCameras/Private/Shakes/SimpleCameraShakePattern.cpp, строка 22 · function

```
void USimpleCameraShakePattern::StartShakePatternImpl(const FCameraShakePatternStartParams & Params)
```

Передаёт управление State.Start с аргументами this, Params. Сам вызов записан как отдельная инструкция.

AST · строки 22–25

```
24 Вызывает State.Start(this, Params)
```

<a id="sym-103777"></a>

## USimpleCameraShakePattern::IsFinishedImpl

Plugins/Cameras/EngineCameras/Source/EngineCameras/Private/Shakes/SimpleCameraShakePattern.cpp, строка 27 · function

```
bool USimpleCameraShakePattern::IsFinishedImpl() const
```

AST · строки 27–30

```
29 Возвращает !State.IsPlaying()
```

<a id="sym-103778"></a>

## USimpleCameraShakePattern::StopShakePatternImpl

Plugins/Cameras/EngineCameras/Source/EngineCameras/Private/Shakes/SimpleCameraShakePattern.cpp, строка 32 · function

```
void USimpleCameraShakePattern::StopShakePatternImpl(const FCameraShakePatternStopParams & Params)
```

Передаёт управление State.Stop с аргументами Params.bImmediately. Сам вызов записан как отдельная инструкция.

AST · строки 32–35

```
34 Вызывает State.Stop(Params.bImmediately)
```

<a id="sym-103779"></a>

## USimpleCameraShakePattern::TeardownShakePatternImpl

Plugins/Cameras/EngineCameras/Source/EngineCameras/Private/Shakes/SimpleCameraShakePattern.cpp, строка 37 · function

```
void USimpleCameraShakePattern::TeardownShakePatternImpl()
```

AST · строки 37–40

```
39 Записывает в State значение FCameraShakeState()
```

<a id="sym-103780"></a>

## FWaveOscillator::Initialize

Plugins/Cameras/EngineCameras/Source/EngineCameras/Private/Shakes/WaveOscillatorCameraShakePattern.cpp, строка 7 · function

```
float FWaveOscillator::Initialize(float & OutInitialOffset) const
```

AST · строки 7–13

```
9 Записывает в OutInitialOffset значение (InitialOffsetType == EInitialWaveOscillatorOffsetType::Random) ? FMath::FRand() * (2.f * PI) : 0.f
12 Возвращает Amplitude * FMath::Sin(OutInitialOffset)
```

<a id="sym-103781"></a>

## FWaveOscillator::Update

Plugins/Cameras/EngineCameras/Source/EngineCameras/Private/Shakes/WaveOscillatorCameraShakePattern.cpp, строка 15 · function

```
float FWaveOscillator::Update(float DeltaTime,float AmplitudeMultiplier,float FrequencyMultiplier,float & InOutCurrentOffset) const
```

AST · строки 15–24

```
17 Объявляет — const float TotalAmplitude = Amplitude * AmplitudeMultiplier;
18 Если (TotalAmplitude != 0.f)
20   Обновляет InOutCurrentOffset операцией += с DeltaTime * Frequency * FrequencyMultiplier * (2.f * PI)
21   Возвращает TotalAmplitude * FMath::Sin(InOutCurrentOffset)
23 Возвращает 0.f
```

<a id="sym-103782"></a>

## UWaveOscillatorCameraShakePattern::UWaveOscillatorCameraShakePattern

Plugins/Cameras/EngineCameras/Source/EngineCameras/Private/Shakes/WaveOscillatorCameraShakePattern.cpp, строка 26 · function

```
UWaveOscillatorCameraShakePattern::UWaveOscillatorCameraShakePattern(const FObjectInitializer & ObjInit)
```

AST · строки 26–32

```
27 Инициализирует — : Super(ObjInit)
30 Записывает в RotationAmplitudeMultiplier значение 0.f
31 Записывает в FOV.Amplitude значение 0.f
```

<a id="sym-103783"></a>

## UWaveOscillatorCameraShakePattern::StartShakePatternImpl

Plugins/Cameras/EngineCameras/Source/EngineCameras/Private/Shakes/WaveOscillatorCameraShakePattern.cpp, строка 34 · function

```
void UWaveOscillatorCameraShakePattern::StartShakePatternImpl(const FCameraShakePatternStartParams & Params)
```

AST · строки 34–56

```
36 Вызывает Super::StartShakePatternImpl(Params)
38 Если (!Params.bIsRestarting)
40   Вызывает X.Initialize(InitialLocationOffset.X)
41   Вызывает Y.Initialize(InitialLocationOffset.Y)
42   Вызывает Z.Initialize(InitialLocationOffset.Z)
44   Записывает в CurrentLocationOffset значение InitialLocationOffset
46   Вызывает Pitch.Initialize(InitialRotationOffset.X)
47   Вызывает Yaw.Initialize( InitialRotationOffset.Y)
48   Вызывает Roll.Initialize( InitialRotationOffset.Z)
50   Записывает в CurrentRotationOffset значение InitialRotationOffset
52   Вызывает FOV.Initialize(InitialFOVOffset)
54   Записывает в CurrentFOVOffset значение InitialFOVOffset
```

<a id="sym-103784"></a>

## UWaveOscillatorCameraShakePattern::UpdateShakePatternImpl

Plugins/Cameras/EngineCameras/Source/EngineCameras/Private/Shakes/WaveOscillatorCameraShakePattern.cpp, строка 58 · function

```
void UWaveOscillatorCameraShakePattern::UpdateShakePatternImpl(const FCameraShakePatternUpdateParams & Params,FCameraShakePatternUpdateResult & OutResult)
```

AST · строки 58–64

```
60 Вызывает UpdateOscillators(Params.DeltaTime, OutResult)
62 Объявляет — const float BlendWeight = State.Update(Params.DeltaTime);
63 Вызывает OutResult.ApplyScale(BlendWeight)
```

<a id="sym-103785"></a>

## UWaveOscillatorCameraShakePattern::ScrubShakePatternImpl

Plugins/Cameras/EngineCameras/Source/EngineCameras/Private/Shakes/WaveOscillatorCameraShakePattern.cpp, строка 66 · function

```
void UWaveOscillatorCameraShakePattern::ScrubShakePatternImpl(const FCameraShakePatternScrubParams & Params,FCameraShakePatternUpdateResult & OutResult)
```

AST · строки 66–77

```
69 Записывает в CurrentLocationOffset значение InitialLocationOffset
70 Записывает в CurrentRotationOffset значение InitialRotationOffset
71 Записывает в CurrentFOVOffset значение InitialFOVOffset
73 Вызывает UpdateOscillators(Params.AbsoluteTime, OutResult)
75 Объявляет — const float BlendWeight = State.Scrub(Params.AbsoluteTime);
76 Вызывает OutResult.ApplyScale(BlendWeight)
```

<a id="sym-103786"></a>

## UWaveOscillatorCameraShakePattern::UpdateOscillators

Plugins/Cameras/EngineCameras/Source/EngineCameras/Private/Shakes/WaveOscillatorCameraShakePattern.cpp, строка 79 · function

```
void UWaveOscillatorCameraShakePattern::UpdateOscillators(float DeltaTime,FCameraShakePatternUpdateResult & OutResult)
```

AST · строки 79–90

```
81 Записывает в OutResult.Location.X значение X.Update(DeltaTime, LocationAmplitudeMultiplier, LocationFrequencyMultiplier, CurrentLocationOffset.X)
82 Записывает в OutResult.Location.Y значение Y.Update(DeltaTime, LocationAmplitudeMultiplier, LocationFrequencyMultiplier, CurrentLocationOffset.Y)
83 Записывает в OutResult.Location.Z значение Z.Update(DeltaTime, LocationAmplitudeMultiplier, LocationFrequencyMultiplier, CurrentLocationOffset.Z)
85 Записывает в OutResult.Rotation.Pitch значение Pitch.Update(DeltaTime, RotationAmplitudeMultiplier, RotationFrequencyMultiplier, CurrentRotationOffset.X)
86 Записывает в OutResult.Rotation.Yaw значение Yaw.Update( DeltaTime, RotationAmplitudeMultiplier, RotationFrequencyMultiplier, CurrentRotationOffset.Y)
87 Записывает в OutResult.Rotation.Roll значение Roll.Update( DeltaTime, RotationAmplitudeMultiplier, RotationFrequencyMultiplier, CurrentRotationOffset.Z)
89 Записывает в OutResult.FOV значение FOV.Update(DeltaTime, 1.f, 1.f, CurrentFOVOffset)
```

<a id="sym-103787"></a>

## FCameraShakeStateUpdate::RunTest

Plugins/Cameras/EngineCameras/Source/EngineCameras/Private/Tests/CameraShakeStateTests.cpp, строка 11 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FCameraShakeStateUpdate,"System.Engine.Cameras.ShakeStateUpdate",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FCameraShakeStateUpdate::RunTest(const FString & Parameters)
```

AST · строки 11–26

```
13 Объявляет — FCameraShakeInfo Info;
14 Записывает в Info.Duration значение 1.f
15 Записывает в Info.BlendIn значение 0.2f
16 Записывает в Info.BlendOut значение 0.2f
18 Объявляет — FCameraShakeState State;
19 Вызывает State.Start(Info)
20 Вызывает UTEST_EQUAL("Update 1", State.Update(0.1f), 0.5f)
21 Вызывает UTEST_EQUAL("Update 2", State.Update(0.1f), 1.f)
22 Вызывает UTEST_EQUAL("Update 3", State.Update(0.6f), 1.f)
23 Вызывает UTEST_EQUAL("Update 4", State.Update(0.1f), 0.5f)
25 Возвращает true
```

<a id="sym-103788"></a>

## FCameraShakeStateRestart::RunTest

Plugins/Cameras/EngineCameras/Source/EngineCameras/Private/Tests/CameraShakeStateTests.cpp, строка 31 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FCameraShakeStateRestart,"System.Engine.Cameras.ShakeStateRestart",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FCameraShakeStateRestart::RunTest(const FString & Parameters)
```

AST · строки 31–66

```
35 Объявляет — FCameraShakeInfo Info;
36 Записывает в Info.Duration значение 1.f
38 Объявляет — FCameraShakeState State;
39 Вызывает State.Start(Info)
40 Вызывает State.Update(0.5f)
41 Вызывает State.Start(Info)
42 Вызывает UTEST_EQUAL("ElapsedTime", State.GetElapsedTime(), 0.f)
47 Объявляет — FCameraShakeInfo Info;
48 Записывает в Info.Duration значение 1.f
49 Записывает в Info.BlendIn значение 0.2f
50 Записывает в Info.BlendOut значение 0.3f
52 Объявляет — FCameraShakeState State;
53 Вызывает State.Start(Info)
54 Вызывает UTEST_EQUAL("Update", State.Update(0.85f), 0.5f)
58 Вызывает State.Start(Info)
59 Вызывает UTEST_TRUE("BlendingIn", State.IsBlendingIn())
60 Вызывает UTEST_EQUAL("BlendingInTime", State.GetCurrentBlendInTime(), 0.1f)
61 Вызывает UTEST_EQUAL("ElapsedTime", State.GetElapsedTime(), 0.f)
62 Вызывает UTEST_EQUAL("Duration", State.GetDuration(), 1.f)
65 Возвращает true
```

<a id="sym-103789"></a>

## FCameraShakeStateScrub::RunTest

Plugins/Cameras/EngineCameras/Source/EngineCameras/Private/Tests/CameraShakeStateTests.cpp, строка 71 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FCameraShakeStateScrub,"System.Engine.Cameras.ShakeStateScrub",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FCameraShakeStateScrub::RunTest(const FString & Parameters)
```

AST · строки 71–100

```
73 Объявляет — FCameraShakeInfo Info;
74 Записывает в Info.Duration значение 1.f
75 Записывает в Info.BlendIn значение 0.2f
76 Записывает в Info.BlendOut значение 0.2f
78 Объявляет — FCameraShakeState State;
79 Вызывает State.Start(Info)
81 Вызывает UTEST_EQUAL("Scrub 1", State.Scrub(0.1f), 0.5f)
82 Вызывает UTEST_TRUE("Scrub 1", State.IsPlaying())
84 Вызывает UTEST_EQUAL("Scrub 2", State.Scrub(0.4f), 1.f)
85 Вызывает UTEST_TRUE("Scrub 2", State.IsPlaying())
87 Вызывает UTEST_EQUAL("Scrub 3", State.Scrub(-1.f), 0.f)
88 Вызывает UTEST_FALSE("Scrub 3", State.IsPlaying())
90 Вызывает UTEST_EQUAL("Scrub 4", State.Scrub(0.2f), 1.0f)
91 Вызывает UTEST_TRUE("Scrub 4", State.IsPlaying())
93 Вызывает UTEST_EQUAL("Scrub 5", State.Scrub(2.0f), 0.0f)
94 Вызывает UTEST_FALSE("Scrub 5", State.IsPlaying())
96 Вызывает UTEST_EQUAL("Scrub 6", State.Scrub(0.9f), 0.5f)
97 Вызывает UTEST_TRUE("Scrub 6", State.IsPlaying())
99 Возвращает true
```

<a id="sym-103790"></a>

## FCameraShakeStateDurationOverride::RunTest

Plugins/Cameras/EngineCameras/Source/EngineCameras/Private/Tests/CameraShakeStateTests.cpp, строка 105 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FCameraShakeStateDurationOverride,"System.Engine.Cameras.ShakeStateDurationOverride",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FCameraShakeStateDurationOverride::RunTest(const FString & Parameters)
```

AST · строки 105–131

```
107 Объявляет — FCameraShakeInfo Info;
108 Записывает в Info.Duration значение 1.f
109 Записывает в Info.BlendIn значение 0.2f
110 Записывает в Info.BlendOut значение 0.2f
112 Объявляет — FCameraShakeState State;
113 Вызывает State.Start(Info, 0.5f)
115 Вызывает UTEST_EQUAL("Update 1", State.Update(0.1f), 0.5f)
116 Вызывает UTEST_TRUE("Update 1", State.IsPlaying())
118 Вызывает UTEST_EQUAL("Update 2", State.Update(0.1f), 1.f)
119 Вызывает UTEST_TRUE("Update 2", State.IsPlaying())
121 Вызывает UTEST_EQUAL("Update 3", State.Update(0.1f), 1.f)
122 Вызывает UTEST_TRUE("Update 3", State.IsPlaying())
124 Вызывает UTEST_EQUAL("Update 4", State.Update(0.1f), 0.5f)
125 Вызывает UTEST_TRUE("Update 4", State.IsPlaying())
127 Вызывает UTEST_EQUAL("Update 5", State.Update(0.1f), 0.0f)
128 Вызывает UTEST_FALSE("Update 5", State.IsPlaying())
130 Возвращает true
```

<a id="sym-103791"></a>

## UConstantCameraShakePattern::UConstantCameraShakePattern

Plugins/Cameras/EngineCameras/Source/EngineCameras/Private/Tests/CameraShakeTestObjects.cpp, строка 7 · function

```
UConstantCameraShakePattern::UConstantCameraShakePattern(const FObjectInitializer & ObjectInitializer)
```

AST · строки 7–10

```
8 Инициализирует — : Super(ObjectInitializer)
9 Пустое тело функции.
```

<a id="sym-103792"></a>

## UConstantCameraShakePattern::UpdateShakePatternImpl

Plugins/Cameras/EngineCameras/Source/EngineCameras/Private/Tests/CameraShakeTestObjects.cpp, строка 12 · function

```
void UConstantCameraShakePattern::UpdateShakePatternImpl(const FCameraShakePatternUpdateParams & Params,FCameraShakePatternUpdateResult & OutResult)
```

AST · строки 12–19

```
14 Записывает в OutResult.Location значение LocationOffset
15 Записывает в OutResult.Rotation значение RotationOffset
17 Объявляет — const float BlendWeight = State.Update(Params.DeltaTime);
18 Вызывает OutResult.ApplyScale(BlendWeight)
```

<a id="sym-103793"></a>

## UTestCameraShake::CreateWithPattern

Plugins/Cameras/EngineCameras/Source/EngineCameras/Private/Tests/CameraShakeTestObjects.h, строка 22 · function

```
FTestCameraShakeAndPattern<T> UTestCameraShake::CreateWithPattern()
```

AST · строки 22–26

```
24 Объявляет — UTestCameraShake* Shake = NewObject<UTestCameraShake>();
25 Возвращает FTestCameraShakeAndPattern<T> { Shake, Shake->ChangeRootShakePattern<T>() }
```

<a id="sym-103794"></a>

## UConstantCameraShakePattern::UConstantCameraShakePattern

Plugins/Cameras/EngineCameras/Source/EngineCameras/Private/Tests/CameraShakeTestObjects.h, строка 36 · prototype

```
UConstantCameraShakePattern::UConstantCameraShakePattern(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0104.md#sym-103791)

<a id="sym-103795"></a>

## UConstantCameraShakePattern::UpdateShakePatternImpl

Plugins/Cameras/EngineCameras/Source/EngineCameras/Private/Tests/CameraShakeTestObjects.h, строка 45 · prototype

```
void UConstantCameraShakePattern::UpdateShakePatternImpl(const FCameraShakePatternUpdateParams & Params,FCameraShakePatternUpdateResult & OutResult)
```

[Разбор связанной реализации](symbols-0104.md#sym-103792)

<a id="sym-103796"></a>

## FCameraShakeNullTest::RunTest

Plugins/Cameras/EngineCameras/Source/EngineCameras/Private/Tests/CameraShakeTests.cpp, строка 14 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FCameraShakeNullTest,"System.Engine.Cameras.NullCameraShake",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FCameraShakeNullTest::RunTest(const FString & Parameters)
```

AST · строки 14–24

```
16 Объявляет — FMinimalViewInfo ViewInfo;
17 Объявляет — auto TestShake = UTestCameraShake::CreateWithPattern<UConstantCameraShakePattern>();
18 Записывает в TestShake.Pattern->Duration значение 2.f
19 Вызывает TestShake.Shake->StartShake(nullptr, 1.f, ECameraShakePlaySpace::CameraLocal)
20 Вызывает TestShake.Shake->UpdateAndApplyCameraShake(1.f, 1.f, ViewInfo)
21 Вызывает UTEST_EQUAL("Location offset", ViewInfo.Location, FVector::ZeroVector)
22 Вызывает UTEST_EQUAL("Rotation offset", ViewInfo.Rotation, FRotator::ZeroRotator)
23 Возвращает true
```

<a id="sym-103797"></a>

## FCameraShakeLocalOffsetTest::RunTest

Plugins/Cameras/EngineCameras/Source/EngineCameras/Private/Tests/CameraShakeTests.cpp, строка 29 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FCameraShakeLocalOffsetTest,"System.Engine.Cameras.LocalOffsetCameraShake",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FCameraShakeLocalOffsetTest::RunTest(const FString & Parameters)
```

AST · строки 29–42

```
31 Объявляет — FMinimalViewInfo ViewInfo;
32 Записывает в ViewInfo.Location значение FVector(100, 200, 50)
33 Записывает в ViewInfo.Rotation значение FRotator(0, 90, 0)
34 Объявляет — auto TestShake = UTestCameraShake::CreateWithPattern<UConstantCameraShakePattern>();
35 Записывает в TestShake.Pattern->Duration значение 2.f
36 Записывает в TestShake.Pattern->LocationOffset значение { 10, 0, 0 }
37 Вызывает TestShake.Shake->StartShake(nullptr, 1.f, ECameraShakePlaySpace::CameraLocal)
38 Вызывает TestShake.Shake->UpdateAndApplyCameraShake(1.f, 1.f, ViewInfo)
39 Вызывает UTEST_EQUAL("Location offset", ViewInfo.Location, FVector(100, 210, 50))
40 Вызывает UTEST_EQUAL("Rotation offset", ViewInfo.Rotation, FRotator(0, 90, 0))
41 Возвращает true
```

<a id="sym-103798"></a>

## FCameraShakeWorldOffsetTest::RunTest

Plugins/Cameras/EngineCameras/Source/EngineCameras/Private/Tests/CameraShakeTests.cpp, строка 47 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FCameraShakeWorldOffsetTest,"System.Engine.Cameras.WorldOffsetCameraShake",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FCameraShakeWorldOffsetTest::RunTest(const FString & Parameters)
```

AST · строки 47–60

```
49 Объявляет — FMinimalViewInfo ViewInfo;
50 Записывает в ViewInfo.Location значение FVector(100, 200, 50)
51 Записывает в ViewInfo.Rotation значение FRotator(0, 90, 0)
52 Объявляет — auto TestShake = UTestCameraShake::CreateWithPattern<UConstantCameraShakePattern>();
53 Записывает в TestShake.Pattern->Duration значение 2.f
54 Записывает в TestShake.Pattern->LocationOffset значение { 10, 0, 0 }
55 Вызывает TestShake.Shake->StartShake(nullptr, 1.f, ECameraShakePlaySpace::World)
56 Вызывает TestShake.Shake->UpdateAndApplyCameraShake(1.f, 1.f, ViewInfo)
57 Вызывает UTEST_EQUAL("Location offset", ViewInfo.Location, FVector(110, 200, 50))
58 Вызывает UTEST_EQUAL("Rotation offset", ViewInfo.Rotation, FRotator(0, 90, 0))
59 Возвращает true
```

<a id="sym-103799"></a>

## FCameraShakeUserDefinedOffsetTest::RunTest

Plugins/Cameras/EngineCameras/Source/EngineCameras/Private/Tests/CameraShakeTests.cpp, строка 65 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FCameraShakeUserDefinedOffsetTest,"System.Engine.Cameras.UserDefinedOffsetCameraShake",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FCameraShakeUserDefinedOffsetTest::RunTest(const FString & Parameters)
```

AST · строки 65–79

```
67 Объявляет — FMinimalViewInfo ViewInfo;
68 Записывает в ViewInfo.Location значение FVector(100, 200, 50)
69 Записывает в ViewInfo.Rotation значение FRotator(0, 90, 0)
70 Объявляет — auto TestShake = UTestCameraShake::CreateWithPattern<UConstantCameraShakePattern>();
71 Записывает в TestShake.Pattern->Duration значение 2.f
72 Записывает в TestShake.Pattern->LocationOffset значение { 10, 0, 0 }
73 Объявляет — FRotator UserPlaySpaceRot(90, 0, 0);
74 Вызывает TestShake.Shake->StartShake(nullptr, 1.f, ECameraShakePlaySpace::UserDefined, UserPlaySpaceRot)
75 Вызывает TestShake.Shake->UpdateAndApplyCameraShake(1.f, 1.f, ViewInfo)
76 Вызывает UTEST_EQUAL("Location offset", ViewInfo.Location, FVector(100, 200, 60))
77 Вызывает UTEST_EQUAL("Rotation offset", ViewInfo.Rotation, FRotator(0, 90, 0))
78 Возвращает true
```

<a id="sym-103800"></a>

## FCameraShakeSingleInstanceRestartTest::RunTest

Plugins/Cameras/EngineCameras/Source/EngineCameras/Private/Tests/CameraShakeTests.cpp, строка 84 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FCameraShakeSingleInstanceRestartTest,"System.Engine.Cameras.SingleInstanceShakeRestart",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FCameraShakeSingleInstanceRestartTest::RunTest(const FString & Parameters)
```

AST · строки 84–149

```
86 Объявляет — UCameraShakeBase* TestShake = NewObject<UDefaultCameraShakeBase>();
87 Объявляет — UWaveOscillatorCameraShakePattern* OscPattern = TestShake->ChangeRootShakePattern<UWaveOscillatorCameraShakePattern>();
88 Записывает в OscPattern->BlendInTime значение 1.f
89 Записывает в OscPattern->BlendOutTime значение 2.f
90 Записывает в OscPattern->Duration значение 5.f
91 Записывает в OscPattern->X.Amplitude значение 8.f
92 Записывает в OscPattern->X.Frequency значение 1.f
93 Записывает в OscPattern->X.InitialOffsetType значение EInitialWaveOscillatorOffsetType::Zero
94 Записывает в TestShake->bSingleInstance значение true
103 Объявляет — FMinimalViewInfo ViewInfo;
104 Вызывает TestShake->StartShake(nullptr, 1.f, ECameraShakePlaySpace::CameraLocal)
106 Объявляет — const FVector::FReal Tolerance = KINDA_SMALL_NUMBER;
109 Записывает в ViewInfo.Location значение FVector::ZeroVector
110 Записывает в ViewInfo.Rotation значение FRotator::ZeroRotator
111 Вызывает TestShake->UpdateAndApplyCameraShake(0.25f, 1.f, ViewInfo)
112 Вызывает UTEST_EQUAL_TOLERANCE("First update", ViewInfo.Location.X, 0.25f * 8.f * (FVector::FReal)FMath::Sin(PI / 2.f), Tolerance)
115 Записывает в ViewInfo.Location значение FVector::ZeroVector
116 Записывает в ViewInfo.Rotation значение FRotator::ZeroRotator
117 Вызывает TestShake->UpdateAndApplyCameraShake(0.25f, 1.f, ViewInfo)
118 Вызывает UTEST_EQUAL_TOLERANCE("Second update", ViewInfo.Location.X, 0.5f * 8.f * (FVector::FReal)FMath::Sin(PI), Tolerance)
121 Записывает в ViewInfo.Location значение FVector::ZeroVector
122 Записывает в ViewInfo.Rotation значение FRotator::ZeroRotator
123 Вызывает TestShake->UpdateAndApplyCameraShake(0.5f, 1.f, ViewInfo)
124 Вызывает UTEST_EQUAL_TOLERANCE("Third update", ViewInfo.Location.X, 8.f * (FVector::FReal)FMath::Sin(2.f * PI), Tolerance)
127 Записывает в ViewInfo.Location значение FVector::ZeroVector
128 Записывает в ViewInfo.Rotation значение FRotator::ZeroRotator
129 Вызывает TestShake->UpdateAndApplyCameraShake(3.f, 1.f, ViewInfo)
130 Вызывает UTEST_EQUAL_TOLERANCE("Fourth update", ViewInfo.Location.X, 0.5f * 8.f * (FVector::FReal)FMath::Sin(8.f * PI), Tolerance)
134 Вызывает TestShake->StartShake(nullptr, 1.f, ECameraShakePlaySpace::CameraLocal)
137 Записывает в ViewInfo.Location значение FVector::ZeroVector
138 Записывает в ViewInfo.Rotation значение FRotator::ZeroRotator
139 Вызывает TestShake->UpdateAndApplyCameraShake(0.25f, 1.f, ViewInfo)
140 Вызывает UTEST_EQUAL_TOLERANCE("Fifth update", ViewInfo.Location.X, 0.75f * 8.f * (FVector::FReal)FMath::Sin(PI / 2.f), Tolerance)
143 Записывает в ViewInfo.Location значение FVector::ZeroVector
144 Записывает в ViewInfo.Rotation значение FRotator::ZeroRotator
145 Вызывает TestShake->UpdateAndApplyCameraShake(0.25f, 1.f, ViewInfo)
146 Вызывает UTEST_EQUAL_TOLERANCE("Sixth update", ViewInfo.Location.X, 8.f * (FVector::FReal)FMath::Sin(PI), Tolerance)
148 Возвращает true
```

<a id="sym-103801"></a>

## FCompositeCameraShakeRunTest::RunTest

Plugins/Cameras/EngineCameras/Source/EngineCameras/Private/Tests/CameraShakeTests.cpp, строка 154 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FCompositeCameraShakeRunTest,"System.Engine.Cameras.CompositeCameraShakeRunTest",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FCompositeCameraShakeRunTest::RunTest(const FString & Parameters)
```

AST · строки 154–306

```
156 Объявляет — auto TestShake = UTestCameraShake::CreateWithPattern<UCompositeCameraShakePattern>();
158 Объявляет — UConstantCameraShakePattern* ChildPattern1 = TestShake.Pattern->AddChildPattern<UConstantCameraShakePattern>();
159 Записывает в ChildPattern1->Duration значение 1.f
160 Записывает в ChildPattern1->BlendInTime значение ChildPattern1->BlendOutTime = 0.2f
161 Записывает в ChildPattern1->LocationOffset значение FVector(1.f, 0, 0)
163 Объявляет — UConstantCameraShakePattern* ChildPattern2 = TestShake.Pattern->AddChildPattern<UConstantCameraShakePattern>();
164 Записывает в ChildPattern2->Duration значение 2.f
165 Записывает в ChildPattern2->BlendInTime значение ChildPattern2->BlendOutTime = 0.3f
166 Записывает в ChildPattern2->LocationOffset значение FVector(1.f, 0, 0)
170 Объявляет — FMinimalViewInfo ViewInfo;
171 Вызывает TestShake.Shake->StartShake(nullptr, 1.f, ECameraShakePlaySpace::CameraLocal)
172 Вызывает UTEST_FALSE("Composite shake is still active", TestShake.Shake->IsFinished())
175 Записывает в ViewInfo.Location значение FVector::ZeroVector
176 Вызывает TestShake.Shake->UpdateAndApplyCameraShake(0.1f, 1.f, ViewInfo)
177 Вызывает UTEST_FALSE("Composite shake is still active", TestShake.Shake->IsFinished())
178 Вызывает UTEST_EQUAL("Both children patterns are blending in", ViewInfo.Location, FVector((0.5f + 1.f/3.f), 0, 0))
181 Записывает в ViewInfo.Location значение FVector::ZeroVector
182 Вызывает TestShake.Shake->UpdateAndApplyCameraShake(0.4f, 1.f, ViewInfo)
183 Вызывает UTEST_FALSE("Composite shake is still active", TestShake.Shake->IsFinished())
184 Вызывает UTEST_EQUAL("Both children patterns active", ViewInfo.Location, FVector(2, 0, 0))
187 Записывает в ViewInfo.Location значение FVector::ZeroVector
188 Вызывает TestShake.Shake->UpdateAndApplyCameraShake(0.4f, 1.f, ViewInfo)
189 Вызывает UTEST_FALSE("Composite shake is still active", TestShake.Shake->IsFinished())
190 Вызывает UTEST_EQUAL("First child pattern is blending out", ViewInfo.Location, FVector(0.5f + 1.f, 0, 0))
193 Записывает в ViewInfo.Location значение FVector::ZeroVector
194 Вызывает TestShake.Shake->UpdateAndApplyCameraShake(0.1f, 1.f, ViewInfo)
195 Вызывает UTEST_FALSE("Composite shake is still active", TestShake.Shake->IsFinished())
196 Вызывает UTEST_EQUAL("First child pattern has ended", ViewInfo.Location, FVector(1, 0, 0))
199 Записывает в ViewInfo.Location значение FVector::ZeroVector
200 Вызывает TestShake.Shake->UpdateAndApplyCameraShake(0.85f, 1.f, ViewInfo)
201 Вызывает UTEST_FALSE("Composite shake is still active", TestShake.Shake->IsFinished())
202 Вызывает UTEST_EQUAL("Second child pattern is blending out", ViewInfo.Location, FVector(0.5f, 0, 0))
205 Записывает в ViewInfo.Location значение FVector::ZeroVector
206 Вызывает TestShake.Shake->UpdateAndApplyCameraShake(0.85f, 1.f, ViewInfo)
207 Вызывает UTEST_TRUE("Composite shake has ended", TestShake.Shake->IsFinished())
208 Вызывает UTEST_EQUAL("Both children patterns have ended", ViewInfo.Location, FVector(0, 0, 0))
210 Вызывает TestShake.Shake->TeardownShake()
215 Объявляет — FMinimalViewInfo ViewInfo;
216 Вызывает TestShake.Shake->StartShake(nullptr, 1.f, ECameraShakePlaySpace::CameraLocal)
219 Записывает в ViewInfo.Location значение FVector::ZeroVector
220 Вызывает TestShake.Shake->UpdateAndApplyCameraShake(0.5f, 1.f, ViewInfo)
222 Вызывает TestShake.Shake->StopShake(false)
226 Записывает в ViewInfo.Location значение FVector::ZeroVector
227 Вызывает TestShake.Shake->UpdateAndApplyCameraShake(0.1f, 1.f, ViewInfo)
228 Вызывает UTEST_FALSE("Composite shake is still active", TestShake.Shake->IsFinished())
229 Вызывает UTEST_EQUAL("Both patterns are blending out", ViewInfo.Location, FVector(0.5f + 2.f/3.f, 0, 0))
232 Записывает в ViewInfo.Location значение FVector::ZeroVector
233 Вызывает TestShake.Shake->UpdateAndApplyCameraShake(0.1f, 1.f, ViewInfo)
234 Вызывает UTEST_FALSE("Composite shake is still active", TestShake.Shake->IsFinished())
235 Вызывает UTEST_EQUAL("Second pattern is blending out", ViewInfo.Location, FVector(1.f/3.f, 0, 0))
238 Записывает в ViewInfo.Location значение FVector::ZeroVector
239 Вызывает TestShake.Shake->UpdateAndApplyCameraShake(0.1f, 1.f, ViewInfo)
240 Вызывает UTEST_TRUE("Composite shake has ended", TestShake.Shake->IsFinished())
241 Вызывает UTEST_EQUAL("Both children patterns ended", ViewInfo.Location, FVector(0, 0, 0))
243 Вызывает TestShake.Shake->TeardownShake()
248 Объявляет — FMinimalViewInfo ViewInfo;
249 Вызывает TestShake.Shake->StartShake(nullptr, 1.f, ECameraShakePlaySpace::CameraLocal)
252 Записывает в ViewInfo.Location значение FVector::ZeroVector
253 Вызывает TestShake.Shake->UpdateAndApplyCameraShake(0.85f, 1.f, ViewInfo)
255 Вызывает TestShake.Shake->StopShake(false)
259 Записывает в ViewInfo.Location значение FVector::ZeroVector
260 Вызывает TestShake.Shake->UpdateAndApplyCameraShake(0.1f, 1.f, ViewInfo)
261 Вызывает UTEST_FALSE("Composite shake is still active", TestShake.Shake->IsFinished())
262 Вызывает UTEST_EQUAL("Both children pattern are blending out", ViewInfo.Location, FVector(0.25f + 2.f/3.f, 0, 0))
265 Записывает в ViewInfo.Location значение FVector::ZeroVector
266 Вызывает TestShake.Shake->UpdateAndApplyCameraShake(0.05f, 1.f, ViewInfo)
267 Вызывает UTEST_FALSE("Composite shake is still active", TestShake.Shake->IsFinished())
268 Вызывает UTEST_EQUAL("Second child pattern is blending out", ViewInfo.Location, FVector(0.5f, 0, 0))
271 Записывает в ViewInfo.Location значение FVector::ZeroVector
272 Вызывает TestShake.Shake->UpdateAndApplyCameraShake(1.5f, 1.f, ViewInfo)
273 Вызывает UTEST_TRUE("Composite shake has ended", TestShake.Shake->IsFinished())
274 Вызывает UTEST_EQUAL("Both children patterns ended", ViewInfo.Location, FVector(0, 0, 0))
276 Вызывает TestShake.Shake->TeardownShake()
281 Объявляет — FMinimalViewInfo ViewInfo;
282 Вызывает TestShake.Shake->StartShake(nullptr, 1.f, ECameraShakePlaySpace::CameraLocal)
285 Записывает в ViewInfo.Location значение FVector::ZeroVector
286 Вызывает TestShake.Shake->UpdateAndApplyCameraShake(1.1f, 1.f, ViewInfo)
288 Вызывает TestShake.Shake->StopShake(false)
292 Записывает в ViewInfo.Location значение FVector::ZeroVector
293 Вызывает TestShake.Shake->UpdateAndApplyCameraShake(0.15f, 1.f, ViewInfo)
294 Вызывает UTEST_FALSE("Composite shake is still active", TestShake.Shake->IsFinished())
295 Вызывает UTEST_EQUAL("Second child pattern is blending out", ViewInfo.Location, FVector(0.5f, 0, 0))
297 Записывает в ViewInfo.Location значение FVector::ZeroVector
298 Вызывает TestShake.Shake->UpdateAndApplyCameraShake(0.15f, 1.f, ViewInfo)
299 Вызывает UTEST_TRUE("Composite shake has ended", TestShake.Shake->IsFinished())
300 Вызывает UTEST_EQUAL("Both children patterns ended", ViewInfo.Location, FVector(0, 0, 0))
302 Вызывает TestShake.Shake->TeardownShake()
305 Возвращает true
```

<a id="sym-103802"></a>

## FCameraShakeImmediatelyStopInfiniteTest::RunTest

Plugins/Cameras/EngineCameras/Source/EngineCameras/Private/Tests/CameraShakeTests.cpp, строка 311 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FCameraShakeImmediatelyStopInfiniteTest,"System.Engine.Cameras.ImmediatelyStopInfiniteCameraShake",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FCameraShakeImmediatelyStopInfiniteTest::RunTest(const FString & Parameters)
```

AST · строки 311–340

```
313 Объявляет — FMinimalViewInfo ViewInfo;
314 Записывает в ViewInfo.Location значение FVector::ZeroVector
315 Записывает в ViewInfo.Rotation значение FRotator::ZeroRotator
316 Объявляет — auto TestShake = UTestCameraShake::CreateWithPattern<UConstantCameraShakePattern>();
317 Записывает в TestShake.Pattern->Duration значение -1.f
318 Записывает в TestShake.Pattern->LocationOffset значение { 10, 0, 0 }
320 Вызывает TestShake.Shake->StartShake(nullptr, 1.f, ECameraShakePlaySpace::CameraLocal)
321 Вызывает UTEST_FALSE("Infinite shake is running", TestShake.Shake->IsFinished())
322 Вызывает UTEST_TRUE("Infinite shake is active", TestShake.Shake->IsActive())
324 Записывает в ViewInfo.Location значение FVector::ZeroVector
325 Вызывает TestShake.Shake->UpdateAndApplyCameraShake(99.f, 1.f, ViewInfo)
326 Вызывает UTEST_FALSE("Infinite shake is still running", TestShake.Shake->IsFinished())
327 Вызывает UTEST_TRUE("Infinite shake is still active", TestShake.Shake->IsActive())
328 Вызывает UTEST_EQUAL("Location offset", ViewInfo.Location, FVector(10, 0, 0))
330 Записывает в ViewInfo.Location значение FVector::ZeroVector
331 Вызывает TestShake.Shake->UpdateAndApplyCameraShake(99.f, 1.f, ViewInfo)
332 Вызывает UTEST_FALSE("Infinite shake is still running", TestShake.Shake->IsFinished())
333 Вызывает UTEST_TRUE("Infinite shake is still active", TestShake.Shake->IsActive())
334 Вызывает UTEST_EQUAL("Location offset", ViewInfo.Location, FVector(10, 0, 0))
336 Вызывает TestShake.Shake->StopShake(true)
337 Вызывает UTEST_TRUE("Infinite shake is finished", TestShake.Shake->IsFinished())
339 Возвращает true
```

<a id="sym-103803"></a>

## FCameraShakeBlendOutInfiniteTest::RunTest

Plugins/Cameras/EngineCameras/Source/EngineCameras/Private/Tests/CameraShakeTests.cpp, строка 345 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FCameraShakeBlendOutInfiniteTest,"System.Engine.Cameras.BlendOutInfiniteCameraShake",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FCameraShakeBlendOutInfiniteTest::RunTest(const FString & Parameters)
```

AST · строки 345–378

```
347 Объявляет — FMinimalViewInfo ViewInfo;
348 Записывает в ViewInfo.Location значение FVector::ZeroVector
349 Записывает в ViewInfo.Rotation значение FRotator::ZeroRotator
350 Объявляет — auto TestShake = UTestCameraShake::CreateWithPattern<UConstantCameraShakePattern>();
351 Записывает в TestShake.Pattern->Duration значение -1.f
352 Записывает в TestShake.Pattern->LocationOffset значение { 10, 0, 0 }
353 Записывает в TestShake.Pattern->BlendOutTime значение 1.f
355 Вызывает TestShake.Shake->StartShake(nullptr, 1.f, ECameraShakePlaySpace::CameraLocal)
356 Вызывает UTEST_FALSE("Infinite shake is running", TestShake.Shake->IsFinished())
357 Вызывает UTEST_TRUE("Infinite shake is active", TestShake.Shake->IsActive())
359 Записывает в ViewInfo.Location значение FVector::ZeroVector
360 Вызывает TestShake.Shake->UpdateAndApplyCameraShake(99.f, 1.f, ViewInfo)
361 Вызывает UTEST_FALSE("Infinite shake is still running", TestShake.Shake->IsFinished())
362 Вызывает UTEST_TRUE("Infinite shake is still active", TestShake.Shake->IsActive())
363 Вызывает UTEST_EQUAL("Location offset", ViewInfo.Location, FVector(10, 0, 0))
365 Записывает в ViewInfo.Location значение FVector::ZeroVector
366 Вызывает TestShake.Shake->StopShake(false)
367 Вызывает TestShake.Shake->UpdateAndApplyCameraShake(0.5f, 1.f, ViewInfo)
368 Вызывает UTEST_FALSE("Infinite shake is still running", TestShake.Shake->IsFinished())
369 Вызывает UTEST_TRUE("Infinite shake is still active", TestShake.Shake->IsActive())
370 Вызывает UTEST_EQUAL("Location offset", ViewInfo.Location, FVector(5, 0, 0))
372 Записывает в ViewInfo.Location значение FVector::ZeroVector
373 Вызывает TestShake.Shake->UpdateAndApplyCameraShake(0.5f, 1.f, ViewInfo)
374 Вызывает UTEST_TRUE("Infinite shake is finished", TestShake.Shake->IsFinished())
375 Вызывает UTEST_EQUAL("Location offset", ViewInfo.Location, FVector(0, 0, 0))
377 Возвращает true
```

<a id="sym-103804"></a>

## FCameraAnimationHandle::FCameraAnimationHandle

Plugins/Cameras/EngineCameras/Source/EngineCameras/Public/Animations/CameraAnimationCameraModifier.h, строка 98 · function

```
FCameraAnimationHandle::FCameraAnimationHandle()
```

AST · строки 98–98

```
98 Инициализирует — : InstanceID(MAX_uint16), InstanceSerial(0)
98 Пустое тело функции.
```

<a id="sym-103805"></a>

## FCameraAnimationHandle::FCameraAnimationHandle

Plugins/Cameras/EngineCameras/Source/EngineCameras/Public/Animations/CameraAnimationCameraModifier.h, строка 99 · function

```
FCameraAnimationHandle::FCameraAnimationHandle(uint16 InInstanceID,uint16 InInstanceSerial)
```

AST · строки 99–99

```
99 Инициализирует — : InstanceID(InInstanceID), InstanceSerial(InInstanceSerial)
99 Пустое тело функции.
```

<a id="sym-103806"></a>

## FCameraAnimationHandle::IsValid

Plugins/Cameras/EngineCameras/Source/EngineCameras/Public/Animations/CameraAnimationCameraModifier.h, строка 101 · function

```
bool FCameraAnimationHandle::IsValid() const
```

Результат определяет оператор != для левого операнда InstanceID и правого операнда MAX_uint16.

AST · строки 101–104

```
103 Возвращает InstanceID != MAX_uint16
```

<a id="sym-103807"></a>

## operator ==

Plugins/Cameras/EngineCameras/Source/EngineCameras/Public/Animations/CameraAnimationCameraModifier.h, строка 106 · function

```
bool operator ==(FCameraAnimationHandle A,FCameraAnimationHandle B)
```

AST · строки 106–109

```
108 Возвращает A.InstanceID == B.InstanceID && A.InstanceSerial == B.InstanceSerial
```

<a id="sym-103808"></a>

## operator !=

Plugins/Cameras/EngineCameras/Source/EngineCameras/Public/Animations/CameraAnimationCameraModifier.h, строка 110 · function

```
bool operator !=(FCameraAnimationHandle A,FCameraAnimationHandle B)
```

AST · строки 110–113

```
112 Возвращает !(A == B)
```

<a id="sym-103809"></a>

## operator <

Plugins/Cameras/EngineCameras/Source/EngineCameras/Public/Animations/CameraAnimationCameraModifier.h, строка 114 · function

```
bool operator <(FCameraAnimationHandle A,FCameraAnimationHandle B)
```

Результат определяет оператор < для левого операнда A.InstanceID и правого операнда B.InstanceID.

AST · строки 114–117

```
116 Возвращает A.InstanceID < B.InstanceID
```

<a id="sym-103810"></a>

## GetTypeHash

Plugins/Cameras/EngineCameras/Source/EngineCameras/Public/Animations/CameraAnimationCameraModifier.h, строка 118 · function

```
uint32 GetTypeHash(FCameraAnimationHandle In)
```

Возвращает результат HashCombine с аргументами In.InstanceID, In.InstanceSerial. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 118–121

```
120 Возвращает HashCombine(In.InstanceID, In.InstanceSerial)
```

<a id="sym-103811"></a>

## FActiveCameraAnimationInfo::FActiveCameraAnimationInfo

Plugins/Cameras/EngineCameras/Source/EngineCameras/Public/Animations/CameraAnimationCameraModifier.h, строка 138 · prototype

```
UE_API FActiveCameraAnimationInfo::FActiveCameraAnimationInfo()
```

[Разбор связанной реализации](symbols-0104.md#sym-103700)

<a id="sym-103812"></a>

## FActiveCameraAnimationInfo::IsValid

Plugins/Cameras/EngineCameras/Source/EngineCameras/Public/Animations/CameraAnimationCameraModifier.h, строка 141 · prototype

```
UE_API bool FActiveCameraAnimationInfo::IsValid() const
```

[Разбор связанной реализации](symbols-0104.md#sym-103701)

Комментарий исходника

```
Whether this is a valid, ongoing camera animation
```

<a id="sym-103813"></a>

## FActiveCameraAnimationInfo::HasValidPlayer

Plugins/Cameras/EngineCameras/Source/EngineCameras/Public/Animations/CameraAnimationCameraModifier.h, строка 144 · prototype

```
UE_API bool FActiveCameraAnimationInfo::HasValidPlayer() const
```

[Разбор связанной реализации](symbols-0104.md#sym-103702)

Комментарий исходника

```
Whether this camera animation's player is valid
```

<a id="sym-103814"></a>

## UCameraAnimationCameraModifier::UCameraAnimationCameraModifier

Plugins/Cameras/EngineCameras/Source/EngineCameras/Public/Animations/CameraAnimationCameraModifier.h, строка 192 · prototype

```
UE_API UCameraAnimationCameraModifier::UCameraAnimationCameraModifier(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0104.md#sym-103708)

<a id="sym-103815"></a>

## UCameraAnimationCameraModifier::PlayCameraAnimation

Plugins/Cameras/EngineCameras/Source/EngineCameras/Public/Animations/CameraAnimationCameraModifier.h, строка 200 · prototype

```
UE_API FCameraAnimationHandle UCameraAnimationCameraModifier::PlayCameraAnimation(UCameraAnimationSequence * Sequence,FCameraAnimationParams Params)
```

[Разбор связанной реализации](symbols-0104.md#sym-103709)

Комментарий исходника

```
Play a new camera animation sequence.
@param Sequence		The sequence to use for the new camera animation.
@param Params		The parameters for the new camera animation instance.
```

<a id="sym-103816"></a>

## UCameraAnimationCameraModifier::IsCameraAnimationActive

Plugins/Cameras/EngineCameras/Source/EngineCameras/Public/Animations/CameraAnimationCameraModifier.h, строка 208 · prototype

```
UE_API bool UCameraAnimationCameraModifier::IsCameraAnimationActive(const FCameraAnimationHandle & Handle) const
```

[Разбор связанной реализации](symbols-0104.md#sym-103710)

Комментарий исходника

```
Returns whether the given camera animation is playing.
@param Handle		A handle to a previously started camera animation.
@return				Whether the corresponding camera animation is playing or not.
```

<a id="sym-103817"></a>

## UCameraAnimationCameraModifier::StopCameraAnimation

Plugins/Cameras/EngineCameras/Source/EngineCameras/Public/Animations/CameraAnimationCameraModifier.h, строка 216 · prototype

```
UE_API void UCameraAnimationCameraModifier::StopCameraAnimation(const FCameraAnimationHandle & Handle,bool bImmediate=false)
```

[Разбор связанной реализации](symbols-0104.md#sym-103711)

Комментарий исходника

```
Stops the given camera animation instance.
@param Hanlde		A handle to a previously started camera animation.
@param bImmediate	True to stop it right now and ignore blend out, false to let it blend out as indicated.
```

<a id="sym-103818"></a>

## UCameraAnimationCameraModifier::StopAllCameraAnimationsOf

Plugins/Cameras/EngineCameras/Source/EngineCameras/Public/Animations/CameraAnimationCameraModifier.h, строка 224 · prototype

```
UE_API void UCameraAnimationCameraModifier::StopAllCameraAnimationsOf(UCameraAnimationSequence * Sequence,bool bImmediate=false)
```

[Разбор связанной реализации](symbols-0104.md#sym-103712)

Комментарий исходника

```
Stop playing all instances of the given camera animation sequence.
@param Sequence		The sequence of which to stop all instances.
@param bImmediate	True to stop it right now and ignore blend out, false to let it blend out as indicated.
```

<a id="sym-103819"></a>

## UCameraAnimationCameraModifier::StopAllCameraAnimations

Plugins/Cameras/EngineCameras/Source/EngineCameras/Public/Animations/CameraAnimationCameraModifier.h, строка 231 · prototype

```
UE_API void UCameraAnimationCameraModifier::StopAllCameraAnimations(bool bImmediate=false)
```

[Разбор связанной реализации](symbols-0104.md#sym-103713)

Комментарий исходника

```
Stop all camera animation instances.
@param bImmediate	True to stop it right now and ignore blend out, false to let it blend out as indicated.
```

<a id="sym-103820"></a>

## UCameraAnimationCameraModifier::ModifyCamera

Plugins/Cameras/EngineCameras/Source/EngineCameras/Public/Animations/CameraAnimationCameraModifier.h, строка 234 · prototype

```
UE_API bool UCameraAnimationCameraModifier::ModifyCamera(float DeltaTime,FMinimalViewInfo & InOutPOV)
```

[Разбор связанной реализации](symbols-0104.md#sym-103717)

Комментарий исходника

```
UCameraModifier interface
```

<a id="sym-103821"></a>

## UCameraAnimationCameraModifier::DisplayDebug

Plugins/Cameras/EngineCameras/Source/EngineCameras/Public/Animations/CameraAnimationCameraModifier.h, строка 235 · prototype

```
UE_API void UCameraAnimationCameraModifier::DisplayDebug(class UCanvas * Canvas,const FDebugDisplayInfo & DebugDisplay,float & YL,float & YPos)
```

[Разбор связанной реализации](symbols-0104.md#sym-103718)

<a id="sym-103822"></a>

## UCameraAnimationCameraModifier::GetCameraAnimationCameraModifier

Plugins/Cameras/EngineCameras/Source/EngineCameras/Public/Animations/CameraAnimationCameraModifier.h, строка 240 · prototype

```
UE_API UCameraAnimationCameraModifier * UCameraAnimationCameraModifier::GetCameraAnimationCameraModifier(const UObject * WorldContextObject,int32 PlayerIndex)
```

[Разбор связанной реализации](symbols-0104.md#sym-103714)

<a id="sym-103823"></a>

## UCameraAnimationCameraModifier::GetCameraAnimationCameraModifierFromID

Plugins/Cameras/EngineCameras/Source/EngineCameras/Public/Animations/CameraAnimationCameraModifier.h, строка 243 · prototype

```
UE_API UCameraAnimationCameraModifier * UCameraAnimationCameraModifier::GetCameraAnimationCameraModifierFromID(const UObject * WorldContextObject,int32 ControllerID)
```

[Разбор связанной реализации](symbols-0104.md#sym-103715)

<a id="sym-103824"></a>

## UCameraAnimationCameraModifier::GetCameraAnimationCameraModifierFromPlayerController

Plugins/Cameras/EngineCameras/Source/EngineCameras/Public/Animations/CameraAnimationCameraModifier.h, строка 246 · prototype

```
UE_API UCameraAnimationCameraModifier * UCameraAnimationCameraModifier::GetCameraAnimationCameraModifierFromPlayerController(const APlayerController * PlayerController)
```

[Разбор связанной реализации](symbols-0104.md#sym-103716)

<a id="sym-103825"></a>

## UCameraAnimationCameraModifier::EvaluateEasing

Plugins/Cameras/EngineCameras/Source/EngineCameras/Public/Animations/CameraAnimationCameraModifier.h, строка 250 · prototype

```
UE_API float UCameraAnimationCameraModifier::EvaluateEasing(ECameraAnimationEasingType EasingType,float Interp)
```

[Разбор связанной реализации](symbols-0104.md#sym-103707)

<a id="sym-103826"></a>

## UCameraAnimationCameraModifier::FindInactiveCameraAnimation

Plugins/Cameras/EngineCameras/Source/EngineCameras/Public/Animations/CameraAnimationCameraModifier.h, строка 252 · prototype

```
UE_API int32 UCameraAnimationCameraModifier::FindInactiveCameraAnimation()
```

[Разбор связанной реализации](symbols-0104.md#sym-103719)

<a id="sym-103827"></a>

## UCameraAnimationCameraModifier::GetActiveCameraAnimation

Plugins/Cameras/EngineCameras/Source/EngineCameras/Public/Animations/CameraAnimationCameraModifier.h, строка 253 · prototype

```
UE_API const FActiveCameraAnimationInfo * UCameraAnimationCameraModifier::GetActiveCameraAnimation(const FCameraAnimationHandle & Handle) const
```

[Разбор связанной реализации](symbols-0104.md#sym-103720)

<a id="sym-103828"></a>

## UCameraAnimationCameraModifier::GetActiveCameraAnimation

Plugins/Cameras/EngineCameras/Source/EngineCameras/Public/Animations/CameraAnimationCameraModifier.h, строка 254 · prototype

```
UE_API FActiveCameraAnimationInfo * UCameraAnimationCameraModifier::GetActiveCameraAnimation(const FCameraAnimationHandle & Handle)
```

[Разбор связанной реализации](symbols-0104.md#sym-103721)

<a id="sym-103829"></a>

## UCameraAnimationCameraModifier::DeactivateCameraAnimation

Plugins/Cameras/EngineCameras/Source/EngineCameras/Public/Animations/CameraAnimationCameraModifier.h, строка 255 · prototype

```
UE_API void UCameraAnimationCameraModifier::DeactivateCameraAnimation(int32 Index)
```

[Разбор связанной реализации](symbols-0104.md#sym-103722)

<a id="sym-103830"></a>

## UCameraAnimationCameraModifier::TickAllAnimations

Plugins/Cameras/EngineCameras/Source/EngineCameras/Public/Animations/CameraAnimationCameraModifier.h, строка 257 · prototype

```
UE_API void UCameraAnimationCameraModifier::TickAllAnimations(float DeltaTime,FMinimalViewInfo & InOutPOV)
```

[Разбор связанной реализации](symbols-0104.md#sym-103723)

<a id="sym-103831"></a>

## UCameraAnimationCameraModifier::TickAnimation

Plugins/Cameras/EngineCameras/Source/EngineCameras/Public/Animations/CameraAnimationCameraModifier.h, строка 258 · prototype

```
UE_API void UCameraAnimationCameraModifier::TickAnimation(FActiveCameraAnimationInfo & CameraAnimation,float DeltaTime,FMinimalViewInfo & InOutPOV)
```

[Разбор связанной реализации](symbols-0104.md#sym-103724)

<a id="sym-103832"></a>

## UEngineCameraAnimationFunctionLibrary::Conv_CameraAnimationCameraModifier

Plugins/Cameras/EngineCameras/Source/EngineCameras/Public/Animations/CameraAnimationCameraModifier.h, строка 283 · prototype

```
UE_API UCameraAnimationCameraModifier * UEngineCameraAnimationFunctionLibrary::Conv_CameraAnimationCameraModifier(APlayerCameraManager * PlayerCameraManager)
```

[Разбор связанной реализации](symbols-0104.md#sym-103725)

<a id="sym-103833"></a>

## UEngineCameraAnimationFunctionLibrary::Conv_CameraShakePlaySpace

Plugins/Cameras/EngineCameras/Source/EngineCameras/Public/Animations/CameraAnimationCameraModifier.h, строка 286 · prototype

```
UE_API ECameraShakePlaySpace UEngineCameraAnimationFunctionLibrary::Conv_CameraShakePlaySpace(ECameraAnimationPlaySpace CameraAnimationPlaySpace)
```

[Разбор связанной реализации](symbols-0104.md#sym-103726)

<a id="sym-103834"></a>

## UEngineCameraAnimationFunctionLibrary::Conv_CameraAnimationPlaySpace

Plugins/Cameras/EngineCameras/Source/EngineCameras/Public/Animations/CameraAnimationCameraModifier.h, строка 289 · prototype

```
UE_API ECameraAnimationPlaySpace UEngineCameraAnimationFunctionLibrary::Conv_CameraAnimationPlaySpace(ECameraShakePlaySpace CameraShakePlaySpace)
```

[Разбор связанной реализации](symbols-0104.md#sym-103727)

<a id="sym-103835"></a>

## UEngineCamerasSubsystem::GetEngineCamerasSubsystem

Plugins/Cameras/EngineCameras/Source/EngineCameras/Public/EngineCamerasSubsystem.h, строка 25 · prototype

```
UE_API UEngineCamerasSubsystem * UEngineCamerasSubsystem::GetEngineCamerasSubsystem(const UWorld * InWorld)
```

[Разбор связанной реализации](symbols-0104.md#sym-103732)

Комментарий исходника

```
Get the camera animation sequence subsystem for the given world
```

<a id="sym-103836"></a>

## UEngineCamerasSubsystem::PlayCameraAnimation

Plugins/Cameras/EngineCameras/Source/EngineCameras/Public/EngineCamerasSubsystem.h, строка 36 · prototype

```
UE_API FCameraAnimationHandle UEngineCamerasSubsystem::PlayCameraAnimation(APlayerController * PlayerController,UCameraAnimationSequence * Sequence,FCameraAnimationParams Params)
```

[Разбор связанной реализации](symbols-0104.md#sym-103733)

Комментарий исходника

```
Play a new camera animation sequence.
@param PlayerController The player controller on which to play the animation.
@param Sequence		The sequence to use for the new camera animation.
@param Params		The parameters for the new camera animation instance.
```

<a id="sym-103837"></a>

## UEngineCamerasSubsystem::IsCameraAnimationActive

Plugins/Cameras/EngineCameras/Source/EngineCameras/Public/EngineCamerasSubsystem.h, строка 45 · prototype

```
UE_API bool UEngineCamerasSubsystem::IsCameraAnimationActive(APlayerController * PlayerController,const FCameraAnimationHandle & Handle) const
```

[Разбор связанной реализации](symbols-0104.md#sym-103734)

Комментарий исходника

```
Returns whether the given camera animation is playing.
@param PlayerController The player controller on which to play the animation.
@param Handle		A handle to a previously started camera animation.
@return				Whether the corresponding camera animation is playing or not.
```

<a id="sym-103838"></a>

## UEngineCamerasSubsystem::StopCameraAnimation

Plugins/Cameras/EngineCameras/Source/EngineCameras/Public/EngineCamerasSubsystem.h, строка 54 · prototype

```
UE_API void UEngineCamerasSubsystem::StopCameraAnimation(APlayerController * PlayerController,const FCameraAnimationHandle & Handle,bool bImmediate=false)
```

[Разбор связанной реализации](symbols-0104.md#sym-103735)

Комментарий исходника

```
Stops the given camera animation instance.
@param PlayerController The player controller on which to play the animation.
@param Hanlde		A handle to a previously started camera animation.
@param bImmediate	True to stop it right now and ignore blend out, false to let it blend out as indicated.
```

<a id="sym-103839"></a>

## UEngineCamerasSubsystem::StopAllCameraAnimationsOf

Plugins/Cameras/EngineCameras/Source/EngineCameras/Public/EngineCamerasSubsystem.h, строка 63 · prototype

```
UE_API void UEngineCamerasSubsystem::StopAllCameraAnimationsOf(APlayerController * PlayerController,UCameraAnimationSequence * Sequence,bool bImmediate=false)
```

[Разбор связанной реализации](symbols-0104.md#sym-103736)

Комментарий исходника

```
Stop playing all instances of the given camera animation sequence.
@param PlayerController The player controller on which to play the animation.
@param Sequence		The sequence of which to stop all instances.
@param bImmediate	True to stop it right now and ignore blend out, false to let it blend out as indicated.
```

<a id="sym-103840"></a>

## UEngineCamerasSubsystem::StopAllCameraAnimations

Plugins/Cameras/EngineCameras/Source/EngineCameras/Public/EngineCamerasSubsystem.h, строка 71 · prototype

```
UE_API void UEngineCamerasSubsystem::StopAllCameraAnimations(APlayerController * PlayerController,bool bImmediate=false)
```

[Разбор связанной реализации](symbols-0104.md#sym-103737)

Комментарий исходника

```
Stop all camera animation instances.
@param PlayerController The player controller on which to play the animation.
@param bImmediate	True to stop it right now and ignore blend out, false to let it blend out as indicated.
```

<a id="sym-103841"></a>

## UCompositeCameraShakePattern::UCompositeCameraShakePattern

Plugins/Cameras/EngineCameras/Source/EngineCameras/Public/Shakes/CompositeCameraShakePattern.h, строка 20 · function

```
UCompositeCameraShakePattern::UCompositeCameraShakePattern(const FObjectInitializer & ObjInit)
```

AST · строки 20–20

```
20 Инициализирует — : Super(ObjInit)
20 Пустое тело функции.
```

<a id="sym-103842"></a>

## UCompositeCameraShakePattern::AddChildPattern

Plugins/Cameras/EngineCameras/Source/EngineCameras/Public/Shakes/CompositeCameraShakePattern.h, строка 23 · function

```
PatternClass * UCompositeCameraShakePattern::AddChildPattern()
```

AST · строки 23–28

```
25 Объявляет — PatternClass* NewChildPattern = NewObject<PatternClass>();
26 Вызывает ChildPatterns.Add(NewChildPattern)
27 Возвращает NewChildPattern
```

<a id="sym-103843"></a>

## UCompositeCameraShakePattern::GetShakePatternInfoImpl

Plugins/Cameras/EngineCameras/Source/EngineCameras/Public/Shakes/CompositeCameraShakePattern.h, строка 39 · prototype

```
UE_API void UCompositeCameraShakePattern::GetShakePatternInfoImpl(FCameraShakeInfo & OutInfo) const
```

[Разбор связанной реализации](symbols-0104.md#sym-103738)

Комментарий исходника

```
UCameraShakePattern interface
```

<a id="sym-103844"></a>

## UCompositeCameraShakePattern::StartShakePatternImpl

Plugins/Cameras/EngineCameras/Source/EngineCameras/Public/Shakes/CompositeCameraShakePattern.h, строка 40 · prototype

```
UE_API void UCompositeCameraShakePattern::StartShakePatternImpl(const FCameraShakePatternStartParams & Params)
```

[Разбор связанной реализации](symbols-0104.md#sym-103739)

<a id="sym-103845"></a>

## UCompositeCameraShakePattern::UpdateShakePatternImpl

Plugins/Cameras/EngineCameras/Source/EngineCameras/Public/Shakes/CompositeCameraShakePattern.h, строка 41 · prototype

```
UE_API void UCompositeCameraShakePattern::UpdateShakePatternImpl(const FCameraShakePatternUpdateParams & Params,FCameraShakePatternUpdateResult & OutResult)
```

[Разбор связанной реализации](symbols-0104.md#sym-103740)

<a id="sym-103846"></a>

## UCompositeCameraShakePattern::ScrubShakePatternImpl

Plugins/Cameras/EngineCameras/Source/EngineCameras/Public/Shakes/CompositeCameraShakePattern.h, строка 42 · prototype

```
UE_API void UCompositeCameraShakePattern::ScrubShakePatternImpl(const FCameraShakePatternScrubParams & Params,FCameraShakePatternUpdateResult & OutResult)
```

[Разбор связанной реализации](symbols-0104.md#sym-103741)

<a id="sym-103847"></a>

## UCompositeCameraShakePattern::IsFinishedImpl

Plugins/Cameras/EngineCameras/Source/EngineCameras/Public/Shakes/CompositeCameraShakePattern.h, строка 43 · prototype

```
UE_API bool UCompositeCameraShakePattern::IsFinishedImpl() const
```

[Разбор связанной реализации](symbols-0104.md#sym-103742)

<a id="sym-103848"></a>

## UCompositeCameraShakePattern::StopShakePatternImpl

Plugins/Cameras/EngineCameras/Source/EngineCameras/Public/Shakes/CompositeCameraShakePattern.h, строка 44 · prototype

```
UE_API void UCompositeCameraShakePattern::StopShakePatternImpl(const FCameraShakePatternStopParams & Params)
```

[Разбор связанной реализации](symbols-0104.md#sym-103743)

<a id="sym-103849"></a>

## UCompositeCameraShakePattern::TeardownShakePatternImpl

Plugins/Cameras/EngineCameras/Source/EngineCameras/Public/Shakes/CompositeCameraShakePattern.h, строка 45 · prototype

```
UE_API void UCompositeCameraShakePattern::TeardownShakePatternImpl()
```

[Разбор связанной реализации](symbols-0104.md#sym-103744)

<a id="sym-103850"></a>

## UDefaultCameraShakeBase::UDefaultCameraShakeBase

Plugins/Cameras/EngineCameras/Source/EngineCameras/Public/Shakes/DefaultCameraShakeBase.h, строка 20 · prototype

```
UE_API UDefaultCameraShakeBase::UDefaultCameraShakeBase(const FObjectInitializer & ObjInit)
```

[Разбор связанной реализации](symbols-0104.md#sym-103745)

<a id="sym-103851"></a>

## FFOscillator::GENERATED_USTRUCT_BODY

Plugins/Cameras/EngineCameras/Source/EngineCameras/Public/Shakes/LegacyCameraShake.h, строка 45 · prototype

```
FFOscillator::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-103852"></a>

## FFOscillator::FFOscillator

Plugins/Cameras/EngineCameras/Source/EngineCameras/Public/Shakes/LegacyCameraShake.h, строка 63 · function

```
FFOscillator::FFOscillator()
```

AST · строки 63–68

```
64 Инициализирует — : Amplitude(0) , Frequency(0) , InitialOffset(0) , Waveform(EOscillatorWaveform::SineWave)
68 Пустое тело функции.
```

<a id="sym-103853"></a>

## FFOscillator::UpdateOffset

Plugins/Cameras/EngineCameras/Source/EngineCameras/Public/Shakes/LegacyCameraShake.h, строка 71 · prototype

```
UE_API float FFOscillator::UpdateOffset(FFOscillator const & Osc,float & CurrentOffset,float DeltaTime)
```

[Разбор связанной реализации](symbols-0104.md#sym-103747)

Комментарий исходника

```
Advances the oscillation time and returns the current value.
```

<a id="sym-103854"></a>

## FFOscillator::UpdateOffset

Plugins/Cameras/EngineCameras/Source/EngineCameras/Public/Shakes/LegacyCameraShake.h, строка 74 · prototype

```
UE_API float FFOscillator::UpdateOffset(FFOscillator const & Osc,double & CurrentOffset,float DeltaTime)
```

[Разбор связанной реализации](symbols-0104.md#sym-103748)

Комментарий исходника

```
Advances the oscillation time and returns the current value.
```

<a id="sym-103855"></a>

## FFOscillator::GetInitialOffset

Plugins/Cameras/EngineCameras/Source/EngineCameras/Public/Shakes/LegacyCameraShake.h, строка 77 · prototype

```
UE_API float FFOscillator::GetInitialOffset(FFOscillator const & Osc)
```

[Разбор связанной реализации](symbols-0104.md#sym-103749)

Комментарий исходника

```
Returns the initial value of the oscillator.
```

<a id="sym-103856"></a>

## FFOscillator::GetOffsetAtTime

Plugins/Cameras/EngineCameras/Source/EngineCameras/Public/Shakes/LegacyCameraShake.h, строка 80 · prototype

```
UE_API float FFOscillator::GetOffsetAtTime(FFOscillator const & Osc,float InitialOffset,float Time)
```

[Разбор связанной реализации](symbols-0104.md#sym-103750)

Комментарий исходника

```
Returns the offset at the given time
```

<a id="sym-103857"></a>

## ULegacyCameraShake::ReceivePlayShake

Plugins/Cameras/EngineCameras/Source/EngineCameras/Public/Shakes/LegacyCameraShake.h, строка 203 · prototype

```
UE_API void ULegacyCameraShake::ReceivePlayShake(float Scale)
```

Явное объявление · строки 203–203

```
203 Объявляет событие ULegacyCameraShake::ReceivePlayShake для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-103858"></a>

## ULegacyCameraShake::BlueprintUpdateCameraShake

Plugins/Cameras/EngineCameras/Source/EngineCameras/Public/Shakes/LegacyCameraShake.h, строка 207 · prototype

```
UE_API void ULegacyCameraShake::BlueprintUpdateCameraShake(float DeltaTime,float Alpha,const FMinimalViewInfo & POV,FMinimalViewInfo & ModifiedPOV)
```

Явное объявление · строки 207–207

```
207 Объявляет событие ULegacyCameraShake::BlueprintUpdateCameraShake для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-103859"></a>

## ULegacyCameraShake::ReceiveIsFinished

Plugins/Cameras/EngineCameras/Source/EngineCameras/Public/Shakes/LegacyCameraShake.h, строка 211 · prototype

```
UE_API bool ULegacyCameraShake::ReceiveIsFinished() const
```

Явное объявление · строки 211–211

```
211 Событие ULegacyCameraShake::ReceiveIsFinished допускает переопределение в Blueprint. Нативная точка реализации — ReceiveIsFinished_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0104.md#sym-103758)

<a id="sym-103860"></a>

## ULegacyCameraShake::ReceiveStopShake

Plugins/Cameras/EngineCameras/Source/EngineCameras/Public/Shakes/LegacyCameraShake.h, строка 218 · prototype

```
UE_API void ULegacyCameraShake::ReceiveStopShake(bool bImmediately)
```

Явное объявление · строки 218–218

```
218 Объявляет событие ULegacyCameraShake::ReceiveStopShake для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-103861"></a>

## ULegacyCameraShake::StartLegacyCameraShake

Plugins/Cameras/EngineCameras/Source/EngineCameras/Public/Shakes/LegacyCameraShake.h, строка 227 · prototype

```
UE_API ULegacyCameraShake * ULegacyCameraShake::StartLegacyCameraShake(APlayerCameraManager * PlayerCameraManager,TSubclassOf<ULegacyCameraShake> ShakeClass,float Scale=1.f,ECameraShakePlaySpace PlaySpace=ECameraShakePlaySpace::CameraLocal,FRotator UserPlaySpaceRot=FRotator::ZeroRotator)
```

[Разбор связанной реализации](symbols-0104.md#sym-103760)

Комментарий исходника

```
Backwards compatible method used by core BP redirectors. This is needed because the return value is specifically a legacy camera shake,
which some BP logic often uses directly to set oscillator/anim properties.
```

<a id="sym-103862"></a>

## ULegacyCameraShake::StartLegacyCameraShakeFromSource

Plugins/Cameras/EngineCameras/Source/EngineCameras/Public/Shakes/LegacyCameraShake.h, строка 234 · prototype

```
UE_API ULegacyCameraShake * ULegacyCameraShake::StartLegacyCameraShakeFromSource(APlayerCameraManager * PlayerCameraManager,TSubclassOf<ULegacyCameraShake> ShakeClass,UCameraShakeSourceComponent * SourceComponent,float Scale=1.f,ECameraShakePlaySpace PlaySpace=ECameraShakePlaySpace::CameraLocal,FRotator UserPlaySpaceRot=FRotator::ZeroRotator)
```

[Разбор связанной реализации](symbols-0104.md#sym-103761)

Комментарий исходника

```
Backwards compatible method used by core BP redirectors. This is needed because the return value is specifically a legacy camera shake,
which some BP logic often uses directly to set oscillator/anim properties.
```

<a id="sym-103863"></a>

## ULegacyCameraShake::IsLooping

Plugins/Cameras/EngineCameras/Source/EngineCameras/Public/Shakes/LegacyCameraShake.h, строка 239 · prototype

```
UE_API bool ULegacyCameraShake::IsLooping() const
```

[Разбор связанной реализации](symbols-0104.md#sym-103759)

Комментарий исходника

```
Returns true if this camera shake will loop forever
```

<a id="sym-103864"></a>

## ULegacyCameraShake::DoStartShake

Plugins/Cameras/EngineCameras/Source/EngineCameras/Public/Shakes/LegacyCameraShake.h, строка 243 · prototype

```
UE_API void ULegacyCameraShake::DoStartShake(const FCameraShakePatternStartParams & Params)
```

[Разбор связанной реализации](symbols-0104.md#sym-103753)

<a id="sym-103865"></a>

## ULegacyCameraShake::DoUpdateShake

Plugins/Cameras/EngineCameras/Source/EngineCameras/Public/Shakes/LegacyCameraShake.h, строка 244 · prototype

```
UE_API void ULegacyCameraShake::DoUpdateShake(const FCameraShakePatternUpdateParams & Params,FCameraShakePatternUpdateResult & OutResult)
```

[Разбор связанной реализации](symbols-0104.md#sym-103754)

<a id="sym-103866"></a>

## ULegacyCameraShake::DoScrubShake

Plugins/Cameras/EngineCameras/Source/EngineCameras/Public/Shakes/LegacyCameraShake.h, строка 245 · prototype

```
UE_API void ULegacyCameraShake::DoScrubShake(const FCameraShakePatternScrubParams & Params,FCameraShakePatternUpdateResult & OutResult)
```

[Разбор связанной реализации](symbols-0104.md#sym-103755)

<a id="sym-103867"></a>

## ULegacyCameraShake::DoStopShake

Plugins/Cameras/EngineCameras/Source/EngineCameras/Public/Shakes/LegacyCameraShake.h, строка 246 · prototype

```
UE_API void ULegacyCameraShake::DoStopShake(bool bImmediately)
```

[Разбор связанной реализации](symbols-0104.md#sym-103752)

<a id="sym-103868"></a>

## ULegacyCameraShake::DoGetIsFinished

Plugins/Cameras/EngineCameras/Source/EngineCameras/Public/Shakes/LegacyCameraShake.h, строка 247 · prototype

```
UE_API bool ULegacyCameraShake::DoGetIsFinished() const
```

[Разбор связанной реализации](symbols-0104.md#sym-103756)

<a id="sym-103869"></a>

## ULegacyCameraShake::DoTeardownShake

Plugins/Cameras/EngineCameras/Source/EngineCameras/Public/Shakes/LegacyCameraShake.h, строка 248 · prototype

```
UE_API void ULegacyCameraShake::DoTeardownShake()
```

[Разбор связанной реализации](symbols-0104.md#sym-103757)

<a id="sym-103870"></a>

## ULegacyCameraShakePattern::GetShakePatternInfoImpl

Plugins/Cameras/EngineCameras/Source/EngineCameras/Public/Shakes/LegacyCameraShake.h, строка 302 · prototype

```
UE_API void ULegacyCameraShakePattern::GetShakePatternInfoImpl(FCameraShakeInfo & OutInfo) const
```

[Разбор связанной реализации](symbols-0104.md#sym-103762)

Комментарий исходника

```
UCameraShakePattern interface
```

<a id="sym-103871"></a>

## ULegacyCameraShakePattern::StartShakePatternImpl

Plugins/Cameras/EngineCameras/Source/EngineCameras/Public/Shakes/LegacyCameraShake.h, строка 303 · prototype

```
UE_API void ULegacyCameraShakePattern::StartShakePatternImpl(const FCameraShakePatternStartParams & Params)
```

[Разбор связанной реализации](symbols-0104.md#sym-103764)

<a id="sym-103872"></a>

## ULegacyCameraShakePattern::UpdateShakePatternImpl

Plugins/Cameras/EngineCameras/Source/EngineCameras/Public/Shakes/LegacyCameraShake.h, строка 304 · prototype

```
UE_API void ULegacyCameraShakePattern::UpdateShakePatternImpl(const FCameraShakePatternUpdateParams & Params,FCameraShakePatternUpdateResult & OutResult)
```

[Разбор связанной реализации](symbols-0104.md#sym-103765)

<a id="sym-103873"></a>

## ULegacyCameraShakePattern::ScrubShakePatternImpl

Plugins/Cameras/EngineCameras/Source/EngineCameras/Public/Shakes/LegacyCameraShake.h, строка 305 · prototype

```
UE_API void ULegacyCameraShakePattern::ScrubShakePatternImpl(const FCameraShakePatternScrubParams & Params,FCameraShakePatternUpdateResult & OutResult)
```

[Разбор связанной реализации](symbols-0104.md#sym-103766)

<a id="sym-103874"></a>

## ULegacyCameraShakePattern::IsFinishedImpl

Plugins/Cameras/EngineCameras/Source/EngineCameras/Public/Shakes/LegacyCameraShake.h, строка 306 · prototype

```
UE_API bool ULegacyCameraShakePattern::IsFinishedImpl() const
```

[Разбор связанной реализации](symbols-0104.md#sym-103767)

<a id="sym-103875"></a>

## ULegacyCameraShakePattern::StopShakePatternImpl

Plugins/Cameras/EngineCameras/Source/EngineCameras/Public/Shakes/LegacyCameraShake.h, строка 307 · prototype

```
UE_API void ULegacyCameraShakePattern::StopShakePatternImpl(const FCameraShakePatternStopParams & Params)
```

[Разбор связанной реализации](symbols-0104.md#sym-103763)

<a id="sym-103876"></a>

## ULegacyCameraShakePattern::TeardownShakePatternImpl

Plugins/Cameras/EngineCameras/Source/EngineCameras/Public/Shakes/LegacyCameraShake.h, строка 308 · prototype

```
UE_API void ULegacyCameraShakePattern::TeardownShakePatternImpl()
```

[Разбор связанной реализации](symbols-0104.md#sym-103768)

<a id="sym-103877"></a>

## ULegacyCameraShakeFunctionLibrary::Conv_LegacyCameraShake

Plugins/Cameras/EngineCameras/Source/EngineCameras/Public/Shakes/LegacyCameraShake.h, строка 322 · function

```
ULegacyCameraShake * ULegacyCameraShakeFunctionLibrary::Conv_LegacyCameraShake(UCameraShakeBase * CameraShake)
```

AST · строки 322–325

```
324 Возвращает CastChecked<ULegacyCameraShake>(CameraShake, ECastCheckedType::NullAllowed)
```

<a id="sym-103878"></a>

## FPerlinNoiseShaker::FPerlinNoiseShaker

Plugins/Cameras/EngineCameras/Source/EngineCameras/Public/Shakes/PerlinNoiseCameraShakePattern.h, строка 25 · function

```
FPerlinNoiseShaker::FPerlinNoiseShaker()
```

AST · строки 25–28

```
26 Инициализирует — : Amplitude(1.f) , Frequency(1.f)
28 Пустое тело функции.
```

<a id="sym-103879"></a>

## FPerlinNoiseShaker::Update

Plugins/Cameras/EngineCameras/Source/EngineCameras/Public/Shakes/PerlinNoiseCameraShakePattern.h, строка 31 · prototype

```
UE_API float FPerlinNoiseShaker::Update(float DeltaTime,float AmplitudeMultiplier,float FrequencyMultiplier,float & InOutCurrentOffset) const
```

[Разбор связанной реализации](symbols-0104.md#sym-103769)

Комментарий исходника

```
Advances the shake time and returns the current value
```

<a id="sym-103880"></a>

## UPerlinNoiseCameraShakePattern::UPerlinNoiseCameraShakePattern

Plugins/Cameras/EngineCameras/Source/EngineCameras/Public/Shakes/PerlinNoiseCameraShakePattern.h, строка 44 · prototype

```
UE_API UPerlinNoiseCameraShakePattern::UPerlinNoiseCameraShakePattern(const FObjectInitializer & ObjInit)
```

[Разбор связанной реализации](symbols-0104.md#sym-103770)

<a id="sym-103881"></a>

## UPerlinNoiseCameraShakePattern::StartShakePatternImpl

Plugins/Cameras/EngineCameras/Source/EngineCameras/Public/Shakes/PerlinNoiseCameraShakePattern.h, строка 95 · prototype

```
UE_API void UPerlinNoiseCameraShakePattern::StartShakePatternImpl(const FCameraShakePatternStartParams & Params)
```

[Разбор связанной реализации](symbols-0104.md#sym-103771)

Комментарий исходника

```
UCameraShakePattern interface
```

<a id="sym-103882"></a>

## UPerlinNoiseCameraShakePattern::UpdateShakePatternImpl

Plugins/Cameras/EngineCameras/Source/EngineCameras/Public/Shakes/PerlinNoiseCameraShakePattern.h, строка 96 · prototype

```
UE_API void UPerlinNoiseCameraShakePattern::UpdateShakePatternImpl(const FCameraShakePatternUpdateParams & Params,FCameraShakePatternUpdateResult & OutResult)
```

[Разбор связанной реализации](symbols-0104.md#sym-103772)

<a id="sym-103883"></a>

## UPerlinNoiseCameraShakePattern::ScrubShakePatternImpl

Plugins/Cameras/EngineCameras/Source/EngineCameras/Public/Shakes/PerlinNoiseCameraShakePattern.h, строка 97 · prototype

```
UE_API void UPerlinNoiseCameraShakePattern::ScrubShakePatternImpl(const FCameraShakePatternScrubParams & Params,FCameraShakePatternUpdateResult & OutResult)
```

[Разбор связанной реализации](symbols-0104.md#sym-103773)

<a id="sym-103884"></a>

## UPerlinNoiseCameraShakePattern::UpdatePerlinNoise

Plugins/Cameras/EngineCameras/Source/EngineCameras/Public/Shakes/PerlinNoiseCameraShakePattern.h, строка 99 · prototype

```
void UPerlinNoiseCameraShakePattern::UpdatePerlinNoise(float DeltaTime,FCameraShakePatternUpdateResult & OutResult)
```

[Разбор связанной реализации](symbols-0104.md#sym-103774)

<a id="sym-103885"></a>

## USimpleCameraShakePattern::USimpleCameraShakePattern

Plugins/Cameras/EngineCameras/Source/EngineCameras/Public/Shakes/SimpleCameraShakePattern.h, строка 20 · function

```
USimpleCameraShakePattern::USimpleCameraShakePattern(const FObjectInitializer & ObjInit)
```

AST · строки 20–20

```
20 Инициализирует — : Super(ObjInit)
20 Пустое тело функции.
```

<a id="sym-103886"></a>

## USimpleCameraShakePattern::GetShakePatternInfoImpl

Plugins/Cameras/EngineCameras/Source/EngineCameras/Public/Shakes/SimpleCameraShakePattern.h, строка 39 · prototype

```
UE_API void USimpleCameraShakePattern::GetShakePatternInfoImpl(FCameraShakeInfo & OutInfo) const
```

[Разбор связанной реализации](symbols-0104.md#sym-103775)

Комментарий исходника

```
UCameraShakePattern interface
```

<a id="sym-103887"></a>

## USimpleCameraShakePattern::StartShakePatternImpl

Plugins/Cameras/EngineCameras/Source/EngineCameras/Public/Shakes/SimpleCameraShakePattern.h, строка 40 · prototype

```
UE_API void USimpleCameraShakePattern::StartShakePatternImpl(const FCameraShakePatternStartParams & Params)
```

[Разбор связанной реализации](symbols-0104.md#sym-103776)

<a id="sym-103888"></a>

## USimpleCameraShakePattern::IsFinishedImpl

Plugins/Cameras/EngineCameras/Source/EngineCameras/Public/Shakes/SimpleCameraShakePattern.h, строка 41 · prototype

```
UE_API bool USimpleCameraShakePattern::IsFinishedImpl() const
```

[Разбор связанной реализации](symbols-0104.md#sym-103777)

<a id="sym-103889"></a>

## USimpleCameraShakePattern::StopShakePatternImpl

Plugins/Cameras/EngineCameras/Source/EngineCameras/Public/Shakes/SimpleCameraShakePattern.h, строка 42 · prototype

```
UE_API void USimpleCameraShakePattern::StopShakePatternImpl(const FCameraShakePatternStopParams & Params)
```

[Разбор связанной реализации](symbols-0104.md#sym-103778)

<a id="sym-103890"></a>

## USimpleCameraShakePattern::TeardownShakePatternImpl

Plugins/Cameras/EngineCameras/Source/EngineCameras/Public/Shakes/SimpleCameraShakePattern.h, строка 43 · prototype

```
UE_API void USimpleCameraShakePattern::TeardownShakePatternImpl()
```

[Разбор связанной реализации](symbols-0104.md#sym-103779)

<a id="sym-103891"></a>

## FWaveOscillator::FWaveOscillator

Plugins/Cameras/EngineCameras/Source/EngineCameras/Public/Shakes/WaveOscillatorCameraShakePattern.h, строка 39 · function

```
FWaveOscillator::FWaveOscillator()
```

AST · строки 39–43

```
40 Инициализирует — : Amplitude(1.f) , Frequency(1.f) , InitialOffsetType(EInitialWaveOscillatorOffsetType::Random)
43 Пустое тело функции.
```

<a id="sym-103892"></a>

## FWaveOscillator::Initialize

Plugins/Cameras/EngineCameras/Source/EngineCameras/Public/Shakes/WaveOscillatorCameraShakePattern.h, строка 46 · prototype

```
UE_API float FWaveOscillator::Initialize(float & OutInitialOffset) const
```

[Разбор связанной реализации](symbols-0104.md#sym-103780)

Комментарий исходника

```
Sets the initial offset and returns the initial value of the oscillator
```

<a id="sym-103893"></a>

## FWaveOscillator::Update

Plugins/Cameras/EngineCameras/Source/EngineCameras/Public/Shakes/WaveOscillatorCameraShakePattern.h, строка 49 · prototype

```
UE_API float FWaveOscillator::Update(float DeltaTime,float AmplitudeMultiplier,float FrequencyMultiplier,float & InOutCurrentOffset) const
```

[Разбор связанной реализации](symbols-0104.md#sym-103781)

Комментарий исходника

```
Advances the oscillation time and returns the current value
```

<a id="sym-103894"></a>

## UWaveOscillatorCameraShakePattern::UWaveOscillatorCameraShakePattern

Plugins/Cameras/EngineCameras/Source/EngineCameras/Public/Shakes/WaveOscillatorCameraShakePattern.h, строка 62 · prototype

```
UE_API UWaveOscillatorCameraShakePattern::UWaveOscillatorCameraShakePattern(const FObjectInitializer & ObjInit)
```

[Разбор связанной реализации](symbols-0104.md#sym-103782)

<a id="sym-103895"></a>

## UWaveOscillatorCameraShakePattern::StartShakePatternImpl

Plugins/Cameras/EngineCameras/Source/EngineCameras/Public/Shakes/WaveOscillatorCameraShakePattern.h, строка 113 · prototype

```
UE_API void UWaveOscillatorCameraShakePattern::StartShakePatternImpl(const FCameraShakePatternStartParams & Params)
```

[Разбор связанной реализации](symbols-0104.md#sym-103783)

Комментарий исходника

```
UCameraShakePattern interface
```

<a id="sym-103896"></a>

## UWaveOscillatorCameraShakePattern::UpdateShakePatternImpl

Plugins/Cameras/EngineCameras/Source/EngineCameras/Public/Shakes/WaveOscillatorCameraShakePattern.h, строка 114 · prototype

```
UE_API void UWaveOscillatorCameraShakePattern::UpdateShakePatternImpl(const FCameraShakePatternUpdateParams & Params,FCameraShakePatternUpdateResult & OutResult)
```

[Разбор связанной реализации](symbols-0104.md#sym-103784)

<a id="sym-103897"></a>

## UWaveOscillatorCameraShakePattern::ScrubShakePatternImpl

Plugins/Cameras/EngineCameras/Source/EngineCameras/Public/Shakes/WaveOscillatorCameraShakePattern.h, строка 115 · prototype

```
UE_API void UWaveOscillatorCameraShakePattern::ScrubShakePatternImpl(const FCameraShakePatternScrubParams & Params,FCameraShakePatternUpdateResult & OutResult)
```

[Разбор связанной реализации](symbols-0104.md#sym-103785)

<a id="sym-103898"></a>

## UWaveOscillatorCameraShakePattern::UpdateOscillators

Plugins/Cameras/EngineCameras/Source/EngineCameras/Public/Shakes/WaveOscillatorCameraShakePattern.h, строка 117 · prototype

```
void UWaveOscillatorCameraShakePattern::UpdateOscillators(float DeltaTime,FCameraShakePatternUpdateResult & OutResult)
```

[Разбор связанной реализации](symbols-0104.md#sym-103786)

<a id="sym-103899"></a>

## UE::Cameras::FAimAtActorCameraActionEvaluator::UpdateTargetLocation

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Actions/AimAtActorCameraAction.cpp, строка 20 · prototype

```
FVector3d UE::Cameras::FAimAtActorCameraActionEvaluator::UpdateTargetLocation(const FCameraActionEvaluationParams & Params,const FCameraActionEvaluationResult & Result)
```

Комментарий исходника

```
FBaseAimAtCameraActionEvaluator
```

<a id="sym-103900"></a>

## UE::Cameras::UE_DEFINE_CAMERA_ACTION_EVALUATOR

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Actions/AimAtActorCameraAction.cpp, строка 29 · function

```
UE::Cameras::UE_DEFINE_CAMERA_ACTION_EVALUATOR(FAimAtActorCameraActionEvaluator)
```

Границы Ctags · строки 29–67

```
33 Объявляет — const UAimAtActorCameraAction* ActionData = GetCameraActionAs<UAimAtActorCameraAction>();
35 Объявляет — const bool bIsSameActor = (ActionData->TargetActor == CachedActor);
36 Если (!bIsSameActor)
38   Записывает в CachedActor значение ActionData->TargetActor.Get()
40   Записывает в CachedSkeletalMeshComponent значение nullptr
41   Если (ActionData->TargetActor && (!ActionData->TargetSocketName.IsNone() || !ActionData->TargetBoneName.IsNone()))
43     Записывает в CachedSkeletalMeshComponent значение ActionData->TargetActor->FindComponentByClass<USkeletalMeshComponent>()
46   Записывает в CachedBoneName значение NAME_None
47   Если (CachedSkeletalMeshComponent)
49     Записывает в CachedBoneName значение ActionData->TargetBoneName
50     Если (!ActionData->TargetSocketName.IsNone())
52       Записывает в CachedBoneName значение CachedSkeletalMeshComponent->GetSocketBoneName(ActionData->TargetSocketName)
57 Если (CachedSkeletalMeshComponent && !CachedBoneName.IsNone())
59   Возвращает CachedSkeletalMeshComponent->GetBoneTransform(CachedBoneName).GetLocation()
61 Иначе
61   Если (CachedActor)
63     Возвращает CachedActor->GetTransform().GetLocation()
66 Возвращает FVector3d::ZeroVector
```

<a id="sym-103901"></a>

## UAimAtActorCameraAction::OnBuildEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Actions/AimAtActorCameraAction.cpp, строка 71 · function

```
FCameraActionEvaluatorPtr UAimAtActorCameraAction::OnBuildEvaluator(FCameraActionEvaluatorBuilder & Builder) const
```

AST · строки 71–75

```
73 Объявляет — using namespace UE::Cameras;
74 Возвращает Builder.BuildEvaluator<FAimAtActorCameraActionEvaluator>()
```

<a id="sym-103902"></a>

## UE::Cameras::FAimAtCameraActionEvaluator::UpdateTargetLocation

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Actions/AimAtCameraAction.cpp, строка 17 · prototype

```
FVector3d UE::Cameras::FAimAtCameraActionEvaluator::UpdateTargetLocation(const FCameraActionEvaluationParams & Params,const FCameraActionEvaluationResult & Result)
```

Комментарий исходника

```
FBaseAimAtCameraActionEvaluator
```

<a id="sym-103903"></a>

## UE::Cameras::UE_DEFINE_CAMERA_ACTION_EVALUATOR

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Actions/AimAtCameraAction.cpp, строка 20 · function

```
UE::Cameras::UE_DEFINE_CAMERA_ACTION_EVALUATOR(FAimAtCameraActionEvaluator)
```

Границы Ctags · строки 20–26

```
24 Объявляет — const UAimAtCameraAction* ActionData = GetCameraActionAs<UAimAtCameraAction>();
25 Возвращает ActionData->TargetLocation
```

<a id="sym-103904"></a>

## UAimAtCameraAction::OnBuildEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Actions/AimAtCameraAction.cpp, строка 30 · function

```
FCameraActionEvaluatorPtr UAimAtCameraAction::OnBuildEvaluator(FCameraActionEvaluatorBuilder & Builder) const
```

AST · строки 30–34

```
32 Объявляет — using namespace UE::Cameras;
33 Возвращает Builder.BuildEvaluator<FAimAtCameraActionEvaluator>()
```

<a id="sym-103905"></a>

## UE::Cameras::UE_DEFINE_CAMERA_ACTION_EVALUATOR

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Actions/BaseAimAtCameraAction.cpp, строка 26 · function

```
UE::Cameras::UE_DEFINE_CAMERA_ACTION_EVALUATOR(FBaseAimAtCameraActionEvaluator)
```

Границы Ctags · строки 26–47

```
30 Объявляет — const UBaseAimAtCameraAction* ActionData = GetCameraActionAs<UBaseAimAtCameraAction>();
32 Если (ActionData->Interpolator)
34   Записывает в Interpolator значение ActionData->Interpolator->BuildVector2dInterpolator()
36 Иначе
38   Записывает в Interpolator значение MakeUnique<TPopValueInterpolator<FVector2d>>()
41 Объявляет — const FCameraRigEvaluationInfo CameraRigEvaluationInfo = Params.Scope->GetCameraRigEvaluationInfo();
42 Вызывает ChildHierarchy.Build(CameraRigEvaluationInfo.RootEvaluator)
44 Ветка препроцессора — #if UE_GAMEPLAY_CAMERAS_DEBUG
45   Записывает в DebugElapsedTime значение 0.f
```

<a id="sym-103906"></a>

## UE::Cameras::FBaseAimAtCameraActionEvaluator::UpdateTargetLocation

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Actions/BaseAimAtCameraAction.cpp, строка 49 · function

```
FVector3d UE::Cameras::FBaseAimAtCameraActionEvaluator::UpdateTargetLocation(const FCameraActionEvaluationParams & Params,const FCameraActionEvaluationResult & Result)
```

AST · строки 49–52

```
51 Возвращает FVector3d::ZeroVector
```

<a id="sym-103907"></a>

## UE::Cameras::FBaseAimAtCameraActionEvaluator::OnPreScopeRun

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Actions/BaseAimAtCameraAction.cpp, строка 54 · function

```
void UE::Cameras::FBaseAimAtCameraActionEvaluator::OnPreScopeRun(const FCameraActionEvaluationParams & Params,FCameraActionEvaluationResult & OutResult)
```

AST · строки 54–83

```
56 Если (Params.EvaluationParams.IsStatelessEvaluation())
58   Завершает вызов без значения
62 Записывает в TargetLocation значение UpdateTargetLocation(Params, OutResult)
64 Объявляет — const UBaseAimAtCameraAction* ActionData = GetCameraActionAs<UBaseAimAtCameraAction>();
65 Записывает в TargetFraming значение ActionData->TargetFraming
67 Объявляет — bool bIsActionStillRunning = true;
68 Если (bIsLockedOn)
71   Записывает в bIsActionStillRunning значение KeepLockOn(Params, OutResult)
73 Иначе
76   Записывает в bIsActionStillRunning значение ContinueAimAction(Params, OutResult)
78 Записывает в OutResult.bIsActionFinished значение !bIsActionStillRunning
80 Ветка препроцессора — #if UE_GAMEPLAY_CAMERAS_DEBUG
81   Обновляет DebugElapsedTime операцией += с Params.EvaluationParams.DeltaTime
```

<a id="sym-103908"></a>

## UE::Cameras::FBaseAimAtCameraActionEvaluator::LockUserInputThisFrame

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Actions/BaseAimAtCameraAction.cpp, строка 85 · function

```
void UE::Cameras::FBaseAimAtCameraActionEvaluator::LockUserInputThisFrame(const FCameraActionEvaluationParams & Params)
```

AST · строки 85–96

```
88 Объявляет — FCameraOperationParams OperationParams;
89 Записывает в OperationParams.Evaluator значение Params.EvaluationParams.Evaluator
90 Записывает в OperationParams.EvaluationContext значение Params.EvaluationParams.EvaluationContext
92 Объявляет — FLockUserInputCameraOperation Operation;
93 Записывает в Operation.bLockThisFrame значение true
95 Вызывает ChildHierarchy.CallExecuteOperation(OperationParams, Operation)
```

<a id="sym-103909"></a>

## UE::Cameras::FBaseAimAtCameraActionEvaluator::RunPreviewEvaluation

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Actions/BaseAimAtCameraAction.cpp, строка 98 · function

```
void UE::Cameras::FBaseAimAtCameraActionEvaluator::RunPreviewEvaluation(const FCameraActionEvaluationParams & Params,const FCameraNodeEvaluationResult & Result)
```

AST · строки 98–127

```
100 Вызывает ScratchResult.OverrideAll(Result, true)
104 Вызывает EvaluatorSnapshot.Reset()
106 Объявляет — FCameraNodeEvaluatorSerializeParams SerializeParams;
107 Объявляет — FMemoryWriter Writer(EvaluatorSnapshot);
108 Вызывает ChildHierarchy.CallSerialize(SerializeParams, Writer)
113 Объявляет — FCameraNodeEvaluationParams PreviewParams(Params.EvaluationParams);
114 Записывает в PreviewParams.EvaluationType значение ECameraNodeEvaluationType::IK
116 Объявляет — const FCameraRigEvaluationInfo CameraRigEvaluationInfo = Params.Scope->GetCameraRigEvaluationInfo();
117 Объявляет — FCameraNodeEvaluator* ChildEvaluator = CameraRigEvaluationInfo.RootEvaluator;
118 Вызывает ChildEvaluator->Run(PreviewParams, ScratchResult)
123 Объявляет — FCameraNodeEvaluatorSerializeParams SerializeParams;
124 Объявляет — FMemoryReader Reader(EvaluatorSnapshot);
125 Вызывает ChildHierarchy.CallSerialize(SerializeParams, Reader)
```

<a id="sym-103910"></a>

## UE::Cameras::FBaseAimAtCameraActionEvaluator::ComputeDesiredCorrection

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Actions/BaseAimAtCameraAction.cpp, строка 129 · function

```
bool UE::Cameras::FBaseAimAtCameraActionEvaluator::ComputeDesiredCorrection(const FCameraActionEvaluationParams & Params,FRotator3d & OutCorrection)
```

AST · строки 129–177

```
132 Объявляет — const FCameraRigJoint* PreviewPivot = FCameraAimingMath::FindPivotJoint(ScratchResult.CameraRigJoints);
133 Если (!PreviewPivot)
136   Вызывает UE_LOGF(LogCameraSystem, Warning, "Can't aim camera rig '%ls': it has no pivot joint.", *GetNameSafe(Params.Scope->GetCameraRig()))
139   Возвращает false
142 Объявляет — static const FVector2d CenterFraming(0.5, 0.5);
143 Объявляет — const bool bNeedsTargetFraming = (TargetFraming != CenterFraming);
144 Объявляет — FVector3d TargetFramingAim = ScratchResult.CameraPose.GetAimDir();
145 Если (bNeedsTargetFraming)
147   Объявляет — TSharedPtr<const FCameraEvaluationContext> EvaluationContext = Params.Scope->GetEvaluationContext();
148   Объявляет — const FRay3d TargetRay = FCameraPoseMath::UnprojectScreenToWorld( ScratchResult.CameraPose, EvaluationContext, TargetFraming);
150   Записывает в TargetFramingAim значение TargetRay.Direction
153 Ветка препроцессора — #if UE_GAMEPLAY_CAMERAS_DEBUG
154   Записывает в DebugTargetFramingAim значение TargetFramingAim
155   Записывает в DebugCameraLocation значение ScratchResult.CameraPose.GetLocation()
156   Записывает в DebugCameraAim значение ScratchResult.CameraPose.GetAimDir()
160 Объявляет — FRotator3d TotalCorrection;
161 Объявляет — const bool bGotCorrection = FCameraAimingMath::ComputeTwoBonesCorrection( ScratchResult.CameraPose, TargetFramingAim, PreviewPivot->Transform.GetLocation(), TargetLocation, TotalCorrection);
167 Если (!bGotCorrection)
169   Вызывает UE_LOGF(LogCameraSystem, Warning, "Can't aim camera rig '%ls': we can't solve an IK correction for the desired target.", *GetNameSafe(Params.Scope->GetCameraRig()))
172   Возвращает false
175 Записывает в OutCorrection значение TotalCorrection.GetNormalized()
176 Возвращает true
```

<a id="sym-103911"></a>

## UE::Cameras::FBaseAimAtCameraActionEvaluator::ExecuteYawPitchCorrection

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Actions/BaseAimAtCameraAction.cpp, строка 179 · function

```
bool UE::Cameras::FBaseAimAtCameraActionEvaluator::ExecuteYawPitchCorrection(const FCameraActionEvaluationParams & Params,const FRotator3d & Correction)
```

AST · строки 179–201

```
182 Объявляет — FCameraOperationParams OperationParams;
183 Записывает в OperationParams.Evaluator значение Params.EvaluationParams.Evaluator
184 Записывает в OperationParams.EvaluationContext значение Params.EvaluationParams.EvaluationContext
186 Объявляет — FYawPitchCameraOperation Operation;
187 Записывает в Operation.Yaw значение FConsumableDouble::Delta(Correction.Yaw)
188 Записывает в Operation.Pitch значение FConsumableDouble::Delta(Correction.Pitch)
190 Вызывает ChildHierarchy.CallExecuteOperation(OperationParams, Operation)
192 Если (Operation.Yaw.HasValue() || Operation.Pitch.HasValue())
194   Вызывает UE_LOGF(LogCameraSystem, Warning, "Aborting aiming of camera rig '%ls': not all corrections were consumed by the camera nodes.", *GetNameSafe(Params.Scope->GetCameraRig()))
197   Возвращает false
200 Возвращает true
```

<a id="sym-103912"></a>

## UE::Cameras::FBaseAimAtCameraActionEvaluator::ContinueAimAction

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Actions/BaseAimAtCameraAction.cpp, строка 203 · function

```
bool UE::Cameras::FBaseAimAtCameraActionEvaluator::ContinueAimAction(const FCameraActionEvaluationParams & Params,FCameraActionEvaluationResult & OutResult)
```

AST · строки 203–275

```
205 Объявляет — const UBaseAimAtCameraAction* ActionData = GetCameraActionAs<UBaseAimAtCameraAction>();
206 Если (!ensure(ActionData))
208   Возвращает false
211 Объявляет — TSharedPtr<const FCameraEvaluationContext> EvaluationContext = Params.EvaluationParams.EvaluationContext;
212 Если (!ensure(EvaluationContext))
214   Возвращает false
218 Вызывает LockUserInputThisFrame(Params)
221 Вызывает RunPreviewEvaluation(Params, OutResult.Result)
224 Объявляет — FRotator3d TotalCorrection;
225 Если (!ComputeDesiredCorrection(Params, TotalCorrection))
227   Возвращает false
230 Ветка препроцессора — #if UE_GAMEPLAY_CAMERAS_DEBUG
231   Записывает в DebugCorrectionLeft значение TotalCorrection
235 Если (FMath::Abs(TotalCorrection.Yaw) < ActionData->LockOnAngleTolerance && FMath::Abs(TotalCorrection.Pitch) < ActionData->LockOnAngleTolerance)
238   Записывает в bIsLockedOn значение true
239   Возвращает (ActionData->LockOnPolicy == EAimAtCameraActionLockOnPolicy::KeepLock)
244 Объявляет — FCameraValueInterpolationParams InterpolatorParams;
245 Записывает в InterpolatorParams.DeltaTime значение Params.EvaluationParams.DeltaTime
246 Записывает в InterpolatorParams.bIsCameraCut значение OutResult.Result.bIsCameraCut
248 Объявляет — FCameraValueInterpolationResult InterpolatorResult(OutResult.Result.VariableTable);
250 Вызывает Interpolator->Reset(FVector2d(TotalCorrection.Yaw, TotalCorrection.Pitch), FVector2d::ZeroVector)
251 Вызывает Interpolator->Run(InterpolatorParams, InterpolatorResult)
254 Объявляет — const FVector2d InterpValue = Interpolator->GetCurrentValue();
255 Объявляет — const FRotator3d RemainingCorrection(InterpValue.Y, InterpValue.X, 0.0);
256 Объявляет — const FRotator3d CurCorrection = (TotalCorrection - RemainingCorrection).GetNormalized();
257 Ветка препроцессора — #if UE_GAMEPLAY_CAMERAS_DEBUG
258   Записывает в DebugCurrentCorrection значение CurCorrection
262 Если (!ExecuteYawPitchCorrection(Params, CurCorrection))
264   Возвращает false
268 Если (Interpolator->IsFinished())
270   Записывает в bIsLockedOn значение true
271   Возвращает (ActionData->LockOnPolicy == EAimAtCameraActionLockOnPolicy::KeepLock)
274 Возвращает true
```

<a id="sym-103913"></a>

## UE::Cameras::FBaseAimAtCameraActionEvaluator::KeepLockOn

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Actions/BaseAimAtCameraAction.cpp, строка 277 · function

```
bool UE::Cameras::FBaseAimAtCameraActionEvaluator::KeepLockOn(const FCameraActionEvaluationParams & Params,FCameraActionEvaluationResult & OutResult)
```

AST · строки 277–299

```
280 Вызывает LockUserInputThisFrame(Params)
283 Вызывает RunPreviewEvaluation(Params, OutResult.Result)
286 Объявляет — FRotator3d TotalCorrection;
287 Если (!ComputeDesiredCorrection(Params, TotalCorrection))
289   Возвращает false
293 Если (!ExecuteYawPitchCorrection(Params, TotalCorrection))
295   Возвращает false
298 Возвращает true
```

<a id="sym-103914"></a>

## UE::Cameras::FBaseAimAtCameraActionEvaluator::OnSerialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Actions/BaseAimAtCameraAction.cpp, строка 301 · function

```
void UE::Cameras::FBaseAimAtCameraActionEvaluator::OnSerialize(const FCameraActionEvaluatorSerializeParams & Params,FArchive & Ar)
```

AST · строки 301–314

```
303 Если (Interpolator)
305   Объявляет — FCameraValueInterpolatorSerializeParams InterpolatorParams;
306   Вызывает Interpolator->Serialize(InterpolatorParams, Ar)
309 Операция — Ar << bIsLockedOn
```

<a id="sym-103915"></a>

## UE::Cameras::UE_DECLARE_CAMERA_DEBUG_BLOCK_FIELD

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Actions/BaseAimAtCameraAction.cpp, строка 319 · function

```
,FAimAtCameraActionDebugBlock UE::Cameras::UE_DECLARE_CAMERA_DEBUG_BLOCK_FIELD(float,ElapsedTime)
```

Границы Ctags · строки 319–340

```
331 Объявляет — FAimAtCameraActionDebugBlock& DebugBlock = Builder.AttachDebugBlock<FAimAtCameraActionDebugBlock>();
332 Записывает в DebugBlock.ElapsedTime значение DebugElapsedTime
333 Записывает в DebugBlock.CorrectionLeft значение DebugCorrectionLeft
334 Записывает в DebugBlock.CurrentCorrection значение DebugCurrentCorrection
335 Записывает в DebugBlock.TargetFraming значение TargetFraming
336 Записывает в DebugBlock.TargetFramingAim значение DebugTargetFramingAim
337 Записывает в DebugBlock.CameraLocation значение DebugCameraLocation
338 Записывает в DebugBlock.CameraAim значение DebugCameraAim
339 Записывает в DebugBlock.bIsLockedOn значение bIsLockedOn
```

<a id="sym-103916"></a>

## UE::Cameras::UE_DEFINE_CAMERA_DEBUG_BLOCK_WITH_FIELDS

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Actions/BaseAimAtCameraAction.cpp, строка 342 · function

```
UE::Cameras::UE_DEFINE_CAMERA_DEBUG_BLOCK_WITH_FIELDS(FAimAtCameraActionDebugBlock)
```

Границы Ctags · строки 342–371

```
346 Если (bIsLockedOn)
348   Вызывает Renderer.AddText(TEXT("locked on target"))
350 Иначе
352   Вызывает Renderer.AddText( TEXT("elapsed time %.1f ; correction yaw=%.3f/%.3f  pitch=%.3f/%.3f"), ElapsedTime, CurrentCorrection.Yaw, CorrectionLeft.Yaw, CurrentCorrection.Pitch, CorrectionLeft.Pitch)
359 Если (!Renderer.IsExternalRendering())
361   Объявляет — const FVector2D CanvasSize = Renderer.GetCanvasSize();
363   Объявляет — const FVector2D TargetFramingPosition = TargetFraming * CanvasSize;
364   Вызывает Renderer.Draw2DPointCross(TargetFramingPosition, 20, FColorList::LightGrey)
366 Иначе
368   Вызывает Renderer.DrawLine(CameraLocation, CameraLocation + 2000.f * CameraAim, FColorList::LightBlue)
369   Вызывает Renderer.DrawLine(CameraLocation, CameraLocation + 2000.f * TargetFramingAim, FColorList::LightBlue)
```

<a id="sym-103917"></a>

## UE::Cameras::FCameraRigAssetAssembler::FCameraRigAssetAssembler

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Build/CameraAssetAssembleUtils.cpp, строка 8 · function

```
UE::Cameras::FCameraRigAssetAssembler::FCameraRigAssetAssembler(FName Name,UObject * Outer)
```

AST · строки 8–11

```
9 Инициализирует — : TCameraRigAssetAssemblerBase<FCameraRigAssetAssembler>(nullptr, Name, Outer)
10 Пустое тело функции.
```

<a id="sym-103918"></a>

## UE::Cameras::FCameraRigAssetAssembler::FCameraRigAssetAssembler

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Build/CameraAssetAssembleUtils.cpp, строка 13 · function

```
UE::Cameras::FCameraRigAssetAssembler::FCameraRigAssetAssembler(TSharedPtr<FNamedObjectRegistry> InNamedObjectRegistry,FName Name,UObject * Outer)
```

AST · строки 13–16

```
14 Инициализирует — : TCameraRigAssetAssemblerBase<FCameraRigAssetAssembler>(InNamedObjectRegistry, Name, Outer)
15 Пустое тело функции.
```

<a id="sym-103919"></a>

## UE::Cameras::FCameraAssetAssembler::FCameraAssetAssembler

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Build/CameraAssetAssembleUtils.cpp, строка 18 · function

```
UE::Cameras::FCameraAssetAssembler::FCameraAssetAssembler(UObject * Owner)
```

AST · строки 18–30

```
20 Если (Owner == nullptr)
22   Записывает в Owner значение GetTransientPackage()
25 Записывает в CameraAsset значение NewObject<UCameraAsset>(Owner)
27 Вызывает TCameraObjectInitializer<UCameraAsset>::SetObject(CameraAsset)
29 Записывает в NamedObjectRegistry значение MakeShared<FNamedObjectRegistry>()
```

<a id="sym-103920"></a>

## UE::Cameras::FCameraEvaluationContextAssembler::FCameraEvaluationContextAssembler

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Build/CameraAssetAssembleUtils.cpp, строка 32 · function

```
UE::Cameras::FCameraEvaluationContextAssembler::FCameraEvaluationContextAssembler(UObject * Owner)
```

AST · строки 32–49

```
34 Если (Owner == nullptr)
36   Записывает в Owner значение GetTransientPackage()
39 Записывает в CameraAsset значение NewObject<UCameraAsset>(Owner)
41 Объявляет — FCameraEvaluationContextInitializeParams InitParams;
42 Записывает в InitParams.Owner значение Owner
43 Записывает в InitParams.CameraAsset значение CameraAsset
44 Записывает в EvaluationContext значение MakeShared<FCameraEvaluationContext>(InitParams)
46 Вызывает TCameraObjectInitializer<FCameraEvaluationContext>::SetObject(EvaluationContext.Get())
48 Записывает в NamedObjectRegistry значение MakeShared<FNamedObjectRegistry>()
```

<a id="sym-103921"></a>

## UE::Cameras::Private::GatherCameraAssetRigUsage

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Build/CameraAssetBuilder.cpp, строка 23 · function

```
void UE::Cameras::Private::GatherCameraAssetRigUsage(const UCameraAsset * InCameraAsset,FCameraDirectorRigUsageInfo & OutUsageInfo)
```

AST · строки 23–30

```
25 Объявляет — UCameraDirector* CameraDirector = InCameraAsset->GetCameraDirector();
26 Если (CameraDirector)
28   Вызывает CameraDirector->GatherRigUsageInfo(OutUsageInfo)
```

<a id="sym-103922"></a>

## UE::Cameras::Private::BuildCameraAssetDefaultParameterDefinitions

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Build/CameraAssetBuilder.cpp, строка 32 · function

```
void UE::Cameras::Private::BuildCameraAssetDefaultParameterDefinitions(UCameraAsset * CameraAsset,TArrayView<UCameraRigAsset * > AllCameraRigs)
```

AST с фрагментами · строки 32–85

```
35 Объявляет — TMap<FName, TArray<UCameraRigAsset*>> UsedParameterNames;
36 Объявляет — TMap<UCameraRigAsset*, TArray<FCameraObjectInterfaceParameterDefinition>> DefinitionsByCameraRig;
37 Перебор — for (UCameraRigAsset* CameraRig : AllCameraRigs)
39   Если (ensure(!DefinitionsByCameraRig.Contains(CameraRig)))
41     Объявляет — TArray<FCameraObjectInterfaceParameterDefinition>& DefinitionsForCameraRig = DefinitionsByCameraRig.Add(CameraRig);
42     Перебор — for (const FCameraObjectInterfaceParameterDefinition& Definition : CameraRig->GetParameterDefinitions())
44       Вызывает DefinitionsForCameraRig.Add(Definition)
45       Вызывает UsedParameterNames.FindOrAdd(Definition.ParameterName).Add(CameraRig)
50 Объявляет — TMap<TTuple<UCameraRigAsset*, FName>, FString> SourceParameterToInterfaceName;
51 Перебор — for (const TPair<FName, TArray<UCameraRigAsset*>>& Pair : UsedParameterNames)
53   Объявляет — const TArray<UCameraRigAsset*>& ConflictCameraRigs(Pair.Value);
54   Если (ConflictCameraRigs.Num() > 1)
57     Объявляет — const FName ConflictName(Pair.Key);
58     Перебор — for (UCameraRigAsset* CameraRig : ConflictCameraRigs)
60       Объявляет — const FString NewName = FString::Format(TEXT("{0}_{1}"), { *GetNameSafe(CameraRig), *ConflictName.ToString() });
61       Вызывает SourceParameterToInterfaceName.Add({ CameraRig, Pair.Key }, NewName)
68 Перебор — for (const TPair<UCameraRigAsset*, TArray<FCameraObjectInterfaceParameterDefinition>>& Pair : DefinitionsByCameraRig)
70   Объявляет — UCameraRigAsset* CameraRig = Pair.Key;
71   Объявляет — const TArray<FCameraObjectInterfaceParameterDefinition>& DefinitionsForCameraRig(Pair.Value);
72   Перебор — for (const FCameraObjectInterfaceParameterDefinition& Definition : DefinitionsForCameraRig)
74     Объявляет — const FString DefaultInterfaceName = Definition.ParameterName.ToString();
75     Объявляет — const FString ResolvedInterfaceName = SourceParameterToInterfaceName.FindRef( { CameraRig, Definition.ParameterName }, DefaultInterfaceName);
78     Объявляет — UCameraAssetInterfaceParameter* NewInterfaceParameter = NewObject<UCameraAssetInterfaceParameter>(CameraAsset);
79     Записывает в NewInterfaceParameter->InterfaceParameterName значение ResolvedInterfaceName
80     Записывает в NewInterfaceParameter->SourceCameraRig значение CameraRig
81     Записывает в NewInterfaceParameter->SourceParameterName значение Definition.ParameterName
82     Вызывает CameraAsset->Interface.Parameters.Add(NewInterfaceParameter)
```

<a id="sym-103923"></a>

## UE::Cameras::FCameraAssetBuilder::FCameraAssetBuilder

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Build/CameraAssetBuilder.cpp, строка 89 · function

```
UE::Cameras::FCameraAssetBuilder::FCameraAssetBuilder(FCameraBuildContext & InBuildContext)
```

AST · строки 89–92

```
90 Инициализирует — : BuildContext(InBuildContext)
91 Пустое тело функции.
```

<a id="sym-103924"></a>

## UE::Cameras::FCameraAssetBuilder::BuildCamera

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Build/CameraAssetBuilder.cpp, строка 94 · function

```
void UE::Cameras::FCameraAssetBuilder::BuildCamera(UCameraAsset * InCameraAsset,bool bBuildReferencedAssets)
```

AST · строки 94–110

```
96 Если (!ensure(InCameraAsset))
98   Завершает вызов без значения
101 Записывает в CameraAsset значение InCameraAsset
102 Вызывает BuildContext.BuildLog.SetLoggingPrefix(InCameraAsset->GetPathName() + TEXT(": "))
104 Вызывает BuildCameraImpl(bBuildReferencedAssets)
106 Вызывает BuildContext.BuildLog.SetLoggingPrefix(FString())
107 Вызывает UpdateBuildStatus()
109 Вызывает FGameplayCamerasDelegates::OnCameraAssetBuilt().Broadcast(CameraAsset)
```

<a id="sym-103925"></a>

## UE::Cameras::FCameraAssetBuilder::BuildCameraImpl

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Build/CameraAssetBuilder.cpp, строка 112 · function

```
void UE::Cameras::FCameraAssetBuilder::BuildCameraImpl(bool bBuildReferencedAssets)
```

AST · строки 112–183

```
115 Объявляет — UCameraDirector* CameraDirector = CameraAsset->GetCameraDirector();
116 Если (CameraDirector)
118   Вызывает CameraDirector->BuildCameraDirector(BuildContext)
120 Иначе
122   Вызывает BuildContext.BuildLog.AddMessage(EMessageSeverity::Error, LOCTEXT("MissingDirector", "Camera has no director set."))
126 Объявляет — FCameraDirectorRigUsageInfo UsageInfo;
127 Вызывает Private::GatherCameraAssetRigUsage(CameraAsset, UsageInfo)
128 Если (CameraDirector && UsageInfo.CameraRigs.IsEmpty() && UsageInfo.CameraRigProxies.IsEmpty())
130   Вызывает BuildContext.BuildLog.AddMessage(EMessageSeverity::Warning, LOCTEXT("MissingRigs", "Camera director isn't using any camera rigs or proxies."))
133 Вызывает BuiltReferencedAssets.Reset()
134 Если (bBuildReferencedAssets)
137   Перебор — for (UCameraRigAsset* CameraRig : UsageInfo.CameraRigs)
139     Объявляет — const bool bNeedsBuild = CameraRig->BuildStatus == ECameraBuildStatus::Dirty;
140     Если (bNeedsBuild)
142       Объявляет — FCameraRigAssetBuilder CameraRigBuilder(BuildContext);
143       Вызывает CameraRigBuilder.BuildCameraRig(CameraRig)
144       Вызывает BuiltReferencedAssets.Add(CameraRig)
152 Если (CameraAsset->bNeedsDefaultInterface)
154   Если (BuildContext.IsCooking())
156     Вызывает CameraAsset->Modify()
158   Вызывает Private::BuildCameraAssetDefaultParameterDefinitions(CameraAsset, UsageInfo.CameraRigs)
159   Записывает в CameraAsset->bNeedsDefaultInterface значение false
163 Вызывает BuildParameters()
168 Если (BuildContext.IsCooking())
170   Объявляет — FCameraAssetAllocationInfo AllocationInfo;
171   Перебор — for (const UCameraRigAsset* CameraRig : UsageInfo.CameraRigs)
173     Вызывает AllocationInfo.VariableTableInfo.Combine(CameraRig->AllocationInfo.VariableTableInfo)
174     Вызывает AllocationInfo.ContextDataTableInfo.Combine(CameraRig->AllocationInfo.ContextDataTableInfo)
177   Если (AllocationInfo != CameraAsset->AllocationInfo)
179     Вызывает CameraAsset->Modify()
180     Записывает в CameraAsset->AllocationInfo значение AllocationInfo
```

<a id="sym-103926"></a>

## UE::Cameras::FCameraAssetBuilder::BuildParameters

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Build/CameraAssetBuilder.cpp, строка 185 · function

```
void UE::Cameras::FCameraAssetBuilder::BuildParameters()
```

AST с фрагментами · строки 185–290

```
188 Объявляет — TArray<FCameraObjectInterfaceParameterDefinition> ParameterDefinitions;
189 Объявляет — TArray<const UCameraRigAsset*> SourceCameraRigs;
191 Цикл — for (auto It = CameraAsset->Interface.Parameters.CreateIterator(); It; ++It)
193   Объявляет — const UCameraAssetInterfaceParameter* InterfaceParameter(*It);
194   Если (!InterfaceParameter)
196     Вызывает BuildContext.BuildLog.AddMessage(EMessageSeverity::Warning, CameraAsset, LOCTEXT("InvalidInterfaceParameter", "Invalid interface parameter was found and removed."))
200     Вызывает CameraAsset->Modify()
201     Вызывает It.RemoveCurrent()
202     Переходит к следующей итерации — continue;
205   Если (InterfaceParameter->InterfaceParameterName.IsEmpty())
207     Вызывает BuildContext.BuildLog.AddMessage(EMessageSeverity::Error, InterfaceParameter, LOCTEXT( "InvalidInterfaceParameterName", "Invalid interface parameter name."))
212     Переходит к следующей итерации — continue;
215   Объявляет — const UCameraRigAsset* CameraRig = InterfaceParameter->SourceCameraRig.Get();
216   Если (!CameraRig)
218     Вызывает BuildContext.BuildLog.AddMessage(EMessageSeverity::Error, InterfaceParameter, FText::Format(LOCTEXT( "InterfaceParameterMissingSourceCameraRig", "Interface parameter references a moved or deleted camera rig asset: {0}"), FText::FromString(InterfaceParameter->SourceCameraRig.GetAssetName())))
224     Переходит к следующей итерации — continue;
227   Если (InterfaceParameter->SourceParameterName.IsNone())
229     Вызывает BuildContext.BuildLog.AddMessage(EMessageSeverity::Error, InterfaceParameter, FText::Format(LOCTEXT( "InterfaceParameterNoSourceParameter", "Interface parameter doesn't specify the parameter name to reference on camera rig '{0}'."), FText::FromName(CameraRig->GetFName())))
235     Переходит к следующей итерации — continue;
238   Объявляет — FCameraObjectInterfaceParameterDefinition SourceParameterDefinition;
239   Объявляет — const bool bFoundSourceParameter = CameraRig->FindParameterDefinitionByName( InterfaceParameter->SourceParameterName, SourceParameterDefinition);
241   Если (!bFoundSourceParameter)
243     Вызывает BuildContext.BuildLog.AddMessage(EMessageSeverity::Error, InterfaceParameter, FText::Format(LOCTEXT( "InterfaceParameterMissingSourceParameter", "Interface parameter references renamed or deleted parameter '{0}' on camera rig '{1}'."), FText::FromName(InterfaceParameter->SourceParameterName), FText::FromName(CameraRig->GetFName())))
250     Переходит к следующей итерации — continue;
253   Объявляет — FCameraObjectInterfaceParameterDefinition ParameterDefinition(SourceParameterDefinition);
254   Записывает в ParameterDefinition.ParameterName значение FName(InterfaceParameter->InterfaceParameterName)
255   Вызывает ParameterDefinitions.Add(ParameterDefinition)
257   Вызывает SourceCameraRigs.Add(CameraRig)
260 Если (CameraAsset->ParameterDefinitions != ParameterDefinitions)
262   Вызывает CameraAsset->Modify()
263   Записывает в CameraAsset->ParameterDefinitions значение ParameterDefinitions
267 Объявляет — TArray<FPropertyBagPropertyDesc> DefaultParameterProperties;
268 Вызывает FCameraObjectInterfaceParameterBuilder::AppendDefaultParameterProperties( CameraAsset->ParameterDefinitions, DefaultParameterProperties)
270 Объявляет — const UPropertyBag* DefaultParametersStruct = UPropertyBag::GetOrCreateFromDescs(DefaultParameterProperties);
273 Объявляет — FInstancedPropertyBag DefaultParameters;
274 Вызывает DefaultParameters.InitializeFromBagStruct(DefaultParametersStruct)
275 Вызывает ensure(ParameterDefinitions.Num() == SourceCameraRigs.Num())
276 Цикл — for (int32 Index = 0; Index < ParameterDefinitions.Num(); ++Index)
278   Объявляет — const FCameraObjectInterfaceParameterDefinition& ParameterDefinition = ParameterDefinitions[Index];
279   Объявляет — const UCameraRigAsset* SourceCameraRig = SourceCameraRigs[Index];
280   Вызывает ensure(SourceCameraRig)
281   Вызывает CopyDefaultParameterValue(SourceCameraRig, ParameterDefinition.ParameterGuid, DefaultParameters)
285 Если (!DefaultParameters.Identical(&CameraAsset->DefaultParameters, 0))
287   Вызывает CameraAsset->Modify()
288   Записывает в CameraAsset->DefaultParameters значение DefaultParameters
```

<a id="sym-103927"></a>

## UE::Cameras::FCameraAssetBuilder::CopyDefaultParameterValue

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Build/CameraAssetBuilder.cpp, строка 292 · function

```
void UE::Cameras::FCameraAssetBuilder::CopyDefaultParameterValue(const UCameraRigAsset * InCameraRig,const FGuid & PropertyID,FInstancedPropertyBag & DefaultParameters)
```

AST · строки 292–330

```
296 Объявляет — const FInstancedPropertyBag& SourceValues = InCameraRig->GetDefaultParameters();
297 Объявляет — const void* SourceValuesPtr = SourceValues.GetValue().GetMemory();
298 Объявляет — void* TargetValuesPtr = DefaultParameters.GetMutableValue().GetMemory();
299 Объявляет — const UPropertyBag* SourceValueStruct = SourceValues.GetPropertyBagStruct();
300 Объявляет — const UPropertyBag* TargetValueStruct = DefaultParameters.GetPropertyBagStruct();
301 Если (!ensure(SourceValuesPtr && TargetValuesPtr && SourceValueStruct && TargetValueStruct))
305   Завершает вызов без значения
308 Объявляет — const FPropertyBagPropertyDesc* SourcePropertyDesc = SourceValueStruct->FindPropertyDescByID(PropertyID);
309 Объявляет — const FPropertyBagPropertyDesc* TargetPropertyDesc = TargetValueStruct->FindPropertyDescByID(PropertyID);
310 Если (!ensure(SourcePropertyDesc && TargetPropertyDesc))
316   Завершает вызов без значения
318 Если (!ensure(SourcePropertyDesc->CachedProperty && TargetPropertyDesc->CachedProperty))
320   Завершает вызов без значения
322 Если (!ensure(SourcePropertyDesc->CompatibleType(*TargetPropertyDesc)))
324   Завершает вызов без значения
327 Объявляет — const void* SourcePtr = SourcePropertyDesc->CachedProperty->ContainerPtrToValuePtr<void>(SourceValuesPtr);
328 Объявляет — void* TargetPtr = TargetPropertyDesc->CachedProperty->ContainerPtrToValuePtr<void>(TargetValuesPtr);
329 Вызывает SourcePropertyDesc->CachedProperty->CopyCompleteValue(TargetPtr, SourcePtr)
```

<a id="sym-103928"></a>

## UE::Cameras::FCameraAssetBuilder::UpdateBuildStatus

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Build/CameraAssetBuilder.cpp, строка 332 · function

```
void UE::Cameras::FCameraAssetBuilder::UpdateBuildStatus()
```

AST · строки 332–346

```
334 Объявляет — ECameraBuildStatus BuildStatus = ECameraBuildStatus::Clean;
335 Если (BuildContext.BuildLog.HasErrors())
337   Записывает в BuildStatus значение ECameraBuildStatus::WithErrors
339 Иначе
339   Если (BuildContext.BuildLog.HasWarnings())
341     Записывает в BuildStatus значение ECameraBuildStatus::CleanWithWarnings
345 Вызывает CameraAsset->SetBuildStatus(BuildStatus)
```

<a id="sym-103929"></a>

## UE::Cameras::FCameraAssetBuilder::BuildDefaultInterfaceIfNeeded

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Build/CameraAssetBuilder.cpp, строка 348 · function

```
bool UE::Cameras::FCameraAssetBuilder::BuildDefaultInterfaceIfNeeded(UCameraAsset * InCameraAsset)
```

AST · строки 348–362

```
350 Если (InCameraAsset->bNeedsDefaultInterface)
352   Объявляет — FCameraDirectorRigUsageInfo UsageInfo;
353   Вызывает Private::GatherCameraAssetRigUsage(InCameraAsset, UsageInfo)
355   Вызывает Private::BuildCameraAssetDefaultParameterDefinitions(InCameraAsset, UsageInfo.CameraRigs)
356   Записывает в InCameraAsset->bNeedsDefaultInterface значение false
358   Возвращает true
361 Возвращает false
```

<a id="sym-103930"></a>

## UE::Cameras::FCameraBuildLogMessage::ToString

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Build/CameraBuildLog.cpp, строка 14 · function

```
FString UE::Cameras::FCameraBuildLogMessage::ToString() const
```

AST · строки 14–24

```
16 Объявляет — TStringBuilder<256> StringBuilder;
17 Если (Object)
19   Вызывает StringBuilder.Append(Object->GetName())
20   Вызывает StringBuilder.Append(TEXT(": "))
22 Вызывает StringBuilder.Append(Text.ToString())
23 Возвращает StringBuilder.ToString()
```

<a id="sym-103931"></a>

## UE::Cameras::FCameraBuildLogMessage::SendToLogging

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Build/CameraBuildLog.cpp, строка 26 · function

```
void UE::Cameras::FCameraBuildLogMessage::SendToLogging(const FString & InLoggingPrefix) const
```

AST · строки 26–47

```
28 Операция — #define UE_LOG_FORWARD_CAMERA_RIG_BULID_LOG_MESSAGE(Verbosity)\ UE_LOGF(LogCameraSystem, Verbosity, "%ls%ls", *InLoggingPrefix, *ToString());
31 Выбор ветви — switch (Severity)
33   Ветка EMessageSeverity::Error
34     Вызывает UE_LOG_FORWARD_CAMERA_RIG_BULID_LOG_MESSAGE(Error)
35     Выходит из ближайшего цикла или switch — break;
36   Ветка EMessageSeverity::PerformanceWarning
37   Ветка EMessageSeverity::Warning
38     Вызывает UE_LOG_FORWARD_CAMERA_RIG_BULID_LOG_MESSAGE(Warning)
39     Выходит из ближайшего цикла или switch — break;
40   Ветка EMessageSeverity::Info
41   Ветка default
42     Вызывает UE_LOG_FORWARD_CAMERA_RIG_BULID_LOG_MESSAGE(Log)
43     Выходит из ближайшего цикла или switch — break;
44 Операция — ;
46 Операция — #undef UE_LOG_FORWARD_CAMERA_RIG_BULID_LOG_MESSAGE
```

<a id="sym-103932"></a>

## UE::Cameras::FCameraBuildLog::SetLoggingPrefix

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Build/CameraBuildLog.cpp, строка 49 · function

```
void UE::Cameras::FCameraBuildLog::SetLoggingPrefix(const FString & InPrefix)
```

AST · строки 49–59

```
51 Если (InPrefix.IsEmpty())
53   Вызывает LoggingPrefix.Empty()
55 Иначе
57   Записывает в LoggingPrefix значение InPrefix + FString(": ")
```

<a id="sym-103933"></a>

## UE::Cameras::FCameraBuildLog::SetForwardMessagesToLogging

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Build/CameraBuildLog.cpp, строка 61 · function

```
void UE::Cameras::FCameraBuildLog::SetForwardMessagesToLogging(bool bInForwardToLogging)
```

Выполняет присваивание bForwardToLogging из bInForwardToLogging. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 61–64

```
63 Записывает в bForwardToLogging значение bInForwardToLogging
```

<a id="sym-103934"></a>

## UE::Cameras::FCameraBuildLog::AddMessage

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Build/CameraBuildLog.cpp, строка 66 · function

```
void UE::Cameras::FCameraBuildLog::AddMessage(EMessageSeverity::Type InSeverity,FText && InText)
```

AST · строки 66–69

```
68 Вызывает AddMessage(InSeverity, nullptr, MoveTemp(InText))
```

<a id="sym-103935"></a>

## UE::Cameras::FCameraBuildLog::AddMessage

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Build/CameraBuildLog.cpp, строка 71 · function

```
void UE::Cameras::FCameraBuildLog::AddMessage(EMessageSeverity::Type InSeverity,const UObject * InObject,FText && InText)
```

AST · строки 71–93

```
73 Вызывает Messages.Add(FCameraBuildLogMessage{ InSeverity, InObject, MoveTemp(InText) })
75 Выбор ветви — switch (InSeverity)
77   Ветка EMessageSeverity::Warning
78   Ветка EMessageSeverity::PerformanceWarning
79     Записывает в bHasWarnings значение true
80     Выходит из ближайшего цикла или switch — break;
81   Ветка EMessageSeverity::Error
82     Записывает в bHasErrors значение true
83     Выходит из ближайшего цикла или switch — break;
84   Ветка default
85     Выходит из ближайшего цикла или switch — break;
88 Если (bForwardToLogging)
90   Объявляет — const FCameraBuildLogMessage& LastMessage = Messages.Last();
91   Вызывает LastMessage.SendToLogging(LoggingPrefix)
```

<a id="sym-103936"></a>

## UE::Cameras::FCameraBuildLog::ResetMessages

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Build/CameraBuildLog.cpp, строка 95 · function

```
void UE::Cameras::FCameraBuildLog::ResetMessages()
```

AST · строки 95–100

```
97 Вызывает Messages.Reset()
98 Записывает в bHasWarnings значение false
99 Записывает в bHasErrors значение false
```

<a id="sym-103937"></a>

## UE::Cameras::Internal::AddVariableToAllocationInfo

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Build/CameraNodeHierarchyBuilder.cpp, строка 21 · function

```
void UE::Cameras::Internal::AddVariableToAllocationInfo(UCameraVariableAsset * Variable,FCameraVariableTableAllocationInfo & AllocationInfo)
```

AST · строки 21–28

```
23 Если (Variable)
25   Объявляет — FCameraVariableDefinition VariableDefinition = Variable->GetVariableDefinition();
26   Вызывает AllocationInfo.VariableDefinitions.Add(VariableDefinition)
```

<a id="sym-103938"></a>

## UE::Cameras::Internal::AddVariableToAllocationInfo

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Build/CameraNodeHierarchyBuilder.cpp, строка 30 · function

```
void UE::Cameras::Internal::AddVariableToAllocationInfo(FCameraVariableID VariableID,ECameraVariableType VariableType,const UScriptStruct * BlendableStructType,FCameraVariableTableAllocationInfo & AllocationInfo)
```

AST · строки 30–42

```
32 Если (VariableID)
34   Объявляет — FCameraVariableDefinition VariableDefinition;
35   Записывает в VariableDefinition.VariableID значение VariableID
36   Записывает в VariableDefinition.VariableType значение VariableType
37   Записывает в VariableDefinition.BlendableStructType значение BlendableStructType
38   Записывает в VariableDefinition.bIsPrivate значение true
39   Записывает в VariableDefinition.bIsInput значение true
40   Вызывает AllocationInfo.VariableDefinitions.Add(VariableDefinition)
```

<a id="sym-103939"></a>

## UE::Cameras::FCameraNodeHierarchyBuilder::FCameraNodeHierarchyBuilder

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Build/CameraNodeHierarchyBuilder.cpp, строка 46 · function

```
UE::Cameras::FCameraNodeHierarchyBuilder::FCameraNodeHierarchyBuilder(FCameraBuildContext & InBuildContext,UBaseCameraObject * InCameraObject)
```

AST · строки 46–51

```
47 Инициализирует — : BuildContext(InBuildContext) , CameraObject(InCameraObject)
50 Вызывает CameraNodeHierarchy.Build(CameraObject)
```

<a id="sym-103940"></a>

## UE::Cameras::FCameraNodeHierarchyBuilder::PreBuild

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Build/CameraNodeHierarchyBuilder.cpp, строка 53 · function

```
void UE::Cameras::FCameraNodeHierarchyBuilder::PreBuild()
```

AST · строки 53–59

```
55 Перебор — for (UCameraNode* CameraNode : CameraNodeHierarchy.GetFlattenedHierarchy())
57   Вызывает CameraNode->PreBuild(BuildContext)
```

<a id="sym-103941"></a>

## UE::Cameras::FCameraNodeHierarchyBuilder::Build

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Build/CameraNodeHierarchyBuilder.cpp, строка 61 · function

```
void UE::Cameras::FCameraNodeHierarchyBuilder::Build()
```

AST · строки 61–114

```
63 Объявляет — FCameraObjectBuildContext ObjectBuildContext(BuildContext);
67 Если (BuildContext.IsCooking())
71   Объявляет — FCameraNodeEvaluatorTreeBuildParams BuildParams;
72   Записывает в BuildParams.RootCameraNode значение CameraObject->GetRootNode()
73   Объявляет — FCameraNodeEvaluatorStorage Storage;
74   Вызывает Storage.BuildEvaluatorTree(BuildParams)
76   Вызывает Storage.GetAllocationInfo(ObjectBuildContext.AllocationInfo.EvaluatorInfo)
80 Перебор — for (UCameraNode* CameraNode : CameraNodeHierarchy.GetFlattenedHierarchy())
82   Вызывает CallBuild(ObjectBuildContext, CameraNode)
86 Вызывает BuildParametersAllocationInfo(ObjectBuildContext)
89 Если (CameraObject->AllocationInfo != ObjectBuildContext.AllocationInfo)
95   Объявляет — bool bShouldModify = true;
96   Если (!BuildContext.IsCooking())
98     Записывает в bShouldModify значение false
99     Объявляет — const FCameraObjectAllocationInfo& CurInfo = CameraObject->AllocationInfo;
100     Объявляет — const FCameraObjectAllocationInfo& NewInfo = ObjectBuildContext.AllocationInfo;
101     Если (!CurInfo.VariableTableInfo.Contains(NewInfo.VariableTableInfo) || !CurInfo.ContextDataTableInfo.Contains(NewInfo.ContextDataTableInfo))
104       Записывает в bShouldModify значение true
108   Если (bShouldModify)
110     Вызывает CameraObject->Modify()
111     Записывает в CameraObject->AllocationInfo значение ObjectBuildContext.AllocationInfo
```

<a id="sym-103942"></a>

## UE::Cameras::FCameraNodeHierarchyBuilder::CallBuild

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Build/CameraNodeHierarchyBuilder.cpp, строка 116 · function

```
void UE::Cameras::FCameraNodeHierarchyBuilder::CallBuild(FCameraObjectBuildContext & ObjectBuildContext,UCameraNode * CameraNode)
```

AST с фрагментами · строки 116–166

```
118 Объявляет — using namespace UE::Cameras::Internal;
123 Объявляет — UClass* CameraNodeClass = CameraNode->GetClass();
124 Объявляет — FCameraObjectAllocationInfo& AllocationInfo = ObjectBuildContext.AllocationInfo;
125 Цикл — for (TFieldIterator<FProperty> It(CameraNodeClass); It; ++It)
127   Объявляет — FStructProperty* StructProperty = CastField<FStructProperty>(*It);
128   Если (!StructProperty)
130     Переходит к следующей итерации — continue;
133   Операция — #define UE_CAMERA_VARIABLE_FOR_TYPE(ValueType, ValueName)\ if (StructProperty->Struct == F##ValueName##CameraParameter::StaticStruct())\ {\ auto* CameraParameterPtr = StructProperty->ContainerPtrToValuePtr<F##ValueName##CameraParameter>(CameraNode);\ AddVariableToAllocationInfo(CameraParameterPtr->Variable, AllocationInfo.VariableTableInfo);\ }\ else if (StructProperty->Struct == F##ValueName##CameraVariableReference::StaticStruct())\ {\ auto* CameraVariableReferencePtr = StructProperty->ContainerPtrToValuePtr<F##ValueName##CameraVariableReference>(CameraNode);\ AddVariableToAllocationInfo(CameraVariableReferencePtr->Variable, AllocationInfo.VariableTableInfo);\ }\ else
145   Вызывает UE_CAMERA_VARIABLE_FOR_ALL_TYPES()
146   Операция — #undef UE_CAMERA_VARIABLE_FOR_TYPE
153 Если (ICustomCameraNodeParameterProvider* CustomParameterProvider = Cast<ICustomCameraNodeParameterProvider>(CameraNode))
155   Объявляет — FCameraNodeParameterInfos CameraNodeParameters;
156   Вызывает CustomParameterProvider->GetCustomCameraNodeParameters(CameraNodeParameters)
158   Перебор — for (const FCameraNodeBlendableParameterInfo& BlendableParameter : CameraNodeParameters.BlendableParameters)
160     Вызывает AddVariableToAllocationInfo(BlendableParameter.OverrideVariable, AllocationInfo.VariableTableInfo)
165 Вызывает CameraNode->Build(ObjectBuildContext)
```

<a id="sym-103943"></a>

## UE::Cameras::FCameraNodeHierarchyBuilder::BuildParametersAllocationInfo

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Build/CameraNodeHierarchyBuilder.cpp, строка 168 · function

```
void UE::Cameras::FCameraNodeHierarchyBuilder::BuildParametersAllocationInfo(FCameraObjectBuildContext & ObjectBuildContext)
```

AST · строки 168–194

```
173 Перебор — for (const UCameraObjectInterfaceBlendableParameter* BlendableParameter : CameraObject->Interface.BlendableParameters)
175   Если (!BlendableParameter->PrivateVariableID.IsValid())
177     Переходит к следующей итерации — continue;
180   Объявляет — FCameraVariableDefinition Definition = BlendableParameter->GetVariableDefinition();
181   Вызывает ObjectBuildContext.AllocationInfo.VariableTableInfo.VariableDefinitions.Add(Definition)
184 Перебор — for (const UCameraObjectInterfaceDataParameter* DataParameter : CameraObject->Interface.DataParameters)
186   Если (!DataParameter->PrivateDataID.IsValid())
188     Переходит к следующей итерации — continue;
191   Объявляет — FCameraContextDataDefinition Definition = DataParameter->GetDataDefinition();
192   Вызывает ObjectBuildContext.AllocationInfo.ContextDataTableInfo.DataDefinitions.Add(Definition)
```

<a id="sym-103944"></a>

## UE::Cameras::Internal::FInterfaceParameterBindingBuilder::FInterfaceParameterBindingBuilder

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Build/CameraObjectInterfaceBuilder.cpp, строка 27 · function

```
UE::Cameras::Internal::FInterfaceParameterBindingBuilder::FInterfaceParameterBindingBuilder(FCameraObjectInterfaceBuilder & InOwner)
```

AST · строки 27–31

```
28 Инициализирует — : Owner(InOwner)
30 Записывает в CameraObject значение Owner.CameraObject
```

<a id="sym-103945"></a>

## UE::Cameras::Internal::FInterfaceParameterBindingBuilder::ReportError

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Build/CameraObjectInterfaceBuilder.cpp, строка 33 · function

```
void UE::Cameras::Internal::FInterfaceParameterBindingBuilder::ReportError(FText && ErrorMessage)
```

AST · строки 33–36

```
35 Вызывает ReportError(nullptr, MoveTemp(ErrorMessage))
```

<a id="sym-103946"></a>

## UE::Cameras::Internal::FInterfaceParameterBindingBuilder::ReportError

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Build/CameraObjectInterfaceBuilder.cpp, строка 38 · function

```
void UE::Cameras::Internal::FInterfaceParameterBindingBuilder::ReportError(UObject * Object,FText && ErrorMessage)
```

AST · строки 38–41

```
40 Вызывает Owner.BuildContext.BuildLog.AddMessage(EMessageSeverity::Error, MoveTemp(ErrorMessage))
```

<a id="sym-103947"></a>

## UE::Cameras::Internal::FInterfaceParameterBindingBuilder::SetParameterOverride

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Build/CameraObjectInterfaceBuilder.cpp, строка 43 · function

```
void UE::Cameras::Internal::FInterfaceParameterBindingBuilder::SetParameterOverride(UCameraObjectInterfaceBlendableParameter * SourceParameter,UCameraNode * TargetNode,FName TargetNodeParameterName)
```

AST · строки 43–107

```
48 Объявляет — const FCameraNodeBlendableParameterInfo* TargetParameterInfo = FindBlendableParameter(TargetNode, TargetNodeParameterName);
49 Если (!TargetParameterInfo)
51   Вызывает ReportError( TargetNode, FText::Format(LOCTEXT( "InvalidConnectionTargetProperty", "Invalid connection to property '{0}' on '{1}', no such property found."), FText::FromName(TargetNodeParameterName), FText::FromName(TargetNode->GetFName())))
58   Завершает вызов без значения
61 Если (TargetParameterInfo->VariableType != SourceParameter->VariableType || TargetParameterInfo->BlendableStructType != SourceParameter->BlendableStructType)
64   Вызывает ReportError( TargetNode, FText::Format(LOCTEXT( "ConnectionVariableTypeMismatch", "Invalid connection to property '{0}' on '{1}', expected type '{2}' but is '{3}'."), FText::FromName(TargetNodeParameterName), FText::FromName(TargetNode->GetFName()), UEnum::GetDisplayValueAsText(SourceParameter->VariableType), UEnum::GetDisplayValueAsText(TargetParameterInfo->VariableType)))
73   Завершает вызов без значения
76 Если (!TargetParameterInfo->OverrideVariableID)
78   Вызывает ReportError( TargetNode, FText::Format(LOCTEXT( "InvalidConnectionTargetVariableID", "Can't connect to property '{0}' on '{1}', no camera variable ID storage available."), FText::FromName(TargetNodeParameterName), FText::FromName(TargetNode->GetFName())))
85   Завершает вызов без значения
88 Если (TargetParameterInfo->OverrideVariableID->IsValid())
90   Вызывает ReportError( TargetNode, FText::Format(LOCTEXT( "ConnectionTargetVariableIDAlreadyUsed", "Can't connect to property '{0}' on '{1}', it is already connected with something else."), FText::FromName(TargetNodeParameterName), FText::FromName(TargetNode->GetFName())))
97   Завершает вызов без значения
100 Вызывает ensure(SourceParameter->PrivateVariableID.IsValid())
101 Объявляет — FCameraVariableID PreviousVariableID = FindOldDrivingVariableID(TargetNode, TargetNodeParameterName);
102 Если (PreviousVariableID != SourceParameter->PrivateVariableID)
104   Вызывает TargetNode->Modify()
106 Записывает в *TargetParameterInfo->OverrideVariableID значение SourceParameter->PrivateVariableID
```

<a id="sym-103948"></a>

## UE::Cameras::Internal::FInterfaceParameterBindingBuilder::SetParameterOverride

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Build/CameraObjectInterfaceBuilder.cpp, строка 109 · function

```
void UE::Cameras::Internal::FInterfaceParameterBindingBuilder::SetParameterOverride(UCameraObjectInterfaceDataParameter * SourceParameter,UCameraNode * TargetNode,FName TargetNodeParameterName)
```

AST · строки 109–174

```
114 Объявляет — const FCameraNodeDataParameterInfo* TargetParameterInfo = FindDataParameter(TargetNode, TargetNodeParameterName);
115 Если (!TargetParameterInfo)
117   Вызывает ReportError( TargetNode, FText::Format(LOCTEXT( "InvalidConnectionTargetProperty", "Invalid connection to property '{0}' on '{1}', no such property found."), FText::FromName(TargetNodeParameterName), FText::FromName(TargetNode->GetFName())))
124   Завершает вызов без значения
127 Если (TargetParameterInfo->DataType != SourceParameter->DataType || TargetParameterInfo->DataContainerType != SourceParameter->DataContainerType || TargetParameterInfo->DataTypeObject != SourceParameter->DataTypeObject)
131   Вызывает ReportError( TargetNode, FText::Format(LOCTEXT( "ConnectionDataTypeMismatch", "Invalid connection to property '{0}' on '{1}', expected type '{2}' but is '{3}'."), FText::FromName(TargetNodeParameterName), FText::FromName(TargetNode->GetFName()), UEnum::GetDisplayValueAsText(SourceParameter->DataType), UEnum::GetDisplayValueAsText(TargetParameterInfo->DataType)))
140   Завершает вызов без значения
143 Если (!TargetParameterInfo->OverrideDataID)
145   Вызывает ReportError( TargetNode, FText::Format(LOCTEXT( "InvalidConnectionTargetDataID", "Can't connect to property '{0}' on '{1}', no camera data ID storage available."), FText::FromName(TargetNodeParameterName), FText::FromName(TargetNode->GetFName())))
152   Завершает вызов без значения
155 Если (TargetParameterInfo->OverrideDataID->IsValid())
157   Вызывает ReportError( TargetNode, FText::Format(LOCTEXT( "ConnectionTargetDataIDAlreadyUsed", "Can't connect to property '{0}' on '{1}', it is already connected with something else."), FText::FromName(TargetNodeParameterName), FText::FromName(TargetNode->GetFName())))
164   Завершает вызов без значения
167 Вызывает ensure(SourceParameter->PrivateDataID.IsValid())
168 Объявляет — FCameraContextDataID PreviousDataID = FindOldDrivingDataID(TargetNode, TargetNodeParameterName);
169 Если (PreviousDataID != SourceParameter->PrivateDataID)
171   Вызывает TargetNode->Modify()
173 Записывает в *TargetParameterInfo->OverrideDataID значение SourceParameter->PrivateDataID
```

<a id="sym-103949"></a>

## UE::Cameras::Internal::FInterfaceParameterBindingBuilder::GetCameraNodeParameterInfos

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Build/CameraObjectInterfaceBuilder.cpp, строка 178 · function

```
const FCameraNodeParameterInfos & UE::Cameras::Internal::FInterfaceParameterBindingBuilder::GetCameraNodeParameterInfos(UCameraNode * CameraNode)
```

Границы Ctags · строки 178–189

```
180 Объявляет — const FCameraNodeParameterInfos* CameraNodeParameters = BuiltCameraNodeParameters.Find(CameraNode);
181 Если (CameraNodeParameters)
183   Возвращает *CameraNodeParameters
186 Объявляет — FCameraNodeParameterInfos& NewCameraNodeParameters = BuiltCameraNodeParameters.Add(CameraNode);
187 Вызывает NewCameraNodeParameters.BuildFrom(CameraNode)
188 Возвращает NewCameraNodeParameters
```

<a id="sym-103950"></a>

## UE::Cameras::Internal::FInterfaceParameterBindingBuilder::FindBlendableParameter

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Build/CameraObjectInterfaceBuilder.cpp, строка 191 · function

```
const FCameraNodeBlendableParameterInfo * UE::Cameras::Internal::FInterfaceParameterBindingBuilder::FindBlendableParameter(UCameraNode * CameraNode,FName ParameterName)
```

AST · строки 191–195

```
193 Объявляет — const FCameraNodeParameterInfos& CameraNodeParameters = GetCameraNodeParameterInfos(CameraNode);
194 Возвращает CameraNodeParameters.FindBlendableParameter(ParameterName)
```

<a id="sym-103951"></a>

## UE::Cameras::Internal::FInterfaceParameterBindingBuilder::FindDataParameter

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Build/CameraObjectInterfaceBuilder.cpp, строка 197 · function

```
const FCameraNodeDataParameterInfo * UE::Cameras::Internal::FInterfaceParameterBindingBuilder::FindDataParameter(UCameraNode * CameraNode,FName ParameterName)
```

AST · строки 197–201

```
199 Объявляет — const FCameraNodeParameterInfos& CameraNodeParameters = GetCameraNodeParameterInfos(CameraNode);
200 Возвращает CameraNodeParameters.FindDataParameter(ParameterName)
```

<a id="sym-103952"></a>

## UE::Cameras::Internal::FInterfaceParameterBindingBuilder::FindOldDrivingVariableID

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Build/CameraObjectInterfaceBuilder.cpp, строка 205 · function

```
FCameraVariableID UE::Cameras::Internal::FInterfaceParameterBindingBuilder::FindOldDrivingVariableID(UObject * ForObject,FName ForParameterName)
```

AST · строки 205–213

```
207 Операция — using FDrivenParameterKey = FCameraObjectInterfaceBuilder::FDrivenParameterKey;
209 Объявляет — FDrivenParameterKey ParameterKey{ ForObject, ForParameterName };
210 Объявляет — FCameraVariableID ReusedVariableID;
211 Вызывает Owner.OldDrivenBlendableParameters.RemoveAndCopyValue(ParameterKey, ReusedVariableID)
212 Возвращает ReusedVariableID
```

<a id="sym-103953"></a>

## UE::Cameras::Internal::FInterfaceParameterBindingBuilder::FindOldDrivingDataID

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Build/CameraObjectInterfaceBuilder.cpp, строка 215 · function

```
FCameraContextDataID UE::Cameras::Internal::FInterfaceParameterBindingBuilder::FindOldDrivingDataID(UObject * ForObject,FName ForParameterName)
```

AST · строки 215–223

```
217 Операция — using FDrivenParameterKey = FCameraObjectInterfaceBuilder::FDrivenParameterKey;
219 Объявляет — FDrivenParameterKey ParameterKey{ ForObject, ForParameterName };
220 Объявляет — FCameraContextDataID ReusedDataID;
221 Вызывает Owner.OldDrivenDataParameters.RemoveAndCopyValue(ParameterKey, ReusedDataID)
222 Возвращает ReusedDataID
```

<a id="sym-103954"></a>

## UE::Cameras::FCameraObjectInterfaceBuilder::FCameraObjectInterfaceBuilder

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Build/CameraObjectInterfaceBuilder.cpp, строка 232 · function

```
UE::Cameras::FCameraObjectInterfaceBuilder::FCameraObjectInterfaceBuilder(FCameraBuildContext & InBuildContext)
```

AST · строки 232–235

```
233 Инициализирует — : BuildContext(InBuildContext)
234 Пустое тело функции.
```

<a id="sym-103955"></a>

## UE::Cameras::FCameraObjectInterfaceBuilder::BuildInterface

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Build/CameraObjectInterfaceBuilder.cpp, строка 237 · function

```
void UE::Cameras::FCameraObjectInterfaceBuilder::BuildInterface(UBaseCameraObject * InCameraObject,const FCameraNodeHierarchy & InHierarchy,bool bCollectStrayNodes)
```

AST · строки 237–263

```
239 Объявляет — TSet<UCameraNode*> CameraNodesToGather(InHierarchy.GetFlattenedHierarchy());
241 Если (bCollectStrayNodes)
247   Вызывает ForEachObjectWithOuter(InCameraObject, [&CameraNodesToGather](UObject* Obj) { if (UCameraNode* CameraNode = Cast<UCameraNode>(Obj)) { CameraNodesToGather.Add(CameraNode); } })
254   Объявляет — const int32 NumStrayCameraNodes = (CameraNodesToGather.Num() - InHierarchy.Num());
255   Если (NumStrayCameraNodes > 0)
257     Вызывает UE_LOGF(LogCameraSystem, Verbose, "Collected %d stray camera nodes while building camera rig '%ls'.", NumStrayCameraNodes, *GetPathNameSafe(CameraObject))
262 Вызывает BuildInterface(InCameraObject, CameraNodesToGather.Array())
```

<a id="sym-103956"></a>

## UE::Cameras::FCameraObjectInterfaceBuilder::BuildInterface::__anon9993a0890102

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Build/CameraObjectInterfaceBuilder.cpp, строка 248 · function

```
UE::Cameras::FCameraObjectInterfaceBuilder::BuildInterface::__anon9993a0890102(UObject* Obj)
```

Лямбда AST · строки 248–253

```
247 Захват лямбды — [&CameraNodesToGather]
249 Если (UCameraNode* CameraNode = Cast<UCameraNode>(Obj))
251   Вызывает CameraNodesToGather.Add(CameraNode)
```

<a id="sym-103957"></a>

## UE::Cameras::FCameraObjectInterfaceBuilder::BuildInterface

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Build/CameraObjectInterfaceBuilder.cpp, строка 265 · function

```
void UE::Cameras::FCameraObjectInterfaceBuilder::BuildInterface(UBaseCameraObject * InCameraObject,TArrayView<UCameraNode * > InCameraObjectNodes)
```

AST · строки 265–279

```
267 Если (!ensure(InCameraObject))
269   Завершает вызов без значения
272 Записывает в CameraObject значение InCameraObject
273 Записывает в CameraObjectNodes значение InCameraObjectNodes
275 Вызывает BuildInterfaceImpl()
277 Записывает в CameraObject значение nullptr
278 Вызывает CameraObjectNodes.Reset()
```

<a id="sym-103958"></a>

## UE::Cameras::FCameraObjectInterfaceBuilder::BuildInterfaceImpl

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Build/CameraObjectInterfaceBuilder.cpp, строка 281 · function

```
void UE::Cameras::FCameraObjectInterfaceBuilder::BuildInterfaceImpl()
```

AST · строки 281–287

```
283 Вызывает GatherOldDrivenParameters()
284 Вызывает BuildInterfaceParameters()
285 Вызывает BuildInterfaceParameterBindings()
286 Вызывает DiscardUnusedParameters()
```

<a id="sym-103959"></a>

## UE::Cameras::FCameraObjectInterfaceBuilder::GatherOldDrivenParameters

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Build/CameraObjectInterfaceBuilder.cpp, строка 289 · function

```
void UE::Cameras::FCameraObjectInterfaceBuilder::GatherOldDrivenParameters()
```

AST · строки 289–335

```
300 Вызывает OldDrivenBlendableParameters.Reset()
301 Вызывает OldDrivenDataParameters.Reset()
303 Объявляет — FCameraNodeParameterInfos CameraNodeParameters;
305 Перебор — for (UCameraNode* CameraNode : CameraObjectNodes)
307   Вызывает CameraNodeParameters.BuildFrom(CameraNode)
309   Перебор — for (const FCameraNodeBlendableParameterInfo& BlendableParameter : CameraNodeParameters.GetBlendableParameters())
311     Если (BlendableParameter.OverrideVariableID && BlendableParameter.OverrideVariableID->IsValid() && // Don't touch user-defined variable overrides. !BlendableParameter.OverrideVariable)
316       Вызывает OldDrivenBlendableParameters.Add( FDrivenParameterKey{ CameraNode, BlendableParameter.ParameterName }, *BlendableParameter.OverrideVariableID)
319       Записывает в *BlendableParameter.OverrideVariableID значение FCameraVariableID()
323   Перебор — for (const FCameraNodeDataParameterInfo& DataParameter : CameraNodeParameters.GetDataParameters())
325     Если (DataParameter.OverrideDataID && DataParameter.OverrideDataID->IsValid())
328       Вызывает OldDrivenDataParameters.Add( FDrivenParameterKey{ CameraNode, DataParameter.ParameterName }, *DataParameter.OverrideDataID)
331       Записывает в *DataParameter.OverrideDataID значение FCameraContextDataID()
```

<a id="sym-103960"></a>

## UE::Cameras::FCameraObjectInterfaceBuilder::BuildInterfaceParameters

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Build/CameraObjectInterfaceBuilder.cpp, строка 337 · function

```
void UE::Cameras::FCameraObjectInterfaceBuilder::BuildInterfaceParameters()
```

AST · строки 337–417

```
342 Объявляет — using namespace Internal;
344 Цикл — for (auto It = CameraObject->Interface.BlendableParameters.CreateIterator(); It; ++It)
346   Операция — UCameraObjectInterfaceBlendableParameter* BlendableParameter(*It)
349   Если (!BlendableParameter)
351     Вызывает BuildContext.BuildLog.AddMessage(EMessageSeverity::Warning, CameraObject, LOCTEXT("InvalidBlendableParameter", "Invalid interface parameter was found and removed."))
355     Вызывает CameraObject->Modify()
356     Вызывает It.RemoveCurrent()
358     Переходит к следующей итерации — continue;
361   Если (BlendableParameter->InterfaceParameterName.IsEmpty())
363     Вызывает BuildContext.BuildLog.AddMessage(EMessageSeverity::Error, BlendableParameter, LOCTEXT( "InvalidBlendableParameterName", "Invalid interface parameter name."))
368     Переходит к следующей итерации — continue;
373   Объявляет — FCameraVariableID VariableID = FCameraVariableID::FromHashValue(GetTypeHash(BlendableParameter->GetGuid()));
374   Если (BlendableParameter->PrivateVariableID != VariableID)
376     Вызывает BlendableParameter->Modify()
377     Записывает в BlendableParameter->PrivateVariableID значение VariableID
381 Цикл — for (auto It = CameraObject->Interface.DataParameters.CreateIterator(); It; ++It)
383   Операция — UCameraObjectInterfaceDataParameter* DataParameter(*It)
386   Если (!DataParameter)
388     Вызывает BuildContext.BuildLog.AddMessage(EMessageSeverity::Warning, CameraObject, LOCTEXT("InvalidDataParameter", "Invalid interface parameter was found and removed."))
392     Вызывает CameraObject->Modify()
393     Вызывает It.RemoveCurrent()
395     Переходит к следующей итерации — continue;
398   Если (DataParameter->InterfaceParameterName.IsEmpty())
400     Вызывает BuildContext.BuildLog.AddMessage(EMessageSeverity::Error, DataParameter, LOCTEXT( "InvalidDataParameterName", "Invalid interface parameter name."))
405     Переходит к следующей итерации — continue;
410   Объявляет — FCameraContextDataID DataID = FCameraContextDataID::FromHashValue(GetTypeHash(DataParameter->GetGuid()));
411   Если (DataParameter->PrivateDataID != DataID)
413     Вызывает DataParameter->Modify()
414     Записывает в DataParameter->PrivateDataID значение DataID
```

<a id="sym-103961"></a>

## UE::Cameras::FCameraObjectInterfaceBuilder::BuildInterfaceParameterBindings

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Build/CameraObjectInterfaceBuilder.cpp, строка 419 · function

```
void UE::Cameras::FCameraObjectInterfaceBuilder::BuildInterfaceParameterBindings()
```

AST · строки 419–459

```
425 Объявляет — const FString CameraObjectName = CameraObject->GetName();
426 Объявляет — const FString CameraObjectPathName = CameraObject->GetPathName();
428 Объявляет — Internal::FInterfaceParameterBindingBuilder Builder(*this);
430 Перебор — for (const FCameraObjectConnection& Connection : CameraObject->Connections.Connections)
432   Если (Connection.Source == nullptr || Connection.Target == nullptr)
434     Переходит к следующей итерации — continue;
438   Объявляет — const UCameraObjectInterfaceParameterGetter* ParameterGetter = Cast<UCameraObjectInterfaceParameterGetter>(Connection.Source);
439   Если (!ParameterGetter || !ParameterGetter->ParameterGuid.IsValid())
441     Переходит к следующей итерации — continue;
444   Объявляет — UCameraNode* TargetNode = Cast<UCameraNode>(Connection.Target);
445   Если (!TargetNode)
447     Переходит к следующей итерации — continue;
450   Если (UCameraObjectInterfaceBlendableParameter* BlendableParameter = CameraObject->Interface.FindBlendableParameterByGuid(ParameterGetter->ParameterGuid))
452     Вызывает Builder.SetParameterOverride(BlendableParameter, TargetNode, Connection.TargetPropertyName)
454   Иначе
454     Если (UCameraObjectInterfaceDataParameter* DataParameter = CameraObject->Interface.FindDataParameterByGuid(ParameterGetter->ParameterGuid))
456       Вызывает Builder.SetParameterOverride(DataParameter, TargetNode, Connection.TargetPropertyName)
```

<a id="sym-103962"></a>

## UE::Cameras::FCameraObjectInterfaceBuilder::DiscardUnusedParameters

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Build/CameraObjectInterfaceBuilder.cpp, строка 461 · function

```
void UE::Cameras::FCameraObjectInterfaceBuilder::DiscardUnusedParameters()
```

AST · строки 461–480

```
467 Перебор — for (TPair<FDrivenParameterKey, FCameraVariableID> Pair : OldDrivenBlendableParameters)
469   Объявляет — UObject* Target = Pair.Key.Key;
470   Вызывает Target->Modify()
472 Вызывает OldDrivenBlendableParameters.Reset()
474 Перебор — for (TPair<FDrivenParameterKey, FCameraContextDataID> Pair : OldDrivenDataParameters)
476   Объявляет — UObject* Target = Pair.Key.Key;
477   Вызывает Target->Modify()
479 Вызывает OldDrivenDataParameters.Reset()
```

<a id="sym-103963"></a>

## UE::Cameras::FCameraObjectInterfaceParameterBuilder::FCameraObjectInterfaceParameterBuilder

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Build/CameraObjectInterfaceParameterBuilder.cpp, строка 18 · function

```
UE::Cameras::FCameraObjectInterfaceParameterBuilder::FCameraObjectInterfaceParameterBuilder()
```

AST · строки 18–20

```
19 Пустое тело функции.
```

<a id="sym-103964"></a>

## UE::Cameras::FCameraObjectInterfaceParameterBuilder::BuildParameters

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Build/CameraObjectInterfaceParameterBuilder.cpp, строка 22 · function

```
void UE::Cameras::FCameraObjectInterfaceParameterBuilder::BuildParameters(UBaseCameraObject * InCameraObject)
```

AST · строки 22–29

```
24 Записывает в CameraObject значение InCameraObject
26 Вызывает BuildParametersImpl()
28 Записывает в CameraObject значение nullptr
```

<a id="sym-103965"></a>

## UE::Cameras::FCameraObjectInterfaceParameterBuilder::BuildParametersImpl

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Build/CameraObjectInterfaceParameterBuilder.cpp, строка 31 · function

```
void UE::Cameras::FCameraObjectInterfaceParameterBuilder::BuildParametersImpl()
```

AST · строки 31–35

```
33 Вызывает BuildParameterDefinitions()
34 Вызывает BuildDefaultParameters()
```

<a id="sym-103966"></a>

## UE::Cameras::FCameraObjectInterfaceParameterBuilder::BuildParameterDefinitions

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Build/CameraObjectInterfaceParameterBuilder.cpp, строка 37 · function

```
void UE::Cameras::FCameraObjectInterfaceParameterBuilder::BuildParameterDefinitions()
```

AST · строки 37–66

```
39 Объявляет — TArray<FCameraObjectInterfaceParameterDefinition> ParameterDefinitions;
41 Перебор — for (const UCameraObjectInterfaceBlendableParameter* BlendableParameter : CameraObject->Interface.BlendableParameters)
43   Если (BlendableParameter && BlendableParameter->PrivateVariableID)
45     Объявляет — FCameraObjectInterfaceParameterDefinition Definition;
46     Вызывает BlendableParameter->GetParameterDefinition(Definition)
47     Вызывает ParameterDefinitions.Add(Definition)
51 Перебор — for (const UCameraObjectInterfaceDataParameter* DataParameter : CameraObject->Interface.DataParameters)
53   Если (DataParameter && DataParameter->PrivateDataID)
55     Объявляет — FCameraObjectInterfaceParameterDefinition Definition;
56     Вызывает DataParameter->GetParameterDefinition(Definition)
57     Вызывает ParameterDefinitions.Add(Definition)
61 Если (ParameterDefinitions != CameraObject->ParameterDefinitions)
63   Вызывает CameraObject->Modify()
64   Записывает в CameraObject->ParameterDefinitions значение ParameterDefinitions
```

<a id="sym-103967"></a>

## UE::Cameras::FCameraObjectInterfaceParameterBuilder::BuildDefaultParameters

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Build/CameraObjectInterfaceParameterBuilder.cpp, строка 68 · function

```
void UE::Cameras::FCameraObjectInterfaceParameterBuilder::BuildDefaultParameters()
```

AST · строки 68–83

```
70 Объявляет — TArray<FPropertyBagPropertyDesc> DefaultParameterProperties;
71 Вызывает AppendDefaultParameterProperties(CameraObject, DefaultParameterProperties)
72 Объявляет — const UPropertyBag* DefaultParametersStruct = UPropertyBag::GetOrCreateFromDescs(DefaultParameterProperties);
73 Если (CameraObject->DefaultParameters.GetPropertyBagStruct() != DefaultParametersStruct)
75   Вызывает CameraObject->Modify()
80   Вызывает CameraObject->DefaultParameters.MigrateToNewBagStruct(DefaultParametersStruct)
```

<a id="sym-103968"></a>

## UE::Cameras::FCameraObjectInterfaceParameterBuilder::AppendDefaultParameterProperties

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Build/CameraObjectInterfaceParameterBuilder.cpp, строка 85 · function

```
void UE::Cameras::FCameraObjectInterfaceParameterBuilder::AppendDefaultParameterProperties(const UBaseCameraObject * CameraObject,TArray<FPropertyBagPropertyDesc> & OutProperties)
```

AST · строки 85–88

```
87 Вызывает AppendDefaultParameterProperties(CameraObject->GetParameterDefinitions(), OutProperties)
```

<a id="sym-103969"></a>

## UE::Cameras::FCameraObjectInterfaceParameterBuilder::AppendDefaultParameterProperties

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Build/CameraObjectInterfaceParameterBuilder.cpp, строка 90 · function

```
void UE::Cameras::FCameraObjectInterfaceParameterBuilder::AppendDefaultParameterProperties(TConstArrayView<FCameraObjectInterfaceParameterDefinition> ParameterDefinitions,TArray<FPropertyBagPropertyDesc> & OutProperties)
```

AST с фрагментами · строки 90–183

```
92 Перебор — for (const FCameraObjectInterfaceParameterDefinition& Definition : ParameterDefinitions)
94   Объявляет — bool bIsValidProperty = true;
95   Объявляет — EPropertyBagPropertyType PropertyType = EPropertyBagPropertyType::Struct;
96   Объявляет — EPropertyBagContainerType ContainerType = EPropertyBagContainerType::None;
97   Объявляет — const UObject* PropertyTypeObject = nullptr;
98   Объявляет — EPropertyFlags PropertyFlags = CPF_None;
100   Если (Definition.ParameterType == ECameraObjectInterfaceParameterType::Blendable)
102     Выбор ветви — switch (Definition.VariableType)
104       Операция — #define UE_CAMERA_VARIABLE_FOR_TYPE(ValueType, ValueName)\ case ECameraVariableType::ValueName:\ PropertyTypeObject = F##ValueName##CameraParameter::StaticStruct();\ break;
108       Вызывает UE_CAMERA_VARIABLE_FOR_ALL_TYPES()
109       Операция — #undef UE_CAMERA_VARIABLE_FOR_TYPE
110       Ветка ECameraVariableType::BlendableStruct
111         Записывает в PropertyTypeObject значение Definition.BlendableStructType
112         Записывает в PropertyFlags значение CPF_Interp
113         Выходит из ближайшего цикла или switch — break;
114       Ветка default
115         Вызывает ensure(false)
116         Выходит из ближайшего цикла или switch — break;
119   Иначе
119     Если (Definition.ParameterType == ECameraObjectInterfaceParameterType::Data)
121       Записывает в PropertyTypeObject значение Definition.DataTypeObject
123       Выбор ветви — switch (Definition.DataType)
125         Ветка ECameraContextDataType::Name
126           Записывает в PropertyType значение EPropertyBagPropertyType::Name
127           Записывает в PropertyFlags значение CPF_Interp
128           Выходит из ближайшего цикла или switch — break;
129         Ветка ECameraContextDataType::String
130           Записывает в PropertyType значение EPropertyBagPropertyType::String
131           Записывает в PropertyFlags значение CPF_Interp
132           Выходит из ближайшего цикла или switch — break;
133         Ветка ECameraContextDataType::Enum
134           Записывает в PropertyType значение EPropertyBagPropertyType::Enum
135           Вызывает ensure(PropertyTypeObject && PropertyTypeObject->IsA<UEnum>())
136           Записывает в PropertyFlags значение CPF_Interp
137           Выходит из ближайшего цикла или switch — break;
138         Ветка ECameraContextDataType::Struct
139           Записывает в PropertyType значение EPropertyBagPropertyType::Struct
140           Вызывает ensure(PropertyTypeObject && PropertyTypeObject->IsA<UScriptStruct>())
141           Выходит из ближайшего цикла или switch — break;
142         Ветка ECameraContextDataType::Object
143           Записывает в PropertyType значение EPropertyBagPropertyType::Object
144           Записывает в PropertyFlags значение CPF_Interp
145           Выходит из ближайшего цикла или switch — break;
146         Ветка ECameraContextDataType::Class
147           Записывает в PropertyType значение EPropertyBagPropertyType::Class
148           Записывает в PropertyFlags значение CPF_Interp
149           Выходит из ближайшего цикла или switch — break;
150         Ветка default
151           Записывает в bIsValidProperty значение false
152           Выходит из ближайшего цикла или switch — break;
155       Выбор ветви — switch (Definition.DataContainerType)
157         Ветка ECameraContextDataContainerType::Array
158           Записывает в ContainerType значение EPropertyBagContainerType::Array
159           Выходит из ближайшего цикла или switch — break;
162     Иначе
164       Записывает в bIsValidProperty значение false
167   Если (ensure(bIsValidProperty))
169     Объявляет — FPropertyBagPropertyDesc NewProperty(Definition.ParameterName, ContainerType, PropertyType, PropertyTypeObject);
171     Записывает в NewProperty.ID значение Definition.ParameterGuid
172     Ветка препроцессора — #if UE_VERSION_NEWER_THAN_OR_EQUAL(5,6,0)
173       Обновляет NewProperty.PropertyFlags операцией |= с PropertyFlags
174       Если (!Definition.bIsVisible)
176         Обновляет NewProperty.PropertyFlags операцией &= с ~CPF_Edit
180     Вызывает OutProperties.Add(NewProperty)
```

<a id="sym-103970"></a>

## UE::Cameras::FCameraObjectInterfaceParameterBuilder::SetDefaultParameterValue

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Build/CameraObjectInterfaceParameterBuilder.cpp, строка 185 · function

```
bool UE::Cameras::FCameraObjectInterfaceParameterBuilder::SetDefaultParameterValue(UBaseCameraObject * CameraObject,const FCameraObjectInterfaceParameterDefinition & ParameterDefinition,UCameraNode * TargetNode,FName TargetPropertyName,bool bAddParameterIfMissing)
```

AST с фрагментами · строки 185–412

```
187 Если (!ensure(CameraObject && TargetNode && TargetPropertyName != NAME_None))
189   Возвращает false
193 Объявляет — const void* RawSourceValuePtr = nullptr;
196 Если (ICustomCameraNodeParameterProvider* CustomParameterProvider = Cast<ICustomCameraNodeParameterProvider>(TargetNode))
198   Объявляет — FCameraNodeParameterInfos CustomParameters;
199   Вызывает CustomParameterProvider->GetCustomCameraNodeParameters(CustomParameters)
201   Объявляет — FCameraNodeBlendableParameterInfo* CustomBlendableParameter = CustomParameters.BlendableParameters.FindByPredicate( [TargetPropertyName](FCameraNodeBlendableParameterInfo& CustomParameter) { return CustomParameter.ParameterName == TargetPropertyName; });
207   Если (CustomBlendableParameter)
209     Записывает в RawSourceValuePtr значение CustomBlendableParameter->DefaultValue
210     Переходит к метке — goto DoneSearchingRawSourceValuePtr;
213   Объявляет — FCameraNodeDataParameterInfo* CustomDataParameter = CustomParameters.DataParameters.FindByPredicate( [TargetPropertyName](FCameraNodeDataParameterInfo& CustomParameter) { return CustomParameter.ParameterName == TargetPropertyName; });
219   Если (CustomDataParameter)
221     Записывает в RawSourceValuePtr значение CustomDataParameter->DefaultValue
222     Переходит к метке — goto DoneSearchingRawSourceValuePtr;
229 Если (!RawSourceValuePtr)
231   Объявляет — const UClass* TargetClass = TargetNode->GetClass();
232   Объявляет — FProperty* TargetProperty = TargetClass->FindPropertyByName(TargetPropertyName);
233   Объявляет — FStructProperty* StructProperty = CastField<FStructProperty>(TargetProperty);
234   Если (StructProperty && ParameterDefinition.ParameterType == ECameraObjectInterfaceParameterType::Blendable)
236     Выбор ветви — switch (ParameterDefinition.VariableType)
238       Операция — #define UE_CAMERA_VARIABLE_FOR_TYPE(ValueType, ValueName)\ case ECameraVariableType::ValueName:\ {\ using CameraParameterType = F##ValueName##CameraParameter;\ using CameraVariableReferenceType = F##ValueName##CameraVariableReference;\ if (StructProperty->Struct == CameraParameterType::StaticStruct())\ {\ CameraParameterType* CameraParameterPtr = StructProperty->ContainerPtrToValuePtr<CameraParameterType>(TargetNode);\ RawSourceValuePtr = static_cast<void*>(&CameraParameterPtr->Value);\ }\ else if (StructProperty->Struct == CameraVariableReferenceType::StaticStruct())\ {\ CameraVariableReferenceType* VariableReferencePtr = StructProperty->ContainerPtrToValuePtr<CameraVariableReferenceType>(TargetNode);\ RawSourceValuePtr = VariableReferencePtr->Variable ? VariableReferencePtr->Variable->GetDefaultValuePtr() : nullptr;\ }\ }\ break;
255       Вызывает UE_CAMERA_VARIABLE_FOR_ALL_TYPES()
256       Операция — #undef UE_CAMERA_VARIABLE_FOR_TYPE
257       Ветка ECameraVariableType::BlendableStruct
259         Записывает в RawSourceValuePtr значение StructProperty->ContainerPtrToValuePtr<void>(TargetNode)
261         Выходит из ближайшего цикла или switch — break;
264   Иначе
264     Если (ParameterDefinition.ParameterType == ECameraObjectInterfaceParameterType::Data)
266       Записывает в RawSourceValuePtr значение TargetProperty->ContainerPtrToValuePtr<void>(TargetNode)
270 Операция — DoneSearchingRawSourceValuePtr: if (!RawSourceValuePtr) { return false; }
280 Объявляет — FInstancedPropertyBag& DefaultParameters = CameraObject->DefaultParameters;
281 Объявляет — const UPropertyBag* PropertyBagStruct = DefaultParameters.GetPropertyBagStruct();
282 Если (!PropertyBagStruct)
284   Если (!bAddParameterIfMissing)
286     Возвращает false
291 Объявляет — const FPropertyBagPropertyDesc* PropertyDesc = PropertyBagStruct ? PropertyBagStruct->FindPropertyDescByID(ParameterDefinition.ParameterGuid) : nullptr;
294 Если (!PropertyDesc)
296   Если (!bAddParameterIfMissing)
298     Возвращает false
301   Объявляет — TArray<FPropertyBagPropertyDesc> NewProperties;
302   Объявляет — TConstArrayView<FCameraObjectInterfaceParameterDefinition> NewParameterDefinitions = MakeConstArrayView(&ParameterDefinition, 1);
303   Вызывает AppendDefaultParameterProperties(NewParameterDefinitions, NewProperties)
304   Объявляет — const EPropertyBagAlterationResult Result = DefaultParameters.AddProperties(NewProperties, false);
305   Если (!ensure(Result == EPropertyBagAlterationResult::Success))
307     Возвращает false
311   Записывает в PropertyBagStruct значение DefaultParameters.GetPropertyBagStruct()
312   Записывает в PropertyDesc значение PropertyBagStruct->FindPropertyDescByID(ParameterDefinition.ParameterGuid)
315 Если (!ensure(PropertyDesc && PropertyDesc->CachedProperty))
317   Возвращает false
320 Объявляет — uint8* PropertyBagValue = DefaultParameters.GetMutableValue().GetMemory();
321 Если (!ensure(PropertyBagValue && PropertyBagStruct))
323   Возвращает false
328 Объявляет — bool bSuccess = true;
329 Если (ParameterDefinition.ParameterType == ECameraObjectInterfaceParameterType::Blendable)
331   Объявляет — const FStructProperty* DefaultParameterProperty = CastField<FStructProperty>(PropertyDesc->CachedProperty);
332   Если (!ensure(DefaultParameterProperty))
334     Возвращает false
337   Выбор ветви — switch (ParameterDefinition.VariableType)
339     Операция — #define UE_CAMERA_VARIABLE_FOR_TYPE(ValueType, ValueName)\ case ECameraVariableType::ValueName:\ {\ using CameraParameterType = F##ValueName##CameraParameter;\ if (ensure(DefaultParameterProperty->Struct == CameraParameterType::StaticStruct()))\ {\ const ValueType* SourceValuePtr = reinterpret_cast<const ValueType*>(RawSourceValuePtr);\ CameraParameterType* DestinationParameter = DefaultParameterProperty->ContainerPtrToValuePtr<CameraParameterType>(PropertyBagValue);\ DestinationParameter->Value = *SourceValuePtr;\ }\ }\ break;
351     Вызывает UE_CAMERA_VARIABLE_FOR_ALL_TYPES()
352     Операция — #undef UE_CAMERA_VARIABLE_FOR_TYPE
353     Ветка ECameraVariableType::BlendableStruct
354       Если (ensure(DefaultParameterProperty->Struct == ParameterDefinition.BlendableStructType))
356         Объявляет — void* RawDestinationValuePtr = DefaultParameterProperty->ContainerPtrToValuePtr<void>(PropertyBagValue);
357         Вызывает ParameterDefinition.BlendableStructType->CopyScriptStruct(RawDestinationValuePtr, RawSourceValuePtr)
359       Выходит из ближайшего цикла или switch — break;
360     Ветка default
361       Вызывает ensureMsgf(false, TEXT("Unsupported or unknown variable type!"))
362       Записывает в bSuccess значение false
363       Выходит из ближайшего цикла или switch — break;
366 Иначе
366   Если (ParameterDefinition.ParameterType == ECameraObjectInterfaceParameterType::Data)
368     Если (ParameterDefinition.DataContainerType == ECameraContextDataContainerType::None)
370       Объявляет — void* RawDestinationValuePtr = PropertyDesc->CachedProperty->ContainerPtrToValuePtr<void>(PropertyBagValue);
371       Если (!ensure(RawDestinationValuePtr))
373         Возвращает false
376       Выбор ветви — switch (ParameterDefinition.DataType)
378         Ветка ECameraContextDataType::Name
379           Записывает в *((FName*)RawDestinationValuePtr) значение *((FName*)RawSourceValuePtr)
380           Выходит из ближайшего цикла или switch — break;
381         Ветка ECameraContextDataType::String
382           Записывает в *((FString*)RawDestinationValuePtr) значение *((FString*)RawSourceValuePtr)
383           Выходит из ближайшего цикла или switch — break;
384         Ветка ECameraContextDataType::Enum
385           Записывает в *((uint8*)RawDestinationValuePtr) значение *((uint8*)RawSourceValuePtr)
386           Выходит из ближайшего цикла или switch — break;
387         Ветка ECameraContextDataType::Struct
389           Объявляет — const UScriptStruct* StructType = CastChecked<const UScriptStruct>(ParameterDefinition.DataTypeObject);
390           Вызывает StructType->CopyScriptStruct(RawDestinationValuePtr, RawSourceValuePtr)
392           Выходит из ближайшего цикла или switch — break;
393         Ветка ECameraContextDataType::Object
394           Записывает в *((FObjectPtr*)RawDestinationValuePtr) значение *((FObjectPtr*)RawSourceValuePtr)
395           Выходит из ближайшего цикла или switch — break;
396         Ветка ECameraContextDataType::Class
397           Записывает в *((FObjectPtr*)RawDestinationValuePtr) значение *((FObjectPtr*)RawSourceValuePtr)
398           Выходит из ближайшего цикла или switch — break;
399         Ветка default
400           Вызывает ensureMsgf(false, TEXT("Unsupported or unknown data type!"))
401           Записывает в bSuccess значение false
402           Выходит из ближайшего цикла или switch — break;
405     Иначе
405       Если (ParameterDefinition.DataContainerType == ECameraContextDataContainerType::Array)
411 Возвращает bSuccess
```

<a id="sym-103971"></a>

## UE::Cameras::FCameraObjectInterfaceParameterBuilder::SetDefaultParameterValue::__anona1b9a5aa0102

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Build/CameraObjectInterfaceParameterBuilder.cpp, строка 204 · function

```
UE::Cameras::FCameraObjectInterfaceParameterBuilder::SetDefaultParameterValue::__anona1b9a5aa0102(FCameraNodeBlendableParameterInfo& CustomParameter)
```

Лямбда AST · строки 204–206

```
203 Захват лямбды — [TargetPropertyName]
205 Возвращает CustomParameter.ParameterName == TargetPropertyName
```

<a id="sym-103972"></a>

## UE::Cameras::FCameraObjectInterfaceParameterBuilder::SetDefaultParameterValue::__anona1b9a5aa0202

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Build/CameraObjectInterfaceParameterBuilder.cpp, строка 216 · function

```
UE::Cameras::FCameraObjectInterfaceParameterBuilder::SetDefaultParameterValue::__anona1b9a5aa0202(FCameraNodeDataParameterInfo& CustomParameter)
```

Лямбда AST · строки 216–218

```
215 Захват лямбды — [TargetPropertyName]
217 Возвращает CustomParameter.ParameterName == TargetPropertyName
```

<a id="sym-103973"></a>

## UE::Cameras::FCameraObjectInterfaceParameterBuilder::FixUpDefaultParameterProperties

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Build/CameraObjectInterfaceParameterBuilder.cpp, строка 414 · function

```
void UE::Cameras::FCameraObjectInterfaceParameterBuilder::FixUpDefaultParameterProperties(TConstArrayView<FCameraObjectInterfaceParameterDefinition> ParameterDefinitions,FInstancedPropertyBag & InOutPropertyBag)
```

AST · строки 414–476

```
416 Объявляет — const UPropertyBag* PropertyBag = InOutPropertyBag.GetPropertyBagStruct();
417 Если (!PropertyBag)
419   Завершает вызов без значения
432 Объявляет — bool bFixedAny = false;
433 Объявляет — TArray<FPropertyBagPropertyDesc> FixedPropertyDescs(PropertyBag->GetPropertyDescs());
435 Перебор — for (const FCameraObjectInterfaceParameterDefinition& Definition : ParameterDefinitions)
437   Объявляет — FPropertyBagPropertyDesc* PropertyDesc = FixedPropertyDescs.FindByPredicate( [&Definition](FPropertyBagPropertyDesc& Item) { return Definition.ParameterGuid == Item.ID; });
442   Если (!PropertyDesc)
444     Переходит к следующей итерации — continue;
448   Объявляет — bool bFixPropertyDesc = false;
449   Если (Definition.ParameterType == ECameraObjectInterfaceParameterType::Blendable)
451     Записывает в bFixPropertyDesc значение (Definition.VariableType == ECameraVariableType::BlendableStruct)
453   Иначе
453     Если (Definition.ParameterType == ECameraObjectInterfaceParameterType::Data)
455       Записывает в bFixPropertyDesc значение (Definition.DataType != ECameraContextDataType::Struct)
457   Если (bFixPropertyDesc)
459     Обновляет bFixedAny операцией |= с ((PropertyDesc->PropertyFlags & CPF_Interp) == 0)
460     Обновляет PropertyDesc->PropertyFlags операцией |= с CPF_Interp
464   Если (!Definition.bIsVisible)
466     Записывает в bFixedAny значение true
467     Обновляет PropertyDesc->PropertyFlags операцией &= с ~CPF_Edit
471 Если (bFixedAny)
473   Объявляет — const UPropertyBag* FixedPropertyBag = UPropertyBag::GetOrCreateFromDescs(FixedPropertyDescs);
474   Вызывает InOutPropertyBag.MigrateToNewBagStruct(FixedPropertyBag)
```

<a id="sym-103974"></a>

## UE::Cameras::FCameraObjectInterfaceParameterBuilder::FixUpDefaultParameterProperties::__anona1b9a5aa0302

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Build/CameraObjectInterfaceParameterBuilder.cpp, строка 439 · function

```
UE::Cameras::FCameraObjectInterfaceParameterBuilder::FixUpDefaultParameterProperties::__anona1b9a5aa0302(FPropertyBagPropertyDesc& Item)
```

Лямбда AST · строки 439–441

```
438 Захват лямбды — [&Definition]
440 Возвращает Definition.ParameterGuid == Item.ID
```

<a id="sym-103975"></a>

## UE::Cameras::FCameraRigAssetBuilder::FCameraRigAssetBuilder

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Build/CameraRigAssetBuilder.cpp, строка 16 · function

```
UE::Cameras::FCameraRigAssetBuilder::FCameraRigAssetBuilder(FCameraBuildContext & InBuildContext)
```

AST · строки 16–19

```
17 Инициализирует — : BuildContext(InBuildContext)
18 Пустое тело функции.
```

<a id="sym-103976"></a>

## UE::Cameras::FCameraRigAssetBuilder::BuildCameraRig

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Build/CameraRigAssetBuilder.cpp, строка 21 · function

```
void UE::Cameras::FCameraRigAssetBuilder::BuildCameraRig(UCameraRigAsset * InCameraRig)
```

AST · строки 21–42

```
23 Если (!ensure(InCameraRig))
25   Завершает вызов без значения
28 Записывает в CameraRig значение InCameraRig
30 Вызывает BuildContext.BuildLog.SetLoggingPrefix(CameraRig->GetPathName() + TEXT(": "))
32 Вызывает BuildCameraRigImpl()
34 Вызывает CameraRig->EventHandlers.Notify(&ICameraRigAssetEventHandler::OnCameraRigBuilt, CameraRig)
36 Вызывает BuildContext.BuildLog.SetLoggingPrefix(FString())
37 Вызывает UpdateBuildStatus()
39 Вызывает FGameplayCamerasDelegates::OnCameraRigAssetBuilt().Broadcast(CameraRig)
41 Записывает в CameraRig значение nullptr
```

<a id="sym-103977"></a>

## UE::Cameras::FCameraRigAssetBuilder::BuildCameraRigImpl

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Build/CameraRigAssetBuilder.cpp, строка 44 · function

```
void UE::Cameras::FCameraRigAssetBuilder::BuildCameraRigImpl()
```

AST · строки 44–56

```
46 Объявляет — FCameraNodeHierarchyBuilder NodeBuilder(BuildContext, CameraRig);
47 Вызывает NodeBuilder.PreBuild()
49 Объявляет — FCameraObjectInterfaceBuilder InterfaceBuilder(BuildContext);
50 Вызывает InterfaceBuilder.BuildInterface(CameraRig, NodeBuilder.GetHierarchy(), true)
52 Вызывает NodeBuilder.Build()
54 Объявляет — FCameraObjectInterfaceParameterBuilder ParameterBuilder;
55 Вызывает ParameterBuilder.BuildParameters(CameraRig)
```

<a id="sym-103978"></a>

## UE::Cameras::FCameraRigAssetBuilder::UpdateBuildStatus

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Build/CameraRigAssetBuilder.cpp, строка 58 · function

```
void UE::Cameras::FCameraRigAssetBuilder::UpdateBuildStatus()
```

AST · строки 58–72

```
60 Объявляет — ECameraBuildStatus BuildStatus = ECameraBuildStatus::Clean;
61 Если (BuildContext.BuildLog.HasErrors())
63   Записывает в BuildStatus значение ECameraBuildStatus::WithErrors
65 Иначе
65   Если (BuildContext.BuildLog.HasWarnings())
67     Записывает в BuildStatus значение ECameraBuildStatus::CleanWithWarnings
71 Записывает в CameraRig->BuildStatus значение BuildStatus
```

<a id="sym-103979"></a>

## UE::Cameras::FCameraShakeAssetBuilder::FCameraShakeAssetBuilder

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Build/CameraShakeAssetBuilder.cpp, строка 16 · function

```
UE::Cameras::FCameraShakeAssetBuilder::FCameraShakeAssetBuilder(FCameraBuildContext & InBuildContext)
```

AST · строки 16–19

```
17 Инициализирует — : BuildContext(InBuildContext)
18 Пустое тело функции.
```

<a id="sym-103980"></a>

## UE::Cameras::FCameraShakeAssetBuilder::BuildCameraShake

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Build/CameraShakeAssetBuilder.cpp, строка 21 · function

```
void UE::Cameras::FCameraShakeAssetBuilder::BuildCameraShake(UCameraShakeAsset * InCameraShake)
```

AST · строки 21–40

```
23 Если (!ensure(InCameraShake))
25   Завершает вызов без значения
28 Записывает в CameraShake значение InCameraShake
30 Вызывает BuildContext.BuildLog.SetLoggingPrefix(CameraShake->GetPathName() + TEXT(": "))
32 Вызывает BuildCameraShakeImpl()
34 Вызывает BuildContext.BuildLog.SetLoggingPrefix(FString())
35 Вызывает UpdateBuildStatus()
37 Вызывает FGameplayCamerasDelegates::OnCameraShakeAssetBuilt().Broadcast(CameraShake)
39 Записывает в CameraShake значение nullptr
```

<a id="sym-103981"></a>

## UE::Cameras::FCameraShakeAssetBuilder::BuildCameraShakeImpl

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Build/CameraShakeAssetBuilder.cpp, строка 42 · function

```
void UE::Cameras::FCameraShakeAssetBuilder::BuildCameraShakeImpl()
```

AST · строки 42–54

```
44 Объявляет — FCameraNodeHierarchyBuilder NodeBuilder(BuildContext, CameraShake);
45 Вызывает NodeBuilder.PreBuild()
47 Объявляет — FCameraObjectInterfaceBuilder InterfaceBuilder(BuildContext);
48 Вызывает InterfaceBuilder.BuildInterface(CameraShake, NodeBuilder.GetHierarchy(), true)
50 Вызывает NodeBuilder.Build()
52 Объявляет — FCameraObjectInterfaceParameterBuilder ParameterBuilder;
53 Вызывает ParameterBuilder.BuildParameters(CameraShake)
```

<a id="sym-103982"></a>

## UE::Cameras::FCameraShakeAssetBuilder::UpdateBuildStatus

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Build/CameraShakeAssetBuilder.cpp, строка 56 · function

```
void UE::Cameras::FCameraShakeAssetBuilder::UpdateBuildStatus()
```

AST · строки 56–70

```
58 Объявляет — ECameraBuildStatus BuildStatus = ECameraBuildStatus::Clean;
59 Если (BuildContext.BuildLog.HasErrors())
61   Записывает в BuildStatus значение ECameraBuildStatus::WithErrors
63 Иначе
63   Если (BuildContext.BuildLog.HasWarnings())
65     Записывает в BuildStatus значение ECameraBuildStatus::CleanWithWarnings
69 Записывает в CameraShake->BuildStatus значение BuildStatus
```

<a id="sym-103983"></a>

## FPostProcessUtils::OverridePostProcessSettings

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Compat/PostProcessUtils.cpp, строка 9 · function

```
bool FPostProcessUtils::OverridePostProcessSettings(FPostProcessSettings & ThisFrom,const FPostProcessSettings & OtherTo)
```

AST с фрагментами · строки 9–281

```
11 Объявляет — bool bAnyOverwritten = false;
13 Операция — #define UE_SET_PP(Name)\ if (OtherTo.bOverride_##Name)\ {\ ThisFrom.bOverride_##Name = true;\ ThisFrom.Name = OtherTo.Name;\ bAnyOverwritten = true;\ }
22 Вызывает UE_SET_PP(TemperatureType)
23 Вызывает UE_SET_PP(WhiteTemp)
24 Вызывает UE_SET_PP(WhiteTint)
26 Вызывает UE_SET_PP(ColorSaturation)
27 Вызывает UE_SET_PP(ColorContrast)
28 Вызывает UE_SET_PP(ColorGamma)
29 Вызывает UE_SET_PP(ColorGain)
30 Вызывает UE_SET_PP(ColorOffset)
32 Вызывает UE_SET_PP(ColorSaturationShadows)
33 Вызывает UE_SET_PP(ColorContrastShadows)
34 Вызывает UE_SET_PP(ColorGammaShadows)
35 Вызывает UE_SET_PP(ColorGainShadows)
36 Вызывает UE_SET_PP(ColorOffsetShadows)
38 Вызывает UE_SET_PP(ColorSaturationMidtones)
39 Вызывает UE_SET_PP(ColorContrastMidtones)
40 Вызывает UE_SET_PP(ColorGammaMidtones)
41 Вызывает UE_SET_PP(ColorGainMidtones)
42 Вызывает UE_SET_PP(ColorOffsetMidtones)
44 Вызывает UE_SET_PP(ColorSaturationHighlights)
45 Вызывает UE_SET_PP(ColorContrastHighlights)
46 Вызывает UE_SET_PP(ColorGammaHighlights)
47 Вызывает UE_SET_PP(ColorGainHighlights)
48 Вызывает UE_SET_PP(ColorOffsetHighlights)
50 Вызывает UE_SET_PP(ColorCorrectionShadowsMax)
51 Вызывает UE_SET_PP(ColorCorrectionHighlightsMin)
52 Вызывает UE_SET_PP(ColorCorrectionHighlightsMax)
54 Вызывает UE_SET_PP(BlueCorrection)
55 Вызывает UE_SET_PP(ExpandGamut)
56 Вызывает UE_SET_PP(ToneCurveAmount)
58 Вызывает UE_SET_PP(FilmSlope)
59 Вызывает UE_SET_PP(FilmToe)
60 Вызывает UE_SET_PP(FilmShoulder)
61 Вызывает UE_SET_PP(FilmBlackClip)
62 Вызывает UE_SET_PP(FilmWhiteClip)
64 Вызывает UE_SET_PP(SceneColorTint)
65 Вызывает UE_SET_PP(SceneFringeIntensity)
66 Вызывает UE_SET_PP(ChromaticAberrationStartOffset)
67 Вызывает UE_SET_PP(BloomIntensity)
68 Вызывает UE_SET_PP(BloomGaussianIntensity)
69 Вызывает UE_SET_PP(BloomThreshold)
70 Вызывает UE_SET_PP(Bloom1Tint)
71 Вызывает UE_SET_PP(BloomSizeScale)
72 Вызывает UE_SET_PP(Bloom1Size)
73 Вызывает UE_SET_PP(Bloom2Tint)
74 Вызывает UE_SET_PP(Bloom2Size)
75 Вызывает UE_SET_PP(Bloom3Tint)
76 Вызывает UE_SET_PP(Bloom3Size)
77 Вызывает UE_SET_PP(Bloom4Tint)
78 Вызывает UE_SET_PP(Bloom4Size)
79 Вызывает UE_SET_PP(Bloom5Tint)
80 Вызывает UE_SET_PP(Bloom5Size)
81 Вызывает UE_SET_PP(Bloom6Tint)
82 Вызывает UE_SET_PP(Bloom6Size)
83 Вызывает UE_SET_PP(BloomDirtMaskIntensity)
84 Вызывает UE_SET_PP(BloomDirtMaskTint)
85 Вызывает UE_SET_PP(BloomConvolutionIntensity)
86 Вызывает UE_SET_PP(BloomConvolutionScatterDispersion)
87 Вызывает UE_SET_PP(BloomConvolutionSize)
88 Вызывает UE_SET_PP(BloomConvolutionCenterUV)
89 Вызывает UE_SET_PP(BloomConvolutionPreFilterMin)
90 Вызывает UE_SET_PP(BloomConvolutionPreFilterMax)
91 Вызывает UE_SET_PP(BloomConvolutionPreFilterMult)
92 Вызывает UE_SET_PP(AmbientCubemapIntensity)
93 Вызывает UE_SET_PP(AmbientCubemapTint)
94 Вызывает UE_SET_PP(CameraShutterSpeed)
95 Вызывает UE_SET_PP(CameraISO)
96 Вызывает UE_SET_PP(AutoExposureLowPercent)
97 Вызывает UE_SET_PP(AutoExposureHighPercent)
98 Вызывает UE_SET_PP(AutoExposureMinBrightness)
99 Вызывает UE_SET_PP(AutoExposureMaxBrightness)
100 Вызывает UE_SET_PP(AutoExposureSpeedUp)
101 Вызывает UE_SET_PP(AutoExposureSpeedDown)
102 Вызывает UE_SET_PP(AutoExposureBias)
103 Вызывает UE_SET_PP(HistogramLogMin)
104 Вызывает UE_SET_PP(HistogramLogMax)
105 Вызывает UE_SET_PP(LocalExposureMethod)
106 Вызывает UE_SET_PP(LocalExposureContrastScale_DEPRECATED)
107 Вызывает UE_SET_PP(LocalExposureHighlightContrastScale)
108 Вызывает UE_SET_PP(LocalExposureShadowContrastScale)
109 Вызывает UE_SET_PP(LocalExposureHighlightThreshold)
110 Вызывает UE_SET_PP(LocalExposureShadowThreshold)
111 Вызывает UE_SET_PP(LocalExposureDetailStrength)
112 Вызывает UE_SET_PP(LocalExposureBlurredLuminanceBlend)
113 Вызывает UE_SET_PP(LocalExposureBlurredLuminanceKernelSizePercent)
114 Вызывает UE_SET_PP(LocalExposureMiddleGreyBias)
115 Вызывает UE_SET_PP(LensFlareIntensity)
116 Вызывает UE_SET_PP(LensFlareTint)
117 Вызывает UE_SET_PP(LensFlareBokehSize)
118 Вызывает UE_SET_PP(LensFlareThreshold)
119 Вызывает UE_SET_PP(VignetteIntensity)
120 Вызывает UE_SET_PP(VignetteType)
121 Вызывает UE_SET_PP(VignetteCenter)
122 Вызывает UE_SET_PP(VignetteColor)
123 Вызывает UE_SET_PP(VignetteSize)
124 Вызывает UE_SET_PP(VignetteSoftness)
125 Вызывает UE_SET_PP(VignetteTexture)
126 Вызывает UE_SET_PP(Sharpen)
127 Вызывает UE_SET_PP(FilmGrainIntensity)
128 Вызывает UE_SET_PP(FilmGrainIntensityShadows)
129 Вызывает UE_SET_PP(FilmGrainIntensityMidtones)
130 Вызывает UE_SET_PP(FilmGrainIntensityHighlights)
131 Вызывает UE_SET_PP(FilmGrainShadowsMax)
132 Вызывает UE_SET_PP(FilmGrainHighlightsMin)
133 Вызывает UE_SET_PP(FilmGrainHighlightsMax)
134 Вызывает UE_SET_PP(FilmGrainScale)
135 Вызывает UE_SET_PP(AmbientOcclusionIntensity)
136 Вызывает UE_SET_PP(AmbientOcclusionStaticFraction)
137 Вызывает UE_SET_PP(AmbientOcclusionRadius)
138 Вызывает UE_SET_PP(AmbientOcclusionFadeDistance)
139 Вызывает UE_SET_PP(AmbientOcclusionFadeRadius)
140 Вызывает UE_SET_PP(AmbientOcclusionDistance_DEPRECATED)
141 Вызывает UE_SET_PP(AmbientOcclusionPower)
142 Вызывает UE_SET_PP(AmbientOcclusionBias)
143 Вызывает UE_SET_PP(AmbientOcclusionQuality)
144 Вызывает UE_SET_PP(AmbientOcclusionMipBlend)
145 Вызывает UE_SET_PP(AmbientOcclusionMipScale)
146 Вызывает UE_SET_PP(AmbientOcclusionMipThreshold)
147 Вызывает UE_SET_PP(AmbientOcclusionTemporalBlendWeight)
148 Вызывает UE_SET_PP(IndirectLightingColor)
149 Вызывает UE_SET_PP(IndirectLightingIntensity)
150 Вызывает UE_SET_PP(DepthOfFieldEnabled)
151 Вызывает UE_SET_PP(DepthOfFieldFocalDistance)
152 Вызывает UE_SET_PP(DepthOfFieldFstop)
153 Вызывает UE_SET_PP(DepthOfFieldMinFstop)
154 Вызывает UE_SET_PP(DepthOfFieldSensorWidth)
155 Вызывает UE_SET_PP(DepthOfFieldSqueezeFactor)
156 Вызывает UE_SET_PP(DepthOfFieldDepthBlurRadius)
157 Вызывает UE_SET_PP(DepthOfFieldUseHairDepth)
158 Вызывает UE_SET_PP(DepthOfFieldDepthBlurAmount)
159 Вызывает UE_SET_PP(DepthOfFieldFocalRegion)
160 Вызывает UE_SET_PP(DepthOfFieldNearTransitionRegion)
161 Вызывает UE_SET_PP(DepthOfFieldFarTransitionRegion)
162 Вызывает UE_SET_PP(DepthOfFieldScale)
163 Вызывает UE_SET_PP(DepthOfFieldNearBlurSize)
164 Вызывает UE_SET_PP(DepthOfFieldFarBlurSize)
165 Вызывает UE_SET_PP(DepthOfFieldOcclusion)
166 Вызывает UE_SET_PP(DepthOfFieldSkyFocusDistance)
167 Вызывает UE_SET_PP(DepthOfFieldVignetteSize)
169 Вызывает UE_SET_PP(MotionBlurAmount)
170 Вызывает UE_SET_PP(MotionBlurMax)
171 Вызывает UE_SET_PP(MotionBlurPerObjectSize)
172 Вызывает UE_SET_PP(ScreenSpaceReflectionQuality)
173 Вызывает UE_SET_PP(ScreenSpaceReflectionIntensity)
174 Вызывает UE_SET_PP(ScreenSpaceReflectionMaxRoughness)
176 Вызывает UE_SET_PP(TranslucencyType)
177 Вызывает UE_SET_PP(RayTracingTranslucencyMaxRoughness)
178 Вызывает UE_SET_PP(RayTracingTranslucencyRefractionRays)
179 Вызывает UE_SET_PP(RayTracingTranslucencySamplesPerPixel)
180 Вызывает UE_SET_PP(RayTracingTranslucencyShadows)
181 Вызывает UE_SET_PP(RayTracingTranslucencyRefraction)
183 Вызывает UE_SET_PP(DynamicGlobalIlluminationMethod)
184 Вызывает UE_SET_PP(LumenSurfaceCacheResolution)
185 Вызывает UE_SET_PP(LumenSceneLightingQuality)
186 Вызывает UE_SET_PP(LumenSceneDetail)
187 Вызывает UE_SET_PP(LumenSceneViewDistance)
188 Вызывает UE_SET_PP(LumenSceneLightingUpdateSpeed)
189 Вызывает UE_SET_PP(LumenFinalGatherQuality)
190 Вызывает UE_SET_PP(LumenFinalGatherLightingUpdateSpeed)
191 Вызывает UE_SET_PP(LumenFinalGatherScreenTraces)
192 Вызывает UE_SET_PP(LumenMaxTraceDistance)
194 Вызывает UE_SET_PP(LumenDiffuseColorBoost)
195 Вызывает UE_SET_PP(LumenAmbientOcclusionIntensity)
196 Вызывает UE_SET_PP(LumenSkylightLeaking)
197 Вызывает UE_SET_PP(LumenFullSkylightLeakingDistance)
199 Вызывает UE_SET_PP(LumenRayLightingMode)
200 Вызывает UE_SET_PP(LumenReflectionsScreenTraces)
201 Вызывает UE_SET_PP(LumenFrontLayerTranslucencyReflections)
202 Вызывает UE_SET_PP(LumenMaxRoughnessToTraceReflections)
203 Вызывает UE_SET_PP(LumenMaxReflectionBounces)
204 Вызывает UE_SET_PP(LumenMaxRefractionBounces)
205 Вызывает UE_SET_PP(ReflectionMethod)
206 Вызывает UE_SET_PP(LumenReflectionQuality)
207 Вызывает UE_SET_PP(RayTracingAO)
208 Вызывает UE_SET_PP(RayTracingAOSamplesPerPixel)
209 Вызывает UE_SET_PP(RayTracingAOIntensity)
210 Вызывает UE_SET_PP(RayTracingAORadius)
212 Вызывает UE_SET_PP(PathTracingMaxBounces)
213 Вызывает UE_SET_PP(PathTracingSamplesPerPixel)
214 Вызывает UE_SET_PP(PathTracingMaxPathIntensity)
215 Вызывает UE_SET_PP(PathTracingEnableEmissiveMaterials)
216 Вызывает UE_SET_PP(PathTracingEnableReferenceDOF)
217 Вызывает UE_SET_PP(PathTracingEnableReferenceAtmosphere)
218 Вызывает UE_SET_PP(PathTracingEnableDenoiser)
219 Вызывает UE_SET_PP(PathTracingIncludeEmissive)
220 Вызывает UE_SET_PP(PathTracingIncludeDiffuse)
221 Вызывает UE_SET_PP(PathTracingIncludeIndirectDiffuse)
222 Вызывает UE_SET_PP(PathTracingIncludeSpecular)
223 Вызывает UE_SET_PP(PathTracingIncludeIndirectSpecular)
224 Вызывает UE_SET_PP(PathTracingIncludeVolume)
225 Вызывает UE_SET_PP(PathTracingIncludeIndirectVolume)
227 Вызывает UE_SET_PP(DepthOfFieldBladeCount)
230 Если (OtherTo.AmbientCubemap)
232   Записывает в ThisFrom.AmbientCubemap значение OtherTo.AmbientCubemap
233   Записывает в bAnyOverwritten значение true
236 Вызывает UE_SET_PP(ColorGradingIntensity)
237 Вызывает UE_SET_PP(ColorGradingLUT)
239 Вызывает UE_SET_PP(BloomDirtMask)
240 Вызывает UE_SET_PP(BloomMethod)
241 Вызывает UE_SET_PP(BloomConvolutionTexture)
242 Вызывает UE_SET_PP(FilmGrainTexture)
244 Вызывает UE_SET_PP(BloomConvolutionBufferScale)
246 Вызывает UE_SET_PP(AutoExposureBiasCurve)
247 Вызывает UE_SET_PP(AutoExposureMeterMask)
248 Вызывает UE_SET_PP(LocalExposureHighlightContrastCurve)
249 Вызывает UE_SET_PP(LocalExposureShadowContrastCurve)
250 Вызывает UE_SET_PP(LensFlareBokehShape)
252 Если (OtherTo.bOverride_LensFlareTints)
254   Цикл — for (uint32 i = 0; i < 8; ++i)
256     Записывает в ThisFrom.LensFlareTints[i] значение OtherTo.LensFlareTints[i]
258   Записывает в bAnyOverwritten значение true
261 Если (OtherTo.bOverride_MobileHQGaussian)
263   Записывает в ThisFrom.bMobileHQGaussian значение OtherTo.bMobileHQGaussian
264   Записывает в bAnyOverwritten значение true
267 Вызывает UE_SET_PP(AutoExposureMethod)
268 Вызывает UE_SET_PP(AmbientOcclusionRadiusInWS)
269 Вызывает UE_SET_PP(MotionBlurTargetFPS)
270 Вызывает UE_SET_PP(AutoExposureApplyPhysicalCameraExposure)
271 Вызывает UE_SET_PP(UserFlags)
274 Операция — #undef UE_SET_PP
277 Обновляет bAnyOverwritten операцией |= с (ThisFrom.WeightedBlendables.Array.Num() > 0 || OtherTo.WeightedBlendables.Array.Num() > 0)
278 Записывает в ThisFrom.WeightedBlendables значение OtherTo.WeightedBlendables
280 Возвращает bAnyOverwritten
```

<a id="sym-103984"></a>

## FPostProcessUtils::BlendPostProcessSettings

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Compat/PostProcessUtils.cpp, строка 283 · function

```
bool FPostProcessUtils::BlendPostProcessSettings(FPostProcessSettings & ThisFrom,const FPostProcessSettings & OtherTo,float BlendFactor)
```

AST с фрагментами · строки 283–610

```
285 Если (UNLIKELY(BlendFactor <= 0.f))
287   Возвращает false
290 Записывает в BlendFactor значение FMath::Clamp(BlendFactor, 0.f, 1.f)
291 Объявляет — const bool bShouldFlip = (BlendFactor >= 0.5f);
293 Объявляет — bool bAnyOverwritten = false;
295 Операция — #define UE_SET_PP(Name)\ if ((OtherTo.bOverride_##Name || ThisFrom.bOverride_##Name) && bShouldFlip)\ {\ ThisFrom.bOverride_##Name = true;\ ThisFrom.Name = OtherTo.Name;\ bAnyOverwritten = true;\ }
303 Операция — #define UE_LERP_PP(Name)\ if (OtherTo.bOverride_##Name || ThisFrom.bOverride_##Name)\ {\ ThisFrom.bOverride_##Name = true;\ ThisFrom.Name = FMath::Lerp(ThisFrom.Name, OtherTo.Name, BlendFactor);\ bAnyOverwritten = true;\ }
312 Вызывает UE_SET_PP(TemperatureType)
313 Вызывает UE_LERP_PP(WhiteTemp)
314 Вызывает UE_LERP_PP(WhiteTint)
316 Вызывает UE_LERP_PP(ColorSaturation)
317 Вызывает UE_LERP_PP(ColorContrast)
318 Вызывает UE_LERP_PP(ColorGamma)
319 Вызывает UE_LERP_PP(ColorGain)
320 Вызывает UE_LERP_PP(ColorOffset)
322 Вызывает UE_LERP_PP(ColorSaturationShadows)
323 Вызывает UE_LERP_PP(ColorContrastShadows)
324 Вызывает UE_LERP_PP(ColorGammaShadows)
325 Вызывает UE_LERP_PP(ColorGainShadows)
326 Вызывает UE_LERP_PP(ColorOffsetShadows)
328 Вызывает UE_LERP_PP(ColorSaturationMidtones)
329 Вызывает UE_LERP_PP(ColorContrastMidtones)
330 Вызывает UE_LERP_PP(ColorGammaMidtones)
331 Вызывает UE_LERP_PP(ColorGainMidtones)
332 Вызывает UE_LERP_PP(ColorOffsetMidtones)
334 Вызывает UE_LERP_PP(ColorSaturationHighlights)
335 Вызывает UE_LERP_PP(ColorContrastHighlights)
336 Вызывает UE_LERP_PP(ColorGammaHighlights)
337 Вызывает UE_LERP_PP(ColorGainHighlights)
338 Вызывает UE_LERP_PP(ColorOffsetHighlights)
340 Вызывает UE_LERP_PP(ColorCorrectionShadowsMax)
341 Вызывает UE_LERP_PP(ColorCorrectionHighlightsMin)
342 Вызывает UE_LERP_PP(ColorCorrectionHighlightsMax)
344 Вызывает UE_LERP_PP(BlueCorrection)
345 Вызывает UE_LERP_PP(ExpandGamut)
346 Вызывает UE_LERP_PP(ToneCurveAmount)
348 Вызывает UE_LERP_PP(FilmSlope)
349 Вызывает UE_LERP_PP(FilmToe)
350 Вызывает UE_LERP_PP(FilmShoulder)
351 Вызывает UE_LERP_PP(FilmBlackClip)
352 Вызывает UE_LERP_PP(FilmWhiteClip)
354 Вызывает UE_LERP_PP(SceneColorTint)
355 Вызывает UE_LERP_PP(SceneFringeIntensity)
356 Вызывает UE_LERP_PP(ChromaticAberrationStartOffset)
357 Вызывает UE_LERP_PP(BloomIntensity)
358 Вызывает UE_LERP_PP(BloomGaussianIntensity)
359 Вызывает UE_LERP_PP(BloomThreshold)
360 Вызывает UE_LERP_PP(Bloom1Tint)
361 Вызывает UE_LERP_PP(BloomSizeScale)
362 Вызывает UE_LERP_PP(Bloom1Size)
363 Вызывает UE_LERP_PP(Bloom2Tint)
364 Вызывает UE_LERP_PP(Bloom2Size)
365 Вызывает UE_LERP_PP(Bloom3Tint)
366 Вызывает UE_LERP_PP(Bloom3Size)
367 Вызывает UE_LERP_PP(Bloom4Tint)
368 Вызывает UE_LERP_PP(Bloom4Size)
369 Вызывает UE_LERP_PP(Bloom5Tint)
370 Вызывает UE_LERP_PP(Bloom5Size)
371 Вызывает UE_LERP_PP(Bloom6Tint)
372 Вызывает UE_LERP_PP(Bloom6Size)
373 Вызывает UE_LERP_PP(BloomDirtMaskIntensity)
374 Вызывает UE_LERP_PP(BloomDirtMaskTint)
375 Вызывает UE_LERP_PP(BloomConvolutionIntensity)
376 Вызывает UE_LERP_PP(BloomConvolutionScatterDispersion)
377 Вызывает UE_LERP_PP(BloomConvolutionSize)
378 Вызывает UE_LERP_PP(BloomConvolutionCenterUV)
379 Вызывает UE_LERP_PP(BloomConvolutionPreFilterMin)
380 Вызывает UE_LERP_PP(BloomConvolutionPreFilterMax)
381 Вызывает UE_LERP_PP(BloomConvolutionPreFilterMult)
382 Вызывает UE_LERP_PP(AmbientCubemapIntensity)
383 Вызывает UE_LERP_PP(AmbientCubemapTint)
384 Вызывает UE_LERP_PP(CameraShutterSpeed)
385 Вызывает UE_LERP_PP(CameraISO)
386 Вызывает UE_LERP_PP(AutoExposureLowPercent)
387 Вызывает UE_LERP_PP(AutoExposureHighPercent)
388 Вызывает UE_LERP_PP(AutoExposureMinBrightness)
389 Вызывает UE_LERP_PP(AutoExposureMaxBrightness)
390 Вызывает UE_LERP_PP(AutoExposureSpeedUp)
391 Вызывает UE_LERP_PP(AutoExposureSpeedDown)
392 Вызывает UE_LERP_PP(AutoExposureBias)
393 Вызывает UE_LERP_PP(HistogramLogMin)
394 Вызывает UE_LERP_PP(HistogramLogMax)
395 Вызывает UE_SET_PP(LocalExposureMethod)
396 Вызывает UE_LERP_PP(LocalExposureContrastScale_DEPRECATED)
397 Вызывает UE_LERP_PP(LocalExposureHighlightContrastScale)
398 Вызывает UE_LERP_PP(LocalExposureShadowContrastScale)
399 Вызывает UE_LERP_PP(LocalExposureHighlightThreshold)
400 Вызывает UE_LERP_PP(LocalExposureShadowThreshold)
401 Вызывает UE_LERP_PP(LocalExposureDetailStrength)
402 Вызывает UE_LERP_PP(LocalExposureBlurredLuminanceBlend)
403 Вызывает UE_LERP_PP(LocalExposureBlurredLuminanceKernelSizePercent)
404 Вызывает UE_LERP_PP(LocalExposureMiddleGreyBias)
405 Вызывает UE_LERP_PP(LensFlareIntensity)
406 Вызывает UE_LERP_PP(LensFlareTint)
407 Вызывает UE_LERP_PP(LensFlareBokehSize)
408 Вызывает UE_LERP_PP(LensFlareThreshold)
409 Вызывает UE_LERP_PP(VignetteIntensity)
410 Вызывает UE_SET_PP(VignetteType)
411 Вызывает UE_LERP_PP(VignetteCenter)
412 Вызывает UE_LERP_PP(VignetteColor)
413 Вызывает UE_LERP_PP(VignetteSize)
414 Вызывает UE_LERP_PP(VignetteSoftness)
415 Вызывает UE_SET_PP(VignetteTexture)
416 Вызывает UE_LERP_PP(Sharpen)
417 Вызывает UE_LERP_PP(FilmGrainIntensity)
418 Вызывает UE_LERP_PP(FilmGrainIntensityShadows)
419 Вызывает UE_LERP_PP(FilmGrainIntensityMidtones)
420 Вызывает UE_LERP_PP(FilmGrainIntensityHighlights)
421 Вызывает UE_LERP_PP(FilmGrainShadowsMax)
422 Вызывает UE_LERP_PP(FilmGrainHighlightsMin)
423 Вызывает UE_LERP_PP(FilmGrainHighlightsMax)
424 Вызывает UE_LERP_PP(FilmGrainScale)
425 Вызывает UE_LERP_PP(AmbientOcclusionIntensity)
426 Вызывает UE_LERP_PP(AmbientOcclusionStaticFraction)
427 Вызывает UE_LERP_PP(AmbientOcclusionRadius)
428 Вызывает UE_LERP_PP(AmbientOcclusionFadeDistance)
429 Вызывает UE_LERP_PP(AmbientOcclusionFadeRadius)
430 Вызывает UE_LERP_PP(AmbientOcclusionDistance_DEPRECATED)
431 Вызывает UE_LERP_PP(AmbientOcclusionPower)
432 Вызывает UE_LERP_PP(AmbientOcclusionBias)
433 Вызывает UE_LERP_PP(AmbientOcclusionQuality)
434 Вызывает UE_LERP_PP(AmbientOcclusionMipBlend)
435 Вызывает UE_LERP_PP(AmbientOcclusionMipScale)
436 Вызывает UE_LERP_PP(AmbientOcclusionMipThreshold)
437 Вызывает UE_LERP_PP(AmbientOcclusionTemporalBlendWeight)
438 Вызывает UE_LERP_PP(IndirectLightingColor)
439 Вызывает UE_LERP_PP(IndirectLightingIntensity)
441 Если (OtherTo.bOverride_DepthOfFieldFocalDistance)
443   Если (ThisFrom.DepthOfFieldFocalDistance == 0.0f || OtherTo.DepthOfFieldFocalDistance == 0.0f)
445     Записывает в ThisFrom.DepthOfFieldFocalDistance значение OtherTo.DepthOfFieldFocalDistance
447   Иначе
449     Записывает в ThisFrom.DepthOfFieldFocalDistance значение FMath::Lerp(ThisFrom.DepthOfFieldFocalDistance, OtherTo.DepthOfFieldFocalDistance, BlendFactor)
451   Записывает в bAnyOverwritten значение true
453 Вызывает UE_SET_PP(DepthOfFieldEnabled)
454 Вызывает UE_LERP_PP(DepthOfFieldFstop)
455 Вызывает UE_LERP_PP(DepthOfFieldMinFstop)
456 Вызывает UE_LERP_PP(DepthOfFieldSensorWidth)
457 Вызывает UE_LERP_PP(DepthOfFieldSqueezeFactor)
458 Вызывает UE_LERP_PP(DepthOfFieldDepthBlurRadius)
459 Вызывает UE_SET_PP(DepthOfFieldUseHairDepth)
460 Вызывает UE_LERP_PP(DepthOfFieldDepthBlurAmount)
461 Вызывает UE_LERP_PP(DepthOfFieldFocalRegion)
462 Вызывает UE_LERP_PP(DepthOfFieldNearTransitionRegion)
463 Вызывает UE_LERP_PP(DepthOfFieldFarTransitionRegion)
464 Вызывает UE_LERP_PP(DepthOfFieldScale)
465 Вызывает UE_LERP_PP(DepthOfFieldNearBlurSize)
466 Вызывает UE_LERP_PP(DepthOfFieldFarBlurSize)
467 Вызывает UE_LERP_PP(DepthOfFieldOcclusion)
468 Вызывает UE_LERP_PP(DepthOfFieldSkyFocusDistance)
469 Вызывает UE_LERP_PP(DepthOfFieldVignetteSize)
470 Вызывает UE_LERP_PP(MotionBlurAmount)
471 Вызывает UE_LERP_PP(MotionBlurMax)
472 Вызывает UE_LERP_PP(MotionBlurPerObjectSize)
473 Вызывает UE_LERP_PP(ScreenSpaceReflectionQuality)
474 Вызывает UE_LERP_PP(ScreenSpaceReflectionIntensity)
475 Вызывает UE_LERP_PP(ScreenSpaceReflectionMaxRoughness)
477 Вызывает UE_SET_PP(TranslucencyType)
478 Вызывает UE_SET_PP(RayTracingTranslucencyMaxRoughness)
479 Вызывает UE_SET_PP(RayTracingTranslucencyRefractionRays)
480 Вызывает UE_SET_PP(RayTracingTranslucencySamplesPerPixel)
481 Вызывает UE_SET_PP(RayTracingTranslucencyShadows)
482 Вызывает UE_SET_PP(RayTracingTranslucencyRefraction)
484 Вызывает UE_SET_PP(DynamicGlobalIlluminationMethod)
485 Вызывает UE_SET_PP(LumenSurfaceCacheResolution)
486 Вызывает UE_SET_PP(LumenSceneLightingQuality)
487 Вызывает UE_SET_PP(LumenSceneDetail)
488 Вызывает UE_SET_PP(LumenSceneViewDistance)
489 Вызывает UE_SET_PP(LumenSceneLightingUpdateSpeed)
490 Вызывает UE_SET_PP(LumenFinalGatherQuality)
491 Вызывает UE_SET_PP(LumenFinalGatherLightingUpdateSpeed)
492 Вызывает UE_SET_PP(LumenFinalGatherScreenTraces)
493 Вызывает UE_SET_PP(LumenMaxTraceDistance)
495 Вызывает UE_LERP_PP(LumenDiffuseColorBoost)
496 Вызывает UE_LERP_PP(LumenAmbientOcclusionIntensity)
497 Вызывает UE_LERP_PP(LumenSkylightLeaking)
498 Вызывает UE_LERP_PP(LumenFullSkylightLeakingDistance)
500 Вызывает UE_SET_PP(LumenRayLightingMode)
501 Вызывает UE_SET_PP(LumenReflectionsScreenTraces)
502 Вызывает UE_SET_PP(LumenFrontLayerTranslucencyReflections)
503 Вызывает UE_SET_PP(LumenMaxRoughnessToTraceReflections)
504 Вызывает UE_SET_PP(LumenMaxReflectionBounces)
505 Вызывает UE_SET_PP(LumenMaxRefractionBounces)
506 Вызывает UE_SET_PP(ReflectionMethod)
507 Вызывает UE_SET_PP(LumenReflectionQuality)
508 Вызывает UE_SET_PP(RayTracingAO)
509 Вызывает UE_SET_PP(RayTracingAOSamplesPerPixel)
510 Вызывает UE_SET_PP(RayTracingAOIntensity)
511 Вызывает UE_SET_PP(RayTracingAORadius)
513 Вызывает UE_SET_PP(PathTracingMaxBounces)
514 Вызывает UE_SET_PP(PathTracingSamplesPerPixel)
515 Вызывает UE_LERP_PP(PathTracingMaxPathIntensity)
516 Вызывает UE_SET_PP(PathTracingEnableEmissiveMaterials)
517 Вызывает UE_SET_PP(PathTracingEnableReferenceDOF)
518 Вызывает UE_SET_PP(PathTracingEnableReferenceAtmosphere)
519 Вызывает UE_SET_PP(PathTracingEnableDenoiser)
520 Вызывает UE_SET_PP(PathTracingIncludeEmissive)
521 Вызывает UE_SET_PP(PathTracingIncludeDiffuse)
522 Вызывает UE_SET_PP(PathTracingIncludeIndirectDiffuse)
523 Вызывает UE_SET_PP(PathTracingIncludeSpecular)
524 Вызывает UE_SET_PP(PathTracingIncludeIndirectSpecular)
525 Вызывает UE_SET_PP(PathTracingIncludeVolume)
526 Вызывает UE_SET_PP(PathTracingIncludeIndirectVolume)
528 Вызывает UE_SET_PP(DepthOfFieldBladeCount)
531 Если (bShouldFlip)
533   Записывает в ThisFrom.AmbientCubemap значение OtherTo.AmbientCubemap
534   Записывает в bAnyOverwritten значение true
538 Вызывает UE_LERP_PP(ColorGradingIntensity)
539 Вызывает UE_SET_PP(ColorGradingLUT)
541 Вызывает UE_SET_PP(BloomDirtMask)
542 Вызывает UE_SET_PP(BloomMethod)
543 Вызывает UE_SET_PP(BloomConvolutionTexture)
544 Вызывает UE_SET_PP(FilmGrainTexture)
547 Вызывает UE_SET_PP(BloomConvolutionBufferScale)
549 Вызывает UE_SET_PP(AutoExposureBiasCurve)
550 Вызывает UE_SET_PP(AutoExposureMeterMask)
551 Вызывает UE_SET_PP(LocalExposureHighlightContrastCurve)
552 Вызывает UE_SET_PP(LocalExposureShadowContrastCurve)
553 Вызывает UE_SET_PP(LensFlareBokehShape)
555 Если (OtherTo.bOverride_LensFlareTints)
557   Цикл — for (uint32 i = 0; i < 8; ++i)
559     Записывает в ThisFrom.LensFlareTints[i] значение FMath::Lerp(ThisFrom.LensFlareTints[i], OtherTo.LensFlareTints[i], BlendFactor)
561   Записывает в bAnyOverwritten значение true
564 Если (OtherTo.bOverride_MobileHQGaussian && bShouldFlip)
566   Записывает в ThisFrom.bMobileHQGaussian значение OtherTo.bMobileHQGaussian
567   Записывает в bAnyOverwritten значение true
570 Вызывает UE_SET_PP(AutoExposureMethod)
571 Вызывает UE_SET_PP(AmbientOcclusionRadiusInWS)
572 Вызывает UE_SET_PP(MotionBlurTargetFPS)
573 Вызывает UE_SET_PP(AutoExposureApplyPhysicalCameraExposure)
574 Вызывает UE_SET_PP(UserFlags)
577 Операция — #undef UE_SET_PP
578 Операция — #undef UE_LERP_PP
583 Обновляет bAnyOverwritten операцией |= с (ThisFrom.WeightedBlendables.Array.Num() > 0 || OtherTo.WeightedBlendables.Array.Num() > 0)
584 Перебор — for (FWeightedBlendable& ThisBlendable : ThisFrom.WeightedBlendables.Array)
586   Объявляет — const bool bFoundInOther = OtherTo.WeightedBlendables.Array.ContainsByPredicate( [&ThisBlendable](const FWeightedBlendable& OtherBlendable) { return ThisBlendable.Object == OtherBlendable.Object; });
591   Если (!bFoundInOther)
593     Обновляет ThisBlendable.Weight операцией *= с (1.0f - BlendFactor)
596 Перебор — for (const FWeightedBlendable& OtherBlendable : OtherTo.WeightedBlendables.Array)
598   Объявляет — const bool bFoundInThis = ThisFrom.WeightedBlendables.Array.ContainsByPredicate( [&OtherBlendable](FWeightedBlendable& ThisBlendable) { return ThisBlendable.Object == OtherBlendable.Object; });
603   Если (!bFoundInThis)
605     Вызывает ThisFrom.WeightedBlendables.Array.Emplace(OtherBlendable.Weight * BlendFactor, OtherBlendable.Object)
609 Возвращает bAnyOverwritten
```

<a id="sym-103985"></a>

## FPostProcessUtils::BlendPostProcessSettings::__anon8e35271b0102

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Compat/PostProcessUtils.cpp, строка 588 · function

```
FPostProcessUtils::BlendPostProcessSettings::__anon8e35271b0102(const FWeightedBlendable& OtherBlendable)
```

Лямбда AST · строки 588–590

```
587 Захват лямбды — [&ThisBlendable]
589 Возвращает ThisBlendable.Object == OtherBlendable.Object
```

<a id="sym-103986"></a>

## FPostProcessUtils::BlendPostProcessSettings::__anon8e35271b0202

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Compat/PostProcessUtils.cpp, строка 600 · function

```
FPostProcessUtils::BlendPostProcessSettings::__anon8e35271b0202(FWeightedBlendable& ThisBlendable)
```

Лямбда AST · строки 600–602

```
599 Захват лямбды — [&OtherBlendable]
601 Возвращает ThisBlendable.Object == OtherBlendable.Object
```

<a id="sym-103987"></a>

## FPostProcessUtils::OverridePostProcessSettings

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Compat/PostProcessUtils.h, строка 18 · prototype

```
bool FPostProcessUtils::OverridePostProcessSettings(FPostProcessSettings & ThisFrom,const FPostProcessSettings & OtherTo)
```

[Разбор связанной реализации](symbols-0104.md#sym-103983)

<a id="sym-103988"></a>

## FPostProcessUtils::BlendPostProcessSettings

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Compat/PostProcessUtils.h, строка 19 · prototype

```
bool FPostProcessUtils::BlendPostProcessSettings(FPostProcessSettings & ThisFrom,const FPostProcessSettings & OtherTo,float BlendFactor)
```

[Разбор связанной реализации](symbols-0104.md#sym-103984)

<a id="sym-103989"></a>

## FCameraObjectAllocationInfo::Append

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/BaseCameraObject.cpp, строка 13 · function

```
void FCameraObjectAllocationInfo::Append(const FCameraObjectAllocationInfo & OtherAllocationInfo)
```

AST с фрагментами · строки 13–24

```
15 Объявляет — const FCameraNodeEvaluatorAllocationInfo& OtherEvaluatorInfo(OtherAllocationInfo.EvaluatorInfo);
16 Записывает в EvaluatorInfo.MaxAlignof значение FMath::Max(EvaluatorInfo.MaxAlignof, OtherEvaluatorInfo.MaxAlignof)
17 Записывает в EvaluatorInfo.TotalSizeof значение Align(EvaluatorInfo.TotalSizeof, OtherEvaluatorInfo.MaxAlignof) + OtherEvaluatorInfo.TotalSizeof
19 Объявляет — const FCameraVariableTableAllocationInfo& OtherVariableTableInfo(OtherAllocationInfo.VariableTableInfo);
20 Вызывает VariableTableInfo.VariableDefinitions.Append(OtherVariableTableInfo.VariableDefinitions)
22 Объявляет — const FCameraContextDataTableAllocationInfo& OtherContextDataTableInfo(OtherAllocationInfo.ContextDataTableInfo);
23 Вызывает ContextDataTableInfo.DataDefinitions.Append(OtherContextDataTableInfo.DataDefinitions)
```

<a id="sym-103990"></a>

## FCameraObjectConnections::Add

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/BaseCameraObject.cpp, строка 26 · function

```
void FCameraObjectConnections::Add(UObject * InSource,FName InSourcePropertyName,UObject * InTarget,FName InTargetPropertyName)
```

AST · строки 26–34

```
28 Объявляет — FCameraObjectConnection NewConnection;
29 Записывает в NewConnection.Source значение InSource
30 Записывает в NewConnection.SourcePropertyName значение InSourcePropertyName
31 Записывает в NewConnection.Target значение InTarget
32 Записывает в NewConnection.TargetPropertyName значение InTargetPropertyName
33 Вызывает Connections.Add(NewConnection)
```

<a id="sym-103991"></a>

## FCameraObjectConnections::FindBySource

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/BaseCameraObject.cpp, строка 36 · function

```
FCameraObjectConnection * FCameraObjectConnections::FindBySource(UObject * InSource)
```

AST · строки 36–42

```
38 Возвращает Connections.FindByPredicate([InSource](FCameraObjectConnection& Item) { return Item.Source == InSource; })
```

<a id="sym-103992"></a>

## FCameraObjectConnections::FindBySource::__anon122075450102

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/BaseCameraObject.cpp, строка 39 · function

```
FCameraObjectConnections::FindBySource::__anon122075450102(FCameraObjectConnection& Item)
```

Лямбда AST · строки 39–41

```
38 Захват лямбды — [InSource]
40 Возвращает Item.Source == InSource
```

<a id="sym-103993"></a>

## FCameraObjectConnections::FindBySource

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/BaseCameraObject.cpp, строка 44 · function

```
FCameraObjectConnection * FCameraObjectConnections::FindBySource(UObject * InSource,FName InSourcePropertyName)
```

AST · строки 44–50

```
46 Возвращает Connections.FindByPredicate([InSource, InSourcePropertyName](FCameraObjectConnection& Item) { return Item.Source == InSource && Item.SourcePropertyName == InSourcePropertyName; })
```

<a id="sym-103994"></a>

## FCameraObjectConnections::FindBySource::__anon122075450202

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/BaseCameraObject.cpp, строка 47 · function

```
FCameraObjectConnections::FindBySource::__anon122075450202(FCameraObjectConnection& Item)
```

Лямбда AST · строки 47–49

```
46 Захват лямбды — [InSource, InSourcePropertyName]
48 Возвращает Item.Source == InSource && Item.SourcePropertyName == InSourcePropertyName
```

<a id="sym-103995"></a>

## FCameraObjectConnections::FindByTarget

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/BaseCameraObject.cpp, строка 52 · function

```
FCameraObjectConnection * FCameraObjectConnections::FindByTarget(UObject * InTarget)
```

AST · строки 52–58

```
54 Возвращает Connections.FindByPredicate([InTarget](FCameraObjectConnection& Item) { return Item.Target == InTarget; })
```

<a id="sym-103996"></a>

## FCameraObjectConnections::FindByTarget::__anon122075450302

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/BaseCameraObject.cpp, строка 55 · function

```
FCameraObjectConnections::FindByTarget::__anon122075450302(FCameraObjectConnection& Item)
```

Лямбда AST · строки 55–57

```
54 Захват лямбды — [InTarget]
56 Возвращает Item.Target == InTarget
```

<a id="sym-103997"></a>

## FCameraObjectConnections::FindByTarget

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/BaseCameraObject.cpp, строка 60 · function

```
FCameraObjectConnection * FCameraObjectConnections::FindByTarget(UObject * InTarget,FName InTargetPropertyName)
```

AST · строки 60–66

```
62 Возвращает Connections.FindByPredicate([InTarget, InTargetPropertyName](FCameraObjectConnection& Item) { return Item.Target == InTarget && Item.TargetPropertyName == InTargetPropertyName; })
```

<a id="sym-103998"></a>

## FCameraObjectConnections::FindByTarget::__anon122075450402

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/BaseCameraObject.cpp, строка 63 · function

```
FCameraObjectConnections::FindByTarget::__anon122075450402(FCameraObjectConnection& Item)
```

Лямбда AST · строки 63–65

```
62 Захват лямбды — [InTarget, InTargetPropertyName]
64 Возвращает Item.Target == InTarget && Item.TargetPropertyName == InTargetPropertyName
```

<a id="sym-103999"></a>

## UBaseCameraObject::Serialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/BaseCameraObject.cpp, строка 68 · function

```
void UBaseCameraObject::Serialize(FArchive & Ar)
```

AST · строки 68–83

```
72 Ветка препроцессора — #if UE_VERSION_NEWER_THAN_OR_EQUAL(5,8,0)
73   Вызывает Ar.UsingCustomVersion(FOverridablePropertyBagCustomVersion::GUID)
76 Вызывает Super::Serialize(Ar)
78 Ветка препроцессора — #if UE_VERSION_NEWER_THAN_OR_EQUAL(5,8,0)
79   Записывает в bDefaultParametersMayHaveMissingPropertyFlags значение Ar.CustomVer(FOverridablePropertyBagCustomVersion::GUID) < FOverridablePropertyBagCustomVersion::MissingPropertyFlags
80   Ветка препроцессора — #else
81     Записывает в bDefaultParametersMayHaveMissingPropertyFlags значение true
```

<a id="sym-104000"></a>

## UBaseCameraObject::PostLoad

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Core/BaseCameraObject.cpp, строка 85 · function

```
void UBaseCameraObject::PostLoad()
```

AST · строки 85–100

```
87 Вызывает Super::PostLoad()
89 Если (!Guid.IsValid())
91   Записывает в Guid значение FGuid::NewGuid()
94 Если (bDefaultParametersMayHaveMissingPropertyFlags)
96   Объявляет — using namespace UE::Cameras;
97   Вызывает FCameraObjectInterfaceParameterBuilder::FixUpDefaultParameterProperties(ParameterDefinitions, DefaultParameters)
98   Записывает в bDefaultParametersMayHaveMissingPropertyFlags значение false
```

