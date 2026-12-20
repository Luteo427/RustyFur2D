# Записи 77001–78000

[По модулям](README.md) · [Предыдущий том](symbols-0077.md) · [Следующий том](symbols-0079.md)

<a id="sym-77001"></a>

## FLiveLinkHubPlaybackController::~FLiveLinkHubPlaybackController

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkHubPlaybackController.cpp, строка 106 · function

```
FLiveLinkHubPlaybackController::~FLiveLinkHubPlaybackController()
```

AST · строки 106–123

```
108 Записывает в bIsDestructing значение true
109 Записывает в bIsPlaying значение false
110 Если (!IsEngineExitRequested())
113   Вызывает Eject()
115 Записывает в Stopping значение true
116 Вызывает PlaybackEvent->Trigger()
118 Если (Thread.IsValid())
120   Вызывает Thread->WaitForCompletion()
121   Вызывает Thread.Reset()
```

<a id="sym-77002"></a>

## FLiveLinkHubPlaybackController::GetPlaybackWidget

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkHubPlaybackController.cpp, строка 125 · function

```
TSharedRef<SWidget> FLiveLinkHubPlaybackController::GetPlaybackWidget()
```

AST · строки 125–232

```
127 Если (TSharedPtr<SWidget> WidgetPtr = PlaybackWidget.Pin())
129   Возвращает WidgetPtr.ToSharedRef()
132 Возвращает SAssignNew(PlaybackWidget, SLiveLinkHubPlaybackWidget) .Visibility_Lambda([this]() { return IsInPlayback() || !bClosePlaybackTabOnEject ? EVisibility::Visible : EVisibility::Collapsed; }) .IsPlaybackEnabled_Raw(this, &FLiveLinkHubPlaybackController::IsReady) .IsUpgrading_Lambda([this]() { if (const ULiveLinkUAssetRecording* Recording = Cast<ULiveLinkUAssetRecording>(GetRecording().Get())) { return Recording->IsUpgrading() && Recording->IsLoadingEntireRecording(); } return false; }) .OnGetUpgradePercent_Lambda([this]() { if (const ULiveLinkUAssetRecording* Recording = Cast<ULiveLinkUAssetRecording>(GetRecording().Get())) { using namespace UE::LiveLinkHub::RangeHelpers::Private; const TRangeArray<int32> BufferedFrames = GetBufferedFrameRanges(); float Length = GetRangeLength(BufferedFrames); const float MaxLength = RecordingToPlay->GetMaxFrames(); // Note: The range length is just an approximation. It reports the difference between the lowest frame and highest frame, // which could be on different tracks. It may be possible to report a frame range slightly higher than the actual max frames are // in the event the frame count of the upper end goes past the total frame length. That track's total frames should still be less // than our max frames. So we clamp as a quick fix to not report over 100%. Length = FMath::Clamp(Length, 0.f, MaxLength); // Wait for initial load otherwise the value can jump since we do a partial load, then unload first. if (MaxLength > 0.f && Recording->HasPerformedInitialLoad()) { return (Length / MaxLength) * 100.f; } } return 0.f; }) .OnPlayForward_Raw(this, &FLiveLinkHubPlaybackController::BeginPlayback, false) .OnPlayReverse_Raw(this, &FLiveLinkHubPlaybackController::BeginPlayback, true) .OnFirstFrame_Lambda([this]() { GoToTime(GetSelectionStartTime()); }) .OnLastFrame_Lambda([this]() { GoToTime(GetSelectionEndTime()); }) .OnPreviousFrame_Lambda([this]() { FQualifiedFrameTime CurrentTimeCopy = GetCurrentTime(); CurrentTimeCopy.Time -= 1; // Clamp to selection start/end. if (CurrentTimeCopy.AsSeconds() < GetSelectionStartTime().AsSeconds()) { CurrentTimeCopy = IsLooping() ? GetSelectionEndTime() : GetSelectionStartTime(); } GoToTime(CurrentTimeCopy); }) .OnNextFrame_Lambda([this]() { FQualifiedFrameTime CurrentTimeCopy = GetCurrentTime(); CurrentTimeCopy.Time += 1; // Clamp to selection start/end. if (CurrentTimeCopy.AsSeconds() >= GetSelectionEndTime().AsSeconds()) { CurrentTimeCopy = IsLooping() ? GetSelectionStartTime() : GetSelectionEndTime(); } GoToTime(CurrentTimeCopy); }) .OnSetPlayRate_Lambda([this](float InPlayRate) { SetPlayRate(InPlayRate); }) .OnExitPlayback_Lambda([this]() { EjectAndUnload([]() {}, nullptr, bClosePlaybackTabOnEject); }) .OnSelectRecording_Raw(this, &FLiveLinkHubPlaybackController::OnSelectRecording) .SetCurrentTime_Raw(this, &FLiveLinkHubPlaybackController::GoToTime) .GetViewRange_Lambda([this]() { return SliderViewRange; }) .SetViewRange_Lambda([this](TRange<double> NewRange) { SliderViewRange = MoveTemp(NewRange); }) .GetBufferRanges_Raw(this, &FLiveLinkHubPlaybackController::GetBufferedFrameRanges) .GetTotalLength_Raw(this, &FLiveLinkHubPlaybackController::GetLength) .GetCurrentTime_Raw(this, &FLiveLinkHubPlaybackController::GetCurrentTime) .GetSelectionStartTime_Raw(this, &FLiveLinkHubPlaybackController::GetSelectionStartTime) .SetSelectionStartTime_Raw(this,& FLiveLinkHubPlaybackController::SetSelectionStartTime) .GetSelectionEndTime_Raw(this, &FLiveLinkHubPlaybackController::GetSelectionEndTime) .SetSelectionEndTime_Raw(this,& FLiveLinkHubPlaybackController::SetSelectionEndTime) .IsPaused_Raw(this, &FLiveLinkHubPlaybackController::IsPaused) .IsInReverse_Raw(this, &FLiveLinkHubPlaybackController::IsPlayingInReverse) .IsLooping_Raw(this, &FLiveLinkHubPlaybackController::IsLooping) .OnSetLooping_Raw(this, &FLiveLinkHubPlaybackController::SetLooping) .GetFrameRate_Raw(this, &FLiveLinkHubPlaybackController::GetFrameRate) .OnScrubbingStart_Raw(this, &FLiveLinkHubPlaybackController::OnScrubbingStart) .OnScrubbingEnd_Raw(this, &FLiveLinkHubPlaybackController::OnScrubbingEnd)
```

<a id="sym-77003"></a>

## FLiveLinkHubPlaybackController::GetPlaybackWidget::__anon90e03e2c0102

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkHubPlaybackController.cpp, строка 133 · function

```
FLiveLinkHubPlaybackController::GetPlaybackWidget::__anon90e03e2c0102()
```

Лямбда AST · строки 133–133

```
133 Захват лямбды — [this]
133 Возвращает IsInPlayback() || !bClosePlaybackTabOnEject ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-77004"></a>

## FLiveLinkHubPlaybackController::GetPlaybackWidget::__anon90e03e2c0202

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkHubPlaybackController.cpp, строка 136 · function

```
FLiveLinkHubPlaybackController::GetPlaybackWidget::__anon90e03e2c0202()
```

Лямбда AST · строки 136–142

```
135 Захват лямбды — [this]
137 Если (const ULiveLinkUAssetRecording* Recording = Cast<ULiveLinkUAssetRecording>(GetRecording().Get()))
139   Возвращает Recording->IsUpgrading() && Recording->IsLoadingEntireRecording()
141 Возвращает false
```

<a id="sym-77005"></a>

## FLiveLinkHubPlaybackController::GetPlaybackWidget::__anon90e03e2c0302

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkHubPlaybackController.cpp, строка 144 · function

```
FLiveLinkHubPlaybackController::GetPlaybackWidget::__anon90e03e2c0302()
```

Лямбда AST · строки 144–163

```
143 Захват лямбды — [this]
145 Если (const ULiveLinkUAssetRecording* Recording = Cast<ULiveLinkUAssetRecording>(GetRecording().Get()))
147   Объявляет — using namespace UE::LiveLinkHub::RangeHelpers::Private;
148   Объявляет — const TRangeArray<int32> BufferedFrames = GetBufferedFrameRanges();
149   Объявляет — float Length = GetRangeLength(BufferedFrames);
150   Объявляет — const float MaxLength = RecordingToPlay->GetMaxFrames();
155   Записывает в Length значение FMath::Clamp(Length, 0.f, MaxLength)
157   Если (MaxLength > 0.f && Recording->HasPerformedInitialLoad())
159     Возвращает (Length / MaxLength) * 100.f
162 Возвращает 0.f
```

<a id="sym-77006"></a>

## FLiveLinkHubPlaybackController::GetPlaybackWidget::__anon90e03e2c0402

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkHubPlaybackController.cpp, строка 167 · function

```
FLiveLinkHubPlaybackController::GetPlaybackWidget::__anon90e03e2c0402()
```

Лямбда AST · строки 167–169

```
166 Захват лямбды — [this]
168 Вызывает GoToTime(GetSelectionStartTime())
```

<a id="sym-77007"></a>

## FLiveLinkHubPlaybackController::GetPlaybackWidget::__anon90e03e2c0502

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkHubPlaybackController.cpp, строка 171 · function

```
FLiveLinkHubPlaybackController::GetPlaybackWidget::__anon90e03e2c0502()
```

Лямбда AST · строки 171–173

```
170 Захват лямбды — [this]
172 Вызывает GoToTime(GetSelectionEndTime())
```

<a id="sym-77008"></a>

## FLiveLinkHubPlaybackController::GetPlaybackWidget::__anon90e03e2c0602

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkHubPlaybackController.cpp, строка 175 · function

```
FLiveLinkHubPlaybackController::GetPlaybackWidget::__anon90e03e2c0602()
```

Лямбда AST · строки 175–186

```
174 Захват лямбды — [this]
176 Объявляет — FQualifiedFrameTime CurrentTimeCopy = GetCurrentTime();
177 Обновляет CurrentTimeCopy.Time операцией -= с 1
180 Если (CurrentTimeCopy.AsSeconds() < GetSelectionStartTime().AsSeconds())
182   Записывает в CurrentTimeCopy значение IsLooping() ? GetSelectionEndTime() : GetSelectionStartTime()
185 Вызывает GoToTime(CurrentTimeCopy)
```

<a id="sym-77009"></a>

## FLiveLinkHubPlaybackController::GetPlaybackWidget::__anon90e03e2c0702

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkHubPlaybackController.cpp, строка 188 · function

```
FLiveLinkHubPlaybackController::GetPlaybackWidget::__anon90e03e2c0702()
```

Лямбда AST · строки 188–199

```
187 Захват лямбды — [this]
189 Объявляет — FQualifiedFrameTime CurrentTimeCopy = GetCurrentTime();
190 Обновляет CurrentTimeCopy.Time операцией += с 1
193 Если (CurrentTimeCopy.AsSeconds() >= GetSelectionEndTime().AsSeconds())
195   Записывает в CurrentTimeCopy значение IsLooping() ? GetSelectionStartTime() : GetSelectionEndTime()
198 Вызывает GoToTime(CurrentTimeCopy)
```

<a id="sym-77010"></a>

## FLiveLinkHubPlaybackController::GetPlaybackWidget::__anon90e03e2c0802

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkHubPlaybackController.cpp, строка 201 · function

```
FLiveLinkHubPlaybackController::GetPlaybackWidget::__anon90e03e2c0802(float InPlayRate)
```

Лямбда AST · строки 201–203

```
200 Захват лямбды — [this]
202 Вызывает SetPlayRate(InPlayRate)
```

<a id="sym-77011"></a>

## FLiveLinkHubPlaybackController::GetPlaybackWidget::__anon90e03e2c0902

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkHubPlaybackController.cpp, строка 205 · function

```
FLiveLinkHubPlaybackController::GetPlaybackWidget::__anon90e03e2c0902()
```

Лямбда AST · строки 205–207

```
204 Захват лямбды — [this]
206 Вызывает EjectAndUnload([]() {}, nullptr, bClosePlaybackTabOnEject)
```

<a id="sym-77012"></a>

## FLiveLinkHubPlaybackController::GetPlaybackWidget::__anon90e03e2c0902::__anon90e03e2c0a02

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkHubPlaybackController.cpp, строка 206 · function

```
FLiveLinkHubPlaybackController::GetPlaybackWidget::__anon90e03e2c0902::__anon90e03e2c0a02()
```

Лямбда AST · строки 206–206

```
206 Захват лямбды — []
206 Пустое тело функции.
```

<a id="sym-77013"></a>

## FLiveLinkHubPlaybackController::GetPlaybackWidget::__anon90e03e2c0b02

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkHubPlaybackController.cpp, строка 211 · function

```
FLiveLinkHubPlaybackController::GetPlaybackWidget::__anon90e03e2c0b02()
```

Лямбда AST · строки 211–213

```
210 Захват лямбды — [this]
212 Возвращает SliderViewRange
```

<a id="sym-77014"></a>

## FLiveLinkHubPlaybackController::GetPlaybackWidget::__anon90e03e2c0c02

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkHubPlaybackController.cpp, строка 215 · function

```
FLiveLinkHubPlaybackController::GetPlaybackWidget::__anon90e03e2c0c02(TRange<double> NewRange)
```

Лямбда AST · строки 215–217

```
214 Захват лямбды — [this]
216 Записывает в SliderViewRange значение MoveTemp(NewRange)
```

<a id="sym-77015"></a>

## FLiveLinkHubPlaybackController::StartPlayback

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkHubPlaybackController.cpp, строка 234 · function

```
void FLiveLinkHubPlaybackController::StartPlayback()
```

AST · строки 234–241

```
236 Вызывает ResumePlayback()
237 Записывает в PlaybackStartTime значение FPlatformTime::Seconds()
239 Вызывает FPlatformMisc::MemoryBarrier()
240 Вызывает PlaybackEvent->Trigger()
```

<a id="sym-77016"></a>

## FLiveLinkHubPlaybackController::ResumePlayback

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkHubPlaybackController.cpp, строка 243 · function

```
void FLiveLinkHubPlaybackController::ResumePlayback()
```

AST · строки 243–267

```
245 Записывает в bIsPlaying значение true
246 Записывает в bIsPaused значение false
248 Вызывает UnpausePlaybackSubjects()
250 Объявляет — FQualifiedFrameTime CurrentTime = GetCurrentTime();
253 Если (CurrentTime.AsSeconds() < GetSelectionStartTime().AsSeconds() && !bIsReverse)
255   Записывает в CurrentTime значение GetSelectionStartTime()
257 Иначе
257   Если (CurrentTime.AsSeconds() > GetSelectionEndTime().AsSeconds() && bIsReverse)
259     Записывает в CurrentTime значение GetSelectionEndTime()
262 Вызывает Playhead->SetValue(CurrentTime)
264 Записывает в StartTimestamp значение CurrentTime.AsSeconds()
266 Вызывает SyncToFrame(CurrentTime)
```

<a id="sym-77017"></a>

## FLiveLinkHubPlaybackController::PreparePlayback

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkHubPlaybackController.cpp, строка 269 · function

```
void FLiveLinkHubPlaybackController::PreparePlayback(ULiveLinkRecording * InLiveLinkRecording)
```

AST · строки 269–373

```
271 Если (RecordingPickerWindow)
274   Вызывает RecordingPickerWindow->RequestDestroyWindow()
277   Если (TSharedPtr<SWidget> WidgetPtr = PlaybackWidget.Pin())
279     Вызывает FSlateApplication::Get().SetUserFocus(0, WidgetPtr)
283 Если (InLiveLinkRecording == nullptr)
285   Вызывает UE_LOGF(LogLiveLinkHub, Warning, "Started a recording playback with an invalid recording.")
287 Иначе
287   Если (InLiveLinkRecording != RecordingToPlay.Get())
289     Объявляет — TStrongObjectPtr<ULiveLinkRecording> RecordingStrongPtr(InLiveLinkRecording);
291     Объявляет — auto PreparePlaybackCallback = [this, RecordingStrongPtr]() { if (RecordingStrongPtr.IsValid()) { // Make sure PreparingPlayback is set to false when the scope exits. TGuardValue<bool> PreparingPlaybackGuard(bIsPreparingPlayback, true); FLiveLinkHub::Get()->GetTabManager()->TryInvokeTab(UE::LiveLinkHub::PlaybackTabId); RecordingToPlay.Reset(RecordingStrongPtr.Get()); if (!RecordingPlayer->PreparePlayback(RecordingToPlay.Get())) { // Something failed during playback, cancel out. UE_LOGF(LogLiveLinkHub, Error, "Playback failed for '%ls', the file may be corrupted or unsupported.", *GetRecordingName()); return; } const FQualifiedFrameTime RecordingLength = GetLength(); if (RecordingLength.AsSeconds() <= 0.0) { // No point in continuing with an empty recording. Prevent bIsReady from being set, so the playback widget can't be used.
					UE_LOGF(LogLiveLinkHub, Warning, "Recording '%ls' is empty.", *GetRecordingName());
					return;
				}
				
				// The start and end of playback.
				SetSelectionStartTime(FQualifiedFrameTime(FFrameTime::FromDecimal(0.f), GetFrameRate()));
				SetSelectionEndTime(RecordingLength);
		
				// The range the user sees.
				SliderViewRange = TRange<double>(SelectionStartTime.AsSeconds(), SelectionEndTime.AsSeconds());
		
				const FName UniqueName = MakeUniqueObjectName(GetTransientPackage(), ULiveLinkPreset::StaticClass(), TEXT("RecordingRollbackPreset"));
				RollbackPreset.Reset(NewObject<ULiveLinkPreset>(GetTransientPackage(), UniqueName));
				// Save the current state of the sources/subjects in a rollback preset.
				RollbackPreset->BuildFromClient();

				// This clears out any live streams which might be occurring. They will be restored when exiting playback later.
				{
					FLiveLinkClient& LiveLinkClient = IModularFeatures::Get().GetModularFeature<FLiveLinkClient>(ILiveLinkClient::ModularFeatureName);

					LiveLinkClient.RemoveAllSources();
					LiveLinkClient.Tick();
				}

				RecordingToPlay->RecordingPreset->ApplyToClientLatent([this](bool)
				{
					UE::LiveLinkHub::OverrideTimecodeEvaluationType();

					bIsReady = true;
					SyncToFrame(FQualifiedFrameTime()); // Needed to establish connection with client
					
					// We should already be on the game thread, but we want to execute OnPlaybackReady delegate on the next tick
					// since we're still operating within a callback of ApplyToClient. If a caller performs an action // that prompts another ApplyToClientCall while inside one, we can hit an exception. FSimpleDelegateGraphTask::CreateAndDispatchWhenReady( FSimpleDelegateGraphTask::FDelegate::CreateLambda([this]() { OnPlaybackReady().Broadcast(); }), TStatId(), nullptr, ENamedThreads::GameThread); }); } };
358     Если (RecordingToPlay.IsValid())
360       Объявляет — constexpr bool bClosePlaybackTab = false;
361       Вызывает EjectAndUnload(PreparePlaybackCallback, nullptr, bClosePlaybackTab)
363     Иначе
365       Вызывает PreparePlaybackCallback()
368   Иначе
371     Вызывает OnPlaybackReady().Broadcast()
```

<a id="sym-77018"></a>

## FLiveLinkHubPlaybackController::PreparePlayback::__anon90e03e2c0d02

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkHubPlaybackController.cpp, строка 292 · function

```
FLiveLinkHubPlaybackController::PreparePlayback::__anon90e03e2c0d02()
```

Лямбда AST · строки 292–356

```
291 Захват лямбды — [this, RecordingStrongPtr]
293 Если (RecordingStrongPtr.IsValid())
296   Объявляет — TGuardValue<bool> PreparingPlaybackGuard(bIsPreparingPlayback, true);
298   Вызывает FLiveLinkHub::Get()->GetTabManager()->TryInvokeTab(UE::LiveLinkHub::PlaybackTabId)
300   Вызывает RecordingToPlay.Reset(RecordingStrongPtr.Get())
301   Если (!RecordingPlayer->PreparePlayback(RecordingToPlay.Get()))
304     Вызывает UE_LOGF(LogLiveLinkHub, Error, "Playback failed for '%ls', the file may be corrupted or unsupported.", *GetRecordingName())
305     Завершает вызов без значения
308   Объявляет — const FQualifiedFrameTime RecordingLength = GetLength();
309   Если (RecordingLength.AsSeconds() <= 0.0)
312     Вызывает UE_LOGF(LogLiveLinkHub, Warning, "Recording '%ls' is empty.", *GetRecordingName())
313     Завершает вызов без значения
317   Вызывает SetSelectionStartTime(FQualifiedFrameTime(FFrameTime::FromDecimal(0.f), GetFrameRate()))
318   Вызывает SetSelectionEndTime(RecordingLength)
321   Записывает в SliderViewRange значение TRange<double>(SelectionStartTime.AsSeconds(), SelectionEndTime.AsSeconds())
323   Объявляет — const FName UniqueName = MakeUniqueObjectName(GetTransientPackage(), ULiveLinkPreset::StaticClass(), TEXT("RecordingRollbackPreset"));
324   Вызывает RollbackPreset.Reset(NewObject<ULiveLinkPreset>(GetTransientPackage(), UniqueName))
326   Вызывает RollbackPreset->BuildFromClient()
330   Объявляет — FLiveLinkClient& LiveLinkClient = IModularFeatures::Get().GetModularFeature<FLiveLinkClient>(ILiveLinkClient::ModularFeatureName);
332   Вызывает LiveLinkClient.RemoveAllSources()
333   Вызывает LiveLinkClient.Tick()
336   Вызывает RecordingToPlay->RecordingPreset->ApplyToClientLatent([this](bool) { UE::LiveLinkHub::OverrideTimecodeEvaluationType(); bIsReady = true; SyncToFrame(FQualifiedFrameTime()); // Needed to establish connection with client // We should already be on the game thread, but we want to execute OnPlaybackReady delegate on the next tick // since we're still operating within a callback of ApplyToClient. If a caller performs an action // that prompts another ApplyToClientCall while inside one, we can hit an exception. FSimpleDelegateGraphTask::CreateAndDispatchWhenReady( FSimpleDelegateGraphTask::FDelegate::CreateLambda([this]() { OnPlaybackReady().Broadcast(); }), TStatId(), nullptr, ENamedThreads::GameThread); })
```

<a id="sym-77019"></a>

## FLiveLinkHubPlaybackController::PreparePlayback::__anon90e03e2c0d02::__anon90e03e2c0e02

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkHubPlaybackController.cpp, строка 337 · function

```
FLiveLinkHubPlaybackController::PreparePlayback::__anon90e03e2c0d02::__anon90e03e2c0e02(bool)
```

Лямбда AST · строки 337–354

```
336 Захват лямбды — [this]
338 Вызывает UE::LiveLinkHub::OverrideTimecodeEvaluationType()
340 Записывает в bIsReady значение true
341 Вызывает SyncToFrame(FQualifiedFrameTime())
346 Вызывает FSimpleDelegateGraphTask::CreateAndDispatchWhenReady( FSimpleDelegateGraphTask::FDelegate::CreateLambda([this]() { OnPlaybackReady().Broadcast(); }), TStatId(), nullptr, ENamedThreads::GameThread)
```

<a id="sym-77020"></a>

## FLiveLinkHubPlaybackController::PreparePlayback::__anon90e03e2c0d02::__anon90e03e2c0e02::__anon90e03e2c0f02

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkHubPlaybackController.cpp, строка 348 · function

```
FLiveLinkHubPlaybackController::PreparePlayback::__anon90e03e2c0d02::__anon90e03e2c0e02::__anon90e03e2c0f02()
```

Лямбда AST · строки 348–350

```
347 Захват лямбды — [this]
349 Вызывает OnPlaybackReady().Broadcast()
```

<a id="sym-77021"></a>

## FLiveLinkHubPlaybackController::PlayRecording

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkHubPlaybackController.cpp, строка 375 · function

```
void FLiveLinkHubPlaybackController::PlayRecording(ULiveLinkRecording * InLiveLinkRecording)
```

Передаёт управление PreparePlayback с аргументами InLiveLinkRecording. Сам вызов записан как отдельная инструкция.

AST · строки 375–378

```
377 Вызывает PreparePlayback(InLiveLinkRecording)
```

<a id="sym-77022"></a>

## FLiveLinkHubPlaybackController::BeginPlayback

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkHubPlaybackController.cpp, строка 380 · function

```
void FLiveLinkHubPlaybackController::BeginPlayback(bool bInReverse)
```

AST · строки 380–416

```
382 Объявляет — const bool bReverseChange = bIsReverse != bInReverse;
383 Записывает в bIsReverse значение bInReverse
386 Если (bIsPaused || !bIsPlaying || bReverseChange)
388   Если (ShouldRestart())
391     Вызывает RestartPlayback()
393   Иначе
395     Если (bIsReverse)
397       Вызывает RecordingPlayer->RestartPlayback(GetCurrentFrame().Value)
401     Записывает в PlaybackStartTime значение FPlatformTime::Seconds()
404   Вызывает ResumePlayback()
407   Вызывает UE::LiveLinkHub::ClearTimecodeProviderFrameHistory()
409 Иначе
409   Если (bIsPlaying)
411     Вызывает PausePlayback()
414 Вызывает FPlatformMisc::MemoryBarrier()
415 Вызывает PlaybackEvent->Trigger()
```

<a id="sym-77023"></a>

## FLiveLinkHubPlaybackController::RestartPlayback

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkHubPlaybackController.cpp, строка 418 · function

```
void FLiveLinkHubPlaybackController::RestartPlayback()
```

AST · строки 418–433

```
420 Если (bIsStopping)
423   Завершает вызов без значения
425 Объявляет — const bool bOldReverse = bIsReverse;
426 Вызывает StopPlayback()
427 Записывает в StartTimestamp значение GetCurrentTime().AsSeconds()
428 Вызывает RecordingPlayer->RestartPlayback(GetCurrentFrame().Value)
429 Записывает в bIsPlaying значение true
430 Записывает в bIsReverse значение bOldReverse
432 Вызывает UE::LiveLinkHub::ClearTimecodeProviderFrameHistory()
```

<a id="sym-77024"></a>

## FLiveLinkHubPlaybackController::PausePlayback

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkHubPlaybackController.cpp, строка 435 · function

```
void FLiveLinkHubPlaybackController::PausePlayback()
```

AST · строки 435–439

```
437 Записывает в bIsPaused значение true
438 Вызывает PausePlaybackSubjects()
```

<a id="sym-77025"></a>

## FLiveLinkHubPlaybackController::StopPlayback

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkHubPlaybackController.cpp, строка 441 · function

```
void FLiveLinkHubPlaybackController::StopPlayback()
```

AST · строки 441–461

```
443 Записывает в bIsStopping значение true
444 Записывает в bIsPlaying значение false
447 Объявляет — const uint32 CurrentThreadId = FPlatformTLS::GetCurrentThreadId();
448 Если (CurrentThreadId != Thread->GetThreadID() && IsInGameThread() /* Only wait if request came from gamethread, not the playback thread */)
450   Цикл с условием — while(!bIsPlaybackWaiting)
453 Объявляет — const bool bReverse = bIsReverse.load();
454 Вызывает Playhead->SetValue(bReverse ? GetSelectionEndTime() : GetSelectionStartTime())
456 Записывает в PlaybackStartTime значение FPlatformTime::Seconds()
458 Вызывает RecordingPlayer->RestartPlayback()
459 Записывает в bIsReverse значение false
460 Записывает в bIsStopping значение false
```

<a id="sym-77026"></a>

## FLiveLinkHubPlaybackController::Eject

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkHubPlaybackController.cpp, строка 463 · function

```
void FLiveLinkHubPlaybackController::Eject(TFunction<void ()> CompletionCallback)
```

AST · строки 463–503

```
465 Записывает в bIsReady значение false
467 Вызывает StopPlayback()
469 Вызывает LastStaticFrameIndex.Empty()
471 Записывает в bIsPaused значение false
472 Вызывает RecordingPlayer->RestartPlayback(0)
474 Вызывает SetSelectionStartTime(FQualifiedFrameTime(FFrameTime::FromDecimal(0), GetFrameRate()))
475 Вызывает SetSelectionEndTime(FQualifiedFrameTime(FFrameTime::FromDecimal(0), GetFrameRate()))
476 Вызывает Playhead->SetValue(FQualifiedFrameTime(FFrameTime::FromDecimal(0), GetFrameRate()))
477 Записывает в StartTimestamp значение 0.f
480 Вызывает RecordingPlayer->ShutdownPlayback()
482 Если (RecordingToPlay.IsValid())
485   Вызывает RecordingToPlay->RecordingPreset->CancelLatentAction()
487 Вызывает RecordingToPlay.Reset()
489 Если (RollbackPreset.IsValid())
491   Вызывает RollbackPreset->ApplyToClientLatent([CompletionCallback](bool) { if (CompletionCallback) { CompletionCallback(); } })
499 Иначе
499   Если (CompletionCallback)
501     Вызывает CompletionCallback()
```

<a id="sym-77027"></a>

## FLiveLinkHubPlaybackController::Eject::__anon90e03e2c1002

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkHubPlaybackController.cpp, строка 492 · function

```
FLiveLinkHubPlaybackController::Eject::__anon90e03e2c1002(bool)
```

Лямбда AST · строки 492–497

```
491 Захват лямбды — [CompletionCallback]
493 Если (CompletionCallback)
495   Вызывает CompletionCallback()
```

<a id="sym-77028"></a>

## FLiveLinkHubPlaybackController::EjectAndUnload

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkHubPlaybackController.cpp, строка 505 · function

```
void FLiveLinkHubPlaybackController::EjectAndUnload(const TFunction<void ()> & EjectCompletionCallback,const ULiveLinkRecording * InRecording,bool bClosePlaybackTab)
```

AST · строки 505–535

```
508 Объявляет — const ULiveLinkRecording* Recording = InRecording ? InRecording : RecordingToPlay.Get();
509 Объявляет — UPackage* Package = Recording ? Recording->GetPackage() : nullptr;
510 Объявляет — const bool bIsSavingRecordingData = Recording && Recording->IsSavingRecordingData();
512 Если (bClosePlaybackTab)
514   Если (TSharedPtr<SDockTab> PlaybackTab = FLiveLinkHub::Get()->GetTabManager()->FindExistingLiveTab(UE::LiveLinkHub::PlaybackTabId))
516     Вызывает PlaybackTab->RequestCloseTab()
521 Если (InRecording == nullptr || InRecording == RecordingToPlay.Get())
523   Вызывает Eject(EjectCompletionCallback)
528 Если (Package && !bIsSavingRecordingData)
530   Объявляет — constexpr bool bUnloadNextTick = true;
531   Вызывает UnloadRecordingPackage(Package, bUnloadNextTick)
534 Вызывает UE::LiveLinkHub::ResetTimecodeEvaluationType()
```

<a id="sym-77029"></a>

## FLiveLinkHubPlaybackController::UnloadRecordingPackage

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkHubPlaybackController.cpp, строка 537 · function

```
void FLiveLinkHubPlaybackController::UnloadRecordingPackage(const TWeakObjectPtr<UPackage> & InPackage,bool bUnloadNextTick)
```

AST · строки 537–571

```
539 Если (!InPackage.IsValid() || PackagesUnloading.Contains(InPackage))
541   Завершает вызов без значения
544 Объявляет — auto UnloadPackage = [PackageToUnload = InPackage, this](double = 0.f, float = 0.f) -> EActiveTimerReturnType { ensure(PackagesUnloading.Remove(PackageToUnload) > 0); if (PackageToUnload.IsValid() && !PackageToUnload->IsDirty() && !PackageToUnload->HasAnyPackageFlags(PKG_IsSaving)) { UPackageTools::FUnloadPackageParams UnloadParams({ PackageToUnload.Get() }); const bool bUnloaded = UPackageTools::UnloadPackages(UnloadParams); ensure(bUnloaded); } return EActiveTimerReturnType::Stop; };
558 Вызывает PackagesUnloading.Add(InPackage)
560 Если (bUnloadNextTick)
562   Объявляет — const TSharedPtr<FLiveLinkHub> LiveLinkHub = FModuleManager::Get().GetModuleChecked<FLiveLinkHubModule>("LiveLinkHub").GetLiveLinkHub();
563   Вызывает LiveLinkHub->GetRootWindow()->RegisterActiveTimer( 0.f, FWidgetActiveTimerDelegate::CreateLambda(UnloadPackage))
567 Иначе
569   Вызывает UnloadPackage()
```

<a id="sym-77030"></a>

## FLiveLinkHubPlaybackController::UnloadRecordingPackage::__anon90e03e2c1102

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkHubPlaybackController.cpp, строка 545 · function

```
EActiveTimerReturnType FLiveLinkHubPlaybackController::UnloadRecordingPackage::__anon90e03e2c1102(double = 0.f, float = 0.f)
```

Лямбда AST · строки 545–556

```
544 Захват лямбды — [PackageToUnload = InPackage, this]
546 Вызывает ensure(PackagesUnloading.Remove(PackageToUnload) > 0)
548 Если (PackageToUnload.IsValid() && !PackageToUnload->IsDirty() && !PackageToUnload->HasAnyPackageFlags(PKG_IsSaving))
550   Объявляет — UPackageTools::FUnloadPackageParams UnloadParams({ PackageToUnload.Get() });
551   Объявляет — const bool bUnloaded = UPackageTools::UnloadPackages(UnloadParams);
552   Вызывает ensure(bUnloaded)
555 Возвращает EActiveTimerReturnType::Stop
```

<a id="sym-77031"></a>

## FLiveLinkHubPlaybackController::OnSelectRecording

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkHubPlaybackController.cpp, строка 573 · function

```
void FLiveLinkHubPlaybackController::OnSelectRecording()
```

AST · строки 573–587

```
575 Операция — SAssignNew(RecordingPickerWindow, SWindow) .Title(LOCTEXT("PickRecordingTitle", "Pick a recording.")) .ClientSize(FVector2D(750, 440)) .SizingRule(ESizingRule::UserSized) [ FLiveLinkHub::Get()->GetRecordingListController()->MakeRecordingList() ]
583 Если (GEditor)
585   Вызывает GEditor->EditorAddModalWindow(RecordingPickerWindow.ToSharedRef())
```

<a id="sym-77032"></a>

## FLiveLinkHubPlaybackController::GoToTime

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkHubPlaybackController.cpp, строка 589 · function

```
void FLiveLinkHubPlaybackController::GoToTime(FQualifiedFrameTime InTime)
```

AST · строки 589–607

```
591 Вызывает UE::LiveLinkHub::ClearTimecodeProviderFrameHistory()
594 Вызывает StopPlayback()
596 Перебор — for (const FLiveLinkSubjectKey& SubjectKey : GetPlaybackSubjects())
598   Вызывает Client->ClearSubjectsFrames_AnyThread(SubjectKey)
601 Объявляет — const double TimeDouble = InTime.AsSeconds();
603 Обновляет PlaybackStartTime операцией -= с TimeDouble
604 Вызывает Playhead->SetValue(InTime)
606 Вызывает SyncToFrame(InTime)
```

<a id="sym-77033"></a>

## FLiveLinkHubPlaybackController::GetSelectionStartTime

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkHubPlaybackController.cpp, строка 609 · function

```
FQualifiedFrameTime FLiveLinkHubPlaybackController::GetSelectionStartTime() const
```

AST · строки 609–612

```
611 Возвращает SelectionStartTime
```

<a id="sym-77034"></a>

## FLiveLinkHubPlaybackController::SetSelectionStartTime

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkHubPlaybackController.cpp, строка 614 · function

```
void FLiveLinkHubPlaybackController::SetSelectionStartTime(FQualifiedFrameTime InTime)
```

Выполняет присваивание SelectionStartTime из InTime. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 614–617

```
616 Записывает в SelectionStartTime значение InTime
```

<a id="sym-77035"></a>

## FLiveLinkHubPlaybackController::GetSelectionEndTime

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkHubPlaybackController.cpp, строка 619 · function

```
FQualifiedFrameTime FLiveLinkHubPlaybackController::GetSelectionEndTime() const
```

AST · строки 619–622

```
621 Возвращает SelectionEndTime
```

<a id="sym-77036"></a>

## FLiveLinkHubPlaybackController::SetSelectionEndTime

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkHubPlaybackController.cpp, строка 624 · function

```
void FLiveLinkHubPlaybackController::SetSelectionEndTime(FQualifiedFrameTime InTime)
```

Выполняет присваивание SelectionEndTime из InTime. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 624–627

```
626 Записывает в SelectionEndTime значение InTime
```

<a id="sym-77037"></a>

## FLiveLinkHubPlaybackController::GetLength

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkHubPlaybackController.cpp, строка 629 · function

```
FQualifiedFrameTime FLiveLinkHubPlaybackController::GetLength() const
```

AST · строки 629–637

```
631 Если (RecordingToPlay)
633   Возвращает RecordingToPlay->GetLastFrameTime()
636 Возвращает FQualifiedFrameTime()
```

<a id="sym-77038"></a>

## FLiveLinkHubPlaybackController::GetCurrentTime

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkHubPlaybackController.cpp, строка 639 · function

```
FQualifiedFrameTime FLiveLinkHubPlaybackController::GetCurrentTime() const
```

AST · строки 639–643

```
641 Объявляет — const FQualifiedFrameTime Time = Playhead->GetValue();
642 Возвращает Time
```

<a id="sym-77039"></a>

## FLiveLinkHubPlaybackController::GetCurrentFrame

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkHubPlaybackController.cpp, строка 645 · function

```
FFrameNumber FLiveLinkHubPlaybackController::GetCurrentFrame() const
```

AST · строки 645–648

```
647 Возвращает GetCurrentTime().Time.GetFrame()
```

<a id="sym-77040"></a>

## FLiveLinkHubPlaybackController::GetFrameRate

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkHubPlaybackController.cpp, строка 650 · function

```
FFrameRate FLiveLinkHubPlaybackController::GetFrameRate() const
```

AST · строки 650–658

```
652 Если (RecordingToPlay.IsValid())
654   Возвращает RecordingToPlay->GetGlobalFrameRate()
657 Возвращает FFrameRate(60, 1)
```

<a id="sym-77041"></a>

## FLiveLinkHubPlaybackController::GetBufferedFrameRanges

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkHubPlaybackController.cpp, строка 660 · function

```
UE::LiveLinkHub::RangeHelpers::Private::TRangeArray<int32> FLiveLinkHubPlaybackController::GetBufferedFrameRanges() const
```

Возвращает результат RecordingPlayer->GetBufferedFrameRanges без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 660–663

```
662 Возвращает RecordingPlayer->GetBufferedFrameRanges()
```

<a id="sym-77042"></a>

## FLiveLinkHubPlaybackController::GetRecordingName

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkHubPlaybackController.cpp, строка 665 · function

```
FString FLiveLinkHubPlaybackController::GetRecordingName() const
```

AST · строки 665–668

```
667 Возвращает RecordingToPlay.IsValid() ? RecordingToPlay.Get()->GetName() : "Unknown"
```

<a id="sym-77043"></a>

## FLiveLinkHubPlaybackController::Start

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkHubPlaybackController.cpp, строка 670 · function

```
void FLiveLinkHubPlaybackController::Start()
```

AST · строки 670–676

```
672 Объявляет — FString ThreadName = TEXT("LiveLinkHub Playback Controller ");
673 Вызывает ThreadName.AppendInt(FAsyncThreadIndex::GetNext())
675 Вызывает Thread.Reset(FRunnableThread::Create(this, *ThreadName, 128 * 1024, TPri_AboveNormal, FPlatformAffinity::GetPoolThreadMask()))
```

<a id="sym-77044"></a>

## FLiveLinkHubPlaybackController::Stop

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkHubPlaybackController.cpp, строка 678 · function

```
void FLiveLinkHubPlaybackController::Stop()
```

Выполняет присваивание Stopping из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 678–681

```
680 Записывает в Stopping значение true
```

<a id="sym-77045"></a>

## FLiveLinkHubPlaybackController::Run

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkHubPlaybackController.cpp, строка 683 · function

```
uint32 FLiveLinkHubPlaybackController::Run()
```

AST · строки 683–752

```
685 Цикл с условием — while (!Stopping.load())
687   Записывает в bIsPlaybackWaiting значение true
688   Вызывает PlaybackEvent->Wait()
689   Записывает в bIsPlaybackWaiting значение false
691   Цикл с условием — while (bIsPlaying)
693     Если (IsEngineExitRequested())
695       Записывает в Stopping значение true
696       Записывает в bIsDestructing значение true
697       Выходит из ближайшего цикла или switch — break;
700     Если (bIsPaused)
702       Вызывает FPlatformProcess::Sleep(0.002f)
704     Иначе
706       Объявляет — const bool bSynced = SyncToPlayhead();
708       Объявляет — auto SetPlayhead = [&]() { const double TimeDilatedDelta = (FPlatformTime::Seconds() - PlaybackStartTime) * PlayRate; double Position = bIsReverse ? StartTimestamp - TimeDilatedDelta : StartTimestamp + TimeDilatedDelta; Position = FMath::Clamp(Position, GetSelectionStartTime().AsSeconds(), GetSelectionEndTime().AsSeconds()); const FFrameRate FrameRate = GetFrameRate(); Playhead->SetValue(FQualifiedFrameTime(FrameRate.AsFrameTime(Position), FrameRate)); };
716       Вызывает SetPlayhead()
719       Если (!bSynced)
721         Вызывает FPlatformProcess::Sleep(0.002f)
722         Вызывает SetPlayhead()
726     Если (ShouldRestart())
728       Если (bLoopPlayback && RecordingToPlay->LengthInSeconds != 0 && !bIsPaused)
730         Вызывает RestartPlayback()
732       Иначе
735         Выходит из ближайшего цикла или switch — break;
742   Записывает в bIsPlaying значение false
744   Если (!bIsDestructing)
747     Вызывает FSimpleDelegateGraphTask::CreateAndDispatchWhenReady(FSimpleDelegateGraphTask::FDelegate::CreateRaw(this, &FLiveLinkHubPlaybackController::OnPlaybackFinished_Internal), TStatId(), nullptr, ENamedThreads::GameThread)
751 Возвращает 0
```

<a id="sym-77046"></a>

## FLiveLinkHubPlaybackController::Run::__anon90e03e2c1202

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkHubPlaybackController.cpp, строка 709 · function

```
FLiveLinkHubPlaybackController::Run::__anon90e03e2c1202()
```

Лямбда AST · строки 709–715

```
708 Захват лямбды — [&]
710 Объявляет — const double TimeDilatedDelta = (FPlatformTime::Seconds() - PlaybackStartTime) * PlayRate;
711 Объявляет — double Position = bIsReverse ? StartTimestamp - TimeDilatedDelta : StartTimestamp + TimeDilatedDelta;
712 Записывает в Position значение FMath::Clamp(Position, GetSelectionStartTime().AsSeconds(), GetSelectionEndTime().AsSeconds())
713 Объявляет — const FFrameRate FrameRate = GetFrameRate();
714 Вызывает Playhead->SetValue(FQualifiedFrameTime(FrameRate.AsFrameTime(Position), FrameRate))
```

<a id="sym-77047"></a>

## FLiveLinkHubPlaybackController::OnPlaybackFinished_Internal

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkHubPlaybackController.cpp, строка 754 · function

```
void FLiveLinkHubPlaybackController::OnPlaybackFinished_Internal()
```

AST · строки 754–760

```
756 Если (!bIsDestructing && GIsRunning)
758   Вызывает PlaybackFinishedDelegate.Broadcast()
```

<a id="sym-77048"></a>

## FLiveLinkHubPlaybackController::PushSubjectData

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkHubPlaybackController.cpp, строка 762 · function

```
void FLiveLinkHubPlaybackController::PushSubjectData(const FLiveLinkRecordedFrame & NextFrame,bool bForceSync)
```

AST · строки 762–793

```
765 Если (NextFrame.LiveLinkRole)
768   Если (const int32* Idx = LastStaticFrameIndex.Find(NextFrame.SubjectKey))
770     Если (*Idx == NextFrame.FrameIndex)
772       Завершает вызов без значения
776   Вызывает LastStaticFrameIndex.Add(NextFrame.SubjectKey, NextFrame.FrameIndex)
778   Объявляет — FLiveLinkStaticDataStruct StaticDataStruct;
779   Вызывает StaticDataStruct.InitializeWith(NextFrame.Data.GetScriptStruct(), (FLiveLinkBaseStaticData*)NextFrame.Data.GetMemory())
780   Вызывает Client->PushSubjectStaticData_AnyThread(NextFrame.SubjectKey, NextFrame.LiveLinkRole, MoveTemp(StaticDataStruct))
782 Иначе
784   Объявляет — FLiveLinkFrameDataStruct FrameDataStruct;
785   Вызывает FrameDataStruct.InitializeWith(NextFrame.Data.GetScriptStruct(), (FLiveLinkBaseFrameData*)NextFrame.Data.GetMemory())
787   Если (bForceSync)
789     Вызывает FrameDataStruct.GetBaseData()->MetaData.StringMetaData.Add(TEXT("ForceSync"), TEXT("true"))
791   Вызывает Client->PushSubjectFrameData_AnyThread(NextFrame.SubjectKey, MoveTemp(FrameDataStruct))
```

<a id="sym-77049"></a>

## FLiveLinkHubPlaybackController::SyncToPlayhead

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkHubPlaybackController.cpp, строка 795 · function

```
bool FLiveLinkHubPlaybackController::SyncToPlayhead()
```

AST · строки 795–809

```
797 Объявляет — const FQualifiedFrameTime FrameTime = Playhead->GetValue();
798 Объявляет — TArray<FLiveLinkRecordedFrame> NextFrames = bIsReverse ? RecordingPlayer->FetchPreviousFramesAtTimestamp(FrameTime) : RecordingPlayer->FetchNextFramesAtTimestamp(FrameTime);
801 Перебор — for (const FLiveLinkRecordedFrame& NextFrame : NextFrames)
804   Объявляет — const bool bForceSync = bIsReverse;
805   Вызывает PushSubjectData(NextFrame, bForceSync)
808 Возвращает NextFrames.Num() > 0
```

<a id="sym-77050"></a>

## FLiveLinkHubPlaybackController::SyncToFrame

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkHubPlaybackController.cpp, строка 811 · function

```
bool FLiveLinkHubPlaybackController::SyncToFrame(const FQualifiedFrameTime & InFrameTime)
```

AST · строки 811–824

```
813 Объявляет — TArray<FLiveLinkRecordedFrame> NextFrames = RecordingPlayer->FetchNextFramesAtIndex(InFrameTime);
814 Если (NextFrames.Num() == 0)
816   Вызывает UE_LOGF(LogLiveLinkHub, Warning, "No frame loaded for frame number %d", InFrameTime.Time.GetFrame().Value)
818 Перебор — for (const FLiveLinkRecordedFrame& NextFrame : NextFrames)
820   Вызывает PushSubjectData(NextFrame, true)
823 Возвращает NextFrames.Num() > 0
```

<a id="sym-77051"></a>

## FLiveLinkHubPlaybackController::ShouldRestart

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkHubPlaybackController.cpp, строка 826 · function

```
bool FLiveLinkHubPlaybackController::ShouldRestart() const
```

AST · строки 826–831

```
828 Объявляет — const FFrameNumber CurrentFrame = GetCurrentFrame();
829 Возвращает RecordingToPlay.IsValid() && ((bIsReverse && CurrentFrame <= GetSelectionStartTime().Time.GetFrame()) || (!bIsReverse && CurrentFrame >= GetSelectionEndTime().Time.GetFrame()))
```

<a id="sym-77052"></a>

## FLiveLinkHubPlaybackController::OnResumePlayback

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkHubPlaybackController.cpp, строка 833 · function

```
void FLiveLinkHubPlaybackController::OnResumePlayback()
```

AST · строки 833–840

```
835 Если (ensureAlways(IsInPlayback() && IsPaused()))
837   Объявляет — constexpr bool bInReverse = false;
838   Вызывает BeginPlayback(bInReverse)
```

<a id="sym-77053"></a>

## FLiveLinkHubPlaybackController::OnPausePlayback

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkHubPlaybackController.cpp, строка 842 · function

```
void FLiveLinkHubPlaybackController::OnPausePlayback()
```

AST · строки 842–848

```
844 Если (ensureAlways(IsInPlayback() && !IsPaused()))
846   Вызывает PausePlayback()
```

<a id="sym-77054"></a>

## FLiveLinkHubPlaybackController::OnScrubbingStart

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkHubPlaybackController.cpp, строка 850 · function

```
void FLiveLinkHubPlaybackController::OnScrubbingStart()
```

AST · строки 850–858

```
852 Записывает в bStartedScrubbingPaused значение IsPaused()
854 Если (!IsPaused())
856   Вызывает PausePlayback()
```

<a id="sym-77055"></a>

## FLiveLinkHubPlaybackController::OnScrubbingEnd

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkHubPlaybackController.cpp, строка 860 · function

```
void FLiveLinkHubPlaybackController::OnScrubbingEnd()
```

AST · строки 860–866

```
862 Если (!bStartedScrubbingPaused)
864   Вызывает BeginPlayback(false)
```

<a id="sym-77056"></a>

## FLiveLinkHubPlaybackController::GetPlaybackSubjects

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkHubPlaybackController.cpp, строка 868 · function

```
TArray<FLiveLinkSubjectKey> FLiveLinkHubPlaybackController::GetPlaybackSubjects() const
```

AST · строки 868–877

```
870 Объявляет — TArray<FLiveLinkSubjectKey> Subjects = Client->GetSubjects(false, false);
872 Возвращает Subjects.FilterByPredicate([this] (const FLiveLinkSubjectKey& SubjectKey) { const UObject* SourceSettings = Client->GetSourceSettings(SubjectKey.Source); return SourceSettings && SourceSettings->IsA<ULiveLinkHubPlaybackSourceSettings>(); })
```

<a id="sym-77057"></a>

## FLiveLinkHubPlaybackController::GetPlaybackSubjects::__anon90e03e2c1302

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkHubPlaybackController.cpp, строка 873 · function

```
FLiveLinkHubPlaybackController::GetPlaybackSubjects::__anon90e03e2c1302(const FLiveLinkSubjectKey& SubjectKey)
```

Лямбда AST · строки 873–876

```
872 Захват лямбды — [this]
874 Объявляет — const UObject* SourceSettings = Client->GetSourceSettings(SubjectKey.Source);
875 Возвращает SourceSettings && SourceSettings->IsA<ULiveLinkHubPlaybackSourceSettings>()
```

<a id="sym-77058"></a>

## FLiveLinkHubPlaybackController::PausePlaybackSubjects

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkHubPlaybackController.cpp, строка 879 · function

```
void FLiveLinkHubPlaybackController::PausePlaybackSubjects() const
```

AST · строки 879–885

```
881 Перебор — for (const FLiveLinkSubjectKey& Subject : GetPlaybackSubjects())
883   Вызывает Client->PauseSubject_AnyThread(Subject.SubjectName)
```

<a id="sym-77059"></a>

## FLiveLinkHubPlaybackController::UnpausePlaybackSubjects

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkHubPlaybackController.cpp, строка 887 · function

```
void FLiveLinkHubPlaybackController::UnpausePlaybackSubjects() const
```

AST · строки 887–893

```
889 Перебор — for (const FLiveLinkSubjectKey& Subject : GetPlaybackSubjects())
891   Вызывает Client->UnpauseSubject_AnyThread(Subject.SubjectName)
```

<a id="sym-77060"></a>

## FLiveLinkHubPlaybackController::FLiveLinkHubPlaybackController

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkHubPlaybackController.h, строка 31 · prototype

```
FLiveLinkHubPlaybackController::FLiveLinkHubPlaybackController()
```

[Разбор связанной реализации](symbols-0077.md#sym-77000)

<a id="sym-77061"></a>

## FLiveLinkHubPlaybackController::GetPlaybackWidget

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkHubPlaybackController.h, строка 35 · prototype

```
TSharedRef<SWidget> FLiveLinkHubPlaybackController::GetPlaybackWidget()
```

[Разбор связанной реализации](symbols-0078.md#sym-77002)

Комментарий исходника

```
Get the playback widget and create it if it doesn't exists.
```

<a id="sym-77062"></a>

## FLiveLinkHubPlaybackController::PreparePlayback

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkHubPlaybackController.h, строка 38 · prototype

```
void FLiveLinkHubPlaybackController::PreparePlayback(ULiveLinkRecording * InLiveLinkRecording)
```

[Разбор связанной реализации](symbols-0078.md#sym-77017)

Комментарий исходника

```
Apply the recording's preset then prepare the data needed to playback.
```

<a id="sym-77063"></a>

## FLiveLinkHubPlaybackController::PlayRecording

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkHubPlaybackController.h, строка 41 · prototype

```
void FLiveLinkHubPlaybackController::PlayRecording(ULiveLinkRecording * InLiveLinkRecording)
```

[Разбор связанной реализации](symbols-0078.md#sym-77021)

Комментарий исходника

```
Start playing a livelink recording.
```

<a id="sym-77064"></a>

## FLiveLinkHubPlaybackController::GetRecording

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkHubPlaybackController.h, строка 44 · function

```
const TStrongObjectPtr<ULiveLinkRecording> & FLiveLinkHubPlaybackController::GetRecording() const
```

Границы Ctags · строки 44–44

```
44 Возвращает RecordingToPlay
```

<a id="sym-77065"></a>

## FLiveLinkHubPlaybackController::BeginPlayback

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkHubPlaybackController.h, строка 47 · prototype

```
void FLiveLinkHubPlaybackController::BeginPlayback(bool bInReverse)
```

[Разбор связанной реализации](symbols-0078.md#sym-77022)

Комментарий исходника

```
Start playing the currently prepared recording.
```

<a id="sym-77066"></a>

## FLiveLinkHubPlaybackController::RestartPlayback

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkHubPlaybackController.h, строка 50 · prototype

```
void FLiveLinkHubPlaybackController::RestartPlayback()
```

[Разбор связанной реализации](symbols-0078.md#sym-77023)

Комментарий исходника

```
Prepare to restart the playback.
```

<a id="sym-77067"></a>

## FLiveLinkHubPlaybackController::PausePlayback

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkHubPlaybackController.h, строка 53 · prototype

```
void FLiveLinkHubPlaybackController::PausePlayback()
```

[Разбор связанной реализации](symbols-0078.md#sym-77024)

Комментарий исходника

```
Pause playback.
```

<a id="sym-77068"></a>

## FLiveLinkHubPlaybackController::StopPlayback

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkHubPlaybackController.h, строка 56 · prototype

```
void FLiveLinkHubPlaybackController::StopPlayback()
```

[Разбор связанной реализации](symbols-0078.md#sym-77025)

Комментарий исходника

```
Stop playing a livelink recording.
```

<a id="sym-77069"></a>

## FLiveLinkHubPlaybackController::Eject

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkHubPlaybackController.h, строка 59 · prototype

```
void FLiveLinkHubPlaybackController::Eject(TFunction<void ()> CompletionCallback=nullptr)
```

[Разбор связанной реализации](symbols-0078.md#sym-77026)

Комментарий исходника

```
Stop playback and restore the previous settings.
```

<a id="sym-77070"></a>

## FLiveLinkHubPlaybackController::EjectAndUnload

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkHubPlaybackController.h, строка 66 · prototype

```
void FLiveLinkHubPlaybackController::EjectAndUnload(const TFunction<void ()> & EjectCompletionCallback=nullptr,const ULiveLinkRecording * InRecording=nullptr,bool bClosePlaybackTab=true)
```

[Разбор связанной реализации](symbols-0078.md#sym-77028)

Комментарий исходника

```
Eject this recording and make sure it is unloaded.
@param EjectCompletionCallback Callback after ejection occurs.
@param InRecording The specific recording to eject and unload. If null, the RecordingToPlay is used.
```

<a id="sym-77071"></a>

## FLiveLinkHubPlaybackController::UnloadRecordingPackage

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkHubPlaybackController.h, строка 79 · prototype

```
void FLiveLinkHubPlaybackController::UnloadRecordingPackage(const TWeakObjectPtr<UPackage> & InPackage,bool bUnloadNextTick=false)
```

[Разбор связанной реализации](symbols-0078.md#sym-77029)

Комментарий исходника

```
Completely unload a recording package.

Optionally allow the package to be unloaded on the next tick. This is to help with ensuring the package is fully unloaded, such as if
the unload was requested during a multistep operation, like renaming the asset. When the asset is saved, the bulk data file archive is
lost, and a reload is needed to reattach it.

@param InPackage The package of the recording.
@param bUnloadNextTick Whether the package should unload on the next tick or now.
```

<a id="sym-77072"></a>

## FLiveLinkHubPlaybackController::OnSelectRecording

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkHubPlaybackController.h, строка 82 · prototype

```
void FLiveLinkHubPlaybackController::OnSelectRecording()
```

[Разбор связанной реализации](symbols-0078.md#sym-77031)

Комментарий исходника

```
Create a pop up window that shows available recordings to play.
```

<a id="sym-77073"></a>

## FLiveLinkHubPlaybackController::GoToTime

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkHubPlaybackController.h, строка 85 · prototype

```
void FLiveLinkHubPlaybackController::GoToTime(FQualifiedFrameTime InTime)
```

[Разбор связанной реализации](symbols-0078.md#sym-77032)

Комментарий исходника

```
Go to a specific time.
```

<a id="sym-77074"></a>

## FLiveLinkHubPlaybackController::GetSelectionStartTime

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkHubPlaybackController.h, строка 88 · prototype

```
FQualifiedFrameTime FLiveLinkHubPlaybackController::GetSelectionStartTime() const
```

[Разбор связанной реализации](symbols-0078.md#sym-77033)

Комментарий исходника

```
Retrieve the selection start time.
```

<a id="sym-77075"></a>

## FLiveLinkHubPlaybackController::SetSelectionStartTime

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkHubPlaybackController.h, строка 91 · prototype

```
void FLiveLinkHubPlaybackController::SetSelectionStartTime(FQualifiedFrameTime InTime)
```

[Разбор связанной реализации](symbols-0078.md#sym-77034)

Комментарий исходника

```
Set the selection start time.
```

<a id="sym-77076"></a>

## FLiveLinkHubPlaybackController::GetSelectionEndTime

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkHubPlaybackController.h, строка 94 · prototype

```
FQualifiedFrameTime FLiveLinkHubPlaybackController::GetSelectionEndTime() const
```

[Разбор связанной реализации](symbols-0078.md#sym-77035)

Комментарий исходника

```
Retrieve the selection end time.
```

<a id="sym-77077"></a>

## FLiveLinkHubPlaybackController::SetSelectionEndTime

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkHubPlaybackController.h, строка 97 · prototype

```
void FLiveLinkHubPlaybackController::SetSelectionEndTime(FQualifiedFrameTime InTime)
```

[Разбор связанной реализации](symbols-0078.md#sym-77036)

Комментарий исходника

```
Set the selection end time.
```

<a id="sym-77078"></a>

## FLiveLinkHubPlaybackController::GetLength

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkHubPlaybackController.h, строка 100 · prototype

```
FQualifiedFrameTime FLiveLinkHubPlaybackController::GetLength() const
```

[Разбор связанной реализации](symbols-0078.md#sym-77037)

Комментарий исходника

```
Retrieve the length of the recording.
```

<a id="sym-77079"></a>

## FLiveLinkHubPlaybackController::GetCurrentTime

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkHubPlaybackController.h, строка 103 · prototype

```
FQualifiedFrameTime FLiveLinkHubPlaybackController::GetCurrentTime() const
```

[Разбор связанной реализации](symbols-0078.md#sym-77038)

Комментарий исходника

```
Retrieve the playhead.
```

<a id="sym-77080"></a>

## FLiveLinkHubPlaybackController::GetCurrentFrame

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkHubPlaybackController.h, строка 106 · prototype

```
FFrameNumber FLiveLinkHubPlaybackController::GetCurrentFrame() const
```

[Разбор связанной реализации](symbols-0078.md#sym-77039)

Комментарий исходника

```
Retrieve the current frame of the animation.
```

<a id="sym-77081"></a>

## FLiveLinkHubPlaybackController::GetFrameRate

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkHubPlaybackController.h, строка 109 · prototype

```
FFrameRate FLiveLinkHubPlaybackController::GetFrameRate() const
```

[Разбор связанной реализации](symbols-0078.md#sym-77040)

Комментарий исходника

```
Retrieve the current framerate.
```

<a id="sym-77082"></a>

## FLiveLinkHubPlaybackController::GetBufferedFrameRanges

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkHubPlaybackController.h, строка 112 · prototype

```
UE::LiveLinkHub::RangeHelpers::Private::TRangeArray<int32> FLiveLinkHubPlaybackController::GetBufferedFrameRanges() const
```

[Разбор связанной реализации](symbols-0078.md#sym-77041)

Комментарий исходника

```
Retrieve buffered frame range.
```

<a id="sym-77083"></a>

## FLiveLinkHubPlaybackController::IsReady

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkHubPlaybackController.h, строка 115 · function

```
bool FLiveLinkHubPlaybackController::IsReady() const
```

AST · строки 115–118

```
117 Возвращает bIsReady && GetRecording() && !GetRecording()->IsLoadingEntireRecording()
```

<a id="sym-77084"></a>

## FLiveLinkHubPlaybackController::IsInPlayback

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkHubPlaybackController.h, строка 121 · function

```
bool FLiveLinkHubPlaybackController::IsInPlayback() const
```

AST · строки 121–124

```
123 Возвращает GetRecording().IsValid()
```

<a id="sym-77085"></a>

## FLiveLinkHubPlaybackController::IsPlaying

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkHubPlaybackController.h, строка 127 · function

```
bool FLiveLinkHubPlaybackController::IsPlaying() const
```

Возвращает результат bIsPlaying.load без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 127–130

```
129 Возвращает bIsPlaying.load()
```

<a id="sym-77086"></a>

## FLiveLinkHubPlaybackController::IsPaused

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkHubPlaybackController.h, строка 133 · function

```
bool FLiveLinkHubPlaybackController::IsPaused() const
```

AST · строки 133–136

```
135 Возвращает bIsPaused.load() || !IsPlaying()
```

<a id="sym-77087"></a>

## FLiveLinkHubPlaybackController::IsPlayingInReverse

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkHubPlaybackController.h, строка 139 · function

```
bool FLiveLinkHubPlaybackController::IsPlayingInReverse() const
```

Возвращает результат bIsReverse.load без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 139–142

```
141 Возвращает bIsReverse.load()
```

<a id="sym-77088"></a>

## FLiveLinkHubPlaybackController::IsLooping

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkHubPlaybackController.h, строка 145 · function

```
bool FLiveLinkHubPlaybackController::IsLooping() const
```

Возвращает результат bLoopPlayback.load без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 145–148

```
147 Возвращает bLoopPlayback.load()
```

<a id="sym-77089"></a>

## FLiveLinkHubPlaybackController::SetLooping

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkHubPlaybackController.h, строка 151 · function

```
void FLiveLinkHubPlaybackController::SetLooping(bool bInLoop)
```

Передаёт управление bLoopPlayback.store с аргументами bInLoop. Сам вызов записан как отдельная инструкция.

AST · строки 151–154

```
153 Вызывает bLoopPlayback.store(bInLoop)
```

<a id="sym-77090"></a>

## FLiveLinkHubPlaybackController::SetPlayRate

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkHubPlaybackController.h, строка 157 · function

```
void FLiveLinkHubPlaybackController::SetPlayRate(float InPlayRate)
```

AST · строки 157–166

```
159 Записывает в PlayRate значение InPlayRate
161 Вызывает GoToTime(GetCurrentTime())
162 Если (!bIsPaused)
164   Вызывает BeginPlayback(bIsReverse)
```

<a id="sym-77091"></a>

## FLiveLinkHubPlaybackController::GetRecordingName

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkHubPlaybackController.h, строка 169 · prototype

```
FString FLiveLinkHubPlaybackController::GetRecordingName() const
```

[Разбор связанной реализации](symbols-0078.md#sym-77042)

Комментарий исходника

```
Retrieve the current recording's name.
```

<a id="sym-77092"></a>

## FLiveLinkHubPlaybackController::OnPlaybackFinished

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkHubPlaybackController.h, строка 172 · function

```
FTSSimpleMulticastDelegate & FLiveLinkHubPlaybackController::OnPlaybackFinished()
```

Границы Ctags · строки 172–175

```
174 Возвращает PlaybackFinishedDelegate
```

<a id="sym-77093"></a>

## FLiveLinkHubPlaybackController::OnPlaybackReady

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkHubPlaybackController.h, строка 178 · function

```
FTSSimpleMulticastDelegate & FLiveLinkHubPlaybackController::OnPlaybackReady()
```

Границы Ctags · строки 178–181

```
180 Возвращает PlaybackReadyDelegate
```

<a id="sym-77094"></a>

## FLiveLinkHubPlaybackController::SetClosePlaybackTabOnEject

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkHubPlaybackController.h, строка 184 · function

```
void FLiveLinkHubPlaybackController::SetClosePlaybackTabOnEject(bool bCloseOnEject)
```

Выполняет присваивание bClosePlaybackTabOnEject из bCloseOnEject. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 184–187

```
186 Записывает в bClosePlaybackTabOnEject значение bCloseOnEject
```

<a id="sym-77095"></a>

## FLiveLinkHubPlaybackController::Start

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkHubPlaybackController.h, строка 190 · prototype

```
void FLiveLinkHubPlaybackController::Start()
```

[Разбор связанной реализации](symbols-0078.md#sym-77043)

Комментарий исходника

```
Create the playback thread.
```

<a id="sym-77096"></a>

## FLiveLinkHubPlaybackController::Init

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkHubPlaybackController.h, строка 193 · function

```
bool FLiveLinkHubPlaybackController::Init()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 193–193

```
193 Возвращает true
```

<a id="sym-77097"></a>

## FLiveLinkHubPlaybackController::Run

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkHubPlaybackController.h, строка 194 · prototype

```
uint32 FLiveLinkHubPlaybackController::Run()
```

[Разбор связанной реализации](symbols-0078.md#sym-77045)

<a id="sym-77098"></a>

## FLiveLinkHubPlaybackController::Stop

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkHubPlaybackController.h, строка 195 · prototype

```
void FLiveLinkHubPlaybackController::Stop()
```

[Разбор связанной реализации](symbols-0078.md#sym-77044)

<a id="sym-77099"></a>

## FLiveLinkHubPlaybackController::Exit

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkHubPlaybackController.h, строка 196 · function

```
void FLiveLinkHubPlaybackController::Exit()
```

AST · строки 196–196

```
196 Пустое тело функции.
```

<a id="sym-77100"></a>

## FLiveLinkHubPlaybackController::StartPlayback

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkHubPlaybackController.h, строка 201 · prototype

```
void FLiveLinkHubPlaybackController::StartPlayback()
```

[Разбор связанной реализации](symbols-0078.md#sym-77015)

Комментарий исходника

```
Trigger the playback thread to start reading data.
```

<a id="sym-77101"></a>

## FLiveLinkHubPlaybackController::ResumePlayback

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkHubPlaybackController.h, строка 203 · prototype

```
void FLiveLinkHubPlaybackController::ResumePlayback()
```

[Разбор связанной реализации](symbols-0078.md#sym-77016)

Комментарий исходника

```
Resume on the playback thread.
```

<a id="sym-77102"></a>

## FLiveLinkHubPlaybackController::OnPlaybackFinished_Internal

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkHubPlaybackController.h, строка 206 · prototype

```
void FLiveLinkHubPlaybackController::OnPlaybackFinished_Internal()
```

[Разбор связанной реализации](symbols-0078.md#sym-77047)

Комментарий исходника

```
Handler called when playback is finished on the playback thread. Is responsible for resetting the livelink state to what it was before we started playback.
```

<a id="sym-77103"></a>

## FLiveLinkHubPlaybackController::PushSubjectData

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkHubPlaybackController.h, строка 213 · prototype

```
void FLiveLinkHubPlaybackController::PushSubjectData(const FLiveLinkRecordedFrame & NextFrame,bool bForceSync=false)
```

[Разбор связанной реализации](symbols-0078.md#sym-77048)

Комментарий исходника

```
Send data to the client.
@param NextFrame The frame to push.
@param bForceSync Force the client to sync directly to this frame, discarding all other frames.
```

<a id="sym-77104"></a>

## FLiveLinkHubPlaybackController::SyncToPlayhead

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkHubPlaybackController.h, строка 220 · prototype

```
bool FLiveLinkHubPlaybackController::SyncToPlayhead()
```

[Разбор связанной реализации](symbols-0078.md#sym-77049)

Комментарий исходника

```
Sync the animation to the current playhead value.

@return true if any frames were pushed.
```

<a id="sym-77105"></a>

## FLiveLinkHubPlaybackController::SyncToFrame

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkHubPlaybackController.h, строка 223 · prototype

```
bool FLiveLinkHubPlaybackController::SyncToFrame(const FQualifiedFrameTime & InFrameTime)
```

[Разбор связанной реализации](symbols-0078.md#sym-77050)

Комментарий исходника

```
Force sync to a specific frame.
```

<a id="sym-77106"></a>

## FLiveLinkHubPlaybackController::ShouldRestart

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkHubPlaybackController.h, строка 226 · prototype

```
bool FLiveLinkHubPlaybackController::ShouldRestart() const
```

[Разбор связанной реализации](symbols-0078.md#sym-77051)

Комментарий исходника

```
Checks if the current playback settings indicates the recording should restart.
```

<a id="sym-77107"></a>

## FLiveLinkHubPlaybackController::OnResumePlayback

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkHubPlaybackController.h, строка 229 · prototype

```
void FLiveLinkHubPlaybackController::OnResumePlayback()
```

[Разбор связанной реализации](symbols-0078.md#sym-77052)

Комментарий исходника

```
Handles the user clicking the play button to resume playback.
```

<a id="sym-77108"></a>

## FLiveLinkHubPlaybackController::OnPausePlayback

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkHubPlaybackController.h, строка 232 · prototype

```
void FLiveLinkHubPlaybackController::OnPausePlayback()
```

[Разбор связанной реализации](symbols-0078.md#sym-77053)

Комментарий исходника

```
Handles the user clicking the pause button to resume playback.
```

<a id="sym-77109"></a>

## FLiveLinkHubPlaybackController::OnScrubbingStart

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkHubPlaybackController.h, строка 235 · prototype

```
void FLiveLinkHubPlaybackController::OnScrubbingStart()
```

[Разбор связанной реализации](symbols-0078.md#sym-77054)

Комментарий исходника

```
Handles pausing the recording while we're scrubbing.
```

<a id="sym-77110"></a>

## FLiveLinkHubPlaybackController::OnScrubbingEnd

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkHubPlaybackController.h, строка 238 · prototype

```
void FLiveLinkHubPlaybackController::OnScrubbingEnd()
```

[Разбор связанной реализации](symbols-0078.md#sym-77055)

Комментарий исходника

```
Handles resuming the recording when we end scrubbing.
```

<a id="sym-77111"></a>

## FLiveLinkHubPlaybackController::GetPlaybackSubjects

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkHubPlaybackController.h, строка 241 · prototype

```
TArray<FLiveLinkSubjectKey> FLiveLinkHubPlaybackController::GetPlaybackSubjects() const
```

[Разбор связанной реализации](symbols-0078.md#sym-77056)

Комментарий исходника

```
Get all playback subjects.
```

<a id="sym-77112"></a>

## FLiveLinkHubPlaybackController::PausePlaybackSubjects

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkHubPlaybackController.h, строка 244 · prototype

```
void FLiveLinkHubPlaybackController::PausePlaybackSubjects() const
```

[Разбор связанной реализации](symbols-0078.md#sym-77058)

Комментарий исходника

```
Pauses all playback subjects.
```

<a id="sym-77113"></a>

## FLiveLinkHubPlaybackController::UnpausePlaybackSubjects

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkHubPlaybackController.h, строка 247 · prototype

```
void FLiveLinkHubPlaybackController::UnpausePlaybackSubjects() const
```

[Разбор связанной реализации](symbols-0078.md#sym-77059)

Комментарий исходника

```
Unpauses all playback subjects.
```

<a id="sym-77114"></a>

## ULiveLinkHubPlaybackSourceFactory::GetSourceDisplayName

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkHubPlaybackSourceFactory.h, строка 22 · function

```
FText ULiveLinkHubPlaybackSourceFactory::GetSourceDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "PlaybackSourceDisplayName", "Playback Source". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–25

```
24 Возвращает LOCTEXT("PlaybackSourceDisplayName", "Playback Source")
```

<a id="sym-77115"></a>

## ULiveLinkHubPlaybackSourceFactory::GetSourceTooltip

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkHubPlaybackSourceFactory.h, строка 27 · function

```
FText ULiveLinkHubPlaybackSourceFactory::GetSourceTooltip() const
```

Возвращает результат LOCTEXT с аргументами "PlaybackSourceTooltip", "Mock Live Link source used to playback Live Link data that was recorded.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–30

```
29 Возвращает LOCTEXT("PlaybackSourceTooltip", "Mock Live Link source used to playback Live Link data that was recorded.")
```

<a id="sym-77116"></a>

## ULiveLinkHubPlaybackSourceFactory::CreateSource

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkHubPlaybackSourceFactory.h, строка 32 · function

```
TSharedPtr<ILiveLinkSource> ULiveLinkHubPlaybackSourceFactory::CreateSource(const FString & ConnectionString) const
```

AST · строки 32–35

```
34 Возвращает MakeShared<FLiveLinkPlaybackSource>(ConnectionString)
```

<a id="sym-77117"></a>

## ULiveLinkHubPlaybackSourceFactory::CreateSource

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkHubPlaybackSourceFactory.h, строка 37 · function

```
TSharedPtr<ILiveLinkSource> ULiveLinkHubPlaybackSourceFactory::CreateSource(const FLiveLinkSourcePreset & SourcePreset)
```

AST · строки 37–40

```
39 Возвращает MakeShared<FLiveLinkPlaybackSource>(*SourcePreset.SourceType.ToString())
```

<a id="sym-77118"></a>

## ULiveLinkHubPlaybackSourceSettings::ULiveLinkHubPlaybackSourceSettings

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkHubPlaybackSourceSettings.cpp, строка 10 · function

```
ULiveLinkHubPlaybackSourceSettings::ULiveLinkHubPlaybackSourceSettings()
```

AST · строки 10–13

```
12 Записывает в Factory значение ULiveLinkHubPlaybackSourceFactory::StaticClass()
```

<a id="sym-77119"></a>

## ULiveLinkHubPlaybackSourceSettings::GetSourceNameOverride

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkHubPlaybackSourceSettings.cpp, строка 15 · function

```
FText ULiveLinkHubPlaybackSourceSettings::GetSourceNameOverride(ULiveLinkSubjectSettings * SubjectSettings,FText SourceType)
```

AST · строки 15–25

```
17 Вызывает check(SubjectSettings)
19 Если (!SubjectSettings->OriginalSourceName.IsNone())
21   Возвращает FText::FromName(SubjectSettings->OriginalSourceName)
24 Возвращает SourceType
```

<a id="sym-77120"></a>

## ULiveLinkHubPlaybackSourceSettings::ULiveLinkHubPlaybackSourceSettings

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkHubPlaybackSourceSettings.h, строка 16 · prototype

```
ULiveLinkHubPlaybackSourceSettings::ULiveLinkHubPlaybackSourceSettings()
```

[Разбор связанной реализации](symbols-0078.md#sym-77118)

<a id="sym-77121"></a>

## ULiveLinkHubPlaybackSourceSettings::GetSourceNameOverride

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkHubPlaybackSourceSettings.h, строка 18 · prototype

```
FText ULiveLinkHubPlaybackSourceSettings::GetSourceNameOverride(class ULiveLinkSubjectSettings * SubjectSettings,FText SourceType)
```

[Разбор связанной реализации](symbols-0078.md#sym-77119)

<a id="sym-77122"></a>

## FLiveLinkHubRecordingController::FLiveLinkHubRecordingController

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkHubRecordingController.cpp, строка 15 · function

```
FLiveLinkHubRecordingController::FLiveLinkHubRecordingController()
```

AST · строки 15–18

```
17 Записывает в RecorderImplementation значение MakeShared<FLiveLinkUAssetRecorder>()
```

<a id="sym-77123"></a>

## FLiveLinkHubRecordingController::MakeRecordToolbarEntry

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkHubRecordingController.cpp, строка 20 · function

```
TSharedRef<SWidget> FLiveLinkHubRecordingController::MakeRecordToolbarEntry()
```

AST · строки 20–28

```
22 Возвращает SNew(SLiveLinkHubRecordingView) .CanRecord_Raw(this, &FLiveLinkHubRecordingController::CanRecord) .IsRecording_Raw(this, &FLiveLinkHubRecordingController::IsRecording) .OnStartRecording_Raw(this, &FLiveLinkHubRecordingController::StartRecording) .OnStopRecording_Raw(this, &FLiveLinkHubRecordingController::StopRecording) .ToolTipText_Raw(this, &FLiveLinkHubRecordingController::GetRecordingButtonTooltip)
```

<a id="sym-77124"></a>

## FLiveLinkHubRecordingController::StartRecording

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkHubRecordingController.cpp, строка 30 · function

```
void FLiveLinkHubRecordingController::StartRecording()
```

AST · строки 30–35

```
32 Вызывает ILiveLinkRecordingSession::Get().OnRecordingStarted().Broadcast()
34 Вызывает RecorderImplementation->StartRecording()
```

<a id="sym-77125"></a>

## FLiveLinkHubRecordingController::StopRecording

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkHubRecordingController.cpp, строка 37 · function

```
void FLiveLinkHubRecordingController::StopRecording()
```

AST · строки 37–48

```
39 Вызывает ILiveLinkRecordingSession::Get().OnRecordingStopped().Broadcast()
41 Вызывает RecorderImplementation->StopRecording()
43 Если (GetDefault<ULiveLinkHubSettings>()->bIncrementTakeOnRecordingEnd)
45   Объявляет — ILiveLinkRecordingSession& SessionInfo = ILiveLinkRecordingSession::Get();
46   Вызывает SessionInfo.SetTakeNumber(SessionInfo.GetTakeNumber() + 1)
```

<a id="sym-77126"></a>

## FLiveLinkHubRecordingController::IsRecording

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkHubRecordingController.cpp, строка 50 · function

```
bool FLiveLinkHubRecordingController::IsRecording() const
```

Возвращает результат RecorderImplementation->IsRecording без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 50–53

```
52 Возвращает RecorderImplementation->IsRecording()
```

<a id="sym-77127"></a>

## FLiveLinkHubRecordingController::CanRecord

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkHubRecordingController.cpp, строка 55 · function

```
bool FLiveLinkHubRecordingController::CanRecord() const
```

Возвращает результат RecorderImplementation->CanRecord с аргументами &ErrorMessage. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–58

```
57 Возвращает RecorderImplementation->CanRecord(&ErrorMessage)
```

<a id="sym-77128"></a>

## FLiveLinkHubRecordingController::GetRecordingButtonTooltip

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkHubRecordingController.cpp, строка 60 · function

```
FText FLiveLinkHubRecordingController::GetRecordingButtonTooltip() const
```

AST · строки 60–70

```
62 Если (ErrorMessage.IsEmpty())
64   Возвращает IsRecording() ? LOCTEXT("RecordingStopTooltip", "Stop a recording") : LOCTEXT("RecordingStartTooltip", "Start a recording")
69 Возвращает ErrorMessage
```

<a id="sym-77129"></a>

## FLiveLinkHubRecordingController::RecordStaticData

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkHubRecordingController.cpp, строка 72 · function

```
void FLiveLinkHubRecordingController::RecordStaticData(const FLiveLinkSubjectKey & SubjectKey,TSubclassOf<ULiveLinkRole> Role,const FLiveLinkStaticDataStruct & StaticData)
```

Передаёт управление RecorderImplementation->RecordStaticData с аргументами SubjectKey, Role, StaticData. Сам вызов записан как отдельная инструкция.

AST · строки 72–75

```
74 Вызывает RecorderImplementation->RecordStaticData(SubjectKey, Role, StaticData)
```

<a id="sym-77130"></a>

## FLiveLinkHubRecordingController::RecordFrameData

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkHubRecordingController.cpp, строка 77 · function

```
void FLiveLinkHubRecordingController::RecordFrameData(const FLiveLinkSubjectKey & SubjectKey,const FLiveLinkFrameDataStruct & FrameData)
```

Передаёт управление RecorderImplementation->RecordFrameData с аргументами SubjectKey, FrameData. Сам вызов записан как отдельная инструкция.

AST · строки 77–80

```
79 Вызывает RecorderImplementation->RecordFrameData(SubjectKey, FrameData)
```

<a id="sym-77131"></a>

## FLiveLinkHubRecordingController::RecordFromExistingAndSave

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkHubRecordingController.cpp, строка 82 · function

```
void FLiveLinkHubRecordingController::RecordFromExistingAndSave(ULiveLinkRecording * InRecording,const FString & InFilePath,bool bUpgradeInPlace)
```

Передаёт управление RecorderImplementation->SaveFromExistingRecording с аргументами InRecording, InFilePath, bUpgradeInPlace. Сам вызов записан как отдельная инструкция.

AST · строки 82–85

```
84 Вызывает RecorderImplementation->SaveFromExistingRecording(InRecording, InFilePath, bUpgradeInPlace)
```

<a id="sym-77132"></a>

## FLiveLinkHubRecordingController::OpenSaveAsPrompt

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkHubRecordingController.cpp, строка 87 · function

```
bool FLiveLinkHubRecordingController::OpenSaveAsPrompt(FString & OutName,const FString & InInitialName) const
```

AST · строки 87–91

```
89 Объявляет — constexpr bool bOpenSaveAs = true;
90 Возвращает RecorderImplementation->GetSavePresetPackageName(OutName, InInitialName, bOpenSaveAs)
```

<a id="sym-77133"></a>

## FLiveLinkHubRecordingController::FLiveLinkHubRecordingController

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkHubRecordingController.h, строка 17 · prototype

```
FLiveLinkHubRecordingController::FLiveLinkHubRecordingController()
```

[Разбор связанной реализации](symbols-0078.md#sym-77122)

<a id="sym-77134"></a>

## FLiveLinkHubRecordingController::MakeRecordToolbarEntry

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkHubRecordingController.h, строка 20 · prototype

```
TSharedRef<SWidget> FLiveLinkHubRecordingController::MakeRecordToolbarEntry()
```

[Разбор связанной реализации](symbols-0078.md#sym-77123)

Комментарий исходника

```
Create the toolbar entry for starting/stopping recordings.
```

<a id="sym-77135"></a>

## FLiveLinkHubRecordingController::StartRecording

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkHubRecordingController.h, строка 23 · prototype

```
void FLiveLinkHubRecordingController::StartRecording()
```

[Разбор связанной реализации](symbols-0078.md#sym-77124)

Комментарий исходника

```
Start recording livelink data.
```

<a id="sym-77136"></a>

## FLiveLinkHubRecordingController::StopRecording

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkHubRecordingController.h, строка 26 · prototype

```
void FLiveLinkHubRecordingController::StopRecording()
```

[Разбор связанной реализации](symbols-0078.md#sym-77125)

Комментарий исходника

```
Stop recording livelink data and prompt the user for a save location.
```

<a id="sym-77137"></a>

## FLiveLinkHubRecordingController::IsRecording

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkHubRecordingController.h, строка 29 · prototype

```
bool FLiveLinkHubRecordingController::IsRecording() const
```

[Разбор связанной реализации](symbols-0078.md#sym-77126)

Комментарий исходника

```
Returns whether we're currently recording.
```

<a id="sym-77138"></a>

## FLiveLinkHubRecordingController::CanRecord

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkHubRecordingController.h, строка 32 · prototype

```
bool FLiveLinkHubRecordingController::CanRecord() const
```

[Разбор связанной реализации](symbols-0078.md#sym-77127)

Комментарий исходника

```
Returns whether we can begin recording.
```

<a id="sym-77139"></a>

## FLiveLinkHubRecordingController::GetRecordingButtonTooltip

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkHubRecordingController.h, строка 35 · prototype

```
FText FLiveLinkHubRecordingController::GetRecordingButtonTooltip() const
```

[Разбор связанной реализации](symbols-0078.md#sym-77128)

Комментарий исходника

```
The tool tip to display on the recording button.
```

<a id="sym-77140"></a>

## FLiveLinkHubRecordingController::RecordStaticData

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkHubRecordingController.h, строка 38 · prototype

```
void FLiveLinkHubRecordingController::RecordStaticData(const FLiveLinkSubjectKey & SubjectKey,TSubclassOf<class ULiveLinkRole> Role,const FLiveLinkStaticDataStruct & StaticData)
```

[Разбор связанной реализации](symbols-0078.md#sym-77129)

Комментарий исходника

```
Record static data in the current recording.
```

<a id="sym-77141"></a>

## FLiveLinkHubRecordingController::RecordFrameData

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkHubRecordingController.h, строка 41 · prototype

```
void FLiveLinkHubRecordingController::RecordFrameData(const FLiveLinkSubjectKey & SubjectKey,const FLiveLinkFrameDataStruct & FrameData)
```

[Разбор связанной реализации](symbols-0078.md#sym-77130)

Комментарий исходника

```
Record frame data in the current recording.
```

<a id="sym-77142"></a>

## FLiveLinkHubRecordingController::RecordFromExistingAndSave

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkHubRecordingController.h, строка 44 · prototype

```
void FLiveLinkHubRecordingController::RecordFromExistingAndSave(ULiveLinkRecording * InRecording,const FString & InFilePath,bool bUpgradeInPlace=false)
```

[Разбор связанной реализации](symbols-0078.md#sym-77131)

Комментарий исходника

```
Record from an existing recording.
```

<a id="sym-77143"></a>

## FLiveLinkHubRecordingController::OpenSaveAsPrompt

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkHubRecordingController.h, строка 47 · prototype

```
bool FLiveLinkHubRecordingController::OpenSaveAsPrompt(FString & OutName,const FString & InInitialName) const
```

[Разбор связанной реализации](symbols-0078.md#sym-77132)

Комментарий исходника

```
Open a save as window and retrieve a file path.
```

<a id="sym-77144"></a>

## FLiveLinkHubRecordingListController::FLiveLinkHubRecordingListController

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkHubRecordingListController.h, строка 24 · function

```
FLiveLinkHubRecordingListController::FLiveLinkHubRecordingListController(const TSharedRef<FLiveLinkHub> & InLiveLinkHub)
```

AST · строки 24–46

```
25 Инициализирует — : LiveLinkHub(InLiveLinkHub)
27 Объявляет — TStringBuilder<128> MountPackageName;
28 Объявляет — TStringBuilder<128> MountFilePath;
29 Объявляет — TStringBuilder<128> RelPath;
31 Если (!FPackageName::TryGetMountPointForPath(TEXT("/Game"), MountPackageName, MountFilePath, RelPath))
33   Завершает вызов без значения
36 Записывает в ContentDirectory значение MountFilePath.ToString()
38 Объявляет — IAssetRegistry& AssetRegistry = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(AssetRegistryConstants::ModuleName).Get();
39 Вызывает AssetRegistry.ScanPathsSynchronous({ ContentDirectory }, /*bForceRescan=*/ true)
42 Если (IDirectoryWatcher* Watcher = FModuleManager::LoadModuleChecked<FDirectoryWatcherModule>(TEXT("DirectoryWatcher")).Get())
44   Вызывает Watcher->RegisterDirectoryChangedCallback_Handle(ContentDirectory, IDirectoryWatcher::FDirectoryChanged::CreateRaw(this, &FLiveLinkHubRecordingListController::OnContentDirectoryChanged), DirectoryChangedHandle, IDirectoryWatcher::IncludeDirectoryChanges)
```

<a id="sym-77145"></a>

## FLiveLinkHubRecordingListController::~FLiveLinkHubRecordingListController

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkHubRecordingListController.h, строка 48 · function

```
FLiveLinkHubRecordingListController::~FLiveLinkHubRecordingListController()
```

AST · строки 48–61

```
50 Объявляет — FDirectoryWatcherModule* DirectoryWatcher = FModuleManager::GetModulePtr<FDirectoryWatcherModule>(TEXT("DirectoryWatcher"));
52 Если (DirectoryWatcher && DirectoryWatcher->Get())
54   Вызывает DirectoryWatcher->Get()->UnregisterDirectoryChangedCallback_Handle(ContentDirectory, DirectoryChangedHandle)
57 Если (GEditor && GEditor->IsTimerManagerValid())
59   Вызывает GEditor->GetTimerManager()->ClearTimer(DirectoryScanTimerHandle)
```

<a id="sym-77146"></a>

## FLiveLinkHubRecordingListController::MakeRecordingList

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkHubRecordingListController.h, строка 64 · function

```
TSharedRef<SWidget> FLiveLinkHubRecordingListController::MakeRecordingList()
```

AST · строки 64–68

```
66 Возвращает SNew(SLiveLinkHubRecordingListView) .OnImportRecording_Raw(this, &FLiveLinkHubRecordingListController::OnImportRecording)
```

<a id="sym-77147"></a>

## FLiveLinkHubRecordingListController::OnImportRecording

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkHubRecordingListController.h, строка 72 · function

```
void FLiveLinkHubRecordingListController::OnImportRecording(const FAssetData & AssetData)
```

AST · строки 72–100

```
74 Если (const TSharedPtr<FLiveLinkHub> HubPtr = LiveLinkHub.Pin())
76   Если (HubPtr->GetRecordingController()->IsRecording())
78     Завершает вызов без значения
81   Объявляет — UObject* RecordingAssetData = AssetData.GetAsset();
82   Если (!RecordingAssetData)
84     Вызывает UE_LOGF(LogLiveLinkHub, Warning, "Failed to import recording %ls", *AssetData.AssetName.ToString())
85     Завершает вызов без значения
88   Объявляет — ULiveLinkRecording* ImportedRecording = CastChecked<ULiveLinkRecording>(RecordingAssetData);
90   Если (UE::IsSavingPackage(nullptr) && !ImportedRecording->IsFullyLoaded())
94     Вызывает UE_LOGF(LogLiveLinkHub, Warning, "Can't start recording because a package is saving")
95     Завершает вызов без значения
98   Вызывает HubPtr->GetPlaybackController()->PreparePlayback(ImportedRecording)
```

<a id="sym-77148"></a>

## FLiveLinkHubRecordingListController::OnContentDirectoryChanged

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkHubRecordingListController.h, строка 102 · function

```
void FLiveLinkHubRecordingListController::OnContentDirectoryChanged(const TArray<struct FFileChangeData> & FileChangeData)
```

AST · строки 102–128

```
104 Объявляет — auto ScanChanges = [this, FileChangeData]() { if (IsEngineExitRequested() || !FLiveLinkHub::Get().IsValid()) { return; } TArray<FString> FilePaths; FilePaths.Reserve(FileChangeData.Num()); Algo::Transform(FileChangeData, FilePaths, [](const FFileChangeData& Data) { return Data.Filename; }); IAssetRegistry& AssetRegistry = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(AssetRegistryConstants::ModuleName).Get(); AssetRegistry.ScanPathsSynchronous({ FilePaths }, /*bForceRescan=*/ true); };
119 Если (GEditor && GEditor->IsTimerManagerValid())
121   Вызывает GEditor->GetTimerManager()->ClearTimer(DirectoryScanTimerHandle)
122   Вызывает GEditor->GetTimerManager()->SetTimer(DirectoryScanTimerHandle, ScanChanges, 1.f, false)
124 Иначе
126   Вызывает ScanChanges()
```

<a id="sym-77149"></a>

## FLiveLinkHubRecordingListController::OnContentDirectoryChanged::__anon8171d6030102

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkHubRecordingListController.h, строка 105 · function

```
FLiveLinkHubRecordingListController::OnContentDirectoryChanged::__anon8171d6030102()
```

Лямбда AST · строки 105–117

```
104 Захват лямбды — [this, FileChangeData]
106 Если (IsEngineExitRequested() || !FLiveLinkHub::Get().IsValid())
108   Завершает вызов без значения
111 Объявляет — TArray<FString> FilePaths;
112 Вызывает FilePaths.Reserve(FileChangeData.Num())
114 Вызывает Algo::Transform(FileChangeData, FilePaths, [](const FFileChangeData& Data) { return Data.Filename; })
115 Объявляет — IAssetRegistry& AssetRegistry = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(AssetRegistryConstants::ModuleName).Get();
116 Вызывает AssetRegistry.ScanPathsSynchronous({ FilePaths }, /*bForceRescan=*/ true)
```

<a id="sym-77150"></a>

## FLiveLinkHubRecordingListController::OnContentDirectoryChanged::__anon8171d6030102::__anon8171d6030202

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkHubRecordingListController.h, строка 114 · function

```
FLiveLinkHubRecordingListController::OnContentDirectoryChanged::__anon8171d6030102::__anon8171d6030202(const FFileChangeData& Data)
```

Лямбда AST · строки 114–114

```
114 Захват лямбды — []
114 Возвращает Data.Filename
```

<a id="sym-77151"></a>

## FLiveLinkHubRecordingMountManager::FLiveLinkHubRecordingMountManager

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkHubRecordingMountManager.cpp, строка 14 · function

```
FLiveLinkHubRecordingMountManager::FLiveLinkHubRecordingMountManager()
```

AST · строки 14–17

```
15 Инициализирует — : bIsMounted(false)
16 Пустое тело функции.
```

<a id="sym-77152"></a>

## FLiveLinkHubRecordingMountManager::~FLiveLinkHubRecordingMountManager

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkHubRecordingMountManager.cpp, строка 19 · function

```
FLiveLinkHubRecordingMountManager::~FLiveLinkHubRecordingMountManager()
```

AST · строки 19–24

```
22 Объявляет — FText ErrorText;
23 Вызывает UnmountCustomDirectory(ErrorText)
```

<a id="sym-77153"></a>

## FLiveLinkHubRecordingMountManager::MountCustomDirectory

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkHubRecordingMountManager.cpp, строка 26 · function

```
bool FLiveLinkHubRecordingMountManager::MountCustomDirectory(const FString & InDirectoryPath,FString & OutMountPoint,FText & OutErrorText)
```

AST · строки 26–92

```
29 Если (!ValidateDirectory(InDirectoryPath, OutErrorText))
31   Возвращает false
35 Если (IsInsideProjectContent(InDirectoryPath))
37   Объявляет — const FString AbsolutePath = FPaths::ConvertRelativePathToFull(InDirectoryPath);
38   Объявляет — FString FailureReason;
39   Если (!FPackageName::TryConvertFilenameToLongPackageName(AbsolutePath, OutMountPoint, &FailureReason))
41     Записывает в OutErrorText значение FText::Format( LOCTEXT("ConvertToPackageNameFailed", "Failed to convert content path to package name: {0}"), FText::FromString(FailureReason) )
45     Возвращает false
47   Возвращает true
51 Если (bIsMounted)
53   Объявляет — FText UnmountError;
54   Если (!UnmountCustomDirectory(UnmountError))
56     Записывает в OutErrorText значение FText::Format( LOCTEXT("UnmountFailed", "Failed to unmount existing directory: {0}"), UnmountError )
60     Возвращает false
65 Объявляет — const FString MountPoint = GenerateUniqueMountPoint(InDirectoryPath);
68 Объявляет — const FString MountPointWithSlash = MountPoint.EndsWith(TEXT("/")) ? MountPoint : MountPoint + TEXT("/");
71 Если (FPackageName::MountPointExists(MountPointWithSlash))
73   Записывает в OutErrorText значение FText::Format( LOCTEXT("MountPointExists", "Mount point {0} already exists"), FText::FromString(MountPointWithSlash) )
77   Возвращает false
81 Вызывает UE_LOGF(LogLiveLinkHub, Display, "Registering mount point %ls to %ls", *MountPointWithSlash, *InDirectoryPath)
82 Вызывает FPackageName::RegisterMountPoint(MountPointWithSlash, InDirectoryPath)
85 Записывает в CurrentMountPoint значение MountPoint
86 Записывает в CurrentMountedDirectory значение InDirectoryPath
87 Записывает в bIsMounted значение true
88 Записывает в OutMountPoint значение MountPoint
90 Вызывает UE_LOGF(LogLiveLinkHub, Display, "Successfully mounted %ls to %ls", *MountPoint, *InDirectoryPath)
91 Возвращает true
```

<a id="sym-77154"></a>

## FLiveLinkHubRecordingMountManager::UnmountCustomDirectory

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkHubRecordingMountManager.cpp, строка 94 · function

```
bool FLiveLinkHubRecordingMountManager::UnmountCustomDirectory(FText & OutErrorText)
```

AST · строки 94–126

```
96 Если (!bIsMounted)
99   Возвращает true
103 Объявляет — const FString MountPointWithSlash = CurrentMountPoint.EndsWith(TEXT("/")) ? CurrentMountPoint : CurrentMountPoint + TEXT("/");
105 Если (!FPackageName::MountPointExists(MountPointWithSlash))
107   Записывает в OutErrorText значение FText::Format( LOCTEXT("MountPointNotFound", "Mount point {0} does not exist"), FText::FromString(MountPointWithSlash) )
111   Записывает в bIsMounted значение false
112   Вызывает CurrentMountPoint.Empty()
113   Вызывает CurrentMountedDirectory.Empty()
114   Возвращает false
117 Вызывает UE_LOGF(LogLiveLinkHub, Display, "Unregistering mount point %ls from %ls", *MountPointWithSlash, *CurrentMountedDirectory)
118 Вызывает FPackageName::UnRegisterMountPoint(MountPointWithSlash, CurrentMountedDirectory)
120 Записывает в bIsMounted значение false
121 Вызывает CurrentMountPoint.Empty()
122 Вызывает CurrentMountedDirectory.Empty()
124 Вызывает UE_LOGF(LogLiveLinkHub, Display, "Successfully unmounted recording directory")
125 Возвращает true
```

<a id="sym-77155"></a>

## FLiveLinkHubRecordingMountManager::ValidateDirectory

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkHubRecordingMountManager.cpp, строка 128 · function

```
bool FLiveLinkHubRecordingMountManager::ValidateDirectory(const FString & InDirectoryPath,FText & OutErrorText) const
```

AST · строки 128–162

```
130 Если (InDirectoryPath.IsEmpty())
132   Записывает в OutErrorText значение LOCTEXT("EmptyPath", "Directory path cannot be empty")
133   Возвращает false
137 Объявляет — IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
138 Если (!PlatformFile.DirectoryExists(*InDirectoryPath))
140   Записывает в OutErrorText значение FText::Format( LOCTEXT("DirectoryNotFound", "Directory does not exist: {0}"), FText::FromString(InDirectoryPath) )
144   Возвращает false
148 Объявляет — const FString TestFilePath = FPaths::Combine(InDirectoryPath, TEXT("LiveLinkHub_WriteTest.tmp"));
149 Если (!FFileHelper::SaveStringToFile(TEXT("test"), *TestFilePath))
151   Записывает в OutErrorText значение FText::Format( LOCTEXT("NoWritePermission", "No write permission for directory: {0}"), FText::FromString(InDirectoryPath) )
155   Возвращает false
159 Вызывает IFileManager::Get().Delete(*TestFilePath, false, true)
161 Возвращает true
```

<a id="sym-77156"></a>

## FLiveLinkHubRecordingMountManager::GenerateUniqueMountPoint

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkHubRecordingMountManager.cpp, строка 164 · function

```
FString FLiveLinkHubRecordingMountManager::GenerateUniqueMountPoint(const FString & InDirectoryPath) const
```

AST · строки 164–182

```
167 Объявляет — FString FolderName = FPaths::GetCleanFilename(InDirectoryPath);
170 Вызывает FolderName.ReplaceCharInline(TEXT(' '), TEXT('_'))
171 Вызывает FolderName.ReplaceCharInline(TEXT('-'), TEXT('_'))
174 Объявляет — const FString ShortUUID = FGuid::NewGuid().ToString().Left(6).ToLower();
178 Объявляет — const FString BaseName = FString::Printf(TEXT("LiveLinkRecordings_%ls"), *ShortUUID);
179 Объявляет — const FString MountPoint = FString::Printf(TEXT("/Game/%ls"), *BaseName);
181 Возвращает MountPoint
```

<a id="sym-77157"></a>

## FLiveLinkHubRecordingMountManager::IsInsideProjectContent

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkHubRecordingMountManager.cpp, строка 184 · function

```
bool FLiveLinkHubRecordingMountManager::IsInsideProjectContent(const FString & InDirectoryPath) const
```

AST · строки 184–190

```
186 Объявляет — const FString ProjectContentDir = FPaths::ConvertRelativePathToFull(FPaths::ProjectContentDir());
187 Объявляет — const FString FullDirectoryPath = FPaths::ConvertRelativePathToFull(InDirectoryPath);
189 Возвращает FullDirectoryPath.StartsWith(ProjectContentDir)
```

<a id="sym-77158"></a>

## FLiveLinkHubRecordingMountManager::FLiveLinkHubRecordingMountManager

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkHubRecordingMountManager.h, строка 15 · prototype

```
FLiveLinkHubRecordingMountManager::FLiveLinkHubRecordingMountManager()
```

[Разбор связанной реализации](symbols-0078.md#sym-77151)

<a id="sym-77159"></a>

## FLiveLinkHubRecordingMountManager::~FLiveLinkHubRecordingMountManager

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkHubRecordingMountManager.h, строка 16 · prototype

```
FLiveLinkHubRecordingMountManager::~FLiveLinkHubRecordingMountManager()
```

[Разбор связанной реализации](symbols-0078.md#sym-77152)

<a id="sym-77160"></a>

## FLiveLinkHubRecordingMountManager::MountCustomDirectory

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkHubRecordingMountManager.h, строка 25 · prototype

```
bool FLiveLinkHubRecordingMountManager::MountCustomDirectory(const FString & InDirectoryPath,FString & OutMountPoint,FText & OutErrorText)
```

[Разбор связанной реализации](symbols-0078.md#sym-77153)

Комментарий исходника

```
Mount a custom directory for recordings.
@param InDirectoryPath Absolute path to the directory to mount
@param OutMountPoint The generated mount point path (e.g., /Game/LiveLinkRecordings_eeaf31)
@param OutErrorText Error message if mounting fails
@return true if mounting succeeded
```

<a id="sym-77161"></a>

## FLiveLinkHubRecordingMountManager::UnmountCustomDirectory

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkHubRecordingMountManager.h, строка 32 · prototype

```
bool FLiveLinkHubRecordingMountManager::UnmountCustomDirectory(FText & OutErrorText)
```

[Разбор связанной реализации](symbols-0078.md#sym-77154)

Комментарий исходника

```
Unmount the currently active custom directory.
@param OutErrorText Error message if unmounting fails
@return true if unmounting succeeded or no mount point was active
```

<a id="sym-77162"></a>

## FLiveLinkHubRecordingMountManager::IsCustomDirectoryMounted

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkHubRecordingMountManager.h, строка 37 · function

```
bool FLiveLinkHubRecordingMountManager::IsCustomDirectoryMounted() const
```

AST · строки 37–37

```
37 Возвращает bIsMounted
```

<a id="sym-77163"></a>

## FLiveLinkHubRecordingMountManager::GetMountPoint

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkHubRecordingMountManager.h, строка 43 · function

```
const FString & FLiveLinkHubRecordingMountManager::GetMountPoint() const
```

Границы Ctags · строки 43–43

```
43 Возвращает CurrentMountPoint
```

<a id="sym-77164"></a>

## FLiveLinkHubRecordingMountManager::GetMountedDirectory

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkHubRecordingMountManager.h, строка 49 · function

```
const FString & FLiveLinkHubRecordingMountManager::GetMountedDirectory() const
```

Границы Ctags · строки 49–49

```
49 Возвращает CurrentMountedDirectory
```

<a id="sym-77165"></a>

## FLiveLinkHubRecordingMountManager::ValidateDirectory

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkHubRecordingMountManager.h, строка 58 · prototype

```
bool FLiveLinkHubRecordingMountManager::ValidateDirectory(const FString & InDirectoryPath,FText & OutErrorText) const
```

[Разбор связанной реализации](symbols-0078.md#sym-77155)

Комментарий исходника

```
Validate that a directory path is valid for mounting.
@param InDirectoryPath Absolute path to validate
@param OutErrorText Error message if validation fails
@return true if valid
```

<a id="sym-77166"></a>

## FLiveLinkHubRecordingMountManager::GenerateUniqueMountPoint

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkHubRecordingMountManager.h, строка 65 · prototype

```
FString FLiveLinkHubRecordingMountManager::GenerateUniqueMountPoint(const FString & InDirectoryPath) const
```

[Разбор связанной реализации](symbols-0078.md#sym-77156)

Комментарий исходника

```
Generate a unique mount point name that doesn't conflict with existing /Game paths.
@param InDirectoryPath The directory being mounted (used for base name)
@return Mount point path like /Game/LiveLinkRecordings_eeaf31
```

<a id="sym-77167"></a>

## FLiveLinkHubRecordingMountManager::IsInsideProjectContent

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkHubRecordingMountManager.h, строка 71 · prototype

```
bool FLiveLinkHubRecordingMountManager::IsInsideProjectContent(const FString & InDirectoryPath) const
```

[Разбор связанной реализации](symbols-0078.md#sym-77157)

Комментарий исходника

```
Check if the directory is inside FPaths::ProjectContentDir().
If true, no mounting is needed.
```

<a id="sym-77168"></a>

## FLiveLinkPlaybackSource::FLiveLinkPlaybackSource

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkPlaybackSource.h, строка 17 · prototype

```
FLiveLinkPlaybackSource::FLiveLinkPlaybackSource()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-77169"></a>

## FLiveLinkPlaybackSource::FLiveLinkPlaybackSource

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkPlaybackSource.h, строка 19 · function

```
FLiveLinkPlaybackSource::FLiveLinkPlaybackSource(const FString & OriginalSourceName)
```

AST · строки 19–45

```
24 Объявляет — static const FString PlaybackPrefix = TEXT("Playback (");
25 Объявляет — const int32 NameStartIndex = PlaybackPrefix.Len();
27 Если (OriginalSourceName.StartsWith(PlaybackPrefix))
29   Объявляет — int32 LastParenthesisIndex = 0;
30   Вызывает OriginalSourceName.FindLastChar(TEXT(')'), LastParenthesisIndex)
32   Если (LastParenthesisIndex - NameStartIndex > 0)
34     Записывает в SourceName значение *OriginalSourceName.Mid(NameStartIndex, LastParenthesisIndex - NameStartIndex)
36   Иначе
38     Записывает в SourceName значение "Unnamed Source"
41 Иначе
43   Записывает в SourceName значение *OriginalSourceName
```

<a id="sym-77170"></a>

## FLiveLinkPlaybackSource::~FLiveLinkPlaybackSource

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkPlaybackSource.h, строка 47 · prototype

```
FLiveLinkPlaybackSource::~FLiveLinkPlaybackSource()
```

Явное объявление · строки 47–47

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-77171"></a>

## FLiveLinkPlaybackSource::CanBeDisplayedInUI

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkPlaybackSource.h, строка 50 · function

```
bool FLiveLinkPlaybackSource::CanBeDisplayedInUI() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 50–53

```
52 Возвращает true
```

<a id="sym-77172"></a>

## FLiveLinkPlaybackSource::ReceiveClient

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkPlaybackSource.h, строка 55 · function

```
void FLiveLinkPlaybackSource::ReceiveClient(ILiveLinkClient * InClient,FGuid InSourceGuid)
```

AST · строки 55–57

```
56 Пустое тело функции.
```

<a id="sym-77173"></a>

## FLiveLinkPlaybackSource::InitializeSettings

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkPlaybackSource.h, строка 59 · function

```
void FLiveLinkPlaybackSource::InitializeSettings(ULiveLinkSourceSettings * Settings)
```

AST · строки 59–61

```
60 Пустое тело функции.
```

<a id="sym-77174"></a>

## FLiveLinkPlaybackSource::IsSourceStillValid

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkPlaybackSource.h, строка 63 · function

```
bool FLiveLinkPlaybackSource::IsSourceStillValid() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 63–66

```
65 Возвращает true
```

<a id="sym-77175"></a>

## FLiveLinkPlaybackSource::RequestSourceShutdown

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkPlaybackSource.h, строка 68 · function

```
bool FLiveLinkPlaybackSource::RequestSourceShutdown()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 68–71

```
70 Возвращает true
```

<a id="sym-77176"></a>

## FLiveLinkPlaybackSource::GetSourceType

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkPlaybackSource.h, строка 73 · function

```
FText FLiveLinkPlaybackSource::GetSourceType() const
```

Возвращает результат FText::FromName с аргументами SourceName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 73–76

```
75 Возвращает FText::FromName(SourceName)
```

<a id="sym-77177"></a>

## FLiveLinkPlaybackSource::GetSourceMachineName

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkPlaybackSource.h, строка 78 · function

```
FText FLiveLinkPlaybackSource::GetSourceMachineName() const
```

Возвращает результат FText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 78–81

```
80 Возвращает FText()
```

<a id="sym-77178"></a>

## FLiveLinkPlaybackSource::GetSourceStatus

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkPlaybackSource.h, строка 83 · function

```
FText FLiveLinkPlaybackSource::GetSourceStatus() const
```

Возвращает результат NSLOCTEXT с аргументами "LiveLinkPlaybackSource", "PlaybackSourceStatus", "Playback". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 83–86

```
85 Возвращает NSLOCTEXT("LiveLinkPlaybackSource", "PlaybackSourceStatus", "Playback")
```

<a id="sym-77179"></a>

## FLiveLinkPlaybackSource::GetSettingsClass

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkPlaybackSource.h, строка 88 · function

```
TSubclassOf<ULiveLinkSourceSettings> FLiveLinkPlaybackSource::GetSettingsClass() const
```

Возвращает результат ULiveLinkHubPlaybackSourceSettings::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 88–91

```
90 Возвращает ULiveLinkHubPlaybackSourceSettings::StaticClass()
```

<a id="sym-77180"></a>

## ILiveLinkRecorder::~ILiveLinkRecorder

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkRecorder.h, строка 15 · prototype

```
ILiveLinkRecorder::~ILiveLinkRecorder()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-77181"></a>

## ILiveLinkRecorder::StartRecording

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkRecorder.h, строка 18 · prototype

```
void ILiveLinkRecorder::StartRecording()
```

Явное объявление · строки 18–18

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-77182"></a>

## ILiveLinkRecorder::StopRecording

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkRecorder.h, строка 20 · prototype

```
void ILiveLinkRecorder::StopRecording()
```

Явное объявление · строки 20–20

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-77183"></a>

## ILiveLinkRecorder::RecordStaticData

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkRecorder.h, строка 22 · prototype

```
void ILiveLinkRecorder::RecordStaticData(const FLiveLinkSubjectKey & SubjectKey,TSubclassOf<ULiveLinkRole> Role,const FLiveLinkStaticDataStruct & StaticData)
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-77184"></a>

## ILiveLinkRecorder::RecordFrameData

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkRecorder.h, строка 24 · prototype

```
void ILiveLinkRecorder::RecordFrameData(const FLiveLinkSubjectKey & SubjectKey,const FLiveLinkFrameDataStruct & FrameData)
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-77185"></a>

## ILiveLinkRecorder::IsRecording

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkRecorder.h, строка 26 · prototype

```
bool ILiveLinkRecorder::IsRecording() const
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-77186"></a>

## ILiveLinkRecorder::CanRecord

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkRecorder.h, строка 28 · prototype

```
bool ILiveLinkRecorder::CanRecord(FText * OutErrorMessage=nullptr) const
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-77187"></a>

## ILiveLinkRecorder::SaveFromExistingRecording

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkRecorder.h, строка 30 · prototype

```
void ILiveLinkRecorder::SaveFromExistingRecording(ULiveLinkRecording * InRecording,const FString & InFilePath,bool bUpgradeInPlace)
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-77188"></a>

## ILiveLinkRecorder::GetSavePresetPackageName

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkRecorder.h, строка 32 · prototype

```
bool ILiveLinkRecorder::GetSavePresetPackageName(FString & OutName,const FString & InDefaultName,bool bAlwaysOpenSaveAsDialog=false) const
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-77189"></a>

## ULiveLinkRecording::ULiveLinkRecording

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkRecording.h, строка 18 · function

```
ULiveLinkRecording::ULiveLinkRecording()
```

AST · строки 18–21

```
20 Записывает в RecordingPreset значение CreateDefaultSubobject<ULiveLinkPreset>(TEXT("RecordingPreset"))
```

<a id="sym-77190"></a>

## ULiveLinkRecording::IsFullyLoaded

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkRecording.h, строка 24 · function

```
bool ULiveLinkRecording::IsFullyLoaded() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 24–24

```
24 Возвращает false
```

<a id="sym-77191"></a>

## ULiveLinkRecording::IsSavingRecordingData

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkRecording.h, строка 27 · function

```
bool ULiveLinkRecording::IsSavingRecordingData() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 27–27

```
27 Возвращает false
```

<a id="sym-77192"></a>

## ULiveLinkRecording::GetMaxFrames

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkRecording.h, строка 30 · function

```
int32 ULiveLinkRecording::GetMaxFrames() const
```

AST · строки 30–30

```
30 Возвращает 0
```

<a id="sym-77193"></a>

## ULiveLinkRecording::GetLastTimestamp

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkRecording.h, строка 33 · function

```
double ULiveLinkRecording::GetLastTimestamp() const
```

AST · строки 33–33

```
33 Возвращает 0.0
```

<a id="sym-77194"></a>

## ULiveLinkRecording::GetLastFrameTime

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkRecording.h, строка 36 · function

```
FQualifiedFrameTime ULiveLinkRecording::GetLastFrameTime() const
```

Возвращает результат FQualifiedFrameTime без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–36

```
36 Возвращает FQualifiedFrameTime()
```

<a id="sym-77195"></a>

## ULiveLinkRecording::GetGlobalFrameRate

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkRecording.h, строка 39 · function

```
FFrameRate ULiveLinkRecording::GetGlobalFrameRate() const
```

Возвращает результат FFrameRate без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–39

```
39 Возвращает FFrameRate()
```

<a id="sym-77196"></a>

## ULiveLinkRecording::LoadEntireRecording

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkRecording.h, строка 42 · function

```
void ULiveLinkRecording::LoadEntireRecording()
```

Границы Ctags · строки 42–42

```
42 Пустое тело функции.
```

<a id="sym-77197"></a>

## ULiveLinkRecording::IsLoadingEntireRecording

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkRecording.h, строка 45 · function

```
bool ULiveLinkRecording::IsLoadingEntireRecording() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 45–45

```
45 Возвращает false
```

<a id="sym-77198"></a>

## ILiveLinkRecordingPlayer::~ILiveLinkRecordingPlayer

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkRecordingPlayer.h, строка 30 · prototype

```
ILiveLinkRecordingPlayer::~ILiveLinkRecordingPlayer()
```

Явное объявление · строки 30–30

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-77199"></a>

## ILiveLinkRecordingPlayer::PreparePlayback

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkRecordingPlayer.h, строка 33 · prototype

```
bool ILiveLinkRecordingPlayer::PreparePlayback(ULiveLinkRecording * Recording)
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-77200"></a>

## ILiveLinkRecordingPlayer::ShutdownPlayback

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkRecordingPlayer.h, строка 36 · prototype

```
void ILiveLinkRecordingPlayer::ShutdownPlayback()
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-77201"></a>

## ILiveLinkRecordingPlayer::FetchNextFramesAtTimestamp

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkRecordingPlayer.h, строка 39 · prototype

```
TArray<FLiveLinkRecordedFrame> ILiveLinkRecordingPlayer::FetchNextFramesAtTimestamp(const FQualifiedFrameTime & InFrameTime)
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-77202"></a>

## ILiveLinkRecordingPlayer::FetchPreviousFramesAtTimestamp

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkRecordingPlayer.h, строка 42 · prototype

```
TArray<FLiveLinkRecordedFrame> ILiveLinkRecordingPlayer::FetchPreviousFramesAtTimestamp(const FQualifiedFrameTime & InFrameTime)
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-77203"></a>

## ILiveLinkRecordingPlayer::FetchNextFramesAtIndex

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkRecordingPlayer.h, строка 45 · prototype

```
TArray<FLiveLinkRecordedFrame> ILiveLinkRecordingPlayer::FetchNextFramesAtIndex(const FQualifiedFrameTime & InFrameTime)
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-77204"></a>

## ILiveLinkRecordingPlayer::RestartPlayback

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkRecordingPlayer.h, строка 48 · prototype

```
void ILiveLinkRecordingPlayer::RestartPlayback(int32 InIndex=INDEX_NONE)
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-77205"></a>

## ILiveLinkRecordingPlayer::GetInitialFramerate

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkRecordingPlayer.h, строка 51 · prototype

```
FFrameRate ILiveLinkRecordingPlayer::GetInitialFramerate()
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-77206"></a>

## ILiveLinkRecordingPlayer::GetBufferedFrameRanges

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkRecordingPlayer.h, строка 54 · prototype

```
UE::LiveLinkHub::RangeHelpers::Private::TRangeArray<int32> ILiveLinkRecordingPlayer::GetBufferedFrameRanges()
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-77207"></a>

## UE::LiveLinkHub::RangeHelpers::Private::GetRangeLength

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkRecordingRangeHelpers.h, строка 18 · function

```
T UE::LiveLinkHub::RangeHelpers::Private::GetRangeLength(const TRange<T> & InRange)
```

AST · строки 18–28

```
20 Объявляет — const T LowerBound = InRange.GetLowerBoundValue();
21 Объявляет — const T UpperBound = InRange.GetUpperBoundValue();
23 Если (InRange.GetUpperBound().IsExclusive())
25   Возвращает UpperBound - LowerBound
27 Возвращает UpperBound - LowerBound + 1
```

<a id="sym-77208"></a>

## UE::LiveLinkHub::RangeHelpers::Private::GetRangeLength

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkRecordingRangeHelpers.h, строка 32 · function

```
T UE::LiveLinkHub::RangeHelpers::Private::GetRangeLength(const TRangeArray<T> & InRangeArray)
```

AST · строки 32–51

```
34 Объявляет — T MinLowerBound = TNumericLimits<T>::Max();
35 Объявляет — T MaxUpperBound = TNumericLimits<T>::Min();
36 Перебор — for (const TRange<T>& InRange : InRangeArray)
38   Объявляет — const T LowerBound = InRange.GetLowerBoundValue();
39   Объявляет — const T UpperBound = InRange.GetUpperBoundValue();
40   Если (LowerBound < MinLowerBound)
42     Записывает в MinLowerBound значение LowerBound
44   Если (UpperBound > MaxUpperBound)
46     Записывает в MaxUpperBound значение UpperBound
50 Возвращает MaxUpperBound - MinLowerBound + 1
```

<a id="sym-77209"></a>

## UE::LiveLinkHub::RangeHelpers::Private::MakeInclusiveRange

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkRecordingRangeHelpers.h, строка 55 · function

```
TRange<T> UE::LiveLinkHub::RangeHelpers::Private::MakeInclusiveRange(const T InStart,const T InEnd)
```

AST · строки 55–58

```
57 Возвращает TRange<T>(TRangeBound<T>::Inclusive(InStart), TRangeBound<T>::Inclusive(InEnd))
```

<a id="sym-77210"></a>

## UE::LiveLinkHub::RangeHelpers::Private::ConvertRangeFrameRate

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/LiveLinkRecordingRangeHelpers.h, строка 62 · function

```
TRange<T> UE::LiveLinkHub::RangeHelpers::Private::ConvertRangeFrameRate(const TRange<T> & InRange,const FFrameRate & InFromFrameRate,const FFrameRate & InToFrameRate)
```

AST · строки 62–71

```
64 Объявляет — const FQualifiedFrameTime FromStart(InRange.GetLowerBoundValue(), InFromFrameRate);
65 Объявляет — const FQualifiedFrameTime FromEnd(InRange.GetUpperBoundValue(), InFromFrameRate);
67 Объявляет — const FFrameTime ToStart = FromStart.ConvertTo(InToFrameRate);
68 Объявляет — const FFrameTime ToEnd = FromEnd.ConvertTo(InToFrameRate);
70 Возвращает MakeInclusiveRange(ToStart.GetFrame().Value, ToEnd.GetFrame().Value)
```

<a id="sym-77211"></a>

## SLiveLinkHubRecordingListView::DECLARE_DELEGATE_OneParam

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/SLiveLinkHubRecordingListView.h, строка 41 · prototype

```
SLiveLinkHubRecordingListView::DECLARE_DELEGATE_OneParam(FOnImportRecording,const struct FAssetData &)
```

Явное объявление · строки 41–41

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnImportRecording,const struct FAssetData &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-77212"></a>

## SLiveLinkHubRecordingListView::SLATE_BEGIN_ARGS

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/SLiveLinkHubRecordingListView.h, строка 43 · function

```
SLiveLinkHubRecordingListView::SLATE_BEGIN_ARGS(SLiveLinkHubRecordingListView)
```

AST · строки 43–44

```
44 Пустое тело функции.
```

<a id="sym-77213"></a>

## SLiveLinkHubRecordingListView::SLATE_EVENT

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/SLiveLinkHubRecordingListView.h, строка 45 · function

```
SLiveLinkHubRecordingListView::SLATE_EVENT(FOnImportRecording,OnImportRecording)
```

Границы Ctags · строки 45–53

```
50 Объявляет — IAssetRegistry& AssetRegistry = FModuleManager::LoadModuleChecked<FAssetRegistryModule>("AssetRegistry").Get();
51 Записывает в OnAssetAddedHandle значение AssetRegistry.OnAssetAdded().AddRaw(this, &SLiveLinkHubRecordingListView::OnAssetAdded)
52 Записывает в OnAssetRemovedHandle значение AssetRegistry.OnAssetRemoved().AddRaw(this, &SLiveLinkHubRecordingListView::OnAssetRemoved)
```

<a id="sym-77214"></a>

## SLiveLinkHubRecordingListView::~SLiveLinkHubRecordingListView

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/SLiveLinkHubRecordingListView.h, строка 55 · function

```
SLiveLinkHubRecordingListView::~SLiveLinkHubRecordingListView()
```

AST · строки 55–69

```
57 Если (FModuleManager::Get().IsModuleLoaded("AssetRegistry"))
59   Объявляет — IAssetRegistry& AssetRegistry = FModuleManager::GetModuleChecked<FAssetRegistryModule>("AssetRegistry").Get();
60   Если (OnAssetAddedHandle.IsValid())
62     Вызывает AssetRegistry.OnAssetAdded().Remove(OnAssetAddedHandle)
64   Если (OnAssetRemovedHandle.IsValid())
66     Вызывает AssetRegistry.OnAssetRemoved().Remove(OnAssetRemovedHandle)
```

<a id="sym-77215"></a>

## SLiveLinkHubRecordingListView::Construct

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/SLiveLinkHubRecordingListView.h, строка 72 · function

```
void SLiveLinkHubRecordingListView::Construct(const FArguments & InArgs)
```

AST · строки 72–183

```
74 Записывает в OnImportRecordingDelegate значение InArgs._OnImportRecording
76 Операция — ChildSlot [ SNew(SVerticalBox) // Top toolbar with folder picker button + SVerticalBox::Slot() .AutoHeight() .Padding(4.0f, 4.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SButton) .Text(LOCTEXT("ChooseRecordingFolderButton", "Choose Recording Folder...")) .ToolTipText(LOCTEXT("ChooseRecordingFolderTooltip", "Select a custom folder for saving recordings")) .OnClicked(this, &SLiveLinkHubRecordingListView::OnChooseRecordingFolder) .IsEnabled(this, &SLiveLinkHubRecordingListView::CanChangeMountPoint) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(8.0f, 0.0f, 0.0f, 0.0f) .VAlign(VAlign_Center) [ SNew(SButton) .Text(LOCTEXT("ResetRecordingFolderButton", "Reset to Default")) .ToolTipText(LOCTEXT("ResetRecordingFolderTooltip", "Reset to the default project content folder")) .OnClicked(this, &SLiveLinkHubRecordingListView::OnResetRecordingFolder) .IsEnabled(this, &SLiveLinkHubRecordingListView::CanResetMountPoint) ] ] // Main content area with switcher + SVerticalBox::Slot() .FillHeight(1.0f) [ SNew(SWidgetSwitcher) .WidgetIndex_Lambda([this]() { return GetRecordingPickerVisibility() == EVisibility::Visible ? 0 : 1; }) + SWidgetSwitcher::Slot() .VAlign(VAlign_Fill) [ SAssignNew(BoxWidget, SBox) [ CreateRecordingPicker() ] ] + SWidgetSwitcher::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Center) [ SNew(SVerticalBox) + SVerticalBox::Slot() .HAlign(HAlign_Center) .AutoHeight() [ SNew(STextBlock) .Text(GetNoAssetsWarningText()) ] + SVerticalBox::Slot() .Padding(FMargin(4, 4)) .HAlign(HAlign_Center) .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(FMargin(4.0, 2.0)) .AutoWidth() [ SNew(SButton) .Text(LOCTEXT("RecordingsFolderButton", "Open Recordings Folder")) .OnClicked(this, &SLiveLinkHubRecordingListView::OnOpenRecordingsFolder) ] + SHorizontalBox::Slot() .Padding(FMargin(4.0, 2.0)) .AutoWidth() [ SNew(SButton) .Text(LOCTEXT("RefreshRecordingsButton", "Refresh Recordings")) .OnClicked(this, &SLiveLinkHubRecordingListView::OnRefreshRecordings) ] ] ] ] // Bottom status bar showing current recording path + SVerticalBox::Slot() .AutoHeight() .Padding(4.0f, 2.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("RecordingPathLabel", "Recording Path: ")) .Font(FCoreStyle::GetDefaultFontStyle("Regular", 9)) ] + SHorizontalBox::Slot() .FillWidth(1.0f) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(this, &SLiveLinkHubRecordingListView::GetCurrentRecordingPath) .Font(FCoreStyle::GetDefaultFontStyle("Bold", 9)) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) ] ] ]
```

<a id="sym-77216"></a>

## SLiveLinkHubRecordingListView::Construct::__anondd4eb70d0102

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/SLiveLinkHubRecordingListView.h, строка 112 · function

```
SLiveLinkHubRecordingListView::Construct::__anondd4eb70d0102()
```

Лямбда AST · строки 112–112

```
112 Захват лямбды — [this]
112 Возвращает GetRecordingPickerVisibility() == EVisibility::Visible ? 0 : 1
```

<a id="sym-77217"></a>

## SLiveLinkHubRecordingListView::OnImportRecording

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/SLiveLinkHubRecordingListView.h, строка 188 · function

```
void SLiveLinkHubRecordingListView::OnImportRecording(const FAssetData & AssetData) const
```

Передаёт управление OnImportRecordingDelegate.Execute с аргументами AssetData. Сам вызов записан как отдельная инструкция.

AST · строки 188–191

```
190 Вызывает OnImportRecordingDelegate.Execute(AssetData)
```

<a id="sym-77218"></a>

## SLiveLinkHubRecordingListView::OnAssetAdded

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/SLiveLinkHubRecordingListView.h, строка 194 · function

```
void SLiveLinkHubRecordingListView::OnAssetAdded(const FAssetData & InAssetData)
```

AST · строки 194–207

```
196 Если (InAssetData.IsValid() && (InAssetData.AssetClassPath == ULiveLinkUAssetRecording::StaticClass()->GetClassPathName() || InAssetData.AssetClassPath == ULiveLinkRecording::StaticClass()->GetClassPathName()))
201   Если (!ShouldFilterAsset(InAssetData))
203     Записывает в bAssetsAvailableCached значение true
204     Вызывает RefreshAssetViewDelegate.ExecuteIfBound(true)
```

<a id="sym-77219"></a>

## SLiveLinkHubRecordingListView::OnAssetRemoved

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/SLiveLinkHubRecordingListView.h, строка 210 · function

```
void SLiveLinkHubRecordingListView::OnAssetRemoved(const FAssetData & InAssetData)
```

AST · строки 210–218

```
212 Если (InAssetData.IsValid() && (InAssetData.AssetClassPath == ULiveLinkUAssetRecording::StaticClass()->GetClassPathName() || InAssetData.AssetClassPath == ULiveLinkRecording::StaticClass()->GetClassPathName()))
216   Вызывает bAssetsAvailableCached.Reset()
```

<a id="sym-77220"></a>

## SLiveLinkHubRecordingListView::GetRecordingPickerVisibility

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/SLiveLinkHubRecordingListView.h, строка 221 · function

```
EVisibility SLiveLinkHubRecordingListView::GetRecordingPickerVisibility() const
```

AST · строки 221–241

```
224 Если (!bAssetsAvailableCached.IsSet())
226   Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>("AssetRegistry");
227   Объявляет — TArray<FAssetData> AssetDataArray;
228   Объявляет — FARFilter Filter = MakeAssetFilter();
229   Вызывает AssetRegistryModule.Get().GetAssets(MoveTemp(Filter), AssetDataArray)
232   Объявляет — const bool bHasValidAsset = AssetDataArray.ContainsByPredicate([this](const FAssetData& AssetData) { return !ShouldFilterAsset(AssetData); });
237   Записывает в bAssetsAvailableCached значение bHasValidAsset
240 Возвращает bAssetsAvailableCached.GetValue() ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-77221"></a>

## SLiveLinkHubRecordingListView::GetRecordingPickerVisibility::__anondd4eb70d0202

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/SLiveLinkHubRecordingListView.h, строка 233 · function

```
SLiveLinkHubRecordingListView::GetRecordingPickerVisibility::__anondd4eb70d0202(const FAssetData& AssetData)
```

Лямбда AST · строки 233–235

```
232 Захват лямбды — [this]
234 Возвращает !ShouldFilterAsset(AssetData)
```

<a id="sym-77222"></a>

## SLiveLinkHubRecordingListView::GetCustomColumns

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/SLiveLinkHubRecordingListView.h, строка 243 · function

```
TArray<FAssetViewCustomColumn> SLiveLinkHubRecordingListView::GetCustomColumns() const
```

AST · строки 243–313

```
245 Объявляет — TArray<FAssetViewCustomColumn> ReturnValue;
248 Объявляет — FAssetViewCustomColumn LastModifiedColumn;
249 Записывает в LastModifiedColumn.ColumnName значение FName(TEXT("LastModified"))
250 Записывает в LastModifiedColumn.DataType значение UObject::FAssetRegistryTag::TT_Chronological
251 Записывает в LastModifiedColumn.DisplayName значение LOCTEXT("LastModifiedName", "Last Modified")
252 Объявляет — auto GetFileTimeStamp = [](const FAssetData& AssetData) -> FDateTime { const FString PackagePath = AssetData.PackageName.ToString(); const FString FilePath = FPackageName::LongPackageNameToFilename(PackagePath, FPackageName::GetAssetPackageExtension()); const FDateTime TimeStamp = IFileManager::Get().GetTimeStamp(*FilePath); if (TimeStamp != FDateTime::MinValue()) { return TimeStamp; } // File may not exist on disk yet (e.g. newly created recording). Fall back to current time. return FDateTime::Now(); };
266 Записывает в LastModifiedColumn.OnGetColumnData значение FOnGetCustomAssetColumnData::CreateLambda( [GetFileTimeStamp](const FAssetData& AssetData, const FName& ColumnName) -> FString { return GetFileTimeStamp(AssetData).ToString(); })
271 Записывает в LastModifiedColumn.OnGetColumnDisplayText значение FOnGetCustomAssetColumnDisplayText::CreateLambda( [GetFileTimeStamp](const FAssetData& AssetData, const FName& ColumnName) -> FText { return FText::FromString(GetFileTimeStamp(AssetData).ToString(TEXT("%Y-%m-%d %H:%M"))); })
277 Вызывает ReturnValue.Add(LastModifiedColumn)
280 Объявляет — auto IsRecordingOutdated = [](const FAssetData& AssetData) -> bool { int32 AssetVersion; const bool bHasMetaTag = AssetData.GetTagValue(GET_MEMBER_NAME_CHECKED(ULiveLinkRecording, SavedRecordingVersion), AssetVersion); return !bHasMetaTag || AssetVersion < UE::LiveLinkHub::Private::RecordingVersions::Latest; };
287 Объявляет — auto ColumnStringReturningLambda = [](const FAssetData& AssetData, const FName& ColumnName) -> FString { int32 AssetVersion; const bool bHasMetaTag = AssetData.GetTagValue(GET_MEMBER_NAME_CHECKED(ULiveLinkRecording, SavedRecordingVersion), AssetVersion); if (!bHasMetaTag || AssetVersion < UE::LiveLinkHub::Private::RecordingVersions::Latest) { return TEXT("Outdated"); } return TEXT("Latest"); };
299 Объявляет — FAssetViewCustomColumn VersionColumn;
300 Записывает в VersionColumn.ColumnName значение GET_MEMBER_NAME_CHECKED(ULiveLinkRecording, SavedRecordingVersion)
301 Записывает в VersionColumn.DataType значение UObject::FAssetRegistryTag::TT_Alphabetical
302 Записывает в VersionColumn.DisplayName значение LOCTEXT("VersionName", "Version")
303 Записывает в VersionColumn.OnGetColumnData значение FOnGetCustomAssetColumnData::CreateLambda(ColumnStringReturningLambda)
304 Записывает в VersionColumn.OnGetColumnDisplayText значение FOnGetCustomAssetColumnDisplayText::CreateLambda( [ColumnStringReturningLambda](const FAssetData& AssetData, const FName& ColumnName) { return FText::FromString(ColumnStringReturningLambda(AssetData, ColumnName)); })
311 Вызывает ReturnValue.Add(VersionColumn)
312 Возвращает ReturnValue
```

<a id="sym-77223"></a>

## SLiveLinkHubRecordingListView::GetCustomColumns::__anondd4eb70d0302

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/SLiveLinkHubRecordingListView.h, строка 253 · function

```
FDateTime SLiveLinkHubRecordingListView::GetCustomColumns::__anondd4eb70d0302(const FAssetData& AssetData)
```

Лямбда AST · строки 253–264

```
252 Захват лямбды — []
254 Объявляет — const FString PackagePath = AssetData.PackageName.ToString();
255 Объявляет — const FString FilePath = FPackageName::LongPackageNameToFilename(PackagePath, FPackageName::GetAssetPackageExtension());
256 Объявляет — const FDateTime TimeStamp = IFileManager::Get().GetTimeStamp(*FilePath);
257 Если (TimeStamp != FDateTime::MinValue())
259   Возвращает TimeStamp
263 Возвращает FDateTime::Now()
```

<a id="sym-77224"></a>

## SLiveLinkHubRecordingListView::GetCustomColumns::__anondd4eb70d0402

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/SLiveLinkHubRecordingListView.h, строка 268 · function

```
FString SLiveLinkHubRecordingListView::GetCustomColumns::__anondd4eb70d0402(const FAssetData& AssetData, const FName& ColumnName)
```

Лямбда AST · строки 268–270

```
267 Захват лямбды — [GetFileTimeStamp]
269 Возвращает GetFileTimeStamp(AssetData).ToString()
```

<a id="sym-77225"></a>

## SLiveLinkHubRecordingListView::GetCustomColumns::__anondd4eb70d0502

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/SLiveLinkHubRecordingListView.h, строка 273 · function

```
FText SLiveLinkHubRecordingListView::GetCustomColumns::__anondd4eb70d0502(const FAssetData& AssetData, const FName& ColumnName)
```

Лямбда AST · строки 273–275

```
272 Захват лямбды — [GetFileTimeStamp]
274 Возвращает FText::FromString(GetFileTimeStamp(AssetData).ToString(TEXT("%Y-%m-%d %H:%M")))
```

<a id="sym-77226"></a>

## SLiveLinkHubRecordingListView::GetCustomColumns::__anondd4eb70d0602

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/SLiveLinkHubRecordingListView.h, строка 281 · function

```
bool SLiveLinkHubRecordingListView::GetCustomColumns::__anondd4eb70d0602(const FAssetData& AssetData)
```

Лямбда AST · строки 281–285

```
280 Захват лямбды — []
282 Объявляет — int32 AssetVersion;
283 Объявляет — const bool bHasMetaTag = AssetData.GetTagValue(GET_MEMBER_NAME_CHECKED(ULiveLinkRecording, SavedRecordingVersion), AssetVersion);
284 Возвращает !bHasMetaTag || AssetVersion < UE::LiveLinkHub::Private::RecordingVersions::Latest
```

<a id="sym-77227"></a>

## SLiveLinkHubRecordingListView::GetCustomColumns::__anondd4eb70d0702

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/SLiveLinkHubRecordingListView.h, строка 288 · function

```
FString SLiveLinkHubRecordingListView::GetCustomColumns::__anondd4eb70d0702(const FAssetData& AssetData, const FName& ColumnName)
```

Лямбда AST · строки 288–297

```
287 Захват лямбды — []
289 Объявляет — int32 AssetVersion;
290 Объявляет — const bool bHasMetaTag = AssetData.GetTagValue(GET_MEMBER_NAME_CHECKED(ULiveLinkRecording, SavedRecordingVersion), AssetVersion);
291 Если (!bHasMetaTag || AssetVersion < UE::LiveLinkHub::Private::RecordingVersions::Latest)
293   Возвращает TEXT("Outdated")
296 Возвращает TEXT("Latest")
```

<a id="sym-77228"></a>

## SLiveLinkHubRecordingListView::GetCustomColumns::__anondd4eb70d0802

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/SLiveLinkHubRecordingListView.h, строка 307 · function

```
SLiveLinkHubRecordingListView::GetCustomColumns::__anondd4eb70d0802(const FAssetData& AssetData, const FName& ColumnName)
```

Лямбда AST · строки 307–309

```
306 Захват лямбды — [ColumnStringReturningLambda]
308 Возвращает FText::FromString(ColumnStringReturningLambda(AssetData, ColumnName))
```

<a id="sym-77229"></a>

## SLiveLinkHubRecordingListView::CreateRecordingPicker

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/SLiveLinkHubRecordingListView.h, строка 316 · function

```
TSharedRef<SWidget> SLiveLinkHubRecordingListView::CreateRecordingPicker(TOptional<FAssetData> AssetData={})
```

Границы Ctags · строки 316–370

```
318 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
320 Объявляет — IContentBrowserSingleton& ContentBrowser = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser").Get();
322 Объявляет — FAssetPickerConfig AssetPickerConfig;
324 Записывает в AssetPickerConfig.CustomColumns значение GetCustomColumns()
325 Записывает в AssetPickerConfig.SelectionMode значение ESelectionMode::Single
326 Записывает в AssetPickerConfig.InitialAssetViewType значение EAssetViewType::Column
327 Записывает в AssetPickerConfig.bFocusSearchBoxWhenOpened значение true
328 Записывает в AssetPickerConfig.bAllowNullSelection значение false
329 Записывает в AssetPickerConfig.bShowBottomToolbar значение true
330 Записывает в AssetPickerConfig.bAutohideSearchBar значение false
331 Записывает в AssetPickerConfig.bAllowDragging значение false
332 Записывает в AssetPickerConfig.bCanShowClasses значение false
333 Записывает в AssetPickerConfig.bShowPathInColumnView значение false
334 Записывает в AssetPickerConfig.bShowTypeInColumnView значение false
335 Записывает в AssetPickerConfig.bSortByPathInColumnView значение false
336 Вызывает AssetPickerConfig.HiddenColumnNames.Add(TEXT("Path"))
337 Вызывает AssetPickerConfig.HiddenColumnNames.Add(TEXT("Class"))
338 Вызывает AssetPickerConfig.HiddenColumnNames.Add(TEXT("RevisionControl"))
339 Записывает в AssetPickerConfig.InitialThumbnailSize значение EThumbnailSize::Tiny
340 Записывает в AssetPickerConfig.AssetShowWarningText значение GetNoAssetsWarningText()
342 Записывает в AssetPickerConfig.bForceShowEngineContent значение true
343 Записывает в AssetPickerConfig.bForceShowPluginContent значение true
345 Записывает в AssetPickerConfig.Filter значение MakeAssetFilter()
346 Записывает в AssetPickerConfig.OnAssetDoubleClicked значение FOnAssetSelected::CreateRaw(this, &SLiveLinkHubRecordingListView::OnImportRecording)
347 Записывает в AssetPickerConfig.OnGetAssetContextMenu значение FOnGetAssetContextMenu::CreateRaw(this, &SLiveLinkHubRecordingListView::GetAssetContextMenu)
348 Записывает в AssetPickerConfig.OnShouldFilterAsset значение FOnShouldFilterAsset::CreateRaw(this, &SLiveLinkHubRecordingListView::ShouldFilterAsset)
349 Вызывает AssetPickerConfig.RefreshAssetViewDelegates.Add(&RefreshAssetViewDelegate)
351 Если (AssetData.IsSet())
353   Записывает в AssetPickerConfig.InitialAssetSelection значение *AssetData
358 Записывает в AssetPicker значение ContentBrowser.CreateAssetPicker(AssetPickerConfig)
359 Объявляет — TSharedRef<SWidget> PresetPicker = SNew(SBox) .VAlign(VAlign_Fill) .HAlign(HAlign_Fill) [ AssetPicker.ToSharedRef() ];
366 Вызывает MenuBuilder.AddWidget(PresetPicker, FText(), true, false)
369 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-77230"></a>

## SLiveLinkHubRecordingListView::MakeAssetFilter

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/SLiveLinkHubRecordingListView.h, строка 373 · function

```
FARFilter SLiveLinkHubRecordingListView::MakeAssetFilter() const
```

AST · строки 373–382

```
375 Объявляет — FARFilter Filter;
376 Вызывает Filter.ClassPaths.Add(ULiveLinkRecording::StaticClass()->GetClassPathName())
377 Записывает в Filter.bRecursiveClasses значение true
378 Записывает в Filter.bRecursivePaths значение true
380 Записывает в Filter.bIncludeOnlyOnDiskAssets значение true
381 Возвращает Filter
```

<a id="sym-77231"></a>

## SLiveLinkHubRecordingListView::ShouldFilterAsset

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/SLiveLinkHubRecordingListView.h, строка 385 · function

```
bool SLiveLinkHubRecordingListView::ShouldFilterAsset(const FAssetData & AssetData) const
```

AST · строки 385–390

```
387 Объявляет — const FString MountPoint = GetRecordingMountPoint();
388 Объявляет — const FString PackageFolder = FPackageName::GetLongPackagePath(AssetData.PackageName.ToString());
389 Возвращает PackageFolder != MountPoint
```

<a id="sym-77232"></a>

## SLiveLinkHubRecordingListView::GetAssetContextMenu

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/SLiveLinkHubRecordingListView.h, строка 392 · function

```
TSharedPtr<SWidget> SLiveLinkHubRecordingListView::GetAssetContextMenu(const TArray<FAssetData> & SelectedAssets)
```

AST · строки 392–616

```
394 Если (SelectedAssets.Num() <= 0)
396   Возвращает nullptr
399 Объявляет — const FAssetData& SelectedAsset = SelectedAssets[0];
401 Объявляет — TWeakObjectPtr<UObject> SelectedAssetObject = SelectedAssets[0].GetAsset();
402 Если (!SelectedAssetObject.IsValid())
404   Возвращает nullptr
407 Объявляет — FMenuBuilder MenuBuilder(true, MakeShared<FUICommandList>());
409 Вызывает MenuBuilder.BeginSection(TEXT("Recording"), LOCTEXT("RecordingSectionLabel", "Recording"))
411 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("RenameRecordingLabel", "Rename"), LOCTEXT("RenameRecordingTooltip", "Rename the recording"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "GenericCommands.Rename"), FUIAction( FExecuteAction::CreateLambda([SelectedAssetObject, this] () { if (SelectedAssetObject.IsValid()) { const FContentBrowserModule& ContentBrowserModule = FModuleManager::Get().LoadModuleChecked<FContentBrowserModule>(TEXT("ContentBrowser")); ContentBrowserModule.Get().ExecuteRename(AssetPicker); } }), FCanExecuteAction::CreateLambda([] () { return true; }) ) )
428 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("DeleteRecordingLabel", "Delete"), LOCTEXT("DeleteRecordingTooltip", "Delete the recording"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "GenericCommands.Delete"), FUIAction( FExecuteAction::CreateLambda([SelectedAssetObject, this]() { if (SelectedAssetObject.IsValid()) { IAssetRegistry& AssetRegistry = FModuleManager::LoadModuleChecked<FAssetRegistryModule>("AssetRegistry").Get(); TArray<FAssetData> Assets; AssetRegistry.GetAssetsByPackageName(*SelectedAssetObject->GetPackage()->GetPathName(), Assets); if (TSharedPtr<FLiveLinkHubPlaybackController> PlaybackController = FLiveLinkHub::Get()->GetPlaybackController()) { const TStrongObjectPtr<ULiveLinkRecording> PlaybackRecording = PlaybackController->GetRecording(); if (PlaybackRecording.Get() == SelectedAssetObject) { /** Delete asset upon ejection being completed. */ PlaybackController->Eject([Assets]() { ObjectTools::DeleteAssets(Assets, false); }); } else { ObjectTools::DeleteAssets(Assets, false); } } } }), FCanExecuteAction::CreateLambda([]() { return true; }) ) )
464 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("DuplicateRecordingLabel", "Duplicate"), LOCTEXT("DuplicateRecordingTooltip", "Duplicate the recording"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "GenericCommands.Duplicate"), FUIAction( FExecuteAction::CreateLambda([this, SelectedAssetObject] () { if (SelectedAssetObject.IsValid()) { IAssetTools& AssetTools = FModuleManager::GetModuleChecked<FAssetToolsModule>("AssetTools").Get(); FString TargetName; FString TargetPackageName; IAssetTools::Get().CreateUniqueAssetName(SelectedAssetObject->GetOutermost()->GetName(), TEXT("_Copy"), TargetPackageName, TargetName); // Duplicate the asset. UObject* NewAsset = AssetTools.DuplicateAsset(TargetName, FPackageName::GetLongPackagePath(TargetPackageName), SelectedAssetObject.Get()); FSavePackageArgs SavePackageArgs; SavePackageArgs.TopLevelFlags = RF_Public | RF_Standalone; SavePackageArgs.Error = GLog; // Save the package. const FString PackageFileName = FPackageName::LongPackageNameToFilename(TargetPackageName, FPackageName::GetAssetPackageExtension()); UPackage::SavePackage(NewAsset->GetPackage(), NewAsset, *PackageFileName, MoveTemp(SavePackageArgs)); // Unload the source recording data, as the bulk data would have been fully loaded to duplicate. const FLiveLinkHubModule& LiveLinkHubModule = FModuleManager::Get().GetModuleChecked<FLiveLinkHubModule>("LiveLinkHub"); const TStrongObjectPtr<ULiveLinkRecording> PlaybackRecording = LiveLinkHubModule.GetPlaybackController()->GetRecording(); if (PlaybackRecording.Get() != SelectedAssetObject) { CastChecked<ULiveLinkUAssetRecording>(SelectedAssetObject)->UnloadRecordingData(); } // There is no inherent way to update the selection of the asset picker, so instead we'll recreate one that is already selecting the new asset. BoxWidget->SetContent(CreateRecordingPicker(FAssetData{ NewAsset })); // It may take a few frames for the selection to fully update in the new picker, so give it ample time to do so before triggering the rename. GEditor->GetTimerManager()->SetTimer(TimerHandle, [this]() { if (TimerHandle.IsValid()) { if (const FContentBrowserModule* ContentBrowserModule = FModuleManager::Get().GetModulePtr<FContentBrowserModule>("ContentBrowser")) { ContentBrowserModule->Get().ExecuteRename(AssetPicker); } } }, 0.3f, false); } }), FCanExecuteAction::CreateLambda([] () { return true; }) ) )
519 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("OpenFileLocationLabel", "Open File Location..."), LOCTEXT("OpenFileLocationTooltip", "Open the folder containing this file"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.FolderOpen"), FUIAction( FExecuteAction::CreateLambda([SelectedAssetObject] () { if (SelectedAssetObject.IsValid()) { const FString PackageName = SelectedAssetObject->GetPathName(); const FString AssetFilePath = FPackageName::LongPackageNameToFilename(PackageName, FPackageName::GetAssetPackageExtension()); const FString AbsoluteFilePath = FPaths::ConvertRelativePathToFull(AssetFilePath); const FString AssetDirectory = FPaths::GetPath(AbsoluteFilePath); FPlatformProcess::ExploreFolder(*AssetDirectory); } }), FCanExecuteAction::CreateLambda([SelectedAssetObject] () { return SelectedAssetObject.IsValid(); }) ) )
541 Объявляет — int32 SavedRecordingVersion = 0;
542 Объявляет — const bool bHasRecordingValue = SelectedAsset.GetTagValue(GET_MEMBER_NAME_CHECKED(ULiveLinkRecording, SavedRecordingVersion), SavedRecordingVersion);
543 Если (!bHasRecordingValue || SavedRecordingVersion < UE::LiveLinkHub::Private::RecordingVersions::Latest)
545   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("UpgradeRecording", "Upgrade Recording"), LOCTEXT("UpgradeRecordingTooltip", "Loads the entire recording into memory, converts it to the latest version, and saves to a new file."), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Info"), FUIAction( FExecuteAction::CreateLambda([SelectedAssetObject] () { if (SelectedAssetObject.IsValid()) { const FLiveLinkHubModule& LiveLinkHubModule = FModuleManager::Get().GetModuleChecked<FLiveLinkHubModule>("LiveLinkHub"); LiveLinkHubModule.GetLiveLinkHub()->UpgradeAndSaveRecording(CastChecked<ULiveLinkUAssetRecording>(SelectedAssetObject.Get())); } }), FCanExecuteAction::CreateLambda([SelectedAssetObject] () { return SelectedAssetObject.IsValid(); }) ) )
562   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("UpgradeRecordingInPlace", "Upgrade Recording in place"), LOCTEXT("UpgradeRecordingInPlaceTooltip", "Loads the entire recording into memory, converts it to the latest version, and overwrites the recording with the updated version."), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Info"), FUIAction( FExecuteAction::CreateLambda([SelectedAssetObject, this]() { if (SelectedAssetObject.IsValid()) { if (TSharedPtr<FLiveLinkHubPlaybackController> PlaybackController = FLiveLinkHub::Get()->GetPlaybackController()) { const TStrongObjectPtr<ULiveLinkRecording> PlaybackRecording = PlaybackController->GetRecording(); if (PlaybackRecording.Get() == SelectedAssetObject) { /** Upgrade asset once it's ejection is complete. */ PlaybackController->Eject([SelectedAssetObject, this]() { constexpr bool bUpgradeInPlace = true; FLiveLinkHub::Get()->UpgradeAndSaveRecording(CastChecked<ULiveLinkUAssetRecording>(SelectedAssetObject.Get()), bUpgradeInPlace); RefreshAssetViewDelegate.ExecuteIfBound(true); }); } else { constexpr bool bUpgradeInPlace = true; FLiveLinkHub::Get()->UpgradeAndSaveRecording(CastChecked<ULiveLinkUAssetRecording>(SelectedAssetObject.Get()), bUpgradeInPlace); RefreshAssetViewDelegate.ExecuteIfBound(true); } } } }), FCanExecuteAction::CreateLambda([SelectedAssetObject]() { return SelectedAssetObject.IsValid(); }) ) )
597 Вызывает MenuBuilder.EndSection()
599 Вызывает MenuBuilder.BeginSection(TEXT("RecordingList"), LOCTEXT("RecordingListSectionLabel", "Recording List"))
601 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("RefreshRecordings", "Refresh Recordings"), LOCTEXT("RefreshRecordingsTooltip", "Rescan the directory list."), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Refresh"), FUIAction( FExecuteAction::CreateLambda([this] () { const FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>("AssetRegistry"); AssetRegistryModule.Get().ScanPathsSynchronous({ GetRecordingMountPoint() }, true); })) )
613 Вызывает MenuBuilder.EndSection()
615 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-77233"></a>

## SLiveLinkHubRecordingListView::GetAssetContextMenu::__anondd4eb70d0902

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/SLiveLinkHubRecordingListView.h, строка 417 · function

```
SLiveLinkHubRecordingListView::GetAssetContextMenu::__anondd4eb70d0902()
```

Лямбда AST · строки 417–423

```
416 Захват лямбды — [SelectedAssetObject, this]
418 Если (SelectedAssetObject.IsValid())
420   Объявляет — const FContentBrowserModule& ContentBrowserModule = FModuleManager::Get().LoadModuleChecked<FContentBrowserModule>(TEXT("ContentBrowser"));
421   Вызывает ContentBrowserModule.Get().ExecuteRename(AssetPicker)
```

<a id="sym-77234"></a>

## SLiveLinkHubRecordingListView::GetAssetContextMenu::__anondd4eb70d0a02

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/SLiveLinkHubRecordingListView.h, строка 424 · function

```
SLiveLinkHubRecordingListView::GetAssetContextMenu::__anondd4eb70d0a02()
```

Лямбда AST · строки 424–424

```
424 Захват лямбды — []
424 Возвращает true
```

<a id="sym-77235"></a>

## SLiveLinkHubRecordingListView::GetAssetContextMenu::__anondd4eb70d0b02

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/SLiveLinkHubRecordingListView.h, строка 434 · function

```
SLiveLinkHubRecordingListView::GetAssetContextMenu::__anondd4eb70d0b02()
```

Лямбда AST · строки 434–459

```
433 Захват лямбды — [SelectedAssetObject, this]
435 Если (SelectedAssetObject.IsValid())
437   Объявляет — IAssetRegistry& AssetRegistry = FModuleManager::LoadModuleChecked<FAssetRegistryModule>("AssetRegistry").Get();
439   Объявляет — TArray<FAssetData> Assets;
440   Вызывает AssetRegistry.GetAssetsByPackageName(*SelectedAssetObject->GetPackage()->GetPathName(), Assets)
442   Если (TSharedPtr<FLiveLinkHubPlaybackController> PlaybackController = FLiveLinkHub::Get()->GetPlaybackController())
444     Объявляет — const TStrongObjectPtr<ULiveLinkRecording> PlaybackRecording = PlaybackController->GetRecording();
445     Если (PlaybackRecording.Get() == SelectedAssetObject)
448       Вызывает PlaybackController->Eject([Assets]() { ObjectTools::DeleteAssets(Assets, false); })
453     Иначе
455       Вызывает ObjectTools::DeleteAssets(Assets, false)
```

<a id="sym-77236"></a>

## SLiveLinkHubRecordingListView::GetAssetContextMenu::__anondd4eb70d0b02::__anondd4eb70d0c02

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/SLiveLinkHubRecordingListView.h, строка 449 · function

```
SLiveLinkHubRecordingListView::GetAssetContextMenu::__anondd4eb70d0b02::__anondd4eb70d0c02()
```

Лямбда AST · строки 449–451

```
448 Захват лямбды — [Assets]
450 Вызывает ObjectTools::DeleteAssets(Assets, false)
```

<a id="sym-77237"></a>

## SLiveLinkHubRecordingListView::GetAssetContextMenu::__anondd4eb70d0d02

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/SLiveLinkHubRecordingListView.h, строка 460 · function

```
SLiveLinkHubRecordingListView::GetAssetContextMenu::__anondd4eb70d0d02()
```

Лямбда AST · строки 460–460

```
460 Захват лямбды — []
460 Возвращает true
```

<a id="sym-77238"></a>

## SLiveLinkHubRecordingListView::GetAssetContextMenu::__anondd4eb70d0e02

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/SLiveLinkHubRecordingListView.h, строка 470 · function

```
SLiveLinkHubRecordingListView::GetAssetContextMenu::__anondd4eb70d0e02()
```

Лямбда AST · строки 470–514

```
469 Захват лямбды — [this, SelectedAssetObject]
471 Если (SelectedAssetObject.IsValid())
473   Объявляет — IAssetTools& AssetTools = FModuleManager::GetModuleChecked<FAssetToolsModule>("AssetTools").Get();
475   Объявляет — FString TargetName;
476   Объявляет — FString TargetPackageName;
477   Вызывает IAssetTools::Get().CreateUniqueAssetName(SelectedAssetObject->GetOutermost()->GetName(), TEXT("_Copy"), TargetPackageName, TargetName)
480   Объявляет — UObject* NewAsset = AssetTools.DuplicateAsset(TargetName, FPackageName::GetLongPackagePath(TargetPackageName), SelectedAssetObject.Get());
481   Объявляет — FSavePackageArgs SavePackageArgs;
482   Записывает в SavePackageArgs.TopLevelFlags значение RF_Public | RF_Standalone
483   Записывает в SavePackageArgs.Error значение GLog
486   Объявляет — const FString PackageFileName = FPackageName::LongPackageNameToFilename(TargetPackageName, FPackageName::GetAssetPackageExtension());
487   Вызывает UPackage::SavePackage(NewAsset->GetPackage(), NewAsset, *PackageFileName, MoveTemp(SavePackageArgs))
490   Объявляет — const FLiveLinkHubModule& LiveLinkHubModule = FModuleManager::Get().GetModuleChecked<FLiveLinkHubModule>("LiveLinkHub");
491   Объявляет — const TStrongObjectPtr<ULiveLinkRecording> PlaybackRecording = LiveLinkHubModule.GetPlaybackController()->GetRecording();
492   Если (PlaybackRecording.Get() != SelectedAssetObject)
494     Вызывает CastChecked<ULiveLinkUAssetRecording>(SelectedAssetObject)->UnloadRecordingData()
498   Вызывает BoxWidget->SetContent(CreateRecordingPicker(FAssetData{ NewAsset }))
501   Вызывает GEditor->GetTimerManager()->SetTimer(TimerHandle, [this]() { if (TimerHandle.IsValid()) { if (const FContentBrowserModule* ContentBrowserModule = FModuleManager::Get().GetModulePtr<FContentBrowserModule>("ContentBrowser")) { ContentBrowserModule->Get().ExecuteRename(AssetPicker); } } }, 0.3f, false)
```

<a id="sym-77239"></a>

## SLiveLinkHubRecordingListView::GetAssetContextMenu::__anondd4eb70d0e02::__anondd4eb70d0f02

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/SLiveLinkHubRecordingListView.h, строка 502 · function

```
SLiveLinkHubRecordingListView::GetAssetContextMenu::__anondd4eb70d0e02::__anondd4eb70d0f02()
```

Лямбда AST · строки 502–510

```
501 Захват лямбды — [this]
503 Если (TimerHandle.IsValid())
505   Если (const FContentBrowserModule* ContentBrowserModule = FModuleManager::Get().GetModulePtr<FContentBrowserModule>("ContentBrowser"))
507     Вызывает ContentBrowserModule->Get().ExecuteRename(AssetPicker)
```

<a id="sym-77240"></a>

## SLiveLinkHubRecordingListView::GetAssetContextMenu::__anondd4eb70d1002

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/SLiveLinkHubRecordingListView.h, строка 515 · function

```
SLiveLinkHubRecordingListView::GetAssetContextMenu::__anondd4eb70d1002()
```

Лямбда AST · строки 515–515

```
515 Захват лямбды — []
515 Возвращает true
```

<a id="sym-77241"></a>

## SLiveLinkHubRecordingListView::GetAssetContextMenu::__anondd4eb70d1102

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/SLiveLinkHubRecordingListView.h, строка 525 · function

```
SLiveLinkHubRecordingListView::GetAssetContextMenu::__anondd4eb70d1102()
```

Лямбда AST · строки 525–535

```
524 Захват лямбды — [SelectedAssetObject]
526 Если (SelectedAssetObject.IsValid())
528   Объявляет — const FString PackageName = SelectedAssetObject->GetPathName();
529   Объявляет — const FString AssetFilePath = FPackageName::LongPackageNameToFilename(PackageName, FPackageName::GetAssetPackageExtension());
530   Объявляет — const FString AbsoluteFilePath = FPaths::ConvertRelativePathToFull(AssetFilePath);
531   Объявляет — const FString AssetDirectory = FPaths::GetPath(AbsoluteFilePath);
533   Вызывает FPlatformProcess::ExploreFolder(*AssetDirectory)
```

<a id="sym-77242"></a>

## SLiveLinkHubRecordingListView::GetAssetContextMenu::__anondd4eb70d1202

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/SLiveLinkHubRecordingListView.h, строка 536 · function

```
SLiveLinkHubRecordingListView::GetAssetContextMenu::__anondd4eb70d1202()
```

Лямбда AST · строки 536–536

```
536 Захват лямбды — [SelectedAssetObject]
536 Возвращает SelectedAssetObject.IsValid()
```

<a id="sym-77243"></a>

## SLiveLinkHubRecordingListView::GetAssetContextMenu::__anondd4eb70d1302

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/SLiveLinkHubRecordingListView.h, строка 551 · function

```
SLiveLinkHubRecordingListView::GetAssetContextMenu::__anondd4eb70d1302()
```

Лямбда AST · строки 551–557

```
550 Захват лямбды — [SelectedAssetObject]
552 Если (SelectedAssetObject.IsValid())
554   Объявляет — const FLiveLinkHubModule& LiveLinkHubModule = FModuleManager::Get().GetModuleChecked<FLiveLinkHubModule>("LiveLinkHub");
555   Вызывает LiveLinkHubModule.GetLiveLinkHub()->UpgradeAndSaveRecording(CastChecked<ULiveLinkUAssetRecording>(SelectedAssetObject.Get()))
```

<a id="sym-77244"></a>

## SLiveLinkHubRecordingListView::GetAssetContextMenu::__anondd4eb70d1402

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/SLiveLinkHubRecordingListView.h, строка 558 · function

```
SLiveLinkHubRecordingListView::GetAssetContextMenu::__anondd4eb70d1402()
```

Лямбда AST · строки 558–558

```
558 Захват лямбды — [SelectedAssetObject]
558 Возвращает SelectedAssetObject.IsValid()
```

<a id="sym-77245"></a>

## SLiveLinkHubRecordingListView::GetAssetContextMenu::__anondd4eb70d1502

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/SLiveLinkHubRecordingListView.h, строка 568 · function

```
SLiveLinkHubRecordingListView::GetAssetContextMenu::__anondd4eb70d1502()
```

Лямбда AST · строки 568–592

```
567 Захват лямбды — [SelectedAssetObject, this]
569 Если (SelectedAssetObject.IsValid())
571   Если (TSharedPtr<FLiveLinkHubPlaybackController> PlaybackController = FLiveLinkHub::Get()->GetPlaybackController())
573     Объявляет — const TStrongObjectPtr<ULiveLinkRecording> PlaybackRecording = PlaybackController->GetRecording();
574     Если (PlaybackRecording.Get() == SelectedAssetObject)
577       Вызывает PlaybackController->Eject([SelectedAssetObject, this]() { constexpr bool bUpgradeInPlace = true; FLiveLinkHub::Get()->UpgradeAndSaveRecording(CastChecked<ULiveLinkUAssetRecording>(SelectedAssetObject.Get()), bUpgradeInPlace); RefreshAssetViewDelegate.ExecuteIfBound(true); })
584     Иначе
586       Объявляет — constexpr bool bUpgradeInPlace = true;
587       Вызывает FLiveLinkHub::Get()->UpgradeAndSaveRecording(CastChecked<ULiveLinkUAssetRecording>(SelectedAssetObject.Get()), bUpgradeInPlace)
588       Вызывает RefreshAssetViewDelegate.ExecuteIfBound(true)
```

<a id="sym-77246"></a>

## SLiveLinkHubRecordingListView::GetAssetContextMenu::__anondd4eb70d1502::__anondd4eb70d1602

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/SLiveLinkHubRecordingListView.h, строка 578 · function

```
SLiveLinkHubRecordingListView::GetAssetContextMenu::__anondd4eb70d1502::__anondd4eb70d1602()
```

Лямбда AST · строки 578–582

```
577 Захват лямбды — [SelectedAssetObject, this]
579 Объявляет — constexpr bool bUpgradeInPlace = true;
580 Вызывает FLiveLinkHub::Get()->UpgradeAndSaveRecording(CastChecked<ULiveLinkUAssetRecording>(SelectedAssetObject.Get()), bUpgradeInPlace)
581 Вызывает RefreshAssetViewDelegate.ExecuteIfBound(true)
```

<a id="sym-77247"></a>

## SLiveLinkHubRecordingListView::GetAssetContextMenu::__anondd4eb70d1702

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/SLiveLinkHubRecordingListView.h, строка 593 · function

```
SLiveLinkHubRecordingListView::GetAssetContextMenu::__anondd4eb70d1702()
```

Лямбда AST · строки 593–593

```
593 Захват лямбды — [SelectedAssetObject]
593 Возвращает SelectedAssetObject.IsValid()
```

<a id="sym-77248"></a>

## SLiveLinkHubRecordingListView::GetAssetContextMenu::__anondd4eb70d1802

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/SLiveLinkHubRecordingListView.h, строка 607 · function

```
SLiveLinkHubRecordingListView::GetAssetContextMenu::__anondd4eb70d1802()
```

Лямбда AST · строки 607–610

```
606 Захват лямбды — [this]
608 Объявляет — const FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>("AssetRegistry");
609 Вызывает AssetRegistryModule.Get().ScanPathsSynchronous({ GetRecordingMountPoint() }, true)
```

<a id="sym-77249"></a>

## SLiveLinkHubRecordingListView::GetNoAssetsWarningText

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/SLiveLinkHubRecordingListView.h, строка 619 · function

```
FText SLiveLinkHubRecordingListView::GetNoAssetsWarningText()
```

Возвращает результат LOCTEXT с аргументами "NoRecordings_Warning", "No recordings found. Press Record to create a new recording.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 619–622

```
621 Возвращает LOCTEXT("NoRecordings_Warning", "No recordings found. Press Record to create a new recording.")
```

<a id="sym-77250"></a>

## SLiveLinkHubRecordingListView::GetRecordingMountPoint

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/SLiveLinkHubRecordingListView.h, строка 625 · function

```
FString SLiveLinkHubRecordingListView::GetRecordingMountPoint() const
```

AST · строки 625–642

```
627 Объявляет — const FLiveLinkHubModule& HubModule = FModuleManager::Get().GetModuleChecked<FLiveLinkHubModule>("LiveLinkHub");
628 Если (TSharedPtr<ILiveLinkHubSessionManager> SessionManager = HubModule.GetSessionManager())
630   Если (TSharedPtr<ILiveLinkHubSession> Session = SessionManager->GetCurrentSession())
632     Если (ULiveLinkHubSessionData* SessionData = Cast<ULiveLinkHubSessionData>(Session->GetSessionData()))
634       Если (SessionData->bUseCustomRecordingDirectory && !SessionData->CustomRecordingMountPoint.IsEmpty())
636         Возвращает SessionData->CustomRecordingMountPoint
641 Возвращает TEXT("/Game")
```

<a id="sym-77251"></a>

## SLiveLinkHubRecordingListView::GetCustomRecordingDirectory

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/SLiveLinkHubRecordingListView.h, строка 649 · function

```
FString SLiveLinkHubRecordingListView::GetCustomRecordingDirectory() const
```

AST · строки 649–666

```
651 Объявляет — const FLiveLinkHubModule& HubModule = FModuleManager::Get().GetModuleChecked<FLiveLinkHubModule>("LiveLinkHub");
652 Если (TSharedPtr<ILiveLinkHubSessionManager> SessionManager = HubModule.GetSessionManager())
654   Если (TSharedPtr<ILiveLinkHubSession> Session = SessionManager->GetCurrentSession())
656     Если (ULiveLinkHubSessionData* SessionData = Cast<ULiveLinkHubSessionData>(Session->GetSessionData()))
658       Если (SessionData->bUseCustomRecordingDirectory && !SessionData->CustomRecordingDirectory.IsEmpty())
660         Возвращает FPaths::ConvertRelativePathToFull(SessionData->CustomRecordingDirectory)
665 Возвращает FString()
```

<a id="sym-77252"></a>

## SLiveLinkHubRecordingListView::GetCurrentRecordingPath

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/SLiveLinkHubRecordingListView.h, строка 669 · function

```
FText SLiveLinkHubRecordingListView::GetCurrentRecordingPath() const
```

AST · строки 669–679

```
671 Объявляет — const FString CustomDirectory = GetCustomRecordingDirectory();
672 Если (!CustomDirectory.IsEmpty())
674   Возвращает FText::FromString(CustomDirectory)
678 Возвращает FText::FromString(FPaths::ConvertRelativePathToFull(FPaths::ProjectContentDir()))
```

<a id="sym-77253"></a>

## SLiveLinkHubRecordingListView::IsCustomFolderActive

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/SLiveLinkHubRecordingListView.h, строка 682 · function

```
bool SLiveLinkHubRecordingListView::IsCustomFolderActive() const
```

AST · строки 682–685

```
684 Возвращает !GetCustomRecordingDirectory().IsEmpty()
```

<a id="sym-77254"></a>

## SLiveLinkHubRecordingListView::CanChangeMountPoint

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/SLiveLinkHubRecordingListView.h, строка 688 · function

```
bool SLiveLinkHubRecordingListView::CanChangeMountPoint() const
```

AST · строки 688–706

```
690 Объявляет — const FLiveLinkHubModule& HubModule = FModuleManager::Get().GetModuleChecked<FLiveLinkHubModule>("LiveLinkHub");
691 Если (TSharedPtr<FLiveLinkHubPlaybackController> PlaybackController = HubModule.GetPlaybackController())
693   Если (PlaybackController->IsInPlayback())
695     Возвращает false
698 Если (TSharedPtr<FLiveLinkHubRecordingController> RecordingController = HubModule.GetRecordingController())
700   Если (RecordingController->IsRecording())
702     Возвращает false
705 Возвращает true
```

<a id="sym-77255"></a>

## SLiveLinkHubRecordingListView::CanResetMountPoint

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/SLiveLinkHubRecordingListView.h, строка 709 · function

```
bool SLiveLinkHubRecordingListView::CanResetMountPoint() const
```

AST · строки 709–712

```
711 Возвращает IsCustomFolderActive() && CanChangeMountPoint()
```

<a id="sym-77256"></a>

## SLiveLinkHubRecordingListView::OnChooseRecordingFolder

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/SLiveLinkHubRecordingListView.h, строка 715 · function

```
FReply SLiveLinkHubRecordingListView::OnChooseRecordingFolder()
```

AST · строки 715–766

```
717 Объявляет — IDesktopPlatform* DesktopPlatform = FDesktopPlatformModule::Get();
718 Если (!DesktopPlatform)
720   Возвращает FReply::Handled()
723 Объявляет — FString SelectedFolder;
724 Объявляет — const void* ParentWindowHandle = FSlateApplication::Get().FindBestParentWindowHandleForDialogs(nullptr);
725 Если (DesktopPlatform->OpenDirectoryDialog(ParentWindowHandle, TEXT("Choose Recording Folder"), FPaths::ProjectContentDir(), SelectedFolder))
727   Объявляет — const FLiveLinkHubModule& HubModule = FModuleManager::Get().GetModuleChecked<FLiveLinkHubModule>("LiveLinkHub");
728   Если (FLiveLinkHubRecordingMountManager* MountManager = HubModule.GetRecordingMountManager())
730     Объявляет — FString OutMountPoint;
731     Объявляет — FText ErrorText;
732     Если (MountManager->MountCustomDirectory(SelectedFolder, OutMountPoint, ErrorText))
735       Если (TSharedPtr<ILiveLinkHubSessionManager> SessionManager = HubModule.GetSessionManager())
737         Если (TSharedPtr<ILiveLinkHubSession> Session = SessionManager->GetCurrentSession())
739           Если (ULiveLinkHubSessionData* SessionData = Cast<ULiveLinkHubSessionData>(Session->GetSessionData()))
741             Записывает в SessionData->bUseCustomRecordingDirectory значение true
742             Записывает в SessionData->CustomRecordingDirectory значение SelectedFolder
743             Записывает в SessionData->CustomRecordingMountPoint значение OutMountPoint
749       Объявляет — IAssetRegistry& AssetRegistry = FModuleManager::LoadModuleChecked<FAssetRegistryModule>("AssetRegistry").Get();
750       Вызывает AssetRegistry.ScanPathsSynchronous({ OutMountPoint }, true)
753       Вызывает RefreshAssetViewDelegate.ExecuteIfBound(true)
756       Вызывает bAssetsAvailableCached.Reset()
758     Иначе
760       Вызывает UE_LOGF(LogLiveLinkHub, Warning, "Failed to mount custom recording directory: %ls", *ErrorText.ToString())
765 Возвращает FReply::Handled()
```

<a id="sym-77257"></a>

## SLiveLinkHubRecordingListView::OnResetRecordingFolder

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/SLiveLinkHubRecordingListView.h, строка 769 · function

```
FReply SLiveLinkHubRecordingListView::OnResetRecordingFolder()
```

AST · строки 769–808

```
771 Объявляет — const FLiveLinkHubModule& HubModule = FModuleManager::Get().GetModuleChecked<FLiveLinkHubModule>("LiveLinkHub");
772 Если (FLiveLinkHubRecordingMountManager* MountManager = HubModule.GetRecordingMountManager())
774   Объявляет — FText ErrorText;
775   Если (MountManager->UnmountCustomDirectory(ErrorText))
778     Если (TSharedPtr<ILiveLinkHubSessionManager> SessionManager = HubModule.GetSessionManager())
780       Если (TSharedPtr<ILiveLinkHubSession> Session = SessionManager->GetCurrentSession())
782         Если (ULiveLinkHubSessionData* SessionData = Cast<ULiveLinkHubSessionData>(Session->GetSessionData()))
784           Записывает в SessionData->bUseCustomRecordingDirectory значение false
785           Вызывает SessionData->CustomRecordingDirectory.Empty()
786           Вызывает SessionData->CustomRecordingMountPoint.Empty()
792     Объявляет — IAssetRegistry& AssetRegistry = FModuleManager::LoadModuleChecked<FAssetRegistryModule>("AssetRegistry").Get();
793     Вызывает AssetRegistry.ScanPathsSynchronous({ TEXT("/Game") }, true)
796     Вызывает RefreshAssetViewDelegate.ExecuteIfBound(true)
799     Вызывает bAssetsAvailableCached.Reset()
801   Иначе
803     Вызывает UE_LOGF(LogLiveLinkHub, Warning, "Failed to unmount custom recording directory: %ls", *ErrorText.ToString())
807 Возвращает FReply::Handled()
```

<a id="sym-77258"></a>

## SLiveLinkHubRecordingListView::OnOpenRecordingsFolder

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/SLiveLinkHubRecordingListView.h, строка 811 · function

```
FReply SLiveLinkHubRecordingListView::OnOpenRecordingsFolder()
```

AST · строки 811–823

```
813 Объявляет — const FString CustomDirectory = GetCustomRecordingDirectory();
814 Если (!CustomDirectory.IsEmpty())
816   Вызывает FPlatformProcess::ExploreFolder(*CustomDirectory)
817   Возвращает FReply::Handled()
821 Вызывает FPlatformProcess::ExploreFolder(*FPaths::ConvertRelativePathToFull(FPaths::ProjectContentDir()))
822 Возвращает FReply::Handled()
```

<a id="sym-77259"></a>

## SLiveLinkHubRecordingListView::OnRefreshRecordings

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/SLiveLinkHubRecordingListView.h, строка 826 · function

```
FReply SLiveLinkHubRecordingListView::OnRefreshRecordings()
```

AST · строки 826–833

```
828 Объявляет — const FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>("AssetRegistry");
829 Вызывает AssetRegistryModule.Get().ScanPathsSynchronous({ GetRecordingMountPoint() }, true)
830 Вызывает RefreshAssetViewDelegate.ExecuteIfBound(true)
831 Вызывает bAssetsAvailableCached.Reset()
832 Возвращает FReply::Handled()
```

<a id="sym-77260"></a>

## SLiveLinkHubRecordingView::DECLARE_DELEGATE_RetVal

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/SLiveLinkHubRecordingView.h, строка 30 · prototype

```
SLiveLinkHubRecordingView::DECLARE_DELEGATE_RetVal(bool,FSimplePredicate)
```

Явное объявление · строки 30–30

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FSimplePredicate). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-77261"></a>

## SLiveLinkHubRecordingView::SLATE_BEGIN_ARGS

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/SLiveLinkHubRecordingView.h, строка 32 · function

```
SLiveLinkHubRecordingView::SLATE_BEGIN_ARGS(SLiveLinkHubRecordingView)
```

AST · строки 32–32

```
32 Пустое тело функции.
```

<a id="sym-77262"></a>

## SLiveLinkHubRecordingView::SLATE_EVENT

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/SLiveLinkHubRecordingView.h, строка 33 · function

```
SLiveLinkHubRecordingView::SLATE_EVENT(FSimplePredicate,CanRecord)
```

Границы Ctags · строки 33–77

```
45 Записывает в CanRecordDelegate значение InArgs._CanRecord
46 Записывает в IsRecordingDelegate значение InArgs._IsRecording
47 Записывает в OnStartRecordingDelegate значение InArgs._OnStartRecording
48 Записывает в OnStopRecordingDelegate значение InArgs._OnStopRecording
50 Операция — ChildSlot [ SNew(SButton) .OnClicked(this, &SLiveLinkHubRecordingView::OnClickRecordButton) .IsEnabled(this, &SLiveLinkHubRecordingView::CanRecord) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Animation.Record")) .ColorAndOpacity(FSlateColor::UseForeground()) ] + SHorizontalBox::Slot() .Padding(FMargin(3, 0, 0, 0)) .VAlign(VAlign_Center) .AutoWidth() [ SNew(STextBlock) .Text(TAttribute<FText>::CreateSP(this, &SLiveLinkHubRecordingView::GetRecordingText)) .TextStyle(FAppStyle::Get(), "NormalText") ] ] ]
```

<a id="sym-77263"></a>

## SLiveLinkHubRecordingView::GetRecordingText

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/SLiveLinkHubRecordingView.h, строка 80 · function

```
FText SLiveLinkHubRecordingView::GetRecordingText() const
```

AST · строки 80–85

```
82 Объявляет — static FText RecordText = LOCTEXT("RecordButtonLabel", "Record");
83 Объявляет — static FText RecordingText = LOCTEXT("RecordButtonRecordingLabel", "Recording...");
84 Возвращает IsRecordingDelegate.Execute() ? RecordingText : RecordText
```

<a id="sym-77264"></a>

## SLiveLinkHubRecordingView::OnClickRecordButton

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/SLiveLinkHubRecordingView.h, строка 88 · function

```
FReply SLiveLinkHubRecordingView::OnClickRecordButton()
```

AST · строки 88–100

```
90 Если (IsRecordingDelegate.Execute())
92   Вызывает OnStopRecordingDelegate.Execute()
94 Иначе
96   Вызывает OnStartRecordingDelegate.Execute()
99 Возвращает FReply::Handled()
```

<a id="sym-77265"></a>

## SLiveLinkHubRecordingView::IsRecording

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/SLiveLinkHubRecordingView.h, строка 103 · function

```
bool SLiveLinkHubRecordingView::IsRecording() const
```

Возвращает результат IsRecordingDelegate.Execute без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 103–106

```
105 Возвращает IsRecordingDelegate.Execute()
```

<a id="sym-77266"></a>

## SLiveLinkHubRecordingView::CanRecord

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Recording/SLiveLinkHubRecordingView.h, строка 108 · function

```
bool SLiveLinkHubRecordingView::CanRecord() const
```

Возвращает результат CanRecordDelegate.Execute без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 108–111

```
110 Возвращает CanRecordDelegate.Execute()
```

<a id="sym-77267"></a>

## FLiveLinkHubAutosaveHandler::FLiveLinkHubAutosaveHandler

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Session/LiveLinkHubAutosaveHandler.h, строка 19 · function

```
FLiveLinkHubAutosaveHandler::FLiveLinkHubAutosaveHandler()
```

AST · строки 19–25

```
21 Вызывает FCoreDelegates::GetApplicationWillTerminateDelegate().AddRaw(this, &FLiveLinkHubAutosaveHandler::OnApplicationWillTerminate)
22 Вызывает FCoreDelegates::OnBeginFrame.AddRaw(this, &FLiveLinkHubAutosaveHandler::OnBeginFrame_GameThread)
23 Вызывает FLiveLinkHub::Get()->GetSessionManager()->OnActiveSessionChanged().AddRaw(this, &FLiveLinkHubAutosaveHandler::OnActiveSessionChanged)
24 Вызывает FLiveLinkHub::Get()->GetSessionManager()->OnSessionSaved().AddRaw(this, &FLiveLinkHubAutosaveHandler::Autosave)
```

<a id="sym-77268"></a>

## FLiveLinkHubAutosaveHandler::~FLiveLinkHubAutosaveHandler

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Session/LiveLinkHubAutosaveHandler.h, строка 27 · function

```
FLiveLinkHubAutosaveHandler::~FLiveLinkHubAutosaveHandler()
```

AST · строки 27–37

```
29 Если (TSharedPtr<FLiveLinkHub> LiveLinkHub = FLiveLinkHub::Get())
31   Вызывает LiveLinkHub->GetSessionManager()->OnSessionSaved().RemoveAll(this)
32   Вызывает LiveLinkHub->GetSessionManager()->OnActiveSessionChanged().RemoveAll(this)
35 Вызывает FCoreDelegates::OnBeginFrame.RemoveAll(this)
36 Вызывает FCoreDelegates::GetApplicationWillTerminateDelegate().RemoveAll(this)
```

<a id="sym-77269"></a>

## FLiveLinkHubAutosaveHandler::Autosave

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Session/LiveLinkHubAutosaveHandler.h, строка 40 · function

```
void FLiveLinkHubAutosaveHandler::Autosave()
```

AST · строки 40–76

```
42 Если (TSharedPtr<FLiveLinkHub> Hub = FLiveLinkHub::Get())
44   Если (Hub->IsInPlayback())
47     Завершает вызов без значения
50   Объявляет — const FString PreviousFilePath = FPaths::Combine(AutosaveDirectory, FileName);
52   Записывает в FileName значение FDateTime::Now().ToString() + AutosaveFileExtension
54   Вызывает UE_LOGF(LogLiveLinkHub, Log, "Performing autosave to file %ls", *FileName)
55   Объявляет — FString SavePath = FPaths::Combine(FPlatformProcess::UserSettingsDir(), *FApp::GetEpicProductIdentifier(), TEXT("LiveLinkHub"), TEXT("Autosaves"), FileName);
57   Если (TSharedPtr<ILiveLinkHubSessionManager> SessionManager = Hub->GetSessionManager())
59     Вызывает SessionManager->SaveCurrentSession(SavePath)
63   Вызывает FPlatformFileManager::Get().GetPlatformFile().DeleteFile(*PreviousFilePath)
65   Записывает в LastAutosaveTimestamp значение FPlatformTime::Seconds()
67   Объявляет — TArray<FLiveLinkHubSessionFile> Autosaves = GetAutosaveFiles();
68   Если (Autosaves.Num() > GetDefault<ULiveLinkHubSettings>()->NumberOfAutosaveFilesToRetain && GetDefault<ULiveLinkHubSettings>()->NumberOfAutosaveFilesToRetain > 0)
70     Объявляет — FLiveLinkHubSessionFile* File = Algo::MinElementBy(Autosaves, &FLiveLinkHubSessionFile::LastModificationDate);
72     Вызывает UE_LOGF(LogLiveLinkHub, Log, "Reached max number of autosave files. Deleting autosave %ls", *File->FileName)
73     Вызывает FPlatformFileManager::Get().GetPlatformFile().DeleteFile(*File->FilePath)
```

<a id="sym-77270"></a>

## FLiveLinkHubAutosaveHandler::RestoreAutosave

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Session/LiveLinkHubAutosaveHandler.h, строка 79 · function

```
void FLiveLinkHubAutosaveHandler::RestoreAutosave(const FString & File)
```

AST · строки 79–82

```
81 Вызывает FLiveLinkHub::Get()->GetSessionManager()->RestoreSession(File)
```

<a id="sym-77271"></a>

## FLiveLinkHubAutosaveHandler::GetAutosaveFiles

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Session/LiveLinkHubAutosaveHandler.h, строка 85 · function

```
TArray<FLiveLinkHubSessionFile> FLiveLinkHubAutosaveHandler::GetAutosaveFiles() const
```

AST · строки 85–97

```
87 Объявляет — TArray<FString> Files;
88 Вызывает IFileManager::Get().FindFiles(Files, *AutosaveDirectory, *AutosaveFileExtension)
90 Объявляет — TArray<FLiveLinkHubSessionFile> Autosaves;
91 Вызывает Autosaves.Reserve(Files.Num())
92 Вызывает Algo::Transform(Files, Autosaves, [this](const FString& InFile) { return FLiveLinkHubSessionFile{ FPaths::Combine(AutosaveDirectory, InFile) }; })
93 Вызывает Algo::SortBy(Autosaves, &FLiveLinkHubSessionFile::LastModificationDate)
94 Вызывает Algo::Reverse(Autosaves)
96 Возвращает Autosaves
```

<a id="sym-77272"></a>

## FLiveLinkHubAutosaveHandler::GetAutosaveFiles::__anonf59a8a130102

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Session/LiveLinkHubAutosaveHandler.h, строка 92 · function

```
FLiveLinkHubAutosaveHandler::GetAutosaveFiles::__anonf59a8a130102(const FString& InFile)
```

Лямбда AST · строки 92–92

```
92 Захват лямбды — [this]
92 Возвращает FLiveLinkHubSessionFile{ FPaths::Combine(AutosaveDirectory, InFile) }
```

<a id="sym-77273"></a>

## FLiveLinkHubAutosaveHandler::AttemptAutosave

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Session/LiveLinkHubAutosaveHandler.h, строка 101 · function

```
void FLiveLinkHubAutosaveHandler::AttemptAutosave()
```

AST · строки 101–110

```
104 Объявляет — const double CurrentTime = FPlatformTime::Seconds();
106 Если (CurrentTime - LastAutosaveTimestamp > GetDefault<ULiveLinkHubSettings>()->MinutesBetweenAutosave * 60)
108   Вызывает Autosave()
```

<a id="sym-77274"></a>

## FLiveLinkHubAutosaveHandler::OnActiveSessionChanged

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Session/LiveLinkHubAutosaveHandler.h, строка 113 · function

```
void FLiveLinkHubAutosaveHandler::OnActiveSessionChanged(const TSharedRef<ILiveLinkHubSession> &)
```

Передаёт управление Autosave без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 113–116

```
115 Вызывает Autosave()
```

<a id="sym-77275"></a>

## FLiveLinkHubAutosaveHandler::OnBeginFrame_GameThread

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Session/LiveLinkHubAutosaveHandler.h, строка 119 · function

```
void FLiveLinkHubAutosaveHandler::OnBeginFrame_GameThread()
```

Передаёт управление AttemptAutosave без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 119–122

```
121 Вызывает AttemptAutosave()
```

<a id="sym-77276"></a>

## FLiveLinkHubAutosaveHandler::OnApplicationWillTerminate

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Session/LiveLinkHubAutosaveHandler.h, строка 125 · function

```
void FLiveLinkHubAutosaveHandler::OnApplicationWillTerminate()
```

Передаёт управление Autosave без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 125–128

```
127 Вызывает Autosave()
```

<a id="sym-77277"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Session/LiveLinkHubSession.h, строка 28 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnClientAddedToSession,FLiveLinkHubClientId)
```

Явное объявление · строки 28–28

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnClientAddedToSession,FLiveLinkHubClientId). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-77278"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Session/LiveLinkHubSession.h, строка 29 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnClientRemovedFromSession,FLiveLinkHubClientId)
```

Явное объявление · строки 29–29

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnClientRemovedFromSession,FLiveLinkHubClientId). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-77279"></a>

## FLiveLinkHubSessionFile::FLiveLinkHubSessionFile

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Session/LiveLinkHubSession.h, строка 43 · function

```
FLiveLinkHubSessionFile::FLiveLinkHubSessionFile(const FString & InFile)
```

AST · строки 43–50

```
44 Инициализирует — : FileName(FPaths::GetBaseFilename(InFile)) , FilePath(InFile) , LastModificationDate(IFileManager::Get().GetTimeStamp(*InFile))
49 Записывает в bWasAutosaved значение FPaths::GetExtension(InFile) == TEXT("autosave")
```

<a id="sym-77280"></a>

## ILiveLinkHubSession::~ILiveLinkHubSession

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Session/LiveLinkHubSession.h, строка 59 · prototype

```
ILiveLinkHubSession::~ILiveLinkHubSession()
```

Явное объявление · строки 59–59

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-77281"></a>

## ILiveLinkHubSession::AddClient

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Session/LiveLinkHubSession.h, строка 62 · prototype

```
void ILiveLinkHubSession::AddClient(const FLiveLinkHubClientId & Client)
```

Явное объявление · строки 62–62

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-77282"></a>

## ILiveLinkHubSession::RemoveClient

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Session/LiveLinkHubSession.h, строка 65 · prototype

```
void ILiveLinkHubSession::RemoveClient(const FLiveLinkHubClientId & Client)
```

Явное объявление · строки 65–65

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-77283"></a>

## ILiveLinkHubSession::RemoveAllClients

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Session/LiveLinkHubSession.h, строка 68 · prototype

```
void ILiveLinkHubSession::RemoveAllClients()
```

Явное объявление · строки 68–68

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-77284"></a>

## ILiveLinkHubSession::IsClientInSession

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Session/LiveLinkHubSession.h, строка 71 · prototype

```
bool ILiveLinkHubSession::IsClientInSession(const FLiveLinkHubClientId & Client) const
```

Явное объявление · строки 71–71

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-77285"></a>

## ILiveLinkHubSession::GetSessionClients

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Session/LiveLinkHubSession.h, строка 74 · prototype

```
TArray<FLiveLinkHubClientId> ILiveLinkHubSession::GetSessionClients() const
```

Явное объявление · строки 74–74

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-77286"></a>

## ILiveLinkHubSession::GetTopologyMode

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Session/LiveLinkHubSession.h, строка 77 · prototype

```
ELiveLinkTopologyMode ILiveLinkHubSession::GetTopologyMode() const
```

Явное объявление · строки 77–77

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-77287"></a>

## ILiveLinkHubSession::SetTopologyMode

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Session/LiveLinkHubSession.h, строка 80 · prototype

```
void ILiveLinkHubSession::SetTopologyMode(ELiveLinkTopologyMode Mode)
```

Явное объявление · строки 80–80

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-77288"></a>

## ILiveLinkHubSession::ShouldTransmitToClient

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Session/LiveLinkHubSession.h, строка 83 · prototype

```
bool ILiveLinkHubSession::ShouldTransmitToClient(const FLiveLinkHubClientId & Client,FLiveLinkSubjectName Subject=FLiveLinkSubjectName{}) const
```

Явное объявление · строки 83–83

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-77289"></a>

## ILiveLinkHubSession::GetSessionData

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Session/LiveLinkHubSession.h, строка 86 · prototype

```
ULiveLinkHubSessionData * ILiveLinkHubSession::GetSessionData() const
```

Явное объявление · строки 86–86

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-77290"></a>

## FLiveLinkHubSession::FLiveLinkHubSession

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Session/LiveLinkHubSession.h, строка 92 · function

```
FLiveLinkHubSession::FLiveLinkHubSession(FOnClientAddedToSession & OnClientAddedToSession,FOnClientRemovedFromSession & OnClientRemovedFromSession)
```

AST · строки 92–97

```
93 Инициализирует — : OnClientAddedToSessionDelegate(OnClientAddedToSession) , OnClientRemovedFromSessionDelegate(OnClientRemovedFromSession)
96 Записывает в SessionData значение TStrongObjectPtr<ULiveLinkHubSessionData>(NewObject<ULiveLinkHubSessionData>(GetTransientPackage()))
```

<a id="sym-77291"></a>

## FLiveLinkHubSession::FLiveLinkHubSession

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Session/LiveLinkHubSession.h, строка 99 · function

```
FLiveLinkHubSession::FLiveLinkHubSession(ULiveLinkHubSessionData * InSessionData,FOnClientAddedToSession & OnClientAddedToSession,FOnClientRemovedFromSession & OnClientRemovedFromSession)
```

AST · строки 99–104

```
100 Инициализирует — : OnClientAddedToSessionDelegate(OnClientAddedToSession) , OnClientRemovedFromSessionDelegate(OnClientRemovedFromSession)
103 Записывает в SessionData значение TStrongObjectPtr<ULiveLinkHubSessionData>(InSessionData)
```

<a id="sym-77292"></a>

## FLiveLinkHubSession::GetSessionClients

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Session/LiveLinkHubSession.h, строка 106 · function

```
TArray<FLiveLinkHubClientId> FLiveLinkHubSession::GetSessionClients() const
```

AST · строки 106–110

```
108 Объявляет — FReadScopeLock Locker(SessionDataLock);
109 Возвращает CachedSessionClients.Array()
```

<a id="sym-77293"></a>

## FLiveLinkHubSession::AddClient

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Session/LiveLinkHubSession.h, строка 112 · function

```
void FLiveLinkHubSession::AddClient(const FLiveLinkHubClientId & Client)
```

AST · строки 112–140

```
114 Вызывает check(IsInGameThread())
117 Если (TSharedPtr<FLiveLinkHubProvider> LiveLinkProvider = FModuleManager::Get().GetModuleChecked<FLiveLinkHubModule>("LiveLinkHub").GetLiveLinkProvider())
119   Если (TOptional<FLiveLinkHubUEClientInfo> ClientInfo = LiveLinkProvider->GetClientInfo(Client))
121     Объявляет — FWriteScopeLock Locker(SessionDataLock);
122     Вызывает CachedSessionClients.Add(Client)
125   Объявляет — const ULiveLinkHubTimeAndSyncSettings* Settings = GetDefault<ULiveLinkHubTimeAndSyncSettings>();
127   Если (Settings->bUseLiveLinkHubAsTimecodeSource)
129     Вызывает LiveLinkProvider->UpdateTimecodeSettings(UE::LiveLinkHubTimingUtils::Private::GetTimecodeSettingsFromActiveProfile(), Client)
132   Если (Settings->bUseLiveLinkHubAsCustomTimeStepSource)
134     Вызывает LiveLinkProvider->UpdateCustomTimeStepSettings(UE::LiveLinkHubTimingUtils::Private::GetCustomTimeStepSettingsFromActiveProfile(), Client)
139 Вызывает OnClientAddedToSessionDelegate.Broadcast(Client)
```

<a id="sym-77294"></a>

## FLiveLinkHubSession::RemoveClient

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Session/LiveLinkHubSession.h, строка 142 · function

```
void FLiveLinkHubSession::RemoveClient(const FLiveLinkHubClientId & Client)
```

AST · строки 142–159

```
144 Вызывает check(IsInGameThread())
146 Если (TSharedPtr<FLiveLinkHubProvider> LiveLinkProvider = FModuleManager::Get().GetModuleChecked<FLiveLinkHubModule>("LiveLinkHub").GetLiveLinkProvider())
148   Вызывает LiveLinkProvider->ResetTimecodeSettings(Client)
149   Вызывает LiveLinkProvider->ResetCustomTimeStepSettings(Client)
150   Вызывает LiveLinkProvider->DisconnectClient(Client)
154 Объявляет — FWriteScopeLock Locker(SessionDataLock);
155 Вызывает CachedSessionClients.Remove(Client)
158 Вызывает OnClientRemovedFromSessionDelegate.Broadcast(Client)
```

<a id="sym-77295"></a>

## FLiveLinkHubSession::RemoveAllClients

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Session/LiveLinkHubSession.h, строка 161 · function

```
void FLiveLinkHubSession::RemoveAllClients()
```

AST · строки 161–207

```
163 Вызывает check(IsInGameThread())
165 Объявляет — TSharedPtr<FLiveLinkHubProvider> LiveLinkProvider = FLiveLinkHub::Get()->GetLiveLinkProvider();
167 Объявляет — TSet<FLiveLinkHubClientId> Clients;
169 Объявляет — FReadScopeLock Locker(SessionDataLock);
170 Записывает в Clients значение CachedSessionClients
173 Объявляет — const bool bResetTimecode = GetDefault<ULiveLinkHubTimeAndSyncSettings>()->bUseLiveLinkHubAsTimecodeSource;
174 Объявляет — const bool bResetCustomTimeStep = GetDefault<ULiveLinkHubTimeAndSyncSettings>()->bUseLiveLinkHubAsCustomTimeStepSource;
176 Если (LiveLinkProvider)
178   Перебор — for (const FLiveLinkHubClientId& ClientId : Clients)
180     Если (bResetTimecode)
182       Вызывает LiveLinkProvider->ResetTimecodeSettings(ClientId)
185     Если (bResetCustomTimeStep)
187       Вызывает LiveLinkProvider->ResetCustomTimeStepSettings(ClientId)
190     Вызывает LiveLinkProvider->DisconnectClient(ClientId)
193 Иначе
195   Вызывает UE_LOGF(LogLiveLinkHub, Warning, "LiveLinkProvider was already destroyed when RemoveAllClients was called")
199 Объявляет — FWriteScopeLock Locker(SessionDataLock);
200 Вызывает CachedSessionClients.Reset()
203 Перебор — for (const FLiveLinkHubClientId& ClientId : Clients)
205   Вызывает OnClientRemovedFromSessionDelegate.Broadcast(ClientId)
```

<a id="sym-77296"></a>

## FLiveLinkHubSession::IsClientInSession

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Session/LiveLinkHubSession.h, строка 209 · function

```
bool FLiveLinkHubSession::IsClientInSession(const FLiveLinkHubClientId & Client) const
```

AST · строки 209–213

```
211 Объявляет — FReadScopeLock Locker(SessionDataLock);
212 Возвращает CachedSessionClients.Contains(Client)
```

<a id="sym-77297"></a>

## FLiveLinkHubSession::GetTopologyMode

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Session/LiveLinkHubSession.h, строка 215 · function

```
ELiveLinkTopologyMode FLiveLinkHubSession::GetTopologyMode() const
```

AST · строки 215–219

```
217 Объявляет — FReadScopeLock Locker(SessionDataLock);
218 Возвращает SessionData->TopologyMode
```

<a id="sym-77298"></a>

## FLiveLinkHubSession::SetTopologyMode

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Session/LiveLinkHubSession.h, строка 221 · function

```
void FLiveLinkHubSession::SetTopologyMode(ELiveLinkTopologyMode Mode)
```

AST · строки 221–234

```
224 Объявляет — FWriteScopeLock Locker(SessionDataLock);
225 Записывает в SessionData->TopologyMode значение Mode
228 Вызывает RemoveAllClients()
230 Если (const TSharedPtr<FLiveLinkHubProvider> LiveLinkProvider = FLiveLinkHub::Get()->GetLiveLinkProvider())
232   Вызывает LiveLinkProvider->ConnectToAllDiscoveredClients()
```

<a id="sym-77299"></a>

## FLiveLinkHubSession::ShouldTransmitToClient

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Session/LiveLinkHubSession.h, строка 236 · function

```
bool FLiveLinkHubSession::ShouldTransmitToClient(const FLiveLinkHubClientId & Client,FLiveLinkSubjectName Subject=FLiveLinkSubjectName{}) const
```

AST · строки 236–255

```
238 Если (!IsClientInSession(Client))
240   Возвращает false
244 Объявляет — FReadScopeLock Locker(SessionDataLock);
245 Если (const FLiveLinkHubUEClientInfo* ClientInfo = Algo::FindBy(SessionData->Clients, Client , &FLiveLinkHubUEClientInfo::Id))
247   Если (!ClientInfo->bEnabled || ((!Subject.IsNone() && ClientInfo->DisabledSubjects.Contains(Subject))))
249     Возвращает false
254 Возвращает true
```

<a id="sym-77300"></a>

## FLiveLinkHubSession::GetSessionData

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Session/LiveLinkHubSession.h, строка 257 · function

```
ULiveLinkHubSessionData * FLiveLinkHubSession::GetSessionData() const
```

AST · строки 257–261

```
259 Объявляет — FReadScopeLock Locker(SessionDataLock);
260 Возвращает SessionData.Get()
```

<a id="sym-77301"></a>

## FLiveLinkHubSession::AddRestoredClient

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Session/LiveLinkHubSession.h, строка 263 · function

```
void FLiveLinkHubSession::AddRestoredClient(FLiveLinkHubUEClientInfo & InOutRestoredClientInfo)
```

AST · строки 263–276

```
265 Если (const TSharedPtr<FLiveLinkHubProvider> LiveLinkProvider = FLiveLinkHub::Get()->GetLiveLinkProvider())
267   Вызывает LiveLinkProvider->AddRestoredClient(InOutRestoredClientInfo)
270   Объявляет — FWriteScopeLock Locker(SessionDataLock);
271   Вызывает CachedSessionClients.Add(InOutRestoredClientInfo.Id)
275 Вызывает OnClientAddedToSessionDelegate.Broadcast(InOutRestoredClientInfo.Id)
```

<a id="sym-77302"></a>

## ULiveLinkHubSessionData::ULiveLinkHubSessionData

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Session/LiveLinkHubSessionData.h, строка 22 · function

```
ULiveLinkHubSessionData::ULiveLinkHubSessionData()
```

AST · строки 22–27

```
24 Записывает в RecordingSessionName значение TEXT("DefaultSession")
25 Записывает в RecordingSlateName значение TEXT("DefaultSlate")
26 Записывает в RecordingTakeNumber значение 1
```

<a id="sym-77303"></a>

## ULiveLinkHubSessionData::GetExtraData

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Session/LiveLinkHubSessionData.h, строка 78 · function

```
ULiveLinkHubSessionExtraData * ULiveLinkHubSessionData::GetExtraData(TSubclassOf<ULiveLinkHubSessionExtraData> InExtraDataClass)
```

AST · строки 78–87

```
80 Если (TObjectPtr<ULiveLinkHubSessionExtraData>* MaybeData = ExtraDatas.Find(InExtraDataClass))
82   Вызывает check(*MaybeData)
83   Возвращает *MaybeData
86 Возвращает nullptr
```

<a id="sym-77304"></a>

## ULiveLinkHubSessionData::GetOrCreateExtraData

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Session/LiveLinkHubSessionData.h, строка 89 · function

```
ULiveLinkHubSessionExtraData * ULiveLinkHubSessionData::GetOrCreateExtraData(TSubclassOf<ULiveLinkHubSessionExtraData> InExtraDataClass)
```

AST · строки 89–99

```
91 Если (ULiveLinkHubSessionExtraData* ExistingData = GetExtraData(InExtraDataClass))
93   Возвращает ExistingData
96 Объявляет — ULiveLinkHubSessionExtraData* NewData = NewObject<ULiveLinkHubSessionExtraData>(this, *InExtraDataClass);
97 Вызывает ExtraDatas.Add(InExtraDataClass, NewData)
98 Возвращает NewData
```

<a id="sym-77305"></a>

## UE::Private::SessionManagerUtils::IsAutosave

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Session/LiveLinkHubSessionManager.h, строка 29 · function

```
bool UE::Private::SessionManagerUtils::IsAutosave(const FString & FilePath)
```

AST · строки 29–32

```
31 Возвращает FPaths::GetExtension(FilePath) == TEXT("autosave")
```

<a id="sym-77306"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Session/LiveLinkHubSessionManager.h, строка 36 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnActiveSessionChanged,const TSharedRef<ILiveLinkHubSession> &)
```

Явное объявление · строки 36–36

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnActiveSessionChanged,const TSharedRef<ILiveLinkHubSession> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-77307"></a>

## ILiveLinkHubSessionManager::~ILiveLinkHubSessionManager

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Session/LiveLinkHubSessionManager.h, строка 41 · prototype

```
ILiveLinkHubSessionManager::~ILiveLinkHubSessionManager()
```

Явное объявление · строки 41–41

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-77308"></a>

## ILiveLinkHubSessionManager::OnClientAddedToSession

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Session/LiveLinkHubSessionManager.h, строка 44 · prototype

```
FOnClientAddedToSession & ILiveLinkHubSessionManager::OnClientAddedToSession()
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-77309"></a>

## ILiveLinkHubSessionManager::OnClientRemovedFromSession

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Session/LiveLinkHubSessionManager.h, строка 47 · prototype

```
FOnClientRemovedFromSession & ILiveLinkHubSessionManager::OnClientRemovedFromSession()
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-77310"></a>

## ILiveLinkHubSessionManager::OnActiveSessionChanged

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Session/LiveLinkHubSessionManager.h, строка 50 · prototype

```
FOnActiveSessionChanged & ILiveLinkHubSessionManager::OnActiveSessionChanged()
```

Явное объявление · строки 50–50

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-77311"></a>

## ILiveLinkHubSessionManager::OnSessionSaved

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Session/LiveLinkHubSessionManager.h, строка 53 · prototype

```
FSimpleMulticastDelegate & ILiveLinkHubSessionManager::OnSessionSaved()
```

Явное объявление · строки 53–53

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-77312"></a>

## ILiveLinkHubSessionManager::GetCurrentSession

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Session/LiveLinkHubSessionManager.h, строка 56 · prototype

```
TSharedPtr<ILiveLinkHubSession> ILiveLinkHubSessionManager::GetCurrentSession() const
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-77313"></a>

## ILiveLinkHubSessionManager::NewSession

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Session/LiveLinkHubSessionManager.h, строка 59 · prototype

```
void ILiveLinkHubSessionManager::NewSession()
```

Явное объявление · строки 59–59

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-77314"></a>

## ILiveLinkHubSessionManager::SaveSessionAs

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Session/LiveLinkHubSessionManager.h, строка 62 · prototype

```
void ILiveLinkHubSessionManager::SaveSessionAs()
```

Явное объявление · строки 62–62

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-77315"></a>

## ILiveLinkHubSessionManager::RestoreSession

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Session/LiveLinkHubSessionManager.h, строка 65 · prototype

```
void ILiveLinkHubSessionManager::RestoreSession(FStringView InSessionPath={})
```

Явное объявление · строки 65–65

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-77316"></a>

## ILiveLinkHubSessionManager::RestoreSession

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Session/LiveLinkHubSessionManager.h, строка 68 · prototype

```
void ILiveLinkHubSessionManager::RestoreSession(ULiveLinkHubSessionData * RestoreSession)
```

Явное объявление · строки 68–68

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-77317"></a>

## ILiveLinkHubSessionManager::ReadSessionFile

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Session/LiveLinkHubSessionManager.h, строка 71 · prototype

```
TStrongObjectPtr<ULiveLinkHubSessionData> ILiveLinkHubSessionManager::ReadSessionFile(FStringView InSessionPath)
```

Явное объявление · строки 71–71

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-77318"></a>

## ILiveLinkHubSessionManager::SaveCurrentSession

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Session/LiveLinkHubSessionManager.h, строка 74 · prototype

```
void ILiveLinkHubSessionManager::SaveCurrentSession(FString SavePath=TEXT (""))
```

Явное объявление · строки 74–74

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-77319"></a>

## ILiveLinkHubSessionManager::CanSaveCurrentSession

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Session/LiveLinkHubSessionManager.h, строка 77 · prototype

```
bool ILiveLinkHubSessionManager::CanSaveCurrentSession() const
```

Явное объявление · строки 77–77

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-77320"></a>

## ILiveLinkHubSessionManager::GetLastConfigPath

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Session/LiveLinkHubSessionManager.h, строка 80 · prototype

```
const FString & ILiveLinkHubSessionManager::GetLastConfigPath() const
```

Явное объявление · строки 80–80

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-77321"></a>

## FLiveLinkHubSessionManager::FLiveLinkHubSessionManager

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Session/LiveLinkHubSessionManager.h, строка 87 · function

```
FLiveLinkHubSessionManager::FLiveLinkHubSessionManager()
```

AST · строки 87–93

```
89 Вызывает IModularFeatures::Get().RegisterModularFeature(ILiveLinkRecordingSession::GetModularFeatureName(), this)
91 Объявляет — FScopeLock Lock(&CurrentSessionCS);
92 Записывает в CurrentSession значение MakeShared<FLiveLinkHubSession>(OnClientAddedToSessionDelegate, OnClientRemovedFromSessionDelegate)
```

<a id="sym-77322"></a>

## FLiveLinkHubSessionManager::~FLiveLinkHubSessionManager

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Session/LiveLinkHubSessionManager.h, строка 95 · function

```
FLiveLinkHubSessionManager::~FLiveLinkHubSessionManager()
```

AST · строки 95–98

```
97 Вызывает IModularFeatures::Get().UnregisterModularFeature(ILiveLinkRecordingSession::GetModularFeatureName(), this)
```

<a id="sym-77323"></a>

## FLiveLinkHubSessionManager::OnClientAddedToSession

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Session/LiveLinkHubSessionManager.h, строка 101 · function

```
FOnClientAddedToSession & FLiveLinkHubSessionManager::OnClientAddedToSession()
```

Границы Ctags · строки 101–105

```
103 Вызывает check(IsInGameThread())
104 Возвращает OnClientAddedToSessionDelegate
```

<a id="sym-77324"></a>

## FLiveLinkHubSessionManager::OnClientRemovedFromSession

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Session/LiveLinkHubSessionManager.h, строка 107 · function

```
FOnClientRemovedFromSession & FLiveLinkHubSessionManager::OnClientRemovedFromSession()
```

Границы Ctags · строки 107–111

```
109 Вызывает check(IsInGameThread())
110 Возвращает OnClientRemovedFromSessionDelegate
```

<a id="sym-77325"></a>

## FLiveLinkHubSessionManager::OnActiveSessionChanged

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Session/LiveLinkHubSessionManager.h, строка 113 · function

```
FOnActiveSessionChanged & FLiveLinkHubSessionManager::OnActiveSessionChanged()
```

Границы Ctags · строки 113–117

```
115 Вызывает check(IsInGameThread())
116 Возвращает OnActiveSessionChangedDelegate
```

<a id="sym-77326"></a>

## FLiveLinkHubSessionManager::OnSessionSaved

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Session/LiveLinkHubSessionManager.h, строка 119 · function

```
FSimpleMulticastDelegate & FLiveLinkHubSessionManager::OnSessionSaved()
```

Границы Ctags · строки 119–123

```
121 Вызывает check(IsInGameThread())
122 Возвращает OnSessionSavedDelegate
```

<a id="sym-77327"></a>

## FLiveLinkHubSessionManager::NewSession

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Session/LiveLinkHubSessionManager.h, строка 125 · function

```
void FLiveLinkHubSessionManager::NewSession()
```

AST · строки 125–129

```
127 Вызывает ClearSession()
128 Вызывает LastConfigPath.Empty()
```

<a id="sym-77328"></a>

## FLiveLinkHubSessionManager::SaveSessionAs

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Session/LiveLinkHubSessionManager.h, строка 131 · function

```
void FLiveLinkHubSessionManager::SaveSessionAs()
```

AST · строки 131–157

```
133 Объявляет — const FString FileDescription = UE::LiveLinkHub::FileUtilities::Private::ConfigDescription;
134 Объявляет — const FString Extensions = UE::LiveLinkHub::FileUtilities::Private::ConfigExtension;
135 Объявляет — const FString FileTypes = FString::Printf(TEXT("%s (*.%s)|*.%s"), *FileDescription, *Extensions, *Extensions);
137 Объявляет — const FString DefaultFile = UE::LiveLinkHub::FileUtilities::Private::ConfigDefaultFileName;
139 Объявляет — TArray<FString> SaveFileNames;
141 Объявляет — IDesktopPlatform* DesktopPlatform = FDesktopPlatformModule::Get();
142 Объявляет — const void* ParentWindowWindowHandle = FSlateApplication::Get().FindBestParentWindowHandleForDialogs(nullptr);
144 Объявляет — const bool bFileSelected = DesktopPlatform->SaveFileDialog( ParentWindowWindowHandle, LOCTEXT("LiveLinkHubSaveAsTitle", "Save As").ToString(), FEditorDirectories::Get().GetLastDirectory(ELastDirectory::GENERIC_SAVE), DefaultFile, FileTypes, EFileDialogFlags::None, SaveFileNames);
153 Если (bFileSelected && SaveFileNames.Num() > 0)
155   Вызывает SaveCurrentSession(SaveFileNames[0])
```

<a id="sym-77329"></a>

## FLiveLinkHubSessionManager::GetCurrentSession

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Session/LiveLinkHubSessionManager.h, строка 159 · function

```
TSharedPtr<ILiveLinkHubSession> FLiveLinkHubSessionManager::GetCurrentSession() const
```

AST · строки 159–163

```
161 Объявляет — FScopeLock Lock(&CurrentSessionCS);
162 Возвращает CurrentSession
```

<a id="sym-77330"></a>

## FLiveLinkHubSessionManager::SaveCurrentSession

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Session/LiveLinkHubSessionManager.h, строка 165 · function

```
void FLiveLinkHubSessionManager::SaveCurrentSession(FString SavePath=TEXT (""))
```

AST · строки 165–257

```
167 Если (SavePath.IsEmpty() && LastConfigPath.IsEmpty())
169   Завершает вызов без значения
172 Объявляет — IModularFeatures& ModularFeatures = IModularFeatures::Get();
174 Объявляет — FLiveLinkHubModule& LiveLinkHubModule = FModuleManager::Get().GetModuleChecked<FLiveLinkHubModule>("LiveLinkHub");
175 Объявляет — TSharedPtr<FLiveLinkHubProvider> LiveLinkProvider = LiveLinkHubModule.GetLiveLinkProvider();
176 Объявляет — FLiveLinkHubClient* LiveLinkHubClient = static_cast<FLiveLinkHubClient*>(&ModularFeatures.GetModularFeature<ILiveLinkClient>(ILiveLinkClient::ModularFeatureName));
178 Вызывает check(LiveLinkProvider)
179 Вызывает check(LiveLinkHubClient)
181 Объявляет — TSharedPtr<FLiveLinkHubSession> CurrentSessionPtr;
183 Объявляет — FScopeLock Lock(&CurrentSessionCS);
184 Записывает в CurrentSessionPtr значение CurrentSession
187 Объявляет — ULiveLinkHubSessionData* LiveLinkHubSessionData = CastChecked<ULiveLinkHubSessionData>(StaticCastSharedPtr<FLiveLinkHubSession>(CurrentSessionPtr)->SessionData.Get());
190 Вызывает LiveLinkHubSessionData->Sources.Empty()
191 Объявляет — TArray<FGuid> SourceGuids = LiveLinkHubClient->GetSources();
192 Перебор — for (const FGuid& SourceGuid : SourceGuids)
194   Вызывает LiveLinkHubSessionData->Sources.Add(LiveLinkHubClient->GetSourcePreset(SourceGuid, nullptr))
198 Вызывает LiveLinkHubSessionData->Subjects.Empty()
199 Объявляет — TArray<FLiveLinkSubjectKey> Subjects = LiveLinkHubClient->GetSubjects(true, true);
200 Перебор — for (const FLiveLinkSubjectKey& Subject : Subjects)
202   Вызывает LiveLinkHubSessionData->Subjects.Add(LiveLinkHubClient->GetSubjectPreset(Subject, nullptr))
207 Объявляет — const TMap<FLiveLinkHubClientId, FLiveLinkHubUEClientInfo>& ClientMap = LiveLinkProvider->GetClientsMap();
208 Перебор — for (const TTuple<FLiveLinkHubClientId, FLiveLinkHubUEClientInfo>& ClientKeyVal : ClientMap)
210   Вызывает LiveLinkHubSessionData->Clients.Add(ClientKeyVal.Value)
214 Вызывает LiveLinkHubSessionData->ExtraDatas.Empty()
215 Объявляет — TArray<ILiveLinkHubSessionExtraDataHandler*> ExtraDataHandlers = ILiveLinkHubSessionExtraDataHandler::GetRegisteredHandlers();
217 Перебор — for (ILiveLinkHubSessionExtraDataHandler* Handler : ExtraDataHandlers)
219   Объявляет — TSubclassOf<ULiveLinkHubSessionExtraData> ExtraDataClass = Handler->GetExtraDataClass();
220   Объявляет — ULiveLinkHubSessionExtraData* ExtraData = LiveLinkHubSessionData->GetOrCreateExtraData(ExtraDataClass);
221   Вызывает Handler->OnExtraDataSessionSaving(ExtraData)
224 Записывает в LiveLinkHubSessionData->ProcessId значение FPlatformProcess::GetCurrentProcessId()
227 Если (FLiveLinkHubRecordingMountManager* MountManager = LiveLinkHubModule.GetRecordingMountManager())
229   Записывает в LiveLinkHubSessionData->bUseCustomRecordingDirectory значение MountManager->IsCustomDirectoryMounted()
230   Если (MountManager->IsCustomDirectoryMounted())
232     Записывает в LiveLinkHubSessionData->CustomRecordingDirectory значение MountManager->GetMountedDirectory()
233     Записывает в LiveLinkHubSessionData->CustomRecordingMountPoint значение MountManager->GetMountPoint()
235   Иначе
237     Вызывает LiveLinkHubSessionData->CustomRecordingDirectory.Empty()
238     Вызывает LiveLinkHubSessionData->CustomRecordingMountPoint.Empty()
242 Если (SavePath.IsEmpty())
245   Записывает в SavePath значение LastConfigPath
248 Вызывает UE::LiveLinkHub::FileUtilities::Private::SaveConfig(LiveLinkHubSessionData, SavePath)
250 Если (!UE::Private::SessionManagerUtils::IsAutosave(SavePath))
253   Записывает в LastConfigPath значение SavePath
254   Вызывает GetMutableDefault<ULiveLinkHubUserSettings>()->CacheRecentConfig(SavePath)
255   Вызывает OnSessionSavedDelegate.Broadcast()
```

<a id="sym-77331"></a>

## FLiveLinkHubSessionManager::RestoreSession

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Session/LiveLinkHubSessionManager.h, строка 259 · function

```
void FLiveLinkHubSessionManager::RestoreSession(FStringView InSessionPath)
```

AST · строки 259–319

```
262 Объявляет — TArray<FString> OpenFileNames;
263 Если (InSessionPath.IsEmpty())
265   Объявляет — const FString FileDescription = UE::LiveLinkHub::FileUtilities::Private::ConfigDescription;
266   Объявляет — const FString Extensions = UE::LiveLinkHub::FileUtilities::Private::ConfigExtension;
267   Объявляет — const FString FileTypes = FString::Printf(TEXT("%s (*.%s)|*.%s"), *FileDescription, *Extensions, *Extensions);
269   Объявляет — const FString DefaultFile = UE::LiveLinkHub::FileUtilities::Private::ConfigDefaultFileName;
271   Объявляет — FString DefaultOpenPath = FEditorDirectories::Get().GetLastDirectory(ELastDirectory::GENERIC_OPEN);
272   Если (!GetDefault<ULiveLinkHubUserSettings>()->LastConfigDirectory.IsEmpty())
274     Записывает в DefaultOpenPath значение GetDefault<ULiveLinkHubUserSettings>()->LastConfigDirectory
277   Объявляет — IDesktopPlatform* DesktopPlatform = FDesktopPlatformModule::Get();
278   Объявляет — const void* ParentWindowWindowHandle = FSlateApplication::Get().FindBestParentWindowHandleForDialogs(nullptr);
279   Записывает в OpenSessionTimestampsSeconds значение FPlatformTime::Seconds()
280   Объявляет — const bool bFileSelected = DesktopPlatform->OpenFileDialog( ParentWindowWindowHandle, LOCTEXT("LiveLinkHubOpenTitle", "Open").ToString(), DefaultOpenPath, DefaultFile, FileTypes, EFileDialogFlags::None, OpenFileNames);
289   Если (bFileSelected && OpenFileNames.Num() > 0)
291     Объявляет — const FString& FilePath = OpenFileNames[0];
292     Записывает в InSessionPath значение FilePath
294     Если (!UE::Private::SessionManagerUtils::IsAutosave(FilePath))
296       Вызывает GetMutableDefault<ULiveLinkHubUserSettings>()->CacheRecentConfig(FilePath)
301 Если (!InSessionPath.IsEmpty())
303   Если (!UE::Private::SessionManagerUtils::IsAutosave(FString{ InSessionPath }))
305     Вызывает GetMutableDefault<ULiveLinkHubUserSettings>()->CacheRecentConfig(FString{ InSessionPath })
310   Объявляет — constexpr bool bWaitForSourceRemoval = true;
311   Вызывает ClearSession(bWaitForSourceRemoval)
313   Если (ULiveLinkHubSessionData* SessionData = UE::LiveLinkHub::FileUtilities::Private::LoadConfig(FString{ InSessionPath }))
315     Записывает в LastConfigPath значение InSessionPath
316     Вызывает RestoreSession(SessionData)
```

<a id="sym-77332"></a>

## FLiveLinkHubSessionManager::RestoreSession

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Session/LiveLinkHubSessionManager.h, строка 321 · function

```
void FLiveLinkHubSessionManager::RestoreSession(ULiveLinkHubSessionData * SessionData)
```

AST · строки 321–427

```
323 Объявляет — IModularFeatures& ModularFeatures = IModularFeatures::Get();
324 Объявляет — FLiveLinkHubClient* LiveLinkHubClient = static_cast<FLiveLinkHubClient*>(&ModularFeatures.GetModularFeature<ILiveLinkClient>(ILiveLinkClient::ModularFeatureName));
326 Объявляет — const FLiveLinkHubModule& LiveLinkHubModule = FModuleManager::Get().GetModuleChecked<FLiveLinkHubModule>("LiveLinkHub");
327 Объявляет — const TSharedPtr<FLiveLinkHubProvider> LiveLinkProvider = LiveLinkHubModule.GetLiveLinkProvider();
329 Вызывает check(LiveLinkHubClient)
330 Вызывает check(LiveLinkProvider)
332 Если (SessionData)
334   Перебор — for (const FLiveLinkSourcePreset& SourcePreset : SessionData->Sources)
336     Вызывает LiveLinkHubClient->CreateSource(SourcePreset)
341     Если (ULiveLinkSourceSettings* PresetSettings = SourcePreset.Settings.Get())
343       Если (ULiveLinkSourceSettings* CreatedSettings = LiveLinkHubClient->GetSourceSettings(SourcePreset.Guid))
345         Объявляет — UEngine::FCopyPropertiesForUnrelatedObjectsParams CopyParams;
346         Записывает в CopyParams.bDoDelta значение false
347         Вызывает UEngine::CopyPropertiesForUnrelatedObjects(PresetSettings, CreatedSettings, CopyParams)
352   Перебор — for (const FLiveLinkSubjectPreset& SubjectPreset : SessionData->Subjects)
354     Вызывает LiveLinkHubClient->CreateSubject(SubjectPreset)
358 Объявляет — TSharedPtr<FLiveLinkHubSession> CurrentSessionPtr;
360 Объявляет — FScopeLock Lock(&CurrentSessionCS);
361 Записывает в CurrentSessionPtr значение CurrentSession = MakeShared<FLiveLinkHubSession>(SessionData, OnClientAddedToSessionDelegate, OnClientRemovedFromSessionDelegate)
364 Перебор — for (FLiveLinkHubUEClientInfo& Client : SessionData->Clients)
366   Вызывает CurrentSessionPtr->AddRestoredClient(Client)
370 Объявляет — TArray<ILiveLinkHubSessionExtraDataHandler*> ExtraDataHandlers = ILiveLinkHubSessionExtraDataHandler::GetRegisteredHandlers();
372 Перебор — for (ILiveLinkHubSessionExtraDataHandler* Handler : ExtraDataHandlers)
374   Объявляет — TSubclassOf<ULiveLinkHubSessionExtraData> ExtraDataClass = Handler->GetExtraDataClass();
375   Объявляет — ULiveLinkHubSessionExtraData* ExtraData = SessionData->GetExtraData(ExtraDataClass);
377   Вызывает Handler->OnExtraDataSessionLoaded(ExtraData)
381 Объявляет — const FLiveLinkHubModule& HubModule = FModuleManager::Get().GetModuleChecked<FLiveLinkHubModule>("LiveLinkHub");
382 Если (FLiveLinkHubRecordingMountManager* MountManager = HubModule.GetRecordingMountManager())
384   Если (SessionData->bUseCustomRecordingDirectory && !SessionData->CustomRecordingDirectory.IsEmpty())
386     Объявляет — FString OutMountPoint;
387     Объявляет — FText ErrorText;
388     Если (!MountManager->MountCustomDirectory(SessionData->CustomRecordingDirectory, OutMountPoint, ErrorText))
390       Вызывает UE_LOGF(LogLiveLinkHub, Warning, "Failed to restore custom recording directory '%ls': %ls", *SessionData->CustomRecordingDirectory, *ErrorText.ToString())
393       Записывает в SessionData->bUseCustomRecordingDirectory значение false
396   Иначе
399     Объявляет — FText ErrorText;
400     Вызывает MountManager->UnmountCustomDirectory(ErrorText)
404 Вызывает OnActiveSessionChangedDelegate.Broadcast(CurrentSessionPtr.ToSharedRef())
406 Объявляет — const ULiveLinkHubTimeAndSyncSettings* Settings = GetDefault<ULiveLinkHubTimeAndSyncSettings>();
407 Если (Settings->bUseLiveLinkHubAsTimecodeSource)
409   Вызывает LiveLinkProvider->UpdateTimecodeSettings(UE::LiveLinkHubTimingUtils::Private::GetTimecodeSettingsFromActiveProfile())
411 Если (Settings->bUseLiveLinkHubAsCustomTimeStepSource)
413   Вызывает LiveLinkProvider->UpdateCustomTimeStepSettings(UE::LiveLinkHubTimingUtils::Private::GetCustomTimeStepSettingsFromActiveProfile())
416 Если (GetDefault<ULiveLinkHubSettings>()->bRemoveInvalidSubjectsAfterLoadingSession)
418   Объявляет — constexpr double ActualWaitTime = 1.5;
422   Объявляет — double AdjustedWaitTime = FPlatformTime::Seconds() - OpenSessionTimestampsSeconds + ActualWaitTime;
424   Объявляет — FTimerHandle Handle;
425   Вызывает GEditor->GetTimerManager()->SetTimer(Handle, FTimerDelegate::CreateRaw(this, &FLiveLinkHubSessionManager::CullUnresponsiveSubjects), AdjustedWaitTime, false)
```

<a id="sym-77333"></a>

## FLiveLinkHubSessionManager::ReadSessionFile

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Session/LiveLinkHubSessionManager.h, строка 429 · function

```
TStrongObjectPtr<ULiveLinkHubSessionData> FLiveLinkHubSessionManager::ReadSessionFile(FStringView InSessionPath)
```

AST · строки 429–439

```
432 Объявляет — TStrongObjectPtr<ULiveLinkHubSessionData> SessionData;
433 Если (ULiveLinkHubSessionData* DataPtr = UE::LiveLinkHub::FileUtilities::Private::LoadConfig(FString{ InSessionPath }))
435   Записывает в SessionData значение TStrongObjectPtr{ DataPtr }
438 Возвращает SessionData
```

<a id="sym-77334"></a>

## FLiveLinkHubSessionManager::CanSaveCurrentSession

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Session/LiveLinkHubSessionManager.h, строка 441 · function

```
bool FLiveLinkHubSessionManager::CanSaveCurrentSession() const
```

AST · строки 441–444

```
443 Возвращает !LastConfigPath.IsEmpty()
```

<a id="sym-77335"></a>

## FLiveLinkHubSessionManager::GetLastConfigPath

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Session/LiveLinkHubSessionManager.h, строка 446 · function

```
const FString & FLiveLinkHubSessionManager::GetLastConfigPath() const
```

Границы Ctags · строки 446–449

```
448 Возвращает LastConfigPath
```

<a id="sym-77336"></a>

## FLiveLinkHubSessionManager::GetSessionName

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Session/LiveLinkHubSessionManager.h, строка 453 · function

```
FString FLiveLinkHubSessionManager::GetSessionName() const
```

AST · строки 453–462

```
455 Объявляет — FScopeLock Lock(&CurrentSessionCS);
456 Если (ensure(CurrentSession))
458   Возвращает CurrentSession->SessionData->RecordingSessionName
461 Возвращает FString()
```

<a id="sym-77337"></a>

## FLiveLinkHubSessionManager::GetSlateName

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Session/LiveLinkHubSessionManager.h, строка 464 · function

```
FString FLiveLinkHubSessionManager::GetSlateName() const
```

AST · строки 464–473

```
466 Объявляет — FScopeLock Lock(&CurrentSessionCS);
467 Если (ensure(CurrentSession))
469   Возвращает CurrentSession->SessionData->RecordingSlateName
472 Возвращает FString()
```

<a id="sym-77338"></a>

## FLiveLinkHubSessionManager::GetTakeNumber

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Session/LiveLinkHubSessionManager.h, строка 475 · function

```
int32 FLiveLinkHubSessionManager::GetTakeNumber() const
```

AST · строки 475–484

```
477 Объявляет — FScopeLock Lock(&CurrentSessionCS);
478 Если (ensure(CurrentSession))
480   Возвращает CurrentSession->SessionData->RecordingTakeNumber
483 Возвращает -1
```

<a id="sym-77339"></a>

## FLiveLinkHubSessionManager::SetSessionName

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Session/LiveLinkHubSessionManager.h, строка 486 · function

```
bool FLiveLinkHubSessionManager::SetSessionName(FStringView InSessionName)
```

AST · строки 486–497

```
488 Объявляет — FScopeLock Lock(&CurrentSessionCS);
489 Если (ensure(CurrentSession))
491   Записывает в CurrentSession->SessionData->RecordingSessionName значение InSessionName
492   Вызывает OnSessionNameChangedDelegate.Broadcast(InSessionName)
493   Возвращает true
496 Возвращает false
```

<a id="sym-77340"></a>

## FLiveLinkHubSessionManager::SetSlateName

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Session/LiveLinkHubSessionManager.h, строка 499 · function

```
bool FLiveLinkHubSessionManager::SetSlateName(FStringView InSlateName)
```

AST · строки 499–510

```
501 Объявляет — FScopeLock Lock(&CurrentSessionCS);
502 Если (ensure(CurrentSession))
504   Записывает в CurrentSession->SessionData->RecordingSlateName значение InSlateName
505   Вызывает OnSlateNameChangedDelegate.Broadcast(InSlateName)
506   Возвращает true
509 Возвращает false
```

<a id="sym-77341"></a>

## FLiveLinkHubSessionManager::SetTakeNumber

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Session/LiveLinkHubSessionManager.h, строка 512 · function

```
bool FLiveLinkHubSessionManager::SetTakeNumber(int32 InTakeNumber)
```

AST · строки 512–523

```
514 Объявляет — FScopeLock Lock(&CurrentSessionCS);
515 Если (ensure(CurrentSession))
517   Записывает в CurrentSession->SessionData->RecordingTakeNumber значение InTakeNumber
518   Вызывает OnTakeNumberChangedDelegate.Broadcast(InTakeNumber)
519   Возвращает true
522 Возвращает false
```

<a id="sym-77342"></a>

## FLiveLinkHubSessionManager::OnSessionNameChanged

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Session/LiveLinkHubSessionManager.h, строка 525 · function

```
FOnSessionStringChanged & FLiveLinkHubSessionManager::OnSessionNameChanged()
```

Границы Ctags · строки 525–528

```
527 Возвращает OnSessionNameChangedDelegate
```

<a id="sym-77343"></a>

## FLiveLinkHubSessionManager::OnSlateNameChanged

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Session/LiveLinkHubSessionManager.h, строка 530 · function

```
FOnSessionStringChanged & FLiveLinkHubSessionManager::OnSlateNameChanged()
```

Границы Ctags · строки 530–533

```
532 Возвращает OnSlateNameChangedDelegate
```

<a id="sym-77344"></a>

## FLiveLinkHubSessionManager::OnTakeNumberChanged

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Session/LiveLinkHubSessionManager.h, строка 535 · function

```
FOnSessionIntChanged & FLiveLinkHubSessionManager::OnTakeNumberChanged()
```

Границы Ctags · строки 535–538

```
537 Возвращает OnTakeNumberChangedDelegate
```

<a id="sym-77345"></a>

## FLiveLinkHubSessionManager::IsRecording

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Session/LiveLinkHubSessionManager.h, строка 540 · function

```
bool FLiveLinkHubSessionManager::IsRecording() const
```

AST · строки 540–551

```
542 Объявляет — const FLiveLinkHubModule& LiveLinkHubModule = FModuleManager::Get().GetModuleChecked<FLiveLinkHubModule>("LiveLinkHub");
545 Если (TSharedPtr<FLiveLinkHubRecordingController> RecordingController = LiveLinkHubModule.GetRecordingController())
547   Возвращает RecordingController->IsRecording()
550 Возвращает false
```

<a id="sym-77346"></a>

## FLiveLinkHubSessionManager::OnRecordingStarted

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Session/LiveLinkHubSessionManager.h, строка 553 · function

```
FSimpleMulticastDelegate & FLiveLinkHubSessionManager::OnRecordingStarted()
```

Границы Ctags · строки 553–556

```
555 Возвращает OnRecordingStartedDelegate
```

<a id="sym-77347"></a>

## FLiveLinkHubSessionManager::OnRecordingStopped

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Session/LiveLinkHubSessionManager.h, строка 558 · function

```
FSimpleMulticastDelegate & FLiveLinkHubSessionManager::OnRecordingStopped()
```

Границы Ctags · строки 558–561

```
560 Возвращает OnRecordingStoppedDelegate
```

<a id="sym-77348"></a>

## FLiveLinkHubSessionManager::CanRecord

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Session/LiveLinkHubSessionManager.h, строка 563 · function

```
bool FLiveLinkHubSessionManager::CanRecord() const
```

AST · строки 563–573

```
565 Объявляет — const FLiveLinkHubModule& HubModule = FModuleManager::Get().GetModuleChecked<FLiveLinkHubModule>("LiveLinkHub");
567 Если (TSharedPtr<FLiveLinkHubRecordingController> RecordingController = HubModule.GetRecordingController())
569   Возвращает RecordingController->CanRecord()
572 Возвращает false
```

<a id="sym-77349"></a>

## FLiveLinkHubSessionManager::StartRecording

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Session/LiveLinkHubSessionManager.h, строка 575 · function

```
bool FLiveLinkHubSessionManager::StartRecording()
```

AST · строки 575–586

```
577 Объявляет — const FLiveLinkHubModule& HubModule = FModuleManager::Get().GetModuleChecked<FLiveLinkHubModule>("LiveLinkHub");
579 Если (TSharedPtr<FLiveLinkHubRecordingController> RecordingController = HubModule.GetRecordingController())
581   Вызывает RecordingController->StartRecording()
582   Возвращает RecordingController->IsRecording()
585 Возвращает false
```

<a id="sym-77350"></a>

## FLiveLinkHubSessionManager::StopRecording

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Session/LiveLinkHubSessionManager.h, строка 588 · function

```
bool FLiveLinkHubSessionManager::StopRecording()
```

AST · строки 588–602

```
590 Объявляет — const FLiveLinkHubModule& HubModule = FModuleManager::Get().GetModuleChecked<FLiveLinkHubModule>("LiveLinkHub");
592 Если (TSharedPtr<FLiveLinkHubRecordingController> RecordingController = HubModule.GetRecordingController())
594   Если (RecordingController->IsRecording())
596     Вызывает RecordingController->StopRecording()
597     Возвращает !RecordingController->IsRecording()
601 Возвращает false
```

<a id="sym-77351"></a>

## FLiveLinkHubSessionManager::ClearSession

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Session/LiveLinkHubSessionManager.h, строка 607 · function

```
void FLiveLinkHubSessionManager::ClearSession(bool bWaitForSourceRemoval=false)
```

AST · строки 607–649

```
610 Объявляет — const FLiveLinkHubModule& HubModule = FModuleManager::Get().GetModuleChecked<FLiveLinkHubModule>("LiveLinkHub");
611 Если (FLiveLinkHubRecordingMountManager* MountManager = HubModule.GetRecordingMountManager())
613   Объявляет — FText ErrorText;
614   Вызывает MountManager->UnmountCustomDirectory(ErrorText)
617 Объявляет — FLiveLinkHubClient* LiveLinkHubClient = static_cast<FLiveLinkHubClient*>(&IModularFeatures::Get().GetModularFeature<ILiveLinkClient>(ILiveLinkClient::ModularFeatureName));
618 Вызывает check(LiveLinkHubClient)
620 Объявляет — const float TimeToWaitForRemoval = bWaitForSourceRemoval ? GetDefault<ULiveLinkHubSettings>()->SourceMaxCleanupTime : 0.f;
621 Перебор — for (const FLiveLinkSubjectKey& Subject : LiveLinkHubClient->GetSubjects(true, true))
624   Вызывает LiveLinkHubClient->RemoveVirtualSubject(Subject)
627 Объявляет — const bool bRemovedAllSources = LiveLinkHubClient->RemoveAllSourcesWithTimeout(TimeToWaitForRemoval);
629 Если (!bRemovedAllSources && bWaitForSourceRemoval)
631   Вызывает UE_LOGF(LogLiveLinkHub, Warning, "Could not remove all existing sources in time. Sources may still be getting cleaned up.")
634 Объявляет — TSharedPtr<FLiveLinkHubSession> CurrentSessionPtr;
636 Объявляет — FScopeLock Lock(&CurrentSessionCS);
637 Записывает в CurrentSessionPtr значение CurrentSession = MakeShared<FLiveLinkHubSession>(OnClientAddedToSessionDelegate, OnClientRemovedFromSessionDelegate)
641 Объявляет — TArray<ILiveLinkHubSessionExtraDataHandler*> ExtraDataHandlers = ILiveLinkHubSessionExtraDataHandler::GetRegisteredHandlers();
643 Перебор — for (ILiveLinkHubSessionExtraDataHandler* Handler : ExtraDataHandlers)
645   Вызывает Handler->OnExtraDataSessionLoaded(nullptr)
648 Вызывает OnActiveSessionChangedDelegate.Broadcast(CurrentSessionPtr.ToSharedRef())
```

<a id="sym-77352"></a>

## FLiveLinkHubSessionManager::CullUnresponsiveSubjects

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Session/LiveLinkHubSessionManager.h, строка 652 · function

```
void FLiveLinkHubSessionManager::CullUnresponsiveSubjects()
```

AST · строки 652–670

```
654 Объявляет — FLiveLinkHubClient* LiveLinkHubClient = static_cast<FLiveLinkHubClient*>(&IModularFeatures::Get().GetModularFeature<ILiveLinkClient>(ILiveLinkClient::ModularFeatureName));
655 Если (LiveLinkHubClient)
658   Объявляет — constexpr bool bDisabledSubjects = false;
659   Объявляет — constexpr bool bVirtualSubjects = false;
661   Объявляет — TArray<FLiveLinkSubjectKey> Subjects = LiveLinkHubClient->GetSubjects(bDisabledSubjects, bVirtualSubjects);
662   Перебор — for (const FLiveLinkSubjectKey& SubjectKey : Subjects)
664     Если (LiveLinkHubClient->GetSubjectState(SubjectKey.SubjectName) == ELiveLinkSubjectState::Unresponsive)
666       Вызывает LiveLinkHubClient->RemoveSubject_AnyThread(SubjectKey)
```

<a id="sym-77353"></a>

## FLiveLinkHubClientTextFilterCustomization::MakeInstance

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Settings/LiveLinkHubClientTextFilterCustomization.h, строка 22 · function

```
TSharedRef<IPropertyTypeCustomization> FLiveLinkHubClientTextFilterCustomization::MakeInstance()
```

AST · строки 22–25

```
24 Возвращает MakeShared<FLiveLinkHubClientTextFilterCustomization>()
```

<a id="sym-77354"></a>

## FLiveLinkHubClientTextFilterCustomization::ShouldInlineKey

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Settings/LiveLinkHubClientTextFilterCustomization.h, строка 27 · function

```
bool FLiveLinkHubClientTextFilterCustomization::ShouldInlineKey() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 27–30

```
29 Возвращает true
```

<a id="sym-77355"></a>

## FLiveLinkHubClientTextFilterCustomization::CustomizeHeader

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Settings/LiveLinkHubClientTextFilterCustomization.h, строка 32 · function

```
void FLiveLinkHubClientTextFilterCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 32–92

```
34 Если (!PropertyHandle->IsValidHandle())
36   Завершает вызов без значения
39 Объявляет — TSharedPtr<IPropertyUtilities> PropertyUtils = CustomizationUtils.GetPropertyUtilities();
40 Объявляет — TObjectPtr<class UScriptStruct> Struct = CastFieldChecked<FStructProperty>(PropertyHandle->GetProperty())->Struct;
42 Вызывает check(Struct)
43 Вызывает check(Struct == FLiveLinkHubClientTextFilter::StaticStruct())
45 Вызывает PropertyHandle->SetOnChildPropertyValueChanged(FSimpleDelegate::CreateLambda([]() { GetMutableDefault<ULiveLinkHubUserSettings>()->PostUpdateClientFilters(); }))
47 Объявляет — TSharedPtr<IPropertyHandle> BehaviorHandle = PropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FLiveLinkHubClientTextFilter, Behavior));
48 Объявляет — TSharedPtr<IPropertyHandle> TypeHandle = PropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FLiveLinkHubClientTextFilter, Type));
49 Объявляет — TSharedPtr<IPropertyHandle> TextHandle = PropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FLiveLinkHubClientTextFilter, Text));
50 Объявляет — TSharedPtr<IPropertyHandle> ProjectHandle = PropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FLiveLinkHubClientTextFilter, Project));
52 Операция — HeaderRow.NameContent() .MaxDesiredWidth(20) // use DPI? [ PropertyHandle->CreatePropertyNameWidget() ] .ValueContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(FMargin(2.0)) .VAlign(VAlign_Center) .AutoWidth() [ BehaviorHandle->CreatePropertyValueWidget() ] + SHorizontalBox::Slot() .Padding(FMargin(2.0)) .VAlign(VAlign_Center) .AutoWidth() [ TypeHandle->CreatePropertyValueWidget() ] + SHorizontalBox::Slot() .MinWidth(40.0) [ TextHandle->CreatePropertyValueWidget() ] + SHorizontalBox::Slot() .Padding(FMargin(4.0, 0.0)) .AutoWidth() [ ProjectHandle->CreatePropertyNameWidget() ] + SHorizontalBox::Slot() .Padding(FMargin(2.0, 0.0)) .MinWidth(80.f) [ ProjectHandle->CreatePropertyValueWidget() ] ]
```

<a id="sym-77356"></a>

## FLiveLinkHubClientTextFilterCustomization::CustomizeHeader::__anon338aaadd0102

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Settings/LiveLinkHubClientTextFilterCustomization.h, строка 45 · function

```
FLiveLinkHubClientTextFilterCustomization::CustomizeHeader::__anon338aaadd0102()
```

Лямбда AST · строки 45–45

```
45 Захват лямбды — []
45 Вызывает GetMutableDefault<ULiveLinkHubUserSettings>()->PostUpdateClientFilters()
```

<a id="sym-77357"></a>

## FLiveLinkHubClientTextFilterCustomization::CustomizeChildren

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Settings/LiveLinkHubClientTextFilterCustomization.h, строка 94 · function

```
void FLiveLinkHubClientTextFilterCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 94–97

```
95 Пустое тело функции.
```

<a id="sym-77358"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Settings/LiveLinkHubMediaProfileHandler.cpp, строка 20 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogLiveLinkHubMediaProfile,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-77359"></a>

## FLiveLinkHubMediaProfileHandler::FLiveLinkHubMediaProfileHandler

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Settings/LiveLinkHubMediaProfileHandler.cpp, строка 22 · function

```
FLiveLinkHubMediaProfileHandler::FLiveLinkHubMediaProfileHandler()
```

AST · строки 22–38

```
24 Вызывает RegisterExtraDataHandler()
28 Записывает в MediaProfileChangedHandle значение IMediaProfileManager::Get().OnMediaProfileChanged().AddRaw( this, &FLiveLinkHubMediaProfileHandler::OnMediaProfileChanged)
34 Объявляет — UMediaProfile* DefaultProfile = CreateTransientMediaProfile();
35 Вызывает GetMutableDefault<UMediaProfileSettings>()->FillDefaultMediaSourceProxies(DefaultProfile->NumMediaSources(), false)
36 Вызывает GetMutableDefault<UMediaProfileSettings>()->FillDefaultMediaOutputProxies(DefaultProfile->NumMediaOutputs(), false)
37 Вызывает IMediaProfileManager::Get().SetCurrentMediaProfile(DefaultProfile)
```

<a id="sym-77360"></a>

## FLiveLinkHubMediaProfileHandler::~FLiveLinkHubMediaProfileHandler

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Settings/LiveLinkHubMediaProfileHandler.cpp, строка 40 · function

```
FLiveLinkHubMediaProfileHandler::~FLiveLinkHubMediaProfileHandler()
```

AST · строки 40–49

```
42 Если (MediaProfileChangedHandle.IsValid() && FModuleManager::Get().IsModuleLoaded(TEXT("MediaProfile")))
45   Вызывает IMediaProfileManager::Get().OnMediaProfileChanged().Remove(MediaProfileChangedHandle)
48 Вызывает UnregisterExtraDataHandler()
```

<a id="sym-77361"></a>

## FLiveLinkHubMediaProfileHandler::GetExtraDataClass

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Settings/LiveLinkHubMediaProfileHandler.cpp, строка 51 · function

```
TSubclassOf<ULiveLinkHubSessionExtraData> FLiveLinkHubMediaProfileHandler::GetExtraDataClass() const
```

Возвращает результат ULiveLinkHubSessionExtraData_MediaProfile::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 51–54

```
53 Возвращает ULiveLinkHubSessionExtraData_MediaProfile::StaticClass()
```

<a id="sym-77362"></a>

## FLiveLinkHubMediaProfileHandler::OnExtraDataSessionSaving

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Settings/LiveLinkHubMediaProfileHandler.cpp, строка 56 · function

```
void FLiveLinkHubMediaProfileHandler::OnExtraDataSessionSaving(ULiveLinkHubSessionExtraData * InExtraData)
```

AST · строки 56–135

```
58 Объявляет — ULiveLinkHubSessionExtraData_MediaProfile* MediaProfileData = CastChecked<ULiveLinkHubSessionExtraData_MediaProfile>(InExtraData);
60 Объявляет — FLiveLinkHubMediaProfilePreset& Preset = MediaProfileData->MediaProfilePreset;
63 Вызывает Preset.MediaSources.Empty()
64 Вызывает Preset.MediaSourceLabels.Empty()
65 Вызывает Preset.MediaOutputs.Empty()
66 Вызывает Preset.MediaOutputLabels.Empty()
67 Записывает в Preset.TimecodeProvider значение nullptr
68 Записывает в Preset.CustomTimeStep значение nullptr
69 Записывает в Preset.bOverrideTimecodeProvider значение false
70 Записывает в Preset.bOverrideCustomTimeStep значение false
72 Объявляет — UMediaProfile* Profile = IMediaProfileManager::Get().GetCurrentMediaProfile();
73 Если (!Profile)
75   Завершает вызов без значения
81 Цикл — for (int32 i = 0; i < Profile->NumMediaSources(); ++i)
83   Объявляет — UMediaSource* Source = Profile->GetMediaSource(i);
84   Если (Source && Source->GetOuter() == Profile)
86     Если (UMediaSource* DuplicatedSource = DuplicateObject<UMediaSource>(Source, InExtraData))
88       Вызывает Preset.MediaSources.Add(DuplicatedSource)
89       Вызывает Preset.MediaSourceLabels.Add(Profile->GetLabelForMediaSource(i))
91     Иначе
93       Вызывает UE_LOG(LogLiveLinkHubMediaProfile, Warning, TEXT("Failed to duplicate media source at index %d for session save."), i)
99 Цикл — for (int32 i = 0; i < Profile->NumMediaOutputs(); ++i)
101   Объявляет — UMediaOutput* Output = Profile->GetMediaOutput(i);
102   Если (Output && Output->GetOuter() == Profile)
104     Если (UMediaOutput* DuplicatedOutput = DuplicateObject<UMediaOutput>(Output, InExtraData))
106       Вызывает Preset.MediaOutputs.Add(DuplicatedOutput)
107       Вызывает Preset.MediaOutputLabels.Add(Profile->GetLabelForMediaOutput(i))
109     Иначе
111       Вызывает UE_LOG(LogLiveLinkHubMediaProfile, Warning, TEXT("Failed to duplicate media output at index %d for session save."), i)
117 Если (UTimecodeProvider* TC = Profile->GetTimecodeProvider())
119   Записывает в Preset.TimecodeProvider значение DuplicateObject<UTimecodeProvider>(TC, InExtraData)
123 Если (UEngineCustomTimeStep* CTS = Profile->GetCustomTimeStep())
125   Записывает в Preset.CustomTimeStep значение DuplicateObject<UEngineCustomTimeStep>(CTS, InExtraData)
129 Записывает в Preset.bOverrideTimecodeProvider значение Profile->bOverrideTimecodeProvider
130 Записывает в Preset.bOverrideCustomTimeStep значение Profile->bOverrideCustomTimeStep
132 Вызывает UE_LOG(LogLiveLinkHubMediaProfile, Log, TEXT("Saved media profile: %d sources, %d outputs, TC override=%d, CTS override=%d"), Preset.MediaSources.Num(), Preset.MediaOutputs.Num(), Preset.bOverrideTimecodeProvider, Preset.bOverrideCustomTimeStep)
```

<a id="sym-77363"></a>

## FLiveLinkHubMediaProfileHandler::OnExtraDataSessionLoaded

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Settings/LiveLinkHubMediaProfileHandler.cpp, строка 137 · function

```
void FLiveLinkHubMediaProfileHandler::OnExtraDataSessionLoaded(const ULiveLinkHubSessionExtraData * InExtraData)
```

AST · строки 137–268

```
142 Если (UMediaProfile* OldProfile = IMediaProfileManager::Get().GetCurrentMediaProfile())
144   Если (GEditor)
146     Если (GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->CloseAllEditorsForAsset(OldProfile) > 0)
148       Записывает в bEditorWasOpenBeforeClear значение true
154 Вызывает IMediaProfileManager::Get().SetCurrentMediaProfile(nullptr)
155 Вызывает TransientMediaProfile.Reset()
157 Если (!InExtraData)
160   Вызывает RestoreDefaultProfile()
161   Завершает вызов без значения
164 Объявляет — const ULiveLinkHubSessionExtraData_MediaProfile* MediaProfileData = Cast<ULiveLinkHubSessionExtraData_MediaProfile>(InExtraData);
167 Если (!MediaProfileData)
169   Вызывает RestoreDefaultProfile()
170   Завершает вызов без значения
173 Объявляет — const FLiveLinkHubMediaProfilePreset& Preset = MediaProfileData->MediaProfilePreset;
176 Если (Preset.MediaSources.Num() == 0 && Preset.MediaOutputs.Num() == 0 && !Preset.TimecodeProvider && !Preset.CustomTimeStep && !Preset.bOverrideTimecodeProvider && !Preset.bOverrideCustomTimeStep)
180   Вызывает RestoreDefaultProfile()
181   Завершает вызов без значения
185 Объявляет — UMediaProfile* Profile = CreateTransientMediaProfile();
189 Цикл — for (int32 i = 0; i < Preset.MediaSources.Num(); ++i)
191   Объявляет — UMediaSource* Source = Preset.MediaSources[i];
192   Если (Source)
194     Если (UMediaSource* DuplicatedSource = DuplicateObject<UMediaSource>(Source, Profile))
196       Вызывает Profile->AddMediaSource(DuplicatedSource)
199       Если (Preset.MediaSourceLabels.IsValidIndex(i))
201         Вызывает Profile->SetLabelForMediaSource(Profile->NumMediaSources() - 1, Preset.MediaSourceLabels[i])
204     Иначе
206       Вызывает UE_LOG(LogLiveLinkHubMediaProfile, Warning, TEXT("Failed to duplicate media source '%s' during session restore."), *Source->GetName())
212 Цикл — for (int32 i = 0; i < Preset.MediaOutputs.Num(); ++i)
214   Объявляет — UMediaOutput* Output = Preset.MediaOutputs[i];
215   Если (Output)
217     Если (UMediaOutput* DuplicatedOutput = DuplicateObject<UMediaOutput>(Output, Profile))
219       Вызывает Profile->AddMediaOutput(DuplicatedOutput)
222       Если (Preset.MediaOutputLabels.IsValidIndex(i))
224         Вызывает Profile->SetLabelForMediaOutput(Profile->NumMediaOutputs() - 1, Preset.MediaOutputLabels[i])
227     Иначе
229       Вызывает UE_LOG(LogLiveLinkHubMediaProfile, Warning, TEXT("Failed to duplicate media output '%s' during session restore."), *Output->GetName())
235 Если (Preset.TimecodeProvider)
237   Записывает в Profile->TimecodeProvider значение DuplicateObject<UTimecodeProvider>(Preset.TimecodeProvider, Profile)
239 Записывает в Profile->bOverrideTimecodeProvider значение Preset.bOverrideTimecodeProvider
241 Если (Preset.CustomTimeStep)
243   Записывает в Profile->CustomTimeStep значение DuplicateObject<UEngineCustomTimeStep>(Preset.CustomTimeStep, Profile)
245 Записывает в Profile->bOverrideCustomTimeStep значение Preset.bOverrideCustomTimeStep
248 Вызывает EnsureDefaultTimingInstances(Profile)
253 Вызывает GetMutableDefault<UMediaProfileSettings>()->FillDefaultMediaSourceProxies(Profile->NumMediaSources(), false)
254 Вызывает GetMutableDefault<UMediaProfileSettings>()->FillDefaultMediaOutputProxies(Profile->NumMediaOutputs(), false)
257 Вызывает IMediaProfileManager::Get().SetCurrentMediaProfile(Profile)
259 Вызывает UE_LOG(LogLiveLinkHubMediaProfile, Log, TEXT("Restored media profile: %d sources, %d outputs"), Profile->NumMediaSources(), Profile->NumMediaOutputs())
263 Если (bEditorWasOpenBeforeClear && GEditor)
265   Записывает в bEditorWasOpenBeforeClear значение false
266   Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(Profile)
```

<a id="sym-77364"></a>

## FLiveLinkHubMediaProfileHandler::RestoreDefaultProfile

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Settings/LiveLinkHubMediaProfileHandler.cpp, строка 270 · function

```
void FLiveLinkHubMediaProfileHandler::RestoreDefaultProfile()
```

AST · строки 270–278

```
274 Объявляет — UMediaProfile* DefaultProfile = CreateTransientMediaProfile();
275 Вызывает GetMutableDefault<UMediaProfileSettings>()->FillDefaultMediaSourceProxies(DefaultProfile->NumMediaSources(), false)
276 Вызывает GetMutableDefault<UMediaProfileSettings>()->FillDefaultMediaOutputProxies(DefaultProfile->NumMediaOutputs(), false)
277 Вызывает IMediaProfileManager::Get().SetCurrentMediaProfile(DefaultProfile)
```

<a id="sym-77365"></a>

## FLiveLinkHubMediaProfileHandler::OnMediaProfileChanged

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Settings/LiveLinkHubMediaProfileHandler.cpp, строка 280 · function

```
void FLiveLinkHubMediaProfileHandler::OnMediaProfileChanged(UMediaProfile * PreviousProfile,UMediaProfile * NewProfile)
```

AST · строки 280–294

```
282 Если (!NewProfile)
284   Завершает вызов без значения
289 Если (NewProfile->GetPackage() == GetTransientPackage() && NewProfile != TransientMediaProfile.Get())
291   Записывает в TransientMediaProfile значение TStrongObjectPtr<UMediaProfile>(NewProfile)
292   Вызывает EnsureDefaultTimingInstances(NewProfile)
```

<a id="sym-77366"></a>

## FLiveLinkHubMediaProfileHandler::EnsureDefaultTimingInstances

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Settings/LiveLinkHubMediaProfileHandler.cpp, строка 296 · function

```
void FLiveLinkHubMediaProfileHandler::EnsureDefaultTimingInstances(UMediaProfile * Profile)
```

AST · строки 296–317

```
298 Если (!Profile)
300   Завершает вызов без значения
306 Если (!Profile->TimecodeProvider)
308   Записывает в Profile->TimecodeProvider значение NewObject<USystemTimeTimecodeProvider>(Profile)
309   Записывает в Profile->bOverrideTimecodeProvider значение true
312 Если (!Profile->CustomTimeStep)
314   Записывает в Profile->CustomTimeStep значение NewObject<UTimecodeCustomTimeStep>(Profile)
315   Записывает в Profile->bOverrideCustomTimeStep значение true
```

<a id="sym-77367"></a>

## FLiveLinkHubMediaProfileHandler::CreateTransientMediaProfile

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Settings/LiveLinkHubMediaProfileHandler.cpp, строка 319 · function

```
UMediaProfile * FLiveLinkHubMediaProfileHandler::CreateTransientMediaProfile()
```

AST · строки 319–329

```
321 Вызывает TransientMediaProfile.Reset()
323 Объявляет — UMediaProfile* Profile = NewObject<UMediaProfile>(GetTransientPackage());
325 Вызывает EnsureDefaultTimingInstances(Profile)
327 Записывает в TransientMediaProfile значение TStrongObjectPtr<UMediaProfile>(Profile)
328 Возвращает Profile
```

<a id="sym-77368"></a>

## FLiveLinkHubMediaProfileHandler::FLiveLinkHubMediaProfileHandler

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Settings/LiveLinkHubMediaProfileHandler.h, строка 31 · prototype

```
FLiveLinkHubMediaProfileHandler::FLiveLinkHubMediaProfileHandler()
```

[Разбор связанной реализации](symbols-0078.md#sym-77359)

<a id="sym-77369"></a>

## FLiveLinkHubMediaProfileHandler::~FLiveLinkHubMediaProfileHandler

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Settings/LiveLinkHubMediaProfileHandler.h, строка 32 · prototype

```
FLiveLinkHubMediaProfileHandler::~FLiveLinkHubMediaProfileHandler()
```

[Разбор связанной реализации](symbols-0078.md#sym-77360)

<a id="sym-77370"></a>

## FLiveLinkHubMediaProfileHandler::GetExtraDataClass

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Settings/LiveLinkHubMediaProfileHandler.h, строка 35 · prototype

```
TSubclassOf<ULiveLinkHubSessionExtraData> FLiveLinkHubMediaProfileHandler::GetExtraDataClass() const
```

[Разбор связанной реализации](symbols-0078.md#sym-77361)

Комментарий исходника

```
~ Begin ILiveLinkHubSessionExtraDataHandler interface
```

<a id="sym-77371"></a>

## FLiveLinkHubMediaProfileHandler::OnExtraDataSessionSaving

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Settings/LiveLinkHubMediaProfileHandler.h, строка 36 · prototype

```
void FLiveLinkHubMediaProfileHandler::OnExtraDataSessionSaving(ULiveLinkHubSessionExtraData * InExtraData)
```

[Разбор связанной реализации](symbols-0078.md#sym-77362)

<a id="sym-77372"></a>

## FLiveLinkHubMediaProfileHandler::OnExtraDataSessionLoaded

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Settings/LiveLinkHubMediaProfileHandler.h, строка 37 · prototype

```
void FLiveLinkHubMediaProfileHandler::OnExtraDataSessionLoaded(const ULiveLinkHubSessionExtraData * InExtraData)
```

[Разбор связанной реализации](symbols-0078.md#sym-77363)

<a id="sym-77373"></a>

## FLiveLinkHubMediaProfileHandler::CreateTransientMediaProfile

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Settings/LiveLinkHubMediaProfileHandler.h, строка 42 · prototype

```
UMediaProfile * FLiveLinkHubMediaProfileHandler::CreateTransientMediaProfile()
```

[Разбор связанной реализации](symbols-0078.md#sym-77367)

Комментарий исходника

```
Create a fresh transient UMediaProfile in the transient package with default TC/CTS.
```

<a id="sym-77374"></a>

## FLiveLinkHubMediaProfileHandler::EnsureDefaultTimingInstances

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Settings/LiveLinkHubMediaProfileHandler.h, строка 45 · prototype

```
void FLiveLinkHubMediaProfileHandler::EnsureDefaultTimingInstances(UMediaProfile * Profile)
```

[Разбор связанной реализации](symbols-0078.md#sym-77366)

Комментарий исходника

```
Populates default timecode provider and custom time step on a profile if they are null.
```

<a id="sym-77375"></a>

## FLiveLinkHubMediaProfileHandler::RestoreDefaultProfile

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Settings/LiveLinkHubMediaProfileHandler.h, строка 48 · prototype

```
void FLiveLinkHubMediaProfileHandler::RestoreDefaultProfile()
```

[Разбор связанной реализации](symbols-0078.md#sym-77364)

Комментарий исходника

```
Recreate a fresh default transient profile when no saved state is available.
```

<a id="sym-77376"></a>

## FLiveLinkHubMediaProfileHandler::OnMediaProfileChanged

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Settings/LiveLinkHubMediaProfileHandler.h, строка 51 · prototype

```
void FLiveLinkHubMediaProfileHandler::OnMediaProfileChanged(UMediaProfile * PreviousProfile,UMediaProfile * NewProfile)
```

[Разбор связанной реализации](symbols-0078.md#sym-77365)

Комментарий исходника

```
Called when the active MediaProfile changes. Adopts externally-created transient profiles.
```

<a id="sym-77377"></a>

## ULiveLinkHubSettings::PostEditChangeProperty

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Settings/LiveLinkHubSettings.cpp, строка 15 · function

```
void ULiveLinkHubSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 15–22

```
17 Вызывает UObject::PostEditChangeProperty(PropertyChangedEvent)
18 Если (PropertyChangedEvent.GetPropertyName() == GET_MEMBER_NAME_CHECKED(ULiveLinkHubSettings, FilenameTemplate))
20   Вызывает CalculateExampleOutput()
```

<a id="sym-77378"></a>

## ULiveLinkHubSettings::ULiveLinkHubSettings

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Settings/LiveLinkHubSettings.cpp, строка 24 · function

```
ULiveLinkHubSettings::ULiveLinkHubSettings()
```

AST · строки 24–26

```
25 Пустое тело функции.
```

<a id="sym-77379"></a>

## ULiveLinkHubSettings::PostInitProperties

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Settings/LiveLinkHubSettings.cpp, строка 28 · function

```
void ULiveLinkHubSettings::PostInitProperties()
```

Передаёт управление Super::PostInitProperties без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 28–31

```
30 Вызывает Super::PostInitProperties()
```

<a id="sym-77380"></a>

## ULiveLinkHubSettings::CalculateExampleOutput

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Settings/LiveLinkHubSettings.cpp, строка 33 · function

```
void ULiveLinkHubSettings::CalculateExampleOutput()
```

AST · строки 33–49

```
35 Если (const TObjectPtr<ULiveLinkHubNamingTokens> Tokens = GetNamingTokens())
37   Объявляет — FNamingTokenFilterArgs Filter;
38   Вызывает Filter.AdditionalNamespacesToInclude.Add(Tokens->GetNamespace())
40   Вызывает check(GEngine)
41   Объявляет — const FNamingTokenResultData TemplateData = GEngine->GetEngineSubsystem<UNamingTokensEngineSubsystem>()->EvaluateTokenString( GetDefault<ULiveLinkHubSettings>()->FilenameTemplate, Filter);
43   Записывает в FilenameOutput значение TemplateData.EvaluatedText.ToString()
45 Иначе
47   Записывает в FilenameOutput значение GetDefault<ULiveLinkHubSettings>()->FilenameTemplate
```

<a id="sym-77381"></a>

## ULiveLinkHubSettings::GetNamingTokens

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Settings/LiveLinkHubSettings.cpp, строка 51 · function

```
TObjectPtr<ULiveLinkHubNamingTokens> ULiveLinkHubSettings::GetNamingTokens() const
```

AST · строки 51–61

```
53 Если (NamingTokens == nullptr)
55   Записывает в NamingTokens значение NewObject<ULiveLinkHubNamingTokens>(const_cast<ULiveLinkHubSettings*>(this), ULiveLinkHubNamingTokens::StaticClass())
57   Вызывает NamingTokens->CreateDefaultTokens()
60 Возвращает NamingTokens
```

<a id="sym-77382"></a>

## ULiveLinkHubUserSettings::PostInitProperties

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Settings/LiveLinkHubSettings.cpp, строка 63 · function

```
void ULiveLinkHubUserSettings::PostInitProperties()
```

AST · строки 63–70

```
65 Вызывает Super::PostInitProperties()
68 Объявляет — UE::TWriteScopeLock Lock{ FiltersLock };
69 Записывает в CurrentFilterPreset_ThreadSafe значение CurrentPreset
```

<a id="sym-77383"></a>

## ULiveLinkHubUserSettings::CacheRecentConfig

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Settings/LiveLinkHubSettings.cpp, строка 72 · function

```
void ULiveLinkHubUserSettings::CacheRecentConfig(const FString & SavePath)
```

AST · строки 72–86

```
74 Записывает в LastConfigDirectory значение FPaths::GetPath(SavePath)
77 Вызывает RecentConfigs.Remove(SavePath)
78 Вызывает RecentConfigs.Add(SavePath)
80 Если (RecentConfigs.Num() >= MaxNumberOfRecentConfigs && MaxNumberOfRecentConfigs > 0)
82   Вызывает RecentConfigs.RemoveAt(0, EAllowShrinking::No)
85 Вызывает SaveConfig()
```

<a id="sym-77384"></a>

## ULiveLinkHubUserSettings::GetRecentConfigFiles

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Settings/LiveLinkHubSettings.cpp, строка 88 · function

```
TArray<FLiveLinkHubSessionFile> ULiveLinkHubUserSettings::GetRecentConfigFiles()
```

AST · строки 88–102

```
91 Объявляет — const bool bRemovedElement = RecentConfigs.RemoveAll([](const FString& FilePath) { return !FPaths::FileExists(FilePath); }) > 0;
92 Если (bRemovedElement)
94   Вызывает SaveConfig()
97 Объявляет — TArray<FLiveLinkHubSessionFile> Files;
98 Вызывает Algo::Transform(RecentConfigs, Files, UE_PROJECTION(FLiveLinkHubSessionFile))
99 Вызывает Algo::Reverse(Files)
101 Возвращает Files
```

<a id="sym-77385"></a>

## ULiveLinkHubUserSettings::GetRecentConfigFiles::__anone32742060102

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Settings/LiveLinkHubSettings.cpp, строка 91 · function

```
ULiveLinkHubUserSettings::GetRecentConfigFiles::__anone32742060102(const FString& FilePath)
```

Лямбда AST · строки 91–91

```
91 Захват лямбды — []
91 Возвращает !FPaths::FileExists(FilePath)
```

<a id="sym-77386"></a>

## ULiveLinkHubUserSettings::SaveCurrentPreset

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Settings/LiveLinkHubSettings.cpp, строка 104 · function

```
void ULiveLinkHubUserSettings::SaveCurrentPreset()
```

AST · строки 104–116

```
106 Перебор — for (FLiveLinkHubClientFilterPreset& Preset : FilterPresets)
108   Если (Preset.PresetName == CurrentPreset.PresetName)
110     Записывает в Preset значение CurrentPreset
111     Выходит из ближайшего цикла или switch — break;
115 Вызывает SaveConfig()
```

<a id="sym-77387"></a>

## ULiveLinkHubUserSettings::SavePresetAs

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Settings/LiveLinkHubSettings.cpp, строка 118 · function

```
void ULiveLinkHubUserSettings::SavePresetAs(const FString & PresetName)
```

AST · строки 118–129

```
120 Записывает в FilterPresets.Add_GetRef(CurrentPreset).PresetName значение PresetName
121 Записывает в CurrentPreset.PresetName значение PresetName
124 Объявляет — UE::TWriteScopeLock Lock{ FiltersLock };
125 Записывает в CurrentFilterPreset_ThreadSafe значение CurrentPreset
128 Вызывает SaveConfig()
```

<a id="sym-77388"></a>

## ULiveLinkHubUserSettings::SaveClientsToPreset

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Settings/LiveLinkHubSettings.cpp, строка 131 · function

```
void ULiveLinkHubUserSettings::SaveClientsToPreset(const FString & InPresetName)
```

AST · строки 131–174

```
133 Объявляет — TArray<TPair<FString, FString>> IPAndProject;
134 Если (ILiveLinkHubClientsModel* ClientsModel = ILiveLinkHubClientsModel::Get())
136   Перебор — for (const FLiveLinkHubClientId& ClientId : ClientsModel->GetSessionClients())
138     Если (TOptional<FLiveLinkHubUEClientInfo> Info = ClientsModel->GetClientInfo(ClientId))
140       Если (!Info->IPAddress.IsEmpty())
142         Вызывает IPAndProject.Emplace(Info->IPAddress, Info->ProjectName)
148 Объявляет — FLiveLinkHubClientFilterPreset Preset;
149 Записывает в Preset.PresetName значение InPresetName
150 Вызывает Preset.Filters.Reserve(IPAndProject.Num())
151 Записывает в Preset.AutoConnectClients значение CurrentPreset.AutoConnectClients
153 Вызывает Algo::Transform(IPAndProject, Preset.Filters, [](const TPair<FString, FString>& IpAndProject) { return FLiveLinkHubClientTextFilter{ IpAndProject.Value, IpAndProject.Key, ELiveLinkHubClientFilterType::IP, ELiveLinkHubClientFilterBehavior::Include }; })
158 Объявляет — int32 Index = FilterPresets.IndexOfByPredicate([&InPresetName](const FLiveLinkHubClientFilterPreset& Preset) { return InPresetName == Preset.PresetName; });
159 Если (Index != INDEX_NONE)
161   Записывает в FilterPresets[Index] значение Preset
163 Иначе
165   Вызывает FilterPresets.Add(Preset)
168 Записывает в CurrentPreset значение Preset
170 Вызывает SaveConfig()
172 Объявляет — UE::TWriteScopeLock Lock{ FiltersLock };
173 Записывает в CurrentFilterPreset_ThreadSafe значение CurrentPreset
```

<a id="sym-77389"></a>

## ULiveLinkHubUserSettings::SaveClientsToPreset::__anone32742060202

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Settings/LiveLinkHubSettings.cpp, строка 154 · function

```
ULiveLinkHubUserSettings::SaveClientsToPreset::__anone32742060202(const TPair<FString, FString>& IpAndProject)
```

Лямбда AST · строки 154–156

```
153 Захват лямбды — []
155 Возвращает FLiveLinkHubClientTextFilter{ IpAndProject.Value, IpAndProject.Key, ELiveLinkHubClientFilterType::IP, ELiveLinkHubClientFilterBehavior::Include }
```

<a id="sym-77390"></a>

## ULiveLinkHubUserSettings::SaveClientsToPreset::__anone32742060302

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Settings/LiveLinkHubSettings.cpp, строка 158 · function

```
ULiveLinkHubUserSettings::SaveClientsToPreset::__anone32742060302(const FLiveLinkHubClientFilterPreset& Preset)
```

Лямбда AST · строки 158–158

```
158 Захват лямбды — [&InPresetName]
158 Возвращает InPresetName == Preset.PresetName
```

<a id="sym-77391"></a>

## ULiveLinkHubUserSettings::LoadFilterPreset

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Settings/LiveLinkHubSettings.cpp, строка 176 · function

```
void ULiveLinkHubUserSettings::LoadFilterPreset(const FString & PresetName)
```

AST · строки 176–191

```
178 Если (FLiveLinkHubClientFilterPreset* Preset = Algo::FindBy(FilterPresets, PresetName, &FLiveLinkHubClientFilterPreset::PresetName))
181   Объявляет — UE::TWriteScopeLock Lock{ FiltersLock };
182   Записывает в CurrentPreset значение *Preset
185   Вызывает PostUpdateClientFilters()
187 Иначе
189   Вызывает UE_LOGF(LogLiveLinkHub, Warning, "Could not find preset %ls.", *PresetName)
```

<a id="sym-77392"></a>

## ULiveLinkHubUserSettings::DeleteFilterPreset

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Settings/LiveLinkHubSettings.cpp, строка 193 · function

```
void ULiveLinkHubUserSettings::DeleteFilterPreset(const FString & PresetName)
```

AST · строки 193–204

```
195 Вызывает FilterPresets.RemoveAll([&PresetName](const FLiveLinkHubClientFilterPreset& InPreset) { return PresetName == InPreset.PresetName; })
196 Если (PresetName == CurrentPreset.PresetName)
198   Записывает в CurrentPreset значение FLiveLinkHubClientFilterPreset{}
200   Объявляет — UE::TWriteScopeLock Lock{ FiltersLock };
201   Записывает в CurrentFilterPreset_ThreadSafe значение CurrentPreset
203 Вызывает SaveConfig()
```

<a id="sym-77393"></a>

## ULiveLinkHubUserSettings::DeleteFilterPreset::__anone32742060402

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Settings/LiveLinkHubSettings.cpp, строка 195 · function

```
ULiveLinkHubUserSettings::DeleteFilterPreset::__anone32742060402(const FLiveLinkHubClientFilterPreset& InPreset)
```

Лямбда AST · строки 195–195

```
195 Захват лямбды — [&PresetName]
195 Возвращает PresetName == InPreset.PresetName
```

<a id="sym-77394"></a>

## ULiveLinkHubSettings::ULiveLinkHubSettings

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Settings/LiveLinkHubSettings.h, строка 29 · prototype

```
UE_API ULiveLinkHubSettings::ULiveLinkHubSettings()
```

[Разбор связанной реализации](symbols-0078.md#sym-77378)

<a id="sym-77395"></a>

## ULiveLinkHubSettings::PostInitProperties

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Settings/LiveLinkHubSettings.h, строка 31 · prototype

```
UE_API void ULiveLinkHubSettings::PostInitProperties()
```

[Разбор связанной реализации](symbols-0078.md#sym-77379)

<a id="sym-77396"></a>

## ULiveLinkHubSettings::CalculateExampleOutput

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Settings/LiveLinkHubSettings.h, строка 34 · prototype

```
UE_API void ULiveLinkHubSettings::CalculateExampleOutput()
```

[Разбор связанной реализации](symbols-0078.md#sym-77380)

Комментарий исходника

```
Parse templates and set example output fields.
```

<a id="sym-77397"></a>

## ULiveLinkHubSettings::GetNamingTokens

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Settings/LiveLinkHubSettings.h, строка 37 · prototype

```
UE_API TObjectPtr<ULiveLinkHubNamingTokens> ULiveLinkHubSettings::GetNamingTokens() const
```

[Разбор связанной реализации](symbols-0078.md#sym-77381)

Комментарий исходника

```
Get the naming tokens for Live Link Hub.
```

<a id="sym-77398"></a>

## ULiveLinkHubSettings::PostEditChangeProperty

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Settings/LiveLinkHubSettings.h, строка 41 · prototype

```
UE_API void ULiveLinkHubSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0078.md#sym-77377)

Комментарий исходника

```
~ Begin UObject interface
```

<a id="sym-77399"></a>

## ULiveLinkHubUserSettings::PostInitProperties

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Settings/LiveLinkHubSettings.h, строка 218 · prototype

```
void ULiveLinkHubUserSettings::PostInitProperties()
```

[Разбор связанной реализации](symbols-0078.md#sym-77382)

Комментарий исходника

```
~ UObject Interface
```

<a id="sym-77400"></a>

## ULiveLinkHubUserSettings::CacheRecentConfig

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Settings/LiveLinkHubSettings.h, строка 241 · prototype

```
void ULiveLinkHubUserSettings::CacheRecentConfig(const FString & SavePath)
```

[Разбор связанной реализации](symbols-0078.md#sym-77383)

Комментарий исходника

```
Call after an explicit config save or load to save it in the recent config file list.
```

<a id="sym-77401"></a>

## ULiveLinkHubUserSettings::GetRecentConfigFiles

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Settings/LiveLinkHubSettings.h, строка 244 · prototype

```
TArray<struct FLiveLinkHubSessionFile> ULiveLinkHubUserSettings::GetRecentConfigFiles()
```

[Разбор связанной реализации](symbols-0078.md#sym-77384)

Комментарий исходника

```
Get the most recent config / session files that were used in LiveLinkHub.
```

<a id="sym-77402"></a>

## ULiveLinkHubUserSettings::PostUpdateClientFilters

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Settings/LiveLinkHubSettings.h, строка 247 · function

```
void ULiveLinkHubUserSettings::PostUpdateClientFilters()
```

AST · строки 247–257

```
250 Объявляет — UE::TWriteScopeLock Lock{ FiltersLock };
251 Записывает в CurrentFilterPreset_ThreadSafe значение CurrentPreset
254 Вызывает OnFiltersModifiedDelegate.Broadcast()
256 Вызывает SaveConfig()
```

<a id="sym-77403"></a>

## ULiveLinkHubUserSettings::PostEditChangeProperty

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Settings/LiveLinkHubSettings.h, строка 260 · function

```
void ULiveLinkHubUserSettings::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

Передаёт управление PostUpdateClientFilters без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 260–263

```
262 Вызывает PostUpdateClientFilters()
```

<a id="sym-77404"></a>

## ULiveLinkHubUserSettings::GetAutoConnectMode

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Settings/LiveLinkHubSettings.h, строка 267 · function

```
ELiveLinkHubAutoConnectMode ULiveLinkHubUserSettings::GetAutoConnectMode() const
```

AST · строки 267–271

```
269 Объявляет — UE::TReadScopeLock Lock{ FiltersLock };
270 Возвращает CurrentFilterPreset_ThreadSafe.AutoConnectClients
```

<a id="sym-77405"></a>

## ULiveLinkHubUserSettings::SetAutoConnectMode

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Settings/LiveLinkHubSettings.h, строка 274 · function

```
void ULiveLinkHubUserSettings::SetAutoConnectMode(ELiveLinkHubAutoConnectMode Mode)
```

AST · строки 274–279

```
276 Записывает в CurrentPreset.AutoConnectClients значение Mode
278 Вызывает PostUpdateClientFilters()
```

<a id="sym-77406"></a>

## ULiveLinkHubUserSettings::SaveCurrentPreset

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Settings/LiveLinkHubSettings.h, строка 282 · prototype

```
void ULiveLinkHubUserSettings::SaveCurrentPreset()
```

[Разбор связанной реализации](symbols-0078.md#sym-77386)

Комментарий исходника

```
Save the current preset to the settings ini.
```

<a id="sym-77407"></a>

## ULiveLinkHubUserSettings::SavePresetAs

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Settings/LiveLinkHubSettings.h, строка 285 · prototype

```
void ULiveLinkHubUserSettings::SavePresetAs(const FString & PresetName)
```

[Разбор связанной реализации](symbols-0078.md#sym-77387)

Комментарий исходника

```
Save the current filters configuration as a new preset in the settings ini.
```

<a id="sym-77408"></a>

## ULiveLinkHubUserSettings::SaveClientsToPreset

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Settings/LiveLinkHubSettings.h, строка 288 · prototype

```
void ULiveLinkHubUserSettings::SaveClientsToPreset(const FString & InPresetName)
```

[Разбор связанной реализации](symbols-0078.md#sym-77388)

Комментарий исходника

```
Creates a preset of filters from the list of clients that are currently in the session.
```

<a id="sym-77409"></a>

## ULiveLinkHubUserSettings::GetFilterPresets

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Settings/LiveLinkHubSettings.h, строка 291 · function

```
const TArray<FLiveLinkHubClientFilterPreset> & ULiveLinkHubUserSettings::GetFilterPresets() const
```

Границы Ctags · строки 291–294

```
293 Возвращает FilterPresets
```

<a id="sym-77410"></a>

## ULiveLinkHubUserSettings::LoadFilterPreset

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Settings/LiveLinkHubSettings.h, строка 297 · prototype

```
void ULiveLinkHubUserSettings::LoadFilterPreset(const FString & PresetName)
```

[Разбор связанной реализации](symbols-0078.md#sym-77391)

Комментарий исходника

```
Applies a filter preset.
```

<a id="sym-77411"></a>

## ULiveLinkHubUserSettings::DeleteFilterPreset

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Settings/LiveLinkHubSettings.h, строка 300 · prototype

```
void ULiveLinkHubUserSettings::DeleteFilterPreset(const FString & PresetName)
```

[Разбор связанной реализации](symbols-0078.md#sym-77392)

Комментарий исходника

```
Deletes a filter preset.
```

<a id="sym-77412"></a>

## ULiveLinkHubUserSettings::GetClientFiltersData_AnyThread

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Settings/LiveLinkHubSettings.h, строка 303 · function

```
FLiveLinkHubClientFilterPreset ULiveLinkHubUserSettings::GetClientFiltersData_AnyThread()
```

AST · строки 303–307

```
305 Объявляет — UE::TReadScopeLock Lock{ FiltersLock };
306 Возвращает CurrentFilterPreset_ThreadSafe
```

<a id="sym-77413"></a>

## ULiveLinkHubUserSettings::DECLARE_TS_MULTICAST_DELEGATE

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Settings/LiveLinkHubSettings.h, строка 309 · prototype

```
ULiveLinkHubUserSettings::DECLARE_TS_MULTICAST_DELEGATE(FOnFiltersModified)
```

[Одноимённые определения макроса](macros.md#macro-374)

<a id="sym-77414"></a>

## FLiveLinkHubSettingsCustomization::MakeInstance

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Settings/LiveLinkHubSettingsCustomization.cpp, строка 16 · function

```
TSharedRef<IDetailCustomization> FLiveLinkHubSettingsCustomization::MakeInstance()
```

AST · строки 16–19

```
18 Возвращает MakeShared<FLiveLinkHubSettingsCustomization>()
```

<a id="sym-77415"></a>

## FLiveLinkHubSettingsCustomization::CustomizeDetails

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Settings/LiveLinkHubSettingsCustomization.cpp, строка 21 · function

```
void FLiveLinkHubSettingsCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 21–53

```
26 Вызывает GetMutableDefault<ULiveLinkHubSettings>()->CalculateExampleOutput()
28 Объявляет — const TSharedRef<IPropertyHandle> AutomaticTokensHandle = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(ULiveLinkHubSettings, AutomaticTokens));
29 Объявляет — IDetailPropertyRow* AutomaticTokensRow = DetailBuilder.EditDefaultProperty(AutomaticTokensHandle);
30 Вызывает check(AutomaticTokensRow)
32 Операция — AutomaticTokensRow->CustomWidget() .WholeRowContent() [ SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(0.f, 4.f) .AutoHeight() [ SNew(STextBlock) .Text(AutomaticTokensHandle->GetPropertyDisplayName()) .Font(IDetailLayoutBuilder::GetDetailFontBold()) ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SEditableText) .IsReadOnly(true) .Text_Raw(this, &FLiveLinkHubSettingsCustomization::GetDisplayTokenText) .Font(IDetailLayoutBuilder::GetDetailFont()) ] ]
```

<a id="sym-77416"></a>

## FLiveLinkHubSettingsCustomization::GetDisplayTokenText

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Settings/LiveLinkHubSettingsCustomization.cpp, строка 55 · function

```
FText FLiveLinkHubSettingsCustomization::GetDisplayTokenText() const
```

AST · строки 55–68

```
57 Объявляет — FString FormattedTokensString = TEXT("None");
58 Если (GEngine)
60   Объявляет — FNamingTokenFilterArgs Args;
61   Если (const TObjectPtr<ULiveLinkHubNamingTokens> Tokens = GetDefault<ULiveLinkHubSettings>()->GetNamingTokens())
63     Вызывает Args.AdditionalNamespacesToInclude.Add(Tokens->GetNamespace())
65   Записывает в FormattedTokensString значение GEngine->GetEngineSubsystem<UNamingTokensEngineSubsystem>()->GetFormattedTokensStringForDisplay(MoveTemp(Args))
67 Возвращает FText::FromString(FormattedTokensString)
```

<a id="sym-77417"></a>

## FLiveLinkHubSettingsCustomization::MakeInstance

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Settings/LiveLinkHubSettingsCustomization.h, строка 14 · prototype

```
TSharedRef<IDetailCustomization> FLiveLinkHubSettingsCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0078.md#sym-77414)

<a id="sym-77418"></a>

## FLiveLinkHubSettingsCustomization::CustomizeDetails

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Settings/LiveLinkHubSettingsCustomization.h, строка 15 · prototype

```
void FLiveLinkHubSettingsCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0078.md#sym-77415)

<a id="sym-77419"></a>

## FLiveLinkHubSettingsCustomization::GetDisplayTokenText

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Settings/LiveLinkHubSettingsCustomization.h, строка 18 · prototype

```
FText FLiveLinkHubSettingsCustomization::GetDisplayTokenText() const
```

[Разбор связанной реализации](symbols-0078.md#sym-77416)

<a id="sym-77420"></a>

## ULiveLinkHubTimeAndSyncSettings::PostEditChangeProperty

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Settings/LiveLinkHubTimeAndSyncSettings.h, строка 54 · function

```
void ULiveLinkHubTimeAndSyncSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 54–76

```
56 Объявляет — const FName PropertyName = (PropertyChangedEvent.MemberProperty != nullptr) ? PropertyChangedEvent.MemberProperty->GetFName() : NAME_None;
58 Если (PropertyName == GET_MEMBER_NAME_CHECKED(ULiveLinkHubTimeAndSyncSettings, bUseLiveLinkHubAsTimecodeSource))
60   Вызывает OnToggleTimecodeSettings()
62 Иначе
62   Если (PropertyName == GET_MEMBER_NAME_CHECKED(ULiveLinkHubTimeAndSyncSettings, bUseLiveLinkHubAsCustomTimeStepSource))
64     Вызывает OnToggleCustomTimeStepSettings()
66   Иначе
66     Если (PropertyName == GET_MEMBER_NAME_CHECKED(ULiveLinkHubTimeAndSyncSettings, PreferredClientEvaluationMode))
68       Если (const TSharedPtr<FLiveLinkHub> Hub = FLiveLinkHub::Get())
70         Если (const TSharedPtr<FLiveLinkHubProvider> LiveLinkProvider = Hub->GetLiveLinkProvider())
72           Вызывает LiveLinkProvider->UpdateSourceEvaluationMode(PreferredClientEvaluationMode)
```

<a id="sym-77421"></a>

## ULiveLinkHubTimeAndSyncSettings::OnToggleTimecodeSettings

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Settings/LiveLinkHubTimeAndSyncSettings.h, строка 81 · function

```
void ULiveLinkHubTimeAndSyncSettings::OnToggleTimecodeSettings()
```

AST · строки 81–95

```
83 Если (const TSharedPtr<FLiveLinkHubProvider> LiveLinkProvider = FLiveLinkHub::Get()->GetLiveLinkProvider())
85   Если (bUseLiveLinkHubAsTimecodeSource)
88     Вызывает LiveLinkProvider->UpdateTimecodeSettings(UE::LiveLinkHubTimingUtils::Private::GetTimecodeSettingsFromActiveProfile())
90   Иначе
92     Вызывает LiveLinkProvider->ResetTimecodeSettings()
```

<a id="sym-77422"></a>

## ULiveLinkHubTimeAndSyncSettings::OnToggleCustomTimeStepSettings

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Settings/LiveLinkHubTimeAndSyncSettings.h, строка 98 · function

```
void ULiveLinkHubTimeAndSyncSettings::OnToggleCustomTimeStepSettings()
```

AST · строки 98–112

```
100 Если (const TSharedPtr<FLiveLinkHubProvider> LiveLinkProvider = FLiveLinkHub::Get()->GetLiveLinkProvider())
102   Если (bUseLiveLinkHubAsCustomTimeStepSource)
105     Вызывает LiveLinkProvider->UpdateCustomTimeStepSettings(UE::LiveLinkHubTimingUtils::Private::GetCustomTimeStepSettingsFromActiveProfile())
107   Иначе
109     Вызывает LiveLinkProvider->ResetCustomTimeStepSettings()
```

<a id="sym-77423"></a>

## UE::LiveLinkHubTimingUtils::Private::GetTimecodeSettingsFromActiveProfile

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Settings/LiveLinkHubTimingUtils.cpp, строка 16 · function

```
FLiveLinkHubTimecodeSettings UE::LiveLinkHubTimingUtils::Private::GetTimecodeSettingsFromActiveProfile()
```

Границы Ctags · строки 16–32

```
18 Объявляет — UMediaProfile* Profile = IMediaProfileManager::Get().GetCurrentMediaProfile();
19 Если (!Profile)
21   Возвращает FLiveLinkHubTimecodeSettings()
24 Объявляет — FLiveLinkHubTimecodeSettings Settings = FLiveLinkHubTimecodeSettings::FromTimecodeProvider(Profile->GetTimecodeProvider());
26 Если (PlaybackEvaluationOverride.IsSet())
28   Записывает в Settings.OverrideEvaluationType значение PlaybackEvaluationOverride
31 Возвращает Settings
```

<a id="sym-77424"></a>

## UE::LiveLinkHubTimingUtils::Private::GetCustomTimeStepSettingsFromActiveProfile

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Settings/LiveLinkHubTimingUtils.cpp, строка 34 · function

```
FLiveLinkHubCustomTimeStepSettings UE::LiveLinkHubTimingUtils::Private::GetCustomTimeStepSettingsFromActiveProfile()
```

Границы Ctags · строки 34–46

```
36 Объявляет — UMediaProfile* Profile = IMediaProfileManager::Get().GetCurrentMediaProfile();
37 Если (!Profile)
39   Объявляет — FLiveLinkHubCustomTimeStepSettings Settings;
40   Записывает в Settings.Kind значение ELiveLinkHubCustomTimeStepKind::Reset
41   Записывает в Settings.bResetCustomTimeStep значение true
42   Возвращает Settings
45 Возвращает FLiveLinkHubCustomTimeStepSettings::FromCustomTimeStep(Profile->GetCustomTimeStep())
```

<a id="sym-77425"></a>

## UE::LiveLinkHubTimingUtils::Private::ClearMediaProfileCustomTimeStepFromEngine

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Settings/LiveLinkHubTimingUtils.cpp, строка 49 · function

```
void UE::LiveLinkHubTimingUtils::Private::ClearMediaProfileCustomTimeStepFromEngine()
```

Границы Ctags · строки 49–74

```
55 Если (!GEngine)
57   Завершает вызов без значения
60 Объявляет — UMediaProfile* ActiveProfile = IMediaProfileManager::Get().GetCurrentMediaProfile();
61 Если (!ActiveProfile)
63   Завершает вызов без значения
66 Объявляет — UEngineCustomTimeStep* ProfileCustomTimeStep = ActiveProfile->GetCustomTimeStep();
67 Если (ProfileCustomTimeStep && GEngine->GetCustomTimeStep() == ProfileCustomTimeStep)
69   Вызывает UE_LOGF(LogLiveLinkHub, Display, "Live Link Hub does not run as a genlock target — clearing MediaProfile custom time step '%ls' from GEngine.", *ProfileCustomTimeStep->GetName())
72   Вызывает GEngine->SetCustomTimeStep(nullptr)
```

<a id="sym-77426"></a>

## UE::LiveLinkHubTimingUtils::Private::BroadcastCurrentSettings

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Settings/LiveLinkHubTimingUtils.cpp, строка 76 · function

```
void UE::LiveLinkHubTimingUtils::Private::BroadcastCurrentSettings()
```

Границы Ctags · строки 76–97

```
78 Если (FLiveLinkHub::Get())
80   Если (const TSharedPtr<FLiveLinkHubProvider> LiveLinkProvider = FLiveLinkHub::Get()->GetLiveLinkProvider())
82     Если (const ULiveLinkHubTimeAndSyncSettings* Settings = GetDefault<ULiveLinkHubTimeAndSyncSettings>())
84       Если (Settings->bUseLiveLinkHubAsTimecodeSource)
86         Вызывает LiveLinkProvider->UpdateTimecodeSettings(GetTimecodeSettingsFromActiveProfile())
88       Если (Settings->bUseLiveLinkHubAsCustomTimeStepSource)
90         Вызывает LiveLinkProvider->UpdateCustomTimeStepSettings(GetCustomTimeStepSettingsFromActiveProfile())
96 Вызывает ClearMediaProfileCustomTimeStepFromEngine()
```

<a id="sym-77427"></a>

## UE::LiveLinkHubTimingUtils::Private::GetTimecodeSettingsFromActiveProfile

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Settings/LiveLinkHubTimingUtils.h, строка 16 · prototype

```
FLiveLinkHubTimecodeSettings UE::LiveLinkHubTimingUtils::Private::GetTimecodeSettingsFromActiveProfile()
```

[Разбор связанной реализации](symbols-0078.md#sym-77423)

Комментарий исходника

```
Read the active MediaProfile's timecode provider and convert to message settings. Returns NotDefined if no profile is active.
```

<a id="sym-77428"></a>

## UE::LiveLinkHubTimingUtils::Private::GetCustomTimeStepSettingsFromActiveProfile

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Settings/LiveLinkHubTimingUtils.h, строка 19 · prototype

```
FLiveLinkHubCustomTimeStepSettings UE::LiveLinkHubTimingUtils::Private::GetCustomTimeStepSettingsFromActiveProfile()
```

[Разбор связанной реализации](symbols-0078.md#sym-77424)

Комментарий исходника

```
Read the active MediaProfile's custom time step and convert to message settings. Returns reset settings if no profile is active.
```

<a id="sym-77429"></a>

## UE::LiveLinkHubTimingUtils::Private::BroadcastCurrentSettings

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Settings/LiveLinkHubTimingUtils.h, строка 22 · prototype

```
void UE::LiveLinkHubTimingUtils::Private::BroadcastCurrentSettings()
```

[Разбор связанной реализации](symbols-0078.md#sym-77426)

Комментарий исходника

```
Broadcasts current timecode settings to all connected clients if broadcasting is enabled. Called when the MediaProfile changes.
```

<a id="sym-77430"></a>

## UE::LiveLinkHubTimingUtils::Private::ClearMediaProfileCustomTimeStepFromEngine

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Settings/LiveLinkHubTimingUtils.h, строка 27 · prototype

```
void UE::LiveLinkHubTimingUtils::Private::ClearMediaProfileCustomTimeStepFromEngine()
```

[Разбор связанной реализации](symbols-0078.md#sym-77425)

Комментарий исходника

```
Clear GEngine's custom time step if it matches the one defined in the active MediaProfile.
```

<a id="sym-77431"></a>

## FLiveLinkSettingsCustomization::MakeInstance

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Settings/LiveLinkSettingsCustomization.cpp, строка 9 · function

```
TSharedRef<IDetailCustomization> FLiveLinkSettingsCustomization::MakeInstance()
```

AST · строки 9–12

```
11 Возвращает MakeShared<FLiveLinkSettingsCustomization>()
```

<a id="sym-77432"></a>

## FLiveLinkSettingsCustomization::CustomizeDetails

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Settings/LiveLinkSettingsCustomization.cpp, строка 14 · function

```
void FLiveLinkSettingsCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 14–18

```
17 Вызывает DetailBuilder.HideProperty(GET_MEMBER_NAME_CHECKED(ULiveLinkSettings, DefaultLiveLinkPreset))
```

<a id="sym-77433"></a>

## FLiveLinkSettingsCustomization::MakeInstance

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Settings/LiveLinkSettingsCustomization.h, строка 16 · prototype

```
TSharedRef<IDetailCustomization> FLiveLinkSettingsCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0078.md#sym-77431)

<a id="sym-77434"></a>

## FLiveLinkSettingsCustomization::CustomizeDetails

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Settings/LiveLinkSettingsCustomization.h, строка 17 · prototype

```
void FLiveLinkSettingsCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0078.md#sym-77432)

<a id="sym-77435"></a>

## FLiveLinkHubSubjectController::FLiveLinkHubSubjectController

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Subjects/LiveLinkHubSubjectController.h, строка 17 · function

```
FLiveLinkHubSubjectController::FLiveLinkHubSubjectController()
```

AST · строки 17–21

```
19 Объявляет — const FLiveLinkHubModule& LiveLinkHubModule = FModuleManager::Get().GetModuleChecked<FLiveLinkHubModule>("LiveLinkHub");
20 Вызывает LiveLinkHubModule.GetSessionManager()->OnActiveSessionChanged().AddRaw(this, &FLiveLinkHubSubjectController::OnActiveSessionChanged)
```

<a id="sym-77436"></a>

## FLiveLinkHubSubjectController::~FLiveLinkHubSubjectController

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Subjects/LiveLinkHubSubjectController.h, строка 23 · function

```
FLiveLinkHubSubjectController::~FLiveLinkHubSubjectController()
```

AST · строки 23–32

```
25 Если (const FLiveLinkHubModule* LiveLinkHubModule = FModuleManager::Get().GetModulePtr<FLiveLinkHubModule>("LiveLinkHub"))
27   Если (const TSharedPtr<ILiveLinkHubSessionManager> SessionManager = LiveLinkHubModule->GetSessionManager())
29     Вызывает SessionManager->OnActiveSessionChanged().RemoveAll(this)
```

<a id="sym-77437"></a>

## FLiveLinkHubSubjectController::MakeSubjectView

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Subjects/LiveLinkHubSubjectController.h, строка 35 · function

```
TSharedRef<SWidget> FLiveLinkHubSubjectController::MakeSubjectView()
```

Возвращает результат SAssignNew с аргументами SubjectsView, SLiveLinkHubSubjectView. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–38

```
37 Возвращает SAssignNew(SubjectsView, SLiveLinkHubSubjectView)
```

<a id="sym-77438"></a>

## FLiveLinkHubSubjectController::SetSubject

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Subjects/LiveLinkHubSubjectController.h, строка 41 · function

```
void FLiveLinkHubSubjectController::SetSubject(const FLiveLinkSubjectKey & Subject) const
```

AST · строки 41–47

```
43 Если (SubjectsView)
45   Вызывает SubjectsView->SetSubject(Subject)
```

<a id="sym-77439"></a>

## FLiveLinkHubSubjectController::OnActiveSessionChanged

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Subjects/LiveLinkHubSubjectController.h, строка 50 · function

```
void FLiveLinkHubSubjectController::OnActiveSessionChanged(const TSharedRef<ILiveLinkHubSession> & ActiveSession) const
```

AST · строки 50–56

```
52 Если (SubjectsView)
54   Вызывает SubjectsView->RefreshSubjectDetails(ActiveSession)
```

<a id="sym-77440"></a>

## SLiveLinkHubSubjectView::SLATE_BEGIN_ARGS

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Subjects/SLiveLinkHubSubjectView.h, строка 21 · function

```
SLiveLinkHubSubjectView::SLATE_BEGIN_ARGS(SLiveLinkHubSubjectView)
```

AST · строки 21–21

```
21 Пустое тело функции.
```

<a id="sym-77441"></a>

## SLiveLinkHubSubjectView::SLATE_ARGUMENT

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Subjects/SLiveLinkHubSubjectView.h, строка 22 · function

```
SLiveLinkHubSubjectView::SLATE_ARGUMENT(FLiveLinkSubjectKey,SubjectKey)
```

Границы Ctags · строки 22–38

```
28 Объявляет — ILiveLinkClient& LiveLinkClient = static_cast<ILiveLinkClient&>(IModularFeatures::Get().GetModularFeature<FLiveLinkClient>(ILiveLinkClient::ModularFeatureName));
29 Вызывает LiveLinkClient.OnLiveLinkSubjectRemoved().AddSP(this, &SLiveLinkHubSubjectView::OnSubjectRemoved)
31 Объявляет — constexpr bool bReadOnly = false;
32 Записывает в SubjectView значение UE::LiveLink::CreateSubjectsDetailsView(static_cast<FLiveLinkClient*>(&LiveLinkClient), bReadOnly)
34 Операция — ChildSlot [ SubjectView.ToSharedRef() ]
```

<a id="sym-77442"></a>

## SLiveLinkHubSubjectView::~SLiveLinkHubSubjectView

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Subjects/SLiveLinkHubSubjectView.h, строка 40 · function

```
SLiveLinkHubSubjectView::~SLiveLinkHubSubjectView()
```

AST · строки 40–47

```
42 Если (IModularFeatures::Get().IsModularFeatureAvailable(ILiveLinkClient::ModularFeatureName))
44   Объявляет — ILiveLinkClient& LiveLinkClient = static_cast<ILiveLinkClient&>(IModularFeatures::Get().GetModularFeature<FLiveLinkClient>(ILiveLinkClient::ModularFeatureName));
45   Вызывает LiveLinkClient.OnLiveLinkSubjectRemoved().RemoveAll(this)
```

<a id="sym-77443"></a>

## SLiveLinkHubSubjectView::RefreshSubjectDetails

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Subjects/SLiveLinkHubSubjectView.h, строка 50 · function

```
void SLiveLinkHubSubjectView::RefreshSubjectDetails(const TSharedPtr<class ILiveLinkHubSession> & ActiveSession)
```

Передаёт управление SetSubject с аргументами FLiveLinkSubjectKey{}. Сам вызов записан как отдельная инструкция.

AST · строки 50–53

```
52 Вызывает SetSubject(FLiveLinkSubjectKey{})
```

<a id="sym-77444"></a>

## SLiveLinkHubSubjectView::SetSubject

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Subjects/SLiveLinkHubSubjectView.h, строка 56 · function

```
void SLiveLinkHubSubjectView::SetSubject(const FLiveLinkSubjectKey & InSubjectKey)
```

AST · строки 56–60

```
58 Записывает в SubjectKey значение InSubjectKey
59 Вызывает SubjectView->SetSubjectKey(SubjectKey)
```

<a id="sym-77445"></a>

## SLiveLinkHubSubjectView::OnSubjectRemoved

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/Subjects/SLiveLinkHubSubjectView.h, строка 62 · function

```
void SLiveLinkHubSubjectView::OnSubjectRemoved(FLiveLinkSubjectKey InSubjectKey)
```

AST · строки 62–68

```
64 Если (InSubjectKey == SubjectKey)
66   Вызывает SetSubject(FLiveLinkSubjectKey{})
```

<a id="sym-77446"></a>

## SApplicationModeSwitcher::SLATE_BEGIN_ARGS

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Widgets/SApplicationModeSwitcher.h, строка 22 · function

```
SApplicationModeSwitcher::SLATE_BEGIN_ARGS(SApplicationModeSwitcher)
```

AST · строки 22–23

```
23 Пустое тело функции.
```

<a id="sym-77447"></a>

## SApplicationModeSwitcher::SLATE_END_ARGS

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Widgets/SApplicationModeSwitcher.h, строка 24 · function

```
SApplicationModeSwitcher::SLATE_END_ARGS()
```

Границы Ctags · строки 24–61

```
28 Операция — ChildSlot [ SNew(SComboButton) .ContentPadding(FMargin(2.0f, 3.0f, 2.0f, 3.0f)) .OnGetMenuContent(this, &SApplicationModeSwitcher::GetModeSwitcherContent) .ButtonContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SAssignNew(ActiveModeImage, SImage) .ColorAndOpacity(FSlateColor::UseForeground()) ] + SHorizontalBox::Slot() .Padding(FMargin(4.0f, 0.0f, 0.0f, 0.0f)) .AutoWidth() [ SAssignNew(ActiveModeDisplayName, STextBlock) ] ] ]
51 Если (TSharedPtr<FLiveLinkHub> LiveLinkHub = FLiveLinkHub::Get())
53   Вызывает LiveLinkHub->OnApplicationModeChanged().AddSP(this, &SApplicationModeSwitcher::OnAppModeChanged)
55   Если (TOptional<FLiveLinkHubAppModeInfo> AppModeInfo = LiveLinkHub->GetModeInfo(LiveLinkHub->GetCurrentMode()))
57     Вызывает ActiveModeImage->SetImage(AppModeInfo->Icon.GetIcon())
58     Вызывает ActiveModeDisplayName->SetText(AppModeInfo->DisplayName)
```

<a id="sym-77448"></a>

## SApplicationModeSwitcher::~SApplicationModeSwitcher

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Widgets/SApplicationModeSwitcher.h, строка 63 · function

```
SApplicationModeSwitcher::~SApplicationModeSwitcher()
```

AST · строки 63–69

```
65 Если (TSharedPtr<FLiveLinkHub> LiveLinkHub = FLiveLinkHub::Get())
67   Вызывает LiveLinkHub->OnApplicationModeChanged().RemoveAll(this)
```

<a id="sym-77449"></a>

## SApplicationModeSwitcher::GetModeSwitcherContent

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Widgets/SApplicationModeSwitcher.h, строка 73 · function

```
TSharedRef<SWidget> SApplicationModeSwitcher::GetModeSwitcherContent()
```

AST · строки 73–161

```
75 Объявляет — FMenuBuilder MenuBuilder(true, NULL);
77 Объявляет — TSharedPtr<FLiveLinkHub> LiveLinkHub = FLiveLinkHub::Get();
78 Объявляет — const TArray<FName> Modes = LiveLinkHub->GetApplicationModes();
79 Объявляет — const FName CurrentModeName = LiveLinkHub->GetCurrentMode();
81 Вызывает MenuBuilder.BeginSection("Layouts", LOCTEXT("LayoutsLabel", "Layouts"))
83 Перебор — for (FName Mode : Modes)
85   Если (Mode != CurrentModeName)
87     Если (TOptional<FLiveLinkHubAppModeInfo> AppModeInfo = LiveLinkHub->GetModeInfo(Mode))
90       Вызывает MenuBuilder.AddMenuEntry(AppModeInfo->DisplayName, AppModeInfo->DisplayName, AppModeInfo->Icon, FExecuteAction::CreateRaw(this, &SApplicationModeSwitcher::SetActiveMode, Mode))
95 Вызывает MenuBuilder.EndSection()
97 Вызывает MenuBuilder.BeginSection("UserLayouts", LOCTEXT("UserLayoutsLabel", "User Layouts"))
99 Объявляет — TArray<FString> UserLayouts = FLiveLinkHub::Get()->GetUserLayouts();
100 Перебор — for (const FString& Layout : UserLayouts)
102   Если (Layout != CurrentModeName)
104     Если (TOptional<FLiveLinkHubAppModeInfo> AppModeInfo = LiveLinkHub->GetModeInfo(*Layout))
107       Вызывает MenuBuilder.AddMenuEntry(AppModeInfo->DisplayName, AppModeInfo->DisplayName, AppModeInfo->Icon, FExecuteAction::CreateRaw(this, &SApplicationModeSwitcher::SetActiveMode, FName(Layout)))
112 Вызывает MenuBuilder.EndSection()
114 Вызывает MenuBuilder.AddSeparator()
116 Вызывает MenuBuilder.AddMenuEntry( INVTEXT("Save Layout As"), TAttribute<FText>(), FSlateIcon(), FUIAction(FExecuteAction::CreateLambda([]() { FLiveLinkHub::Get()->SaveLayoutAs(); })), NAME_None, EUserInterfaceActionType::Button )
125 Вызывает MenuBuilder.AddMenuEntry( INVTEXT("Load Layout"), TAttribute<FText>(), FSlateIcon(), FUIAction(FExecuteAction::CreateLambda([]() { FLiveLinkHub::Get()->LoadLayout(); })), NAME_None, EUserInterfaceActionType::Button )
134 Если (TOptional<FLiveLinkHubAppModeInfo> AppModeInfo = LiveLinkHub->GetModeInfo(CurrentModeName))
136   Если (!AppModeInfo->bUserLayout)
138     Вызывает MenuBuilder.AddMenuEntry( INVTEXT("Reset Current Layout"), TAttribute<FText>(), FSlateIcon(), FUIAction(FExecuteAction::CreateLambda([]() { FLiveLinkHub::Get()->ResetLayout(); })), NAME_None, EUserInterfaceActionType::Button )
149 Если (UserLayouts.Num())
151   Вызывает MenuBuilder.AddSubMenu( INVTEXT("Delete Layout"), TAttribute<FText>(), FNewMenuDelegate::CreateSP(this, &SApplicationModeSwitcher::CreateDeleteLayoutMenu), false, FSlateIcon() )
160 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-77450"></a>

## SApplicationModeSwitcher::GetModeSwitcherContent::__anond0a793650102

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Widgets/SApplicationModeSwitcher.h, строка 120 · function

```
SApplicationModeSwitcher::GetModeSwitcherContent::__anond0a793650102()
```

Лямбда AST · строки 120–120

```
120 Захват лямбды — []
120 Вызывает FLiveLinkHub::Get()->SaveLayoutAs()
```

<a id="sym-77451"></a>

## SApplicationModeSwitcher::GetModeSwitcherContent::__anond0a793650202

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Widgets/SApplicationModeSwitcher.h, строка 129 · function

```
SApplicationModeSwitcher::GetModeSwitcherContent::__anond0a793650202()
```

Лямбда AST · строки 129–129

```
129 Захват лямбды — []
129 Вызывает FLiveLinkHub::Get()->LoadLayout()
```

<a id="sym-77452"></a>

## SApplicationModeSwitcher::GetModeSwitcherContent::__anond0a793650302

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Widgets/SApplicationModeSwitcher.h, строка 142 · function

```
SApplicationModeSwitcher::GetModeSwitcherContent::__anond0a793650302()
```

Лямбда AST · строки 142–142

```
142 Захват лямбды — []
142 Вызывает FLiveLinkHub::Get()->ResetLayout()
```

<a id="sym-77453"></a>

## SApplicationModeSwitcher::SetActiveMode

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Widgets/SApplicationModeSwitcher.h, строка 164 · function

```
void SApplicationModeSwitcher::SetActiveMode(FName ModeName)
```

AST · строки 164–170

```
166 Если (TSharedPtr<FLiveLinkHub> LiveLinkHub = FLiveLinkHub::Get())
168   Вызывает LiveLinkHub->SetCurrentMode(ModeName)
```

<a id="sym-77454"></a>

## SApplicationModeSwitcher::OnAppModeChanged

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Widgets/SApplicationModeSwitcher.h, строка 173 · function

```
void SApplicationModeSwitcher::OnAppModeChanged(FName NewModeName) const
```

AST · строки 173–183

```
175 Если (TSharedPtr<FLiveLinkHub> LiveLinkHub = FLiveLinkHub::Get())
177   Если (TOptional<FLiveLinkHubAppModeInfo> AppModeInfo = LiveLinkHub->GetModeInfo(NewModeName))
179     Вызывает ActiveModeImage->SetImage(AppModeInfo->Icon.GetIcon())
180     Вызывает ActiveModeDisplayName->SetText(AppModeInfo->DisplayName)
```

<a id="sym-77455"></a>

## SApplicationModeSwitcher::CreateDeleteLayoutMenu

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Widgets/SApplicationModeSwitcher.h, строка 186 · function

```
void SApplicationModeSwitcher::CreateDeleteLayoutMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 186–206

```
188 Объявляет — TSharedPtr<FLiveLinkHub> LiveLinkHub = FLiveLinkHub::Get();
189 Объявляет — const FName CurrentModeName = LiveLinkHub->GetCurrentMode();
191 Объявляет — TArray<FString> UserLayouts = FLiveLinkHub::Get()->GetUserLayouts();
192 Перебор — for (const FString& Layout : UserLayouts)
194   Если (CurrentModeName != Layout)
196     Вызывает MenuBuilder.AddMenuEntry( FText::FromString(Layout), TAttribute<FText>(), FSlateIcon(), FUIAction(FExecuteAction::CreateLambda([Layout]() { FLiveLinkHub::Get()->DeleteUserLayout(Layout); })), NAME_None, EUserInterfaceActionType::Button )
```

<a id="sym-77456"></a>

## SApplicationModeSwitcher::CreateDeleteLayoutMenu::__anond0a793650402

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Widgets/SApplicationModeSwitcher.h, строка 200 · function

```
SApplicationModeSwitcher::CreateDeleteLayoutMenu::__anond0a793650402()
```

Лямбда AST · строки 200–200

```
200 Захват лямбды — [Layout]
200 Вызывает FLiveLinkHub::Get()->DeleteUserLayout(Layout)
```

<a id="sym-77457"></a>

## SLiveLinkHubMemoryStats::SLATE_BEGIN_ARGS

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Widgets/SLiveLinkHubMemoryStats.h, строка 24 · function

```
SLiveLinkHubMemoryStats::SLATE_BEGIN_ARGS(SLiveLinkHubMemoryStats)
```

AST · строки 24–25

```
25 Пустое тело функции.
```

<a id="sym-77458"></a>

## SLiveLinkHubMemoryStats::SLATE_END_ARGS

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Widgets/SLiveLinkHubMemoryStats.h, строка 26 · function

```
SLiveLinkHubMemoryStats::SLATE_END_ARGS()
```

Границы Ctags · строки 26–98

```
30 Операция — ChildSlot [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(FMargin(0.0, 0.0, 5.0, 0.0)) .AutoWidth() [ SNew(SHorizontalBox) .Visibility_Lambda([]() { return GetDefault<ULiveLinkHubSettings>()->bShowFrameRate ? EVisibility::Visible : EVisibility::Collapsed; }) + SHorizontalBox::Slot() .VAlign(VAlign_Bottom) .AutoWidth() [ SNew(STextBlock) .Font(FAppStyle::GetFontStyle(TEXT("MainFrame.DebugTools.LabelFont"))) .ColorAndOpacity(FLinearColor(0.3f, 0.3f, 0.3f)) .Text(LOCTEXT("FrameRateLabel", "FPS: ")) ] + SHorizontalBox::Slot() .VAlign(VAlign_Bottom) .AutoWidth() [ SNew(STextBlock) .Text(TAttribute<FText>::CreateLambda([this]() { return FText::Format(INVTEXT("{0} / {1}"), CachedFrameRateText, CachedFrameTimeText); })) ] ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ SNew(SHorizontalBox) .Visibility_Lambda([]() { return GetDefault<ULiveLinkHubSettings>()->bShowMemoryUsage ? EVisibility::Visible : EVisibility::Collapsed; }) + SHorizontalBox::Slot() .VAlign(VAlign_Bottom) .AutoWidth() [ SNew(STextBlock) .Font(FAppStyle::GetFontStyle(TEXT("MainFrame.DebugTools.LabelFont"))) .ColorAndOpacity(FLinearColor(0.3f, 0.3f, 0.3f)) .Text(LOCTEXT("MemoryLabel", "Mem: ")) ] + SHorizontalBox::Slot() .VAlign(VAlign_Bottom) .AutoWidth() [ SNew(STextBlock) .Text(TAttribute<FText>::CreateLambda([this]() { return CachedMemoryText; })) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(2.0f, 0.0f) .VAlign(VAlign_Bottom) [ SNew(SButton) .ContentPadding(FMargin(0, 2.0)) .ToolTipText(LOCTEXT("MemoryWarningTooltip", "Live Link Hub is using an unusual amount of RAM. Click here to collect a memory trace.")) .Visibility(this, &SLiveLinkHubMemoryStats::OnGetWarningVisibility) .OnClicked(this, &SLiveLinkHubMemoryStats::OnClickMemoryWarning) .IsEnabled_Lambda([this]() { return !bCreatingTrace; }) [ SNew(SImage) .ColorAndOpacity(FLinearColor::Red) .Image(FCoreStyle::Get().GetBrush("Icons.Warning")) ] ] ] ]
```

<a id="sym-77459"></a>

## SLiveLinkHubMemoryStats::SLATE_END_ARGS::__anon9aa858c80102

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Widgets/SLiveLinkHubMemoryStats.h, строка 39 · function

```
SLiveLinkHubMemoryStats::SLATE_END_ARGS::__anon9aa858c80102()
```

Лямбда AST · строки 39–39

```
39 Захват лямбды — []
39 Возвращает GetDefault<ULiveLinkHubSettings>()->bShowFrameRate ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-77460"></a>

## SLiveLinkHubMemoryStats::SLATE_END_ARGS::__anon9aa858c80202

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Widgets/SLiveLinkHubMemoryStats.h, строка 54 · function

```
SLiveLinkHubMemoryStats::SLATE_END_ARGS::__anon9aa858c80202()
```

Лямбда AST · строки 54–54

```
54 Захват лямбды — [this]
54 Возвращает FText::Format(INVTEXT("{0} / {1}"), CachedFrameRateText, CachedFrameTimeText)
```

<a id="sym-77461"></a>

## SLiveLinkHubMemoryStats::SLATE_END_ARGS::__anon9aa858c80302

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Widgets/SLiveLinkHubMemoryStats.h, строка 62 · function

```
SLiveLinkHubMemoryStats::SLATE_END_ARGS::__anon9aa858c80302()
```

Лямбда AST · строки 62–62

```
62 Захват лямбды — []
62 Возвращает GetDefault<ULiveLinkHubSettings>()->bShowMemoryUsage ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-77462"></a>

## SLiveLinkHubMemoryStats::SLATE_END_ARGS::__anon9aa858c80402

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Widgets/SLiveLinkHubMemoryStats.h, строка 77 · function

```
SLiveLinkHubMemoryStats::SLATE_END_ARGS::__anon9aa858c80402()
```

Лямбда AST · строки 77–77

```
77 Захват лямбды — [this]
77 Возвращает CachedMemoryText
```

<a id="sym-77463"></a>

## SLiveLinkHubMemoryStats::SLATE_END_ARGS::__anon9aa858c80502

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Widgets/SLiveLinkHubMemoryStats.h, строка 89 · function

```
SLiveLinkHubMemoryStats::SLATE_END_ARGS::__anon9aa858c80502()
```

Лямбда AST · строки 89–89

```
89 Захват лямбды — [this]
89 Возвращает !bCreatingTrace
```

<a id="sym-77464"></a>

## SLiveLinkHubMemoryStats::Tick

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Widgets/SLiveLinkHubMemoryStats.h, строка 100 · function

```
void SLiveLinkHubMemoryStats::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 100–114

```
102 Вызывает UpdateMemoryStats()
103 Вызывает UpdateFrameTime()
104 Вызывает UpdateFrameRate()
106 Если (CachedTotalPhysicalUsedMB < GetDefault<ULiveLinkHubSettings>()->ShowMemoryWarningThresholdMB)
108   Записывает в bWarnedUser значение false
110 Иначе
110   Если (!bWarnedUser && !CurrentNotification)
112     Вызывает WarnUser()
```

<a id="sym-77465"></a>

## SLiveLinkHubMemoryStats::UpdateFrameRate

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Widgets/SLiveLinkHubMemoryStats.h, строка 119 · function

```
void SLiveLinkHubMemoryStats::UpdateFrameRate()
```

AST · строки 119–130

```
122 Объявляет — const float AverageFPS = 1.0f / FSlateApplication::Get().GetAverageDeltaTime();
123 Объявляет — const float ClampedFPS = (AverageFPS < 0.0f || AverageFPS > 4000.0f ) ? 0.0f : AverageFPS;
125 Объявляет — static const FNumberFormattingOptions FormatOptions = FNumberFormattingOptions() .SetMinimumFractionalDigits(1) .SetMaximumFractionalDigits(1);
129 Записывает в CachedFrameRateText значение FText::AsNumber(ClampedFPS, &FormatOptions)
```

<a id="sym-77466"></a>

## SLiveLinkHubMemoryStats::UpdateFrameTime

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Widgets/SLiveLinkHubMemoryStats.h, строка 133 · function

```
void SLiveLinkHubMemoryStats::UpdateFrameTime()
```

AST · строки 133–145

```
136 Объявляет — const float AverageMS = FSlateApplication::Get().GetAverageDeltaTime() * 1000.0f;
137 Объявляет — const float ClampedMS = ( AverageMS < 0.0f || AverageMS > 4000.0f ) ? 0.0f : AverageMS;
139 Объявляет — static const FNumberFormattingOptions FormatOptions = FNumberFormattingOptions() .SetMinimumFractionalDigits(1) .SetMaximumFractionalDigits(1);
142 Объявляет — static const FText FrameTimeFmt = FText::FromString(TEXT("{0} ms"));
144 Записывает в CachedFrameTimeText значение FText::Format(FrameTimeFmt, FText::AsNumber( ClampedMS, &FormatOptions ))
```

<a id="sym-77467"></a>

## SLiveLinkHubMemoryStats::UpdateMemoryStats

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Widgets/SLiveLinkHubMemoryStats.h, строка 148 · function

```
void SLiveLinkHubMemoryStats::UpdateMemoryStats()
```

AST · строки 148–175

```
151 Объявляет — static SIZE_T StaticLastTotalAllocated = 0;
152 Объявляет — static int32 QueriesUntilUpdate = 1;
153 Если (--QueriesUntilUpdate <= 0)
156   Объявляет — FPlatformMemoryStats MemoryStats = FPlatformMemory::GetStats();
157   Записывает в StaticLastTotalAllocated значение MemoryStats.UsedPhysical
160   Записывает в QueriesUntilUpdate значение FramesBetweenPlatformQueries
163 Объявляет — static const FNumberFormattingOptions FormatOptions = FNumberFormattingOptions() .SetMinimumFractionalDigits(2) .SetMaximumFractionalDigits(2);
166 Объявляет — static const FText MemorySizeFmt = FText::FromString(TEXT("{0} mb"));
168 Записывает в CachedTotalPhysicalUsedMB значение (float)StaticLastTotalAllocated / (1024.0f * 1024.0f)
169 Записывает в CachedMemoryText значение FText::Format(MemorySizeFmt, FText::AsNumber(CachedTotalPhysicalUsedMB, &FormatOptions))
171 Если (CurrentNotification && CurrentNotification->GetCompletionState() == SNotificationItem::CS_None)
173   Вызывает CurrentNotification->SetText(CreateWarningText())
```

<a id="sym-77468"></a>

## SLiveLinkHubMemoryStats::WarnUser

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Widgets/SLiveLinkHubMemoryStats.h, строка 178 · function

```
void SLiveLinkHubMemoryStats::WarnUser()
```

AST · строки 178–194

```
180 Объявляет — FNotificationInfo Info(CreateWarningText());
181 Записывает в Info.Image значение FAppStyle::GetBrush("Icons.WarningWithColor")
182 Записывает в Info.bFireAndForget значение false
183 Записывает в Info.WidthOverride значение 500
185 Объявляет — FNotificationButtonInfo CreateReportButton{ LOCTEXT("CreateTraceButton", "Create trace snapshot"), LOCTEXT("CreateTraceButtonToolTip", "Generate a trace snapshot."), FSimpleDelegate::CreateSP(this, &SLiveLinkHubMemoryStats::GenerateTraceSnapshot), SNotificationItem::ECompletionState::CS_None };
186 Объявляет — FNotificationButtonInfo CloseNotificationButton{ LOCTEXT("CloseNotificationButton", "Close"), FText::GetEmpty(), FSimpleDelegate::CreateSP(this, &SLiveLinkHubMemoryStats::CloseNotification), SNotificationItem::ECompletionState::CS_None };
187 Вызывает Info.ButtonDetails.Add(CreateReportButton)
188 Вызывает Info.ButtonDetails.Add(CloseNotificationButton)
190 Записывает в CurrentNotification значение FSlateNotificationManager::Get().AddNotification(Info)
191 Вызывает CurrentNotification->SetCompletionState(SNotificationItem::CS_None)
193 Записывает в bWarnedUser значение true
```

<a id="sym-77469"></a>

## SLiveLinkHubMemoryStats::OnClickMemoryWarning

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Widgets/SLiveLinkHubMemoryStats.h, строка 197 · function

```
FReply SLiveLinkHubMemoryStats::OnClickMemoryWarning()
```

AST · строки 197–202

```
199 Вызывает GenerateTraceSnapshot()
201 Возвращает FReply::Handled()
```

<a id="sym-77470"></a>

## SLiveLinkHubMemoryStats::GenerateTraceSnapshot

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Widgets/SLiveLinkHubMemoryStats.h, строка 205 · function

```
void SLiveLinkHubMemoryStats::GenerateTraceSnapshot()
```

AST · строки 205–235

```
207 Если (bCreatingTrace)
209   Завершает вызов без значения
212 Записывает в bCreatingTrace значение true
214 Если (CurrentNotification)
216   Вызывает CurrentNotification->SetText(LOCTEXT("CreatedTrace", "Created trace snapshot..."))
217   Вызывает CurrentNotification->SetCompletionState(SNotificationItem::CS_Success)
218   Вызывает CurrentNotification->ExpireAndFadeout()
221 Объявляет — const FString TraceFileName = FDateTime::Now().ToString(TEXT("LiveLinkHubMemoryLeak - %Y%m%d_%H%M%S.utrace"));
222 Записывает в LastTracePath значение FPaths::Combine(FPaths::ProfilingDir(), TraceFileName)
224 Если (!UE::Trace::WriteSnapshotTo(*LastTracePath))
226   Вызывает UE_LOGF(LogLiveLinkHub, Warning, "Failed writing trace snapshot file.")
228 Иначе
230   Вызывает UE_LOGF(LogLiveLinkHub, Display, "Wrote trace snapshot file to %ls", *LastTracePath)
234 Записывает в bCreatingTrace значение false
```

<a id="sym-77471"></a>

## SLiveLinkHubMemoryStats::CloseNotification

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Widgets/SLiveLinkHubMemoryStats.h, строка 238 · function

```
void SLiveLinkHubMemoryStats::CloseNotification()
```

AST · строки 238–242

```
240 Вызывает CurrentNotification->Fadeout()
241 Вызывает CurrentNotification.Reset()
```

<a id="sym-77472"></a>

## SLiveLinkHubMemoryStats::OnGetWarningVisibility

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Widgets/SLiveLinkHubMemoryStats.h, строка 245 · function

```
EVisibility SLiveLinkHubMemoryStats::OnGetWarningVisibility() const
```

AST · строки 245–252

```
247 Если (CachedTotalPhysicalUsedMB > GetDefault<ULiveLinkHubSettings>()->ShowMemoryWarningThresholdMB)
249   Возвращает EVisibility::Visible
251 Возвращает EVisibility::Collapsed
```

<a id="sym-77473"></a>

## SLiveLinkHubMemoryStats::CreateWarningText

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Widgets/SLiveLinkHubMemoryStats.h, строка 255 · function

```
FText SLiveLinkHubMemoryStats::CreateWarningText()
```

AST · строки 255–259

```
257 Объявляет — const FText WarningMessage = FText::Format(LOCTEXT("PhysicalMemoryWarning", "Physical memory usage is unusually high! ({0})."), CachedMemoryText);
258 Возвращает WarningMessage
```

<a id="sym-77474"></a>

## SLiveLinkHubPlaybackWidget::Construct

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Widgets/SLiveLinkHubPlaybackWidget.cpp, строка 20 · function

```
void SLiveLinkHubPlaybackWidget::Construct(const FArguments & InArgs)
```

AST · строки 20–371

```
22 Записывает в OnPlayForwardDelegate значение InArgs._OnPlayForward
23 Записывает в OnPlayReverseDelegate значение InArgs._OnPlayReverse
25 Записывает в OnFirstFrameDelegate значение InArgs._OnFirstFrame
26 Записывает в OnLastFrameDelegate значение InArgs._OnLastFrame
28 Записывает в OnPreviousFrameDelegate значение InArgs._OnPreviousFrame
29 Записывает в OnNextFrameDelegate значение InArgs._OnNextFrame
31 Записывает в OnSetPlayRateDelegate значение InArgs._OnSetPlayRate
33 Записывает в OnExitPlaybackDelegate значение InArgs._OnExitPlayback
34 Записывает в OnSelectRecordingDelegate значение InArgs._OnSelectRecording
36 Записывает в OnGetPausedDelegate значение InArgs._IsPaused
37 Записывает в OnGetIsInReverseDelegate значение InArgs._IsInReverse
39 Записывает в OnGetCurrentTimeDelegate значение InArgs._GetCurrentTime
40 Записывает в OnGetTotalLengthDelegate значение InArgs._GetTotalLength
42 Записывает в OnSetCurrentTimeDelegate значение InArgs._SetCurrentTime
44 Записывает в OnGetViewRangeDelegate значение InArgs._GetViewRange
45 Записывает в OnSetViewRangeDelegate значение InArgs._SetViewRange
47 Записывает в OnGetSelectionStartTimeDelegate значение InArgs._GetSelectionStartTime
48 Записывает в OnGetSelectionEndTimeDelegate значение InArgs._GetSelectionEndTime
49 Записывает в OnSetSelectionStartTimeDelegate значение InArgs._SetSelectionStartTime
50 Записывает в OnSetSelectionEndTimeDelegate значение InArgs._SetSelectionEndTime
52 Записывает в OnSetLoopingDelegate значение InArgs._OnSetLooping
53 Записывает в OnGetLoopingDelegate значение InArgs._IsLooping
55 Записывает в IsPlaybackEnabledDelegate значение InArgs._IsPlaybackEnabled
57 Записывает в IsUpgradingDelegate значение InArgs._IsUpgrading
58 Записывает в OnGetUpgradePercentDelegate значение InArgs._OnGetUpgradePercent
60 Записывает в OnGetFrameRate значение InArgs._GetFrameRate
62 Записывает в OnScrubbingStartDelegate значение InArgs._OnScrubbingStart
63 Записывает в OnScrubbingEndDelegate значение InArgs._OnScrubbingEnd
65 Записывает в OnGetFrameBufferRanges значение InArgs._GetBufferRanges
67 Объявляет — const TAttribute<EFrameNumberDisplayFormats> GetDisplayFormatAttr = MakeAttributeSP(this, &SLiveLinkHubPlaybackWidget::GetDisplayFormat);
68 Объявляет — const TAttribute<FFrameRate> GetDisplayRateAttr = MakeAttributeSP(this, &SLiveLinkHubPlaybackWidget::GetFrameRate);
69 Объявляет — TAttribute<bool> IsPlaybackEnabled = MakeAttributeSP(this, &SLiveLinkHubPlaybackWidget::IsPlaybackEnabled);
72 Записывает в NumberInterface значение MakeShareable(new FFrameNumberInterface(GetDisplayFormatAttr, 0, GetDisplayRateAttr, GetDisplayRateAttr))
74 Объявляет — const ISlateStyle* LiveLinkStyle = FSlateStyleRegistry::FindSlateStyle("LiveLinkStyle");
76 Вызывает NumberInterface->DisplayFormatChanged()
77 Операция — ChildSlot [ SNew(SOverlay) +SOverlay::Slot() [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() .Padding(16.f, 8.f) [ // Box is just so we can wrap the playback control to disable it. We don't want to disable // the entire vertical box because we want the eject option to remain available. SNew(SBox) .IsEnabled(IsPlaybackEnabled) [ SAssignNew(TimeSlider, SLiveLinkHubTimeSlider) .IsEnabled(IsPlaybackEnabled) .BaseArgs(SSimpleTimeSlider::FArguments() .ClampRangeHighlightSize(0.35f) .ClampRangeHighlightColor(FLinearColor::Gray.CopyWithNewOpacity(0.5f)) .ScrubPosition_Lambda([this]() { // TimeSlider needs actual time in seconds, not the frame time. const FQualifiedFrameTime Now = GetCurrentTime(); return Now.AsSeconds(); }) .ViewRange(this, &SLiveLinkHubPlaybackWidget::GetViewRange) .OnViewRangeChanged(this, &SLiveLinkHubPlaybackWidget::SetViewRange) .ClampRange(this, &SLiveLinkHubPlaybackWidget::GetClampRange) .OnBeginScrubberMovement_Lambda([this]() { OnScrubbingStartDelegate.ExecuteIfBound(); }) .OnEndScrubberMovement_Lambda([this]() { OnScrubbingEndDelegate.ExecuteIfBound(); }) .OnScrubPositionChanged_Lambda( [this](double NewScrubTime, bool bIsScrubbing) { if (bIsScrubbing) { // Convert time in seconds to frame time as double. SetCurrentTime(NewScrubTime); } }) ) .BufferRange(this, &SLiveLinkHubPlaybackWidget::GetBufferRanges) ] ] +SVerticalBox::Slot() .AutoHeight() .Padding(8.f, 8.f) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() [ SNew(SButton) .IsEnabled(IsPlaybackEnabled) .ButtonStyle(FAppStyle::Get(), "Animation.PlayControlsButton") .OnClicked(this, &SLiveLinkHubPlaybackWidget::OnFirstFramePressed) .ToolTipText(LOCTEXT("ToFront", "To Front")) .ContentPadding(0.0f) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) .Image(FAppStyle::Get().GetBrush("Animation.Backward_End")) ] ] +SHorizontalBox::Slot() .AutoWidth() [ SNew(SButton) .IsEnabled(IsPlaybackEnabled) .ButtonStyle(FAppStyle::Get(), "Animation.PlayControlsButton") .OnClicked(this, &SLiveLinkHubPlaybackWidget::OnPreviousFramePressed) .ToolTipText(LOCTEXT("ToPrevious", "To Previous")) .ContentPadding(0.0f) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) .Image(FAppStyle::Get().GetBrush("Animation.Backward_Step")) ] ] +SHorizontalBox::Slot() .AutoWidth() [ SNew(SButton) .IsEnabled(IsPlaybackEnabled) .OnClicked(this, &SLiveLinkHubPlaybackWidget::OnPlayReversePressed) .ToolTipText_Lambda([this]() { return IsPaused() || !IsPlayingInReverse() ? LOCTEXT("ReverseButton", "Reverse") : LOCTEXT("PauseButton", "Pause"); }) .ButtonStyle( FAppStyle::Get(), "Animation.PlayControlsButton" ) .ContentPadding(0.0f) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) .Image(this, &SLiveLinkHubPlaybackWidget::GetPlayReverseIcon) ] ] +SHorizontalBox::Slot() .AutoWidth() [ SNew(SButton) .IsEnabled(IsPlaybackEnabled) .OnClicked(this, &SLiveLinkHubPlaybackWidget::OnPlayForwardPressed) .ToolTipText_Lambda([this]() { return IsPaused() || IsPlayingInReverse() ? LOCTEXT("PlayButton", "Play") : LOCTEXT("PauseButton", "Pause"); }) .ButtonStyle( FAppStyle::Get(), "Animation.PlayControlsButton" ) .ContentPadding(0.0f) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) .Image(this, &SLiveLinkHubPlaybackWidget::GetPlayForwardIcon) ] ] +SHorizontalBox::Slot() .AutoWidth() [ SNew(SButton) .IsEnabled(IsPlaybackEnabled) .ButtonStyle(FAppStyle::Get(), "Animation.PlayControlsButton") .OnClicked(this, &SLiveLinkHubPlaybackWidget::OnNextFramePressed) .ToolTipText(LOCTEXT("ToNext", "To Next")) .ContentPadding(0.0f) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) .Image(FAppStyle::Get().GetBrush("Animation.Forward_Step")) ] ] +SHorizontalBox::Slot() .AutoWidth() [ SNew(SButton) .IsEnabled(IsPlaybackEnabled) .ButtonStyle(FAppStyle::Get(), "Animation.PlayControlsButton") .OnClicked(this, &SLiveLinkHubPlaybackWidget::OnLastFramePressed) .ToolTipText(LOCTEXT("ToEnd", "To End")) .ContentPadding(0.0f) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) .Image(FAppStyle::Get().GetBrush("Animation.Forward_End")) ] ] +SHorizontalBox::Slot() .AutoWidth() [ SNew(SButton) .IsEnabled(IsPlaybackEnabled) .ButtonStyle(FAppStyle::Get(), "Animation.PlayControlsButton") .OnClicked(this, &SLiveLinkHubPlaybackWidget::OnLoopPressed) .ToolTipText_Raw(this, &SLiveLinkHubPlaybackWidget::GetLoopTooltip) .ContentPadding(0.0f) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) .Image(this, &SLiveLinkHubPlaybackWidget::GetLoopIcon) ] ] +SHorizontalBox::Slot() .AutoWidth() [ SNew(SComboButton) .ContentPadding(FMargin(2.0)) .IsEnabled(IsPlaybackEnabled) .HasDownArrow(true) .OnGetMenuContent(this, &SLiveLinkHubPlaybackWidget::MakePlayRateMenuContent) .ForegroundColor(FSlateColor::UseStyle()) .ToolTipText(LOCTEXT("PlaybackRate_Tooltip", "Change Play Rate.")) .ComboButtonStyle(&FAppStyle::Get().GetWidgetStyle<FComboButtonStyle>("SimpleComboButton")) .ButtonContent() [ SNew(STextBlock) .Text_Lambda([this]() { return FText::Format(INVTEXT("{0}x"), CachedPlayRate); }) ] ] + SHorizontalBox::Slot() .Padding(FMargin(4.0, 0.0, 0.0, 0.0)) .AutoWidth() [ SNew(SWidgetSwitcher) .WidgetIndex_Lambda([IsPlaybackEnabled]() { return IsPlaybackEnabled.Get() ? 0 : 1; }) + SWidgetSwitcher::Slot() [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "Animation.PlayControlsButton") .ContentPadding(FMargin(2.0f)) .IsEnabled(IsPlaybackEnabled) .OnClicked(this, &SLiveLinkHubPlaybackWidget::OnExitPlaybackPressed) .ToolTipText(LOCTEXT("EjectButtonToolTip", "Exit Playback")) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("LevelViewport.EjectActorPilot.Small")) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) ] ] + SWidgetSwitcher::Slot() [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "Animation.PlayControlsButton") .ContentPadding(FMargin(2.0f)) .OnClicked(this, &SLiveLinkHubPlaybackWidget::OnSelectRecordingPressed) .ToolTipText(LOCTEXT("SelectRecordingToolTip", "Select a recording.")) [ SNew(SImage) .Image(LiveLinkStyle->GetBrush(TEXT("LiveLinkHub.Playback.Icon"))) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) ] ] ] +SHorizontalBox::Slot() .Padding(12.f, 0.f, 0.f, 0.f) [ SNew(SSpinBox<double>) .IsEnabled(IsPlaybackEnabled) .Value(this, &SLiveLinkHubPlaybackWidget::GetSelectionStartTime) .ToolTipText(LOCTEXT("SelectionStartTime", "Selection start time")) .OnValueChanged(this, &SLiveLinkHubPlaybackWidget::SetSelectionStartTime) .MinValue(TOptional<double>()) .MaxValue(TOptional<double>()) .Style(&FAppStyle::Get().GetWidgetStyle<FSpinBoxStyle>("Sequencer.HyperlinkSpinBox")) .TypeInterface(NumberInterface) .ClearKeyboardFocusOnCommit(true) .Delta(this, &SLiveLinkHubPlaybackWidget::GetSpinboxDelta) .LinearDeltaSensitivity(25) ] +SHorizontalBox::Slot() .Padding(4.f, 0.f) [ SNew(SSpinBox<double>) .IsEnabled(IsPlaybackEnabled) .Value(this, &SLiveLinkHubPlaybackWidget::GetCurrentTimeDouble) .ToolTipText(LOCTEXT("CurrentTime", "Current playback time")) .OnValueChanged(this, &SLiveLinkHubPlaybackWidget::SetCurrentTime) .MinValue(TOptional<double>()) .MaxValue(TOptional<double>()) .Style(&FAppStyle::Get().GetWidgetStyle<FSpinBoxStyle>("Sequencer.HyperlinkSpinBox")) .TypeInterface(NumberInterface) .ClearKeyboardFocusOnCommit(true) .Delta(this, &SLiveLinkHubPlaybackWidget::GetSpinboxDelta) .LinearDeltaSensitivity(25) ] +SHorizontalBox::Slot() .Padding(4.f, 0.f) [ SNew(SSpinBox<double>) .IsEnabled(IsPlaybackEnabled) .Value(this, &SLiveLinkHubPlaybackWidget::GetSelectionEndTime) .ToolTipText(LOCTEXT("SelectionEndTime", "Selection end time")) .OnValueChanged(this, &SLiveLinkHubPlaybackWidget::SetSelectionEndTime) .MinValue(TOptional<double>()) .MaxValue(TOptional<double>()) .Style(&FAppStyle::Get().GetWidgetStyle<FSpinBoxStyle>("Sequencer.HyperlinkSpinBox")) .TypeInterface(NumberInterface) .ClearKeyboardFocusOnCommit(true) .Delta(this, &SLiveLinkHubPlaybackWidget::GetSpinboxDelta) .LinearDeltaSensitivity(25) ] +SHorizontalBox::Slot() .Padding(4.f, 0.f) [ SNew(SSpinBox<double>) .IsEnabled(IsPlaybackEnabled) .Value(this, &SLiveLinkHubPlaybackWidget::GetTotalLength) .IsEnabled(false) .ToolTipText(LOCTEXT("RecordingLength", "Recording length")) .MinValue(TOptional<double>()) .MaxValue(TOptional<double>()) .Style(&FAppStyle::Get().GetWidgetStyle<FSpinBoxStyle>("Sequencer.HyperlinkSpinBox")) .TypeInterface(NumberInterface) ] +SHorizontalBox::Slot() .Padding(4.f, 0.f) .AutoWidth() [ SNew(SComboButton) .IsEnabled(IsPlaybackEnabled) .HasDownArrow(true) .OnGetMenuContent(this, &SLiveLinkHubPlaybackWidget::MakePlaybackSettingsDropdown) .ForegroundColor(FSlateColor::UseStyle()) .ToolTipText(LOCTEXT("PlaybackSettings_Tooltip", "Change playback settings.")) .ComboButtonStyle(&FAppStyle::Get().GetWidgetStyle<FComboButtonStyle>("SimpleComboButton")) ] ] ] +SOverlay::Slot() .VAlign(VAlign_Fill) .HAlign(HAlign_Fill) [ MakeUpgradingWidget() ] ]
```

<a id="sym-77475"></a>

## SLiveLinkHubPlaybackWidget::Construct::__anon961a3b460102

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Widgets/SLiveLinkHubPlaybackWidget.cpp, строка 98 · function

```
SLiveLinkHubPlaybackWidget::Construct::__anon961a3b460102()
```

Лямбда AST · строки 98–102

```
97 Захват лямбды — [this]
100 Объявляет — const FQualifiedFrameTime Now = GetCurrentTime();
101 Возвращает Now.AsSeconds()
```

<a id="sym-77476"></a>

## SLiveLinkHubPlaybackWidget::Construct::__anon961a3b460202

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Widgets/SLiveLinkHubPlaybackWidget.cpp, строка 106 · function

```
SLiveLinkHubPlaybackWidget::Construct::__anon961a3b460202()
```

Лямбда AST · строки 106–106

```
106 Захват лямбды — [this]
106 Вызывает OnScrubbingStartDelegate.ExecuteIfBound()
```

<a id="sym-77477"></a>

## SLiveLinkHubPlaybackWidget::Construct::__anon961a3b460302

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Widgets/SLiveLinkHubPlaybackWidget.cpp, строка 107 · function

```
SLiveLinkHubPlaybackWidget::Construct::__anon961a3b460302()
```

Лямбда AST · строки 107–107

```
107 Захват лямбды — [this]
107 Вызывает OnScrubbingEndDelegate.ExecuteIfBound()
```

<a id="sym-77478"></a>

## SLiveLinkHubPlaybackWidget::Construct::__anon961a3b460402

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Widgets/SLiveLinkHubPlaybackWidget.cpp, строка 110 · function

```
SLiveLinkHubPlaybackWidget::Construct::__anon961a3b460402(double NewScrubTime, bool bIsScrubbing)
```

Лямбда AST · строки 110–116

```
109 Захват лямбды — [this]
111 Если (bIsScrubbing)
114   Вызывает SetCurrentTime(NewScrubTime)
```

<a id="sym-77479"></a>

## SLiveLinkHubPlaybackWidget::Construct::__anon961a3b460502

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Widgets/SLiveLinkHubPlaybackWidget.cpp, строка 163 · function

```
SLiveLinkHubPlaybackWidget::Construct::__anon961a3b460502()
```

Лямбда AST · строки 163–165

```
162 Захват лямбды — [this]
164 Возвращает IsPaused() || !IsPlayingInReverse() ? LOCTEXT("ReverseButton", "Reverse") : LOCTEXT("PauseButton", "Pause")
```

<a id="sym-77480"></a>

## SLiveLinkHubPlaybackWidget::Construct::__anon961a3b460602

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Widgets/SLiveLinkHubPlaybackWidget.cpp, строка 181 · function

```
SLiveLinkHubPlaybackWidget::Construct::__anon961a3b460602()
```

Лямбда AST · строки 181–183

```
180 Захват лямбды — [this]
182 Возвращает IsPaused() || IsPlayingInReverse() ? LOCTEXT("PlayButton", "Play") : LOCTEXT("PauseButton", "Pause")
```

<a id="sym-77481"></a>

## SLiveLinkHubPlaybackWidget::Construct::__anon961a3b460702

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Widgets/SLiveLinkHubPlaybackWidget.cpp, строка 251 · function

```
SLiveLinkHubPlaybackWidget::Construct::__anon961a3b460702()
```

Лямбда AST · строки 251–251

```
251 Захват лямбды — [this]
251 Возвращает FText::Format(INVTEXT("{0}x"), CachedPlayRate)
```

<a id="sym-77482"></a>

## SLiveLinkHubPlaybackWidget::Construct::__anon961a3b460802

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Widgets/SLiveLinkHubPlaybackWidget.cpp, строка 259 · function

```
SLiveLinkHubPlaybackWidget::Construct::__anon961a3b460802()
```

Лямбда AST · строки 259–259

```
259 Захват лямбды — [IsPlaybackEnabled]
259 Возвращает IsPlaybackEnabled.Get() ? 0 : 1
```

<a id="sym-77483"></a>

## SLiveLinkHubPlaybackWidget::Tick

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Widgets/SLiveLinkHubPlaybackWidget.cpp, строка 373 · function

```
void SLiveLinkHubPlaybackWidget::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 373–408

```
375 Если (!IsPlaybackEnabled())
377   Завершает вызов без значения
380 Если (KeyDown[(uint8)EScrubDirection::Left])
382   Операция — KeyDownCounter[(uint8)EScrubDirection::Left]++
385 Если (KeyDown[(uint8)EScrubDirection::Right])
387   Операция — KeyDownCounter[(uint8)EScrubDirection::Right]++
390 Если (KeyDownCounter[(uint8)EScrubDirection::Left] > MinFramesToBeginScrubbing)
393   Если (KeyDownScrubCounter++ >= FramesBetweenKeyDownScrub)
395     Вызывает OnPreviousFramePressed()
396     Записывает в KeyDownScrubCounter значение 0
399 Иначе
399   Если (KeyDownCounter[(uint8)EScrubDirection::Right] > MinFramesToBeginScrubbing)
402     Если (KeyDownScrubCounter++ >= FramesBetweenKeyDownScrub)
404       Вызывает OnNextFramePressed()
405       Записывает в KeyDownScrubCounter значение 0
```

<a id="sym-77484"></a>

## SLiveLinkHubPlaybackWidget::OnFocusReceived

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Widgets/SLiveLinkHubPlaybackWidget.cpp, строка 410 · function

```
FReply SLiveLinkHubPlaybackWidget::OnFocusReceived(const FGeometry & MyGeometry,const FFocusEvent & InFocusEvent)
```

AST · строки 410–419

```
413 Если (InFocusEvent.GetCause() == EFocusCause::SetDirectly)
415   Вызывает FSlateApplication::Get().SetUserFocus(0, TimeSlider)
418 Возвращает FReply::Handled()
```

<a id="sym-77485"></a>

## SLiveLinkHubPlaybackWidget::OnFocusLost

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Widgets/SLiveLinkHubPlaybackWidget.cpp, строка 421 · function

```
void SLiveLinkHubPlaybackWidget::OnFocusLost(const FFocusEvent & InFocusEvent)
```

AST · строки 421–429

```
423 Записывает в KeyDown[(uint8)EScrubDirection::Left] значение false
424 Записывает в KeyDown[(uint8)EScrubDirection::Right] значение false
426 Записывает в KeyDownCounter[(uint8)EScrubDirection::Left] значение 0
427 Записывает в KeyDownCounter[(uint8)EScrubDirection::Right] значение 0
428 Записывает в KeyDownScrubCounter значение 0
```

<a id="sym-77486"></a>

## SLiveLinkHubPlaybackWidget::OnKeyDown

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Widgets/SLiveLinkHubPlaybackWidget.cpp, строка 431 · function

```
FReply SLiveLinkHubPlaybackWidget::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 431–443

```
433 Если (InKeyEvent.GetKey() == EKeys::Left || InKeyEvent.GetKey() == EKeys::BackSpace)
435   Записывает в KeyDown[(uint8)EScrubDirection::Left] значение true
437 Иначе
437   Если (InKeyEvent.GetKey() == EKeys::Right)
439     Записывает в KeyDown[(uint8)EScrubDirection::Right] значение true
442 Возвращает FReply::Unhandled()
```

<a id="sym-77487"></a>

## SLiveLinkHubPlaybackWidget::OnKeyUp

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Widgets/SLiveLinkHubPlaybackWidget.cpp, строка 445 · function

```
FReply SLiveLinkHubPlaybackWidget::OnKeyUp(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 445–467

```
447 Если (InKeyEvent.GetKey() == EKeys::Left || InKeyEvent.GetKey() == EKeys::BackSpace)
449   Записывает в KeyDown[(uint8)EScrubDirection::Left] значение false
450   Записывает в KeyDownCounter[(uint8)EScrubDirection::Left] значение 0
451   Записывает в KeyDownScrubCounter значение 0
452   Возвращает OnPreviousFramePressed().SetUserFocus(AsShared())
454 Иначе
454   Если (InKeyEvent.GetKey() == EKeys::Right)
456     Записывает в KeyDown[(uint8)EScrubDirection::Right] значение false
457     Записывает в KeyDownCounter[(uint8)EScrubDirection::Right] значение 0
458     Записывает в KeyDownScrubCounter значение 0
459     Возвращает OnNextFramePressed().SetUserFocus(AsShared())
461   Иначе
461     Если (InKeyEvent.GetKey() == EKeys::SpaceBar || InKeyEvent.GetKey() == EKeys::Enter)
463       Вызывает OnPlayForwardPressed()
466 Возвращает FReply::Unhandled()
```

<a id="sym-77488"></a>

## SLiveLinkHubPlaybackWidget::OnPlayForwardPressed

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Widgets/SLiveLinkHubPlaybackWidget.cpp, строка 469 · function

```
FReply SLiveLinkHubPlaybackWidget::OnPlayForwardPressed()
```

AST · строки 469–473

```
471 Вызывает OnPlayForwardDelegate.ExecuteIfBound()
472 Возвращает HandleAndFocusTimeSlider()
```

<a id="sym-77489"></a>

## SLiveLinkHubPlaybackWidget::OnPlayReversePressed

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Widgets/SLiveLinkHubPlaybackWidget.cpp, строка 475 · function

```
FReply SLiveLinkHubPlaybackWidget::OnPlayReversePressed()
```

AST · строки 475–479

```
477 Вызывает OnPlayReverseDelegate.ExecuteIfBound()
478 Возвращает HandleAndFocusTimeSlider()
```

<a id="sym-77490"></a>

## SLiveLinkHubPlaybackWidget::OnFirstFramePressed

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Widgets/SLiveLinkHubPlaybackWidget.cpp, строка 481 · function

```
FReply SLiveLinkHubPlaybackWidget::OnFirstFramePressed()
```

AST · строки 481–485

```
483 Вызывает OnFirstFrameDelegate.ExecuteIfBound()
484 Возвращает HandleAndFocusTimeSlider()
```

<a id="sym-77491"></a>

## SLiveLinkHubPlaybackWidget::OnLastFramePressed

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Widgets/SLiveLinkHubPlaybackWidget.cpp, строка 487 · function

```
FReply SLiveLinkHubPlaybackWidget::OnLastFramePressed()
```

AST · строки 487–491

```
489 Вызывает OnLastFrameDelegate.ExecuteIfBound()
490 Возвращает HandleAndFocusTimeSlider()
```

<a id="sym-77492"></a>

## SLiveLinkHubPlaybackWidget::OnPreviousFramePressed

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Widgets/SLiveLinkHubPlaybackWidget.cpp, строка 493 · function

```
FReply SLiveLinkHubPlaybackWidget::OnPreviousFramePressed()
```

AST · строки 493–497

```
495 Вызывает OnPreviousFrameDelegate.ExecuteIfBound()
496 Возвращает HandleAndFocusTimeSlider()
```

<a id="sym-77493"></a>

## SLiveLinkHubPlaybackWidget::OnNextFramePressed

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Widgets/SLiveLinkHubPlaybackWidget.cpp, строка 499 · function

```
FReply SLiveLinkHubPlaybackWidget::OnNextFramePressed()
```

AST · строки 499–503

```
501 Вызывает OnNextFrameDelegate.ExecuteIfBound()
502 Возвращает HandleAndFocusTimeSlider()
```

<a id="sym-77494"></a>

## SLiveLinkHubPlaybackWidget::OnLoopPressed

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Widgets/SLiveLinkHubPlaybackWidget.cpp, строка 505 · function

```
FReply SLiveLinkHubPlaybackWidget::OnLoopPressed()
```

AST · строки 505–510

```
507 Вызывает check(OnSetLoopingDelegate.IsBound() && OnGetLoopingDelegate.IsBound())
508 Вызывает OnSetLoopingDelegate.Execute(!OnGetLoopingDelegate.Execute())
509 Возвращает HandleAndFocusTimeSlider()
```

<a id="sym-77495"></a>

## SLiveLinkHubPlaybackWidget::OnExitPlaybackPressed

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Widgets/SLiveLinkHubPlaybackWidget.cpp, строка 512 · function

```
FReply SLiveLinkHubPlaybackWidget::OnExitPlaybackPressed()
```

AST · строки 512–516

```
514 Вызывает OnExitPlaybackDelegate.ExecuteIfBound()
515 Возвращает HandleAndFocusTimeSlider()
```

<a id="sym-77496"></a>

## SLiveLinkHubPlaybackWidget::OnSelectRecordingPressed

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Widgets/SLiveLinkHubPlaybackWidget.cpp, строка 518 · function

```
FReply SLiveLinkHubPlaybackWidget::OnSelectRecordingPressed()
```

AST · строки 518–522

```
520 Вызывает OnSelectRecordingDelegate.ExecuteIfBound()
521 Возвращает HandleAndFocusTimeSlider()
```

<a id="sym-77497"></a>

## SLiveLinkHubPlaybackWidget::SetCurrentTime

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Widgets/SLiveLinkHubPlaybackWidget.cpp, строка 524 · function

```
void SLiveLinkHubPlaybackWidget::SetCurrentTime(double InTime)
```

AST · строки 524–531

```
526 Вызывает check(OnSetCurrentTimeDelegate.IsBound())
528 Объявляет — const FQualifiedFrameTime FrameTime = SecondsToFrameTime(InTime);
530 Вызывает OnSetCurrentTimeDelegate.Execute(FrameTime)
```

<a id="sym-77498"></a>

## SLiveLinkHubPlaybackWidget::GetCurrentTimeDouble

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Widgets/SLiveLinkHubPlaybackWidget.cpp, строка 533 · function

```
double SLiveLinkHubPlaybackWidget::GetCurrentTimeDouble() const
```

AST · строки 533–539

```
535 Вызывает check(OnGetCurrentTimeDelegate.IsBound())
536 Объявляет — const FQualifiedFrameTime FrameTime = OnGetCurrentTimeDelegate.Execute();
538 Возвращает FrameTime.AsSeconds()
```

<a id="sym-77499"></a>

## SLiveLinkHubPlaybackWidget::GetCurrentTime

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Widgets/SLiveLinkHubPlaybackWidget.cpp, строка 541 · function

```
FQualifiedFrameTime SLiveLinkHubPlaybackWidget::GetCurrentTime() const
```

AST · строки 541–547

```
543 Вызывает check(OnGetCurrentTimeDelegate.IsBound())
544 Объявляет — const FQualifiedFrameTime FrameTime = OnGetCurrentTimeDelegate.Execute();
546 Возвращает FrameTime
```

<a id="sym-77500"></a>

## SLiveLinkHubPlaybackWidget::GetTotalLength

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Widgets/SLiveLinkHubPlaybackWidget.cpp, строка 549 · function

```
double SLiveLinkHubPlaybackWidget::GetTotalLength() const
```

AST · строки 549–554

```
551 Вызывает check(OnGetTotalLengthDelegate.IsBound())
552 Объявляет — const FQualifiedFrameTime FrameTime = OnGetTotalLengthDelegate.Execute();
553 Возвращает FrameTime.AsSeconds()
```

<a id="sym-77501"></a>

## SLiveLinkHubPlaybackWidget::GetSelectionStartTime

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Widgets/SLiveLinkHubPlaybackWidget.cpp, строка 556 · function

```
double SLiveLinkHubPlaybackWidget::GetSelectionStartTime() const
```

AST · строки 556–561

```
558 Вызывает check(OnGetSelectionStartTimeDelegate.IsBound())
559 Объявляет — const FQualifiedFrameTime FrameTime = OnGetSelectionStartTimeDelegate.Execute();
560 Возвращает FrameTime.AsSeconds()
```

<a id="sym-77502"></a>

## SLiveLinkHubPlaybackWidget::SetSelectionStartTime

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Widgets/SLiveLinkHubPlaybackWidget.cpp, строка 563 · function

```
void SLiveLinkHubPlaybackWidget::SetSelectionStartTime(double InTime)
```

AST · строки 563–568

```
565 Вызывает check(OnSetSelectionStartTimeDelegate.IsBound())
566 Объявляет — const FQualifiedFrameTime FrameTime = SecondsToFrameTime(InTime);
567 Вызывает OnSetSelectionStartTimeDelegate.Execute(FrameTime)
```

<a id="sym-77503"></a>

## SLiveLinkHubPlaybackWidget::GetSelectionEndTime

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Widgets/SLiveLinkHubPlaybackWidget.cpp, строка 570 · function

```
double SLiveLinkHubPlaybackWidget::GetSelectionEndTime() const
```

AST · строки 570–576

```
572 Вызывает check(OnGetSelectionEndTimeDelegate.IsBound())
573 Объявляет — const FQualifiedFrameTime FrameTime = OnGetSelectionEndTimeDelegate.Execute();
575 Возвращает FrameTime.AsSeconds()
```

<a id="sym-77504"></a>

## SLiveLinkHubPlaybackWidget::SetSelectionEndTime

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Widgets/SLiveLinkHubPlaybackWidget.cpp, строка 578 · function

```
void SLiveLinkHubPlaybackWidget::SetSelectionEndTime(double InTime)
```

AST · строки 578–583

```
580 Вызывает check(OnSetSelectionEndTimeDelegate.IsBound())
581 Объявляет — const FQualifiedFrameTime FrameTime = SecondsToFrameTime(InTime);
582 Вызывает OnSetSelectionEndTimeDelegate.Execute(FrameTime)
```

<a id="sym-77505"></a>

## SLiveLinkHubPlaybackWidget::GetViewRange

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Widgets/SLiveLinkHubPlaybackWidget.cpp, строка 585 · function

```
TRange<double> SLiveLinkHubPlaybackWidget::GetViewRange() const
```

AST · строки 585–589

```
587 Вызывает check(OnGetViewRangeDelegate.IsBound())
588 Возвращает OnGetViewRangeDelegate.Execute()
```

<a id="sym-77506"></a>

## SLiveLinkHubPlaybackWidget::SetViewRange

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Widgets/SLiveLinkHubPlaybackWidget.cpp, строка 591 · function

```
void SLiveLinkHubPlaybackWidget::SetViewRange(TRange<double> InRange)
```

AST · строки 591–595

```
593 Вызывает check(OnSetViewRangeDelegate.IsBound())
594 Вызывает OnSetViewRangeDelegate.Execute(InRange)
```

<a id="sym-77507"></a>

## SLiveLinkHubPlaybackWidget::GetClampRange

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Widgets/SLiveLinkHubPlaybackWidget.cpp, строка 597 · function

```
TRange<double> SLiveLinkHubPlaybackWidget::GetClampRange() const
```

AST · строки 597–602

```
599 Объявляет — const double Start = GetSelectionStartTime();
600 Объявляет — const double End = GetSelectionEndTime();
601 Возвращает UE::LiveLinkHub::RangeHelpers::Private::MakeInclusiveRange(Start, End)
```

<a id="sym-77508"></a>

## SLiveLinkHubPlaybackWidget::GetBufferRanges

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Widgets/SLiveLinkHubPlaybackWidget.cpp, строка 604 · function

```
UE::LiveLinkHub::RangeHelpers::Private::TRangeArray<double> SLiveLinkHubPlaybackWidget::GetBufferRanges() const
```

AST · строки 604–620

```
606 Объявляет — using namespace UE::LiveLinkHub::RangeHelpers::Private;
607 Вызывает check(OnGetFrameBufferRanges.IsBound())
609 Объявляет — TRangeArray<double> OutputRanges;
611 Объявляет — const TRangeArray<int32> BufferedFrameRanges = OnGetFrameBufferRanges.Execute();
612 Перебор — for (const TRange<int32>& BufferedFrames : BufferedFrameRanges)
614   Объявляет — FQualifiedFrameTime StartTime(BufferedFrames.GetLowerBound().GetValue(), GetFrameRate());
615   Объявляет — FQualifiedFrameTime EndTime(BufferedFrames.GetUpperBound().GetValue(), GetFrameRate());
616   Вызывает OutputRanges.Add(MakeInclusiveRange(StartTime.AsSeconds(), EndTime.AsSeconds()))
619 Возвращает OutputRanges
```

<a id="sym-77509"></a>

## SLiveLinkHubPlaybackWidget::IsPaused

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Widgets/SLiveLinkHubPlaybackWidget.cpp, строка 622 · function

```
bool SLiveLinkHubPlaybackWidget::IsPaused() const
```

AST · строки 622–625

```
624 Возвращает OnGetPausedDelegate.IsBound() ? OnGetPausedDelegate.Execute() : false
```

<a id="sym-77510"></a>

## SLiveLinkHubPlaybackWidget::IsPlayingInReverse

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Widgets/SLiveLinkHubPlaybackWidget.cpp, строка 627 · function

```
bool SLiveLinkHubPlaybackWidget::IsPlayingInReverse() const
```

AST · строки 627–630

```
629 Возвращает OnGetIsInReverseDelegate.IsBound() ? OnGetIsInReverseDelegate.Execute() : false
```

<a id="sym-77511"></a>

## SLiveLinkHubPlaybackWidget::GetSpinboxDelta

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Widgets/SLiveLinkHubPlaybackWidget.cpp, строка 632 · function

```
double SLiveLinkHubPlaybackWidget::GetSpinboxDelta() const
```

AST · строки 632–635

```
634 Возвращает GetFrameRate().AsDecimal() * GetFrameRate().AsInterval()
```

<a id="sym-77512"></a>

## SLiveLinkHubPlaybackWidget::GetDisplayFormat

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Widgets/SLiveLinkHubPlaybackWidget.cpp, строка 637 · function

```
EFrameNumberDisplayFormats SLiveLinkHubPlaybackWidget::GetDisplayFormat() const
```

AST · строки 637–640

```
639 Возвращает DisplayFormat
```

<a id="sym-77513"></a>

## SLiveLinkHubPlaybackWidget::SetDisplayFormat

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Widgets/SLiveLinkHubPlaybackWidget.cpp, строка 642 · function

```
void SLiveLinkHubPlaybackWidget::SetDisplayFormat(EFrameNumberDisplayFormats InDisplayFormat)
```

AST · строки 642–646

```
644 Записывает в DisplayFormat значение InDisplayFormat
645 Вызывает NumberInterface->DisplayFormatChanged()
```

<a id="sym-77514"></a>

## SLiveLinkHubPlaybackWidget::CompareDisplayFormat

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Widgets/SLiveLinkHubPlaybackWidget.cpp, строка 648 · function

```
bool SLiveLinkHubPlaybackWidget::CompareDisplayFormat(EFrameNumberDisplayFormats InDisplayFormat) const
```

Результат определяет оператор == для левого операнда DisplayFormat и правого операнда InDisplayFormat.

AST · строки 648–651

```
650 Возвращает DisplayFormat == InDisplayFormat
```

<a id="sym-77515"></a>

## SLiveLinkHubPlaybackWidget::SetPlayRate

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Widgets/SLiveLinkHubPlaybackWidget.cpp, строка 653 · function

```
void SLiveLinkHubPlaybackWidget::SetPlayRate(float InPlayRate)
```

AST · строки 653–657

```
655 Записывает в CachedPlayRate значение FMath::Clamp(InPlayRate, 0.01, 5)
656 Вызывает OnSetPlayRateDelegate.ExecuteIfBound(InPlayRate)
```

<a id="sym-77516"></a>

## SLiveLinkHubPlaybackWidget::GetDisplayFormatAsText

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Widgets/SLiveLinkHubPlaybackWidget.cpp, строка 659 · function

```
FText SLiveLinkHubPlaybackWidget::GetDisplayFormatAsText() const
```

AST · строки 659–664

```
661 Возвращает DisplayFormat == EFrameNumberDisplayFormats::Frames ? LOCTEXT("DisplayFormat_TimeFrames", "Frames") : DisplayFormat == EFrameNumberDisplayFormats::Seconds ? LOCTEXT("DisplayFormat_TimeSeconds", "Seconds") : LOCTEXT("DisplayFormat_Timecode", "Timecode")
```

<a id="sym-77517"></a>

## SLiveLinkHubPlaybackWidget::GetFrameRate

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Widgets/SLiveLinkHubPlaybackWidget.cpp, строка 666 · function

```
FFrameRate SLiveLinkHubPlaybackWidget::GetFrameRate() const
```

AST · строки 666–670

```
668 Вызывает check(OnGetFrameRate.IsBound())
669 Возвращает OnGetFrameRate.Execute()
```

<a id="sym-77518"></a>

## SLiveLinkHubPlaybackWidget::SecondsToFrameTime

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Widgets/SLiveLinkHubPlaybackWidget.cpp, строка 672 · function

```
FQualifiedFrameTime SLiveLinkHubPlaybackWidget::SecondsToFrameTime(double InTime) const
```

AST · строки 672–676

```
674 Объявляет — const FFrameRate FrameRate = GetFrameRate();
675 Возвращает FQualifiedFrameTime(FrameRate.AsFrameTime(InTime), FrameRate)
```

<a id="sym-77519"></a>

## SLiveLinkHubPlaybackWidget::GetPlayForwardIcon

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Widgets/SLiveLinkHubPlaybackWidget.cpp, строка 678 · function

```
const FSlateBrush * SLiveLinkHubPlaybackWidget::GetPlayForwardIcon() const
```

AST · строки 678–681

```
680 Возвращает IsPaused() || IsPlayingInReverse() ? FAppStyle::Get().GetBrush("Animation.Forward") : FAppStyle::Get().GetBrush("Animation.Pause")
```

<a id="sym-77520"></a>

## SLiveLinkHubPlaybackWidget::GetPlayReverseIcon

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Widgets/SLiveLinkHubPlaybackWidget.cpp, строка 683 · function

```
const FSlateBrush * SLiveLinkHubPlaybackWidget::GetPlayReverseIcon() const
```

AST · строки 683–686

```
685 Возвращает IsPaused() || !IsPlayingInReverse() ? FAppStyle::Get().GetBrush("Animation.Backward") : FAppStyle::Get().GetBrush("Animation.Pause")
```

<a id="sym-77521"></a>

## SLiveLinkHubPlaybackWidget::GetLoopIcon

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Widgets/SLiveLinkHubPlaybackWidget.cpp, строка 688 · function

```
const FSlateBrush * SLiveLinkHubPlaybackWidget::GetLoopIcon() const
```

AST · строки 688–694

```
690 Вызывает check(OnGetLoopingDelegate.IsBound())
691 Объявляет — const bool bLooping = OnGetLoopingDelegate.Execute();
692 Возвращает bLooping ? FAppStyle::Get().GetBrush("Animation.Loop.Enabled") : FAppStyle::Get().GetBrush("Animation.Loop.Disabled")
```

<a id="sym-77522"></a>

## SLiveLinkHubPlaybackWidget::GetLoopTooltip

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Widgets/SLiveLinkHubPlaybackWidget.cpp, строка 696 · function

```
FText SLiveLinkHubPlaybackWidget::GetLoopTooltip() const
```

AST · строки 696–702

```
698 Вызывает check(OnGetLoopingDelegate.IsBound())
699 Объявляет — const bool bLooping = OnGetLoopingDelegate.Execute();
701 Возвращает bLooping ? LOCTEXT("Loop", "Loop") : LOCTEXT("NoLoop", "No looping")
```

<a id="sym-77523"></a>

## SLiveLinkHubPlaybackWidget::MakePlaybackSettingsDropdown

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Widgets/SLiveLinkHubPlaybackWidget.cpp, строка 704 · function

```
TSharedRef<SWidget> SLiveLinkHubPlaybackWidget::MakePlaybackSettingsDropdown()
```

AST · строки 704–753

```
706 Объявляет — constexpr bool bCloseAfterSelection = true;
707 Объявляет — FMenuBuilder MenuBuilder(bCloseAfterSelection, nullptr);
709 Объявляет — const FCanExecuteAction AlwaysExecute = FCanExecuteAction::CreateLambda([]{ return true; });
711 Вызывает MenuBuilder.BeginSection("ShowTimeAsSection", LOCTEXT("ShowTimeAs", "Show Time As"))
713 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("Menu_TimecodeLabel", "Timecode"), LOCTEXT("Menu_TimecodeTooltip", "Display values in timecode format."), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SLiveLinkHubPlaybackWidget::SetDisplayFormat, EFrameNumberDisplayFormats::NonDropFrameTimecode), AlwaysExecute, FIsActionChecked::CreateSP(this, &SLiveLinkHubPlaybackWidget::CompareDisplayFormat, EFrameNumberDisplayFormats::NonDropFrameTimecode) ), NAME_None, EUserInterfaceActionType::RadioButton )
725 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("Menu_FramesLabel", "Frames"), LOCTEXT("Menu_FramesTooltip", "Display values as frame numbers."), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SLiveLinkHubPlaybackWidget::SetDisplayFormat, EFrameNumberDisplayFormats::Frames), AlwaysExecute, FIsActionChecked::CreateSP(this, &SLiveLinkHubPlaybackWidget::CompareDisplayFormat, EFrameNumberDisplayFormats::Frames) ), NAME_None, EUserInterfaceActionType::RadioButton )
737 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("Menu_SecondsLabel", "Seconds"), LOCTEXT("Menu_SecondsTooltip", "Display values in seconds."), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SLiveLinkHubPlaybackWidget::SetDisplayFormat, EFrameNumberDisplayFormats::Seconds), AlwaysExecute, FIsActionChecked::CreateSP(this, &SLiveLinkHubPlaybackWidget::CompareDisplayFormat, EFrameNumberDisplayFormats::Seconds) ), NAME_None, EUserInterfaceActionType::RadioButton )
750 Вызывает MenuBuilder.EndSection()
752 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-77524"></a>

## SLiveLinkHubPlaybackWidget::MakePlaybackSettingsDropdown::__anon961a3b460902

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Widgets/SLiveLinkHubPlaybackWidget.cpp, строка 709 · function

```
SLiveLinkHubPlaybackWidget::MakePlaybackSettingsDropdown::__anon961a3b460902
```

Лямбда AST · строки 709–709

```
709 Захват лямбды — []
709 Возвращает true
```

<a id="sym-77525"></a>

## SLiveLinkHubPlaybackWidget::MakePlayRateMenuContent

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Widgets/SLiveLinkHubPlaybackWidget.cpp, строка 755 · function

```
TSharedRef<SWidget> SLiveLinkHubPlaybackWidget::MakePlayRateMenuContent()
```

AST · строки 755–785

```
757 Объявляет — constexpr bool bCloseAfterSelection = true;
758 Объявляет — FMenuBuilder MenuBuilder(bCloseAfterSelection, nullptr);
760 Объявляет — const FCanExecuteAction AlwaysExecute = FCanExecuteAction::CreateLambda([]{ return true; });
762 Вызывает MenuBuilder.BeginSection("PlayRateSection", LOCTEXT("PlayRate", "Play Rate"))
764 Объявляет — TArray<float, TInlineAllocator<6>> Values = { 0.25f, 0.5f, 0.75f, 1.0f, 1.25f, 1.5f, 2.0f };
766 Перебор — for (float Value : Values)
768   Вызывает MenuBuilder.AddMenuEntry( FText::Format(INVTEXT("{0}x"), Value), FText::Format(LOCTEXT("PlayRateToolTip", "Set Play Rate to {0}x"), Value), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SLiveLinkHubPlaybackWidget::SetPlayRate, Value), AlwaysExecute, FIsActionChecked::CreateLambda([this, Value]() -> bool { return Value == CachedPlayRate; }) ), NAME_None, EUserInterfaceActionType::RadioButton )
782 Вызывает MenuBuilder.EndSection()
784 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-77526"></a>

## SLiveLinkHubPlaybackWidget::MakePlayRateMenuContent::__anon961a3b460a02

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Widgets/SLiveLinkHubPlaybackWidget.cpp, строка 760 · function

```
SLiveLinkHubPlaybackWidget::MakePlayRateMenuContent::__anon961a3b460a02
```

Лямбда AST · строки 760–760

```
760 Захват лямбды — []
760 Возвращает true
```

<a id="sym-77527"></a>

## SLiveLinkHubPlaybackWidget::MakePlayRateMenuContent::__anon961a3b460b02

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Widgets/SLiveLinkHubPlaybackWidget.cpp, строка 775 · function

```
bool SLiveLinkHubPlaybackWidget::MakePlayRateMenuContent::__anon961a3b460b02()
```

Лямбда AST · строки 775–775

```
775 Захват лямбды — [this, Value]
775 Возвращает Value == CachedPlayRate
```

<a id="sym-77528"></a>

## SLiveLinkHubPlaybackWidget::MakeUpgradingWidget

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Widgets/SLiveLinkHubPlaybackWidget.cpp, строка 787 · function

```
TSharedRef<SWidget> SLiveLinkHubPlaybackWidget::MakeUpgradingWidget()
```

AST · строки 787–839

```
789 Возвращает SNew(SBorder) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .BorderImage(FAppStyle::Get().GetBrush("Brushes.Panel")) .Visibility_Lambda([this]() { if (IsUpgradingDelegate.IsBound() && IsUpgradingDelegate.Execute()) { return EVisibility::Visible; } return EVisibility::Collapsed; }) [ SNew(SVerticalBox) + SVerticalBox::Slot() .HAlign(HAlign_Center) .VAlign(VAlign_Center) .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(6.f, 0.f) .AutoWidth() [ SNew(SCircularThrobber) .Radius(6.f) ] + SHorizontalBox::Slot() [ SNew(STextBlock) .Text(this, &SLiveLinkHubPlaybackWidget::GetUpgradeText) .Font(FAppStyle::GetFontStyle("BoldFont")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Center) .Padding(0.f, 8.f) [ SNew(SButton) .HAlign(HAlign_Center) .ContentPadding(FAppStyle::GetMargin("StandardDialog.ContentPadding")) .OnClicked(this, &SLiveLinkHubPlaybackWidget::OnExitPlaybackPressed) .Text(LOCTEXT("CancelUpgradeText", "Cancel")) .ToolTipText(LOCTEXT("UpgradeCancelToolTip", "Cancel upgrade and eject the recording.")) ] ]
```

<a id="sym-77529"></a>

## SLiveLinkHubPlaybackWidget::MakeUpgradingWidget::__anon961a3b460c02

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Widgets/SLiveLinkHubPlaybackWidget.cpp, строка 795 · function

```
SLiveLinkHubPlaybackWidget::MakeUpgradingWidget::__anon961a3b460c02()
```

Лямбда AST · строки 795–802

```
794 Захват лямбды — [this]
796 Если (IsUpgradingDelegate.IsBound() && IsUpgradingDelegate.Execute())
798   Возвращает EVisibility::Visible
801 Возвращает EVisibility::Collapsed
```

<a id="sym-77530"></a>

## SLiveLinkHubPlaybackWidget::GetUpgradeText

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Widgets/SLiveLinkHubPlaybackWidget.cpp, строка 841 · function

```
FText SLiveLinkHubPlaybackWidget::GetUpgradeText() const
```

AST · строки 841–850

```
843 Объявляет — FNumberFormattingOptions NumberFormatOptions;
844 Записывает в NumberFormatOptions.MaximumFractionalDigits значение 0
846 Объявляет — const float UpgradePercent = GetUpgradePercent();
847 Объявляет — FText Text = FText::Format(LOCTEXT("UpgradeText", "Upgrading recording... {0}%"), FText::AsNumber(UpgradePercent, &NumberFormatOptions));
849 Возвращает Text
```

<a id="sym-77531"></a>

## SLiveLinkHubPlaybackWidget::GetUpgradePercent

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Widgets/SLiveLinkHubPlaybackWidget.cpp, строка 852 · function

```
float SLiveLinkHubPlaybackWidget::GetUpgradePercent() const
```

AST · строки 852–856

```
854 Вызывает check(OnGetUpgradePercentDelegate.IsBound())
855 Возвращает OnGetUpgradePercentDelegate.Execute()
```

<a id="sym-77532"></a>

## SLiveLinkHubPlaybackWidget::IsPlaybackEnabled

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Widgets/SLiveLinkHubPlaybackWidget.cpp, строка 858 · function

```
bool SLiveLinkHubPlaybackWidget::IsPlaybackEnabled() const
```

Возвращает результат IsPlaybackEnabledDelegate.Execute без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 858–861

```
860 Возвращает IsPlaybackEnabledDelegate.Execute()
```

<a id="sym-77533"></a>

## SLiveLinkHubPlaybackWidget::HandleAndFocusTimeSlider

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Widgets/SLiveLinkHubPlaybackWidget.cpp, строка 863 · function

```
FReply SLiveLinkHubPlaybackWidget::HandleAndFocusTimeSlider() const
```

AST · строки 863–866

```
865 Возвращает FReply::Handled().SetUserFocus(TimeSlider.ToSharedRef())
```

<a id="sym-77534"></a>

## SLiveLinkHubPlaybackWidget::DECLARE_DELEGATE_RetVal

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Widgets/SLiveLinkHubPlaybackWidget.h, строка 21 · prototype

```
SLiveLinkHubPlaybackWidget::DECLARE_DELEGATE_RetVal(bool,FOnGetChecked)
```

Явное объявление · строки 21–21

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FOnGetChecked). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-77535"></a>

## SLiveLinkHubPlaybackWidget::DECLARE_DELEGATE_OneParam

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Widgets/SLiveLinkHubPlaybackWidget.h, строка 22 · prototype

```
SLiveLinkHubPlaybackWidget::DECLARE_DELEGATE_OneParam(FOnSetChecked,bool)
```

Явное объявление · строки 22–22

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnSetChecked,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-77536"></a>

## SLiveLinkHubPlaybackWidget::DECLARE_DELEGATE_RetVal

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Widgets/SLiveLinkHubPlaybackWidget.h, строка 23 · prototype

```
SLiveLinkHubPlaybackWidget::DECLARE_DELEGATE_RetVal(FQualifiedFrameTime,FOnGetTime)
```

Явное объявление · строки 23–23

```
Объявляет одноадресный делегат. Аргументы объявления — (FQualifiedFrameTime,FOnGetTime). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-77537"></a>

## SLiveLinkHubPlaybackWidget::DECLARE_DELEGATE_OneParam

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Widgets/SLiveLinkHubPlaybackWidget.h, строка 24 · prototype

```
SLiveLinkHubPlaybackWidget::DECLARE_DELEGATE_OneParam(FOnSetTime,FQualifiedFrameTime)
```

Явное объявление · строки 24–24

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnSetTime,FQualifiedFrameTime). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-77538"></a>

## SLiveLinkHubPlaybackWidget::DECLARE_DELEGATE_RetVal

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Widgets/SLiveLinkHubPlaybackWidget.h, строка 25 · prototype

```
SLiveLinkHubPlaybackWidget::DECLARE_DELEGATE_RetVal(FFrameRate,FOnGetFrame)
```

Явное объявление · строки 25–25

```
Объявляет одноадресный делегат. Аргументы объявления — (FFrameRate,FOnGetFrame). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-77539"></a>

## SLiveLinkHubPlaybackWidget::DECLARE_DELEGATE_OneParam

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Widgets/SLiveLinkHubPlaybackWidget.h, строка 26 · prototype

```
SLiveLinkHubPlaybackWidget::DECLARE_DELEGATE_OneParam(FOnSetDoubleRange,const TRange<double> &)
```

Явное объявление · строки 26–26

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnSetDoubleRange,const TRange<double> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-77540"></a>

## SLiveLinkHubPlaybackWidget::SLATE_BEGIN_ARGS

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Widgets/SLiveLinkHubPlaybackWidget.h, строка 34 · function

```
SLiveLinkHubPlaybackWidget::SLATE_BEGIN_ARGS(SLiveLinkHubPlaybackWidget)
```

AST · строки 34–34

```
34 Пустое тело функции.
```

<a id="sym-77541"></a>

## SLiveLinkHubPlaybackWidget::SLATE_EVENT

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Widgets/SLiveLinkHubPlaybackWidget.h, строка 36 · prototype

```
SLiveLinkHubPlaybackWidget::SLATE_EVENT(FOnButtonPressed,OnPlayForward)
```

[Одноимённые определения макроса](macros.md#macro-1810)

Комментарий исходника

```
When forward play is pressed.
```

<a id="sym-77542"></a>

## SLiveLinkHubPlaybackWidget::SupportsKeyboardFocus

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Widgets/SLiveLinkHubPlaybackWidget.h, строка 105 · function

```
bool SLiveLinkHubPlaybackWidget::SupportsKeyboardFocus() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 105–105

```
105 Возвращает true
```

<a id="sym-77543"></a>

## SLiveLinkHubPlaybackWidget::OnFocusReceived

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Widgets/SLiveLinkHubPlaybackWidget.h, строка 106 · prototype

```
FReply SLiveLinkHubPlaybackWidget::OnFocusReceived(const FGeometry & MyGeometry,const FFocusEvent & InFocusEvent)
```

[Разбор связанной реализации](symbols-0078.md#sym-77484)

<a id="sym-77544"></a>

## SLiveLinkHubPlaybackWidget::OnFocusLost

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Widgets/SLiveLinkHubPlaybackWidget.h, строка 107 · prototype

```
void SLiveLinkHubPlaybackWidget::OnFocusLost(const FFocusEvent & InFocusEvent)
```

[Разбор связанной реализации](symbols-0078.md#sym-77485)

<a id="sym-77545"></a>

## SLiveLinkHubPlaybackWidget::Tick

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Widgets/SLiveLinkHubPlaybackWidget.h, строка 108 · prototype

```
void SLiveLinkHubPlaybackWidget::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0078.md#sym-77483)

<a id="sym-77546"></a>

## SLiveLinkHubPlaybackWidget::OnKeyDown

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Widgets/SLiveLinkHubPlaybackWidget.h, строка 109 · prototype

```
FReply SLiveLinkHubPlaybackWidget::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0078.md#sym-77486)

<a id="sym-77547"></a>

## SLiveLinkHubPlaybackWidget::OnKeyUp

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Widgets/SLiveLinkHubPlaybackWidget.h, строка 110 · prototype

```
FReply SLiveLinkHubPlaybackWidget::OnKeyUp(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0078.md#sym-77487)

<a id="sym-77548"></a>

## SLiveLinkHubPlaybackWidget::OnPlayForwardPressed

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Widgets/SLiveLinkHubPlaybackWidget.h, строка 115 · prototype

```
FReply SLiveLinkHubPlaybackWidget::OnPlayForwardPressed()
```

[Разбор связанной реализации](symbols-0078.md#sym-77488)

Комментарий исходника

```
When play forward is pressed.
```

<a id="sym-77549"></a>

## SLiveLinkHubPlaybackWidget::OnPlayReversePressed

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Widgets/SLiveLinkHubPlaybackWidget.h, строка 117 · prototype

```
FReply SLiveLinkHubPlaybackWidget::OnPlayReversePressed()
```

[Разбор связанной реализации](symbols-0078.md#sym-77489)

Комментарий исходника

```
When play reverse is pressed.
```

<a id="sym-77550"></a>

## SLiveLinkHubPlaybackWidget::OnFirstFramePressed

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Widgets/SLiveLinkHubPlaybackWidget.h, строка 119 · prototype

```
FReply SLiveLinkHubPlaybackWidget::OnFirstFramePressed()
```

[Разбор связанной реализации](symbols-0078.md#sym-77490)

Комментарий исходника

```
When first frame is pressed.
```

<a id="sym-77551"></a>

## SLiveLinkHubPlaybackWidget::OnLastFramePressed

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Widgets/SLiveLinkHubPlaybackWidget.h, строка 121 · prototype

```
FReply SLiveLinkHubPlaybackWidget::OnLastFramePressed()
```

[Разбор связанной реализации](symbols-0078.md#sym-77491)

Комментарий исходника

```
When last frame is pressed.
```

<a id="sym-77552"></a>

## SLiveLinkHubPlaybackWidget::OnPreviousFramePressed

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Widgets/SLiveLinkHubPlaybackWidget.h, строка 123 · prototype

```
FReply SLiveLinkHubPlaybackWidget::OnPreviousFramePressed()
```

[Разбор связанной реализации](symbols-0078.md#sym-77492)

Комментарий исходника

```
When previous frame is pressed.
```

<a id="sym-77553"></a>

## SLiveLinkHubPlaybackWidget::OnNextFramePressed

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Widgets/SLiveLinkHubPlaybackWidget.h, строка 125 · prototype

```
FReply SLiveLinkHubPlaybackWidget::OnNextFramePressed()
```

[Разбор связанной реализации](symbols-0078.md#sym-77493)

Комментарий исходника

```
When next frame is pressed.
```

<a id="sym-77554"></a>

## SLiveLinkHubPlaybackWidget::OnLoopPressed

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Widgets/SLiveLinkHubPlaybackWidget.h, строка 127 · prototype

```
FReply SLiveLinkHubPlaybackWidget::OnLoopPressed()
```

[Разбор связанной реализации](symbols-0078.md#sym-77494)

Комментарий исходника

```
When loop recording is pressed.
```

<a id="sym-77555"></a>

## SLiveLinkHubPlaybackWidget::OnSelectRecordingPressed

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Widgets/SLiveLinkHubPlaybackWidget.h, строка 129 · prototype

```
FReply SLiveLinkHubPlaybackWidget::OnSelectRecordingPressed()
```

[Разбор связанной реализации](symbols-0078.md#sym-77496)

Комментарий исходника

```
When using wishes to select a recording to play.
```

<a id="sym-77556"></a>

## SLiveLinkHubPlaybackWidget::OnExitPlaybackPressed

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Widgets/SLiveLinkHubPlaybackWidget.h, строка 131 · prototype

```
FReply SLiveLinkHubPlaybackWidget::OnExitPlaybackPressed()
```

[Разбор связанной реализации](symbols-0078.md#sym-77495)

Комментарий исходника

```
When recording is exited.
```

<a id="sym-77557"></a>

## SLiveLinkHubPlaybackWidget::SetCurrentTime

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Widgets/SLiveLinkHubPlaybackWidget.h, строка 134 · prototype

```
void SLiveLinkHubPlaybackWidget::SetCurrentTime(double InTime)
```

[Разбор связанной реализации](symbols-0078.md#sym-77497)

Комментарий исходника

```
Sets the current playhead time.
```

<a id="sym-77558"></a>

## SLiveLinkHubPlaybackWidget::GetCurrentTimeDouble

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Widgets/SLiveLinkHubPlaybackWidget.h, строка 137 · prototype

```
double SLiveLinkHubPlaybackWidget::GetCurrentTimeDouble() const
```

[Разбор связанной реализации](symbols-0078.md#sym-77498)

Комментарий исходника

```
The current playhead time.
```

<a id="sym-77559"></a>

## SLiveLinkHubPlaybackWidget::GetCurrentTime

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Widgets/SLiveLinkHubPlaybackWidget.h, строка 138 · prototype

```
FQualifiedFrameTime SLiveLinkHubPlaybackWidget::GetCurrentTime() const
```

[Разбор связанной реализации](symbols-0078.md#sym-77499)

<a id="sym-77560"></a>

## SLiveLinkHubPlaybackWidget::GetTotalLength

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Widgets/SLiveLinkHubPlaybackWidget.h, строка 140 · prototype

```
double SLiveLinkHubPlaybackWidget::GetTotalLength() const
```

[Разбор связанной реализации](symbols-0078.md#sym-77500)

Комментарий исходника

```
The total length of the recording.
```

<a id="sym-77561"></a>

## SLiveLinkHubPlaybackWidget::GetSelectionStartTime

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Widgets/SLiveLinkHubPlaybackWidget.h, строка 143 · prototype

```
double SLiveLinkHubPlaybackWidget::GetSelectionStartTime() const
```

[Разбор связанной реализации](symbols-0078.md#sym-77501)

Комментарий исходника

```
Retrieve the selection start time.
```

<a id="sym-77562"></a>

## SLiveLinkHubPlaybackWidget::SetSelectionStartTime

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Widgets/SLiveLinkHubPlaybackWidget.h, строка 145 · prototype

```
void SLiveLinkHubPlaybackWidget::SetSelectionStartTime(double InTime)
```

[Разбор связанной реализации](symbols-0078.md#sym-77502)

Комментарий исходника

```
Set the selection start time.
```

<a id="sym-77563"></a>

## SLiveLinkHubPlaybackWidget::GetSelectionEndTime

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Widgets/SLiveLinkHubPlaybackWidget.h, строка 148 · prototype

```
double SLiveLinkHubPlaybackWidget::GetSelectionEndTime() const
```

[Разбор связанной реализации](symbols-0078.md#sym-77503)

Комментарий исходника

```
Retrieve the selection end time.
```

<a id="sym-77564"></a>

## SLiveLinkHubPlaybackWidget::SetSelectionEndTime

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Widgets/SLiveLinkHubPlaybackWidget.h, строка 150 · prototype

```
void SLiveLinkHubPlaybackWidget::SetSelectionEndTime(double InTime)
```

[Разбор связанной реализации](symbols-0078.md#sym-77504)

Комментарий исходника

```
Set the selection end time.
```

<a id="sym-77565"></a>

## SLiveLinkHubPlaybackWidget::GetViewRange

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Widgets/SLiveLinkHubPlaybackWidget.h, строка 153 · prototype

```
TRange<double> SLiveLinkHubPlaybackWidget::GetViewRange() const
```

[Разбор связанной реализации](symbols-0078.md#sym-77505)

Комментарий исходника

```
Retrieve the visible range of the scrubber.
```

<a id="sym-77566"></a>

## SLiveLinkHubPlaybackWidget::SetViewRange

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Widgets/SLiveLinkHubPlaybackWidget.h, строка 155 · prototype

```
void SLiveLinkHubPlaybackWidget::SetViewRange(TRange<double> InRange)
```

[Разбор связанной реализации](symbols-0078.md#sym-77506)

Комментарий исходника

```
Set the visible range of the scrubber.
```

<a id="sym-77567"></a>

## SLiveLinkHubPlaybackWidget::GetClampRange

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Widgets/SLiveLinkHubPlaybackWidget.h, строка 158 · prototype

```
TRange<double> SLiveLinkHubPlaybackWidget::GetClampRange() const
```

[Разбор связанной реализации](symbols-0078.md#sym-77507)

Комментарий исходника

```
Retrieve the range to clamp playback to (the selection).
```

<a id="sym-77568"></a>

## SLiveLinkHubPlaybackWidget::GetBufferRanges

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Widgets/SLiveLinkHubPlaybackWidget.h, строка 161 · prototype

```
UE::LiveLinkHub::RangeHelpers::Private::TRangeArray<double> SLiveLinkHubPlaybackWidget::GetBufferRanges() const
```

[Разбор связанной реализации](symbols-0078.md#sym-77508)

Комментарий исходника

```
Retrieve the buffered frame range.
```

<a id="sym-77569"></a>

## SLiveLinkHubPlaybackWidget::IsPaused

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Widgets/SLiveLinkHubPlaybackWidget.h, строка 164 · prototype

```
bool SLiveLinkHubPlaybackWidget::IsPaused() const
```

[Разбор связанной реализации](symbols-0078.md#sym-77509)

Комментарий исходника

```
Is playback paused?
```

<a id="sym-77570"></a>

## SLiveLinkHubPlaybackWidget::IsPlayingInReverse

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Widgets/SLiveLinkHubPlaybackWidget.h, строка 166 · prototype

```
bool SLiveLinkHubPlaybackWidget::IsPlayingInReverse() const
```

[Разбор связанной реализации](symbols-0078.md#sym-77510)

Комментарий исходника

```
Is playback in reverse?
```

<a id="sym-77571"></a>

## SLiveLinkHubPlaybackWidget::GetSpinboxDelta

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Widgets/SLiveLinkHubPlaybackWidget.h, строка 169 · prototype

```
double SLiveLinkHubPlaybackWidget::GetSpinboxDelta() const
```

[Разбор связанной реализации](symbols-0078.md#sym-77511)

Комментарий исходника

```
Retrieve the delta used when dragging the spinbox.
```

<a id="sym-77572"></a>

## SLiveLinkHubPlaybackWidget::GetDisplayFormat

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Widgets/SLiveLinkHubPlaybackWidget.h, строка 172 · prototype

```
EFrameNumberDisplayFormats SLiveLinkHubPlaybackWidget::GetDisplayFormat() const
```

[Разбор связанной реализации](symbols-0078.md#sym-77512)

Комментарий исходника

```
Frame or seconds to display for text and input.
```

<a id="sym-77573"></a>

## SLiveLinkHubPlaybackWidget::SetDisplayFormat

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Widgets/SLiveLinkHubPlaybackWidget.h, строка 175 · prototype

```
void SLiveLinkHubPlaybackWidget::SetDisplayFormat(EFrameNumberDisplayFormats InDisplayFormat)
```

[Разбор связанной реализации](symbols-0078.md#sym-77513)

Комментарий исходника

```
Sets the display format.
```

<a id="sym-77574"></a>

## SLiveLinkHubPlaybackWidget::CompareDisplayFormat

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Widgets/SLiveLinkHubPlaybackWidget.h, строка 178 · prototype

```
bool SLiveLinkHubPlaybackWidget::CompareDisplayFormat(EFrameNumberDisplayFormats InDisplayFormat) const
```

[Разбор связанной реализации](symbols-0078.md#sym-77514)

Комментарий исходника

```
Validates the current display format is set to the given format.
```

<a id="sym-77575"></a>

## SLiveLinkHubPlaybackWidget::SetPlayRate

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Widgets/SLiveLinkHubPlaybackWidget.h, строка 181 · prototype

```
void SLiveLinkHubPlaybackWidget::SetPlayRate(float InPlayRate)
```

[Разбор связанной реализации](symbols-0078.md#sym-77515)

Комментарий исходника

```
Set the play rate (time dilation multiplier).
```

<a id="sym-77576"></a>

## SLiveLinkHubPlaybackWidget::GetDisplayFormatAsText

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Widgets/SLiveLinkHubPlaybackWidget.h, строка 184 · prototype

```
FText SLiveLinkHubPlaybackWidget::GetDisplayFormatAsText() const
```

[Разбор связанной реализации](symbols-0078.md#sym-77516)

Комментарий исходника

```
Retrieve the text version of the display format.
```

<a id="sym-77577"></a>

## SLiveLinkHubPlaybackWidget::GetFrameRate

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Widgets/SLiveLinkHubPlaybackWidget.h, строка 187 · prototype

```
FFrameRate SLiveLinkHubPlaybackWidget::GetFrameRate() const
```

[Разбор связанной реализации](symbols-0078.md#sym-77517)

Комментарий исходника

```
The frame rate, used for number inputs.
```

<a id="sym-77578"></a>

## SLiveLinkHubPlaybackWidget::SecondsToFrameTime

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Widgets/SLiveLinkHubPlaybackWidget.h, строка 190 · prototype

```
FQualifiedFrameTime SLiveLinkHubPlaybackWidget::SecondsToFrameTime(double InTime) const
```

[Разбор связанной реализации](symbols-0078.md#sym-77518)

Комментарий исходника

```
Convert raw seconds to frame time.
```

<a id="sym-77579"></a>

## SLiveLinkHubPlaybackWidget::GetPlayForwardIcon

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Widgets/SLiveLinkHubPlaybackWidget.h, строка 193 · prototype

```
const FSlateBrush * SLiveLinkHubPlaybackWidget::GetPlayForwardIcon() const
```

[Разбор связанной реализации](symbols-0078.md#sym-77519)

Комментарий исходника

```
The forward icon to use for the play forward button.
```

<a id="sym-77580"></a>

## SLiveLinkHubPlaybackWidget::GetPlayReverseIcon

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Widgets/SLiveLinkHubPlaybackWidget.h, строка 195 · prototype

```
const FSlateBrush * SLiveLinkHubPlaybackWidget::GetPlayReverseIcon() const
```

[Разбор связанной реализации](symbols-0078.md#sym-77520)

Комментарий исходника

```
The reverse icon to use for the play reverse button.
```

<a id="sym-77581"></a>

## SLiveLinkHubPlaybackWidget::GetLoopIcon

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Widgets/SLiveLinkHubPlaybackWidget.h, строка 197 · prototype

```
const FSlateBrush * SLiveLinkHubPlaybackWidget::GetLoopIcon() const
```

[Разбор связанной реализации](symbols-0078.md#sym-77521)

Комментарий исходника

```
The loop icon to use for the loop button.
```

<a id="sym-77582"></a>

## SLiveLinkHubPlaybackWidget::GetLoopTooltip

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Widgets/SLiveLinkHubPlaybackWidget.h, строка 199 · prototype

```
FText SLiveLinkHubPlaybackWidget::GetLoopTooltip() const
```

[Разбор связанной реализации](symbols-0078.md#sym-77522)

Комментарий исходника

```
The tooltip for the loop button.
```

<a id="sym-77583"></a>

## SLiveLinkHubPlaybackWidget::MakePlaybackSettingsDropdown

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Widgets/SLiveLinkHubPlaybackWidget.h, строка 202 · prototype

```
TSharedRef<SWidget> SLiveLinkHubPlaybackWidget::MakePlaybackSettingsDropdown()
```

[Разбор связанной реализации](symbols-0078.md#sym-77523)

Комментарий исходника

```
Create the dropdown box for playback settings.
```

<a id="sym-77584"></a>

## SLiveLinkHubPlaybackWidget::MakePlayRateMenuContent

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Widgets/SLiveLinkHubPlaybackWidget.h, строка 205 · prototype

```
TSharedRef<SWidget> SLiveLinkHubPlaybackWidget::MakePlayRateMenuContent()
```

[Разбор связанной реализации](symbols-0078.md#sym-77525)

Комментарий исходника

```
Make the menu content that allows picking a play rate.
```

<a id="sym-77585"></a>

## SLiveLinkHubPlaybackWidget::MakeUpgradingWidget

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Widgets/SLiveLinkHubPlaybackWidget.h, строка 208 · prototype

```
TSharedRef<SWidget> SLiveLinkHubPlaybackWidget::MakeUpgradingWidget()
```

[Разбор связанной реализации](symbols-0078.md#sym-77528)

Комментарий исходника

```
The widget used for displaying upgrade notifications.
```

<a id="sym-77586"></a>

## SLiveLinkHubPlaybackWidget::GetUpgradeText

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Widgets/SLiveLinkHubPlaybackWidget.h, строка 211 · prototype

```
FText SLiveLinkHubPlaybackWidget::GetUpgradeText() const
```

[Разбор связанной реализации](symbols-0078.md#sym-77530)

Комментарий исходника

```
Get the text displayed in the upgrade notification.
```

<a id="sym-77587"></a>

## SLiveLinkHubPlaybackWidget::GetUpgradePercent

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Widgets/SLiveLinkHubPlaybackWidget.h, строка 214 · prototype

```
float SLiveLinkHubPlaybackWidget::GetUpgradePercent() const
```

[Разбор связанной реализации](symbols-0078.md#sym-77531)

Комментарий исходника

```
The percent the upgrade has finished.
```

<a id="sym-77588"></a>

## SLiveLinkHubPlaybackWidget::IsPlaybackEnabled

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Widgets/SLiveLinkHubPlaybackWidget.h, строка 217 · prototype

```
bool SLiveLinkHubPlaybackWidget::IsPlaybackEnabled() const
```

[Разбор связанной реализации](symbols-0078.md#sym-77532)

Комментарий исходника

```
Returns whether the playback widgets should be enabled or not by calling the IsPlaybackEnabledDelegate delegate.
```

<a id="sym-77589"></a>

## SLiveLinkHubPlaybackWidget::HandleAndFocusTimeSlider

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Widgets/SLiveLinkHubPlaybackWidget.h, строка 220 · prototype

```
FReply SLiveLinkHubPlaybackWidget::HandleAndFocusTimeSlider() const
```

[Разбор связанной реализации](symbols-0078.md#sym-77533)

Комментарий исходника

```
Returns a FReply::Handled() and focuses the time slider. Useful so the user can click the play button but scrub using left and right keys.
```

<a id="sym-77590"></a>

## SLiveLinkHubSettings::SLATE_BEGIN_ARGS

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Widgets/SLiveLinkHubSettings.h, строка 31 · function

```
SLiveLinkHubSettings::SLATE_BEGIN_ARGS(SLiveLinkHubSettings)
```

AST · строки 31–31

```
31 Пустое тело функции.
```

<a id="sym-77591"></a>

## SLiveLinkHubSettings::SLATE_END_ARGS

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Widgets/SLiveLinkHubSettings.h, строка 32 · prototype

```
SLiveLinkHubSettings::SLATE_END_ARGS() const
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-77592"></a>

## SLiveLinkHubSettings::Construct

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Widgets/SLiveLinkHubSettings.h, строка 40 · function

```
void SLiveLinkHubSettings::Construct(const FArguments & InArgs)
```

AST · строки 40–77

```
42 Вызывает UnregisterSettings()
45 Объявляет — ISettingsEditorModule* SettingsEditorModule = static_cast<ISettingsEditorModule*>(FModuleManager::Get().LoadModule("SettingsEditor"));
46 Вызывает SettingsEditorModule->SetShouldRegisterSettingCallback(FShouldRegisterSettingsDelegate::CreateLambda([](UDeveloperSettings* Settings) { return false; }))
49 Вызывает FGlobalTabmanager::Get()->UnregisterTabSpawner(SettingsTabId)
51 Вызывает FGlobalTabmanager::Get()->RegisterTabSpawner(SettingsTabId, FOnSpawnTab::CreateRaw(this, &SLiveLinkHubSettings::SpawnSettingsTab)) .SetDisplayName(LOCTEXT("LiveLinkHubSettingsTabLabel", "Settings")) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Details"))
55 Объявляет — const FToolBarStyle& ToolbarStyle = FAppStyle::Get().GetWidgetStyle<FToolBarStyle>("SlimToolbar");
57 Операция — ChildSlot [ SNew(SBox) .Padding(FMargin(0, 4.0f, 4.0f, 4.0f)) [ SNew(SComboButton) .ContentPadding(FMargin(2.0, 4.0)) .ButtonStyle(&ToolbarStyle.ButtonStyle) .ComboButtonStyle(&ToolbarStyle.ComboButtonStyle) .ForegroundColor(FSlateColor::UseStyle()) .ToolTipText(LOCTEXT("SettingsToolTip", "Settings")) .ButtonContent() [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(FAppStyle::Get().GetBrush("FullBlueprintEditor.EditGlobalOptions")) ] .OnGetMenuContent(this, &SLiveLinkHubSettings::OnSettingsComboBoxOpen) ] ]
```

<a id="sym-77593"></a>

## SLiveLinkHubSettings::Construct::__anon7626b3d10102

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Widgets/SLiveLinkHubSettings.h, строка 46 · function

```
SLiveLinkHubSettings::Construct::__anon7626b3d10102(UDeveloperSettings* Settings)
```

Лямбда AST · строки 46–46

```
46 Захват лямбды — []
46 Возвращает false
```

<a id="sym-77594"></a>

## SLiveLinkHubSettings::~SLiveLinkHubSettings

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Widgets/SLiveLinkHubSettings.h, строка 79 · function

```
SLiveLinkHubSettings::~SLiveLinkHubSettings()
```

AST · строки 79–82

```
81 Вызывает FGlobalTabmanager::Get()->UnregisterTabSpawner(SettingsTabId)
```

<a id="sym-77595"></a>

## SLiveLinkHubSettings::UnregisterSettings

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Widgets/SLiveLinkHubSettings.h, строка 85 · function

```
void SLiveLinkHubSettings::UnregisterSettings()
```

AST · строки 85–117

```
87 Объявляет — ISettingsModule& SettingsModule = FModuleManager::GetModuleChecked<ISettingsModule>("Settings");
89 Объявляет — TArray<FName> ContainerNames;
90 Вызывает SettingsModule.GetContainerNames(ContainerNames)
92 Объявляет — const TArray<FName>& SettingsToDisplay = GetDefault<ULiveLinkHubSettings>()->ProjectSettingsToDisplay;
94 Перебор — for (FName ContainerName : ContainerNames)
96   Если (TSharedPtr<ISettingsContainer> Container = SettingsModule.GetContainer(ContainerName))
98     Объявляет — TArray<TSharedPtr<ISettingsCategory>> Categories;
99     Вызывает Container->GetCategories(Categories)
101     Перебор — for (TSharedPtr<ISettingsCategory> SettingsCategory : Categories)
103       Объявляет — TArray<TSharedPtr<ISettingsSection>> Sections;
104       Объявляет — constexpr bool bIgnoreVisibility = true;
105       Вызывает SettingsCategory->GetSections(Sections, bIgnoreVisibility)
107       Перебор — for (TSharedPtr<ISettingsSection> Section : Sections)
109         Если (!SettingsToDisplay.Contains(Section->GetName()))
111           Вызывает SettingsModule.UnregisterSettings(Container->GetName(), SettingsCategory->GetName(), Section->GetName())
```

<a id="sym-77596"></a>

## SLiveLinkHubSettings::OnSettingsComboBoxOpen

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Widgets/SLiveLinkHubSettings.h, строка 120 · function

```
TSharedRef<SWidget> SLiveLinkHubSettings::OnSettingsComboBoxOpen() const
```

AST · строки 120–153

```
122 Объявляет — const FUIAction OpenHubSettingsAction( FExecuteAction::CreateLambda([TabId = SettingsTabId] { if (ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings")) { FGlobalTabmanager::Get()->TryInvokeTab(TabId); } }), FCanExecuteAction(), FIsActionChecked());
131 Объявляет — const bool CloseAfterSelection = true;
132 Объявляет — FMenuBuilder MenuBuilder(CloseAfterSelection, NULL);
134 Вызывает MenuBuilder.BeginSection("HubSettings", LOCTEXT("HubSettingsLabel", "Hub Settings"))
135 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("SettingsMenuEntry", "Settings..."), LOCTEXT("SettingsMenuEntry_ToolTip", "Open the Settings tab."), FSlateIcon(FAppStyle::GetAppStyleSetName(), "EditorPreferences.TabIcon"), OpenHubSettingsAction, NAME_None, EUserInterfaceActionType::Button)
142 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("PluginsMenuEntry", "Plugins..."), LOCTEXT("PluginsMenuEntry_ToolTip", "Open the Plugins Browser tab."), FSlateIcon("PluginStyle", "Plugins.TabIcon"), FExecuteAction::CreateStatic([]() { FGlobalTabmanager::Get()->TryInvokeTab(FName("PluginsEditor")); }))
150 Вызывает MenuBuilder.EndSection()
152 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-77597"></a>

## SLiveLinkHubSettings::OnSettingsComboBoxOpen::__anon7626b3d10202

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Widgets/SLiveLinkHubSettings.h, строка 124 · function

```
SLiveLinkHubSettings::OnSettingsComboBoxOpen::__anon7626b3d10202
```

Лямбда AST · строки 124–129

```
123 Захват лямбды — [TabId = SettingsTabId]
125 Если (ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings"))
127   Вызывает FGlobalTabmanager::Get()->TryInvokeTab(TabId)
```

<a id="sym-77598"></a>

## SLiveLinkHubSettings::OnSettingsComboBoxOpen::__anon7626b3d10302

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Widgets/SLiveLinkHubSettings.h, строка 147 · function

```
SLiveLinkHubSettings::OnSettingsComboBoxOpen::__anon7626b3d10302()
```

Лямбда AST · строки 147–149

```
146 Захват лямбды — []
148 Вызывает FGlobalTabmanager::Get()->TryInvokeTab(FName("PluginsEditor"))
```

<a id="sym-77599"></a>

## SLiveLinkHubSettings::SpawnSettingsTab

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Widgets/SLiveLinkHubSettings.h, строка 156 · function

```
TSharedRef<SDockTab> SLiveLinkHubSettings::SpawnSettingsTab(const FSpawnTabArgs & SpawnTabArgs)
```

AST · строки 156–179

```
158 Объявляет — TSharedRef<SWidget> SettingsEditor = SNullWidget::NullWidget;
159 Объявляет — ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings");
161 Если (SettingsModule != nullptr)
163   Объявляет — ISettingsContainerPtr SettingsContainer = SettingsModule->GetContainer("Project");
165   Если (SettingsContainer.IsValid())
167     Объявляет — ISettingsEditorModule& SettingsEditorModule = FModuleManager::GetModuleChecked<ISettingsEditorModule>("SettingsEditor");
169     Записывает в SettingsEditorModel значение SettingsEditorModule.CreateModel(SettingsContainer.ToSharedRef())
170     Записывает в SettingsEditor значение SettingsEditorModule.CreateEditor(SettingsEditorModel.ToSharedRef())
174 Возвращает SNew(SDockTab) .TabRole(ETabRole::NomadTab) [ SettingsEditor ]
```

<a id="sym-77600"></a>

## SLiveLinkHubTimeSlider::Construct

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Widgets/SLiveLinkHubTimeSlider.cpp, строка 5 · function

```
void SLiveLinkHubTimeSlider::Construct(const FArguments & InArgs)
```

AST · строки 5–10

```
7 Записывает в BufferRanges значение (InArgs._BufferRange)
9 Вызывает SSimpleTimeSlider::Construct(InArgs._BaseArgs)
```

<a id="sym-77601"></a>

## SLiveLinkHubTimeSlider::OnPaint

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Widgets/SLiveLinkHubTimeSlider.cpp, строка 12 · function

```
int32 SLiveLinkHubTimeSlider::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 12–17

```
14 Объявляет — int32 Result = SSimpleTimeSlider::OnPaint(Args, AllottedGeometry, MyCullingRect, OutDrawElements, LayerId, InWidgetStyle, bParentEnabled);
15 Вызывает OnPaintExtendedSlider(MirrorLabels.Get(), AllottedGeometry, MyCullingRect, OutDrawElements, LayerId, InWidgetStyle, bParentEnabled)
16 Возвращает Result
```

<a id="sym-77602"></a>

## SLiveLinkHubTimeSlider::OnPaintExtendedSlider

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Widgets/SLiveLinkHubTimeSlider.cpp, строка 19 · function

```
void SLiveLinkHubTimeSlider::OnPaintExtendedSlider(bool bMirrorLabels,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 19–59

```
21 Объявляет — const bool bEnabled = bParentEnabled;
22 Объявляет — const ESlateDrawEffect DrawEffects = bEnabled ? ESlateDrawEffect::None : ESlateDrawEffect::DisabledEffect;
24 Объявляет — TRange<double> LocalViewRange = ViewRange.Get();
25 Объявляет — const float LocalViewRangeMin = LocalViewRange.GetLowerBoundValue();
26 Объявляет — const float LocalViewRangeMax = LocalViewRange.GetUpperBoundValue();
27 Объявляет — const float LocalSequenceLength = LocalViewRangeMax-LocalViewRangeMin;
29 Если (LocalSequenceLength > 0)
31   Объявляет — FScrubRangeToScreen RangeToScreen(LocalViewRange, AllottedGeometry.GetLocalSize());
33   Перебор — for (const TRange<double>& BufferRange : BufferRanges.Get())
35     Объявляет — float LeftBuffer = RangeToScreen.InputToLocalX(BufferRange.GetLowerBoundValue());
36     Объявляет — float RightBuffer = RangeToScreen.InputToLocalX(BufferRange.GetUpperBoundValue());
37     Объявляет — float Height = AllottedGeometry.GetLocalSize().Y * ClampRangeHighlightSize.Get();
39     Объявляет — FPaintGeometry RangeGeometry;
40     Если (bMirrorLabels)
42       Записывает в RangeGeometry значение AllottedGeometry.ToPaintGeometry(FVector2f(RightBuffer-LeftBuffer, Height), FSlateLayoutTransform(FVector2f(LeftBuffer, 0)))
44     Иначе
46       Записывает в RangeGeometry значение AllottedGeometry.ToPaintGeometry(FVector2f(RightBuffer-LeftBuffer, AllottedGeometry.GetLocalSize().Y), FSlateLayoutTransform(FVector2f(LeftBuffer, AllottedGeometry.GetLocalSize().Y - Height / 3.f)))
49     Вызывает FSlateDrawElement::MakeBox( OutDrawElements, ++LayerId, RangeGeometry, CursorBackground, DrawEffects, FLinearColor::White )
```

<a id="sym-77603"></a>

## SLiveLinkHubTimeSlider::SLATE_BEGIN_ARGS

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Widgets/SLiveLinkHubTimeSlider.h, строка 16 · function

```
SLiveLinkHubTimeSlider::SLATE_BEGIN_ARGS(SLiveLinkHubTimeSlider)
```

AST · строки 16–17

```
17 Пустое тело функции.
```

<a id="sym-77604"></a>

## SLiveLinkHubTimeSlider::SLATE_ATTRIBUTE

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Widgets/SLiveLinkHubTimeSlider.h, строка 19 · prototype

```
SLiveLinkHubTimeSlider::SLATE_ATTRIBUTE(UE::LiveLinkHub::RangeHelpers::Private::TRangeArray<double>,BufferRange)
```

[Одноимённые определения макроса](macros.md#macro-1805)

Комментарий исходника

```
The buffered frame size.
```

<a id="sym-77605"></a>

## SLiveLinkHubTimeSlider::OnPaint

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Widgets/SLiveLinkHubTimeSlider.h, строка 32 · prototype

```
int32 SLiveLinkHubTimeSlider::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-0078.md#sym-77601)

<a id="sym-77606"></a>

## SLiveLinkHubTimeSlider::OnPaintExtendedSlider

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Widgets/SLiveLinkHubTimeSlider.h, строка 35 · prototype

```
void SLiveLinkHubTimeSlider::OnPaintExtendedSlider(bool bMirrorLabels,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-0078.md#sym-77602)

Комментарий исходника

```
Paint live link hub specific slider details.
```

<a id="sym-77607"></a>

## SLiveLinkHubTopologyModeSwitcher::SLATE_BEGIN_ARGS

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Widgets/SLiveLinkHubTopologyModeSwitcher.h, строка 21 · function

```
SLiveLinkHubTopologyModeSwitcher::SLATE_BEGIN_ARGS(SLiveLinkHubTopologyModeSwitcher)
```

AST · строки 21–22

```
22 Пустое тело функции.
```

<a id="sym-77608"></a>

## SLiveLinkHubTopologyModeSwitcher::SLATE_END_ARGS

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Widgets/SLiveLinkHubTopologyModeSwitcher.h, строка 23 · function

```
SLiveLinkHubTopologyModeSwitcher::SLATE_END_ARGS()
```

Границы Ctags · строки 23–78

```
27 Объявляет — TSharedPtr<FLiveLinkHub> LiveLinkHub = FLiveLinkHub::Get();
29 Объявляет — const bool bReadOnly = !LiveLinkHub->CanSetTopologyMode();
31 Объявляет — const ELiveLinkTopologyMode Mode = LiveLinkHub->GetTopologyMode();
33 Объявляет — FText ModeTooltip = GetModeTooltip(Mode);
35 Если (bReadOnly)
37   Записывает в ModeTooltip значение FText::Format(LOCTEXT("ReadOnlyToolTip", "{0}\nNote: Since the mode was set by a command line, it cannot be changed at runtime."), ModeTooltip)
40 Записывает в HubModeIcon значение FSlateStyleRegistry::FindSlateStyle("LiveLinkStyle")->GetBrush("LiveLinkHub.HubMode")
41 Записывает в SpokeModeIcon значение FSlateStyleRegistry::FindSlateStyle("LiveLinkStyle")->GetBrush("LiveLinkHub.SpokeMode")
43 Объявляет — const FToolBarStyle& ToolbarStyle = FAppStyle::Get().GetWidgetStyle<FToolBarStyle>("SlimToolbar");
45 Объявляет — const bool bCanSetTopologyMode = FLiveLinkHub::Get()->CanSetTopologyMode();
47 Операция — ChildSlot [ SAssignNew(ModeButton, SComboButton) .ContentPadding(FMargin(0.0)) .ButtonStyle(&ToolbarStyle.ButtonStyle) .ComboButtonStyle(&ToolbarStyle.ComboButtonStyle) .ForegroundColor(FSlateColor::UseStyle()) .ToolTipText(ModeTooltip) .IsEnabled(bCanSetTopologyMode) .ButtonContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(SImage) .DesiredSizeOverride(FVector2D{16, 16}) .Image(this, &SLiveLinkHubTopologyModeSwitcher::GetModeIcon) ] + SHorizontalBox::Slot() .Padding(FMargin(4.0, 0.0, 0.0, 0.0)) .AutoWidth() [ SAssignNew(ButtonContent, STextBlock) .Text(UEnum::GetDisplayValueAsText(Mode)) ] ] .OnGetMenuContent(this, &SLiveLinkHubTopologyModeSwitcher::OnGetMenuContent) ]
77 Вызывает LiveLinkHub->OnTopologyModeChanged().AddSP(this, &SLiveLinkHubTopologyModeSwitcher::OnModeChanged)
```

<a id="sym-77609"></a>

## SLiveLinkHubTopologyModeSwitcher::~SLiveLinkHubTopologyModeSwitcher

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Widgets/SLiveLinkHubTopologyModeSwitcher.h, строка 80 · function

```
SLiveLinkHubTopologyModeSwitcher::~SLiveLinkHubTopologyModeSwitcher()
```

AST · строки 80–86

```
82 Если (TSharedPtr<FLiveLinkHub> LiveLinkHub = FLiveLinkHub::Get())
84   Вызывает LiveLinkHub->OnTopologyModeChanged().RemoveAll(this)
```

<a id="sym-77610"></a>

## SLiveLinkHubTopologyModeSwitcher::OnModeClicked

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Widgets/SLiveLinkHubTopologyModeSwitcher.h, строка 90 · function

```
FReply SLiveLinkHubTopologyModeSwitcher::OnModeClicked()
```

AST · строки 90–94

```
92 Вызывает FLiveLinkHub::Get()->ToggleTopologyMode()
93 Возвращает FReply::Handled()
```

<a id="sym-77611"></a>

## SLiveLinkHubTopologyModeSwitcher::OnModeChanged

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Widgets/SLiveLinkHubTopologyModeSwitcher.h, строка 97 · function

```
void SLiveLinkHubTopologyModeSwitcher::OnModeChanged(ELiveLinkTopologyMode Mode)
```

AST · строки 97–109

```
99 Объявляет — UEnum* Enum = StaticEnum<ELiveLinkTopologyMode>();
101 Объявляет — ELiveLinkTopologyMode OtherMode = ELiveLinkTopologyMode::Spoke;
102 Если (Mode == ELiveLinkTopologyMode::Spoke)
104   Записывает в OtherMode значение ELiveLinkTopologyMode::Hub
107 Вызывает ButtonContent->SetText(UEnum::GetDisplayValueAsText(Mode))
108 Вызывает ModeButton->SetToolTipText(FText::Format(LOCTEXT("ButtonContentToolTip", "{0}\nClick to change to {1} mode"), GetModeTooltip(Mode), UEnum::GetDisplayValueAsText(OtherMode)))
```

<a id="sym-77612"></a>

## SLiveLinkHubTopologyModeSwitcher::GetModeIcon

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Widgets/SLiveLinkHubTopologyModeSwitcher.h, строка 111 · function

```
const FSlateBrush * SLiveLinkHubTopologyModeSwitcher::GetModeIcon() const
```

AST · строки 111–122

```
113 Объявляет — const ELiveLinkTopologyMode Mode = FLiveLinkHub::Get()->GetTopologyMode();
114 Если (Mode == ELiveLinkTopologyMode::Spoke)
116   Возвращает SpokeModeIcon
118 Иначе
120   Возвращает HubModeIcon
```

<a id="sym-77613"></a>

## SLiveLinkHubTopologyModeSwitcher::OnGetMenuContent

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Widgets/SLiveLinkHubTopologyModeSwitcher.h, строка 124 · function

```
TSharedRef<SWidget> SLiveLinkHubTopologyModeSwitcher::OnGetMenuContent() const
```

AST · строки 124–167

```
127 Объявляет — const bool CloseAfterSelection = true;
128 Объявляет — FMenuBuilder MenuBuilder(CloseAfterSelection, NULL);
130 Вызывает MenuBuilder.BeginSection("OperationMode", LOCTEXT("OperationModeLabel", "Operation Mode"))
132 Объявляет — const bool bCanSetSpokeMode = FLiveLinkHub::Get()->GetTopologyMode() != ELiveLinkTopologyMode::Spoke;
133 Объявляет — const bool bCanSetHubMode = FLiveLinkHub::Get()->GetTopologyMode() != ELiveLinkTopologyMode::Hub;
135 Объявляет — FExecuteAction ToggleModeAction = FExecuteAction::CreateLambda([]() { FLiveLinkHub::Get()->ToggleTopologyMode(); });
140 Объявляет — FUIAction SpokeAction;
141 Записывает в SpokeAction.CanExecuteAction значение FCanExecuteAction::CreateLambda([bCanSetSpokeMode]() { return bCanSetSpokeMode; })
142 Записывает в SpokeAction.ExecuteAction значение ToggleModeAction
144 Объявляет — FUIAction HubAction;
145 Записывает в HubAction.CanExecuteAction значение FCanExecuteAction::CreateLambda([bCanSetHubMode]() { return bCanSetHubMode; })
146 Записывает в HubAction.ExecuteAction значение ToggleModeAction
149 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("SpokeModeEntry", "Spoke"), GetModeTooltip(ELiveLinkTopologyMode::Spoke), FSlateIcon("LiveLinkStyle", "LiveLinkHub.SpokeMode"), MoveTemp(SpokeAction), NAME_None, EUserInterfaceActionType::Button)
157 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("HubModeEntry", "Hub"), GetModeTooltip(ELiveLinkTopologyMode::Hub), FSlateIcon("LiveLinkStyle", "LiveLinkHub.HubMode"), MoveTemp(HubAction), NAME_None, EUserInterfaceActionType::Button)
164 Вызывает MenuBuilder.EndSection()
166 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-77614"></a>

## SLiveLinkHubTopologyModeSwitcher::OnGetMenuContent::__anon89a7c9cb0102

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Widgets/SLiveLinkHubTopologyModeSwitcher.h, строка 136 · function

```
SLiveLinkHubTopologyModeSwitcher::OnGetMenuContent::__anon89a7c9cb0102()
```

Лямбда AST · строки 136–138

```
135 Захват лямбды — []
137 Вызывает FLiveLinkHub::Get()->ToggleTopologyMode()
```

<a id="sym-77615"></a>

## SLiveLinkHubTopologyModeSwitcher::OnGetMenuContent::__anon89a7c9cb0202

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Widgets/SLiveLinkHubTopologyModeSwitcher.h, строка 141 · function

```
SLiveLinkHubTopologyModeSwitcher::OnGetMenuContent::__anon89a7c9cb0202()
```

Лямбда AST · строки 141–141

```
141 Захват лямбды — [bCanSetSpokeMode]
141 Возвращает bCanSetSpokeMode
```

<a id="sym-77616"></a>

## SLiveLinkHubTopologyModeSwitcher::OnGetMenuContent::__anon89a7c9cb0302

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Widgets/SLiveLinkHubTopologyModeSwitcher.h, строка 145 · function

```
SLiveLinkHubTopologyModeSwitcher::OnGetMenuContent::__anon89a7c9cb0302()
```

Лямбда AST · строки 145–145

```
145 Захват лямбды — [bCanSetHubMode]
145 Возвращает bCanSetHubMode
```

<a id="sym-77617"></a>

## SLiveLinkHubTopologyModeSwitcher::GetModeTooltip

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Widgets/SLiveLinkHubTopologyModeSwitcher.h, строка 170 · function

```
FText SLiveLinkHubTopologyModeSwitcher::GetModeTooltip(ELiveLinkTopologyMode InMode)
```

AST · строки 170–175

```
172 Объявляет — UEnum* Enum = StaticEnum<ELiveLinkTopologyMode>();
173 Объявляет — const int32 ModeEnumIndex = Enum->GetIndexByValue(static_cast<int64>(InMode));
174 Возвращает Enum->GetToolTipTextByIndex(ModeEnumIndex)
```

<a id="sym-77618"></a>

## SLiveLinkRecordingSessionInfo::Construct

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Widgets/SLiveLinkRecordingSessionInfo.cpp, строка 15 · function

```
void SLiveLinkRecordingSessionInfo::Construct(const FArguments & InArgs)
```

AST · строки 15–110

```
17 Объявляет — const FMargin IntraElementPadding = FMargin(6.0, 4.0);
19 Объявляет — ILiveLinkRecordingSession& SessionInfo = ILiveLinkRecordingSession::Get();
21 Операция — ChildSlot [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ SNew(STextBlock) .Margin(IntraElementPadding) .Text(LOCTEXT("SessionEditLabel", "Session")) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ SNew(SEditableTextBox) .MinDesiredWidth(60) .Padding(IntraElementPadding) .Text_Lambda([&SessionInfo] { return FText::FromString(SessionInfo.GetSessionName()); }) .OnTextCommitted_Lambda([&SessionInfo] (const FText& InText, ETextCommit::Type) { SessionInfo.SetSessionName(InText.ToString()); }) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ SNew(STextBlock) .Margin(IntraElementPadding) .Text(LOCTEXT("SlateEditLabel", "Slate")) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ SNew(SEditableTextBox) .Padding(IntraElementPadding) .MinDesiredWidth(60) .Text_Lambda([&SessionInfo] { return FText::FromString(SessionInfo.GetSlateName()); }) .OnTextCommitted_Lambda([&SessionInfo] (const FText& InText, ETextCommit::Type) { SessionInfo.SetSlateName(InText.ToString()); }) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ SNew(STextBlock) .Margin(IntraElementPadding) .Text(LOCTEXT("TakeEditLabel", "Take")) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ SNew(SEditableTextBox) .MinDesiredWidth(20) .Padding(IntraElementPadding) .Text_Lambda([&SessionInfo] { return FText::FromString(LexToString(SessionInfo.GetTakeNumber())); }) .OnTextCommitted_Lambda( [&SessionInfo] (const FText& InText, ETextCommit::Type) { int32 TakeNumber; LexFromString(TakeNumber, *InText.ToString()); SessionInfo.SetTakeNumber(TakeNumber); }) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() .Padding(IntraElementPadding) [ SNew(SPositiveActionButton) .Icon(FAppStyle::Get().GetBrush("Icons.Plus")) .ToolTipText(LOCTEXT("IncrementTake_ToolTip", "Increment the current take number")) .OnClicked_Lambda( [&SessionInfo] () -> FReply { SessionInfo.SetTakeNumber(SessionInfo.GetTakeNumber() + 1); return FReply::Handled(); }) ] ]
```

<a id="sym-77619"></a>

## SLiveLinkRecordingSessionInfo::Construct::__anon9ca992090102

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Widgets/SLiveLinkRecordingSessionInfo.cpp, строка 39 · function

```
SLiveLinkRecordingSessionInfo::Construct::__anon9ca992090102
```

Лямбда AST · строки 39–39

```
39 Захват лямбды — [&SessionInfo]
39 Возвращает FText::FromString(SessionInfo.GetSessionName())
```

<a id="sym-77620"></a>

## SLiveLinkRecordingSessionInfo::Construct::__anon9ca992090202

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Widgets/SLiveLinkRecordingSessionInfo.cpp, строка 42 · function

```
SLiveLinkRecordingSessionInfo::Construct::__anon9ca992090202(const FText& InText, ETextCommit::Type)
```

Лямбда AST · строки 42–44

```
40 Захват лямбды — [&SessionInfo]
43 Вызывает SessionInfo.SetSessionName(InText.ToString())
```

<a id="sym-77621"></a>

## SLiveLinkRecordingSessionInfo::Construct::__anon9ca992090302

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Widgets/SLiveLinkRecordingSessionInfo.cpp, строка 61 · function

```
SLiveLinkRecordingSessionInfo::Construct::__anon9ca992090302
```

Лямбда AST · строки 61–61

```
61 Захват лямбды — [&SessionInfo]
61 Возвращает FText::FromString(SessionInfo.GetSlateName())
```

<a id="sym-77622"></a>

## SLiveLinkRecordingSessionInfo::Construct::__anon9ca992090402

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Widgets/SLiveLinkRecordingSessionInfo.cpp, строка 64 · function

```
SLiveLinkRecordingSessionInfo::Construct::__anon9ca992090402(const FText& InText, ETextCommit::Type)
```

Лямбда AST · строки 64–66

```
62 Захват лямбды — [&SessionInfo]
65 Вызывает SessionInfo.SetSlateName(InText.ToString())
```

<a id="sym-77623"></a>

## SLiveLinkRecordingSessionInfo::Construct::__anon9ca992090502

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Widgets/SLiveLinkRecordingSessionInfo.cpp, строка 83 · function

```
SLiveLinkRecordingSessionInfo::Construct::__anon9ca992090502
```

Лямбда AST · строки 83–83

```
83 Захват лямбды — [&SessionInfo]
83 Возвращает FText::FromString(LexToString(SessionInfo.GetTakeNumber()))
```

<a id="sym-77624"></a>

## SLiveLinkRecordingSessionInfo::Construct::__anon9ca992090602

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Widgets/SLiveLinkRecordingSessionInfo.cpp, строка 87 · function

```
SLiveLinkRecordingSessionInfo::Construct::__anon9ca992090602(const FText& InText, ETextCommit::Type)
```

Лямбда AST · строки 87–91

```
85 Захват лямбды — [&SessionInfo]
88 Объявляет — int32 TakeNumber;
89 Вызывает LexFromString(TakeNumber, *InText.ToString())
90 Вызывает SessionInfo.SetTakeNumber(TakeNumber)
```

<a id="sym-77625"></a>

## SLiveLinkRecordingSessionInfo::Construct::__anon9ca992090702

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Widgets/SLiveLinkRecordingSessionInfo.cpp, строка 104 · function

```
FReply SLiveLinkRecordingSessionInfo::Construct::__anon9ca992090702()
```

Лямбда AST · строки 104–107

```
102 Захват лямбды — [&SessionInfo]
105 Вызывает SessionInfo.SetTakeNumber(SessionInfo.GetTakeNumber() + 1)
106 Возвращает FReply::Handled()
```

<a id="sym-77626"></a>

## SLiveLinkRecordingSessionInfo::SLATE_BEGIN_ARGS

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Widgets/SLiveLinkRecordingSessionInfo.h, строка 12 · function

```
SLiveLinkRecordingSessionInfo::SLATE_BEGIN_ARGS(SLiveLinkRecordingSessionInfo)
```

AST · строки 12–12

```
12 Пустое тело функции.
```

<a id="sym-77627"></a>

## SLiveLinkRecordingSessionInfo::SLATE_END_ARGS

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Widgets/SLiveLinkRecordingSessionInfo.h, строка 13 · prototype

```
SLiveLinkRecordingSessionInfo::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-77628"></a>

## SLiveLinkTimecode::GetIconColor

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Widgets/SLiveLinkTimecode.cpp, строка 27 · function

```
FSlateColor SLiveLinkTimecode::GetIconColor() const
```

AST · строки 27–40

```
29 Объявляет — const ULiveLinkHubTimeAndSyncSettings* TimeAndSyncSettings = GetDefault<ULiveLinkHubTimeAndSyncSettings>();
30 Объявляет — const bool bCustomTimeStepEnabled = TimeAndSyncSettings->bUseLiveLinkHubAsCustomTimeStepSource;
32 Объявляет — TSharedPtr<FSlateStyleSet> Style = ILiveLinkModule::Get().GetStyle();
33 Если (bCustomTimeStepEnabled)
35   Объявляет — const UMediaProfile* Profile = IMediaProfileManager::Get().GetCurrentMediaProfile();
36   Объявляет — const bool bHasCustomTimeStep = Profile && Profile->GetCustomTimeStep() != nullptr;
37   Возвращает bHasCustomTimeStep ? Style->GetSlateColor("LiveLink.Color.Valid") : Style->GetSlateColor("LiveLink.Color.Error")
39 Возвращает FSlateColor(FLinearColor::Gray)
```

<a id="sym-77629"></a>

## SLiveLinkTimecode::GetStatusColor

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Widgets/SLiveLinkTimecode.cpp, строка 42 · function

```
FSlateColor SLiveLinkTimecode::GetStatusColor() const
```

AST · строки 42–57

```
44 Объявляет — const ULiveLinkHubTimeAndSyncSettings* TimeAndSyncSettings = GetDefault<ULiveLinkHubTimeAndSyncSettings>();
45 Объявляет — const bool bTimecodeSourceEnabled = TimeAndSyncSettings->bUseLiveLinkHubAsTimecodeSource;
47 Объявляет — TSharedPtr<FSlateStyleSet> Style = ILiveLinkModule::Get().GetStyle();
49 Если (bTimecodeSourceEnabled)
51   Объявляет — const UMediaProfile* Profile = IMediaProfileManager::Get().GetCurrentMediaProfile();
52   Объявляет — const bool bHasTimecodeProvider = Profile && Profile->GetTimecodeProvider() != nullptr;
53   Возвращает bHasTimecodeProvider ? Style->GetSlateColor("LiveLink.Color.Valid") : Style->GetSlateColor("LiveLink.Color.Error")
56 Возвращает FSlateColor(FLinearColor::Gray)
```

<a id="sym-77630"></a>

## SLiveLinkTimecode::GetTimecodeTooltip

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Widgets/SLiveLinkTimecode.cpp, строка 59 · function

```
FText SLiveLinkTimecode::GetTimecodeTooltip() const
```

AST · строки 59–89

```
61 Объявляет — const ULiveLinkHubTimeAndSyncSettings* TimeAndSyncSettings = GetDefault<ULiveLinkHubTimeAndSyncSettings>();
62 Объявляет — const bool bTimecodeSourceEnabled = TimeAndSyncSettings->bUseLiveLinkHubAsTimecodeSource;
63 Объявляет — const bool bCustomTimeStepEnabled = TimeAndSyncSettings->bUseLiveLinkHubAsCustomTimeStepSource;
65 Если (bCustomTimeStepEnabled)
67   Объявляет — const UMediaProfile* Profile = IMediaProfileManager::Get().GetCurrentMediaProfile();
68   Объявляет — const bool bHasCustomTimeStep = Profile && Profile->GetCustomTimeStep() != nullptr;
69   Если (!bHasCustomTimeStep)
71     Возвращает LOCTEXT("LiveLinkTimeCode_CustomTimeStepError", "Connected clients will not be synchronized unless you select both a framerate and a subject for the Custom Time Step.")
75 Если (bTimecodeSourceEnabled && !bCustomTimeStepEnabled)
77   Возвращает LOCTEXT("LiveLinkTimeCode_TimecodeConnected", "Sending Timecode data to connected editors.")
79 Иначе
79   Если (!bTimecodeSourceEnabled && bCustomTimeStepEnabled)
81     Возвращает LOCTEXT("LiveLinkTimeCode_CustomTimeStepConnected", "Sending CustomTimestep data to connected editors.")
83   Иначе
83     Если (bTimecodeSourceEnabled && bCustomTimeStepEnabled)
85       Возвращает LOCTEXT("LiveLinkTimeCode_TimecodeAndCustomTimeStepConnected", "Sending Timecode and CustomTimeStep data to connected editors.")
88 Возвращает LOCTEXT("LiveLinkTimeCode_NotConnected", "No Timecode or CustomTimeStep data shared with connected editors.")
```

<a id="sym-77631"></a>

## SLiveLinkTimecode::Construct

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Widgets/SLiveLinkTimecode.cpp, строка 91 · function

```
void SLiveLinkTimecode::Construct(const FArguments & InArgs)
```

AST · строки 91–152

```
93 Объявляет — const FLiveLinkHubModule& LiveLinkHubModule = FModuleManager::Get().GetModuleChecked<FLiveLinkHubModule>("LiveLinkHub");
94 Объявляет — const ISlateStyle* StyleSet = FSlateStyleRegistry::FindSlateStyle("LiveLinkStyle");
95 Вызывает check(StyleSet)
97 Операция — ChildSlot [ SNew(SHorizontalBox) .ToolTipText(this, &SLiveLinkTimecode::GetTimecodeTooltip) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(5, 0, 3, 0) [ SNew(SImage) .Image(FSlateIcon("LiveLinkStyle", "LiveLinkHub.TimecodeGenlock").GetIcon()) .ColorAndOpacity(this, &SLiveLinkTimecode::GetIconColor) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(FMargin(2, 0)) [ SNew(STimecode) .DisplayLabel(false) .TimecodeFont(FCoreStyle::Get().GetFontStyle(TEXT("NormalText"))) .LabelColor(this, &SLiveLinkTimecode::GetStatusColor) .TimecodeColor(this, &SLiveLinkTimecode::GetStatusColor) .Timecode(MakeAttributeLambda([] { return FApp::GetTimecode(); })) .bDisplaySubframes(false) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(FMargin(2, 2, 0, 2)) [ SNew(STextBlock) .Font(FCoreStyle::Get().GetFontStyle(TEXT("SmallText"))) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) .Text(MakeAttributeLambda([] {return FApp::GetTimecodeFrameRate().ToPrettyText();})) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SButton) .ContentPadding(0.0) .ButtonStyle(&FAppStyle::Get().GetWidgetStyle<FToolBarStyle>("SlimToolbar").ButtonStyle) .OnClicked(this, &SLiveLinkTimecode::OnClickOpenSettings) .ToolTipText(LOCTEXT("TimeAndSyncToolTip", "Open Time and Sync settings")) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(StyleSet->GetBrush("LiveLinkHub.EllipsisIcon")) ] ] ]
```

<a id="sym-77632"></a>

## SLiveLinkTimecode::Construct::__anon80188b460102

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Widgets/SLiveLinkTimecode.cpp, строка 121 · function

```
SLiveLinkTimecode::Construct::__anon80188b460102
```

Лямбда AST · строки 121–123

```
120 Захват лямбды — []
122 Возвращает FApp::GetTimecode()
```

<a id="sym-77633"></a>

## SLiveLinkTimecode::Construct::__anon80188b460202

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Widgets/SLiveLinkTimecode.cpp, строка 134 · function

```
SLiveLinkTimecode::Construct::__anon80188b460202
```

Лямбда AST · строки 134–134

```
134 Захват лямбды — []
134 Возвращает FApp::GetTimecodeFrameRate().ToPrettyText()
```

<a id="sym-77634"></a>

## SLiveLinkTimecode::OnClickOpenSettings

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Widgets/SLiveLinkTimecode.cpp, строка 154 · function

```
FReply SLiveLinkTimecode::OnClickOpenSettings() const
```

AST · строки 154–161

```
156 Если (ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings"))
158   Вызывает SettingsModule->ShowViewer("Project", "Application", "Timing & Sync")
160 Возвращает FReply::Handled()
```

<a id="sym-77635"></a>

## SLiveLinkTimecode::SLATE_BEGIN_ARGS

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Widgets/SLiveLinkTimecode.h, строка 16 · function

```
SLiveLinkTimecode::SLATE_BEGIN_ARGS(SLiveLinkTimecode)
```

AST · строки 16–16

```
16 Пустое тело функции.
```

<a id="sym-77636"></a>

## SLiveLinkTimecode::SLATE_END_ARGS

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Widgets/SLiveLinkTimecode.h, строка 18 · prototype

```
SLiveLinkTimecode::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

Комментарий исходника

```
The tab's content
```

<a id="sym-77637"></a>

## SLiveLinkTimecode::GetIconColor

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Widgets/SLiveLinkTimecode.h, строка 27 · prototype

```
FSlateColor SLiveLinkTimecode::GetIconColor() const
```

[Разбор связанной реализации](symbols-0078.md#sym-77628)

Комментарий исходника

```
Returns the color of the icon depending on whether timecode and genlock is set up correctly.
```

<a id="sym-77638"></a>

## SLiveLinkTimecode::GetStatusColor

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Widgets/SLiveLinkTimecode.h, строка 30 · prototype

```
FSlateColor SLiveLinkTimecode::GetStatusColor() const
```

[Разбор связанной реализации](symbols-0078.md#sym-77629)

Комментарий исходника

```
Indicate the status of the time code send status
```

<a id="sym-77639"></a>

## SLiveLinkTimecode::GetTimecodeTooltip

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Widgets/SLiveLinkTimecode.h, строка 33 · prototype

```
FText SLiveLinkTimecode::GetTimecodeTooltip() const
```

[Разбор связанной реализации](symbols-0078.md#sym-77630)

Комментарий исходника

```
Gets the tooltip text for the time code widget
```

<a id="sym-77640"></a>

## SLiveLinkTimecode::OnClickOpenSettings

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Widgets/SLiveLinkTimecode.h, строка 36 · prototype

```
FReply SLiveLinkTimecode::OnClickOpenSettings() const
```

[Разбор связанной реализации](symbols-0078.md#sym-77634)

Комментарий исходника

```
Open project settings to the Time & Sync section.
```

<a id="sym-77641"></a>

## FLiveLinkHubWindowController::FLiveLinkHubWindowController

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Window/LiveLinkHubWindowController.cpp, строка 26 · function

```
FLiveLinkHubWindowController::FLiveLinkHubWindowController()
```

AST · строки 26–44

```
28 Вызывает IModularFeatures::Get().RegisterModularFeature(IEditorMainFrameProvider::GetModularFeatureName(), this)
30 Объявляет — const FName LayoutName = TEXT("LiveLinkHub_v1.2");
31 Записывает в DefaultLayout значение FTabManager::NewLayout(LayoutName) ->AddArea ( // Toolkits window FTabManager::NewPrimaryArea() ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(1.0f) ->AddTab(LiveLinkHubTabId, ETabState::ClosedTab) ->AddTab("StandaloneToolkit", ETabState::ClosedTab) // This tab is placed here in case the user opens an asset editor (ie. Media Profile) ) )
```

<a id="sym-77642"></a>

## FLiveLinkHubWindowController::~FLiveLinkHubWindowController

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Window/LiveLinkHubWindowController.cpp, строка 46 · function

```
FLiveLinkHubWindowController::~FLiveLinkHubWindowController()
```

AST · строки 46–54

```
48 Если (RootWindow)
50   Вызывает RootWindow->SetOnWindowClosed(nullptr)
53 Вызывает IModularFeatures::Get().UnregisterModularFeature(IEditorMainFrameProvider::GetModularFeatureName(), this)
```

<a id="sym-77643"></a>

## FLiveLinkHubWindowController::CreateMainFrameContentWidget

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Window/LiveLinkHubWindowController.cpp, строка 56 · function

```
TSharedRef<SWidget> FLiveLinkHubWindowController::CreateMainFrameContentWidget() const
```

AST · строки 56–60

```
59 Возвращает SNullWidget::NullWidget
```

<a id="sym-77644"></a>

## FLiveLinkHubWindowController::GetDesiredWindowConfiguration

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Window/LiveLinkHubWindowController.cpp, строка 62 · function

```
FMainFrameWindowOverrides FLiveLinkHubWindowController::GetDesiredWindowConfiguration() const
```

AST · строки 62–70

```
64 Объявляет — FMainFrameWindowOverrides Overrides;
65 Записывает в Overrides.WindowSize значение FVector2D(1200.0f, 800.0f)
66 Записывает в Overrides.WindowTitle значение LOCTEXT("WindowTitle", "Live Link Hub")
67 Записывает в Overrides.bEmbedTitleAreaContent значение true
68 Записывает в Overrides.bInitiallyMaximized значение false
69 Возвращает Overrides
```

<a id="sym-77645"></a>

## FLiveLinkHubWindowController::RestoreLayout

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Window/LiveLinkHubWindowController.cpp, строка 72 · function

```
void FLiveLinkHubWindowController::RestoreLayout(TSharedPtr<FAssetEditorToolkit> AssetEditorToolkit)
```

AST · строки 72–116

```
74 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FLiveLinkHubWindowController::RestoreLayout)
76 Вызывает FModuleManager::Get().LoadModuleChecked<IMainFrameModule>("MainFrame").CreateDefaultMainFrame(false, false)
78 Записывает в RootWindow значение FGlobalTabmanager::Get()->GetRootWindow()
79 Вызывает RootWindow->SetRequestDestroyWindowOverride(FRequestDestroyWindowOverride::CreateRaw(this, &FLiveLinkHubWindowController::CloseRootWindowOverride))
80 Вызывает RootWindow->SetOnWindowClosed(FOnWindowClosed::CreateRaw(this, &FLiveLinkHubWindowController::OnWindowClosed))
82 Объявляет — constexpr bool bEmbedTitleAreaContent = true;
83 Объявляет — const TSharedPtr<SWidget> Content = FGlobalTabmanager::Get()->RestoreFrom(DefaultLayout.ToSharedRef(), RootWindow, bEmbedTitleAreaContent, EOutputCanBeNullptr::Never);
84 Вызывает RootWindow->SetContent(Content.ToSharedRef())
87 Объявляет — UObject* DummyObject = GetMutableDefault<UObject>();
88 Вызывает AssetEditorToolkit->InitAssetEditor(EToolkitMode::Standalone, nullptr, LiveLinkHubTabId, DefaultLayout.ToSharedRef(), /*bCreateDefaultStandaloneMenu*/true, /*bCreateDefaultToolbar*/true, DummyObject, /*bInIsToolbarFocusable*/true, true, {})
90 Объявляет — TSharedRef<SWidget> ProviderNameWidget = SNew(SBox) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(FText::FromString(FLiveLinkHub::Get()->GetLiveLinkProvider()->GetProviderName())) ];
98 Объявляет — TSharedRef<SWidget> RightMenuWidget = SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ ProviderNameWidget ] + SHorizontalBox::Slot() .AutoWidth() .Padding(4.0f) [ SNew(SLiveLinkHubMemoryStats) ];
112 Вызывает FGlobalTabmanager::Get()->SetMainTab(LiveLinkHubTabId)
113 Объявляет — TSharedPtr<SDockTab> MainTab = FGlobalTabmanager::Get()->FindExistingLiveTab(LiveLinkHubTabId);
114 Вызывает MainTab->SetTitleBarRightContent(RightMenuWidget)
115 Вызывает MainTab->SetTabIcon(FSlateIcon("LiveLinkStyle", "LiveLinkHub.Icon.Small").GetIcon())
```

<a id="sym-77646"></a>

## FLiveLinkHubWindowController::CloseRootWindowOverride

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Window/LiveLinkHubWindowController.cpp, строка 118 · function

```
void FLiveLinkHubWindowController::CloseRootWindowOverride(const TSharedRef<SWindow> & Window)
```

AST · строки 118–138

```
120 Если (GetDefault<ULiveLinkHubSettings>()->bConfirmClose)
122   Объявляет — const EAppReturnType::Type Response = FMessageDialog::Open( EAppMsgCategory::Info, EAppMsgType::YesNo, LOCTEXT("ConfirmClose", "Are you sure you want to close Live Link Hub?"), LOCTEXT("ConfirmCloseTitle", "Close Live Link Hub") );
129   Объявляет — bool bOkToExit = (Response == EAppReturnType::Yes);
130   Если (!bOkToExit)
132     Завершает вызов без значения
136 Вызывает RootWindow->SetRequestDestroyWindowOverride(FRequestDestroyWindowOverride())
137 Вызывает RootWindow->RequestDestroyWindow()
```

<a id="sym-77647"></a>

## FLiveLinkHubWindowController::OnWindowClosed

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Window/LiveLinkHubWindowController.cpp, строка 140 · function

```
void FLiveLinkHubWindowController::OnWindowClosed(const TSharedRef<SWindow> & Window)
```

AST · строки 140–151

```
142 Если (TSharedPtr<FLiveLinkHub> LiveLinkHub = FLiveLinkHub::Get())
144   Вызывает FGlobalTabmanager::Get()->SaveAllVisualState()
145   Вызывает LiveLinkHub->CloseWindow(EAssetEditorCloseReason::CloseAllAssetEditors)
148 Вызывает RootWindow.Reset()
150 Вызывает RequestEngineExit(TEXT("FLiveLinkHubWindowController::OnWindowClosed"))
```

<a id="sym-77648"></a>

## FLiveLinkHubWindowController::FLiveLinkHubWindowController

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Window/LiveLinkHubWindowController.h, строка 16 · prototype

```
FLiveLinkHubWindowController::FLiveLinkHubWindowController()
```

[Разбор связанной реализации](symbols-0078.md#sym-77641)

<a id="sym-77649"></a>

## FLiveLinkHubWindowController::~FLiveLinkHubWindowController

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Window/LiveLinkHubWindowController.h, строка 17 · prototype

```
FLiveLinkHubWindowController::~FLiveLinkHubWindowController()
```

[Разбор связанной реализации](symbols-0078.md#sym-77642)

<a id="sym-77650"></a>

## FLiveLinkHubWindowController::GetRootWindow

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Window/LiveLinkHubWindowController.h, строка 20 · function

```
TSharedPtr<SWindow> FLiveLinkHubWindowController::GetRootWindow() const
```

AST · строки 20–20

```
20 Возвращает RootWindow
```

<a id="sym-77651"></a>

## FLiveLinkHubWindowController::RestoreLayout

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Window/LiveLinkHubWindowController.h, строка 22 · prototype

```
void FLiveLinkHubWindowController::RestoreLayout(TSharedPtr<FAssetEditorToolkit> AssetEditorToolkit)
```

[Разбор связанной реализации](symbols-0078.md#sym-77645)

Комментарий исходника

```
Restore the window's layout from a config.
```

<a id="sym-77652"></a>

## FLiveLinkHubWindowController::IsRequestingMainFrameControl

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Window/LiveLinkHubWindowController.h, строка 25 · function

```
bool FLiveLinkHubWindowController::IsRequestingMainFrameControl() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 25–25

```
25 Возвращает true
```

<a id="sym-77653"></a>

## FLiveLinkHubWindowController::GetDesiredWindowConfiguration

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Window/LiveLinkHubWindowController.h, строка 26 · prototype

```
FMainFrameWindowOverrides FLiveLinkHubWindowController::GetDesiredWindowConfiguration() const
```

[Разбор связанной реализации](symbols-0078.md#sym-77644)

<a id="sym-77654"></a>

## FLiveLinkHubWindowController::CreateMainFrameContentWidget

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Window/LiveLinkHubWindowController.h, строка 27 · prototype

```
TSharedRef<SWidget> FLiveLinkHubWindowController::CreateMainFrameContentWidget() const
```

[Разбор связанной реализации](symbols-0078.md#sym-77643)

<a id="sym-77655"></a>

## FLiveLinkHubWindowController::CreateWindow

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Window/LiveLinkHubWindowController.h, строка 32 · prototype

```
TSharedRef<SWindow> FLiveLinkHubWindowController::CreateWindow()
```

Комментарий исходника

```
Create the main window.
```

<a id="sym-77656"></a>

## FLiveLinkHubWindowController::CloseRootWindowOverride

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Window/LiveLinkHubWindowController.h, строка 34 · prototype

```
void FLiveLinkHubWindowController::CloseRootWindowOverride(const TSharedRef<SWindow> & Window)
```

[Разбор связанной реализации](symbols-0078.md#sym-77646)

Комментарий исходника

```
Override to handle confirming if the user wants to quit.
```

<a id="sym-77657"></a>

## FLiveLinkHubWindowController::OnWindowClosed

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Window/LiveLinkHubWindowController.h, строка 36 · prototype

```
void FLiveLinkHubWindowController::OnWindowClosed(const TSharedRef<SWindow> & Window)
```

[Разбор связанной реализации](symbols-0078.md#sym-77647)

Комментарий исходника

```
Window closed handler.
```

<a id="sym-77658"></a>

## FModalWindowManager::FModalWindowManager

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Window/ModalWindowManager.cpp, строка 7 · function

```
FModalWindowManager::FModalWindowManager(const TSharedRef<SWindow> & InMainWindow)
```

AST · строки 7–14

```
9 Записывает в MainWindow значение InMainWindow
10 Вызывает InMainWindow->GetOnWindowActivatedEvent().AddRaw(this, &FModalWindowManager::OnMainWindowActivated)
13 Вызывает InMainWindow->GetOnWindowClosedEvent().AddRaw(this, &FModalWindowManager::OnWindowClosed)
```

<a id="sym-77659"></a>

## FModalWindowManager::~FModalWindowManager

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Window/ModalWindowManager.cpp, строка 16 · function

```
FModalWindowManager::~FModalWindowManager()
```

AST · строки 16–23

```
18 Если (TSharedPtr<SWindow> MainWindowPin = MainWindow.Pin())
20   Вызывает MainWindowPin->GetOnWindowClosedEvent().RemoveAll(this)
21   Вызывает MainWindowPin->GetOnWindowActivatedEvent().RemoveAll(this)
```

<a id="sym-77660"></a>

## FModalWindowManager::ShowFakeModalWindow

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Window/ModalWindowManager.cpp, строка 25 · function

```
void FModalWindowManager::ShowFakeModalWindow(const TSharedRef<SCustomDialog> & Dialog)
```

AST · строки 25–32

```
27 Если (ensureMsgf(bRootWindowIsValid, TEXT("Root window has already been destroyed!")))
29   Вызывает Dialog->Show()
30   Вызывает PushWindow(Dialog)
```

<a id="sym-77661"></a>

## FModalWindowManager::PushWindow

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Window/ModalWindowManager.cpp, строка 34 · function

```
void FModalWindowManager::PushWindow(const TSharedRef<SWindow> & Window)
```

AST · строки 34–50

```
36 Если (ensureMsgf(bRootWindowIsValid, TEXT("Root window has already been destroyed!")))
38   Вызывает check(!WindowStack.Contains(Window))
39   Вызывает WindowStack.Push(Window)
41   Вызывает Window->GetOnWindowClosedEvent().AddLambda([this](const TSharedRef<SWindow>& Window) { // Might request window destruction twice if (WindowStack.Contains(Window)) { PopWindow(); } })
```

<a id="sym-77662"></a>

## FModalWindowManager::PushWindow::__anon87dcb58c0102

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Window/ModalWindowManager.cpp, строка 42 · function

```
FModalWindowManager::PushWindow::__anon87dcb58c0102(const TSharedRef<SWindow>& Window)
```

Лямбда AST · строки 42–48

```
41 Захват лямбды — [this]
44 Если (WindowStack.Contains(Window))
46   Вызывает PopWindow()
```

<a id="sym-77663"></a>

## FModalWindowManager::PopWindow

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Window/ModalWindowManager.cpp, строка 52 · function

```
void FModalWindowManager::PopWindow()
```

Передаёт управление WindowStack.Pop без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 52–55

```
54 Вызывает WindowStack.Pop()
```

<a id="sym-77664"></a>

## FModalWindowManager::OnMainWindowActivated

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Window/ModalWindowManager.cpp, строка 57 · function

```
void FModalWindowManager::OnMainWindowActivated()
```

AST · строки 57–67

```
59 Если (WindowStack.Num() > 0)
61   Если (const TSharedPtr<SWindow> PinnedWindow = WindowStack.Top().Pin())
63     Вызывает PinnedWindow->BringToFront()
64     Вызывает PinnedWindow->FlashWindow()
```

<a id="sym-77665"></a>

## FModalWindowManager::OnWindowClosed

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Window/ModalWindowManager.cpp, строка 69 · function

```
void FModalWindowManager::OnWindowClosed(const TSharedRef<SWindow> & InWindow)
```

AST · строки 69–81

```
71 Записывает в bRootWindowIsValid значение false
73 Перебор — for (TWeakPtr<SWindow> ModalWindow : TArray(WindowStack))
75   Если (TSharedPtr<SWindow> Pin = ModalWindow.Pin())
77     Вызывает Pin->RequestDestroyWindow()
80 Вызывает WindowStack.Empty()
```

<a id="sym-77666"></a>

## FModalWindowManager::FModalWindowManager

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Window/ModalWindowManager.h, строка 19 · prototype

```
FModalWindowManager::FModalWindowManager(const TSharedRef<SWindow> & InMainWindow)
```

[Разбор связанной реализации](symbols-0078.md#sym-77658)

<a id="sym-77667"></a>

## FModalWindowManager::~FModalWindowManager

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Window/ModalWindowManager.h, строка 20 · prototype

```
FModalWindowManager::~FModalWindowManager()
```

[Разбор связанной реализации](symbols-0078.md#sym-77659)

<a id="sym-77668"></a>

## FModalWindowManager::ShowFakeModalWindow

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Window/ModalWindowManager.h, строка 23 · prototype

```
void FModalWindowManager::ShowFakeModalWindow(const TSharedRef<SCustomDialog> & Dialog)
```

[Разбор связанной реализации](symbols-0078.md#sym-77660)

Комментарий исходника

```
Show a modal window and add it to our window stack.
```

<a id="sym-77669"></a>

## FModalWindowManager::PushWindow

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Window/ModalWindowManager.h, строка 25 · prototype

```
void FModalWindowManager::PushWindow(const TSharedRef<SWindow> & Window)
```

[Разбор связанной реализации](symbols-0078.md#sym-77661)

Комментарий исходника

```
Called when a new fake modal window should be tracked on top of all windows.
```

<a id="sym-77670"></a>

## FModalWindowManager::PopWindow

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Window/ModalWindowManager.h, строка 27 · prototype

```
void FModalWindowManager::PopWindow()
```

[Разбор связанной реализации](symbols-0078.md#sym-77663)

Комментарий исходника

```
Called when a fake modal window should no longer be tracked, i.e. when it is closed.
```

<a id="sym-77671"></a>

## FModalWindowManager::OnMainWindowActivated

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Window/ModalWindowManager.h, строка 37 · prototype

```
void FModalWindowManager::OnMainWindowActivated()
```

[Разбор связанной реализации](symbols-0078.md#sym-77664)

Комментарий исходника

```
Handler called when the main window is activated.
```

<a id="sym-77672"></a>

## FModalWindowManager::OnWindowClosed

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Private/UI/Window/ModalWindowManager.h, строка 40 · prototype

```
void FModalWindowManager::OnWindowClosed(const TSharedRef<SWindow> & InWindow)
```

[Разбор связанной реализации](symbols-0078.md#sym-77665)

Комментарий исходника

```
Handler called when the main window is closed, used for destroying all windows in the stack.
```

<a id="sym-77673"></a>

## FLiveLinkHubClientId::FLiveLinkHubClientId

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Public/ILiveLinkHubClientsModel.h, строка 43 · prototype

```
FLiveLinkHubClientId::FLiveLinkHubClientId()
```

Явное объявление · строки 43–43

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-77674"></a>

## FLiveLinkHubClientId::NewId

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Public/ILiveLinkHubClientsModel.h, строка 45 · function

```
FLiveLinkHubClientId FLiveLinkHubClientId::NewId()
```

AST · строки 45–50

```
47 Объявляет — FLiveLinkHubClientId Id{};
48 Записывает в Id.Guid значение FGuid::NewGuid()
49 Возвращает Id
```

<a id="sym-77675"></a>

## FLiveLinkHubClientId::IsValid

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Public/ILiveLinkHubClientsModel.h, строка 52 · function

```
bool FLiveLinkHubClientId::IsValid() const
```

Возвращает результат Guid.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 52–55

```
54 Возвращает Guid.IsValid()
```

<a id="sym-77676"></a>

## GetTypeHash

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Public/ILiveLinkHubClientsModel.h, строка 58 · function

```
uint32 GetTypeHash(FLiveLinkHubClientId Id)
```

Возвращает результат GetTypeHash с аргументами Id.Guid. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–61

```
60 Возвращает GetTypeHash(Id.Guid)
```

<a id="sym-77677"></a>

## FLiveLinkHubClientId::operator ==

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Public/ILiveLinkHubClientsModel.h, строка 63 · function

```
bool FLiveLinkHubClientId::operator ==(const FLiveLinkHubClientId & Other) const
```

Результат определяет оператор == для левого операнда Guid и правого операнда Other.Guid.

AST · строки 63–66

```
65 Возвращает Guid == Other.Guid
```

<a id="sym-77678"></a>

## FLiveLinkHubClientId::ToString

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Public/ILiveLinkHubClientsModel.h, строка 68 · function

```
FString FLiveLinkHubClientId::ToString() const
```

Возвращает результат Guid.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 68–71

```
70 Возвращает Guid.ToString()
```

<a id="sym-77679"></a>

## ILiveLinkHubClientsModel::DECLARE_TS_MULTICAST_DELEGATE_TwoParams

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Public/ILiveLinkHubClientsModel.h, строка 94 · prototype

```
ILiveLinkHubClientsModel::DECLARE_TS_MULTICAST_DELEGATE_TwoParams(FOnClientEvent,FLiveLinkHubClientId,EClientEventType)
```

[Одноимённые определения макроса](macros.md#macro-379)

<a id="sym-77680"></a>

## ILiveLinkHubClientsModel::GetModularFeatureName

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Public/ILiveLinkHubClientsModel.h, строка 97 · function

```
FName ILiveLinkHubClientsModel::GetModularFeatureName()
```

AST · строки 97–101

```
99 Объявляет — static const FName ModularFeatureName("LiveLinkHubClientsModel");
100 Возвращает ModularFeatureName
```

<a id="sym-77681"></a>

## ILiveLinkHubClientsModel::Get

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Public/ILiveLinkHubClientsModel.h, строка 104 · function

```
ILiveLinkHubClientsModel * ILiveLinkHubClientsModel::Get()
```

AST · строки 104–111

```
106 Объявляет — IModularFeatures& ModularFeatures = IModularFeatures::Get();
107 Объявляет — const TArray<ILiveLinkHubClientsModel*> FeatureImplementations = ModularFeatures.GetModularFeatureImplementations<ILiveLinkHubClientsModel>(GetModularFeatureName());
109 Вызывает ensure(FeatureImplementations.Num() <= 1)
110 Возвращает FeatureImplementations.Num() > 0 ? FeatureImplementations[0] : nullptr
```

<a id="sym-77682"></a>

## ILiveLinkHubClientsModel::GetChecked

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Public/ILiveLinkHubClientsModel.h, строка 114 · function

```
ILiveLinkHubClientsModel & ILiveLinkHubClientsModel::GetChecked()
```

Границы Ctags · строки 114–119

```
116 Объявляет — ILiveLinkHubClientsModel* MaybeFeature = Get();
117 Вызывает check(MaybeFeature)
118 Возвращает *MaybeFeature
```

<a id="sym-77683"></a>

## ILiveLinkHubClientsModel::~ILiveLinkHubClientsModel

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Public/ILiveLinkHubClientsModel.h, строка 122 · prototype

```
ILiveLinkHubClientsModel::~ILiveLinkHubClientsModel()
```

Явное объявление · строки 122–122

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-77684"></a>

## ILiveLinkHubClientsModel::OnClientEvent

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Public/ILiveLinkHubClientsModel.h, строка 125 · prototype

```
FOnClientEvent & ILiveLinkHubClientsModel::OnClientEvent()
```

Явное объявление · строки 125–125

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-77685"></a>

## ILiveLinkHubClientsModel::GetClientStatus

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Public/ILiveLinkHubClientsModel.h, строка 128 · prototype

```
FText ILiveLinkHubClientsModel::GetClientStatus(FLiveLinkHubClientId Client) const
```

Явное объявление · строки 128–128

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-77686"></a>

## ILiveLinkHubClientsModel::GetSessionClients

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Public/ILiveLinkHubClientsModel.h, строка 131 · prototype

```
TArray<FLiveLinkHubClientId> ILiveLinkHubClientsModel::GetSessionClients() const
```

Явное объявление · строки 131–131

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-77687"></a>

## ILiveLinkHubClientsModel::GetDiscoveredClients

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Public/ILiveLinkHubClientsModel.h, строка 134 · prototype

```
TArray<FLiveLinkHubClientId> ILiveLinkHubClientsModel::GetDiscoveredClients() const
```

Явное объявление · строки 134–134

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-77688"></a>

## ILiveLinkHubClientsModel::GetDiscoveredClientInfo

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Public/ILiveLinkHubClientsModel.h, строка 137 · prototype

```
TOptional<FLiveLinkHubDiscoveredClientInfo> ILiveLinkHubClientsModel::GetDiscoveredClientInfo(FLiveLinkHubClientId InClient) const
```

Явное объявление · строки 137–137

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-77689"></a>

## ILiveLinkHubClientsModel::GetClientInfo

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Public/ILiveLinkHubClientsModel.h, строка 140 · prototype

```
TOptional<FLiveLinkHubUEClientInfo> ILiveLinkHubClientsModel::GetClientInfo(FLiveLinkHubClientId InClient) const
```

Явное объявление · строки 140–140

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-77690"></a>

## ILiveLinkHubClientsModel::GetClientDisplayName

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Public/ILiveLinkHubClientsModel.h, строка 143 · prototype

```
FText ILiveLinkHubClientsModel::GetClientDisplayName(FLiveLinkHubClientId InClient) const
```

Явное объявление · строки 143–143

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-77691"></a>

## ILiveLinkHubClientsModel::ConnectTo

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Public/ILiveLinkHubClientsModel.h, строка 146 · prototype

```
void ILiveLinkHubClientsModel::ConnectTo(FLiveLinkHubClientId InClient)
```

Явное объявление · строки 146–146

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-77692"></a>

## ILiveLinkHubClientsModel::IsClientEnabled

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Public/ILiveLinkHubClientsModel.h, строка 149 · prototype

```
bool ILiveLinkHubClientsModel::IsClientEnabled(FLiveLinkHubClientId InClient) const
```

Явное объявление · строки 149–149

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-77693"></a>

## ILiveLinkHubClientsModel::IsClientConnected

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Public/ILiveLinkHubClientsModel.h, строка 152 · prototype

```
bool ILiveLinkHubClientsModel::IsClientConnected(FLiveLinkHubClientId InClient) const
```

Явное объявление · строки 152–152

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-77694"></a>

## ILiveLinkHubClientsModel::SetClientEnabled

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Public/ILiveLinkHubClientsModel.h, строка 155 · prototype

```
void ILiveLinkHubClientsModel::SetClientEnabled(FLiveLinkHubClientId InClient,bool bInEnable)
```

Явное объявление · строки 155–155

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-77695"></a>

## ILiveLinkHubClientsModel::IsSubjectEnabled

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Public/ILiveLinkHubClientsModel.h, строка 158 · prototype

```
bool ILiveLinkHubClientsModel::IsSubjectEnabled(FLiveLinkHubClientId InClient,FName SubjectName) const
```

Явное объявление · строки 158–158

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-77696"></a>

## ILiveLinkHubClientsModel::SetSubjectEnabled

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Public/ILiveLinkHubClientsModel.h, строка 161 · prototype

```
void ILiveLinkHubClientsModel::SetSubjectEnabled(FLiveLinkHubClientId InClient,FName SubjectName,bool bInEnable)
```

Явное объявление · строки 161–161

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-77697"></a>

## ILiveLinkHubClientsModel::RequestAuxiliaryChannel

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Public/ILiveLinkHubClientsModel.h, строка 164 · prototype

```
void ILiveLinkHubClientsModel::RequestAuxiliaryChannel(FLiveLinkHubClientId InClientId,FMessageEndpoint & InAuxEndpoint,UScriptStruct * InRequestTypeInfo,FLiveLinkHubAuxChannelRequestMessage & InRequest)
```

Явное объявление · строки 164–164

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-77698"></a>

## ILiveLinkHubClientsModel::RequestAuxiliaryChannel

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Public/ILiveLinkHubClientsModel.h, строка 173 · function

```
void ILiveLinkHubClientsModel::RequestAuxiliaryChannel(FLiveLinkHubClientId InClientId,FMessageEndpoint & InAuxEndpoint,RequestType & InRequest)
```

AST · строки 173–176

```
175 Вызывает RequestAuxiliaryChannel(InClientId, InAuxEndpoint, RequestType::StaticStruct(), InRequest)
```

<a id="sym-77699"></a>

## FLiveLinkHubComponentInitParams::FLiveLinkHubComponentInitParams

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Public/ILiveLinkHubComponent.h, строка 19 · function

```
FLiveLinkHubComponentInitParams::FLiveLinkHubComponentInitParams(TSharedRef<SWindow> InWindow,TSharedRef<FTabManager::FStack> InMainStack)
```

AST · строки 19–22

```
20 Инициализирует — : Window(MoveTemp(InWindow)) , MainStack(MoveTemp(InMainStack))
22 Пустое тело функции.
```

<a id="sym-77700"></a>

## ILiveLinkHubComponent::~ILiveLinkHubComponent

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Public/ILiveLinkHubComponent.h, строка 33 · prototype

```
ILiveLinkHubComponent::~ILiveLinkHubComponent()
```

Явное объявление · строки 33–33

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-77701"></a>

## ILiveLinkHubComponent::Init

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Public/ILiveLinkHubComponent.h, строка 37 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void ILiveLinkHubComponent::Init(const FLiveLinkHubComponentInitParams & Params)
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-77702"></a>

## ILiveLinkHubModule::GetLiveLinkHubNamingTokensNamespace

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Public/ILiveLinkHubModule.h, строка 12 · function

```
FString ILiveLinkHubModule::GetLiveLinkHubNamingTokensNamespace()
```

Возвращает результат TEXT с аргументами "llh". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 12–15

```
14 Возвращает TEXT("llh")
```

<a id="sym-77703"></a>

## FLiveLinkHubApplicationBase::~FLiveLinkHubApplicationBase

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Public/LiveLinkHubApplicationBase.h, строка 29 · prototype

```
FLiveLinkHubApplicationBase::~FLiveLinkHubApplicationBase()
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-77704"></a>

## FLiveLinkHubApplicationBase::AddLiveLinkHubApplicationMode

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Public/LiveLinkHubApplicationBase.h, строка 32 · prototype

```
void FLiveLinkHubApplicationBase::AddLiveLinkHubApplicationMode(FName ModeName,TSharedRef<FLiveLinkHubApplicationMode> Mode)
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-77705"></a>

## FLiveLinkHubApplicationBase::PushTabFactories

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Public/LiveLinkHubApplicationBase.h, строка 35 · prototype

```
void FLiveLinkHubApplicationBase::PushTabFactories(const class FWorkflowAllowedTabSet & FactorySetToPush,TSharedPtr<FLiveLinkHubApplicationMode> ApplicationMode)
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-77706"></a>

## ILiveLinkHubApplicationModeFactory::CreateLiveLinkHubAppMode

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Public/LiveLinkHubApplicationMode.h, строка 27 · prototype

```
TSharedRef<class FLiveLinkHubApplicationMode> ILiveLinkHubApplicationModeFactory::CreateLiveLinkHubAppMode(TSharedPtr<FLiveLinkHubApplicationBase> InApp)
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-77707"></a>

## FLiveLinkHubApplicationMode::GetModeIcon

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Public/LiveLinkHubApplicationMode.h, строка 37 · function

```
FSlateIcon FLiveLinkHubApplicationMode::GetModeIcon() const
```

Возвращает результат FSlateIcon без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–37

```
37 Возвращает FSlateIcon()
```

<a id="sym-77708"></a>

## FLiveLinkHubApplicationMode::GetDisplayName

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Public/LiveLinkHubApplicationMode.h, строка 40 · function

```
const FText & FLiveLinkHubApplicationMode::GetDisplayName() const
```

Границы Ctags · строки 40–40

```
40 Возвращает DisplayName
```

<a id="sym-77709"></a>

## FLiveLinkHubApplicationMode::GetToolbarWidgets

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Public/LiveLinkHubApplicationMode.h, строка 43 · prototype

```
UE_API TArray<TSharedRef<SWidget>> FLiveLinkHubApplicationMode::GetToolbarWidgets()
```

[Разбор связанной реализации](symbols-0077.md#sym-76656)

Комментарий исходника

```
Method used to gather the toolbar widgets that should be visible when this mode is active.
```

<a id="sym-77710"></a>

## FLiveLinkHubApplicationMode::GetLayoutName

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Public/LiveLinkHubApplicationMode.h, строка 46 · function

```
FName FLiveLinkHubApplicationMode::GetLayoutName()
```

Возвращает результат TabLayout->GetLayoutName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 46–49

```
48 Возвращает TabLayout->GetLayoutName()
```

<a id="sym-77711"></a>

## FLiveLinkHubApplicationMode::GetLayoutIni

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Public/LiveLinkHubApplicationMode.h, строка 52 · function

```
FString FLiveLinkHubApplicationMode::GetLayoutIni() const
```

AST · строки 52–55

```
54 Возвращает LayoutIni
```

<a id="sym-77712"></a>

## FLiveLinkHubApplicationMode::GetTabLayout

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Public/LiveLinkHubApplicationMode.h, строка 58 · function

```
TSharedPtr<FTabManager::FLayout> FLiveLinkHubApplicationMode::GetTabLayout() const
```

AST · строки 58–61

```
60 Возвращает TabLayout
```

<a id="sym-77713"></a>

## FLiveLinkHubApplicationMode::IsUserLayout

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Public/LiveLinkHubApplicationMode.h, строка 64 · function

```
bool FLiveLinkHubApplicationMode::IsUserLayout() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 64–67

```
66 Возвращает false
```

<a id="sym-77714"></a>

## FLiveLinkHubApplicationMode::GetCustomWindowMenuCategory

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Public/LiveLinkHubApplicationMode.h, строка 71 · function

```
TSharedPtr<FWorkspaceItem> FLiveLinkHubApplicationMode::GetCustomWindowMenuCategory() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 71–71

```
71 Возвращает nullptr
```

<a id="sym-77715"></a>

## FLiveLinkHubApplicationMode::GetToolbarWidgets_Impl

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Public/LiveLinkHubApplicationMode.h, строка 74 · function

```
TArray<TSharedRef<SWidget>> FLiveLinkHubApplicationMode::GetToolbarWidgets_Impl()
```

AST · строки 74–74

```
74 Возвращает {}
```

<a id="sym-77716"></a>

## FLiveLinkHubApplicationMode::GetStatusBarWidgets_Impl

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Public/LiveLinkHubApplicationMode.h, строка 78 · function

```
TArray<TSharedRef<SWidget>> FLiveLinkHubApplicationMode::GetStatusBarWidgets_Impl()
```

AST · строки 78–78

```
78 Возвращает {}
```

<a id="sym-77717"></a>

## FLiveLinkHubApplicationMode::FLiveLinkHubApplicationMode

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Public/LiveLinkHubApplicationMode.h, строка 81 · prototype

```
UE_API FLiveLinkHubApplicationMode::FLiveLinkHubApplicationMode(FName InApplicationMode,FText InDisplayName,TSharedPtr<FLiveLinkHubApplicationBase> InApp)
```

[Разбор связанной реализации](symbols-0077.md#sym-76655)

<a id="sym-77718"></a>

## FLiveLinkHubApplicationMode::PostActivateMode

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Public/LiveLinkHubApplicationMode.h, строка 84 · prototype

```
UE_API void FLiveLinkHubApplicationMode::PostActivateMode()
```

[Разбор связанной реализации](symbols-0077.md#sym-76657)

Комментарий исходника

```
~ Begin FApplicationMode interface
```

<a id="sym-77719"></a>

## FLiveLinkHubApplicationMode::PreDeactivateMode

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Public/LiveLinkHubApplicationMode.h, строка 85 · prototype

```
UE_API void FLiveLinkHubApplicationMode::PreDeactivateMode()
```

[Разбор связанной реализации](symbols-0077.md#sym-76658)

<a id="sym-77720"></a>

## FLiveLinkHubApplicationMode::RegisterTabFactories

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/Public/LiveLinkHubApplicationMode.h, строка 86 · function

```
void FLiveLinkHubApplicationMode::RegisterTabFactories(TSharedPtr<FTabManager> InTabManager)
```

AST · строки 86–98

```
88 Если (!bRegisteredTabFactories)
90   Если (TSharedPtr<FLiveLinkHubApplicationBase> App = WeakApp.Pin())
93     Вызывает App->PushTabFactories(TabFactories, StaticCastSharedRef<FLiveLinkHubApplicationMode>(AsShared()))
96   Записывает в bRegisteredTabFactories значение true
```

<a id="sym-77721"></a>

## SLiveLinkHubClientIdDropdown::DECLARE_DELEGATE_OneParam

Plugins/Animation/LiveLinkHub/Source/LiveLinkHubEditor/Private/LiveLinkHubClientIdCustomization.cpp, строка 31 · prototype

```
SLiveLinkHubClientIdDropdown::DECLARE_DELEGATE_OneParam(FOnValueChanged,FLiveLinkHubClientId)
```

Явное объявление · строки 31–31

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnValueChanged,FLiveLinkHubClientId). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-77722"></a>

## SLiveLinkHubClientIdDropdown::SLATE_BEGIN_ARGS

Plugins/Animation/LiveLinkHub/Source/LiveLinkHubEditor/Private/LiveLinkHubClientIdCustomization.cpp, строка 34 · function

```
SLiveLinkHubClientIdDropdown::SLATE_BEGIN_ARGS(SLiveLinkHubClientIdDropdown)
```

AST · строки 34–37

```
35 Инициализирует — : _MinDesiredValueWidth( 40 )
36 Пустое тело функции.
```

<a id="sym-77723"></a>

## SLiveLinkHubClientIdDropdown::SLATE_ARGUMENT

Plugins/Animation/LiveLinkHub/Source/LiveLinkHubEditor/Private/LiveLinkHubClientIdCustomization.cpp, строка 39 · function

```
SLiveLinkHubClientIdDropdown::SLATE_ARGUMENT(TSharedPtr<IPropertyHandle>,PropertyHandle)
```

Границы Ctags · строки 39–76

```
51 Записывает в PropertyHandle значение InArgs._PropertyHandle
52 Записывает в OnValueChanged значение InArgs._OnValueChanged
54 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() [ SNew(SComboButton) .ContentPadding(1) .OnGetMenuContent(this, &SLiveLinkHubClientIdDropdown::BuildMenu) .ButtonContent() [ SNew(STextBlock) .MinDesiredWidth(InArgs._MinDesiredValueWidth) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(this, &SLiveLinkHubClientIdDropdown::GetValueText) ] ] ] ]
```

<a id="sym-77724"></a>

## SLiveLinkHubClientIdDropdown::BuildMenu

Plugins/Animation/LiveLinkHub/Source/LiveLinkHubEditor/Private/LiveLinkHubClientIdCustomization.cpp, строка 79 · function

```
TSharedRef<SWidget> SLiveLinkHubClientIdDropdown::BuildMenu()
```

AST · строки 79–94

```
81 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
83 Если (ILiveLinkHubClientsModel* ClientsModel = ILiveLinkHubClientsModel::Get())
85   Объявляет — TArray<FLiveLinkHubClientId> SessionClients = ClientsModel->GetSessionClients();
86   Перебор — for (FLiveLinkHubClientId ClientId : SessionClients)
88     Объявляет — FUIAction MenuAction(FExecuteAction::CreateSP(this, &SLiveLinkHubClientIdDropdown::SetValue, ClientId));
89     Вызывает MenuBuilder.AddMenuEntry(ClientsModel->GetClientDisplayName(ClientId), FText::GetEmpty(), FSlateIcon(), MenuAction)
93 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-77725"></a>

## SLiveLinkHubClientIdDropdown::SetValue

Plugins/Animation/LiveLinkHub/Source/LiveLinkHubEditor/Private/LiveLinkHubClientIdCustomization.cpp, строка 96 · function

```
void SLiveLinkHubClientIdDropdown::SetValue(FLiveLinkHubClientId InNewClientId)
```

AST · строки 96–113

```
98 Если (PropertyHandle && PropertyHandle->IsValidHandle())
100   Объявляет — FStructProperty* StructProperty = CastFieldChecked<FStructProperty>(PropertyHandle->GetProperty());
102   Объявляет — TArray<void*> RawData;
103   Вызывает PropertyHandle->AccessRawData(RawData)
104   Если (RawData.Num() > 0 && RawData[0])
106     Объявляет — FLiveLinkHubClientId* PreviousValue = reinterpret_cast<FLiveLinkHubClientId*>(RawData[0]);
108     Объявляет — FString TextValue;
109     Вызывает StructProperty->Struct->ExportText(TextValue, &InNewClientId, PreviousValue, nullptr, EPropertyPortFlags::PPF_None, nullptr)
110     Вызывает ensure(PropertyHandle->SetValueFromFormattedString(TextValue, EPropertyValueSetFlags::DefaultFlags) == FPropertyAccess::Result::Success)
```

<a id="sym-77726"></a>

## SLiveLinkHubClientIdDropdown::GetValueText

Plugins/Animation/LiveLinkHub/Source/LiveLinkHubEditor/Private/LiveLinkHubClientIdCustomization.cpp, строка 115 · function

```
FText SLiveLinkHubClientIdDropdown::GetValueText() const
```

AST · строки 115–132

```
117 Если (PropertyHandle && PropertyHandle->IsValidHandle())
119   Объявляет — TArray<const void*> RawData;
120   Вызывает PropertyHandle->AccessRawData(RawData)
121   Если (RawData.Num() == 1 && RawData[0])
123     Возвращает GetClientText(*(const FLiveLinkHubClientId*)RawData[0])
125   Иначе
127     Возвращает LOCTEXT("ValueText_MultipleValues", "Multiple Values")
131 Возвращает LOCTEXT("ValueText_HandleInvalid", "(Error: Invalid property handle)")
```

<a id="sym-77727"></a>

## SLiveLinkHubClientIdDropdown::GetClientText

Plugins/Animation/LiveLinkHub/Source/LiveLinkHubEditor/Private/LiveLinkHubClientIdCustomization.cpp, строка 134 · function

```
FText SLiveLinkHubClientIdDropdown::GetClientText(FLiveLinkHubClientId InClientId)
```

AST · строки 134–151

```
136 Если (InClientId.IsValid())
138   Если (ILiveLinkHubClientsModel* ClientsModel = ILiveLinkHubClientsModel::Get())
140     Возвращает ClientsModel->GetClientDisplayName(InClientId)
142   Иначе
144     Возвращает LOCTEXT("ClientText_ClientsModelInvalid", "(Error: No clients model)")
147 Иначе
149   Возвращает LOCTEXT("ClientText_IdInvalid", "(None)")
```

<a id="sym-77728"></a>

## FLiveLinkHubClientIdCustomization::MakeInstance

Plugins/Animation/LiveLinkHub/Source/LiveLinkHubEditor/Private/LiveLinkHubClientIdCustomization.cpp, строка 162 · function

```
TSharedRef<IPropertyTypeCustomization> FLiveLinkHubClientIdCustomization::MakeInstance()
```

AST · строки 162–165

```
164 Возвращает MakeShared<FLiveLinkHubClientIdCustomization>()
```

<a id="sym-77729"></a>

## FLiveLinkHubClientIdCustomization::CustomizeHeader

Plugins/Animation/LiveLinkHub/Source/LiveLinkHubEditor/Private/LiveLinkHubClientIdCustomization.cpp, строка 168 · function

```
void FLiveLinkHubClientIdCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InStructPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 168–192

```
174 Записывает в StructPropertyHandle значение InStructPropertyHandle
175 Объявляет — FString CurrentValue;
176 Вызывает StructPropertyHandle->GetValueAsFormattedString(CurrentValue)
178 Операция — HeaderRow .NameContent() [ StructPropertyHandle->CreatePropertyNameWidget() ] .ValueContent() [ SNew(SBox) .Padding(FMargin(0,2,0,1)) [ SNew(SLiveLinkHubClientIdDropdown) .PropertyHandle(StructPropertyHandle) ] ]
```

<a id="sym-77730"></a>

## FLiveLinkHubClientIdCustomization::CustomizeChildren

Plugins/Animation/LiveLinkHub/Source/LiveLinkHubEditor/Private/LiveLinkHubClientIdCustomization.cpp, строка 195 · function

```
void FLiveLinkHubClientIdCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InStructPropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 195–201

```
200 Пустое тело функции.
```

<a id="sym-77731"></a>

## FLiveLinkHubClientIdCustomization::MakeInstance

Plugins/Animation/LiveLinkHub/Source/LiveLinkHubEditor/Private/LiveLinkHubClientIdCustomization.h, строка 16 · prototype

```
TSharedRef<IPropertyTypeCustomization> FLiveLinkHubClientIdCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0078.md#sym-77728)

<a id="sym-77732"></a>

## FLiveLinkHubClientIdCustomization::CustomizeHeader

Plugins/Animation/LiveLinkHub/Source/LiveLinkHubEditor/Private/LiveLinkHubClientIdCustomization.h, строка 18 · prototype

```
void FLiveLinkHubClientIdCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0078.md#sym-77729)

<a id="sym-77733"></a>

## FLiveLinkHubClientIdCustomization::CustomizeChildren

Plugins/Animation/LiveLinkHub/Source/LiveLinkHubEditor/Private/LiveLinkHubClientIdCustomization.h, строка 19 · prototype

```
void FLiveLinkHubClientIdCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InStructPropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0078.md#sym-77730)

<a id="sym-77734"></a>

## FLiveLinkHubClientIdCustomization::ShouldInlineKey

Plugins/Animation/LiveLinkHub/Source/LiveLinkHubEditor/Private/LiveLinkHubClientIdCustomization.h, строка 20 · function

```
bool FLiveLinkHubClientIdCustomization::ShouldInlineKey() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 20–20

```
20 Возвращает true
```

<a id="sym-77735"></a>

## DECLARE_LOG_CATEGORY_CLASS

Plugins/Animation/LiveLinkHub/Source/LiveLinkHubEditor/Private/LiveLinkHubEditorModule.cpp, строка 26 · function

```
DECLARE_LOG_CATEGORY_CLASS(LogLiveLinkHubEditor,Log,Log)
```

Границы Ctags · строки 26–33

```
32 Вызывает FCoreDelegates::GetOnPostEngineInit().AddRaw(this, &FLiveLinkHubEditorModule::OnPostEngineInit)
```

<a id="sym-77736"></a>

## FLiveLinkHubEditorModule::ShutdownModule

Plugins/Animation/LiveLinkHub/Source/LiveLinkHubEditor/Private/LiveLinkHubEditorModule.cpp, строка 35 · function

```
void FLiveLinkHubEditorModule::ShutdownModule()
```

AST · строки 35–49

```
37 Вызывает UToolMenus::UnregisterOwner(this)
39 Вызывает FCoreDelegates::GetOnPostEngineInit().RemoveAll(this)
40 Если (!IsRunningCommandlet() && CVarLiveLinkHubEnableStatusBar.GetValueOnAnyThread())
42   Вызывает UnregisterLiveLinkHubStatusBar()
45 Если (FPropertyEditorModule* PropertyModule = FModuleManager::GetModulePtr<FPropertyEditorModule>("PropertyEditor"))
47   Вызывает PropertyModule->UnregisterCustomPropertyTypeLayout("LiveLinkHubClientId")
```

<a id="sym-77737"></a>

## FLiveLinkHubEditorModule::OnPostEngineInit

Plugins/Animation/LiveLinkHub/Source/LiveLinkHubEditor/Private/LiveLinkHubEditorModule.cpp, строка 51 · function

```
void FLiveLinkHubEditorModule::OnPostEngineInit()
```

AST · строки 51–74

```
53 Если (!IsRunningCommandlet() && CVarLiveLinkHubEnableStatusBar.GetValueOnAnyThread())
55   Если (GEditor && FApp::CanEverRender())
57     Вызывает RegisterLiveLinkHubStatusBar()
59     Объявляет — FToolMenuOwnerScoped OwnerScoped(this);
60     Объявляет — UToolMenu* Menu = UToolMenus::Get()->ExtendMenu("LevelEditor.MainMenu.Tools");
61     Объявляет — FToolMenuSection& Section = Menu->AddSection("VirtualProductionSection", LOCTEXT("VirtualProductionSection", "Virtual Production"));
63     Вызывает Section.AddMenuEntry("LiveLinkHub", LOCTEXT("LiveLinkHubLabel", "Live Link Hub"), LOCTEXT("LiveLinkHubTooltip", "Launch the Live Link Hub app."), FSlateIcon("LiveLinkStyle", "LiveLinkClient.Common.Icon.Small"), FUIAction(FExecuteAction::CreateStatic(&UE::LiveLinkHubLauncherUtils::OpenLiveLinkHub)))
71 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
72 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout("LiveLinkHubClientId", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FLiveLinkHubClientIdCustomization::MakeInstance))
73 Вызывает PropertyModule.NotifyCustomizationModuleChanged()
```

<a id="sym-77738"></a>

## FLiveLinkHubEditorModule::RegisterLiveLinkHubStatusBar

Plugins/Animation/LiveLinkHub/Source/LiveLinkHubEditor/Private/LiveLinkHubEditorModule.cpp, строка 76 · function

```
void FLiveLinkHubEditorModule::RegisterLiveLinkHubStatusBar()
```

AST · строки 76–85

```
78 Объявляет — UToolMenu* Menu = UToolMenus::Get()->ExtendMenu(TEXT("LevelEditor.StatusBar.ToolBar"));
80 Объявляет — FToolMenuSection& LiveLinkHubSection = Menu->AddSection(TEXT("LiveLinkHub"), FText::GetEmpty(), FToolMenuInsert(NAME_None, EToolMenuInsertType::First));
82 Вызывает LiveLinkHubSection.AddEntry( FToolMenuEntry::InitWidget(TEXT("LiveLinkHubStatusBar"), CreateLiveLinkHubWidget(), FText::GetEmpty(), true, false) )
```

<a id="sym-77739"></a>

## FLiveLinkHubEditorModule::UnregisterLiveLinkHubStatusBar

Plugins/Animation/LiveLinkHub/Source/LiveLinkHubEditor/Private/LiveLinkHubEditorModule.cpp, строка 87 · function

```
void FLiveLinkHubEditorModule::UnregisterLiveLinkHubStatusBar()
```

Передаёт управление UToolMenus::UnregisterOwner с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 87–90

```
89 Вызывает UToolMenus::UnregisterOwner(this)
```

<a id="sym-77740"></a>

## FLiveLinkHubEditorModule::CreateLiveLinkHubWidget

Plugins/Animation/LiveLinkHub/Source/LiveLinkHubEditor/Private/LiveLinkHubEditorModule.cpp, строка 92 · function

```
TSharedRef<SWidget> FLiveLinkHubEditorModule::CreateLiveLinkHubWidget()
```

Возвращает результат SNew с аргументами SLiveLinkHubEditorStatusBar. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 92–95

```
94 Возвращает SNew(SLiveLinkHubEditorStatusBar)
```

<a id="sym-77741"></a>

## IMPLEMENT_MODULE

Plugins/Animation/LiveLinkHub/Source/LiveLinkHubEditor/Private/LiveLinkHubEditorModule.cpp, строка 97 · prototype

```
IMPLEMENT_MODULE(FLiveLinkHubEditorModule,LiveLinkHubEditor)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-77742"></a>

## FLiveLinkHubEditorModule::StartupModule

Plugins/Animation/LiveLinkHub/Source/LiveLinkHubEditor/Private/LiveLinkHubEditorModule.h, строка 17 · prototype

```
void FLiveLinkHubEditorModule::StartupModule()
```

Комментарий исходника

```
~ Begin IModuleInterface interface
```

<a id="sym-77743"></a>

## FLiveLinkHubEditorModule::ShutdownModule

Plugins/Animation/LiveLinkHub/Source/LiveLinkHubEditor/Private/LiveLinkHubEditorModule.h, строка 19 · prototype

```
void FLiveLinkHubEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0078.md#sym-77736)

<a id="sym-77744"></a>

## FLiveLinkHubEditorModule::OnPostEngineInit

Plugins/Animation/LiveLinkHub/Source/LiveLinkHubEditor/Private/LiveLinkHubEditorModule.h, строка 24 · prototype

```
void FLiveLinkHubEditorModule::OnPostEngineInit()
```

[Разбор связанной реализации](symbols-0078.md#sym-77737)

Комментарий исходника

```
Callback used to register the livelink hub status bar.
```

<a id="sym-77745"></a>

## FLiveLinkHubEditorModule::RegisterLiveLinkHubStatusBar

Plugins/Animation/LiveLinkHub/Source/LiveLinkHubEditor/Private/LiveLinkHubEditorModule.h, строка 27 · prototype

```
void FLiveLinkHubEditorModule::RegisterLiveLinkHubStatusBar()
```

[Разбор связанной реализации](symbols-0078.md#sym-77738)

Комментарий исходника

```
Extend the editor's bottom status bar to add the livelink hub widget.
```

<a id="sym-77746"></a>

## FLiveLinkHubEditorModule::UnregisterLiveLinkHubStatusBar

Plugins/Animation/LiveLinkHub/Source/LiveLinkHubEditor/Private/LiveLinkHubEditorModule.h, строка 30 · prototype

```
void FLiveLinkHubEditorModule::UnregisterLiveLinkHubStatusBar()
```

[Разбор связанной реализации](symbols-0078.md#sym-77739)

Комментарий исходника

```
Unregister our tool menu customization.
```

<a id="sym-77747"></a>

## FLiveLinkHubEditorModule::CreateLiveLinkHubWidget

Plugins/Animation/LiveLinkHub/Source/LiveLinkHubEditor/Private/LiveLinkHubEditorModule.h, строка 33 · prototype

```
TSharedRef<class SWidget> FLiveLinkHubEditorModule::CreateLiveLinkHubWidget()
```

[Разбор связанной реализации](symbols-0078.md#sym-77740)

Комментарий исходника

```
Instantiate the livelink hub status bar widget.
```

<a id="sym-77748"></a>

## DECLARE_LOG_CATEGORY_CLASS

Plugins/Animation/LiveLinkHub/Source/LiveLinkHubEditor/Private/LiveLinkHubLauncherUtils.cpp, строка 20 · function

```
DECLARE_LOG_CATEGORY_CLASS(LogLiveLinkHubLauncher,Log,Log)
```

Границы Ctags · строки 20–79

```
27 Объявляет — FString InstalledListFile = FString(FPlatformProcess::ApplicationSettingsDir()) / TEXT("UnrealEngineLauncher/LauncherInstalled.dat");
29 Объявляет — FString InstalledText;
30 Если (FFileHelper::LoadFileToString(InstalledText, *InstalledListFile))
33   Объявляет — TSharedPtr<FJsonObject> RootObject;
34   Объявляет — TSharedRef<TJsonReader<>> Reader = TJsonReaderFactory<>::Create(InstalledText);
35   Если (FJsonSerializer::Deserialize(Reader, RootObject) && RootObject.IsValid())
38     Объявляет — TArray<TSharedPtr<FJsonValue>> InstallationList = RootObject->GetArrayField(TEXT("InstallationList"));
39     Цикл — for (int32 Idx = 0; Idx < InstallationList.Num(); Idx++)
41       Объявляет — FInstalledApp InstalledApp;
43       Объявляет — TSharedPtr<FJsonObject> InstallationItem = InstallationList[Idx]->AsObject();
44       Записывает в InstalledApp.AppName значение InstallationItem->GetStringField(TEXT("AppName"))
46       Если (InstalledApp.AppName == GetDefault<ULiveLinkHubEditorSettings>()->LiveLinkHubAppName)
48         Записывает в InstalledApp.InstallLocation значение InstallationItem->GetStringField(TEXT("InstallLocation"))
50         Если (!InstalledApp.InstallLocation.Len())
54           Переходит к следующей итерации — continue;
57         Объявляет — const FString& TargetVersion = GetDefault<ULiveLinkHubEditorSettings>()->LiveLinkHubTargetVersion;
58         Записывает в InstalledApp.AppVersion значение InstallationItem->GetStringField(TEXT("AppVersion"))
60         Если (!TargetVersion.IsEmpty() && InstalledApp.AppVersion != TargetVersion)
63           Переходит к следующей итерации — continue;
66         Записывает в InstalledApp.NamespaceId значение InstallationItem->GetStringField(TEXT("NamespaceId"))
67         Записывает в InstalledApp.ItemId значение InstallationItem->GetStringField(TEXT("ItemId"))
68         Записывает в InstalledApp.ArtifactId значение InstallationItem->GetStringField(TEXT("ArtifactId"))
71         Записывает в OutLiveLinkHubInfo значение MoveTemp(InstalledApp)
72         Возвращает true
78 Возвращает false
```

<a id="sym-77749"></a>

## UE::LiveLinkHubLauncherUtils::OpenLiveLinkHub

Plugins/Animation/LiveLinkHub/Source/LiveLinkHubEditor/Private/LiveLinkHubLauncherUtils.cpp, строка 81 · function

```
void UE::LiveLinkHubLauncherUtils::OpenLiveLinkHub()
```

Границы Ctags · строки 81–230

```
83 Объявляет — FAsyncTaskNotificationConfig NotificationConfig;
84 Записывает в NotificationConfig.bKeepOpenOnFailure значение true
85 Записывает в NotificationConfig.TitleText значение LOCTEXT("LaunchingLiveLinkHub", "Launching Live Link Hub...")
86 Записывает в NotificationConfig.LogCategory значение &LogLiveLinkHubLauncher
88 Объявляет — FAsyncTaskNotification Notification(NotificationConfig);
89 Объявляет — const FText LaunchLiveLinkHubErrorTitle = LOCTEXT("LaunchLiveLinkHubErrorTitle", "Failed to Launch LiveLinkhub.");
92 Если (GetDefault<ULiveLinkHubEditorSettings>()->bDetectLiveLinkHubExecutable)
94   Объявляет — ILauncherPlatform* LauncherPlatform = FLauncherPlatformModule::Get();
96   Объявляет — UE::LiveLinkHubLauncherUtils::FInstalledApp LiveLinkHubApp;
97   Если (UE::LiveLinkHubLauncherUtils::FindLiveLinkHubInstallation(LiveLinkHubApp))
101     Объявляет — const FString LaunchLink = TEXT("apps") / LiveLinkHubApp.NamespaceId + TEXT("%3A") + LiveLinkHubApp.ItemId + TEXT("%3A") + LiveLinkHubApp.AppName + TEXT("?action=launch&silent=true");
102     Объявляет — FOpenLauncherOptions OpenOptions(LaunchLink);
103     Если (!LauncherPlatform->OpenLauncher(OpenOptions))
105       Вызывает Notification.SetComplete( LaunchLiveLinkHubErrorTitle, LOCTEXT("LaunchLiveLinkHubError_CouldNotOpenLauncher", "Could not launch Live Link Hub through the Epic Games Store."), false )
112     Иначе
114       Вызывает Notification.SetComplete( LOCTEXT("LiveLinkHubLaunchSuccessTitle", "Launched Live Link Hub."), LOCTEXT("LaunchLiveLinkHubError_LaunchSuccess", "Launching Liv Link Hub through the Epic Games Store."), true )
121   Иначе
123     Объявляет — const EAppReturnType::Type Choice = FMessageDialog::Open(EAppMsgType::YesNo, LOCTEXT("InstallThroughEGS", "Live Link Hub is not currently installed, do you want to install it through the Epic Games Store?"));
125     Если (Choice == EAppReturnType::Yes)
128       Если (!GetDefault<ULiveLinkHubEditorSettings>()->LiveLinkHubStorePage.IsEmpty())
130         Объявляет — FOpenLauncherOptions OpenOptions(GetDefault<ULiveLinkHubEditorSettings>()->LiveLinkHubStorePage);
131         Если (!LauncherPlatform->OpenLauncher(OpenOptions))
133           Вызывает Notification.SetComplete( LaunchLiveLinkHubErrorTitle, LOCTEXT("LaunchLiveLinkHubError_CouldNotFindHubStorePage", "Could not find the Live Link Hub page on the Epic Games Store."), false )
139         Иначе
141           Вызывает Notification.SetComplete( LaunchLiveLinkHubErrorTitle, LOCTEXT("LaunchLiveLinkHub_LaunchFromStore", "Opening Epic Games Store to the Live Link Hub page."), true )
149       Иначе
151         Вызывает Notification.SetComplete( LaunchLiveLinkHubErrorTitle, LOCTEXT("LaunchLiveLinkHubError_EmptyConfig", "Could not find the Live Link Hub page on the Epic Games Store, missing configuration for the store page."), false )
159     Иначе
161       Вызывает Notification.SetComplete( LaunchLiveLinkHubErrorTitle, LOCTEXT("LaunchLiveLinkHub_DidNotLaunchFromStore", "Live Link Hub could not be launched since it wasn't installed."), false )
170   Завершает вызов без значения
174 Объявляет — FString LiveLinkHubPath = FPlatformProcess::GenerateApplicationPath(TEXT("LiveLinkHub"), FApp::GetBuildConfiguration());
177 Если (!IFileManager::Get().FileExists(*LiveLinkHubPath))
179   Записывает в LiveLinkHubPath значение FPlatformProcess::GenerateApplicationPath(TEXT("LiveLinkHub"), EBuildConfiguration::Development)
182   Если (!IFileManager::Get().FileExists(*LiveLinkHubPath))
184     Записывает в LiveLinkHubPath значение FPlatformProcess::GenerateApplicationPath(TEXT("LiveLinkHub"), EBuildConfiguration::Shipping)
188 Если (!IFileManager::Get().FileExists(*LiveLinkHubPath))
190   Вызывает Notification.SetComplete( LaunchLiveLinkHubErrorTitle, LOCTEXT("LaunchLiveLinkHubError_ExecutableMissing", "Could not find the executable. Have you compiled the Live Link Hub app?"), false )
196   Завершает вызов без значения
200 Объявляет — const FString AppName = FPaths::GetCleanFilename(LiveLinkHubPath);
201 Если (FPlatformProcess::IsApplicationRunning(*AppName))
203   Вызывает Notification.SetComplete( LaunchLiveLinkHubErrorTitle, LOCTEXT("LaunchLiveLinkHubError_AlreadyRunning", "A Live Link Hub instance is already running."), false )
208   Завершает вызов без значения
211 Объявляет — constexpr bool bLaunchDetached = true;
212 Объявляет — constexpr bool bLaunchHidden = false;
213 Объявляет — constexpr bool bLaunchReallyHidden = false;
215 Объявляет — const FProcHandle ProcHandle = FPlatformProcess::CreateProc(*LiveLinkHubPath, TEXT(""), bLaunchDetached, bLaunchHidden, bLaunchReallyHidden, nullptr, 0, nullptr, nullptr, nullptr);
216 Если (ProcHandle.IsValid())
218   Вызывает Notification.SetComplete( LOCTEXT("LaunchedLiveLinkHub", "Launched Live Link Hub"), FText(), true)
221   Завершает вызов без значения
223 Иначе
225   Вызывает Notification.SetComplete( LaunchLiveLinkHubErrorTitle, LOCTEXT("LaunchLiveLinkHubError_InvalidHandle", "Failed to create the Live Link Hub process."), false)
```

<a id="sym-77750"></a>

## SLiveLinkHubEditorStatusBar::Construct

Plugins/Animation/LiveLinkHub/Source/LiveLinkHubEditor/Private/SLiveLinkHubEditorStatusBar.cpp, строка 25 · function

```
void SLiveLinkHubEditorStatusBar::Construct(const FArguments & InArgs)
```

AST · строки 25–108

```
27 Объявляет — ILiveLinkHubMessagingModule& HubMessagingModule = FModuleManager::Get().GetModuleChecked<ILiveLinkHubMessagingModule>("LiveLinkHubMessaging");
28 Вызывает HubMessagingModule.OnConnectionEstablished().AddSP(this, &SLiveLinkHubEditorStatusBar::OnHubConnectionEstablished)
30 Записывает в LiveLinkClient значение &IModularFeatures::Get().GetModularFeature<ILiveLinkClient>(ILiveLinkClient::ModularFeatureName)
31 Вызывает LiveLinkClient->OnLiveLinkSourceRemoved().AddSP(this, &SLiveLinkHubEditorStatusBar::OnSourceRemoved)
32 Вызывает LiveLinkClient->OnLiveLinkSubjectRemoved().AddSP(this, &SLiveLinkHubEditorStatusBar::OnSubjectRemoved)
33 Вызывает LiveLinkClient->OnLiveLinkSourcesChanged().AddRaw(this, &SLiveLinkHubEditorStatusBar::RefreshSubjects)
34 Вызывает LiveLinkClient->OnLiveLinkSubjectsChanged().AddRaw(this, &SLiveLinkHubEditorStatusBar::RefreshSubjects)
36 Вызывает IModularFeatures::Get().OnModularFeatureUnregistered().AddSPLambda(this, [this](const FName& InFeatureName, IModularFeature* InFeature) { if (InFeature == this->LiveLinkClient) { this->LiveLinkClient = nullptr; } } )
46 Объявляет — constexpr bool bLoop = true;
47 Если (GEditor && GEditor->IsTimerManagerValid())
49   Вызывает GEditor->GetTimerManager()->SetTimer(TimerHandle, FTimerDelegate::CreateSP(this, &SLiveLinkHubEditorStatusBar::CheckHubConnection), CheckConnectionIntervalSeconds, bLoop)
52 Объявляет — auto NullLambda = [](TSharedPtr<struct FLiveLinkSubjectUIEntry>, ESelectInfo::Type) {};
53 Объявляет — TWeakPtr<SLiveLinkHubEditorStatusBar> WeakStatusBar = StaticCastSharedRef<SLiveLinkHubEditorStatusBar>(AsShared());
54 Объявляет — TAttribute<bool> ReadOnlyLambda = TAttribute<bool>::CreateLambda([WeakStatusBar]() { if (TSharedPtr<SLiveLinkHubEditorStatusBar> StatusBar = WeakStatusBar.Pin()) { return StatusBar->ConnectionState == EHubConnectionState::Timeout || GetDefault<ULiveLinkEditorSettings>()->bReadOnly; } return true; });
64 Записывает в SubjectsView значение MakeShared<FLiveLinkSubjectsView>(FLiveLinkSubjectsView::FOnSubjectSelectionChanged::CreateLambda(MoveTemp(NullLambda)), nullptr, ReadOnlyLambda)
66 Вызывает RefreshSubjects()
68 Операция — ChildSlot [ SNew(SComboButton) .ContentPadding(FMargin(6.0f, 0.0f)) .MenuPlacement(MenuPlacement_AboveAnchor) .ComboButtonStyle(&FAppStyle::Get().GetWidgetStyle<FComboButtonStyle>("SimpleComboButton")) .HasDownArrow(false) .Visibility(this, &SLiveLinkHubEditorStatusBar::GetVisibility) .ButtonContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(0, 0, 3, 0) [ SNew(SImage) .ColorAndOpacity(this, &SLiveLinkHubEditorStatusBar::GetIconColor) .Image(FSlateIcon("LiveLinkStyle","LiveLinkClient.Common.Icon.Small").GetIcon()) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(2, 0, 10, 0) [ SNew(STextBlock) .Text(this, &SLiveLinkHubEditorStatusBar::GetStatusText) .ToolTipText(this, &SLiveLinkHubEditorStatusBar::GetToolTipText) ] ] .MenuContent() [ SNew(SBox) .MinDesiredHeight(200.0f) .MinDesiredWidth(300.0f) [ SubjectsView->SubjectsTreeView.ToSharedRef() ] ] ]
```

<a id="sym-77751"></a>

## SLiveLinkHubEditorStatusBar::Construct::__anonaf67f3ef0102

Plugins/Animation/LiveLinkHub/Source/LiveLinkHubEditor/Private/SLiveLinkHubEditorStatusBar.cpp, строка 38 · function

```
SLiveLinkHubEditorStatusBar::Construct::__anonaf67f3ef0102(const FName& InFeatureName, IModularFeature* InFeature)
```

Лямбда AST · строки 38–43

```
37 Захват лямбды — [this]
39 Если (InFeature == this->LiveLinkClient)
41   Записывает в this->LiveLinkClient значение nullptr
```

<a id="sym-77752"></a>

## SLiveLinkHubEditorStatusBar::Construct::__anonaf67f3ef0202

Plugins/Animation/LiveLinkHub/Source/LiveLinkHubEditor/Private/SLiveLinkHubEditorStatusBar.cpp, строка 52 · function

```
SLiveLinkHubEditorStatusBar::Construct::__anonaf67f3ef0202(TSharedPtr<struct FLiveLinkSubjectUIEntry>, ESelectInfo::Type)
```

Лямбда AST · строки 52–52

```
52 Захват лямбды — []
52 Пустое тело функции.
```

<a id="sym-77753"></a>

## SLiveLinkHubEditorStatusBar::Construct::__anonaf67f3ef0302

Plugins/Animation/LiveLinkHub/Source/LiveLinkHubEditor/Private/SLiveLinkHubEditorStatusBar.cpp, строка 55 · function

```
SLiveLinkHubEditorStatusBar::Construct::__anonaf67f3ef0302()
```

Лямбда AST · строки 55–61

```
54 Захват лямбды — [WeakStatusBar]
56 Если (TSharedPtr<SLiveLinkHubEditorStatusBar> StatusBar = WeakStatusBar.Pin())
58   Возвращает StatusBar->ConnectionState == EHubConnectionState::Timeout || GetDefault<ULiveLinkEditorSettings>()->bReadOnly
60 Возвращает true
```

<a id="sym-77754"></a>

## SLiveLinkHubEditorStatusBar::~SLiveLinkHubEditorStatusBar

Plugins/Animation/LiveLinkHub/Source/LiveLinkHubEditor/Private/SLiveLinkHubEditorStatusBar.cpp, строка 110 · function

```
SLiveLinkHubEditorStatusBar::~SLiveLinkHubEditorStatusBar()
```

AST · строки 110–131

```
112 Если (LiveLinkClient)
114   Вызывает LiveLinkClient->OnLiveLinkSubjectsChanged().RemoveAll(this)
115   Вызывает LiveLinkClient->OnLiveLinkSourcesChanged().RemoveAll(this)
116   Вызывает LiveLinkClient->OnLiveLinkSubjectRemoved().RemoveAll(this)
117   Вызывает LiveLinkClient->OnLiveLinkSourceRemoved().RemoveAll(this)
120 Если (ILiveLinkHubMessagingModule* HubMessagingModule = FModuleManager::Get().GetModulePtr<ILiveLinkHubMessagingModule>("LiveLinkHubMessaging"))
122   Вызывает HubMessagingModule->OnConnectionEstablished().RemoveAll(this)
125 Вызывает IModularFeatures::Get().OnModularFeatureUnregistered().RemoveAll(this)
127 Если (GEditor && GEditor->IsTimerManagerValid())
129   Вызывает GEditor->GetTimerManager()->ClearTimer(TimerHandle)
```

<a id="sym-77755"></a>

## SLiveLinkHubEditorStatusBar::GetStatusText

Plugins/Animation/LiveLinkHub/Source/LiveLinkHubEditor/Private/SLiveLinkHubEditorStatusBar.cpp, строка 133 · function

```
FText SLiveLinkHubEditorStatusBar::GetStatusText() const
```

AST · строки 133–137

```
135 Объявляет — const bool bConnectionActive = ConnectionState == EHubConnectionState::Valid;
136 Возвращает bConnectionActive ? LOCTEXT("LiveLinkHubConnectionActive", "LiveLinkHub Connected") : LOCTEXT("LiveLinkHubConnectionError", "Live Link Hub Error")
```

<a id="sym-77756"></a>

## SLiveLinkHubEditorStatusBar::GetToolTipText

Plugins/Animation/LiveLinkHub/Source/LiveLinkHubEditor/Private/SLiveLinkHubEditorStatusBar.cpp, строка 139 · function

```
FText SLiveLinkHubEditorStatusBar::GetToolTipText() const
```

AST · строки 139–143

```
141 Объявляет — const bool bConnectionActive = ConnectionState == EHubConnectionState::Valid;
142 Возвращает bConnectionActive ? LOCTEXT("LiveLinkHubConnectionActiveTooltip", "LiveLinkHub is connected to this instance of Unreal Editor.") : LOCTEXT("LiveLinkHubConnectionErrorTooltip", "The Live Link Hub connection was terminated.")
```

<a id="sym-77757"></a>

## SLiveLinkHubEditorStatusBar::GetIconColor

Plugins/Animation/LiveLinkHub/Source/LiveLinkHubEditor/Private/SLiveLinkHubEditorStatusBar.cpp, строка 145 · function

```
FSlateColor SLiveLinkHubEditorStatusBar::GetIconColor() const
```

AST · строки 145–149

```
147 Объявляет — const bool bConnectionActive = ConnectionState == EHubConnectionState::Valid;
148 Возвращает bConnectionActive ? FSlateColor(FLinearColor::Green) : FSlateColor(FLinearColor::Red)
```

<a id="sym-77758"></a>

## SLiveLinkHubEditorStatusBar::OnSourceRemoved

Plugins/Animation/LiveLinkHub/Source/LiveLinkHubEditor/Private/SLiveLinkHubEditorStatusBar.cpp, строка 151 · function

```
void SLiveLinkHubEditorStatusBar::OnSourceRemoved(FGuid SourceId)
```

AST · строки 151–156

```
153 Вызывает SourceIds.Remove(SourceId)
155 Вызывает RefreshSubjects()
```

<a id="sym-77759"></a>

## SLiveLinkHubEditorStatusBar::OnSubjectRemoved

Plugins/Animation/LiveLinkHub/Source/LiveLinkHubEditor/Private/SLiveLinkHubEditorStatusBar.cpp, строка 158 · function

```
void SLiveLinkHubEditorStatusBar::OnSubjectRemoved(FLiveLinkSubjectKey)
```

Передаёт управление RefreshSubjects без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 158–161

```
160 Вызывает RefreshSubjects()
```

<a id="sym-77760"></a>

## SLiveLinkHubEditorStatusBar::RefreshSubjects

Plugins/Animation/LiveLinkHub/Source/LiveLinkHubEditor/Private/SLiveLinkHubEditorStatusBar.cpp, строка 163 · function

```
void SLiveLinkHubEditorStatusBar::RefreshSubjects()
```

AST · строки 163–169

```
165 Если (SubjectsView)
167   Вызывает SubjectsView->RefreshSubjects()
```

<a id="sym-77761"></a>

## SLiveLinkHubEditorStatusBar::OnHubConnectionEstablished

Plugins/Animation/LiveLinkHub/Source/LiveLinkHubEditor/Private/SLiveLinkHubEditorStatusBar.cpp, строка 171 · function

```
void SLiveLinkHubEditorStatusBar::OnHubConnectionEstablished(FGuid SourceId)
```

AST · строки 171–177

```
173 Записывает в bHasConnectedOnce значение true
175 Вызывает SourceIds.Add(SourceId)
176 Записывает в ConnectionState значение EHubConnectionState::Valid
```

<a id="sym-77762"></a>

## SLiveLinkHubEditorStatusBar::CheckHubConnection

Plugins/Animation/LiveLinkHub/Source/LiveLinkHubEditor/Private/SLiveLinkHubEditorStatusBar.cpp, строка 179 · function

```
void SLiveLinkHubEditorStatusBar::CheckHubConnection()
```

AST · строки 179–197

```
181 Если (SourceIds.IsEmpty())
183   Записывает в ConnectionState значение Invalid
184   Завершает вызов без значения
187 Перебор — for (FGuid SourceId : SourceIds)
189   Если (LiveLinkClient && LiveLinkClient->IsSourceStillValid(SourceId))
191     Записывает в ConnectionState значение EHubConnectionState::Valid
192     Завершает вызов без значения
196 Записывает в ConnectionState значение EHubConnectionState::Timeout
```

<a id="sym-77763"></a>

## SLiveLinkHubEditorStatusBar::GetVisibility

Plugins/Animation/LiveLinkHub/Source/LiveLinkHubEditor/Private/SLiveLinkHubEditorStatusBar.cpp, строка 199 · function

```
EVisibility SLiveLinkHubEditorStatusBar::GetVisibility() const
```

AST · строки 199–207

```
201 Если (ConnectionState != EHubConnectionState::Invalid || bHasConnectedOnce)
203   Возвращает EVisibility::Visible
206 Возвращает EVisibility::Collapsed
```

<a id="sym-77764"></a>

## SLiveLinkHubEditorStatusBar::SLATE_BEGIN_ARGS

Plugins/Animation/LiveLinkHub/Source/LiveLinkHubEditor/Private/SLiveLinkHubEditorStatusBar.h, строка 25 · function

```
SLiveLinkHubEditorStatusBar::SLATE_BEGIN_ARGS(SLiveLinkHubEditorStatusBar)
```

AST · строки 25–25

```
25 Пустое тело функции.
```

<a id="sym-77765"></a>

## SLiveLinkHubEditorStatusBar::~SLiveLinkHubEditorStatusBar

Plugins/Animation/LiveLinkHub/Source/LiveLinkHubEditor/Private/SLiveLinkHubEditorStatusBar.h, строка 28 · prototype

```
SLATE_END_ARGS () SLiveLinkHubEditorStatusBar::~SLiveLinkHubEditorStatusBar()
```

Реализация для этой записи пока не установлена.

<a id="sym-77766"></a>

## SLiveLinkHubEditorStatusBar::Construct

Plugins/Animation/LiveLinkHub/Source/LiveLinkHubEditor/Private/SLiveLinkHubEditorStatusBar.h, строка 30 · prototype

```
void SLiveLinkHubEditorStatusBar::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0078.md#sym-77750)

<a id="sym-77767"></a>

## SLiveLinkHubEditorStatusBar::GetStatusText

Plugins/Animation/LiveLinkHub/Source/LiveLinkHubEditor/Private/SLiveLinkHubEditorStatusBar.h, строка 34 · prototype

```
FText SLiveLinkHubEditorStatusBar::GetStatusText() const
```

[Разбор связанной реализации](symbols-0078.md#sym-77755)

Комментарий исходника

```
Get the status text for the widget.
```

<a id="sym-77768"></a>

## SLiveLinkHubEditorStatusBar::GetToolTipText

Plugins/Animation/LiveLinkHub/Source/LiveLinkHubEditor/Private/SLiveLinkHubEditorStatusBar.h, строка 36 · prototype

```
FText SLiveLinkHubEditorStatusBar::GetToolTipText() const
```

[Разбор связанной реализации](symbols-0078.md#sym-77756)

Комментарий исходника

```
Get the tooltip text for the widget.
```

<a id="sym-77769"></a>

## SLiveLinkHubEditorStatusBar::GetIconColor

Plugins/Animation/LiveLinkHub/Source/LiveLinkHubEditor/Private/SLiveLinkHubEditorStatusBar.h, строка 38 · prototype

```
FSlateColor SLiveLinkHubEditorStatusBar::GetIconColor() const
```

[Разбор связанной реализации](symbols-0078.md#sym-77757)

Комментарий исходника

```
Get the icon color for the widget according to the current status.
```

<a id="sym-77770"></a>

## SLiveLinkHubEditorStatusBar::OnSourceRemoved

Plugins/Animation/LiveLinkHub/Source/LiveLinkHubEditor/Private/SLiveLinkHubEditorStatusBar.h, строка 41 · prototype

```
void SLiveLinkHubEditorStatusBar::OnSourceRemoved(FGuid SourceId)
```

[Разбор связанной реализации](symbols-0078.md#sym-77758)

Комментарий исходника

```
Handler used to update the current connection state.
```

<a id="sym-77771"></a>

## SLiveLinkHubEditorStatusBar::OnSubjectRemoved

Plugins/Animation/LiveLinkHub/Source/LiveLinkHubEditor/Private/SLiveLinkHubEditorStatusBar.h, строка 44 · prototype

```
void SLiveLinkHubEditorStatusBar::OnSubjectRemoved(FLiveLinkSubjectKey SubjectKey)
```

[Разбор связанной реализации](symbols-0078.md#sym-77759)

Комментарий исходника

```
Handler used to update the subject list displayed by the status bar.
```

<a id="sym-77772"></a>

## SLiveLinkHubEditorStatusBar::OnHubConnectionEstablished

Plugins/Animation/LiveLinkHub/Source/LiveLinkHubEditor/Private/SLiveLinkHubEditorStatusBar.h, строка 47 · prototype

```
void SLiveLinkHubEditorStatusBar::OnHubConnectionEstablished(FGuid SourceId)
```

[Разбор связанной реализации](symbols-0078.md#sym-77761)

Комментарий исходника

```
Handler used to update the connection state and source id when a connection with a hub instance is established.
```

<a id="sym-77773"></a>

## SLiveLinkHubEditorStatusBar::CheckHubConnection

Plugins/Animation/LiveLinkHub/Source/LiveLinkHubEditor/Private/SLiveLinkHubEditorStatusBar.h, строка 50 · prototype

```
void SLiveLinkHubEditorStatusBar::CheckHubConnection()
```

[Разбор связанной реализации](symbols-0078.md#sym-77762)

Комментарий исходника

```
Check whether the hub connection is still active.
```

<a id="sym-77774"></a>

## SLiveLinkHubEditorStatusBar::GetVisibility

Plugins/Animation/LiveLinkHub/Source/LiveLinkHubEditor/Private/SLiveLinkHubEditorStatusBar.h, строка 53 · prototype

```
EVisibility SLiveLinkHubEditorStatusBar::GetVisibility() const
```

[Разбор связанной реализации](symbols-0078.md#sym-77763)

Комментарий исходника

```
Returns the visibility of the widget (Depends on whether we've established connection).
```

<a id="sym-77775"></a>

## SLiveLinkHubEditorStatusBar::RefreshSubjects

Plugins/Animation/LiveLinkHub/Source/LiveLinkHubEditor/Private/SLiveLinkHubEditorStatusBar.h, строка 56 · prototype

```
void SLiveLinkHubEditorStatusBar::RefreshSubjects()
```

[Разбор связанной реализации](symbols-0078.md#sym-77760)

Комментарий исходника

```
Method called when the subjects or sources have been modified, used to refresh the subject list UI.
```

<a id="sym-77776"></a>

## UE::LiveLinkHubLauncherUtils::FindLiveLinkHubInstallation

Plugins/Animation/LiveLinkHub/Source/LiveLinkHubEditor/Public/LiveLinkHubLauncherUtils.h, строка 31 · prototype

```
bool UE::LiveLinkHubLauncherUtils::FindLiveLinkHubInstallation(FInstalledApp & OutLiveLinkHubInfo)
```

Комментарий исходника

```
Gather all the installed apps from the Epic Games Launcher.
```

<a id="sym-77777"></a>

## UE::LiveLinkHubLauncherUtils::OpenLiveLinkHub

Plugins/Animation/LiveLinkHub/Source/LiveLinkHubEditor/Public/LiveLinkHubLauncherUtils.h, строка 34 · prototype

```
void UE::LiveLinkHubLauncherUtils::OpenLiveLinkHub()
```

[Разбор связанной реализации](symbols-0078.md#sym-77749)

Комментарий исходника

```
Launch the livelinkhub executable.
```

<a id="sym-77778"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Animation/LiveLinkHub/Source/LiveLinkHubMessaging/Private/LiveLinkHubConnectionManager.h, строка 30 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogLiveLinkHubConnectionManager,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-77779"></a>

## LiveLinkHubConnectionManager::GetAnnotations

Plugins/Animation/LiveLinkHub/Source/LiveLinkHubMessaging/Private/LiveLinkHubConnectionManager.h, строка 35 · prototype

```
t. LiveLinkHubConnectionManager::GetAnnotations()
```

Реализация для этой записи пока не установлена.

<a id="sym-77780"></a>

## LiveLinkHubConnectionManager::SendAnalyticsConnectionEstablished

Plugins/Animation/LiveLinkHub/Source/LiveLinkHubMessaging/Private/LiveLinkHubConnectionManager.h, строка 37 · function

```
void LiveLinkHubConnectionManager::SendAnalyticsConnectionEstablished()
```

AST · строки 37–45

```
39 Если (!FEngineAnalytics::IsAvailable())
41   Завершает вызов без значения
44 Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("Usage.LiveLinkHub.ConnectionEstablished"), {})
```

<a id="sym-77781"></a>

## LiveLinkHubConnectionManager::GetPollResultTopologyMode

Plugins/Animation/LiveLinkHub/Source/LiveLinkHubMessaging/Private/LiveLinkHubConnectionManager.h, строка 47 · function

```
ELiveLinkTopologyMode LiveLinkHubConnectionManager::GetPollResultTopologyMode(const FProviderPollResultPtr & PollResult)
```

AST · строки 47–70

```
50 Объявляет — ELiveLinkTopologyMode PollResultMode = ELiveLinkTopologyMode::Hub;
52 Если (PollResult)
54   Если (const FString* TopologyModeAnnotation = PollResult->Annotations.Find(FLiveLinkMessageAnnotation::TopologyModeAnnotation))
56     Объявляет — int64 TopologyModeValue = StaticEnum<ELiveLinkTopologyMode>()->GetValueByName(**TopologyModeAnnotation);
57     Если (TopologyModeValue != INDEX_NONE)
59       Записывает в PollResultMode значение (ELiveLinkTopologyMode)TopologyModeValue
62   Иначе
62     Если (PollResult->Annotations.FindRef(FLiveLinkHubMessageAnnotation::ProviderTypeAnnotation) != UE::LiveLinkHub::Private::LiveLinkHubProviderType)
65       Записывает в PollResultMode значение ELiveLinkTopologyMode::External
69 Возвращает PollResultMode
```

<a id="sym-77782"></a>

## LiveLinkHubConnectionManager::CanConnectTo

Plugins/Animation/LiveLinkHub/Source/LiveLinkHubMessaging/Private/LiveLinkHubConnectionManager.h, строка 73 · function

```
bool LiveLinkHubConnectionManager::CanConnectTo(const FString & MachineName,const T & ObjectWithAnnotations,const FLiveLinkHubInstanceId & InstanceId)
```

AST · строки 73–109

```
75 Объявляет — const TMap<FName, FString>& Annotations = ObjectWithAnnotations.GetAnnotations();
76 Объявляет — ELiveLinkHubAutoConnectMode AutoConnectMode = ELiveLinkHubAutoConnectMode::All;
77 Если (const FString* AutoConnectModeAnnotation = Annotations.Find(FLiveLinkHubMessageAnnotation::AutoConnectModeAnnotation))
79   Объявляет — int64 AutoConnectModeValue = StaticEnum<ELiveLinkHubAutoConnectMode>()->GetValueByName(**AutoConnectModeAnnotation);
80   Если (AutoConnectModeValue != INDEX_NONE)
82     Записывает в AutoConnectMode значение (ELiveLinkHubAutoConnectMode)AutoConnectModeValue
87 Объявляет — bool bSameInstance = false;
88 Если (const FString* InstanceIdAnnotation = Annotations.Find(FLiveLinkHubMessageAnnotation::IdAnnotation))
90   Записывает в bSameInstance значение *InstanceIdAnnotation == InstanceId.ToString()
93 Объявляет — const bool bSameHost = MachineName == FPlatformProcess::ComputerName();
96 Объявляет — const bool bExplicitConnect = Annotations.Contains(FLiveLinkHubMessageAnnotation::ExplicitConnectAnnotation);
98 Объявляет — const bool bAutoConnectMatchResult = !bSameInstance && (bExplicitConnect || AutoConnectMode == ELiveLinkHubAutoConnectMode::All || (AutoConnectMode == ELiveLinkHubAutoConnectMode::LocalOnly && bSameHost));
102 Если (!bAutoConnectMatchResult)
104   Объявляет — const FText AutoConnectModeName = UEnum::GetDisplayValueAsText(AutoConnectMode);
105   Вызывает UE_LOGF(LogLiveLinkHubConnectionManager, Verbose, "Refusing connection from incoming instance since it was in mode: %ls", *AutoConnectModeName.ToString())
108 Возвращает bAutoConnectMatchResult
```

<a id="sym-77783"></a>

## LiveLinkHubConnectionManager::ShouldAcceptConnectionFrom

Plugins/Animation/LiveLinkHub/Source/LiveLinkHubMessaging/Private/LiveLinkHubConnectionManager.h, строка 112 · function

```
bool LiveLinkHubConnectionManager::ShouldAcceptConnectionFrom(ELiveLinkTopologyMode InHostMode,const FProviderPollResultPtr & InPollResult,const FLiveLinkHubInstanceId & InstanceId)
```

AST · строки 112–133

```
114 Если (!InPollResult)
116   Возвращает false
120 Объявляет — ELiveLinkTopologyMode IncomingMode = LiveLinkHubConnectionManager::GetPollResultTopologyMode(InPollResult);
122 Объявляет — const bool bCompatibleModeResult = GetDefault<ULiveLinkHubMessagingSettings>()->CanReceiveFrom(InHostMode, IncomingMode);
124 Объявляет — const FText ModeName = UEnum::GetDisplayValueAsText(InHostMode);
125 Объявляет — const FText IncomingModeName = UEnum::GetDisplayValueAsText(IncomingMode);
127 Если (!bCompatibleModeResult)
129   Вызывает UE_LOGF(LogLiveLinkHubConnectionManager, Verbose, "Refusing connection from incoming instance in %ls mode. This app is in %ls mode.", *IncomingModeName.ToString(), *ModeName.ToString())
132 Возвращает bCompatibleModeResult && LiveLinkHubConnectionManager::CanConnectTo(InPollResult->MachineName, *InPollResult, InstanceId)
```

<a id="sym-77784"></a>

## DECLARE_DELEGATE_RetVal

Plugins/Animation/LiveLinkHub/Source/LiveLinkHubMessaging/Private/LiveLinkHubConnectionManager.h, строка 138 · prototype

```
DECLARE_DELEGATE_RetVal(ELiveLinkTopologyMode,FGetTopologyMode)
```

Явное объявление · строки 138–138

```
Объявляет одноадресный делегат. Аргументы объявления — (ELiveLinkTopologyMode,FGetTopologyMode). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-77785"></a>

## DECLARE_DELEGATE_RetVal

Plugins/Animation/LiveLinkHub/Source/LiveLinkHubMessaging/Private/LiveLinkHubConnectionManager.h, строка 139 · prototype

```
DECLARE_DELEGATE_RetVal(FLiveLinkHubInstanceId,FGetInstanceId)
```

Явное объявление · строки 139–139

```
Объявляет одноадресный делегат. Аргументы объявления — (FLiveLinkHubInstanceId,FGetInstanceId). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-77786"></a>

## FLiveLinkHubConnectionManager::DECLARE_DELEGATE_RetVal

Plugins/Animation/LiveLinkHub/Source/LiveLinkHubMessaging/Private/LiveLinkHubConnectionManager.h, строка 145 · prototype

```
FLiveLinkHubConnectionManager::DECLARE_DELEGATE_RetVal(ELiveLinkTopologyMode,FOnGetTopologyMode)
```

Явное объявление · строки 145–145

```
Объявляет одноадресный делегат. Аргументы объявления — (ELiveLinkTopologyMode,FOnGetTopologyMode). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-77787"></a>

## FLiveLinkHubConnectionManager::DECLARE_DELEGATE_RetVal

Plugins/Animation/LiveLinkHub/Source/LiveLinkHubMessaging/Private/LiveLinkHubConnectionManager.h, строка 146 · prototype

```
FLiveLinkHubConnectionManager::DECLARE_DELEGATE_RetVal(FLiveLinkHubInstanceId,FOnGetInstanceId)
```

Явное объявление · строки 146–146

```
Объявляет одноадресный делегат. Аргументы объявления — (FLiveLinkHubInstanceId,FOnGetInstanceId). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-77788"></a>

## FLiveLinkHubConnectionManager::DECLARE_DELEGATE_OneParam

Plugins/Animation/LiveLinkHub/Source/LiveLinkHubMessaging/Private/LiveLinkHubConnectionManager.h, строка 147 · prototype

```
FLiveLinkHubConnectionManager::DECLARE_DELEGATE_OneParam(FOnDiscoveryRequest,const FMessageAddress &)
```

Явное объявление · строки 147–147

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnDiscoveryRequest,const FMessageAddress &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-77789"></a>

## FLiveLinkHubConnectionManager::FLiveLinkHubConnectionManager

Plugins/Animation/LiveLinkHub/Source/LiveLinkHubMessaging/Private/LiveLinkHubConnectionManager.h, строка 150 · function

```
FLiveLinkHubConnectionManager::FLiveLinkHubConnectionManager(ELiveLinkTopologyMode InMode,FOnGetTopologyMode OnGetTopologyMode,FOnGetInstanceId OnGetInstanceId,FOnDiscoveryRequest OnDiscoveryRequest)
```

AST · строки 150–159

```
151 Инициализирует — : GetTopologyModeDelegate(OnGetTopologyMode) , GetInstanceIdDelegate(OnGetInstanceId) , DiscoveryRequestDelegate(OnDiscoveryRequest)
155 Вызывает FCoreUObjectDelegates::PostLoadMapWithWorld.AddRaw(this, &FLiveLinkHubConnectionManager::PostLoadMap)
156 Вызывает FCoreDelegates::GetOnPostEngineInit().AddRaw(this, &FLiveLinkHubConnectionManager::StartDiscovery)
158 Записывает в bEnableReconnectingToStaleSource значение GConfig->GetBoolOrDefault(TEXT("LiveLink"), TEXT("bEnableReconnectingToStaleSource"), true, GEngineIni)
```

<a id="sym-77790"></a>

## FLiveLinkHubConnectionManager::~FLiveLinkHubConnectionManager

Plugins/Animation/LiveLinkHub/Source/LiveLinkHubMessaging/Private/LiveLinkHubConnectionManager.h, строка 161 · function

```
FLiveLinkHubConnectionManager::~FLiveLinkHubConnectionManager()
```

AST · строки 161–174

```
163 Вызывает FCoreUObjectDelegates::PostLoadMapWithWorld.RemoveAll(this)
165 Если (FTimerManager* TimerManager = GetTimerManager())
167   Вызывает TimerManager->ClearTimer(ConnectionUpdateTimer)
170 Если (ILiveLinkModule* LiveLinkModule = FModuleManager::GetModulePtr<ILiveLinkModule>("LiveLink"))
172   Вызывает LiveLinkModule->GetMessageBusDiscoveryManager().RemoveDiscoveryMessageRequest()
```

<a id="sym-77791"></a>

## FLiveLinkHubConnectionManager::StartDiscovery

Plugins/Animation/LiveLinkHub/Source/LiveLinkHubMessaging/Private/LiveLinkHubConnectionManager.h, строка 178 · function

```
void FLiveLinkHubConnectionManager::StartDiscovery()
```

AST · строки 178–188

```
180 Если (!ConnectionUpdateTimer.IsValid())
182   Если (FTimerManager* TimerManager = GetTimerManager())
184     Вызывает TimerManager->SetTimer(ConnectionUpdateTimer, FTimerDelegate::CreateRaw(this, &FLiveLinkHubConnectionManager::LookForLiveLinkHubConnection), GetDefault<ULiveLinkSettings>()->MessageBusPingRequestFrequency, true)
185     Вызывает ILiveLinkModule::Get().GetMessageBusDiscoveryManager().AddDiscoveryMessageRequest()
```

<a id="sym-77792"></a>

## FLiveLinkHubConnectionManager::GetTimerManager

Plugins/Animation/LiveLinkHub/Source/LiveLinkHubMessaging/Private/LiveLinkHubConnectionManager.h, строка 191 · function

```
FTimerManager * FLiveLinkHubConnectionManager::GetTimerManager() const
```

AST · строки 191–205

```
193 Ветка препроцессора — #if WITH_EDITOR
194   Если (GEditor && GEditor->IsTimerManagerValid())
196     Возвращает &GEditor->GetTimerManager().Get()
198   Иначе
200     Возвращает GWorld ? &GWorld->GetTimerManager() : nullptr
202   Ветка препроцессора — #else
203     Возвращает GWorld ? &GWorld->GetTimerManager() : nullptr
```

<a id="sym-77793"></a>

## FLiveLinkHubConnectionManager::LookForLiveLinkHubConnection

Plugins/Animation/LiveLinkHub/Source/LiveLinkHubMessaging/Private/LiveLinkHubConnectionManager.h, строка 208 · function

```
void FLiveLinkHubConnectionManager::LookForLiveLinkHubConnection()
```

AST · строки 208–237

```
211 Вызывает UE_LOGF(LogLiveLinkHubConnectionManager, Verbose, "Polling discovery results.")
213 Объявляет — TArray<FProviderPollResultPtr> PollResults = ILiveLinkModule::Get().GetMessageBusDiscoveryManager().GetDiscoveryResults();
215 Перебор — for (const FProviderPollResultPtr& PollResult : PollResults)
217   Объявляет — const FString* ProviderType = PollResult->Annotations.Find(FLiveLinkHubMessageAnnotation::ProviderTypeAnnotation);
219   Если (ProviderType && *ProviderType == UE::LiveLinkHub::Private::LiveLinkHubProviderType)
221     Если (PollResult->DiscoveryProtocolVersion > 1)
224       Вызывает DiscoveryRequestDelegate.ExecuteIfBound(PollResult->Address)
226     Иначе
228       Объявляет — const ELiveLinkTopologyMode HostMode = GetTopologyModeDelegate.Execute();
229       Объявляет — const FLiveLinkHubInstanceId InstanceId = GetInstanceIdDelegate.Execute();
230       Если (LiveLinkHubConnectionManager::ShouldAcceptConnectionFrom(HostMode, PollResult, InstanceId))
232         Вызывает AddLiveLinkSource(PollResult)
```

<a id="sym-77794"></a>

## FLiveLinkHubConnectionManager::AddLiveLinkSource

Plugins/Animation/LiveLinkHub/Source/LiveLinkHubMessaging/Private/LiveLinkHubConnectionManager.h, строка 240 · function

```
void FLiveLinkHubConnectionManager::AddLiveLinkSource(const FProviderPollResultPtr & PollResult)
```

AST · строки 240–278

```
242 Вызывает UE_LOGF(LogLiveLinkHubConnectionManager, Verbose, "Discovered new source.")
244 Объявляет — IModularFeatures& ModularFeatures = IModularFeatures::Get();
246 Если (ModularFeatures.IsModularFeatureAvailable(ILiveLinkClient::ModularFeatureName))
248   Объявляет — ILiveLinkClient* LiveLinkClient = &ModularFeatures.GetModularFeature<ILiveLinkClient>(ILiveLinkClient::ModularFeatureName);
250   Перебор — for (const FGuid& SourceId : LiveLinkClient->GetSources())
252     Если (LiveLinkClient->GetSourceType(SourceId).ToString() == PollResult->Name && LiveLinkClient->GetSourceMachineName(SourceId).ToString() == PollResult->MachineName)
255       Если (bEnableReconnectingToStaleSource && !LiveLinkClient->GetSourceStatus(SourceId).EqualToCaseIgnored(FLiveLinkMessageBusSource::ValidSourceStatus()))
258         Вызывает LiveLinkClient->RemoveSource(SourceId)
260       Иначе
262         Вызывает UE_LOGF(LogLiveLinkHubConnectionManager, Verbose, "Rejecting poll result since source %ls already exists.", *PollResult->Name)
263         Завершает вызов без значения
268   Объявляет — ILiveLinkHubMessagingModule& HubMessagingModule = FModuleManager::GetModuleChecked<ILiveLinkHubMessagingModule>("LiveLinkHubMessaging");
269   Объявляет — TSharedPtr<FLiveLinkHubMessageBusSource> LiveLinkSource = MakeShared<FLiveLinkHubMessageBusSource>(FText::FromString(PollResult->Name), FText::FromString(PollResult->MachineName), PollResult->Address, PollResult->MachineTimeOffset, PollResult->DiscoveryProtocolVersion);
270   Объявляет — FGuid SourceId = LiveLinkClient->AddSource(LiveLinkSource);
271   Вызывает HubMessagingModule.OnConnectionEstablished().Broadcast(SourceId)
272   Вызывает LiveLinkHubConnectionManager::SendAnalyticsConnectionEstablished()
274 Иначе
276   Вызывает UE_LOGF(LogLiveLinkHubConnectionManager, Warning, "LiveLink modular feature was unavailable.")
```

<a id="sym-77795"></a>

## FLiveLinkHubConnectionManager::PostLoadMap

Plugins/Animation/LiveLinkHub/Source/LiveLinkHubMessaging/Private/LiveLinkHubConnectionManager.h, строка 281 · function

```
void FLiveLinkHubConnectionManager::PostLoadMap(UWorld *)
```

Передаёт управление StartDiscovery без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 281–284

```
283 Вызывает StartDiscovery()
```

<a id="sym-77796"></a>

## FLiveLinkHubControlChannel::FLiveLinkHubControlChannel

Plugins/Animation/LiveLinkHub/Source/LiveLinkHubMessaging/Private/LiveLinkHubControlChannel.h, строка 37 · function

```
FLiveLinkHubControlChannel::FLiveLinkHubControlChannel(EChannelMode InChannelMode)
```

AST · строки 37–40

```
38 Инициализирует — : ChannelMode(InChannelMode)
39 Пустое тело функции.
```

<a id="sym-77797"></a>

## FLiveLinkHubControlChannel::~FLiveLinkHubControlChannel

Plugins/Animation/LiveLinkHub/Source/LiveLinkHubMessaging/Private/LiveLinkHubControlChannel.h, строка 42 · function

```
FLiveLinkHubControlChannel::~FLiveLinkHubControlChannel()
```

Передаёт управление Shutdown без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 42–45

```
44 Вызывает Shutdown()
```

<a id="sym-77798"></a>

## FLiveLinkHubControlChannel::Initialize

Plugins/Animation/LiveLinkHub/Source/LiveLinkHubMessaging/Private/LiveLinkHubControlChannel.h, строка 48 · function

```
void FLiveLinkHubControlChannel::Initialize(FGuid SourceId=FGuid ())
```

AST · строки 48–77

```
50 Если (bInitialized)
52   Завершает вызов без значения
55 Если (ChannelMode == EChannelMode::Global)
57   Объявляет — FMessageEndpoint::Builder EndpointBuilder = FMessageEndpoint::Builder(TEXT("LiveLinkHubControlChannel"));
58   Вызывает InitializeMessageEndpoint(EndpointBuilder)
59   Записывает в Endpoint значение EndpointBuilder
60   Если (Endpoint)
63     Вызывает Endpoint->Subscribe<FLiveLinkHubDiscoveryMessage>()
67 Ветка препроцессора — #if WITH_EDITOR
68   Если (FLevelEditorModule* LevelEditorModule = FModuleManager::GetModulePtr<FLevelEditorModule>("LevelEditor"))
70     Вызывает LevelEditorModule->OnMapChanged().AddRaw(this, &FLiveLinkHubControlChannel::OnMapChanged)
74 Записывает в CachedSourceId значение SourceId
76 Записывает в bInitialized значение true
```

<a id="sym-77799"></a>

## FLiveLinkHubControlChannel::SetEndpoint

Plugins/Animation/LiveLinkHub/Source/LiveLinkHubMessaging/Private/LiveLinkHubControlChannel.h, строка 80 · function

```
void FLiveLinkHubControlChannel::SetEndpoint(TSharedPtr<FMessageEndpoint> InEndpoint)
```

AST · строки 80–83

```
82 Записывает в Endpoint значение MoveTemp(InEndpoint)
```

<a id="sym-77800"></a>

## FLiveLinkHubControlChannel::GetAddress

Plugins/Animation/LiveLinkHub/Source/LiveLinkHubMessaging/Private/LiveLinkHubControlChannel.h, строка 86 · function

```
FMessageAddress FLiveLinkHubControlChannel::GetAddress() const
```

AST · строки 86–95

```
88 Объявляет — FMessageAddress Address;
89 Если (Endpoint)
91   Записывает в Address значение Endpoint->GetAddress()
94 Возвращает Address
```

<a id="sym-77801"></a>

## FLiveLinkHubControlChannel::InitializeMessageEndpoint

Plugins/Animation/LiveLinkHub/Source/LiveLinkHubMessaging/Private/LiveLinkHubControlChannel.h, строка 98 · function

```
void FLiveLinkHubControlChannel::InitializeMessageEndpoint(FMessageEndpoint::Builder & Builder)
```

AST · строки 98–138

```
101 Объявляет — auto GameThreadDispatch = [this] <typename MessageType> (const MessageType & Message, const TSharedRef<IMessageContext, ESPMode::ThreadSafe>&Context) mutable { if (IsInGameThread()) { Handle<MessageType>(Message, Context); } else { TWeakPtr<FLiveLinkHubControlChannel> Self = AsShared(); ExecuteOnGameThread(UE_SOURCE_LOCATION, [Self, Message, Context]() mutable { if (TSharedPtr<FLiveLinkHubControlChannel> Receiver = Self.Pin()) { Receiver->Handle<MessageType>(Message, Context); } }); } };
120 Вызывает Builder.Handling<FLiveLinkHubDiscoveryMessage>(GameThreadDispatch) .Handling<FLiveLinkHubCustomTimeStepSettings>(GameThreadDispatch) .Handling<FLiveLinkHubTimecodeSettings>(GameThreadDispatch) .Handling<FLiveLinkHubSourceEvaluationModeMessage>(GameThreadDispatch) .Handling<FLiveLinkHubDisconnectMessage>(GameThreadDispatch) .WithCatchall( [this, GameThreadDispatch] (const TSharedRef<IMessageContext, ESPMode::ThreadSafe>& InContext) mutable { const UScriptStruct* MessageTypeInfo = InContext->GetMessageTypeInfo().Get(); // Handle subclasses of aux request. if (MessageTypeInfo->IsChildOf(FLiveLinkHubAuxChannelRequestMessage::StaticStruct())) { GameThreadDispatch(*(const FLiveLinkHubAuxChannelRequestMessage*)InContext->GetMessage(), InContext); } })
```

<a id="sym-77802"></a>

## FLiveLinkHubControlChannel::InitializeMessageEndpoint::__anonc6448df20102

Plugins/Animation/LiveLinkHub/Source/LiveLinkHubMessaging/Private/LiveLinkHubControlChannel.h, строка 111 · function

```
FLiveLinkHubControlChannel::InitializeMessageEndpoint::__anonc6448df20102()
```

Лямбда AST · строки 111–116

```
110 Захват лямбды — [Self, Message, Context]
112 Если (TSharedPtr<FLiveLinkHubControlChannel> Receiver = Self.Pin())
114   Вызывает Receiver->Handle<MessageType>(Message, Context)
```

<a id="sym-77803"></a>

## FLiveLinkHubControlChannel::InitializeMessageEndpoint::__anonc6448df20202

Plugins/Animation/LiveLinkHub/Source/LiveLinkHubMessaging/Private/LiveLinkHubControlChannel.h, строка 128 · function

```
FLiveLinkHubControlChannel::InitializeMessageEndpoint::__anonc6448df20202(const TSharedRef<IMessageContext, ESPMode::ThreadSafe>& InContext)
```

Лямбда AST · строки 128–136

```
126 Захват лямбды — [this, GameThreadDispatch]
129 Объявляет — const UScriptStruct* MessageTypeInfo = InContext->GetMessageTypeInfo().Get();
132 Если (MessageTypeInfo->IsChildOf(FLiveLinkHubAuxChannelRequestMessage::StaticStruct()))
134   Вызывает GameThreadDispatch(*(const FLiveLinkHubAuxChannelRequestMessage*)InContext->GetMessage(), InContext)
```

<a id="sym-77804"></a>

## FLiveLinkHubControlChannel::SendBeacon

Plugins/Animation/LiveLinkHub/Source/LiveLinkHubMessaging/Private/LiveLinkHubControlChannel.h, строка 141 · function

```
void FLiveLinkHubControlChannel::SendBeacon(const FMessageAddress & RemoteAddress) const
```

AST · строки 141–153

```
143 Объявляет — FLiveLinkHubMessagingModule& Module = FModuleManager::Get().GetModuleChecked<FLiveLinkHubMessagingModule>("LiveLinkHubMessaging");
144 Объявляет — ELiveLinkTopologyMode Mode = Module.GetHostTopologyMode();
146 Объявляет — FString CurrentLevelName;
147 Если (GWorld)
149   Записывает в CurrentLevelName значение GWorld->GetName()
152 Вызывает Endpoint->Send(FMessageEndpoint::MakeMessage<FLiveLinkHubBeaconMessage>(Mode, Hostname, FApp::GetProjectName(), MoveTemp(CurrentLevelName)), EMessageFlags::Reliable, {}, nullptr, { RemoteAddress }, FTimespan::Zero(), FDateTime::MaxValue())
```

<a id="sym-77805"></a>

## FLiveLinkHubControlChannel::OnSourceShutdown

Plugins/Animation/LiveLinkHub/Source/LiveLinkHubMessaging/Private/LiveLinkHubControlChannel.h, строка 159 · function

```
void FLiveLinkHubControlChannel::OnSourceShutdown(const TSharedPtr<FLiveLinkHubMessageBusSource> & InSource)
```

AST · строки 159–177

```
161 Если (!InSource)
163   Завершает вызов без значения
167 Объявляет — const FGuid SourceId = InSource->GetSourceId();
168 Если (!DisconnectingSources.Contains(SourceId))
170   Вызывает UE_LOGF(LogLiveLinkHubMessaging, Verbose, "MessageBusSource(%ls) : Sending disconnect message to %ls", *InSource->GetAddress().ToString(), *InSource->GetConnectionAddress().ToString())
172   Объявляет — FLiveLinkHubDisconnectMessage Message{ InSource->GetSourceType().ToString(), InSource->GetSourceMachineName().ToString(), SourceId };
173   Вызывает Endpoint->Send(FMessageEndpoint::MakeMessage<FLiveLinkHubDisconnectMessage>(MoveTemp(Message)), EMessageFlags::None, {}, nullptr, { InSource->GetConnectionAddress() }, FTimespan::Zero(), FDateTime::MaxValue())
174   Вызывает DisconnectingSources.Add(SourceId)
175   Вызывает TrackedProviders.Remove(InSource->GetConnectionAddress())
```

<a id="sym-77806"></a>

## FLiveLinkHubControlChannel::CreateLiveLinkClientInfo

Plugins/Animation/LiveLinkHub/Source/LiveLinkHubMessaging/Private/LiveLinkHubControlChannel.h, строка 180 · function

```
FLiveLinkClientInfoMessage FLiveLinkHubControlChannel::CreateLiveLinkClientInfo() const
```

AST · строки 180–211

```
182 Объявляет — FLiveLinkClientInfoMessage ClientInfo;
184 Объявляет — FString CurrentLevelName;
185 Если (GWorld && GWorld->GetCurrentLevel())
187   Записывает в CurrentLevelName значение GWorld->GetName()
191 Записывает в ClientInfo.LongName значение FString::Printf(TEXT("%s - %s %s"), TEXT("UE"), *FEngineVersion::Current().ToString(EVersionComponent::Patch), FPlatformProcess::ComputerName())
192 Записывает в ClientInfo.Status значение ELiveLinkClientStatus::Connected
193 Записывает в ClientInfo.Hostname значение Hostname
194 Записывает в ClientInfo.ProjectName значение FApp::GetProjectName()
195 Записывает в ClientInfo.CurrentLevel значение CurrentLevelName
198 Объявляет — FLiveLinkHubMessagingModule& Module = FModuleManager::Get().GetModuleChecked<FLiveLinkHubMessagingModule>("LiveLinkHubMessaging");
199 Объявляет — ELiveLinkTopologyMode Mode = Module.GetHostTopologyMode();
202 Если (Mode == ELiveLinkTopologyMode::Hub)
204   Записывает в ClientInfo.LiveLinkInstanceName значение Module.GetInstanceId().ToString()
205   Записывает в ClientInfo.TopologyMode значение Mode
208 Записывает в ClientInfo.LiveLinkVersion значение ILiveLinkClient::LIVELINK_VERSION
210 Возвращает ClientInfo
```

<a id="sym-77807"></a>

## FLiveLinkHubControlChannel::Shutdown

Plugins/Animation/LiveLinkHub/Source/LiveLinkHubMessaging/Private/LiveLinkHubControlChannel.h, строка 219 · function

```
void FLiveLinkHubControlChannel::Shutdown()
```

AST · строки 219–227

```
221 Ветка препроцессора — #if WITH_EDITOR
222   Если (FLevelEditorModule* LevelEditorModule = FModuleManager::GetModulePtr<FLevelEditorModule>("LevelEditor"))
224     Вызывает LevelEditorModule->OnMapChanged().RemoveAll(this)
```

<a id="sym-77808"></a>

## FLiveLinkHubControlChannel::FindStaleLiveLinkHubSource

Plugins/Animation/LiveLinkHub/Source/LiveLinkHubMessaging/Private/LiveLinkHubControlChannel.h, строка 234 · function

```
FGuid FLiveLinkHubControlChannel::FindStaleLiveLinkHubSource(const FLiveLinkHubDiscoveryMessage & IncomingMessage,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context) const
```

AST · строки 234–282

```
236 Объявляет — ILiveLinkClient* Client = IModularFeatures::Get().IsModularFeatureAvailable(ILiveLinkClient::ModularFeatureName) ? &IModularFeatures::Get().GetModularFeature<ILiveLinkClient>(ILiveLinkClient::ModularFeatureName) : nullptr;
240 Если (!Client)
242   Возвращает FGuid()
247 Объявляет — TArray<FGuid> Sources = Client->GetSources();
249 Перебор — for (const FGuid& SourceId : Sources)
251   Объявляет — FText SourceType = Client->GetSourceType(SourceId);
252   Объявляет — FText SourceMachineName = Client->GetSourceMachineName(SourceId);
256   Объявляет — bool bIsLiveLinkHubSource = SourceType.ToString().Contains(TEXT("Live Link Hub")) || SourceType.ToString().Contains(UE::LiveLinkHub::Private::LiveLinkHubProviderType.ToString());
259   Если (bIsLiveLinkHubSource && SourceMachineName.ToString() == IncomingMessage.MachineName)
262     Объявляет — bool bIsStillValid = Client->IsSourceStillValid(SourceId);
264     Если (!bIsStillValid)
267       Вызывает UE_LOGF(LogLiveLinkHubMessaging, Verbose, "Found invalid LiveLinkHub source %ls from %ls, will replace", *SourceId.ToString(), *IncomingMessage.MachineName)
269       Возвращает SourceId
271     Иначе
271       Если (SourceType.ToString() == IncomingMessage.ProviderName)
274         Вызывает UE_LOGF(LogLiveLinkHubMessaging, Verbose, "Found duplicate LiveLinkHub source %ls from %ls, will replace", *SourceId.ToString(), *IncomingMessage.MachineName)
276         Возвращает SourceId
281 Возвращает FGuid()
```

<a id="sym-77809"></a>

## FLiveLinkHubControlChannel::Handle

Plugins/Animation/LiveLinkHub/Source/LiveLinkHubMessaging/Private/LiveLinkHubControlChannel.h, строка 286 · function

```
void FLiveLinkHubControlChannel::Handle(const MessageType & Message,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)
```

AST · строки 286–289

```
288 Вызывает checkf(false, TEXT("Handler not implemented for %s."), *MessageType::StaticClass()->GetName())
```

<a id="sym-77810"></a>

## FLiveLinkHubControlChannel::Handle

Plugins/Animation/LiveLinkHub/Source/LiveLinkHubMessaging/Private/LiveLinkHubControlChannel.h, строка 293 · function

```
void FLiveLinkHubControlChannel::Handle(const FLiveLinkHubDisconnectMessage & Message,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)
```

AST · строки 293–307

```
295 Объявляет — FGuid SourceId = Message.SourceGuid;
296 Если (!SourceId.IsValid())
299   Записывает в SourceId значение CachedSourceId
302 Вызывает DisconnectingSources.Add(SourceId)
304 Объявляет — ILiveLinkClient* Client = &IModularFeatures::Get().GetModularFeature<ILiveLinkClient>(ILiveLinkClient::ModularFeatureName);
305 Вызывает Client->RemoveSource(SourceId)
306 Вызывает TrackedProviders.Remove(Context->GetSender())
```

<a id="sym-77811"></a>

## FLiveLinkHubControlChannel::Handle

Plugins/Animation/LiveLinkHub/Source/LiveLinkHubMessaging/Private/LiveLinkHubControlChannel.h, строка 311 · function

```
void FLiveLinkHubControlChannel::Handle(const FLiveLinkHubCustomTimeStepSettings & Message,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)
```

Передаёт управление Message.AssignCustomTimeStepToEngine без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 311–314

```
313 Вызывает Message.AssignCustomTimeStepToEngine()
```

<a id="sym-77812"></a>

## FLiveLinkHubControlChannel::Handle

Plugins/Animation/LiveLinkHub/Source/LiveLinkHubMessaging/Private/LiveLinkHubControlChannel.h, строка 318 · function

```
void FLiveLinkHubControlChannel::Handle(const FLiveLinkHubTimecodeSettings & Message,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)
```

Передаёт управление Message.AssignTimecodeSettingsAsProviderToEngine без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 318–321

```
320 Вызывает Message.AssignTimecodeSettingsAsProviderToEngine()
```

<a id="sym-77813"></a>

## FLiveLinkHubControlChannel::Handle

Plugins/Animation/LiveLinkHub/Source/LiveLinkHubMessaging/Private/LiveLinkHubControlChannel.h, строка 325 · function

```
void FLiveLinkHubControlChannel::Handle(const FLiveLinkHubSourceEvaluationModeMessage & Message,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)
```

AST · строки 325–367

```
327 Если (!IModularFeatures::Get().IsModularFeatureAvailable(ILiveLinkClient::ModularFeatureName))
329   Завершает вызов без значения
331 Объявляет — ILiveLinkClient& Client = IModularFeatures::Get().GetModularFeature<ILiveLinkClient>(ILiveLinkClient::ModularFeatureName);
333 Объявляет — auto ApplyTo = [&Client, &Message](const FGuid& SourceId) { if (ULiveLinkSourceSettings* Settings = Client.GetSourceSettings(SourceId)) { Settings->Mode = Message.Mode; } };
341 Если (Message.SourceGuid.IsValid())
343   Вызывает ApplyTo(Message.SourceGuid)
344   Завершает вызов без значения
349 Если (ChannelMode == EChannelMode::Source)
351   Если (CachedSourceId.IsValid())
353     Вызывает ApplyTo(CachedSourceId)
355   Завершает вызов без значения
358 Объявляет — const FString LiveLinkHubProviderTypeString = UE::LiveLinkHub::Private::LiveLinkHubProviderType.ToString();
359 Перебор — for (const FGuid& SourceId : Client.GetSources())
361   Объявляет — const FString SourceTypeString = Client.GetSourceType(SourceId).ToString();
362   Если (SourceTypeString.Contains(TEXT("Live Link Hub")) || SourceTypeString.Contains(LiveLinkHubProviderTypeString))
364     Вызывает ApplyTo(SourceId)
```

<a id="sym-77814"></a>

## FLiveLinkHubControlChannel::Handle::__anonc6448df20302

Plugins/Animation/LiveLinkHub/Source/LiveLinkHubMessaging/Private/LiveLinkHubControlChannel.h, строка 334 · function

```
FLiveLinkHubControlChannel::Handle::__anonc6448df20302(const FGuid& SourceId)
```

Лямбда AST · строки 334–339

```
333 Захват лямбды — [&Client, &Message]
335 Если (ULiveLinkSourceSettings* Settings = Client.GetSourceSettings(SourceId))
337   Записывает в Settings->Mode значение Message.Mode
```

<a id="sym-77815"></a>

## FLiveLinkHubControlChannel::Handle

Plugins/Animation/LiveLinkHub/Source/LiveLinkHubMessaging/Private/LiveLinkHubControlChannel.h, строка 371 · function

```
void FLiveLinkHubControlChannel::Handle(const FLiveLinkHubDiscoveryMessage & Message,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)
```

AST · строки 371–487

```
373 Если (ChannelMode != EChannelMode::Global)
376   Завершает вызов без значения
379 Если (TrackedProviders.Contains(Context->GetSender()))
383   Объявляет — bool bSourceStillValid = false;
385   Объявляет — ILiveLinkClient* Client = IModularFeatures::Get().IsModularFeatureAvailable(ILiveLinkClient::ModularFeatureName) ? &IModularFeatures::Get().GetModularFeature<ILiveLinkClient>(ILiveLinkClient::ModularFeatureName) : nullptr;
389   Если (Client)
392     Объявляет — TArray<FGuid> Sources = Client->GetSources();
393     Перебор — for (const FGuid& SourceId : Sources)
395       Если (Client->GetSourceType(SourceId).ToString() == Message.ProviderName)
398         Если (Client->IsSourceStillValid(SourceId))
400           Записывает в bSourceStillValid значение true
401           Выходит из ближайшего цикла или switch — break;
407   Если (bSourceStillValid)
409     Вызывает UE_LOGF(LogLiveLinkHubMessaging, Display, "Ignoring discovery request from %ls because we're already tracking an active connection.", *Context->GetSender().ToString())
410     Завершает вызов без значения
412   Иначе
415     Вызывает UE_LOGF(LogLiveLinkHubMessaging, Display, "Removing invalid tracked provider %ls to allow reconnection.", *Context->GetSender().ToString())
416     Вызывает TrackedProviders.Remove(Context->GetSender())
421 Объявляет — ELiveLinkHubAutoConnectMode AutoConnectMode = ELiveLinkHubAutoConnectMode::Disabled;
423 Если (const FString* AutoConnectModeAnnotation = Context->GetAnnotations().Find(FLiveLinkHubMessageAnnotation::AutoConnectModeAnnotation))
425   Объявляет — int64 AutoConnectModeValue = StaticEnum<ELiveLinkHubAutoConnectMode>()->GetValueByName(**AutoConnectModeAnnotation);
426   Если (AutoConnectModeValue != INDEX_NONE)
428     Записывает в AutoConnectMode значение (ELiveLinkHubAutoConnectMode)AutoConnectModeValue
432 Объявляет — FLiveLinkHubMessagingModule& Module = FModuleManager::Get().GetModuleChecked<FLiveLinkHubMessagingModule>("LiveLinkHubMessaging");
433 Объявляет — ELiveLinkTopologyMode Mode = Module.GetHostTopologyMode();
435 Объявляет — bool bShouldConnect = GetDefault<ULiveLinkHubMessagingSettings>()->CanReceiveFrom(Mode, Message.Mode) && LiveLinkHubConnectionManager::CanConnectTo(Message.MachineName, *Context, Module.GetInstanceId());
437 Если (bShouldConnect)
443   Объявляет — const TMap<FName, FString>& Annotations = Context->GetAnnotations();
444   Объявляет — const FString* ProviderTypeAnnotation = Annotations.Find(FLiveLinkHubMessageAnnotation::ProviderTypeAnnotation);
446   Объявляет — bool bIsLiveLinkHubProvider = false;
448   Если (ProviderTypeAnnotation && *ProviderTypeAnnotation == UE::LiveLinkHub::Private::LiveLinkHubProviderType.ToString())
450     Записывает в bIsLiveLinkHubProvider значение true
452   Иначе
452     Если (Message.Mode == ELiveLinkTopologyMode::Hub && Message.ProviderName.Contains(TEXT("Live Link Hub")))
456       Записывает в bIsLiveLinkHubProvider значение true
459   Если (bIsLiveLinkHubProvider)
462     Объявляет — FGuid StaleSourceId = FindStaleLiveLinkHubSource(Message, Context);
463     Если (StaleSourceId.IsValid())
465       Вызывает UE_LOGF(LogLiveLinkHubMessaging, Display, "Removing stale LiveLinkHub source from %ls", *Message.MachineName)
466       Объявляет — ILiveLinkClient& Client = IModularFeatures::Get().GetModularFeature<ILiveLinkClient>(ILiveLinkClient::ModularFeatureName);
467       Вызывает Client.RemoveSource(StaleSourceId)
470   Иначе
473     Вызывает UE_LOGF(LogLiveLinkHubMessaging, Verbose, "Adding UE client connection from %ls (no deduplication)", *Message.MachineName)
476   Объявляет — const double MachineTimeOffset = LiveLinkMessageBusHelper::CalculateProviderMachineOffset(Message.CreationTime, Context);
479   Объявляет — TSharedPtr<FLiveLinkHubMessageBusSource> LiveLinkSource = MakeShared<FLiveLinkHubMessageBusSource>(FText::FromString(Message.ProviderName), FText::FromString(Message.MachineName), Context->GetSender(), MachineTimeOffset, Message.DiscoveryProtocolVersion);
481   Объявляет — ILiveLinkClient& Client = IModularFeatures::Get().GetModularFeature<ILiveLinkClient>(ILiveLinkClient::ModularFeatureName);
482   Объявляет — FGuid SourceId = Client.AddSource(LiveLinkSource);
484   Вызывает Module.OnConnectionEstablished().Broadcast(SourceId)
485   Вызывает TrackedProviders.Add(Context->GetSender())
```

<a id="sym-77816"></a>

## FLiveLinkHubControlChannel::Handle

Plugins/Animation/LiveLinkHub/Source/LiveLinkHubMessaging/Private/LiveLinkHubControlChannel.h, строка 491 · function

```
void FLiveLinkHubControlChannel::Handle(const FLiveLinkHubAuxChannelRequestMessage & InMessage,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & InContext)
```

AST · строки 491–506

```
493 Если (OnAuxRequest.IsBound())
495   Объявляет — const bool bHandled = OnAuxRequest.Execute(InMessage, InContext);
496   Если (bHandled)
498     Завершает вызов без значения
503 Объявляет — FLiveLinkHubAuxChannelRejectMessage* RejectMessage = FMessageEndpoint::MakeMessage<FLiveLinkHubAuxChannelRejectMessage>();
504 Записывает в RejectMessage->ChannelId значение InMessage.ChannelId
505 Вызывает Endpoint->Send(RejectMessage, EMessageFlags::Reliable, nullptr, { InContext->GetSender() }, FTimespan::Zero(), FDateTime::MaxValue())
```

<a id="sym-77817"></a>

## FLiveLinkHubControlChannel::OnMapChanged

Plugins/Animation/LiveLinkHub/Source/LiveLinkHubMessaging/Private/LiveLinkHubControlChannel.h, строка 510 · function

```
void FLiveLinkHubControlChannel::OnMapChanged(UWorld * World,EMapChangeType ChangeType)
```

AST · строки 510–513

```
512 Вызывает Endpoint->Send(FMessageEndpoint::MakeMessage<FLiveLinkClientInfoMessage>(CreateLiveLinkClientInfo()), EMessageFlags::None, {}, nullptr, TrackedProviders, FTimespan::Zero(), FDateTime::MaxValue())
```

<a id="sym-77818"></a>

## FLiveLinkHubMessageBusSource::FLiveLinkHubMessageBusSource

Plugins/Animation/LiveLinkHub/Source/LiveLinkHubMessaging/Private/LiveLinkHubMessageBusSource.cpp, строка 27 · function

```
FLiveLinkHubMessageBusSource::FLiveLinkHubMessageBusSource(const FText & InSourceType,const FText & InSourceMachineName,const FMessageAddress & InConnectionAddress,double InMachineTimeOffset,int32 InDiscoveryProtocolVersion)
```

AST · строки 27–43

```
28 Инициализирует — : FLiveLinkMessageBusSource(InSourceType, InSourceMachineName, InConnectionAddress, InMachineTimeOffset) , CachedConnectionAddress(InConnectionAddress) , DiscoveryProtocolVersion(InDiscoveryProtocolVersion)
32 Если (DiscoveryProtocolVersion > 1)
35   Объявляет — FLiveLinkHubMessagingModule& Module = static_cast<FLiveLinkHubMessagingModule&>(FModuleManager::Get().GetModuleChecked<ILiveLinkHubMessagingModule>("LiveLinkHubMessaging"));
36   Записывает в ControlChannel значение Module.GetControlChannel()
38 Иначе
41   Записывает в ControlChannel значение MakeShared<FLiveLinkHubControlChannel>(FLiveLinkHubControlChannel::EChannelMode::Source)
```

<a id="sym-77819"></a>

## FLiveLinkHubMessageBusSource::GetDeadSourceTimeout

Plugins/Animation/LiveLinkHub/Source/LiveLinkHubMessaging/Private/LiveLinkHubMessageBusSource.cpp, строка 45 · function

```
double FLiveLinkHubMessageBusSource::GetDeadSourceTimeout() const
```

AST · строки 45–49

```
48 Возвращает std::numeric_limits<double>::max()
```

<a id="sym-77820"></a>

## FLiveLinkHubMessageBusSource::RequestSourceShutdown

Plugins/Animation/LiveLinkHub/Source/LiveLinkHubMessaging/Private/LiveLinkHubMessageBusSource.cpp, строка 51 · function

```
bool FLiveLinkHubMessageBusSource::RequestSourceShutdown()
```

AST · строки 51–56

```
53 Вызывает ControlChannel->OnSourceShutdown(AsShared())
55 Возвращает FLiveLinkMessageBusSource::RequestSourceShutdown()
```

<a id="sym-77821"></a>

## FLiveLinkHubMessageBusSource::ReceiveClient

Plugins/Animation/LiveLinkHub/Source/LiveLinkHubMessaging/Private/LiveLinkHubMessageBusSource.cpp, строка 58 · function

```
void FLiveLinkHubMessageBusSource::ReceiveClient(ILiveLinkClient * InClient,FGuid InSourceGuid)
```

AST · строки 58–63

```
60 Вызывает FLiveLinkMessageBusSource::ReceiveClient(InClient, InSourceGuid)
62 Вызывает ControlChannel->Initialize(InSourceGuid)
```

<a id="sym-77822"></a>

## FLiveLinkHubMessageBusSource::InitializeMessageEndpoint

Plugins/Animation/LiveLinkHub/Source/LiveLinkHubMessaging/Private/LiveLinkHubMessageBusSource.cpp, строка 65 · function

```
void FLiveLinkHubMessageBusSource::InitializeMessageEndpoint(FMessageEndpointBuilder & EndpointBuilder)
```

AST · строки 65–73

```
67 Вызывает FLiveLinkMessageBusSource::InitializeMessageEndpoint(EndpointBuilder)
69 Если (ControlChannel->ChannelMode == FLiveLinkHubControlChannel::EChannelMode::Source)
71   Вызывает ControlChannel->InitializeMessageEndpoint(EndpointBuilder)
```

<a id="sym-77823"></a>

## FLiveLinkHubMessageBusSource::PostInitializeMessageEndpoint

Plugins/Animation/LiveLinkHub/Source/LiveLinkHubMessaging/Private/LiveLinkHubMessageBusSource.cpp, строка 75 · function

```
void FLiveLinkHubMessageBusSource::PostInitializeMessageEndpoint(const TSharedPtr<FMessageEndpoint> & Endpoint)
```

AST · строки 75–81

```
77 Если (ControlChannel->ChannelMode == FLiveLinkHubControlChannel::EChannelMode::Source)
79   Вызывает ControlChannel->SetEndpoint(Endpoint)
```

<a id="sym-77824"></a>

## FLiveLinkHubMessageBusSource::SendConnectMessage

Plugins/Animation/LiveLinkHub/Source/LiveLinkHubMessaging/Private/LiveLinkHubMessageBusSource.cpp, строка 83 · function

```
void FLiveLinkHubMessageBusSource::SendConnectMessage()
```

AST · строки 83–101

```
85 Вызывает UE_LOGF(LogLiveLinkHubMessaging, Verbose, "LiveLinkHubMessageBusSource (%ls): Sending connect message to %ls", *GetAddress().ToString(), *GetConnectionAddress().ToString())
87 Объявляет — FLiveLinkHubConnectMessage* ConnectMessage = FMessageEndpoint::MakeMessage<FLiveLinkHubConnectMessage>();
88 Записывает в ConnectMessage->ClientInfo значение ControlChannel->CreateLiveLinkClientInfo()
89 Записывает в ConnectMessage->ControlEndpoint значение ControlChannel->GetAddress().ToString()
90 Записывает в ConnectMessage->SourceGuid значение GetSourceId()
92 Объявляет — TMap<FName, FString> Annotations;
93 Вызывает FLiveLinkMessageBusSource::AddAnnotations(Annotations)
96 Вызывает MessageEndpoint->Send(ConnectMessage, EMessageFlags::None, Annotations, nullptr, { GetConnectionAddress() }, FTimespan::Zero(), FDateTime::MaxValue())
98 Вызывает StartHeartbeatEmitter()
99 Записывает в bIsValid значение true
100 Записывает в bIsShuttingDown значение false
```

<a id="sym-77825"></a>

## FLiveLinkHubMessageBusSource::InitializeAndPushStaticData_AnyThread

Plugins/Animation/LiveLinkHub/Source/LiveLinkHubMessaging/Private/LiveLinkHubMessageBusSource.cpp, строка 103 · function

```
void FLiveLinkHubMessageBusSource::InitializeAndPushStaticData_AnyThread(FName SubjectName,TSubclassOf<ULiveLinkRole> SubjectRole,const FLiveLinkSubjectKey & SubjectKey,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context,UScriptStruct * MessageTypeInfo)
```

AST · строки 103–117

```
105 Вызывает check(MessageTypeInfo->IsChildOf(FLiveLinkBaseStaticData::StaticStruct()))
107 Объявляет — FLiveLinkStaticDataStruct DataStruct(MessageTypeInfo);
108 Вызывает DataStruct.InitializeWith(MessageTypeInfo, reinterpret_cast<const FLiveLinkBaseStaticData*>(Context->GetMessage()))
110 Объявляет — FLiveLinkClient::FPendingSubjectStatic PendingStaticData;
111 Записывает в PendingStaticData.Role значение SubjectRole
112 Записывает в PendingStaticData.SubjectKey значение SubjectKey
113 Записывает в PendingStaticData.StaticData значение MoveTemp(DataStruct)
114 Записывает в PendingStaticData.ExtraMetadata значение Context->GetAnnotations()
116 Вызывает static_cast<FLiveLinkClient*>(Client)->PushPendingSubject_AnyThread(MoveTemp(PendingStaticData))
```

<a id="sym-77826"></a>

## FLiveLinkHubMessageBusSource::FLiveLinkHubMessageBusSource

Plugins/Animation/LiveLinkHub/Source/LiveLinkHubMessaging/Private/LiveLinkHubMessageBusSource.h, строка 16 · prototype

```
FLiveLinkHubMessageBusSource::FLiveLinkHubMessageBusSource(const FText & InSourceType,const FText & InSourceMachineName,const FMessageAddress & InConnectionAddress,double InMachineTimeOffset,int32 InDiscoveryProtocolVersion=2)
```

[Разбор связанной реализации](symbols-0078.md#sym-77818)

<a id="sym-77827"></a>

## FLiveLinkHubMessageBusSource::GetSourceId

Plugins/Animation/LiveLinkHub/Source/LiveLinkHubMessaging/Private/LiveLinkHubMessageBusSource.h, строка 18 · function

```
FGuid FLiveLinkHubMessageBusSource::GetSourceId() const
```

AST · строки 18–18

```
18 Возвращает SourceGuid
```

<a id="sym-77828"></a>

## FLiveLinkHubMessageBusSource::GetConnectionAddress

Plugins/Animation/LiveLinkHub/Source/LiveLinkHubMessaging/Private/LiveLinkHubMessageBusSource.h, строка 20 · function

```
FMessageAddress FLiveLinkHubMessageBusSource::GetConnectionAddress() const
```

AST · строки 20–20

```
20 Возвращает CachedConnectionAddress
```

<a id="sym-77829"></a>

## FLiveLinkHubMessageBusSource::SetControlChannel

Plugins/Animation/LiveLinkHub/Source/LiveLinkHubMessaging/Private/LiveLinkHubMessageBusSource.h, строка 22 · function

```
void FLiveLinkHubMessageBusSource::SetControlChannel(TSharedPtr<FLiveLinkHubControlChannel> InControlChannel)
```

AST · строки 22–22

```
22 Записывает в ControlChannel значение MoveTemp(InControlChannel)
```

<a id="sym-77830"></a>

## FLiveLinkHubMessageBusSource::ReceiveClient

Plugins/Animation/LiveLinkHub/Source/LiveLinkHubMessaging/Private/LiveLinkHubMessageBusSource.h, строка 26 · prototype

```
void FLiveLinkHubMessageBusSource::ReceiveClient(ILiveLinkClient * InClient,FGuid InSourceGuid)
```

[Разбор связанной реализации](symbols-0078.md#sym-77821)

Комментарий исходника

```
~ Begin FLiveLinkMessageBusSource interface
```

<a id="sym-77831"></a>

## FLiveLinkHubMessageBusSource::InitializeAndPushStaticData_AnyThread

Plugins/Animation/LiveLinkHub/Source/LiveLinkHubMessaging/Private/LiveLinkHubMessageBusSource.h, строка 27 · prototype

```
void FLiveLinkHubMessageBusSource::InitializeAndPushStaticData_AnyThread(FName SubjectName,TSubclassOf<ULiveLinkRole> SubjectRole,const FLiveLinkSubjectKey & SubjectKey,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context,UScriptStruct * MessageTypeInfo)
```

[Разбор связанной реализации](symbols-0078.md#sym-77825)

<a id="sym-77832"></a>

## FLiveLinkHubMessageBusSource::GetDeadSourceTimeout

Plugins/Animation/LiveLinkHub/Source/LiveLinkHubMessaging/Private/LiveLinkHubMessageBusSource.h, строка 28 · prototype

```
double FLiveLinkHubMessageBusSource::GetDeadSourceTimeout() const
```

[Разбор связанной реализации](symbols-0078.md#sym-77819)

<a id="sym-77833"></a>

## FLiveLinkHubMessageBusSource::GetSettingsClass

Plugins/Animation/LiveLinkHub/Source/LiveLinkHubMessaging/Private/LiveLinkHubMessageBusSource.h, строка 29 · function

```
TSubclassOf<ULiveLinkSourceSettings> FLiveLinkHubMessageBusSource::GetSettingsClass() const
```

Возвращает результат ULiveLinkHubMessageBusSourceSettings::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–29

```
29 Возвращает ULiveLinkHubMessageBusSourceSettings::StaticClass()
```

<a id="sym-77834"></a>

## FLiveLinkHubMessageBusSource::RequestSourceShutdown

Plugins/Animation/LiveLinkHub/Source/LiveLinkHubMessaging/Private/LiveLinkHubMessageBusSource.h, строка 30 · prototype

```
bool FLiveLinkHubMessageBusSource::RequestSourceShutdown()
```

[Разбор связанной реализации](symbols-0078.md#sym-77820)

<a id="sym-77835"></a>

## FLiveLinkHubMessageBusSource::InitializeMessageEndpoint

Plugins/Animation/LiveLinkHub/Source/LiveLinkHubMessaging/Private/LiveLinkHubMessageBusSource.h, строка 32 · prototype

```
void FLiveLinkHubMessageBusSource::InitializeMessageEndpoint(FMessageEndpointBuilder & EndpointBuilder)
```

[Разбор связанной реализации](symbols-0078.md#sym-77822)

Комментарий исходника

```
This lets child classes the opportunity to add custom message handlers to the endpoint builder
```

<a id="sym-77836"></a>

## FLiveLinkHubMessageBusSource::PostInitializeMessageEndpoint

Plugins/Animation/LiveLinkHub/Source/LiveLinkHubMessaging/Private/LiveLinkHubMessageBusSource.h, строка 33 · prototype

```
void FLiveLinkHubMessageBusSource::PostInitializeMessageEndpoint(const TSharedPtr<FMessageEndpoint> & Endpoint)
```

[Разбор связанной реализации](symbols-0078.md#sym-77823)

<a id="sym-77837"></a>

## FLiveLinkHubMessageBusSource::SendConnectMessage

Plugins/Animation/LiveLinkHub/Source/LiveLinkHubMessaging/Private/LiveLinkHubMessageBusSource.h, строка 37 · prototype

```
void FLiveLinkHubMessageBusSource::SendConnectMessage()
```

[Разбор связанной реализации](symbols-0078.md#sym-77824)

Комментарий исходника

```
Send connect message to the provider and start the heartbeat emitter
```

<a id="sym-77838"></a>

## ULiveLinkHubMessageBusSourceFactory::GetSourceDisplayName

Plugins/Animation/LiveLinkHub/Source/LiveLinkHubMessaging/Private/LiveLinkHubMessageBusSourceFactory.cpp, строка 18 · function

```
FText ULiveLinkHubMessageBusSourceFactory::GetSourceDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "SourceDisplayName", "Live Link Hub". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–21

```
20 Возвращает LOCTEXT("SourceDisplayName", "Live Link Hub")
```

<a id="sym-77839"></a>

## ULiveLinkHubMessageBusSourceFactory::GetSourceTooltip

Plugins/Animation/LiveLinkHub/Source/LiveLinkHubMessaging/Private/LiveLinkHubMessageBusSourceFactory.cpp, строка 23 · function

```
FText ULiveLinkHubMessageBusSourceFactory::GetSourceTooltip() const
```

Возвращает результат LOCTEXT с аргументами "SourceTooltip", "Creates a connection to a Live Link Hub instance.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–26

```
25 Возвращает LOCTEXT("SourceTooltip", "Creates a connection to a Live Link Hub instance.")
```

<a id="sym-77840"></a>

## ULiveLinkHubMessageBusSourceFactory::BuildCreationPanel

Plugins/Animation/LiveLinkHub/Source/LiveLinkHubMessaging/Private/LiveLinkHubMessageBusSourceFactory.cpp, строка 28 · function

```
TSharedPtr<SWidget> ULiveLinkHubMessageBusSourceFactory::BuildCreationPanel(FOnLiveLinkSourceCreated InOnLiveLinkSourceCreated) const
```

AST · строки 28–33

```
30 Возвращает SNew(SLiveLinkMessageBusSourceFactory) .OnSourceSelected(FOnLiveLinkMessageBusSourceSelected::CreateUObject(this, &ULiveLinkHubMessageBusSourceFactory::OnSourceSelected, InOnLiveLinkSourceCreated)) .FactoryClass(GetClass())
```

<a id="sym-77841"></a>

## ULiveLinkHubMessageBusSourceFactory::MakeSource

Plugins/Animation/LiveLinkHub/Source/LiveLinkHubMessaging/Private/LiveLinkHubMessageBusSourceFactory.cpp, строка 35 · function

```
TSharedPtr<FLiveLinkMessageBusSource> ULiveLinkHubMessageBusSourceFactory::MakeSource(const FText & Name,const FText & MachineName,const FMessageAddress & Address,double TimeOffset) const
```

AST · строки 35–42

```
40 Объявляет — ILiveLinkHubMessagingModule& Module = FModuleManager::Get().GetModuleChecked<ILiveLinkHubMessagingModule>("LiveLinkHubMessaging");
41 Возвращает MakeShared<FLiveLinkHubMessageBusSource>(Name, MachineName, Address, TimeOffset)
```

<a id="sym-77842"></a>

## ULiveLinkHubMessageBusSourceFactory::IsEnabled

Plugins/Animation/LiveLinkHub/Source/LiveLinkHubMessaging/Private/LiveLinkHubMessageBusSourceFactory.cpp, строка 44 · function

```
bool ULiveLinkHubMessageBusSourceFactory::IsEnabled() const
```

AST · строки 44–48

```
46 Объявляет — ILiveLinkHubMessagingModule& Module = FModuleManager::Get().GetModuleChecked<ILiveLinkHubMessagingModule>("LiveLinkHubMessaging");
47 Возвращает Module.GetHostTopologyMode() == ELiveLinkTopologyMode::Hub || Module.GetHostTopologyMode() == ELiveLinkTopologyMode::UnrealClient
```

<a id="sym-77843"></a>

## ULiveLinkHubMessageBusSourceFactory::GetSourceDisplayName

Plugins/Animation/LiveLinkHub/Source/LiveLinkHubMessaging/Private/LiveLinkHubMessageBusSourceFactory.h, строка 21 · prototype

```
UE_API FText ULiveLinkHubMessageBusSourceFactory::GetSourceDisplayName() const
```

[Разбор связанной реализации](symbols-0078.md#sym-77838)

Комментарий исходника

```
~ Begin ULiveLinkSourceFactory interface
```

<a id="sym-77844"></a>

## ULiveLinkHubMessageBusSourceFactory::GetSourceTooltip

Plugins/Animation/LiveLinkHub/Source/LiveLinkHubMessaging/Private/LiveLinkHubMessageBusSourceFactory.h, строка 22 · prototype

```
UE_API FText ULiveLinkHubMessageBusSourceFactory::GetSourceTooltip() const
```

[Разбор связанной реализации](symbols-0078.md#sym-77839)

<a id="sym-77845"></a>

## ULiveLinkHubMessageBusSourceFactory::BuildCreationPanel

Plugins/Animation/LiveLinkHub/Source/LiveLinkHubMessaging/Private/LiveLinkHubMessageBusSourceFactory.h, строка 23 · prototype

```
UE_API TSharedPtr<SWidget> ULiveLinkHubMessageBusSourceFactory::BuildCreationPanel(FOnLiveLinkSourceCreated OnLiveLinkSourceCreated) const
```

[Разбор связанной реализации](symbols-0078.md#sym-77840)

<a id="sym-77846"></a>

## ULiveLinkHubMessageBusSourceFactory::IsEnabled

Plugins/Animation/LiveLinkHub/Source/LiveLinkHubMessaging/Private/LiveLinkHubMessageBusSourceFactory.h, строка 24 · prototype

```
UE_API bool ULiveLinkHubMessageBusSourceFactory::IsEnabled() const
```

[Разбор связанной реализации](symbols-0078.md#sym-77842)

<a id="sym-77847"></a>

## ULiveLinkHubMessageBusSourceFactory::MakeSource

Plugins/Animation/LiveLinkHub/Source/LiveLinkHubMessaging/Private/LiveLinkHubMessageBusSourceFactory.h, строка 29 · prototype

```
UE_API TSharedPtr<class FLiveLinkMessageBusSource> ULiveLinkHubMessageBusSourceFactory::MakeSource(const FText & Name,const FText & MachineName,const FMessageAddress & Address,double TimeOffset) const
```

[Разбор связанной реализации](symbols-0078.md#sym-77841)

Комментарий исходника

```
~ ULiveLinkMessageBusSourceFactory interface
```

<a id="sym-77848"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Animation/LiveLinkHub/Source/LiveLinkHubMessaging/Private/LiveLinkHubMessages.cpp, строка 26 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogLiveLinkHubMessages,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-77849"></a>

## UE::LiveLinkHubMessages::Private::FindSubjectKey

Plugins/Animation/LiveLinkHub/Source/LiveLinkHubMessaging/Private/LiveLinkHubMessages.cpp, строка 31 · function

```
TOptional<FLiveLinkSubjectKey> UE::LiveLinkHubMessages::Private::FindSubjectKey(ILiveLinkClient * LiveLinkClient,FName SubjectName)
```

AST · строки 31–43

```
33 Объявляет — TArray<FLiveLinkSubjectKey> Subjects = LiveLinkClient->GetSubjects(true, true);
35 Перебор — for (const FLiveLinkSubjectKey& Key : Subjects)
37   Если (Key.SubjectName == SubjectName)
39     Возвращает Key
42 Возвращает {}
```

<a id="sym-77850"></a>

## FLiveLinkHubCustomTimeStepSettings::AssignCustomTimeStepToEngine

Plugins/Animation/LiveLinkHub/Source/LiveLinkHubMessaging/Private/LiveLinkHubMessages.cpp, строка 46 · function

```
void FLiveLinkHubCustomTimeStepSettings::AssignCustomTimeStepToEngine() const
```

AST · строки 46–109

```
48 Объявляет — IModularFeatures& ModularFeatures = IModularFeatures::Get();
49 Если (!ModularFeatures.IsModularFeatureAvailable(ILiveLinkClient::ModularFeatureName))
51   Завершает вызов без значения
54 Если (GEngine == nullptr)
56   Завершает вызов без значения
59 Если (bResetCustomTimeStep)
61   Объявляет — UEngineCustomTimeStep* CurrentCustomTimeStep = GEngine->GetCustomTimeStep();
65   Если (Cast<ULiveLinkHubCustomTimeStep>(CurrentCustomTimeStep) || Cast<ULiveLinkHubTimecodeCustomTimeStep>(CurrentCustomTimeStep))
67     Вызывает UE_LOGF(LogLiveLinkHubMessages, Display, "CustomTimeStep reset event")
69     Вызывает GEngine->Exec(GEngine->GetCurrentPlayWorld(nullptr), TEXT("CustomTimeStep.reset"))
71   Завершает вызов без значения
74 Если (Kind == ELiveLinkHubCustomTimeStepKind::Timecode)
76   Вызывает UE_LOGF(LogLiveLinkHubMessages, Display, "CustomTimeStep change event (Timecode) - MaxDeltaTime %f", MaxDeltaTime)
78   Объявляет — ULiveLinkHubTimecodeCustomTimeStep* NewCustomTimeStep = NewObject<ULiveLinkHubTimecodeCustomTimeStep>(GEngine, ULiveLinkHubTimecodeCustomTimeStep::StaticClass());
79   Записывает в NewCustomTimeStep->bErrorIfFrameAreNotConsecutive значение bErrorIfFrameAreNotConsecutive
80   Записывает в NewCustomTimeStep->bErrorIfTimecodeProviderChanged значение bErrorIfTimecodeProviderChanged
81   Записывает в NewCustomTimeStep->bIgnoreSubframes значение bIgnoreSubframes
82   Записывает в NewCustomTimeStep->MaxDeltaTime значение MaxDeltaTime
84   Вызывает GEngine->SetCustomTimeStep(NewCustomTimeStep)
85   Завершает вызов без значения
88 Вызывает UE_LOGF(LogLiveLinkHubMessages, Display, "CustomTimeStep change event (LiveLink) %ls - %ls", *SubjectName.ToString(), *CustomTimeStepRate.ToPrettyText().ToString())
90 Объявляет — ILiveLinkClient* LiveLinkClient = &ModularFeatures.GetModularFeature<ILiveLinkClient>(ILiveLinkClient::ModularFeatureName);
92 Объявляет — ULiveLinkHubCustomTimeStep* NewCustomTimeStep = NewObject<ULiveLinkHubCustomTimeStep>(GEngine, ULiveLinkHubCustomTimeStep::StaticClass());
93 Записывает в NewCustomTimeStep->LiveLinkDataRate значение CustomTimeStepRate
94 Записывает в NewCustomTimeStep->bLockStepMode значение bLockStepMode
95 Записывает в NewCustomTimeStep->FrameRateDivider значение FrameRateDivider
97 Если (TOptional<FLiveLinkSubjectKey> Target = UE::LiveLinkHubMessages::Private::FindSubjectKey(LiveLinkClient, SubjectName))
99   Записывает в NewCustomTimeStep->SubjectKey значение *Target
101 Иначе
104   Записывает в NewCustomTimeStep->SubjectKey значение FLiveLinkSubjectKey{FGuid(), SubjectName}
108 Вызывает GEngine->SetCustomTimeStep(NewCustomTimeStep)
```

<a id="sym-77851"></a>

## FLiveLinkHubTimecodeSettings::AssignTimecodeSettingsAsProviderToEngine

Plugins/Animation/LiveLinkHub/Source/LiveLinkHubMessaging/Private/LiveLinkHubMessages.cpp, строка 111 · function

```
void FLiveLinkHubTimecodeSettings::AssignTimecodeSettingsAsProviderToEngine() const
```

AST · строки 111–164

```
113 Объявляет — IModularFeatures& ModularFeatures = IModularFeatures::Get();
114 Если (!ModularFeatures.IsModularFeatureAvailable(ILiveLinkClient::ModularFeatureName) || GEngine == nullptr)
116   Завершает вызов без значения
119 Объявляет — ILiveLinkClient* LiveLinkClient = &ModularFeatures.GetModularFeature<ILiveLinkClient>(ILiveLinkClient::ModularFeatureName);
121 Вызывает UE_LOGF(LogLiveLinkHubMessages, Display, "Time code change event %ls - %ls", *UEnum::GetValueAsName(Source).ToString(), *SubjectName.ToString())
122 Если (Source == ELiveLinkHubTimecodeSource::SystemTimeEditor)
125   Объявляет — FName ObjectName = MakeUniqueObjectName(GEngine, USystemTimeTimecodeProvider::StaticClass(), "LiveLinkHubSystemTimecodeProvider");
126   Объявляет — USystemTimeTimecodeProvider* NewTimecodeProvider = NewObject<USystemTimeTimecodeProvider>(GEngine, ObjectName);
127   Записывает в NewTimecodeProvider->FrameRate значение DesiredFrameRate
128   Записывает в NewTimecodeProvider->FrameDelay значение FrameDelay
129   Вызывает GEngine->SetTimecodeProvider(NewTimecodeProvider)
130   Вызывает UE_LOGF(LogLiveLinkHubMessages, Display, "System Time Timecode provider set.")
132 Иначе
132   Если (Source == ELiveLinkHubTimecodeSource::UseSubjectName)
134     Объявляет — TOptional<FLiveLinkSubjectKey> Target = UE::LiveLinkHubMessages::Private::FindSubjectKey(LiveLinkClient, SubjectName);
136     Объявляет — FName ObjectName = MakeUniqueObjectName(GEngine, ULiveLinkTimecodeProvider::StaticClass(), "DefaultLiveLinkTimecodeProvider");
137     Объявляет — ULiveLinkTimecodeProvider* LiveLinkProvider = NewObject<ULiveLinkTimecodeProvider>(GEngine, ObjectName);
139     Если (Target)
141       Вызывает LiveLinkProvider->SetTargetSubjectKey(*Target)
142       Записывает в LiveLinkProvider->OverrideFrameRate значение DesiredFrameRate
144     Иначе
147       Вызывает LiveLinkProvider->SetTargetSubjectKey(FLiveLinkSubjectKey{ FGuid{}, SubjectName })
148       Вызывает UE_LOGF(LogLiveLinkHubMessages, Warning, "Assigned Timecode provider with invalid subject %ls.", *SubjectName.ToString())
151     Записывает в LiveLinkProvider->OverrideFrameRate значение DesiredFrameRate
152     Записывает в LiveLinkProvider->bOverrideFrameRate значение true
153     Записывает в LiveLinkProvider->FrameDelay значение FrameDelay
154     Записывает в LiveLinkProvider->BufferSize значение BufferSize
155     Записывает в LiveLinkProvider->Evaluation значение OverrideEvaluationType ? *OverrideEvaluationType : EvaluationType
156     Вызывает GEngine->SetTimecodeProvider(LiveLinkProvider)
157     Вызывает UE_LOGF(LogLiveLinkHubMessages, Display, "Live Link Timecode provider assigned to %ls at %ls", *SubjectName.ToString(), *DesiredFrameRate.ToPrettyText().ToString())
159   Иначе
162     Вызывает GEngine->Exec( GEngine->GetCurrentPlayWorld(nullptr), TEXT( "TimecodeProvider.reset" ) )
```

<a id="sym-77852"></a>

## FLiveLinkHubTimecodeSettings::FromTimecodeProvider

Plugins/Animation/LiveLinkHub/Source/LiveLinkHubMessaging/Private/LiveLinkHubMessages.cpp, строка 166 · function

```
FLiveLinkHubTimecodeSettings FLiveLinkHubTimecodeSettings::FromTimecodeProvider(const UTimecodeProvider * InTimecodeProvider)
```

AST · строки 166–203

```
168 Объявляет — FLiveLinkHubTimecodeSettings Settings;
170 Если (!InTimecodeProvider)
172   Записывает в Settings.Source значение ELiveLinkHubTimecodeSource::NotDefined
173   Возвращает Settings
176 Если (const ULiveLinkTimecodeProvider* LiveLinkProvider = Cast<ULiveLinkTimecodeProvider>(InTimecodeProvider))
178   Записывает в Settings.Source значение ELiveLinkHubTimecodeSource::UseSubjectName
179   Записывает в Settings.SubjectName значение LiveLinkProvider->SubjectKey.SubjectName
180   Записывает в Settings.DesiredFrameRate значение LiveLinkProvider->GetQualifiedFrameTime().Rate
182   Если (LiveLinkProvider->bOverrideFrameRate)
184     Записывает в Settings.DesiredFrameRate значение LiveLinkProvider->OverrideFrameRate
186   Записывает в Settings.FrameDelay значение LiveLinkProvider->FrameDelay
187   Записывает в Settings.BufferSize значение LiveLinkProvider->BufferSize
188   Записывает в Settings.EvaluationType значение LiveLinkProvider->Evaluation
189   Возвращает Settings
192 Если (const USystemTimeTimecodeProvider* SystemTimeProvider = Cast<USystemTimeTimecodeProvider>(InTimecodeProvider))
194   Записывает в Settings.Source значение ELiveLinkHubTimecodeSource::SystemTimeEditor
195   Записывает в Settings.DesiredFrameRate значение SystemTimeProvider->FrameRate
196   Записывает в Settings.FrameDelay значение SystemTimeProvider->FrameDelay
197   Возвращает Settings
200 Вызывает UE_LOGF(LogLiveLinkHubMessages, Warning, "Unsupported timecode provider type '%ls' for LiveLinkHub broadcast. Falling back to NotDefined.", *InTimecodeProvider->GetClass()->GetName())
201 Записывает в Settings.Source значение ELiveLinkHubTimecodeSource::NotDefined
202 Возвращает Settings
```

<a id="sym-77853"></a>

## FLiveLinkHubCustomTimeStepSettings::FromCustomTimeStep

Plugins/Animation/LiveLinkHub/Source/LiveLinkHubMessaging/Private/LiveLinkHubMessages.cpp, строка 205 · function

```
FLiveLinkHubCustomTimeStepSettings FLiveLinkHubCustomTimeStepSettings::FromCustomTimeStep(const UEngineCustomTimeStep * InCustomTimeStep)
```

AST · строки 205–242

```
207 Объявляет — FLiveLinkHubCustomTimeStepSettings Settings;
209 Если (!InCustomTimeStep)
211   Записывает в Settings.Kind значение ELiveLinkHubCustomTimeStepKind::Reset
212   Записывает в Settings.bResetCustomTimeStep значение true
213   Возвращает Settings
216 Если (const ULiveLinkCustomTimeStep* LiveLinkTimeStep = Cast<ULiveLinkCustomTimeStep>(InCustomTimeStep))
218   Записывает в Settings.Kind значение ELiveLinkHubCustomTimeStepKind::LiveLink
219   Записывает в Settings.bResetCustomTimeStep значение false
220   Записывает в Settings.SubjectName значение LiveLinkTimeStep->SubjectKey.SubjectName
221   Записывает в Settings.CustomTimeStepRate значение LiveLinkTimeStep->LiveLinkDataRate
222   Записывает в Settings.bLockStepMode значение LiveLinkTimeStep->bLockStepMode
223   Записывает в Settings.FrameRateDivider значение LiveLinkTimeStep->FrameRateDivider
224   Возвращает Settings
227 Если (const UTimecodeCustomTimeStep* TimecodeTimeStep = Cast<UTimecodeCustomTimeStep>(InCustomTimeStep))
229   Записывает в Settings.Kind значение ELiveLinkHubCustomTimeStepKind::Timecode
230   Записывает в Settings.bResetCustomTimeStep значение false
231   Записывает в Settings.bErrorIfFrameAreNotConsecutive значение TimecodeTimeStep->bErrorIfFrameAreNotConsecutive
232   Записывает в Settings.bErrorIfTimecodeProviderChanged значение TimecodeTimeStep->bErrorIfTimecodeProviderChanged
233   Записывает в Settings.bIgnoreSubframes значение TimecodeTimeStep->bIgnoreSubframes
234   Записывает в Settings.MaxDeltaTime значение TimecodeTimeStep->MaxDeltaTime
235   Возвращает Settings
238 Вызывает UE_LOGF(LogLiveLinkHubMessages, Warning, "Unsupported custom time step type '%ls' for LiveLinkHub broadcast. Falling back to reset.", *InCustomTimeStep->GetClass()->GetName())
239 Записывает в Settings.Kind значение ELiveLinkHubCustomTimeStepKind::Reset
240 Записывает в Settings.bResetCustomTimeStep значение true
241 Возвращает Settings
```

<a id="sym-77854"></a>

## DEFINE_LOG_CATEGORY

Plugins/Animation/LiveLinkHub/Source/LiveLinkHubMessaging/Private/LiveLinkHubMessagingModule.cpp, строка 25 · prototype

```
DEFINE_LOG_CATEGORY(LogLiveLinkHubMessaging)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-77855"></a>

## Internal::TOverloaded

Plugins/Animation/LiveLinkHub/Source/LiveLinkHubMessaging/Private/LiveLinkHubMessagingModule.cpp, строка 38 · prototype

```
Internal::TOverloaded(Ts...)
```

Реализация для этой записи пока не установлена.

<a id="sym-77856"></a>

## FLiveLinkHubMessagingModule::StartupModule

Plugins/Animation/LiveLinkHub/Source/LiveLinkHubMessaging/Private/LiveLinkHubMessagingModule.cpp, строка 41 · function

```
void FLiveLinkHubMessagingModule::StartupModule()
```

AST · строки 41–65

```
43 Объявляет — const bool bIsLiveLinkHubHost = GConfig->GetBoolOrDefault( TEXT("LiveLink"), TEXT("bCreateLiveLinkHubInstance"), false, GEngineIni);
46 Записывает в InstanceInfo.TopologyMode значение bIsLiveLinkHubHost ? ELiveLinkTopologyMode::Hub : ELiveLinkTopologyMode::UnrealClient
48 Ветка препроцессора — #if WITH_LIVELINK_DISCOVERY_MANAGER_THREAD
50   Записывает в ConnectionManager значение MakePimpl<FLiveLinkHubConnectionManager>(InstanceInfo.TopologyMode, FLiveLinkHubConnectionManager::FOnGetTopologyMode::CreateRaw(this, &FLiveLinkHubMessagingModule::GetHostTopologyMode), FLiveLinkHubConnectionManager::FOnGetInstanceId::CreateRaw(this, &FLiveLinkHubMessagingModule::GetInstanceId), FLiveLinkHubConnectionManager::FOnDiscoveryRequest::CreateRaw(this, &FLiveLinkHubMessagingModule::OnDiscoveryRequest) )
56   Записывает в ControlChannel значение MakeShared<FLiveLinkHubControlChannel>(FLiveLinkHubControlChannel::EChannelMode::Global)
57   Вызывает ControlChannel->OnAuxRequest.BindRaw(this, &FLiveLinkHubMessagingModule::OnAuxRequest)
58   Вызывает FCoreDelegates::GetOnPostEngineInit().AddLambda([this]() { ControlChannel->Initialize(); })
62 Вызывает RegisterSettings()
64 Записывает в SourceFilterDelegate значение ILiveLinkModule::Get().RegisterMessageBusSourceFilter(FOnLiveLinkShouldDisplaySource::CreateRaw(this, &FLiveLinkHubMessagingModule::OnFilterMessageBusSource))
```

<a id="sym-77857"></a>

## FLiveLinkHubMessagingModule::StartupModule::__anondb7794370102

Plugins/Animation/LiveLinkHub/Source/LiveLinkHubMessaging/Private/LiveLinkHubMessagingModule.cpp, строка 58 · function

```
FLiveLinkHubMessagingModule::StartupModule::__anondb7794370102()
```

Лямбда AST · строки 58–58

```
58 Захват лямбды — [this]
58 Вызывает ControlChannel->Initialize()
```

<a id="sym-77858"></a>

## FLiveLinkHubMessagingModule::ShutdownModule

Plugins/Animation/LiveLinkHub/Source/LiveLinkHubMessaging/Private/LiveLinkHubMessagingModule.cpp, строка 67 · function

```
void FLiveLinkHubMessagingModule::ShutdownModule()
```

AST · строки 67–81

```
69 Если (ILiveLinkModule* LiveLinkModule = FModuleManager::Get().GetModulePtr<ILiveLinkModule>("LiveLink"))
71   Вызывает LiveLinkModule->UnregisterMessageBusSourceFilter(SourceFilterDelegate)
74 Вызывает UnregisterSettings()
76 Ветка препроцессора — #if WITH_LIVELINK_DISCOVERY_MANAGER_THREAD
77   Вызывает ControlChannel->OnAuxRequest.Unbind()
78   Вызывает ControlChannel.Reset()
79   Вызывает ConnectionManager.Reset()
```

<a id="sym-77859"></a>

## FLiveLinkHubMessagingModule::SetHostTopologyMode

Plugins/Animation/LiveLinkHub/Source/LiveLinkHubMessaging/Private/LiveLinkHubMessagingModule.cpp, строка 83 · function

```
void FLiveLinkHubMessagingModule::SetHostTopologyMode(ELiveLinkTopologyMode InMode)
```

AST · строки 83–87

```
85 Объявляет — FScopeLock Lock(&InstanceInfoLock);
86 Записывает в InstanceInfo.TopologyMode значение InMode
```

<a id="sym-77860"></a>

## FLiveLinkHubMessagingModule::GetInstanceId

Plugins/Animation/LiveLinkHub/Source/LiveLinkHubMessaging/Private/LiveLinkHubMessagingModule.cpp, строка 89 · function

```
FLiveLinkHubInstanceId FLiveLinkHubMessagingModule::GetInstanceId() const
```

AST · строки 89–93

```
91 Объявляет — FScopeLock Lock(&InstanceInfoLock);
92 Возвращает InstanceInfo.Id
```

<a id="sym-77861"></a>

## FLiveLinkHubMessagingModule::OnDiscoveryRequest

Plugins/Animation/LiveLinkHub/Source/LiveLinkHubMessaging/Private/LiveLinkHubMessagingModule.cpp, строка 95 · function

```
void FLiveLinkHubMessagingModule::OnDiscoveryRequest(const FMessageAddress & RemoteAddress) const
```

AST · строки 95–103

```
99 Если (ControlChannel)
101   Вызывает ControlChannel->SendBeacon(RemoteAddress)
```

<a id="sym-77862"></a>

## FLiveLinkHubMessagingModule::SetInstanceId

Plugins/Animation/LiveLinkHub/Source/LiveLinkHubMessaging/Private/LiveLinkHubMessagingModule.cpp, строка 105 · function

```
void FLiveLinkHubMessagingModule::SetInstanceId(const FLiveLinkHubInstanceId & Id)
```

AST · строки 105–109

```
107 Объявляет — FScopeLock Lock(&InstanceInfoLock);
108 Записывает в InstanceInfo.Id значение Id
```

<a id="sym-77863"></a>

## FLiveLinkHubMessagingModule::GetHostTopologyMode

Plugins/Animation/LiveLinkHub/Source/LiveLinkHubMessaging/Private/LiveLinkHubMessagingModule.cpp, строка 111 · function

```
ELiveLinkTopologyMode FLiveLinkHubMessagingModule::GetHostTopologyMode() const
```

AST · строки 111–115

```
113 Объявляет — FScopeLock Lock(&InstanceInfoLock);
114 Возвращает InstanceInfo.TopologyMode
```

<a id="sym-77864"></a>

## FLiveLinkHubMessagingModule::RegisterAuxChannelRequestHandler

Plugins/Animation/LiveLinkHub/Source/LiveLinkHubMessaging/Private/LiveLinkHubMessagingModule.cpp, строка 118 · function

```
bool FLiveLinkHubMessagingModule::RegisterAuxChannelRequestHandler(UScriptStruct * InRequestTypeStruct,FAuxChannelRequestHandlerFunc && InHandlerFunc)
```

AST · строки 118–141

```
120 Если (!ensure(InRequestTypeStruct))
122   Вызывает UE_LOGFMT(LogLiveLinkHubMessaging, Error, "Attempted to register handler for null request type")
123   Возвращает false
126 Если (!ensure(InRequestTypeStruct != FLiveLinkHubAuxChannelRequestMessage::StaticStruct()))
128   Вызывает UE_LOGFMT(LogLiveLinkHubMessaging, Error, "Attempted to register handler for base request type")
129   Возвращает false
132 Если (!ensure(!AuxChannelRequestHandlers.Find(InRequestTypeStruct)))
134   Вызывает UE_LOGFMT(LogLiveLinkHubMessaging, Error, "Handler already exists for request type {RequestTypeName}", InRequestTypeStruct->GetName())
135   Возвращает false
138 Вызывает AuxChannelRequestHandlers.Add(InRequestTypeStruct, MoveTemp(InHandlerFunc))
140 Возвращает true
```

<a id="sym-77865"></a>

## FLiveLinkHubMessagingModule::UnregisterAuxChannelRequestHandler

Plugins/Animation/LiveLinkHub/Source/LiveLinkHubMessaging/Private/LiveLinkHubMessagingModule.cpp, строка 144 · function

```
bool FLiveLinkHubMessagingModule::UnregisterAuxChannelRequestHandler(UScriptStruct * InRequestTypeStruct)
```

AST · строки 144–153

```
146 Если (!ensure(InRequestTypeStruct))
148   Вызывает UE_LOGFMT(LogLiveLinkHubMessaging, Error, "Attempted to unregister null request type")
149   Возвращает false
152 Возвращает AuxChannelRequestHandlers.Remove(InRequestTypeStruct) != 0
```

<a id="sym-77866"></a>

## FLiveLinkHubMessagingModule::OnFilterMessageBusSource

Plugins/Animation/LiveLinkHub/Source/LiveLinkHubMessaging/Private/LiveLinkHubMessagingModule.cpp, строка 156 · function

```
bool FLiveLinkHubMessagingModule::OnFilterMessageBusSource(UClass * FactoryClass,TSharedPtr<struct FProviderPollResult,ESPMode::ThreadSafe> PollResult)
```

AST · строки 156–170

```
159 Объявляет — bool bValidTopologyMode = false;
160 Если (FactoryClass == ULiveLinkHubMessageBusSourceFactory::StaticClass())
162   Записывает в bValidTopologyMode значение LiveLinkHubConnectionManager::GetPollResultTopologyMode(PollResult) == ELiveLinkTopologyMode::Hub || LiveLinkHubConnectionManager::GetPollResultTopologyMode(PollResult) == ELiveLinkTopologyMode::Spoke
164 Иначе
164   Если (FactoryClass == ULiveLinkMessageBusSourceFactory::StaticClass())
166     Записывает в bValidTopologyMode значение LiveLinkHubConnectionManager::GetPollResultTopologyMode(PollResult) != ELiveLinkTopologyMode::Hub
169 Возвращает bValidTopologyMode && LiveLinkHubConnectionManager::ShouldAcceptConnectionFrom(InstanceInfo.TopologyMode, PollResult, InstanceInfo.Id)
```

<a id="sym-77867"></a>

## FLiveLinkHubMessagingModule::GetControlChannel

Plugins/Animation/LiveLinkHub/Source/LiveLinkHubMessaging/Private/LiveLinkHubMessagingModule.cpp, строка 172 · function

```
TSharedPtr<FLiveLinkHubControlChannel> FLiveLinkHubMessagingModule::GetControlChannel()
```

AST · строки 172–175

```
174 Возвращает ControlChannel
```

<a id="sym-77868"></a>

## FLiveLinkHubMessagingModule::OnAuxRequest

Plugins/Animation/LiveLinkHub/Source/LiveLinkHubMessaging/Private/LiveLinkHubMessagingModule.cpp, строка 177 · function

```
bool FLiveLinkHubMessagingModule::OnAuxRequest(const FLiveLinkHubAuxChannelRequestMessage & InMessage,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & InContext)
```

AST · строки 177–193

```
182 Объявляет — const UScriptStruct* MessageTypeInfo = InContext->GetMessageTypeInfo().Get();
183 Если (FAuxChannelRequestHandlerFunc* Handler = AuxChannelRequestHandlers.Find(MessageTypeInfo))
185   Вызывает (*Handler)(InMessage, InContext)
186   Возвращает true
188 Иначе
191   Возвращает false
```

<a id="sym-77869"></a>

## FLiveLinkHubMessagingModule::RegisterSettings

Plugins/Animation/LiveLinkHub/Source/LiveLinkHubMessaging/Private/LiveLinkHubMessagingModule.cpp, строка 196 · function

```
void FLiveLinkHubMessagingModule::RegisterSettings()
```

AST · строки 196–212

```
198 Ветка препроцессора — #if WITH_EDITOR
200   Если (GConfig->GetBoolOrDefault(TEXT("LiveLink"), TEXT("bCreateLiveLinkHubInstance"), false, GEngineIni))
202     Если (ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings"))
204       Вызывает SettingsModule->RegisterSettings("Project", "Application", "Messaging", LOCTEXT("LiveLinkSettingsName", "Messaging"), LOCTEXT("LiveLinkDescription", "Configure Live Link Hub Messaging"), GetMutableDefault<ULiveLinkHubMessagingSettings>() )
```

<a id="sym-77870"></a>

## FLiveLinkHubMessagingModule::UnregisterSettings

Plugins/Animation/LiveLinkHub/Source/LiveLinkHubMessaging/Private/LiveLinkHubMessagingModule.cpp, строка 214 · function

```
void FLiveLinkHubMessagingModule::UnregisterSettings()
```

AST · строки 214–225

```
216 Ветка препроцессора — #if WITH_EDITOR
217   Если (GConfig->GetBoolOrDefault(TEXT("LiveLink"), TEXT("bCreateLiveLinkHubInstance"), false, GEngineIni))
219     Если (ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings"))
221       Вызывает SettingsModule->UnregisterSettings("Project", "Application", "Timing & Sync")
```

<a id="sym-77871"></a>

## FLiveLinkHubInstanceId::FLiveLinkHubInstanceId

Plugins/Animation/LiveLinkHub/Source/LiveLinkHubMessaging/Private/LiveLinkHubMessagingModule.cpp, строка 227 · function

```
FLiveLinkHubInstanceId::FLiveLinkHubInstanceId(FGuid Guid)
```

AST · строки 227–230

```
229 Вызывает Id.Set<FGuid>(Guid)
```

<a id="sym-77872"></a>

## FLiveLinkHubInstanceId::FLiveLinkHubInstanceId

Plugins/Animation/LiveLinkHub/Source/LiveLinkHubMessaging/Private/LiveLinkHubMessagingModule.cpp, строка 232 · function

```
FLiveLinkHubInstanceId::FLiveLinkHubInstanceId(FStringView NamedId)
```

AST · строки 232–235

```
234 Вызывает Id.Emplace<FString>(NamedId)
```

<a id="sym-77873"></a>

## FLiveLinkHubInstanceId::ToString

Plugins/Animation/LiveLinkHub/Source/LiveLinkHubMessaging/Private/LiveLinkHubMessagingModule.cpp, строка 237 · function

```
FString FLiveLinkHubInstanceId::ToString() const
```

AST · строки 237–253

```
239 Объявляет — auto Overload = Internal::TOverloaded{ [](FGuid InGuid) -> FString { TStringBuilder<20> LiveLinkHubName; LiveLinkHubName << TEXT("Live Link Hub") << TEXT(" (") << *InGuid.ToString().Right(4).ToLower() << TEXT(")"); return LiveLinkHubName.ToString(); }, [](const FString& InId) -> FString { return InId; } };
252 Возвращает Visit(Overload, Id)
```

<a id="sym-77874"></a>

## FLiveLinkHubInstanceId::ToString::__anondb7794370202

Plugins/Animation/LiveLinkHub/Source/LiveLinkHubMessaging/Private/LiveLinkHubMessagingModule.cpp, строка 241 · function

```
FString FLiveLinkHubInstanceId::ToString::__anondb7794370202(FGuid InGuid)
```

Лямбда AST · строки 241–245

```
240 Захват лямбды — []
242 Объявляет — TStringBuilder<20> LiveLinkHubName;
243 Операция — LiveLinkHubName << TEXT("Live Link Hub") << TEXT(" (") << *InGuid.ToString().Right(4).ToLower() << TEXT(")")
244 Возвращает LiveLinkHubName.ToString()
```

<a id="sym-77875"></a>

## FLiveLinkHubInstanceId::ToString::__anondb7794370302

Plugins/Animation/LiveLinkHub/Source/LiveLinkHubMessaging/Private/LiveLinkHubMessagingModule.cpp, строка 247 · function

```
FString FLiveLinkHubInstanceId::ToString::__anondb7794370302(const FString& InId)
```

Лямбда AST · строки 247–249

```
246 Захват лямбды — []
248 Возвращает InId
```

<a id="sym-77876"></a>

## IMPLEMENT_MODULE

Plugins/Animation/LiveLinkHub/Source/LiveLinkHubMessaging/Private/LiveLinkHubMessagingModule.cpp, строка 255 · prototype

```
IMPLEMENT_MODULE(FLiveLinkHubMessagingModule,LiveLinkHubMessaging)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-77877"></a>

## FLiveLinkHubMessagingModule::StartupModule

Plugins/Animation/LiveLinkHub/Source/LiveLinkHubMessaging/Private/LiveLinkHubMessagingModule.h, строка 22 · prototype

```
void FLiveLinkHubMessagingModule::StartupModule()
```

[Разбор связанной реализации](symbols-0078.md#sym-77856)

Комментарий исходника

```
~ Begin IModuleInterface
```

<a id="sym-77878"></a>

## FLiveLinkHubMessagingModule::ShutdownModule

Plugins/Animation/LiveLinkHub/Source/LiveLinkHubMessaging/Private/LiveLinkHubMessagingModule.h, строка 24 · prototype

```
void FLiveLinkHubMessagingModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0078.md#sym-77858)

<a id="sym-77879"></a>

## FLiveLinkHubMessagingModule::OnConnectionEstablished

Plugins/Animation/LiveLinkHub/Source/LiveLinkHubMessaging/Private/LiveLinkHubMessagingModule.h, строка 28 · function

```
FOnHubConnectionEstablished & FLiveLinkHubMessagingModule::OnConnectionEstablished()
```

Границы Ctags · строки 28–31

```
30 Возвращает ConnectionEstablishedDelegate
```

<a id="sym-77880"></a>

## FLiveLinkHubMessagingModule::SetHostTopologyMode

Plugins/Animation/LiveLinkHub/Source/LiveLinkHubMessaging/Private/LiveLinkHubMessagingModule.h, строка 33 · prototype

```
void FLiveLinkHubMessagingModule::SetHostTopologyMode(ELiveLinkTopologyMode InMode)
```

[Разбор связанной реализации](symbols-0078.md#sym-77859)

<a id="sym-77881"></a>

## FLiveLinkHubMessagingModule::GetInstanceId

Plugins/Animation/LiveLinkHub/Source/LiveLinkHubMessaging/Private/LiveLinkHubMessagingModule.h, строка 34 · prototype

```
FLiveLinkHubInstanceId FLiveLinkHubMessagingModule::GetInstanceId() const
```

[Разбор связанной реализации](symbols-0078.md#sym-77860)

<a id="sym-77882"></a>

## FLiveLinkHubMessagingModule::SetInstanceId

Plugins/Animation/LiveLinkHub/Source/LiveLinkHubMessaging/Private/LiveLinkHubMessagingModule.h, строка 35 · prototype

```
void FLiveLinkHubMessagingModule::SetInstanceId(const FLiveLinkHubInstanceId & Id)
```

[Разбор связанной реализации](symbols-0078.md#sym-77862)

<a id="sym-77883"></a>

## FLiveLinkHubMessagingModule::GetHostTopologyMode

Plugins/Animation/LiveLinkHub/Source/LiveLinkHubMessaging/Private/LiveLinkHubMessagingModule.h, строка 36 · prototype

```
ELiveLinkTopologyMode FLiveLinkHubMessagingModule::GetHostTopologyMode() const
```

[Разбор связанной реализации](symbols-0078.md#sym-77863)

<a id="sym-77884"></a>

## FLiveLinkHubMessagingModule::RegisterAuxChannelRequestHandler

Plugins/Animation/LiveLinkHub/Source/LiveLinkHubMessaging/Private/LiveLinkHubMessagingModule.h, строка 37 · prototype

```
bool FLiveLinkHubMessagingModule::RegisterAuxChannelRequestHandler(UScriptStruct * InRequestTypeStruct,FAuxChannelRequestHandlerFunc && InHandlerFunc)
```

[Разбор связанной реализации](symbols-0078.md#sym-77864)

<a id="sym-77885"></a>

## FLiveLinkHubMessagingModule::UnregisterAuxChannelRequestHandler

Plugins/Animation/LiveLinkHub/Source/LiveLinkHubMessaging/Private/LiveLinkHubMessagingModule.h, строка 38 · prototype

```
bool FLiveLinkHubMessagingModule::UnregisterAuxChannelRequestHandler(UScriptStruct * InRequestTypeStruct)
```

[Разбор связанной реализации](symbols-0078.md#sym-77865)

<a id="sym-77886"></a>

## FLiveLinkHubMessagingModule::GetControlChannel

Plugins/Animation/LiveLinkHub/Source/LiveLinkHubMessaging/Private/LiveLinkHubMessagingModule.h, строка 42 · prototype

```
TSharedPtr<class FLiveLinkHubControlChannel> FLiveLinkHubMessagingModule::GetControlChannel()
```

[Разбор связанной реализации](symbols-0078.md#sym-77867)

Комментарий исходника

```
Used by the LiveLinkHubMessageBusSource to acquire a control channel when it's created.
```

<a id="sym-77887"></a>

## FLiveLinkHubMessagingModule::OnFilterMessageBusSource

Plugins/Animation/LiveLinkHub/Source/LiveLinkHubMessaging/Private/LiveLinkHubMessagingModule.h, строка 49 · prototype

```
bool FLiveLinkHubMessagingModule::OnFilterMessageBusSource(UClass * FactoryClass,TSharedPtr<struct FProviderPollResult,ESPMode::ThreadSafe> PollResult)
```

[Разбор связанной реализации](symbols-0078.md#sym-77866)

Комментарий исходника

```
Note: Invoked on the UI (Game) thread.
Filter invoked by the messagebus source factory to filter out sources in the creation panel.
```

<a id="sym-77888"></a>

## FLiveLinkHubMessagingModule::OnDiscoveryRequest

Plugins/Animation/LiveLinkHub/Source/LiveLinkHubMessaging/Private/LiveLinkHubMessagingModule.h, строка 52 · prototype

```
void FLiveLinkHubMessagingModule::OnDiscoveryRequest(const struct FMessageAddress & RemoteAddress) const
```

[Разбор связанной реализации](symbols-0078.md#sym-77861)

Комментарий исходника

```
Handle a discovery request from LLH to populate its address book with the ControlEndpoint's address.
```

<a id="sym-77889"></a>

## FLiveLinkHubMessagingModule::OnAuxRequest

Plugins/Animation/LiveLinkHub/Source/LiveLinkHubMessaging/Private/LiveLinkHubMessagingModule.h, строка 55 · prototype

```
bool FLiveLinkHubMessagingModule::OnAuxRequest(const FLiveLinkHubAuxChannelRequestMessage & InMessage,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & InContext)
```

[Разбор связанной реализации](symbols-0078.md#sym-77868)

Комментарий исходника

```
Handle aux channel request messages.
```

<a id="sym-77890"></a>

## FLiveLinkHubMessagingModule::RegisterSettings

Plugins/Animation/LiveLinkHub/Source/LiveLinkHubMessaging/Private/LiveLinkHubMessagingModule.h, строка 58 · prototype

```
void FLiveLinkHubMessagingModule::RegisterSettings()
```

[Разбор связанной реализации](symbols-0078.md#sym-77869)

Комментарий исходника

```
Register settings related to LiveLinkHub messaging.
```

<a id="sym-77891"></a>

## FLiveLinkHubMessagingModule::UnregisterSettings

Plugins/Animation/LiveLinkHub/Source/LiveLinkHubMessaging/Private/LiveLinkHubMessagingModule.h, строка 61 · prototype

```
void FLiveLinkHubMessagingModule::UnregisterSettings()
```

[Разбор связанной реализации](symbols-0078.md#sym-77870)

Комментарий исходника

```
Unregister settings related to LiveLinkHub messaging.
```

<a id="sym-77892"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Animation/LiveLinkHub/Source/LiveLinkHubMessaging/Public/ILiveLinkHubMessagingModule.h, строка 20 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnHubConnectionEstablished,FGuid SourceId)
```

Явное объявление · строки 20–20

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnHubConnectionEstablished,FGuid SourceId). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-77893"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Animation/LiveLinkHub/Source/LiveLinkHubMessaging/Public/ILiveLinkHubMessagingModule.h, строка 22 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogLiveLinkHubMessaging,Display,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-77894"></a>

## FLiveLinkHubInstanceId::FLiveLinkHubInstanceId

Plugins/Animation/LiveLinkHub/Source/LiveLinkHubMessaging/Public/ILiveLinkHubMessagingModule.h, строка 28 · prototype

```
UE_API FLiveLinkHubInstanceId::FLiveLinkHubInstanceId(FGuid Guid)
```

[Разбор связанной реализации](symbols-0078.md#sym-77871)

<a id="sym-77895"></a>

## FLiveLinkHubInstanceId::FLiveLinkHubInstanceId

Plugins/Animation/LiveLinkHub/Source/LiveLinkHubMessaging/Public/ILiveLinkHubMessagingModule.h, строка 29 · prototype

```
UE_API FLiveLinkHubInstanceId::FLiveLinkHubInstanceId(FStringView NamedId)
```

[Разбор связанной реализации](symbols-0078.md#sym-77872)

<a id="sym-77896"></a>

## FLiveLinkHubInstanceId::ToString

Plugins/Animation/LiveLinkHub/Source/LiveLinkHubMessaging/Public/ILiveLinkHubMessagingModule.h, строка 31 · prototype

```
UE_API FString FLiveLinkHubInstanceId::ToString() const
```

[Разбор связанной реализации](symbols-0078.md#sym-77873)

<a id="sym-77897"></a>

## ILiveLinkHubMessagingModule::OnConnectionEstablished

Plugins/Animation/LiveLinkHub/Source/LiveLinkHubMessaging/Public/ILiveLinkHubMessagingModule.h, строка 43 · prototype

```
FOnHubConnectionEstablished & ILiveLinkHubMessagingModule::OnConnectionEstablished()
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-77898"></a>

## ILiveLinkHubMessagingModule::SetHostTopologyMode

Plugins/Animation/LiveLinkHub/Source/LiveLinkHubMessaging/Public/ILiveLinkHubMessagingModule.h, строка 46 · prototype

```
void ILiveLinkHubMessagingModule::SetHostTopologyMode(ELiveLinkTopologyMode InMode)
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-77899"></a>

## ILiveLinkHubMessagingModule::GetHostTopologyMode

Plugins/Animation/LiveLinkHub/Source/LiveLinkHubMessaging/Public/ILiveLinkHubMessagingModule.h, строка 49 · prototype

```
ELiveLinkTopologyMode ILiveLinkHubMessagingModule::GetHostTopologyMode() const
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-77900"></a>

## ILiveLinkHubMessagingModule::SetInstanceId

Plugins/Animation/LiveLinkHub/Source/LiveLinkHubMessaging/Public/ILiveLinkHubMessagingModule.h, строка 52 · prototype

```
void ILiveLinkHubMessagingModule::SetInstanceId(const FLiveLinkHubInstanceId & Id)
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-77901"></a>

## ILiveLinkHubMessagingModule::GetInstanceId

Plugins/Animation/LiveLinkHub/Source/LiveLinkHubMessaging/Public/ILiveLinkHubMessagingModule.h, строка 55 · prototype

```
FLiveLinkHubInstanceId ILiveLinkHubMessagingModule::GetInstanceId() const
```

Явное объявление · строки 55–55

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-77902"></a>

## ILiveLinkHubMessagingModule::RegisterAuxChannelRequestHandler

Plugins/Animation/LiveLinkHub/Source/LiveLinkHubMessaging/Public/ILiveLinkHubMessagingModule.h, строка 64 · function

```
bool ILiveLinkHubMessagingModule::RegisterAuxChannelRequestHandler(TUniqueFunction<void (const RequestType &,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)> && InHandlerFunc)
```

AST · строки 64–79

```
67 Возвращает RegisterAuxChannelRequestHandler( RequestType::StaticStruct(), [HandlerFunc = MoveTemp(InHandlerFunc)] ( const FLiveLinkHubAuxChannelRequestMessage& InMessage, const TSharedRef<IMessageContext, ESPMode::ThreadSafe>& InContext ) { const RequestType& Message = static_cast<const RequestType&>(InMessage); HandlerFunc(Message, InContext); } )
```

<a id="sym-77903"></a>

## ILiveLinkHubMessagingModule::RegisterAuxChannelRequestHandler::__anond3e421c90102

Plugins/Animation/LiveLinkHub/Source/LiveLinkHubMessaging/Public/ILiveLinkHubMessagingModule.h, строка 74 · function

```
ILiveLinkHubMessagingModule::RegisterAuxChannelRequestHandler::__anond3e421c90102( const FLiveLinkHubAuxChannelRequestMessage& InMessage, const TSharedRef<IMessageContext, ESPMode::ThreadSafe>& InContext )
```

Лямбда AST · строки 74–77

```
69 Захват лямбды — [HandlerFunc = MoveTemp(InHandlerFunc)]
75 Объявляет — const RequestType& Message = static_cast<const RequestType&>(InMessage);
76 Вызывает HandlerFunc(Message, InContext)
```

<a id="sym-77904"></a>

## ILiveLinkHubMessagingModule::UnregisterAuxChannelRequestHandler

Plugins/Animation/LiveLinkHub/Source/LiveLinkHubMessaging/Public/ILiveLinkHubMessagingModule.h, строка 83 · function

```
bool ILiveLinkHubMessagingModule::UnregisterAuxChannelRequestHandler()
```

AST · строки 83–86

```
85 Возвращает UnregisterAuxChannelRequestHandler(RequestType::StaticStruct())
```

<a id="sym-77905"></a>

## ILiveLinkHubMessagingModule::RegisterAuxChannelRequestHandler

Plugins/Animation/LiveLinkHub/Source/LiveLinkHubMessaging/Public/ILiveLinkHubMessagingModule.h, строка 89 · prototype

```
bool ILiveLinkHubMessagingModule::RegisterAuxChannelRequestHandler(UScriptStruct * InRequestTypeStruct,FAuxChannelRequestHandlerFunc && InHandlerFunc)
```

Явное объявление · строки 89–89

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-77906"></a>

## ILiveLinkHubMessagingModule::UnregisterAuxChannelRequestHandler

Plugins/Animation/LiveLinkHub/Source/LiveLinkHubMessaging/Public/ILiveLinkHubMessagingModule.h, строка 92 · prototype

```
bool ILiveLinkHubMessagingModule::UnregisterAuxChannelRequestHandler(UScriptStruct * InRequestTypeStruct)
```

Явное объявление · строки 92–92

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-77907"></a>

## FLiveLinkHubCustomTimeStepSettings::AssignCustomTimeStepToEngine

Plugins/Animation/LiveLinkHub/Source/LiveLinkHubMessaging/Public/LiveLinkHubMessages.h, строка 130 · prototype

```
UE_API void FLiveLinkHubCustomTimeStepSettings::AssignCustomTimeStepToEngine() const
```

[Разбор связанной реализации](symbols-0078.md#sym-77850)

Комментарий исходника

```
Assign the frame lock settings to the engine.
```

<a id="sym-77908"></a>

## FLiveLinkHubCustomTimeStepSettings::FromCustomTimeStep

Plugins/Animation/LiveLinkHub/Source/LiveLinkHubMessaging/Public/LiveLinkHubMessages.h, строка 133 · prototype

```
UE_API FLiveLinkHubCustomTimeStepSettings FLiveLinkHubCustomTimeStepSettings::FromCustomTimeStep(const UEngineCustomTimeStep * InCustomTimeStep)
```

[Разбор связанной реализации](symbols-0078.md#sym-77853)

Комментарий исходника

```
Create settings from a UEngineCustomTimeStep object. Returns reset settings if the object is null or not a supported type.
```

<a id="sym-77909"></a>

## FLiveLinkHubTimecodeSettings::AssignTimecodeSettingsAsProviderToEngine

Plugins/Animation/LiveLinkHub/Source/LiveLinkHubMessaging/Public/LiveLinkHubMessages.h, строка 190 · prototype

```
UE_API void FLiveLinkHubTimecodeSettings::AssignTimecodeSettingsAsProviderToEngine() const
```

[Разбор связанной реализации](symbols-0078.md#sym-77851)

Комментарий исходника

```
Assign the settings to a new timecode provider and override the current engine settings.
```

<a id="sym-77910"></a>

## FLiveLinkHubTimecodeSettings::FromTimecodeProvider

Plugins/Animation/LiveLinkHub/Source/LiveLinkHubMessaging/Public/LiveLinkHubMessages.h, строка 193 · prototype

```
UE_API FLiveLinkHubTimecodeSettings FLiveLinkHubTimecodeSettings::FromTimecodeProvider(const UTimecodeProvider * InTimecodeProvider)
```

[Разбор связанной реализации](symbols-0078.md#sym-77852)

Комментарий исходника

```
Create settings from a UTimecodeProvider object. Returns NotDefined settings if the object is null or not a supported type.
```

<a id="sym-77911"></a>

## FLiveLinkHubDiscoveryMessage::FLiveLinkHubDiscoveryMessage

Plugins/Animation/LiveLinkHub/Source/LiveLinkHubMessaging/Public/LiveLinkHubMessages.h, строка 337 · prototype

```
FLiveLinkHubDiscoveryMessage::FLiveLinkHubDiscoveryMessage()
```

Явное объявление · строки 337–337

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-77912"></a>

## FLiveLinkHubDiscoveryMessage::FLiveLinkHubDiscoveryMessage

Plugins/Animation/LiveLinkHub/Source/LiveLinkHubMessaging/Public/LiveLinkHubMessages.h, строка 339 · function

```
FLiveLinkHubDiscoveryMessage::FLiveLinkHubDiscoveryMessage(FString InProviderName,ELiveLinkTopologyMode InMode,const FLiveLinkHubInstanceId & InInstanceId)
```

AST · строки 339–345

```
340 Инициализирует — : ProviderName(MoveTemp(InProviderName)) , Mode(InMode) , InstanceId(InInstanceId.ToString()) , DiscoveryProtocolVersion(2)
344 Пустое тело функции.
```

<a id="sym-77913"></a>

## ULiveLinkHubMessagingSettings::ULiveLinkHubMessagingSettings

Plugins/Animation/LiveLinkHub/Source/LiveLinkHubMessaging/Public/LiveLinkHubMessagingSettings.h, строка 20 · function

```
ULiveLinkHubMessagingSettings::ULiveLinkHubMessagingSettings()
```

AST · строки 20–40

```
22 Объявляет — using enum ELiveLinkTopologyMode;
24 Записывает в CanReceiveFrom_Map значение { { UnrealClient, Hub }, { UnrealClient, UnrealClient }, { UnrealClient, External }, { Spoke, External }, { Hub, External }, { Hub, Spoke }, }
34 Записывает в CanTransmitTo_Map значение { { Hub, UnrealClient }, { UnrealClient, UnrealClient }, { Spoke, Hub } }
```

<a id="sym-77914"></a>

## ULiveLinkHubMessagingSettings::PostInitProperties

Plugins/Animation/LiveLinkHub/Source/LiveLinkHubMessaging/Public/LiveLinkHubMessagingSettings.h, строка 48 · function

```
void ULiveLinkHubMessagingSettings::PostInitProperties()
```

AST · строки 48–59

```
50 Объявляет — using enum ELiveLinkTopologyMode;
52 Вызывает Super::PostInitProperties()
54 Если (bAllowReceivingFromUnreal)
56   Вызывает CanReceiveFrom_Map.Add(Hub, UnrealClient)
57   Вызывает CanTransmitTo_Map.Add(UnrealClient, Hub)
```

<a id="sym-77915"></a>

## ULiveLinkHubMessagingSettings::PostEditChangeProperty

Plugins/Animation/LiveLinkHub/Source/LiveLinkHubMessaging/Public/LiveLinkHubMessagingSettings.h, строка 62 · function

```
void ULiveLinkHubMessagingSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 62–81

```
64 Объявляет — using enum ELiveLinkTopologyMode;
66 Вызывает UObject::PostEditChangeProperty(PropertyChangedEvent)
68 Если (PropertyChangedEvent.GetPropertyName() == GET_MEMBER_NAME_CHECKED(ULiveLinkHubMessagingSettings, bAllowReceivingFromUnreal))
70   Если (bAllowReceivingFromUnreal)
72     Вызывает CanReceiveFrom_Map.Add(Hub, UnrealClient)
73     Вызывает CanTransmitTo_Map.Add(UnrealClient, Hub)
75   Иначе
77     Вызывает CanReceiveFrom_Map.Remove(Hub, UnrealClient)
78     Вызывает CanTransmitTo_Map.Remove(UnrealClient, Hub)
```

<a id="sym-77916"></a>

## ULiveLinkHubMessagingSettings::CanReceiveFrom

Plugins/Animation/LiveLinkHub/Source/LiveLinkHubMessaging/Public/LiveLinkHubMessagingSettings.h, строка 86 · function

```
bool ULiveLinkHubMessagingSettings::CanReceiveFrom(ELiveLinkTopologyMode LHSMode,ELiveLinkTopologyMode RHSMode) const
```

AST · строки 86–92

```
88 Объявляет — TArray<ELiveLinkTopologyMode> AllowedConnections;
89 Вызывает CanReceiveFrom_Map.MultiFind(LHSMode, AllowedConnections)
91 Возвращает AllowedConnections.Contains(RHSMode)
```

<a id="sym-77917"></a>

## ULiveLinkHubMessagingSettings::CanTransmitTo

Plugins/Animation/LiveLinkHub/Source/LiveLinkHubMessaging/Public/LiveLinkHubMessagingSettings.h, строка 95 · function

```
bool ULiveLinkHubMessagingSettings::CanTransmitTo(ELiveLinkTopologyMode LHSMode,ELiveLinkTopologyMode RHSMode) const
```

AST · строки 95–100

```
97 Объявляет — TArray<ELiveLinkTopologyMode> AllowedConnections;
98 Вызывает CanTransmitTo_Map.MultiFind(LHSMode, AllowedConnections)
99 Возвращает AllowedConnections.Contains(RHSMode)
```

<a id="sym-77918"></a>

## DEFINE_LOG_CATEGORY

Plugins/Animation/LiveLinkUnrealDevice/Source/LiveLinkUnrealDevice/Private/Devices/LiveLinkUnrealDevice.cpp, строка 14 · prototype

```
DEFINE_LOG_CATEGORY(LogLiveLinkUnrealDevice)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-77919"></a>

## ULiveLinkUnrealDevice::GetDeviceHealth

Plugins/Animation/LiveLinkUnrealDevice/Source/LiveLinkUnrealDevice/Private/Devices/LiveLinkUnrealDevice.cpp, строка 20 · function

```
EDeviceHealth ULiveLinkUnrealDevice::GetDeviceHealth() const
```

AST · строки 20–23

```
22 Возвращает GetHealth().Key
```

<a id="sym-77920"></a>

## ULiveLinkUnrealDevice::GetHealthText

Plugins/Animation/LiveLinkUnrealDevice/Source/LiveLinkUnrealDevice/Private/Devices/LiveLinkUnrealDevice.cpp, строка 26 · function

```
FText ULiveLinkUnrealDevice::GetHealthText() const
```

AST · строки 26–29

```
28 Возвращает GetHealth().Value
```

<a id="sym-77921"></a>

## ULiveLinkUnrealDevice::GetHealth

Plugins/Animation/LiveLinkUnrealDevice/Source/LiveLinkUnrealDevice/Private/Devices/LiveLinkUnrealDevice.cpp, строка 32 · function

```
TPair<EDeviceHealth,FText> ULiveLinkUnrealDevice::GetHealth() const
```

AST · строки 32–45

```
34 Объявляет — const ULiveLinkUnrealDeviceSettings* DeviceSettings = GetDeviceSettings<ULiveLinkUnrealDeviceSettings>();
35 Если (!DeviceSettings->ClientId.IsValid())
37   Возвращает { EDeviceHealth::Info, LOCTEXT("DeviceHealthText_ClientUnset", "Client unset") }
39 Иначе
39   Если (!MessageEndpoint || !DeviceAddress.IsValid())
41     Возвращает { EDeviceHealth::Warning, LOCTEXT("DeviceHealthText_NotConnected", "Not connected") }
44 Возвращает { EDeviceHealth::Good, FText::GetEmpty() }
```

<a id="sym-77922"></a>

## ULiveLinkUnrealDevice::OnDeviceAdded

Plugins/Animation/LiveLinkUnrealDevice/Source/LiveLinkUnrealDevice/Private/Devices/LiveLinkUnrealDevice.cpp, строка 48 · function

```
void ULiveLinkUnrealDevice::OnDeviceAdded()
```

AST · строки 48–55

```
50 Объявляет — ILiveLinkRecordingSession& Session = ILiveLinkRecordingSession::Get();
51 Вызывает Session.OnSlateNameChanged().AddUObject(this, &ULiveLinkUnrealDevice::HandleSlateNameChanged)
52 Вызывает Session.OnTakeNumberChanged().AddUObject(this, &ULiveLinkUnrealDevice::HandleTakeNumberChanged)
54 Вызывает Connect()
```

<a id="sym-77923"></a>

## ULiveLinkUnrealDevice::OnDeviceRemoved

Plugins/Animation/LiveLinkUnrealDevice/Source/LiveLinkUnrealDevice/Private/Devices/LiveLinkUnrealDevice.cpp, строка 58 · function

```
void ULiveLinkUnrealDevice::OnDeviceRemoved()
```

Передаёт управление Disconnect без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 58–61

```
60 Вызывает Disconnect()
```

<a id="sym-77924"></a>

## ULiveLinkUnrealDevice::OnSettingChanged

Plugins/Animation/LiveLinkUnrealDevice/Source/LiveLinkUnrealDevice/Private/Devices/LiveLinkUnrealDevice.cpp, строка 64 · function

```
void ULiveLinkUnrealDevice::OnSettingChanged(const FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 64–78

```
66 Вызывает Super::OnSettingChanged(InPropertyChangedEvent)
68 Объявляет — const ULiveLinkUnrealDeviceSettings* DeviceSettings = GetDeviceSettings<ULiveLinkUnrealDeviceSettings>();
70 Объявляет — const FName ChangedPropertyName = InPropertyChangedEvent.GetPropertyName();
72 Объявляет — static const FName ClientIdName = GET_MEMBER_NAME_CHECKED(ULiveLinkUnrealDeviceSettings, ClientId);
73 Если (ChangedPropertyName == ClientIdName)
75   Вызывает Disconnect()
76   Вызывает Connect()
```

<a id="sym-77925"></a>

## ULiveLinkUnrealDevice::GetConnectionStatus_Implementation

Plugins/Animation/LiveLinkUnrealDevice/Source/LiveLinkUnrealDevice/Private/Devices/LiveLinkUnrealDevice.cpp, строка 81 · function

```
ELiveLinkDeviceConnectionStatus ULiveLinkUnrealDevice::GetConnectionStatus_Implementation() const
```

AST · строки 81–84

```
83 Возвращает ConnectionStatus
```

<a id="sym-77926"></a>

## ULiveLinkUnrealDevice::GetHardwareId_Implementation

Plugins/Animation/LiveLinkUnrealDevice/Source/LiveLinkUnrealDevice/Private/Devices/LiveLinkUnrealDevice.cpp, строка 87 · function

```
FString ULiveLinkUnrealDevice::GetHardwareId_Implementation() const
```

AST · строки 87–97

```
89 Объявляет — const ULiveLinkUnrealDeviceSettings* DeviceSettings = GetDeviceSettings<ULiveLinkUnrealDeviceSettings>();
90 Если (DeviceSettings->ClientId.IsValid())
92   Объявляет — ILiveLinkHubClientsModel& ClientsModel = ILiveLinkHubClientsModel::GetChecked();
93   Возвращает ClientsModel.GetClientDisplayName(DeviceSettings->ClientId).ToString()
96 Возвращает FString()
```

<a id="sym-77927"></a>

## ULiveLinkUnrealDevice::SetHardwareId_Implementation

Plugins/Animation/LiveLinkUnrealDevice/Source/LiveLinkUnrealDevice/Private/Devices/LiveLinkUnrealDevice.cpp, строка 100 · function

```
bool ULiveLinkUnrealDevice::SetHardwareId_Implementation(const FString & InHardwareID)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 100–103

```
102 Возвращает false
```

<a id="sym-77928"></a>

## ULiveLinkUnrealDevice::Connect_Implementation

Plugins/Animation/LiveLinkUnrealDevice/Source/LiveLinkUnrealDevice/Private/Devices/LiveLinkUnrealDevice.cpp, строка 106 · function

```
bool ULiveLinkUnrealDevice::Connect_Implementation()
```

AST · строки 106–116

```
108 Если (ConnectionStatus == ELiveLinkDeviceConnectionStatus::Connected)
110   Возвращает false
113 Вызывает Connect()
115 Возвращает true
```

<a id="sym-77929"></a>

## ULiveLinkUnrealDevice::Disconnect_Implementation

Plugins/Animation/LiveLinkUnrealDevice/Source/LiveLinkUnrealDevice/Private/Devices/LiveLinkUnrealDevice.cpp, строка 119 · function

```
bool ULiveLinkUnrealDevice::Disconnect_Implementation()
```

AST · строки 119–129

```
121 Если (ConnectionStatus == ELiveLinkDeviceConnectionStatus::Disconnected)
123   Возвращает false
126 Вызывает Disconnect()
128 Возвращает true
```

<a id="sym-77930"></a>

## ULiveLinkUnrealDevice::SetConnectionStatus

Plugins/Animation/LiveLinkUnrealDevice/Source/LiveLinkUnrealDevice/Private/Devices/LiveLinkUnrealDevice.cpp, строка 131 · function

```
void ULiveLinkUnrealDevice::SetConnectionStatus(ELiveLinkDeviceConnectionStatus InStatus)
```

AST · строки 131–135

```
133 Записывает в ConnectionStatus значение InStatus
134 Вызывает ILiveLinkDeviceCapability_Connection::SetConnectionStatus(InStatus)
```

<a id="sym-77931"></a>

## ULiveLinkUnrealDevice::StartRecording_Implementation

Plugins/Animation/LiveLinkUnrealDevice/Source/LiveLinkUnrealDevice/Private/Devices/LiveLinkUnrealDevice.cpp, строка 138 · function

```
bool ULiveLinkUnrealDevice::StartRecording_Implementation()
```

AST · строки 138–160

```
140 Если (bIsRecording)
142   Возвращает false
145 Если (MessageEndpoint && DeviceAddress.IsValid())
147   Объявляет — FLiveLinkTakeRecorderCmd_StartRecording* Message = FMessageEndpoint::MakeMessage<FLiveLinkTakeRecorderCmd_StartRecording>();
149   Объявляет — ILiveLinkRecordingSession& Session = ILiveLinkRecordingSession::Get();
150   Записывает в Message->SlateInfo значение { .SlateName = Session.GetSlateName(), .TakeNumber = Session.GetTakeNumber(), .Description = Session.GetSessionName(), }
155   Вызывает MessageEndpoint->Send(Message, EMessageFlags::Reliable, {}, nullptr, { DeviceAddress }, FTimespan::Zero(), FDateTime::MaxValue())
156   Возвращает true
159 Возвращает false
```

<a id="sym-77932"></a>

## ULiveLinkUnrealDevice::StopRecording_Implementation

Plugins/Animation/LiveLinkUnrealDevice/Source/LiveLinkUnrealDevice/Private/Devices/LiveLinkUnrealDevice.cpp, строка 163 · function

```
bool ULiveLinkUnrealDevice::StopRecording_Implementation()
```

AST · строки 163–178

```
165 Если (!bIsRecording)
167   Возвращает false
170 Если (MessageEndpoint && DeviceAddress.IsValid())
172   Вызывает MessageEndpoint->Send(FMessageEndpoint::MakeMessage<FLiveLinkTakeRecorderCmd_StopRecording>(), EMessageFlags::Reliable, {}, nullptr, { DeviceAddress }, FTimespan::Zero(), FDateTime::MaxValue())
174   Возвращает true
177 Возвращает false
```

<a id="sym-77933"></a>

## ULiveLinkUnrealDevice::IsRecording_Implementation

Plugins/Animation/LiveLinkUnrealDevice/Source/LiveLinkUnrealDevice/Private/Devices/LiveLinkUnrealDevice.cpp, строка 181 · function

```
bool ULiveLinkUnrealDevice::IsRecording_Implementation() const
```

AST · строки 181–184

```
183 Возвращает bIsRecording
```

<a id="sym-77934"></a>

## ULiveLinkUnrealDevice::HandleSlateNameChanged

Plugins/Animation/LiveLinkUnrealDevice/Source/LiveLinkUnrealDevice/Private/Devices/LiveLinkUnrealDevice.cpp, строка 187 · function

```
void ULiveLinkUnrealDevice::HandleSlateNameChanged(FStringView InSlateName)
```

AST · строки 187–207

```
189 Если (bSuppressSlateNameSend)
191   Завершает вызов без значения
196 Если (GetSettings()->bHasTakeMetadataAuthority)
198   Завершает вызов без значения
201 Если (MessageEndpoint && DeviceAddress.IsValid())
203   Объявляет — FLiveLinkTakeRecorderCmd_SetSlateName* Message = FMessageEndpoint::MakeMessage<FLiveLinkTakeRecorderCmd_SetSlateName>();
204   Записывает в Message->SlateName значение InSlateName
205   Вызывает MessageEndpoint->Send(Message, EMessageFlags::Reliable, {}, nullptr, { DeviceAddress }, FTimespan::Zero(), FDateTime::MaxValue())
```

<a id="sym-77935"></a>

## ULiveLinkUnrealDevice::HandleTakeNumberChanged

Plugins/Animation/LiveLinkUnrealDevice/Source/LiveLinkUnrealDevice/Private/Devices/LiveLinkUnrealDevice.cpp, строка 210 · function

```
void ULiveLinkUnrealDevice::HandleTakeNumberChanged(int32 InTakeNumber)
```

AST · строки 210–231

```
212 Если (bSuppressTakeNumberSend)
214   Завершает вызов без значения
220 Если (GetSettings()->bHasTakeMetadataAuthority)
222   Завершает вызов без значения
225 Если (MessageEndpoint && DeviceAddress.IsValid())
227   Объявляет — FLiveLinkTakeRecorderCmd_SetTakeNumber* Message = FMessageEndpoint::MakeMessage<FLiveLinkTakeRecorderCmd_SetTakeNumber>();
228   Записывает в Message->TakeNumber значение InTakeNumber
229   Вызывает MessageEndpoint->Send(Message, EMessageFlags::Reliable, {}, nullptr, { DeviceAddress }, FTimespan::Zero(), FDateTime::MaxValue())
```

<a id="sym-77936"></a>

## ULiveLinkUnrealDevice::HandleMessageCatchall

Plugins/Animation/LiveLinkUnrealDevice/Source/LiveLinkUnrealDevice/Private/Devices/LiveLinkUnrealDevice.cpp, строка 234 · function

```
void ULiveLinkUnrealDevice::HandleMessageCatchall(const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & InContext)
```

AST · строки 234–365

```
236 Объявляет — const UScriptStruct* MessageTypeInfo = InContext->GetMessageTypeInfo().Get();
238 Если (MessageTypeInfo->IsChildOf(FLiveLinkHubAuxChannelBaseMessage::StaticStruct()))
240   Объявляет — const FLiveLinkHubAuxChannelBaseMessage* AuxBaseMessage = static_cast<const FLiveLinkHubAuxChannelBaseMessage*>(InContext->GetMessage());
243   Если (MessageTypeInfo->IsChildOf(FLiveLinkHubAuxChannelAcceptMessage::StaticStruct()))
245     Вызывает ensure(AuxBaseMessage->ChannelId == ChannelId)
247     Записывает в DeviceAddress значение InContext->GetSender()
249     Вызывает UE_LOGFMT(LogLiveLinkUnrealDevice, Log, "{DeviceName}: Connection accepted by {RemoteAddress}", GetSettings()->DisplayName, DeviceAddress.ToString())
252     Вызывает SetConnectionStatus(ELiveLinkDeviceConnectionStatus::Connected)
254   Иначе
254     Если (MessageTypeInfo->IsChildOf(FLiveLinkHubAuxChannelRejectMessage::StaticStruct()))
256       Вызывает ensure(AuxBaseMessage->ChannelId == ChannelId)
258       Вызывает UE_LOGFMT(LogLiveLinkUnrealDevice, Error, "{DeviceName}: Connection rejected by {RemoteAddress}", GetSettings()->DisplayName, InContext->GetSender().ToString())
261       Вызывает OnDisconnect()
263     Иначе
263       Если (MessageTypeInfo->IsChildOf(FLiveLinkHubAuxChannelCloseMessage::StaticStruct()))
265         Вызывает ensure(AuxBaseMessage->ChannelId == ChannelId)
267         Вызывает UE_LOGFMT(LogLiveLinkUnrealDevice, Log, "{DeviceName}: Connection closed by {RemoteAddress}", GetSettings()->DisplayName, InContext->GetSender().ToString())
270         Вызывает OnDisconnect()
273 Иначе
273   Если (MessageTypeInfo->IsChildOf(FLiveLinkTakeRecorderMessageBase::StaticStruct()))
275     Если (MessageTypeInfo == FLiveLinkTakeRecorderEvent_RecordingStarted::StaticStruct())
277       Вызывает UE_LOGFMT(LogLiveLinkUnrealDevice, Log, "{DeviceName}: RecordingStarted event from {RemoteAddress}", GetSettings()->DisplayName, InContext->GetSender().ToString())
280       Записывает в bIsRecording значение true
282       Если (GetDeviceSettings<ULiveLinkUnrealDeviceSettings>()->bHasRecordStartAuthority)
284         Объявляет — ILiveLinkRecordingSession& Session = ILiveLinkRecordingSession::Get();
285         Объявляет — const bool bWasRecording = Session.IsRecording();
286         Объявляет — const bool bCanRecord = Session.CanRecord();
287         Объявляет — bool bStartedRecording = false;
288         Если (!bWasRecording && bCanRecord)
290           Записывает в bStartedRecording значение Session.StartRecording()
293         Вызывает UE_LOGFMT(LogLiveLinkUnrealDevice, Log, "{DeviceName}: Has record start authority; " "bWasRecording={bWasRecording}, bCanRecord={bCanRecord}, bStartedRecording={bStartedRecording}", GetSettings()->DisplayName, bWasRecording, bCanRecord, bStartedRecording)
298     Иначе
298       Если (MessageTypeInfo == FLiveLinkTakeRecorderEvent_RecordingStopped::StaticStruct())
300         Вызывает UE_LOGFMT(LogLiveLinkUnrealDevice, Log, "{DeviceName}: RecordingStopped event from {RemoteAddress}", GetSettings()->DisplayName, InContext->GetSender().ToString())
303         Записывает в bIsRecording значение false
305         Если (GetDeviceSettings<ULiveLinkUnrealDeviceSettings>()->bHasRecordStopAuthority)
307           Объявляет — ILiveLinkRecordingSession& Session = ILiveLinkRecordingSession::Get();
308           Объявляет — const bool bWasRecording = Session.IsRecording();
309           Объявляет — bool bStoppedRecording = false;
310           Если (bWasRecording)
312             Записывает в bStoppedRecording значение ILiveLinkRecordingSession::Get().StopRecording()
315           Вызывает UE_LOGFMT(LogLiveLinkUnrealDevice, Log, "{DeviceName}: Has record stop authority; " "bWasRecording={bWasRecording}, bStoppedRecording={bStoppedRecording}", GetSettings()->DisplayName, bWasRecording, bStoppedRecording)
320       Иначе
320         Если (MessageTypeInfo == FLiveLinkTakeRecorderCmd_SetSlateName::StaticStruct())
322           Объявляет — const FLiveLinkTakeRecorderCmd_SetSlateName* Cmd = static_cast<const FLiveLinkTakeRecorderCmd_SetSlateName*>(InContext->GetMessage());
325           Вызывает UE_LOGFMT(LogLiveLinkUnrealDevice, Log, "{DeviceName}: SetSlateName(\"{SlateName}\") from {RemoteAddress}", GetSettings()->DisplayName, Cmd->SlateName, InContext->GetSender().ToString())
328           Если (GetDeviceSettings<ULiveLinkUnrealDeviceSettings>()->bHasTakeMetadataAuthority)
330             Объявляет — ILiveLinkRecordingSession& Session = ILiveLinkRecordingSession::Get();
331             Объявляет — const FString PrevSlateName = Session.GetSlateName();
333             Записывает в bSuppressSlateNameSend значение true
334             Вызывает Session.SetSlateName(Cmd->SlateName)
335             Записывает в bSuppressSlateNameSend значение false
337             Вызывает UE_LOGFMT(LogLiveLinkUnrealDevice, Log, "{DeviceName}: Has take metadata authority; " "PrevSlateName={PrevSlateName}, NewSlateName={NewSlateName}", GetSettings()->DisplayName, PrevSlateName, Cmd->SlateName)
342         Иначе
342           Если (MessageTypeInfo == FLiveLinkTakeRecorderCmd_SetTakeNumber::StaticStruct())
344             Объявляет — const FLiveLinkTakeRecorderCmd_SetTakeNumber* Cmd = static_cast<const FLiveLinkTakeRecorderCmd_SetTakeNumber*>(InContext->GetMessage());
347             Вызывает UE_LOGFMT(LogLiveLinkUnrealDevice, Log, "{DeviceName}: SetTakeNumber({TakeNumber}) from {RemoteAddress}", GetSettings()->DisplayName, Cmd->TakeNumber, InContext->GetSender().ToString())
350             Если (GetDeviceSettings<ULiveLinkUnrealDeviceSettings>()->bHasTakeMetadataAuthority)
352               Объявляет — ILiveLinkRecordingSession& Session = ILiveLinkRecordingSession::Get();
353               Объявляет — const int32 PrevTakeNumber = Session.GetTakeNumber();
355               Записывает в bSuppressTakeNumberSend значение true
356               Вызывает Session.SetTakeNumber(Cmd->TakeNumber)
357               Записывает в bSuppressTakeNumberSend значение false
359               Вызывает UE_LOGFMT(LogLiveLinkUnrealDevice, Log, "{DeviceName}: Has take metadata authority; " "PrevTakeNumber={PrevTakeNumber}, NewTakeNumber={NewTakeNumber}", GetSettings()->DisplayName, PrevTakeNumber, Cmd->TakeNumber)
```

<a id="sym-77937"></a>

## ULiveLinkUnrealDevice::HandleMessageBusNotification

Plugins/Animation/LiveLinkUnrealDevice/Source/LiveLinkUnrealDevice/Private/Devices/LiveLinkUnrealDevice.cpp, строка 368 · function

```
void ULiveLinkUnrealDevice::HandleMessageBusNotification(const FMessageBusNotification & InNotification)
```

AST · строки 368–380

```
370 Если (InNotification.NotificationType == EMessageBusNotification::Unregistered)
372   Если (InNotification.RegistrationAddress == DeviceAddress)
374     Вызывает UE_LOGFMT(LogLiveLinkUnrealDevice, Log, "{DeviceName}: Message address unregistered {RemoteAddress}", GetSettings()->DisplayName, DeviceAddress.ToString())
377     Вызывает OnDisconnect()
```

<a id="sym-77938"></a>

## ULiveLinkUnrealDevice::Connect

Plugins/Animation/LiveLinkUnrealDevice/Source/LiveLinkUnrealDevice/Private/Devices/LiveLinkUnrealDevice.cpp, строка 383 · function

```
void ULiveLinkUnrealDevice::Connect()
```

AST · строки 383–414

```
385 Если (ConnectionStatus != ELiveLinkDeviceConnectionStatus::Disconnected)
387   Завершает вызов без значения
390 Объявляет — const ULiveLinkUnrealDeviceSettings* DeviceSettings = GetDeviceSettings<ULiveLinkUnrealDeviceSettings>();
391 Если (DeviceSettings->ClientId.IsValid())
393   Объявляет — ILiveLinkHubClientsModel& ClientsModel = ILiveLinkHubClientsModel::GetChecked();
395   Вызывает UE_LOGFMT(LogLiveLinkUnrealDevice, Log, "{DeviceName}: Connecting to {ClientName}", GetSettings()->DisplayName, ClientsModel.GetClientDisplayName(DeviceSettings->ClientId).ToString())
398   Записывает в MessageEndpoint значение FMessageEndpointBuilder(GetFName()) .WithCatchall(this, &ULiveLinkUnrealDevice::HandleMessageCatchall) .NotificationHandling(FOnBusNotification::CreateUObject(this, &ULiveLinkUnrealDevice::HandleMessageBusNotification)) .ReceivingOnThread(ENamedThreads::GameThread) .Build()
404   Объявляет — FLiveLinkUnrealDeviceAuxChannelRequestMessage* RequestMessage = FMessageEndpoint::MakeMessage<FLiveLinkUnrealDeviceAuxChannelRequestMessage>();
407   Записывает в ChannelId значение FGuid::NewGuid()
408   Записывает в RequestMessage->ChannelId значение ChannelId
410   Вызывает ClientsModel.RequestAuxiliaryChannel(DeviceSettings->ClientId, *MessageEndpoint, *RequestMessage)
412   Вызывает SetConnectionStatus(ELiveLinkDeviceConnectionStatus::Connecting)
```

<a id="sym-77939"></a>

## ULiveLinkUnrealDevice::Disconnect

Plugins/Animation/LiveLinkUnrealDevice/Source/LiveLinkUnrealDevice/Private/Devices/LiveLinkUnrealDevice.cpp, строка 417 · function

```
void ULiveLinkUnrealDevice::Disconnect()
```

AST · строки 417–428

```
419 Если (MessageEndpoint && DeviceAddress.IsValid() && ChannelId.IsValid())
421   Объявляет — FLiveLinkHubAuxChannelCloseMessage* CloseMessage = FMessageEndpoint::MakeMessage<FLiveLinkHubAuxChannelCloseMessage>();
423   Записывает в CloseMessage->ChannelId значение ChannelId
424   Вызывает MessageEndpoint->Send(CloseMessage, EMessageFlags::Reliable, {}, nullptr, { DeviceAddress }, FTimespan::Zero(), FDateTime::MaxValue())
427 Вызывает OnDisconnect()
```

<a id="sym-77940"></a>

## ULiveLinkUnrealDevice::OnDisconnect

Plugins/Animation/LiveLinkUnrealDevice/Source/LiveLinkUnrealDevice/Private/Devices/LiveLinkUnrealDevice.cpp, строка 431 · function

```
void ULiveLinkUnrealDevice::OnDisconnect()
```

AST · строки 431–440

```
433 Записывает в bIsRecording значение false
435 Вызывает ChannelId.Invalidate()
436 Вызывает DeviceAddress.Invalidate()
437 Вызывает MessageEndpoint.Reset()
439 Вызывает SetConnectionStatus(ELiveLinkDeviceConnectionStatus::Disconnected)
```

<a id="sym-77941"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Animation/LiveLinkUnrealDevice/Source/LiveLinkUnrealDevice/Private/Devices/LiveLinkUnrealDevice.h, строка 13 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogLiveLinkUnrealDevice,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-77942"></a>

## ULiveLinkUnrealDeviceSettings::ULiveLinkUnrealDeviceSettings

Plugins/Animation/LiveLinkUnrealDevice/Source/LiveLinkUnrealDevice/Private/Devices/LiveLinkUnrealDevice.h, строка 29 · function

```
ULiveLinkUnrealDeviceSettings::ULiveLinkUnrealDeviceSettings()
```

AST · строки 29–32

```
31 Записывает в DisplayName значение NSLOCTEXT("LiveLinkUnrealDevice", "DefaultDisplayName", "Unreal Editor").ToString()
```

<a id="sym-77943"></a>

## ULiveLinkUnrealDevice::GetSettings

Plugins/Animation/LiveLinkUnrealDevice/Source/LiveLinkUnrealDevice/Private/Devices/LiveLinkUnrealDevice.h, строка 67 · function

```
ULiveLinkUnrealDeviceSettings * ULiveLinkUnrealDevice::GetSettings()
```

AST · строки 67–67

```
67 Возвращает GetDeviceSettings<ULiveLinkUnrealDeviceSettings>()
```

<a id="sym-77944"></a>

## ULiveLinkUnrealDevice::GetSettings

Plugins/Animation/LiveLinkUnrealDevice/Source/LiveLinkUnrealDevice/Private/Devices/LiveLinkUnrealDevice.h, строка 68 · function

```
const ULiveLinkUnrealDeviceSettings * ULiveLinkUnrealDevice::GetSettings() const
```

AST · строки 68–68

```
68 Возвращает GetDeviceSettings<ULiveLinkUnrealDeviceSettings>()
```

<a id="sym-77945"></a>

## ULiveLinkUnrealDevice::GetSettingsClass

Plugins/Animation/LiveLinkUnrealDevice/Source/LiveLinkUnrealDevice/Private/Devices/LiveLinkUnrealDevice.h, строка 72 · function

```
TSubclassOf<ULiveLinkDeviceSettings> ULiveLinkUnrealDevice::GetSettingsClass() const
```

Возвращает результат ULiveLinkUnrealDeviceSettings::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 72–72

```
72 Возвращает ULiveLinkUnrealDeviceSettings::StaticClass()
```

<a id="sym-77946"></a>

## ULiveLinkUnrealDevice::GetDeviceHealth

Plugins/Animation/LiveLinkUnrealDevice/Source/LiveLinkUnrealDevice/Private/Devices/LiveLinkUnrealDevice.h, строка 74 · prototype

```
EDeviceHealth ULiveLinkUnrealDevice::GetDeviceHealth() const
```

[Разбор связанной реализации](symbols-0078.md#sym-77919)

<a id="sym-77947"></a>

## ULiveLinkUnrealDevice::GetHealthText

Plugins/Animation/LiveLinkUnrealDevice/Source/LiveLinkUnrealDevice/Private/Devices/LiveLinkUnrealDevice.h, строка 75 · prototype

```
FText ULiveLinkUnrealDevice::GetHealthText() const
```

[Разбор связанной реализации](symbols-0078.md#sym-77920)

<a id="sym-77948"></a>

## ULiveLinkUnrealDevice::OnDeviceAdded

Plugins/Animation/LiveLinkUnrealDevice/Source/LiveLinkUnrealDevice/Private/Devices/LiveLinkUnrealDevice.h, строка 77 · prototype

```
void ULiveLinkUnrealDevice::OnDeviceAdded()
```

[Разбор связанной реализации](symbols-0078.md#sym-77922)

<a id="sym-77949"></a>

## ULiveLinkUnrealDevice::OnDeviceRemoved

Plugins/Animation/LiveLinkUnrealDevice/Source/LiveLinkUnrealDevice/Private/Devices/LiveLinkUnrealDevice.h, строка 78 · prototype

```
void ULiveLinkUnrealDevice::OnDeviceRemoved()
```

[Разбор связанной реализации](symbols-0078.md#sym-77923)

<a id="sym-77950"></a>

## ULiveLinkUnrealDevice::OnSettingChanged

Plugins/Animation/LiveLinkUnrealDevice/Source/LiveLinkUnrealDevice/Private/Devices/LiveLinkUnrealDevice.h, строка 79 · prototype

```
void ULiveLinkUnrealDevice::OnSettingChanged(const FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0078.md#sym-77924)

<a id="sym-77951"></a>

## ULiveLinkUnrealDevice::GetConnectionStatus_Implementation

Plugins/Animation/LiveLinkUnrealDevice/Source/LiveLinkUnrealDevice/Private/Devices/LiveLinkUnrealDevice.h, строка 84 · prototype

```
ELiveLinkDeviceConnectionStatus ULiveLinkUnrealDevice::GetConnectionStatus_Implementation() const
```

[Разбор связанной реализации](symbols-0078.md#sym-77925)

<a id="sym-77952"></a>

## ULiveLinkUnrealDevice::GetHardwareId_Implementation

Plugins/Animation/LiveLinkUnrealDevice/Source/LiveLinkUnrealDevice/Private/Devices/LiveLinkUnrealDevice.h, строка 85 · prototype

```
FString ULiveLinkUnrealDevice::GetHardwareId_Implementation() const
```

[Разбор связанной реализации](symbols-0078.md#sym-77926)

<a id="sym-77953"></a>

## ULiveLinkUnrealDevice::SetHardwareId_Implementation

Plugins/Animation/LiveLinkUnrealDevice/Source/LiveLinkUnrealDevice/Private/Devices/LiveLinkUnrealDevice.h, строка 86 · prototype

```
bool ULiveLinkUnrealDevice::SetHardwareId_Implementation(const FString & InHardwareID)
```

[Разбор связанной реализации](symbols-0078.md#sym-77927)

<a id="sym-77954"></a>

## ULiveLinkUnrealDevice::Connect_Implementation

Plugins/Animation/LiveLinkUnrealDevice/Source/LiveLinkUnrealDevice/Private/Devices/LiveLinkUnrealDevice.h, строка 87 · prototype

```
bool ULiveLinkUnrealDevice::Connect_Implementation()
```

[Разбор связанной реализации](symbols-0078.md#sym-77928)

<a id="sym-77955"></a>

## ULiveLinkUnrealDevice::Disconnect_Implementation

Plugins/Animation/LiveLinkUnrealDevice/Source/LiveLinkUnrealDevice/Private/Devices/LiveLinkUnrealDevice.h, строка 88 · prototype

```
bool ULiveLinkUnrealDevice::Disconnect_Implementation()
```

[Разбор связанной реализации](symbols-0078.md#sym-77929)

<a id="sym-77956"></a>

## ULiveLinkUnrealDevice::SetConnectionStatus

Plugins/Animation/LiveLinkUnrealDevice/Source/LiveLinkUnrealDevice/Private/Devices/LiveLinkUnrealDevice.h, строка 90 · prototype

```
void ULiveLinkUnrealDevice::SetConnectionStatus(ELiveLinkDeviceConnectionStatus InStatus)
```

[Разбор связанной реализации](symbols-0078.md#sym-77930)

<a id="sym-77957"></a>

## ULiveLinkUnrealDevice::StartRecording_Implementation

Plugins/Animation/LiveLinkUnrealDevice/Source/LiveLinkUnrealDevice/Private/Devices/LiveLinkUnrealDevice.h, строка 95 · prototype

```
bool ULiveLinkUnrealDevice::StartRecording_Implementation()
```

[Разбор связанной реализации](symbols-0078.md#sym-77931)

<a id="sym-77958"></a>

## ULiveLinkUnrealDevice::StopRecording_Implementation

Plugins/Animation/LiveLinkUnrealDevice/Source/LiveLinkUnrealDevice/Private/Devices/LiveLinkUnrealDevice.h, строка 96 · prototype

```
bool ULiveLinkUnrealDevice::StopRecording_Implementation()
```

[Разбор связанной реализации](symbols-0078.md#sym-77932)

<a id="sym-77959"></a>

## ULiveLinkUnrealDevice::IsRecording_Implementation

Plugins/Animation/LiveLinkUnrealDevice/Source/LiveLinkUnrealDevice/Private/Devices/LiveLinkUnrealDevice.h, строка 97 · prototype

```
bool ULiveLinkUnrealDevice::IsRecording_Implementation() const
```

[Разбор связанной реализации](symbols-0078.md#sym-77933)

<a id="sym-77960"></a>

## ULiveLinkUnrealDevice::GetHealth

Plugins/Animation/LiveLinkUnrealDevice/Source/LiveLinkUnrealDevice/Private/Devices/LiveLinkUnrealDevice.h, строка 101 · prototype

```
TPair<EDeviceHealth,FText> ULiveLinkUnrealDevice::GetHealth() const
```

[Разбор связанной реализации](symbols-0078.md#sym-77921)

<a id="sym-77961"></a>

## ULiveLinkUnrealDevice::HandleSlateNameChanged

Plugins/Animation/LiveLinkUnrealDevice/Source/LiveLinkUnrealDevice/Private/Devices/LiveLinkUnrealDevice.h, строка 104 · prototype

```
void ULiveLinkUnrealDevice::HandleSlateNameChanged(FStringView InSlateName)
```

[Разбор связанной реализации](symbols-0078.md#sym-77934)

Комментарий исходника

```
Take Recorder event handlers.
```

<a id="sym-77962"></a>

## ULiveLinkUnrealDevice::HandleTakeNumberChanged

Plugins/Animation/LiveLinkUnrealDevice/Source/LiveLinkUnrealDevice/Private/Devices/LiveLinkUnrealDevice.h, строка 105 · prototype

```
void ULiveLinkUnrealDevice::HandleTakeNumberChanged(int32 InTakeNumber)
```

[Разбор связанной реализации](symbols-0078.md#sym-77935)

<a id="sym-77963"></a>

## ULiveLinkUnrealDevice::HandleMessageCatchall

Plugins/Animation/LiveLinkUnrealDevice/Source/LiveLinkUnrealDevice/Private/Devices/LiveLinkUnrealDevice.h, строка 108 · prototype

```
void ULiveLinkUnrealDevice::HandleMessageCatchall(const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & InContext)
```

[Разбор связанной реализации](symbols-0078.md#sym-77936)

Комментарий исходника

```
Message bus event handlers.
```

<a id="sym-77964"></a>

## ULiveLinkUnrealDevice::HandleMessageBusNotification

Plugins/Animation/LiveLinkUnrealDevice/Source/LiveLinkUnrealDevice/Private/Devices/LiveLinkUnrealDevice.h, строка 109 · prototype

```
void ULiveLinkUnrealDevice::HandleMessageBusNotification(const FMessageBusNotification & InNotification)
```

[Разбор связанной реализации](symbols-0078.md#sym-77937)

<a id="sym-77965"></a>

## ULiveLinkUnrealDevice::Connect

Plugins/Animation/LiveLinkUnrealDevice/Source/LiveLinkUnrealDevice/Private/Devices/LiveLinkUnrealDevice.h, строка 112 · prototype

```
void ULiveLinkUnrealDevice::Connect()
```

[Разбор связанной реализации](symbols-0078.md#sym-77938)

Комментарий исходника

```
Attempts to connect to the configured `ClientId`.
```

<a id="sym-77966"></a>

## ULiveLinkUnrealDevice::Disconnect

Plugins/Animation/LiveLinkUnrealDevice/Source/LiveLinkUnrealDevice/Private/Devices/LiveLinkUnrealDevice.h, строка 115 · prototype

```
void ULiveLinkUnrealDevice::Disconnect()
```

[Разбор связанной реализации](symbols-0078.md#sym-77939)

Комментарий исходника

```
Sends a close message connected editor client (if any).
```

<a id="sym-77967"></a>

## ULiveLinkUnrealDevice::OnDisconnect

Plugins/Animation/LiveLinkUnrealDevice/Source/LiveLinkUnrealDevice/Private/Devices/LiveLinkUnrealDevice.h, строка 118 · prototype

```
void ULiveLinkUnrealDevice::OnDisconnect()
```

[Разбор связанной реализации](symbols-0078.md#sym-77940)

Комментарий исходника

```
Called to perform cleanup and state transitions for both expected and unexpected disconnections.
```

<a id="sym-77968"></a>

## FLiveLinkHubUnrealDeviceAuxManager::FLiveLinkHubUnrealDeviceAuxManager

Plugins/Animation/LiveLinkUnrealDevice/Source/LiveLinkUnrealDevice/Private/LiveLinkHubUnrealDeviceAux.cpp, строка 14 · function

```
FLiveLinkHubUnrealDeviceAuxManager::FLiveLinkHubUnrealDeviceAuxManager()
```

AST · строки 14–28

```
16 Объявляет — FMessageEndpointBuilder EndpointBuilder = FMessageEndpointBuilder("LiveLinkHubTakeRecorderAuxHandler");
17 Записывает в MessageEndpoint значение EndpointBuilder .Handling<FLiveLinkTakeRecorderCmd_SetSlateName>(this, &FLiveLinkHubUnrealDeviceAuxManager::HandleSetSlateName) .Handling<FLiveLinkTakeRecorderCmd_SetTakeNumber>(this, &FLiveLinkHubUnrealDeviceAuxManager::HandleSetTakeNumber) .Handling<FLiveLinkTakeRecorderCmd_StartRecording>(this, &FLiveLinkHubUnrealDeviceAuxManager::HandleStartRecording) .Handling<FLiveLinkTakeRecorderCmd_StopRecording>(this, &FLiveLinkHubUnrealDeviceAuxManager::HandleStopRecording) .Handling<FLiveLinkHubAuxChannelCloseMessage>(this, &FLiveLinkHubUnrealDeviceAuxManager::HandleAuxClose) .ReceivingOnThread(ENamedThreads::GameThread) .Build()
26 Вызывает RegisterRequestHandler()
27 Вызывает RegisterTakeRecorderDelegates()
```

<a id="sym-77969"></a>

## FLiveLinkHubUnrealDeviceAuxManager::~FLiveLinkHubUnrealDeviceAuxManager

Plugins/Animation/LiveLinkUnrealDevice/Source/LiveLinkUnrealDevice/Private/LiveLinkHubUnrealDeviceAux.cpp, строка 31 · function

```
FLiveLinkHubUnrealDeviceAuxManager::~FLiveLinkHubUnrealDeviceAuxManager()
```

AST · строки 31–50

```
33 Объявляет — ILiveLinkHubMessagingModule* HubMessagingModule = FModuleManager::Get().GetModulePtr<ILiveLinkHubMessagingModule>("LiveLinkHubMessaging");
34 Если (HubMessagingModule)
36   Вызывает HubMessagingModule->UnregisterAuxChannelRequestHandler<FLiveLinkUnrealDeviceAuxChannelRequestMessage>()
39 Вызывает UTakeMetaData::OnTakeSlateChanged().RemoveAll(this)
40 Вызывает UTakeMetaData::OnTakeNumberChanged().RemoveAll(this)
42 Если (GEngine)
44   Если (UTakeRecorderSubsystem* TakeRecorder = GEngine->GetEngineSubsystem<UTakeRecorderSubsystem>())
46     Вызывает TakeRecorder->GetOnRecordingStartedEvent().RemoveAll(this)
47     Вызывает TakeRecorder->GetOnRecordingStoppedEvent().RemoveAll(this)
```

<a id="sym-77970"></a>

## FLiveLinkHubUnrealDeviceAuxManager::RegisterRequestHandler

Plugins/Animation/LiveLinkUnrealDevice/Source/LiveLinkUnrealDevice/Private/LiveLinkHubUnrealDeviceAux.cpp, строка 53 · function

```
void FLiveLinkHubUnrealDeviceAuxManager::RegisterRequestHandler()
```

AST · строки 53–100

```
55 Объявляет — ILiveLinkHubMessagingModule& HubMessagingModule = FModuleManager::Get().GetModuleChecked<ILiveLinkHubMessagingModule>("LiveLinkHubMessaging");
58 Вызывает HubMessagingModule.RegisterAuxChannelRequestHandler<FLiveLinkUnrealDeviceAuxChannelRequestMessage>( [this] ( const FLiveLinkUnrealDeviceAuxChannelRequestMessage& InRequest, const TSharedRef<IMessageContext, ESPMode::ThreadSafe>& InContext ) { UE_LOGFMT(LogLiveLinkUnrealDevice, Log, "Received Take Recorder channel request from {Sender}", InContext->GetSender().ToString()); const FGuid& ChannelId = InRequest.ChannelId; if (FMessageAddress* ExistingAddress = ChannelToAddress.Find(ChannelId)) { // Shouldn't happen.
				UE_LOGFMT(LogLiveLinkUnrealDevice, Warning, "Duplicate channel ID {ChannelId} ({ExistingAddress})",
					ChannelId.ToString(), ExistingAddress->ToString());

				AddressToChannel.Remove(*ExistingAddress);
				ChannelToAddress.Remove(ChannelId);
			}

			if (FGuid* ExistingChannel = AddressToChannel.Find(InContext->GetSender()))
			{
				// Shouldn't happen. UE_LOGFMT(LogLiveLinkUnrealDevice, Warning, "Duplicate aux address {SenderAddress} ({ExistingChannel})", InContext->GetSender().ToString(), ExistingChannel->ToString()); ChannelToAddress.Remove(*ExistingChannel); AddressToChannel.Remove(InContext->GetSender()); } ChannelToAddress.Add(ChannelId, InContext->GetSender()); AddressToChannel.Add(InContext->GetSender(), ChannelId); FLiveLinkHubAuxChannelAcceptMessage* AcceptMessage = FMessageEndpoint::MakeMessage<FLiveLinkHubAuxChannelAcceptMessage>(); AcceptMessage->ChannelId = ChannelId; MessageEndpoint->Send(AcceptMessage, EMessageFlags::Reliable, {}, nullptr, { InContext->GetSender() }, FTimespan::Zero(), FDateTime::MaxValue()); } )
```

<a id="sym-77971"></a>

## FLiveLinkHubUnrealDeviceAuxManager::RegisterRequestHandler::__anon1b51332a0102

Plugins/Animation/LiveLinkUnrealDevice/Source/LiveLinkUnrealDevice/Private/LiveLinkHubUnrealDeviceAux.cpp, строка 64 · function

```
FLiveLinkHubUnrealDeviceAuxManager::RegisterRequestHandler::__anon1b51332a0102( const FLiveLinkUnrealDeviceAuxChannelRequestMessage& InRequest, const TSharedRef<IMessageContext, ESPMode::ThreadSafe>& InContext )
```

Лямбда AST · строки 64–98

```
59 Захват лямбды — [this]
65 Вызывает UE_LOGFMT(LogLiveLinkUnrealDevice, Log, "Received Take Recorder channel request from {Sender}", InContext->GetSender().ToString())
68 Объявляет — const FGuid& ChannelId = InRequest.ChannelId;
70 Если (FMessageAddress* ExistingAddress = ChannelToAddress.Find(ChannelId))
73   Вызывает UE_LOGFMT(LogLiveLinkUnrealDevice, Warning, "Duplicate channel ID {ChannelId} ({ExistingAddress})", ChannelId.ToString(), ExistingAddress->ToString())
76   Вызывает AddressToChannel.Remove(*ExistingAddress)
77   Вызывает ChannelToAddress.Remove(ChannelId)
80 Если (FGuid* ExistingChannel = AddressToChannel.Find(InContext->GetSender()))
83   Вызывает UE_LOGFMT(LogLiveLinkUnrealDevice, Warning, "Duplicate aux address {SenderAddress} ({ExistingChannel})", InContext->GetSender().ToString(), ExistingChannel->ToString())
86   Вызывает ChannelToAddress.Remove(*ExistingChannel)
87   Вызывает AddressToChannel.Remove(InContext->GetSender())
90 Вызывает ChannelToAddress.Add(ChannelId, InContext->GetSender())
91 Вызывает AddressToChannel.Add(InContext->GetSender(), ChannelId)
93 Объявляет — FLiveLinkHubAuxChannelAcceptMessage* AcceptMessage = FMessageEndpoint::MakeMessage<FLiveLinkHubAuxChannelAcceptMessage>();
95 Записывает в AcceptMessage->ChannelId значение ChannelId
96 Вызывает MessageEndpoint->Send(AcceptMessage, EMessageFlags::Reliable, {}, nullptr, { InContext->GetSender() }, FTimespan::Zero(), FDateTime::MaxValue())
```

<a id="sym-77972"></a>

## FLiveLinkHubUnrealDeviceAuxManager::RegisterTakeRecorderDelegates

Plugins/Animation/LiveLinkUnrealDevice/Source/LiveLinkUnrealDevice/Private/LiveLinkHubUnrealDeviceAux.cpp, строка 103 · function

```
void FLiveLinkHubUnrealDeviceAuxManager::RegisterTakeRecorderDelegates()
```

AST · строки 103–113

```
105 Если (UTakeRecorderSubsystem* TakeRecorder = GEngine->GetEngineSubsystem<UTakeRecorderSubsystem>(); ensure(TakeRecorder))
107   Вызывает TakeRecorder->GetOnRecordingStartedEvent().AddRaw(this, &FLiveLinkHubUnrealDeviceAuxManager::OnRecordingStarted)
108   Вызывает TakeRecorder->GetOnRecordingStoppedEvent().AddRaw(this, &FLiveLinkHubUnrealDeviceAuxManager::OnRecordingStopped)
111 Вызывает UTakeMetaData::OnTakeSlateChanged().AddRaw(this, &FLiveLinkHubUnrealDeviceAuxManager::OnSlateNameChanged)
112 Вызывает UTakeMetaData::OnTakeNumberChanged().AddRaw(this, &FLiveLinkHubUnrealDeviceAuxManager::OnTakeNumberChanged)
```

<a id="sym-77973"></a>

## FLiveLinkHubUnrealDeviceAuxManager::IsKnownSender

Plugins/Animation/LiveLinkUnrealDevice/Source/LiveLinkUnrealDevice/Private/LiveLinkHubUnrealDeviceAux.cpp, строка 116 · function

```
bool FLiveLinkHubUnrealDeviceAuxManager::IsKnownSender(const FMessageAddress & InAddress) const
```

AST · строки 116–125

```
118 Если (AddressToChannel.Contains(InAddress))
120   Возвращает true
123 Вызывает UE_LOGFMT(LogLiveLinkUnrealDevice, Warning, "Message from unknown sender {Sender} will be ignored", InAddress.ToString())
124 Возвращает false
```

<a id="sym-77974"></a>

## FLiveLinkHubUnrealDeviceAuxManager::HandleAuxClose

Plugins/Animation/LiveLinkUnrealDevice/Source/LiveLinkUnrealDevice/Private/LiveLinkHubUnrealDeviceAux.cpp, строка 128 · function

```
void FLiveLinkHubUnrealDeviceAuxManager::HandleAuxClose(const FLiveLinkHubAuxChannelCloseMessage & InMessage,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & InContext)
```

AST · строки 128–171

```
133 Вызывает UE_LOGFMT(LogLiveLinkUnrealDevice, Log, "Received channel close from {Sender}", InContext->GetSender().ToString())
135 Если (!IsKnownSender(InContext->GetSender()))
137   Завершает вызов без значения
140 Если (FGuid* ExistingChannel = AddressToChannel.Find(InContext->GetSender()))
142   Если (*ExistingChannel != InMessage.ChannelId)
144     Вызывает UE_LOGFMT(LogLiveLinkUnrealDevice, Warning, "Channel close has wrong ID {ChannelId} (expected {ExistingId})", InMessage.ChannelId.ToString(), ExistingChannel->ToString())
148   Вызывает AddressToChannel.Remove(InContext->GetSender())
150 Иначе
153   Вызывает UE_LOGFMT(LogLiveLinkUnrealDevice, Warning, "Channel with address {Sender} not found", InContext->GetSender().ToString())
156 Если (FMessageAddress* ExistingAddress = ChannelToAddress.Find(InMessage.ChannelId))
158   Если (*ExistingAddress != InContext->GetSender())
160     Вызывает UE_LOGFMT(LogLiveLinkUnrealDevice, Warning, "Channel close not from expected sender {ExistingAddress}", ExistingAddress->ToString())
164   Вызывает ChannelToAddress.Remove(InMessage.ChannelId)
166 Иначе
169   Вызывает UE_LOGFMT(LogLiveLinkUnrealDevice, Warning, "Channel with ID {ChannelId} not found", InMessage.ChannelId.ToString())
```

<a id="sym-77975"></a>

## FLiveLinkHubUnrealDeviceAuxManager::HandleSetSlateName

Plugins/Animation/LiveLinkUnrealDevice/Source/LiveLinkUnrealDevice/Private/LiveLinkHubUnrealDeviceAux.cpp, строка 174 · function

```
void FLiveLinkHubUnrealDeviceAuxManager::HandleSetSlateName(const FLiveLinkTakeRecorderCmd_SetSlateName & InCmd,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & InContext)
```

AST · строки 174–193

```
179 Вызывает UE_LOGFMT(LogLiveLinkUnrealDevice, Log, "Received SetSlateName from {Sender}", InContext->GetSender().ToString())
181 Если (!IsKnownSender(InContext->GetSender()))
183   Завершает вызов без значения
186 Если (UTakeRecorderSubsystem* TakeRecorder = GEngine->GetEngineSubsystem<UTakeRecorderSubsystem>(); ensure(TakeRecorder))
189   Записывает в SlateNameChangeSource значение InContext->GetSender()
190   Вызывает TakeRecorder->SetSlateName(InCmd.SlateName)
191   Вызывает SlateNameChangeSource.Reset()
```

<a id="sym-77976"></a>

## FLiveLinkHubUnrealDeviceAuxManager::HandleSetTakeNumber

Plugins/Animation/LiveLinkUnrealDevice/Source/LiveLinkUnrealDevice/Private/LiveLinkHubUnrealDeviceAux.cpp, строка 196 · function

```
void FLiveLinkHubUnrealDeviceAuxManager::HandleSetTakeNumber(const FLiveLinkTakeRecorderCmd_SetTakeNumber & InCmd,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & InContext)
```

AST · строки 196–215

```
201 Вызывает UE_LOGFMT(LogLiveLinkUnrealDevice, Log, "Received SetTakeNumber from {Sender}", InContext->GetSender().ToString())
203 Если (!IsKnownSender(InContext->GetSender()))
205   Завершает вызов без значения
208 Если (UTakeRecorderSubsystem* TakeRecorder = GEngine->GetEngineSubsystem<UTakeRecorderSubsystem>(); ensure(TakeRecorder))
211   Записывает в TakeNumberChangeSource значение InContext->GetSender()
212   Вызывает TakeRecorder->SetTakeNumber(InCmd.TakeNumber)
213   Вызывает TakeNumberChangeSource.Reset()
```

<a id="sym-77977"></a>

## FLiveLinkHubUnrealDeviceAuxManager::HandleStartRecording

Plugins/Animation/LiveLinkUnrealDevice/Source/LiveLinkUnrealDevice/Private/LiveLinkHubUnrealDeviceAux.cpp, строка 218 · function

```
void FLiveLinkHubUnrealDeviceAuxManager::HandleStartRecording(const FLiveLinkTakeRecorderCmd_StartRecording & InCmd,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & InContext)
```

AST · строки 218–240

```
223 Вызывает UE_LOGFMT(LogLiveLinkUnrealDevice, Log, "Received StartRecording from {Sender}", InContext->GetSender().ToString())
225 Если (!IsKnownSender(InContext->GetSender()))
227   Завершает вызов без значения
230 Если (UTakeRecorderSubsystem* TakeRecorder = GEngine->GetEngineSubsystem<UTakeRecorderSubsystem>(); ensure(TakeRecorder))
234   Записывает в SlateNameChangeSource значение InContext->GetSender()
235   Записывает в TakeNumberChangeSource значение InContext->GetSender()
236   Вызывает TakeRecorder->StartRecording()
237   Вызывает SlateNameChangeSource.Reset()
238   Вызывает TakeNumberChangeSource.Reset()
```

<a id="sym-77978"></a>

## FLiveLinkHubUnrealDeviceAuxManager::HandleStopRecording

Plugins/Animation/LiveLinkUnrealDevice/Source/LiveLinkUnrealDevice/Private/LiveLinkHubUnrealDeviceAux.cpp, строка 243 · function

```
void FLiveLinkHubUnrealDeviceAuxManager::HandleStopRecording(const FLiveLinkTakeRecorderCmd_StopRecording & InCmd,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & InContext)
```

AST · строки 243–266

```
248 Вызывает UE_LOGFMT(LogLiveLinkUnrealDevice, Log, "Received StopRecording from {Sender}", InContext->GetSender().ToString())
250 Если (!IsKnownSender(InContext->GetSender()))
252   Завершает вызов без значения
255 Если (UTakeRecorderSubsystem* TakeRecorder = GEngine->GetEngineSubsystem<UTakeRecorderSubsystem>(); ensure(TakeRecorder))
260   Записывает в SlateNameChangeSource значение InContext->GetSender()
261   Записывает в TakeNumberChangeSource значение InContext->GetSender()
262   Вызывает TakeRecorder->StopRecording()
263   Вызывает SlateNameChangeSource.Reset()
264   Вызывает TakeNumberChangeSource.Reset()
```

<a id="sym-77979"></a>

## FLiveLinkHubUnrealDeviceAuxManager::OnRecordingStarted

Plugins/Animation/LiveLinkUnrealDevice/Source/LiveLinkUnrealDevice/Private/LiveLinkHubUnrealDeviceAux.cpp, строка 269 · function

```
void FLiveLinkHubUnrealDeviceAuxManager::OnRecordingStarted(UTakeRecorder * InRecorder)
```

AST · строки 269–273

```
271 Объявляет — FLiveLinkTakeRecorderEvent_RecordingStarted* EventMessage = FMessageEndpoint::MakeMessage<FLiveLinkTakeRecorderEvent_RecordingStarted>();
272 Вызывает BroadcastToChannels(EventMessage, FLiveLinkTakeRecorderEvent_RecordingStarted::StaticStruct())
```

<a id="sym-77980"></a>

## FLiveLinkHubUnrealDeviceAuxManager::OnRecordingStopped

Plugins/Animation/LiveLinkUnrealDevice/Source/LiveLinkUnrealDevice/Private/LiveLinkHubUnrealDeviceAux.cpp, строка 276 · function

```
void FLiveLinkHubUnrealDeviceAuxManager::OnRecordingStopped(UTakeRecorder * InRecorder)
```

AST · строки 276–280

```
278 Объявляет — FLiveLinkTakeRecorderEvent_RecordingStopped* EventMessage = FMessageEndpoint::MakeMessage<FLiveLinkTakeRecorderEvent_RecordingStopped>();
279 Вызывает BroadcastToChannels(EventMessage, FLiveLinkTakeRecorderEvent_RecordingStopped::StaticStruct())
```

<a id="sym-77981"></a>

## FLiveLinkHubUnrealDeviceAuxManager::OnSlateNameChanged

Plugins/Animation/LiveLinkUnrealDevice/Source/LiveLinkUnrealDevice/Private/LiveLinkHubUnrealDeviceAux.cpp, строка 283 · function

```
void FLiveLinkHubUnrealDeviceAuxManager::OnSlateNameChanged(const FString & InSlateName,UTakeMetaData * InTakeMetaData)
```

AST · строки 283–291

```
285 Вызывает UE_LOGFMT(LogLiveLinkUnrealDevice, Log, "Slate name changed to \"{SlateName}\", broadcasting to channels", InSlateName)
288 Объявляет — FLiveLinkTakeRecorderCmd_SetSlateName* Message = FMessageEndpoint::MakeMessage<FLiveLinkTakeRecorderCmd_SetSlateName>();
289 Записывает в Message->SlateName значение InSlateName
290 Вызывает BroadcastToChannels(Message, FLiveLinkTakeRecorderCmd_SetSlateName::StaticStruct(), SlateNameChangeSource)
```

<a id="sym-77982"></a>

## FLiveLinkHubUnrealDeviceAuxManager::OnTakeNumberChanged

Plugins/Animation/LiveLinkUnrealDevice/Source/LiveLinkUnrealDevice/Private/LiveLinkHubUnrealDeviceAux.cpp, строка 294 · function

```
void FLiveLinkHubUnrealDeviceAuxManager::OnTakeNumberChanged(int32 InTakeNumber,UTakeMetaData * InTakeMetaData)
```

AST · строки 294–302

```
296 Вызывает UE_LOGFMT(LogLiveLinkUnrealDevice, Log, "Take number changed to {TakeNumber}, broadcasting to channels", InTakeNumber)
299 Объявляет — FLiveLinkTakeRecorderCmd_SetTakeNumber* Message = FMessageEndpoint::MakeMessage<FLiveLinkTakeRecorderCmd_SetTakeNumber>();
300 Записывает в Message->TakeNumber значение InTakeNumber
301 Вызывает BroadcastToChannels(Message, FLiveLinkTakeRecorderCmd_SetTakeNumber::StaticStruct(), TakeNumberChangeSource)
```

<a id="sym-77983"></a>

## FLiveLinkHubUnrealDeviceAuxManager::BroadcastToChannels

Plugins/Animation/LiveLinkUnrealDevice/Source/LiveLinkUnrealDevice/Private/LiveLinkHubUnrealDeviceAux.cpp, строка 305 · function

```
void FLiveLinkHubUnrealDeviceAuxManager::BroadcastToChannels(void * InMessage,UScriptStruct * InTypeInfo,const TOptional<FMessageAddress> & InExclude)
```

AST · строки 305–324

```
311 Объявляет — TArray<FMessageAddress> Recipients;
312 Вызывает Recipients.Reserve(ChannelToAddress.Num())
314 Перебор — for (const TPair<FGuid, FMessageAddress>& Pair : ChannelToAddress)
316   Если (!InExclude.IsSet() || Pair.Value != InExclude.GetValue())
318     Вызывает Recipients.Add(Pair.Value)
322 Вызывает MessageEndpoint->Send(InMessage, InTypeInfo, EMessageFlags::Reliable, {}, nullptr, Recipients, FTimespan::Zero(), FDateTime::MaxValue())
```

<a id="sym-77984"></a>

## FLiveLinkHubUnrealDeviceAuxManager::FLiveLinkHubUnrealDeviceAuxManager

Plugins/Animation/LiveLinkUnrealDevice/Source/LiveLinkUnrealDevice/Private/LiveLinkHubUnrealDeviceAux.h, строка 29 · prototype

```
FLiveLinkHubUnrealDeviceAuxManager::FLiveLinkHubUnrealDeviceAuxManager()
```

[Разбор связанной реализации](symbols-0078.md#sym-77968)

<a id="sym-77985"></a>

## FLiveLinkHubUnrealDeviceAuxManager::~FLiveLinkHubUnrealDeviceAuxManager

Plugins/Animation/LiveLinkUnrealDevice/Source/LiveLinkUnrealDevice/Private/LiveLinkHubUnrealDeviceAux.h, строка 30 · prototype

```
FLiveLinkHubUnrealDeviceAuxManager::~FLiveLinkHubUnrealDeviceAuxManager()
```

[Разбор связанной реализации](symbols-0078.md#sym-77969)

<a id="sym-77986"></a>

## FLiveLinkHubUnrealDeviceAuxManager::RegisterRequestHandler

Plugins/Animation/LiveLinkUnrealDevice/Source/LiveLinkUnrealDevice/Private/LiveLinkHubUnrealDeviceAux.h, строка 34 · prototype

```
void FLiveLinkHubUnrealDeviceAuxManager::RegisterRequestHandler()
```

[Разбор связанной реализации](symbols-0078.md#sym-77970)

Комментарий исходника

```
Init helpers
```

<a id="sym-77987"></a>

## FLiveLinkHubUnrealDeviceAuxManager::RegisterTakeRecorderDelegates

Plugins/Animation/LiveLinkUnrealDevice/Source/LiveLinkUnrealDevice/Private/LiveLinkHubUnrealDeviceAux.h, строка 35 · prototype

```
void FLiveLinkHubUnrealDeviceAuxManager::RegisterTakeRecorderDelegates()
```

[Разбор связанной реализации](symbols-0078.md#sym-77972)

<a id="sym-77988"></a>

## FLiveLinkHubUnrealDeviceAuxManager::OnRecordingStarted

Plugins/Animation/LiveLinkUnrealDevice/Source/LiveLinkUnrealDevice/Private/LiveLinkHubUnrealDeviceAux.h, строка 38 · prototype

```
void FLiveLinkHubUnrealDeviceAuxManager::OnRecordingStarted(UTakeRecorder * InRecorder)
```

[Разбор связанной реализации](symbols-0078.md#sym-77979)

Комментарий исходника

```
Take Recorder event handlers
```

<a id="sym-77989"></a>

## FLiveLinkHubUnrealDeviceAuxManager::OnRecordingStopped

Plugins/Animation/LiveLinkUnrealDevice/Source/LiveLinkUnrealDevice/Private/LiveLinkHubUnrealDeviceAux.h, строка 39 · prototype

```
void FLiveLinkHubUnrealDeviceAuxManager::OnRecordingStopped(UTakeRecorder * InRecorder)
```

[Разбор связанной реализации](symbols-0078.md#sym-77980)

<a id="sym-77990"></a>

## FLiveLinkHubUnrealDeviceAuxManager::OnSlateNameChanged

Plugins/Animation/LiveLinkUnrealDevice/Source/LiveLinkUnrealDevice/Private/LiveLinkHubUnrealDeviceAux.h, строка 40 · prototype

```
void FLiveLinkHubUnrealDeviceAuxManager::OnSlateNameChanged(const FString & InSlateName,UTakeMetaData * InTakeMetaData)
```

[Разбор связанной реализации](symbols-0078.md#sym-77981)

<a id="sym-77991"></a>

## FLiveLinkHubUnrealDeviceAuxManager::OnTakeNumberChanged

Plugins/Animation/LiveLinkUnrealDevice/Source/LiveLinkUnrealDevice/Private/LiveLinkHubUnrealDeviceAux.h, строка 41 · prototype

```
void FLiveLinkHubUnrealDeviceAuxManager::OnTakeNumberChanged(int32 InTakeNumber,UTakeMetaData * InTakeMetaData)
```

[Разбор связанной реализации](symbols-0078.md#sym-77982)

<a id="sym-77992"></a>

## FLiveLinkHubUnrealDeviceAuxManager::IsKnownSender

Plugins/Animation/LiveLinkUnrealDevice/Source/LiveLinkUnrealDevice/Private/LiveLinkHubUnrealDeviceAux.h, строка 44 · prototype

```
bool FLiveLinkHubUnrealDeviceAuxManager::IsKnownSender(const FMessageAddress & InAddress) const
```

[Разбор связанной реализации](symbols-0078.md#sym-77973)

Комментарий исходника

```
Message handlers
```

<a id="sym-77993"></a>

## FLiveLinkHubUnrealDeviceAuxManager::HandleAuxClose

Plugins/Animation/LiveLinkUnrealDevice/Source/LiveLinkUnrealDevice/Private/LiveLinkHubUnrealDeviceAux.h, строка 46 · prototype

```
void FLiveLinkHubUnrealDeviceAuxManager::HandleAuxClose(const FLiveLinkHubAuxChannelCloseMessage & InMessage,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & InContext)
```

[Разбор связанной реализации](symbols-0078.md#sym-77974)

<a id="sym-77994"></a>

## FLiveLinkHubUnrealDeviceAuxManager::HandleSetSlateName

Plugins/Animation/LiveLinkUnrealDevice/Source/LiveLinkUnrealDevice/Private/LiveLinkHubUnrealDeviceAux.h, строка 48 · prototype

```
void FLiveLinkHubUnrealDeviceAuxManager::HandleSetSlateName(const FLiveLinkTakeRecorderCmd_SetSlateName & InCmd,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & InContext)
```

[Разбор связанной реализации](symbols-0078.md#sym-77975)

<a id="sym-77995"></a>

## FLiveLinkHubUnrealDeviceAuxManager::HandleSetTakeNumber

Plugins/Animation/LiveLinkUnrealDevice/Source/LiveLinkUnrealDevice/Private/LiveLinkHubUnrealDeviceAux.h, строка 49 · prototype

```
void FLiveLinkHubUnrealDeviceAuxManager::HandleSetTakeNumber(const FLiveLinkTakeRecorderCmd_SetTakeNumber & InCmd,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & InContext)
```

[Разбор связанной реализации](symbols-0078.md#sym-77976)

<a id="sym-77996"></a>

## FLiveLinkHubUnrealDeviceAuxManager::HandleStartRecording

Plugins/Animation/LiveLinkUnrealDevice/Source/LiveLinkUnrealDevice/Private/LiveLinkHubUnrealDeviceAux.h, строка 50 · prototype

```
void FLiveLinkHubUnrealDeviceAuxManager::HandleStartRecording(const FLiveLinkTakeRecorderCmd_StartRecording & InCmd,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & InContext)
```

[Разбор связанной реализации](symbols-0078.md#sym-77977)

<a id="sym-77997"></a>

## FLiveLinkHubUnrealDeviceAuxManager::HandleStopRecording

Plugins/Animation/LiveLinkUnrealDevice/Source/LiveLinkUnrealDevice/Private/LiveLinkHubUnrealDeviceAux.h, строка 51 · prototype

```
void FLiveLinkHubUnrealDeviceAuxManager::HandleStopRecording(const FLiveLinkTakeRecorderCmd_StopRecording & InCmd,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & InContext)
```

[Разбор связанной реализации](symbols-0078.md#sym-77978)

<a id="sym-77998"></a>

## FLiveLinkHubUnrealDeviceAuxManager::BroadcastToChannels

Plugins/Animation/LiveLinkUnrealDevice/Source/LiveLinkUnrealDevice/Private/LiveLinkHubUnrealDeviceAux.h, строка 54 · prototype

```
void FLiveLinkHubUnrealDeviceAuxManager::BroadcastToChannels(void * InMessage,UScriptStruct * InTypeInfo,const TOptional<FMessageAddress> & InExclude={})
```

[Разбор связанной реализации](symbols-0078.md#sym-77983)

Комментарий исходника

```
Broadcast a message to all connected channels, optionally excluding one address.
```

<a id="sym-77999"></a>

## FLiveLinkUnrealDeviceModule::~FLiveLinkUnrealDeviceModule

Plugins/Animation/LiveLinkUnrealDevice/Source/LiveLinkUnrealDevice/Private/LiveLinkUnrealDeviceModule.cpp, строка 13 · prototype

```
FLiveLinkUnrealDeviceModule::~FLiveLinkUnrealDeviceModule()
```

Явное объявление · строки 13–13

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-78000"></a>

## FLiveLinkUnrealDeviceModule::StartupModule

Plugins/Animation/LiveLinkUnrealDevice/Source/LiveLinkUnrealDevice/Private/LiveLinkUnrealDeviceModule.cpp, строка 15 · function

```
void FLiveLinkUnrealDeviceModule::StartupModule()
```

AST · строки 15–23

```
17 Вызывает FCoreDelegates::GetOnPostEngineInit().AddLambda( [this]() { UnrealDeviceAuxManager = MakeUnique<FLiveLinkHubUnrealDeviceAuxManager>(); } )
```

