# Записи 860001–861000

[По модулям](README.md) · [Предыдущий том](symbols-0860.md) · [Следующий том](symbols-0862.md)

<a id="sym-860001"></a>

## UE::CineAssemblyTools::Private::MakeUniqueHierarchyOp

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/TakeRecorder/CineAssemblyTakeRecorderIntegration.cpp, строка 62 · function

```
TUniquePtr<UE::Sequencer::FViewModelHierarchyOperation> UE::CineAssemblyTools::Private::MakeUniqueHierarchyOp(UCineAssembly * InAssembly)
```

AST · строки 62–78

```
64 Если (TSharedPtr<ISequencer> Sequencer = FindSequencer(InAssembly))
66   Если (TSharedPtr<UE::Sequencer::FSequencerEditorViewModel> EditorViewModel = Sequencer->GetViewModel())
68     Если (UE::Sequencer::FViewModelPtr RootModel = EditorViewModel->GetRootModel())
70       Если (TSharedPtr<UE::Sequencer::FSharedViewModelData> SharedData = RootModel->GetSharedData())
72         Возвращает MakeUnique<UE::Sequencer::FViewModelHierarchyOperation>(SharedData)
77 Возвращает nullptr
```

<a id="sym-860002"></a>

## UE::CineAssemblyTools::Private::RemoveSchemaContent

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/TakeRecorder/CineAssemblyTakeRecorderIntegration.cpp, строка 81 · function

```
void UE::CineAssemblyTools::Private::RemoveSchemaContent(UCineAssembly * InAssembly)
```

AST · строки 81–156

```
83 Объявляет — UMovieScene* MovieScene = InAssembly->GetMovieScene();
84 Если (!MovieScene)
86   Завершает вызов без значения
89 Объявляет — TArray<UMovieSceneTrack*> TracksToRemove;
90 Перебор — for (UMovieSceneTrack* Track : MovieScene->GetTracks())
92   Если (Track && Track->FindDecoration<UCineAssemblySchemaContentDecoration>())
94     Вызывает TracksToRemove.Add(Track)
98 Объявляет — bool bRemoveCameraCutTrack = false;
99 Если (UMovieSceneTrack* CameraCutTrack = MovieScene->GetCameraCutTrack())
101   Если (CameraCutTrack->FindDecoration<UCineAssemblySchemaContentDecoration>())
103     Записывает в bRemoveCameraCutTrack значение true
107 Объявляет — TArray<FGuid> BindingsToRemove;
108 Перебор — for (const FMovieSceneBinding& Binding : AsConst(*MovieScene).GetBindings())
112   Объявляет — bool bHasTaggedTrack = false;
113   Объявляет — bool bHasUntaggedTrack = false;
114   Перебор — for (UMovieSceneTrack* Track : Binding.GetTracks())
116     Если (Track)
118       Если (Track->FindDecoration<UCineAssemblySchemaContentDecoration>())
120         Вызывает TracksToRemove.Add(Track)
121         Записывает в bHasTaggedTrack значение true
123       Иначе
125         Записывает в bHasUntaggedTrack значение true
130   Если (bHasTaggedTrack && !bHasUntaggedTrack)
132     Вызывает BindingsToRemove.Add(Binding.GetObjectGuid())
137 Объявляет — TUniquePtr<UE::Sequencer::FViewModelHierarchyOperation> BatchedHierarchyOp = MakeUniqueHierarchyOp(InAssembly);
139 Перебор — for (UMovieSceneTrack* Track : TracksToRemove)
141   Вызывает MovieScene->RemoveTrack(*Track)
144 Если (bRemoveCameraCutTrack)
146   Вызывает MovieScene->RemoveCameraCutTrack()
149 Перебор — for (const FGuid& BindingGuid : BindingsToRemove)
151   Если (!MovieScene->RemovePossessable(BindingGuid))
153     Вызывает MovieScene->RemoveSpawnable(BindingGuid)
```

<a id="sym-860003"></a>

## UE::CineAssemblyTools::Private::RebuildSubAssemblyList

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/TakeRecorder/CineAssemblyTakeRecorderIntegration.cpp, строка 159 · function

```
void UE::CineAssemblyTools::Private::RebuildSubAssemblyList(UCineAssembly * InAssembly)
```

AST · строки 159–183

```
161 Объявляет — const UMovieScene* MovieScene = InAssembly->GetMovieScene();
162 Если (!MovieScene)
164   Завершает вызов без значения
167 Вызывает InAssembly->SubAssemblies.Reset()
168 Перебор — for (UMovieSceneTrack* Track : MovieScene->GetTracks())
170   Если (!Track || !Track->FindDecoration<UCineAssemblySchemaContentDecoration>())
172     Переходит к следующей итерации — continue;
175   Перебор — for (UMovieSceneSection* Section : Track->GetAllSections())
177     Если (UMovieSceneSubSection* SubSection = Cast<UMovieSceneSubSection>(Section))
179       Вызывает InAssembly->SubAssemblies.Add(SubSection)
```

<a id="sym-860004"></a>

## UE::CineAssemblyTools::Private::TagSchemaContent

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/TakeRecorder/CineAssemblyTakeRecorderIntegration.cpp, строка 190 · function

```
void UE::CineAssemblyTools::Private::TagSchemaContent(UCineAssembly * InAssembly)
```

AST · строки 190–221

```
192 Объявляет — const UMovieScene* MovieScene = InAssembly->GetMovieScene();
193 Если (!MovieScene)
195   Завершает вызов без значения
198 Перебор — for (UMovieSceneTrack* Track : MovieScene->GetTracks())
200   Если (Track)
202     Вызывает Track->GetOrCreateDecoration<UCineAssemblySchemaContentDecoration>()
206 Если (UMovieSceneTrack* CameraCutTrack = MovieScene->GetCameraCutTrack())
208   Вызывает CameraCutTrack->GetOrCreateDecoration<UCineAssemblySchemaContentDecoration>()
211 Перебор — for (const FMovieSceneBinding& Binding : MovieScene->GetBindings())
213   Перебор — for (UMovieSceneTrack* Track : Binding.GetTracks())
215     Если (Track)
217       Вызывает Track->GetOrCreateDecoration<UCineAssemblySchemaContentDecoration>()
```

<a id="sym-860005"></a>

## UE::CineAssemblyTools::Private::TagFullRangeSubSections

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/TakeRecorder/CineAssemblyTakeRecorderIntegration.cpp, строка 227 · function

```
void UE::CineAssemblyTools::Private::TagFullRangeSubSections(UCineAssembly * InAssembly)
```

AST · строки 227–252

```
229 Объявляет — const UMovieScene* MovieScene = InAssembly->GetMovieScene();
230 Если (!MovieScene)
232   Завершает вызов без значения
235 Объявляет — const TRange<FFrameNumber> PlaybackRange = MovieScene->GetPlaybackRange();
236 Перебор — for (UMovieSceneTrack* Track : MovieScene->GetTracks())
238   Если (!Track)
240     Переходит к следующей итерации — continue;
243   Перебор — for (UMovieSceneSection* Section : Track->GetAllSections())
245     Объявляет — UMovieSceneSubSection* SubSection = Cast<UMovieSceneSubSection>(Section);
246     Если (SubSection && SubSection->GetRange() == PlaybackRange)
248       Вызывает SubSection->GetOrCreateDecoration<UCineAssemblyFullRangeDecoration>()
```

<a id="sym-860006"></a>

## UE::CineAssemblyTools::Private::ApplySchemaToPendingTake

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/TakeRecorder/CineAssemblyTakeRecorderIntegration.cpp, строка 258 · function

```
void UE::CineAssemblyTools::Private::ApplySchemaToPendingTake(UCineAssembly * InTargetAssembly,UCineAssemblySchema * InSchema)
```

AST · строки 258–297

```
260 Если (!InSchema->TemplateSequence)
262   Завершает вызов без значения
266 Вызывает RemoveSchemaContent(InTargetAssembly)
269 Объявляет — constexpr bool bDuplicateMovieScene = false;
270 Вызывает InTargetAssembly->InitializeFromSchema(InSchema, bDuplicateMovieScene)
275 Объявляет — UCineAssembly* PreparedTemplate = Cast<UCineAssembly>(StaticDuplicateObject(InSchema->TemplateSequence, GetTransientPackage(), NAME_None, RF_Transient));
276 Если (!PreparedTemplate)
278   Завершает вызов без значения
280 Вызывает PreparedTemplate->ConvertSubAssemblyTracks()
283 Вызывает TagSchemaContent(PreparedTemplate)
284 Вызывает TagFullRangeSubSections(PreparedTemplate)
287 Вызывает FCineAssemblySequencerUtilities::DuplicateMovieSceneContents(PreparedTemplate, InTargetAssembly)
291 Вызывает RebuildSubAssemblyList(InTargetAssembly)
293 Если (TSharedPtr<ISequencer> TargetSequencer = FindSequencer(InTargetAssembly))
295   Вызывает TargetSequencer->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::MovieSceneStructureItemsChanged)
```

<a id="sym-860007"></a>

## UE::CineAssemblyTools::Private::CollapseFullRangeSubSections

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/TakeRecorder/CineAssemblyTakeRecorderIntegration.cpp, строка 303 · function

```
void UE::CineAssemblyTools::Private::CollapseFullRangeSubSections(UCineAssembly * InAssembly)
```

AST · строки 303–323

```
305 Перебор — for (UMovieSceneSubSection* SubSection : InAssembly->SubAssemblies)
307   Если (!SubSection || !IsFullRangeSection(SubSection))
309     Переходит к следующей итерации — continue;
312   Вызывает SubSection->SetEndFrame(SubSection->GetInclusiveStartFrame() + 1)
314   Если (UMovieSceneSequence* Sequence = SubSection->GetSequence())
316     Если (UMovieScene* InnerMovieScene = Sequence->GetMovieScene())
318       Объявляет — const FFrameNumber StartFrame = InnerMovieScene->GetPlaybackRange().HasLowerBound() ? InnerMovieScene->GetPlaybackRange().GetLowerBoundValue() : FFrameNumber(0);
319       Вызывает InnerMovieScene->SetPlaybackRange(TRange<FFrameNumber>(StartFrame, StartFrame + 1))
```

<a id="sym-860008"></a>

## UE::CineAssemblyTools::Private::ExpandFullRangeSubSections

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/TakeRecorder/CineAssemblyTakeRecorderIntegration.cpp, строка 329 · function

```
void UE::CineAssemblyTools::Private::ExpandFullRangeSubSections(UCineAssembly * InAssembly,FFrameNumber InEndFrame)
```

AST · строки 329–356

```
331 Перебор — for (UMovieSceneSubSection* SubSection : InAssembly->SubAssemblies)
333   Если (!SubSection || !IsFullRangeSection(SubSection) || !SubSection->HasStartFrame())
335     Переходит к следующей итерации — continue;
338   Объявляет — const FFrameNumber OuterStart = SubSection->GetInclusiveStartFrame();
339   Если (InEndFrame <= OuterStart)
341     Переходит к следующей итерации — continue;
343   Вызывает SubSection->SetEndFrame(InEndFrame)
345   Если (UMovieSceneSequence* Sequence = SubSection->GetSequence())
347     Если (UMovieScene* InnerMovieScene = Sequence->GetMovieScene())
349       Объявляет — const TRange<FFrameNumber> InnerRange = InnerMovieScene->GetPlaybackRange();
350       Объявляет — const FFrameNumber InnerStart = InnerRange.HasLowerBound() ? InnerRange.GetLowerBoundValue() : FFrameNumber(0);
351       Объявляет — const FFrameNumber InnerEnd = InnerStart + (InEndFrame - OuterStart).Value;
352       Вызывает InnerMovieScene->SetPlaybackRange(TRange<FFrameNumber>(InnerStart, InnerEnd))
```

<a id="sym-860009"></a>

## UE::CineAssemblyTools::Private::SaveRecordedAssets

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/TakeRecorder/CineAssemblyTakeRecorderIntegration.cpp, строка 362 · function

```
void UE::CineAssemblyTools::Private::SaveRecordedAssets(UCineAssembly * InAssembly,UTakeRecorderSources * Sources)
```

AST · строки 362–403

```
364 Объявляет — const bool bSaveRecordedAssets = Sources ? Sources->GetSettings().bSaveRecordedAssets : false;
365 Объявляет — const bool bRecordToPossessable = Sources ? Sources->GetSettings().bRecordToPossessable : false;
368 Если (bSaveRecordedAssets)
370   Перебор — for (const FAssemblyAssociatedAssetDesc& AssetDesc : InAssembly->AssociatedAssets)
372     Если (UObject* AssociatedAsset = AssetDesc.CreatedAsset.LoadSynchronous())
374       Вызывает TakesUtils::SaveAsset(AssociatedAsset)
380 Перебор — for (UMovieSceneSubSection* SubSection : InAssembly->SubAssemblies)
382   Объявляет — UMovieSceneSequence* SubSequence = SubSection ? SubSection->GetSequence() : nullptr;
383   Если (!SubSequence)
385     Переходит к следующей итерации — continue;
388   Если (UMovieScene* MovieScene = SubSequence->GetMovieScene())
390     Вызывает MovieScene->SetReadOnly(true)
393   Если (UCineAssembly* SubAssembly = Cast<UCineAssembly>(SubSequence))
395     Вызывает SaveRecordedAssets(SubAssembly, Sources)
398   Если (bSaveRecordedAssets)
400     Вызывает TakesUtils::SaveAsset(SubSequence, bRecordToPossessable)
```

<a id="sym-860010"></a>

## FCineAssemblyTakeRecorderIntegration::FCineAssemblyTakeRecorderIntegration

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/TakeRecorder/CineAssemblyTakeRecorderIntegration.cpp, строка 406 · function

```
FCineAssemblyTakeRecorderIntegration::FCineAssemblyTakeRecorderIntegration()
```

AST · строки 406–423

```
409 Объявляет — UCineAssemblyTakeRecorderSettings* Settings = GetMutableDefault<UCineAssemblyTakeRecorderSettings>();
410 Вызывает Settings->OnAssemblySchemaChanged().AddRaw(this, &FCineAssemblyTakeRecorderIntegration::OnAssemblySchemaSettingChanged)
412 Объявляет — ITakeRecorderModule& TakeRecorderModule = ITakeRecorderModule::Get();
413 Вызывает TakeRecorderModule.RegisterSettingsObject(Settings)
416 Вызывает UTakeRecorder::OnRecordingInitialized().AddRaw(this, &FCineAssemblyTakeRecorderIntegration::OnRecordingInitialized)
417 Вызывает UTakePreset::OnTakePresetAllocated().AddRaw(this, &FCineAssemblyTakeRecorderIntegration::OnTakePresetAllocated)
419 Если (UTakeRecorderSubsystem* TakeRecorderSubsystem = GEngine->GetEngineSubsystem<UTakeRecorderSubsystem>())
421   Вызывает TakeRecorderSubsystem->GetOnPendingTakeClearedEvent().AddRaw(this, &FCineAssemblyTakeRecorderIntegration::OnPendingTakeCleared)
```

<a id="sym-860011"></a>

## FCineAssemblyTakeRecorderIntegration::~FCineAssemblyTakeRecorderIntegration

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/TakeRecorder/CineAssemblyTakeRecorderIntegration.cpp, строка 425 · function

```
FCineAssemblyTakeRecorderIntegration::~FCineAssemblyTakeRecorderIntegration()
```

AST · строки 425–454

```
427 Вызывает UTakeRecorder::OnRecordingInitialized().RemoveAll(this)
428 Вызывает UTakePreset::OnTakePresetAllocated().RemoveAll(this)
430 Если (!IsEngineExitRequested())
432   Если (UCineAssemblyTakeRecorderSettings* Settings = GetMutableDefault<UCineAssemblyTakeRecorderSettings>())
434     Вызывает Settings->OnAssemblySchemaChanged().RemoveAll(this)
438 Если (GEngine)
440   Если (UTakeRecorderSubsystem* TakeRecorderSubsystem = GEngine->GetEngineSubsystem<UTakeRecorderSubsystem>())
442     Вызывает TakeRecorderSubsystem->GetOnPendingTakeClearedEvent().RemoveAll(this)
446 Если (PendingTakeLevelSequenceChangedHandle.IsValid())
448   Если (UTakePreset* PendingTake = ITakeRecorderModule::Get().GetPendingTake())
450     Вызывает PendingTake->RemoveOnLevelSequenceChanged(PendingTakeLevelSequenceChangedHandle)
452   Вызывает PendingTakeLevelSequenceChangedHandle.Reset()
```

<a id="sym-860012"></a>

## FCineAssemblyTakeRecorderIntegration::OnRecordingInitialized

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/TakeRecorder/CineAssemblyTakeRecorderIntegration.cpp, строка 456 · function

```
void FCineAssemblyTakeRecorderIntegration::OnRecordingInitialized(UTakeRecorder * TakeRecorder)
```

AST · строки 456–520

```
458 Если (!TakeRecorder)
460   Завершает вызов без значения
463 Вызывает TakeRecorder->OnRecordingStopped().AddRaw(this, &FCineAssemblyTakeRecorderIntegration::OnRecordingStopped)
464 Вызывает TakeRecorder->OnTickRecording().AddRaw(this, &FCineAssemblyTakeRecorderIntegration::OnTickRecording)
466 Объявляет — UCineAssembly* Assembly = Cast<UCineAssembly>(TakeRecorder->GetSequence());
467 Если (!Assembly)
469   Завершает вызов без значения
472 Объявляет — FString AssemblyName;
473 Вызывает Assembly->GetName(AssemblyName)
475 Записывает в Assembly->AssemblyName.Template значение AssemblyName
476 Записывает в Assembly->AssemblyName.Resolved значение FText::FromString(AssemblyName)
478 Записывает в Assembly->Level значение FSoftObjectPath(TakesUtils::DiscoverSourceWorld())
481 Объявляет — const UProductionSettings* ProductionSettings = GetDefault<UProductionSettings>();
482 Объявляет — TOptional<const FCinematicProduction> ActiveProduction = ProductionSettings->GetActiveProduction();
483 Если (ActiveProduction.IsSet())
485   Записывает в Assembly->Production значение ActiveProduction->ProductionID
486   Записывает в Assembly->ProductionName значение ActiveProduction->ProductionName
489 Объявляет — const UCineAssemblyTakeRecorderSettings* SchemaSettings = GetDefault<UCineAssemblyTakeRecorderSettings>();
490 Если (!SchemaSettings->AssemblySchema.IsNull())
492   Объявляет — FString CurrentAssemblyPath;
493   Вызывает Assembly->GetPathName(nullptr, CurrentAssemblyPath)
494   Записывает в CurrentAssemblyPath значение FPaths::GetPath(CurrentAssemblyPath)
497   Если (!Assembly->PathRelativeToRoot.Template.IsEmpty())
499     Объявляет — FString UniquePackageName;
500     Объявляет — FString UniqueAssetName;
501     Вызывает UCineAssemblyFactory::MakeUniqueNameAndPath(Assembly, CurrentAssemblyPath, UniquePackageName, UniqueAssetName)
503     Объявляет — UPackage* Package = CreatePackage(*UniquePackageName);
504     Вызывает Assembly->Rename(*UniqueAssetName, Package)
508   Вызывает Assembly->DuplicateManagedSubAssemblies()
511   Вызывает UCineAssemblyFactory::CreateSubFolders(Assembly)
512   Вызывает Assembly->ResolveMovieSceneTokens()
513   Вызывает UCineAssemblyFactory::CreateConfiguredSubAssemblies(Assembly, CurrentAssemblyPath)
514   Вызывает UCineAssemblyFactory::CreateAssociatedAssets(Assembly)
517 Вызывает UE::CineAssemblyTools::Private::CollapseFullRangeSubSections(Assembly)
519 Вызывает UE::CineAssemblyToolsAnalytics::RecordEvent_RecordAssembly()
```

<a id="sym-860013"></a>

## FCineAssemblyTakeRecorderIntegration::OnTickRecording

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/TakeRecorder/CineAssemblyTakeRecorderIntegration.cpp, строка 522 · function

```
void FCineAssemblyTakeRecorderIntegration::OnTickRecording(UTakeRecorder * TakeRecorder,const FQualifiedFrameTime & CurrentFrameTime)
```

AST · строки 522–533

```
524 Если (!TakeRecorder)
526   Завершает вызов без значения
529 Если (UCineAssembly* Assembly = Cast<UCineAssembly>(TakeRecorder->GetSequence()))
531   Вызывает UE::CineAssemblyTools::Private::ExpandFullRangeSubSections(Assembly, CurrentFrameTime.Time.CeilToFrame())
```

<a id="sym-860014"></a>

## FCineAssemblyTakeRecorderIntegration::OnRecordingStopped

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/TakeRecorder/CineAssemblyTakeRecorderIntegration.cpp, строка 535 · function

```
void FCineAssemblyTakeRecorderIntegration::OnRecordingStopped(UTakeRecorder * TakeRecorder)
```

AST · строки 535–554

```
537 Если (!TakeRecorder)
539   Завершает вызов без значения
542 Если (UCineAssembly* Assembly = Cast<UCineAssembly>(TakeRecorder->GetSequence()))
544   Объявляет — UTakeRecorderSources* Sources = Assembly->FindMetaData<UTakeRecorderSources>();
545   Если (!Sources)
547     Вызывает UE_LOGF(LogCineAssemblyTakeRecorderIntegration, Error, "Could not determine how to save SubAssembly assets %ls.", *Assembly->GetFName().ToString())
549   Вызывает UE::CineAssemblyTools::Private::SaveRecordedAssets(Assembly, Sources)
552 Вызывает TakeRecorder->OnRecordingStopped().RemoveAll(this)
553 Вызывает TakeRecorder->OnTickRecording().RemoveAll(this)
```

<a id="sym-860015"></a>

## FCineAssemblyTakeRecorderIntegration::OnAssemblySchemaSettingChanged

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/TakeRecorder/CineAssemblyTakeRecorderIntegration.cpp, строка 556 · function

```
void FCineAssemblyTakeRecorderIntegration::OnAssemblySchemaSettingChanged()
```

AST · строки 556–586

```
558 Объявляет — using namespace UE::CineAssemblyTools::Private;
560 Объявляет — UTakePreset* PendingTake = ITakeRecorderModule::Get().GetPendingTake();
561 Объявляет — UCineAssembly* PendingAssembly = PendingTake ? Cast<UCineAssembly>(PendingTake->GetLevelSequence()) : nullptr;
562 Если (!PendingAssembly)
564   Завершает вызов без значения
569 Объявляет — const UCineAssemblyTakeRecorderSettings* Settings = GetDefault<UCineAssemblyTakeRecorderSettings>();
570 Если (UCineAssemblySchema* Schema = Settings->AssemblySchema.LoadSynchronous())
572   Вызывает ApplySchemaToPendingTake(PendingAssembly, Schema)
574 Иначе
576   Вызывает RemoveSchemaContent(PendingAssembly)
578   Объявляет — constexpr bool bDuplicateMovieScene = false;
579   Вызывает PendingAssembly->InitializeFromSchema(nullptr, bDuplicateMovieScene)
581   Если (TSharedPtr<ISequencer> Sequencer = FindSequencer(PendingAssembly))
583     Вызывает Sequencer->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::MovieSceneStructureItemsChanged)
```

<a id="sym-860016"></a>

## FCineAssemblyTakeRecorderIntegration::OnTakePresetAllocated

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/TakeRecorder/CineAssemblyTakeRecorderIntegration.cpp, строка 588 · function

```
void FCineAssemblyTakeRecorderIntegration::OnTakePresetAllocated()
```

AST · строки 588–604

```
590 Объявляет — UTakePreset* PendingTake = ITakeRecorderModule::Get().GetPendingTake();
591 Если (!PendingTake)
593   Завершает вызов без значения
597 Если (!PendingTakeLevelSequenceChangedHandle.IsValid())
599   Записывает в PendingTakeLevelSequenceChangedHandle значение PendingTake->AddOnLevelSequenceChanged(FSimpleDelegate::CreateRaw(this, &FCineAssemblyTakeRecorderIntegration::OnPendingTakeLevelSequenceChanged))
603 Вызывает OnPendingTakeLevelSequenceChanged()
```

<a id="sym-860017"></a>

## FCineAssemblyTakeRecorderIntegration::OnPendingTakeLevelSequenceChanged

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/TakeRecorder/CineAssemblyTakeRecorderIntegration.cpp, строка 606 · function

```
void FCineAssemblyTakeRecorderIntegration::OnPendingTakeLevelSequenceChanged()
```

AST · строки 606–622

```
608 Объявляет — using namespace UE::CineAssemblyTools::Private;
610 Объявляет — UTakePreset* PendingTake = ITakeRecorderModule::Get().GetPendingTake();
611 Объявляет — UCineAssembly* PendingAssembly = PendingTake ? Cast<UCineAssembly>(PendingTake->GetLevelSequence()) : nullptr;
612 Если (!PendingAssembly)
614   Завершает вызов без значения
617 Объявляет — const UCineAssemblyTakeRecorderSettings* Settings = GetDefault<UCineAssemblyTakeRecorderSettings>();
618 Если (UCineAssemblySchema* Schema = Settings->AssemblySchema.LoadSynchronous())
620   Вызывает ApplySchemaToPendingTake(PendingAssembly, Schema)
```

<a id="sym-860018"></a>

## FCineAssemblyTakeRecorderIntegration::OnPendingTakeCleared

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/TakeRecorder/CineAssemblyTakeRecorderIntegration.cpp, строка 624 · function

```
void FCineAssemblyTakeRecorderIntegration::OnPendingTakeCleared()
```

AST · строки 624–640

```
628 Объявляет — UCineAssemblyTakeRecorderSettings* Settings = GetMutableDefault<UCineAssemblyTakeRecorderSettings>();
629 Если (!Settings->AssemblySchema.IsNull())
631   Вызывает Settings->AssemblySchema.Reset()
633   Объявляет — FProperty* SchemaProperty = UCineAssemblyTakeRecorderSettings::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UCineAssemblyTakeRecorderSettings, AssemblySchema));
634   Если (SchemaProperty)
636     Объявляет — FPropertyChangedEvent PropertyChangedEvent(SchemaProperty, EPropertyChangeType::ValueSet);
637     Вызывает Settings->PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-860019"></a>

## FCineAssemblyTakeRecorderIntegration::FCineAssemblyTakeRecorderIntegration

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/TakeRecorder/CineAssemblyTakeRecorderIntegration.h, строка 16 · prototype

```
FCineAssemblyTakeRecorderIntegration::FCineAssemblyTakeRecorderIntegration()
```

[Разбор связанной реализации](symbols-0861.md#sym-860010)

<a id="sym-860020"></a>

## FCineAssemblyTakeRecorderIntegration::~FCineAssemblyTakeRecorderIntegration

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/TakeRecorder/CineAssemblyTakeRecorderIntegration.h, строка 17 · prototype

```
FCineAssemblyTakeRecorderIntegration::~FCineAssemblyTakeRecorderIntegration()
```

[Разбор связанной реализации](symbols-0861.md#sym-860011)

<a id="sym-860021"></a>

## FCineAssemblyTakeRecorderIntegration::OnRecordingInitialized

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/TakeRecorder/CineAssemblyTakeRecorderIntegration.h, строка 21 · prototype

```
void FCineAssemblyTakeRecorderIntegration::OnRecordingInitialized(UTakeRecorder * TakeRecorder)
```

[Разбор связанной реализации](symbols-0861.md#sym-860012)

Комментарий исходника

```
Bind to TakeRecorder's OnTickRecording and OnRecordingStopped, and complete the pending assembly configuration.
```

<a id="sym-860022"></a>

## FCineAssemblyTakeRecorderIntegration::OnTickRecording

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/TakeRecorder/CineAssemblyTakeRecorderIntegration.h, строка 24 · prototype

```
void FCineAssemblyTakeRecorderIntegration::OnTickRecording(UTakeRecorder * TakeRecorder,const FQualifiedFrameTime & CurrentFrameTime)
```

[Разбор связанной реализации](symbols-0861.md#sym-860013)

Комментарий исходника

```
Expand full-range SubSections to the current recording frame.
```

<a id="sym-860023"></a>

## FCineAssemblyTakeRecorderIntegration::OnRecordingStopped

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/TakeRecorder/CineAssemblyTakeRecorderIntegration.h, строка 27 · prototype

```
void FCineAssemblyTakeRecorderIntegration::OnRecordingStopped(UTakeRecorder * TakeRecorder)
```

[Разбор связанной реализации](symbols-0861.md#sym-860014)

Комментарий исходника

```
Save the SubAssembly and Associated Assets when recording completes.
```

<a id="sym-860024"></a>

## FCineAssemblyTakeRecorderIntegration::OnAssemblySchemaSettingChanged

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/TakeRecorder/CineAssemblyTakeRecorderIntegration.h, строка 30 · prototype

```
void FCineAssemblyTakeRecorderIntegration::OnAssemblySchemaSettingChanged()
```

[Разбор связанной реализации](symbols-0861.md#sym-860015)

Комментарий исходника

```
Apply the AssemblySchema to the pending take.
```

<a id="sym-860025"></a>

## FCineAssemblyTakeRecorderIntegration::OnTakePresetAllocated

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/TakeRecorder/CineAssemblyTakeRecorderIntegration.h, строка 33 · prototype

```
void FCineAssemblyTakeRecorderIntegration::OnTakePresetAllocated()
```

[Разбор связанной реализации](symbols-0861.md#sym-860016)

Комментарий исходника

```
Bind to the allocated TakePreset's OnLevelSequenceChanged event to apply the schema content to the pending take.
```

<a id="sym-860026"></a>

## FCineAssemblyTakeRecorderIntegration::OnPendingTakeLevelSequenceChanged

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/TakeRecorder/CineAssemblyTakeRecorderIntegration.h, строка 36 · prototype

```
void FCineAssemblyTakeRecorderIntegration::OnPendingTakeLevelSequenceChanged()
```

[Разбор связанной реализации](symbols-0861.md#sym-860017)

Комментарий исходника

```
Apply the configured schema when the pending take's level sequence is recreated.
```

<a id="sym-860027"></a>

## FCineAssemblyTakeRecorderIntegration::OnPendingTakeCleared

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/TakeRecorder/CineAssemblyTakeRecorderIntegration.h, строка 39 · prototype

```
void FCineAssemblyTakeRecorderIntegration::OnPendingTakeCleared()
```

[Разбор связанной реализации](symbols-0861.md#sym-860018)

Комментарий исходника

```
Null the AssemblySchema setting so that the cleared pending take does not immediately repopulate the take with schema content.
```

<a id="sym-860028"></a>

## UCineAssemblyTakeRecorderSettings::PostEditChangeProperty

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/TakeRecorder/CineAssemblyTakeRecorderSettings.cpp, строка 8 · function

```
void UCineAssemblyTakeRecorderSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 8–18

```
10 Вызывает UObject::PostEditChangeProperty(PropertyChangedEvent)
11 Вызывает SaveConfig()
13 Объявляет — const FName PropertyName = PropertyChangedEvent.GetPropertyName();
14 Если (PropertyName == GET_MEMBER_NAME_CHECKED(UCineAssemblyTakeRecorderSettings, AssemblySchema))
16   Вызывает OnAssemblySchemaChangedDelegate.Broadcast()
```

<a id="sym-860029"></a>

## UCineAssemblyTakeRecorderSettings::CanEditAssemblySchema

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/TakeRecorder/CineAssemblyTakeRecorderSettings.cpp, строка 20 · function

```
bool UCineAssemblyTakeRecorderSettings::CanEditAssemblySchema() const
```

AST · строки 20–23

```
22 Возвращает UTakePresetSettings::Get()->GetTargetRecordClass() == UCineAssembly::StaticClass()
```

<a id="sym-860030"></a>

## DECLARE_MULTICAST_DELEGATE

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/TakeRecorder/CineAssemblyTakeRecorderSettings.h, строка 10 · prototype

```
DECLARE_MULTICAST_DELEGATE(FOnAssemblySchemaChanged)
```

Явное объявление · строки 10–10

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnAssemblySchemaChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-860031"></a>

## UCineAssemblyTakeRecorderSettings::PostEditChangeProperty

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/TakeRecorder/CineAssemblyTakeRecorderSettings.h, строка 19 · prototype

```
void UCineAssemblyTakeRecorderSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0861.md#sym-860028)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-860032"></a>

## UCineAssemblyTakeRecorderSettings::CanEditAssemblySchema

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/TakeRecorder/CineAssemblyTakeRecorderSettings.h, строка 24 · prototype

```
bool UCineAssemblyTakeRecorderSettings::CanEditAssemblySchema() const
```

[Разбор связанной реализации](symbols-0861.md#sym-860029)

Комментарий исходника

```
Returns true if the Take Preset settings TargetRecordClass is set to CineAssembly
```

<a id="sym-860033"></a>

## UCineAssemblyTakeRecorderSettings::OnAssemblySchemaChanged

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/TakeRecorder/CineAssemblyTakeRecorderSettings.h, строка 27 · function

```
FOnAssemblySchemaChanged & UCineAssemblyTakeRecorderSettings::OnAssemblySchemaChanged()
```

Границы Ctags · строки 27–27

```
27 Возвращает OnAssemblySchemaChangedDelegate
```

<a id="sym-860034"></a>

## UE::CineAssemblyTools::Private::ApplySectionOverride

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/CineAssemblyMetadataWidgets.cpp, строка 34 · function

```
void UE::CineAssemblyTools::Private::ApplySectionOverride(UMovieSceneSubAssemblySection * Section,const FString & Key,const FString & NewStringValue,const FString & DefaultStringValue)
```

AST · строки 34–45

```
36 Вызывает Section->Modify()
37 Если (NewStringValue == DefaultStringValue)
39   Вызывает Section->MetadataOverrides.Remove(Key)
41 Иначе
43   Вызывает Section->MetadataOverrides.Add(Key, NewStringValue)
```

<a id="sym-860035"></a>

## UE::CineAssemblyTools::Private::GetOverrideOrDefaultString

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/CineAssemblyMetadataWidgets.cpp, строка 48 · function

```
FString UE::CineAssemblyTools::Private::GetOverrideOrDefaultString(UMovieSceneSubAssemblySection * Section,const FAssemblyMetadataDesc & MetadataDesc)
```

AST · строки 48–56

```
50 Объявляет — const FString DefaultValue = MetadataDesc.DefaultValue.IsType<FString>() ? MetadataDesc.DefaultValue.Get<FString>() : FString();
51 Если (const FString* Override = Section->MetadataOverrides.Find(MetadataDesc.Key))
53   Возвращает *Override
55 Возвращает DefaultValue
```

<a id="sym-860036"></a>

## UE::CineAssemblyTools::Private::MakeStringValueWidget

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/CineAssemblyMetadataWidgets.cpp, строка 59 · function

```
TSharedRef<SWidget> UE::CineAssemblyTools::Private::MakeStringValueWidget(UCineAssembly * Assembly,const FAssemblyMetadataDesc & MetadataDesc)
```

AST · строки 59–113

```
61 Объявляет — const FString Key = MetadataDesc.Key;
63 Если (!MetadataDesc.bEvaluateTokens)
65   Возвращает SNew(SEditableTextBox) .Font(FAppStyle::Get().GetFontStyle("PropertyWindow.NormalFont")) .ClearKeyboardFocusOnCommit(false) .Text_Lambda([Assembly, Key]() -> FText { FString Value; Assembly->GetMetadataAsString(Key, Value); return FText::FromString(Value); }) .OnTextCommitted_Lambda([Assembly, Key](const FText& InText, ETextCommit::Type) { Assembly->SetMetadataAsString(Key, InText.ToString()); })
81 Объявляет — TStrongObjectPtr<UCineAssemblyNamingTokensContext> NamingTokenContext(NewObject<UCineAssemblyNamingTokensContext>());
82 Записывает в NamingTokenContext->Assembly значение Assembly
84 Объявляет — FNamingTokenFilterArgs FilterArgs;
85 Вызывает FilterArgs.AdditionalNamespacesToInclude.Add(UCineAssemblyNamingTokens::TokenNamespace)
87 Возвращает SNew(SNamingTokensEditableTextBox) .Contexts({ NamingTokenContext.Get() }) .FilterArgs(FilterArgs) .EvaluationFrequency(1.0f) .ShouldEvaluateTokens(true) .ShowUnsetTokenWarning(true) .Text_Lambda([Assembly, Key, NamingTokenContext]() -> FText { FTemplateString Value; Assembly->GetMetadataAsTokenString(Key, Value); return FText::FromString(Value.Template); }) .OnTextCommitted_Lambda([Assembly, Key, NamingTokenContext](const FText& InText, ETextCommit::Type) { FTemplateString TemplateString; Assembly->GetMetadataAsTokenString(Key, TemplateString); TemplateString.Template = InText.ToString(); Assembly->SetMetadataAsTokenString(Key, TemplateString); }) .OnTokenizedTextEvaluated_Lambda([Assembly, Key, NamingTokenContext](const FText& InText) { FTemplateString TemplateString; Assembly->GetMetadataAsTokenString(Key, TemplateString); TemplateString.Resolved = InText; Assembly->SetMetadataAsTokenString(Key, TemplateString); })
```

<a id="sym-860037"></a>

## UE::CineAssemblyTools::Private::MakeStringValueWidget::__anon175562530102

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/CineAssemblyMetadataWidgets.cpp, строка 69 · function

```
FText UE::CineAssemblyTools::Private::MakeStringValueWidget::__anon175562530102()
```

Лямбда AST · строки 69–73

```
68 Захват лямбды — [Assembly, Key]
70 Объявляет — FString Value;
71 Вызывает Assembly->GetMetadataAsString(Key, Value)
72 Возвращает FText::FromString(Value)
```

<a id="sym-860038"></a>

## UE::CineAssemblyTools::Private::MakeStringValueWidget::__anon175562530202

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/CineAssemblyMetadataWidgets.cpp, строка 75 · function

```
UE::CineAssemblyTools::Private::MakeStringValueWidget::__anon175562530202(const FText& InText, ETextCommit::Type)
```

Лямбда AST · строки 75–77

```
74 Захват лямбды — [Assembly, Key]
76 Вызывает Assembly->SetMetadataAsString(Key, InText.ToString())
```

<a id="sym-860039"></a>

## UE::CineAssemblyTools::Private::MakeStringValueWidget::__anon175562530302

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/CineAssemblyMetadataWidgets.cpp, строка 94 · function

```
FText UE::CineAssemblyTools::Private::MakeStringValueWidget::__anon175562530302()
```

Лямбда AST · строки 94–98

```
93 Захват лямбды — [Assembly, Key, NamingTokenContext]
95 Объявляет — FTemplateString Value;
96 Вызывает Assembly->GetMetadataAsTokenString(Key, Value)
97 Возвращает FText::FromString(Value.Template)
```

<a id="sym-860040"></a>

## UE::CineAssemblyTools::Private::MakeStringValueWidget::__anon175562530402

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/CineAssemblyMetadataWidgets.cpp, строка 100 · function

```
UE::CineAssemblyTools::Private::MakeStringValueWidget::__anon175562530402(const FText& InText, ETextCommit::Type)
```

Лямбда AST · строки 100–105

```
99 Захват лямбды — [Assembly, Key, NamingTokenContext]
101 Объявляет — FTemplateString TemplateString;
102 Вызывает Assembly->GetMetadataAsTokenString(Key, TemplateString)
103 Записывает в TemplateString.Template значение InText.ToString()
104 Вызывает Assembly->SetMetadataAsTokenString(Key, TemplateString)
```

<a id="sym-860041"></a>

## UE::CineAssemblyTools::Private::MakeStringValueWidget::__anon175562530502

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/CineAssemblyMetadataWidgets.cpp, строка 107 · function

```
UE::CineAssemblyTools::Private::MakeStringValueWidget::__anon175562530502(const FText& InText)
```

Лямбда AST · строки 107–112

```
106 Захват лямбды — [Assembly, Key, NamingTokenContext]
108 Объявляет — FTemplateString TemplateString;
109 Вызывает Assembly->GetMetadataAsTokenString(Key, TemplateString)
110 Записывает в TemplateString.Resolved значение InText
111 Вызывает Assembly->SetMetadataAsTokenString(Key, TemplateString)
```

<a id="sym-860042"></a>

## UE::CineAssemblyTools::Private::MakeMetadataValueWidget

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/CineAssemblyMetadataWidgets.cpp, строка 116 · function

```
TSharedRef<SWidget> UE::CineAssemblyTools::Private::MakeMetadataValueWidget(UCineAssembly * Assembly,const FAssemblyMetadataDesc & MetadataDesc)
```

AST · строки 116–214

```
118 Объявляет — const FString Key = MetadataDesc.Key;
120 Выбор ветви — switch (MetadataDesc.Type)
122   Ветка ECineAssemblyMetadataType::String
123     Возвращает MakeStringValueWidget(Assembly, MetadataDesc)
125   Ветка ECineAssemblyMetadataType::AssetPath
126     Возвращает SNew(SObjectPropertyEntryBox) .AllowedClass(!MetadataDesc.AssetClass.IsNull() ? MetadataDesc.AssetClass.ResolveClass() : UObject::StaticClass()) .AllowCreate(true) .ObjectPath_Lambda([Assembly, Key]() -> FString { FString Value; Assembly->GetMetadataAsString(Key, Value); return Value; }) .OnObjectChanged_Lambda([Assembly, Key](const FAssetData& InAssetData) { Assembly->SetMetadataAsString(Key, InAssetData.GetObjectPathString()); })
140   Ветка ECineAssemblyMetadataType::CineAssembly
141     Возвращает SNew(SObjectPropertyEntryBox) .AllowedClass(UCineAssembly::StaticClass()) .AllowCreate(true) .OnShouldFilterAsset_Lambda([SchemaType = MetadataDesc.SchemaType](const FAssetData& InAssetData) { if (!SchemaType.IsValid()) { return false; } const FAssetDataTagMapSharedView::FFindTagResult AssemblyType = InAssetData.TagsAndValues.FindTag(UCineAssembly::AssetRegistryTag_AssemblyType); if (AssemblyType.IsSet()) { return !AssemblyType.GetValue().Equals(SchemaType.GetAssetName()); } return true; }) .ObjectPath_Lambda([Assembly, Key]() -> FString { FString Value; Assembly->GetMetadataAsString(Key, Value); return Value; }) .OnObjectChanged_Lambda([Assembly, Key](const FAssetData& InAssetData) { Assembly->SetMetadataAsString(Key, InAssetData.GetObjectPathString()); })
168   Ветка ECineAssemblyMetadataType::Bool
169     Возвращает SNew(SCheckBox) .IsChecked_Lambda([Assembly, Key]() -> ECheckBoxState { bool bValue = false; Assembly->GetMetadataAsBool(Key, bValue); return bValue ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) .OnCheckStateChanged_Lambda([Assembly, Key](ECheckBoxState CheckBoxState) { Assembly->SetMetadataAsBool(Key, CheckBoxState == ECheckBoxState::Checked); })
181   Ветка ECineAssemblyMetadataType::Integer
182     Возвращает SNew(SNumericEntryBox<int32>) .Font(FAppStyle::Get().GetFontStyle("PropertyWindow.NormalFont")) .Value_Lambda([Assembly, Key]() -> int32 { int32 Value = 0; Assembly->GetMetadataAsInteger(Key, Value); return Value; }) .OnValueCommitted_Lambda([Assembly, Key](int32 InValue, ETextCommit::Type) { Assembly->SetMetadataAsInteger(Key, InValue); })
195   Ветка ECineAssemblyMetadataType::Float
196     Возвращает SNew(SNumericEntryBox<float>) .Font(FAppStyle::Get().GetFontStyle("PropertyWindow.NormalFont")) .Value_Lambda([Assembly, Key]() -> float { float Value = 0.0f; Assembly->GetMetadataAsFloat(Key, Value); return Value; }) .OnValueCommitted_Lambda([Assembly, Key](float InValue, ETextCommit::Type) { Assembly->SetMetadataAsFloat(Key, InValue); })
209   Ветка default
210     Вызывает checkNoEntry()
213 Возвращает SNullWidget::NullWidget
```

<a id="sym-860043"></a>

## UE::CineAssemblyTools::Private::MakeMetadataValueWidget::__anon175562530602

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/CineAssemblyMetadataWidgets.cpp, строка 130 · function

```
FString UE::CineAssemblyTools::Private::MakeMetadataValueWidget::__anon175562530602()
```

Лямбда AST · строки 130–134

```
129 Захват лямбды — [Assembly, Key]
131 Объявляет — FString Value;
132 Вызывает Assembly->GetMetadataAsString(Key, Value)
133 Возвращает Value
```

<a id="sym-860044"></a>

## UE::CineAssemblyTools::Private::MakeMetadataValueWidget::__anon175562530702

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/CineAssemblyMetadataWidgets.cpp, строка 136 · function

```
UE::CineAssemblyTools::Private::MakeMetadataValueWidget::__anon175562530702(const FAssetData& InAssetData)
```

Лямбда AST · строки 136–138

```
135 Захват лямбды — [Assembly, Key]
137 Вызывает Assembly->SetMetadataAsString(Key, InAssetData.GetObjectPathString())
```

<a id="sym-860045"></a>

## UE::CineAssemblyTools::Private::MakeMetadataValueWidget::__anon175562530802

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/CineAssemblyMetadataWidgets.cpp, строка 145 · function

```
UE::CineAssemblyTools::Private::MakeMetadataValueWidget::__anon175562530802(const FAssetData& InAssetData)
```

Лямбда AST · строки 145–156

```
144 Захват лямбды — [SchemaType = MetadataDesc.SchemaType]
146 Если (!SchemaType.IsValid())
148   Возвращает false
150 Объявляет — const FAssetDataTagMapSharedView::FFindTagResult AssemblyType = InAssetData.TagsAndValues.FindTag(UCineAssembly::AssetRegistryTag_AssemblyType);
151 Если (AssemblyType.IsSet())
153   Возвращает !AssemblyType.GetValue().Equals(SchemaType.GetAssetName())
155 Возвращает true
```

<a id="sym-860046"></a>

## UE::CineAssemblyTools::Private::MakeMetadataValueWidget::__anon175562530902

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/CineAssemblyMetadataWidgets.cpp, строка 158 · function

```
FString UE::CineAssemblyTools::Private::MakeMetadataValueWidget::__anon175562530902()
```

Лямбда AST · строки 158–162

```
157 Захват лямбды — [Assembly, Key]
159 Объявляет — FString Value;
160 Вызывает Assembly->GetMetadataAsString(Key, Value)
161 Возвращает Value
```

<a id="sym-860047"></a>

## UE::CineAssemblyTools::Private::MakeMetadataValueWidget::__anon175562530a02

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/CineAssemblyMetadataWidgets.cpp, строка 164 · function

```
UE::CineAssemblyTools::Private::MakeMetadataValueWidget::__anon175562530a02(const FAssetData& InAssetData)
```

Лямбда AST · строки 164–166

```
163 Захват лямбды — [Assembly, Key]
165 Вызывает Assembly->SetMetadataAsString(Key, InAssetData.GetObjectPathString())
```

<a id="sym-860048"></a>

## UE::CineAssemblyTools::Private::MakeMetadataValueWidget::__anon175562530b02

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/CineAssemblyMetadataWidgets.cpp, строка 171 · function

```
ECheckBoxState UE::CineAssemblyTools::Private::MakeMetadataValueWidget::__anon175562530b02()
```

Лямбда AST · строки 171–175

```
170 Захват лямбды — [Assembly, Key]
172 Объявляет — bool bValue = false;
173 Вызывает Assembly->GetMetadataAsBool(Key, bValue)
174 Возвращает bValue ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-860049"></a>

## UE::CineAssemblyTools::Private::MakeMetadataValueWidget::__anon175562530c02

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/CineAssemblyMetadataWidgets.cpp, строка 177 · function

```
UE::CineAssemblyTools::Private::MakeMetadataValueWidget::__anon175562530c02(ECheckBoxState CheckBoxState)
```

Лямбда AST · строки 177–179

```
176 Захват лямбды — [Assembly, Key]
178 Вызывает Assembly->SetMetadataAsBool(Key, CheckBoxState == ECheckBoxState::Checked)
```

<a id="sym-860050"></a>

## UE::CineAssemblyTools::Private::MakeMetadataValueWidget::__anon175562530d02

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/CineAssemblyMetadataWidgets.cpp, строка 185 · function

```
int32 UE::CineAssemblyTools::Private::MakeMetadataValueWidget::__anon175562530d02()
```

Лямбда AST · строки 185–189

```
184 Захват лямбды — [Assembly, Key]
186 Объявляет — int32 Value = 0;
187 Вызывает Assembly->GetMetadataAsInteger(Key, Value)
188 Возвращает Value
```

<a id="sym-860051"></a>

## UE::CineAssemblyTools::Private::MakeMetadataValueWidget::__anon175562530e02

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/CineAssemblyMetadataWidgets.cpp, строка 191 · function

```
UE::CineAssemblyTools::Private::MakeMetadataValueWidget::__anon175562530e02(int32 InValue, ETextCommit::Type)
```

Лямбда AST · строки 191–193

```
190 Захват лямбды — [Assembly, Key]
192 Вызывает Assembly->SetMetadataAsInteger(Key, InValue)
```

<a id="sym-860052"></a>

## UE::CineAssemblyTools::Private::MakeMetadataValueWidget::__anon175562530f02

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/CineAssemblyMetadataWidgets.cpp, строка 199 · function

```
float UE::CineAssemblyTools::Private::MakeMetadataValueWidget::__anon175562530f02()
```

Лямбда AST · строки 199–203

```
198 Захват лямбды — [Assembly, Key]
200 Объявляет — float Value = 0.0f;
201 Вызывает Assembly->GetMetadataAsFloat(Key, Value)
202 Возвращает Value
```

<a id="sym-860053"></a>

## UE::CineAssemblyTools::Private::MakeMetadataValueWidget::__anon175562531002

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/CineAssemblyMetadataWidgets.cpp, строка 205 · function

```
UE::CineAssemblyTools::Private::MakeMetadataValueWidget::__anon175562531002(float InValue, ETextCommit::Type)
```

Лямбда AST · строки 205–207

```
204 Захват лямбды — [Assembly, Key]
206 Вызывает Assembly->SetMetadataAsFloat(Key, InValue)
```

<a id="sym-860054"></a>

## UE::CineAssemblyTools::Private::MakeMetadataOverrideWidget

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/CineAssemblyMetadataWidgets.cpp, строка 217 · function

```
TSharedRef<SWidget> UE::CineAssemblyTools::Private::MakeMetadataOverrideWidget(UMovieSceneSubAssemblySection * Section,const FAssemblyMetadataDesc & MetadataDesc)
```

AST · строки 217–337

```
219 Выбор ветви — switch (MetadataDesc.Type)
221   Ветка ECineAssemblyMetadataType::String
222     Возвращает SNew(SEditableTextBox) .Font(FAppStyle::Get().GetFontStyle("PropertyWindow.NormalFont")) .ClearKeyboardFocusOnCommit(false) .Text_Lambda([Section, MetadataDesc]() -> FText { return FText::FromString(GetOverrideOrDefaultString(Section, MetadataDesc)); }) .OnTextCommitted_Lambda([Section, MetadataDesc](const FText& InText, ETextCommit::Type) { const FString DefaultValue = MetadataDesc.DefaultValue.IsType<FString>() ? MetadataDesc.DefaultValue.Get<FString>() : FString(); ApplySectionOverride(Section, MetadataDesc.Key, InText.ToString(), DefaultValue); })
235   Ветка ECineAssemblyMetadataType::AssetPath
236     Возвращает SNew(SObjectPropertyEntryBox) .AllowedClass(!MetadataDesc.AssetClass.IsNull() ? MetadataDesc.AssetClass.ResolveClass() : UObject::StaticClass()) .AllowCreate(false) .ObjectPath_Lambda([Section, MetadataDesc]() -> FString { return GetOverrideOrDefaultString(Section, MetadataDesc); }) .OnObjectChanged_Lambda([Section, MetadataDesc](const FAssetData& InAssetData) { const FString DefaultValue = MetadataDesc.DefaultValue.IsType<FString>() ? MetadataDesc.DefaultValue.Get<FString>() : FString(); ApplySectionOverride(Section, MetadataDesc.Key, InAssetData.GetObjectPathString(), DefaultValue); })
249   Ветка ECineAssemblyMetadataType::CineAssembly
250     Возвращает SNew(SObjectPropertyEntryBox) .AllowedClass(UCineAssembly::StaticClass()) .AllowCreate(false) .OnShouldFilterAsset_Lambda([SchemaType = MetadataDesc.SchemaType](const FAssetData& InAssetData) { if (!SchemaType.IsValid()) { return false; } const FAssetDataTagMapSharedView::FFindTagResult AssemblyType = InAssetData.TagsAndValues.FindTag(UCineAssembly::AssetRegistryTag_AssemblyType); if (AssemblyType.IsSet()) { return !AssemblyType.GetValue().Equals(SchemaType.GetAssetName()); } return true; }) .ObjectPath_Lambda([Section, MetadataDesc]() -> FString { return GetOverrideOrDefaultString(Section, MetadataDesc); }) .OnObjectChanged_Lambda([Section, MetadataDesc](const FAssetData& InAssetData) { const FString DefaultValue = MetadataDesc.DefaultValue.IsType<FString>() ? MetadataDesc.DefaultValue.Get<FString>() : FString(); ApplySectionOverride(Section, MetadataDesc.Key, InAssetData.GetObjectPathString(), DefaultValue); })
276   Ветка ECineAssemblyMetadataType::Bool
277     Возвращает SNew(SCheckBox) .IsChecked_Lambda([Section, MetadataDesc]() -> ECheckBoxState { const bool DefaultValue = MetadataDesc.DefaultValue.IsType<bool>() ? MetadataDesc.DefaultValue.Get<bool>() : false; bool bValue = DefaultValue; if (const FString* Override = Section->MetadataOverrides.Find(MetadataDesc.Key)) { bValue = Override->ToBool(); } return bValue ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) .OnCheckStateChanged_Lambda([Section, MetadataDesc](ECheckBoxState CheckBoxState) { const bool DefaultValue = MetadataDesc.DefaultValue.IsType<bool>() ? MetadataDesc.DefaultValue.Get<bool>() : false; const bool bNewValue = (CheckBoxState == ECheckBoxState::Checked); ApplySectionOverride(Section, MetadataDesc.Key, bNewValue ? TEXT("true") : TEXT("false"), DefaultValue ? TEXT("true") : TEXT("false")); })
296   Ветка ECineAssemblyMetadataType::Integer
297     Возвращает SNew(SNumericEntryBox<int32>) .Font(FAppStyle::Get().GetFontStyle("PropertyWindow.NormalFont")) .Value_Lambda([Section, MetadataDesc]() -> int32 { const int32 DefaultValue = MetadataDesc.DefaultValue.IsType<int32>() ? MetadataDesc.DefaultValue.Get<int32>() : 0; if (const FString* Override = Section->MetadataOverrides.Find(MetadataDesc.Key)) { return FCString::Atoi(**Override); } return DefaultValue; }) .OnValueCommitted_Lambda([Section, MetadataDesc](int32 InValue, ETextCommit::Type) { const int32 DefaultValue = MetadataDesc.DefaultValue.IsType<int32>() ? MetadataDesc.DefaultValue.Get<int32>() : 0; ApplySectionOverride(Section, MetadataDesc.Key, LexToString(InValue), LexToString(DefaultValue)); })
314   Ветка ECineAssemblyMetadataType::Float
315     Возвращает SNew(SNumericEntryBox<float>) .Font(FAppStyle::Get().GetFontStyle("PropertyWindow.NormalFont")) .Value_Lambda([Section, MetadataDesc]() -> float { const float DefaultValue = MetadataDesc.DefaultValue.IsType<float>() ? MetadataDesc.DefaultValue.Get<float>() : 0.0f; if (const FString* Override = Section->MetadataOverrides.Find(MetadataDesc.Key)) { return FCString::Atof(**Override); } return DefaultValue; }) .OnValueCommitted_Lambda([Section, MetadataDesc](float InValue, ETextCommit::Type) { const float DefaultValue = MetadataDesc.DefaultValue.IsType<float>() ? MetadataDesc.DefaultValue.Get<float>() : 0.0f; ApplySectionOverride(Section, MetadataDesc.Key, LexToString(InValue), LexToString(DefaultValue)); })
332   Ветка default
333     Вызывает checkNoEntry()
336 Возвращает SNullWidget::NullWidget
```

<a id="sym-860055"></a>

## UE::CineAssemblyTools::Private::MakeMetadataOverrideWidget::__anon175562531102

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/CineAssemblyMetadataWidgets.cpp, строка 226 · function

```
FText UE::CineAssemblyTools::Private::MakeMetadataOverrideWidget::__anon175562531102()
```

Лямбда AST · строки 226–228

```
225 Захват лямбды — [Section, MetadataDesc]
227 Возвращает FText::FromString(GetOverrideOrDefaultString(Section, MetadataDesc))
```

<a id="sym-860056"></a>

## UE::CineAssemblyTools::Private::MakeMetadataOverrideWidget::__anon175562531202

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/CineAssemblyMetadataWidgets.cpp, строка 230 · function

```
UE::CineAssemblyTools::Private::MakeMetadataOverrideWidget::__anon175562531202(const FText& InText, ETextCommit::Type)
```

Лямбда AST · строки 230–233

```
229 Захват лямбды — [Section, MetadataDesc]
231 Объявляет — const FString DefaultValue = MetadataDesc.DefaultValue.IsType<FString>() ? MetadataDesc.DefaultValue.Get<FString>() : FString();
232 Вызывает ApplySectionOverride(Section, MetadataDesc.Key, InText.ToString(), DefaultValue)
```

<a id="sym-860057"></a>

## UE::CineAssemblyTools::Private::MakeMetadataOverrideWidget::__anon175562531302

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/CineAssemblyMetadataWidgets.cpp, строка 240 · function

```
FString UE::CineAssemblyTools::Private::MakeMetadataOverrideWidget::__anon175562531302()
```

Лямбда AST · строки 240–242

```
239 Захват лямбды — [Section, MetadataDesc]
241 Возвращает GetOverrideOrDefaultString(Section, MetadataDesc)
```

<a id="sym-860058"></a>

## UE::CineAssemblyTools::Private::MakeMetadataOverrideWidget::__anon175562531402

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/CineAssemblyMetadataWidgets.cpp, строка 244 · function

```
UE::CineAssemblyTools::Private::MakeMetadataOverrideWidget::__anon175562531402(const FAssetData& InAssetData)
```

Лямбда AST · строки 244–247

```
243 Захват лямбды — [Section, MetadataDesc]
245 Объявляет — const FString DefaultValue = MetadataDesc.DefaultValue.IsType<FString>() ? MetadataDesc.DefaultValue.Get<FString>() : FString();
246 Вызывает ApplySectionOverride(Section, MetadataDesc.Key, InAssetData.GetObjectPathString(), DefaultValue)
```

<a id="sym-860059"></a>

## UE::CineAssemblyTools::Private::MakeMetadataOverrideWidget::__anon175562531502

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/CineAssemblyMetadataWidgets.cpp, строка 254 · function

```
UE::CineAssemblyTools::Private::MakeMetadataOverrideWidget::__anon175562531502(const FAssetData& InAssetData)
```

Лямбда AST · строки 254–265

```
253 Захват лямбды — [SchemaType = MetadataDesc.SchemaType]
255 Если (!SchemaType.IsValid())
257   Возвращает false
259 Объявляет — const FAssetDataTagMapSharedView::FFindTagResult AssemblyType = InAssetData.TagsAndValues.FindTag(UCineAssembly::AssetRegistryTag_AssemblyType);
260 Если (AssemblyType.IsSet())
262   Возвращает !AssemblyType.GetValue().Equals(SchemaType.GetAssetName())
264 Возвращает true
```

<a id="sym-860060"></a>

## UE::CineAssemblyTools::Private::MakeMetadataOverrideWidget::__anon175562531602

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/CineAssemblyMetadataWidgets.cpp, строка 267 · function

```
FString UE::CineAssemblyTools::Private::MakeMetadataOverrideWidget::__anon175562531602()
```

Лямбда AST · строки 267–269

```
266 Захват лямбды — [Section, MetadataDesc]
268 Возвращает GetOverrideOrDefaultString(Section, MetadataDesc)
```

<a id="sym-860061"></a>

## UE::CineAssemblyTools::Private::MakeMetadataOverrideWidget::__anon175562531702

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/CineAssemblyMetadataWidgets.cpp, строка 271 · function

```
UE::CineAssemblyTools::Private::MakeMetadataOverrideWidget::__anon175562531702(const FAssetData& InAssetData)
```

Лямбда AST · строки 271–274

```
270 Захват лямбды — [Section, MetadataDesc]
272 Объявляет — const FString DefaultValue = MetadataDesc.DefaultValue.IsType<FString>() ? MetadataDesc.DefaultValue.Get<FString>() : FString();
273 Вызывает ApplySectionOverride(Section, MetadataDesc.Key, InAssetData.GetObjectPathString(), DefaultValue)
```

<a id="sym-860062"></a>

## UE::CineAssemblyTools::Private::MakeMetadataOverrideWidget::__anon175562531802

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/CineAssemblyMetadataWidgets.cpp, строка 279 · function

```
ECheckBoxState UE::CineAssemblyTools::Private::MakeMetadataOverrideWidget::__anon175562531802()
```

Лямбда AST · строки 279–288

```
278 Захват лямбды — [Section, MetadataDesc]
280 Объявляет — const bool DefaultValue = MetadataDesc.DefaultValue.IsType<bool>() ? MetadataDesc.DefaultValue.Get<bool>() : false;
282 Объявляет — bool bValue = DefaultValue;
283 Если (const FString* Override = Section->MetadataOverrides.Find(MetadataDesc.Key))
285   Записывает в bValue значение Override->ToBool()
287 Возвращает bValue ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-860063"></a>

## UE::CineAssemblyTools::Private::MakeMetadataOverrideWidget::__anon175562531902

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/CineAssemblyMetadataWidgets.cpp, строка 290 · function

```
UE::CineAssemblyTools::Private::MakeMetadataOverrideWidget::__anon175562531902(ECheckBoxState CheckBoxState)
```

Лямбда AST · строки 290–294

```
289 Захват лямбды — [Section, MetadataDesc]
291 Объявляет — const bool DefaultValue = MetadataDesc.DefaultValue.IsType<bool>() ? MetadataDesc.DefaultValue.Get<bool>() : false;
292 Объявляет — const bool bNewValue = (CheckBoxState == ECheckBoxState::Checked);
293 Вызывает ApplySectionOverride(Section, MetadataDesc.Key, bNewValue ? TEXT("true") : TEXT("false"), DefaultValue ? TEXT("true") : TEXT("false"))
```

<a id="sym-860064"></a>

## UE::CineAssemblyTools::Private::MakeMetadataOverrideWidget::__anon175562531a02

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/CineAssemblyMetadataWidgets.cpp, строка 300 · function

```
int32 UE::CineAssemblyTools::Private::MakeMetadataOverrideWidget::__anon175562531a02()
```

Лямбда AST · строки 300–307

```
299 Захват лямбды — [Section, MetadataDesc]
301 Объявляет — const int32 DefaultValue = MetadataDesc.DefaultValue.IsType<int32>() ? MetadataDesc.DefaultValue.Get<int32>() : 0;
302 Если (const FString* Override = Section->MetadataOverrides.Find(MetadataDesc.Key))
304   Возвращает FCString::Atoi(**Override)
306 Возвращает DefaultValue
```

<a id="sym-860065"></a>

## UE::CineAssemblyTools::Private::MakeMetadataOverrideWidget::__anon175562531b02

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/CineAssemblyMetadataWidgets.cpp, строка 309 · function

```
UE::CineAssemblyTools::Private::MakeMetadataOverrideWidget::__anon175562531b02(int32 InValue, ETextCommit::Type)
```

Лямбда AST · строки 309–312

```
308 Захват лямбды — [Section, MetadataDesc]
310 Объявляет — const int32 DefaultValue = MetadataDesc.DefaultValue.IsType<int32>() ? MetadataDesc.DefaultValue.Get<int32>() : 0;
311 Вызывает ApplySectionOverride(Section, MetadataDesc.Key, LexToString(InValue), LexToString(DefaultValue))
```

<a id="sym-860066"></a>

## UE::CineAssemblyTools::Private::MakeMetadataOverrideWidget::__anon175562531c02

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/CineAssemblyMetadataWidgets.cpp, строка 318 · function

```
float UE::CineAssemblyTools::Private::MakeMetadataOverrideWidget::__anon175562531c02()
```

Лямбда AST · строки 318–325

```
317 Захват лямбды — [Section, MetadataDesc]
319 Объявляет — const float DefaultValue = MetadataDesc.DefaultValue.IsType<float>() ? MetadataDesc.DefaultValue.Get<float>() : 0.0f;
320 Если (const FString* Override = Section->MetadataOverrides.Find(MetadataDesc.Key))
322   Возвращает FCString::Atof(**Override)
324 Возвращает DefaultValue
```

<a id="sym-860067"></a>

## UE::CineAssemblyTools::Private::MakeMetadataOverrideWidget::__anon175562531d02

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/CineAssemblyMetadataWidgets.cpp, строка 327 · function

```
UE::CineAssemblyTools::Private::MakeMetadataOverrideWidget::__anon175562531d02(float InValue, ETextCommit::Type)
```

Лямбда AST · строки 327–330

```
326 Захват лямбды — [Section, MetadataDesc]
328 Объявляет — const float DefaultValue = MetadataDesc.DefaultValue.IsType<float>() ? MetadataDesc.DefaultValue.Get<float>() : 0.0f;
329 Вызывает ApplySectionOverride(Section, MetadataDesc.Key, LexToString(InValue), LexToString(DefaultValue))
```

<a id="sym-860068"></a>

## UE::CineAssemblyTools::Private::MakeEditRow

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/CineAssemblyMetadataWidgets.cpp, строка 340 · function

```
TSharedRef<SWidget> UE::CineAssemblyTools::Private::MakeEditRow(const FText & KeyText,TSharedRef<SWidget> ValueWidget,const TSharedRef<float> & ColumnRatio)
```

AST · строки 340–374

```
342 Возвращает SNew(SBorder) .BorderBackgroundColor(FStyleColors::Recessed) .Padding(0.0f) [ SNew(SSplitter) .PhysicalSplitterHandleSize(1.0f) + SSplitter::Slot() .Value_Lambda([ColumnRatio]() { return *ColumnRatio; }) .OnSlotResized_Lambda([ColumnRatio](float NewRatio) { *ColumnRatio = NewRatio; }) [ SNew(SBox) .VAlign(VAlign_Center) .Padding(FMargin(10.0f, 3.0f)) [ SNew(STextBlock) .Font(FAppStyle::Get().GetFontStyle("PropertyWindow.NormalFont")) .Text(KeyText) ] ] + SSplitter::Slot() .Value_Lambda([ColumnRatio]() { return 1.0f - *ColumnRatio; }) [ SNew(SBox) .VAlign(VAlign_Center) .Padding(FMargin(12.0f, 3.0f, 10.0f, 3.0f)) [ ValueWidget ] ] ]
```

<a id="sym-860069"></a>

## UE::CineAssemblyTools::Private::MakeEditRow::__anon175562531e02

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/CineAssemblyMetadataWidgets.cpp, строка 350 · function

```
UE::CineAssemblyTools::Private::MakeEditRow::__anon175562531e02()
```

Лямбда AST · строки 350–350

```
350 Захват лямбды — [ColumnRatio]
350 Возвращает *ColumnRatio
```

<a id="sym-860070"></a>

## UE::CineAssemblyTools::Private::MakeEditRow::__anon175562531f02

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/CineAssemblyMetadataWidgets.cpp, строка 351 · function

```
UE::CineAssemblyTools::Private::MakeEditRow::__anon175562531f02(float NewRatio)
```

Лямбда AST · строки 351–351

```
351 Захват лямбды — [ColumnRatio]
351 Записывает в *ColumnRatio значение NewRatio
```

<a id="sym-860071"></a>

## UE::CineAssemblyTools::Private::MakeEditRow::__anon175562532002

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/CineAssemblyMetadataWidgets.cpp, строка 364 · function

```
UE::CineAssemblyTools::Private::MakeEditRow::__anon175562532002()
```

Лямбда AST · строки 364–364

```
364 Захват лямбды — [ColumnRatio]
364 Возвращает 1.0f - *ColumnRatio
```

<a id="sym-860072"></a>

## UE::CineAssemblyTools::Private::MakeLabelSection

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/CineAssemblyMetadataWidgets.cpp, строка 377 · function

```
TSharedRef<SWidget> UE::CineAssemblyTools::Private::MakeLabelSection(const FText & InitialText,const TSharedRef<float> & ColumnRatio,TFunction<void (const FText &)> CommitLabel)
```

AST · строки 377–404

```
379 Объявляет — TSharedRef<SEditableTextBox> TextBox = SNew(SEditableTextBox) .Font(FAppStyle::Get().GetFontStyle("PropertyWindow.NormalFont")) .ClearKeyboardFocusOnCommit(false) .Text(InitialText) .OnTextChanged_Lambda([CommitLabel = MoveTemp(CommitLabel)](const FText& InText) { if (CommitLabel) { CommitLabel(InText); } });
391 Возвращает SNew(SExpandableArea) .InitiallyCollapsed(false) .AreaTitle(LOCTEXT("LabelArea", "Label")) .BorderImage(FAppStyle::Get().GetBrush("DetailsView.CategoryTop")) .BodyContent() [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ MakeEditRow(LOCTEXT("LabelRowKey", "Label"), TextBox, ColumnRatio) ] ]
```

<a id="sym-860073"></a>

## UE::CineAssemblyTools::Private::MakeLabelSection::__anon175562532102

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/CineAssemblyMetadataWidgets.cpp, строка 384 · function

```
UE::CineAssemblyTools::Private::MakeLabelSection::__anon175562532102(const FText& InText)
```

Лямбда AST · строки 384–389

```
383 Захват лямбды — [CommitLabel = MoveTemp(CommitLabel)]
385 Если (CommitLabel)
387   Вызывает CommitLabel(InText)
```

<a id="sym-860074"></a>

## UE::CineAssemblyTools::Private::MakeMetadataSection

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/CineAssemblyMetadataWidgets.cpp, строка 407 · function

```
TSharedRef<SWidget> UE::CineAssemblyTools::Private::MakeMetadataSection(const UCineAssemblySchema * Schema,const TSharedRef<float> & ColumnRatio,TFunctionRef<TSharedRef<SWidget> (const FAssemblyMetadataDesc &)> BuildMetadataWidget)
```

AST · строки 407–429

```
409 Объявляет — TSharedRef<SVerticalBox> MetadataRows = SNew(SVerticalBox);
410 Перебор — for (const FAssemblyMetadataDesc& MetadataDesc : Schema->AssemblyMetadata)
412   Объявляет — TSharedRef<SWidget> MetadataWidget = BuildMetadataWidget(MetadataDesc);
414   Операция — MetadataRows->AddSlot() .AutoHeight() [ MakeEditRow(FText::FromString(MetadataDesc.Key), MetadataWidget, ColumnRatio) ]
421 Возвращает SNew(SExpandableArea) .InitiallyCollapsed(false) .AreaTitle(LOCTEXT("MetadataArea", "Metadata")) .BorderImage(FAppStyle::Get().GetBrush("DetailsView.CategoryTop")) .BodyContent() [ MetadataRows ]
```

<a id="sym-860075"></a>

## FCineAssemblyMetadataWidgets::MakeEditMenuForAssembly

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/CineAssemblyMetadataWidgets.cpp, строка 432 · function

```
TSharedRef<SWidget> FCineAssemblyMetadataWidgets::MakeEditMenuForAssembly(UCineAssembly * InAssembly)
```

AST · строки 432–490

```
434 Объявляет — using namespace UE::CineAssemblyTools::Private;
436 Если (!InAssembly)
438   Возвращает SNullWidget::NullWidget
442 Объявляет — const TSharedRef<float> ColumnRatio = MakeShared<float>(0.4f);
445 Объявляет — TWeakObjectPtr<UCineAssembly> WeakAssembly = InAssembly;
446 Объявляет — auto OnLabelTextChanged = [WeakAssembly](const FText& InText) { if (UCineAssembly* Assembly = WeakAssembly.Get()) { Assembly->SetLabel(InText.IsEmptyOrWhitespace() ? NAME_None : FName(*InText.ToString())); } };
455 Объявляет — TSharedRef<SVerticalBox> EditSections = SNew(SVerticalBox);
456 Операция — EditSections->AddSlot() .AutoHeight() [ MakeLabelSection(FText::FromName(InAssembly->GetLabel()), ColumnRatio, OnLabelTextChanged) ]
463 Объявляет — const UCineAssemblySchema* Schema = InAssembly->GetSchema();
464 Если (Schema && !Schema->AssemblyMetadata.IsEmpty())
466   Объявляет — auto MakeMetadataWidgetLambda = [InAssembly](const FAssemblyMetadataDesc& MetadataDesc) { return MakeMetadataValueWidget(InAssembly, MetadataDesc); };
468   Операция — EditSections->AddSlot() .AutoHeight() [ MakeMetadataSection(Schema, ColumnRatio, MakeMetadataWidgetLambda) ]
475 Возвращает SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("Brushes.Panel")) .Padding(0.0f) [ SNew(SBox) .MinDesiredWidth(400.0f) .MaxDesiredHeight(400.0f) [ SNew(SScrollBox) + SScrollBox::Slot() [ EditSections ] ] ]
```

<a id="sym-860076"></a>

## FCineAssemblyMetadataWidgets::MakeEditMenuForAssembly::__anon175562532202

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/CineAssemblyMetadataWidgets.cpp, строка 447 · function

```
FCineAssemblyMetadataWidgets::MakeEditMenuForAssembly::__anon175562532202(const FText& InText)
```

Лямбда AST · строки 447–452

```
446 Захват лямбды — [WeakAssembly]
448 Если (UCineAssembly* Assembly = WeakAssembly.Get())
450   Вызывает Assembly->SetLabel(InText.IsEmptyOrWhitespace() ? NAME_None : FName(*InText.ToString()))
```

<a id="sym-860077"></a>

## FCineAssemblyMetadataWidgets::MakeEditMenuForAssembly::__anon175562532302

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/CineAssemblyMetadataWidgets.cpp, строка 466 · function

```
FCineAssemblyMetadataWidgets::MakeEditMenuForAssembly::__anon175562532302(const FAssemblyMetadataDesc& MetadataDesc)
```

Лямбда AST · строки 466–466

```
466 Захват лямбды — [InAssembly]
466 Возвращает MakeMetadataValueWidget(InAssembly, MetadataDesc)
```

<a id="sym-860078"></a>

## FCineAssemblyMetadataWidgets::MakeEditMenuForSection

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/CineAssemblyMetadataWidgets.cpp, строка 492 · function

```
TSharedRef<SWidget> FCineAssemblyMetadataWidgets::MakeEditMenuForSection(UMovieSceneSubAssemblySection * InSubAssemblySection)
```

AST · строки 492–551

```
494 Объявляет — using namespace UE::CineAssemblyTools::Private;
496 Если (!InSubAssemblySection)
498   Возвращает SNullWidget::NullWidget
502 Объявляет — const TSharedRef<float> ColumnRatio = MakeShared<float>(0.4f);
505 Объявляет — TWeakObjectPtr<UMovieSceneSubAssemblySection> WeakSection = InSubAssemblySection;
506 Объявляет — auto OnLabelTextChanged = [WeakSection](const FText& InText) { if (UMovieSceneSubAssemblySection* SubAssemblySection = WeakSection.Get()) { SubAssemblySection->Modify(); SubAssemblySection->Label = InText.IsEmptyOrWhitespace() ? NAME_None : FName(*InText.ToString()); } };
516 Объявляет — TSharedRef<SVerticalBox> EditSections = SNew(SVerticalBox);
517 Операция — EditSections->AddSlot() .AutoHeight() [ MakeLabelSection(FText::FromName(InSubAssemblySection->Label), ColumnRatio, OnLabelTextChanged) ]
524 Объявляет — const UCineAssemblySchema* Schema = InSubAssemblySection->GetTemplateSchema();
525 Если (Schema && !Schema->AssemblyMetadata.IsEmpty())
527   Объявляет — auto MakeMetadataWidgetLambda = [InSubAssemblySection](const FAssemblyMetadataDesc& MetadataDesc) { return MakeMetadataOverrideWidget(InSubAssemblySection, MetadataDesc); };
529   Операция — EditSections->AddSlot() .AutoHeight() [ MakeMetadataSection(Schema, ColumnRatio, MakeMetadataWidgetLambda) ]
536 Возвращает SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("Brushes.Panel")) .Padding(0.0f) [ SNew(SBox) .MinDesiredWidth(400.0f) .MaxDesiredHeight(400.0f) [ SNew(SScrollBox) + SScrollBox::Slot() [ EditSections ] ] ]
```

<a id="sym-860079"></a>

## FCineAssemblyMetadataWidgets::MakeEditMenuForSection::__anon175562532402

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/CineAssemblyMetadataWidgets.cpp, строка 507 · function

```
FCineAssemblyMetadataWidgets::MakeEditMenuForSection::__anon175562532402(const FText& InText)
```

Лямбда AST · строки 507–513

```
506 Захват лямбды — [WeakSection]
508 Если (UMovieSceneSubAssemblySection* SubAssemblySection = WeakSection.Get())
510   Вызывает SubAssemblySection->Modify()
511   Записывает в SubAssemblySection->Label значение InText.IsEmptyOrWhitespace() ? NAME_None : FName(*InText.ToString())
```

<a id="sym-860080"></a>

## FCineAssemblyMetadataWidgets::MakeEditMenuForSection::__anon175562532502

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/CineAssemblyMetadataWidgets.cpp, строка 527 · function

```
FCineAssemblyMetadataWidgets::MakeEditMenuForSection::__anon175562532502(const FAssemblyMetadataDesc& MetadataDesc)
```

Лямбда AST · строки 527–527

```
527 Захват лямбды — [InSubAssemblySection]
527 Возвращает MakeMetadataOverrideWidget(InSubAssemblySection, MetadataDesc)
```

<a id="sym-860081"></a>

## FCineAssemblyMetadataWidgets::MakeEditMenuForAssociatedAsset

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/CineAssemblyMetadataWidgets.cpp, строка 553 · function

```
TSharedRef<SWidget> FCineAssemblyMetadataWidgets::MakeEditMenuForAssociatedAsset(UCineAssembly * InAssembly,const FGuid & AssetID)
```

AST · строки 553–607

```
555 Объявляет — using namespace UE::CineAssemblyTools::Private;
557 Если (!InAssembly)
559   Возвращает SNullWidget::NullWidget
562 Объявляет — const FAssemblyAssociatedAssetDesc* AssetDesc = Algo::FindBy(InAssembly->AssociatedAssets, AssetID, &FAssemblyAssociatedAssetDesc::AssetID);
563 Если (!AssetDesc)
565   Возвращает SNullWidget::NullWidget
568 Объявляет — const TSharedRef<float> ColumnRatio = MakeShared<float>(0.4f);
571 Объявляет — TWeakObjectPtr<UCineAssembly> WeakAssembly = InAssembly;
572 Объявляет — auto OnLabelTextChanged = [WeakAssembly, AssetID](const FText& InText) { if (UCineAssembly* Assembly = WeakAssembly.Get()) { if (FAssemblyAssociatedAssetDesc* AssetDesc = Algo::FindBy(Assembly->AssociatedAssets, AssetID, &FAssemblyAssociatedAssetDesc::AssetID)) { Assembly->Modify(); AssetDesc->Label = InText.IsEmptyOrWhitespace() ? NAME_None : FName(*InText.ToString()); } } };
585 Объявляет — TSharedRef<SVerticalBox> EditSections = SNew(SVerticalBox);
586 Операция — EditSections->AddSlot() .AutoHeight() [ MakeLabelSection(FText::FromName(AssetDesc->Label), ColumnRatio, OnLabelTextChanged) ]
592 Возвращает SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("Brushes.Panel")) .Padding(0.0f) [ SNew(SBox) .MinDesiredWidth(400.0f) .MaxDesiredHeight(400.0f) [ SNew(SScrollBox) + SScrollBox::Slot() [ EditSections ] ] ]
```

<a id="sym-860082"></a>

## FCineAssemblyMetadataWidgets::MakeEditMenuForAssociatedAsset::__anon175562532602

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/CineAssemblyMetadataWidgets.cpp, строка 573 · function

```
FCineAssemblyMetadataWidgets::MakeEditMenuForAssociatedAsset::__anon175562532602(const FText& InText)
```

Лямбда AST · строки 573–582

```
572 Захват лямбды — [WeakAssembly, AssetID]
574 Если (UCineAssembly* Assembly = WeakAssembly.Get())
576   Если (FAssemblyAssociatedAssetDesc* AssetDesc = Algo::FindBy(Assembly->AssociatedAssets, AssetID, &FAssemblyAssociatedAssetDesc::AssetID))
578     Вызывает Assembly->Modify()
579     Записывает в AssetDesc->Label значение InText.IsEmptyOrWhitespace() ? NAME_None : FName(*InText.ToString())
```

<a id="sym-860083"></a>

## FCineAssemblyMetadataWidgets::MakeEditMenuForAssembly

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/CineAssemblyMetadataWidgets.h, строка 15 · prototype

```
TSharedRef<SWidget> FCineAssemblyMetadataWidgets::MakeEditMenuForAssembly(UCineAssembly * InAssembly)
```

[Разбор связанной реализации](symbols-0861.md#sym-860075)

Комментарий исходника

```
Edit panel for a UCineAssembly to edit its label and metadata
```

<a id="sym-860084"></a>

## FCineAssemblyMetadataWidgets::MakeEditMenuForSection

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/CineAssemblyMetadataWidgets.h, строка 18 · prototype

```
TSharedRef<SWidget> FCineAssemblyMetadataWidgets::MakeEditMenuForSection(UMovieSceneSubAssemblySection * InSubAssemblySection)
```

[Разбор связанной реализации](symbols-0861.md#sym-860078)

Комментарий исходника

```
Edit panel for a SubAssembly Section to edit its label and metadata overrides
```

<a id="sym-860085"></a>

## FCineAssemblyMetadataWidgets::MakeEditMenuForAssociatedAsset

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/CineAssemblyMetadataWidgets.h, строка 21 · prototype

```
TSharedRef<SWidget> FCineAssemblyMetadataWidgets::MakeEditMenuForAssociatedAsset(UCineAssembly * InAssembly,const FGuid & AssetID)
```

[Разбор связанной реализации](symbols-0861.md#sym-860081)

Комментарий исходника

```
Edit panel for an Associated Asset descriptor identified by AssetID on the owning assembly
```

<a id="sym-860086"></a>

## ICineAssemblyTreeItem::~ICineAssemblyTreeItem

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyAssetTreeView.cpp, строка 28 · function

```
ICineAssemblyTreeItem::~ICineAssemblyTreeItem()
```

AST · строки 28–28

```
28 Пустое тело функции.
```

<a id="sym-860087"></a>

## ICineAssemblyTreeItem::AsFolder

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyAssetTreeView.cpp, строка 30 · function

```
TSharedPtr<FCineAssemblyFolderItem> ICineAssemblyTreeItem::AsFolder()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 30–30

```
30 Возвращает nullptr
```

<a id="sym-860088"></a>

## ICineAssemblyTreeItem::AsSubAssembly

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyAssetTreeView.cpp, строка 31 · function

```
TSharedPtr<FSubAssemblyItem> ICineAssemblyTreeItem::AsSubAssembly()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 31–31

```
31 Возвращает nullptr
```

<a id="sym-860089"></a>

## ICineAssemblyTreeItem::AsSubAssemblySection

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyAssetTreeView.cpp, строка 32 · function

```
TSharedPtr<FSubAssemblySectionItem> ICineAssemblyTreeItem::AsSubAssemblySection()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 32–32

```
32 Возвращает nullptr
```

<a id="sym-860090"></a>

## ICineAssemblyTreeItem::AsAssociatedAsset

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyAssetTreeView.cpp, строка 33 · function

```
TSharedPtr<FAssociatedAssetItem> ICineAssemblyTreeItem::AsAssociatedAsset()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 33–33

```
33 Возвращает nullptr
```

<a id="sym-860091"></a>

## ICineAssemblyTreeItem::IsReadOnly

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyAssetTreeView.cpp, строка 36 · function

```
bool ICineAssemblyTreeItem::IsReadOnly() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 36–36

```
36 Возвращает false
```

<a id="sym-860092"></a>

## ICineAssemblyTreeItem::CanDrag

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyAssetTreeView.cpp, строка 39 · function

```
bool ICineAssemblyTreeItem::CanDrag() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 39–39

```
39 Возвращает true
```

<a id="sym-860093"></a>

## ICineAssemblyTreeItem::GetAssembly

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyAssetTreeView.cpp, строка 42 · function

```
UCineAssembly * ICineAssemblyTreeItem::GetAssembly()
```

Возвращает результат AssociatedAssembly.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–42

```
42 Возвращает AssociatedAssembly.Get()
```

<a id="sym-860094"></a>

## ICineAssemblyTreeItem::SetAssembly

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyAssetTreeView.cpp, строка 45 · function

```
void ICineAssemblyTreeItem::SetAssembly(UCineAssembly * InAssembly)
```

Выполняет присваивание AssociatedAssembly из InAssembly. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 45–45

```
45 Записывает в AssociatedAssembly значение InAssembly
```

<a id="sym-860095"></a>

## ICineAssemblyTreeItem::CanAcceptDrop

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyAssetTreeView.cpp, строка 48 · function

```
TOptional<EItemDropZone> ICineAssemblyTreeItem::CanAcceptDrop() const
```

AST · строки 48–48

```
48 Возвращает TOptional<EItemDropZone>()
```

<a id="sym-860096"></a>

## ICineAssemblyTreeItem::GetName

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyAssetTreeView.cpp, строка 51 · prototype

```
FString ICineAssemblyTreeItem::GetName() const
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-860097"></a>

## ICineAssemblyTreeItem::SetName

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyAssetTreeView.cpp, строка 54 · prototype

```
void ICineAssemblyTreeItem::SetName(const FString & InName)
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-860098"></a>

## ICineAssemblyTreeItem::GetDisplayName

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyAssetTreeView.cpp, строка 57 · prototype

```
FText ICineAssemblyTreeItem::GetDisplayName() const
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-860099"></a>

## ICineAssemblyTreeItem::SetDisplayName

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyAssetTreeView.cpp, строка 60 · prototype

```
void ICineAssemblyTreeItem::SetDisplayName(const FText & InDisplayName)
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-860100"></a>

## ICineAssemblyTreeItem::GetPath

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyAssetTreeView.cpp, строка 63 · prototype

```
FString ICineAssemblyTreeItem::GetPath() const
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-860101"></a>

## ICineAssemblyTreeItem::SetPath

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyAssetTreeView.cpp, строка 66 · prototype

```
void ICineAssemblyTreeItem::SetPath(const FString & InPath)
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-860102"></a>

## FSubAssemblyItem::AsSubAssembly

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyAssetTreeView.cpp, строка 83 · function

```
TSharedPtr<FSubAssemblyItem> FSubAssemblyItem::AsSubAssembly()
```

Возвращает результат SharedThis с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 83–83

```
83 Возвращает SharedThis(this)
```

<a id="sym-860103"></a>

## FSubAssemblyItem::GetName

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyAssetTreeView.cpp, строка 86 · function

```
FString FSubAssemblyItem::GetName() const
```

AST · строки 86–89

```
88 Возвращает AssociatedAssembly.IsValid() ? AssociatedAssembly->AssemblyName.Template : FString()
```

<a id="sym-860104"></a>

## FSubAssemblyItem::GetDisplayName

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyAssetTreeView.cpp, строка 91 · function

```
FText FSubAssemblyItem::GetDisplayName() const
```

AST · строки 91–94

```
93 Возвращает AssociatedAssembly.IsValid() ? FText::FromString(AssociatedAssembly->AssemblyName.Template) : FText()
```

<a id="sym-860105"></a>

## FSubAssemblyItem::GetPath

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyAssetTreeView.cpp, строка 96 · function

```
FString FSubAssemblyItem::GetPath() const
```

AST · строки 96–99

```
98 Возвращает AssociatedAssembly.IsValid() ? AssociatedAssembly->PathRelativeToRoot.Template : FString()
```

<a id="sym-860106"></a>

## FSubAssemblyItem::SetName

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyAssetTreeView.cpp, строка 101 · function

```
void FSubAssemblyItem::SetName(const FString & InName)
```

Передаёт управление ensureAlways с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 101–101

```
101 Вызывает ensureAlways(false)
```

<a id="sym-860107"></a>

## FSubAssemblyItem::SetDisplayName

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyAssetTreeView.cpp, строка 102 · function

```
void FSubAssemblyItem::SetDisplayName(const FText & InDisplayName)
```

Передаёт управление ensureAlways с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 102–102

```
102 Вызывает ensureAlways(false)
```

<a id="sym-860108"></a>

## FSubAssemblyItem::SetPath

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyAssetTreeView.cpp, строка 103 · function

```
void FSubAssemblyItem::SetPath(const FString & InPath)
```

AST · строки 103–109

```
105 Если (AssociatedAssembly.IsValid())
107   Записывает в AssociatedAssembly->PathRelativeToRoot.Template значение FPaths::GetPath(InPath)
```

<a id="sym-860109"></a>

## FSubAssemblyItem::IsReadOnly

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyAssetTreeView.cpp, строка 110 · function

```
bool FSubAssemblyItem::IsReadOnly() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 110–110

```
110 Возвращает true
```

<a id="sym-860110"></a>

## FSubAssemblySectionItem::AsSubAssemblySection

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyAssetTreeView.cpp, строка 116 · function

```
TSharedPtr<FSubAssemblySectionItem> FSubAssemblySectionItem::AsSubAssemblySection()
```

Возвращает результат SharedThis с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 116–116

```
116 Возвращает SharedThis(this)
```

<a id="sym-860111"></a>

## FSubAssemblySectionItem::GetName

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyAssetTreeView.cpp, строка 119 · function

```
FString FSubAssemblySectionItem::GetName() const
```

AST · строки 119–122

```
121 Возвращает SubAssemblySection.IsValid() ? SubAssemblySection->GetSequenceName().ToString() : FString()
```

<a id="sym-860112"></a>

## FSubAssemblySectionItem::SetName

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyAssetTreeView.cpp, строка 124 · function

```
void FSubAssemblySectionItem::SetName(const FString & InName)
```

AST · строки 124–130

```
126 Если (SubAssemblySection.IsValid())
128   Вызывает SubAssemblySection->SetSequenceName(FText::FromString(InName))
```

<a id="sym-860113"></a>

## FSubAssemblySectionItem::GetDisplayName

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyAssetTreeView.cpp, строка 132 · function

```
FText FSubAssemblySectionItem::GetDisplayName() const
```

AST · строки 132–135

```
134 Возвращает SubAssemblySection.IsValid() ? SubAssemblySection->GetSequenceName() : FText()
```

<a id="sym-860114"></a>

## FSubAssemblySectionItem::SetDisplayName

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyAssetTreeView.cpp, строка 137 · function

```
void FSubAssemblySectionItem::SetDisplayName(const FText & InDisplayName)
```

AST · строки 137–143

```
139 Если (SubAssemblySection.IsValid())
141   Вызывает SubAssemblySection->SetSequenceName(InDisplayName)
```

<a id="sym-860115"></a>

## FSubAssemblySectionItem::GetPath

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyAssetTreeView.cpp, строка 145 · function

```
FString FSubAssemblySectionItem::GetPath() const
```

AST · строки 145–148

```
147 Возвращает SubAssemblySection.IsValid() ? SubAssemblySection->GetSequencePath() : FString()
```

<a id="sym-860116"></a>

## FSubAssemblySectionItem::SetPath

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyAssetTreeView.cpp, строка 150 · function

```
void FSubAssemblySectionItem::SetPath(const FString & InPath)
```

AST · строки 150–156

```
152 Если (SubAssemblySection.IsValid())
154   Вызывает SubAssemblySection->SetSequencePath(FPaths::GetPath(InPath))
```

<a id="sym-860117"></a>

## FAssociatedAssetItem::AsAssociatedAsset

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyAssetTreeView.cpp, строка 165 · function

```
TSharedPtr<FAssociatedAssetItem> FAssociatedAssetItem::AsAssociatedAsset()
```

Возвращает результат SharedThis с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 165–165

```
165 Возвращает SharedThis(this)
```

<a id="sym-860118"></a>

## FAssociatedAssetItem::FindAssetDesc

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyAssetTreeView.cpp, строка 168 · function

```
FAssemblyAssociatedAssetDesc * FAssociatedAssetItem::FindAssetDesc() const
```

AST · строки 168–175

```
170 Если (AssociatedAssembly.IsValid())
172   Возвращает Algo::FindBy(AssociatedAssembly->AssociatedAssets, AssetID, &FAssemblyAssociatedAssetDesc::AssetID)
174 Возвращает nullptr
```

<a id="sym-860119"></a>

## FAssociatedAssetItem::GetName

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyAssetTreeView.cpp, строка 178 · function

```
FString FAssociatedAssetItem::GetName() const
```

AST · строки 178–185

```
180 Если (const FAssemblyAssociatedAssetDesc* AssetDesc = FindAssetDesc())
182   Возвращает AssetDesc->AssetName.Template
184 Возвращает FString()
```

<a id="sym-860120"></a>

## FAssociatedAssetItem::SetName

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyAssetTreeView.cpp, строка 187 · function

```
void FAssociatedAssetItem::SetName(const FString & InName)
```

AST · строки 187–193

```
189 Если (FAssemblyAssociatedAssetDesc* AssetDesc = FindAssetDesc())
191   Записывает в AssetDesc->AssetName.Template значение InName
```

<a id="sym-860121"></a>

## FAssociatedAssetItem::GetDisplayName

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyAssetTreeView.cpp, строка 195 · function

```
FText FAssociatedAssetItem::GetDisplayName() const
```

AST · строки 195–198

```
197 Возвращает FText::FromString(GetName())
```

<a id="sym-860122"></a>

## FAssociatedAssetItem::SetDisplayName

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyAssetTreeView.cpp, строка 200 · function

```
void FAssociatedAssetItem::SetDisplayName(const FText & InDisplayName)
```

AST · строки 200–203

```
202 Вызывает SetName(InDisplayName.ToString())
```

<a id="sym-860123"></a>

## FAssociatedAssetItem::GetPath

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyAssetTreeView.cpp, строка 205 · function

```
FString FAssociatedAssetItem::GetPath() const
```

AST · строки 205–212

```
207 Если (const FAssemblyAssociatedAssetDesc* AssetDesc = FindAssetDesc())
209   Возвращает AssetDesc->RelativePath.Template
211 Возвращает FString()
```

<a id="sym-860124"></a>

## FAssociatedAssetItem::SetPath

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyAssetTreeView.cpp, строка 214 · function

```
void FAssociatedAssetItem::SetPath(const FString & InPath)
```

AST · строки 214–220

```
216 Если (FAssemblyAssociatedAssetDesc* AssetDesc = FindAssetDesc())
218   Записывает в AssetDesc->RelativePath.Template значение FPaths::GetPath(InPath)
```

<a id="sym-860125"></a>

## FCineAssemblyFolderItem::AsFolder

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyAssetTreeView.cpp, строка 230 · function

```
TSharedPtr<FCineAssemblyFolderItem> FCineAssemblyFolderItem::AsFolder()
```

Возвращает результат SharedThis с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 230–230

```
230 Возвращает SharedThis(this)
```

<a id="sym-860126"></a>

## FCineAssemblyFolderItem::CanAcceptDrop

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyAssetTreeView.cpp, строка 231 · function

```
TOptional<EItemDropZone> FCineAssemblyFolderItem::CanAcceptDrop() const
```

AST · строки 231–231

```
231 Возвращает EItemDropZone::OntoItem
```

<a id="sym-860127"></a>

## FCineAssemblyFolderItem::IsReadOnly

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyAssetTreeView.cpp, строка 232 · function

```
bool FCineAssemblyFolderItem::IsReadOnly() const
```

Результат определяет оператор == для левого операнда ParentFolder и правого операнда nullptr.

AST · строки 232–232

```
232 Возвращает ParentFolder == nullptr
```

<a id="sym-860128"></a>

## FCineAssemblyFolderItem::CanDrag

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyAssetTreeView.cpp, строка 233 · function

```
bool FCineAssemblyFolderItem::CanDrag() const
```

Результат определяет оператор != для левого операнда ParentFolder и правого операнда nullptr.

AST · строки 233–233

```
233 Возвращает ParentFolder != nullptr
```

<a id="sym-860129"></a>

## FCineAssemblyFolderItem::GetName

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyAssetTreeView.cpp, строка 235 · function

```
FString FCineAssemblyFolderItem::GetName() const
```

Возвращает результат FPaths::GetPathLeaf с аргументами FullPath. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 235–238

```
237 Возвращает FPaths::GetPathLeaf(FullPath)
```

<a id="sym-860130"></a>

## FCineAssemblyFolderItem::SetName

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyAssetTreeView.cpp, строка 240 · function

```
void FCineAssemblyFolderItem::SetName(const FString & InName)
```

AST · строки 240–243

```
242 Записывает в FullPath значение FPaths::GetPath(FullPath) / InName
```

<a id="sym-860131"></a>

## FCineAssemblyFolderItem::GetDisplayName

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyAssetTreeView.cpp, строка 245 · function

```
FText FCineAssemblyFolderItem::GetDisplayName() const
```

AST · строки 245–248

```
247 Возвращает FText::FromString(GetName())
```

<a id="sym-860132"></a>

## FCineAssemblyFolderItem::SetDisplayName

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyAssetTreeView.cpp, строка 250 · function

```
void FCineAssemblyFolderItem::SetDisplayName(const FText & InDisplayName)
```

AST · строки 250–253

```
252 Записывает в FullPath значение FPaths::GetPath(FullPath) / InDisplayName.ToString()
```

<a id="sym-860133"></a>

## FCineAssemblyFolderItem::GetPath

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyAssetTreeView.cpp, строка 255 · function

```
FString FCineAssemblyFolderItem::GetPath() const
```

AST · строки 255–258

```
257 Возвращает FullPath
```

<a id="sym-860134"></a>

## FCineAssemblyFolderItem::SetPath

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyAssetTreeView.cpp, строка 260 · function

```
void FCineAssemblyFolderItem::SetPath(const FString & InPath)
```

Выполняет присваивание FullPath из InPath. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 260–263

```
262 Записывает в FullPath значение InPath
```

<a id="sym-860135"></a>

## FCineAssemblyFolderItem::GetChildFolders

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyAssetTreeView.cpp, строка 266 · function

```
TArray<TSharedPtr<FCineAssemblyFolderItem>> FCineAssemblyFolderItem::GetChildFolders() const
```

AST · строки 266–278

```
268 Объявляет — TArray<TSharedPtr<FCineAssemblyFolderItem>> ChildFolders;
269 Перебор — for (const TSharedPtr<ICineAssemblyTreeItem>& Child : Children)
271   Если (TSharedPtr<FCineAssemblyFolderItem> ChildFolder = Child->AsFolder())
273     Вызывает ChildFolders.Add(ChildFolder)
277 Возвращает ChildFolders
```

<a id="sym-860136"></a>

## UE::CineAssemblyTools::Private::__anon6ac62b590102

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyAssetTreeView.cpp, строка 290 · function

```
UE::CineAssemblyTools::Private::__anon6ac62b590102(const TSharedPtr<ICineAssemblyTreeItem>& A, const TSharedPtr<ICineAssemblyTreeItem>& B)
```

Лямбда AST · строки 290–299

```
289 Захват лямбды — []
291 Объявляет — const bool bAIsFolder = A->AsFolder().IsValid();
292 Объявляет — const bool bBIsFolder = B->AsFolder().IsValid();
293 Если (bAIsFolder != bBIsFolder)
295   Возвращает bBIsFolder
298 Возвращает A->GetName() < B->GetName()
```

<a id="sym-860137"></a>

## UE::CineAssemblyTools::Private::SortTreeItemsRecursive

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyAssetTreeView.cpp, строка 301 · function

```
void UE::CineAssemblyTools::Private::SortTreeItemsRecursive(const TSharedPtr<FCineAssemblyFolderItem> & FolderItem)
```

AST · строки 301–308

```
303 Вызывает FolderItem->Children.Sort(SortTreeItems)
304 Перебор — for (const TSharedPtr<FCineAssemblyFolderItem>& ChildFolder : FolderItem->GetChildFolders())
306   Вызывает SortTreeItemsRecursive(ChildFolder)
```

<a id="sym-860138"></a>

## UE::CineAssemblyTools::Private::GetFolderTemplates

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyAssetTreeView.cpp, строка 311 · function

```
TArray<FString> UE::CineAssemblyTools::Private::GetFolderTemplates(UCineAssembly * Assembly)
```

AST · строки 311–327

```
313 Если (!Assembly)
315   Возвращает TArray<FString>()
319 Объявляет — TArrayView<FTemplateString> DefaultFolderNames = Assembly->DefaultFolderNames;
321 Объявляет — TArray<FString> TemplateFolderNames;
322 Вызывает TemplateFolderNames.Reserve(DefaultFolderNames.Num())
324 Вызывает Algo::Transform(DefaultFolderNames, TemplateFolderNames, [](const FTemplateString& TemplateString) { return TemplateString.Template; })
326 Возвращает TemplateFolderNames
```

<a id="sym-860139"></a>

## UE::CineAssemblyTools::Private::GetFolderTemplates::__anon6ac62b590202

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyAssetTreeView.cpp, строка 324 · function

```
UE::CineAssemblyTools::Private::GetFolderTemplates::__anon6ac62b590202(const FTemplateString& TemplateString)
```

Лямбда AST · строки 324–324

```
324 Захват лямбды — []
324 Возвращает TemplateString.Template
```

<a id="sym-860140"></a>

## UE::CineAssemblyTools::Private::SetFolderTemplates

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyAssetTreeView.cpp, строка 330 · function

```
void UE::CineAssemblyTools::Private::SetFolderTemplates(UCineAssembly * Assembly,const TArray<FString> & InFolderTemplates)
```

AST · строки 330–341

```
332 Если (!Assembly)
334   Завершает вызов без значения
337 Объявляет — TArray<FTemplateString>& DefaultFolderNames = Assembly->DefaultFolderNames;
339 Вызывает DefaultFolderNames.Reset(InFolderTemplates.Num())
340 Вызывает Algo::Transform(InFolderTemplates, DefaultFolderNames, [](const FString& TemplateString) { return FTemplateString(TemplateString, FText::GetEmpty()); })
```

<a id="sym-860141"></a>

## UE::CineAssemblyTools::Private::SetFolderTemplates::__anon6ac62b590302

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyAssetTreeView.cpp, строка 340 · function

```
UE::CineAssemblyTools::Private::SetFolderTemplates::__anon6ac62b590302(const FString& TemplateString)
```

Лямбда AST · строки 340–340

```
340 Захват лямбды — []
340 Возвращает FTemplateString(TemplateString, FText::GetEmpty())
```

<a id="sym-860142"></a>

## UE::CineAssemblyTools::Private::GetFolderListRecursive

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyAssetTreeView.cpp, строка 344 · function

```
void UE::CineAssemblyTools::Private::GetFolderListRecursive(const TSharedPtr<FCineAssemblyFolderItem> & FolderItem,TArray<FString> & OutFolderList)
```

AST · строки 344–351

```
346 Перебор — for (const TSharedPtr<FCineAssemblyFolderItem>& ChildFolder : FolderItem->GetChildFolders())
348   Вызывает OutFolderList.Add(ChildFolder->GetPath())
349   Вызывает GetFolderListRecursive(ChildFolder, OutFolderList)
```

<a id="sym-860143"></a>

## UE::CineAssemblyTools::Private::FindFolderByPathRecursive

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyAssetTreeView.cpp, строка 354 · function

```
TSharedPtr<FCineAssemblyFolderItem> UE::CineAssemblyTools::Private::FindFolderByPathRecursive(const TSharedPtr<FCineAssemblyFolderItem> & FolderItem,const FString & FolderPath)
```

AST · строки 354–374

```
357 Объявляет — FString NormalizedPath = FolderPath;
358 Вызывает NormalizedPath.RemoveFromEnd(TEXT("/"))
360 Если (FolderItem->GetPath().Equals(NormalizedPath))
362   Возвращает FolderItem
365 Перебор — for (const TSharedPtr<FCineAssemblyFolderItem>& ChildFolder : FolderItem->GetChildFolders())
367   Если (const TSharedPtr<FCineAssemblyFolderItem>& MatchingFolder = FindFolderByPathRecursive(ChildFolder, NormalizedPath))
369     Возвращает MatchingFolder
373 Возвращает nullptr
```

<a id="sym-860144"></a>

## UE::CineAssemblyTools::Private::SetChildrenPathRecursive

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyAssetTreeView.cpp, строка 377 · function

```
void UE::CineAssemblyTools::Private::SetChildrenPathRecursive(const TSharedPtr<FCineAssemblyFolderItem> & FolderItem,const FString & NewPath)
```

AST · строки 377–389

```
379 Перебор — for (const TSharedPtr<ICineAssemblyTreeItem>& Child : FolderItem->Children)
381   Объявляет — const FString NewChildPath = NewPath / Child->GetName();
382   Вызывает Child->SetPath(NewChildPath)
384   Если (TSharedPtr<FCineAssemblyFolderItem> ChildFolder = Child->AsFolder())
386     Вызывает SetChildrenPathRecursive(ChildFolder, NewChildPath)
```

<a id="sym-860145"></a>

## UE::CineAssemblyTools::Private::ContainsRecursive

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyAssetTreeView.cpp, строка 392 · function

```
bool UE::CineAssemblyTools::Private::ContainsRecursive(const TSharedPtr<FCineAssemblyFolderItem> & InParentFolder,const TSharedPtr<ICineAssemblyTreeItem> & InItem)
```

AST · строки 392–408

```
394 Если (InParentFolder->Children.Contains(InItem))
396   Возвращает true
399 Перебор — for (const TSharedPtr<FCineAssemblyFolderItem>& ChildFolder : InParentFolder->GetChildFolders())
401   Если (ContainsRecursive(ChildFolder, InItem))
403     Возвращает true
407 Возвращает false
```

<a id="sym-860146"></a>

## UE::CineAssemblyTools::Private::RemoveSubAssemblySection

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyAssetTreeView.cpp, строка 411 · function

```
void UE::CineAssemblyTools::Private::RemoveSubAssemblySection(UMovieSceneSubAssemblySection * SubAssemblySection)
```

AST · строки 411–431

```
413 Если (!SubAssemblySection)
415   Завершает вызов без значения
420 Если (UMovieSceneSubAssemblyTrack* Track = SubAssemblySection->GetTypedOuter<UMovieSceneSubAssemblyTrack>())
422   Вызывает Track->RemoveSection(*SubAssemblySection)
423   Если (Track->GetAllSections().IsEmpty())
425     Если (UMovieScene* OwningMovieScene = Track->GetTypedOuter<UMovieScene>())
427       Вызывает OwningMovieScene->RemoveTrack(*Track)
```

<a id="sym-860147"></a>

## UE::CineAssemblyTools::Private::RemoveAssociatedAsset

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyAssetTreeView.cpp, строка 433 · function

```
void UE::CineAssemblyTools::Private::RemoveAssociatedAsset(const TSharedPtr<FAssociatedAssetItem> & AssetItem)
```

AST · строки 433–439

```
435 Если (UCineAssembly* Assembly = AssetItem->GetAssembly())
437   Вызывает Assembly->RemoveAssociatedAsset(AssetItem->AssetID)
```

<a id="sym-860148"></a>

## UE::CineAssemblyTools::Private::FindOrCreateFolderByPath

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyAssetTreeView.cpp, строка 442 · function

```
TSharedPtr<FCineAssemblyFolderItem> UE::CineAssemblyTools::Private::FindOrCreateFolderByPath(const TSharedPtr<FCineAssemblyFolderItem> & ContentRoot,const FString & FolderPath,UCineAssembly * Assembly)
```

AST · строки 442–475

```
444 Если (FolderPath.IsEmpty())
446   Возвращает ContentRoot
450 Объявляет — FString NormalizedPath = FolderPath;
451 Вызывает NormalizedPath.RemoveFromEnd(TEXT("/"))
454 Если (TSharedPtr<FCineAssemblyFolderItem> ExistingFolder = FindFolderByPathRecursive(ContentRoot, NormalizedPath))
456   Возвращает ExistingFolder
460 Объявляет — const FString ParentPath = FPaths::GetPath(NormalizedPath);
461 Объявляет — TSharedPtr<FCineAssemblyFolderItem> ParentFolder = FindOrCreateFolderByPath(ContentRoot, ParentPath, Assembly);
463 Если (!ParentFolder)
465   Возвращает nullptr
468 Объявляет — TSharedPtr<FCineAssemblyFolderItem> NewFolder = MakeShared<FCineAssemblyFolderItem>();
469 Вызывает NewFolder->SetPath(NormalizedPath)
470 Записывает в NewFolder->ParentFolder значение ParentFolder
471 Вызывает NewFolder->SetAssembly(Assembly)
472 Вызывает ParentFolder->Children.Add(NewFolder)
474 Возвращает NewFolder
```

<a id="sym-860149"></a>

## UE::CineAssemblyTools::Private::MakeUniqueFolderPath

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyAssetTreeView.cpp, строка 478 · function

```
FString UE::CineAssemblyTools::Private::MakeUniqueFolderPath(const TSharedPtr<FCineAssemblyFolderItem> & FolderItem)
```

AST · строки 478–510

```
481 Объявляет — const FString BaseName = FolderItem->GetPath() / TEXT("NewFolder");
484 Объявляет — int32 CharIndex = BaseName.Len() - 1;
485 Цикл с условием — while (CharIndex >= 0 && BaseName[CharIndex] >= TEXT('0') && BaseName[CharIndex] <= TEXT('9'))
487   Операция — --CharIndex
491 Объявляет — int32 IntSuffix = 1;
492 Объявляет — FString TrimmedBaseName = BaseName;
493 Если (CharIndex >= 0 && CharIndex < BaseName.Len() - 1)
495   Записывает в TrimmedBaseName значение BaseName.Left(CharIndex + 1)
497   Объявляет — const FString TrailingInteger = BaseName.RightChop(CharIndex + 1);
498   Записывает в IntSuffix значение FCString::Atoi(*TrailingInteger) + 1
501 Объявляет — FString WorkingName = TrimmedBaseName;
503 Цикл с условием — while (Algo::ContainsBy(FolderItem->GetChildFolders(), WorkingName, &FCineAssemblyFolderItem::FullPath))
505   Записывает в WorkingName значение FString::Printf(TEXT("%s%d"), *TrimmedBaseName, IntSuffix)
506   Операция — IntSuffix++
509 Возвращает WorkingName
```

<a id="sym-860150"></a>

## SCineAssemblyAssetTreeView::Construct

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyAssetTreeView.cpp, строка 513 · function

```
void SCineAssemblyAssetTreeView::Construct(const FArguments & InArgs,UCineAssembly * InAssembly)
```

AST · строки 513–543

```
515 Записывает в WeakAssembly значение InAssembly
517 Записывает в bIsReadOnly значение InArgs._IsReadOnly
518 Записывает в bDisplayHintText значение InArgs._DisplayHintText
519 Записывает в SelectionMode значение InArgs._SelectionMode
520 Записывает в bShouldEvaluateTokens значение InArgs._ShouldEvaluateTokens
522 Записывает в OnItemRemoved значение InArgs._OnItemRemoved
524 Вызывает InitializeContentTree(InAssembly, RootFolder, TopLevelAssemblyItem)
525 Вызывает TreeItems.Add(RootFolder)
527 Записывает в TreeView значение SNew(STreeView<TSharedPtr<ICineAssemblyTreeItem>>) .TreeItemsSource(&TreeItems) .SelectionMode(SelectionMode) .OnGenerateRow(this, &SCineAssemblyAssetTreeView::OnGenerateTreeRow) .OnGetChildren(this, &SCineAssemblyAssetTreeView::OnGetChildren) .OnItemsRebuilt(this, &SCineAssemblyAssetTreeView::OnTreeItemsRebuilt) .OnContextMenuOpening(this, &SCineAssemblyAssetTreeView::MakeContentTreeContextMenu) .OnMouseButtonDoubleClick(this, &SCineAssemblyAssetTreeView::OnTreeViewDoubleClick) .OnKeyDownHandler(this, &SCineAssemblyAssetTreeView::OnTreeViewKeyDown)
537 Вызывает ExpandTreeRecursive(RootFolder)
539 Операция — ChildSlot [ TreeView.ToSharedRef() ]
```

<a id="sym-860151"></a>

## SCineAssemblyAssetTreeView::InitializeContentTree

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyAssetTreeView.cpp, строка 545 · function

```
void SCineAssemblyAssetTreeView::InitializeContentTree(UCineAssembly * Assembly,TSharedPtr<FCineAssemblyFolderItem> & ContentRoot,TSharedPtr<FSubAssemblyItem> & TopLevelAssembly)
```

AST · строки 545–601

```
547 Объявляет — using namespace UE::CineAssemblyTools::Private;
550 Записывает в ContentRoot значение MakeShared<FCineAssemblyFolderItem>()
551 Вызывает ContentRoot->SetPath(TEXT(""))
553 Если (!Assembly)
555   Завершает вызов без значения
559 Объявляет — TArray<FString> FolderTemplates = GetFolderTemplates(Assembly);
560 Вызывает FolderTemplates.Sort()
562 Перебор — for (FString FolderPath : FolderTemplates)
564   Вызывает FolderPath.RemoveFromEnd(TEXT("/"))
565   Объявляет — const FString ParentPath = FPaths::GetPath(FolderPath);
568   Объявляет — TSharedPtr<FCineAssemblyFolderItem> ParentFolder = FindOrCreateFolderByPath(ContentRoot, ParentPath, Assembly);
569   Если (ParentFolder)
571     Объявляет — TSharedPtr<FCineAssemblyFolderItem> NewItem = MakeShared<FCineAssemblyFolderItem>();
572     Вызывает NewItem->SetPath(FolderPath)
573     Записывает в NewItem->ParentFolder значение ParentFolder
574     Вызывает NewItem->SetAssembly(Assembly)
575     Вызывает ParentFolder->Children.Add(NewItem)
580 Записывает в TopLevelAssembly значение MakeShared<FSubAssemblyItem>()
582 Объявляет — const FString& TopLevelAssemblyPath = Assembly->PathRelativeToRoot.Template;
583 Объявляет — TSharedPtr<FCineAssemblyFolderItem> ParentFolder = FindOrCreateFolderByPath(ContentRoot, TopLevelAssemblyPath, Assembly);
584 Если (ParentFolder)
586   Записывает в TopLevelAssembly->ParentFolder значение ParentFolder
587   Вызывает TopLevelAssembly->SetAssembly(Assembly)
588   Вызывает ParentFolder->Children.Add(TopLevelAssembly)
592 Вызывает AddSubAssemblySectionsToTree(Assembly, ContentRoot)
595 Вызывает AddSubAssembliesToTree(Assembly, ContentRoot)
598 Вызывает AddAssociatedAssetsToTree(Assembly, ContentRoot)
600 Вызывает SortTreeItemsRecursive(ContentRoot)
```

<a id="sym-860152"></a>

## SCineAssemblyAssetTreeView::AddSubAssemblySectionsToTree

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyAssetTreeView.cpp, строка 603 · function

```
void SCineAssemblyAssetTreeView::AddSubAssemblySectionsToTree(UCineAssembly * Assembly,TSharedPtr<FCineAssemblyFolderItem> & ContentRoot)
```

AST · строки 603–625

```
605 Объявляет — TArray<UMovieSceneSubSection*> SubSections;
606 Вызывает MovieSceneHelpers::GetDescendantSubSections(Assembly->GetMovieScene(), SubSections)
608 Перебор — for (UMovieSceneSubSection* SubSection : SubSections)
610   Объявляет — UMovieSceneSubAssemblySection* SubAssemblySection = Cast<UMovieSceneSubAssemblySection>(SubSection);
612   Если (SubAssemblySection && SubAssemblySection->IsTemplateSection())
615     Если (TSharedPtr<FCineAssemblyFolderItem> ParentFolder = UE::CineAssemblyTools::Private::FindOrCreateFolderByPath(ContentRoot, SubAssemblySection->GetSequencePath(), Assembly))
618       Объявляет — TSharedPtr<FSubAssemblySectionItem> NewItem = MakeShared<FSubAssemblySectionItem>();
619       Записывает в NewItem->ParentFolder значение ParentFolder
620       Записывает в NewItem->SubAssemblySection значение SubAssemblySection
621       Вызывает ParentFolder->Children.Add(NewItem)
```

<a id="sym-860153"></a>

## SCineAssemblyAssetTreeView::AddSubAssembliesToTree

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyAssetTreeView.cpp, строка 627 · function

```
void SCineAssemblyAssetTreeView::AddSubAssembliesToTree(UCineAssembly * Assembly,TSharedPtr<FCineAssemblyFolderItem> & ContentRoot)
```

AST · строки 627–653

```
631 Перебор — for (UMovieSceneSubSection* SubSection : Assembly->SubAssemblies)
633   Если (UCineAssembly* SubAssembly = Cast<UCineAssembly>(SubSection->GetSequence()))
635     Записывает в SubAssembly->AssemblyName.Resolved значение UCineAssemblyNamingTokens::GetResolvedText(SubAssembly->AssemblyName.Template, SubAssembly)
638     Объявляет — TSharedPtr<FCineAssemblyFolderItem> SubAssemblyContentRoot;
639     Объявляет — TSharedPtr<FSubAssemblyItem> SubAssemblyTreeItem;
640     Вызывает InitializeContentTree(SubAssembly, SubAssemblyContentRoot, SubAssemblyTreeItem)
643     Если (TSharedPtr<FCineAssemblyFolderItem> ParentFolder = UE::CineAssemblyTools::Private::FindOrCreateFolderByPath(ContentRoot, SubAssembly->PathRelativeToParent.Template, Assembly))
645       Перебор — for (const TSharedPtr<ICineAssemblyTreeItem>& Child : SubAssemblyContentRoot->Children)
647         Вызывает ParentFolder->Children.Add(Child)
648         Записывает в Child->ParentFolder значение ParentFolder
```

<a id="sym-860154"></a>

## SCineAssemblyAssetTreeView::AddAssociatedAssetsToTree

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyAssetTreeView.cpp, строка 655 · function

```
void SCineAssemblyAssetTreeView::AddAssociatedAssetsToTree(UCineAssembly * Assembly,TSharedPtr<FCineAssemblyFolderItem> & ContentRoot)
```

AST · строки 655–670

```
657 Перебор — for (const FAssemblyAssociatedAssetDesc& AssetDesc : Assembly->AssociatedAssets)
659   Объявляет — const FString& RelativePath = AssetDesc.RelativePath.Template;
661   Если (TSharedPtr<FCineAssemblyFolderItem> ParentFolder = UE::CineAssemblyTools::Private::FindOrCreateFolderByPath(ContentRoot, RelativePath, Assembly))
663     Объявляет — TSharedPtr<FAssociatedAssetItem> NewItem = MakeShared<FAssociatedAssetItem>();
664     Записывает в NewItem->ParentFolder значение ParentFolder
665     Вызывает NewItem->SetAssembly(Assembly)
666     Записывает в NewItem->AssetID значение AssetDesc.AssetID
667     Вызывает ParentFolder->Children.Add(NewItem)
```

<a id="sym-860155"></a>

## SCineAssemblyAssetTreeView::Reinitialize

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyAssetTreeView.cpp, строка 672 · function

```
void SCineAssemblyAssetTreeView::Reinitialize()
```

AST · строки 672–680

```
674 Вызывает TreeItems.Empty()
675 Вызывает InitializeContentTree(WeakAssembly.Get(), RootFolder, TopLevelAssemblyItem)
676 Вызывает TreeItems.Add(RootFolder)
678 Вызывает ExpandTreeRecursive(RootFolder)
679 Вызывает TreeView->RequestTreeRefresh()
```

<a id="sym-860156"></a>

## SCineAssemblyAssetTreeView::AddFolder

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyAssetTreeView.cpp, строка 682 · function

```
void SCineAssemblyAssetTreeView::AddFolder()
```

AST · строки 682–721

```
684 Объявляет — using namespace UE::CineAssemblyTools::Private;
686 Объявляет — TSharedPtr<FCineAssemblyFolderItem> NewFolder = MakeShared<FCineAssemblyFolderItem>();
690 Объявляет — TSharedPtr<FCineAssemblyFolderItem> ParentFolder = RootFolder;
692 Объявляет — TArray<TSharedPtr<ICineAssemblyTreeItem>> SelectedItems = TreeView->GetSelectedItems();
693 Если (SelectedItems.Num() == 1)
695   Если (TSharedPtr<FCineAssemblyFolderItem> SelectedFolder = SelectedItems[0]->AsFolder())
697     Записывает в ParentFolder значение SelectedFolder
699   Иначе
701     Записывает в ParentFolder значение SelectedItems[0]->ParentFolder
705 Вызывает NewFolder->SetPath(MakeUniqueFolderPath(ParentFolder))
706 Записывает в NewFolder->ParentFolder значение ParentFolder
707 Вызывает NewFolder->SetAssembly(WeakAssembly.Get())
709 Вызывает ParentFolder->Children.Add(NewFolder)
712 Вызывает ParentFolder->Children.Sort(SortTreeItems)
715 Записывает в MostRecentlyAddedItem значение NewFolder
717 Вызывает UpdateFolderList()
719 Вызывает TreeView->SetItemExpansion(ParentFolder, true)
720 Вызывает TreeView->RequestTreeRefresh()
```

<a id="sym-860157"></a>

## SCineAssemblyAssetTreeView::OnGenerateTreeRow

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyAssetTreeView.cpp, строка 723 · function

```
TSharedRef<ITableRow> SCineAssemblyAssetTreeView::OnGenerateTreeRow(TSharedPtr<ICineAssemblyTreeItem> TreeItem,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 723–849

```
725 Объявляет — TSharedPtr<SImage> Icon = SNew(SImage);
727 Если (TreeItem->AsFolder())
729   Вызывает Icon->SetImage(FCineAssemblyToolsStyle::Get().GetBrush("Icons.Folder"))
730   Вызывает Icon->SetColorAndOpacity(FAppStyle::Get().GetSlateColor("ContentBrowser.DefaultFolderColor"))
732 Иначе
732   Если (TSharedPtr<FAssociatedAssetItem> AssetItem = TreeItem->AsAssociatedAsset())
734     Если (const FAssemblyAssociatedAssetDesc* AssetDesc = AssetItem->FindAssetDesc())
736       Объявляет — UClass* AssetClass = AssetDesc->AssetClass.LoadSynchronous();
737       Вызывает Icon->SetImage(FSlateIconFinder::FindIconBrushForClass(AssetClass))
739     Вызывает Icon->SetColorAndOpacity(FLinearColor::White)
741   Иначе
743     Вызывает Icon->SetImage(FSlateIconFinder::FindIconBrushForClass(UCineAssembly::StaticClass()))
744     Вызывает Icon->SetColorAndOpacity(FLinearColor::White)
747 Если (!TreeItem->NamingTokenContext)
749   Записывает в TreeItem->NamingTokenContext значение TStrongObjectPtr<UCineAssemblyNamingTokensContext>(NewObject<UCineAssemblyNamingTokensContext>())
751 Записывает в TreeItem->NamingTokenContext->Assembly значение TreeItem->GetAssembly()
753 Объявляет — FNamingTokenFilterArgs FilterArgs;
754 Вызывает FilterArgs.AdditionalNamespacesToInclude.Add(UCineAssemblyNamingTokens::TokenNamespace)
757 Объявляет — TSharedRef<SWidget> TemplateAssetPicker = SNullWidget::NullWidget;
758 Если (TSharedPtr<FAssociatedAssetItem> AssetItem = TreeItem->AsAssociatedAsset())
760   Записывает в TemplateAssetPicker значение MakeTemplateAssetPicker(AssetItem)
763 Возвращает SNew(STableRow<TSharedPtr<ICineAssemblyTreeItem>>, OwnerTable) .ShowSelection(true) .Padding(FMargin(8.0f, 0.0f, 8.0f, 0.0f)) .OnCanAcceptDrop_Lambda([this](const FDragDropEvent& InDragDropEvent, EItemDropZone InDropZone, TSharedPtr<ICineAssemblyTreeItem> InItem) { if (bIsReadOnly) { return TOptional<EItemDropZone>(); } return InItem->CanAcceptDrop(); }) .OnAcceptDrop(this, &SCineAssemblyAssetTreeView::OnTreeRowAcceptDrop) .OnDragDetected(this, &SCineAssemblyAssetTreeView::OnTreeRowDragDetected) .Content() [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("NoBorder")) .Padding(0.0f) .ToolTipText(this, &SCineAssemblyAssetTreeView::GetTreeItemTooltipText, TreeItem) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(0.0f, 0.0f, 2.0f, 0.0f) [ Icon.ToSharedRef() ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(0.0f, 0.0f, 8.0f, 0.0f) [ SAssignNew(TreeItem->NameWidget, SNamingTokensEditableTextBox) .SupportInlineEdit(true) .ShouldEvaluateTokens(bShouldEvaluateTokens) .Contexts({ TreeItem->NamingTokenContext.Get() }) .FilterArgs(FilterArgs) .EvaluationFrequency(1.0f) .ShowUnsetTokenWarning(bShouldEvaluateTokens) .TextBoxPadding(FMargin(4, 2, 0, 2)) .IsReadOnly(bIsReadOnly || TreeItem->IsReadOnly()) .DisplayTokenIcon(false) .DisplayBorderImage(false) .DisplayErrorMessage(!TreeItem->IsReadOnly()) .Text(this, &SCineAssemblyAssetTreeView::GetTreeItemDisplayName, TreeItem) .OnTextCommitted(this, &SCineAssemblyAssetTreeView::OnTreeItemTextCommitted, TreeItem) .OnValidateTokenizedText(this, &SCineAssemblyAssetTreeView::OnValidateTreeItemName, TreeItem) .OnTokenizedTextEvaluated(this, &SCineAssemblyAssetTreeView::OnTreeItemTextResolved, TreeItem) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(this, &SCineAssemblyAssetTreeView::GetTreeItemLabelText, TreeItem) .Font(FCoreStyle::GetDefaultFontStyle("Italic", 10)) .ColorAndOpacity(FSlateColor(FLinearColor(1.0f, 1.0f, 1.0f, 0.3f))) ] + SHorizontalBox::Slot() .FillWidth(1.0f) [ SNullWidget::NullWidget ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(4.0f, 0.0f, 0.0f, 0.0f) [ TemplateAssetPicker ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(4.0f, 0.0f, 0.0f, 0.0f) [ MakeMetadataLinkButton(TreeItem) ] ] ]
```

<a id="sym-860158"></a>

## SCineAssemblyAssetTreeView::OnGenerateTreeRow::__anon6ac62b590402

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyAssetTreeView.cpp, строка 767 · function

```
SCineAssemblyAssetTreeView::OnGenerateTreeRow::__anon6ac62b590402(const FDragDropEvent& InDragDropEvent, EItemDropZone InDropZone, TSharedPtr<ICineAssemblyTreeItem> InItem)
```

Лямбда AST · строки 767–773

```
766 Захват лямбды — [this]
768 Если (bIsReadOnly)
770   Возвращает TOptional<EItemDropZone>()
772 Возвращает InItem->CanAcceptDrop()
```

<a id="sym-860159"></a>

## SCineAssemblyAssetTreeView::MakeTemplateAssetPicker

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyAssetTreeView.cpp, строка 851 · function

```
TSharedRef<SWidget> SCineAssemblyAssetTreeView::MakeTemplateAssetPicker(TSharedPtr<FAssociatedAssetItem> AssetItem)
```

AST · строки 851–877

```
854 Если (bIsReadOnly)
856   Возвращает SNullWidget::NullWidget
859 Объявляет — const FAssemblyAssociatedAssetDesc* AssetDesc = AssetItem ? AssetItem->FindAssetDesc() : nullptr;
860 Объявляет — UClass* AssetClass = AssetDesc ? AssetDesc->AssetClass.LoadSynchronous() : nullptr;
861 Если (!AssetClass)
863   Возвращает SNullWidget::NullWidget
866 Возвращает SNew(SBox) .WidthOverride(220.0f) [ SNew(SObjectPropertyEntryBox) .AllowedClass(AssetClass) .AllowClear(true) .DisplayThumbnail(false) .ToolTipText(LOCTEXT("TemplateAssetTooltip", "Template asset used when a CineAssembly is created from this schema. None creates a blank asset. Existing assemblies are not affected.")) .ObjectPath(this, &SCineAssemblyAssetTreeView::GetTemplateAssetObjectPath, AssetItem) .OnObjectChanged(this, &SCineAssemblyAssetTreeView::OnTemplateAssetChanged, AssetItem) ]
```

<a id="sym-860160"></a>

## SCineAssemblyAssetTreeView::GetTemplateAssetObjectPath

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyAssetTreeView.cpp, строка 879 · function

```
FString SCineAssemblyAssetTreeView::GetTemplateAssetObjectPath(TSharedPtr<FAssociatedAssetItem> AssetItem) const
```

AST · строки 879–887

```
881 Объявляет — const FAssemblyAssociatedAssetDesc* AssetDesc = AssetItem ? AssetItem->FindAssetDesc() : nullptr;
882 Если (AssetDesc)
884   Возвращает AssetDesc->TemplateAsset.ToString()
886 Возвращает FString()
```

<a id="sym-860161"></a>

## SCineAssemblyAssetTreeView::OnTemplateAssetChanged

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyAssetTreeView.cpp, строка 889 · function

```
void SCineAssemblyAssetTreeView::OnTemplateAssetChanged(const FAssetData & AssetData,TSharedPtr<FAssociatedAssetItem> AssetItem)
```

AST · строки 889–903

```
891 Если (!AssetItem)
893   Завершает вызов без значения
896 Объявляет — UCineAssembly* Assembly = AssetItem->GetAssembly();
897 Объявляет — FAssemblyAssociatedAssetDesc* AssetDesc = AssetItem->FindAssetDesc();
898 Если (Assembly && AssetDesc)
900   Вызывает Assembly->Modify()
901   Записывает в AssetDesc->TemplateAsset значение AssetData.GetSoftObjectPath()
```

<a id="sym-860162"></a>

## SCineAssemblyAssetTreeView::MakeMetadataLinkButton

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyAssetTreeView.cpp, строка 905 · function

```
TSharedRef<SWidget> SCineAssemblyAssetTreeView::MakeMetadataLinkButton(TSharedPtr<ICineAssemblyTreeItem> TreeItem)
```

AST · строки 905–931

```
907 Если (bIsReadOnly)
909   Возвращает SNullWidget::NullWidget
912 Если (TSharedPtr<FAssociatedAssetItem> AssetItem = TreeItem->AsAssociatedAsset())
914   Объявляет — const FAssemblyAssociatedAssetDesc* AssetDesc = AssetItem->FindAssetDesc();
915   Если (!AssetDesc)
917     Возвращает SNullWidget::NullWidget
919   Возвращает SNew(SAssemblyMetadataLink, AssetItem->GetAssembly(), AssetDesc->AssetID)
922 Если (TSharedPtr<FSubAssemblySectionItem> SectionItem = TreeItem->AsSubAssemblySection())
924   Если (SectionItem->SubAssemblySection.IsValid() && SectionItem->SubAssemblySection->IsTemplateSection())
926     Возвращает SNew(SAssemblyMetadataLink, WeakAssembly.Get(), SectionItem->SubAssemblySection->GetSectionID())
930 Возвращает SNullWidget::NullWidget
```

<a id="sym-860163"></a>

## SCineAssemblyAssetTreeView::OnGetChildren

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyAssetTreeView.cpp, строка 933 · function

```
void SCineAssemblyAssetTreeView::OnGetChildren(TSharedPtr<ICineAssemblyTreeItem> TreeItem,TArray<TSharedPtr<ICineAssemblyTreeItem>> & OutNodes)
```

AST · строки 933–940

```
936 Если (TSharedPtr<FCineAssemblyFolderItem> FolderItem = TreeItem->AsFolder())
938   Вызывает OutNodes.Append(FolderItem->Children)
```

<a id="sym-860164"></a>

## SCineAssemblyAssetTreeView::OnTreeItemsRebuilt

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyAssetTreeView.cpp, строка 942 · function

```
void SCineAssemblyAssetTreeView::OnTreeItemsRebuilt()
```

AST · строки 942–950

```
945 Если (MostRecentlyAddedItem && MostRecentlyAddedItem->NameWidget)
947   Вызывает MostRecentlyAddedItem->NameWidget->EnterEditingMode()
948   Вызывает MostRecentlyAddedItem.Reset()
```

<a id="sym-860165"></a>

## SCineAssemblyAssetTreeView::GetTreeItemDisplayName

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyAssetTreeView.cpp, строка 952 · function

```
FText SCineAssemblyAssetTreeView::GetTreeItemDisplayName(TSharedPtr<ICineAssemblyTreeItem> TreeItem) const
```

AST · строки 952–966

```
954 Если (TreeItem == RootFolder)
956   Возвращает LOCTEXT("RootPathName", "Root Folder")
958 Иначе
958   Если (TreeItem == TopLevelAssemblyItem)
960     Возвращает FText::FromString(TEXT("{assembly}"))
962   Иначе
964     Возвращает TreeItem->GetDisplayName()
```

<a id="sym-860166"></a>

## SCineAssemblyAssetTreeView::GetTreeItemLabelText

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyAssetTreeView.cpp, строка 968 · function

```
FText SCineAssemblyAssetTreeView::GetTreeItemLabelText(TSharedPtr<ICineAssemblyTreeItem> TreeItem) const
```

AST · строки 968–1021

```
971 Если (TreeItem->AsSubAssembly())
973   Если (UCineAssembly* AssociatedAssembly = TreeItem->GetAssembly())
975     Объявляет — const FName AssemblyLabel = AssociatedAssembly->GetLabel();
976     Если (!AssemblyLabel.IsNone())
978       Возвращает FText::Format(LOCTEXT("LabelText", "[{0}]"), FText::FromName(AssemblyLabel))
984 Если (TSharedPtr<FAssociatedAssetItem> AssetItem = TreeItem->AsAssociatedAsset())
986   Если (const FAssemblyAssociatedAssetDesc* AssetDesc = AssetItem->FindAssetDesc())
988     Если (!AssetDesc->Label.IsNone())
990       Возвращает FText::Format(LOCTEXT("LabelText", "[{0}]"), FText::FromName(AssetDesc->Label))
996 Если (TSharedPtr<FSubAssemblySectionItem> SectionItem = TreeItem->AsSubAssemblySection())
998   Если (UMovieSceneSubAssemblySection* SubAssemblySection = SectionItem->SubAssemblySection.Get())
1000     Объявляет — FText LabelText;
1001     Если (!SubAssemblySection->Label.IsNone())
1003       Записывает в LabelText значение FText::Format(LOCTEXT("LabelText", "[{0}]"), FText::FromName(SubAssemblySection->Label))
1006     Объявляет — FText OriginText;
1007     Если (UObject* TemplateObject = SubAssemblySection->GetAssemblyTemplate())
1009       Записывает в OriginText значение FText::Format(LOCTEXT("TemplateOriginText", "from {0}"), FText::FromString(TemplateObject->GetName()))
1012     Если (!LabelText.IsEmpty() && !OriginText.IsEmpty())
1014       Возвращает FText::Format(LOCTEXT("LabeledOrigin", "{0} {1}"), LabelText, OriginText)
1016     Возвращает LabelText.IsEmpty() ? OriginText : LabelText
1020 Возвращает FText::GetEmpty()
```

<a id="sym-860167"></a>

## SCineAssemblyAssetTreeView::GetTreeItemTooltipText

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyAssetTreeView.cpp, строка 1023 · function

```
FText SCineAssemblyAssetTreeView::GetTreeItemTooltipText(TSharedPtr<ICineAssemblyTreeItem> TreeItem) const
```

AST · строки 1023–1051

```
1025 Если (TreeItem->AsSubAssemblySection())
1027   Возвращает FText::GetEmpty()
1030 Если (!bDisplayHintText)
1032   Возвращает FText::GetEmpty()
1035 Объявляет — UCineAssembly* AssociatedAssembly = TreeItem->GetAssembly();
1036 Если (!AssociatedAssembly)
1038   Возвращает FText::GetEmpty()
1041 Если (TreeItem->AsSubAssembly())
1043   Если (UCineAssembly* ParentAssembly = Cast<UCineAssembly>(AssociatedAssembly->ParentAssembly.TryLoad()))
1045     Возвращает FText::Format(LOCTEXT("CreatedByText", "created by {0}"), ParentAssembly->AssemblyName.Resolved)
1047   Возвращает FText::GetEmpty()
1050 Возвращает FText::Format(LOCTEXT("CreatedByText", "created by {0}"), AssociatedAssembly->AssemblyName.Resolved)
```

<a id="sym-860168"></a>

## SCineAssemblyAssetTreeView::OnTreeItemTextCommitted

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyAssetTreeView.cpp, строка 1053 · function

```
void SCineAssemblyAssetTreeView::OnTreeItemTextCommitted(const FText & InText,ETextCommit::Type InCommitType,TSharedPtr<ICineAssemblyTreeItem> TreeItem)
```

AST · строки 1053–1076

```
1055 Объявляет — using namespace UE::CineAssemblyTools::Private;
1058 Объявляет — const FString OldName = TreeItem->GetName();
1059 Если (OldName.Equals(InText.ToString()))
1061   Завершает вызов без значения
1064 Вызывает TreeItem->SetDisplayName(InText)
1066 Если (TSharedPtr<FCineAssemblyFolderItem> FolderItem = TreeItem->AsFolder())
1069   Вызывает SetChildrenPathRecursive(FolderItem, FolderItem->GetPath())
1070   Вызывает UpdateFolderList()
1073 Вызывает TreeItem->ParentFolder->Children.Sort(SortTreeItems)
1075 Вызывает TreeView->RequestTreeRefresh()
```

<a id="sym-860169"></a>

## SCineAssemblyAssetTreeView::OnValidateTreeItemName

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyAssetTreeView.cpp, строка 1078 · function

```
bool SCineAssemblyAssetTreeView::OnValidateTreeItemName(const FText & InText,FText & OutErrorMessage,TSharedPtr<ICineAssemblyTreeItem> TreeItem)
```

AST с фрагментами · строки 1078–1127

```
1080 Если (InText.IsEmpty())
1082   Записывает в OutErrorMessage значение LOCTEXT("EmptyItemNameErrorMessage", "Please provide a name for this item")
1083   Возвращает false
1087 Объявляет — FString InvalidCharacters = INVALID_OBJECTNAME_CHARACTERS INVALID_LONGPACKAGE_CHARACTERS;
1090 Записывает в InvalidCharacters значение InvalidCharacters.Replace(TEXT("{}"), TEXT(""))
1091 Записывает в InvalidCharacters значение InvalidCharacters.Replace(TEXT(":"), TEXT(""))
1093 Если (!FName::IsValidXName(InText.ToString(), InvalidCharacters, &OutErrorMessage))
1095   Возвращает false
1100 Если (TreeItem->AsSubAssemblySection())
1102   Объявляет — const FString PotentialName = InText.ToString();
1103   Если (PotentialName.Contains(TEXT("{assembly}")) || PotentialName.Contains(TEXT("{cat:assembly}")))
1105     Записывает в OutErrorMessage значение LOCTEXT("SubAssemblyAssemblyTokenError", "The {assembly} token cannot be used in an assembly name because it is self-referential. Use {parent} instead to reference the top-level assembly name.")
1106     Возвращает false
1112 Если (TreeItem->AsFolder())
1114   Объявляет — const bool bIsDuplicateName = Algo::AnyOf(TreeItem->ParentFolder->GetChildFolders(), [TreeItem, InText](const TSharedPtr<ICineAssemblyTreeItem>& ChildItem) { return ChildItem && (ChildItem != TreeItem) && ChildItem->GetDisplayName().EqualTo(InText); });
1119   Если (bIsDuplicateName)
1121     Записывает в OutErrorMessage значение LOCTEXT("DuplicateItemNameErrorMessage", "An item already exists at this location with this name")
1122     Возвращает false
1126 Возвращает true
```

<a id="sym-860170"></a>

## SCineAssemblyAssetTreeView::OnValidateTreeItemName::__anon6ac62b590502

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyAssetTreeView.cpp, строка 1115 · function

```
SCineAssemblyAssetTreeView::OnValidateTreeItemName::__anon6ac62b590502(const TSharedPtr<ICineAssemblyTreeItem>& ChildItem)
```

Лямбда AST · строки 1115–1117

```
1114 Захват лямбды — [TreeItem, InText]
1116 Возвращает ChildItem && (ChildItem != TreeItem) && ChildItem->GetDisplayName().EqualTo(InText)
```

<a id="sym-860171"></a>

## SCineAssemblyAssetTreeView::OnTreeItemTextResolved

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyAssetTreeView.cpp, строка 1129 · function

```
void SCineAssemblyAssetTreeView::OnTreeItemTextResolved(const FText & InText,TSharedPtr<ICineAssemblyTreeItem> TreeItem)
```

AST · строки 1129–1138

```
1131 Если (TreeItem->AsSubAssembly())
1133   Если (UCineAssembly* Assembly = TreeItem->GetAssembly())
1135     Записывает в Assembly->AssemblyName.Resolved значение InText
```

<a id="sym-860172"></a>

## SCineAssemblyAssetTreeView::OnTreeViewDoubleClick

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyAssetTreeView.cpp, строка 1140 · function

```
void SCineAssemblyAssetTreeView::OnTreeViewDoubleClick(TSharedPtr<ICineAssemblyTreeItem> TreeItem)
```

AST · строки 1140–1150

```
1143 Если (TreeItem && TreeItem->NameWidget)
1145   Если (!bIsReadOnly && !TreeItem->IsReadOnly())
1147     Вызывает TreeItem->NameWidget->EnterEditingMode()
```

<a id="sym-860173"></a>

## SCineAssemblyAssetTreeView::OnTreeViewKeyDown

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyAssetTreeView.cpp, строка 1152 · function

```
FReply SCineAssemblyAssetTreeView::OnTreeViewKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 1152–1175

```
1154 Если (bIsReadOnly)
1156   Возвращает FReply::Unhandled()
1159 Если (InKeyEvent.GetKey() == EKeys::Delete)
1162   Объявляет — TArray<TSharedPtr<ICineAssemblyTreeItem>> SelectedItems = TreeView->GetSelectedItems();
1163   Если (SelectedItems.Num() == 1)
1165     Объявляет — const TSharedPtr<ICineAssemblyTreeItem>& SelectedItem = SelectedItems[0];
1166     Если (!SelectedItem->IsReadOnly())
1168       Вызывает DeleteTreeItem(SelectedItem)
1169       Возвращает FReply::Handled()
1174 Возвращает FReply::Unhandled()
```

<a id="sym-860174"></a>

## SCineAssemblyAssetTreeView::MakeContentTreeContextMenu

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyAssetTreeView.cpp, строка 1177 · function

```
TSharedPtr<SWidget> SCineAssemblyAssetTreeView::MakeContentTreeContextMenu()
```

AST · строки 1177–1256

```
1180 Объявляет — TArray<TSharedPtr<ICineAssemblyTreeItem>> SelectedItems = TreeView->GetSelectedItems();
1181 Если (SelectedItems.Num() != 1)
1183   Возвращает SNullWidget::NullWidget
1186 Объявляет — TSharedPtr<ICineAssemblyTreeItem>& SelectedTreeItem = SelectedItems[0];
1188 Объявляет — constexpr bool bCloseAfterMenuSelection = true;
1189 Объявляет — FMenuBuilder MenuBuilder(bCloseAfterMenuSelection, nullptr);
1191 Если (!bIsReadOnly)
1193   Если (TSharedPtr<FCineAssemblyFolderItem> FolderItem = SelectedTreeItem->AsFolder())
1195     Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("AddChildFolderAction", "Add Child Folder"), FText::GetEmpty(), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Plus"), FUIAction(FExecuteAction::CreateLambda([this]() { AddFolder(); })), NAME_None, EUserInterfaceActionType::Button )
1205   Если (!SelectedTreeItem->IsReadOnly())
1207     Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("RenameAction", "Rename"), FText::GetEmpty(), FSlateIcon(FCineAssemblyToolsStyle::StyleName, "Icons.AssetNaming"), FUIAction(FExecuteAction::CreateLambda([SelectedTreeItem]() { SelectedTreeItem->NameWidget->EnterEditingMode(); })), NAME_None, EUserInterfaceActionType::Button )
1216     Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("DeleteAction", "Delete"), FText::GetEmpty(), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Delete"), FUIAction(FExecuteAction::CreateSP(this, &SCineAssemblyAssetTreeView::DeleteTreeItem, SelectedTreeItem)), NAME_None, EUserInterfaceActionType::Button )
1228 Объявляет — TSharedRef<SWidget> EditPanel = SNullWidget::NullWidget;
1229 Если (TSharedPtr<FSubAssemblyItem> SubAssemblyItem = SelectedTreeItem->AsSubAssembly())
1231   Записывает в EditPanel значение FCineAssemblyMetadataWidgets::MakeEditMenuForAssembly(SubAssemblyItem->GetAssembly())
1233 Иначе
1233   Если (TSharedPtr<FSubAssemblySectionItem> SectionItem = SelectedTreeItem->AsSubAssemblySection())
1235     Если (UMovieSceneSubAssemblySection* Section = SectionItem->SubAssemblySection.Get())
1237       Записывает в EditPanel значение FCineAssemblyMetadataWidgets::MakeEditMenuForSection(Section)
1240   Иначе
1240     Если (TSharedPtr<FAssociatedAssetItem> AssetItem = SelectedTreeItem->AsAssociatedAsset())
1242       Записывает в EditPanel значение FCineAssemblyMetadataWidgets::MakeEditMenuForAssociatedAsset(AssetItem->GetAssembly(), AssetItem->AssetID)
1245 Если (EditPanel != SNullWidget::NullWidget)
1247   Вызывает MenuBuilder.AddSubMenu( LOCTEXT("EditMenuLabel", "Edit"), LOCTEXT("EditMenuTooltip", "Edit this row's Label and per-instance Metadata."), FNewMenuDelegate::CreateLambda([EditPanel](FMenuBuilder& SubMenuBuilder) { SubMenuBuilder.AddWidget(EditPanel, FText::GetEmpty(), true); }), false, FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Edit"))
1255 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-860175"></a>

## SCineAssemblyAssetTreeView::MakeContentTreeContextMenu::__anon6ac62b590602

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyAssetTreeView.cpp, строка 1199 · function

```
SCineAssemblyAssetTreeView::MakeContentTreeContextMenu::__anon6ac62b590602()
```

Лямбда AST · строки 1199–1199

```
1199 Захват лямбды — [this]
1199 Вызывает AddFolder()
```

<a id="sym-860176"></a>

## SCineAssemblyAssetTreeView::MakeContentTreeContextMenu::__anon6ac62b590702

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyAssetTreeView.cpp, строка 1211 · function

```
SCineAssemblyAssetTreeView::MakeContentTreeContextMenu::__anon6ac62b590702()
```

Лямбда AST · строки 1211–1211

```
1211 Захват лямбды — [SelectedTreeItem]
1211 Вызывает SelectedTreeItem->NameWidget->EnterEditingMode()
```

<a id="sym-860177"></a>

## SCineAssemblyAssetTreeView::MakeContentTreeContextMenu::__anon6ac62b590802

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyAssetTreeView.cpp, строка 1250 · function

```
SCineAssemblyAssetTreeView::MakeContentTreeContextMenu::__anon6ac62b590802(FMenuBuilder& SubMenuBuilder)
```

Лямбда AST · строки 1250–1250

```
1250 Захват лямбды — [EditPanel]
1250 Вызывает SubMenuBuilder.AddWidget(EditPanel, FText::GetEmpty(), true)
```

<a id="sym-860178"></a>

## SCineAssemblyAssetTreeView::DeleteTreeItem

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyAssetTreeView.cpp, строка 1258 · function

```
void SCineAssemblyAssetTreeView::DeleteTreeItem(TSharedPtr<ICineAssemblyTreeItem> TreeItem)
```

AST · строки 1258–1280

```
1260 Если (TSharedPtr<FCineAssemblyFolderItem> FolderItem = TreeItem->AsFolder())
1262   Вызывает DeleteFolderItem(FolderItem)
1264 Иначе
1264   Если (TSharedPtr<FSubAssemblySectionItem> SectionItem = TreeItem->AsSubAssemblySection())
1266     Вызывает UE::CineAssemblyTools::Private::RemoveSubAssemblySection(SectionItem->SubAssemblySection.Get())
1268   Иначе
1268     Если (TSharedPtr<FAssociatedAssetItem> AssetItem = TreeItem->AsAssociatedAsset())
1270       Вызывает UE::CineAssemblyTools::Private::RemoveAssociatedAsset(AssetItem)
1273 Вызывает TreeItem->ParentFolder->Children.Remove(TreeItem)
1275 Вызывает UpdateFolderList()
1277 Вызывает TreeView->RequestTreeRefresh()
1279 Вызывает OnItemRemoved.ExecuteIfBound()
```

<a id="sym-860179"></a>

## SCineAssemblyAssetTreeView::DeleteFolderItem

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyAssetTreeView.cpp, строка 1282 · function

```
void SCineAssemblyAssetTreeView::DeleteFolderItem(const TSharedPtr<FCineAssemblyFolderItem> & FolderItem)
```

AST · строки 1282–1309

```
1285 Если (FolderItem->Children.Contains(TopLevelAssemblyItem))
1287   Вызывает FolderItem->Children.Remove(TopLevelAssemblyItem)
1288   Вызывает RootFolder->Children.Add(TopLevelAssemblyItem)
1289   Записывает в TopLevelAssemblyItem->ParentFolder значение RootFolder
1292 Перебор — for (const TSharedPtr<ICineAssemblyTreeItem>& Child : FolderItem->Children)
1294   Если (TSharedPtr<FCineAssemblyFolderItem> ChildFolder = Child->AsFolder())
1296     Вызывает DeleteFolderItem(ChildFolder)
1298   Иначе
1298     Если (TSharedPtr<FSubAssemblySectionItem> ChildSection = Child->AsSubAssemblySection())
1300       Вызывает UE::CineAssemblyTools::Private::RemoveSubAssemblySection(ChildSection->SubAssemblySection.Get())
1302     Иначе
1302       Если (TSharedPtr<FAssociatedAssetItem> ChildAsset = Child->AsAssociatedAsset())
1304         Вызывает UE::CineAssemblyTools::Private::RemoveAssociatedAsset(ChildAsset)
1308 Вызывает FolderItem->Children.Empty()
```

<a id="sym-860180"></a>

## SCineAssemblyAssetTreeView::UpdateFolderList

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyAssetTreeView.cpp, строка 1311 · function

```
void SCineAssemblyAssetTreeView::UpdateFolderList()
```

AST · строки 1311–1336

```
1313 Объявляет — using namespace UE::CineAssemblyTools::Private;
1315 Объявляет — UCineAssembly* Assembly = WeakAssembly.Get();
1316 Если (!Assembly)
1318   Завершает вызов без значения
1321 Объявляет — TArray<FString> CachedFolderList = GetFolderTemplates(Assembly);
1323 Объявляет — TArray<FString> FolderList;
1324 Вызывает GetFolderListRecursive(RootFolder, FolderList)
1326 Если (FolderList != CachedFolderList)
1328   Вызывает Assembly->Modify()
1329   Вызывает SetFolderTemplates(Assembly, FolderList)
1332 Если (TopLevelAssemblyItem->ParentFolder)
1334   Записывает в Assembly->PathRelativeToRoot.Template значение TopLevelAssemblyItem->ParentFolder->GetPath()
```

<a id="sym-860181"></a>

## SCineAssemblyAssetTreeView::ExpandTreeRecursive

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyAssetTreeView.cpp, строка 1338 · function

```
void SCineAssemblyAssetTreeView::ExpandTreeRecursive(const TSharedPtr<FCineAssemblyFolderItem> & FolderItem) const
```

AST · строки 1338–1346

```
1340 Вызывает TreeView->SetItemExpansion(FolderItem, true)
1342 Перебор — for (const TSharedPtr<FCineAssemblyFolderItem>& ChildFolder : FolderItem->GetChildFolders())
1344   Вызывает ExpandTreeRecursive(ChildFolder)
```

<a id="sym-860182"></a>

## SCineAssemblyAssetTreeView::OnTreeRowDragDetected

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyAssetTreeView.cpp, строка 1348 · function

```
FReply SCineAssemblyAssetTreeView::OnTreeRowDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 1348–1386

```
1350 Если (bIsReadOnly)
1352   Возвращает FReply::Unhandled()
1355 Если (MouseEvent.IsMouseButtonDown(EKeys::LeftMouseButton))
1357   Объявляет — TArray<TSharedPtr<ICineAssemblyTreeItem>> SelectedItems = TreeView->GetSelectedItems();
1358   Если (SelectedItems.Num() == 1)
1360     Объявляет — TSharedPtr<ICineAssemblyTreeItem> SelectedTreeItem = SelectedItems[0];
1362     Если (!SelectedTreeItem->CanDrag())
1364       Возвращает FReply::Handled()
1367     Объявляет — TSharedRef<FCineAssemblyTreeDragDrop> Operation = FCineAssemblyTreeDragDrop::New(SelectedTreeItem);
1370     Вызывает Operation->OnDropNotHandled.BindLambda([this, SelectedTreeItem]() { SelectedTreeItem->ParentFolder->Children.Add(SelectedTreeItem); SelectedTreeItem->ParentFolder->Children.Sort(UE::CineAssemblyTools::Private::SortTreeItems); TreeView->RequestTreeRefresh(); })
1378     Вызывает SelectedTreeItem->ParentFolder->Children.Remove(SelectedTreeItem)
1379     Вызывает TreeView->RequestTreeRefresh()
1381     Возвращает FReply::Handled().BeginDragDrop(Operation)
1385 Возвращает FReply::Unhandled()
```

<a id="sym-860183"></a>

## SCineAssemblyAssetTreeView::OnTreeRowDragDetected::__anon6ac62b590902

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyAssetTreeView.cpp, строка 1371 · function

```
SCineAssemblyAssetTreeView::OnTreeRowDragDetected::__anon6ac62b590902()
```

Лямбда AST · строки 1371–1376

```
1370 Захват лямбды — [this, SelectedTreeItem]
1372 Вызывает SelectedTreeItem->ParentFolder->Children.Add(SelectedTreeItem)
1373 Вызывает SelectedTreeItem->ParentFolder->Children.Sort(UE::CineAssemblyTools::Private::SortTreeItems)
1375 Вызывает TreeView->RequestTreeRefresh()
```

<a id="sym-860184"></a>

## SCineAssemblyAssetTreeView::OnTreeRowAcceptDrop

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyAssetTreeView.cpp, строка 1388 · function

```
FReply SCineAssemblyAssetTreeView::OnTreeRowAcceptDrop(const FDragDropEvent & InDragDropEvent,EItemDropZone InDropZone,TSharedPtr<ICineAssemblyTreeItem> InItem)
```

AST · строки 1388–1448

```
1390 Объявляет — using namespace UE::CineAssemblyTools::Private;
1392 Если (bIsReadOnly)
1394   Возвращает FReply::Unhandled()
1398 Объявляет — TSharedPtr<FCineAssemblyFolderItem> TargetFolder = InItem->AsFolder();
1399 Если (!TargetFolder)
1401   Возвращает FReply::Unhandled()
1404 Объявляет — TSharedPtr<FCineAssemblyTreeDragDrop> Operation = InDragDropEvent.GetOperationAs<FCineAssemblyTreeDragDrop>();
1405 Если (Operation.IsValid() && Operation->TreeItem.IsValid())
1407   Объявляет — TSharedPtr<ICineAssemblyTreeItem> DroppedItem = Operation->TreeItem;
1410   Если (DroppedItem == InItem)
1412     Возвращает FReply::Unhandled()
1414   Иначе
1414     Если (DroppedItem->AsFolder() && ContainsRecursive(DroppedItem->AsFolder(), InItem))
1416       Возвращает FReply::Unhandled()
1420   Объявляет — const FString DroppedItemPath = TargetFolder->GetPath() / DroppedItem->GetName();
1421   Если (DroppedItem->AsFolder())
1423     Если (Algo::AnyOf(TargetFolder->GetChildFolders(), [DroppedItemPath](const TSharedPtr<FCineAssemblyFolderItem>& FolderPtr) { return FolderPtr && FolderPtr->GetPath() == DroppedItemPath; }))
1425       Возвращает FReply::Unhandled()
1429   Вызывает DroppedItem->SetPath(DroppedItemPath)
1430   Записывает в DroppedItem->ParentFolder значение TargetFolder
1432   Вызывает TargetFolder->Children.Add(DroppedItem)
1434   Если (TSharedPtr<FCineAssemblyFolderItem> DroppedFolder = DroppedItem->AsFolder())
1436     Вызывает SetChildrenPathRecursive(DroppedFolder, DroppedFolder->GetPath())
1439   Вызывает TargetFolder->Children.Sort(SortTreeItems)
1441   Вызывает UpdateFolderList()
1443   Вызывает ExpandTreeRecursive(TargetFolder)
1444   Вызывает TreeView->RequestTreeRefresh()
1447 Возвращает FReply::Handled()
```

<a id="sym-860185"></a>

## SCineAssemblyAssetTreeView::OnTreeRowAcceptDrop::__anon6ac62b590a02

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyAssetTreeView.cpp, строка 1423 · function

```
SCineAssemblyAssetTreeView::OnTreeRowAcceptDrop::__anon6ac62b590a02(const TSharedPtr<FCineAssemblyFolderItem>& FolderPtr)
```

Лямбда AST · строки 1423–1423

```
1423 Захват лямбды — [DroppedItemPath]
1423 Возвращает FolderPtr && FolderPtr->GetPath() == DroppedItemPath
```

<a id="sym-860186"></a>

## FCineAssemblyTreeDragDrop::New

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyAssetTreeView.cpp, строка 1450 · function

```
TSharedRef<FCineAssemblyTreeDragDrop> FCineAssemblyTreeDragDrop::New(const TSharedPtr<ICineAssemblyTreeItem> & InItem)
```

AST · строки 1450–1458

```
1452 Объявляет — TSharedRef<FCineAssemblyTreeDragDrop> DragDropOp = MakeShared<FCineAssemblyTreeDragDrop>();
1453 Записывает в DragDropOp->TreeItem значение InItem
1454 Записывает в DragDropOp->MouseCursor значение EMouseCursor::GrabHandClosed
1455 Вызывает DragDropOp->Construct()
1457 Возвращает DragDropOp
```

<a id="sym-860187"></a>

## FCineAssemblyTreeDragDrop::GetDefaultDecorator

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyAssetTreeView.cpp, строка 1460 · function

```
TSharedPtr<SWidget> FCineAssemblyTreeDragDrop::GetDefaultDecorator() const
```

AST · строки 1460–1483

```
1462 Возвращает SNew(SBorder) .Padding(8.0f) .BorderImage(FCineAssemblyToolsStyle::Get().GetBrush("ProductionWizard.PanelBackground")) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(0.0f, 0.0f, 8.0f, 0.0f) [ SNew(SImage).Image(FCineAssemblyToolsStyle::Get().GetBrush("Icons.Sequencer")) ] + SHorizontalBox::Slot() .FillWidth(1.0f) .VAlign(VAlign_Center) [ SNew(STextBlock).Text(TreeItem->GetDisplayName()) ] ]
```

<a id="sym-860188"></a>

## FCineAssemblyTreeDragDrop::OnDragged

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyAssetTreeView.cpp, строка 1485 · function

```
void FCineAssemblyTreeDragDrop::OnDragged(const class FDragDropEvent & DragDropEvent)
```

AST · строки 1485–1491

```
1487 Если (CursorDecoratorWindow.IsValid())
1489   Вызывает CursorDecoratorWindow->MoveWindowTo(DragDropEvent.GetScreenSpacePosition() - (CursorDecoratorWindow->GetSizeInScreen() * FVector2f(0.0f, 0.5f)))
```

<a id="sym-860189"></a>

## FCineAssemblyTreeDragDrop::OnDrop

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyAssetTreeView.cpp, строка 1493 · function

```
void FCineAssemblyTreeDragDrop::OnDrop(bool bDropWasHandled,const FPointerEvent & MouseEvent)
```

AST · строки 1493–1499

```
1495 Если (!bDropWasHandled)
1497   Вызывает OnDropNotHandled.ExecuteIfBound()
```

<a id="sym-860190"></a>

## FCineAssemblyTreeDragDrop::DRAG_DROP_OPERATOR_TYPE

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyAssetTreeView.h, строка 25 · prototype

```
FCineAssemblyTreeDragDrop::DRAG_DROP_OPERATOR_TYPE(FCineAssemblyTreeDragDrop,FDragDropOperation)
```

[Одноимённые определения макроса](macros.md#macro-470)

<a id="sym-860191"></a>

## FCineAssemblyTreeDragDrop::New

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyAssetTreeView.h, строка 29 · prototype

```
TSharedRef<FCineAssemblyTreeDragDrop> FCineAssemblyTreeDragDrop::New(const TSharedPtr<ICineAssemblyTreeItem> & InItem)
```

[Разбор связанной реализации](symbols-0861.md#sym-860186)

<a id="sym-860192"></a>

## FCineAssemblyTreeDragDrop::OnDrop

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyAssetTreeView.h, строка 32 · prototype

```
void FCineAssemblyTreeDragDrop::OnDrop(bool bDropWasHandled,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0861.md#sym-860189)

Комментарий исходника

```
Begin FDragDropOperation overrides
```

<a id="sym-860193"></a>

## FCineAssemblyTreeDragDrop::OnDragged

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyAssetTreeView.h, строка 33 · prototype

```
void FCineAssemblyTreeDragDrop::OnDragged(const class FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-0861.md#sym-860188)

<a id="sym-860194"></a>

## FCineAssemblyTreeDragDrop::GetDefaultDecorator

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyAssetTreeView.h, строка 34 · prototype

```
TSharedPtr<SWidget> FCineAssemblyTreeDragDrop::GetDefaultDecorator() const
```

[Разбор связанной реализации](symbols-0861.md#sym-860187)

<a id="sym-860195"></a>

## SCineAssemblyAssetTreeView::SCineAssemblyAssetTreeView

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyAssetTreeView.h, строка 50 · prototype

```
SCineAssemblyAssetTreeView::SCineAssemblyAssetTreeView()
```

Явное объявление · строки 50–50

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-860196"></a>

## SCineAssemblyAssetTreeView::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyAssetTreeView.h, строка 52 · function

```
SCineAssemblyAssetTreeView::SLATE_BEGIN_ARGS(SCineAssemblyAssetTreeView)
```

AST · строки 52–57

```
53 Инициализирует — : _SelectionMode(ESelectionMode::Type::Single) , _ShouldEvaluateTokens(false) , _IsReadOnly(false) , _DisplayHintText(false)
57 Пустое тело функции.
```

<a id="sym-860197"></a>

## SCineAssemblyAssetTreeView::SLATE_ARGUMENT

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyAssetTreeView.h, строка 60 · prototype

```
SCineAssemblyAssetTreeView::SLATE_ARGUMENT(ESelectionMode::Type,SelectionMode)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
Sets the selection mode for this tree view. Ignored when IsReadOnly is true (selection is forced off).
```

<a id="sym-860198"></a>

## SCineAssemblyAssetTreeView::AddFolder

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyAssetTreeView.h, строка 79 · prototype

```
void SCineAssemblyAssetTreeView::AddFolder()
```

[Разбор связанной реализации](symbols-0861.md#sym-860156)

Комментарий исходника

```
Adds a new child folder under the currently selected folder (or the root if nothing is selected)
```

<a id="sym-860199"></a>

## SCineAssemblyAssetTreeView::Reinitialize

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyAssetTreeView.h, строка 82 · prototype

```
void SCineAssemblyAssetTreeView::Reinitialize()
```

[Разбор связанной реализации](symbols-0861.md#sym-860155)

Комментарий исходника

```
Rebuilds the content tree from the current assembly state and refreshes the tree view
```

<a id="sym-860200"></a>

## SCineAssemblyAssetTreeView::InitializeContentTree

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyAssetTreeView.h, строка 86 · prototype

```
void SCineAssemblyAssetTreeView::InitializeContentTree(UCineAssembly * Assembly,TSharedPtr<FCineAssemblyFolderItem> & ContentRoot,TSharedPtr<FSubAssemblyItem> & TopLevelAssembly)
```

[Разбор связанной реализации](symbols-0861.md#sym-860151)

Комментарий исходника

```
Build the content tree for the input Assembly, including its SubAssemblies and default folders
```

<a id="sym-860201"></a>

## SCineAssemblyAssetTreeView::AddSubAssemblySectionsToTree

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyAssetTreeView.h, строка 89 · prototype

```
void SCineAssemblyAssetTreeView::AddSubAssemblySectionsToTree(UCineAssembly * Assembly,TSharedPtr<FCineAssemblyFolderItem> & ContentRoot)
```

[Разбор связанной реализации](symbols-0861.md#sym-860152)

Комментарий исходника

```
Add SubAssemblySection items to the tree from the Assembly's MovieScene
```

<a id="sym-860202"></a>

## SCineAssemblyAssetTreeView::AddSubAssembliesToTree

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyAssetTreeView.h, строка 92 · prototype

```
void SCineAssemblyAssetTreeView::AddSubAssembliesToTree(UCineAssembly * Assembly,TSharedPtr<FCineAssemblyFolderItem> & ContentRoot)
```

[Разбор связанной реализации](symbols-0861.md#sym-860153)

Комментарий исходника

```
Add SubAssembly items to the tree from the Assembly's SubAssembly list
```

<a id="sym-860203"></a>

## SCineAssemblyAssetTreeView::AddAssociatedAssetsToTree

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyAssetTreeView.h, строка 95 · prototype

```
void SCineAssemblyAssetTreeView::AddAssociatedAssetsToTree(UCineAssembly * Assembly,TSharedPtr<FCineAssemblyFolderItem> & ContentRoot)
```

[Разбор связанной реализации](symbols-0861.md#sym-860154)

Комментарий исходника

```
Add associated asset items to the tree from the Assembly's AssociatedAssets list
```

<a id="sym-860204"></a>

## SCineAssemblyAssetTreeView::OnGenerateTreeRow

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyAssetTreeView.h, строка 98 · prototype

```
TSharedRef<ITableRow> SCineAssemblyAssetTreeView::OnGenerateTreeRow(TSharedPtr<ICineAssemblyTreeItem> TreeItem,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0861.md#sym-860157)

Комментарий исходника

```
Generates the row widget for an entry in the tree view
```

<a id="sym-860205"></a>

## SCineAssemblyAssetTreeView::OnGetChildren

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyAssetTreeView.h, строка 101 · prototype

```
void SCineAssemblyAssetTreeView::OnGetChildren(TSharedPtr<ICineAssemblyTreeItem> TreeItem,TArray<TSharedPtr<ICineAssemblyTreeItem>> & OutNodes)
```

[Разбор связанной реализации](symbols-0861.md#sym-860163)

Комментарий исходника

```
Gets the children of the input tree view item to build additional tree rows
```

<a id="sym-860206"></a>

## SCineAssemblyAssetTreeView::OnTreeItemsRebuilt

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyAssetTreeView.h, строка 104 · prototype

```
void SCineAssemblyAssetTreeView::OnTreeItemsRebuilt()
```

[Разбор связанной реализации](symbols-0861.md#sym-860164)

Комментарий исходника

```
Callback when the content tree view rebuilds itself, used to make the textbox in the most recently added row editable
```

<a id="sym-860207"></a>

## SCineAssemblyAssetTreeView::GetTreeItemDisplayName

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyAssetTreeView.h, строка 107 · prototype

```
FText SCineAssemblyAssetTreeView::GetTreeItemDisplayName(TSharedPtr<ICineAssemblyTreeItem> TreeItem) const
```

[Разбор связанной реализации](symbols-0861.md#sym-860165)

Комментарий исходника

```
Callback to get the display name of the input tree item
```

<a id="sym-860208"></a>

## SCineAssemblyAssetTreeView::GetTreeItemLabelText

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyAssetTreeView.h, строка 110 · prototype

```
FText SCineAssemblyAssetTreeView::GetTreeItemLabelText(TSharedPtr<ICineAssemblyTreeItem> TreeItem) const
```

[Разбор связанной реализации](symbols-0861.md#sym-860166)

Комментарий исходника

```
Callback to get the semantic label of the input tree item
```

<a id="sym-860209"></a>

## SCineAssemblyAssetTreeView::GetTreeItemTooltipText

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyAssetTreeView.h, строка 113 · prototype

```
FText SCineAssemblyAssetTreeView::GetTreeItemTooltipText(TSharedPtr<ICineAssemblyTreeItem> TreeItem) const
```

[Разбор связанной реализации](symbols-0861.md#sym-860167)

Комментарий исходника

```
Callback to get the tooltip text of the input tree item
```

<a id="sym-860210"></a>

## SCineAssemblyAssetTreeView::OnTreeItemTextCommitted

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyAssetTreeView.h, строка 116 · prototype

```
void SCineAssemblyAssetTreeView::OnTreeItemTextCommitted(const FText & InText,ETextCommit::Type InCommitType,TSharedPtr<ICineAssemblyTreeItem> TreeItem)
```

[Разбор связанной реализации](symbols-0861.md#sym-860168)

Комментарий исходника

```
Renames the tree item, and updates the paths of all of its children
```

<a id="sym-860211"></a>

## SCineAssemblyAssetTreeView::OnValidateTreeItemName

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyAssetTreeView.h, строка 119 · prototype

```
bool SCineAssemblyAssetTreeView::OnValidateTreeItemName(const FText & InText,FText & OutErrorMessage,TSharedPtr<ICineAssemblyTreeItem> TreeItem)
```

[Разбор связанной реализации](symbols-0861.md#sym-860169)

Комментарий исходника

```
Validates a tree item's name, checking for empty names, invalid characters, and duplicate folder names
```

<a id="sym-860212"></a>

## SCineAssemblyAssetTreeView::OnTreeItemTextResolved

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyAssetTreeView.h, строка 122 · prototype

```
void SCineAssemblyAssetTreeView::OnTreeItemTextResolved(const FText & InText,TSharedPtr<ICineAssemblyTreeItem> TreeItem)
```

[Разбор связанной реализации](symbols-0861.md#sym-860171)

Комментарий исходника

```
Callback when naming tokens in a tree item's text are evaluated, used to update the assembly's resolved name
```

<a id="sym-860213"></a>

## SCineAssemblyAssetTreeView::OnTreeViewDoubleClick

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyAssetTreeView.h, строка 125 · prototype

```
void SCineAssemblyAssetTreeView::OnTreeViewDoubleClick(TSharedPtr<ICineAssemblyTreeItem> TreeItem)
```

[Разбор связанной реализации](symbols-0861.md#sym-860172)

Комментарий исходника

```
Handles double clicks on the tree view to rename the item
```

<a id="sym-860214"></a>

## SCineAssemblyAssetTreeView::OnTreeViewKeyDown

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyAssetTreeView.h, строка 128 · prototype

```
FReply SCineAssemblyAssetTreeView::OnTreeViewKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0861.md#sym-860173)

Комментарий исходника

```
Handles key presses on the tree view
```

<a id="sym-860215"></a>

## SCineAssemblyAssetTreeView::MakeContentTreeContextMenu

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyAssetTreeView.h, строка 131 · prototype

```
TSharedPtr<SWidget> SCineAssemblyAssetTreeView::MakeContentTreeContextMenu()
```

[Разбор связанной реализации](symbols-0861.md#sym-860174)

Комментарий исходника

```
Create the context menu when the content tree view is right-clicked
```

<a id="sym-860216"></a>

## SCineAssemblyAssetTreeView::DeleteTreeItem

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyAssetTreeView.h, строка 134 · prototype

```
void SCineAssemblyAssetTreeView::DeleteTreeItem(TSharedPtr<ICineAssemblyTreeItem> TreeItem)
```

[Разбор связанной реализации](symbols-0861.md#sym-860178)

Комментарий исходника

```
Remove the input item and its children from the tree view
```

<a id="sym-860217"></a>

## SCineAssemblyAssetTreeView::DeleteFolderItem

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyAssetTreeView.h, строка 137 · prototype

```
void SCineAssemblyAssetTreeView::DeleteFolderItem(const TSharedPtr<FCineAssemblyFolderItem> & FolderItem)
```

[Разбор связанной реализации](symbols-0861.md#sym-860179)

Комментарий исходника

```
Removes a folder and all of its children from the tree view
```

<a id="sym-860218"></a>

## SCineAssemblyAssetTreeView::UpdateFolderList

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyAssetTreeView.h, строка 140 · prototype

```
void SCineAssemblyAssetTreeView::UpdateFolderList()
```

[Разбор связанной реализации](symbols-0861.md#sym-860180)

Комментарий исходника

```
Update the list of folders to create from the current set in the tree view
```

<a id="sym-860219"></a>

## SCineAssemblyAssetTreeView::ExpandTreeRecursive

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyAssetTreeView.h, строка 143 · prototype

```
void SCineAssemblyAssetTreeView::ExpandTreeRecursive(const TSharedPtr<FCineAssemblyFolderItem> & FolderItem) const
```

[Разбор связанной реализации](symbols-0861.md#sym-860181)

Комментарий исходника

```
Recursively expands every folder in the tree view
```

<a id="sym-860220"></a>

## SCineAssemblyAssetTreeView::MakeTemplateAssetPicker

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyAssetTreeView.h, строка 146 · prototype

```
TSharedRef<SWidget> SCineAssemblyAssetTreeView::MakeTemplateAssetPicker(TSharedPtr<FAssociatedAssetItem> AssetItem)
```

[Разбор связанной реализации](symbols-0861.md#sym-860159)

Комментарий исходника

```
Creates the inline template asset picker widget for an Associated Asset row. Returns SNullWidget if AssetItem is null or its AssetClass can't be resolved.
```

<a id="sym-860221"></a>

## SCineAssemblyAssetTreeView::GetTemplateAssetObjectPath

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyAssetTreeView.h, строка 149 · prototype

```
FString SCineAssemblyAssetTreeView::GetTemplateAssetObjectPath(TSharedPtr<FAssociatedAssetItem> AssetItem) const
```

[Разбор связанной реализации](symbols-0861.md#sym-860160)

Комментарий исходника

```
Returns the current TemplateAsset path string for the row's descriptor (or empty if the descriptor is missing).
```

<a id="sym-860222"></a>

## SCineAssemblyAssetTreeView::OnTemplateAssetChanged

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyAssetTreeView.h, строка 152 · prototype

```
void SCineAssemblyAssetTreeView::OnTemplateAssetChanged(const FAssetData & AssetData,TSharedPtr<FAssociatedAssetItem> AssetItem)
```

[Разбор связанной реализации](symbols-0861.md#sym-860161)

Комментарий исходника

```
Updates the row's descriptor TemplateAsset to the picker's new selection.
```

<a id="sym-860223"></a>

## SCineAssemblyAssetTreeView::MakeMetadataLinkButton

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyAssetTreeView.h, строка 155 · prototype

```
TSharedRef<SWidget> SCineAssemblyAssetTreeView::MakeMetadataLinkButton(TSharedPtr<ICineAssemblyTreeItem> TreeItem)
```

[Разбор связанной реализации](symbols-0861.md#sym-860162)

Комментарий исходника

```
Creates the metadata link widget for associated asset and SubAssembly section items (returns SNullWidget read-only trees)
```

<a id="sym-860224"></a>

## SCineAssemblyAssetTreeView::OnTreeRowDragDetected

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyAssetTreeView.h, строка 158 · prototype

```
FReply SCineAssemblyAssetTreeView::OnTreeRowDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0861.md#sym-860182)

Комментарий исходника

```
Begins a drag and drop event to drag an item out of the content tree view
```

<a id="sym-860225"></a>

## SCineAssemblyAssetTreeView::OnTreeRowAcceptDrop

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyAssetTreeView.h, строка 161 · prototype

```
FReply SCineAssemblyAssetTreeView::OnTreeRowAcceptDrop(const FDragDropEvent & InDragDropEvent,EItemDropZone InDropZone,TSharedPtr<ICineAssemblyTreeItem> InItem)
```

[Разбор связанной реализации](symbols-0861.md#sym-860184)

Комментарий исходника

```
Callback when an item is dropped onto a folder in the content tree view to add it to the children of that row
```

<a id="sym-860226"></a>

## SCineAssemblyConfigPanel::Construct

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyConfigPanel.cpp, строка 14 · function

```
void SCineAssemblyConfigPanel::Construct(const FArguments & InArgs,UCineAssembly * InAssembly)
```

AST · строки 14–117

```
16 Записывает в CineAssemblyToConfigure значение InAssembly
18 Записывает в TabSwitcher значение SNew(SWidgetSwitcher) + SWidgetSwitcher::Slot() [MakeDetailsWidget()] + SWidgetSwitcher::Slot() [MakeHierarchyWidget()] + SWidgetSwitcher::Slot() [MakeNotesWidget()]
28 Если (InArgs._HideSubAssemblies)
30   Вызывает DetailsView->SetIsCustomRowVisibleDelegate(FIsCustomRowVisible::CreateSP(this, &SCineAssemblyConfigPanel::IsCustomRowVisible))
31   Вызывает DetailsView->SetObject(CineAssemblyToConfigure, true)
34 Записывает в NamingTokenContext значение TStrongObjectPtr<UCineAssemblyNamingTokensContext>(NewObject<UCineAssemblyNamingTokensContext>())
35 Записывает в NamingTokenContext->Assembly значение InAssembly
37 Вызывает FilterArgs.AdditionalNamespacesToInclude.Add(UCineAssemblyNamingTokens::TokenNamespace)
39 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(SSegmentedControl<int32>) .Value(0) .OnValueChanged_Lambda([Switcher = TabSwitcher](int32 NewValue) { Switcher->SetActiveWidgetIndex(NewValue); }) + SSegmentedControl<int32>::Slot(0) .Text(LOCTEXT("DetailsTab", "Details")) .Icon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Details").GetIcon()) + SSegmentedControl<int32>::Slot(1) .Text(LOCTEXT("HierarchyTab", "Hierarchy")) .Icon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.FolderClosed").GetIcon()) + SSegmentedControl<int32>::Slot(2) .Text(LOCTEXT("NotesTab", "Notes")) .Icon(FSlateIcon(FCineAssemblyToolsStyle::StyleName, "Icons.Notes").GetIcon()) ] + SVerticalBox::Slot() .FillHeight(1.0f) .HAlign(HAlign_Fill) [ TabSwitcher.ToSharedRef() ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SBorder) .BorderImage(FCineAssemblyToolsStyle::Get().GetBrush("ProductionWizard.PanelBackground")) .Padding(16.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(0.0f, 0.0f, 8.0f, 0.0f) [ SNew(STextBlock).Text(LOCTEXT("AssemblyNameField", "Assembly Name")) ] + SHorizontalBox::Slot() .FillWidth(1.0f) .VAlign(VAlign_Center) [ SAssignNew(AssemblyNameTextBox, SNamingTokensEditableTextBox) .Contexts({ NamingTokenContext.Get() }) .FilterArgs(FilterArgs) .EvaluationFrequency(1.0f) .ShowUnsetTokenWarning(true) .OnValidateTokenizedText(this, &SCineAssemblyConfigPanel::ValidateAssemblyName) .OnValidateResolvedText(this, &SCineAssemblyConfigPanel::ValidateAssemblyName) .Text_Lambda([&Assembly = CineAssemblyToConfigure]() -> FText { return FText::FromString(Assembly->AssemblyName.Template); }) .OnTextCommitted_Lambda([&Assembly = CineAssemblyToConfigure](const FText& InText, ETextCommit::Type InCommitType) { Assembly->AssemblyName.Template = InText.ToString(); }) .OnTokenizedTextEvaluated_Lambda([&Assembly = CineAssemblyToConfigure](const FText& InText) { Assembly->AssemblyName.Resolved = InText; }) ] ] ] ]
```

<a id="sym-860227"></a>

## SCineAssemblyConfigPanel::Construct::__anon0138cb740102

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyConfigPanel.cpp, строка 49 · function

```
SCineAssemblyConfigPanel::Construct::__anon0138cb740102(int32 NewValue)
```

Лямбда AST · строки 49–51

```
48 Захват лямбды — [Switcher = TabSwitcher]
50 Вызывает Switcher->SetActiveWidgetIndex(NewValue)
```

<a id="sym-860228"></a>

## SCineAssemblyConfigPanel::Construct::__anon0138cb740202

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyConfigPanel.cpp, строка 102 · function

```
FText SCineAssemblyConfigPanel::Construct::__anon0138cb740202()
```

Лямбда AST · строки 102–104

```
101 Захват лямбды — [&Assembly = CineAssemblyToConfigure]
103 Возвращает FText::FromString(Assembly->AssemblyName.Template)
```

<a id="sym-860229"></a>

## SCineAssemblyConfigPanel::Construct::__anon0138cb740302

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyConfigPanel.cpp, строка 106 · function

```
SCineAssemblyConfigPanel::Construct::__anon0138cb740302(const FText& InText, ETextCommit::Type InCommitType)
```

Лямбда AST · строки 106–108

```
105 Захват лямбды — [&Assembly = CineAssemblyToConfigure]
107 Записывает в Assembly->AssemblyName.Template значение InText.ToString()
```

<a id="sym-860230"></a>

## SCineAssemblyConfigPanel::Construct::__anon0138cb740402

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyConfigPanel.cpp, строка 110 · function

```
SCineAssemblyConfigPanel::Construct::__anon0138cb740402(const FText& InText)
```

Лямбда AST · строки 110–112

```
109 Захват лямбды — [&Assembly = CineAssemblyToConfigure]
111 Записывает в Assembly->AssemblyName.Resolved значение InText
```

<a id="sym-860231"></a>

## SCineAssemblyConfigPanel::ValidateAssemblyName

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyConfigPanel.cpp, строка 119 · function

```
bool SCineAssemblyConfigPanel::ValidateAssemblyName(const FText & InText,FText & OutErrorMessage) const
```

AST с фрагментами · строки 119–143

```
123 Объявляет — FString InvalidCharacters = INVALID_OBJECTNAME_CHARACTERS INVALID_LONGPACKAGE_CHARACTERS;
126 Записывает в InvalidCharacters значение InvalidCharacters.Replace(TEXT("{}"), TEXT(""))
127 Записывает в InvalidCharacters значение InvalidCharacters.Replace(TEXT(":"), TEXT(""))
129 Объявляет — const FString PotentialName = InText.ToString();
131 Если (!FName::IsValidXName(PotentialName, InvalidCharacters, &OutErrorMessage))
133   Возвращает false
136 Если (PotentialName.Contains(TEXT("{assembly}")) || PotentialName.Contains(TEXT("{cat:assembly}")))
138   Записывает в OutErrorMessage значение LOCTEXT("RecursiveAssemblyTokenError", "The {assembly} token cannot be used in an assembly name because it is self-referential.")
139   Возвращает false
142 Возвращает true
```

<a id="sym-860232"></a>

## SCineAssemblyConfigPanel::Refresh

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyConfigPanel.cpp, строка 145 · function

```
void SCineAssemblyConfigPanel::Refresh()
```

AST · строки 145–154

```
147 Вызывает AssemblyNameTextBox->EvaluateNamingTokens()
150 Вызывает DetailsView->ForceRefresh()
153 Вызывает TreeView->Reinitialize()
```

<a id="sym-860233"></a>

## SCineAssemblyConfigPanel::MakeDetailsWidget

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyConfigPanel.cpp, строка 156 · function

```
TSharedRef<SWidget> SCineAssemblyConfigPanel::MakeDetailsWidget()
```

AST · строки 156–239

```
158 Объявляет — FPropertyEditorModule& PropertyEditor = FModuleManager::Get().LoadModuleChecked<FPropertyEditorModule>(TEXT("PropertyEditor"));
160 Объявляет — FDetailsViewArgs DetailsViewArgs;
161 Записывает в DetailsViewArgs.bAllowSearch значение false
162 Записывает в DetailsViewArgs.bHideSelectionTip значение true
164 Записывает в DetailsView значение PropertyEditor.CreateDetailView(DetailsViewArgs)
165 Вызывает DetailsView->SetObject(CineAssemblyToConfigure, true)
167 Возвращает SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(SBorder) .BorderImage(FCineAssemblyToolsStyle::Get().GetBrush("Borders.RecessedNoBorder")) .Padding(16.0f) [ SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(0.0f, 0.0f, 0.0f, 16.0f) .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(0.0f, 0.0f, 8.0f, 0.0f) [ SNew(SImage) .Image(this, &SCineAssemblyConfigPanel::GetSchemaThumbnail) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) [ SNew(SVerticalBox) + SVerticalBox::Slot() [ SNew(STextBlock) .Text_Lambda([this]() { const UCineAssemblySchema* Schema = CineAssemblyToConfigure->GetSchema(); return Schema ? FText::FromString(Schema->SchemaName) : LOCTEXT("NoSchemaName", "No Schema"); }) ] + SVerticalBox::Slot() [ SNew(STextBlock) .Text(LOCTEXT("SchemClassName", "Cine Assembly Schema")) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) ] ] ] + SVerticalBox::Slot() .AutoHeight() [ SNew(STextBlock) .AutoWrapText(true) .Text_Lambda([this]() { if (const UCineAssemblySchema* Schema = CineAssemblyToConfigure->GetSchema()) { return !Schema->Description.IsEmpty() ? FText::FromString(Schema->Description) : LOCTEXT("EmptyDescription", "No description"); } return LOCTEXT("SchemaInstructions", "Choose a schema to use as the base for configuring your Cine Assembly, or proceed with no schema."); }) ] ] ] + SVerticalBox::Slot() .FillContentHeight(1.0f) [ DetailsView.ToSharedRef() ]
```

<a id="sym-860234"></a>

## SCineAssemblyConfigPanel::MakeDetailsWidget::__anon0138cb740502

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyConfigPanel.cpp, строка 202 · function

```
SCineAssemblyConfigPanel::MakeDetailsWidget::__anon0138cb740502()
```

Лямбда AST · строки 202–205

```
201 Захват лямбды — [this]
203 Объявляет — const UCineAssemblySchema* Schema = CineAssemblyToConfigure->GetSchema();
204 Возвращает Schema ? FText::FromString(Schema->SchemaName) : LOCTEXT("NoSchemaName", "No Schema")
```

<a id="sym-860235"></a>

## SCineAssemblyConfigPanel::MakeDetailsWidget::__anon0138cb740602

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyConfigPanel.cpp, строка 223 · function

```
SCineAssemblyConfigPanel::MakeDetailsWidget::__anon0138cb740602()
```

Лямбда AST · строки 223–229

```
222 Захват лямбды — [this]
224 Если (const UCineAssemblySchema* Schema = CineAssemblyToConfigure->GetSchema())
226   Возвращает !Schema->Description.IsEmpty() ? FText::FromString(Schema->Description) : LOCTEXT("EmptyDescription", "No description")
228 Возвращает LOCTEXT("SchemaInstructions", "Choose a schema to use as the base for configuring your Cine Assembly, or proceed with no schema.")
```

<a id="sym-860236"></a>

## SCineAssemblyConfigPanel::IsCustomRowVisible

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyConfigPanel.cpp, строка 241 · function

```
bool SCineAssemblyConfigPanel::IsCustomRowVisible(FName RowName,FName ParentName)
```

AST · строки 241–248

```
243 Если (ParentName == TEXT("ManagedAssets"))
245   Возвращает false
247 Возвращает true
```

<a id="sym-860237"></a>

## SCineAssemblyConfigPanel::GetSchemaThumbnail

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyConfigPanel.cpp, строка 250 · function

```
const FSlateBrush * SCineAssemblyConfigPanel::GetSchemaThumbnail() const
```

AST · строки 250–268

```
252 Если (const UCineAssemblySchema* Schema = CineAssemblyToConfigure->GetSchema())
255   Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::LoadModuleChecked<FAssetToolsModule>(TEXT("AssetTools"));
256   Объявляет — TSharedPtr<IAssetTypeActions> AssetTypeActions = AssetToolsModule.Get().GetAssetTypeActionsForClass(UCineAssemblySchema::StaticClass()).Pin();
258   Если (AssetTypeActions)
260     Объявляет — const FAssetData AssetData = FAssetData(Schema);
261     Объявляет — const FName AssetClassName = AssetData.AssetClassPath.GetAssetName();
263     Возвращает AssetTypeActions->GetThumbnailBrush(AssetData, AssetClassName)
267 Возвращает FCineAssemblyToolsStyle::Get().GetBrush("ClassThumbnail.CineAssemblySchema")
```

<a id="sym-860238"></a>

## SCineAssemblyConfigPanel::MakeHierarchyWidget

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyConfigPanel.cpp, строка 270 · function

```
TSharedRef<SWidget> SCineAssemblyConfigPanel::MakeHierarchyWidget()
```

AST · строки 270–298

```
272 Записывает в TreeView значение SNew(SCineAssemblyAssetTreeView, CineAssemblyToConfigure) .IsReadOnly(true) .SelectionMode(ESelectionMode::Single) .DisplayHintText(true) .ShouldEvaluateTokens(true)
278 Возвращает SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(16.0f) .AutoHeight() [ SNew(STextBlock) .Text(LOCTEXT("HierarchyInstructions", "The following content will be created when this assembly is finalized.")) .AutoWrapText(true) ] + SVerticalBox::Slot() [ SNew(SBorder) .BorderImage(FCineAssemblyToolsStyle::Get().GetBrush("ProductionWizard.RecessedBackground")) .Padding(8.0f) [ TreeView.ToSharedRef() ] ]
```

<a id="sym-860239"></a>

## SCineAssemblyConfigPanel::MakeNotesWidget

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyConfigPanel.cpp, строка 300 · function

```
TSharedRef<SWidget> SCineAssemblyConfigPanel::MakeNotesWidget()
```

AST · строки 300–332

```
302 Возвращает SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(16.0f) .AutoHeight() [ SNew(STextBlock) .Text(LOCTEXT("NoteInstructions", "The following notes will be saved with the assembly. This can also be edited later.")) .AutoWrapText(true) ] + SVerticalBox::Slot() [ SNew(SBorder) .BorderImage(FCineAssemblyToolsStyle::Get().GetBrush("Borders.Background")) .Padding(16.0f) [ SNew(SMultiLineEditableText) .HintText(LOCTEXT("NoteHintText", "Assembly Notes")) .Text_Lambda([this]() { return FText::FromString(CineAssemblyToConfigure->AssemblyNote); }) .OnTextCommitted_Lambda([this](const FText& InText, ETextCommit::Type InCommitType) { CineAssemblyToConfigure->Modify(); CineAssemblyToConfigure->AssemblyNote = InText.ToString(); }) ] ]
```

<a id="sym-860240"></a>

## SCineAssemblyConfigPanel::MakeNotesWidget::__anon0138cb740702

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyConfigPanel.cpp, строка 322 · function

```
SCineAssemblyConfigPanel::MakeNotesWidget::__anon0138cb740702()
```

Лямбда AST · строки 322–324

```
321 Захват лямбды — [this]
323 Возвращает FText::FromString(CineAssemblyToConfigure->AssemblyNote)
```

<a id="sym-860241"></a>

## SCineAssemblyConfigPanel::MakeNotesWidget::__anon0138cb740802

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyConfigPanel.cpp, строка 326 · function

```
SCineAssemblyConfigPanel::MakeNotesWidget::__anon0138cb740802(const FText& InText, ETextCommit::Type InCommitType)
```

Лямбда AST · строки 326–329

```
325 Захват лямбды — [this]
327 Вызывает CineAssemblyToConfigure->Modify()
328 Записывает в CineAssemblyToConfigure->AssemblyNote значение InText.ToString()
```

<a id="sym-860242"></a>

## SCineAssemblyConfigPanel::SCineAssemblyConfigPanel

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyConfigPanel.h, строка 22 · prototype

```
SCineAssemblyConfigPanel::SCineAssemblyConfigPanel()
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-860243"></a>

## SCineAssemblyConfigPanel::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyConfigPanel.h, строка 24 · function

```
SCineAssemblyConfigPanel::SLATE_BEGIN_ARGS(SCineAssemblyConfigPanel)
```

AST · строки 24–26

```
25 Инициализирует — : _HideSubAssemblies(false)
26 Пустое тело функции.
```

<a id="sym-860244"></a>

## SCineAssemblyConfigPanel::SLATE_ARGUMENT

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyConfigPanel.h, строка 29 · prototype

```
SCineAssemblyConfigPanel::SLATE_ARGUMENT(bool,HideSubAssemblies)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
If set to true, the SubAssemblies section in the details view will be hidden
```

<a id="sym-860245"></a>

## SCineAssemblyConfigPanel::Refresh

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyConfigPanel.h, строка 36 · prototype

```
void SCineAssemblyConfigPanel::Refresh()
```

[Разбор связанной реализации](symbols-0861.md#sym-860232)

Комментарий исходника

```
Refreshes the details view and hierarchy tree view
```

<a id="sym-860246"></a>

## SCineAssemblyConfigPanel::MakeDetailsWidget

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyConfigPanel.h, строка 40 · prototype

```
TSharedRef<SWidget> SCineAssemblyConfigPanel::MakeDetailsWidget()
```

[Разбор связанной реализации](symbols-0861.md#sym-860233)

Комментарий исходника

```
Creates the widget to display for the Overview tab
```

<a id="sym-860247"></a>

## SCineAssemblyConfigPanel::MakeHierarchyWidget

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyConfigPanel.h, строка 43 · prototype

```
TSharedRef<SWidget> SCineAssemblyConfigPanel::MakeHierarchyWidget()
```

[Разбор связанной реализации](symbols-0861.md#sym-860238)

Комментарий исходника

```
Creates the widget to display for the Hierarchy tab
```

<a id="sym-860248"></a>

## SCineAssemblyConfigPanel::MakeNotesWidget

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyConfigPanel.h, строка 46 · prototype

```
TSharedRef<SWidget> SCineAssemblyConfigPanel::MakeNotesWidget()
```

[Разбор связанной реализации](symbols-0861.md#sym-860239)

Комментарий исходника

```
Creates the widget to display for the Notes tab
```

<a id="sym-860249"></a>

## SCineAssemblyConfigPanel::ValidateAssemblyName

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyConfigPanel.h, строка 49 · prototype

```
bool SCineAssemblyConfigPanel::ValidateAssemblyName(const FText & InText,FText & OutErrorMessage) const
```

[Разбор связанной реализации](symbols-0861.md#sym-860231)

Комментарий исходника

```
Validates the user input text for the assembly name
```

<a id="sym-860250"></a>

## SCineAssemblyConfigPanel::IsCustomRowVisible

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyConfigPanel.h, строка 52 · prototype

```
bool SCineAssemblyConfigPanel::IsCustomRowVisible(FName RowName,FName ParentName)
```

[Разбор связанной реализации](symbols-0861.md#sym-860236)

Комментарий исходника

```
Filter used by the Details View to determine which custom rows to show
```

<a id="sym-860251"></a>

## SCineAssemblyConfigPanel::GetSchemaThumbnail

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyConfigPanel.h, строка 55 · prototype

```
const FSlateBrush * SCineAssemblyConfigPanel::GetSchemaThumbnail() const
```

[Разбор связанной реализации](symbols-0861.md#sym-860237)

Комментарий исходника

```
Get the thumbnail brush for the selected schema
```

<a id="sym-860252"></a>

## SCineAssemblyConfigWindow::Construct

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyConfigWindow.cpp, строка 28 · function

```
void SCineAssemblyConfigWindow::Construct(const FArguments & InArgs,const FString & InCreateAssetPath)
```

AST · строки 28–109

```
30 Записывает в CreateAssetPath значение InCreateAssetPath
33 Записывает в CineAssemblyToConfigure значение TStrongObjectPtr<UCineAssembly>(NewObject<UCineAssembly>(GetTransientPackage(), NAME_None, RF_Transient))
34 Вызывает CineAssemblyToConfigure->Initialize()
37 Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::GetModuleChecked<FAssetToolsModule>("AssetTools");
38 Объявляет — const TOptional<FString> DefaultAssemblyName = AssetToolsModule.Get().GetDefaultAssetNameForClass(UCineAssembly::StaticClass());
40 Записывает в CineAssemblyToConfigure->AssemblyName.Template значение DefaultAssemblyName.Get(TEXT("NewCineAssembly"))
42 Если (UMovieSceneMetaData* MetaDataToConfigure = CineAssemblyToConfigure->FindOrAddMetaData<UMovieSceneMetaData>())
45   Вызывает MetaDataToConfigure->SetCreated(FDateTime::UtcNow())
46   Вызывает MetaDataToConfigure->SetAuthor(FApp::GetSessionOwner())
49 Объявляет — UWorld* CurrentWorld = GEditor->GetEditorWorldContext().World();
50 Записывает в CineAssemblyToConfigure->Level значение FSoftObjectPath(CurrentWorld)
52 Объявляет — const UProductionSettings* const ProductionSettings = GetDefault<UProductionSettings>();
53 Объявляет — TOptional<const FCinematicProduction> ActiveProduction = ProductionSettings->GetActiveProduction();
55 Если (ActiveProduction.IsSet())
57   Записывает в CineAssemblyToConfigure->Production значение ActiveProduction.GetValue().ProductionID
58   Записывает в CineAssemblyToConfigure->ProductionName значение ActiveProduction.GetValue().ProductionName
61 Объявляет — const FVector2D DefaultWindowSize = FVector2D(1400, 750);
63 Вызывает SWindow::Construct(SWindow::FArguments() .Title(LOCTEXT("WindowTitleCreateNew", "Create Cine Assembly")) .SizingRule(ESizingRule::UserSized) .ClientSize(DefaultWindowSize) .SupportsMaximize(false) .SupportsMinimize(false) [ SNew(SBorder) .BorderImage(FCineAssemblyToolsStyle::Get().GetBrush("ProductionWizard.PanelBackground")) [ SNew(SVerticalBox) + SVerticalBox::Slot() [ SNew(SSplitter) .Orientation(Orient_Horizontal) .PhysicalSplitterHandleSize(2.0f) + SSplitter::Slot() .Value(0.7f) [ MakeSchemaPanel() ] + SSplitter::Slot() .Value(0.3f) [ SAssignNew(ConfigPanel, SCineAssemblyConfigPanel, CineAssemblyToConfigure.Get()) ] ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SSeparator) .Orientation(Orient_Horizontal) .Thickness(2.0f) ] + SVerticalBox::Slot() .AutoHeight() [ MakeButtonsPanel() ] ] ])
```

<a id="sym-860253"></a>

## SCineAssemblyConfigWindow::~SCineAssemblyConfigWindow

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyConfigWindow.cpp, строка 111 · function

```
SCineAssemblyConfigWindow::~SCineAssemblyConfigWindow()
```

AST · строки 111–128

```
114 Если (UContentBrowserSettings* ContentBrowserSettings = GetMutableDefault<UContentBrowserSettings>())
116   Объявляет — const bool bShowEngineContent = ContentBrowserSettings->GetDisplayEngineFolder();
117   Объявляет — const bool bShowPluginContent = ContentBrowserSettings->GetDisplayPluginFolders();
119   Если (GConfig)
121     Вызывает GConfig->SetBool(TEXT("NewCineAssemblyUI"), TEXT("bShowEngineContent"), bShowEngineContent, GEditorPerProjectIni)
122     Вызывает GConfig->SetBool(TEXT("NewCineAssemblyUI"), TEXT("bShowPluginContent"), bShowPluginContent, GEditorPerProjectIni)
125   Вызывает ContentBrowserSettings->SetDisplayEngineFolder(bShowEngineContentCached)
126   Вызывает ContentBrowserSettings->SetDisplayPluginFolders(bShowPluginContentCached)
```

<a id="sym-860254"></a>

## SCineAssemblyConfigWindow::MakeSchemaPanel

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyConfigWindow.cpp, строка 130 · function

```
TSharedRef<SWidget> SCineAssemblyConfigWindow::MakeSchemaPanel()
```

AST · строки 130–207

```
132 Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::Get().LoadModuleChecked<FContentBrowserModule>("ContentBrowser");
135 Объявляет — FAssetPickerConfig Config;
136 Вызывает Config.Filter.ClassPaths.Add(UCineAssemblySchema::StaticClass()->GetClassPathName())
137 Записывает в Config.SelectionMode значение ESelectionMode::Single
138 Записывает в Config.InitialAssetViewType значение EAssetViewType::Tile
139 Записывает в Config.bFocusSearchBoxWhenOpened значение false
140 Записывает в Config.bShowBottomToolbar значение false
141 Записывает в Config.bAllowDragging значение false
142 Записывает в Config.bAllowRename значение false
143 Записывает в Config.bCanShowClasses значение false
144 Записывает в Config.bCanShowFolders значение false
145 Записывает в Config.bForceShowEngineContent значение false
146 Записывает в Config.bForceShowPluginContent значение false
147 Записывает в Config.bAddFilterUI значение false
148 Записывает в Config.bShowPathInColumnView значение true
149 Записывает в Config.OnAssetSelected значение FOnAssetSelected::CreateSP(this, &SCineAssemblyConfigWindow::OnSchemaSelected)
151 Объявляет — const FString PackageName = IPluginManager::Get().FindPlugin(UE_PLUGIN_NAME)->GetMountedAssetPath();
152 Объявляет — const FString NoSchemaName = TEXT("NoSchema");
153 Объявляет — const FString PackagePath = PackageName / NoSchemaName;
155 Объявляет — FAssetData NoSchemaAssetData = FAssetData(*PackagePath, *PackageName, *NoSchemaName, FTopLevelAssetPath());
158 Записывает в Config.OnGetCustomSourceAssets значение FOnGetCustomSourceAssets::CreateLambda([NoSchemaAssetData](const FARFilter& Filter, TArray<FAssetData>& OutAssets) { OutAssets.Add(NoSchemaAssetData); })
163 Записывает в Config.OnShouldFilterAsset значение FOnShouldFilterAsset::CreateLambda([NoSchemaAssetData](const FAssetData& AssetData) -> bool { const FName IsHiddenPropertyName = GET_MEMBER_NAME_CHECKED(UCineAssemblySchema, bIsHidden); bool bIsSchemaHidden = false; AssetData.GetTagValue(IsHiddenPropertyName, bIsSchemaHidden); // Filter out any schemas that should be hidden return (AssetData == NoSchemaAssetData) ? false : bIsSchemaHidden; })
174 Записывает в Config.InitialAssetSelection значение NoSchemaAssetData
177 Записывает в Config.OnIsAssetValidForCustomToolTip значение FOnIsAssetValidForCustomToolTip::CreateLambda([NoSchemaAssetData](FAssetData& AssetData) { return (AssetData == NoSchemaAssetData) ? true : false; })
182 Записывает в Config.OnGetCustomAssetToolTip значение FOnGetCustomAssetToolTip::CreateLambda([](FAssetData& AssetData) -> TSharedRef<SToolTip> { return SNew(SToolTip).Text(LOCTEXT("NoSchemaToolTip", "Create a new assembly with no schema")); })
188 Объявляет — UContentBrowserSettings* ContentBrowserSettings = GetMutableDefault<UContentBrowserSettings>();
190 Объявляет — bool bShowEngineContent = true;
191 Объявляет — bool bShowPluginContent = true;
192 Вызывает GConfig->GetBool(TEXT("NewCineAssemblyUI"), TEXT("bShowEngineContent"), bShowEngineContent, GEditorPerProjectIni)
193 Вызывает GConfig->GetBool(TEXT("NewCineAssemblyUI"), TEXT("bShowPluginContent"), bShowPluginContent, GEditorPerProjectIni)
195 Записывает в bShowEngineContentCached значение ContentBrowserSettings->GetDisplayEngineFolder()
196 Записывает в bShowPluginContentCached значение ContentBrowserSettings->GetDisplayPluginFolders()
198 Вызывает ContentBrowserSettings->SetDisplayEngineFolder(bShowEngineContent)
199 Вызывает ContentBrowserSettings->SetDisplayPluginFolders(bShowPluginContent)
201 Возвращает SNew(SBorder) .BorderImage(FCineAssemblyToolsStyle::Get().GetBrush("ProductionWizard.PanelBackground")) .Padding(16.0f) [ ContentBrowserModule.Get().CreateAssetPicker(Config) ]
```

<a id="sym-860255"></a>

## SCineAssemblyConfigWindow::MakeSchemaPanel::__anona790acdc0102

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyConfigWindow.cpp, строка 159 · function

```
SCineAssemblyConfigWindow::MakeSchemaPanel::__anona790acdc0102(const FARFilter& Filter, TArray<FAssetData>& OutAssets)
```

Лямбда AST · строки 159–161

```
158 Захват лямбды — [NoSchemaAssetData]
160 Вызывает OutAssets.Add(NoSchemaAssetData)
```

<a id="sym-860256"></a>

## SCineAssemblyConfigWindow::MakeSchemaPanel::__anona790acdc0202

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyConfigWindow.cpp, строка 164 · function

```
bool SCineAssemblyConfigWindow::MakeSchemaPanel::__anona790acdc0202(const FAssetData& AssetData)
```

Лямбда AST · строки 164–172

```
163 Захват лямбды — [NoSchemaAssetData]
165 Объявляет — const FName IsHiddenPropertyName = GET_MEMBER_NAME_CHECKED(UCineAssemblySchema, bIsHidden);
167 Объявляет — bool bIsSchemaHidden = false;
168 Вызывает AssetData.GetTagValue(IsHiddenPropertyName, bIsSchemaHidden)
171 Возвращает (AssetData == NoSchemaAssetData) ? false : bIsSchemaHidden
```

<a id="sym-860257"></a>

## SCineAssemblyConfigWindow::MakeSchemaPanel::__anona790acdc0302

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyConfigWindow.cpp, строка 178 · function

```
SCineAssemblyConfigWindow::MakeSchemaPanel::__anona790acdc0302(FAssetData& AssetData)
```

Лямбда AST · строки 178–180

```
177 Захват лямбды — [NoSchemaAssetData]
179 Возвращает (AssetData == NoSchemaAssetData) ? true : false
```

<a id="sym-860258"></a>

## SCineAssemblyConfigWindow::MakeSchemaPanel::__anona790acdc0402

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyConfigWindow.cpp, строка 183 · function

```
TSharedRef<SToolTip> SCineAssemblyConfigWindow::MakeSchemaPanel::__anona790acdc0402(FAssetData& AssetData)
```

Лямбда AST · строки 183–185

```
182 Захват лямбды — []
184 Возвращает SNew(SToolTip).Text(LOCTEXT("NoSchemaToolTip", "Create a new assembly with no schema"))
```

<a id="sym-860259"></a>

## SCineAssemblyConfigWindow::OnSchemaSelected

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyConfigWindow.cpp, строка 209 · function

```
void SCineAssemblyConfigWindow::OnSchemaSelected(const FAssetData & AssetData)
```

AST · строки 209–238

```
211 Объявляет — const FString NoSchemaName = TEXT("NoSchema");
212 Если (AssetData.AssetName == NoSchemaName)
214   Вызывает CineAssemblyToConfigure->ChangeSchema(nullptr)
215   Вызывает CineAssemblyToConfigure->Initialize()
218   Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::GetModuleChecked<FAssetToolsModule>("AssetTools");
219   Объявляет — const TOptional<FString> DefaultAssemblyName = AssetToolsModule.Get().GetDefaultAssetNameForClass(UCineAssembly::StaticClass());
221   Записывает в CineAssemblyToConfigure->AssemblyName.Template значение DefaultAssemblyName.Get(TEXT("NewCineAssembly"))
223   Вызывает ConfigPanel->Refresh()
225 Иначе
225   Если (UCineAssemblySchema* CineAssemblySchema = Cast<UCineAssemblySchema>(AssetData.GetAsset()))
227     Вызывает CineAssemblyToConfigure->InitializeFromSchema(CineAssemblySchema)
230     Если (!CineAssemblySchema->bOverrideDefaultLevel)
232       Объявляет — UWorld* CurrentWorld = GEditor->GetEditorWorldContext().World();
233       Записывает в CineAssemblyToConfigure->Level значение FSoftObjectPath(CurrentWorld)
236     Вызывает ConfigPanel->Refresh()
```

<a id="sym-860260"></a>

## SCineAssemblyConfigWindow::ValidateAssetName

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyConfigWindow.cpp, строка 240 · function

```
bool SCineAssemblyConfigWindow::ValidateAssetName(FText & OutErrorMessage) const
```

AST · строки 240–249

```
242 Если (CineAssemblyToConfigure.IsValid() && CineAssemblyToConfigure.Get()->AssemblyName.Resolved.ToString().Contains(TEXT("/")))
244   Записывает в OutErrorMessage значение LOCTEXT("InvalidAssemblyNameErrorMessage", "Assembly names cannot contain '/'")
245   Возвращает false
247 Объявляет — const FString AssemblyPackageName = UCineAssemblyFactory::MakeAssemblyPackageName(CineAssemblyToConfigure.Get(), CreateAssetPath);
248 Возвращает AssetViewUtils::IsValidPackageForCooking(AssemblyPackageName, OutErrorMessage)
```

<a id="sym-860261"></a>

## SCineAssemblyConfigWindow::ValidateAssetName

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyConfigWindow.cpp, строка 251 · function

```
bool SCineAssemblyConfigWindow::ValidateAssetName() const
```

AST · строки 251–255

```
253 Объявляет — FText OutErrorMessage;
254 Возвращает ValidateAssetName(OutErrorMessage)
```

<a id="sym-860262"></a>

## SCineAssemblyConfigWindow::MakeButtonsPanel

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyConfigWindow.cpp, строка 257 · function

```
TSharedRef<SWidget> SCineAssemblyConfigWindow::MakeButtonsPanel()
```

AST · строки 257–295

```
259 Возвращает SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("Brushes.Panel")) .Padding(16.0f) .HAlign(HAlign_Right) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(0.0f, 0.0f, 8.0f, 0.0f) [ SNew(SButton) .Text(this, &SCineAssemblyConfigWindow::GetCreateButtonText) .ButtonStyle(FAppStyle::Get(), "PrimaryButton") .HAlign(HAlign_Center) .OnClicked(this, &SCineAssemblyConfigWindow::OnCreateAssetClicked) .IsEnabled_Raw(this, &SCineAssemblyConfigWindow::ValidateAssetName) .ToolTipText_Lambda([this]() -> FText { FText OutErrorMessage; return !ValidateAssetName(OutErrorMessage) ? OutErrorMessage : FText(); }) ] + SHorizontalBox::Slot() .MinWidth(118.0f) .MaxWidth(118.0f) .VAlign(VAlign_Center) [ SNew(SButton) .Text(LOCTEXT("CancelButton", "Cancel")) .HAlign(HAlign_Center) .OnClicked(this, &SCineAssemblyConfigWindow::OnCancelClicked) ] ]
```

<a id="sym-860263"></a>

## SCineAssemblyConfigWindow::MakeButtonsPanel::__anona790acdc0502

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyConfigWindow.cpp, строка 278 · function

```
FText SCineAssemblyConfigWindow::MakeButtonsPanel::__anona790acdc0502()
```

Лямбда AST · строки 278–281

```
277 Захват лямбды — [this]
279 Объявляет — FText OutErrorMessage;
280 Возвращает !ValidateAssetName(OutErrorMessage) ? OutErrorMessage : FText()
```

<a id="sym-860264"></a>

## SCineAssemblyConfigWindow::GetCreateButtonText

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyConfigWindow.cpp, строка 297 · function

```
FText SCineAssemblyConfigWindow::GetCreateButtonText() const
```

AST · строки 297–307

```
299 Если (const UCineAssemblySchema* Schema = CineAssemblyToConfigure->GetSchema())
301   Если (!Schema->SchemaName.IsEmpty())
303     Возвращает FText::Format(LOCTEXT("CreateAssetButtonWithSchema", "Create {0}"), FText::FromString(Schema->SchemaName))
306 Возвращает LOCTEXT("CreateAssetButton", "Create Assembly")
```

<a id="sym-860265"></a>

## SCineAssemblyConfigWindow::OnCreateAssetClicked

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyConfigWindow.cpp, строка 309 · function

```
FReply SCineAssemblyConfigWindow::OnCreateAssetClicked()
```

AST · строки 309–319

```
311 Если (ValidateAssetName())
313   Вызывает UCineAssemblyFactory::CreateConfiguredAssembly(CineAssemblyToConfigure.Get(), CreateAssetPath)
314   Вызывает UCineAssemblyFactory::DuplicateSubsequences(CineAssemblyToConfigure.Get())
315   Вызывает UCineAssemblyFactory::DuplicateAssociatedAssets(CineAssemblyToConfigure.Get())
316   Вызывает RequestDestroyWindow()
318 Возвращает FReply::Handled()
```

<a id="sym-860266"></a>

## SCineAssemblyConfigWindow::OnCancelClicked

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyConfigWindow.cpp, строка 321 · function

```
FReply SCineAssemblyConfigWindow::OnCancelClicked()
```

AST · строки 321–325

```
323 Вызывает RequestDestroyWindow()
324 Возвращает FReply::Handled()
```

<a id="sym-860267"></a>

## SCineAssemblyConfigWindow::SCineAssemblyConfigWindow

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyConfigWindow.h, строка 18 · prototype

```
SCineAssemblyConfigWindow::SCineAssemblyConfigWindow()
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-860268"></a>

## SCineAssemblyConfigWindow::~SCineAssemblyConfigWindow

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyConfigWindow.h, строка 19 · prototype

```
SCineAssemblyConfigWindow::~SCineAssemblyConfigWindow()
```

[Разбор связанной реализации](symbols-0861.md#sym-860253)

<a id="sym-860269"></a>

## SCineAssemblyConfigWindow::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyConfigWindow.h, строка 21 · function

```
SCineAssemblyConfigWindow::SLATE_BEGIN_ARGS(SCineAssemblyConfigWindow)
```

AST · строки 21–21

```
21 Пустое тело функции.
```

<a id="sym-860270"></a>

## SCineAssemblyConfigWindow::SLATE_END_ARGS

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyConfigWindow.h, строка 22 · prototype

```
SCineAssemblyConfigWindow::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-860271"></a>

## SCineAssemblyConfigWindow::MakeSchemaPanel

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyConfigWindow.h, строка 28 · prototype

```
TSharedRef<SWidget> SCineAssemblyConfigWindow::MakeSchemaPanel()
```

[Разбор связанной реализации](symbols-0861.md#sym-860254)

Комментарий исходника

```
Creates the panel that displays the available Cine Assembly Schemas
```

<a id="sym-860272"></a>

## SCineAssemblyConfigWindow::MakeButtonsPanel

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyConfigWindow.h, строка 31 · prototype

```
TSharedRef<SWidget> SCineAssemblyConfigWindow::MakeButtonsPanel()
```

[Разбор связанной реализации](symbols-0861.md#sym-860262)

Комментарий исходника

```
Creates the buttons on the bottom of the window
```

<a id="sym-860273"></a>

## SCineAssemblyConfigWindow::GetCreateButtonText

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyConfigWindow.h, строка 34 · prototype

```
FText SCineAssemblyConfigWindow::GetCreateButtonText() const
```

[Разбор связанной реализации](symbols-0861.md#sym-860264)

Комментарий исходника

```
Returns the text to display on the Create Asset button, based on the selected schema
```

<a id="sym-860274"></a>

## SCineAssemblyConfigWindow::OnCreateAssetClicked

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyConfigWindow.h, строка 37 · prototype

```
FReply SCineAssemblyConfigWindow::OnCreateAssetClicked()
```

[Разбор связанной реализации](symbols-0861.md#sym-860265)

Комментарий исходника

```
Closes the window and indicates that a new asset should be created by the asset factory
```

<a id="sym-860275"></a>

## SCineAssemblyConfigWindow::OnCancelClicked

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyConfigWindow.h, строка 40 · prototype

```
FReply SCineAssemblyConfigWindow::OnCancelClicked()
```

[Разбор связанной реализации](symbols-0861.md#sym-860266)

Комментарий исходника

```
Closes the window and indicates that no assets should be created by the asset factory
```

<a id="sym-860276"></a>

## SCineAssemblyConfigWindow::OnSchemaSelected

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyConfigWindow.h, строка 43 · prototype

```
void SCineAssemblyConfigWindow::OnSchemaSelected(const FAssetData & AssetData)
```

[Разбор связанной реализации](symbols-0861.md#sym-860259)

Комментарий исходника

```
Updates the UI and CineAssembly properties based on the selected schema
```

<a id="sym-860277"></a>

## SCineAssemblyConfigWindow::ValidateAssetName

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyConfigWindow.h, строка 46 · prototype

```
bool SCineAssemblyConfigWindow::ValidateAssetName(FText & OutErrorMessage) const
```

[Разбор связанной реализации](symbols-0861.md#sym-860260)

Комментарий исходника

```
Validate the asset name is acceptable.
```

<a id="sym-860278"></a>

## SCineAssemblyConfigWindow::ValidateAssetName

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyConfigWindow.h, строка 47 · prototype

```
bool SCineAssemblyConfigWindow::ValidateAssetName() const
```

[Разбор связанной реализации](symbols-0861.md#sym-860261)

<a id="sym-860279"></a>

## SCineAssemblyPropertyEditor::Construct

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyPropertyEditor.cpp, строка 23 · function

```
void SCineAssemblyPropertyEditor::Construct(const FArguments & InArgs,UCineAssembly * InAssembly)
```

AST · строки 23–27

```
25 Записывает в CineAssembly значение InAssembly
26 Операция — ChildSlot[BuildUI()]
```

<a id="sym-860280"></a>

## SCineAssemblyPropertyEditor::Construct

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyPropertyEditor.cpp, строка 29 · function

```
void SCineAssemblyPropertyEditor::Construct(const FArguments & InArgs,FGuid InAssemblyGuid)
```

AST · строки 29–45

```
32 Операция — ChildSlot[BuildUI()]
36 Объявляет — const FAssetRegistryModule& AssetRegistryModule = FModuleManager::GetModuleChecked<FAssetRegistryModule>("AssetRegistry");
37 Если (AssetRegistryModule.Get().IsLoadingAssets())
39   Вызывает AssetRegistryModule.Get().OnFilesLoaded().AddSP(this, &SCineAssemblyPropertyEditor::FindAssembly, InAssemblyGuid)
41 Иначе
43   Вызывает FindAssembly(InAssemblyGuid)
```

<a id="sym-860281"></a>

## SCineAssemblyPropertyEditor::~SCineAssemblyPropertyEditor

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyPropertyEditor.cpp, строка 47 · function

```
SCineAssemblyPropertyEditor::~SCineAssemblyPropertyEditor()
```

AST · строки 47–53

```
49 Если (FAssetRegistryModule* AssetRegistryModule = FModuleManager::GetModulePtr<FAssetRegistryModule>("AssetRegistry"))
51   Вызывает AssetRegistryModule->Get().OnFilesLoaded().RemoveAll(this)
```

<a id="sym-860282"></a>

## SCineAssemblyPropertyEditor::BuildUI

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyPropertyEditor.cpp, строка 55 · function

```
TSharedRef<SWidget> SCineAssemblyPropertyEditor::BuildUI()
```

AST · строки 55–122

```
58 Если (!CineAssembly)
60   Возвращает SNew(SBorder) .BorderImage(FCineAssemblyToolsStyle::Get().GetBrush("Borders.PanelNoBorder")) .Padding(8.0f) [ SNew(STextBlock).Text(LOCTEXT("LoadingAssemblyText", "Loading Cine Assembly...")) ]
68 Объявляет — FPropertyEditorModule& PropertyEditor = FModuleManager::Get().LoadModuleChecked<FPropertyEditorModule>(TEXT("PropertyEditor"));
70 Объявляет — FDetailsViewArgs DetailsViewArgs;
71 Записывает в DetailsViewArgs.bAllowSearch значение false
72 Записывает в DetailsViewArgs.bHideSelectionTip значение true
74 Объявляет — TSharedRef<IDetailsView> DetailsView = PropertyEditor.CreateDetailView(DetailsViewArgs);
75 Вызывает DetailsView->SetIsPropertyVisibleDelegate(FIsPropertyVisible::CreateSP(this, &SCineAssemblyPropertyEditor::IsPropertyVisible))
76 Вызывает DetailsView->SetIsCustomRowVisibleDelegate(FIsCustomRowVisible::CreateSP(this, &SCineAssemblyPropertyEditor::IsCustomRowVisible))
78 Вызывает DetailsView->SetObject(CineAssembly, true)
80 Записывает в TabSwitcher значение SNew(SWidgetSwitcher) + SWidgetSwitcher::Slot() [MakeOverviewWidget()] + SWidgetSwitcher::Slot() [DetailsView]
87 Возвращает SNew(SBorder) .BorderImage(FCineAssemblyToolsStyle::Get().GetBrush("Borders.PanelNoBorder")) .Padding(8.0f) [ SNew(SScrollBox) .Orientation(Orient_Vertical) + SScrollBox::Slot() .AutoSize() .HAlign(HAlign_Center) .Padding(0.0f, 0.0f, 0.0f, 8.0f) [ SNew(SSegmentedControl<int32>) .Value(0) .OnValueChanged_Lambda([Switcher = TabSwitcher](int32 NewValue) { Switcher->SetActiveWidgetIndex(NewValue); }) + SSegmentedControl<int32>::Slot(0) .Text(LOCTEXT("OverviewTab", "Overview")) .Icon(FSlateIcon(FCineAssemblyToolsStyle::StyleName, "Icons.Animation").GetIcon()) + SSegmentedControl<int32>::Slot(1) .Text(LOCTEXT("DetailsTab", "Details")) .Icon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Details").GetIcon()) ] + SScrollBox::Slot() .FillSize(1.0f) .HAlign(HAlign_Fill) [ TabSwitcher.ToSharedRef() ] ]
```

<a id="sym-860283"></a>

## SCineAssemblyPropertyEditor::BuildUI::__anoneaed043a0102

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyPropertyEditor.cpp, строка 102 · function

```
SCineAssemblyPropertyEditor::BuildUI::__anoneaed043a0102(int32 NewValue)
```

Лямбда AST · строки 102–104

```
101 Захват лямбды — [Switcher = TabSwitcher]
103 Вызывает Switcher->SetActiveWidgetIndex(NewValue)
```

<a id="sym-860284"></a>

## SCineAssemblyPropertyEditor::IsPropertyVisible

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyPropertyEditor.cpp, строка 124 · function

```
bool SCineAssemblyPropertyEditor::IsPropertyVisible(const FPropertyAndParent & PropertyAndParent)
```

AST · строки 124–132

```
126 Объявляет — const FName PropertyName = PropertyAndParent.Property.GetFName();
127 Если (PropertyName == GET_MEMBER_NAME_CHECKED(UCineAssembly, InstanceMetadata))
129   Возвращает false
131 Возвращает true
```

<a id="sym-860285"></a>

## SCineAssemblyPropertyEditor::IsCustomRowVisible

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyPropertyEditor.cpp, строка 134 · function

```
bool SCineAssemblyPropertyEditor::IsCustomRowVisible(FName RowName,FName ParentName)
```

AST · строки 134–141

```
136 Если (RowName == GET_MEMBER_NAME_CHECKED(UCineAssembly, SubAssemblyNames))
138   Возвращает false
140 Возвращает true
```

<a id="sym-860286"></a>

## SCineAssemblyPropertyEditor::FindAssembly

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyPropertyEditor.cpp, строка 143 · function

```
void SCineAssemblyPropertyEditor::FindAssembly(FGuid AssemblyID)
```

AST · строки 143–162

```
145 Объявляет — const FAssetRegistryModule& AssetRegistryModule = FModuleManager::GetModuleChecked<FAssetRegistryModule>("AssetRegistry");
148 Объявляет — const TMultiMap<FName, FString> TagValues = { { UCineAssembly::AssemblyGuidPropertyName, AssemblyID.ToString() } };
150 Объявляет — TArray<FAssetData> AssemblyAssets;
151 Вызывает AssetRegistryModule.Get().GetAssetsByTagValues(TagValues, AssemblyAssets)
154 Если (AssemblyAssets.Num() > 0)
156   Записывает в CineAssembly значение Cast<UCineAssembly>(AssemblyAssets[0].GetAsset())
159   Вызывает ChildSlot.DetachWidget()
160   Вызывает ChildSlot.AttachWidget(BuildUI())
```

<a id="sym-860287"></a>

## SCineAssemblyPropertyEditor::GetAssemblyName

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyPropertyEditor.cpp, строка 164 · function

```
FString SCineAssemblyPropertyEditor::GetAssemblyName()
```

AST · строки 164–173

```
166 Если (CineAssembly)
168   Объявляет — FString AssemblyName;
169   Вызывает CineAssembly->GetName(AssemblyName)
170   Возвращает AssemblyName
172 Возвращает TEXT("CineAssembly")
```

<a id="sym-860288"></a>

## SCineAssemblyPropertyEditor::HasRenderedThumbnail

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyPropertyEditor.cpp, строка 175 · function

```
bool SCineAssemblyPropertyEditor::HasRenderedThumbnail()
```

AST · строки 175–189

```
177 Объявляет — const FObjectThumbnail* ObjectThumbnail = nullptr;
178 Если (CineAssembly)
180   Объявляет — const FName FullAssetName = *CineAssembly->GetFullName();
182   Объявляет — FThumbnailMap ThumbnailMap;
183   Вызывает ThumbnailTools::ConditionallyLoadThumbnailsForObjects({ FullAssetName }, ThumbnailMap)
184   Записывает в ObjectThumbnail значение ThumbnailMap.Find(FullAssetName)
187 Объявляет — const bool bHasRenderedThumbnail = ObjectThumbnail && !ObjectThumbnail->IsEmpty();
188 Возвращает bHasRenderedThumbnail
```

<a id="sym-860289"></a>

## SCineAssemblyPropertyEditor::MakeOverviewWidget

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyPropertyEditor.cpp, строка 191 · function

```
TSharedRef<SWidget> SCineAssemblyPropertyEditor::MakeOverviewWidget()
```

AST · строки 191–294

```
193 Объявляет — const UCineAssemblySchema* Schema = CineAssembly->GetSchema();
195 Объявляет — auto GetVisbility = [Schema]() -> EVisibility { return Schema ? EVisibility::Visible : EVisibility::Collapsed; };
200 Объявляет — TSharedRef<FAssetThumbnail> AssetThumbnail = MakeShared<FAssetThumbnail>(CineAssembly, 256, 256, UThumbnailManager::Get().GetSharedThumbnailPool());
201 Объявляет — FAssetThumbnailConfig ThumbnailConfig;
202 Записывает в ThumbnailConfig.AssetTypeColorOverride значение FLinearColor::Transparent
204 Возвращает SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 0.0f, 0.0f, 16.0f) [ SNew(SBorder) .BorderImage(FCineAssemblyToolsStyle::Get().GetBrush("ProductionWizard.RecessedBackground")) .Padding(4.0f) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 8.0f, 0.0f, 8.0f) .HAlign(HAlign_Center) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ AssetThumbnail->MakeThumbnailWidget(ThumbnailConfig) ] + SHorizontalBox::Slot() .Padding(16.0f, 0.0, 0.0, 0.0f) .VAlign(VAlign_Center) .FillContentWidth(1.0f) [ SNew(STextBlock) .Text(LOCTEXT("ThumbnailHintText", "This assembly does not currently have a preview thumbnail. Open this asset in Sequencer and save it to render a preview to display here.")) .AutoWrapText(true) .Visibility_Lambda([this]() { return HasRenderedThumbnail() ? EVisibility::Collapsed : EVisibility::Visible; }) ] ] + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Center) .Padding(0.0f, 0.0f, 0.0f, 4.0f) [ SNew(STextBlock).Text_Lambda([this]() { return FText::FromString(GetAssemblyName()); }) ] + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Center) .Padding(0.0f, 0.0f, 0.0f, 8.0f) [ SNew(STextBlock) .Text_Lambda([Schema]() { return Schema ? FText::FromString(Schema->SchemaName) : LOCTEXT("NoSchemaName", "No Schema"); }) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) ] + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Center) .Padding(0.0f, 0.0f, 0.0f, 8.0f) [ SNew(SLevelSequenceFavoriteRating) .LevelSequence(CineAssembly) ] ] ] + SVerticalBox::Slot() .MinHeight(300.0f) .FillContentHeight(1.0f) [ SNew(SBorder) .BorderImage(FCineAssemblyToolsStyle::Get().GetBrush("Borders.Background")) .Padding(16.0f) [ SNew(SMultiLineEditableText) .HintText(LOCTEXT("NoteHintText", "Assembly Notes")) .Text_Lambda([this]() { return FText::FromString(CineAssembly->AssemblyNote); }) .OnTextCommitted_Lambda([this](const FText& InText, ETextCommit::Type InCommitType) { if (CineAssembly->AssemblyNote != InText.ToString()) { CineAssembly->Modify(); CineAssembly->AssemblyNote = InText.ToString(); } }) ] ]
```

<a id="sym-860290"></a>

## SCineAssemblyPropertyEditor::MakeOverviewWidget::__anoneaed043a0202

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyPropertyEditor.cpp, строка 196 · function

```
EVisibility SCineAssemblyPropertyEditor::MakeOverviewWidget::__anoneaed043a0202()
```

Лямбда AST · строки 196–198

```
195 Захват лямбды — [Schema]
197 Возвращает Schema ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-860291"></a>

## SCineAssemblyPropertyEditor::MakeOverviewWidget::__anoneaed043a0302

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyPropertyEditor.cpp, строка 237 · function

```
SCineAssemblyPropertyEditor::MakeOverviewWidget::__anoneaed043a0302()
```

Лямбда AST · строки 237–237

```
237 Захват лямбды — [this]
237 Возвращает HasRenderedThumbnail() ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-860292"></a>

## SCineAssemblyPropertyEditor::MakeOverviewWidget::__anoneaed043a0402

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyPropertyEditor.cpp, строка 246 · function

```
SCineAssemblyPropertyEditor::MakeOverviewWidget::__anoneaed043a0402()
```

Лямбда AST · строки 246–246

```
246 Захват лямбды — [this]
246 Возвращает FText::FromString(GetAssemblyName())
```

<a id="sym-860293"></a>

## SCineAssemblyPropertyEditor::MakeOverviewWidget::__anoneaed043a0502

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyPropertyEditor.cpp, строка 255 · function

```
SCineAssemblyPropertyEditor::MakeOverviewWidget::__anoneaed043a0502()
```

Лямбда AST · строки 255–255

```
255 Захват лямбды — [Schema]
255 Возвращает Schema ? FText::FromString(Schema->SchemaName) : LOCTEXT("NoSchemaName", "No Schema")
```

<a id="sym-860294"></a>

## SCineAssemblyPropertyEditor::MakeOverviewWidget::__anoneaed043a0602

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyPropertyEditor.cpp, строка 281 · function

```
SCineAssemblyPropertyEditor::MakeOverviewWidget::__anoneaed043a0602()
```

Лямбда AST · строки 281–283

```
280 Захват лямбды — [this]
282 Возвращает FText::FromString(CineAssembly->AssemblyNote)
```

<a id="sym-860295"></a>

## SCineAssemblyPropertyEditor::MakeOverviewWidget::__anoneaed043a0702

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyPropertyEditor.cpp, строка 285 · function

```
SCineAssemblyPropertyEditor::MakeOverviewWidget::__anoneaed043a0702(const FText& InText, ETextCommit::Type InCommitType)
```

Лямбда AST · строки 285–291

```
284 Захват лямбды — [this]
286 Если (CineAssembly->AssemblyNote != InText.ToString())
288   Вызывает CineAssembly->Modify()
289   Записывает в CineAssembly->AssemblyNote значение InText.ToString()
```

<a id="sym-860296"></a>

## SCineAssemblyPropertyEditor::SCineAssemblyPropertyEditor

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyPropertyEditor.h, строка 18 · prototype

```
SCineAssemblyPropertyEditor::SCineAssemblyPropertyEditor()
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-860297"></a>

## SCineAssemblyPropertyEditor::~SCineAssemblyPropertyEditor

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyPropertyEditor.h, строка 19 · prototype

```
SCineAssemblyPropertyEditor::~SCineAssemblyPropertyEditor()
```

[Разбор связанной реализации](symbols-0861.md#sym-860281)

<a id="sym-860298"></a>

## SCineAssemblyPropertyEditor::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyPropertyEditor.h, строка 21 · function

```
SCineAssemblyPropertyEditor::SLATE_BEGIN_ARGS(SCineAssemblyPropertyEditor)
```

AST · строки 21–21

```
21 Пустое тело функции.
```

<a id="sym-860299"></a>

## SCineAssemblyPropertyEditor::SLATE_END_ARGS

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyPropertyEditor.h, строка 22 · prototype

```
SCineAssemblyPropertyEditor::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-860300"></a>

## SCineAssemblyPropertyEditor::Construct

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyPropertyEditor.h, строка 32 · prototype

```
void SCineAssemblyPropertyEditor::Construct(const FArguments & InArgs,FGuid InAssemblyGuid)
```

[Разбор связанной реализации](symbols-0861.md#sym-860280)

Комментарий исходника

```
Widget construction, initialized with the GUID of the assembly to be edited
The widget will search the asset registry to find the assembly asset with the matching GUID,
and then update the widget contents accordingly.
```

<a id="sym-860301"></a>

## SCineAssemblyPropertyEditor::GetAssemblyName

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyPropertyEditor.h, строка 35 · prototype

```
FString SCineAssemblyPropertyEditor::GetAssemblyName()
```

[Разбор связанной реализации](symbols-0861.md#sym-860287)

Комментарий исходника

```
Returns the name of the assembly asset being edited
```

<a id="sym-860302"></a>

## SCineAssemblyPropertyEditor::FindAssembly

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyPropertyEditor.h, строка 38 · prototype

```
void SCineAssemblyPropertyEditor::FindAssembly(FGuid AssemblyID)
```

[Разбор связанной реализации](symbols-0861.md#sym-860286)

Комментарий исходника

```
Searches the asset registry for a Cine Assembly matching the input ID and updates the UI
```

<a id="sym-860303"></a>

## SCineAssemblyPropertyEditor::HasRenderedThumbnail

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyPropertyEditor.h, строка 41 · prototype

```
bool SCineAssemblyPropertyEditor::HasRenderedThumbnail()
```

[Разбор связанной реализации](symbols-0861.md#sym-860288)

Комментарий исходника

```
Returns true if the Assembly asset has a rendered thumbnail (such as from the Sequencer preview)
```

<a id="sym-860304"></a>

## SCineAssemblyPropertyEditor::BuildUI

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyPropertyEditor.h, строка 45 · prototype

```
TSharedRef<SWidget> SCineAssemblyPropertyEditor::BuildUI()
```

[Разбор связанной реализации](symbols-0861.md#sym-860282)

Комментарий исходника

```
Constructs the main UI for the widget
```

<a id="sym-860305"></a>

## SCineAssemblyPropertyEditor::MakeOverviewWidget

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyPropertyEditor.h, строка 48 · prototype

```
TSharedRef<SWidget> SCineAssemblyPropertyEditor::MakeOverviewWidget()
```

[Разбор связанной реализации](symbols-0861.md#sym-860289)

Комментарий исходника

```
Creates the widget to display for the Overview tab
```

<a id="sym-860306"></a>

## SCineAssemblyPropertyEditor::IsPropertyVisible

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyPropertyEditor.h, строка 51 · prototype

```
bool SCineAssemblyPropertyEditor::IsPropertyVisible(const FPropertyAndParent & PropertyAndParent)
```

[Разбор связанной реализации](symbols-0861.md#sym-860284)

Комментарий исходника

```
Filter used by the Details View to determine which properties to show
```

<a id="sym-860307"></a>

## SCineAssemblyPropertyEditor::IsCustomRowVisible

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblyPropertyEditor.h, строка 54 · prototype

```
bool SCineAssemblyPropertyEditor::IsCustomRowVisible(FName RowName,FName ParentName)
```

[Разбор связанной реализации](symbols-0861.md#sym-860285)

Комментарий исходника

```
Filter used by the Details View to determine which custom rows to show
```

<a id="sym-860308"></a>

## SCineAssemblySchemaWindow::Construct

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblySchemaWindow.cpp, строка 62 · function

```
void SCineAssemblySchemaWindow::Construct(const FArguments & InArgs,const FString & InCreateAssetPath)
```

AST · строки 62–73

```
66 Вызывает NewSchemaObject.Reset(NewObject<UCineAssemblySchema>(GetTransientPackage(), NAME_None, RF_Transient))
67 Записывает в SchemaToConfigure значение NewSchemaObject.Get()
68 Записывает в Mode значение ESchemaConfigMode::CreateNew
70 Записывает в CreateAssetPath значение InCreateAssetPath
72 Операция — ChildSlot [ BuildUI() ]
```

<a id="sym-860309"></a>

## SCineAssemblySchemaWindow::Construct

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblySchemaWindow.cpp, строка 75 · function

```
void SCineAssemblySchemaWindow::Construct(const FArguments & InArgs,UCineAssemblySchema * InSchema)
```

AST · строки 75–81

```
77 Записывает в SchemaToConfigure значение InSchema
78 Записывает в Mode значение ESchemaConfigMode::Edit
80 Операция — ChildSlot [ BuildUI() ]
```

<a id="sym-860310"></a>

## SCineAssemblySchemaWindow::Construct

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblySchemaWindow.cpp, строка 83 · function

```
void SCineAssemblySchemaWindow::Construct(const FArguments & InArgs,FGuid InSchemaGuid)
```

AST · строки 83–101

```
85 Записывает в Mode значение ESchemaConfigMode::Edit
88 Операция — ChildSlot [ BuildUI() ]
92 Объявляет — const FAssetRegistryModule& AssetRegistryModule = FModuleManager::GetModuleChecked<FAssetRegistryModule>("AssetRegistry");
93 Если (AssetRegistryModule.Get().IsLoadingAssets())
95   Вызывает AssetRegistryModule.Get().OnFilesLoaded().AddSP(this, &SCineAssemblySchemaWindow::FindSchema, InSchemaGuid)
97 Иначе
99   Вызывает FindSchema(InSchemaGuid)
```

<a id="sym-860311"></a>

## SCineAssemblySchemaWindow::BuildUI

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblySchemaWindow.cpp, строка 103 · function

```
TSharedRef<SWidget> SCineAssemblySchemaWindow::BuildUI()
```

AST · строки 103–182

```
106 Если (!SchemaToConfigure)
108   Возвращает SNew(SBorder) .BorderImage(FCineAssemblyToolsStyle::Get().GetBrush("Borders.PanelNoBorder")) .Padding(8.0f) [ SNew(STextBlock).Text(LOCTEXT("LoadingSchemaText", "Loading Cine Assembly Schema...")) ]
119 Если (!OnAssetsPreDeleteHandle.IsValid())
121   Записывает в OnAssetsPreDeleteHandle значение FEditorDelegates::OnAssetsPreDelete.AddSP(this, &SCineAssemblySchemaWindow::OnAssetsPreDelete)
125 Объявляет — UContentBrowserSettings* ContentBrowserSettings = GetMutableDefault<UContentBrowserSettings>();
127 Объявляет — bool bShowEngineContent = true;
128 Объявляет — bool bShowPluginContent = true;
129 Вызывает GConfig->GetBool(TEXT("NewCineAssemblySchemaUI"), TEXT("bShowEngineContent"), bShowEngineContent, GEditorPerProjectIni)
130 Вызывает GConfig->GetBool(TEXT("NewCineAssemblySchemaUI"), TEXT("bShowPluginContent"), bShowPluginContent, GEditorPerProjectIni)
132 Записывает в bShowEngineContentCached значение ContentBrowserSettings->GetDisplayEngineFolder()
133 Записывает в bShowPluginContentCached значение ContentBrowserSettings->GetDisplayPluginFolders()
135 Вызывает ContentBrowserSettings->SetDisplayEngineFolder(bShowEngineContent)
136 Вызывает ContentBrowserSettings->SetDisplayPluginFolders(bShowPluginContent)
139 Вызывает ValidateTemplateSequence()
142 Вызывает InitializeSequencer()
144 Возвращает SNew(SBorder) .BorderImage(FCineAssemblyToolsStyle::Get().GetBrush("ProductionWizard.PanelBackground")) [ SNew(SVerticalBox) + SVerticalBox::Slot() [ SNew(SSplitter) .Orientation(Orient_Horizontal) .PhysicalSplitterHandleSize(2.0f) + SSplitter::Slot() .Value(0.2f) [ MakeMenuPanel() ] + SSplitter::Slot() .Value(0.8f) [ MakeContentPanel() ] ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SSeparator) .Orientation(Orient_Horizontal) .Thickness(2.0f) ] + SVerticalBox::Slot() .AutoHeight() [ MakeButtonsPanel() ] ]
```

<a id="sym-860312"></a>

## SCineAssemblySchemaWindow::~SCineAssemblySchemaWindow

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblySchemaWindow.cpp, строка 184 · function

```
SCineAssemblySchemaWindow::~SCineAssemblySchemaWindow()
```

AST · строки 184–208

```
186 Вызывает FEditorDelegates::OnAssetsPreDelete.Remove(OnAssetsPreDeleteHandle)
188 Если (FAssetRegistryModule* AssetRegistryModule = FModuleManager::GetModulePtr<FAssetRegistryModule>("AssetRegistry"))
190   Вызывает AssetRegistryModule->Get().OnFilesLoaded().RemoveAll(this)
194 Если (UContentBrowserSettings* ContentBrowserSettings = GetMutableDefault<UContentBrowserSettings>())
196   Объявляет — const bool bShowEngineContent = ContentBrowserSettings->GetDisplayEngineFolder();
197   Объявляет — const bool bShowPluginContent = ContentBrowserSettings->GetDisplayPluginFolders();
199   Если (GConfig)
201     Вызывает GConfig->SetBool(TEXT("NewCineAssemblySchemaUI"), TEXT("bShowEngineContent"), bShowEngineContent, GEditorPerProjectIni)
202     Вызывает GConfig->SetBool(TEXT("NewCineAssemblySchemaUI"), TEXT("bShowPluginContent"), bShowPluginContent, GEditorPerProjectIni)
205   Вызывает ContentBrowserSettings->SetDisplayEngineFolder(bShowEngineContentCached)
206   Вызывает ContentBrowserSettings->SetDisplayPluginFolders(bShowPluginContentCached)
```

<a id="sym-860313"></a>

## SCineAssemblySchemaWindow::InitializeSequencer

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblySchemaWindow.cpp, строка 210 · function

```
void SCineAssemblySchemaWindow::InitializeSequencer()
```

AST · строки 210–242

```
212 Объявляет — TSharedRef<FCineAssemblySchemaSpawnRegister> SpawnRegister = MakeShared<FCineAssemblySchemaSpawnRegister>();
214 Объявляет — FSequencerInitParams SequencerInitParams;
215 Записывает в SequencerInitParams.RootSequence значение SchemaToConfigure->TemplateSequence
216 Записывает в SequencerInitParams.bEditWithinLevelEditor значение false
217 Записывает в SequencerInitParams.SpawnRegister значение SpawnRegister
219 Записывает в SequencerInitParams.ViewParams.UniqueName значение TEXT("CineAssemblySchemaTemplateSequencer")
221 Записывает в SequencerInitParams.ViewParams.ToolbarExtender значение MakeShared<FExtender>()
222 Вызывает SequencerInitParams.ViewParams.ToolbarExtender->AddToolBarExtension("BaseCommands", EExtensionHook::First, nullptr, FToolBarExtensionDelegate::CreateRaw(this, &SCineAssemblySchemaWindow::ExtendSequencerToolbarBaseCommands))
223 Вызывает SequencerInitParams.ViewParams.ToolbarExtender->AddToolBarExtension("Snapping", EExtensionHook::After, nullptr, FToolBarExtensionDelegate::CreateSP(this, &SCineAssemblySchemaWindow::AddSequencerToolbarExtension))
225 Записывает в SequencerInitParams.HostCapabilities.bSupportsAddFromContentBrowser значение true
226 Записывает в SequencerInitParams.HostCapabilities.bSupportsDragAndDrop значение true
227 Записывает в SequencerInitParams.HostCapabilities.bSupportsSidebar значение true
228 Записывает в SequencerInitParams.HostCapabilities.bSupportsSimpleView значение false
230 Записывает в Sequencer значение FModuleManager::LoadModuleChecked<ISequencerModule>("Sequencer").CreateSequencer(SequencerInitParams)
231 Вызывает Sequencer->OnActorAddedToSequencer().AddSP(this, &SCineAssemblySchemaWindow::OnActorAddedToSequencer)
232 Вызывает Sequencer->OnMovieSceneDataChanged().AddSP(this, &SCineAssemblySchemaWindow::OnMovieSceneDataChanged)
235 Если (USequencerSettings* SequencerSettings = Sequencer->GetSequencerSettings())
237   Если (!SequencerSettings->GetAutoSetTrackDefaults())
239     Вызывает SequencerSettings->SetAutoSetTrackDefaults(true)
```

<a id="sym-860314"></a>

## SCineAssemblySchemaWindow::FindSchema

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblySchemaWindow.cpp, строка 244 · function

```
void SCineAssemblySchemaWindow::FindSchema(FGuid SchemaID)
```

AST · строки 244–263

```
246 Объявляет — const FAssetRegistryModule& AssetRegistryModule = FModuleManager::GetModuleChecked<FAssetRegistryModule>("AssetRegistry");
249 Объявляет — const TMultiMap<FName, FString> TagValues = { { UCineAssemblySchema::SchemaGuidPropertyName, SchemaID.ToString() } };
251 Объявляет — TArray<FAssetData> SchemaAssets;
252 Вызывает AssetRegistryModule.Get().GetAssetsByTagValues(TagValues, SchemaAssets)
255 Если (SchemaAssets.Num() > 0)
257   Записывает в SchemaToConfigure значение Cast<UCineAssemblySchema>(SchemaAssets[0].GetAsset())
260   Вызывает ChildSlot.DetachWidget()
261   Вызывает ChildSlot.AttachWidget(BuildUI())
```

<a id="sym-860315"></a>

## SCineAssemblySchemaWindow::GetSchemaName

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblySchemaWindow.cpp, строка 265 · function

```
FString SCineAssemblySchemaWindow::GetSchemaName()
```

AST · строки 265–274

```
267 Если (SchemaToConfigure)
269   Объявляет — FString SchemaName;
270   Вызывает SchemaToConfigure->GetName(SchemaName)
271   Возвращает SchemaName
273 Возвращает TEXT("CineAssemblySchema")
```

<a id="sym-860316"></a>

## SCineAssemblySchemaWindow::OnWindowClosed

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblySchemaWindow.cpp, строка 276 · function

```
void SCineAssemblySchemaWindow::OnWindowClosed(const TSharedRef<SWindow> & InWindow)
```

AST · строки 276–282

```
278 Если (Sequencer)
280   Вызывает Sequencer->Close()
```

<a id="sym-860317"></a>

## SCineAssemblySchemaWindow::OnAssetsPreDelete

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblySchemaWindow.cpp, строка 284 · function

```
void SCineAssemblySchemaWindow::OnAssetsPreDelete(const TArray<UObject * > & AssetsToDelete)
```

AST · строки 284–312

```
287 Если (Mode != ESchemaConfigMode::Edit || !SchemaToConfigure || !AssetsToDelete.Contains(SchemaToConfigure))
289   Завершает вызов без значения
293 Если (Sequencer)
295   Вызывает Sequencer->Close()
296   Вызывает Sequencer.Reset()
299 Вызывает TreeView.Reset()
300 Записывает в SchemaToConfigure значение nullptr
303 Вызывает ChildSlot.DetachWidget()
304 Вызывает ChildSlot.AttachWidget( SNew(SBorder) .BorderImage(FCineAssemblyToolsStyle::Get().GetBrush("Borders.PanelNoBorder")) .Padding(8.0f) [ SNew(STextBlock).Text(LOCTEXT("ClosingSchemaText", "Closing Cine Assembly Schema...")) ] )
```

<a id="sym-860318"></a>

## SCineAssemblySchemaWindow::DoesSchemaExistWithName

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblySchemaWindow.cpp, строка 314 · function

```
bool SCineAssemblySchemaWindow::DoesSchemaExistWithName(const FString & SchemaName) const
```

AST · строки 314–321

```
316 Объявляет — const FAssetRegistryModule& AssetRegistryModule = FModuleManager::GetModuleChecked<FAssetRegistryModule>("AssetRegistry");
317 Объявляет — TArray<FAssetData> SchemaAssets;
318 Вызывает AssetRegistryModule.Get().GetAssetsByClass(UCineAssemblySchema::StaticClass()->GetClassPathName(), SchemaAssets)
320 Возвращает Algo::ContainsBy(SchemaAssets, *SchemaName, &FAssetData::AssetName)
```

<a id="sym-860319"></a>

## SCineAssemblySchemaWindow::ValidateSchemaName

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblySchemaWindow.cpp, строка 323 · function

```
bool SCineAssemblySchemaWindow::ValidateSchemaName(const FText & InText,FText & OutErrorMessage) const
```

AST с фрагментами · строки 323–358

```
325 Если (InText.IsEmpty())
327   Записывает в OutErrorMessage значение LOCTEXT("EmptyNameErrorMessage", "Please provide a name for the schema")
328   Возвращает false
331 Если (!SchemaToConfigure)
333   Возвращает false
336 Объявляет — const FString DesiredPackageName = !CreateAssetPath.IsEmpty() ? CreateAssetPath / InText.ToString() : FPackageName::GetLongPackagePath(SchemaToConfigure->GetPackage()->GetPathName()) / InText.ToString();
340 Если (!AssetViewUtils::IsValidPackageForCooking(DesiredPackageName, OutErrorMessage))
342   Возвращает false
346 Если (SchemaToConfigure->SchemaName == InText.ToString())
348   Возвращает true
351 Если (DoesSchemaExistWithName(InText.ToString()))
353   Записывает в OutErrorMessage значение LOCTEXT("DuplicateNameErrorMessage", "A schema with that name already exists")
354   Возвращает false
357 Возвращает FName::IsValidXName(InText.ToString(), INVALID_OBJECTNAME_CHARACTERS INVALID_LONGPACKAGE_CHARACTERS, &OutErrorMessage)
```

<a id="sym-860320"></a>

## SCineAssemblySchemaWindow::MakeMenuPanel

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblySchemaWindow.cpp, строка 360 · function

```
TSharedRef<SWidget> SCineAssemblySchemaWindow::MakeMenuPanel()
```

AST · строки 360–400

```
362 Возвращает SNew(SBorder) .BorderImage(FCineAssemblyToolsStyle::Get().GetBrush("ProductionWizard.RecessedBackground")) .Padding(8.0f) .VAlign(VAlign_Top) [ SNew(SSegmentedControl<int32>) .Style(&FCineAssemblyToolsStyle::Get().GetWidgetStyle<FSegmentedControlStyle>("PrimarySegmentedControl")) .MaxSegmentsPerLine(1) .Value_Lambda([this]() { return MenuTabSwitcher->GetActiveWidgetIndex(); }) .OnValueChanged_Lambda([this](int32 NewValue) { MenuTabSwitcher->SetActiveWidgetIndex(NewValue); }) + SSegmentedControl<int32>::Slot(0) .Text(LOCTEXT("DetailsTab", "Details")) .Icon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Details").GetIcon()) .HAlign(HAlign_Left) + SSegmentedControl<int32>::Slot(1) .Text(LOCTEXT("MetadataTab", "Metadata")) .Icon(FSlateIcon(FCineAssemblyToolsStyle::StyleName, "Icons.DataAsset").GetIcon()) .HAlign(HAlign_Left) + SSegmentedControl<int32>::Slot(2) .Text(LOCTEXT("TimelineTab", "Timeline Template")) .Icon(FSlateIcon(FCineAssemblyToolsStyle::StyleName, "Icons.Sequencer").GetIcon()) .HAlign(HAlign_Left) .Visibility_Lambda([this]() { return SchemaToConfigure && SchemaToConfigure->bIsDataOnly ? EVisibility::Collapsed : EVisibility::Visible; }) + SSegmentedControl<int32>::Slot(3) .Text(LOCTEXT("HierarchyTab", "Content Hierarchy")) .Icon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.FolderClosed").GetIcon()) .HAlign(HAlign_Left) ]
```

<a id="sym-860321"></a>

## SCineAssemblySchemaWindow::MakeMenuPanel::__anonb44ab8970102

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblySchemaWindow.cpp, строка 371 · function

```
SCineAssemblySchemaWindow::MakeMenuPanel::__anonb44ab8970102()
```

Лямбда AST · строки 371–373

```
370 Захват лямбды — [this]
372 Возвращает MenuTabSwitcher->GetActiveWidgetIndex()
```

<a id="sym-860322"></a>

## SCineAssemblySchemaWindow::MakeMenuPanel::__anonb44ab8970202

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblySchemaWindow.cpp, строка 375 · function

```
SCineAssemblySchemaWindow::MakeMenuPanel::__anonb44ab8970202(int32 NewValue)
```

Лямбда AST · строки 375–377

```
374 Захват лямбды — [this]
376 Вызывает MenuTabSwitcher->SetActiveWidgetIndex(NewValue)
```

<a id="sym-860323"></a>

## SCineAssemblySchemaWindow::MakeMenuPanel::__anonb44ab8970302

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblySchemaWindow.cpp, строка 393 · function

```
SCineAssemblySchemaWindow::MakeMenuPanel::__anonb44ab8970302()
```

Лямбда AST · строки 393–393

```
393 Захват лямбды — [this]
393 Возвращает SchemaToConfigure && SchemaToConfigure->bIsDataOnly ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-860324"></a>

## SCineAssemblySchemaWindow::MakeContentPanel

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblySchemaWindow.cpp, строка 402 · function

```
TSharedRef<SWidget> SCineAssemblySchemaWindow::MakeContentPanel()
```

AST · строки 402–476

```
404 Записывает в MenuTabSwitcher значение SNew(SWidgetSwitcher) + SWidgetSwitcher::Slot() [ MakeDetailsTabContent() ] + SWidgetSwitcher::Slot() [ MakeMetadataTabContent() ] + SWidgetSwitcher::Slot() [ Sequencer->GetSequencerWidget() ] + SWidgetSwitcher::Slot() [ MakeHierarchyTabContent() ]
425 Возвращает SNew(SVerticalBox) + SVerticalBox::Slot() .FillHeight(1.0f) [ MenuTabSwitcher.ToSharedRef() ] +SVerticalBox::Slot() .AutoHeight() [ SNew(SBorder) .BorderImage(FCineAssemblyToolsStyle::Get().GetBrush("ProductionWizard.PanelBackground")) .Padding(16.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(0.8) [ SNullWidget::NullWidget ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(0.0f, 0.0f, 8.0f, 0.0f) [ SNew(STextBlock).Text(LOCTEXT("SchemaNameField", "Schema Name")) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .FillWidth(0.2) [ SNew(SEditableTextBox) .Text_Lambda([this]() -> FText { return SchemaToConfigure ? FText::FromString(SchemaToConfigure->SchemaName) : FText::GetEmpty(); }) .OnVerifyTextChanged(this, &SCineAssemblySchemaWindow::ValidateSchemaName) .OnTextCommitted_Lambda([this](const FText& InText, ETextCommit::Type InCommitType) { if (SchemaToConfigure) { SchemaToConfigure->RenameAsset(InText.ToString()); } }) ] ] ]
```

<a id="sym-860325"></a>

## SCineAssemblySchemaWindow::MakeContentPanel::__anonb44ab8970402

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblySchemaWindow.cpp, строка 462 · function

```
FText SCineAssemblySchemaWindow::MakeContentPanel::__anonb44ab8970402()
```

Лямбда AST · строки 462–464

```
461 Захват лямбды — [this]
463 Возвращает SchemaToConfigure ? FText::FromString(SchemaToConfigure->SchemaName) : FText::GetEmpty()
```

<a id="sym-860326"></a>

## SCineAssemblySchemaWindow::MakeContentPanel::__anonb44ab8970502

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblySchemaWindow.cpp, строка 467 · function

```
SCineAssemblySchemaWindow::MakeContentPanel::__anonb44ab8970502(const FText& InText, ETextCommit::Type InCommitType)
```

Лямбда AST · строки 467–472

```
466 Захват лямбды — [this]
468 Если (SchemaToConfigure)
470   Вызывает SchemaToConfigure->RenameAsset(InText.ToString())
```

<a id="sym-860327"></a>

## SCineAssemblySchemaWindow::MakeButtonsPanel

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblySchemaWindow.cpp, строка 478 · function

```
TSharedRef<SWidget> SCineAssemblySchemaWindow::MakeButtonsPanel()
```

AST · строки 478–527

```
480 Если (Mode == ESchemaConfigMode::CreateNew)
482   Возвращает SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("Brushes.Panel")) .Padding(16.0f) .HAlign(HAlign_Right) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(0.0f, 0.0f, 8.0f, 0.0f) [ SNew(SButton) .Text(LOCTEXT("CreateAssetButton", "Create Schema")) .ButtonStyle(FAppStyle::Get(), "PrimaryButton") .HAlign(HAlign_Center) .OnClicked(this, &SCineAssemblySchemaWindow::OnCreateAssetClicked) .IsEnabled_Lambda([this]() -> bool { FText OutErrorMessage; const FString SchemaPackageName = CreateAssetPath / SchemaToConfigure->SchemaName; return AssetViewUtils::IsValidPackageForCooking(SchemaPackageName, OutErrorMessage); }) .ToolTipText_Lambda([this]() -> FText { FText OutErrorMessage; const FString SchemaPackageName = CreateAssetPath / SchemaToConfigure->SchemaName; return !AssetViewUtils::IsValidPackageForCooking(SchemaPackageName, OutErrorMessage) ? OutErrorMessage : FText(); }) ] + SHorizontalBox::Slot() .MinWidth(118.0f) .MaxWidth(118.0f) .VAlign(VAlign_Center) [ SNew(SButton) .Text(LOCTEXT("CancelButton", "Cancel")) .HAlign(HAlign_Center) .OnClicked(this, &SCineAssemblySchemaWindow::OnCancelClicked) ] ]
526 Возвращает SNullWidget::NullWidget
```

<a id="sym-860328"></a>

## SCineAssemblySchemaWindow::MakeButtonsPanel::__anonb44ab8970602

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblySchemaWindow.cpp, строка 500 · function

```
bool SCineAssemblySchemaWindow::MakeButtonsPanel::__anonb44ab8970602()
```

Лямбда AST · строки 500–504

```
499 Захват лямбды — [this]
501 Объявляет — FText OutErrorMessage;
502 Объявляет — const FString SchemaPackageName = CreateAssetPath / SchemaToConfigure->SchemaName;
503 Возвращает AssetViewUtils::IsValidPackageForCooking(SchemaPackageName, OutErrorMessage)
```

<a id="sym-860329"></a>

## SCineAssemblySchemaWindow::MakeButtonsPanel::__anonb44ab8970702

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblySchemaWindow.cpp, строка 506 · function

```
FText SCineAssemblySchemaWindow::MakeButtonsPanel::__anonb44ab8970702()
```

Лямбда AST · строки 506–510

```
505 Захват лямбды — [this]
507 Объявляет — FText OutErrorMessage;
508 Объявляет — const FString SchemaPackageName = CreateAssetPath / SchemaToConfigure->SchemaName;
509 Возвращает !AssetViewUtils::IsValidPackageForCooking(SchemaPackageName, OutErrorMessage) ? OutErrorMessage : FText()
```

<a id="sym-860330"></a>

## SCineAssemblySchemaWindow::MakeDetailsWidget

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblySchemaWindow.cpp, строка 529 · function

```
TSharedRef<SWidget> SCineAssemblySchemaWindow::MakeDetailsWidget(bool bShowMetadata)
```

AST · строки 529–545

```
531 Объявляет — FPropertyEditorModule& PropertyEditor = FModuleManager::Get().LoadModuleChecked<FPropertyEditorModule>(TEXT("PropertyEditor"));
533 Объявляет — FDetailsViewArgs DetailsViewArgs;
534 Записывает в DetailsViewArgs.bAllowSearch значение false
535 Записывает в DetailsViewArgs.bHideSelectionTip значение true
537 Объявляет — TSharedRef<IDetailsView> DetailsView = PropertyEditor.CreateDetailView(DetailsViewArgs);
539 Вызывает DetailsView->SetIsPropertyVisibleDelegate(FIsPropertyVisible::CreateSP(this, &SCineAssemblySchemaWindow::IsPropertyVisible, bShowMetadata))
541 Вызывает DetailsView->SetObject(SchemaToConfigure, true)
542 Вызывает DetailsView->OnFinishedChangingProperties().AddSP(this, &SCineAssemblySchemaWindow::OnSchemaPropertiesChanged)
544 Возвращает DetailsView
```

<a id="sym-860331"></a>

## SCineAssemblySchemaWindow::IsPropertyVisible

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblySchemaWindow.cpp, строка 547 · function

```
bool SCineAssemblySchemaWindow::IsPropertyVisible(const FPropertyAndParent & PropertyAndParent,bool bShowMetadata)
```

AST · строки 547–562

```
549 Если (PropertyAndParent.Property.GetFName() == GET_MEMBER_NAME_CHECKED(UCineAssemblySchema, DefaultLevel))
551   Возвращает bShowMetadata
553 Если (PropertyAndParent.Property.GetFName() == GET_MEMBER_NAME_CHECKED(UCineAssemblySchema, AssemblyMetadata))
555   Возвращает bShowMetadata
557 Иначе
557   Если ((PropertyAndParent.ParentProperties.Num() > 0) && (PropertyAndParent.ParentProperties[0]->GetFName() == GET_MEMBER_NAME_CHECKED(UCineAssemblySchema, AssemblyMetadata)))
559     Возвращает bShowMetadata
561 Возвращает !bShowMetadata
```

<a id="sym-860332"></a>

## SCineAssemblySchemaWindow::MakeDetailsTabContent

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblySchemaWindow.cpp, строка 564 · function

```
TSharedRef<SWidget> SCineAssemblySchemaWindow::MakeDetailsTabContent()
```

AST · строки 564–596

```
566 Возвращает SNew(SBorder) .Padding(16.0f) .BorderImage(FCineAssemblyToolsStyle::Get().GetBrush("ProductionWizard.PanelBackground")) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 0.0f, 0.0f, 8.0f) [ SNew(STextBlock) .Text(LOCTEXT("DetailsTitle", "Schema Details")) .Font(FCineAssemblyToolsStyle::Get().GetFontStyle("ProductionWizard.HeadingFont")) ] + SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 0.0f, 0.0f, 24.0f) [ SNew(STextBlock) .AutoWrapText(true) .Text(LOCTEXT("SchemaDetailsInstruction", "Configure the properties which will be inherited by every Cine Assembly asset created from this schema.")) ] + SVerticalBox::Slot() .FillHeight(1.0f) [ MakeDetailsWidget(false) ] ]
```

<a id="sym-860333"></a>

## SCineAssemblySchemaWindow::MakeMetadataTabContent

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblySchemaWindow.cpp, строка 598 · function

```
TSharedRef<SWidget> SCineAssemblySchemaWindow::MakeMetadataTabContent()
```

AST · строки 598–631

```
600 Возвращает SNew(SBorder) .Padding(16.0f) .BorderImage(FCineAssemblyToolsStyle::Get().GetBrush("ProductionWizard.PanelBackground")) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 0.0f, 0.0f, 8.0f) [ SNew(STextBlock) .Text(LOCTEXT("MetadataTitle", "Schema Metadata")) .Font(FCineAssemblyToolsStyle::Get().GetFontStyle("ProductionWizard.HeadingFont")) ] + SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 0.0f, 0.0f, 24.0f) [ SNew(STextBlock) .AutoWrapText(true) .Text(LOCTEXT("SchemaMetadataInstruction", "Configure the metadata that should be associated with Cine Assemblies created from this schema. " "For each metadata field, choose the value type, metadata key, and optionally a default value.")) ] + SVerticalBox::Slot() .FillHeight(1.0f) [ MakeDetailsWidget(true) ] ]
```

<a id="sym-860334"></a>

## SCineAssemblySchemaWindow::MakeHierarchyTabContent

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblySchemaWindow.cpp, строка 633 · function

```
TSharedRef<SWidget> SCineAssemblySchemaWindow::MakeHierarchyTabContent()
```

AST · строки 633–723

```
635 Записывает в TreeView значение SNew(SCineAssemblyAssetTreeView, SchemaToConfigure->TemplateSequence) .SelectionMode(ESelectionMode::Single) .ShouldEvaluateTokens(false) .OnItemRemoved_Lambda([this]() { Sequencer->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::MovieSceneStructureItemRemoved); })
640 Объявляет — TSharedRef<SWidget> ContentHierarchyWidget = SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Left) .Padding(0.0f, 0.0f, 0.0f, 8.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(SPositiveActionButton) .Text(LOCTEXT("AddAssetButton", "Add Asset")) .OnGetMenuContent(this, &SCineAssemblySchemaWindow::OnGetAddAssetMenuContent) ] + SHorizontalBox::Slot() [ SNew(SButton) .ContentPadding(FMargin(2.0f)) .OnClicked(this, &SCineAssemblySchemaWindow::OnAddFolderClicked) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(0.0f, 0.0f, 4.0f, 0.0f) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.Plus")) .ColorAndOpacity(FStyleColors::AccentGreen) ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(STextBlock).Text(LOCTEXT("AddFolderButton", "Add Folder")) ] ] ] ] + SVerticalBox::Slot() .FillHeight(1.0f) [ SNew(SBorder) .BorderImage(FCineAssemblyToolsStyle::Get().GetBrush("ProductionWizard.RecessedBackground")) [ TreeView.ToSharedRef() ] ];
693 Возвращает SNew(SBorder) .Padding(16.0f) .BorderImage(FCineAssemblyToolsStyle::Get().GetBrush("ProductionWizard.PanelBackground")) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 0.0f, 0.0f, 8.0f) [ SNew(STextBlock) .Text(LOCTEXT("ContentHierarchyTitle", "Content Hierarchy")) .Font(FCineAssemblyToolsStyle::Get().GetFontStyle("ProductionWizard.HeadingFont")) ] + SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 0.0f, 0.0f, 24.0f) [ SNew(STextBlock) .AutoWrapText(true) .Text(LOCTEXT("AssetListInstructions", "The assets and folders displayed in this content tree will be created each time a new Cine Assembly is created using this Schema.")) ] + SVerticalBox::Slot() .FillHeight(1.0f) [ ContentHierarchyWidget ] ]
```

<a id="sym-860335"></a>

## SCineAssemblySchemaWindow::MakeHierarchyTabContent::__anonb44ab8970802

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblySchemaWindow.cpp, строка 638 · function

```
SCineAssemblySchemaWindow::MakeHierarchyTabContent::__anonb44ab8970802()
```

Лямбда AST · строки 638–638

```
638 Захват лямбды — [this]
638 Вызывает Sequencer->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::MovieSceneStructureItemRemoved)
```

<a id="sym-860336"></a>

## SCineAssemblySchemaWindow::OnGetAddAssetMenuContent

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblySchemaWindow.cpp, строка 725 · function

```
TSharedRef<SWidget> SCineAssemblySchemaWindow::OnGetAddAssetMenuContent()
```

AST · строки 725–742

```
727 Объявляет — constexpr bool bCloseAfterMenuSelection = true;
728 Объявляет — FMenuBuilder MenuBuilder(bCloseAfterMenuSelection, nullptr);
731 Вызывает AddAssetMenuRow(MenuBuilder, UCineAssembly::StaticClass(), FExecuteAction::CreateLambda([this]() { UCineAssemblyEditorFunctionLibrary::AddSubAssemblyTemplate(SchemaToConfigure, ESubAssemblyTrackType::SubsequenceTrack, TEXT("NewCineAssembly")); Sequencer->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::MovieSceneStructureItemAdded); TreeView->Reinitialize(); }) )
739 Вызывает MenuBuilder.AddSubMenu(MakeAssetMenuRowWidget(UWorld::StaticClass()), FNewMenuDelegate::CreateSP(this, &SCineAssemblySchemaWindow::PopulateAddLevelSubMenu))
741 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-860337"></a>

## SCineAssemblySchemaWindow::OnGetAddAssetMenuContent::__anonb44ab8970902

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblySchemaWindow.cpp, строка 732 · function

```
SCineAssemblySchemaWindow::OnGetAddAssetMenuContent::__anonb44ab8970902()
```

Лямбда AST · строки 732–736

```
731 Захват лямбды — [this]
733 Вызывает UCineAssemblyEditorFunctionLibrary::AddSubAssemblyTemplate(SchemaToConfigure, ESubAssemblyTrackType::SubsequenceTrack, TEXT("NewCineAssembly"))
734 Вызывает Sequencer->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::MovieSceneStructureItemAdded)
735 Вызывает TreeView->Reinitialize()
```

<a id="sym-860338"></a>

## SCineAssemblySchemaWindow::PopulateAddLevelSubMenu

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblySchemaWindow.cpp, строка 744 · function

```
void SCineAssemblySchemaWindow::PopulateAddLevelSubMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 744–784

```
749 Объявляет — auto AddQuickPickEntry = [this, &MenuBuilder](const TCHAR* PackagePath, const TCHAR* AssetName, const FText& EntryLabel) { if (!FPackageName::DoesPackageExist(PackagePath)) { return; } const FSoftObjectPath SoftPath(FString::Printf(TEXT("%s.%s"), PackagePath, AssetName)); const TSoftObjectPtr<UObject> TemplatePath(SoftPath); MenuBuilder.AddMenuEntry( EntryLabel, FText::Format(LOCTEXT("AddQuickPickTemplateTooltip", "Add a new Level by duplicating the {0} template"), EntryLabel), FSlateIcon(), FUIAction(FExecuteAction::CreateLambda([this, TemplatePath]() { AddAssociatedAsset(UWorld::StaticClass(), TemplatePath); })), NAME_None, EUserInterfaceActionType::Button ); };
772 Вызывает MenuBuilder.BeginSection(TEXT("AddLevelSection"), LOCTEXT("AddLevelSectionHeader", "Add New Level"))
774 Вызывает AddQuickPickEntry(TEXT("/Engine/Maps/Templates/Template_Default"), TEXT("Template_Default"), LOCTEXT("NewBasicLevel", "New Basic Level"))
775 Вызывает AddQuickPickEntry(TEXT("/Engine/Maps/Templates/OpenWorld"), TEXT("OpenWorld"), LOCTEXT("NewOpenWorldLevel", "New Open World Level"))
777 Вызывает MenuBuilder.EndSection()
779 Вызывает MenuBuilder.BeginSection(TEXT("SelectFromTemplateSection"), LOCTEXT("SelectFromTemplateSectionHeader", "Select From Template"))
781 Вызывает MenuBuilder.AddWidget(BuildLevelTemplateAssetPicker(), FText::GetEmpty())
783 Вызывает MenuBuilder.EndSection()
```

<a id="sym-860339"></a>

## SCineAssemblySchemaWindow::PopulateAddLevelSubMenu::__anonb44ab8970a02

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblySchemaWindow.cpp, строка 750 · function

```
SCineAssemblySchemaWindow::PopulateAddLevelSubMenu::__anonb44ab8970a02(const TCHAR* PackagePath, const TCHAR* AssetName, const FText& EntryLabel)
```

Лямбда AST · строки 750–770

```
749 Захват лямбды — [this, &MenuBuilder]
751 Если (!FPackageName::DoesPackageExist(PackagePath))
753   Завершает вызов без значения
756 Объявляет — const FSoftObjectPath SoftPath(FString::Printf(TEXT("%s.%s"), PackagePath, AssetName));
757 Объявляет — const TSoftObjectPtr<UObject> TemplatePath(SoftPath);
759 Вызывает MenuBuilder.AddMenuEntry( EntryLabel, FText::Format(LOCTEXT("AddQuickPickTemplateTooltip", "Add a new Level by duplicating the {0} template"), EntryLabel), FSlateIcon(), FUIAction(FExecuteAction::CreateLambda([this, TemplatePath]() { AddAssociatedAsset(UWorld::StaticClass(), TemplatePath); })), NAME_None, EUserInterfaceActionType::Button )
```

<a id="sym-860340"></a>

## SCineAssemblySchemaWindow::PopulateAddLevelSubMenu::__anonb44ab8970a02::__anonb44ab8970b02

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblySchemaWindow.cpp, строка 764 · function

```
SCineAssemblySchemaWindow::PopulateAddLevelSubMenu::__anonb44ab8970a02::__anonb44ab8970b02()
```

Лямбда AST · строки 764–766

```
763 Захват лямбды — [this, TemplatePath]
765 Вызывает AddAssociatedAsset(UWorld::StaticClass(), TemplatePath)
```

<a id="sym-860341"></a>

## SCineAssemblySchemaWindow::BuildLevelTemplateAssetPicker

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblySchemaWindow.cpp, строка 786 · function

```
TSharedRef<SWidget> SCineAssemblySchemaWindow::BuildLevelTemplateAssetPicker()
```

AST · строки 786–823

```
788 Объявляет — FAssetPickerConfig AssetPickerConfig;
789 Записывает в AssetPickerConfig.bAllowNullSelection значение false
790 Записывает в AssetPickerConfig.bAddFilterUI значение true
791 Записывает в AssetPickerConfig.bShowTypeInColumnView значение false
792 Записывает в AssetPickerConfig.InitialAssetViewType значение EAssetViewType::List
793 Записывает в AssetPickerConfig.Filter.bRecursiveClasses значение true
794 Записывает в AssetPickerConfig.Filter.ClassPaths значение { UWorld::StaticClass()->GetClassPathName() }
795 Записывает в AssetPickerConfig.SaveSettingsName значение TEXT("CineAssemblySchemaLevelTemplatePicker")
797 Записывает в AssetPickerConfig.OnAssetSelected значение FOnAssetSelected::CreateLambda([this](const FAssetData& AssetData) { AddAssociatedAsset(UWorld::StaticClass(), AssetData.GetAsset()); FSlateApplication::Get().DismissAllMenus(); })
803 Записывает в AssetPickerConfig.OnAssetEnterPressed значение FOnAssetEnterPressed::CreateLambda([this](const TArray<FAssetData>& AssetDataArray) { if (!AssetDataArray.IsEmpty()) { AddAssociatedAsset(UWorld::StaticClass(), AssetDataArray[0].GetAsset()); } FSlateApplication::Get().DismissAllMenus(); })
812 Объявляет — constexpr float WidthOverride = 500.0f;
813 Объявляет — constexpr float HeightOverride = 400.0f;
815 Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::LoadModuleChecked<FContentBrowserModule>(TEXT("ContentBrowser"));
817 Возвращает SNew(SBox) .WidthOverride(WidthOverride) .HeightOverride(HeightOverride) [ ContentBrowserModule.Get().CreateAssetPicker(AssetPickerConfig) ]
```

<a id="sym-860342"></a>

## SCineAssemblySchemaWindow::BuildLevelTemplateAssetPicker::__anonb44ab8970c02

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblySchemaWindow.cpp, строка 798 · function

```
SCineAssemblySchemaWindow::BuildLevelTemplateAssetPicker::__anonb44ab8970c02(const FAssetData& AssetData)
```

Лямбда AST · строки 798–801

```
797 Захват лямбды — [this]
799 Вызывает AddAssociatedAsset(UWorld::StaticClass(), AssetData.GetAsset())
800 Вызывает FSlateApplication::Get().DismissAllMenus()
```

<a id="sym-860343"></a>

## SCineAssemblySchemaWindow::BuildLevelTemplateAssetPicker::__anonb44ab8970d02

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblySchemaWindow.cpp, строка 804 · function

```
SCineAssemblySchemaWindow::BuildLevelTemplateAssetPicker::__anonb44ab8970d02(const TArray<FAssetData>& AssetDataArray)
```

Лямбда AST · строки 804–810

```
803 Захват лямбды — [this]
805 Если (!AssetDataArray.IsEmpty())
807   Вызывает AddAssociatedAsset(UWorld::StaticClass(), AssetDataArray[0].GetAsset())
809 Вызывает FSlateApplication::Get().DismissAllMenus()
```

<a id="sym-860344"></a>

## SCineAssemblySchemaWindow::AddAssetMenuRow

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblySchemaWindow.cpp, строка 825 · function

```
void SCineAssemblySchemaWindow::AddAssetMenuRow(FMenuBuilder & MenuBuilder,const UClass * AssetClass,FExecuteAction OnClickAction)
```

AST · строки 825–838

```
827 Если (!OnClickAction.IsBound())
829   Записывает в OnClickAction значение FExecuteAction::CreateLambda([this, AssetClass]() { AddAssociatedAsset(AssetClass); })
833 Объявляет — const UAssetDefinition* AssetDefinition = UAssetDefinitionRegistry::Get()->GetAssetDefinitionForClass(AssetClass);
834 Объявляет — const FText DisplayName = AssetDefinition ? AssetDefinition->GetAssetDisplayName() : AssetClass->GetDisplayNameText();
835 Объявляет — const FText Tooltip = FText::Format(LOCTEXT("AddAssetToSchemaTooltip", "Add a new {0} to the schema"), DisplayName);
837 Вызывает MenuBuilder.AddMenuEntry(FUIAction(OnClickAction), MakeAssetMenuRowWidget(AssetClass), NAME_None, Tooltip)
```

<a id="sym-860345"></a>

## SCineAssemblySchemaWindow::AddAssetMenuRow::__anonb44ab8970e02

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblySchemaWindow.cpp, строка 829 · function

```
SCineAssemblySchemaWindow::AddAssetMenuRow::__anonb44ab8970e02()
```

Лямбда AST · строки 829–829

```
829 Захват лямбды — [this, AssetClass]
829 Вызывает AddAssociatedAsset(AssetClass)
```

<a id="sym-860346"></a>

## SCineAssemblySchemaWindow::MakeAssetMenuRowWidget

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblySchemaWindow.cpp, строка 840 · function

```
TSharedRef<SWidget> SCineAssemblySchemaWindow::MakeAssetMenuRowWidget(const UClass * AssetClass)
```

AST · строки 840–862

```
842 Объявляет — const UAssetDefinition* AssetDefinition = UAssetDefinitionRegistry::Get()->GetAssetDefinitionForClass(AssetClass);
843 Объявляет — const FText DisplayName = AssetDefinition ? AssetDefinition->GetAssetDisplayName() : AssetClass->GetDisplayNameText();
845 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(0.0f, 0.0f, 8.0f, 0.0f) [ SNew(SAssetMenuIcon, AssetClass) .IconContainerSize(FVector2D(24.0f, 24.0f)) .IconSize(FVector2D(20.0f, 20.0f)) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) [ SNew(STextBlock).Text(DisplayName) ]
```

<a id="sym-860347"></a>

## SCineAssemblySchemaWindow::AddAssociatedAsset

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblySchemaWindow.cpp, строка 864 · function

```
void SCineAssemblySchemaWindow::AddAssociatedAsset(const UClass * AssetClass,TSoftObjectPtr<UObject> InTemplateAsset)
```

AST · строки 864–881

```
866 Если (!SchemaToConfigure->TemplateSequence)
868   Завершает вызов без значения
871 Объявляет — FAssemblyAssociatedAssetDesc NewAssetDesc;
872 Записывает в NewAssetDesc.AssetClass значение AssetClass
873 Записывает в NewAssetDesc.AssetID значение FGuid::NewGuid()
874 Записывает в NewAssetDesc.TemplateAsset значение InTemplateAsset
875 Записывает в NewAssetDesc.AssetName.Template значение UCineAssemblyEditorFunctionLibrary::GetDefaultAssetNameForClass(AssetClass)
876 Записывает в NewAssetDesc.Label значение UCineAssemblyEditorFunctionLibrary::MakeDefaultAssociatedAssetLabel(SchemaToConfigure, AssetClass)
878 Вызывает SchemaToConfigure->TemplateSequence->Modify()
879 Вызывает SchemaToConfigure->TemplateSequence->AssociatedAssets.Add(NewAssetDesc)
880 Вызывает TreeView->Reinitialize()
```

<a id="sym-860348"></a>

## SCineAssemblySchemaWindow::OnAddFolderClicked

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblySchemaWindow.cpp, строка 883 · function

```
FReply SCineAssemblySchemaWindow::OnAddFolderClicked()
```

AST · строки 883–887

```
885 Вызывает TreeView->AddFolder()
886 Возвращает FReply::Handled()
```

<a id="sym-860349"></a>

## SCineAssemblySchemaWindow::OnSchemaPropertiesChanged

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblySchemaWindow.cpp, строка 889 · function

```
void SCineAssemblySchemaWindow::OnSchemaPropertiesChanged(const FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 889–929

```
891 Если (!SchemaToConfigure)
893   Завершает вызов без значения
896 Объявляет — const FName PropertyName = PropertyChangedEvent.GetPropertyName();
898 Если (PropertyName == GET_MEMBER_NAME_CHECKED(FAssemblyMetadataDesc, Key))
900   Объявляет — UNamingTokensEngineSubsystem* NamingTokensSubsystem = GEngine->GetEngineSubsystem<UNamingTokensEngineSubsystem>();
901   Объявляет — UCineAssemblyNamingTokens* CineAssemblyNamingTokens = Cast<UCineAssemblyNamingTokens>(NamingTokensSubsystem->GetNamingTokens(UCineAssemblyNamingTokens::TokenNamespace));
903   Перебор — for (const FAssemblyMetadataDesc& MetadataDesc : SchemaToConfigure->AssemblyMetadata)
905     Вызывает CineAssemblyNamingTokens->AddMetadataToken(MetadataDesc.Key)
908 Иначе
908   Если (PropertyChangedEvent.GetMemberPropertyName() == GET_MEMBER_NAME_CHECKED(UCineAssemblySchema, AssemblyMetadata) && PropertyChangedEvent.ChangeType == EPropertyChangeType::ArrayRemove)
911     Если (SchemaToConfigure->TemplateSequence)
913       Вызывает SchemaToConfigure->TemplateSequence->ValidateMetadataLinks()
916   Иначе
916     Если (PropertyName == GET_MEMBER_NAME_CHECKED(UCineAssemblySchema, DefaultLevel))
919       Если (!SchemaToConfigure->bOverrideDefaultLevel && SchemaToConfigure->TemplateSequence)
921         Объявляет — const FString& LevelKey = UCineAssemblySchema::DefaultLevelMetadataKey;
922         Если (SchemaToConfigure->TemplateSequence->MetadataLinks.Contains(LevelKey))
924           Вызывает SchemaToConfigure->TemplateSequence->Modify()
925           Вызывает SchemaToConfigure->TemplateSequence->MetadataLinks.Remove(LevelKey)
```

<a id="sym-860350"></a>

## SCineAssemblySchemaWindow::OnCreateAssetClicked

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblySchemaWindow.cpp, строка 931 · function

```
FReply SCineAssemblySchemaWindow::OnCreateAssetClicked()
```

AST · строки 931–942

```
933 Вызывает UCineAssemblySchemaFactory::CreateConfiguredSchema(SchemaToConfigure, CreateAssetPath)
935 Объявляет — TSharedPtr<SWindow> ContainingWindow = FSlateApplication::Get().FindWidgetWindow(AsShared());
936 Если (ContainingWindow.IsValid())
938   Вызывает ContainingWindow->RequestDestroyWindow()
941 Возвращает FReply::Handled()
```

<a id="sym-860351"></a>

## SCineAssemblySchemaWindow::OnCancelClicked

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblySchemaWindow.cpp, строка 944 · function

```
FReply SCineAssemblySchemaWindow::OnCancelClicked()
```

AST · строки 944–953

```
946 Объявляет — TSharedPtr<SWindow> ContainingWindow = FSlateApplication::Get().FindWidgetWindow(AsShared());
947 Если (ContainingWindow.IsValid())
949   Вызывает ContainingWindow->RequestDestroyWindow()
952 Возвращает FReply::Handled()
```

<a id="sym-860352"></a>

## SCineAssemblySchemaWindow::OnMovieSceneDataChanged

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblySchemaWindow.cpp, строка 955 · function

```
void SCineAssemblySchemaWindow::OnMovieSceneDataChanged(EMovieSceneDataChangeType InChangeType)
```

AST · строки 955–991

```
957 Вызывает MuteTracks()
960 Если (SchemaToConfigure->TemplateSequence)
962   Вызывает SchemaToConfigure->TemplateSequence->ValidateMetadataLinks()
963   Вызывает ValidateSubAssemblyLinks()
966 Если (TreeView)
968   Вызывает TreeView->Reinitialize()
973 Если (InChangeType == EMovieSceneDataChangeType::MovieSceneStructureItemAdded && SchemaToConfigure->TemplateSequence)
975   Если (const UMovieScene* MovieScene = SchemaToConfigure->TemplateSequence->GetMovieScene())
977     Перебор — for (const FMovieSceneBinding& Binding : MovieScene->GetBindings())
979       Перебор — for (UMovieSceneTrack* Track : Binding.GetTracks())
981         Вызывает Track->MarkAsChanged()
985     Перебор — for (UMovieSceneTrack* Track : MovieScene->GetTracks())
987       Вызывает Track->MarkAsChanged()
```

<a id="sym-860353"></a>

## SCineAssemblySchemaWindow::ValidateSubAssemblyLinks

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblySchemaWindow.cpp, строка 993 · function

```
void SCineAssemblySchemaWindow::ValidateSubAssemblyLinks()
```

AST · строки 993–1034

```
995 Объявляет — UCineAssembly* TemplateSequence = SchemaToConfigure->TemplateSequence;
996 Если (!TemplateSequence || TemplateSequence->MetadataLinks.IsEmpty())
998   Завершает вызов без значения
1001 Объявляет — UMovieScene* MovieScene = TemplateSequence->GetMovieScene();
1002 Если (!MovieScene)
1004   Завершает вызов без значения
1007 Цикл — for (auto It = TemplateSequence->MetadataLinks.CreateIterator(); It; ++It)
1010   Объявляет — const FAssemblyMetadataDesc* MetadataDesc = Algo::FindBy(SchemaToConfigure->AssemblyMetadata, It->Key, &FAssemblyMetadataDesc::Key);
1011   Если (!MetadataDesc || MetadataDesc->Type != ECineAssemblyMetadataType::CineAssembly || MetadataDesc->SchemaType.IsNull())
1013     Переходит к следующей итерации — continue;
1017   Перебор — for (UMovieSceneSection* Section : MovieScene->GetAllSections())
1019     Если (UMovieSceneSubAssemblySection* SubAssemblySection = Cast<UMovieSceneSubAssemblySection>(Section))
1021       Если (SubAssemblySection->GetSectionID() == It->Value)
1023         Объявляет — const UCineAssemblySchema* TemplateSchema = SubAssemblySection->GetTemplateSchema();
1024         Если (!TemplateSchema || MetadataDesc->SchemaType != FSoftObjectPath(TemplateSchema))
1026           Вызывает TemplateSequence->Modify()
1027           Вызывает It.RemoveCurrent()
1029         Выходит из ближайшего цикла или switch — break;
```

<a id="sym-860354"></a>

## SCineAssemblySchemaWindow::OnActorAddedToSequencer

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblySchemaWindow.cpp, строка 1036 · function

```
void SCineAssemblySchemaWindow::OnActorAddedToSequencer(AActor * InActor,const FGuid InBinding)
```

AST · строки 1036–1058

```
1039 Если (InActor && InBinding.IsValid())
1041   Если (ULevelSequenceEditorSubsystem* Subsystem = GEditor->GetEditorSubsystem<ULevelSequenceEditorSubsystem>())
1043     Вызывает Subsystem->AddDefaultTracksForActor(Sequencer.ToSharedRef(), *InActor, InBinding)
1044     Вызывает Sequencer->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::MovieSceneStructureItemAdded)
1050   Вызывает GEditor->GetTimerManager()->SetTimerForNextTick(FTimerDelegate::CreateLambda([this, InBinding]() { if (SchemaToConfigure && SchemaToConfigure->TemplateSequence) { SchemaToConfigure->TemplateSequence->UnbindPossessableObjects(InBinding); } }))
```

<a id="sym-860355"></a>

## SCineAssemblySchemaWindow::OnActorAddedToSequencer::__anonb44ab8970f02

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblySchemaWindow.cpp, строка 1051 · function

```
SCineAssemblySchemaWindow::OnActorAddedToSequencer::__anonb44ab8970f02()
```

Лямбда AST · строки 1051–1056

```
1050 Захват лямбды — [this, InBinding]
1052 Если (SchemaToConfigure && SchemaToConfigure->TemplateSequence)
1054   Вызывает SchemaToConfigure->TemplateSequence->UnbindPossessableObjects(InBinding)
```

<a id="sym-860356"></a>

## SCineAssemblySchemaWindow::ValidateTemplateSequence

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblySchemaWindow.cpp, строка 1060 · function

```
void SCineAssemblySchemaWindow::ValidateTemplateSequence()
```

AST · строки 1060–1172

```
1062 Объявляет — UMovieScene* MovieScene = SchemaToConfigure->TemplateSequence ? SchemaToConfigure->TemplateSequence->GetMovieScene() : nullptr;
1063 Если (!MovieScene)
1065   Завершает вызов без значения
1068 Вызывает MuteTracks()
1071 Если (const FMovieSceneBindingReferences* BindingRefs = SchemaToConfigure->TemplateSequence->GetBindingReferences())
1073   Цикл — for (int32 PossessableIndex = 0; PossessableIndex < MovieScene->GetPossessableCount(); ++PossessableIndex)
1075     Объявляет — const FGuid& BindingID = MovieScene->GetPossessable(PossessableIndex).GetGuid();
1076     Если (Algo::AnyOf(BindingRefs->GetReferences(BindingID), [](const FMovieSceneBindingReference& Ref) { return Ref.CustomBinding && Ref.CustomBinding->IsA<UMovieSceneSpawnableBindingBase>(); }))
1078       Переходит к следующей итерации — continue;
1081     Вызывает SchemaToConfigure->TemplateSequence->UnbindPossessableObjects(BindingID)
1086 Объявляет — TArray<UMovieSceneFolder*> AllFolders;
1087 Вызывает GetMovieSceneFoldersRecursive(MovieScene->GetRootFolders(), AllFolders)
1090 Объявляет — TMap<UMovieSceneTrack*, UMovieSceneFolder*> TracksInFolders;
1091 Перебор — for (UMovieSceneFolder* Folder : AllFolders)
1093   Перебор — for (UMovieSceneTrack* Track : Folder->GetChildTracks())
1095     Если (Track)
1097       Вызывает TracksInFolders.Add(Track, Folder)
1104 Объявляет — TArray<UMovieSceneEventTrack*> TracksToRemove;
1105 Объявляет — TArray<UMovieSceneSubTrack*> SubTracks;
1106 Перебор — for (UMovieSceneTrack* Track : MovieScene->GetTracks())
1108   Если (UMovieSceneEventTrack* EventTrack = Cast<UMovieSceneEventTrack>(Track))
1110     Вызывает TracksToRemove.Add(EventTrack)
1114   Если (UMovieSceneSubTrack* SubTrack = Cast<UMovieSceneSubTrack>(Track))
1116     Если (!Track->IsA<UMovieSceneSubAssemblyTrack>())
1118       Вызывает SubTracks.Add(SubTrack)
1124 Перебор — for (UMovieSceneEventTrack* Track : TracksToRemove)
1126   Если (UMovieSceneFolder* OwningFolder = TracksInFolders.FindRef(Track))
1128     Вызывает OwningFolder->RemoveChildTrack(Track)
1130   Вызывает MovieScene->RemoveTrack(*Track)
1134 Перебор — for (UMovieSceneSubTrack* SubTrack : SubTracks)
1136   Объявляет — UMovieSceneSubAssemblyTrack* NewTrack = MovieScene->AddTrack<UMovieSceneSubAssemblyTrack>();
1138   Если (SubTrack->IsA<UMovieSceneCinematicShotTrack>())
1140     Записывает в NewTrack->TrackType значение ESubAssemblyTrackType::CinematicShotTrack
1142   Иначе
1144     Записывает в NewTrack->TrackType значение ESubAssemblyTrackType::SubsequenceTrack
1147   Перебор — for (UMovieSceneSection* Section : SubTrack->GetAllSections())
1149     Объявляет — UMovieSceneSubSection* SubSection = Cast<UMovieSceneSubSection>(Section);
1150     Если (!SubSection)
1152       Переходит к следующей итерации — continue;
1155     Объявляет — UMovieSceneSubAssemblySection* NewSection = CastChecked<UMovieSceneSubAssemblySection>(NewTrack->CreateNewSection());
1156     Записывает в NewSection->SectionType значение ESubAssemblySectionType::Reference
1157     Вызывает NewSection->SetRange(SubSection->GetRange())
1158     Вызывает NewSection->SetSequence(SubSection->GetSequence())
1159     Записывает в NewSection->Parameters значение SubSection->Parameters
1160     Вызывает NewTrack->AddSection(*NewSection)
1164   Если (UMovieSceneFolder* OwningFolder = TracksInFolders.FindRef(SubTrack))
1166     Вызывает OwningFolder->RemoveChildTrack(SubTrack)
1167     Вызывает OwningFolder->AddChildTrack(NewTrack)
1170   Вызывает MovieScene->RemoveTrack(*SubTrack)
```

<a id="sym-860357"></a>

## SCineAssemblySchemaWindow::ValidateTemplateSequence::__anonb44ab8971002

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblySchemaWindow.cpp, строка 1076 · function

```
SCineAssemblySchemaWindow::ValidateTemplateSequence::__anonb44ab8971002(const FMovieSceneBindingReference& Ref)
```

Лямбда AST · строки 1076–1076

```
1076 Захват лямбды — []
1076 Возвращает Ref.CustomBinding && Ref.CustomBinding->IsA<UMovieSceneSpawnableBindingBase>()
```

<a id="sym-860358"></a>

## SCineAssemblySchemaWindow::ExtendSequencerToolbarBaseCommands

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblySchemaWindow.cpp, строка 1174 · function

```
void SCineAssemblySchemaWindow::ExtendSequencerToolbarBaseCommands(FToolBarBuilder & Builder)
```

AST · строки 1174–1193

```
1176 Вызывает Builder.BeginStyleOverride("SequencerToolbar")
1178 Вызывает Builder.AddToolBarButton( FUIAction(FExecuteAction::CreateLambda([this]() { FCineAssemblySequencerUtilities::CreateCamera(Sequencer.ToSharedRef()); })), "CreateCamera", FText::GetEmpty(), LOCTEXT("CreateCameraTooltipText", "Create a new camera and set it as the current camera cut"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Sequencer.CreateCamera"), EUserInterfaceActionType::Button )
1190 Вызывает Builder.AddSeparator()
1192 Вызывает Builder.EndStyleOverride()
```

<a id="sym-860359"></a>

## SCineAssemblySchemaWindow::ExtendSequencerToolbarBaseCommands::__anonb44ab8971102

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblySchemaWindow.cpp, строка 1180 · function

```
SCineAssemblySchemaWindow::ExtendSequencerToolbarBaseCommands::__anonb44ab8971102()
```

Лямбда AST · строки 1180–1182

```
1179 Захват лямбды — [this]
1181 Вызывает FCineAssemblySequencerUtilities::CreateCamera(Sequencer.ToSharedRef())
```

<a id="sym-860360"></a>

## SCineAssemblySchemaWindow::AddSequencerToolbarExtension

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblySchemaWindow.cpp, строка 1195 · function

```
void SCineAssemblySchemaWindow::AddSequencerToolbarExtension(FToolBarBuilder & Builder)
```

AST · строки 1195–1223

```
1197 Объявляет — constexpr bool bShouldHaveSeparator = false;
1198 Вызывает Builder.BeginSection("CineAssemblySchemaExtensions", bShouldHaveSeparator)
1199 Вызывает Builder.BeginStyleOverride("SequencerToolbar")
1201 Вызывает Builder.AddToolBarButton( FUIAction(FExecuteAction::CreateSP(this, &SCineAssemblySchemaWindow::OnImportSequenceClicked)), "ImportSequence", FText::GetEmpty(), LOCTEXT("ImportSequenceTooltipText", "Import an existing Level Sequence or Cine Assembly to use as a template"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Import") )
1208 Вызывает Builder.EndStyleOverride()
1210 Объявляет — TSharedPtr<SWidget> DisplayRateWarningWidget = SNew(SBox) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .ToolTipText(LOCTEXT("DisplayRateWarning", "New Cine Assemblies will be initialized with the Active Production's display rate, not the display rate of this template.")) .Visibility(this, &SCineAssemblySchemaWindow::GetDisplayRateWarningVisibility) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.Warning")) .ColorAndOpacity(FStyleColors::Warning) ];
1221 Вызывает Builder.AddWidget(DisplayRateWarningWidget.ToSharedRef())
1222 Вызывает Builder.EndSection()
```

<a id="sym-860361"></a>

## SCineAssemblySchemaWindow::GetDisplayRateWarningVisibility

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblySchemaWindow.cpp, строка 1225 · function

```
EVisibility SCineAssemblySchemaWindow::GetDisplayRateWarningVisibility() const
```

AST · строки 1225–1243

```
1227 Если (const UProductionSettings* const ProductionSettings = GetDefault<UProductionSettings>())
1229   Объявляет — TOptional<const FCinematicProduction> ActiveProduction = ProductionSettings->GetActiveProduction();
1230   Если (ActiveProduction.IsSet() && SchemaToConfigure && SchemaToConfigure->TemplateSequence && SchemaToConfigure->TemplateSequence->MovieScene)
1232     Объявляет — const FFrameRate TemplateDisplayRate = SchemaToConfigure->TemplateSequence->MovieScene->GetDisplayRate();
1233     Объявляет — const FFrameRate ActiveProductionDisplayRate = ActiveProduction.GetValue().DefaultDisplayRate;
1235     Если (TemplateDisplayRate != ActiveProductionDisplayRate)
1237       Возвращает EVisibility::Visible
1242 Возвращает EVisibility::Collapsed
```

<a id="sym-860362"></a>

## SCineAssemblySchemaWindow::MuteTracks

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblySchemaWindow.cpp, строка 1245 · function

```
void SCineAssemblySchemaWindow::MuteTracks()
```

AST · строки 1245–1261

```
1247 Объявляет — UMovieScene* MovieScene = SchemaToConfigure->TemplateSequence ? SchemaToConfigure->TemplateSequence->GetMovieScene() : nullptr;
1248 Если (!MovieScene)
1250   Завершает вызов без значения
1253 Перебор — for (UMovieSceneTrack* Track : MovieScene->GetTracks())
1256   Если (Track->IsA<UMovieSceneCVarTrack>() || Track->IsA<UMovieSceneSubAssemblyTrack>())
1258     Вызывает Track->SetLocalEvalDisabled(true)
```

<a id="sym-860363"></a>

## SCineAssemblySchemaWindow::OnImportSequenceClicked

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblySchemaWindow.cpp, строка 1263 · function

```
void SCineAssemblySchemaWindow::OnImportSequenceClicked()
```

AST · строки 1263–1297

```
1265 Объявляет — FOpenAssetDialogConfig OpenAssetConfig;
1266 Записывает в OpenAssetConfig.DialogTitleOverride значение LOCTEXT("ImportSequenceDialogTitle", "Import Sequence")
1267 Записывает в OpenAssetConfig.bAllowMultipleSelection значение false
1268 Записывает в OpenAssetConfig.DefaultPath значение TEXT("/Game")
1269 Вызывает OpenAssetConfig.AssetClassNames.Add(ULevelSequence::StaticClass()->GetClassPathName())
1270 Вызывает OpenAssetConfig.AssetClassNames.Add(UCineAssembly::StaticClass()->GetClassPathName())
1272 Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::LoadModuleChecked<FContentBrowserModule>(TEXT("ContentBrowser"));
1273 Объявляет — TArray<FAssetData> SelectedAssets = ContentBrowserModule.Get().CreateModalOpenAssetDialog(OpenAssetConfig);
1275 Если (SelectedAssets.IsEmpty())
1277   Завершает вызов без значения
1280 Объявляет — ULevelSequence* SourceSequence = Cast<ULevelSequence>(SelectedAssets[0].GetAsset());
1281 Если (!SourceSequence || !SourceSequence->GetMovieScene())
1283   Завершает вызов без значения
1286 Объявляет — const FText ConfirmMessage = LOCTEXT("ImportSequenceConfirmMessage", "Importing will overwrite the current template with the contents of the selected sequence's MovieScene. This action cannot be undone.\n\nDo you want to continue?");
1289 Если (FMessageDialog::Open(EAppMsgType::YesNo, ConfirmMessage) != EAppReturnType::Yes)
1291   Завершает вызов без значения
1296 Вызывает GEditor->GetTimerManager()->SetTimerForNextTick(FTimerDelegate::CreateSP(this, &SCineAssemblySchemaWindow::ImportSequence, SourceSequence))
```

<a id="sym-860364"></a>

## SCineAssemblySchemaWindow::ImportSequence

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblySchemaWindow.cpp, строка 1299 · function

```
void SCineAssemblySchemaWindow::ImportSequence(ULevelSequence * SourceSequence)
```

AST · строки 1299–1326

```
1301 Если (!SourceSequence || !SourceSequence->GetMovieScene() || !SchemaToConfigure)
1303   Завершает вызов без значения
1306 Вызывает SchemaToConfigure->TemplateSequence->Modify()
1307 Вызывает SchemaToConfigure->TemplateSequence->InitializeFromTemplate(SourceSequence)
1308 Вызывает ValidateTemplateSequence()
1312 Объявляет — const int32 ActiveWidgetIndex = MenuTabSwitcher->GetActiveWidgetIndex();
1314 Вызывает MenuTabSwitcher->RemoveSlot(Sequencer->GetSequencerWidget())
1315 Вызывает Sequencer->Close()
1316 Вызывает Sequencer.Reset()
1318 Вызывает InitializeSequencer()
1320 Операция — MenuTabSwitcher->AddSlot(ActiveWidgetIndex) [ Sequencer->GetSequencerWidget() ]
1325 Вызывает MenuTabSwitcher->SetActiveWidgetIndex(ActiveWidgetIndex)
```

<a id="sym-860365"></a>

## SCineAssemblySchemaWindow::SCineAssemblySchemaWindow

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblySchemaWindow.h, строка 27 · prototype

```
SCineAssemblySchemaWindow::SCineAssemblySchemaWindow()
```

Явное объявление · строки 27–27

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-860366"></a>

## SCineAssemblySchemaWindow::~SCineAssemblySchemaWindow

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblySchemaWindow.h, строка 28 · prototype

```
SCineAssemblySchemaWindow::~SCineAssemblySchemaWindow()
```

[Разбор связанной реализации](symbols-0861.md#sym-860312)

<a id="sym-860367"></a>

## SCineAssemblySchemaWindow::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblySchemaWindow.h, строка 30 · function

```
SCineAssemblySchemaWindow::SLATE_BEGIN_ARGS(SCineAssemblySchemaWindow)
```

AST · строки 30–30

```
30 Пустое тело функции.
```

<a id="sym-860368"></a>

## SCineAssemblySchemaWindow::SLATE_END_ARGS

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblySchemaWindow.h, строка 31 · prototype

```
SCineAssemblySchemaWindow::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-860369"></a>

## SCineAssemblySchemaWindow::Construct

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblySchemaWindow.h, строка 37 · prototype

```
void SCineAssemblySchemaWindow::Construct(const FArguments & InArgs,UCineAssemblySchema * InSchema)
```

[Разбор связанной реализации](symbols-0861.md#sym-860309)

Комментарий исходника

```
Widget construction, initialized with the schema asset being edited
```

<a id="sym-860370"></a>

## SCineAssemblySchemaWindow::Construct

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblySchemaWindow.h, строка 44 · prototype

```
void SCineAssemblySchemaWindow::Construct(const FArguments & InArgs,FGuid InSchemaGuid)
```

[Разбор связанной реализации](symbols-0861.md#sym-860310)

Комментарий исходника

```
Widget construction, initialized with the GUID of the schema to be edited
The widget will search the asset registry to find the schema asset with the matching GUID,
and then update the widget contents accordingly.
```

<a id="sym-860371"></a>

## SCineAssemblySchemaWindow::GetSchemaName

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblySchemaWindow.h, строка 47 · prototype

```
FString SCineAssemblySchemaWindow::GetSchemaName()
```

[Разбор связанной реализации](symbols-0861.md#sym-860315)

Комментарий исходника

```
Returns the name of the schema asset being edited
```

<a id="sym-860372"></a>

## SCineAssemblySchemaWindow::FindSchema

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblySchemaWindow.h, строка 50 · prototype

```
void SCineAssemblySchemaWindow::FindSchema(FGuid SchemaID)
```

[Разбор связанной реализации](symbols-0861.md#sym-860314)

Комментарий исходника

```
Searches the asset registry for a Cine Assembly Schema matching the input ID and updates the UI
```

<a id="sym-860373"></a>

## SCineAssemblySchemaWindow::OnWindowClosed

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblySchemaWindow.h, строка 53 · prototype

```
void SCineAssemblySchemaWindow::OnWindowClosed(const TSharedRef<SWindow> & InWindow)
```

[Разбор связанной реализации](symbols-0861.md#sym-860316)

Комментарий исходника

```
Callback to cleanup this widget when the containing window is closed
```

<a id="sym-860374"></a>

## SCineAssemblySchemaWindow::BuildUI

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblySchemaWindow.h, строка 57 · prototype

```
TSharedRef<SWidget> SCineAssemblySchemaWindow::BuildUI()
```

[Разбор связанной реализации](symbols-0861.md#sym-860311)

Комментарий исходника

```
Constructs the main UI for the widget
```

<a id="sym-860375"></a>

## SCineAssemblySchemaWindow::MakeMenuPanel

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblySchemaWindow.h, строка 60 · prototype

```
TSharedRef<SWidget> SCineAssemblySchemaWindow::MakeMenuPanel()
```

[Разбор связанной реализации](symbols-0861.md#sym-860320)

Комментарий исходника

```
Creates the panel that displays the tab menu
```

<a id="sym-860376"></a>

## SCineAssemblySchemaWindow::MakeContentPanel

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblySchemaWindow.h, строка 63 · prototype

```
TSharedRef<SWidget> SCineAssemblySchemaWindow::MakeContentPanel()
```

[Разбор связанной реализации](symbols-0861.md#sym-860324)

Комментарий исходника

```
Creates the panel that displays the content for each tab
```

<a id="sym-860377"></a>

## SCineAssemblySchemaWindow::MakeButtonsPanel

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblySchemaWindow.h, строка 66 · prototype

```
TSharedRef<SWidget> SCineAssemblySchemaWindow::MakeButtonsPanel()
```

[Разбор связанной реализации](symbols-0861.md#sym-860327)

Комментарий исходника

```
Creates the buttons on the bottom of the window
```

<a id="sym-860378"></a>

## SCineAssemblySchemaWindow::MakeDetailsTabContent

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblySchemaWindow.h, строка 69 · prototype

```
TSharedRef<SWidget> SCineAssemblySchemaWindow::MakeDetailsTabContent()
```

[Разбор связанной реализации](symbols-0861.md#sym-860332)

Комментарий исходника

```
Creates the content for the Details tab
```

<a id="sym-860379"></a>

## SCineAssemblySchemaWindow::MakeMetadataTabContent

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblySchemaWindow.h, строка 72 · prototype

```
TSharedRef<SWidget> SCineAssemblySchemaWindow::MakeMetadataTabContent()
```

[Разбор связанной реализации](symbols-0861.md#sym-860333)

Комментарий исходника

```
Creates the content for the Metadata tab
```

<a id="sym-860380"></a>

## SCineAssemblySchemaWindow::MakeHierarchyTabContent

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblySchemaWindow.h, строка 75 · prototype

```
TSharedRef<SWidget> SCineAssemblySchemaWindow::MakeHierarchyTabContent()
```

[Разбор связанной реализации](symbols-0861.md#sym-860334)

Комментарий исходника

```
Creates the content for the Hierarchy tab
```

<a id="sym-860381"></a>

## SCineAssemblySchemaWindow::MakeDetailsWidget

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblySchemaWindow.h, строка 78 · prototype

```
TSharedRef<SWidget> SCineAssemblySchemaWindow::MakeDetailsWidget(bool bShowMetadata)
```

[Разбор связанной реализации](symbols-0861.md#sym-860330)

Комментарий исходника

```
Creates the content for the Details and Data tabs (metadata properties are only shown in the Data tab)
```

<a id="sym-860382"></a>

## SCineAssemblySchemaWindow::InitializeSequencer

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblySchemaWindow.h, строка 81 · prototype

```
void SCineAssemblySchemaWindow::InitializeSequencer()
```

[Разбор связанной реализации](symbols-0861.md#sym-860313)

Комментарий исходника

```
Creates the Sequencer for editing the TemplateSequence
```

<a id="sym-860383"></a>

## SCineAssemblySchemaWindow::DoesSchemaExistWithName

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblySchemaWindow.h, строка 84 · prototype

```
bool SCineAssemblySchemaWindow::DoesSchemaExistWithName(const FString & SchemaName) const
```

[Разбор связанной реализации](symbols-0861.md#sym-860318)

Комментарий исходника

```
Returns true if a schema already exists with the input name
```

<a id="sym-860384"></a>

## SCineAssemblySchemaWindow::ValidateSchemaName

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblySchemaWindow.h, строка 87 · prototype

```
bool SCineAssemblySchemaWindow::ValidateSchemaName(const FText & InText,FText & OutErrorMessage) const
```

[Разбор связанной реализации](symbols-0861.md#sym-860319)

Комментарий исходника

```
Validates the user input text for the schema name
```

<a id="sym-860385"></a>

## SCineAssemblySchemaWindow::IsPropertyVisible

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblySchemaWindow.h, строка 90 · prototype

```
bool SCineAssemblySchemaWindow::IsPropertyVisible(const FPropertyAndParent & PropertyAndParent,bool bShowMetadata)
```

[Разбор связанной реализации](symbols-0861.md#sym-860331)

Комментарий исходника

```
Filter used by the Details Views to determine which schema properties to display
```

<a id="sym-860386"></a>

## SCineAssemblySchemaWindow::OnCreateAssetClicked

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblySchemaWindow.h, строка 93 · prototype

```
FReply SCineAssemblySchemaWindow::OnCreateAssetClicked()
```

[Разбор связанной реализации](symbols-0861.md#sym-860350)

Комментарий исходника

```
Closes the window and indicates that a new asset should be created by the asset factory
```

<a id="sym-860387"></a>

## SCineAssemblySchemaWindow::OnCancelClicked

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblySchemaWindow.h, строка 96 · prototype

```
FReply SCineAssemblySchemaWindow::OnCancelClicked()
```

[Разбор связанной реализации](symbols-0861.md#sym-860351)

Комментарий исходника

```
Closes the window and indicates that no assets should be created by the asset factory
```

<a id="sym-860388"></a>

## SCineAssemblySchemaWindow::OnAssetsPreDelete

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblySchemaWindow.h, строка 99 · prototype

```
void SCineAssemblySchemaWindow::OnAssetsPreDelete(const TArray<UObject * > & AssetsToDelete)
```

[Разбор связанной реализации](symbols-0861.md#sym-860317)

Комментарий исходника

```
Callback used to tear-down the Sequencer and other object references in this window before the Schema asset it is editing is deleted
```

<a id="sym-860389"></a>

## SCineAssemblySchemaWindow::OnGetAddAssetMenuContent

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblySchemaWindow.h, строка 102 · prototype

```
TSharedRef<SWidget> SCineAssemblySchemaWindow::OnGetAddAssetMenuContent()
```

[Разбор связанной реализации](symbols-0861.md#sym-860336)

Комментарий исходника

```
Returns the menu content for the Add Asset button
```

<a id="sym-860390"></a>

## SCineAssemblySchemaWindow::AddAssetMenuRow

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblySchemaWindow.h, строка 105 · prototype

```
void SCineAssemblySchemaWindow::AddAssetMenuRow(FMenuBuilder & MenuBuilder,const UClass * AssetClass,FExecuteAction OnClickAction=FExecuteAction ())
```

[Разбор связанной реализации](symbols-0861.md#sym-860344)

Комментарий исходника

```
Adds a menu entry to the Add Asset menu for the input asset class
```

<a id="sym-860391"></a>

## SCineAssemblySchemaWindow::MakeAssetMenuRowWidget

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblySchemaWindow.h, строка 108 · prototype

```
TSharedRef<SWidget> SCineAssemblySchemaWindow::MakeAssetMenuRowWidget(const UClass * AssetClass)
```

[Разбор связанной реализации](symbols-0861.md#sym-860346)

Комментарий исходника

```
Builds the icon-and-label row widget used by Add Asset entries (and shared with the Level sub-menu's top-level entry)
```

<a id="sym-860392"></a>

## SCineAssemblySchemaWindow::PopulateAddLevelSubMenu

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblySchemaWindow.h, строка 111 · prototype

```
void SCineAssemblySchemaWindow::PopulateAddLevelSubMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0861.md#sym-860338)

Комментарий исходника

```
Populates the Add Asset > Level sub-menu: quick-pick template entries (Basic, Open World) above a UWorld asset picker
```

<a id="sym-860393"></a>

## SCineAssemblySchemaWindow::BuildLevelTemplateAssetPicker

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblySchemaWindow.h, строка 114 · prototype

```
TSharedRef<SWidget> SCineAssemblySchemaWindow::BuildLevelTemplateAssetPicker()
```

[Разбор связанной реализации](symbols-0861.md#sym-860341)

Комментарий исходника

```
Builds the embedded UWorld asset picker shown inside the Add Asset > Level sub-menu
```

<a id="sym-860394"></a>

## SCineAssemblySchemaWindow::AddAssociatedAsset

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblySchemaWindow.h, строка 117 · prototype

```
void SCineAssemblySchemaWindow::AddAssociatedAsset(const UClass * AssetClass,TSoftObjectPtr<UObject> InTemplateAsset=nullptr)
```

[Разбор связанной реализации](symbols-0861.md#sym-860347)

Комментарий исходника

```
Adds a new associated asset definition to the template sequence, with an optional template asset
```

<a id="sym-860395"></a>

## SCineAssemblySchemaWindow::OnAddFolderClicked

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblySchemaWindow.h, строка 120 · prototype

```
FReply SCineAssemblySchemaWindow::OnAddFolderClicked()
```

[Разбор связанной реализации](symbols-0861.md#sym-860348)

Комментарий исходника

```
Adds a new folder item to the content tree view
```

<a id="sym-860396"></a>

## SCineAssemblySchemaWindow::OnSchemaPropertiesChanged

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblySchemaWindow.h, строка 123 · prototype

```
void SCineAssemblySchemaWindow::OnSchemaPropertiesChanged(const FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0861.md#sym-860349)

Комментарий исходника

```
Callback when one of the properties of the schema being configured changes
```

<a id="sym-860397"></a>

## SCineAssemblySchemaWindow::OnActorAddedToSequencer

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblySchemaWindow.h, строка 126 · prototype

```
void SCineAssemblySchemaWindow::OnActorAddedToSequencer(AActor * InActor,const FGuid InBinding)
```

[Разбор связанной реализации](symbols-0861.md#sym-860354)

Комментарий исходника

```
Callback when an actor is added to the template sequence, used to remove the actor(s) from the binding
```

<a id="sym-860398"></a>

## SCineAssemblySchemaWindow::OnMovieSceneDataChanged

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblySchemaWindow.h, строка 129 · prototype

```
void SCineAssemblySchemaWindow::OnMovieSceneDataChanged(EMovieSceneDataChangeType InChangeType)
```

[Разбор связанной реализации](symbols-0861.md#sym-860352)

Комментарий исходника

```
Callback whenever MovieScene data in the template sequence is changed
```

<a id="sym-860399"></a>

## SCineAssemblySchemaWindow::ValidateSubAssemblyLinks

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblySchemaWindow.h, строка 132 · prototype

```
void SCineAssemblySchemaWindow::ValidateSubAssemblyLinks()
```

[Разбор связанной реализации](symbols-0861.md#sym-860353)

Комментарий исходника

```
Validates all CineAssembly metadata links
```

<a id="sym-860400"></a>

## SCineAssemblySchemaWindow::AddSequencerToolbarExtension

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblySchemaWindow.h, строка 135 · prototype

```
void SCineAssemblySchemaWindow::AddSequencerToolbarExtension(FToolBarBuilder & Builder)
```

[Разбор связанной реализации](symbols-0861.md#sym-860360)

Комментарий исходника

```
Extends the sequencer widget's toolbar
```

<a id="sym-860401"></a>

## SCineAssemblySchemaWindow::OnImportSequenceClicked

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblySchemaWindow.h, строка 138 · prototype

```
void SCineAssemblySchemaWindow::OnImportSequenceClicked()
```

[Разбор связанной реализации](symbols-0861.md#sym-860363)

Комментарий исходника

```
Opens an asset picker to import a LevelSequence or CineAssembly to initialize the TemplateSequence
```

<a id="sym-860402"></a>

## SCineAssemblySchemaWindow::ImportSequence

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblySchemaWindow.h, строка 141 · prototype

```
void SCineAssemblySchemaWindow::ImportSequence(ULevelSequence * SourceSequence)
```

[Разбор связанной реализации](symbols-0861.md#sym-860364)

Комментарий исходника

```
Initializes the TemplateSequence with the input Sequence
```

<a id="sym-860403"></a>

## SCineAssemblySchemaWindow::ValidateTemplateSequence

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblySchemaWindow.h, строка 144 · prototype

```
void SCineAssemblySchemaWindow::ValidateTemplateSequence()
```

[Разбор связанной реализации](symbols-0861.md#sym-860356)

Комментарий исходника

```
Validates the schema's TemplateSequence and fixes / removes incorrect bindings and tracks
```

<a id="sym-860404"></a>

## SCineAssemblySchemaWindow::ExtendSequencerToolbarBaseCommands

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblySchemaWindow.h, строка 147 · prototype

```
void SCineAssemblySchemaWindow::ExtendSequencerToolbarBaseCommands(FToolBarBuilder & Builder)
```

[Разбор связанной реализации](symbols-0861.md#sym-860358)

Комментарий исходника

```
Extends the Sequencer Toolbar with custom entries for this specific Sequencer
```

<a id="sym-860405"></a>

## SCineAssemblySchemaWindow::GetDisplayRateWarningVisibility

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblySchemaWindow.h, строка 150 · prototype

```
EVisibility SCineAssemblySchemaWindow::GetDisplayRateWarningVisibility() const
```

[Разбор связанной реализации](symbols-0861.md#sym-860361)

Комментарий исходника

```
Returns the visibility of the display rate warning toolbar widget
```

<a id="sym-860406"></a>

## SCineAssemblySchemaWindow::MuteTracks

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SCineAssemblySchemaWindow.h, строка 153 · prototype

```
void SCineAssemblySchemaWindow::MuteTracks()
```

[Разбор связанной реализации](symbols-0861.md#sym-860362)

Комментарий исходника

```
Mutes all tracks in the template sequence that we do not want to evaluate locally in this Sequencer widget
```

<a id="sym-860407"></a>

## FSequenceTreeItem::GetDuplicateSubAssembly

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SDuplicateAssemblyWindow.cpp, строка 37 · function

```
UCineAssembly * FSequenceTreeItem::GetDuplicateSubAssembly() const
```

AST · строки 37–44

```
39 Если (bIsManagedSubAssembly)
41   Возвращает Cast<UCineAssembly>(SubSection->GetSequence())
43 Возвращает nullptr
```

<a id="sym-860408"></a>

## SDuplicateAssemblyWindow::Construct

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SDuplicateAssemblyWindow.cpp, строка 46 · function

```
void SDuplicateAssemblyWindow::Construct(const FArguments & InArgs,UCineAssembly * InAssembly)
```

AST · строки 46–114

```
48 Записывает в OriginalAssembly значение InAssembly
53 Вызывает DuplicateAssembly.Reset(Cast<UCineAssembly>(StaticDuplicateObject(OriginalAssembly, GetTransientPackage(), NAME_None, RF_Transient)))
56 Если (DuplicateAssembly.IsValid())
58   Записывает в DuplicateAssembly->SourceAssembly значение OriginalAssembly
62 Вызывает OriginalAssembly->GetAssetPathAndRootFolder(OriginalAssemblyPath, OriginalAssemblyRootFolder)
63 Записывает в DuplicationPath значение OriginalAssemblyRootFolder
65 Объявляет — const FVector2D DefaultWindowSize = FVector2D(1200, 750);
67 Вызывает SWindow::Construct(SWindow::FArguments() .Title(LOCTEXT("WindowTitle", "Duplicate Assembly")) .SizingRule(ESizingRule::UserSized) .ClientSize(DefaultWindowSize) .SupportsMaximize(false) .SupportsMinimize(false) [ SNew(SBorder) .BorderImage(FCineAssemblyToolsStyle::Get().GetBrush("ProductionWizard.PanelBackground")) [ SNew(SVerticalBox) + SVerticalBox::Slot() [ SNew(SSplitter) .Orientation(Orient_Horizontal) .PhysicalSplitterHandleSize(2.0f) + SSplitter::Slot() .Value(0.65f) [ MakeSubsequencesPanel() ] + SSplitter::Slot() .Value(0.35f) [ SNew(SCineAssemblyConfigPanel, DuplicateAssembly.Get()) .HideSubAssemblies(true) ] ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SSeparator) .Orientation(Orient_Horizontal) .Thickness(2.0f) ] + SVerticalBox::Slot() .AutoHeight() [ MakeButtonsPanel() ] ] ])
```

<a id="sym-860409"></a>

## SDuplicateAssemblyWindow::MakeSubsequencesPanel

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SDuplicateAssemblyWindow.cpp, строка 116 · function

```
TSharedRef<SWidget> SDuplicateAssemblyWindow::MakeSubsequencesPanel()
```

AST · строки 116–252

```
118 Объявляет — UMovieScene* DuplicateAssemblyMovieScene = DuplicateAssembly->GetMovieScene();
119 Если (DuplicateAssemblyMovieScene)
122   Объявляет — const bool bRootIsReadOnly = DuplicateAssemblyMovieScene->IsReadOnly();
123   Вызывает DuplicateAssemblyMovieScene->SetReadOnly(false)
126   Вызывает PopulateSubsequenceTreeRecursive(DuplicateAssembly.Get(), nullptr, OriginalAssemblyPath)
128   Вызывает DuplicateAssemblyMovieScene->SetReadOnly(bRootIsReadOnly)
131 Записывает в TreeView значение SNew(STreeView<TSharedPtr<FSequenceTreeItem>>) .TreeItemsSource(&TreeItems) .SelectionMode(ESelectionMode::None) .OnGenerateRow(this, &SDuplicateAssemblyWindow::OnGenerateTreeRow) .OnGetChildren(this, &SDuplicateAssemblyWindow::OnGetChildren) .HeaderRow ( SNew(SHeaderRow) + SHeaderRow::Column(OriginalNameColumn) .DefaultLabel(LOCTEXT("OriginalNameColumn", "Original Name")) .FillWidth(0.3f) .HeaderContentPadding(FMargin(8.0f, 0.0f, 0.0f, 0.0f)) + SHeaderRow::Column(DuplicationModeColumn) .DefaultLabel(LOCTEXT("DuplicationModeColumn", "Duplication Mode")) .FillWidth(0.35f) .HeaderContentPadding(FMargin(8.0f, 0.0f, 0.0f, 0.0f)) + SHeaderRow::Column(DuplicateNameColumn) .DefaultLabel(LOCTEXT("DuplicateNameColumn", "Duplicate Name")) .FillWidth(0.35f) .HeaderContentPadding(FMargin(8.0f, 0.0f, 0.0f, 0.0f)) )
157 Перебор — for (TSharedPtr<FSequenceTreeItem>& Item : TreeItems)
159   Вызывает ExpandTreeItem(Item)
163 Объявляет — const FContentBrowserModule& ContentBrowserModule = FModuleManager::GetModuleChecked<FContentBrowserModule>("ContentBrowser");
165 Объявляет — FPathPickerConfig PathPickerConfig;
166 Записывает в PathPickerConfig.DefaultPath значение OriginalAssemblyRootFolder
167 Записывает в PathPickerConfig.OnPathSelected значение FOnPathSelected::CreateLambda([this](const FString& NewPath) { DuplicationPath = NewPath; })
172 Объявляет — TSharedRef<SWidget> PathPicker = ContentBrowserModule.Get().CreatePathPicker(PathPickerConfig);
174 Возвращает SNew(SBorder) .BorderImage(FCineAssemblyToolsStyle::Get().GetBrush("ProductionWizard.PanelBackground")) .Padding(16.0f) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 0.0f, 0.0f, 8.0f) [ SNew(STextBlock) .Text(LOCTEXT("DuplicateAssemblyTitle", "Subassemblies and Associated Assets")) .Font(FCoreStyle::GetDefaultFontStyle("Normal", 14)) ] + SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 0.0f, 0.0f, 16.0f) [ SNew(STextBlock) .Text(LOCTEXT("DuplicateAssemblyInstructions", "Choose how each Subassembly and Associated Asset will be duplicated. The path for the top-level duplicate assembly can be set below, and the properties and metadata of the duplicate assembly can be set in the panel on the right.")) .Font(FCoreStyle::GetDefaultFontStyle("Normal", 10)) .AutoWrapText(true) ] + SVerticalBox::Slot() .FillHeight(1.0f) .Padding(0.0f, 0.0f, 0.0f, 16.0f) [ TreeView.ToSharedRef() ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(0.0f, 0.0f, 16.0f, 0.0f) [ SNew(STextBlock).Text(LOCTEXT("DuplicationPath", "Duplication Path")) ] + SHorizontalBox::Slot() .FillContentWidth(1.0f) .VAlign(VAlign_Center) .Padding(0.0f, 0.0f, 8.0f, 0.0f) [ SNew(SEditableTextBox) .ToolTipText(LOCTEXT("DuplicationPathTooltip", "Destination folder for the top-level duplicate assembly. Duplicated subassemblies and associated assets are placed relative to this folder using their existing relative paths.")) .Text_Lambda([this]() { return FText::FromString(DuplicationPath); }) .OnTextCommitted_Lambda([this](const FText& InText, ETextCommit::Type InCommitType) { DuplicationPath = InText.ToString(); }) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SComboButton) .MenuContent() [ SNew(SVerticalBox) + SVerticalBox::Slot() .MaxHeight(300.0f) [ PathPicker ] ] .ButtonContent() [ SNew(SImage).Image(FCineAssemblyToolsStyle::Get().GetBrush("Icons.Folder")) ] ] ] ]
```

<a id="sym-860410"></a>

## SDuplicateAssemblyWindow::MakeSubsequencesPanel::__anon601d5d020102

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SDuplicateAssemblyWindow.cpp, строка 168 · function

```
SDuplicateAssemblyWindow::MakeSubsequencesPanel::__anon601d5d020102(const FString& NewPath)
```

Лямбда AST · строки 168–170

```
167 Захват лямбды — [this]
169 Записывает в DuplicationPath значение NewPath
```

<a id="sym-860411"></a>

## SDuplicateAssemblyWindow::MakeSubsequencesPanel::__anon601d5d020202

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SDuplicateAssemblyWindow.cpp, строка 226 · function

```
SDuplicateAssemblyWindow::MakeSubsequencesPanel::__anon601d5d020202()
```

Лямбда AST · строки 226–226

```
226 Захват лямбды — [this]
226 Возвращает FText::FromString(DuplicationPath)
```

<a id="sym-860412"></a>

## SDuplicateAssemblyWindow::MakeSubsequencesPanel::__anon601d5d020302

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SDuplicateAssemblyWindow.cpp, строка 227 · function

```
SDuplicateAssemblyWindow::MakeSubsequencesPanel::__anon601d5d020302(const FText& InText, ETextCommit::Type InCommitType)
```

Лямбда AST · строки 227–227

```
227 Захват лямбды — [this]
227 Записывает в DuplicationPath значение InText.ToString()
```

<a id="sym-860413"></a>

## SDuplicateAssemblyWindow::MakeButtonsPanel

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SDuplicateAssemblyWindow.cpp, строка 254 · function

```
TSharedRef<SWidget> SDuplicateAssemblyWindow::MakeButtonsPanel()
```

AST · строки 254–287

```
256 Возвращает SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("Brushes.Panel")) .Padding(16.0f) .HAlign(HAlign_Right) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .MinWidth(118.0f) .MaxWidth(118.0f) .VAlign(VAlign_Center) .Padding(0.0f, 0.0f, 8.0f, 0.0f) [ SNew(SButton) .Text(LOCTEXT("DuplicateButton", "Duplicate")) .ButtonStyle(FAppStyle::Get(), "PrimaryButton") .HAlign(HAlign_Center) .OnClicked(this, &SDuplicateAssemblyWindow::OnDuplicateClicked) ] + SHorizontalBox::Slot() .MinWidth(118.0f) .MaxWidth(118.0f) .VAlign(VAlign_Center) [ SNew(SButton) .Text(LOCTEXT("CancelButton", "Cancel")) .HAlign(HAlign_Center) .OnClicked(this, &SDuplicateAssemblyWindow::OnCancelClicked) ] ]
```

<a id="sym-860414"></a>

## SDuplicateAssemblyWindow::OnDuplicateClicked

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SDuplicateAssemblyWindow.cpp, строка 289 · function

```
FReply SDuplicateAssemblyWindow::OnDuplicateClicked()
```

AST · строки 289–332

```
291 Вызывает SaveDuplicationPreferences()
294 Перебор — for (TSharedPtr<FSequenceTreeItem>& Item : TreeItems)
296   Вызывает RestoreOriginalSubAssembliesRecursive(Item)
300 Перебор — for (TSharedPtr<FSequenceTreeItem>& Item : TreeItems)
302   Вызывает BuildDuplicationMapRecursive(Item)
306 Вызывает UCineAssemblyFactory::CreateConfiguredAssembly(DuplicateAssembly.Get(), DuplicationPath)
309 Вызывает DuplicateSubsequencesRecursive(DuplicateAssembly.Get())
312 Перебор — for (TSharedPtr<FSequenceTreeItem>& Item : TreeItems)
314   Вызывает ProcessAssociatedAssets(Item)
319 Вызывает UCineAssemblyFactory::PopulateLinkedMetadataRecursive(DuplicateAssembly.Get())
322 Вызывает RemoveSubsequencesRecursive(DuplicateAssembly.Get())
325 Если (UCineAssemblyEditorSubsystem* EditorSubsystem = GEditor ? GEditor->GetEditorSubsystem<UCineAssemblyEditorSubsystem>() : nullptr)
327   Вызывает EditorSubsystem->OnAssemblyDuplicated.Broadcast(DuplicateAssembly.Get(), OriginalAssembly)
330 Вызывает RequestDestroyWindow()
331 Возвращает FReply::Handled()
```

<a id="sym-860415"></a>

## SDuplicateAssemblyWindow::OnCancelClicked

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SDuplicateAssemblyWindow.cpp, строка 334 · function

```
FReply SDuplicateAssemblyWindow::OnCancelClicked()
```

AST · строки 334–338

```
336 Вызывает RequestDestroyWindow()
337 Возвращает FReply::Handled()
```

<a id="sym-860416"></a>

## SDuplicateAssemblyWindow::OnGenerateTreeRow

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SDuplicateAssemblyWindow.cpp, строка 340 · function

```
TSharedRef<ITableRow> SDuplicateAssemblyWindow::OnGenerateTreeRow(TSharedPtr<FSequenceTreeItem> TreeItem,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 340–343

```
342 Возвращает SNew(SSubsequenceDuplicationRow, OwnerTable, TreeItem, DuplicateAssembly.Get())
```

<a id="sym-860417"></a>

## SDuplicateAssemblyWindow::OnGetChildren

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SDuplicateAssemblyWindow.cpp, строка 345 · function

```
void SDuplicateAssemblyWindow::OnGetChildren(TSharedPtr<FSequenceTreeItem> TreeItem,TArray<TSharedPtr<FSequenceTreeItem>> & OutNodes)
```

Передаёт управление OutNodes.Append с аргументами TreeItem->Children. Сам вызов записан как отдельная инструкция.

AST · строки 345–348

```
347 Вызывает OutNodes.Append(TreeItem->Children)
```

<a id="sym-860418"></a>

## SDuplicateAssemblyWindow::PopulateSubsequenceTreeRecursive

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SDuplicateAssemblyWindow.cpp, строка 350 · function

```
void SDuplicateAssemblyWindow::PopulateSubsequenceTreeRecursive(UMovieSceneSequence * InSequence,TSharedPtr<FSequenceTreeItem> InItem,const FString & SourceBasePath)
```

AST · строки 350–454

```
352 Объявляет — UMovieScene* MovieScene = InSequence->GetMovieScene();
353 Если (!MovieScene)
355   Завершает вызов без значения
358 Объявляет — UCineAssembly* OwningAssembly = Cast<UCineAssembly>(InSequence);
361 Перебор — for (UMovieSceneSection* Section : MovieScene->GetAllSections())
363   Если (UMovieSceneSubSection* SubSection = Cast<UMovieSceneSubSection>(Section))
365     Если (UMovieSceneSequence* Subsequence = SubSection->GetSequence())
367       Объявляет — TSharedPtr<FSequenceTreeItem> NewItem = MakeShared<FSequenceTreeItem>();
368       Записывает в NewItem->SubSection значение SubSection
369       Записывает в NewItem->OriginalSequence значение Subsequence
370       Записывает в NewItem->Parent значение InItem
372       Записывает в NewItem->DuplicationData.DuplicateName значение Subsequence->IsA<UCineAssembly>() ? Cast<UCineAssembly>(Subsequence)->AssemblyName.Template : Subsequence->GetDisplayName().ToString()
374       Операция — InItem ? InItem->Children.Add(NewItem) : TreeItems.Add(NewItem)
377       Если (OwningAssembly && OwningAssembly->SubAssemblies.Contains(SubSection))
382         Объявляет — UCineAssembly* OriginalSubAssembly = Cast<UCineAssembly>(Subsequence);
383         Объявляет — UCineAssembly* DuplicateSubAssembly = Cast<UCineAssembly>(StaticDuplicateObject(Subsequence, GetTransientPackage(), NAME_None, RF_Transient));
385         Записывает в DuplicateSubAssembly->ParentAssembly значение OwningAssembly
388         Если (OriginalSubAssembly)
390           Объявляет — const FGuid OriginalGuid = OriginalSubAssembly->GetAssemblyGuid();
391           Объявляет — const FGuid DuplicateGuid = DuplicateSubAssembly->GetAssemblyGuid();
392           Перебор — for (TPair<FString, FGuid>& MetadataLink : OwningAssembly->MetadataLinks)
394             Если (MetadataLink.Value == OriginalGuid)
396               Записывает в MetadataLink.Value значение DuplicateGuid
401         Вызывает FCineAssemblySequencerUtilities::ReplaceSubSequence(SubSection, DuplicateSubAssembly)
403         Записывает в NewItem->OwningAssembly значение OwningAssembly
404         Записывает в NewItem->bIsManagedSubAssembly значение true
405         Записывает в NewItem->DuplicationData.DuplicationMode значение GetDuplicationPreference(DuplicateSubAssembly->AssemblyName.Template)
407       Иначе
410         Объявляет — FString SubsequencePath = FPaths::GetPath(Subsequence->GetPathName());
411         Объявляет — const FString RelativeParentPath = SourceBasePath + TEXT('/');
412         Вызывает FPaths::MakePathRelativeTo(SubsequencePath, *RelativeParentPath)
413         Записывает в NewItem->DuplicationData.RelativePath значение SubsequencePath
417       Объявляет — UMovieSceneSequence* SequenceToRecurse = SubSection->GetSequence();
418       Если (UMovieScene* SubSequenceMovieScene = SequenceToRecurse->GetMovieScene())
421         Объявляет — const bool bMovieSceneIsReadOnly = SubSequenceMovieScene->IsReadOnly();
422         Вызывает SubSequenceMovieScene->SetReadOnly(false)
425         Объявляет — const FString ChildSourceBasePath = FPaths::GetPath(Subsequence->GetPathName());
427         Вызывает PopulateSubsequenceTreeRecursive(SequenceToRecurse, NewItem, ChildSourceBasePath)
429         Вызывает SubSequenceMovieScene->SetReadOnly(bMovieSceneIsReadOnly)
436 Если (OwningAssembly)
438   Перебор — for (const FAssemblyAssociatedAssetDesc& AssetDesc : OwningAssembly->AssociatedAssets)
440     Если (AssetDesc.CreatedAsset.IsNull())
442       Переходит к следующей итерации — continue;
445     Объявляет — TSharedPtr<FSequenceTreeItem> NewItem = MakeShared<FSequenceTreeItem>();
446     Записывает в NewItem->AssociatedAssetID значение AssetDesc.AssetID
447     Записывает в NewItem->OwningAssembly значение OwningAssembly
448     Записывает в NewItem->DuplicationData.DuplicateName значение AssetDesc.AssetName.Template
449     Записывает в NewItem->Parent значение InItem
451     Операция — InItem ? InItem->Children.Add(NewItem) : TreeItems.Add(NewItem)
```

<a id="sym-860419"></a>

## SDuplicateAssemblyWindow::DuplicateSubsequencesRecursive

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SDuplicateAssemblyWindow.cpp, строка 456 · function

```
void SDuplicateAssemblyWindow::DuplicateSubsequencesRecursive(UMovieSceneSequence * InSequence)
```

AST · строки 456–515

```
458 Объявляет — UMovieScene* MovieScene = InSequence->GetMovieScene();
459 Если (!MovieScene)
461   Завершает вызов без значения
466 Объявляет — const bool bIsReadOnly = MovieScene->IsReadOnly();
467 Вызывает MovieScene->SetReadOnly(false)
469 Объявляет — IAssetTools& AssetTools = FModuleManager::GetModuleChecked<FAssetToolsModule>("AssetTools").Get();
472 Перебор — for (UMovieSceneSection* Section : MovieScene->GetAllSections())
474   Если (UMovieSceneSubSection* SubSection = Cast<UMovieSceneSubSection>(Section))
476     Если (UMovieSceneSequence* Subsequence = SubSection->GetSequence())
480       Если (const FSubsequenceDuplicationData* DuplicationData = SubsequenceDuplicationData.Find(Subsequence))
482         Если (DuplicationData->DuplicationMode == ECineAssemblyDuplicationMode::DuplicateOriginal)
484           Объявляет — const FString ResolvedName = UCineAssemblyNamingTokens::GetResolvedText(DuplicationData->DuplicateName, DuplicateAssembly.Get()).ToString();
487           Объявляет — const FString ParentAssetPath = FPaths::GetPath(InSequence->GetPathName());
488           Объявляет — FString DesiredAssetName = ParentAssetPath / DuplicationData->RelativePath / ResolvedName;
489           Вызывает FPaths::CollapseRelativeDirectories(DesiredAssetName)
491           Объявляет — FString UniquePackageName;
492           Объявляет — FString UniqueAssetName;
493           Вызывает AssetTools.CreateUniqueAssetName(DesiredAssetName, TEXT(""), UniquePackageName, UniqueAssetName)
495           Объявляет — const FString DestinationFolder = FPaths::GetPath(UniquePackageName);
496           Объявляет — UMovieSceneSequence* DuplicateSubsequence = Cast<UMovieSceneSequence>(AssetTools.DuplicateAsset(UniqueAssetName, DestinationFolder, Subsequence));
498           Если (DuplicateSubsequence)
500             Вызывает FCineAssemblySequencerUtilities::ReplaceSubSequence(SubSection, DuplicateSubsequence)
502             Вызывает SubsequenceDuplicationData.Add(DuplicateSubsequence, *DuplicationData)
503             Вызывает SubsequenceDuplicationData.Remove(Subsequence)
508       Вызывает DuplicateSubsequencesRecursive(SubSection->GetSequence())
514 Вызывает MovieScene->SetReadOnly(bIsReadOnly)
```

<a id="sym-860420"></a>

## SDuplicateAssemblyWindow::RemoveSubsequencesRecursive

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SDuplicateAssemblyWindow.cpp, строка 517 · function

```
void SDuplicateAssemblyWindow::RemoveSubsequencesRecursive(UMovieSceneSequence * Sequence)
```

AST · строки 517–580

```
519 Объявляет — UMovieScene* MovieScene = Sequence->GetMovieScene();
520 Если (!MovieScene)
522   Завершает вызов без значения
525 Объявляет — TArray<UMovieSceneTrack*> TracksToRemove;
528 Перебор — for (UMovieSceneTrack* Track : MovieScene->GetTracks())
530   Если (UMovieSceneSubTrack* SubTrack = Cast<UMovieSceneSubTrack>(Track))
532     Объявляет — TArray<UMovieSceneSection*> SectionsToRemove;
534     Перебор — for (UMovieSceneSection* Section : SubTrack->GetAllSections())
536       Если (UMovieSceneSubSection* SubSection = Cast<UMovieSceneSubSection>(Section))
538         Если (UMovieSceneSequence* Subsequence = SubSection->GetSequence())
540           Объявляет — const FSubsequenceDuplicationData* DuplicationData = SubsequenceDuplicationData.Find(Subsequence);
541           Если (!DuplicationData)
543             Переходит к следующей итерации — continue;
545           Если (DuplicationData->DuplicationMode == ECineAssemblyDuplicationMode::Remove)
547             Вызывает SectionsToRemove.Add(SubSection)
549           Иначе
551             Вызывает RemoveSubsequencesRecursive(Subsequence)
557     Перебор — for (UMovieSceneSection* Section : SectionsToRemove)
559       Вызывает SubTrack->Modify()
560       Вызывает SubTrack->RemoveSection(*Section)
564     Если (SubTrack->IsEmpty())
566       Вызывает TracksToRemove.Add(SubTrack)
571 Перебор — for (UMovieSceneTrack* Track : TracksToRemove)
573   Вызывает MovieScene->RemoveTrack(*Track)
576 Объявляет — TArray<UMovieSceneFolder*> RootFolders;
577 Вызывает MovieScene->GetRootFolders(RootFolders)
579 Вызывает RemoveTracksFromFoldersRecursive(RootFolders, TracksToRemove)
```

<a id="sym-860421"></a>

## SDuplicateAssemblyWindow::RemoveTracksFromFoldersRecursive

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SDuplicateAssemblyWindow.cpp, строка 582 · function

```
void SDuplicateAssemblyWindow::RemoveTracksFromFoldersRecursive(TArrayView<UMovieSceneFolder * const> Folders,const TArray<UMovieSceneTrack * > & TracksToRemove)
```

AST · строки 582–593

```
584 Перебор — for (UMovieSceneFolder* Folder : Folders)
586   Перебор — for (UMovieSceneTrack* Track : TracksToRemove)
588     Вызывает Folder->RemoveChildTrack(Track)
591   Вызывает RemoveTracksFromFoldersRecursive(Folder->GetChildFolders(), TracksToRemove)
```

<a id="sym-860422"></a>

## SDuplicateAssemblyWindow::RestoreOriginalSubAssembliesRecursive

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SDuplicateAssemblyWindow.cpp, строка 595 · function

```
void SDuplicateAssemblyWindow::RestoreOriginalSubAssembliesRecursive(const TSharedPtr<FSequenceTreeItem> & InItem)
```

AST · строки 595–606

```
597 Если (InItem->bIsManagedSubAssembly && InItem->DuplicationData.DuplicationMode != ECineAssemblyDuplicationMode::DuplicateOriginal && InItem->OriginalSequence.IsValid())
599   Вызывает FCineAssemblySequencerUtilities::ReplaceSubSequence(InItem->SubSection, InItem->OriginalSequence.Get())
602 Перебор — for (const TSharedPtr<FSequenceTreeItem>& Child : InItem->Children)
604   Вызывает RestoreOriginalSubAssembliesRecursive(Child)
```

<a id="sym-860423"></a>

## SDuplicateAssemblyWindow::BuildDuplicationMapRecursive

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SDuplicateAssemblyWindow.cpp, строка 608 · function

```
void SDuplicateAssemblyWindow::BuildDuplicationMapRecursive(const TSharedPtr<FSequenceTreeItem> InItem)
```

AST · строки 608–622

```
612 Объявляет — const bool bIsAlreadyDuplicated = InItem->bIsManagedSubAssembly && (InItem->DuplicationData.DuplicationMode == ECineAssemblyDuplicationMode::DuplicateOriginal);
613 Если (!bIsAlreadyDuplicated && !InItem->AssociatedAssetID.IsValid() && InItem->OriginalSequence.IsValid())
615   Вызывает SubsequenceDuplicationData.Add(InItem->OriginalSequence.Get(), InItem->DuplicationData)
618 Перебор — for (const TSharedPtr<FSequenceTreeItem>& Child : InItem->Children)
620   Вызывает BuildDuplicationMapRecursive(Child)
```

<a id="sym-860424"></a>

## SDuplicateAssemblyWindow::ExpandTreeItem

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SDuplicateAssemblyWindow.cpp, строка 624 · function

```
void SDuplicateAssemblyWindow::ExpandTreeItem(TSharedPtr<FSequenceTreeItem> InItem) const
```

AST · строки 624–632

```
626 Вызывает TreeView->SetItemExpansion(InItem, true)
628 Перебор — for (TSharedPtr<FSequenceTreeItem>& Child : InItem->Children)
630   Вызывает ExpandTreeItem(Child)
```

<a id="sym-860425"></a>

## SDuplicateAssemblyWindow::SaveDuplicationPreferences

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SDuplicateAssemblyWindow.cpp, строка 634 · function

```
void SDuplicateAssemblyWindow::SaveDuplicationPreferences() const
```

AST · строки 634–646

```
636 Объявляет — const UCineAssemblySchema* Schema = DuplicateAssembly->GetSchema();
637 Если (Schema && GConfig)
639   Объявляет — const FString SectionName = DuplicationPreferenceSection + Schema->SchemaName;
641   Перебор — for (const TSharedPtr<FSequenceTreeItem>& Item : TreeItems)
643     Вызывает SaveDuplicationPreferencesRecursive(Item, SectionName)
```

<a id="sym-860426"></a>

## SDuplicateAssemblyWindow::SaveDuplicationPreferencesRecursive

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SDuplicateAssemblyWindow.cpp, строка 648 · function

```
void SDuplicateAssemblyWindow::SaveDuplicationPreferencesRecursive(const TSharedPtr<FSequenceTreeItem> & InItem,const FString & SectionName) const
```

AST · строки 648–665

```
650 Если (UCineAssembly* DuplicateSubAssembly = InItem->GetDuplicateSubAssembly())
653   Объявляет — FString TemplateName = DuplicateSubAssembly->AssemblyName.Template;
654   Записывает в TemplateName значение TemplateName.Replace(TEXT("{"), TEXT(""))
655   Записывает в TemplateName значение TemplateName.Replace(TEXT("}"), TEXT(""))
657   Объявляет — const int32 Value = static_cast<int32>(InItem->DuplicationData.DuplicationMode);
658   Вызывает GConfig->SetInt(*SectionName, *TemplateName, Value, GEditorPerProjectIni)
661 Перебор — for (const TSharedPtr<FSequenceTreeItem>& Child : InItem->Children)
663   Вызывает SaveDuplicationPreferencesRecursive(Child, SectionName)
```

<a id="sym-860427"></a>

## SDuplicateAssemblyWindow::GetDuplicationPreference

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SDuplicateAssemblyWindow.cpp, строка 667 · function

```
ECineAssemblyDuplicationMode SDuplicateAssemblyWindow::GetDuplicationPreference(const FString & SubAssemblyName) const
```

AST · строки 667–686

```
669 Объявляет — const UCineAssemblySchema* Schema = DuplicateAssembly->GetSchema();
670 Если (Schema && GConfig)
672   Объявляет — const FString SectionName = DuplicationPreferenceSection + Schema->SchemaName;
675   Объявляет — FString TemplateName = SubAssemblyName;
676   Записывает в TemplateName значение TemplateName.Replace(TEXT("{"), TEXT(""))
677   Записывает в TemplateName значение TemplateName.Replace(TEXT("}"), TEXT(""))
679   Объявляет — int32 Value = 0;
680   Вызывает GConfig->GetInt(*SectionName, *TemplateName, Value, GEditorPerProjectIni)
682   Возвращает static_cast<ECineAssemblyDuplicationMode>(Value)
685 Возвращает ECineAssemblyDuplicationMode::DuplicateOriginal
```

<a id="sym-860428"></a>

## SDuplicateAssemblyWindow::ProcessAssociatedAssets

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SDuplicateAssemblyWindow.cpp, строка 688 · function

```
void SDuplicateAssemblyWindow::ProcessAssociatedAssets(const TSharedPtr<FSequenceTreeItem> & InItem)
```

AST · строки 688–727

```
690 Если (InItem->AssociatedAssetID.IsValid())
692   Объявляет — UCineAssembly* Assembly = InItem->OwningAssembly.Get();
693   Если (!Assembly)
695     Завершает вызов без значения
698   Объявляет — FAssemblyAssociatedAssetDesc* AssetDesc = Algo::FindBy(Assembly->AssociatedAssets, InItem->AssociatedAssetID, &FAssemblyAssociatedAssetDesc::AssetID);
699   Если (!AssetDesc)
701     Завершает вызов без значения
704   Выбор ветви — switch (InItem->DuplicationData.DuplicationMode)
706     Ветка ECineAssemblyDuplicationMode::DuplicateOriginal
707       Вызывает UCineAssemblyFactory::DuplicateAssociatedAsset(Assembly, *AssetDesc)
708       Выходит из ближайшего цикла или switch — break;
710     Ветка ECineAssemblyDuplicationMode::MaintainReference
712       Выходит из ближайшего цикла или switch — break;
714     Ветка ECineAssemblyDuplicationMode::Remove
715       Записывает в AssetDesc->CreatedAsset значение nullptr
716       Выходит из ближайшего цикла или switch — break;
718     Ветка default
719       Вызывает checkNoEntry()
723 Перебор — for (const TSharedPtr<FSequenceTreeItem>& Child : InItem->Children)
725   Вызывает ProcessAssociatedAssets(Child)
```

<a id="sym-860429"></a>

## SSubsequenceDuplicationRow::Construct

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SDuplicateAssemblyWindow.cpp, строка 729 · function

```
void SSubsequenceDuplicationRow::Construct(const FArguments & Args,const TSharedRef<STableViewBase> & OwnerTableView,const TSharedPtr<FSequenceTreeItem> & InTreeItem,UCineAssembly * DuplicateAssembly)
```

AST · строки 729–763

```
731 Записывает в TreeItem значение InTreeItem
733 Если (TreeItem->AssociatedAssetID.IsValid() && TreeItem->OwningAssembly.IsValid())
735   Если (const FAssemblyAssociatedAssetDesc* AssetDesc = Algo::FindBy(TreeItem->OwningAssembly->AssociatedAssets, TreeItem->AssociatedAssetID, &FAssemblyAssociatedAssetDesc::AssetID))
737     Записывает в ItemClass значение AssetDesc->AssetClass.LoadSynchronous()
741 Записывает в NamingTokenContext значение TStrongObjectPtr<UCineAssemblyNamingTokensContext>(NewObject<UCineAssemblyNamingTokensContext>())
743 Если (UCineAssembly* DuplicateSubAssembly = TreeItem->GetDuplicateSubAssembly())
745   Записывает в NamingTokenContext->Assembly значение DuplicateSubAssembly
747 Иначе
747   Если (TreeItem->AssociatedAssetID.IsValid())
749     Записывает в NamingTokenContext->Assembly значение TreeItem->OwningAssembly.Get()
751   Иначе
753     Записывает в NamingTokenContext->Assembly значение DuplicateAssembly
756 Вызывает FilterArgs.AdditionalNamespacesToInclude.Add(UCineAssemblyNamingTokens::TokenNamespace)
758 Объявляет — FSuperRowType::FArguments StyleArguments = FSuperRowType::FArguments() .Padding(FMargin(4.0f, 8.0f)) .Style(&FAppStyle::Get().GetWidgetStyle<FTableRowStyle>("TableView.AlternatingRow"));
762 Вызывает SMultiColumnTableRow<TSharedPtr<FSequenceTreeItem>>::Construct(StyleArguments, OwnerTableView)
```

<a id="sym-860430"></a>

## SSubsequenceDuplicationRow::GenerateWidgetForColumn

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SDuplicateAssemblyWindow.cpp, строка 765 · function

```
TSharedRef<SWidget> SSubsequenceDuplicationRow::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 765–781

```
767 Если (ColumnName == SDuplicateAssemblyWindow::OriginalNameColumn)
769   Возвращает MakeOriginalNameWidget()
771 Иначе
771   Если (ColumnName == SDuplicateAssemblyWindow::DuplicationModeColumn)
773     Возвращает MakeDuplicationModeWidget()
775   Иначе
775     Если (ColumnName == SDuplicateAssemblyWindow::DuplicateNameColumn)
777       Возвращает MakeDuplicateNameWidget()
780 Возвращает SNullWidget::NullWidget
```

<a id="sym-860431"></a>

## SSubsequenceDuplicationRow::MakeOriginalNameWidget

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SDuplicateAssemblyWindow.cpp, строка 783 · function

```
TSharedRef<SWidget> SSubsequenceDuplicationRow::MakeOriginalNameWidget()
```

AST · строки 783–808

```
785 Возвращает SNew(SHorizontalBox) // The first column gets the expander / indent for children items in the tree view + SHorizontalBox::Slot() .AutoWidth() [ SNew(SExpanderArrow, SharedThis(this)).IndentAmount(12) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(8.0f, 0.0f, 0.0f, 0.0f) [ SNew(SImage).Image(this, &SSubsequenceDuplicationRow::GetOriginalNameIcon) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(8.0f, 0.0f, 0.0f, 0.0f) [ SNew(STextBlock).Text(this, &SSubsequenceDuplicationRow::GetOriginalDisplayName) ]
```

<a id="sym-860432"></a>

## SSubsequenceDuplicationRow::MakeDuplicationModeWidget

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SDuplicateAssemblyWindow.cpp, строка 810 · function

```
TSharedRef<SWidget> SSubsequenceDuplicationRow::MakeDuplicationModeWidget()
```

AST · строки 810–870

```
812 Объявляет — FMenuBuilder DuplicationModeMenu(true, nullptr);
814 Объявляет — auto AddEntryForDuplicationMode = [this, &DuplicationModeMenu](ECineAssemblyDuplicationMode DuplicationMode, const FText& Tooltip) { DuplicationModeMenu.AddMenuEntry( GetDuplicationModeDisplayName(DuplicationMode), Tooltip, FSlateIcon(), FUIAction(FExecuteAction::CreateSP(this, &SSubsequenceDuplicationRow::SetDuplicationModeRecursive, TreeItem, DuplicationMode)), NAME_None, EUserInterfaceActionType::Button ); };
826 Вызывает AddEntryForDuplicationMode(ECineAssemblyDuplicationMode::DuplicateOriginal, LOCTEXT("DuplicateOriginalTooltip", "Create a new asset duplicated from the original."))
828 Вызывает AddEntryForDuplicationMode(ECineAssemblyDuplicationMode::MaintainReference, LOCTEXT("MaintainReferenceTooltip", "Reference the original asset (no new asset is created)."))
830 Вызывает AddEntryForDuplicationMode(ECineAssemblyDuplicationMode::Remove, LOCTEXT("RemoveTooltip", "Do not include this item in the duplicated assembly."))
834 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.0f) .Padding(4.0f, 0.0f, 16.0f, 0.0f) [ SNew(SComboButton) .MenuContent() [ DuplicationModeMenu.MakeWidget() ] .ButtonContent() [ SNew(STextBlock).Text_Lambda([this]() { return GetDuplicationModeDisplayName(TreeItem->DuplicationData.DuplicationMode); }) ] .IsEnabled_Lambda([this]() { // Disable the duplication mode widget if the parent is MaintainReference or Remove (since the value should be locked to match the parent) if (TSharedPtr<FSequenceTreeItem> ParentPinned = TreeItem->Parent.Pin()) { return ParentPinned->DuplicationData.DuplicationMode == ECineAssemblyDuplicationMode::DuplicateOriginal; } return true; }) .ToolTipText_Lambda([this]() { if (TSharedPtr<FSequenceTreeItem> ParentPinned = TreeItem->Parent.Pin()) { if (ParentPinned->DuplicationData.DuplicationMode != ECineAssemblyDuplicationMode::DuplicateOriginal) { return LOCTEXT("DuplicationModeLockedTooltip", "Locked to match parent's duplication mode."); } } return FText::GetEmpty(); }) ]
```

<a id="sym-860433"></a>

## SSubsequenceDuplicationRow::MakeDuplicationModeWidget::__anon601d5d020402

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SDuplicateAssemblyWindow.cpp, строка 815 · function

```
SSubsequenceDuplicationRow::MakeDuplicationModeWidget::__anon601d5d020402(ECineAssemblyDuplicationMode DuplicationMode, const FText& Tooltip)
```

Лямбда AST · строки 815–824

```
814 Захват лямбды — [this, &DuplicationModeMenu]
816 Вызывает DuplicationModeMenu.AddMenuEntry( GetDuplicationModeDisplayName(DuplicationMode), Tooltip, FSlateIcon(), FUIAction(FExecuteAction::CreateSP(this, &SSubsequenceDuplicationRow::SetDuplicationModeRecursive, TreeItem, DuplicationMode)), NAME_None, EUserInterfaceActionType::Button )
```

<a id="sym-860434"></a>

## SSubsequenceDuplicationRow::MakeDuplicationModeWidget::__anon601d5d020502

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SDuplicateAssemblyWindow.cpp, строка 847 · function

```
SSubsequenceDuplicationRow::MakeDuplicationModeWidget::__anon601d5d020502()
```

Лямбда AST · строки 847–847

```
847 Захват лямбды — [this]
847 Возвращает GetDuplicationModeDisplayName(TreeItem->DuplicationData.DuplicationMode)
```

<a id="sym-860435"></a>

## SSubsequenceDuplicationRow::MakeDuplicationModeWidget::__anon601d5d020602

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SDuplicateAssemblyWindow.cpp, строка 850 · function

```
SSubsequenceDuplicationRow::MakeDuplicationModeWidget::__anon601d5d020602()
```

Лямбда AST · строки 850–857

```
849 Захват лямбды — [this]
852 Если (TSharedPtr<FSequenceTreeItem> ParentPinned = TreeItem->Parent.Pin())
854   Возвращает ParentPinned->DuplicationData.DuplicationMode == ECineAssemblyDuplicationMode::DuplicateOriginal
856 Возвращает true
```

<a id="sym-860436"></a>

## SSubsequenceDuplicationRow::MakeDuplicationModeWidget::__anon601d5d020702

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SDuplicateAssemblyWindow.cpp, строка 859 · function

```
SSubsequenceDuplicationRow::MakeDuplicationModeWidget::__anon601d5d020702()
```

Лямбда AST · строки 859–868

```
858 Захват лямбды — [this]
860 Если (TSharedPtr<FSequenceTreeItem> ParentPinned = TreeItem->Parent.Pin())
862   Если (ParentPinned->DuplicationData.DuplicationMode != ECineAssemblyDuplicationMode::DuplicateOriginal)
864     Возвращает LOCTEXT("DuplicationModeLockedTooltip", "Locked to match parent's duplication mode.")
867 Возвращает FText::GetEmpty()
```

<a id="sym-860437"></a>

## SSubsequenceDuplicationRow::MakeDuplicateNameWidget

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SDuplicateAssemblyWindow.cpp, строка 872 · function

```
TSharedRef<SWidget> SSubsequenceDuplicationRow::MakeDuplicateNameWidget()
```

AST · строки 872–899

```
874 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.0f) .Padding(10.0f, 0.0f, 16.0f, 0.0f) [ SNew(SNamingTokensEditableTextBox) .Contexts({ NamingTokenContext.Get() }) .FilterArgs(FilterArgs) .EvaluationFrequency(1.0f) .ShowUnsetTokenWarning(true) .IsReadOnly_Lambda([this]() { return TreeItem->DuplicationData.DuplicationMode != ECineAssemblyDuplicationMode::DuplicateOriginal; }) .Visibility_Lambda([this]() { return (TreeItem->DuplicationData.DuplicationMode != ECineAssemblyDuplicationMode::Remove) ? EVisibility::Visible : EVisibility::Hidden; }) .Text(this, &SSubsequenceDuplicationRow::GetDuplicateDisplayName) .OnTextCommitted(this, &SSubsequenceDuplicationRow::OnSubsequenceNameCommitted) .OnTokenizedTextEvaluated(this, &SSubsequenceDuplicationRow::OnSubsequenceTokenTextEvaluated) .OnValidateTokenizedText(this, &SSubsequenceDuplicationRow::ValidateSubsequenceName) .OnValidateResolvedText(this, &SSubsequenceDuplicationRow::ValidateSubsequenceName) ]
```

<a id="sym-860438"></a>

## SSubsequenceDuplicationRow::MakeDuplicateNameWidget::__anon601d5d020802

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SDuplicateAssemblyWindow.cpp, строка 886 · function

```
SSubsequenceDuplicationRow::MakeDuplicateNameWidget::__anon601d5d020802()
```

Лямбда AST · строки 886–888

```
885 Захват лямбды — [this]
887 Возвращает TreeItem->DuplicationData.DuplicationMode != ECineAssemblyDuplicationMode::DuplicateOriginal
```

<a id="sym-860439"></a>

## SSubsequenceDuplicationRow::MakeDuplicateNameWidget::__anon601d5d020902

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SDuplicateAssemblyWindow.cpp, строка 890 · function

```
SSubsequenceDuplicationRow::MakeDuplicateNameWidget::__anon601d5d020902()
```

Лямбда AST · строки 890–892

```
889 Захват лямбды — [this]
891 Возвращает (TreeItem->DuplicationData.DuplicationMode != ECineAssemblyDuplicationMode::Remove) ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-860440"></a>

## SSubsequenceDuplicationRow::GetDuplicationModeDisplayName

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SDuplicateAssemblyWindow.cpp, строка 901 · function

```
FText SSubsequenceDuplicationRow::GetDuplicationModeDisplayName(ECineAssemblyDuplicationMode DuplicationMode) const
```

AST · строки 901–914

```
903 Выбор ветви — switch (DuplicationMode)
905   Ветка ECineAssemblyDuplicationMode::DuplicateOriginal
906     Возвращает LOCTEXT("DuplicateOriginalDisplayName", "Duplicate Original")
907   Ветка ECineAssemblyDuplicationMode::MaintainReference
908     Возвращает LOCTEXT("MaintainReferenceDisplayName", "Maintain Reference")
909   Ветка ECineAssemblyDuplicationMode::Remove
910     Возвращает LOCTEXT("RemoveDisplayName", "Remove")
913 Возвращает FText::GetEmpty()
```

<a id="sym-860441"></a>

## SSubsequenceDuplicationRow::SetDuplicationModeRecursive

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SDuplicateAssemblyWindow.cpp, строка 916 · function

```
void SSubsequenceDuplicationRow::SetDuplicationModeRecursive(TSharedPtr<FSequenceTreeItem> InItem,ECineAssemblyDuplicationMode Mode)
```

AST · строки 916–927

```
918 Записывает в InItem->DuplicationData.DuplicationMode значение Mode
920 Если (Mode != ECineAssemblyDuplicationMode::DuplicateOriginal)
922   Перебор — for (TSharedPtr<FSequenceTreeItem>& Child : InItem->Children)
924     Вызывает SetDuplicationModeRecursive(Child, Mode)
```

<a id="sym-860442"></a>

## SSubsequenceDuplicationRow::GetOriginalNameIcon

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SDuplicateAssemblyWindow.cpp, строка 929 · function

```
const FSlateBrush * SSubsequenceDuplicationRow::GetOriginalNameIcon() const
```

AST · строки 929–936

```
931 Если (ItemClass)
933   Возвращает FSlateIconFinder::FindIconBrushForClass(ItemClass)
935 Возвращает FCineAssemblyToolsStyle::Get().GetBrush("Icons.Sequencer")
```

<a id="sym-860443"></a>

## SSubsequenceDuplicationRow::GetOriginalDisplayName

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SDuplicateAssemblyWindow.cpp, строка 938 · function

```
FText SSubsequenceDuplicationRow::GetOriginalDisplayName() const
```

AST · строки 938–955

```
940 Если (TreeItem->AssociatedAssetID.IsValid() && TreeItem->OwningAssembly.IsValid())
942   Если (const FAssemblyAssociatedAssetDesc* AssetDesc = Algo::FindBy(TreeItem->OwningAssembly->AssociatedAssets, TreeItem->AssociatedAssetID, &FAssemblyAssociatedAssetDesc::AssetID))
944     Возвращает FText::FromString(AssetDesc->CreatedAsset.GetAssetName())
946   Возвращает FText::GetEmpty()
949 Если (TreeItem->OriginalSequence.IsValid())
951   Возвращает TreeItem->OriginalSequence->GetDisplayName()
954 Возвращает FText::GetEmpty()
```

<a id="sym-860444"></a>

## SSubsequenceDuplicationRow::GetDuplicateDisplayName

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SDuplicateAssemblyWindow.cpp, строка 957 · function

```
FText SSubsequenceDuplicationRow::GetDuplicateDisplayName() const
```

AST · строки 957–979

```
959 Если (TreeItem->DuplicationData.DuplicationMode == ECineAssemblyDuplicationMode::DuplicateOriginal)
961   Возвращает FText::FromString(TreeItem->DuplicationData.DuplicateName)
964 Если (TreeItem->AssociatedAssetID.IsValid() && TreeItem->OwningAssembly.IsValid())
966   Если (const FAssemblyAssociatedAssetDesc* AssetDesc = Algo::FindBy(TreeItem->OwningAssembly->AssociatedAssets, TreeItem->AssociatedAssetID, &FAssemblyAssociatedAssetDesc::AssetID))
968     Возвращает FText::FromString(AssetDesc->AssetName.Template)
970   Возвращает FText::GetEmpty()
973 Если (TreeItem->OriginalSequence.IsValid())
975   Возвращает TreeItem->OriginalSequence->GetDisplayName()
978 Возвращает FText::GetEmpty()
```

<a id="sym-860445"></a>

## SSubsequenceDuplicationRow::OnSubsequenceNameCommitted

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SDuplicateAssemblyWindow.cpp, строка 981 · function

```
void SSubsequenceDuplicationRow::OnSubsequenceNameCommitted(const FText & InText,ETextCommit::Type InCommitType)
```

AST · строки 981–997

```
983 Записывает в TreeItem->DuplicationData.DuplicateName значение InText.ToString()
985 Если (UCineAssembly* DuplicateSubAssembly = TreeItem->GetDuplicateSubAssembly())
987   Записывает в DuplicateSubAssembly->AssemblyName.Template значение InText.ToString()
989 Иначе
989   Если (TreeItem->AssociatedAssetID.IsValid() && TreeItem->OwningAssembly.IsValid())
992     Если (FAssemblyAssociatedAssetDesc* AssetDesc = Algo::FindBy(TreeItem->OwningAssembly->AssociatedAssets, TreeItem->AssociatedAssetID, &FAssemblyAssociatedAssetDesc::AssetID))
994       Записывает в AssetDesc->AssetName.Template значение InText.ToString()
```

<a id="sym-860446"></a>

## SSubsequenceDuplicationRow::OnSubsequenceTokenTextEvaluated

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SDuplicateAssemblyWindow.cpp, строка 999 · function

```
void SSubsequenceDuplicationRow::OnSubsequenceTokenTextEvaluated(const FText & InText)
```

AST · строки 999–1005

```
1001 Если (UCineAssembly* DuplicateSubAssembly = TreeItem->GetDuplicateSubAssembly())
1003   Записывает в DuplicateSubAssembly->AssemblyName.Resolved значение InText
```

<a id="sym-860447"></a>

## SSubsequenceDuplicationRow::ValidateSubsequenceName

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SDuplicateAssemblyWindow.cpp, строка 1007 · function

```
bool SSubsequenceDuplicationRow::ValidateSubsequenceName(const FText & InText,FText & OutErrorMessage) const
```

AST с фрагментами · строки 1007–1024

```
1011 Объявляет — FString InvalidCharacters = INVALID_OBJECTNAME_CHARACTERS INVALID_LONGPACKAGE_CHARACTERS;
1014 Записывает в InvalidCharacters значение InvalidCharacters.Replace(TEXT("{}"), TEXT(""))
1015 Записывает в InvalidCharacters значение InvalidCharacters.Replace(TEXT(":"), TEXT(""))
1017 Объявляет — const FString PotentialName = InText.ToString();
1018 Если (!FName::IsValidXName(PotentialName, InvalidCharacters, &OutErrorMessage))
1020   Возвращает false
1023 Возвращает true
```

<a id="sym-860448"></a>

## FSequenceTreeItem::GetDuplicateSubAssembly

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SDuplicateAssemblyWindow.h, строка 69 · prototype

```
UCineAssembly * FSequenceTreeItem::GetDuplicateSubAssembly() const
```

[Разбор связанной реализации](symbols-0861.md#sym-860407)

Комментарий исходника

```
If this tree item is a managed SubAssembly, returns the duplicate SubAssembly in the SubSection. Otherwise, returns nullptr
```

<a id="sym-860449"></a>

## SSubsequenceDuplicationRow::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SDuplicateAssemblyWindow.h, строка 77 · function

```
SSubsequenceDuplicationRow::SLATE_BEGIN_ARGS(SSubsequenceDuplicationRow)
```

AST · строки 77–77

```
77 Пустое тело функции.
```

<a id="sym-860450"></a>

## SSubsequenceDuplicationRow::SLATE_END_ARGS

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SDuplicateAssemblyWindow.h, строка 78 · prototype

```
SSubsequenceDuplicationRow::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-860451"></a>

## SSubsequenceDuplicationRow::GenerateWidgetForColumn

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SDuplicateAssemblyWindow.h, строка 83 · prototype

```
TSharedRef<SWidget> SSubsequenceDuplicationRow::GenerateWidgetForColumn(const FName & ColumnName)
```

[Разбор связанной реализации](symbols-0861.md#sym-860430)

Комментарий исходника

```
Creates the widget for this row for the specified column
```

<a id="sym-860452"></a>

## SSubsequenceDuplicationRow::MakeOriginalNameWidget

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SDuplicateAssemblyWindow.h, строка 87 · prototype

```
TSharedRef<SWidget> SSubsequenceDuplicationRow::MakeOriginalNameWidget()
```

[Разбор связанной реализации](symbols-0861.md#sym-860431)

Комментарий исходника

```
Make the widget for each column
```

<a id="sym-860453"></a>

## SSubsequenceDuplicationRow::MakeDuplicationModeWidget

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SDuplicateAssemblyWindow.h, строка 88 · prototype

```
TSharedRef<SWidget> SSubsequenceDuplicationRow::MakeDuplicationModeWidget()
```

[Разбор связанной реализации](symbols-0861.md#sym-860432)

<a id="sym-860454"></a>

## SSubsequenceDuplicationRow::MakeDuplicateNameWidget

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SDuplicateAssemblyWindow.h, строка 89 · prototype

```
TSharedRef<SWidget> SSubsequenceDuplicationRow::MakeDuplicateNameWidget()
```

[Разбор связанной реализации](symbols-0861.md#sym-860437)

<a id="sym-860455"></a>

## SSubsequenceDuplicationRow::GetOriginalNameIcon

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SDuplicateAssemblyWindow.h, строка 92 · prototype

```
const FSlateBrush * SSubsequenceDuplicationRow::GetOriginalNameIcon() const
```

[Разбор связанной реализации](symbols-0861.md#sym-860442)

Комментарий исходника

```
Returns the icon brush for the original name column
```

<a id="sym-860456"></a>

## SSubsequenceDuplicationRow::GetOriginalDisplayName

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SDuplicateAssemblyWindow.h, строка 95 · prototype

```
FText SSubsequenceDuplicationRow::GetOriginalDisplayName() const
```

[Разбор связанной реализации](symbols-0861.md#sym-860443)

Комментарий исходника

```
Returns the display name for the original name column
```

<a id="sym-860457"></a>

## SSubsequenceDuplicationRow::GetDuplicateDisplayName

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SDuplicateAssemblyWindow.h, строка 98 · prototype

```
FText SSubsequenceDuplicationRow::GetDuplicateDisplayName() const
```

[Разбор связанной реализации](symbols-0861.md#sym-860444)

Комментарий исходника

```
Returns the display name for the duplicate name column (varies by duplication mode)
```

<a id="sym-860458"></a>

## SSubsequenceDuplicationRow::SetDuplicationModeRecursive

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SDuplicateAssemblyWindow.h, строка 101 · prototype

```
void SSubsequenceDuplicationRow::SetDuplicationModeRecursive(TSharedPtr<FSequenceTreeItem> InItem,ECineAssemblyDuplicationMode Mode)
```

[Разбор связанной реализации](symbols-0861.md#sym-860441)

Комментарий исходника

```
Updates the duplication mode for the input tree item, and potentially its children
```

<a id="sym-860459"></a>

## SSubsequenceDuplicationRow::OnSubsequenceNameCommitted

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SDuplicateAssemblyWindow.h, строка 104 · prototype

```
void SSubsequenceDuplicationRow::OnSubsequenceNameCommitted(const FText & InText,ETextCommit::Type InCommitType)
```

[Разбор связанной реализации](symbols-0861.md#sym-860445)

Комментарий исходника

```
Updates the subsequence template name associated with this tree row
```

<a id="sym-860460"></a>

## SSubsequenceDuplicationRow::OnSubsequenceTokenTextEvaluated

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SDuplicateAssemblyWindow.h, строка 107 · prototype

```
void SSubsequenceDuplicationRow::OnSubsequenceTokenTextEvaluated(const FText & InText)
```

[Разбор связанной реализации](symbols-0861.md#sym-860446)

Комментарий исходника

```
Updates the subsequence resolved name after the token text was evaluated
```

<a id="sym-860461"></a>

## SSubsequenceDuplicationRow::ValidateSubsequenceName

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SDuplicateAssemblyWindow.h, строка 110 · prototype

```
bool SSubsequenceDuplicationRow::ValidateSubsequenceName(const FText & InText,FText & OutErrorMessage) const
```

[Разбор связанной реализации](symbols-0861.md#sym-860447)

Комментарий исходника

```
Validates the user input text for the subsequence name
```

<a id="sym-860462"></a>

## SSubsequenceDuplicationRow::GetDuplicationModeDisplayName

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SDuplicateAssemblyWindow.h, строка 113 · prototype

```
FText SSubsequenceDuplicationRow::GetDuplicationModeDisplayName(ECineAssemblyDuplicationMode DuplicationMode) const
```

[Разбор связанной реализации](symbols-0861.md#sym-860440)

Комментарий исходника

```
Get the display name of the input duplication mode
```

<a id="sym-860463"></a>

## SDuplicateAssemblyWindow::SDuplicateAssemblyWindow

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SDuplicateAssemblyWindow.h, строка 133 · prototype

```
SDuplicateAssemblyWindow::SDuplicateAssemblyWindow()
```

Явное объявление · строки 133–133

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-860464"></a>

## SDuplicateAssemblyWindow::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SDuplicateAssemblyWindow.h, строка 135 · function

```
SDuplicateAssemblyWindow::SLATE_BEGIN_ARGS(SDuplicateAssemblyWindow)
```

AST · строки 135–135

```
135 Пустое тело функции.
```

<a id="sym-860465"></a>

## SDuplicateAssemblyWindow::SLATE_END_ARGS

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SDuplicateAssemblyWindow.h, строка 136 · prototype

```
SDuplicateAssemblyWindow::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-860466"></a>

## SDuplicateAssemblyWindow::MakeSubsequencesPanel

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SDuplicateAssemblyWindow.h, строка 147 · prototype

```
TSharedRef<SWidget> SDuplicateAssemblyWindow::MakeSubsequencesPanel()
```

[Разбор связанной реализации](symbols-0861.md#sym-860409)

Комментарий исходника

```
Creates the subsequences panel
```

<a id="sym-860467"></a>

## SDuplicateAssemblyWindow::MakeButtonsPanel

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SDuplicateAssemblyWindow.h, строка 150 · prototype

```
TSharedRef<SWidget> SDuplicateAssemblyWindow::MakeButtonsPanel()
```

[Разбор связанной реализации](symbols-0861.md#sym-860413)

Комментарий исходника

```
Creates the buttons on the bottom of the window
```

<a id="sym-860468"></a>

## SDuplicateAssemblyWindow::OnDuplicateClicked

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SDuplicateAssemblyWindow.h, строка 153 · prototype

```
FReply SDuplicateAssemblyWindow::OnDuplicateClicked()
```

[Разбор связанной реализации](symbols-0861.md#sym-860414)

Комментарий исходника

```
Called when the Duplicate button is pressed, which will execute the duplication steps as defined by the duplication data for each subsequence
```

<a id="sym-860469"></a>

## SDuplicateAssemblyWindow::OnCancelClicked

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SDuplicateAssemblyWindow.h, строка 156 · prototype

```
FReply SDuplicateAssemblyWindow::OnCancelClicked()
```

[Разбор связанной реализации](symbols-0861.md#sym-860415)

Комментарий исходника

```
Called when the Cancel button is pressed, which will close the window without duplicating anything
```

<a id="sym-860470"></a>

## SDuplicateAssemblyWindow::OnGenerateTreeRow

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SDuplicateAssemblyWindow.h, строка 159 · prototype

```
TSharedRef<ITableRow> SDuplicateAssemblyWindow::OnGenerateTreeRow(TSharedPtr<FSequenceTreeItem> InTreeItem,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0861.md#sym-860416)

Комментарий исходника

```
Generates the row widget in the subsequence tree view for the input tree item
```

<a id="sym-860471"></a>

## SDuplicateAssemblyWindow::OnGetChildren

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SDuplicateAssemblyWindow.h, строка 162 · prototype

```
void SDuplicateAssemblyWindow::OnGetChildren(TSharedPtr<FSequenceTreeItem> InTreeItem,TArray<TSharedPtr<FSequenceTreeItem>> & OutNodes)
```

[Разбор связанной реализации](symbols-0861.md#sym-860417)

Комментарий исходника

```
Adds the children of the input tree item to the OutNodes array
```

<a id="sym-860472"></a>

## SDuplicateAssemblyWindow::PopulateSubsequenceTreeRecursive

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SDuplicateAssemblyWindow.h, строка 168 · prototype

```
void SDuplicateAssemblyWindow::PopulateSubsequenceTreeRecursive(UMovieSceneSequence * InSequence,TSharedPtr<FSequenceTreeItem> InTreeItem,const FString & SourceBasePath)
```

[Разбор связанной реализации](symbols-0861.md#sym-860418)

Комментарий исходника

```
Builds the list of tree items in the subsequence tree by recursively walking the input sequence and finding all subsequences that may need to be duplicated.
SourceBasePath is the asset folder used to compute non-SubAssembly relative paths.
```

<a id="sym-860473"></a>

## SDuplicateAssemblyWindow::DuplicateSubsequencesRecursive

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SDuplicateAssemblyWindow.h, строка 171 · prototype

```
void SDuplicateAssemblyWindow::DuplicateSubsequencesRecursive(UMovieSceneSequence * InSequence)
```

[Разбор связанной реализации](symbols-0861.md#sym-860419)

Комментарий исходника

```
Recursively duplicates any of the subsequences of the input sequence that are set to the DuplicateOriginal duplication mode
```

<a id="sym-860474"></a>

## SDuplicateAssemblyWindow::RestoreOriginalSubAssembliesRecursive

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SDuplicateAssemblyWindow.h, строка 174 · prototype

```
void SDuplicateAssemblyWindow::RestoreOriginalSubAssembliesRecursive(const TSharedPtr<FSequenceTreeItem> & InItem)
```

[Разбор связанной реализации](symbols-0861.md#sym-860422)

Комментарий исходника

```
Recursively restores the original subsequences of the input item that are not set to DuplicateOriginal duplication mode
```

<a id="sym-860475"></a>

## SDuplicateAssemblyWindow::RemoveSubsequencesRecursive

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SDuplicateAssemblyWindow.h, строка 177 · prototype

```
void SDuplicateAssemblyWindow::RemoveSubsequencesRecursive(UMovieSceneSequence * InSequence)
```

[Разбор связанной реализации](symbols-0861.md#sym-860420)

Комментарий исходника

```
Recursively removes any of the subsequences of the input sequence that are set to the Remove duplication mode
```

<a id="sym-860476"></a>

## SDuplicateAssemblyWindow::RemoveTracksFromFoldersRecursive

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SDuplicateAssemblyWindow.h, строка 180 · prototype

```
void SDuplicateAssemblyWindow::RemoveTracksFromFoldersRecursive(TArrayView<UMovieSceneFolder * const> Folders,const TArray<UMovieSceneTrack * > & TracksToRemove)
```

[Разбор связанной реализации](symbols-0861.md#sym-860421)

Комментарий исходника

```
Recursively removes the set of tracks from the input folders (or child folders)
```

<a id="sym-860477"></a>

## SDuplicateAssemblyWindow::ProcessAssociatedAssets

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SDuplicateAssemblyWindow.h, строка 183 · prototype

```
void SDuplicateAssemblyWindow::ProcessAssociatedAssets(const TSharedPtr<FSequenceTreeItem> & InItem)
```

[Разбор связанной реализации](symbols-0861.md#sym-860428)

Комментарий исходника

```
Recursively handles duplication, maintaining, or clearing of the associated assets based on the duplication mode
```

<a id="sym-860478"></a>

## SDuplicateAssemblyWindow::BuildDuplicationMapRecursive

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SDuplicateAssemblyWindow.h, строка 186 · prototype

```
void SDuplicateAssemblyWindow::BuildDuplicationMapRecursive(const TSharedPtr<FSequenceTreeItem> InTreeItem)
```

[Разбор связанной реализации](symbols-0861.md#sym-860423)

Комментарий исходника

```
Converts the subsequence tree into a map of subsequences to their associated duplication data
```

<a id="sym-860479"></a>

## SDuplicateAssemblyWindow::ExpandTreeItem

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SDuplicateAssemblyWindow.h, строка 189 · prototype

```
void SDuplicateAssemblyWindow::ExpandTreeItem(TSharedPtr<FSequenceTreeItem> InTreeItem) const
```

[Разбор связанной реализации](symbols-0861.md#sym-860424)

Комментарий исходника

```
Expands the input item in the subsequence tree view
```

<a id="sym-860480"></a>

## SDuplicateAssemblyWindow::SaveDuplicationPreferences

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SDuplicateAssemblyWindow.h, строка 192 · prototype

```
void SDuplicateAssemblyWindow::SaveDuplicationPreferences() const
```

[Разбор связанной реализации](symbols-0861.md#sym-860425)

Комментарий исходника

```
Save the duplication mode settings for each subassembly to a config file to re-use the next time an assembly with the same schema is duplicated
```

<a id="sym-860481"></a>

## SDuplicateAssemblyWindow::SaveDuplicationPreferencesRecursive

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SDuplicateAssemblyWindow.h, строка 195 · prototype

```
void SDuplicateAssemblyWindow::SaveDuplicationPreferencesRecursive(const TSharedPtr<FSequenceTreeItem> & InItem,const FString & SectionName) const
```

[Разбор связанной реализации](symbols-0861.md#sym-860426)

Комментарий исходника

```
Recursively saves the duplication mode preference for the input tree item and its children
```

<a id="sym-860482"></a>

## SDuplicateAssemblyWindow::GetDuplicationPreference

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/CineAssembly/SDuplicateAssemblyWindow.h, строка 198 · prototype

```
ECineAssemblyDuplicationMode SDuplicateAssemblyWindow::GetDuplicationPreference(const FString & SubAssemblyName) const
```

[Разбор связанной реализации](symbols-0861.md#sym-860427)

Комментарий исходника

```
Reads the saved config and returns the most recent duplication mode for the input subassembly
```

<a id="sym-860483"></a>

## SActiveProductionCombo::Construct

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SActiveProductionCombo.cpp, строка 13 · function

```
void SActiveProductionCombo::Construct(const FArguments & InArgs)
```

AST · строки 13–95

```
15 Объявляет — static auto GetActiveProductionName = []() -> FText { const UProductionSettings* const ProductionSettings = GetDefault<UProductionSettings>(); TOptional<const FCinematicProduction> ActiveProduction = ProductionSettings->GetActiveProduction(); const FString ActiveProductionName = ActiveProduction.IsSet() ? ActiveProduction.GetValue().ProductionName : FString(); if (ActiveProductionName.IsEmpty()) { return LOCTEXT("NoneProductionName", "None"); } return FText::FromString(ActiveProductionName); };
29 Объявляет — static auto OnSetActiveProduction = [](FGuid ProductionID) { UProductionSettings* ProductionSettings = GetMutableDefault<UProductionSettings>(); ProductionSettings->SetActiveProduction(ProductionID); };
35 Объявляет — auto BuildMenu = []() -> TSharedRef<SWidget> { FMenuBuilder MenuBuilder(true, nullptr); // None option, allowing the user to set no active production MenuBuilder.AddMenuEntry( FText::FromName(NAME_None), FText::FromName(NAME_None), FSlateIcon(), FUIAction(FExecuteAction::CreateLambda(OnSetActiveProduction, FGuid())), NAME_None, EUserInterfaceActionType::Button ); const UProductionSettings* const ProductionSettings = GetDefault<UProductionSettings>(); const TArray<FCinematicProduction> Productions = ProductionSettings->GetProductions(); for (const FCinematicProduction& Production : Productions) { MenuBuilder.AddMenuEntry( FText::FromString(Production.ProductionName), FText::FromString(Production.ProductionName), FSlateIcon(), FUIAction(FExecuteAction::CreateLambda(OnSetActiveProduction, Production.ProductionID)), NAME_None, EUserInterfaceActionType::Button ); } return MenuBuilder.MakeWidget(); };
66 Операция — ChildSlot [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("Brushes.Panel")) .Padding(16.0f, 8.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(0.0f, 0.0f, 8.0f, 0.0f) [ SNew(STextBlock).Text(LOCTEXT("ActiveProductionText", "Active Production")) ] + SHorizontalBox::Slot() .FillWidth(1.0f) .VAlign(VAlign_Center) [ SNew(SComboButton) .OnGetMenuContent_Lambda(BuildMenu) .ButtonContent() [ SNew(STextBlock).Text_Lambda(GetActiveProductionName) ] ] ] ]
```

<a id="sym-860484"></a>

## SActiveProductionCombo::Construct::__anon97976a540102

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SActiveProductionCombo.cpp, строка 16 · function

```
FText SActiveProductionCombo::Construct::__anon97976a540102()
```

Лямбда AST · строки 16–27

```
15 Захват лямбды — []
17 Объявляет — const UProductionSettings* const ProductionSettings = GetDefault<UProductionSettings>();
19 Объявляет — TOptional<const FCinematicProduction> ActiveProduction = ProductionSettings->GetActiveProduction();
20 Объявляет — const FString ActiveProductionName = ActiveProduction.IsSet() ? ActiveProduction.GetValue().ProductionName : FString();
22 Если (ActiveProductionName.IsEmpty())
24   Возвращает LOCTEXT("NoneProductionName", "None")
26 Возвращает FText::FromString(ActiveProductionName)
```

<a id="sym-860485"></a>

## SActiveProductionCombo::Construct::__anon97976a540202

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SActiveProductionCombo.cpp, строка 30 · function

```
SActiveProductionCombo::Construct::__anon97976a540202(FGuid ProductionID)
```

Лямбда AST · строки 30–33

```
29 Захват лямбды — []
31 Объявляет — UProductionSettings* ProductionSettings = GetMutableDefault<UProductionSettings>();
32 Вызывает ProductionSettings->SetActiveProduction(ProductionID)
```

<a id="sym-860486"></a>

## SActiveProductionCombo::Construct::__anon97976a540302

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SActiveProductionCombo.cpp, строка 36 · function

```
TSharedRef<SWidget> SActiveProductionCombo::Construct::__anon97976a540302()
```

Лямбда AST · строки 36–64

```
35 Захват лямбды — []
37 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
40 Вызывает MenuBuilder.AddMenuEntry( FText::FromName(NAME_None), FText::FromName(NAME_None), FSlateIcon(), FUIAction(FExecuteAction::CreateLambda(OnSetActiveProduction, FGuid())), NAME_None, EUserInterfaceActionType::Button )
49 Объявляет — const UProductionSettings* const ProductionSettings = GetDefault<UProductionSettings>();
50 Объявляет — const TArray<FCinematicProduction> Productions = ProductionSettings->GetProductions();
51 Перебор — for (const FCinematicProduction& Production : Productions)
53   Вызывает MenuBuilder.AddMenuEntry( FText::FromString(Production.ProductionName), FText::FromString(Production.ProductionName), FSlateIcon(), FUIAction(FExecuteAction::CreateLambda(OnSetActiveProduction, Production.ProductionID)), NAME_None, EUserInterfaceActionType::Button )
63 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-860487"></a>

## SActiveProductionCombo::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SActiveProductionCombo.h, строка 15 · function

```
SActiveProductionCombo::SLATE_BEGIN_ARGS(SActiveProductionCombo)
```

AST · строки 15–15

```
15 Пустое тело функции.
```

<a id="sym-860488"></a>

## SActiveProductionCombo::SLATE_END_ARGS

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SActiveProductionCombo.h, строка 16 · prototype

```
SActiveProductionCombo::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-860489"></a>

## UE::ActiveProductionData::Private::FProductionSettingsSingleExtendedDataDetails::MakeInstance

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SActiveProductionExtendedDataDetailsView.cpp, строка 35 · function

```
TSharedRef<FProductionSettingsSingleExtendedDataDetails> UE::ActiveProductionData::Private::FProductionSettingsSingleExtendedDataDetails::MakeInstance(const UScriptStruct * ExtendedDataScriptStruct)
```

AST · строки 35–40

```
37 Объявляет — TSharedRef<FProductionSettingsSingleExtendedDataDetails> Instance = MakeShared<FProductionSettingsSingleExtendedDataDetails>();
38 Записывает в Instance->ExtendedDataScriptStruct значение ExtendedDataScriptStruct
39 Возвращает Instance
```

<a id="sym-860490"></a>

## UE::ActiveProductionData::Private::FProductionSettingsSingleExtendedDataDetails::SetExtendedDataScriptStruct

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SActiveProductionExtendedDataDetailsView.cpp, строка 43 · function

```
void UE::ActiveProductionData::Private::FProductionSettingsSingleExtendedDataDetails::SetExtendedDataScriptStruct(const UScriptStruct * DataStruct)
```

AST · строки 43–51

```
45 Записывает в ExtendedDataScriptStruct значение DataStruct
47 Если (WeakBuilder.IsValid())
49   Вызывает WeakBuilder.Pin()->ForceRefreshDetails()
```

<a id="sym-860491"></a>

## UE::ActiveProductionData::Private::FProductionSettingsSingleExtendedDataDetails::CustomizeDetails

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SActiveProductionExtendedDataDetailsView.cpp, строка 55 · function

```
void UE::ActiveProductionData::Private::FProductionSettingsSingleExtendedDataDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 55–97

```
57 Объявляет — TArray<TWeakObjectPtr<UObject>> ObjectsBeingModified;
58 Вызывает DetailBuilder.GetObjectsBeingCustomized(ObjectsBeingModified)
61 Вызывает check(ObjectsBeingModified.Num() == 1)
62 Вызывает check(ObjectsBeingModified[0] == GetDefault<UProductionSettings>())
65 Объявляет — TArray<FName> CategoryNames;
66 Вызывает DetailBuilder.GetCategoryNames(CategoryNames)
68 Перебор — for (const FName& Category : CategoryNames)
70   Вызывает DetailBuilder.HideCategory(Category)
73 Если (ExtendedDataScriptStruct == nullptr)
75   Завершает вызов без значения
79 Объявляет — const UProductionSettings* ProductionSettings = Cast<UProductionSettings>(ObjectsBeingModified[0]);
81 Объявляет — TSharedPtr<IPropertyHandleArray> ProductionsHandleArray = DetailBuilder.GetProperty( UProductionSettings::GetProductionsPropertyMemberName(), UProductionSettings::StaticClass())->AsArray();
83 Вызывает check(ProductionsHandleArray)
85 Объявляет — const FGuid ActiveProductionId = ProductionSettings->GetActiveProductionID();
87 Если (TSharedPtr<IPropertyHandle> ActiveProductionHandle = GetProductionPropertyHandle(ActiveProductionId, ProductionsHandleArray))
89   Если (TSharedPtr<IPropertyHandle> TargetDataHandle = GetTargetExtendedDataPropertyHandle(ActiveProductionHandle))
92     Объявляет — IDetailCategoryBuilder& CategoryBuilder = DetailBuilder.EditCategory(ExtendedDataScriptStruct->GetFName());
93     Объявляет — TSharedRef<FInstancedStructDataDetails> DataDetails = MakeShared<FInstancedStructDataDetails>(TargetDataHandle);
94     Вызывает CategoryBuilder.AddCustomBuilder(DataDetails)
```

<a id="sym-860492"></a>

## UE::ActiveProductionData::Private::FProductionSettingsSingleExtendedDataDetails::CustomizeDetails

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SActiveProductionExtendedDataDetailsView.cpp, строка 99 · function

```
void UE::ActiveProductionData::Private::FProductionSettingsSingleExtendedDataDetails::CustomizeDetails(const TSharedPtr<IDetailLayoutBuilder> & DetailBuilder)
```

AST · строки 99–103

```
101 Записывает в WeakBuilder значение DetailBuilder
102 Вызывает IDetailCustomization::CustomizeDetails(DetailBuilder)
```

<a id="sym-860493"></a>

## UE::ActiveProductionData::Private::FProductionSettingsSingleExtendedDataDetails::GetProductionPropertyHandle

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SActiveProductionExtendedDataDetailsView.cpp, строка 108 · function

```
TSharedPtr<IPropertyHandle> UE::ActiveProductionData::Private::FProductionSettingsSingleExtendedDataDetails::GetProductionPropertyHandle(FGuid ProductionID,TSharedPtr<IPropertyHandleArray> ProductionsHandleArray)
```

AST · строки 108–137

```
110 Если (!ProductionID.IsValid())
112   Возвращает nullptr
115 Объявляет — uint32 NumProductions;
116 Вызывает ProductionsHandleArray->GetNumElements(NumProductions)
118 Цикл — for (uint32 ProductionIndex = 0; ProductionIndex < NumProductions; ++ProductionIndex)
120   Объявляет — TArray<void*> RawData;
121   Объявляет — TSharedRef<IPropertyHandle> ProductionHandle = ProductionsHandleArray->GetElement(ProductionIndex);
122   Вызывает ProductionHandle->AccessRawData(RawData)
124   Если (!RawData.IsEmpty())
126     Если (FCinematicProduction* ProductionPtr = reinterpret_cast<FCinematicProduction*>(RawData[0]))
128       Если (ProductionPtr->ProductionID == ProductionID)
130         Возвращает ProductionHandle
136 Возвращает nullptr
```

<a id="sym-860494"></a>

## UE::ActiveProductionData::Private::FProductionSettingsSingleExtendedDataDetails::GetTargetExtendedDataPropertyHandle

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SActiveProductionExtendedDataDetailsView.cpp, строка 140 · function

```
TSharedPtr<IPropertyHandle> UE::ActiveProductionData::Private::FProductionSettingsSingleExtendedDataDetails::GetTargetExtendedDataPropertyHandle(TSharedPtr<IPropertyHandle> ProductionPropertyHandle)
```

AST · строки 140–169

```
142 Если (TSharedPtr<IPropertyHandle> ExtendedDataHandle = ProductionPropertyHandle->GetChildHandle(FCinematicProduction::GetExtendedDataMemberName()))
144   Объявляет — TSharedPtr<IPropertyHandleMap> ExtendedDataHandleMap = ExtendedDataHandle->AsMap();
146   Объявляет — uint32 NumElements;
147   Вызывает ExtendedDataHandleMap->GetNumElements(NumElements)
149   Цикл — for (uint32 DataIndex = 0; DataIndex < NumElements; ++DataIndex)
151     Объявляет — TArray<void*> RawData;
152     Объявляет — TSharedRef<IPropertyHandle> DataHandle = ExtendedDataHandleMap->GetElement(DataIndex);
153     Вызывает DataHandle->AccessRawData(RawData)
155     Если (!RawData.IsEmpty())
157       Если (FInstancedStruct* StructPtr = reinterpret_cast<FInstancedStruct*>(RawData[0]))
159         Если (StructPtr->GetScriptStruct() == ExtendedDataScriptStruct)
161           Возвращает DataHandle
168 Возвращает nullptr
```

<a id="sym-860495"></a>

## SActiveProductionExtendedDataDetailsView::~SActiveProductionExtendedDataDetailsView

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SActiveProductionExtendedDataDetailsView.cpp, строка 180 · function

```
SActiveProductionExtendedDataDetailsView::~SActiveProductionExtendedDataDetailsView()
```

AST · строки 180–190

```
182 Если (UObjectInitialized())
184   Если (UProductionSettings* ProductionSettings = GetMutableDefault<UProductionSettings>())
186     Вызывает ProductionSettings->OnProductionListChanged().Remove(ProductionListChangedHandle)
187     Вызывает ProductionSettings->OnActiveProductionChanged().Remove(ActiveProductionChangedHandle)
```

<a id="sym-860496"></a>

## SActiveProductionExtendedDataDetailsView::Construct

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SActiveProductionExtendedDataDetailsView.cpp, строка 192 · function

```
void SActiveProductionExtendedDataDetailsView::Construct(const FArguments & InArgs)
```

AST · строки 192–221

```
194 Записывает в TargetScriptStruct значение InArgs._TargetScriptStruct
195 Записывает в bShowProductionSelection значение InArgs._bShowProductionSelection
197 Объявляет — TSharedPtr<SWidget> Contents = nullptr;
198 Если (TargetScriptStruct == nullptr)
201   Записывает в Contents значение SNew(STextBlock) .Justification(ETextJustify::Center) .ToolTipText(LOCTEXT("ActiveProductionDataPanel_NoTargetStructTooltip", "No details can be shown as the target data structure is null.")) .Text(LOCTEXT("ActiveProductionDataPanel_NoTargetStructText", "No target data structure set."))
206 Иначе
209   Объявляет — UProductionSettings* ProductionSettings = GetMutableDefault<UProductionSettings>();
210   Записывает в ActiveProductionChangedHandle значение ProductionSettings->OnActiveProductionChanged().AddSP(this, &SActiveProductionExtendedDataDetailsView::HandleActiveProductionChanged)
211   Записывает в ProductionListChangedHandle значение ProductionSettings->OnProductionListChanged().AddSP(this, &SActiveProductionExtendedDataDetailsView::HandleProductionListChanged)
212   Записывает в Contents значение MakeContents(InArgs._InnerWidget)
217 Операция — ChildSlot [ Contents.ToSharedRef() ]
```

<a id="sym-860497"></a>

## SActiveProductionExtendedDataDetailsView::HandleActiveProductionChanged

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SActiveProductionExtendedDataDetailsView.cpp, строка 223 · function

```
void SActiveProductionExtendedDataDetailsView::HandleActiveProductionChanged()
```

Передаёт управление UpdateActiveData без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 223–226

```
225 Вызывает UpdateActiveData()
```

<a id="sym-860498"></a>

## SActiveProductionExtendedDataDetailsView::HandleProductionListChanged

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SActiveProductionExtendedDataDetailsView.cpp, строка 228 · function

```
void SActiveProductionExtendedDataDetailsView::HandleProductionListChanged()
```

Передаёт управление UpdateActiveData без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 228–231

```
230 Вызывает UpdateActiveData()
```

<a id="sym-860499"></a>

## SActiveProductionExtendedDataDetailsView::UpdateActiveData

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SActiveProductionExtendedDataDetailsView.cpp, строка 233 · function

```
void SActiveProductionExtendedDataDetailsView::UpdateActiveData()
```

AST · строки 233–254

```
235 Если (DetailsView == nullptr || TargetScriptStruct == nullptr)
237   Завершает вызов без значения
240 Если (WeakDetailsCustomization.IsValid())
242   Вызывает WeakDetailsCustomization.Pin()->SetExtendedDataScriptStruct(TargetScriptStruct)
245 Объявляет — UProductionSettings* ProductionSettings = GetMutableDefault<UProductionSettings>();
246 Если (ProductionSettings->GetActiveProductionID().IsValid())
248   Вызывает DetailsWidgetSwitcher->SetActiveWidgetIndex(UE::ActiveProductionData::Private::TabIndex_Details)
250 Иначе
252   Вызывает DetailsWidgetSwitcher->SetActiveWidgetIndex(UE::ActiveProductionData::Private::TabIndex_NoProduction)
```

<a id="sym-860500"></a>

## SActiveProductionExtendedDataDetailsView::MakeContents

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SActiveProductionExtendedDataDetailsView.cpp, строка 256 · function

```
TSharedRef<SWidget> SActiveProductionExtendedDataDetailsView::MakeContents(TSharedPtr<SWidget> InnerWidget)
```

AST · строки 256–291

```
258 Объявляет — TSharedRef<SWidget> ContentsWidget = InnerWidget != nullptr ? InnerWidget.ToSharedRef() : MakeDetailsWidget();
262 Если (bShowProductionSelection)
264   Возвращает SNew(SVerticalBox) // Active Production Selector + SVerticalBox::Slot() .AutoHeight() [ SNew(SActiveProductionCombo) ] // Separator + SVerticalBox::Slot() .AutoHeight() [ SNew(SSeparator) .Orientation(Orient_Horizontal) .Thickness(2.0f) ] // Contents widget + SVerticalBox::Slot() .FillHeight(1.0f) [ ContentsWidget ]
290 Возвращает ContentsWidget
```

<a id="sym-860501"></a>

## SActiveProductionExtendedDataDetailsView::MakeDetailsWidget

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SActiveProductionExtendedDataDetailsView.cpp, строка 293 · function

```
TSharedRef<SWidget> SActiveProductionExtendedDataDetailsView::MakeDetailsWidget()
```

AST · строки 293–341

```
295 Объявляет — FDetailsViewArgs DetailsViewArgs;
296 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
297 Записывает в DetailsViewArgs.bShowOptions значение false
298 Записывает в DetailsViewArgs.bShowPropertyMatrixButton значение false
300 Объявляет — FStructureDetailsViewArgs StructureViewArgs;
301 Записывает в StructureViewArgs.bShowObjects значение true
302 Записывает в StructureViewArgs.bShowAssets значение true
303 Записывает в StructureViewArgs.bShowClasses значение true
304 Записывает в StructureViewArgs.bShowInterfaces значение true
306 Объявляет — FPropertyEditorModule& PropModule = FModuleManager::Get().GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
307 Записывает в DetailsView значение PropModule.CreateDetailView(DetailsViewArgs)
308 Вызывает DetailsView->SetGenericLayoutDetailsDelegate(FOnGetDetailCustomizationInstance::CreateLambda([this]() { // Customize this instance of the details view to only display the single Extended Data. Using a view on the object // allows all change events and undos to propagate back correctly to the object. TSharedRef<UE::ActiveProductionData::Private::FProductionSettingsSingleExtendedDataDetails> DetailsCustomization = UE::ActiveProductionData::Private::FProductionSettingsSingleExtendedDataDetails::MakeInstance(TargetScriptStruct); // Capture the customization object weakly. WeakDetailsCustomization = DetailsCustomization; return DetailsCustomization; }))
319 Вызывает DetailsView->SetObject(GetMutableDefault<UProductionSettings>())
321 Записывает в DetailsWidgetSwitcher значение SNew(SWidgetSwitcher) + SWidgetSwitcher::Slot() .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ // If no production is active, display a simple message to the user to select a production. SNew(STextBlock) .Justification(ETextJustify::Center) .ToolTipText(LOCTEXT("ActiveProductionDataPanel_NoProductionTooltip", "Select a Production to inspect its data.")) .Text(LOCTEXT("ActiveProductionDataPanel_NoProductionText", "Select a Production")) ] + SWidgetSwitcher::Slot() [ DetailsView.ToSharedRef() ]
338 Вызывает UpdateActiveData()
340 Возвращает DetailsWidgetSwitcher.ToSharedRef()
```

<a id="sym-860502"></a>

## SActiveProductionExtendedDataDetailsView::MakeDetailsWidget::__anon64dc52100102

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SActiveProductionExtendedDataDetailsView.cpp, строка 309 · function

```
SActiveProductionExtendedDataDetailsView::MakeDetailsWidget::__anon64dc52100102()
```

Лямбда AST · строки 309–318

```
308 Захват лямбды — [this]
312 Объявляет — TSharedRef<UE::ActiveProductionData::Private::FProductionSettingsSingleExtendedDataDetails> DetailsCustomization = UE::ActiveProductionData::Private::FProductionSettingsSingleExtendedDataDetails::MakeInstance(TargetScriptStruct);
316 Записывает в WeakDetailsCustomization значение DetailsCustomization
317 Возвращает DetailsCustomization
```

<a id="sym-860503"></a>

## SActiveProductionExtendedDataDetailsView::SActiveProductionExtendedDataDetailsView

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SActiveProductionExtendedDataDetailsView.h, строка 26 · prototype

```
SActiveProductionExtendedDataDetailsView::SActiveProductionExtendedDataDetailsView()
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-860504"></a>

## SActiveProductionExtendedDataDetailsView::~SActiveProductionExtendedDataDetailsView

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SActiveProductionExtendedDataDetailsView.h, строка 29 · prototype

```
SActiveProductionExtendedDataDetailsView::~SActiveProductionExtendedDataDetailsView()
```

[Разбор связанной реализации](symbols-0861.md#sym-860495)

Комментарий исходника

```
Destructor unhooks from UProductionSettings events.
```

<a id="sym-860505"></a>

## SActiveProductionExtendedDataDetailsView::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SActiveProductionExtendedDataDetailsView.h, строка 31 · function

```
SActiveProductionExtendedDataDetailsView::SLATE_BEGIN_ARGS(SActiveProductionExtendedDataDetailsView)
```

AST · строки 31–35

```
31 Инициализирует — : _TargetScriptStruct(nullptr), _InnerWidget(nullptr), _bShowProductionSelection(true)
35 Пустое тело функции.
```

<a id="sym-860506"></a>

## SActiveProductionExtendedDataDetailsView::SLATE_ARGUMENT

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SActiveProductionExtendedDataDetailsView.h, строка 38 · prototype

```
SActiveProductionExtendedDataDetailsView::SLATE_ARGUMENT(const UScriptStruct *,TargetScriptStruct)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
The target script structure of Extended Data to show.
```

<a id="sym-860507"></a>

## SActiveProductionExtendedDataDetailsView::HandleActiveProductionChanged

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SActiveProductionExtendedDataDetailsView.h, строка 53 · prototype

```
void SActiveProductionExtendedDataDetailsView::HandleActiveProductionChanged()
```

[Разбор связанной реализации](symbols-0861.md#sym-860497)

Комментарий исходника

```
Handles when the active production changes in UProductionSettings.
```

<a id="sym-860508"></a>

## SActiveProductionExtendedDataDetailsView::HandleProductionListChanged

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SActiveProductionExtendedDataDetailsView.h, строка 56 · prototype

```
void SActiveProductionExtendedDataDetailsView::HandleProductionListChanged()
```

[Разбор связанной реализации](symbols-0861.md#sym-860498)

Комментарий исходника

```
Handles when the production list changes in UProductionSettings.
```

<a id="sym-860509"></a>

## SActiveProductionExtendedDataDetailsView::UpdateActiveData

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SActiveProductionExtendedDataDetailsView.h, строка 59 · prototype

```
void SActiveProductionExtendedDataDetailsView::UpdateActiveData()
```

[Разбор связанной реализации](symbols-0861.md#sym-860499)

Комментарий исходника

```
Updates the active and displayed data.
```

<a id="sym-860510"></a>

## SActiveProductionExtendedDataDetailsView::MakeContents

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SActiveProductionExtendedDataDetailsView.h, строка 62 · prototype

```
TSharedRef<SWidget> SActiveProductionExtendedDataDetailsView::MakeContents(TSharedPtr<SWidget> InnerWidget)
```

[Разбор связанной реализации](symbols-0861.md#sym-860500)

Комментарий исходника

```
Make the contents of the widget taking a custom inner widget and parameters into account.
```

<a id="sym-860511"></a>

## SActiveProductionExtendedDataDetailsView::MakeDetailsWidget

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SActiveProductionExtendedDataDetailsView.h, строка 65 · prototype

```
TSharedRef<SWidget> SActiveProductionExtendedDataDetailsView::MakeDetailsWidget()
```

[Разбор связанной реализации](symbols-0861.md#sym-860501)

Комментарий исходника

```
Makes the details widget and sets up customizations for the view.
```

<a id="sym-860512"></a>

## SAssemblyMetadataLink::Construct

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SAssemblyMetadataLink.cpp, строка 26 · function

```
void SAssemblyMetadataLink::Construct(const FArguments & InArgs,UCineAssembly * InAssembly,FGuid InAssetID)
```

AST · строки 26–42

```
29 Если (!ensure(InAssembly))
31   Завершает вызов без значения
35 Вызывает ensure(InArgs._UnlinkedValueWidget.Widget == SNullWidget::NullWidget)
37 Записывает в WeakAssembly значение InAssembly
38 Записывает в AssociatedAssetID значение InAssetID
39 Записывает в bIsAssetMode значение true
41 Вызывает ConstructInternal(InArgs)
```

<a id="sym-860513"></a>

## SAssemblyMetadataLink::Construct

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SAssemblyMetadataLink.cpp, строка 44 · function

```
void SAssemblyMetadataLink::Construct(const FArguments & InArgs,UCineAssembly * InAssembly,const TAttribute<FString> & InMetadataKey)
```

AST · строки 44–57

```
47 Если (!ensure(InAssembly))
49   Завершает вызов без значения
52 Записывает в WeakAssembly значение InAssembly
53 Записывает в MetadataKey значение InMetadataKey
54 Записывает в bIsAssetMode значение false
56 Вызывает ConstructInternal(InArgs)
```

<a id="sym-860514"></a>

## SAssemblyMetadataLink::ConstructInternal

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SAssemblyMetadataLink.cpp, строка 59 · function

```
void SAssemblyMetadataLink::ConstructInternal(const FArguments & InArgs)
```

AST · строки 59–169

```
61 Записывает в bEvaluateTokens значение InArgs._EvaluateTokens
62 Объявляет — const bool bHasValueWidget = InArgs._UnlinkedValueWidget.Widget != SNullWidget::NullWidget;
64 Записывает в NamingTokensContext значение TStrongObjectPtr<UCineAssemblyNamingTokensContext>(NewObject<UCineAssemblyNamingTokensContext>())
65 Вызывает UpdateNamingTokensContext()
67 Объявляет — FNamingTokenFilterArgs TokenFilterArgs;
68 Вызывает TokenFilterArgs.AdditionalNamespacesToInclude.Add(UCineAssemblyNamingTokens::TokenNamespace)
70 Объявляет — TSharedRef<SHorizontalBox> Content = SNew(SHorizontalBox);
72 Объявляет — constexpr int32 UnlinkedWidgetIndex = 0;
73 Объявляет — constexpr int32 LinkedWidgetIndex = 1;
75 Если (bHasValueWidget && !bIsAssetMode)
79   Объявляет — constexpr float MinValueWidgetWidth = 200.0f;
80   Объявляет — constexpr float MaxValueWidgetWidth = 400.0f;
82   Операция — Content->AddSlot() .FillWidth(1.0f) .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(0.0f, 0.0f, 4.0f, 0.0f) [ SNew(SBox) .MinDesiredWidth(MinValueWidgetWidth) .MaxDesiredWidth(MaxValueWidgetWidth) [ SNew(SWidgetSwitcher) .WidgetIndex_Lambda([this]() { return HasAnyLink() ? LinkedWidgetIndex : UnlinkedWidgetIndex; }) + SWidgetSwitcher::Slot() [ InArgs._UnlinkedValueWidget.Widget ] + SWidgetSwitcher::Slot() .VAlign(VAlign_Center) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Fill) .Padding(0.0f, 0.0f, 4.0f, 0.0f) [ SNew(SBox) .WidthOverride(16.0f) .VAlign(VAlign_Center) .HAlign(HAlign_Center) .Visibility(this, &SAssemblyMetadataLink::GetLinkedAssetIconVisibility) [ SNew(SImage) .DesiredSizeOverride(FVector2D(16.0f, 16.0f)) .Image(this, &SAssemblyMetadataLink::GetLinkedAssetIcon) ] ] + SHorizontalBox::Slot() .FillWidth(1.0f) .VAlign(VAlign_Center) [ SNew(SNamingTokensEditableTextBox) .IsReadOnly(true) .AllowMultiLine(false) .DisplayTokenIcon(false) .DisplayBorderImage(false) .DisplayErrorMessage(false) .ShouldEvaluateTokens(bEvaluateTokens) .EvaluationFrequency(1.0f) .Contexts({ NamingTokensContext.Get() }) .FilterArgs(TokenFilterArgs) .OnPreEvaluateNamingTokens_Lambda([this]() { UpdateNamingTokensContext(); }) .Text(this, &SAssemblyMetadataLink::GetLinkedAssetTemplateText) ] ] ] ]
144 Операция — Content->AddSlot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SComboButton) .HasDownArrow(false) .ContentPadding(FMargin(2.0f)) .ButtonStyle(&FAppStyle::Get().GetWidgetStyle<FButtonStyle>("SimpleButton")) .ToolTipText(bIsAssetMode ? LOCTEXT("AssetModeLinkTooltip", "Link this asset to a metadata field so it is auto-populated when the assembly is created") : LOCTEXT("FieldModeLinkTooltip", "Link to an associated asset so this field is auto-populated when the assembly is created")) .Visibility(this, &SAssemblyMetadataLink::GetLinkButtonVisibility) .OnGetMenuContent(this, &SAssemblyMetadataLink::BuildMenuContent) .ButtonContent() [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.Link")) .ColorAndOpacity(this, &SAssemblyMetadataLink::GetLinkButtonColor) ] ]
165 Операция — ChildSlot [ Content ]
```

<a id="sym-860515"></a>

## SAssemblyMetadataLink::ConstructInternal::__anon5bd48f100102

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SAssemblyMetadataLink.cpp, строка 93 · function

```
SAssemblyMetadataLink::ConstructInternal::__anon5bd48f100102()
```

Лямбда AST · строки 93–93

```
93 Захват лямбды — [this]
93 Возвращает HasAnyLink() ? LinkedWidgetIndex : UnlinkedWidgetIndex
```

<a id="sym-860516"></a>

## SAssemblyMetadataLink::ConstructInternal::__anon5bd48f100202

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SAssemblyMetadataLink.cpp, строка 136 · function

```
SAssemblyMetadataLink::ConstructInternal::__anon5bd48f100202()
```

Лямбда AST · строки 136–136

```
136 Захват лямбды — [this]
136 Вызывает UpdateNamingTokensContext()
```

<a id="sym-860517"></a>

## SAssemblyMetadataLink::BuildMenuContent

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SAssemblyMetadataLink.cpp, строка 171 · function

```
TSharedRef<SWidget> SAssemblyMetadataLink::BuildMenuContent()
```

AST · строки 171–206

```
173 Объявляет — constexpr bool bCloseAfterMenuSelection = true;
174 Объявляет — FMenuBuilder MenuBuilder(bCloseAfterMenuSelection, nullptr);
176 Если (bIsAssetMode)
178   Вызывает BuildAssetModeMenu(MenuBuilder)
180 Иначе
182   Вызывает BuildMetadataModeMenu(MenuBuilder)
185 Вызывает MenuBuilder.BeginSection(NAME_None, LOCTEXT("ActionsSection", "Actions"))
187 Объявляет — const FText UnlinkAllTooltip = bIsAssetMode ? LOCTEXT("UnlinkAllAssetTooltip", "Clear every metadata field that links to this asset") : LOCTEXT("UnlinkAllFieldTooltip", "Clear this field's link");
191 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("UnlinkAllLabel", "Unlink All"), UnlinkAllTooltip, FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SAssemblyMetadataLink::UnlinkAll), FCanExecuteAction::CreateSP(this, &SAssemblyMetadataLink::HasAnyLink) ), NAME_None, EUserInterfaceActionType::Button )
203 Вызывает MenuBuilder.EndSection()
205 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-860518"></a>

## SAssemblyMetadataLink::BuildAssetModeMenu

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SAssemblyMetadataLink.cpp, строка 208 · function

```
void SAssemblyMetadataLink::BuildAssetModeMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 208–269

```
210 Объявляет — const UCineAssemblySchema* Schema = GetSchema();
211 Если (!Schema)
213   Завершает вызов без значения
217 Вызывает MenuBuilder.BeginSection(NAME_None, LOCTEXT("AssetModeSectionProperties", "Properties"))
218 Перебор — for (const FAssemblyMetadataDesc& MetadataDesc : Schema->GetAssemblyPropertyMetadata())
220   Если (!IsMetadataDescCompatible(MetadataDesc))
222     Переходит к следующей итерации — continue;
224   Объявляет — const FText Tooltip = IsAssetLinked(MetadataDesc.Key, AssociatedAssetID) ? FText::Format(LOCTEXT("UnlinkMetaTooltip", "Unlink from the '{0}' metadata field"), FText::FromString(MetadataDesc.Key)) : FText::Format(LOCTEXT("LinkMetaTooltip", "Link to the '{0}' metadata field"), FText::FromString(MetadataDesc.Key));
228   Вызывает MenuBuilder.AddMenuEntry( FText::FromString(MetadataDesc.Key), Tooltip, FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SAssemblyMetadataLink::ToggleMetadataLink, MetadataDesc.Key, AssociatedAssetID), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SAssemblyMetadataLink::IsAssetLinked, MetadataDesc.Key, AssociatedAssetID) ), NAME_None, EUserInterfaceActionType::Check )
241 Вызывает MenuBuilder.EndSection()
244 Вызывает MenuBuilder.BeginSection(NAME_None, LOCTEXT("AssetModeSectionMetadata", "Metadata"))
245 Перебор — for (const FAssemblyMetadataDesc& MetadataDesc : Schema->AssemblyMetadata)
247   Если (!IsMetadataDescCompatible(MetadataDesc))
249     Переходит к следующей итерации — continue;
251   Объявляет — const FText Tooltip = IsAssetLinked(MetadataDesc.Key, AssociatedAssetID) ? FText::Format(LOCTEXT("UnlinkMetaTooltip", "Unlink from the '{0}' metadata field"), FText::FromString(MetadataDesc.Key)) : FText::Format(LOCTEXT("LinkMetaTooltip", "Link to the '{0}' metadata field"), FText::FromString(MetadataDesc.Key));
255   Вызывает MenuBuilder.AddMenuEntry( FText::FromString(MetadataDesc.Key), Tooltip, FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SAssemblyMetadataLink::ToggleMetadataLink, MetadataDesc.Key, AssociatedAssetID), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SAssemblyMetadataLink::IsAssetLinked, MetadataDesc.Key, AssociatedAssetID) ), NAME_None, EUserInterfaceActionType::Check )
268 Вызывает MenuBuilder.EndSection()
```

<a id="sym-860519"></a>

## SAssemblyMetadataLink::BuildMetadataModeMenu

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SAssemblyMetadataLink.cpp, строка 271 · function

```
void SAssemblyMetadataLink::BuildMetadataModeMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 271–333

```
273 Объявляет — UCineAssembly* Assembly = WeakAssembly.Get();
274 Объявляет — const UCineAssemblySchema* Schema = GetSchema();
275 Если (!Assembly || !Schema)
277   Завершает вызов без значения
280 Объявляет — const FAssemblyMetadataDesc* MetadataDesc = Schema->FindMetadataDesc(MetadataKey.Get());
281 Если (!MetadataDesc)
283   Завершает вызов без значения
288 Если (MetadataDesc->Type == ECineAssemblyMetadataType::String || MetadataDesc->Type == ECineAssemblyMetadataType::AssetPath)
290   Объявляет — const UClass* AllowedClass = MetadataDesc->AssetClass.ResolveClass();
293   Объявляет — TArray<UClass*> AssetClasses;
294   Перебор — for (const FAssemblyAssociatedAssetDesc& AssetDesc : Assembly->AssociatedAssets)
296     Объявляет — UClass* AssetClass = AssetDesc.AssetClass.Get();
297     Если (IsAssetClassCompatible(AssetClass, AllowedClass))
299       Вызывает AssetClasses.AddUnique(AssetClass)
304   Перебор — for (UClass* SectionClass : AssetClasses)
306     Объявляет — const FText SectionLabel = SectionClass ? FText::Format(LOCTEXT("AssociatedAssetSectionFmt", "{0}s"), SectionClass->GetDisplayNameText()) : LOCTEXT("AssociatedAssetSectionGeneric", "Associated Assets");
310     Вызывает MenuBuilder.BeginSection(NAME_None, SectionLabel)
311     Перебор — for (const FAssemblyAssociatedAssetDesc& AssetDesc : Assembly->AssociatedAssets)
313       Если (AssetDesc.AssetClass.Get() == SectionClass)
315         Вызывает AddMenuEntryForAsset(MenuBuilder, AssetDesc.AssetID, FText::FromString(AssetDesc.AssetName.Template))
318     Вызывает MenuBuilder.EndSection()
323 Вызывает MenuBuilder.BeginSection(NAME_None, LOCTEXT("SubAssemblySection", "Sub-Assemblies"))
324 Вызывает ForEachSubAssembly([this, &MenuBuilder, MetadataDesc](FGuid SubAssemblyID, const FText& DisplayName, const UCineAssemblySchema*) { if (IsSubAssemblyCompatible(SubAssemblyID, *MetadataDesc)) { AddMenuEntryForAsset(MenuBuilder, SubAssemblyID, DisplayName); } return true; })
332 Вызывает MenuBuilder.EndSection()
```

<a id="sym-860520"></a>

## SAssemblyMetadataLink::BuildMetadataModeMenu::__anon5bd48f100302

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SAssemblyMetadataLink.cpp, строка 325 · function

```
SAssemblyMetadataLink::BuildMetadataModeMenu::__anon5bd48f100302(FGuid SubAssemblyID, const FText& DisplayName, const UCineAssemblySchema*)
```

Лямбда AST · строки 325–331

```
324 Захват лямбды — [this, &MenuBuilder, MetadataDesc]
326 Если (IsSubAssemblyCompatible(SubAssemblyID, *MetadataDesc))
328   Вызывает AddMenuEntryForAsset(MenuBuilder, SubAssemblyID, DisplayName)
330 Возвращает true
```

<a id="sym-860521"></a>

## SAssemblyMetadataLink::AddMenuEntryForAsset

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SAssemblyMetadataLink.cpp, строка 335 · function

```
void SAssemblyMetadataLink::AddMenuEntryForAsset(FMenuBuilder & MenuBuilder,FGuid AssetID,const FText & DisplayName)
```

AST · строки 335–365

```
338 Объявляет — FSlateIcon AssetIcon = FSlateIconFinder::FindIconForClass(UCineAssembly::StaticClass());
340 Если (UCineAssembly* Assembly = WeakAssembly.Get())
342   Если (const FAssemblyAssociatedAssetDesc* AssetDesc = Algo::FindBy(Assembly->AssociatedAssets, AssetID, &FAssemblyAssociatedAssetDesc::AssetID))
344     Записывает в AssetIcon значение FSlateIconFinder::FindIconForClass(AssetDesc->AssetClass.Get())
348 Объявляет — const FString CurrentKey = MetadataKey.Get();
349 Объявляет — const FText Tooltip = IsAssetLinked(CurrentKey, AssetID) ? FText::Format(LOCTEXT("UnlinkTooltip", "Unlink from '{0}'"), DisplayName) : FText::Format(LOCTEXT("LinkTooltip", "Link to '{0}'"), DisplayName);
353 Вызывает MenuBuilder.AddMenuEntry( DisplayName, Tooltip, AssetIcon, FUIAction( FExecuteAction::CreateSP(this, &SAssemblyMetadataLink::ToggleMetadataLink, CurrentKey, AssetID), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SAssemblyMetadataLink::IsAssetLinked, CurrentKey, AssetID) ), NAME_None, EUserInterfaceActionType::RadioButton )
```

<a id="sym-860522"></a>

## SAssemblyMetadataLink::ToggleMetadataLink

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SAssemblyMetadataLink.cpp, строка 367 · function

```
void SAssemblyMetadataLink::ToggleMetadataLink(FString InMetadataKey,FGuid InAssetID)
```

AST · строки 367–396

```
369 Объявляет — UCineAssembly* Assembly = WeakAssembly.Get();
370 Если (!Assembly)
372   Завершает вызов без значения
375 Вызывает Assembly->Modify()
376 Если (IsAssetLinked(InMetadataKey, InAssetID))
378   Вызывает Assembly->MetadataLinks.Remove(InMetadataKey)
380 Иначе
382   Вызывает Assembly->MetadataLinks.Add(InMetadataKey, InAssetID)
384   Если (InMetadataKey == UCineAssemblySchema::DefaultLevelMetadataKey)
386     Если (UCineAssemblySchema* Schema = Assembly->GetTypedOuter<UCineAssemblySchema>())
388       Если (!Schema->bOverrideDefaultLevel)
390         Вызывает Schema->Modify()
391         Записывает в Schema->bOverrideDefaultLevel значение true
```

<a id="sym-860523"></a>

## SAssemblyMetadataLink::UnlinkAll

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SAssemblyMetadataLink.cpp, строка 398 · function

```
void SAssemblyMetadataLink::UnlinkAll()
```

AST · строки 398–429

```
400 Объявляет — UCineAssembly* Assembly = WeakAssembly.Get();
401 Если (!Assembly)
403   Завершает вызов без значения
406 Объявляет — const FScopedTransaction Transaction(bIsAssetMode ? LOCTEXT("UnlinkAllAssetTransaction", "Unlink all metadata fields from asset") : LOCTEXT("UnlinkAllFieldTransaction", "Unlink metadata field"));
407 Вызывает Assembly->Modify()
409 Если (bIsAssetMode)
411   Объявляет — TArray<FString> KeysToRemove;
412   Перебор — for (const TPair<FString, FGuid>& MetadataLink : Assembly->MetadataLinks)
414     Если (MetadataLink.Value == AssociatedAssetID)
416       Вызывает KeysToRemove.Add(MetadataLink.Key)
420   Перебор — for (const FString& Key : KeysToRemove)
422     Вызывает Assembly->MetadataLinks.Remove(Key)
425 Иначе
427   Вызывает Assembly->MetadataLinks.Remove(MetadataKey.Get())
```

<a id="sym-860524"></a>

## SAssemblyMetadataLink::IsAssetLinked

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SAssemblyMetadataLink.cpp, строка 431 · function

```
bool SAssemblyMetadataLink::IsAssetLinked(FString InMetadataKey,FGuid InAssetID) const
```

AST · строки 431–439

```
433 Если (UCineAssembly* Assembly = WeakAssembly.Get())
435   Объявляет — const FGuid* LinkedID = Assembly->MetadataLinks.Find(InMetadataKey);
436   Возвращает LinkedID && *LinkedID == InAssetID
438 Возвращает false
```

<a id="sym-860525"></a>

## SAssemblyMetadataLink::HasAnyLink

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SAssemblyMetadataLink.cpp, строка 441 · function

```
bool SAssemblyMetadataLink::HasAnyLink() const
```

AST · строки 441–469

```
443 Объявляет — UCineAssembly* Assembly = WeakAssembly.Get();
444 Если (!Assembly)
446   Возвращает false
449 Если (bIsAssetMode)
452   Перебор — for (const TPair<FString, FGuid>& MetadataLink : Assembly->MetadataLinks)
454     Если (MetadataLink.Value == AssociatedAssetID)
456       Возвращает true
459   Возвращает false
461 Иначе
461   Если (const UCineAssemblySchema* Schema = GetSchema())
463     Объявляет — const FString CurrentKey = MetadataKey.Get();
464     Объявляет — const bool bKeyIsValid = Schema->FindMetadataDesc(CurrentKey) != nullptr;
465     Возвращает bKeyIsValid && Assembly->MetadataLinks.Contains(CurrentKey)
468 Возвращает false
```

<a id="sym-860526"></a>

## SAssemblyMetadataLink::GetLinkButtonVisibility

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SAssemblyMetadataLink.cpp, строка 471 · function

```
EVisibility SAssemblyMetadataLink::GetLinkButtonVisibility() const
```

AST · строки 471–519

```
473 Объявляет — UCineAssembly* Assembly = WeakAssembly.Get();
474 Объявляет — const UCineAssemblySchema* Schema = GetSchema();
475 Если (!Assembly || !Schema)
477   Возвращает EVisibility::Collapsed
480 Если (bIsAssetMode)
483   Объявляет — bool bHasCompatibleField = false;
484   Вызывает Schema->ForEachMetadataDesc([this, &bHasCompatibleField](const FAssemblyMetadataDesc& MetadataDesc) { bHasCompatibleField = IsMetadataDescCompatible(MetadataDesc); return !bHasCompatibleField; })
489   Возвращает bHasCompatibleField ? EVisibility::Visible : EVisibility::Collapsed
491 Иначе
491   Если (const FAssemblyMetadataDesc* MetadataDesc = Schema->FindMetadataDesc(MetadataKey.Get()))
494     Если (MetadataDesc->Type == ECineAssemblyMetadataType::String || MetadataDesc->Type == ECineAssemblyMetadataType::AssetPath)
496       Объявляет — const UClass* AllowedClass = MetadataDesc->AssetClass.ResolveClass();
497       Объявляет — const bool bHasCompatibleAsset = Assembly->AssociatedAssets.ContainsByPredicate([this, AllowedClass](const FAssemblyAssociatedAssetDesc& AssetDesc) { return IsAssetClassCompatible(AssetDesc.AssetClass.Get(), AllowedClass); });
498       Если (bHasCompatibleAsset)
500         Возвращает EVisibility::Visible
505     Объявляет — bool bHasCompatibleSubAssembly = false;
506     Вызывает ForEachSubAssembly([this, MetadataDesc, &bHasCompatibleSubAssembly](FGuid SubAssemblyID, const FText&, const UCineAssemblySchema*) { bHasCompatibleSubAssembly = IsSubAssemblyCompatible(SubAssemblyID, *MetadataDesc); return !bHasCompatibleSubAssembly; // Stop on first match })
512     Если (bHasCompatibleSubAssembly)
514       Возвращает EVisibility::Visible
518 Возвращает EVisibility::Collapsed
```

<a id="sym-860527"></a>

## SAssemblyMetadataLink::GetLinkButtonVisibility::__anon5bd48f100402

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SAssemblyMetadataLink.cpp, строка 485 · function

```
SAssemblyMetadataLink::GetLinkButtonVisibility::__anon5bd48f100402(const FAssemblyMetadataDesc& MetadataDesc)
```

Лямбда AST · строки 485–488

```
484 Захват лямбды — [this, &bHasCompatibleField]
486 Записывает в bHasCompatibleField значение IsMetadataDescCompatible(MetadataDesc)
487 Возвращает !bHasCompatibleField
```

<a id="sym-860528"></a>

## SAssemblyMetadataLink::GetLinkButtonVisibility::__anon5bd48f100502

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SAssemblyMetadataLink.cpp, строка 497 · function

```
SAssemblyMetadataLink::GetLinkButtonVisibility::__anon5bd48f100502(const FAssemblyAssociatedAssetDesc& AssetDesc)
```

Лямбда AST · строки 497–497

```
497 Захват лямбды — [this, AllowedClass]
497 Возвращает IsAssetClassCompatible(AssetDesc.AssetClass.Get(), AllowedClass)
```

<a id="sym-860529"></a>

## SAssemblyMetadataLink::GetLinkButtonVisibility::__anon5bd48f100602

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SAssemblyMetadataLink.cpp, строка 507 · function

```
SAssemblyMetadataLink::GetLinkButtonVisibility::__anon5bd48f100602(FGuid SubAssemblyID, const FText&, const UCineAssemblySchema*)
```

Лямбда AST · строки 507–510

```
506 Захват лямбды — [this, MetadataDesc, &bHasCompatibleSubAssembly]
508 Записывает в bHasCompatibleSubAssembly значение IsSubAssemblyCompatible(SubAssemblyID, *MetadataDesc)
509 Возвращает !bHasCompatibleSubAssembly
```

<a id="sym-860530"></a>

## SAssemblyMetadataLink::GetLinkButtonColor

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SAssemblyMetadataLink.cpp, строка 521 · function

```
FSlateColor SAssemblyMetadataLink::GetLinkButtonColor() const
```

AST · строки 521–524

```
523 Возвращает HasAnyLink() ? FStyleColors::White : FSlateColor::UseSubduedForeground()
```

<a id="sym-860531"></a>

## SAssemblyMetadataLink::GetLinkedAssetTemplateText

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SAssemblyMetadataLink.cpp, строка 526 · function

```
FText SAssemblyMetadataLink::GetLinkedAssetTemplateText() const
```

AST · строки 526–568

```
528 Если (bIsAssetMode)
531   Возвращает FText::GetEmpty()
534 Объявляет — UCineAssembly* Assembly = WeakAssembly.Get();
535 Если (!Assembly)
537   Возвращает FText::GetEmpty()
540 Объявляет — const FGuid* LinkedID = Assembly->MetadataLinks.Find(MetadataKey.Get());
541 Если (!LinkedID)
543   Возвращает FText::GetEmpty()
546 Если (const FAssemblyAssociatedAssetDesc* AssetDesc = Algo::FindBy(Assembly->AssociatedAssets, *LinkedID, &FAssemblyAssociatedAssetDesc::AssetID))
548   Возвращает FText::FromString(AssetDesc->AssetName.Template)
551 Объявляет — FText SubAssemblyName;
552 Вызывает ForEachSubAssembly([&LinkedID, &SubAssemblyName](FGuid ID, const FText& DisplayName, const UCineAssemblySchema*) { if (ID == *LinkedID) { SubAssemblyName = DisplayName; return false; } return true; })
562 Если (!SubAssemblyName.IsEmpty())
564   Возвращает SubAssemblyName
567 Возвращает LOCTEXT("LinkedAssetNotFound", "(Linked target not found)")
```

<a id="sym-860532"></a>

## SAssemblyMetadataLink::GetLinkedAssetTemplateText::__anon5bd48f100702

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SAssemblyMetadataLink.cpp, строка 553 · function

```
SAssemblyMetadataLink::GetLinkedAssetTemplateText::__anon5bd48f100702(FGuid ID, const FText& DisplayName, const UCineAssemblySchema*)
```

Лямбда AST · строки 553–560

```
552 Захват лямбды — [&LinkedID, &SubAssemblyName]
554 Если (ID == *LinkedID)
556   Записывает в SubAssemblyName значение DisplayName
557   Возвращает false
559 Возвращает true
```

<a id="sym-860533"></a>

## SAssemblyMetadataLink::UpdateNamingTokensContext

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SAssemblyMetadataLink.cpp, строка 570 · function

```
void SAssemblyMetadataLink::UpdateNamingTokensContext()
```

AST · строки 570–599

```
572 Если (!NamingTokensContext.IsValid())
574   Завершает вызов без значения
577 Объявляет — UCineAssembly* Assembly = WeakAssembly.Get();
578 Если (!Assembly)
580   Записывает в NamingTokensContext->Assembly значение nullptr
581   Завершает вызов без значения
585 Если (!bIsAssetMode)
587   Если (const FGuid* LinkedID = Assembly->MetadataLinks.Find(MetadataKey.Get()))
589     Если (UCineAssembly* LinkedSubAssembly = Assembly->FindSubAssembly(*LinkedID))
591       Записывает в NamingTokensContext->Assembly значение LinkedSubAssembly
592       Завершает вызов без значения
598 Записывает в NamingTokensContext->Assembly значение Assembly
```

<a id="sym-860534"></a>

## SAssemblyMetadataLink::GetLinkedAssetIcon

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SAssemblyMetadataLink.cpp, строка 601 · function

```
const FSlateBrush * SAssemblyMetadataLink::GetLinkedAssetIcon() const
```

AST · строки 601–628

```
603 Если (bIsAssetMode)
605   Возвращает nullptr
608 Объявляет — UCineAssembly* Assembly = WeakAssembly.Get();
609 Если (!Assembly)
611   Возвращает nullptr
614 Объявляет — const FGuid* LinkedID = Assembly->MetadataLinks.Find(MetadataKey.Get());
615 Если (!LinkedID)
617   Возвращает nullptr
622 Объявляет — const UClass* IconClass = UCineAssembly::StaticClass();
623 Если (const FAssemblyAssociatedAssetDesc* AssetDesc = Algo::FindBy(Assembly->AssociatedAssets, *LinkedID, &FAssemblyAssociatedAssetDesc::AssetID))
625   Записывает в IconClass значение AssetDesc->AssetClass.Get()
627 Возвращает FSlateIconFinder::FindIconForClass(IconClass ? IconClass : UObject::StaticClass()).GetIcon()
```

<a id="sym-860535"></a>

## SAssemblyMetadataLink::GetLinkedAssetIconVisibility

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SAssemblyMetadataLink.cpp, строка 630 · function

```
EVisibility SAssemblyMetadataLink::GetLinkedAssetIconVisibility() const
```

AST · строки 630–633

```
632 Возвращает GetLinkedAssetIcon() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-860536"></a>

## SAssemblyMetadataLink::GetSchema

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SAssemblyMetadataLink.cpp, строка 635 · function

```
const UCineAssemblySchema * SAssemblyMetadataLink::GetSchema() const
```

AST · строки 635–649

```
637 Объявляет — UCineAssembly* Assembly = WeakAssembly.Get();
638 Если (!Assembly)
640   Возвращает nullptr
644 Если (const UCineAssemblySchema* Schema = Assembly->GetTypedOuter<UCineAssemblySchema>())
646   Возвращает Schema
648 Возвращает Assembly->GetSchema()
```

<a id="sym-860537"></a>

## SAssemblyMetadataLink::IsAssetClassCompatible

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SAssemblyMetadataLink.cpp, строка 651 · function

```
bool SAssemblyMetadataLink::IsAssetClassCompatible(const UClass * InAssetClass,const UClass * InFilterClass) const
```

AST · строки 651–658

```
653 Если (!InFilterClass)
655   Возвращает true
657 Возвращает InAssetClass && InAssetClass->IsChildOf(InFilterClass)
```

<a id="sym-860538"></a>

## SAssemblyMetadataLink::IsSchemaCompatible

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SAssemblyMetadataLink.cpp, строка 660 · function

```
bool SAssemblyMetadataLink::IsSchemaCompatible(FGuid InSubAssemblyID,const FSoftObjectPath & InSchemaType) const
```

AST · строки 660–679

```
662 Если (!InSchemaType.IsValid())
664   Возвращает true
667 Объявляет — bool bIsCompatible = false;
668 Вызывает ForEachSubAssembly([&](FGuid ID, const FText&, const UCineAssemblySchema* Schema) { if (ID == InSubAssemblyID) { bIsCompatible = Schema && InSchemaType == FSoftObjectPath(Schema); return false; } return true; })
678 Возвращает bIsCompatible
```

<a id="sym-860539"></a>

## SAssemblyMetadataLink::IsSchemaCompatible::__anon5bd48f100802

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SAssemblyMetadataLink.cpp, строка 669 · function

```
SAssemblyMetadataLink::IsSchemaCompatible::__anon5bd48f100802(FGuid ID, const FText&, const UCineAssemblySchema* Schema)
```

Лямбда AST · строки 669–676

```
668 Захват лямбды — [&]
670 Если (ID == InSubAssemblyID)
672   Записывает в bIsCompatible значение Schema && InSchemaType == FSoftObjectPath(Schema)
673   Возвращает false
675 Возвращает true
```

<a id="sym-860540"></a>

## SAssemblyMetadataLink::IsMetadataDescCompatible

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SAssemblyMetadataLink.cpp, строка 681 · function

```
bool SAssemblyMetadataLink::IsMetadataDescCompatible(const FAssemblyMetadataDesc & InMetadataDesc) const
```

AST · строки 681–724

```
683 Выбор ветви — switch(InMetadataDesc.Type)
685   Ветка ECineAssemblyMetadataType::String
686     Возвращает true
688   Ветка ECineAssemblyMetadataType::AssetPath
690     Объявляет — const UClass* AssetClass = nullptr;
691     Если (UCineAssembly* Assembly = WeakAssembly.Get())
693       Если (const FAssemblyAssociatedAssetDesc* AssetDesc = Algo::FindBy(Assembly->AssociatedAssets, AssociatedAssetID, &FAssemblyAssociatedAssetDesc::AssetID))
695         Записывает в AssetClass значение AssetDesc->AssetClass.Get()
698     Возвращает IsAssetClassCompatible(AssetClass, InMetadataDesc.AssetClass.ResolveClass())
701   Ветка ECineAssemblyMetadataType::CineAssembly
704     Если (UCineAssembly* Assembly = WeakAssembly.Get())
706       Если (Algo::FindBy(Assembly->AssociatedAssets, AssociatedAssetID, &FAssemblyAssociatedAssetDesc::AssetID))
708         Возвращает false
711     Возвращает IsSchemaCompatible(AssociatedAssetID, InMetadataDesc.SchemaType)
714   Ветка ECineAssemblyMetadataType::Bool
715   Ветка ECineAssemblyMetadataType::Integer
716   Ветка ECineAssemblyMetadataType::Float
717     Возвращает false
719   Ветка default
720     Вызывает checkNoEntry()
723 Возвращает false
```

<a id="sym-860541"></a>

## SAssemblyMetadataLink::IsSubAssemblyCompatible

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SAssemblyMetadataLink.cpp, строка 726 · function

```
bool SAssemblyMetadataLink::IsSubAssemblyCompatible(FGuid InSubAssemblyID,const FAssemblyMetadataDesc & InMetadataDesc) const
```

AST · строки 726–749

```
728 Выбор ветви — switch (InMetadataDesc.Type)
730   Ветка ECineAssemblyMetadataType::String
731     Возвращает true
733   Ветка ECineAssemblyMetadataType::AssetPath
734     Возвращает IsAssetClassCompatible(UCineAssembly::StaticClass(), InMetadataDesc.AssetClass.ResolveClass())
736   Ветка ECineAssemblyMetadataType::CineAssembly
737     Возвращает IsSchemaCompatible(InSubAssemblyID, InMetadataDesc.SchemaType)
739   Ветка ECineAssemblyMetadataType::Bool
740   Ветка ECineAssemblyMetadataType::Integer
741   Ветка ECineAssemblyMetadataType::Float
742     Возвращает false
744   Ветка default
745     Вызывает checkNoEntry()
748 Возвращает false
```

<a id="sym-860542"></a>

## SAssemblyMetadataLink::ForEachSubAssembly

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SAssemblyMetadataLink.cpp, строка 751 · function

```
void SAssemblyMetadataLink::ForEachSubAssembly(TFunctionRef<bool (FGuid ID,const FText & DisplayName,const UCineAssemblySchema * Schema)> Visitor) const
```

AST · строки 751–794

```
753 Объявляет — UCineAssembly* Assembly = WeakAssembly.Get();
754 Если (!Assembly)
756   Завершает вызов без значения
761 Объявляет — const bool bIsTemplateAssembly = Assembly->GetTypedOuter<UCineAssemblySchema>() != nullptr;
762 Если (bIsTemplateAssembly)
764   Если (UMovieScene* MovieScene = Assembly->GetMovieScene())
766     Перебор — for (UMovieSceneSection* Section : MovieScene->GetAllSections())
768       Если (UMovieSceneSubAssemblySection* SubAssemblySection = Cast<UMovieSceneSubAssemblySection>(Section))
770         Если (SubAssemblySection->IsTemplateSection())
772           Если (!Visitor(SubAssemblySection->GetSectionID(), SubAssemblySection->GetSequenceName(), SubAssemblySection->GetTemplateSchema()))
774             Завершает вызов без значения
781 Иначе
783   Перебор — for (UMovieSceneSubSection* SubSection : Assembly->SubAssemblies)
785     Если (UCineAssembly* SubAssembly = Cast<UCineAssembly>(SubSection ? SubSection->GetSequence() : nullptr))
787       Если (!Visitor(SubAssembly->GetAssemblyGuid(), FText::FromString(SubAssembly->AssemblyName.Template), SubAssembly->GetSchema()))
789         Завершает вызов без значения
```

<a id="sym-860543"></a>

## SAssemblyMetadataLink::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SAssemblyMetadataLink.h, строка 29 · function

```
SAssemblyMetadataLink::SLATE_BEGIN_ARGS(SAssemblyMetadataLink)
```

AST · строки 29–31

```
30 Инициализирует — : _EvaluateTokens(false)
31 Пустое тело функции.
```

<a id="sym-860544"></a>

## SAssemblyMetadataLink::SLATE_DEFAULT_SLOT

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SAssemblyMetadataLink.h, строка 34 · prototype

```
SAssemblyMetadataLink::SLATE_DEFAULT_SLOT(FArguments,UnlinkedValueWidget)
```

[Одноимённые определения макроса](macros.md#macro-1808)

Комментарий исходника

```
Optional value widget to show when unlinked. Only applicable to Metadata Mode
```

<a id="sym-860545"></a>

## SAssemblyMetadataLink::Construct

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SAssemblyMetadataLink.h, строка 48 · prototype

```
void SAssemblyMetadataLink::Construct(const FArguments & InArgs,UCineAssembly * InAssembly,const TAttribute<FString> & InMetadataKey)
```

[Разбор связанной реализации](symbols-0861.md#sym-860513)

Комментарий исходника

```
Metadata Mode. 
InMetadataKey is a TAttribute to prevent the widget from caching a FString Key that could be renamed.
```

<a id="sym-860546"></a>

## SAssemblyMetadataLink::ConstructInternal

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SAssemblyMetadataLink.h, строка 52 · prototype

```
void SAssemblyMetadataLink::ConstructInternal(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0861.md#sym-860514)

Комментарий исходника

```
Shared widget construction for Asset and Metadata modes
```

<a id="sym-860547"></a>

## SAssemblyMetadataLink::BuildMenuContent

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SAssemblyMetadataLink.h, строка 55 · prototype

```
TSharedRef<SWidget> SAssemblyMetadataLink::BuildMenuContent()
```

[Разбор связанной реализации](symbols-0861.md#sym-860517)

Комментарий исходника

```
Builds the dropdown menu content showing the link options
```

<a id="sym-860548"></a>

## SAssemblyMetadataLink::BuildAssetModeMenu

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SAssemblyMetadataLink.h, строка 58 · prototype

```
void SAssemblyMetadataLink::BuildAssetModeMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0861.md#sym-860518)

Комментарий исходника

```
Builds the asset mode dropdown menu options with metadata fields this asset can link to
```

<a id="sym-860549"></a>

## SAssemblyMetadataLink::BuildMetadataModeMenu

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SAssemblyMetadataLink.h, строка 61 · prototype

```
void SAssemblyMetadataLink::BuildMetadataModeMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0861.md#sym-860519)

Комментарий исходника

```
Builds the metadata mode dropdown menu options with associated assets and SubAssemblies this field can link to
```

<a id="sym-860550"></a>

## SAssemblyMetadataLink::AddMenuEntryForAsset

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SAssemblyMetadataLink.h, строка 64 · prototype

```
void SAssemblyMetadataLink::AddMenuEntryForAsset(FMenuBuilder & MenuBuilder,FGuid AssetID,const FText & DisplayName)
```

[Разбор связанной реализации](symbols-0861.md#sym-860521)

Комментарий исходника

```
Adds a menu entry to the dropdown menu content for the input Asset
```

<a id="sym-860551"></a>

## SAssemblyMetadataLink::ToggleMetadataLink

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SAssemblyMetadataLink.h, строка 67 · prototype

```
void SAssemblyMetadataLink::ToggleMetadataLink(FString InMetadataKey,FGuid InAssetID)
```

[Разбор связанной реализации](symbols-0861.md#sym-860522)

Комментарий исходника

```
Toggles a link between a metadata key and an asset GUID
```

<a id="sym-860552"></a>

## SAssemblyMetadataLink::IsAssetLinked

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SAssemblyMetadataLink.h, строка 70 · prototype

```
bool SAssemblyMetadataLink::IsAssetLinked(FString InMetadataKey,FGuid InAssetID) const
```

[Разбор связанной реализации](symbols-0861.md#sym-860524)

Комментарий исходника

```
Whether the input metadata key and associated asset are currently linked
```

<a id="sym-860553"></a>

## SAssemblyMetadataLink::HasAnyLink

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SAssemblyMetadataLink.h, строка 76 · prototype

```
bool SAssemblyMetadataLink::HasAnyLink() const
```

[Разбор связанной реализации](symbols-0861.md#sym-860525)

Комментарий исходника

```
AssetMode: Whether the tracked AssociatedAssetID is linked to any metadata field
MetadataMode: Whether the tracked MetadataKey is linked to any associated asset
```

<a id="sym-860554"></a>

## SAssemblyMetadataLink::UnlinkAll

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SAssemblyMetadataLink.h, строка 83 · prototype

```
void SAssemblyMetadataLink::UnlinkAll()
```

[Разбор связанной реализации](symbols-0861.md#sym-860523)

Комментарий исходника

```
Clears every metadata link relevant to this widget's mode in a single transaction.
AssetMode: removes every MetadataLinks entry that points at the tracked AssociatedAssetID.
MetadataMode: removes the MetadataLinks entry for the tracked MetadataKey.
```

<a id="sym-860555"></a>

## SAssemblyMetadataLink::GetLinkButtonVisibility

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SAssemblyMetadataLink.h, строка 86 · prototype

```
EVisibility SAssemblyMetadataLink::GetLinkButtonVisibility() const
```

[Разбор связанной реализации](symbols-0861.md#sym-860526)

Комментарий исходника

```
Determines the visibility of the link button
```

<a id="sym-860556"></a>

## SAssemblyMetadataLink::GetLinkButtonColor

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SAssemblyMetadataLink.h, строка 89 · prototype

```
FSlateColor SAssemblyMetadataLink::GetLinkButtonColor() const
```

[Разбор связанной реализации](symbols-0861.md#sym-860530)

Комментарий исходника

```
Returns the link button icon color based on link status
```

<a id="sym-860557"></a>

## SAssemblyMetadataLink::GetLinkedAssetTemplateText

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SAssemblyMetadataLink.h, строка 95 · prototype

```
FText SAssemblyMetadataLink::GetLinkedAssetTemplateText() const
```

[Разбор связанной реализации](symbols-0861.md#sym-860531)

Комментарий исходника

```
Returns the linked target's (unresolved) template text. Token evaluation is handled by the SNamingTokensEditableTextBox
when EvaluateTokens is true, using NamingTokensContext as its evaluation context.
```

<a id="sym-860558"></a>

## SAssemblyMetadataLink::UpdateNamingTokensContext

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SAssemblyMetadataLink.h, строка 98 · prototype

```
void SAssemblyMetadataLink::UpdateNamingTokensContext()
```

[Разбор связанной реализации](symbols-0861.md#sym-860533)

Комментарий исходника

```
Updates NamingTokensContext->Assembly to match the current link target so token evaluation resolves correctly.
```

<a id="sym-860559"></a>

## SAssemblyMetadataLink::GetLinkedAssetIcon

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SAssemblyMetadataLink.h, строка 101 · prototype

```
const FSlateBrush * SAssemblyMetadataLink::GetLinkedAssetIcon() const
```

[Разбор связанной реализации](symbols-0861.md#sym-860534)

Комментарий исходника

```
Returns the class icon for the linked target, or nullptr if the target can't be resolved.
```

<a id="sym-860560"></a>

## SAssemblyMetadataLink::GetLinkedAssetIconVisibility

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SAssemblyMetadataLink.h, строка 104 · prototype

```
EVisibility SAssemblyMetadataLink::GetLinkedAssetIconVisibility() const
```

[Разбор связанной реализации](symbols-0861.md#sym-860535)

Комментарий исходника

```
Collapses the linked asset icon slot when no icon can be resolved.
```

<a id="sym-860561"></a>

## SAssemblyMetadataLink::GetSchema

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SAssemblyMetadataLink.h, строка 107 · prototype

```
const UCineAssemblySchema * SAssemblyMetadataLink::GetSchema() const
```

[Разбор связанной реализации](symbols-0861.md#sym-860536)

Комментарий исходника

```
Returns the schema that defines the assembly's metadata fields
```

<a id="sym-860562"></a>

## SAssemblyMetadataLink::IsAssetClassCompatible

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SAssemblyMetadataLink.h, строка 110 · prototype

```
bool SAssemblyMetadataLink::IsAssetClassCompatible(const UClass * InAssetClass,const UClass * InFilterClass) const
```

[Разбор связанной реализации](symbols-0861.md#sym-860537)

Комментарий исходника

```
Whether the AssetClass is compatible with the FilterClass. Always returns true if FilterClass is nullptr.
```

<a id="sym-860563"></a>

## SAssemblyMetadataLink::IsSchemaCompatible

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SAssemblyMetadataLink.h, строка 113 · prototype

```
bool SAssemblyMetadataLink::IsSchemaCompatible(FGuid InSubAssemblyID,const FSoftObjectPath & InSchemaType) const
```

[Разбор связанной реализации](symbols-0861.md#sym-860538)

Комментарий исходника

```
Whether the input SubAssembly has a schema that is compatible with the input SchemaType filter. Always return true if SchemaType is not specified.
```

<a id="sym-860564"></a>

## SAssemblyMetadataLink::IsMetadataDescCompatible

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SAssemblyMetadataLink.h, строка 116 · prototype

```
bool SAssemblyMetadataLink::IsMetadataDescCompatible(const FAssemblyMetadataDesc & InMetadataDesc) const
```

[Разбор связанной реализации](symbols-0861.md#sym-860540)

Комментарий исходника

```
Whether the input metadata desc is compatible for linking with this asset
```

<a id="sym-860565"></a>

## SAssemblyMetadataLink::IsSubAssemblyCompatible

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SAssemblyMetadataLink.h, строка 119 · prototype

```
bool SAssemblyMetadataLink::IsSubAssemblyCompatible(FGuid InSubAssemblyID,const FAssemblyMetadataDesc & InMetadataDesc) const
```

[Разбор связанной реализации](symbols-0861.md#sym-860541)

Комментарий исходника

```
Whether the input SubAssembly is compatible for linking with the input metadata desc
```

<a id="sym-860566"></a>

## SAssemblyMetadataLink::ForEachSubAssembly

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SAssemblyMetadataLink.h, строка 122 · prototype

```
void SAssemblyMetadataLink::ForEachSubAssembly(TFunctionRef<bool (FGuid ID,const FText & DisplayName,const UCineAssemblySchema * Schema)> Visitor) const
```

[Разбор связанной реализации](symbols-0861.md#sym-860542)

Комментарий исходника

```
Iterates all SubAssemblies of the tracked Assembly and calls the visitor for each
```

<a id="sym-860567"></a>

## UE::CineAssemblyTools::AssetNaming::Private::FAssetNamingClassFilter::FAssetNamingClassFilter

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SAssetNamingPanel.cpp, строка 30 · function

```
UE::CineAssemblyTools::AssetNaming::Private::FAssetNamingClassFilter::FAssetNamingClassFilter()
```

AST · строки 30–38

```
32 Объявляет — IAssetTools& AssetTools = FModuleManager::GetModuleChecked<FAssetToolsModule>("AssetTools").Get();
33 Объявляет — TArray<UFactory*> Factories = AssetTools.GetNewAssetFactories();
34 Перебор — for (UFactory* Factory : Factories)
36   Вызывает AllowedAssetClasses.Add(Factory->GetSupportedClass())
```

<a id="sym-860568"></a>

## UE::CineAssemblyTools::AssetNaming::Private::FAssetNamingClassFilter::IsClassAllowed

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SAssetNamingPanel.cpp, строка 40 · function

```
bool UE::CineAssemblyTools::AssetNaming::Private::FAssetNamingClassFilter::IsClassAllowed(const FClassViewerInitializationOptions & InInitOptions,const UClass * InClass,TSharedRef<FClassViewerFilterFuncs> InFilterFuncs)
```

Возвращает результат AllowedAssetClasses.Contains с аргументами InClass. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–43

```
42 Возвращает AllowedAssetClasses.Contains(InClass)
```

<a id="sym-860569"></a>

## UE::CineAssemblyTools::AssetNaming::Private::FAssetNamingClassFilter::IsUnloadedClassAllowed

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SAssetNamingPanel.cpp, строка 45 · function

```
bool UE::CineAssemblyTools::AssetNaming::Private::FAssetNamingClassFilter::IsUnloadedClassAllowed(const FClassViewerInitializationOptions & InInitOptions,const TSharedRef<const class IUnloadedBlueprintData> InUnloadedClassData,TSharedRef<class FClassViewerFilterFuncs> InFilterFuncs)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 45–48

```
47 Возвращает false
```

<a id="sym-860570"></a>

## UE::CineAssemblyTools::AssetNaming::Private::GetFactoryDefaultNameForClass

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SAssetNamingPanel.cpp, строка 54 · function

```
FString UE::CineAssemblyTools::AssetNaming::Private::GetFactoryDefaultNameForClass(const UClass * Class)
```

AST · строки 54–76

```
56 Объявляет — const IAssetTools& AssetTools = FModuleManager::LoadModuleChecked<FAssetToolsModule>("AssetTools").Get();
58 Объявляет — FString FactoryDefaultName;
59 Перебор — for (UFactory* Factory : AssetTools.GetNewAssetFactories())
61   Объявляет — UClass* SupportedClass = Factory->GetSupportedClass();
63   Если (SupportedClass != nullptr && SupportedClass == Class)
65     Записывает в FactoryDefaultName значение Factory->GetDefaultNewAssetName()
66     Выходит из ближайшего цикла или switch — break;
70 Если (FactoryDefaultName.IsEmpty())
72   Записывает в FactoryDefaultName значение FString::Printf(TEXT("New%s"), *Class->GetName())
75 Возвращает FactoryDefaultName
```

<a id="sym-860571"></a>

## SAssetNamingPanel::Construct

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SAssetNamingPanel.cpp, строка 83 · function

```
void SAssetNamingPanel::Construct(const FArguments & InArgs)
```

AST · строки 83–233

```
85 Объявляет — using namespace UE::CineAssemblyTools::AssetNaming::Private;
88 Объявляет — UProductionSettings* ProductionSettings = GetMutableDefault<UProductionSettings>();
89 Записывает в ActiveProductionChangedHandle значение ProductionSettings->OnActiveProductionChanged().AddSP(this, &SAssetNamingPanel::UpdateAssetNamingList)
92 Вызывает UpdateAssetNamingList()
95 Объявляет — auto IsActiveProductionValid = []() -> bool { const UProductionSettings* const ProductionSettings = GetDefault<UProductionSettings>(); TOptional<const FCinematicProduction> ActiveProduction = ProductionSettings->GetActiveProduction(); return ActiveProduction.IsSet(); };
102 Объявляет — auto OnCreateNewNaming = [this]() -> FReply { AssetNamingListItems.Add(MakeShared<FAssetNamingRowData>()); if (AssetNamingListView) { AssetNamingListView->RequestListRefresh(); } return FReply::Handled(); };
114 Операция — ChildSlot [ SNew(SVerticalBox) // Active Production Selector + SVerticalBox::Slot() .AutoHeight() [ SNew(SActiveProductionCombo) ] // Separator + SVerticalBox::Slot() .AutoHeight() [ SNew(SSeparator) .Orientation(Orient_Horizontal) .Thickness(2.0f) ] // Asset Naming Panel + SVerticalBox::Slot() .FillHeight(1.0f) [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("Brushes.Panel")) .Padding(16.0f) [ SNew(SVerticalBox) // Title + SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 0.0f, 0.0f, 4.0f) [ SNew(STextBlock) .Text(LOCTEXT("AssetNamingTitle", "Production Settings")) .Font(FCineAssemblyToolsStyle::Get().GetFontStyle("ProductionWizard.TitleFont")) ] // Heading + SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 0.0f, 0.0f, 4.0f) [ SNew(STextBlock) .Text(LOCTEXT("AssetNamingHeading", "Asset Naming")) .Font(FCineAssemblyToolsStyle::Get().GetFontStyle("ProductionWizard.HeadingFont")) ] // Info Text + SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 0.0f, 0.0f, 16.0f) [ SNew(STextBlock) .Text(LOCTEXT("AssetNamingInfoText", "For each asset class, you can set a name to be used automatically for newly created assets. This helps keep asset names consistent across your project.")) .AutoWrapText(true) ] // Create New Naming Button + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Left) .Padding(0.0f, 0.0f, 0.0f, 8.0f) [ SNew(SButton) .ContentPadding(FMargin(2.0f)) .OnClicked_Lambda(OnCreateNewNaming) .IsEnabled_Lambda(IsActiveProductionValid) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(0.0f, 0.0f, 4.0f, 0.0f) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.Plus")) .ColorAndOpacity(FStyleColors::AccentGreen) ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(STextBlock).Text(LOCTEXT("CreateNewNamingButton", "Create New Naming")) ] ] ] // Asset Naming List View + SVerticalBox::Slot() .FillHeight(1.0f) [ SAssignNew(AssetNamingListView, SListView<TSharedPtr<FAssetNamingRowData>>) .ListItemsSource(&AssetNamingListItems) .OnGenerateRow(this, &SAssetNamingPanel::OnGenerateAssetNamingRow) .OnMouseButtonDoubleClick(this, &SAssetNamingPanel::OnListViewDoubleClick) .SelectionMode(ESelectionMode::None) .HeaderRow ( SNew(SHeaderRow) + SHeaderRow::Column(ClassColumnName) .DefaultLabel(LOCTEXT("ClassLabel", "Class")) .FillWidth(0.25f) + SHeaderRow::Column(NamingColumnName) .DefaultLabel(LOCTEXT("NamingLabel", "Default Naming")) .FillWidth(0.7f) + SHeaderRow::Column(DeleteColumnName) .DefaultLabel(FText::GetEmpty()) .FillWidth(0.05f) ) ] ] ] ]
```

<a id="sym-860572"></a>

## SAssetNamingPanel::Construct::__anon9728a10b0102

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SAssetNamingPanel.cpp, строка 96 · function

```
bool SAssetNamingPanel::Construct::__anon9728a10b0102()
```

Лямбда AST · строки 96–100

```
95 Захват лямбды — []
97 Объявляет — const UProductionSettings* const ProductionSettings = GetDefault<UProductionSettings>();
98 Объявляет — TOptional<const FCinematicProduction> ActiveProduction = ProductionSettings->GetActiveProduction();
99 Возвращает ActiveProduction.IsSet()
```

<a id="sym-860573"></a>

## SAssetNamingPanel::Construct::__anon9728a10b0202

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SAssetNamingPanel.cpp, строка 103 · function

```
FReply SAssetNamingPanel::Construct::__anon9728a10b0202()
```

Лямбда AST · строки 103–112

```
102 Захват лямбды — [this]
104 Вызывает AssetNamingListItems.Add(MakeShared<FAssetNamingRowData>())
106 Если (AssetNamingListView)
108   Вызывает AssetNamingListView->RequestListRefresh()
111 Возвращает FReply::Handled()
```

<a id="sym-860574"></a>

## SAssetNamingPanel::~SAssetNamingPanel

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SAssetNamingPanel.cpp, строка 235 · function

```
SAssetNamingPanel::~SAssetNamingPanel()
```

AST · строки 235–244

```
237 Если (UObjectInitialized())
239   Если (UProductionSettings* ProductionSettings = GetMutableDefault<UProductionSettings>())
241     Вызывает ProductionSettings->OnActiveProductionChanged().Remove(ActiveProductionChangedHandle)
```

<a id="sym-860575"></a>

## SAssetNamingPanel::UpdateAssetNamingList

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SAssetNamingPanel.cpp, строка 246 · function

```
void SAssetNamingPanel::UpdateAssetNamingList()
```

AST · строки 246–264

```
248 Вызывает AssetNamingListItems.Empty()
250 Объявляет — const UProductionSettings* const ProductionSettings = GetDefault<UProductionSettings>();
251 Объявляет — TOptional<const FCinematicProduction> ActiveProduction = ProductionSettings->GetActiveProduction();
252 Если (ActiveProduction.IsSet())
254   Перебор — for (const TPair<TObjectPtr<const UClass>, FString>& AssetNaming : ActiveProduction.GetValue().DefaultAssetNames)
256     Вызывает AssetNamingListItems.Add(MakeShared<FAssetNamingRowData>(AssetNaming.Key, AssetNaming.Value))
260 Если (AssetNamingListView)
262   Вызывает AssetNamingListView->RequestListRefresh()
```

<a id="sym-860576"></a>

## SAssetNamingPanel::OnGenerateAssetNamingRow

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SAssetNamingPanel.cpp, строка 266 · function

```
TSharedRef<ITableRow> SAssetNamingPanel::OnGenerateAssetNamingRow(TSharedPtr<FAssetNamingRowData> InAssetNaming,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 266–270

```
268 Возвращает SNew(SAssetNamingRow, OwnerTable, InAssetNaming) .OnDeleteRow(this, &SAssetNamingPanel::UpdateAssetNamingList)
```

<a id="sym-860577"></a>

## SAssetNamingPanel::OnListViewDoubleClick

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SAssetNamingPanel.cpp, строка 272 · function

```
void SAssetNamingPanel::OnListViewDoubleClick(TSharedPtr<FAssetNamingRowData> InAssetNaming)
```

AST · строки 272–278

```
274 Если (TSharedPtr<SAssetNamingRow> Widget = StaticCastSharedPtr<SAssetNamingRow>(AssetNamingListView->WidgetFromItem(InAssetNaming)))
276   Вызывает Widget->EditableTextBlock->EnterEditingMode()
```

<a id="sym-860578"></a>

## SAssetNamingRow::Construct

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SAssetNamingPanel.cpp, строка 280 · function

```
void SAssetNamingRow::Construct(const FArguments & Args,const TSharedRef<STableViewBase> & OwnerTableView,const TSharedPtr<FAssetNamingRowData> & InAssetNaming)
```

AST · строки 280–287

```
282 Записывает в AssetNaming значение InAssetNaming
284 Записывает в OnDeleteRow значение Args._OnDeleteRow
286 Вызывает SMultiColumnTableRow<TSharedPtr<FAssetNamingRowData>>::Construct(FSuperRowType::FArguments(), OwnerTableView)
```

<a id="sym-860579"></a>

## SAssetNamingRow::GenerateWidgetForColumn

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SAssetNamingPanel.cpp, строка 289 · function

```
TSharedRef<SWidget> SAssetNamingRow::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 289–365

```
291 Объявляет — using namespace UE::CineAssemblyTools::AssetNaming::Private;
293 Если (ColumnName == ClassColumnName)
295   Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(0.0f, 0.0f, 0.0f, 1.0f) [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("Brushes.Panel")) .Padding(FMargin(4.0, 1.0f)) [ SNew(SClassPropertyEntryBox) .MetaClass(UObject::StaticClass()) .SelectedClass_Lambda([this]() { return AssetNaming->Class; }) .ClassViewerFilters({ MakeShared<FAssetNamingClassFilter>() }) .ShowDisplayNames(true) .OnSetClass(this, &SAssetNamingRow::SetAssetClass) ] ]
313 Иначе
313   Если (ColumnName == NamingColumnName)
315     Объявляет — FNamingTokenFilterArgs FilterArgs;
316     Вызывает FilterArgs.AdditionalNamespacesToInclude.Add(UCineAssemblyNamingTokens::TokenNamespace)
318     Записывает в EditableTextBlock значение SNew(SNamingTokensEditableTextBox) .SupportInlineEdit(true) .ShouldEvaluateTokens(false) .FilterArgs(FilterArgs) .DisplayTokenIcon(false) .DisplayBorderImage(false) .IsReadOnly_Lambda([this]() { return (AssetNaming->Class == nullptr); }) .DisplayErrorMessage_Lambda([this]() { return (AssetNaming->Class != nullptr); }) .Text_Lambda([this]() { return FText::FromString(AssetNaming->DefaultName); }) .OnTextCommitted(this, &SAssetNamingRow::SetDefaultAssetName) .OnValidateTokenizedText(this, &SAssetNamingRow::ValidateDefaultAssetName)
330     Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(1.0f, 0.0f, 0.0f, 1.0f) [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("Brushes.Panel")) .Padding(FMargin(4.0, 1.0f)) .OnMouseButtonDown(this, &SAssetNamingRow::SummonEditMenu) [ EditableTextBlock.ToSharedRef() ] ]
344   Иначе
344     Если (ColumnName == DeleteColumnName)
346       Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(1.0f, 0.0f, 0.0f, 1.0f) [ SNew(SButton) .ButtonStyle(FCineAssemblyToolsStyle::Get(), "ProductionWizard.PanelButton") .ContentPadding(FMargin(0.0f, 0.0f)) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .OnClicked(this, &SAssetNamingRow::DeleteRow) .Content() [ SNew(SImage).Image(FAppStyle::Get().GetBrush("Icons.Delete")) ] ]
364 Возвращает SNullWidget::NullWidget
```

<a id="sym-860580"></a>

## SAssetNamingRow::GenerateWidgetForColumn::__anon9728a10b0302

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SAssetNamingPanel.cpp, строка 306 · function

```
SAssetNamingRow::GenerateWidgetForColumn::__anon9728a10b0302()
```

Лямбда AST · строки 306–306

```
306 Захват лямбды — [this]
306 Возвращает AssetNaming->Class
```

<a id="sym-860581"></a>

## SAssetNamingRow::GenerateWidgetForColumn::__anon9728a10b0402

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SAssetNamingPanel.cpp, строка 324 · function

```
SAssetNamingRow::GenerateWidgetForColumn::__anon9728a10b0402()
```

Лямбда AST · строки 324–324

```
324 Захват лямбды — [this]
324 Возвращает (AssetNaming->Class == nullptr)
```

<a id="sym-860582"></a>

## SAssetNamingRow::GenerateWidgetForColumn::__anon9728a10b0502

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SAssetNamingPanel.cpp, строка 325 · function

```
SAssetNamingRow::GenerateWidgetForColumn::__anon9728a10b0502()
```

Лямбда AST · строки 325–325

```
325 Захват лямбды — [this]
325 Возвращает (AssetNaming->Class != nullptr)
```

<a id="sym-860583"></a>

## SAssetNamingRow::GenerateWidgetForColumn::__anon9728a10b0602

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SAssetNamingPanel.cpp, строка 326 · function

```
SAssetNamingRow::GenerateWidgetForColumn::__anon9728a10b0602()
```

Лямбда AST · строки 326–326

```
326 Захват лямбды — [this]
326 Возвращает FText::FromString(AssetNaming->DefaultName)
```

<a id="sym-860584"></a>

## SAssetNamingRow::SetAssetClass

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SAssetNamingPanel.cpp, строка 367 · function

```
void SAssetNamingRow::SetAssetClass(const UClass * SelectedClass)
```

AST · строки 367–394

```
370 Если (AssetNaming->Class == SelectedClass)
372   Завершает вызов без значения
376 Объявляет — UProductionSettings* ProductionSettings = GetMutableDefault<UProductionSettings>();
377 Вызывает ProductionSettings->RemoveAssetNaming(ProductionSettings->GetActiveProductionID(), AssetNaming->Class)
379 Записывает в AssetNaming->Class значение SelectedClass
381 Если (SelectedClass)
384   Записывает в AssetNaming->DefaultName значение UE::CineAssemblyTools::AssetNaming::Private::GetFactoryDefaultNameForClass(SelectedClass)
387   Вызывает FSlateApplication::Get().SetKeyboardFocus(EditableTextBlock.ToSharedRef())
388   Вызывает EditableTextBlock->EnterEditingMode()
390 Иначе
392   Вызывает AssetNaming->DefaultName.Empty()
```

<a id="sym-860585"></a>

## SAssetNamingRow::SetDefaultAssetName

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SAssetNamingPanel.cpp, строка 396 · function

```
void SAssetNamingRow::SetDefaultAssetName(const FText & InText,ETextCommit::Type InCommitType)
```

AST · строки 396–402

```
398 Записывает в AssetNaming->DefaultName значение InText.ToString()
400 Объявляет — UProductionSettings* ProductionSettings = GetMutableDefault<UProductionSettings>();
401 Вызывает ProductionSettings->AddAssetNaming(ProductionSettings->GetActiveProductionID(), AssetNaming->Class, AssetNaming->DefaultName)
```

<a id="sym-860586"></a>

## SAssetNamingRow::ValidateDefaultAssetName

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SAssetNamingPanel.cpp, строка 404 · function

```
bool SAssetNamingRow::ValidateDefaultAssetName(const FText & InText,FText & OutErrorMessage)
```

AST с фрагментами · строки 404–422

```
407 Если (InText.IsEmpty())
409   Записывает в OutErrorMessage значение LOCTEXT("EmptyNameErrorMessage", "Please provide a default asset name")
410   Возвращает false
415 Объявляет — FString InvalidCharacters = INVALID_OBJECTNAME_CHARACTERS INVALID_LONGPACKAGE_CHARACTERS;
418 Записывает в InvalidCharacters значение InvalidCharacters.Replace(TEXT("{}"), TEXT(""))
419 Записывает в InvalidCharacters значение InvalidCharacters.Replace(TEXT(":"), TEXT(""))
421 Возвращает FName::IsValidXName(InText.ToString(), InvalidCharacters, &OutErrorMessage)
```

<a id="sym-860587"></a>

## SAssetNamingRow::DeleteRow

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SAssetNamingPanel.cpp, строка 424 · function

```
FReply SAssetNamingRow::DeleteRow()
```

AST · строки 424–432

```
426 Объявляет — UProductionSettings* ProductionSettings = GetMutableDefault<UProductionSettings>();
427 Вызывает ProductionSettings->RemoveAssetNaming(ProductionSettings->GetActiveProductionID(), AssetNaming->Class)
429 Вызывает OnDeleteRow.ExecuteIfBound()
431 Возвращает FReply::Handled()
```

<a id="sym-860588"></a>

## SAssetNamingRow::SummonEditMenu

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SAssetNamingPanel.cpp, строка 434 · function

```
FReply SAssetNamingRow::SummonEditMenu(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 434–475

```
437 Если (MouseEvent.GetEffectingButton() == EKeys::RightMouseButton)
439   Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
441   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("RenameAction", "Rename"), LOCTEXT("RenameActionToolTip", "Change the default name for this asset type"), FSlateIcon(FCineAssemblyToolsStyle::StyleName, "Icons.AssetNaming"), FUIAction(FExecuteAction::CreateLambda([this]() { EditableTextBlock->EnterEditingMode(); } )), NAME_None, EUserInterfaceActionType::Button )
454   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("DeleteAction", "Delete"), LOCTEXT("DeleteActionToolTip", "Delete this default naming entry"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Delete"), FUIAction(FExecuteAction::CreateLambda([this]() { DeleteRow(); } )), NAME_None, EUserInterfaceActionType::Button )
463   Объявляет — FWidgetPath WidgetPath = MouseEvent.GetEventPath() != nullptr ? *MouseEvent.GetEventPath() : FWidgetPath();
465   Вызывает FSlateApplication::Get().PushMenu( AsShared(), WidgetPath, MenuBuilder.MakeWidget(), MouseEvent.GetScreenSpacePosition(), FPopupTransitionEffect(FPopupTransitionEffect::ContextMenu) )
474 Возвращает FReply::Handled()
```

<a id="sym-860589"></a>

## SAssetNamingRow::SummonEditMenu::__anon9728a10b0702

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SAssetNamingPanel.cpp, строка 446 · function

```
SAssetNamingRow::SummonEditMenu::__anon9728a10b0702()
```

Лямбда AST · строки 446–448

```
445 Захват лямбды — [this]
447 Вызывает EditableTextBlock->EnterEditingMode()
```

<a id="sym-860590"></a>

## SAssetNamingRow::SummonEditMenu::__anon9728a10b0802

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SAssetNamingPanel.cpp, строка 458 · function

```
SAssetNamingRow::SummonEditMenu::__anon9728a10b0802()
```

Лямбда AST · строки 458–458

```
458 Захват лямбды — [this]
458 Вызывает DeleteRow()
```

<a id="sym-860591"></a>

## DECLARE_DELEGATE

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SAssetNamingPanel.h, строка 21 · prototype

```
DECLARE_DELEGATE(FOnDeleteRow)
```

Явное объявление · строки 21–21

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnDeleteRow). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-860592"></a>

## SAssetNamingRow::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SAssetNamingPanel.h, строка 28 · function

```
SAssetNamingRow::SLATE_BEGIN_ARGS(SAssetNamingRow)
```

AST · строки 28–30

```
29 Инициализирует — : _OnDeleteRow()
30 Пустое тело функции.
```

<a id="sym-860593"></a>

## SAssetNamingRow::SLATE_EVENT

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SAssetNamingPanel.h, строка 33 · prototype

```
SAssetNamingRow::SLATE_EVENT(FOnDeleteRow,OnDeleteRow)
```

[Одноимённые определения макроса](macros.md#macro-1810)

Комментарий исходника

```
Called when a row is deleted from the list
```

<a id="sym-860594"></a>

## SAssetNamingRow::GenerateWidgetForColumn

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SAssetNamingPanel.h, строка 40 · prototype

```
TSharedRef<SWidget> SAssetNamingRow::GenerateWidgetForColumn(const FName & ColumnName)
```

[Разбор связанной реализации](symbols-0861.md#sym-860579)

Комментарий исходника

```
Creates the widget for this row for the specified column
```

<a id="sym-860595"></a>

## SAssetNamingRow::SetAssetClass

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SAssetNamingPanel.h, строка 48 · prototype

```
void SAssetNamingRow::SetAssetClass(const UClass * SelectedClass)
```

[Разбор связанной реализации](symbols-0861.md#sym-860584)

Комментарий исходника

```
Set the asset class for this row widget
```

<a id="sym-860596"></a>

## SAssetNamingRow::SetDefaultAssetName

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SAssetNamingPanel.h, строка 51 · prototype

```
void SAssetNamingRow::SetDefaultAssetName(const FText & InText,ETextCommit::Type InCommitType)
```

[Разбор связанной реализации](symbols-0861.md#sym-860585)

Комментарий исходника

```
Set the default name for this row widget
```

<a id="sym-860597"></a>

## SAssetNamingRow::ValidateDefaultAssetName

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SAssetNamingPanel.h, строка 54 · prototype

```
bool SAssetNamingRow::ValidateDefaultAssetName(const FText & InText,FText & OutErrorMessage)
```

[Разбор связанной реализации](symbols-0861.md#sym-860586)

Комментарий исходника

```
Validate the text entered by the user to ensure it will be a valid asset name
```

<a id="sym-860598"></a>

## SAssetNamingRow::DeleteRow

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SAssetNamingPanel.h, строка 57 · prototype

```
FReply SAssetNamingRow::DeleteRow()
```

[Разбор связанной реализации](symbols-0861.md#sym-860587)

Комментарий исходника

```
Removes this row's default naming from the active production settings, and removes it from the list view
```

<a id="sym-860599"></a>

## SAssetNamingRow::SummonEditMenu

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SAssetNamingPanel.h, строка 60 · prototype

```
FReply SAssetNamingRow::SummonEditMenu(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0861.md#sym-860588)

Комментарий исходника

```
Summons a right-click context menu for the current row
```

<a id="sym-860600"></a>

## SAssetNamingPanel::SAssetNamingPanel

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SAssetNamingPanel.h, строка 76 · prototype

```
SAssetNamingPanel::SAssetNamingPanel()
```

Явное объявление · строки 76–76

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-860601"></a>

## SAssetNamingPanel::~SAssetNamingPanel

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SAssetNamingPanel.h, строка 77 · prototype

```
SAssetNamingPanel::~SAssetNamingPanel()
```

[Разбор связанной реализации](symbols-0861.md#sym-860574)

<a id="sym-860602"></a>

## SAssetNamingPanel::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SAssetNamingPanel.h, строка 79 · function

```
SAssetNamingPanel::SLATE_BEGIN_ARGS(SAssetNamingPanel)
```

AST · строки 79–79

```
79 Пустое тело функции.
```

<a id="sym-860603"></a>

## SAssetNamingPanel::SLATE_END_ARGS

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SAssetNamingPanel.h, строка 80 · prototype

```
SAssetNamingPanel::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-860604"></a>

## SAssetNamingPanel::OnGenerateAssetNamingRow

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SAssetNamingPanel.h, строка 86 · prototype

```
TSharedRef<ITableRow> SAssetNamingPanel::OnGenerateAssetNamingRow(TSharedPtr<FAssetNamingRowData> InAssetNaming,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0861.md#sym-860576)

Комментарий исходника

```
Generates a row displaying asset naming data
```

<a id="sym-860605"></a>

## SAssetNamingPanel::OnListViewDoubleClick

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SAssetNamingPanel.h, строка 89 · prototype

```
void SAssetNamingPanel::OnListViewDoubleClick(TSharedPtr<FAssetNamingRowData> InAssetNaming)
```

[Разбор связанной реализации](symbols-0861.md#sym-860577)

Комментарий исходника

```
Handle double clicks on rows in the list view
```

<a id="sym-860606"></a>

## SAssetNamingPanel::UpdateAssetNamingList

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SAssetNamingPanel.h, строка 92 · prototype

```
void SAssetNamingPanel::UpdateAssetNamingList()
```

[Разбор связанной реализации](symbols-0861.md#sym-860575)

Комментарий исходника

```
Update the list view with the asset naming properties of the current active production
```

<a id="sym-860607"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SFolderHierarchyPanel.cpp, строка 35 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogFolderHierarchyPanel,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-860608"></a>

## SFolderHierarchyPanel::Construct

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SFolderHierarchyPanel.cpp, строка 37 · function

```
void SFolderHierarchyPanel::Construct(const FArguments & InArgs)
```

AST · строки 37–252

```
40 Объявляет — UProductionSettings* ProductionSettings = GetMutableDefault<UProductionSettings>();
41 Записывает в ActiveProductionChangedHandle значение ProductionSettings->OnActiveProductionChanged().AddSP(this, &SFolderHierarchyPanel::BuildTreeFromProductionTemplate)
44 Записывает в ContentRootItem значение MakeShared<FTemplateFolderTreeItem>()
45 Вызывает ContentRootItem->Path.SetPathFromString(TEXT("/Game"), EContentBrowserPathType::Internal)
46 Записывает в ContentRootItem->FriendlyName значение TEXT("Content")
47 Записывает в ContentRootItem->Status значение ETemplateFolderStatus::Exists
48 Записывает в ContentRootItem->bIsReadOnly значение true
50 Записывает в PluginRootItem значение MakeShared<FTemplateFolderTreeItem>()
51 Вызывает PluginRootItem->Path.SetPathFromString(TEXT("/"), EContentBrowserPathType::Internal)
52 Записывает в PluginRootItem->FriendlyName значение TEXT("Plugins")
53 Записывает в PluginRootItem->Status значение ETemplateFolderStatus::Exists
54 Записывает в PluginRootItem->bIsReadOnly значение true
57 Вызывает BuildTreeFromProductionTemplate()
59 Записывает в TreeView значение SNew(STreeView<TSharedPtr<FTemplateFolderTreeItem>>) .TreeItemsSource(&FolderItemsSource) .SelectionMode(ESelectionMode::Single) .OnGenerateRow(this, &SFolderHierarchyPanel::OnGenerateRow) .OnGetChildren(this, &SFolderHierarchyPanel::OnGetChildren) .OnItemsRebuilt(this, &SFolderHierarchyPanel::OnItemsRebuilt) .OnKeyDownHandler(this, &SFolderHierarchyPanel::OnKeyDown) .OnMouseButtonDoubleClick(this, &SFolderHierarchyPanel::OnTreeViewDoubleClick) .OnSetExpansionRecursive(this, &SFolderHierarchyPanel::SetExpansionRecursive) .OnContextMenuOpening(this, &SFolderHierarchyPanel::OnContextMenuOpening)
71 Вызывает SetExpansionRecursive(ContentRootItem, true)
72 Вызывает SetExpansionRecursive(PluginRootItem, true)
74 Операция — ChildSlot [ SNew(SVerticalBox) // Active Production Selector + SVerticalBox::Slot() .AutoHeight() [ SNew(SActiveProductionCombo) ] // Separator + SVerticalBox::Slot() .AutoHeight() [ SNew(SSeparator) .Orientation(Orient_Horizontal) .Thickness(2.0f) ] // Folder Hierarchy Panel + SVerticalBox::Slot() .FillHeight(1.0f) [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("Brushes.Panel")) .Padding(16.0f) [ SNew(SVerticalBox) // Title + SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 0.0f, 0.0f, 4.0f) [ SNew(STextBlock) .Text(LOCTEXT("FolderHierarchyTitle", "Production Settings")) .Font(FCineAssemblyToolsStyle::Get().GetFontStyle("ProductionWizard.TitleFont")) ] // Heading + SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 0.0f, 0.0f, 4.0f) [ SNew(STextBlock) .Text(LOCTEXT("FolderHierarchyHeading", "Folder Hierarchy")) .Font(FCineAssemblyToolsStyle::Get().GetFontStyle("ProductionWizard.HeadingFont")) ] // Info Text 1 + SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 0.0f, 0.0f, 8.0f) [ SNew(STextBlock).Text(LOCTEXT("FolderHierarchyInfoText1", "Set up the folders you want to use for your production's assets.\n" "(Folders that already contain assets can only be deleted in the Content Browser.)")) ] // Info Text 2 + SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 0.0f, 0.0f, 16.0f) [ SNew(STextBlock).Text(LOCTEXT("FolderHierarchyInfoText2", "Click Create Template Folders when you are done.")) ] // Main Panel Content + SVerticalBox::Slot() [ // This entire box will be disabled when there is no active production SNew(SVerticalBox) .IsEnabled_Lambda([]() -> bool { const UProductionSettings* const ProductionSettings = GetDefault<UProductionSettings>(); TOptional<const FCinematicProduction> ActiveProduction = ProductionSettings->GetActiveProduction(); return ActiveProduction.IsSet(); } ) // Add / Reset Buttons + SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 0.0f, 0.0f, 8.0f) [ SNew(SHorizontalBox) // Add Folder To Template Button + SHorizontalBox::Slot() .AutoWidth() [ SNew(SButton) .ContentPadding(FMargin(2.0f)) .OnClicked(this, &SFolderHierarchyPanel::OnAddFolderToTemplate) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(0.0f, 0.0f, 4.0f, 0.0f) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.Plus")) .ColorAndOpacity(FStyleColors::AccentGreen) ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(STextBlock).Text(LOCTEXT("AddFolderToTemplateButton", "Add Folder To Template")) ] ] ] // Reset Template Changes Button + SHorizontalBox::Slot() .AutoWidth() [ SNew(SButton) .ContentPadding(FMargin(2.0f)) .OnClicked(this, &SFolderHierarchyPanel::OnResetTemplateChanges) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(0.0f, 0.0f, 4.0f, 0.0f) [ SNew(SImage).Image(FAppStyle::Get().GetBrush("PropertyWindow.DiffersFromDefault")) ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(STextBlock).Text(LOCTEXT("OnResetTemplateChangesButton", "Reset Template Changes")) ] ] ] ] // Tree View + SVerticalBox::Slot() .FillHeight(1.0f) .Padding(0.0f, 0.0f, 0.0f, 8.0f) [ TreeView.ToSharedRef() ] // Apply Changes Button + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Right) .Padding(0.0f, 0.0f, 0.0f, 8.0f) [ SNew(SButton) .ContentPadding(FMargin(2.0f)) .OnClicked(this, &SFolderHierarchyPanel::OnCreateTemplateFolders) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(0.0f, 0.0f, 4.0f, 0.0f) [ SNew(SImage).Image(FCineAssemblyToolsStyle::Get().GetBrush("Icons.Initialize")) ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(STextBlock).Text(LOCTEXT("CreateTemplateFoldersButton", "Create Template Folders")) ] ] ] ] ] ] ]
```

<a id="sym-860609"></a>

## SFolderHierarchyPanel::Construct::__anonbe881d6c0102

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SFolderHierarchyPanel.cpp, строка 147 · function

```
bool SFolderHierarchyPanel::Construct::__anonbe881d6c0102()
```

Лямбда AST · строки 147–151

```
146 Захват лямбды — []
148 Объявляет — const UProductionSettings* const ProductionSettings = GetDefault<UProductionSettings>();
149 Объявляет — TOptional<const FCinematicProduction> ActiveProduction = ProductionSettings->GetActiveProduction();
150 Возвращает ActiveProduction.IsSet()
```

<a id="sym-860610"></a>

## SFolderHierarchyPanel::~SFolderHierarchyPanel

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SFolderHierarchyPanel.cpp, строка 254 · function

```
SFolderHierarchyPanel::~SFolderHierarchyPanel()
```

AST · строки 254–263

```
256 Если (UObjectInitialized())
258   Если (UProductionSettings* ProductionSettings = GetMutableDefault<UProductionSettings>())
260     Вызывает ProductionSettings->OnActiveProductionChanged().Remove(ActiveProductionChangedHandle)
```

<a id="sym-860611"></a>

## SFolderHierarchyPanel::OnGenerateRow

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SFolderHierarchyPanel.cpp, строка 265 · function

```
TSharedRef<ITableRow> SFolderHierarchyPanel::OnGenerateRow(TSharedPtr<FTemplateFolderTreeItem> TreeItem,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 265–330

```
267 Объявляет — TSharedRef<SLayeredImage> FolderIcon = SNew(SLayeredImage) .ColorAndOpacity(FAppStyle::Get().GetSlateColor("ContentBrowser.DefaultFolderColor")) .Image(FCineAssemblyToolsStyle::Get().GetBrush("Icons.Folder"));
271 Вызывает FolderIcon->AddLayer(TAttribute<const FSlateBrush*>::CreateSP(this, &SFolderHierarchyPanel::GetFolderIconBadge, TreeItem))
273 Объявляет — FNamingTokenFilterArgs FilterArgs;
274 Вызывает FilterArgs.AdditionalNamespacesToInclude.Add(UCineAssemblyNamingTokens::TokenNamespace)
276 Возвращает SNew(STableRow<TSharedPtr<FTemplateFolderTreeItem>>, OwnerTable) .ShowSelection(true) .Padding(FMargin(8.0f, 0.0f, 8.0f, 0.0f)) .OnCanAcceptDrop_Lambda([this](const FDragDropEvent& InDragDropEvent, EItemDropZone InDropZone, TSharedPtr<FTemplateFolderTreeItem> InItem) { return (InItem != PluginRootItem) ? EItemDropZone::OntoItem : TOptional<EItemDropZone>(); }) .OnAcceptDrop(this, &SFolderHierarchyPanel::OnTreeRowAcceptDrop) .OnDragDetected(this, &SFolderHierarchyPanel::OnTreeRowDragDetected) .Content() [ SNew(SHorizontalBox) // Folder Icon + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(0.0f, 0.0f, 2.0f, 0.0f) [ FolderIcon ] // Folder Name TextBlock + SHorizontalBox::Slot() .VAlign(VAlign_Center) [ SAssignNew(TreeItem->NameWidget, SNamingTokensEditableTextBox) .SupportInlineEdit(true) .ShouldEvaluateTokens(false) .FilterArgs(FilterArgs) .TextBoxPadding(FMargin(4, 2, 0, 2)) .DisplayTokenIcon(false) .DisplayBorderImage(false) .IsReadOnly(TreeItem->bIsReadOnly) .DisplayErrorMessage(!TreeItem->bIsReadOnly) .Text_Lambda([TreeItem]() -> FText { const FString ItemName = !TreeItem->FriendlyName.IsEmpty() ? TreeItem->FriendlyName : FPaths::GetPathLeaf(TreeItem->Path.GetInternalPathString()); return FText::FromString(ItemName); }) .OnValidateTokenizedText(this, &SFolderHierarchyPanel::IsValidFolderName, TreeItem) .OnTextCommitted(this, &SFolderHierarchyPanel::SetTemplateFolderName, TreeItem) ] // Folder Status Text + SHorizontalBox::Slot() .HAlign(HAlign_Right) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(this, &SFolderHierarchyPanel::GetFolderStatusText, TreeItem) .ColorAndOpacity(FLinearColor(1.0f, 1.0f, 1.0f, 0.4f)) ] ]
```

<a id="sym-860612"></a>

## SFolderHierarchyPanel::OnGenerateRow::__anonbe881d6c0202

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SFolderHierarchyPanel.cpp, строка 280 · function

```
SFolderHierarchyPanel::OnGenerateRow::__anonbe881d6c0202(const FDragDropEvent& InDragDropEvent, EItemDropZone InDropZone, TSharedPtr<FTemplateFolderTreeItem> InItem)
```

Лямбда AST · строки 280–282

```
279 Захват лямбды — [this]
281 Возвращает (InItem != PluginRootItem) ? EItemDropZone::OntoItem : TOptional<EItemDropZone>()
```

<a id="sym-860613"></a>

## SFolderHierarchyPanel::OnGenerateRow::__anonbe881d6c0302

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SFolderHierarchyPanel.cpp, строка 312 · function

```
FText SFolderHierarchyPanel::OnGenerateRow::__anonbe881d6c0302()
```

Лямбда AST · строки 312–315

```
311 Захват лямбды — [TreeItem]
313 Объявляет — const FString ItemName = !TreeItem->FriendlyName.IsEmpty() ? TreeItem->FriendlyName : FPaths::GetPathLeaf(TreeItem->Path.GetInternalPathString());
314 Возвращает FText::FromString(ItemName)
```

<a id="sym-860614"></a>

## SFolderHierarchyPanel::OnGetChildren

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SFolderHierarchyPanel.cpp, строка 332 · function

```
void SFolderHierarchyPanel::OnGetChildren(TSharedPtr<FTemplateFolderTreeItem> TreeItem,TArray<TSharedPtr<FTemplateFolderTreeItem>> & OutNodes)
```

Выполняет присваивание OutNodes из TreeItem->Children. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 332–335

```
334 Записывает в OutNodes значение TreeItem->Children
```

<a id="sym-860615"></a>

## SFolderHierarchyPanel::OnItemsRebuilt

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SFolderHierarchyPanel.cpp, строка 337 · function

```
void SFolderHierarchyPanel::OnItemsRebuilt()
```

AST · строки 337–345

```
340 Если (MostRecentlyAddedItem && MostRecentlyAddedItem->NameWidget)
342   Вызывает MostRecentlyAddedItem->NameWidget->EnterEditingMode()
343   Вызывает MostRecentlyAddedItem.Reset()
```

<a id="sym-860616"></a>

## SFolderHierarchyPanel::SetExpansionRecursive

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SFolderHierarchyPanel.cpp, строка 347 · function

```
void SFolderHierarchyPanel::SetExpansionRecursive(TSharedPtr<FTemplateFolderTreeItem> TreeItem,bool bInExpand) const
```

AST · строки 347–355

```
349 Вызывает TreeView->SetItemExpansion(TreeItem, bInExpand)
351 Перебор — for (const TSharedPtr<FTemplateFolderTreeItem>& ChildItem : TreeItem->Children)
353   Вызывает SetExpansionRecursive(ChildItem, bInExpand)
```

<a id="sym-860617"></a>

## SFolderHierarchyPanel::OnContextMenuOpening

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SFolderHierarchyPanel.cpp, строка 357 · function

```
TSharedPtr<SWidget> SFolderHierarchyPanel::OnContextMenuOpening()
```

AST · строки 357–436

```
360 Объявляет — TArray<TSharedPtr<FTemplateFolderTreeItem>> SelectedNodes = TreeView->GetSelectedItems();
361 Если (SelectedNodes.Num() == 1)
363   Объявляет — constexpr bool bCloseAfterMenuSelection = true;
364   Объявляет — FMenuBuilder MenuBuilder(bCloseAfterMenuSelection, nullptr);
366   Объявляет — TSharedPtr<FTemplateFolderTreeItem>& SelectedTreeItem = SelectedNodes[0];
369   Если (SelectedTreeItem->Status == ETemplateFolderStatus::MissingCreate)
371     Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("MarkAsDoNotCreate", "Mark as Do Not Create"), LOCTEXT("MarkAsDoNotCreateToolTip", "Mark this folder so that it will not be created when clicking Create Template Folders"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "SourceControl.StatusIcon.Off"), FUIAction(FExecuteAction::CreateSP(this, &SFolderHierarchyPanel::SetTemplateFolderStatusRecursive, SelectedTreeItem, ETemplateFolderStatus::MissingDoNotCreate)), NAME_None, EUserInterfaceActionType::Button )
380   Иначе
380     Если (SelectedTreeItem->Status == ETemplateFolderStatus::MissingDoNotCreate)
382       Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("MarkAsCreate", "Mark as Create"), LOCTEXT("MarkAsCreateToolTip", "Mark this folder so that it will be created when clicking Create Template Folders"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.AddCircle"), FUIAction(FExecuteAction::CreateSP(this, &SFolderHierarchyPanel::SetTemplateFolderStatusRecursive, SelectedTreeItem, ETemplateFolderStatus::MissingCreate)), NAME_None, EUserInterfaceActionType::Button )
393   Если (SelectedTreeItem != PluginRootItem)
395     Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("AddChildFolderAction", "Add Child Folder"), LOCTEXT("AddChildFolderTooltip", "Add child folder"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Plus"), FUIAction(FExecuteAction::CreateLambda([this]() { OnAddFolderToTemplate(); })), NAME_None, EUserInterfaceActionType::Button )
405   Если (!SelectedTreeItem->bIsReadOnly)
408     Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("RenameAction", "Rename"), LOCTEXT("RenameActionToolTip", "Rename template folder"), FSlateIcon(FCineAssemblyToolsStyle::StyleName, "Icons.AssetNaming"), FUIAction( FExecuteAction::CreateLambda([SelectedTreeItem]() { SelectedTreeItem->NameWidget->EnterEditingMode(); })), NAME_None, EUserInterfaceActionType::Button )
422     Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("DeleteAction", "Delete"), LOCTEXT("DeleteActionToolTip", "Delete this folder"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Delete"), FUIAction(FExecuteAction::CreateSP(this, &SFolderHierarchyPanel::DeleteTemplateFolder, SelectedTreeItem)), NAME_None, EUserInterfaceActionType::Button )
432   Возвращает MenuBuilder.MakeWidget()
435 Возвращает SNullWidget::NullWidget
```

<a id="sym-860618"></a>

## SFolderHierarchyPanel::OnContextMenuOpening::__anonbe881d6c0402

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SFolderHierarchyPanel.cpp, строка 399 · function

```
SFolderHierarchyPanel::OnContextMenuOpening::__anonbe881d6c0402()
```

Лямбда AST · строки 399–399

```
399 Захват лямбды — [this]
399 Вызывает OnAddFolderToTemplate()
```

<a id="sym-860619"></a>

## SFolderHierarchyPanel::OnContextMenuOpening::__anonbe881d6c0502

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SFolderHierarchyPanel.cpp, строка 414 · function

```
SFolderHierarchyPanel::OnContextMenuOpening::__anonbe881d6c0502()
```

Лямбда AST · строки 414–416

```
413 Захват лямбды — [SelectedTreeItem]
415 Вызывает SelectedTreeItem->NameWidget->EnterEditingMode()
```

<a id="sym-860620"></a>

## SFolderHierarchyPanel::OnKeyDown

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SFolderHierarchyPanel.cpp, строка 438 · function

```
FReply SFolderHierarchyPanel::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 438–453

```
441 Объявляет — TArray<TSharedPtr<FTemplateFolderTreeItem>> SelectedNodes = TreeView->GetSelectedItems();
442 Если (SelectedNodes.Num() == 1)
444   Объявляет — TSharedPtr<FTemplateFolderTreeItem>& SelectedTreeItem = SelectedNodes[0];
446   Если ((InKeyEvent.GetKey() == EKeys::Delete) && (!SelectedTreeItem->bIsReadOnly))
448     Вызывает DeleteTemplateFolder(SelectedTreeItem)
452 Возвращает FReply::Handled()
```

<a id="sym-860621"></a>

## SFolderHierarchyPanel::OnTreeViewDoubleClick

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SFolderHierarchyPanel.cpp, строка 455 · function

```
void SFolderHierarchyPanel::OnTreeViewDoubleClick(TSharedPtr<FTemplateFolderTreeItem> TreeItem)
```

AST · строки 455–462

```
458 Если (TreeItem && TreeItem->NameWidget)
460   Вызывает TreeItem->NameWidget->EnterEditingMode()
```

<a id="sym-860622"></a>

## SFolderHierarchyPanel::OnTreeRowDragDetected

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SFolderHierarchyPanel.cpp, строка 464 · function

```
FReply SFolderHierarchyPanel::OnTreeRowDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 464–500

```
466 Если (MouseEvent.IsMouseButtonDown(EKeys::LeftMouseButton))
468   Объявляет — TArray<TSharedPtr<FTemplateFolderTreeItem>> SelectedTreeItems = TreeView->GetSelectedItems();
469   Если (SelectedTreeItems.Num() == 1)
471     Объявляет — TSharedPtr<FTemplateFolderTreeItem> SelectedTreeItem = SelectedTreeItems[0];
474     Если (SelectedTreeItem->bIsReadOnly)
476       Возвращает FReply::Handled()
479     Объявляет — const FString SelectedFolderName = FPaths::GetPathLeaf(SelectedTreeItem->Path.GetInternalPathString());
480     Объявляет — TSharedRef<FTemplateFolderDragDrop> Operation = FTemplateFolderDragDrop::New(SelectedFolderName);
481     Записывает в Operation->SourceTreeItem значение SelectedTreeItem
483     Вызывает Operation->OnDropNotHandled.BindLambda([this, SelectedTreeItem]() { // Return the dragged folder to its original location in the tree SelectedTreeItem->Parent->Children.Add(SelectedTreeItem); SetExpansionRecursive(SelectedTreeItem, true); TreeView->RequestTreeRefresh(); })
492     Вызывает SelectedTreeItem->Parent->Children.Remove(SelectedTreeItem)
494     Вызывает TreeView->RequestTreeRefresh()
495     Возвращает FReply::Handled().BeginDragDrop(Operation)
499 Возвращает FReply::Unhandled()
```

<a id="sym-860623"></a>

## SFolderHierarchyPanel::OnTreeRowDragDetected::__anonbe881d6c0602

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SFolderHierarchyPanel.cpp, строка 484 · function

```
SFolderHierarchyPanel::OnTreeRowDragDetected::__anonbe881d6c0602()
```

Лямбда AST · строки 484–489

```
483 Захват лямбды — [this, SelectedTreeItem]
486 Вызывает SelectedTreeItem->Parent->Children.Add(SelectedTreeItem)
487 Вызывает SetExpansionRecursive(SelectedTreeItem, true)
488 Вызывает TreeView->RequestTreeRefresh()
```

<a id="sym-860624"></a>

## SFolderHierarchyPanel::OnTreeRowAcceptDrop

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SFolderHierarchyPanel.cpp, строка 502 · function

```
FReply SFolderHierarchyPanel::OnTreeRowAcceptDrop(const FDragDropEvent & InDragDropEvent,EItemDropZone InDropZone,TSharedPtr<FTemplateFolderTreeItem> InItem)
```

AST · строки 502–527

```
504 Объявляет — TSharedPtr<FTemplateFolderDragDrop> Operation = InDragDropEvent.GetOperationAs<FTemplateFolderDragDrop>();
505 Если (Operation.IsValid())
508   Если (Algo::ContainsBy(InItem->Children, FContentBrowserItemPath(InItem->Path.GetInternalPathString() / Operation->ItemName, EContentBrowserPathType::Internal), &FTemplateFolderTreeItem::Path))
510     Возвращает FReply::Unhandled()
514   Вызывает InItem->Children.Add(Operation->SourceTreeItem)
515   Записывает в Operation->SourceTreeItem->Parent значение InItem
518   Вызывает SetChildrenPathRecursive(InItem, InItem->Path.GetInternalPathString())
520   Вызывает InItem->Children.Sort([](const TSharedPtr<FTemplateFolderTreeItem>& A, const TSharedPtr<FTemplateFolderTreeItem>& B) { return A->Path.GetInternalPathString() < B->Path.GetInternalPathString(); })
522   Вызывает SetExpansionRecursive(InItem, true)
523   Вызывает TreeView->RequestTreeRefresh()
526 Возвращает FReply::Handled()
```

<a id="sym-860625"></a>

## SFolderHierarchyPanel::OnTreeRowAcceptDrop::__anonbe881d6c0702

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SFolderHierarchyPanel.cpp, строка 520 · function

```
SFolderHierarchyPanel::OnTreeRowAcceptDrop::__anonbe881d6c0702(const TSharedPtr<FTemplateFolderTreeItem>& A, const TSharedPtr<FTemplateFolderTreeItem>& B)
```

Лямбда AST · строки 520–520

```
520 Захват лямбды — []
520 Возвращает A->Path.GetInternalPathString() < B->Path.GetInternalPathString()
```

<a id="sym-860626"></a>

## SFolderHierarchyPanel::BuildTreeFromProductionTemplate

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SFolderHierarchyPanel.cpp, строка 529 · function

```
void SFolderHierarchyPanel::BuildTreeFromProductionTemplate()
```

AST · строки 529–606

```
531 Вызывает FolderItemsSource.Empty()
532 Вызывает ContentRootItem->Children.Empty()
533 Вызывает PluginRootItem->Children.Empty()
535 Вызывает FolderItemsSource.Add(ContentRootItem)
537 Объявляет — TArray<TSharedRef<IPlugin>> EnabledPlugins = IPluginManager::Get().GetEnabledPluginsWithContent();
539 Перебор — for (const TSharedRef<IPlugin>& Plugin : EnabledPlugins)
541   Если (Plugin.Get().GetType() != EPluginType::Engine)
543     Объявляет — FString PluginContentPath = Plugin.Get().GetMountedAssetPath();
544     Вызывает PluginContentPath.RemoveFromEnd(TEXT("/"))
546     Объявляет — TSharedPtr<FTemplateFolderTreeItem> PluginItem = MakeShared<FTemplateFolderTreeItem>();
547     Вызывает PluginItem->Path.SetPathFromString(PluginContentPath, EContentBrowserPathType::Internal)
548     Записывает в PluginItem->FriendlyName значение Plugin.Get().GetFriendlyName()
549     Записывает в PluginItem->Status значение ETemplateFolderStatus::Exists
550     Записывает в PluginItem->bIsReadOnly значение true
552     Вызывает PluginRootItem->Children.Add(PluginItem)
557 Если (!PluginRootItem->Children.IsEmpty())
559   Вызывает FolderItemsSource.Add(PluginRootItem)
562 Вызывает PluginRootItem->Children.Sort([](const TSharedPtr<FTemplateFolderTreeItem>& A, const TSharedPtr<FTemplateFolderTreeItem>& B) { return A->FriendlyName < B->FriendlyName; })
564 Объявляет — const UProductionSettings* const ProductionSettings = GetMutableDefault<UProductionSettings>();
565 Объявляет — TOptional<const FCinematicProduction> ActiveProduction = ProductionSettings->GetActiveProduction();
566 Если (ActiveProduction.IsSet())
569   Объявляет — TArray<FFolderTemplate> ProductionTemplate = ActiveProduction.GetValue().TemplateFolders;
570   Записывает в CachedInitialState значение ProductionTemplate
572   Вызывает ProductionTemplate.Sort([](const FFolderTemplate& A, const FFolderTemplate& B) { return A.InternalPath < B.InternalPath; })
574   Перебор — for (const FFolderTemplate& FolderTemplate : ProductionTemplate)
576     Объявляет — const FString ParentPath = FPaths::GetPath(FolderTemplate.InternalPath);
580     Если (TSharedPtr<FTemplateFolderTreeItem> ParentItem = FindItemAtPath(ParentPath))
582       Объявляет — TSharedPtr<FTemplateFolderTreeItem> NewItem = MakeShared<FTemplateFolderTreeItem>();
583       Вызывает NewItem->Path.SetPathFromString(FolderTemplate.InternalPath, EContentBrowserPathType::Internal)
585       Если (DoesPathExist(NewItem->Path.GetInternalPathString()))
587         Записывает в NewItem->Status значение ETemplateFolderStatus::Exists
589       Иначе
591         Записывает в NewItem->Status значение FolderTemplate.bCreateIfMissing ? ETemplateFolderStatus::MissingCreate : ETemplateFolderStatus::MissingDoNotCreate
594       Вызывает ParentItem->Children.Add(NewItem)
595       Записывает в NewItem->Parent значение ParentItem
600 Если (TreeView)
602   Вызывает TreeView->RequestTreeRefresh()
603   Вызывает SetExpansionRecursive(ContentRootItem, true)
604   Вызывает SetExpansionRecursive(PluginRootItem, true)
```

<a id="sym-860627"></a>

## SFolderHierarchyPanel::BuildTreeFromProductionTemplate::__anonbe881d6c0802

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SFolderHierarchyPanel.cpp, строка 562 · function

```
SFolderHierarchyPanel::BuildTreeFromProductionTemplate::__anonbe881d6c0802(const TSharedPtr<FTemplateFolderTreeItem>& A, const TSharedPtr<FTemplateFolderTreeItem>& B)
```

Лямбда AST · строки 562–562

```
562 Захват лямбды — []
562 Возвращает A->FriendlyName < B->FriendlyName
```

<a id="sym-860628"></a>

## SFolderHierarchyPanel::BuildTreeFromProductionTemplate::__anonbe881d6c0902

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SFolderHierarchyPanel.cpp, строка 572 · function

```
SFolderHierarchyPanel::BuildTreeFromProductionTemplate::__anonbe881d6c0902(const FFolderTemplate& A, const FFolderTemplate& B)
```

Лямбда AST · строки 572–572

```
572 Захват лямбды — []
572 Возвращает A.InternalPath < B.InternalPath
```

<a id="sym-860629"></a>

## SFolderHierarchyPanel::OnAddFolderToTemplate

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SFolderHierarchyPanel.cpp, строка 608 · function

```
FReply SFolderHierarchyPanel::OnAddFolderToTemplate()
```

AST · строки 608–657

```
612 Объявляет — TSharedPtr<FTemplateFolderTreeItem> SelectedTreeItem = ContentRootItem;
614 Объявляет — TArray<TSharedPtr<FTemplateFolderTreeItem>> SelectedNodes = TreeView->GetSelectedItems();
615 Если (SelectedNodes.Num() == 1)
617   Записывает в SelectedTreeItem значение SelectedNodes[0]
620 Объявляет — TSharedPtr<FTemplateFolderTreeItem> NewFolder = MakeShared<FTemplateFolderTreeItem>();
622 Объявляет — const FString ParentPath = SelectedTreeItem->Path.GetInternalPathString();
623 Объявляет — const FString NewFolderName = CreateUniqueFolderName(SelectedTreeItem->Path);
624 Вызывает NewFolder->Path.SetPathFromString(ParentPath / NewFolderName, EContentBrowserPathType::Internal)
626 Если (DoesPathExist(NewFolder->Path.GetInternalPathString()))
628   Записывает в NewFolder->Status значение ETemplateFolderStatus::Exists
630 Иначе
630   Если (SelectedTreeItem->Status == ETemplateFolderStatus::MissingDoNotCreate)
632     Записывает в NewFolder->Status значение ETemplateFolderStatus::MissingDoNotCreate
634   Иначе
636     Записывает в NewFolder->Status значение ETemplateFolderStatus::MissingCreate
639 Вызывает SelectedTreeItem->Children.Add(NewFolder)
640 Записывает в NewFolder->Parent значение SelectedTreeItem
642 Записывает в MostRecentlyAddedItem значение NewFolder
645 Вызывает SelectedTreeItem->Children.Sort([](const TSharedPtr<FTemplateFolderTreeItem>& A, const TSharedPtr<FTemplateFolderTreeItem>& B) { return A->Path.GetInternalPathString() < B->Path.GetInternalPathString(); })
648 Объявляет — UProductionSettings* ProductionSettings = GetMutableDefault<UProductionSettings>();
650 Объявляет — const bool bCreateIfMissing = (NewFolder->Status == ETemplateFolderStatus::MissingDoNotCreate) ? false : true;
651 Вызывает ProductionSettings->AddTemplateFolder(ProductionSettings->GetActiveProductionID(), NewFolder->Path.GetInternalPathString(), bCreateIfMissing)
653 Вызывает TreeView->SetItemExpansion(SelectedTreeItem, true)
654 Вызывает TreeView->RequestTreeRefresh()
656 Возвращает FReply::Handled()
```

<a id="sym-860630"></a>

## SFolderHierarchyPanel::OnAddFolderToTemplate::__anonbe881d6c0a02

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SFolderHierarchyPanel.cpp, строка 645 · function

```
SFolderHierarchyPanel::OnAddFolderToTemplate::__anonbe881d6c0a02(const TSharedPtr<FTemplateFolderTreeItem>& A, const TSharedPtr<FTemplateFolderTreeItem>& B)
```

Лямбда AST · строки 645–645

```
645 Захват лямбды — []
645 Возвращает A->Path.GetInternalPathString() < B->Path.GetInternalPathString()
```

<a id="sym-860631"></a>

## SFolderHierarchyPanel::OnCreateTemplateFolders

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SFolderHierarchyPanel.cpp, строка 659 · function

```
FReply SFolderHierarchyPanel::OnCreateTemplateFolders()
```

AST · строки 659–684

```
662 Вызывает CreateFolderFromTemplateRecursive(ContentRootItem)
664 Перебор — for (const TSharedPtr<FTemplateFolderTreeItem>& PluginItem : PluginRootItem->Children)
666   Вызывает CreateFolderFromTemplateRecursive(PluginItem)
669 Объявляет — const UProductionSettings* const ProductionSettings = GetMutableDefault<UProductionSettings>();
670 Объявляет — TOptional<const FCinematicProduction> ActiveProduction = ProductionSettings->GetActiveProduction();
672 Если (ActiveProduction.IsSet())
674   Записывает в CachedInitialState значение ActiveProduction.GetValue().TemplateFolders
677 Вызывает TreeView->RequestTreeRefresh()
678 Вызывает SetExpansionRecursive(ContentRootItem, true)
679 Вызывает SetExpansionRecursive(PluginRootItem, true)
681 Вызывает UE::CineAssemblyToolsAnalytics::RecordEvent_ProductionCreateTemplateFolders()
683 Возвращает FReply::Handled()
```

<a id="sym-860632"></a>

## SFolderHierarchyPanel::OnResetTemplateChanges

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SFolderHierarchyPanel.cpp, строка 686 · function

```
FReply SFolderHierarchyPanel::OnResetTemplateChanges()
```

AST · строки 686–695

```
689 Объявляет — UProductionSettings* ProductionSettings = GetMutableDefault<UProductionSettings>();
690 Вызывает ProductionSettings->SetTemplateFolderHierarchy(ProductionSettings->GetActiveProductionID(), CachedInitialState)
692 Вызывает BuildTreeFromProductionTemplate()
694 Возвращает FReply::Handled()
```

<a id="sym-860633"></a>

## SFolderHierarchyPanel::IsValidFolderName

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SFolderHierarchyPanel.cpp, строка 697 · function

```
bool SFolderHierarchyPanel::IsValidFolderName(const FText & InText,FText & OutErrorMessage,TSharedPtr<FTemplateFolderTreeItem> TreeItem)
```

AST с фрагментами · строки 697–743

```
700 Если (InText.IsEmpty())
702   Записывает в OutErrorMessage значение LOCTEXT("EmptyNameErrorMessage", "Please provide a name for this folder")
703   Возвращает false
707 Объявляет — FString InvalidCharacters = INVALID_OBJECTNAME_CHARACTERS INVALID_LONGPACKAGE_CHARACTERS;
710 Записывает в InvalidCharacters значение InvalidCharacters.Replace(TEXT("{}"), TEXT(""))
711 Записывает в InvalidCharacters значение InvalidCharacters.Replace(TEXT(":"), TEXT(""))
713 Если (!FName::IsValidXName(InText.ToString(), InvalidCharacters, &OutErrorMessage))
715   Возвращает false
720 Объявляет — const FString ParentPath = FPaths::GetPath(TreeItem->Path.GetInternalPathString());
721 Объявляет — const FString ProposedPath = ParentPath / InText.ToString();
723 Объявляет — FString ProposedPathForValidation = ProposedPath;
724 Вызывает ProposedPathForValidation.ReplaceInline(TEXT("{"), TEXT(""))
725 Вызывает ProposedPathForValidation.ReplaceInline(TEXT("}"), TEXT(""))
726 Вызывает ProposedPathForValidation.ReplaceInline(TEXT(":"), TEXT(""))
728 Если (!AssetViewUtils::IsValidPackageForCooking(ProposedPathForValidation, OutErrorMessage))
730   Возвращает false
734 Объявляет — TSharedPtr<FTemplateFolderTreeItem> FoundItem = FindItemAtPath(ProposedPath);
736 Если (FoundItem && FoundItem != TreeItem)
738   Записывает в OutErrorMessage значение LOCTEXT("DuplicateNameErrorMessage", "A folder already exists at this location with this name")
739   Возвращает false
742 Возвращает true
```

<a id="sym-860634"></a>

## SFolderHierarchyPanel::SetTemplateFolderName

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SFolderHierarchyPanel.cpp, строка 745 · function

```
void SFolderHierarchyPanel::SetTemplateFolderName(const FText & InText,ETextCommit::Type InCommitType,TSharedPtr<FTemplateFolderTreeItem> TreeItem)
```

AST · строки 745–830

```
748 Если (bIsSettingTemplateFolderName)
750   Завершает вызов без значения
753 Объявляет — TGuardValue<bool> ReentryGuard(bIsSettingTemplateFolderName, true);
756 Если (TreeItem->bIsReadOnly)
758   Завершает вызов без значения
761 Объявляет — const FString OldPath = TreeItem->Path.GetInternalPathString();
762 Объявляет — const FString OldFolderName = FPaths::GetPathLeaf(OldPath);
763 Если (OldFolderName.Equals(InText.ToString()))
765   Завершает вызов без значения
768 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::GetModuleChecked<FAssetRegistryModule>("AssetRegistry");
770 Объявляет — const FString NewPath = FPaths::GetPath(OldPath) / InText.ToString();
773 Если (TreeItem->Status == ETemplateFolderStatus::Exists && IsFolderEmpty(TreeItem))
775   Объявляет — const FText DialogMessage = LOCTEXT("RenameDialogMessage", "An empty folder matching this template path already exists in the Content Browser. Do you want to rename that empty folder?");
776   Объявляет — EAppReturnType::Type Response = FMessageDialog::Open(EAppMsgType::YesNoCancel, DialogMessage);
779   Если (Response == EAppReturnType::Yes)
781     Объявляет — const FString NewRelativeFilePath = FPackageName::LongPackageNameToFilename(NewPath);
782     Объявляет — const FString NewAbsoluteFilePath = FPaths::ConvertRelativePathToFull(NewRelativeFilePath);
785     Если (!IFileManager::Get().DirectoryExists(*NewAbsoluteFilePath))
787       Объявляет — constexpr bool bCreateParentFoldersIfMissing = false;
788       Вызывает IFileManager::Get().MakeDirectory(*NewAbsoluteFilePath, bCreateParentFoldersIfMissing)
791     Вызывает AssetRegistryModule.Get().AddPath(NewPath)
794     Вызывает AssetViewUtils::RenameFolder(NewPath, OldPath)
796     Записывает в TreeItem->Status значение ETemplateFolderStatus::Exists
798   Иначе
798     Если (Response == EAppReturnType::No)
800       Записывает в TreeItem->Status значение ETemplateFolderStatus::MissingCreate
802     Иначе
802       Если (Response == EAppReturnType::Cancel)
804         Завершает вызов без значения
809 Объявляет — UProductionSettings* ProductionSettings = GetMutableDefault<UProductionSettings>();
811 Вызывает ProductionSettings->RemoveTemplateFolder(ProductionSettings->GetActiveProductionID(), OldPath)
813 Объявляет — const bool bCreateIfMissing = (TreeItem->Status == ETemplateFolderStatus::MissingDoNotCreate) ? false : true;
814 Вызывает ProductionSettings->AddTemplateFolder(ProductionSettings->GetActiveProductionID(), NewPath, bCreateIfMissing)
817 Вызывает TreeItem->Path.SetPathFromString(NewPath, EContentBrowserPathType::Internal)
818 Вызывает SetChildrenPathRecursive(TreeItem, NewPath)
821 Если (DoesPathExist(NewPath))
823   Записывает в TreeItem->Status значение ETemplateFolderStatus::Exists
827 Вызывает TreeItem->Parent->Children.Sort([](const TSharedPtr<FTemplateFolderTreeItem>& A, const TSharedPtr<FTemplateFolderTreeItem>& B) { return A->Path.GetInternalPathString() < B->Path.GetInternalPathString(); })
829 Вызывает TreeView->RequestTreeRefresh()
```

<a id="sym-860635"></a>

## SFolderHierarchyPanel::SetTemplateFolderName::__anonbe881d6c0b02

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SFolderHierarchyPanel.cpp, строка 827 · function

```
SFolderHierarchyPanel::SetTemplateFolderName::__anonbe881d6c0b02(const TSharedPtr<FTemplateFolderTreeItem>& A, const TSharedPtr<FTemplateFolderTreeItem>& B)
```

Лямбда AST · строки 827–827

```
827 Захват лямбды — []
827 Возвращает A->Path.GetInternalPathString() < B->Path.GetInternalPathString()
```

<a id="sym-860636"></a>

## SFolderHierarchyPanel::DeleteTemplateFolder

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SFolderHierarchyPanel.cpp, строка 832 · function

```
void SFolderHierarchyPanel::DeleteTemplateFolder(TSharedPtr<FTemplateFolderTreeItem> TreeItem)
```

AST · строки 832–872

```
837 Если (TreeItem->Status == ETemplateFolderStatus::Exists && IsFolderEmpty(TreeItem))
839   Объявляет — const FText DialogMessage = LOCTEXT("DeleteExistingFolderDialogMessage", "An empty folder matching this template path exists in the Content Browser. Do you want to delete that empty folder?");
840   Объявляет — EAppReturnType::Type Response = FMessageDialog::Open(EAppMsgType::YesNoCancel, DialogMessage);
842   Если (Response == EAppReturnType::Yes)
845     Объявляет — const FString ResolvedPath = ResolveTemplatePath(TreeItem->Path.GetInternalPathString());
846     Вызывает UDirectoryPlaceholderLibrary::DeletePlaceholdersInPath(ResolvedPath)
847     Вызывает AssetViewUtils::DeleteFolders({ ResolvedPath })
849   Иначе
849     Если (Response == EAppReturnType::Cancel)
851       Завершает вызов без значения
854 Иначе
856   Объявляет — const FText DialogMessage = LOCTEXT("DeleteTemplateDialogMessage", "Are you sure you want to delete this folder from the template?");
857   Объявляет — EAppReturnType::Type Response = FMessageDialog::Open(EAppMsgType::YesNo, DialogMessage);
859   Если ((Response == EAppReturnType::No) || (Response == EAppReturnType::Cancel))
861     Завершает вызов без значения
866 Вызывает RemoveFolderFromTemplateRecursive(TreeItem)
869 Вызывает TreeItem->Parent->Children.Remove(TreeItem)
871 Вызывает TreeView->RequestTreeRefresh()
```

<a id="sym-860637"></a>

## SFolderHierarchyPanel::FindItemAtPathRecursive

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SFolderHierarchyPanel.cpp, строка 874 · function

```
TSharedPtr<FTemplateFolderTreeItem> SFolderHierarchyPanel::FindItemAtPathRecursive(TSharedPtr<FTemplateFolderTreeItem> TreeItem,const FString & Path)
```

AST · строки 874–890

```
876 Если (TreeItem->Path.GetInternalPathString().Equals(Path))
878   Возвращает TreeItem
881 Перебор — for (const TSharedPtr<FTemplateFolderTreeItem>& Child : TreeItem->Children)
883   Если (const TSharedPtr<FTemplateFolderTreeItem>& ItemAtPath = FindItemAtPathRecursive(Child, Path))
885     Возвращает ItemAtPath
889 Возвращает nullptr
```

<a id="sym-860638"></a>

## SFolderHierarchyPanel::FindItemAtPath

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SFolderHierarchyPanel.cpp, строка 892 · function

```
TSharedPtr<FTemplateFolderTreeItem> SFolderHierarchyPanel::FindItemAtPath(const FString & Path)
```

AST · строки 892–910

```
895 Если (TSharedPtr<FTemplateFolderTreeItem> FoundItem = FindItemAtPathRecursive(ContentRootItem, Path))
897   Возвращает FoundItem
901 Перебор — for (const TSharedPtr<FTemplateFolderTreeItem>& PluginItem : PluginRootItem->Children)
903   Если (TSharedPtr<FTemplateFolderTreeItem> FoundItem = FindItemAtPathRecursive(PluginItem, Path))
905     Возвращает FoundItem
909 Возвращает nullptr
```

<a id="sym-860639"></a>

## SFolderHierarchyPanel::CreateFolderFromTemplateRecursive

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SFolderHierarchyPanel.cpp, строка 912 · function

```
void SFolderHierarchyPanel::CreateFolderFromTemplateRecursive(TSharedPtr<FTemplateFolderTreeItem> TreeItem)
```

AST · строки 912–960

```
914 Если (TreeItem->Status == ETemplateFolderStatus::MissingCreate)
917   Объявляет — const FString ResolvedPath = ResolveTemplatePath(TreeItem->Path.GetInternalPathString());
918   Объявляет — const FString SanitizedPath = ObjectTools::SanitizeInvalidChars(ResolvedPath, INVALID_LONGPACKAGE_CHARACTERS);
921   Объявляет — FText InvalidPackageError;
922   Если (!AssetViewUtils::IsValidPackageForCooking(SanitizedPath, InvalidPackageError))
924     Вызывает UE_LOGF(LogFolderHierarchyPanel, Warning, "Cannot create template folder '%ls': %ls", *SanitizedPath, *InvalidPackageError.ToString())
926   Иначе
928     Объявляет — const FString RelativeFilePath = FPackageName::LongPackageNameToFilename(SanitizedPath);
929     Объявляет — const FString AbsoluteFilePath = FPaths::ConvertRelativePathToFull(RelativeFilePath);
931     Если (IFileManager::Get().DirectoryExists(*AbsoluteFilePath))
933       Записывает в TreeItem->Status значение ETemplateFolderStatus::Exists
935     Иначе
937       Объявляет — constexpr bool bCreateParentFoldersIfMissing = false;
938       Если (IFileManager::Get().MakeDirectory(*AbsoluteFilePath, bCreateParentFoldersIfMissing))
940         Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::GetModuleChecked<FAssetRegistryModule>("AssetRegistry");
941         Вызывает AssetRegistryModule.Get().AddPath(SanitizedPath)
942         Записывает в TreeItem->Status значение ETemplateFolderStatus::Exists
944       Иначе
946         Вызывает UE_LOGF(LogFolderHierarchyPanel, Warning, "Failed to create template folder '%ls'", *AbsoluteFilePath)
953 Если (TreeItem->Status != ETemplateFolderStatus::MissingDoNotCreate)
955   Перебор — for (TSharedPtr<FTemplateFolderTreeItem>& Child : TreeItem->Children)
957     Вызывает CreateFolderFromTemplateRecursive(Child)
```

<a id="sym-860640"></a>

## SFolderHierarchyPanel::RemoveFolderFromTemplateRecursive

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SFolderHierarchyPanel.cpp, строка 962 · function

```
void SFolderHierarchyPanel::RemoveFolderFromTemplateRecursive(TSharedPtr<FTemplateFolderTreeItem> TreeItem)
```

AST · строки 962–973

```
964 Перебор — for (TSharedPtr<FTemplateFolderTreeItem>& Child : TreeItem->Children)
966   Вызывает RemoveFolderFromTemplateRecursive(Child)
969 Объявляет — UProductionSettings* ProductionSettings = GetMutableDefault<UProductionSettings>();
970 Вызывает ProductionSettings->RemoveTemplateFolder(ProductionSettings->GetActiveProductionID(), TreeItem->Path.GetInternalPathString())
972 Вызывает TreeItem->Children.Empty()
```

<a id="sym-860641"></a>

## SFolderHierarchyPanel::SetChildrenPathRecursive

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SFolderHierarchyPanel.cpp, строка 975 · function

```
void SFolderHierarchyPanel::SetChildrenPathRecursive(TSharedPtr<FTemplateFolderTreeItem> TreeItem,const FString & NewPath)
```

AST · строки 975–1010

```
977 Объявляет — UProductionSettings* ProductionSettings = GetMutableDefault<UProductionSettings>();
979 Перебор — for (TSharedPtr<FTemplateFolderTreeItem>& Child : TreeItem->Children)
981   Объявляет — const FString OldChildPath = Child->Path.GetInternalPathString();
982   Объявляет — const FString OldChildFolderName = FPaths::GetPathLeaf(OldChildPath);
985   Объявляет — const FString NewChildPath = NewPath / OldChildFolderName;
986   Вызывает Child->Path.SetPathFromString(NewChildPath, EContentBrowserPathType::Internal)
989   Если (DoesPathExist(NewChildPath))
991     Записывает в Child->Status значение ETemplateFolderStatus::Exists
993   Иначе
993     Если (TreeItem->Status == ETemplateFolderStatus::MissingDoNotCreate)
995       Записывает в Child->Status значение ETemplateFolderStatus::MissingDoNotCreate
997     Иначе
999       Записывает в Child->Status значение ETemplateFolderStatus::MissingCreate
1003   Вызывает ProductionSettings->RemoveTemplateFolder(ProductionSettings->GetActiveProductionID(), OldChildPath)
1005   Объявляет — const bool bCreateIfMissing = (Child->Status == ETemplateFolderStatus::MissingDoNotCreate) ? false : true;
1006   Вызывает ProductionSettings->AddTemplateFolder(ProductionSettings->GetActiveProductionID(), NewChildPath, bCreateIfMissing)
1008   Вызывает SetChildrenPathRecursive(Child, NewChildPath)
```

<a id="sym-860642"></a>

## SFolderHierarchyPanel::SetTemplateFolderStatusRecursive

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SFolderHierarchyPanel.cpp, строка 1012 · function

```
void SFolderHierarchyPanel::SetTemplateFolderStatusRecursive(TSharedPtr<FTemplateFolderTreeItem> TreeItem,ETemplateFolderStatus NewStatus)
```

AST · строки 1012–1028

```
1014 Записывает в TreeItem->Status значение NewStatus
1016 Объявляет — UProductionSettings* ProductionSettings = GetMutableDefault<UProductionSettings>();
1018 Объявляет — const FString Path = TreeItem->Path.GetInternalPathString();
1019 Вызывает ProductionSettings->RemoveTemplateFolder(ProductionSettings->GetActiveProductionID(), Path)
1021 Объявляет — const bool bCreateIfMissing = (TreeItem->Status == ETemplateFolderStatus::MissingDoNotCreate) ? false : true;
1022 Вызывает ProductionSettings->AddTemplateFolder(ProductionSettings->GetActiveProductionID(), Path, bCreateIfMissing)
1024 Перебор — for (TSharedPtr<FTemplateFolderTreeItem>& Child : TreeItem->Children)
1026   Вызывает SetTemplateFolderStatusRecursive(Child, NewStatus)
```

<a id="sym-860643"></a>

## SFolderHierarchyPanel::CreateUniqueFolderName

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SFolderHierarchyPanel.cpp, строка 1030 · function

```
FString SFolderHierarchyPanel::CreateUniqueFolderName(FContentBrowserItemPath InPath)
```

AST · строки 1030–1067

```
1033 Объявляет — const FText DefaultFolderBaseName = LOCTEXT("DefaultFolderName", "NewFolder");
1034 Объявляет — UContentBrowserDataSubsystem* ContentBrowserDataSubsystem = IContentBrowserDataModule::Get().GetSubsystem();
1036 Объявляет — const FString DefaultFolderName = DefaultFolderBaseName.ToString();
1037 Объявляет — int32 NewFolderPostfix = 0;
1038 Объявляет — FName CombinedPathName;
1039 Цикл — for (;;)
1041   Объявляет — FString CombinedPathNameStr = InPath.GetVirtualPathString() / DefaultFolderName;
1042   Если (NewFolderPostfix > 0)
1044     Вызывает CombinedPathNameStr.AppendInt(NewFolderPostfix)
1046   Операция — ++NewFolderPostfix
1048   Записывает в CombinedPathName значение *CombinedPathNameStr
1051   Объявляет — const FContentBrowserItem ExistingFolder = ContentBrowserDataSubsystem->GetItemAtPath(CombinedPathName, EContentBrowserItemTypeFilter::IncludeFolders);
1054   Вызывает CombinedPathNameStr.RemoveFromStart(TEXT("/All/Plugins"))
1055   Вызывает CombinedPathNameStr.RemoveFromStart(TEXT("/All"))
1058   Объявляет — TSharedPtr<FTemplateFolderTreeItem> Item = FindItemAtPath(CombinedPathNameStr);
1060   Если (!ExistingFolder.IsValid() && !Item.IsValid())
1062     Выходит из ближайшего цикла или switch — break;
1066 Возвращает FPaths::GetPathLeaf(CombinedPathName.ToString())
```

<a id="sym-860644"></a>

## SFolderHierarchyPanel::IsFolderEmpty

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SFolderHierarchyPanel.cpp, строка 1069 · function

```
bool SFolderHierarchyPanel::IsFolderEmpty(TSharedPtr<FTemplateFolderTreeItem> TreeItem) const
```

AST · строки 1069–1095

```
1071 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::Get().GetModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
1074 Объявляет — const FString ResolvedPath = ResolveTemplatePath(TreeItem->Path.GetInternalPathString());
1076 Объявляет — FARFilter Filter;
1077 Записывает в Filter.bRecursivePaths значение true
1078 Вызывает Filter.PackagePaths.Add(FName(*ResolvedPath))
1081 Объявляет — TArray<FAssetData> AssetDataList;
1082 Вызывает AssetRegistryModule.Get().GetAssets(Filter, AssetDataList)
1085 Объявляет — bool bIsEmpty = true;
1086 Перебор — for (const FAssetData& AssetData : AssetDataList)
1088   Если (AssetData.GetClass() != UDirectoryPlaceholder::StaticClass())
1090     Записывает в bIsEmpty значение false
1094 Возвращает bIsEmpty
```

<a id="sym-860645"></a>

## SFolderHierarchyPanel::DoesPathExist

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SFolderHierarchyPanel.cpp, строка 1097 · function

```
bool SFolderHierarchyPanel::DoesPathExist(const FString & Path) const
```

AST · строки 1097–1102

```
1100 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::GetModuleChecked<FAssetRegistryModule>("AssetRegistry");
1101 Возвращает AssetRegistryModule.Get().PathExists(ResolveTemplatePath(Path))
```

<a id="sym-860646"></a>

## SFolderHierarchyPanel::ResolveTemplatePath

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SFolderHierarchyPanel.cpp, строка 1104 · function

```
FString SFolderHierarchyPanel::ResolveTemplatePath(const FString & TemplatePath) const
```

AST · строки 1104–1113

```
1106 Объявляет — UNamingTokensEngineSubsystem* NamingTokensSubsystem = GEngine->GetEngineSubsystem<UNamingTokensEngineSubsystem>();
1108 Объявляет — FNamingTokenFilterArgs FilterArgs;
1109 Вызывает FilterArgs.AdditionalNamespacesToInclude.Add(UCineAssemblyNamingTokens::TokenNamespace)
1111 Объявляет — const FNamingTokenResultData Result = NamingTokensSubsystem->EvaluateTokenString(TemplatePath, FilterArgs);
1112 Возвращает Result.EvaluatedText.ToString()
```

<a id="sym-860647"></a>

## SFolderHierarchyPanel::GetFolderIconBadge

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SFolderHierarchyPanel.cpp, строка 1115 · function

```
const FSlateBrush * SFolderHierarchyPanel::GetFolderIconBadge(TSharedPtr<FTemplateFolderTreeItem> TreeItem) const
```

AST · строки 1115–1128

```
1117 Если (TreeItem->Status == ETemplateFolderStatus::MissingCreate)
1119   Объявляет — const FSlateBrush* WarningBrush = FSlateIcon(FCineAssemblyToolsStyle::StyleName, "Badges.FolderNew").GetIcon();
1120   Возвращает WarningBrush
1122 Иначе
1122   Если (TreeItem->Status == ETemplateFolderStatus::MissingDoNotCreate)
1124     Объявляет — const FSlateBrush* WarningBrush = FSlateIcon(FCineAssemblyToolsStyle::StyleName, "Badges.FolderRename").GetIcon();
1125     Возвращает WarningBrush
1127 Возвращает nullptr
```

<a id="sym-860648"></a>

## SFolderHierarchyPanel::GetFolderStatusText

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SFolderHierarchyPanel.cpp, строка 1130 · function

```
FText SFolderHierarchyPanel::GetFolderStatusText(TSharedPtr<FTemplateFolderTreeItem> TreeItem) const
```

AST · строки 1130–1141

```
1132 Выбор ветви — switch (TreeItem->Status)
1134   Ветка ETemplateFolderStatus::MissingCreate
1135     Возвращает LOCTEXT("Status_MissingCreate", "Create")
1136   Ветка ETemplateFolderStatus::MissingDoNotCreate
1137     Возвращает LOCTEXT("Status_MissingDoNotCreate", "Do Not Create")
1138   Ветка default
1139     Возвращает FText::GetEmpty()
```

<a id="sym-860649"></a>

## FTemplateFolderDragDrop::New

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SFolderHierarchyPanel.cpp, строка 1143 · function

```
TSharedRef<FTemplateFolderDragDrop> FTemplateFolderDragDrop::New(const FString & Name)
```

AST · строки 1143–1151

```
1145 Объявляет — TSharedRef<FTemplateFolderDragDrop> DragDropOp = MakeShared<FTemplateFolderDragDrop>();
1146 Записывает в DragDropOp->MouseCursor значение EMouseCursor::GrabHandClosed
1147 Записывает в DragDropOp->ItemName значение Name
1148 Вызывает DragDropOp->Construct()
1150 Возвращает DragDropOp
```

<a id="sym-860650"></a>

## FTemplateFolderDragDrop::GetDefaultDecorator

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SFolderHierarchyPanel.cpp, строка 1153 · function

```
TSharedPtr<SWidget> FTemplateFolderDragDrop::GetDefaultDecorator() const
```

AST · строки 1153–1178

```
1155 Возвращает SNew(SBorder) .Padding(8.0f) .BorderImage(FCineAssemblyToolsStyle::Get().GetBrush("ProductionWizard.PanelBackground")) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(0.0f, 0.0f, 2.0f, 0.0f) [ SNew(SImage) .ColorAndOpacity(FAppStyle::Get().GetSlateColor("ContentBrowser.DefaultFolderColor")) .Image(FCineAssemblyToolsStyle::Get().GetBrush("Icons.Folder")) ] + SHorizontalBox::Slot() .FillWidth(1.0f) .VAlign(VAlign_Center) [ SNew(STextBlock).Text(FText::FromString(ItemName)) ] ]
```

<a id="sym-860651"></a>

## FTemplateFolderDragDrop::OnDragged

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SFolderHierarchyPanel.cpp, строка 1180 · function

```
void FTemplateFolderDragDrop::OnDragged(const class FDragDropEvent & DragDropEvent)
```

AST · строки 1180–1186

```
1182 Если (CursorDecoratorWindow.IsValid())
1184   Вызывает CursorDecoratorWindow->MoveWindowTo(DragDropEvent.GetScreenSpacePosition() - (CursorDecoratorWindow->GetSizeInScreen() * FVector2f(0.0f, 0.5f)))
```

<a id="sym-860652"></a>

## FTemplateFolderDragDrop::OnDrop

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SFolderHierarchyPanel.cpp, строка 1188 · function

```
void FTemplateFolderDragDrop::OnDrop(bool bDropWasHandled,const FPointerEvent & MouseEvent)
```

AST · строки 1188–1194

```
1190 Если (!bDropWasHandled)
1192   Вызывает OnDropNotHandled.ExecuteIfBound()
```

<a id="sym-860653"></a>

## FTemplateFolderDragDrop::DRAG_DROP_OPERATOR_TYPE

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SFolderHierarchyPanel.h, строка 58 · prototype

```
FTemplateFolderDragDrop::DRAG_DROP_OPERATOR_TYPE(FTemplateFolderDragDrop,FDragDropOperation)
```

[Одноимённые определения макроса](macros.md#macro-470)

<a id="sym-860654"></a>

## FTemplateFolderDragDrop::FTemplateFolderDragDrop

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SFolderHierarchyPanel.h, строка 62 · prototype

```
FTemplateFolderDragDrop::FTemplateFolderDragDrop()
```

Явное объявление · строки 62–62

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-860655"></a>

## FTemplateFolderDragDrop::New

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SFolderHierarchyPanel.h, строка 64 · prototype

```
TSharedRef<FTemplateFolderDragDrop> FTemplateFolderDragDrop::New(const FString & Name)
```

[Разбор связанной реализации](symbols-0861.md#sym-860649)

<a id="sym-860656"></a>

## FTemplateFolderDragDrop::OnDrop

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SFolderHierarchyPanel.h, строка 67 · prototype

```
void FTemplateFolderDragDrop::OnDrop(bool bDropWasHandled,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0861.md#sym-860652)

Комментарий исходника

```
Begin FDragDropOperation overrides
```

<a id="sym-860657"></a>

## FTemplateFolderDragDrop::OnDragged

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SFolderHierarchyPanel.h, строка 68 · prototype

```
void FTemplateFolderDragDrop::OnDragged(const class FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-0861.md#sym-860651)

<a id="sym-860658"></a>

## FTemplateFolderDragDrop::GetDefaultDecorator

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SFolderHierarchyPanel.h, строка 69 · prototype

```
TSharedPtr<SWidget> FTemplateFolderDragDrop::GetDefaultDecorator() const
```

[Разбор связанной реализации](symbols-0861.md#sym-860650)

<a id="sym-860659"></a>

## SFolderHierarchyPanel::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SFolderHierarchyPanel.h, строка 88 · function

```
SFolderHierarchyPanel::SLATE_BEGIN_ARGS(SFolderHierarchyPanel)
```

AST · строки 88–88

```
88 Пустое тело функции.
```

<a id="sym-860660"></a>

## SFolderHierarchyPanel::SFolderHierarchyPanel

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SFolderHierarchyPanel.h, строка 91 · prototype

```
SLATE_END_ARGS () SFolderHierarchyPanel::SFolderHierarchyPanel()
```

Явное объявление · строки 91–91

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-860661"></a>

## SFolderHierarchyPanel::~SFolderHierarchyPanel

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SFolderHierarchyPanel.h, строка 92 · prototype

```
SFolderHierarchyPanel::~SFolderHierarchyPanel()
```

[Разбор связанной реализации](symbols-0861.md#sym-860610)

<a id="sym-860662"></a>

## SFolderHierarchyPanel::Construct

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SFolderHierarchyPanel.h, строка 94 · prototype

```
void SFolderHierarchyPanel::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0861.md#sym-860608)

<a id="sym-860663"></a>

## SFolderHierarchyPanel::OnGenerateRow

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SFolderHierarchyPanel.h, строка 98 · prototype

```
TSharedRef<ITableRow> SFolderHierarchyPanel::OnGenerateRow(TSharedPtr<FTemplateFolderTreeItem> TreeItem,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0861.md#sym-860611)

Комментарий исходника

```
Generates the row widget for an entry in the tree view
```

<a id="sym-860664"></a>

## SFolderHierarchyPanel::OnGetChildren

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SFolderHierarchyPanel.h, строка 101 · prototype

```
void SFolderHierarchyPanel::OnGetChildren(TSharedPtr<FTemplateFolderTreeItem> TreeItem,TArray<TSharedPtr<FTemplateFolderTreeItem>> & OutNodes)
```

[Разбор связанной реализации](symbols-0861.md#sym-860614)

Комментарий исходника

```
Gets the children of the input tree view item to build additional tree rows
```

<a id="sym-860665"></a>

## SFolderHierarchyPanel::OnItemsRebuilt

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SFolderHierarchyPanel.h, строка 104 · prototype

```
void SFolderHierarchyPanel::OnItemsRebuilt()
```

[Разбор связанной реализации](symbols-0861.md#sym-860615)

Комментарий исходника

```
Callback when the tree view rebuilds itself, used here to allow the user to immediately rename the item after the tree view updates to show it
```

<a id="sym-860666"></a>

## SFolderHierarchyPanel::SetExpansionRecursive

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SFolderHierarchyPanel.h, строка 107 · prototype

```
void SFolderHierarchyPanel::SetExpansionRecursive(TSharedPtr<FTemplateFolderTreeItem> TreeItem,bool bInExpand) const
```

[Разбор связанной реализации](symbols-0861.md#sym-860616)

Комментарий исходника

```
Set the expansion state of the input treem item and all of its children (recursively)
```

<a id="sym-860667"></a>

## SFolderHierarchyPanel::OnContextMenuOpening

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SFolderHierarchyPanel.h, строка 110 · prototype

```
TSharedPtr<SWidget> SFolderHierarchyPanel::OnContextMenuOpening()
```

[Разбор связанной реализации](symbols-0861.md#sym-860617)

Комментарий исходника

```
Spawns a context menu when the user right-clicks on an entry in the tree view
```

<a id="sym-860668"></a>

## SFolderHierarchyPanel::OnKeyDown

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SFolderHierarchyPanel.h, строка 113 · prototype

```
FReply SFolderHierarchyPanel::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0861.md#sym-860620)

Комментарий исходника

```
Handles key presses on the tree view
```

<a id="sym-860669"></a>

## SFolderHierarchyPanel::OnTreeViewDoubleClick

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SFolderHierarchyPanel.h, строка 116 · prototype

```
void SFolderHierarchyPanel::OnTreeViewDoubleClick(TSharedPtr<FTemplateFolderTreeItem> TreeItem)
```

[Разбор связанной реализации](symbols-0861.md#sym-860621)

Комментарий исходника

```
Handles double clicks on the tree view to rename the item
```

<a id="sym-860670"></a>

## SFolderHierarchyPanel::OnTreeRowDragDetected

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SFolderHierarchyPanel.h, строка 119 · prototype

```
FReply SFolderHierarchyPanel::OnTreeRowDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0861.md#sym-860622)

Комментарий исходника

```
Begins a drag and drop event to drag an item out of the content tree view
```

<a id="sym-860671"></a>

## SFolderHierarchyPanel::OnTreeRowAcceptDrop

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SFolderHierarchyPanel.h, строка 122 · prototype

```
FReply SFolderHierarchyPanel::OnTreeRowAcceptDrop(const FDragDropEvent & InDragDropEvent,EItemDropZone InDropZone,TSharedPtr<FTemplateFolderTreeItem> InItem)
```

[Разбор связанной реализации](symbols-0861.md#sym-860624)

Комментарий исходника

```
Callback when an item is dropped onto a folder in the content tree view to add it to the children of that row
```

<a id="sym-860672"></a>

## SFolderHierarchyPanel::BuildTreeFromProductionTemplate

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SFolderHierarchyPanel.h, строка 125 · prototype

```
void SFolderHierarchyPanel::BuildTreeFromProductionTemplate()
```

[Разбор связанной реализации](symbols-0861.md#sym-860626)

Комментарий исходника

```
Builds the template folder list items (displayed in the tree view) using the current active production's folder template
```

<a id="sym-860673"></a>

## SFolderHierarchyPanel::OnAddFolderToTemplate

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SFolderHierarchyPanel.h, строка 128 · prototype

```
FReply SFolderHierarchyPanel::OnAddFolderToTemplate()
```

[Разбор связанной реализации](symbols-0861.md#sym-860629)

Комментарий исходника

```
Adds a new folder to the template under the currently selected tree item
```

<a id="sym-860674"></a>

## SFolderHierarchyPanel::OnCreateTemplateFolders

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SFolderHierarchyPanel.h, строка 131 · prototype

```
FReply SFolderHierarchyPanel::OnCreateTemplateFolders()
```

[Разбор связанной реализации](symbols-0861.md#sym-860631)

Комментарий исходника

```
Creates any template folders whose status is MissingCreate in the Content Browser
```

<a id="sym-860675"></a>

## SFolderHierarchyPanel::OnResetTemplateChanges

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SFolderHierarchyPanel.h, строка 134 · prototype

```
FReply SFolderHierarchyPanel::OnResetTemplateChanges()
```

[Разбор связанной реализации](symbols-0861.md#sym-860632)

Комментарий исходника

```
Resets the active production's template to the previously cached state and updates the tree view
```

<a id="sym-860676"></a>

## SFolderHierarchyPanel::IsValidFolderName

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SFolderHierarchyPanel.h, строка 137 · prototype

```
bool SFolderHierarchyPanel::IsValidFolderName(const FText & InText,FText & OutErrorMessage,TSharedPtr<FTemplateFolderTreeItem> TreeItem)
```

[Разбор связанной реализации](symbols-0861.md#sym-860633)

Комментарий исходника

```
Returns true if the input text is a valid folder name, otherwise false and fills the output error message accordingly
```

<a id="sym-860677"></a>

## SFolderHierarchyPanel::SetTemplateFolderName

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SFolderHierarchyPanel.h, строка 143 · prototype

```
void SFolderHierarchyPanel::SetTemplateFolderName(const FText & InText,ETextCommit::Type InCommitType,TSharedPtr<FTemplateFolderTreeItem> TreeItem)
```

[Разбор связанной реализации](symbols-0861.md#sym-860634)

Комментарий исходника

```
Sets the name of the input template folder.
If the folder exists in the Content Browser, and is empty, the user is prompted with the option to also rename the Content Browser folder
```

<a id="sym-860678"></a>

## SFolderHierarchyPanel::DeleteTemplateFolder

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SFolderHierarchyPanel.h, строка 149 · prototype

```
void SFolderHierarchyPanel::DeleteTemplateFolder(TSharedPtr<FTemplateFolderTreeItem> SelectedTreeItem)
```

[Разбор связанной реализации](symbols-0861.md#sym-860636)

Комментарий исходника

```
Deletes the input template folder from the template.
If the folder exists in the Content Browser, and is empty, the user is prompted with the option to also delete the Content Browser folder
```

<a id="sym-860679"></a>

## SFolderHierarchyPanel::FindItemAtPath

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SFolderHierarchyPanel.h, строка 152 · prototype

```
TSharedPtr<FTemplateFolderTreeItem> SFolderHierarchyPanel::FindItemAtPath(const FString & Path)
```

[Разбор связанной реализации](symbols-0861.md#sym-860638)

Комментарий исходника

```
Returns the template folder tree item whose path matches the input path
```

<a id="sym-860680"></a>

## SFolderHierarchyPanel::FindItemAtPathRecursive

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SFolderHierarchyPanel.h, строка 153 · prototype

```
TSharedPtr<FTemplateFolderTreeItem> SFolderHierarchyPanel::FindItemAtPathRecursive(TSharedPtr<FTemplateFolderTreeItem> TreeItem,const FString & Path)
```

[Разбор связанной реализации](symbols-0861.md#sym-860637)

<a id="sym-860681"></a>

## SFolderHierarchyPanel::CreateFolderFromTemplateRecursive

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SFolderHierarchyPanel.h, строка 156 · prototype

```
void SFolderHierarchyPanel::CreateFolderFromTemplateRecursive(TSharedPtr<FTemplateFolderTreeItem> TreeItem)
```

[Разбор связанной реализации](symbols-0861.md#sym-860639)

Комментарий исходника

```
Walks the template folder tree and creates all folders marked as MissingCreate
```

<a id="sym-860682"></a>

## SFolderHierarchyPanel::RemoveFolderFromTemplateRecursive

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SFolderHierarchyPanel.h, строка 159 · prototype

```
void SFolderHierarchyPanel::RemoveFolderFromTemplateRecursive(TSharedPtr<FTemplateFolderTreeItem> TreeItem)
```

[Разбор связанной реализации](symbols-0861.md#sym-860640)

Комментарий исходника

```
Removes the input tree item and all of its children (recursively) from the template
```

<a id="sym-860683"></a>

## SFolderHierarchyPanel::SetChildrenPathRecursive

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SFolderHierarchyPanel.h, строка 162 · prototype

```
void SFolderHierarchyPanel::SetChildrenPathRecursive(TSharedPtr<FTemplateFolderTreeItem> TreeItem,const FString & NewPath)
```

[Разбор связанной реализации](symbols-0861.md#sym-860641)

Комментарий исходника

```
Modifies the path of the input tree item and all of its children (recursively) with the input new path
```

<a id="sym-860684"></a>

## SFolderHierarchyPanel::SetTemplateFolderStatusRecursive

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SFolderHierarchyPanel.h, строка 165 · prototype

```
void SFolderHierarchyPanel::SetTemplateFolderStatusRecursive(TSharedPtr<FTemplateFolderTreeItem> TreeItem,ETemplateFolderStatus NewStatus)
```

[Разбор связанной реализации](symbols-0861.md#sym-860642)

Комментарий исходника

```
Sets the folder status of the input tree item and all of its children (recursively)
```

<a id="sym-860685"></a>

## SFolderHierarchyPanel::CreateUniqueFolderName

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SFolderHierarchyPanel.h, строка 168 · prototype

```
FString SFolderHierarchyPanel::CreateUniqueFolderName(FContentBrowserItemPath InPath)
```

[Разбор связанной реализации](symbols-0861.md#sym-860643)

Комментарий исходника

```
Returns a valid folder name that is unique at the input path in both the Content Browser and the Folder Template
```

<a id="sym-860686"></a>

## SFolderHierarchyPanel::IsFolderEmpty

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SFolderHierarchyPanel.h, строка 171 · prototype

```
bool SFolderHierarchyPanel::IsFolderEmpty(TSharedPtr<FTemplateFolderTreeItem> TreeItem) const
```

[Разбор связанной реализации](symbols-0861.md#sym-860644)

Комментарий исходника

```
Returns true if the input tree item exists in the Content Browser and contains any assets (other than placeholders)
```

<a id="sym-860687"></a>

## SFolderHierarchyPanel::GetFolderIconBadge

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SFolderHierarchyPanel.h, строка 174 · prototype

```
const FSlateBrush * SFolderHierarchyPanel::GetFolderIconBadge(TSharedPtr<FTemplateFolderTreeItem> TreeItem) const
```

[Разбор связанной реализации](symbols-0861.md#sym-860647)

Комментарий исходника

```
Returns the badge icon to overlay on top of the folder icon for the input tree item
```

<a id="sym-860688"></a>

## SFolderHierarchyPanel::GetFolderStatusText

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SFolderHierarchyPanel.h, строка 177 · prototype

```
FText SFolderHierarchyPanel::GetFolderStatusText(TSharedPtr<FTemplateFolderTreeItem> TreeItem) const
```

[Разбор связанной реализации](symbols-0861.md#sym-860648)

Комментарий исходника

```
Returns the status text to display next to the input tree item in its row in the tree view
```

<a id="sym-860689"></a>

## SFolderHierarchyPanel::DoesPathExist

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SFolderHierarchyPanel.h, строка 180 · prototype

```
bool SFolderHierarchyPanel::DoesPathExist(const FString & Path) const
```

[Разбор связанной реализации](symbols-0861.md#sym-860645)

Комментарий исходника

```
Returns true if the path already exists in the asset registry
```

<a id="sym-860690"></a>

## SFolderHierarchyPanel::ResolveTemplatePath

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SFolderHierarchyPanel.h, строка 183 · prototype

```
FString SFolderHierarchyPanel::ResolveTemplatePath(const FString & TemplatePath) const
```

[Разбор связанной реализации](symbols-0861.md#sym-860646)

Комментарий исходника

```
Resolves any naming tokens in the input template path against the active production context. Returns the resolved path string.
```

<a id="sym-860691"></a>

## SNamingTokensPanel::Construct

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SNamingTokensPanel.cpp, строка 20 · function

```
void SNamingTokensPanel::Construct(const FArguments & InArgs)
```

AST · строки 20–259

```
22 Объявляет — const UNamingTokensEngineSubsystem* const NamingTokensSubsystem = GEngine->GetEngineSubsystem<UNamingTokensEngineSubsystem>();
25 Объявляет — const UNamingTokens* const GlobalTokens = NamingTokensSubsystem->GetNamingTokens(UGlobalNamingTokens::GetGlobalNamespace());
26 Объявляет — const TArray<FNamingTokenData>& GlobalTokenData = GlobalTokens->GetDefaultTokens();
27 Перебор — for (const FNamingTokenData& TokenData : GlobalTokenData)
29   Вызывает GlobalTokenListItems.Add(MakeShared<FNamingTokenData>(TokenData))
31 Вызывает GlobalTokenListItems.Sort([](const TSharedPtr<FNamingTokenData>& A, const TSharedPtr<FNamingTokenData>& B) { return A->TokenKey < B->TokenKey; })
34 Объявляет — TArray<FString> TokenNamespaces = NamingTokensSubsystem->GetAllNamespaces();
37 Вызывает TokenNamespaces.Remove(UGlobalNamingTokens::GetGlobalNamespace())
39 Перебор — for (const FString& GlobalNamespace : TokenNamespaces)
41   Вызывает NamingTokenNamespaceListItems.Add(MakeShared<FString>(GlobalNamespace))
43 Вызывает NamingTokenNamespaceListItems.Sort([](const TSharedPtr<FString>& A, const TSharedPtr<FString>& B) { return *A < *B; })
46 Вызывает CustomTokenListItems.Empty()
48 Операция — ChildSlot [ SNew(SVerticalBox) // Active Production Selector + SVerticalBox::Slot() .AutoHeight() [ SNew(SActiveProductionCombo) ] // Separator + SVerticalBox::Slot() .AutoHeight() [ SNew(SSeparator) .Orientation(Orient_Horizontal) .Thickness(2.0f) ] // Naming Tokens Panel + SVerticalBox::Slot() .FillHeight(1.0f) [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("Brushes.Panel")) .Padding(16.0f) [ SNew(SVerticalBox) // Title + SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 0.0f, 0.0f, 4.0f) [ SNew(STextBlock) .Text(LOCTEXT("NamingTokensTitle", "Production Settings")) .Font(FCineAssemblyToolsStyle::Get().GetFontStyle("ProductionWizard.TitleFont")) ] // Heading + SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 0.0f, 0.0f, 4.0f) [ SNew(STextBlock) .Text(LOCTEXT("NamingTokensHeading", "Naming Tokens")) .Font(FCineAssemblyToolsStyle::Get().GetFontStyle("ProductionWizard.HeadingFont")) ] // Info Text + SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 0.0f, 0.0f, 8.0f) [ SNew(STextBlock) .Text(LOCTEXT("NamingTokensInfoText", "Naming tokens insert relevant information automatically into your asset names.")) ] // Global Tokens Info Text + SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 0.0f, 0.0f, 16.0f) [ SNew(STextBlock) .Text(LOCTEXT("GlobalTokensInfoText", "The following global tokens are built-in tokens you can use in all projects and tools. They are always replaced by the values shown here.")) .AutoWrapText(true) ] // Global Tokens List View + SVerticalBox::Slot() .AutoHeight() .MaxHeight(26 + 24 * 5) .Padding(0.0f, 0.0f, 0.0f, 16.0f) [ SAssignNew(GlobalTokenListView, SListView<TSharedPtr<FNamingTokenData>>) .ListItemsSource(&GlobalTokenListItems) .OnGenerateRow(this, &SNamingTokensPanel::OnGenerateNamingTokenRow) .SelectionMode(ESelectionMode::None) .HeaderRow ( SNew(SHeaderRow) + SHeaderRow::Column("NamingTokens") .DefaultLabel(LOCTEXT("GlobalTokensLabel", "Global Tokens")) .FillWidth(0.3f) .OnSort(this, &SNamingTokensPanel::HandleGlobalTokenListSort) .SortMode_Lambda([this]() { return GlobalTokenListSortMode; }) + SHeaderRow::Column("Description") .DefaultLabel(LOCTEXT("DescriptionLabel", "Description")) .FillWidth(0.7f) ) ] // Separator + SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 0.0f, 0.0f, 16.0f) [ SNew(SSeparator) .Orientation(Orient_Horizontal) .Thickness(2.0f) ] // Custom Tokens Info Text + SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 0.0f, 0.0f, 16.0f) [ SNew(STextBlock) .Text(LOCTEXT("CustomTokensInfoText", "Your project also defines the following namespaces and custom naming tokens.")) .AutoWrapText(true) ] // Custom Naming Tokens + SVerticalBox::Slot() .FillHeight(1.0f) .Padding(0.0f, 0.0f, 0.0f, 0.0f) [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("Brushes.Background")) .Padding(4.0f) [ SNew(SHorizontalBox) // Namespaces List View + SHorizontalBox::Slot() .FillWidth(0.5f) .Padding(0.0f, 0.0f, 4.0f, 0.0f) [ SNew(SOverlay) + SOverlay::Slot() [ SAssignNew(NamingTokenNamespaceListView, SListView<TSharedPtr<FString>>) .ListItemsSource(&NamingTokenNamespaceListItems) .OnGenerateRow(this, &SNamingTokensPanel::OnGenerateNamingTokenNamespaceRow) .SelectionMode(ESelectionMode::Single) .OnSelectionChanged(this, &SNamingTokensPanel::OnNamespaceSelectionChanged) .HeaderRow ( SNew(SHeaderRow) + SHeaderRow::Column("Namespaces") .DefaultLabel(LOCTEXT("NamespacesLabel", "Namespaces")) .OnSort(this, &SNamingTokensPanel::HandleNamespaceListSort) .SortMode_Lambda([this]() { return NamespaceListSortMode; }) ) ] + SOverlay::Slot() .Padding(0.0f, 42.0f, 0.0f, 0.0f) .HAlign(HAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("NoNamespacesFoundHintText", "No namespaces found in your project.")) .TextStyle(FAppStyle::Get(), "HintText") .Visibility_Lambda([this]() -> EVisibility { return NamingTokenNamespaceListItems.IsEmpty() ? EVisibility::Visible : EVisibility::Collapsed; }) ] ] // Custom Naming Token List View + SHorizontalBox::Slot() .FillWidth(0.5f) [ SNew(SOverlay) + SOverlay::Slot() [ SAssignNew(CustomTokenListView, SListView<TSharedPtr<FNamingTokenData>>) .ListItemsSource(&CustomTokenListItems) .OnGenerateRow(this, &SNamingTokensPanel::OnGenerateNamingTokenRow) .SelectionMode(ESelectionMode::None) .HeaderRow ( SNew(SHeaderRow) + SHeaderRow::Column("NamingTokens") .DefaultLabel(LOCTEXT("CustomTokensLabel", "Naming Tokens")) .FillWidth(0.5f) .OnSort(this, &SNamingTokensPanel::HandleCustomTokenListSort) .SortMode_Lambda([this]() { return CustomTokenListSortMode; }) + SHeaderRow::Column("Description") .DefaultLabel(LOCTEXT("DescriptionLabel", "Description")) .FillWidth(0.5f) ) ] + SOverlay::Slot() .Padding(0.0f, 42.0f, 0.0f, 0.0f) .HAlign(HAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("NoNamespaceSelectedHintText", "Select a namespace to see its naming tokens.")) .TextStyle(FAppStyle::Get(), "HintText") .Visibility_Lambda([this]() -> EVisibility { return (NamingTokenNamespaceListView->GetNumItemsSelected() == 0) ? EVisibility::Visible : EVisibility::Collapsed; }) ] ] ] ] ] ] ]
```

<a id="sym-860692"></a>

## SNamingTokensPanel::Construct::__anonc49f979f0102

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SNamingTokensPanel.cpp, строка 31 · function

```
SNamingTokensPanel::Construct::__anonc49f979f0102(const TSharedPtr<FNamingTokenData>& A, const TSharedPtr<FNamingTokenData>& B)
```

Лямбда AST · строки 31–31

```
31 Захват лямбды — []
31 Возвращает A->TokenKey < B->TokenKey
```

<a id="sym-860693"></a>

## SNamingTokensPanel::Construct::__anonc49f979f0202

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SNamingTokensPanel.cpp, строка 43 · function

```
SNamingTokensPanel::Construct::__anonc49f979f0202(const TSharedPtr<FString>& A, const TSharedPtr<FString>& B)
```

Лямбда AST · строки 43–43

```
43 Захват лямбды — []
43 Возвращает *A < *B
```

<a id="sym-860694"></a>

## SNamingTokensPanel::Construct::__anonc49f979f0302

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SNamingTokensPanel.cpp, строка 135 · function

```
SNamingTokensPanel::Construct::__anonc49f979f0302()
```

Лямбда AST · строки 135–135

```
135 Захват лямбды — [this]
135 Возвращает GlobalTokenListSortMode
```

<a id="sym-860695"></a>

## SNamingTokensPanel::Construct::__anonc49f979f0402

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SNamingTokensPanel.cpp, строка 195 · function

```
SNamingTokensPanel::Construct::__anonc49f979f0402()
```

Лямбда AST · строки 195–195

```
195 Захват лямбды — [this]
195 Возвращает NamespaceListSortMode
```

<a id="sym-860696"></a>

## SNamingTokensPanel::Construct::__anonc49f979f0502

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SNamingTokensPanel.cpp, строка 207 · function

```
EVisibility SNamingTokensPanel::Construct::__anonc49f979f0502()
```

Лямбда AST · строки 207–209

```
206 Захват лямбды — [this]
208 Возвращает NamingTokenNamespaceListItems.IsEmpty() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-860697"></a>

## SNamingTokensPanel::Construct::__anonc49f979f0602

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SNamingTokensPanel.cpp, строка 233 · function

```
SNamingTokensPanel::Construct::__anonc49f979f0602()
```

Лямбда AST · строки 233–233

```
233 Захват лямбды — [this]
233 Возвращает CustomTokenListSortMode
```

<a id="sym-860698"></a>

## SNamingTokensPanel::Construct::__anonc49f979f0702

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SNamingTokensPanel.cpp, строка 249 · function

```
EVisibility SNamingTokensPanel::Construct::__anonc49f979f0702()
```

Лямбда AST · строки 249–251

```
248 Захват лямбды — [this]
250 Возвращает (NamingTokenNamespaceListView->GetNumItemsSelected() == 0) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-860699"></a>

## SNamingTokensPanel::OnNamespaceSelectionChanged

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SNamingTokensPanel.cpp, строка 261 · function

```
void SNamingTokensPanel::OnNamespaceSelectionChanged(TSharedPtr<FString> SelectedNamespace,ESelectInfo::Type SelectInfo)
```

AST · строки 261–289

```
263 Вызывает CustomTokenListItems.Empty()
265 Если (SelectedNamespace)
267   Объявляет — UNamingTokensEngineSubsystem* NamingTokensSubsystem = GEngine->GetEngineSubsystem<UNamingTokensEngineSubsystem>();
268   Если (UNamingTokens* CustomTokens = NamingTokensSubsystem->GetNamingTokens(*SelectedNamespace))
270     Объявляет — const TArray<FNamingTokenData>& CustomTokenData = CustomTokens->GetAllTokens();
272     Перебор — for (const FNamingTokenData& TokenData : CustomTokenData)
274       Вызывает CustomTokenListItems.Add(MakeShared<FNamingTokenData>(TokenData))
278   Если (CustomTokenListSortMode == EColumnSortMode::Ascending)
280     Вызывает CustomTokenListItems.Sort([](const TSharedPtr<FNamingTokenData>& A, const TSharedPtr<FNamingTokenData>& B) { return A->TokenKey < B->TokenKey; })
282   Иначе
284     Вызывает CustomTokenListItems.Sort([](const TSharedPtr<FNamingTokenData>& A, const TSharedPtr<FNamingTokenData>& B) { return A->TokenKey > B->TokenKey; })
288 Вызывает CustomTokenListView->RebuildList()
```

<a id="sym-860700"></a>

## SNamingTokensPanel::OnNamespaceSelectionChanged::__anonc49f979f0802

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SNamingTokensPanel.cpp, строка 280 · function

```
SNamingTokensPanel::OnNamespaceSelectionChanged::__anonc49f979f0802(const TSharedPtr<FNamingTokenData>& A, const TSharedPtr<FNamingTokenData>& B)
```

Лямбда AST · строки 280–280

```
280 Захват лямбды — []
280 Возвращает A->TokenKey < B->TokenKey
```

<a id="sym-860701"></a>

## SNamingTokensPanel::OnNamespaceSelectionChanged::__anonc49f979f0902

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SNamingTokensPanel.cpp, строка 284 · function

```
SNamingTokensPanel::OnNamespaceSelectionChanged::__anonc49f979f0902(const TSharedPtr<FNamingTokenData>& A, const TSharedPtr<FNamingTokenData>& B)
```

Лямбда AST · строки 284–284

```
284 Захват лямбды — []
284 Возвращает A->TokenKey > B->TokenKey
```

<a id="sym-860702"></a>

## SNamingTokensPanel::OnGenerateNamingTokenRow

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SNamingTokensPanel.cpp, строка 291 · function

```
TSharedRef<ITableRow> SNamingTokensPanel::OnGenerateNamingTokenRow(TSharedPtr<FNamingTokenData> InTokenData,const TSharedRef<STableViewBase> & OwnerTable)
```

Возвращает результат SNew с аргументами SNamingTokenRow, OwnerTable, InTokenData. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 291–294

```
293 Возвращает SNew(SNamingTokenRow, OwnerTable, InTokenData)
```

<a id="sym-860703"></a>

## SNamingTokensPanel::OnGenerateNamingTokenNamespaceRow

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SNamingTokensPanel.cpp, строка 296 · function

```
TSharedRef<ITableRow> SNamingTokensPanel::OnGenerateNamingTokenNamespaceRow(TSharedPtr<FString> InNamespace,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 296–330

```
298 Объявляет — auto IsActiveProductionValid = []() -> bool { const UProductionSettings* const ProductionSettings = GetDefault<UProductionSettings>(); TOptional<const FCinematicProduction> ActiveProduction = ProductionSettings->GetActiveProduction(); return ActiveProduction.IsSet(); };
305 Возвращает SNew(STableRow<TSharedPtr<FString>>, OwnerTable) .ShowSelection(true) .Padding(FMargin(8.0f, 4.0f, 8.0f, 4.0f)) .Content() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(SCheckBox) .Padding(FMargin(0.0f, 0.0f, 4.0f, 0.0f)) .OnCheckStateChanged(this, &SNamingTokensPanel::OnNamespaceChecked, InNamespace) .IsChecked(this, &SNamingTokensPanel::GetNamespaceCheckBoxState, InNamespace) .IsEnabled_Lambda(IsActiveProductionValid) ] + SHorizontalBox::Slot() .FillWidth(1.0f) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(FText::FromString(*InNamespace)) ] ]
```

<a id="sym-860704"></a>

## SNamingTokensPanel::OnGenerateNamingTokenNamespaceRow::__anonc49f979f0a02

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SNamingTokensPanel.cpp, строка 299 · function

```
bool SNamingTokensPanel::OnGenerateNamingTokenNamespaceRow::__anonc49f979f0a02()
```

Лямбда AST · строки 299–303

```
298 Захват лямбды — []
300 Объявляет — const UProductionSettings* const ProductionSettings = GetDefault<UProductionSettings>();
301 Объявляет — TOptional<const FCinematicProduction> ActiveProduction = ProductionSettings->GetActiveProduction();
302 Возвращает ActiveProduction.IsSet()
```

<a id="sym-860705"></a>

## SNamingTokensPanel::OnNamespaceChecked

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SNamingTokensPanel.cpp, строка 332 · function

```
void SNamingTokensPanel::OnNamespaceChecked(ECheckBoxState CheckBoxState,TSharedPtr<FString> Namespace)
```

AST · строки 332–343

```
334 Объявляет — UProductionSettings* ProductionSettings = GetMutableDefault<UProductionSettings>();
335 Если (CheckBoxState == ECheckBoxState::Checked)
337   Вызывает ProductionSettings->RemoveNamespaceFromDenyList(ProductionSettings->GetActiveProductionID(), *Namespace)
339 Иначе
339   Если (CheckBoxState == ECheckBoxState::Unchecked)
341     Вызывает ProductionSettings->AddNamespaceToDenyList(ProductionSettings->GetActiveProductionID(), *Namespace)
```

<a id="sym-860706"></a>

## SNamingTokensPanel::GetNamespaceCheckBoxState

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SNamingTokensPanel.cpp, строка 345 · function

```
ECheckBoxState SNamingTokensPanel::GetNamespaceCheckBoxState(TSharedPtr<FString> Namespace) const
```

AST · строки 345–357

```
347 Объявляет — const UProductionSettings* const ProductionSettings = GetDefault<UProductionSettings>();
348 Объявляет — TOptional<const FCinematicProduction> ActiveProduction = ProductionSettings->GetActiveProduction();
349 Если (ActiveProduction.IsSet())
351   Если (ActiveProduction.GetValue().NamingTokenNamespaceDenyList.Contains(*Namespace))
353     Возвращает ECheckBoxState::Unchecked
356 Возвращает ECheckBoxState::Checked
```

<a id="sym-860707"></a>

## SNamingTokensPanel::HandleGlobalTokenListSort

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SNamingTokensPanel.cpp, строка 359 · function

```
void SNamingTokensPanel::HandleGlobalTokenListSort(EColumnSortPriority::Type,const FName & ColumnId,EColumnSortMode::Type SortMode)
```

AST · строки 359–364

```
361 Записывает в GlobalTokenListSortMode значение SortMode
362 Вызывает Algo::Reverse(GlobalTokenListItems)
363 Вызывает GlobalTokenListView->RebuildList()
```

<a id="sym-860708"></a>

## SNamingTokensPanel::HandleNamespaceListSort

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SNamingTokensPanel.cpp, строка 366 · function

```
void SNamingTokensPanel::HandleNamespaceListSort(EColumnSortPriority::Type,const FName & ColumnId,EColumnSortMode::Type SortMode)
```

AST · строки 366–371

```
368 Записывает в NamespaceListSortMode значение SortMode
369 Вызывает Algo::Reverse(NamingTokenNamespaceListItems)
370 Вызывает NamingTokenNamespaceListView->RebuildList()
```

<a id="sym-860709"></a>

## SNamingTokensPanel::HandleCustomTokenListSort

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SNamingTokensPanel.cpp, строка 373 · function

```
void SNamingTokensPanel::HandleCustomTokenListSort(EColumnSortPriority::Type,const FName & ColumnId,EColumnSortMode::Type SortMode)
```

AST · строки 373–378

```
375 Записывает в CustomTokenListSortMode значение SortMode
376 Вызывает Algo::Reverse(CustomTokenListItems)
377 Вызывает CustomTokenListView->RebuildList()
```

<a id="sym-860710"></a>

## SNamingTokenRow::Construct

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SNamingTokensPanel.cpp, строка 380 · function

```
void SNamingTokenRow::Construct(const FArguments & Args,const TSharedRef<STableViewBase> & OwnerTableView,TSharedPtr<FNamingTokenData> & InRowData)
```

AST · строки 380–388

```
382 Записывает в TokenData значение InRowData
384 Объявляет — FSuperRowType::FArguments StyleArguments = FSuperRowType::FArguments() .Padding(FMargin(8.0f, 4.0f, 8.0f, 4.0f));
387 Вызывает SMultiColumnTableRow<TSharedPtr<FNamingTokenData>>::Construct(StyleArguments, OwnerTableView)
```

<a id="sym-860711"></a>

## SNamingTokenRow::GenerateWidgetForColumn

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SNamingTokensPanel.cpp, строка 390 · function

```
TSharedRef<SWidget> SNamingTokenRow::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 390–409

```
392 Если (ColumnName == TEXT("NamingTokens"))
394   Объявляет — const FString FormattedTokenKey = TEXT("{") + TokenData->TokenKey + TEXT("}");
396   Возвращает SNew(STextBlock) .Text(FText::FromString(FormattedTokenKey))
399 Иначе
399   Если (ColumnName == TEXT("Description"))
401     Объявляет — const FText ToolTipText = TokenData->Description.IsEmpty() ? TokenData->DisplayName : TokenData->Description;
403     Возвращает SNew(STextBlock) .Text(TokenData->DisplayName) .ToolTipText(ToolTipText)
408 Возвращает SNullWidget::NullWidget
```

<a id="sym-860712"></a>

## SNamingTokenRow::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SNamingTokensPanel.h, строка 16 · function

```
SNamingTokenRow::SLATE_BEGIN_ARGS(SNamingTokenRow)
```

AST · строки 16–16

```
16 Пустое тело функции.
```

<a id="sym-860713"></a>

## SNamingTokenRow::SLATE_END_ARGS

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SNamingTokensPanel.h, строка 17 · prototype

```
SNamingTokenRow::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-860714"></a>

## SNamingTokenRow::GenerateWidgetForColumn

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SNamingTokensPanel.h, строка 22 · prototype

```
TSharedRef<SWidget> SNamingTokenRow::GenerateWidgetForColumn(const FName & ColumnName)
```

[Разбор связанной реализации](symbols-0861.md#sym-860711)

Комментарий исходника

```
Creates the widget for this row for the specified column
```

<a id="sym-860715"></a>

## SNamingTokensPanel::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SNamingTokensPanel.h, строка 35 · function

```
SNamingTokensPanel::SLATE_BEGIN_ARGS(SNamingTokensPanel)
```

AST · строки 35–35

```
35 Пустое тело функции.
```

<a id="sym-860716"></a>

## SNamingTokensPanel::SLATE_END_ARGS

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SNamingTokensPanel.h, строка 36 · prototype

```
SNamingTokensPanel::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-860717"></a>

## SNamingTokensPanel::OnGenerateNamingTokenRow

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SNamingTokensPanel.h, строка 42 · prototype

```
TSharedRef<ITableRow> SNamingTokensPanel::OnGenerateNamingTokenRow(TSharedPtr<FNamingTokenData> InTokenData,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0861.md#sym-860702)

Комментарий исходника

```
Generates a row displaying token data
```

<a id="sym-860718"></a>

## SNamingTokensPanel::OnGenerateNamingTokenNamespaceRow

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SNamingTokensPanel.h, строка 45 · prototype

```
TSharedRef<ITableRow> SNamingTokensPanel::OnGenerateNamingTokenNamespaceRow(TSharedPtr<FString> InNamespace,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0861.md#sym-860703)

Комментарий исходника

```
Generates a row displaying a namespace, and a checkbox to add/remove it from the active production settings DenyList
```

<a id="sym-860719"></a>

## SNamingTokensPanel::OnNamespaceSelectionChanged

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SNamingTokensPanel.h, строка 48 · prototype

```
void SNamingTokensPanel::OnNamespaceSelectionChanged(TSharedPtr<FString> SelectedNamespace,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0861.md#sym-860699)

Комментарий исходника

```
Callback when the selection in the namespace list view changes, which updates the custom token list view to display the tokens in the selected namespace
```

<a id="sym-860720"></a>

## SNamingTokensPanel::OnNamespaceChecked

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SNamingTokensPanel.h, строка 51 · prototype

```
void SNamingTokensPanel::OnNamespaceChecked(ECheckBoxState CheckBoxState,TSharedPtr<FString> Namespace)
```

[Разбор связанной реализации](symbols-0861.md#sym-860705)

Комментарий исходника

```
Adds / Removes the associated namespace from the active production settings DenyList
```

<a id="sym-860721"></a>

## SNamingTokensPanel::GetNamespaceCheckBoxState

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SNamingTokensPanel.h, строка 54 · prototype

```
ECheckBoxState SNamingTokensPanel::GetNamespaceCheckBoxState(TSharedPtr<FString> Namespace) const
```

[Разбор связанной реализации](symbols-0861.md#sym-860706)

Комментарий исходника

```
Indicates whether the associated namespace is in the active production settings DenyList
```

<a id="sym-860722"></a>

## SNamingTokensPanel::HandleGlobalTokenListSort

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SNamingTokensPanel.h, строка 57 · prototype

```
void SNamingTokensPanel::HandleGlobalTokenListSort(EColumnSortPriority::Type,const FName & ColumnId,EColumnSortMode::Type SortMode)
```

[Разбор связанной реализации](symbols-0861.md#sym-860707)

Комментарий исходника

```
Handles sorting of the items in each list view  in this panel
```

<a id="sym-860723"></a>

## SNamingTokensPanel::HandleNamespaceListSort

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SNamingTokensPanel.h, строка 58 · prototype

```
void SNamingTokensPanel::HandleNamespaceListSort(EColumnSortPriority::Type,const FName & ColumnId,EColumnSortMode::Type SortMode)
```

[Разбор связанной реализации](symbols-0861.md#sym-860708)

<a id="sym-860724"></a>

## SNamingTokensPanel::HandleCustomTokenListSort

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SNamingTokensPanel.h, строка 59 · prototype

```
void SNamingTokensPanel::HandleCustomTokenListSort(EColumnSortPriority::Type,const FName & ColumnId,EColumnSortMode::Type SortMode)
```

[Разбор связанной реализации](symbols-0861.md#sym-860709)

<a id="sym-860725"></a>

## SProductionListPanel::Construct

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SProductionListPanel.cpp, строка 24 · function

```
void SProductionListPanel::Construct(const FArguments & InArgs)
```

AST · строки 24–159

```
27 Объявляет — UProductionSettings* ProductionSettings = GetMutableDefault<UProductionSettings>();
28 Записывает в ProductionListChangedHandle значение ProductionSettings->OnProductionListChanged().AddSP(this, &SProductionListPanel::UpdateProductionList)
31 Вызывает UpdateProductionList()
33 Объявляет — auto OnCreateNewProductionClicked = [this]() -> FReply { UProductionSettings* ProductionSettings = GetMutableDefault<UProductionSettings>(); ProductionSettings->AddProduction(); const TArray<FCinematicProduction> Productions = ProductionSettings->GetProductions(); MostRecentProductionID = Productions.Last().ProductionID; return FReply::Handled(); };
43 Операция — ChildSlot [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("Brushes.Panel")) .Padding(16.0f) [ SNew(SVerticalBox) // Title + SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 0.0f, 0.0f, 4.0f) [ SNew(STextBlock) .Text(LOCTEXT("ProductionsTitle", "User Setup")) .Font(FCineAssemblyToolsStyle::Get().GetFontStyle("ProductionWizard.TitleFont")) ] // Heading + SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 0.0f, 0.0f, 4.0f) [ SNew(STextBlock) .Text(LOCTEXT("ProductionsHeading", "Productions")) .Font(FCineAssemblyToolsStyle::Get().GetFontStyle("ProductionWizard.HeadingFont")) ] // Info Text + SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 0.0f, 0.0f, 16.0f) [ SNew(STextBlock) .Text(LOCTEXT("ProductionsInfoText", "You can use this Unreal project for multiple shows, and assign different settings for each show.\n" "Create a production here for each show, then choose one to be the active production.")) ] // Create / Import Buttons + SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 0.0f, 0.0f, 4.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(SButton) .ContentPadding(FMargin(2.0f)) .OnClicked_Lambda(OnCreateNewProductionClicked) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(0.0f, 0.0f, 4.0f, 0.0f) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.Plus")) .ColorAndOpacity(FStyleColors::AccentGreen) ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(STextBlock).Text(LOCTEXT("CreateNewProductionButton", "Create a New Production")) ] ] ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(SButton) .ContentPadding(FMargin(2.0f)) .OnClicked(this, &SProductionListPanel::ImportProduction) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(0.0f, 0.0f, 4.0f, 0.0f) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.Import")) ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(STextBlock) .Text(LOCTEXT("ImportProductionButton", "Import Production")) ] ] ] ] // Production List View + SVerticalBox::Slot() .FillHeight(1.0f) [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("Brushes.Recessed")) .Padding(8.0f) [ SAssignNew(ProductionListView, SListView<TSharedPtr<FCinematicProduction>>) .ListItemsSource(&ProductionList) .SelectionMode(ESelectionMode::None) .OnGenerateRow(this, &SProductionListPanel::OnGenerateProductionRow) .OnItemsRebuilt(this, &SProductionListPanel::OnProductionListItemsRebuilt) ] ] ] ]
```

<a id="sym-860726"></a>

## SProductionListPanel::Construct::__anone78a62740102

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SProductionListPanel.cpp, строка 34 · function

```
FReply SProductionListPanel::Construct::__anone78a62740102()
```

Лямбда AST · строки 34–41

```
33 Захват лямбды — [this]
35 Объявляет — UProductionSettings* ProductionSettings = GetMutableDefault<UProductionSettings>();
36 Вызывает ProductionSettings->AddProduction()
38 Объявляет — const TArray<FCinematicProduction> Productions = ProductionSettings->GetProductions();
39 Записывает в MostRecentProductionID значение Productions.Last().ProductionID
40 Возвращает FReply::Handled()
```

<a id="sym-860727"></a>

## SProductionListPanel::~SProductionListPanel

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SProductionListPanel.cpp, строка 161 · function

```
SProductionListPanel::~SProductionListPanel()
```

AST · строки 161–165

```
163 Объявляет — UProductionSettings* ProductionSettings = GetMutableDefault<UProductionSettings>();
164 Вызывает ProductionSettings->OnProductionListChanged().Remove(ProductionListChangedHandle)
```

<a id="sym-860728"></a>

## SProductionListPanel::UpdateProductionList

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SProductionListPanel.cpp, строка 167 · function

```
void SProductionListPanel::UpdateProductionList()
```

AST · строки 167–182

```
169 Вызывает ProductionList.Empty()
171 Объявляет — const UProductionSettings* const ProductionSettings = GetDefault<UProductionSettings>();
172 Объявляет — const TArray<FCinematicProduction> Productions = ProductionSettings->GetProductions();
173 Перебор — for (const FCinematicProduction& Production : Productions)
175   Вызывает ProductionList.Add(MakeShared<FCinematicProduction>(Production))
178 Если (ProductionListView)
180   Вызывает ProductionListView->RequestListRefresh()
```

<a id="sym-860729"></a>

## SProductionListPanel::OnProductionListItemsRebuilt

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SProductionListPanel.cpp, строка 184 · function

```
void SProductionListPanel::OnProductionListItemsRebuilt()
```

AST · строки 184–192

```
186 Если (ProductionListButtonToRename)
188   Вызывает ProductionListButtonToRename->EnterEditMode()
189   Вызывает ProductionListButtonToRename.Reset()
190   Вызывает MostRecentProductionID.Invalidate()
```

<a id="sym-860730"></a>

## SProductionListPanel::OnGenerateProductionRow

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SProductionListPanel.cpp, строка 194 · function

```
TSharedRef<ITableRow> SProductionListPanel::OnGenerateProductionRow(TSharedPtr<FCinematicProduction> InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 194–252

```
196 Объявляет — auto OnDeleteProduction = [](FGuid ProductionID) -> FReply { UProductionSettings* ProductionSettings = GetMutableDefault<UProductionSettings>(); ProductionSettings->DeleteProduction(ProductionID); return FReply::Handled(); };
203 Объявляет — TSharedRef<SProductionListButton> ListButton = SNew(SProductionListButton) .ProductionID(InItem->ProductionID);
209 Если (InItem->ProductionID.IsValid() && InItem->ProductionID == MostRecentProductionID)
211   Записывает в ProductionListButtonToRename значение ListButton
214 Возвращает SNew(STableRow<TSharedPtr<FName>>, OwnerTable) .ShowSelection(true) .Content() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.0f) [ ListButton ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SButton) .OnClicked(this, &SProductionListPanel::ExportProduction, InItem) .ButtonStyle(FCineAssemblyToolsStyle::Get(), "ProductionWizard.RecessedButton") .ToolTipText(LOCTEXT("ExportProductionButtonToolTip", "Export Production")) [ SNew(SImage).Image(FCineAssemblyToolsStyle::Get().GetBrush("Icons.Export")) ] ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SButton) .ButtonStyle(FCineAssemblyToolsStyle::Get(), "ProductionWizard.RecessedButton") .OnClicked_Lambda(OnDeleteProduction, InItem->ProductionID) .ToolTipText(LOCTEXT("DeleteProductionButtonToolTip", "Delete Production")) [ SNew(SImage).Image(FAppStyle::Get().GetBrush("Icons.Delete")) ] ] ]
```

<a id="sym-860731"></a>

## SProductionListPanel::OnGenerateProductionRow::__anone78a62740202

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SProductionListPanel.cpp, строка 197 · function

```
FReply SProductionListPanel::OnGenerateProductionRow::__anone78a62740202(FGuid ProductionID)
```

Лямбда AST · строки 197–201

```
196 Захват лямбды — []
198 Объявляет — UProductionSettings* ProductionSettings = GetMutableDefault<UProductionSettings>();
199 Вызывает ProductionSettings->DeleteProduction(ProductionID)
200 Возвращает FReply::Handled()
```

<a id="sym-860732"></a>

## SProductionListPanel::ImportProduction

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SProductionListPanel.cpp, строка 254 · function

```
FReply SProductionListPanel::ImportProduction()
```

AST · строки 254–332

```
257 Объявляет — IDesktopPlatform* DesktopPlatform = FDesktopPlatformModule::Get();
258 Объявляет — const void* ParentWindowHandle = FSlateApplication::Get().FindBestParentWindowHandleForDialogs(nullptr);
259 Объявляет — const FString Title = TEXT("Import Production Settings");
260 Объявляет — const FString DefaultPath = FPaths::ProjectSavedDir();
261 Объявляет — const FString DefaultFile = TEXT("");
262 Объявляет — const FString FileTypes = TEXT("json|*.json");
263 Объявляет — const uint32 FileFlags = 0;
265 Объявляет — TArray<FString> OpenFileNames;
266 Объявляет — const bool bFileSelected = DesktopPlatform->OpenFileDialog(ParentWindowHandle, Title, DefaultPath, DefaultFile, FileTypes, FileFlags, OpenFileNames);
268 Если (!bFileSelected || OpenFileNames.Num() != 1)
270   Возвращает FReply::Handled()
273 Объявляет — const FString JsonFileName = OpenFileNames[0];
275 Если (TUniquePtr<FArchive> FileReader = TUniquePtr<FArchive>(IFileManager::Get().CreateFileReader(*JsonFileName)))
277   Объявляет — TSharedRef<TJsonReader<>> JsonReader = TJsonReaderFactory<>::Create(FileReader.Get());
279   Объявляет — TSharedPtr<FJsonObject> JsonObject = MakeShared<FJsonObject>();
280   Если (FJsonSerializer::Deserialize(JsonReader, JsonObject))
282     Объявляет — TSharedPtr<FCinematicProduction> ImportedProduction = MakeShared<FCinematicProduction>();
286     Объявляет — constexpr int64 CheckFlags = 0;
287     Объявляет — constexpr int64 SkipFlags = CPF_Deprecated | CPF_Transient;
288     Объявляет — constexpr bool bStrictMode = true;
289     Объявляет — FText ErrorReason;
290     Объявляет — const bool bSuccessfulImport = FJsonObjectConverter::JsonObjectToUStruct<FCinematicProduction>(JsonObject.ToSharedRef(), ImportedProduction.Get(), CheckFlags, SkipFlags, bStrictMode, &ErrorReason);
292     Если (bSuccessfulImport)
294       Объявляет — UProductionSettings* ProductionSettings = GetMutableDefault<UProductionSettings>();
295       Записывает в ImportedProduction->ProductionID значение FGuid::NewGuid()
298       Объявляет — const TArray<FCinematicProduction> Productions = ProductionSettings->GetProductions();
299       Объявляет — const bool bProductionNameAlreadyExists = Algo::ContainsBy(Productions, ImportedProduction->ProductionName, &FCinematicProduction::ProductionName);
301       Объявляет — bool bShouldAddProduction = true;
302       Если (bProductionNameAlreadyExists)
304         Объявляет — const FText DialogMessage = FText::Format(LOCTEXT("ProductionNameAlreadyExistsMessage", "A Production named {0} already exists. Do you still want to import this production?"), FText::FromString(ImportedProduction->ProductionName));
305         Объявляет — const EAppReturnType::Type Response = FMessageDialog::Open(EAppMsgType::YesNo, DialogMessage);
307         Если (Response != EAppReturnType::Yes)
309           Записывает в bShouldAddProduction значение false
313       Если (bShouldAddProduction)
315         Вызывает ProductionSettings->AddProduction(*ImportedProduction)
318     Иначе
320       Объявляет — const FText ErrorMessage = FText::Format(LOCTEXT("SpecificImportErrorMessage", "The selected file failed to import.\n\n{0}"), ErrorReason);
321       Вызывает FMessageDialog::Open(EAppMsgType::Ok, ErrorMessage)
324   Иначе
326     Объявляет — const FText ErrorMessage = LOCTEXT("GenericImportErrorMessage", "The selected file failed to import.\n\nThe JSON file may be incorrectly formatted.");
327     Вызывает FMessageDialog::Open(EAppMsgType::Ok, ErrorMessage)
331 Возвращает FReply::Handled()
```

<a id="sym-860733"></a>

## SProductionListPanel::ExportProduction

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SProductionListPanel.cpp, строка 334 · function

```
FReply SProductionListPanel::ExportProduction(TSharedPtr<FCinematicProduction> InItem)
```

AST · строки 334–376

```
336 Объявляет — UProductionSettings* ProductionSettings = GetMutableDefault<UProductionSettings>();
337 Объявляет — TOptional<const FCinematicProduction> ProductionToExport = ProductionSettings->GetProduction(InItem->ProductionID);
338 Если (!ProductionToExport.IsSet())
340   Возвращает FReply::Handled()
344 Если (const TSharedPtr<FJsonObject>& JsonObject = FJsonObjectConverter::UStructToJsonObject<FCinematicProduction>(ProductionToExport.GetValue()))
347   Объявляет — IDesktopPlatform* DesktopPlatform = FDesktopPlatformModule::Get();
348   Объявляет — const void* ParentWindowHandle = FSlateApplication::Get().FindBestParentWindowHandleForDialogs(nullptr);
349   Объявляет — const FString Title = TEXT("Export Production Settings");
350   Объявляет — const FString DefaultPath = FPaths::ProjectSavedDir();
351   Объявляет — const FString DefaultFile = ProductionToExport.GetValue().ProductionName + ".json";
352   Объявляет — const FString FileTypes = TEXT("json|*.json");
353   Объявляет — const uint32 FileFlags = 0;
355   Объявляет — TArray<FString> SaveFileNames;
356   Объявляет — const bool bFileSelected = DesktopPlatform->SaveFileDialog(ParentWindowHandle, Title, DefaultPath, DefaultFile, FileTypes, FileFlags, SaveFileNames);
358   Если (!bFileSelected || SaveFileNames.Num() != 1)
360     Возвращает FReply::Handled()
363   Объявляет — const FString JsonFileName = SaveFileNames[0];
366   Если (TUniquePtr<FArchive> FileWriter = TUniquePtr<FArchive>(IFileManager::Get().CreateFileWriter(*JsonFileName)))
368     Объявляет — TSharedRef<TJsonWriter<>> JsonWriter = TJsonWriterFactory<>::Create(FileWriter.Get());
370     Вызывает FJsonSerializer::Serialize(JsonObject.ToSharedRef(), JsonWriter)
371     Вызывает FileWriter->Close()
375 Возвращает FReply::Handled()
```

<a id="sym-860734"></a>

## SProductionListButton::SProductionListButton

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SProductionListPanel.cpp, строка 378 · function

```
SProductionListButton::SProductionListButton()
```

AST · строки 378–381

```
379 Инициализирует — : ProductionID(*this)
380 Пустое тело функции.
```

<a id="sym-860735"></a>

## SProductionListButton::Construct

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SProductionListPanel.cpp, строка 383 · function

```
void SProductionListButton::Construct(const FArguments & InArgs)
```

AST · строки 383–494

```
385 Вызывает ProductionID.Assign(*this, InArgs._ProductionID)
387 Вызывает SButton::Construct(SButton::FArguments())
388 Вызывает SetButtonStyle(&FCineAssemblyToolsStyle::Get().GetWidgetStyle<FButtonStyle>("ProductionWizard.RecessedButton"))
390 Объявляет — auto OnProductionButtonClicked = [](FGuid InProductionID) -> FReply { UProductionSettings* ProductionSettings = GetMutableDefault<UProductionSettings>(); if (ProductionSettings->IsActiveProduction(InProductionID)) { ProductionSettings->SetActiveProduction(FGuid()); } else { ProductionSettings->SetActiveProduction(InProductionID); } return FReply::Handled(); };
405 Вызывает SetOnClicked(FOnClicked::CreateLambda(OnProductionButtonClicked, ProductionID.Get()))
408 Объявляет — auto GetCheckMarkColor = [this]() -> FSlateColor { const UProductionSettings* const ProductionSettings = GetDefault<UProductionSettings>(); if (ProductionSettings->IsActiveProduction(ProductionID.Get())) { return FStyleColors::AccentGreen; } else if (bIsHovered) { return FStyleColors::Foreground; } return FStyleColors::Transparent; };
423 Объявляет — auto GetProductionName = [this]() -> FText { const UProductionSettings* const ProductionSettings = GetDefault<UProductionSettings>(); TOptional<const FCinematicProduction> Production = ProductionSettings->GetProduction(ProductionID.Get()); if (Production.IsSet()) { return FText::FromString(Production.GetValue().ProductionName); } return FText::GetEmpty(); };
435 Объявляет — auto OnRenameFinished = [this](const FText& InText, ETextCommit::Type InCommitType) { UProductionSettings* ProductionSettings = GetMutableDefault<UProductionSettings>(); ProductionSettings->RenameProduction(ProductionID.Get(), InText.ToString()); };
441 Объявляет — auto OnVerifyRename = [this](const FText& InText, FText& OutErrorMessage) -> bool { const UProductionSettings* const ProductionSettings = GetDefault<UProductionSettings>(); if (InText.IsEmpty()) { OutErrorMessage = LOCTEXT("EmptyNameErrorMessage", "Please provide a name for the production"); return false; } bool bIsNameValid = true; const TArray<FCinematicProduction> Productions = ProductionSettings->GetProductions(); for (const FCinematicProduction& Production : Productions) { if (Production.ProductionID == ProductionID.Get()) { continue; } if (InText.ToString() == Production.ProductionName) { bIsNameValid = false; OutErrorMessage = LOCTEXT("ExistingNameErrorMessage", "A production already exists with this name"); } } return bIsNameValid; };
469 Операция — ChildSlot [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(0.0f, 0.0f, 8.0f, 0.0f) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.Check")) .ColorAndOpacity_Lambda(GetCheckMarkColor) ] + SHorizontalBox::Slot() .FillWidth(1.0f) [ SAssignNew(EditableTextBlock, SInlineEditableTextBlock) .Text_Lambda(GetProductionName) .OnVerifyTextChanged_Lambda(OnVerifyRename) .OnTextCommitted_Lambda(OnRenameFinished) .IsSelected_Lambda([]() { return false; }) // Disable double-select to rename .MaximumLength(UProductionSettings::ProductionNameMaxLength) ] ]
```

<a id="sym-860736"></a>

## SProductionListButton::Construct::__anone78a62740302

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SProductionListPanel.cpp, строка 391 · function

```
FReply SProductionListButton::Construct::__anone78a62740302(FGuid InProductionID)
```

Лямбда AST · строки 391–403

```
390 Захват лямбды — []
392 Объявляет — UProductionSettings* ProductionSettings = GetMutableDefault<UProductionSettings>();
393 Если (ProductionSettings->IsActiveProduction(InProductionID))
395   Вызывает ProductionSettings->SetActiveProduction(FGuid())
397 Иначе
399   Вызывает ProductionSettings->SetActiveProduction(InProductionID)
402 Возвращает FReply::Handled()
```

<a id="sym-860737"></a>

## SProductionListButton::Construct::__anone78a62740402

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SProductionListPanel.cpp, строка 409 · function

```
FSlateColor SProductionListButton::Construct::__anone78a62740402()
```

Лямбда AST · строки 409–420

```
408 Захват лямбды — [this]
410 Объявляет — const UProductionSettings* const ProductionSettings = GetDefault<UProductionSettings>();
411 Если (ProductionSettings->IsActiveProduction(ProductionID.Get()))
413   Возвращает FStyleColors::AccentGreen
415 Иначе
415   Если (bIsHovered)
417     Возвращает FStyleColors::Foreground
419 Возвращает FStyleColors::Transparent
```

<a id="sym-860738"></a>

## SProductionListButton::Construct::__anone78a62740502

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SProductionListPanel.cpp, строка 424 · function

```
FText SProductionListButton::Construct::__anone78a62740502()
```

Лямбда AST · строки 424–432

```
423 Захват лямбды — [this]
425 Объявляет — const UProductionSettings* const ProductionSettings = GetDefault<UProductionSettings>();
426 Объявляет — TOptional<const FCinematicProduction> Production = ProductionSettings->GetProduction(ProductionID.Get());
427 Если (Production.IsSet())
429   Возвращает FText::FromString(Production.GetValue().ProductionName)
431 Возвращает FText::GetEmpty()
```

<a id="sym-860739"></a>

## SProductionListButton::Construct::__anone78a62740602

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SProductionListPanel.cpp, строка 436 · function

```
SProductionListButton::Construct::__anone78a62740602(const FText& InText, ETextCommit::Type InCommitType)
```

Лямбда AST · строки 436–439

```
435 Захват лямбды — [this]
437 Объявляет — UProductionSettings* ProductionSettings = GetMutableDefault<UProductionSettings>();
438 Вызывает ProductionSettings->RenameProduction(ProductionID.Get(), InText.ToString())
```

<a id="sym-860740"></a>

## SProductionListButton::Construct::__anone78a62740702

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SProductionListPanel.cpp, строка 442 · function

```
bool SProductionListButton::Construct::__anone78a62740702(const FText& InText, FText& OutErrorMessage)
```

Лямбда AST · строки 442–467

```
441 Захват лямбды — [this]
443 Объявляет — const UProductionSettings* const ProductionSettings = GetDefault<UProductionSettings>();
445 Если (InText.IsEmpty())
447   Записывает в OutErrorMessage значение LOCTEXT("EmptyNameErrorMessage", "Please provide a name for the production")
448   Возвращает false
451 Объявляет — bool bIsNameValid = true;
452 Объявляет — const TArray<FCinematicProduction> Productions = ProductionSettings->GetProductions();
453 Перебор — for (const FCinematicProduction& Production : Productions)
455   Если (Production.ProductionID == ProductionID.Get())
457     Переходит к следующей итерации — continue;
460   Если (InText.ToString() == Production.ProductionName)
462     Записывает в bIsNameValid значение false
463     Записывает в OutErrorMessage значение LOCTEXT("ExistingNameErrorMessage", "A production already exists with this name")
466 Возвращает bIsNameValid
```

<a id="sym-860741"></a>

## SProductionListButton::Construct::__anone78a62740802

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SProductionListPanel.cpp, строка 490 · function

```
SProductionListButton::Construct::__anone78a62740802()
```

Лямбда AST · строки 490–490

```
490 Захват лямбды — []
490 Возвращает false
```

<a id="sym-860742"></a>

## SProductionListButton::EnterEditMode

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SProductionListPanel.cpp, строка 496 · function

```
void SProductionListButton::EnterEditMode()
```

Передаёт управление EditableTextBlock->EnterEditingMode без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 496–499

```
498 Вызывает EditableTextBlock->EnterEditingMode()
```

<a id="sym-860743"></a>

## SProductionListButton::OnMouseButtonDown

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SProductionListPanel.cpp, строка 501 · function

```
FReply SProductionListButton::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 501–544

```
504 Если (MouseEvent.GetEffectingButton() == EKeys::RightMouseButton)
506   Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
507   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("RenameProduction", "Rename"), LOCTEXT("RenameProductionToolTip", "Rename production"), FSlateIcon(FCineAssemblyToolsStyle::StyleName, "Icons.AssetNaming"), FUIAction(FExecuteAction::CreateSP(this, &SProductionListButton::EnterEditMode)), NAME_None, EUserInterfaceActionType::Button )
516   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("DuplicateProduction", "Duplicate"), LOCTEXT("DuplicateProductionToolTip", "Duplicate production"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Duplicate"), FUIAction(FExecuteAction::CreateLambda([this]() { UProductionSettings* ProductionSettings = GetMutableDefault<UProductionSettings>(); ProductionSettings->DuplicateProduction(ProductionID.Get()); } )), NAME_None, EUserInterfaceActionType::Button )
530   Объявляет — FWidgetPath WidgetPath = MouseEvent.GetEventPath() != nullptr ? *MouseEvent.GetEventPath() : FWidgetPath();
532   Вызывает FSlateApplication::Get().PushMenu( AsShared(), WidgetPath, MenuBuilder.MakeWidget(), MouseEvent.GetScreenSpacePosition(), FPopupTransitionEffect(FPopupTransitionEffect::ContextMenu) )
540   Возвращает FReply::Handled()
543 Возвращает SButton::OnMouseButtonDown(MyGeometry, MouseEvent)
```

<a id="sym-860744"></a>

## SProductionListButton::OnMouseButtonDown::__anone78a62740902

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SProductionListPanel.cpp, строка 521 · function

```
SProductionListButton::OnMouseButtonDown::__anone78a62740902()
```

Лямбда AST · строки 521–524

```
520 Захват лямбды — [this]
522 Объявляет — UProductionSettings* ProductionSettings = GetMutableDefault<UProductionSettings>();
523 Вызывает ProductionSettings->DuplicateProduction(ProductionID.Get())
```

<a id="sym-860745"></a>

## SProductionListButton::OnMouseEnter

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SProductionListPanel.cpp, строка 546 · function

```
void SProductionListButton::OnMouseEnter(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 546–550

```
548 Вызывает SButton::OnMouseEnter(MyGeometry, MouseEvent)
549 Записывает в bIsHovered значение true
```

<a id="sym-860746"></a>

## SProductionListButton::OnMouseLeave

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SProductionListPanel.cpp, строка 552 · function

```
void SProductionListButton::OnMouseLeave(const FPointerEvent & MouseEvent)
```

AST · строки 552–556

```
554 Вызывает SButton::OnMouseLeave(MouseEvent)
555 Записывает в bIsHovered значение false
```

<a id="sym-860747"></a>

## SProductionListButton::SProductionListButton

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SProductionListPanel.h, строка 20 · prototype

```
SProductionListButton::SProductionListButton()
```

[Разбор связанной реализации](symbols-0861.md#sym-860734)

<a id="sym-860748"></a>

## SProductionListButton::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SProductionListPanel.h, строка 22 · function

```
SProductionListButton::SLATE_BEGIN_ARGS(SProductionListButton)
```

AST · строки 22–24

```
23 Инициализирует — : _ProductionID()
24 Пустое тело функции.
```

<a id="sym-860749"></a>

## SProductionListButton::SLATE_ATTRIBUTE

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SProductionListPanel.h, строка 27 · prototype

```
SProductionListButton::SLATE_ATTRIBUTE(FGuid,ProductionID)
```

[Одноимённые определения макроса](macros.md#macro-1805)

Комментарий исходника

```
ID of the production that this button controls
```

<a id="sym-860750"></a>

## SProductionListButton::OnMouseButtonDown

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SProductionListPanel.h, строка 34 · prototype

```
FReply SProductionListButton::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0861.md#sym-860743)

Комментарий исходника

```
OnMouseButtonDown is overridden because the base class SButton ignores right-clicks
```

<a id="sym-860751"></a>

## SProductionListButton::OnMouseEnter

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SProductionListPanel.h, строка 35 · prototype

```
void SProductionListButton::OnMouseEnter(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0861.md#sym-860745)

<a id="sym-860752"></a>

## SProductionListButton::OnMouseLeave

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SProductionListPanel.h, строка 36 · prototype

```
void SProductionListButton::OnMouseLeave(const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0861.md#sym-860746)

<a id="sym-860753"></a>

## SProductionListButton::EnterEditMode

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SProductionListPanel.h, строка 39 · prototype

```
void SProductionListButton::EnterEditMode()
```

[Разбор связанной реализации](symbols-0861.md#sym-860742)

Комментарий исходника

```
Put the editable text block into edit mode
```

<a id="sym-860754"></a>

## SProductionListPanel::SProductionListPanel

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SProductionListPanel.h, строка 58 · prototype

```
SProductionListPanel::SProductionListPanel()
```

Явное объявление · строки 58–58

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-860755"></a>

## SProductionListPanel::~SProductionListPanel

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SProductionListPanel.h, строка 59 · prototype

```
SProductionListPanel::~SProductionListPanel()
```

[Разбор связанной реализации](symbols-0861.md#sym-860727)

<a id="sym-860756"></a>

## SProductionListPanel::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SProductionListPanel.h, строка 61 · function

```
SProductionListPanel::SLATE_BEGIN_ARGS(SProductionListPanel)
```

AST · строки 61–61

```
61 Пустое тело функции.
```

<a id="sym-860757"></a>

## SProductionListPanel::SLATE_END_ARGS

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SProductionListPanel.h, строка 62 · prototype

```
SProductionListPanel::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-860758"></a>

## SProductionListPanel::UpdateProductionList

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SProductionListPanel.h, строка 68 · prototype

```
void SProductionListPanel::UpdateProductionList()
```

[Разбор связанной реализации](symbols-0861.md#sym-860728)

Комментарий исходника

```
Creates the list of productions used by the production list view widget
```

<a id="sym-860759"></a>

## SProductionListPanel::OnGenerateProductionRow

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SProductionListPanel.h, строка 71 · prototype

```
TSharedRef<ITableRow> SProductionListPanel::OnGenerateProductionRow(TSharedPtr<FCinematicProduction> InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0861.md#sym-860730)

Комментарий исходника

```
Generates a row in the production list view
```

<a id="sym-860760"></a>

## SProductionListPanel::OnProductionListItemsRebuilt

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SProductionListPanel.h, строка 74 · prototype

```
void SProductionListPanel::OnProductionListItemsRebuilt()
```

[Разбор связанной реализации](symbols-0861.md#sym-860729)

Комментарий исходника

```
Callback when the production list view is finished regenerating its rows
```

<a id="sym-860761"></a>

## SProductionListPanel::ExportProduction

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SProductionListPanel.h, строка 77 · prototype

```
FReply SProductionListPanel::ExportProduction(TSharedPtr<FCinematicProduction> InItem)
```

[Разбор связанной реализации](symbols-0861.md#sym-860733)

Комментарий исходника

```
Exports the input production to a .json file on disk containing all of its production settings
```

<a id="sym-860762"></a>

## SProductionListPanel::ImportProduction

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SProductionListPanel.h, строка 80 · prototype

```
FReply SProductionListPanel::ImportProduction()
```

[Разбор связанной реализации](symbols-0861.md#sym-860732)

Комментарий исходника

```
Imports a production setting .json file from disk and adds it to the Production Project Settings list of productions
```

<a id="sym-860763"></a>

## SProductionWizard::Construct

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SProductionWizard.cpp, строка 22 · function

```
void SProductionWizard::Construct(const FArguments & InArgs)
```

AST · строки 22–65

```
24 Операция — ChildSlot [ SNew(SBorder) .Padding(0.f) .BorderImage(FCineAssemblyToolsStyle::Get().GetBrush("ProductionWizard.PanelBackground")) [ SNew(SVerticalBox) + SVerticalBox::Slot() [ SNew(SSplitter) .Orientation(Orient_Horizontal) .PhysicalSplitterHandleSize(2.0f) + SSplitter::Slot() .Value(0.25f) .MinSize(192.0f) .Expose(MenuPanelSlot) + SSplitter::Slot() .Value(0.75f) .Expose(ContentPanelSlot) ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SSeparator) .Orientation(Orient_Horizontal) .Thickness(2.0f) ] + SVerticalBox::Slot() .AutoHeight() [ MakeButtonsPanel() ] ] ]
64 Вызывает MenuPanelSlot->AttachWidget(MakeMenuPanel())
```

<a id="sym-860764"></a>

## SProductionWizard::MakeButtonsPanel

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SProductionWizard.cpp, строка 67 · function

```
TSharedRef<SWidget> SProductionWizard::MakeButtonsPanel()
```

AST · строки 67–128

```
69 Объявляет — auto IsBackButtonEnabled = [this]() { TArray<TSharedPtr<FProductionWizardMenuEntry>> SelectedUserMenuEntries = UserMenuListView->GetSelectedItems(); if (SelectedUserMenuEntries.Num() > 0) { if (UserMenuEntries.IndexOfByKey(SelectedUserMenuEntries[0]) == 0) { return false; } } return true; };
83 Объявляет — auto IsNextButtonEnabled = [this]() { TArray<TSharedPtr<FProductionWizardMenuEntry>> SelectedProductionMenuEntries = ProductionMenuListView->GetSelectedItems(); if (SelectedProductionMenuEntries.Num() > 0) { if (ProductionMenuEntries.IndexOfByKey(SelectedProductionMenuEntries[0]) == ProductionMenuEntries.Num() - 1) { return false; } } return true; };
96 Возвращает SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("Brushes.Panel")) .Padding(16.0f) .HAlign(HAlign_Right) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .MinWidth(118.0f) .MaxWidth(118.0f) .VAlign(VAlign_Center) .Padding(0.0f, 0.0f, 8.0f, 0.0f) [ SNew(SButton) .Text(LOCTEXT("BackButton", "Back")) .HAlign(HAlign_Center) .OnClicked(this, &SProductionWizard::OnBackClicked) .IsEnabled_Lambda(IsBackButtonEnabled) ] + SHorizontalBox::Slot() .MinWidth(118.0f) .MaxWidth(118.0f) .VAlign(VAlign_Center) [ SNew(SButton) .Text(LOCTEXT("NextButton", "Next")) .HAlign(HAlign_Center) .OnClicked(this, &SProductionWizard::OnNextClicked) .IsEnabled_Lambda(IsNextButtonEnabled) ] ]
```

<a id="sym-860765"></a>

## SProductionWizard::MakeButtonsPanel::__anonb76df7390102

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SProductionWizard.cpp, строка 70 · function

```
SProductionWizard::MakeButtonsPanel::__anonb76df7390102()
```

Лямбда AST · строки 70–80

```
69 Захват лямбды — [this]
71 Объявляет — TArray<TSharedPtr<FProductionWizardMenuEntry>> SelectedUserMenuEntries = UserMenuListView->GetSelectedItems();
72 Если (SelectedUserMenuEntries.Num() > 0)
74   Если (UserMenuEntries.IndexOfByKey(SelectedUserMenuEntries[0]) == 0)
76     Возвращает false
79 Возвращает true
```

<a id="sym-860766"></a>

## SProductionWizard::MakeButtonsPanel::__anonb76df7390202

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SProductionWizard.cpp, строка 84 · function

```
SProductionWizard::MakeButtonsPanel::__anonb76df7390202()
```

Лямбда AST · строки 84–94

```
83 Захват лямбды — [this]
85 Объявляет — TArray<TSharedPtr<FProductionWizardMenuEntry>> SelectedProductionMenuEntries = ProductionMenuListView->GetSelectedItems();
86 Если (SelectedProductionMenuEntries.Num() > 0)
88   Если (ProductionMenuEntries.IndexOfByKey(SelectedProductionMenuEntries[0]) == ProductionMenuEntries.Num() - 1)
90     Возвращает false
93 Возвращает true
```

<a id="sym-860767"></a>

## SProductionWizard::OnBackClicked

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SProductionWizard.cpp, строка 130 · function

```
FReply SProductionWizard::OnBackClicked()
```

AST · строки 130–158

```
133 Объявляет — TArray<TSharedPtr<FProductionWizardMenuEntry>> SelectedUserMenuEntries = UserMenuListView->GetSelectedItems();
134 Объявляет — TArray<TSharedPtr<FProductionWizardMenuEntry>> SelectedProductionMenuEntries = ProductionMenuListView->GetSelectedItems();
136 Если (SelectedUserMenuEntries.Num() > 0)
138   Объявляет — const int32 PreviousEntryIndex = UserMenuEntries.IndexOfByKey(SelectedUserMenuEntries[0]) - 1;
139   Если (PreviousEntryIndex >= 0)
141     Вызывает UserMenuListView->SetSelection(UserMenuEntries[PreviousEntryIndex])
144 Иначе
144   Если (SelectedProductionMenuEntries.Num() > 0)
146     Объявляет — const int32 PreviousEntryIndex = ProductionMenuEntries.IndexOfByKey(SelectedProductionMenuEntries[0]) - 1;
147     Если (PreviousEntryIndex >= 0)
149       Вызывает ProductionMenuListView->SetSelection(ProductionMenuEntries[PreviousEntryIndex])
151     Иначе
153       Вызывает UserMenuListView->SetSelection(UserMenuEntries.Last())
157 Возвращает FReply::Handled()
```

<a id="sym-860768"></a>

## SProductionWizard::OnNextClicked

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SProductionWizard.cpp, строка 160 · function

```
FReply SProductionWizard::OnNextClicked()
```

AST · строки 160–188

```
163 Объявляет — TArray<TSharedPtr<FProductionWizardMenuEntry>> SelectedUserMenuEntries = UserMenuListView->GetSelectedItems();
164 Объявляет — TArray<TSharedPtr<FProductionWizardMenuEntry>> SelectedProductionMenuEntries = ProductionMenuListView->GetSelectedItems();
166 Если (SelectedUserMenuEntries.Num() > 0)
168   Объявляет — const int32 NextIndex = UserMenuEntries.IndexOfByKey(SelectedUserMenuEntries[0]) + 1;
169   Если (NextIndex < UserMenuEntries.Num())
171     Вызывает UserMenuListView->SetSelection(UserMenuEntries[NextIndex])
173   Иначе
175     Вызывает ProductionMenuListView->SetSelection(ProductionMenuEntries[0])
178 Иначе
178   Если (SelectedProductionMenuEntries.Num() > 0)
180     Объявляет — const int32 NextIndex = ProductionMenuEntries.IndexOfByKey(SelectedProductionMenuEntries[0]) + 1;
181     Если (NextIndex < ProductionMenuEntries.Num())
183       Вызывает ProductionMenuListView->SetSelection(ProductionMenuEntries[NextIndex])
187 Возвращает FReply::Handled()
```

<a id="sym-860769"></a>

## SProductionWizard::MakeMenuExtensions

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SProductionWizard.cpp, строка 190 · function

```
void SProductionWizard::MakeMenuExtensions()
```

AST · строки 190–267

```
193 Объявляет — FCineAssemblyToolsEditorModule& CatEdModule = FModuleManager::Get().GetModuleChecked<FCineAssemblyToolsEditorModule>("CineAssemblyToolsEditor");
194 Объявляет — const FProductionExtensions& Extensions = CatEdModule.GetProductionExtensions();
196 Перебор — for (const TPair<FName, FProductionWizardUserSettingsExtensionParameters>& Entry : Extensions.GetProductionWizardUserSettingsExtensions())
198   Объявляет — TSharedPtr<SWidget> CustomWidget = nullptr;
200   Если (Entry.Value.MakeCustomWidget.IsBound())
202     Записывает в CustomWidget значение Entry.Value.MakeCustomWidget.Execute()
205   Если (CustomWidget == nullptr)
207     Переходит к следующей итерации — continue;
210   Объявляет — TSharedPtr<FProductionWizardMenuEntry> UserSettingsExtensionEntry = MakeShared<FProductionWizardMenuEntry>();
211   Записывает в UserSettingsExtensionEntry->Label значение Entry.Value.Label
213   Если (Entry.Value.Icon.IsSet())
215     Записывает в UserSettingsExtensionEntry->Icon значение Entry.Value.Icon.Get()
218   Записывает в UserSettingsExtensionEntry->Panel значение CustomWidget
220   Вызывает UserMenuEntries.Add(MoveTemp(UserSettingsExtensionEntry))
224 Объявляет — const TMap<const UScriptStruct*, FProductionWizardCustomizationParameters>& WizardCustomizations = Extensions.GetProductionWizardCustomizations();
226 Перебор — for (const UScriptStruct* ProductionExtensionType : Extensions.GetProductionExtensions())
228   Объявляет — TSharedPtr<FProductionWizardMenuEntry> ExtensionMenuEntry = MakeShared<FProductionWizardMenuEntry>();
229   Записывает в ExtensionMenuEntry->Label значение FText::FromName(ProductionExtensionType->GetFName())
231   Объявляет — bool bShowProductionSelection = true;
232   Объявляет — TSharedPtr<SWidget> InnerWidget = nullptr;
234   Если (const FProductionWizardCustomizationParameters* Customization = WizardCustomizations.Find(ProductionExtensionType))
237     Если (Customization->bHideInWizard)
239       Переходит к следующей итерации — continue;
242     Записывает в bShowProductionSelection значение Customization->bShowProductionSelection
244     Если (Customization->MakeCustomWidget.IsBound())
246       Записывает в InnerWidget значение Customization->MakeCustomWidget.Execute()
249     Если (Customization->Label.IsSet())
251       Записывает в ExtensionMenuEntry->Label значение Customization->Label.Get()
254     Если (Customization->Icon.IsSet())
256       Записывает в ExtensionMenuEntry->Icon значение Customization->Icon.Get()
260   Записывает в ExtensionMenuEntry->Panel значение SNew(SActiveProductionExtendedDataDetailsView) .bShowProductionSelection(bShowProductionSelection) .InnerWidget(InnerWidget) .TargetScriptStruct(ProductionExtensionType)
265   Вызывает ProductionMenuEntries.Add(MoveTemp(ExtensionMenuEntry))
```

<a id="sym-860770"></a>

## SProductionWizard::MakeMenuPanel

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SProductionWizard.cpp, строка 269 · function

```
TSharedRef<SWidget> SProductionWizard::MakeMenuPanel()
```

AST · строки 269–373

```
272 Объявляет — TSharedPtr<FProductionWizardMenuEntry> RevisionControlMenuEntry = MakeShared<FProductionWizardMenuEntry>();
273 Записывает в RevisionControlMenuEntry->Label значение LOCTEXT("RevisionControlMenuLabel", "Revision Control")
274 Записывает в RevisionControlMenuEntry->Icon значение FSlateIcon(FCineAssemblyToolsStyle::StyleName, "Icons.RevisionControl")
275 Записывает в RevisionControlMenuEntry->Panel значение SNew(SRevisionControlPanel)
278 Объявляет — TSharedPtr<FProductionWizardMenuEntry> ProductionMenuEntry = MakeShared<FProductionWizardMenuEntry>();
279 Записывает в ProductionMenuEntry->Label значение LOCTEXT("ProductionsMenuLabel", "Productions")
280 Записывает в ProductionMenuEntry->Icon значение FSlateIcon(FCineAssemblyToolsStyle::StyleName, "Icons.Productions")
281 Записывает в ProductionMenuEntry->Panel значение SNew(SProductionListPanel)
283 Вызывает UserMenuEntries.Add(MoveTemp(RevisionControlMenuEntry))
284 Вызывает UserMenuEntries.Add(MoveTemp(ProductionMenuEntry))
287 Объявляет — TSharedPtr<FProductionWizardMenuEntry> SequencerSettingsMenuEntry = MakeShared<FProductionWizardMenuEntry>();
288 Записывает в SequencerSettingsMenuEntry->Label значение LOCTEXT("SequencerSettingsMenuLabel", "Sequencer Settings")
289 Записывает в SequencerSettingsMenuEntry->Icon значение FSlateIcon(FCineAssemblyToolsStyle::StyleName, "Icons.Sequencer")
290 Записывает в SequencerSettingsMenuEntry->Panel значение SNew(SSequencerSettingsPanel)
293 Объявляет — TSharedPtr<FProductionWizardMenuEntry> NamingTokensMenuEntry = MakeShared<FProductionWizardMenuEntry>();
294 Записывает в NamingTokensMenuEntry->Label значение LOCTEXT("NamingTokensMenuLabel", "Naming Tokens")
295 Записывает в NamingTokensMenuEntry->Icon значение FSlateIcon(FCineAssemblyToolsStyle::StyleName, "Icons.NamingTokens")
296 Записывает в NamingTokensMenuEntry->Panel значение SNew(SNamingTokensPanel)
299 Объявляет — TSharedPtr<FProductionWizardMenuEntry> AssetNamingMenuEntry = MakeShared<FProductionWizardMenuEntry>();
300 Записывает в AssetNamingMenuEntry->Label значение LOCTEXT("AssetNamingMenuLabel", "Asset Naming")
301 Записывает в AssetNamingMenuEntry->Icon значение FSlateIcon(FCineAssemblyToolsStyle::StyleName, "Icons.AssetNaming")
302 Записывает в AssetNamingMenuEntry->Panel значение SNew(SAssetNamingPanel)
305 Объявляет — TSharedPtr<FProductionWizardMenuEntry> FolderHierarchyMenuEntry = MakeShared<FProductionWizardMenuEntry>();
306 Записывает в FolderHierarchyMenuEntry->Label значение LOCTEXT("FolderHierarchyMenuLabel", "Folder Hierarchy")
307 Записывает в FolderHierarchyMenuEntry->Icon значение FSlateIcon(FCineAssemblyToolsStyle::StyleName, "Icons.Folder")
308 Записывает в FolderHierarchyMenuEntry->Panel значение SNew(SFolderHierarchyPanel)
310 Вызывает ProductionMenuEntries.Add(SequencerSettingsMenuEntry)
311 Вызывает ProductionMenuEntries.Add(NamingTokensMenuEntry)
312 Вызывает ProductionMenuEntries.Add(AssetNamingMenuEntry)
313 Вызывает ProductionMenuEntries.Add(FolderHierarchyMenuEntry)
316 Вызывает MakeMenuExtensions()
319 Записывает в UserMenuListView значение SNew(SListView<TSharedPtr<FProductionWizardMenuEntry>>) .ListItemsSource(&UserMenuEntries) .SelectionMode(ESelectionMode::Single) .OnGenerateRow(this, &SProductionWizard::OnGenerateMenuRow) .OnSelectionChanged(this, &SProductionWizard::OnUserMenuSelectionChanged)
326 Записывает в ProductionMenuListView значение SNew(SListView<TSharedPtr<FProductionWizardMenuEntry>>) .ListItemsSource(&ProductionMenuEntries) .SelectionMode(ESelectionMode::Single) .OnGenerateRow(this, &SProductionWizard::OnGenerateMenuRow) .OnSelectionChanged(this, &SProductionWizard::OnProductionMenuSelectionChanged)
333 Вызывает UserMenuListView->SetSelection(UserMenuEntries[0])
334 Вызывает ContentPanelSlot->AttachWidget(UserMenuEntries[0]->Panel.ToSharedRef())
336 Возвращает SNew(SBorder) .BorderImage(FCineAssemblyToolsStyle::Get().GetBrush("ProductionWizard.RecessedBackground")) .Padding(16.0f) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 0.0f, 0.0f, 8.0f) [ SNew(STextBlock) .Text(LOCTEXT("UserSetupMenuGroup", "User Setup")) .Font(FAppStyle::Get().GetFontStyle("NormalFontBold")) ] + SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 0.0f, 0.0f, 8.0f) [ UserMenuListView.ToSharedRef() ] + SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 0.0f, 0.0f, 8.0f) [ SNew(STextBlock) .Text(LOCTEXT("ProductionSettingsMenuGroup", "Production Settings")) .Font(FAppStyle::Get().GetFontStyle("NormalFontBold")) ] + SVerticalBox::Slot() .AutoHeight() [ ProductionMenuListView.ToSharedRef() ] ]
```

<a id="sym-860771"></a>

## SProductionWizard::OnGenerateMenuRow

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SProductionWizard.cpp, строка 375 · function

```
TSharedRef<ITableRow> SProductionWizard::OnGenerateMenuRow(TSharedPtr<FProductionWizardMenuEntry> MenuEntry,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 375–397

```
377 Возвращает SNew(STableRow<TSharedPtr<FProductionWizardMenuEntry>>, OwnerTable) .ShowSelection(true) .Padding(FMargin(4.0f, 4.0f, 0.0f, 4.0f)) .Content() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(0.0f, 0.0f, 4.0f, 0.0f) [ SNew(SImage).Image(MenuEntry->Icon.GetIcon()) ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(STextBlock).Text(MenuEntry->Label) ] ]
```

<a id="sym-860772"></a>

## SProductionWizard::OnUserMenuSelectionChanged

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SProductionWizard.cpp, строка 399 · function

```
void SProductionWizard::OnUserMenuSelectionChanged(TSharedPtr<FProductionWizardMenuEntry> SelectedEntry,ESelectInfo::Type SelectInfo)
```

AST · строки 399–406

```
401 Если (SelectedEntry)
403   Вызывает ProductionMenuListView->ClearSelection()
404   Вызывает ContentPanelSlot->AttachWidget(SelectedEntry->Panel.ToSharedRef())
```

<a id="sym-860773"></a>

## SProductionWizard::OnProductionMenuSelectionChanged

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SProductionWizard.cpp, строка 408 · function

```
void SProductionWizard::OnProductionMenuSelectionChanged(TSharedPtr<FProductionWizardMenuEntry> SelectedEntry,ESelectInfo::Type SelectInfo)
```

AST · строки 408–415

```
410 Если (SelectedEntry)
412   Вызывает UserMenuListView->ClearSelection()
413   Вызывает ContentPanelSlot->AttachWidget(SelectedEntry->Panel.ToSharedRef())
```

<a id="sym-860774"></a>

## SProductionWizard::SProductionWizard

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SProductionWizard.h, строка 31 · prototype

```
SProductionWizard::SProductionWizard()
```

Явное объявление · строки 31–31

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-860775"></a>

## SProductionWizard::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SProductionWizard.h, строка 33 · function

```
SProductionWizard::SLATE_BEGIN_ARGS(SProductionWizard)
```

AST · строки 33–33

```
33 Пустое тело функции.
```

<a id="sym-860776"></a>

## SProductionWizard::SLATE_END_ARGS

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SProductionWizard.h, строка 34 · prototype

```
SProductionWizard::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-860777"></a>

## SProductionWizard::MakeMenuPanel

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SProductionWizard.h, строка 40 · prototype

```
TSharedRef<SWidget> SProductionWizard::MakeMenuPanel()
```

[Разбор связанной реализации](symbols-0861.md#sym-860770)

Комментарий исходника

```
Creates the menu on the left side of the production wizard
```

<a id="sym-860778"></a>

## SProductionWizard::MakeButtonsPanel

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SProductionWizard.h, строка 43 · prototype

```
TSharedRef<SWidget> SProductionWizard::MakeButtonsPanel()
```

[Разбор связанной реализации](symbols-0861.md#sym-860764)

Комментарий исходника

```
Creates the buttons on the bottom of the production wizard
```

<a id="sym-860779"></a>

## SProductionWizard::OnGenerateMenuRow

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SProductionWizard.h, строка 46 · prototype

```
TSharedRef<ITableRow> SProductionWizard::OnGenerateMenuRow(TSharedPtr<FProductionWizardMenuEntry> MenuEntry,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0861.md#sym-860771)

Комментарий исходника

```
Generates a row in the menu list views
```

<a id="sym-860780"></a>

## SProductionWizard::OnUserMenuSelectionChanged

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SProductionWizard.h, строка 49 · prototype

```
void SProductionWizard::OnUserMenuSelectionChanged(TSharedPtr<FProductionWizardMenuEntry> SelectedEntry,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0861.md#sym-860772)

Комментарий исходника

```
Callback when one of the user menu entries is selected, which will cause its panel to be displayed on the right side of the production wizard
```

<a id="sym-860781"></a>

## SProductionWizard::OnProductionMenuSelectionChanged

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SProductionWizard.h, строка 52 · prototype

```
void SProductionWizard::OnProductionMenuSelectionChanged(TSharedPtr<FProductionWizardMenuEntry> SelectedEntry,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0861.md#sym-860773)

Комментарий исходника

```
Callback when one of the production menu entries is selected, which will cause its panel to be displayed on the right side of the production wizard
```

<a id="sym-860782"></a>

## SProductionWizard::OnBackClicked

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SProductionWizard.h, строка 55 · prototype

```
FReply SProductionWizard::OnBackClicked()
```

[Разбор связанной реализации](symbols-0861.md#sym-860767)

Комментарий исходника

```
Cycles backwards through the available panels
```

<a id="sym-860783"></a>

## SProductionWizard::OnNextClicked

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SProductionWizard.h, строка 58 · prototype

```
FReply SProductionWizard::OnNextClicked()
```

[Разбор связанной реализации](symbols-0861.md#sym-860768)

Комментарий исходника

```
Cycles forwards through the available panels
```

<a id="sym-860784"></a>

## SProductionWizard::MakeMenuExtensions

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SProductionWizard.h, строка 61 · prototype

```
void SProductionWizard::MakeMenuExtensions()
```

[Разбор связанной реализации](symbols-0861.md#sym-860769)

Комментарий исходника

```
Adds User Settings and Production Settings extensions to the Menu Panel.
```

<a id="sym-860785"></a>

## SRevisionControlPanel::Construct

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SRevisionControlPanel.cpp, строка 16 · function

```
void SRevisionControlPanel::Construct(const FArguments & InArgs)
```

AST · строки 16–115

```
18 Объявляет — TSharedRef<SLayeredImage> SourceControlIcon = SNew(SLayeredImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(FCineAssemblyToolsStyle::Get().GetBrush("Icons.RevisionControl"));
23 Вызывает SourceControlIcon->AddLayer(TAttribute<const FSlateBrush*>::CreateStatic(&SRevisionControlPanel::GetSourceControlIconBadge))
25 Операция — ChildSlot [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("Brushes.Panel")) .Padding(16.0f) [ SNew(SVerticalBox) // Title + SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 0.0f, 0.0f, 4.0f) [ SNew(STextBlock) .Text(LOCTEXT("RevisionControlTitle", "User Setup")) .Font(FCineAssemblyToolsStyle::Get().GetFontStyle("ProductionWizard.TitleFont")) ] // Heading + SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 0.0f, 0.0f, 4.0f) [ SNew(STextBlock) .Text(LOCTEXT("RevisionControlHeading", "Revision Control")) .Font(FCineAssemblyToolsStyle::Get().GetFontStyle("ProductionWizard.HeadingFont")) ] // Info Text 1 + SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 0.0f, 0.0f, 8.0f) [ SNew(STextBlock) .Text(LOCTEXT("RevisionControlInfoText1", "Revision control helps you collaborate with your team members and back up changes to your project.")) .AutoWrapText(true) ] // Info Text 2 + SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 0.0f, 0.0f, 16.0f) [ SNew(STextBlock) .Text(LOCTEXT("RevisionControlInfoText2", "If your project is in a revision control system, use the settings here to connect the Unreal editor to your project's repository.")) .AutoWrapText(true) ] // Connect to Source Control Button + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Left) .Padding(0.0f, 0.0f, 0.0f, 0.0f) [ SNew(SButton) .ContentPadding(FMargin(2.0f)) .OnClicked_Lambda([]() -> FReply { // Opens the source control login dialog ISourceControlModule& SourceControlModule = ISourceControlModule::Get(); SourceControlModule.ShowLoginDialog(FSourceControlLoginClosed(), ELoginWindowMode::Modal, EOnLoginWindowStartup::PreserveProvider); return FReply::Handled(); }) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(0.0f, 0.0f, 4.0f, 0.0f) [ SourceControlIcon ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(STextBlock) .Text_Lambda([]() -> FText { if (ISourceControlModule::Get().IsEnabled()) { return LOCTEXT("ChangeRevisionControlSettings", "Change Revision Control Settings"); } return LOCTEXT("ConnectToRevisionControl", "Connect to Revision Control"); }) ] ] ] ] ]
```

<a id="sym-860786"></a>

## SRevisionControlPanel::Construct::__anon2cd297210102

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SRevisionControlPanel.cpp, строка 82 · function

```
FReply SRevisionControlPanel::Construct::__anon2cd297210102()
```

Лямбда AST · строки 82–87

```
81 Захват лямбды — []
84 Объявляет — ISourceControlModule& SourceControlModule = ISourceControlModule::Get();
85 Вызывает SourceControlModule.ShowLoginDialog(FSourceControlLoginClosed(), ELoginWindowMode::Modal, EOnLoginWindowStartup::PreserveProvider)
86 Возвращает FReply::Handled()
```

<a id="sym-860787"></a>

## SRevisionControlPanel::Construct::__anon2cd297210202

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SRevisionControlPanel.cpp, строка 103 · function

```
FText SRevisionControlPanel::Construct::__anon2cd297210202()
```

Лямбда AST · строки 103–109

```
102 Захват лямбды — []
104 Если (ISourceControlModule::Get().IsEnabled())
106   Возвращает LOCTEXT("ChangeRevisionControlSettings", "Change Revision Control Settings")
108 Возвращает LOCTEXT("ConnectToRevisionControl", "Connect to Revision Control")
```

<a id="sym-860788"></a>

## SRevisionControlPanel::GetSourceControlIconBadge

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SRevisionControlPanel.cpp, строка 117 · function

```
const FSlateBrush * SRevisionControlPanel::GetSourceControlIconBadge()
```

AST · строки 117–135

```
119 Объявляет — ISourceControlModule& SourceControlModule = ISourceControlModule::Get();
120 Если (SourceControlModule.IsEnabled())
122   Если (!SourceControlModule.GetProvider().IsAvailable())
124     Объявляет — static const FSlateBrush* WarningBrush = FSlateIcon(FCineAssemblyToolsStyle::StyleName, "Badges.RevisionControlWarning").GetIcon();
125     Возвращает WarningBrush
127   Иначе
129     Объявляет — static const FSlateBrush* ConnectedBrush = FSlateIcon(FCineAssemblyToolsStyle::StyleName, "Badges.RevisionControlConnected").GetIcon();
130     Возвращает ConnectedBrush
134 Возвращает nullptr
```

<a id="sym-860789"></a>

## SRevisionControlPanel::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SRevisionControlPanel.h, строка 15 · function

```
SRevisionControlPanel::SLATE_BEGIN_ARGS(SRevisionControlPanel)
```

AST · строки 15–15

```
15 Пустое тело функции.
```

<a id="sym-860790"></a>

## SRevisionControlPanel::SLATE_END_ARGS

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SRevisionControlPanel.h, строка 16 · prototype

```
SRevisionControlPanel::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-860791"></a>

## SRevisionControlPanel::GetSourceControlIconBadge

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SRevisionControlPanel.h, строка 23 · prototype

```
const FSlateBrush * SRevisionControlPanel::GetSourceControlIconBadge()
```

[Разбор связанной реализации](symbols-0861.md#sym-860788)

Комментарий исходника

```
Returns the icon badge to indicate connection status
```

<a id="sym-860792"></a>

## SSequencerSettingsPanel::Construct

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SSequencerSettingsPanel.cpp, строка 18 · function

```
void SSequencerSettingsPanel::Construct(const FArguments & InArgs)
```

AST · строки 18–207

```
20 Объявляет — UProductionSettings* ProductionSettings = GetMutableDefault<UProductionSettings>();
22 Объявляет — auto IsActiveProductionValid = []() -> bool { const UProductionSettings* const ProductionSettings = GetDefault<UProductionSettings>(); TOptional<const FCinematicProduction> ActiveProduction = ProductionSettings->GetActiveProduction(); return ActiveProduction.IsSet(); };
30 Объявляет — auto GetSubsequencePriorityText = [ProductionSettings]() -> FText { if (ProductionSettings->GetActiveSubsequencePriority() == ESubsequencePriority::TopDown) { return LOCTEXT("TopDownText", "Top Down"); } return LOCTEXT("BottomUpText", "Bottom Up"); };
40 Объявляет — FMenuBuilder SubsequencePriorityMenuBuilder(true, nullptr);
42 Вызывает SubsequencePriorityMenuBuilder.AddMenuEntry( LOCTEXT("TopDownText", "Top Down"), LOCTEXT("TopDownText", "Top Down"), FSlateIcon(), FUIAction(FExecuteAction::CreateLambda([ProductionSettings]() { ProductionSettings->SetActiveSubsequencePriority(ESubsequencePriority::TopDown); })), NAME_None, EUserInterfaceActionType::Button )
51 Вызывает SubsequencePriorityMenuBuilder.AddMenuEntry( LOCTEXT("BottomUpText", "Bottom Up"), LOCTEXT("BottomUpText", "Bottom Up"), FSlateIcon(), FUIAction(FExecuteAction::CreateLambda([ProductionSettings]() { ProductionSettings->SetActiveSubsequencePriority(ESubsequencePriority::BottomUp); })), NAME_None, EUserInterfaceActionType::Button )
61 Операция — ChildSlot [ SNew(SVerticalBox) // Active Production Selector + SVerticalBox::Slot() .AutoHeight() [ SNew(SActiveProductionCombo) ] // Separator + SVerticalBox::Slot() .AutoHeight() [ SNew(SSeparator) .Orientation(Orient_Horizontal) .Thickness(2.0f) ] // Sequencer Settings Panel + SVerticalBox::Slot() .FillHeight(1.0f) [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("Brushes.Panel")) .Padding(16.0f) [ SNew(SVerticalBox) // Title + SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 0.0f, 0.0f, 4.0f) [ SNew(STextBlock) .Text(LOCTEXT("SequencerSettingsTitle", "Production Settings")) .Font(FCineAssemblyToolsStyle::Get().GetFontStyle("ProductionWizard.TitleFont")) ] // Heading + SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 0.0f, 0.0f, 4.0f) [ SNew(STextBlock) .Text(LOCTEXT("SequencerSettingsHeading", "Sequencer Settings")) .Font(FCineAssemblyToolsStyle::Get().GetFontStyle("ProductionWizard.HeadingFont")) ] // Info Text + SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 0.0f, 0.0f, 16.0f) [ SNew(STextBlock) .Text(LOCTEXT("SequencerSettingsInfoText", "Configure basic settings that apply to all Level Sequences and Cinematic Assemblies.")) ] // Frame Rate setting + SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 0.0f, 0.0f, 8.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(0.3f) .VAlign(VAlign_Center) [ SNew(STextBlock).Text(LOCTEXT("FrameRateText", "Frame Rate")) ] + SHorizontalBox::Slot() .FillWidth(0.7f) .VAlign(VAlign_Center) [ SNew(SFrameRatePicker) .HasMultipleValues(false) .Value_Lambda([ProductionSettings]() { return ProductionSettings->GetActiveDisplayRate(); }) .OnValueChanged_Lambda([ProductionSettings](FFrameRate NewFrameRate) { ProductionSettings->SetActiveDisplayRate(NewFrameRate); }) .IsEnabled_Lambda(IsActiveProductionValid) ] ] // Start Frame setting + SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 0.0f, 0.0f, 8.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(0.3f) .VAlign(VAlign_Center) [ SNew(STextBlock).Text(LOCTEXT("SequencerStartFrameText", "Sequencer Start Frame")) ] + SHorizontalBox::Slot() .FillWidth(0.7f) .VAlign(VAlign_Center) [ SNew(SNumericEntryBox<int32>) .AllowSpin(false) .Value_Lambda([ProductionSettings]() { return ProductionSettings->GetActiveStartFrame(); }) .OnValueCommitted_Lambda([ProductionSettings](int32 NewValue, ETextCommit::Type CommitType) { ProductionSettings->SetActiveStartFrame(NewValue); }) .IsEnabled_Lambda(IsActiveProductionValid) ] ] // Subsequence Priority setting + SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 0.0f, 0.0f, 8.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(0.3f) .VAlign(VAlign_Center) [ SNew(STextBlock).Text(LOCTEXT("SubsequencePriorityText", "Subsequence Priority")) ] + SHorizontalBox::Slot() .FillWidth(0.7f) .VAlign(VAlign_Center) [ SNew(SComboButton) .IsEnabled_Lambda(IsActiveProductionValid) .MenuContent() [ SubsequencePriorityMenuBuilder.MakeWidget() ] .ButtonContent() [ SNew(STextBlock) .Text_Lambda(GetSubsequencePriorityText) .Font(FAppStyle::Get().GetFontStyle("Normal")) ] ] ] ] ] ]
```

<a id="sym-860793"></a>

## SSequencerSettingsPanel::Construct::__anonf4fb8ecd0102

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SSequencerSettingsPanel.cpp, строка 23 · function

```
bool SSequencerSettingsPanel::Construct::__anonf4fb8ecd0102()
```

Лямбда AST · строки 23–27

```
22 Захват лямбды — []
24 Объявляет — const UProductionSettings* const ProductionSettings = GetDefault<UProductionSettings>();
25 Объявляет — TOptional<const FCinematicProduction> ActiveProduction = ProductionSettings->GetActiveProduction();
26 Возвращает ActiveProduction.IsSet()
```

<a id="sym-860794"></a>

## SSequencerSettingsPanel::Construct::__anonf4fb8ecd0202

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SSequencerSettingsPanel.cpp, строка 31 · function

```
FText SSequencerSettingsPanel::Construct::__anonf4fb8ecd0202()
```

Лямбда AST · строки 31–37

```
30 Захват лямбды — [ProductionSettings]
32 Если (ProductionSettings->GetActiveSubsequencePriority() == ESubsequencePriority::TopDown)
34   Возвращает LOCTEXT("TopDownText", "Top Down")
36 Возвращает LOCTEXT("BottomUpText", "Bottom Up")
```

<a id="sym-860795"></a>

## SSequencerSettingsPanel::Construct::__anonf4fb8ecd0302

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SSequencerSettingsPanel.cpp, строка 46 · function

```
SSequencerSettingsPanel::Construct::__anonf4fb8ecd0302()
```

Лямбда AST · строки 46–46

```
46 Захват лямбды — [ProductionSettings]
46 Вызывает ProductionSettings->SetActiveSubsequencePriority(ESubsequencePriority::TopDown)
```

<a id="sym-860796"></a>

## SSequencerSettingsPanel::Construct::__anonf4fb8ecd0402

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SSequencerSettingsPanel.cpp, строка 55 · function

```
SSequencerSettingsPanel::Construct::__anonf4fb8ecd0402()
```

Лямбда AST · строки 55–55

```
55 Захват лямбды — [ProductionSettings]
55 Вызывает ProductionSettings->SetActiveSubsequencePriority(ESubsequencePriority::BottomUp)
```

<a id="sym-860797"></a>

## SSequencerSettingsPanel::Construct::__anonf4fb8ecd0502

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SSequencerSettingsPanel.cpp, строка 140 · function

```
SSequencerSettingsPanel::Construct::__anonf4fb8ecd0502()
```

Лямбда AST · строки 140–140

```
140 Захват лямбды — [ProductionSettings]
140 Возвращает ProductionSettings->GetActiveDisplayRate()
```

<a id="sym-860798"></a>

## SSequencerSettingsPanel::Construct::__anonf4fb8ecd0602

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SSequencerSettingsPanel.cpp, строка 141 · function

```
SSequencerSettingsPanel::Construct::__anonf4fb8ecd0602(FFrameRate NewFrameRate)
```

Лямбда AST · строки 141–141

```
141 Захват лямбды — [ProductionSettings]
141 Вызывает ProductionSettings->SetActiveDisplayRate(NewFrameRate)
```

<a id="sym-860799"></a>

## SSequencerSettingsPanel::Construct::__anonf4fb8ecd0702

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SSequencerSettingsPanel.cpp, строка 166 · function

```
SSequencerSettingsPanel::Construct::__anonf4fb8ecd0702()
```

Лямбда AST · строки 166–166

```
166 Захват лямбды — [ProductionSettings]
166 Возвращает ProductionSettings->GetActiveStartFrame()
```

<a id="sym-860800"></a>

## SSequencerSettingsPanel::Construct::__anonf4fb8ecd0802

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SSequencerSettingsPanel.cpp, строка 167 · function

```
SSequencerSettingsPanel::Construct::__anonf4fb8ecd0802(int32 NewValue, ETextCommit::Type CommitType)
```

Лямбда AST · строки 167–167

```
167 Захват лямбды — [ProductionSettings]
167 Вызывает ProductionSettings->SetActiveStartFrame(NewValue)
```

<a id="sym-860801"></a>

## SSequencerSettingsPanel::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SSequencerSettingsPanel.h, строка 15 · function

```
SSequencerSettingsPanel::SLATE_BEGIN_ARGS(SSequencerSettingsPanel)
```

AST · строки 15–15

```
15 Пустое тело функции.
```

<a id="sym-860802"></a>

## SSequencerSettingsPanel::SLATE_END_ARGS

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Private/UI/SSequencerSettingsPanel.h, строка 16 · prototype

```
SSequencerSettingsPanel::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-860803"></a>

## UCineAssemblyEditorFunctionLibrary::OpenAssembly

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Public/CineAssemblyEditorFunctionLibrary.h, строка 51 · prototype

```
UE_API void UCineAssemblyEditorFunctionLibrary::OpenAssembly(UCineAssembly * CineAssembly,bool bOpenAssociatedLevel=true,FCineAssemblyLevelSaveOptions SaveOptions=FCineAssemblyLevelSaveOptions ())
```

[Разбор связанной реализации](symbols-0860.md#sym-859469)

Комментарий исходника

```
Opens a CineAssembly in Sequencer, and optionally opens its associated Level
```

<a id="sym-860804"></a>

## UCineAssemblyEditorFunctionLibrary::OpenAssociatedLevel

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Public/CineAssemblyEditorFunctionLibrary.h, строка 58 · prototype

```
UE_API bool UCineAssemblyEditorFunctionLibrary::OpenAssociatedLevel(UCineAssembly * CineAssembly,FCineAssemblyLevelSaveOptions SaveOptions=FCineAssemblyLevelSaveOptions ())
```

[Разбор связанной реализации](symbols-0860.md#sym-859470)

Комментарий исходника

```
Opens the Level associated with the input CineAssembly (if it has one).
Returns false only if the input assembly was invalid, or if its associated level was valid but could not be opened.
```

<a id="sym-860805"></a>

## UCineAssemblyEditorFunctionLibrary::CreateAssembly

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Public/CineAssemblyEditorFunctionLibrary.h, строка 74 · prototype

```
UE_API UCineAssembly * UCineAssemblyEditorFunctionLibrary::CreateAssembly(UCineAssemblySchema * Schema,TSoftObjectPtr<UWorld> Level,TSoftObjectPtr<UCineAssembly> ParentAssembly,const TMap<FString,FString> & Metadata,const FString & Path,const FString & NameOverride=FString ())
```

[Разбор связанной реализации](symbols-0860.md#sym-859471)

Комментарий исходника

```
Create a new CineAssembly asset using the input Schema, Level, and Metadata.
It is important that any metadata required for resolving asset naming tokens is provided to this function so that the Assembly and SubAssemblies are all named correctly.

@param Schema             The schema to initialize the new assembly from
@param Level              Optional Level to associate with the new assembly
@param ParentAssembly     Optional parent assembly reference
@param Metadata           Optional metadata overrides to apply to the assembly (key/value string pairs)
@param Path               The content browser path where the assembly should be created
@param NameOverride       Optional name for the assembly. If empty, the default name defined by the schema is used.

@return The newly created assembly, or nullptr if creation failed
```

<a id="sym-860806"></a>

## UCineAssemblyEditorFunctionLibrary::CreateAssemblyToConfigure

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Public/CineAssemblyEditorFunctionLibrary.h, строка 90 · prototype

```
UE_API UCineAssembly * UCineAssemblyEditorFunctionLibrary::CreateAssemblyToConfigure(UCineAssemblySchema * Schema,TSoftObjectPtr<UWorld> Level,TSoftObjectPtr<UCineAssembly> ParentAssembly,const TMap<FString,FString> & Metadata)
```

[Разбор связанной реализации](symbols-0860.md#sym-859472)

Комментарий исходника

```
Creates an in-memory (transient) CineAssembly object, with defaults configured from the input Schema, ready for further configuration.
SubAssembly objects (as specified by the Schema) are also created in-memory and can be obtained by calling GetSubAssemblies().
Once configuration is complete, call FinalizeConfiguredAssembly() to persist the Assembly (and SubAssemblies) as a real asset.
Other persist APIs (duplicate/rename/save) on the transient CineAssembly are not supported.

@param Schema             The schema to initialize the new assembly from
@param Level              Optional Level to associate with the new assembly
@param ParentAssembly     Optional parent assembly reference
@param Metadata           Optional metadata overrides to apply to the assembly (key/value string pairs)

@return The transient assembly, or nullptr if creation failed
```

<a id="sym-860807"></a>

## UCineAssemblyEditorFunctionLibrary::FinalizeConfiguredAssembly

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Public/CineAssemblyEditorFunctionLibrary.h, строка 102 · prototype

```
UE_API UCineAssembly * UCineAssemblyEditorFunctionLibrary::FinalizeConfiguredAssembly(UCineAssembly * ConfiguredAssembly,const FString & Path,const FString & NameOverride=FString ())
```

[Разбор связанной реализации](symbols-0860.md#sym-859473)

Комментарий исходника

```
Persists an in-memory, pre-configured CineAssembly object (typically returned by CreateAssemblyToConfigure()) to the specified path.

@param ConfiguredAssembly     The transient CineAssembly object to persist
@param Path                   The content browser path where the assembly should be created
@param NameOverride           Optional name for the assembly. If empty, the configured name (tokens resolved) is used.

@return The persisted CineAssembly asset, or nullptr if the operation failed.
```

<a id="sym-860808"></a>

## UCineAssemblyEditorFunctionLibrary::DuplicateAssembly

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Public/CineAssemblyEditorFunctionLibrary.h, строка 118 · prototype

```
UE_API UCineAssembly * UCineAssemblyEditorFunctionLibrary::DuplicateAssembly(UCineAssembly * SourceAssembly,const FString & DuplicatePath,const TMap<FString,FString> & Metadata,bool bDuplicateSubsequences=true,bool bDuplicateAssociatedAssets=true,const FString & NameOverride=FString (),EDuplicateExternalAssetPreference ExternalAssetPreference=EDuplicateExternalAssetPreference::DuplicateIntoAssemblyFolder)
```

[Разбор связанной реализации](symbols-0860.md#sym-859474)

Комментарий исходника

```
Duplicates a CineAssembly asset at the specified path.

@param SourceAssembly                   The assembly to duplicate
@param DuplicatePath                    The content browser path where the duplicate should be created
@param Metadata                         Optional metadata overrides to apply to the assembly (key/value string pairs)
@param bDuplicateSubsequences           If true, recursively duplicate all descendant subsequences. If false, subsequences will reference the same sequences as the source Assembly.
@param bDuplicateAssociatedAssets       If true, the schema-defined associated assets are duplicated from the source assembly and its managed SubAssemblies.
@param NameOverride                     Optional name for the duplicate. If empty, the source assembly's name is used.
@param ExternalAssetPreference          Preference for handling assets (subsequences, sublevels, etc.) that live outside the source assembly's content tree

@return The duplicated assembly, or nullptr if duplication failed
```

<a id="sym-860809"></a>

## UCineAssemblyEditorFunctionLibrary::DuplicateAssemblyToConfigure

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Public/CineAssemblyEditorFunctionLibrary.h, строка 134 · prototype

```
UE_API UCineAssembly * UCineAssemblyEditorFunctionLibrary::DuplicateAssemblyToConfigure(UCineAssembly * SourceAssembly,const TMap<FString,FString> & Metadata,bool bDuplicateSubsequences=true)
```

[Разбор связанной реализации](symbols-0860.md#sym-859475)

Комментарий исходника

```
Creates an in-memory (transient) duplicate of the source CineAssembly, ready for further configuration.
If bDuplicateSubsequences is true, duplicate SubAssembly objects are also created in-memory and can be obtained by calling GetSubAssemblies().
Once configuration is complete, call FinalizeDuplicateAssembly() to persist the duplicate Assembly (and SubAssemblies) as a real asset. 
Other persist APIs (duplicate/rename/save) on the transient CineAssembly are not supported.

@param SourceAssembly            The assembly to duplicate
@param Metadata                  Optional metadata overrides to apply to the assembly (key/value string pairs)
@param bDuplicateSubsequences    If true, each managed SubAssembly (as specified by the Schema) is also duplicated in-memory. Additional subsequences can be duplicated during FinalizeDuplicateAssembly().
                                 If false, the duplicate assembly will maintain a reference to source assembly's original SubAssemblies.

@return The transient duplicate, or nullptr if duplication failed
```

<a id="sym-860810"></a>

## UCineAssemblyEditorFunctionLibrary::FinalizeDuplicateAssembly

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Public/CineAssemblyEditorFunctionLibrary.h, строка 150 · prototype

```
UE_API UCineAssembly * UCineAssemblyEditorFunctionLibrary::FinalizeDuplicateAssembly(UCineAssembly * ConfiguredDuplicateAssembly,const FString & DuplicatePath,const FString & NameOverride=FString (),bool bDuplicateSubsequences=true,bool bDuplicateAssociatedAssets=true,EDuplicateExternalAssetPreference ExternalAssetPreference=EDuplicateExternalAssetPreference::DuplicateIntoAssemblyFolder)
```

[Разбор связанной реализации](symbols-0860.md#sym-859476)

Комментарий исходника

```
Persists an in-memory, pre-configured CineAssembly duplicate (typically returned by DuplicateAssemblyToConfigure()) to the specified path,
and optionally duplicates the source assembly's unmanaged subsequences and associated assets.

@param ConfiguredDuplicateAssembly    The transient assembly to persist
@param DuplicatePath                  The content browser path where the duplicate should be created
@param NameOverride                   Optional name for the assembly. If empty, the configured name (tokens resolved) is used.
@param bDuplicateSubsequences         If true, unmanaged subsequences are duplicated using ExternalAssetPreference.
@param bDuplicateAssociatedAssets     If true, the schema-defined associated assets are duplicated from the source assembly and its managed SubAssemblies.
@param ExternalAssetPreference        Preference for handling assets (subsequences, sublevels, etc.) that live outside the source assembly's content tree

@return The now-persisted assembly, or nullptr if the input was not a transient assembly or the path was invalid
```

<a id="sym-860811"></a>

## UCineAssemblyEditorFunctionLibrary::CreateSchema

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Public/CineAssemblyEditorFunctionLibrary.h, строка 168 · prototype

```
UE_API UCineAssemblySchema * UCineAssemblyEditorFunctionLibrary::CreateSchema(const FString & SchemaName,const FString & AssetPath,const FString & DefaultAssemblyName=FString (),const FString & RelativeAssemblyPath=FString (),const FString & Description=FString (),UCineAssemblySchema * ParentSchema=nullptr,UTexture2D * ThumbnailImage=nullptr,bool bIsDataOnly=false,bool bIsHidden=false)
```

[Разбор связанной реализации](symbols-0860.md#sym-859477)

Комментарий исходника

```
Creates a new CineAssemblySchema asset at the specified path.

@param SchemaName              The name of the schema, used as the "assembly type" for assemblies made from it
@param AssetPath               The content browser path where the schema should be created
@param DefaultAssemblyName     The default name pattern for assemblies created from this schema
@param RelativeAssemblyPath    The default path (relative to the content root) where assemblies created from this schema should be placed
@param Description             A user-facing text description of the schema
@param ParentSchema            Restricts assemblies made from this schema to only allow setting the Parent Assembly to an Assembly with this Parent Schema
@param ThumbnailImage          The thumbnail image to use for this schema and assemblies built from it
@param bIsDataOnly             Mark this schema as data-only
@param bIsHidden               Hide this schema from the UI when creating new assemblies

@return The new schema, or nullptr if creation failed
```

<a id="sym-860812"></a>

## UCineAssemblyEditorFunctionLibrary::AddSubAssemblyTemplate

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Public/CineAssemblyEditorFunctionLibrary.h, строка 194 · prototype

```
UE_API UMovieSceneSubAssemblySection * UCineAssemblyEditorFunctionLibrary::AddSubAssemblyTemplate(UCineAssemblySchema * Schema,ESubAssemblyTrackType TrackType=ESubAssemblyTrackType::SubsequenceTrack,const FString & SubAssemblyName=FString (),FName Label=NAME_None,const FString & RelativePath=FString (),UObject * TemplateObject=nullptr)
```

[Разбор связанной реализации](symbols-0860.md#sym-859478)

Комментарий исходника

```
Adds a new template SubAssembly track and section to a Schema's template sequence.
When an Assembly is created from this Schema, a new sequence will be initialized from the provided template object.

@param Schema             The schema whose template sequence will be modified
@param TrackType          Whether this SubAssembly represents a Shot track or Subsequence track
@param SubAssemblyName    The name for the new SubAssembly sequence
@param Label              The semantic label for the new section. If None (default), a unique default label is auto-assigned.
@param RelativePath       The path (relative to the assembly root) where the new SubAssembly should be created
@param TemplateObject     The template object (UCineAssemblySchema, UCineAssembly, or ULevelSequence) to use when initializing the SubAssembly

@return The new SubAssemblySection, or null if creation failed
```

<a id="sym-860813"></a>

## UCineAssemblyEditorFunctionLibrary::AddSubAssemblyReference

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Public/CineAssemblyEditorFunctionLibrary.h, строка 214 · prototype

```
UE_API UMovieSceneSubAssemblySection * UCineAssemblyEditorFunctionLibrary::AddSubAssemblyReference(UCineAssemblySchema * Schema,ESubAssemblyTrackType TrackType=ESubAssemblyTrackType::SubsequenceTrack,UMovieSceneSequence * Sequence=nullptr)
```

[Разбор связанной реализации](symbols-0860.md#sym-859479)

Комментарий исходника

```
Adds a new reference SubAssembly track and section to a Schema's template sequence.
When an Assembly is created from this Schema, the section will reference the provided sequence directly.

@param Schema             The schema whose template sequence will be modified
@param TrackType          Whether this SubAssembly represents a Shot track or Subsequence track
@param Sequence           The existing sequence (UCineAssembly or ULevelSequence) to reference

@return The new SubAssemblySection, or null if creation failed
```

<a id="sym-860814"></a>

## UCineAssemblyEditorFunctionLibrary::AddAssociatedAsset

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Public/CineAssemblyEditorFunctionLibrary.h, строка 238 · prototype

```
UE_API FGuid UCineAssemblyEditorFunctionLibrary::AddAssociatedAsset(UCineAssemblySchema * Schema,TSubclassOf<UObject> AssetClass,const FString & AssetName=FString (),FName Label=NAME_None,const FString & RelativePath=FString (),UObject * TemplateAsset=nullptr)
```

[Разбор связанной реализации](symbols-0860.md#sym-859482)

Комментарий исходника

```
Adds a new Associated Asset descriptor to a Schema's template sequence.
When an Assembly is created from this Schema, the CineAssembly factory will create an asset of the specified class at the specified relative path, and include it in the Assembly's asset tree.

EXPERIMENTAL: The CinematicAssemblyTools plugin officially supports UWorld for associated assets through the CineAssemblySchema UI. Associating assets of other class types may work, but some are untested.

Note: Only asset classes are supported. Non-asset classes, such as AActor or UActorComponent, will be rejected at runtime.
Note: If AssetClass is UCineAssembly, the call is routed to AddSubAssemblyTemplate and the returned AssetID will be invalid. Consider calling AddSubAssemblyTemplate instead.

@param Schema          The schema whose template sequence will be modified
@param AssetClass      The class of asset to create alongside each assembly. Only asset classes are supported. Non-asset classes, such as AActor or UActorComponent, will be rejected at runtime.
@param AssetName       Optional template name for the asset. If empty, the factory's default asset name is used.
@param Label           Optional semantic label. If empty, a unique label is auto-assigned from the asset's display name.
@param RelativePath    Optional path, relative to the assembly root, where the asset should be created
@param TemplateAsset   Optional template asset to duplicate when the factory creates this descriptor's asset. Must match AssetClass. If null, a new asset of AssetClass is created instead.

@return The stable AssetID for the new descriptor. The AssetID will be invalid if the operation failed, or if the call was routed to AddSubAssemblyTemplate (see note above).
```

<a id="sym-860815"></a>

## UCineAssemblyEditorFunctionLibrary::RemoveAssociatedAsset

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Public/CineAssemblyEditorFunctionLibrary.h, строка 248 · prototype

```
UE_API void UCineAssemblyEditorFunctionLibrary::RemoveAssociatedAsset(UCineAssemblySchema * Schema,FGuid AssetID)
```

[Разбор связанной реализации](symbols-0860.md#sym-859484)

Комментарий исходника

```
Removes an Associated Asset descriptor from a Schema's template sequence by AssetID.
```

<a id="sym-860816"></a>

## UCineAssemblyEditorFunctionLibrary::GetSchemaAssociatedAssetDesc

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Public/CineAssemblyEditorFunctionLibrary.h, строка 252 · prototype

```
UE_API FAssemblyAssociatedAssetDesc UCineAssemblyEditorFunctionLibrary::GetSchemaAssociatedAssetDesc(UCineAssemblySchema * Schema,FGuid AssetID)
```

[Разбор связанной реализации](symbols-0860.md#sym-859486)

Комментарий исходника

```
Returns a copy of the Associated Asset descriptor with the given AssetID on the Schema's template sequence. To mutate, call one of the appropriate setter functions with the descriptor's AssetID.
```

<a id="sym-860817"></a>

## UCineAssemblyEditorFunctionLibrary::GetAssemblyAssociatedAssetDesc

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Public/CineAssemblyEditorFunctionLibrary.h, строка 256 · prototype

```
UE_API FAssemblyAssociatedAssetDesc UCineAssemblyEditorFunctionLibrary::GetAssemblyAssociatedAssetDesc(UCineAssembly * Assembly,FGuid AssetID)
```

[Разбор связанной реализации](symbols-0860.md#sym-859487)

Комментарий исходника

```
Returns a copy of the Associated Asset descriptor with the given AssetID on the Assembly. To mutate, call one of the appropriate setter functions with the descriptor's AssetID.
```

<a id="sym-860818"></a>

## UCineAssemblyEditorFunctionLibrary::GetSchemaAssociatedAssetDescs

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Public/CineAssemblyEditorFunctionLibrary.h, строка 260 · prototype

```
UE_API TArray<FAssemblyAssociatedAssetDesc> UCineAssemblyEditorFunctionLibrary::GetSchemaAssociatedAssetDescs(UCineAssemblySchema * Schema)
```

[Разбор связанной реализации](symbols-0860.md#sym-859488)

Комментарий исходника

```
Returns copies of all Associated Asset descriptors on the Schema's template sequence. To mutate one, call one of the appropriate setter functions with the descriptor's AssetID.
```

<a id="sym-860819"></a>

## UCineAssemblyEditorFunctionLibrary::GetAssemblyAssociatedAssetDescs

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Public/CineAssemblyEditorFunctionLibrary.h, строка 264 · prototype

```
UE_API TArray<FAssemblyAssociatedAssetDesc> UCineAssemblyEditorFunctionLibrary::GetAssemblyAssociatedAssetDescs(UCineAssembly * Assembly)
```

[Разбор связанной реализации](symbols-0860.md#sym-859489)

Комментарий исходника

```
Returns copies of all Associated Asset descriptors on the Assembly. To mutate one, call one of the appropriate setter functions with the descriptor's AssetID.
```

<a id="sym-860820"></a>

## UCineAssemblyEditorFunctionLibrary::SetAssociatedAssetClass

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Public/CineAssemblyEditorFunctionLibrary.h, строка 268 · prototype

```
UE_API void UCineAssemblyEditorFunctionLibrary::SetAssociatedAssetClass(UCineAssemblySchema * Schema,FGuid AssetID,TSubclassOf<UObject> NewAssetClass)
```

[Разбор связанной реализации](symbols-0860.md#sym-859490)

Комментарий исходника

```
Sets the AssetClass of the Associated Asset descriptor matching the AssetID in the Schema's template sequence. Schema-only because AssetClass is a structural property shared across all assemblies.
```

<a id="sym-860821"></a>

## UCineAssemblyEditorFunctionLibrary::SetAssociatedAssetRelativePath

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Public/CineAssemblyEditorFunctionLibrary.h, строка 272 · prototype

```
UE_API void UCineAssemblyEditorFunctionLibrary::SetAssociatedAssetRelativePath(UCineAssemblySchema * Schema,FGuid AssetID,const FString & NewRelativePath)
```

[Разбор связанной реализации](symbols-0860.md#sym-859491)

Комментарий исходника

```
Sets the RelativePath of the Associated Asset descriptor matching the AssetID in the Schema's template sequence. Schema-only because RelativePath is a structural property shared across all assemblies.
```

<a id="sym-860822"></a>

## UCineAssemblyEditorFunctionLibrary::SetAssociatedAssetTemplate

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Public/CineAssemblyEditorFunctionLibrary.h, строка 279 · prototype

```
UE_API void UCineAssemblyEditorFunctionLibrary::SetAssociatedAssetTemplate(UCineAssemblySchema * Schema,FGuid AssetID,UObject * NewTemplateAsset)
```

[Разбор связанной реализации](symbols-0860.md#sym-859492)

Комментарий исходника

```
Sets the TemplateAsset of the Associated Asset descriptor matching the AssetID in the Schema's template sequence. Schema-only because TemplateAsset is a structural property shared across all assemblies.
Note: Operation will fail if the input TemplateAsset does not match the existing AssetClass filter of the Associated Asset descriptor.
```

<a id="sym-860823"></a>

## UCineAssemblyEditorFunctionLibrary::SetSchemaAssociatedAssetName

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Public/CineAssemblyEditorFunctionLibrary.h, строка 283 · prototype

```
UE_API void UCineAssemblyEditorFunctionLibrary::SetSchemaAssociatedAssetName(UCineAssemblySchema * Schema,FGuid AssetID,const FString & NewAssetName)
```

[Разбор связанной реализации](symbols-0860.md#sym-859493)

Комментарий исходника

```
Sets the AssetName of the Associated Asset descriptor matching the AssetID in the Schema's template sequence.
```

<a id="sym-860824"></a>

## UCineAssemblyEditorFunctionLibrary::SetSchemaAssociatedAssetLabel

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Public/CineAssemblyEditorFunctionLibrary.h, строка 287 · prototype

```
UE_API void UCineAssemblyEditorFunctionLibrary::SetSchemaAssociatedAssetLabel(UCineAssemblySchema * Schema,FGuid AssetID,FName NewLabel)
```

[Разбор связанной реализации](symbols-0860.md#sym-859494)

Комментарий исходника

```
Sets the Label of the Associated Asset descriptor matching the AssetID in the Schema's template sequence.
```

<a id="sym-860825"></a>

## UCineAssemblyEditorFunctionLibrary::SetAssemblyAssociatedAssetName

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Public/CineAssemblyEditorFunctionLibrary.h, строка 294 · prototype

```
UE_API void UCineAssemblyEditorFunctionLibrary::SetAssemblyAssociatedAssetName(UCineAssembly * Assembly,FGuid AssetID,const FString & NewAssetName)
```

[Разбор связанной реализации](symbols-0860.md#sym-859495)

Комментарий исходника

```
Sets the AssetName of the Associated Asset descriptor matching the AssetID in the Assembly.
Note: Operation will fail if descriptor's asset has already been created.
```

<a id="sym-860826"></a>

## UCineAssemblyEditorFunctionLibrary::SetAssemblyAssociatedAssetLabel

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Public/CineAssemblyEditorFunctionLibrary.h, строка 298 · prototype

```
UE_API void UCineAssemblyEditorFunctionLibrary::SetAssemblyAssociatedAssetLabel(UCineAssembly * Assembly,FGuid AssetID,FName NewLabel)
```

[Разбор связанной реализации](symbols-0860.md#sym-859496)

Комментарий исходника

```
Sets the Label of the Associated Asset descriptor matching the AssetID in the Assembly.
```

<a id="sym-860827"></a>

## UCineAssemblyEditorFunctionLibrary::SetAssemblyAssociatedAssetShouldCreate

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Public/CineAssemblyEditorFunctionLibrary.h, строка 305 · prototype

```
UE_API void UCineAssemblyEditorFunctionLibrary::SetAssemblyAssociatedAssetShouldCreate(UCineAssembly * Assembly,FGuid AssetID,bool bShouldCreate)
```

[Разбор связанной реализации](symbols-0860.md#sym-859497)

Комментарий исходника

```
Sets the bShouldCreate flag of the Associated Asset descriptor matching the AssetID in the Assembly.
Note: This operation has no effect if the descriptor's asset has already been created.
```

<a id="sym-860828"></a>

## UCineAssemblyEditorFunctionLibrary::GetDefaultAssetNameForClass

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Public/CineAssemblyEditorFunctionLibrary.h, строка 308 · prototype

```
UE_API FString UCineAssemblyEditorFunctionLibrary::GetDefaultAssetNameForClass(const UClass * AssetClass)
```

[Разбор связанной реализации](symbols-0860.md#sym-859480)

Комментарий исходника

```
Get the default asset name for a new Associated Asset of the given class
```

<a id="sym-860829"></a>

## UCineAssemblyEditorFunctionLibrary::MakeDefaultAssociatedAssetLabel

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Public/CineAssemblyEditorFunctionLibrary.h, строка 311 · prototype

```
UE_API FName UCineAssemblyEditorFunctionLibrary::MakeDefaultAssociatedAssetLabel(const UCineAssemblySchema * Schema,const UClass * AssetClass)
```

[Разбор связанной реализации](symbols-0860.md#sym-859481)

Комментарий исходника

```
Get the default unique Label for a new Associated Asset of the given class on the given Schema
```

<a id="sym-860830"></a>

## UCineAssemblyEditorFunctionLibrary::EvaluateTokenString

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Public/CineAssemblyEditorFunctionLibrary.h, строка 322 · prototype

```
UE_API FNamingTokenResultData UCineAssemblyEditorFunctionLibrary::EvaluateTokenString(const FString & TokenString,UCineAssembly * Assembly)
```

[Разбор связанной реализации](symbols-0860.md#sym-859498)

Комментарий исходника

```
Evaluates a tokenized string using the input Assembly for context. Always considers tokens in the "cat" namespace.

@param TokenString    The template string containing tokens to resolve
@param Assembly       The assembly context used to evaluate tokens

@return The full FNamingTokenResultData results, including the evaluated text and per-token information
```

<a id="sym-860831"></a>

## UCineAssemblyEditorFunctionLibrary::BuildTokenContext

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Public/CineAssemblyEditorFunctionLibrary.h, строка 332 · prototype

```
UE_API UObject * UCineAssemblyEditorFunctionLibrary::BuildTokenContext(UCineAssembly * Assembly)
```

[Разбор связанной реализации](symbols-0860.md#sym-859499)

Комментарий исходника

```
Constructs a CineAssembly Naming Token context object for the input Assembly.

@param Assembly    The assembly context used to evaluate tokens

@return The new context object which can be passed to the NamingTokensEngineSubsystem's EvaluateTokenString function.
```

<a id="sym-860832"></a>

## UCineAssemblyEditorFunctionLibrary::FindAssembliesBySchema

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Public/CineAssemblyEditorFunctionLibrary.h, строка 343 · prototype

```
UE_API TArray<FAssetData> UCineAssemblyEditorFunctionLibrary::FindAssembliesBySchema(const UCineAssemblySchema * Schema)
```

[Разбор связанной реализации](symbols-0860.md#sym-859500)

Комментарий исходника

```
Returns asset data for every CineAssembly asset created from the input Schema.
If the input is null, this function returns all CineAssembly assets that have no schema set.

@param Schema    The schema to search for, or null to find assemblies with no schema

@return Asset data for every assembly whose schema matches the input
```

<a id="sym-860833"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Public/CineAssemblyEditorSubsystem.h, строка 15 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FOnCineAssemblyCreatedDynamic,UCineAssembly *,NewAssembly)
```

Явное объявление · строки 15–15

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnCineAssemblyCreatedDynamic,UCineAssembly *,NewAssembly). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-860834"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Public/CineAssemblyEditorSubsystem.h, строка 18 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FOnCineAssemblySchemaCreatedDynamic,UCineAssemblySchema *,NewSchema)
```

Явное объявление · строки 18–18

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnCineAssemblySchemaCreatedDynamic,UCineAssemblySchema *,NewSchema). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-860835"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Public/CineAssemblyEditorSubsystem.h, строка 21 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams(FOnCineAssemblyDuplicatedDynamic,UCineAssembly *,Duplicate,UCineAssembly *,Source)
```

Явное объявление · строки 21–21

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnCineAssemblyDuplicatedDynamic,UCineAssembly *,Duplicate,UCineAssembly *,Source). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:62  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name))
```

<a id="sym-860836"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Public/CineAssemblyEditorSubsystem.h, строка 24 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams(FOnCineAssemblyMetadataChangedDynamic,UCineAssembly *,Assembly,const FString &,Key)
```

Явное объявление · строки 24–24

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnCineAssemblyMetadataChangedDynamic,UCineAssembly *,Assembly,const FString &,Key). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:62  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name))
```

<a id="sym-860837"></a>

## UCineAssemblyEditorSubsystem::Initialize

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Public/CineAssemblyEditorSubsystem.h, строка 36 · prototype

```
UE_API void UCineAssemblyEditorSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

[Разбор связанной реализации](symbols-0860.md#sym-859501)

Комментарий исходника

```
~ Begin UEditorSubsystem interface
```

<a id="sym-860838"></a>

## UCineAssemblyEditorSubsystem::Deinitialize

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Public/CineAssemblyEditorSubsystem.h, строка 37 · prototype

```
UE_API void UCineAssemblyEditorSubsystem::Deinitialize()
```

[Разбор связанной реализации](symbols-0860.md#sym-859503)

<a id="sym-860839"></a>

## DECLARE_DELEGATE_RetVal

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Public/ICineAssemblyToolsEditorModule.h, строка 14 · prototype

```
DECLARE_DELEGATE_RetVal(TSharedRef<SWidget>,FGetWidget)
```

Явное объявление · строки 14–14

```
Объявляет одноадресный делегат. Аргументы объявления — (TSharedRef<SWidget>,FGetWidget). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-860840"></a>

## ICineAssemblyToolsEditorModule::Get

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Public/ICineAssemblyToolsEditorModule.h, строка 23 · function

```
ICineAssemblyToolsEditorModule & ICineAssemblyToolsEditorModule::Get()
```

Границы Ctags · строки 23–26

```
25 Возвращает FModuleManager::Get().LoadModuleChecked<ICineAssemblyToolsEditorModule>("CineAssemblyToolsEditor")
```

<a id="sym-860841"></a>

## ICineAssemblyToolsEditorModule::IsAvailable

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Public/ICineAssemblyToolsEditorModule.h, строка 29 · function

```
bool ICineAssemblyToolsEditorModule::IsAvailable()
```

AST · строки 29–32

```
31 Возвращает FModuleManager::Get().IsModuleLoaded("CineAssemblyToolsEditor")
```

<a id="sym-860842"></a>

## ICineAssemblyToolsEditorModule::~ICineAssemblyToolsEditorModule

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Public/ICineAssemblyToolsEditorModule.h, строка 35 · prototype

```
ICineAssemblyToolsEditorModule::~ICineAssemblyToolsEditorModule()
```

Явное объявление · строки 35–35

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-860843"></a>

## ICineAssemblyToolsEditorModule::RegisterProductionExtension

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Public/ICineAssemblyToolsEditorModule.h, строка 62 · prototype

```
void ICineAssemblyToolsEditorModule::RegisterProductionExtension(const UScriptStruct & DataScriptStruct)
```

Явное объявление · строки 62–62

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-860844"></a>

## ICineAssemblyToolsEditorModule::UnregisterProductionExtension

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Public/ICineAssemblyToolsEditorModule.h, строка 65 · prototype

```
void ICineAssemblyToolsEditorModule::UnregisterProductionExtension(const UScriptStruct & DataScriptStruct)
```

Явное объявление · строки 65–65

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-860845"></a>

## ICineAssemblyToolsEditorModule::RegisterProductionWizardCustomization

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Public/ICineAssemblyToolsEditorModule.h, строка 77 · prototype

```
void ICineAssemblyToolsEditorModule::RegisterProductionWizardCustomization(const UScriptStruct & ForDataScriptStruct,FGetWidget MakeCustomWidget,TAttribute<FText> Label,TAttribute<FSlateIcon> Icon,bool bShowProductionSelection,bool bHideInWizard)
```

Явное объявление · строки 77–77

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-860846"></a>

## ICineAssemblyToolsEditorModule::UnregisterProductionWizardCustomization

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Public/ICineAssemblyToolsEditorModule.h, строка 81 · prototype

```
void ICineAssemblyToolsEditorModule::UnregisterProductionWizardCustomization(const UScriptStruct & ForDataScriptStruct)
```

Явное объявление · строки 81–81

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-860847"></a>

## ICineAssemblyToolsEditorModule::RegisterProductionWizardUserSettings

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Public/ICineAssemblyToolsEditorModule.h, строка 88 · prototype

```
void ICineAssemblyToolsEditorModule::RegisterProductionWizardUserSettings(const FName Name,FGetWidget MakeCustomWidget,TAttribute<FText> Label,TAttribute<FSlateIcon> Icon)
```

Явное объявление · строки 88–88

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-860848"></a>

## ICineAssemblyToolsEditorModule::UnregisterProductionWizardUserSettings

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Public/ICineAssemblyToolsEditorModule.h, строка 92 · prototype

```
void ICineAssemblyToolsEditorModule::UnregisterProductionWizardUserSettings(const FName Name)
```

Явное объявление · строки 92–92

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-860849"></a>

## UProductionFunctionLibrary::GetProductionSettings

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Public/ProductionFunctionLibrary.h, строка 27 · prototype

```
UE_API UProductionSettings * UProductionFunctionLibrary::GetProductionSettings()
```

[Разбор связанной реализации](symbols-0860.md#sym-859744)

Комментарий исходника

```
Returns the Production Settings object
```

<a id="sym-860850"></a>

## UProductionFunctionLibrary::GetAllProductions

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Public/ProductionFunctionLibrary.h, строка 31 · prototype

```
UE_API TArray<FCinematicProduction> UProductionFunctionLibrary::GetAllProductions()
```

[Разбор связанной реализации](symbols-0860.md#sym-859745)

Комментарий исходника

```
Returns an array of all available Cinematic Productions
```

<a id="sym-860851"></a>

## UProductionFunctionLibrary::GetProduction

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Public/ProductionFunctionLibrary.h, строка 35 · prototype

```
UE_API bool UProductionFunctionLibrary::GetProduction(FGuid ProductionID,FCinematicProduction & Production)
```

[Разбор связанной реализации](symbols-0860.md#sym-859746)

Комментарий исходника

```
Get the Cinematic Production matching the input ProductionID (if it exists)
```

<a id="sym-860852"></a>

## UProductionFunctionLibrary::GetActiveProduction

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Public/ProductionFunctionLibrary.h, строка 39 · prototype

```
UE_API bool UProductionFunctionLibrary::GetActiveProduction(FCinematicProduction & Production)
```

[Разбор связанной реализации](symbols-0860.md#sym-859747)

Комментарий исходника

```
Get the active Cinematic Production (if it exists)
```

<a id="sym-860853"></a>

## UProductionFunctionLibrary::SetActiveProduction

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Public/ProductionFunctionLibrary.h, строка 46 · prototype

```
UE_API void UProductionFunctionLibrary::SetActiveProduction(FCinematicProduction Production=FCinematicProduction ())
```

[Разбор связанной реализации](symbols-0860.md#sym-859748)

Комментарий исходника

```
Sets the input Production as the current Active Production
If no input is provided, the Active Production will be set to None
```

<a id="sym-860854"></a>

## UProductionFunctionLibrary::SetActiveProductionByID

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Public/ProductionFunctionLibrary.h, строка 50 · prototype

```
UE_API void UProductionFunctionLibrary::SetActiveProductionByID(FGuid ProductionID)
```

[Разбор связанной реализации](symbols-0860.md#sym-859749)

Комментарий исходника

```
Sets the Production matching the input ProductionID as the current Active Production
```

<a id="sym-860855"></a>

## UProductionFunctionLibrary::ClearActiveProduction

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Public/ProductionFunctionLibrary.h, строка 54 · prototype

```
UE_API void UProductionFunctionLibrary::ClearActiveProduction()
```

[Разбор связанной реализации](symbols-0860.md#sym-859750)

Комментарий исходника

```
Sets the active Cinematic Production to None
```

<a id="sym-860856"></a>

## UProductionFunctionLibrary::IsActiveProduction

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Public/ProductionFunctionLibrary.h, строка 58 · prototype

```
UE_API bool UProductionFunctionLibrary::IsActiveProduction(FGuid ProductionID)
```

[Разбор связанной реализации](symbols-0860.md#sym-859751)

Комментарий исходника

```
Returns true if input ProductionID matches the ID of the current Active Production
```

<a id="sym-860857"></a>

## UProductionFunctionLibrary::AddProduction

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Public/ProductionFunctionLibrary.h, строка 62 · prototype

```
UE_API void UProductionFunctionLibrary::AddProduction(FCinematicProduction Production)
```

[Разбор связанной реализации](symbols-0860.md#sym-859752)

Комментарий исходника

```
Add the input Cinematic Production to the Production Settings' list of productions
```

<a id="sym-860858"></a>

## UProductionFunctionLibrary::DeleteProduction

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Public/ProductionFunctionLibrary.h, строка 66 · prototype

```
UE_API void UProductionFunctionLibrary::DeleteProduction(FGuid ProductionID)
```

[Разбор связанной реализации](symbols-0860.md#sym-859753)

Комментарий исходника

```
Removes the Cinematic Production matching the input ProductionID from the Production Settings' list of productions
```

<a id="sym-860859"></a>

## UProductionFunctionLibrary::RenameProduction

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Public/ProductionFunctionLibrary.h, строка 70 · prototype

```
UE_API void UProductionFunctionLibrary::RenameProduction(FGuid ProductionID,FString NewName)
```

[Разбор связанной реализации](symbols-0860.md#sym-859754)

Комментарий исходника

```
Renames the Cinematic Production matching the input ProductionID
```

<a id="sym-860860"></a>

## UProductionFunctionLibrary::GetProductionExtendedData

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Public/ProductionFunctionLibrary.h, строка 74 · prototype

```
UE_API bool UProductionFunctionLibrary::GetProductionExtendedData(FGuid ProductionID,const UScriptStruct * DataStruct,FInstancedStruct & OutData)
```

[Разбор связанной реализации](symbols-0860.md#sym-859755)

Комментарий исходника

```
Given a ProductionID and an Extended Data Struct type, returns the Extended Data object for that production if found.
```

<a id="sym-860861"></a>

## UProductionFunctionLibrary::SetProductionExtendedData

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Public/ProductionFunctionLibrary.h, строка 78 · prototype

```
UE_API bool UProductionFunctionLibrary::SetProductionExtendedData(FGuid ProductionID,const FInstancedStruct & Data)
```

[Разбор связанной реализации](symbols-0860.md#sym-859756)

Комментарий исходника

```
Given a ProductionID and an Extended Data Struct, sets the struct data on the production.
```

<a id="sym-860862"></a>

## UProductionFunctionLibrary::CreateAssembly

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Public/ProductionFunctionLibrary.h, строка 88 · prototype

```
UE_API UCineAssembly * UProductionFunctionLibrary::CreateAssembly(UCineAssemblySchema * Schema,TSoftObjectPtr<UWorld> Level,TSoftObjectPtr<UCineAssembly> ParentAssembly,const TMap<FString,FString> & Metadata,const FString & Path,const FString & Name,bool bUseDefaultNameFromSchema=true)
```

[Разбор связанной реализации](symbols-0860.md#sym-859757)

Комментарий исходника

```
Note: Prefer the CineAssembly Editor Function Library version of CreateAssembly. The Production Function Library version is kept for backwards compatibility.

Create a new CineAssembly asset using the input Schema, Level, and Metadata.
If bUseDefaultNameFromSchema is true, the default assembly name from the specified schema will be used as the new asset name.
It is important that any metadata required for resolving asset naming tokens is provided to this function so that the Assembly and SubAssemblies are all named correctly.
```

<a id="sym-860863"></a>

## DECLARE_MULTICAST_DELEGATE

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Public/ProductionSettings.h, строка 15 · prototype

```
DECLARE_MULTICAST_DELEGATE(FOnProductionListChanged)
```

Явное объявление · строки 15–15

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnProductionListChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-860864"></a>

## DECLARE_MULTICAST_DELEGATE

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Public/ProductionSettings.h, строка 16 · prototype

```
DECLARE_MULTICAST_DELEGATE(FOnActiveProductionChanged)
```

Явное объявление · строки 16–16

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnActiveProductionChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-860865"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Public/ProductionSettings.h, строка 17 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FOnProductionExtendedDataExported,const FCinematicProduction &,const UScriptStruct *)
```

Явное объявление · строки 17–17

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnProductionExtendedDataExported,const FCinematicProduction &,const UScriptStruct *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-860866"></a>

## FCinematicProduction::FCinematicProduction

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Public/ProductionSettings.h, строка 55 · prototype

```
FCinematicProduction::FCinematicProduction()
```

[Разбор связанной реализации](symbols-0860.md#sym-859758)

<a id="sym-860867"></a>

## FCinematicProduction::LoadExtendedData

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Public/ProductionSettings.h, строка 100 · prototype

```
UE_API FInstancedStruct * FCinematicProduction::LoadExtendedData(const UScriptStruct & ForStruct)
```

[Разбор связанной реализации](symbols-0860.md#sym-859759)

Комментарий исходника

```
Attempts to load Extended Data of the given type, and update the data in the production.
This function always loads the data from ExtendedDataConfig if found, regardless of it has already been loaded or not.

The given Struct type must have been registered with ICineAssemblyToolsEditorModule as a ProductionExtension.

Returns a pointer to the loaded struct or nullptr if the type is not registered with ICineAssemblyToolsEditorModule.
The returned pointer is only valid until the next allocation of ExtendedData.
```

<a id="sym-860868"></a>

## FCinematicProduction::FindOrLoadExtendedData

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Public/ProductionSettings.h, строка 128 · prototype

```
UE_API FInstancedStruct * FCinematicProduction::FindOrLoadExtendedData(const UScriptStruct & ForStruct)
```

[Разбор связанной реализации](symbols-0860.md#sym-859760)

Комментарий исходника

````
Attempts to find Extended Data of the given type, loading it if required and updating the data in the production. If the data is already loaded,
then the existing data is returned and not loaded.

The given Struct type must have been registered with ICineAssemblyToolsEditorModule as a ProductionExtension.

To modify the returned FInstancedStruct and ensure that it is correctly re-exported back into the production after modification so that it is correctly saved into
the config, use FScopedModifyProductionExtendedData.

e.g.

```
if (FInstancedStruct* Data = Production.FindOrLoadExtendedData(*FMyStruct::StaticStruct()))
{
	FScopedModifyProductionExtendedData ModifyGuard(Production, FMyStruct::StaticStruct());
	FMyStruct& MyStructRef = Data->GetMutable();

	...
	// Modify MyStructRef
	...
}
```

Returns a pointer to the loaded struct or nullptr if the type is not registered with ICineAssemblyToolsEditorModule.
The returned pointer is only valid until the next allocation of ExtendedData.
````

<a id="sym-860869"></a>

## FCinematicProduction::FindExtendedData

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Public/ProductionSettings.h, строка 136 · prototype

```
UE_API const FInstancedStruct * FCinematicProduction::FindExtendedData(const UScriptStruct & ForStruct) const
```

[Разбор связанной реализации](symbols-0860.md#sym-859761)

Комментарий исходника

```
Attempts to find existing Extended Data of the given type. If the data does not exist or has not been loaded, returns a nullptr.
Use FindOrLoadExtendedData if you are unsure if the data has already been loaded, or ensure LoadExtendedData has already been called for this struct type.

The returned pointer is null if the extended data was not found, and if found, is only valid until the next allocation of ExtendedData.
```

<a id="sym-860870"></a>

## FCinematicProduction::ExportExtendedData

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Public/ProductionSettings.h, строка 142 · prototype

```
UE_API void FCinematicProduction::ExportExtendedData(const UScriptStruct & ForData)
```

[Разбор связанной реализации](symbols-0860.md#sym-859762)

Комментарий исходника

```
Export the extended data ready to save to Config by exporting the given struct type into ExtendedDataConfig.
The ExtendedDataConfig map is not emptied as part of this process.
```

<a id="sym-860871"></a>

## FCinematicProduction::OnExtendedDataExported

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Public/ProductionSettings.h, строка 145 · function

```
FOnProductionExtendedDataExported & FCinematicProduction::OnExtendedDataExported()
```

Границы Ctags · строки 145–145

```
145 Возвращает ExtendedDataExported
```

<a id="sym-860872"></a>

## FCinematicProduction::GetExtendedDataMemberName

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Public/ProductionSettings.h, строка 148 · prototype

```
UE_API const FName FCinematicProduction::GetExtendedDataMemberName()
```

[Разбор связанной реализации](symbols-0860.md#sym-859763)

Комментарий исходника

```
Helper function to get the compile time checked member name of the ExtendedData property.
```

<a id="sym-860873"></a>

## FCinematicProduction::LoadAllExtendedData

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Public/ProductionSettings.h, строка 163 · prototype

```
void FCinematicProduction::LoadAllExtendedData()
```

[Разбор связанной реализации](symbols-0860.md#sym-859764)

Комментарий исходника

```
Loads all registered ExtendedData from config loaded data and adds any additionally registered extended data types.
Exports the data back into the ExtendedDataConfig struct once loading is complete.
```

<a id="sym-860874"></a>

## FCinematicProduction::ImportExtendedData

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Public/ProductionSettings.h, строка 166 · prototype

```
TOptional<FInstancedStruct * > FCinematicProduction::ImportExtendedData(const FString & ImportText)
```

[Разбор связанной реализации](symbols-0860.md#sym-859765)

Комментарий исходника

```
Import the text as ExtendedData. Returns the the newly created instance if import was successful.
```

<a id="sym-860875"></a>

## FCinematicProduction::ExportExtendedData

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Public/ProductionSettings.h, строка 169 · prototype

```
void FCinematicProduction::ExportExtendedData(const FInstancedStruct & InData)
```

[Разбор связанной реализации](symbols-0860.md#sym-859766)

Комментарий исходника

```
Export the InstancedStruct into ExtendedDataConfig.
```

<a id="sym-860876"></a>

## FCinematicProduction::AddUniqueExtendedData

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Public/ProductionSettings.h, строка 172 · prototype

```
FInstancedStruct & FCinematicProduction::AddUniqueExtendedData(const UScriptStruct & ScriptStruct)
```

[Разбор связанной реализации](symbols-0860.md#sym-859767)

Комментарий исходника

```
Uniquely add an instance of the given struct type, returning a reference to either the existing data or the newly created data.
```

<a id="sym-860877"></a>

## FCinematicProduction::NotifyExtendedDataExported

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Public/ProductionSettings.h, строка 175 · prototype

```
void FCinematicProduction::NotifyExtendedDataExported(const UScriptStruct * ExportedStruct)
```

[Разбор связанной реализации](symbols-0860.md#sym-859768)

Комментарий исходника

```
Broadcast the ExtendedDataExported if bBlockNotifyExtendedDataExported is false with the given exported struct type.
```

<a id="sym-860878"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Public/ProductionSettings.h, строка 195 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FOnProductionCreated,const FCinematicProduction &,Production)
```

Явное объявление · строки 195–195

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnProductionCreated,const FCinematicProduction &,Production). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-860879"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Public/ProductionSettings.h, строка 196 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FOnProductionSettingsChanged,const FCinematicProduction &,Production)
```

Явное объявление · строки 196–196

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnProductionSettingsChanged,const FCinematicProduction &,Production). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-860880"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Public/ProductionSettings.h, строка 197 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams(FOnActiveProductionSet,const FCinematicProduction &,ActiveProduction,bool,bIsValid)
```

Явное объявление · строки 197–197

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnActiveProductionSet,const FCinematicProduction &,ActiveProduction,bool,bIsValid). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:62  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name))
```

<a id="sym-860881"></a>

## UProductionSettings::UProductionSettings

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Public/ProductionSettings.h, строка 208 · prototype

```
UProductionSettings::UProductionSettings()
```

Явное объявление · строки 208–208

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-860882"></a>

## UProductionSettings::GetContainerName

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Public/ProductionSettings.h, строка 214 · prototype

```
FName UProductionSettings::GetContainerName() const
```

[Разбор связанной реализации](symbols-0860.md#sym-859769)

Комментарий исходника

```
~ Begin UDeveloperSettings overrides
```

<a id="sym-860883"></a>

## UProductionSettings::GetCategoryName

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Public/ProductionSettings.h, строка 215 · prototype

```
FName UProductionSettings::GetCategoryName() const
```

[Разбор связанной реализации](symbols-0860.md#sym-859770)

<a id="sym-860884"></a>

## UProductionSettings::GetSectionName

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Public/ProductionSettings.h, строка 216 · prototype

```
FName UProductionSettings::GetSectionName() const
```

[Разбор связанной реализации](symbols-0860.md#sym-859771)

<a id="sym-860885"></a>

## UProductionSettings::PostInitProperties

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Public/ProductionSettings.h, строка 220 · prototype

```
void UProductionSettings::PostInitProperties()
```

[Разбор связанной реализации](symbols-0860.md#sym-859772)

Комментарий исходника

```
~ Begin UObject overrides
```

<a id="sym-860886"></a>

## UProductionSettings::PostEditChangeProperty

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Public/ProductionSettings.h, строка 221 · prototype

```
void UProductionSettings::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0860.md#sym-859787)

<a id="sym-860887"></a>

## UProductionSettings::PostEditChangeChainProperty

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Public/ProductionSettings.h, строка 222 · prototype

```
void UProductionSettings::PostEditChangeChainProperty(struct FPropertyChangedChainEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0860.md#sym-859788)

<a id="sym-860888"></a>

## UProductionSettings::PostReloadConfig

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Public/ProductionSettings.h, строка 223 · prototype

```
void UProductionSettings::PostReloadConfig(FProperty * PropertyThatWasLoaded)
```

[Разбор связанной реализации](symbols-0860.md#sym-859789)

<a id="sym-860889"></a>

## UProductionSettings::PostEditUndo

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Public/ProductionSettings.h, строка 224 · prototype

```
void UProductionSettings::PostEditUndo()
```

[Разбор связанной реализации](symbols-0860.md#sym-859790)

<a id="sym-860890"></a>

## UProductionSettings::GetProductions

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Public/ProductionSettings.h, строка 231 · prototype

```
const TArray<FCinematicProduction> UProductionSettings::GetProductions() const
```

[Разбор связанной реализации](symbols-0860.md#sym-859803)

Комментарий исходника

```
Returns a copy of the production list
```

<a id="sym-860891"></a>

## UProductionSettings::GetProduction

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Public/ProductionSettings.h, строка 234 · prototype

```
TOptional<const FCinematicProduction> UProductionSettings::GetProduction(FGuid ProductionID) const
```

[Разбор связанной реализации](symbols-0860.md#sym-859804)

Комментарий исходника

```
Returns a copy of the production matching the input production ID (if it exists)
```

<a id="sym-860892"></a>

## UProductionSettings::AddProduction

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Public/ProductionSettings.h, строка 237 · prototype

```
void UProductionSettings::AddProduction()
```

[Разбор связанной реализации](symbols-0860.md#sym-859792)

Комментарий исходника

```
Adds a new empty production to the list
```

<a id="sym-860893"></a>

## UProductionSettings::AddProduction

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Public/ProductionSettings.h, строка 240 · prototype

```
void UProductionSettings::AddProduction(const FCinematicProduction & ProductionToAdd)
```

[Разбор связанной реализации](symbols-0860.md#sym-859793)

Комментарий исходника

```
Adds the input production to the list
```

<a id="sym-860894"></a>

## UProductionSettings::DuplicateProduction

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Public/ProductionSettings.h, строка 243 · prototype

```
void UProductionSettings::DuplicateProduction(FGuid ProductionID)
```

[Разбор связанной реализации](symbols-0860.md#sym-859794)

Комментарий исходника

```
Adds a duplicate of the input production to the list
```

<a id="sym-860895"></a>

## UProductionSettings::DeleteProduction

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Public/ProductionSettings.h, строка 246 · prototype

```
void UProductionSettings::DeleteProduction(FGuid ProductionID)
```

[Разбор связанной реализации](symbols-0860.md#sym-859801)

Комментарий исходника

```
Removes the production matching the input ID from the list
```

<a id="sym-860896"></a>

## UProductionSettings::RenameProduction

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Public/ProductionSettings.h, строка 249 · prototype

```
void UProductionSettings::RenameProduction(FGuid ProductionID,FString NewName)
```

[Разбор связанной реализации](symbols-0860.md#sym-859802)

Комментарий исходника

```
Renames the production matching the input ID
```

<a id="sym-860897"></a>

## UProductionSettings::GetActiveProduction

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Public/ProductionSettings.h, строка 252 · prototype

```
TOptional<const FCinematicProduction> UProductionSettings::GetActiveProduction() const
```

[Разбор связанной реализации](symbols-0860.md#sym-859805)

Комментарий исходника

```
Returns a copy of the active production (if there is one)
```

<a id="sym-860898"></a>

## UProductionSettings::GetActiveProductionID

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Public/ProductionSettings.h, строка 255 · prototype

```
UE_API FGuid UProductionSettings::GetActiveProductionID() const
```

[Разбор связанной реализации](symbols-0860.md#sym-859806)

Комментарий исходника

```
Returns the unique ID of the active production
```

<a id="sym-860899"></a>

## UProductionSettings::SetActiveProduction

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Public/ProductionSettings.h, строка 258 · prototype

```
void UProductionSettings::SetActiveProduction(FGuid ProductionID)
```

[Разбор связанной реализации](symbols-0860.md#sym-859808)

Комментарий исходника

```
Sets the active production based on the input production ID
```

<a id="sym-860900"></a>

## UProductionSettings::IsActiveProduction

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Public/ProductionSettings.h, строка 261 · prototype

```
bool UProductionSettings::IsActiveProduction(FGuid ProductionID) const
```

[Разбор связанной реализации](symbols-0860.md#sym-859809)

Комментарий исходника

```
Returns true if the input production ID matches the ID of the active production
```

<a id="sym-860901"></a>

## UProductionSettings::GetActiveDisplayRate

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Public/ProductionSettings.h, строка 264 · prototype

```
FFrameRate UProductionSettings::GetActiveDisplayRate() const
```

[Разбор связанной реализации](symbols-0860.md#sym-859810)

Комментарий исходника

```
Returns the DefaultDisplayRate of the active production, or the underlying level sequence setting if there is no active production
```

<a id="sym-860902"></a>

## UProductionSettings::GetActiveStartFrame

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Public/ProductionSettings.h, строка 267 · prototype

```
int32 UProductionSettings::GetActiveStartFrame() const
```

[Разбор связанной реализации](symbols-0860.md#sym-859811)

Комментарий исходника

```
Returns the DefaultStartFrame of the active production, or the value based on the underlying movie scene tools setting if there is no active production
```

<a id="sym-860903"></a>

## UProductionSettings::GetActiveSubsequencePriority

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Public/ProductionSettings.h, строка 270 · prototype

```
ESubsequencePriority UProductionSettings::GetActiveSubsequencePriority() const
```

[Разбор связанной реализации](symbols-0860.md#sym-859812)

Комментарий исходника

```
Returns the SubsequencePriority of the active production, or the default config value if there is no active production
```

<a id="sym-860904"></a>

## UProductionSettings::SetDisplayRate

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Public/ProductionSettings.h, строка 273 · prototype

```
void UProductionSettings::SetDisplayRate(FGuid ProductionID,FFrameRate DisplayRate)
```

[Разбор связанной реализации](symbols-0860.md#sym-859813)

Комментарий исходника

```
Sets the DefaultDisplayRate of the production matching the input ID
```

<a id="sym-860905"></a>

## UProductionSettings::SetStartFrame

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Public/ProductionSettings.h, строка 276 · prototype

```
void UProductionSettings::SetStartFrame(FGuid ProductionID,int32 StartFrame)
```

[Разбор связанной реализации](symbols-0860.md#sym-859814)

Комментарий исходника

```
Sets the DefaultStartFrame of the production matching the input ID
```

<a id="sym-860906"></a>

## UProductionSettings::SetSubsequencePriority

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Public/ProductionSettings.h, строка 279 · prototype

```
void UProductionSettings::SetSubsequencePriority(FGuid ProductionID,ESubsequencePriority Priority)
```

[Разбор связанной реализации](symbols-0860.md#sym-859815)

Комментарий исходника

```
Sets the SubsequencePriority of the production matching the input ID
```

<a id="sym-860907"></a>

## UProductionSettings::AddNamespaceToDenyList

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Public/ProductionSettings.h, строка 282 · prototype

```
void UProductionSettings::AddNamespaceToDenyList(FGuid ProductionID,const FString & Namespace)
```

[Разбор связанной реализации](symbols-0860.md#sym-859816)

Комментарий исходника

```
Adds a Naming Token namespace to the DenyList of the production matching the input ID
```

<a id="sym-860908"></a>

## UProductionSettings::RemoveNamespaceFromDenyList

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Public/ProductionSettings.h, строка 285 · prototype

```
void UProductionSettings::RemoveNamespaceFromDenyList(FGuid ProductionID,const FString & Namespace)
```

[Разбор связанной реализации](symbols-0860.md#sym-859817)

Комментарий исходника

```
Removes a Naming Token namespace from the DenyList of the production matching the input ID
```

<a id="sym-860909"></a>

## UProductionSettings::AddAssetNaming

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Public/ProductionSettings.h, строка 288 · prototype

```
void UProductionSettings::AddAssetNaming(FGuid ProductionID,const UClass * AssetClass,const FString & DefaultName)
```

[Разбор связанной реализации](symbols-0860.md#sym-859819)

Комментарий исходника

```
Adds a new entry into the DefaultAssetNames map of the production matching the input ID
```

<a id="sym-860910"></a>

## UProductionSettings::RemoveAssetNaming

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Public/ProductionSettings.h, строка 291 · prototype

```
void UProductionSettings::RemoveAssetNaming(FGuid ProductionID,const UClass * AssetClass)
```

[Разбор связанной реализации](symbols-0860.md#sym-859820)

Комментарий исходника

```
Removes an entry from the DefaultAssetNames map of the production matching the input ID
```

<a id="sym-860911"></a>

## UProductionSettings::AddTemplateFolder

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Public/ProductionSettings.h, строка 294 · prototype

```
void UProductionSettings::AddTemplateFolder(FGuid ProductionID,const FString & Path,bool bCreateIfMissing=true)
```

[Разбор связанной реализации](symbols-0860.md#sym-859821)

Комментарий исходника

```
Add a new path to the input production's list of template folders
```

<a id="sym-860912"></a>

## UProductionSettings::RemoveTemplateFolder

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Public/ProductionSettings.h, строка 297 · prototype

```
void UProductionSettings::RemoveTemplateFolder(FGuid ProductionID,const FString & Path)
```

[Разбор связанной реализации](symbols-0860.md#sym-859822)

Комментарий исходника

```
Removes a path from the input production's list of template folders
```

<a id="sym-860913"></a>

## UProductionSettings::SetTemplateFolderHierarchy

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Public/ProductionSettings.h, строка 300 · prototype

```
void UProductionSettings::SetTemplateFolderHierarchy(FGuid ProductionID,const TArray<FFolderTemplate> & TemplateHierarchy)
```

[Разбор связанной реализации](symbols-0860.md#sym-859823)

Комментарий исходника

```
Sets the input production's template folder hierarchy to the input array of template folders
```

<a id="sym-860914"></a>

## UProductionSettings::SetActiveDisplayRate

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Public/ProductionSettings.h, строка 303 · prototype

```
void UProductionSettings::SetActiveDisplayRate(FFrameRate DisplayRate)
```

[Разбор связанной реализации](symbols-0860.md#sym-859824)

Комментарий исходника

```
Sets the DefaultDisplayRate of the active production
```

<a id="sym-860915"></a>

## UProductionSettings::SetActiveStartFrame

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Public/ProductionSettings.h, строка 306 · prototype

```
void UProductionSettings::SetActiveStartFrame(int32 StartFrame)
```

[Разбор связанной реализации](symbols-0860.md#sym-859825)

Комментарий исходника

```
Sets the DefaultStartFrame of the active production
```

<a id="sym-860916"></a>

## UProductionSettings::SetActiveSubsequencePriority

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Public/ProductionSettings.h, строка 309 · prototype

```
void UProductionSettings::SetActiveSubsequencePriority(ESubsequencePriority Priority)
```

[Разбор связанной реализации](symbols-0860.md#sym-859826)

Комментарий исходника

```
Sets the SubsequencePriority of the active production
```

<a id="sym-860917"></a>

## UProductionSettings::GetUniqueProductionName

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Public/ProductionSettings.h, строка 312 · prototype

```
FString UProductionSettings::GetUniqueProductionName() const
```

[Разбор связанной реализации](symbols-0860.md#sym-859828)

Комментарий исходника

```
Returns a new unique production name
```

<a id="sym-860918"></a>

## UProductionSettings::GetUniqueProductionName

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Public/ProductionSettings.h, строка 313 · prototype

```
FString UProductionSettings::GetUniqueProductionName(const FString & BaseName) const
```

[Разбор связанной реализации](symbols-0860.md#sym-859829)

<a id="sym-860919"></a>

## UProductionSettings::IsLevelEditorToolbarEnabled

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Public/ProductionSettings.h, строка 316 · function

```
bool UProductionSettings::IsLevelEditorToolbarEnabled() const
```

AST · строки 316–316

```
316 Возвращает bEnableProductionsLevelEditorToolbar
```

<a id="sym-860920"></a>

## UProductionSettings::OnProductionListChanged

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Public/ProductionSettings.h, строка 319 · function

```
FOnProductionListChanged & UProductionSettings::OnProductionListChanged()
```

Границы Ctags · строки 319–319

```
319 Возвращает ProductionListChangedDelegate
```

<a id="sym-860921"></a>

## UProductionSettings::OnActiveProductionChanged

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Public/ProductionSettings.h, строка 322 · function

```
FOnActiveProductionChanged & UProductionSettings::OnActiveProductionChanged()
```

Границы Ctags · строки 322–322

```
322 Возвращает ActiveProductionChangedDelegate
```

<a id="sym-860922"></a>

## UProductionSettings::GetMutableProductionExtendedData

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Public/ProductionSettings.h, строка 326 · function

```
TStructView<TStruct> UProductionSettings::GetMutableProductionExtendedData(FGuid ProductionID)
```

AST · строки 326–333

```
328 Если (FStructView StructView = GetMutableProductionExtendedData(ProductionID, *TStruct::StaticStruct()); StructView.IsValid())
330   Возвращает TStructView<TStruct>(StructView.Get<TStruct>())
332 Возвращает TStructView<TStruct>()
```

<a id="sym-860923"></a>

## UProductionSettings::GetMutableProductionExtendedData

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Public/ProductionSettings.h, строка 336 · prototype

```
UE_API FStructView UProductionSettings::GetMutableProductionExtendedData(FGuid ProductionID,const UScriptStruct & DataStruct)
```

[Разбор связанной реализации](symbols-0860.md#sym-859776)

Комментарий исходника

```
Given a production ID and data struct, tries to get a mutable view on the productions extended data of the matching type.
```

<a id="sym-860924"></a>

## UProductionSettings::GetProductionExtendedData

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Public/ProductionSettings.h, строка 340 · function

```
TConstStructView<TStruct> UProductionSettings::GetProductionExtendedData(FGuid ProductionID) const
```

AST · строки 340–347

```
342 Если (FConstStructView StructView = GetProductionExtendedData(ProductionID, *TStruct::StaticStruct()); StructView.IsValid())
344   Возвращает TConstStructView<TStruct>(StructView.Get<const TStruct>())
346 Возвращает TConstStructView<TStruct>()
```

<a id="sym-860925"></a>

## UProductionSettings::GetProductionExtendedData

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Public/ProductionSettings.h, строка 350 · prototype

```
UE_API FConstStructView UProductionSettings::GetProductionExtendedData(FGuid ProductionID,const UScriptStruct & DataStruct) const
```

[Разбор связанной реализации](symbols-0860.md#sym-859777)

Комментарий исходника

```
Given a production ID and data struct, tries to get a view on the productions extended data of the matching type.
```

<a id="sym-860926"></a>

## UProductionSettings::SetProductionExtendedData

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Public/ProductionSettings.h, строка 353 · prototype

```
UE_API bool UProductionSettings::SetProductionExtendedData(FGuid ProductionID,const FConstStructView & DataStructView)
```

[Разбор связанной реализации](symbols-0860.md#sym-859778)

Комментарий исходника

```
Given a production ID and struct view, tries to set the struct in the productions extended data of the matching type.
```

<a id="sym-860927"></a>

## UProductionSettings::ModifyProductionExtendedData

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Public/ProductionSettings.h, строка 387 · prototype

```
UE_API FScopedModifyProductionExtendedData UProductionSettings::ModifyProductionExtendedData(FGuid ProductionID)
```

[Разбор связанной реализации](symbols-0860.md#sym-859779)

Комментарий исходника

````
Get a FScopedModifyProductionExtendedData instance for the production matching the given production ID. This will allow modifying
multiple extended data of a configured Production, ensuring modifications are exported correctly, ready to be saved back to the config with the
new updates.

e.g.

```
const FGuid TargetProductionId; // Set from elsewhere or use GetActiveProductionId()
UProductionSettings* ProductionSettings = GetMutableDefault<UProductionSettings>();
FScopedModifyProductionExtendedData ModifyGuard = ProductionSettings->ModifyProductionExtendedData(TargetProductionId);

if (TStructView<MyStruct> DataView1 = ProductionSettings->GetMutableProductionExtendedData<MyStruct>(TargetProductionId); DataView1.IsValid())
{
	MyStruct& MyStructRef = DataView1.Get();
	...
	// Modify MyStructRef
	...
}

if (TStructView<MyOtherStruct> DataView2 = ProductionSettings->GetMutableProductionExtendedData<MyOtherStruct>(TargetProductionId); DataView2.IsValid())
{
	MyOtherStruct& MyOtherStructRef = DataView2.Get();
	...
	// Modify MyOtherStructRef
	...
}
```

For blueprints, use nodes GetProductionExtendedData (ProductionFunctionLibrary) and SetProductionExtendedData (ProductionFunctionLibrary).
````

<a id="sym-860928"></a>

## UProductionSettings::ModifyProductionExtendedData

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Public/ProductionSettings.h, строка 412 · prototype

```
UE_API FScopedModifyProductionExtendedData UProductionSettings::ModifyProductionExtendedData(FGuid ProductionID,const UScriptStruct & ExtendedDataStruct)
```

[Разбор связанной реализации](symbols-0860.md#sym-859780)

Комментарий исходника

````
Get a FScopedModifyProductionExtendedData instance for the production matching the given production ID and extended data struct type. This will allow modifying
the targeted extended data of a configured Production, ensuring modifications are exported correctly, ready to be saved back to the config with the
new updates.

e.g.

```
const FGuid TargetProductionId; // Set from elsewhere or use GetActiveProductionId()
UProductionSettings* ProductionSettings = GetMutableDefault<UProductionSettings>();
if (TStructView<MyStruct> DataView = ProductionSettings->GetMutableProductionExtendedData<MyStruct>(TargetProductionId); DataView.IsValid())
{
	FScopedModifyProductionExtendedData ModifyGuard = ProductionSettings->ModifyProductionExtendedData(TargetProductionId);
	MyStruct& MyStructRef = DataView.Get();

	...
	// Modify MyStructRef
	...
}
```

For blueprints, use nodes GetProductionExtendedData (ProductionFunctionLibrary) and SetProductionExtendedData (ProductionFunctionLibrary).
````

<a id="sym-860929"></a>

## UProductionSettings::GetProductionsPropertyMemberName

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Public/ProductionSettings.h, строка 415 · prototype

```
UE_API FName UProductionSettings::GetProductionsPropertyMemberName()
```

[Разбор связанной реализации](symbols-0860.md#sym-859781)

Комментарий исходника

```
Get the checked member name for the Productions property.
```

<a id="sym-860930"></a>

## UProductionSettings::IsValidProductionName

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Public/ProductionSettings.h, строка 432 · prototype

```
bool UProductionSettings::IsValidProductionName(const FString & ProductionName) const
```

[Разбор связанной реализации](symbols-0860.md#sym-859791)

Комментарий исходника

```
Returns true if the input string is a valid Production name
```

<a id="sym-860931"></a>

## UProductionSettings::ApplyProjectOverrides

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Public/ProductionSettings.h, строка 435 · prototype

```
void UProductionSettings::ApplyProjectOverrides()
```

[Разбор связанной реализации](symbols-0860.md#sym-859782)

Комментарий исходника

```
Applies overrides to various project settings based on the active production settings
```

<a id="sym-860932"></a>

## UProductionSettings::OverrideDefaultDisplayRate

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Public/ProductionSettings.h, строка 438 · prototype

```
void UProductionSettings::OverrideDefaultDisplayRate()
```

[Разбор связанной реализации](symbols-0860.md#sym-859783)

Комментарий исходника

```
Overrides the DefaultDisplayRate in the level sequence project settings based on the active production setting
```

<a id="sym-860933"></a>

## UProductionSettings::OverrideDefaultStartTime

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Public/ProductionSettings.h, строка 441 · prototype

```
void UProductionSettings::OverrideDefaultStartTime()
```

[Разбор связанной реализации](symbols-0860.md#sym-859784)

Комментарий исходника

```
Overrides the DefaultStartTime in the movie scene tools project settings based on the active production settings
```

<a id="sym-860934"></a>

## UProductionSettings::OverrideSubsequenceHierarchicalBias

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Public/ProductionSettings.h, строка 444 · prototype

```
void UProductionSettings::OverrideSubsequenceHierarchicalBias()
```

[Разбор связанной реализации](symbols-0860.md#sym-859785)

Комментарий исходника

```
Writes out the Hierarchical bias value (based on the Subsequence Priority setting) to EditorPerProjectUserSettings.ini
```

<a id="sym-860935"></a>

## UProductionSettings::OverrideDefaultAssetNames

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Public/ProductionSettings.h, строка 447 · prototype

```
void UProductionSettings::OverrideDefaultAssetNames()
```

[Разбор связанной реализации](symbols-0860.md#sym-859786)

Комментарий исходника

```
Overrides the DefaultAssetNames property of the asset tools project settings based on the active production setting
```

<a id="sym-860936"></a>

## UProductionSettings::FilterNamingTokenNamespaces

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Public/ProductionSettings.h, строка 450 · prototype

```
void UProductionSettings::FilterNamingTokenNamespaces(TSet<FString> & Namespaces)
```

[Разбор связанной реализации](symbols-0860.md#sym-859818)

Комментарий исходника

```
Apply the active production's namespace deny list to the input set of namespace names
```

<a id="sym-860937"></a>

## UProductionSettings::SetActiveProductionName

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Public/ProductionSettings.h, строка 453 · prototype

```
void UProductionSettings::SetActiveProductionName()
```

[Разбор связанной реализации](symbols-0860.md#sym-859827)

Комментарий исходника

```
Set the active production name and write out the new value to EditorPerProjectUserSettings.ini
```

<a id="sym-860938"></a>

## UProductionSettings::CacheProjectDefaults

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Public/ProductionSettings.h, строка 456 · prototype

```
void UProductionSettings::CacheProjectDefaults()
```

[Разбор связанной реализации](symbols-0860.md#sym-859775)

Комментарий исходника

```
Cache the default project settings that are overridden by the active production, used to reset when there is no active production
```

<a id="sym-860939"></a>

## UProductionSettings::OnPostEngineInit

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Public/ProductionSettings.h, строка 459 · prototype

```
void UProductionSettings::OnPostEngineInit()
```

[Разбор связанной реализации](symbols-0860.md#sym-859773)

Комментарий исходника

```
Perform any setup after the engine has finished initilization.
```

<a id="sym-860940"></a>

## UProductionSettings::GetActiveProductionPtr

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Public/ProductionSettings.h, строка 462 · prototype

```
const FCinematicProduction * UProductionSettings::GetActiveProductionPtr() const
```

[Разбор связанной реализации](symbols-0860.md#sym-859807)

Комментарий исходника

```
Returns a pointer to the active production (if it exists)
```

<a id="sym-860941"></a>

## UProductionSettings::UpdateConfig

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Public/ProductionSettings.h, строка 465 · prototype

```
void UProductionSettings::UpdateConfig()
```

[Разбор связанной реализации](symbols-0860.md#sym-859795)

Комментарий исходника

```
Try to update the default config file (will attempt to make the file writable if needed)
```

<a id="sym-860942"></a>

## UProductionSettings::NotifySettingsChange

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Public/ProductionSettings.h, строка 468 · prototype

```
void UProductionSettings::NotifySettingsChange(const FCinematicProduction & Production)
```

[Разбор связанной реализации](symbols-0860.md#sym-859796)

Комментарий исходника

```
Update the config and broadcast OnProductionSettingsChangedDynamic for the given production
```

<a id="sym-860943"></a>

## UProductionSettings::ReloadProductionsExtendedData

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Public/ProductionSettings.h, строка 471 · prototype

```
void UProductionSettings::ReloadProductionsExtendedData()
```

[Разбор связанной реализации](symbols-0860.md#sym-859797)

Комментарий исходника

```
Reload all Production extended data into the current Productions.
```

<a id="sym-860944"></a>

## UProductionSettings::BindToProductions

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Public/ProductionSettings.h, строка 474 · prototype

```
void UProductionSettings::BindToProductions()
```

[Разбор связанной реализации](symbols-0860.md#sym-859798)

Комментарий исходника

```
Binds to events on all productions.
```

<a id="sym-860945"></a>

## UProductionSettings::HandleProductionExtendedDataUpdated

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Public/ProductionSettings.h, строка 477 · prototype

```
void UProductionSettings::HandleProductionExtendedDataUpdated(const FCinematicProduction & SenderProduction,const UScriptStruct * ForData)
```

[Разбор связанной реализации](symbols-0860.md#sym-859799)

Комментарий исходника

```
Handler for when a Productions ExtendedData is updated.
```

<a id="sym-860946"></a>

## UProductionSettings::HandleProductionsChangeChainProperty

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Public/ProductionSettings.h, строка 480 · prototype

```
void UProductionSettings::HandleProductionsChangeChainProperty(const TDoubleLinkedList<FProperty * >::TDoubleLinkedListNode & ProductionsChainNode,FPropertyChangedChainEvent & WithinPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0860.md#sym-859800)

Комментарий исходника

```
Given a property changed chain event and a node representing the productions property, handle any property changes that have occured to the Productions property.
```

<a id="sym-860947"></a>

## FScopedModifyProductionExtendedData::FScopedModifyProductionExtendedData

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Public/ScopedModifyProductionExtendedData.h, строка 37 · prototype

```
FScopedModifyProductionExtendedData::FScopedModifyProductionExtendedData()
```

Явное объявление · строки 37–37

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-860948"></a>

## FScopedModifyProductionExtendedData::FScopedModifyProductionExtendedData

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Public/ScopedModifyProductionExtendedData.h, строка 40 · prototype

```
FScopedModifyProductionExtendedData::FScopedModifyProductionExtendedData(FCinematicProduction & InProduction)
```

[Разбор связанной реализации](symbols-0860.md#sym-859840)

Комментарий исходника

```
Given a reference to a production, create a scoped modify instance.
```

<a id="sym-860949"></a>

## FScopedModifyProductionExtendedData::FScopedModifyProductionExtendedData

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Public/ScopedModifyProductionExtendedData.h, строка 47 · prototype

```
FScopedModifyProductionExtendedData::FScopedModifyProductionExtendedData(FCinematicProduction & InProduction,const UScriptStruct & InTargetStruct)
```

[Разбор связанной реализации](symbols-0860.md#sym-859841)

Комментарий исходника

```
Given a reference to a production and a specific data struct type, create a scoped modify instance.

If InTargetStruct is not found as an ExtendedData type within the Production, the scoped modify instance is not considered active.
```

<a id="sym-860950"></a>

## FScopedModifyProductionExtendedData::~FScopedModifyProductionExtendedData

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Public/ScopedModifyProductionExtendedData.h, строка 50 · prototype

```
FScopedModifyProductionExtendedData::~FScopedModifyProductionExtendedData()
```

[Разбор связанной реализации](symbols-0860.md#sym-859842)

Комментарий исходника

```
Destructor that will call Finish.
```

<a id="sym-860951"></a>

## FScopedModifyProductionExtendedData::IsActive

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Public/ScopedModifyProductionExtendedData.h, строка 56 · prototype

```
bool FScopedModifyProductionExtendedData::IsActive() const
```

[Разбор связанной реализации](symbols-0860.md#sym-859843)

Комментарий исходника

```
Returns if this instance is active.
It is considered active if it has not yet finished and has a valid Production reference and target data struct if supplied.
```

<a id="sym-860952"></a>

## FScopedModifyProductionExtendedData::Finish

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Public/ScopedModifyProductionExtendedData.h, строка 59 · prototype

```
void FScopedModifyProductionExtendedData::Finish()
```

[Разбор связанной реализации](symbols-0860.md#sym-859844)

Комментарий исходника

```
Finish this scoped modify and update the extended data on the target production.
```

<a id="sym-860953"></a>

## FScopedModifyProductionExtendedData::Start

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/Public/ScopedModifyProductionExtendedData.h, строка 66 · prototype

```
void FScopedModifyProductionExtendedData::Start()
```

[Разбор связанной реализации](symbols-0860.md#sym-859845)

Комментарий исходника

```
Start the modification and blocking of exported signals.
```

<a id="sym-860954"></a>

## FCEClonerEffectorChannelData::Write

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/CEClonerEffectorShared.cpp, строка 28 · function

```
void FCEClonerEffectorChannelData::Write(UNiagaraDataChannelWriter * InWriter) const
```

AST · строки 28–77

```
30 Если (!InWriter)
32   Завершает вызов без значения
36 Вызывает InWriter->WriteFloat(MagnitudeName, Identifier, Magnitude)
37 Вызывает InWriter->WritePosition(LocationName, Identifier, Location)
38 Вызывает InWriter->WriteQuat(RotationName, Identifier, Rotation)
39 Вызывает InWriter->WriteVector(ScaleName, Identifier, Scale)
40 Вызывает InWriter->WriteLinearColor(ColorName, Identifier, Color)
43 Вызывает InWriter->WriteInt(TypeName, Identifier, static_cast<int32>(Type))
44 Вызывает InWriter->WriteInt(EasingName, Identifier, static_cast<int32>(Easing))
45 Вызывает InWriter->WriteVector(InnerExtentName, Identifier, InnerExtent)
46 Вызывает InWriter->WriteVector(OuterExtentName, Identifier, OuterExtent)
49 Вызывает InWriter->WriteInt(ModeName, Identifier, static_cast<int32>(Mode))
50 Вызывает InWriter->WriteVector(LocationDeltaName, Identifier, LocationDelta)
51 Вызывает InWriter->WriteVector(RotationDeltaName, Identifier, RotationDelta)
52 Вызывает InWriter->WriteVector(ScaleDeltaName, Identifier, ScaleDelta)
53 Вызывает InWriter->WriteFloat(FrequencyName, Identifier, Frequency)
54 Вызывает InWriter->WriteVector(PanName, Identifier, Pan)
55 Вызывает InWriter->WriteInt(PatternName, Identifier, static_cast<int32>(Pattern))
58 Вызывает InWriter->WriteFloat(DelayInDurationName, Identifier, DelayInDuration)
59 Вызывает InWriter->WriteFloat(DelayOutDurationName, Identifier, DelayOutDuration)
60 Вызывает InWriter->WriteFloat(DelaySpringFrequencyName, Identifier, DelaySpringFrequency)
61 Вызывает InWriter->WriteFloat(DelaySpringFalloffName, Identifier, DelaySpringFalloff)
64 Вызывает InWriter->WriteFloat(OrientationForceRateName, Identifier, OrientationForceRate)
65 Вызывает InWriter->WriteVector(OrientationForceMinName, Identifier, OrientationForceMin)
66 Вызывает InWriter->WriteVector(OrientationForceMaxName, Identifier, OrientationForceMax)
67 Вызывает InWriter->WriteFloat(VortexForceAmountName, Identifier, VortexForceAmount)
68 Вызывает InWriter->WriteVector(VortexForceAxisName, Identifier, VortexForceAxis)
69 Вызывает InWriter->WriteFloat(CurlNoiseForceStrengthName, Identifier, CurlNoiseForceStrength)
70 Вызывает InWriter->WriteFloat(CurlNoiseForceFrequencyName, Identifier, CurlNoiseForceFrequency)
71 Вызывает InWriter->WriteFloat(AttractionForceStrengthName, Identifier, AttractionForceStrength)
72 Вызывает InWriter->WriteFloat(AttractionForceFalloffName, Identifier, AttractionForceFalloff)
73 Вызывает InWriter->WriteVector(GravityForceAccelerationName, Identifier, GravityForceAcceleration)
74 Вызывает InWriter->WriteFloat(DragForceLinearName, Identifier, DragForceLinear)
75 Вызывает InWriter->WriteFloat(DragForceRotationalName, Identifier, DragForceRotational)
76 Вызывает InWriter->WriteFloat(VectorNoiseForceAmountName, Identifier, VectorNoiseForceAmount)
```

<a id="sym-860955"></a>

## FCEClonerEffectorChannelData::Read

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/CEClonerEffectorShared.cpp, строка 79 · function

```
void FCEClonerEffectorChannelData::Read(const UNiagaraDataChannelReader * InReader)
```

AST · строки 79–130

```
81 Если (!InReader)
83   Завершает вызов без значения
86 Объявляет — bool bIsValid;
89 Записывает в Magnitude значение InReader->ReadFloat(MagnitudeName, Identifier, bIsValid)
90 Записывает в Location значение InReader->ReadPosition(LocationName, Identifier, bIsValid)
91 Записывает в Rotation значение InReader->ReadQuat(RotationName, Identifier, bIsValid)
92 Записывает в Scale значение InReader->ReadVector(ScaleName, Identifier, bIsValid)
93 Записывает в Color значение InReader->ReadLinearColor(ColorName, Identifier, bIsValid)
96 Записывает в Type значение static_cast<ECEClonerEffectorType>(InReader->ReadInt(TypeName, Identifier, bIsValid))
97 Записывает в Easing значение static_cast<ECEClonerEasing>(InReader->ReadInt(EasingName, Identifier, bIsValid))
98 Записывает в InnerExtent значение InReader->ReadVector(InnerExtentName, Identifier, bIsValid)
99 Записывает в OuterExtent значение InReader->ReadVector(OuterExtentName, Identifier, bIsValid)
102 Записывает в Mode значение static_cast<ECEClonerEffectorMode>(InReader->ReadInt(ModeName, Identifier, bIsValid))
103 Записывает в LocationDelta значение InReader->ReadVector(LocationDeltaName, Identifier, bIsValid)
104 Записывает в RotationDelta значение InReader->ReadVector(RotationDeltaName, Identifier, bIsValid)
105 Записывает в ScaleDelta значение InReader->ReadVector(ScaleDeltaName, Identifier, bIsValid)
106 Записывает в Frequency значение InReader->ReadFloat(FrequencyName, Identifier, bIsValid)
107 Записывает в Pan значение InReader->ReadVector(PanName, Identifier, bIsValid)
108 Записывает в Pattern значение static_cast<ECEClonerEffectorProceduralPattern>(InReader->ReadInt(PatternName, Identifier, bIsValid))
111 Записывает в DelayInDuration значение InReader->ReadFloat(DelayInDurationName, Identifier, bIsValid)
112 Записывает в DelayOutDuration значение InReader->ReadFloat(DelayOutDurationName, Identifier, bIsValid)
113 Записывает в DelaySpringFrequency значение InReader->ReadFloat(DelaySpringFrequencyName, Identifier, bIsValid)
114 Записывает в DelaySpringFalloff значение InReader->ReadFloat(DelaySpringFalloffName, Identifier, bIsValid)
117 Записывает в OrientationForceRate значение InReader->ReadFloat(OrientationForceRateName, Identifier, bIsValid)
118 Записывает в OrientationForceMin значение InReader->ReadVector(OrientationForceMinName, Identifier, bIsValid)
119 Записывает в OrientationForceMax значение InReader->ReadVector(OrientationForceMaxName, Identifier, bIsValid)
120 Записывает в VortexForceAmount значение InReader->ReadFloat(VortexForceAmountName, Identifier, bIsValid)
121 Записывает в VortexForceAxis значение InReader->ReadVector(VortexForceAxisName, Identifier, bIsValid)
122 Записывает в CurlNoiseForceStrength значение InReader->ReadFloat(CurlNoiseForceStrengthName, Identifier, bIsValid)
123 Записывает в CurlNoiseForceFrequency значение InReader->ReadFloat(CurlNoiseForceFrequencyName, Identifier, bIsValid)
124 Записывает в AttractionForceStrength значение InReader->ReadFloat(AttractionForceStrengthName, Identifier, bIsValid)
125 Записывает в AttractionForceFalloff значение InReader->ReadFloat(AttractionForceFalloffName, Identifier, bIsValid)
126 Записывает в GravityForceAcceleration значение InReader->ReadVector(GravityForceAccelerationName, Identifier, bIsValid)
127 Записывает в DragForceLinear значение InReader->ReadFloat(DragForceLinearName, Identifier, bIsValid)
128 Записывает в DragForceRotational значение InReader->ReadFloat(DragForceRotationalName, Identifier, bIsValid)
129 Записывает в VectorNoiseForceAmount значение InReader->ReadFloat(VectorNoiseForceAmountName, Identifier, bIsValid)
```

<a id="sym-860956"></a>

## UE::ClonerEffector::FindMeshArrayDataInterface

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/CEClonerEffectorShared.cpp, строка 132 · function

```
UNiagaraDataInterfaceArrayMesh * UE::ClonerEffector::FindMeshArrayDataInterface(UCEClonerComponent * InClonerComponent)
```

Границы Ctags · строки 132–139

```
134 Если (!InClonerComponent || !InClonerComponent->GetAsset())
136   Возвращает nullptr
138 Возвращает UNiagaraFunctionLibrary::GetDataInterface<UNiagaraDataInterfaceArrayMesh>(InClonerComponent, UE::ClonerEffector::MeshArrayName)
```

<a id="sym-860957"></a>

## UE::ClonerEffector::EditorSection::GetExtensionSectionFromClass

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/CEClonerEffectorShared.cpp, строка 142 · function

```
FCEExtensionSection UE::ClonerEffector::EditorSection::GetExtensionSectionFromClass(UClass * InClass)
```

Границы Ctags · строки 142–163

```
144 Объявляет — FCEExtensionSection Section;
146 Если (!InClass)
148   Возвращает Section
151 Цикл с условием — while (InClass && !InClass->HasMetaData(TEXT("Section")))
153   Записывает в InClass значение InClass->GetSuperClass()
156 Если (InClass)
158   Записывает в Section.SectionName значение FName(InClass->GetMetaData(TEXT("Section")))
159   Записывает в Section.SectionOrder значение InClass->GetIntMetaData(TEXT("Priority"))
162 Возвращает Section
```

<a id="sym-860958"></a>

## UE::ClonerEffector::Conversion::ConvertClonerToStaticMesh

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/CEClonerEffectorShared.cpp, строка 166 · function

```
AStaticMeshActor * UE::ClonerEffector::Conversion::ConvertClonerToStaticMesh(UCEClonerComponent * InCloner)
```

Границы Ctags с фрагментами · строки 166–280

```
168 Объявляет — AStaticMeshActor* NewActor = nullptr;
170 Если (!IsValid(InCloner))
172   Возвращает NewActor
175 Объявляет — UWorld* World = InCloner->GetWorld();
176 Объявляет — AActor* Owner = InCloner->GetOwner();
178 Если (!IsValid(World) || !IsValid(Owner) #if WITH_EDITOR || Owner->bIsEditorPreviewActor #endif )
185   Возвращает NewActor
188 Объявляет — FCEMeshBuilder ClonerMeshBuilder;
189 Объявляет — const FTransform ClonerTransform = InCloner->GetComponentTransform();
190 Если (!ClonerMeshBuilder.AppendComponent(InCloner, ClonerTransform))
192   Возвращает NewActor
195 Если (ClonerMeshBuilder.GetMeshInstanceCount() == 0)
197   Возвращает NewActor
200 Ветка препроцессора — #if WITH_EDITOR
201   Объявляет — UPackage* ClonerPackage = InCloner->GetPackage();
203   Если (!ClonerPackage)
205     Возвращает NewActor
208   Объявляет — FString PackagePath;
209   Если (!PickAssetPath(ClonerPackage->GetLoadedPath().GetPackageName(), PackagePath))
211     Возвращает NewActor
216 Объявляет — FActorSpawnParameters SpawnParameters;
217 Записывает в SpawnParameters.Owner значение Owner
218 Записывает в SpawnParameters.ObjectFlags значение InCloner->GetFlags()
219 Ветка препроцессора — #if WITH_EDITOR
220   Записывает в SpawnParameters.bTemporaryEditorActor значение false
223 Записывает в NewActor значение World->SpawnActor<AStaticMeshActor>(AStaticMeshActor::StaticClass(), ClonerTransform, SpawnParameters)
225 Если (!NewActor)
227   Возвращает NewActor
230 Вызывает NewActor->SetMobility(EComponentMobility::Movable)
232 Объявляет — UStaticMeshComponent* StaticMeshComponent = NewActor->GetStaticMeshComponent();
234 Объявляет — UStaticMesh* StaticMesh = nullptr;
236 Ветка препроцессора — #if WITH_EDITOR
237   Объявляет — const FString AssetPath = PackagePath + TEXT("SM_") + Owner->GetActorNameOrLabel() + TEXT("_Merged_") + FString::FromInt(NewActor->GetUniqueID());
238   Записывает в StaticMesh значение CreateAssetPackage<UStaticMesh>(AssetPath)
239   Ветка препроцессора — #else
240     Записывает в StaticMesh значение NewObject<UStaticMesh>(StaticMeshComponent)
243 Если (!StaticMesh)
245   Возвращает NewActor
248 Объявляет — TArray<TWeakObjectPtr<UMaterialInterface>> MeshMaterials;
249 Объявляет — FCEMeshBuilder::FCEMeshBuilderParams Params;
250 Записывает в Params.bMergeMaterials значение true
251 Вызывает ClonerMeshBuilder.BuildStaticMesh(StaticMesh, MeshMaterials, Params)
253 Ветка препроцессора — #if WITH_EDITOR
255   Цикл — for (int32 Index = 0; Index < StaticMesh->GetNumSections(/** LOD */0); Index++)
257     Объявляет — UMaterialInterface* Material = StaticMesh->GetMaterial(Index);
259     Если (Material && !Material->IsAsset())
261       Записывает в Material значение nullptr
264     Вызывает StaticMesh->SetMaterial(Index, Material)
268 Вызывает StaticMeshComponent->SetStaticMesh(StaticMesh)
270 Цикл — for (int32 Index = 0; Index < MeshMaterials.Num(); Index++)
272   Вызывает StaticMeshComponent->SetMaterial(Index, MeshMaterials[Index].Get())
275 Ветка препроцессора — #if WITH_EDITOR
276   Вызывает FActorLabelUtilities::SetActorLabelUnique(NewActor, Owner->GetActorNameOrLabel() + TEXT("_SM_Merged"))
279 Возвращает NewActor
```

<a id="sym-860959"></a>

## UE::ClonerEffector::Conversion::ConvertClonerToDynamicMesh

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/CEClonerEffectorShared.cpp, строка 282 · function

```
ADynamicMeshActor * UE::ClonerEffector::Conversion::ConvertClonerToDynamicMesh(UCEClonerComponent * InCloner)
```

Границы Ctags с фрагментами · строки 282–348

```
284 Объявляет — ADynamicMeshActor* NewActor = nullptr;
286 Если (!IsValid(InCloner))
288   Возвращает NewActor
291 Объявляет — UWorld* World = InCloner->GetWorld();
292 Объявляет — AActor* Owner = InCloner->GetOwner();
294 Если (!IsValid(World) || !IsValid(Owner) #if WITH_EDITOR || Owner->bIsEditorPreviewActor #endif )
301   Возвращает NewActor
304 Объявляет — FCEMeshBuilder ClonerMeshBuilder;
305 Объявляет — const FTransform ClonerTransform = InCloner->GetComponentTransform();
306 Если (!ClonerMeshBuilder.AppendComponent(InCloner, ClonerTransform))
308   Возвращает NewActor
311 Если (ClonerMeshBuilder.GetMeshInstanceCount() == 0)
313   Возвращает NewActor
317 Объявляет — FActorSpawnParameters SpawnParameters;
318 Записывает в SpawnParameters.Owner значение Owner
319 Записывает в SpawnParameters.ObjectFlags значение InCloner->GetFlags()
320 Ветка препроцессора — #if WITH_EDITOR
321   Записывает в SpawnParameters.bTemporaryEditorActor значение false
324 Записывает в NewActor значение World->SpawnActor<ADynamicMeshActor>(ADynamicMeshActor::StaticClass(), ClonerTransform, SpawnParameters)
326 Если (!NewActor)
328   Возвращает NewActor
331 Объявляет — UDynamicMeshComponent* DynamicMeshComponent = NewActor->GetDynamicMeshComponent();
333 Объявляет — TArray<TWeakObjectPtr<UMaterialInterface>> MeshMaterials;
334 Объявляет — FCEMeshBuilder::FCEMeshBuilderParams Params;
335 Записывает в Params.bMergeMaterials значение true
336 Вызывает ClonerMeshBuilder.BuildDynamicMesh(DynamicMeshComponent->GetDynamicMesh(), MeshMaterials, Params)
338 Цикл — for (int32 Index = 0; Index < MeshMaterials.Num(); Index++)
340   Вызывает DynamicMeshComponent->SetMaterial(Index, MeshMaterials[Index].Get())
343 Ветка препроцессора — #if WITH_EDITOR
344   Вызывает FActorLabelUtilities::SetActorLabelUnique(NewActor, Owner->GetActorNameOrLabel() + TEXT("_DM_Merged"))
347 Возвращает NewActor
```

<a id="sym-860960"></a>

## UE::ClonerEffector::Conversion::ConvertClonerToStaticMeshes

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/CEClonerEffectorShared.cpp, строка 350 · function

```
TArray<AStaticMeshActor * > UE::ClonerEffector::Conversion::ConvertClonerToStaticMeshes(UCEClonerComponent * InCloner)
```

Границы Ctags с фрагментами · строки 350–508

```
352 Объявляет — TArray<AStaticMeshActor*> NewActors;
354 Если (!IsValid(InCloner))
356   Возвращает NewActors
359 Объявляет — UWorld* World = InCloner->GetWorld();
360 Объявляет — AActor* Owner = InCloner->GetOwner();
362 Если (!IsValid(World) || !IsValid(Owner) #if WITH_EDITOR || Owner->bIsEditorPreviewActor #endif )
369   Возвращает NewActors
372 Объявляет — FCEMeshBuilder ClonerMeshBuilder;
373 Объявляет — const FTransform ClonerTransform = InCloner->GetComponentTransform();
374 Если (!ClonerMeshBuilder.AppendComponent(InCloner, ClonerTransform))
376   Возвращает NewActors
379 Если (ClonerMeshBuilder.GetMeshInstanceCount() == 0)
381   Возвращает NewActors
384 Ветка препроцессора — #if WITH_EDITOR
385   Объявляет — UPackage* ClonerPackage = InCloner->GetPackage();
387   Если (!ClonerPackage)
389     Возвращает NewActors
392   Объявляет — FString PackagePath;
393   Если (!PickAssetPath(ClonerPackage->GetLoadedPath().GetPackageName(), PackagePath))
395     Возвращает NewActors
400 Объявляет — FActorSpawnParameters SpawnParameters;
401 Записывает в SpawnParameters.Owner значение Owner
402 Записывает в SpawnParameters.ObjectFlags значение InCloner->GetFlags()
403 Ветка препроцессора — #if WITH_EDITOR
404   Записывает в SpawnParameters.bTemporaryEditorActor значение false
408 Объявляет — AActor* GroupActor = World->SpawnActor<AActor>(SpawnParameters);
410 Если (!GroupActor)
412   Возвращает NewActors
415 Вызывает CreateRootComponent(GroupActor, USceneComponent::StaticClass(), ClonerTransform)
417 Ветка препроцессора — #if WITH_EDITOR
418   Вызывает FActorLabelUtilities::SetActorLabelUnique(GroupActor, Owner->GetActorNameOrLabel() + TEXT("_SM_Instances"))
421 Вызывает NewActors.Reserve(ClonerMeshBuilder.GetMeshInstanceCount())
423 Ветка препроцессора — #if WITH_EDITOR
424   Перебор — for (uint32 MeshIndex : ClonerMeshBuilder.GetMeshIndexes())
426     Объявляет — UStaticMesh* StaticMesh = nullptr;
428     Объявляет — const FString AssetPath = PackagePath + TEXT("SM_") + Owner->GetActorNameOrLabel() + TEXT("_") + FString::FromInt(MeshIndex);
429     Записывает в StaticMesh значение CreateAssetPackage<UStaticMesh>(AssetPath)
431     Если (!StaticMesh)
433       Переходит к следующей итерации — continue;
436     Объявляет — TArray<FCEMeshBuilder::FCEMeshInstanceData> Instances;
437     Вызывает ClonerMeshBuilder.BuildStaticMesh(MeshIndex, StaticMesh, Instances)
440     Цикл — for (int32 Index = 0; Index < StaticMesh->GetNumSections(/** LOD */0); Index++)
442       Объявляет — UMaterialInterface* Material = StaticMesh->GetMaterial(Index);
444       Если (Material && !Material->IsAsset())
446         Записывает в Material значение nullptr
449       Вызывает StaticMesh->SetMaterial(Index, Material)
452     Перебор — for (const FCEMeshBuilder::FCEMeshInstanceData& Instance : Instances)
454       Если (AStaticMeshActor* StaticMeshActor = World->SpawnActor<AStaticMeshActor>(AStaticMeshActor::StaticClass(), ClonerTransform, SpawnParameters))
456         Вызывает StaticMeshActor->SetMobility(EComponentMobility::Movable)
458         Объявляет — UStaticMeshComponent* StaticMeshComponent = StaticMeshActor->GetStaticMeshComponent();
460         Вызывает StaticMeshComponent->SetStaticMesh(StaticMesh)
461         Вызывает StaticMeshActor->SetActorTransform(Instance.Transform)
463         Цикл — for (int32 MaterialIndex = 0; MaterialIndex < Instance.MeshMaterials.Num(); MaterialIndex++)
465           Вызывает StaticMeshComponent->SetMaterial(MaterialIndex, Instance.MeshMaterials[MaterialIndex].Get())
468         Вызывает StaticMeshActor->AttachToActor(GroupActor, FAttachmentTransformRules::KeepRelativeTransform)
470         Вызывает FActorLabelUtilities::SetActorLabelUnique(StaticMeshActor, Owner->GetActorNameOrLabel() + TEXT("_SM_Instance"))
472         Вызывает NewActors.Add(StaticMeshActor)
477   Ветка препроцессора — #else
479     Цикл — for (int32 Index = 0; Index < ClonerMeshBuilder.GetMeshInstanceCount(); Index++)
481       Если (AStaticMeshActor* StaticMeshActor = World->SpawnActor<AStaticMeshActor>(AStaticMeshActor::StaticClass(), ClonerTransform, SpawnParameters))
483         Вызывает StaticMeshActor->SetMobility(EComponentMobility::Movable)
485         Объявляет — UStaticMeshComponent* StaticMeshComponent = StaticMeshActor->GetStaticMeshComponent();
487         Объявляет — UStaticMesh* StaticMesh = NewObject<UStaticMesh>(StaticMeshComponent);
489         Объявляет — FCEMeshBuilder::FCEMeshInstanceData MeshData;
490         Вызывает ClonerMeshBuilder.BuildStaticMesh(Index, StaticMesh, MeshData)
492         Вызывает StaticMeshComponent->SetStaticMesh(StaticMesh)
493         Вызывает StaticMeshActor->SetActorTransform(MeshData.Transform)
495         Цикл — for (int32 MaterialIndex = 0; MaterialIndex < MeshData.MeshMaterials.Num(); MaterialIndex++)
497           Вызывает StaticMeshComponent->SetMaterial(MaterialIndex, MeshData.MeshMaterials[MaterialIndex].Get())
500         Вызывает StaticMeshActor->AttachToActor(GroupActor, FAttachmentTransformRules::KeepRelativeTransform)
502         Вызывает NewActors.Add(StaticMeshActor)
507 Возвращает NewActors
```

<a id="sym-860961"></a>

## UE::ClonerEffector::Conversion::ConvertClonerToDynamicMeshes

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/CEClonerEffectorShared.cpp, строка 510 · function

```
TArray<ADynamicMeshActor * > UE::ClonerEffector::Conversion::ConvertClonerToDynamicMeshes(UCEClonerComponent * InCloner)
```

Границы Ctags с фрагментами · строки 510–593

```
512 Объявляет — TArray<ADynamicMeshActor*> NewActors;
514 Если (!IsValid(InCloner))
516   Возвращает NewActors
519 Объявляет — UWorld* World = InCloner->GetWorld();
520 Объявляет — AActor* Owner = InCloner->GetOwner();
522 Если (!IsValid(World) || !IsValid(Owner) #if WITH_EDITOR || Owner->bIsEditorPreviewActor #endif )
529   Возвращает NewActors
532 Объявляет — FCEMeshBuilder ClonerMeshBuilder;
533 Объявляет — const FTransform ClonerTransform = InCloner->GetComponentTransform();
534 Если (!ClonerMeshBuilder.AppendComponent(InCloner, ClonerTransform))
536   Возвращает NewActors
539 Если (ClonerMeshBuilder.GetMeshInstanceCount() == 0)
541   Возвращает NewActors
545 Объявляет — FActorSpawnParameters SpawnParameters;
546 Записывает в SpawnParameters.Owner значение Owner
547 Записывает в SpawnParameters.ObjectFlags значение InCloner->GetFlags()
548 Ветка препроцессора — #if WITH_EDITOR
549   Записывает в SpawnParameters.bTemporaryEditorActor значение false
553 Объявляет — AActor* GroupActor = World->SpawnActor<AActor>(SpawnParameters);
555 Если (!GroupActor)
557   Возвращает NewActors
560 Вызывает CreateRootComponent(GroupActor, USceneComponent::StaticClass(), ClonerTransform)
562 Ветка препроцессора — #if WITH_EDITOR
563   Вызывает FActorLabelUtilities::SetActorLabelUnique(GroupActor, Owner->GetActorNameOrLabel() + TEXT("_DM_Instances"))
566 Цикл — for (int32 Index = 0; Index < ClonerMeshBuilder.GetMeshInstanceCount(); Index++)
568   Если (ADynamicMeshActor* DynamicMeshActor = World->SpawnActor<ADynamicMeshActor>(ADynamicMeshActor::StaticClass(), ClonerTransform, SpawnParameters))
570     Объявляет — UDynamicMeshComponent* DynamicMeshComponent = DynamicMeshActor->GetDynamicMeshComponent();
572     Объявляет — FCEMeshBuilder::FCEMeshInstanceData MeshData;
573     Вызывает ClonerMeshBuilder.BuildDynamicMesh(Index, DynamicMeshComponent->GetDynamicMesh(), MeshData)
575     Вызывает DynamicMeshActor->SetActorTransform(MeshData.Transform)
577     Цикл — for (int32 MaterialIndex = 0; MaterialIndex < MeshData.MeshMaterials.Num(); MaterialIndex++)
579       Вызывает DynamicMeshComponent->SetMaterial(MaterialIndex, MeshData.MeshMaterials[MaterialIndex].Get())
582     Вызывает DynamicMeshActor->AttachToActor(GroupActor, FAttachmentTransformRules::KeepRelativeTransform)
584     Ветка препроцессора — #if WITH_EDITOR
585       Вызывает FActorLabelUtilities::SetActorLabelUnique(DynamicMeshActor, Owner->GetActorNameOrLabel() + TEXT("_DM_Instance"))
588     Вызывает NewActors.Add(DynamicMeshActor)
592 Возвращает NewActors
```

<a id="sym-860962"></a>

## UE::ClonerEffector::Conversion::ConvertClonerToInstancedStaticMeshes

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/CEClonerEffectorShared.cpp, строка 595 · function

```
TArray<AActor * > UE::ClonerEffector::Conversion::ConvertClonerToInstancedStaticMeshes(UCEClonerComponent * InCloner)
```

Границы Ctags с фрагментами · строки 595–733

```
597 Объявляет — TArray<AActor*> NewActors;
599 Если (!IsValid(InCloner))
601   Возвращает NewActors
604 Объявляет — UWorld* World = InCloner->GetWorld();
605 Объявляет — AActor* Owner = InCloner->GetOwner();
607 Если (!IsValid(World) || !IsValid(Owner) #if WITH_EDITOR || Owner->bIsEditorPreviewActor #endif )
614   Возвращает NewActors
617 Объявляет — FCEMeshBuilder ClonerMeshBuilder;
618 Объявляет — const FTransform ClonerTransform = InCloner->GetComponentTransform();
619 Если (!ClonerMeshBuilder.AppendComponent(InCloner, ClonerTransform))
621   Возвращает NewActors
624 Если (ClonerMeshBuilder.GetMeshInstanceCount() == 0)
626   Возвращает NewActors
629 Ветка препроцессора — #if WITH_EDITOR
630   Объявляет — UPackage* ClonerPackage = InCloner->GetPackage();
632   Если (!ClonerPackage)
634     Возвращает NewActors
637   Объявляет — FString PackagePath;
638   Если (!PickAssetPath(ClonerPackage->GetLoadedPath().GetPackageName(), PackagePath))
640     Возвращает NewActors
645 Объявляет — FActorSpawnParameters SpawnParameters;
646 Записывает в SpawnParameters.Owner значение Owner
647 Записывает в SpawnParameters.ObjectFlags значение InCloner->GetFlags()
648 Ветка препроцессора — #if WITH_EDITOR
649   Записывает в SpawnParameters.bTemporaryEditorActor значение false
653 Объявляет — AActor* GroupActor = World->SpawnActor<AActor>(SpawnParameters);
655 Если (!GroupActor)
657   Возвращает NewActors
660 Вызывает CreateRootComponent(GroupActor, USceneComponent::StaticClass(), ClonerTransform)
662 Ветка препроцессора — #if WITH_EDITOR
663   Вызывает FActorLabelUtilities::SetActorLabelUnique(GroupActor, Owner->GetActorNameOrLabel() + TEXT("_ISM_Instances"))
666 Перебор — for (uint32 MeshIndex : ClonerMeshBuilder.GetMeshIndexes())
668   Если (AActor* ISMActor = World->SpawnActor<AActor>(SpawnParameters))
670     Объявляет — UInstancedStaticMeshComponent* ISMComponent = Cast<UInstancedStaticMeshComponent>(CreateRootComponent(ISMActor, UInstancedStaticMeshComponent::StaticClass(), ClonerTransform));
672     Объявляет — UStaticMesh* StaticMesh = nullptr;
674     Ветка препроцессора — #if WITH_EDITOR
675       Объявляет — const FString AssetPath = PackagePath + TEXT("SM_") + Owner->GetActorNameOrLabel() + TEXT("_") + FString::FromInt(MeshIndex);
676       Записывает в StaticMesh значение CreateAssetPackage<UStaticMesh>(AssetPath)
677       Ветка препроцессора — #else
678         Записывает в StaticMesh значение NewObject<UStaticMesh>(ISMComponent)
681     Если (!StaticMesh)
683       Переходит к следующей итерации — continue;
686     Объявляет — TArray<FCEMeshBuilder::FCEMeshInstanceData> Instances;
687     Вызывает ClonerMeshBuilder.BuildStaticMesh(MeshIndex, StaticMesh, Instances)
689     Ветка препроцессора — #if WITH_EDITOR
691       Цикл — for (int32 Index = 0; Index < StaticMesh->GetNumSections(/** LOD */0); Index++)
693         Объявляет — UMaterialInterface* Material = StaticMesh->GetMaterial(Index);
695         Если (Material && !Material->IsAsset())
697           Записывает в Material значение nullptr
700         Вызывает StaticMesh->SetMaterial(Index, Material)
704     Вызывает ISMComponent->SetStaticMesh(StaticMesh)
706     Перебор — for (const FCEMeshBuilder::FCEMeshInstanceData& Instance : Instances)
708       Вызывает ISMComponent->AddInstance(Instance.Transform, /** WorldSpace */true)
711     Если (!Instances.IsEmpty())
713       Объявляет — constexpr int32 InstanceIndex = 0;
716       Цикл — for (int32 MaterialIndex = 0; MaterialIndex < Instances[InstanceIndex].MeshMaterials.Num(); MaterialIndex++)
718         Вызывает ISMComponent->SetMaterial(MaterialIndex, Instances[InstanceIndex].MeshMaterials[MaterialIndex].Get())
722     Вызывает ISMActor->AttachToActor(GroupActor, FAttachmentTransformRules::KeepRelativeTransform)
724     Ветка препроцессора — #if WITH_EDITOR
725       Вызывает FActorLabelUtilities::SetActorLabelUnique(ISMActor, Owner->GetActorNameOrLabel() + TEXT("_ISM_Instance"))
728     Вызывает NewActors.Add(ISMActor)
732 Возвращает NewActors
```

<a id="sym-860963"></a>

## UE::ClonerEffector::Conversion::CreateRootComponent

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/CEClonerEffectorShared.cpp, строка 735 · function

```
UActorComponent * UE::ClonerEffector::Conversion::CreateRootComponent(AActor * InActor,TSubclassOf<USceneComponent> InComponentClass,const FTransform & InWorldTransform)
```

Границы Ctags · строки 735–754

```
737 Объявляет — USceneComponent* const NewComponent = NewObject<USceneComponent>(InActor , InComponentClass.Get() , MakeUniqueObjectName(InActor, InComponentClass.Get(), InComponentClass->GetFName()) , RF_Transactional);
742 Вызывает InActor->SetRootComponent(NewComponent)
743 Вызывает InActor->AddInstanceComponent(NewComponent)
744 Вызывает NewComponent->OnComponentCreated()
745 Вызывает NewComponent->RegisterComponent()
747 Ветка препроцессора — #if WITH_EDITOR
748   Вызывает InActor->RerunConstructionScripts()
751 Вызывает NewComponent->SetWorldTransform(InWorldTransform)
753 Возвращает NewComponent
```

<a id="sym-860964"></a>

## UE::ClonerEffector::Conversion::PickAssetPath

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/CEClonerEffectorShared.cpp, строка 757 · function

```
bool UE::ClonerEffector::Conversion::PickAssetPath(const FString & InDefaultPath,FString & OutPickedPath)
```

Границы Ctags · строки 757–771

```
759 Объявляет — TSharedPtr<SDlgPickPath> DialogWidget = SNew(SDlgPickPath) .Title(LOCTEXT("PickAssetsLocation", "Choose Asset(s) Location")) .DefaultPath(FText::FromString(InDefaultPath));
763 Если (DialogWidget->ShowModal() != EAppReturnType::Ok)
765   Записывает в OutPickedPath значение TEXT("")
766   Возвращает false
769 Записывает в OutPickedPath значение DialogWidget->GetPath().ToString() + TEXT("/")
770 Возвращает true
```

<a id="sym-860965"></a>

## UE::ClonerEffector::Conversion::CreateAssetPackage

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/CEClonerEffectorShared.cpp, строка 773 · function

```
UObject * UE::ClonerEffector::Conversion::CreateAssetPackage(TSubclassOf<UObject> InAssetClass,const FString & InAssetPath)
```

Границы Ctags · строки 773–812

```
775 Если (!IsValid(InAssetClass.Get()) || InAssetPath.IsEmpty())
777   Возвращает nullptr
780 Объявляет — FString PackageName = FPackageName::ObjectPathToPackageName(InAssetPath);
781 Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::LoadModuleChecked<FAssetToolsModule>("AssetTools");
783 Объявляет — FString AssetName;
784 Вызывает AssetToolsModule.Get().CreateUniqueAssetName(PackageName, TEXT(""), PackageName, AssetName)
786 Объявляет — FString UserPackageName = InAssetPath;
787 Объявляет — FName UserAssetName(*FPackageName::GetLongPackageAssetName(UserPackageName));
790 Если (UserAssetName.IsNone())
793   Записывает в UserPackageName значение PackageName
794   Записывает в UserAssetName значение *AssetName
798 Объявляет — UPackage* Package = CreatePackage(*UserPackageName);
800 Если (!Package)
802   Возвращает nullptr
806 Объявляет — UObject* AssetObject = NewObject<UObject>(Package, InAssetClass.Get(), UserAssetName, RF_Public | RF_Standalone);
809 Вызывает FAssetRegistryModule::AssetCreated(AssetObject)
811 Возвращает AssetObject
```

<a id="sym-860966"></a>

## DEFINE_LOG_CATEGORY

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/CEModule.cpp, строка 8 · prototype

```
DEFINE_LOG_CATEGORY(LogCECloner)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-860967"></a>

## DEFINE_LOG_CATEGORY

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/CEModule.cpp, строка 9 · prototype

```
DEFINE_LOG_CATEGORY(LogCEEffector)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-860968"></a>

## FCEClonerAttachmentItem::CheckBoundsChanged

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Attachments/CEClonerAttachmentItem.cpp, строка 13 · function

```
bool FCEClonerAttachmentItem::CheckBoundsChanged(bool bInUpdate)
```

AST · строки 13–33

```
15 Объявляет — bool bChanged = false;
17 Если (ItemActor.IsValid())
19   Объявляет — const FBox LocalBounds = GetAttachmentBounds();
20   Объявляет — const FVector ActorOrigin = LocalBounds.GetCenter();
21   Объявляет — const FVector ActorExtent = LocalBounds.GetExtent();
23   Записывает в bChanged значение !ActorOrigin.Equals(Origin) || !ActorExtent.Equals(Extent)
25   Если (bInUpdate)
27     Записывает в Origin значение ActorOrigin
28     Записывает в Extent значение ActorExtent
32 Возвращает bChanged
```

<a id="sym-860969"></a>

## FCEClonerAttachmentItem::GetBakedMeshBounds

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Attachments/CEClonerAttachmentItem.cpp, строка 35 · function

```
FBox FCEClonerAttachmentItem::GetBakedMeshBounds() const
```

AST · строки 35–46

```
37 Объявляет — FBox Bounds(ForceInitToZero);
38 Если (BakedMesh)
40   Вызывает BakedMesh->ProcessMesh([&Bounds](const FDynamicMesh3& InMesh) { Bounds = static_cast<FBox>(InMesh.GetBounds(/** Parallel */true)); })
45 Возвращает Bounds
```

<a id="sym-860970"></a>

## FCEClonerAttachmentItem::GetBakedMeshBounds::__anona7b1386e0102

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Attachments/CEClonerAttachmentItem.cpp, строка 41 · function

```
FCEClonerAttachmentItem::GetBakedMeshBounds::__anona7b1386e0102(const FDynamicMesh3& InMesh)
```

Лямбда AST · строки 41–43

```
40 Захват лямбды — [&Bounds]
42 Записывает в Bounds значение static_cast<FBox>(InMesh.GetBounds(/** Parallel */true))
```

<a id="sym-860971"></a>

## FCEClonerAttachmentItem::GetAttachmentBounds

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Attachments/CEClonerAttachmentItem.cpp, строка 48 · function

```
FBox FCEClonerAttachmentItem::GetAttachmentBounds() const
```

AST · строки 48–70

```
50 Объявляет — FBox Bounds(ForceInitToZero);
51 Если (const AActor* Actor = ItemActor.Get())
53   Объявляет — TArray<UPrimitiveComponent*> PrimitiveComponents;
54   Вызывает Actor->GetComponents(PrimitiveComponents, /** IncludeChildren */false)
56   Перебор — for (const UPrimitiveComponent* Component : PrimitiveComponents)
58     Если (Component && Component->IsRegistered() && !Component->IsVisualizationComponent())
62       Объявляет — FTransform ComponentToActorTransform = Component->GetComponentTransform().GetRelativeTransform(Actor->GetActorTransform());
63       Объявляет — FBoxSphereBounds ComponentBounds = Component->CalcBounds(ComponentToActorTransform);
65       Обновляет Bounds операцией += с ComponentBounds.GetBox()
69 Возвращает Bounds
```

<a id="sym-860972"></a>

## FCEClonerAttachmentItem::CheckMaterialsChanged

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Attachments/CEClonerAttachmentItem.cpp, строка 73 · function

```
bool FCEClonerAttachmentItem::CheckMaterialsChanged(bool bInUpdate,TArray<TWeakObjectPtr<UMaterialInterface>> * OutInvalidMaterials)
```

AST · строки 73–134

```
75 Объявляет — using namespace UE::ClonerEffector::Utilities;
77 Объявляет — bool bMaterialChanged = false;
79 Если (const AActor* Actor = ItemActor.Get())
81   Объявляет — TArray<UPrimitiveComponent*> PrimitiveComponents;
82   Вызывает Actor->GetComponents(PrimitiveComponents, /** IncludeChildrenActors */false)
84   Объявляет — int32 MatIdx = 0;
85   Объявляет — TArray<TWeakObjectPtr<UMaterialInterface>> NewMaterials;
86   Вызывает NewMaterials.Reserve(PrimitiveComponents.Num())
87   Объявляет — UMaterialInterface* DefaultMaterial = LoadObject<UMaterialInterface>(nullptr, UCEClonerEffectorSettings::DefaultMaterialPath);
89   Если (OutInvalidMaterials)
91     Вызывает OutInvalidMaterials->Empty()
94   Перебор — for (UPrimitiveComponent* PrimitiveComponent : PrimitiveComponents)
96     Если (!PrimitiveComponent || !FCEMeshBuilder::HasAnyGeometry(PrimitiveComponent))
98       Переходит к следующей итерации — continue;
101     Цикл — for (int32 MatIndex = 0; MatIndex < PrimitiveComponent->GetNumMaterials(); MatIndex++)
103       Объявляет — UMaterialInterface* PreviousMaterial = PrimitiveComponent->GetMaterial(MatIndex);
104       Объявляет — UMaterialInterface* NewMaterial = PreviousMaterial;
106       Если (FilterSupportedMaterial(NewMaterial, DefaultMaterial) && OutInvalidMaterials)
108         Вызывает OutInvalidMaterials->Add(PreviousMaterial)
111       Если (!BakedMaterials.IsValidIndex(MatIdx) || BakedMaterials[MatIdx] != NewMaterial)
114         Записывает в bMaterialChanged значение true
117       Вызывает NewMaterials.Add(NewMaterial)
118       Операция — MatIdx++
122   Если (bInUpdate)
124     Если (NewMaterials.Num() != BakedMaterials.Num())
126       Записывает в MeshStatus значение ECEClonerAttachmentStatus::Outdated
129     Записывает в BakedMaterials значение NewMaterials
133 Возвращает bMaterialChanged
```

<a id="sym-860973"></a>

## FCEClonerAttachmentRootItem::FCEClonerAttachmentRootItem

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Attachments/CEClonerAttachmentRootItem.cpp, строка 6 · function

```
FCEClonerAttachmentRootItem::FCEClonerAttachmentRootItem(AActor * InActor)
```

AST · строки 6–9

```
7 Инициализирует — : RootActor(InActor)
8 Пустое тело функции.
```

<a id="sym-860974"></a>

## FCEClonerAttachmentTree::SetAttachmentRoot

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Attachments/CEClonerAttachmentTree.cpp, строка 12 · function

```
void FCEClonerAttachmentTree::SetAttachmentRoot(AActor * InActor)
```

AST · строки 12–16

```
14 Записывает в AttachmentRoot значение InActor
15 Вызывает MarkAttachmentOutdated()
```

<a id="sym-860975"></a>

## FCEClonerAttachmentTree::GetAttachmentRoot

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Attachments/CEClonerAttachmentTree.cpp, строка 18 · function

```
AActor * FCEClonerAttachmentTree::GetAttachmentRoot() const
```

AST · строки 18–21

```
20 Возвращает AttachmentRoot
```

<a id="sym-860976"></a>

## FCEClonerAttachmentTree::SetBehaviorImplementation

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Attachments/CEClonerAttachmentTree.cpp, строка 23 · function

```
void FCEClonerAttachmentTree::SetBehaviorImplementation(const TSharedRef<ICEClonerAttachmentTreeBehavior> & InImplementation)
```

AST · строки 23–49

```
25 Если (BehaviorImplementation.IsValid())
27   Объявляет — TArray<AActor*> ActorsToDetach;
28   Вызывает ForEachAttachment([this, &ActorsToDetach](AActor* InActor, FCEClonerAttachmentItem& InAttachment) { ActorsToDetach.Add(InActor); return true; })
34   Перебор — for (AActor* const Actor : ActorsToDetach)
36     Вызывает DetachItem(Actor)
39   Вызывает BehaviorImplementation->OnDeactivation(*this)
42 Записывает в BehaviorImplementation значение InImplementation
44 Если (BehaviorImplementation.IsValid())
46   Вызывает BehaviorImplementation->OnActivation(*this)
47   Вызывает MarkAttachmentOutdated()
```

<a id="sym-860977"></a>

## FCEClonerAttachmentTree::SetBehaviorImplementation::__anon3400208f0102

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Attachments/CEClonerAttachmentTree.cpp, строка 29 · function

```
FCEClonerAttachmentTree::SetBehaviorImplementation::__anon3400208f0102(AActor* InActor, FCEClonerAttachmentItem& InAttachment)
```

Лямбда AST · строки 29–32

```
28 Захват лямбды — [this, &ActorsToDetach]
30 Вызывает ActorsToDetach.Add(InActor)
31 Возвращает true
```

<a id="sym-860978"></a>

## FCEClonerAttachmentTree::Cleanup

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Attachments/CEClonerAttachmentTree.cpp, строка 51 · function

```
void FCEClonerAttachmentTree::Cleanup()
```

AST · строки 51–58

```
53 Если (BehaviorImplementation.IsValid())
55   Вызывает BehaviorImplementation->OnDeactivation(*this)
56   Вызывает BehaviorImplementation.Reset()
```

<a id="sym-860979"></a>

## FCEClonerAttachmentTree::Reset

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Attachments/CEClonerAttachmentTree.cpp, строка 60 · function

```
void FCEClonerAttachmentTree::Reset()
```

AST · строки 60–66

```
62 Вызывает ItemAttachmentMap.Reset()
63 Вызывает RootItemAttachments.Reset()
64 Вызывает DirtyItemAttachments.Reset()
65 Записывает в Status значение ECEClonerAttachmentStatus::Outdated
```

<a id="sym-860980"></a>

## FCEClonerAttachmentTree::MarkAttachmentOutdated

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Attachments/CEClonerAttachmentTree.cpp, строка 68 · function

```
void FCEClonerAttachmentTree::MarkAttachmentOutdated()
```

AST · строки 68–74

```
70 Если (Status == ECEClonerAttachmentStatus::Updated)
72   Записывает в Status значение ECEClonerAttachmentStatus::Outdated
```

<a id="sym-860981"></a>

## FCEClonerAttachmentTree::MarkCacheOutdated

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Attachments/CEClonerAttachmentTree.cpp, строка 76 · function

```
void FCEClonerAttachmentTree::MarkCacheOutdated(AActor * InActor)
```

AST · строки 76–82

```
78 Если (BehaviorImplementation.IsValid())
80   Вызывает BehaviorImplementation->InvalidateMesh(*this, InActor)
```

<a id="sym-860982"></a>

## FCEClonerAttachmentTree::UpdateAttachments

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Attachments/CEClonerAttachmentTree.cpp, строка 84 · function

```
bool FCEClonerAttachmentTree::UpdateAttachments(bool bInReset)
```

AST с фрагментами · строки 84–111

```
86 Если (!IsValid(AttachmentRoot) || !BehaviorImplementation.IsValid() || Status == ECEClonerAttachmentStatus::Updating)
90   Возвращает false
93 Если (bInReset)
95   Вызывает Reset()
96   Записывает в Status значение ECEClonerAttachmentStatus::Outdated
99 Если (Status != ECEClonerAttachmentStatus::Outdated)
101   Возвращает false
104 Обновляет UE_LOGF(LogCECloner, Verbose, "%ls : updating attachment tree", *AttachmentRoot->GetActorNameOrLabel()) операцией Status = с ECEClonerAttachmentStatus::Updating
107 Объявляет — const bool bResult = UpdateAttachmentsInternal();
108 Записывает в Status значение ECEClonerAttachmentStatus::Updated
110 Возвращает bResult
```

<a id="sym-860983"></a>

## FCEClonerAttachmentTree::FindRootActor

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Attachments/CEClonerAttachmentTree.cpp, строка 113 · function

```
AActor * FCEClonerAttachmentTree::FindRootActor(AActor * InActor)
```

AST · строки 113–131

```
115 Если (InActor == nullptr)
117   Возвращает nullptr
120 Если (const FCEClonerAttachmentItem* Item = ItemAttachmentMap.Find(InActor))
122   Если (Item->bRootItem)
124     Возвращает Item->ItemActor.Get()
127   Возвращает FindRootActor(Item->ParentActor.Get())
130 Возвращает nullptr
```

<a id="sym-860984"></a>

## FCEClonerAttachmentTree::FindRootItem

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Attachments/CEClonerAttachmentTree.cpp, строка 133 · function

```
FCEClonerAttachmentRootItem * FCEClonerAttachmentTree::FindRootItem(AActor * InActor)
```

AST · строки 133–141

```
135 Если (AActor* RootActor = FindRootActor(InActor))
137   Возвращает RootItemAttachments.FindByKey(RootActor)
140 Возвращает nullptr
```

<a id="sym-860985"></a>

## FCEClonerAttachmentTree::GetRootActors

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Attachments/CEClonerAttachmentTree.cpp, строка 143 · function

```
TArray<AActor * > FCEClonerAttachmentTree::GetRootActors() const
```

AST · строки 143–151

```
145 Объявляет — TArray<AActor*> Actors;
146 Вызывает Algo::Transform(RootItemAttachments, Actors, [](const FCEClonerAttachmentRootItem& InRootAttachment)->AActor* { return InRootAttachment.RootActor.Get(); })
150 Возвращает Actors
```

<a id="sym-860986"></a>

## FCEClonerAttachmentTree::GetRootActors::__anon3400208f0202

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Attachments/CEClonerAttachmentTree.cpp, строка 147 · function

```
AActor * FCEClonerAttachmentTree::GetRootActors::__anon3400208f0202(const FCEClonerAttachmentRootItem& InRootAttachment)
```

Лямбда AST · строки 147–149

```
146 Захват лямбды — []
148 Возвращает InRootAttachment.RootActor.Get()
```

<a id="sym-860987"></a>

## FCEClonerAttachmentTree::ForEachAttachment

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Attachments/CEClonerAttachmentTree.cpp, строка 153 · function

```
void FCEClonerAttachmentTree::ForEachAttachment(const TFunctionRef<bool (AActor *,FCEClonerAttachmentItem &)> & InFunctor)
```

AST · строки 153–165

```
155 Цикл — for (TMap<TWeakObjectPtr<AActor>, FCEClonerAttachmentItem>::TIterator It(ItemAttachmentMap); It; ++It)
157   Если (AActor* Actor = It->Key.Get())
159     Если (!InFunctor(Actor, It->Value))
161       Завершает вызов без значения
```

<a id="sym-860988"></a>

## FCEClonerAttachmentTree::DetachItem

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Attachments/CEClonerAttachmentTree.cpp, строка 167 · function

```
void FCEClonerAttachmentTree::DetachItem(AActor * InActor)
```

AST · строки 167–173

```
169 Если (FCEClonerAttachmentItem* Item = ItemAttachmentMap.Find(InActor))
171   Вызывает DetachItem(*Item)
```

<a id="sym-860989"></a>

## FCEClonerAttachmentTree::IsCacheAvailable

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Attachments/CEClonerAttachmentTree.cpp, строка 175 · function

```
bool FCEClonerAttachmentTree::IsCacheAvailable(bool bInAllowInvalid) const
```

AST · строки 175–199

```
178 Перебор — for (const FCEClonerAttachmentRootItem& RootItem : RootItemAttachments)
180   Объявляет — const UStaticMesh* BakedMesh = RootItem.MergedBakedMesh.Get();
182   Если (!IsValid(BakedMesh))
184     Если (!bInAllowInvalid)
186       Возвращает false
189     Переходит к следующей итерации — continue;
192   Если (BakedMesh->HasAnyInternalFlags(EInternalObjectFlags_AsyncLoading))
194     Возвращает false
198 Возвращает true
```

<a id="sym-860990"></a>

## FCEClonerAttachmentTree::GetAttachments

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Attachments/CEClonerAttachmentTree.cpp, строка 201 · function

```
void FCEClonerAttachmentTree::GetAttachments(AActor * InActor,TArray<const FCEClonerAttachmentItem * > & OutAttachmentItems,bool bInRecurse) const
```

AST · строки 201–224

```
203 Если (!InActor)
205   Завершает вызов без значения
208 Объявляет — const FCEClonerAttachmentItem* AttachmentItem = ItemAttachmentMap.Find(InActor);
210 Если (!AttachmentItem)
212   Завершает вызов без значения
215 Вызывает OutAttachmentItems.Add(AttachmentItem)
217 Если (bInRecurse)
219   Перебор — for (const TWeakObjectPtr<AActor>& ChildActor : AttachmentItem->ChildrenActors)
221     Вызывает GetAttachments(ChildActor.Get(), OutAttachmentItems, bInRecurse)
```

<a id="sym-860991"></a>

## FCEClonerAttachmentTree::GetAttachmentBounds

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Attachments/CEClonerAttachmentTree.cpp, строка 226 · function

```
FBox FCEClonerAttachmentTree::GetAttachmentBounds(AActor * InActor,bool bInIncludeChildren) const
```

AST с фрагментами · строки 226–260

```
228 Объявляет — TArray<const FCEClonerAttachmentItem*> Attachments;
229 Вызывает GetAttachments(InActor, Attachments, bInIncludeChildren)
231 Объявляет — FBox Bounds(ForceInitToZero);
232 Объявляет — const FTransform ActorTransform = InActor->GetActorTransform();
233 Перебор — for (const FCEClonerAttachmentItem* Attachment : Attachments)
235   Если (const AActor* Actor = Attachment->ItemActor.Get())
237     Объявляет — TArray<UPrimitiveComponent*> PrimitiveComponents;
238     Вызывает Actor->GetComponents(PrimitiveComponents, /** IncludeChildren */false)
240     Перебор — for (const UPrimitiveComponent* Component : PrimitiveComponents)
242       Если (Component && Component->IsRegistered() #if WITH_EDITOR && !Component->IsVisualizationComponent() #endif )
249         Объявляет — FTransform ComponentToActorTransform = Component->GetComponentTransform().GetRelativeTransform(ActorTransform);
250         Объявляет — FBoxSphereBounds ComponentBounds = Component->CalcBounds(ComponentToActorTransform);
252         Обновляет Bounds операцией += с ComponentBounds.GetBox()
253         Записывает в Bounds.IsValid значение true
259 Возвращает Bounds
```

<a id="sym-860992"></a>

## FCEClonerAttachmentTree::GetRootCachedMeshSize

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Attachments/CEClonerAttachmentTree.cpp, строка 263 · function

```
TOptional<FVector> FCEClonerAttachmentTree::GetRootCachedMeshSize(AActor * InActor) const
```

AST · строки 263–276

```
265 Объявляет — TOptional<FVector> MeshSize;
266 Объявляет — const FCEClonerAttachmentRootItem* RootItem = RootItemAttachments.FindByKey(InActor);
268 Если (!RootItem || !RootItem->MergedBakedMesh.Get())
270   Возвращает MeshSize
273 Записывает в MeshSize значение RootItem->MeshSize
275 Возвращает MeshSize
```

<a id="sym-860993"></a>

## FCEClonerAttachmentTree::UpdateAttachmentsInternal

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Attachments/CEClonerAttachmentTree.cpp, строка 279 · function

```
bool FCEClonerAttachmentTree::UpdateAttachmentsInternal()
```

AST · строки 279–376

```
282 Перебор — for (TPair<TWeakObjectPtr<AActor>, FCEClonerAttachmentItem>& AttachmentPair : ItemAttachmentMap)
284   Записывает в AttachmentPair.Value.Status значение ECEClonerAttachmentStatus::Invalid
288 Объявляет — TArray<AActor*> RootChildren;
289 Вызывает BehaviorImplementation->GetOrderedChildrenActors(*this, AttachmentRoot, RootChildren)
291 Объявляет — TArray<FCEClonerAttachmentRootItem> NewRootItems;
292 Вызывает NewRootItems.Reserve(RootChildren.Num())
293 Цикл — for (int32 RootIdx = 0; RootIdx < RootChildren.Num(); RootIdx++)
295   Объявляет — AActor* RootChild = RootChildren[RootIdx];
297   Если (!IsValid(RootChild))
299     Переходит к следующей итерации — continue;
302   Объявляет — const FTransform RootTransform = RootChild->GetActorTransform();
303   Вызывает UpdateAttachment(RootChild, nullptr, RootTransform)
306   Если (const FCEClonerAttachmentRootItem* RootItem = RootItemAttachments.FindByKey(RootChild))
308     Объявляет — const int32 OldIdx = RootItemAttachments.Find(*RootItem);
311     Если (RootIdx != OldIdx)
313       Записывает в bItemAttachmentsDirty значение true
316     Вызывает NewRootItems.Add(*RootItem)
318   Иначе
320     Объявляет — FCEClonerAttachmentRootItem NewRootItem(RootChild);
321     Вызывает NewRootItems.Add(NewRootItem)
326 Если (RootItemAttachments.Num() != NewRootItems.Num())
328   Записывает в bItemAttachmentsDirty значение true
332 Объявляет — TArray<TWeakObjectPtr<AActor>> ClonedActors;
333 Вызывает ItemAttachmentMap.GenerateKeyArray(ClonedActors)
334 Перебор — for (const TWeakObjectPtr<AActor>& ClonedActorWeak : ClonedActors)
336   Объявляет — FCEClonerAttachmentItem* ClonedItem = ItemAttachmentMap.Find(ClonedActorWeak);
338   Если (!ClonedItem)
340     Переходит к следующей итерации — continue;
343   Объявляет — AActor* ClonedActor = ClonedActorWeak.Get();
345   Если (ClonedItem->Status == ECEClonerAttachmentStatus::Invalid)
347     Вызывает DetachItem(*ClonedItem)
349   Иначе
349     Если (ClonedItem->Status == ECEClonerAttachmentStatus::Outdated)
351       Если (ClonedItem->MeshStatus == ECEClonerAttachmentStatus::Outdated)
353         Вызывает DirtyItemAttachments.Add(ClonedItem->ItemActor)
354         Вызывает BehaviorImplementation->InvalidateMesh(*this, ClonedActor)
357       Записывает в bItemAttachmentsDirty значение true
358       Записывает в ClonedItem->Status значение ECEClonerAttachmentStatus::Updated
363 Если (ClonedActors.Num() != ItemAttachmentMap.Num())
365   Записывает в bItemAttachmentsDirty значение true
368 Если (!DirtyItemAttachments.IsEmpty())
370   Записывает в bItemAttachmentsDirty значение true
373 Записывает в RootItemAttachments значение NewRootItems
375 Возвращает bItemAttachmentsDirty
```

<a id="sym-860994"></a>

## FCEClonerAttachmentTree::UpdateAttachment

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Attachments/CEClonerAttachmentTree.cpp, строка 378 · function

```
void FCEClonerAttachmentTree::UpdateAttachment(AActor * InActor,AActor * InParent,const FTransform & InActorTransform)
```

AST · строки 378–498

```
380 Если (!IsValid(InActor))
382   Завершает вызов без значения
385 Объявляет — TArray<AActor*> ChildrenActors;
386 Вызывает BehaviorImplementation->GetOrderedChildrenActors(*this, InActor, ChildrenActors)
388 Объявляет — const FTransform ActorTransform = InActor->GetActorTransform().GetRelativeTransform(InActorTransform);
390 Объявляет — FCEClonerAttachmentItem* AttachmentItem = ItemAttachmentMap.Find(InActor);
392 Если (!AttachmentItem)
394   Записывает в AttachmentItem значение &ItemAttachmentMap.Add(InActor, FCEClonerAttachmentItem())
395   Записывает в AttachmentItem->ItemActor значение InActor
396   Записывает в AttachmentItem->MeshStatus значение ECEClonerAttachmentStatus::Outdated
397   Записывает в AttachmentItem->Status значение ECEClonerAttachmentStatus::Outdated
399 Иначе
401   Записывает в AttachmentItem->Status значение ECEClonerAttachmentStatus::Updated
404 Если (AttachmentItem)
407   Объявляет — const bool bIsRoot = InParent == nullptr;
408   Если (AttachmentItem->bRootItem != bIsRoot)
410     Вызывает BehaviorImplementation->InvalidateMesh(*this, InActor)
411     Записывает в AttachmentItem->bRootItem значение bIsRoot
412     Записывает в AttachmentItem->Status значение ECEClonerAttachmentStatus::Outdated
416   Если (AttachmentItem->ParentActor.Get() != InParent)
418     Вызывает BehaviorImplementation->InvalidateMesh(*this, InParent)
419     Вызывает BehaviorImplementation->InvalidateMesh(*this, AttachmentItem->ParentActor.Get())
420     Записывает в AttachmentItem->ParentActor значение InParent
421     Записывает в AttachmentItem->Status значение ECEClonerAttachmentStatus::Outdated
425   Если (!ActorTransform.Equals(AttachmentItem->ActorTransform))
428     Если (!bIsRoot)
430       Вызывает BehaviorImplementation->InvalidateMesh(*this, InActor)
432     Записывает в AttachmentItem->ActorTransform значение ActorTransform
433     Записывает в AttachmentItem->Status значение ECEClonerAttachmentStatus::Outdated
436   Ветка препроцессора — #if WITH_EDITOR
438     Если (AttachmentItem->CheckBoundsChanged(/** CheckAndUpdate */true) && AttachmentItem->bSetupDone)
440       Вызывает BehaviorImplementation->InvalidateMesh(*this, InActor)
441       Записывает в AttachmentItem->Status значение ECEClonerAttachmentStatus::Outdated
445     Объявляет — TArray<TWeakObjectPtr<UMaterialInterface>> UnsupportedMaterials;
446     Если (AttachmentItem->CheckMaterialsChanged(/** CheckAndUpdate */true, &UnsupportedMaterials))
449       Если (!UnsupportedMaterials.IsEmpty())
451         Если (UCEClonerSubsystem* ClonerSubsystem = UCEClonerSubsystem::Get())
453           Вызывает ClonerSubsystem->FireMaterialWarning(AttachmentRoot, InActor, UnsupportedMaterials)
457       Вызывает BehaviorImplementation->UpdateMesh(*this, InActor)
459       Если (AttachmentItem->bSetupDone)
461         Записывает в AttachmentItem->Status значение ECEClonerAttachmentStatus::Outdated
466     Если (!AttachmentItem->BakedMesh && AttachmentItem->bSetupDone)
468       Записывает в AttachmentItem->MeshStatus значение ECEClonerAttachmentStatus::Outdated
469       Записывает в AttachmentItem->Status значение ECEClonerAttachmentStatus::Outdated
473   Если (AttachmentItem->ChildrenActors.Num() != ChildrenActors.Num())
475     Вызывает BehaviorImplementation->InvalidateMesh(*this, InActor)
478   Вызывает AttachmentItem->ChildrenActors.Empty(ChildrenActors.Num())
479   Вызывает Algo::Transform(ChildrenActors, AttachmentItem->ChildrenActors, [](AActor* InActor) { return InActor; } )
486   Перебор — for (AActor* ChildActor : ChildrenActors)
488     Вызывает UpdateAttachment(ChildActor, InActor, InActorTransform)
491   Если (!AttachmentItem->bSetupDone)
493     Записывает в AttachmentItem->bSetupDone значение true
494     Вызывает BehaviorImplementation->OnItemAttached(*this, *AttachmentItem)
495     Вызывает OnItemAttachedDelegate.ExecuteIfBound(InActor, *AttachmentItem)
```

<a id="sym-860995"></a>

## FCEClonerAttachmentTree::UpdateAttachment::__anon3400208f0302

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Attachments/CEClonerAttachmentTree.cpp, строка 481 · function

```
FCEClonerAttachmentTree::UpdateAttachment::__anon3400208f0302(AActor* InActor)
```

Лямбда AST · строки 481–483

```
480 Захват лямбды — []
482 Возвращает InActor
```

<a id="sym-860996"></a>

## FCEClonerAttachmentTree::DetachItem

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Attachments/CEClonerAttachmentTree.cpp, строка 500 · function

```
void FCEClonerAttachmentTree::DetachItem(FCEClonerAttachmentItem & InItem)
```

AST · строки 500–508

```
502 Объявляет — AActor* Actor = InItem.ItemActor.Get(/** EvenIfPendingKill */true);
503 Вызывает BehaviorImplementation->InvalidateMesh(*this, Actor)
504 Вызывает BehaviorImplementation->OnItemDetached(*this, InItem)
505 Вызывает OnItemDetachedDelegate.ExecuteIfBound(Actor, InItem)
506 Вызывает ItemAttachmentMap.Remove(Actor)
507 Записывает в bItemAttachmentsDirty значение true
```

<a id="sym-860997"></a>

## FCEClonerAttachmentGroupBehavior::OnActivation

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Attachments/CEClonerAttachmentTreeBehavior.cpp, строка 21 · function

```
void FCEClonerAttachmentGroupBehavior::OnActivation(FCEClonerAttachmentTree & InTree)
```

AST · строки 21–81

```
23 Объявляет — const AActor* AttachmentRoot = InTree.GetAttachmentRoot();
25 Если (AttachmentRoot)
27   Если (const UWorld* World = AttachmentRoot->GetWorld())
29     Записывает в WorldActorDestroyedDelegate значение World->AddOnActorDestroyedHandler(FOnActorDestroyed::FDelegate::CreateSPLambda(this, [this, &InTree](AActor* InActor) { OnWorldActorDestroyed(InTree, InActor); }))
36 Вызывает USceneComponent::MarkRenderStateDirtyEvent.AddSPLambda(this, [this, &InTree](UActorComponent& InComponent) { OnCheckMaterialChanged(InTree, InComponent.GetOwner()); #if WITH_EDITOR OnRenderStateDirty(InTree, InComponent); #endif })
45 Ветка препроцессора — #if WITH_EDITOR
46   Вызывает FCoreUObjectDelegates::OnObjectPropertyChanged.AddSPLambda(this, [this, &InTree](UObject* InObject, FPropertyChangedEvent& InEvent) { OnCheckMaterialChanged(InTree, InObject); })
51   Вызывает UMaterial::OnMaterialCompilationFinished().AddSPLambda(this, [this, &InTree](UMaterialInterface* InMaterial) { OnCheckMaterialChanged(InTree, InMaterial); })
56   Объявляет — UCEClonerSubsystem* ClonerSubsystem = UCEClonerSubsystem::Get();
57   Если (!!AttachmentRoot && !!ClonerSubsystem)
59     Если (const TSharedPtr<ICEClonerSceneTreeCustomResolver> CustomSceneTreeResolver = ClonerSubsystem->FindCustomLevelSceneTreeResolver(AttachmentRoot->GetLevel()))
61       Вызывает CustomSceneTreeResolver->OnActorHierarchyChanged().AddSPLambda(this, [this, &InTree](AActor* InActor) { OnLevelHierarchyChanged(InTree, InActor); })
68   Если (GEngine)
70     Вызывает GEngine->OnLevelActorAttached().AddSPLambda(this, [this, &InTree](AActor* InActor, const AActor* InParent) { OnLevelHierarchyChanged(InTree, InActor); })
75     Вызывает GEngine->OnLevelActorDetached().AddSPLambda(this, [this, &InTree](AActor* InActor, const AActor* InParent) { OnLevelHierarchyChanged(InTree, InActor); })
```

<a id="sym-860998"></a>

## FCEClonerAttachmentGroupBehavior::OnActivation::__anon41d24d1f0102

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Attachments/CEClonerAttachmentTreeBehavior.cpp, строка 30 · function

```
FCEClonerAttachmentGroupBehavior::OnActivation::__anon41d24d1f0102(AActor* InActor)
```

Лямбда AST · строки 30–32

```
29 Захват лямбды — [this, &InTree]
31 Вызывает OnWorldActorDestroyed(InTree, InActor)
```

<a id="sym-860999"></a>

## FCEClonerAttachmentGroupBehavior::OnActivation::__anon41d24d1f0202

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Attachments/CEClonerAttachmentTreeBehavior.cpp, строка 37 · function

```
FCEClonerAttachmentGroupBehavior::OnActivation::__anon41d24d1f0202(UActorComponent& InComponent)
```

Лямбда AST · строки 37–43

```
36 Захват лямбды — [this, &InTree]
38 Вызывает OnCheckMaterialChanged(InTree, InComponent.GetOwner())
40 Ветка препроцессора — #if WITH_EDITOR
41   Вызывает OnRenderStateDirty(InTree, InComponent)
```

<a id="sym-861000"></a>

## FCEClonerAttachmentGroupBehavior::OnActivation::__anon41d24d1f0302

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/Private/Cloner/Attachments/CEClonerAttachmentTreeBehavior.cpp, строка 47 · function

```
FCEClonerAttachmentGroupBehavior::OnActivation::__anon41d24d1f0302(UObject* InObject, FPropertyChangedEvent& InEvent)
```

Лямбда AST · строки 47–49

```
46 Захват лямбды — [this, &InTree]
48 Вызывает OnCheckMaterialChanged(InTree, InObject)
```

