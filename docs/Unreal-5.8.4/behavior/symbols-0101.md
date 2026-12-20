# Записи 100001–101000

[По модулям](README.md) · [Предыдущий том](symbols-0100.md) · [Следующий том](symbols-0102.md)

<a id="sym-100001"></a>

## UE::Audio::Insights::FSoundTraceProvider::UpdateAggregateActiveSoundData

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SoundTraceProvider.h, строка 47 · prototype

```
void UE::Audio::Insights::FSoundTraceProvider::UpdateAggregateActiveSoundData()
```

[Разбор связанной реализации](symbols-0100.md#sym-99952)

<a id="sym-100002"></a>

## UE::Audio::Insights::FSoundTraceProvider::CollectAggregateData

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SoundTraceProvider.h, строка 48 · prototype

```
void UE::Audio::Insights::FSoundTraceProvider::CollectAggregateData(FSoundDashboardEntry & ActiveSoundEntry)
```

[Разбор связанной реализации](symbols-0100.md#sym-99953)

<a id="sym-100003"></a>

## UE::Audio::Insights::FSoundTraceProvider::OnTimingViewTimeMarkerChanged

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SoundTraceProvider.h, строка 50 · prototype

```
void UE::Audio::Insights::FSoundTraceProvider::OnTimingViewTimeMarkerChanged(double TimeMarker)
```

[Разбор связанной реализации](symbols-0100.md#sym-99957)

<a id="sym-100004"></a>

## UE::Audio::Insights::FSoundTraceProvider::OnTimeControlMethodReset

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SoundTraceProvider.h, строка 51 · prototype

```
void UE::Audio::Insights::FSoundTraceProvider::OnTimeControlMethodReset()
```

[Разбор связанной реализации](symbols-0100.md#sym-99972)

<a id="sym-100005"></a>

## UE::Audio::Insights::FSoundTraceProvider::CollectParamsForTimestamp

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SoundTraceProvider.h, строка 53 · prototype

```
void UE::Audio::Insights::FSoundTraceProvider::CollectParamsForTimestamp(const FAudioInsightsCacheManager & CacheManager,const double TimeMarker)
```

[Разбор связанной реализации](symbols-0100.md#sym-99973)

<a id="sym-100006"></a>

## UE::Audio::Insights::FSoundTraceProvider::CacheIsPlottingFlagRecursive

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SoundTraceProvider.h, строка 55 · prototype

```
void UE::Audio::Insights::FSoundTraceProvider::CacheIsPlottingFlagRecursive(const TSharedPtr<IDashboardDataTreeViewEntry> & Entry)
```

[Разбор связанной реализации](symbols-0100.md#sym-99984)

<a id="sym-100007"></a>

## UE::Audio::Insights::FSoundTraceProvider::CachePinnedFlagRecursive

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SoundTraceProvider.h, строка 56 · prototype

```
void UE::Audio::Insights::FSoundTraceProvider::CachePinnedFlagRecursive(const TSharedPtr<IDashboardDataTreeViewEntry> & Entry)
```

[Разбор связанной реализации](symbols-0100.md#sym-99985)

<a id="sym-100008"></a>

## UE::Audio::Insights::FSoundTraceProvider::ResetDataBuffersRecursive

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SoundTraceProvider.h, строка 57 · prototype

```
void UE::Audio::Insights::FSoundTraceProvider::ResetDataBuffersRecursive(const TSharedPtr<IDashboardDataTreeViewEntry> & Entry)
```

[Разбор связанной реализации](symbols-0100.md#sym-99986)

<a id="sym-100009"></a>

## UE::Audio::Insights::FSoundTraceProvider::RestoreCachedStateForEntry

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SoundTraceProvider.h, строка 59 · prototype

```
void UE::Audio::Insights::FSoundTraceProvider::RestoreCachedStateForEntry(FSoundDashboardEntry & OutEntry)
```

[Разбор связанной реализации](symbols-0100.md#sym-99987)

<a id="sym-100010"></a>

## UE::Audio::Insights::FSubmixTraceProviderPrivate::CreateEntryFromAsset

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SubmixTraceProvider.cpp, строка 21 · function

```
TSharedPtr<FSubmixDashboardEntry> UE::Audio::Insights::FSubmixTraceProviderPrivate::CreateEntryFromAsset(const FString & InAssetPath)
```

AST · строки 21–42

```
23 Объявляет — TSharedPtr<FSubmixDashboardEntry> Entry = MakeShared<FSubmixDashboardEntry>();
25 Записывает в Entry->Timestamp значение FPlatformTime::Seconds() - GStartTime
26 Записывает в Entry->SubmixId значение GetTypeHash(InAssetPath)
28 Записывает в Entry->Name значение InAssetPath
30 Если (const FAudioDeviceManager* AudioDeviceManager = FAudioDeviceManager::Get())
32   Объявляет — const IAudioInsightsModule& AudioInsightsModule = IAudioInsightsModule::GetEditorChecked();
33   Объявляет — const ::Audio::FDeviceId AudioDeviceId = AudioInsightsModule.GetDeviceId();
35   Если (const ::Audio::FMixerDevice* MixerDevice = static_cast<const ::Audio::FMixerDevice*>(AudioDeviceManager->GetAudioDeviceRaw(AudioDeviceId)))
37     Записывает в Entry->AudioMeterInfo->NumChannels значение MixerDevice->GetNumDeviceChannels()
41 Возвращает Entry
```

<a id="sym-100011"></a>

## UE::Audio::Insights::FSubmixTraceProvider::FSubmixTraceProvider

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SubmixTraceProvider.cpp, строка 46 · function

```
UE::Audio::Insights::FSubmixTraceProvider::FSubmixTraceProvider()
```

AST · строки 46–54

```
47 Инициализирует — : TDeviceDataMapTraceProvider<uint32, TSharedPtr<FSubmixDashboardEntry>>(GetName_Static())
49 Ветка препроцессора — #if WITH_EDITOR
50   Вызывает SubmixAssetProvider.OnAssetAdded.BindRaw(this, &FSubmixTraceProvider::HandleOnSubmixAssetAdded)
51   Вызывает SubmixAssetProvider.OnAssetRemoved.BindRaw(this, &FSubmixTraceProvider::HandleOnSubmixAssetRemoved)
52   Вызывает SubmixAssetProvider.OnAssetListUpdated.BindRaw(this, &FSubmixTraceProvider::HandleOnSubmixAssetListUpdated)
```

<a id="sym-100012"></a>

## UE::Audio::Insights::FSubmixTraceProvider::~FSubmixTraceProvider

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SubmixTraceProvider.cpp, строка 56 · function

```
UE::Audio::Insights::FSubmixTraceProvider::~FSubmixTraceProvider()
```

AST · строки 56–63

```
58 Ветка препроцессора — #if WITH_EDITOR
59   Вызывает SubmixAssetProvider.OnAssetAdded.Unbind()
60   Вызывает SubmixAssetProvider.OnAssetRemoved.Unbind()
61   Вызывает SubmixAssetProvider.OnAssetListUpdated.Unbind()
```

<a id="sym-100013"></a>

## UE::Audio::Insights::FSubmixTraceProvider::GetName_Static

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SubmixTraceProvider.cpp, строка 65 · function

```
FName UE::Audio::Insights::FSubmixTraceProvider::GetName_Static()
```

AST · строки 65–69

```
67 Объявляет — static const FLazyName SubmixTraceProviderName = "SubmixProvider";
68 Возвращает SubmixTraceProviderName
```

<a id="sym-100014"></a>

## UE::Audio::Insights::FSubmixTraceProvider::ConstructAnalyzer

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SubmixTraceProvider.cpp, строка 71 · function

```
UE::Trace::IAnalyzer * UE::Audio::Insights::FSubmixTraceProvider::ConstructAnalyzer(TraceServices::IAnalysisSession & InSession)
```

AST с фрагментами · строки 71–171

```
73 Операция — class FSubmixTraceAnalyzer : public FTraceAnalyzerBase { public: FSubmixTraceAnalyzer(TSharedRef<FSubmixTraceProvider> InProvider, TraceServices::IAnalysisSession& InSession) : FTraceAnalyzerBase(InProvider) , Session(InSession) { } virtual void OnAnalysisBegin(const FOnAnalysisContext& Context) override { FTraceAnalyzerBase::OnAnalysisBegin(Context); UE::Trace::IAnalyzer::FInterfaceBuilder& Builder = Context.InterfaceBuilder; Builder.RouteEvent(RouteId_Loaded, "Audio", "SubmixLoaded"); Builder.RouteEvent(RouteId_AlivePing, "Audio", "SubmixAlivePing"); Builder.RouteEvent(RouteId_HasActivity, "Audio", "SubmixHasActivity"); Builder.RouteEvent(RouteId_EnvelopeFollowerEnabled, "Audio", "SubmixEnvelopeFollowerEnabled"); Builder.RouteEvent(RouteId_EnvelopeValues, "Audio", "SubmixEnvelopeValues"); Builder.RouteEvent(RouteId_Unloaded, "Audio", "SubmixUnloaded"); } virtual bool OnHandleEvent(uint16 RouteId, EStyle Style, const FOnEventContext& Context) override { LLM_SCOPE_BYNAME(TEXT("Insights/FSubmixTraceAnalyzer")); FSubmixMessages& Messages = GetProvider<FSubmixTraceProvider>().TraceMessages; switch (RouteId) { case RouteId_Loaded: { CacheMessage<FSubmixLoadedMessage>(Context, Messages.LoadedMessages); break; } case RouteId_AlivePing: { CacheMessage<FSubmixAlivePingMessage>(Context, Messages.AlivePingMessages); break; } case RouteId_HasActivity: { CacheMessage<FSubmixHasActivityMessage>(Context, Messages.HasActivityMessages); break; } case RouteId_EnvelopeFollowerEnabled: { CacheMessage<FSubmixEnvelopeFollowerEnabledMessage>(Context, Messages.EnvelopeFollowerEnabledMessages); break; } case RouteId_EnvelopeValues: { CacheMessage<FSubmixEnvelopeValuesMessage>(Context, Messages.EnvelopeValuesMessages); break; } case RouteId_Unloaded: { CacheMessage<FSubmixUnloadedMessage>(Context, Messages.UnloadedMessages); break; } default: { return OnEventFailure(RouteId, Style, Context); } } const double Timestamp = Context.EventTime.AsSeconds(Context.EventData.GetValue<uint64>("Timestamp")); { TraceServices::FAnalysisSessionEditScope SessionEditScope(Session); Session.UpdateDurationSeconds(Timestamp); } return OnEventSuccess(RouteId, Style, Context); } private: enum : uint16 { RouteId_Loaded, RouteId_AlivePing, RouteId_HasActivity, RouteId_EnvelopeFollowerEnabled, RouteId_EnvelopeValues, RouteId_Unloaded }; TraceServices::IAnalysisSession& Session; }
170 Возвращает new FSubmixTraceAnalyzer(AsShared(), InSession)
```

<a id="sym-100015"></a>

## UE::Audio::Insights::FSubmixTraceProvider::ConstructAnalyzer::FSubmixTraceAnalyzer::FSubmixTraceAnalyzer

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SubmixTraceProvider.cpp, строка 76 · function

```
UE::Audio::Insights::FSubmixTraceProvider::ConstructAnalyzer::FSubmixTraceAnalyzer::FSubmixTraceAnalyzer(TSharedRef<FSubmixTraceProvider> InProvider,TraceServices::IAnalysisSession & InSession)
```

AST · строки 76–80

```
77 Инициализирует — : FTraceAnalyzerBase(InProvider) , Session(InSession)
79 Пустое тело функции.
```

<a id="sym-100016"></a>

## UE::Audio::Insights::FSubmixTraceProvider::ConstructAnalyzer::FSubmixTraceAnalyzer::OnAnalysisBegin

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SubmixTraceProvider.cpp, строка 82 · function

```
void UE::Audio::Insights::FSubmixTraceProvider::ConstructAnalyzer::FSubmixTraceAnalyzer::OnAnalysisBegin(const FOnAnalysisContext & Context)
```

AST · строки 82–94

```
84 Вызывает FTraceAnalyzerBase::OnAnalysisBegin(Context)
86 Объявляет — UE::Trace::IAnalyzer::FInterfaceBuilder& Builder = Context.InterfaceBuilder;
88 Вызывает Builder.RouteEvent(RouteId_Loaded, "Audio", "SubmixLoaded")
89 Вызывает Builder.RouteEvent(RouteId_AlivePing, "Audio", "SubmixAlivePing")
90 Вызывает Builder.RouteEvent(RouteId_HasActivity, "Audio", "SubmixHasActivity")
91 Вызывает Builder.RouteEvent(RouteId_EnvelopeFollowerEnabled, "Audio", "SubmixEnvelopeFollowerEnabled")
92 Вызывает Builder.RouteEvent(RouteId_EnvelopeValues, "Audio", "SubmixEnvelopeValues")
93 Вызывает Builder.RouteEvent(RouteId_Unloaded, "Audio", "SubmixUnloaded")
```

<a id="sym-100017"></a>

## UE::Audio::Insights::FSubmixTraceProvider::ConstructAnalyzer::FSubmixTraceAnalyzer::OnHandleEvent

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SubmixTraceProvider.cpp, строка 96 · function

```
bool UE::Audio::Insights::FSubmixTraceProvider::ConstructAnalyzer::FSubmixTraceAnalyzer::OnHandleEvent(uint16 RouteId,EStyle Style,const FOnEventContext & Context)
```

AST · строки 96–154

```
98 Вызывает LLM_SCOPE_BYNAME(TEXT("Insights/FSubmixTraceAnalyzer"))
100 Объявляет — FSubmixMessages& Messages = GetProvider<FSubmixTraceProvider>().TraceMessages;
102 Выбор ветви — switch (RouteId)
104   Ветка RouteId_Loaded
106     Вызывает CacheMessage<FSubmixLoadedMessage>(Context, Messages.LoadedMessages)
107     Выходит из ближайшего цикла или switch — break;
110   Ветка RouteId_AlivePing
112     Вызывает CacheMessage<FSubmixAlivePingMessage>(Context, Messages.AlivePingMessages)
113     Выходит из ближайшего цикла или switch — break;
116   Ветка RouteId_HasActivity
118     Вызывает CacheMessage<FSubmixHasActivityMessage>(Context, Messages.HasActivityMessages)
119     Выходит из ближайшего цикла или switch — break;
122   Ветка RouteId_EnvelopeFollowerEnabled
124     Вызывает CacheMessage<FSubmixEnvelopeFollowerEnabledMessage>(Context, Messages.EnvelopeFollowerEnabledMessages)
125     Выходит из ближайшего цикла или switch — break;
128   Ветка RouteId_EnvelopeValues
130     Вызывает CacheMessage<FSubmixEnvelopeValuesMessage>(Context, Messages.EnvelopeValuesMessages)
131     Выходит из ближайшего цикла или switch — break;
134   Ветка RouteId_Unloaded
136     Вызывает CacheMessage<FSubmixUnloadedMessage>(Context, Messages.UnloadedMessages)
137     Выходит из ближайшего цикла или switch — break;
140   Ветка default
142     Возвращает OnEventFailure(RouteId, Style, Context)
146 Объявляет — const double Timestamp = Context.EventTime.AsSeconds(Context.EventData.GetValue<uint64>("Timestamp"));
149 Объявляет — TraceServices::FAnalysisSessionEditScope SessionEditScope(Session);
150 Вызывает Session.UpdateDurationSeconds(Timestamp)
153 Возвращает OnEventSuccess(RouteId, Style, Context)
```

<a id="sym-100018"></a>

## UE::Audio::Insights::FSubmixTraceProvider::OnTraceChannelsEnabled

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SubmixTraceProvider.cpp, строка 173 · function

```
void UE::Audio::Insights::FSubmixTraceProvider::OnTraceChannelsEnabled()
```

AST · строки 173–182

```
175 Вызывает DeviceDataMap.Empty()
176 Вызывает FTraceProviderBase::OnTraceChannelsEnabled()
178 Ветка препроцессора — #if WITH_EDITOR
179   Вызывает SubmixAssetProvider.RequestEntriesUpdate()
180   Вызывает OnSubmixListUpdated.ExecuteIfBound()
```

<a id="sym-100019"></a>

## UE::Audio::Insights::FSubmixTraceProvider::ProcessMessages

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SubmixTraceProvider.cpp, строка 184 · function

```
bool UE::Audio::Insights::FSubmixTraceProvider::ProcessMessages()
```

AST · строки 184–303

```
187 Объявляет — auto CreateEntry = [this](const FSubmixMessageBase& Msg) { TSharedPtr<FSubmixDashboardEntry>* ToReturn = nullptr; UpdateDeviceEntry(Msg.DeviceId, Msg.SubmixId, [&ToReturn, &Msg](TSharedPtr<FSubmixDashboardEntry>& Entry) { if (!Entry.IsValid()) { Entry = MakeShared<FSubmixDashboardEntry>(); Entry->SubmixId = Msg.SubmixId; } Entry->Timestamp = Msg.Timestamp; ToReturn = &Entry; }); return ToReturn; };
207 Объявляет — auto GetEntry = [this](const FSubmixMessageBase& Msg) { return FindDeviceEntry(Msg.DeviceId, Msg.SubmixId); };
213 Вызывает ProcessMessageQueue<FSubmixLoadedMessage>(TraceMessages.LoadedMessages, CreateEntry, [this](const FSubmixLoadedMessage& Msg, TSharedPtr<FSubmixDashboardEntry>* OutEntry) { if (OutEntry) { FSubmixDashboardEntry& EntryRef = *OutEntry->Get(); EntryRef.Name = Msg.Name; EntryRef.AudioMeterInfo->NumChannels = Msg.NumChannels; EntryRef.bIsMainSubmix = Msg.bIsMainSubmix; OnSubmixLoaded.ExecuteIfBound(Msg.SubmixId); } })
227 Вызывает ProcessMessageQueue<FSubmixAlivePingMessage>(TraceMessages.AlivePingMessages, CreateEntry, [this](const FSubmixAlivePingMessage& Msg, TSharedPtr<FSubmixDashboardEntry>* OutEntry) { if (OutEntry) { FSubmixDashboardEntry& EntryRef = *OutEntry->Get(); EntryRef.Name = Msg.Name; EntryRef.AudioMeterInfo->NumChannels = Msg.NumChannels; EntryRef.bIsMainSubmix = Msg.bIsMainSubmix; } })
239 Вызывает ProcessMessageQueue<FSubmixHasActivityMessage>(TraceMessages.HasActivityMessages, GetEntry, [this](const FSubmixHasActivityMessage& Msg, TSharedPtr<FSubmixDashboardEntry>* OutEntry) { if (OutEntry) { FSubmixDashboardEntry& EntryRef = *OutEntry->Get(); EntryRef.bHasActivity = Msg.bHasActivity; EntryRef.Timestamp = Msg.Timestamp; } })
250 Вызывает ProcessMessageQueue<FSubmixEnvelopeFollowerEnabledMessage>(TraceMessages.EnvelopeFollowerEnabledMessages, GetEntry, [this](const FSubmixEnvelopeFollowerEnabledMessage& Msg, TSharedPtr<FSubmixDashboardEntry>* OutEntry) { if (OutEntry) { FSubmixDashboardEntry& EntryRef = *OutEntry->Get(); EntryRef.bEnvelopeFollowerEnabled = Msg.bEnvelopeFollowerEnabled; EntryRef.Timestamp = Msg.Timestamp; } })
261 Вызывает ProcessMessageQueue<FSubmixEnvelopeValuesMessage>(TraceMessages.EnvelopeValuesMessages, GetEntry, [this](const FSubmixEnvelopeValuesMessage& Msg, TSharedPtr<FSubmixDashboardEntry>* OutEntry) { if (OutEntry) { FSubmixDashboardEntry& EntryRef = *OutEntry->Get(); EntryRef.AudioMeterInfo->EnvelopeValues = Msg.EnvelopeValues; EntryRef.Timestamp = Msg.Timestamp; } })
273 Вызывает ProcessMessageQueue<FSubmixUnloadedMessage>(TraceMessages.UnloadedMessages, GetEntry, [this](const FSubmixUnloadedMessage& Msg, TSharedPtr<FSubmixDashboardEntry>* OutEntry) { if (OutEntry && (*OutEntry)->Timestamp < Msg.Timestamp) { #if WITH_EDITOR // Turn off submix entry activity, do not remove it since we are in Editor mode. // We keep in the dashboard all registered submix assets from Content Browser FSubmixDashboardEntry& EntryRef = *OutEntry->Get(); EntryRef.bHasActivity = false; TArray<float>& EnvelopeValues = EntryRef.AudioMeterInfo->EnvelopeValues; FMemory::Memzero(EnvelopeValues.GetData(), EnvelopeValues.Num() * sizeof(float)); #else OnSubmixRemoved.ExecuteIfBound(Msg.SubmixId); RemoveDeviceEntry(Msg.DeviceId, Msg.SubmixId); #endif // WITH_EDITOR } })
294 Ветка препроцессора — #if WITH_EDITOR
295   Если (bAssetsUpdated)
297     Вызывает OnSubmixListUpdated.ExecuteIfBound()
298     Записывает в bAssetsUpdated значение false
302 Возвращает true
```

<a id="sym-100020"></a>

## UE::Audio::Insights::FSubmixTraceProvider::ProcessMessages::__anon0873d6840202

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SubmixTraceProvider.cpp, строка 188 · function

```
UE::Audio::Insights::FSubmixTraceProvider::ProcessMessages::__anon0873d6840202(const FSubmixMessageBase& Msg)
```

Лямбда AST · строки 188–205

```
187 Захват лямбды — [this]
189 Объявляет — TSharedPtr<FSubmixDashboardEntry>* ToReturn = nullptr;
191 Вызывает UpdateDeviceEntry(Msg.DeviceId, Msg.SubmixId, [&ToReturn, &Msg](TSharedPtr<FSubmixDashboardEntry>& Entry) { if (!Entry.IsValid()) { Entry = MakeShared<FSubmixDashboardEntry>(); Entry->SubmixId = Msg.SubmixId; } Entry->Timestamp = Msg.Timestamp; ToReturn = &Entry; })
204 Возвращает ToReturn
```

<a id="sym-100021"></a>

## UE::Audio::Insights::FSubmixTraceProvider::ProcessMessages::__anon0873d6840202::__anon0873d6840302

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SubmixTraceProvider.cpp, строка 192 · function

```
UE::Audio::Insights::FSubmixTraceProvider::ProcessMessages::__anon0873d6840202::__anon0873d6840302(TSharedPtr<FSubmixDashboardEntry>& Entry)
```

Лямбда AST · строки 192–202

```
191 Захват лямбды — [&ToReturn, &Msg]
193 Если (!Entry.IsValid())
195   Записывает в Entry значение MakeShared<FSubmixDashboardEntry>()
196   Записывает в Entry->SubmixId значение Msg.SubmixId
199 Записывает в Entry->Timestamp значение Msg.Timestamp
201 Записывает в ToReturn значение &Entry
```

<a id="sym-100022"></a>

## UE::Audio::Insights::FSubmixTraceProvider::ProcessMessages::__anon0873d6840402

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SubmixTraceProvider.cpp, строка 208 · function

```
UE::Audio::Insights::FSubmixTraceProvider::ProcessMessages::__anon0873d6840402(const FSubmixMessageBase& Msg)
```

Лямбда AST · строки 208–210

```
207 Захват лямбды — [this]
209 Возвращает FindDeviceEntry(Msg.DeviceId, Msg.SubmixId)
```

<a id="sym-100023"></a>

## UE::Audio::Insights::FSubmixTraceProvider::ProcessMessages::__anon0873d6840502

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SubmixTraceProvider.cpp, строка 215 · function

```
UE::Audio::Insights::FSubmixTraceProvider::ProcessMessages::__anon0873d6840502(const FSubmixLoadedMessage& Msg, TSharedPtr<FSubmixDashboardEntry>* OutEntry)
```

Лямбда AST · строки 215–225

```
214 Захват лямбды — [this]
216 Если (OutEntry)
218   Объявляет — FSubmixDashboardEntry& EntryRef = *OutEntry->Get();
219   Записывает в EntryRef.Name значение Msg.Name
220   Записывает в EntryRef.AudioMeterInfo->NumChannels значение Msg.NumChannels
221   Записывает в EntryRef.bIsMainSubmix значение Msg.bIsMainSubmix
223   Вызывает OnSubmixLoaded.ExecuteIfBound(Msg.SubmixId)
```

<a id="sym-100024"></a>

## UE::Audio::Insights::FSubmixTraceProvider::ProcessMessages::__anon0873d6840602

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SubmixTraceProvider.cpp, строка 229 · function

```
UE::Audio::Insights::FSubmixTraceProvider::ProcessMessages::__anon0873d6840602(const FSubmixAlivePingMessage& Msg, TSharedPtr<FSubmixDashboardEntry>* OutEntry)
```

Лямбда AST · строки 229–237

```
228 Захват лямбды — [this]
230 Если (OutEntry)
232   Объявляет — FSubmixDashboardEntry& EntryRef = *OutEntry->Get();
233   Записывает в EntryRef.Name значение Msg.Name
234   Записывает в EntryRef.AudioMeterInfo->NumChannels значение Msg.NumChannels
235   Записывает в EntryRef.bIsMainSubmix значение Msg.bIsMainSubmix
```

<a id="sym-100025"></a>

## UE::Audio::Insights::FSubmixTraceProvider::ProcessMessages::__anon0873d6840702

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SubmixTraceProvider.cpp, строка 241 · function

```
UE::Audio::Insights::FSubmixTraceProvider::ProcessMessages::__anon0873d6840702(const FSubmixHasActivityMessage& Msg, TSharedPtr<FSubmixDashboardEntry>* OutEntry)
```

Лямбда AST · строки 241–248

```
240 Захват лямбды — [this]
242 Если (OutEntry)
244   Объявляет — FSubmixDashboardEntry& EntryRef = *OutEntry->Get();
245   Записывает в EntryRef.bHasActivity значение Msg.bHasActivity
246   Записывает в EntryRef.Timestamp значение Msg.Timestamp
```

<a id="sym-100026"></a>

## UE::Audio::Insights::FSubmixTraceProvider::ProcessMessages::__anon0873d6840802

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SubmixTraceProvider.cpp, строка 252 · function

```
UE::Audio::Insights::FSubmixTraceProvider::ProcessMessages::__anon0873d6840802(const FSubmixEnvelopeFollowerEnabledMessage& Msg, TSharedPtr<FSubmixDashboardEntry>* OutEntry)
```

Лямбда AST · строки 252–259

```
251 Захват лямбды — [this]
253 Если (OutEntry)
255   Объявляет — FSubmixDashboardEntry& EntryRef = *OutEntry->Get();
256   Записывает в EntryRef.bEnvelopeFollowerEnabled значение Msg.bEnvelopeFollowerEnabled
257   Записывает в EntryRef.Timestamp значение Msg.Timestamp
```

<a id="sym-100027"></a>

## UE::Audio::Insights::FSubmixTraceProvider::ProcessMessages::__anon0873d6840902

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SubmixTraceProvider.cpp, строка 263 · function

```
UE::Audio::Insights::FSubmixTraceProvider::ProcessMessages::__anon0873d6840902(const FSubmixEnvelopeValuesMessage& Msg, TSharedPtr<FSubmixDashboardEntry>* OutEntry)
```

Лямбда AST · строки 263–271

```
262 Захват лямбды — [this]
264 Если (OutEntry)
266   Объявляет — FSubmixDashboardEntry& EntryRef = *OutEntry->Get();
268   Записывает в EntryRef.AudioMeterInfo->EnvelopeValues значение Msg.EnvelopeValues
269   Записывает в EntryRef.Timestamp значение Msg.Timestamp
```

<a id="sym-100028"></a>

## UE::Audio::Insights::FSubmixTraceProvider::ProcessMessages::__anon0873d6840a02

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SubmixTraceProvider.cpp, строка 275 · function

```
UE::Audio::Insights::FSubmixTraceProvider::ProcessMessages::__anon0873d6840a02(const FSubmixUnloadedMessage& Msg, TSharedPtr<FSubmixDashboardEntry>* OutEntry)
```

Лямбда AST · строки 275–292

```
274 Захват лямбды — [this]
276 Если (OutEntry && (*OutEntry)->Timestamp < Msg.Timestamp)
278   Ветка препроцессора — #if WITH_EDITOR
281     Объявляет — FSubmixDashboardEntry& EntryRef = *OutEntry->Get();
283     Записывает в EntryRef.bHasActivity значение false
285     Объявляет — TArray<float>& EnvelopeValues = EntryRef.AudioMeterInfo->EnvelopeValues;
286     Вызывает FMemory::Memzero(EnvelopeValues.GetData(), EnvelopeValues.Num() * sizeof(float))
287     Ветка препроцессора — #else
288       Вызывает OnSubmixRemoved.ExecuteIfBound(Msg.SubmixId)
289       Вызывает RemoveDeviceEntry(Msg.DeviceId, Msg.SubmixId)
```

<a id="sym-100029"></a>

## UE::Audio::Insights::FSubmixTraceProvider::RequestEntriesUpdate

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SubmixTraceProvider.cpp, строка 306 · function

```
void UE::Audio::Insights::FSubmixTraceProvider::RequestEntriesUpdate()
```

Передаёт управление SubmixAssetProvider.RequestEntriesUpdate без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 306–309

```
308 Вызывает SubmixAssetProvider.RequestEntriesUpdate()
```

<a id="sym-100030"></a>

## UE::Audio::Insights::FSubmixTraceProvider::HandleOnSubmixAssetAdded

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SubmixTraceProvider.cpp, строка 311 · function

```
void UE::Audio::Insights::FSubmixTraceProvider::HandleOnSubmixAssetAdded(const FString & InAssetPath)
```

AST · строки 311–346

```
313 Объявляет — using namespace FSubmixTraceProviderPrivate;
315 Если (const FAudioDeviceManager* DeviceManager = FAudioDeviceManager::Get())
317   Объявляет — const TArray<FAudioDevice*> AudioDevices = DeviceManager->GetAudioDevices();
319   Перебор — for (const FAudioDevice* AudioDevice : AudioDevices)
321     Если (AudioDevice == nullptr)
323       Переходит к следующей итерации — continue;
326     Объявляет — const uint32 SubmixId = GetTypeHash(InAssetPath);
328     Объявляет — const TSharedPtr<FSubmixDashboardEntry>* FoundSubmixDashboardEntry = FindDeviceEntry(AudioDevice->DeviceID, SubmixId);
330     Если (FoundSubmixDashboardEntry == nullptr)
332       Вызывает UpdateDeviceEntry(AudioDevice->DeviceID, SubmixId, [this, &InAssetPath](TSharedPtr<FSubmixDashboardEntry>& Entry) { if (!Entry.IsValid()) { Entry = CreateEntryFromAsset(InAssetPath); } })
341     Операция — ++LastUpdateId
342     Вызывает OnSubmixAdded.ExecuteIfBound(SubmixId)
343     Записывает в bAssetsUpdated значение true
```

<a id="sym-100031"></a>

## UE::Audio::Insights::FSubmixTraceProvider::HandleOnSubmixAssetAdded::__anon0873d6840b02

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SubmixTraceProvider.cpp, строка 333 · function

```
UE::Audio::Insights::FSubmixTraceProvider::HandleOnSubmixAssetAdded::__anon0873d6840b02(TSharedPtr<FSubmixDashboardEntry>& Entry)
```

Лямбда AST · строки 333–338

```
332 Захват лямбды — [this, &InAssetPath]
334 Если (!Entry.IsValid())
336   Записывает в Entry значение CreateEntryFromAsset(InAssetPath)
```

<a id="sym-100032"></a>

## UE::Audio::Insights::FSubmixTraceProvider::HandleOnSubmixAssetRemoved

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SubmixTraceProvider.cpp, строка 348 · function

```
void UE::Audio::Insights::FSubmixTraceProvider::HandleOnSubmixAssetRemoved(const FString & InAssetPath)
```

AST · строки 348–368

```
350 Если (const FAudioDeviceManager* DeviceManager = FAudioDeviceManager::Get())
352   Объявляет — const TArray<FAudioDevice*> AudioDevices = DeviceManager->GetAudioDevices();
354   Перебор — for (const FAudioDevice* AudioDevice : AudioDevices)
356     Если (AudioDevice)
358       Объявляет — const uint32 SubmixId = GetTypeHash(InAssetPath);
360       Вызывает RemoveDeviceEntry(AudioDevice->DeviceID, SubmixId)
362       Операция — ++LastUpdateId
363       Вызывает OnSubmixRemoved.ExecuteIfBound(SubmixId)
364       Записывает в bAssetsUpdated значение true
```

<a id="sym-100033"></a>

## UE::Audio::Insights::FSubmixTraceProvider::HandleOnSubmixAssetListUpdated

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SubmixTraceProvider.cpp, строка 370 · function

```
void UE::Audio::Insights::FSubmixTraceProvider::HandleOnSubmixAssetListUpdated(const TArray<FString> & InAssetPaths)
```

AST · строки 370–410

```
372 Объявляет — using namespace FSubmixTraceProviderPrivate;
374 Объявляет — const FAudioDeviceManager* DeviceManager = FAudioDeviceManager::Get();
376 Если (DeviceManager == nullptr)
378   Завершает вызов без значения
381 Перебор — for (const FAudioDevice* AudioDevice : DeviceManager->GetAudioDevices())
383   Если (AudioDevice == nullptr)
385     Переходит к следующей итерации — continue;
388   Перебор — for (const FString& AssetPath : InAssetPaths)
390     Объявляет — const uint32 SubmixId = GetTypeHash(AssetPath);
392     Объявляет — const TSharedPtr<FSubmixDashboardEntry>* FoundSubmixDashboardEntry = FindDeviceEntry(AudioDevice->DeviceID, SubmixId);
394     Если (FoundSubmixDashboardEntry == nullptr)
396       Вызывает UpdateDeviceEntry(AudioDevice->DeviceID, SubmixId, [&AssetPath](TSharedPtr<FSubmixDashboardEntry>& Entry) { if (!Entry.IsValid()) { Entry = CreateEntryFromAsset(AssetPath); } })
407 Операция — ++LastUpdateId
408 Вызывает OnSubmixListUpdated.ExecuteIfBound()
409 Записывает в bAssetsUpdated значение true
```

<a id="sym-100034"></a>

## UE::Audio::Insights::FSubmixTraceProvider::HandleOnSubmixAssetListUpdated::__anon0873d6840c02

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SubmixTraceProvider.cpp, строка 397 · function

```
UE::Audio::Insights::FSubmixTraceProvider::HandleOnSubmixAssetListUpdated::__anon0873d6840c02(TSharedPtr<FSubmixDashboardEntry>& Entry)
```

Лямбда AST · строки 397–402

```
396 Захват лямбды — [&AssetPath]
398 Если (!Entry.IsValid())
400   Записывает в Entry значение CreateEntryFromAsset(AssetPath)
```

<a id="sym-100035"></a>

## UE::Audio::Insights::FSubmixTraceProvider::OnTimingViewTimeMarkerChanged

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SubmixTraceProvider.cpp, строка 413 · function

```
void UE::Audio::Insights::FSubmixTraceProvider::OnTimingViewTimeMarkerChanged(double TimeMarker)
```

AST · строки 413–599

```
415 Объявляет — using namespace FSubmixTraceProviderPrivate;
417 Вызывает DeviceDataMap.Empty()
420 Объявляет — auto ProcessSubmixLoadedMessage = [this](const FSubmixLoadedMessage& Msg) { UpdateDeviceEntry(Msg.DeviceId, Msg.SubmixId, [&Msg](TSharedPtr<FSubmixDashboardEntry>& Entry) { if (!Entry.IsValid()) { Entry = MakeShared<FSubmixDashboardEntry>(); Entry->SubmixId = Msg.SubmixId; } Entry->Timestamp = Msg.Timestamp; Entry->Name = *Msg.Name; Entry->AudioMeterInfo->NumChannels = Msg.NumChannels; Entry->bIsMainSubmix = Msg.bIsMainSubmix; }); };
438 Объявляет — const FAudioInsightsCacheManager& CacheManager = FAudioInsightsModule::GetChecked().GetCacheManager();
442 Объявляет — constexpr double MaxLookbackTime = 2.0;
443 Объявляет — const double RangeCheckStart = FMath::Max(TimeMarker - MaxLookbackTime, 0.0);
445 Вызывает CacheManager.IterateOverRange<FSubmixLoadedMessage>(SubmixMessageNames::Loaded, RangeCheckStart, TimeMarker, [&ProcessSubmixLoadedMessage](const FSubmixLoadedMessage& SubmixLoadedCachedMessage) { ProcessSubmixLoadedMessage(SubmixLoadedCachedMessage); })
452 Объявляет — auto ProcessSubmixAlivePingMessage = [this](const FSubmixAlivePingMessage& Msg) { UpdateDeviceEntry(Msg.DeviceId, Msg.SubmixId, [&Msg](TSharedPtr<FSubmixDashboardEntry>& Entry) { if (!Entry.IsValid()) { Entry = MakeShared<FSubmixDashboardEntry>(); Entry->SubmixId = Msg.SubmixId; } Entry->Timestamp = Msg.Timestamp; Entry->Name = *Msg.Name; Entry->AudioMeterInfo->NumChannels = Msg.NumChannels; Entry->bIsMainSubmix = Msg.bIsMainSubmix; }); };
470 Вызывает CacheManager.IterateOverRange<FSubmixAlivePingMessage>(SubmixMessageNames::IsAlivePing, RangeCheckStart, TimeMarker, [&ProcessSubmixAlivePingMessage](const FSubmixAlivePingMessage& SubmixAlivePingCachedMessage) { ProcessSubmixAlivePingMessage(SubmixAlivePingCachedMessage); })
477 Объявляет — auto ProcessSubmixUnloadedMessage = [this](const FSubmixUnloadedMessage& Msg) { auto* OutEntry = FindDeviceEntry(Msg.DeviceId, Msg.SubmixId); if (OutEntry && (*OutEntry)->Timestamp < Msg.Timestamp) { RemoveDeviceEntry(Msg.DeviceId, Msg.SubmixId); } };
487 Вызывает CacheManager.IterateOverRange<FSubmixUnloadedMessage>(SubmixMessageNames::Unloaded, RangeCheckStart, TimeMarker, [&ProcessSubmixUnloadedMessage](const FSubmixUnloadedMessage& SubmixUnloadedCachedMessage) { ProcessSubmixUnloadedMessage(SubmixUnloadedCachedMessage); })
492 Объявляет — const FDeviceData* DeviceData = FindFilteredDeviceData();
493 Если (DeviceData)
496   Операция — struct CachedEntryInfo { TOptional<FSubmixHasActivityMessage> HasActivityMessage; TOptional<FSubmixEnvelopeFollowerEnabledMessage> EnvelopeFollowerEnabledMessage; TOptional<FSubmixEnvelopeValuesMessage> EnvelopeValuesMessage; }
503   Объявляет — TArray<uint32> SubmixIdArray;
504   Вызывает (*DeviceData).GenerateKeyArray(SubmixIdArray)
506   Объявляет — TArray<CachedEntryInfo> CachedEntryInfos;
507   Вызывает CachedEntryInfos.SetNum(SubmixIdArray.Num())
509   Вызывает ParallelFor(SubmixIdArray.Num(), [&SubmixIdArray, &CachedEntryInfos, &CacheManager, TimeMarker, this](const int32 Index) { const uint32 SubmixId = SubmixIdArray[Index]; // HasActivity const FSubmixHasActivityMessage* FoundHasActivityCachedMessage = CacheManager.FindClosestMessage<FSubmixHasActivityMessage>(SubmixMessageNames::HasActivity, TimeMarker, SubmixId); if (FoundHasActivityCachedMessage) { CachedEntryInfos[Index].HasActivityMessage = *FoundHasActivityCachedMessage; } // EnvelopeFollowerEnabled const FSubmixEnvelopeFollowerEnabledMessage* FoundEnvelopeFollowerEnabledCachedMessage = CacheManager.FindClosestMessage<FSubmixEnvelopeFollowerEnabledMessage>(SubmixMessageNames::EnvelopeFollowerEnabled, TimeMarker, SubmixId); if (FoundEnvelopeFollowerEnabledCachedMessage) { CachedEntryInfos[Index].EnvelopeFollowerEnabledMessage = *FoundEnvelopeFollowerEnabledCachedMessage; } // EnvelopeValues const FSubmixEnvelopeValuesMessage* FoundEnvelopeValuesCachedMessage = CacheManager.FindClosestMessage<FSubmixEnvelopeValuesMessage>(SubmixMessageNames::EnvelopeValues, TimeMarker, SubmixId); if (FoundEnvelopeValuesCachedMessage) { CachedEntryInfos[Index].EnvelopeValuesMessage = *FoundEnvelopeValuesCachedMessage; } })
536   Перебор — for (const CachedEntryInfo& CachedEntryInfo : CachedEntryInfos)
538     Если (CachedEntryInfo.HasActivityMessage.IsSet())
540       Объявляет — const FSubmixHasActivityMessage& HasActivityMessage = CachedEntryInfo.HasActivityMessage.GetValue();
542       Вызывает UpdateDeviceEntry(HasActivityMessage.DeviceId, HasActivityMessage.SubmixId, [&HasActivityMessage](TSharedPtr<FSubmixDashboardEntry>& Entry) { if (!Entry.IsValid()) { Entry = MakeShared<FSubmixDashboardEntry>(); Entry->SubmixId = HasActivityMessage.SubmixId; } Entry->Timestamp = HasActivityMessage.Timestamp; Entry->bHasActivity = HasActivityMessage.bHasActivity; })
556     Если (CachedEntryInfo.EnvelopeFollowerEnabledMessage.IsSet())
558       Объявляет — const FSubmixEnvelopeFollowerEnabledMessage& EnvelopeFollowerEnabledMessage = CachedEntryInfo.EnvelopeFollowerEnabledMessage.GetValue();
560       Вызывает UpdateDeviceEntry(EnvelopeFollowerEnabledMessage.DeviceId, EnvelopeFollowerEnabledMessage.SubmixId, [&EnvelopeFollowerEnabledMessage](TSharedPtr<FSubmixDashboardEntry>& Entry) { if (!Entry.IsValid()) { Entry = MakeShared<FSubmixDashboardEntry>(); Entry->SubmixId = EnvelopeFollowerEnabledMessage.SubmixId; } Entry->Timestamp = EnvelopeFollowerEnabledMessage.Timestamp; Entry->bEnvelopeFollowerEnabled = EnvelopeFollowerEnabledMessage.bEnvelopeFollowerEnabled; })
574     Если (CachedEntryInfo.EnvelopeValuesMessage.IsSet())
576       Объявляет — const FSubmixEnvelopeValuesMessage& EnvelopeValuesMessage = CachedEntryInfo.EnvelopeValuesMessage.GetValue();
578       Вызывает UpdateDeviceEntry(EnvelopeValuesMessage.DeviceId, EnvelopeValuesMessage.SubmixId, [&EnvelopeValuesMessage](TSharedPtr<FSubmixDashboardEntry>& Entry) { if (!Entry.IsValid()) { Entry = MakeShared<FSubmixDashboardEntry>(); Entry->SubmixId = EnvelopeValuesMessage.SubmixId; } Entry->Timestamp = EnvelopeValuesMessage.Timestamp; Entry->AudioMeterInfo->NumChannels = EnvelopeValuesMessage.EnvelopeValues.Num(); Entry->AudioMeterInfo->EnvelopeValues = EnvelopeValuesMessage.EnvelopeValues; })
596 Вызывает FTraceProviderBase::OnTimingViewTimeMarkerChanged(TimeMarker)
598 Вызывает OnTimeMarkerUpdated.ExecuteIfBound()
```

<a id="sym-100036"></a>

## UE::Audio::Insights::FSubmixTraceProvider::OnTimingViewTimeMarkerChanged::__anon0873d6840d02

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SubmixTraceProvider.cpp, строка 421 · function

```
UE::Audio::Insights::FSubmixTraceProvider::OnTimingViewTimeMarkerChanged::__anon0873d6840d02(const FSubmixLoadedMessage& Msg)
```

Лямбда AST · строки 421–436

```
420 Захват лямбды — [this]
422 Вызывает UpdateDeviceEntry(Msg.DeviceId, Msg.SubmixId, [&Msg](TSharedPtr<FSubmixDashboardEntry>& Entry) { if (!Entry.IsValid()) { Entry = MakeShared<FSubmixDashboardEntry>(); Entry->SubmixId = Msg.SubmixId; } Entry->Timestamp = Msg.Timestamp; Entry->Name = *Msg.Name; Entry->AudioMeterInfo->NumChannels = Msg.NumChannels; Entry->bIsMainSubmix = Msg.bIsMainSubmix; })
```

<a id="sym-100037"></a>

## UE::Audio::Insights::FSubmixTraceProvider::OnTimingViewTimeMarkerChanged::__anon0873d6840d02::__anon0873d6840e02

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SubmixTraceProvider.cpp, строка 423 · function

```
UE::Audio::Insights::FSubmixTraceProvider::OnTimingViewTimeMarkerChanged::__anon0873d6840d02::__anon0873d6840e02(TSharedPtr<FSubmixDashboardEntry>& Entry)
```

Лямбда AST · строки 423–435

```
422 Захват лямбды — [&Msg]
424 Если (!Entry.IsValid())
426   Записывает в Entry значение MakeShared<FSubmixDashboardEntry>()
427   Записывает в Entry->SubmixId значение Msg.SubmixId
430 Записывает в Entry->Timestamp значение Msg.Timestamp
432 Записывает в Entry->Name значение *Msg.Name
433 Записывает в Entry->AudioMeterInfo->NumChannels значение Msg.NumChannels
434 Записывает в Entry->bIsMainSubmix значение Msg.bIsMainSubmix
```

<a id="sym-100038"></a>

## UE::Audio::Insights::FSubmixTraceProvider::OnTimingViewTimeMarkerChanged::__anon0873d6840f02

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SubmixTraceProvider.cpp, строка 446 · function

```
UE::Audio::Insights::FSubmixTraceProvider::OnTimingViewTimeMarkerChanged::__anon0873d6840f02(const FSubmixLoadedMessage& SubmixLoadedCachedMessage)
```

Лямбда AST · строки 446–448

```
445 Захват лямбды — [&ProcessSubmixLoadedMessage]
447 Вызывает ProcessSubmixLoadedMessage(SubmixLoadedCachedMessage)
```

<a id="sym-100039"></a>

## UE::Audio::Insights::FSubmixTraceProvider::OnTimingViewTimeMarkerChanged::__anon0873d6841002

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SubmixTraceProvider.cpp, строка 453 · function

```
UE::Audio::Insights::FSubmixTraceProvider::OnTimingViewTimeMarkerChanged::__anon0873d6841002(const FSubmixAlivePingMessage& Msg)
```

Лямбда AST · строки 453–468

```
452 Захват лямбды — [this]
454 Вызывает UpdateDeviceEntry(Msg.DeviceId, Msg.SubmixId, [&Msg](TSharedPtr<FSubmixDashboardEntry>& Entry) { if (!Entry.IsValid()) { Entry = MakeShared<FSubmixDashboardEntry>(); Entry->SubmixId = Msg.SubmixId; } Entry->Timestamp = Msg.Timestamp; Entry->Name = *Msg.Name; Entry->AudioMeterInfo->NumChannels = Msg.NumChannels; Entry->bIsMainSubmix = Msg.bIsMainSubmix; })
```

<a id="sym-100040"></a>

## UE::Audio::Insights::FSubmixTraceProvider::OnTimingViewTimeMarkerChanged::__anon0873d6841002::__anon0873d6841102

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SubmixTraceProvider.cpp, строка 455 · function

```
UE::Audio::Insights::FSubmixTraceProvider::OnTimingViewTimeMarkerChanged::__anon0873d6841002::__anon0873d6841102(TSharedPtr<FSubmixDashboardEntry>& Entry)
```

Лямбда AST · строки 455–467

```
454 Захват лямбды — [&Msg]
456 Если (!Entry.IsValid())
458   Записывает в Entry значение MakeShared<FSubmixDashboardEntry>()
459   Записывает в Entry->SubmixId значение Msg.SubmixId
462 Записывает в Entry->Timestamp значение Msg.Timestamp
464 Записывает в Entry->Name значение *Msg.Name
465 Записывает в Entry->AudioMeterInfo->NumChannels значение Msg.NumChannels
466 Записывает в Entry->bIsMainSubmix значение Msg.bIsMainSubmix
```

<a id="sym-100041"></a>

## UE::Audio::Insights::FSubmixTraceProvider::OnTimingViewTimeMarkerChanged::__anon0873d6841202

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SubmixTraceProvider.cpp, строка 471 · function

```
UE::Audio::Insights::FSubmixTraceProvider::OnTimingViewTimeMarkerChanged::__anon0873d6841202(const FSubmixAlivePingMessage& SubmixAlivePingCachedMessage)
```

Лямбда AST · строки 471–473

```
470 Захват лямбды — [&ProcessSubmixAlivePingMessage]
472 Вызывает ProcessSubmixAlivePingMessage(SubmixAlivePingCachedMessage)
```

<a id="sym-100042"></a>

## UE::Audio::Insights::FSubmixTraceProvider::OnTimingViewTimeMarkerChanged::__anon0873d6841302

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SubmixTraceProvider.cpp, строка 478 · function

```
UE::Audio::Insights::FSubmixTraceProvider::OnTimingViewTimeMarkerChanged::__anon0873d6841302(const FSubmixUnloadedMessage& Msg)
```

Лямбда AST · строки 478–485

```
477 Захват лямбды — [this]
479 Объявляет — auto* OutEntry = FindDeviceEntry(Msg.DeviceId, Msg.SubmixId);
481 Если (OutEntry && (*OutEntry)->Timestamp < Msg.Timestamp)
483   Вызывает RemoveDeviceEntry(Msg.DeviceId, Msg.SubmixId)
```

<a id="sym-100043"></a>

## UE::Audio::Insights::FSubmixTraceProvider::OnTimingViewTimeMarkerChanged::__anon0873d6841402

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SubmixTraceProvider.cpp, строка 488 · function

```
UE::Audio::Insights::FSubmixTraceProvider::OnTimingViewTimeMarkerChanged::__anon0873d6841402(const FSubmixUnloadedMessage& SubmixUnloadedCachedMessage)
```

Лямбда AST · строки 488–490

```
487 Захват лямбды — [&ProcessSubmixUnloadedMessage]
489 Вызывает ProcessSubmixUnloadedMessage(SubmixUnloadedCachedMessage)
```

<a id="sym-100044"></a>

## UE::Audio::Insights::FSubmixTraceProvider::OnTimingViewTimeMarkerChanged::__anon0873d6841502

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SubmixTraceProvider.cpp, строка 510 · function

```
UE::Audio::Insights::FSubmixTraceProvider::OnTimingViewTimeMarkerChanged::__anon0873d6841502(const int32 Index)
```

Лямбда AST · строки 510–533

```
509 Захват лямбды — [&SubmixIdArray, &CachedEntryInfos, &CacheManager, TimeMarker, this]
511 Объявляет — const uint32 SubmixId = SubmixIdArray[Index];
514 Объявляет — const FSubmixHasActivityMessage* FoundHasActivityCachedMessage = CacheManager.FindClosestMessage<FSubmixHasActivityMessage>(SubmixMessageNames::HasActivity, TimeMarker, SubmixId);
515 Если (FoundHasActivityCachedMessage)
517   Записывает в CachedEntryInfos[Index].HasActivityMessage значение *FoundHasActivityCachedMessage
521 Объявляет — const FSubmixEnvelopeFollowerEnabledMessage* FoundEnvelopeFollowerEnabledCachedMessage = CacheManager.FindClosestMessage<FSubmixEnvelopeFollowerEnabledMessage>(SubmixMessageNames::EnvelopeFollowerEnabled, TimeMarker, SubmixId);
522 Если (FoundEnvelopeFollowerEnabledCachedMessage)
524   Записывает в CachedEntryInfos[Index].EnvelopeFollowerEnabledMessage значение *FoundEnvelopeFollowerEnabledCachedMessage
528 Объявляет — const FSubmixEnvelopeValuesMessage* FoundEnvelopeValuesCachedMessage = CacheManager.FindClosestMessage<FSubmixEnvelopeValuesMessage>(SubmixMessageNames::EnvelopeValues, TimeMarker, SubmixId);
529 Если (FoundEnvelopeValuesCachedMessage)
531   Записывает в CachedEntryInfos[Index].EnvelopeValuesMessage значение *FoundEnvelopeValuesCachedMessage
```

<a id="sym-100045"></a>

## UE::Audio::Insights::FSubmixTraceProvider::OnTimingViewTimeMarkerChanged::__anon0873d6841602

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SubmixTraceProvider.cpp, строка 543 · function

```
UE::Audio::Insights::FSubmixTraceProvider::OnTimingViewTimeMarkerChanged::__anon0873d6841602(TSharedPtr<FSubmixDashboardEntry>& Entry)
```

Лямбда AST · строки 543–553

```
542 Захват лямбды — [&HasActivityMessage]
544 Если (!Entry.IsValid())
546   Записывает в Entry значение MakeShared<FSubmixDashboardEntry>()
547   Записывает в Entry->SubmixId значение HasActivityMessage.SubmixId
550 Записывает в Entry->Timestamp значение HasActivityMessage.Timestamp
552 Записывает в Entry->bHasActivity значение HasActivityMessage.bHasActivity
```

<a id="sym-100046"></a>

## UE::Audio::Insights::FSubmixTraceProvider::OnTimingViewTimeMarkerChanged::__anon0873d6841702

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SubmixTraceProvider.cpp, строка 561 · function

```
UE::Audio::Insights::FSubmixTraceProvider::OnTimingViewTimeMarkerChanged::__anon0873d6841702(TSharedPtr<FSubmixDashboardEntry>& Entry)
```

Лямбда AST · строки 561–571

```
560 Захват лямбды — [&EnvelopeFollowerEnabledMessage]
562 Если (!Entry.IsValid())
564   Записывает в Entry значение MakeShared<FSubmixDashboardEntry>()
565   Записывает в Entry->SubmixId значение EnvelopeFollowerEnabledMessage.SubmixId
568 Записывает в Entry->Timestamp значение EnvelopeFollowerEnabledMessage.Timestamp
570 Записывает в Entry->bEnvelopeFollowerEnabled значение EnvelopeFollowerEnabledMessage.bEnvelopeFollowerEnabled
```

<a id="sym-100047"></a>

## UE::Audio::Insights::FSubmixTraceProvider::OnTimingViewTimeMarkerChanged::__anon0873d6841802

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SubmixTraceProvider.cpp, строка 579 · function

```
UE::Audio::Insights::FSubmixTraceProvider::OnTimingViewTimeMarkerChanged::__anon0873d6841802(TSharedPtr<FSubmixDashboardEntry>& Entry)
```

Лямбда AST · строки 579–590

```
578 Захват лямбды — [&EnvelopeValuesMessage]
580 Если (!Entry.IsValid())
582   Записывает в Entry значение MakeShared<FSubmixDashboardEntry>()
583   Записывает в Entry->SubmixId значение EnvelopeValuesMessage.SubmixId
586 Записывает в Entry->Timestamp значение EnvelopeValuesMessage.Timestamp
588 Записывает в Entry->AudioMeterInfo->NumChannels значение EnvelopeValuesMessage.EnvelopeValues.Num()
589 Записывает в Entry->AudioMeterInfo->EnvelopeValues значение EnvelopeValuesMessage.EnvelopeValues
```

<a id="sym-100048"></a>

## UE::Audio::Insights::FSubmixTraceProvider::OnTimeControlMethodReset

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SubmixTraceProvider.cpp, строка 602 · function

```
void UE::Audio::Insights::FSubmixTraceProvider::OnTimeControlMethodReset()
```

AST · строки 602–606

```
604 Вызывает SubmixAssetProvider.RequestEntriesUpdate()
605 Вызывает OnSubmixListUpdated.ExecuteIfBound()
```

<a id="sym-100049"></a>

## UE::Audio::Insights::FSubmixTraceProvider::FSubmixTraceProvider

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SubmixTraceProvider.h, строка 19 · prototype

```
UE::Audio::Insights::FSubmixTraceProvider::FSubmixTraceProvider()
```

[Разбор связанной реализации](symbols-0101.md#sym-100011)

<a id="sym-100050"></a>

## UE::Audio::Insights::FSubmixTraceProvider::~FSubmixTraceProvider

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SubmixTraceProvider.h, строка 20 · prototype

```
UE::Audio::Insights::FSubmixTraceProvider::~FSubmixTraceProvider()
```

[Разбор связанной реализации](symbols-0101.md#sym-100012)

<a id="sym-100051"></a>

## UE::Audio::Insights::FSubmixTraceProvider::GetName_Static

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SubmixTraceProvider.h, строка 22 · prototype

```
FName UE::Audio::Insights::FSubmixTraceProvider::GetName_Static()
```

[Разбор связанной реализации](symbols-0101.md#sym-100013)

<a id="sym-100052"></a>

## UE::Audio::Insights::FSubmixTraceProvider::ConstructAnalyzer

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SubmixTraceProvider.h, строка 24 · prototype

```
UE::Trace::IAnalyzer * UE::Audio::Insights::FSubmixTraceProvider::ConstructAnalyzer(TraceServices::IAnalysisSession & InSession)
```

[Разбор связанной реализации](symbols-0101.md#sym-100014)

<a id="sym-100053"></a>

## UE::Audio::Insights::FSubmixTraceProvider::RequestEntriesUpdate

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SubmixTraceProvider.h, строка 25 · prototype

```
void UE::Audio::Insights::FSubmixTraceProvider::RequestEntriesUpdate()
```

[Разбор связанной реализации](symbols-0101.md#sym-100029)

<a id="sym-100054"></a>

## UE::Audio::Insights::FSubmixTraceProvider::DECLARE_DELEGATE_OneParam

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SubmixTraceProvider.h, строка 27 · prototype

```
UE::Audio::Insights::FSubmixTraceProvider::DECLARE_DELEGATE_OneParam(FOnSubmixChanged,const uint32)
```

Явное объявление · строки 27–27

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnSubmixChanged,const uint32). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-100055"></a>

## UE::Audio::Insights::FSubmixTraceProvider::DECLARE_DELEGATE

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SubmixTraceProvider.h, строка 32 · prototype

```
UE::Audio::Insights::FSubmixTraceProvider::DECLARE_DELEGATE(FOnSubmixListUpdated)
```

Явное объявление · строки 32–32

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnSubmixListUpdated). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-100056"></a>

## UE::Audio::Insights::FSubmixTraceProvider::DECLARE_DELEGATE

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SubmixTraceProvider.h, строка 35 · prototype

```
UE::Audio::Insights::FSubmixTraceProvider::DECLARE_DELEGATE(FOnTimeMarkerUpdated)
```

Явное объявление · строки 35–35

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnTimeMarkerUpdated). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-100057"></a>

## UE::Audio::Insights::FSubmixTraceProvider::OnTraceChannelsEnabled

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SubmixTraceProvider.h, строка 39 · prototype

```
void UE::Audio::Insights::FSubmixTraceProvider::OnTraceChannelsEnabled()
```

[Разбор связанной реализации](symbols-0101.md#sym-100018)

<a id="sym-100058"></a>

## UE::Audio::Insights::FSubmixTraceProvider::ProcessMessages

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SubmixTraceProvider.h, строка 42 · prototype

```
bool UE::Audio::Insights::FSubmixTraceProvider::ProcessMessages()
```

[Разбор связанной реализации](symbols-0101.md#sym-100019)

<a id="sym-100059"></a>

## UE::Audio::Insights::FSubmixTraceProvider::OnTimeControlMethodReset

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SubmixTraceProvider.h, строка 45 · prototype

```
void UE::Audio::Insights::FSubmixTraceProvider::OnTimeControlMethodReset()
```

[Разбор связанной реализации](symbols-0101.md#sym-100048)

<a id="sym-100060"></a>

## UE::Audio::Insights::FSubmixTraceProvider::HandleOnSubmixAssetAdded

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SubmixTraceProvider.h, строка 47 · prototype

```
void UE::Audio::Insights::FSubmixTraceProvider::HandleOnSubmixAssetAdded(const FString & InAssetPath)
```

[Разбор связанной реализации](symbols-0101.md#sym-100030)

<a id="sym-100061"></a>

## UE::Audio::Insights::FSubmixTraceProvider::HandleOnSubmixAssetRemoved

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SubmixTraceProvider.h, строка 48 · prototype

```
void UE::Audio::Insights::FSubmixTraceProvider::HandleOnSubmixAssetRemoved(const FString & InAssetPath)
```

[Разбор связанной реализации](symbols-0101.md#sym-100032)

<a id="sym-100062"></a>

## UE::Audio::Insights::FSubmixTraceProvider::HandleOnSubmixAssetListUpdated

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SubmixTraceProvider.h, строка 49 · prototype

```
void UE::Audio::Insights::FSubmixTraceProvider::HandleOnSubmixAssetListUpdated(const TArray<FString> & InAssetPaths)
```

[Разбор связанной реализации](symbols-0101.md#sym-100033)

<a id="sym-100063"></a>

## UE::Audio::Insights::FSubmixTraceProvider::OnTimingViewTimeMarkerChanged

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/SubmixTraceProvider.h, строка 52 · prototype

```
void UE::Audio::Insights::FSubmixTraceProvider::OnTimingViewTimeMarkerChanged(double TimeMarker)
```

[Разбор связанной реализации](symbols-0101.md#sym-100035)

<a id="sym-100064"></a>

## UE::Audio::Insights::FVirtualLoopTraceProvider::GetName_Static

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/VirtualLoopTraceProvider.cpp, строка 16 · function

```
FName UE::Audio::Insights::FVirtualLoopTraceProvider::GetName_Static()
```

AST · строки 16–19

```
18 Возвращает "AudioVirtualLoopProvider"
```

<a id="sym-100065"></a>

## UE::Audio::Insights::FVirtualLoopTraceProvider::OnTimingViewTimeMarkerChanged

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/VirtualLoopTraceProvider.cpp, строка 21 · function

```
void UE::Audio::Insights::FVirtualLoopTraceProvider::OnTimingViewTimeMarkerChanged(double TimeMarker)
```

AST · строки 21–78

```
24 Объявляет — auto ProcessVirtualizeMessage = [this](const FVirtualLoopVirtualizeMessage& VirtualizeCachedMessage) { UpdateDeviceEntry(VirtualizeCachedMessage.DeviceId, VirtualizeCachedMessage.PlayOrder, [&VirtualizeCachedMessage](TSharedPtr<FVirtualLoopDashboardEntry>& Entry) { if (!Entry.IsValid()) { Entry = MakeShared<FVirtualLoopDashboardEntry>(); Entry->DeviceId = VirtualizeCachedMessage.DeviceId; Entry->PlayOrder = VirtualizeCachedMessage.PlayOrder; } Entry->Timestamp = VirtualizeCachedMessage.Timestamp; Entry->Name = *VirtualizeCachedMessage.Name; Entry->ComponentId = VirtualizeCachedMessage.ComponentId; }); };
42 Объявляет — auto ProcessStopOrRealizeMessage = [this](const FVirtualLoopStopOrRealizeMessage& StopOrRealizeCachedMessage) { auto* OutEntry = FindDeviceEntry(StopOrRealizeCachedMessage.DeviceId, StopOrRealizeCachedMessage.PlayOrder); if (OutEntry && (*OutEntry)->Timestamp < StopOrRealizeCachedMessage.Timestamp) { RemoveDeviceEntry(StopOrRealizeCachedMessage.DeviceId, StopOrRealizeCachedMessage.PlayOrder); } };
53 Вызывает DeviceDataMap.Empty()
55 Объявляет — const FAudioInsightsCacheManager& CacheManager = FAudioInsightsModule::GetChecked().GetCacheManager();
59 Объявляет — constexpr double MaxLookbackTime = 2.0;
60 Объявляет — const double RangeCheckStart = FMath::Max(TimeMarker - MaxLookbackTime, 0.0);
63 Вызывает CacheManager.IterateOverRange<FVirtualLoopVirtualizeMessage>(VirtualLoopMessageNames::Virtualize, RangeCheckStart, TimeMarker, [&ProcessVirtualizeMessage](const FVirtualLoopVirtualizeMessage& VirtualizeCachedMessage) { ProcessVirtualizeMessage(VirtualizeCachedMessage); })
69 Вызывает CacheManager.IterateOverRange<FVirtualLoopStopOrRealizeMessage>(VirtualLoopMessageNames::StopOrRealize, RangeCheckStart, TimeMarker, [&ProcessStopOrRealizeMessage](const FVirtualLoopStopOrRealizeMessage& StopOrRealizeCachedMessage) { ProcessStopOrRealizeMessage(StopOrRealizeCachedMessage); })
74 Вызывает CollectParamsForTimestamp(TimeMarker)
77 Вызывает FTraceProviderBase::OnTimingViewTimeMarkerChanged(TimeMarker)
```

<a id="sym-100066"></a>

## UE::Audio::Insights::FVirtualLoopTraceProvider::OnTimingViewTimeMarkerChanged::__anon4f00266d0102

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/VirtualLoopTraceProvider.cpp, строка 25 · function

```
UE::Audio::Insights::FVirtualLoopTraceProvider::OnTimingViewTimeMarkerChanged::__anon4f00266d0102(const FVirtualLoopVirtualizeMessage& VirtualizeCachedMessage)
```

Лямбда AST · строки 25–40

```
24 Захват лямбды — [this]
26 Вызывает UpdateDeviceEntry(VirtualizeCachedMessage.DeviceId, VirtualizeCachedMessage.PlayOrder, [&VirtualizeCachedMessage](TSharedPtr<FVirtualLoopDashboardEntry>& Entry) { if (!Entry.IsValid()) { Entry = MakeShared<FVirtualLoopDashboardEntry>(); Entry->DeviceId = VirtualizeCachedMessage.DeviceId; Entry->PlayOrder = VirtualizeCachedMessage.PlayOrder; } Entry->Timestamp = VirtualizeCachedMessage.Timestamp; Entry->Name = *VirtualizeCachedMessage.Name; Entry->ComponentId = VirtualizeCachedMessage.ComponentId; })
```

<a id="sym-100067"></a>

## UE::Audio::Insights::FVirtualLoopTraceProvider::OnTimingViewTimeMarkerChanged::__anon4f00266d0102::__anon4f00266d0202

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/VirtualLoopTraceProvider.cpp, строка 27 · function

```
UE::Audio::Insights::FVirtualLoopTraceProvider::OnTimingViewTimeMarkerChanged::__anon4f00266d0102::__anon4f00266d0202(TSharedPtr<FVirtualLoopDashboardEntry>& Entry)
```

Лямбда AST · строки 27–39

```
26 Захват лямбды — [&VirtualizeCachedMessage]
28 Если (!Entry.IsValid())
30   Записывает в Entry значение MakeShared<FVirtualLoopDashboardEntry>()
31   Записывает в Entry->DeviceId значение VirtualizeCachedMessage.DeviceId
32   Записывает в Entry->PlayOrder значение VirtualizeCachedMessage.PlayOrder
35 Записывает в Entry->Timestamp значение VirtualizeCachedMessage.Timestamp
37 Записывает в Entry->Name значение *VirtualizeCachedMessage.Name
38 Записывает в Entry->ComponentId значение VirtualizeCachedMessage.ComponentId
```

<a id="sym-100068"></a>

## UE::Audio::Insights::FVirtualLoopTraceProvider::OnTimingViewTimeMarkerChanged::__anon4f00266d0302

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/VirtualLoopTraceProvider.cpp, строка 43 · function

```
UE::Audio::Insights::FVirtualLoopTraceProvider::OnTimingViewTimeMarkerChanged::__anon4f00266d0302(const FVirtualLoopStopOrRealizeMessage& StopOrRealizeCachedMessage)
```

Лямбда AST · строки 43–50

```
42 Захват лямбды — [this]
44 Объявляет — auto* OutEntry = FindDeviceEntry(StopOrRealizeCachedMessage.DeviceId, StopOrRealizeCachedMessage.PlayOrder);
46 Если (OutEntry && (*OutEntry)->Timestamp < StopOrRealizeCachedMessage.Timestamp)
48   Вызывает RemoveDeviceEntry(StopOrRealizeCachedMessage.DeviceId, StopOrRealizeCachedMessage.PlayOrder)
```

<a id="sym-100069"></a>

## UE::Audio::Insights::FVirtualLoopTraceProvider::OnTimingViewTimeMarkerChanged::__anon4f00266d0402

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/VirtualLoopTraceProvider.cpp, строка 64 · function

```
UE::Audio::Insights::FVirtualLoopTraceProvider::OnTimingViewTimeMarkerChanged::__anon4f00266d0402(const FVirtualLoopVirtualizeMessage& VirtualizeCachedMessage)
```

Лямбда AST · строки 64–66

```
63 Захват лямбды — [&ProcessVirtualizeMessage]
65 Вызывает ProcessVirtualizeMessage(VirtualizeCachedMessage)
```

<a id="sym-100070"></a>

## UE::Audio::Insights::FVirtualLoopTraceProvider::OnTimingViewTimeMarkerChanged::__anon4f00266d0502

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/VirtualLoopTraceProvider.cpp, строка 70 · function

```
UE::Audio::Insights::FVirtualLoopTraceProvider::OnTimingViewTimeMarkerChanged::__anon4f00266d0502(const FVirtualLoopStopOrRealizeMessage& StopOrRealizeCachedMessage)
```

Лямбда AST · строки 70–72

```
69 Захват лямбды — [&ProcessStopOrRealizeMessage]
71 Вызывает ProcessStopOrRealizeMessage(StopOrRealizeCachedMessage)
```

<a id="sym-100071"></a>

## UE::Audio::Insights::FVirtualLoopTraceProvider::CollectParamsForTimestamp

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/VirtualLoopTraceProvider.cpp, строка 80 · function

```
void UE::Audio::Insights::FVirtualLoopTraceProvider::CollectParamsForTimestamp(const double InTimeMarker)
```

AST · строки 80–135

```
82 Объявляет — const FDeviceData* DeviceData = FindFilteredDeviceData();
83 Если (DeviceData == nullptr)
85   Завершает вызов без значения
89 Операция — struct CachedEntryInfo { TOptional<FVirtualLoopUpdateMessage> UpdateMessage; }
94 Объявляет — TArray<uint32> PlayOrderArray;
95 Вызывает DeviceData->GenerateKeyArray(PlayOrderArray)
97 Объявляет — TArray<CachedEntryInfo> CachedEntryInfos;
98 Вызывает CachedEntryInfos.SetNum(PlayOrderArray.Num())
100 Объявляет — const FAudioInsightsCacheManager& CacheManager = FAudioInsightsModule::GetChecked().GetCacheManager();
102 Вызывает ParallelFor(PlayOrderArray.Num(), [&PlayOrderArray, &CachedEntryInfos, &CacheManager, InTimeMarker, this](const int32 Index) { const uint32 PlayOrder = PlayOrderArray[Index]; const FVirtualLoopUpdateMessage* FoundUpdateCachedMessage = CacheManager.FindClosestMessage<FVirtualLoopUpdateMessage>(VirtualLoopMessageNames::Update, InTimeMarker, PlayOrder); if (FoundUpdateCachedMessage) { CachedEntryInfos[Index].UpdateMessage = *FoundUpdateCachedMessage; } })
114 Перебор — for (const CachedEntryInfo& CachedEntryInfo : CachedEntryInfos)
116   Если (CachedEntryInfo.UpdateMessage.IsSet())
118     Объявляет — const FVirtualLoopUpdateMessage& VirtualLoopUpdateMessage = CachedEntryInfo.UpdateMessage.GetValue();
120     Вызывает UpdateDeviceEntry(VirtualLoopUpdateMessage.DeviceId, VirtualLoopUpdateMessage.PlayOrder, [&VirtualLoopUpdateMessage](TSharedPtr<FVirtualLoopDashboardEntry>& Entry) { if (ensure(Entry.IsValid())) { Entry->Timestamp = VirtualLoopUpdateMessage.Timestamp; Entry->PlaybackTime = VirtualLoopUpdateMessage.PlaybackTime; Entry->TimeVirtualized = VirtualLoopUpdateMessage.TimeVirtualized; Entry->UpdateInterval = VirtualLoopUpdateMessage.UpdateInterval; Entry->Location = FVector{ VirtualLoopUpdateMessage.LocationX, VirtualLoopUpdateMessage.LocationY, VirtualLoopUpdateMessage.LocationZ }; Entry->Rotator = FRotator{ VirtualLoopUpdateMessage.RotatorPitch, VirtualLoopUpdateMessage.RotatorYaw, VirtualLoopUpdateMessage.RotatorRoll }; } })
```

<a id="sym-100072"></a>

## UE::Audio::Insights::FVirtualLoopTraceProvider::CollectParamsForTimestamp::__anon4f00266d0602

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/VirtualLoopTraceProvider.cpp, строка 103 · function

```
UE::Audio::Insights::FVirtualLoopTraceProvider::CollectParamsForTimestamp::__anon4f00266d0602(const int32 Index)
```

Лямбда AST · строки 103–111

```
102 Захват лямбды — [&PlayOrderArray, &CachedEntryInfos, &CacheManager, InTimeMarker, this]
104 Объявляет — const uint32 PlayOrder = PlayOrderArray[Index];
106 Объявляет — const FVirtualLoopUpdateMessage* FoundUpdateCachedMessage = CacheManager.FindClosestMessage<FVirtualLoopUpdateMessage>(VirtualLoopMessageNames::Update, InTimeMarker, PlayOrder);
107 Если (FoundUpdateCachedMessage)
109   Записывает в CachedEntryInfos[Index].UpdateMessage значение *FoundUpdateCachedMessage
```

<a id="sym-100073"></a>

## UE::Audio::Insights::FVirtualLoopTraceProvider::CollectParamsForTimestamp::__anon4f00266d0702

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/VirtualLoopTraceProvider.cpp, строка 121 · function

```
UE::Audio::Insights::FVirtualLoopTraceProvider::CollectParamsForTimestamp::__anon4f00266d0702(TSharedPtr<FVirtualLoopDashboardEntry>& Entry)
```

Лямбда AST · строки 121–132

```
120 Захват лямбды — [&VirtualLoopUpdateMessage]
122 Если (ensure(Entry.IsValid()))
124   Записывает в Entry->Timestamp значение VirtualLoopUpdateMessage.Timestamp
126   Записывает в Entry->PlaybackTime значение VirtualLoopUpdateMessage.PlaybackTime
127   Записывает в Entry->TimeVirtualized значение VirtualLoopUpdateMessage.TimeVirtualized
128   Записывает в Entry->UpdateInterval значение VirtualLoopUpdateMessage.UpdateInterval
129   Записывает в Entry->Location значение FVector{ VirtualLoopUpdateMessage.LocationX, VirtualLoopUpdateMessage.LocationY, VirtualLoopUpdateMessage.LocationZ }
130   Записывает в Entry->Rotator значение FRotator{ VirtualLoopUpdateMessage.RotatorPitch, VirtualLoopUpdateMessage.RotatorYaw, VirtualLoopUpdateMessage.RotatorRoll }
```

<a id="sym-100074"></a>

## UE::Audio::Insights::FVirtualLoopTraceProvider::ProcessMessages

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/VirtualLoopTraceProvider.cpp, строка 137 · function

```
bool UE::Audio::Insights::FVirtualLoopTraceProvider::ProcessMessages()
```

AST · строки 137–201

```
139 Объявляет — auto RemoveEntryFunc = [this](const FVirtualLoopStopOrRealizeMessage& Msg, TSharedPtr<FVirtualLoopDashboardEntry>* OutEntry) { if (OutEntry && (*OutEntry)->Timestamp < Msg.Timestamp) { RemoveDeviceEntry(Msg.DeviceId, Msg.PlayOrder); } };
147 Объявляет — auto GetEntryFunc = [this](const FVirtualLoopMessageBase& Msg) { return FindDeviceEntry(Msg.DeviceId, Msg.PlayOrder); };
152 Объявляет — auto BumpEntryFunc = [this](const FVirtualLoopMessageBase& Msg) { TSharedPtr<FVirtualLoopDashboardEntry>* ToReturn = nullptr; UpdateDeviceEntry(Msg.DeviceId, Msg.PlayOrder, [&ToReturn, &Msg](TSharedPtr<FVirtualLoopDashboardEntry>& Entry) { if (!Entry.IsValid()) { Entry = MakeShared<FVirtualLoopDashboardEntry>(); Entry->DeviceId = Msg.DeviceId; Entry->PlayOrder = Msg.PlayOrder; } Entry->Timestamp = Msg.Timestamp; ToReturn = &Entry; }); return ToReturn; };
171 Вызывает ProcessMessageQueue<FVirtualLoopVirtualizeMessage>(TraceMessages.VirtualizeMessages, BumpEntryFunc, [this](const FVirtualLoopVirtualizeMessage& Msg, TSharedPtr<FVirtualLoopDashboardEntry>* OutEntry) { FVirtualLoopDashboardEntry& EntryRef = *OutEntry->Get(); EntryRef.Name = Msg.Name; EntryRef.ComponentId = Msg.ComponentId; })
180 Вызывает ProcessMessageQueue<FVirtualLoopUpdateMessage>(TraceMessages.UpdateMessages, GetEntryFunc, [this](const FVirtualLoopUpdateMessage& Msg, TSharedPtr<FVirtualLoopDashboardEntry>* OutEntry) { if (OutEntry) { FVirtualLoopDashboardEntry& EntryRef = *OutEntry->Get(); EntryRef.Timestamp = Msg.Timestamp; EntryRef.PlaybackTime = Msg.PlaybackTime; EntryRef.TimeVirtualized = Msg.TimeVirtualized; EntryRef.UpdateInterval = Msg.UpdateInterval; EntryRef.Location = FVector{ Msg.LocationX, Msg.LocationY, Msg.LocationZ }; EntryRef.Rotator = FRotator{ Msg.RotatorPitch, Msg.RotatorYaw, Msg.RotatorRoll }; } })
198 Вызывает ProcessMessageQueue<FVirtualLoopStopOrRealizeMessage>(TraceMessages.StopOrRealizeMessages, GetEntryFunc, RemoveEntryFunc)
200 Возвращает true
```

<a id="sym-100075"></a>

## UE::Audio::Insights::FVirtualLoopTraceProvider::ProcessMessages::__anon4f00266d0802

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/VirtualLoopTraceProvider.cpp, строка 140 · function

```
UE::Audio::Insights::FVirtualLoopTraceProvider::ProcessMessages::__anon4f00266d0802(const FVirtualLoopStopOrRealizeMessage& Msg, TSharedPtr<FVirtualLoopDashboardEntry>* OutEntry)
```

Лямбда AST · строки 140–145

```
139 Захват лямбды — [this]
141 Если (OutEntry && (*OutEntry)->Timestamp < Msg.Timestamp)
143   Вызывает RemoveDeviceEntry(Msg.DeviceId, Msg.PlayOrder)
```

<a id="sym-100076"></a>

## UE::Audio::Insights::FVirtualLoopTraceProvider::ProcessMessages::__anon4f00266d0902

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/VirtualLoopTraceProvider.cpp, строка 148 · function

```
UE::Audio::Insights::FVirtualLoopTraceProvider::ProcessMessages::__anon4f00266d0902(const FVirtualLoopMessageBase& Msg)
```

Лямбда AST · строки 148–150

```
147 Захват лямбды — [this]
149 Возвращает FindDeviceEntry(Msg.DeviceId, Msg.PlayOrder)
```

<a id="sym-100077"></a>

## UE::Audio::Insights::FVirtualLoopTraceProvider::ProcessMessages::__anon4f00266d0a02

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/VirtualLoopTraceProvider.cpp, строка 153 · function

```
UE::Audio::Insights::FVirtualLoopTraceProvider::ProcessMessages::__anon4f00266d0a02(const FVirtualLoopMessageBase& Msg)
```

Лямбда AST · строки 153–169

```
152 Захват лямбды — [this]
154 Объявляет — TSharedPtr<FVirtualLoopDashboardEntry>* ToReturn = nullptr;
155 Вызывает UpdateDeviceEntry(Msg.DeviceId, Msg.PlayOrder, [&ToReturn, &Msg](TSharedPtr<FVirtualLoopDashboardEntry>& Entry) { if (!Entry.IsValid()) { Entry = MakeShared<FVirtualLoopDashboardEntry>(); Entry->DeviceId = Msg.DeviceId; Entry->PlayOrder = Msg.PlayOrder; } Entry->Timestamp = Msg.Timestamp; ToReturn = &Entry; })
168 Возвращает ToReturn
```

<a id="sym-100078"></a>

## UE::Audio::Insights::FVirtualLoopTraceProvider::ProcessMessages::__anon4f00266d0a02::__anon4f00266d0b02

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/VirtualLoopTraceProvider.cpp, строка 156 · function

```
UE::Audio::Insights::FVirtualLoopTraceProvider::ProcessMessages::__anon4f00266d0a02::__anon4f00266d0b02(TSharedPtr<FVirtualLoopDashboardEntry>& Entry)
```

Лямбда AST · строки 156–166

```
155 Захват лямбды — [&ToReturn, &Msg]
157 Если (!Entry.IsValid())
159   Записывает в Entry значение MakeShared<FVirtualLoopDashboardEntry>()
160   Записывает в Entry->DeviceId значение Msg.DeviceId
161   Записывает в Entry->PlayOrder значение Msg.PlayOrder
163 Записывает в Entry->Timestamp значение Msg.Timestamp
165 Записывает в ToReturn значение &Entry
```

<a id="sym-100079"></a>

## UE::Audio::Insights::FVirtualLoopTraceProvider::ProcessMessages::__anon4f00266d0c02

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/VirtualLoopTraceProvider.cpp, строка 174 · function

```
UE::Audio::Insights::FVirtualLoopTraceProvider::ProcessMessages::__anon4f00266d0c02(const FVirtualLoopVirtualizeMessage& Msg, TSharedPtr<FVirtualLoopDashboardEntry>* OutEntry)
```

Лямбда AST · строки 174–178

```
173 Захват лямбды — [this]
175 Объявляет — FVirtualLoopDashboardEntry& EntryRef = *OutEntry->Get();
176 Записывает в EntryRef.Name значение Msg.Name
177 Записывает в EntryRef.ComponentId значение Msg.ComponentId
```

<a id="sym-100080"></a>

## UE::Audio::Insights::FVirtualLoopTraceProvider::ProcessMessages::__anon4f00266d0d02

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/VirtualLoopTraceProvider.cpp, строка 183 · function

```
UE::Audio::Insights::FVirtualLoopTraceProvider::ProcessMessages::__anon4f00266d0d02(const FVirtualLoopUpdateMessage& Msg, TSharedPtr<FVirtualLoopDashboardEntry>* OutEntry)
```

Лямбда AST · строки 183–196

```
182 Захват лямбды — [this]
184 Если (OutEntry)
186   Объявляет — FVirtualLoopDashboardEntry& EntryRef = *OutEntry->Get();
188   Записывает в EntryRef.Timestamp значение Msg.Timestamp
190   Записывает в EntryRef.PlaybackTime значение Msg.PlaybackTime
191   Записывает в EntryRef.TimeVirtualized значение Msg.TimeVirtualized
192   Записывает в EntryRef.UpdateInterval значение Msg.UpdateInterval
193   Записывает в EntryRef.Location значение FVector{ Msg.LocationX, Msg.LocationY, Msg.LocationZ }
194   Записывает в EntryRef.Rotator значение FRotator{ Msg.RotatorPitch, Msg.RotatorYaw, Msg.RotatorRoll }
```

<a id="sym-100081"></a>

## UE::Audio::Insights::FVirtualLoopTraceProvider::ConstructAnalyzer

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/VirtualLoopTraceProvider.cpp, строка 203 · function

```
UE::Trace::IAnalyzer * UE::Audio::Insights::FVirtualLoopTraceProvider::ConstructAnalyzer(TraceServices::IAnalysisSession & InSession)
```

AST с фрагментами · строки 203–280

```
205 Операция — class FVirtualLoopTraceAnalyzer : public FTraceAnalyzerBase { public: FVirtualLoopTraceAnalyzer(TSharedRef<FVirtualLoopTraceProvider> InProvider, TraceServices::IAnalysisSession& InSession) : FTraceAnalyzerBase(InProvider) , Session(InSession) { } virtual void OnAnalysisBegin(const FOnAnalysisContext& Context) override { FTraceAnalyzerBase::OnAnalysisBegin(Context); UE::Trace::IAnalyzer::FInterfaceBuilder& Builder = Context.InterfaceBuilder; Builder.RouteEvent(RouteId_Stop, "Audio", "VirtualLoopStopOrRealize"); Builder.RouteEvent(RouteId_Update, "Audio", "VirtualLoopUpdate"); Builder.RouteEvent(RouteId_Virtualize, "Audio", "VirtualLoopVirtualize"); Builder.RouteEvent(RouteId_IsStillVirtualizedPing, "Audio", "VirtualLoopIsVirtualizedPing"); } virtual bool OnHandleEvent(uint16 RouteId, EStyle Style, const FOnEventContext& Context) override { LLM_SCOPE_BYNAME(TEXT("Insights/FVirtualLoopTraceAnalyzer")); FVirtualLoopMessages& Messages = GetProvider<FVirtualLoopTraceProvider>().TraceMessages; switch (RouteId) { case RouteId_Virtualize: case RouteId_IsStillVirtualizedPing: { CacheMessage<FVirtualLoopVirtualizeMessage>(Context, Messages.VirtualizeMessages); break; } case RouteId_Stop: { CacheMessage<FVirtualLoopStopOrRealizeMessage>(Context, Messages.StopOrRealizeMessages); break; } case RouteId_Update: { CacheMessage<FVirtualLoopUpdateMessage>(Context, Messages.UpdateMessages); break; } default: { return OnEventFailure(RouteId, Style, Context); } } const double Timestamp = Context.EventTime.AsSeconds(Context.EventData.GetValue<uint64>("Timestamp")); { TraceServices::FAnalysisSessionEditScope SessionEditScope(Session); Session.UpdateDurationSeconds(Timestamp); } return OnEventSuccess(RouteId, Style, Context); } private: enum : uint16 { RouteId_Virtualize, RouteId_Update, RouteId_Stop, RouteId_IsStillVirtualizedPing }; TraceServices::IAnalysisSession& Session; }
279 Возвращает new FVirtualLoopTraceAnalyzer(AsShared(), InSession)
```

<a id="sym-100082"></a>

## UE::Audio::Insights::FVirtualLoopTraceProvider::ConstructAnalyzer::FVirtualLoopTraceAnalyzer::FVirtualLoopTraceAnalyzer

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/VirtualLoopTraceProvider.cpp, строка 208 · function

```
UE::Audio::Insights::FVirtualLoopTraceProvider::ConstructAnalyzer::FVirtualLoopTraceAnalyzer::FVirtualLoopTraceAnalyzer(TSharedRef<FVirtualLoopTraceProvider> InProvider,TraceServices::IAnalysisSession & InSession)
```

AST · строки 208–212

```
209 Инициализирует — : FTraceAnalyzerBase(InProvider) , Session(InSession)
211 Пустое тело функции.
```

<a id="sym-100083"></a>

## UE::Audio::Insights::FVirtualLoopTraceProvider::ConstructAnalyzer::FVirtualLoopTraceAnalyzer::OnAnalysisBegin

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/VirtualLoopTraceProvider.cpp, строка 214 · function

```
void UE::Audio::Insights::FVirtualLoopTraceProvider::ConstructAnalyzer::FVirtualLoopTraceAnalyzer::OnAnalysisBegin(const FOnAnalysisContext & Context)
```

AST · строки 214–223

```
216 Вызывает FTraceAnalyzerBase::OnAnalysisBegin(Context)
218 Объявляет — UE::Trace::IAnalyzer::FInterfaceBuilder& Builder = Context.InterfaceBuilder;
219 Вызывает Builder.RouteEvent(RouteId_Stop, "Audio", "VirtualLoopStopOrRealize")
220 Вызывает Builder.RouteEvent(RouteId_Update, "Audio", "VirtualLoopUpdate")
221 Вызывает Builder.RouteEvent(RouteId_Virtualize, "Audio", "VirtualLoopVirtualize")
222 Вызывает Builder.RouteEvent(RouteId_IsStillVirtualizedPing, "Audio", "VirtualLoopIsVirtualizedPing")
```

<a id="sym-100084"></a>

## UE::Audio::Insights::FVirtualLoopTraceProvider::ConstructAnalyzer::FVirtualLoopTraceAnalyzer::OnHandleEvent

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/VirtualLoopTraceProvider.cpp, строка 225 · function

```
bool UE::Audio::Insights::FVirtualLoopTraceProvider::ConstructAnalyzer::FVirtualLoopTraceAnalyzer::OnHandleEvent(uint16 RouteId,EStyle Style,const FOnEventContext & Context)
```

AST · строки 225–265

```
227 Вызывает LLM_SCOPE_BYNAME(TEXT("Insights/FVirtualLoopTraceAnalyzer"))
229 Объявляет — FVirtualLoopMessages& Messages = GetProvider<FVirtualLoopTraceProvider>().TraceMessages;
230 Выбор ветви — switch (RouteId)
232   Ветка RouteId_Virtualize
233   Ветка RouteId_IsStillVirtualizedPing
235     Вызывает CacheMessage<FVirtualLoopVirtualizeMessage>(Context, Messages.VirtualizeMessages)
236     Выходит из ближайшего цикла или switch — break;
239   Ветка RouteId_Stop
241     Вызывает CacheMessage<FVirtualLoopStopOrRealizeMessage>(Context, Messages.StopOrRealizeMessages)
242     Выходит из ближайшего цикла или switch — break;
245   Ветка RouteId_Update
247     Вызывает CacheMessage<FVirtualLoopUpdateMessage>(Context, Messages.UpdateMessages)
248     Выходит из ближайшего цикла или switch — break;
251   Ветка default
253     Возвращает OnEventFailure(RouteId, Style, Context)
257 Объявляет — const double Timestamp = Context.EventTime.AsSeconds(Context.EventData.GetValue<uint64>("Timestamp"));
260 Объявляет — TraceServices::FAnalysisSessionEditScope SessionEditScope(Session);
261 Вызывает Session.UpdateDurationSeconds(Timestamp)
264 Возвращает OnEventSuccess(RouteId, Style, Context)
```

<a id="sym-100085"></a>

## UE::Audio::Insights::FVirtualLoopTraceProvider::FVirtualLoopTraceProvider

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/VirtualLoopTraceProvider.h, строка 15 · function

```
UE::Audio::Insights::FVirtualLoopTraceProvider::FVirtualLoopTraceProvider()
```

AST · строки 15–19

```
16 Инициализирует — : TDeviceDataMapTraceProvider<uint32, TSharedPtr<FVirtualLoopDashboardEntry>>(GetName_Static())
17 Пустое тело функции.
```

<a id="sym-100086"></a>

## UE::Audio::Insights::FVirtualLoopTraceProvider::~FVirtualLoopTraceProvider

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/VirtualLoopTraceProvider.h, строка 21 · prototype

```
UE::Audio::Insights::FVirtualLoopTraceProvider::~FVirtualLoopTraceProvider()
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-100087"></a>

## UE::Audio::Insights::FVirtualLoopTraceProvider::ConstructAnalyzer

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/VirtualLoopTraceProvider.h, строка 22 · prototype

```
UE::Trace::IAnalyzer * UE::Audio::Insights::FVirtualLoopTraceProvider::ConstructAnalyzer(TraceServices::IAnalysisSession & InSession)
```

[Разбор связанной реализации](symbols-0101.md#sym-100081)

<a id="sym-100088"></a>

## UE::Audio::Insights::FVirtualLoopTraceProvider::GetName_Static

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/VirtualLoopTraceProvider.h, строка 24 · prototype

```
FName UE::Audio::Insights::FVirtualLoopTraceProvider::GetName_Static()
```

[Разбор связанной реализации](symbols-0101.md#sym-100064)

<a id="sym-100089"></a>

## UE::Audio::Insights::FVirtualLoopTraceProvider::OnTimingViewTimeMarkerChanged

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/VirtualLoopTraceProvider.h, строка 27 · prototype

```
void UE::Audio::Insights::FVirtualLoopTraceProvider::OnTimingViewTimeMarkerChanged(double TimeMarker)
```

[Разбор связанной реализации](symbols-0101.md#sym-100065)

<a id="sym-100090"></a>

## UE::Audio::Insights::FVirtualLoopTraceProvider::CollectParamsForTimestamp

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/VirtualLoopTraceProvider.h, строка 28 · prototype

```
void UE::Audio::Insights::FVirtualLoopTraceProvider::CollectParamsForTimestamp(const double InTimeMarker)
```

[Разбор связанной реализации](symbols-0101.md#sym-100071)

<a id="sym-100091"></a>

## UE::Audio::Insights::FVirtualLoopTraceProvider::ProcessMessages

Plugins/AudioInsights/Source/AudioInsights/Private/Providers/VirtualLoopTraceProvider.h, строка 30 · prototype

```
bool UE::Audio::Insights::FVirtualLoopTraceProvider::ProcessMessages()
```

[Разбор связанной реализации](symbols-0101.md#sym-100074)

<a id="sym-100092"></a>

## FSignalFlowNodeDetailFilterSettings::GetParameterIsVisible

Plugins/AudioInsights/Source/AudioInsights/Private/Settings/SignalFlowSettings.cpp, строка 15 · function

```
bool FSignalFlowNodeDetailFilterSettings::GetParameterIsVisible(const UE::Audio::Insights::ESignalFlowNodeDetailParam Param) const
```

AST · строки 15–60

```
17 Объявляет — using namespace UE::Audio::Insights;
19 Выбор ветви — switch (Param)
21   Ветка ESignalFlowNodeDetailParam::Amplitude
22     Возвращает bAmplitude
24   Ветка ESignalFlowNodeDetailParam::Volume
25     Возвращает bVolume
27   Ветка ESignalFlowNodeDetailParam::Pitch
28     Возвращает bPitch
30   Ветка ESignalFlowNodeDetailParam::LPFFreq
31     Возвращает bLPFFreq
33   Ветка ESignalFlowNodeDetailParam::HPFFreq
34     Возвращает bHPFFreq
36   Ветка ESignalFlowNodeDetailParam::Priority
37     Возвращает bPriority
39   Ветка ESignalFlowNodeDetailParam::Distance
40     Возвращает bDistance
42   Ветка ESignalFlowNodeDetailParam::Attenuation
43     Возвращает bDistanceOcclusionAttenuation
45   Ветка ESignalFlowNodeDetailParam::RelativeRenderCost
46     Возвращает bRelativeRenderCost
48   Ветка ESignalFlowNodeDetailParam::AudioComponentName
49     Возвращает bAudioComponentName
51   Ветка ESignalFlowNodeDetailParam::SendOutputVolume
52     Возвращает bSendOutputVolume
54   Ветка default
55     Вызывает ensureMsgf(false, TEXT("Unrecognized ESignalFlowNodeDetailParam value"))
56     Выходит из ближайшего цикла или switch — break;
59 Возвращает false
```

<a id="sym-100093"></a>

## FSignalFlowNodeDetailFilterSettings::GetNumVisibleParams

Plugins/AudioInsights/Source/AudioInsights/Private/Settings/SignalFlowSettings.cpp, строка 62 · function

```
int32 FSignalFlowNodeDetailFilterSettings::GetNumVisibleParams(const TSet<UE::Audio::Insights::ESignalFlowNodeDetailParam> & IgnoredParams) const
```

AST · строки 62–79

```
64 Объявляет — using namespace UE::Audio::Insights;
66 Объявляет — int32 NumVisibleParams = 0;
68 Объявляет — const int32 NumFilters = static_cast<int32>(ESignalFlowNodeDetailParam::MAX);
69 Цикл — for (uint8 FilterID = 0u; FilterID < NumFilters; ++FilterID)
71   Объявляет — const ESignalFlowNodeDetailParam ParamType = static_cast<ESignalFlowNodeDetailParam>(FilterID);
72   Если (!IgnoredParams.Contains(ParamType) && GetParameterIsVisible(ParamType))
74     Операция — NumVisibleParams++
78 Возвращает NumVisibleParams
```

<a id="sym-100094"></a>

## FSignalFlowNodeDetailFilterSettings::GetShowAllNodeDetailFiltersCheckboxState

Plugins/AudioInsights/Source/AudioInsights/Private/Settings/SignalFlowSettings.cpp, строка 81 · function

```
ECheckBoxState FSignalFlowNodeDetailFilterSettings::GetShowAllNodeDetailFiltersCheckboxState() const
```

AST · строки 81–99

```
83 Объявляет — using namespace UE::Audio::Insights;
85 Объявляет — const int32 NumVisibleParams = GetNumVisibleParams();
87 Если (NumVisibleParams == 0)
89   Возвращает ECheckBoxState::Unchecked
92 Объявляет — const int32 NumFilters = static_cast<int32>(ESignalFlowNodeDetailParam::MAX);
93 Если (NumVisibleParams == NumFilters)
95   Возвращает ECheckBoxState::Checked
98 Возвращает ECheckBoxState::Undetermined
```

<a id="sym-100095"></a>

## FSignalFlowNodeDetailFilterSettings::ToggleEnableAllNodeDetailFilters

Plugins/AudioInsights/Source/AudioInsights/Private/Settings/SignalFlowSettings.cpp, строка 101 · function

```
void FSignalFlowNodeDetailFilterSettings::ToggleEnableAllNodeDetailFilters()
```

AST · строки 101–113

```
103 Объявляет — using namespace UE::Audio::Insights;
105 Объявляет — const bool bAllFiltersAreEnabled = GetShowAllNodeDetailFiltersCheckboxState() == ECheckBoxState::Checked;
107 Объявляет — const int32 NumFilters = static_cast<int32>(ESignalFlowNodeDetailParam::MAX);
109 Цикл — for (int32 FilterID = 0; FilterID < NumFilters; ++FilterID)
111   Вызывает SetParameterVisibility(static_cast<ESignalFlowNodeDetailParam>(FilterID), !bAllFiltersAreEnabled)
```

<a id="sym-100096"></a>

## FSignalFlowNodeDetailFilterSettings::SetParameterVisibility

Plugins/AudioInsights/Source/AudioInsights/Private/Settings/SignalFlowSettings.cpp, строка 115 · function

```
void FSignalFlowNodeDetailFilterSettings::SetParameterVisibility(const UE::Audio::Insights::ESignalFlowNodeDetailParam Param,const bool bIsVisible)
```

AST · строки 115–169

```
117 Объявляет — using namespace UE::Audio::Insights;
119 Выбор ветви — switch (Param)
121   Ветка ESignalFlowNodeDetailParam::Amplitude
122     Записывает в bAmplitude значение bIsVisible
123     Выходит из ближайшего цикла или switch — break;
125   Ветка ESignalFlowNodeDetailParam::Volume
126     Записывает в bVolume значение bIsVisible
127     Выходит из ближайшего цикла или switch — break;
129   Ветка ESignalFlowNodeDetailParam::Pitch
130     Записывает в bPitch значение bIsVisible
131     Выходит из ближайшего цикла или switch — break;
133   Ветка ESignalFlowNodeDetailParam::LPFFreq
134     Записывает в bLPFFreq значение bIsVisible
135     Выходит из ближайшего цикла или switch — break;
137   Ветка ESignalFlowNodeDetailParam::HPFFreq
138     Записывает в bHPFFreq значение bIsVisible
139     Выходит из ближайшего цикла или switch — break;
141   Ветка ESignalFlowNodeDetailParam::Priority
142     Записывает в bPriority значение bIsVisible
143     Выходит из ближайшего цикла или switch — break;
145   Ветка ESignalFlowNodeDetailParam::Distance
146     Записывает в bDistance значение bIsVisible
147     Выходит из ближайшего цикла или switch — break;
149   Ветка ESignalFlowNodeDetailParam::Attenuation
150     Записывает в bDistanceOcclusionAttenuation значение bIsVisible
151     Выходит из ближайшего цикла или switch — break;
153   Ветка ESignalFlowNodeDetailParam::RelativeRenderCost
154     Записывает в bRelativeRenderCost значение bIsVisible
155     Выходит из ближайшего цикла или switch — break;
157   Ветка ESignalFlowNodeDetailParam::AudioComponentName
158     Записывает в bAudioComponentName значение bIsVisible
159     Выходит из ближайшего цикла или switch — break;
161   Ветка ESignalFlowNodeDetailParam::SendOutputVolume
162     Записывает в bSendOutputVolume значение bIsVisible
163     Выходит из ближайшего цикла или switch — break;
165   Ветка default
166     Вызывает ensureMsgf(false, TEXT("Unrecognized ESignalFlowNodeDetailParam value"))
167     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-100097"></a>

## FVisibleColumnsSettings::GetIsVisible

Plugins/AudioInsights/Source/AudioInsights/Private/Settings/VisibleColumnsSettings.cpp, строка 4 · function

```
bool FVisibleColumnsSettings::GetIsVisible(const FName & ColumnId) const
```

AST · строки 4–24

```
6 Объявляет — const FName PropertyName(TEXT("b") + ColumnId.ToString());
7 Если (const FProperty* Property = FindProperty(PropertyName))
9   Если (const FBoolProperty* BoolProperty = CastField<FBoolProperty>(Property))
11     Возвращает BoolProperty->GetPropertyValue_InContainer(this)
13   Иначе
15     Вызывает ensureMsgf(false, TEXT("VisibleColumns setting for ColumnId %s found, but is incorrectly typed (should be a boolean)."), *ColumnId.ToString())
18 Иначе
20   Вызывает ensureMsgf(false, TEXT("No VisibleColumns setting for ColumnId: %s"), *ColumnId.ToString())
23 Возвращает false
```

<a id="sym-100098"></a>

## FVisibleColumnsSettings::SetIsVisible

Plugins/AudioInsights/Source/AudioInsights/Private/Settings/VisibleColumnsSettings.cpp, строка 26 · function

```
void FVisibleColumnsSettings::SetIsVisible(const FName & ColumnId,const bool bIsVisible)
```

AST · строки 26–44

```
28 Объявляет — const FName PropertyName(TEXT("b") + ColumnId.ToString());
29 Если (const FProperty* Property = FindProperty(PropertyName))
31   Если (const FBoolProperty* BoolProperty = CastField<FBoolProperty>(Property))
33     Вызывает BoolProperty->SetPropertyValue_InContainer(this, bIsVisible)
35   Иначе
37     Вызывает ensureMsgf(false, TEXT("VisibleColumns setting for ColumnId %s found, but is incorrectly typed (should be a boolean)."), *ColumnId.ToString())
40 Иначе
42   Вызывает ensureMsgf(false, TEXT("No VisibleColumns setting for ColumnId: %s"), *ColumnId.ToString())
```

<a id="sym-100099"></a>

## UE::Audio::Insights::FSignalFlowEditorCommands::FSignalFlowEditorCommands

Plugins/AudioInsights/Source/AudioInsights/Private/SignalFlowEditorCommands.cpp, строка 12 · function

```
UE::Audio::Insights::FSignalFlowEditorCommands::FSignalFlowEditorCommands()
```

AST · строки 12–15

```
13 Инициализирует — : TCommands<FSignalFlowEditorCommands>("SignalFlowEditorCommands", LOCTEXT("SignalFlowEditorCommands_ContextDescText", "Signal Flow Editor Commands"), NAME_None, UE::Audio::Insights::FSlateStyle::GetStyleName())
14 Пустое тело функции.
```

<a id="sym-100100"></a>

## UE::Audio::Insights::FSignalFlowEditorCommands::RegisterCommands

Plugins/AudioInsights/Source/AudioInsights/Private/SignalFlowEditorCommands.cpp, строка 17 · function

```
void UE::Audio::Insights::FSignalFlowEditorCommands::RegisterCommands()
```

AST · строки 17–30

```
19 Вызывает UI_COMMAND(ToggleHorizontalView, "Horizontal Flow", "Toggles between horizontally/vertically orienting the Signal Flow graph.", EUserInterfaceActionType::ToggleButton, FInputChord(EKeys::H, EModifierKey::Control))
21 Вызывает UI_COMMAND(JustifyEdge, "Edge", "Position nodes towards one edge of the graph.", EUserInterfaceActionType::RadioButton, FInputChord(EKeys::E, EModifierKey::Control))
22 Вызывает UI_COMMAND(JustifyCenter, "Center", "Position nodes around the center of the graph.", EUserInterfaceActionType::RadioButton, FInputChord(EKeys::C, EModifierKey::Control))
24 Вызывает UI_COMMAND(ShowNodeDetails, "Show Node Details", "Toggles visibility of node details.", EUserInterfaceActionType::ToggleButton, FInputChord(EKeys::D, EModifierKey::Control))
25 Вызывает UI_COMMAND(PauseOnSelect, "Pause on Select", "Toggles whether selecting a node should pause processing trace data, freezing audio insights at the latest timestamp.", EUserInterfaceActionType::ToggleButton, FInputChord(EKeys::P, EModifierKey::Control))
26 Вызывает UI_COMMAND(ToggleAnimateWires, "Animate Wires", "Toggles whether connection wire animations driven by amplitude envelope values are enabled in the Signal Flow graph.", EUserInterfaceActionType::ToggleButton, FInputChord())
28 Вызывает UI_COMMAND(CenterView, "Center View", "Focus the graph view on the selected node.", EUserInterfaceActionType::Button, FInputChord(EKeys::F, EModifierKey::Control))
29 Вызывает UI_COMMAND(ResetTimestampPause, "Reset Inspect Timestamp Signal Flow", "Resumes signal flow graph to showing the latest trace data if previously paused.", EUserInterfaceActionType::Button, FInputChord(EKeys::Escape))
```

<a id="sym-100101"></a>

## UE::Audio::Insights::FSignalFlowEditorCommands::FSignalFlowEditorCommands

Plugins/AudioInsights/Source/AudioInsights/Private/SignalFlowEditorCommands.h, строка 14 · prototype

```
UE::Audio::Insights::FSignalFlowEditorCommands::FSignalFlowEditorCommands()
```

[Разбор связанной реализации](symbols-0101.md#sym-100099)

<a id="sym-100102"></a>

## UE::Audio::Insights::FSignalFlowEditorCommands::RegisterCommands

Plugins/AudioInsights/Source/AudioInsights/Private/SignalFlowEditorCommands.h, строка 16 · prototype

```
void UE::Audio::Insights::FSignalFlowEditorCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-0101.md#sym-100100)

<a id="sym-100103"></a>

## UE::Audio::Insights::FSignalFlowEditorCommands::GetToggleHorizontalViewCommand

Plugins/AudioInsights/Source/AudioInsights/Private/SignalFlowEditorCommands.h, строка 19 · function

```
TSharedPtr<const FUICommandInfo> UE::Audio::Insights::FSignalFlowEditorCommands::GetToggleHorizontalViewCommand() const
```

AST · строки 19–19

```
19 Возвращает ToggleHorizontalView
```

<a id="sym-100104"></a>

## UE::Audio::Insights::FSignalFlowEditorCommands::GetJustifyEdgeCommand

Plugins/AudioInsights/Source/AudioInsights/Private/SignalFlowEditorCommands.h, строка 20 · function

```
TSharedPtr<const FUICommandInfo> UE::Audio::Insights::FSignalFlowEditorCommands::GetJustifyEdgeCommand() const
```

AST · строки 20–20

```
20 Возвращает JustifyEdge
```

<a id="sym-100105"></a>

## UE::Audio::Insights::FSignalFlowEditorCommands::GetJustifyCenterCommand

Plugins/AudioInsights/Source/AudioInsights/Private/SignalFlowEditorCommands.h, строка 21 · function

```
TSharedPtr<const FUICommandInfo> UE::Audio::Insights::FSignalFlowEditorCommands::GetJustifyCenterCommand() const
```

AST · строки 21–21

```
21 Возвращает JustifyCenter
```

<a id="sym-100106"></a>

## UE::Audio::Insights::FSignalFlowEditorCommands::GetShowNodeDetailsCommand

Plugins/AudioInsights/Source/AudioInsights/Private/SignalFlowEditorCommands.h, строка 22 · function

```
TSharedPtr<const FUICommandInfo> UE::Audio::Insights::FSignalFlowEditorCommands::GetShowNodeDetailsCommand() const
```

AST · строки 22–22

```
22 Возвращает ShowNodeDetails
```

<a id="sym-100107"></a>

## UE::Audio::Insights::FSignalFlowEditorCommands::GetPauseOnSelectCommand

Plugins/AudioInsights/Source/AudioInsights/Private/SignalFlowEditorCommands.h, строка 23 · function

```
TSharedPtr<const FUICommandInfo> UE::Audio::Insights::FSignalFlowEditorCommands::GetPauseOnSelectCommand() const
```

AST · строки 23–23

```
23 Возвращает PauseOnSelect
```

<a id="sym-100108"></a>

## UE::Audio::Insights::FSignalFlowEditorCommands::GetToggleAnimateWiresCommand

Plugins/AudioInsights/Source/AudioInsights/Private/SignalFlowEditorCommands.h, строка 24 · function

```
TSharedPtr<const FUICommandInfo> UE::Audio::Insights::FSignalFlowEditorCommands::GetToggleAnimateWiresCommand() const
```

AST · строки 24–24

```
24 Возвращает ToggleAnimateWires
```

<a id="sym-100109"></a>

## UE::Audio::Insights::FSignalFlowEditorCommands::GetCenterViewCommand

Plugins/AudioInsights/Source/AudioInsights/Private/SignalFlowEditorCommands.h, строка 27 · function

```
TSharedPtr<const FUICommandInfo> UE::Audio::Insights::FSignalFlowEditorCommands::GetCenterViewCommand() const
```

AST · строки 27–27

```
27 Возвращает CenterView
```

<a id="sym-100110"></a>

## UE::Audio::Insights::FSignalFlowEditorCommands::GetResetTimestampPauseCommand

Plugins/AudioInsights/Source/AudioInsights/Private/SignalFlowEditorCommands.h, строка 28 · function

```
TSharedPtr<const FUICommandInfo> UE::Audio::Insights::FSignalFlowEditorCommands::GetResetTimestampPauseCommand() const
```

AST · строки 28–28

```
28 Возвращает ResetTimestampPause
```

<a id="sym-100111"></a>

## UE::Audio::Insights::FSoundDashboardCommands::FSoundDashboardCommands

Plugins/AudioInsights/Source/AudioInsights/Private/SoundDashboardCommands.cpp, строка 12 · function

```
UE::Audio::Insights::FSoundDashboardCommands::FSoundDashboardCommands()
```

AST · строки 12–16

```
13 Инициализирует — : TCommands<FSoundDashboardCommands>("SoundDashboardCommands", LOCTEXT("SoundDashboardCommands_ContextDescText", "Sound Dashboard Commands"), NAME_None, FSlateStyle::GetStyleName())
14 Пустое тело функции.
```

<a id="sym-100112"></a>

## UE::Audio::Insights::FSoundDashboardCommands::RegisterCommands

Plugins/AudioInsights/Source/AudioInsights/Private/SoundDashboardCommands.cpp, строка 18 · function

```
void UE::Audio::Insights::FSoundDashboardCommands::RegisterCommands()
```

AST · строки 18–32

```
20 Вызывает UI_COMMAND(Pin, "Pin", "Pins the selected sound in the Pinned category.", EUserInterfaceActionType::Button, FInputChord(EKeys::P, EModifierKey::Control))
21 Вызывает UI_COMMAND(Unpin, "Unpin", "Removes the selected sound from the Pinned category.", EUserInterfaceActionType::Button, FInputChord(EKeys::U, EModifierKey::Control))
22 Вызывает UI_COMMAND(Browse, "Browse To Asset", "Browses to the selected sound asset in the content browser.", EUserInterfaceActionType::Button, FInputChord(EKeys::B, EModifierKey::Control))
23 Вызывает UI_COMMAND(Edit, "Edit", "Opens the selected sound for edit.", EUserInterfaceActionType::Button, FInputChord(EKeys::E, EModifierKey::Control))
25 Вызывает UI_COMMAND(ViewFullTree, "Tree View", "Organize sounds into categories.", EUserInterfaceActionType::RadioButton, FInputChord(EKeys::F1, EModifierKey::Control))
26 Вызывает UI_COMMAND(ViewActiveSounds, "Active Sounds", "Organize sounds into Active Sounds.", EUserInterfaceActionType::RadioButton, FInputChord(EKeys::F2, EModifierKey::Control))
27 Вызывает UI_COMMAND(ViewFlatList, "Flat List", "Display sounds as individual waves in a flat list.", EUserInterfaceActionType::RadioButton, FInputChord(EKeys::F3, EModifierKey::Control))
29 Вызывает UI_COMMAND(AutoExpandCategories, "Categories", "Auto-expand new categories.", EUserInterfaceActionType::RadioButton, FInputChord(EKeys::F1, EModifierKey::Shift))
30 Вызывает UI_COMMAND(AutoExpandEverything, "Everything", "Auto-expand all new categories and sounds.", EUserInterfaceActionType::RadioButton, FInputChord(EKeys::F2, EModifierKey::Shift))
31 Вызывает UI_COMMAND(AutoExpandNothing, "Nothing", "Don't auto-expand anything.", EUserInterfaceActionType::RadioButton, FInputChord(EKeys::F3, EModifierKey::Shift))
```

<a id="sym-100113"></a>

## UE::Audio::Insights::FSoundDashboardCommands::FSoundDashboardCommands

Plugins/AudioInsights/Source/AudioInsights/Private/SoundDashboardCommands.h, строка 14 · prototype

```
UE::Audio::Insights::FSoundDashboardCommands::FSoundDashboardCommands()
```

[Разбор связанной реализации](symbols-0101.md#sym-100111)

<a id="sym-100114"></a>

## UE::Audio::Insights::FSoundDashboardCommands::RegisterCommands

Plugins/AudioInsights/Source/AudioInsights/Private/SoundDashboardCommands.h, строка 16 · prototype

```
void UE::Audio::Insights::FSoundDashboardCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-0101.md#sym-100112)

<a id="sym-100115"></a>

## UE::Audio::Insights::FSoundDashboardCommands::GetPinCommand

Plugins/AudioInsights/Source/AudioInsights/Private/SoundDashboardCommands.h, строка 18 · function

```
TSharedPtr<const FUICommandInfo> UE::Audio::Insights::FSoundDashboardCommands::GetPinCommand() const
```

AST · строки 18–18

```
18 Возвращает Pin
```

<a id="sym-100116"></a>

## UE::Audio::Insights::FSoundDashboardCommands::GetUnpinCommand

Plugins/AudioInsights/Source/AudioInsights/Private/SoundDashboardCommands.h, строка 19 · function

```
TSharedPtr<const FUICommandInfo> UE::Audio::Insights::FSoundDashboardCommands::GetUnpinCommand() const
```

AST · строки 19–19

```
19 Возвращает Unpin
```

<a id="sym-100117"></a>

## UE::Audio::Insights::FSoundDashboardCommands::GetBrowseCommand

Plugins/AudioInsights/Source/AudioInsights/Private/SoundDashboardCommands.h, строка 20 · function

```
TSharedPtr<const FUICommandInfo> UE::Audio::Insights::FSoundDashboardCommands::GetBrowseCommand() const
```

AST · строки 20–20

```
20 Возвращает Browse
```

<a id="sym-100118"></a>

## UE::Audio::Insights::FSoundDashboardCommands::GetEditCommand

Plugins/AudioInsights/Source/AudioInsights/Private/SoundDashboardCommands.h, строка 21 · function

```
TSharedPtr<const FUICommandInfo> UE::Audio::Insights::FSoundDashboardCommands::GetEditCommand() const
```

AST · строки 21–21

```
21 Возвращает Edit
```

<a id="sym-100119"></a>

## UE::Audio::Insights::FSoundDashboardCommands::GetViewFullTreeCommand

Plugins/AudioInsights/Source/AudioInsights/Private/SoundDashboardCommands.h, строка 22 · function

```
TSharedPtr<const FUICommandInfo> UE::Audio::Insights::FSoundDashboardCommands::GetViewFullTreeCommand() const
```

AST · строки 22–22

```
22 Возвращает ViewFullTree
```

<a id="sym-100120"></a>

## UE::Audio::Insights::FSoundDashboardCommands::GetViewActiveSoundsCommand

Plugins/AudioInsights/Source/AudioInsights/Private/SoundDashboardCommands.h, строка 23 · function

```
TSharedPtr<const FUICommandInfo> UE::Audio::Insights::FSoundDashboardCommands::GetViewActiveSoundsCommand() const
```

AST · строки 23–23

```
23 Возвращает ViewActiveSounds
```

<a id="sym-100121"></a>

## UE::Audio::Insights::FSoundDashboardCommands::GetViewFlatList

Plugins/AudioInsights/Source/AudioInsights/Private/SoundDashboardCommands.h, строка 24 · function

```
TSharedPtr<const FUICommandInfo> UE::Audio::Insights::FSoundDashboardCommands::GetViewFlatList() const
```

AST · строки 24–24

```
24 Возвращает ViewFlatList
```

<a id="sym-100122"></a>

## UE::Audio::Insights::FSoundDashboardCommands::GetAutoExpandCategoriesCommand

Plugins/AudioInsights/Source/AudioInsights/Private/SoundDashboardCommands.h, строка 25 · function

```
TSharedPtr<const FUICommandInfo> UE::Audio::Insights::FSoundDashboardCommands::GetAutoExpandCategoriesCommand() const
```

AST · строки 25–25

```
25 Возвращает AutoExpandCategories
```

<a id="sym-100123"></a>

## UE::Audio::Insights::FSoundDashboardCommands::GetAutoExpandEverythingCommand

Plugins/AudioInsights/Source/AudioInsights/Private/SoundDashboardCommands.h, строка 26 · function

```
TSharedPtr<const FUICommandInfo> UE::Audio::Insights::FSoundDashboardCommands::GetAutoExpandEverythingCommand() const
```

AST · строки 26–26

```
26 Возвращает AutoExpandEverything
```

<a id="sym-100124"></a>

## UE::Audio::Insights::FSoundDashboardCommands::GetAutoExpandNothingCommand

Plugins/AudioInsights/Source/AudioInsights/Private/SoundDashboardCommands.h, строка 27 · function

```
TSharedPtr<const FUICommandInfo> UE::Audio::Insights::FSoundDashboardCommands::GetAutoExpandNothingCommand() const
```

AST · строки 27–27

```
27 Возвращает AutoExpandNothing
```

<a id="sym-100125"></a>

## UE::Audio::Insights::FSoundPlotsWidgetCommands::FSoundPlotsWidgetCommands

Plugins/AudioInsights/Source/AudioInsights/Private/SoundPlotsWidgetCommands.cpp, строка 12 · function

```
UE::Audio::Insights::FSoundPlotsWidgetCommands::FSoundPlotsWidgetCommands()
```

AST · строки 12–15

```
13 Инициализирует — : TCommands<FSoundPlotsWidgetCommands>("SoundPlotsWidgetCommands", LOCTEXT("SoundPlotsWidgetCommands_ContextDescText", "Sound Plots Widget Commands"), NAME_None, UE::Audio::Insights::FSlateStyle::GetStyleName())
14 Пустое тело функции.
```

<a id="sym-100126"></a>

## UE::Audio::Insights::FSoundPlotsWidgetCommands::RegisterCommands

Plugins/AudioInsights/Source/AudioInsights/Private/SoundPlotsWidgetCommands.cpp, строка 17 · function

```
void UE::Audio::Insights::FSoundPlotsWidgetCommands::RegisterCommands()
```

AST · строки 17–20

```
19 Вызывает UI_COMMAND(ResetInspectTimestampPlots, "Reset Inspect Timestamp Plots", "Resumes gathering the latest audio data and auto-scrolling in the Plots tab if previously paused.", EUserInterfaceActionType::Button, FInputChord(EKeys::Escape))
```

<a id="sym-100127"></a>

## UE::Audio::Insights::FSoundPlotsWidgetCommands::FSoundPlotsWidgetCommands

Plugins/AudioInsights/Source/AudioInsights/Private/SoundPlotsWidgetCommands.h, строка 14 · prototype

```
UE::Audio::Insights::FSoundPlotsWidgetCommands::FSoundPlotsWidgetCommands()
```

[Разбор связанной реализации](symbols-0101.md#sym-100125)

<a id="sym-100128"></a>

## UE::Audio::Insights::FSoundPlotsWidgetCommands::RegisterCommands

Plugins/AudioInsights/Source/AudioInsights/Private/SoundPlotsWidgetCommands.h, строка 16 · prototype

```
void UE::Audio::Insights::FSoundPlotsWidgetCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-0101.md#sym-100126)

<a id="sym-100129"></a>

## UE::Audio::Insights::FSoundPlotsWidgetCommands::GetResetInspectTimestampCommand

Plugins/AudioInsights/Source/AudioInsights/Private/SoundPlotsWidgetCommands.h, строка 18 · function

```
TSharedPtr<const FUICommandInfo> UE::Audio::Insights::FSoundPlotsWidgetCommands::GetResetInspectTimestampCommand() const
```

AST · строки 18–18

```
18 Возвращает ResetInspectTimestampPlots
```

<a id="sym-100130"></a>

## UE::Audio::Insights::FAudioInsightsCacheTraceWriterPrivate::CacheTimestampToTraceCycles

Plugins/AudioInsights/Source/AudioInsights/Private/TraceWriter/AudioInsightsCacheTraceWriter.cpp, строка 38 · function

```
uint64 UE::Audio::Insights::FAudioInsightsCacheTraceWriterPrivate::CacheTimestampToTraceCycles(double InTimestampSeconds,const FTimestampContext & InContext)
```

AST · строки 38–42

```
40 Объявляет — const double SecondsFromCacheStart = FMath::Max(0.0, InTimestampSeconds - InContext.CacheStartTimestamp);
41 Возвращает InContext.BaseTimestamp + static_cast<uint64>(SecondsFromCacheStart * InContext.TimeFrequency)
```

<a id="sym-100131"></a>

## UE::Audio::Insights::FAudioInsightsCacheTraceWriterPrivate::DeclareAudioEvents

Plugins/AudioInsights/Source/AudioInsights/Private/TraceWriter/AudioInsightsCacheTraceWriter.cpp, строка 44 · function

```
TMap<FName,FResolvedHandler> UE::Audio::Insights::FAudioInsightsCacheTraceWriterPrivate::DeclareAudioEvents(UE::Trace::FTraceWriter & InWriter,const FAudioInsightsCacheManager & InCacheManager)
```

AST · строки 44–60

```
46 Объявляет — TMap<FName, FResolvedHandler> Handlers;
48 Перебор — for (const auto& [MessageName, Message] : InCacheManager.GetMessageTypeRegistry())
50   Объявляет — FCacheWriteHandler Handler = Message->GetCacheWriteHandler();
52   Если (Handler.IsValid())
54     Объявляет — const uint32 EventId = Handler.DeclareEvent(InWriter);
55     Вызывает Handlers.Emplace(MessageName, FResolvedHandler{ MoveTemp(Handler), EventId })
59 Возвращает Handlers
```

<a id="sym-100132"></a>

## UE::Audio::Insights::FAudioInsightsCacheTraceWriterPrivate::DeclareFrameEvents

Plugins/AudioInsights/Source/AudioInsights/Private/TraceWriter/AudioInsightsCacheTraceWriter.cpp, строка 62 · function

```
FFrameEventContext UE::Audio::Insights::FAudioInsightsCacheTraceWriterPrivate::DeclareFrameEvents(UE::Trace::FTraceWriter & InWriter)
```

AST · строки 62–79

```
64 Объявляет — FFrameEventContext Context;
66 Записывает в Context.GameThreadId значение InWriter.RegisterThread(ANSITEXTVIEW("GameThread"))
68 Записывает в Context.BeginFrameEventId значение InWriter.DeclareEvent(ANSITEXTVIEW("Misc"), ANSITEXTVIEW("BeginFrame")) .Field(ANSITEXTVIEW("Cycle"), UE::Trace::ETraceWriterFieldType::Uint64) .Field(ANSITEXTVIEW("FrameType"), UE::Trace::ETraceWriterFieldType::Uint8) .End()
73 Записывает в Context.EndFrameEventId значение InWriter.DeclareEvent(ANSITEXTVIEW("Misc"), ANSITEXTVIEW("EndFrame")) .Field(ANSITEXTVIEW("Cycle"), UE::Trace::ETraceWriterFieldType::Uint64) .Field(ANSITEXTVIEW("FrameType"), UE::Trace::ETraceWriterFieldType::Uint8) .End()
78 Возвращает Context
```

<a id="sym-100133"></a>

## UE::Audio::Insights::FAudioInsightsCacheTraceWriterPrivate::WriteDiagnosticsSessionEvent

Plugins/AudioInsights/Source/AudioInsights/Private/TraceWriter/AudioInsightsCacheTraceWriter.cpp, строка 81 · function

```
void UE::Audio::Insights::FAudioInsightsCacheTraceWriterPrivate::WriteDiagnosticsSessionEvent(UE::Trace::FTraceWriter & InWriter)
```

AST · строки 81–109

```
83 Объявляет — constexpr int32 InstanceIdSize = 4;
85 Объявляет — FGuid InstanceGuid = FApp::GetInstanceId();
86 Объявляет — uint32 InstanceId[InstanceIdSize];
88 Цикл — for (int32 Index = 0; Index < InstanceIdSize; ++Index)
90   Записывает в InstanceId[Index] значение InstanceGuid[Index]
93 Объявляет — const uint32 Session2EventId = InWriter.DeclareDiagnosticsSession2Event();
95 Вызывает InWriter.SetCurrentThreadImportants()
97 Вызывает InWriter.WriteEvent(Session2EventId) .Field(ANSITEXTVIEW("ConfigurationType"), static_cast<uint8>(FApp::GetBuildConfiguration())) .Field(ANSITEXTVIEW("TargetType"), static_cast<uint8>(FApp::GetBuildTargetType())) .Field(ANSITEXTVIEW("Changelist"), BuildSettings::GetCurrentChangelist()) .Field(ANSITEXTVIEW("InstanceId"), TConstArrayView<uint32>(InstanceId, InstanceIdSize)) .Field(ANSITEXTVIEW("Platform"), FAnsiStringView(UE_STRINGIZE(UBT_COMPILED_PLATFORM))) .Field(ANSITEXTVIEW("AppName"), UE_APP_NAME) .Field(ANSITEXTVIEW("ProjectName"), FApp::GetProjectName()) .Field(ANSITEXTVIEW("Branch"), FStringView(*FApp::GetBranchName())) .Field(ANSITEXTVIEW("BuildVersion"), FApp::GetBuildVersion()) .Field(ANSITEXTVIEW("EngineVersion"), BuildSettings::GetEngineVersionString()) .End()
```

<a id="sym-100134"></a>

## UE::Audio::Insights::FAudioInsightsCacheTraceWriterPrivate::WriteFrameEvents

Plugins/AudioInsights/Source/AudioInsights/Private/TraceWriter/AudioInsightsCacheTraceWriter.cpp, строка 111 · function

```
void UE::Audio::Insights::FAudioInsightsCacheTraceWriterPrivate::WriteFrameEvents(UE::Trace::FTraceWriter & InWriter,const FAudioInsightsCacheManager & InCacheManager,const FFrameEventContext & InFrameContext,const FTimestampContext & InTimestampContext)
```

AST · строки 111–144

```
113 Если (InTimestampContext.TimeFrequency == 0)
115   Завершает вызов без значения
118 Объявляет — const uint64 CacheDurationCycles = static_cast<uint64>(InCacheManager.GetCacheDuration() * InTimestampContext.TimeFrequency);
119 Объявляет — constexpr uint64 FrameIntervalMs = 16;
120 Объявляет — const uint64 FrameDuration = (FrameIntervalMs * InTimestampContext.TimeFrequency) / 1000;
122 Если (FrameDuration == 0)
124   Завершает вызов без значения
126 Объявляет — const uint8 GameFrameType = static_cast<uint8>(TraceFrameType_Game);
128 Вызывает InWriter.SetCurrentThread(InFrameContext.GameThreadId)
130 Цикл — for (uint64 Offset = 0; Offset < CacheDurationCycles; Offset += FrameDuration)
132   Объявляет — const uint64 Duration = FMath::Min(FrameDuration, CacheDurationCycles - Offset);
134   Вызывает InWriter.WriteEvent(InFrameContext.BeginFrameEventId) .Field(0, InTimestampContext.BaseTimestamp + Offset) .Field(1, GameFrameType) .End()
139   Вызывает InWriter.WriteEvent(InFrameContext.EndFrameEventId) .Field(0, InTimestampContext.BaseTimestamp + Offset + Duration) .Field(1, GameFrameType) .End()
```

<a id="sym-100135"></a>

## UE::Audio::Insights::FAudioInsightsCacheTraceWriterPrivate::WriteAudioEvents

Plugins/AudioInsights/Source/AudioInsights/Private/TraceWriter/AudioInsightsCacheTraceWriter.cpp, строка 146 · function

```
void UE::Audio::Insights::FAudioInsightsCacheTraceWriterPrivate::WriteAudioEvents(UE::Trace::FTraceWriter & InWriter,const FAudioInsightsCacheManager & InCacheManager,const TMap<FName,FResolvedHandler> & InHandlers,const FTimestampContext & InTimestampContext)
```

AST · строки 146–186

```
148 Объявляет — uint32 TotalMessagesWritten = 0;
149 Объявляет — TSet<FName> UnhandledMessageTypes;
151 Цикл — for (uint32 ChunkIndex = 0; ChunkIndex < InCacheManager.GetNumUsedChunks(); ++ChunkIndex)
153   Объявляет — const FAudioCachedMessageChunk* const Chunk = InCacheManager.GetChunk(ChunkIndex);
155   Если (Chunk == nullptr || !Chunk->HasAnyData())
157     Переходит к следующей итерации — continue;
160   Перебор — for (const auto& [MessageName, MessageArray] : Chunk->GetAllChunkMessages())
162     Объявляет — const FResolvedHandler* ResolvedHandler = InHandlers.Find(MessageName);
164     Если (ResolvedHandler == nullptr)
166       Вызывает UnhandledMessageTypes.Emplace(MessageName)
167       Переходит к следующей итерации — continue;
170     Цикл — for (uint64 MessageIndex = 0; MessageIndex < MessageArray->Num(); ++MessageIndex)
172       Объявляет — const TSharedPtr<IAudioCachedMessage>& AudioCachedMessage = (*MessageArray)[MessageIndex];
174       Если (AudioCachedMessage.IsValid())
176         Объявляет — const uint64 TimestampCycles = CacheTimestampToTraceCycles(AudioCachedMessage->Timestamp, InTimestampContext);
178         Вызывает ResolvedHandler->Handler.WriteEvent(InWriter, ResolvedHandler->EventId, *AudioCachedMessage, TimestampCycles)
179         Операция — ++TotalMessagesWritten
185 Вызывает UE_LOG(LogAudioInsights, Log, TEXT("Audio events written: %u, unhandled message types: %d"), TotalMessagesWritten, UnhandledMessageTypes.Num())
```

<a id="sym-100136"></a>

## UE::Audio::Insights::FAudioInsightsCacheTraceWriter::WriteCacheToFile

Plugins/AudioInsights/Source/AudioInsights/Private/TraceWriter/AudioInsightsCacheTraceWriter.cpp, строка 189 · function

```
bool UE::Audio::Insights::FAudioInsightsCacheTraceWriter::WriteCacheToFile(const FAudioInsightsCacheManager & InCacheManager,const FString & InFilePath)
```

AST · строки 189–237

```
191 Объявляет — using namespace FAudioInsightsCacheTraceWriterPrivate;
194 Объявляет — UE::Trace::FFileOutDataStream DataStream;
196 Если (!DataStream.Open(*InFilePath))
198   Вызывает UE_LOG(LogAudioInsights, Warning, TEXT("Failed to open file for cache trace writing: %s"), *InFilePath)
199   Возвращает false
203 Объявляет — UE::Trace::FTraceWriter Writer(DataStream);
204 Вызывает Writer.Begin()
207 Объявляет — const FTimestampContext TimestampContext { .CacheStartTimestamp = InCacheManager.GetCacheStartTimeStamp(), .BaseTimestamp = Writer.GetStartTime(), .TimeFrequency = Writer.GetTimeFrequency() };
215 Объявляет — FFrameEventContext FrameEventContext = DeclareFrameEvents(Writer);
217 Объявляет — TMap<FName, FResolvedHandler> Handlers = DeclareAudioEvents(Writer, InCacheManager);
219 Если (Handlers.IsEmpty())
221   Вызывает UE_LOG(LogAudioInsights, Warning, TEXT("No messages registered cache write handlers. Nothing to write."))
222   Вызывает Writer.End()
224   Возвращает false
228 Вызывает WriteDiagnosticsSessionEvent(Writer)
229 Вызывает WriteFrameEvents(Writer, InCacheManager, FrameEventContext, TimestampContext)
230 Вызывает WriteAudioEvents(Writer, InCacheManager, Handlers, TimestampContext)
232 Вызывает Writer.End()
234 Вызывает UE_LOG(LogAudioInsights, Log, TEXT("Cache trace written to %s"), *InFilePath)
236 Возвращает true
```

<a id="sym-100137"></a>

## UE::Audio::Insights::FAssetEditorContextMenuHelper::FAssetEditorContextMenuHelper

Plugins/AudioInsights/Source/AudioInsights/Private/Views/AssetEditorContextMenuHelper.cpp, строка 19 · function

```
UE::Audio::Insights::FAssetEditorContextMenuHelper::FAssetEditorContextMenuHelper()
```

Передаёт управление BindCommands без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 19–22

```
21 Вызывает BindCommands()
```

<a id="sym-100138"></a>

## UE::Audio::Insights::FAssetEditorContextMenuHelper::ContructContextMenuOptions

Plugins/AudioInsights/Source/AudioInsights/Private/Views/AssetEditorContextMenuHelper.cpp, строка 24 · function

```
TSharedPtr<SWidget> UE::Audio::Insights::FAssetEditorContextMenuHelper::ContructContextMenuOptions()
```

AST · строки 24–43

```
26 Если (GetEditableAsset() == nullptr)
28   Возвращает SNullWidget::NullWidget
31 Объявляет — const FAssetEditorCommands& Commands = FAssetEditorCommands::Get();
32 Объявляет — FMenuBuilder MenuBuilder(true /*bInShouldCloseWindowAfterMenuSelection*/, CommandList);
34 Вызывает MenuBuilder.BeginSection("AssetEditorActions", LOCTEXT("AudioDashboard_AssetEditorActions_RightClick_HeaderText", "Asset options"))
36 Вызывает MenuBuilder.AddMenuEntry(Commands.GetBrowseCommand(), NAME_None, TAttribute<FText>(), TAttribute<FText>(), FSlateStyle::Get().CreateIcon("AudioInsights.Icon.SoundDashboard.Browse"))
37 Вызывает MenuBuilder.AddMenuEntry(Commands.GetEditCommand(), NAME_None, TAttribute<FText>(), TAttribute<FText>(), FSlateStyle::Get().CreateIcon("AudioInsights.Icon.SoundDashboard.Edit"))
40 Вызывает MenuBuilder.EndSection()
42 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-100139"></a>

## UE::Audio::Insights::FAssetEditorContextMenuHelper::ProcessCommandBindings

Plugins/AudioInsights/Source/AudioInsights/Private/Views/AssetEditorContextMenuHelper.cpp, строка 45 · function

```
bool UE::Audio::Insights::FAssetEditorContextMenuHelper::ProcessCommandBindings(const FKeyEvent & InKeyEvent) const
```

AST · строки 45–48

```
47 Возвращает CommandList.IsValid() && CommandList->ProcessCommandBindings(InKeyEvent)
```

<a id="sym-100140"></a>

## UE::Audio::Insights::FAssetEditorContextMenuHelper::SetAssetEntry

Plugins/AudioInsights/Source/AudioInsights/Private/Views/AssetEditorContextMenuHelper.cpp, строка 50 · function

```
void UE::Audio::Insights::FAssetEditorContextMenuHelper::SetAssetEntry(const TSharedPtr<IObjectDashboardEntry> & InEntry)
```

AST · строки 50–56

```
52 Если (InEntry.IsValid())
54   Записывает в Entry значение InEntry.ToWeakPtr()
```

<a id="sym-100141"></a>

## UE::Audio::Insights::FAssetEditorContextMenuHelper::ResetAssetEntry

Plugins/AudioInsights/Source/AudioInsights/Private/Views/AssetEditorContextMenuHelper.cpp, строка 58 · function

```
void UE::Audio::Insights::FAssetEditorContextMenuHelper::ResetAssetEntry()
```

Передаёт управление Entry.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 58–61

```
60 Вызывает Entry.Reset()
```

<a id="sym-100142"></a>

## UE::Audio::Insights::FAssetEditorContextMenuHelper::BindCommands

Plugins/AudioInsights/Source/AudioInsights/Private/Views/AssetEditorContextMenuHelper.cpp, строка 63 · function

```
void UE::Audio::Insights::FAssetEditorContextMenuHelper::BindCommands()
```

AST · строки 63–78

```
65 Записывает в CommandList значение MakeShared<FUICommandList>()
67 Объявляет — const FAssetEditorCommands& Commands = FAssetEditorCommands::Get();
69 Вызывает CommandList->MapAction( Commands.GetBrowseCommand(), FExecuteAction::CreateLambda([this]() { BrowseToAsset(); }), FCanExecuteAction::CreateLambda([this]() { return GetEditableAsset() != nullptr; }))
74 Вызывает CommandList->MapAction( Commands.GetEditCommand(), FExecuteAction::CreateLambda([this]() { OpenAsset(); }), FCanExecuteAction::CreateLambda([this]() { return GetEditableAsset() != nullptr; }))
```

<a id="sym-100143"></a>

## UE::Audio::Insights::FAssetEditorContextMenuHelper::BindCommands::__anon471685a30102

Plugins/AudioInsights/Source/AudioInsights/Private/Views/AssetEditorContextMenuHelper.cpp, строка 71 · function

```
UE::Audio::Insights::FAssetEditorContextMenuHelper::BindCommands::__anon471685a30102()
```

Лямбда AST · строки 71–71

```
71 Захват лямбды — [this]
71 Вызывает BrowseToAsset()
```

<a id="sym-100144"></a>

## UE::Audio::Insights::FAssetEditorContextMenuHelper::BindCommands::__anon471685a30202

Plugins/AudioInsights/Source/AudioInsights/Private/Views/AssetEditorContextMenuHelper.cpp, строка 72 · function

```
UE::Audio::Insights::FAssetEditorContextMenuHelper::BindCommands::__anon471685a30202()
```

Лямбда AST · строки 72–72

```
72 Захват лямбды — [this]
72 Возвращает GetEditableAsset() != nullptr
```

<a id="sym-100145"></a>

## UE::Audio::Insights::FAssetEditorContextMenuHelper::BindCommands::__anon471685a30302

Plugins/AudioInsights/Source/AudioInsights/Private/Views/AssetEditorContextMenuHelper.cpp, строка 76 · function

```
UE::Audio::Insights::FAssetEditorContextMenuHelper::BindCommands::__anon471685a30302()
```

Лямбда AST · строки 76–76

```
76 Захват лямбды — [this]
76 Вызывает OpenAsset()
```

<a id="sym-100146"></a>

## UE::Audio::Insights::FAssetEditorContextMenuHelper::BindCommands::__anon471685a30402

Plugins/AudioInsights/Source/AudioInsights/Private/Views/AssetEditorContextMenuHelper.cpp, строка 77 · function

```
UE::Audio::Insights::FAssetEditorContextMenuHelper::BindCommands::__anon471685a30402()
```

Лямбда AST · строки 77–77

```
77 Захват лямбды — [this]
77 Возвращает GetEditableAsset() != nullptr
```

<a id="sym-100147"></a>

## UE::Audio::Insights::FAssetEditorContextMenuHelper::BrowseToAsset

Plugins/AudioInsights/Source/AudioInsights/Private/Views/AssetEditorContextMenuHelper.cpp, строка 80 · function

```
bool UE::Audio::Insights::FAssetEditorContextMenuHelper::BrowseToAsset() const
```

AST · строки 80–92

```
82 Если (GEditor)
84   Если (const TObjectPtr<UObject> Asset = GetEditableAsset())
86     Вызывает GEditor->SyncBrowserToObject(Asset)
87     Возвращает true
91 Возвращает false
```

<a id="sym-100148"></a>

## UE::Audio::Insights::FAssetEditorContextMenuHelper::OpenAsset

Plugins/AudioInsights/Source/AudioInsights/Private/Views/AssetEditorContextMenuHelper.cpp, строка 94 · function

```
bool UE::Audio::Insights::FAssetEditorContextMenuHelper::OpenAsset() const
```

AST · строки 94–108

```
96 Если (GEditor)
98   Если (const TObjectPtr<UObject> Asset = GetEditableAsset())
100     Если (const TObjectPtr<UAssetEditorSubsystem> AssetSubsystem = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>())
102       Возвращает AssetSubsystem->OpenEditorForAsset(Asset)
107 Возвращает false
```

<a id="sym-100149"></a>

## UE::Audio::Insights::FAssetEditorContextMenuHelper::GetEditableAsset

Plugins/AudioInsights/Source/AudioInsights/Private/Views/AssetEditorContextMenuHelper.cpp, строка 110 · function

```
TObjectPtr<UObject> UE::Audio::Insights::FAssetEditorContextMenuHelper::GetEditableAsset() const
```

AST · строки 110–123

```
112 Объявляет — const TSharedPtr<IObjectDashboardEntry> EntryPinned = Entry.Pin();
113 Если (EntryPinned.IsValid())
115   Объявляет — const TObjectPtr<UObject> ObjectPtr = EntryPinned->GetObject();
116   Если (ObjectPtr && ObjectPtr->IsAsset())
118     Возвращает ObjectPtr
122 Возвращает nullptr
```

<a id="sym-100150"></a>

## UE::Audio::Insights::FAudioBusDashboardViewFactoryPrivate::CastEntry

Plugins/AudioInsights/Source/AudioInsights/Private/Views/AudioBusDashboardViewFactory.cpp, строка 27 · function

```
const FAudioBusDashboardEntry & UE::Audio::Insights::FAudioBusDashboardViewFactoryPrivate::CastEntry(const IDashboardDataViewEntry & InData)
```

Границы Ctags · строки 27–30

```
29 Возвращает static_cast<const FAudioBusDashboardEntry&>(InData)
```

<a id="sym-100151"></a>

## UE::Audio::Insights::FAudioBusDashboardViewFactoryPrivate::SendAudioBusEnvelopeFollowerCVar

Plugins/AudioInsights/Source/AudioInsights/Private/Views/AudioBusDashboardViewFactory.cpp, строка 32 · function

```
void UE::Audio::Insights::FAudioBusDashboardViewFactoryPrivate::SendAudioBusEnvelopeFollowerCVar(const bool bInIsAudioBusChecked,const uint32 InAudioBusId)
```

AST · строки 32–46

```
34 Ветка препроцессора — #if WITH_EDITOR
35   Объявляет — const IAudioInsightsModule& AudioInsightsModule = IAudioInsightsModule::GetEditorChecked();
36   Ветка препроцессора — #else
37     Объявляет — const IAudioInsightsModule& AudioInsightsModule = IAudioInsightsModule::GetChecked();
40 Объявляет — const ::Audio::FDeviceId AudioDeviceId = AudioInsightsModule.GetDeviceId();
42 Объявляет — const FString AudioBusCommandStr = FString::Printf(TEXT("au.%sAudioBusEnvelopeFollower_AD%d %u"), bInIsAudioBusChecked ? TEXT("Start") : TEXT("Stop"), AudioDeviceId, InAudioBusId);
44 Объявляет — IAudioInsightsTraceModule& AudioInsightsTraceModule = IAudioInsightsModule::GetChecked().GetTraceModule();
45 Вызывает AudioInsightsTraceModule.ExecuteConsoleCommand(AudioBusCommandStr)
```

<a id="sym-100152"></a>

## UE::Audio::Insights::FAudioBusDashboardViewFactory::FAudioBusDashboardViewFactory

Plugins/AudioInsights/Source/AudioInsights/Private/Views/AudioBusDashboardViewFactory.cpp, строка 51 · function

```
UE::Audio::Insights::FAudioBusDashboardViewFactory::FAudioBusDashboardViewFactory()
```

AST · строки 51–72

```
53 Объявляет — IAudioInsightsTraceModule& AudioInsightsTraceModule = IAudioInsightsModule::GetChecked().GetTraceModule();
55 Записывает в AudioBusProvider значение MakeShared<FAudioBusTraceProvider>()
57 Вызывает AudioInsightsTraceModule.AddTraceProvider(AudioBusProvider)
59 Записывает в Providers значение TArray<TSharedPtr<FTraceProviderBase>> { AudioBusProvider }
64 Записывает в SortByColumn значение "Name"
65 Записывает в SortMode значение EColumnSortMode::Ascending
67 Вызывает AudioBusProvider->OnAudioBusAdded.BindRaw(this, &FAudioBusDashboardViewFactory::HandleOnAudioBusAdded)
68 Вызывает AudioBusProvider->OnAudioBusRemoved.BindRaw(this, &FAudioBusDashboardViewFactory::HandleOnAudioBusRemoved)
69 Вызывает AudioBusProvider->OnAudioBusStarted.BindRaw(this, &FAudioBusDashboardViewFactory::HandleOnAudioBusStarted)
70 Вызывает AudioBusProvider->OnAudioBusListUpdated.BindRaw(this, &FAudioBusDashboardViewFactory::RequestListRefresh)
71 Вызывает AudioBusProvider->OnTimeMarkerUpdated.BindRaw(this, &FAudioBusDashboardViewFactory::HandleOnTimeMarkerUpdated)
```

<a id="sym-100153"></a>

## UE::Audio::Insights::FAudioBusDashboardViewFactory::~FAudioBusDashboardViewFactory

Plugins/AudioInsights/Source/AudioInsights/Private/Views/AudioBusDashboardViewFactory.cpp, строка 74 · function

```
UE::Audio::Insights::FAudioBusDashboardViewFactory::~FAudioBusDashboardViewFactory()
```

AST · строки 74–81

```
76 Вызывает AudioBusProvider->OnAudioBusAdded.Unbind()
77 Вызывает AudioBusProvider->OnAudioBusRemoved.Unbind()
78 Вызывает AudioBusProvider->OnAudioBusStarted.Unbind()
79 Вызывает AudioBusProvider->OnAudioBusListUpdated.Unbind()
80 Вызывает AudioBusProvider->OnTimeMarkerUpdated.Unbind()
```

<a id="sym-100154"></a>

## UE::Audio::Insights::FAudioBusDashboardViewFactory::GetName

Plugins/AudioInsights/Source/AudioInsights/Private/Views/AudioBusDashboardViewFactory.cpp, строка 83 · function

```
FName UE::Audio::Insights::FAudioBusDashboardViewFactory::GetName() const
```

AST · строки 83–86

```
85 Возвращает "AudioBus"
```

<a id="sym-100155"></a>

## UE::Audio::Insights::FAudioBusDashboardViewFactory::GetDisplayName

Plugins/AudioInsights/Source/AudioInsights/Private/Views/AudioBusDashboardViewFactory.cpp, строка 88 · function

```
FText UE::Audio::Insights::FAudioBusDashboardViewFactory::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "AudioDashboard_AudioBus_DisplayName", "AudioBuses". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 88–91

```
90 Возвращает LOCTEXT("AudioDashboard_AudioBus_DisplayName", "AudioBuses")
```

<a id="sym-100156"></a>

## UE::Audio::Insights::FAudioBusDashboardViewFactory::GetIcon

Plugins/AudioInsights/Source/AudioInsights/Private/Views/AudioBusDashboardViewFactory.cpp, строка 93 · function

```
FSlateIcon UE::Audio::Insights::FAudioBusDashboardViewFactory::GetIcon() const
```

AST · строки 93–96

```
95 Возвращает FSlateStyle::Get().CreateIcon("AudioInsights.Icon")
```

<a id="sym-100157"></a>

## UE::Audio::Insights::FAudioBusDashboardViewFactory::GetDefaultTabStack

Plugins/AudioInsights/Source/AudioInsights/Private/Views/AudioBusDashboardViewFactory.cpp, строка 98 · function

```
EDefaultDashboardTabStack UE::Audio::Insights::FAudioBusDashboardViewFactory::GetDefaultTabStack() const
```

AST · строки 98–101

```
100 Возвращает EDefaultDashboardTabStack::Analysis
```

<a id="sym-100158"></a>

## UE::Audio::Insights::FAudioBusDashboardViewFactory::GenerateWidgetForColumn

Plugins/AudioInsights/Source/AudioInsights/Private/Views/AudioBusDashboardViewFactory.cpp, строка 103 · function

```
TSharedRef<SWidget> UE::Audio::Insights::FAudioBusDashboardViewFactory::GenerateWidgetForColumn(TSharedRef<IDashboardDataViewEntry> InRowData,const FName & InColumnName)
```

AST · строки 103–247

```
105 Объявляет — using namespace FAudioBusDashboardViewFactoryPrivate;
107 Если (InColumnName == "Active")
109   Объявляет — static const FLinearColor DarkGreen(0.027f, 0.541f, 0.22f);
110   Объявляет — static const float Radius = 4.0f;
111   Объявляет — static const FVector2f Size(7.0f, 7.0f);
112   Объявляет — static const FSlateRoundedBoxBrush GreenRoundedBrush(DarkGreen, Radius, Size);
114   Возвращает SNew(SBox) .Clipping(EWidgetClipping::ClipToBounds) .Padding(6.0f) .Visibility_Lambda([InRowData]() { const FAudioBusDashboardEntry& AudioBusDashboardEntry = CastEntry(InRowData.Get()); return AudioBusDashboardEntry.bHasActivity ? EVisibility::Visible : EVisibility::Hidden; }) [ SNew(SImage) .Image(&GreenRoundedBrush) ]
127 Иначе
127   Если (InColumnName == "Name")
129     Объявляет — const FColumnData& ColumnData = GetColumns()[InColumnName];
130     Объявляет — const FText ValueText = ColumnData.GetDisplayValue(InRowData.Get());
132     Если (ValueText.IsEmpty())
134       Возвращает SNullWidget::NullWidget
137     Объявляет — const FAudioBusDashboardEntry& AudioBusDashboardEntry = CastEntry(*InRowData);
139     Если (ShouldUpdateAudioMeter(AudioBusDashboardEntry) && !AudioBusDashboardEntry.AudioMeterInfo->EnvelopeValues.IsEmpty())
141       Вызывает FAudioMeterProvider::OnUpdateAudioMeterInfo.ExecuteIfBound(AudioBusDashboardEntry.AudioBusId, AudioBusDashboardEntry.AudioMeterInfo, AudioBusDashboardEntry.GetDisplayName())
144     Возвращает SNew(SHorizontalBox) .Clipping(EWidgetClipping::ClipToBounds) + SHorizontalBox::Slot() .AutoWidth() [ SNew(SCheckBox) .IsEnabled_Lambda([this, InRowData]() { #if WITH_EDITOR return AudioBusProvider && AudioBusProvider->GetMessageCacheAndProcessingStatus() == ECacheAndProcess::Latest; #else return IAudioInsightsModule::IsLiveSession(); #endif // WITH_EDITOR }) .IsChecked_Lambda([this, InRowData]() { const FAudioBusDashboardEntry& AudioBusDashboardEntry = CastEntry(*InRowData); if (CheckedAudioBuses.Contains(AudioBusDashboardEntry.AudioBusId)) { return ECheckBoxState::Checked; } #if !WITH_EDITOR if (!IAudioInsightsModule::IsLiveSession()) { return AudioBusDashboardEntry.bEnvelopeFollowerEnabled ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; } #endif // !WITH_EDITOR return ECheckBoxState::Unchecked; }) .OnCheckStateChanged_Lambda([this, InRowData](ECheckBoxState NewState) { const bool bIsChecked = NewState == ECheckBoxState::Checked; // When the clicked row is part of the current multi-selection, the new state propagates to // every selected row (bulk-enable after Shift+Click). Otherwise it only affects the clicked row. TArray<TSharedPtr<IDashboardDataViewEntry>> EntriesToToggle; if (FilteredEntriesListView.IsValid()) { const TArray<TSharedPtr<IDashboardDataViewEntry>> SelectedItems = FilteredEntriesListView->GetSelectedItems(); if (SelectedItems.Contains(InRowData.ToSharedPtr())) { EntriesToToggle = SelectedItems; } } // Clicked row is not part of the current selection: toggle only that one row. if (EntriesToToggle.IsEmpty()) { EntriesToToggle.Emplace(InRowData.ToSharedPtr()); } for (const TSharedPtr<IDashboardDataViewEntry>& Entry : EntriesToToggle) { if (Entry.IsValid()) { const FAudioBusDashboardEntry& AudioBusDashboardEntry = CastEntry(*Entry); SetAudioBusEnvelopeFollowerEnabled(AudioBusDashboardEntry, bIsChecked); } } }) ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(SBox) .MinDesiredWidth(5.0f) ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(STextBlock) .Text(ValueText) .ToolTipText(ValueText) .ColorAndOpacity(AudioBusDashboardEntry.AudioBusType == EAudioBusType::CodeGenerated ? AudioBusMeterTextColor : FSlateColor::UseForeground()) .OnDoubleClicked_Lambda([this, InRowData](const FGeometry& MyGeometry, const FPointerEvent& PointerEvent) { #if WITH_EDITOR if (GEditor) { const TSharedPtr<IObjectDashboardEntry> ObjectData = StaticCastSharedPtr<IObjectDashboardEntry>(InRowData.ToSharedPtr()); if (ObjectData.IsValid()) { const TObjectPtr<UObject> Object = ObjectData->GetObject(); if (Object && Object->IsAsset()) { GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(Object); return FReply::Handled(); } } } #endif // WITH_EDITOR return FReply::Unhandled(); }) ]
246 Возвращает SNullWidget::NullWidget
```

<a id="sym-100159"></a>

## UE::Audio::Insights::FAudioBusDashboardViewFactory::GenerateWidgetForColumn::__anon23fcc5d90102

Plugins/AudioInsights/Source/AudioInsights/Private/Views/AudioBusDashboardViewFactory.cpp, строка 118 · function

```
UE::Audio::Insights::FAudioBusDashboardViewFactory::GenerateWidgetForColumn::__anon23fcc5d90102()
```

Лямбда AST · строки 118–121

```
117 Захват лямбды — [InRowData]
119 Объявляет — const FAudioBusDashboardEntry& AudioBusDashboardEntry = CastEntry(InRowData.Get());
120 Возвращает AudioBusDashboardEntry.bHasActivity ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-100160"></a>

## UE::Audio::Insights::FAudioBusDashboardViewFactory::GenerateWidgetForColumn::__anon23fcc5d90202

Plugins/AudioInsights/Source/AudioInsights/Private/Views/AudioBusDashboardViewFactory.cpp, строка 151 · function

```
UE::Audio::Insights::FAudioBusDashboardViewFactory::GenerateWidgetForColumn::__anon23fcc5d90202()
```

Лямбда AST · строки 151–157

```
150 Захват лямбды — [this, InRowData]
152 Ветка препроцессора — #if WITH_EDITOR
153   Возвращает AudioBusProvider && AudioBusProvider->GetMessageCacheAndProcessingStatus() == ECacheAndProcess::Latest
154   Ветка препроцессора — #else
155     Возвращает IAudioInsightsModule::IsLiveSession()
```

<a id="sym-100161"></a>

## UE::Audio::Insights::FAudioBusDashboardViewFactory::GenerateWidgetForColumn::__anon23fcc5d90302

Plugins/AudioInsights/Source/AudioInsights/Private/Views/AudioBusDashboardViewFactory.cpp, строка 159 · function

```
UE::Audio::Insights::FAudioBusDashboardViewFactory::GenerateWidgetForColumn::__anon23fcc5d90302()
```

Лямбда AST · строки 159–175

```
158 Захват лямбды — [this, InRowData]
160 Объявляет — const FAudioBusDashboardEntry& AudioBusDashboardEntry = CastEntry(*InRowData);
162 Если (CheckedAudioBuses.Contains(AudioBusDashboardEntry.AudioBusId))
164   Возвращает ECheckBoxState::Checked
167 Ветка препроцессора — #if !WITH_EDITOR
168   Если (!IAudioInsightsModule::IsLiveSession())
170     Возвращает AudioBusDashboardEntry.bEnvelopeFollowerEnabled ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
174 Возвращает ECheckBoxState::Unchecked
```

<a id="sym-100162"></a>

## UE::Audio::Insights::FAudioBusDashboardViewFactory::GenerateWidgetForColumn::__anon23fcc5d90402

Plugins/AudioInsights/Source/AudioInsights/Private/Views/AudioBusDashboardViewFactory.cpp, строка 177 · function

```
UE::Audio::Insights::FAudioBusDashboardViewFactory::GenerateWidgetForColumn::__anon23fcc5d90402(ECheckBoxState NewState)
```

Лямбда AST · строки 177–208

```
176 Захват лямбды — [this, InRowData]
178 Объявляет — const bool bIsChecked = NewState == ECheckBoxState::Checked;
182 Объявляет — TArray<TSharedPtr<IDashboardDataViewEntry>> EntriesToToggle;
184 Если (FilteredEntriesListView.IsValid())
186   Объявляет — const TArray<TSharedPtr<IDashboardDataViewEntry>> SelectedItems = FilteredEntriesListView->GetSelectedItems();
188   Если (SelectedItems.Contains(InRowData.ToSharedPtr()))
190     Записывает в EntriesToToggle значение SelectedItems
195 Если (EntriesToToggle.IsEmpty())
197   Вызывает EntriesToToggle.Emplace(InRowData.ToSharedPtr())
200 Перебор — for (const TSharedPtr<IDashboardDataViewEntry>& Entry : EntriesToToggle)
202   Если (Entry.IsValid())
204     Объявляет — const FAudioBusDashboardEntry& AudioBusDashboardEntry = CastEntry(*Entry);
205     Вызывает SetAudioBusEnvelopeFollowerEnabled(AudioBusDashboardEntry, bIsChecked)
```

<a id="sym-100163"></a>

## UE::Audio::Insights::FAudioBusDashboardViewFactory::GenerateWidgetForColumn::__anon23fcc5d90502

Plugins/AudioInsights/Source/AudioInsights/Private/Views/AudioBusDashboardViewFactory.cpp, строка 224 · function

```
UE::Audio::Insights::FAudioBusDashboardViewFactory::GenerateWidgetForColumn::__anon23fcc5d90502(const FGeometry& MyGeometry, const FPointerEvent& PointerEvent)
```

Лямбда AST · строки 224–242

```
223 Захват лямбды — [this, InRowData]
225 Ветка препроцессора — #if WITH_EDITOR
226   Если (GEditor)
228     Объявляет — const TSharedPtr<IObjectDashboardEntry> ObjectData = StaticCastSharedPtr<IObjectDashboardEntry>(InRowData.ToSharedPtr());
229     Если (ObjectData.IsValid())
231       Объявляет — const TObjectPtr<UObject> Object = ObjectData->GetObject();
232       Если (Object && Object->IsAsset())
234         Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(Object)
235         Возвращает FReply::Handled()
241 Возвращает FReply::Unhandled()
```

<a id="sym-100164"></a>

## UE::Audio::Insights::FAudioBusDashboardViewFactory::ProcessEntries

Plugins/AudioInsights/Source/AudioInsights/Private/Views/AudioBusDashboardViewFactory.cpp, строка 249 · function

```
void UE::Audio::Insights::FAudioBusDashboardViewFactory::ProcessEntries(FTraceTableDashboardViewFactory::EProcessReason Reason)
```

AST · строки 249–269

```
251 Вызывает FilterByAudioBusName()
252 Вызывает FilterByAudioBusType()
254 Если (bShouldRebuildAudioMeters)
256   Вызывает RebuildAudioMeters()
257   Записывает в bShouldRebuildAudioMeters значение false
259 Иначе
259   Если (bListRefreshed)
261     Вызывает UpdateAudioMeters()
262     Записывает в bListRefreshed значение false
264   Иначе
264     Если (bShouldReactivateAudioMeters)
266       Вызывает ReactivateAudioMeters()
267       Записывает в bShouldReactivateAudioMeters значение false
```

<a id="sym-100165"></a>

## UE::Audio::Insights::FAudioBusDashboardViewFactory::MakeAudioBusTypeFilterWidget

Plugins/AudioInsights/Source/AudioInsights/Private/Views/AudioBusDashboardViewFactory.cpp, строка 271 · function

```
TSharedRef<SWidget> UE::Audio::Insights::FAudioBusDashboardViewFactory::MakeAudioBusTypeFilterWidget()
```

AST · строки 271–333

```
273 Если (AudioBusTypes.IsEmpty())
275   Вызывает AudioBusTypes.Emplace(MakeShared<FComboboxSelectionItem>(EAudioBusTypeComboboxSelection::AssetBased, LOCTEXT("AudioBusDashboard_AudioBusTypeAssetBased", "Asset")))
276   Вызывает AudioBusTypes.Emplace(MakeShared<FComboboxSelectionItem>(EAudioBusTypeComboboxSelection::CodeGenerated, LOCTEXT("AudioBusDashboard_AudioBusTypeCodeGenerated", "Code Generated")))
277   Вызывает AudioBusTypes.Emplace(MakeShared<FComboboxSelectionItem>(EAudioBusTypeComboboxSelection::All, LOCTEXT("AudioBusDashboard_AudioBusTypeAll", "All")))
279   Записывает в SelectedAudioBusType значение AudioBusTypes[0]
282 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(2.0f, 10.0f, 0.0f, 0.0f) [ SNew(STextBlock) .Margin(FMargin(0.0, 2.0, 0.0, 0.0)) .Text(LOCTEXT("AudioBusesDashboard_TypeFilterText", "Type Filter:")) ] + SHorizontalBox::Slot() .MaxWidth(2.0f) .Padding(0.0f, 10.0f, 0.0f, 0.0f) [ SNew(SBox) ] + SHorizontalBox::Slot() .AutoWidth() .HAlign(EHorizontalAlignment::HAlign_Center) .Padding(0.0f, 10.0f, 0.0f, 0.0f) [ SNew(SComboBox<TSharedPtr<FComboboxSelectionItem>>) .OptionsSource(&AudioBusTypes) .OnGenerateWidget_Lambda([this](const TSharedPtr<FComboboxSelectionItem>& AudioBusTypePtr) { const FText AudioBusTypeDisplayName = AudioBusTypePtr.IsValid() ? AudioBusTypePtr->Value /*DisplayName*/ : FText::GetEmpty(); return SNew(STextBlock) .Text(AudioBusTypeDisplayName); }) .OnSelectionChanged_Lambda([this](TSharedPtr<FComboboxSelectionItem> InSelectedAudioBusTypePtr, ESelectInfo::Type) { if (InSelectedAudioBusTypePtr.IsValid()) { SelectedAudioBusType = InSelectedAudioBusTypePtr; UpdateFilterReason = EProcessReason::FilterUpdated; } }) [ SNew(STextBlock) .Text_Lambda([this]() { const int32 FoundIndex = AudioBusTypes.Find(SelectedAudioBusType); if (AudioBusTypes.IsValidIndex(FoundIndex) && AudioBusTypes[FoundIndex].IsValid()) { return AudioBusTypes[FoundIndex]->Value; } return FText::GetEmpty(); }) ] ]
```

<a id="sym-100166"></a>

## UE::Audio::Insights::FAudioBusDashboardViewFactory::MakeAudioBusTypeFilterWidget::__anon23fcc5d90602

Plugins/AudioInsights/Source/AudioInsights/Private/Views/AudioBusDashboardViewFactory.cpp, строка 305 · function

```
UE::Audio::Insights::FAudioBusDashboardViewFactory::MakeAudioBusTypeFilterWidget::__anon23fcc5d90602(const TSharedPtr<FComboboxSelectionItem>& AudioBusTypePtr)
```

Лямбда AST · строки 305–310

```
304 Захват лямбды — [this]
306 Объявляет — const FText AudioBusTypeDisplayName = AudioBusTypePtr.IsValid() ? AudioBusTypePtr->Value /*DisplayName*/ : FText::GetEmpty();
308 Возвращает SNew(STextBlock) .Text(AudioBusTypeDisplayName)
```

<a id="sym-100167"></a>

## UE::Audio::Insights::FAudioBusDashboardViewFactory::MakeAudioBusTypeFilterWidget::__anon23fcc5d90702

Plugins/AudioInsights/Source/AudioInsights/Private/Views/AudioBusDashboardViewFactory.cpp, строка 312 · function

```
UE::Audio::Insights::FAudioBusDashboardViewFactory::MakeAudioBusTypeFilterWidget::__anon23fcc5d90702(TSharedPtr<FComboboxSelectionItem> InSelectedAudioBusTypePtr, ESelectInfo::Type)
```

Лямбда AST · строки 312–318

```
311 Захват лямбды — [this]
313 Если (InSelectedAudioBusTypePtr.IsValid())
315   Записывает в SelectedAudioBusType значение InSelectedAudioBusTypePtr
316   Записывает в UpdateFilterReason значение EProcessReason::FilterUpdated
```

<a id="sym-100168"></a>

## UE::Audio::Insights::FAudioBusDashboardViewFactory::MakeAudioBusTypeFilterWidget::__anon23fcc5d90802

Plugins/AudioInsights/Source/AudioInsights/Private/Views/AudioBusDashboardViewFactory.cpp, строка 322 · function

```
UE::Audio::Insights::FAudioBusDashboardViewFactory::MakeAudioBusTypeFilterWidget::__anon23fcc5d90802()
```

Лямбда AST · строки 322–330

```
321 Захват лямбды — [this]
323 Объявляет — const int32 FoundIndex = AudioBusTypes.Find(SelectedAudioBusType);
324 Если (AudioBusTypes.IsValidIndex(FoundIndex) && AudioBusTypes[FoundIndex].IsValid())
326   Возвращает AudioBusTypes[FoundIndex]->Value
329 Возвращает FText::GetEmpty()
```

<a id="sym-100169"></a>

## UE::Audio::Insights::FAudioBusDashboardViewFactory::MakeWidget

Plugins/AudioInsights/Source/AudioInsights/Private/Views/AudioBusDashboardViewFactory.cpp, строка 335 · function

```
TSharedRef<SWidget> UE::Audio::Insights::FAudioBusDashboardViewFactory::MakeWidget(TSharedRef<SDockTab> OwnerTab,const FSpawnTabArgs & SpawnTabArgs)
```

AST с фрагментами · строки 335–370

```
337 Если (!DashboardWidget.IsValid())
339   Объявляет — FAudioInsightsModule& AudioInsightsModule = FAudioInsightsModule::GetChecked();
340   Вызывает AudioInsightsModule.GetTimingViewExtender().OnTimeControlMethodReset.AddSP(this, &FAudioBusDashboardViewFactory::HandleOnTimeControlMethodReset)
342   Операция — SAssignNew(DashboardWidget, SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Fill) .Padding(0.0f, 0.0f, 0.0f, 6.0f) [ MakeAudioBusTypeFilterWidget() ] + SVerticalBox::Slot() .HAlign(HAlign_Fill) [ FTraceTableDashboardViewFactory::MakeWidget(OwnerTab, SpawnTabArgs) ]
356 Ветка препроцессора — #if WITH_EDITOR
357   Операция — else { if (AudioBusProvider.IsValid()) { AudioBusProvider->RequestEntriesUpdate(); } }
367 Вызывает UpdateAudioMeters()
369 Возвращает DashboardWidget->AsShared()
```

<a id="sym-100170"></a>

## UE::Audio::Insights::FAudioBusDashboardViewFactory::SetAudioBusEnvelopeFollowerEnabled

Plugins/AudioInsights/Source/AudioInsights/Private/Views/AudioBusDashboardViewFactory.cpp, строка 372 · function

```
void UE::Audio::Insights::FAudioBusDashboardViewFactory::SetAudioBusEnvelopeFollowerEnabled(const FAudioBusDashboardEntry & InAudioBusDashboardEntry,const bool bInEnabled)
```

AST · строки 372–388

```
374 Объявляет — using namespace FAudioBusDashboardViewFactoryPrivate;
376 Вызывает SendAudioBusEnvelopeFollowerCVar(bInEnabled, InAudioBusDashboardEntry.AudioBusId)
378 Если (bInEnabled)
380   Вызывает CheckedAudioBuses.Emplace(InAudioBusDashboardEntry.AudioBusId)
381   Вызывает FAudioMeterProvider::OnAddAudioMeter.ExecuteIfBound(InAudioBusDashboardEntry.AudioBusId, InAudioBusDashboardEntry.AudioMeterInfo, InAudioBusDashboardEntry.GetDisplayName(), AudioBusMeterTextColor)
383 Иначе
385   Вызывает CheckedAudioBuses.Remove(InAudioBusDashboardEntry.AudioBusId)
386   Вызывает FAudioMeterProvider::OnRemoveAudioMeter.ExecuteIfBound(InAudioBusDashboardEntry.AudioBusId)
```

<a id="sym-100171"></a>

## UE::Audio::Insights::FAudioBusDashboardViewFactory::GetColumns

Plugins/AudioInsights/Source/AudioInsights/Private/Views/AudioBusDashboardViewFactory.cpp, строка 390 · function

```
const TMap<FName,FTraceTableDashboardViewFactory::FColumnData> & UE::Audio::Insights::FAudioBusDashboardViewFactory::GetColumns() const
```

Границы Ctags · строки 390–426

```
392 Объявляет — using namespace FAudioBusDashboardViewFactoryPrivate;
394 Объявляет — auto CreateColumnData = []() { return TMap<FName, FTraceTableDashboardViewFactory::FColumnData> { { "Active", { LOCTEXT("AudioBusDashboard_ActiveDisplayName", "Active"), [](const IDashboardDataViewEntry& InData) { return FText::GetEmpty(); }, nullptr, /* GetIconName */ false, /* bDefaultHidden */ 0.08f, /* FillWidth */ EHorizontalAlignment::HAlign_Center } }, { "Name", { LOCTEXT("AudioBusDashboard_NameColumnDisplayName", "Name"), [](const IDashboardDataViewEntry& InData) { return CastEntry(InData).GetDisplayName(); }, nullptr, /* GetIconName */ false, /* bDefaultHidden */ 0.92f, /* FillWidth */ EHorizontalAlignment::HAlign_Left } } }; };
423 Объявляет — static const TMap<FName, FTraceTableDashboardViewFactory::FColumnData> ColumnData = CreateColumnData();
425 Возвращает ColumnData
```

<a id="sym-100172"></a>

## UE::Audio::Insights::FAudioBusDashboardViewFactory::GetColumns::__anon23fcc5d90902

Plugins/AudioInsights/Source/AudioInsights/Private/Views/AudioBusDashboardViewFactory.cpp, строка 395 · function

```
UE::Audio::Insights::FAudioBusDashboardViewFactory::GetColumns::__anon23fcc5d90902()
```

Лямбда AST · строки 395–421

```
394 Захват лямбды — []
396 Возвращает TMap<FName, FTraceTableDashboardViewFactory::FColumnData> { { "Active", { LOCTEXT("AudioBusDashboard_ActiveDisplayName", "Active"), [](const IDashboardDataViewEntry& InData) { return FText::GetEmpty(); }, nullptr, /* GetIconName */ false, /* bDefaultHidden */ 0.08f, /* FillWidth */ EHorizontalAlignment::HAlign_Center } }, { "Name", { LOCTEXT("AudioBusDashboard_NameColumnDisplayName", "Name"), [](const IDashboardDataViewEntry& InData) { return CastEntry(InData).GetDisplayName(); }, nullptr, /* GetIconName */ false, /* bDefaultHidden */ 0.92f, /* FillWidth */ EHorizontalAlignment::HAlign_Left } } }
```

<a id="sym-100173"></a>

## UE::Audio::Insights::FAudioBusDashboardViewFactory::GetColumns::__anon23fcc5d90902::__anon23fcc5d90a02

Plugins/AudioInsights/Source/AudioInsights/Private/Views/AudioBusDashboardViewFactory.cpp, строка 402 · function

```
UE::Audio::Insights::FAudioBusDashboardViewFactory::GetColumns::__anon23fcc5d90902::__anon23fcc5d90a02(const IDashboardDataViewEntry& InData)
```

Лямбда AST · строки 402–402

```
402 Захват лямбды — []
402 Возвращает FText::GetEmpty()
```

<a id="sym-100174"></a>

## UE::Audio::Insights::FAudioBusDashboardViewFactory::GetColumns::__anon23fcc5d90902::__anon23fcc5d90b02

Plugins/AudioInsights/Source/AudioInsights/Private/Views/AudioBusDashboardViewFactory.cpp, строка 413 · function

```
UE::Audio::Insights::FAudioBusDashboardViewFactory::GetColumns::__anon23fcc5d90902::__anon23fcc5d90b02(const IDashboardDataViewEntry& InData)
```

Лямбда AST · строки 413–413

```
413 Захват лямбды — []
413 Возвращает CastEntry(InData).GetDisplayName()
```

<a id="sym-100175"></a>

## UE::Audio::Insights::FAudioBusDashboardViewFactory::SortTable

Plugins/AudioInsights/Source/AudioInsights/Private/Views/AudioBusDashboardViewFactory.cpp, строка 428 · function

```
void UE::Audio::Insights::FAudioBusDashboardViewFactory::SortTable()
```

AST · строки 428–478

```
430 Объявляет — using namespace FAudioBusDashboardViewFactoryPrivate;
432 Если (SortByColumn == "Active")
434   Если (SortMode == EColumnSortMode::Ascending)
436     Вызывает DataViewEntries.Sort([](const TSharedPtr<IDashboardDataViewEntry>& A, const TSharedPtr<IDashboardDataViewEntry>& B) { const FAudioBusDashboardEntry& AData = CastEntry(*A.Get()); const FAudioBusDashboardEntry& BData = CastEntry(*B.Get()); return !AData.bHasActivity && BData.bHasActivity; })
444   Иначе
444     Если (SortMode == EColumnSortMode::Descending)
446       Вызывает DataViewEntries.Sort([](const TSharedPtr<IDashboardDataViewEntry>& A, const TSharedPtr<IDashboardDataViewEntry>& B) { const FAudioBusDashboardEntry& AData = CastEntry(*A.Get()); const FAudioBusDashboardEntry& BData = CastEntry(*B.Get()); return !BData.bHasActivity && AData.bHasActivity; })
455 Иначе
455   Если (SortByColumn == "Name")
457     Если (SortMode == EColumnSortMode::Ascending)
459       Вызывает DataViewEntries.Sort([](const TSharedPtr<IDashboardDataViewEntry>& A, const TSharedPtr<IDashboardDataViewEntry>& B) { const FAudioBusDashboardEntry& AData = CastEntry(*A.Get()); const FAudioBusDashboardEntry& BData = CastEntry(*B.Get()); return AData.GetDisplayName().CompareToCaseIgnored(BData.GetDisplayName()) < 0; })
467     Иначе
467       Если (SortMode == EColumnSortMode::Descending)
469         Вызывает DataViewEntries.Sort([](const TSharedPtr<IDashboardDataViewEntry>& A, const TSharedPtr<IDashboardDataViewEntry>& B) { const FAudioBusDashboardEntry& AData = CastEntry(*A.Get()); const FAudioBusDashboardEntry& BData = CastEntry(*B.Get()); return BData.GetDisplayName().CompareToCaseIgnored(AData.GetDisplayName()) < 0; })
```

<a id="sym-100176"></a>

## UE::Audio::Insights::FAudioBusDashboardViewFactory::SortTable::__anon23fcc5d90c02

Plugins/AudioInsights/Source/AudioInsights/Private/Views/AudioBusDashboardViewFactory.cpp, строка 437 · function

```
UE::Audio::Insights::FAudioBusDashboardViewFactory::SortTable::__anon23fcc5d90c02(const TSharedPtr<IDashboardDataViewEntry>& A, const TSharedPtr<IDashboardDataViewEntry>& B)
```

Лямбда AST · строки 437–442

```
436 Захват лямбды — []
438 Объявляет — const FAudioBusDashboardEntry& AData = CastEntry(*A.Get());
439 Объявляет — const FAudioBusDashboardEntry& BData = CastEntry(*B.Get());
441 Возвращает !AData.bHasActivity && BData.bHasActivity
```

<a id="sym-100177"></a>

## UE::Audio::Insights::FAudioBusDashboardViewFactory::SortTable::__anon23fcc5d90d02

Plugins/AudioInsights/Source/AudioInsights/Private/Views/AudioBusDashboardViewFactory.cpp, строка 447 · function

```
UE::Audio::Insights::FAudioBusDashboardViewFactory::SortTable::__anon23fcc5d90d02(const TSharedPtr<IDashboardDataViewEntry>& A, const TSharedPtr<IDashboardDataViewEntry>& B)
```

Лямбда AST · строки 447–452

```
446 Захват лямбды — []
448 Объявляет — const FAudioBusDashboardEntry& AData = CastEntry(*A.Get());
449 Объявляет — const FAudioBusDashboardEntry& BData = CastEntry(*B.Get());
451 Возвращает !BData.bHasActivity && AData.bHasActivity
```

<a id="sym-100178"></a>

## UE::Audio::Insights::FAudioBusDashboardViewFactory::SortTable::__anon23fcc5d90e02

Plugins/AudioInsights/Source/AudioInsights/Private/Views/AudioBusDashboardViewFactory.cpp, строка 460 · function

```
UE::Audio::Insights::FAudioBusDashboardViewFactory::SortTable::__anon23fcc5d90e02(const TSharedPtr<IDashboardDataViewEntry>& A, const TSharedPtr<IDashboardDataViewEntry>& B)
```

Лямбда AST · строки 460–465

```
459 Захват лямбды — []
461 Объявляет — const FAudioBusDashboardEntry& AData = CastEntry(*A.Get());
462 Объявляет — const FAudioBusDashboardEntry& BData = CastEntry(*B.Get());
464 Возвращает AData.GetDisplayName().CompareToCaseIgnored(BData.GetDisplayName()) < 0
```

<a id="sym-100179"></a>

## UE::Audio::Insights::FAudioBusDashboardViewFactory::SortTable::__anon23fcc5d90f02

Plugins/AudioInsights/Source/AudioInsights/Private/Views/AudioBusDashboardViewFactory.cpp, строка 470 · function

```
UE::Audio::Insights::FAudioBusDashboardViewFactory::SortTable::__anon23fcc5d90f02(const TSharedPtr<IDashboardDataViewEntry>& A, const TSharedPtr<IDashboardDataViewEntry>& B)
```

Лямбда AST · строки 470–475

```
469 Захват лямбды — []
471 Объявляет — const FAudioBusDashboardEntry& AData = CastEntry(*A.Get());
472 Объявляет — const FAudioBusDashboardEntry& BData = CastEntry(*B.Get());
474 Возвращает BData.GetDisplayName().CompareToCaseIgnored(AData.GetDisplayName()) < 0
```

<a id="sym-100180"></a>

## UE::Audio::Insights::FAudioBusDashboardViewFactory::FilterByAudioBusName

Plugins/AudioInsights/Source/AudioInsights/Private/Views/AudioBusDashboardViewFactory.cpp, строка 480 · function

```
void UE::Audio::Insights::FAudioBusDashboardViewFactory::FilterByAudioBusName()
```

AST · строки 480–490

```
482 Объявляет — const FString FilterString = GetSearchFilterText().ToString();
484 Вызывает FTraceTableDashboardViewFactory::FilterEntries<FAudioBusTraceProvider>([&FilterString](const IDashboardDataViewEntry& Entry) { const FAudioBusDashboardEntry& AudioBusEntry = static_cast<const FAudioBusDashboardEntry&>(Entry); return AudioBusEntry.GetDisplayName().ToString().Contains(FilterString); })
```

<a id="sym-100181"></a>

## UE::Audio::Insights::FAudioBusDashboardViewFactory::FilterByAudioBusName::__anon23fcc5d91002

Plugins/AudioInsights/Source/AudioInsights/Private/Views/AudioBusDashboardViewFactory.cpp, строка 485 · function

```
UE::Audio::Insights::FAudioBusDashboardViewFactory::FilterByAudioBusName::__anon23fcc5d91002(const IDashboardDataViewEntry& Entry)
```

Лямбда AST · строки 485–489

```
484 Захват лямбды — [&FilterString]
486 Объявляет — const FAudioBusDashboardEntry& AudioBusEntry = static_cast<const FAudioBusDashboardEntry&>(Entry);
488 Возвращает AudioBusEntry.GetDisplayName().ToString().Contains(FilterString)
```

<a id="sym-100182"></a>

## UE::Audio::Insights::FAudioBusDashboardViewFactory::FilterByAudioBusType

Plugins/AudioInsights/Source/AudioInsights/Private/Views/AudioBusDashboardViewFactory.cpp, строка 492 · function

```
void UE::Audio::Insights::FAudioBusDashboardViewFactory::FilterByAudioBusType()
```

AST · строки 492–522

```
494 Объявляет — using namespace UE::Audio::Insights;
495 Объявляет — using namespace FAudioBusDashboardViewFactoryPrivate;
497 Объявляет — TArray<TSharedPtr<IDashboardDataViewEntry>> EntriesToFilterOut;
499 Объявляет — const EAudioBusTypeComboboxSelection SelectedAudioBusTypeEnum = SelectedAudioBusType.IsValid()? SelectedAudioBusType->Key : EAudioBusTypeComboboxSelection::All;
501 Перебор — for (const TSharedPtr<IDashboardDataViewEntry>& Entry : DataViewEntries)
503   Если (Entry.IsValid())
505     Объявляет — const FAudioBusDashboardEntry& AudioBusAssetDashboardEntry = CastEntry(*Entry);
507     Если (SelectedAudioBusTypeEnum != EAudioBusTypeComboboxSelection::All)
509       Если ((SelectedAudioBusTypeEnum == EAudioBusTypeComboboxSelection::AssetBased && AudioBusAssetDashboardEntry.AudioBusType != EAudioBusType::AssetBased) || (SelectedAudioBusTypeEnum == EAudioBusTypeComboboxSelection::CodeGenerated && AudioBusAssetDashboardEntry.AudioBusType != EAudioBusType::CodeGenerated))
512         Вызывает EntriesToFilterOut.Emplace(Entry)
518 Перебор — for (const TSharedPtr<IDashboardDataViewEntry>& Entry : EntriesToFilterOut)
520   Вызывает DataViewEntries.Remove(Entry)
```

<a id="sym-100183"></a>

## UE::Audio::Insights::FAudioBusDashboardViewFactory::RebuildAudioMeters

Plugins/AudioInsights/Source/AudioInsights/Private/Views/AudioBusDashboardViewFactory.cpp, строка 524 · function

```
void UE::Audio::Insights::FAudioBusDashboardViewFactory::RebuildAudioMeters() const
```

AST · строки 524–546

```
526 Объявляет — using namespace FAudioBusDashboardViewFactoryPrivate;
528 Перебор — for (const TSharedPtr<IDashboardDataViewEntry>& Entry : DataViewEntries)
530   Объявляет — const FAudioBusDashboardEntry& AudioBusDashboardEntry = CastEntry(*Entry);
532   Если (ShouldUpdateAudioMeter(AudioBusDashboardEntry))
534     Вызывает FAudioMeterProvider::OnAddAudioMeter.ExecuteIfBound(AudioBusDashboardEntry.AudioBusId, AudioBusDashboardEntry.AudioMeterInfo, AudioBusDashboardEntry.GetDisplayName(), AudioBusMeterTextColor)
536     Если (!AudioBusDashboardEntry.AudioMeterInfo->EnvelopeValues.IsEmpty())
538       Вызывает FAudioMeterProvider::OnUpdateAudioMeterInfo.ExecuteIfBound(AudioBusDashboardEntry.AudioBusId, AudioBusDashboardEntry.AudioMeterInfo, AudioBusDashboardEntry.GetDisplayName())
541   Иначе
543     Вызывает FAudioMeterProvider::OnRemoveAudioMeter.ExecuteIfBound(AudioBusDashboardEntry.AudioBusId)
```

<a id="sym-100184"></a>

## UE::Audio::Insights::FAudioBusDashboardViewFactory::ShouldUpdateAudioMeter

Plugins/AudioInsights/Source/AudioInsights/Private/Views/AudioBusDashboardViewFactory.cpp, строка 548 · function

```
bool UE::Audio::Insights::FAudioBusDashboardViewFactory::ShouldUpdateAudioMeter(const FAudioBusDashboardEntry & InAudioBusDashboardEntry) const
```

AST · строки 548–570

```
550 Ветка препроцессора — #if WITH_EDITOR
551   Если (!AudioBusProvider.IsValid())
553     Возвращает false
557 Если (CheckedAudioBuses.Contains(InAudioBusDashboardEntry.AudioBusId))
559   Возвращает true
562 Ветка препроцессора — #if !WITH_EDITOR
563   Если (!IAudioInsightsModule::IsLiveSession())
565     Возвращает InAudioBusDashboardEntry.bEnvelopeFollowerEnabled
569 Возвращает false
```

<a id="sym-100185"></a>

## UE::Audio::Insights::FAudioBusDashboardViewFactory::UpdateAudioMeters

Plugins/AudioInsights/Source/AudioInsights/Private/Views/AudioBusDashboardViewFactory.cpp, строка 572 · function

```
void UE::Audio::Insights::FAudioBusDashboardViewFactory::UpdateAudioMeters() const
```

AST · строки 572–586

```
574 Объявляет — using namespace FAudioBusDashboardViewFactoryPrivate;
576 Перебор — for (const TSharedPtr<IDashboardDataViewEntry>& Entry : DataViewEntries)
578   Объявляет — const FAudioBusDashboardEntry& AudioBusDashboardEntry = CastEntry(*Entry);
580   Если (CheckedAudioBuses.Find(AudioBusDashboardEntry.AudioBusId) != nullptr)
582     Вызывает SendAudioBusEnvelopeFollowerCVar(true, AudioBusDashboardEntry.AudioBusId)
583     Вызывает FAudioMeterProvider::OnUpdateAudioMeterInfo.ExecuteIfBound(AudioBusDashboardEntry.AudioBusId, AudioBusDashboardEntry.AudioMeterInfo, AudioBusDashboardEntry.GetDisplayName())
```

<a id="sym-100186"></a>

## UE::Audio::Insights::FAudioBusDashboardViewFactory::ReactivateAudioMeters

Plugins/AudioInsights/Source/AudioInsights/Private/Views/AudioBusDashboardViewFactory.cpp, строка 588 · function

```
void UE::Audio::Insights::FAudioBusDashboardViewFactory::ReactivateAudioMeters()
```

AST · строки 588–613

```
590 Объявляет — using namespace FAudioBusDashboardViewFactoryPrivate;
592 Цикл — for (auto It = PendingToReactivateAudioBusIds.CreateIterator(); It; ++It)
594   Объявляет — const TSharedPtr<IDashboardDataViewEntry>* FoundEntry = DataViewEntries.FindByPredicate([&AudioBusId = *It](const TSharedPtr<IDashboardDataViewEntry>& Entry) { const FAudioBusDashboardEntry& AudioBusDashboardEntry = CastEntry(*Entry); return AudioBusDashboardEntry.AudioBusId == AudioBusId; });
601   Если (FoundEntry)
603     Объявляет — const TSharedPtr<IDashboardDataViewEntry> Entry = *FoundEntry;
604     Объявляет — const FAudioBusDashboardEntry& AudioBusDashboardEntry = CastEntry(*Entry);
606     Вызывает SendAudioBusEnvelopeFollowerCVar(true, AudioBusDashboardEntry.AudioBusId)
607     Вызывает FAudioMeterProvider::OnAddAudioMeter.ExecuteIfBound(AudioBusDashboardEntry.AudioBusId, AudioBusDashboardEntry.AudioMeterInfo, AudioBusDashboardEntry.GetDisplayName(), AudioBusMeterTextColor)
608     Вызывает FAudioMeterProvider::OnUpdateAudioMeterInfo.ExecuteIfBound(AudioBusDashboardEntry.AudioBusId, AudioBusDashboardEntry.AudioMeterInfo, AudioBusDashboardEntry.GetDisplayName())
610     Вызывает It.RemoveCurrent()
```

<a id="sym-100187"></a>

## UE::Audio::Insights::FAudioBusDashboardViewFactory::ReactivateAudioMeters::__anon23fcc5d91102

Plugins/AudioInsights/Source/AudioInsights/Private/Views/AudioBusDashboardViewFactory.cpp, строка 595 · function

```
UE::Audio::Insights::FAudioBusDashboardViewFactory::ReactivateAudioMeters::__anon23fcc5d91102(const TSharedPtr<IDashboardDataViewEntry>& Entry)
```

Лямбда AST · строки 595–599

```
594 Захват лямбды — [&AudioBusId = *It]
596 Объявляет — const FAudioBusDashboardEntry& AudioBusDashboardEntry = CastEntry(*Entry);
598 Возвращает AudioBusDashboardEntry.AudioBusId == AudioBusId
```

<a id="sym-100188"></a>

## UE::Audio::Insights::FAudioBusDashboardViewFactory::HandleOnAudioBusAdded

Plugins/AudioInsights/Source/AudioInsights/Private/Views/AudioBusDashboardViewFactory.cpp, строка 615 · function

```
void UE::Audio::Insights::FAudioBusDashboardViewFactory::HandleOnAudioBusAdded(const uint32 InAudioBusId)
```

Передаёт управление RequestListRefresh без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 615–618

```
617 Вызывает RequestListRefresh()
```

<a id="sym-100189"></a>

## UE::Audio::Insights::FAudioBusDashboardViewFactory::HandleOnAudioBusRemoved

Plugins/AudioInsights/Source/AudioInsights/Private/Views/AudioBusDashboardViewFactory.cpp, строка 620 · function

```
void UE::Audio::Insights::FAudioBusDashboardViewFactory::HandleOnAudioBusRemoved(const uint32 InAudioBusId)
```

AST · строки 620–627

```
622 Объявляет — using namespace FAudioBusDashboardViewFactoryPrivate;
624 Вызывает SendAudioBusEnvelopeFollowerCVar(false, InAudioBusId)
625 Вызывает FAudioMeterProvider::OnRemoveAudioMeter.ExecuteIfBound(InAudioBusId)
626 Вызывает RequestListRefresh()
```

<a id="sym-100190"></a>

## UE::Audio::Insights::FAudioBusDashboardViewFactory::HandleOnAudioBusStarted

Plugins/AudioInsights/Source/AudioInsights/Private/Views/AudioBusDashboardViewFactory.cpp, строка 629 · function

```
void UE::Audio::Insights::FAudioBusDashboardViewFactory::HandleOnAudioBusStarted(const uint32 InAudioBusId)
```

AST · строки 629–636

```
631 Если (CheckedAudioBuses.Contains(InAudioBusId))
633   Вызывает PendingToReactivateAudioBusIds.Emplace(InAudioBusId)
634   Записывает в bShouldReactivateAudioMeters значение true
```

<a id="sym-100191"></a>

## UE::Audio::Insights::FAudioBusDashboardViewFactory::HandleOnTimeMarkerUpdated

Plugins/AudioInsights/Source/AudioInsights/Private/Views/AudioBusDashboardViewFactory.cpp, строка 638 · function

```
void UE::Audio::Insights::FAudioBusDashboardViewFactory::HandleOnTimeMarkerUpdated()
```

Выполняет присваивание bShouldRebuildAudioMeters из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 638–641

```
640 Записывает в bShouldRebuildAudioMeters значение true
```

<a id="sym-100192"></a>

## UE::Audio::Insights::FAudioBusDashboardViewFactory::HandleOnTimeControlMethodReset

Plugins/AudioInsights/Source/AudioInsights/Private/Views/AudioBusDashboardViewFactory.cpp, строка 643 · function

```
void UE::Audio::Insights::FAudioBusDashboardViewFactory::HandleOnTimeControlMethodReset()
```

Выполняет присваивание bShouldRebuildAudioMeters из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 643–646

```
645 Записывает в bShouldRebuildAudioMeters значение true
```

<a id="sym-100193"></a>

## UE::Audio::Insights::FAudioBusDashboardViewFactory::RequestListRefresh

Plugins/AudioInsights/Source/AudioInsights/Private/Views/AudioBusDashboardViewFactory.cpp, строка 648 · function

```
void UE::Audio::Insights::FAudioBusDashboardViewFactory::RequestListRefresh()
```

AST · строки 648–656

```
650 Если (FilteredEntriesListView.IsValid())
652   Вызывает FilteredEntriesListView->RequestListRefresh()
655 Записывает в bListRefreshed значение true
```

<a id="sym-100194"></a>

## UE::Audio::Insights::AudioEventLogPrivate::CastEntry

Plugins/AudioInsights/Source/AudioInsights/Private/Views/AudioEventLogDashboardViewFactory.cpp, строка 26 · function

```
const FAudioEventLogDashboardEntry & UE::Audio::Insights::AudioEventLogPrivate::CastEntry(const IDashboardDataViewEntry & InData)
```

Границы Ctags · строки 26–29

```
28 Возвращает static_cast<const FAudioEventLogDashboardEntry&>(InData)
```

<a id="sym-100195"></a>

## UE::Audio::Insights::AudioEventLogPrivate::CastEntry

Plugins/AudioInsights/Source/AudioInsights/Private/Views/AudioEventLogDashboardViewFactory.cpp, строка 31 · function

```
FAudioEventLogDashboardEntry & UE::Audio::Insights::AudioEventLogPrivate::CastEntry(IDashboardDataViewEntry & InData)
```

Границы Ctags · строки 31–34

```
33 Возвращает static_cast<FAudioEventLogDashboardEntry&>(InData)
```

<a id="sym-100196"></a>

## UE::Audio::Insights::AudioEventLogPrivate::CanClearLog

Plugins/AudioInsights/Source/AudioInsights/Private/Views/AudioEventLogDashboardViewFactory.cpp, строка 36 · function

```
bool UE::Audio::Insights::AudioEventLogPrivate::CanClearLog()
```

AST · строки 36–43

```
38 Ветка препроцессора — #if WITH_EDITOR
39   Возвращает true
40   Ветка препроцессора — #else
41     Возвращает IAudioInsightsModule::IsLiveSession()
```

<a id="sym-100197"></a>

## UE::Audio::Insights::AudioEventLogPrivate::FindLocalizedName

Plugins/AudioInsights/Source/AudioInsights/Private/Views/AudioEventLogDashboardViewFactory.cpp, строка 68 · function

```
FText UE::Audio::Insights::AudioEventLogPrivate::FindLocalizedName(const FString & Key,const TMap<FString,FText> & InBuiltinNames,const TMap<FString,FText> & InExternalNames)
```

AST · строки 68–83

```
70 Объявляет — const FText* const Found = InBuiltinNames.Find(Key);
71 Если (Found != nullptr)
73   Возвращает *Found
76 Объявляет — const FText* const ExternalFound = InExternalNames.Find(Key);
77 Если (ExternalFound != nullptr)
79   Возвращает *ExternalFound
82 Возвращает FText::FromString(Key)
```

<a id="sym-100198"></a>

## UE::Audio::Insights::AudioEventLogPrivate::GetLocalizedEventTypeName

Plugins/AudioInsights/Source/AudioInsights/Private/Views/AudioEventLogDashboardViewFactory.cpp, строка 85 · function

```
FText UE::Audio::Insights::AudioEventLogPrivate::GetLocalizedEventTypeName(const FString & EventType,const TMap<FString,FText> & InExternalDisplayNames)
```

AST · строки 85–119

```
87 Объявляет — using namespace ::Audio::Trace::EventLog;
89 Объявляет — static const TMap<FString, FText> LocalizedNames = { { ID::SoundStart, LOCTEXT("EventLogTraceMessage_Playing", "Playing") }, { ID::SoundStop, LOCTEXT("EventLogTraceMessage_Stopped", "Stopped") }, { ID::SoundVirtualized, LOCTEXT("EventLogTraceMessage_Virtualize", "Virtualized") }, { ID::SoundRealized, LOCTEXT("EventLogTraceMessage_Realize", "Realized") }, { ID::PlayRequestSoundHandle, LOCTEXT("EventLogTraceMessage_PlayRequestedSoundHandle", "Play Request : Sound Handle") }, { ID::StopRequestedSoundHandle, LOCTEXT("EventLogTraceMessage_StopRequestedSoundHandle", "Stop Request : Sound Handle") }, { ID::PlayRequestAudioComponent, LOCTEXT("EventLogTraceMessage_PlayRequestedAudioComponent", "Play Request : Audio Component") }, { ID::StopRequestAudioComponent, LOCTEXT("EventLogTraceMessage_StopRequestedAudioComponent", "Stop Request : Audio Component") }, { ID::PlayRequestOneShot, LOCTEXT("EventLogTraceMessage_PlayRequestedOneShot", "Play Request : One shot") }, { ID::PlayRequestSoundAtLocation, LOCTEXT("EventLogTraceMessage_PlayRequestedSoundAtLocation", "Play Request : Sound at location") }, { ID::PlayRequestSound2D, LOCTEXT("EventLogTraceMessage_PlayRequested2DSound", "Play Request : Play Sound 2D") }, { ID::PlayRequestSlateSound, LOCTEXT("EventLogTraceMessage_PlayRequestedSlateSound", "Play Request : Slate Sound") }, { ID::StopRequestActiveSound, LOCTEXT("EventLogTraceMessage_StopRequestedActiveSound", "Stop Request : Active Sound") }, { ID::StopRequestSoundsUsingResource, LOCTEXT("EventLogTraceMessage_StopRequestedSoundsUsingResource", "Stop Request : Sounds using resource") }, { ID::StopRequestConcurrency, LOCTEXT("EventLogTraceMessage_StopRequestedConcurrency", "Stop Request : Concurrency") }, { ID::PauseSoundRequested, LOCTEXT("EventLogTraceMessage_PauseSoundRequested", "Paused") }, { ID::ResumeSoundRequested, LOCTEXT("EventLogTraceMessage_ResumeSoundRequested", "Resumed") }, { ID::StopAllRequested, LOCTEXT("EventLogTraceMessage_StopAllRequested", "Stop All") }, { ID::FlushAudioDeviceRequested, LOCTEXT("EventLogTraceMessage_FlushAudioDeviceRequested", "Flush Audio Device") }, { ID::PlayFailedNotPlayable, LOCTEXT("EventLogTraceMessage_PlayFailedNotPlayable", "Play Failed : Not playable") }, { ID::PlayFailedOutOfRange, LOCTEXT("EventLogTraceMessage_PlayFailedOutOfRange", "Play Failed : Out of range") }, { ID::PlayFailedDebugFiltered, LOCTEXT("EventLogTraceMessage_PlayFailedDebugFiltered", "Play Failed : Debug filtered") }, { ID::PlayFailedConcurrency, LOCTEXT("EventLogTraceMessage_PlayFailedConcurrency", "Play Failed : Concurrency") }, { ID::PIEStarted, LOCTEXT("EventLogTraceMessage_PIEStarted", "PIE Started") }, { ID::PIEStopped, LOCTEXT("EventLogTraceMessage_PIEStopped", "PIE Stopped") }, };
118 Возвращает FindLocalizedName(EventType, LocalizedNames, InExternalDisplayNames)
```

<a id="sym-100199"></a>

## UE::Audio::Insights::AudioEventLogPrivate::GetLocalizedCategoryName

Plugins/AudioInsights/Source/AudioInsights/Private/Views/AudioEventLogDashboardViewFactory.cpp, строка 121 · function

```
FText UE::Audio::Insights::AudioEventLogPrivate::GetLocalizedCategoryName(const FString & Category,const TMap<FString,FText> & InExternalDisplayNames)
```

AST · строки 121–136

```
123 Объявляет — static const TMap<FString, FText> LocalizedNames = { { CategorySoundActivity, LOCTEXT("EventLogCategory_SoundActivity", "Sound Activity") }, { CategoryVirtualization, LOCTEXT("EventLogCategory_Virtualization", "Virtualization") }, { CategoryPlayRequests, LOCTEXT("EventLogCategory_PlayRequests", "Play Requests") }, { CategoryStopRequests, LOCTEXT("EventLogCategory_StopRequests", "Stop Requests") }, { CategoryPlayErrors, LOCTEXT("EventLogCategory_PlayErrors", "Play Errors") }, { CategoryMessages, LOCTEXT("EventLogCategory_Messages", "Messages") }, { CategoryPIESession, LOCTEXT("EventLogCategory_PIESession", "PIE Session") }, { CategoryCustom, LOCTEXT("EventLogCategory_Custom", "Custom") }, };
135 Возвращает FindLocalizedName(Category, LocalizedNames, InExternalDisplayNames)
```

<a id="sym-100200"></a>

## UE::Audio::Insights::FAudioEventLogDashboardViewFactory::GetInitEventTypeFilters

Plugins/AudioInsights/Source/AudioInsights/Private/Views/AudioEventLogDashboardViewFactory.cpp, строка 139 · function

```
const TMap<FString,TSet<FString>> UE::Audio::Insights::FAudioEventLogDashboardViewFactory::GetInitEventTypeFilters()
```

AST · строки 139–220

```
141 Объявляет — using namespace AudioEventLogPrivate;
142 Объявляет — using namespace ::Audio::Trace::EventLog;
144 Возвращает { { CategorySoundActivity, { ID::SoundStart, ID::SoundStop, ID::PauseSoundRequested, ID::ResumeSoundRequested } }, { CategoryVirtualization, { ID::SoundVirtualized, ID::SoundRealized } }, { CategoryPlayRequests, { ID::PlayRequestSoundHandle, ID::PlayRequestAudioComponent, ID::PlayRequestOneShot, ID::PlayRequestSoundAtLocation, ID::PlayRequestSound2D, ID::PlayRequestSlateSound } }, { CategoryStopRequests, { ID::StopAllRequested, ID::StopRequestedSoundHandle, ID::StopRequestAudioComponent, ID::StopRequestActiveSound, ID::StopRequestSoundsUsingResource, ID::StopRequestConcurrency } }, { CategoryPlayErrors, { ID::PlayFailedNotPlayable, ID::PlayFailedOutOfRange, ID::PlayFailedDebugFiltered, ID::PlayFailedConcurrency, } }, { CategoryMessages, { ID::FlushAudioDeviceRequested } }, { CategoryPIESession, { ID::PIEStarted, ID::PIEStopped } }, { CategoryCustom, { // Auto-populates with custom events from users which haven't been categorized } } }
```

<a id="sym-100201"></a>

## UE::Audio::Insights::FAudioEventLogDashboardViewFactory::FAudioEventLogDashboardViewFactory

Plugins/AudioInsights/Source/AudioInsights/Private/Views/AudioEventLogDashboardViewFactory.cpp, строка 224 · function

```
UE::Audio::Insights::FAudioEventLogDashboardViewFactory::FAudioEventLogDashboardViewFactory()
```

AST · строки 224–251

```
225 Инициализирует — : InitEventTypeFilters(GetInitEventTypeFilters())
227 Объявляет — using namespace AudioEventLogPrivate;
229 Объявляет — FTraceModule& AudioInsightsTraceModule = static_cast<FTraceModule&>(FAudioInsightsModule::GetChecked().GetTraceModule());
230 Вызывает AudioInsightsTraceModule.OnAnalysisStarting.AddRaw(this, &FAudioEventLogDashboardViewFactory::OnAnalysisStarting)
232 Записывает в AudioEventLogTraceProvider значение MakeShared<FAudioEventLogTraceProvider>()
234 Вызывает AudioInsightsTraceModule.AddTraceProvider(AudioEventLogTraceProvider)
236 Записывает в Providers значение TArray<TSharedPtr<FTraceProviderBase>> { AudioEventLogTraceProvider }
241 Записывает в SortByColumn значение TimestampColumnID
242 Записывает в SortMode значение EColumnSortMode::Ascending
244 Вызывает FAudioEventLogEditorCommands::Register()
245 Вызывает BindCommands()
247 Ветка препроцессора — #if WITH_EDITOR
248   Вызывает FAudioEventLogSettings::OnReadSettings.AddRaw(this, &FAudioEventLogDashboardViewFactory::OnReadEditorSettings)
249   Вызывает FAudioEventLogSettings::OnWriteSettings.AddRaw(this, &FAudioEventLogDashboardViewFactory::OnWriteEditorSettings)
```

<a id="sym-100202"></a>

## UE::Audio::Insights::FAudioEventLogDashboardViewFactory::~FAudioEventLogDashboardViewFactory

Plugins/AudioInsights/Source/AudioInsights/Private/Views/AudioEventLogDashboardViewFactory.cpp, строка 253 · function

```
UE::Audio::Insights::FAudioEventLogDashboardViewFactory::~FAudioEventLogDashboardViewFactory()
```

AST · строки 253–271

```
255 Если (FModuleManager::Get().IsModuleLoaded("AudioInsights"))
257   Если (IModularFeatures::Get().IsModularFeatureAvailable(TraceServices::ModuleFeatureName))
259     Объявляет — FTraceModule& TraceModule = static_cast<FTraceModule&>(FAudioInsightsModule::GetChecked().GetTraceModule());
260     Вызывает TraceModule.OnAnalysisStarting.RemoveAll(this)
265 Ветка препроцессора — #if WITH_EDITOR
266   Вызывает FAudioEventLogSettings::OnReadSettings.RemoveAll(this)
267   Вызывает FAudioEventLogSettings::OnWriteSettings.RemoveAll(this)
270 Вызывает FAudioEventLogEditorCommands::Unregister()
```

<a id="sym-100203"></a>

## UE::Audio::Insights::FAudioEventLogDashboardViewFactory::BindCommands

Plugins/AudioInsights/Source/AudioInsights/Private/Views/AudioEventLogDashboardViewFactory.cpp, строка 273 · function

```
void UE::Audio::Insights::FAudioEventLogDashboardViewFactory::BindCommands()
```

AST · строки 273–285

```
275 Записывает в CommandList значение MakeShared<FUICommandList>()
277 Объявляет — const FAudioEventLogEditorCommands& Commands = FAudioEventLogEditorCommands::Get();
279 Вызывает CommandList->MapAction(Commands.GetResetInspectTimestampCommand(), FExecuteAction::CreateLambda([this]() { ResetInspectTimestamp(); }))
281 Ветка препроцессора — #if WITH_EDITOR
282   Вызывает CommandList->MapAction(Commands.GetBrowseCommand(), FExecuteAction::CreateLambda([this]() { BrowseToAsset(); }))
283   Вызывает CommandList->MapAction(Commands.GetEditCommand(), FExecuteAction::CreateLambda([this]() { OpenAsset(); }))
```

<a id="sym-100204"></a>

## UE::Audio::Insights::FAudioEventLogDashboardViewFactory::BindCommands::__anona1d5b3f30102

Plugins/AudioInsights/Source/AudioInsights/Private/Views/AudioEventLogDashboardViewFactory.cpp, строка 279 · function

```
UE::Audio::Insights::FAudioEventLogDashboardViewFactory::BindCommands::__anona1d5b3f30102()
```

Лямбда AST · строки 279–279

```
279 Захват лямбды — [this]
279 Вызывает ResetInspectTimestamp()
```

<a id="sym-100205"></a>

## UE::Audio::Insights::FAudioEventLogDashboardViewFactory::BindCommands::__anona1d5b3f30202

Plugins/AudioInsights/Source/AudioInsights/Private/Views/AudioEventLogDashboardViewFactory.cpp, строка 282 · function

```
UE::Audio::Insights::FAudioEventLogDashboardViewFactory::BindCommands::__anona1d5b3f30202()
```

Лямбда AST · строки 282–282

```
282 Захват лямбды — [this]
282 Вызывает BrowseToAsset()
```

<a id="sym-100206"></a>

## UE::Audio::Insights::FAudioEventLogDashboardViewFactory::BindCommands::__anona1d5b3f30302

Plugins/AudioInsights/Source/AudioInsights/Private/Views/AudioEventLogDashboardViewFactory.cpp, строка 283 · function

```
UE::Audio::Insights::FAudioEventLogDashboardViewFactory::BindCommands::__anona1d5b3f30302()
```

Лямбда AST · строки 283–283

```
283 Захват лямбды — [this]
283 Вызывает OpenAsset()
```

<a id="sym-100207"></a>

## UE::Audio::Insights::FAudioEventLogDashboardViewFactory::ClearInspectState

Plugins/AudioInsights/Source/AudioInsights/Private/Views/AudioEventLogDashboardViewFactory.cpp, строка 287 · function

```
void UE::Audio::Insights::FAudioEventLogDashboardViewFactory::ClearInspectState()
```

AST · строки 287–297

```
289 Вызывает FocusedItem.Reset()
290 Записывает в bAutoScroll значение true
292 Если (FilteredEntriesListView.IsValid())
294   Вызывает FilteredEntriesListView->ClearSelection()
295   Вызывает FilteredEntriesListView->ClearHighlightedItems()
```

<a id="sym-100208"></a>

## UE::Audio::Insights::FAudioEventLogDashboardViewFactory::ResetInspectTimestamp

Plugins/AudioInsights/Source/AudioInsights/Private/Views/AudioEventLogDashboardViewFactory.cpp, строка 299 · function

```
void UE::Audio::Insights::FAudioEventLogDashboardViewFactory::ResetInspectTimestamp()
```

AST · строки 299–305

```
301 Вызывает ClearInspectState()
303 Объявляет — FAudioInsightsModule& AudioInsightsModule = FAudioInsightsModule::GetChecked();
304 Вызывает AudioInsightsModule.GetTimingViewExtender().ResumeTimeMarker()
```

<a id="sym-100209"></a>

## UE::Audio::Insights::FAudioEventLogDashboardViewFactory::GetName

Plugins/AudioInsights/Source/AudioInsights/Private/Views/AudioEventLogDashboardViewFactory.cpp, строка 307 · function

```
FName UE::Audio::Insights::FAudioEventLogDashboardViewFactory::GetName() const
```

AST · строки 307–310

```
309 Возвращает "EventLog"
```

<a id="sym-100210"></a>

## UE::Audio::Insights::FAudioEventLogDashboardViewFactory::GetDisplayName

Plugins/AudioInsights/Source/AudioInsights/Private/Views/AudioEventLogDashboardViewFactory.cpp, строка 312 · function

```
FText UE::Audio::Insights::FAudioEventLogDashboardViewFactory::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "AudioDashboard_AudioEventLog_Name", "Event Log". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 312–315

```
314 Возвращает LOCTEXT("AudioDashboard_AudioEventLog_Name", "Event Log")
```

<a id="sym-100211"></a>

## UE::Audio::Insights::FAudioEventLogDashboardViewFactory::GetDefaultTabStack

Plugins/AudioInsights/Source/AudioInsights/Private/Views/AudioEventLogDashboardViewFactory.cpp, строка 317 · function

```
EDefaultDashboardTabStack UE::Audio::Insights::FAudioEventLogDashboardViewFactory::GetDefaultTabStack() const
```

AST · строки 317–320

```
319 Возвращает EDefaultDashboardTabStack::Log
```

<a id="sym-100212"></a>

## UE::Audio::Insights::FAudioEventLogDashboardViewFactory::GetIcon

Plugins/AudioInsights/Source/AudioInsights/Private/Views/AudioEventLogDashboardViewFactory.cpp, строка 322 · function

```
FSlateIcon UE::Audio::Insights::FAudioEventLogDashboardViewFactory::GetIcon() const
```

AST · строки 322–325

```
324 Возвращает FSlateStyle::Get().CreateIcon("AudioInsights.Icon.Log")
```

<a id="sym-100213"></a>

## UE::Audio::Insights::FAudioEventLogDashboardViewFactory::OnDataRowKeyInput

Plugins/AudioInsights/Source/AudioInsights/Private/Views/AudioEventLogDashboardViewFactory.cpp, строка 327 · function

```
FReply UE::Audio::Insights::FAudioEventLogDashboardViewFactory::OnDataRowKeyInput(const FGeometry & Geometry,const FKeyEvent & KeyEvent) const
```

AST · строки 327–330

```
329 Возвращает (CommandList && CommandList->ProcessCommandBindings(KeyEvent)) ? FReply::Handled() : FReply::Unhandled()
```

<a id="sym-100214"></a>

## UE::Audio::Insights::FAudioEventLogDashboardViewFactory::MakeWidget

Plugins/AudioInsights/Source/AudioInsights/Private/Views/AudioEventLogDashboardViewFactory.cpp, строка 332 · function

```
TSharedRef<SWidget> UE::Audio::Insights::FAudioEventLogDashboardViewFactory::MakeWidget(TSharedRef<SDockTab> OwnerTab,const FSpawnTabArgs & SpawnTabArgs)
```

AST · строки 332–367

```
334 Объявляет — FAudioInsightsModule& AudioInsightsModule = FAudioInsightsModule::GetChecked();
335 Вызывает AudioInsightsModule.GetTimingViewExtender().OnTimingViewTimeMarkerChanged.AddSP(this, &FAudioEventLogDashboardViewFactory::OnTimingViewTimeMarkerChanged)
336 Вызывает AudioInsightsModule.GetTimingViewExtender().OnTimeControlMethodReset.AddSP(this, &FAudioEventLogDashboardViewFactory::OnTimeControlMethodReset)
338 Если (!DashboardWidget.IsValid())
340   Записывает в DashboardWidget значение FTraceTableDashboardViewFactory::MakeWidget(OwnerTab, SpawnTabArgs)
342   Если (FilteredEntriesListView.IsValid())
344     Вызывает FilteredEntriesListView->SetSelectionMode(ESelectionMode::SingleToggle)
345     Вызывает FilteredEntriesListView->OnMouseWheelDetected.AddSP(this, &FAudioEventLogDashboardViewFactory::OnUpdateAutoScroll)
348   Если (HeaderRowWidget.IsValid())
350     Записывает в VisibleColumnsSettingsMenu значение MakeShared<FVisibleColumnsSettingsMenu<FAudioEventLogVisibleColumns>>(HeaderRowWidget.ToSharedRef(), FAudioEventLogVisibleColumns())
352     Вызывает VisibleColumnsSettingsMenu->OnVisibleColumnsSettingsUpdated.AddSPLambda(this, []() { #if WITH_EDITOR FAudioEventLogSettings::OnRequestWriteSettings.Broadcast(); #endif // WITH_EDITOR })
361 Ветка препроцессора — #if WITH_EDITOR
363   Вызывает FAudioEventLogSettings::OnRequestReadSettings.Broadcast()
366 Возвращает DashboardWidget->AsShared()
```

<a id="sym-100215"></a>

## UE::Audio::Insights::FAudioEventLogDashboardViewFactory::MakeWidget::__anona1d5b3f30402

Plugins/AudioInsights/Source/AudioInsights/Private/Views/AudioEventLogDashboardViewFactory.cpp, строка 353 · function

```
UE::Audio::Insights::FAudioEventLogDashboardViewFactory::MakeWidget::__anona1d5b3f30402()
```

Лямбда AST · строки 353–357

```
352 Захват лямбды — []
354 Ветка препроцессора — #if WITH_EDITOR
355   Вызывает FAudioEventLogSettings::OnRequestWriteSettings.Broadcast()
```

<a id="sym-100216"></a>

## UE::Audio::Insights::FAudioEventLogDashboardViewFactory::RefreshFilteredEntriesListView

Plugins/AudioInsights/Source/AudioInsights/Private/Views/AudioEventLogDashboardViewFactory.cpp, строка 369 · function

```
void UE::Audio::Insights::FAudioEventLogDashboardViewFactory::RefreshFilteredEntriesListView()
```

AST · строки 369–399

```
371 Вызывает FTraceObjectTableDashboardViewFactory::RefreshFilteredEntriesListView()
373 Если (!FilteredEntriesListView.IsValid())
375   Завершает вызов без значения
378 Если (FilteredEntriesListView->IsUserScrolling())
380   Завершает вызов без значения
383 Объявляет — const TSharedPtr<IDashboardDataViewEntry> FocusedItemShared = FocusedItem.Pin();
384 Если (FocusedItemShared.IsValid())
386   Вызывает FilteredEntriesListView->RequestScrollIntoView(FocusedItemShared)
388 Иначе
388   Если (bAutoScroll)
390     Если (SortMode == EColumnSortMode::Ascending)
392       Вызывает FilteredEntriesListView->ScrollToBottom()
394     Иначе
394       Если (SortMode == EColumnSortMode::Descending)
396         Вызывает FilteredEntriesListView->ScrollToTop()
```

<a id="sym-100217"></a>

## UE::Audio::Insights::FAudioEventLogDashboardViewFactory::ProcessEntries

Plugins/AudioInsights/Source/AudioInsights/Private/Views/AudioEventLogDashboardViewFactory.cpp, строка 401 · function

```
void UE::Audio::Insights::FAudioEventLogDashboardViewFactory::ProcessEntries(FTraceTableDashboardViewFactory::EProcessReason Reason)
```

AST · строки 401–453

```
403 Объявляет — using namespace AudioEventLogPrivate;
405 Объявляет — const FString FilterString = GetSearchFilterText().ToString();
406 Вызывает FTraceTableDashboardViewFactory::FilterEntries<FAudioEventLogTraceProvider>([this, &FilterString](const IDashboardDataViewEntry& Entry) { UpdateCustomEventLogFilters(Entry); const FAudioEventLogDashboardEntry& EventLogEntry = static_cast<const FAudioEventLogDashboardEntry&>(Entry); const FEventLogFilterID* FilterID = EventFilterTypes.Find(EventLogEntry.EventName); const bool bPassesEventTypeFilter = FilterID ? PassesEventTypeFilter(*FilterID) : true; if (bPassesEventTypeFilter) { if (FilterString.IsNumeric() && LexToString(EventLogEntry.PlayOrder).Equals(FilterString)) { return true; } else if (EventLogEntry.GetDisplayName().ToString().Contains(FilterString) || EventLogEntry.ActorLabel.Contains(FilterString) || EventLogEntry.AudioComponentName.Contains(FilterString)) { return true; } } return false; })
431 Если (Reason == EProcessReason::EntriesUpdated && FilteredEntriesListView.IsValid())
434   Перебор — for (const TSharedPtr<IDashboardDataViewEntry>& Entry : FilteredEntriesListView->GetItems())
436     Если (!Entry.IsValid())
438       Переходит к следующей итерации — continue;
441     Объявляет — FAudioEventLogDashboardEntry& EventLogEntry = CastEntry(*Entry);
442     Если (EventLogEntry.CachedState == EAudioEventCacheState::NextToBeDeleted)
444       Записывает в EventLogEntry.bCacheStatusIsDirty значение false
446     Иначе
449       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-100218"></a>

## UE::Audio::Insights::FAudioEventLogDashboardViewFactory::ProcessEntries::__anona1d5b3f30502

Plugins/AudioInsights/Source/AudioInsights/Private/Views/AudioEventLogDashboardViewFactory.cpp, строка 407 · function

```
UE::Audio::Insights::FAudioEventLogDashboardViewFactory::ProcessEntries::__anona1d5b3f30502(const IDashboardDataViewEntry& Entry)
```

Лямбда AST · строки 407–429

```
406 Захват лямбды — [this, &FilterString]
408 Вызывает UpdateCustomEventLogFilters(Entry)
410 Объявляет — const FAudioEventLogDashboardEntry& EventLogEntry = static_cast<const FAudioEventLogDashboardEntry&>(Entry);
412 Объявляет — const FEventLogFilterID* FilterID = EventFilterTypes.Find(EventLogEntry.EventName);
414 Объявляет — const bool bPassesEventTypeFilter = FilterID ? PassesEventTypeFilter(*FilterID) : true;
416 Если (bPassesEventTypeFilter)
418   Если (FilterString.IsNumeric() && LexToString(EventLogEntry.PlayOrder).Equals(FilterString))
420     Возвращает true
422   Иначе
422     Если (EventLogEntry.GetDisplayName().ToString().Contains(FilterString) || EventLogEntry.ActorLabel.Contains(FilterString) || EventLogEntry.AudioComponentName.Contains(FilterString))
424       Возвращает true
428 Возвращает false
```

<a id="sym-100219"></a>

## UE::Audio::Insights::FAudioEventLogDashboardViewFactory::GetColumns

Plugins/AudioInsights/Source/AudioInsights/Private/Views/AudioEventLogDashboardViewFactory.cpp, строка 455 · function

```
const TMap<FName,FTraceTableDashboardViewFactory::FColumnData> & UE::Audio::Insights::FAudioEventLogDashboardViewFactory::GetColumns() const
```

Границы Ctags · строки 455–633

```
457 Объявляет — using namespace AudioEventLogPrivate;
459 Объявляет — auto CreateColumnData = [this]() { FAudioEventLogVisibleColumns VisibleColumns; if (VisibleColumnsSettingsMenu.IsValid()) { VisibleColumnsSettingsMenu->WriteToSettings(VisibleColumns); } return TMap<FName, FTraceTableDashboardViewFactory::FColumnData> { { CacheStatusColumnID, { CacheStatusColumnDisplayName, [](const IDashboardDataViewEntry& InData) { return FText::GetEmpty(); }, /* GetDisplayValue */ [](const IDashboardDataViewEntry& InData) -> FName { return FName("AudioInsights.Icon.EventLog.MarkedForDelete"); }, !VisibleColumns.GetIsVisible(CacheStatusColumnID) /* bDefaultHidden */, 0.1f /* FillWidth */, HAlign_Center /* Alignment */, [this](const IDashboardDataViewEntry& InData) -> FLinearColor /* GetIconColor */ { const FAudioEventLogDashboardEntry& Entry = CastEntry(InData); switch (Entry.CachedState) { case EAudioEventCacheState::NextToBeDeleted: return Entry.bCacheStatusIsDirty ? FLinearColor::Transparent : FLinearColor::White; default: break; } return FLinearColor::Transparent; }, [](const IDashboardDataViewEntry& InData) -> FText /* GetIconTooltip */ { const FAudioEventLogDashboardEntry& Entry = CastEntry(InData); switch (Entry.CachedState) { case EAudioEventCacheState::NextToBeDeleted: return LOCTEXT("AudioEventLog_NextToBeDeleted", "This event has been marked for deletion the next time the cache is full."); default: break; } return FText::GetEmpty(); }, FName("AudioInsights.Icon.EventLog.MarkedForDelete"), /* GetHeaderRowIconName */ CacheStatusColumnDisplayName, /* HeaderRowTooltip */ false /* bShowDisplayName */ } }, { MessageIDColumnID, { LOCTEXT("AudioEventLog_MessageIDColumnDisplayName", "ID"), [](const IDashboardDataViewEntry& InData) { return FText::AsNumber(CastEntry(InData).MessageID); }, nullptr /* GetIconName */, !VisibleColumns.GetIsVisible(MessageIDColumnID) /* bDefaultHidden */, 0.1f /* FillWidth */ } }, { TimestampColumnID, { LOCTEXT("AudioEventLog_TimestampColumnDisplayName", "Timestamp"), [this](const IDashboardDataViewEntry& InData) { return FSlateStyle::Get().FormatTimestamp(GetTimestampRelativeToAnalysisStart(CastEntry(InData).Timestamp)); }, nullptr /* GetIconName */, !VisibleColumns.GetIsVisible(TimestampColumnID) /* bDefaultHidden */, 0.2f /* FillWidth */ } }, { PlayOrderColumnID, { LOCTEXT("AudioEventLog_PlayOrderColumnDisplayName", "Play Order"), [](const IDashboardDataViewEntry& InData) { const uint32 PlayOrder = AudioEventLogPrivate::CastEntry(InData).PlayOrder; if (PlayOrder == INDEX_NONE) { return FText::GetEmpty(); } return FText::AsNumber(AudioEventLogPrivate::CastEntry(InData).PlayOrder); }, nullptr /* GetIconName */, !VisibleColumns.GetIsVisible(PlayOrderColumnID) /* bDefaultHidden */, 0.15f /* FillWidth */ } }, { EventColumnID, { LOCTEXT("AudioEventLog_EventColumnDisplayName", "Event"), [this](const IDashboardDataViewEntry& InData) { return GetLocalizedEventTypeName(CastEntry(InData).EventName, ExternalDisplayNames); }, nullptr /* GetIconName */, !VisibleColumns.GetIsVisible(EventColumnID) /* bDefaultHidden */, 0.2f /* FillWidth */ } }, { AssetNameColumnID, { LOCTEXT("AudioEventLog_AssetColumnDisplayName", "Asset"), [](const IDashboardDataViewEntry& InData) { return CastEntry(InData).GetDisplayName(); }, [](const IDashboardDataViewEntry& InData) -> FName { const FAudioEventLogDashboardEntry& Entry = CastEntry(InData); switch (Entry.Category) { case EAudioEventLogSoundCategory::MetaSound: return FName("AudioInsights.Icon.SoundDashboard.MetaSound"); case EAudioEventLogSoundCategory::SoundCue: return FName("AudioInsights.Icon.SoundDashboard.SoundCue"); case EAudioEventLogSoundCategory::ProceduralSource: return FName("AudioInsights.Icon.SoundDashboard.ProceduralSource"); case EAudioEventLogSoundCategory::SoundWave: return FName("AudioInsights.Icon.SoundDashboard.SoundWave"); case EAudioEventLogSoundCategory::SoundCueTemplate: return FName("AudioInsights.Icon.SoundDashboard.SoundCue"); case EAudioEventLogSoundCategory::None: default: break; } return NAME_None; }, !VisibleColumns.GetIsVisible(AssetNameColumnID) /* bDefaultHidden */, 0.3f /* FillWidth */ } }, { ActorColumnID, { LOCTEXT("AudioEventLog_ActorColumnDisplayName", "Actor"), [](const IDashboardDataViewEntry& InData) { return FText::FromString(CastEntry(InData).ActorLabel); }, [](const IDashboardDataViewEntry& InData) -> FName { return CastEntry(InData).ActorIconName; }, !VisibleColumns.GetIsVisible(ActorColumnID) /* bDefaultHidden */, 0.3f /* FillWidth */ } }, { AudioComponentColumnID, { LOCTEXT("AudioEventLog_AudioComponentColumnDisplayName", "Audio Component"), [](const IDashboardDataViewEntry& InData) { return FText::FromString(CastEntry(InData).AudioComponentName); }, nullptr /* GetIconName */, !VisibleColumns.GetIsVisible(AudioComponentColumnID) /* bDefaultHidden */, 0.25f /* FillWidth */ } }, { CategoryColumnID, { LOCTEXT("AudioEventLog_CategoryColumnDisplayName", "Category"), [](const IDashboardDataViewEntry& InData) { return FText::FromString(CastEntry(InData).CategoryName); }, nullptr /* GetIconName */, !VisibleColumns.GetIsVisible(CategoryColumnID) /* bDefaultHidden */, 0.3f /* FillWidth */ } } }; };
631 Объявляет — static const TMap<FName, FTraceTableDashboardViewFactory::FColumnData> ColumnData = CreateColumnData();
632 Возвращает ColumnData
```

<a id="sym-100220"></a>

## UE::Audio::Insights::FAudioEventLogDashboardViewFactory::GetColumns::__anona1d5b3f30602

Plugins/AudioInsights/Source/AudioInsights/Private/Views/AudioEventLogDashboardViewFactory.cpp, строка 460 · function

```
UE::Audio::Insights::FAudioEventLogDashboardViewFactory::GetColumns::__anona1d5b3f30602()
```

Лямбда AST · строки 460–629

```
459 Захват лямбды — [this]
461 Объявляет — FAudioEventLogVisibleColumns VisibleColumns;
462 Если (VisibleColumnsSettingsMenu.IsValid())
464   Вызывает VisibleColumnsSettingsMenu->WriteToSettings(VisibleColumns)
467 Возвращает TMap<FName, FTraceTableDashboardViewFactory::FColumnData> { { CacheStatusColumnID, { CacheStatusColumnDisplayName, [](const IDashboardDataViewEntry& InData) { return FText::GetEmpty(); }, /* GetDisplayValue */ [](const IDashboardDataViewEntry& InData) -> FName { return FName("AudioInsights.Icon.EventLog.MarkedForDelete"); }, !VisibleColumns.GetIsVisible(CacheStatusColumnID) /* bDefaultHidden */, 0.1f /* FillWidth */, HAlign_Center /* Alignment */, [this](const IDashboardDataViewEntry& InData) -> FLinearColor /* GetIconColor */ { const FAudioEventLogDashboardEntry& Entry = CastEntry(InData); switch (Entry.CachedState) { case EAudioEventCacheState::NextToBeDeleted: return Entry.bCacheStatusIsDirty ? FLinearColor::Transparent : FLinearColor::White; default: break; } return FLinearColor::Transparent; }, [](const IDashboardDataViewEntry& InData) -> FText /* GetIconTooltip */ { const FAudioEventLogDashboardEntry& Entry = CastEntry(InData); switch (Entry.CachedState) { case EAudioEventCacheState::NextToBeDeleted: return LOCTEXT("AudioEventLog_NextToBeDeleted", "This event has been marked for deletion the next time the cache is full."); default: break; } return FText::GetEmpty(); }, FName("AudioInsights.Icon.EventLog.MarkedForDelete"), /* GetHeaderRowIconName */ CacheStatusColumnDisplayName, /* HeaderRowTooltip */ false /* bShowDisplayName */ } }, { MessageIDColumnID, { LOCTEXT("AudioEventLog_MessageIDColumnDisplayName", "ID"), [](const IDashboardDataViewEntry& InData) { return FText::AsNumber(CastEntry(InData).MessageID); }, nullptr /* GetIconName */, !VisibleColumns.GetIsVisible(MessageIDColumnID) /* bDefaultHidden */, 0.1f /* FillWidth */ } }, { TimestampColumnID, { LOCTEXT("AudioEventLog_TimestampColumnDisplayName", "Timestamp"), [this](const IDashboardDataViewEntry& InData) { return FSlateStyle::Get().FormatTimestamp(GetTimestampRelativeToAnalysisStart(CastEntry(InData).Timestamp)); }, nullptr /* GetIconName */, !VisibleColumns.GetIsVisible(TimestampColumnID) /* bDefaultHidden */, 0.2f /* FillWidth */ } }, { PlayOrderColumnID, { LOCTEXT("AudioEventLog_PlayOrderColumnDisplayName", "Play Order"), [](const IDashboardDataViewEntry& InData) { const uint32 PlayOrder = AudioEventLogPrivate::CastEntry(InData).PlayOrder; if (PlayOrder == INDEX_NONE) { return FText::GetEmpty(); } return FText::AsNumber(AudioEventLogPrivate::CastEntry(InData).PlayOrder); }, nullptr /* GetIconName */, !VisibleColumns.GetIsVisible(PlayOrderColumnID) /* bDefaultHidden */, 0.15f /* FillWidth */ } }, { EventColumnID, { LOCTEXT("AudioEventLog_EventColumnDisplayName", "Event"), [this](const IDashboardDataViewEntry& InData) { return GetLocalizedEventTypeName(CastEntry(InData).EventName, ExternalDisplayNames); }, nullptr /* GetIconName */, !VisibleColumns.GetIsVisible(EventColumnID) /* bDefaultHidden */, 0.2f /* FillWidth */ } }, { AssetNameColumnID, { LOCTEXT("AudioEventLog_AssetColumnDisplayName", "Asset"), [](const IDashboardDataViewEntry& InData) { return CastEntry(InData).GetDisplayName(); }, [](const IDashboardDataViewEntry& InData) -> FName { const FAudioEventLogDashboardEntry& Entry = CastEntry(InData); switch (Entry.Category) { case EAudioEventLogSoundCategory::MetaSound: return FName("AudioInsights.Icon.SoundDashboard.MetaSound"); case EAudioEventLogSoundCategory::SoundCue: return FName("AudioInsights.Icon.SoundDashboard.SoundCue"); case EAudioEventLogSoundCategory::ProceduralSource: return FName("AudioInsights.Icon.SoundDashboard.ProceduralSource"); case EAudioEventLogSoundCategory::SoundWave: return FName("AudioInsights.Icon.SoundDashboard.SoundWave"); case EAudioEventLogSoundCategory::SoundCueTemplate: return FName("AudioInsights.Icon.SoundDashboard.SoundCue"); case EAudioEventLogSoundCategory::None: default: break; } return NAME_None; }, !VisibleColumns.GetIsVisible(AssetNameColumnID) /* bDefaultHidden */, 0.3f /* FillWidth */ } }, { ActorColumnID, { LOCTEXT("AudioEventLog_ActorColumnDisplayName", "Actor"), [](const IDashboardDataViewEntry& InData) { return FText::FromString(CastEntry(InData).ActorLabel); }, [](const IDashboardDataViewEntry& InData) -> FName { return CastEntry(InData).ActorIconName; }, !VisibleColumns.GetIsVisible(ActorColumnID) /* bDefaultHidden */, 0.3f /* FillWidth */ } }, { AudioComponentColumnID, { LOCTEXT("AudioEventLog_AudioComponentColumnDisplayName", "Audio Component"), [](const IDashboardDataViewEntry& InData) { return FText::FromString(CastEntry(InData).AudioComponentName); }, nullptr /* GetIconName */, !VisibleColumns.GetIsVisible(AudioComponentColumnID) /* bDefaultHidden */, 0.25f /* FillWidth */ } }, { CategoryColumnID, { LOCTEXT("AudioEventLog_CategoryColumnDisplayName", "Category"), [](const IDashboardDataViewEntry& InData) { return FText::FromString(CastEntry(InData).CategoryName); }, nullptr /* GetIconName */, !VisibleColumns.GetIsVisible(CategoryColumnID) /* bDefaultHidden */, 0.3f /* FillWidth */ } } }
```

<a id="sym-100221"></a>

## UE::Audio::Insights::FAudioEventLogDashboardViewFactory::GetColumns::__anona1d5b3f30602::__anona1d5b3f30702

Plugins/AudioInsights/Source/AudioInsights/Private/Views/AudioEventLogDashboardViewFactory.cpp, строка 473 · function

```
UE::Audio::Insights::FAudioEventLogDashboardViewFactory::GetColumns::__anona1d5b3f30602::__anona1d5b3f30702(const IDashboardDataViewEntry& InData)
```

Лямбда AST · строки 473–473

```
473 Захват лямбды — []
473 Возвращает FText::GetEmpty()
```

<a id="sym-100222"></a>

## UE::Audio::Insights::FAudioEventLogDashboardViewFactory::GetColumns::__anona1d5b3f30602::__anona1d5b3f30802

Plugins/AudioInsights/Source/AudioInsights/Private/Views/AudioEventLogDashboardViewFactory.cpp, строка 475 · function

```
FName UE::Audio::Insights::FAudioEventLogDashboardViewFactory::GetColumns::__anona1d5b3f30602::__anona1d5b3f30802(const IDashboardDataViewEntry& InData)
```

Лямбда AST · строки 475–477

```
474 Захват лямбды — []
476 Возвращает FName("AudioInsights.Icon.EventLog.MarkedForDelete")
```

<a id="sym-100223"></a>

## UE::Audio::Insights::FAudioEventLogDashboardViewFactory::GetColumns::__anona1d5b3f30602::__anona1d5b3f30902

Plugins/AudioInsights/Source/AudioInsights/Private/Views/AudioEventLogDashboardViewFactory.cpp, строка 482 · function

```
FLinearColor UE::Audio::Insights::FAudioEventLogDashboardViewFactory::GetColumns::__anona1d5b3f30602::__anona1d5b3f30902(const IDashboardDataViewEntry& InData)
```

Лямбда AST · строки 482–494

```
481 Захват лямбды — [this]
483 Объявляет — const FAudioEventLogDashboardEntry& Entry = CastEntry(InData);
485 Выбор ветви — switch (Entry.CachedState)
487   Ветка EAudioEventCacheState::NextToBeDeleted
488     Возвращает Entry.bCacheStatusIsDirty ? FLinearColor::Transparent : FLinearColor::White
489   Ветка default
490     Выходит из ближайшего цикла или switch — break;
493 Возвращает FLinearColor::Transparent
```

<a id="sym-100224"></a>

## UE::Audio::Insights::FAudioEventLogDashboardViewFactory::GetColumns::__anona1d5b3f30602::__anona1d5b3f30a02

Plugins/AudioInsights/Source/AudioInsights/Private/Views/AudioEventLogDashboardViewFactory.cpp, строка 496 · function

```
FText UE::Audio::Insights::FAudioEventLogDashboardViewFactory::GetColumns::__anona1d5b3f30602::__anona1d5b3f30a02(const IDashboardDataViewEntry& InData)
```

Лямбда AST · строки 496–508

```
495 Захват лямбды — []
497 Объявляет — const FAudioEventLogDashboardEntry& Entry = CastEntry(InData);
499 Выбор ветви — switch (Entry.CachedState)
501   Ветка EAudioEventCacheState::NextToBeDeleted
502     Возвращает LOCTEXT("AudioEventLog_NextToBeDeleted", "This event has been marked for deletion the next time the cache is full.")
503   Ветка default
504     Выходит из ближайшего цикла или switch — break;
507 Возвращает FText::GetEmpty()
```

<a id="sym-100225"></a>

## UE::Audio::Insights::FAudioEventLogDashboardViewFactory::GetColumns::__anona1d5b3f30602::__anona1d5b3f30b02

Plugins/AudioInsights/Source/AudioInsights/Private/Views/AudioEventLogDashboardViewFactory.cpp, строка 518 · function

```
UE::Audio::Insights::FAudioEventLogDashboardViewFactory::GetColumns::__anona1d5b3f30602::__anona1d5b3f30b02(const IDashboardDataViewEntry& InData)
```

Лямбда AST · строки 518–518

```
518 Захват лямбды — []
518 Возвращает FText::AsNumber(CastEntry(InData).MessageID)
```

<a id="sym-100226"></a>

## UE::Audio::Insights::FAudioEventLogDashboardViewFactory::GetColumns::__anona1d5b3f30602::__anona1d5b3f30c02

Plugins/AudioInsights/Source/AudioInsights/Private/Views/AudioEventLogDashboardViewFactory.cpp, строка 528 · function

```
UE::Audio::Insights::FAudioEventLogDashboardViewFactory::GetColumns::__anona1d5b3f30602::__anona1d5b3f30c02(const IDashboardDataViewEntry& InData)
```

Лямбда AST · строки 528–528

```
528 Захват лямбды — [this]
528 Возвращает FSlateStyle::Get().FormatTimestamp(GetTimestampRelativeToAnalysisStart(CastEntry(InData).Timestamp))
```

<a id="sym-100227"></a>

## UE::Audio::Insights::FAudioEventLogDashboardViewFactory::GetColumns::__anona1d5b3f30602::__anona1d5b3f30d02

Plugins/AudioInsights/Source/AudioInsights/Private/Views/AudioEventLogDashboardViewFactory.cpp, строка 539 · function

```
UE::Audio::Insights::FAudioEventLogDashboardViewFactory::GetColumns::__anona1d5b3f30602::__anona1d5b3f30d02(const IDashboardDataViewEntry& InData)
```

Лямбда AST · строки 539–547

```
538 Захват лямбды — []
540 Объявляет — const uint32 PlayOrder = AudioEventLogPrivate::CastEntry(InData).PlayOrder;
541 Если (PlayOrder == INDEX_NONE)
543   Возвращает FText::GetEmpty()
546 Возвращает FText::AsNumber(AudioEventLogPrivate::CastEntry(InData).PlayOrder)
```

<a id="sym-100228"></a>

## UE::Audio::Insights::FAudioEventLogDashboardViewFactory::GetColumns::__anona1d5b3f30602::__anona1d5b3f30e02

Plugins/AudioInsights/Source/AudioInsights/Private/Views/AudioEventLogDashboardViewFactory.cpp, строка 557 · function

```
UE::Audio::Insights::FAudioEventLogDashboardViewFactory::GetColumns::__anona1d5b3f30602::__anona1d5b3f30e02(const IDashboardDataViewEntry& InData)
```

Лямбда AST · строки 557–557

```
557 Захват лямбды — [this]
557 Возвращает GetLocalizedEventTypeName(CastEntry(InData).EventName, ExternalDisplayNames)
```

<a id="sym-100229"></a>

## UE::Audio::Insights::FAudioEventLogDashboardViewFactory::GetColumns::__anona1d5b3f30602::__anona1d5b3f30f02

Plugins/AudioInsights/Source/AudioInsights/Private/Views/AudioEventLogDashboardViewFactory.cpp, строка 567 · function

```
UE::Audio::Insights::FAudioEventLogDashboardViewFactory::GetColumns::__anona1d5b3f30602::__anona1d5b3f30f02(const IDashboardDataViewEntry& InData)
```

Лямбда AST · строки 567–567

```
567 Захват лямбды — []
567 Возвращает CastEntry(InData).GetDisplayName()
```

<a id="sym-100230"></a>

## UE::Audio::Insights::FAudioEventLogDashboardViewFactory::GetColumns::__anona1d5b3f30602::__anona1d5b3f31002

Plugins/AudioInsights/Source/AudioInsights/Private/Views/AudioEventLogDashboardViewFactory.cpp, строка 569 · function

```
FName UE::Audio::Insights::FAudioEventLogDashboardViewFactory::GetColumns::__anona1d5b3f30602::__anona1d5b3f31002(const IDashboardDataViewEntry& InData)
```

Лямбда AST · строки 569–590

```
568 Захват лямбды — []
570 Объявляет — const FAudioEventLogDashboardEntry& Entry = CastEntry(InData);
572 Выбор ветви — switch (Entry.Category)
574   Ветка EAudioEventLogSoundCategory::MetaSound
575     Возвращает FName("AudioInsights.Icon.SoundDashboard.MetaSound")
576   Ветка EAudioEventLogSoundCategory::SoundCue
577     Возвращает FName("AudioInsights.Icon.SoundDashboard.SoundCue")
578   Ветка EAudioEventLogSoundCategory::ProceduralSource
579     Возвращает FName("AudioInsights.Icon.SoundDashboard.ProceduralSource")
580   Ветка EAudioEventLogSoundCategory::SoundWave
581     Возвращает FName("AudioInsights.Icon.SoundDashboard.SoundWave")
582   Ветка EAudioEventLogSoundCategory::SoundCueTemplate
583     Возвращает FName("AudioInsights.Icon.SoundDashboard.SoundCue")
584   Ветка EAudioEventLogSoundCategory::None
585   Ветка default
586     Выходит из ближайшего цикла или switch — break;
589 Возвращает NAME_None
```

<a id="sym-100231"></a>

## UE::Audio::Insights::FAudioEventLogDashboardViewFactory::GetColumns::__anona1d5b3f30602::__anona1d5b3f31102

Plugins/AudioInsights/Source/AudioInsights/Private/Views/AudioEventLogDashboardViewFactory.cpp, строка 599 · function

```
UE::Audio::Insights::FAudioEventLogDashboardViewFactory::GetColumns::__anona1d5b3f30602::__anona1d5b3f31102(const IDashboardDataViewEntry& InData)
```

Лямбда AST · строки 599–599

```
599 Захват лямбды — []
599 Возвращает FText::FromString(CastEntry(InData).ActorLabel)
```

<a id="sym-100232"></a>

## UE::Audio::Insights::FAudioEventLogDashboardViewFactory::GetColumns::__anona1d5b3f30602::__anona1d5b3f31202

Plugins/AudioInsights/Source/AudioInsights/Private/Views/AudioEventLogDashboardViewFactory.cpp, строка 601 · function

```
FName UE::Audio::Insights::FAudioEventLogDashboardViewFactory::GetColumns::__anona1d5b3f30602::__anona1d5b3f31202(const IDashboardDataViewEntry& InData)
```

Лямбда AST · строки 601–603

```
600 Захват лямбды — []
602 Возвращает CastEntry(InData).ActorIconName
```

<a id="sym-100233"></a>

## UE::Audio::Insights::FAudioEventLogDashboardViewFactory::GetColumns::__anona1d5b3f30602::__anona1d5b3f31302

Plugins/AudioInsights/Source/AudioInsights/Private/Views/AudioEventLogDashboardViewFactory.cpp, строка 612 · function

```
UE::Audio::Insights::FAudioEventLogDashboardViewFactory::GetColumns::__anona1d5b3f30602::__anona1d5b3f31302(const IDashboardDataViewEntry& InData)
```

Лямбда AST · строки 612–612

```
612 Захват лямбды — []
612 Возвращает FText::FromString(CastEntry(InData).AudioComponentName)
```

<a id="sym-100234"></a>

## UE::Audio::Insights::FAudioEventLogDashboardViewFactory::GetColumns::__anona1d5b3f30602::__anona1d5b3f31402

Plugins/AudioInsights/Source/AudioInsights/Private/Views/AudioEventLogDashboardViewFactory.cpp, строка 622 · function

```
UE::Audio::Insights::FAudioEventLogDashboardViewFactory::GetColumns::__anona1d5b3f30602::__anona1d5b3f31402(const IDashboardDataViewEntry& InData)
```

Лямбда AST · строки 622–622

```
622 Захват лямбды — []
622 Возвращает FText::FromString(CastEntry(InData).CategoryName)
```

<a id="sym-100235"></a>

## UE::Audio::Insights::FAudioEventLogDashboardViewFactory::GenerateWidgetForColumn

Plugins/AudioInsights/Source/AudioInsights/Private/Views/AudioEventLogDashboardViewFactory.cpp, строка 635 · function

```
TSharedRef<SWidget> UE::Audio::Insights::FAudioEventLogDashboardViewFactory::GenerateWidgetForColumn(TSharedRef<IDashboardDataViewEntry> InRowData,const FName & Column)
```

AST · строки 635–645

```
640 Возвращает SNew(SBox) .Padding(FMargin(0.0f, 0.0f, 4.0f, 0.0f)) [ FTraceObjectTableDashboardViewFactory::GenerateWidgetForColumn(InRowData, Column) ]
```

<a id="sym-100236"></a>

## UE::Audio::Insights::FAudioEventLogDashboardViewFactory::SortTable

Plugins/AudioInsights/Source/AudioInsights/Private/Views/AudioEventLogDashboardViewFactory.cpp, строка 647 · function

```
void UE::Audio::Insights::FAudioEventLogDashboardViewFactory::SortTable()
```

AST · строки 647–669

```
649 Объявляет — using namespace AudioEventLogPrivate;
651 Объявляет — auto SortByMessageID = [](const FAudioEventLogDashboardEntry& First, const FAudioEventLogDashboardEntry& Second) { return First.MessageID < Second.MessageID; };
656 Объявляет — auto SortByTimestamp = [&SortByMessageID](const FAudioEventLogDashboardEntry& First, const FAudioEventLogDashboardEntry& Second) { const double ComparisonDiff = First.Timestamp - Second.Timestamp; if (FMath::IsNearlyZero(ComparisonDiff, UE_KINDA_SMALL_NUMBER)) { return SortByMessageID(First, Second); } return ComparisonDiff < 0.0; };
668 Вызывает SortByPredicate(SortByTimestamp)
```

<a id="sym-100237"></a>

## UE::Audio::Insights::FAudioEventLogDashboardViewFactory::SortTable::__anona1d5b3f31502

Plugins/AudioInsights/Source/AudioInsights/Private/Views/AudioEventLogDashboardViewFactory.cpp, строка 652 · function

```
UE::Audio::Insights::FAudioEventLogDashboardViewFactory::SortTable::__anona1d5b3f31502(const FAudioEventLogDashboardEntry& First, const FAudioEventLogDashboardEntry& Second)
```

Лямбда AST · строки 652–654

```
651 Захват лямбды — []
653 Возвращает First.MessageID < Second.MessageID
```

<a id="sym-100238"></a>

## UE::Audio::Insights::FAudioEventLogDashboardViewFactory::SortTable::__anona1d5b3f31602

Plugins/AudioInsights/Source/AudioInsights/Private/Views/AudioEventLogDashboardViewFactory.cpp, строка 657 · function

```
UE::Audio::Insights::FAudioEventLogDashboardViewFactory::SortTable::__anona1d5b3f31602(const FAudioEventLogDashboardEntry& First, const FAudioEventLogDashboardEntry& Second)
```

Лямбда AST · строки 657–666

```
656 Захват лямбды — [&SortByMessageID]
658 Объявляет — const double ComparisonDiff = First.Timestamp - Second.Timestamp;
660 Если (FMath::IsNearlyZero(ComparisonDiff, UE_KINDA_SMALL_NUMBER))
662   Возвращает SortByMessageID(First, Second)
665 Возвращает ComparisonDiff < 0.0
```

<a id="sym-100239"></a>

## UE::Audio::Insights::FAudioEventLogDashboardViewFactory::IsColumnSortable

Plugins/AudioInsights/Source/AudioInsights/Private/Views/AudioEventLogDashboardViewFactory.cpp, строка 671 · function

```
bool UE::Audio::Insights::FAudioEventLogDashboardViewFactory::IsColumnSortable(const FName & ColumnId) const
```

AST · строки 671–676

```
673 Объявляет — using namespace AudioEventLogPrivate;
675 Возвращает ColumnId == TimestampColumnID
```

<a id="sym-100240"></a>

## UE::Audio::Insights::FAudioEventLogDashboardViewFactory::OnHiddenColumnsListChanged

Plugins/AudioInsights/Source/AudioInsights/Private/Views/AudioEventLogDashboardViewFactory.cpp, строка 678 · function

```
void UE::Audio::Insights::FAudioEventLogDashboardViewFactory::OnHiddenColumnsListChanged()
```

AST · строки 678–684

```
680 Если (VisibleColumnsSettingsMenu.IsValid())
682   Вызывает VisibleColumnsSettingsMenu->OnHiddenColumnsListChanged()
```

<a id="sym-100241"></a>

## UE::Audio::Insights::FAudioEventLogDashboardViewFactory::CreateFilterBarButtonWidget

Plugins/AudioInsights/Source/AudioInsights/Private/Views/AudioEventLogDashboardViewFactory.cpp, строка 686 · function

```
TSharedPtr<SWidget> UE::Audio::Insights::FAudioEventLogDashboardViewFactory::CreateFilterBarButtonWidget()
```

AST · строки 686–695

```
688 Если (!FilterBarButton.IsValid())
690   Вызывает CreateFilterBarWidget()
691   Записывает в FilterBarButton значение SBasicFilterBar<FEventLogFilterID>::MakeAddFilterButton(StaticCastSharedPtr<SAudioFilterBar<FEventLogFilterID>>(FilterBar).ToSharedRef()).ToSharedPtr()
694 Возвращает FilterBarButton
```

<a id="sym-100242"></a>

## UE::Audio::Insights::FAudioEventLogDashboardViewFactory::CreateFilterBarWidget

Plugins/AudioInsights/Source/AudioInsights/Private/Views/AudioEventLogDashboardViewFactory.cpp, строка 697 · function

```
TSharedRef<SWidget> UE::Audio::Insights::FAudioEventLogDashboardViewFactory::CreateFilterBarWidget()
```

AST · строки 697–734

```
699 Объявляет — using namespace AudioEventLogPrivate;
701 Если (!FilterBar.IsValid())
703   Объявляет — TArray<TSharedRef<FFilterBase<FEventLogFilterID>>> Filters;
705   Перебор — for (const auto& [Category, EventTypes] : InitEventTypeFilters)
707     Объявляет — const TSharedPtr<FFilterCategory>& FilterCategory = FindOrAddFilterCategory(Category);
708     Перебор — for (const FString& EventType : EventTypes)
710       Вызывает Filters.Add(CreateNewEventFilterType(FilterCategory, EventType))
714   Перебор — for (const auto& [Category, EventTypes] : ExternalEventTypeFilters)
716     Объявляет — const TSharedPtr<FFilterCategory>& FilterCategory = FindOrAddFilterCategory(Category);
717     Перебор — for (const FString& EventType : EventTypes)
719       Вызывает Filters.Add(CreateNewEventFilterType(FilterCategory, EventType))
723   Вызывает SAssignNew(FilterBar, SAudioFilterBar<FEventLogFilterID>) .CustomFilters(Filters) .UseSectionsForCategories(false) .Visibility(EVisibility::Collapsed) // Filter bar buttons intentionally hidden in UI .OnFilterChanged_Lambda([this]() { UpdateFilterReason = EProcessReason::FilterUpdated; })
733 Возвращает FilterBar.ToSharedRef()
```

<a id="sym-100243"></a>

## UE::Audio::Insights::FAudioEventLogDashboardViewFactory::CreateFilterBarWidget::__anona1d5b3f31702

Plugins/AudioInsights/Source/AudioInsights/Private/Views/AudioEventLogDashboardViewFactory.cpp, строка 728 · function

```
UE::Audio::Insights::FAudioEventLogDashboardViewFactory::CreateFilterBarWidget::__anona1d5b3f31702()
```

Лямбда AST · строки 728–730

```
727 Захват лямбды — [this]
729 Записывает в UpdateFilterReason значение EProcessReason::FilterUpdated
```

<a id="sym-100244"></a>

## UE::Audio::Insights::FAudioEventLogDashboardViewFactory::CreateSettingsButtonWidget

Plugins/AudioInsights/Source/AudioInsights/Private/Views/AudioEventLogDashboardViewFactory.cpp, строка 736 · function

```
TSharedRef<SWidget> UE::Audio::Insights::FAudioEventLogDashboardViewFactory::CreateSettingsButtonWidget()
```

AST · строки 736–800

```
738 Если (!SettingsAreaWidget.IsValid())
740   Объявляет — constexpr FLinearColor StatTitleColor(1.0f, 1.0f, 1.0f, 0.5f);
741   Операция — SAssignNew(SettingsAreaWidget, SHorizontalBox) // Clear log Button + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .AutoWidth() .Padding(15.0f, 0.0f, 6.0f, 0.0f) [ SNew(SButton) .ButtonStyle(&FAppStyle::Get().GetWidgetStyle<FButtonStyle>("SimpleButton")) .ToolTipText(AudioEventLogPrivate::ClearLogTooltipText) .IsEnabled_Lambda([]() { return AudioEventLogPrivate::CanClearLog(); }) .OnClicked_Lambda([this]() { ClearActiveAudioDeviceEntries(); return FReply::Handled(); }) [ SNew(SBox) [ SNew(SHorizontalBox) // Clear log icon + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ SNew(SImage) .Image(FSlateStyle::Get().GetBrush("AudioInsights.Icon.ClearLog")) ] // Clear log text + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() .Padding(6.0f, 1.0f, 0.0f, 0.0f) [ SNew(STextBlock) .Justification(ETextJustify::Center) .Text(AudioEventLogPrivate::ClearLogText) ] ] ] ] // Settings button + SHorizontalBox::Slot() .AutoWidth() .Padding(2.0f, 0.0f, 0.0f, 0.0f) .HAlign(HAlign_Right) [ FTraceObjectTableDashboardViewFactory::CreateSettingsButtonWidget() ]
799 Возвращает SettingsAreaWidget.ToSharedRef()
```

<a id="sym-100245"></a>

## UE::Audio::Insights::FAudioEventLogDashboardViewFactory::CreateSettingsButtonWidget::__anona1d5b3f31802

Plugins/AudioInsights/Source/AudioInsights/Private/Views/AudioEventLogDashboardViewFactory.cpp, строка 754 · function

```
UE::Audio::Insights::FAudioEventLogDashboardViewFactory::CreateSettingsButtonWidget::__anona1d5b3f31802()
```

Лямбда AST · строки 754–756

```
753 Захват лямбды — []
755 Возвращает AudioEventLogPrivate::CanClearLog()
```

<a id="sym-100246"></a>

## UE::Audio::Insights::FAudioEventLogDashboardViewFactory::CreateSettingsButtonWidget::__anona1d5b3f31902

Plugins/AudioInsights/Source/AudioInsights/Private/Views/AudioEventLogDashboardViewFactory.cpp, строка 758 · function

```
UE::Audio::Insights::FAudioEventLogDashboardViewFactory::CreateSettingsButtonWidget::__anona1d5b3f31902()
```

Лямбда AST · строки 758–762

```
757 Захват лямбды — [this]
759 Вызывает ClearActiveAudioDeviceEntries()
761 Возвращает FReply::Handled()
```

<a id="sym-100247"></a>

## UE::Audio::Insights::FAudioEventLogDashboardViewFactory::OnGetSettingsMenuContent

Plugins/AudioInsights/Source/AudioInsights/Private/Views/AudioEventLogDashboardViewFactory.cpp, строка 802 · function

```
TSharedRef<SWidget> UE::Audio::Insights::FAudioEventLogDashboardViewFactory::OnGetSettingsMenuContent()
```

AST · строки 802–820

```
804 Объявляет — FMenuBuilder MenuBuilder(false /*bShouldCloseWindowAfterMenuSelection*/, CommandList);
806 Вызывает MenuBuilder.BeginSection("AudioEventLogSettingActions", LOCTEXT("AudioEventLog_Settings_HeaderText", "Settings"))
809 Вызывает MenuBuilder.AddSubMenu ( LOCTEXT("AudioEventLog_Settings_VisibleColumns", "Visible Columns"), LOCTEXT("AudioEventLog_Settings_VisibleColumnsTooltip", "Show/hide columns"), FNewMenuDelegate::CreateRaw(this, &FAudioEventLogDashboardViewFactory::BuildVisibleColumnsMenuContent) )
817 Вызывает MenuBuilder.EndSection()
819 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-100248"></a>

## UE::Audio::Insights::FAudioEventLogDashboardViewFactory::OnGetSettingsMenuToolTip

Plugins/AudioInsights/Source/AudioInsights/Private/Views/AudioEventLogDashboardViewFactory.cpp, строка 822 · function

```
FText UE::Audio::Insights::FAudioEventLogDashboardViewFactory::OnGetSettingsMenuToolTip()
```

Возвращает результат LOCTEXT с аргументами "AudioEventLog_Settings_TooltipText", "Event log settings". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 822–825

```
824 Возвращает LOCTEXT("AudioEventLog_Settings_TooltipText", "Event log settings")
```

<a id="sym-100249"></a>

## UE::Audio::Insights::FAudioEventLogDashboardViewFactory::OnConstructContextMenu

Plugins/AudioInsights/Source/AudioInsights/Private/Views/AudioEventLogDashboardViewFactory.cpp, строка 827 · function

```
TSharedPtr<SWidget> UE::Audio::Insights::FAudioEventLogDashboardViewFactory::OnConstructContextMenu()
```

AST · строки 827–872

```
829 Если (DataViewEntries.IsEmpty())
831   Возвращает nullptr
834 Объявляет — constexpr bool bShouldCloseWindowAfterMenuSelection = true;
835 Объявляет — FMenuBuilder MenuBuilder(bShouldCloseWindowAfterMenuSelection, CommandList);
837 Ветка препроцессора — #if WITH_EDITOR
838   Объявляет — const bool bHasSelectedAsset = FilteredEntriesListView.IsValid() && (FilteredEntriesListView->GetSelectedItems().Num() > 0) && !GetSelectedEditableAssets().IsEmpty();
842   Если (bHasSelectedAsset)
844     Объявляет — const FAudioEventLogEditorCommands& Commands = FAudioEventLogEditorCommands::Get();
846     Вызывает MenuBuilder.BeginSection("EventLogDashboardActions", LOCTEXT("EventLogDashboard_Actions_HeaderText", "Editor Options"))
848     Вызывает MenuBuilder.AddMenuEntry(Commands.GetBrowseCommand(), NAME_None, TAttribute<FText>(), TAttribute<FText>(), FSlateStyle::Get().CreateIcon("AudioInsights.Icon.SoundDashboard.Browse"))
849     Вызывает MenuBuilder.AddMenuEntry(Commands.GetEditCommand(), NAME_None, TAttribute<FText>(), TAttribute<FText>(), FSlateStyle::Get().CreateIcon("AudioInsights.Icon.SoundDashboard.Edit"))
852     Вызывает MenuBuilder.EndSection()
854     Вызывает MenuBuilder.AddSeparator()
858 Вызывает MenuBuilder.AddMenuEntry( AudioEventLogPrivate::ClearLogText, AudioEventLogPrivate::ClearLogTooltipText, FSlateStyle::Get().CreateIcon("AudioInsights.Icon.ClearLog"), FUIAction( FExecuteAction::CreateSP(this, &FAudioEventLogDashboardViewFactory::ClearActiveAudioDeviceEntries), FCanExecuteAction::CreateLambda([]() { return AudioEventLogPrivate::CanClearLog(); }) ) )
871 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-100250"></a>

## UE::Audio::Insights::FAudioEventLogDashboardViewFactory::OnConstructContextMenu::__anona1d5b3f31a02

Plugins/AudioInsights/Source/AudioInsights/Private/Views/AudioEventLogDashboardViewFactory.cpp, строка 865 · function

```
UE::Audio::Insights::FAudioEventLogDashboardViewFactory::OnConstructContextMenu::__anona1d5b3f31a02()
```

Лямбда AST · строки 865–867

```
864 Захват лямбды — []
866 Возвращает AudioEventLogPrivate::CanClearLog()
```

<a id="sym-100251"></a>

## UE::Audio::Insights::FAudioEventLogDashboardViewFactory::ClearActiveAudioDeviceEntries

Plugins/AudioInsights/Source/AudioInsights/Private/Views/AudioEventLogDashboardViewFactory.cpp, строка 874 · function

```
void UE::Audio::Insights::FAudioEventLogDashboardViewFactory::ClearActiveAudioDeviceEntries()
```

AST · строки 874–886

```
876 Если (AudioEventLogTraceProvider.IsValid())
878   Вызывает AudioEventLogTraceProvider->ClearActiveAudioDeviceEntries()
879   Вызывает DataViewEntries.Reset()
881   Если (FilteredEntriesListView.IsValid())
883     Вызывает RefreshFilteredEntriesListView()
```

<a id="sym-100252"></a>

## UE::Audio::Insights::FAudioEventLogDashboardViewFactory::OnUpdateAutoScroll

Plugins/AudioInsights/Source/AudioInsights/Private/Views/AudioEventLogDashboardViewFactory.cpp, строка 888 · function

```
void UE::Audio::Insights::FAudioEventLogDashboardViewFactory::OnUpdateAutoScroll()
```

AST · строки 888–910

```
890 Если (!FilteredEntriesListView.IsValid())
892   Завершает вызов без значения
895 Объявляет — const TArrayView<const TSharedPtr<IDashboardDataViewEntry>> FilteredItems = FilteredEntriesListView->GetItems();
896 Объявляет — const int32 NumItems = FilteredItems.Num();
897 Если (NumItems == 0)
899   Завершает вызов без значения
902 Если (SortMode == EColumnSortMode::Ascending)
904   Записывает в bAutoScroll значение FilteredEntriesListView->IsItemVisible(FilteredItems[NumItems - 1])
906 Иначе
906   Если (SortMode == EColumnSortMode::Descending)
908     Записывает в bAutoScroll значение FilteredEntriesListView->IsItemVisible(FilteredItems[0])
```

<a id="sym-100253"></a>

## UE::Audio::Insights::FAudioEventLogDashboardViewFactory::GetTimestampRelativeToAnalysisStart

Plugins/AudioInsights/Source/AudioInsights/Private/Views/AudioEventLogDashboardViewFactory.cpp, строка 912 · function

```
double UE::Audio::Insights::FAudioEventLogDashboardViewFactory::GetTimestampRelativeToAnalysisStart(const double Timestamp) const
```

AST · строки 912–915

```
914 Возвращает Timestamp - BeginTimestamp
```

<a id="sym-100254"></a>

## UE::Audio::Insights::FAudioEventLogDashboardViewFactory::OnSelectionChanged

Plugins/AudioInsights/Source/AudioInsights/Private/Views/AudioEventLogDashboardViewFactory.cpp, строка 917 · function

```
void UE::Audio::Insights::FAudioEventLogDashboardViewFactory::OnSelectionChanged(TSharedPtr<IDashboardDataViewEntry> SelectedItem,ESelectInfo::Type SelectInfo)
```

AST · строки 917–962

```
919 Объявляет — using namespace AudioEventLogPrivate;
921 Если (SelectInfo != ESelectInfo::Type::Direct)
923   Вызывает FTraceObjectTableDashboardViewFactory::OnSelectionChanged(SelectedItem, SelectInfo)
926 Если (!FilteredEntriesListView.IsValid())
928   Завершает вызов без значения
931 Если (!SelectedItem.IsValid())
933   Вызывает ResetInspectTimestamp()
934   Завершает вызов без значения
937 Записывает в FocusedItem значение SelectedItem
939 Объявляет — const FAudioEventLogDashboardEntry& SelectedEventLogEntry = CastEntry(*SelectedItem);
940 Если (SelectedEventLogEntry.PlayOrder == INDEX_NONE)
942   Вызывает FilteredEntriesListView->ClearHighlightedItems()
944 Иначе
946   Перебор — for (const TSharedPtr<IDashboardDataViewEntry>& Entry : DataViewEntries)
948     Если (!Entry.IsValid())
950       Переходит к следующей итерации — continue;
953     Вызывает FilteredEntriesListView->SetItemHighlighted(Entry, CastEntry(*Entry).PlayOrder == SelectedEventLogEntry.PlayOrder)
957 Если (SelectInfo != ESelectInfo::Type::Direct)
959   Объявляет — FAudioInsightsModule& AudioInsightsModule = FAudioInsightsModule::GetChecked();
960   Вызывает AudioInsightsModule.GetTimingViewExtender().PauseTimeMarker(SelectedEventLogEntry.Timestamp, ESystemControllingTimeMarker::EventLog)
```

<a id="sym-100255"></a>

## UE::Audio::Insights::FAudioEventLogDashboardViewFactory::OnListViewScrolled

Plugins/AudioInsights/Source/AudioInsights/Private/Views/AudioEventLogDashboardViewFactory.cpp, строка 964 · function

```
void UE::Audio::Insights::FAudioEventLogDashboardViewFactory::OnListViewScrolled(double InScrollOffset)
```

AST · строки 964–975

```
966 Если (!FilteredEntriesListView.IsValid())
968   Завершает вызов без значения
971 Если (FilteredEntriesListView->IsUserScrolling())
973   Вызывает OnUpdateAutoScroll()
```

<a id="sym-100256"></a>

## UE::Audio::Insights::FAudioEventLogDashboardViewFactory::OnFinishedScrolling

Plugins/AudioInsights/Source/AudioInsights/Private/Views/AudioEventLogDashboardViewFactory.cpp, строка 977 · function

```
void UE::Audio::Insights::FAudioEventLogDashboardViewFactory::OnFinishedScrolling()
```

AST · строки 977–996

```
979 Если (FilteredEntriesListView.IsValid() && FilteredEntriesListView->GetNumItemsBeingObserved() > 0)
981   Объявляет — const TSharedPtr<IDashboardDataViewEntry> FocusedItemShared = FocusedItem.Pin();
984   Если (FocusedItemShared.IsValid())
986     Перебор — for (const TSharedPtr<IDashboardDataViewEntry>& Entry : FilteredEntriesListView->GetItems())
988       Если (FilteredEntriesListView->IsItemVisible(Entry))
990         Записывает в FocusedItem значение Entry
991         Выходит из ближайшего цикла или switch — break;
```

<a id="sym-100257"></a>

## UE::Audio::Insights::FAudioEventLogDashboardViewFactory::GetRowStyle

Plugins/AudioInsights/Source/AudioInsights/Private/Views/AudioEventLogDashboardViewFactory.cpp, строка 998 · function

```
const FTableRowStyle * UE::Audio::Insights::FAudioEventLogDashboardViewFactory::GetRowStyle() const
```

AST · строки 998–1001

```
1000 Возвращает &FSlateStyle::Get().GetWidgetStyle<FTableRowStyle>("TreeDashboard.TableViewRow")
```

<a id="sym-100258"></a>

## UE::Audio::Insights::FAudioEventLogDashboardViewFactory::OnAnalysisStarting

Plugins/AudioInsights/Source/AudioInsights/Private/Views/AudioEventLogDashboardViewFactory.cpp, строка 1003 · function

```
void UE::Audio::Insights::FAudioEventLogDashboardViewFactory::OnAnalysisStarting(const double Timestamp)
```

AST · строки 1003–1010

```
1005 Ветка препроцессора — #if WITH_EDITOR
1006   Записывает в BeginTimestamp значение Timestamp - GStartTime
1007   Ветка препроцессора — #else
1008     Записывает в BeginTimestamp значение 0.0
```

<a id="sym-100259"></a>

## UE::Audio::Insights::FAudioEventLogDashboardViewFactory::UpdateCustomEventLogFilters

Plugins/AudioInsights/Source/AudioInsights/Private/Views/AudioEventLogDashboardViewFactory.cpp, строка 1012 · function

```
void UE::Audio::Insights::FAudioEventLogDashboardViewFactory::UpdateCustomEventLogFilters(const IDashboardDataViewEntry & Entry)
```

AST · строки 1012–1025

```
1014 Объявляет — using namespace AudioEventLogPrivate;
1016 Объявляет — const FAudioEventLogDashboardEntry& EventLogEntry = CastEntry(Entry);
1018 Если (!EventFilterTypes.Contains(EventLogEntry.EventName))
1020   Вызывает CreateFilterBarWidget()
1022   Объявляет — const TSharedPtr<FFilterCategory>& CustomCategory = FindOrAddFilterCategory(CategoryCustom);
1023   Вызывает FilterBar->AddFilter(CreateNewEventFilterType(CustomCategory, EventLogEntry.EventName))
```

<a id="sym-100260"></a>

## UE::Audio::Insights::FAudioEventLogDashboardViewFactory::CreateNewEventFilterType

Plugins/AudioInsights/Source/AudioInsights/Private/Views/AudioEventLogDashboardViewFactory.cpp, строка 1027 · function

```
TSharedRef<FAudioEventLogFilter> UE::Audio::Insights::FAudioEventLogDashboardViewFactory::CreateNewEventFilterType(const TSharedPtr<FFilterCategory> & FilterCategory,const FString & EventType)
```

AST · строки 1027–1042

```
1029 Объявляет — using namespace AudioEventLogPrivate;
1031 Объявляет — static FEventLogFilterID FilterID = 0;
1033 Объявляет — TSharedPtr<FAudioEventLogFilter> Filter = MakeShared<FAudioEventLogFilter>(FilterID, EventType, GetLocalizedEventTypeName(EventType, ExternalDisplayNames), NAME_None, FText::GetEmpty(), FLinearColor::MakeRandomColor(), FilterCategory);
1040 Вызывает EventFilterTypes.Add(EventType, FilterID++)
1041 Возвращает Filter.ToSharedRef()
```

<a id="sym-100261"></a>

## UE::Audio::Insights::FAudioEventLogDashboardViewFactory::FindOrAddFilterCategory

Plugins/AudioInsights/Source/AudioInsights/Private/Views/AudioEventLogDashboardViewFactory.cpp, строка 1044 · function

```
const TSharedPtr<FFilterCategory> & UE::Audio::Insights::FAudioEventLogDashboardViewFactory::FindOrAddFilterCategory(const FString & CategoryName)
```

Границы Ctags · строки 1044–1049

```
1046 Объявляет — using namespace AudioEventLogPrivate;
1048 Возвращает FilterCategories.FindOrAdd(CategoryName, MakeShared<FFilterCategory>(GetLocalizedCategoryName(CategoryName, ExternalDisplayNames), FText::GetEmpty()))
```

<a id="sym-100262"></a>

## UE::Audio::Insights::FAudioEventLogDashboardViewFactory::PassesEventTypeFilter

Plugins/AudioInsights/Source/AudioInsights/Private/Views/AudioEventLogDashboardViewFactory.cpp, строка 1051 · function

```
bool UE::Audio::Insights::FAudioEventLogDashboardViewFactory::PassesEventTypeFilter(const FEventLogFilterID EventLogID) const
```

AST · строки 1051–1074

```
1053 Если (!FilterBar.IsValid())
1055   Возвращает true
1058 Объявляет — TSharedPtr<TFilterCollection<FEventLogFilterID>> ActiveFilters = FilterBar->GetAllActiveFilters();
1060 Если (!ActiveFilters.IsValid() || ActiveFilters->Num() == 0)
1062   Возвращает true
1065 Перебор — for (const TSharedPtr<IFilter<FEventLogFilterID>>& Filter : *ActiveFilters.Get())
1067   Если (Filter->PassesFilter(EventLogID))
1069     Возвращает true
1073 Возвращает false
```

<a id="sym-100263"></a>

## UE::Audio::Insights::FAudioEventLogDashboardViewFactory::BuildVisibleColumnsMenuContent

Plugins/AudioInsights/Source/AudioInsights/Private/Views/AudioEventLogDashboardViewFactory.cpp, строка 1076 · function

```
void UE::Audio::Insights::FAudioEventLogDashboardViewFactory::BuildVisibleColumnsMenuContent(FMenuBuilder & MenuBuilder)
```

AST · строки 1076–1082

```
1078 Если (VisibleColumnsSettingsMenu.IsValid())
1080   Вызывает VisibleColumnsSettingsMenu->BuildVisibleColumnsMenuContent(MenuBuilder)
```

<a id="sym-100264"></a>

## UE::Audio::Insights::FAudioEventLogDashboardViewFactory::RegisterExternalEventTypes

Plugins/AudioInsights/Source/AudioInsights/Private/Views/AudioEventLogDashboardViewFactory.cpp, строка 1084 · function

```
void UE::Audio::Insights::FAudioEventLogDashboardViewFactory::RegisterExternalEventTypes(const TMap<FString,TSet<FString>> & InCategoriesToEvents)
```

AST · строки 1084–1107

```
1086 Объявляет — using namespace AudioEventLogPrivate;
1088 Вызывает check(IsInGameThread())
1090 Перебор — for (const auto& [CategoryName, EventTypes] : InCategoriesToEvents)
1092   Вызывает ExternalEventTypeFilters.FindOrAdd(CategoryName).Append(EventTypes)
1094   Если (FilterBar.IsValid() && !EventTypes.IsEmpty())
1096     Объявляет — const TSharedPtr<FFilterCategory>& FilterCategory = FindOrAddFilterCategory(CategoryName);
1098     Перебор — for (const FString& EventType : EventTypes)
1100       Если (!EventFilterTypes.Contains(EventType))
1102         Вызывает FilterBar->AddFilter(CreateNewEventFilterType(FilterCategory, EventType))
```

<a id="sym-100265"></a>

## UE::Audio::Insights::FAudioEventLogDashboardViewFactory::RegisterExternalDisplayNames

Plugins/AudioInsights/Source/AudioInsights/Private/Views/AudioEventLogDashboardViewFactory.cpp, строка 1109 · function

```
void UE::Audio::Insights::FAudioEventLogDashboardViewFactory::RegisterExternalDisplayNames(const TMap<FString,FText> & InDisplayNames)
```

AST · строки 1109–1114

```
1111 Вызывает check(IsInGameThread())
1113 Вызывает ExternalDisplayNames.Append(InDisplayNames)
```

<a id="sym-100266"></a>

## UE::Audio::Insights::FAudioEventLogDashboardViewFactory::SortByPredicate

Plugins/AudioInsights/Source/AudioInsights/Private/Views/AudioEventLogDashboardViewFactory.cpp, строка 1116 · function

```
void UE::Audio::Insights::FAudioEventLogDashboardViewFactory::SortByPredicate(TFunctionRef<bool (const FAudioEventLogDashboardEntry &,const FAudioEventLogDashboardEntry &)> Predicate)
```

AST · строки 1116–1139

```
1118 Объявляет — using namespace AudioEventLogPrivate;
1120 Объявляет — auto SortDashboardEntries = [this](const TSharedPtr<IDashboardDataViewEntry>& First, const TSharedPtr<IDashboardDataViewEntry>& Second, TFunctionRef<bool(const FAudioEventLogDashboardEntry&, const FAudioEventLogDashboardEntry&)> Predicate) { return Predicate(CastEntry(*First), CastEntry(*Second)); };
1125 Если (SortMode == EColumnSortMode::Ascending)
1127   Вызывает DataViewEntries.Sort([&SortDashboardEntries, &Predicate](const TSharedPtr<IDashboardDataViewEntry>& A, const TSharedPtr<IDashboardDataViewEntry>& B) { return SortDashboardEntries(A, B, Predicate); })
1132 Иначе
1132   Если (SortMode == EColumnSortMode::Descending)
1134     Вызывает DataViewEntries.Sort([&SortDashboardEntries, &Predicate](const TSharedPtr<IDashboardDataViewEntry>& A, const TSharedPtr<IDashboardDataViewEntry>& B) { return SortDashboardEntries(B, A, Predicate); })
```

<a id="sym-100267"></a>

## UE::Audio::Insights::FAudioEventLogDashboardViewFactory::SortByPredicate::__anona1d5b3f31b02

Plugins/AudioInsights/Source/AudioInsights/Private/Views/AudioEventLogDashboardViewFactory.cpp, строка 1121 · function

```
UE::Audio::Insights::FAudioEventLogDashboardViewFactory::SortByPredicate::__anona1d5b3f31b02(const TSharedPtr<IDashboardDataViewEntry>& First, const TSharedPtr<IDashboardDataViewEntry>& Second, TFunctionRef<bool(const FAudioEventLogDashboardEntry&, const FAudioEventLogDashboardEntry&)> Predicate)
```

Лямбда AST · строки 1121–1123

```
1120 Захват лямбды — [this]
1122 Возвращает Predicate(CastEntry(*First), CastEntry(*Second))
```

<a id="sym-100268"></a>

## UE::Audio::Insights::FAudioEventLogDashboardViewFactory::SortByPredicate::__anona1d5b3f31c02

Plugins/AudioInsights/Source/AudioInsights/Private/Views/AudioEventLogDashboardViewFactory.cpp, строка 1128 · function

```
UE::Audio::Insights::FAudioEventLogDashboardViewFactory::SortByPredicate::__anona1d5b3f31c02(const TSharedPtr<IDashboardDataViewEntry>& A, const TSharedPtr<IDashboardDataViewEntry>& B)
```

Лямбда AST · строки 1128–1130

```
1127 Захват лямбды — [&SortDashboardEntries, &Predicate]
1129 Возвращает SortDashboardEntries(A, B, Predicate)
```

<a id="sym-100269"></a>

## UE::Audio::Insights::FAudioEventLogDashboardViewFactory::SortByPredicate::__anona1d5b3f31d02

Plugins/AudioInsights/Source/AudioInsights/Private/Views/AudioEventLogDashboardViewFactory.cpp, строка 1135 · function

```
UE::Audio::Insights::FAudioEventLogDashboardViewFactory::SortByPredicate::__anona1d5b3f31d02(const TSharedPtr<IDashboardDataViewEntry>& A, const TSharedPtr<IDashboardDataViewEntry>& B)
```

Лямбда AST · строки 1135–1137

```
1134 Захват лямбды — [&SortDashboardEntries, &Predicate]
1136 Возвращает SortDashboardEntries(B, A, Predicate)
```

<a id="sym-100270"></a>

## UE::Audio::Insights::FAudioEventLogDashboardViewFactory::OnReadEditorSettings

Plugins/AudioInsights/Source/AudioInsights/Private/Views/AudioEventLogDashboardViewFactory.cpp, строка 1142 · function

```
void UE::Audio::Insights::FAudioEventLogDashboardViewFactory::OnReadEditorSettings(const FAudioEventLogSettings & InSettings)
```

AST · строки 1142–1158

```
1144 Если (FilterBar.IsValid())
1146   Вызывает RemoveDeletedCustomEvents(InSettings.CustomCategoriesToEvents)
1147   Вызывает AddNewCustomEvents(InSettings.CustomCategoriesToEvents)
1149   Записывает в CachedCustomEventSettings значение InSettings.CustomCategoriesToEvents
1151   Вызывает RefreshFilterBarFromSettings(InSettings.EventFilters)
1154 Если (VisibleColumnsSettingsMenu.IsValid())
1156   Вызывает VisibleColumnsSettingsMenu->ReadFromSettings(InSettings.VisibleColumns)
```

<a id="sym-100271"></a>

## UE::Audio::Insights::FAudioEventLogDashboardViewFactory::OnWriteEditorSettings

Plugins/AudioInsights/Source/AudioInsights/Private/Views/AudioEventLogDashboardViewFactory.cpp, строка 1160 · function

```
void UE::Audio::Insights::FAudioEventLogDashboardViewFactory::OnWriteEditorSettings(FAudioEventLogSettings & OutSettings)
```

AST · строки 1160–1190

```
1162 Если (FilterBar.IsValid())
1164   Объявляет — TSharedPtr<TFilterCollection<FEventLogFilterID>> ActiveFilters = FilterBar->GetAllActiveFilters();
1166   Если (!ActiveFilters.IsValid() || ActiveFilters->Num() == 0)
1168     Вызывает OutSettings.EventFilters.Empty()
1170   Иначе
1172     Перебор — for (const auto& [EventName, FilterID] : EventFilterTypes)
1174       Если (PassesEventTypeFilter(FilterID))
1176         Вызывает OutSettings.EventFilters.Add(EventName)
1178       Иначе
1180         Вызывает OutSettings.EventFilters.Remove(EventName)
1186 Если (VisibleColumnsSettingsMenu.IsValid())
1188   Вызывает VisibleColumnsSettingsMenu->WriteToSettings(OutSettings.VisibleColumns)
```

<a id="sym-100272"></a>

## UE::Audio::Insights::FAudioEventLogDashboardViewFactory::RemoveDeletedCustomEvents

Plugins/AudioInsights/Source/AudioInsights/Private/Views/AudioEventLogDashboardViewFactory.cpp, строка 1192 · function

```
void UE::Audio::Insights::FAudioEventLogDashboardViewFactory::RemoveDeletedCustomEvents(const TMap<FString,FAudioEventLogCustomEvents> & CustomEventsFromSettings)
```

AST · строки 1192–1231

```
1194 Если (!FilterBar.IsValid())
1196   Завершает вызов без значения
1200 Перебор — for (const auto& [CachedCategory, CachedEventTypes] : CachedCustomEventSettings)
1203   Объявляет — const FAudioEventLogCustomEvents* FoundEventTypesFromSettingsCategory = CustomEventsFromSettings.Find(CachedCategory);
1205   Объявляет — int32 NumRemoved = 0;
1206   Перебор — for (const FString& CachedEvent : CachedEventTypes.EventNames)
1208     Если (FoundEventTypesFromSettingsCategory == nullptr || !FoundEventTypesFromSettingsCategory->EventNames.Contains(CachedEvent))
1211       Вызывает EventFilterTypes.Remove(CachedEvent)
1212       Операция — NumRemoved++
1214       Если (const TSharedPtr<FFilterBase<FEventLogFilterID>> Filter = FilterBar->GetFilter(CachedEvent))
1216         Вызывает FilterBar->DeleteFromFilter(Filter.ToSharedRef())
1222   Если (NumRemoved == CachedEventTypes.EventNames.Num())
1224     Если (const TSharedPtr<FFilterCategory>* FilterCategory = FilterCategories.Find(CachedCategory))
1226       Вызывает FilterBar->DeleteCategory(FilterCategory->ToSharedRef())
1227       Вызывает FilterCategories.Remove(CachedCategory)
```

<a id="sym-100273"></a>

## UE::Audio::Insights::FAudioEventLogDashboardViewFactory::AddNewCustomEvents

Plugins/AudioInsights/Source/AudioInsights/Private/Views/AudioEventLogDashboardViewFactory.cpp, строка 1233 · function

```
void UE::Audio::Insights::FAudioEventLogDashboardViewFactory::AddNewCustomEvents(const TMap<FString,FAudioEventLogCustomEvents> & CustomEventsFromSettings)
```

AST · строки 1233–1266

```
1235 Объявляет — using namespace AudioEventLogPrivate;
1237 Если (!FilterBar.IsValid())
1239   Завершает вызов без значения
1243 Перебор — for (const auto& [SettingsCategoryName, SettingsEventTypes] : CustomEventsFromSettings)
1245   Если (SettingsEventTypes.EventNames.IsEmpty())
1248     Переходит к следующей итерации — continue;
1252   Объявляет — const FAudioEventLogCustomEvents* FoundEventTypesFromCachedCategory = CachedCustomEventSettings.Find(SettingsCategoryName);
1255   Объявляет — const TSharedPtr<FFilterCategory>& FilterCategory = FindOrAddFilterCategory(SettingsCategoryName);
1257   Перебор — for (const FString& SettingsEvent : SettingsEventTypes.EventNames)
1259     Если (FoundEventTypesFromCachedCategory == nullptr || !FoundEventTypesFromCachedCategory->EventNames.Contains(SettingsEvent))
1262       Вызывает FilterBar->AddFilter(CreateNewEventFilterType(FilterCategory, SettingsEvent))
```

<a id="sym-100274"></a>

## UE::Audio::Insights::FAudioEventLogDashboardViewFactory::RefreshFilterBarFromSettings

Plugins/AudioInsights/Source/AudioInsights/Private/Views/AudioEventLogDashboardViewFactory.cpp, строка 1268 · function

```
void UE::Audio::Insights::FAudioEventLogDashboardViewFactory::RefreshFilterBarFromSettings(const TSet<FString> & EventFilters)
```

AST · строки 1268–1287

```
1270 Если (!FilterBar.IsValid())
1272   Завершает вызов без значения
1275 Если (EventFilters.IsEmpty())
1277   Вызывает FilterBar->RemoveAllFilters()
1279 Иначе
1281   Перебор — for (const auto& [EventName, FilterID] : EventFilterTypes)
1283     Объявляет — const bool bFilterIsActive = EventFilters.Contains(EventName);
1284     Вызывает FilterBar->SetFilterCheckState(FilterBar->GetFilter(EventName), bFilterIsActive ? ECheckBoxState::Checked : ECheckBoxState::Unchecked)
```

<a id="sym-100275"></a>

## UE::Audio::Insights::FAudioEventLogDashboardViewFactory::OnTimingViewTimeMarkerChanged

Plugins/AudioInsights/Source/AudioInsights/Private/Views/AudioEventLogDashboardViewFactory.cpp, строка 1291 · function

```
void UE::Audio::Insights::FAudioEventLogDashboardViewFactory::OnTimingViewTimeMarkerChanged(double InTimeMarker)
```

AST · строки 1291–1338

```
1293 Объявляет — using namespace AudioEventLogPrivate;
1295 Записывает в bAutoScroll значение false
1297 Если (!FilteredEntriesListView.IsValid())
1299   Завершает вызов без значения
1303 Цикл — for (int32 Index = 0; Index < DataViewEntries.Num(); ++Index)
1305   Объявляет — const TSharedPtr<IDashboardDataViewEntry>& Entry = DataViewEntries[Index];
1306   Если (!Entry.IsValid())
1308     Переходит к следующей итерации — continue;
1311   Объявляет — const FAudioEventLogDashboardEntry& EventLogEntry = CastEntry(*Entry);
1312   Если (EventLogEntry.Timestamp == InTimeMarker)
1314     Вызывает FilteredEntriesListView->SetSelection(Entry)
1315     Выходит из ближайшего цикла или switch — break;
1317   Иначе
1317     Если (EventLogEntry.Timestamp > InTimeMarker)
1319       Объявляет — const int32 SelectedIndex = Index - 1;
1320       Если (SelectedIndex < 0)
1322         Вызывает FilteredEntriesListView->ClearSelection()
1324       Иначе
1326         Вызывает FilteredEntriesListView->SetSelection(DataViewEntries[SelectedIndex])
1329       Выходит из ближайшего цикла или switch — break;
1333     Иначе
1333       Если (Index == DataViewEntries.Num() - 1)
1335         Вызывает FilteredEntriesListView->SetSelection(Entry)
```

<a id="sym-100276"></a>

## UE::Audio::Insights::FAudioEventLogDashboardViewFactory::OnTimeControlMethodReset

Plugins/AudioInsights/Source/AudioInsights/Private/Views/AudioEventLogDashboardViewFactory.cpp, строка 1340 · function

```
void UE::Audio::Insights::FAudioEventLogDashboardViewFactory::OnTimeControlMethodReset()
```

Передаёт управление ClearInspectState без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1340–1343

```
1342 Вызывает ClearInspectState()
```

<a id="sym-100277"></a>

## UE::Audio::Insights::FAudioMetersPanelDashboardViewFactory::FAudioMetersPanelDashboardViewFactory

Plugins/AudioInsights/Source/AudioInsights/Private/Views/AudioMetersPanelDashboardViewFactory.cpp, строка 13 · function

```
UE::Audio::Insights::FAudioMetersPanelDashboardViewFactory::FAudioMetersPanelDashboardViewFactory()
```

AST · строки 13–18

```
15 Вызывает FAudioMeterProvider::OnAddAudioMeter.BindRaw(this, &FAudioMetersPanelDashboardViewFactory::HandleOnAddAudioMeter)
16 Вызывает FAudioMeterProvider::OnRemoveAudioMeter.BindRaw(this, &FAudioMetersPanelDashboardViewFactory::HandleOnRemoveAudioMeter)
17 Вызывает FAudioMeterProvider::OnUpdateAudioMeterInfo.BindRaw(this, &FAudioMetersPanelDashboardViewFactory::HandleOnUpdateAudioMeterInfo)
```

<a id="sym-100278"></a>

## UE::Audio::Insights::FAudioMetersPanelDashboardViewFactory::~FAudioMetersPanelDashboardViewFactory

Plugins/AudioInsights/Source/AudioInsights/Private/Views/AudioMetersPanelDashboardViewFactory.cpp, строка 20 · function

```
UE::Audio::Insights::FAudioMetersPanelDashboardViewFactory::~FAudioMetersPanelDashboardViewFactory()
```

AST · строки 20–25

```
22 Вызывает FAudioMeterProvider::OnAddAudioMeter.Unbind()
23 Вызывает FAudioMeterProvider::OnRemoveAudioMeter.Unbind()
24 Вызывает FAudioMeterProvider::OnUpdateAudioMeterInfo.Unbind()
```

<a id="sym-100279"></a>

## UE::Audio::Insights::FAudioMetersPanelDashboardViewFactory::GetName

Plugins/AudioInsights/Source/AudioInsights/Private/Views/AudioMetersPanelDashboardViewFactory.cpp, строка 27 · function

```
FName UE::Audio::Insights::FAudioMetersPanelDashboardViewFactory::GetName() const
```

AST · строки 27–30

```
29 Возвращает "AudioMetersPanel"
```

<a id="sym-100280"></a>

## UE::Audio::Insights::FAudioMetersPanelDashboardViewFactory::GetDisplayName

Plugins/AudioInsights/Source/AudioInsights/Private/Views/AudioMetersPanelDashboardViewFactory.cpp, строка 32 · function

```
FText UE::Audio::Insights::FAudioMetersPanelDashboardViewFactory::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "AudioDashboard_AudioMetersPanelTab_DisplayName", "Audio Meters". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–35

```
34 Возвращает LOCTEXT("AudioDashboard_AudioMetersPanelTab_DisplayName", "Audio Meters")
```

<a id="sym-100281"></a>

## UE::Audio::Insights::FAudioMetersPanelDashboardViewFactory::GetDefaultTabStack

Plugins/AudioInsights/Source/AudioInsights/Private/Views/AudioMetersPanelDashboardViewFactory.cpp, строка 37 · function

```
EDefaultDashboardTabStack UE::Audio::Insights::FAudioMetersPanelDashboardViewFactory::GetDefaultTabStack() const
```

AST · строки 37–40

```
39 Возвращает EDefaultDashboardTabStack::AudioMeters
```

<a id="sym-100282"></a>

## UE::Audio::Insights::FAudioMetersPanelDashboardViewFactory::GetIcon

Plugins/AudioInsights/Source/AudioInsights/Private/Views/AudioMetersPanelDashboardViewFactory.cpp, строка 42 · function

```
FSlateIcon UE::Audio::Insights::FAudioMetersPanelDashboardViewFactory::GetIcon() const
```

AST · строки 42–45

```
44 Возвращает FSlateStyle::Get().CreateIcon("AudioInsights.Icon.Submix")
```

<a id="sym-100283"></a>

## UE::Audio::Insights::FAudioMetersPanelDashboardViewFactory::AddAudioMeterView

Plugins/AudioInsights/Source/AudioInsights/Private/Views/AudioMetersPanelDashboardViewFactory.cpp, строка 47 · function

```
void UE::Audio::Insights::FAudioMetersPanelDashboardViewFactory::AddAudioMeterView(const TSharedRef<SAudioMeterView> & InAudioMeterView)
```

AST · строки 47–58

```
49 Если (AudioMeterWidgetsContainer.IsValid())
51   Операция — AudioMeterWidgetsContainer->AddSlot() .AutoWidth() .Padding(10.0f, 0.0f, 10.0f, 0.0f) [ InAudioMeterView ]
```

<a id="sym-100284"></a>

## UE::Audio::Insights::FAudioMetersPanelDashboardViewFactory::MakeWidget

Plugins/AudioInsights/Source/AudioInsights/Private/Views/AudioMetersPanelDashboardViewFactory.cpp, строка 60 · function

```
TSharedRef<SWidget> UE::Audio::Insights::FAudioMetersPanelDashboardViewFactory::MakeWidget(TSharedRef<SDockTab> OwnerTab,const FSpawnTabArgs & SpawnTabArgs)
```

AST · строки 60–81

```
62 Если (!AudioMeterWidgetsScrollBox.IsValid())
64   Вызывает SAssignNew(AudioMeterWidgetsContainer, SHorizontalBox)
67   Перебор — for (const auto& [EntryId, AudioMeterView] : AudioMeterViews)
69     Вызывает AddAudioMeterView(AudioMeterView)
72   Операция — SAssignNew(AudioMeterWidgetsScrollBox, SScrollBox) .Orientation(Orient_Horizontal) + SScrollBox::Slot() [ AudioMeterWidgetsContainer.ToSharedRef() ]
80 Возвращает AudioMeterWidgetsScrollBox.ToSharedRef()
```

<a id="sym-100285"></a>

## UE::Audio::Insights::FAudioMetersPanelDashboardViewFactory::HandleOnAddAudioMeter

Plugins/AudioInsights/Source/AudioInsights/Private/Views/AudioMetersPanelDashboardViewFactory.cpp, строка 83 · function

```
void UE::Audio::Insights::FAudioMetersPanelDashboardViewFactory::HandleOnAddAudioMeter(const uint32 InEntryId,const TSharedRef<FAudioMeterInfo> & InAudioMeterInfo,const FText & InName,const FSlateColor & InNameColor)
```

AST · строки 83–100

```
85 Если (AudioMeterViews.Contains(InEntryId))
87   Завершает вызов без значения
90 Объявляет — const TSharedRef<SAudioMeterView>& AudioMeterView = AudioMeterViews.Emplace(InEntryId, SNew(SAudioMeterView, InAudioMeterInfo) .NameText(InName) .NameTextColor(InNameColor));
94 Вызывает AddAudioMeterView(AudioMeterView)
96 Если (AudioMeterWidgetsScrollBox.IsValid())
98   Вызывает AudioMeterWidgetsScrollBox->Invalidate(EInvalidateWidget::Layout)
```

<a id="sym-100286"></a>

## UE::Audio::Insights::FAudioMetersPanelDashboardViewFactory::HandleOnRemoveAudioMeter

Plugins/AudioInsights/Source/AudioInsights/Private/Views/AudioMetersPanelDashboardViewFactory.cpp, строка 102 · function

```
void UE::Audio::Insights::FAudioMetersPanelDashboardViewFactory::HandleOnRemoveAudioMeter(const uint32 InEntryId)
```

AST · строки 102–122

```
104 Объявляет — const TSharedRef<SAudioMeterView>* FoundAudioMeterView = AudioMeterViews.Find(InEntryId);
106 Если (FoundAudioMeterView == nullptr)
108   Завершает вызов без значения
111 Если (AudioMeterWidgetsContainer.IsValid())
113   Вызывает AudioMeterWidgetsContainer->RemoveSlot(*FoundAudioMeterView)
116 Вызывает AudioMeterViews.Remove(InEntryId)
118 Если (AudioMeterWidgetsScrollBox.IsValid())
120   Вызывает AudioMeterWidgetsScrollBox->Invalidate(EInvalidateWidget::Layout)
```

<a id="sym-100287"></a>

## UE::Audio::Insights::FAudioMetersPanelDashboardViewFactory::HandleOnUpdateAudioMeterInfo

Plugins/AudioInsights/Source/AudioInsights/Private/Views/AudioMetersPanelDashboardViewFactory.cpp, строка 124 · function

```
void UE::Audio::Insights::FAudioMetersPanelDashboardViewFactory::HandleOnUpdateAudioMeterInfo(const uint32 InEntryId,const TSharedRef<FAudioMeterInfo> & InAudioMeterInfo,const FText & InName)
```

AST · строки 124–136

```
126 Если (TSharedRef<SAudioMeterView>* FoundAudioMeterView = AudioMeterViews.Find(InEntryId))
128   Вызывает (*FoundAudioMeterView)->SetAudioMeterChannelInfo(InAudioMeterInfo)
129   Вызывает (*FoundAudioMeterView)->SetName(InName)
131   Если (AudioMeterWidgetsScrollBox.IsValid())
133     Вызывает AudioMeterWidgetsScrollBox->Invalidate(EInvalidateWidget::Layout)
```

<a id="sym-100288"></a>

## UE::Audio::Insights::FTraceDashboardViewFactoryBase::FTraceDashboardViewFactoryBase

Plugins/AudioInsights/Source/AudioInsights/Private/Views/DashboardViewFactory.cpp, строка 6 · function

```
UE::Audio::Insights::FTraceDashboardViewFactoryBase::FTraceDashboardViewFactoryBase()
```

AST · строки 6–13

```
8 Записывает в TickerHandle значение FTSTicker::GetCoreTicker().AddTicker(TEXT("TraceDashboardViewFactoryBase"), 0.0f, [this](float DeltaTime) { Tick(DeltaTime); return true; })
```

<a id="sym-100289"></a>

## UE::Audio::Insights::FTraceDashboardViewFactoryBase::FTraceDashboardViewFactoryBase::__anon91ca0d5d0102

Plugins/AudioInsights/Source/AudioInsights/Private/Views/DashboardViewFactory.cpp, строка 9 · function

```
UE::Audio::Insights::FTraceDashboardViewFactoryBase::FTraceDashboardViewFactoryBase::__anon91ca0d5d0102(float DeltaTime)
```

Лямбда AST · строки 9–12

```
8 Захват лямбды — [this]
10 Вызывает Tick(DeltaTime)
11 Возвращает true
```

<a id="sym-100290"></a>

## UE::Audio::Insights::FTraceDashboardViewFactoryBase::~FTraceDashboardViewFactoryBase

Plugins/AudioInsights/Source/AudioInsights/Private/Views/DashboardViewFactory.cpp, строка 15 · function

```
UE::Audio::Insights::FTraceDashboardViewFactoryBase::~FTraceDashboardViewFactoryBase()
```

Передаёт управление FTSTicker::RemoveTicker с аргументами TickerHandle. Сам вызов записан как отдельная инструкция.

AST · строки 15–18

```
17 Вызывает FTSTicker::RemoveTicker(TickerHandle)
```

<a id="sym-100291"></a>

## UE::Audio::Insights::FTraceDashboardViewFactoryBase::Tick

Plugins/AudioInsights/Source/AudioInsights/Private/Views/DashboardViewFactory.cpp, строка 20 · function

```
void UE::Audio::Insights::FTraceDashboardViewFactoryBase::Tick(float InElapsed)
```

AST · строки 20–73

```
22 Перебор — for (const TSharedPtr<FTraceProviderBase>& Provider : Providers)
24   Если (!Provider.IsValid())
26     Переходит к следующей итерации — continue;
29   Если (Provider->ShouldForceUpdate())
31     Вызывает Provider->ResetShouldForceUpdate()
33     Записывает в UpdateFilterReason значение EProcessReason::EntriesUpdated
35   Иначе
35     Если (const uint64* CurrentUpdateId = UpdateIds.Find(Provider->GetName()))
37       Если (*CurrentUpdateId != Provider->GetLastUpdateId())
39         Записывает в UpdateFilterReason значение EProcessReason::EntriesUpdated
42     Иначе
44       Записывает в UpdateFilterReason значение EProcessReason::EntriesUpdated
48 Если (UpdateFilterReason != EProcessReason::None)
50   Вызывает ProcessEntries(UpdateFilterReason)
51   Если (UpdateFilterReason == EProcessReason::EntriesUpdated)
53     Перебор — for (TSharedPtr<FTraceProviderBase> Provider : Providers)
55       Если (!Provider.IsValid())
57         Переходит к следующей итерации — continue;
60       Объявляет — const FName ProviderName = Provider->GetName();
61       Объявляет — const uint64 LastUpdateId = Provider->GetLastUpdateId();
62       Записывает в UpdateIds.FindOrAdd(ProviderName) значение LastUpdateId
66   Вызывает RefreshFilteredEntriesListView()
67   Записывает в UpdateFilterReason значение EProcessReason::None
70 Ветка препроцессора — #if WITH_EDITOR
71   Вызывает UpdateDebugDraw(InElapsed)
```

<a id="sym-100292"></a>

## UE::Audio::Insights::LogDashboardViewFactoryPrivate::IsDefaultDashboardCategory

Plugins/AudioInsights/Source/AudioInsights/Private/Views/LogDashboardViewFactory.cpp, строка 17 · function

```
bool UE::Audio::Insights::LogDashboardViewFactoryPrivate::IsDefaultDashboardCategory(const FName InCategoryName)
```

AST · строки 17–29

```
19 Объявляет — const FString CategoryNameStr = InCategoryName.ToString();
20 Перебор — for (const FString& Keyword : DefaultCategoryKeywords)
22   Если (CategoryNameStr.Contains(Keyword))
24     Возвращает true
28 Возвращает false
```

<a id="sym-100293"></a>

## UE::Audio::Insights::FLogDashboardViewFactory::FLogDashboardViewFactory

Plugins/AudioInsights/Source/AudioInsights/Private/Views/LogDashboardViewFactory.cpp, строка 32 · prototype

```
UE::Audio::Insights::FLogDashboardViewFactory::FLogDashboardViewFactory()
```

Явное объявление · строки 32–32

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-100294"></a>

## UE::Audio::Insights::FLogDashboardViewFactory::~FLogDashboardViewFactory

Plugins/AudioInsights/Source/AudioInsights/Private/Views/LogDashboardViewFactory.cpp, строка 33 · prototype

```
UE::Audio::Insights::FLogDashboardViewFactory::~FLogDashboardViewFactory()
```

Явное объявление · строки 33–33

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-100295"></a>

## UE::Audio::Insights::FLogDashboardViewFactory::GetName

Plugins/AudioInsights/Source/AudioInsights/Private/Views/LogDashboardViewFactory.cpp, строка 35 · function

```
FName UE::Audio::Insights::FLogDashboardViewFactory::GetName() const
```

AST · строки 35–38

```
37 Возвращает "Log"
```

<a id="sym-100296"></a>

## UE::Audio::Insights::FLogDashboardViewFactory::GetDisplayName

Plugins/AudioInsights/Source/AudioInsights/Private/Views/LogDashboardViewFactory.cpp, строка 40 · function

```
FText UE::Audio::Insights::FLogDashboardViewFactory::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "AudioDashboard_LogTab_DisplayName", "Log". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–43

```
42 Возвращает LOCTEXT("AudioDashboard_LogTab_DisplayName", "Log")
```

<a id="sym-100297"></a>

## UE::Audio::Insights::FLogDashboardViewFactory::GetDefaultTabStack

Plugins/AudioInsights/Source/AudioInsights/Private/Views/LogDashboardViewFactory.cpp, строка 45 · function

```
EDefaultDashboardTabStack UE::Audio::Insights::FLogDashboardViewFactory::GetDefaultTabStack() const
```

AST · строки 45–48

```
47 Возвращает EDefaultDashboardTabStack::Log
```

<a id="sym-100298"></a>

## UE::Audio::Insights::FLogDashboardViewFactory::GetIcon

Plugins/AudioInsights/Source/AudioInsights/Private/Views/LogDashboardViewFactory.cpp, строка 50 · function

```
FSlateIcon UE::Audio::Insights::FLogDashboardViewFactory::GetIcon() const
```

AST · строки 50–53

```
52 Возвращает FSlateStyle::Get().CreateIcon("AudioInsights.Icon.Log")
```

<a id="sym-100299"></a>

## UE::Audio::Insights::FLogDashboardViewFactory::MakeWidget

Plugins/AudioInsights/Source/AudioInsights/Private/Views/LogDashboardViewFactory.cpp, строка 55 · function

```
TSharedRef<SWidget> UE::Audio::Insights::FLogDashboardViewFactory::MakeWidget(TSharedRef<SDockTab> OwnerTab,const FSpawnTabArgs & SpawnTabArgs)
```

AST · строки 55–69

```
57 Объявляет — using namespace LogDashboardViewFactoryPrivate;
59 Объявляет — FOutputLogCreationParams Params;
60 Записывает в Params.SettingsMenuCreationFlags значение EOutputLogSettingsMenuFlags::SkipClearOnPie | EOutputLogSettingsMenuFlags::SkipOpenSourceButton | EOutputLogSettingsMenuFlags::SkipEnableWordWrapping
64 Записывает в Params.DefaultCategorySelection значение CategoryCollector.GetCollectedCategories()
65 Записывает в Params.AllowAsInitialLogCategory значение FAllowLogCategoryCallback::CreateStatic(&IsDefaultDashboardCategory)
67 Вызывает FModuleManager::LoadModuleChecked<FOutputLogModule>("OutputLog")
68 Возвращает FOutputLogModule::Get().MakeOutputLogWidget(Params)
```

<a id="sym-100300"></a>

## UE::Audio::Insights::FLogDashboardViewFactory::FLogCategoryCollector::FLogCategoryCollector

Plugins/AudioInsights/Source/AudioInsights/Private/Views/LogDashboardViewFactory.cpp, строка 71 · function

```
UE::Audio::Insights::FLogDashboardViewFactory::FLogCategoryCollector::FLogCategoryCollector()
```

Границы Ctags · строки 71–77

```
73 Если (GLog)
75   Вызывает GLog->AddOutputDevice(this)
```

<a id="sym-100301"></a>

## UE::Audio::Insights::FLogDashboardViewFactory::FLogCategoryCollector::~FLogCategoryCollector

Plugins/AudioInsights/Source/AudioInsights/Private/Views/LogDashboardViewFactory.cpp, строка 79 · function

```
UE::Audio::Insights::FLogDashboardViewFactory::FLogCategoryCollector::~FLogCategoryCollector()
```

Границы Ctags · строки 79–85

```
81 Если (GLog)
83   Вызывает GLog->RemoveOutputDevice(this)
```

<a id="sym-100302"></a>

## UE::Audio::Insights::FLogDashboardViewFactory::FLogCategoryCollector::GetCollectedCategories

Plugins/AudioInsights/Source/AudioInsights/Private/Views/LogDashboardViewFactory.cpp, строка 87 · function

```
FDefaultCategorySelectionMap UE::Audio::Insights::FLogDashboardViewFactory::FLogCategoryCollector::GetCollectedCategories() const
```

Границы Ctags · строки 87–91

```
89 Объявляет — FScopeLock CollectionLock(&CollectionCritSec);
90 Возвращает CollectedCategories
```

<a id="sym-100303"></a>

## UE::Audio::Insights::FLogDashboardViewFactory::FLogCategoryCollector::Serialize

Plugins/AudioInsights/Source/AudioInsights/Private/Views/LogDashboardViewFactory.cpp, строка 93 · function

```
void UE::Audio::Insights::FLogDashboardViewFactory::FLogCategoryCollector::Serialize(const TCHAR * InMsg,ELogVerbosity::Type Verbosity,const FName & InCategory)
```

Границы Ctags · строки 93–101

```
95 Объявляет — using namespace LogDashboardViewFactoryPrivate;
97 Объявляет — FScopeLock CollectionLock(&CollectionCritSec);
99 Объявляет — const bool bIsDefaultCategory = IsDefaultDashboardCategory(InCategory);
100 Записывает в CollectedCategories.FindOrAdd(InCategory) значение bIsDefaultCategory
```

<a id="sym-100304"></a>

## UE::Audio::Insights::FLogDashboardViewFactory::FLogCategoryCollector::IsMemoryOnly

Plugins/AudioInsights/Source/AudioInsights/Private/Views/LogDashboardViewFactory.cpp, строка 103 · function

```
bool UE::Audio::Insights::FLogDashboardViewFactory::FLogCategoryCollector::IsMemoryOnly() const
```

Каждый обычный вызов этой реализации возвращает true.

Границы Ctags · строки 103–106

```
105 Возвращает true
```

<a id="sym-100305"></a>

## UE::Audio::Insights::FOutputMeterDashboardViewFactoryPrivate::CastEntry

Plugins/AudioInsights/Source/AudioInsights/Private/Views/OutputMeterDashboardViewFactory.cpp, строка 28 · function

```
const FOutputMeterDashboardEntry & UE::Audio::Insights::FOutputMeterDashboardViewFactoryPrivate::CastEntry(const IDashboardDataViewEntry & InData)
```

Границы Ctags · строки 28–31

```
30 Возвращает static_cast<const FOutputMeterDashboardEntry&>(InData)
```

<a id="sym-100306"></a>

## UE::Audio::Insights::FOutputMeterDashboardViewFactory::FOutputMeterDashboardViewFactory

Plugins/AudioInsights/Source/AudioInsights/Private/Views/OutputMeterDashboardViewFactory.cpp, строка 35 · function

```
UE::Audio::Insights::FOutputMeterDashboardViewFactory::FOutputMeterDashboardViewFactory(TSharedRef<FSubmixDashboardViewFactory> SubmixDashboard)
```

AST · строки 35–50

```
36 Инициализирует — : FTraceDashboardViewFactoryBase() , SubmixProvider(SubmixDashboard->FindProvider<FSubmixTraceProvider>()) , AudioMeterInfo(MakeUnique<FAudioMeterInfo>())
40 Объявляет — FTraceModule& AudioInsightsTraceModule = static_cast<FTraceModule&>(FAudioInsightsModule::GetChecked().GetTraceModule());
42 Записывает в OutputMeterProvider значение MakeShared<FOutputMeterTraceProvider>()
44 Вызывает AudioInsightsTraceModule.AddTraceProvider(OutputMeterProvider)
46 Записывает в Providers значение TArray<TSharedPtr<FTraceProviderBase>> { OutputMeterProvider }
```

<a id="sym-100307"></a>

## UE::Audio::Insights::FOutputMeterDashboardViewFactory::~FOutputMeterDashboardViewFactory

Plugins/AudioInsights/Source/AudioInsights/Private/Views/OutputMeterDashboardViewFactory.cpp, строка 52 · prototype

```
UE::Audio::Insights::FOutputMeterDashboardViewFactory::~FOutputMeterDashboardViewFactory()
```

Явное объявление · строки 52–52

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-100308"></a>

## UE::Audio::Insights::FOutputMeterDashboardViewFactory::GetDefaultTabStack

Plugins/AudioInsights/Source/AudioInsights/Private/Views/OutputMeterDashboardViewFactory.cpp, строка 54 · function

```
EDefaultDashboardTabStack UE::Audio::Insights::FOutputMeterDashboardViewFactory::GetDefaultTabStack() const
```

AST · строки 54–57

```
56 Возвращает EDefaultDashboardTabStack::OutputMetering
```

<a id="sym-100309"></a>

## UE::Audio::Insights::FOutputMeterDashboardViewFactory::GetDisplayName

Plugins/AudioInsights/Source/AudioInsights/Private/Views/OutputMeterDashboardViewFactory.cpp, строка 59 · function

```
FText UE::Audio::Insights::FOutputMeterDashboardViewFactory::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "AudioDashboard_DashboardsOutputMeteringTab_DisplayName", "Output Metering". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 59–62

```
61 Возвращает LOCTEXT("AudioDashboard_DashboardsOutputMeteringTab_DisplayName", "Output Metering")
```

<a id="sym-100310"></a>

## UE::Audio::Insights::FOutputMeterDashboardViewFactory::GetName

Plugins/AudioInsights/Source/AudioInsights/Private/Views/OutputMeterDashboardViewFactory.cpp, строка 64 · function

```
FName UE::Audio::Insights::FOutputMeterDashboardViewFactory::GetName() const
```

AST · строки 64–67

```
66 Возвращает "OutputMeter"
```

<a id="sym-100311"></a>

## UE::Audio::Insights::FOutputMeterDashboardViewFactory::GetIcon

Plugins/AudioInsights/Source/AudioInsights/Private/Views/OutputMeterDashboardViewFactory.cpp, строка 69 · function

```
FSlateIcon UE::Audio::Insights::FOutputMeterDashboardViewFactory::GetIcon() const
```

AST · строки 69–72

```
71 Возвращает FSlateStyle::Get().CreateIcon("AudioInsights.Icon")
```

<a id="sym-100312"></a>

## UE::Audio::Insights::FOutputMeterDashboardViewFactory::GetLoudnessMeterSettings

Plugins/AudioInsights/Source/AudioInsights/Private/Views/OutputMeterDashboardViewFactory.cpp, строка 74 · function

```
FLoudnessMeterSettings & UE::Audio::Insights::FOutputMeterDashboardViewFactory::GetLoudnessMeterSettings() const
```

Границы Ctags · строки 74–77

```
76 Возвращает GetMutableDefault<UAudioInsightsSettings>()->OutputMeterSettings
```

<a id="sym-100313"></a>

## UE::Audio::Insights::FOutputMeterDashboardViewFactory::GetOutputMeterDashboardSettings

Plugins/AudioInsights/Source/AudioInsights/Private/Views/OutputMeterDashboardViewFactory.cpp, строка 79 · function

```
FOutputMeterDashboardSettings & UE::Audio::Insights::FOutputMeterDashboardViewFactory::GetOutputMeterDashboardSettings()
```

Границы Ctags · строки 79–82

```
81 Возвращает GetMutableDefault<UAudioInsightsSettings>()->OutputMeterDashboardSettings
```

<a id="sym-100314"></a>

## UE::Audio::Insights::FOutputMeterDashboardViewFactory::SaveOutputMeterDashboardSettings

Plugins/AudioInsights/Source/AudioInsights/Private/Views/OutputMeterDashboardViewFactory.cpp, строка 84 · function

```
void UE::Audio::Insights::FOutputMeterDashboardViewFactory::SaveOutputMeterDashboardSettings()
```

AST · строки 84–90

```
86 Объявляет — const FProperty* Property = UAudioInsightsSettings::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UAudioInsightsSettings, OutputMeterDashboardSettings));
88 Объявляет — UAudioInsightsSettings* AudioInsightsSettings = GetMutableDefault<UAudioInsightsSettings>();
89 Вызывает AudioInsightsSettings->UpdateSinglePropertyInConfigFile(Property, UAudioInsightsSettings::GetAudioInsightsConfigFilename())
```

<a id="sym-100315"></a>

## UE::Audio::Insights::FOutputMeterDashboardViewFactory::InitLoudnessMeterWidgetView

Plugins/AudioInsights/Source/AudioInsights/Private/Views/OutputMeterDashboardViewFactory.cpp, строка 92 · function

```
void UE::Audio::Insights::FOutputMeterDashboardViewFactory::InitLoudnessMeterWidgetView()
```

AST · строки 92–402

```
94 Объявляет — using namespace AudioWidgetsCore;
96 Объявляет — auto SaveSettings = [this]() { const FProperty* Property = UAudioInsightsSettings::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UAudioInsightsSettings, OutputMeterSettings)); UAudioInsightsSettings* Settings = GetMutableDefault<UAudioInsightsSettings>(); Settings->UpdateSinglePropertyInConfigFile(Property, UAudioInsightsSettings::GetAudioInsightsConfigFilename()); };
106 Объявляет — FLoudnessMeterSettings& MeterSettings = GetLoudnessMeterSettings();
108 Если (MeterSettings.ConfigVersion < 1)
110   Записывает в MeterSettings.LoudnessRange.Color значение FLoudnessMeterSettings::DefaultLoudnessRangeColor
111   Записывает в MeterSettings.TruePeak.Color значение FLoudnessMeterSettings::DefaultTruePeakColor
112   Записывает в MeterSettings.ConfigVersion значение 1
113   Вызывает SaveSettings()
118 Объявляет — FLoudnessMeterWidgetView::FTimerPanelParams TimerPanelParams { .AnalysisTime = TAttribute<FTimespan>::CreateSP(this, &FOutputMeterDashboardViewFactory::GetAnalysisTime), .OnResetButtonClicked = FOnClicked::CreateSP(this, &FOutputMeterDashboardViewFactory::HandleResetButtonClicked), .bIsVisible = true };
125 Вызывает TimerPanelParams.bIsResetButtonEnabled.BindLambda([]() { return IAudioInsightsModule::IsLiveSession(); })
130 Вызывает TimerPanelParams.bIsVisible.BindLambda([this]() { return GetLoudnessMeterSettings().bDisplayAnalysisTimer; })
131 Вызывает TimerPanelParams.OnVisibilityToggleRequested.BindLambda([this, SaveSettings]() { FLoudnessMeterSettings& LoudnessMeterSettings = GetLoudnessMeterSettings(); LoudnessMeterSettings.bDisplayAnalysisTimer = !LoudnessMeterSettings.bDisplayAnalysisTimer; SaveSettings(); })
139 Объявляет — FLoudnessMeterWidgetView::FLoudnessScaleParams LoudnessScaleParams;
141 Вызывает LoudnessScaleParams.Range.BindLambda([this]() { return GetLoudnessMeterSettings().LoudnessScaleRange; })
142 Вызывает LoudnessScaleParams.OnRangeValueChanged.BindLambda([this](int32 Value) { GetLoudnessMeterSettings().LoudnessScaleRange = Value; })
143 Вызывает LoudnessScaleParams.OnRangeValueCommitted.BindLambda([this, SaveSettings](int32 Value, ETextCommit::Type CommitType) { GetLoudnessMeterSettings().LoudnessScaleRange = Value; SaveSettings(); })
149 Вызывает LoudnessScaleParams.Offset.BindLambda([this]() { return GetLoudnessMeterSettings().LoudnessScaleOffset; })
150 Вызывает LoudnessScaleParams.OnOffsetValueChanged.BindLambda([this](int32 Value) { GetLoudnessMeterSettings().LoudnessScaleOffset = Value; })
151 Вызывает LoudnessScaleParams.OnOffsetValueCommitted.BindLambda([this, SaveSettings](int32 Value, ETextCommit::Type CommitType) { GetLoudnessMeterSettings().LoudnessScaleOffset = Value; SaveSettings(); })
157 Вызывает LoudnessScaleParams.Target.BindLambda([this]() { return GetLoudnessMeterSettings().LoudnessScaleTarget; })
158 Вызывает LoudnessScaleParams.OnTargetValueChanged.BindLambda([this](int32 Value) { GetLoudnessMeterSettings().LoudnessScaleTarget = Value; })
159 Вызывает LoudnessScaleParams.OnTargetValueCommitted.BindLambda([this, SaveSettings](int32 Value, ETextCommit::Type CommitType) { GetLoudnessMeterSettings().LoudnessScaleTarget = Value; SaveSettings(); })
165 Вызывает LoudnessScaleParams.TruePeakLimit.BindLambda([this]() { return GetLoudnessMeterSettings().TruePeakLimit; })
166 Вызывает LoudnessScaleParams.OnTruePeakLimitValueChanged.BindLambda([this](float Value) { GetLoudnessMeterSettings().TruePeakLimit = Value; })
167 Вызывает LoudnessScaleParams.OnTruePeakLimitValueCommitted.BindLambda([this, SaveSettings](float Value, ETextCommit::Type CommitType) { GetLoudnessMeterSettings().TruePeakLimit = Value; SaveSettings(); })
173 Вызывает LoudnessScaleParams.TargetColor.BindLambda([this]() { return GetLoudnessMeterSettings().TargetColor; })
174 Вызывает LoudnessScaleParams.OnTargetColorChanged.BindLambda([this](FLinearColor NewColor) { GetLoudnessMeterSettings().TargetColor = NewColor; })
175 Вызывает LoudnessScaleParams.OnTargetColorPickerWindowClosed.BindLambda([SaveSettings](const TSharedRef<SWindow>& Window) { SaveSettings(); })
176 Вызывает LoudnessScaleParams.OnResetTargetColorRequested.BindLambda([this, SaveSettings]() { GetLoudnessMeterSettings().TargetColor = FLoudnessMeterWidgetView::GetDefaultTargetColor(); SaveSettings(); })
182 Вызывает LoudnessScaleParams.bRelativeScale.BindLambda([this]() { return GetLoudnessMeterSettings().bUseRelativeLoudnessScale; })
183 Вызывает LoudnessScaleParams.OnRelativeScaleToggleRequested.BindLambda([this, SaveSettings]() { FLoudnessMeterSettings& LoudnessMeterSettings = GetLoudnessMeterSettings(); LoudnessMeterSettings.bUseRelativeLoudnessScale = !LoudnessMeterSettings.bUseRelativeLoudnessScale; SaveSettings(); })
191 Объявляет — FLoudnessMeterWidgetView::FDisplayOrderParams ValuesDisplayOrderParams;
193 Вызывает ValuesDisplayOrderParams.PermutationIndex.BindLambda([this]() { return GetLoudnessMeterSettings().ValuesOrderingPermutation; })
194 Вызывает ValuesDisplayOrderParams.OnPermutationChanged.BindLambda([this, SaveSettings](int32 NewPermutationIndex) { GetLoudnessMeterSettings().ValuesOrderingPermutation = NewPermutationIndex; SaveSettings(); })
201 Объявляет — FLoudnessMeterWidgetView::FDisplayOrderParams MetersDisplayOrderParams;
203 Вызывает MetersDisplayOrderParams.PermutationIndex.BindLambda([this]() { return GetLoudnessMeterSettings().MetersOrderingPermutation; })
204 Вызывает MetersDisplayOrderParams.OnPermutationChanged.BindLambda([this, SaveSettings](int32 NewPermutationIndex) { GetLoudnessMeterSettings().MetersOrderingPermutation = NewPermutationIndex; SaveSettings(); })
211 Объявляет — FLoudnessMeterWidgetView::FLoudnessMetric LoudnessMetrics[] = { { .Name = GET_MEMBER_NAME_CHECKED(FLoudnessMeterSettings, LongTermLoudness), .DisplayName = LOCTEXT("IntegratedLoudnessDisplayName", "Integrated"), .MeterMetric = EAudioMeterMetric::Loudness, .Value = TAttribute<TOptional<float>>::CreateSPLambda(this, [this]() { return LoudnessMeterResults.LongTermLoudness; }), .bShowValue = true, .bShowMeter = false, }, { .Name = GET_MEMBER_NAME_CHECKED(FLoudnessMeterSettings, ShortTermLoudness), .DisplayName = LOCTEXT("ShortTermLoudnessDisplayName", "Short Term"), .MeterMetric = EAudioMeterMetric::Loudness, .Value = TAttribute<TOptional<float>>::CreateSPLambda(this, [this]() { return LoudnessMeterResults.ShortTermLoudness; }), .MaxValue = TAttribute<TOptional<float>>::CreateSPLambda(this, [this]() { return LoudnessMeterMaxResults.ShortTermLoudness; }), .bShowValue = false, .bShowMeter = true, .bHoldMaxForValue = false, .bHoldMaxForMeter = false, .OnClicked = FSimpleDelegate::CreateSPLambda(this, [this]() { LoudnessMeterMaxResults.ShortTermLoudness = MIN_VOLUME_DECIBELS; }), }, { .Name = GET_MEMBER_NAME_CHECKED(FLoudnessMeterSettings, MomentaryLoudness), .DisplayName = LOCTEXT("MomentaryLoudnessDisplayName", "Momentary"), .MeterMetric = EAudioMeterMetric::Loudness, .Value = TAttribute<TOptional<float>>::CreateSPLambda(this, [this]() { return LoudnessMeterResults.MomentaryLoudness; }), .MaxValue = TAttribute<TOptional<float>>::CreateSPLambda(this, [this]() { return LoudnessMeterMaxResults.MomentaryLoudness; }), .bShowValue = false, .bShowMeter = true, .bHoldMaxForValue = false, .bHoldMaxForMeter = false, .OnClicked = FSimpleDelegate::CreateSPLambda(this, [this]() { LoudnessMeterMaxResults.MomentaryLoudness = MIN_VOLUME_DECIBELS; }), }, { .Name = GET_MEMBER_NAME_CHECKED(FLoudnessMeterSettings, LoudnessRange), .DisplayName = LOCTEXT("LoudnessRangeDisplayName", "Range"), .MeterMetric = EAudioMeterMetric::Loudness, .Range = TAttribute<TOptional<FFloatInterval>>::CreateSPLambda(this, [this]() { return FFloatInterval{ LoudnessMeterResults.LoudnessRangeLowerBound, LoudnessMeterResults.LoudnessRangeUpperBound }; }), .bShowValue = true, .bShowMeter = false, }, { .Name = GET_MEMBER_NAME_CHECKED(FLoudnessMeterSettings, TruePeak), .DisplayName = LOCTEXT("TruePeakDisplayName", "True Peak"), .MeterMetric = EAudioMeterMetric::Decibels, .Value = TAttribute<TOptional<float>>::CreateSPLambda(this, [this]() { return LoudnessMeterResults.TruePeakDb; }), .MaxValue = TAttribute<TOptional<float>>::CreateSPLambda(this, [this]() { return LoudnessMeterMaxResults.TruePeakDb; }), .bShowValue = true, .bShowMeter = false, .bHoldMaxForValue = true, .bHoldMaxForMeter = true, .OnClicked = FSimpleDelegate::CreateSPLambda(this, [this]() { LoudnessMeterMaxResults.TruePeakDb = MIN_VOLUME_DECIBELS; }) } };
267 Перебор — for (AudioWidgetsCore::FLoudnessMeterWidgetView::FLoudnessMetric& LoudnessMetric : LoudnessMetrics)
269   Если (const FProperty* DisplayOptionsProperty = FLoudnessMeterSettings::StaticStruct()->FindPropertyByName(LoudnessMetric.Name))
272     Вызывает LoudnessMetric.bShowValue.BindLambda([this, DisplayOptionsProperty]() { const FLoudnessMeterDisplayOptions* DisplayOptions = DisplayOptionsProperty->ContainerPtrToValuePtr<FLoudnessMeterDisplayOptions>(&GetLoudnessMeterSettings()); return DisplayOptions->bShowValue; })
278     Вызывает LoudnessMetric.OnShowValueToggleRequested.BindLambda([this, DisplayOptionsProperty, SaveSettings]() { FLoudnessMeterDisplayOptions* DisplayOptions = DisplayOptionsProperty->ContainerPtrToValuePtr<FLoudnessMeterDisplayOptions>(&GetLoudnessMeterSettings()); DisplayOptions->bShowValue = !DisplayOptions->bShowValue; SaveSettings(); LoudnessMeterWidgetView.RefreshVisibleLoudnessMetrics(); })
288     Вызывает LoudnessMetric.OnShowValueToggleFromDragDropRequested.BindLambda([this, DisplayOptionsProperty, SaveSettings]() { FLoudnessMeterDisplayOptions* DisplayOptions = DisplayOptionsProperty->ContainerPtrToValuePtr<FLoudnessMeterDisplayOptions>(&GetLoudnessMeterSettings()); DisplayOptions->bShowValue = !DisplayOptions->bShowValue; if (DisplayOptions->bShowValue) { DisplayOptions->bHoldMaxForValue = DisplayOptions->bHoldMaxForMeter; } SaveSettings(); LoudnessMeterWidgetView.RefreshVisibleLoudnessMetrics(); })
304     Вызывает LoudnessMetric.bShowMeter.BindLambda([this, DisplayOptionsProperty]() { const FLoudnessMeterDisplayOptions* DisplayOptions = DisplayOptionsProperty->ContainerPtrToValuePtr<FLoudnessMeterDisplayOptions>(&GetLoudnessMeterSettings()); return DisplayOptions->bShowMeter; })
310     Вызывает LoudnessMetric.OnShowMeterToggleRequested.BindLambda([this, DisplayOptionsProperty, SaveSettings]() { FLoudnessMeterDisplayOptions* DisplayOptions = DisplayOptionsProperty->ContainerPtrToValuePtr<FLoudnessMeterDisplayOptions>(&GetLoudnessMeterSettings()); DisplayOptions->bShowMeter = !DisplayOptions->bShowMeter; SaveSettings(); LoudnessMeterWidgetView.RefreshVisibleLoudnessMetrics(); })
320     Вызывает LoudnessMetric.OnShowMeterToggleFromDragDropRequested.BindLambda([this, DisplayOptionsProperty, SaveSettings]() { FLoudnessMeterDisplayOptions* DisplayOptions = DisplayOptionsProperty->ContainerPtrToValuePtr<FLoudnessMeterDisplayOptions>(&GetLoudnessMeterSettings()); DisplayOptions->bShowMeter = !DisplayOptions->bShowMeter; if (DisplayOptions->bShowMeter) { DisplayOptions->bHoldMaxForMeter = DisplayOptions->bHoldMaxForValue; } SaveSettings(); LoudnessMeterWidgetView.RefreshVisibleLoudnessMetrics(); })
336     Вызывает LoudnessMetric.bHoldMaxForValue.BindLambda([this, DisplayOptionsProperty]() { const FLoudnessMeterDisplayOptions* DisplayOptions = DisplayOptionsProperty->ContainerPtrToValuePtr<FLoudnessMeterDisplayOptions>(&GetLoudnessMeterSettings()); return DisplayOptions->bHoldMaxForValue; })
342     Вызывает LoudnessMetric.OnHoldMaxForValueToggleRequested.BindLambda([this, DisplayOptionsProperty, SaveSettings]() { FLoudnessMeterDisplayOptions* DisplayOptions = DisplayOptionsProperty->ContainerPtrToValuePtr<FLoudnessMeterDisplayOptions>(&GetLoudnessMeterSettings()); DisplayOptions->bHoldMaxForValue = !DisplayOptions->bHoldMaxForValue; SaveSettings(); })
351     Вызывает LoudnessMetric.bHoldMaxForMeter.BindLambda([this, DisplayOptionsProperty]() { const FLoudnessMeterDisplayOptions* DisplayOptions = DisplayOptionsProperty->ContainerPtrToValuePtr<FLoudnessMeterDisplayOptions>(&GetLoudnessMeterSettings()); return DisplayOptions->bHoldMaxForMeter; })
357     Вызывает LoudnessMetric.OnHoldMaxForMeterToggleRequested.BindLambda([this, DisplayOptionsProperty, SaveSettings]() { FLoudnessMeterDisplayOptions* DisplayOptions = DisplayOptionsProperty->ContainerPtrToValuePtr<FLoudnessMeterDisplayOptions>(&GetLoudnessMeterSettings()); DisplayOptions->bHoldMaxForMeter = !DisplayOptions->bHoldMaxForMeter; SaveSettings(); })
366     Вызывает LoudnessMetric.Color.BindLambda([this, DisplayOptionsProperty]() { const FLoudnessMeterDisplayOptions* DisplayOptions = DisplayOptionsProperty->ContainerPtrToValuePtr<FLoudnessMeterDisplayOptions>(&GetLoudnessMeterSettings()); return DisplayOptions->Color; })
372     Вызывает LoudnessMetric.OnColorChanged.BindLambda([this, DisplayOptionsProperty](FLinearColor NewColor) { FLoudnessMeterDisplayOptions* DisplayOptions = DisplayOptionsProperty->ContainerPtrToValuePtr<FLoudnessMeterDisplayOptions>(&GetLoudnessMeterSettings()); DisplayOptions->Color = NewColor; })
378     Вызывает LoudnessMetric.OnColorPickerWindowClosed.BindLambda([SaveSettings](const TSharedRef<SWindow>& Window) { SaveSettings(); })
383     Вызывает LoudnessMetric.OnResetColorRequested.BindLambda([this, DisplayOptionsProperty, SaveSettings, MetricName = LoudnessMetric.Name]() { FLoudnessMeterDisplayOptions* DisplayOptions = DisplayOptionsProperty->ContainerPtrToValuePtr<FLoudnessMeterDisplayOptions>(&GetLoudnessMeterSettings()); DisplayOptions->Color = FLoudnessMeterWidgetView::GetDefaultMeterColor(MetricName); SaveSettings(); })
393 Вызывает LoudnessMeterWidgetView.InitTimerPanel(TimerPanelParams)
394 Вызывает LoudnessMeterWidgetView.InitLoudnessScale(LoudnessScaleParams)
395 Вызывает LoudnessMeterWidgetView.InitValuesDisplayOrder(ValuesDisplayOrderParams)
396 Вызывает LoudnessMeterWidgetView.InitMetersDisplayOrder(MetersDisplayOrderParams)
398 Перебор — for (const FLoudnessMeterWidgetView::FLoudnessMetric& LoudnessMetric : LoudnessMetrics)
400   Вызывает LoudnessMeterWidgetView.AddLoudnessMetric(LoudnessMetric)
```

<a id="sym-100316"></a>

## UE::Audio::Insights::FOutputMeterDashboardViewFactory::InitLoudnessMeterWidgetView::__anon879ca5eb0102

Plugins/AudioInsights/Source/AudioInsights/Private/Views/OutputMeterDashboardViewFactory.cpp, строка 97 · function

```
UE::Audio::Insights::FOutputMeterDashboardViewFactory::InitLoudnessMeterWidgetView::__anon879ca5eb0102()
```

Лямбда AST · строки 97–102

```
96 Захват лямбды — [this]
98 Объявляет — const FProperty* Property = UAudioInsightsSettings::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UAudioInsightsSettings, OutputMeterSettings));
100 Объявляет — UAudioInsightsSettings* Settings = GetMutableDefault<UAudioInsightsSettings>();
101 Вызывает Settings->UpdateSinglePropertyInConfigFile(Property, UAudioInsightsSettings::GetAudioInsightsConfigFilename())
```

<a id="sym-100317"></a>

## UE::Audio::Insights::FOutputMeterDashboardViewFactory::InitLoudnessMeterWidgetView::__anon879ca5eb0202

Plugins/AudioInsights/Source/AudioInsights/Private/Views/OutputMeterDashboardViewFactory.cpp, строка 126 · function

```
UE::Audio::Insights::FOutputMeterDashboardViewFactory::InitLoudnessMeterWidgetView::__anon879ca5eb0202()
```

Лямбда AST · строки 126–128

```
125 Захват лямбды — []
127 Возвращает IAudioInsightsModule::IsLiveSession()
```

<a id="sym-100318"></a>

## UE::Audio::Insights::FOutputMeterDashboardViewFactory::InitLoudnessMeterWidgetView::__anon879ca5eb0302

Plugins/AudioInsights/Source/AudioInsights/Private/Views/OutputMeterDashboardViewFactory.cpp, строка 130 · function

```
UE::Audio::Insights::FOutputMeterDashboardViewFactory::InitLoudnessMeterWidgetView::__anon879ca5eb0302()
```

Лямбда AST · строки 130–130

```
130 Захват лямбды — [this]
130 Возвращает GetLoudnessMeterSettings().bDisplayAnalysisTimer
```

<a id="sym-100319"></a>

## UE::Audio::Insights::FOutputMeterDashboardViewFactory::InitLoudnessMeterWidgetView::__anon879ca5eb0402

Plugins/AudioInsights/Source/AudioInsights/Private/Views/OutputMeterDashboardViewFactory.cpp, строка 132 · function

```
UE::Audio::Insights::FOutputMeterDashboardViewFactory::InitLoudnessMeterWidgetView::__anon879ca5eb0402()
```

Лямбда AST · строки 132–136

```
131 Захват лямбды — [this, SaveSettings]
133 Объявляет — FLoudnessMeterSettings& LoudnessMeterSettings = GetLoudnessMeterSettings();
134 Записывает в LoudnessMeterSettings.bDisplayAnalysisTimer значение !LoudnessMeterSettings.bDisplayAnalysisTimer
135 Вызывает SaveSettings()
```

<a id="sym-100320"></a>

## UE::Audio::Insights::FOutputMeterDashboardViewFactory::InitLoudnessMeterWidgetView::__anon879ca5eb0502

Plugins/AudioInsights/Source/AudioInsights/Private/Views/OutputMeterDashboardViewFactory.cpp, строка 141 · function

```
UE::Audio::Insights::FOutputMeterDashboardViewFactory::InitLoudnessMeterWidgetView::__anon879ca5eb0502()
```

Лямбда AST · строки 141–141

```
141 Захват лямбды — [this]
141 Возвращает GetLoudnessMeterSettings().LoudnessScaleRange
```

<a id="sym-100321"></a>

## UE::Audio::Insights::FOutputMeterDashboardViewFactory::InitLoudnessMeterWidgetView::__anon879ca5eb0602

Plugins/AudioInsights/Source/AudioInsights/Private/Views/OutputMeterDashboardViewFactory.cpp, строка 142 · function

```
UE::Audio::Insights::FOutputMeterDashboardViewFactory::InitLoudnessMeterWidgetView::__anon879ca5eb0602(int32 Value)
```

Лямбда AST · строки 142–142

```
142 Захват лямбды — [this]
142 Записывает в GetLoudnessMeterSettings().LoudnessScaleRange значение Value
```

<a id="sym-100322"></a>

## UE::Audio::Insights::FOutputMeterDashboardViewFactory::InitLoudnessMeterWidgetView::__anon879ca5eb0702

Plugins/AudioInsights/Source/AudioInsights/Private/Views/OutputMeterDashboardViewFactory.cpp, строка 144 · function

```
UE::Audio::Insights::FOutputMeterDashboardViewFactory::InitLoudnessMeterWidgetView::__anon879ca5eb0702(int32 Value, ETextCommit::Type CommitType)
```

Лямбда AST · строки 144–147

```
143 Захват лямбды — [this, SaveSettings]
145 Записывает в GetLoudnessMeterSettings().LoudnessScaleRange значение Value
146 Вызывает SaveSettings()
```

<a id="sym-100323"></a>

## UE::Audio::Insights::FOutputMeterDashboardViewFactory::InitLoudnessMeterWidgetView::__anon879ca5eb0802

Plugins/AudioInsights/Source/AudioInsights/Private/Views/OutputMeterDashboardViewFactory.cpp, строка 149 · function

```
UE::Audio::Insights::FOutputMeterDashboardViewFactory::InitLoudnessMeterWidgetView::__anon879ca5eb0802()
```

Лямбда AST · строки 149–149

```
149 Захват лямбды — [this]
149 Возвращает GetLoudnessMeterSettings().LoudnessScaleOffset
```

<a id="sym-100324"></a>

## UE::Audio::Insights::FOutputMeterDashboardViewFactory::InitLoudnessMeterWidgetView::__anon879ca5eb0902

Plugins/AudioInsights/Source/AudioInsights/Private/Views/OutputMeterDashboardViewFactory.cpp, строка 150 · function

```
UE::Audio::Insights::FOutputMeterDashboardViewFactory::InitLoudnessMeterWidgetView::__anon879ca5eb0902(int32 Value)
```

Лямбда AST · строки 150–150

```
150 Захват лямбды — [this]
150 Записывает в GetLoudnessMeterSettings().LoudnessScaleOffset значение Value
```

<a id="sym-100325"></a>

## UE::Audio::Insights::FOutputMeterDashboardViewFactory::InitLoudnessMeterWidgetView::__anon879ca5eb0a02

Plugins/AudioInsights/Source/AudioInsights/Private/Views/OutputMeterDashboardViewFactory.cpp, строка 152 · function

```
UE::Audio::Insights::FOutputMeterDashboardViewFactory::InitLoudnessMeterWidgetView::__anon879ca5eb0a02(int32 Value, ETextCommit::Type CommitType)
```

Лямбда AST · строки 152–155

```
151 Захват лямбды — [this, SaveSettings]
153 Записывает в GetLoudnessMeterSettings().LoudnessScaleOffset значение Value
154 Вызывает SaveSettings()
```

<a id="sym-100326"></a>

## UE::Audio::Insights::FOutputMeterDashboardViewFactory::InitLoudnessMeterWidgetView::__anon879ca5eb0b02

Plugins/AudioInsights/Source/AudioInsights/Private/Views/OutputMeterDashboardViewFactory.cpp, строка 157 · function

```
UE::Audio::Insights::FOutputMeterDashboardViewFactory::InitLoudnessMeterWidgetView::__anon879ca5eb0b02()
```

Лямбда AST · строки 157–157

```
157 Захват лямбды — [this]
157 Возвращает GetLoudnessMeterSettings().LoudnessScaleTarget
```

<a id="sym-100327"></a>

## UE::Audio::Insights::FOutputMeterDashboardViewFactory::InitLoudnessMeterWidgetView::__anon879ca5eb0c02

Plugins/AudioInsights/Source/AudioInsights/Private/Views/OutputMeterDashboardViewFactory.cpp, строка 158 · function

```
UE::Audio::Insights::FOutputMeterDashboardViewFactory::InitLoudnessMeterWidgetView::__anon879ca5eb0c02(int32 Value)
```

Лямбда AST · строки 158–158

```
158 Захват лямбды — [this]
158 Записывает в GetLoudnessMeterSettings().LoudnessScaleTarget значение Value
```

<a id="sym-100328"></a>

## UE::Audio::Insights::FOutputMeterDashboardViewFactory::InitLoudnessMeterWidgetView::__anon879ca5eb0d02

Plugins/AudioInsights/Source/AudioInsights/Private/Views/OutputMeterDashboardViewFactory.cpp, строка 160 · function

```
UE::Audio::Insights::FOutputMeterDashboardViewFactory::InitLoudnessMeterWidgetView::__anon879ca5eb0d02(int32 Value, ETextCommit::Type CommitType)
```

Лямбда AST · строки 160–163

```
159 Захват лямбды — [this, SaveSettings]
161 Записывает в GetLoudnessMeterSettings().LoudnessScaleTarget значение Value
162 Вызывает SaveSettings()
```

<a id="sym-100329"></a>

## UE::Audio::Insights::FOutputMeterDashboardViewFactory::InitLoudnessMeterWidgetView::__anon879ca5eb0e02

Plugins/AudioInsights/Source/AudioInsights/Private/Views/OutputMeterDashboardViewFactory.cpp, строка 165 · function

```
UE::Audio::Insights::FOutputMeterDashboardViewFactory::InitLoudnessMeterWidgetView::__anon879ca5eb0e02()
```

Лямбда AST · строки 165–165

```
165 Захват лямбды — [this]
165 Возвращает GetLoudnessMeterSettings().TruePeakLimit
```

<a id="sym-100330"></a>

## UE::Audio::Insights::FOutputMeterDashboardViewFactory::InitLoudnessMeterWidgetView::__anon879ca5eb0f02

Plugins/AudioInsights/Source/AudioInsights/Private/Views/OutputMeterDashboardViewFactory.cpp, строка 166 · function

```
UE::Audio::Insights::FOutputMeterDashboardViewFactory::InitLoudnessMeterWidgetView::__anon879ca5eb0f02(float Value)
```

Лямбда AST · строки 166–166

```
166 Захват лямбды — [this]
166 Записывает в GetLoudnessMeterSettings().TruePeakLimit значение Value
```

<a id="sym-100331"></a>

## UE::Audio::Insights::FOutputMeterDashboardViewFactory::InitLoudnessMeterWidgetView::__anon879ca5eb1002

Plugins/AudioInsights/Source/AudioInsights/Private/Views/OutputMeterDashboardViewFactory.cpp, строка 168 · function

```
UE::Audio::Insights::FOutputMeterDashboardViewFactory::InitLoudnessMeterWidgetView::__anon879ca5eb1002(float Value, ETextCommit::Type CommitType)
```

Лямбда AST · строки 168–171

```
167 Захват лямбды — [this, SaveSettings]
169 Записывает в GetLoudnessMeterSettings().TruePeakLimit значение Value
170 Вызывает SaveSettings()
```

<a id="sym-100332"></a>

## UE::Audio::Insights::FOutputMeterDashboardViewFactory::InitLoudnessMeterWidgetView::__anon879ca5eb1102

Plugins/AudioInsights/Source/AudioInsights/Private/Views/OutputMeterDashboardViewFactory.cpp, строка 173 · function

```
UE::Audio::Insights::FOutputMeterDashboardViewFactory::InitLoudnessMeterWidgetView::__anon879ca5eb1102()
```

Лямбда AST · строки 173–173

```
173 Захват лямбды — [this]
173 Возвращает GetLoudnessMeterSettings().TargetColor
```

<a id="sym-100333"></a>

## UE::Audio::Insights::FOutputMeterDashboardViewFactory::InitLoudnessMeterWidgetView::__anon879ca5eb1202

Plugins/AudioInsights/Source/AudioInsights/Private/Views/OutputMeterDashboardViewFactory.cpp, строка 174 · function

```
UE::Audio::Insights::FOutputMeterDashboardViewFactory::InitLoudnessMeterWidgetView::__anon879ca5eb1202(FLinearColor NewColor)
```

Лямбда AST · строки 174–174

```
174 Захват лямбды — [this]
174 Записывает в GetLoudnessMeterSettings().TargetColor значение NewColor
```

<a id="sym-100334"></a>

## UE::Audio::Insights::FOutputMeterDashboardViewFactory::InitLoudnessMeterWidgetView::__anon879ca5eb1302

Plugins/AudioInsights/Source/AudioInsights/Private/Views/OutputMeterDashboardViewFactory.cpp, строка 175 · function

```
UE::Audio::Insights::FOutputMeterDashboardViewFactory::InitLoudnessMeterWidgetView::__anon879ca5eb1302(const TSharedRef<SWindow>& Window)
```

Лямбда AST · строки 175–175

```
175 Захват лямбды — [SaveSettings]
175 Вызывает SaveSettings()
```

<a id="sym-100335"></a>

## UE::Audio::Insights::FOutputMeterDashboardViewFactory::InitLoudnessMeterWidgetView::__anon879ca5eb1402

Plugins/AudioInsights/Source/AudioInsights/Private/Views/OutputMeterDashboardViewFactory.cpp, строка 177 · function

```
UE::Audio::Insights::FOutputMeterDashboardViewFactory::InitLoudnessMeterWidgetView::__anon879ca5eb1402()
```

Лямбда AST · строки 177–180

```
176 Захват лямбды — [this, SaveSettings]
178 Записывает в GetLoudnessMeterSettings().TargetColor значение FLoudnessMeterWidgetView::GetDefaultTargetColor()
179 Вызывает SaveSettings()
```

<a id="sym-100336"></a>

## UE::Audio::Insights::FOutputMeterDashboardViewFactory::InitLoudnessMeterWidgetView::__anon879ca5eb1502

Plugins/AudioInsights/Source/AudioInsights/Private/Views/OutputMeterDashboardViewFactory.cpp, строка 182 · function

```
UE::Audio::Insights::FOutputMeterDashboardViewFactory::InitLoudnessMeterWidgetView::__anon879ca5eb1502()
```

Лямбда AST · строки 182–182

```
182 Захват лямбды — [this]
182 Возвращает GetLoudnessMeterSettings().bUseRelativeLoudnessScale
```

<a id="sym-100337"></a>

## UE::Audio::Insights::FOutputMeterDashboardViewFactory::InitLoudnessMeterWidgetView::__anon879ca5eb1602

Plugins/AudioInsights/Source/AudioInsights/Private/Views/OutputMeterDashboardViewFactory.cpp, строка 184 · function

```
UE::Audio::Insights::FOutputMeterDashboardViewFactory::InitLoudnessMeterWidgetView::__anon879ca5eb1602()
```

Лямбда AST · строки 184–188

```
183 Захват лямбды — [this, SaveSettings]
185 Объявляет — FLoudnessMeterSettings& LoudnessMeterSettings = GetLoudnessMeterSettings();
186 Записывает в LoudnessMeterSettings.bUseRelativeLoudnessScale значение !LoudnessMeterSettings.bUseRelativeLoudnessScale
187 Вызывает SaveSettings()
```

<a id="sym-100338"></a>

## UE::Audio::Insights::FOutputMeterDashboardViewFactory::InitLoudnessMeterWidgetView::__anon879ca5eb1702

Plugins/AudioInsights/Source/AudioInsights/Private/Views/OutputMeterDashboardViewFactory.cpp, строка 193 · function

```
UE::Audio::Insights::FOutputMeterDashboardViewFactory::InitLoudnessMeterWidgetView::__anon879ca5eb1702()
```

Лямбда AST · строки 193–193

```
193 Захват лямбды — [this]
193 Возвращает GetLoudnessMeterSettings().ValuesOrderingPermutation
```

<a id="sym-100339"></a>

## UE::Audio::Insights::FOutputMeterDashboardViewFactory::InitLoudnessMeterWidgetView::__anon879ca5eb1802

Plugins/AudioInsights/Source/AudioInsights/Private/Views/OutputMeterDashboardViewFactory.cpp, строка 195 · function

```
UE::Audio::Insights::FOutputMeterDashboardViewFactory::InitLoudnessMeterWidgetView::__anon879ca5eb1802(int32 NewPermutationIndex)
```

Лямбда AST · строки 195–198

```
194 Захват лямбды — [this, SaveSettings]
196 Записывает в GetLoudnessMeterSettings().ValuesOrderingPermutation значение NewPermutationIndex
197 Вызывает SaveSettings()
```

<a id="sym-100340"></a>

## UE::Audio::Insights::FOutputMeterDashboardViewFactory::InitLoudnessMeterWidgetView::__anon879ca5eb1902

Plugins/AudioInsights/Source/AudioInsights/Private/Views/OutputMeterDashboardViewFactory.cpp, строка 203 · function

```
UE::Audio::Insights::FOutputMeterDashboardViewFactory::InitLoudnessMeterWidgetView::__anon879ca5eb1902()
```

Лямбда AST · строки 203–203

```
203 Захват лямбды — [this]
203 Возвращает GetLoudnessMeterSettings().MetersOrderingPermutation
```

<a id="sym-100341"></a>

## UE::Audio::Insights::FOutputMeterDashboardViewFactory::InitLoudnessMeterWidgetView::__anon879ca5eb1a02

Plugins/AudioInsights/Source/AudioInsights/Private/Views/OutputMeterDashboardViewFactory.cpp, строка 205 · function

```
UE::Audio::Insights::FOutputMeterDashboardViewFactory::InitLoudnessMeterWidgetView::__anon879ca5eb1a02(int32 NewPermutationIndex)
```

Лямбда AST · строки 205–208

```
204 Захват лямбды — [this, SaveSettings]
206 Записывает в GetLoudnessMeterSettings().MetersOrderingPermutation значение NewPermutationIndex
207 Вызывает SaveSettings()
```

<a id="sym-100342"></a>

## UE::Audio::Insights::FOutputMeterDashboardViewFactory::InitLoudnessMeterWidgetView::__anon879ca5eb1b02

Plugins/AudioInsights/Source/AudioInsights/Private/Views/OutputMeterDashboardViewFactory.cpp, строка 217 · function

```
UE::Audio::Insights::FOutputMeterDashboardViewFactory::InitLoudnessMeterWidgetView::__anon879ca5eb1b02()
```

Лямбда AST · строки 217–217

```
217 Захват лямбды — [this]
217 Возвращает LoudnessMeterResults.LongTermLoudness
```

<a id="sym-100343"></a>

## UE::Audio::Insights::FOutputMeterDashboardViewFactory::InitLoudnessMeterWidgetView::__anon879ca5eb1c02

Plugins/AudioInsights/Source/AudioInsights/Private/Views/OutputMeterDashboardViewFactory.cpp, строка 225 · function

```
UE::Audio::Insights::FOutputMeterDashboardViewFactory::InitLoudnessMeterWidgetView::__anon879ca5eb1c02()
```

Лямбда AST · строки 225–225

```
225 Захват лямбды — [this]
225 Возвращает LoudnessMeterResults.ShortTermLoudness
```

<a id="sym-100344"></a>

## UE::Audio::Insights::FOutputMeterDashboardViewFactory::InitLoudnessMeterWidgetView::__anon879ca5eb1d02

Plugins/AudioInsights/Source/AudioInsights/Private/Views/OutputMeterDashboardViewFactory.cpp, строка 226 · function

```
UE::Audio::Insights::FOutputMeterDashboardViewFactory::InitLoudnessMeterWidgetView::__anon879ca5eb1d02()
```

Лямбда AST · строки 226–226

```
226 Захват лямбды — [this]
226 Возвращает LoudnessMeterMaxResults.ShortTermLoudness
```

<a id="sym-100345"></a>

## UE::Audio::Insights::FOutputMeterDashboardViewFactory::InitLoudnessMeterWidgetView::__anon879ca5eb1e02

Plugins/AudioInsights/Source/AudioInsights/Private/Views/OutputMeterDashboardViewFactory.cpp, строка 231 · function

```
UE::Audio::Insights::FOutputMeterDashboardViewFactory::InitLoudnessMeterWidgetView::__anon879ca5eb1e02()
```

Лямбда AST · строки 231–231

```
231 Захват лямбды — [this]
231 Записывает в LoudnessMeterMaxResults.ShortTermLoudness значение MIN_VOLUME_DECIBELS
```

<a id="sym-100346"></a>

## UE::Audio::Insights::FOutputMeterDashboardViewFactory::InitLoudnessMeterWidgetView::__anon879ca5eb1f02

Plugins/AudioInsights/Source/AudioInsights/Private/Views/OutputMeterDashboardViewFactory.cpp, строка 237 · function

```
UE::Audio::Insights::FOutputMeterDashboardViewFactory::InitLoudnessMeterWidgetView::__anon879ca5eb1f02()
```

Лямбда AST · строки 237–237

```
237 Захват лямбды — [this]
237 Возвращает LoudnessMeterResults.MomentaryLoudness
```

<a id="sym-100347"></a>

## UE::Audio::Insights::FOutputMeterDashboardViewFactory::InitLoudnessMeterWidgetView::__anon879ca5eb2002

Plugins/AudioInsights/Source/AudioInsights/Private/Views/OutputMeterDashboardViewFactory.cpp, строка 238 · function

```
UE::Audio::Insights::FOutputMeterDashboardViewFactory::InitLoudnessMeterWidgetView::__anon879ca5eb2002()
```

Лямбда AST · строки 238–238

```
238 Захват лямбды — [this]
238 Возвращает LoudnessMeterMaxResults.MomentaryLoudness
```

<a id="sym-100348"></a>

## UE::Audio::Insights::FOutputMeterDashboardViewFactory::InitLoudnessMeterWidgetView::__anon879ca5eb2102

Plugins/AudioInsights/Source/AudioInsights/Private/Views/OutputMeterDashboardViewFactory.cpp, строка 243 · function

```
UE::Audio::Insights::FOutputMeterDashboardViewFactory::InitLoudnessMeterWidgetView::__anon879ca5eb2102()
```

Лямбда AST · строки 243–243

```
243 Захват лямбды — [this]
243 Записывает в LoudnessMeterMaxResults.MomentaryLoudness значение MIN_VOLUME_DECIBELS
```

<a id="sym-100349"></a>

## UE::Audio::Insights::FOutputMeterDashboardViewFactory::InitLoudnessMeterWidgetView::__anon879ca5eb2202

Plugins/AudioInsights/Source/AudioInsights/Private/Views/OutputMeterDashboardViewFactory.cpp, строка 249 · function

```
UE::Audio::Insights::FOutputMeterDashboardViewFactory::InitLoudnessMeterWidgetView::__anon879ca5eb2202()
```

Лямбда AST · строки 249–249

```
249 Захват лямбды — [this]
249 Возвращает FFloatInterval{ LoudnessMeterResults.LoudnessRangeLowerBound, LoudnessMeterResults.LoudnessRangeUpperBound }
```

<a id="sym-100350"></a>

## UE::Audio::Insights::FOutputMeterDashboardViewFactory::InitLoudnessMeterWidgetView::__anon879ca5eb2302

Plugins/AudioInsights/Source/AudioInsights/Private/Views/OutputMeterDashboardViewFactory.cpp, строка 257 · function

```
UE::Audio::Insights::FOutputMeterDashboardViewFactory::InitLoudnessMeterWidgetView::__anon879ca5eb2302()
```

Лямбда AST · строки 257–257

```
257 Захват лямбды — [this]
257 Возвращает LoudnessMeterResults.TruePeakDb
```

<a id="sym-100351"></a>

## UE::Audio::Insights::FOutputMeterDashboardViewFactory::InitLoudnessMeterWidgetView::__anon879ca5eb2402

Plugins/AudioInsights/Source/AudioInsights/Private/Views/OutputMeterDashboardViewFactory.cpp, строка 258 · function

```
UE::Audio::Insights::FOutputMeterDashboardViewFactory::InitLoudnessMeterWidgetView::__anon879ca5eb2402()
```

Лямбда AST · строки 258–258

```
258 Захват лямбды — [this]
258 Возвращает LoudnessMeterMaxResults.TruePeakDb
```

<a id="sym-100352"></a>

## UE::Audio::Insights::FOutputMeterDashboardViewFactory::InitLoudnessMeterWidgetView::__anon879ca5eb2502

Plugins/AudioInsights/Source/AudioInsights/Private/Views/OutputMeterDashboardViewFactory.cpp, строка 263 · function

```
UE::Audio::Insights::FOutputMeterDashboardViewFactory::InitLoudnessMeterWidgetView::__anon879ca5eb2502()
```

Лямбда AST · строки 263–263

```
263 Захват лямбды — [this]
263 Записывает в LoudnessMeterMaxResults.TruePeakDb значение MIN_VOLUME_DECIBELS
```

<a id="sym-100353"></a>

## UE::Audio::Insights::FOutputMeterDashboardViewFactory::InitLoudnessMeterWidgetView::__anon879ca5eb2602

Plugins/AudioInsights/Source/AudioInsights/Private/Views/OutputMeterDashboardViewFactory.cpp, строка 273 · function

```
UE::Audio::Insights::FOutputMeterDashboardViewFactory::InitLoudnessMeterWidgetView::__anon879ca5eb2602()
```

Лямбда AST · строки 273–276

```
272 Захват лямбды — [this, DisplayOptionsProperty]
274 Объявляет — const FLoudnessMeterDisplayOptions* DisplayOptions = DisplayOptionsProperty->ContainerPtrToValuePtr<FLoudnessMeterDisplayOptions>(&GetLoudnessMeterSettings());
275 Возвращает DisplayOptions->bShowValue
```

<a id="sym-100354"></a>

## UE::Audio::Insights::FOutputMeterDashboardViewFactory::InitLoudnessMeterWidgetView::__anon879ca5eb2702

Plugins/AudioInsights/Source/AudioInsights/Private/Views/OutputMeterDashboardViewFactory.cpp, строка 279 · function

```
UE::Audio::Insights::FOutputMeterDashboardViewFactory::InitLoudnessMeterWidgetView::__anon879ca5eb2702()
```

Лямбда AST · строки 279–286

```
278 Захват лямбды — [this, DisplayOptionsProperty, SaveSettings]
280 Объявляет — FLoudnessMeterDisplayOptions* DisplayOptions = DisplayOptionsProperty->ContainerPtrToValuePtr<FLoudnessMeterDisplayOptions>(&GetLoudnessMeterSettings());
281 Записывает в DisplayOptions->bShowValue значение !DisplayOptions->bShowValue
283 Вызывает SaveSettings()
285 Вызывает LoudnessMeterWidgetView.RefreshVisibleLoudnessMetrics()
```

<a id="sym-100355"></a>

## UE::Audio::Insights::FOutputMeterDashboardViewFactory::InitLoudnessMeterWidgetView::__anon879ca5eb2802

Plugins/AudioInsights/Source/AudioInsights/Private/Views/OutputMeterDashboardViewFactory.cpp, строка 289 · function

```
UE::Audio::Insights::FOutputMeterDashboardViewFactory::InitLoudnessMeterWidgetView::__anon879ca5eb2802()
```

Лямбда AST · строки 289–301

```
288 Захват лямбды — [this, DisplayOptionsProperty, SaveSettings]
290 Объявляет — FLoudnessMeterDisplayOptions* DisplayOptions = DisplayOptionsProperty->ContainerPtrToValuePtr<FLoudnessMeterDisplayOptions>(&GetLoudnessMeterSettings());
291 Записывает в DisplayOptions->bShowValue значение !DisplayOptions->bShowValue
293 Если (DisplayOptions->bShowValue)
295   Записывает в DisplayOptions->bHoldMaxForValue значение DisplayOptions->bHoldMaxForMeter
298 Вызывает SaveSettings()
300 Вызывает LoudnessMeterWidgetView.RefreshVisibleLoudnessMetrics()
```

<a id="sym-100356"></a>

## UE::Audio::Insights::FOutputMeterDashboardViewFactory::InitLoudnessMeterWidgetView::__anon879ca5eb2902

Plugins/AudioInsights/Source/AudioInsights/Private/Views/OutputMeterDashboardViewFactory.cpp, строка 305 · function

```
UE::Audio::Insights::FOutputMeterDashboardViewFactory::InitLoudnessMeterWidgetView::__anon879ca5eb2902()
```

Лямбда AST · строки 305–308

```
304 Захват лямбды — [this, DisplayOptionsProperty]
306 Объявляет — const FLoudnessMeterDisplayOptions* DisplayOptions = DisplayOptionsProperty->ContainerPtrToValuePtr<FLoudnessMeterDisplayOptions>(&GetLoudnessMeterSettings());
307 Возвращает DisplayOptions->bShowMeter
```

<a id="sym-100357"></a>

## UE::Audio::Insights::FOutputMeterDashboardViewFactory::InitLoudnessMeterWidgetView::__anon879ca5eb2a02

Plugins/AudioInsights/Source/AudioInsights/Private/Views/OutputMeterDashboardViewFactory.cpp, строка 311 · function

```
UE::Audio::Insights::FOutputMeterDashboardViewFactory::InitLoudnessMeterWidgetView::__anon879ca5eb2a02()
```

Лямбда AST · строки 311–318

```
310 Захват лямбды — [this, DisplayOptionsProperty, SaveSettings]
312 Объявляет — FLoudnessMeterDisplayOptions* DisplayOptions = DisplayOptionsProperty->ContainerPtrToValuePtr<FLoudnessMeterDisplayOptions>(&GetLoudnessMeterSettings());
313 Записывает в DisplayOptions->bShowMeter значение !DisplayOptions->bShowMeter
315 Вызывает SaveSettings()
317 Вызывает LoudnessMeterWidgetView.RefreshVisibleLoudnessMetrics()
```

<a id="sym-100358"></a>

## UE::Audio::Insights::FOutputMeterDashboardViewFactory::InitLoudnessMeterWidgetView::__anon879ca5eb2b02

Plugins/AudioInsights/Source/AudioInsights/Private/Views/OutputMeterDashboardViewFactory.cpp, строка 321 · function

```
UE::Audio::Insights::FOutputMeterDashboardViewFactory::InitLoudnessMeterWidgetView::__anon879ca5eb2b02()
```

Лямбда AST · строки 321–333

```
320 Захват лямбды — [this, DisplayOptionsProperty, SaveSettings]
322 Объявляет — FLoudnessMeterDisplayOptions* DisplayOptions = DisplayOptionsProperty->ContainerPtrToValuePtr<FLoudnessMeterDisplayOptions>(&GetLoudnessMeterSettings());
323 Записывает в DisplayOptions->bShowMeter значение !DisplayOptions->bShowMeter
325 Если (DisplayOptions->bShowMeter)
327   Записывает в DisplayOptions->bHoldMaxForMeter значение DisplayOptions->bHoldMaxForValue
330 Вызывает SaveSettings()
332 Вызывает LoudnessMeterWidgetView.RefreshVisibleLoudnessMetrics()
```

<a id="sym-100359"></a>

## UE::Audio::Insights::FOutputMeterDashboardViewFactory::InitLoudnessMeterWidgetView::__anon879ca5eb2c02

Plugins/AudioInsights/Source/AudioInsights/Private/Views/OutputMeterDashboardViewFactory.cpp, строка 337 · function

```
UE::Audio::Insights::FOutputMeterDashboardViewFactory::InitLoudnessMeterWidgetView::__anon879ca5eb2c02()
```

Лямбда AST · строки 337–340

```
336 Захват лямбды — [this, DisplayOptionsProperty]
338 Объявляет — const FLoudnessMeterDisplayOptions* DisplayOptions = DisplayOptionsProperty->ContainerPtrToValuePtr<FLoudnessMeterDisplayOptions>(&GetLoudnessMeterSettings());
339 Возвращает DisplayOptions->bHoldMaxForValue
```

<a id="sym-100360"></a>

## UE::Audio::Insights::FOutputMeterDashboardViewFactory::InitLoudnessMeterWidgetView::__anon879ca5eb2d02

Plugins/AudioInsights/Source/AudioInsights/Private/Views/OutputMeterDashboardViewFactory.cpp, строка 343 · function

```
UE::Audio::Insights::FOutputMeterDashboardViewFactory::InitLoudnessMeterWidgetView::__anon879ca5eb2d02()
```

Лямбда AST · строки 343–348

```
342 Захват лямбды — [this, DisplayOptionsProperty, SaveSettings]
344 Объявляет — FLoudnessMeterDisplayOptions* DisplayOptions = DisplayOptionsProperty->ContainerPtrToValuePtr<FLoudnessMeterDisplayOptions>(&GetLoudnessMeterSettings());
345 Записывает в DisplayOptions->bHoldMaxForValue значение !DisplayOptions->bHoldMaxForValue
347 Вызывает SaveSettings()
```

<a id="sym-100361"></a>

## UE::Audio::Insights::FOutputMeterDashboardViewFactory::InitLoudnessMeterWidgetView::__anon879ca5eb2e02

Plugins/AudioInsights/Source/AudioInsights/Private/Views/OutputMeterDashboardViewFactory.cpp, строка 352 · function

```
UE::Audio::Insights::FOutputMeterDashboardViewFactory::InitLoudnessMeterWidgetView::__anon879ca5eb2e02()
```

Лямбда AST · строки 352–355

```
351 Захват лямбды — [this, DisplayOptionsProperty]
353 Объявляет — const FLoudnessMeterDisplayOptions* DisplayOptions = DisplayOptionsProperty->ContainerPtrToValuePtr<FLoudnessMeterDisplayOptions>(&GetLoudnessMeterSettings());
354 Возвращает DisplayOptions->bHoldMaxForMeter
```

<a id="sym-100362"></a>

## UE::Audio::Insights::FOutputMeterDashboardViewFactory::InitLoudnessMeterWidgetView::__anon879ca5eb2f02

Plugins/AudioInsights/Source/AudioInsights/Private/Views/OutputMeterDashboardViewFactory.cpp, строка 358 · function

```
UE::Audio::Insights::FOutputMeterDashboardViewFactory::InitLoudnessMeterWidgetView::__anon879ca5eb2f02()
```

Лямбда AST · строки 358–363

```
357 Захват лямбды — [this, DisplayOptionsProperty, SaveSettings]
359 Объявляет — FLoudnessMeterDisplayOptions* DisplayOptions = DisplayOptionsProperty->ContainerPtrToValuePtr<FLoudnessMeterDisplayOptions>(&GetLoudnessMeterSettings());
360 Записывает в DisplayOptions->bHoldMaxForMeter значение !DisplayOptions->bHoldMaxForMeter
362 Вызывает SaveSettings()
```

<a id="sym-100363"></a>

## UE::Audio::Insights::FOutputMeterDashboardViewFactory::InitLoudnessMeterWidgetView::__anon879ca5eb3002

Plugins/AudioInsights/Source/AudioInsights/Private/Views/OutputMeterDashboardViewFactory.cpp, строка 367 · function

```
UE::Audio::Insights::FOutputMeterDashboardViewFactory::InitLoudnessMeterWidgetView::__anon879ca5eb3002()
```

Лямбда AST · строки 367–370

```
366 Захват лямбды — [this, DisplayOptionsProperty]
368 Объявляет — const FLoudnessMeterDisplayOptions* DisplayOptions = DisplayOptionsProperty->ContainerPtrToValuePtr<FLoudnessMeterDisplayOptions>(&GetLoudnessMeterSettings());
369 Возвращает DisplayOptions->Color
```

<a id="sym-100364"></a>

## UE::Audio::Insights::FOutputMeterDashboardViewFactory::InitLoudnessMeterWidgetView::__anon879ca5eb3102

Plugins/AudioInsights/Source/AudioInsights/Private/Views/OutputMeterDashboardViewFactory.cpp, строка 373 · function

```
UE::Audio::Insights::FOutputMeterDashboardViewFactory::InitLoudnessMeterWidgetView::__anon879ca5eb3102(FLinearColor NewColor)
```

Лямбда AST · строки 373–376

```
372 Захват лямбды — [this, DisplayOptionsProperty]
374 Объявляет — FLoudnessMeterDisplayOptions* DisplayOptions = DisplayOptionsProperty->ContainerPtrToValuePtr<FLoudnessMeterDisplayOptions>(&GetLoudnessMeterSettings());
375 Записывает в DisplayOptions->Color значение NewColor
```

<a id="sym-100365"></a>

## UE::Audio::Insights::FOutputMeterDashboardViewFactory::InitLoudnessMeterWidgetView::__anon879ca5eb3202

Plugins/AudioInsights/Source/AudioInsights/Private/Views/OutputMeterDashboardViewFactory.cpp, строка 379 · function

```
UE::Audio::Insights::FOutputMeterDashboardViewFactory::InitLoudnessMeterWidgetView::__anon879ca5eb3202(const TSharedRef<SWindow>& Window)
```

Лямбда AST · строки 379–381

```
378 Захват лямбды — [SaveSettings]
380 Вызывает SaveSettings()
```

<a id="sym-100366"></a>

## UE::Audio::Insights::FOutputMeterDashboardViewFactory::InitLoudnessMeterWidgetView::__anon879ca5eb3302

Plugins/AudioInsights/Source/AudioInsights/Private/Views/OutputMeterDashboardViewFactory.cpp, строка 384 · function

```
UE::Audio::Insights::FOutputMeterDashboardViewFactory::InitLoudnessMeterWidgetView::__anon879ca5eb3302()
```

Лямбда AST · строки 384–389

```
383 Захват лямбды — [this, DisplayOptionsProperty, SaveSettings, MetricName = LoudnessMetric.Name]
385 Объявляет — FLoudnessMeterDisplayOptions* DisplayOptions = DisplayOptionsProperty->ContainerPtrToValuePtr<FLoudnessMeterDisplayOptions>(&GetLoudnessMeterSettings());
386 Записывает в DisplayOptions->Color значение FLoudnessMeterWidgetView::GetDefaultMeterColor(MetricName)
388 Вызывает SaveSettings()
```

<a id="sym-100367"></a>

## UE::Audio::Insights::FOutputMeterDashboardViewFactory::MakeWidget

Plugins/AudioInsights/Source/AudioInsights/Private/Views/OutputMeterDashboardViewFactory.cpp, строка 404 · function

```
TSharedRef<SWidget> UE::Audio::Insights::FOutputMeterDashboardViewFactory::MakeWidget(TSharedRef<SDockTab> OwnerTab,const FSpawnTabArgs & SpawnTabArgs)
```

AST · строки 404–490

```
406 Если (!bIsLoudnessMeterInitialized)
408   Вызывает InitLoudnessMeterWidgetView()
409   Записывает в bIsLoudnessMeterInitialized значение true
412 Объявляет — TSharedRef<SWidget> Widget = SNew(SOverlay) + SOverlay::Slot() [ SNew(SColorBlock) .Color(FSlateStyle::Get().GetColor("AudioInsights.Analyzers.BackgroundColor")) ] + SOverlay::Slot() [ SAssignNew(ContentSplitter, SSplitter) .Orientation(Orient_Vertical) .ResizeMode(ESplitterResizeMode::Fill) .PhysicalSplitterHandleSize(4.0f) .HitDetectionSplitterHandleSize(6.0f) .OnSplitterFinishedResizing(this, &FOutputMeterDashboardViewFactory::OnSplitterFinishedResizing) + SSplitter::Slot() .Value(GetOutputMeterDashboardSettings().LoudnessMetersSlotSize) [ SNew(SExpandableArea) .HeaderContent() [ SNew(STextBlock) .Text(LOCTEXT("OutputMeter_LoudnessMetersHeader", "Loudness Meters")) ] .BodyContent() [ LoudnessMeterWidgetView.MakeWidget() ] .InitiallyCollapsed(GetOutputMeterDashboardSettings().bLoudnessMetersCollapsed) .OnAreaExpansionChanged(this, &FOutputMeterDashboardViewFactory::OnLoudnessMeterExpansionChanged) ] + SSplitter::Slot() .Value(GetOutputMeterDashboardSettings().RMSMeterSlotSize) [ SNew(SExpandableArea) .HeaderContent() [ SNew(STextBlock) .Text(LOCTEXT("OutputMeter_RMSMeterHeader", "RMS Meter")) ] .BodyContent() [ SNew(SVerticalBox) + SVerticalBox::Slot() .FillHeight(1.0f) .HAlign(HAlign_Center) .VAlign(VAlign_Fill) [ SNew(SAudioMeterWidget) .Orientation(EOrientation::Orient_Vertical) .BackgroundColor(FLinearColor::Transparent) .MeterBackgroundColor(FAudioMeterDefaultColorWidgetStyle::GetDefault().MeterBackgroundColor) .MeterValueColor(FAudioMeterDefaultColorWidgetStyle::GetDefault().MeterValueColor) .MeterPeakColor(FAudioMeterDefaultColorWidgetStyle::GetDefault().MeterPeakColor) .MeterClippingColor(FAudioMeterDefaultColorWidgetStyle::GetDefault().MeterClippingColor) .MeterScaleColor(FAudioMeterDefaultColorWidgetStyle::GetDefault().MeterScaleColor) .MeterScaleLabelColor(FAudioMeterDefaultColorWidgetStyle::GetDefault().MeterScaleLabelColor) .MeterChannelInfo(TAttribute<TArray<FAudioMeterChannelInfo>>::CreateSP(this, &FOutputMeterDashboardViewFactory::GetAudioMeterChannelInfo)) ] ] .InitiallyCollapsed(GetOutputMeterDashboardSettings().bRMSMeterCollapsed) .OnAreaExpansionChanged(this, &FOutputMeterDashboardViewFactory::OnChannelMeterExpansionChanged) ] ];
477 Объявляет — const FOutputMeterDashboardSettings& OutputMeterDashboardSettings = GetOutputMeterDashboardSettings();
479 Если (OutputMeterDashboardSettings.bLoudnessMetersCollapsed)
481   Вызывает ContentSplitter->SlotAt(0).SetSizingRule(SSplitter::SizeToContent)
484 Если (OutputMeterDashboardSettings.bRMSMeterCollapsed)
486   Вызывает ContentSplitter->SlotAt(1).SetSizingRule(SSplitter::SizeToContent)
489 Возвращает Widget
```

<a id="sym-100368"></a>

## UE::Audio::Insights::FOutputMeterDashboardViewFactory::UpdateDataViewEntries

Plugins/AudioInsights/Source/AudioInsights/Private/Views/OutputMeterDashboardViewFactory.cpp, строка 492 · function

```
void UE::Audio::Insights::FOutputMeterDashboardViewFactory::UpdateDataViewEntries()
```

AST · строки 492–516

```
494 Объявляет — const TSharedPtr<const FOutputMeterTraceProvider> Provider = FindProvider<const FOutputMeterTraceProvider>();
495 Если (Provider.IsValid())
497   Если (const FOutputMeterTraceProvider::FDeviceData* DeviceData = Provider->FindFilteredDeviceData())
499     Вызывает DataViewEntries.Reset()
501     Объявляет — auto TransformEntry = [](const typename FOutputMeterTraceProvider::FEntryPair& Pair) { return StaticCastSharedPtr<IDashboardDataViewEntry>(Pair.Value); };
506     Вызывает Algo::Transform(*DeviceData, DataViewEntries, TransformEntry)
508   Иначе
510     Если (!DataViewEntries.IsEmpty())
512       Вызывает DataViewEntries.Empty()
```

<a id="sym-100369"></a>

## UE::Audio::Insights::FOutputMeterDashboardViewFactory::UpdateDataViewEntries::__anon879ca5eb3402

Plugins/AudioInsights/Source/AudioInsights/Private/Views/OutputMeterDashboardViewFactory.cpp, строка 502 · function

```
UE::Audio::Insights::FOutputMeterDashboardViewFactory::UpdateDataViewEntries::__anon879ca5eb3402(const typename FOutputMeterTraceProvider::FEntryPair& Pair)
```

Лямбда AST · строки 502–504

```
501 Захват лямбды — []
503 Возвращает StaticCastSharedPtr<IDashboardDataViewEntry>(Pair.Value)
```

<a id="sym-100370"></a>

## UE::Audio::Insights::FOutputMeterDashboardViewFactory::UpdateAudioMeterInfo

Plugins/AudioInsights/Source/AudioInsights/Private/Views/OutputMeterDashboardViewFactory.cpp, строка 518 · function

```
void UE::Audio::Insights::FOutputMeterDashboardViewFactory::UpdateAudioMeterInfo()
```

AST · строки 518–544

```
520 Если (SubmixProvider.IsValid())
522   Объявляет — const uint64 LastUpdateId = SubmixProvider->GetLastUpdateId();
524   Если (ProcessedUpdateId != LastUpdateId)
526     Если (const FSubmixTraceProvider::FDeviceData* DeviceData = SubmixProvider->FindFilteredDeviceData())
529       Объявляет — const auto IsMainSubmixEntryPair = [](const FSubmixTraceProvider::FEntryPair& EntryPair) { return EntryPair.Value->IsMainSubmix(); };
531       Объявляет — const FSubmixTraceProvider::FEntryPair* MainSubmixEntryPair = Algo::FindByPredicate(*DeviceData, IsMainSubmixEntryPair);
533       Объявляет — TSharedPtr<FSubmixDashboardEntry> MainSubmixDashboardEntry = MainSubmixEntryPair ? MainSubmixEntryPair->Value : nullptr;
535       Если (MainSubmixDashboardEntry.IsValid() && AudioMeterInfo.IsValid())
537         Записывает в *AudioMeterInfo значение MainSubmixDashboardEntry->AudioMeterInfo.Get()
541     Записывает в ProcessedUpdateId значение LastUpdateId
```

<a id="sym-100371"></a>

## UE::Audio::Insights::FOutputMeterDashboardViewFactory::UpdateAudioMeterInfo::__anon879ca5eb3502

Plugins/AudioInsights/Source/AudioInsights/Private/Views/OutputMeterDashboardViewFactory.cpp, строка 529 · function

```
UE::Audio::Insights::FOutputMeterDashboardViewFactory::UpdateAudioMeterInfo::__anon879ca5eb3502(const FSubmixTraceProvider::FEntryPair& EntryPair)
```

Лямбда AST · строки 529–529

```
529 Захват лямбды — []
529 Возвращает EntryPair.Value->IsMainSubmix()
```

<a id="sym-100372"></a>

## UE::Audio::Insights::FOutputMeterDashboardViewFactory::UpdateLoudnessValues

Plugins/AudioInsights/Source/AudioInsights/Private/Views/OutputMeterDashboardViewFactory.cpp, строка 546 · function

```
void UE::Audio::Insights::FOutputMeterDashboardViewFactory::UpdateLoudnessValues()
```

AST · строки 546–600

```
548 Если (!DataViewEntries.IsEmpty())
550   Объявляет — const FOutputMeterDashboardEntry& OutputMeterEntry = FOutputMeterDashboardViewFactoryPrivate::CastEntry(*DataViewEntries[0].Get());
552   Ветка препроцессора — #if WITH_EDITOR
554     Если (LastSeenDeviceId != INDEX_NONE && OutputMeterEntry.DeviceId != LastSeenDeviceId)
556       Записывает в AnalysisStartTimestamp значение 0.0
557       Записывает в LatestTimestamp значение 0.0
559       Записывает в LoudnessMeterResults значение FLoudnessMeterResults()
560       Записывает в LoudnessMeterMaxResults значение FLoudnessMeterMaxResults()
563     Записывает в LastSeenDeviceId значение OutputMeterEntry.DeviceId
566   Если (AnalysisStartTimestamp == 0.0 && OutputMeterEntry.Timestamp > 0.0)
568     Записывает в AnalysisStartTimestamp значение OutputMeterEntry.Timestamp
571   Записывает в LatestTimestamp значение OutputMeterEntry.Timestamp
573   Записывает в LoudnessMeterResults.LongTermLoudness значение OutputMeterEntry.LongTermLoudness
574   Записывает в LoudnessMeterResults.ShortTermLoudness значение OutputMeterEntry.ShortTermLoudness
575   Записывает в LoudnessMeterResults.MomentaryLoudness значение OutputMeterEntry.MomentaryLoudness
576   Записывает в LoudnessMeterResults.LoudnessRangeLowerBound значение OutputMeterEntry.LoudnessRangeLowerBound
577   Записывает в LoudnessMeterResults.LoudnessRangeUpperBound значение OutputMeterEntry.LoudnessRangeUpperBound
578   Записывает в LoudnessMeterResults.TruePeakDb значение OutputMeterEntry.TruePeakMaxValueDb
580   Записывает в LoudnessMeterMaxResults.ShortTermLoudness значение FMath::Max<float>(LoudnessMeterMaxResults.ShortTermLoudness, LoudnessMeterResults.ShortTermLoudness)
581   Записывает в LoudnessMeterMaxResults.MomentaryLoudness значение FMath::Max<float>(LoudnessMeterMaxResults.MomentaryLoudness, LoudnessMeterResults.MomentaryLoudness)
582   Записывает в LoudnessMeterMaxResults.TruePeakDb значение FMath::Max<float>(LoudnessMeterMaxResults.TruePeakDb, LoudnessMeterResults.TruePeakDb)
584   Записывает в bWasReceivingData значение true
586 Иначе
586   Если (bWasReceivingData)
589     Записывает в AnalysisStartTimestamp значение 0.0
590     Записывает в LatestTimestamp значение 0.0
591     Ветка препроцессора — #if WITH_EDITOR
592       Записывает в LastSeenDeviceId значение INDEX_NONE
595     Записывает в LoudnessMeterResults значение FLoudnessMeterResults()
596     Записывает в LoudnessMeterMaxResults значение FLoudnessMeterMaxResults()
598     Записывает в bWasReceivingData значение false
```

<a id="sym-100373"></a>

## UE::Audio::Insights::FOutputMeterDashboardViewFactory::ProcessEntries

Plugins/AudioInsights/Source/AudioInsights/Private/Views/OutputMeterDashboardViewFactory.cpp, строка 602 · function

```
void UE::Audio::Insights::FOutputMeterDashboardViewFactory::ProcessEntries(FTraceDashboardViewFactoryBase::EProcessReason Reason)
```

AST · строки 602–610

```
604 Вызывает UpdateDataViewEntries()
606 Вызывает UpdateAudioMeterInfo()
607 Вызывает UpdateLoudnessValues()
609 Вызывает LoudnessMeterWidgetView.RefreshVisibleLoudnessMetrics()
```

<a id="sym-100374"></a>

## UE::Audio::Insights::FOutputMeterDashboardViewFactory::GetAudioMeterChannelInfo

Plugins/AudioInsights/Source/AudioInsights/Private/Views/OutputMeterDashboardViewFactory.cpp, строка 612 · function

```
TArray<FAudioMeterChannelInfo> UE::Audio::Insights::FOutputMeterDashboardViewFactory::GetAudioMeterChannelInfo() const
```

AST · строки 612–637

```
614 Объявляет — TArray<FAudioMeterChannelInfo> MeterChannelInfo;
616 Если (AudioMeterInfo.IsValid())
618   Если (!AudioMeterInfo->EnvelopeValues.IsEmpty())
620     Вызывает MeterChannelInfo.Reserve(AudioMeterInfo->EnvelopeValues.Num())
621     Перебор — for (const float EnvelopeValue : AudioMeterInfo->EnvelopeValues)
623       Вызывает MeterChannelInfo.Emplace(::Audio::ConvertToDecibels(EnvelopeValue), MIN_VOLUME_DECIBELS, MIN_VOLUME_DECIBELS)
626   Иначе
628     Вызывает MeterChannelInfo.Reserve(AudioMeterInfo->NumChannels)
629     Цикл с условием — while (MeterChannelInfo.Num() < AudioMeterInfo->NumChannels)
631       Вызывает MeterChannelInfo.Emplace(MIN_VOLUME_DECIBELS, MIN_VOLUME_DECIBELS, MIN_VOLUME_DECIBELS)
636 Возвращает MeterChannelInfo
```

<a id="sym-100375"></a>

## UE::Audio::Insights::FOutputMeterDashboardViewFactory::GetAnalysisTime

Plugins/AudioInsights/Source/AudioInsights/Private/Views/OutputMeterDashboardViewFactory.cpp, строка 639 · function

```
FTimespan UE::Audio::Insights::FOutputMeterDashboardViewFactory::GetAnalysisTime() const
```

AST · строки 639–647

```
641 Если (AnalysisStartTimestamp > 0.0 && LatestTimestamp > AnalysisStartTimestamp)
643   Возвращает FTimespan::FromSeconds(LatestTimestamp - AnalysisStartTimestamp)
646 Возвращает FTimespan::Zero()
```

<a id="sym-100376"></a>

## UE::Audio::Insights::FOutputMeterDashboardViewFactory::HandleResetButtonClicked

Plugins/AudioInsights/Source/AudioInsights/Private/Views/OutputMeterDashboardViewFactory.cpp, строка 649 · function

```
FReply UE::Audio::Insights::FOutputMeterDashboardViewFactory::HandleResetButtonClicked()
```

AST · строки 649–664

```
651 Записывает в LoudnessMeterResults значение FLoudnessMeterResults()
652 Записывает в LoudnessMeterMaxResults значение FLoudnessMeterMaxResults()
654 Записывает в AnalysisStartTimestamp значение 0.0
655 Записывает в LatestTimestamp значение 0.0
657 Объявляет — const ::Audio::FDeviceId DeviceId = FAudioInsightsModule::GetChecked().GetDeviceId();
658 Объявляет — const FString ResetMainSubmixAnalyzersStr = FString::Printf(TEXT("au.ResetMainSubmixAnalyzers_AD%d"), DeviceId);
660 Объявляет — IAudioInsightsTraceModule& AudioInsightsTraceModule = IAudioInsightsModule::GetChecked().GetTraceModule();
661 Вызывает AudioInsightsTraceModule.ExecuteConsoleCommand(ResetMainSubmixAnalyzersStr)
663 Возвращает FReply::Handled()
```

<a id="sym-100377"></a>

## UE::Audio::Insights::FOutputMeterDashboardViewFactory::OnLoudnessMeterExpansionChanged

Plugins/AudioInsights/Source/AudioInsights/Private/Views/OutputMeterDashboardViewFactory.cpp, строка 666 · function

```
void UE::Audio::Insights::FOutputMeterDashboardViewFactory::OnLoudnessMeterExpansionChanged(const bool bIsExpanded)
```

AST · строки 666–689

```
668 Если (!ContentSplitter.IsValid())
670   Завершает вызов без значения
673 Объявляет — FOutputMeterDashboardSettings& OutputMeterDashboardSettings = GetOutputMeterDashboardSettings();
675 Записывает в OutputMeterDashboardSettings.bLoudnessMetersCollapsed значение !bIsExpanded
677 Если (bIsExpanded)
679   Вызывает ContentSplitter->SlotAt(0).SetSizingRule(SSplitter::FractionOfParent)
680   Вызывает ContentSplitter->SlotAt(0).SetSizeValue(OutputMeterDashboardSettings.LoudnessMetersSlotSize)
682 Иначе
684   Записывает в OutputMeterDashboardSettings.LoudnessMetersSlotSize значение ContentSplitter->SlotAt(0).GetSizeValue()
685   Вызывает ContentSplitter->SlotAt(0).SetSizingRule(SSplitter::SizeToContent)
688 Вызывает SaveOutputMeterDashboardSettings()
```

<a id="sym-100378"></a>

## UE::Audio::Insights::FOutputMeterDashboardViewFactory::OnChannelMeterExpansionChanged

Plugins/AudioInsights/Source/AudioInsights/Private/Views/OutputMeterDashboardViewFactory.cpp, строка 691 · function

```
void UE::Audio::Insights::FOutputMeterDashboardViewFactory::OnChannelMeterExpansionChanged(const bool bIsExpanded)
```

AST · строки 691–714

```
693 Если (!ContentSplitter.IsValid())
695   Завершает вызов без значения
698 Объявляет — FOutputMeterDashboardSettings& OutputMeterDashboardSettings = GetOutputMeterDashboardSettings();
700 Записывает в OutputMeterDashboardSettings.bRMSMeterCollapsed значение !bIsExpanded
702 Если (bIsExpanded)
704   Вызывает ContentSplitter->SlotAt(1).SetSizingRule(SSplitter::FractionOfParent)
705   Вызывает ContentSplitter->SlotAt(1).SetSizeValue(OutputMeterDashboardSettings.RMSMeterSlotSize)
707 Иначе
709   Записывает в OutputMeterDashboardSettings.RMSMeterSlotSize значение ContentSplitter->SlotAt(1).GetSizeValue()
710   Вызывает ContentSplitter->SlotAt(1).SetSizingRule(SSplitter::SizeToContent)
713 Вызывает SaveOutputMeterDashboardSettings()
```

<a id="sym-100379"></a>

## UE::Audio::Insights::FOutputMeterDashboardViewFactory::OnSplitterFinishedResizing

Plugins/AudioInsights/Source/AudioInsights/Private/Views/OutputMeterDashboardViewFactory.cpp, строка 716 · function

```
void UE::Audio::Insights::FOutputMeterDashboardViewFactory::OnSplitterFinishedResizing()
```

AST · строки 716–736

```
718 Если (!ContentSplitter.IsValid())
720   Завершает вызов без значения
723 Объявляет — FOutputMeterDashboardSettings& OutputMeterDashboardSettings = GetOutputMeterDashboardSettings();
725 Если (!OutputMeterDashboardSettings.bLoudnessMetersCollapsed)
727   Записывает в OutputMeterDashboardSettings.LoudnessMetersSlotSize значение ContentSplitter->SlotAt(0).GetSizeValue()
730 Если (!OutputMeterDashboardSettings.bRMSMeterCollapsed)
732   Записывает в OutputMeterDashboardSettings.RMSMeterSlotSize значение ContentSplitter->SlotAt(1).GetSizeValue()
735 Вызывает SaveOutputMeterDashboardSettings()
```

<a id="sym-100380"></a>

## SAudioCurveView::Construct

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SAudioCurveView.cpp, строка 17 · function

```
void SAudioCurveView::Construct(const SAudioCurveView::FArguments & InArgs)
```

AST · строки 17–40

```
20 Записывает в ViewRange значение InArgs._ViewRange
21 Записывает в AutoRangeYAxis значение InArgs._AutoRangeYAxis
22 Записывает в GridLineColor значение InArgs._GridLineColor
23 Записывает в AxesLabelColor значение InArgs._AxesLabelColor
24 Записывает в YMargin значение FMath::Clamp(InArgs._YMargin.Get(), 0.0f, 0.5f)
25 Записывает в HorizontalAxisIncrement значение InArgs._HorizontalAxisIncrement
26 Записывает в DesiredSize значение InArgs._DesiredSize
27 Записывает в AdditionalToolTipText значение InArgs._AdditionalToolTipText
28 Записывает в YDataRange значение FFloatInterval(0.0f, 1.0f)
29 Записывает в NumHorizontalGridLines значение 10
30 Записывает в OnScrubPositionChanged значение InArgs._OnScrubPositionChanged
31 Записывает в OnKeyDownHandler значение InArgs._OnKeyDown
34 Записывает в Clipping значение EWidgetClipping::ClipToBounds
35 Записывает в XValueFormattingOptions.MaximumFractionalDigits значение 3
36 Записывает в LineDrawEffects значение ESlateDrawEffect::NoPixelSnapping
37 Записывает в LabelFont значение FCoreStyle::GetDefaultFontStyle("Bold", 7)
39 Вызывает SetToolTip(CreateCurveTooltip())
```

<a id="sym-100381"></a>

## SAudioCurveView::OnPaint

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SAudioCurveView.cpp, строка 42 · function

```
int32 SAudioCurveView::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 42–47

```
44 Объявляет — int32 NewLayer = PaintCurves( AllottedGeometry, MyCullingRect, OutDrawElements, LayerId, InWidgetStyle, bParentEnabled );
46 Возвращает FMath::Max( NewLayer, SCompoundWidget::OnPaint(Args, AllottedGeometry, MyCullingRect, OutDrawElements, NewLayer, InWidgetStyle, ShouldBeEnabled( bParentEnabled ) ) )
```

<a id="sym-100382"></a>

## SAudioCurveView::OnPreviewMouseButtonDown

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SAudioCurveView.cpp, строка 49 · function

```
FReply SAudioCurveView::OnPreviewMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 49–59

```
51 Если (MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton)
53   Записывает в bIsMouseDragging значение true
56 Вызывает BroadcastScrubPosition()
58 Возвращает bIsMouseDragging ? FReply::Handled() : FReply::Unhandled()
```

<a id="sym-100383"></a>

## SAudioCurveView::OnMouseMove

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SAudioCurveView.cpp, строка 61 · function

```
FReply SAudioCurveView::OnMouseMove(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

AST · строки 61–67

```
63 Вызывает UpdateCurveToolTip(InMyGeometry, InMouseEvent)
64 Вызывает BroadcastScrubPosition()
66 Возвращает FReply::Handled()
```

<a id="sym-100384"></a>

## SAudioCurveView::OnMouseButtonUp

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SAudioCurveView.cpp, строка 69 · function

```
FReply SAudioCurveView::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 69–80

```
71 Вызывает BroadcastScrubPosition()
73 Если (MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton)
75   Записывает в bIsMouseDragging значение false
76   Возвращает FReply::Handled()
79 Возвращает FReply::Unhandled()
```

<a id="sym-100385"></a>

## SAudioCurveView::OnMouseLeave

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SAudioCurveView.cpp, строка 82 · function

```
void SAudioCurveView::OnMouseLeave(const FPointerEvent & MouseEvent)
```

AST · строки 82–86

```
84 Вызывает CrosshairPosition.Reset()
85 Записывает в bIsMouseDragging значение false
```

<a id="sym-100386"></a>

## SAudioCurveView::OnPreviewKeyDown

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SAudioCurveView.cpp, строка 88 · function

```
FReply SAudioCurveView::OnPreviewKeyDown(const FGeometry & Geometry,const FKeyEvent & KeyEvent)
```

AST · строки 88–96

```
90 Если (OnKeyDownHandler.IsBound())
92   Возвращает OnKeyDownHandler.Execute(Geometry, KeyEvent)
95 Возвращает SCompoundWidget::OnPreviewKeyDown(Geometry, KeyEvent)
```

<a id="sym-100387"></a>

## SAudioCurveView::CreateCurveTooltip

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SAudioCurveView.cpp, строка 98 · function

```
TSharedRef<SToolTip> SAudioCurveView::CreateCurveTooltip()
```

AST · строки 98–138

```
100 Возвращает SNew(SToolTip) .Visibility_Lambda([this]() { return MetadataPerCurve == nullptr ? EVisibility::Collapsed : EVisibility::Visible; }) .BorderImage(FCoreStyle::Get().GetBrush("ToolTip.BrightBackground")) [ SNew(SVerticalBox) + SVerticalBox::Slot() [ SNew(STextBlock) .Text(this, &SAudioCurveView::GetCurveToolTipDisplayNameText) .Font(FCoreStyle::Get().GetFontStyle("ToolTip.LargerFont")) .ColorAndOpacity(FLinearColor::Black) ] + SVerticalBox::Slot() [ SNew(STextBlock) .Text(this, &SAudioCurveView::GetCurveToolTipXValueText) .Font(FCoreStyle::Get().GetFontStyle("ToolTip.LargerFont")) .ColorAndOpacity(FLinearColor::Black) ] + SVerticalBox::Slot() [ SNew(STextBlock) .Text(this, &SAudioCurveView::GetCurveToolTipYValueText) .Font(FCoreStyle::Get().GetFontStyle("ToolTip.LargerFont")) .ColorAndOpacity(FLinearColor::Black) ] + SVerticalBox::Slot() [ SNew(STextBlock) .Text(AdditionalToolTipText) .Font(FCoreStyle::Get().GetFontStyle("ToolTip.LargerFont")) .ColorAndOpacity(FLinearColor::Black) .Visibility_Lambda([this]() { return AdditionalToolTipText.IsSet() && !AdditionalToolTipText.Get().IsEmpty() ? EVisibility::Visible : EVisibility::Collapsed; }) ] ]
```

<a id="sym-100388"></a>

## SAudioCurveView::CreateCurveTooltip::__anon667934c70102

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SAudioCurveView.cpp, строка 102 · function

```
SAudioCurveView::CreateCurveTooltip::__anon667934c70102()
```

Лямбда AST · строки 102–104

```
101 Захват лямбды — [this]
103 Возвращает MetadataPerCurve == nullptr ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-100389"></a>

## SAudioCurveView::CreateCurveTooltip::__anon667934c70202

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SAudioCurveView.cpp, строка 135 · function

```
SAudioCurveView::CreateCurveTooltip::__anon667934c70202()
```

Лямбда AST · строки 135–135

```
135 Захват лямбды — [this]
135 Возвращает AdditionalToolTipText.IsSet() && !AdditionalToolTipText.Get().IsEmpty() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-100390"></a>

## SAudioCurveView::BroadcastScrubPosition

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SAudioCurveView.cpp, строка 140 · function

```
void SAudioCurveView::BroadcastScrubPosition()
```

AST · строки 140–147

```
142 Если (bIsMouseDragging && OnScrubPositionChanged.IsBound() && CrosshairPosition.IsSet())
144   Объявляет — const FCurvePoint CrosshairPoint = CrosshairPosition.GetValue();
145   Вызывает OnScrubPositionChanged.Execute(CrosshairPoint.Key, CrosshairPoint.Value)
```

<a id="sym-100391"></a>

## SAudioCurveView::UpdateCurveToolTip

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SAudioCurveView.cpp, строка 149 · function

```
void SAudioCurveView::UpdateCurveToolTip(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

AST · строки 149–239

```
151 Если (!InMyGeometry.IsUnderLocation(InMouseEvent.GetScreenSpacePosition()) || !MetadataPerCurve.IsValid())
153   Вызывает CrosshairPosition.Reset()
154   Завершает вызов без значения
157 Если (!PointDataPerCurve.IsValid())
159   Завершает вызов без значения
163 Объявляет — const FVector2f HitPosition = InMyGeometry.AbsoluteToLocal(InMouseEvent.GetScreenSpacePosition());
166 Объявляет — const SSimpleTimeSlider::FScrubRangeToScreen RangeToScreen(ViewRange.Get(), InMyGeometry.GetLocalSize());
169 Объявляет — const double TargetX = RangeToScreen.LocalXToInput(HitPosition.X);
172 Объявляет — uint64 ClosestCurveId = INDEX_NONE;
173 Объявляет — FCurvePoint ClosestPoint;
174 Объявляет — float ClosestDistance = TNumericLimits<float>::Max();
175 Объявляет — float ThickestPlot = 0.0f;
177 Перебор — for (const auto& [CurveId, CurveMetadata] : *MetadataPerCurve)
179   Если (CurveMetadata.CurveColor.A == 0.0f || CurveMetadata.PlotThickness < ThickestPlot)
181     Переходит к следующей итерации — continue;
184   Объявляет — const TArray<FCurvePoint>* CurvePoints = PointDataPerCurve->Find(CurveId);
185   Если (CurvePoints == nullptr)
187     Переходит к следующей итерации — continue;
190   Объявляет — const int32 NumPoints = CurvePoints->Num();
191   Если (NumPoints > 0)
193     Цикл — for (int32 i = 1; i < NumPoints; ++i)
195       Объявляет — const FCurvePoint& Point1 = (*CurvePoints)[i - 1];
196       Объявляет — const FCurvePoint& Point2 = (*CurvePoints)[i];
199       Если (Point1.Key <= TargetX && Point2.Key >= TargetX)
202         Объявляет — const float Delta1 = abs(TargetX - Point1.Key);
203         Объявляет — const float Delta2 = abs(TargetX - Point2.Key);
204         Объявляет — const FCurvePoint& TargetPoint = Delta1 < Delta2 ? Point1 : Point2;
207         Объявляет — const FVector2f LocalSize = InMyGeometry.GetLocalSize();
208         Объявляет — const float WidgetSpaceY = ValueToLocalY(LocalSize, TargetPoint.Value);
211         Объявляет — const float Distance = FVector2f::Distance(HitPosition, FVector2f(RangeToScreen.InputToLocalX(TargetPoint.Key), WidgetSpaceY));
213         Если (Distance < ClosestDistance || CurveMetadata.PlotThickness > ThickestPlot)
215           Записывает в ClosestDistance значение Distance
216           Записывает в ClosestCurveId значение CurveId
217           Записывает в ClosestPoint значение TargetPoint
218           Записывает в ThickestPlot значение CurveMetadata.PlotThickness
220         Выходит из ближайшего цикла или switch — break;
227 Если (ClosestCurveId != INDEX_NONE)
229   Записывает в CurveToolTipXValueText значение FText::Format(LOCTEXT("CurveToolTipValueXFormat", "X: {0}"), FText::AsNumber(ClosestPoint.Key, &XValueFormattingOptions))
230   Записывает в CurveToolTipYValueText значение FText::Format(LOCTEXT("CurveToolTipValueYFormat", "Y: {0}"), FText::AsNumber(ClosestPoint.Value, &YValueFormattingOptions))
231   Записывает в CurveToolTipDisplayNameText значение MetadataPerCurve->Find(ClosestCurveId)->DisplayName
233   Записывает в CrosshairPosition значение ClosestPoint
235 Иначе
237   Вызывает CrosshairPosition.Reset()
```

<a id="sym-100392"></a>

## SAudioCurveView::ComputeDesiredSize

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SAudioCurveView.cpp, строка 241 · function

```
FVector2D SAudioCurveView::ComputeDesiredSize(float) const
```

Возвращает результат DesiredSize.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 241–244

```
243 Возвращает DesiredSize.Get()
```

<a id="sym-100393"></a>

## SAudioCurveView::UpdateYDataRange

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SAudioCurveView.cpp, строка 246 · function

```
void SAudioCurveView::UpdateYDataRange()
```

AST · строки 246–277

```
248 Объявляет — const static auto FCurvePointCompare = [](const FCurvePoint& A, const FCurvePoint& B) { return A.Value < B.Value; };
253 Объявляет — float MinValue = TNumericLimits<float>::Max();
254 Объявляет — float MaxValue = TNumericLimits<float>::Lowest();
255 Цикл — for (auto Iter = PointDataPerCurve->CreateConstIterator(); Iter; ++Iter)
257   Объявляет — const TArray<FCurvePoint>& CurvePoints = Iter->Value;
258   Если (CurvePoints.IsEmpty())
260     Переходит к следующей итерации — continue;
262   Объявляет — const FCurvePoint* MinPoint = Algo::MinElement(CurvePoints, FCurvePointCompare);
263   Объявляет — const FCurvePoint* MaxPoint = Algo::MaxElement(CurvePoints, FCurvePointCompare);
264   Записывает в MinValue значение MinPoint ? FMath::Min(MinValue, MinPoint->Value) : 0.0f
265   Записывает в MaxValue значение MaxPoint ? FMath::Max(MaxValue, MaxPoint->Value) : 1.0f
268 Если (MinValue < TNumericLimits<float>::Max())
270   Записывает в YDataRange.Min значение MinValue
273 Если (MaxValue > TNumericLimits<float>::Lowest())
275   Записывает в YDataRange.Max значение MaxValue
```

<a id="sym-100394"></a>

## SAudioCurveView::UpdateYDataRange::__anon667934c70302

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SAudioCurveView.cpp, строка 249 · function

```
SAudioCurveView::UpdateYDataRange::__anon667934c70302(const FCurvePoint& A, const FCurvePoint& B)
```

Лямбда AST · строки 249–251

```
248 Захват лямбды — []
250 Возвращает A.Value < B.Value
```

<a id="sym-100395"></a>

## SAudioCurveView::UpdateYDataRangeFromTimestampRange

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SAudioCurveView.cpp, строка 280 · function

```
void SAudioCurveView::UpdateYDataRangeFromTimestampRange(const double InLowerBoundTimestamp,const double InUpperBoundTimestamp)
```

AST · строки 280–334

```
282 Объявляет — const static auto FCurvePointCompare = [](const FCurvePoint& A, const FCurvePoint& B) { return A.Value < B.Value; };
287 Объявляет — float MinValue = TNumericLimits<float>::Max();
288 Объявляет — float MaxValue = TNumericLimits<float>::Lowest();
290 Если (PointDataPerCurve.IsValid())
292   Перебор — for (const auto& [CurveId, CurvePoints] : *PointDataPerCurve)
294     Если (!CurvePoints.IsEmpty())
296       Объявляет — const int32 FoundLowerIndex = CurvePoints.IndexOfByPredicate([&InLowerBoundTimestamp](const FCurvePoint& InDataPoint) { return InDataPoint.Key >= InLowerBoundTimestamp; });
301       Объявляет — const int32 FoundUpperIndex = CurvePoints.IndexOfByPredicate([&InUpperBoundTimestamp](const FCurvePoint& InDataPoint) { return InDataPoint.Key >= InUpperBoundTimestamp; });
306       Если (FoundLowerIndex != INDEX_NONE && FoundUpperIndex != INDEX_NONE && FoundLowerIndex != FoundUpperIndex)
308         Объявляет — const TArrayView<const FCurvePoint> CurvePointsArrayView = MakeArrayView(CurvePoints.GetData() + FoundLowerIndex, FoundUpperIndex - FoundLowerIndex);
310         Объявляет — const FCurvePoint* MinPoint = Algo::MinElement(CurvePointsArrayView, FCurvePointCompare);
311         Объявляет — const FCurvePoint* MaxPoint = Algo::MaxElement(CurvePointsArrayView, FCurvePointCompare);
312         Записывает в MinValue значение MinPoint ? FMath::Min(MinValue, MinPoint->Value) : 0.0f
313         Записывает в MaxValue значение MaxPoint ? FMath::Max(MaxValue, MaxPoint->Value) : 1.0f
320 Объявляет — constexpr float Epsilon = 0.001f;
322 Если (MinValue == TNumericLimits<float>::Max())
324   Записывает в MinValue значение 0.0f
327 Если (MaxValue == TNumericLimits<float>::Lowest() || FMath::Abs(MaxValue - MinValue) < Epsilon)
329   Записывает в MaxValue значение MinValue + Epsilon
332 Записывает в YDataRange.Min значение MinValue
333 Записывает в YDataRange.Max значение MaxValue
```

<a id="sym-100396"></a>

## SAudioCurveView::UpdateYDataRangeFromTimestampRange::__anon667934c70402

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SAudioCurveView.cpp, строка 283 · function

```
SAudioCurveView::UpdateYDataRangeFromTimestampRange::__anon667934c70402(const FCurvePoint& A, const FCurvePoint& B)
```

Лямбда AST · строки 283–285

```
282 Захват лямбды — []
284 Возвращает A.Value < B.Value
```

<a id="sym-100397"></a>

## SAudioCurveView::UpdateYDataRangeFromTimestampRange::__anon667934c70502

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SAudioCurveView.cpp, строка 297 · function

```
SAudioCurveView::UpdateYDataRangeFromTimestampRange::__anon667934c70502(const FCurvePoint& InDataPoint)
```

Лямбда AST · строки 297–299

```
296 Захват лямбды — [&InLowerBoundTimestamp]
298 Возвращает InDataPoint.Key >= InLowerBoundTimestamp
```

<a id="sym-100398"></a>

## SAudioCurveView::UpdateYDataRangeFromTimestampRange::__anon667934c70602

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SAudioCurveView.cpp, строка 302 · function

```
SAudioCurveView::UpdateYDataRangeFromTimestampRange::__anon667934c70602(const FCurvePoint& InDataPoint)
```

Лямбда AST · строки 302–304

```
301 Захват лямбды — [&InUpperBoundTimestamp]
303 Возвращает InDataPoint.Key >= InUpperBoundTimestamp
```

<a id="sym-100399"></a>

## SAudioCurveView::SetCurvesPointData

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SAudioCurveView.cpp, строка 337 · function

```
void SAudioCurveView::SetCurvesPointData(TSharedPtr<TMap<uint64,TArray<FCurvePoint>>> InPointDataPerCurve)
```

AST · строки 337–345

```
339 Записывает в PointDataPerCurve значение InPointDataPerCurve
341 Если (PointDataPerCurve.IsValid() && AutoRangeYAxis.Get())
343   Вызывает UpdateYDataRange()
```

<a id="sym-100400"></a>

## SAudioCurveView::SetCurvesMetadata

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SAudioCurveView.cpp, строка 347 · function

```
void SAudioCurveView::SetCurvesMetadata(TSharedPtr<TMap<uint64,FCurveMetadata>> InMetadataPerCurve)
```

Выполняет присваивание MetadataPerCurve из InMetadataPerCurve. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 347–350

```
349 Записывает в MetadataPerCurve значение InMetadataPerCurve
```

<a id="sym-100401"></a>

## SAudioCurveView::SetYValueFormattingOptions

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SAudioCurveView.cpp, строка 352 · function

```
void SAudioCurveView::SetYValueFormattingOptions(const FNumberFormattingOptions InYValueFormattingOptions)
```

Выполняет присваивание YValueFormattingOptions из InYValueFormattingOptions. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 352–355

```
354 Записывает в YValueFormattingOptions значение InYValueFormattingOptions
```

<a id="sym-100402"></a>

## SAudioCurveView::SetYAxisRange

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SAudioCurveView.cpp, строка 357 · function

```
void SAudioCurveView::SetYAxisRange(const FFloatInterval & InRange)
```

Выполняет присваивание YDataRange из InRange. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 357–360

```
359 Записывает в YDataRange значение InRange
```

<a id="sym-100403"></a>

## SAudioCurveView::ValueToLocalY

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SAudioCurveView.cpp, строка 362 · function

```
float SAudioCurveView::ValueToLocalY(const FVector2f AllottedLocalSize,const float Value) const
```

AST · строки 362–375

```
365 Объявляет — const float MarginBase = YMargin.Get() * AllottedLocalSize.Y;
366 Объявляет — const float MarginTop = AllottedLocalSize.Y - MarginBase;
369 Если (FMath::IsNearlyEqual(YDataRange.Min, YDataRange.Max))
371   Объявляет — const FVector2f PaddedYDataRange = FVector2f(YDataRange.Max * (1.0f - YMargin.Get()), YDataRange.Min * (1.0f + YMargin.Get()));
372   Возвращает FMath::GetMappedRangeValueUnclamped(PaddedYDataRange, FVector2f(MarginTop, MarginBase), Value)
374 Возвращает FMath::GetMappedRangeValueUnclamped(FVector2f(YDataRange.Min, YDataRange.Max), FVector2f(MarginTop, MarginBase), Value)
```

<a id="sym-100404"></a>

## SAudioCurveView::LocalYToValue

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SAudioCurveView.cpp, строка 377 · function

```
float SAudioCurveView::LocalYToValue(const FVector2f AllottedLocalSize,const float LocalY) const
```

AST · строки 377–390

```
380 Объявляет — const float MarginBase = YMargin.Get() * AllottedLocalSize.Y;
381 Объявляет — const float MarginTop = AllottedLocalSize.Y - MarginBase;
384 Если (FMath::IsNearlyEqual(YDataRange.Min, YDataRange.Max))
386   Объявляет — const FVector2f PaddedYDataRange = FVector2f(YDataRange.Max * (1.0f - YMargin.Get()), YDataRange.Min * (1.0f + YMargin.Get()));
387   Возвращает FMath::GetMappedRangeValueUnclamped(FVector2f(MarginTop, MarginBase), PaddedYDataRange, LocalY)
389 Возвращает FMath::GetMappedRangeValueUnclamped(FVector2f(MarginTop, MarginBase), FVector2f(YDataRange.Min, YDataRange.Max), LocalY)
```

<a id="sym-100405"></a>

## SAudioCurveView::PaintGridLines

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SAudioCurveView.cpp, строка 392 · function

```
int32 SAudioCurveView::PaintGridLines(const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled,const SSimpleTimeSlider::FScrubRangeToScreen & RangeToScreen) const
```

AST · строки 392–450

```
394 Объявляет — const FVector2f Size = AllottedGeometry.GetLocalSize();
395 Объявляет — const int32 GridLineLayer = LayerId++;
396 Объявляет — TArray<FVector2f> GridPoints;
397 Вызывает GridPoints.AddDefaulted(2)
400 Если (HorizontalAxisIncrement.Get() > 0)
402   Объявляет — const double Factor = 1.0 / HorizontalAxisIncrement.Get();
404   Объявляет — double VerticalLineValue = FMath::RoundToDouble(RangeToScreen.ViewInput.GetLowerBoundValue() * Factor) / Factor;
405   Цикл с условием — while (VerticalLineValue < RangeToScreen.ViewInput.GetUpperBoundValue())
407     Объявляет — const float WidgetX = RangeToScreen.InputToLocalX(VerticalLineValue);
408     Записывает в GridPoints[0].X значение WidgetX
409     Записывает в GridPoints[0].Y значение 0
410     Записывает в GridPoints[1].X значение WidgetX
411     Записывает в GridPoints[1].Y значение Size.Y
413     Вызывает FSlateDrawElement::MakeLines( OutDrawElements, GridLineLayer, AllottedGeometry.ToPaintGeometry(), GridPoints, LineDrawEffects, GridLineColor.Get(), true )
422     Обновляет VerticalLineValue операцией += с HorizontalAxisIncrement.Get()
427 Объявляет — const float MarginBase = YMargin.Get() * Size.Y;
428 Объявляет — const float MarginTop = (1.0f - YMargin.Get()) * Size.Y;
429 Объявляет — const float GridLineYIncrement = (MarginTop - MarginBase) / (NumHorizontalGridLines - 1);
431 Цикл — for (uint32 HorizontalLineIndex = 0; HorizontalLineIndex < NumHorizontalGridLines; ++HorizontalLineIndex)
433   Объявляет — const float WidgetY = GridLineYIncrement * HorizontalLineIndex + MarginBase;
434   Записывает в GridPoints[0].X значение 0
435   Записывает в GridPoints[0].Y значение WidgetY
436   Записывает в GridPoints[1].X значение Size.X
437   Записывает в GridPoints[1].Y значение WidgetY
439   Вызывает FSlateDrawElement::MakeLines( OutDrawElements, GridLineLayer, AllottedGeometry.ToPaintGeometry(), GridPoints, LineDrawEffects, GridLineColor.Get(), false )
449 Возвращает LayerId
```

<a id="sym-100406"></a>

## SAudioCurveView::PaintCrosshair

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SAudioCurveView.cpp, строка 452 · function

```
int32 SAudioCurveView::PaintCrosshair(const FGeometry & MyGeometry,FSlateWindowElementList & OutDrawElements,int32 LayerId,const SSimpleTimeSlider::FScrubRangeToScreen & RangeToScreen) const
```

AST · строки 452–500

```
454 Если (!CrosshairPosition.IsSet())
456   Возвращает LayerId
459 Объявляет — const FVector2f Size = MyGeometry.GetLocalSize();
460 Объявляет — const int32 CrosshairLayerID = LayerId++;
462 Объявляет — const float PointX = RangeToScreen.InputToLocalX(CrosshairPosition.GetValue().Key);
463 Объявляет — const float PointY = ValueToLocalY(Size, CrosshairPosition.GetValue().Value);
465 Объявляет — constexpr FLinearColor CrosshairColor(1.0f, 1.0f, 1.0f, 0.75f);
467 Объявляет — TArray<FVector2f> HorizontalCrosshairLinePoints { { 0.0f, PointY }, { Size.X, PointY } };
473 Объявляет — const TArray<FVector2f> VerticalCrosshairLinePoints { { PointX, 0.0f }, { PointX, Size.Y } };
479 Вызывает FSlateDrawElement::MakeLines( OutDrawElements, CrosshairLayerID, MyGeometry.ToPaintGeometry(), HorizontalCrosshairLinePoints, LineDrawEffects, CrosshairColor, true )
489 Вызывает FSlateDrawElement::MakeLines( OutDrawElements, CrosshairLayerID, MyGeometry.ToPaintGeometry(), VerticalCrosshairLinePoints, LineDrawEffects, CrosshairColor, true )
499 Возвращает LayerId
```

<a id="sym-100407"></a>

## SAudioCurveView::PaintYAxisLabels

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SAudioCurveView.cpp, строка 502 · function

```
int32 SAudioCurveView::PaintYAxisLabels(const FGeometry & AllottedGeometry,FSlateWindowElementList & OutDrawElements,int32 LayerId) const
```

AST · строки 502–568

```
504 Объявляет — const int32 BackgroundRectangleLayerId = LayerId++;
505 Объявляет — float MaxTextWidth = 0.0f;
508 Объявляет — const FVector2f Size = AllottedGeometry.GetLocalSize();
510 Объявляет — const float MarginBase = YMargin.Get() * Size.Y;
511 Объявляет — const float MarginTop = (1.0f - YMargin.Get()) * Size.Y;
513 Объявляет — const float GridLineYIncrement = (MarginTop - MarginBase) / (NumHorizontalGridLines - 1);
515 Объявляет — const TSharedRef<FSlateFontMeasure> FontMeasureService = FSlateApplication::Get().GetRenderer()->GetFontMeasureService();
517 Цикл — for (uint32 HorizontalLineIndex = 0; HorizontalLineIndex < NumHorizontalGridLines; ++HorizontalLineIndex)
519   Объявляет — const float WidgetY = GridLineYIncrement * HorizontalLineIndex + MarginBase;
522   Если (HorizontalLineIndex % 2 == 1)
524     Объявляет — const float LabelValue = LocalYToValue(Size, WidgetY);
525     Объявляет — const FText LabelString = FText::AsNumber(LabelValue, &YValueFormattingOptions);
528     Объявляет — const FVector2f TextSize = FontMeasureService->Measure(LabelString, LabelFont);
529     Объявляет — const FVector2f TextOffset(5.0f, WidgetY - TextSize.Y * 0.85f);
531     Записывает в MaxTextWidth значение FMath::Max(MaxTextWidth, TextSize.X)
533     Вызывает FSlateDrawElement::MakeText( OutDrawElements, LayerId++, AllottedGeometry.ToPaintGeometry(TextSize, FSlateLayoutTransform(TextOffset)), LabelString, LabelFont, LineDrawEffects, AxesLabelColor.Get() )
546 Объявляет — const float RectanglePadding = MaxTextWidth * 0.6f;
547 Объявляет — const FVector2D RectangleSize(MaxTextWidth + RectanglePadding, AllottedGeometry.GetLocalSize().Y);
548 Объявляет — const FVector2D RectanglePosition(0.0f, 0.0f);
550 Объявляет — const TArray<FSlateGradientStop> GradientStops { {FVector2D::ZeroVector, FLinearColor(0.0f, 0.0f, 0.0f, 0.8f)}, {FVector2D(RectangleSize.X * 0.50f, 0.0f), FLinearColor(0.0f, 0.0f, 0.0f, 0.65f)}, {FVector2D(RectangleSize.X * 0.75f, 0.0f), FLinearColor(0.0f, 0.0f, 0.0f, 0.5f)}, {FVector2D(RectangleSize.X, 0.0f), FLinearColor(0.0f, 0.0f, 0.0f, 0.0f)} };
558 Вызывает FSlateDrawElement::MakeGradient( OutDrawElements, BackgroundRectangleLayerId, AllottedGeometry.ToPaintGeometry(RectangleSize, FSlateLayoutTransform(RectanglePosition)), GradientStops, Orient_Vertical, ESlateDrawEffect::None )
567 Возвращает LayerId
```

<a id="sym-100408"></a>

## SAudioCurveView::PaintCurves

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SAudioCurveView.cpp, строка 570 · function

```
int32 SAudioCurveView::PaintCurves(const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST с фрагментами · строки 570–677

```
573 Если (!PointDataPerCurve.IsValid() || !MetadataPerCurve.IsValid())
575   Возвращает LayerId
578 Если (PointDataPerCurve->Num() != MetadataPerCurve->Num())
580   Вызывает UE_LOGF(LogAudioInsights, Warning, "Invalid audio curve view data. Metadata and point curve data nums do not match.")
581   Возвращает LayerId
584 Объявляет — const SSimpleTimeSlider::FScrubRangeToScreen RangeToScreen(ViewRange.Get(), AllottedGeometry.GetLocalSize());
586 Если (RangeToScreen.ViewInput.IsEmpty())
588   Возвращает LayerId
591 Записывает в LayerId значение PaintGridLines(AllottedGeometry, MyCullingRect, OutDrawElements, LayerId, InWidgetStyle, bParentEnabled, RangeToScreen)
592 Записывает в LayerId значение PaintCrosshair(AllottedGeometry, OutDrawElements, LayerId, RangeToScreen)
594 Объявляет — static constexpr float LargeFrameTime = 0.5f;
595 Объявляет — const FVector2f Size = AllottedGeometry.GetLocalSize();
598 Перебор — for (const auto& [CurveId, CurveMetadata] : *MetadataPerCurve)
600   Объявляет — const TArray<FCurvePoint>* CurvePointsPtr = PointDataPerCurve->Find(CurveId);
602   Если (!CurvePointsPtr || CurvePointsPtr->IsEmpty())
604     Переходит к следующей итерации — continue;
607   Объявляет — const TArray<FCurvePoint>& CurvePoints = (*CurvePointsPtr);
609   Объявляет — TArray<FVector2f> Points;
610   Вызывает Points.Reserve(CurvePoints.Num())
612   Объявляет — float PrevX = CurvePoints[0].Key;
616   Объявляет — float PrevY = CurvePoints[0].Value;
617   Объявляет — float LineStartY = CurvePoints[0].Value;
619   Перебор — for (const FCurvePoint& Point : CurvePoints)
621     Если (Point.Key - PrevX > LargeFrameTime && Points.Num() > 1)
624       Вызывает FSlateDrawElement::MakeLines( OutDrawElements, ++LayerId, AllottedGeometry.ToPaintGeometry(), Points, LineDrawEffects, CurveMetadata.CurveColor, true, CurveMetadata.PlotThickness )
635       Вызывает Points.Reset()
638     Объявляет — const float X = RangeToScreen.InputToLocalX(Point.Key);
640     Если (Points.Num() >= 2 && Point.Value == PrevY && Point.Value == LineStartY)
645       Записывает в Points.Last(0).X значение X
646       Записывает в PrevX значение Point.Key
648     Иначе
650       Объявляет — const float Y = ValueToLocalY(Size, Point.Value);
651       Вызывает Points.Emplace(X, Y)
653       Записывает в PrevX значение Point.Key
656       Записывает в LineStartY значение PrevY
657       Записывает в PrevY значение Point.Value
661   Вызывает FSlateDrawElement::MakeLines( OutDrawElements, LayerId, AllottedGeometry.ToPaintGeometry(), Points, LineDrawEffects, CurveMetadata.CurveColor, true, CurveMetadata.PlotThickness )
674 Записывает в LayerId значение PaintYAxisLabels(AllottedGeometry, OutDrawElements, LayerId)
676 Возвращает LayerId
```

<a id="sym-100409"></a>

## UE::Audio::Insights::SAudioMeterViewPrivate::CreateMeterChannelInfoAttribute

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SAudioMeterView.cpp, строка 20 · function

```
const TAttribute<TArray<FAudioMeterChannelInfo>> UE::Audio::Insights::SAudioMeterViewPrivate::CreateMeterChannelInfoAttribute(const TSharedRef<FAudioMeterInfo> & InAudioMeterInfo)
```

AST · строки 20–49

```
22 Возвращает TAttribute<TArray<FAudioMeterChannelInfo>>::Create([InAudioMeterInfo]() { TArray<FAudioMeterChannelInfo> MeterChannelInfo; const TArray<float>& EnvelopeValues = InAudioMeterInfo->EnvelopeValues; if (!EnvelopeValues.IsEmpty()) { MeterChannelInfo.Reserve(EnvelopeValues.Num()); for (const float EnvelopeValue : EnvelopeValues) { MeterChannelInfo.Emplace(::Audio::ConvertToDecibels(EnvelopeValue), MIN_VOLUME_DECIBELS, MIN_VOLUME_DECIBELS); } } else { const int32 NumChannels = InAudioMeterInfo->NumChannels; for (int32 Index = 0; Index < NumChannels; ++Index) { MeterChannelInfo.Emplace(MIN_VOLUME_DECIBELS, MIN_VOLUME_DECIBELS, MIN_VOLUME_DECIBELS); } } return MeterChannelInfo; })
```

<a id="sym-100410"></a>

## UE::Audio::Insights::SAudioMeterViewPrivate::CreateMeterChannelInfoAttribute::__anon2151421f0102

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SAudioMeterView.cpp, строка 23 · function

```
UE::Audio::Insights::SAudioMeterViewPrivate::CreateMeterChannelInfoAttribute::__anon2151421f0102()
```

Лямбда AST · строки 23–48

```
22 Захват лямбды — [InAudioMeterInfo]
24 Объявляет — TArray<FAudioMeterChannelInfo> MeterChannelInfo;
26 Объявляет — const TArray<float>& EnvelopeValues = InAudioMeterInfo->EnvelopeValues;
28 Если (!EnvelopeValues.IsEmpty())
30   Вызывает MeterChannelInfo.Reserve(EnvelopeValues.Num())
32   Перебор — for (const float EnvelopeValue : EnvelopeValues)
34     Вызывает MeterChannelInfo.Emplace(::Audio::ConvertToDecibels(EnvelopeValue), MIN_VOLUME_DECIBELS, MIN_VOLUME_DECIBELS)
37 Иначе
39   Объявляет — const int32 NumChannels = InAudioMeterInfo->NumChannels;
41   Цикл — for (int32 Index = 0; Index < NumChannels; ++Index)
43     Вызывает MeterChannelInfo.Emplace(MIN_VOLUME_DECIBELS, MIN_VOLUME_DECIBELS, MIN_VOLUME_DECIBELS)
47 Возвращает MeterChannelInfo
```

<a id="sym-100411"></a>

## UE::Audio::Insights::SAudioMeterView::Construct

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SAudioMeterView.cpp, строка 52 · function

```
void UE::Audio::Insights::SAudioMeterView::Construct(const SAudioMeterView::FArguments & InArgs,const TSharedRef<FAudioMeterInfo> & InAudioMeterInfo)
```

AST · строки 52–119

```
54 Объявляет — using namespace SAudioMeterViewPrivate;
56 Записывает в NameText значение InArgs._NameText
58 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() [ SNew(SVerticalBox) .Clipping(EWidgetClipping::ClipToBounds) // Height padding + SVerticalBox::Slot() .FillHeight(0.05) [ SNew(SBox) ] // Audio Meter container + SVerticalBox::Slot() .FillHeight(0.8) [ // Audio Meter SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Center) .VAlign(VAlign_Fill) [ SAssignNew(AudioMeterWidget, SAudioMeterWidget) .Orientation(EOrientation::Orient_Vertical) .BackgroundColor(FLinearColor::Transparent) .MeterBackgroundColor(FAudioMeterDefaultColorWidgetStyle::GetDefault().MeterBackgroundColor) .MeterValueColor(FAudioMeterDefaultColorWidgetStyle::GetDefault().MeterValueColor) .MeterPeakColor(FAudioMeterDefaultColorWidgetStyle::GetDefault().MeterPeakColor) .MeterClippingColor(FAudioMeterDefaultColorWidgetStyle::GetDefault().MeterClippingColor) .MeterScaleColor(FAudioMeterDefaultColorWidgetStyle::GetDefault().MeterScaleColor) .MeterScaleLabelColor(FAudioMeterDefaultColorWidgetStyle::GetDefault().MeterScaleLabelColor) .MeterChannelInfo(CreateMeterChannelInfoAttribute(InAudioMeterInfo)) ] ] // Height padding + SVerticalBox::Slot() .FillHeight(0.025) [ SNew(SBox) ] // Audio meter name label + SVerticalBox::Slot() .FillHeight(0.1) [ SNew(STextBlock) .Text_Lambda([this]() { return NameText; }) .Justification(ETextJustify::Center) .ColorAndOpacity(InArgs._NameTextColor) ] // Height padding + SVerticalBox::Slot() .FillHeight(0.025) [ SNew(SBox) ] ] ]
```

<a id="sym-100412"></a>

## UE::Audio::Insights::SAudioMeterView::Construct::__anon2151421f0202

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SAudioMeterView.cpp, строка 105 · function

```
UE::Audio::Insights::SAudioMeterView::Construct::__anon2151421f0202()
```

Лямбда AST · строки 105–107

```
104 Захват лямбды — [this]
106 Возвращает NameText
```

<a id="sym-100413"></a>

## UE::Audio::Insights::SAudioMeterView::SetAudioMeterChannelInfo

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SAudioMeterView.cpp, строка 121 · function

```
void UE::Audio::Insights::SAudioMeterView::SetAudioMeterChannelInfo(const TSharedRef<FAudioMeterInfo> & InAudioMeterInfo)
```

AST · строки 121–126

```
123 Объявляет — using namespace SAudioMeterViewPrivate;
125 Вызывает AudioMeterWidget->SetMeterChannelInfo(CreateMeterChannelInfoAttribute(InAudioMeterInfo))
```

<a id="sym-100414"></a>

## UE::Audio::Insights::SAudioMeterView::SetName

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SAudioMeterView.cpp, строка 128 · function

```
void UE::Audio::Insights::SAudioMeterView::SetName(const FText & InName)
```

Выполняет присваивание NameText из InName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 128–131

```
130 Записывает в NameText значение InName
```

<a id="sym-100415"></a>

## UE::Audio::Insights::SSignalFlowGraph::Construct

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SSignalFlowGraph.cpp, строка 26 · function

```
void UE::Audio::Insights::SSignalFlowGraph::Construct(const SSignalFlowGraph::FArguments & InArgs)
```

AST · строки 26–75

```
28 Записывает в ListSource значение InArgs._ListSource
29 Записывает в NodeDetailFilterSettings значение InArgs._NodeDetailFilterSettings
30 Записывает в SelectedItem значение InArgs._SelectedItem
31 Записывает в HighlightedItem значение InArgs._HighlightedItem
32 Записывает в ActiveAudioDeviceEntry значение InArgs._ActiveAudioDeviceEntry
33 Записывает в FocusedItem значение InArgs._FocusedItem
34 Записывает в HorizontalScrollBox значение InArgs._HorizontalScrollBox
35 Записывает в VerticalScrollBox значение InArgs._VerticalScrollBox
36 Записывает в GraphJustification значение InArgs._GraphJustification
37 Записывает в ShowNodeDetails значение InArgs._ShowNodeDetails
38 Записывает в DisplayAmpPeakInDb значение InArgs._DisplayAmpPeakInDb
39 Записывает в AnimateWires значение InArgs._AnimateWires
40 Записывает в HighlightPathActive значение InArgs._HighlightPathActive
41 Записывает в LargeNodePadding значение InArgs._LargeNodePadding
42 Записывает в SmallNodePadding значение InArgs._SmallNodePadding
43 Записывает в OnNodeSelected значение InArgs._OnNodeSelected
44 Записывает в IsEntryFilteredOutByText значение InArgs._IsEntryFilteredOutByText
45 Записывает в IsInHighlightedPath значение InArgs._IsInHighlightedPath
47 Записывает в Clipping значение EWidgetClipping::ClipToBounds
49 Записывает в Canvas значение SNew(SCanvas)
51 Вызывает RefreshGraph()
53 Операция — ChildSlot [ SNew(SScaleBox) .Stretch(EStretch::UserSpecified) .StretchDirection(EStretchDirection::Both) .UserSpecifiedScale_Lambda([this]() { return ZoomScaleFactor; }) .PixelSnappingMethod(EWidgetPixelSnapping::Disabled) .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) .Content() [ SNew(SBox) .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ Canvas.ToSharedRef() ] ] ]
```

<a id="sym-100416"></a>

## UE::Audio::Insights::SSignalFlowGraph::Construct::__anon26bd669d0102

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SSignalFlowGraph.cpp, строка 59 · function

```
UE::Audio::Insights::SSignalFlowGraph::Construct::__anon26bd669d0102()
```

Лямбда AST · строки 59–61

```
58 Захват лямбды — [this]
60 Возвращает ZoomScaleFactor
```

<a id="sym-100417"></a>

## UE::Audio::Insights::SSignalFlowGraph::RefreshGraph

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SSignalFlowGraph.cpp, строка 77 · function

```
void UE::Audio::Insights::SSignalFlowGraph::RefreshGraph()
```

AST · строки 77–107

```
79 Объявляет — using namespace SSignalFlowGraphStyle;
81 Если (ListSource == nullptr)
83   Завершает вызов без значения
88 Объявляет — TSet<FSignalFlowEntryKey> RemainingNodeKeys;
89 Вызывает NodeWidgets.GetKeys(RemainingNodeKeys)
91 Вызывает DummyToRealConnectionKeys.Reset()
93 Объявляет — const FVector2D OriginalSize = GetDesiredSize();
94 Объявляет — const FGraphLimits NewGraphWidthLimits = GetGraphWidthLimits();
95 Объявляет — TArray<TreeDepthPair> NewTreeDepthOrder;
97 Вызывает CreateGraphNodes(RemainingNodeKeys, NewGraphWidthLimits, NewTreeDepthOrder)
98 Вызывает CreateSendLabels()
99 Вызывает CleanUpOldWidgets(RemainingNodeKeys)
101 Вызывает UpdateContentPadding(NewGraphWidthLimits, NewTreeDepthOrder)
103 Вызывает MaintainOldViewportPosition(OriginalSize, NewGraphWidthLimits, NewTreeDepthOrder)
105 Записывает в CachedGraphWidthLimits значение NewGraphWidthLimits
106 Записывает в CachedTreeDepthPairs значение NewTreeDepthOrder
```

<a id="sym-100418"></a>

## UE::Audio::Insights::SSignalFlowGraph::ResetGraph

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SSignalFlowGraph.cpp, строка 109 · function

```
void UE::Audio::Insights::SSignalFlowGraph::ResetGraph()
```

AST · строки 109–121

```
111 Если (Canvas.IsValid())
113   Вызывает Canvas->ClearChildren()
116 Вызывает NodeWidgets.Reset()
117 Вызывает DummyToRealConnectionKeys.Reset()
118 Записывает в CachedGraphWidthLimits значение FGraphLimits()
119 Вызывает CachedTreeDepthPairs.Reset()
120 Записывает в ContentPadding значение FVector2D::ZeroVector
```

<a id="sym-100419"></a>

## UE::Audio::Insights::SSignalFlowGraph::ToggleOrientation

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SSignalFlowGraph.cpp, строка 123 · function

```
void UE::Audio::Insights::SSignalFlowGraph::ToggleOrientation()
```

AST · строки 123–128

```
125 Записывает в Orientation значение (Orientation == EOrientation::Orient_Vertical) ? EOrientation::Orient_Horizontal : EOrientation::Orient_Vertical
127 Вызывает RefreshGraph()
```

<a id="sym-100420"></a>

## UE::Audio::Insights::SSignalFlowGraph::SetWireAnimationSettings

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SSignalFlowGraph.cpp, строка 130 · function

```
void UE::Audio::Insights::SSignalFlowGraph::SetWireAnimationSettings(const float AmpPowerFactor,const float WireThicknessScalarMax)
```

AST · строки 130–134

```
132 Записывает в WireSplineAmplitudePowerFactor значение AmpPowerFactor
133 Записывает в WireSplineThicknessScalarMax значение WireThicknessScalarMax
```

<a id="sym-100421"></a>

## UE::Audio::Insights::SSignalFlowGraph::ResetZoom

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SSignalFlowGraph.cpp, строка 136 · function

```
void UE::Audio::Insights::SSignalFlowGraph::ResetZoom()
```

Выполняет присваивание bAnimateZoom из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 136–139

```
138 Записывает в bAnimateZoom значение true
```

<a id="sym-100422"></a>

## UE::Audio::Insights::SSignalFlowGraph::FindNodeWidget

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SSignalFlowGraph.cpp, строка 141 · function

```
TSharedPtr<SSignalFlowGraphNode> UE::Audio::Insights::SSignalFlowGraph::FindNodeWidget(const FSignalFlowEntryKey & NodeEntryKey) const
```

AST · строки 141–150

```
143 Объявляет — const TSharedPtr<SSignalFlowGraphNode>* NodeWidget = NodeWidgets.Find(NodeEntryKey);
144 Если (NodeWidget && NodeWidget->IsValid())
146   Возвращает *NodeWidget
149 Возвращает nullptr
```

<a id="sym-100423"></a>

## UE::Audio::Insights::SSignalFlowGraph::Tick

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SSignalFlowGraph.cpp, строка 152 · function

```
void UE::Audio::Insights::SSignalFlowGraph::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 152–204

```
154 Объявляет — using namespace SSignalFlowGraphStyle;
156 Вызывает DetectAndHandleViewportResize()
158 Если (!bAnimateZoom)
160   Завершает вызов без значения
163 Записывает в ZoomScaleFactor значение FMath::FInterpTo(ZoomScaleFactor, DefaultZoomScale, InDeltaTime, AnimationSpeed)
165 Объявляет — TSharedPtr<SSignalFlowGraphNode>* FocusedNodeWidget = nullptr;
166 Если (SelectedItem.Get().IsValid())
168   Записывает в FocusedNodeWidget значение NodeWidgets.Find(SelectedItem.Get()->GetSignalFlowEntryKey())
170 Иначе
170   Если (ActiveAudioDeviceEntry.Get().IsValid())
172     Записывает в FocusedNodeWidget значение NodeWidgets.Find(ActiveAudioDeviceEntry.Get()->GetSignalFlowEntryKey())
175 Если (FocusedNodeWidget == nullptr || !FocusedNodeWidget->IsValid())
177   Записывает в bAnimateZoom значение false
178   Завершает вызов без значения
181 Объявляет — const FVector2D SelectedNodeCenterPos = (*FocusedNodeWidget)->GetCachedPositionInGraph() + ((*FocusedNodeWidget)->GetDesiredSize() * 0.5f);
183 Объявляет — EAnimationResult XScrollAnimProgress = EAnimationResult::InProgress;
184 Объявляет — EAnimationResult YScrollAnimProgress = EAnimationResult::InProgress;
186 Объявляет — const TSharedPtr<SScrollBox> HorizontalScrollBoxPinned = HorizontalScrollBox.Get().Pin();
187 Если (HorizontalScrollBoxPinned.IsValid())
189   Записывает в XScrollAnimProgress значение AnimateScrollTo(HorizontalScrollBoxPinned.ToSharedRef(), SelectedNodeCenterPos, InDeltaTime)
192 Объявляет — const TSharedPtr<SScrollBox> VerticalScrollBoxPinned = VerticalScrollBox.Get().Pin();
193 Если (VerticalScrollBoxPinned.IsValid())
195   Записывает в YScrollAnimProgress значение AnimateScrollTo(VerticalScrollBoxPinned.ToSharedRef(), SelectedNodeCenterPos, InDeltaTime)
198 Если (XScrollAnimProgress == EAnimationResult::Complete && YScrollAnimProgress == EAnimationResult::Complete && FMath::IsNearlyEqual(ZoomScaleFactor, DefaultZoomScale))
202   Записывает в bAnimateZoom значение false
```

<a id="sym-100424"></a>

## UE::Audio::Insights::SSignalFlowGraph::OnPaint

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SSignalFlowGraph.cpp, строка 206 · function

```
int32 UE::Audio::Insights::SSignalFlowGraph::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 206–211

```
208 Записывает в LayerId значение OnPaintConnections(AllottedGeometry, OutDrawElements, LayerId)
210 Возвращает SCompoundWidget::OnPaint(Args, AllottedGeometry, MyCullingRect, OutDrawElements, LayerId, InWidgetStyle, ShouldBeEnabled(bParentEnabled))
```

<a id="sym-100425"></a>

## UE::Audio::Insights::SSignalFlowGraph::OnMouseWheel

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SSignalFlowGraph.cpp, строка 213 · function

```
FReply UE::Audio::Insights::SSignalFlowGraph::OnMouseWheel(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 213–250

```
215 Объявляет — using namespace SSignalFlowGraphStyle;
217 Объявляет — const TSharedPtr<SSignalFlowScrollBox> HorizontalScrollBoxPinned = HorizontalScrollBox.Get().Pin();
218 Объявляет — const TSharedPtr<SSignalFlowScrollBox> VerticalScrollBoxPinned = VerticalScrollBox.Get().Pin();
220 Записывает в bAnimateZoom значение false
222 Объявляет — const float OldZoomScaleFactor = ZoomScaleFactor;
223 Записывает в ZoomScaleFactor значение FMath::Clamp(ZoomScaleFactor + (MouseEvent.GetWheelDelta() * ZoomStepFactor), MinZoomScale, MaxZoomScale)
225 Если (HorizontalScrollBoxPinned.IsValid() && VerticalScrollBoxPinned.IsValid())
227   Объявляет — const FVector2D MousePosInGraph = MyGeometry.AbsoluteToLocal(MouseEvent.GetScreenSpacePosition());
229   Объявляет — const FVector2D ViewportOffsetFraction(HorizontalScrollBoxPinned->GetViewOffsetFraction(), VerticalScrollBoxPinned->GetViewOffsetFraction());
230   Объявляет — const FVector2D ViewportPosInGraph = MyGeometry.GetLocalSize() * ViewportOffsetFraction;
231   Объявляет — const FVector2D MousePosInViewport = MousePosInGraph - ViewportPosInGraph;
233   Объявляет — const float ZoomScaleRatio = ZoomScaleFactor / OldZoomScaleFactor;
234   Объявляет — const FVector2D CurrentScrollOffset(HorizontalScrollBoxPinned->GetScrollOffset(), VerticalScrollBoxPinned->GetScrollOffset());
235   Объявляет — const FVector2D NewScrollOffset = ((MousePosInViewport + CurrentScrollOffset) * ZoomScaleRatio) - MousePosInViewport;
237   Вызывает HorizontalScrollBoxPinned->SetScrollOffset(FMath::Clamp(NewScrollOffset.X, 0.0f, HorizontalScrollBoxPinned->GetScrollOffsetOfEnd() * ZoomScaleRatio))
238   Вызывает VerticalScrollBoxPinned->SetScrollOffset(FMath::Clamp(NewScrollOffset.Y, 0.0f, VerticalScrollBoxPinned->GetScrollOffsetOfEnd() * ZoomScaleRatio))
243   Если (!FMath::IsNearlyEqual(ZoomScaleFactor, OldZoomScaleFactor))
245     Вызывает ApplyContentPaddingAndCompensateScroll(HorizontalScrollBoxPinned, VerticalScrollBoxPinned)
249 Возвращает FReply::Handled()
```

<a id="sym-100426"></a>

## UE::Audio::Insights::SSignalFlowGraph::OnMouseButtonDown

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SSignalFlowGraph.cpp, строка 252 · function

```
FReply UE::Audio::Insights::SSignalFlowGraph::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 252–266

```
254 Если (MouseEvent.GetEffectingButton() == EKeys::RightMouseButton)
256   Возвращает FReply::Handled().DetectDrag(SharedThis(this), EKeys::RightMouseButton)
258 Иначе
258   Если (MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton && SelectedItem.Get().IsValid())
260     Вызывает OnNodeSelected.ExecuteIfBound(nullptr)
262     Возвращает FReply::Handled()
265 Возвращает FReply::Unhandled()
```

<a id="sym-100427"></a>

## UE::Audio::Insights::SSignalFlowGraph::OnDragDetected

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SSignalFlowGraph.cpp, строка 268 · function

```
FReply UE::Audio::Insights::SSignalFlowGraph::OnDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 268–278

```
270 Если (MouseEvent.IsMouseButtonDown(EKeys::RightMouseButton))
272   Записывает в bIsDraggingToMove значение true
274   Возвращает FReply::Handled().CaptureMouse(SharedThis(this))
277 Возвращает FReply::Unhandled()
```

<a id="sym-100428"></a>

## UE::Audio::Insights::SSignalFlowGraph::OnMouseMove

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SSignalFlowGraph.cpp, строка 280 · function

```
FReply UE::Audio::Insights::SSignalFlowGraph::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 280–311

```
282 Если (bIsDraggingToMove)
284   Если (!MouseEvent.IsMouseButtonDown(EKeys::RightMouseButton))
286     Записывает в bIsDraggingToMove значение false
288     Возвращает FReply::Handled().ReleaseMouseCapture()
291   Объявляет — const FVector2D MoveDelta = MouseEvent.GetCursorDelta();
293   Объявляет — const TSharedPtr<SScrollBox> HorizontalScrollBoxPinned = HorizontalScrollBox.Get().Pin();
294   Если (HorizontalScrollBoxPinned.IsValid())
296     Объявляет — const float NewOffsetX = HorizontalScrollBoxPinned->GetScrollOffset() - MoveDelta.X;
297     Вызывает HorizontalScrollBoxPinned->SetScrollOffset(FMath::Clamp(NewOffsetX, 0.0f, HorizontalScrollBoxPinned->GetScrollOffsetOfEnd()))
300   Объявляет — const TSharedPtr<SScrollBox> VerticalScrollBoxPinned = VerticalScrollBox.Get().Pin();
301   Если (VerticalScrollBoxPinned.IsValid())
303     Объявляет — const float NewOffsetY = VerticalScrollBoxPinned->GetScrollOffset() - MoveDelta.Y;
304     Вызывает VerticalScrollBoxPinned->SetScrollOffset(FMath::Clamp(NewOffsetY, 0.0f, VerticalScrollBoxPinned->GetScrollOffsetOfEnd()))
307   Возвращает FReply::Handled()
310 Возвращает FReply::Unhandled()
```

<a id="sym-100429"></a>

## UE::Audio::Insights::SSignalFlowGraph::IsCursorNearSendLabel

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SSignalFlowGraph.cpp, строка 313 · function

```
bool UE::Audio::Insights::SSignalFlowGraph::IsCursorNearSendLabel(const FVector2D & CursorPosInViewport,const FVector2D & SendLabelPos) const
```

AST · строки 313–333

```
315 Объявляет — using namespace SSignalFlowGraphStyle;
318 Объявляет — const float IconOffset = SendLabelVerticalWidth * ZoomScaleFactor * 0.5f;
319 Объявляет — FVector2D IconCenter = SendLabelPos;
320 Если (Orientation == EOrientation::Orient_Horizontal)
322   Обновляет IconCenter.X операцией -= с IconOffset
324 Иначе
326   Обновляет IconCenter.Y операцией -= с IconOffset
329 Объявляет — const float ScaledRadius = SendLabelHoverRadius * ZoomScaleFactor;
330 Объявляет — const float DistanceSquared = FVector2D::DistSquared(CursorPosInViewport, IconCenter);
332 Возвращает DistanceSquared <= (ScaledRadius * ScaledRadius)
```

<a id="sym-100430"></a>

## UE::Audio::Insights::SSignalFlowGraph::OnMouseButtonUp

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SSignalFlowGraph.cpp, строка 335 · function

```
FReply UE::Audio::Insights::SSignalFlowGraph::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 335–345

```
337 Если (bIsDraggingToMove && MouseEvent.GetEffectingButton() == EKeys::RightMouseButton)
339   Записывает в bIsDraggingToMove значение false
341   Возвращает FReply::Handled().ReleaseMouseCapture()
344 Возвращает FReply::Unhandled()
```

<a id="sym-100431"></a>

## UE::Audio::Insights::SSignalFlowGraph::OnCursorQuery

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SSignalFlowGraph.cpp, строка 347 · function

```
FCursorReply UE::Audio::Insights::SSignalFlowGraph::OnCursorQuery(const FGeometry & MyGeometry,const FPointerEvent & CursorEvent) const
```

AST · строки 347–350

```
349 Возвращает bIsDraggingToMove ? FCursorReply::Cursor(EMouseCursor::GrabHandClosed) : FCursorReply::Unhandled()
```

<a id="sym-100432"></a>

## UE::Audio::Insights::SSignalFlowGraph::OnPaintConnections

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SSignalFlowGraph.cpp, строка 352 · function

```
int32 UE::Audio::Insights::SSignalFlowGraph::OnPaintConnections(const FGeometry & AllottedGeometry,FSlateWindowElementList & OutDrawElements,int32 LayerId) const
```

AST · строки 352–484

```
354 Объявляет — using namespace SSignalFlowGraphStyle;
356 Если (!ListSource || !HorizontalScrollBox.IsSet() || !VerticalScrollBox.IsSet())
358   Возвращает LayerId
361 Объявляет — TSharedPtr<SScrollBox> HorizontalScrollBoxPinned = HorizontalScrollBox.Get().Pin();
362 Объявляет — TSharedPtr<SScrollBox> VerticalScrollBoxPinned = VerticalScrollBox.Get().Pin();
363 Если (!HorizontalScrollBoxPinned.IsValid() || !VerticalScrollBoxPinned.IsValid())
365   Возвращает LayerId
368 Объявляет — const FGeometry& ViewportGeometry = VerticalScrollBoxPinned->GetPaintSpaceGeometry();
370 Объявляет — const FVector2D ViewportOffsetFraction(HorizontalScrollBoxPinned->GetViewOffsetFraction(), VerticalScrollBoxPinned->GetViewOffsetFraction());
371 Объявляет — const FVector2D ViewportPosInGraph = AllottedGeometry.GetLocalSize() * ViewportOffsetFraction;
373 Объявляет — FBox2D LocalBoundsBox(ForceInit);
374 Обновляет LocalBoundsBox операцией += с FVector2D::Zero()
375 Обновляет LocalBoundsBox операцией += с ViewportGeometry.GetLocalSize()
377 Объявляет — const bool bHighlightPathModeActive = HighlightPathActive.Get() && IsInHighlightedPath.IsBound();
379 Объявляет — const FVector2D CursorPosInViewport = VerticalScrollBoxPinned->GetCachedGeometry().AbsoluteToLocal(FSlateApplication::Get().GetCursorPos());
381 Перебор — for (const TSharedPtr<ISignalFlowNode>& Node : *ListSource)
383   Если (!Node->IsRealNode())
385     Переходит к следующей итерации — continue;
388   Объявляет — const TSharedPtr<SSignalFlowGraphNode>* InputNode = NodeWidgets.Find(Node->GetEntryKey());
390   Если (InputNode == nullptr || !InputNode->IsValid())
392     Переходит к следующей итерации — continue;
395   Объявляет — const TSharedPtr<FSignalFlowDashboardEntry> Entry = (*InputNode)->GetEntry();
398   Цикл — for (int32 SourceBusIndex = 0; SourceBusIndex < Node->FilteredLinkedSoundSources.Num(); ++SourceBusIndex)
400     Объявляет — const FSignalFlowEntryKey& LinkedSourceKey = Node->FilteredLinkedSoundSources[SourceBusIndex];
401     Объявляет — const TSharedPtr<SSignalFlowGraphNode>* LinkedSourceNode = NodeWidgets.Find(LinkedSourceKey);
403     Если (LinkedSourceNode && LinkedSourceNode->IsValid())
405       Объявляет — constexpr float SendLevel = 1.0f;
406       Объявляет — const int32 SendLabelIndex = SourceBusIndex + Node->FilteredOutputs.Num();
407       Объявляет — constexpr bool bIsSourceBusConnection = true;
409       Записывает в LayerId значение PaintConnectionToNode(AllottedGeometry, OutDrawElements, LayerId, Entry, **InputNode, **LinkedSourceNode, LocalBoundsBox, ViewportPosInGraph, CursorPosInViewport, SendLevel, SendLabelIndex, bIsSourceBusConnection, bHighlightPathModeActive)
426   Цикл — for (int32 BusPatchOutputIndex = 0; BusPatchOutputIndex < Node->FilteredLinkedBusPatchOutputs.Num(); ++BusPatchOutputIndex)
428     Объявляет — const FSignalFlowEntryKey& BusPatchOutputKey = Node->FilteredLinkedBusPatchOutputs[BusPatchOutputIndex];
429     Объявляет — const TSharedPtr<SSignalFlowGraphNode>* BusPatchOutputNode = NodeWidgets.Find(BusPatchOutputKey);
431     Если (BusPatchOutputNode && BusPatchOutputNode->IsValid())
433       Объявляет — constexpr float SendLevel = 1.0f;
434       Объявляет — const int32 SendLabelIndex = BusPatchOutputIndex + Node->FilteredOutputs.Num() + Node->FilteredLinkedSoundSources.Num();
435       Объявляет — const bool bIsBusConnection = Entry.IsValid() && Entry->EntryType == ESignalFlowEntryType::AudioBus;
437       Записывает в LayerId значение PaintConnectionToNode(AllottedGeometry, OutDrawElements, LayerId, Entry, **InputNode, **BusPatchOutputNode, LocalBoundsBox, ViewportPosInGraph, CursorPosInViewport, SendLevel, SendLabelIndex, bIsBusConnection, bHighlightPathModeActive)
454   Цикл — for (int32 OutputIndex = 0; OutputIndex < Node->FilteredOutputs.Num(); ++OutputIndex)
456     Объявляет — const FSignalFlowEntryKey& NodeOutputKey = Node->FilteredOutputs[OutputIndex];
457     Объявляет — const TSharedPtr<SSignalFlowGraphNode> OutputNode = FindRealNode(NodeOutputKey, ENodeConnectionType::Output);
459     Если (OutputNode.IsValid())
461       Объявляет — FSignalFlowOutputData* OutputData = Entry.IsValid() ? Entry->Outputs.Find(OutputNode->GetNodeEntryKey()) : nullptr;
462       Объявляет — const float SendLevel = OutputData && OutputData->SendLevel.IsSet() ? OutputData->SendLevel.GetValue() : 1.0f;
464       Объявляет — constexpr bool bIsSourceBusConnection = false;
466       Записывает в LayerId значение PaintConnectionToNode(AllottedGeometry, OutDrawElements, LayerId, Entry, **InputNode, *OutputNode, LocalBoundsBox, ViewportPosInGraph, CursorPosInViewport, SendLevel, OutputIndex, bIsSourceBusConnection, bHighlightPathModeActive)
483 Возвращает LayerId
```

<a id="sym-100433"></a>

## UE::Audio::Insights::SSignalFlowGraph::PaintConnectionToNode

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SSignalFlowGraph.cpp, строка 486 · function

```
int32 UE::Audio::Insights::SSignalFlowGraph::PaintConnectionToNode(const FGeometry & AllottedGeometry,FSlateWindowElementList & OutDrawElements,int32 LayerId,const TSharedPtr<FSignalFlowDashboardEntry> & SenderEntry,const SSignalFlowGraphNode & SenderNode,const SSignalFlowGraphNode & ReceiverNode,const FBox2D & LocalBoundsBox,const FVector2D & ViewportPosInGraph,const FVector2D & CursorPosInViewport,const float SendLevel,const int32 SendLabelIndex,const bool bIsSourceBusConnection,const bool bHighlightPathModeActive) const
```

AST · строки 486–549

```
500 Объявляет — using namespace SSignalFlowGraphStyle;
502 Объявляет — const FVector2D SendPos = SenderNode.GetLocalSendLabelPos(ReceiverNode.GetNodeEntryKey(), SendLabelIndex);
503 Объявляет — const FVector2D SendPosInView = SendPos - ViewportPosInGraph;
506 Объявляет — const FVector2D ReceiverPos = ReceiverNode.GetLocalInputPos();
507 Объявляет — const FVector2D ReceiverPosInView = ReceiverPos - ViewportPosInGraph;
508 Если (!FMath::LineBoxIntersection2D(LocalBoundsBox, SendPosInView, ReceiverPosInView))
510   Возвращает LayerId
513 Объявляет — const bool bConnectionIsOnHighlightedPath = !bHighlightPathModeActive || (IsInHighlightedPath.Execute(SenderNode.GetNodeEntryKey()) && IsInHighlightedPath.Execute(ReceiverNode.GetNodeEntryKey()));
517 Объявляет — const bool bIsSendLabelHovered = IsCursorNearSendLabel(CursorPosInViewport, SendPosInView);
519 Если ((bConnectionIsOnHighlightedPath || bIsSendLabelHovered) && AnimateWires.Get() && SenderEntry.IsValid() && SenderEntry->Amplitude.IsSet() && !SenderEntry->IsEntryAmplitudeWindowSilent())
521   Записывает в LayerId значение AnimateWire(AllottedGeometry, OutDrawElements, LayerId, SenderEntry, ReceiverNode.GetNodeEntryKey().EntryType, SendPos, ReceiverPos, SendLevel, bIsSourceBusConnection, bIsSendLabelHovered)
523 Иначе
525   Объявляет — const float ThicknessMultiplier = bIsSendLabelHovered ? HoveredWireThicknessMultiplier : 1.0f;
526   Объявляет — const float ScaledSplineThickness = FMath::Max(SplineThicknessDefault * ZoomScaleFactor * ThicknessMultiplier, SplineThicknessMin);
527   Объявляет — FLinearColor ConnectionColor = GetConnectionColor(ReceiverNode.GetNodeEntryKey().EntryType, 0.0f, WireSplineAmplitudePowerFactor, bIsSourceBusConnection, bIsSendLabelHovered);
529   Если (!bConnectionIsOnHighlightedPath && !bIsSendLabelHovered)
531     Обновляет ConnectionColor.A операцией *= с NonHighlightedPathAlphaFactor
534   Вызывает FSlateDrawElement::MakeSpline( OutDrawElements, ++LayerId, AllottedGeometry.ToPaintGeometry(), SendPos, GetSplineStartDirection(Orientation, bIsSourceBusConnection, ZoomScaleFactor), ReceiverPos, GetSplineEndDirection(Orientation, bIsSourceBusConnection, ZoomScaleFactor), ScaledSplineThickness, ESlateDrawEffect::NoPixelSnapping, ConnectionColor )
548 Возвращает LayerId
```

<a id="sym-100434"></a>

## UE::Audio::Insights::SSignalFlowGraph::AnimateWire

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SSignalFlowGraph.cpp, строка 551 · function

```
int32 UE::Audio::Insights::SSignalFlowGraph::AnimateWire(const FGeometry & AllottedGeometry,FSlateWindowElementList & OutDrawElements,int32 LayerId,const TSharedPtr<FSignalFlowDashboardEntry> & Entry,const ESignalFlowEntryType ReceiverEntryType,const FVector2D & ConnectionStartPos,const FVector2D & ConnectionEndPos,const float SendLevel,const bool bIsSourceBusConnection,const bool bIsSendLabelHovered) const
```

AST · строки 551–650

```
562 Объявляет — using namespace SSignalFlowGraphStyle;
563 Объявляет — const float ThicknessMultiplier = bIsSendLabelHovered ? HoveredWireThicknessMultiplier : 1.0f;
564 Объявляет — const float HeightMultiplier = bIsSendLabelHovered ? HoveredWireHeightMultiplier : 1.0f;
566 Если (!Entry.IsValid())
568   Возвращает LayerId
572 Объявляет — const float DistanceBetweenConnections = FVector2D::Distance(ConnectionStartPos, ConnectionEndPos);
573 Объявляет — const float PointsPerUnit = bIsSourceBusConnection ? BackwardSplineAnimPointsPerUnit : SplineAnimPointsPerUnit;
574 Объявляет — const int32 NumPoints = (DistanceBetweenConnections * PointsPerUnit);
575 Если (NumPoints <= 0)
577   Возвращает LayerId
580 Объявляет — const uint32 NumAmpReadings = Entry->AmplitudeDataRange.Capacity();
581 Объявляет — const float AmpIndexDelta = static_cast<float>(NumAmpReadings) / static_cast<float>(NumPoints);
585 Вызывает AnimateWireTopPoints.Reset(NumPoints * 2)
586 Вызывает AnimateWireBottomPoints.Reset(NumPoints * 2)
588 Объявляет — const int32 AmpWriteIndex = Entry->AmplitudeWriteIndex;
590 Объявляет — int32 ReadIndex = Entry->AmplitudeDataRange.GetPreviousIndex(AmpWriteIndex);
591 Объявляет — uint32 AmpReadingCount = 0u;
593 Объявляет — const FVector2D StartDirection = GetSplineStartDirection(Orientation, bIsSourceBusConnection, ZoomScaleFactor);
594 Объявляет — const FVector2D EndDirection = GetSplineEndDirection(Orientation, bIsSourceBusConnection, ZoomScaleFactor);
595 Объявляет — FVector2D LastPointPos = ConnectionStartPos;
597 Объявляет — float InterpolationAmount = 0.0f;
598 Цикл — for (int32 PointIndex = 0; PointIndex < NumPoints; ++PointIndex)
600   Если (AmpReadingCount >= NumAmpReadings)
602     Выходит из ближайшего цикла или switch — break;
605   Объявляет — const float CurrentAmp = Entry->AmplitudeDataRange[ReadIndex] * SendLevel;
606   Объявляет — const float Prop = static_cast<float>(PointIndex) / static_cast<float>(NumPoints);
608   Вызывает CollectAmplitudeConnectionPoints(CurrentAmp, ConnectionStartPos, StartDirection, ConnectionEndPos, EndDirection, Prop, AnimateWireTopPoints, AnimateWireBottomPoints, LastPointPos, HeightMultiplier)
619   Обновляет InterpolationAmount операцией += с AmpIndexDelta
620   Цикл с условием — while (InterpolationAmount >= 1.0f)
622     Обновляет InterpolationAmount операцией -= с 1.0f
623     Записывает в ReadIndex значение Entry->AmplitudeDataRange.GetPreviousIndex(ReadIndex)
624     Операция — ++AmpReadingCount
628 Объявляет — const FLinearColor ConnectionColor(GetConnectionColor(ReceiverEntryType, Entry->Amplitude.GetValue(), WireSplineAmplitudePowerFactor, bIsSourceBusConnection, bIsSendLabelHovered));
629 Объявляет — const float AnimatedThickness = SplineAnimatedWireThickness * ZoomScaleFactor * ThicknessMultiplier;
631 Вызывает FSlateDrawElement::MakeLines(OutDrawElements, ++LayerId, AllottedGeometry.ToPaintGeometry(), AnimateWireTopPoints, ESlateDrawEffect::None, ConnectionColor, true, /* bAntialias */ AnimatedThickness)
640 Вызывает FSlateDrawElement::MakeLines(OutDrawElements, ++LayerId, AllottedGeometry.ToPaintGeometry(), AnimateWireBottomPoints, ESlateDrawEffect::None, ConnectionColor, true, /* bAntialias */ AnimatedThickness)
649 Возвращает LayerId
```

<a id="sym-100435"></a>

## UE::Audio::Insights::SSignalFlowGraph::CollectAmplitudeConnectionPoints

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SSignalFlowGraph.cpp, строка 652 · function

```
void UE::Audio::Insights::SSignalFlowGraph::CollectAmplitudeConnectionPoints(const float Amplitude,const FVector2D & ConnectionStartPos,const FVector2D & StartDirection,const FVector2D & ConnectionEndPos,const FVector2D & EndDirection,const float Prop,TArray<FVector2D> & OutTopPoints,TArray<FVector2D> & OutBottomPoints,FVector2D & OutLastPoint,const float HeightMultiplier) const
```

AST · строки 652–694

```
663 Объявляет — using namespace SSignalFlowGraphStyle;
665 Объявляет — const FVector2D SplinePoint = FMath::CubicInterp(ConnectionStartPos, StartDirection, ConnectionEndPos, EndDirection, Prop);
671 Объявляет — const float SplineThickness = FMath::Lerp(SplineThicknessDefault * SplineThicknessScalarMin, SplineThicknessDefault * WireSplineThicknessScalarMax, FMath::Pow(Amplitude, WireSplineAmplitudePowerFactor)) * ZoomScaleFactor;
672 Объявляет — const float PointHeight = SplineThickness * 0.25f * FMath::Min(ZoomScaleFactor, 1.0f) * HeightMultiplier;
674 Объявляет — const FVector2D LastTangent(SplinePoint.X - OutLastPoint.X, SplinePoint.Y - OutLastPoint.Y);
675 Объявляет — const FVector2D Normal = FVector2D(LastTangent.Y, -1.0f * LastTangent.X).GetSafeNormal();
677 Объявляет — const FVector2D Top = { SplinePoint.X - (Normal.X * PointHeight), SplinePoint.Y - (Normal.Y * PointHeight) };
678 Объявляет — const FVector2D Bottom = { SplinePoint.X + (Normal.X * PointHeight), SplinePoint.Y + (Normal.Y * PointHeight) };
680 Если (Top.Equals(Bottom))
682   Вызывает OutTopPoints.Add(Top)
683   Вызывает OutBottomPoints.Add(Bottom)
685 Иначе
687   Вызывает OutTopPoints.Add(Top)
688   Вызывает OutTopPoints.Add(Bottom)
689   Вызывает OutBottomPoints.Add(Bottom)
690   Вызывает OutBottomPoints.Add(Top)
693 Записывает в OutLastPoint значение SplinePoint
```

<a id="sym-100436"></a>

## UE::Audio::Insights::SSignalFlowGraph::ComputeDesiredSize

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SSignalFlowGraph.cpp, строка 696 · function

```
FVector2D UE::Audio::Insights::SSignalFlowGraph::ComputeDesiredSize(float InLayoutScaleMultiplier) const
```

AST · строки 696–702

```
698 Объявляет — const FVector2D RawContentSize = GetRawContentSize(CachedGraphWidthLimits, CachedTreeDepthPairs);
699 Объявляет — const FVector2D PaddedSize = RawContentSize + (ContentPadding * 2.0f);
701 Возвращает PaddedSize * InLayoutScaleMultiplier * ZoomScaleFactor
```

<a id="sym-100437"></a>

## UE::Audio::Insights::SSignalFlowGraph::GetGraphWidthLimits

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SSignalFlowGraph.cpp, строка 704 · function

```
SSignalFlowGraph::FGraphLimits UE::Audio::Insights::SSignalFlowGraph::GetGraphWidthLimits() const
```

AST · строки 704–727

```
706 Объявляет — FGraphLimits GraphWidthLimits;
708 Если (ListSource)
712   Перебор — for (const TSharedPtr<ISignalFlowNode>& Node : *ListSource)
714     Если (!Node.IsValid() || !Node->IsRealNode())
716       Переходит к следующей итерации — continue;
719     Объявляет — const float XPos = Node->XPos;
721     Записывает в GraphWidthLimits.MinPos значение FMath::Min(GraphWidthLimits.MinPos, XPos)
722     Записывает в GraphWidthLimits.MaxPos значение FMath::Max(GraphWidthLimits.MaxPos, XPos)
726 Возвращает GraphWidthLimits
```

<a id="sym-100438"></a>

## UE::Audio::Insights::SSignalFlowGraph::GetNodeGraphSlotWidth

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SSignalFlowGraph.cpp, строка 729 · function

```
float UE::Audio::Insights::SSignalFlowGraph::GetNodeGraphSlotWidth() const
```

AST · строки 729–738

```
731 Объявляет — using namespace SSignalFlowGraphStyle;
733 Объявляет — const float XPaddingBetweenNodes = Orientation == EOrientation::Orient_Horizontal ? LargeNodePadding.Get(LargeBetweenNodesDefaultPadding) : SmallNodePadding.Get(SmallBetweenNodesDefaultPadding);
737 Возвращает NodeMaxWidth + XPaddingBetweenNodes
```

<a id="sym-100439"></a>

## UE::Audio::Insights::SSignalFlowGraph::GetNodeGraphSlotHeight

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SSignalFlowGraph.cpp, строка 740 · function

```
float UE::Audio::Insights::SSignalFlowGraph::GetNodeGraphSlotHeight() const
```

AST · строки 740–758

```
742 Объявляет — using namespace SSignalFlowGraphStyle;
745 Объявляет — const TSet<ESignalFlowNodeDetailParam> IgnoredParams{ ESignalFlowNodeDetailParam::SendOutputVolume };
746 Объявляет — const int32 NumParamsVisible = NodeDetailFilterSettings ? NodeDetailFilterSettings->GetNumVisibleParams(IgnoredParams) : 0;
748 Объявляет — const bool bSendLabelsAreVisible = ShowNodeDetails.Get() && NodeDetailFilterSettings && NodeDetailFilterSettings->GetParameterIsVisible(ESignalFlowNodeDetailParam::SendOutputVolume);
749 Объявляет — const int32 MaxNumVisibleSendLabels = bSendLabelsAreVisible ? MaxNumNodeOutputsInGraph : 0;
751 Объявляет — const int32 MaxNumParamRows = FMath::Max(NumParamsVisible, MaxNumVisibleSendLabels);
753 Объявляет — const float YPaddingBetweenNodes = Orientation == EOrientation::Orient_Horizontal ? SmallNodePadding.Get(SmallBetweenNodesDefaultPadding) : LargeNodePadding.Get(LargeBetweenNodesDefaultPadding);
757 Возвращает GetNodeMaxHeight(MaxNumParamRows, ShowNodeDetails.Get(), ZoomScaleFactor) + YPaddingBetweenNodes
```

<a id="sym-100440"></a>

## UE::Audio::Insights::SSignalFlowGraph::CreateGraphNodes

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SSignalFlowGraph.cpp, строка 760 · function

```
void UE::Audio::Insights::SSignalFlowGraph::CreateGraphNodes(TSet<FSignalFlowEntryKey> & OutRemainingNodeKeys,const FGraphLimits & GraphWidthLimits,TArray<TreeDepthPair> & OutTreeDepthStructure)
```

AST · строки 760–785

```
762 Объявляет — TreeDepthPair CurrentTreeDepth{ ESignalFlowEntryType::InvalidLow, TNumericLimits<int32>::Lowest() };
763 Вызывает OutTreeDepthStructure.Reset()
766 Перебор — for (const TSharedPtr<ISignalFlowNode>& Node : *ListSource)
768   Если (!Node.IsValid())
770     Переходит к следующей итерации — continue;
773   Если (CurrentTreeDepth != Node->GetTreeDepth())
775     Записывает в CurrentTreeDepth значение Node->GetTreeDepth()
780     Вызывает OutTreeDepthStructure.Add(CurrentTreeDepth)
783   Вызывает CreateGraphNode(Node, GraphWidthLimits.MinPos, GraphWidthLimits.MaxPos, OutTreeDepthStructure.Num() - 1, OutRemainingNodeKeys)
```

<a id="sym-100441"></a>

## UE::Audio::Insights::SSignalFlowGraph::CreateSendLabels

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SSignalFlowGraph.cpp, строка 787 · function

```
void UE::Audio::Insights::SSignalFlowGraph::CreateSendLabels()
```

AST · строки 787–832

```
789 Записывает в MaxNumNodeOutputsInGraph значение 0
792 Перебор — for (const TSharedPtr<ISignalFlowNode>& Node : *ListSource)
794   Если (!Node.IsValid() || !Node->IsRealNode())
796     Переходит к следующей итерации — continue;
799   Объявляет — const TSharedPtr<SSignalFlowGraphNode> NodeWidget = FindNodeWidget(Node->GetEntryKey());
800   Если (!NodeWidget.IsValid())
802     Переходит к следующей итерации — continue;
807   Объявляет — TSet<FSignalFlowEntryKey> ReceiverKeys;
809   Перебор — for (const FSignalFlowEntryKey& OutputKey : Node->FilteredOutputs)
811     Объявляет — const TOptional<FSignalFlowEntryKey> RealNodeOutputKey = FindRealNodeKey(OutputKey, ENodeConnectionType::Output);
812     Если (RealNodeOutputKey.IsSet())
814       Вызывает ReceiverKeys.Add(RealNodeOutputKey.GetValue())
818   Перебор — for (const FSignalFlowEntryKey& LinkedSoundSourceKey : Node->FilteredLinkedSoundSources)
820     Вызывает ReceiverKeys.Add(LinkedSoundSourceKey)
823   Перебор — for (const FSignalFlowEntryKey& BusPatchOutputKey : Node->FilteredLinkedBusPatchOutputs)
825     Вызывает ReceiverKeys.Add(BusPatchOutputKey)
828   Вызывает NodeWidget->SetSendLabelWidgets(ReceiverKeys)
830   Записывает в MaxNumNodeOutputsInGraph значение FMath::Max(MaxNumNodeOutputsInGraph, Node->FilteredOutputs.Num())
```

<a id="sym-100442"></a>

## UE::Audio::Insights::SSignalFlowGraph::CleanUpOldWidgets

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SSignalFlowGraph.cpp, строка 834 · function

```
void UE::Audio::Insights::SSignalFlowGraph::CleanUpOldWidgets(const TSet<FSignalFlowEntryKey> & NodeKeysToRemove)
```

AST · строки 834–901

```
837 Перебор — for (const FSignalFlowEntryKey& Key : NodeKeysToRemove)
839   Объявляет — TSharedPtr<SSignalFlowGraphNode>* RemovedNode = NodeWidgets.Find(Key);
840   Если (!RemovedNode || !RemovedNode->IsValid())
842     Вызывает NodeWidgets.Remove(Key)
843     Переходит к следующей итерации — continue;
846   Вызывает Canvas->RemoveSlot(RemovedNode->ToSharedRef())
848   Объявляет — const TSharedPtr<FSignalFlowDashboardEntry> RemovedEntry = (*RemovedNode)->GetEntry();
849   Если (RemovedEntry.IsValid())
851     Перебор — for (const FSignalFlowEntryKey& InputKey : RemovedEntry->Inputs)
853       Объявляет — const TOptional<FSignalFlowEntryKey> RealInputKey = FindRealNodeKey(InputKey, ENodeConnectionType::Input);
854       Если (!RealInputKey.IsSet())
856         Переходит к следующей итерации — continue;
859       Объявляет — TSharedPtr<SSignalFlowGraphNode>* InputNode = NodeWidgets.Find(RealInputKey.GetValue());
860       Если (InputNode == nullptr || !InputNode->IsValid())
862         Переходит к следующей итерации — continue;
865       Вызывает (*InputNode)->RemoveSendLabelWidget(Key)
868     Если (RemovedEntry->LinkedSourceBus.IsSet())
870       Объявляет — TSharedPtr<SSignalFlowGraphNode>* SourceBusNode = NodeWidgets.Find(RemovedEntry->LinkedSourceBus.GetValue());
872       Если (SourceBusNode && SourceBusNode->IsValid())
874         Вызывает (*SourceBusNode)->RemoveSendLabelWidget(Key)
879     Перебор — for (const FSignalFlowEntryKey& BusPatchInputKey : RemovedEntry->LinkedBusPatchInputs)
881       Объявляет — TSharedPtr<SSignalFlowGraphNode>* BusNode = NodeWidgets.Find(BusPatchInputKey);
882       Если (BusNode && BusNode->IsValid())
884         Вызывает (*BusNode)->RemoveSendLabelWidget(Key)
889     Перебор — for (const FSignalFlowEntryKey& BusPatchOutputKey : RemovedEntry->LinkedBusPatchOutputs)
891       Объявляет — TSharedPtr<SSignalFlowGraphNode>* SourceNode = NodeWidgets.Find(BusPatchOutputKey);
892       Если (SourceNode && SourceNode->IsValid())
894         Вызывает (*SourceNode)->RemoveSendLabelWidget(Key)
899   Вызывает NodeWidgets.Remove(Key)
```

<a id="sym-100443"></a>

## UE::Audio::Insights::SSignalFlowGraph::ComputeNodePositionInGraph

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SSignalFlowGraph.cpp, строка 903 · function

```
FVector2D UE::Audio::Insights::SSignalFlowGraph::ComputeNodePositionInGraph(const SSignalFlowGraphNode & Node) const
```

AST · строки 903–923

```
905 Объявляет — const FVector2D NodeSize = Node.GetDesiredSize();
906 Объявляет — const float NodeGraphSlotWidth = GetNodeGraphSlotWidth();
907 Объявляет — const float NodeGraphSlotHeight = GetNodeGraphSlotHeight();
908 Объявляет — const float XCenter = ((NodeGraphSlotWidth - NodeSize.X) * 0.5f) + ContentPadding.X;
909 Объявляет — const float YCenter = ((NodeGraphSlotHeight - NodeSize.Y) * 0.5f) + ContentPadding.Y;
911 Если (Orientation == EOrientation::Orient_Vertical)
913   Возвращает FVector2D( (Node.GetXPos() * NodeGraphSlotWidth) + XCenter, (Node.GetYPos() * NodeGraphSlotHeight) + YCenter )
919 Возвращает FVector2D( (Node.GetYPos() * NodeGraphSlotWidth) + XCenter, (Node.GetXPos() * NodeGraphSlotHeight) + YCenter )
```

<a id="sym-100444"></a>

## UE::Audio::Insights::SSignalFlowGraph::MaintainOldViewportPosition

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SSignalFlowGraph.cpp, строка 925 · function

```
void UE::Audio::Insights::SSignalFlowGraph::MaintainOldViewportPosition(const FVector2D & OriginalSize,const SSignalFlowGraph::FGraphLimits & NewGraphWidthLimits,const TArray<TreeDepthPair> & NewTreeDepthOrder)
```

AST · строки 925–973

```
927 Объявляет — const TSharedPtr<SSignalFlowScrollBox> HorizontalScrollBoxPinned = HorizontalScrollBox.Get().Pin();
928 Объявляет — const TSharedPtr<SSignalFlowScrollBox> VerticalScrollBoxPinned = VerticalScrollBox.Get().Pin();
930 Если (!HorizontalScrollBoxPinned.IsValid() || !VerticalScrollBoxPinned.IsValid())
932   Завершает вызов без значения
938 Объявляет — TSharedPtr<SSignalFlowGraphNode>* FocusedNodeWidget = nullptr;
940 Если (FocusedItem.Get().IsValid())
942   Записывает в FocusedNodeWidget значение NodeWidgets.Find(FocusedItem.Get()->GetSignalFlowEntryKey())
945 Если (FocusedNodeWidget == nullptr || !FocusedNodeWidget->IsValid())
947   Завершает вызов без значения
951 Объявляет — const FVector2D OldNodePos = (*FocusedNodeWidget)->GetCachedPositionInGraph();
954 Объявляет — const FVector2D NewNodePos = ComputeNodePositionInGraph(**FocusedNodeWidget);
956 Объявляет — const FVector2D Offset = (NewNodePos - OldNodePos) * ZoomScaleFactor;
958 Объявляет — const FVector2D OldScrollOffset(HorizontalScrollBoxPinned->GetScrollOffset(), VerticalScrollBoxPinned->GetScrollOffset());
959 Объявляет — const FVector2D NewDesiredPos = OldScrollOffset + Offset;
962 Объявляет — constexpr float LayoutScaleMultiplier = 1.0f;
963 Объявляет — const FVector2D NewRawContentSize = GetRawContentSize(NewGraphWidthLimits, NewTreeDepthOrder);
964 Объявляет — const FVector2D NewDesiredSize = (NewRawContentSize + (ContentPadding * 2.0f)) * LayoutScaleMultiplier * ZoomScaleFactor;
965 Объявляет — const FVector2D CurrentScrollOffsetOfEnd(HorizontalScrollBoxPinned->GetScrollOffsetOfEnd(), VerticalScrollBoxPinned->GetScrollOffsetOfEnd());
966 Объявляет — const FVector2D MaxScrollOffset = NewDesiredSize - (OriginalSize - CurrentScrollOffsetOfEnd);
968 Вызывает HorizontalScrollBoxPinned->ResetAnimatingScroll()
969 Вызывает VerticalScrollBoxPinned->ResetAnimatingScroll()
971 Вызывает HorizontalScrollBoxPinned->SetScrollOffset(FMath::Clamp(NewDesiredPos.X, 0.0f, FMath::Max(MaxScrollOffset.X, 0.0f)))
972 Вызывает VerticalScrollBoxPinned->SetScrollOffset(FMath::Clamp(NewDesiredPos.Y, 0.0f, FMath::Max(MaxScrollOffset.Y, 0.0f)))
```

<a id="sym-100445"></a>

## UE::Audio::Insights::SSignalFlowGraph::GetRawContentSize

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SSignalFlowGraph.cpp, строка 975 · function

```
FVector2D UE::Audio::Insights::SSignalFlowGraph::GetRawContentSize(const FGraphLimits & GraphWidthLimits,const TArray<TreeDepthPair> & TreeDepthOrder) const
```

AST · строки 975–994

```
977 Если (!GraphWidthLimits.IsValid())
979   Возвращает FVector2D::ZeroVector
982 Объявляет — const float XExtent = GraphWidthLimits.MaxPos - GraphWidthLimits.MinPos + 1.0f;
983 Объявляет — const float YExtent = static_cast<float>(TreeDepthOrder.Num());
985 Объявляет — const float NodeGraphSlotWidth = GetNodeGraphSlotWidth();
986 Объявляет — const float NodeGraphSlotHeight = GetNodeGraphSlotHeight();
988 Если (Orientation == Orient_Vertical)
990   Возвращает FVector2D(XExtent * NodeGraphSlotWidth, YExtent * NodeGraphSlotHeight)
993 Возвращает FVector2D(YExtent * NodeGraphSlotWidth, XExtent * NodeGraphSlotHeight)
```

<a id="sym-100446"></a>

## UE::Audio::Insights::SSignalFlowGraph::UpdateContentPadding

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SSignalFlowGraph.cpp, строка 996 · function

```
void UE::Audio::Insights::SSignalFlowGraph::UpdateContentPadding(const FGraphLimits & GraphWidthLimits,const TArray<TreeDepthPair> & TreeDepthOrder)
```

AST · строки 996–1024

```
998 Объявляет — using namespace SSignalFlowGraphStyle;
1000 Объявляет — const TSharedPtr<SScrollBox> VerticalScrollBoxPinned = VerticalScrollBox.Get().Pin();
1001 Если (!VerticalScrollBoxPinned.IsValid())
1003   Завершает вызов без значения
1006 Объявляет — const FVector2D ViewportSize = VerticalScrollBoxPinned->GetPaintSpaceGeometry().GetLocalSize();
1007 Если (ViewportSize.IsNearlyZero())
1009   Завершает вызов без значения
1012 Объявляет — const FVector2D RawContentSize = GetRawContentSize(GraphWidthLimits, TreeDepthOrder);
1017 Если (ensure(!FMath::IsNearlyZero(ZoomScaleFactor)))
1019   Объявляет — const float PaddingX = FMath::Max(GraphMinPadding, (ViewportSize.X / ZoomScaleFactor) - (RawContentSize.X * 0.5f));
1020   Объявляет — const float PaddingY = FMath::Max(GraphMinPadding, (ViewportSize.Y / ZoomScaleFactor) - (RawContentSize.Y * 0.5f));
1022   Записывает в ContentPadding значение FVector2D(PaddingX, PaddingY)
```

<a id="sym-100447"></a>

## UE::Audio::Insights::SSignalFlowGraph::ApplyContentPaddingAndCompensateScroll

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SSignalFlowGraph.cpp, строка 1026 · function

```
void UE::Audio::Insights::SSignalFlowGraph::ApplyContentPaddingAndCompensateScroll(const TSharedPtr<SSignalFlowScrollBox> & InHorizontalScrollBox,const TSharedPtr<SSignalFlowScrollBox> & InVerticalScrollBox)
```

AST · строки 1026–1037

```
1028 Вызывает check(InHorizontalScrollBox.IsValid() && InVerticalScrollBox.IsValid())
1030 Объявляет — const FVector2D OldPadding = ContentPadding;
1031 Вызывает UpdateContentPadding(CachedGraphWidthLimits, CachedTreeDepthPairs)
1033 Объявляет — const FVector2D PaddingShift = (ContentPadding - OldPadding) * ZoomScaleFactor;
1035 Вызывает InHorizontalScrollBox->SetScrollOffset(InHorizontalScrollBox->GetScrollOffset() + PaddingShift.X)
1036 Вызывает InVerticalScrollBox->SetScrollOffset(InVerticalScrollBox->GetScrollOffset() + PaddingShift.Y)
```

<a id="sym-100448"></a>

## UE::Audio::Insights::SSignalFlowGraph::DetectAndHandleViewportResize

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SSignalFlowGraph.cpp, строка 1039 · function

```
void UE::Audio::Insights::SSignalFlowGraph::DetectAndHandleViewportResize()
```

AST · строки 1039–1066

```
1041 Объявляет — const TSharedPtr<SSignalFlowScrollBox> HorizontalScrollBoxPinned = HorizontalScrollBox.Get().Pin();
1042 Объявляет — const TSharedPtr<SSignalFlowScrollBox> VerticalScrollBoxPinned = VerticalScrollBox.Get().Pin();
1044 Если (!HorizontalScrollBoxPinned.IsValid() || !VerticalScrollBoxPinned.IsValid())
1046   Завершает вызов без значения
1049 Объявляет — const FVector2D CurrentViewportSize = VerticalScrollBoxPinned->GetPaintSpaceGeometry().GetLocalSize();
1050 Если (CurrentViewportSize.IsNearlyZero())
1052   Завершает вызов без значения
1055 Если (CachedViewportSize.IsSet())
1057   Если (CurrentViewportSize.Equals(CachedViewportSize.GetValue()))
1059     Завершает вызов без значения
1062   Вызывает ApplyContentPaddingAndCompensateScroll(HorizontalScrollBoxPinned, VerticalScrollBoxPinned)
1065 Записывает в CachedViewportSize значение CurrentViewportSize
```

<a id="sym-100449"></a>

## UE::Audio::Insights::SSignalFlowGraph::CreateGraphNode

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SSignalFlowGraph.cpp, строка 1068 · function

```
void UE::Audio::Insights::SSignalFlowGraph::CreateGraphNode(const TSharedPtr<ISignalFlowNode> & Node,const float MinXPos,const float MaxXPos,const int32 DepthTracker,TSet<FSignalFlowEntryKey> & OutRemainingNodeKeys)
```

AST с фрагментами · строки 1068–1251

```
1070 Объявляет — using namespace SSignalFlowGraphStyle;
1072 Если (!Node.IsValid())
1074   Завершает вызов без значения
1077 Если (!Node->IsRealNode())
1080   Объявляет — const TSharedPtr<FDummyConnectionNode> FoundDummyCast = StaticCastSharedPtr<FDummyConnectionNode>(Node);
1081   Если (FoundDummyCast.IsValid())
1083     Вызывает DummyToRealConnectionKeys.Add(FoundDummyCast->GetEntryKey(), { FoundDummyCast->ConnectionInputKey, FoundDummyCast->ConnectionOutputKey })
1084     Завершает вызов без значения
1088 Объявляет — const FSignalFlowEntryKey EntryKey = Node->GetEntryKey();
1091 Если (TSharedPtr<SSignalFlowGraphNode>* NodeWidget = NodeWidgets.Find(EntryKey))
1093   Если (ensure(NodeWidget->IsValid()))
1096     Вызывает (*NodeWidget)->SetXPos(Node->XPos - MinXPos)
1097     Вызывает (*NodeWidget)->SetYPos(static_cast<float>(DepthTracker))
1099     Вызывает OutRemainingNodeKeys.Remove(EntryKey)
1101     Объявляет — TSet<FSignalFlowEntryKey> ActiveOutputKeys;
1102     Вызывает ActiveOutputKeys.Reserve(Node->FilteredOutputs.Num() + Node->FilteredLinkedSoundSources.Num() + Node->FilteredLinkedBusPatchOutputs.Num())
1106     Перебор — for (const FSignalFlowEntryKey& NodeOutputKey : Node->FilteredOutputs)
1108       Объявляет — const TOptional<FSignalFlowEntryKey> RealNodeOutputKeyOpt = FindRealNodeKey(NodeOutputKey, ENodeConnectionType::Output);
1109       Если (RealNodeOutputKeyOpt.IsSet())
1111         Вызывает ActiveOutputKeys.Add(RealNodeOutputKeyOpt.GetValue())
1115     Перебор — for (const FSignalFlowEntryKey& LinkedSoundSourceKey : Node->FilteredLinkedSoundSources)
1117       Вызывает ActiveOutputKeys.Add(LinkedSoundSourceKey)
1120     Перебор — for (const FSignalFlowEntryKey& BusPatchOutputKey : Node->FilteredLinkedBusPatchOutputs)
1122       Вызывает ActiveOutputKeys.Add(BusPatchOutputKey)
1125     Вызывает (*NodeWidget)->SetSendLabelWidgets(ActiveOutputKeys)
1127     Завершает вызов без значения
1129   Иначе
1131     Вызывает NodeWidgets.Remove(EntryKey)
1135 Объявляет — const TSharedPtr<FSignalFlowEntryNode> EntryNode = StaticCastSharedPtr<FSignalFlowEntryNode>(Node);
1137 Объявляет — TSharedPtr<SSignalFlowGraphNode> NodeWidget = SNew(SSignalFlowGraphNode) .Entry(EntryNode->Entry) .NodeDetailFilterSettings(NodeDetailFilterSettings) .DisplayName(EntryNode->Entry.IsValid() ? EntryNode->Entry->GetDisplayName() : FText::GetEmpty()) .PixelSnappingMethod(EWidgetPixelSnapping::SnapToPixel) .PositionInGraph_Lambda([this, EntryKey]() -> FVector2D { const TSharedPtr<SSignalFlowGraphNode>* Node = NodeWidgets.Find(EntryKey); if (Node && Node->IsValid()) { return ComputeNodePositionInGraph(**Node); } return FVector2D::ZeroVector; }) .XPos(Node->XPos - MinXPos) .YPos(static_cast<float>(DepthTracker)) .IsSelected_Lambda([this, EntryKey]() { return (SelectedItem.IsBound() && SelectedItem.Get().IsValid() && SelectedItem.Get()->GetSignalFlowEntryKey() == EntryKey); }) .IsHighlighted_Lambda([this, EntryKey]() { return (HighlightedItem.IsBound() && HighlightedItem.Get().IsValid() && HighlightedItem.Get()->GetSignalFlowEntryKey() == EntryKey); }) .ShowNodeDetails_Lambda([this]() { return ShowNodeDetails.Get(); }) .IsFilteredOutByText_Lambda([this, EntryKey]() { const TSharedPtr<SSignalFlowGraphNode>* NodeWidgetPtr = NodeWidgets.Find(EntryKey); if (NodeWidgetPtr == nullptr || !NodeWidgetPtr->IsValid()) { return false; } const TSharedPtr<FSignalFlowDashboardEntry> NodeEntry = (*NodeWidgetPtr)->GetEntry(); return NodeEntry.IsValid() && IsEntryFilteredOutByText.IsBound() && IsEntryFilteredOutByText.Execute(*NodeEntry); }) .DisplayAmpPeakInDb_Lambda([this]() { return DisplayAmpPeakInDb.Get(); }) .GraphOrientation_Lambda([this]() { return Orientation; }) .OnNodeSelected_Lambda([this](TSharedPtr<FSignalFlowDashboardEntry> SelectedEntry) { OnNodeSelected.ExecuteIfBound(SelectedEntry); })
1189 Ветка препроцессора — #if MUTE_SOLO_ENABLED
1190   Фрагмент с неоднозначным синтаксисом — .
1190   Вызывает IsDirectlySoloed_Lambda([this, EntryKey]() { FAudioDeviceManager* AudioDeviceManager = FAudioDeviceManager::Get(); if (AudioDeviceManager == nullptr) { return false; } const TSharedPtr<SSignalFlowGraphNode>* NodeWidget = NodeWidgets.Find(EntryKey); if (NodeWidget == nullptr || !NodeWidget->IsValid()) { return false; } return AudioDeviceManager->GetDebugger().IsSubmixExplicitlySoloed((*NodeWidget)->GetAssetFName()); })
1207 Ветка препроцессора — #if WITH_EDITOR
1208   Фрагмент с неоднозначным синтаксисом — .OnOpenContextMenu(this, &SSignalFlowGraph::OnRequestedContextMenu) .GraphIsDraggingToMove_Lambda([this]() { return bIsDraggingToMove; })
1214 Фрагмент с неоднозначным синтаксисом — .
1214 Вызывает ZoomScaleFactor_Lambda([this]() { return ZoomScaleFactor; })
1219 Вызывает NodeWidgets.Add(Node->GetEntryKey(), NodeWidget)
1221 Операция — Canvas->AddSlot() .Position_Lambda([this, EntryKey]() -> FVector2D { const TSharedPtr<SSignalFlowGraphNode>* Node = NodeWidgets.Find(EntryKey); if (Node && Node->IsValid()) { (*Node)->UpdateNodeLayout(); return (*Node)->GetCachedPositionInGraph(); } return FVector2D::ZeroVector; }) .Size_Lambda([this, EntryKey]() -> FVector2D { const TSharedPtr<SSignalFlowGraphNode>* Node = NodeWidgets.Find(EntryKey); if (Node && Node->IsValid()) { return (*Node)->GetDesiredSize(); } return FVector2D::ZeroVector; }) .HAlign(HAlign_Left) .VAlign(VAlign_Top) [ NodeWidget.ToSharedRef() ]
1250 Вызывает NodeWidget->SlatePrepass(1.0f)
```

<a id="sym-100450"></a>

## UE::Audio::Insights::SSignalFlowGraph::CreateGraphNode::__anon26bd669d0202

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SSignalFlowGraph.cpp, строка 1143 · function

```
FVector2D UE::Audio::Insights::SSignalFlowGraph::CreateGraphNode::__anon26bd669d0202()
```

Лямбда AST · строки 1143–1151

```
1142 Захват лямбды — [this, EntryKey]
1144 Объявляет — const TSharedPtr<SSignalFlowGraphNode>* Node = NodeWidgets.Find(EntryKey);
1145 Если (Node && Node->IsValid())
1147   Возвращает ComputeNodePositionInGraph(**Node)
1150 Возвращает FVector2D::ZeroVector
```

<a id="sym-100451"></a>

## UE::Audio::Insights::SSignalFlowGraph::CreateGraphNode::__anon26bd669d0302

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SSignalFlowGraph.cpp, строка 1155 · function

```
UE::Audio::Insights::SSignalFlowGraph::CreateGraphNode::__anon26bd669d0302()
```

Лямбда AST · строки 1155–1157

```
1154 Захват лямбды — [this, EntryKey]
1156 Возвращает (SelectedItem.IsBound() && SelectedItem.Get().IsValid() && SelectedItem.Get()->GetSignalFlowEntryKey() == EntryKey)
```

<a id="sym-100452"></a>

## UE::Audio::Insights::SSignalFlowGraph::CreateGraphNode::__anon26bd669d0402

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SSignalFlowGraph.cpp, строка 1159 · function

```
UE::Audio::Insights::SSignalFlowGraph::CreateGraphNode::__anon26bd669d0402()
```

Лямбда AST · строки 1159–1161

```
1158 Захват лямбды — [this, EntryKey]
1160 Возвращает (HighlightedItem.IsBound() && HighlightedItem.Get().IsValid() && HighlightedItem.Get()->GetSignalFlowEntryKey() == EntryKey)
```

<a id="sym-100453"></a>

## UE::Audio::Insights::SSignalFlowGraph::CreateGraphNode::__anon26bd669d0502

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SSignalFlowGraph.cpp, строка 1163 · function

```
UE::Audio::Insights::SSignalFlowGraph::CreateGraphNode::__anon26bd669d0502()
```

Лямбда AST · строки 1163–1165

```
1162 Захват лямбды — [this]
1164 Возвращает ShowNodeDetails.Get()
```

<a id="sym-100454"></a>

## UE::Audio::Insights::SSignalFlowGraph::CreateGraphNode::__anon26bd669d0602

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SSignalFlowGraph.cpp, строка 1167 · function

```
UE::Audio::Insights::SSignalFlowGraph::CreateGraphNode::__anon26bd669d0602()
```

Лямбда AST · строки 1167–1176

```
1166 Захват лямбды — [this, EntryKey]
1168 Объявляет — const TSharedPtr<SSignalFlowGraphNode>* NodeWidgetPtr = NodeWidgets.Find(EntryKey);
1169 Если (NodeWidgetPtr == nullptr || !NodeWidgetPtr->IsValid())
1171   Возвращает false
1174 Объявляет — const TSharedPtr<FSignalFlowDashboardEntry> NodeEntry = (*NodeWidgetPtr)->GetEntry();
1175 Возвращает NodeEntry.IsValid() && IsEntryFilteredOutByText.IsBound() && IsEntryFilteredOutByText.Execute(*NodeEntry)
```

<a id="sym-100455"></a>

## UE::Audio::Insights::SSignalFlowGraph::CreateGraphNode::__anon26bd669d0702

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SSignalFlowGraph.cpp, строка 1178 · function

```
UE::Audio::Insights::SSignalFlowGraph::CreateGraphNode::__anon26bd669d0702()
```

Лямбда AST · строки 1178–1180

```
1177 Захват лямбды — [this]
1179 Возвращает DisplayAmpPeakInDb.Get()
```

<a id="sym-100456"></a>

## UE::Audio::Insights::SSignalFlowGraph::CreateGraphNode::__anon26bd669d0802

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SSignalFlowGraph.cpp, строка 1182 · function

```
UE::Audio::Insights::SSignalFlowGraph::CreateGraphNode::__anon26bd669d0802()
```

Лямбда AST · строки 1182–1184

```
1181 Захват лямбды — [this]
1183 Возвращает Orientation
```

<a id="sym-100457"></a>

## UE::Audio::Insights::SSignalFlowGraph::CreateGraphNode::__anon26bd669d0902

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SSignalFlowGraph.cpp, строка 1186 · function

```
UE::Audio::Insights::SSignalFlowGraph::CreateGraphNode::__anon26bd669d0902(TSharedPtr<FSignalFlowDashboardEntry> SelectedEntry)
```

Лямбда AST · строки 1186–1188

```
1185 Захват лямбды — [this]
1187 Вызывает OnNodeSelected.ExecuteIfBound(SelectedEntry)
```

<a id="sym-100458"></a>

## UE::Audio::Insights::SSignalFlowGraph::CreateGraphNode::__anon26bd669d0a02

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SSignalFlowGraph.cpp, строка 1191 · function

```
UE::Audio::Insights::SSignalFlowGraph::CreateGraphNode::__anon26bd669d0a02()
```

Лямбда AST · строки 1191–1205

```
1190 Захват лямбды — [this, EntryKey]
1192 Объявляет — FAudioDeviceManager* AudioDeviceManager = FAudioDeviceManager::Get();
1193 Если (AudioDeviceManager == nullptr)
1195   Возвращает false
1198 Объявляет — const TSharedPtr<SSignalFlowGraphNode>* NodeWidget = NodeWidgets.Find(EntryKey);
1199 Если (NodeWidget == nullptr || !NodeWidget->IsValid())
1201   Возвращает false
1204 Возвращает AudioDeviceManager->GetDebugger().IsSubmixExplicitlySoloed((*NodeWidget)->GetAssetFName())
```

<a id="sym-100459"></a>

## UE::Audio::Insights::SSignalFlowGraph::CreateGraphNode::__anon26bd669d0b02

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SSignalFlowGraph.cpp, строка 1210 · function

```
UE::Audio::Insights::SSignalFlowGraph::CreateGraphNode::__anon26bd669d0b02()
```

Лямбда AST · строки 1210–1212

```
1209 Захват лямбды — [this]
1211 Возвращает bIsDraggingToMove
```

<a id="sym-100460"></a>

## UE::Audio::Insights::SSignalFlowGraph::CreateGraphNode::__anon26bd669d0c02

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SSignalFlowGraph.cpp, строка 1215 · function

```
UE::Audio::Insights::SSignalFlowGraph::CreateGraphNode::__anon26bd669d0c02()
```

Лямбда AST · строки 1215–1217

```
1214 Захват лямбды — [this]
1216 Возвращает ZoomScaleFactor
```

<a id="sym-100461"></a>

## UE::Audio::Insights::SSignalFlowGraph::CreateGraphNode::__anon26bd669d0d02

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SSignalFlowGraph.cpp, строка 1223 · function

```
FVector2D UE::Audio::Insights::SSignalFlowGraph::CreateGraphNode::__anon26bd669d0d02()
```

Лямбда AST · строки 1223–1232

```
1222 Захват лямбды — [this, EntryKey]
1224 Объявляет — const TSharedPtr<SSignalFlowGraphNode>* Node = NodeWidgets.Find(EntryKey);
1225 Если (Node && Node->IsValid())
1227   Вызывает (*Node)->UpdateNodeLayout()
1228   Возвращает (*Node)->GetCachedPositionInGraph()
1231 Возвращает FVector2D::ZeroVector
```

<a id="sym-100462"></a>

## UE::Audio::Insights::SSignalFlowGraph::CreateGraphNode::__anon26bd669d0e02

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SSignalFlowGraph.cpp, строка 1234 · function

```
FVector2D UE::Audio::Insights::SSignalFlowGraph::CreateGraphNode::__anon26bd669d0e02()
```

Лямбда AST · строки 1234–1242

```
1233 Захват лямбды — [this, EntryKey]
1235 Объявляет — const TSharedPtr<SSignalFlowGraphNode>* Node = NodeWidgets.Find(EntryKey);
1236 Если (Node && Node->IsValid())
1238   Возвращает (*Node)->GetDesiredSize()
1241 Возвращает FVector2D::ZeroVector
```

<a id="sym-100463"></a>

## UE::Audio::Insights::SSignalFlowGraph::FindRealNode

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SSignalFlowGraph.cpp, строка 1253 · function

```
TSharedPtr<SSignalFlowGraphNode> UE::Audio::Insights::SSignalFlowGraph::FindRealNode(const FSignalFlowEntryKey & EntryKey,const ENodeConnectionType ConnectionType) const
```

AST · строки 1253–1279

```
1255 Объявляет — const TSharedPtr<SSignalFlowGraphNode>* FoundNode = NodeWidgets.Find(EntryKey);
1256 Если (FoundNode && FoundNode->IsValid())
1258   Возвращает *FoundNode
1260 Иначе
1263   Объявляет — const FConnectedNodeKeys* FoundRealConnectionKeys = DummyToRealConnectionKeys.Find(EntryKey);
1264   Если (FoundRealConnectionKeys)
1266     Объявляет — const FSignalFlowEntryKey& LookupKey = ConnectionType == ENodeConnectionType::Input ? FoundRealConnectionKeys->RealInputKey : FoundRealConnectionKeys->RealOutputKey;
1269     Объявляет — const TSharedPtr<SSignalFlowGraphNode>* FoundConnectedNode = NodeWidgets.Find(LookupKey);
1271     Если (FoundConnectedNode && FoundConnectedNode->IsValid())
1273       Возвращает *FoundConnectedNode
1278 Возвращает nullptr
```

<a id="sym-100464"></a>

## UE::Audio::Insights::SSignalFlowGraph::FindRealNodeKey

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SSignalFlowGraph.cpp, строка 1281 · function

```
TOptional<FSignalFlowEntryKey> UE::Audio::Insights::SSignalFlowGraph::FindRealNodeKey(const FSignalFlowEntryKey & EntryKey,const ENodeConnectionType ConnectionType) const
```

AST · строки 1281–1290

```
1283 Объявляет — const TSharedPtr<SSignalFlowGraphNode> RealNode = FindRealNode(EntryKey, ConnectionType);
1284 Если (RealNode.IsValid() && RealNode->GetEntry().IsValid())
1286   Возвращает RealNode->GetNodeEntryKey()
1289 Возвращает NullOpt
```

<a id="sym-100465"></a>

## UE::Audio::Insights::SSignalFlowGraph::AnimateScrollTo

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SSignalFlowGraph.cpp, строка 1292 · function

```
SSignalFlowGraph::EAnimationResult UE::Audio::Insights::SSignalFlowGraph::AnimateScrollTo(const TSharedRef<SScrollBox> & ScrollBox,const FVector2D & ScrollToPos,const float DeltaTime)
```

AST · строки 1292–1307

```
1294 Объявляет — using namespace SSignalFlowGraphStyle;
1296 Объявляет — const FGeometry& ScrollBoxGeometry = ScrollBox->GetTickSpaceGeometry();
1297 Объявляет — const FVector2D CenterPos = ScrollBoxGeometry.GetLocalSize() * 0.5f;
1298 Объявляет — const FVector2D ScrollOffsetTarget = ScrollToPos - CenterPos;
1300 Объявляет — const EOrientation ScrollOrientation = ScrollBox->GetOrientation();
1301 Объявляет — const float TargetAlongOrientation = ScrollOrientation == EOrientation::Orient_Horizontal ? ScrollOffsetTarget.X : ScrollOffsetTarget.Y;
1303 Объявляет — const float ScrollOffset = FMath::FInterpTo(ScrollBox->GetScrollOffset(), TargetAlongOrientation, DeltaTime, AnimationSpeed);
1304 Вызывает ScrollBox->SetScrollOffset(ScrollOffset)
1306 Возвращает FMath::IsNearlyEqual(TargetAlongOrientation, ScrollOffset, ScrollAnimInRangeThreshold) ? EAnimationResult::Complete : EAnimationResult::InProgress
```

<a id="sym-100466"></a>

## UE::Audio::Insights::SSignalFlowGraph::OnRequestedContextMenu

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SSignalFlowGraph.cpp, строка 1310 · function

```
void UE::Audio::Insights::SSignalFlowGraph::OnRequestedContextMenu(const FPointerEvent & MouseEvent,const TSharedPtr<FSignalFlowDashboardEntry> Entry)
```

AST · строки 1310–1342

```
1312 Если (!Entry.IsValid())
1314   Завершает вызов без значения
1317 Вызывает AssetContextMenuHelper.SetAssetEntry(Entry)
1319 Объявляет — const TSharedPtr<SWidget> MenuContent = AssetContextMenuHelper.ContructContextMenuOptions();
1320 Если (MenuContent.IsValid())
1322   Объявляет — const FVector2D SummonLocation = MouseEvent.GetScreenSpacePosition();
1323   Объявляет — const FWidgetPath WidgetPath = MouseEvent.GetEventPath() != nullptr ? *MouseEvent.GetEventPath() : FWidgetPath();
1324   Записывает в GraphContextMenu значение FSlateApplication::Get().PushMenu(AsShared(), WidgetPath, MenuContent.ToSharedRef(), SummonLocation, FPopupTransitionEffect(FPopupTransitionEffect::ContextMenu))
1326   Если (GraphContextMenu.IsValid())
1328     Вызывает GraphContextMenu->GetOnMenuDismissed().AddSPLambda(this, [this](TSharedRef<IMenu> InMenu) { GraphContextMenu.Reset(); })
1333   Иначе
1335     Вызывает AssetContextMenuHelper.ResetAssetEntry()
1338 Иначе
1340   Вызывает AssetContextMenuHelper.ResetAssetEntry()
```

<a id="sym-100467"></a>

## UE::Audio::Insights::SSignalFlowGraph::OnRequestedContextMenu::__anon26bd669d0f02

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SSignalFlowGraph.cpp, строка 1329 · function

```
UE::Audio::Insights::SSignalFlowGraph::OnRequestedContextMenu::__anon26bd669d0f02(TSharedRef<IMenu> InMenu)
```

Лямбда AST · строки 1329–1331

```
1328 Захват лямбды — [this]
1330 Вызывает GraphContextMenu.Reset()
```

<a id="sym-100468"></a>

## UE::Audio::Insights::SSignalFlowGraphNode::Construct

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SSignalFlowGraphNode.cpp, строка 27 · function

```
void UE::Audio::Insights::SSignalFlowGraphNode::Construct(const SSignalFlowGraphNode::FArguments & InArgs)
```

AST · строки 27–182

```
29 Объявляет — using namespace SSignalFlowGraphStyle;
31 Записывает в Entry значение InArgs._Entry
32 Записывает в NodeDetailFilterSettings значение InArgs._NodeDetailFilterSettings
33 Записывает в PositionInGraph значение InArgs._PositionInGraph
34 Записывает в XPos значение InArgs._XPos
35 Записывает в YPos значение InArgs._YPos
36 Записывает в ZoomScaleFactor значение InArgs._ZoomScaleFactor
37 Записывает в IsSelected значение InArgs._IsSelected
38 Записывает в IsHighlighted значение InArgs._IsHighlighted
39 Записывает в ShowNodeDetails значение InArgs._ShowNodeDetails
40 Записывает в IsFilteredOutByText значение InArgs._IsFilteredOutByText
41 Записывает в DisplayAmpPeakInDb значение InArgs._DisplayAmpPeakInDb
42 Записывает в GraphOrientation значение InArgs._GraphOrientation
43 Записывает в OnNodeSelected значение InArgs._OnNodeSelected
45 Ветка препроцессора — #if WITH_EDITOR
46   Записывает в OnOpenContextMenu значение InArgs._OnOpenContextMenu
47   Записывает в GraphIsDraggingToMove значение InArgs._GraphIsDraggingToMove
50 Если (!Entry.IsValid())
52   Завершает вызов без значения
55 Записывает в NodeEntryKey значение Entry->GetSignalFlowEntryKey()
57 Ветка препроцессора — #if MUTE_SOLO_ENABLED
58   Записывает в IsDirectlySoloed значение InArgs._IsDirectlySoloed
60   Объявляет — const FSoftObjectPath AssetPath(Entry->Name);
61   Если (AssetPath.IsValid())
63     Записывает в AssetString значение AssetPath.GetAssetName()
64     Записывает в AssetFName значение AssetPath.GetAssetFName()
66   Иначе
68     Записывает в AssetString значение Entry->Name
69     Записывает в AssetFName значение FName(Entry->Name)
73 Операция — ChildSlot [ SAssignNew(SelectedNodeBorder, SBorder) .BorderImage(&GetNodeRoundedBoxBrush()) .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) .ColorAndOpacity_Lambda([this]() { return IsFilteredOutByText.Get(false) ? FLinearColor(NodeFilteredOutByTextDimming, NodeFilteredOutByTextDimming, NodeFilteredOutByTextDimming, 1.0f) : FLinearColor::White; }) .BorderBackgroundColor_Lambda([this]() { if (IsSelected.IsBound() && IsSelected.Get()) { return FStyleColors::AccentOrange.GetSpecifiedColor(); } if (IsHighlighted.IsBound() && IsHighlighted.Get()) { return FStyleColors::AccentPink.GetSpecifiedColor(); } return FLinearColor::Transparent; }) .Padding(SelectedNodeBorderThickness) [ SAssignNew(NodeBorder, SBorder) .BorderImage(&GetNodeRoundedBoxBrush()) .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) .BorderBackgroundColor(GetNodeAccentColor(NodeEntryKey.EntryType)) .Padding(NodeBorderThickness) .Content() [ SNew(SBorder) .BorderImage(&GetNodeRoundedBoxBrush()) .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) .BorderBackgroundColor_Lambda([this]() { return (IsSelected.IsBound() && IsSelected.Get()) ? FStyleColors::Header : FStyleColors::Panel; }) .Padding(0.0f, NodeBorderPadding, 0.0f, NodeBorderPadding) .Content() [ SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(NodeBorderPadding, 0.0f, NodeBorderPadding, 0.0f) .AutoHeight() [ CreateNodeName(InArgs) ] + SVerticalBox::Slot() .Padding(NodeBorderPadding + NodeDetailIndentationPadding, 0.0f, 0.0f, 0.0f) .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.0f) [ CreateNodeDetails() ] + SHorizontalBox::Slot() .HAlign(HAlign_Right) .VAlign(VAlign_Top) .AutoWidth() [ // In vertical mode, we want to ensure that we maintain padding on the RHS of the node when node details is on // We do this by drawing a box with no content inside. // In horizontal mode, this is replaced by SendLevelsVerticalBox, which is flush to the RHS SNew(SVerticalBox) .Visibility_Lambda([this]() { return GraphOrientation.Get() == EOrientation::Orient_Vertical && ShowNodeDetails.Get() ? EVisibility::Visible : EVisibility::Collapsed; }) + SVerticalBox::Slot() [ SNew(SBox) .WidthOverride(NodeBorderPadding) ] ] + SHorizontalBox::Slot() .HAlign(HAlign_Right) .VAlign(VAlign_Top) .AutoWidth() [ CreateSendOutputsVerticalContainer() ] ] + SVerticalBox::Slot() .HAlign(HAlign_Center) .VAlign(VAlign_Bottom) .AutoHeight() [ CreateSendOutputsHorizontalContainer() ] ] ] ] ]
```

<a id="sym-100469"></a>

## UE::Audio::Insights::SSignalFlowGraphNode::Construct::__anon8564daa30102

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SSignalFlowGraphNode.cpp, строка 80 · function

```
UE::Audio::Insights::SSignalFlowGraphNode::Construct::__anon8564daa30102()
```

Лямбда AST · строки 80–82

```
79 Захват лямбды — [this]
81 Возвращает IsFilteredOutByText.Get(false) ? FLinearColor(NodeFilteredOutByTextDimming, NodeFilteredOutByTextDimming, NodeFilteredOutByTextDimming, 1.0f) : FLinearColor::White
```

<a id="sym-100470"></a>

## UE::Audio::Insights::SSignalFlowGraphNode::Construct::__anon8564daa30202

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SSignalFlowGraphNode.cpp, строка 84 · function

```
UE::Audio::Insights::SSignalFlowGraphNode::Construct::__anon8564daa30202()
```

Лямбда AST · строки 84–96

```
83 Захват лямбды — [this]
85 Если (IsSelected.IsBound() && IsSelected.Get())
87   Возвращает FStyleColors::AccentOrange.GetSpecifiedColor()
90 Если (IsHighlighted.IsBound() && IsHighlighted.Get())
92   Возвращает FStyleColors::AccentPink.GetSpecifiedColor()
95 Возвращает FLinearColor::Transparent
```

<a id="sym-100471"></a>

## UE::Audio::Insights::SSignalFlowGraphNode::Construct::__anon8564daa30302

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SSignalFlowGraphNode.cpp, строка 112 · function

```
UE::Audio::Insights::SSignalFlowGraphNode::Construct::__anon8564daa30302()
```

Лямбда AST · строки 112–114

```
111 Захват лямбды — [this]
113 Возвращает (IsSelected.IsBound() && IsSelected.Get()) ? FStyleColors::Header : FStyleColors::Panel
```

<a id="sym-100472"></a>

## UE::Audio::Insights::SSignalFlowGraphNode::Construct::__anon8564daa30402

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SSignalFlowGraphNode.cpp, строка 149 · function

```
UE::Audio::Insights::SSignalFlowGraphNode::Construct::__anon8564daa30402()
```

Лямбда AST · строки 149–153

```
148 Захват лямбды — [this]
150 Возвращает GraphOrientation.Get() == EOrientation::Orient_Vertical && ShowNodeDetails.Get() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-100473"></a>

## UE::Audio::Insights::SSignalFlowGraphNode::OnMouseButtonDown

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SSignalFlowGraphNode.cpp, строка 184 · function

```
FReply UE::Audio::Insights::SSignalFlowGraphNode::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 184–200

```
186 Если (MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton)
188   Если (Entry.IsValid())
190     Объявляет — const bool bShouldToggleOff = !MouseEvent.IsShiftDown() && IsSelected.IsBound() && IsSelected.Get();
191     Вызывает OnNodeSelected.ExecuteIfBound(bShouldToggleOff ? nullptr : Entry)
194   Возвращает FReply::Handled()
196 Иначе
198   Возвращает SCompoundWidget::OnMouseButtonDown(MyGeometry, MouseEvent)
```

<a id="sym-100474"></a>

## UE::Audio::Insights::SSignalFlowGraphNode::OnMouseButtonUp

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SSignalFlowGraphNode.cpp, строка 203 · function

```
FReply UE::Audio::Insights::SSignalFlowGraphNode::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 203–219

```
205 Если (MouseEvent.GetEffectingButton() == EKeys::RightMouseButton)
207   Если (Entry.IsValid() && !GraphIsDraggingToMove.Get())
209     Объявляет — const TObjectPtr<UObject> ObjectPtr = Entry->GetObject();
210     Если (ObjectPtr && ObjectPtr->IsAsset())
212       Вызывает OnOpenContextMenu.ExecuteIfBound(MouseEvent, Entry)
213       Возвращает FReply::Handled()
218 Возвращает SCompoundWidget::OnMouseButtonUp(MyGeometry, MouseEvent)
```

<a id="sym-100475"></a>

## UE::Audio::Insights::SSignalFlowGraphNode::ComputeDesiredSize

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SSignalFlowGraphNode.cpp, строка 222 · function

```
FVector2D UE::Audio::Insights::SSignalFlowGraphNode::ComputeDesiredSize(float InLayoutScaleMultiplier) const
```

AST · строки 222–263

```
224 Объявляет — using namespace SSignalFlowGraphStyle;
226 Объявляет — int32 NumParamsVisible = 0;
227 Если (NodeDetailFilterSettings)
229   Если (bNodeDetailsAreExpanded)
231     Объявляет — const TSet<ESignalFlowNodeDetailParam> IgnoredParams { ESignalFlowNodeDetailParam::SendOutputVolume };
232     Записывает в NumParamsVisible значение NodeDetailFilterSettings->GetNumVisibleParams(IgnoredParams)
235   Иначе
235     Если (Entry.IsValid() && Entry->Amplitude.IsSet())
237       Записывает в NumParamsVisible значение 1
241 Объявляет — const int32 NumOutputPinsShowing = SendLabels.Num();
242 Объявляет — const FVector2D Size = SCompoundWidget::ComputeDesiredSize(InLayoutScaleMultiplier);
244 Если (GraphOrientation.Get() == EOrientation::Orient_Horizontal)
246   Объявляет — const int32 MaxNumParamRows = FMath::Max(NumParamsVisible, NumOutputPinsShowing);
248   Объявляет — const FVector2D ClampedSize = { FMath::Min(Size.X, NodeMaxWidth), FMath::Min(Size.Y, GetNodeMaxHeight(MaxNumParamRows, ShowNodeDetails.Get(), ZoomScaleFactor.Get())) };
249   Возвращает ClampedSize
251 Иначе
253   Объявляет — const float PinSectionWidth = SendLevelsHorizontalBox.IsValid() ? SendLevelsHorizontalBox->GetDesiredSize().X : 0.0f;
254   Объявляет — const float OutputPinSectionHeight = SendLevelsHorizontalBox.IsValid() ? SendLevelsHorizontalBox->GetDesiredSize().Y : 0.0f;
257   Объявляет — const float ScaledMaxWidth = FMath::Max(NodeMaxWidth, PinSectionWidth);
258   Объявляет — const float TotalMaxHeight = GetNodeMaxHeight(NumParamsVisible, ShowNodeDetails.Get(), ZoomScaleFactor.Get()) + OutputPinSectionHeight;
260   Объявляет — const FVector2D ClampedSize = { FMath::Min(Size.X, ScaledMaxWidth), FMath::Min(Size.Y, TotalMaxHeight) };
261   Возвращает ClampedSize
```

<a id="sym-100476"></a>

## UE::Audio::Insights::SSignalFlowGraphNode::GetLocalInputPos

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SSignalFlowGraphNode.cpp, строка 265 · function

```
FVector2D UE::Audio::Insights::SSignalFlowGraphNode::GetLocalInputPos() const
```

AST · строки 265–283

```
267 Объявляет — using namespace SSignalFlowGraphStyle;
269 Объявляет — const FVector2D Size = GetDesiredSize();
271 Если (GraphOrientation.IsBound() && GraphOrientation.Get() == EOrientation::Orient_Horizontal)
274   Возвращает (FVector2D{ CachedPositionInGraph.X, CachedPositionInGraph.Y + (Size.Y * 0.5f) } * ZoomScaleFactor.Get()) + FVector2D{ SelectedNodeBorderThickness, 0.0f }
277 Иначе
280   Возвращает (FVector2D{ CachedPositionInGraph.X + (Size.X * 0.5f), CachedPositionInGraph.Y } * ZoomScaleFactor.Get()) + FVector2D{ 0.0f, SelectedNodeBorderThickness }
```

<a id="sym-100477"></a>

## UE::Audio::Insights::SSignalFlowGraphNode::GetLocalCenteredOutputPos

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SSignalFlowGraphNode.cpp, строка 285 · function

```
FVector2D UE::Audio::Insights::SSignalFlowGraphNode::GetLocalCenteredOutputPos() const
```

AST · строки 285–303

```
287 Объявляет — using namespace SSignalFlowGraphStyle;
289 Объявляет — const FVector2D Size = GetDesiredSize();
291 Если (GraphOrientation.IsBound() && GraphOrientation.Get() == EOrientation::Orient_Horizontal)
294   Возвращает (FVector2D{ CachedPositionInGraph.X + Size.X, CachedPositionInGraph.Y + (Size.Y / 2.0f) } * ZoomScaleFactor.Get()) - FVector2D{ SelectedNodeBorderThickness, 0.0f }
297 Иначе
300   Возвращает (FVector2D{ CachedPositionInGraph.X + (Size.X / 2.0f), CachedPositionInGraph.Y + Size.Y } * ZoomScaleFactor.Get()) - FVector2D{ 0.0f, SelectedNodeBorderThickness }
```

<a id="sym-100478"></a>

## UE::Audio::Insights::SSignalFlowGraphNode::GetLocalSendLabelPos

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SSignalFlowGraphNode.cpp, строка 305 · function

```
FVector2D UE::Audio::Insights::SSignalFlowGraphNode::GetLocalSendLabelPos(const FSignalFlowEntryKey & ReceiverEntryKey,const int32 LabelIndex) const
```

AST · строки 305–350

```
307 Объявляет — using namespace SSignalFlowGraphStyle;
309 Объявляет — const FVector2D OutputPos = GetLocalCenteredOutputPos();
310 Если (!NodeLabelHorizontalBox.IsValid() || !SendLabelsAreVisible())
312   Возвращает OutputPos
315 Объявляет — const TSharedRef<SSignalFlowGraphSendLabel>* SendLabelWidget = SendLabels.Find(ReceiverEntryKey);
316 Если (SendLabelWidget == nullptr)
318   Возвращает OutputPos
321 Объявляет — constexpr float BorderThicknessYOffset = (SelectedNodeBorderThickness * 0.5f) + (NodeBorderThickness * 0.5f);
323 Объявляет — const FVector2D SendLabelWidgetSize = (*SendLabelWidget)->GetDesiredSize();
325 Объявляет — float XPosInGraph;
326 Объявляет — float YPosInGraph;
328 Если (GraphOrientation.Get() == EOrientation::Orient_Horizontal)
330   Записывает в XPosInGraph значение OutputPos.X
332   Объявляет — const float NodeLabelHeight = NodeLabelHorizontalBox->GetDesiredSize().Y + NodeBorderPadding;
333   Объявляет — const float YOffsetToLabelAreaInGraph = CachedPositionInGraph.Y + NodeLabelHeight;
334   Объявляет — const float YOffsetInLabelList = ((SendLabelWidgetSize.Y + NodeDetailVerticalPadding) * LabelIndex) + NodeDetailVerticalPadding;
335   Объявляет — const float HalfLabelHeight = (SendLabelWidgetSize.Y * 0.5f);
337   Записывает в YPosInGraph значение ((YOffsetToLabelAreaInGraph + YOffsetInLabelList + HalfLabelHeight) * ZoomScaleFactor.Get()) + BorderThicknessYOffset
339 Иначе
341   Записывает в YPosInGraph значение OutputPos.Y
343   Объявляет — const float SendLabelWidth = SendLabelWidgetSize.X + SendLabelPadding;
344   Объявляет — const float XOffset = (SendLabelWidth * (LabelIndex + 1)) - ((SendLabelWidth * SendLabels.Num()) * 0.5f) - (SendLabelWidth * 0.5f);
345   Записывает в XPosInGraph значение OutputPos.X + (XOffset * ZoomScaleFactor.Get())
348 Объявляет — const FVector2D SendLabelPosition(XPosInGraph, YPosInGraph);
349 Возвращает SendLabelPosition
```

<a id="sym-100479"></a>

## UE::Audio::Insights::SSignalFlowGraphNode::GetNumSendLabels

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SSignalFlowGraphNode.cpp, строка 352 · function

```
int32 UE::Audio::Insights::SSignalFlowGraphNode::GetNumSendLabels() const
```

Возвращает результат SendLabels.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 352–355

```
354 Возвращает SendLabels.Num()
```

<a id="sym-100480"></a>

## UE::Audio::Insights::SSignalFlowGraphNode::UpdateNodeLayout

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SSignalFlowGraphNode.cpp, строка 357 · function

```
void UE::Audio::Insights::SSignalFlowGraphNode::UpdateNodeLayout()
```

AST · строки 357–374

```
359 Объявляет — using namespace SSignalFlowGraphStyle;
362 Если (SelectedNodeBorder.IsValid())
364   Вызывает SelectedNodeBorder->SetPadding(SelectedNodeBorderThickness / ZoomScaleFactor.Get())
367 Если (NodeBorder.IsValid())
369   Вызывает NodeBorder->SetPadding(NodeBorderThickness / ZoomScaleFactor.Get())
373 Записывает в CachedPositionInGraph значение PositionInGraph.Get()
```

<a id="sym-100481"></a>

## UE::Audio::Insights::SSignalFlowGraphNode::GetCachedPositionInGraph

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SSignalFlowGraphNode.cpp, строка 376 · function

```
FVector2D UE::Audio::Insights::SSignalFlowGraphNode::GetCachedPositionInGraph() const
```

AST · строки 376–379

```
378 Возвращает CachedPositionInGraph
```

<a id="sym-100482"></a>

## UE::Audio::Insights::SSignalFlowGraphNode::SetSendLabelWidgets

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SSignalFlowGraphNode.cpp, строка 381 · function

```
void UE::Audio::Insights::SSignalFlowGraphNode::SetSendLabelWidgets(const TSet<FSignalFlowEntryKey> & ReceiverEntryKeys)
```

AST · строки 381–442

```
383 Объявляет — using namespace SSignalFlowGraphStyle;
386 Перебор — for (const FSignalFlowEntryKey& ReceiverKey : ReceiverEntryKeys)
388   Вызывает CreateSendLabelWidget(ReceiverKey)
392 Цикл — for (auto Itr = SendLabels.CreateIterator(); Itr; ++Itr)
394   Если (!ReceiverEntryKeys.Contains(Itr->Key))
396     Вызывает Itr.RemoveCurrent()
402 Если (SendLevelsVerticalBox.IsValid())
404   Вызывает SendLevelsVerticalBox->ClearChildren()
407 Если (SendLevelsHorizontalBox.IsValid())
409   Вызывает SendLevelsHorizontalBox->ClearChildren()
412 Перебор — for (const FSignalFlowEntryKey& ReceiverKey : ReceiverEntryKeys)
414   Объявляет — const TSharedRef<SSignalFlowGraphSendLabel>* SendLabelWidget = SendLabels.Find(ReceiverKey);
415   Если (SendLabelWidget == nullptr)
417     Переходит к следующей итерации — continue;
420   Если (SendLevelsVerticalBox.IsValid())
422     Операция — SendLevelsVerticalBox->AddSlot() .Padding(SendLabelPadding, NodeDetailVerticalPadding, 0.0f, 0.0f) .VAlign(VAlign_Top) .HAlign(HAlign_Right) [ *SendLabelWidget ]
431   Если (SendLevelsHorizontalBox.IsValid())
433     Операция — SendLevelsHorizontalBox->AddSlot() .Padding(SendLabelPadding * 0.5f, NodeDetailVerticalPadding, SendLabelPadding * 0.5f, 0.0f) .VAlign(VAlign_Center) .HAlign(HAlign_Center) [ *SendLabelWidget ]
```

<a id="sym-100483"></a>

## UE::Audio::Insights::SSignalFlowGraphNode::CreateSendLabelWidget

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SSignalFlowGraphNode.cpp, строка 444 · function

```
void UE::Audio::Insights::SSignalFlowGraphNode::CreateSendLabelWidget(const FSignalFlowEntryKey & ReceiverEntryKey)
```

AST · строки 444–481

```
446 Объявляет — using namespace SSignalFlowGraphStyle;
448 Если (SendLabels.Contains(ReceiverEntryKey))
450   Завершает вызов без значения
453 Объявляет — TSharedPtr<SSignalFlowGraphSendLabel> SendLabelWidget = SNew(SSignalFlowGraphSendLabel) .PixelSnappingMethod(EWidgetPixelSnapping::SnapToPixel) .ToolTipText(LOCTEXT("SignalFlowGraph_NodeDetails_SendLabelTooltip", "Send Output Volume")) .ReceiverEntryType(ReceiverEntryKey.EntryType) .SendLevel_Lambda([this, ReceiverEntryKey]() -> TOptional<float> { if (Entry.IsValid()) { const FSignalFlowOutputData* SendInfo = Entry->Outputs.Find(ReceiverEntryKey); if (SendInfo && SendInfo->SendLevel.IsSet()) { return SendInfo->SendLevel; } else if (Entry->LinkedSoundSources.Contains(ReceiverEntryKey) || Entry->LinkedBusPatchOutputs.Contains(ReceiverEntryKey) || Entry->LinkedBusPatchInputs.Contains(ReceiverEntryKey)) { // Source buses, bus patch outputs and bus patch inputs always have a send value of 1.0 return 1.0f; } } return NullOpt; }) .GraphOrientation(GraphOrientation) .ZoomScaleFactor(ZoomScaleFactor);
480 Вызывает SendLabels.Add(ReceiverEntryKey, SendLabelWidget.ToSharedRef())
```

<a id="sym-100484"></a>

## UE::Audio::Insights::SSignalFlowGraphNode::CreateSendLabelWidget::__anon8564daa30502

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SSignalFlowGraphNode.cpp, строка 458 · function

```
TOptional<float> UE::Audio::Insights::SSignalFlowGraphNode::CreateSendLabelWidget::__anon8564daa30502()
```

Лямбда AST · строки 458–476

```
457 Захват лямбды — [this, ReceiverEntryKey]
459 Если (Entry.IsValid())
461   Объявляет — const FSignalFlowOutputData* SendInfo = Entry->Outputs.Find(ReceiverEntryKey);
462   Если (SendInfo && SendInfo->SendLevel.IsSet())
464     Возвращает SendInfo->SendLevel
466   Иначе
466     Если (Entry->LinkedSoundSources.Contains(ReceiverEntryKey) || Entry->LinkedBusPatchOutputs.Contains(ReceiverEntryKey) || Entry->LinkedBusPatchInputs.Contains(ReceiverEntryKey))
471       Возвращает 1.0f
475 Возвращает NullOpt
```

<a id="sym-100485"></a>

## UE::Audio::Insights::SSignalFlowGraphNode::RemoveSendLabelWidget

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SSignalFlowGraphNode.cpp, строка 483 · function

```
void UE::Audio::Insights::SSignalFlowGraphNode::RemoveSendLabelWidget(const FSignalFlowEntryKey & ReceiverEntryKey)
```

AST · строки 483–502

```
485 Объявляет — TSharedRef<SSignalFlowGraphSendLabel>* SendLabelWidget = SendLabels.Find(ReceiverEntryKey);
486 Если (SendLabelWidget == nullptr)
488   Завершает вызов без значения
491 Если (SendLevelsVerticalBox.IsValid())
493   Вызывает SendLevelsVerticalBox->RemoveSlot(*SendLabelWidget)
496 Если (SendLevelsHorizontalBox.IsValid())
498   Вызывает SendLevelsHorizontalBox->RemoveSlot(*SendLabelWidget)
501 Вызывает SendLabels.Remove(ReceiverEntryKey)
```

<a id="sym-100486"></a>

## UE::Audio::Insights::SSignalFlowGraphNode::ContainsSendLabel

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SSignalFlowGraphNode.cpp, строка 504 · function

```
bool UE::Audio::Insights::SSignalFlowGraphNode::ContainsSendLabel(const FSignalFlowEntryKey & ReceiverEntryKey) const
```

Возвращает результат SendLabels.Contains с аргументами ReceiverEntryKey. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 504–507

```
506 Возвращает SendLabels.Contains(ReceiverEntryKey)
```

<a id="sym-100487"></a>

## UE::Audio::Insights::SSignalFlowGraphNode::CreateNodeName

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SSignalFlowGraphNode.cpp, строка 509 · function

```
TSharedRef<SHorizontalBox> UE::Audio::Insights::SSignalFlowGraphNode::CreateNodeName(const SSignalFlowGraphNode::FArguments & InArgs)
```

AST с фрагментами · строки 509–642

```
511 Объявляет — using namespace SSignalFlowGraphStyle;
513 Возвращает SAssignNew(NodeLabelHorizontalBox, SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(0.0f, 0.0f, 4.0f, 0.0f) [ SNew(SImage) .Image(FSlateStyle::Get().CreateIcon(InArgs._Entry->IconName).GetIcon()) .ToolTipText(InArgs._DisplayName) .ColorAndOpacity(GetNodeAccentColor(NodeEntryKey.EntryType)) ] + SHorizontalBox::Slot() .FillWidth(1.0f) [ SNew(STextBlock) .Text(InArgs._DisplayName) .ToolTipText(InArgs._DisplayName) .Justification(ETextJustify::Left) .OverflowPolicy(ETextOverflowPolicy::Ellipsis) .Clipping(EWidgetClipping::ClipToBounds) ]
536 Ветка препроцессора — #if MUTE_SOLO_ENABLED
537   Операция — + SHorizontalBox::Slot() .AutoWidth() .Padding(4.0f, 0.0f, 0.0f, 0.0f) [ SNew(SCheckBox) .Style(&FSlateStyle::Get().GetWidgetStyle<FCheckBoxStyle>("SoundDashboard.MuteSoloButton")) .Visibility_Lambda([this]() { return IsMuteSoloAvailableForNode() ? EVisibility::Visible : EVisibility::Collapsed; }) .IsChecked(ECheckBoxState::Unchecked) .OnCheckStateChanged_Lambda([this](ECheckBoxState) { ToggleMute(); }) [ SNew(SImage) .Image(FSlateStyle::Get().CreateIcon("AudioInsights.Icon.SoundDashboard.Mute").GetIcon()) .ToolTipText(LOCTEXT("SignalFlowGraph_MuteNode", "Mute this node.\nMute will apply to all instances of an asset.")) .ColorAndOpacity_Lambda([this]() { if (GetMuteSoloState().bIsMuted) { return FStyleColors::AccentBlue; } // A submix can be explicitly soloed and muted at the same time // It won't be muted in this scenario, but we still want to flag // that the explicit mute state is stored if (FAudioDeviceManager* AudioDeviceManager = FAudioDeviceManager::Get()) { const ::Audio::FAudioDebugger& Debugger = AudioDeviceManager->GetDebugger(); if (Debugger.IsSubmixExplicitlyMuted(AssetFName)) { return FSlateColor(FStyleColors::AccentBlue.GetSpecifiedColor().CopyWithNewOpacity(MuteSoloLowerAlpha)); } } return FStyleColors::White25; }) ] ] + SHorizontalBox::Slot() .AutoWidth() .Padding(0.0f, 0.0f, 4.0f, 0.0f) [ SNew(SCheckBox) .Style(&FSlateStyle::Get().GetWidgetStyle<FCheckBoxStyle>("SoundDashboard.MuteSoloButton")) .Visibility_Lambda([this]() { return IsMuteSoloAvailableForNode() ? EVisibility::Visible : EVisibility::Collapsed; }) .IsChecked(ECheckBoxState::Unchecked) .OnCheckStateChanged_Lambda([this](ECheckBoxState) { ToggleSolo(); }) [ SNew(SImage) .Image(FSlateStyle::Get().CreateIcon("AudioInsights.Icon.SoundDashboard.Solo").GetIcon()) .ToolTipText(NodeEntryKey.EntryType == ESignalFlowEntryType::Submix ? LOCTEXT("SignalFlowGraph_SoloSubmixNode", "Solo this node.\nSolo will apply to all submixes connected to this node.") : LOCTEXT("SignalFlowGraph_SoloNode", "Solo this node.\nSolo will apply to all instances of an asset.")) .ColorAndOpacity_Lambda([this]() { const FMuteSoloStates MuteSoloState = GetMuteSoloState(); if (!MuteSoloState.bIsSoloed) { return FSlateColor(FStyleColors::White25); } if (GetNodeEntryKey().EntryType == ESignalFlowEntryType::Submix) { return IsDirectlySoloed.Get(false) ? FSlateColor(FStyleColors::AccentYellow) : FSlateColor(FStyleColors::AccentYellow.GetSpecifiedColor().CopyWithNewOpacity(MuteSoloLowerAlpha)); } else { return FSlateColor(FStyleColors::AccentYellow); } }) ] ]
621 Операция — + SHorizontalBox::Slot() .AutoWidth() .MinSize(12.0f) .MaxSize(12.0f) .Padding(4.0f, 0.0f, 0.0f, 0.0f) [ SNew(SCheckBox) .Style(&FSlateStyle::Get().GetWidgetStyle<FCheckBoxStyle>("AudioInsights.LeftExpandArrowToggle")) .Visibility_Lambda([this]() { return NodeDetailsExpanderArrowIsEnabled() ? EVisibility::Visible : EVisibility::Collapsed; }) .IsChecked_Lambda([this]() { return bNodeDetailsAreExpanded ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) .OnCheckStateChanged_Lambda([this](const ECheckBoxState CheckboxState) { bNodeDetailsAreExpanded = CheckboxState == ECheckBoxState::Checked; }) ]
```

<a id="sym-100488"></a>

## UE::Audio::Insights::SSignalFlowGraphNode::CreateNodeName::__anon8564daa30602

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SSignalFlowGraphNode.cpp, строка 544 · function

```
UE::Audio::Insights::SSignalFlowGraphNode::CreateNodeName::__anon8564daa30602()
```

Лямбда AST · строки 544–546

```
543 Захват лямбды — [this]
545 Возвращает IsMuteSoloAvailableForNode() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-100489"></a>

## UE::Audio::Insights::SSignalFlowGraphNode::CreateNodeName::__anon8564daa30702

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SSignalFlowGraphNode.cpp, строка 549 · function

```
UE::Audio::Insights::SSignalFlowGraphNode::CreateNodeName::__anon8564daa30702(ECheckBoxState)
```

Лямбда AST · строки 549–551

```
548 Захват лямбды — [this]
550 Вызывает ToggleMute()
```

<a id="sym-100490"></a>

## UE::Audio::Insights::SSignalFlowGraphNode::CreateNodeName::__anon8564daa30802

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SSignalFlowGraphNode.cpp, строка 557 · function

```
UE::Audio::Insights::SSignalFlowGraphNode::CreateNodeName::__anon8564daa30802()
```

Лямбда AST · строки 557–576

```
556 Захват лямбды — [this]
558 Если (GetMuteSoloState().bIsMuted)
560   Возвращает FStyleColors::AccentBlue
566 Если (FAudioDeviceManager* AudioDeviceManager = FAudioDeviceManager::Get())
568   Объявляет — const ::Audio::FAudioDebugger& Debugger = AudioDeviceManager->GetDebugger();
569   Если (Debugger.IsSubmixExplicitlyMuted(AssetFName))
571     Возвращает FSlateColor(FStyleColors::AccentBlue.GetSpecifiedColor().CopyWithNewOpacity(MuteSoloLowerAlpha))
575 Возвращает FStyleColors::White25
```

<a id="sym-100491"></a>

## UE::Audio::Insights::SSignalFlowGraphNode::CreateNodeName::__anon8564daa30902

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SSignalFlowGraphNode.cpp, строка 587 · function

```
UE::Audio::Insights::SSignalFlowGraphNode::CreateNodeName::__anon8564daa30902()
```

Лямбда AST · строки 587–589

```
586 Захват лямбды — [this]
588 Возвращает IsMuteSoloAvailableForNode() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-100492"></a>

## UE::Audio::Insights::SSignalFlowGraphNode::CreateNodeName::__anon8564daa30a02

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SSignalFlowGraphNode.cpp, строка 592 · function

```
UE::Audio::Insights::SSignalFlowGraphNode::CreateNodeName::__anon8564daa30a02(ECheckBoxState)
```

Лямбда AST · строки 592–594

```
591 Захват лямбды — [this]
593 Вызывает ToggleSolo()
```

<a id="sym-100493"></a>

## UE::Audio::Insights::SSignalFlowGraphNode::CreateNodeName::__anon8564daa30b02

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SSignalFlowGraphNode.cpp, строка 601 · function

```
UE::Audio::Insights::SSignalFlowGraphNode::CreateNodeName::__anon8564daa30b02()
```

Лямбда AST · строки 601–616

```
600 Захват лямбды — [this]
602 Объявляет — const FMuteSoloStates MuteSoloState = GetMuteSoloState();
603 Если (!MuteSoloState.bIsSoloed)
605   Возвращает FSlateColor(FStyleColors::White25)
608 Если (GetNodeEntryKey().EntryType == ESignalFlowEntryType::Submix)
610   Возвращает IsDirectlySoloed.Get(false) ? FSlateColor(FStyleColors::AccentYellow) : FSlateColor(FStyleColors::AccentYellow.GetSpecifiedColor().CopyWithNewOpacity(MuteSoloLowerAlpha))
612 Иначе
614   Возвращает FSlateColor(FStyleColors::AccentYellow)
```

<a id="sym-100494"></a>

## UE::Audio::Insights::SSignalFlowGraphNode::CreateNodeName::__anon8564daa30c02

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SSignalFlowGraphNode.cpp, строка 630 · function

```
UE::Audio::Insights::SSignalFlowGraphNode::CreateNodeName::__anon8564daa30c02()
```

Лямбда AST · строки 630–632

```
629 Захват лямбды — [this]
631 Возвращает NodeDetailsExpanderArrowIsEnabled() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-100495"></a>

## UE::Audio::Insights::SSignalFlowGraphNode::CreateNodeName::__anon8564daa30d02

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SSignalFlowGraphNode.cpp, строка 634 · function

```
UE::Audio::Insights::SSignalFlowGraphNode::CreateNodeName::__anon8564daa30d02()
```

Лямбда AST · строки 634–636

```
633 Захват лямбды — [this]
635 Возвращает bNodeDetailsAreExpanded ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-100496"></a>

## UE::Audio::Insights::SSignalFlowGraphNode::CreateNodeName::__anon8564daa30e02

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SSignalFlowGraphNode.cpp, строка 638 · function

```
UE::Audio::Insights::SSignalFlowGraphNode::CreateNodeName::__anon8564daa30e02(const ECheckBoxState CheckboxState)
```

Лямбда AST · строки 638–640

```
637 Захват лямбды — [this]
639 Записывает в bNodeDetailsAreExpanded значение CheckboxState == ECheckBoxState::Checked
```

<a id="sym-100497"></a>

## UE::Audio::Insights::SSignalFlowGraphNode::CreateNodeDetails

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SSignalFlowGraphNode.cpp, строка 644 · function

```
TSharedRef<SVerticalBox> UE::Audio::Insights::SSignalFlowGraphNode::CreateNodeDetails() const
```

AST · строки 644–720

```
646 Объявляет — using namespace SSignalFlowGraphStyle;
648 Возвращает SNew(SVerticalBox) .Visibility_Lambda([this]() { return ShowNodeDetails.Get() ? EVisibility::Visible : EVisibility::Collapsed; }) + SVerticalBox::Slot() .Padding(0.0f, NodeDetailVerticalPadding, 0.0f, 0.0f) .AutoHeight() [ CreateNodeDetailsRow(ESignalFlowNodeDetailParam::Amplitude) ] + SVerticalBox::Slot() .Padding(0.0f, NodeDetailVerticalPadding, 0.0f, 0.0f) .AutoHeight() [ CreateNodeDetailsRow(ESignalFlowNodeDetailParam::Volume) ] + SVerticalBox::Slot() .Padding(0.0f, NodeDetailVerticalPadding, 0.0f, 0.0f) .AutoHeight() [ CreateNodeDetailsRow(ESignalFlowNodeDetailParam::Pitch) ] + SVerticalBox::Slot() .Padding(0.0f, NodeDetailVerticalPadding, 0.0f, 0.0f) .AutoHeight() [ CreateNodeDetailsRow(ESignalFlowNodeDetailParam::LPFFreq) ] + SVerticalBox::Slot() .Padding(0.0f, NodeDetailVerticalPadding, 0.0f, 0.0f) .AutoHeight() [ CreateNodeDetailsRow(ESignalFlowNodeDetailParam::HPFFreq) ] + SVerticalBox::Slot() .Padding(0.0f, NodeDetailVerticalPadding, 0.0f, 0.0f) .AutoHeight() [ CreateNodeDetailsRow(ESignalFlowNodeDetailParam::Priority) ] + SVerticalBox::Slot() .Padding(0.0f, NodeDetailVerticalPadding, 0.0f, 0.0f) .AutoHeight() [ CreateNodeDetailsRow(ESignalFlowNodeDetailParam::Distance) ] + SVerticalBox::Slot() .Padding(0.0f, NodeDetailVerticalPadding, 0.0f, 0.0f) .AutoHeight() [ CreateNodeDetailsRow(ESignalFlowNodeDetailParam::Attenuation) ] + SVerticalBox::Slot() .Padding(0.0f, NodeDetailVerticalPadding, 0.0f, 0.0f) .AutoHeight() [ CreateNodeDetailsRow(ESignalFlowNodeDetailParam::RelativeRenderCost) ] + SVerticalBox::Slot() .Padding(0.0f, NodeDetailVerticalPadding, 0.0f, 0.0f) .AutoHeight() [ CreateNodeDetailsRow(ESignalFlowNodeDetailParam::AudioComponentName) ]
```

<a id="sym-100498"></a>

## UE::Audio::Insights::SSignalFlowGraphNode::CreateNodeDetails::__anon8564daa30f02

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SSignalFlowGraphNode.cpp, строка 649 · function

```
UE::Audio::Insights::SSignalFlowGraphNode::CreateNodeDetails::__anon8564daa30f02()
```

Лямбда AST · строки 649–649

```
649 Захват лямбды — [this]
649 Возвращает ShowNodeDetails.Get() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-100499"></a>

## UE::Audio::Insights::SSignalFlowGraphNode::CreateNodeDetailsRow

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SSignalFlowGraphNode.cpp, строка 722 · function

```
TSharedRef<SHorizontalBox> UE::Audio::Insights::SSignalFlowGraphNode::CreateNodeDetailsRow(const ESignalFlowNodeDetailParam ParamType) const
```

AST · строки 722–785

```
724 Объявляет — using namespace SSignalFlowGraphStyle;
726 Возвращает SNew(SHorizontalBox) .Visibility_Lambda([this, ParamType]() { const bool bParamIsFiltered = NodeDetailFilterSettings && NodeDetailFilterSettings->GetParameterIsVisible(ParamType); const bool bParamIsHiddenByExpander = !bNodeDetailsAreExpanded && ParamType != ESignalFlowNodeDetailParam::Amplitude; if (!bParamIsFiltered || bParamIsHiddenByExpander || !Entry.IsValid()) { return EVisibility::Collapsed; } const bool bHasValue = GetNodeDetailParamValue(Entry, ParamType).IsSet() || GetNodeDetailParamStringValue(Entry, ParamType).IsSet(); return bHasValue ? EVisibility::Visible : EVisibility::Collapsed; }) + SHorizontalBox::Slot() .Padding(0.0f, 0.0f, 4.0f, 0.0f) .AutoWidth() [ SNew(SImage) .Image(FSlateStyle::Get().CreateIcon("AudioInsights.Icon.SignalFlow.Pill").GetIcon()) .ColorAndOpacity(GetNodeDetailParamColor(ParamType)) ] + SHorizontalBox::Slot() .FillWidth(1.0f) [ SNew(STextBlock) .Text_Lambda([this, ParamType]() { const TOptional<FString> StringValueOpt = GetNodeDetailParamStringValue(Entry, ParamType); if (StringValueOpt.IsSet()) { return FText::Format(GetNodeDetailDisplayName(ParamType), FText::FromString(StringValueOpt.GetValue())); } const TOptional<float> ParamValueOpt = GetNodeDetailParamValue(Entry, ParamType); if (!ParamValueOpt.IsSet()) { return FText::GetEmpty(); } if (ParamType == ESignalFlowNodeDetailParam::Amplitude && DisplayAmpPeakInDb.Get() == true) { return FText::Format(GetNodeDetailDisplayName(ParamType), AudioInsightsUtils::ConvertToDecibelsText(ParamValueOpt.GetValue())); } if (ParamType == ESignalFlowNodeDetailParam::Priority && SoundMessageUtils::IsPriorityValueSetToMax(ParamValueOpt.GetValue())) { return FText::Format(GetNodeDetailDisplayName(ParamType), LOCTEXT("SignalFlowGraph_NodeDetails_Max", "MAX")); } return FText::Format(GetNodeDetailDisplayName(ParamType), FText::AsNumber(ParamValueOpt.GetValue(), GetNodeDetailNumberFormat(ParamType))); }) .Font(FCoreStyle::Get().GetFontStyle("SmallFont")) .Justification(ETextJustify::Left) ]
```

<a id="sym-100500"></a>

## UE::Audio::Insights::SSignalFlowGraphNode::CreateNodeDetailsRow::__anon8564daa31002

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SSignalFlowGraphNode.cpp, строка 728 · function

```
UE::Audio::Insights::SSignalFlowGraphNode::CreateNodeDetailsRow::__anon8564daa31002()
```

Лямбда AST · строки 728–741

```
727 Захват лямбды — [this, ParamType]
729 Объявляет — const bool bParamIsFiltered = NodeDetailFilterSettings && NodeDetailFilterSettings->GetParameterIsVisible(ParamType);
730 Объявляет — const bool bParamIsHiddenByExpander = !bNodeDetailsAreExpanded && ParamType != ESignalFlowNodeDetailParam::Amplitude;
732 Если (!bParamIsFiltered || bParamIsHiddenByExpander || !Entry.IsValid())
734   Возвращает EVisibility::Collapsed
737 Объявляет — const bool bHasValue = GetNodeDetailParamValue(Entry, ParamType).IsSet() || GetNodeDetailParamStringValue(Entry, ParamType).IsSet();
740 Возвращает bHasValue ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-100501"></a>

## UE::Audio::Insights::SSignalFlowGraphNode::CreateNodeDetailsRow::__anon8564daa31102

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SSignalFlowGraphNode.cpp, строка 757 · function

```
UE::Audio::Insights::SSignalFlowGraphNode::CreateNodeDetailsRow::__anon8564daa31102()
```

Лямбда AST · строки 757–781

```
756 Захват лямбды — [this, ParamType]
758 Объявляет — const TOptional<FString> StringValueOpt = GetNodeDetailParamStringValue(Entry, ParamType);
759 Если (StringValueOpt.IsSet())
761   Возвращает FText::Format(GetNodeDetailDisplayName(ParamType), FText::FromString(StringValueOpt.GetValue()))
764 Объявляет — const TOptional<float> ParamValueOpt = GetNodeDetailParamValue(Entry, ParamType);
765 Если (!ParamValueOpt.IsSet())
767   Возвращает FText::GetEmpty()
770 Если (ParamType == ESignalFlowNodeDetailParam::Amplitude && DisplayAmpPeakInDb.Get() == true)
772   Возвращает FText::Format(GetNodeDetailDisplayName(ParamType), AudioInsightsUtils::ConvertToDecibelsText(ParamValueOpt.GetValue()))
775 Если (ParamType == ESignalFlowNodeDetailParam::Priority && SoundMessageUtils::IsPriorityValueSetToMax(ParamValueOpt.GetValue()))
777   Возвращает FText::Format(GetNodeDetailDisplayName(ParamType), LOCTEXT("SignalFlowGraph_NodeDetails_Max", "MAX"))
780 Возвращает FText::Format(GetNodeDetailDisplayName(ParamType), FText::AsNumber(ParamValueOpt.GetValue(), GetNodeDetailNumberFormat(ParamType)))
```

<a id="sym-100502"></a>

## UE::Audio::Insights::SSignalFlowGraphNode::CreateSendOutputsVerticalContainer

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SSignalFlowGraphNode.cpp, строка 787 · function

```
TSharedRef<SVerticalBox> UE::Audio::Insights::SSignalFlowGraphNode::CreateSendOutputsVerticalContainer()
```

AST · строки 787–798

```
789 Записывает в SendLevelsVerticalBox значение SNew(SVerticalBox) .Visibility_Lambda([this]() { return GraphOrientation.Get() == EOrientation::Orient_Horizontal && SendLabelsAreVisible() ? EVisibility::Visible : EVisibility::Collapsed; })
797 Возвращает SendLevelsVerticalBox.ToSharedRef()
```

<a id="sym-100503"></a>

## UE::Audio::Insights::SSignalFlowGraphNode::CreateSendOutputsVerticalContainer::__anon8564daa31202

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SSignalFlowGraphNode.cpp, строка 791 · function

```
UE::Audio::Insights::SSignalFlowGraphNode::CreateSendOutputsVerticalContainer::__anon8564daa31202()
```

Лямбда AST · строки 791–795

```
790 Захват лямбды — [this]
792 Возвращает GraphOrientation.Get() == EOrientation::Orient_Horizontal && SendLabelsAreVisible() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-100504"></a>

## UE::Audio::Insights::SSignalFlowGraphNode::CreateSendOutputsHorizontalContainer

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SSignalFlowGraphNode.cpp, строка 800 · function

```
TSharedRef<SHorizontalBox> UE::Audio::Insights::SSignalFlowGraphNode::CreateSendOutputsHorizontalContainer()
```

AST · строки 800–811

```
802 Записывает в SendLevelsHorizontalBox значение SNew(SHorizontalBox) .Visibility_Lambda([this]() { return GraphOrientation.Get() == EOrientation::Orient_Vertical && SendLabelsAreVisible() ? EVisibility::Visible : EVisibility::Collapsed; })
810 Возвращает SendLevelsHorizontalBox.ToSharedRef()
```

<a id="sym-100505"></a>

## UE::Audio::Insights::SSignalFlowGraphNode::CreateSendOutputsHorizontalContainer::__anon8564daa31302

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SSignalFlowGraphNode.cpp, строка 804 · function

```
UE::Audio::Insights::SSignalFlowGraphNode::CreateSendOutputsHorizontalContainer::__anon8564daa31302()
```

Лямбда AST · строки 804–808

```
803 Захват лямбды — [this]
805 Возвращает GraphOrientation.Get() == EOrientation::Orient_Vertical && SendLabelsAreVisible() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-100506"></a>

## UE::Audio::Insights::SSignalFlowGraphNode::NodeDetailsExpanderArrowIsEnabled

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SSignalFlowGraphNode.cpp, строка 813 · function

```
bool UE::Audio::Insights::SSignalFlowGraphNode::NodeDetailsExpanderArrowIsEnabled() const
```

AST · строки 813–865

```
815 Объявляет — using namespace SSignalFlowGraphStyle;
819 Если (!ShowNodeDetails.Get() || !Entry.IsValid() || NodeDetailFilterSettings == nullptr)
821   Возвращает false
824 Объявляет — const int32 NumVisibleParams = NodeDetailFilterSettings->GetNumVisibleParams();
825 Если (NumVisibleParams <= 0)
827   Возвращает false
830 Если (NodeDetailFilterSettings->GetNumVisibleParams() == 1 && NodeDetailFilterSettings->GetParameterIsVisible(ESignalFlowNodeDetailParam::Amplitude))
832   Возвращает false
835 Объявляет — const int32 NumFilters = static_cast<uint8>(ESignalFlowNodeDetailParam::MAX);
836 Цикл — for (uint8 FilterID = 0u; FilterID < NumFilters; ++FilterID)
838   Объявляет — const ESignalFlowNodeDetailParam Param = static_cast<ESignalFlowNodeDetailParam>(FilterID);
839   Если (Param == ESignalFlowNodeDetailParam::Amplitude)
841     Переходит к следующей итерации — continue;
844   Если (Param == ESignalFlowNodeDetailParam::SendOutputVolume)
846     Если (NodeDetailFilterSettings->GetParameterIsVisible(Param))
848       Перебор — for (const auto& [OutputKey, SendInfo] : Entry->Outputs)
850         Если (SendInfo.SendLevel.IsSet())
852           Возвращает true
857   Иначе
857     Если (NodeDetailFilterSettings->GetParameterIsVisible(Param) && (GetNodeDetailParamValue(Entry, Param).IsSet() || GetNodeDetailParamStringValue(Entry, Param).IsSet()))
860       Возвращает true
864 Возвращает false
```

<a id="sym-100507"></a>

## UE::Audio::Insights::SSignalFlowGraphNode::SendLabelsAreVisible

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SSignalFlowGraphNode.cpp, строка 867 · function

```
bool UE::Audio::Insights::SSignalFlowGraphNode::SendLabelsAreVisible() const
```

AST · строки 867–889

```
869 Если (!ShowNodeDetails.Get() || SendLabels.IsEmpty())
871   Возвращает false
874 Объявляет — const bool bParamIsFiltered = NodeDetailFilterSettings && NodeDetailFilterSettings->GetParameterIsVisible(ESignalFlowNodeDetailParam::SendOutputVolume);
875 Если (!bNodeDetailsAreExpanded || !bParamIsFiltered)
877   Возвращает false
880 Перебор — for (const auto& [ReceiverKey, Label] : SendLabels)
882   Если (Label->ValueIsSet())
884     Возвращает true
888 Возвращает false
```

<a id="sym-100508"></a>

## UE::Audio::Insights::SSignalFlowGraphNode::ToggleMute

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SSignalFlowGraphNode.cpp, строка 892 · function

```
void UE::Audio::Insights::SSignalFlowGraphNode::ToggleMute()
```

AST · строки 892–910

```
894 Объявляет — FAudioDeviceManager* AudioDeviceManager = FAudioDeviceManager::Get();
895 Если (AudioDeviceManager == nullptr)
897   Завершает вызов без значения
900 Объявляет — ::Audio::FAudioDebugger& Debugger = AudioDeviceManager->GetDebugger();
902 Если (NodeEntryKey.EntryType == ESignalFlowEntryType::SoundSource)
904   Вызывает Debugger.ToggleMuteSoundWave(AssetFName)
906 Иначе
906   Если (NodeEntryKey.EntryType == ESignalFlowEntryType::Submix)
908     Вызывает Debugger.ToggleMuteSubmix(AssetFName)
```

<a id="sym-100509"></a>

## UE::Audio::Insights::SSignalFlowGraphNode::ToggleSolo

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SSignalFlowGraphNode.cpp, строка 912 · function

```
void UE::Audio::Insights::SSignalFlowGraphNode::ToggleSolo()
```

AST · строки 912–930

```
914 Объявляет — FAudioDeviceManager* AudioDeviceManager = FAudioDeviceManager::Get();
915 Если (AudioDeviceManager == nullptr)
917   Завершает вызов без значения
920 Объявляет — ::Audio::FAudioDebugger& Debugger = AudioDeviceManager->GetDebugger();
922 Если (NodeEntryKey.EntryType == ESignalFlowEntryType::SoundSource)
924   Вызывает Debugger.ToggleSoloSoundWave(AssetFName)
926 Иначе
926   Если (NodeEntryKey.EntryType == ESignalFlowEntryType::Submix)
928     Вызывает Debugger.ToggleSoloSubmixChain(AssetFName)
```

<a id="sym-100510"></a>

## UE::Audio::Insights::SSignalFlowGraphNode::GetMuteSoloState

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SSignalFlowGraphNode.cpp, строка 932 · function

```
SSignalFlowGraphNode::FMuteSoloStates UE::Audio::Insights::SSignalFlowGraphNode::GetMuteSoloState() const
```

AST · строки 932–954

```
934 Объявляет — FMuteSoloStates MuteSoloStates;
935 Если (Entry.IsValid())
937   Если (FAudioDeviceManager* AudioDeviceManager = FAudioDeviceManager::Get())
939     Объявляет — FString Reason;
940     Объявляет — const ::Audio::FAudioDebugger& Debugger = AudioDeviceManager->GetDebugger();
942     Если (NodeEntryKey.EntryType == ESignalFlowEntryType::SoundSource)
944       Вызывает Debugger.QuerySoloMuteSoundWave(AssetString, MuteSoloStates.bIsSoloed, MuteSoloStates.bIsMuted, Reason)
946     Иначе
946       Если (NodeEntryKey.EntryType == ESignalFlowEntryType::Submix)
948         Вызывает Debugger.QuerySoloMuteSubmix(AssetString, MuteSoloStates.bIsSoloed, MuteSoloStates.bIsMuted, Reason)
953 Возвращает MuteSoloStates
```

<a id="sym-100511"></a>

## UE::Audio::Insights::SSignalFlowGraphNode::IsMuteSoloAvailableForNode

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SSignalFlowGraphNode.cpp, строка 956 · function

```
bool UE::Audio::Insights::SSignalFlowGraphNode::IsMuteSoloAvailableForNode() const
```

AST · строки 956–960

```
958 Возвращает NodeEntryKey.EntryType == ESignalFlowEntryType::SoundSource || NodeEntryKey.EntryType == ESignalFlowEntryType::Submix
```

<a id="sym-100512"></a>

## UE::Audio::Insights::SSignalFlowGraphSendLabel::Construct

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SSignalFlowGraphSendLabel.cpp, строка 16 · function

```
void UE::Audio::Insights::SSignalFlowGraphSendLabel::Construct(const SSignalFlowGraphSendLabel::FArguments & InArgs)
```

AST · строки 16–84

```
18 Объявляет — using namespace SSignalFlowGraphStyle;
20 Записывает в SendLevel значение InArgs._SendLevel
21 Записывает в GraphOrientation значение InArgs._GraphOrientation
22 Записывает в ZoomScaleFactor значение InArgs._ZoomScaleFactor
24 Операция — ChildSlot [ SNew(SOverlay) // Horizontal flow label (text then icon) + SOverlay::Slot() [ SNew(SHorizontalBox) .Visibility_Lambda([this]() { return GraphOrientation.Get() == EOrientation::Orient_Horizontal && SendLevel.IsBound() && SendLevel.Get().IsSet() ? EVisibility::Visible : EVisibility::Collapsed; }) + SHorizontalBox::Slot() .FillContentWidth(1.0f) .HAlign(HAlign_Right) .VAlign(VAlign_Center) [ CreateOutputLabelText(InArgs._ToolTipText.Get()) ] + SHorizontalBox::Slot() .FillContentWidth(1.0f) .HAlign(HAlign_Right) .VAlign(VAlign_Center) [ CreatePinIconWidget(InArgs._ToolTipText.Get(), InArgs._ReceiverEntryType) ] ] // Vertical flow label (text above icon) + SOverlay::Slot() [ SNew(SVerticalBox) .Visibility_Lambda([this]() { return GraphOrientation.Get() == EOrientation::Orient_Vertical && SendLevel.IsBound() && SendLevel.Get().IsSet() ? EVisibility::Visible : EVisibility::Collapsed; }) + SVerticalBox::Slot() .FillContentHeight(1.0f) .HAlign(HAlign_Center) .VAlign(VAlign_Bottom) [ CreateOutputLabelText(InArgs._ToolTipText.Get()) ] + SVerticalBox::Slot() .FillContentHeight(1.0f) .HAlign(HAlign_Center) .VAlign(VAlign_Bottom) [ CreatePinIconWidget(InArgs._ToolTipText.Get(), InArgs._ReceiverEntryType) ] ] ]
```

<a id="sym-100513"></a>

## UE::Audio::Insights::SSignalFlowGraphSendLabel::Construct::__anone01acc670102

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SSignalFlowGraphSendLabel.cpp, строка 33 · function

```
UE::Audio::Insights::SSignalFlowGraphSendLabel::Construct::__anone01acc670102()
```

Лямбда AST · строки 33–37

```
32 Захват лямбды — [this]
34 Возвращает GraphOrientation.Get() == EOrientation::Orient_Horizontal && SendLevel.IsBound() && SendLevel.Get().IsSet() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-100514"></a>

## UE::Audio::Insights::SSignalFlowGraphSendLabel::Construct::__anone01acc670202

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SSignalFlowGraphSendLabel.cpp, строка 61 · function

```
UE::Audio::Insights::SSignalFlowGraphSendLabel::Construct::__anone01acc670202()
```

Лямбда AST · строки 61–65

```
60 Захват лямбды — [this]
62 Возвращает GraphOrientation.Get() == EOrientation::Orient_Vertical && SendLevel.IsBound() && SendLevel.Get().IsSet() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-100515"></a>

## UE::Audio::Insights::SSignalFlowGraphSendLabel::ComputeDesiredSize

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SSignalFlowGraphSendLabel.cpp, строка 86 · function

```
FVector2D UE::Audio::Insights::SSignalFlowGraphSendLabel::ComputeDesiredSize(float InLayoutScaleMultiplier) const
```

AST · строки 86–99

```
88 Объявляет — using namespace SSignalFlowGraphStyle;
90 Объявляет — const FVector2D Size = SCompoundWidget::ComputeDesiredSize(InLayoutScaleMultiplier);
91 Если (GraphOrientation.Get() == EOrientation::Orient_Horizontal)
93   Возвращает Size
95 Иначе
97   Возвращает FVector2D(SendLabelVerticalWidth, Size.Y)
```

<a id="sym-100516"></a>

## UE::Audio::Insights::SSignalFlowGraphSendLabel::ValueIsSet

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SSignalFlowGraphSendLabel.cpp, строка 101 · function

```
bool UE::Audio::Insights::SSignalFlowGraphSendLabel::ValueIsSet() const
```

AST · строки 101–104

```
103 Возвращает SendLevel.IsBound() && SendLevel.Get().IsSet()
```

<a id="sym-100517"></a>

## UE::Audio::Insights::SSignalFlowGraphSendLabel::CreateOutputLabelText

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SSignalFlowGraphSendLabel.cpp, строка 106 · function

```
TSharedRef<STextBlock> UE::Audio::Insights::SSignalFlowGraphSendLabel::CreateOutputLabelText(const FText & ToolTipText) const
```

AST · строки 106–127

```
108 Возвращает SNew(STextBlock) .Text_Lambda([this]() { if (!SendLevel.IsBound()) { return FText::GetEmpty(); } const TOptional<float> SendLevelOpt = SendLevel.Get(); if (!SendLevelOpt.IsSet()) { return FText::GetEmpty(); } return FText::AsNumber(SendLevelOpt.GetValue(), FSlateStyle::Get().GetSendLevelFormat()); }) .ToolTipText(ToolTipText) .Justification(ETextJustify::Center) .Font(FCoreStyle::Get().GetFontStyle("SmallFont"))
```

<a id="sym-100518"></a>

## UE::Audio::Insights::SSignalFlowGraphSendLabel::CreateOutputLabelText::__anone01acc670302

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SSignalFlowGraphSendLabel.cpp, строка 110 · function

```
UE::Audio::Insights::SSignalFlowGraphSendLabel::CreateOutputLabelText::__anone01acc670302()
```

Лямбда AST · строки 110–123

```
109 Захват лямбды — [this]
111 Если (!SendLevel.IsBound())
113   Возвращает FText::GetEmpty()
116 Объявляет — const TOptional<float> SendLevelOpt = SendLevel.Get();
117 Если (!SendLevelOpt.IsSet())
119   Возвращает FText::GetEmpty()
122 Возвращает FText::AsNumber(SendLevelOpt.GetValue(), FSlateStyle::Get().GetSendLevelFormat())
```

<a id="sym-100519"></a>

## UE::Audio::Insights::SSignalFlowGraphSendLabel::CreatePinIconWidget

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SSignalFlowGraphSendLabel.cpp, строка 129 · function

```
TSharedRef<SOverlay> UE::Audio::Insights::SSignalFlowGraphSendLabel::CreatePinIconWidget(const FText & ToolTipText,const ESignalFlowEntryType ReceiverEntryType)
```

AST · строки 129–165

```
131 Объявляет — using namespace SSignalFlowGraphStyle;
133 Возвращает SNew(SOverlay) + SOverlay::Slot() [ SAssignNew(OutputPinImage, SImage) .Image(FSlateStyle::Get().CreateIcon("AudioInsights.Icon.SignalFlow.Disconnected").GetIcon()) .ColorAndOpacity(GetNodeAccentColor(ReceiverEntryType)) ] + SOverlay::Slot() [ SNew(SImage) .Image(FSlateStyle::Get().CreateIcon("AudioInsights.Icon.SignalFlow.Connected").GetIcon()) .ToolTipText(ToolTipText) .ColorAndOpacity_Lambda([this, ReceiverEntryType]() { const FSlateColor BaseColor = GetNodeAccentColor(ReceiverEntryType); if (!SendLevel.IsBound()) { return BaseColor; } const TOptional<float> SendLevelOpt = SendLevel.Get(); if (!SendLevelOpt.IsSet()) { return BaseColor; } return FSlateColor(BaseColor.GetSpecifiedColor().CopyWithNewOpacity(SendLevelOpt.GetValue())); }) ]
```

<a id="sym-100520"></a>

## UE::Audio::Insights::SSignalFlowGraphSendLabel::CreatePinIconWidget::__anone01acc670402

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SSignalFlowGraphSendLabel.cpp, строка 148 · function

```
UE::Audio::Insights::SSignalFlowGraphSendLabel::CreatePinIconWidget::__anone01acc670402()
```

Лямбда AST · строки 148–163

```
147 Захват лямбды — [this, ReceiverEntryType]
149 Объявляет — const FSlateColor BaseColor = GetNodeAccentColor(ReceiverEntryType);
151 Если (!SendLevel.IsBound())
153   Возвращает BaseColor
156 Объявляет — const TOptional<float> SendLevelOpt = SendLevel.Get();
157 Если (!SendLevelOpt.IsSet())
159   Возвращает BaseColor
162 Возвращает FSlateColor(BaseColor.GetSpecifiedColor().CopyWithNewOpacity(SendLevelOpt.GetValue()))
```

<a id="sym-100521"></a>

## UE::Audio::Insights::SSignalFlowGraphStyle::GetNodeRoundedBoxBrush

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SSignalFlowGraphStyle.cpp, строка 17 · function

```
const FSlateRoundedBoxBrush & UE::Audio::Insights::SSignalFlowGraphStyle::GetNodeRoundedBoxBrush()
```

Границы Ctags · строки 17–21

```
19 Объявляет — static const FSlateRoundedBoxBrush RoundedBoxBrush(FLinearColor::White, NodeRoundedBrushRadius);
20 Возвращает RoundedBoxBrush
```

<a id="sym-100522"></a>

## UE::Audio::Insights::SSignalFlowGraphStyle::GetNodeMaxHeight

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SSignalFlowGraphStyle.cpp, строка 23 · function

```
float UE::Audio::Insights::SSignalFlowGraphStyle::GetNodeMaxHeight(const int32 NumParamsVisible,const bool bShowNodeDetails,const float ZoomScaleFactor)
```

AST · строки 23–37

```
25 Объявляет — constexpr float NodeMaxHeight = 50.0f;
26 Объявляет — constexpr float NodeDetailsRowHeight = 24.0f;
28 Объявляет — float BorderInflationDelta = 0.0f;
29 Если (ZoomScaleFactor < 1.0f)
31   Объявляет — constexpr float BorderInflationAtUnitZoom = 2.0f * (SelectedNodeBorderThickness + NodeBorderThickness);
32   Записывает в BorderInflationDelta значение (BorderInflationAtUnitZoom / ZoomScaleFactor) - BorderInflationAtUnitZoom
35 Объявляет — const float BaseHeight = bShowNodeDetails ? NodeMaxHeight + (NodeDetailsRowHeight * NumParamsVisible) : NodeMaxHeight;
36 Возвращает BaseHeight + BorderInflationDelta
```

<a id="sym-100523"></a>

## UE::Audio::Insights::SSignalFlowGraphStyle::NormalizedToNodePadding

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SSignalFlowGraphStyle.cpp, строка 39 · function

```
float UE::Audio::Insights::SSignalFlowGraphStyle::NormalizedToNodePadding(const float NormalizedValue)
```

Возвращает результат FMath::Lerp с аргументами MinNodePadding, MaxNodePadding, NormalizedValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–42

```
41 Возвращает FMath::Lerp(MinNodePadding, MaxNodePadding, NormalizedValue)
```

<a id="sym-100524"></a>

## UE::Audio::Insights::SSignalFlowGraphStyle::NodePaddingToNormalized

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SSignalFlowGraphStyle.cpp, строка 44 · function

```
float UE::Audio::Insights::SSignalFlowGraphStyle::NodePaddingToNormalized(const float PixelPadding)
```

Возвращает результат FMath::GetRangePct с аргументами MinNodePadding, MaxNodePadding, PixelPadding. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–47

```
46 Возвращает FMath::GetRangePct(MinNodePadding, MaxNodePadding, PixelPadding)
```

<a id="sym-100525"></a>

## UE::Audio::Insights::SSignalFlowGraphStyle::GetNodeAccentColor

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SSignalFlowGraphStyle.cpp, строка 49 · function

```
FSlateColor UE::Audio::Insights::SSignalFlowGraphStyle::GetNodeAccentColor(const ESignalFlowEntryType NodeType)
```

AST · строки 49–64

```
51 Выбор ветви — switch (NodeType)
53   Ветка ESignalFlowEntryType::SoundSource
54     Возвращает FStyleColors::AccentBlue
55   Ветка ESignalFlowEntryType::AudioBus
56     Возвращает FStyleColors::AccentYellow
57   Ветка ESignalFlowEntryType::Submix
58     Возвращает FStyleColors::AccentGreen
59   Ветка ESignalFlowEntryType::OwnerObject
60   Ветка ESignalFlowEntryType::AudioDevice
61   Ветка default
62     Возвращает FStyleColors::Foreground
```

<a id="sym-100526"></a>

## UE::Audio::Insights::SSignalFlowGraphStyle::GetConnectionColor

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SSignalFlowGraphStyle.cpp, строка 66 · function

```
FLinearColor UE::Audio::Insights::SSignalFlowGraphStyle::GetConnectionColor(const ESignalFlowEntryType ReceiverEntryType,const float AmplitudeValue,const float WireSplineAmplitudePowerFactor,const bool bIsSourceBusConnection,const bool bIsSendLabelHovered)
```

AST · строки 66–82

```
68 Если (bIsSendLabelHovered)
70   Возвращает GetNodeAccentColor(ReceiverEntryType).GetSpecifiedColor()
73 Объявляет — const float ScaledAmplitude = FMath::Pow(AmplitudeValue, WireSplineAmplitudePowerFactor);
75 Если (bIsSourceBusConnection)
77   Объявляет — constexpr float MaxAlpha = 0.5f;
78   Возвращает FLinearColor::LerpUsingHSV(FStyleColors::White25.GetSpecifiedColor(), GetNodeAccentColor(ReceiverEntryType).GetSpecifiedColor().CopyWithNewOpacity(MaxAlpha), ScaledAmplitude)
81 Возвращает FLinearColor::LerpUsingHSV(FStyleColors::Hover.GetSpecifiedColor(), FStyleColors::AccentWhite.GetSpecifiedColor(), ScaledAmplitude)
```

<a id="sym-100527"></a>

## UE::Audio::Insights::SSignalFlowGraphStyle::GetSplineStartDirection

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SSignalFlowGraphStyle.cpp, строка 84 · function

```
FVector2d UE::Audio::Insights::SSignalFlowGraphStyle::GetSplineStartDirection(const EOrientation Orientation,const bool bIsSourceBusConnection,const float ZoomScaleFactor)
```

AST · строки 84–88

```
86 Объявляет — const float SplineRadius = (bIsSourceBusConnection ? SplineRadiusFlowingBackwards : SplineRadiusFlowingForwards) * ZoomScaleFactor;
87 Возвращает Orientation == EOrientation::Orient_Horizontal ? FVector2d{ SplineRadius, 0.0f } : FVector2d{ 0.0f, SplineRadius }
```

<a id="sym-100528"></a>

## UE::Audio::Insights::SSignalFlowGraphStyle::GetSplineEndDirection

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SSignalFlowGraphStyle.cpp, строка 90 · function

```
FVector2d UE::Audio::Insights::SSignalFlowGraphStyle::GetSplineEndDirection(const EOrientation Orientation,const bool bIsSourceBusConnection,const float ZoomScaleFactor)
```

AST · строки 90–94

```
92 Объявляет — const float SplineRadius = (bIsSourceBusConnection ? SplineRadiusFlowingBackwards : SplineRadiusFlowingForwards) * ZoomScaleFactor;
93 Возвращает Orientation == EOrientation::Orient_Horizontal ? FVector2d{ SplineRadius, 0.0f } : FVector2d{ 0.0f, SplineRadius }
```

<a id="sym-100529"></a>

## UE::Audio::Insights::SSignalFlowGraphStyle::GetNodeDetailParamValue

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SSignalFlowGraphStyle.cpp, строка 96 · function

```
TOptional<float> UE::Audio::Insights::SSignalFlowGraphStyle::GetNodeDetailParamValue(const TSharedPtr<FSignalFlowDashboardEntry> & Entry,const ESignalFlowNodeDetailParam ParamType)
```

AST · строки 96–141

```
98 Если (!Entry.IsValid())
100   Возвращает NullOpt
103 Выбор ветви — switch (ParamType)
105   Ветка ESignalFlowNodeDetailParam::Amplitude
106     Возвращает Entry->Amplitude
108   Ветка ESignalFlowNodeDetailParam::Volume
109     Возвращает Entry->Volume
111   Ветка ESignalFlowNodeDetailParam::Pitch
112     Возвращает Entry->Pitch
114   Ветка ESignalFlowNodeDetailParam::LPFFreq
115     Возвращает Entry->LPFFreq
117   Ветка ESignalFlowNodeDetailParam::HPFFreq
118     Возвращает Entry->HPFFreq
120   Ветка ESignalFlowNodeDetailParam::Priority
121     Возвращает Entry->Priority
123   Ветка ESignalFlowNodeDetailParam::Distance
124     Возвращает Entry->Distance
126   Ветка ESignalFlowNodeDetailParam::Attenuation
127     Возвращает Entry->Attenuation
129   Ветка ESignalFlowNodeDetailParam::RelativeRenderCost
130     Возвращает Entry->RelativeRenderCost
132   Ветка ESignalFlowNodeDetailParam::AudioComponentName
133     Возвращает NullOpt
135   Ветка default
136     Вызывает ensureMsgf(false, TEXT("Unrecognized ESignalFlowNodeDetailParam value"))
137     Выходит из ближайшего цикла или switch — break;
140 Возвращает NullOpt
```

<a id="sym-100530"></a>

## UE::Audio::Insights::SSignalFlowGraphStyle::GetNodeDetailParamStringValue

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SSignalFlowGraphStyle.cpp, строка 143 · function

```
TOptional<FString> UE::Audio::Insights::SSignalFlowGraphStyle::GetNodeDetailParamStringValue(const TSharedPtr<FSignalFlowDashboardEntry> & Entry,const ESignalFlowNodeDetailParam ParamType)
```

AST · строки 143–160

```
145 Если (!Entry.IsValid())
147   Возвращает NullOpt
150 Выбор ветви — switch (ParamType)
152   Ветка ESignalFlowNodeDetailParam::AudioComponentName
153     Возвращает Entry->AudioComponentName
155   Ветка default
156     Выходит из ближайшего цикла или switch — break;
159 Возвращает NullOpt
```

<a id="sym-100531"></a>

## UE::Audio::Insights::SSignalFlowGraphStyle::GetNodeDetailParamColor

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SSignalFlowGraphStyle.cpp, строка 162 · function

```
FSlateColor UE::Audio::Insights::SSignalFlowGraphStyle::GetNodeDetailParamColor(const ESignalFlowNodeDetailParam ParamType)
```

AST · строки 162–202

```
164 Выбор ветви — switch (ParamType)
166   Ветка ESignalFlowNodeDetailParam::Amplitude
167     Возвращает FStyleColors::AccentGreen
169   Ветка ESignalFlowNodeDetailParam::Volume
170     Возвращает FStyleColors::AccentYellow
172   Ветка ESignalFlowNodeDetailParam::Pitch
173     Возвращает FStyleColors::AccentOrange
175   Ветка ESignalFlowNodeDetailParam::LPFFreq
176     Возвращает FStyleColors::AccentBrown
178   Ветка ESignalFlowNodeDetailParam::HPFFreq
179     Возвращает FStyleColors::AccentRed
181   Ветка ESignalFlowNodeDetailParam::Priority
182     Возвращает FStyleColors::AccentPink
184   Ветка ESignalFlowNodeDetailParam::Distance
185     Возвращает FStyleColors::AccentPurple
187   Ветка ESignalFlowNodeDetailParam::Attenuation
188     Возвращает FStyleColors::AccentBlue
190   Ветка ESignalFlowNodeDetailParam::RelativeRenderCost
191     Возвращает FStyleColors::AccentGray
193   Ветка ESignalFlowNodeDetailParam::AudioComponentName
194     Возвращает FStyleColors::AccentWhite
196   Ветка default
197     Вызывает ensureMsgf(false, TEXT("Unrecognized ESignalFlowNodeDetailParam value"))
198     Выходит из ближайшего цикла или switch — break;
201 Возвращает FStyleColors::White
```

<a id="sym-100532"></a>

## UE::Audio::Insights::SSignalFlowGraphStyle::GetNodeDetailDisplayName

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SSignalFlowGraphStyle.cpp, строка 204 · function

```
FText UE::Audio::Insights::SSignalFlowGraphStyle::GetNodeDetailDisplayName(const ESignalFlowNodeDetailParam ParamType)
```

AST · строки 204–244

```
206 Выбор ветви — switch (ParamType)
208   Ветка ESignalFlowNodeDetailParam::Amplitude
209     Возвращает LOCTEXT("SignalFlowGraph_NodeDetails_Amplitude", "Amp (peak): {0}")
211   Ветка ESignalFlowNodeDetailParam::Volume
212     Возвращает LOCTEXT("SignalFlowGraph_NodeDetails_Volume", "Volume: {0}")
214   Ветка ESignalFlowNodeDetailParam::Pitch
215     Возвращает LOCTEXT("SignalFlowGraph_NodeDetails_Pitch", "Pitch: {0}")
217   Ветка ESignalFlowNodeDetailParam::LPFFreq
218     Возвращает LOCTEXT("SignalFlowGraph_NodeDetails_LPFFreq", "LPF Freq (Hz): {0}")
220   Ветка ESignalFlowNodeDetailParam::HPFFreq
221     Возвращает LOCTEXT("SignalFlowGraph_NodeDetails_HPFFreq", "HPF Freq (Hz): {0}")
223   Ветка ESignalFlowNodeDetailParam::Priority
224     Возвращает LOCTEXT("SignalFlowGraph_NodeDetails_Priority", "Priority: {0}")
226   Ветка ESignalFlowNodeDetailParam::Distance
227     Возвращает LOCTEXT("SignalFlowGraph_NodeDetails_Distance", "Distance: {0}")
229   Ветка ESignalFlowNodeDetailParam::Attenuation
230     Возвращает LOCTEXT("SignalFlowGraph_NodeDetails_Attenuation", "Distance/Occlusion: {0}")
232   Ветка ESignalFlowNodeDetailParam::RelativeRenderCost
233     Возвращает LOCTEXT("SignalFlowGraph_NodeDetails_RelativeRenderCost", "Rel. Render Cost: {0}")
235   Ветка ESignalFlowNodeDetailParam::AudioComponentName
236     Возвращает LOCTEXT("SignalFlowGraph_NodeDetails_AudioComponentName", "Component: {0}")
238   Ветка default
239     Вызывает ensureMsgf(false, TEXT("Unrecognized ESignalFlowNodeDetailParam value"))
240     Выходит из ближайшего цикла или switch — break;
243 Возвращает FText::GetEmpty()
```

<a id="sym-100533"></a>

## UE::Audio::Insights::SSignalFlowGraphStyle::GetNodeDetailNumberFormat

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SSignalFlowGraphStyle.cpp, строка 246 · function

```
const FNumberFormattingOptions * UE::Audio::Insights::SSignalFlowGraphStyle::GetNodeDetailNumberFormat(const ESignalFlowNodeDetailParam ParamType)
```

AST · строки 246–286

```
248 Выбор ветви — switch (ParamType)
250   Ветка ESignalFlowNodeDetailParam::Amplitude
251     Возвращает FSlateStyle::Get().GetLinearAmplitudeFloatFormat()
253   Ветка ESignalFlowNodeDetailParam::Volume
254     Возвращает FSlateStyle::Get().GetLinearVolumeFloatFormat()
256   Ветка ESignalFlowNodeDetailParam::Pitch
257     Возвращает FSlateStyle::Get().GetPitchFloatFormat()
259   Ветка ESignalFlowNodeDetailParam::LPFFreq
260     Возвращает FSlateStyle::Get().GetFreqFloatFormat()
262   Ветка ESignalFlowNodeDetailParam::HPFFreq
263     Возвращает FSlateStyle::Get().GetFreqFloatFormat()
265   Ветка ESignalFlowNodeDetailParam::Priority
266     Возвращает FSlateStyle::Get().GetLinearVolumeFloatFormat()
268   Ветка ESignalFlowNodeDetailParam::Distance
269     Возвращает FSlateStyle::Get().GetDistanceFloatFormat()
271   Ветка ESignalFlowNodeDetailParam::Attenuation
272     Возвращает FSlateStyle::Get().GetLinearVolumeFloatFormat()
274   Ветка ESignalFlowNodeDetailParam::RelativeRenderCost
275     Возвращает FSlateStyle::Get().GetRelativeRenderCostFormat()
277   Ветка ESignalFlowNodeDetailParam::AudioComponentName
278     Возвращает nullptr
280   Ветка default
281     Вызывает ensureMsgf(false, TEXT("Unrecognized ESignalFlowNodeDetailParam value"))
282     Выходит из ближайшего цикла или switch — break;
285 Возвращает FSlateStyle::Get().GetDefaultFloatFormat()
```

<a id="sym-100534"></a>

## UE::Audio::Insights::SSignalFlowGraphStyle::GetNodeRoundedBoxBrush

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SSignalFlowGraphStyle.h, строка 22 · prototype

```
const FSlateRoundedBoxBrush & UE::Audio::Insights::SSignalFlowGraphStyle::GetNodeRoundedBoxBrush()
```

[Разбор связанной реализации](symbols-0101.md#sym-100521)

<a id="sym-100535"></a>

## UE::Audio::Insights::SSignalFlowGraphStyle::GetNodeMaxHeight

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SSignalFlowGraphStyle.h, строка 23 · prototype

```
float UE::Audio::Insights::SSignalFlowGraphStyle::GetNodeMaxHeight(const int32 NumParamsVisible,const bool bShowNodeDetails,const float ZoomScaleFactor)
```

[Разбор связанной реализации](symbols-0101.md#sym-100522)

<a id="sym-100536"></a>

## UE::Audio::Insights::SSignalFlowGraphStyle::NormalizedToNodePadding

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SSignalFlowGraphStyle.h, строка 24 · prototype

```
float UE::Audio::Insights::SSignalFlowGraphStyle::NormalizedToNodePadding(const float NormalizedValue)
```

[Разбор связанной реализации](symbols-0101.md#sym-100523)

<a id="sym-100537"></a>

## UE::Audio::Insights::SSignalFlowGraphStyle::NodePaddingToNormalized

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SSignalFlowGraphStyle.h, строка 25 · prototype

```
float UE::Audio::Insights::SSignalFlowGraphStyle::NodePaddingToNormalized(const float PixelPadding)
```

[Разбор связанной реализации](symbols-0101.md#sym-100524)

<a id="sym-100538"></a>

## UE::Audio::Insights::SSignalFlowGraphStyle::GetNodeAccentColor

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SSignalFlowGraphStyle.h, строка 26 · prototype

```
FSlateColor UE::Audio::Insights::SSignalFlowGraphStyle::GetNodeAccentColor(const ESignalFlowEntryType NodeType)
```

[Разбор связанной реализации](symbols-0101.md#sym-100525)

<a id="sym-100539"></a>

## UE::Audio::Insights::SSignalFlowGraphStyle::GetConnectionColor

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SSignalFlowGraphStyle.h, строка 27 · prototype

```
FLinearColor UE::Audio::Insights::SSignalFlowGraphStyle::GetConnectionColor(const ESignalFlowEntryType ReceiverEntryType,const float AmplitudeValue,const float WireSplineAmplitudePowerFactor,const bool bIsSourceBusConnection,const bool bIsSendLabelHovered=false)
```

[Разбор связанной реализации](symbols-0101.md#sym-100526)

<a id="sym-100540"></a>

## UE::Audio::Insights::SSignalFlowGraphStyle::GetSplineStartDirection

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SSignalFlowGraphStyle.h, строка 28 · prototype

```
FVector2d UE::Audio::Insights::SSignalFlowGraphStyle::GetSplineStartDirection(const EOrientation Orientation,const bool bIsSourceBusConnection,const float ZoomScaleFactor)
```

[Разбор связанной реализации](symbols-0101.md#sym-100527)

<a id="sym-100541"></a>

## UE::Audio::Insights::SSignalFlowGraphStyle::GetSplineEndDirection

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SSignalFlowGraphStyle.h, строка 29 · prototype

```
FVector2d UE::Audio::Insights::SSignalFlowGraphStyle::GetSplineEndDirection(const EOrientation Orientation,const bool bIsSourceBusConnection,const float ZoomScaleFactor)
```

[Разбор связанной реализации](symbols-0101.md#sym-100528)

<a id="sym-100542"></a>

## UE::Audio::Insights::SSignalFlowGraphStyle::GetNodeDetailParamValue

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SSignalFlowGraphStyle.h, строка 30 · prototype

```
TOptional<float> UE::Audio::Insights::SSignalFlowGraphStyle::GetNodeDetailParamValue(const TSharedPtr<FSignalFlowDashboardEntry> & Entry,const ESignalFlowNodeDetailParam ParamType)
```

[Разбор связанной реализации](symbols-0101.md#sym-100529)

<a id="sym-100543"></a>

## UE::Audio::Insights::SSignalFlowGraphStyle::GetNodeDetailParamStringValue

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SSignalFlowGraphStyle.h, строка 31 · prototype

```
TOptional<FString> UE::Audio::Insights::SSignalFlowGraphStyle::GetNodeDetailParamStringValue(const TSharedPtr<FSignalFlowDashboardEntry> & Entry,const ESignalFlowNodeDetailParam ParamType)
```

[Разбор связанной реализации](symbols-0101.md#sym-100530)

<a id="sym-100544"></a>

## UE::Audio::Insights::SSignalFlowGraphStyle::GetNodeDetailParamColor

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SSignalFlowGraphStyle.h, строка 32 · prototype

```
FSlateColor UE::Audio::Insights::SSignalFlowGraphStyle::GetNodeDetailParamColor(const ESignalFlowNodeDetailParam ParamType)
```

[Разбор связанной реализации](symbols-0101.md#sym-100531)

<a id="sym-100545"></a>

## UE::Audio::Insights::SSignalFlowGraphStyle::GetNodeDetailDisplayName

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SSignalFlowGraphStyle.h, строка 33 · prototype

```
FText UE::Audio::Insights::SSignalFlowGraphStyle::GetNodeDetailDisplayName(const ESignalFlowNodeDetailParam ParamType)
```

[Разбор связанной реализации](symbols-0101.md#sym-100532)

<a id="sym-100546"></a>

## UE::Audio::Insights::SSignalFlowGraphStyle::GetNodeDetailNumberFormat

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SSignalFlowGraphStyle.h, строка 34 · prototype

```
const FNumberFormattingOptions * UE::Audio::Insights::SSignalFlowGraphStyle::GetNodeDetailNumberFormat(const ESignalFlowNodeDetailParam ParamType)
```

[Разбор связанной реализации](symbols-0101.md#sym-100533)

<a id="sym-100547"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactoryPrivate::GetParamFilterName

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SignalFlowDashboardViewFactory.cpp, строка 64 · function

```
FText UE::Audio::Insights::FSignalFlowDashboardViewFactoryPrivate::GetParamFilterName(const ESignalFlowNodeDetailParam Param)
```

AST · строки 64–107

```
66 Выбор ветви — switch (Param)
68   Ветка ESignalFlowNodeDetailParam::Amplitude
69     Возвращает LOCTEXT("AudioDashboard_SignalFlow_Param_Amplitude", "Amplitude")
71   Ветка ESignalFlowNodeDetailParam::Volume
72     Возвращает LOCTEXT("AudioDashboard_SignalFlow_Param_Volume", "Volume")
74   Ветка ESignalFlowNodeDetailParam::Pitch
75     Возвращает LOCTEXT("AudioDashboard_SignalFlow_Param_Pitch", "Pitch")
77   Ветка ESignalFlowNodeDetailParam::LPFFreq
78     Возвращает LOCTEXT("AudioDashboard_SignalFlow_Param_LPFFreq", "LPF Freq")
80   Ветка ESignalFlowNodeDetailParam::HPFFreq
81     Возвращает LOCTEXT("AudioDashboard_SignalFlow_Param_HPFFreq", "HPF Freq")
83   Ветка ESignalFlowNodeDetailParam::Priority
84     Возвращает LOCTEXT("AudioDashboard_SignalFlow_Param_Priority", "Priority")
86   Ветка ESignalFlowNodeDetailParam::Distance
87     Возвращает LOCTEXT("AudioDashboard_SignalFlow_Param_Distance", "Distance")
89   Ветка ESignalFlowNodeDetailParam::Attenuation
90     Возвращает LOCTEXT("AudioDashboard_SignalFlow_Param_Attenuation", "Distance/Occlusion Attenuation")
92   Ветка ESignalFlowNodeDetailParam::RelativeRenderCost
93     Возвращает LOCTEXT("AudioDashboard_SignalFlow_Param_RelativeRenderCost", "Rel. Render Cost")
95   Ветка ESignalFlowNodeDetailParam::AudioComponentName
96     Возвращает LOCTEXT("AudioDashboard_SignalFlow_Param_AudioComponentName", "Audio Component")
98   Ветка ESignalFlowNodeDetailParam::SendOutputVolume
99     Возвращает LOCTEXT("AudioDashboard_SignalFlow_Param_SendOutputVolume", "Send Output Vol.")
101   Ветка default
102     Вызывает ensureMsgf(false, TEXT("Unrecognized ESignalFlowNodeDetailParam value"))
103     Выходит из ближайшего цикла или switch — break;
106 Возвращает FText::GetEmpty()
```

<a id="sym-100548"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactoryPrivate::GetRoundedBoxBrush

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SignalFlowDashboardViewFactory.cpp, строка 109 · function

```
const FSlateRoundedBoxBrush & UE::Audio::Insights::FSignalFlowDashboardViewFactoryPrivate::GetRoundedBoxBrush()
```

Границы Ctags · строки 109–113

```
111 Объявляет — static const FSlateRoundedBoxBrush RoundedBoxBrush(FLinearColor::White, 8.0f);
112 Возвращает RoundedBoxBrush
```

<a id="sym-100549"></a>

## UE::Audio::Insights::SSignalFlowDashboard::OnKeyDown

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SignalFlowDashboardViewFactory.cpp, строка 116 · function

```
FReply UE::Audio::Insights::SSignalFlowDashboard::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 116–124

```
118 Если (OnKeyDownHandler.IsBound())
120   Возвращает OnKeyDownHandler.Execute(MyGeometry, InKeyEvent)
123 Возвращает FReply::Unhandled()
```

<a id="sym-100550"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::FSignalFlowDashboardViewFactory

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SignalFlowDashboardViewFactory.cpp, строка 126 · function

```
UE::Audio::Insights::FSignalFlowDashboardViewFactory::FSignalFlowDashboardViewFactory()
```

AST · строки 126–151

```
128 Объявляет — IAudioInsightsTraceModule& AudioInsightsTraceModule = IAudioInsightsModule::GetChecked().GetTraceModule();
130 Записывает в SignalFlowProvider значение MakeShared<FSignalFlowTraceProvider>()
132 Вызывает SignalFlowProvider->BindDelegates()
134 Вызывает AudioInsightsTraceModule.AddTraceProvider(SignalFlowProvider)
136 Записывает в Providers значение TArray<TSharedPtr<FTraceProviderBase>> { SignalFlowProvider }
141 Вызывает FSignalFlowEditorCommands::Register()
142 Вызывает BindCommands()
144 Вызывает SignalFlowProvider->OnRequestGraphRefresh.AddRaw(this, &FSignalFlowDashboardViewFactory::OnRequestGraphRefresh)
145 Вызывает SignalFlowProvider->OnResetGraph.AddRaw(this, &FSignalFlowDashboardViewFactory::Reset)
147 Ветка препроцессора — #if WITH_EDITOR
148   Вызывает FSignalFlowSettings::OnReadSettings.AddRaw(this, &FSignalFlowDashboardViewFactory::OnReadEditorSettings)
149   Вызывает FSignalFlowSettings::OnWriteSettings.AddRaw(this, &FSignalFlowDashboardViewFactory::OnWriteEditorSettings)
```

<a id="sym-100551"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::~FSignalFlowDashboardViewFactory

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SignalFlowDashboardViewFactory.cpp, строка 153 · function

```
UE::Audio::Insights::FSignalFlowDashboardViewFactory::~FSignalFlowDashboardViewFactory()
```

AST · строки 153–168

```
155 Объявляет — const TSharedPtr<FSignalFlowTraceProvider> Provider = FindProvider<FSignalFlowTraceProvider>();
156 Если (Provider.IsValid())
158   Вызывает Provider->OnRequestGraphRefresh.RemoveAll(this)
159   Вызывает Provider->OnResetGraph.RemoveAll(this)
162 Ветка препроцессора — #if WITH_EDITOR
163   Вызывает FSignalFlowSettings::OnReadSettings.RemoveAll(this)
164   Вызывает FSignalFlowSettings::OnWriteSettings.RemoveAll(this)
167 Вызывает FSignalFlowEditorCommands::Unregister()
```

<a id="sym-100552"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::GetName

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SignalFlowDashboardViewFactory.cpp, строка 170 · function

```
FName UE::Audio::Insights::FSignalFlowDashboardViewFactory::GetName() const
```

AST · строки 170–173

```
172 Возвращает "SignalFlow"
```

<a id="sym-100553"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::GetDisplayName

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SignalFlowDashboardViewFactory.cpp, строка 175 · function

```
FText UE::Audio::Insights::FSignalFlowDashboardViewFactory::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "AudioDashboard_SignalFlow_DisplayName", "Signal Flow". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 175–178

```
177 Возвращает LOCTEXT("AudioDashboard_SignalFlow_DisplayName", "Signal Flow")
```

<a id="sym-100554"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::GetIcon

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SignalFlowDashboardViewFactory.cpp, строка 180 · function

```
FSlateIcon UE::Audio::Insights::FSignalFlowDashboardViewFactory::GetIcon() const
```

AST · строки 180–183

```
182 Возвращает FSlateStyle::Get().CreateIcon("AudioInsights.Icon.Submix")
```

<a id="sym-100555"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::GetDefaultTabStack

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SignalFlowDashboardViewFactory.cpp, строка 185 · function

```
EDefaultDashboardTabStack UE::Audio::Insights::FSignalFlowDashboardViewFactory::GetDefaultTabStack() const
```

AST · строки 185–188

```
187 Возвращает EDefaultDashboardTabStack::Analysis
```

<a id="sym-100556"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::MakeWidget

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SignalFlowDashboardViewFactory.cpp, строка 190 · function

```
TSharedRef<SWidget> UE::Audio::Insights::FSignalFlowDashboardViewFactory::MakeWidget(TSharedRef<SDockTab> OwnerTab,const FSpawnTabArgs & SpawnTabArgs)
```

AST · строки 190–242

```
192 Объявляет — using namespace FSignalFlowDashboardViewFactoryPrivate;
194 Записывает в bSentSelectedNodeDestroyedNotification значение false
196 Если (!DashboardWidget.IsValid())
198   Операция — SAssignNew(DashboardWidget, SSignalFlowDashboard) + SSignalFlowDashboard::Slot() .AutoHeight() [ CreateToolbar() ] + SSignalFlowDashboard::Slot() .FillHeight(1.0f) [ SAssignNew(MainSplitter, SSplitter) .Orientation(Orient_Horizontal) .ResizeMode(ESplitterResizeMode::Fill) .PhysicalSplitterHandleSize(4.0f) .HitDetectionSplitterHandleSize(6.0f) .OnSplitterFinishedResizing(this, &FSignalFlowDashboardViewFactory::OnMainSplitterFinishedResizing) + SSplitter::Slot() .Value(1.0f - GraphWidthRatio) [ CreateSelectionPanel() ] + SSplitter::Slot() .Value(GraphWidthRatio) [ CreateGraphSection() ] ]
229   Вызывает DashboardWidget->SetOnKeyDownHandler(FOnKeyDown::CreateSP(this, &FSignalFlowDashboardViewFactory::OnKeyDown))
232   Вызывает OnRequestGraphRefresh()
233   Вызывает RefreshFilteredEntriesListView()
236 Ветка препроцессора — #if WITH_EDITOR
238   Вызывает FSignalFlowSettings::OnRequestReadSettings.Broadcast()
241 Возвращает DashboardWidget->AsShared()
```

<a id="sym-100557"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::OnKeyDown

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SignalFlowDashboardViewFactory.cpp, строка 244 · function

```
FReply UE::Audio::Insights::FSignalFlowDashboardViewFactory::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST с фрагментами · строки 244–261

```
246 Если (GraphWidgetContents.IsValid())
248   Если (CommandList && CommandList->ProcessCommandBindings(InKeyEvent))
250     Возвращает FReply::Handled()
252   Ветка препроцессора — #if WITH_EDITOR
253     Объявляет — else if (AssetContextMenuHelper.ProcessCommandBindings(InKeyEvent))
255     Возвращает FReply::Handled()
260 Возвращает FReply::Unhandled()
```

<a id="sym-100558"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::Reset

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SignalFlowDashboardViewFactory.cpp, строка 263 · function

```
void UE::Audio::Insights::FSignalFlowDashboardViewFactory::Reset()
```

AST · строки 263–276

```
265 Если (GraphWidgetContents.IsValid())
267   Вызывает GraphWidgetContents->ResetGraph()
270 Вызывает SelectedItem.Reset()
271 Вызывает XPosFocusNodeEntryKey.Reset()
273 Вызывает SetNewSelection(nullptr)
275 Записывает в bAutoFocusAfterGraphRefresh значение true
```

<a id="sym-100559"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::SRowWidget::Construct

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SignalFlowDashboardViewFactory.cpp, строка 278 · function

```
void UE::Audio::Insights::FSignalFlowDashboardViewFactory::SRowWidget::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwnerTable,TSharedPtr<FSignalFlowDashboardEntry> Entry)
```

Границы Ctags · строки 278–315

```
280 Если (!Entry.IsValid())
282   Завершает вызов без значения
285 Записывает в RowEntry значение Entry
287 Вызывает STableRow<TSharedPtr<FSignalFlowDashboardEntry>>::Construct ( STableRow<TSharedPtr<FSignalFlowDashboardEntry>>::FArguments() .Style(InArgs._Style) .Padding(4.0f) .Content() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(0.0f, 0.0f, 4.0f, 0.0f) [ SNew(SImage) .Image(FSlateStyle::Get().CreateIcon(RowEntry->IconName).GetIcon()) .ColorAndOpacity(SSignalFlowGraphStyle::GetNodeAccentColor(RowEntry->EntryType)) ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(STextBlock) .Text(RowEntry->GetDisplayName()) .ToolTipText(RowEntry->GetDisplayName()) ] ] , InOwnerTable )
```

<a id="sym-100560"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::GetRowStyle

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SignalFlowDashboardViewFactory.cpp, строка 317 · function

```
const FTableRowStyle * UE::Audio::Insights::FSignalFlowDashboardViewFactory::GetRowStyle() const
```

AST · строки 317–320

```
319 Возвращает &FSlateStyle::Get().GetWidgetStyle<FTableRowStyle>("TreeDashboard.TableViewRow")
```

<a id="sym-100561"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::BindCommands

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SignalFlowDashboardViewFactory.cpp, строка 322 · function

```
void UE::Audio::Insights::FSignalFlowDashboardViewFactory::BindCommands()
```

AST с фрагментами · строки 322–388

```
324 Записывает в CommandList значение MakeShared<FUICommandList>()
326 Объявляет — const FSignalFlowEditorCommands& Commands = FSignalFlowEditorCommands::Get();
328 Вызывает CommandList->MapAction( Commands.GetToggleHorizontalViewCommand(), FExecuteAction::CreateLambda([this]() { ToggleGraphOrientation(); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([this]() { return GraphWidgetContents.IsValid() && GraphWidgetContents->GetGraphOrientation() == Orient_Horizontal; }))
334 Вызывает CommandList->MapAction( Commands.GetJustifyEdgeCommand(), FExecuteAction::CreateLambda([this]() { SetJustification(ESignalFlowJustification::Edge); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([this]() { return GraphJustification == ESignalFlowJustification::Edge; }))
340 Вызывает CommandList->MapAction( Commands.GetJustifyCenterCommand(), FExecuteAction::CreateLambda([this]() { SetJustification(ESignalFlowJustification::Center); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([this]() { return GraphJustification == ESignalFlowJustification::Center; }))
346 Вызывает CommandList->MapAction( Commands.GetShowNodeDetailsCommand(), FExecuteAction::CreateLambda([this]() { ToggleShowNodeDetails(); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([this]() { return bShowNodeDetails; }))
352 Вызывает CommandList->MapAction( Commands.GetPauseOnSelectCommand(), FExecuteAction::CreateLambda([this]() { TogglePauseGraphEnabled(); }), #if WITH_EDITOR FCanExecuteAction(), #else FCanExecuteAction::CreateLambda([this]() { return !IsReadingTraceFile(); }), #endif // WITH_EDITOR FIsActionChecked::CreateLambda([this]() { return bPauseGraphOnSelect; }))
366 Вызывает CommandList->MapAction( Commands.GetToggleAnimateWiresCommand(), FExecuteAction::CreateLambda([this]() { ToggleAnimateWires(); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([this]() { return bAnimateWires; }))
372 Вызывает CommandList->MapAction( Commands.GetCenterViewCommand(), FExecuteAction::CreateLambda([this]() { ScrollGraphViewToSelectedNode(true /*bResetZoom*/); }))
376 Вызывает CommandList->MapAction( Commands.GetResetTimestampPauseCommand(), FExecuteAction::CreateLambda([this]() { ResetPauseTimestamp(); }), #if WITH_EDITOR FCanExecuteAction() #else FCanExecuteAction::CreateLambda([this]() { return !IsReadingTraceFile(); }) #endif // WITH_EDITOR )
```

<a id="sym-100562"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::BindCommands::__anona46e49530102

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SignalFlowDashboardViewFactory.cpp, строка 330 · function

```
UE::Audio::Insights::FSignalFlowDashboardViewFactory::BindCommands::__anona46e49530102()
```

Лямбда AST · строки 330–330

```
330 Захват лямбды — [this]
330 Вызывает ToggleGraphOrientation()
```

<a id="sym-100563"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::BindCommands::__anona46e49530202

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SignalFlowDashboardViewFactory.cpp, строка 332 · function

```
UE::Audio::Insights::FSignalFlowDashboardViewFactory::BindCommands::__anona46e49530202()
```

Лямбда AST · строки 332–332

```
332 Захват лямбды — [this]
332 Возвращает GraphWidgetContents.IsValid() && GraphWidgetContents->GetGraphOrientation() == Orient_Horizontal
```

<a id="sym-100564"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::BindCommands::__anona46e49530302

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SignalFlowDashboardViewFactory.cpp, строка 336 · function

```
UE::Audio::Insights::FSignalFlowDashboardViewFactory::BindCommands::__anona46e49530302()
```

Лямбда AST · строки 336–336

```
336 Захват лямбды — [this]
336 Вызывает SetJustification(ESignalFlowJustification::Edge)
```

<a id="sym-100565"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::BindCommands::__anona46e49530402

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SignalFlowDashboardViewFactory.cpp, строка 338 · function

```
UE::Audio::Insights::FSignalFlowDashboardViewFactory::BindCommands::__anona46e49530402()
```

Лямбда AST · строки 338–338

```
338 Захват лямбды — [this]
338 Возвращает GraphJustification == ESignalFlowJustification::Edge
```

<a id="sym-100566"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::BindCommands::__anona46e49530502

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SignalFlowDashboardViewFactory.cpp, строка 342 · function

```
UE::Audio::Insights::FSignalFlowDashboardViewFactory::BindCommands::__anona46e49530502()
```

Лямбда AST · строки 342–342

```
342 Захват лямбды — [this]
342 Вызывает SetJustification(ESignalFlowJustification::Center)
```

<a id="sym-100567"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::BindCommands::__anona46e49530602

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SignalFlowDashboardViewFactory.cpp, строка 344 · function

```
UE::Audio::Insights::FSignalFlowDashboardViewFactory::BindCommands::__anona46e49530602()
```

Лямбда AST · строки 344–344

```
344 Захват лямбды — [this]
344 Возвращает GraphJustification == ESignalFlowJustification::Center
```

<a id="sym-100568"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::BindCommands::__anona46e49530702

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SignalFlowDashboardViewFactory.cpp, строка 348 · function

```
UE::Audio::Insights::FSignalFlowDashboardViewFactory::BindCommands::__anona46e49530702()
```

Лямбда AST · строки 348–348

```
348 Захват лямбды — [this]
348 Вызывает ToggleShowNodeDetails()
```

<a id="sym-100569"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::BindCommands::__anona46e49530802

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SignalFlowDashboardViewFactory.cpp, строка 350 · function

```
UE::Audio::Insights::FSignalFlowDashboardViewFactory::BindCommands::__anona46e49530802()
```

Лямбда AST · строки 350–350

```
350 Захват лямбды — [this]
350 Возвращает bShowNodeDetails
```

<a id="sym-100570"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::BindCommands::__anona46e49530902

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SignalFlowDashboardViewFactory.cpp, строка 354 · function

```
UE::Audio::Insights::FSignalFlowDashboardViewFactory::BindCommands::__anona46e49530902()
```

Лямбда AST · строки 354–354

```
354 Захват лямбды — [this]
354 Вызывает TogglePauseGraphEnabled()
```

<a id="sym-100571"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::BindCommands::__anona46e49530a02

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SignalFlowDashboardViewFactory.cpp, строка 364 · function

```
UE::Audio::Insights::FSignalFlowDashboardViewFactory::BindCommands::__anona46e49530a02()
```

Лямбда AST · строки 364–364

```
364 Захват лямбды — [this]
364 Возвращает bPauseGraphOnSelect
```

<a id="sym-100572"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::BindCommands::__anona46e49530b02

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SignalFlowDashboardViewFactory.cpp, строка 368 · function

```
UE::Audio::Insights::FSignalFlowDashboardViewFactory::BindCommands::__anona46e49530b02()
```

Лямбда AST · строки 368–368

```
368 Захват лямбды — [this]
368 Вызывает ToggleAnimateWires()
```

<a id="sym-100573"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::BindCommands::__anona46e49530c02

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SignalFlowDashboardViewFactory.cpp, строка 370 · function

```
UE::Audio::Insights::FSignalFlowDashboardViewFactory::BindCommands::__anona46e49530c02()
```

Лямбда AST · строки 370–370

```
370 Захват лямбды — [this]
370 Возвращает bAnimateWires
```

<a id="sym-100574"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::BindCommands::__anona46e49530d02

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SignalFlowDashboardViewFactory.cpp, строка 374 · function

```
UE::Audio::Insights::FSignalFlowDashboardViewFactory::BindCommands::__anona46e49530d02()
```

Лямбда AST · строки 374–374

```
374 Захват лямбды — [this]
374 Вызывает ScrollGraphViewToSelectedNode(true /*bResetZoom*/)
```

<a id="sym-100575"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::BindCommands::__anona46e49530e02

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SignalFlowDashboardViewFactory.cpp, строка 378 · function

```
UE::Audio::Insights::FSignalFlowDashboardViewFactory::BindCommands::__anona46e49530e02()
```

Лямбда AST · строки 378–378

```
378 Захват лямбды — [this]
378 Вызывает ResetPauseTimestamp()
```

<a id="sym-100576"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::CreateToolbar

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SignalFlowDashboardViewFactory.cpp, строка 390 · function

```
TSharedRef<SWidget> UE::Audio::Insights::FSignalFlowDashboardViewFactory::CreateToolbar()
```

AST с фрагментами · строки 390–471

```
392 Объявляет — using namespace FSignalFlowDashboardViewFactoryPrivate;
394 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Left) .AutoWidth() [ CreateToolbarToggleControls() ] + SHorizontalBox::Slot() .HAlign(HAlign_Left) .AutoWidth() .Padding(ToolbarButtonPaddingX, 0.0f) [ SNew(SSeparator) .Orientation(EOrientation::Orient_Vertical) ] + SHorizontalBox::Slot() .HAlign(HAlign_Left) .AutoWidth() [ CreateToolbarButtonActions() ] + SHorizontalBox::Slot() .HAlign(HAlign_Left) .AutoWidth() .Padding(ToolbarButtonPaddingX, 0.0f) [ SNew(SSeparator) .Orientation(EOrientation::Orient_Vertical) ]
428 Ветка препроцессора — #if MUTE_SOLO_ENABLED
429   Операция — + SHorizontalBox::Slot() .HAlign(HAlign_Left) .AutoWidth() [ CreateToolbarClearMuteSoloButton() ] + SHorizontalBox::Slot() .HAlign(HAlign_Left) .AutoWidth() .Padding(ToolbarButtonPaddingX, 0.0f) [ SNew(SSeparator) .Orientation(EOrientation::Orient_Vertical) ]
446 Операция — + SHorizontalBox::Slot() .HAlign(HAlign_Left) .AutoWidth() [ CreateToolbarIndicators() ] + SHorizontalBox::Slot() .HAlign(HAlign_Left) .AutoWidth() .Padding(ToolbarButtonPaddingX, 0.0f) [ SNew(SSeparator) .Orientation(EOrientation::Orient_Vertical) ] + SHorizontalBox::Slot() .FillWidth(1.0f) + SHorizontalBox::Slot() .HAlign(HAlign_Right) .AutoWidth() [ CreateToolbarSettingsMenu() ]
```

<a id="sym-100577"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::CreateToolbarSettingsMenu

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SignalFlowDashboardViewFactory.cpp, строка 473 · function

```
TSharedRef<SWidget> UE::Audio::Insights::FSignalFlowDashboardViewFactory::CreateToolbarSettingsMenu()
```

AST · строки 473–497

```
475 Объявляет — using namespace FSignalFlowDashboardViewFactoryPrivate;
477 Возвращает SNew(SComboButton) .ComboButtonStyle(&FAppStyle::Get().GetWidgetStyle<FComboButtonStyle>("SimpleComboButton")) .OnGetMenuContent(this, &FSignalFlowDashboardViewFactory::OnGetSettingsMenuContent) .MenuPlacement(EMenuPlacement::MenuPlacement_ComboBoxRight) .HasDownArrow(false) .ToolTipText(LOCTEXT("AudioDashboard_SignalFlow_SettingsTooltip", "Open the settings menu.")) .ButtonContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(5.0, 0.0f) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(FSlateStyle::Get().GetBrush("AudioInsights.Icon.Settings")) ] ]
```

<a id="sym-100578"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::CreateToolbarToggleControls

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SignalFlowDashboardViewFactory.cpp, строка 499 · function

```
TSharedRef<SWidget> UE::Audio::Insights::FSignalFlowDashboardViewFactory::CreateToolbarToggleControls()
```

AST с фрагментами · строки 499–593

```
501 Объявляет — using namespace FSignalFlowDashboardViewFactoryPrivate;
503 Объявляет — const FSlateStyle& Style = FSlateStyle::Get();
505 Объявляет — TFunction<FSlateColor()> HorizontalFlowColorFunc = [this]() { return GraphWidgetContents.IsValid() && GraphWidgetContents->GetGraphOrientation() == Orient_Horizontal ? FSlateColor(FColor::Green) : FSlateColor::UseForeground(); };
510 Объявляет — TFunction<FSlateColor()> NodeDetailsColorFunc = [this]() { return bShowNodeDetails ? FSlateColor(FColor::Green) : FSlateColor::UseForeground(); };
515 Объявляет — TFunction<FSlateColor()> PauseOnSelectColorFunc = [this]() { return bPauseGraphOnSelect ? FSlateColor(FColor::Green) : FSlateColor::UseForeground(); };
520 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(ToolbarButtonPaddingX, ToolbarButtonPaddingY) [ SNew(SButton) .ButtonStyle(&FAppStyle::Get().GetWidgetStyle<FButtonStyle>(ButtonStyleName)) .ToolTipText(LOCTEXT("AudioDashboard_SignalFlow_HorizontalFlowTooltip", "Toggles between horizontally/vertically orienting the Signal Flow graph. (Ctrl + h)")) .OnClicked_Lambda([this]() { ToggleGraphOrientation(); return FReply::Handled(); }) [ Style.CreateToggleButtonContent("AudioInsights.Icon.SignalFlow.HorizontalFlow", ButtonTextStyleName, HorizontalFlowColorFunc, []() { return LOCTEXT("AudioDashboard_SignalFlow_HorizontalFlow", "Horizontal Flow"); }, ToolbarButtonHeight) ] ] + SHorizontalBox::Slot() .AutoWidth() .Padding(ToolbarButtonPaddingX, ToolbarButtonPaddingY) [ SNew(SButton) .ButtonStyle(&FAppStyle::Get().GetWidgetStyle<FButtonStyle>(ButtonStyleName)) .ToolTipText(LOCTEXT("AudioDashboard_SignalFlow_NodeDetailsTooltip", "Toggles visibility of node details. (Ctrl + d)")) .OnClicked_Lambda([this]() { ToggleShowNodeDetails(); return FReply::Handled(); }) [ Style.CreateToggleButtonContent("AudioInsights.Icon.SignalFlow.NodeDetails", ButtonTextStyleName, NodeDetailsColorFunc, []() { return LOCTEXT("AudioDashboard_SignalFlow_NodeDetails", "Node Details"); }, ToolbarButtonHeight) ] ] + SHorizontalBox::Slot() .AutoWidth() .Padding(ToolbarButtonPaddingX, ToolbarButtonPaddingY) [ SNew(SButton) .ButtonStyle(&FAppStyle::Get().GetWidgetStyle<FButtonStyle>(ButtonStyleName)) .ToolTipText(LOCTEXT("AudioDashboard_SignalFlow_PauseTimestampTooltip", "Toggles pausing the graph at the current timestamp when selecting a node. (Ctrl + p)")) #if !WITH_EDITOR .Visibility_Lambda([this]() { return IsReadingTraceFile() ? EVisibility::Collapsed : EVisibility::Visible; }) #endif // !WITH_EDITOR .OnClicked_Lambda([this]() { TogglePauseGraphEnabled(); return FReply::Handled(); }) [ Style.CreateToggleButtonContent("AudioInsights.Icon.Pause", ButtonTextStyleName, PauseOnSelectColorFunc, []() { return LOCTEXT("AudioDashboard_SignalFlow_PauseTimestamp", "Pause on Select"); }, ToolbarButtonHeight) ] ]
```

<a id="sym-100579"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::CreateToolbarToggleControls::__anona46e49530f02

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SignalFlowDashboardViewFactory.cpp, строка 506 · function

```
UE::Audio::Insights::FSignalFlowDashboardViewFactory::CreateToolbarToggleControls::__anona46e49530f02()
```

Лямбда AST · строки 506–508

```
505 Захват лямбды — [this]
507 Возвращает GraphWidgetContents.IsValid() && GraphWidgetContents->GetGraphOrientation() == Orient_Horizontal ? FSlateColor(FColor::Green) : FSlateColor::UseForeground()
```

<a id="sym-100580"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::CreateToolbarToggleControls::__anona46e49531002

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SignalFlowDashboardViewFactory.cpp, строка 511 · function

```
UE::Audio::Insights::FSignalFlowDashboardViewFactory::CreateToolbarToggleControls::__anona46e49531002()
```

Лямбда AST · строки 511–513

```
510 Захват лямбды — [this]
512 Возвращает bShowNodeDetails ? FSlateColor(FColor::Green) : FSlateColor::UseForeground()
```

<a id="sym-100581"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::CreateToolbarToggleControls::__anona46e49531102

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SignalFlowDashboardViewFactory.cpp, строка 516 · function

```
UE::Audio::Insights::FSignalFlowDashboardViewFactory::CreateToolbarToggleControls::__anona46e49531102()
```

Лямбда AST · строки 516–518

```
515 Захват лямбды — [this]
517 Возвращает bPauseGraphOnSelect ? FSlateColor(FColor::Green) : FSlateColor::UseForeground()
```

<a id="sym-100582"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::CreateToolbarToggleControls::__anona46e49531202

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SignalFlowDashboardViewFactory.cpp, строка 530 · function

```
UE::Audio::Insights::FSignalFlowDashboardViewFactory::CreateToolbarToggleControls::__anona46e49531202()
```

Лямбда AST · строки 530–534

```
529 Захват лямбды — [this]
531 Вызывает ToggleGraphOrientation()
533 Возвращает FReply::Handled()
```

<a id="sym-100583"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::CreateToolbarToggleControls::__anona46e49531302

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SignalFlowDashboardViewFactory.cpp, строка 539 · function

```
UE::Audio::Insights::FSignalFlowDashboardViewFactory::CreateToolbarToggleControls::__anona46e49531302()
```

Лямбда AST · строки 539–539

```
539 Захват лямбды — []
539 Возвращает LOCTEXT("AudioDashboard_SignalFlow_HorizontalFlow", "Horizontal Flow")
```

<a id="sym-100584"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::CreateToolbarToggleControls::__anona46e49531402

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SignalFlowDashboardViewFactory.cpp, строка 552 · function

```
UE::Audio::Insights::FSignalFlowDashboardViewFactory::CreateToolbarToggleControls::__anona46e49531402()
```

Лямбда AST · строки 552–556

```
551 Захват лямбды — [this]
553 Вызывает ToggleShowNodeDetails()
555 Возвращает FReply::Handled()
```

<a id="sym-100585"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::CreateToolbarToggleControls::__anona46e49531502

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SignalFlowDashboardViewFactory.cpp, строка 561 · function

```
UE::Audio::Insights::FSignalFlowDashboardViewFactory::CreateToolbarToggleControls::__anona46e49531502()
```

Лямбда AST · строки 561–561

```
561 Захват лямбды — []
561 Возвращает LOCTEXT("AudioDashboard_SignalFlow_NodeDetails", "Node Details")
```

<a id="sym-100586"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::CreateToolbarToggleControls::__anona46e49531602

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SignalFlowDashboardViewFactory.cpp, строка 575 · function

```
UE::Audio::Insights::FSignalFlowDashboardViewFactory::CreateToolbarToggleControls::__anona46e49531602()
```

Лямбда AST · строки 575–577

```
574 Захват лямбды — [this]
576 Возвращает IsReadingTraceFile() ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-100587"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::CreateToolbarToggleControls::__anona46e49531702

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SignalFlowDashboardViewFactory.cpp, строка 580 · function

```
UE::Audio::Insights::FSignalFlowDashboardViewFactory::CreateToolbarToggleControls::__anona46e49531702()
```

Лямбда AST · строки 580–584

```
579 Захват лямбды — [this]
581 Вызывает TogglePauseGraphEnabled()
583 Возвращает FReply::Handled()
```

<a id="sym-100588"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::CreateToolbarToggleControls::__anona46e49531802

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SignalFlowDashboardViewFactory.cpp, строка 589 · function

```
UE::Audio::Insights::FSignalFlowDashboardViewFactory::CreateToolbarToggleControls::__anona46e49531802()
```

Лямбда AST · строки 589–589

```
589 Захват лямбды — []
589 Возвращает LOCTEXT("AudioDashboard_SignalFlow_PauseTimestamp", "Pause on Select")
```

<a id="sym-100589"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::CreateToolbarButtonActions

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SignalFlowDashboardViewFactory.cpp, строка 595 · function

```
TSharedRef<SWidget> UE::Audio::Insights::FSignalFlowDashboardViewFactory::CreateToolbarButtonActions()
```

AST · строки 595–663

```
597 Объявляет — using namespace FSignalFlowDashboardViewFactoryPrivate;
599 Объявляет — const FSlateStyle& Style = FSlateStyle::Get();
602 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(ToolbarButtonPaddingX, ToolbarButtonPaddingY) [ SNew(SButton) .ButtonStyle(&FAppStyle::Get().GetWidgetStyle<FButtonStyle>(ButtonStyleName)) .ToolTipText(LOCTEXT("AudioDashboard_SignalFlow_CenterViewTooltip", "Focus the graph view on the selected node. (Ctrl + f)")) .OnClicked_Lambda([this]() { return ScrollGraphViewToSelectedNode(true /*bResetZoom*/); }) [ Style.CreateButtonContentWidget("AudioInsights.Icon.SignalFlow.CenterView", FText::GetEmpty(), ButtonTextStyleName) ] ] + SHorizontalBox::Slot() .AutoWidth() .Padding(ToolbarButtonPaddingX, ToolbarButtonPaddingY) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(SSegmentedControl<ESignalFlowJustification>) .OnValueChanged(this, &FSignalFlowDashboardViewFactory::SetJustification) .Value_Lambda([this] { return GraphJustification; }) + SSegmentedControl<ESignalFlowJustification>::Slot(ESignalFlowJustification::Edge) .ToolTip(LOCTEXT("AudioDashboard_SignalFlow_Justification_Top_Tooltip", "Position nodes towards one edge of the graph.")) .Icon_Lambda([this]() -> const FSlateBrush* { if (!GraphWidgetContents.IsValid()) { return nullptr; } return GraphWidgetContents->GetGraphOrientation() == EOrientation::Orient_Horizontal ? FSlateStyle::Get().GetBrush("AudioInsights.Icon.SignalFlow.AlignHorizontalTop") : FSlateStyle::Get().GetBrush("AudioInsights.Icon.SignalFlow.AlignVerticalLeft"); }) + SSegmentedControl<ESignalFlowJustification>::Slot(ESignalFlowJustification::Center) .ToolTip(LOCTEXT("AudioDashboard_SignalFlow_Justification_Center_Tooltip", "Position nodes around the center of the graph.")) .Icon_Lambda([this]() -> const FSlateBrush* { if (!GraphWidgetContents.IsValid()) { return nullptr; } return GraphWidgetContents->GetGraphOrientation() == EOrientation::Orient_Horizontal ? FSlateStyle::Get().GetBrush("AudioInsights.Icon.SignalFlow.AlignHorizontalCenter") : FSlateStyle::Get().GetBrush("AudioInsights.Icon.SignalFlow.AlignVerticalCenter"); }) ] ]
```

<a id="sym-100590"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::CreateToolbarButtonActions::__anona46e49531902

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SignalFlowDashboardViewFactory.cpp, строка 612 · function

```
UE::Audio::Insights::FSignalFlowDashboardViewFactory::CreateToolbarButtonActions::__anona46e49531902()
```

Лямбда AST · строки 612–614

```
611 Захват лямбды — [this]
613 Возвращает ScrollGraphViewToSelectedNode(true /*bResetZoom*/)
```

<a id="sym-100591"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::CreateToolbarButtonActions::__anona46e49531a02

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SignalFlowDashboardViewFactory.cpp, строка 632 · function

```
UE::Audio::Insights::FSignalFlowDashboardViewFactory::CreateToolbarButtonActions::__anona46e49531a02
```

Лямбда AST · строки 632–634

```
631 Захват лямбды — [this]
633 Возвращает GraphJustification
```

<a id="sym-100592"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::CreateToolbarButtonActions::__anona46e49531b02

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SignalFlowDashboardViewFactory.cpp, строка 639 · function

```
const FSlateBrush * UE::Audio::Insights::FSignalFlowDashboardViewFactory::CreateToolbarButtonActions::__anona46e49531b02()
```

Лямбда AST · строки 639–647

```
638 Захват лямбды — [this]
640 Если (!GraphWidgetContents.IsValid())
642   Возвращает nullptr
645 Возвращает GraphWidgetContents->GetGraphOrientation() == EOrientation::Orient_Horizontal ? FSlateStyle::Get().GetBrush("AudioInsights.Icon.SignalFlow.AlignHorizontalTop") : FSlateStyle::Get().GetBrush("AudioInsights.Icon.SignalFlow.AlignVerticalLeft")
```

<a id="sym-100593"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::CreateToolbarButtonActions::__anona46e49531c02

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SignalFlowDashboardViewFactory.cpp, строка 652 · function

```
const FSlateBrush * UE::Audio::Insights::FSignalFlowDashboardViewFactory::CreateToolbarButtonActions::__anona46e49531c02()
```

Лямбда AST · строки 652–660

```
651 Захват лямбды — [this]
653 Если (!GraphWidgetContents.IsValid())
655   Возвращает nullptr
658 Возвращает GraphWidgetContents->GetGraphOrientation() == EOrientation::Orient_Horizontal ? FSlateStyle::Get().GetBrush("AudioInsights.Icon.SignalFlow.AlignHorizontalCenter") : FSlateStyle::Get().GetBrush("AudioInsights.Icon.SignalFlow.AlignVerticalCenter")
```

<a id="sym-100594"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::CreateToolbarClearMuteSoloButton

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SignalFlowDashboardViewFactory.cpp, строка 666 · function

```
TSharedRef<SWidget> UE::Audio::Insights::FSignalFlowDashboardViewFactory::CreateToolbarClearMuteSoloButton()
```

AST · строки 666–686

```
668 Объявляет — using namespace FSignalFlowDashboardViewFactoryPrivate;
670 Объявляет — const FSlateStyle& Style = FSlateStyle::Get();
672 Возвращает SNew(SButton) .ButtonStyle(&FAppStyle::Get().GetWidgetStyle<FButtonStyle>(ButtonStyleName)) .ToolTipText(LOCTEXT("AudioDashboard_SignalFlow_ClearMutesAndSolosTooltip", "Clears all assigned mute/solo states.")) .OnClicked_Lambda([this]() { if (FAudioDeviceManager* const AudioDeviceManager = FAudioDeviceManager::Get()) { AudioDeviceManager->GetDebugger().ClearMutesAndSolos(); } return FReply::Handled(); }) [ Style.CreateButtonContentWidget("AudioInsights.Icon.SoundDashboard.Reset", LOCTEXT("AudioDashboard_SignalFlow_ClearMutesAndSolosText", "Clear All Mutes/Solos"), ButtonTextStyleName) ]
```

<a id="sym-100595"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::CreateToolbarClearMuteSoloButton::__anona46e49531d02

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SignalFlowDashboardViewFactory.cpp, строка 676 · function

```
UE::Audio::Insights::FSignalFlowDashboardViewFactory::CreateToolbarClearMuteSoloButton::__anona46e49531d02()
```

Лямбда AST · строки 676–682

```
675 Захват лямбды — [this]
677 Если (FAudioDeviceManager* const AudioDeviceManager = FAudioDeviceManager::Get())
679   Вызывает AudioDeviceManager->GetDebugger().ClearMutesAndSolos()
681 Возвращает FReply::Handled()
```

<a id="sym-100596"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::CreateToolbarIndicators

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SignalFlowDashboardViewFactory.cpp, строка 689 · function

```
TSharedRef<SWidget> UE::Audio::Insights::FSignalFlowDashboardViewFactory::CreateToolbarIndicators()
```

AST · строки 689–716

```
691 Объявляет — using namespace FSignalFlowDashboardViewFactoryPrivate;
693 Объявляет — const FSlateStyle& Style = FSlateStyle::Get();
695 Объявляет — TFunction<FSlateColor()> HighlightPathColorFunc = []() { return FSlateApplication::Get().GetModifierKeys().IsShiftDown() ? FStyleColors::AccentYellow : FSlateColor::UseForeground(); };
700 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(ToolbarButtonPaddingX, ToolbarButtonPaddingY) [ SNew(SBox) .ToolTipText(LOCTEXT("AudioDashboard_SignalFlow_HighlightPathTooltip", "Hold Shift and click a node to highlight its connection path.")) [ Style.CreateToggleButtonContent("AudioInsights.Icon.SignalFlow.HighlightPath", ButtonTextStyleName, HighlightPathColorFunc, []() { return LOCTEXT("AudioDashboard_SignalFlow_HighlightPath", "Highlight Path"); }, ToolbarButtonHeight) ] ]
```

<a id="sym-100597"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::CreateToolbarIndicators::__anona46e49531e02

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SignalFlowDashboardViewFactory.cpp, строка 696 · function

```
UE::Audio::Insights::FSignalFlowDashboardViewFactory::CreateToolbarIndicators::__anona46e49531e02()
```

Лямбда AST · строки 696–698

```
695 Захват лямбды — []
697 Возвращает FSlateApplication::Get().GetModifierKeys().IsShiftDown() ? FStyleColors::AccentYellow : FSlateColor::UseForeground()
```

<a id="sym-100598"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::CreateToolbarIndicators::__anona46e49531f02

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SignalFlowDashboardViewFactory.cpp, строка 712 · function

```
UE::Audio::Insights::FSignalFlowDashboardViewFactory::CreateToolbarIndicators::__anona46e49531f02()
```

Лямбда AST · строки 712–712

```
712 Захват лямбды — []
712 Возвращает LOCTEXT("AudioDashboard_SignalFlow_HighlightPath", "Highlight Path")
```

<a id="sym-100599"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::OnGetSettingsMenuContent

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SignalFlowDashboardViewFactory.cpp, строка 718 · function

```
TSharedRef<SWidget> UE::Audio::Insights::FSignalFlowDashboardViewFactory::OnGetSettingsMenuContent()
```

AST · строки 718–751

```
720 Если (!CommandList.IsValid())
722   Возвращает SNullWidget::NullWidget
725 Объявляет — FMenuBuilder MenuBuilder(false /*bShouldCloseWindowAfterMenuSelection*/, CommandList);
727 Объявляет — const FSignalFlowEditorCommands& Commands = FSignalFlowEditorCommands::Get();
729 Вызывает MenuBuilder.BeginSection("SignalFlowSettingActions", LOCTEXT("AudioDashboard_SignalFlow_Settings_HeaderText", "Settings"))
731 Вызывает CreateAmpDisplayModeToggle(MenuBuilder)
732 Вызывает MenuBuilder.AddMenuEntry(Commands.GetToggleAnimateWiresCommand())
734 Вызывает MenuBuilder.AddSubMenu ( LOCTEXT("AudioDashboard_SignalFlow_Settings_NodeDetailFilters", "Node Detail Filters"), LOCTEXT("AudioDashboard_SignalFlow_Settings_NodeDetailFiltersTooltip", "Choose which parameters are visible on the Signal Flow graph"), FNewMenuDelegate::CreateRaw(this, &FSignalFlowDashboardViewFactory::BuildNodeDetailFiltersMenuContent) )
742 Вызывает MenuBuilder.EndSection()
744 Вызывает MenuBuilder.BeginSection("GraphPadding", LOCTEXT("AudioDashboard_SignalFlow_Settings_GraphPadding_HeaderText", "Graph Padding"))
746 Вызывает CreateNodePaddingControls(MenuBuilder)
748 Вызывает MenuBuilder.EndSection()
750 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-100600"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::BuildJustificationMenuContent

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SignalFlowDashboardViewFactory.cpp, строка 753 · function

```
void UE::Audio::Insights::FSignalFlowDashboardViewFactory::BuildJustificationMenuContent(FMenuBuilder & OutMenuBuilder)
```

AST · строки 753–759

```
755 Объявляет — const FSignalFlowEditorCommands& Commands = FSignalFlowEditorCommands::Get();
757 Вызывает OutMenuBuilder.AddMenuEntry(Commands.GetJustifyEdgeCommand())
758 Вызывает OutMenuBuilder.AddMenuEntry(Commands.GetJustifyCenterCommand())
```

<a id="sym-100601"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::BuildNodeDetailFiltersMenuContent

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SignalFlowDashboardViewFactory.cpp, строка 761 · function

```
void UE::Audio::Insights::FSignalFlowDashboardViewFactory::BuildNodeDetailFiltersMenuContent(FMenuBuilder & OutMenuBuilder)
```

AST · строки 761–814

```
763 Объявляет — using namespace FSignalFlowDashboardViewFactoryPrivate;
765 Объявляет — const FSignalFlowEditorCommands& Commands = FSignalFlowEditorCommands::Get();
767 Вызывает OutMenuBuilder.AddMenuEntry ( LOCTEXT("AudioDashboard_SignalFlow_Settings_ToggleAllNodeDetails", "Show all"), FText::GetEmpty(), FSlateIcon(), FUIAction ( FExecuteAction::CreateSP(this, &FSignalFlowDashboardViewFactory::ToggleEnableAllNodeDetailFilters), FCanExecuteAction::CreateLambda([]() { return true; }), FGetActionCheckState::CreateLambda([this]() { return NodeDetailFilters.GetShowAllNodeDetailFiltersCheckboxState(); }) ), NAME_None, EUserInterfaceActionType::ToggleButton )
782 Объявляет — const uint8 NumFilters = static_cast<uint8>(ESignalFlowNodeDetailParam::MAX);
784 Цикл — for (uint8 FilterID = 0u; FilterID < NumFilters; ++FilterID)
786   Объявляет — const ESignalFlowNodeDetailParam ParamType = static_cast<ESignalFlowNodeDetailParam>(FilterID);
788   Вызывает OutMenuBuilder.AddMenuEntry ( GetParamFilterName(ParamType), FText::GetEmpty(), FSlateIcon(), FUIAction ( FExecuteAction::CreateLambda([this, ParamType]() { const bool bParamIsVisible = NodeDetailFilters.GetParameterIsVisible(ParamType); NodeDetailFilters.SetParameterVisibility(ParamType, !bParamIsVisible); #if WITH_EDITOR FSignalFlowSettings::OnRequestWriteSettings.Broadcast(); #endif // WITH_EDITOR }), FCanExecuteAction::CreateLambda([]() { return true; }), FGetActionCheckState::CreateLambda([this, ParamType]() { return NodeDetailFilters.GetParameterIsVisible(ParamType) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) ), NAME_None, EUserInterfaceActionType::ToggleButton )
```

<a id="sym-100602"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::BuildNodeDetailFiltersMenuContent::__anona46e49532002

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SignalFlowDashboardViewFactory.cpp, строка 775 · function

```
UE::Audio::Insights::FSignalFlowDashboardViewFactory::BuildNodeDetailFiltersMenuContent::__anona46e49532002()
```

Лямбда AST · строки 775–775

```
775 Захват лямбды — []
775 Возвращает true
```

<a id="sym-100603"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::BuildNodeDetailFiltersMenuContent::__anona46e49532102

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SignalFlowDashboardViewFactory.cpp, строка 776 · function

```
UE::Audio::Insights::FSignalFlowDashboardViewFactory::BuildNodeDetailFiltersMenuContent::__anona46e49532102()
```

Лямбда AST · строки 776–776

```
776 Захват лямбды — [this]
776 Возвращает NodeDetailFilters.GetShowAllNodeDetailFiltersCheckboxState()
```

<a id="sym-100604"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::BuildNodeDetailFiltersMenuContent::__anona46e49532202

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SignalFlowDashboardViewFactory.cpp, строка 796 · function

```
UE::Audio::Insights::FSignalFlowDashboardViewFactory::BuildNodeDetailFiltersMenuContent::__anona46e49532202()
```

Лямбда AST · строки 796–803

```
795 Захват лямбды — [this, ParamType]
797 Объявляет — const bool bParamIsVisible = NodeDetailFilters.GetParameterIsVisible(ParamType);
798 Вызывает NodeDetailFilters.SetParameterVisibility(ParamType, !bParamIsVisible)
800 Ветка препроцессора — #if WITH_EDITOR
801   Вызывает FSignalFlowSettings::OnRequestWriteSettings.Broadcast()
```

<a id="sym-100605"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::BuildNodeDetailFiltersMenuContent::__anona46e49532302

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SignalFlowDashboardViewFactory.cpp, строка 804 · function

```
UE::Audio::Insights::FSignalFlowDashboardViewFactory::BuildNodeDetailFiltersMenuContent::__anona46e49532302()
```

Лямбда AST · строки 804–804

```
804 Захват лямбды — []
804 Возвращает true
```

<a id="sym-100606"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::BuildNodeDetailFiltersMenuContent::__anona46e49532402

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SignalFlowDashboardViewFactory.cpp, строка 806 · function

```
UE::Audio::Insights::FSignalFlowDashboardViewFactory::BuildNodeDetailFiltersMenuContent::__anona46e49532402()
```

Лямбда AST · строки 806–808

```
805 Захват лямбды — [this, ParamType]
807 Возвращает NodeDetailFilters.GetParameterIsVisible(ParamType) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-100607"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::CreateAmpDisplayModeToggle

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SignalFlowDashboardViewFactory.cpp, строка 816 · function

```
void UE::Audio::Insights::FSignalFlowDashboardViewFactory::CreateAmpDisplayModeToggle(FMenuBuilder & OutMenuBuilder)
```

AST · строки 816–868

```
818 Вызывает OutMenuBuilder.AddMenuEntry( FUIAction(FExecuteAction::CreateLambda([this]() { bDisplayAmpPeakInDb = !bDisplayAmpPeakInDb; #if WITH_EDITOR FSignalFlowSettings::OnRequestWriteSettings.Broadcast(); #endif // WITH_EDITOR })), SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(STextBlock) .Margin(FMargin(0.0f, 4.0f, 5.0f, 0.0f)) .Text(LOCTEXT("AudioDashboard_SignalFlow_Settings_AmpPeakDisplayMode_Text", "Amp (Peak) Display Mode")) ] + SHorizontalBox::Slot() .Padding(4.0f, 0.0f, 0.0f, 0.0f) .AutoWidth() [ SNew(SSegmentedControl<bool>) .OnValueChanged_Lambda([this](bool bInValue) { bDisplayAmpPeakInDb = bInValue; #if WITH_EDITOR FSignalFlowSettings::OnRequestWriteSettings.Broadcast(); #endif // WITH_EDITOR }) .Value_Lambda([this] { return bDisplayAmpPeakInDb; }) // Decibels mode + SSegmentedControl<bool>::Slot(true) .Text(LOCTEXT("AudioDashboard_SignalFlow_Settings_AmpDisplayMode_dB_Text", "dB")) .ToolTip(LOCTEXT("AudioDashboard_SignalFlow_Settings_AmpDisplayMode_dB_ToolTipText", "Displays amplitude values in decibels.")) // Linear mode + SSegmentedControl<bool>::Slot(false) .Text(LOCTEXT("AudioDashboard_SignalFlow_Settings_AmpDisplayMode_Linear_Text", "Lin")) .ToolTip(LOCTEXT("AudioDashboard_SignalFlow_Settings_AmpDisplayMode_Linear_TooltipText", "Displays amplitude values in linear scale.")) ], NAME_None /*InExtensionHook*/, LOCTEXT("AudioDashboard_SignalFlow_Settings_AmpPeakDisplayMode_ToolTipText", "Switches the amplitude display mode between decibels or linear scale."), EUserInterfaceActionType::CollapsedButton )
```

<a id="sym-100608"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::CreateAmpDisplayModeToggle::__anona46e49532502

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SignalFlowDashboardViewFactory.cpp, строка 820 · function

```
UE::Audio::Insights::FSignalFlowDashboardViewFactory::CreateAmpDisplayModeToggle::__anona46e49532502()
```

Лямбда AST · строки 820–825

```
819 Захват лямбды — [this]
821 Записывает в bDisplayAmpPeakInDb значение !bDisplayAmpPeakInDb
822 Ветка препроцессора — #if WITH_EDITOR
823   Вызывает FSignalFlowSettings::OnRequestWriteSettings.Broadcast()
```

<a id="sym-100609"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::CreateAmpDisplayModeToggle::__anona46e49532602

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SignalFlowDashboardViewFactory.cpp, строка 843 · function

```
UE::Audio::Insights::FSignalFlowDashboardViewFactory::CreateAmpDisplayModeToggle::__anona46e49532602(bool bInValue)
```

Лямбда AST · строки 843–848

```
842 Захват лямбды — [this]
844 Записывает в bDisplayAmpPeakInDb значение bInValue
845 Ветка препроцессора — #if WITH_EDITOR
846   Вызывает FSignalFlowSettings::OnRequestWriteSettings.Broadcast()
```

<a id="sym-100610"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::CreateAmpDisplayModeToggle::__anona46e49532702

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SignalFlowDashboardViewFactory.cpp, строка 850 · function

```
UE::Audio::Insights::FSignalFlowDashboardViewFactory::CreateAmpDisplayModeToggle::__anona46e49532702
```

Лямбда AST · строки 850–852

```
849 Захват лямбды — [this]
851 Возвращает bDisplayAmpPeakInDb
```

<a id="sym-100611"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::CreateNodePaddingSpinBox

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SignalFlowDashboardViewFactory.cpp, строка 870 · function

```
void UE::Audio::Insights::FSignalFlowDashboardViewFactory::CreateNodePaddingSpinBox(FMenuBuilder & OutMenuBuilder,const FText & Label,const FText & Tooltip,float & OutValue)
```

AST · строки 870–919

```
872 Объявляет — using namespace SSignalFlowGraphStyle;
873 Объявляет — using namespace FSignalFlowDashboardViewFactoryPrivate;
875 Вызывает OutMenuBuilder.AddMenuEntry( FUIAction(FExecuteAction()), SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(SBox) .MinDesiredWidth(NodePaddingLabelWidth) [ SNew(STextBlock) .Margin(FMargin(0.0, 4.0, 5.0, 0.0)) .Text(Label) ] ] + SHorizontalBox::Slot() .Padding(4.0f, 0.0f, 0.0f, 0.0f) .AutoWidth() [ SNew(SBox) .MinDesiredWidth(NodePaddingSpinBoxWidth) [ SNew(SSpinBox<float>) .MinValue(0.0f) .MaxValue(1.0f) .MinSliderValue(0.0f) .MaxSliderValue(1.0f) .SliderExponent(2.0f) .MaxFractionalDigits(3) .Value_Lambda([&OutValue]() { return NodePaddingToNormalized(OutValue); }) .OnValueChanged_Lambda([this, &OutValue](const float NewValue) { OutValue = NormalizedToNodePadding(NewValue); #if WITH_EDITOR FSignalFlowSettings::OnRequestWriteSettings.Broadcast(); #endif // WITH_EDITOR }) ] ], NAME_None /*InExtensionHook*/, Tooltip, EUserInterfaceActionType::CollapsedButton )
```

<a id="sym-100612"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::CreateNodePaddingSpinBox::__anona46e49532802

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SignalFlowDashboardViewFactory.cpp, строка 905 · function

```
UE::Audio::Insights::FSignalFlowDashboardViewFactory::CreateNodePaddingSpinBox::__anona46e49532802()
```

Лямбда AST · строки 905–905

```
905 Захват лямбды — [&OutValue]
905 Возвращает NodePaddingToNormalized(OutValue)
```

<a id="sym-100613"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::CreateNodePaddingSpinBox::__anona46e49532902

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SignalFlowDashboardViewFactory.cpp, строка 907 · function

```
UE::Audio::Insights::FSignalFlowDashboardViewFactory::CreateNodePaddingSpinBox::__anona46e49532902(const float NewValue)
```

Лямбда AST · строки 907–912

```
906 Захват лямбды — [this, &OutValue]
908 Записывает в OutValue значение NormalizedToNodePadding(NewValue)
909 Ветка препроцессора — #if WITH_EDITOR
910   Вызывает FSignalFlowSettings::OnRequestWriteSettings.Broadcast()
```

<a id="sym-100614"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::CreateNodePaddingControls

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SignalFlowDashboardViewFactory.cpp, строка 921 · function

```
void UE::Audio::Insights::FSignalFlowDashboardViewFactory::CreateNodePaddingControls(FMenuBuilder & OutMenuBuilder)
```

AST · строки 921–940

```
923 Объявляет — const bool bIsHorizontal = GraphWidgetContents.IsValid() && GraphWidgetContents->GetGraphOrientation() == EOrientation::Orient_Horizontal;
926 Объявляет — float& HorizontalValue = bIsHorizontal ? LargeNodePadding : SmallNodePadding;
927 Объявляет — float& VerticalValue = bIsHorizontal ? SmallNodePadding : LargeNodePadding;
929 Вызывает CreateNodePaddingSpinBox( OutMenuBuilder, LOCTEXT("AudioDashboard_SignalFlow_Settings_HorizontalNodePadding_Text", "Horizontal Padding"), LOCTEXT("AudioDashboard_SignalFlow_Settings_HorizontalNodePadding_Tooltip", "Padding between nodes along the horizontal axis."), HorizontalValue)
935 Вызывает CreateNodePaddingSpinBox( OutMenuBuilder, LOCTEXT("AudioDashboard_SignalFlow_Settings_VerticalNodePadding_Text", "Vertical Padding"), LOCTEXT("AudioDashboard_SignalFlow_Settings_VerticalNodePadding_Tooltip", "Padding between nodes along the vertical axis."), VerticalValue)
```

<a id="sym-100615"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::ScrollGraphViewToSelectedNode

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SignalFlowDashboardViewFactory.cpp, строка 942 · function

```
FReply UE::Audio::Insights::FSignalFlowDashboardViewFactory::ScrollGraphViewToSelectedNode(const bool bResetZoom)
```

AST · строки 942–975

```
944 Если (GraphWidgetContents.IsValid())
946   Объявляет — const TSharedPtr<FSignalFlowDashboardEntry> FocusedEntry = SelectedItem.IsValid() ? SelectedItem : GetFilteredAudioDeviceEntry();
947   Если (FocusedEntry.IsValid())
949     Объявляет — const TSharedPtr<SSignalFlowGraphNode> FocusedNodeWidget = GraphWidgetContents->FindNodeWidget(FocusedEntry->GetSignalFlowEntryKey());
950     Если (FocusedNodeWidget.IsValid())
952       Если (bResetZoom)
954         Вызывает GraphWidgetContents->ResetZoom()
956       Иначе
958         Если (GraphHorizontalScrollBox.IsValid())
960           Вызывает GraphHorizontalScrollBox->ScrollDescendantIntoView(FocusedNodeWidget, true, EDescendantScrollDestination::Center)
963         Если (GraphVerticalScrollBox.IsValid())
965           Вызывает GraphVerticalScrollBox->ScrollDescendantIntoView(FocusedNodeWidget, true, EDescendantScrollDestination::Center)
969       Возвращает FReply::Handled()
974 Возвращает FReply::Unhandled()
```

<a id="sym-100616"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::ToggleGraphOrientation

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SignalFlowDashboardViewFactory.cpp, строка 977 · function

```
void UE::Audio::Insights::FSignalFlowDashboardViewFactory::ToggleGraphOrientation()
```

AST · строки 977–989

```
979 Если (GraphWidgetContents.IsValid())
981   Вызывает GraphWidgetContents->ToggleOrientation()
984 Ветка препроцессора — #if WITH_EDITOR
985   Вызывает FSignalFlowSettings::OnRequestWriteSettings.Broadcast()
988 Вызывает OnRequestGraphRefresh()
```

<a id="sym-100617"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::ToggleShowNodeDetails

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SignalFlowDashboardViewFactory.cpp, строка 991 · function

```
void UE::Audio::Insights::FSignalFlowDashboardViewFactory::ToggleShowNodeDetails()
```

AST · строки 991–999

```
993 Записывает в bShowNodeDetails значение !bShowNodeDetails
994 Вызывает OnRequestGraphRefresh()
996 Ветка препроцессора — #if WITH_EDITOR
997   Вызывает FSignalFlowSettings::OnRequestWriteSettings.Broadcast()
```

<a id="sym-100618"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::TogglePauseGraphEnabled

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SignalFlowDashboardViewFactory.cpp, строка 1001 · function

```
void UE::Audio::Insights::FSignalFlowDashboardViewFactory::TogglePauseGraphEnabled()
```

AST · строки 1001–1008

```
1003 Записывает в bPauseGraphOnSelect значение !bPauseGraphOnSelect
1005 Ветка препроцессора — #if WITH_EDITOR
1006   Вызывает FSignalFlowSettings::OnRequestWriteSettings.Broadcast()
```

<a id="sym-100619"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::ToggleEnableAllNodeDetailFilters

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SignalFlowDashboardViewFactory.cpp, строка 1010 · function

```
void UE::Audio::Insights::FSignalFlowDashboardViewFactory::ToggleEnableAllNodeDetailFilters()
```

AST · строки 1010–1017

```
1012 Вызывает NodeDetailFilters.ToggleEnableAllNodeDetailFilters()
1014 Ветка препроцессора — #if WITH_EDITOR
1015   Вызывает FSignalFlowSettings::OnRequestWriteSettings.Broadcast()
```

<a id="sym-100620"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::ToggleAnimateWires

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SignalFlowDashboardViewFactory.cpp, строка 1019 · function

```
void UE::Audio::Insights::FSignalFlowDashboardViewFactory::ToggleAnimateWires()
```

AST · строки 1019–1026

```
1021 Записывает в bAnimateWires значение !bAnimateWires
1023 Ветка препроцессора — #if WITH_EDITOR
1024   Вызывает FSignalFlowSettings::OnRequestWriteSettings.Broadcast()
```

<a id="sym-100621"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::CanPauseTimestamp

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SignalFlowDashboardViewFactory.cpp, строка 1028 · function

```
bool UE::Audio::Insights::FSignalFlowDashboardViewFactory::CanPauseTimestamp() const
```

AST · строки 1028–1046

```
1030 Если (!bPauseGraphOnSelect)
1032   Возвращает false
1035 Объявляет — FAudioInsightsModule& AudioInsightsModule = FAudioInsightsModule::GetChecked();
1037 Ветка препроцессора — #if !WITH_EDITOR
1038   Если (!IAudioInsightsModule::IsLiveSession())
1041     Возвращает false
1045 Возвращает AudioInsightsModule.GetTimingViewExtender().GetMessageCacheAndProcessingStatus() == ECacheAndProcess::Latest
```

<a id="sym-100622"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::IsTimestampPaused

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SignalFlowDashboardViewFactory.cpp, строка 1048 · function

```
bool UE::Audio::Insights::FSignalFlowDashboardViewFactory::IsTimestampPaused() const
```

AST · строки 1048–1052

```
1050 Объявляет — FAudioInsightsTimingViewExtender& TimingViewExtender = FAudioInsightsModule::GetChecked().GetTimingViewExtender();
1051 Возвращает TimingViewExtender.GetMessageCacheAndProcessingStatus() != ECacheAndProcess::Latest
```

<a id="sym-100623"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::ResetPauseTimestamp

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SignalFlowDashboardViewFactory.cpp, строка 1054 · function

```
void UE::Audio::Insights::FSignalFlowDashboardViewFactory::ResetPauseTimestamp()
```

AST · строки 1054–1063

```
1056 Объявляет — FAudioInsightsTimingViewExtender& TimingViewExtender = FAudioInsightsModule::GetChecked().GetTimingViewExtender();
1057 Если (TimingViewExtender.GetMessageCacheAndProcessingStatus() == ECacheAndProcess::Latest)
1059   Завершает вызов без значения
1062 Вызывает TimingViewExtender.ResumeTimeMarker()
```

<a id="sym-100624"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::SetJustification

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SignalFlowDashboardViewFactory.cpp, строка 1065 · function

```
void UE::Audio::Insights::FSignalFlowDashboardViewFactory::SetJustification(const ESignalFlowJustification Justification)
```

AST · строки 1065–1075

```
1067 Записывает в GraphJustification значение Justification
1069 Ветка препроцессора — #if WITH_EDITOR
1070   Вызывает FSignalFlowSettings::OnRequestWriteSettings.Broadcast()
1073 Вызывает OnRequestGraphRefresh()
1074 Вызывает RefreshFilteredEntriesListView()
```

<a id="sym-100625"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::GetFilteredAudioDeviceEntry

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SignalFlowDashboardViewFactory.cpp, строка 1077 · function

```
TSharedPtr<FSignalFlowDashboardEntry> UE::Audio::Insights::FSignalFlowDashboardViewFactory::GetFilteredAudioDeviceEntry() const
```

AST · строки 1077–1100

```
1079 Объявляет — const TSharedPtr<const FSignalFlowTraceProvider> Provider = FindProvider<const FSignalFlowTraceProvider>();
1080 Если (!Provider.IsValid())
1082   Возвращает nullptr
1085 Объявляет — const FSignalFlowTraceProvider::FDeviceData* DeviceData = Provider->FindFilteredDeviceData();
1086 Если (DeviceData == nullptr || DeviceData->IsEmpty())
1088   Возвращает nullptr
1091 Объявляет — const ::Audio::FDeviceId DeviceID = Provider->GetFilteredAudioDeviceID();
1092 Объявляет — const TSharedPtr<FSignalFlowDashboardEntry>* DeviceEntry = DeviceData->Find({ DeviceID, ESignalFlowEntryType::AudioDevice, DeviceID });
1094 Если (DeviceEntry == nullptr || !DeviceEntry->IsValid())
1096   Возвращает nullptr
1099 Возвращает *DeviceEntry
```

<a id="sym-100626"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::CreateSelectionPanel

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SignalFlowDashboardViewFactory.cpp, строка 1102 · function

```
TSharedRef<SWidget> UE::Audio::Insights::FSignalFlowDashboardViewFactory::CreateSelectionPanel()
```

AST · строки 1102–1167

```
1104 Объявляет — using namespace FSignalFlowDashboardViewFactoryPrivate;
1106 Объявляет — TSharedRef<SWidget> OwnerObjectsWidget = CreateSelectableList(LOCTEXT("AudioDashboard_SignalFlow_ActiveOwnerObjectsTitle", "Owner Objects"), ActiveOwnerObjects, ESignalFlowEntryType::OwnerObject, ActiveOwnerObjectsListView);
1107 Объявляет — TSharedRef<SWidget> SourcesWidget = CreateSelectableList(LOCTEXT("AudioDashboard_SignalFlow_ActiveSourcesTitle", "Active Sources"), ActiveSources, ESignalFlowEntryType::SoundSource, ActiveSourcesListView);
1108 Объявляет — TSharedRef<SWidget> BusesWidget = CreateSelectableList(LOCTEXT("AudioDashboard_SignalFlow_ActiveBusesTitle", "Active Buses"), ActiveBuses, ESignalFlowEntryType::AudioBus, ActiveBusesListView);
1109 Объявляет — TSharedRef<SWidget> SubmixesWidget = CreateSelectableList(LOCTEXT("AudioDashboard_SignalFlow_ActiveSubmixesTitle", "Active Submixes"), ActiveSubmixes, ESignalFlowEntryType::Submix, ActiveSubmixesListView);
1111 Операция — SAssignNew(CategorySplitter, SSplitter) .Orientation(Orient_Vertical) .ResizeMode(ESplitterResizeMode::Fill) .PhysicalSplitterHandleSize(4.0f) .HitDetectionSplitterHandleSize(6.0f) .OnSplitterFinishedResizing(this, &FSignalFlowDashboardViewFactory::OnCategorySplitterFinishedResizing) // Owner Objects + SSplitter::Slot() .Value(ActiveEntryMenuExpansionSettings.OwnerObjectsSlotSize) .MinSize(CollapsedActiveEntryMenuHeight) [ OwnerObjectsWidget ] // Active Sources + SSplitter::Slot() .Value(ActiveEntryMenuExpansionSettings.SourcesSlotSize) .MinSize(CollapsedActiveEntryMenuHeight) [ SourcesWidget ] // Active Buses + SSplitter::Slot() .Value(ActiveEntryMenuExpansionSettings.BusesSlotSize) .MinSize(CollapsedActiveEntryMenuHeight) [ BusesWidget ] // Active Submixes + SSplitter::Slot() .Value(ActiveEntryMenuExpansionSettings.SubmixesSlotSize) .MinSize(CollapsedActiveEntryMenuHeight) [ SubmixesWidget ]
1146 Вызывает ApplyAllCategorySlotSizes()
1148 Возвращает SNew(SVerticalBox) // Search box + SVerticalBox::Slot() .AutoHeight() .MaxHeight(FSlateStyle::Get().GetSearchBoxMaxHeight()) .Padding(0.0f, 4.0f, 0.0f, 6.0f) [ SNew(SSearchBox) .SelectAllTextWhenFocused(true) .HintText(LOCTEXT("AudioDashboard_SignalFlow_SearchBoxHintText", "Search")) .MinDesiredWidth(200.0f) .OnTextChanged(this, &FSignalFlowDashboardViewFactory::SetSearchBoxFilterText) ] // Category lists + SVerticalBox::Slot() .FillHeight(1.0f) [ CategorySplitter.ToSharedRef() ]
```

<a id="sym-100627"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::CreateGraphSection

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SignalFlowDashboardViewFactory.cpp, строка 1169 · function

```
TSharedRef<SWidget> UE::Audio::Insights::FSignalFlowDashboardViewFactory::CreateGraphSection()
```

AST · строки 1169–1359

```
1171 Объявляет — using namespace FSignalFlowDashboardViewFactoryPrivate;
1173 Объявляет — TSharedRef<SOverlay> GraphWidget = SNew(SOverlay) + SOverlay::Slot() [ SAssignNew(GraphVerticalScrollBox, SSignalFlowScrollBox) .Orientation(EOrientation::Orient_Vertical) .ScrollBarVisibility(EVisibility::Collapsed) + SScrollBox::Slot() .FillSize(1.0f) .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ SAssignNew(GraphHorizontalScrollBox, SSignalFlowScrollBox) .Orientation(EOrientation::Orient_Horizontal) .ScrollBarVisibility(EVisibility::Collapsed) + SScrollBox::Slot() .FillSize(1.0f) .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ SNew(SOverlay) // Graph background + SOverlay::Slot() [ SNew(SColorBlock) .Color(FStyleColors::Background.GetSpecifiedColor()) ] // Graph + SOverlay::Slot() .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SAssignNew(GraphWidgetContents, SSignalFlowGraph) .ListSource(&FilteredGraphNodes) .NodeDetailFilterSettings(&NodeDetailFilters) .LargeNodePadding_Lambda([this]() { return LargeNodePadding; }) .SmallNodePadding_Lambda([this]() { return SmallNodePadding; }) .SelectedItem_Lambda([this]() { return SelectedItem; }) .HighlightedItem_Lambda([this]() { return HighlightedItem; }) .ActiveAudioDeviceEntry_Lambda([this]() { return GetFilteredAudioDeviceEntry(); }) .FocusedItem_Lambda([this]() -> TSharedPtr<FSignalFlowDashboardEntry> { if (XPosFocusNodeEntryKey.IsSet()) { const TSharedPtr<const FSignalFlowTraceProvider> Provider = FindProvider<const FSignalFlowTraceProvider>(); const FSignalFlowTraceProvider::FDeviceData* const DeviceData = Provider.IsValid() ? Provider->FindFilteredDeviceData() : nullptr; if (DeviceData) { const TSharedPtr<FSignalFlowDashboardEntry>* const Entry = DeviceData->Find(XPosFocusNodeEntryKey.GetValue()); if (Entry && Entry->IsValid()) { return *Entry; } } } return GetFilteredAudioDeviceEntry(); }) .OnNodeSelected_Lambda([this](TSharedPtr<FSignalFlowDashboardEntry> SelectedNodeEntry) { if (FSlateApplication::Get().GetModifierKeys().IsShiftDown()) { if (SelectedNodeEntry.IsValid()) { SetHighlightedItem(SelectedNodeEntry); } return; } if (SelectedNodeEntry.IsValid()) { const TSharedPtr<SListView<TSharedPtr<FSignalFlowDashboardEntry>>> SelectedItemListView = GetSelectableList(SelectedNodeEntry->EntryType); if (SelectedItemListView.IsValid()) { ActiveOwnerObjectsListView->SetSelection(SelectedNodeEntry); } else { if (ActiveOwnerObjectsListView.IsValid()) { ActiveOwnerObjectsListView->ClearSelection(); } if (ActiveSourcesListView.IsValid()) { ActiveSourcesListView->ClearSelection(); } if (ActiveBusesListView.IsValid()) { ActiveBusesListView->ClearSelection(); } if (ActiveSubmixesListView.IsValid()) { ActiveSubmixesListView->ClearSelection(); } } } OnSelectionChanged(SelectedNodeEntry, ESelectInfo::OnMouseClick); }) .GraphJustification_Lambda([this]() { return GraphJustification; }) .ShowNodeDetails_Lambda([this]() { return bShowNodeDetails; }) .IsEntryFilteredOutByText_Lambda([this](const FSignalFlowDashboardEntry& Entry) { return IsEntryFilteredOutByText(Entry); }) .DisplayAmpPeakInDb_Lambda([this]() { return bDisplayAmpPeakInDb; }) .AnimateWires_Lambda([this]() { return bAnimateWires; }) .HighlightPathActive_Lambda([this]() { return !HighlightedPathKeys.IsEmpty(); }) .IsInHighlightedPath_Lambda([this](const FSignalFlowEntryKey& Key) -> bool { return HighlightedPathKeys.Contains(Key); }) ] ] ] ] + SOverlay::Slot() .HAlign(HAlign_Right) .VAlign(VAlign_Bottom) .Padding(24.0f) [ SNew(SBorder) .BorderImage(&GetRoundedBoxBrush()) .BorderBackgroundColor(FStyleColors::AccentPurple.GetSpecifiedColor().CopyWithNewOpacity(0.5f)) .Visibility_Lambda([this]() { #if WITH_EDITOR return IsTimestampPaused() ? EVisibility::Visible : EVisibility::Collapsed; #else if (IsTimestampPaused()) { return IsReadingTraceFile() ? EVisibility::Collapsed : EVisibility::Visible; } return EVisibility::Collapsed; #endif // WITH_EDITOR }) .Padding(8.0f, 4.0f) .Content() [ SNew(STextBlock) .Text(LOCTEXT("AudioDashboard_SignalFlow_GraphPausedWarning", "Processing is paused! Press Esc to resume.")) .Font(FCoreStyle::Get().GetFontStyle("BoldFont")) .ColorAndOpacity(FStyleColors::White.GetSpecifiedColor()) ] ];
1352 Если (GraphWidgetContents.IsValid())
1354   Вызывает GraphWidgetContents->SetHorizontalScrollBox(GraphHorizontalScrollBox)
1355   Вызывает GraphWidgetContents->SetVerticalScrollBox(GraphVerticalScrollBox)
1358 Возвращает GraphWidget
```

<a id="sym-100628"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::CreateGraphSection::__anona46e49532a02

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SignalFlowDashboardViewFactory.cpp, строка 1212 · function

```
UE::Audio::Insights::FSignalFlowDashboardViewFactory::CreateGraphSection::__anona46e49532a02()
```

Лямбда AST · строки 1212–1212

```
1212 Захват лямбды — [this]
1212 Возвращает LargeNodePadding
```

<a id="sym-100629"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::CreateGraphSection::__anona46e49532b02

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SignalFlowDashboardViewFactory.cpp, строка 1213 · function

```
UE::Audio::Insights::FSignalFlowDashboardViewFactory::CreateGraphSection::__anona46e49532b02()
```

Лямбда AST · строки 1213–1213

```
1213 Захват лямбды — [this]
1213 Возвращает SmallNodePadding
```

<a id="sym-100630"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::CreateGraphSection::__anona46e49532c02

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SignalFlowDashboardViewFactory.cpp, строка 1215 · function

```
UE::Audio::Insights::FSignalFlowDashboardViewFactory::CreateGraphSection::__anona46e49532c02()
```

Лямбда AST · строки 1215–1217

```
1214 Захват лямбды — [this]
1216 Возвращает SelectedItem
```

<a id="sym-100631"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::CreateGraphSection::__anona46e49532d02

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SignalFlowDashboardViewFactory.cpp, строка 1219 · function

```
UE::Audio::Insights::FSignalFlowDashboardViewFactory::CreateGraphSection::__anona46e49532d02()
```

Лямбда AST · строки 1219–1221

```
1218 Захват лямбды — [this]
1220 Возвращает HighlightedItem
```

<a id="sym-100632"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::CreateGraphSection::__anona46e49532e02

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SignalFlowDashboardViewFactory.cpp, строка 1223 · function

```
UE::Audio::Insights::FSignalFlowDashboardViewFactory::CreateGraphSection::__anona46e49532e02()
```

Лямбда AST · строки 1223–1225

```
1222 Захват лямбды — [this]
1224 Возвращает GetFilteredAudioDeviceEntry()
```

<a id="sym-100633"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::CreateGraphSection::__anona46e49532f02

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SignalFlowDashboardViewFactory.cpp, строка 1227 · function

```
TSharedPtr<FSignalFlowDashboardEntry> UE::Audio::Insights::FSignalFlowDashboardViewFactory::CreateGraphSection::__anona46e49532f02()
```

Лямбда AST · строки 1227–1243

```
1226 Захват лямбды — [this]
1228 Если (XPosFocusNodeEntryKey.IsSet())
1230   Объявляет — const TSharedPtr<const FSignalFlowTraceProvider> Provider = FindProvider<const FSignalFlowTraceProvider>();
1231   Объявляет — const FSignalFlowTraceProvider::FDeviceData* const DeviceData = Provider.IsValid() ? Provider->FindFilteredDeviceData() : nullptr;
1232   Если (DeviceData)
1234     Объявляет — const TSharedPtr<FSignalFlowDashboardEntry>* const Entry = DeviceData->Find(XPosFocusNodeEntryKey.GetValue());
1235     Если (Entry && Entry->IsValid())
1237       Возвращает *Entry
1242 Возвращает GetFilteredAudioDeviceEntry()
```

<a id="sym-100634"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::CreateGraphSection::__anona46e49533002

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SignalFlowDashboardViewFactory.cpp, строка 1245 · function

```
UE::Audio::Insights::FSignalFlowDashboardViewFactory::CreateGraphSection::__anona46e49533002(TSharedPtr<FSignalFlowDashboardEntry> SelectedNodeEntry)
```

Лямбда AST · строки 1245–1287

```
1244 Захват лямбды — [this]
1246 Если (FSlateApplication::Get().GetModifierKeys().IsShiftDown())
1248   Если (SelectedNodeEntry.IsValid())
1250     Вызывает SetHighlightedItem(SelectedNodeEntry)
1252   Завершает вызов без значения
1255 Если (SelectedNodeEntry.IsValid())
1257   Объявляет — const TSharedPtr<SListView<TSharedPtr<FSignalFlowDashboardEntry>>> SelectedItemListView = GetSelectableList(SelectedNodeEntry->EntryType);
1258   Если (SelectedItemListView.IsValid())
1260     Вызывает ActiveOwnerObjectsListView->SetSelection(SelectedNodeEntry)
1262   Иначе
1264     Если (ActiveOwnerObjectsListView.IsValid())
1266       Вызывает ActiveOwnerObjectsListView->ClearSelection()
1269     Если (ActiveSourcesListView.IsValid())
1271       Вызывает ActiveSourcesListView->ClearSelection()
1274     Если (ActiveBusesListView.IsValid())
1276       Вызывает ActiveBusesListView->ClearSelection()
1279     Если (ActiveSubmixesListView.IsValid())
1281       Вызывает ActiveSubmixesListView->ClearSelection()
1286 Вызывает OnSelectionChanged(SelectedNodeEntry, ESelectInfo::OnMouseClick)
```

<a id="sym-100635"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::CreateGraphSection::__anona46e49533102

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SignalFlowDashboardViewFactory.cpp, строка 1289 · function

```
UE::Audio::Insights::FSignalFlowDashboardViewFactory::CreateGraphSection::__anona46e49533102()
```

Лямбда AST · строки 1289–1291

```
1288 Захват лямбды — [this]
1290 Возвращает GraphJustification
```

<a id="sym-100636"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::CreateGraphSection::__anona46e49533202

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SignalFlowDashboardViewFactory.cpp, строка 1293 · function

```
UE::Audio::Insights::FSignalFlowDashboardViewFactory::CreateGraphSection::__anona46e49533202()
```

Лямбда AST · строки 1293–1295

```
1292 Захват лямбды — [this]
1294 Возвращает bShowNodeDetails
```

<a id="sym-100637"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::CreateGraphSection::__anona46e49533302

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SignalFlowDashboardViewFactory.cpp, строка 1297 · function

```
UE::Audio::Insights::FSignalFlowDashboardViewFactory::CreateGraphSection::__anona46e49533302(const FSignalFlowDashboardEntry& Entry)
```

Лямбда AST · строки 1297–1299

```
1296 Захват лямбды — [this]
1298 Возвращает IsEntryFilteredOutByText(Entry)
```

<a id="sym-100638"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::CreateGraphSection::__anona46e49533402

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SignalFlowDashboardViewFactory.cpp, строка 1301 · function

```
UE::Audio::Insights::FSignalFlowDashboardViewFactory::CreateGraphSection::__anona46e49533402()
```

Лямбда AST · строки 1301–1303

```
1300 Захват лямбды — [this]
1302 Возвращает bDisplayAmpPeakInDb
```

<a id="sym-100639"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::CreateGraphSection::__anona46e49533502

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SignalFlowDashboardViewFactory.cpp, строка 1305 · function

```
UE::Audio::Insights::FSignalFlowDashboardViewFactory::CreateGraphSection::__anona46e49533502()
```

Лямбда AST · строки 1305–1307

```
1304 Захват лямбды — [this]
1306 Возвращает bAnimateWires
```

<a id="sym-100640"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::CreateGraphSection::__anona46e49533602

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SignalFlowDashboardViewFactory.cpp, строка 1309 · function

```
UE::Audio::Insights::FSignalFlowDashboardViewFactory::CreateGraphSection::__anona46e49533602()
```

Лямбда AST · строки 1309–1311

```
1308 Захват лямбды — [this]
1310 Возвращает !HighlightedPathKeys.IsEmpty()
```

<a id="sym-100641"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::CreateGraphSection::__anona46e49533702

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SignalFlowDashboardViewFactory.cpp, строка 1313 · function

```
bool UE::Audio::Insights::FSignalFlowDashboardViewFactory::CreateGraphSection::__anona46e49533702(const FSignalFlowEntryKey& Key)
```

Лямбда AST · строки 1313–1315

```
1312 Захват лямбды — [this]
1314 Возвращает HighlightedPathKeys.Contains(Key)
```

<a id="sym-100642"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::CreateGraphSection::__anona46e49533802

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SignalFlowDashboardViewFactory.cpp, строка 1330 · function

```
UE::Audio::Insights::FSignalFlowDashboardViewFactory::CreateGraphSection::__anona46e49533802()
```

Лямбда AST · строки 1330–1341

```
1329 Захват лямбды — [this]
1331 Ветка препроцессора — #if WITH_EDITOR
1332   Возвращает IsTimestampPaused() ? EVisibility::Visible : EVisibility::Collapsed
1333   Ветка препроцессора — #else
1334     Если (IsTimestampPaused())
1336       Возвращает IsReadingTraceFile() ? EVisibility::Collapsed : EVisibility::Visible
1339     Возвращает EVisibility::Collapsed
```

<a id="sym-100643"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::OnMainSplitterFinishedResizing

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SignalFlowDashboardViewFactory.cpp, строка 1361 · function

```
void UE::Audio::Insights::FSignalFlowDashboardViewFactory::OnMainSplitterFinishedResizing()
```

AST · строки 1361–1384

```
1363 Объявляет — using namespace FSignalFlowDashboardViewFactoryPrivate;
1365 Если (!MainSplitter.IsValid())
1367   Завершает вызов без значения
1370 Объявляет — const float RawRatio = MainSplitter->SlotAt(MainSplitterGraphSectionSlotIndex).GetSizeValue();
1371 Объявляет — const float Clamped = FMath::Clamp(RawRatio, MinGraphWidthRatio, MaxGraphWidthRatio);
1373 Если (!FMath::IsNearlyEqual(RawRatio, Clamped))
1375   Вызывает MainSplitter->SlotAt(MainSplitterSelectionPanelSlotIndex).SetSizeValue(1.0f - Clamped)
1376   Вызывает MainSplitter->SlotAt(MainSplitterGraphSectionSlotIndex).SetSizeValue(Clamped)
1379 Записывает в GraphWidthRatio значение Clamped
1381 Ветка препроцессора — #if WITH_EDITOR
1382   Вызывает FSignalFlowSettings::OnRequestWriteSettings.Broadcast()
```

<a id="sym-100644"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::CreateSelectableList

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SignalFlowDashboardViewFactory.cpp, строка 1386 · function

```
TSharedRef<SWidget> UE::Audio::Insights::FSignalFlowDashboardViewFactory::CreateSelectableList(const FText & HeadingText,const TArray<TSharedPtr<FSignalFlowDashboardEntry>> & ListSource,const ESignalFlowEntryType EntryType,TSharedPtr<SListView<TSharedPtr<FSignalFlowDashboardEntry>>> & OutListView)
```

AST с фрагментами · строки 1386–1461

```
1388 Объявляет — TSharedRef<SHeaderRow> HeaderRowWidget = SNew(SHeaderRow) .CanSelectGeneratedColumn(false);
1391 Объявляет — static const FLazyName HeadingColumnID("Heading");
1392 Объявляет — const SHeaderRow::FColumn::FArguments NameColumnArgs = SHeaderRow::Column(HeadingColumnID) .DefaultLabel(HeadingText) .HAlignCell(HAlign_Left) .FillWidth(1.0f) .HeaderContentPadding(FMargin(4.0f, 4.0f)) .HeaderContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .MinSize(12.0f) .MaxSize(12.0f) .Padding(0.0f, 0.0f, 4.0f, 0.0f) [ SNew(SCheckBox) .Style(&FSlateStyle::Get().GetWidgetStyle<FCheckBoxStyle>("AudioInsights.RightExpandArrowToggle")) .IsChecked_Lambda([this, EntryType]() { return GetSelectableListIsExpanded(EntryType) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) .OnCheckStateChanged_Lambda([this, EntryType](const ECheckBoxState CheckboxState) { const bool bMenuIsExpanded = CheckboxState == ECheckBoxState::Checked; SetSelectableListIsExpanded(EntryType, bMenuIsExpanded); }) ] + SHorizontalBox::Slot() .FillWidth(1.0f) [ SNew(STextBlock) .Text(HeadingText) .Font(FCoreStyle::Get().GetFontStyle("BoldFont")) ] ];
1429 Вызывает HeaderRowWidget->AddColumn(NameColumnArgs)
1431 Записывает в OutListView значение SNew(SListView<TSharedPtr<FSignalFlowDashboardEntry>>) .ListItemsSource(&ListSource) .SelectionMode(ESelectionMode::SingleToggle) .Visibility_Lambda([this, EntryType]() { return GetSelectableListIsExpanded(EntryType) ? EVisibility::Visible : EVisibility::Collapsed; }) .OnSelectionChanged(this, &FSignalFlowDashboardViewFactory::OnListSelectionChanged)
1439 Ветка препроцессора — #if WITH_EDITOR
1440   Фрагмент с неоднозначным синтаксисом — .OnContextMenuOpening(this, &FSignalFlowDashboardViewFactory::OnConstructContextMenu)
1442 Фрагмент с неоднозначным синтаксисом — .
1442 Вызывает OnGenerateRow_Lambda([this, EntryType](TSharedPtr<FSignalFlowDashboardEntry> Item, const TSharedRef<STableViewBase>& OwnerTable) { return SNew(SRowWidget, OwnerTable, Item) .Style(GetRowStyle()); })
1448 Возвращает SNew(SVerticalBox) // Header + SVerticalBox::Slot() .AutoHeight() [ HeaderRowWidget ] // List rows + SVerticalBox::Slot() .FillHeight(1.0f) [ OutListView.ToSharedRef() ]
```

<a id="sym-100645"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::CreateSelectableList::__anona46e49533902

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SignalFlowDashboardViewFactory.cpp, строка 1410 · function

```
UE::Audio::Insights::FSignalFlowDashboardViewFactory::CreateSelectableList::__anona46e49533902()
```

Лямбда AST · строки 1410–1412

```
1409 Захват лямбды — [this, EntryType]
1411 Возвращает GetSelectableListIsExpanded(EntryType) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-100646"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::CreateSelectableList::__anona46e49533a02

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SignalFlowDashboardViewFactory.cpp, строка 1414 · function

```
UE::Audio::Insights::FSignalFlowDashboardViewFactory::CreateSelectableList::__anona46e49533a02(const ECheckBoxState CheckboxState)
```

Лямбда AST · строки 1414–1417

```
1413 Захват лямбды — [this, EntryType]
1415 Объявляет — const bool bMenuIsExpanded = CheckboxState == ECheckBoxState::Checked;
1416 Вызывает SetSelectableListIsExpanded(EntryType, bMenuIsExpanded)
```

<a id="sym-100647"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::CreateSelectableList::__anona46e49533b02

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SignalFlowDashboardViewFactory.cpp, строка 1435 · function

```
UE::Audio::Insights::FSignalFlowDashboardViewFactory::CreateSelectableList::__anona46e49533b02()
```

Лямбда AST · строки 1435–1437

```
1434 Захват лямбды — [this, EntryType]
1436 Возвращает GetSelectableListIsExpanded(EntryType) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-100648"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::CreateSelectableList::__anona46e49533c02

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SignalFlowDashboardViewFactory.cpp, строка 1443 · function

```
UE::Audio::Insights::FSignalFlowDashboardViewFactory::CreateSelectableList::__anona46e49533c02(TSharedPtr<FSignalFlowDashboardEntry> Item, const TSharedRef<STableViewBase>& OwnerTable)
```

Лямбда AST · строки 1443–1446

```
1442 Захват лямбды — [this, EntryType]
1444 Возвращает SNew(SRowWidget, OwnerTable, Item) .Style(GetRowStyle())
```

<a id="sym-100649"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::GetSelectableList

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SignalFlowDashboardViewFactory.cpp, строка 1463 · function

```
TSharedPtr<SListView<TSharedPtr<FSignalFlowDashboardEntry>>> UE::Audio::Insights::FSignalFlowDashboardViewFactory::GetSelectableList(const ESignalFlowEntryType EntryType)
```

AST · строки 1463–1484

```
1465 Выбор ветви — switch (EntryType)
1467   Ветка ESignalFlowEntryType::OwnerObject
1468     Возвращает ActiveOwnerObjectsListView
1470   Ветка ESignalFlowEntryType::SoundSource
1471     Возвращает ActiveSourcesListView
1473   Ветка ESignalFlowEntryType::AudioBus
1474     Возвращает ActiveBusesListView
1476   Ветка ESignalFlowEntryType::Submix
1477     Возвращает ActiveSubmixesListView
1479   Ветка default
1480     Выходит из ближайшего цикла или switch — break;
1483 Возвращает nullptr
```

<a id="sym-100650"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::GetSelectableListIsExpanded

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SignalFlowDashboardViewFactory.cpp, строка 1486 · function

```
bool UE::Audio::Insights::FSignalFlowDashboardViewFactory::GetSelectableListIsExpanded(const ESignalFlowEntryType EntryType) const
```

AST · строки 1486–1508

```
1488 Выбор ветви — switch (EntryType)
1490   Ветка ESignalFlowEntryType::OwnerObject
1491     Возвращает ActiveEntryMenuExpansionSettings.bShowActiveOwnerObjects
1493   Ветка ESignalFlowEntryType::SoundSource
1494     Возвращает ActiveEntryMenuExpansionSettings.bShowActiveSources
1496   Ветка ESignalFlowEntryType::AudioBus
1497     Возвращает ActiveEntryMenuExpansionSettings.bShowActiveBuses
1499   Ветка ESignalFlowEntryType::Submix
1500     Возвращает ActiveEntryMenuExpansionSettings.bShowActiveSubmixes
1502   Ветка default
1503     Вызывает ensureMsgf(false, TEXT("Unsupported ESignalFlowEntryType in FSignalFlowDashboardViewFactory::GetSelectableListIsExpanded"))
1504     Выходит из ближайшего цикла или switch — break;
1507 Возвращает false
```

<a id="sym-100651"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::SetSelectableListIsExpanded

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SignalFlowDashboardViewFactory.cpp, строка 1510 · function

```
void UE::Audio::Insights::FSignalFlowDashboardViewFactory::SetSelectableListIsExpanded(const ESignalFlowEntryType EntryType,const bool bIsExpanded)
```

AST · строки 1510–1542

```
1512 Выбор ветви — switch (EntryType)
1514   Ветка ESignalFlowEntryType::OwnerObject
1515     Записывает в ActiveEntryMenuExpansionSettings.bShowActiveOwnerObjects значение bIsExpanded
1516     Вызывает SetSelectableListSlotSize(ESignalFlowEntryType::OwnerObject, bIsExpanded, ActiveEntryMenuExpansionSettings.OwnerObjectsSlotSize)
1517     Выходит из ближайшего цикла или switch — break;
1519   Ветка ESignalFlowEntryType::SoundSource
1520     Записывает в ActiveEntryMenuExpansionSettings.bShowActiveSources значение bIsExpanded
1521     Вызывает SetSelectableListSlotSize(ESignalFlowEntryType::SoundSource, bIsExpanded, ActiveEntryMenuExpansionSettings.SourcesSlotSize)
1522     Выходит из ближайшего цикла или switch — break;
1524   Ветка ESignalFlowEntryType::AudioBus
1525     Записывает в ActiveEntryMenuExpansionSettings.bShowActiveBuses значение bIsExpanded
1526     Вызывает SetSelectableListSlotSize(ESignalFlowEntryType::AudioBus, bIsExpanded, ActiveEntryMenuExpansionSettings.BusesSlotSize)
1527     Выходит из ближайшего цикла или switch — break;
1529   Ветка ESignalFlowEntryType::Submix
1530     Записывает в ActiveEntryMenuExpansionSettings.bShowActiveSubmixes значение bIsExpanded
1531     Вызывает SetSelectableListSlotSize(ESignalFlowEntryType::Submix, bIsExpanded, ActiveEntryMenuExpansionSettings.SubmixesSlotSize)
1532     Выходит из ближайшего цикла или switch — break;
1534   Ветка default
1535     Вызывает ensureMsgf(false, TEXT("Unsupported ESignalFlowEntryType in FSignalFlowDashboardViewFactory::SetSelectableListIsExpanded"))
1536     Выходит из ближайшего цикла или switch — break;
1539 Ветка препроцессора — #if WITH_EDITOR
1540   Вызывает FSignalFlowSettings::OnRequestWriteSettings.Broadcast()
```

<a id="sym-100652"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::SetSelectableListSlotSize

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SignalFlowDashboardViewFactory.cpp, строка 1544 · function

```
void UE::Audio::Insights::FSignalFlowDashboardViewFactory::SetSelectableListSlotSize(const ESignalFlowEntryType EntryType,const bool bIsExpanded,float & OutSlotSize)
```

AST · строки 1544–1563

```
1546 Если (!CategorySplitter.IsValid())
1548   Завершает вызов без значения
1551 Объявляет — const int32 SlotIndex = static_cast<int32>(EntryType);
1553 Если (bIsExpanded)
1555   Вызывает CategorySplitter->SlotAt(SlotIndex).SetSizingRule(SSplitter::FractionOfParent)
1556   Вызывает CategorySplitter->SlotAt(SlotIndex).SetSizeValue(OutSlotSize)
1558 Иначе
1560   Записывает в OutSlotSize значение CategorySplitter->SlotAt(SlotIndex).GetSizeValue()
1561   Вызывает CategorySplitter->SlotAt(SlotIndex).SetSizingRule(SSplitter::SizeToContent)
```

<a id="sym-100653"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::ApplyAllCategorySlotSizes

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SignalFlowDashboardViewFactory.cpp, строка 1565 · function

```
void UE::Audio::Insights::FSignalFlowDashboardViewFactory::ApplyAllCategorySlotSizes()
```

AST · строки 1565–1571

```
1567 Вызывает SetSelectableListSlotSize(ESignalFlowEntryType::OwnerObject, ActiveEntryMenuExpansionSettings.bShowActiveOwnerObjects, ActiveEntryMenuExpansionSettings.OwnerObjectsSlotSize)
1568 Вызывает SetSelectableListSlotSize(ESignalFlowEntryType::SoundSource, ActiveEntryMenuExpansionSettings.bShowActiveSources, ActiveEntryMenuExpansionSettings.SourcesSlotSize)
1569 Вызывает SetSelectableListSlotSize(ESignalFlowEntryType::AudioBus, ActiveEntryMenuExpansionSettings.bShowActiveBuses, ActiveEntryMenuExpansionSettings.BusesSlotSize)
1570 Вызывает SetSelectableListSlotSize(ESignalFlowEntryType::Submix, ActiveEntryMenuExpansionSettings.bShowActiveSubmixes, ActiveEntryMenuExpansionSettings.SubmixesSlotSize)
```

<a id="sym-100654"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::OnCategorySplitterFinishedResizing

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SignalFlowDashboardViewFactory.cpp, строка 1573 · function

```
void UE::Audio::Insights::FSignalFlowDashboardViewFactory::OnCategorySplitterFinishedResizing()
```

AST · строки 1573–1578

```
1575 Ветка препроцессора — #if WITH_EDITOR
1576   Вызывает FSignalFlowSettings::OnRequestWriteSettings.Broadcast()
```

<a id="sym-100655"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::SetSearchBoxFilterText

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SignalFlowDashboardViewFactory.cpp, строка 1580 · function

```
void UE::Audio::Insights::FSignalFlowDashboardViewFactory::SetSearchBoxFilterText(const FText & NewText)
```

AST · строки 1580–1584

```
1582 Записывает в SearchBoxFilterText значение NewText.ToString()
1583 Записывает в UpdateFilterReason значение EProcessReason::FilterUpdated
```

<a id="sym-100656"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::OnListSelectionChanged

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SignalFlowDashboardViewFactory.cpp, строка 1586 · function

```
void UE::Audio::Insights::FSignalFlowDashboardViewFactory::OnListSelectionChanged(TSharedPtr<FSignalFlowDashboardEntry> InSelectedItem,ESelectInfo::Type SelectInfo)
```

Передаёт управление OnSelectionChanged с аргументами InSelectedItem, SelectInfo, true /*bCenterViewAfterSelection*/. Сам вызов записан как отдельная инструкция.

AST · строки 1586–1589

```
1588 Вызывает OnSelectionChanged(InSelectedItem, SelectInfo, true /*bCenterViewAfterSelection*/)
```

<a id="sym-100657"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::OnSelectionChanged

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SignalFlowDashboardViewFactory.cpp, строка 1591 · function

```
void UE::Audio::Insights::FSignalFlowDashboardViewFactory::OnSelectionChanged(TSharedPtr<FSignalFlowDashboardEntry> InSelectedItem,ESelectInfo::Type SelectInfo,const bool bCenterViewAfterSelection)
```

AST · строки 1591–1647

```
1593 Если (SelectInfo == ESelectInfo::Direct)
1595   Завершает вызов без значения
1598 Если (FSlateApplication::Get().GetModifierKeys().IsShiftDown() && InSelectedItem.IsValid())
1600   Вызывает SetHighlightedItem(InSelectedItem)
1603   Объявляет — const TSharedPtr<SListView<TSharedPtr<FSignalFlowDashboardEntry>>> NewlySelectedItemListView = GetSelectableList(InSelectedItem->EntryType);
1604   Если (NewlySelectedItemListView.IsValid())
1606     Вызывает NewlySelectedItemListView->SetItemSelection(InSelectedItem, false, ESelectInfo::Direct)
1610   Если (SelectedItem.IsValid() && SelectedItem->EntryType == InSelectedItem->EntryType)
1612     Объявляет — const TSharedPtr<SListView<TSharedPtr<FSignalFlowDashboardEntry>>> PreviouslySelectedItemListView = GetSelectableList(SelectedItem->EntryType);
1613     Если (PreviouslySelectedItemListView.IsValid())
1615       Вызывает PreviouslySelectedItemListView->SetSelection(SelectedItem, ESelectInfo::Direct)
1619   Завершает вызов без значения
1622 Вызывает SetNewSelection(InSelectedItem, bCenterViewAfterSelection)
1624 Ветка препроцессора — #if WITH_EDITOR
1625   Объявляет — FAudioInsightsDetailsSelectionManager& SelectionManager = IAudioInsightsModule::GetChecked().GetDetailsSelectionManager();
1626   Объявляет — TObjectPtr<UObject> Object = InSelectedItem.IsValid() ? InSelectedItem->GetObject() : nullptr;
1629   Если (Object == nullptr && InSelectedItem.IsValid())
1631     Объявляет — const FString ObjectPath = InSelectedItem->GetObjectPath();
1632     Если (!ObjectPath.IsEmpty())
1634       Записывает в Object значение FSoftObjectPath(ObjectPath).TryLoad()
1638   Если (Object && Object->IsAsset())
1640     Вызывает SelectionManager.SetSelectedAsset(Object)
1642   Иначе
1644     Вызывает SelectionManager.ClearSelection()
```

<a id="sym-100658"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::SetNewSelection

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SignalFlowDashboardViewFactory.cpp, строка 1649 · function

```
void UE::Audio::Insights::FSignalFlowDashboardViewFactory::SetNewSelection(const TSharedPtr<FSignalFlowDashboardEntry> & InSelectedItem,const bool bCenterViewAfterSelection)
```

AST · строки 1649–1750

```
1651 Вызывает ClearListHighlights()
1652 Вызывает HighlightedItem.Reset()
1653 Вызывает HighlightedPathKeys.Reset()
1655 Если (!ActiveOwnerObjectsListView.IsValid() || !ActiveSourcesListView.IsValid() || !ActiveBusesListView.IsValid() || !ActiveSubmixesListView.IsValid())
1657   Ветка препроцессора — #if WITH_EDITOR
1658     Вызывает AssetContextMenuHelper.ResetAssetEntry()
1660   Вызывает SelectedItem.Reset()
1661   Завершает вызов без значения
1664 Вызывает FilteredEntries.Reset()
1666 Если (InSelectedItem.IsValid())
1668   Выбор ветви — switch (InSelectedItem->EntryType)
1670     Ветка ESignalFlowEntryType::OwnerObject
1672       Вызывает ActiveSourcesListView->ClearSelection()
1673       Вызывает ActiveBusesListView->ClearSelection()
1674       Вызывает ActiveSubmixesListView->ClearSelection()
1675       Выходит из ближайшего цикла или switch — break;
1677     Ветка ESignalFlowEntryType::SoundSource
1679       Вызывает ActiveOwnerObjectsListView->ClearSelection()
1680       Вызывает ActiveBusesListView->ClearSelection()
1681       Вызывает ActiveSubmixesListView->ClearSelection()
1682       Выходит из ближайшего цикла или switch — break;
1684     Ветка ESignalFlowEntryType::AudioBus
1686       Вызывает ActiveOwnerObjectsListView->ClearSelection()
1687       Вызывает ActiveSourcesListView->ClearSelection()
1688       Вызывает ActiveSubmixesListView->ClearSelection()
1689       Выходит из ближайшего цикла или switch — break;
1691     Ветка ESignalFlowEntryType::Submix
1693       Вызывает ActiveOwnerObjectsListView->ClearSelection()
1694       Вызывает ActiveSourcesListView->ClearSelection()
1695       Вызывает ActiveBusesListView->ClearSelection()
1696       Выходит из ближайшего цикла или switch — break;
1700   Записывает в SelectedItem значение InSelectedItem
1701   Если (SelectedItem.IsValid())
1703     Ветка препроцессора — #if WITH_EDITOR
1704       Вызывает AssetContextMenuHelper.SetAssetEntry(SelectedItem)
1707     Если (CanPauseTimestamp())
1709       Объявляет — FAudioInsightsModule& AudioInsightsModule = FAudioInsightsModule::GetChecked();
1710       Объявляет — const double PauseTime = AudioInsightsModule.GetCacheManager().GetCacheEndTimeStamp();
1711       Вызывает AudioInsightsModule.GetTimingViewExtender().PauseTimeMarker(PauseTime, ESystemControllingTimeMarker::SignalFlow)
1715 Иначе
1717   Ветка препроцессора — #if WITH_EDITOR
1718     Вызывает AssetContextMenuHelper.ResetAssetEntry()
1721   Если (SelectedItem.IsValid())
1723     Записывает в XPosFocusNodeEntryKey значение SelectedItem->GetSignalFlowEntryKey()
1726   Вызывает SelectedItem.Reset()
1727   Вызывает ActiveOwnerObjectsListView->ClearSelection()
1728   Вызывает ActiveSourcesListView->ClearSelection()
1729   Вызывает ActiveBusesListView->ClearSelection()
1730   Вызывает ActiveSubmixesListView->ClearSelection()
1733 Вызывает OnRequestGraphRefresh()
1735 Если (bCenterViewAfterSelection && SelectedItem.IsValid())
1737   Записывает в bAutoFocusAfterGraphRefresh значение true
1740 Вызывает RefreshFilteredEntriesListView()
1742 Если (!SelectedItem.IsValid())
1744   Объявляет — const TSharedPtr<FSignalFlowDashboardEntry> DeviceEntry = GetFilteredAudioDeviceEntry();
1745   Если (DeviceEntry.IsValid())
1747     Записывает в XPosFocusNodeEntryKey значение DeviceEntry->GetSignalFlowEntryKey()
```

<a id="sym-100659"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::RecomputeHighlightedPathKeys

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SignalFlowDashboardViewFactory.cpp, строка 1752 · function

```
void UE::Audio::Insights::FSignalFlowDashboardViewFactory::RecomputeHighlightedPathKeys(const TSortedMap<FSignalFlowEntryKey,TSharedPtr<FSignalFlowDashboardEntry>> & DeviceData)
```

AST · строки 1752–1758

```
1754 Вызывает HighlightedPathKeys.Reset()
1755 Объявляет — TSet<FSignalFlowEntryKey> DummyExistingEntries;
1756 Вызывает AddFilteredInputsRecursive(DeviceData, HighlightedItem, nullptr, 0, DummyExistingEntries, &HighlightedPathKeys)
1757 Вызывает AddFilteredOutputs(DeviceData, HighlightedItem, 1, DummyExistingEntries, &HighlightedPathKeys)
```

<a id="sym-100660"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::ClearListHighlights

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SignalFlowDashboardViewFactory.cpp, строка 1760 · function

```
void UE::Audio::Insights::FSignalFlowDashboardViewFactory::ClearListHighlights()
```

AST · строки 1760–1770

```
1762 Если (HighlightedItem.IsValid())
1764   Объявляет — const TSharedPtr<SListView<TSharedPtr<FSignalFlowDashboardEntry>>> HighlightedItemListView = GetSelectableList(HighlightedItem->EntryType);
1765   Если (HighlightedItemListView.IsValid())
1767     Вызывает HighlightedItemListView->SetItemHighlighted(HighlightedItem, false)
```

<a id="sym-100661"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::SetHighlightedItem

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SignalFlowDashboardViewFactory.cpp, строка 1772 · function

```
void UE::Audio::Insights::FSignalFlowDashboardViewFactory::SetHighlightedItem(const TSharedPtr<FSignalFlowDashboardEntry> & InHighlightedItem)
```

AST · строки 1772–1800

```
1774 Вызывает ClearListHighlights()
1776 Записывает в HighlightedItem значение InHighlightedItem
1778 Если (HighlightedItem.IsValid())
1780   Объявляет — const TSharedPtr<const FSignalFlowTraceProvider> Provider = FindProvider<const FSignalFlowTraceProvider>();
1781   Если (Provider.IsValid())
1783     Объявляет — const FSignalFlowTraceProvider::FDeviceData* DeviceData = Provider->FindFilteredDeviceData();
1784     Если (DeviceData != nullptr)
1786       Вызывает RecomputeHighlightedPathKeys(*DeviceData)
1790   Объявляет — const TSharedPtr<SListView<TSharedPtr<FSignalFlowDashboardEntry>>> HighlightedItemListView = GetSelectableList(HighlightedItem->EntryType);
1791   Если (HighlightedItemListView.IsValid())
1793     Вызывает HighlightedItemListView->SetItemHighlighted(HighlightedItem, true)
1796 Иначе
1798   Вызывает HighlightedPathKeys.Reset()
```

<a id="sym-100662"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::ProcessEntries

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SignalFlowDashboardViewFactory.cpp, строка 1802 · function

```
void UE::Audio::Insights::FSignalFlowDashboardViewFactory::ProcessEntries(EProcessReason Reason)
```

AST · строки 1802–1814

```
1804 Объявляет — const TSharedPtr<const FSignalFlowTraceProvider> Provider = FindProvider<const FSignalFlowTraceProvider>();
1805 Если (!Provider.IsValid())
1807   Завершает вызов без значения
1810 Если (const FSignalFlowTraceProvider::FDeviceData* DeviceData = Provider->FindFilteredDeviceData())
1812   Вызывает BuildSelectionMenus(*DeviceData, Reason)
```

<a id="sym-100663"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::BuildSelectionMenus

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SignalFlowDashboardViewFactory.cpp, строка 1816 · function

```
void UE::Audio::Insights::FSignalFlowDashboardViewFactory::BuildSelectionMenus(const TSortedMap<FSignalFlowEntryKey,TSharedPtr<FSignalFlowDashboardEntry>> & DeviceData,const EProcessReason Reason)
```

AST · строки 1816–1854

```
1818 Вызывает ActiveOwnerObjects.Reset()
1819 Вызывает ActiveSources.Reset()
1820 Вызывает ActiveBuses.Reset()
1821 Вызывает ActiveSubmixes.Reset()
1824 Перебор — for (const auto& [Key, Entry] : DeviceData)
1826   Если (!Entry.IsValid())
1828     Переходит к следующей итерации — continue;
1831   Если (IsEntryFilteredOutByText(*Entry))
1833     Переходит к следующей итерации — continue;
1836   Выбор ветви — switch (Entry->EntryType)
1838     Ветка ESignalFlowEntryType::OwnerObject
1839       Вызывает ActiveOwnerObjects.Add(Entry)
1840       Выходит из ближайшего цикла или switch — break;
1841     Ветка ESignalFlowEntryType::SoundSource
1842       Вызывает ActiveSources.Add(Entry)
1843       Выходит из ближайшего цикла или switch — break;
1844     Ветка ESignalFlowEntryType::AudioBus
1845       Вызывает ActiveBuses.Add(Entry)
1846       Выходит из ближайшего цикла или switch — break;
1847     Ветка ESignalFlowEntryType::Submix
1848       Вызывает ActiveSubmixes.Add(Entry)
1849       Выходит из ближайшего цикла или switch — break;
1850     Ветка default
1851       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-100664"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::IsEntryFilteredOutByText

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SignalFlowDashboardViewFactory.cpp, строка 1856 · function

```
bool UE::Audio::Insights::FSignalFlowDashboardViewFactory::IsEntryFilteredOutByText(const FSignalFlowDashboardEntry & Entry) const
```

AST · строки 1856–1859

```
1858 Возвращает !SearchBoxFilterText.IsEmpty() && !Entry.GetDisplayName().ToString().Contains(SearchBoxFilterText)
```

<a id="sym-100665"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::RefreshFilteredEntriesListView

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SignalFlowDashboardViewFactory.cpp, строка 1861 · function

```
void UE::Audio::Insights::FSignalFlowDashboardViewFactory::RefreshFilteredEntriesListView()
```

AST · строки 1861–1894

```
1863 Если (ActiveOwnerObjectsListView.IsValid())
1865   Вызывает ActiveOwnerObjectsListView->RequestListRefresh()
1868 Если (ActiveSourcesListView.IsValid())
1870   Вызывает ActiveSourcesListView->RequestListRefresh()
1873 Если (ActiveBusesListView.IsValid())
1875   Вызывает ActiveBusesListView->RequestListRefresh()
1878 Если (ActiveSubmixesListView.IsValid())
1880   Вызывает ActiveSubmixesListView->RequestListRefresh()
1883 Если (GraphWidgetContents.IsValid() && bGraphRequiresRefresh)
1885   Вызывает GraphWidgetContents->RefreshGraph()
1886   Записывает в bGraphRequiresRefresh значение false
1888   Если (bAutoFocusAfterGraphRefresh)
1890     Вызывает ScrollGraphViewToSelectedNode(false /*bResetZoom*/)
1891     Записывает в bAutoFocusAfterGraphRefresh значение false
```

<a id="sym-100666"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::OnRequestGraphRefresh

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SignalFlowDashboardViewFactory.cpp, строка 1896 · function

```
void UE::Audio::Insights::FSignalFlowDashboardViewFactory::OnRequestGraphRefresh()
```

AST · строки 1896–1948

```
1898 Объявляет — const TSharedPtr<const FSignalFlowTraceProvider> Provider = FindProvider<const FSignalFlowTraceProvider>();
1900 Если (!Provider.IsValid())
1902   Завершает вызов без значения
1905 Объявляет — const FSignalFlowTraceProvider::FDeviceData* DeviceData = Provider->FindFilteredDeviceData();
1906 Если (DeviceData == nullptr)
1908   Завершает вызов без значения
1911 Если (SelectedItem.IsValid())
1913   Объявляет — const FSignalFlowEntryKey SelectedEntryKey = SelectedItem->GetSignalFlowEntryKey();
1916   Если (DeviceData->Contains(SelectedEntryKey))
1919     Записывает в XPosFocusNodeEntryKey значение SelectedEntryKey
1920     Вызывает CreateFilteredNodeGraph(*Provider, SelectedItem, false /*bAddAllNodes*/)
1922   Иначе
1925     Вызывает SetNewSelection(nullptr)
1927     Вызывает SendSelectedNodeDestroyedNotification()
1930 Иначе
1932   Вызывает AddAllNodesToGraph()
1935 Если (HighlightedItem.IsValid())
1937   Объявляет — const FSignalFlowEntryKey HighlightedEntryKey = HighlightedItem->GetSignalFlowEntryKey();
1938   Если (DeviceData == nullptr || !DeviceData->Contains(HighlightedEntryKey))
1940     Вызывает HighlightedItem.Reset()
1941     Вызывает HighlightedPathKeys.Reset()
1943   Иначе
1945     Вызывает RecomputeHighlightedPathKeys(*DeviceData)
```

<a id="sym-100667"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::SendSelectedNodeDestroyedNotification

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SignalFlowDashboardViewFactory.cpp, строка 1950 · function

```
void UE::Audio::Insights::FSignalFlowDashboardViewFactory::SendSelectedNodeDestroyedNotification()
```

AST · строки 1950–1966

```
1952 Если (bSentSelectedNodeDestroyedNotification)
1954   Завершает вызов без значения
1957 Объявляет — FNotificationInfo Info(LOCTEXT("AudioDashboard_SignalFlow_SelectedObjectDestroyedText", "Signal flow: The selected node was destroyed!"));
1958 Записывает в Info.SubText значение LOCTEXT("AudioDashboard_SignalFlow_SelectedObjectDestroyedSubText", "The graph has returned to an unfiltered state because the selected node has been removed from the graph.")
1959 Записывает в Info.bFireAndForget значение true
1960 Записывает в Info.FadeOutDuration значение 1.0f
1961 Записывает в Info.ExpireDuration значение 10.0f
1963 Вызывает FSlateNotificationManager::Get().AddNotification(Info)
1965 Записывает в bSentSelectedNodeDestroyedNotification значение true
```

<a id="sym-100668"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::CreateFilteredNodeGraph

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SignalFlowDashboardViewFactory.cpp, строка 1968 · function

```
void UE::Audio::Insights::FSignalFlowDashboardViewFactory::CreateFilteredNodeGraph(const FSignalFlowTraceProvider & Provider,TSharedPtr<FSignalFlowDashboardEntry> FilterFromEntry,const bool bAddAllNodes)
```

AST · строки 1968–2047

```
1970 Если (!FilterFromEntry.IsValid())
1972   Завершает вызов без значения
1975 Объявляет — const FSignalFlowTraceProvider::FDeviceData* DeviceData = Provider.FindFilteredDeviceData();
1976 Если (DeviceData == nullptr)
1978   Завершает вызов без значения
1981 Записывает в bGraphRequiresRefresh значение true
1985 Объявляет — TSet<FSignalFlowEntryKey> ExistingEntries;
1986 Вызывает ExistingEntries.Reserve(FilteredEntries.Num())
1987 Перебор — for (const auto& [EntryKey, Entry] : FilteredEntries)
1989   Вызывает ExistingEntries.Add(EntryKey)
1993 Вызывает AddFilteredInputsRecursive(*DeviceData, FilterFromEntry, nullptr, 0, ExistingEntries)
1994 Вызывает AddFilteredOutputs(*DeviceData, FilterFromEntry, 1, ExistingEntries)
1996 Если (bAddAllNodes)
2000   Вызывает AddMissingNodesToGraph(*DeviceData, ExistingEntries)
2004 Вызывает CleanUpFilteredEntries(ExistingEntries)
2007 Объявляет — TOptional<FSignalFlowEntryKey> RootEntryKey;
2008 Объявляет — TArray<TreeDepthPair> SortedTreeDepths;
2009 Вызывает CalculateFilteredGraphDepthStructure(RootEntryKey, SortedTreeDepths)
2011 Если (!RootEntryKey.IsSet())
2013   Завершает вызов без значения
2016 Объявляет — const TSharedPtr<ISignalFlowNode>* RootNode = FilteredEntries.Find(RootEntryKey.GetValue());
2018 Если (RootNode && RootNode->IsValid())
2022   Объявляет — TSharedPtr<ISignalFlowNode> RootNodeSharedPtr = *RootNode;
2026   Вызывает CreateDummyInputs(SortedTreeDepths)
2030   Объявляет — int32 NodeProcessingOrder = 0;
2031   Вызывает AssignNodeOrderRecursive(RootNodeSharedPtr, 0, NodeProcessingOrder)
2035   Вызывает FixUnassignedNodeOrders()
2038   Вызывает FilteredEntries.GenerateValueArray(FilteredGraphNodes)
2041   Вызывает SortNodeOrder()
2045   Вызывает CalcXPositions(RootNodeSharedPtr)
```

<a id="sym-100669"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::AddAllNodesToGraph

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SignalFlowDashboardViewFactory.cpp, строка 2049 · function

```
void UE::Audio::Insights::FSignalFlowDashboardViewFactory::AddAllNodesToGraph()
```

AST · строки 2049–2070

```
2051 Объявляет — const TSharedPtr<const FSignalFlowTraceProvider> Provider = FindProvider<const FSignalFlowTraceProvider>();
2052 Если (!Provider.IsValid())
2054   Завершает вызов без значения
2057 Объявляет — const TSharedPtr<FSignalFlowDashboardEntry> DeviceEntry = GetFilteredAudioDeviceEntry();
2058 Если (DeviceEntry.IsValid())
2060   Объявляет — const FSignalFlowTraceProvider::FDeviceData* DeviceData = Provider->FindFilteredDeviceData();
2061   Объявляет — const bool bXPosFocusEntryExists = XPosFocusNodeEntryKey.IsSet() && DeviceData && DeviceData->Contains(XPosFocusNodeEntryKey.GetValue());
2063   Если (!bXPosFocusEntryExists)
2065     Записывает в XPosFocusNodeEntryKey значение DeviceEntry->GetSignalFlowEntryKey()
2068   Вызывает CreateFilteredNodeGraph(*Provider, DeviceEntry, true /*bAddAllNodes*/)
```

<a id="sym-100670"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::AddFilteredInputsRecursive

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SignalFlowDashboardViewFactory.cpp, строка 2072 · function

```
void UE::Audio::Insights::FSignalFlowDashboardViewFactory::AddFilteredInputsRecursive(const TSortedMap<FSignalFlowEntryKey,TSharedPtr<FSignalFlowDashboardEntry>> & DeviceData,TSharedPtr<FSignalFlowDashboardEntry> Entry,TSharedPtr<FSignalFlowDashboardEntry> ChildEntry,int32 TreeDepth,TSet<FSignalFlowEntryKey> & OutExistingEntryKeys,TSet<FSignalFlowEntryKey> * OutPathKeys)
```

AST · строки 2072–2158

```
2074 Если (!Entry.IsValid())
2076   Завершает вызов без значения
2079 Объявляет — TSharedPtr<ISignalFlowNode> EntryNode = nullptr;
2080 Объявляет — const FSignalFlowEntryKey EntryKey = Entry->GetSignalFlowEntryKey();
2082 Если (OutPathKeys)
2084   Объявляет — bool bAlreadyInSet = false;
2085   Вызывает OutPathKeys->Add(EntryKey, &bAlreadyInSet)
2086   Если (bAlreadyInSet)
2088     Завершает вызов без значения
2091 Иначе
2093   Объявляет — TSharedPtr<ISignalFlowNode>* FoundNode = FilteredEntries.Find(EntryKey);
2094   Если (FoundNode && FoundNode->IsValid())
2096     Если (OutExistingEntryKeys.Contains(EntryKey))
2100       Вызывает OutExistingEntryKeys.Remove(EntryKey)
2101       Записывает в (*FoundNode)->GetTreeDepth().TreeDepth значение TreeDepth
2103     Иначе
2106       Объявляет — const ESignalFlowEntryType EntryType = EntryKey.EntryType;
2107       Объявляет — const bool bCanBeLayered = EntryType == ESignalFlowEntryType::AudioBus || EntryType == ESignalFlowEntryType::Submix;
2109       Объявляет — TreeDepthPair& NodeTreeDepth = (*FoundNode)->GetTreeDepth();
2111       Если (bCanBeLayered && NodeTreeDepth.TreeDepth >= TreeDepth)
2113         Записывает в NodeTreeDepth.TreeDepth значение TreeDepth - 1
2117     Записывает в EntryNode значение *FoundNode
2119   Иначе
2121     Вызывает ensure(!OutExistingEntryKeys.Contains(EntryKey))
2123     Записывает в EntryNode значение MakeShared<FSignalFlowEntryNode>(Entry, TreeDepth, Entry->EntryType, Entry->Timestamp)
2125     Вызывает FilteredEntries.Add(Entry->GetSignalFlowEntryKey(), EntryNode)
2128   Если (!ensure(EntryNode.IsValid()))
2131     Завершает вызов без значения
2134   Если (ChildEntry.IsValid())
2136     Вызывает EntryNode->FilteredOutputs.AddUnique(ChildEntry->GetSignalFlowEntryKey())
2140 Перебор — for (const FSignalFlowEntryKey& InputKey : Entry->Inputs)
2142   Объявляет — const TSharedPtr<FSignalFlowDashboardEntry>* InputEntry = DeviceData.Find(InputKey);
2144   Если (InputEntry && InputEntry->IsValid())
2146     Если (EntryNode.IsValid())
2148       Вызывает EntryNode->FilteredInputs.AddUnique((*InputEntry)->GetSignalFlowEntryKey())
2151     Объявляет — bool bResetTreeDepth = (*InputEntry)->EntryType != Entry->EntryType;
2152     Вызывает AddFilteredInputsRecursive(DeviceData, *InputEntry, Entry, bResetTreeDepth ? 0 : TreeDepth - 1, OutExistingEntryKeys, OutPathKeys)
2156 Вызывает AddFilteredLinkedSourceBus(DeviceData, Entry, EntryNode.Get(), OutExistingEntryKeys, OutPathKeys)
2157 Вызывает AddFilteredLinkedBusPatchInputs(DeviceData, Entry, EntryNode.Get(), OutExistingEntryKeys, OutPathKeys)
```

<a id="sym-100671"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::AddFilteredOutputs

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SignalFlowDashboardViewFactory.cpp, строка 2160 · function

```
void UE::Audio::Insights::FSignalFlowDashboardViewFactory::AddFilteredOutputs(const TSortedMap<FSignalFlowEntryKey,TSharedPtr<FSignalFlowDashboardEntry>> & DeviceData,TSharedPtr<FSignalFlowDashboardEntry> Entry,int32 TreeDepth,TSet<FSignalFlowEntryKey> & OutExistingEntryKeys,TSet<FSignalFlowEntryKey> * OutPathKeys)
```

AST · строки 2160–2193

```
2162 Перебор — for (const auto& [OutputKey, SendInfo] : Entry->Outputs)
2164   Объявляет — const TSharedPtr<FSignalFlowDashboardEntry>* OutputEntry = DeviceData.Find(OutputKey);
2165   Если (OutputEntry && OutputEntry->IsValid())
2167     Вызывает AddFilteredOutputsRecursive(DeviceData, *OutputEntry, Entry, TreeDepth, OutExistingEntryKeys, OutPathKeys)
2169     Если (OutPathKeys == nullptr)
2171       Объявляет — TSharedPtr<ISignalFlowNode>* EntryNode = FilteredEntries.Find(Entry->GetSignalFlowEntryKey());
2172       Объявляет — TSharedPtr<ISignalFlowNode>* OutputNode = FilteredEntries.Find(OutputKey);
2173       Если (EntryNode && OutputNode && EntryNode->IsValid() && OutputNode->IsValid())
2175         Вызывает (*EntryNode)->FilteredOutputs.AddUnique(OutputKey)
2181 Объявляет — TSharedPtr<ISignalFlowNode> EntryNode = nullptr;
2182 Если (OutPathKeys == nullptr)
2184   Объявляет — TSharedPtr<ISignalFlowNode>* FoundNode = FilteredEntries.Find(Entry->GetSignalFlowEntryKey());
2185   Если (FoundNode && FoundNode->IsValid())
2187     Записывает в EntryNode значение *FoundNode
2191 Вызывает AddFilteredLinkedSources(DeviceData, Entry, EntryNode.Get(), OutExistingEntryKeys, OutPathKeys)
2192 Вызывает AddFilteredLinkedBusPatchOutputs(DeviceData, Entry, EntryNode.Get(), OutExistingEntryKeys, OutPathKeys)
```

<a id="sym-100672"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::AddFilteredOutputsRecursive

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SignalFlowDashboardViewFactory.cpp, строка 2195 · function

```
void UE::Audio::Insights::FSignalFlowDashboardViewFactory::AddFilteredOutputsRecursive(const TSortedMap<FSignalFlowEntryKey,TSharedPtr<FSignalFlowDashboardEntry>> & DeviceData,TSharedPtr<FSignalFlowDashboardEntry> Entry,TSharedPtr<FSignalFlowDashboardEntry> ParentEntry,int32 TreeDepth,TSet<FSignalFlowEntryKey> & OutExistingEntryKeys,TSet<FSignalFlowEntryKey> * OutPathKeys)
```

AST · строки 2195–2278

```
2197 Если (!Entry.IsValid())
2199   Завершает вызов без значения
2202 Объявляет — const FSignalFlowEntryKey& EntryKey = Entry->GetSignalFlowEntryKey();
2204 Объявляет — TSharedPtr<ISignalFlowNode> Node = nullptr;
2206 Если (OutPathKeys != nullptr)
2208   Объявляет — bool bAlreadyInSet = false;
2209   Вызывает OutPathKeys->Add(EntryKey, &bAlreadyInSet)
2210   Если (bAlreadyInSet)
2212     Завершает вызов без значения
2215 Иначе
2217   Объявляет — TSharedPtr<ISignalFlowNode>* FoundNode = FilteredEntries.Find(EntryKey);
2219   Если (FoundNode && FoundNode->IsValid())
2221     Если (OutExistingEntryKeys.Contains(EntryKey))
2225       Вызывает OutExistingEntryKeys.Remove(EntryKey)
2226       Записывает в (*FoundNode)->GetTreeDepth().TreeDepth значение TreeDepth
2228     Иначе
2231       Объявляет — TreeDepthPair& NodeTreeDepth = (*FoundNode)->GetTreeDepth();
2232       Если (NodeTreeDepth.TreeDepth <= TreeDepth)
2234         Записывает в NodeTreeDepth.TreeDepth значение TreeDepth + 1
2238     Записывает в Node значение (*FoundNode)
2240   Иначе
2242     Вызывает ensure(!OutExistingEntryKeys.Contains(EntryKey))
2244     Записывает в Node значение MakeShared<FSignalFlowEntryNode>(Entry, TreeDepth, Entry->EntryType, Entry->Timestamp)
2246     Вызывает FilteredEntries.Add(EntryKey, Node)
2249   Если (!ensure(Node.IsValid()))
2252     Завершает вызов без значения
2255   Если (ParentEntry.IsValid())
2257     Вызывает Node->FilteredInputs.AddUnique(ParentEntry->GetSignalFlowEntryKey())
2261 Перебор — for (const auto& [OutputKey, SendInfo] : Entry->Outputs)
2263   Объявляет — const TSharedPtr<FSignalFlowDashboardEntry>* OutputEntry = DeviceData.Find(OutputKey);
2264   Если (OutputEntry && OutputEntry->IsValid())
2266     Если (Node.IsValid())
2268       Вызывает Node->FilteredOutputs.AddUnique(OutputKey)
2271     Объявляет — bool bResetTreeDepth = (*OutputEntry)->EntryType != Entry->EntryType;
2272     Вызывает AddFilteredOutputsRecursive(DeviceData, *OutputEntry, Entry, bResetTreeDepth ? 0 : TreeDepth + 1, OutExistingEntryKeys, OutPathKeys)
2276 Вызывает AddFilteredLinkedSources(DeviceData, Entry, Node.Get(), OutExistingEntryKeys, OutPathKeys)
2277 Вызывает AddFilteredLinkedBusPatchOutputs(DeviceData, Entry, Node.Get(), OutExistingEntryKeys, OutPathKeys)
```

<a id="sym-100673"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::AddFilteredLinkedSourceBus

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SignalFlowDashboardViewFactory.cpp, строка 2280 · function

```
void UE::Audio::Insights::FSignalFlowDashboardViewFactory::AddFilteredLinkedSourceBus(const TSortedMap<FSignalFlowEntryKey,TSharedPtr<FSignalFlowDashboardEntry>> & DeviceData,TSharedPtr<FSignalFlowDashboardEntry> Entry,ISignalFlowNode * const OutEntryNode,TSet<FSignalFlowEntryKey> & OutExistingEntryKeys,TSet<FSignalFlowEntryKey> * OutPathKeys)
```

AST · строки 2280–2328

```
2282 Если (!Entry.IsValid() || !Entry->LinkedSourceBus.IsSet())
2284   Завершает вызов без значения
2287 Объявляет — const FSignalFlowEntryKey SourceBusEntryKey = Entry->LinkedSourceBus.GetValue();
2289 Если (OutEntryNode != nullptr)
2291   Записывает в OutEntryNode->FilteredLinkedSourceBus значение SourceBusEntryKey
2295 Объявляет — const bool bAlreadyVisited = (OutPathKeys != nullptr) ? OutPathKeys->Contains(SourceBusEntryKey) : EntryIsInGraph(SourceBusEntryKey, OutExistingEntryKeys);
2298 Если (!bAlreadyVisited)
2300   Объявляет — const TSharedPtr<FSignalFlowDashboardEntry>* SourceBusEntry = DeviceData.Find(SourceBusEntryKey);
2302   Если (SourceBusEntry && SourceBusEntry->IsValid())
2306     Вызывает AddFilteredInputsRecursive(DeviceData, *SourceBusEntry, nullptr, 0, OutExistingEntryKeys, OutPathKeys)
2308     Перебор — for (const auto& [OutputKey, SendInfo] : (*SourceBusEntry)->Outputs)
2310       Объявляет — const TSharedPtr<FSignalFlowDashboardEntry>* OutputEntry = DeviceData.Find(OutputKey);
2311       Если (OutputEntry && OutputEntry->IsValid())
2313         Вызывает AddFilteredOutputsRecursive(DeviceData, *OutputEntry, *SourceBusEntry, 0, OutExistingEntryKeys, OutPathKeys)
2320 Если (OutPathKeys == nullptr)
2322   Объявляет — const TSharedPtr<ISignalFlowNode>* LinkedSourceBusNode = FilteredEntries.Find(SourceBusEntryKey);
2323   Если (LinkedSourceBusNode && LinkedSourceBusNode->IsValid())
2325     Вызывает (*LinkedSourceBusNode)->FilteredLinkedSoundSources.AddUnique(Entry->GetSignalFlowEntryKey())
```

<a id="sym-100674"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::AddFilteredLinkedSources

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SignalFlowDashboardViewFactory.cpp, строка 2330 · function

```
void UE::Audio::Insights::FSignalFlowDashboardViewFactory::AddFilteredLinkedSources(const TSortedMap<FSignalFlowEntryKey,TSharedPtr<FSignalFlowDashboardEntry>> & DeviceData,TSharedPtr<FSignalFlowDashboardEntry> Entry,ISignalFlowNode * const OutEntryNode,TSet<FSignalFlowEntryKey> & OutExistingEntryKeys,TSet<FSignalFlowEntryKey> * OutPathKeys)
```

AST · строки 2330–2341

```
2332 Объявляет — const FSignalFlowEntryKey EntryKey = Entry->GetSignalFlowEntryKey();
2334 Вызывает AddFilteredLinkedEntries(DeviceData, Entry, Entry->LinkedSoundSources, OutEntryNode != nullptr ? &OutEntryNode->FilteredLinkedSoundSources : nullptr, [&EntryKey](ISignalFlowNode& Node) { Node.FilteredLinkedSourceBus = EntryKey; }, OutExistingEntryKeys, OutPathKeys)
```

<a id="sym-100675"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::AddFilteredLinkedSources::__anona46e49533d02

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SignalFlowDashboardViewFactory.cpp, строка 2338 · function

```
UE::Audio::Insights::FSignalFlowDashboardViewFactory::AddFilteredLinkedSources::__anona46e49533d02(ISignalFlowNode& Node)
```

Лямбда AST · строки 2338–2338

```
2338 Захват лямбды — [&EntryKey]
2338 Записывает в Node.FilteredLinkedSourceBus значение EntryKey
```

<a id="sym-100676"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::AddFilteredLinkedBusPatchInputs

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SignalFlowDashboardViewFactory.cpp, строка 2346 · function

```
void UE::Audio::Insights::FSignalFlowDashboardViewFactory::AddFilteredLinkedBusPatchInputs(const TSortedMap<FSignalFlowEntryKey,TSharedPtr<FSignalFlowDashboardEntry>> & DeviceData,TSharedPtr<FSignalFlowDashboardEntry> Entry,ISignalFlowNode * const OutEntryNode,TSet<FSignalFlowEntryKey> & OutExistingEntryKeys,TSet<FSignalFlowEntryKey> * OutPathKeys)
```

AST · строки 2346–2392

```
2348 Если (!Entry.IsValid() || Entry->LinkedBusPatchInputs.IsEmpty())
2350   Завершает вызов без значения
2353 Перебор — for (const FSignalFlowEntryKey& BusPatchInputKey : Entry->LinkedBusPatchInputs)
2355   Объявляет — const TSharedPtr<FSignalFlowDashboardEntry>* BusEntry = DeviceData.Find(BusPatchInputKey);
2356   Если (!BusEntry || !BusEntry->IsValid())
2358     Переходит к следующей итерации — continue;
2361   Если (OutEntryNode != nullptr)
2363     Вызывает OutEntryNode->FilteredLinkedBusPatchInputs.AddUnique(BusPatchInputKey)
2366   Объявляет — const bool bAlreadyVisited = (OutPathKeys != nullptr) ? OutPathKeys->Contains(BusPatchInputKey) : EntryIsInGraph(BusPatchInputKey, OutExistingEntryKeys);
2369   Если (!bAlreadyVisited)
2371     Вызывает AddFilteredInputsRecursive(DeviceData, *BusEntry, nullptr, 0, OutExistingEntryKeys, OutPathKeys)
2373     Перебор — for (const auto& [OutputKey, SendInfo] : (*BusEntry)->Outputs)
2375       Объявляет — const TSharedPtr<FSignalFlowDashboardEntry>* OutputEntry = DeviceData.Find(OutputKey);
2376       Если (OutputEntry && OutputEntry->IsValid())
2378         Вызывает AddFilteredOutputsRecursive(DeviceData, *OutputEntry, *BusEntry, 0, OutExistingEntryKeys, OutPathKeys)
2383   Если (OutPathKeys == nullptr)
2385     Объявляет — const TSharedPtr<ISignalFlowNode>* LinkedBusNode = FilteredEntries.Find(BusPatchInputKey);
2386     Если (LinkedBusNode && LinkedBusNode->IsValid())
2388       Вызывает (*LinkedBusNode)->FilteredLinkedBusPatchOutputs.AddUnique(Entry->GetSignalFlowEntryKey())
```

<a id="sym-100677"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::AddFilteredLinkedBusPatchOutputs

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SignalFlowDashboardViewFactory.cpp, строка 2394 · function

```
void UE::Audio::Insights::FSignalFlowDashboardViewFactory::AddFilteredLinkedBusPatchOutputs(const TSortedMap<FSignalFlowEntryKey,TSharedPtr<FSignalFlowDashboardEntry>> & DeviceData,TSharedPtr<FSignalFlowDashboardEntry> Entry,ISignalFlowNode * const OutEntryNode,TSet<FSignalFlowEntryKey> & OutExistingEntryKeys,TSet<FSignalFlowEntryKey> * OutPathKeys)
```

AST · строки 2394–2410

```
2396 Если (!Entry.IsValid())
2398   Завершает вызов без значения
2401 Объявляет — const FSignalFlowEntryKey EntryKey = Entry->GetSignalFlowEntryKey();
2403 Вызывает AddFilteredLinkedEntries(DeviceData, Entry, Entry->LinkedBusPatchOutputs, OutEntryNode != nullptr ? &OutEntryNode->FilteredLinkedBusPatchOutputs : nullptr, [&EntryKey](ISignalFlowNode& Node) { Node.FilteredLinkedBusPatchInputs.AddUnique(EntryKey); }, OutExistingEntryKeys, OutPathKeys)
```

<a id="sym-100678"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::AddFilteredLinkedBusPatchOutputs::__anona46e49533e02

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SignalFlowDashboardViewFactory.cpp, строка 2407 · function

```
UE::Audio::Insights::FSignalFlowDashboardViewFactory::AddFilteredLinkedBusPatchOutputs::__anona46e49533e02(ISignalFlowNode& Node)
```

Лямбда AST · строки 2407–2407

```
2407 Захват лямбды — [&EntryKey]
2407 Вызывает Node.FilteredLinkedBusPatchInputs.AddUnique(EntryKey)
```

<a id="sym-100679"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::AddFilteredLinkedEntries

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SignalFlowDashboardViewFactory.cpp, строка 2412 · function

```
void UE::Audio::Insights::FSignalFlowDashboardViewFactory::AddFilteredLinkedEntries(const TSortedMap<FSignalFlowEntryKey,TSharedPtr<FSignalFlowDashboardEntry>> & DeviceData,TSharedPtr<FSignalFlowDashboardEntry> Entry,const TSet<FSignalFlowEntryKey> & LinkedEntryKeys,TArray<FSignalFlowEntryKey> * OutFilteredLinkedEntries,TFunctionRef<void (ISignalFlowNode &)> LinkBackFunction,TSet<FSignalFlowEntryKey> & OutExistingEntryKeys,TSet<FSignalFlowEntryKey> * OutPathKeys)
```

AST · строки 2412–2459

```
2414 Если (!Entry.IsValid() || LinkedEntryKeys.IsEmpty())
2416   Завершает вызов без значения
2419 Перебор — for (const FSignalFlowEntryKey& LinkedSourceEntryKey : LinkedEntryKeys)
2421   Объявляет — const TSharedPtr<FSignalFlowDashboardEntry>* LinkedSourceEntry = DeviceData.Find(LinkedSourceEntryKey);
2422   Если (LinkedSourceEntry && LinkedSourceEntry->IsValid())
2424     Если (OutFilteredLinkedEntries != nullptr)
2426       Вызывает OutFilteredLinkedEntries->AddUnique(LinkedSourceEntryKey)
2429     Объявляет — const bool bAlreadyVisited = (OutPathKeys != nullptr) ? OutPathKeys->Contains(LinkedSourceEntryKey) : EntryIsInGraph(LinkedSourceEntryKey, OutExistingEntryKeys);
2432     Если (!bAlreadyVisited)
2436       Вызывает AddFilteredOutputsRecursive(DeviceData, *LinkedSourceEntry, nullptr, 0, OutExistingEntryKeys, OutPathKeys)
2438       Перебор — for (const FSignalFlowEntryKey& InputKey : (*LinkedSourceEntry)->Inputs)
2440         Объявляет — const TSharedPtr<FSignalFlowDashboardEntry>* InputEntry = DeviceData.Find(InputKey);
2441         Если (InputEntry && InputEntry->IsValid())
2443           Вызывает AddFilteredInputsRecursive(DeviceData, *InputEntry, *LinkedSourceEntry, 0, OutExistingEntryKeys, OutPathKeys)
2449     Если (OutPathKeys == nullptr)
2451       Объявляет — const TSharedPtr<ISignalFlowNode>* LinkedSourceNode = FilteredEntries.Find(LinkedSourceEntryKey);
2452       Если (LinkedSourceNode && LinkedSourceNode->IsValid())
2454         Вызывает LinkBackFunction(**LinkedSourceNode)
```

<a id="sym-100680"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::CleanUpFilteredEntries

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SignalFlowDashboardViewFactory.cpp, строка 2461 · function

```
void UE::Audio::Insights::FSignalFlowDashboardViewFactory::CleanUpFilteredEntries(const TSet<FSignalFlowEntryKey> & EntriesToRemove)
```

AST · строки 2461–2492

```
2463 Если (EntriesToRemove.IsEmpty())
2465   Завершает вызов без значения
2468 Перебор — for (const auto& [EntryKey, Entry] : FilteredEntries)
2470   Если (EntriesToRemove.Contains(EntryKey))
2472     Переходит к следующей итерации — continue;
2475   Вызывает Entry->FilteredInputs.RemoveAll([&EntriesToRemove](const FSignalFlowEntryKey& Input) { return EntriesToRemove.Contains(Input); })
2476   Вызывает Entry->FilteredOutputs.RemoveAll([&EntriesToRemove](const FSignalFlowEntryKey& Output) { return EntriesToRemove.Contains(Output); })
2478   Если (Entry->FilteredLinkedSourceBus.IsSet() && EntriesToRemove.Contains(Entry->FilteredLinkedSourceBus.GetValue()))
2480     Вызывает Entry->FilteredLinkedSourceBus.Reset()
2483   Вызывает Entry->FilteredLinkedSoundSources.RemoveAll([&EntriesToRemove](const FSignalFlowEntryKey& LinkedSource) { return EntriesToRemove.Contains(LinkedSource); })
2484   Вызывает Entry->FilteredLinkedBusPatchInputs.RemoveAll([&EntriesToRemove](const FSignalFlowEntryKey& Key) { return EntriesToRemove.Contains(Key); })
2485   Вызывает Entry->FilteredLinkedBusPatchOutputs.RemoveAll([&EntriesToRemove](const FSignalFlowEntryKey& Key) { return EntriesToRemove.Contains(Key); })
2488 Перебор — for (const FSignalFlowEntryKey& EntryKey : EntriesToRemove)
2490   Вызывает FilteredEntries.Remove(EntryKey)
```

<a id="sym-100681"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::CleanUpFilteredEntries::__anona46e49533f02

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SignalFlowDashboardViewFactory.cpp, строка 2475 · function

```
UE::Audio::Insights::FSignalFlowDashboardViewFactory::CleanUpFilteredEntries::__anona46e49533f02(const FSignalFlowEntryKey& Input)
```

Лямбда AST · строки 2475–2475

```
2475 Захват лямбды — [&EntriesToRemove]
2475 Возвращает EntriesToRemove.Contains(Input)
```

<a id="sym-100682"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::CleanUpFilteredEntries::__anona46e49534002

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SignalFlowDashboardViewFactory.cpp, строка 2476 · function

```
UE::Audio::Insights::FSignalFlowDashboardViewFactory::CleanUpFilteredEntries::__anona46e49534002(const FSignalFlowEntryKey& Output)
```

Лямбда AST · строки 2476–2476

```
2476 Захват лямбды — [&EntriesToRemove]
2476 Возвращает EntriesToRemove.Contains(Output)
```

<a id="sym-100683"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::CleanUpFilteredEntries::__anona46e49534102

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SignalFlowDashboardViewFactory.cpp, строка 2483 · function

```
UE::Audio::Insights::FSignalFlowDashboardViewFactory::CleanUpFilteredEntries::__anona46e49534102(const FSignalFlowEntryKey& LinkedSource)
```

Лямбда AST · строки 2483–2483

```
2483 Захват лямбды — [&EntriesToRemove]
2483 Возвращает EntriesToRemove.Contains(LinkedSource)
```

<a id="sym-100684"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::CleanUpFilteredEntries::__anona46e49534202

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SignalFlowDashboardViewFactory.cpp, строка 2484 · function

```
UE::Audio::Insights::FSignalFlowDashboardViewFactory::CleanUpFilteredEntries::__anona46e49534202(const FSignalFlowEntryKey& Key)
```

Лямбда AST · строки 2484–2484

```
2484 Захват лямбды — [&EntriesToRemove]
2484 Возвращает EntriesToRemove.Contains(Key)
```

<a id="sym-100685"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::CleanUpFilteredEntries::__anona46e49534302

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SignalFlowDashboardViewFactory.cpp, строка 2485 · function

```
UE::Audio::Insights::FSignalFlowDashboardViewFactory::CleanUpFilteredEntries::__anona46e49534302(const FSignalFlowEntryKey& Key)
```

Лямбда AST · строки 2485–2485

```
2485 Захват лямбды — [&EntriesToRemove]
2485 Возвращает EntriesToRemove.Contains(Key)
```

<a id="sym-100686"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::AddMissingNodesToGraph

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SignalFlowDashboardViewFactory.cpp, строка 2494 · function

```
void UE::Audio::Insights::FSignalFlowDashboardViewFactory::AddMissingNodesToGraph(const TSortedMap<FSignalFlowEntryKey,TSharedPtr<FSignalFlowDashboardEntry>> & DeviceData,TSet<FSignalFlowEntryKey> & OutEntriesMarkedToDelete)
```

AST · строки 2494–2527

```
2499 Перебор — for (const auto& [EntryKey, Entry] : DeviceData)
2501   Если (!Entry.IsValid())
2503     Переходит к следующей итерации — continue;
2507   Если (Entry->Inputs.IsEmpty() && Entry->Outputs.IsEmpty())
2509     Переходит к следующей итерации — continue;
2513   Если (EntryIsInGraph(EntryKey, OutEntriesMarkedToDelete))
2515     Переходит к следующей итерации — continue;
2518   Если (Entry->Inputs.IsEmpty())
2520     Вызывает AddMissingNodeByOutputs(*Entry, DeviceData, OutEntriesMarkedToDelete)
2522   Иначе
2522     Если (Entry->Outputs.IsEmpty())
2524       Вызывает AddMissingNodeByInputs(*Entry, DeviceData, OutEntriesMarkedToDelete)
```

<a id="sym-100687"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::AddMissingNodeByOutputs

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SignalFlowDashboardViewFactory.cpp, строка 2529 · function

```
void UE::Audio::Insights::FSignalFlowDashboardViewFactory::AddMissingNodeByOutputs(const FSignalFlowDashboardEntry & Entry,const TSortedMap<FSignalFlowEntryKey,TSharedPtr<FSignalFlowDashboardEntry>> & DeviceData,TSet<FSignalFlowEntryKey> & OutEntriesMarkedToDelete)
```

AST · строки 2529–2574

```
2533 Объявляет — TArray<TSharedPtr<FSignalFlowDashboardEntry>> NextOutputs;
2534 Вызывает GetNextOutputsInGraphRecursive(Entry, DeviceData, OutEntriesMarkedToDelete, NextOutputs)
2537 Перебор — for (const TSharedPtr<FSignalFlowDashboardEntry>& NextOutputEntryInGraph : NextOutputs)
2539   Если (!NextOutputEntryInGraph.IsValid())
2541     Переходит к следующей итерации — continue;
2544   Объявляет — const FSignalFlowEntryKey OutputKey = NextOutputEntryInGraph->GetSignalFlowEntryKey();
2545   Объявляет — const TSharedPtr<ISignalFlowNode>* NextOutputEntryInGraphNode = FilteredEntries.Find(OutputKey);
2546   Если (NextOutputEntryInGraphNode == nullptr || !NextOutputEntryInGraphNode->IsValid())
2548     Переходит к следующей итерации — continue;
2551   Объявляет — const int32 NextOutputEntryInGraphTreeDepth = (*NextOutputEntryInGraphNode)->GetTreeDepth().TreeDepth;
2552   Перебор — for (const FSignalFlowEntryKey& InputKey : NextOutputEntryInGraph->Inputs)
2554     Объявляет — const TSharedPtr<FSignalFlowDashboardEntry>* InputEntry = DeviceData.Find(InputKey);
2555     Если (InputEntry == nullptr || !InputEntry->IsValid())
2557       Переходит к следующей итерации — continue;
2560     Вызывает (*NextOutputEntryInGraphNode)->FilteredInputs.AddUnique(InputKey)
2562     Объявляет — const TSharedPtr<ISignalFlowNode>* InputNode = FilteredEntries.Find(InputKey);
2563     Если (InputNode == nullptr || OutEntriesMarkedToDelete.Contains(InputKey))
2565       Объявляет — bool bResetTreeDepth = (*InputEntry)->EntryType != NextOutputEntryInGraph->EntryType;
2566       Вызывает AddFilteredInputsRecursive(DeviceData, *InputEntry, NextOutputEntryInGraph, bResetTreeDepth ? 0 : NextOutputEntryInGraphTreeDepth - 1, OutEntriesMarkedToDelete)
2568     Иначе
2568       Если (InputNode && InputNode->IsValid())
2570         Вызывает (*InputNode)->FilteredOutputs.Add(OutputKey)
```

<a id="sym-100688"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::AddMissingNodeByInputs

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SignalFlowDashboardViewFactory.cpp, строка 2576 · function

```
void UE::Audio::Insights::FSignalFlowDashboardViewFactory::AddMissingNodeByInputs(const FSignalFlowDashboardEntry & Entry,const TSortedMap<FSignalFlowEntryKey,TSharedPtr<FSignalFlowDashboardEntry>> & DeviceData,TSet<FSignalFlowEntryKey> & OutEntriesMarkedToDelete)
```

AST · строки 2576–2619

```
2580 Объявляет — TArray<TSharedPtr<FSignalFlowDashboardEntry>> NextInputs;
2581 Вызывает GetNextInputsInGraphRecursive(Entry, DeviceData, OutEntriesMarkedToDelete, NextInputs)
2584 Перебор — for (const TSharedPtr<FSignalFlowDashboardEntry>& NextInputEntryInGraph : NextInputs)
2586   Если (!NextInputEntryInGraph.IsValid())
2588     Переходит к следующей итерации — continue;
2591   Объявляет — const FSignalFlowEntryKey InputKey = NextInputEntryInGraph->GetSignalFlowEntryKey();
2592   Объявляет — const TSharedPtr<ISignalFlowNode>* NextInputEntryInGraphNode = FilteredEntries.Find(InputKey);
2593   Если (NextInputEntryInGraphNode == nullptr || !NextInputEntryInGraphNode->IsValid())
2595     Переходит к следующей итерации — continue;
2598   Объявляет — const int32 NextInputEntryInGraphTreeDepth = (*NextInputEntryInGraphNode)->GetTreeDepth().TreeDepth;
2599   Перебор — for (const auto& [OutputKey, OutputInfo] : NextInputEntryInGraph->Outputs)
2601     Объявляет — const TSharedPtr<FSignalFlowDashboardEntry>* OutputEntry = DeviceData.Find(OutputKey);
2602     Если (OutputEntry && OutputEntry->IsValid())
2604       Вызывает (*NextInputEntryInGraphNode)->FilteredOutputs.AddUnique(OutputKey)
2606       Объявляет — const TSharedPtr<ISignalFlowNode>* OutputNode = FilteredEntries.Find(OutputKey);
2607       Если ((OutputNode == nullptr || OutEntriesMarkedToDelete.Contains(OutputKey)))
2609         Объявляет — bool bResetTreeDepth = (*OutputEntry)->EntryType != NextInputEntryInGraph->EntryType;
2610         Вызывает AddFilteredOutputsRecursive(DeviceData, *OutputEntry, NextInputEntryInGraph, bResetTreeDepth ? 0 : NextInputEntryInGraphTreeDepth + 1, OutEntriesMarkedToDelete)
2612       Иначе
2612         Если (OutputNode && OutputNode->IsValid())
2614           Вызывает (*OutputNode)->FilteredInputs.AddUnique(InputKey)
```

<a id="sym-100689"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::GetNextInputsInGraphRecursive

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SignalFlowDashboardViewFactory.cpp, строка 2621 · function

```
void UE::Audio::Insights::FSignalFlowDashboardViewFactory::GetNextInputsInGraphRecursive(const FSignalFlowDashboardEntry & Entry,const TSortedMap<FSignalFlowEntryKey,TSharedPtr<FSignalFlowDashboardEntry>> & DeviceData,const TSet<FSignalFlowEntryKey> & EntriesMarkedToDelete,TArray<TSharedPtr<FSignalFlowDashboardEntry>> & OutNextInputs) const
```

AST · строки 2621–2650

```
2625 Если (!Entry.IsValid())
2627   Завершает вызов без значения
2630 Перебор — for (const FSignalFlowEntryKey& InputKey : Entry.Inputs)
2632   Если (const TSharedPtr<FSignalFlowDashboardEntry>* DeviceDataEntry = DeviceData.Find(InputKey))
2634     Если (!DeviceDataEntry->IsValid())
2636       Переходит к следующей итерации — continue;
2639     Если (EntryIsInGraph(InputKey, EntriesMarkedToDelete))
2641       Вызывает OutNextInputs.Add(*DeviceDataEntry)
2643     Иначе
2646       Вызывает GetNextInputsInGraphRecursive(**DeviceDataEntry, DeviceData, EntriesMarkedToDelete, OutNextInputs)
```

<a id="sym-100690"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::GetNextOutputsInGraphRecursive

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SignalFlowDashboardViewFactory.cpp, строка 2652 · function

```
void UE::Audio::Insights::FSignalFlowDashboardViewFactory::GetNextOutputsInGraphRecursive(const FSignalFlowDashboardEntry & Entry,const TSortedMap<FSignalFlowEntryKey,TSharedPtr<FSignalFlowDashboardEntry>> & DeviceData,const TSet<FSignalFlowEntryKey> & EntriesMarkedToDelete,TArray<TSharedPtr<FSignalFlowDashboardEntry>> & OutNextOutputs) const
```

AST · строки 2652–2676

```
2656 Перебор — for (const auto& [OutputKey, OutputData] : Entry.Outputs)
2658   Если (const TSharedPtr<FSignalFlowDashboardEntry>* DeviceDataEntry = DeviceData.Find(OutputKey))
2660     Если (!DeviceDataEntry->IsValid())
2662       Переходит к следующей итерации — continue;
2665     Если (EntryIsInGraph(OutputKey, EntriesMarkedToDelete))
2667       Вызывает OutNextOutputs.Add(*DeviceDataEntry)
2669     Иначе
2672       Вызывает GetNextOutputsInGraphRecursive(**DeviceDataEntry, DeviceData, EntriesMarkedToDelete, OutNextOutputs)
```

<a id="sym-100691"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::EntryIsInGraph

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SignalFlowDashboardViewFactory.cpp, строка 2678 · function

```
bool UE::Audio::Insights::FSignalFlowDashboardViewFactory::EntryIsInGraph(const FSignalFlowEntryKey & EntryKey,const TSet<FSignalFlowEntryKey> & EntriesMarkedToDelete) const
```

AST · строки 2678–2682

```
2681 Возвращает FilteredEntries.Contains(EntryKey) && !EntriesMarkedToDelete.Contains(EntryKey)
```

<a id="sym-100692"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::CalculateFilteredGraphDepthStructure

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SignalFlowDashboardViewFactory.cpp, строка 2684 · function

```
void UE::Audio::Insights::FSignalFlowDashboardViewFactory::CalculateFilteredGraphDepthStructure(TOptional<FSignalFlowEntryKey> & OutRootEntryKey,TArray<TreeDepthPair> & OutSortedTreeDepths) const
```

AST · строки 2684–2721

```
2686 Вызывает OutSortedTreeDepths.Reset()
2688 Объявляет — TreeDepthPair HighestTreeDepth = { ESignalFlowEntryType::InvalidLow, TNumericLimits<int32>::Lowest() };
2690 Перебор — for (auto& [Key, Node] : FilteredEntries)
2692   Если (!Node.IsValid())
2694     Переходит к следующей итерации — continue;
2697   Вызывает Node->ResetOrderID()
2699   Объявляет — const TreeDepthPair& NodeTreeDepth = Node->GetTreeDepth();
2700   Если (!OutSortedTreeDepths.Contains(NodeTreeDepth))
2702     Вызывает OutSortedTreeDepths.Add(NodeTreeDepth)
2705   Если (HighestTreeDepth < NodeTreeDepth)
2707     Записывает в OutRootEntryKey значение Key
2708     Записывает в HighestTreeDepth значение NodeTreeDepth
2712 Объявляет — auto SortByTreeDepth = [this](const TreeDepthPair& First, const TreeDepthPair& Second) { return First < Second; };
2717 Если (!OutSortedTreeDepths.IsEmpty())
2719   Вызывает OutSortedTreeDepths.Sort(SortByTreeDepth)
```

<a id="sym-100693"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::CalculateFilteredGraphDepthStructure::__anona46e49534402

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SignalFlowDashboardViewFactory.cpp, строка 2713 · function

```
UE::Audio::Insights::FSignalFlowDashboardViewFactory::CalculateFilteredGraphDepthStructure::__anona46e49534402(const TreeDepthPair& First, const TreeDepthPair& Second)
```

Лямбда AST · строки 2713–2715

```
2712 Захват лямбды — [this]
2714 Возвращает First < Second
```

<a id="sym-100694"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::CreateDummyInputs

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SignalFlowDashboardViewFactory.cpp, строка 2723 · function

```
void UE::Audio::Insights::FSignalFlowDashboardViewFactory::CreateDummyInputs(const TArray<TreeDepthPair> & TreeDepthStructure)
```

AST · строки 2723–2765

```
2725 Объявляет — TArray<TSharedPtr<ISignalFlowNode>> Nodes;
2726 Вызывает FilteredEntries.GenerateValueArray(Nodes)
2728 Перебор — for (const TSharedPtr<ISignalFlowNode>& Node : Nodes)
2730   Объявляет — const TreeDepthPair& CurrentTreeDepthPair = Node->GetTreeDepth();
2732   Перебор — for (const FSignalFlowEntryKey& InputKey : Node->FilteredInputs)
2734     Объявляет — const TSharedPtr<ISignalFlowNode>* FoundInput = FilteredEntries.Find(InputKey);
2735     Если (FoundInput && FoundInput->IsValid())
2737       Вызывает ensure((*FoundInput)->IsRealNode())
2739       Объявляет — const TSharedPtr<FSignalFlowEntryNode> FoundInputSharedPtr = StaticCastSharedPtr<FSignalFlowEntryNode>(*FoundInput);
2740       Если (!FoundInputSharedPtr.IsValid())
2742         Переходит к следующей итерации — continue;
2745       Объявляет — const TreeDepthPair& TargetTreeDepthPair = (*FoundInput)->GetTreeDepth();
2747       Объявляет — const int32 TargetTreeDepthIndex = TreeDepthStructure.IndexOfByKey(TargetTreeDepthPair);
2748       Объявляет — int32 CurrentTreeDepthIndex = TreeDepthStructure.IndexOfByKey(CurrentTreeDepthPair) - 1;
2750       Вызывает ensure(CurrentTreeDepthIndex >= TargetTreeDepthIndex)
2752       Объявляет — const FSignalFlowEntryKey ConnectionOutputKey = Node->GetEntryKey();
2753       Объявляет — TSharedPtr<ISignalFlowNode> OutputNode = Node;
2756       Цикл с условием — while (CurrentTreeDepthIndex > TargetTreeDepthIndex)
2758         Записывает в OutputNode значение CreateDummyConnectionNode(FoundInputSharedPtr, OutputNode, TreeDepthStructure[CurrentTreeDepthIndex], ConnectionOutputKey)
2760         Операция — CurrentTreeDepthIndex--
```

<a id="sym-100695"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::CreateDummyConnectionNode

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SignalFlowDashboardViewFactory.cpp, строка 2767 · function

```
TSharedPtr<FDummyConnectionNode> UE::Audio::Insights::FSignalFlowDashboardViewFactory::CreateDummyConnectionNode(const TSharedPtr<FSignalFlowEntryNode> & InputNode,const TSharedPtr<ISignalFlowNode> & OutputNode,const TreeDepthPair & TreeDepthPair,const FSignalFlowEntryKey & ConnectionOutputNodeKey)
```

AST · строки 2767–2806

```
2771 Если (!InputNode.IsValid() || !InputNode->Entry.IsValid() || !OutputNode.IsValid())
2773   Возвращает nullptr
2776 Объявляет — const FSignalFlowEntryKey InputKey = InputNode->GetEntryKey();
2777 Объявляет — const FSignalFlowEntryKey OutputKey = OutputNode->GetEntryKey();
2780 Если (!ensure(OutputNode->FilteredInputs.Contains(InputKey)))
2782   Возвращает nullptr
2787 Объявляет — const FSignalFlowEntryKey DummyConnectionEntryKey = FSignalFlowEntryKey(InputKey.DeviceID, TreeDepthPair.LayerID, HashCombine(GetTypeHash(InputKey), GetTypeHash(OutputKey), TreeDepthPair.TreeDepth));
2788 Объявляет — TSharedPtr<FDummyConnectionNode> DummyConnectionNode = MakeShared<FDummyConnectionNode>(DummyConnectionEntryKey, TreeDepthPair.TreeDepth, TreeDepthPair.LayerID, InputNode->Entry->Timestamp);
2790 Записывает в DummyConnectionNode->ConnectionOutputKey значение ConnectionOutputNodeKey
2791 Записывает в DummyConnectionNode->ConnectionInputKey значение InputKey
2794 Вызывает DummyConnectionNode->FilteredInputs.AddUnique(InputKey)
2795 Вызывает DummyConnectionNode->FilteredOutputs.AddUnique(OutputKey)
2798 Вызывает InputNode->FilteredOutputs.Remove(OutputKey)
2799 Вызывает InputNode->FilteredOutputs.AddUnique(DummyConnectionEntryKey)
2800 Записывает в OutputNode->FilteredInputs[OutputNode->FilteredInputs.IndexOfByKey(InputKey)] значение DummyConnectionEntryKey
2803 Вызывает FilteredEntries.Add(DummyConnectionEntryKey, DummyConnectionNode)
2805 Возвращает DummyConnectionNode
```

<a id="sym-100696"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::AssignNodeOrderRecursive

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SignalFlowDashboardViewFactory.cpp, строка 2808 · function

```
void UE::Audio::Insights::FSignalFlowDashboardViewFactory::AssignNodeOrderRecursive(TSharedPtr<ISignalFlowNode> OutNode,const int32 Depth,int32 & OutNodeProcessingOrder)
```

AST · строки 2808–2834

```
2815 Если (OutNode->NodeOrderIsValid())
2817   Завершает вызов без значения
2820 Вызывает OutNode->SetNodeOrderID(OutNodeProcessingOrder)
2821 Операция — OutNodeProcessingOrder++
2823 Вызывает SortNodeInputs(OutNode)
2825 Перебор — for (const FSignalFlowEntryKey InputKey : OutNode->FilteredInputs)
2827   Объявляет — const TSharedPtr<ISignalFlowNode>* FoundInput = FilteredEntries.Find(InputKey);
2829   Если (FoundInput && FoundInput->IsValid())
2831     Вызывает AssignNodeOrderRecursive(*FoundInput, Depth + 1, OutNodeProcessingOrder)
```

<a id="sym-100697"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::SortNodeInputs

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SignalFlowDashboardViewFactory.cpp, строка 2836 · function

```
void UE::Audio::Insights::FSignalFlowDashboardViewFactory::SortNodeInputs(TSharedPtr<ISignalFlowNode> Node)
```

AST · строки 2836–2900

```
2838 Если (!Node.IsValid())
2840   Завершает вызов без значения
2843 Объявляет — auto SortInput = [this](const FSignalFlowEntryKey& First, const FSignalFlowEntryKey& Second) { const TSharedPtr<ISignalFlowNode>* FirstNode = FilteredEntries.Find(First); const TSharedPtr<ISignalFlowNode>* SecondNode = FilteredEntries.Find(Second); if (FirstNode && SecondNode && FirstNode->IsValid() && SecondNode->IsValid()) { const TreeDepthPair FirstNodeTreeDepth = GetRealTreeDepthForNode((*FirstNode)); const TreeDepthPair SecondNodeTreeDepth = GetRealTreeDepthForNode((*SecondNode)); // First, sort by tree depth if (FirstNodeTreeDepth != SecondNodeTreeDepth) { return FirstNodeTreeDepth > SecondNodeTreeDepth; } // Next, try to order nodes by the minimum timestamp of their parent sound source/owner object nodes (if any exist) double FirstBranchMinTimestamp = TNumericLimits<double>::Max(); TreeDepthPair FirstBranchMinTreeDepth = FirstNodeTreeDepth; GetBranchMinTimestampAndTreeDepthRecursive((*FirstNode)->FilteredInputs, FirstBranchMinTreeDepth, FirstBranchMinTimestamp); double SecondInputTimestamp = TNumericLimits<double>::Max(); TreeDepthPair SecondBranchMinTreeDepth = SecondNodeTreeDepth; GetBranchMinTimestampAndTreeDepthRecursive((*SecondNode)->FilteredInputs, SecondBranchMinTreeDepth, SecondInputTimestamp); // Move branches that are not connected all the way up to the lowest tree depth to one side of the graph if (FirstBranchMinTreeDepth != SecondBranchMinTreeDepth) { return FirstBranchMinTreeDepth > SecondBranchMinTreeDepth; } // Sort by timestamp of the parent nodes if (!FMath::IsNearlyEqual(FirstBranchMinTimestamp, SecondInputTimestamp)) { return FirstBranchMinTimestamp > SecondInputTimestamp; } // Try timestamp of this node if (NodeIsOwnerOrSound(**FirstNode) && NodeIsOwnerOrSound(**SecondNode)) { if (!FMath::IsNearlyEqual((*FirstNode)->GetTimestamp(), (*SecondNode)->GetTimestamp())) { return (*FirstNode)->GetTimestamp() > (*SecondNode)->GetTimestamp(); } } if ((*FirstNode)->GetPreviousNodeOrderID() != (*SecondNode)->GetPreviousNodeOrderID()) { return (*FirstNode)->GetPreviousNodeOrderID() < (*SecondNode)->GetPreviousNodeOrderID(); } } // Fallback on entry IDs return First.EntryID < Second.EntryID; };
2899 Вызывает Node->FilteredInputs.Sort(SortInput)
```

<a id="sym-100698"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::SortNodeInputs::__anona46e49534502

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SignalFlowDashboardViewFactory.cpp, строка 2844 · function

```
UE::Audio::Insights::FSignalFlowDashboardViewFactory::SortNodeInputs::__anona46e49534502(const FSignalFlowEntryKey& First, const FSignalFlowEntryKey& Second)
```

Лямбда AST · строки 2844–2897

```
2843 Захват лямбды — [this]
2845 Объявляет — const TSharedPtr<ISignalFlowNode>* FirstNode = FilteredEntries.Find(First);
2846 Объявляет — const TSharedPtr<ISignalFlowNode>* SecondNode = FilteredEntries.Find(Second);
2848 Если (FirstNode && SecondNode && FirstNode->IsValid() && SecondNode->IsValid())
2850   Объявляет — const TreeDepthPair FirstNodeTreeDepth = GetRealTreeDepthForNode((*FirstNode));
2851   Объявляет — const TreeDepthPair SecondNodeTreeDepth = GetRealTreeDepthForNode((*SecondNode));
2854   Если (FirstNodeTreeDepth != SecondNodeTreeDepth)
2856     Возвращает FirstNodeTreeDepth > SecondNodeTreeDepth
2860   Объявляет — double FirstBranchMinTimestamp = TNumericLimits<double>::Max();
2861   Объявляет — TreeDepthPair FirstBranchMinTreeDepth = FirstNodeTreeDepth;
2862   Вызывает GetBranchMinTimestampAndTreeDepthRecursive((*FirstNode)->FilteredInputs, FirstBranchMinTreeDepth, FirstBranchMinTimestamp)
2864   Объявляет — double SecondInputTimestamp = TNumericLimits<double>::Max();
2865   Объявляет — TreeDepthPair SecondBranchMinTreeDepth = SecondNodeTreeDepth;
2866   Вызывает GetBranchMinTimestampAndTreeDepthRecursive((*SecondNode)->FilteredInputs, SecondBranchMinTreeDepth, SecondInputTimestamp)
2869   Если (FirstBranchMinTreeDepth != SecondBranchMinTreeDepth)
2871     Возвращает FirstBranchMinTreeDepth > SecondBranchMinTreeDepth
2875   Если (!FMath::IsNearlyEqual(FirstBranchMinTimestamp, SecondInputTimestamp))
2877     Возвращает FirstBranchMinTimestamp > SecondInputTimestamp
2881   Если (NodeIsOwnerOrSound(**FirstNode) && NodeIsOwnerOrSound(**SecondNode))
2883     Если (!FMath::IsNearlyEqual((*FirstNode)->GetTimestamp(), (*SecondNode)->GetTimestamp()))
2885       Возвращает (*FirstNode)->GetTimestamp() > (*SecondNode)->GetTimestamp()
2889   Если ((*FirstNode)->GetPreviousNodeOrderID() != (*SecondNode)->GetPreviousNodeOrderID())
2891     Возвращает (*FirstNode)->GetPreviousNodeOrderID() < (*SecondNode)->GetPreviousNodeOrderID()
2896 Возвращает First.EntryID < Second.EntryID
```

<a id="sym-100699"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::GetRealTreeDepthForNode

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SignalFlowDashboardViewFactory.cpp, строка 2902 · function

```
TreeDepthPair UE::Audio::Insights::FSignalFlowDashboardViewFactory::GetRealTreeDepthForNode(const TSharedPtr<ISignalFlowNode> & Node) const
```

AST · строки 2902–2919

```
2906 Вызывает ensure(Node.IsValid())
2908 Если (!Node->IsRealNode())
2910   Объявляет — const TSharedPtr<FDummyConnectionNode> DummyNode = StaticCastSharedPtr<FDummyConnectionNode>(Node);
2911   Объявляет — const TSharedPtr<ISignalFlowNode>* DummyInputNode = FilteredEntries.Find(DummyNode->ConnectionInputKey);
2912   Если (DummyInputNode && DummyInputNode->IsValid())
2914     Возвращает (*DummyInputNode)->GetTreeDepth()
2918 Возвращает Node->GetTreeDepth()
```

<a id="sym-100700"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::GetBranchMinTimestampAndTreeDepthRecursive

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SignalFlowDashboardViewFactory.cpp, строка 2921 · function

```
void UE::Audio::Insights::FSignalFlowDashboardViewFactory::GetBranchMinTimestampAndTreeDepthRecursive(const TArray<FSignalFlowEntryKey> & NodeKeys,TreeDepthPair & OutMinTreeDepth,double & OutMinTimestamp) const
```

AST · строки 2921–2940

```
2923 Перебор — for (const FSignalFlowEntryKey& NodeKey : NodeKeys)
2925   Объявляет — const TSharedPtr<ISignalFlowNode>* Node = FilteredEntries.Find(NodeKey);
2927   Если (Node && Node->IsValid())
2929     Записывает в OutMinTreeDepth значение FMath::Min(OutMinTreeDepth, (*Node)->GetTreeDepth())
2932     Если (NodeIsOwnerOrSound(**Node))
2934       Записывает в OutMinTimestamp значение FMath::Min((*Node)->GetTimestamp(), OutMinTimestamp)
2937     Вызывает GetBranchMinTimestampAndTreeDepthRecursive((*Node)->FilteredInputs, OutMinTreeDepth, OutMinTimestamp)
```

<a id="sym-100701"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::NodeIsOwnerOrSound

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SignalFlowDashboardViewFactory.cpp, строка 2942 · function

```
bool UE::Audio::Insights::FSignalFlowDashboardViewFactory::NodeIsOwnerOrSound(const ISignalFlowNode & Node) const
```

AST · строки 2942–2945

```
2944 Возвращает Node.GetEntryKey().EntryType == ESignalFlowEntryType::SoundSource || Node.GetEntryKey().EntryType == ESignalFlowEntryType::OwnerObject
```

<a id="sym-100702"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::FixUnassignedNodeOrders

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SignalFlowDashboardViewFactory.cpp, строка 2947 · function

```
void UE::Audio::Insights::FSignalFlowDashboardViewFactory::FixUnassignedNodeOrders()
```

AST · строки 2947–2959

```
2951 Перебор — for (auto& [Key, Node] : FilteredEntries)
2953   Если (Node.IsValid() && !Node->NodeOrderIsValid())
2956     Вызывает Node->SetNodeOrderID(TNumericLimits<int32>::Lowest())
```

<a id="sym-100703"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::SortNodeOrder

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SignalFlowDashboardViewFactory.cpp, строка 2961 · function

```
void UE::Audio::Insights::FSignalFlowDashboardViewFactory::SortNodeOrder()
```

AST · строки 2961–2988

```
2963 Объявляет — auto SortSignalNodes = [this](const TSharedPtr<ISignalFlowNode>& First, const TSharedPtr<ISignalFlowNode>& Second) { if (!First.IsValid() || !Second.IsValid()) { return false; } // Sort by the depth in the signal node tree first if (First->GetTreeDepth() != Second->GetTreeDepth()) { return First->GetTreeDepth() < Second->GetTreeDepth(); } // Rows are sorted by the order a node was processed - this groups nodes that output to the same input together where possible // Inputs were sorted inside previous step FSignalFlowDashboardViewFactory::CreateFilteredNodeGraph if (First->GetNodeOrderID() != Second->GetNodeOrderID()) { return First->GetNodeOrderID() < Second->GetNodeOrderID(); } // Fallback to timestamp return First->GetTimestamp() > Second->GetTimestamp(); };
2987 Вызывает FilteredGraphNodes.Sort(SortSignalNodes)
```

<a id="sym-100704"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::SortNodeOrder::__anona46e49534602

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SignalFlowDashboardViewFactory.cpp, строка 2964 · function

```
UE::Audio::Insights::FSignalFlowDashboardViewFactory::SortNodeOrder::__anona46e49534602(const TSharedPtr<ISignalFlowNode>& First, const TSharedPtr<ISignalFlowNode>& Second)
```

Лямбда AST · строки 2964–2985

```
2963 Захват лямбды — [this]
2965 Если (!First.IsValid() || !Second.IsValid())
2967   Возвращает false
2971 Если (First->GetTreeDepth() != Second->GetTreeDepth())
2973   Возвращает First->GetTreeDepth() < Second->GetTreeDepth()
2978 Если (First->GetNodeOrderID() != Second->GetNodeOrderID())
2980   Возвращает First->GetNodeOrderID() < Second->GetNodeOrderID()
2984 Возвращает First->GetTimestamp() > Second->GetTimestamp()
```

<a id="sym-100705"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::CalcXPositions

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SignalFlowDashboardViewFactory.cpp, строка 2990 · function

```
void UE::Audio::Insights::FSignalFlowDashboardViewFactory::CalcXPositions(const TSharedPtr<ISignalFlowNode> & GraphRootNode)
```

AST · строки 2990–3047

```
2992 Если (!GraphWidgetContents.IsValid())
2994   Завершает вызов без значения
2997 Объявляет — const EOrientation GraphOrientation = GraphWidgetContents->GetGraphOrientation();
2998 Объявляет — int32 GraphWidth = 0;
3000 Объявляет — TreeDepthPair CurrentTreeDepthPair{ ESignalFlowEntryType::InvalidMax, TNumericLimits<int32>::Max() };
3004 Объявляет — TArray<TArray<int32>> ProcessedNodeRows;
3005 Вызывает ProcessedNodeRows.Reserve(FilteredGraphNodes.Num())
3007 Объявляет — int32 RowIndex = INDEX_NONE;
3011 Цикл — for (int32 RevIndex = FilteredGraphNodes.Num() - 1; RevIndex >= 0; --RevIndex)
3013   Объявляет — TSharedPtr<ISignalFlowNode> NextNodeToProcess = FilteredGraphNodes[RevIndex];
3014   Если (!NextNodeToProcess.IsValid())
3016     Переходит к следующей итерации — continue;
3020   Если (CurrentTreeDepthPair != NextNodeToProcess->GetTreeDepth())
3022     Вызывает CalcXPositionsForRows(ProcessedNodeRows, GraphOrientation, GraphWidth)
3025     Записывает в RowIndex значение RowIndex == INDEX_NONE ? 0 : RowIndex + 1
3027     Объявляет — TArray<int32> NextRow;
3028     Вызывает NextRow.Reserve(FilteredGraphNodes.Num())
3029     Вызывает ProcessedNodeRows.Add(NextRow)
3031     Записывает в CurrentTreeDepthPair значение NextNodeToProcess->GetTreeDepth()
3034   Вызывает ensure(ProcessedNodeRows.IsValidIndex(RowIndex))
3035   Вызывает ProcessedNodeRows[RowIndex].Add(RevIndex)
3039 Вызывает CalcXPositionsForRows(ProcessedNodeRows, GraphOrientation, GraphWidth)
3042 Вызывает CompactRealNodeXPositions()
3045 Вызывает MaintainFocusedNodeXPos(GraphRootNode)
```

<a id="sym-100706"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::CalcXPositionsForRows

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SignalFlowDashboardViewFactory.cpp, строка 3049 · function

```
void UE::Audio::Insights::FSignalFlowDashboardViewFactory::CalcXPositionsForRows(const TArray<TArray<int32>> & NodeIndexRows,const EOrientation GraphOrientation,int32 & OutGraphWidth)
```

AST · строки 3049–3100

```
3051 Если (NodeIndexRows.IsEmpty())
3053   Завершает вызов без значения
3056 Объявляет — const int32 RowToProcessIndex = NodeIndexRows.Num() - 1;
3058 Объявляет — const TArray<int32>& RowToProcess = NodeIndexRows[RowToProcessIndex];
3059 Объявляет — const int32 RowToProcessNumNodes = RowToProcess.Num();
3061 Если (OutGraphWidth <= RowToProcessNumNodes)
3063   Записывает в OutGraphWidth значение RowToProcessNumNodes
3066   Вызывает PositionRowEquidistant(RowToProcess)
3069   Цикл — for (int32 PreviousRowsIndex = RowToProcessIndex - 1; PreviousRowsIndex >= 0; --PreviousRowsIndex)
3071     Объявляет — const TArray<int32> PrevRowOfIndexes = NodeIndexRows[PreviousRowsIndex];
3073     Объявляет — TArray<TSharedPtr<ISignalFlowNode>> PrevPositionedNodesInRow;
3074     Цикл — for (int32 NodeIndexInRow = 0; NodeIndexInRow < PrevRowOfIndexes.Num(); ++NodeIndexInRow)
3076       Объявляет — const TSharedPtr<ISignalFlowNode>& Node = FilteredGraphNodes[PrevRowOfIndexes[NodeIndexInRow]];
3078       Если (Node.IsValid())
3080         Вызывает CalcXPositionForNode(Node, Node->FilteredInputs, NodeIndexInRow, PrevPositionedNodesInRow)
3081         Вызывает PrevPositionedNodesInRow.Add(Node)
3086 Иначе
3089   Объявляет — TArray<TSharedPtr<ISignalFlowNode>> PrevPositionedNodesInRow;
3090   Цикл — for (int32 NodeIndexInRow = 0; NodeIndexInRow < RowToProcess.Num(); ++NodeIndexInRow)
3092     Объявляет — TSharedPtr<ISignalFlowNode>& Node = FilteredGraphNodes[RowToProcess[NodeIndexInRow]];
3093     Если (Node.IsValid())
3095       Вызывает CalcXPositionForNode(Node, Node->FilteredOutputs, NodeIndexInRow, PrevPositionedNodesInRow)
3096       Вызывает PrevPositionedNodesInRow.Add(Node)
```

<a id="sym-100707"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::CompactRealNodeXPositions

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SignalFlowDashboardViewFactory.cpp, строка 3102 · function

```
void UE::Audio::Insights::FSignalFlowDashboardViewFactory::CompactRealNodeXPositions()
```

AST · строки 3102–3182

```
3104 Объявляет — using namespace FSignalFlowDashboardViewFactoryPrivate;
3107 Объявляет — TArray<float> RealXPositions;
3108 Вызывает RealXPositions.Reserve(FilteredGraphNodes.Num())
3110 Перебор — for (const TSharedPtr<ISignalFlowNode>& Node : FilteredGraphNodes)
3112   Если (Node.IsValid() && Node->IsRealNode())
3114     Вызывает RealXPositions.Add(Node->XPos)
3118 Вызывает RealXPositions.Sort()
3121 Если (RealXPositions.Num() > 1)
3123   Объявляет — int32 WriteIndex = 0;
3124   Цикл — for (int32 ReadIndex = 1; ReadIndex < RealXPositions.Num(); ++ReadIndex)
3126     Если (RealXPositions[ReadIndex] != RealXPositions[WriteIndex])
3128       Операция — ++WriteIndex
3129       Записывает в RealXPositions[WriteIndex] значение RealXPositions[ReadIndex]
3132   Вызывает RealXPositions.SetNum(WriteIndex + 1)
3136 Если (RealXPositions.Num() < 2)
3138   Завершает вызов без значения
3142 Объявляет — const int32 NumPositions = RealXPositions.Num();
3143 Объявляет — TArray<float> CompactedPositions;
3144 Вызывает CompactedPositions.SetNum(NumPositions)
3145 Записывает в CompactedPositions[0] значение RealXPositions[0]
3147 Объявляет — bool bAnyCompaction = false;
3149 Цикл — for (int32 Index = 1; Index < NumPositions; ++Index)
3151   Объявляет — const float OriginalGap = RealXPositions[Index] - RealXPositions[Index - 1];
3152   Объявляет — const float ClampedGap = FMath::Min(OriginalGap, MaxRealNodeGap);
3153   Записывает в CompactedPositions[Index] значение CompactedPositions[Index - 1] + ClampedGap
3155   Если (OriginalGap > MaxRealNodeGap)
3157     Записывает в bAnyCompaction значение true
3162 Если (!bAnyCompaction)
3164   Завершает вызов без значения
3169 Перебор — for (const TSharedPtr<ISignalFlowNode>& Node : FilteredGraphNodes)
3171   Если (!Node.IsValid() || !Node->IsRealNode())
3173     Переходит к следующей итерации — continue;
3176   Объявляет — const int32 FoundIndex = Algo::LowerBound(RealXPositions, Node->XPos);
3177   Если (RealXPositions.IsValidIndex(FoundIndex))
3179     Записывает в Node->XPos значение CompactedPositions[FoundIndex]
```

<a id="sym-100708"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::MaintainFocusedNodeXPos

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SignalFlowDashboardViewFactory.cpp, строка 3184 · function

```
void UE::Audio::Insights::FSignalFlowDashboardViewFactory::MaintainFocusedNodeXPos(const TSharedPtr<ISignalFlowNode> & FallbackNode)
```

AST · строки 3184–3220

```
3186 Объявляет — TOptional<float> XShift;
3188 Если (XPosFocusNodeEntryKey.IsSet())
3190   Объявляет — const FSignalFlowEntryKey EntryKey = XPosFocusNodeEntryKey.GetValue();
3191   Объявляет — TSharedPtr<ISignalFlowNode>* FilterFromNode = FilteredEntries.Find(EntryKey);
3193   Если (FilterFromNode && FilterFromNode->IsValid())
3195     Записывает в XShift значение (*FilterFromNode)->XPos
3199 Если (!XShift.IsSet() && FallbackNode.IsValid())
3201   Записывает в XShift значение FallbackNode->XPos
3204 Если (!XShift.IsSet())
3206   Завершает вызов без значения
3209 Объявляет — const float XShiftValue = XShift.GetValue();
3210 Если (!FMath::IsNearlyZero(XShiftValue))
3212   Перебор — for (const TSharedPtr<ISignalFlowNode>& FilteredNode : FilteredGraphNodes)
3214     Если (FilteredNode.IsValid())
3216       Обновляет FilteredNode->XPos операцией -= с XShiftValue
```

<a id="sym-100709"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::PositionRowEquidistant

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SignalFlowDashboardViewFactory.cpp, строка 3222 · function

```
void UE::Audio::Insights::FSignalFlowDashboardViewFactory::PositionRowEquidistant(const TArray<int32> & NodeIndexRow)
```

AST · строки 3222–3237

```
3225 Объявляет — const int32 NumNodes = NodeIndexRow.Num();
3227 Цикл — for (int32 NodeIndexInRow = 0; NodeIndexInRow < NodeIndexRow.Num(); ++NodeIndexInRow)
3229   Объявляет — const TSharedPtr<ISignalFlowNode>& Node = FilteredGraphNodes[NodeIndexRow[NodeIndexInRow]];
3230   Если (!Node.IsValid())
3232     Переходит к следующей итерации — continue;
3235   Записывает в Node->XPos значение NodeIndexInRow
```

<a id="sym-100710"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::CalcXPositionForNode

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SignalFlowDashboardViewFactory.cpp, строка 3239 · function

```
void UE::Audio::Insights::FSignalFlowDashboardViewFactory::CalcXPositionForNode(const TSharedPtr<ISignalFlowNode> & Node,const TArray<FSignalFlowEntryKey> & NodesToPositionRelativeTo,const int32 NodeIndexInRow,const TArray<TSharedPtr<ISignalFlowNode>> & PrevPositionedNodesInRow)
```

AST · строки 3239–3251

```
3241 Выбор ветви — switch (GraphJustification)
3243   Ветка ESignalFlowJustification::Edge
3244     Вызывает AlignNodeTowardsEdge(Node, NodeIndexInRow)
3245     Выходит из ближайшего цикла или switch — break;
3247   Ветка ESignalFlowJustification::Center
3248     Вызывает AlignNodeTowardsCenter(Node, NodesToPositionRelativeTo, PrevPositionedNodesInRow)
3249     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-100711"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::AlignNodeTowardsEdge

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SignalFlowDashboardViewFactory.cpp, строка 3253 · function

```
void UE::Audio::Insights::FSignalFlowDashboardViewFactory::AlignNodeTowardsEdge(const TSharedPtr<ISignalFlowNode> & Node,const int32 NodeIndexInRow)
```

AST · строки 3253–3259

```
3255 Если (Node.IsValid())
3257   Записывает в Node->XPos значение NodeIndexInRow
```

<a id="sym-100712"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::AlignNodeTowardsCenter

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SignalFlowDashboardViewFactory.cpp, строка 3261 · function

```
void UE::Audio::Insights::FSignalFlowDashboardViewFactory::AlignNodeTowardsCenter(const TSharedPtr<ISignalFlowNode> & Node,const TArray<FSignalFlowEntryKey> & NodesToPositionRelativeTo,const TArray<TSharedPtr<ISignalFlowNode>> & PrevPositionedNodesInRow)
```

AST · строки 3261–3318

```
3263 Если (!Node.IsValid())
3265   Завершает вызов без значения
3268 Если (NodesToPositionRelativeTo.IsEmpty())
3272   Если (PrevPositionedNodesInRow.IsEmpty() || !PrevPositionedNodesInRow.Last().IsValid())
3274     Записывает в Node->XPos значение 0.0f
3276   Иначе
3278     Записывает в Node->XPos значение PrevPositionedNodesInRow.Last()->XPos + 1.0f
3281 Иначе
3284   Объявляет — float TotalXPositions = 0.0f;
3285   Цикл — for (int32 AligningNodeIndex = 0; AligningNodeIndex < NodesToPositionRelativeTo.Num(); ++AligningNodeIndex)
3287     Объявляет — TSharedPtr<ISignalFlowNode>* AliningNode = FilteredEntries.Find(NodesToPositionRelativeTo[AligningNodeIndex]);
3288     Если (AliningNode && AliningNode->IsValid())
3290       Обновляет TotalXPositions операцией += с (*AliningNode)->XPos
3295   Объявляет — const float AverageXPosition = FMath::Floor((TotalXPositions / NodesToPositionRelativeTo.Num()) * 2.0f) * 0.5f;
3296   Записывает в Node->XPos значение AverageXPosition
3301   Объявляет — float ShiftXPosition = AverageXPosition - 1.0f;
3302   Цикл — for (int32 RevIndex = PrevPositionedNodesInRow.Num() - 1; RevIndex >= 0; --RevIndex)
3304     Объявляет — const TSharedPtr<ISignalFlowNode> PrevNode = PrevPositionedNodesInRow[RevIndex];
3305     Если (PrevNode.IsValid() && PrevNode->XPos > ShiftXPosition)
3307       Записывает в PrevNode->XPos значение ShiftXPosition
3308       Обновляет ShiftXPosition операцией -= с 1.0f
3310     Иначе
3313       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-100713"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::OnReadEditorSettings

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SignalFlowDashboardViewFactory.cpp, строка 3321 · function

```
void UE::Audio::Insights::FSignalFlowDashboardViewFactory::OnReadEditorSettings(const FSignalFlowSettings & InSettings)
```

AST · строки 3321–3363

```
3323 Объявляет — using namespace FSignalFlowDashboardViewFactoryPrivate;
3324 Объявляет — using namespace SSignalFlowGraphStyle;
3326 Если (GraphWidgetContents.IsValid())
3328   Объявляет — const bool bGraphIsHorizontal = GraphWidgetContents->GetGraphOrientation() == EOrientation::Orient_Horizontal;
3329   Если (InSettings.bHorizontalFlow != bGraphIsHorizontal)
3331     Вызывает GraphWidgetContents->ToggleOrientation()
3334   Вызывает GraphWidgetContents->SetWireAnimationSettings(InSettings.WireSplineAmplitudePowerFactor, InSettings.WireSplineMaxThicknessScalar)
3337 Записывает в GraphWidthRatio значение FMath::Clamp(InSettings.GraphWidthRatio, MinGraphWidthRatio, MaxGraphWidthRatio)
3339 Если (MainSplitter.IsValid())
3341   Вызывает MainSplitter->SlotAt(MainSplitterSelectionPanelSlotIndex).SetSizeValue(1.0f - GraphWidthRatio)
3342   Вызывает MainSplitter->SlotAt(MainSplitterGraphSectionSlotIndex).SetSizeValue(GraphWidthRatio)
3345 Записывает в bPauseGraphOnSelect значение InSettings.bPauseGraphOnSelect
3346 Записывает в GraphJustification значение InSettings.GraphJustification
3347 Записывает в bShowNodeDetails значение InSettings.bShowNodeDetails
3348 Записывает в NodeDetailFilters значение InSettings.NodeDetailFilters
3349 Записывает в bDisplayAmpPeakInDb значение InSettings.AmplitudeDisplayMode == EAudioAmplitudeDisplayMode::Decibels
3350 Записывает в bAnimateWires значение InSettings.bAnimateWires
3351 Записывает в LargeNodePadding значение FMath::Clamp(InSettings.LargeNodePadding, MinNodePadding, MaxNodePadding)
3352 Записывает в SmallNodePadding значение FMath::Clamp(InSettings.SmallNodePadding, MinNodePadding, MaxNodePadding)
3354 Объявляет — const TSharedPtr<FSignalFlowTraceProvider> Provider = FindProvider<FSignalFlowTraceProvider>();
3355 Если (Provider.IsValid())
3357   Вызывает Provider->SetConnectionWiresAreAnimated(bAnimateWires)
3360 Записывает в ActiveEntryMenuExpansionSettings значение InSettings.ActiveEntryMenuExpansionSettings
3362 Вызывает ApplyAllCategorySlotSizes()
```

<a id="sym-100714"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::OnWriteEditorSettings

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SignalFlowDashboardViewFactory.cpp, строка 3365 · function

```
void UE::Audio::Insights::FSignalFlowDashboardViewFactory::OnWriteEditorSettings(FSignalFlowSettings & OutSettings)
```

AST · строки 3365–3412

```
3367 Если (GraphWidgetContents.IsValid())
3369   Объявляет — const bool bGraphIsHorizontal = GraphWidgetContents->GetGraphOrientation() == EOrientation::Orient_Horizontal;
3370   Записывает в OutSettings.bHorizontalFlow значение bGraphIsHorizontal
3373 Если (CategorySplitter.IsValid())
3375   Если (ActiveEntryMenuExpansionSettings.bShowActiveOwnerObjects)
3377     Записывает в ActiveEntryMenuExpansionSettings.OwnerObjectsSlotSize значение CategorySplitter->SlotAt(static_cast<int32>(ESignalFlowEntryType::OwnerObject)).GetSizeValue()
3380   Если (ActiveEntryMenuExpansionSettings.bShowActiveSources)
3382     Записывает в ActiveEntryMenuExpansionSettings.SourcesSlotSize значение CategorySplitter->SlotAt(static_cast<int32>(ESignalFlowEntryType::SoundSource)).GetSizeValue()
3385   Если (ActiveEntryMenuExpansionSettings.bShowActiveBuses)
3387     Записывает в ActiveEntryMenuExpansionSettings.BusesSlotSize значение CategorySplitter->SlotAt(static_cast<int32>(ESignalFlowEntryType::AudioBus)).GetSizeValue()
3390   Если (ActiveEntryMenuExpansionSettings.bShowActiveSubmixes)
3392     Записывает в ActiveEntryMenuExpansionSettings.SubmixesSlotSize значение CategorySplitter->SlotAt(static_cast<int32>(ESignalFlowEntryType::Submix)).GetSizeValue()
3396 Записывает в OutSettings.GraphJustification значение GraphJustification
3397 Записывает в OutSettings.bShowNodeDetails значение bShowNodeDetails
3398 Записывает в OutSettings.bPauseGraphOnSelect значение bPauseGraphOnSelect
3399 Записывает в OutSettings.NodeDetailFilters значение NodeDetailFilters
3400 Записывает в OutSettings.ActiveEntryMenuExpansionSettings значение ActiveEntryMenuExpansionSettings
3401 Записывает в OutSettings.AmplitudeDisplayMode значение bDisplayAmpPeakInDb ? EAudioAmplitudeDisplayMode::Decibels : EAudioAmplitudeDisplayMode::Linear
3402 Записывает в OutSettings.bAnimateWires значение bAnimateWires
3403 Записывает в OutSettings.GraphWidthRatio значение GraphWidthRatio
3404 Записывает в OutSettings.LargeNodePadding значение LargeNodePadding
3405 Записывает в OutSettings.SmallNodePadding значение SmallNodePadding
3407 Объявляет — const TSharedPtr<FSignalFlowTraceProvider> Provider = FindProvider<FSignalFlowTraceProvider>();
3408 Если (Provider.IsValid())
3410   Вызывает Provider->SetConnectionWiresAreAnimated(bAnimateWires)
```

<a id="sym-100715"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::OnConstructContextMenu

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SignalFlowDashboardViewFactory.cpp, строка 3414 · function

```
TSharedPtr<SWidget> UE::Audio::Insights::FSignalFlowDashboardViewFactory::OnConstructContextMenu()
```

Возвращает результат AssetContextMenuHelper.ContructContextMenuOptions без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3414–3417

```
3416 Возвращает AssetContextMenuHelper.ContructContextMenuOptions()
```

<a id="sym-100716"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::IsReadingTraceFile

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SignalFlowDashboardViewFactory.cpp, строка 3421 · function

```
bool UE::Audio::Insights::FSignalFlowDashboardViewFactory::IsReadingTraceFile() const
```

AST · строки 3421–3427

```
3423 Объявляет — FAudioInsightsModule& AudioInsightsModule = FAudioInsightsModule::GetChecked();
3424 Объявляет — const TSharedPtr<const FAudioInsightsComponent> AudioInsightsComponent = AudioInsightsModule.GetAudioInsightsComponent();
3425 Объявляет — const bool bIsReadingTraceFile = AudioInsightsComponent.IsValid() && !AudioInsightsComponent->GetIsLiveSession();
3426 Возвращает bIsReadingTraceFile
```

<a id="sym-100717"></a>

## UE::Audio::Insights::FSignalFlowEntryNode::GetEntryKey

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SignalFlowNodes.cpp, строка 8 · function

```
FSignalFlowEntryKey UE::Audio::Insights::FSignalFlowEntryNode::GetEntryKey() const
```

AST · строки 8–12

```
10 Вызывает ensure(Entry.IsValid())
11 Возвращает Entry.IsValid() ? Entry->GetSignalFlowEntryKey() : FSignalFlowEntryKey()
```

<a id="sym-100718"></a>

## UE::Audio::Insights::ISignalFlowNode::ResetOrderID

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SignalFlowNodes.cpp, строка 14 · function

```
void UE::Audio::Insights::ISignalFlowNode::ResetOrderID()
```

AST · строки 14–18

```
16 Записывает в PreviousNodeOrderID значение NodeOrderID
17 Записывает в NodeOrderID значение INVALID_NODE_ORDER_ID
```

<a id="sym-100719"></a>

## UE::Audio::Insights::FSoundDashboardViewFactoryPrivate::CastEntry

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 32 · function

```
const FSoundDashboardEntry & UE::Audio::Insights::FSoundDashboardViewFactoryPrivate::CastEntry(const IDashboardDataTreeViewEntry & InData)
```

Границы Ctags · строки 32–35

```
34 Возвращает static_cast<const FSoundDashboardEntry&>(InData)
```

<a id="sym-100720"></a>

## UE::Audio::Insights::FSoundDashboardViewFactoryPrivate::CastEntry

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 37 · function

```
FSoundDashboardEntry & UE::Audio::Insights::FSoundDashboardViewFactoryPrivate::CastEntry(IDashboardDataTreeViewEntry & InData)
```

Границы Ctags · строки 37–40

```
39 Возвращает static_cast<FSoundDashboardEntry&>(InData)
```

<a id="sym-100721"></a>

## UE::Audio::Insights::FSoundDashboardViewFactoryPrivate::OnDefaultPlotRangesChanged

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 42 · function

```
void UE::Audio::Insights::FSoundDashboardViewFactoryPrivate::OnDefaultPlotRangesChanged(bool bRequestWriteSettings=true)
```

AST · строки 42–50

```
44 Ветка препроцессора — #if WITH_EDITOR
45   Если (bRequestWriteSettings)
47     Вызывает FSoundDashboardSettings::OnRequestWriteSettings.Broadcast()
```

<a id="sym-100722"></a>

## UE::Audio::Insights::FSoundDashboardViewFactoryPrivate::SetFilteredVisibility

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 52 · function

```
bool UE::Audio::Insights::FSoundDashboardViewFactoryPrivate::SetFilteredVisibility(IDashboardDataTreeViewEntry & InEntry,const FString & InFilterString)
```

AST · строки 52–79

```
54 Объявляет — FSoundDashboardEntry& SoundEntry = FSoundDashboardViewFactoryPrivate::CastEntry(InEntry);
56 Объявляет — bool bEntryMatchesTextFilter = SoundEntry.GetDisplayNameStr().Contains(InFilterString);
58 Если (bEntryMatchesTextFilter)
60   Записывает в SoundEntry.bIsVisible значение true
62 Иначе
64   Объявляет — bool bChildMatchesTextFilter = false;
66   Перебор — for (const TSharedPtr<IDashboardDataTreeViewEntry>& SoundEntryChild : SoundEntry.Children)
68     Если (SoundEntryChild.IsValid() && SetFilteredVisibility(*SoundEntryChild, InFilterString))
70       Записывает в bChildMatchesTextFilter значение true
71       Выходит из ближайшего цикла или switch — break;
75   Записывает в SoundEntry.bIsVisible значение bChildMatchesTextFilter
78 Возвращает SoundEntry.bIsVisible
```

<a id="sym-100723"></a>

## UE::Audio::Insights::FSoundDashboardViewFactoryPrivate::ResetVisibility

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 81 · function

```
void UE::Audio::Insights::FSoundDashboardViewFactoryPrivate::ResetVisibility(IDashboardDataTreeViewEntry & InEntry)
```

AST · строки 81–94

```
83 Объявляет — FSoundDashboardEntry& SoundEntry = FSoundDashboardViewFactoryPrivate::CastEntry(InEntry);
85 Записывает в SoundEntry.bIsVisible значение true
87 Перебор — for (const TSharedPtr<IDashboardDataTreeViewEntry>& SoundEntryChild : SoundEntry.Children)
89   Если (SoundEntryChild.IsValid())
91     Вызывает ResetVisibility(*SoundEntryChild)
```

<a id="sym-100724"></a>

## UE::Audio::Insights::FSoundDashboardViewFactoryPrivate::IsCategoryItem

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 96 · function

```
bool UE::Audio::Insights::FSoundDashboardViewFactoryPrivate::IsCategoryItem(const IDashboardDataTreeViewEntry & InEntry)
```

AST · строки 96–100

```
98 Объявляет — const FSoundDashboardEntry& SoundEntry = CastEntry(InEntry);
99 Возвращает SoundEntry.bIsCategory
```

<a id="sym-100725"></a>

## UE::Audio::Insights::FSoundDashboardViewFactoryPrivate::IsVisible

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 102 · function

```
bool UE::Audio::Insights::FSoundDashboardViewFactoryPrivate::IsVisible(const IDashboardDataTreeViewEntry & InEntry,const bool bShowRecentlyStoppedSounds)
```

AST · строки 102–107

```
104 Объявляет — const FSoundDashboardEntry& SoundEntry = CastEntry(InEntry);
106 Возвращает SoundEntry.bIsVisible && ((bShowRecentlyStoppedSounds || SoundEntry.TimeoutTimestamp == INVALID_TIMEOUT) || SoundEntry.bForceKeepEntryAlive)
```

<a id="sym-100726"></a>

## UE::Audio::Insights::FSoundDashboardViewFactoryPrivate::GetIconColor

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 109 · function

```
FSlateColor UE::Audio::Insights::FSoundDashboardViewFactoryPrivate::GetIconColor(const TSharedPtr<IDashboardDataTreeViewEntry> & InEntry)
```

AST · строки 109–137

```
111 Объявляет — const FSoundDashboardEntry& SoundDashboardEntry = FSoundDashboardViewFactoryPrivate::CastEntry(*InEntry);
113 Выбор ветви — switch (SoundDashboardEntry.EntryType)
115   Ветка ESoundDashboardEntryType::MetaSound
116     Возвращает FSlateColor(FSlateStyle::Get().GetColor("SoundDashboard.MetaSoundColor"))
118   Ветка ESoundDashboardEntryType::SoundCue
119     Возвращает FSlateColor(FSlateStyle::Get().GetColor("SoundDashboard.SoundCueColor"))
121   Ветка ESoundDashboardEntryType::ProceduralSource
122     Возвращает FSlateColor(FSlateStyle::Get().GetColor("SoundDashboard.ProceduralSourceColor"))
124   Ветка ESoundDashboardEntryType::SoundWave
125     Возвращает FSlateColor(FSlateStyle::Get().GetColor("SoundDashboard.SoundWaveColor"))
127   Ветка ESoundDashboardEntryType::SoundCueTemplate
128     Возвращает FSlateColor(FSlateStyle::Get().GetColor("SoundDashboard.SoundCueTemplateColor"))
130   Ветка ESoundDashboardEntryType::Pinned
131     Возвращает FSlateColor(FSlateStyle::Get().GetColor("SoundDashboard.PinnedColor"))
133   Ветка ESoundDashboardEntryType::None
134   Ветка default
135     Возвращает FSlateColor(FColor::White)
```

<a id="sym-100727"></a>

## UE::Audio::Insights::FSoundDashboardViewFactoryPrivate::RefreshInitExpandStateRecursive

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 139 · function

```
void UE::Audio::Insights::FSoundDashboardViewFactoryPrivate::RefreshInitExpandStateRecursive(FSoundDashboardEntry & SoundEntry)
```

AST · строки 139–150

```
141 Записывает в SoundEntry.bHasSetInitExpansion значение false
143 Перебор — for (TSharedPtr<IDashboardDataTreeViewEntry>& ChildEntry : SoundEntry.Children)
145   Если (ChildEntry.IsValid())
147     Вызывает RefreshInitExpandStateRecursive(CastEntry(*ChildEntry))
```

<a id="sym-100728"></a>

## UE::Audio::Insights::FSoundDashboardViewFactoryPrivate::EntryCanHaveChildren

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 152 · function

```
bool UE::Audio::Insights::FSoundDashboardViewFactoryPrivate::EntryCanHaveChildren(const TSharedRef<IDashboardDataTreeViewEntry> & InEntry)
```

AST · строки 152–159

```
154 Объявляет — const FSoundDashboardEntry& SoundEntry = FSoundDashboardViewFactoryPrivate::CastEntry(*InEntry);
156 Объявляет — const bool bIsSoundCueType = SoundEntry.EntryType == ESoundDashboardEntryType::SoundCue || SoundEntry.EntryType == ESoundDashboardEntryType::SoundCueTemplate;
158 Возвращает IsCategoryItem(*InEntry) || bIsSoundCueType
```

<a id="sym-100729"></a>

## UE::Audio::Insights::FSoundDashboardViewFactoryPrivate::IsDescendant

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 161 · function

```
bool UE::Audio::Insights::FSoundDashboardViewFactoryPrivate::IsDescendant(const TSharedPtr<IDashboardDataTreeViewEntry> & InEntry,const TSharedPtr<IDashboardDataTreeViewEntry> & InChildCandidate)
```

AST · строки 161–175

```
163 Если (InEntry.IsValid() && EntryCanHaveChildren(InEntry.ToSharedRef()))
165   Перебор — for (const TSharedPtr<IDashboardDataTreeViewEntry>& ChildEntry : InEntry->Children)
167     Если (ChildEntry == InChildCandidate || IsDescendant(ChildEntry, InChildCandidate))
169       Возвращает true
174 Возвращает false
```

<a id="sym-100730"></a>

## UE::Audio::Insights::FSoundDashboardViewFactoryPrivate::HasPinEntryType

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 177 · function

```
bool UE::Audio::Insights::FSoundDashboardViewFactoryPrivate::HasPinEntryType(const IDashboardDataTreeViewEntry & InEntry,const FSoundDashboardEntry::EPinnedEntryType PinnedEntryType)
```

AST · строки 177–181

```
179 Объявляет — const FSoundDashboardEntry& SoundEntry = CastEntry(InEntry);
180 Возвращает SoundEntry.PinnedEntryType == PinnedEntryType
```

<a id="sym-100731"></a>

## UE::Audio::Insights::FSoundDashboardViewFactoryPrivate::GetNumChildrenWithoutPinEntryType

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 183 · function

```
int32 UE::Audio::Insights::FSoundDashboardViewFactoryPrivate::GetNumChildrenWithoutPinEntryType(const IDashboardDataTreeViewEntry & InEntry,const FSoundDashboardEntry::EPinnedEntryType ExcludedPinnedEntryType,const bool bShowRecentlyStoppedSounds)
```

AST · строки 183–200

```
185 Объявляет — int32 NumChildrenWithoutType = 0;
186 Перебор — for (const TSharedPtr<IDashboardDataTreeViewEntry>& Child : InEntry.Children)
188   Если (!Child.IsValid())
190     Переходит к следующей итерации — continue;
193   Если (!HasPinEntryType(*Child, ExcludedPinnedEntryType) && IsVisible(*Child, bShowRecentlyStoppedSounds))
195     Операция — ++NumChildrenWithoutType
199 Возвращает NumChildrenWithoutType
```

<a id="sym-100732"></a>

## UE::Audio::Insights::FSoundDashboardViewFactoryPrivate::CountNumChildren

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 202 · function

```
int32 UE::Audio::Insights::FSoundDashboardViewFactoryPrivate::CountNumChildren(const IDashboardDataTreeViewEntry & InEntry,const bool bShowRecentlyStoppedSounds,const bool bIncludeTimingOutSounds=false)
```

AST · строки 202–233

```
204 Объявляет — const uint32 TotalNumChildren = Algo::Accumulate(InEntry.Children, 0, [bShowRecentlyStoppedSounds, bIncludeTimingOutSounds](uint32 Accum, TSharedPtr<IDashboardDataTreeViewEntry> InChild) { if (InChild.IsValid()) { const FSoundDashboardEntry& SoundDashboardEntry = FSoundDashboardViewFactoryPrivate::CastEntry(*InChild); if (bIncludeTimingOutSounds || SoundDashboardEntry.TimeoutTimestamp == INVALID_TIMEOUT) { if (HasPinEntryType(*InChild, FSoundDashboardEntry::EPinnedEntryType::HiddenOriginalEntry) || !SoundDashboardEntry.bIsVisible) { return Accum; } const int32 NumNestedChildren = GetNumChildrenWithoutPinEntryType(*InChild, FSoundDashboardEntry::EPinnedEntryType::HiddenOriginalEntry, bShowRecentlyStoppedSounds); if (NumNestedChildren > 0) { return Accum + NumNestedChildren; } return SoundDashboardEntry.bIsCategory ? Accum : Accum + 1; } } return Accum; });
232 Возвращает TotalNumChildren
```

<a id="sym-100733"></a>

## UE::Audio::Insights::FSoundDashboardViewFactoryPrivate::CountNumChildren::__anonbc6d63260102

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 206 · function

```
UE::Audio::Insights::FSoundDashboardViewFactoryPrivate::CountNumChildren::__anonbc6d63260102(uint32 Accum, TSharedPtr<IDashboardDataTreeViewEntry> InChild)
```

Лямбда AST · строки 206–230

```
205 Захват лямбды — [bShowRecentlyStoppedSounds, bIncludeTimingOutSounds]
207 Если (InChild.IsValid())
209   Объявляет — const FSoundDashboardEntry& SoundDashboardEntry = FSoundDashboardViewFactoryPrivate::CastEntry(*InChild);
211   Если (bIncludeTimingOutSounds || SoundDashboardEntry.TimeoutTimestamp == INVALID_TIMEOUT)
213     Если (HasPinEntryType(*InChild, FSoundDashboardEntry::EPinnedEntryType::HiddenOriginalEntry) || !SoundDashboardEntry.bIsVisible)
215       Возвращает Accum
218     Объявляет — const int32 NumNestedChildren = GetNumChildrenWithoutPinEntryType(*InChild, FSoundDashboardEntry::EPinnedEntryType::HiddenOriginalEntry, bShowRecentlyStoppedSounds);
220     Если (NumNestedChildren > 0)
222       Возвращает Accum + NumNestedChildren
225     Возвращает SoundDashboardEntry.bIsCategory ? Accum : Accum + 1
229 Возвращает Accum
```

<a id="sym-100734"></a>

## UE::Audio::Insights::FSoundDashboardViewFactoryPrivate::ClampMaxTimeoutRecursive

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 235 · function

```
void UE::Audio::Insights::FSoundDashboardViewFactoryPrivate::ClampMaxTimeoutRecursive(const TSharedPtr<IDashboardDataTreeViewEntry> & Entry,const double NewTimeOutTimestamp)
```

AST · строки 235–254

```
237 Если (!Entry.IsValid())
239   Завершает вызов без значения
242 Объявляет — FSoundDashboardEntry& SoundEntry = CastEntry(*Entry);
245 Если (SoundEntry.TimeoutTimestamp != INVALID_TIMEOUT && SoundEntry.TimeoutTimestamp > NewTimeOutTimestamp)
247   Записывает в SoundEntry.TimeoutTimestamp значение NewTimeOutTimestamp
250 Перебор — for (const TSharedPtr<IDashboardDataTreeViewEntry>& Child : Entry->Children)
252   Вызывает ClampMaxTimeoutRecursive(Child, NewTimeOutTimestamp)
```

<a id="sym-100735"></a>

## UE::Audio::Insights::FSoundDashboardViewFactoryPrivate::SetMuteSolo

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 257 · function

```
void UE::Audio::Insights::FSoundDashboardViewFactoryPrivate::SetMuteSolo(const IDashboardDataTreeViewEntry & InEntry,const EMuteSoloMode InMuteSoloMode,const bool bInOnOff)
```

AST · строки 257–300

```
259 Ветка препроцессора — #if ENABLE_AUDIO_DEBUG
260   Если (FAudioDeviceManager* AudioDeviceManager = FAudioDeviceManager::Get())
262     Объявляет — ::Audio::FAudioDebugger& AudioDebugger = AudioDeviceManager->GetDebugger();
264     Объявляет — const FSoundDashboardEntry& SoundEntry = FSoundDashboardViewFactoryPrivate::CastEntry(InEntry);
267     Если (SoundEntry.PinnedEntryType == FSoundDashboardEntry::EPinnedEntryType::HiddenOriginalEntry)
269       Завершает вызов без значения
272     Объявляет — const bool bIsSoundCueType = SoundEntry.EntryType == ESoundDashboardEntryType::SoundCue || SoundEntry.EntryType == ESoundDashboardEntryType::SoundCueTemplate;
274     Если (!bIsSoundCueType)
276       Выбор ветви — switch (InMuteSoloMode)
278         Ветка EMuteSoloMode::Mute
279           Вызывает AudioDebugger.SetMuteSoundWave(SoundEntry.GetDisplayFName(), bInOnOff)
280           Выходит из ближайшего цикла или switch — break;
282         Ветка EMuteSoloMode::Solo
283           Вызывает AudioDebugger.SetSoloSoundWave(SoundEntry.GetDisplayFName(), bInOnOff)
284           Выходит из ближайшего цикла или switch — break;
286         Ветка default
287           Выходит из ближайшего цикла или switch — break;
291     Перебор — for (const TSharedPtr<IDashboardDataTreeViewEntry>& SoundEntryChild : SoundEntry.Children)
293       Если (SoundEntryChild.IsValid())
295         Вызывает SetMuteSolo(*SoundEntryChild, InMuteSoloMode, bInOnOff)
```

<a id="sym-100736"></a>

## UE::Audio::Insights::FSoundDashboardViewFactoryPrivate::ToggleMuteSolo

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 302 · function

```
void UE::Audio::Insights::FSoundDashboardViewFactoryPrivate::ToggleMuteSolo(const IDashboardDataTreeViewEntry & InEntry,const EMuteSoloMode InMuteSoloMode)
```

AST · строки 302–339

```
304 Ветка препроцессора — #if ENABLE_AUDIO_DEBUG
305   Если (FAudioDeviceManager* AudioDeviceManager = FAudioDeviceManager::Get())
307     Объявляет — ::Audio::FAudioDebugger& AudioDebugger = AudioDeviceManager->GetDebugger();
309     Объявляет — const FSoundDashboardEntry& SoundEntry = FSoundDashboardViewFactoryPrivate::CastEntry(InEntry);
311     Объявляет — const bool bIsSoundCueType = SoundEntry.EntryType == ESoundDashboardEntryType::SoundCue || SoundEntry.EntryType == ESoundDashboardEntryType::SoundCueTemplate;
313     Если (!bIsSoundCueType)
315       Выбор ветви — switch (InMuteSoloMode)
317         Ветка EMuteSoloMode::Mute
318           Вызывает AudioDebugger.ToggleMuteSoundWave(SoundEntry.GetDisplayFName())
319           Выходит из ближайшего цикла или switch — break;
321         Ветка EMuteSoloMode::Solo
322           Вызывает AudioDebugger.ToggleSoloSoundWave(SoundEntry.GetDisplayFName())
323           Выходит из ближайшего цикла или switch — break;
325         Ветка default
326           Выходит из ближайшего цикла или switch — break;
330     Перебор — for (const TSharedPtr<IDashboardDataTreeViewEntry>& SoundEntryChild : SoundEntry.Children)
332       Если (SoundEntryChild.IsValid())
334         Вызывает ToggleMuteSolo(*SoundEntryChild, InMuteSoloMode)
```

<a id="sym-100737"></a>

## UE::Audio::Insights::FSoundDashboardViewFactoryPrivate::IsMuteSolo

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 342 · function

```
bool UE::Audio::Insights::FSoundDashboardViewFactoryPrivate::IsMuteSolo(::Audio::FAudioDebugger & InAudioDebugger,const IDashboardDataTreeViewEntry & InEntry,const bool bInCheckChildren,const EMuteSoloMode InMuteSoloMode)
```

AST · строки 342–406

```
344 Объявляет — const FSoundDashboardEntry& SoundEntry = FSoundDashboardViewFactoryPrivate::CastEntry(InEntry);
347 Если (SoundEntry.PinnedEntryType == FSoundDashboardEntry::EPinnedEntryType::HiddenOriginalEntry)
349   Возвращает true
352 Объявляет — const bool bIsSoundCueType = SoundEntry.EntryType == ESoundDashboardEntryType::SoundCue || SoundEntry.EntryType == ESoundDashboardEntryType::SoundCueTemplate;
354 Если (!bIsSoundCueType && !SoundEntry.bIsCategory)
356   Объявляет — bool bIsMuted = false;
357   Объявляет — bool bIsSoloed = false;
358   Объявляет — FString Reason;
359   Вызывает InAudioDebugger.QuerySoloMuteSoundWave(SoundEntry.GetDisplayNameStr(), bIsSoloed, bIsMuted, Reason)
361   Выбор ветви — switch (InMuteSoloMode)
363     Ветка EMuteSoloMode::Mute
365       Если (bIsMuted)
367         Возвращает true
370       Выходит из ближайшего цикла или switch — break;
373     Ветка EMuteSoloMode::Solo
375       Если (bIsSoloed)
377         Возвращает true
380       Выходит из ближайшего цикла или switch — break;
383     Ветка default
384       Выходит из ближайшего цикла или switch — break;
388 Если (bInCheckChildren)
390   Объявляет — uint32 NumChildrenMuteSolo = 0;
392   Перебор — for (const TSharedPtr<IDashboardDataTreeViewEntry>& SoundEntryChild : SoundEntry.Children)
394     Если (SoundEntryChild.IsValid() && IsMuteSolo(InAudioDebugger, *SoundEntryChild, true /*bInCheckChildren*/, InMuteSoloMode))
396       Операция — ++NumChildrenMuteSolo
400   Объявляет — const bool bAllChildrenMuteSolo = !SoundEntry.Children.IsEmpty() && NumChildrenMuteSolo == SoundEntry.Children.Num();
402   Возвращает bAllChildrenMuteSolo
405 Возвращает false
```

<a id="sym-100738"></a>

## UE::Audio::Insights::FSoundDashboardViewFactoryPrivate::ClearMutesAndSolos

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 409 · function

```
void UE::Audio::Insights::FSoundDashboardViewFactoryPrivate::ClearMutesAndSolos()
```

AST · строки 409–417

```
411 Ветка препроцессора — #if ENABLE_AUDIO_DEBUG
412   Если (FAudioDeviceManager* AudioDeviceManager = FAudioDeviceManager::Get())
414     Вызывает AudioDeviceManager->GetDebugger().ClearMutesAndSolos()
```

<a id="sym-100739"></a>

## UE::Audio::Insights::FPinnedSoundEntryWrapperPrivate::CanBeDeleted

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 503 · function

```
bool UE::Audio::Insights::FPinnedSoundEntryWrapperPrivate::CanBeDeleted(const TSharedPtr<FPinnedSoundEntryWrapper> & Entry)
```

AST · строки 503–508

```
505 Объявляет — using namespace FSoundDashboardViewFactoryPrivate;
507 Возвращает !Entry->EntryIsValid() || (IsCategoryItem(*Entry->GetPinnedSectionEntry()) && Entry->PinnedWrapperChildren.IsEmpty())
```

<a id="sym-100740"></a>

## UE::Audio::Insights::FPinnedSoundEntryWrapperPrivate::CopyDataToPinnedEntry

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 510 · function

```
void UE::Audio::Insights::FPinnedSoundEntryWrapperPrivate::CopyDataToPinnedEntry(FSoundDashboardEntry & PinnedEntry,const FSoundDashboardEntry & OriginalEntry)
```

AST · строки 510–525

```
513 Записывает в PinnedEntry.TimeoutTimestamp значение OriginalEntry.TimeoutTimestamp
514 Записывает в PinnedEntry.bIsVisible значение OriginalEntry.bIsVisible
516 Записывает в PinnedEntry.PriorityDataPoint значение OriginalEntry.PriorityDataPoint
517 Записывает в PinnedEntry.DistanceDataPoint значение OriginalEntry.DistanceDataPoint
518 Записывает в PinnedEntry.DistanceAttenuationDataPoint значение OriginalEntry.DistanceAttenuationDataPoint
519 Записывает в PinnedEntry.LPFFreqDataPoint значение OriginalEntry.LPFFreqDataPoint
520 Записывает в PinnedEntry.HPFFreqDataPoint значение OriginalEntry.HPFFreqDataPoint
521 Записывает в PinnedEntry.AmplitudeDataPoint значение OriginalEntry.AmplitudeDataPoint
522 Записывает в PinnedEntry.VolumeDataPoint значение OriginalEntry.VolumeDataPoint
523 Записывает в PinnedEntry.PitchDataPoint значение OriginalEntry.PitchDataPoint
524 Записывает в PinnedEntry.RelativeRenderCostDataPoint значение OriginalEntry.RelativeRenderCostDataPoint
```

<a id="sym-100741"></a>

## UE::Audio::Insights::FPinnedSoundEntryWrapper::FPinnedSoundEntryWrapper

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 530 · function

```
UE::Audio::Insights::FPinnedSoundEntryWrapper::FPinnedSoundEntryWrapper(const TSharedPtr<IDashboardDataTreeViewEntry> & OriginalEntry)
```

AST · строки 530–551

```
531 Инициализирует — : OriginalDataEntry(OriginalEntry)
533 Если (!OriginalEntry.IsValid())
535   Завершает вызов без значения
540 Записывает в PinnedSectionEntry значение MakeShared<FSoundDashboardEntry>(FSoundDashboardViewFactoryPrivate::CastEntry(*OriginalEntry))
541 Вызывает PinnedSectionEntry->Children.Empty()
543 Объявляет — FSoundDashboardEntry& PinnedSectionSoundEntry = FSoundDashboardViewFactoryPrivate::CastEntry(*PinnedSectionEntry);
544 Записывает в PinnedSectionSoundEntry.PinnedEntryType значение FSoundDashboardEntry::EPinnedEntryType::PinnedCopy
545 Записывает в PinnedSectionSoundEntry.bIsVisible значение true
547 Перебор — for (const TSharedPtr<IDashboardDataTreeViewEntry>& Child : OriginalEntry->Children)
549   Вызывает AddChildEntry(Child.ToSharedRef())
```

<a id="sym-100742"></a>

## UE::Audio::Insights::FPinnedSoundEntryWrapper::AddChildEntry

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 553 · function

```
TSharedPtr<FPinnedSoundEntryWrapper> UE::Audio::Insights::FPinnedSoundEntryWrapper::AddChildEntry(const TSharedPtr<IDashboardDataTreeViewEntry> Child)
```

AST · строки 553–563

```
555 Объявляет — TSharedPtr<FPinnedSoundEntryWrapper> NewChild = MakeShared<FPinnedSoundEntryWrapper>(Child);
557 Объявляет — FSoundDashboardEntry& NewChildSound = FSoundDashboardViewFactoryPrivate::CastEntry(*NewChild->GetPinnedSectionEntry());
559 Вызывает PinnedWrapperChildren.Add(NewChild)
560 Вызывает PinnedSectionEntry->Children.Add(NewChild->GetPinnedSectionEntry())
562 Возвращает NewChild
```

<a id="sym-100743"></a>

## UE::Audio::Insights::FPinnedSoundEntryWrapper::UpdateParams

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 565 · function

```
void UE::Audio::Insights::FPinnedSoundEntryWrapper::UpdateParams()
```

AST · строки 565–589

```
568 Если (!EntryIsValid())
570   Вызывает OriginalDataEntry.Reset()
571   Вызывает PinnedSectionEntry.Reset()
573   Завершает вызов без значения
577 Если (OriginalDataEntry.IsValid())
579   Объявляет — FSoundDashboardEntry& Pinned = FSoundDashboardViewFactoryPrivate::CastEntry(*PinnedSectionEntry);
580   Объявляет — const FSoundDashboardEntry& Original = FSoundDashboardViewFactoryPrivate::CastEntry(*OriginalDataEntry.Pin());
582   Вызывает FPinnedSoundEntryWrapperPrivate::CopyDataToPinnedEntry(Pinned, Original)
585 Перебор — for (const TSharedPtr<FPinnedSoundEntryWrapper>& Child : PinnedWrapperChildren)
587   Вызывает Child->UpdateParams()
```

<a id="sym-100744"></a>

## UE::Audio::Insights::FPinnedSoundEntryWrapper::CleanUp

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 591 · function

```
void UE::Audio::Insights::FPinnedSoundEntryWrapper::CleanUp()
```

AST · строки 591–643

```
593 Объявляет — using namespace FSoundDashboardViewFactoryPrivate;
600 Объявляет — bool bCanBeRecovered = false;
601 Если (!IsCategoryItem(*PinnedSectionEntry) && OriginalDataEntry.IsValid())
603   Объявляет — const FSoundDashboardEntry& OriginalSoundEntry = FSoundDashboardViewFactoryPrivate::CastEntry(*OriginalDataEntry.Pin());
606   Записывает в bCanBeRecovered значение OriginalSoundEntry.PinnedEntryType == FSoundDashboardEntry::EPinnedEntryType::HiddenOriginalEntry && OriginalSoundEntry.TimeoutTimestamp == INVALID_TIMEOUT && OriginalSoundEntry.Children.Num() > 0
611 Объявляет — bool bRecreateAfterClean = false;
612 Цикл — for (int Index = PinnedWrapperChildren.Num() - 1; Index >= 0; --Index)
614   Объявляет — const TSharedPtr<FPinnedSoundEntryWrapper> Child = PinnedWrapperChildren[Index];
615   Если (FPinnedSoundEntryWrapperPrivate::CanBeDeleted(Child))
617     Если (bCanBeRecovered)
620       Вызывает PinnedSectionEntry->Children.Empty()
621       Вызывает PinnedWrapperChildren.Empty()
622       Записывает в bRecreateAfterClean значение true
623       Выходит из ближайшего цикла или switch — break;
626     Объявляет — TSharedPtr<IDashboardDataTreeViewEntry> DataEntry = Child->GetPinnedSectionEntry();
627     Вызывает PinnedSectionEntry->Children.Remove(DataEntry)
628     Вызывает PinnedWrapperChildren.Remove(Child)
630   Иначе
632     Вызывает Child->CleanUp()
636 Если (bRecreateAfterClean)
638   Перебор — for (const TSharedPtr<IDashboardDataTreeViewEntry>& Child : OriginalDataEntry.Pin()->Children)
640     Вызывает AddChildEntry(Child)
```

<a id="sym-100745"></a>

## UE::Audio::Insights::FPinnedSoundEntryWrapper::MarkToDelete

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 645 · function

```
void UE::Audio::Insights::FPinnedSoundEntryWrapper::MarkToDelete()
```

Передаёт управление OriginalDataEntry.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 645–648

```
647 Вызывает OriginalDataEntry.Reset()
```

<a id="sym-100746"></a>

## UE::Audio::Insights::FPinnedSoundEntryWrapper::EntryIsValid

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 650 · function

```
bool UE::Audio::Insights::FPinnedSoundEntryWrapper::EntryIsValid() const
```

AST · строки 650–653

```
652 Возвращает PinnedSectionEntry.IsValid() && (OriginalDataEntry.IsValid() || FSoundDashboardViewFactoryPrivate::IsCategoryItem(*PinnedSectionEntry))
```

<a id="sym-100747"></a>

## UE::Audio::Insights::FPinnedSoundEntryWrapper::FindOriginalEntryInChildren

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 655 · function

```
TSharedPtr<IDashboardDataTreeViewEntry> UE::Audio::Insights::FPinnedSoundEntryWrapper::FindOriginalEntryInChildren(const TSharedPtr<IDashboardDataTreeViewEntry> & PinnedEntry)
```

AST · строки 655–676

```
657 Если (!PinnedEntry.IsValid())
659   Возвращает nullptr
662 Если (GetPinnedSectionEntry() == PinnedEntry)
664   Возвращает GetOriginalDataEntry()
667 Перебор — for (const TSharedPtr<FPinnedSoundEntryWrapper>& ChildPinnedEntryWrapper : PinnedWrapperChildren)
669   Объявляет — TSharedPtr<IDashboardDataTreeViewEntry> FoundEntry = ChildPinnedEntryWrapper->FindOriginalEntryInChildren(PinnedEntry);
670   Если (FoundEntry.IsValid())
672     Возвращает FoundEntry
675 Возвращает nullptr
```

<a id="sym-100748"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::FSoundDashboardViewFactory

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 680 · function

```
UE::Audio::Insights::FSoundDashboardViewFactory::FSoundDashboardViewFactory()
```

AST · строки 680–702

```
682 Объявляет — FTraceModule& AudioInsightsTraceModule = static_cast<FTraceModule&>(FAudioInsightsModule::GetChecked().GetTraceModule());
684 Объявляет — const TSharedPtr<FSoundTraceProvider> SoundsTraceProvider = MakeShared<FSoundTraceProvider>();
685 Вызывает SoundsTraceProvider->OnProcessPlotData.AddRaw(this, &FSoundDashboardViewFactory::ProcessPlotData)
687 Вызывает AudioInsightsTraceModule.AddTraceProvider(SoundsTraceProvider)
689 Записывает в Providers значение TArray<TSharedPtr<FTraceProviderBase>> { SoundsTraceProvider }
694 Вызывает FSoundDashboardCommands::Register()
696 Вызывает BindCommands()
698 Ветка препроцессора — #if WITH_EDITOR
699   Вызывает FSoundDashboardSettings::OnReadSettings.AddRaw(this, &FSoundDashboardViewFactory::OnReadEditorSettings)
700   Вызывает FSoundDashboardSettings::OnWriteSettings.AddRaw(this, &FSoundDashboardViewFactory::OnWriteEditorSettings)
```

<a id="sym-100749"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::~FSoundDashboardViewFactory

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 704 · function

```
UE::Audio::Insights::FSoundDashboardViewFactory::~FSoundDashboardViewFactory()
```

AST · строки 704–718

```
706 Объявляет — const TSharedPtr<FSoundTraceProvider> Provider = FindProvider<FSoundTraceProvider>();
707 Если (Provider.IsValid())
709   Вызывает Provider->OnProcessPlotData.RemoveAll(this)
712 Вызывает FSoundDashboardCommands::Unregister()
714 Ветка препроцессора — #if WITH_EDITOR
715   Вызывает FSoundDashboardSettings::OnReadSettings.RemoveAll(this)
716   Вызывает FSoundDashboardSettings::OnWriteSettings.RemoveAll(this)
```

<a id="sym-100750"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::GetName

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 720 · function

```
FName UE::Audio::Insights::FSoundDashboardViewFactory::GetName() const
```

AST · строки 720–723

```
722 Возвращает "Sounds"
```

<a id="sym-100751"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::GetDisplayName

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 725 · function

```
FText UE::Audio::Insights::FSoundDashboardViewFactory::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "AudioDashboard_Sounds_DisplayName", "Sounds". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 725–728

```
727 Возвращает LOCTEXT("AudioDashboard_Sounds_DisplayName", "Sounds")
```

<a id="sym-100752"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::GetIcon

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 730 · function

```
FSlateIcon UE::Audio::Insights::FSoundDashboardViewFactory::GetIcon() const
```

AST · строки 730–733

```
732 Возвращает FSlateStyle::Get().CreateIcon("AudioInsights.Icon.SoundDashboard.Tab")
```

<a id="sym-100753"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::GetDefaultTabStack

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 735 · function

```
EDefaultDashboardTabStack UE::Audio::Insights::FSoundDashboardViewFactory::GetDefaultTabStack() const
```

AST · строки 735–738

```
737 Возвращает EDefaultDashboardTabStack::Analysis
```

<a id="sym-100754"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::BindCommands

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 740 · function

```
void UE::Audio::Insights::FSoundDashboardViewFactory::BindCommands()
```

AST · строки 740–788

```
742 Записывает в CommandList значение MakeShared<FUICommandList>()
744 Объявляет — const FSoundDashboardCommands& Commands = FSoundDashboardCommands::Get();
746 Вызывает CommandList->MapAction(Commands.GetPinCommand(), FExecuteAction::CreateRaw(this, &FSoundDashboardViewFactory::PinSound))
747 Вызывает CommandList->MapAction(Commands.GetUnpinCommand(), FExecuteAction::CreateRaw(this, &FSoundDashboardViewFactory::UnpinSound))
748 Ветка препроцессора — #if WITH_EDITOR
749   Вызывает CommandList->MapAction(Commands.GetBrowseCommand(), FExecuteAction::CreateRaw(this, &FSoundDashboardViewFactory::BrowseSoundAsset), FCanExecuteAction::CreateRaw(this, &FSoundDashboardViewFactory::SelectedItemsIncludesAnAsset))
750   Вызывает CommandList->MapAction(Commands.GetEditCommand(), FExecuteAction::CreateRaw(this, &FSoundDashboardViewFactory::OpenSoundAsset), FCanExecuteAction::CreateRaw(this, &FSoundDashboardViewFactory::SelectedItemsIncludesAnAsset))
753 Вызывает CommandList->MapAction( Commands.GetViewFullTreeCommand(), FExecuteAction::CreateLambda([this]() { ChangeTreeViewingMode(ESoundDashboardTreeViewingOptions::FullTree); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([this]() { return TreeViewingMode == ESoundDashboardTreeViewingOptions::FullTree; }))
759 Вызывает CommandList->MapAction( Commands.GetViewActiveSoundsCommand(), FExecuteAction::CreateLambda([this]() { ChangeTreeViewingMode(ESoundDashboardTreeViewingOptions::ActiveSounds); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([this]() { return TreeViewingMode == ESoundDashboardTreeViewingOptions::ActiveSounds; }))
765 Вызывает CommandList->MapAction( Commands.GetViewFlatList(), FExecuteAction::CreateLambda([this]() { ChangeTreeViewingMode(ESoundDashboardTreeViewingOptions::FlatList); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([this]() { return TreeViewingMode == ESoundDashboardTreeViewingOptions::FlatList; }))
771 Вызывает CommandList->MapAction( Commands.GetAutoExpandCategoriesCommand(), FExecuteAction::CreateLambda([this]() { ChangeAutoExpandMode(ESoundDashboardAutoExpandOptions::Categories); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([this]() { return AutoExpandMode == ESoundDashboardAutoExpandOptions::Categories; }))
777 Вызывает CommandList->MapAction( Commands.GetAutoExpandEverythingCommand(), FExecuteAction::CreateLambda([this]() { ChangeAutoExpandMode(ESoundDashboardAutoExpandOptions::Everything); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([this]() { return AutoExpandMode == ESoundDashboardAutoExpandOptions::Everything; }))
783 Вызывает CommandList->MapAction( Commands.GetAutoExpandNothingCommand(), FExecuteAction::CreateLambda([this]() { ChangeAutoExpandMode(ESoundDashboardAutoExpandOptions::Nothing); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([this]() { return AutoExpandMode == ESoundDashboardAutoExpandOptions::Nothing; }))
```

<a id="sym-100755"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::BindCommands::__anonbc6d63260202

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 755 · function

```
UE::Audio::Insights::FSoundDashboardViewFactory::BindCommands::__anonbc6d63260202()
```

Лямбда AST · строки 755–755

```
755 Захват лямбды — [this]
755 Вызывает ChangeTreeViewingMode(ESoundDashboardTreeViewingOptions::FullTree)
```

<a id="sym-100756"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::BindCommands::__anonbc6d63260302

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 757 · function

```
UE::Audio::Insights::FSoundDashboardViewFactory::BindCommands::__anonbc6d63260302()
```

Лямбда AST · строки 757–757

```
757 Захват лямбды — [this]
757 Возвращает TreeViewingMode == ESoundDashboardTreeViewingOptions::FullTree
```

<a id="sym-100757"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::BindCommands::__anonbc6d63260402

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 761 · function

```
UE::Audio::Insights::FSoundDashboardViewFactory::BindCommands::__anonbc6d63260402()
```

Лямбда AST · строки 761–761

```
761 Захват лямбды — [this]
761 Вызывает ChangeTreeViewingMode(ESoundDashboardTreeViewingOptions::ActiveSounds)
```

<a id="sym-100758"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::BindCommands::__anonbc6d63260502

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 763 · function

```
UE::Audio::Insights::FSoundDashboardViewFactory::BindCommands::__anonbc6d63260502()
```

Лямбда AST · строки 763–763

```
763 Захват лямбды — [this]
763 Возвращает TreeViewingMode == ESoundDashboardTreeViewingOptions::ActiveSounds
```

<a id="sym-100759"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::BindCommands::__anonbc6d63260602

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 767 · function

```
UE::Audio::Insights::FSoundDashboardViewFactory::BindCommands::__anonbc6d63260602()
```

Лямбда AST · строки 767–767

```
767 Захват лямбды — [this]
767 Вызывает ChangeTreeViewingMode(ESoundDashboardTreeViewingOptions::FlatList)
```

<a id="sym-100760"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::BindCommands::__anonbc6d63260702

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 769 · function

```
UE::Audio::Insights::FSoundDashboardViewFactory::BindCommands::__anonbc6d63260702()
```

Лямбда AST · строки 769–769

```
769 Захват лямбды — [this]
769 Возвращает TreeViewingMode == ESoundDashboardTreeViewingOptions::FlatList
```

<a id="sym-100761"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::BindCommands::__anonbc6d63260802

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 773 · function

```
UE::Audio::Insights::FSoundDashboardViewFactory::BindCommands::__anonbc6d63260802()
```

Лямбда AST · строки 773–773

```
773 Захват лямбды — [this]
773 Вызывает ChangeAutoExpandMode(ESoundDashboardAutoExpandOptions::Categories)
```

<a id="sym-100762"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::BindCommands::__anonbc6d63260902

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 775 · function

```
UE::Audio::Insights::FSoundDashboardViewFactory::BindCommands::__anonbc6d63260902()
```

Лямбда AST · строки 775–775

```
775 Захват лямбды — [this]
775 Возвращает AutoExpandMode == ESoundDashboardAutoExpandOptions::Categories
```

<a id="sym-100763"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::BindCommands::__anonbc6d63260a02

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 779 · function

```
UE::Audio::Insights::FSoundDashboardViewFactory::BindCommands::__anonbc6d63260a02()
```

Лямбда AST · строки 779–779

```
779 Захват лямбды — [this]
779 Вызывает ChangeAutoExpandMode(ESoundDashboardAutoExpandOptions::Everything)
```

<a id="sym-100764"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::BindCommands::__anonbc6d63260b02

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 781 · function

```
UE::Audio::Insights::FSoundDashboardViewFactory::BindCommands::__anonbc6d63260b02()
```

Лямбда AST · строки 781–781

```
781 Захват лямбды — [this]
781 Возвращает AutoExpandMode == ESoundDashboardAutoExpandOptions::Everything
```

<a id="sym-100765"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::BindCommands::__anonbc6d63260c02

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 785 · function

```
UE::Audio::Insights::FSoundDashboardViewFactory::BindCommands::__anonbc6d63260c02()
```

Лямбда AST · строки 785–785

```
785 Захват лямбды — [this]
785 Вызывает ChangeAutoExpandMode(ESoundDashboardAutoExpandOptions::Nothing)
```

<a id="sym-100766"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::BindCommands::__anonbc6d63260d02

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 787 · function

```
UE::Audio::Insights::FSoundDashboardViewFactory::BindCommands::__anonbc6d63260d02()
```

Лямбда AST · строки 787–787

```
787 Захват лямбды — [this]
787 Возвращает AutoExpandMode == ESoundDashboardAutoExpandOptions::Nothing
```

<a id="sym-100767"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::MakeMuteSoloWidget

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 791 · function

```
TSharedRef<SWidget> UE::Audio::Insights::FSoundDashboardViewFactory::MakeMuteSoloWidget()
```

AST · строки 791–890

```
793 Объявляет — using namespace FSoundDashboardViewFactoryPrivate;
795 Объявляет — const bool bIsNotFilteredMuteOrSolo = !(bIsMuteFilteredMode || bIsSoloFilteredMode);
796 Объявляет — TFunction<FSlateColor()> MuteColorFunc = [this]() { return bIsMuteFilteredMode ? FSlateColor(FColor::Green) : FSlateColor::UseForeground(); };
797 Объявляет — TFunction<FText()> MuteTextFunc = [bNotMuteSolo = bIsNotFilteredMuteOrSolo, &FilteredList = FilteredEntriesListView]() { return FilteredList.IsValid() && bNotMuteSolo && FilteredList->GetNumItemsSelected() > 0 ? LOCTEXT("SoundDashboard_MuteButtonTextSelect", "Mute Selected") : LOCTEXT("SoundDashboard_MuteButtonTextFilter", "Mute by Text"); };
803 Объявляет — TFunction<FSlateColor()> SoloColorFunc = [this]() { return bIsSoloFilteredMode ? FSlateColor(FColor::Green) : FSlateColor::UseForeground(); };
804 Объявляет — TFunction<FText()> SoloTextFunc = [bNotMuteSolo = bIsNotFilteredMuteOrSolo, &FilteredList = FilteredEntriesListView]() { return FilteredList.IsValid() && bNotMuteSolo && FilteredList->GetNumItemsSelected() > 0 ? LOCTEXT("SoundDashboard_SoloButtonTextSelect", "Solo Selected") : LOCTEXT("SoundDashboard_SoloButtonTextFilter", "Solo by Text"); };
811 Возвращает SNew(SHorizontalBox) // Mute button + SHorizontalBox::Slot() .AutoWidth() .Padding(8.0f, 6.0f) [ SNew(SButton) .ButtonStyle(&FAppStyle::Get().GetWidgetStyle<FButtonStyle>("SimpleButton")) .ToolTipText(LOCTEXT("SoundDashboard_MuteTooltipText", "Toggles the mute state of the selected items.")) .OnClicked_Lambda([this]() { if (FilteredEntriesListView.IsValid()) { if (FilteredEntriesListView->GetNumItemsSelected() > 0 && !bIsMuteFilteredMode) { ToggleMuteSoloEntries(FilteredEntriesListView->GetSelectedItems(), EMuteSoloMode::Mute); } else { bIsMuteFilteredMode = !bIsMuteFilteredMode; MuteSoloFilteredEntries(); } } return FReply::Handled(); }) [ FSlateStyle::Get().CreateToggleButtonContent("AudioInsights.Icon.SoundDashboard.Mute", "SmallButtonText", MuteColorFunc, MuteTextFunc) ] ] // Solo button + SHorizontalBox::Slot() .AutoWidth() .Padding(8.0f, 6.0f) [ SNew(SButton) .ButtonStyle(&FAppStyle::Get().GetWidgetStyle<FButtonStyle>("SimpleButton")) .ToolTipText(LOCTEXT("SoundDashboard_SoloTooltipText", "Toggles the solo state of the selected items.")) .OnClicked_Lambda([this]() { if (FilteredEntriesListView.IsValid()) { if (FilteredEntriesListView->GetNumItemsSelected() > 0 && !bIsSoloFilteredMode) { ToggleMuteSoloEntries(FilteredEntriesListView->GetSelectedItems(), EMuteSoloMode::Solo); } else { bIsSoloFilteredMode = !bIsSoloFilteredMode; MuteSoloFilteredEntries(); } } return FReply::Handled(); }) [ FSlateStyle::Get().CreateToggleButtonContent("AudioInsights.Icon.SoundDashboard.Solo", "SmallButtonText", SoloColorFunc, SoloTextFunc) ] ] // Clear Mutes/Solos button + SHorizontalBox::Slot() .AutoWidth() .Padding(8.0f, 6.0f) [ SNew(SButton) .ButtonStyle(&FAppStyle::Get().GetWidgetStyle<FButtonStyle>("SimpleButton")) .ToolTipText(LOCTEXT("SoundsDashboard_ClearMutesAndSolosTooltipText", "Clears all assigned mute/solo states.")) .OnClicked_Lambda([this]() { ClearMutesAndSolos(); bIsMuteFilteredMode = false; bIsSoloFilteredMode = false; return FReply::Handled(); }) [ FSlateStyle::Get().FSlateStyle::Get().CreateButtonContentWidget("AudioInsights.Icon.SoundDashboard.Reset", LOCTEXT("SoundsDashboard_ClearMutesAndSolosButtonText", "Clear All Mutes/Solos"), "SmallButtonText") ] ]
```

<a id="sym-100768"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::MakeMuteSoloWidget::__anonbc6d63260e02

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 796 · function

```
UE::Audio::Insights::FSoundDashboardViewFactory::MakeMuteSoloWidget::__anonbc6d63260e02()
```

Лямбда AST · строки 796–796

```
796 Захват лямбды — [this]
796 Возвращает bIsMuteFilteredMode ? FSlateColor(FColor::Green) : FSlateColor::UseForeground()
```

<a id="sym-100769"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::MakeMuteSoloWidget::__anonbc6d63260f02

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 798 · function

```
UE::Audio::Insights::FSoundDashboardViewFactory::MakeMuteSoloWidget::__anonbc6d63260f02()
```

Лямбда AST · строки 798–802

```
797 Захват лямбды — [bNotMuteSolo = bIsNotFilteredMuteOrSolo, &FilteredList = FilteredEntriesListView]
799 Возвращает FilteredList.IsValid() && bNotMuteSolo && FilteredList->GetNumItemsSelected() > 0 ? LOCTEXT("SoundDashboard_MuteButtonTextSelect", "Mute Selected") : LOCTEXT("SoundDashboard_MuteButtonTextFilter", "Mute by Text")
```

<a id="sym-100770"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::MakeMuteSoloWidget::__anonbc6d63261002

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 803 · function

```
UE::Audio::Insights::FSoundDashboardViewFactory::MakeMuteSoloWidget::__anonbc6d63261002()
```

Лямбда AST · строки 803–803

```
803 Захват лямбды — [this]
803 Возвращает bIsSoloFilteredMode ? FSlateColor(FColor::Green) : FSlateColor::UseForeground()
```

<a id="sym-100771"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::MakeMuteSoloWidget::__anonbc6d63261102

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 805 · function

```
UE::Audio::Insights::FSoundDashboardViewFactory::MakeMuteSoloWidget::__anonbc6d63261102()
```

Лямбда AST · строки 805–809

```
804 Захват лямбды — [bNotMuteSolo = bIsNotFilteredMuteOrSolo, &FilteredList = FilteredEntriesListView]
806 Возвращает FilteredList.IsValid() && bNotMuteSolo && FilteredList->GetNumItemsSelected() > 0 ? LOCTEXT("SoundDashboard_SoloButtonTextSelect", "Solo Selected") : LOCTEXT("SoundDashboard_SoloButtonTextFilter", "Solo by Text")
```

<a id="sym-100772"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::MakeMuteSoloWidget::__anonbc6d63261202

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 821 · function

```
UE::Audio::Insights::FSoundDashboardViewFactory::MakeMuteSoloWidget::__anonbc6d63261202()
```

Лямбда AST · строки 821–836

```
820 Захват лямбды — [this]
822 Если (FilteredEntriesListView.IsValid())
824   Если (FilteredEntriesListView->GetNumItemsSelected() > 0 && !bIsMuteFilteredMode)
826     Вызывает ToggleMuteSoloEntries(FilteredEntriesListView->GetSelectedItems(), EMuteSoloMode::Mute)
828   Иначе
830     Записывает в bIsMuteFilteredMode значение !bIsMuteFilteredMode
831     Вызывает MuteSoloFilteredEntries()
835 Возвращает FReply::Handled()
```

<a id="sym-100773"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::MakeMuteSoloWidget::__anonbc6d63261302

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 850 · function

```
UE::Audio::Insights::FSoundDashboardViewFactory::MakeMuteSoloWidget::__anonbc6d63261302()
```

Лямбда AST · строки 850–865

```
849 Захват лямбды — [this]
851 Если (FilteredEntriesListView.IsValid())
853   Если (FilteredEntriesListView->GetNumItemsSelected() > 0 && !bIsSoloFilteredMode)
855     Вызывает ToggleMuteSoloEntries(FilteredEntriesListView->GetSelectedItems(), EMuteSoloMode::Solo)
857   Иначе
859     Записывает в bIsSoloFilteredMode значение !bIsSoloFilteredMode
860     Вызывает MuteSoloFilteredEntries()
864 Возвращает FReply::Handled()
```

<a id="sym-100774"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::MakeMuteSoloWidget::__anonbc6d63261402

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 879 · function

```
UE::Audio::Insights::FSoundDashboardViewFactory::MakeMuteSoloWidget::__anonbc6d63261402()
```

Лямбда AST · строки 879–885

```
878 Захват лямбды — [this]
880 Вызывает ClearMutesAndSolos()
881 Записывает в bIsMuteFilteredMode значение false
882 Записывает в bIsSoloFilteredMode значение false
884 Возвращает FReply::Handled()
```

<a id="sym-100775"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::GetFilterBarWidget

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 893 · function

```
TSharedPtr<SWidget> UE::Audio::Insights::FSoundDashboardViewFactory::GetFilterBarWidget()
```

AST · строки 893–987

```
895 Объявляет — using namespace FSoundDashboardViewFactoryPrivate;
897 Если (!SoundsFilterBar.IsValid())
899   Объявляет — const TSharedPtr<FFilterCategory> FilterCategory = MakeShared<FFilterCategory>(FiltersName, FiltersTooltip);
901   Объявляет — TArray<TSharedRef<FFilterBase<ESoundDashboardFilterFlags>>> Filters{ MakeShared<FSoundDashboardFilter>( ESoundDashboardFilterFlags::MetaSound, "MetaSound", MetaSoundCategoryName, "AudioInsights.Icon.SoundDashboard.MetaSound", FText::GetEmpty(), FSlateStyle::Get().GetColor("SoundDashboard.MetaSoundColor"), FilterCategory), MakeShared<FSoundDashboardFilter>( ESoundDashboardFilterFlags::SoundCue, "SoundCue", SoundCueCategoryName, "AudioInsights.Icon.SoundDashboard.SoundCue", FText::GetEmpty(), FSlateStyle::Get().GetColor("SoundDashboard.SoundCueColor"), FilterCategory), MakeShared<FSoundDashboardFilter>( ESoundDashboardFilterFlags::ProceduralSource, "ProceduralSource", ProceduralSourceCategoryName, "AudioInsights.Icon.SoundDashboard.ProceduralSource", FText::GetEmpty(), FSlateStyle::Get().GetColor("SoundDashboard.ProceduralSourceColor"), FilterCategory), MakeShared<FSoundDashboardFilter>( ESoundDashboardFilterFlags::SoundWave, "SoundWave", SoundWaveCategoryName, "AudioInsights.Icon.SoundDashboard.SoundWave", FText::GetEmpty(), FSlateStyle::Get().GetColor("SoundDashboard.SoundWaveColor"), FilterCategory), MakeShared<FSoundDashboardFilter>( ESoundDashboardFilterFlags::SoundCueTemplate, "SoundCueTemplate", SoundCueTemplateCategoryName, "AudioInsights.Icon.SoundDashboard.SoundCue", FText::GetEmpty(), FSlateStyle::Get().GetColor("SoundDashboard.SoundCueTemplateColor"), FilterCategory), MakeShared<FSoundDashboardFilter>( ESoundDashboardFilterFlags::Pinned, "Pinned", PinnedCategoryName, "AudioInsights.Icon.SoundDashboard.Pin", FText::GetEmpty(), FSlateStyle::Get().GetColor("SoundDashboard.PinnedColor"), FilterCategory) };
957   Вызывает SAssignNew(SoundsFilterBar, SAudioFilterBar<ESoundDashboardFilterFlags>) .CustomFilters(Filters) .OnFilterChanged_Lambda([this, Filters]() { auto GetActiveFilterFlags = [&Filters]() { ESoundDashboardFilterFlags ActiveFilterFlags = ESoundDashboardFilterFlags::None; for (const TSharedRef<FFilterBase<ESoundDashboardFilterFlags>>& Filter : Filters) { TSharedRef<FSoundDashboardFilter> SoundDashboardFilter = StaticCastSharedRef<FSoundDashboardFilter>(Filter); if (SoundDashboardFilter->IsActive()) { ActiveFilterFlags |= SoundDashboardFilter->GetFlags(); } } // By default, if there are no active filters selected it means that all filters are enabled return ActiveFilterFlags != ESoundDashboardFilterFlags::None ? ActiveFilterFlags : AllFilterFlags; }; SelectedFilterFlags = GetActiveFilterFlags(); bIsPinnedCategoryFilterEnabled = EnumHasAnyFlags(SelectedFilterFlags, ESoundDashboardFilterFlags::Pinned); UpdateFilterReason = EProcessReason::FilterUpdated; })
986 Возвращает SoundsFilterBar
```

<a id="sym-100776"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::GetFilterBarWidget::__anonbc6d63261502

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 960 · function

```
UE::Audio::Insights::FSoundDashboardViewFactory::GetFilterBarWidget::__anonbc6d63261502()
```

Лямбда AST · строки 960–983

```
959 Захват лямбды — [this, Filters]
961 Объявляет — auto GetActiveFilterFlags = [&Filters]() { ESoundDashboardFilterFlags ActiveFilterFlags = ESoundDashboardFilterFlags::None; for (const TSharedRef<FFilterBase<ESoundDashboardFilterFlags>>& Filter : Filters) { TSharedRef<FSoundDashboardFilter> SoundDashboardFilter = StaticCastSharedRef<FSoundDashboardFilter>(Filter); if (SoundDashboardFilter->IsActive()) { ActiveFilterFlags |= SoundDashboardFilter->GetFlags(); } } // By default, if there are no active filters selected it means that all filters are enabled return ActiveFilterFlags != ESoundDashboardFilterFlags::None ? ActiveFilterFlags : AllFilterFlags; };
979 Записывает в SelectedFilterFlags значение GetActiveFilterFlags()
980 Записывает в bIsPinnedCategoryFilterEnabled значение EnumHasAnyFlags(SelectedFilterFlags, ESoundDashboardFilterFlags::Pinned)
982 Записывает в UpdateFilterReason значение EProcessReason::FilterUpdated
```

<a id="sym-100777"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::GetFilterBarWidget::__anonbc6d63261502::__anonbc6d63261602

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 962 · function

```
UE::Audio::Insights::FSoundDashboardViewFactory::GetFilterBarWidget::__anonbc6d63261502::__anonbc6d63261602()
```

Лямбда AST · строки 962–977

```
961 Захват лямбды — [&Filters]
963 Объявляет — ESoundDashboardFilterFlags ActiveFilterFlags = ESoundDashboardFilterFlags::None;
965 Перебор — for (const TSharedRef<FFilterBase<ESoundDashboardFilterFlags>>& Filter : Filters)
967   Объявляет — TSharedRef<FSoundDashboardFilter> SoundDashboardFilter = StaticCastSharedRef<FSoundDashboardFilter>(Filter);
969   Если (SoundDashboardFilter->IsActive())
971     Обновляет ActiveFilterFlags операцией |= с SoundDashboardFilter->GetFlags()
976 Возвращает ActiveFilterFlags != ESoundDashboardFilterFlags::None ? ActiveFilterFlags : AllFilterFlags
```

<a id="sym-100778"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::GetFilterBarButtonWidget

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 989 · function

```
TSharedPtr<SWidget> UE::Audio::Insights::FSoundDashboardViewFactory::GetFilterBarButtonWidget()
```

AST · строки 989–1002

```
991 Если (!SoundsFilterBarButton.IsValid())
993   Если (!SoundsFilterBar.IsValid())
995     Вызывает GetFilterBarWidget()
998   Записывает в SoundsFilterBarButton значение SBasicFilterBar<ESoundDashboardFilterFlags>::MakeAddFilterButton(StaticCastSharedPtr<SAudioFilterBar<ESoundDashboardFilterFlags>>(SoundsFilterBar).ToSharedRef()).ToSharedPtr()
1001 Возвращает SoundsFilterBarButton
```

<a id="sym-100779"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::SetSearchBoxFilterText

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 1004 · function

```
void UE::Audio::Insights::FSoundDashboardViewFactory::SetSearchBoxFilterText(const FText & NewText)
```

AST · строки 1004–1024

```
1006 Вызывает FTraceTreeDashboardViewFactory::SetSearchBoxFilterText(NewText)
1008 Ветка препроцессора — #if WITH_EDITOR
1009   Ветка препроцессора — #if ENABLE_AUDIO_DEBUG
1010     Вызывает MuteSoloFilteredEntries()
1014 Если (bIsPlotFilteredMode)
1016   Вызывает FilterText()
1017   Вызывает ResetPlots()
1019   Если (!NewText.IsEmpty())
1021     Вызывает PlotFilteredEntries()
```

<a id="sym-100780"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::MakeWidget

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 1026 · function

```
TSharedRef<SWidget> UE::Audio::Insights::FSoundDashboardViewFactory::MakeWidget(TSharedRef<SDockTab> OwnerTab,const FSpawnTabArgs & SpawnTabArgs)
```

AST с фрагментами · строки 1026–1112

```
1028 Ветка препроцессора — #if WITH_EDITOR
1029   Вызывает FSoundDashboardSettings::OnRequestReadSettings.Broadcast()
1032 Объявляет — FAudioInsightsModule& AudioInsightsModule = FAudioInsightsModule::GetChecked();
1033 Вызывает AudioInsightsModule.GetTimingViewExtender().OnTimingViewTimeMarkerChanged.AddSP(this, &FSoundDashboardViewFactory::OnTimingViewTimeMarkerChanged)
1034 Вызывает AudioInsightsModule.GetTimingViewExtender().OnTimeControlMethodReset.AddSP(this, &FSoundDashboardViewFactory::HandleOnTimeControlMethodReset)
1036 Объявляет — const TSharedRef<SWidget> SoundDashboardWidget = SNew(SVerticalBox)
1037 Ветка препроцессора — #if WITH_EDITOR
1038   Операция — + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Fill) .Padding(0.0f, 2.0f, 0.0f, 0.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ MakeMuteSoloWidget() ] +SHorizontalBox::Slot() .AutoWidth() [ MakeShowPlotWidget() ] // Empty Spacing + SHorizontalBox::Slot() .FillWidth(1.0f) // Settings button + SHorizontalBox::Slot() .HAlign(HAlign_Right) .AutoWidth() [ MakeSettingsButtonWidget() ] ] #else + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Fill) .Padding(0.0f, 2.0f, 0.0f, 0.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Left) .AutoWidth() [ MakeShowPlotWidget() ] // Empty Spacing + SHorizontalBox::Slot() .FillWidth(1.0f) // Settings button + SHorizontalBox::Slot() .HAlign(HAlign_Right) .AutoWidth() [ MakeSettingsButtonWidget() ] ]
1092 Операция — + SVerticalBox::Slot() .HAlign(HAlign_Fill) [ FTraceTreeDashboardViewFactory::MakeWidget(OwnerTab, SpawnTabArgs) ]
1098 Если (HeaderRowWidget.IsValid())
1100   Объявляет — const FSoundDashboardVisibleColumns VisibleColumns = InitVisibleColumnSettings.IsSet() ? InitVisibleColumnSettings.GetValue() : FSoundDashboardVisibleColumns();
1101   Записывает в VisibleColumnsSettingsMenu значение MakeShared<FVisibleColumnsSettingsMenu<FSoundDashboardVisibleColumns>>(HeaderRowWidget.ToSharedRef(), VisibleColumns)
1103   Вызывает VisibleColumnsSettingsMenu->OnVisibleColumnsSettingsUpdated.AddSPLambda(this, []() { #if WITH_EDITOR FSoundDashboardSettings::OnRequestWriteSettings.Broadcast(); #endif // WITH_EDITOR })
1111 Возвращает SoundDashboardWidget->AsShared()
```

<a id="sym-100781"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::MakeWidget::__anonbc6d63261702

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 1104 · function

```
UE::Audio::Insights::FSoundDashboardViewFactory::MakeWidget::__anonbc6d63261702()
```

Лямбда AST · строки 1104–1108

```
1103 Захват лямбды — []
1105 Ветка препроцессора — #if WITH_EDITOR
1106   Вызывает FSoundDashboardSettings::OnRequestWriteSettings.Broadcast()
```

<a id="sym-100782"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::GenerateWidgetForRootColumn

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 1114 · function

```
TSharedRef<SWidget> UE::Audio::Insights::FSoundDashboardViewFactory::GenerateWidgetForRootColumn(const TSharedRef<FTraceTreeDashboardViewFactory::SRowWidget> & InRowWidget,const TSharedRef<IDashboardDataTreeViewEntry> & InRowData,const FName & InColumn,const FText & InValueText)
```

AST · строки 1114–1186

```
1116 Объявляет — using namespace FSoundDashboardViewFactoryPrivate;
1118 Объявляет — const FColumnData& ColumnData = GetColumns()[InColumn];
1120 Если (InColumn == NameColumnName)
1122   Объявляет — const FName IconName = ColumnData.GetIconName.IsSet() ? ColumnData.GetIconName(InRowData.Get()) : NAME_None;
1124   Возвращает SNew(SHorizontalBox) .Visibility_Lambda([InRowWidget]() { return InRowWidget->GetVisibility(); }) // Tree expander arrow + SHorizontalBox::Slot() .AutoWidth() [ SNew(SExpanderArrow, InRowWidget) ] // Icon + SHorizontalBox::Slot() .Padding(IconName != NAME_None ? 2.0f : 0.0f, 2.0f) .AutoWidth() [ IconName != NAME_None ? SNew(SImage) .ColorAndOpacity_Lambda([InRowData]() { return GetIconColor(InRowData); }) .Image(FSlateStyle::Get().GetBrush(IconName)) : SNullWidget::NullWidget ] // Text + SHorizontalBox::Slot() .Padding(IconName != NAME_None ? 10.0f : 0.0f, 2.0f, 0.0f, 2.0f) .AutoWidth() [ SNew(STextBlock) .Font_Lambda([this, InRowData]() { const FSoundDashboardEntry& SoundDashboardEntry = FSoundDashboardViewFactoryPrivate::CastEntry(*InRowData); return SoundDashboardEntry.bIsCategory ? FCoreStyle::Get().GetFontStyle("BoldFont") : FCoreStyle::Get().GetFontStyle("NormalFont"); }) .Text(InValueText) .ToolTipText(InValueText) .ColorAndOpacity(FSlateColor::UseForeground()) ] // Number of children text + SHorizontalBox::Slot() .Padding(6.0f, 2.0f, 0.0f, 2.0f) .AutoWidth() [ SNew(STextBlock) .ColorAndOpacity(FSlateColor(FColor::White.WithAlpha(128))) .Text_Lambda([this, InRowData]() { const uint32 TotalNumChildren = CountNumChildren(*InRowData, bShowRecentlyStoppedSounds); if (TreeViewingMode != ESoundDashboardTreeViewingOptions::FullTree && TotalNumChildren == 0) { return FText::GetEmpty(); } return FText::FromString("(" + FString::FromInt(TotalNumChildren) + ")"); }) ]
1185 Возвращает SNullWidget::NullWidget
```

<a id="sym-100783"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::GenerateWidgetForRootColumn::__anonbc6d63261802

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 1126 · function

```
UE::Audio::Insights::FSoundDashboardViewFactory::GenerateWidgetForRootColumn::__anonbc6d63261802()
```

Лямбда AST · строки 1126–1128

```
1125 Захват лямбды — [InRowWidget]
1127 Возвращает InRowWidget->GetVisibility()
```

<a id="sym-100784"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::GenerateWidgetForRootColumn::__anonbc6d63261902

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 1143 · function

```
UE::Audio::Insights::FSoundDashboardViewFactory::GenerateWidgetForRootColumn::__anonbc6d63261902()
```

Лямбда AST · строки 1143–1145

```
1142 Захват лямбды — [InRowData]
1144 Возвращает GetIconColor(InRowData)
```

<a id="sym-100785"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::GenerateWidgetForRootColumn::__anonbc6d63261a02

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 1156 · function

```
UE::Audio::Insights::FSoundDashboardViewFactory::GenerateWidgetForRootColumn::__anonbc6d63261a02()
```

Лямбда AST · строки 1156–1159

```
1155 Захват лямбды — [this, InRowData]
1157 Объявляет — const FSoundDashboardEntry& SoundDashboardEntry = FSoundDashboardViewFactoryPrivate::CastEntry(*InRowData);
1158 Возвращает SoundDashboardEntry.bIsCategory ? FCoreStyle::Get().GetFontStyle("BoldFont") : FCoreStyle::Get().GetFontStyle("NormalFont")
```

<a id="sym-100786"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::GenerateWidgetForRootColumn::__anonbc6d63261b02

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 1172 · function

```
UE::Audio::Insights::FSoundDashboardViewFactory::GenerateWidgetForRootColumn::__anonbc6d63261b02()
```

Лямбда AST · строки 1172–1181

```
1171 Захват лямбды — [this, InRowData]
1173 Объявляет — const uint32 TotalNumChildren = CountNumChildren(*InRowData, bShowRecentlyStoppedSounds);
1175 Если (TreeViewingMode != ESoundDashboardTreeViewingOptions::FullTree && TotalNumChildren == 0)
1177   Возвращает FText::GetEmpty()
1180 Возвращает FText::FromString("(" + FString::FromInt(TotalNumChildren) + ")")
```

<a id="sym-100787"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::IsRootItem

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 1188 · function

```
bool UE::Audio::Insights::FSoundDashboardViewFactory::IsRootItem(const TSharedRef<IDashboardDataTreeViewEntry> & InEntry) const
```

AST · строки 1188–1191

```
1190 Возвращает FilteredEntriesListView.IsValid() && FilteredEntriesListView->GetRootItems().Contains(InEntry)
```

<a id="sym-100788"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::GenerateWidgetForColumn

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 1193 · function

```
TSharedRef<SWidget> UE::Audio::Insights::FSoundDashboardViewFactory::GenerateWidgetForColumn(const TSharedRef<FTraceTreeDashboardViewFactory::SRowWidget> & InRowWidget,const TSharedRef<IDashboardDataTreeViewEntry> & InRowData,const FName & InColumn)
```

AST с фрагментами · строки 1193–1343

```
1195 Объявляет — using namespace FSoundDashboardViewFactoryPrivate;
1197 Объявляет — const FColumnData& ColumnData = GetColumns()[InColumn];
1199 Объявляет — const FText ValueText = ColumnData.GetDisplayValue.IsSet() ? ColumnData.GetDisplayValue(InRowData.Get()) : FText::GetEmpty();
1200 Объявляет — const FName& ValueIcon = ColumnData.GetIconName.IsSet() ? ColumnData.GetIconName(InRowData.Get()) : NAME_None;
1202 Если (ValueText.IsEmpty() && ValueIcon.IsNone())
1204   Возвращает SNullWidget::NullWidget
1207 Ветка препроцессора — #if WITH_EDITOR
1208   Если (InColumn == MuteColumnName)
1210     Возвращает CreateMuteSoloButton(InRowWidget, InRowData, InColumn, [this](const TArray<TSharedPtr<IDashboardDataTreeViewEntry>>& InEntries) { ToggleMuteSoloEntries(InEntries, EMuteSoloMode::Mute); }, [](const IDashboardDataTreeViewEntry& InEntry, const bool bInCheckChildren) { FAudioDeviceManager* AudioDeviceManager = FAudioDeviceManager::Get(); #if ENABLE_AUDIO_DEBUG return AudioDeviceManager ? IsMuteSolo(AudioDeviceManager->GetDebugger(), InEntry, bInCheckChildren, EMuteSoloMode::Mute) : false; #else return false; #endif // ENABLE_AUDIO_DEBUG })
1225   Иначе
1225     Если (InColumn == SoloColumnName)
1227       Возвращает CreateMuteSoloButton(InRowWidget, InRowData, InColumn, [this](const TArray<TSharedPtr<IDashboardDataTreeViewEntry>>& InEntries) { ToggleMuteSoloEntries(InEntries, EMuteSoloMode::Solo); }, [](const IDashboardDataTreeViewEntry& InEntry, const bool bInCheckChildren) { FAudioDeviceManager* AudioDeviceManager = FAudioDeviceManager::Get(); #if ENABLE_AUDIO_DEBUG return AudioDeviceManager ? IsMuteSolo(AudioDeviceManager->GetDebugger(), InEntry, bInCheckChildren, EMuteSoloMode::Solo) : false; #else return false; #endif // ENABLE_AUDIO_DEBUG })
1242   Фрагмент с неоднозначным синтаксисом — else
1244 Если (InColumn == PlotColumnName)
1246   Возвращает CreateShowPlotColumnButton(InRowWidget, InRowData, InColumn, [this](const TArray<TSharedPtr<IDashboardDataTreeViewEntry>>& InEntries, const bool bActivatePlot) { ToggleShowPlotEntries(InEntries, bActivatePlot); }, [](const IDashboardDataTreeViewEntry& InEntry) { return CastEntry(InEntry).bIsPlotActive; })
1256 Иначе
1256   Если (InColumn == NameColumnName)
1258     Если (IsRootItem(InRowData))
1260       Возвращает GenerateWidgetForRootColumn(InRowWidget, InRowData, InColumn, ValueText)
1263     Возвращает SNew(SHorizontalBox) .Visibility_Lambda([InRowWidget]() { return InRowWidget->GetVisibility(); }) // Tree expander arrow + SHorizontalBox::Slot() .AutoWidth() [ SNew(SExpanderArrow, InRowWidget) ] // Icon + SHorizontalBox::Slot() .Padding(2.0f, 2.0f, 2.0f, 2.0f) .AutoWidth() [ SNew(SImage) .ColorAndOpacity_Lambda([this, InRowData]() { if (IsRootItem(InRowData)) { return GetIconColor(InRowData); } return FSlateColor(FColor::White); }) .Image(FSlateStyle::Get().GetBrush(ColumnData.GetIconName(InRowData.Get()))) ] // Text + SHorizontalBox::Slot() .Padding(10.0f, 2.0f, 2.0f, 2.0f) .AutoWidth() [ SNew(STextBlock) .Text(ValueText) .ToolTipText(ValueText) ] // Number of children text (if it is not leaf item) + SHorizontalBox::Slot() .Padding(6.0f, 2.0f, 0.0f, 2.0f) .AutoWidth() [ !InRowData->Children.IsEmpty() ? SNew(STextBlock) .ColorAndOpacity(FSlateColor(FColor::White.WithAlpha(128))) .Text_Lambda([this, InRowData]() { const uint32 TotalNumChildren = CountNumChildren(*InRowData, bShowRecentlyStoppedSounds); return FText::FromString("(" + FString::FromInt(TotalNumChildren) + ")"); }) : SNullWidget::NullWidget ]
1315   Иначе
1317     Если (IsRootItem(InRowData) && TreeViewingMode == ESoundDashboardTreeViewingOptions::FullTree)
1319       Возвращает SNullWidget::NullWidget
1322     Возвращает SNew(SHorizontalBox) .Visibility_Lambda([InRowWidget]() { return InRowWidget->GetVisibility(); }) // Text + SHorizontalBox::Slot() .Padding(10.0f, 2.0f, 2.0f, 2.0f) .AutoWidth() [ SNew(STextBlock) .Text_Lambda([InRowData, ColumnData]() { return ColumnData.GetDisplayValue(InRowData.Get()); }) .ToolTipText_Lambda([InRowData, ColumnData]() { return ColumnData.GetDisplayValue(InRowData.Get()); }) ]
```

<a id="sym-100789"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::GenerateWidgetForColumn::__anonbc6d63261c02

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 1212 · function

```
UE::Audio::Insights::FSoundDashboardViewFactory::GenerateWidgetForColumn::__anonbc6d63261c02(const TArray<TSharedPtr<IDashboardDataTreeViewEntry>>& InEntries)
```

Лямбда AST · строки 1212–1214

```
1211 Захват лямбды — [this]
1213 Вызывает ToggleMuteSoloEntries(InEntries, EMuteSoloMode::Mute)
```

<a id="sym-100790"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::GenerateWidgetForColumn::__anonbc6d63261d02

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 1216 · function

```
UE::Audio::Insights::FSoundDashboardViewFactory::GenerateWidgetForColumn::__anonbc6d63261d02(const IDashboardDataTreeViewEntry& InEntry, const bool bInCheckChildren)
```

Лямбда AST · строки 1216–1223

```
1215 Захват лямбды — []
1217 Объявляет — FAudioDeviceManager* AudioDeviceManager = FAudioDeviceManager::Get();
1218 Ветка препроцессора — #if ENABLE_AUDIO_DEBUG
1219   Возвращает AudioDeviceManager ? IsMuteSolo(AudioDeviceManager->GetDebugger(), InEntry, bInCheckChildren, EMuteSoloMode::Mute) : false
1220   Ветка препроцессора — #else
1221     Возвращает false
```

<a id="sym-100791"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::GenerateWidgetForColumn::__anonbc6d63261e02

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 1229 · function

```
UE::Audio::Insights::FSoundDashboardViewFactory::GenerateWidgetForColumn::__anonbc6d63261e02(const TArray<TSharedPtr<IDashboardDataTreeViewEntry>>& InEntries)
```

Лямбда AST · строки 1229–1231

```
1228 Захват лямбды — [this]
1230 Вызывает ToggleMuteSoloEntries(InEntries, EMuteSoloMode::Solo)
```

<a id="sym-100792"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::GenerateWidgetForColumn::__anonbc6d63261f02

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 1233 · function

```
UE::Audio::Insights::FSoundDashboardViewFactory::GenerateWidgetForColumn::__anonbc6d63261f02(const IDashboardDataTreeViewEntry& InEntry, const bool bInCheckChildren)
```

Лямбда AST · строки 1233–1240

```
1232 Захват лямбды — []
1234 Объявляет — FAudioDeviceManager* AudioDeviceManager = FAudioDeviceManager::Get();
1235 Ветка препроцессора — #if ENABLE_AUDIO_DEBUG
1236   Возвращает AudioDeviceManager ? IsMuteSolo(AudioDeviceManager->GetDebugger(), InEntry, bInCheckChildren, EMuteSoloMode::Solo) : false
1237   Ветка препроцессора — #else
1238     Возвращает false
```

<a id="sym-100793"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::GenerateWidgetForColumn::__anonbc6d63262002

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 1248 · function

```
UE::Audio::Insights::FSoundDashboardViewFactory::GenerateWidgetForColumn::__anonbc6d63262002(const TArray<TSharedPtr<IDashboardDataTreeViewEntry>>& InEntries, const bool bActivatePlot)
```

Лямбда AST · строки 1248–1250

```
1247 Захват лямбды — [this]
1249 Вызывает ToggleShowPlotEntries(InEntries, bActivatePlot)
```

<a id="sym-100794"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::GenerateWidgetForColumn::__anonbc6d63262102

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 1252 · function

```
UE::Audio::Insights::FSoundDashboardViewFactory::GenerateWidgetForColumn::__anonbc6d63262102(const IDashboardDataTreeViewEntry& InEntry)
```

Лямбда AST · строки 1252–1254

```
1251 Захват лямбды — []
1253 Возвращает CastEntry(InEntry).bIsPlotActive
```

<a id="sym-100795"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::GenerateWidgetForColumn::__anonbc6d63262202

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 1265 · function

```
UE::Audio::Insights::FSoundDashboardViewFactory::GenerateWidgetForColumn::__anonbc6d63262202()
```

Лямбда AST · строки 1265–1267

```
1264 Захват лямбды — [InRowWidget]
1266 Возвращает InRowWidget->GetVisibility()
```

<a id="sym-100796"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::GenerateWidgetForColumn::__anonbc6d63262302

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 1281 · function

```
UE::Audio::Insights::FSoundDashboardViewFactory::GenerateWidgetForColumn::__anonbc6d63262302()
```

Лямбда AST · строки 1281–1287

```
1280 Захват лямбды — [this, InRowData]
1282 Если (IsRootItem(InRowData))
1284   Возвращает GetIconColor(InRowData)
1286 Возвращает FSlateColor(FColor::White)
```

<a id="sym-100797"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::GenerateWidgetForColumn::__anonbc6d63262402

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 1308 · function

```
UE::Audio::Insights::FSoundDashboardViewFactory::GenerateWidgetForColumn::__anonbc6d63262402()
```

Лямбда AST · строки 1308–1311

```
1307 Захват лямбды — [this, InRowData]
1309 Объявляет — const uint32 TotalNumChildren = CountNumChildren(*InRowData, bShowRecentlyStoppedSounds);
1310 Возвращает FText::FromString("(" + FString::FromInt(TotalNumChildren) + ")")
```

<a id="sym-100798"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::GenerateWidgetForColumn::__anonbc6d63262502

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 1324 · function

```
UE::Audio::Insights::FSoundDashboardViewFactory::GenerateWidgetForColumn::__anonbc6d63262502()
```

Лямбда AST · строки 1324–1326

```
1323 Захват лямбды — [InRowWidget]
1325 Возвращает InRowWidget->GetVisibility()
```

<a id="sym-100799"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::GenerateWidgetForColumn::__anonbc6d63262602

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 1334 · function

```
UE::Audio::Insights::FSoundDashboardViewFactory::GenerateWidgetForColumn::__anonbc6d63262602()
```

Лямбда AST · строки 1334–1336

```
1333 Захват лямбды — [InRowData, ColumnData]
1335 Возвращает ColumnData.GetDisplayValue(InRowData.Get())
```

<a id="sym-100800"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::GenerateWidgetForColumn::__anonbc6d63262702

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 1338 · function

```
UE::Audio::Insights::FSoundDashboardViewFactory::GenerateWidgetForColumn::__anonbc6d63262702()
```

Лямбда AST · строки 1338–1340

```
1337 Захват лямбды — [InRowData, ColumnData]
1339 Возвращает ColumnData.GetDisplayValue(InRowData.Get())
```

<a id="sym-100801"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::OnGenerateRow

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 1345 · function

```
TSharedRef<ITableRow> UE::Audio::Insights::FSoundDashboardViewFactory::OnGenerateRow(TSharedPtr<IDashboardDataTreeViewEntry> Item,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 1345–1383

```
1347 Объявляет — using namespace FSoundDashboardViewFactoryPrivate;
1349 Объявляет — const FSoundDashboardEntry& SoundDashboardEntry = CastEntry(*Item);
1351 Возвращает SNew(SRowWidget, OwnerTable, Item, AsShared()) .RenderOpacity_Lambda([Item] { const FSoundDashboardEntry& SoundDashboardEntry = CastEntry(*Item); return SoundDashboardEntry.TimeoutTimestamp == INVALID_TIMEOUT && !SoundDashboardEntry.bForceKeepEntryAlive ? 1.0f : 0.25f; }) .Visibility_Lambda([this, Item]() { const FSoundDashboardEntry& SoundEntry = CastEntry(*Item); if (TreeViewingMode != ESoundDashboardTreeViewingOptions::FullTree && SoundEntry.bIsCategory && SoundEntry.EntryType != ESoundDashboardEntryType::Pinned) { return EVisibility::Collapsed; } if (SoundEntry.PinnedEntryType == FSoundDashboardEntry::EPinnedEntryType::PinnedCopy) { if (!bIsPinnedCategoryFilterEnabled || (SoundEntry.bIsCategory && CountNumChildren(*Item, bShowRecentlyStoppedSounds, true /*bIncludeTimingOutSounds*/) == 0)) { return EVisibility::Collapsed; } } const int32 NumUnpinnedChildren = GetNumChildrenWithoutPinEntryType(*Item, FSoundDashboardEntry::EPinnedEntryType::HiddenOriginalEntry, bShowRecentlyStoppedSounds); const bool bRowShouldBeVisible = SoundEntry.bIsVisible && ((bShowRecentlyStoppedSounds || SoundEntry.TimeoutTimestamp == INVALID_TIMEOUT) || SoundEntry.bForceKeepEntryAlive) && SoundEntry.PinnedEntryType != FSoundDashboardEntry::EPinnedEntryType::HiddenOriginalEntry && (!IsCategoryItem(*Item) || (NumUnpinnedChildren > 0)); return bRowShouldBeVisible ? EVisibility::Visible : EVisibility::Collapsed; })
```

<a id="sym-100802"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::OnGenerateRow::__anonbc6d63262802

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 1353 · function

```
UE::Audio::Insights::FSoundDashboardViewFactory::OnGenerateRow::__anonbc6d63262802
```

Лямбда AST · строки 1353–1356

```
1352 Захват лямбды — [Item]
1354 Объявляет — const FSoundDashboardEntry& SoundDashboardEntry = CastEntry(*Item);
1355 Возвращает SoundDashboardEntry.TimeoutTimestamp == INVALID_TIMEOUT && !SoundDashboardEntry.bForceKeepEntryAlive ? 1.0f : 0.25f
```

<a id="sym-100803"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::OnGenerateRow::__anonbc6d63262902

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 1358 · function

```
UE::Audio::Insights::FSoundDashboardViewFactory::OnGenerateRow::__anonbc6d63262902()
```

Лямбда AST · строки 1358–1382

```
1357 Захват лямбды — [this, Item]
1359 Объявляет — const FSoundDashboardEntry& SoundEntry = CastEntry(*Item);
1361 Если (TreeViewingMode != ESoundDashboardTreeViewingOptions::FullTree && SoundEntry.bIsCategory && SoundEntry.EntryType != ESoundDashboardEntryType::Pinned)
1363   Возвращает EVisibility::Collapsed
1366 Если (SoundEntry.PinnedEntryType == FSoundDashboardEntry::EPinnedEntryType::PinnedCopy)
1368   Если (!bIsPinnedCategoryFilterEnabled || (SoundEntry.bIsCategory && CountNumChildren(*Item, bShowRecentlyStoppedSounds, true /*bIncludeTimingOutSounds*/) == 0))
1370     Возвращает EVisibility::Collapsed
1374 Объявляет — const int32 NumUnpinnedChildren = GetNumChildrenWithoutPinEntryType(*Item, FSoundDashboardEntry::EPinnedEntryType::HiddenOriginalEntry, bShowRecentlyStoppedSounds);
1376 Объявляет — const bool bRowShouldBeVisible = SoundEntry.bIsVisible && ((bShowRecentlyStoppedSounds || SoundEntry.TimeoutTimestamp == INVALID_TIMEOUT) || SoundEntry.bForceKeepEntryAlive) && SoundEntry.PinnedEntryType != FSoundDashboardEntry::EPinnedEntryType::HiddenOriginalEntry && (!IsCategoryItem(*Item) || (NumUnpinnedChildren > 0));
1381 Возвращает bRowShouldBeVisible ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-100804"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::ProcessEntries

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 1385 · function

```
void UE::Audio::Insights::FSoundDashboardViewFactory::ProcessEntries(FTraceTreeDashboardViewFactory::EProcessReason InReason)
```

AST · строки 1385–1451

```
1387 Объявляет — using namespace FSoundDashboardViewFactoryPrivate;
1389 Если (bTreeViewModeChanged)
1391   Перебор — for (const TSharedPtr<IDashboardDataTreeViewEntry>& Entry : DataViewEntries)
1393     Объявляет — FSoundDashboardEntry& SoundEntry = CastEntry(*Entry);
1394     Вызывает RefreshInitExpandStateRecursive(SoundEntry)
1399 Вызывает FTraceTreeDashboardViewFactory::FilterEntries<FSoundTraceProvider>([this](IDashboardDataTreeViewEntry& InEntry) { if (SelectedFilterFlags == AllFilterFlags) { return true; } FSoundDashboardEntry& SoundCategoryEntry = FSoundDashboardViewFactoryPrivate::CastEntry(InEntry); bool bEntryTypePassesFilter = false; switch (SoundCategoryEntry.EntryType) { case ESoundDashboardEntryType::MetaSound: bEntryTypePassesFilter = EnumHasAnyFlags(SelectedFilterFlags, ESoundDashboardFilterFlags::MetaSound); break; case ESoundDashboardEntryType::SoundCue: bEntryTypePassesFilter = EnumHasAnyFlags(SelectedFilterFlags, ESoundDashboardFilterFlags::SoundCue); break; case ESoundDashboardEntryType::ProceduralSource: bEntryTypePassesFilter = EnumHasAnyFlags(SelectedFilterFlags, ESoundDashboardFilterFlags::ProceduralSource); break; case ESoundDashboardEntryType::SoundWave: bEntryTypePassesFilter = EnumHasAnyFlags(SelectedFilterFlags, ESoundDashboardFilterFlags::SoundWave); break; case ESoundDashboardEntryType::SoundCueTemplate: bEntryTypePassesFilter = EnumHasAnyFlags(SelectedFilterFlags, ESoundDashboardFilterFlags::SoundCueTemplate); break; default: break; } if (!bEntryTypePassesFilter) { RefreshInitExpandStateRecursive(SoundCategoryEntry); } return bEntryTypePassesFilter; })
1438 Если (InReason == FTraceTreeDashboardViewFactory::EProcessReason::EntriesUpdated)
1440   Ветка препроцессора — #if WITH_EDITOR
1441     Объявляет — const FAudioInsightsModule& AudioInsightsModule = FAudioInsightsModule::GetChecked();
1442     Если (AudioInsightsModule.GetTimingViewExtender().GetMessageCacheAndProcessingStatus() != ECacheAndProcess::Latest)
1444       Завершает вызов без значения
1448   Вызывает PlotFilteredEntries()
1449   Вызывает ProcessPlotData()
```

<a id="sym-100805"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::ProcessEntries::__anonbc6d63262a02

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 1400 · function

```
UE::Audio::Insights::FSoundDashboardViewFactory::ProcessEntries::__anonbc6d63262a02(IDashboardDataTreeViewEntry& InEntry)
```

Лямбда AST · строки 1400–1436

```
1399 Захват лямбды — [this]
1401 Если (SelectedFilterFlags == AllFilterFlags)
1403   Возвращает true
1406 Объявляет — FSoundDashboardEntry& SoundCategoryEntry = FSoundDashboardViewFactoryPrivate::CastEntry(InEntry);
1407 Объявляет — bool bEntryTypePassesFilter = false;
1409 Выбор ветви — switch (SoundCategoryEntry.EntryType)
1411   Ветка ESoundDashboardEntryType::MetaSound
1412     Записывает в bEntryTypePassesFilter значение EnumHasAnyFlags(SelectedFilterFlags, ESoundDashboardFilterFlags::MetaSound)
1413     Выходит из ближайшего цикла или switch — break;
1414   Ветка ESoundDashboardEntryType::SoundCue
1415     Записывает в bEntryTypePassesFilter значение EnumHasAnyFlags(SelectedFilterFlags, ESoundDashboardFilterFlags::SoundCue)
1416     Выходит из ближайшего цикла или switch — break;
1417   Ветка ESoundDashboardEntryType::ProceduralSource
1418     Записывает в bEntryTypePassesFilter значение EnumHasAnyFlags(SelectedFilterFlags, ESoundDashboardFilterFlags::ProceduralSource)
1419     Выходит из ближайшего цикла или switch — break;
1420   Ветка ESoundDashboardEntryType::SoundWave
1421     Записывает в bEntryTypePassesFilter значение EnumHasAnyFlags(SelectedFilterFlags, ESoundDashboardFilterFlags::SoundWave)
1422     Выходит из ближайшего цикла или switch — break;
1423   Ветка ESoundDashboardEntryType::SoundCueTemplate
1424     Записывает в bEntryTypePassesFilter значение EnumHasAnyFlags(SelectedFilterFlags, ESoundDashboardFilterFlags::SoundCueTemplate)
1425     Выходит из ближайшего цикла или switch — break;
1426   Ветка default
1427     Выходит из ближайшего цикла или switch — break;
1430 Если (!bEntryTypePassesFilter)
1432   Вызывает RefreshInitExpandStateRecursive(SoundCategoryEntry)
1435 Возвращает bEntryTypePassesFilter
```

<a id="sym-100806"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::ChangeTreeViewingMode

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 1453 · function

```
void UE::Audio::Insights::FSoundDashboardViewFactory::ChangeTreeViewingMode(const ESoundDashboardTreeViewingOptions SelectedMode,const bool bUpdateEditorSettings)
```

AST · строки 1453–1480

```
1455 Объявляет — using namespace FSoundDashboardViewFactoryPrivate;
1457 Если (TreeViewingMode == SelectedMode)
1459   Завершает вызов без значения
1462 Перебор — for (const TSharedPtr<IDashboardDataTreeViewEntry>& Entry : DataViewEntries)
1464   Объявляет — FSoundDashboardEntry& SoundEntry = CastEntry(*Entry);
1465   Вызывает RefreshInitExpandStateRecursive(SoundEntry)
1468 Записывает в TreeViewingMode значение SelectedMode
1469 Записывает в UpdateFilterReason значение EProcessReason::FilterUpdated
1470 Вызывает ClearSelection()
1472 Записывает в bTreeViewModeChanged значение true
1474 Ветка препроцессора — #if WITH_EDITOR
1475   Если (bUpdateEditorSettings)
1477     Вызывает FSoundDashboardSettings::OnRequestWriteSettings.Broadcast()
```

<a id="sym-100807"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::BuildViewOptionsMenuContent

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 1482 · function

```
void UE::Audio::Insights::FSoundDashboardViewFactory::BuildViewOptionsMenuContent(FMenuBuilder & MenuBuilder)
```

AST · строки 1482–1489

```
1484 Объявляет — const FSoundDashboardCommands& Commands = FSoundDashboardCommands::Get();
1486 Вызывает MenuBuilder.AddMenuEntry(Commands.GetViewFullTreeCommand())
1487 Вызывает MenuBuilder.AddMenuEntry(Commands.GetViewActiveSoundsCommand())
1488 Вызывает MenuBuilder.AddMenuEntry(Commands.GetViewFlatList())
```

<a id="sym-100808"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::ChangeAutoExpandMode

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 1491 · function

```
void UE::Audio::Insights::FSoundDashboardViewFactory::ChangeAutoExpandMode(const ESoundDashboardAutoExpandOptions SelectedMode,const bool bUpdateEditorSettings)
```

AST · строки 1491–1511

```
1493 Если (AutoExpandMode == SelectedMode)
1495   Завершает вызов без значения
1498 Записывает в AutoExpandMode значение SelectedMode
1500 Перебор — for (const TSharedPtr<IDashboardDataTreeViewEntry>& Entry : DataViewEntries)
1502   Вызывает RefreshExpansionChecks(Entry)
1505 Ветка препроцессора — #if WITH_EDITOR
1506   Если (bUpdateEditorSettings)
1508     Вызывает FSoundDashboardSettings::OnRequestWriteSettings.Broadcast()
```

<a id="sym-100809"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::RefreshExpansionChecks

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 1513 · function

```
void UE::Audio::Insights::FSoundDashboardViewFactory::RefreshExpansionChecks(const TSharedPtr<IDashboardDataTreeViewEntry> & Entry)
```

AST · строки 1513–1529

```
1515 Объявляет — using namespace FSoundDashboardViewFactoryPrivate;
1517 Если (!Entry.IsValid())
1519   Завершает вызов без значения
1522 Объявляет — FSoundDashboardEntry& SoundEntry = CastEntry(*Entry);
1523 Записывает в SoundEntry.bHasSetInitExpansion значение false
1525 Перебор — for (const TSharedPtr<IDashboardDataTreeViewEntry>& Child : Entry->Children)
1527   Вызывает RefreshExpansionChecks(Child)
```

<a id="sym-100810"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::BuildAutoExpandMenuContent

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 1531 · function

```
void UE::Audio::Insights::FSoundDashboardViewFactory::BuildAutoExpandMenuContent(FMenuBuilder & MenuBuilder)
```

AST · строки 1531–1538

```
1533 Объявляет — const FSoundDashboardCommands& Commands = FSoundDashboardCommands::Get();
1535 Вызывает MenuBuilder.AddMenuEntry(Commands.GetAutoExpandCategoriesCommand())
1536 Вызывает MenuBuilder.AddMenuEntry(Commands.GetAutoExpandEverythingCommand())
1537 Вызывает MenuBuilder.AddMenuEntry(Commands.GetAutoExpandNothingCommand())
```

<a id="sym-100811"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::BuildVisibleColumnsMenuContent

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 1540 · function

```
void UE::Audio::Insights::FSoundDashboardViewFactory::BuildVisibleColumnsMenuContent(FMenuBuilder & MenuBuilder)
```

AST · строки 1540–1546

```
1542 Если (VisibleColumnsSettingsMenu.IsValid())
1544   Вызывает VisibleColumnsSettingsMenu->BuildVisibleColumnsMenuContent(MenuBuilder)
```

<a id="sym-100812"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::FilterText

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 1548 · function

```
void UE::Audio::Insights::FSoundDashboardViewFactory::FilterText()
```

AST · строки 1548–1580

```
1550 Объявляет — using namespace FSoundDashboardViewFactoryPrivate;
1553 Объявляет — const FString FilterString = GetSearchFilterText().ToString();
1554 Объявляет — const bool bFilterHasText = !FilterString.IsEmpty();
1556 Перебор — for (const TSharedPtr<IDashboardDataTreeViewEntry>& CategoryEntry : DataViewEntries)
1558   Если (!CategoryEntry.IsValid())
1560     Переходит к следующей итерации — continue;
1563   Вызывает ResetVisibility(*CategoryEntry)
1565   Если (TreeViewingMode == ESoundDashboardTreeViewingOptions::FullTree)
1567     Перебор — for (const TSharedPtr<IDashboardDataTreeViewEntry>& Entry : CategoryEntry->Children)
1569       Если (Entry.IsValid() && bFilterHasText)
1571         Вызывает SetFilteredVisibility(*Entry, FilterString)
1575   Иначе
1575     Если (bFilterHasText)
1577       Вызывает SetFilteredVisibility(*CategoryEntry, FilterString)
```

<a id="sym-100813"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::OnConstructContextMenu

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 1582 · function

```
TSharedPtr<SWidget> UE::Audio::Insights::FSoundDashboardViewFactory::OnConstructContextMenu()
```

AST · строки 1582–1623

```
1584 Объявляет — using namespace FSoundDashboardViewFactoryPrivate;
1586 Объявляет — const FSoundDashboardCommands& Commands = FSoundDashboardCommands::Get();
1588 Объявляет — constexpr bool bShouldCloseWindowAfterMenuSelection = true;
1589 Объявляет — FMenuBuilder MenuBuilder(bShouldCloseWindowAfterMenuSelection, CommandList);
1591 Вызывает MenuBuilder.BeginSection("SoundDashboardActions", LOCTEXT("SoundDashboard_Actions_HeaderText", "Sound Options"))
1594 Вызывает MenuBuilder.AddMenuEntry( Commands.GetPinCommand(), NAME_None, TAttribute<FText>(), TAttribute<FText>(), FSlateStyle::Get().CreateIcon("AudioInsights.Icon.SoundDashboard.Pin"), NAME_None, TAttribute<EVisibility>::CreateLambda([this]() { return SelectionIncludesUnpinnedItem() ? EVisibility::Visible : EVisibility::Collapsed; }) )
1604 Вызывает MenuBuilder.AddMenuEntry( Commands.GetUnpinCommand(), NAME_None, TAttribute<FText>(), TAttribute<FText>(), FSlateStyle::Get().CreateIcon("AudioInsights.Icon.SoundDashboard.Pin"), NAME_None, TAttribute<EVisibility>::CreateLambda([this]() { return SelectionIncludesUnpinnedItem() ? EVisibility::Collapsed : EVisibility::Visible; }) )
1614 Ветка препроцессора — #if WITH_EDITOR
1615   Вызывает MenuBuilder.AddMenuEntry(Commands.GetBrowseCommand(), NAME_None, TAttribute<FText>(), TAttribute<FText>(), FSlateStyle::Get().CreateIcon("AudioInsights.Icon.SoundDashboard.Browse"))
1616   Вызывает MenuBuilder.AddMenuEntry(Commands.GetEditCommand(), NAME_None, TAttribute<FText>(), TAttribute<FText>(), FSlateStyle::Get().CreateIcon("AudioInsights.Icon.SoundDashboard.Edit"))
1620 Вызывает MenuBuilder.EndSection()
1622 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-100814"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::OnConstructContextMenu::__anonbc6d63262b02

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 1601 · function

```
UE::Audio::Insights::FSoundDashboardViewFactory::OnConstructContextMenu::__anonbc6d63262b02()
```

Лямбда AST · строки 1601–1601

```
1601 Захват лямбды — [this]
1601 Возвращает SelectionIncludesUnpinnedItem() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-100815"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::OnConstructContextMenu::__anonbc6d63262c02

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 1611 · function

```
UE::Audio::Insights::FSoundDashboardViewFactory::OnConstructContextMenu::__anonbc6d63262c02()
```

Лямбда AST · строки 1611–1611

```
1611 Захват лямбды — [this]
1611 Возвращает SelectionIncludesUnpinnedItem() ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-100816"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::OnSelectionChanged

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 1625 · function

```
void UE::Audio::Insights::FSoundDashboardViewFactory::OnSelectionChanged(TSharedPtr<IDashboardDataTreeViewEntry> SelectedItem,ESelectInfo::Type SelectInfo)
```

AST · строки 1625–1646

```
1627 Если (!FilteredEntriesListView.IsValid())
1629   Завершает вызов без значения
1632 Вызывает OnUpdatePlotSelection.Broadcast(FilteredEntriesListView->GetSelectedItems())
1634 Ветка препроцессора — #if WITH_EDITOR
1635   Объявляет — FAudioInsightsDetailsSelectionManager& SelectionManager = IAudioInsightsModule::GetChecked().GetDetailsSelectionManager();
1636   Объявляет — const TArray<TObjectPtr<UObject>> Assets = GetSelectedEditableAssets();
1637   Если (Assets.Num() > 0)
1639     Вызывает SelectionManager.SetSelectedAsset(Assets[0])
1641   Иначе
1641     Если (SelectInfo != ESelectInfo::Type::Direct)
1643       Вызывает SelectionManager.ClearSelection()
```

<a id="sym-100817"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::OnDataRowKeyInput

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 1648 · function

```
FReply UE::Audio::Insights::FSoundDashboardViewFactory::OnDataRowKeyInput(const FGeometry & InGeometry,const FKeyEvent & InKeyEvent) const
```

AST · строки 1648–1651

```
1650 Возвращает (CommandList && CommandList->ProcessCommandBindings(InKeyEvent)) ? FReply::Handled() : FReply::Unhandled()
```

<a id="sym-100818"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::GetHeaderRowColumns

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 1653 · function

```
const TMap<FName,FTraceTreeDashboardViewFactory::FHeaderRowColumnData> & UE::Audio::Insights::FSoundDashboardViewFactory::GetHeaderRowColumns() const
```

Границы Ctags с фрагментами · строки 1653–1870

```
1655 Объявляет — using namespace FSoundDashboardViewFactoryPrivate;
1657 Объявляет — FSoundDashboardVisibleColumns VisibleColumns = InitVisibleColumnSettings.IsSet() ? InitVisibleColumnSettings.GetValue() : FSoundDashboardVisibleColumns();
1659 Объявляет — static const TMap<FName, FTraceTreeDashboardViewFactory::FHeaderRowColumnData> HeaderRowColumnData = { #if WITH_EDITOR { MuteColumnName, { .DisplayName = MuteColumnDisplayName, .IconName = "AudioInsights.Icon.SoundDashboard.Mute", .TooltipText = MuteColumnTooltip, .bShowDisplayName = false, .bDefaultHidden = !VisibleColumns.GetIsVisible(MuteColumnName), .FixedWidth = 30.0f, .Alignment = EHorizontalAlignment::HAlign_Center } }, { SoloColumnName, { .DisplayName = SoloColumnDisplayName, .IconName = "AudioInsights.Icon.SoundDashboard.Solo", .TooltipText = SoloColumnTooltip, .bShowDisplayName = false, .bDefaultHidden = !VisibleColumns.GetIsVisible(SoloColumnName), .FixedWidth = 30.0f, .Alignment = EHorizontalAlignment::HAlign_Center } }, #endif { PlotColumnName, { .DisplayName = PlotColumnDisplayName, .IconName = "AudioInsights.Icon.SoundDashboard.Plots", .TooltipText = PlotColumnTooltip, .bShowDisplayName = false, .bDefaultHidden = !VisibleColumns.GetIsVisible(PlotColumnName), .FixedWidth = 30.0f, .Alignment = EHorizontalAlignment::HAlign_Center } }, { NameColumnName, { .DisplayName = NameColumnDisplayName, .IconName = NAME_None, .TooltipText = NameColumnTooltip, .bShowDisplayName = true, .bDefaultHidden = !VisibleColumns.GetIsVisible(NameColumnName), .FillWidth = 0.5f, .Alignment = EHorizontalAlignment::HAlign_Left } }, { PlayOrderColumnName, { .DisplayName = PlayOrderColumnDisplayName, .IconName = NAME_None, .TooltipText = PlayOrderColumnTooltip, .bShowDisplayName = true, .bDefaultHidden = !VisibleColumns.GetIsVisible(PlayOrderColumnName), .FillWidth = 0.1f, .Alignment = EHorizontalAlignment::HAlign_Left } }, { PriorityColumnName, { .DisplayName = PriorityColumnDisplayName, .IconName = NAME_None, .TooltipText = PriorityColumnTooltip, .bShowDisplayName = true, .bDefaultHidden = !VisibleColumns.GetIsVisible(PriorityColumnName), .FillWidth = 0.08f, .Alignment = EHorizontalAlignment::HAlign_Left } }, { DistanceColumnName, { .DisplayName = DistanceColumnDisplayName, .IconName = NAME_None, .TooltipText = DistanceColumnTooltip, .bShowDisplayName = true, .bDefaultHidden = !VisibleColumns.GetIsVisible(DistanceColumnName), .FillWidth = 0.1f, .Alignment = EHorizontalAlignment::HAlign_Left } }, { DistanceAttenuationColumnName, { .DisplayName = DistanceAttenuationColumnDisplayName, .IconName = NAME_None, .TooltipText = DistanceAttenuationColumnTooltip, .bShowDisplayName = true, .bDefaultHidden = !VisibleColumns.GetIsVisible(DistanceAttenuationColumnName), .FillWidth = 0.1f, .Alignment = EHorizontalAlignment::HAlign_Left } }, { AmplitudeColumnName, { .DisplayName = AmplitudeColumnDisplayName, .IconName = NAME_None, .TooltipText = AmplitudeColumnTooltip, .bShowDisplayName = true, .bDefaultHidden = !VisibleColumns.GetIsVisible(AmplitudeColumnName), .FillWidth = 0.12f, .Alignment = EHorizontalAlignment::HAlign_Left } }, { VolumeColumnName, { .DisplayName = VolumeColumnDisplayName, .IconName = NAME_None, .TooltipText = VolumeColumnTooltip, .bShowDisplayName = true, .bDefaultHidden = !VisibleColumns.GetIsVisible(VolumeColumnName), .FillWidth = 0.1f, .Alignment = EHorizontalAlignment::HAlign_Left } }, { LPFFreqColumnName, { .DisplayName = LPFFreqColumnDisplayName, .IconName = NAME_None, .TooltipText = LPFFreqColumnTooltip, .bShowDisplayName = true, .bDefaultHidden = !VisibleColumns.GetIsVisible(LPFFreqColumnName), .FillWidth = 0.1f, .Alignment = EHorizontalAlignment::HAlign_Left } }, { HPFFreqColumnName, { .DisplayName = HPFFreqColumnDisplayName, .IconName = NAME_None, .TooltipText = HPFFreqColumnTooltip, .bShowDisplayName = true, .bDefaultHidden = !VisibleColumns.GetIsVisible(HPFFreqColumnName), .FillWidth = 0.1f, .Alignment = EHorizontalAlignment::HAlign_Left } }, { PitchColumnName, { .DisplayName = PitchColumnDisplayName, .IconName = NAME_None, .TooltipText = PitchColumnTooltip, .bShowDisplayName = true, .bDefaultHidden = !VisibleColumns.GetIsVisible(PitchColumnName), .FillWidth = 0.1f, .Alignment = EHorizontalAlignment::HAlign_Left } }, { RelativeRenderCostColumnName, { .DisplayName = RelativeRenderCostColumnDisplayName, .IconName = NAME_None, .TooltipText = RelativeRenderCostColumnTooltip, .bShowDisplayName = true, .bDefaultHidden = !VisibleColumns.GetIsVisible(RelativeRenderCostColumnName), .FillWidth = 0.1f, .Alignment = EHorizontalAlignment::HAlign_Left } }, { ActorLabelColumnName, { .DisplayName = ActorLabelColumnDisplayName, .IconName = NAME_None, .TooltipText = ActorLabelColumnTooltip, .bShowDisplayName = true, .bDefaultHidden = !VisibleColumns.GetIsVisible(ActorLabelColumnName), .FillWidth = 0.1f, .Alignment = EHorizontalAlignment::HAlign_Left } }, { AudioComponentNameColumnName, { .DisplayName = AudioComponentNameColumnDisplayName, .IconName = NAME_None, .TooltipText = AudioComponentNameColumnTooltip, .bShowDisplayName = true, .bDefaultHidden = !VisibleColumns.GetIsVisible(AudioComponentNameColumnName), .FillWidth = 0.1f, .Alignment = EHorizontalAlignment::HAlign_Left } }, { CategoryColumnName, { .DisplayName = CategoryColumnDisplayName, .IconName = NAME_None, .TooltipText = CategoryColumnTooltip, .bShowDisplayName = true, .bDefaultHidden = !VisibleColumns.GetIsVisible(CategoryColumnName), .FillWidth = 0.1f, .Alignment = EHorizontalAlignment::HAlign_Left } } };
1869 Возвращает HeaderRowColumnData
```

<a id="sym-100819"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::OnHiddenColumnsListChanged

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 1872 · function

```
void UE::Audio::Insights::FSoundDashboardViewFactory::OnHiddenColumnsListChanged()
```

AST · строки 1872–1878

```
1874 Если (VisibleColumnsSettingsMenu.IsValid())
1876   Вызывает VisibleColumnsSettingsMenu->OnHiddenColumnsListChanged()
```

<a id="sym-100820"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::GetColumns

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 1880 · function

```
const TMap<FName,FTraceTreeDashboardViewFactory::FColumnData> & UE::Audio::Insights::FSoundDashboardViewFactory::GetColumns() const
```

Границы Ctags с фрагментами · строки 1880–2150

```
1882 Объявляет — using namespace FSoundDashboardViewFactoryPrivate;
1884 Объявляет — static const TMap<FName, FTraceTreeDashboardViewFactory::FColumnData> ColumnData = { #if WITH_EDITOR { MuteColumnName, { .GetIconName = [](const IDashboardDataTreeViewEntry& InData) { return "AudioInsights.Icon.SoundDashboard.Mute"; } } }, { SoloColumnName, { .GetIconName = [](const IDashboardDataTreeViewEntry& InData) { return "AudioInsights.Icon.SoundDashboard.Solo"; } } }, #endif { PlotColumnName, { .GetIconName = [this](const IDashboardDataTreeViewEntry& InData) { return "AudioInsights.Icon.SoundDashboard.Plots"; } } }, { NameColumnName, { .GetDisplayValue = [](const IDashboardDataTreeViewEntry& InData) { const FSoundDashboardEntry& SoundDashboardEntry = CastEntry(InData); return SoundDashboardEntry.GetDisplayName(); }, .GetIconName = [](const IDashboardDataTreeViewEntry& InData) -> FName { const FSoundDashboardEntry& SoundDashboardEntry = CastEntry(InData); switch (SoundDashboardEntry.EntryType) { case ESoundDashboardEntryType::MetaSound: return FName("AudioInsights.Icon.SoundDashboard.MetaSound"); case ESoundDashboardEntryType::SoundCue: return FName("AudioInsights.Icon.SoundDashboard.SoundCue"); case ESoundDashboardEntryType::ProceduralSource: return FName("AudioInsights.Icon.SoundDashboard.ProceduralSource"); case ESoundDashboardEntryType::SoundWave: return FName("AudioInsights.Icon.SoundDashboard.SoundWave"); case ESoundDashboardEntryType::SoundCueTemplate: return FName("AudioInsights.Icon.SoundDashboard.SoundCue"); case ESoundDashboardEntryType::Pinned: return FName("AudioInsights.Icon.SoundDashboard.Pin"); case ESoundDashboardEntryType::None: default: break; } return NAME_None; } } }, { PlayOrderColumnName, { .GetDisplayValue = [](const IDashboardDataTreeViewEntry& InData) { const FSoundDashboardEntry& SoundDashboardEntry = CastEntry(InData); if (SoundDashboardEntry.bIsCategory) { return FText::GetEmpty(); } if (SoundDashboardEntry.WaveInstancePlayOrder == INDEX_NONE) { return FText::AsNumber(SoundDashboardEntry.ActiveSoundPlayOrder); } return FText::Format(LOCTEXT("AudioDashboard_Sounds_WaveInstancePlayOrderFormat", "{0}, {1}"), SoundDashboardEntry.ActiveSoundPlayOrder, SoundDashboardEntry.WaveInstancePlayOrder); } } }, { PriorityColumnName, { .GetDisplayValue = [](const IDashboardDataTreeViewEntry& InData) { const FSoundDashboardEntry& SoundDashboardEntry = CastEntry(InData); if (SoundDashboardEntry.bIsCategory) { return FText::GetEmpty(); } const float PriorityValue = SoundDashboardEntry.PriorityDataPoint; return SoundMessageUtils::IsPriorityValueSetToMax(PriorityValue) ? LOCTEXT("AudioDashboard_Sounds_Max", "MAX") : FText::AsNumber(PriorityValue, FSlateStyle::Get().GetLinearVolumeFloatFormat()); } } }, { DistanceColumnName, { .GetDisplayValue = [](const IDashboardDataTreeViewEntry& InData) { const FSoundDashboardEntry& SoundDashboardEntry = CastEntry(InData); if (SoundDashboardEntry.bIsCategory) { return FText::GetEmpty(); } return FText::AsNumber(SoundDashboardEntry.DistanceDataPoint, FSlateStyle::Get().GetDistanceFloatFormat()); } } }, { DistanceAttenuationColumnName, { .GetDisplayValue = [](const IDashboardDataTreeViewEntry& InData) { const FSoundDashboardEntry& SoundDashboardEntry = CastEntry(InData); if (SoundDashboardEntry.bIsCategory) { return FText::GetEmpty(); } return FText::AsNumber(SoundDashboardEntry.DistanceAttenuationDataPoint, FSlateStyle::Get().GetLinearVolumeFloatFormat()); } } }, { AmplitudeColumnName, { .GetDisplayValue = [this](const IDashboardDataTreeViewEntry& InData) { const FSoundDashboardEntry& SoundDashboardEntry = CastEntry(InData); if (SoundDashboardEntry.bIsCategory) { return FText::GetEmpty(); } const float AmplitudeValue = SoundDashboardEntry.AmplitudeDataPoint; return bDisplayAmpPeakInDb ? AudioInsightsUtils::ConvertToDecibelsText(AmplitudeValue) : FText::AsNumber(AmplitudeValue, FSlateStyle::Get().GetLinearVolumeFloatFormat()); } } }, { VolumeColumnName, { .GetDisplayValue = [](const IDashboardDataTreeViewEntry& InData) { const FSoundDashboardEntry& SoundDashboardEntry = CastEntry(InData); if (SoundDashboardEntry.bIsCategory) { return FText::GetEmpty(); } return FText::AsNumber(SoundDashboardEntry.VolumeDataPoint, FSlateStyle::Get().GetLinearVolumeFloatFormat()); } } }, { LPFFreqColumnName, { .GetDisplayValue = [](const IDashboardDataTreeViewEntry& InData) { const FSoundDashboardEntry& SoundDashboardEntry = CastEntry(InData); if (SoundDashboardEntry.bIsCategory) { return FText::GetEmpty(); } return FText::AsNumber(SoundDashboardEntry.LPFFreqDataPoint, FSlateStyle::Get().GetFreqFloatFormat()); } } }, { HPFFreqColumnName, { .GetDisplayValue = [](const IDashboardDataTreeViewEntry& InData) { const FSoundDashboardEntry& SoundDashboardEntry = CastEntry(InData); if (SoundDashboardEntry.bIsCategory) { return FText::GetEmpty(); } return FText::AsNumber(SoundDashboardEntry.HPFFreqDataPoint, FSlateStyle::Get().GetFreqFloatFormat()); } } }, { PitchColumnName, { .GetDisplayValue = [](const IDashboardDataTreeViewEntry& InData) { const FSoundDashboardEntry& SoundDashboardEntry = CastEntry(InData); if (SoundDashboardEntry.bIsCategory) { return FText::GetEmpty(); } return FText::AsNumber(SoundDashboardEntry.PitchDataPoint, FSlateStyle::Get().GetPitchFloatFormat()); } } }, { RelativeRenderCostColumnName, { .GetDisplayValue = [](const IDashboardDataTreeViewEntry& InData) { const FSoundDashboardEntry& SoundDashboardEntry = CastEntry(InData); if (SoundDashboardEntry.bIsCategory) { return FText::GetEmpty(); } return FText::AsNumber(SoundDashboardEntry.RelativeRenderCostDataPoint, FSlateStyle::Get().GetRelativeRenderCostFormat()); } } }, { ActorLabelColumnName, { .GetDisplayValue = [](const IDashboardDataTreeViewEntry& InData) { const FSoundDashboardEntry& SoundDashboardEntry = CastEntry(InData); return SoundDashboardEntry.ActorLabel; } } }, { AudioComponentNameColumnName, { .GetDisplayValue = [](const IDashboardDataTreeViewEntry& InData) { const FSoundDashboardEntry& SoundDashboardEntry = CastEntry(InData); return SoundDashboardEntry.AudioComponentName; } } }, { CategoryColumnName, { .GetDisplayValue = [](const IDashboardDataTreeViewEntry& InData) { const FSoundDashboardEntry& SoundDashboardEntry = CastEntry(InData); return SoundDashboardEntry.CategoryName; } } } };
2149 Возвращает ColumnData
```

<a id="sym-100821"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::GetColumns::__anonbc6d63262d02

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 1891 · function

```
UE::Audio::Insights::FSoundDashboardViewFactory::GetColumns::__anonbc6d63262d02()
```

Лямбда AST · строки 1891–1893

```
1890 Захват лямбды — []
1892 Возвращает "AudioInsights.Icon.SoundDashboard.Mute"
```

<a id="sym-100822"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::GetColumns::__anonbc6d63262e02

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 1900 · function

```
UE::Audio::Insights::FSoundDashboardViewFactory::GetColumns::__anonbc6d63262e02()
```

Лямбда AST · строки 1900–1902

```
1899 Захват лямбды — []
1901 Возвращает "AudioInsights.Icon.SoundDashboard.Solo"
```

<a id="sym-100823"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::GetColumns::__anonbc6d63262f02

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 1910 · function

```
UE::Audio::Insights::FSoundDashboardViewFactory::GetColumns::__anonbc6d63262f02()
```

Лямбда AST · строки 1910–1912

```
1909 Захват лямбды — [this]
1911 Возвращает "AudioInsights.Icon.SoundDashboard.Plots"
```

<a id="sym-100824"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::GetColumns::__anonbc6d63263002

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 1919 · function

```
UE::Audio::Insights::FSoundDashboardViewFactory::GetColumns::__anonbc6d63263002()
```

Лямбда AST · строки 1919–1923

```
1918 Захват лямбды — []
1920 Объявляет — const FSoundDashboardEntry& SoundDashboardEntry = CastEntry(InData);
1922 Возвращает SoundDashboardEntry.GetDisplayName()
```

<a id="sym-100825"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::GetColumns::__anonbc6d63263102

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 1925 · function

```
FName UE::Audio::Insights::FSoundDashboardViewFactory::GetColumns::__anonbc6d63263102()
```

Лямбда AST · строки 1925–1948

```
1924 Захват лямбды — []
1926 Объявляет — const FSoundDashboardEntry& SoundDashboardEntry = CastEntry(InData);
1928 Выбор ветви — switch (SoundDashboardEntry.EntryType)
1930   Ветка ESoundDashboardEntryType::MetaSound
1931     Возвращает FName("AudioInsights.Icon.SoundDashboard.MetaSound")
1932   Ветка ESoundDashboardEntryType::SoundCue
1933     Возвращает FName("AudioInsights.Icon.SoundDashboard.SoundCue")
1934   Ветка ESoundDashboardEntryType::ProceduralSource
1935     Возвращает FName("AudioInsights.Icon.SoundDashboard.ProceduralSource")
1936   Ветка ESoundDashboardEntryType::SoundWave
1937     Возвращает FName("AudioInsights.Icon.SoundDashboard.SoundWave")
1938   Ветка ESoundDashboardEntryType::SoundCueTemplate
1939     Возвращает FName("AudioInsights.Icon.SoundDashboard.SoundCue")
1940   Ветка ESoundDashboardEntryType::Pinned
1941     Возвращает FName("AudioInsights.Icon.SoundDashboard.Pin")
1942   Ветка ESoundDashboardEntryType::None
1943   Ветка default
1944     Выходит из ближайшего цикла или switch — break;
1947 Возвращает NAME_None
```

<a id="sym-100826"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::GetColumns::__anonbc6d63263202

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 1955 · function

```
UE::Audio::Insights::FSoundDashboardViewFactory::GetColumns::__anonbc6d63263202()
```

Лямбда AST · строки 1955–1968

```
1954 Захват лямбды — []
1956 Объявляет — const FSoundDashboardEntry& SoundDashboardEntry = CastEntry(InData);
1957 Если (SoundDashboardEntry.bIsCategory)
1959   Возвращает FText::GetEmpty()
1962 Если (SoundDashboardEntry.WaveInstancePlayOrder == INDEX_NONE)
1964   Возвращает FText::AsNumber(SoundDashboardEntry.ActiveSoundPlayOrder)
1967 Возвращает FText::Format(LOCTEXT("AudioDashboard_Sounds_WaveInstancePlayOrderFormat", "{0}, {1}"), SoundDashboardEntry.ActiveSoundPlayOrder, SoundDashboardEntry.WaveInstancePlayOrder)
```

<a id="sym-100827"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::GetColumns::__anonbc6d63263302

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 1975 · function

```
UE::Audio::Insights::FSoundDashboardViewFactory::GetColumns::__anonbc6d63263302()
```

Лямбда AST · строки 1975–1987

```
1974 Захват лямбды — []
1976 Объявляет — const FSoundDashboardEntry& SoundDashboardEntry = CastEntry(InData);
1977 Если (SoundDashboardEntry.bIsCategory)
1979   Возвращает FText::GetEmpty()
1982 Объявляет — const float PriorityValue = SoundDashboardEntry.PriorityDataPoint;
1984 Возвращает SoundMessageUtils::IsPriorityValueSetToMax(PriorityValue) ? LOCTEXT("AudioDashboard_Sounds_Max", "MAX") : FText::AsNumber(PriorityValue, FSlateStyle::Get().GetLinearVolumeFloatFormat())
```

<a id="sym-100828"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::GetColumns::__anonbc6d63263402

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 1994 · function

```
UE::Audio::Insights::FSoundDashboardViewFactory::GetColumns::__anonbc6d63263402()
```

Лямбда AST · строки 1994–2002

```
1993 Захват лямбды — []
1995 Объявляет — const FSoundDashboardEntry& SoundDashboardEntry = CastEntry(InData);
1996 Если (SoundDashboardEntry.bIsCategory)
1998   Возвращает FText::GetEmpty()
2001 Возвращает FText::AsNumber(SoundDashboardEntry.DistanceDataPoint, FSlateStyle::Get().GetDistanceFloatFormat())
```

<a id="sym-100829"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::GetColumns::__anonbc6d63263502

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 2009 · function

```
UE::Audio::Insights::FSoundDashboardViewFactory::GetColumns::__anonbc6d63263502()
```

Лямбда AST · строки 2009–2017

```
2008 Захват лямбды — []
2010 Объявляет — const FSoundDashboardEntry& SoundDashboardEntry = CastEntry(InData);
2011 Если (SoundDashboardEntry.bIsCategory)
2013   Возвращает FText::GetEmpty()
2016 Возвращает FText::AsNumber(SoundDashboardEntry.DistanceAttenuationDataPoint, FSlateStyle::Get().GetLinearVolumeFloatFormat())
```

<a id="sym-100830"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::GetColumns::__anonbc6d63263602

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 2024 · function

```
UE::Audio::Insights::FSoundDashboardViewFactory::GetColumns::__anonbc6d63263602()
```

Лямбда AST · строки 2024–2036

```
2023 Захват лямбды — [this]
2025 Объявляет — const FSoundDashboardEntry& SoundDashboardEntry = CastEntry(InData);
2026 Если (SoundDashboardEntry.bIsCategory)
2028   Возвращает FText::GetEmpty()
2031 Объявляет — const float AmplitudeValue = SoundDashboardEntry.AmplitudeDataPoint;
2033 Возвращает bDisplayAmpPeakInDb ? AudioInsightsUtils::ConvertToDecibelsText(AmplitudeValue) : FText::AsNumber(AmplitudeValue, FSlateStyle::Get().GetLinearVolumeFloatFormat())
```

<a id="sym-100831"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::GetColumns::__anonbc6d63263702

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 2043 · function

```
UE::Audio::Insights::FSoundDashboardViewFactory::GetColumns::__anonbc6d63263702()
```

Лямбда AST · строки 2043–2051

```
2042 Захват лямбды — []
2044 Объявляет — const FSoundDashboardEntry& SoundDashboardEntry = CastEntry(InData);
2045 Если (SoundDashboardEntry.bIsCategory)
2047   Возвращает FText::GetEmpty()
2050 Возвращает FText::AsNumber(SoundDashboardEntry.VolumeDataPoint, FSlateStyle::Get().GetLinearVolumeFloatFormat())
```

<a id="sym-100832"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::GetColumns::__anonbc6d63263802

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 2058 · function

```
UE::Audio::Insights::FSoundDashboardViewFactory::GetColumns::__anonbc6d63263802()
```

Лямбда AST · строки 2058–2066

```
2057 Захват лямбды — []
2059 Объявляет — const FSoundDashboardEntry& SoundDashboardEntry = CastEntry(InData);
2060 Если (SoundDashboardEntry.bIsCategory)
2062   Возвращает FText::GetEmpty()
2065 Возвращает FText::AsNumber(SoundDashboardEntry.LPFFreqDataPoint, FSlateStyle::Get().GetFreqFloatFormat())
```

<a id="sym-100833"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::GetColumns::__anonbc6d63263902

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 2073 · function

```
UE::Audio::Insights::FSoundDashboardViewFactory::GetColumns::__anonbc6d63263902()
```

Лямбда AST · строки 2073–2081

```
2072 Захват лямбды — []
2074 Объявляет — const FSoundDashboardEntry& SoundDashboardEntry = CastEntry(InData);
2075 Если (SoundDashboardEntry.bIsCategory)
2077   Возвращает FText::GetEmpty()
2080 Возвращает FText::AsNumber(SoundDashboardEntry.HPFFreqDataPoint, FSlateStyle::Get().GetFreqFloatFormat())
```

<a id="sym-100834"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::GetColumns::__anonbc6d63263a02

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 2088 · function

```
UE::Audio::Insights::FSoundDashboardViewFactory::GetColumns::__anonbc6d63263a02()
```

Лямбда AST · строки 2088–2096

```
2087 Захват лямбды — []
2089 Объявляет — const FSoundDashboardEntry& SoundDashboardEntry = CastEntry(InData);
2090 Если (SoundDashboardEntry.bIsCategory)
2092   Возвращает FText::GetEmpty()
2095 Возвращает FText::AsNumber(SoundDashboardEntry.PitchDataPoint, FSlateStyle::Get().GetPitchFloatFormat())
```

<a id="sym-100835"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::GetColumns::__anonbc6d63263b02

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 2103 · function

```
UE::Audio::Insights::FSoundDashboardViewFactory::GetColumns::__anonbc6d63263b02()
```

Лямбда AST · строки 2103–2111

```
2102 Захват лямбды — []
2104 Объявляет — const FSoundDashboardEntry& SoundDashboardEntry = CastEntry(InData);
2105 Если (SoundDashboardEntry.bIsCategory)
2107   Возвращает FText::GetEmpty()
2110 Возвращает FText::AsNumber(SoundDashboardEntry.RelativeRenderCostDataPoint, FSlateStyle::Get().GetRelativeRenderCostFormat())
```

<a id="sym-100836"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::GetColumns::__anonbc6d63263c02

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 2118 · function

```
UE::Audio::Insights::FSoundDashboardViewFactory::GetColumns::__anonbc6d63263c02()
```

Лямбда AST · строки 2118–2122

```
2117 Захват лямбды — []
2119 Объявляет — const FSoundDashboardEntry& SoundDashboardEntry = CastEntry(InData);
2121 Возвращает SoundDashboardEntry.ActorLabel
```

<a id="sym-100837"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::GetColumns::__anonbc6d63263d02

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 2129 · function

```
UE::Audio::Insights::FSoundDashboardViewFactory::GetColumns::__anonbc6d63263d02()
```

Лямбда AST · строки 2129–2133

```
2128 Захват лямбды — []
2130 Объявляет — const FSoundDashboardEntry& SoundDashboardEntry = CastEntry(InData);
2132 Возвращает SoundDashboardEntry.AudioComponentName
```

<a id="sym-100838"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::GetColumns::__anonbc6d63263e02

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 2140 · function

```
UE::Audio::Insights::FSoundDashboardViewFactory::GetColumns::__anonbc6d63263e02()
```

Лямбда AST · строки 2140–2144

```
2139 Захват лямбды — []
2141 Объявляет — const FSoundDashboardEntry& SoundDashboardEntry = CastEntry(InData);
2143 Возвращает SoundDashboardEntry.CategoryName
```

<a id="sym-100839"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::SortTable

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 2152 · function

```
void UE::Audio::Insights::FSoundDashboardViewFactory::SortTable()
```

AST · строки 2152–2384

```
2154 Объявляет — using namespace FSoundDashboardViewFactoryPrivate;
2156 Вызывает FilterText()
2158 Вызывает UpdatePinnedSection()
2160 Объявляет — auto SortByPlayOrder = [](const FSoundDashboardEntry& First, const FSoundDashboardEntry& Second) { if (First.ActiveSoundPlayOrder == Second.ActiveSoundPlayOrder) { return First.WaveInstancePlayOrder < Second.WaveInstancePlayOrder; } return First.ActiveSoundPlayOrder < Second.ActiveSoundPlayOrder; };
2170 Объявляет — auto SortByName = [&SortByPlayOrder](const FSoundDashboardEntry& First, const FSoundDashboardEntry& Second) { const int32 Comparison = First.GetDisplayName().CompareToCaseIgnored(Second.GetDisplayName()); if (Comparison == 0) { return SortByPlayOrder(First, Second); } return Comparison < 0; };
2181 Объявляет — auto SortByPriority = [&SortByPlayOrder](const FSoundDashboardEntry& First, const FSoundDashboardEntry& Second) { const float ComparisonDiff = First.PriorityDataPoint - Second.PriorityDataPoint; if (FMath::IsNearlyZero(ComparisonDiff, UE_KINDA_SMALL_NUMBER)) { return SortByPlayOrder(First, Second); } return ComparisonDiff < 0.0f; };
2192 Объявляет — auto SortByDistance = [&SortByPlayOrder](const FSoundDashboardEntry& First, const FSoundDashboardEntry& Second) { const float ComparisonDiff = First.DistanceDataPoint- Second.DistanceDataPoint; if (FMath::IsNearlyZero(ComparisonDiff, UE_KINDA_SMALL_NUMBER)) { return SortByPlayOrder(First, Second); } return ComparisonDiff < 0.0f; };
2203 Объявляет — auto SortByDistanceAttenuation = [&SortByPlayOrder](const FSoundDashboardEntry& First, const FSoundDashboardEntry& Second) { const float ComparisonDiff = First.DistanceAttenuationDataPoint - Second.DistanceAttenuationDataPoint; if (FMath::IsNearlyZero(ComparisonDiff, UE_KINDA_SMALL_NUMBER)) { return SortByPlayOrder(First, Second); } return ComparisonDiff < 0.0f; };
2214 Объявляет — auto SortByLPFFreq = [&SortByPlayOrder](const FSoundDashboardEntry& First, const FSoundDashboardEntry& Second) { const float ComparisonDiff = First.LPFFreqDataPoint - Second.LPFFreqDataPoint; if (FMath::IsNearlyZero(ComparisonDiff, UE_KINDA_SMALL_NUMBER)) { return SortByPlayOrder(First, Second); } return ComparisonDiff < 0.0f; };
2225 Объявляет — auto SortByHPFFreq = [&SortByPlayOrder](const FSoundDashboardEntry& First, const FSoundDashboardEntry& Second) { const float ComparisonDiff = First.HPFFreqDataPoint - Second.HPFFreqDataPoint; if (FMath::IsNearlyZero(ComparisonDiff, UE_KINDA_SMALL_NUMBER)) { return SortByPlayOrder(First, Second); } return ComparisonDiff < 0.0f; };
2236 Объявляет — auto SortByAmplitude = [&SortByPlayOrder](const FSoundDashboardEntry& First, const FSoundDashboardEntry& Second) { const float ComparisonDiff = First.AmplitudeDataPoint - Second.AmplitudeDataPoint; if (FMath::IsNearlyZero(ComparisonDiff, UE_KINDA_SMALL_NUMBER)) { return SortByPlayOrder(First, Second); } return ComparisonDiff < 0.0f; };
2247 Объявляет — auto SortByVolume = [&SortByPlayOrder](const FSoundDashboardEntry& First, const FSoundDashboardEntry& Second) { const float ComparisonDiff = First.VolumeDataPoint - Second.VolumeDataPoint; if (FMath::IsNearlyZero(ComparisonDiff, UE_KINDA_SMALL_NUMBER)) { return SortByPlayOrder(First, Second); } return ComparisonDiff < 0.0f; };
2258 Объявляет — auto SortByPitch = [&SortByPlayOrder](const FSoundDashboardEntry& First, const FSoundDashboardEntry& Second) { const float ComparisonDiff = First.PitchDataPoint - Second.PitchDataPoint; if (FMath::IsNearlyZero(ComparisonDiff, UE_KINDA_SMALL_NUMBER)) { return SortByPlayOrder(First, Second); } return ComparisonDiff < 0.0f; };
2269 Объявляет — auto SortByRelativeRenderCost = [&SortByPlayOrder](const FSoundDashboardEntry& First, const FSoundDashboardEntry& Second) { const float ComparisonDiff = First.RelativeRenderCostDataPoint - Second.RelativeRenderCostDataPoint; if (FMath::IsNearlyZero(ComparisonDiff, UE_KINDA_SMALL_NUMBER)) { return SortByPlayOrder(First, Second); } return ComparisonDiff < 0.0f; };
2280 Объявляет — auto SortByActor = [&SortByPlayOrder](const FSoundDashboardEntry& First, const FSoundDashboardEntry& Second) { const int32 Comparison = First.ActorLabel.CompareToCaseIgnored(Second.ActorLabel); if (Comparison == 0) { return SortByPlayOrder(First, Second); } return Comparison < 0; };
2291 Объявляет — auto SortByAudioComponentName = [&SortByPlayOrder](const FSoundDashboardEntry& First, const FSoundDashboardEntry& Second) { const int32 Comparison = First.AudioComponentName.CompareToCaseIgnored(Second.AudioComponentName); if (Comparison == 0) { return SortByPlayOrder(First, Second); } return Comparison < 0; };
2302 Объявляет — auto SortByCategory = [&SortByPlayOrder](const FSoundDashboardEntry& First, const FSoundDashboardEntry& Second) { const int32 Comparison = First.CategoryName.CompareToCaseIgnored(Second.CategoryName); if (Comparison == 0) { return SortByPlayOrder(First, Second); } return Comparison < 0; };
2313 Если (SortByColumn == NameColumnName)
2315   Вызывает SortByPredicate(SortByName)
2317 Иначе
2317   Если (SortByColumn == PlayOrderColumnName)
2319     Вызывает SortByPredicate(SortByPlayOrder)
2321   Иначе
2321     Если (SortByColumn == PriorityColumnName)
2323       Вызывает SortByPredicate(SortByPriority)
2325     Иначе
2325       Если (SortByColumn == DistanceColumnName)
2327         Вызывает SortByPredicate(SortByDistance)
2329       Иначе
2329         Если (SortByColumn == DistanceAttenuationColumnName)
2331           Вызывает SortByPredicate(SortByDistanceAttenuation)
2333         Иначе
2333           Если (SortByColumn == AmplitudeColumnName)
2335             Вызывает SortByPredicate(SortByAmplitude)
2337           Иначе
2337             Если (SortByColumn == VolumeColumnName)
2339               Вызывает SortByPredicate(SortByVolume)
2341             Иначе
2341               Если (SortByColumn == LPFFreqColumnName)
2343                 Вызывает SortByPredicate(SortByLPFFreq)
2345               Иначе
2345                 Если (SortByColumn == HPFFreqColumnName)
2347                   Вызывает SortByPredicate(SortByHPFFreq)
2349                 Иначе
2349                   Если (SortByColumn == PitchColumnName)
2351                     Вызывает SortByPredicate(SortByPitch)
2353                   Иначе
2353                     Если (SortByColumn == RelativeRenderCostColumnName)
2355                       Вызывает SortByPredicate(SortByRelativeRenderCost)
2357                     Иначе
2357                       Если (SortByColumn == ActorLabelColumnName)
2359                         Вызывает SortByPredicate(SortByActor)
2361                       Иначе
2361                         Если (SortByColumn == AudioComponentNameColumnName)
2363                           Вызывает SortByPredicate(SortByAudioComponentName)
2365                         Иначе
2365                           Если (SortByColumn == CategoryColumnName)
2367                             Вызывает SortByPredicate(SortByCategory)
2370 Вызывает FullTree.Reset()
2372 Если (PinnedItemEntries.IsValid())
2374   Вызывает FullTree.Add(PinnedItemEntries->GetPinnedSectionEntry())
2377 Вызывает FullTree.Append(DataViewEntries)
2379 Если (bTreeViewModeChanged)
2381   Вызывает FilteredEntriesListView->RebuildList()
2382   Записывает в bTreeViewModeChanged значение false
```

<a id="sym-100840"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::SortTable::__anonbc6d63263f02

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 2161 · function

```
UE::Audio::Insights::FSoundDashboardViewFactory::SortTable::__anonbc6d63263f02(const FSoundDashboardEntry& First, const FSoundDashboardEntry& Second)
```

Лямбда AST · строки 2161–2168

```
2160 Захват лямбды — []
2162 Если (First.ActiveSoundPlayOrder == Second.ActiveSoundPlayOrder)
2164   Возвращает First.WaveInstancePlayOrder < Second.WaveInstancePlayOrder
2167 Возвращает First.ActiveSoundPlayOrder < Second.ActiveSoundPlayOrder
```

<a id="sym-100841"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::SortTable::__anonbc6d63264002

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 2171 · function

```
UE::Audio::Insights::FSoundDashboardViewFactory::SortTable::__anonbc6d63264002(const FSoundDashboardEntry& First, const FSoundDashboardEntry& Second)
```

Лямбда AST · строки 2171–2179

```
2170 Захват лямбды — [&SortByPlayOrder]
2172 Объявляет — const int32 Comparison = First.GetDisplayName().CompareToCaseIgnored(Second.GetDisplayName());
2173 Если (Comparison == 0)
2175   Возвращает SortByPlayOrder(First, Second)
2178 Возвращает Comparison < 0
```

<a id="sym-100842"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::SortTable::__anonbc6d63264102

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 2182 · function

```
UE::Audio::Insights::FSoundDashboardViewFactory::SortTable::__anonbc6d63264102(const FSoundDashboardEntry& First, const FSoundDashboardEntry& Second)
```

Лямбда AST · строки 2182–2190

```
2181 Захват лямбды — [&SortByPlayOrder]
2183 Объявляет — const float ComparisonDiff = First.PriorityDataPoint - Second.PriorityDataPoint;
2184 Если (FMath::IsNearlyZero(ComparisonDiff, UE_KINDA_SMALL_NUMBER))
2186   Возвращает SortByPlayOrder(First, Second)
2189 Возвращает ComparisonDiff < 0.0f
```

<a id="sym-100843"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::SortTable::__anonbc6d63264202

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 2193 · function

```
UE::Audio::Insights::FSoundDashboardViewFactory::SortTable::__anonbc6d63264202(const FSoundDashboardEntry& First, const FSoundDashboardEntry& Second)
```

Лямбда AST · строки 2193–2201

```
2192 Захват лямбды — [&SortByPlayOrder]
2194 Объявляет — const float ComparisonDiff = First.DistanceDataPoint- Second.DistanceDataPoint;
2195 Если (FMath::IsNearlyZero(ComparisonDiff, UE_KINDA_SMALL_NUMBER))
2197   Возвращает SortByPlayOrder(First, Second)
2200 Возвращает ComparisonDiff < 0.0f
```

<a id="sym-100844"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::SortTable::__anonbc6d63264302

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 2204 · function

```
UE::Audio::Insights::FSoundDashboardViewFactory::SortTable::__anonbc6d63264302(const FSoundDashboardEntry& First, const FSoundDashboardEntry& Second)
```

Лямбда AST · строки 2204–2212

```
2203 Захват лямбды — [&SortByPlayOrder]
2205 Объявляет — const float ComparisonDiff = First.DistanceAttenuationDataPoint - Second.DistanceAttenuationDataPoint;
2206 Если (FMath::IsNearlyZero(ComparisonDiff, UE_KINDA_SMALL_NUMBER))
2208   Возвращает SortByPlayOrder(First, Second)
2211 Возвращает ComparisonDiff < 0.0f
```

<a id="sym-100845"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::SortTable::__anonbc6d63264402

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 2215 · function

```
UE::Audio::Insights::FSoundDashboardViewFactory::SortTable::__anonbc6d63264402(const FSoundDashboardEntry& First, const FSoundDashboardEntry& Second)
```

Лямбда AST · строки 2215–2223

```
2214 Захват лямбды — [&SortByPlayOrder]
2216 Объявляет — const float ComparisonDiff = First.LPFFreqDataPoint - Second.LPFFreqDataPoint;
2217 Если (FMath::IsNearlyZero(ComparisonDiff, UE_KINDA_SMALL_NUMBER))
2219   Возвращает SortByPlayOrder(First, Second)
2222 Возвращает ComparisonDiff < 0.0f
```

<a id="sym-100846"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::SortTable::__anonbc6d63264502

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 2226 · function

```
UE::Audio::Insights::FSoundDashboardViewFactory::SortTable::__anonbc6d63264502(const FSoundDashboardEntry& First, const FSoundDashboardEntry& Second)
```

Лямбда AST · строки 2226–2234

```
2225 Захват лямбды — [&SortByPlayOrder]
2227 Объявляет — const float ComparisonDiff = First.HPFFreqDataPoint - Second.HPFFreqDataPoint;
2228 Если (FMath::IsNearlyZero(ComparisonDiff, UE_KINDA_SMALL_NUMBER))
2230   Возвращает SortByPlayOrder(First, Second)
2233 Возвращает ComparisonDiff < 0.0f
```

<a id="sym-100847"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::SortTable::__anonbc6d63264602

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 2237 · function

```
UE::Audio::Insights::FSoundDashboardViewFactory::SortTable::__anonbc6d63264602(const FSoundDashboardEntry& First, const FSoundDashboardEntry& Second)
```

Лямбда AST · строки 2237–2245

```
2236 Захват лямбды — [&SortByPlayOrder]
2238 Объявляет — const float ComparisonDiff = First.AmplitudeDataPoint - Second.AmplitudeDataPoint;
2239 Если (FMath::IsNearlyZero(ComparisonDiff, UE_KINDA_SMALL_NUMBER))
2241   Возвращает SortByPlayOrder(First, Second)
2244 Возвращает ComparisonDiff < 0.0f
```

<a id="sym-100848"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::SortTable::__anonbc6d63264702

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 2248 · function

```
UE::Audio::Insights::FSoundDashboardViewFactory::SortTable::__anonbc6d63264702(const FSoundDashboardEntry& First, const FSoundDashboardEntry& Second)
```

Лямбда AST · строки 2248–2256

```
2247 Захват лямбды — [&SortByPlayOrder]
2249 Объявляет — const float ComparisonDiff = First.VolumeDataPoint - Second.VolumeDataPoint;
2250 Если (FMath::IsNearlyZero(ComparisonDiff, UE_KINDA_SMALL_NUMBER))
2252   Возвращает SortByPlayOrder(First, Second)
2255 Возвращает ComparisonDiff < 0.0f
```

<a id="sym-100849"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::SortTable::__anonbc6d63264802

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 2259 · function

```
UE::Audio::Insights::FSoundDashboardViewFactory::SortTable::__anonbc6d63264802(const FSoundDashboardEntry& First, const FSoundDashboardEntry& Second)
```

Лямбда AST · строки 2259–2267

```
2258 Захват лямбды — [&SortByPlayOrder]
2260 Объявляет — const float ComparisonDiff = First.PitchDataPoint - Second.PitchDataPoint;
2261 Если (FMath::IsNearlyZero(ComparisonDiff, UE_KINDA_SMALL_NUMBER))
2263   Возвращает SortByPlayOrder(First, Second)
2266 Возвращает ComparisonDiff < 0.0f
```

<a id="sym-100850"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::SortTable::__anonbc6d63264902

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 2270 · function

```
UE::Audio::Insights::FSoundDashboardViewFactory::SortTable::__anonbc6d63264902(const FSoundDashboardEntry& First, const FSoundDashboardEntry& Second)
```

Лямбда AST · строки 2270–2278

```
2269 Захват лямбды — [&SortByPlayOrder]
2271 Объявляет — const float ComparisonDiff = First.RelativeRenderCostDataPoint - Second.RelativeRenderCostDataPoint;
2272 Если (FMath::IsNearlyZero(ComparisonDiff, UE_KINDA_SMALL_NUMBER))
2274   Возвращает SortByPlayOrder(First, Second)
2277 Возвращает ComparisonDiff < 0.0f
```

<a id="sym-100851"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::SortTable::__anonbc6d63264a02

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 2281 · function

```
UE::Audio::Insights::FSoundDashboardViewFactory::SortTable::__anonbc6d63264a02(const FSoundDashboardEntry& First, const FSoundDashboardEntry& Second)
```

Лямбда AST · строки 2281–2289

```
2280 Захват лямбды — [&SortByPlayOrder]
2282 Объявляет — const int32 Comparison = First.ActorLabel.CompareToCaseIgnored(Second.ActorLabel);
2283 Если (Comparison == 0)
2285   Возвращает SortByPlayOrder(First, Second)
2288 Возвращает Comparison < 0
```

<a id="sym-100852"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::SortTable::__anonbc6d63264b02

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 2292 · function

```
UE::Audio::Insights::FSoundDashboardViewFactory::SortTable::__anonbc6d63264b02(const FSoundDashboardEntry& First, const FSoundDashboardEntry& Second)
```

Лямбда AST · строки 2292–2300

```
2291 Захват лямбды — [&SortByPlayOrder]
2293 Объявляет — const int32 Comparison = First.AudioComponentName.CompareToCaseIgnored(Second.AudioComponentName);
2294 Если (Comparison == 0)
2296   Возвращает SortByPlayOrder(First, Second)
2299 Возвращает Comparison < 0
```

<a id="sym-100853"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::SortTable::__anonbc6d63264c02

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 2303 · function

```
UE::Audio::Insights::FSoundDashboardViewFactory::SortTable::__anonbc6d63264c02(const FSoundDashboardEntry& First, const FSoundDashboardEntry& Second)
```

Лямбда AST · строки 2303–2311

```
2302 Захват лямбды — [&SortByPlayOrder]
2304 Объявляет — const int32 Comparison = First.CategoryName.CompareToCaseIgnored(Second.CategoryName);
2305 Если (Comparison == 0)
2307   Возвращает SortByPlayOrder(First, Second)
2310 Возвращает Comparison < 0
```

<a id="sym-100854"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::IsColumnSortable

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 2386 · function

```
bool UE::Audio::Insights::FSoundDashboardViewFactory::IsColumnSortable(const FName & ColumnId) const
```

AST · строки 2386–2393

```
2388 Объявляет — using namespace FSoundDashboardViewFactoryPrivate;
2390 Возвращает ColumnId != SoloColumnName && ColumnId != MuteColumnName && ColumnId != PlotColumnName
```

<a id="sym-100855"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::ResetTreeData

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 2395 · function

```
bool UE::Audio::Insights::FSoundDashboardViewFactory::ResetTreeData()
```

AST · строки 2395–2417

```
2397 Объявляет — bool bDataReset = false;
2398 Если (!DataViewEntries.IsEmpty())
2400   Вызывает DataViewEntries.Empty()
2401   Записывает в bDataReset значение true
2404 Если (PinnedItemEntries.IsValid())
2406   Вызывает PinnedItemEntries.Reset()
2407   Записывает в bDataReset значение true
2410 Если (!FullTree.IsEmpty())
2412   Вызывает FullTree.Empty()
2413   Записывает в bDataReset значение true
2416 Возвращает bDataReset
```

<a id="sym-100856"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::ShouldAutoExpand

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 2419 · function

```
bool UE::Audio::Insights::FSoundDashboardViewFactory::ShouldAutoExpand(const TSharedPtr<IDashboardDataTreeViewEntry> & Item) const
```

AST · строки 2419–2439

```
2421 Объявляет — using namespace FSoundDashboardViewFactoryPrivate;
2423 Если (!Item.IsValid())
2425   Возвращает false
2428 Выбор ветви — switch (AutoExpandMode)
2430   Ветка ESoundDashboardAutoExpandOptions::Everything
2431     Возвращает true
2432   Ветка ESoundDashboardAutoExpandOptions::Nothing
2433     Возвращает false
2434   Ветка ESoundDashboardAutoExpandOptions::Categories
2435   Ветка default
2436     Объявляет — FSoundDashboardEntry& Entry = CastEntry(*Item);
2437     Возвращает Entry.bIsCategory
```

<a id="sym-100857"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::RecursiveSort

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 2441 · function

```
void UE::Audio::Insights::FSoundDashboardViewFactory::RecursiveSort(TArray<TSharedPtr<IDashboardDataTreeViewEntry>> & OutTree,TFunctionRef<bool (const FSoundDashboardEntry &,const FSoundDashboardEntry &)> Predicate)
```

AST · строки 2441–2481

```
2443 Объявляет — using namespace FSoundDashboardViewFactoryPrivate;
2445 Перебор — for (TSharedPtr<IDashboardDataTreeViewEntry>& Entry : OutTree)
2447   Если (Entry->Children.Num() > 0)
2449     Вызывает RecursiveSort(Entry->Children, Predicate)
2453 Перебор — for (const TSharedPtr<IDashboardDataTreeViewEntry>& Entry : OutTree)
2455   Объявляет — const FSoundDashboardEntry& EntryData = CastEntry(*Entry);
2456   Если (IsCategoryItem(*Entry))
2458     Завершает вызов без значения
2462 Объявляет — auto SortDashboardEntries = [this](const TSharedPtr<IDashboardDataTreeViewEntry>& First, const TSharedPtr<IDashboardDataTreeViewEntry>& Second, TFunctionRef<bool(const FSoundDashboardEntry&, const FSoundDashboardEntry&)> Predicate) { return Predicate(CastEntry(*First), CastEntry(*Second)); };
2467 Если (SortMode == EColumnSortMode::Ascending)
2469   Вызывает OutTree.Sort([&SortDashboardEntries, &Predicate](const TSharedPtr<IDashboardDataTreeViewEntry>& A, const TSharedPtr<IDashboardDataTreeViewEntry>& B) { return SortDashboardEntries(A, B, Predicate); })
2474 Иначе
2474   Если (SortMode == EColumnSortMode::Descending)
2476     Вызывает OutTree.Sort([&SortDashboardEntries, &Predicate](const TSharedPtr<IDashboardDataTreeViewEntry>& A, const TSharedPtr<IDashboardDataTreeViewEntry>& B) { return SortDashboardEntries(B, A, Predicate); })
```

<a id="sym-100858"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::RecursiveSort::__anonbc6d63264d02

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 2463 · function

```
UE::Audio::Insights::FSoundDashboardViewFactory::RecursiveSort::__anonbc6d63264d02(const TSharedPtr<IDashboardDataTreeViewEntry>& First, const TSharedPtr<IDashboardDataTreeViewEntry>& Second, TFunctionRef<bool(const FSoundDashboardEntry&, const FSoundDashboardEntry&)> Predicate)
```

Лямбда AST · строки 2463–2465

```
2462 Захват лямбды — [this]
2464 Возвращает Predicate(CastEntry(*First), CastEntry(*Second))
```

<a id="sym-100859"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::RecursiveSort::__anonbc6d63264e02

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 2470 · function

```
UE::Audio::Insights::FSoundDashboardViewFactory::RecursiveSort::__anonbc6d63264e02(const TSharedPtr<IDashboardDataTreeViewEntry>& A, const TSharedPtr<IDashboardDataTreeViewEntry>& B)
```

Лямбда AST · строки 2470–2472

```
2469 Захват лямбды — [&SortDashboardEntries, &Predicate]
2471 Возвращает SortDashboardEntries(A, B, Predicate)
```

<a id="sym-100860"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::RecursiveSort::__anonbc6d63264f02

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 2477 · function

```
UE::Audio::Insights::FSoundDashboardViewFactory::RecursiveSort::__anonbc6d63264f02(const TSharedPtr<IDashboardDataTreeViewEntry>& A, const TSharedPtr<IDashboardDataTreeViewEntry>& B)
```

Лямбда AST · строки 2477–2479

```
2476 Захват лямбды — [&SortDashboardEntries, &Predicate]
2478 Возвращает SortDashboardEntries(B, A, Predicate)
```

<a id="sym-100861"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::SortByPredicate

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 2483 · function

```
void UE::Audio::Insights::FSoundDashboardViewFactory::SortByPredicate(TFunctionRef<bool (const FSoundDashboardEntry &,const FSoundDashboardEntry &)> Predicate)
```

AST · строки 2483–2491

```
2485 Если (PinnedItemEntries.IsValid())
2487   Вызывает RecursiveSort(PinnedItemEntries->GetPinnedSectionEntry()->Children, Predicate)
2490 Вызывает RecursiveSort(DataViewEntries, Predicate)
```

<a id="sym-100862"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::OnGetSettingsMenuContent

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 2493 · function

```
TSharedRef<SWidget> UE::Audio::Insights::FSoundDashboardViewFactory::OnGetSettingsMenuContent()
```

AST с фрагментами · строки 2493–2671

```
2495 Объявляет — FMenuBuilder MenuBuilder(false /*bShouldCloseWindowAfterMenuSelection*/, CommandList);
2497 Вызывает MenuBuilder.BeginSection("SoundDashboardSettingActions", LOCTEXT("SoundDashboard_SettingActions_HeaderText", "Settings"))
2501 Вызывает MenuBuilder.AddMenuEntry( FUIAction(FExecuteAction::CreateLambda([this]() { bDisplayAmpPeakInDb = !bDisplayAmpPeakInDb; #if WITH_EDITOR FSoundDashboardSettings::OnRequestWriteSettings.Broadcast(); #endif // WITH_EDITOR })), SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(STextBlock) .Margin(FMargin(0.0, 4.0, 5.0, 0.0)) .Text(LOCTEXT("SoundsDashboard_AmpPeakDisplayMode_Text", "Amp (Peak) Display Mode")) ] + SHorizontalBox::Slot() .Padding(4.0f, 0.0f, 0.0f, 0.0f) .AutoWidth() [ SNew(SSegmentedControl<bool>) .OnValueChanged_Lambda([this](bool bInValue) { bDisplayAmpPeakInDb = bInValue; #if WITH_EDITOR FSoundDashboardSettings::OnRequestWriteSettings.Broadcast(); #endif // WITH_EDITOR }) .Value_Lambda([this] { return bDisplayAmpPeakInDb; }) // Decibels mode +SSegmentedControl<bool>::Slot(true) .Text(LOCTEXT("SoundsDashboard_AmpDisplayMode_dB_Text", "dB")) .ToolTip(LOCTEXT("SoundsDashboard_AmpDisplayMode_dB_ToolTipText", "Displays amplitude values in decibels.")) // Linear mode + SSegmentedControl<bool>::Slot(false) .Text(LOCTEXT("SoundsDashboard_AmpDisplayMode_Linear_Text", "Lin")) .ToolTip(LOCTEXT("SoundsDashboard_AmpDisplayMode_Linear_TooltipText", "Displays amplitude values in linear scale.")) ], NAME_None /*InExtensionHook*/, LOCTEXT("SoundsDashboard_AmpPeakDisplayMode_ToolTipText", "Switches the amplitude display mode between decibels or linear scale."), EUserInterfaceActionType::CollapsedButton )
2548 Вызывает MenuBuilder.AddSubMenu ( LOCTEXT("SoundsDashboard_ViewOptions", "View"), LOCTEXT("SoundsDashboard_ViewOptionsTooltip", "Choose how items in the Sounds Dashboard is displayed."), FNewMenuDelegate::CreateRaw(this, &FSoundDashboardViewFactory::BuildViewOptionsMenuContent), false )
2557 Вызывает MenuBuilder.AddSubMenu ( LOCTEXT("SoundsDashboard_AutoExpand", "Auto-Expand"), LOCTEXT("SoundsDashboard_AutoExpandTooltip", "Choose whether new items in the Sounds Dashboard are automatically expanded or not."), FNewMenuDelegate::CreateRaw(this, &FSoundDashboardViewFactory::BuildAutoExpandMenuContent), false )
2566 Вызывает MenuBuilder.AddSubMenu( LOCTEXT("SoundsDashboard_VisibleColumns", "Visible Columns"), LOCTEXT("SoundsDashboard_VisibleColumnsTooltip", "Show/hide columns"), FNewMenuDelegate::CreateRaw(this, &FSoundDashboardViewFactory::BuildVisibleColumnsMenuContent) )
2573 Вызывает MenuBuilder.AddMenuEntry( FUIAction(FExecuteAction::CreateLambda([this]() { bShowRecentlyStoppedSounds = !bShowRecentlyStoppedSounds; #if WITH_EDITOR FSoundDashboardSettings::OnRequestWriteSettings.Broadcast(); #endif // WITH_EDITOR })), SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Right) .VAlign(VAlign_Center) .AutoWidth() [ SNew(STextBlock) .Text(LOCTEXT("SoundsDashboard_ShowStoppedSounds", "Show Stopped Sounds")) ] + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .AutoWidth() .Padding(27.0, 0.0f, 0.0f, 0.0f) [ SNew(SImage) .Image_Lambda([this]() { const FName IconName = bShowRecentlyStoppedSounds ? "AudioInsights.Icon.SoundDashboard.Visible" : "AudioInsights.Icon.SoundDashboard.Invisible"; return FSlateStyle::Get().GetBrush(IconName); }) ], NAME_None /*InExtensionHook*/, LOCTEXT("SoundsDashboard_ShowStoppedSoundsTooltip", "Shows sounds that have recently stopped playing"), EUserInterfaceActionType::CollapsedButton )
2610 Вызывает MenuBuilder.AddMenuEntry( FUIAction(), SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Right) .VAlign(VAlign_Center) .AutoWidth() [ SNew(STextBlock) .Margin(FMargin(0.0, 4.0, 5.0, 0.0)) .Text(LOCTEXT("SoundsDashboard_RecentlyStoppedSoundTimeout", "Recently Stopped Timeout")) ] + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .AutoWidth() .Padding(4.0f, 0.0f, 0.0f, 0.0f) [ SNew(SNumericEntryBox<float>) .MinDesiredValueWidth(30) .MinValue(0.0f) .MaxValue(TOptional<float>()) .MaxSliderValue(TOptional<float>()) .MaxFractionalDigits(2) .AllowWheel(true) .WheelStep(0.1f) .AllowSpin(true) .BroadcastValueChangesPerKey(true) .Value_Lambda([this]() { return RecentlyStoppedSoundTimeout; }) .OnValueChanged_Lambda([this](float Value) { RecentlyStoppedSoundTimeout = Value; UpdateMaxStoppedSoundTimeout(); #if !WITH_EDITOR const TSharedPtr<FSoundTraceProvider> Provider = FindProvider<FSoundTraceProvider>(); if (Provider.IsValid()) { Provider->SetDashboardTimeoutTime(RecentlyStoppedSoundTimeout); } #endif // !WITH_EDITOR }) #if WITH_EDITOR .OnValueCommitted_Lambda([](float /*Value*/, ETextCommit::Type) { // Persist the in-memory value (already updated per keystroke) to .ini on commit. FSoundDashboardSettings::OnRequestWriteSettings.Broadcast(); }) #endif // WITH_EDITOR ], NAME_None /*InExtensionHook*/, LOCTEXT("SoundsDashboard_RecentlyStoppedSoundTimeoutTooltip", "How long recently stopped sounds stay greyed out in the Sounds Dashboard before being removed (in seconds)") )
2668 Вызывает MenuBuilder.EndSection()
2670 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-100863"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::OnGetSettingsMenuContent::__anonbc6d63265002

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 2503 · function

```
UE::Audio::Insights::FSoundDashboardViewFactory::OnGetSettingsMenuContent::__anonbc6d63265002()
```

Лямбда AST · строки 2503–2508

```
2502 Захват лямбды — [this]
2504 Записывает в bDisplayAmpPeakInDb значение !bDisplayAmpPeakInDb
2505 Ветка препроцессора — #if WITH_EDITOR
2506   Вызывает FSoundDashboardSettings::OnRequestWriteSettings.Broadcast()
```

<a id="sym-100864"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::OnGetSettingsMenuContent::__anonbc6d63265102

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 2523 · function

```
UE::Audio::Insights::FSoundDashboardViewFactory::OnGetSettingsMenuContent::__anonbc6d63265102(bool bInValue)
```

Лямбда AST · строки 2523–2528

```
2522 Захват лямбды — [this]
2524 Записывает в bDisplayAmpPeakInDb значение bInValue
2525 Ветка препроцессора — #if WITH_EDITOR
2526   Вызывает FSoundDashboardSettings::OnRequestWriteSettings.Broadcast()
```

<a id="sym-100865"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::OnGetSettingsMenuContent::__anonbc6d63265202

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 2530 · function

```
UE::Audio::Insights::FSoundDashboardViewFactory::OnGetSettingsMenuContent::__anonbc6d63265202
```

Лямбда AST · строки 2530–2532

```
2529 Захват лямбды — [this]
2531 Возвращает bDisplayAmpPeakInDb
```

<a id="sym-100866"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::OnGetSettingsMenuContent::__anonbc6d63265302

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 2575 · function

```
UE::Audio::Insights::FSoundDashboardViewFactory::OnGetSettingsMenuContent::__anonbc6d63265302()
```

Лямбда AST · строки 2575–2580

```
2574 Захват лямбды — [this]
2576 Записывает в bShowRecentlyStoppedSounds значение !bShowRecentlyStoppedSounds
2577 Ветка препроцессора — #if WITH_EDITOR
2578   Вызывает FSoundDashboardSettings::OnRequestWriteSettings.Broadcast()
```

<a id="sym-100867"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::OnGetSettingsMenuContent::__anonbc6d63265402

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 2598 · function

```
UE::Audio::Insights::FSoundDashboardViewFactory::OnGetSettingsMenuContent::__anonbc6d63265402()
```

Лямбда AST · строки 2598–2602

```
2597 Захват лямбды — [this]
2599 Объявляет — const FName IconName = bShowRecentlyStoppedSounds ? "AudioInsights.Icon.SoundDashboard.Visible" : "AudioInsights.Icon.SoundDashboard.Invisible";
2601 Возвращает FSlateStyle::Get().GetBrush(IconName)
```

<a id="sym-100868"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::OnGetSettingsMenuContent::__anonbc6d63265502

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 2639 · function

```
UE::Audio::Insights::FSoundDashboardViewFactory::OnGetSettingsMenuContent::__anonbc6d63265502()
```

Лямбда AST · строки 2639–2641

```
2638 Захват лямбды — [this]
2640 Возвращает RecentlyStoppedSoundTimeout
```

<a id="sym-100869"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::OnGetSettingsMenuContent::__anonbc6d63265602

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 2643 · function

```
UE::Audio::Insights::FSoundDashboardViewFactory::OnGetSettingsMenuContent::__anonbc6d63265602(float Value)
```

Лямбда AST · строки 2643–2654

```
2642 Захват лямбды — [this]
2644 Записывает в RecentlyStoppedSoundTimeout значение Value
2645 Вызывает UpdateMaxStoppedSoundTimeout()
2647 Ветка препроцессора — #if !WITH_EDITOR
2648   Объявляет — const TSharedPtr<FSoundTraceProvider> Provider = FindProvider<FSoundTraceProvider>();
2649   Если (Provider.IsValid())
2651     Вызывает Provider->SetDashboardTimeoutTime(RecentlyStoppedSoundTimeout)
```

<a id="sym-100870"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::OnGetSettingsMenuContent::__anonbc6d63265702

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 2657 · function

```
UE::Audio::Insights::FSoundDashboardViewFactory::OnGetSettingsMenuContent::__anonbc6d63265702(float , ETextCommit::Type)
```

Лямбда AST · строки 2657–2660

```
2656 Захват лямбды — []
2659 Вызывает FSoundDashboardSettings::OnRequestWriteSettings.Broadcast()
```

<a id="sym-100871"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::MakeSettingsButtonWidget

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 2673 · function

```
TSharedRef<SWidget> UE::Audio::Insights::FSoundDashboardViewFactory::MakeSettingsButtonWidget()
```

AST с фрагментами · строки 2673–2704

```
2675 Возвращает SNew(SComboButton) .ComboButtonStyle(&FAppStyle::Get().GetWidgetStyle<FComboButtonStyle>("SimpleComboButton")) .OnGetMenuContent(this, &FSoundDashboardViewFactory::OnGetSettingsMenuContent)
2678 Ветка препроцессора — #if WITH_EDITOR
2679   Фрагмент с неоднозначным синтаксисом — .OnMenuOpenChanged_Lambda([](bool bIsOpen) { // Flush in-memory changes to .ini when the menu closes (covers click-outside where commit may not fire). if (!bIsOpen) { FSoundDashboardSettings::OnRequestWriteSettings.Broadcast(); } })
2688 Фрагмент с неоднозначным синтаксисом — .
2688 Операция — MenuPlacement(EMenuPlacement::MenuPlacement_ComboBoxRight) .HasDownArrow(false) .ToolTipText(LOCTEXT("SoundsDashboard_Settings_TooltipText", "Sound dashboard settings")) .ButtonContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(5.0, 0.0f) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(FSlateStyle::Get().GetBrush("AudioInsights.Icon.Settings")) ] ]
```

<a id="sym-100872"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::MakeSettingsButtonWidget::__anonbc6d63265802

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 2680 · function

```
UE::Audio::Insights::FSoundDashboardViewFactory::MakeSettingsButtonWidget::__anonbc6d63265802(bool bIsOpen)
```

Лямбда AST · строки 2680–2686

```
2679 Захват лямбды — []
2682 Если (!bIsOpen)
2684   Вызывает FSoundDashboardSettings::OnRequestWriteSettings.Broadcast()
```

<a id="sym-100873"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::UpdateMaxStoppedSoundTimeout

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 2706 · function

```
void UE::Audio::Insights::FSoundDashboardViewFactory::UpdateMaxStoppedSoundTimeout()
```

AST · строки 2706–2716

```
2708 Объявляет — using namespace FSoundDashboardViewFactoryPrivate;
2710 Объявляет — const double NewTimeoutTimestamp = FPlatformTime::Seconds() + static_cast<double>(RecentlyStoppedSoundTimeout);
2712 Перебор — for (const TSharedPtr<IDashboardDataTreeViewEntry>& Entry : DataViewEntries)
2714   Вызывает ClampMaxTimeoutRecursive(Entry, NewTimeoutTimestamp)
```

<a id="sym-100874"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::OnReadEditorSettings

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 2719 · function

```
void UE::Audio::Insights::FSoundDashboardViewFactory::OnReadEditorSettings(const FSoundDashboardSettings & InSettings)
```

AST · строки 2719–2746

```
2721 Вызывает ChangeTreeViewingMode(InSettings.TreeViewMode, false /*bUpdateEditorSettings*/)
2722 Вызывает ChangeAutoExpandMode(InSettings.AutoExpandMode, false /*bUpdateEditorSettings*/)
2724 Записывает в bShowRecentlyStoppedSounds значение InSettings.bShowStoppedSounds
2725 Записывает в bDisplayAmpPeakInDb значение InSettings.AmplitudeDisplayMode == EAudioAmplitudeDisplayMode::Decibels
2728 Если (VisibleColumnsSettingsMenu.IsValid())
2730   Вызывает VisibleColumnsSettingsMenu->ReadFromSettings(InSettings.VisibleColumns)
2733 Если (!InitVisibleColumnSettings.IsSet())
2735   Записывает в InitVisibleColumnSettings значение InSettings.VisibleColumns
2738 Записывает в DefaultPlotRanges значение InSettings.DefaultPlotRanges
2740 Если (RecentlyStoppedSoundTimeout != InSettings.StoppedSoundTimeoutTime)
2742   Записывает в RecentlyStoppedSoundTimeout значение InSettings.StoppedSoundTimeoutTime
2744   Вызывает UpdateMaxStoppedSoundTimeout()
```

<a id="sym-100875"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::OnWriteEditorSettings

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 2748 · function

```
void UE::Audio::Insights::FSoundDashboardViewFactory::OnWriteEditorSettings(FSoundDashboardSettings & OutSettings)
```

AST · строки 2748–2772

```
2750 Записывает в OutSettings.TreeViewMode значение TreeViewingMode
2751 Записывает в OutSettings.AutoExpandMode значение AutoExpandMode
2752 Записывает в OutSettings.bShowStoppedSounds значение bShowRecentlyStoppedSounds
2753 Записывает в OutSettings.AmplitudeDisplayMode значение bDisplayAmpPeakInDb ? EAudioAmplitudeDisplayMode::Decibels : EAudioAmplitudeDisplayMode::Linear
2755 Если (VisibleColumnsSettingsMenu.IsValid())
2757   Вызывает VisibleColumnsSettingsMenu->WriteToSettings(OutSettings.VisibleColumns)
2760 Записывает в OutSettings.DefaultPlotRanges значение DefaultPlotRanges
2762 Если (OutSettings.StoppedSoundTimeoutTime != RecentlyStoppedSoundTimeout)
2764   Записывает в OutSettings.StoppedSoundTimeoutTime значение RecentlyStoppedSoundTimeout
2766   Объявляет — const TSharedPtr<FSoundTraceProvider> Provider = FindProvider<FSoundTraceProvider>();
2767   Если (Provider.IsValid())
2769     Вызывает Provider->SetDashboardTimeoutTime(RecentlyStoppedSoundTimeout)
```

<a id="sym-100876"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::CreateMuteSoloButton

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 2774 · function

```
TSharedRef<SWidget> UE::Audio::Insights::FSoundDashboardViewFactory::CreateMuteSoloButton(const TSharedRef<FTraceTreeDashboardViewFactory::SRowWidget> & InRowWidget,const TSharedRef<IDashboardDataTreeViewEntry> & InRowData,const FName & InColumn,TFunction<void (const TArray<TSharedPtr<IDashboardDataTreeViewEntry>> &)> MuteSoloToggleFunc,TFunctionRef<bool (const IDashboardDataTreeViewEntry &,const bool)> IsMuteSoloFunc)
```

AST · строки 2774–2810

```
2780 Объявляет — using namespace FSoundDashboardViewFactoryPrivate;
2782 Возвращает SNew(SHorizontalBox) .Visibility_Lambda([this, InRowWidget, InRowData]() { return InRowWidget->GetVisibility(); }) + SHorizontalBox::Slot() .AutoWidth() .Padding(2.0f, 0.0f, 0.0f, 0.0f) [ SNew(SCheckBox) .HAlign(EHorizontalAlignment::HAlign_Center) .Style(&FSlateStyle::Get().GetWidgetStyle<FCheckBoxStyle>("SoundDashboard.MuteSoloButton")) .IsChecked(ECheckBoxState::Unchecked) .OnCheckStateChanged_Lambda([InRowData, MuteSoloToggleFunc](ECheckBoxState NewState) { MuteSoloToggleFunc({ InRowData }); }) [ SNew(SImage) .Image_Lambda([this, InRowData, InColumn, IsMuteSoloFunc]() { const FColumnData& ColumnData = GetColumns()[InColumn]; const FName IconName = IsMuteSoloFunc(*InRowData, EntryCanHaveChildren(InRowData) /*bInCheckChildren*/) ? ColumnData.GetIconName(InRowData.Get()) : "AudioInsights.Icon.SoundDashboard.Transparent"; return FSlateStyle::Get().GetBrush(IconName); }) ] ]
```

<a id="sym-100877"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::CreateMuteSoloButton::__anonbc6d63265902

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 2784 · function

```
UE::Audio::Insights::FSoundDashboardViewFactory::CreateMuteSoloButton::__anonbc6d63265902()
```

Лямбда AST · строки 2784–2786

```
2783 Захват лямбды — [this, InRowWidget, InRowData]
2785 Возвращает InRowWidget->GetVisibility()
```

<a id="sym-100878"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::CreateMuteSoloButton::__anonbc6d63265a02

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 2796 · function

```
UE::Audio::Insights::FSoundDashboardViewFactory::CreateMuteSoloButton::__anonbc6d63265a02(ECheckBoxState NewState)
```

Лямбда AST · строки 2796–2798

```
2795 Захват лямбды — [InRowData, MuteSoloToggleFunc]
2797 Вызывает MuteSoloToggleFunc({ InRowData })
```

<a id="sym-100879"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::CreateMuteSoloButton::__anonbc6d63265b02

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 2802 · function

```
UE::Audio::Insights::FSoundDashboardViewFactory::CreateMuteSoloButton::__anonbc6d63265b02()
```

Лямбда AST · строки 2802–2807

```
2801 Захват лямбды — [this, InRowData, InColumn, IsMuteSoloFunc]
2803 Объявляет — const FColumnData& ColumnData = GetColumns()[InColumn];
2804 Объявляет — const FName IconName = IsMuteSoloFunc(*InRowData, EntryCanHaveChildren(InRowData) /*bInCheckChildren*/) ? ColumnData.GetIconName(InRowData.Get()) : "AudioInsights.Icon.SoundDashboard.Transparent";
2806 Возвращает FSlateStyle::Get().GetBrush(IconName)
```

<a id="sym-100880"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::ToggleMuteSoloEntries

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 2812 · function

```
void UE::Audio::Insights::FSoundDashboardViewFactory::ToggleMuteSoloEntries(const TArray<TSharedPtr<IDashboardDataTreeViewEntry>> & InEntries,const EMuteSoloMode InMuteSoloMode)
```

AST · строки 2812–2886

```
2814 Ветка препроцессора — #if ENABLE_AUDIO_DEBUG
2815   Объявляет — using namespace FSoundDashboardViewFactoryPrivate;
2817   Объявляет — FAudioDeviceManager* AudioDeviceManager = FAudioDeviceManager::Get();
2818   Если (AudioDeviceManager == nullptr)
2820     Завершает вызов без значения
2823   Объявляет — ::Audio::FAudioDebugger& AudioDebugger = AudioDeviceManager->GetDebugger();
2825   Объявляет — TArray<TSharedPtr<IDashboardDataTreeViewEntry>> EntriesToMuteSolo;
2828   Если (InEntries.Num() > 1)
2830     Вызывает EntriesToMuteSolo.Reserve(InEntries.Num())
2832     Перебор — for (const TSharedPtr<IDashboardDataTreeViewEntry>& Entry : InEntries)
2834       Если (!Entry.IsValid())
2836         Переходит к следующей итерации — continue;
2839       Объявляет — bool bIsTopLevelEntry = true;
2841       Перебор — for (const TSharedPtr<IDashboardDataTreeViewEntry>& Other : InEntries)
2843         Если (Other != Entry && IsDescendant(Other, Entry))
2845           Записывает в bIsTopLevelEntry значение false
2846           Выходит из ближайшего цикла или switch — break;
2850       Если (bIsTopLevelEntry)
2852         Вызывает EntriesToMuteSolo.Add(Entry)
2856   Иначе
2858     Записывает в EntriesToMuteSolo значение InEntries
2861   Перебор — for (const TSharedPtr<IDashboardDataTreeViewEntry>& Entry : EntriesToMuteSolo)
2863     Если (!Entry.IsValid())
2865       Переходит к следующей итерации — continue;
2868     Если (EntryCanHaveChildren(Entry.ToSharedRef()))
2870       Объявляет — const bool bAreChildrenMuteSolo = FSoundDashboardViewFactoryPrivate::IsMuteSolo(AudioDebugger, *Entry, true /*bInCheckChildren*/, InMuteSoloMode);
2872       Перебор — for (const TSharedPtr<IDashboardDataTreeViewEntry>& ChildEntry : Entry->Children)
2874         Если (ChildEntry.IsValid())
2876           Вызывает FSoundDashboardViewFactoryPrivate::SetMuteSolo(*ChildEntry, InMuteSoloMode, !bAreChildrenMuteSolo)
2880     Иначе
2882       Вызывает FSoundDashboardViewFactoryPrivate::ToggleMuteSolo(*Entry, InMuteSoloMode)
```

<a id="sym-100881"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::MuteSoloFilteredEntries

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 2888 · function

```
void UE::Audio::Insights::FSoundDashboardViewFactory::MuteSoloFilteredEntries()
```

AST · строки 2888–2922

```
2890 Ветка препроцессора — #if ENABLE_AUDIO_DEBUG
2891   Объявляет — using namespace FSoundDashboardViewFactoryPrivate;
2893   Объявляет — FAudioDeviceManager* AudioDeviceManager = FAudioDeviceManager::Get();
2894   Если (AudioDeviceManager == nullptr)
2896     Завершает вызов без значения
2899   Вызывает ClearMutesAndSolos()
2901   Если (!bIsMuteFilteredMode && !bIsSoloFilteredMode)
2903     Завершает вызов без значения
2906   Объявляет — const FText& FilterText = GetSearchFilterText();
2907   Если (!FilterText.IsEmpty())
2909     Объявляет — const EMuteSoloMode Mode = bIsSoloFilteredMode ? EMuteSoloMode::Solo : EMuteSoloMode::Mute;
2910     Объявляет — ::Audio::FAudioDebugger& AudioDebugger = AudioDeviceManager->GetDebugger();
2912     Если (Mode == EMuteSoloMode::Solo)
2914       Вызывает AudioDebugger.SetSoloSoundWave(FName(FilterText.ToString()), true)
2916     Иначе
2918       Вызывает AudioDebugger.SetMuteSoundWave(FName(FilterText.ToString()), true)
```

<a id="sym-100882"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::GetSelectedEditableAssets

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 2924 · function

```
TArray<TObjectPtr<UObject>> UE::Audio::Insights::FSoundDashboardViewFactory::GetSelectedEditableAssets() const
```

AST · строки 2924–2963

```
2926 Объявляет — TArray<TObjectPtr<UObject>> Objects;
2928 Если (!FilteredEntriesListView.IsValid())
2930   Возвращает Objects
2933 Объявляет — const TArray<TSharedPtr<IDashboardDataTreeViewEntry>> SelectedItems = FilteredEntriesListView->GetSelectedItems();
2935 Вызывает Algo::TransformIf(SelectedItems, Objects, [](const TSharedPtr<IDashboardDataTreeViewEntry>& SelectedItem) { if (SelectedItem.IsValid()) { IObjectTreeDashboardEntry& RowData = *StaticCastSharedPtr<IObjectTreeDashboardEntry>(SelectedItem).Get(); if (TObjectPtr<UObject> Object = RowData.GetObject()) { return Object->IsAsset(); } } return false; }, [](const TSharedPtr<IDashboardDataTreeViewEntry>& SelectedItem) -> TObjectPtr<UObject> { if (SelectedItem.IsValid()) { IObjectTreeDashboardEntry& RowData = *StaticCastSharedPtr<IObjectTreeDashboardEntry>(SelectedItem).Get(); return RowData.GetObject(); } return nullptr; } )
2962 Возвращает Objects
```

<a id="sym-100883"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::GetSelectedEditableAssets::__anonbc6d63265c02

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 2937 · function

```
UE::Audio::Insights::FSoundDashboardViewFactory::GetSelectedEditableAssets::__anonbc6d63265c02(const TSharedPtr<IDashboardDataTreeViewEntry>& SelectedItem)
```

Лямбда AST · строки 2937–2949

```
2936 Захват лямбды — []
2938 Если (SelectedItem.IsValid())
2940   Объявляет — IObjectTreeDashboardEntry& RowData = *StaticCastSharedPtr<IObjectTreeDashboardEntry>(SelectedItem).Get();
2942   Если (TObjectPtr<UObject> Object = RowData.GetObject())
2944     Возвращает Object->IsAsset()
2948 Возвращает false
```

<a id="sym-100884"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::GetSelectedEditableAssets::__anonbc6d63265d02

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 2951 · function

```
TObjectPtr<UObject> UE::Audio::Insights::FSoundDashboardViewFactory::GetSelectedEditableAssets::__anonbc6d63265d02(const TSharedPtr<IDashboardDataTreeViewEntry>& SelectedItem)
```

Лямбда AST · строки 2951–2959

```
2950 Захват лямбды — []
2952 Если (SelectedItem.IsValid())
2954   Объявляет — IObjectTreeDashboardEntry& RowData = *StaticCastSharedPtr<IObjectTreeDashboardEntry>(SelectedItem).Get();
2955   Возвращает RowData.GetObject()
2958 Возвращает nullptr
```

<a id="sym-100885"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::OnTimingViewTimeMarkerChanged

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 2966 · function

```
void UE::Audio::Insights::FSoundDashboardViewFactory::OnTimingViewTimeMarkerChanged(double InTimeMarker)
```

Передаёт управление OnUpdatePlotVisibility.Broadcast с аргументами DataViewEntries. Сам вызов записан как отдельная инструкция.

AST · строки 2966–2969

```
2968 Вызывает OnUpdatePlotVisibility.Broadcast(DataViewEntries)
```

<a id="sym-100886"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::HandleOnTimeControlMethodReset

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 2971 · function

```
void UE::Audio::Insights::FSoundDashboardViewFactory::HandleOnTimeControlMethodReset()
```

Выполняет присваивание bPinnedSectionNeedsRebuild из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2971–2974

```
2973 Записывает в bPinnedSectionNeedsRebuild значение true
```

<a id="sym-100887"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::PlotFilteredEntries

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 2976 · function

```
void UE::Audio::Insights::FSoundDashboardViewFactory::PlotFilteredEntries()
```

AST · строки 2976–2995

```
2978 Если (!bIsPlotFilteredMode)
2980   Завершает вызов без значения
2983 Объявляет — const FText& FilterText = GetSearchFilterText();
2984 Если (FilterText.IsEmpty())
2986   Завершает вызов без значения
2989 Перебор — for (const TSharedPtr<IDashboardDataTreeViewEntry>& Entry : DataViewEntries)
2991   Вызывает SetShowPlotVisibleRecursive(Entry)
2994 Вызывает BroadcastPlotUpdate()
```

<a id="sym-100888"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::ResetPlots

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 2997 · function

```
void UE::Audio::Insights::FSoundDashboardViewFactory::ResetPlots()
```

AST · строки 2997–3005

```
2999 Перебор — for (const TSharedPtr<IDashboardDataTreeViewEntry>& Entry : DataViewEntries)
3001   Вызывает SetShowPlotRecursive(Entry, false)
3004 Вызывает BroadcastPlotUpdate()
```

<a id="sym-100889"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::BroadcastPlotUpdate

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 3007 · function

```
void UE::Audio::Insights::FSoundDashboardViewFactory::BroadcastPlotUpdate()
```

AST · строки 3007–3015

```
3009 Если (FilteredEntriesListView.IsValid())
3011   Вызывает OnProcessPlotData.Broadcast(DataViewEntries, FilteredEntriesListView->GetSelectedItems(), true /*bForceUpdate*/)
3014 Вызывает OnUpdatePlotVisibility.Broadcast(DataViewEntries)
```

<a id="sym-100890"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::MakeShowPlotWidget

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 3017 · function

```
TSharedRef<SWidget> UE::Audio::Insights::FSoundDashboardViewFactory::MakeShowPlotWidget()
```

AST · строки 3017–3108

```
3019 Объявляет — using namespace FSoundDashboardViewFactoryPrivate;
3021 Возвращает SNew(SHorizontalBox) // Toggle Selected Plots button + SHorizontalBox::Slot() .AutoWidth() .Padding(8.0f, 6.0f) [ SNew(SButton) .ButtonStyle(&FAppStyle::Get().GetWidgetStyle<FButtonStyle>("SimpleButton")) .ToolTipText(LOCTEXT("SoundDashboard_SelectedPlotsToggleText", "Toggles whether plots are enabled on the selected items.")) .OnClicked_Lambda([this]() { if (FilteredEntriesListView.IsValid()) { bool bToggleOn = false; for (const TSharedPtr<IDashboardDataTreeViewEntry>& SelectedEntry : FilteredEntriesListView->GetSelectedItems()) { if (!SelectedEntry.IsValid()) { continue; } const FSoundDashboardEntry& SoundEntry = CastEntry(*SelectedEntry); if (!SoundEntry.bIsPlotActive) { bToggleOn = true; break; } } const bool bIgnoreCategories = SelectedItemsIncludesAnAsset(); ToggleShowPlotEntries(FilteredEntriesListView->GetSelectedItems(), bToggleOn, bIgnoreCategories); } return FReply::Handled(); }) [ FSlateStyle::Get().CreateButtonContentWidget("AudioInsights.Icon.SoundDashboard.Plots", LOCTEXT("SoundDashboard_PlotsButtonText", "Plot Selected"), "SmallButtonText") ] ] // Plot by Text button + SHorizontalBox::Slot() .AutoWidth() .Padding(8.0f, 6.0f) [ SNew(SButton) .ButtonStyle(&FAppStyle::Get().GetWidgetStyle<FButtonStyle>("SimpleButton")) .ToolTipText(LOCTEXT("SoundDashboard_PlotByTextTooltipText", "Toggles plotting on entries matching the search text.")) .OnClicked_Lambda([this]() { bIsPlotFilteredMode = !bIsPlotFilteredMode; ResetPlots(); // Clear plots when we change modes if (bIsPlotFilteredMode) { PlotFilteredEntries(); // Since we might be paused, also plot filtered entries here } return FReply::Handled(); }) [ FSlateStyle::Get().CreateToggleButtonContent("AudioInsights.Icon.SoundDashboard.Plots", "SmallButtonText", [this]() { return bIsPlotFilteredMode ? FSlateColor(FColor::Green) : FSlateColor::UseForeground(); }, []() { return LOCTEXT("SoundDashboard_PlotByTextButtonText", "Plot by Text"); }) ] ] // Clear All Plots button + SHorizontalBox::Slot() .AutoWidth() .Padding(8.0f, 6.0f) [ SNew(SButton) .ButtonStyle(&FAppStyle::Get().GetWidgetStyle<FButtonStyle>("SimpleButton")) .ToolTipText(LOCTEXT("SoundsDashboard_ClearPlotsTooltipText", "Clears all enabled plots.")) .OnClicked_Lambda([this]() { bIsPlotFilteredMode = false; ResetPlots(); return FReply::Handled(); }) [ FSlateStyle::Get().CreateButtonContentWidget("AudioInsights.Icon.SoundDashboard.Reset", LOCTEXT("SoundsDashboard_ClearAllPlotsButtonText", "Clear All Plots"), "SmallButtonText") ] ]
```

<a id="sym-100891"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::MakeShowPlotWidget::__anonbc6d63265e02

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 3031 · function

```
UE::Audio::Insights::FSoundDashboardViewFactory::MakeShowPlotWidget::__anonbc6d63265e02()
```

Лямбда AST · строки 3031–3056

```
3030 Захват лямбды — [this]
3032 Если (FilteredEntriesListView.IsValid())
3034   Объявляет — bool bToggleOn = false;
3035   Перебор — for (const TSharedPtr<IDashboardDataTreeViewEntry>& SelectedEntry : FilteredEntriesListView->GetSelectedItems())
3037     Если (!SelectedEntry.IsValid())
3039       Переходит к следующей итерации — continue;
3042     Объявляет — const FSoundDashboardEntry& SoundEntry = CastEntry(*SelectedEntry);
3044     Если (!SoundEntry.bIsPlotActive)
3046       Записывает в bToggleOn значение true
3047       Выходит из ближайшего цикла или switch — break;
3051   Объявляет — const bool bIgnoreCategories = SelectedItemsIncludesAnAsset();
3052   Вызывает ToggleShowPlotEntries(FilteredEntriesListView->GetSelectedItems(), bToggleOn, bIgnoreCategories)
3055 Возвращает FReply::Handled()
```

<a id="sym-100892"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::MakeShowPlotWidget::__anonbc6d63265f02

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 3070 · function

```
UE::Audio::Insights::FSoundDashboardViewFactory::MakeShowPlotWidget::__anonbc6d63265f02()
```

Лямбда AST · строки 3070–3081

```
3069 Захват лямбды — [this]
3071 Записывает в bIsPlotFilteredMode значение !bIsPlotFilteredMode
3073 Вызывает ResetPlots()
3075 Если (bIsPlotFilteredMode)
3077   Вызывает PlotFilteredEntries()
3080 Возвращает FReply::Handled()
```

<a id="sym-100893"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::MakeShowPlotWidget::__anonbc6d63266002

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 3085 · function

```
UE::Audio::Insights::FSoundDashboardViewFactory::MakeShowPlotWidget::__anonbc6d63266002()
```

Лямбда AST · строки 3085–3085

```
3085 Захват лямбды — [this]
3085 Возвращает bIsPlotFilteredMode ? FSlateColor(FColor::Green) : FSlateColor::UseForeground()
```

<a id="sym-100894"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::MakeShowPlotWidget::__anonbc6d63266102

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 3086 · function

```
UE::Audio::Insights::FSoundDashboardViewFactory::MakeShowPlotWidget::__anonbc6d63266102()
```

Лямбда AST · строки 3086–3086

```
3086 Захват лямбды — []
3086 Возвращает LOCTEXT("SoundDashboard_PlotByTextButtonText", "Plot by Text")
```

<a id="sym-100895"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::MakeShowPlotWidget::__anonbc6d63266202

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 3098 · function

```
UE::Audio::Insights::FSoundDashboardViewFactory::MakeShowPlotWidget::__anonbc6d63266202()
```

Лямбда AST · строки 3098–3103

```
3097 Захват лямбды — [this]
3099 Записывает в bIsPlotFilteredMode значение false
3100 Вызывает ResetPlots()
3102 Возвращает FReply::Handled()
```

<a id="sym-100896"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::CreateShowPlotColumnButton

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 3110 · function

```
TSharedRef<SWidget> UE::Audio::Insights::FSoundDashboardViewFactory::CreateShowPlotColumnButton(const TSharedRef<FTraceTreeDashboardViewFactory::SRowWidget> & InRowWidget,const TSharedRef<IDashboardDataTreeViewEntry> & InRowData,const FName & InColumn,TFunction<void (const TArray<TSharedPtr<IDashboardDataTreeViewEntry>> &,const bool)> ShowPlotToggleFunc,TFunctionRef<bool (const IDashboardDataTreeViewEntry &)> IsPlotActiveFunc)
```

AST · строки 3110–3147

```
3112 Объявляет — using namespace FSoundDashboardViewFactoryPrivate;
3114 Возвращает SNew(SHorizontalBox) .Visibility_Lambda([this, InRowWidget, InRowData]() { return InRowWidget->GetVisibility(); }) + SHorizontalBox::Slot() .AutoWidth() .Padding(2.0f, 0.0f, 0.0f, 0.0f) [ SNew(SCheckBox) .HAlign(EHorizontalAlignment::HAlign_Center) .Style(&FSlateStyle::Get().GetWidgetStyle<FCheckBoxStyle>("SoundDashboard.MuteSoloButton")) .IsChecked(ECheckBoxState::Unchecked) .IsChecked_Lambda([this, InRowData]() { return CastEntry(*InRowData).bIsPlotActive ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) .OnCheckStateChanged_Lambda([this, InRowData, ShowPlotToggleFunc](ECheckBoxState NewState) { ShowPlotToggleFunc({ InRowData }, NewState == ECheckBoxState::Checked); }) [ SNew(SImage) .Image_Lambda([this, InRowData, InColumn, IsPlotActiveFunc]() { const FColumnData& ColumnData = GetColumns()[InColumn]; const FName IconName = IsPlotActiveFunc(*InRowData) ? ColumnData.GetIconName(InRowData.Get()) : "AudioInsights.Icon.SoundDashboard.Transparent"; return FSlateStyle::Get().GetBrush(IconName); }) .ColorAndOpacity_Lambda([InRowData]() { return InRowData->GetEntryColor(); }) ] ]
```

<a id="sym-100897"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::CreateShowPlotColumnButton::__anonbc6d63266302

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 3116 · function

```
UE::Audio::Insights::FSoundDashboardViewFactory::CreateShowPlotColumnButton::__anonbc6d63266302()
```

Лямбда AST · строки 3116–3118

```
3115 Захват лямбды — [this, InRowWidget, InRowData]
3117 Возвращает InRowWidget->GetVisibility()
```

<a id="sym-100898"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::CreateShowPlotColumnButton::__anonbc6d63266402

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 3128 · function

```
UE::Audio::Insights::FSoundDashboardViewFactory::CreateShowPlotColumnButton::__anonbc6d63266402()
```

Лямбда AST · строки 3128–3130

```
3127 Захват лямбды — [this, InRowData]
3129 Возвращает CastEntry(*InRowData).bIsPlotActive ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-100899"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::CreateShowPlotColumnButton::__anonbc6d63266502

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 3132 · function

```
UE::Audio::Insights::FSoundDashboardViewFactory::CreateShowPlotColumnButton::__anonbc6d63266502(ECheckBoxState NewState)
```

Лямбда AST · строки 3132–3134

```
3131 Захват лямбды — [this, InRowData, ShowPlotToggleFunc]
3133 Вызывает ShowPlotToggleFunc({ InRowData }, NewState == ECheckBoxState::Checked)
```

<a id="sym-100900"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::CreateShowPlotColumnButton::__anonbc6d63266602

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 3138 · function

```
UE::Audio::Insights::FSoundDashboardViewFactory::CreateShowPlotColumnButton::__anonbc6d63266602()
```

Лямбда AST · строки 3138–3143

```
3137 Захват лямбды — [this, InRowData, InColumn, IsPlotActiveFunc]
3139 Объявляет — const FColumnData& ColumnData = GetColumns()[InColumn];
3140 Объявляет — const FName IconName = IsPlotActiveFunc(*InRowData) ? ColumnData.GetIconName(InRowData.Get()) : "AudioInsights.Icon.SoundDashboard.Transparent";
3142 Возвращает FSlateStyle::Get().GetBrush(IconName)
```

<a id="sym-100901"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::CreateShowPlotColumnButton::__anonbc6d63266702

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 3144 · function

```
UE::Audio::Insights::FSoundDashboardViewFactory::CreateShowPlotColumnButton::__anonbc6d63266702()
```

Лямбда AST · строки 3144–3144

```
3144 Захват лямбды — [InRowData]
3144 Возвращает InRowData->GetEntryColor()
```

<a id="sym-100902"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::ToggleShowPlotEntries

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 3149 · function

```
void UE::Audio::Insights::FSoundDashboardViewFactory::ToggleShowPlotEntries(const TArray<TSharedPtr<IDashboardDataTreeViewEntry>> & InEntries,const bool bShowPlot,const bool bIgnoreCategories)
```

AST · строки 3149–3185

```
3151 Объявляет — using namespace FSoundDashboardViewFactoryPrivate;
3153 Объявляет — TSet<uint32> ActiveSoundsToggledOff;
3155 Перебор — for (const TSharedPtr<IDashboardDataTreeViewEntry>& Entry : InEntries)
3157   Если (!Entry.IsValid())
3159     Переходит к следующей итерации — continue;
3162   Объявляет — FSoundDashboardEntry& SoundEntry = CastEntry(*Entry);
3163   Если (SoundEntry.bIsCategory && bIgnoreCategories)
3165     Переходит к следующей итерации — continue;
3167   Иначе
3169     Вызывает SetShowPlotRecursive(Entry, bShowPlot)
3171     Если (!bShowPlot && !SoundEntry.bIsCategory)
3173       Вызывает ActiveSoundsToggledOff.Add(SoundEntry.ActiveSoundPlayOrder)
3179 Если (!bShowPlot && ActiveSoundsToggledOff.Num() > 0)
3181   Вызывает CleanUpParentPlotEnabledStates(ActiveSoundsToggledOff)
3184 Вызывает BroadcastPlotUpdate()
```

<a id="sym-100903"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::SetShowPlotRecursive

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 3187 · function

```
void UE::Audio::Insights::FSoundDashboardViewFactory::SetShowPlotRecursive(const TSharedPtr<IDashboardDataTreeViewEntry> & Entry,const bool bShowPlot)
```

AST · строки 3187–3202

```
3189 Объявляет — using namespace FSoundDashboardViewFactoryPrivate;
3191 Если (!Entry.IsValid())
3193   Завершает вызов без значения
3196 Вызывает SetShowPlot(Entry, bShowPlot)
3198 Перебор — for (const TSharedPtr<IDashboardDataTreeViewEntry>& ChildEntry : Entry->Children)
3200   Вызывает SetShowPlotRecursive(ChildEntry, bShowPlot)
```

<a id="sym-100904"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::SetShowPlotVisibleRecursive

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 3204 · function

```
void UE::Audio::Insights::FSoundDashboardViewFactory::SetShowPlotVisibleRecursive(const TSharedPtr<IDashboardDataTreeViewEntry> & Entry)
```

AST · строки 3204–3220

```
3206 Объявляет — using namespace FSoundDashboardViewFactoryPrivate;
3208 Если (!Entry.IsValid())
3210   Завершает вызов без значения
3213 Объявляет — const FSoundDashboardEntry& SoundEntry = CastEntry(*Entry);
3214 Вызывает SetShowPlot(Entry, SoundEntry.bIsVisible)
3216 Перебор — for (const TSharedPtr<IDashboardDataTreeViewEntry>& ChildEntry : Entry->Children)
3218   Вызывает SetShowPlotVisibleRecursive(ChildEntry)
```

<a id="sym-100905"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::SetShowPlot

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 3222 · function

```
void UE::Audio::Insights::FSoundDashboardViewFactory::SetShowPlot(const TSharedPtr<IDashboardDataTreeViewEntry> & Entry,const bool bShowPlot)
```

AST · строки 3222–3252

```
3224 Объявляет — using namespace FSoundDashboardViewFactoryPrivate;
3226 Если (!Entry.IsValid())
3228   Завершает вызов без значения
3231 Объявляет — FSoundDashboardEntry& SoundEntry = CastEntry(*Entry);
3234 Если (SoundEntry.EntryType == ESoundDashboardEntryType::Pinned)
3236   Завершает вызов без значения
3239 Записывает в SoundEntry.bIsPlotActive значение bShowPlot
3242 Если (PinnedItemEntries.IsValid() && SoundEntry.PinnedEntryType == FSoundDashboardEntry::EPinnedEntryType::PinnedCopy)
3244   Объявляет — const TSharedPtr<IDashboardDataTreeViewEntry>& OriginalEntry = PinnedItemEntries->FindOriginalEntryInChildren(Entry);
3245   Если (OriginalEntry.IsValid())
3247     Объявляет — FSoundDashboardEntry& OriginalSoundEntry = CastEntry(*OriginalEntry);
3249     Записывает в OriginalSoundEntry.bIsPlotActive значение bShowPlot
```

<a id="sym-100906"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::CleanUpParentPlotEnabledStates

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 3254 · function

```
void UE::Audio::Insights::FSoundDashboardViewFactory::CleanUpParentPlotEnabledStates(const TSet<uint32> & ActiveSoundsToggledOff)
```

AST · строки 3254–3311

```
3256 Объявляет — using namespace FSoundDashboardViewFactoryPrivate;
3258 Перебор — for (const TSharedPtr<IDashboardDataTreeViewEntry>& CategoryEntry : FullTree)
3260   Если (!CategoryEntry.IsValid())
3262     Переходит к следующей итерации — continue;
3265   Объявляет — const FSoundDashboardEntry& CategorySoundEntry = CastEntry(*CategoryEntry);
3267   Если (CategorySoundEntry.EntryType == ESoundDashboardEntryType::Pinned)
3269     Перебор — for (const TSharedPtr<IDashboardDataTreeViewEntry>& PinnedCategoryEntry : CategoryEntry->Children)
3271       Если (!PinnedCategoryEntry.IsValid())
3273         Переходит к следующей итерации — continue;
3276       Перебор — for (const TSharedPtr<IDashboardDataTreeViewEntry>& ChildEntry : PinnedCategoryEntry->Children)
3278         Если (!ChildEntry.IsValid())
3280           Переходит к следующей итерации — continue;
3283         Объявляет — const FSoundDashboardEntry& ActiveSoundEntry = CastEntry(*ChildEntry);
3284         Если (ActiveSoundsToggledOff.Contains(ActiveSoundEntry.ActiveSoundPlayOrder))
3286           Вызывает SetShowPlot(CategoryEntry, false)
3287           Вызывает SetShowPlot(PinnedCategoryEntry, false)
3288           Вызывает SetShowPlot(ChildEntry, false)
3293   Иначе
3295     Перебор — for (const TSharedPtr<IDashboardDataTreeViewEntry>& ChildEntry : CategoryEntry->Children)
3297       Если (!ChildEntry.IsValid())
3299         Переходит к следующей итерации — continue;
3302       Объявляет — const FSoundDashboardEntry& ActiveSoundEntry = CastEntry(*ChildEntry);
3303       Если (ActiveSoundsToggledOff.Contains(ActiveSoundEntry.ActiveSoundPlayOrder))
3305         Вызывает SetShowPlot(CategoryEntry, false)
3306         Вызывает SetShowPlot(ChildEntry, false)
```

<a id="sym-100907"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::ProcessPlotData

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 3313 · function

```
void UE::Audio::Insights::FSoundDashboardViewFactory::ProcessPlotData()
```

AST · строки 3313–3333

```
3315 Ветка препроцессора — #if WITH_EDITOR
3316   Если (FilteredEntriesListView.IsValid())
3318     Вызывает OnProcessPlotData.Broadcast(DataViewEntries, FilteredEntriesListView->GetSelectedItems(), false /*bForceUpdate*/)
3320   Ветка препроцессора — #else
3321     Если (FilteredEntriesListView.IsValid())
3323       Вызывает OnProcessPlotData.Broadcast(DataViewEntries, FilteredEntriesListView->GetSelectedItems(), false /*bForceUpdate*/)
3325     Иначе
3329       Объявляет — const TArray<TSharedPtr<IDashboardDataTreeViewEntry>> EmptySelectedEntriesContainer;
3330       Вызывает OnProcessPlotData.Broadcast(DataViewEntries, EmptySelectedEntriesContainer, false /*bForceUpdate*/)
```

<a id="sym-100908"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::GetPlotColumnInfo

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 3335 · function

```
TMap<FName,FSoundPlotsWidgetView::FPlotColumnInfo> UE::Audio::Insights::FSoundDashboardViewFactory::GetPlotColumnInfo()
```

AST · строки 3335–3491

```
3337 Объявляет — using namespace FSoundDashboardViewFactoryPrivate;
3339 Объявляет — auto CreatePlotColumnInfo = [this]() { return TMap<FName, FSoundPlotsWidgetView::FPlotColumnInfo> { { AmplitudeColumnName, { AmplitudeColumnDisplayName, [](const IDashboardDataTreeViewEntry& InEntry) -> const ::Audio::TCircularAudioBuffer<FDataPoint>& { return CastEntry(InEntry).AmplitudeDataRange; }, [this](const float InValue) { return bDisplayAmpPeakInDb ? ::Audio::ConvertToDecibels(InValue) : InValue; }, [this]() { return bDisplayAmpPeakInDb ? FSlateStyle::Get().GetAmpFloatFormat() : FSlateStyle::Get().GetLinearVolumeFloatFormat(); }, [this]() { if (bDisplayAmpPeakInDb) { return FSoundPlotsDashboardPlotRanges::StaticStruct()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FSoundPlotsDashboardPlotRanges, Amplitude_dB)); } else { return FSoundPlotsDashboardPlotRanges::StaticStruct()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FSoundPlotsDashboardPlotRanges, Amplitude_Linear)); } }, [this]() { return bDisplayAmpPeakInDb ? DefaultPlotRanges.bUseCustomAmplitude_dBRange : DefaultPlotRanges.bUseCustomAmplitude_LinearRange; }, [this](bool bUseCustomYRange) { if (bDisplayAmpPeakInDb) { DefaultPlotRanges.bUseCustomAmplitude_dBRange = bUseCustomYRange; } else { DefaultPlotRanges.bUseCustomAmplitude_LinearRange = bUseCustomYRange; } OnDefaultPlotRangesChanged(); }, [this]() { return bDisplayAmpPeakInDb ? DefaultPlotRanges.Amplitude_dB : DefaultPlotRanges.Amplitude_Linear; }, [this](const FFloatInterval& Range, TOptional<ETextCommit::Type> CommitType) { if (bDisplayAmpPeakInDb) { DefaultPlotRanges.Amplitude_dB = Range; } else { DefaultPlotRanges.Amplitude_Linear = Range; } OnDefaultPlotRangesChanged(CommitType.IsSet()); } } }, { VolumeColumnName, { VolumeColumnDisplayName, [](const IDashboardDataTreeViewEntry& InEntry) -> const ::Audio::TCircularAudioBuffer<FDataPoint>& { return CastEntry(InEntry).VolumeDataRange; }, nullptr, [this]() { return FSlateStyle::Get().GetLinearVolumeFloatFormat(); }, []() { return FSoundPlotsDashboardPlotRanges::StaticStruct()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FSoundPlotsDashboardPlotRanges, Volume)); }, [this]() { return DefaultPlotRanges.bUseCustomVolumeRange; }, [this](bool bUseCustomYRange) { DefaultPlotRanges.bUseCustomVolumeRange = bUseCustomYRange; OnDefaultPlotRangesChanged(); }, [this]() { return DefaultPlotRanges.Volume; }, [this](const FFloatInterval& Range, TOptional<ETextCommit::Type> CommitType) { DefaultPlotRanges.Volume = Range; OnDefaultPlotRangesChanged(CommitType.IsSet()); } } }, { DistanceColumnName, { DistanceColumnDisplayName, [](const IDashboardDataTreeViewEntry& InEntry) -> const ::Audio::TCircularAudioBuffer<FDataPoint>& { return CastEntry(InEntry).DistanceDataRange; }, nullptr, [this]() { return FSlateStyle::Get().GetFreqFloatFormat(); }, []() { return FSoundPlotsDashboardPlotRanges::StaticStruct()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FSoundPlotsDashboardPlotRanges, Distance)); }, [this]() { return DefaultPlotRanges.bUseCustomDistanceRange; }, [this](bool bUseCustomYRange) { DefaultPlotRanges.bUseCustomDistanceRange = bUseCustomYRange; OnDefaultPlotRangesChanged(); }, [this]() { return DefaultPlotRanges.Distance; }, [this](const FFloatInterval& Range, TOptional<ETextCommit::Type> CommitType) { DefaultPlotRanges.Distance = Range; OnDefaultPlotRangesChanged(CommitType.IsSet()); } } }, { DistanceAttenuationColumnName, { DistanceAttenuationColumnDisplayName, [](const IDashboardDataTreeViewEntry& InEntry) -> const ::Audio::TCircularAudioBuffer<FDataPoint>& { return CastEntry(InEntry).DistanceAttenuationDataRange; }, nullptr, [this]() { return FSlateStyle::Get().GetLinearVolumeFloatFormat(); }, []() { return FSoundPlotsDashboardPlotRanges::StaticStruct()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FSoundPlotsDashboardPlotRanges, DistanceAttenuation)); }, [this]() { return DefaultPlotRanges.bUseCustomDistanceAttenuationRange; }, [this](bool bUseCustomYRange) { DefaultPlotRanges.bUseCustomDistanceAttenuationRange = bUseCustomYRange; OnDefaultPlotRangesChanged(); }, [this]() { return DefaultPlotRanges.DistanceAttenuation; }, [this](const FFloatInterval& Range, TOptional<ETextCommit::Type> CommitType) { DefaultPlotRanges.DistanceAttenuation = Range; OnDefaultPlotRangesChanged(CommitType.IsSet()); } } }, { PitchColumnName, { PitchColumnDisplayName, [](const IDashboardDataTreeViewEntry& InEntry) -> const ::Audio::TCircularAudioBuffer<FDataPoint>& { return CastEntry(InEntry).PitchDataRange; }, nullptr, [this]() { return FSlateStyle::Get().GetPitchFloatFormat(); }, []() { return FSoundPlotsDashboardPlotRanges::StaticStruct()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FSoundPlotsDashboardPlotRanges, Pitch)); }, [this]() { return DefaultPlotRanges.bUseCustomPitchRange; }, [this](bool bUseCustomYRange) { DefaultPlotRanges.bUseCustomPitchRange = bUseCustomYRange; OnDefaultPlotRangesChanged(); }, [this]() { return DefaultPlotRanges.Pitch; }, [this](const FFloatInterval& Range, TOptional<ETextCommit::Type> CommitType) { DefaultPlotRanges.Pitch = Range; OnDefaultPlotRangesChanged(CommitType.IsSet()); } } }, { PriorityColumnName, { PriorityColumnDisplayName, [](const IDashboardDataTreeViewEntry& InEntry) -> const ::Audio::TCircularAudioBuffer<FDataPoint>& { return CastEntry(InEntry).PriorityDataRange; }, nullptr, [this]() { return FSlateStyle::Get().GetLinearVolumeFloatFormat(); }, []() { return FSoundPlotsDashboardPlotRanges::StaticStruct()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FSoundPlotsDashboardPlotRanges, Priority)); }, [this]() { return DefaultPlotRanges.bUseCustomPriorityRange; }, [this](bool bUseCustomYRange) { DefaultPlotRanges.bUseCustomPriorityRange = bUseCustomYRange; OnDefaultPlotRangesChanged(); }, [this]() { return DefaultPlotRanges.Priority; }, [this](const FFloatInterval& Range, TOptional<ETextCommit::Type> CommitType) { DefaultPlotRanges.Priority = Range; OnDefaultPlotRangesChanged(CommitType.IsSet()); } } }, { LPFFreqColumnName, { LPFFreqColumnDisplayName, [](const IDashboardDataTreeViewEntry& InEntry) -> const ::Audio::TCircularAudioBuffer<FDataPoint>& { return CastEntry(InEntry).LPFFreqDataRange; }, nullptr, [this]() { return FSlateStyle::Get().GetFreqFloatFormat(); }, []() { return FSoundPlotsDashboardPlotRanges::StaticStruct()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FSoundPlotsDashboardPlotRanges, LPFFreq)); }, [this]() { return DefaultPlotRanges.bUseCustomLPFFreqRange; }, [this](bool bUseCustomYRange) { DefaultPlotRanges.bUseCustomLPFFreqRange = bUseCustomYRange; OnDefaultPlotRangesChanged(); }, [this]() { return DefaultPlotRanges.LPFFreq; }, [this](const FFloatInterval& Range, TOptional<ETextCommit::Type> CommitType) { DefaultPlotRanges.LPFFreq = Range; OnDefaultPlotRangesChanged(CommitType.IsSet()); } } }, { HPFFreqColumnName, { HPFFreqColumnDisplayName, [](const IDashboardDataTreeViewEntry& InEntry) -> const ::Audio::TCircularAudioBuffer<FDataPoint>& { return CastEntry(InEntry).HPFFreqDataRange; }, nullptr, [this]() { return FSlateStyle::Get().GetFreqFloatFormat(); }, []() { return FSoundPlotsDashboardPlotRanges::StaticStruct()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FSoundPlotsDashboardPlotRanges, HPFFreq)); }, [this]() { return DefaultPlotRanges.bUseCustomHPFFreqRange; }, [this](bool bUseCustomYRange) { DefaultPlotRanges.bUseCustomHPFFreqRange = bUseCustomYRange; OnDefaultPlotRangesChanged(); }, [this]() { return DefaultPlotRanges.HPFFreq; }, [this](const FFloatInterval& Range, TOptional<ETextCommit::Type> CommitType) { DefaultPlotRanges.HPFFreq = Range; OnDefaultPlotRangesChanged(CommitType.IsSet()); } } } }; };
3490 Возвращает CreatePlotColumnInfo()
```

<a id="sym-100909"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::GetPlotColumnInfo::__anonbc6d63266802

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 3340 · function

```
UE::Audio::Insights::FSoundDashboardViewFactory::GetPlotColumnInfo::__anonbc6d63266802()
```

Лямбда AST · строки 3340–3488

```
3339 Захват лямбды — [this]
3341 Возвращает TMap<FName, FSoundPlotsWidgetView::FPlotColumnInfo> { { AmplitudeColumnName, { AmplitudeColumnDisplayName, [](const IDashboardDataTreeViewEntry& InEntry) -> const ::Audio::TCircularAudioBuffer<FDataPoint>& { return CastEntry(InEntry).AmplitudeDataRange; }, [this](const float InValue) { return bDisplayAmpPeakInDb ? ::Audio::ConvertToDecibels(InValue) : InValue; }, [this]() { return bDisplayAmpPeakInDb ? FSlateStyle::Get().GetAmpFloatFormat() : FSlateStyle::Get().GetLinearVolumeFloatFormat(); }, [this]() { if (bDisplayAmpPeakInDb) { return FSoundPlotsDashboardPlotRanges::StaticStruct()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FSoundPlotsDashboardPlotRanges, Amplitude_dB)); } else { return FSoundPlotsDashboardPlotRanges::StaticStruct()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FSoundPlotsDashboardPlotRanges, Amplitude_Linear)); } }, [this]() { return bDisplayAmpPeakInDb ? DefaultPlotRanges.bUseCustomAmplitude_dBRange : DefaultPlotRanges.bUseCustomAmplitude_LinearRange; }, [this](bool bUseCustomYRange) { if (bDisplayAmpPeakInDb) { DefaultPlotRanges.bUseCustomAmplitude_dBRange = bUseCustomYRange; } else { DefaultPlotRanges.bUseCustomAmplitude_LinearRange = bUseCustomYRange; } OnDefaultPlotRangesChanged(); }, [this]() { return bDisplayAmpPeakInDb ? DefaultPlotRanges.Amplitude_dB : DefaultPlotRanges.Amplitude_Linear; }, [this](const FFloatInterval& Range, TOptional<ETextCommit::Type> CommitType) { if (bDisplayAmpPeakInDb) { DefaultPlotRanges.Amplitude_dB = Range; } else { DefaultPlotRanges.Amplitude_Linear = Range; } OnDefaultPlotRangesChanged(CommitType.IsSet()); } } }, { VolumeColumnName, { VolumeColumnDisplayName, [](const IDashboardDataTreeViewEntry& InEntry) -> const ::Audio::TCircularAudioBuffer<FDataPoint>& { return CastEntry(InEntry).VolumeDataRange; }, nullptr, [this]() { return FSlateStyle::Get().GetLinearVolumeFloatFormat(); }, []() { return FSoundPlotsDashboardPlotRanges::StaticStruct()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FSoundPlotsDashboardPlotRanges, Volume)); }, [this]() { return DefaultPlotRanges.bUseCustomVolumeRange; }, [this](bool bUseCustomYRange) { DefaultPlotRanges.bUseCustomVolumeRange = bUseCustomYRange; OnDefaultPlotRangesChanged(); }, [this]() { return DefaultPlotRanges.Volume; }, [this](const FFloatInterval& Range, TOptional<ETextCommit::Type> CommitType) { DefaultPlotRanges.Volume = Range; OnDefaultPlotRangesChanged(CommitType.IsSet()); } } }, { DistanceColumnName, { DistanceColumnDisplayName, [](const IDashboardDataTreeViewEntry& InEntry) -> const ::Audio::TCircularAudioBuffer<FDataPoint>& { return CastEntry(InEntry).DistanceDataRange; }, nullptr, [this]() { return FSlateStyle::Get().GetFreqFloatFormat(); }, []() { return FSoundPlotsDashboardPlotRanges::StaticStruct()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FSoundPlotsDashboardPlotRanges, Distance)); }, [this]() { return DefaultPlotRanges.bUseCustomDistanceRange; }, [this](bool bUseCustomYRange) { DefaultPlotRanges.bUseCustomDistanceRange = bUseCustomYRange; OnDefaultPlotRangesChanged(); }, [this]() { return DefaultPlotRanges.Distance; }, [this](const FFloatInterval& Range, TOptional<ETextCommit::Type> CommitType) { DefaultPlotRanges.Distance = Range; OnDefaultPlotRangesChanged(CommitType.IsSet()); } } }, { DistanceAttenuationColumnName, { DistanceAttenuationColumnDisplayName, [](const IDashboardDataTreeViewEntry& InEntry) -> const ::Audio::TCircularAudioBuffer<FDataPoint>& { return CastEntry(InEntry).DistanceAttenuationDataRange; }, nullptr, [this]() { return FSlateStyle::Get().GetLinearVolumeFloatFormat(); }, []() { return FSoundPlotsDashboardPlotRanges::StaticStruct()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FSoundPlotsDashboardPlotRanges, DistanceAttenuation)); }, [this]() { return DefaultPlotRanges.bUseCustomDistanceAttenuationRange; }, [this](bool bUseCustomYRange) { DefaultPlotRanges.bUseCustomDistanceAttenuationRange = bUseCustomYRange; OnDefaultPlotRangesChanged(); }, [this]() { return DefaultPlotRanges.DistanceAttenuation; }, [this](const FFloatInterval& Range, TOptional<ETextCommit::Type> CommitType) { DefaultPlotRanges.DistanceAttenuation = Range; OnDefaultPlotRangesChanged(CommitType.IsSet()); } } }, { PitchColumnName, { PitchColumnDisplayName, [](const IDashboardDataTreeViewEntry& InEntry) -> const ::Audio::TCircularAudioBuffer<FDataPoint>& { return CastEntry(InEntry).PitchDataRange; }, nullptr, [this]() { return FSlateStyle::Get().GetPitchFloatFormat(); }, []() { return FSoundPlotsDashboardPlotRanges::StaticStruct()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FSoundPlotsDashboardPlotRanges, Pitch)); }, [this]() { return DefaultPlotRanges.bUseCustomPitchRange; }, [this](bool bUseCustomYRange) { DefaultPlotRanges.bUseCustomPitchRange = bUseCustomYRange; OnDefaultPlotRangesChanged(); }, [this]() { return DefaultPlotRanges.Pitch; }, [this](const FFloatInterval& Range, TOptional<ETextCommit::Type> CommitType) { DefaultPlotRanges.Pitch = Range; OnDefaultPlotRangesChanged(CommitType.IsSet()); } } }, { PriorityColumnName, { PriorityColumnDisplayName, [](const IDashboardDataTreeViewEntry& InEntry) -> const ::Audio::TCircularAudioBuffer<FDataPoint>& { return CastEntry(InEntry).PriorityDataRange; }, nullptr, [this]() { return FSlateStyle::Get().GetLinearVolumeFloatFormat(); }, []() { return FSoundPlotsDashboardPlotRanges::StaticStruct()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FSoundPlotsDashboardPlotRanges, Priority)); }, [this]() { return DefaultPlotRanges.bUseCustomPriorityRange; }, [this](bool bUseCustomYRange) { DefaultPlotRanges.bUseCustomPriorityRange = bUseCustomYRange; OnDefaultPlotRangesChanged(); }, [this]() { return DefaultPlotRanges.Priority; }, [this](const FFloatInterval& Range, TOptional<ETextCommit::Type> CommitType) { DefaultPlotRanges.Priority = Range; OnDefaultPlotRangesChanged(CommitType.IsSet()); } } }, { LPFFreqColumnName, { LPFFreqColumnDisplayName, [](const IDashboardDataTreeViewEntry& InEntry) -> const ::Audio::TCircularAudioBuffer<FDataPoint>& { return CastEntry(InEntry).LPFFreqDataRange; }, nullptr, [this]() { return FSlateStyle::Get().GetFreqFloatFormat(); }, []() { return FSoundPlotsDashboardPlotRanges::StaticStruct()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FSoundPlotsDashboardPlotRanges, LPFFreq)); }, [this]() { return DefaultPlotRanges.bUseCustomLPFFreqRange; }, [this](bool bUseCustomYRange) { DefaultPlotRanges.bUseCustomLPFFreqRange = bUseCustomYRange; OnDefaultPlotRangesChanged(); }, [this]() { return DefaultPlotRanges.LPFFreq; }, [this](const FFloatInterval& Range, TOptional<ETextCommit::Type> CommitType) { DefaultPlotRanges.LPFFreq = Range; OnDefaultPlotRangesChanged(CommitType.IsSet()); } } }, { HPFFreqColumnName, { HPFFreqColumnDisplayName, [](const IDashboardDataTreeViewEntry& InEntry) -> const ::Audio::TCircularAudioBuffer<FDataPoint>& { return CastEntry(InEntry).HPFFreqDataRange; }, nullptr, [this]() { return FSlateStyle::Get().GetFreqFloatFormat(); }, []() { return FSoundPlotsDashboardPlotRanges::StaticStruct()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FSoundPlotsDashboardPlotRanges, HPFFreq)); }, [this]() { return DefaultPlotRanges.bUseCustomHPFFreqRange; }, [this](bool bUseCustomYRange) { DefaultPlotRanges.bUseCustomHPFFreqRange = bUseCustomYRange; OnDefaultPlotRangesChanged(); }, [this]() { return DefaultPlotRanges.HPFFreq; }, [this](const FFloatInterval& Range, TOptional<ETextCommit::Type> CommitType) { DefaultPlotRanges.HPFFreq = Range; OnDefaultPlotRangesChanged(CommitType.IsSet()); } } } }
```

<a id="sym-100910"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::GetPlotColumnInfo::__anonbc6d63266802::__anonbc6d63266902

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 3347 · function

```
const::Audio::TCircularAudioBuffer<FDataPoint> & UE::Audio::Insights::FSoundDashboardViewFactory::GetPlotColumnInfo::__anonbc6d63266802::__anonbc6d63266902(const IDashboardDataTreeViewEntry& InEntry)
```

Лямбда AST · строки 3347–3347

```
3347 Захват лямбды — []
3347 Возвращает CastEntry(InEntry).AmplitudeDataRange
```

<a id="sym-100911"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::GetPlotColumnInfo::__anonbc6d63266802::__anonbc6d63266a02

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 3348 · function

```
UE::Audio::Insights::FSoundDashboardViewFactory::GetPlotColumnInfo::__anonbc6d63266802::__anonbc6d63266a02(const float InValue)
```

Лямбда AST · строки 3348–3348

```
3348 Захват лямбды — [this]
3348 Возвращает bDisplayAmpPeakInDb ? ::Audio::ConvertToDecibels(InValue) : InValue
```

<a id="sym-100912"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::GetPlotColumnInfo::__anonbc6d63266802::__anonbc6d63266b02

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 3349 · function

```
UE::Audio::Insights::FSoundDashboardViewFactory::GetPlotColumnInfo::__anonbc6d63266802::__anonbc6d63266b02()
```

Лямбда AST · строки 3349–3349

```
3349 Захват лямбды — [this]
3349 Возвращает bDisplayAmpPeakInDb ? FSlateStyle::Get().GetAmpFloatFormat() : FSlateStyle::Get().GetLinearVolumeFloatFormat()
```

<a id="sym-100913"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::GetPlotColumnInfo::__anonbc6d63266802::__anonbc6d63266c02

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 3351 · function

```
UE::Audio::Insights::FSoundDashboardViewFactory::GetPlotColumnInfo::__anonbc6d63266802::__anonbc6d63266c02()
```

Лямбда AST · строки 3351–3360

```
3350 Захват лямбды — [this]
3352 Если (bDisplayAmpPeakInDb)
3354   Возвращает FSoundPlotsDashboardPlotRanges::StaticStruct()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FSoundPlotsDashboardPlotRanges, Amplitude_dB))
3356 Иначе
3358   Возвращает FSoundPlotsDashboardPlotRanges::StaticStruct()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FSoundPlotsDashboardPlotRanges, Amplitude_Linear))
```

<a id="sym-100914"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::GetPlotColumnInfo::__anonbc6d63266802::__anonbc6d63266d02

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 3361 · function

```
UE::Audio::Insights::FSoundDashboardViewFactory::GetPlotColumnInfo::__anonbc6d63266802::__anonbc6d63266d02()
```

Лямбда AST · строки 3361–3361

```
3361 Захват лямбды — [this]
3361 Возвращает bDisplayAmpPeakInDb ? DefaultPlotRanges.bUseCustomAmplitude_dBRange : DefaultPlotRanges.bUseCustomAmplitude_LinearRange
```

<a id="sym-100915"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::GetPlotColumnInfo::__anonbc6d63266802::__anonbc6d63266e02

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 3363 · function

```
UE::Audio::Insights::FSoundDashboardViewFactory::GetPlotColumnInfo::__anonbc6d63266802::__anonbc6d63266e02(bool bUseCustomYRange)
```

Лямбда AST · строки 3363–3373

```
3362 Захват лямбды — [this]
3364 Если (bDisplayAmpPeakInDb)
3366   Записывает в DefaultPlotRanges.bUseCustomAmplitude_dBRange значение bUseCustomYRange
3368 Иначе
3370   Записывает в DefaultPlotRanges.bUseCustomAmplitude_LinearRange значение bUseCustomYRange
3372 Вызывает OnDefaultPlotRangesChanged()
```

<a id="sym-100916"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::GetPlotColumnInfo::__anonbc6d63266802::__anonbc6d63266f02

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 3374 · function

```
UE::Audio::Insights::FSoundDashboardViewFactory::GetPlotColumnInfo::__anonbc6d63266802::__anonbc6d63266f02()
```

Лямбда AST · строки 3374–3374

```
3374 Захват лямбды — [this]
3374 Возвращает bDisplayAmpPeakInDb ? DefaultPlotRanges.Amplitude_dB : DefaultPlotRanges.Amplitude_Linear
```

<a id="sym-100917"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::GetPlotColumnInfo::__anonbc6d63266802::__anonbc6d63267002

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 3376 · function

```
UE::Audio::Insights::FSoundDashboardViewFactory::GetPlotColumnInfo::__anonbc6d63266802::__anonbc6d63267002(const FFloatInterval& Range, TOptional<ETextCommit::Type> CommitType)
```

Лямбда AST · строки 3376–3386

```
3375 Захват лямбды — [this]
3377 Если (bDisplayAmpPeakInDb)
3379   Записывает в DefaultPlotRanges.Amplitude_dB значение Range
3381 Иначе
3383   Записывает в DefaultPlotRanges.Amplitude_Linear значение Range
3385 Вызывает OnDefaultPlotRangesChanged(CommitType.IsSet())
```

<a id="sym-100918"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::GetPlotColumnInfo::__anonbc6d63266802::__anonbc6d63267102

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 3393 · function

```
const::Audio::TCircularAudioBuffer<FDataPoint> & UE::Audio::Insights::FSoundDashboardViewFactory::GetPlotColumnInfo::__anonbc6d63266802::__anonbc6d63267102(const IDashboardDataTreeViewEntry& InEntry)
```

Лямбда AST · строки 3393–3393

```
3393 Захват лямбды — []
3393 Возвращает CastEntry(InEntry).VolumeDataRange
```

<a id="sym-100919"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::GetPlotColumnInfo::__anonbc6d63266802::__anonbc6d63267202

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 3395 · function

```
UE::Audio::Insights::FSoundDashboardViewFactory::GetPlotColumnInfo::__anonbc6d63266802::__anonbc6d63267202()
```

Лямбда AST · строки 3395–3395

```
3395 Захват лямбды — [this]
3395 Возвращает FSlateStyle::Get().GetLinearVolumeFloatFormat()
```

<a id="sym-100920"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::GetPlotColumnInfo::__anonbc6d63266802::__anonbc6d63267302

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 3396 · function

```
UE::Audio::Insights::FSoundDashboardViewFactory::GetPlotColumnInfo::__anonbc6d63266802::__anonbc6d63267302()
```

Лямбда AST · строки 3396–3396

```
3396 Захват лямбды — []
3396 Возвращает FSoundPlotsDashboardPlotRanges::StaticStruct()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FSoundPlotsDashboardPlotRanges, Volume))
```

<a id="sym-100921"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::GetPlotColumnInfo::__anonbc6d63266802::__anonbc6d63267402

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 3397 · function

```
UE::Audio::Insights::FSoundDashboardViewFactory::GetPlotColumnInfo::__anonbc6d63266802::__anonbc6d63267402()
```

Лямбда AST · строки 3397–3397

```
3397 Захват лямбды — [this]
3397 Возвращает DefaultPlotRanges.bUseCustomVolumeRange
```

<a id="sym-100922"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::GetPlotColumnInfo::__anonbc6d63266802::__anonbc6d63267502

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 3398 · function

```
UE::Audio::Insights::FSoundDashboardViewFactory::GetPlotColumnInfo::__anonbc6d63266802::__anonbc6d63267502(bool bUseCustomYRange)
```

Лямбда AST · строки 3398–3398

```
3398 Захват лямбды — [this]
3398 Записывает в DefaultPlotRanges.bUseCustomVolumeRange значение bUseCustomYRange
3398 Вызывает OnDefaultPlotRangesChanged()
```

<a id="sym-100923"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::GetPlotColumnInfo::__anonbc6d63266802::__anonbc6d63267602

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 3399 · function

```
UE::Audio::Insights::FSoundDashboardViewFactory::GetPlotColumnInfo::__anonbc6d63266802::__anonbc6d63267602()
```

Лямбда AST · строки 3399–3399

```
3399 Захват лямбды — [this]
3399 Возвращает DefaultPlotRanges.Volume
```

<a id="sym-100924"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::GetPlotColumnInfo::__anonbc6d63266802::__anonbc6d63267702

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 3400 · function

```
UE::Audio::Insights::FSoundDashboardViewFactory::GetPlotColumnInfo::__anonbc6d63266802::__anonbc6d63267702(const FFloatInterval& Range, TOptional<ETextCommit::Type> CommitType)
```

Лямбда AST · строки 3400–3400

```
3400 Захват лямбды — [this]
3400 Записывает в DefaultPlotRanges.Volume значение Range
3400 Вызывает OnDefaultPlotRangesChanged(CommitType.IsSet())
```

<a id="sym-100925"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::GetPlotColumnInfo::__anonbc6d63266802::__anonbc6d63267802

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 3407 · function

```
const::Audio::TCircularAudioBuffer<FDataPoint> & UE::Audio::Insights::FSoundDashboardViewFactory::GetPlotColumnInfo::__anonbc6d63266802::__anonbc6d63267802(const IDashboardDataTreeViewEntry& InEntry)
```

Лямбда AST · строки 3407–3407

```
3407 Захват лямбды — []
3407 Возвращает CastEntry(InEntry).DistanceDataRange
```

<a id="sym-100926"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::GetPlotColumnInfo::__anonbc6d63266802::__anonbc6d63267902

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 3409 · function

```
UE::Audio::Insights::FSoundDashboardViewFactory::GetPlotColumnInfo::__anonbc6d63266802::__anonbc6d63267902()
```

Лямбда AST · строки 3409–3409

```
3409 Захват лямбды — [this]
3409 Возвращает FSlateStyle::Get().GetFreqFloatFormat()
```

<a id="sym-100927"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::GetPlotColumnInfo::__anonbc6d63266802::__anonbc6d63267a02

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 3410 · function

```
UE::Audio::Insights::FSoundDashboardViewFactory::GetPlotColumnInfo::__anonbc6d63266802::__anonbc6d63267a02()
```

Лямбда AST · строки 3410–3410

```
3410 Захват лямбды — []
3410 Возвращает FSoundPlotsDashboardPlotRanges::StaticStruct()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FSoundPlotsDashboardPlotRanges, Distance))
```

<a id="sym-100928"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::GetPlotColumnInfo::__anonbc6d63266802::__anonbc6d63267b02

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 3411 · function

```
UE::Audio::Insights::FSoundDashboardViewFactory::GetPlotColumnInfo::__anonbc6d63266802::__anonbc6d63267b02()
```

Лямбда AST · строки 3411–3411

```
3411 Захват лямбды — [this]
3411 Возвращает DefaultPlotRanges.bUseCustomDistanceRange
```

<a id="sym-100929"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::GetPlotColumnInfo::__anonbc6d63266802::__anonbc6d63267c02

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 3412 · function

```
UE::Audio::Insights::FSoundDashboardViewFactory::GetPlotColumnInfo::__anonbc6d63266802::__anonbc6d63267c02(bool bUseCustomYRange)
```

Лямбда AST · строки 3412–3412

```
3412 Захват лямбды — [this]
3412 Записывает в DefaultPlotRanges.bUseCustomDistanceRange значение bUseCustomYRange
3412 Вызывает OnDefaultPlotRangesChanged()
```

<a id="sym-100930"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::GetPlotColumnInfo::__anonbc6d63266802::__anonbc6d63267d02

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 3413 · function

```
UE::Audio::Insights::FSoundDashboardViewFactory::GetPlotColumnInfo::__anonbc6d63266802::__anonbc6d63267d02()
```

Лямбда AST · строки 3413–3413

```
3413 Захват лямбды — [this]
3413 Возвращает DefaultPlotRanges.Distance
```

<a id="sym-100931"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::GetPlotColumnInfo::__anonbc6d63266802::__anonbc6d63267e02

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 3414 · function

```
UE::Audio::Insights::FSoundDashboardViewFactory::GetPlotColumnInfo::__anonbc6d63266802::__anonbc6d63267e02(const FFloatInterval& Range, TOptional<ETextCommit::Type> CommitType)
```

Лямбда AST · строки 3414–3414

```
3414 Захват лямбды — [this]
3414 Записывает в DefaultPlotRanges.Distance значение Range
3414 Вызывает OnDefaultPlotRangesChanged(CommitType.IsSet())
```

<a id="sym-100932"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::GetPlotColumnInfo::__anonbc6d63266802::__anonbc6d63267f02

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 3421 · function

```
const::Audio::TCircularAudioBuffer<FDataPoint> & UE::Audio::Insights::FSoundDashboardViewFactory::GetPlotColumnInfo::__anonbc6d63266802::__anonbc6d63267f02(const IDashboardDataTreeViewEntry& InEntry)
```

Лямбда AST · строки 3421–3421

```
3421 Захват лямбды — []
3421 Возвращает CastEntry(InEntry).DistanceAttenuationDataRange
```

<a id="sym-100933"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::GetPlotColumnInfo::__anonbc6d63266802::__anonbc6d63268002

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 3423 · function

```
UE::Audio::Insights::FSoundDashboardViewFactory::GetPlotColumnInfo::__anonbc6d63266802::__anonbc6d63268002()
```

Лямбда AST · строки 3423–3423

```
3423 Захват лямбды — [this]
3423 Возвращает FSlateStyle::Get().GetLinearVolumeFloatFormat()
```

<a id="sym-100934"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::GetPlotColumnInfo::__anonbc6d63266802::__anonbc6d63268102

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 3424 · function

```
UE::Audio::Insights::FSoundDashboardViewFactory::GetPlotColumnInfo::__anonbc6d63266802::__anonbc6d63268102()
```

Лямбда AST · строки 3424–3424

```
3424 Захват лямбды — []
3424 Возвращает FSoundPlotsDashboardPlotRanges::StaticStruct()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FSoundPlotsDashboardPlotRanges, DistanceAttenuation))
```

<a id="sym-100935"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::GetPlotColumnInfo::__anonbc6d63266802::__anonbc6d63268202

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 3425 · function

```
UE::Audio::Insights::FSoundDashboardViewFactory::GetPlotColumnInfo::__anonbc6d63266802::__anonbc6d63268202()
```

Лямбда AST · строки 3425–3425

```
3425 Захват лямбды — [this]
3425 Возвращает DefaultPlotRanges.bUseCustomDistanceAttenuationRange
```

<a id="sym-100936"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::GetPlotColumnInfo::__anonbc6d63266802::__anonbc6d63268302

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 3426 · function

```
UE::Audio::Insights::FSoundDashboardViewFactory::GetPlotColumnInfo::__anonbc6d63266802::__anonbc6d63268302(bool bUseCustomYRange)
```

Лямбда AST · строки 3426–3426

```
3426 Захват лямбды — [this]
3426 Записывает в DefaultPlotRanges.bUseCustomDistanceAttenuationRange значение bUseCustomYRange
3426 Вызывает OnDefaultPlotRangesChanged()
```

<a id="sym-100937"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::GetPlotColumnInfo::__anonbc6d63266802::__anonbc6d63268402

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 3427 · function

```
UE::Audio::Insights::FSoundDashboardViewFactory::GetPlotColumnInfo::__anonbc6d63266802::__anonbc6d63268402()
```

Лямбда AST · строки 3427–3427

```
3427 Захват лямбды — [this]
3427 Возвращает DefaultPlotRanges.DistanceAttenuation
```

<a id="sym-100938"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::GetPlotColumnInfo::__anonbc6d63266802::__anonbc6d63268502

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 3428 · function

```
UE::Audio::Insights::FSoundDashboardViewFactory::GetPlotColumnInfo::__anonbc6d63266802::__anonbc6d63268502(const FFloatInterval& Range, TOptional<ETextCommit::Type> CommitType)
```

Лямбда AST · строки 3428–3428

```
3428 Захват лямбды — [this]
3428 Записывает в DefaultPlotRanges.DistanceAttenuation значение Range
3428 Вызывает OnDefaultPlotRangesChanged(CommitType.IsSet())
```

<a id="sym-100939"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::GetPlotColumnInfo::__anonbc6d63266802::__anonbc6d63268602

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 3435 · function

```
const::Audio::TCircularAudioBuffer<FDataPoint> & UE::Audio::Insights::FSoundDashboardViewFactory::GetPlotColumnInfo::__anonbc6d63266802::__anonbc6d63268602(const IDashboardDataTreeViewEntry& InEntry)
```

Лямбда AST · строки 3435–3435

```
3435 Захват лямбды — []
3435 Возвращает CastEntry(InEntry).PitchDataRange
```

<a id="sym-100940"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::GetPlotColumnInfo::__anonbc6d63266802::__anonbc6d63268702

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 3437 · function

```
UE::Audio::Insights::FSoundDashboardViewFactory::GetPlotColumnInfo::__anonbc6d63266802::__anonbc6d63268702()
```

Лямбда AST · строки 3437–3437

```
3437 Захват лямбды — [this]
3437 Возвращает FSlateStyle::Get().GetPitchFloatFormat()
```

<a id="sym-100941"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::GetPlotColumnInfo::__anonbc6d63266802::__anonbc6d63268802

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 3438 · function

```
UE::Audio::Insights::FSoundDashboardViewFactory::GetPlotColumnInfo::__anonbc6d63266802::__anonbc6d63268802()
```

Лямбда AST · строки 3438–3438

```
3438 Захват лямбды — []
3438 Возвращает FSoundPlotsDashboardPlotRanges::StaticStruct()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FSoundPlotsDashboardPlotRanges, Pitch))
```

<a id="sym-100942"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::GetPlotColumnInfo::__anonbc6d63266802::__anonbc6d63268902

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 3439 · function

```
UE::Audio::Insights::FSoundDashboardViewFactory::GetPlotColumnInfo::__anonbc6d63266802::__anonbc6d63268902()
```

Лямбда AST · строки 3439–3439

```
3439 Захват лямбды — [this]
3439 Возвращает DefaultPlotRanges.bUseCustomPitchRange
```

<a id="sym-100943"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::GetPlotColumnInfo::__anonbc6d63266802::__anonbc6d63268a02

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 3440 · function

```
UE::Audio::Insights::FSoundDashboardViewFactory::GetPlotColumnInfo::__anonbc6d63266802::__anonbc6d63268a02(bool bUseCustomYRange)
```

Лямбда AST · строки 3440–3440

```
3440 Захват лямбды — [this]
3440 Записывает в DefaultPlotRanges.bUseCustomPitchRange значение bUseCustomYRange
3440 Вызывает OnDefaultPlotRangesChanged()
```

<a id="sym-100944"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::GetPlotColumnInfo::__anonbc6d63266802::__anonbc6d63268b02

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 3441 · function

```
UE::Audio::Insights::FSoundDashboardViewFactory::GetPlotColumnInfo::__anonbc6d63266802::__anonbc6d63268b02()
```

Лямбда AST · строки 3441–3441

```
3441 Захват лямбды — [this]
3441 Возвращает DefaultPlotRanges.Pitch
```

<a id="sym-100945"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::GetPlotColumnInfo::__anonbc6d63266802::__anonbc6d63268c02

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 3442 · function

```
UE::Audio::Insights::FSoundDashboardViewFactory::GetPlotColumnInfo::__anonbc6d63266802::__anonbc6d63268c02(const FFloatInterval& Range, TOptional<ETextCommit::Type> CommitType)
```

Лямбда AST · строки 3442–3442

```
3442 Захват лямбды — [this]
3442 Записывает в DefaultPlotRanges.Pitch значение Range
3442 Вызывает OnDefaultPlotRangesChanged(CommitType.IsSet())
```

<a id="sym-100946"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::GetPlotColumnInfo::__anonbc6d63266802::__anonbc6d63268d02

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 3449 · function

```
const::Audio::TCircularAudioBuffer<FDataPoint> & UE::Audio::Insights::FSoundDashboardViewFactory::GetPlotColumnInfo::__anonbc6d63266802::__anonbc6d63268d02(const IDashboardDataTreeViewEntry& InEntry)
```

Лямбда AST · строки 3449–3449

```
3449 Захват лямбды — []
3449 Возвращает CastEntry(InEntry).PriorityDataRange
```

<a id="sym-100947"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::GetPlotColumnInfo::__anonbc6d63266802::__anonbc6d63268e02

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 3451 · function

```
UE::Audio::Insights::FSoundDashboardViewFactory::GetPlotColumnInfo::__anonbc6d63266802::__anonbc6d63268e02()
```

Лямбда AST · строки 3451–3451

```
3451 Захват лямбды — [this]
3451 Возвращает FSlateStyle::Get().GetLinearVolumeFloatFormat()
```

<a id="sym-100948"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::GetPlotColumnInfo::__anonbc6d63266802::__anonbc6d63268f02

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 3452 · function

```
UE::Audio::Insights::FSoundDashboardViewFactory::GetPlotColumnInfo::__anonbc6d63266802::__anonbc6d63268f02()
```

Лямбда AST · строки 3452–3452

```
3452 Захват лямбды — []
3452 Возвращает FSoundPlotsDashboardPlotRanges::StaticStruct()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FSoundPlotsDashboardPlotRanges, Priority))
```

<a id="sym-100949"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::GetPlotColumnInfo::__anonbc6d63266802::__anonbc6d63269002

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 3453 · function

```
UE::Audio::Insights::FSoundDashboardViewFactory::GetPlotColumnInfo::__anonbc6d63266802::__anonbc6d63269002()
```

Лямбда AST · строки 3453–3453

```
3453 Захват лямбды — [this]
3453 Возвращает DefaultPlotRanges.bUseCustomPriorityRange
```

<a id="sym-100950"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::GetPlotColumnInfo::__anonbc6d63266802::__anonbc6d63269102

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 3454 · function

```
UE::Audio::Insights::FSoundDashboardViewFactory::GetPlotColumnInfo::__anonbc6d63266802::__anonbc6d63269102(bool bUseCustomYRange)
```

Лямбда AST · строки 3454–3454

```
3454 Захват лямбды — [this]
3454 Записывает в DefaultPlotRanges.bUseCustomPriorityRange значение bUseCustomYRange
3454 Вызывает OnDefaultPlotRangesChanged()
```

<a id="sym-100951"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::GetPlotColumnInfo::__anonbc6d63266802::__anonbc6d63269202

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 3455 · function

```
UE::Audio::Insights::FSoundDashboardViewFactory::GetPlotColumnInfo::__anonbc6d63266802::__anonbc6d63269202()
```

Лямбда AST · строки 3455–3455

```
3455 Захват лямбды — [this]
3455 Возвращает DefaultPlotRanges.Priority
```

<a id="sym-100952"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::GetPlotColumnInfo::__anonbc6d63266802::__anonbc6d63269302

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 3456 · function

```
UE::Audio::Insights::FSoundDashboardViewFactory::GetPlotColumnInfo::__anonbc6d63266802::__anonbc6d63269302(const FFloatInterval& Range, TOptional<ETextCommit::Type> CommitType)
```

Лямбда AST · строки 3456–3456

```
3456 Захват лямбды — [this]
3456 Записывает в DefaultPlotRanges.Priority значение Range
3456 Вызывает OnDefaultPlotRangesChanged(CommitType.IsSet())
```

<a id="sym-100953"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::GetPlotColumnInfo::__anonbc6d63266802::__anonbc6d63269402

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 3463 · function

```
const::Audio::TCircularAudioBuffer<FDataPoint> & UE::Audio::Insights::FSoundDashboardViewFactory::GetPlotColumnInfo::__anonbc6d63266802::__anonbc6d63269402(const IDashboardDataTreeViewEntry& InEntry)
```

Лямбда AST · строки 3463–3463

```
3463 Захват лямбды — []
3463 Возвращает CastEntry(InEntry).LPFFreqDataRange
```

<a id="sym-100954"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::GetPlotColumnInfo::__anonbc6d63266802::__anonbc6d63269502

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 3465 · function

```
UE::Audio::Insights::FSoundDashboardViewFactory::GetPlotColumnInfo::__anonbc6d63266802::__anonbc6d63269502()
```

Лямбда AST · строки 3465–3465

```
3465 Захват лямбды — [this]
3465 Возвращает FSlateStyle::Get().GetFreqFloatFormat()
```

<a id="sym-100955"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::GetPlotColumnInfo::__anonbc6d63266802::__anonbc6d63269602

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 3466 · function

```
UE::Audio::Insights::FSoundDashboardViewFactory::GetPlotColumnInfo::__anonbc6d63266802::__anonbc6d63269602()
```

Лямбда AST · строки 3466–3466

```
3466 Захват лямбды — []
3466 Возвращает FSoundPlotsDashboardPlotRanges::StaticStruct()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FSoundPlotsDashboardPlotRanges, LPFFreq))
```

<a id="sym-100956"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::GetPlotColumnInfo::__anonbc6d63266802::__anonbc6d63269702

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 3467 · function

```
UE::Audio::Insights::FSoundDashboardViewFactory::GetPlotColumnInfo::__anonbc6d63266802::__anonbc6d63269702()
```

Лямбда AST · строки 3467–3467

```
3467 Захват лямбды — [this]
3467 Возвращает DefaultPlotRanges.bUseCustomLPFFreqRange
```

<a id="sym-100957"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::GetPlotColumnInfo::__anonbc6d63266802::__anonbc6d63269802

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 3468 · function

```
UE::Audio::Insights::FSoundDashboardViewFactory::GetPlotColumnInfo::__anonbc6d63266802::__anonbc6d63269802(bool bUseCustomYRange)
```

Лямбда AST · строки 3468–3468

```
3468 Захват лямбды — [this]
3468 Записывает в DefaultPlotRanges.bUseCustomLPFFreqRange значение bUseCustomYRange
3468 Вызывает OnDefaultPlotRangesChanged()
```

<a id="sym-100958"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::GetPlotColumnInfo::__anonbc6d63266802::__anonbc6d63269902

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 3469 · function

```
UE::Audio::Insights::FSoundDashboardViewFactory::GetPlotColumnInfo::__anonbc6d63266802::__anonbc6d63269902()
```

Лямбда AST · строки 3469–3469

```
3469 Захват лямбды — [this]
3469 Возвращает DefaultPlotRanges.LPFFreq
```

<a id="sym-100959"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::GetPlotColumnInfo::__anonbc6d63266802::__anonbc6d63269a02

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 3470 · function

```
UE::Audio::Insights::FSoundDashboardViewFactory::GetPlotColumnInfo::__anonbc6d63266802::__anonbc6d63269a02(const FFloatInterval& Range, TOptional<ETextCommit::Type> CommitType)
```

Лямбда AST · строки 3470–3470

```
3470 Захват лямбды — [this]
3470 Записывает в DefaultPlotRanges.LPFFreq значение Range
3470 Вызывает OnDefaultPlotRangesChanged(CommitType.IsSet())
```

<a id="sym-100960"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::GetPlotColumnInfo::__anonbc6d63266802::__anonbc6d63269b02

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 3477 · function

```
const::Audio::TCircularAudioBuffer<FDataPoint> & UE::Audio::Insights::FSoundDashboardViewFactory::GetPlotColumnInfo::__anonbc6d63266802::__anonbc6d63269b02(const IDashboardDataTreeViewEntry& InEntry)
```

Лямбда AST · строки 3477–3477

```
3477 Захват лямбды — []
3477 Возвращает CastEntry(InEntry).HPFFreqDataRange
```

<a id="sym-100961"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::GetPlotColumnInfo::__anonbc6d63266802::__anonbc6d63269c02

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 3479 · function

```
UE::Audio::Insights::FSoundDashboardViewFactory::GetPlotColumnInfo::__anonbc6d63266802::__anonbc6d63269c02()
```

Лямбда AST · строки 3479–3479

```
3479 Захват лямбды — [this]
3479 Возвращает FSlateStyle::Get().GetFreqFloatFormat()
```

<a id="sym-100962"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::GetPlotColumnInfo::__anonbc6d63266802::__anonbc6d63269d02

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 3480 · function

```
UE::Audio::Insights::FSoundDashboardViewFactory::GetPlotColumnInfo::__anonbc6d63266802::__anonbc6d63269d02()
```

Лямбда AST · строки 3480–3480

```
3480 Захват лямбды — []
3480 Возвращает FSoundPlotsDashboardPlotRanges::StaticStruct()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FSoundPlotsDashboardPlotRanges, HPFFreq))
```

<a id="sym-100963"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::GetPlotColumnInfo::__anonbc6d63266802::__anonbc6d63269e02

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 3481 · function

```
UE::Audio::Insights::FSoundDashboardViewFactory::GetPlotColumnInfo::__anonbc6d63266802::__anonbc6d63269e02()
```

Лямбда AST · строки 3481–3481

```
3481 Захват лямбды — [this]
3481 Возвращает DefaultPlotRanges.bUseCustomHPFFreqRange
```

<a id="sym-100964"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::GetPlotColumnInfo::__anonbc6d63266802::__anonbc6d63269f02

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 3482 · function

```
UE::Audio::Insights::FSoundDashboardViewFactory::GetPlotColumnInfo::__anonbc6d63266802::__anonbc6d63269f02(bool bUseCustomYRange)
```

Лямбда AST · строки 3482–3482

```
3482 Захват лямбды — [this]
3482 Записывает в DefaultPlotRanges.bUseCustomHPFFreqRange значение bUseCustomYRange
3482 Вызывает OnDefaultPlotRangesChanged()
```

<a id="sym-100965"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::GetPlotColumnInfo::__anonbc6d63266802::__anonbc6d6326a002

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 3483 · function

```
UE::Audio::Insights::FSoundDashboardViewFactory::GetPlotColumnInfo::__anonbc6d63266802::__anonbc6d6326a002()
```

Лямбда AST · строки 3483–3483

```
3483 Захват лямбды — [this]
3483 Возвращает DefaultPlotRanges.HPFFreq
```

<a id="sym-100966"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::GetPlotColumnInfo::__anonbc6d63266802::__anonbc6d6326a102

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 3484 · function

```
UE::Audio::Insights::FSoundDashboardViewFactory::GetPlotColumnInfo::__anonbc6d63266802::__anonbc6d6326a102(const FFloatInterval& Range, TOptional<ETextCommit::Type> CommitType)
```

Лямбда AST · строки 3484–3484

```
3484 Захват лямбды — [this]
3484 Записывает в DefaultPlotRanges.HPFFreq значение Range
3484 Вызывает OnDefaultPlotRangesChanged(CommitType.IsSet())
```

<a id="sym-100967"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::SelectedItemsIncludesAnAsset

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 3493 · function

```
bool UE::Audio::Insights::FSoundDashboardViewFactory::SelectedItemsIncludesAnAsset() const
```

AST · строки 3493–3510

```
3495 Объявляет — using namespace FSoundDashboardViewFactoryPrivate;
3496 Если (!FilteredEntriesListView.IsValid())
3498   Возвращает false
3501 Перебор — for (const TSharedPtr<IDashboardDataTreeViewEntry>& SelectedEntry : FilteredEntriesListView->GetSelectedItems())
3503   Если (!IsCategoryItem(*SelectedEntry))
3505     Возвращает true
3509 Возвращает false
```

<a id="sym-100968"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::SelectionIncludesUnpinnedItem

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 3512 · function

```
bool UE::Audio::Insights::FSoundDashboardViewFactory::SelectionIncludesUnpinnedItem() const
```

AST · строки 3512–3537

```
3514 Объявляет — using namespace FSoundDashboardViewFactoryPrivate;
3516 Если (!FilteredEntriesListView.IsValid())
3518   Возвращает false
3521 Объявляет — const TArray<TSharedPtr<IDashboardDataTreeViewEntry>> SelectedItems = FilteredEntriesListView->GetSelectedItems();
3522 Перебор — for (const TSharedPtr<IDashboardDataTreeViewEntry>& SelectedItem : SelectedItems)
3524   Если (!SelectedItem.IsValid())
3526     Переходит к следующей итерации — continue;
3529   Объявляет — const FSoundDashboardEntry& SelectedSoundEntry = CastEntry(*SelectedItem);
3530   Если (SelectedSoundEntry.PinnedEntryType == FSoundDashboardEntry::EPinnedEntryType::None)
3532     Возвращает true
3536 Возвращает false
```

<a id="sym-100969"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::ClearSelection

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 3539 · function

```
void UE::Audio::Insights::FSoundDashboardViewFactory::ClearSelection()
```

AST · строки 3539–3551

```
3541 Если (FilteredEntriesListView == nullptr)
3543   Завершает вызов без значения
3549 Вызывает FilteredEntriesListView->ClearSelection()
3550 Вызывает FilteredEntriesListView->SetSelection(nullptr)
```

<a id="sym-100970"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::PinSound

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 3553 · function

```
void UE::Audio::Insights::FSoundDashboardViewFactory::PinSound()
```

AST · строки 3553–3579

```
3555 Если (FilteredEntriesListView.IsValid())
3557   Объявляет — const TArray<TSharedPtr<IDashboardDataTreeViewEntry>> SelectedItems = FilteredEntriesListView->GetSelectedItems();
3558   Объявляет — const bool bSelectionContainsAssets = SelectedItemsIncludesAnAsset();
3560   Перебор — for (TSharedPtr<IDashboardDataTreeViewEntry>& Entry : DataViewEntries)
3563     Если (SelectedItems.Contains(Entry) && !bSelectionContainsAssets)
3565       Перебор — for (TSharedPtr<IDashboardDataTreeViewEntry>& ChildEntry : Entry->Children)
3567         Вызывает MarkBranchAsPinned(ChildEntry, true /*bIsPinned*/)
3568         Вызывает CreatePinnedEntry(ChildEntry)
3571     Иначе
3573       Вызывает PinSelectedItems(Entry, SelectedItems)
3577   Вызывает ClearSelection()
```

<a id="sym-100971"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::UnpinSound

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 3581 · function

```
void UE::Audio::Insights::FSoundDashboardViewFactory::UnpinSound()
```

AST · строки 3581–3605

```
3583 Если (FilteredEntriesListView.IsValid() && PinnedItemEntries.IsValid())
3585   Объявляет — const TArray<TSharedPtr<IDashboardDataTreeViewEntry>> SelectedItems = FilteredEntriesListView->GetSelectedItems();
3586   Объявляет — const bool bSelectionContainsAssets = SelectedItemsIncludesAnAsset();
3589   Если (SelectedItems.Num() == 1 && SelectedItems[0] == PinnedItemEntries->GetPinnedSectionEntry())
3591     Перебор — for (TSharedPtr<IDashboardDataTreeViewEntry>& OriginalChildEntry : DataViewEntries)
3593       Вызывает MarkBranchAsPinned(OriginalChildEntry, false /*bIsPinned*/)
3596     Вызывает PinnedItemEntries.Reset()
3598   Иначе
3600     Вызывает UnpinSelectedItems(PinnedItemEntries, SelectedItems, bSelectionContainsAssets)
3603   Вызывает ClearSelection()
```

<a id="sym-100972"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::PinSelectedItems

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 3607 · function

```
void UE::Audio::Insights::FSoundDashboardViewFactory::PinSelectedItems(const TSharedPtr<IDashboardDataTreeViewEntry> & Entry,const TArray<TSharedPtr<IDashboardDataTreeViewEntry>> & SelectedItems)
```

AST · строки 3607–3644

```
3609 Объявляет — using namespace FSoundDashboardViewFactoryPrivate;
3611 Если (SelectedItems.Contains(Entry) && (!IsRootItem(Entry.ToSharedRef()) || TreeViewingMode != ESoundDashboardTreeViewingOptions::FullTree))
3613   Объявляет — const FSoundDashboardEntry& SoundEntry = CastEntry(*Entry);
3615   Если (SoundEntry.PinnedEntryType != FSoundDashboardEntry::EPinnedEntryType::HiddenOriginalEntry)
3617     Вызывает MarkBranchAsPinned(Entry, true /*bIsPinned*/)
3618     Вызывает CreatePinnedEntry(Entry)
3621 Иначе
3623   Перебор — for (const TSharedPtr<IDashboardDataTreeViewEntry>& Child : Entry->Children)
3625     Если (SelectedItems.Contains(Child))
3627       Если (TreeViewingMode == ESoundDashboardTreeViewingOptions::FullTree && IsRootItem(Entry.ToSharedRef()))
3629         Вызывает MarkBranchAsPinned(Child, true /*bIsPinned*/)
3630         Вызывает CreatePinnedEntry(Child)
3632       Иначе
3634         Вызывает MarkBranchAsPinned(Entry, true /*bIsPinned*/)
3635         Вызывает CreatePinnedEntry(Entry)
3638     Иначе
3640       Вызывает PinSelectedItems(Child, SelectedItems)
```

<a id="sym-100973"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::UnpinSelectedItems

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 3646 · function

```
void UE::Audio::Insights::FSoundDashboardViewFactory::UnpinSelectedItems(const TSharedPtr<FPinnedSoundEntryWrapper> & PinnedWrapperEntry,const TArray<TSharedPtr<IDashboardDataTreeViewEntry>> & SelectedItems,const bool bSelectionContainsAssets)
```

AST · строки 3646–3711

```
3648 Объявляет — using namespace FSoundDashboardViewFactoryPrivate;
3652 Перебор — for (const TSharedPtr<FPinnedSoundEntryWrapper>& PinnedWrapperChild : PinnedWrapperEntry->PinnedWrapperChildren)
3654   Объявляет — const TSharedPtr<IDashboardDataTreeViewEntry> OriginalChildEntry = PinnedWrapperChild->GetOriginalDataEntry();
3655   Если (!OriginalChildEntry.IsValid())
3657     Вызывает UnpinSelectedItems(PinnedWrapperChild, SelectedItems, bSelectionContainsAssets)
3658     Переходит к следующей итерации — continue;
3661   Объявляет — const FSoundDashboardEntry& OriginalChildSoundEntry = CastEntry(*OriginalChildEntry);
3663   Объявляет — const TSharedPtr<IDashboardDataTreeViewEntry>* FoundMatchingSelectedEntry = SelectedItems.FindByPredicate([&OriginalChildSoundEntry, bSelectionContainsAssets](const TSharedPtr<IDashboardDataTreeViewEntry> SelectedEntry) { if (!SelectedEntry.IsValid()) { return false; } const FSoundDashboardEntry& SelectedSoundEntry = CastEntry(*SelectedEntry); if (SelectedSoundEntry.PinnedEntryType != FSoundDashboardEntry::EPinnedEntryType::PinnedCopy) { return false; } if (SelectedSoundEntry.bIsCategory && !bSelectionContainsAssets) { return OriginalChildSoundEntry.EntryType == SelectedSoundEntry.EntryType; } return OriginalChildSoundEntry.GetEntryID() == SelectedSoundEntry.GetEntryID(); });
3684   Если (FoundMatchingSelectedEntry != nullptr)
3686     Если (IsCategoryItem(*PinnedWrapperEntry->GetPinnedSectionEntry()))
3689       Вызывает MarkBranchAsPinned(OriginalChildEntry, false /*bIsPinned*/)
3690       Вызывает PinnedWrapperChild->MarkToDelete()
3692     Иначе
3696       Объявляет — const TWeakPtr<IDashboardDataTreeViewEntry> OriginalPinnedEntry = PinnedWrapperEntry->GetOriginalDataEntry();
3697       Если (OriginalPinnedEntry.IsValid())
3699         Вызывает MarkBranchAsPinned(OriginalPinnedEntry.Pin(), false /*bIsPinned*/)
3700         Вызывает PinnedWrapperEntry->MarkToDelete()
3701         Выходит из ближайшего цикла или switch — break;
3705   Иначе
3708     Вызывает UnpinSelectedItems(PinnedWrapperChild, SelectedItems, bSelectionContainsAssets)
```

<a id="sym-100974"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::UnpinSelectedItems::__anonbc6d6326a202

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 3664 · function

```
UE::Audio::Insights::FSoundDashboardViewFactory::UnpinSelectedItems::__anonbc6d6326a202(const TSharedPtr<IDashboardDataTreeViewEntry> SelectedEntry)
```

Лямбда AST · строки 3664–3682

```
3663 Захват лямбды — [&OriginalChildSoundEntry, bSelectionContainsAssets]
3665 Если (!SelectedEntry.IsValid())
3667   Возвращает false
3670 Объявляет — const FSoundDashboardEntry& SelectedSoundEntry = CastEntry(*SelectedEntry);
3671 Если (SelectedSoundEntry.PinnedEntryType != FSoundDashboardEntry::EPinnedEntryType::PinnedCopy)
3673   Возвращает false
3676 Если (SelectedSoundEntry.bIsCategory && !bSelectionContainsAssets)
3678   Возвращает OriginalChildSoundEntry.EntryType == SelectedSoundEntry.EntryType
3681 Возвращает OriginalChildSoundEntry.GetEntryID() == SelectedSoundEntry.GetEntryID()
```

<a id="sym-100975"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::RecreatePinnedEntries

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 3713 · function

```
void UE::Audio::Insights::FSoundDashboardViewFactory::RecreatePinnedEntries(const TSharedPtr<IDashboardDataTreeViewEntry> & Entry)
```

AST · строки 3713–3759

```
3715 Объявляет — FSoundDashboardEntry& SoundEntry = FSoundDashboardViewFactoryPrivate::CastEntry(*Entry);
3717 Если (Entry->Children.IsEmpty() && SoundEntry.PinnedEntryType == FSoundDashboardEntry::EPinnedEntryType::HiddenOriginalEntry)
3719   Вызывает MarkBranchAsPinned(Entry, true /*bIsPinned*/)
3720   Вызывает CreatePinnedEntry(Entry)
3722 Иначе
3724   Объявляет — const bool bSoundEntryIsPinned = SoundEntry.PinnedEntryType == FSoundDashboardEntry::EPinnedEntryType::HiddenOriginalEntry;
3725   Перебор — for (const TSharedPtr<IDashboardDataTreeViewEntry>& Child : Entry->Children)
3727     Если (bSoundEntryIsPinned)
3729       Если (TreeViewingMode == ESoundDashboardTreeViewingOptions::FullTree && SoundEntry.bIsCategory)
3731         Вызывает MarkBranchAsPinned(Child, true /*bIsPinned*/)
3732         Вызывает CreatePinnedEntry(Child)
3734       Иначе
3736         Вызывает MarkBranchAsPinned(Entry, true /*bIsPinned*/)
3737         Вызывает CreatePinnedEntry(Entry)
3738         Выходит из ближайшего цикла или switch — break;
3741     Иначе
3743       Объявляет — const FSoundDashboardEntry& ChildEntry = FSoundDashboardViewFactoryPrivate::CastEntry(*Child);
3744       Объявляет — const bool bChildEntryIsPinned = ChildEntry.PinnedEntryType == FSoundDashboardEntry::EPinnedEntryType::HiddenOriginalEntry;
3746       Если (bChildEntryIsPinned && TreeViewingMode != ESoundDashboardTreeViewingOptions::FlatList && !SoundEntry.bIsCategory)
3748         Вызывает MarkBranchAsPinned(Entry, true /*bIsPinned*/)
3749         Вызывает CreatePinnedEntry(Entry)
3750         Выходит из ближайшего цикла или switch — break;
3752       Иначе
3754         Вызывает RecreatePinnedEntries(Child)
```

<a id="sym-100976"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::MarkBranchAsPinned

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 3761 · function

```
void UE::Audio::Insights::FSoundDashboardViewFactory::MarkBranchAsPinned(const TSharedPtr<IDashboardDataTreeViewEntry> Entry,const bool bIsPinned)
```

AST · строки 3761–3770

```
3763 Объявляет — FSoundDashboardEntry& SoundEntry = FSoundDashboardViewFactoryPrivate::CastEntry(*Entry);
3764 Записывает в SoundEntry.PinnedEntryType значение bIsPinned ? FSoundDashboardEntry::EPinnedEntryType::HiddenOriginalEntry : FSoundDashboardEntry::EPinnedEntryType::None
3766 Перебор — for (TSharedPtr<IDashboardDataTreeViewEntry> Child : Entry->Children)
3768   Вызывает MarkBranchAsPinned(Child, bIsPinned)
```

<a id="sym-100977"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::InitPinnedItemEntries

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 3772 · function

```
void UE::Audio::Insights::FSoundDashboardViewFactory::InitPinnedItemEntries()
```

AST · строки 3772–3786

```
3774 Если (PinnedItemEntries.IsValid())
3776   Завершает вызов без значения
3779 Объявляет — TSharedPtr<FSoundDashboardEntry> PinnedCategory = MakeShared<FSoundDashboardEntry>();
3780 Вызывает PinnedCategory->SetName(FSoundDashboardViewFactoryPrivate::PinnedCategoryName.ToString())
3781 Записывает в PinnedCategory->EntryType значение ESoundDashboardEntryType::Pinned
3782 Записывает в PinnedCategory->PinnedEntryType значение FSoundDashboardEntry::EPinnedEntryType::PinnedCopy
3783 Записывает в PinnedCategory->bIsCategory значение true
3785 Записывает в PinnedItemEntries значение MakeShared<FPinnedSoundEntryWrapper>(PinnedCategory)
```

<a id="sym-100978"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::CreatePinnedEntry

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 3788 · function

```
void UE::Audio::Insights::FSoundDashboardViewFactory::CreatePinnedEntry(TSharedPtr<IDashboardDataTreeViewEntry> Entry)
```

AST · строки 3788–3857

```
3790 Объявляет — using namespace FSoundDashboardViewFactoryPrivate;
3794 Вызывает InitPinnedItemEntries()
3796 Если (TreeViewingMode != ESoundDashboardTreeViewingOptions::FullTree)
3798   Вызывает PinnedItemEntries->AddChildEntry(Entry)
3800 Иначе
3802   Объявляет — const FSoundDashboardEntry& SoundEntry = CastEntry(*Entry);
3805   Объявляет — bool bFoundExistingCategory = false;
3806   Перебор — for (TSharedPtr<FPinnedSoundEntryWrapper> PinnedCategoryEntry : PinnedItemEntries->PinnedWrapperChildren)
3808     Если (!PinnedCategoryEntry.IsValid())
3810       Переходит к следующей итерации — continue;
3813     Объявляет — const FSoundDashboardEntry& PinnedCategorySoundDashboardEntry = CastEntry(*PinnedCategoryEntry->GetPinnedSectionEntry());
3815     Если (PinnedCategorySoundDashboardEntry.EntryType == SoundEntry.EntryType)
3817       Записывает в bFoundExistingCategory значение true
3819       Объявляет — const TSharedPtr<IDashboardDataTreeViewEntry>* FoundExisingEntry = PinnedCategorySoundDashboardEntry.Children.FindByPredicate([&SoundEntry](const TSharedPtr<IDashboardDataTreeViewEntry> PinnedEntry) { if (!PinnedEntry.IsValid()) { return false; } const FSoundDashboardEntry& ExistingPinnedEntry = CastEntry(*PinnedEntry); return ExistingPinnedEntry.GetEntryID() == SoundEntry.GetEntryID(); });
3831       Если (FoundExisingEntry == nullptr)
3833         Вызывает PinnedCategoryEntry->AddChildEntry(Entry)
3835       Выходит из ближайшего цикла или switch — break;
3840   Если (!bFoundExistingCategory)
3842     Перебор — for (const TSharedPtr<IDashboardDataTreeViewEntry>& DataCategoryEntry : DataViewEntries)
3844       Если (SoundEntry.EntryType == CastEntry(*DataCategoryEntry).EntryType)
3846         Объявляет — TSharedPtr<FSoundDashboardEntry> NewPinnedCategoryEntry = MakeShared<FSoundDashboardEntry>(CastEntry(*DataCategoryEntry));
3847         Вызывает NewPinnedCategoryEntry->Children.Reset()
3849         Объявляет — TSharedPtr<FPinnedSoundEntryWrapper> PinnedCategory = PinnedItemEntries->AddChildEntry(NewPinnedCategoryEntry);
3850         Вызывает PinnedCategory->AddChildEntry(Entry)
3852         Выходит из ближайшего цикла или switch — break;
```

<a id="sym-100979"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::CreatePinnedEntry::__anonbc6d6326a302

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 3820 · function

```
UE::Audio::Insights::FSoundDashboardViewFactory::CreatePinnedEntry::__anonbc6d6326a302(const TSharedPtr<IDashboardDataTreeViewEntry> PinnedEntry)
```

Лямбда AST · строки 3820–3828

```
3819 Захват лямбды — [&SoundEntry]
3821 Если (!PinnedEntry.IsValid())
3823   Возвращает false
3826 Объявляет — const FSoundDashboardEntry& ExistingPinnedEntry = CastEntry(*PinnedEntry);
3827 Возвращает ExistingPinnedEntry.GetEntryID() == SoundEntry.GetEntryID()
```

<a id="sym-100980"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::UpdatePinnedSection

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 3859 · function

```
void UE::Audio::Insights::FSoundDashboardViewFactory::UpdatePinnedSection()
```

AST · строки 3859–3921

```
3861 Если (bPinnedSectionNeedsRebuild)
3863   Если (!PinnedItemEntries.IsValid())
3865     Вызывает InitPinnedItemEntries()
3868   Вызывает RebuildPinnedSection()
3870   Объявляет — const int32 RebuiltChildren = PinnedItemEntries.IsValid() ? PinnedItemEntries->PinnedWrapperChildren.Num() : 0;
3876   Если (RebuiltChildren > 0)
3878     Записывает в bPinnedSectionNeedsRebuild значение false
3880   Иначе
3880     Если (const TSharedPtr<const FSoundTraceProvider> Provider = FindProvider<const FSoundTraceProvider>(false /*bEnsureIfMissing*/))
3882       Если (!Provider->HasCachedPinnedEntries())
3884         Записывает в bPinnedSectionNeedsRebuild значение false
3888   Завершает вызов без значения
3891 Если (!PinnedItemEntries.IsValid())
3893   Завершает вызов без значения
3896 Если (bTreeViewModeChanged)
3898   Вызывает RebuildPinnedSection()
3901 Вызывает PinnedItemEntries->CleanUp()
3903 Если (FPinnedSoundEntryWrapperPrivate::CanBeDeleted(PinnedItemEntries))
3905   Вызывает PinnedItemEntries.Reset()
3909   Если (const TSharedPtr<const FSoundTraceProvider> Provider = FindProvider<const FSoundTraceProvider>(false /*bEnsureIfMissing*/))
3911     Если (Provider->HasCachedPinnedEntries())
3913       Записывает в bPinnedSectionNeedsRebuild значение true
3917 Иначе
3919   Вызывает PinnedItemEntries->UpdateParams()
```

<a id="sym-100981"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::RebuildPinnedSection

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 3923 · function

```
void UE::Audio::Insights::FSoundDashboardViewFactory::RebuildPinnedSection()
```

AST · строки 3923–3951

```
3925 Объявляет — using namespace FSoundDashboardViewFactoryPrivate;
3927 Если (!PinnedItemEntries.IsValid())
3929   Завершает вызов без значения
3932 Вызывает PinnedItemEntries.Reset()
3933 Вызывает InitPinnedItemEntries()
3935 Перебор — for (TSharedPtr<IDashboardDataTreeViewEntry>& Entry : DataViewEntries)
3937   Объявляет — FSoundDashboardEntry& SoundEntry = CastEntry(*Entry);
3938   Если (SoundEntry.PinnedEntryType == FSoundDashboardEntry::EPinnedEntryType::HiddenOriginalEntry && SoundEntry.bIsCategory)
3940     Перебор — for (TSharedPtr<IDashboardDataTreeViewEntry>& ChildEntry : Entry->Children)
3942       Вызывает MarkBranchAsPinned(ChildEntry, true /*bIsPinned*/)
3943       Вызывает CreatePinnedEntry(ChildEntry)
3946   Иначе
3948     Вызывает RecreatePinnedEntries(Entry)
```

<a id="sym-100982"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::BrowseSoundAsset

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 3954 · function

```
void UE::Audio::Insights::FSoundDashboardViewFactory::BrowseSoundAsset() const
```

AST · строки 3954–3961

```
3956 Если (GEditor)
3958   Объявляет — TArray<UObject*> EditableAssets = GetSelectedEditableAssets();
3959   Вызывает GEditor->SyncBrowserToObjects(EditableAssets)
```

<a id="sym-100983"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::OpenSoundAsset

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundDashboardViewFactory.cpp, строка 3963 · function

```
void UE::Audio::Insights::FSoundDashboardViewFactory::OpenSoundAsset() const
```

AST · строки 3963–3973

```
3965 Если (GEditor && FilteredEntriesListView.IsValid())
3967   Объявляет — TArray<UObject*> Objects = GetSelectedEditableAssets();
3968   Если (UAssetEditorSubsystem* AssetSubsystem = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>())
3970     Вызывает AssetSubsystem->OpenEditorForAssets(Objects)
```

<a id="sym-100984"></a>

## UE::Audio::Insights::FSoundPlotsDashboardViewFactoryPrivate::CastEntry

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundPlotsDashboardViewFactory.cpp, строка 16 · function

```
const FSoundDashboardEntry & UE::Audio::Insights::FSoundPlotsDashboardViewFactoryPrivate::CastEntry(const IDashboardDataTreeViewEntry & InData)
```

Границы Ctags · строки 16–19

```
18 Возвращает static_cast<const FSoundDashboardEntry&>(InData)
```

<a id="sym-100985"></a>

## UE::Audio::Insights::FSoundPlotsDashboardViewFactory::GetName

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundPlotsDashboardViewFactory.cpp, строка 24 · function

```
FName UE::Audio::Insights::FSoundPlotsDashboardViewFactory::GetName() const
```

AST · строки 24–27

```
26 Возвращает "Plots"
```

<a id="sym-100986"></a>

## UE::Audio::Insights::FSoundPlotsDashboardViewFactory::GetDisplayName

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundPlotsDashboardViewFactory.cpp, строка 29 · function

```
FText UE::Audio::Insights::FSoundPlotsDashboardViewFactory::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "AudioDashboard_PlotsTab_Name", "Plots". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–32

```
31 Возвращает LOCTEXT("AudioDashboard_PlotsTab_Name", "Plots")
```

<a id="sym-100987"></a>

## UE::Audio::Insights::FSoundPlotsDashboardViewFactory::GetDefaultTabStack

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundPlotsDashboardViewFactory.cpp, строка 34 · function

```
EDefaultDashboardTabStack UE::Audio::Insights::FSoundPlotsDashboardViewFactory::GetDefaultTabStack() const
```

AST · строки 34–37

```
36 Возвращает EDefaultDashboardTabStack::Plots
```

<a id="sym-100988"></a>

## UE::Audio::Insights::FSoundPlotsDashboardViewFactory::GetIcon

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundPlotsDashboardViewFactory.cpp, строка 39 · function

```
FSlateIcon UE::Audio::Insights::FSoundPlotsDashboardViewFactory::GetIcon() const
```

AST · строки 39–42

```
41 Возвращает FSlateStyle::Get().CreateIcon("AudioInsights.Icon.SoundDashboard.Plots")
```

<a id="sym-100989"></a>

## UE::Audio::Insights::FSoundPlotsDashboardViewFactory::MakeWidget

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundPlotsDashboardViewFactory.cpp, строка 44 · function

```
TSharedRef<SWidget> UE::Audio::Insights::FSoundPlotsDashboardViewFactory::MakeWidget(TSharedRef<SDockTab> OwnerTab,const FSpawnTabArgs & SpawnTabArgs)
```

AST · строки 44–47

```
46 Возвращает PlotsWidget ? PlotsWidget->MakeWidget() : SNullWidget::NullWidget
```

<a id="sym-100990"></a>

## UE::Audio::Insights::FSoundPlotsDashboardViewFactory::InitPlots

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundPlotsDashboardViewFactory.cpp, строка 49 · function

```
void UE::Audio::Insights::FSoundPlotsDashboardViewFactory::InitPlots(const TSharedRef<FSoundDashboardViewFactory> SoundsDashboard)
```

AST · строки 49–59

```
51 Объявляет — using namespace FSoundPlotsDashboardViewFactoryPrivate;
53 Объявляет — TMap<FName, FSoundPlotsWidgetView::FPlotColumnInfo> ColumnInfo = SoundsDashboard->GetPlotColumnInfo();
54 Записывает в PlotsWidget значение MakeShared<FSoundPlotsWidgetView>(MoveTemp(ColumnInfo), [](const IDashboardDataTreeViewEntry& InEntry) -> bool { return CastEntry(InEntry).bIsPlotActive; })
56 Записывает в OnProcessPlotData значение SoundsDashboard->OnProcessPlotData.AddSP(this, &FSoundPlotsDashboardViewFactory::ProcessPlotData)
57 Записывает в OnUpdatePlotVisibility значение SoundsDashboard->OnUpdatePlotVisibility.AddSP(this, &FSoundPlotsDashboardViewFactory::UpdatePlotVisibility)
58 Записывает в OnUpdatePlotSelection значение SoundsDashboard->OnUpdatePlotSelection.AddSP(this, &FSoundPlotsDashboardViewFactory::UpdatePlotSelection)
```

<a id="sym-100991"></a>

## UE::Audio::Insights::FSoundPlotsDashboardViewFactory::InitPlots::__anond18982380102

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundPlotsDashboardViewFactory.cpp, строка 54 · function

```
bool UE::Audio::Insights::FSoundPlotsDashboardViewFactory::InitPlots::__anond18982380102(const IDashboardDataTreeViewEntry& InEntry)
```

Лямбда AST · строки 54–54

```
54 Захват лямбды — []
54 Возвращает CastEntry(InEntry).bIsPlotActive
```

<a id="sym-100992"></a>

## UE::Audio::Insights::FSoundPlotsDashboardViewFactory::ProcessPlotData

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundPlotsDashboardViewFactory.cpp, строка 61 · function

```
void UE::Audio::Insights::FSoundPlotsDashboardViewFactory::ProcessPlotData(const TArray<TSharedPtr<IDashboardDataTreeViewEntry>> & DataViewEntries,const TArray<TSharedPtr<IDashboardDataTreeViewEntry>> & SelectedEntries,const bool bForceUpdate)
```

AST · строки 61–67

```
63 Если (PlotsWidget.IsValid())
65   Вызывает PlotsWidget->ProcessPlotData(DataViewEntries, SelectedEntries, bForceUpdate)
```

<a id="sym-100993"></a>

## UE::Audio::Insights::FSoundPlotsDashboardViewFactory::UpdatePlotVisibility

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundPlotsDashboardViewFactory.cpp, строка 69 · function

```
void UE::Audio::Insights::FSoundPlotsDashboardViewFactory::UpdatePlotVisibility(const TArray<TSharedPtr<IDashboardDataTreeViewEntry>> & DataViewEntries)
```

AST · строки 69–75

```
71 Если (PlotsWidget.IsValid())
73   Вызывает PlotsWidget->UpdatePlotVisibility(DataViewEntries)
```

<a id="sym-100994"></a>

## UE::Audio::Insights::FSoundPlotsDashboardViewFactory::UpdatePlotSelection

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundPlotsDashboardViewFactory.cpp, строка 77 · function

```
void UE::Audio::Insights::FSoundPlotsDashboardViewFactory::UpdatePlotSelection(const TArray<TSharedPtr<IDashboardDataTreeViewEntry>> & SelectedEntries)
```

AST · строки 77–83

```
79 Если (PlotsWidget.IsValid())
81   Вызывает PlotsWidget->UpdatePlotSelection(SelectedEntries)
```

<a id="sym-100995"></a>

## UE::Audio::Insights::FSoundPlotsWidgetView::FSoundPlotsWidgetView

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundPlotsWidgetView.cpp, строка 30 · function

```
UE::Audio::Insights::FSoundPlotsWidgetView::FSoundPlotsWidgetView(TMap<FName,FSoundPlotsWidgetView::FPlotColumnInfo> && InColumnInfo,const TFunction<bool (const IDashboardDataTreeViewEntry & InEntry)> InIsPlotEnabledForEntryFunc)
```

AST · строки 30–53

```
31 Инициализирует — : ColumnInfo(MoveTemp(InColumnInfo)) , IsPlotEnabledForEntryFunc(InIsPlotEnabledForEntryFunc)
34 Объявляет — FTraceModule& AudioInsightsTraceModule = static_cast<FTraceModule&>(FAudioInsightsModule::GetChecked().GetTraceModule());
35 Вызывает AudioInsightsTraceModule.OnAnalysisStarting.AddRaw(this, &FSoundPlotsWidgetView::OnAnalysisStarting)
37 Вызывает FSoundPlotsWidgetCommands::Register()
38 Вызывает BindCommands()
40 Ветка препроцессора — #if !WITH_EDITOR
41   Объявляет — FAudioInsightsModule& AudioInsightsModule = FAudioInsightsModule::GetChecked();
42   Объявляет — const TSharedPtr<FAudioInsightsComponent> AudioInsightsComponent = AudioInsightsModule.GetAudioInsightsComponent();
43   Если (AudioInsightsComponent.IsValid())
45     Вызывает AudioInsightsComponent->OnSessionAnalysisCompleted.AddRaw(this, &FSoundPlotsWidgetView::OnSessionAnalysisCompleted)
47     Если (!AudioInsightsComponent->GetIsLiveSession())
49       Записывает в GameState значение EGameState::LoadingTraceFile
```

<a id="sym-100996"></a>

## UE::Audio::Insights::FSoundPlotsWidgetView::~FSoundPlotsWidgetView

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundPlotsWidgetView.cpp, строка 55 · function

```
UE::Audio::Insights::FSoundPlotsWidgetView::~FSoundPlotsWidgetView()
```

AST · строки 55–73

```
57 Вызывает FSoundPlotsWidgetCommands::Unregister()
59 Если (FModuleManager::Get().IsModuleLoaded("AudioInsights") && IModularFeatures::Get().IsModularFeatureAvailable(TraceServices::ModuleFeatureName))
61   Объявляет — FTraceModule& TraceModule = static_cast<FTraceModule&>(FAudioInsightsModule::GetChecked().GetTraceModule());
62   Вызывает TraceModule.OnAnalysisStarting.RemoveAll(this)
64   Ветка препроцессора — #if !WITH_EDITOR
65     Объявляет — FAudioInsightsModule& AudioInsightsModule = FAudioInsightsModule::GetChecked();
66     Объявляет — const TSharedPtr<FAudioInsightsComponent> AudioInsightsComponent = AudioInsightsModule.GetAudioInsightsComponent();
67     Если (AudioInsightsComponent.IsValid())
69       Вызывает AudioInsightsComponent->OnSessionAnalysisCompleted.RemoveAll(this)
```

<a id="sym-100997"></a>

## UE::Audio::Insights::FSoundPlotsWidgetView::MakeWidget

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundPlotsWidgetView.cpp, строка 75 · function

```
TSharedRef<SWidget> UE::Audio::Insights::FSoundPlotsWidgetView::MakeWidget()
```

AST · строки 75–97

```
77 Объявляет — FAudioInsightsModule& AudioInsightsModule = FAudioInsightsModule::GetChecked();
78 Вызывает AudioInsightsModule.GetTimingViewExtender().OnTimingViewTimeMarkerChanged.AddSP(this, &FSoundPlotsWidgetView::OnTimingViewTimeMarkerChanged)
79 Вызывает AudioInsightsModule.GetTimingViewExtender().OnTimeControlMethodReset.AddSP(this, &FSoundPlotsWidgetView::OnTimeControlMethodReset)
81 Ветка препроцессора — #if WITH_EDITOR
82   Вызывает FEditorDelegates::PostPIEStarted.AddSP(this, &FSoundPlotsWidgetView::OnPIEStarted)
83   Вызывает FEditorDelegates::EndPIE.AddSP(this, &FSoundPlotsWidgetView::OnPIEStopped)
84   Вызывает FEditorDelegates::PausePIE.AddSP(this, &FSoundPlotsWidgetView::OnPIEPaused)
85   Вызывает FEditorDelegates::ResumePIE.AddSP(this, &FSoundPlotsWidgetView::OnPIEResumed)
87   Вызывает FTraceAuxiliary::OnTraceStopped.AddSP(this, &FSoundPlotsWidgetView::OnTraceStopped)
88   Ветка препроцессора — #else
89     Объявляет — const TSharedPtr<FAudioInsightsComponent> AudioInsightsComponent = AudioInsightsModule.GetAudioInsightsComponent();
90     Если (AudioInsightsComponent.IsValid())
92       Вызывает AudioInsightsComponent->OnTabSpawn.AddSP(this, &FSoundPlotsWidgetView::OnAudioInsightsComponentTabSpawn)
96 Возвращает MakePlotsWidget()
```

<a id="sym-100998"></a>

## UE::Audio::Insights::FSoundPlotsWidgetView::ProcessPlotData

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundPlotsWidgetView.cpp, строка 99 · function

```
void UE::Audio::Insights::FSoundPlotsWidgetView::ProcessPlotData(const TArray<TSharedPtr<IDashboardDataTreeViewEntry>> & DataViewEntries,const TArray<TSharedPtr<IDashboardDataTreeViewEntry>> & SelectedEntries,const bool bForceUpdate)
```

AST · строки 99–159

```
101 Если (DataViewEntries.IsEmpty() || !PlotWidgetMetadataPerCurve.IsValid())
103   Завершает вызов без значения
106 Если (!bForceUpdate)
108   Если (GameState == EGameState::ControlledByTimemarker && !bTimeMarkerMoved)
110     Завершает вызов без значения
113   Если (GameState == EGameState::Paused)
115     Завершает вызов без значения
120 Объявляет — bool bHasNewMetadata = false;
121 Перебор — for (const TSharedPtr<IDashboardDataTreeViewEntry>& DataEntry : DataViewEntries)
123   Вызывает CollectDataRecursive(DataEntry, SelectedEntries, bHasNewMetadata)
127 Если (bHasNewMetadata)
129   Вызывает PlotWidget->SetCurvesMetadata(PlotWidgetMetadataPerCurve)
133 Объявляет — const double PlotDrawMinLimitTimestamp = CurrentTimestamp - BeginTimestamp - (FAudioInsightsTimingViewExtender::MaxPlottingHistorySeconds + FAudioInsightsTimingViewExtender::PlottingMarginSeconds /* extra grace time to avoid curve cuts being displayed */);
135 Объявляет — const TSharedPtr<FPointDataPerCurveMap>* const FoundPointDataPerCurveElement = PlotWidgetCurveIdToPointDataMapPerColumn.Find(SelectedPlotColumnName);
137 Если (FoundPointDataPerCurveElement && FoundPointDataPerCurveElement->IsValid())
140   Перебор — for (auto& [CurveId, CurvePoints] : **FoundPointDataPerCurveElement)
142     Объявляет — const int32 FoundMinIndex = CurvePoints.IndexOfByPredicate([&PlotDrawMinLimitTimestamp](const FDataPoint& InDataPoint) { return InDataPoint.Key >= PlotDrawMinLimitTimestamp; });
147     Если (FoundMinIndex > 0)
149       Вызывает CurvePoints.RemoveAt(0, FoundMinIndex, EAllowShrinking::No)
153   Вызывает UpdatePlot()
156 Ветка препроцессора — #if !WITH_EDITOR
157   Записывает в bTimeMarkerMoved значение false
```

<a id="sym-100999"></a>

## UE::Audio::Insights::FSoundPlotsWidgetView::ProcessPlotData::__anon34f66dfc0102

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundPlotsWidgetView.cpp, строка 143 · function

```
UE::Audio::Insights::FSoundPlotsWidgetView::ProcessPlotData::__anon34f66dfc0102(const FDataPoint& InDataPoint)
```

Лямбда AST · строки 143–145

```
142 Захват лямбды — [&PlotDrawMinLimitTimestamp]
144 Возвращает InDataPoint.Key >= PlotDrawMinLimitTimestamp
```

<a id="sym-101000"></a>

## UE::Audio::Insights::FSoundPlotsWidgetView::UpdatePlotVisibility

Plugins/AudioInsights/Source/AudioInsights/Private/Views/SoundPlotsWidgetView.cpp, строка 161 · function

```
void UE::Audio::Insights::FSoundPlotsWidgetView::UpdatePlotVisibility(const TArray<TSharedPtr<IDashboardDataTreeViewEntry>> & DataViewEntries)
```

AST · строки 161–177

```
163 Если (!PlotWidgetMetadataPerCurve.IsValid() || DataViewEntries.IsEmpty())
165   Завершает вызов без значения
168 Перебор — for (auto& [ID, PlotMetaData] : *PlotWidgetMetadataPerCurve)
170   Записывает в PlotMetaData.CurveColor.A значение 0.0f
173 Перебор — for (const TSharedPtr<IDashboardDataTreeViewEntry>& Entry : DataViewEntries)
175   Вызывает UpdatePlotVisibilityRecursive(Entry)
```

