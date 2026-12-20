# Записи 1064001–1065000

[По модулям](README.md) · [Предыдущий том](symbols-1064.md) · [Следующий том](symbols-1066.md)

<a id="sym-1064001"></a>

## FCameraCutTrackEditor::OnLockCameraClicked

Source/Editor/MovieSceneTools/Private/TrackEditors/CameraCutTrackEditor.h, строка 110 · prototype

```
void FCameraCutTrackEditor::OnLockCameraClicked(ECheckBoxState CheckBoxState)
```

[Разбор связанной реализации](symbols-1064.md#sym-1063970)

Комментарий исходника

```
Delegate for locked camera button
```

<a id="sym-1064002"></a>

## FCameraCutTrackEditor::ToggleLockCamera

Source/Editor/MovieSceneTools/Private/TrackEditors/CameraCutTrackEditor.h, строка 113 · prototype

```
void FCameraCutTrackEditor::ToggleLockCamera()
```

[Разбор связанной реализации](symbols-1064.md#sym-1063971)

Комментарий исходника

```
Toggle the state of the camera lock
```

<a id="sym-1064003"></a>

## FCameraCutTrackEditor::GetLockCameraToolTip

Source/Editor/MovieSceneTools/Private/TrackEditors/CameraCutTrackEditor.h, строка 116 · prototype

```
FText FCameraCutTrackEditor::GetLockCameraToolTip() const
```

[Разбор связанной реализации](symbols-1064.md#sym-1063972)

Комментарий исходника

```
Delegate for camera button lock tooltip
```

<a id="sym-1064004"></a>

## FCameraShakeSourceShakeSection::FCameraShakeSourceShakeSection

Source/Editor/MovieSceneTools/Private/TrackEditors/CameraShakeSourceShakeTrackEditor.cpp, строка 94 · function

```
FCameraShakeSourceShakeSection::FCameraShakeSourceShakeSection(const TSharedPtr<ISequencer> InSequencer,UMovieSceneCameraShakeSourceShakeSection & InSection,const FGuid & InObjectBinding)
```

AST · строки 94–96

```
95 Инициализирует — : FCameraShakeSectionBase(InSequencer, InSection, InObjectBinding)
96 Пустое тело функции.
```

<a id="sym-1064005"></a>

## FCameraShakeSourceShakeSection::GetCameraShakeClass

Source/Editor/MovieSceneTools/Private/TrackEditors/CameraShakeSourceShakeTrackEditor.cpp, строка 99 · function

```
TSubclassOf<UCameraShakeBase> FCameraShakeSourceShakeSection::GetCameraShakeClass() const
```

AST · строки 99–121

```
101 Если (const UMovieSceneCameraShakeSourceShakeSection* SectionObject = GetSectionObjectAs<UMovieSceneCameraShakeSourceShakeSection>())
103   Если (SectionObject->ShakeData.ShakeClass.Get() != nullptr)
105     Возвращает SectionObject->ShakeData.ShakeClass
109 Объявляет — TSharedPtr<ISequencer> Sequencer = GetSequencer();
110 Объявляет — const FGuid ObjectBinding = GetObjectBinding();
111 Объявляет — TArrayView<TWeakObjectPtr<>> BoundObjects = Sequencer->FindBoundObjects(ObjectBinding, Sequencer->GetFocusedTemplateID());
112 Если (BoundObjects.Num() > 0)
114   Если (const UCameraShakeSourceComponent* Component = Cast<UCameraShakeSourceComponent>(BoundObjects[0].Get()))
116     Возвращает Component->CameraShake
120 Возвращает TSubclassOf<UCameraShakeBase>()
```

<a id="sym-1064006"></a>

## FCameraShakeSourceTriggerSection::FCameraShakeSourceTriggerSection

Source/Editor/MovieSceneTools/Private/TrackEditors/CameraShakeSourceShakeTrackEditor.cpp, строка 130 · function

```
FCameraShakeSourceTriggerSection::FCameraShakeSourceTriggerSection(const TSharedPtr<ISequencer> InSequencer,UMovieSceneCameraShakeSourceTriggerSection & InSectionObject)
```

AST · строки 130–133

```
131 Инициализирует — : FSequencerSection(InSectionObject) , Sequencer(InSequencer)
133 Пустое тело функции.
```

<a id="sym-1064007"></a>

## FCameraShakeSourceTriggerSection::OnPaintSection

Source/Editor/MovieSceneTools/Private/TrackEditors/CameraShakeSourceShakeTrackEditor.cpp, строка 136 · prototype

```
int32 FCameraShakeSourceTriggerSection::OnPaintSection(FSequencerSectionPainter & Painter) const
```

[Разбор связанной реализации](symbols-1065.md#sym-1064012)

<a id="sym-1064008"></a>

## FCameraShakeSourceTriggerSection::IsTrackSelected

Source/Editor/MovieSceneTools/Private/TrackEditors/CameraShakeSourceShakeTrackEditor.cpp, строка 138 · prototype

```
bool FCameraShakeSourceTriggerSection::IsTrackSelected() const
```

[Разбор связанной реализации](symbols-1065.md#sym-1064010)

<a id="sym-1064009"></a>

## FCameraShakeSourceTriggerSection::PaintShakeName

Source/Editor/MovieSceneTools/Private/TrackEditors/CameraShakeSourceShakeTrackEditor.cpp, строка 139 · prototype

```
void FCameraShakeSourceTriggerSection::PaintShakeName(FSequencerSectionPainter & Painter,int32 LayerId,TSubclassOf<UCameraShakeBase> ShakeClass,float PixelPos) const
```

[Разбор связанной реализации](symbols-1065.md#sym-1064011)

<a id="sym-1064010"></a>

## FCameraShakeSourceTriggerSection::IsTrackSelected

Source/Editor/MovieSceneTools/Private/TrackEditors/CameraShakeSourceShakeTrackEditor.cpp, строка 144 · function

```
bool FCameraShakeSourceTriggerSection::IsTrackSelected() const
```

AST · строки 144–154

```
146 Объявляет — TSharedPtr<ISequencer> SequencerPtr = Sequencer.Pin();
148 Объявляет — TArray<UMovieSceneTrack*> SelectedTracks;
149 Вызывает SequencerPtr->GetSelectedTracks(SelectedTracks)
151 Объявляет — UMovieSceneSection* Section = WeakSection.Get();
152 Объявляет — UMovieSceneTrack* Track = Section ? CastChecked<UMovieSceneTrack>(Section->GetOuter()) : nullptr;
153 Возвращает Track && SelectedTracks.Contains(Track)
```

<a id="sym-1064011"></a>

## FCameraShakeSourceTriggerSection::PaintShakeName

Source/Editor/MovieSceneTools/Private/TrackEditors/CameraShakeSourceShakeTrackEditor.cpp, строка 156 · function

```
void FCameraShakeSourceTriggerSection::PaintShakeName(FSequencerSectionPainter & Painter,int32 LayerId,TSubclassOf<UCameraShakeBase> ShakeClass,float PixelPos) const
```

AST · строки 156–202

```
158 Объявляет — static const int32 FontSize = 10;
159 Объявляет — static const float BoxOffsetPx = 10.f;
160 Объявляет — static const FString AutoShakeText = LOCTEXT("AutoShake", "(Automatic)").ToString();
162 Объявляет — const FSlateFontInfo FontAwesomeFont = FAppStyle::Get().GetFontStyle("FontAwesome.10");
163 Объявляет — const FSlateFontInfo SmallLayoutFont = FCoreStyle::GetDefaultFontStyle("Bold", 10);
164 Объявляет — const FLinearColor DrawColor = FAppStyle::GetSlateColor("SelectionColor").GetColor(FWidgetStyle());
166 Объявляет — const FString ShakeText = (ShakeClass.Get() != nullptr) ? ShakeClass.Get()->GetName() : AutoShakeText;
168 Объявляет — TSharedRef<FSlateFontMeasure> FontMeasureService = FSlateApplication::Get().GetRenderer()->GetFontMeasureService();
170 Объявляет — const FMargin BoxPadding = FMargin(4.0f, 2.0f);
171 Объявляет — const FVector2f TextSize = UE::Slate::CastToVector2f(FontMeasureService->Measure(ShakeText, SmallLayoutFont));
174 Объявляет — const bool bDrawLeft = (Painter.SectionGeometry.Size.X - PixelPos) < (TextSize.X + 22.f) - BoxOffsetPx;
175 Объявляет — const float BoxPositionX = FMath::Max( bDrawLeft ? PixelPos - TextSize.X - BoxOffsetPx : PixelPos + BoxOffsetPx, 0.f);
179 Объявляет — const FVector2f BoxOffset = FVector2f(BoxPositionX, Painter.SectionGeometry.Size.Y*.5f - TextSize.Y*.5f);
180 Объявляет — const FVector2f TextOffset = FVector2f(BoxPadding.Left, 0);
183 Вызывает FSlateDrawElement::MakeBox( Painter.DrawElements, LayerId + 1, Painter.SectionGeometry.ToPaintGeometry(TextSize, FSlateLayoutTransform(BoxOffset)), FAppStyle::GetBrush("WhiteBrush"), ESlateDrawEffect::None, FLinearColor::Black.CopyWithNewOpacity(0.5f) )
193 Вызывает FSlateDrawElement::MakeText( Painter.DrawElements, LayerId + 2, Painter.SectionGeometry.ToPaintGeometry(TextSize, FSlateLayoutTransform(BoxOffset + TextOffset)), ShakeText, SmallLayoutFont, Painter.bParentEnabled ? ESlateDrawEffect::None : ESlateDrawEffect::DisabledEffect, DrawColor )
```

<a id="sym-1064012"></a>

## FCameraShakeSourceTriggerSection::OnPaintSection

Source/Editor/MovieSceneTools/Private/TrackEditors/CameraShakeSourceShakeTrackEditor.cpp, строка 204 · function

```
int32 FCameraShakeSourceTriggerSection::OnPaintSection(FSequencerSectionPainter & Painter) const
```

AST · строки 204–232

```
206 Объявляет — int32 LayerId = Painter.PaintSectionBackground();
208 Объявляет — UMovieSceneCameraShakeSourceTriggerSection* TriggerSection = Cast<UMovieSceneCameraShakeSourceTriggerSection>(WeakSection.Get());
209 Если (!TriggerSection || !IsTrackSelected())
211   Возвращает LayerId
214 Объявляет — const FTimeToPixel& TimeToPixelConverter = Painter.GetTimeConverter();
215 Объявляет — const FMovieSceneCameraShakeSourceTriggerChannel& TriggerChannel = TriggerSection->GetChannel();
216 Объявляет — const TArrayView<const FFrameNumber> Times = TriggerChannel.GetData().GetTimes();
217 Объявляет — const TArrayView<const FMovieSceneCameraShakeSourceTrigger> Values = TriggerChannel.GetData().GetValues();
218 Объявляет — const TRange<FFrameNumber> SectionRange = TriggerSection->GetRange();
220 Цикл — for (int32 KeyIndex = 0; KeyIndex < Times.Num(); ++KeyIndex)
222   Объявляет — const FFrameNumber Time = Times[KeyIndex];
223   Если (SectionRange.Contains(Time))
225     Объявляет — const FMovieSceneCameraShakeSourceTrigger& Value = Values[KeyIndex];
226     Объявляет — const float PixelPos = TimeToPixelConverter.FrameToPixel(Time);
227     Вызывает PaintShakeName(Painter, LayerId, Value.ShakeClass, PixelPos)
231 Возвращает LayerId + 3
```

<a id="sym-1064013"></a>

## FCameraShakeSourceShakeTrackEditor::FCameraShakeSourceShakeTrackEditor

Source/Editor/MovieSceneTools/Private/TrackEditors/CameraShakeSourceShakeTrackEditor.cpp, строка 234 · function

```
FCameraShakeSourceShakeTrackEditor::FCameraShakeSourceShakeTrackEditor(TSharedRef<ISequencer> InSequencer)
```

AST · строки 234–237

```
235 Инициализирует — : FMovieSceneTrackEditor(InSequencer)
236 Пустое тело функции.
```

<a id="sym-1064014"></a>

## FCameraShakeSourceShakeTrackEditor::CreateTrackEditor

Source/Editor/MovieSceneTools/Private/TrackEditors/CameraShakeSourceShakeTrackEditor.cpp, строка 239 · function

```
TSharedRef<ISequencerTrackEditor> FCameraShakeSourceShakeTrackEditor::CreateTrackEditor(TSharedRef<ISequencer> InSequencer)
```

AST · строки 239–242

```
241 Возвращает MakeShareable(new FCameraShakeSourceShakeTrackEditor(InSequencer))
```

<a id="sym-1064015"></a>

## FCameraShakeSourceShakeTrackEditor::SupportsType

Source/Editor/MovieSceneTools/Private/TrackEditors/CameraShakeSourceShakeTrackEditor.cpp, строка 244 · function

```
bool FCameraShakeSourceShakeTrackEditor::SupportsType(TSubclassOf<UMovieSceneTrack> Type) const
```

AST · строки 244–250

```
246 Возвращает ( Type == UMovieSceneCameraShakeSourceShakeTrack::StaticClass() || Type == UMovieSceneCameraShakeSourceTriggerTrack::StaticClass() )
```

<a id="sym-1064016"></a>

## FCameraShakeSourceShakeTrackEditor::MakeSectionInterface

Source/Editor/MovieSceneTools/Private/TrackEditors/CameraShakeSourceShakeTrackEditor.cpp, строка 252 · function

```
TSharedRef<ISequencerSection> FCameraShakeSourceShakeTrackEditor::MakeSectionInterface(UMovieSceneSection & SectionObject,UMovieSceneTrack & Track,FGuid ObjectBinding)
```

AST · строки 252–265

```
254 Если (UMovieSceneCameraShakeSourceShakeSection* ShakeSection = Cast<UMovieSceneCameraShakeSourceShakeSection>(&SectionObject))
256   Возвращает MakeShareable(new FCameraShakeSourceShakeSection(GetSequencer(), *ShakeSection, ObjectBinding))
258 Иначе
258   Если (UMovieSceneCameraShakeSourceTriggerSection* TriggerSection = Cast<UMovieSceneCameraShakeSourceTriggerSection>(&SectionObject))
260     Возвращает MakeShared<FCameraShakeSourceTriggerSection>(GetSequencer(), *TriggerSection)
263 Вызывает check(false)
264 Возвращает MakeShareable(new FSequencerSection(SectionObject))
```

<a id="sym-1064017"></a>

## FCameraShakeSourceShakeTrackEditor::GetDisplayName

Source/Editor/MovieSceneTools/Private/TrackEditors/CameraShakeSourceShakeTrackEditor.cpp, строка 267 · function

```
FText FCameraShakeSourceShakeTrackEditor::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "CameraShakeSourceShakeTrackEditor_DisplayName", "Camera Shake Source". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 267–270

```
269 Возвращает LOCTEXT("CameraShakeSourceShakeTrackEditor_DisplayName", "Camera Shake Source")
```

<a id="sym-1064018"></a>

## FCameraShakeSourceShakeTrackEditor::AddTrack

Source/Editor/MovieSceneTools/Private/TrackEditors/CameraShakeSourceShakeTrackEditor.cpp, строка 272 · function

```
UMovieSceneTrack * FCameraShakeSourceShakeTrackEditor::AddTrack(UMovieScene * FocusedMovieScene,const FGuid & ObjectHandle,TSubclassOf<UMovieSceneTrack> TrackClass,FName UniqueTypeName)
```

AST · строки 272–285

```
274 Объявляет — UMovieSceneTrack* NewTrack = FMovieSceneTrackEditor::AddTrack(FocusedMovieScene, ObjectHandle, TrackClass, UniqueTypeName);
276 Если (UMovieSceneCameraShakeSourceTriggerTrack* ShakeTrack = Cast<UMovieSceneCameraShakeSourceTriggerTrack>(NewTrack))
279   Объявляет — UMovieSceneSection* NewSection = ShakeTrack->CreateNewSection();
280   Вызывает NewSection->SetRange(TRange<FFrameNumber>::All())
281   Вызывает ShakeTrack->AddSection(*NewSection)
284 Возвращает NewTrack
```

<a id="sym-1064019"></a>

## FCameraShakeSourceShakeTrackEditor::BuildObjectBindingTrackMenu

Source/Editor/MovieSceneTools/Private/TrackEditors/CameraShakeSourceShakeTrackEditor.cpp, строка 287 · function

```
void FCameraShakeSourceShakeTrackEditor::BuildObjectBindingTrackMenu(FMenuBuilder & MenuBuilder,const TArray<FGuid> & ObjectBindings,const UClass * ObjectClass)
```

AST · строки 287–296

```
289 Если (const UCameraShakeSourceComponent* ShakeSourceComponent = AcquireCameraShakeSourceComponentFromGuid(ObjectBindings[0]))
291   Вызывает MenuBuilder.AddSubMenu( LOCTEXT("AddShakeSourceShake", "Camera Shake"), LOCTEXT("AddShakeSourceShakeTooltip", "Adds a camera shake originating from the parent camera shake source."), FNewMenuDelegate::CreateSP(this, &FCameraShakeSourceShakeTrackEditor::AddCameraShakeTracksMenu, ObjectBindings))
```

<a id="sym-1064020"></a>

## FCameraShakeSourceShakeTrackEditor::AddCameraShakeTracksMenu

Source/Editor/MovieSceneTools/Private/TrackEditors/CameraShakeSourceShakeTrackEditor.cpp, строка 298 · function

```
void FCameraShakeSourceShakeTrackEditor::AddCameraShakeTracksMenu(FMenuBuilder & MenuBuilder,TArray<FGuid> ObjectBindings)
```

AST · строки 298–317

```
300 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("AddShakeSourceShakeControlled", "Controlled"), LOCTEXT("AddShakeSourceShakeControlledTooltip", "Adds a track that lets you start and stop camera shakes originating from the parent camera shake source."), FSlateIcon(), FUIAction( FExecuteAction::CreateSP( this, &FCameraShakeSourceShakeTrackEditor::AddCameraShakeSection, ObjectBindings) ) )
309 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("AddShakeSourceShakeTrigger", "Trigger"), LOCTEXT("AddShakeSourceShakeTriggerTooltip", "Adds a track that lets you trigger camera shakes originating from the parent camera shake source."), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &FCameraShakeSourceShakeTrackEditor::AddCameraShakeTriggerTrack, ObjectBindings) ) )
```

<a id="sym-1064021"></a>

## FCameraShakeSourceShakeTrackEditor::AddCameraShakeSection

Source/Editor/MovieSceneTools/Private/TrackEditors/CameraShakeSourceShakeTrackEditor.cpp, строка 319 · function

```
void FCameraShakeSourceShakeTrackEditor::AddCameraShakeSection(TArray<FGuid> ObjectHandles)
```

AST · строки 319–344

```
321 Объявляет — TSharedPtr<ISequencer> SequencerPtr = GetSequencer();
322 Если (!SequencerPtr.IsValid() || !SequencerPtr->IsAllowedToChange())
324   Завершает вызов без значения
327 Объявляет — TArray<TWeakObjectPtr<UObject>> Objects;
328 Перебор — for (FGuid ObjectHandle : ObjectHandles)
330   Перебор — for (TWeakObjectPtr<UObject> Object : SequencerPtr->FindObjectsInCurrentSequence(ObjectHandle))
332     Вызывает Objects.Add(Object)
336 Объявляет — auto OnAddShakeSourceShakeSection = [this, Objects](FFrameNumber Time) -> FKeyPropertyResult { return this->AddCameraShakeSectionKeyInternal(Time, Objects, true); };
341 Объявляет — const FScopedTransaction Transaction(LOCTEXT("AddCameraShakeSourceShake_Transaction", "Add Camera Shake"));
343 Вызывает AnimatablePropertyChanged(FOnKeyProperty::CreateLambda(OnAddShakeSourceShakeSection))
```

<a id="sym-1064022"></a>

## FCameraShakeSourceShakeTrackEditor::AddCameraShakeSection::__anonb5d08cf00102

Source/Editor/MovieSceneTools/Private/TrackEditors/CameraShakeSourceShakeTrackEditor.cpp, строка 337 · function

```
FKeyPropertyResult FCameraShakeSourceShakeTrackEditor::AddCameraShakeSection::__anonb5d08cf00102(FFrameNumber Time)
```

Лямбда AST · строки 337–339

```
336 Захват лямбды — [this, Objects]
338 Возвращает this->AddCameraShakeSectionKeyInternal(Time, Objects, true)
```

<a id="sym-1064023"></a>

## FCameraShakeSourceShakeTrackEditor::BuildOutlinerEditWidget

Source/Editor/MovieSceneTools/Private/TrackEditors/CameraShakeSourceShakeTrackEditor.cpp, строка 346 · function

```
TSharedPtr<SWidget> FCameraShakeSourceShakeTrackEditor::BuildOutlinerEditWidget(const FGuid & ObjectBinding,UMovieSceneTrack * Track,const FBuildEditWidgetParams & Params)
```

AST · строки 346–362

```
348 Если (UMovieSceneCameraShakeSourceShakeTrack* ShakeTrack = Cast<UMovieSceneCameraShakeSourceShakeTrack>(Track))
350   Возвращает UE::Sequencer::MakeAddButton( LOCTEXT("AddShakeSourceShakeSection", "Camera Shake"), FOnGetContent::CreateSP(this, &FCameraShakeSourceShakeTrackEditor::BuildCameraShakeSubMenu, ObjectBinding), Params.ViewModel)
355 Иначе
357   Возвращает UE::Sequencer::MakeAddButton( LOCTEXT("AddSection", "Section"), FOnGetContent::CreateSP(this, &FCameraShakeSourceShakeTrackEditor::BuildCameraShakeTracksMenu, ObjectBinding), Params.ViewModel)
```

<a id="sym-1064024"></a>

## FCameraShakeSourceShakeTrackEditor::AddCameraShakeSectionKeyInternal

Source/Editor/MovieSceneTools/Private/TrackEditors/CameraShakeSourceShakeTrackEditor.cpp, строка 364 · function

```
FKeyPropertyResult FCameraShakeSourceShakeTrackEditor::AddCameraShakeSectionKeyInternal(FFrameNumber KeyTime,const TArray<TWeakObjectPtr<UObject>> Objects,bool bSelect)
```

AST · строки 364–367

```
366 Возвращает AddCameraShakeSectionKeyInternal(KeyTime, Objects, TSubclassOf<UCameraShakeBase>(), bSelect)
```

<a id="sym-1064025"></a>

## FCameraShakeSourceShakeTrackEditor::AddCameraShakeSectionKeyInternal

Source/Editor/MovieSceneTools/Private/TrackEditors/CameraShakeSourceShakeTrackEditor.cpp, строка 369 · function

```
FKeyPropertyResult FCameraShakeSourceShakeTrackEditor::AddCameraShakeSectionKeyInternal(FFrameNumber KeyTime,const TArray<TWeakObjectPtr<UObject>> Objects,TSubclassOf<UCameraShakeBase> CameraShake,bool bSelect)
```

AST · строки 369–429

```
371 Объявляет — FKeyPropertyResult KeyPropertyResult;
373 Объявляет — TArray<UMovieSceneSection*> SectionsToSelect;
375 Цикл — for (int32 ObjectIndex = 0; ObjectIndex < Objects.Num(); ++ObjectIndex)
377   Объявляет — UObject* Object = Objects[ObjectIndex].Get();
379   Если (AActor* Actor = Cast<AActor>(Object))
381     Объявляет — UCameraShakeSourceComponent* Component = Actor->FindComponentByClass<UCameraShakeSourceComponent>();
382     Если (ensure(Component != nullptr))
384       Записывает в Object значение Component
388   Объявляет — const bool bIsAutomaticShake = (CameraShake.Get() == nullptr);
389   Если (bIsAutomaticShake)
391     Если (UCameraShakeSourceComponent* ShakeSourceComponent = Cast<UCameraShakeSourceComponent>(Object))
393       Записывает в CameraShake значение ShakeSourceComponent->CameraShake
397   Объявляет — FFindOrCreateHandleResult HandleResult = FindOrCreateHandleToObject(Object);
398   Объявляет — FGuid ObjectHandle = HandleResult.Handle;
399   Обновляет KeyPropertyResult.bHandleCreated операцией |= с HandleResult.bWasCreated
401   Если (ObjectHandle.IsValid())
403     Объявляет — FFindOrCreateTrackResult TrackResult = FindOrCreateTrackForObject(ObjectHandle, UMovieSceneCameraShakeSourceShakeTrack::StaticClass());
404     Объявляет — UMovieSceneTrack* Track = TrackResult.Track;
405     Обновляет KeyPropertyResult.bTrackCreated операцией |= с TrackResult.bWasCreated
407     Если (ensure(Track))
409       Объявляет — UMovieSceneSection* NewSection = Cast<UMovieSceneCameraShakeSourceShakeTrack>(Track)->AddNewCameraShake(KeyTime, CameraShake, bIsAutomaticShake);
410       Записывает в KeyPropertyResult.bTrackModified значение true
411       Вызывает KeyPropertyResult.SectionsCreated.Add(NewSection)
412       Вызывает SectionsToSelect.Add(NewSection)
417 Если (bSelect)
419   Объявляет — const TSharedPtr<ISequencer> SequencerPtr = GetSequencer();
420   Вызывает SequencerPtr->EmptySelection()
421   Перебор — for (UMovieSceneSection* SectionToSelect : SectionsToSelect)
423     Вызывает SequencerPtr->SelectSection(SectionToSelect)
425   Вызывает SequencerPtr->ThrobSectionSelection()
428 Возвращает KeyPropertyResult
```

<a id="sym-1064026"></a>

## FCameraShakeSourceShakeTrackEditor::BuildCameraShakeSubMenu

Source/Editor/MovieSceneTools/Private/TrackEditors/CameraShakeSourceShakeTrackEditor.cpp, строка 431 · function

```
TSharedRef<SWidget> FCameraShakeSourceShakeTrackEditor::BuildCameraShakeSubMenu(FGuid ObjectBinding)
```

AST · строки 431–441

```
433 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
435 Объявляет — TArray<FGuid> ObjectBindings;
436 Вызывает ObjectBindings.Add(ObjectBinding)
438 Вызывает AddCameraShakeSubMenu(MenuBuilder, ObjectBindings)
440 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-1064027"></a>

## FCameraShakeSourceShakeTrackEditor::AddCameraShakeSubMenu

Source/Editor/MovieSceneTools/Private/TrackEditors/CameraShakeSourceShakeTrackEditor.cpp, строка 443 · function

```
void FCameraShakeSourceShakeTrackEditor::AddCameraShakeSubMenu(FMenuBuilder & MenuBuilder,TArray<FGuid> ObjectBindings)
```

AST · строки 443–457

```
445 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("AddAutoShake", "Automatic Shake"), LOCTEXT("AddAutoShakeTooltip", "Adds a section that plays the camera shake already configured on the shake source component."), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &FCameraShakeSourceShakeTrackEditor::OnAutoCameraShakeSelected, ObjectBindings) ))
453 Вызывает MenuBuilder.AddSubMenu( LOCTEXT("AddOtherShake", "Other Shake"), LOCTEXT("AddOtherShakeTooltip", "Adds a section that plays a specific camera shake originating from the shake source component."), FNewMenuDelegate::CreateSP(this, &FCameraShakeSourceShakeTrackEditor::AddOtherCameraShakeBrowserSubMenu, ObjectBindings))
```

<a id="sym-1064028"></a>

## FCameraShakeSourceShakeTrackEditor::BuildCameraShakeTracksMenu

Source/Editor/MovieSceneTools/Private/TrackEditors/CameraShakeSourceShakeTrackEditor.cpp, строка 459 · function

```
TSharedRef<SWidget> FCameraShakeSourceShakeTrackEditor::BuildCameraShakeTracksMenu(FGuid ObjectBinding)
```

AST · строки 459–469

```
461 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
463 Объявляет — TArray<FGuid> ObjectBindings;
464 Вызывает ObjectBindings.Add(ObjectBinding)
466 Вызывает AddCameraShakeTracksMenu(MenuBuilder, ObjectBindings)
468 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-1064029"></a>

## FCameraShakeSourceShakeTrackEditor::AddOtherCameraShakeBrowserSubMenu

Source/Editor/MovieSceneTools/Private/TrackEditors/CameraShakeSourceShakeTrackEditor.cpp, строка 471 · function

```
void FCameraShakeSourceShakeTrackEditor::AddOtherCameraShakeBrowserSubMenu(FMenuBuilder & MenuBuilder,TArray<FGuid> ObjectBindings)
```

AST · строки 471–524

```
473 Объявляет — TSharedPtr<ISequencer> SequencerPtr = GetSequencer();
474 Объявляет — UMovieSceneSequence* Sequence = SequencerPtr.IsValid() ? SequencerPtr->GetFocusedMovieSceneSequence() : nullptr;
476 Объявляет — FAssetPickerConfig AssetPickerConfig;
478 Записывает в AssetPickerConfig.OnAssetSelected значение FOnAssetSelected::CreateSP(this, &FCameraShakeSourceShakeTrackEditor::OnCameraShakeAssetSelected, ObjectBindings)
479 Записывает в AssetPickerConfig.OnAssetEnterPressed значение FOnAssetEnterPressed::CreateSP(this, &FCameraShakeSourceShakeTrackEditor::OnCameraShakeAssetEnterPressed, ObjectBindings)
480 Записывает в AssetPickerConfig.OnShouldFilterAsset значение FOnShouldFilterAsset::CreateSP(this, &FCameraShakeSourceShakeTrackEditor::OnShouldFilterCameraShake)
481 Записывает в AssetPickerConfig.bAllowNullSelection значение false
482 Записывает в AssetPickerConfig.bAddFilterUI значение true
483 Записывает в AssetPickerConfig.bShowTypeInColumnView значение false
484 Записывает в AssetPickerConfig.InitialAssetViewType значение EAssetViewType::List
485 Вызывает AssetPickerConfig.Filter.ClassPaths.Add(UBlueprint::StaticClass()->GetClassPathName())
486 Записывает в AssetPickerConfig.SaveSettingsName значение TEXT("SequencerAssetPicker")
487 Вызывает AssetPickerConfig.AdditionalReferencingAssets.Add(FAssetData(Sequence))
489 Объявляет — IAssetRegistry & AssetRegistry = FModuleManager::LoadModuleChecked<FAssetRegistryModule>("AssetRegistry").Get();
490 Объявляет — TArray<FTopLevelAssetPath> ClassNames;
491 Объявляет — TSet<FTopLevelAssetPath> DerivedClassNames;
492 Вызывает ClassNames.Add(UCameraShakeBase::StaticClass()->GetClassPathName())
493 Вызывает AssetRegistry.GetDerivedClassNames(ClassNames, TSet<FTopLevelAssetPath>(), DerivedClassNames)
495 Записывает в AssetPickerConfig.OnShouldFilterAsset значение FOnShouldFilterAsset::CreateLambda([DerivedClassNames](const FAssetData& AssetData) { const FString ParentClassFromData = AssetData.GetTagValueRef<FString>(FBlueprintTags::ParentClassPath); if (!ParentClassFromData.IsEmpty()) { const FTopLevelAssetPath ClassObjectPath(FPackageName::ExportTextPathToObjectPath(ParentClassFromData)); if (DerivedClassNames.Contains(ClassObjectPath)) { return false; } } return true; })
511 Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::Get().LoadModuleChecked<FContentBrowserModule>(TEXT("ContentBrowser"));
513 Объявляет — const float WidthOverride = SequencerPtr.IsValid() ? SequencerPtr->GetSequencerSettings()->GetAssetBrowserWidth() : 500.f;
514 Объявляет — const float HeightOverride = SequencerPtr.IsValid() ? SequencerPtr->GetSequencerSettings()->GetAssetBrowserHeight() : 400.f;
516 Объявляет — TSharedPtr<SBox> MenuEntry = SNew(SBox) .WidthOverride(WidthOverride) .HeightOverride(HeightOverride) [ ContentBrowserModule.Get().CreateAssetPicker(AssetPickerConfig) ];
523 Вызывает MenuBuilder.AddWidget(MenuEntry.ToSharedRef(), FText::GetEmpty(), true)
```

<a id="sym-1064030"></a>

## FCameraShakeSourceShakeTrackEditor::AddOtherCameraShakeBrowserSubMenu::__anonb5d08cf00202

Source/Editor/MovieSceneTools/Private/TrackEditors/CameraShakeSourceShakeTrackEditor.cpp, строка 496 · function

```
FCameraShakeSourceShakeTrackEditor::AddOtherCameraShakeBrowserSubMenu::__anonb5d08cf00202(const FAssetData& AssetData)
```

Лямбда AST · строки 496–508

```
495 Захват лямбды — [DerivedClassNames]
497 Объявляет — const FString ParentClassFromData = AssetData.GetTagValueRef<FString>(FBlueprintTags::ParentClassPath);
498 Если (!ParentClassFromData.IsEmpty())
500   Объявляет — const FTopLevelAssetPath ClassObjectPath(FPackageName::ExportTextPathToObjectPath(ParentClassFromData));
502   Если (DerivedClassNames.Contains(ClassObjectPath))
504     Возвращает false
507 Возвращает true
```

<a id="sym-1064031"></a>

## FCameraShakeSourceShakeTrackEditor::OnCameraShakeAssetSelected

Source/Editor/MovieSceneTools/Private/TrackEditors/CameraShakeSourceShakeTrackEditor.cpp, строка 526 · function

```
void FCameraShakeSourceShakeTrackEditor::OnCameraShakeAssetSelected(const FAssetData & AssetData,TArray<FGuid> ObjectBindings)
```

AST · строки 526–550

```
528 Вызывает FSlateApplication::Get().DismissAllMenus()
530 Объявляет — TSharedPtr<ISequencer> SequencerPtr = GetSequencer();
531 Объявляет — UBlueprint* SelectedObject = Cast<UBlueprint>(AssetData.GetAsset());
533 Если (SelectedObject && SelectedObject->GeneratedClass && SelectedObject->GeneratedClass->IsChildOf(UCameraShakeBase::StaticClass()))
535   Объявляет — TSubclassOf<UCameraShakeBase> CameraShakeClass = *(SelectedObject->GeneratedClass);
537   Объявляет — TArray<TWeakObjectPtr<>> OutObjects;
538   Перебор — for (FGuid ObjectBinding : ObjectBindings)
540     Перебор — for (TWeakObjectPtr<> Object : SequencerPtr->FindObjectsInCurrentSequence(ObjectBinding))
542       Вызывает OutObjects.Add(Object)
546   Объявляет — const FScopedTransaction Transaction(LOCTEXT("AddCameraShakeSourceShake_Transaction", "Add Camera Shake"));
548   Вызывает AnimatablePropertyChanged(FOnKeyProperty::CreateSP(this, &FCameraShakeSourceShakeTrackEditor::AddCameraShakeSectionKeyInternal, OutObjects, CameraShakeClass, true))
```

<a id="sym-1064032"></a>

## FCameraShakeSourceShakeTrackEditor::OnCameraShakeAssetEnterPressed

Source/Editor/MovieSceneTools/Private/TrackEditors/CameraShakeSourceShakeTrackEditor.cpp, строка 552 · function

```
void FCameraShakeSourceShakeTrackEditor::OnCameraShakeAssetEnterPressed(const TArray<FAssetData> & AssetData,TArray<FGuid> ObjectBindings)
```

AST · строки 552–558

```
554 Если (AssetData.Num() > 0)
556   Вызывает OnCameraShakeAssetSelected(AssetData[0].GetAsset(), ObjectBindings)
```

<a id="sym-1064033"></a>

## FCameraShakeSourceShakeTrackEditor::OnAutoCameraShakeSelected

Source/Editor/MovieSceneTools/Private/TrackEditors/CameraShakeSourceShakeTrackEditor.cpp, строка 560 · function

```
void FCameraShakeSourceShakeTrackEditor::OnAutoCameraShakeSelected(TArray<FGuid> ObjectBindings)
```

AST · строки 560–576

```
562 Объявляет — TArray<TWeakObjectPtr<>> OutObjects;
563 Объявляет — TSharedPtr<ISequencer> SequencerPtr = GetSequencer();
565 Перебор — for (FGuid ObjectBinding : ObjectBindings)
567   Перебор — for (TWeakObjectPtr<> Object : SequencerPtr->FindObjectsInCurrentSequence(ObjectBinding))
569     Вызывает OutObjects.Add(Object)
573 Объявляет — const FScopedTransaction Transaction(LOCTEXT("AddCameraShakeSourceShake_Transaction", "Add Camera Shake"));
575 Вызывает AnimatablePropertyChanged(FOnKeyProperty::CreateSP(this, &FCameraShakeSourceShakeTrackEditor::AddCameraShakeSectionKeyInternal, OutObjects, true))
```

<a id="sym-1064034"></a>

## FCameraShakeSourceShakeTrackEditor::OnShouldFilterCameraShake

Source/Editor/MovieSceneTools/Private/TrackEditors/CameraShakeSourceShakeTrackEditor.cpp, строка 578 · function

```
bool FCameraShakeSourceShakeTrackEditor::OnShouldFilterCameraShake(const FAssetData & AssetData)
```

AST · строки 578–590

```
580 Объявляет — const UBlueprint* SelectedObject = Cast<UBlueprint>(AssetData.GetAsset());
581 Если (SelectedObject && SelectedObject->GeneratedClass && SelectedObject->GeneratedClass->IsChildOf(UCameraShakeBase::StaticClass()))
583   Объявляет — TSubclassOf<UCameraShakeBase> CameraShakeClass = *(SelectedObject->GeneratedClass);
584   Если (const UCameraShakeBase* CameraShakeCDO = Cast<UCameraShakeBase>(CameraShakeClass->GetDefaultObject(false)))
586     Возвращает CameraShakeCDO->bSingleInstance
589 Возвращает true
```

<a id="sym-1064035"></a>

## FCameraShakeSourceShakeTrackEditor::AddCameraShakeTriggerTrackInternal

Source/Editor/MovieSceneTools/Private/TrackEditors/CameraShakeSourceShakeTrackEditor.cpp, строка 592 · function

```
FKeyPropertyResult FCameraShakeSourceShakeTrackEditor::AddCameraShakeTriggerTrackInternal(FFrameNumber Time,const TArray<TWeakObjectPtr<UObject>> Objects,TSubclassOf<UCameraShakeBase> CameraShake)
```

AST · строки 592–644

```
594 Объявляет — FKeyPropertyResult KeyPropertyResult;
596 Цикл — for (int32 ObjectIndex = 0; ObjectIndex < Objects.Num(); ++ObjectIndex)
598   Объявляет — UObject* Object = Objects[ObjectIndex].Get();
600   Если (AActor* Actor = Cast<AActor>(Object))
602     Объявляет — UCameraShakeSourceComponent* Component = Actor->FindComponentByClass<UCameraShakeSourceComponent>();
603     Если (ensure(Component != nullptr))
605       Записывает в Object значение Component
609   Объявляет — const bool bIsAutomaticShake = (CameraShake.Get() == nullptr);
610   Если (bIsAutomaticShake)
612     Если (UCameraShakeSourceComponent* ShakeSourceComponent = Cast<UCameraShakeSourceComponent>(Object))
614       Записывает в CameraShake значение ShakeSourceComponent->CameraShake
618   Объявляет — FFindOrCreateHandleResult HandleResult = FindOrCreateHandleToObject(Object);
619   Объявляет — FGuid ObjectHandle = HandleResult.Handle;
620   Обновляет KeyPropertyResult.bHandleCreated операцией |= с HandleResult.bWasCreated
622   Если (ObjectHandle.IsValid())
624     Объявляет — FFindOrCreateTrackResult TrackResult = FindOrCreateTrackForObject(ObjectHandle, UMovieSceneCameraShakeSourceTriggerTrack::StaticClass());
625     Объявляет — UMovieSceneTrack* Track = TrackResult.Track;
626     Обновляет KeyPropertyResult.bTrackCreated операцией |= с TrackResult.bWasCreated
628     Если (ensure(Track))
630       Объявляет — TArray<UMovieSceneSection*> AllSections = Track->GetAllSections();
631       Если (ensure(AllSections.Num() > 0))
633         Объявляет — UMovieSceneCameraShakeSourceTriggerSection* FirstSection = Cast<UMovieSceneCameraShakeSourceTriggerSection>(AllSections[0]);
635         Вызывает GetSequencer()->EmptySelection()
636         Вызывает GetSequencer()->SelectSection(FirstSection)
637         Вызывает GetSequencer()->ThrobSectionSelection()
643 Возвращает KeyPropertyResult
```

<a id="sym-1064036"></a>

## FCameraShakeSourceShakeTrackEditor::AddCameraShakeTriggerTrack

Source/Editor/MovieSceneTools/Private/TrackEditors/CameraShakeSourceShakeTrackEditor.cpp, строка 646 · function

```
void FCameraShakeSourceShakeTrackEditor::AddCameraShakeTriggerTrack(const TArray<FGuid> ObjectBindings)
```

AST · строки 646–671

```
648 Объявляет — TSharedPtr<ISequencer> SequencerPtr = GetSequencer();
649 Если (!SequencerPtr.IsValid() || !SequencerPtr->IsAllowedToChange())
651   Завершает вызов без значения
654 Объявляет — TArray<TWeakObjectPtr<UObject>> Objects;
655 Перебор — for (FGuid ObjectBinding : ObjectBindings)
657   Перебор — for (TWeakObjectPtr<UObject> Object : SequencerPtr->FindObjectsInCurrentSequence(ObjectBinding))
659     Вызывает Objects.Add(Object)
663 Объявляет — auto OnAddShakeSourceShakeSection = [this, Objects](FFrameNumber Time) -> FKeyPropertyResult { return this->AddCameraShakeTriggerTrackInternal(Time, Objects, nullptr); };
668 Объявляет — const FScopedTransaction Transaction(LOCTEXT("AddCameraShakeSourceShake_Transaction", "Add Camera Shake"));
670 Вызывает AnimatablePropertyChanged(FOnKeyProperty::CreateLambda(OnAddShakeSourceShakeSection))
```

<a id="sym-1064037"></a>

## FCameraShakeSourceShakeTrackEditor::AddCameraShakeTriggerTrack::__anonb5d08cf00302

Source/Editor/MovieSceneTools/Private/TrackEditors/CameraShakeSourceShakeTrackEditor.cpp, строка 664 · function

```
FKeyPropertyResult FCameraShakeSourceShakeTrackEditor::AddCameraShakeTriggerTrack::__anonb5d08cf00302(FFrameNumber Time)
```

Лямбда AST · строки 664–666

```
663 Захват лямбды — [this, Objects]
665 Возвращает this->AddCameraShakeTriggerTrackInternal(Time, Objects, nullptr)
```

<a id="sym-1064038"></a>

## FCameraShakeSourceShakeTrackEditor::AcquireCameraShakeSourceComponentFromGuid

Source/Editor/MovieSceneTools/Private/TrackEditors/CameraShakeSourceShakeTrackEditor.cpp, строка 673 · function

```
UCameraShakeSourceComponent * FCameraShakeSourceShakeTrackEditor::AcquireCameraShakeSourceComponentFromGuid(const FGuid & Guid)
```

AST · строки 673–709

```
675 Объявляет — TArray<UCameraShakeSourceComponent*> ShakeSourceComponents;
677 Перебор — for (TWeakObjectPtr<> WeakObject : GetSequencer()->FindObjectsInCurrentSequence(Guid))
679   Если (UObject* Obj = WeakObject.Get())
681     Если (AActor* Actor = Cast<AActor>(Obj))
683       Объявляет — TArray<UCameraShakeSourceComponent*> CurShakeSourceComponents;
684       Вызывает Actor->GetComponents(CurShakeSourceComponents)
685       Вызывает ShakeSourceComponents.Append(CurShakeSourceComponents)
687     Иначе
687       Если (UCameraShakeSourceComponent* ShakeSourceComponent = Cast<UCameraShakeSourceComponent>(Obj))
689         Вызывает ShakeSourceComponents.Add(ShakeSourceComponent)
694 Объявляет — UCameraShakeSourceComponent** ActiveComponent = ShakeSourceComponents.FindByPredicate([](UCameraShakeSourceComponent* Component) { return Component->IsActive(); });
698 Если (ActiveComponent != nullptr)
700   Возвращает *ActiveComponent
703 Если (ShakeSourceComponents.Num() > 0)
705   Возвращает ShakeSourceComponents[0]
708 Возвращает nullptr
```

<a id="sym-1064039"></a>

## FCameraShakeSourceShakeTrackEditor::AcquireCameraShakeSourceComponentFromGuid::__anonb5d08cf00402

Source/Editor/MovieSceneTools/Private/TrackEditors/CameraShakeSourceShakeTrackEditor.cpp, строка 695 · function

```
FCameraShakeSourceShakeTrackEditor::AcquireCameraShakeSourceComponentFromGuid::__anonb5d08cf00402(UCameraShakeSourceComponent* Component)
```

Лямбда AST · строки 695–697

```
694 Захват лямбды — []
696 Возвращает Component->IsActive()
```

<a id="sym-1064040"></a>

## FCameraShakeSourceShakeTrackEditor::CreateTrackEditor

Source/Editor/MovieSceneTools/Private/TrackEditors/CameraShakeSourceShakeTrackEditor.h, строка 32 · prototype

```
TSharedRef<ISequencerTrackEditor> FCameraShakeSourceShakeTrackEditor::CreateTrackEditor(TSharedRef<ISequencer> OwningSequencer)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064014)

<a id="sym-1064041"></a>

## FCameraShakeSourceShakeTrackEditor::FCameraShakeSourceShakeTrackEditor

Source/Editor/MovieSceneTools/Private/TrackEditors/CameraShakeSourceShakeTrackEditor.h, строка 34 · prototype

```
FCameraShakeSourceShakeTrackEditor::FCameraShakeSourceShakeTrackEditor(TSharedRef<ISequencer> InSequencer)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064013)

<a id="sym-1064042"></a>

## FCameraShakeSourceShakeTrackEditor::~FCameraShakeSourceShakeTrackEditor

Source/Editor/MovieSceneTools/Private/TrackEditors/CameraShakeSourceShakeTrackEditor.h, строка 35 · prototype

```
FCameraShakeSourceShakeTrackEditor::~FCameraShakeSourceShakeTrackEditor()
```

Явное объявление · строки 35–35

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1064043"></a>

## FCameraShakeSourceShakeTrackEditor::GetDisplayName

Source/Editor/MovieSceneTools/Private/TrackEditors/CameraShakeSourceShakeTrackEditor.h, строка 38 · prototype

```
FText FCameraShakeSourceShakeTrackEditor::GetDisplayName() const
```

[Разбор связанной реализации](symbols-1065.md#sym-1064017)

Комментарий исходника

```
ISequencerTrackEditor interface
```

<a id="sym-1064044"></a>

## FCameraShakeSourceShakeTrackEditor::AddTrack

Source/Editor/MovieSceneTools/Private/TrackEditors/CameraShakeSourceShakeTrackEditor.h, строка 39 · prototype

```
UMovieSceneTrack * FCameraShakeSourceShakeTrackEditor::AddTrack(UMovieScene * FocusedMovieScene,const FGuid & ObjectHandle,TSubclassOf<class UMovieSceneTrack> TrackClass,FName UniqueTypeName)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064018)

<a id="sym-1064045"></a>

## FCameraShakeSourceShakeTrackEditor::BuildObjectBindingTrackMenu

Source/Editor/MovieSceneTools/Private/TrackEditors/CameraShakeSourceShakeTrackEditor.h, строка 40 · prototype

```
void FCameraShakeSourceShakeTrackEditor::BuildObjectBindingTrackMenu(FMenuBuilder & MenuBuilder,const TArray<FGuid> & ObjectBindings,const UClass * ObjectClass)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064019)

<a id="sym-1064046"></a>

## FCameraShakeSourceShakeTrackEditor::MakeSectionInterface

Source/Editor/MovieSceneTools/Private/TrackEditors/CameraShakeSourceShakeTrackEditor.h, строка 41 · prototype

```
TSharedRef<ISequencerSection> FCameraShakeSourceShakeTrackEditor::MakeSectionInterface(UMovieSceneSection & SectionObject,UMovieSceneTrack & Track,FGuid ObjectBinding)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064016)

<a id="sym-1064047"></a>

## FCameraShakeSourceShakeTrackEditor::SupportsType

Source/Editor/MovieSceneTools/Private/TrackEditors/CameraShakeSourceShakeTrackEditor.h, строка 42 · prototype

```
bool FCameraShakeSourceShakeTrackEditor::SupportsType(TSubclassOf<UMovieSceneTrack> Type) const
```

[Разбор связанной реализации](symbols-1065.md#sym-1064015)

<a id="sym-1064048"></a>

## FCameraShakeSourceShakeTrackEditor::BuildOutlinerEditWidget

Source/Editor/MovieSceneTools/Private/TrackEditors/CameraShakeSourceShakeTrackEditor.h, строка 43 · prototype

```
TSharedPtr<SWidget> FCameraShakeSourceShakeTrackEditor::BuildOutlinerEditWidget(const FGuid & ObjectBinding,UMovieSceneTrack * Track,const FBuildEditWidgetParams & Params)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064023)

<a id="sym-1064049"></a>

## FCameraShakeSourceShakeTrackEditor::AddCameraShakeSectionKeyInternal

Source/Editor/MovieSceneTools/Private/TrackEditors/CameraShakeSourceShakeTrackEditor.h, строка 47 · prototype

```
FKeyPropertyResult FCameraShakeSourceShakeTrackEditor::AddCameraShakeSectionKeyInternal(FFrameNumber KeyTime,const TArray<TWeakObjectPtr<UObject>> Objects,bool bSelect)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064024)

Комментарий исходника

```
Shake section members
```

<a id="sym-1064050"></a>

## FCameraShakeSourceShakeTrackEditor::AddCameraShakeSectionKeyInternal

Source/Editor/MovieSceneTools/Private/TrackEditors/CameraShakeSourceShakeTrackEditor.h, строка 48 · prototype

```
FKeyPropertyResult FCameraShakeSourceShakeTrackEditor::AddCameraShakeSectionKeyInternal(FFrameNumber KeyTime,const TArray<TWeakObjectPtr<UObject>> Objects,TSubclassOf<UCameraShakeBase> CameraShake,bool bSelect)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064025)

<a id="sym-1064051"></a>

## FCameraShakeSourceShakeTrackEditor::AddCameraShakeSection

Source/Editor/MovieSceneTools/Private/TrackEditors/CameraShakeSourceShakeTrackEditor.h, строка 50 · prototype

```
void FCameraShakeSourceShakeTrackEditor::AddCameraShakeSection(TArray<FGuid> ObjectHandles)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064021)

<a id="sym-1064052"></a>

## FCameraShakeSourceShakeTrackEditor::BuildCameraShakeSubMenu

Source/Editor/MovieSceneTools/Private/TrackEditors/CameraShakeSourceShakeTrackEditor.h, строка 52 · prototype

```
TSharedRef<SWidget> FCameraShakeSourceShakeTrackEditor::BuildCameraShakeSubMenu(FGuid ObjectBinding)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064026)

<a id="sym-1064053"></a>

## FCameraShakeSourceShakeTrackEditor::AddCameraShakeSubMenu

Source/Editor/MovieSceneTools/Private/TrackEditors/CameraShakeSourceShakeTrackEditor.h, строка 53 · prototype

```
void FCameraShakeSourceShakeTrackEditor::AddCameraShakeSubMenu(FMenuBuilder & MenuBuilder,TArray<FGuid> ObjectBindings)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064027)

<a id="sym-1064054"></a>

## FCameraShakeSourceShakeTrackEditor::AddOtherCameraShakeBrowserSubMenu

Source/Editor/MovieSceneTools/Private/TrackEditors/CameraShakeSourceShakeTrackEditor.h, строка 54 · prototype

```
void FCameraShakeSourceShakeTrackEditor::AddOtherCameraShakeBrowserSubMenu(FMenuBuilder & MenuBuilder,TArray<FGuid> ObjectBindings)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064029)

<a id="sym-1064055"></a>

## FCameraShakeSourceShakeTrackEditor::OnCameraShakeAssetSelected

Source/Editor/MovieSceneTools/Private/TrackEditors/CameraShakeSourceShakeTrackEditor.h, строка 55 · prototype

```
void FCameraShakeSourceShakeTrackEditor::OnCameraShakeAssetSelected(const FAssetData & AssetData,TArray<FGuid> ObjectBindings)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064031)

<a id="sym-1064056"></a>

## FCameraShakeSourceShakeTrackEditor::OnCameraShakeAssetEnterPressed

Source/Editor/MovieSceneTools/Private/TrackEditors/CameraShakeSourceShakeTrackEditor.h, строка 56 · prototype

```
void FCameraShakeSourceShakeTrackEditor::OnCameraShakeAssetEnterPressed(const TArray<FAssetData> & AssetData,TArray<FGuid> ObjectBindings)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064032)

<a id="sym-1064057"></a>

## FCameraShakeSourceShakeTrackEditor::OnAutoCameraShakeSelected

Source/Editor/MovieSceneTools/Private/TrackEditors/CameraShakeSourceShakeTrackEditor.h, строка 57 · prototype

```
void FCameraShakeSourceShakeTrackEditor::OnAutoCameraShakeSelected(TArray<FGuid> ObjectBindings)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064033)

<a id="sym-1064058"></a>

## FCameraShakeSourceShakeTrackEditor::OnShouldFilterCameraShake

Source/Editor/MovieSceneTools/Private/TrackEditors/CameraShakeSourceShakeTrackEditor.h, строка 58 · prototype

```
bool FCameraShakeSourceShakeTrackEditor::OnShouldFilterCameraShake(const FAssetData & AssetData)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064034)

<a id="sym-1064059"></a>

## FCameraShakeSourceShakeTrackEditor::AddCameraShakeTriggerTrackInternal

Source/Editor/MovieSceneTools/Private/TrackEditors/CameraShakeSourceShakeTrackEditor.h, строка 61 · prototype

```
FKeyPropertyResult FCameraShakeSourceShakeTrackEditor::AddCameraShakeTriggerTrackInternal(FFrameNumber Time,const TArray<TWeakObjectPtr<UObject>> Objects,TSubclassOf<UCameraShakeBase> CameraShake)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064035)

Комментарий исходника

```
Shake trigger members
```

<a id="sym-1064060"></a>

## FCameraShakeSourceShakeTrackEditor::AddCameraShakeTriggerTrack

Source/Editor/MovieSceneTools/Private/TrackEditors/CameraShakeSourceShakeTrackEditor.h, строка 63 · prototype

```
void FCameraShakeSourceShakeTrackEditor::AddCameraShakeTriggerTrack(const TArray<FGuid> ObjectBindings)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064036)

<a id="sym-1064061"></a>

## FCameraShakeSourceShakeTrackEditor::AcquireCameraShakeSourceComponentFromGuid

Source/Editor/MovieSceneTools/Private/TrackEditors/CameraShakeSourceShakeTrackEditor.h, строка 66 · prototype

```
UCameraShakeSourceComponent * FCameraShakeSourceShakeTrackEditor::AcquireCameraShakeSourceComponentFromGuid(const FGuid & Guid)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064038)

Комментарий исходника

```
Utility
```

<a id="sym-1064062"></a>

## FCameraShakeSourceShakeTrackEditor::AddCameraShakeTracksMenu

Source/Editor/MovieSceneTools/Private/TrackEditors/CameraShakeSourceShakeTrackEditor.h, строка 67 · prototype

```
void FCameraShakeSourceShakeTrackEditor::AddCameraShakeTracksMenu(FMenuBuilder & MenuBuilder,TArray<FGuid> ObjectBindings)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064020)

<a id="sym-1064063"></a>

## FCameraShakeSourceShakeTrackEditor::BuildCameraShakeTracksMenu

Source/Editor/MovieSceneTools/Private/TrackEditors/CameraShakeSourceShakeTrackEditor.h, строка 68 · prototype

```
TSharedRef<SWidget> FCameraShakeSourceShakeTrackEditor::BuildCameraShakeTracksMenu(FGuid ObjectBinding)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064028)

<a id="sym-1064064"></a>

## FCameraShakeSection::FCameraShakeSection

Source/Editor/MovieSceneTools/Private/TrackEditors/CameraShakeTrackEditor.cpp, строка 68 · function

```
FCameraShakeSection::FCameraShakeSection(const TSharedPtr<ISequencer> InSequencer,UMovieSceneSection & InSection,const FGuid & ObjectBinding)
```

AST · строки 68–70

```
69 Инициализирует — : FCameraShakeSectionBase(InSequencer, InSection, ObjectBinding)
70 Пустое тело функции.
```

<a id="sym-1064065"></a>

## FCameraShakeSection::GetCameraShakeClass

Source/Editor/MovieSceneTools/Private/TrackEditors/CameraShakeTrackEditor.cpp, строка 73 · function

```
TSubclassOf<UCameraShakeBase> FCameraShakeSection::GetCameraShakeClass() const
```

AST · строки 73–81

```
75 Если (UMovieSceneCameraShakeSection const* const ShakeSection = GetSectionObjectAs<UMovieSceneCameraShakeSection>())
77   Возвращает ShakeSection->ShakeData.ShakeClass
80 Возвращает TSubclassOf<UCameraShakeBase>()
```

<a id="sym-1064066"></a>

## FCameraShakeTrackEditor::FCameraShakeTrackEditor

Source/Editor/MovieSceneTools/Private/TrackEditors/CameraShakeTrackEditor.cpp, строка 85 · function

```
FCameraShakeTrackEditor::FCameraShakeTrackEditor(TSharedRef<ISequencer> InSequencer)
```

AST · строки 85–88

```
86 Инициализирует — : FMovieSceneTrackEditor( InSequencer )
87 Пустое тело функции.
```

<a id="sym-1064067"></a>

## FCameraShakeTrackEditor::CreateTrackEditor

Source/Editor/MovieSceneTools/Private/TrackEditors/CameraShakeTrackEditor.cpp, строка 91 · function

```
TSharedRef<ISequencerTrackEditor> FCameraShakeTrackEditor::CreateTrackEditor(TSharedRef<ISequencer> InSequencer)
```

AST · строки 91–94

```
93 Возвращает MakeShareable(new FCameraShakeTrackEditor(InSequencer))
```

<a id="sym-1064068"></a>

## FCameraShakeTrackEditor::SupportsType

Source/Editor/MovieSceneTools/Private/TrackEditors/CameraShakeTrackEditor.cpp, строка 97 · function

```
bool FCameraShakeTrackEditor::SupportsType(TSubclassOf<UMovieSceneTrack> Type) const
```

AST · строки 97–100

```
99 Возвращает Type == UMovieSceneCameraShakeTrack::StaticClass()
```

<a id="sym-1064069"></a>

## FCameraShakeTrackEditor::MakeSectionInterface

Source/Editor/MovieSceneTools/Private/TrackEditors/CameraShakeTrackEditor.cpp, строка 103 · function

```
TSharedRef<ISequencerSection> FCameraShakeTrackEditor::MakeSectionInterface(UMovieSceneSection & SectionObject,UMovieSceneTrack & Track,FGuid ObjectBinding)
```

AST · строки 103–107

```
105 Вызывает check(SupportsType(SectionObject.GetOuter()->GetClass()))
106 Возвращает MakeShareable(new FCameraShakeSection(GetSequencer(), SectionObject, ObjectBinding))
```

<a id="sym-1064070"></a>

## FCameraShakeTrackEditor::HandleAssetAdded

Source/Editor/MovieSceneTools/Private/TrackEditors/CameraShakeTrackEditor.cpp, строка 109 · function

```
bool FCameraShakeTrackEditor::HandleAssetAdded(UObject * Asset,const FGuid & TargetObjectGuid)
```

AST · строки 109–133

```
111 Если (TargetObjectGuid.IsValid())
113   Объявляет — UBlueprint* const SelectedObject = dynamic_cast<UBlueprint*>(Asset);
114   Если (SelectedObject && SelectedObject->GeneratedClass && SelectedObject->GeneratedClass->IsChildOf(UCameraShakeBase::StaticClass()))
116     Объявляет — TSubclassOf<UCameraShakeBase> const ShakeClass = *(SelectedObject->GeneratedClass);
118     Объявляет — TArray<TWeakObjectPtr<>> OutObjects;
119     Перебор — for (TWeakObjectPtr<> Object : GetSequencer()->FindObjectsInCurrentSequence(TargetObjectGuid))
121       Вызывает OutObjects.Add(Object)
124     Объявляет — const FScopedTransaction Transaction(LOCTEXT("AddCameraShake_Transaction", "Add Camera Shake"));
126     Вызывает AnimatablePropertyChanged(FOnKeyProperty::CreateRaw(this, &FCameraShakeTrackEditor::AddKeyInternal, OutObjects, ShakeClass))
128     Возвращает true
132 Возвращает false
```

<a id="sym-1064071"></a>

## FCameraShakeTrackEditor::GetDisplayName

Source/Editor/MovieSceneTools/Private/TrackEditors/CameraShakeTrackEditor.cpp, строка 135 · function

```
FText FCameraShakeTrackEditor::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "CameraShakeTrackEditor_DisplayName", "Camera Shake". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 135–138

```
137 Возвращает LOCTEXT("CameraShakeTrackEditor_DisplayName", "Camera Shake")
```

<a id="sym-1064072"></a>

## FCameraShakeTrackEditor::BuildObjectBindingTrackMenu

Source/Editor/MovieSceneTools/Private/TrackEditors/CameraShakeTrackEditor.cpp, строка 140 · function

```
void FCameraShakeTrackEditor::BuildObjectBindingTrackMenu(FMenuBuilder & MenuBuilder,const TArray<FGuid> & ObjectBindings,const UClass * ObjectClass)
```

AST · строки 140–151

```
143 Объявляет — UCameraComponent const* const CamComponent = AcquireCameraComponentFromObjectGuid(ObjectBindings[0]);
144 Если (CamComponent)
146   Вызывает MenuBuilder.AddSubMenu( LOCTEXT("AddCameraShake", "Camera Shake"), NSLOCTEXT("Sequencer", "AddCameraShakeTooltip", "Adds an additive camera shake track."), FNewMenuDelegate::CreateRaw(this, &FCameraShakeTrackEditor::AddCameraShakeSubMenu, ObjectBindings) )
```

<a id="sym-1064073"></a>

## FCameraShakeTrackEditor::BuildCameraShakeSubMenu

Source/Editor/MovieSceneTools/Private/TrackEditors/CameraShakeTrackEditor.cpp, строка 153 · function

```
TSharedRef<SWidget> FCameraShakeTrackEditor::BuildCameraShakeSubMenu(FGuid ObjectBinding)
```

AST · строки 153–163

```
155 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
157 Объявляет — TArray<FGuid> ObjectBindings;
158 Вызывает ObjectBindings.Add(ObjectBinding)
160 Вызывает AddCameraShakeSubMenu(MenuBuilder, ObjectBindings)
162 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-1064074"></a>

## FCameraShakeTrackEditor::AddCameraShakeSubMenu

Source/Editor/MovieSceneTools/Private/TrackEditors/CameraShakeTrackEditor.cpp, строка 165 · function

```
void FCameraShakeTrackEditor::AddCameraShakeSubMenu(FMenuBuilder & MenuBuilder,TArray<FGuid> ObjectBindings)
```

AST · строки 165–216

```
167 Объявляет — TSharedPtr<ISequencer> SequencerPtr = GetSequencer();
168 Объявляет — UMovieSceneSequence* Sequence = SequencerPtr ? SequencerPtr->GetFocusedMovieSceneSequence() : nullptr;
170 Объявляет — FAssetPickerConfig AssetPickerConfig;
172 Записывает в AssetPickerConfig.OnAssetSelected значение FOnAssetSelected::CreateRaw(this, &FCameraShakeTrackEditor::OnCameraShakeAssetSelected, ObjectBindings)
173 Записывает в AssetPickerConfig.OnAssetEnterPressed значение FOnAssetEnterPressed::CreateRaw(this, &FCameraShakeTrackEditor::OnCameraShakeAssetEnterPressed, ObjectBindings)
174 Записывает в AssetPickerConfig.bAllowNullSelection значение false
175 Записывает в AssetPickerConfig.bAddFilterUI значение true
176 Записывает в AssetPickerConfig.bShowTypeInColumnView значение false
177 Записывает в AssetPickerConfig.InitialAssetViewType значение EAssetViewType::List
178 Вызывает AssetPickerConfig.Filter.ClassPaths.Add(UBlueprint::StaticClass()->GetClassPathName())
179 Записывает в AssetPickerConfig.SaveSettingsName значение TEXT("SequencerAssetPicker")
180 Вызывает AssetPickerConfig.AdditionalReferencingAssets.Add(FAssetData(Sequence))
182 Объявляет — IAssetRegistry & AssetRegistry = FModuleManager::LoadModuleChecked<FAssetRegistryModule>("AssetRegistry").Get();
183 Объявляет — TArray<FTopLevelAssetPath> ClassNames;
184 Объявляет — TSet<FTopLevelAssetPath> DerivedClassNames;
185 Вызывает ClassNames.Add(UCameraShakeBase::StaticClass()->GetClassPathName())
186 Вызывает AssetRegistry.GetDerivedClassNames(ClassNames, TSet<FTopLevelAssetPath>(), DerivedClassNames)
188 Записывает в AssetPickerConfig.OnShouldFilterAsset значение FOnShouldFilterAsset::CreateLambda([DerivedClassNames](const FAssetData& AssetData) { const FString ParentClassFromData = AssetData.GetTagValueRef<FString>(FBlueprintTags::ParentClassPath); if (!ParentClassFromData.IsEmpty()) { const FTopLevelAssetPath ClassObjectPath(FPackageName::ExportTextPathToObjectPath(ParentClassFromData)); if (DerivedClassNames.Contains(ClassObjectPath)) { return false; } } return true; })
203 Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::Get().LoadModuleChecked<FContentBrowserModule>(TEXT("ContentBrowser"));
205 Объявляет — const float WidthOverride = SequencerPtr.IsValid() ? SequencerPtr->GetSequencerSettings()->GetAssetBrowserWidth() : 500.f;
206 Объявляет — const float HeightOverride = SequencerPtr.IsValid() ? SequencerPtr->GetSequencerSettings()->GetAssetBrowserHeight() : 400.f;
208 Объявляет — TSharedPtr<SBox> MenuEntry = SNew(SBox) .WidthOverride(WidthOverride) .HeightOverride(HeightOverride) [ ContentBrowserModule.Get().CreateAssetPicker(AssetPickerConfig) ];
215 Вызывает MenuBuilder.AddWidget(MenuEntry.ToSharedRef(), FText::GetEmpty(), true)
```

<a id="sym-1064075"></a>

## FCameraShakeTrackEditor::AddCameraShakeSubMenu::__anon7f9821130102

Source/Editor/MovieSceneTools/Private/TrackEditors/CameraShakeTrackEditor.cpp, строка 189 · function

```
FCameraShakeTrackEditor::AddCameraShakeSubMenu::__anon7f9821130102(const FAssetData& AssetData)
```

Лямбда AST · строки 189–200

```
188 Захват лямбды — [DerivedClassNames]
190 Объявляет — const FString ParentClassFromData = AssetData.GetTagValueRef<FString>(FBlueprintTags::ParentClassPath);
191 Если (!ParentClassFromData.IsEmpty())
193   Объявляет — const FTopLevelAssetPath ClassObjectPath(FPackageName::ExportTextPathToObjectPath(ParentClassFromData));
194   Если (DerivedClassNames.Contains(ClassObjectPath))
196     Возвращает false
199 Возвращает true
```

<a id="sym-1064076"></a>

## FCameraShakeTrackEditor::BuildOutlinerEditWidget

Source/Editor/MovieSceneTools/Private/TrackEditors/CameraShakeTrackEditor.cpp, строка 218 · function

```
TSharedPtr<SWidget> FCameraShakeTrackEditor::BuildOutlinerEditWidget(const FGuid & ObjectBinding,UMovieSceneTrack * Track,const FBuildEditWidgetParams & Params)
```

AST · строки 218–221

```
220 Возвращает UE::Sequencer::MakeAddButton(LOCTEXT("AddCameraShake", "Camera Shake"), FOnGetContent::CreateSP(this, &FCameraShakeTrackEditor::BuildCameraShakeSubMenu, ObjectBinding), Params.ViewModel)
```

<a id="sym-1064077"></a>

## FCameraShakeTrackEditor::OnCameraShakeAssetSelected

Source/Editor/MovieSceneTools/Private/TrackEditors/CameraShakeTrackEditor.cpp, строка 224 · function

```
void FCameraShakeTrackEditor::OnCameraShakeAssetSelected(const FAssetData & AssetData,TArray<FGuid> ObjectBindings)
```

AST · строки 224–246

```
226 Вызывает FSlateApplication::Get().DismissAllMenus()
228 Объявляет — UBlueprint* const SelectedObject = dynamic_cast<UBlueprint*>(AssetData.GetAsset());
229 Если (SelectedObject && SelectedObject->GeneratedClass && SelectedObject->GeneratedClass->IsChildOf(UCameraShakeBase::StaticClass()))
231   Объявляет — TSubclassOf<UCameraShakeBase> const ShakeClass = *(SelectedObject->GeneratedClass);
233   Объявляет — TArray<TWeakObjectPtr<>> OutObjects;
234   Перебор — for (FGuid ObjectBinding : ObjectBindings)
236     Перебор — for (TWeakObjectPtr<> Object : GetSequencer()->FindObjectsInCurrentSequence(ObjectBinding))
238       Вызывает OutObjects.Add(Object)
242   Объявляет — const FScopedTransaction Transaction(LOCTEXT("AddCameraShake_Transaction", "Add Camera Shake"));
244   Вызывает AnimatablePropertyChanged(FOnKeyProperty::CreateRaw(this, &FCameraShakeTrackEditor::AddKeyInternal, OutObjects, ShakeClass))
```

<a id="sym-1064078"></a>

## FCameraShakeTrackEditor::AddKeyInternal

Source/Editor/MovieSceneTools/Private/TrackEditors/CameraShakeTrackEditor.cpp, строка 249 · function

```
FKeyPropertyResult FCameraShakeTrackEditor::AddKeyInternal(FFrameNumber KeyTime,const TArray<TWeakObjectPtr<UObject>> Objects,TSubclassOf<UCameraShakeBase> ShakeClass)
```

AST · строки 249–280

```
251 Объявляет — FKeyPropertyResult KeyPropertyResult;
253 Цикл — for (int32 ObjectIndex = 0; ObjectIndex < Objects.Num(); ++ObjectIndex)
255   Объявляет — UObject* Object = Objects[ObjectIndex].Get();
257   Объявляет — FFindOrCreateHandleResult HandleResult = FindOrCreateHandleToObject(Object);
258   Объявляет — FGuid ObjectHandle = HandleResult.Handle;
259   Обновляет KeyPropertyResult.bHandleCreated операцией |= с HandleResult.bWasCreated
260   Если (ObjectHandle.IsValid())
262     Объявляет — FFindOrCreateTrackResult TrackResult = FindOrCreateTrackForObject(ObjectHandle, UMovieSceneCameraShakeTrack::StaticClass());
263     Объявляет — UMovieSceneTrack* Track = TrackResult.Track;
264     Обновляет KeyPropertyResult.bTrackCreated операцией |= с TrackResult.bWasCreated
266     Если (ensure(Track))
268       Объявляет — UMovieSceneSection* NewSection = Cast<UMovieSceneCameraShakeTrack>(Track)->AddNewCameraShake(KeyTime, ShakeClass);
269       Записывает в KeyPropertyResult.bTrackModified значение true
270       Вызывает KeyPropertyResult.SectionsCreated.Add(NewSection)
272       Вызывает GetSequencer()->EmptySelection()
273       Вызывает GetSequencer()->SelectSection(NewSection)
274       Вызывает GetSequencer()->ThrobSectionSelection()
279 Возвращает KeyPropertyResult
```

<a id="sym-1064079"></a>

## FCameraShakeTrackEditor::OnCameraShakeAssetEnterPressed

Source/Editor/MovieSceneTools/Private/TrackEditors/CameraShakeTrackEditor.cpp, строка 282 · function

```
void FCameraShakeTrackEditor::OnCameraShakeAssetEnterPressed(const TArray<FAssetData> & AssetData,TArray<FGuid> ObjectBindings)
```

AST · строки 282–288

```
284 Если (AssetData.Num() > 0)
286   Вызывает OnCameraShakeAssetSelected(AssetData[0].GetAsset(), ObjectBindings)
```

<a id="sym-1064080"></a>

## FCameraShakeTrackEditor::AcquireCameraComponentFromObjectGuid

Source/Editor/MovieSceneTools/Private/TrackEditors/CameraShakeTrackEditor.cpp, строка 291 · function

```
UCameraComponent * FCameraShakeTrackEditor::AcquireCameraComponentFromObjectGuid(const FGuid & Guid)
```

AST · строки 291–315

```
293 Объявляет — USkeleton* Skeleton = nullptr;
294 Перебор — for (TWeakObjectPtr<> WeakObject : GetSequencer()->FindObjectsInCurrentSequence(Guid))
296   Объявляет — UObject* const Obj = WeakObject.Get();
297   Если (AActor* const Actor = Cast<AActor>(Obj))
299     Объявляет — UCameraComponent* const CameraComp = MovieSceneHelpers::CameraComponentFromActor(Actor);
300     Если (CameraComp)
302       Возвращает CameraComp
305   Иначе
305     Если (UCameraComponent* const CameraComp = Cast<UCameraComponent>(Obj))
307       Если (CameraComp->IsActive())
309         Возвращает CameraComp
314 Возвращает nullptr
```

<a id="sym-1064081"></a>

## FCameraShakeTrackEditor::FCameraShakeTrackEditor

Source/Editor/MovieSceneTools/Private/TrackEditors/CameraShakeTrackEditor.h, строка 38 · prototype

```
FCameraShakeTrackEditor::FCameraShakeTrackEditor(TSharedRef<ISequencer> InSequencer)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064066)

Комментарий исходника

```
Constructor

@param InSequencer The sequencer instance to be used by this tool
```

<a id="sym-1064082"></a>

## FCameraShakeTrackEditor::~FCameraShakeTrackEditor

Source/Editor/MovieSceneTools/Private/TrackEditors/CameraShakeTrackEditor.h, строка 41 · prototype

```
FCameraShakeTrackEditor::~FCameraShakeTrackEditor()
```

Явное объявление · строки 41–41

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1064083"></a>

## FCameraShakeTrackEditor::CreateTrackEditor

Source/Editor/MovieSceneTools/Private/TrackEditors/CameraShakeTrackEditor.h, строка 49 · prototype

```
TSharedRef<ISequencerTrackEditor> FCameraShakeTrackEditor::CreateTrackEditor(TSharedRef<ISequencer> OwningSequencer)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064067)

Комментарий исходника

```
Creates an instance of this class.  Called by a sequencer

@param OwningSequencer The sequencer instance to be used by this tool
@return The new instance of this class
```

<a id="sym-1064084"></a>

## FCameraShakeTrackEditor::GetDisplayName

Source/Editor/MovieSceneTools/Private/TrackEditors/CameraShakeTrackEditor.h, строка 54 · prototype

```
FText FCameraShakeTrackEditor::GetDisplayName() const
```

[Разбор связанной реализации](symbols-1065.md#sym-1064071)

Комментарий исходника

```
ISequencerTrackEditor interface
```

<a id="sym-1064085"></a>

## FCameraShakeTrackEditor::BuildObjectBindingTrackMenu

Source/Editor/MovieSceneTools/Private/TrackEditors/CameraShakeTrackEditor.h, строка 55 · prototype

```
void FCameraShakeTrackEditor::BuildObjectBindingTrackMenu(FMenuBuilder & MenuBuilder,const TArray<FGuid> & ObjectBindings,const UClass * ObjectClass)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064072)

<a id="sym-1064086"></a>

## FCameraShakeTrackEditor::HandleAssetAdded

Source/Editor/MovieSceneTools/Private/TrackEditors/CameraShakeTrackEditor.h, строка 56 · prototype

```
bool FCameraShakeTrackEditor::HandleAssetAdded(UObject * Asset,const FGuid & TargetObjectGuid)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064070)

<a id="sym-1064087"></a>

## FCameraShakeTrackEditor::MakeSectionInterface

Source/Editor/MovieSceneTools/Private/TrackEditors/CameraShakeTrackEditor.h, строка 57 · prototype

```
TSharedRef<ISequencerSection> FCameraShakeTrackEditor::MakeSectionInterface(UMovieSceneSection & SectionObject,UMovieSceneTrack & Track,FGuid ObjectBinding)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064069)

<a id="sym-1064088"></a>

## FCameraShakeTrackEditor::SupportsType

Source/Editor/MovieSceneTools/Private/TrackEditors/CameraShakeTrackEditor.h, строка 58 · prototype

```
bool FCameraShakeTrackEditor::SupportsType(TSubclassOf<UMovieSceneTrack> Type) const
```

[Разбор связанной реализации](symbols-1065.md#sym-1064068)

<a id="sym-1064089"></a>

## FCameraShakeTrackEditor::BuildOutlinerEditWidget

Source/Editor/MovieSceneTools/Private/TrackEditors/CameraShakeTrackEditor.h, строка 59 · prototype

```
TSharedPtr<SWidget> FCameraShakeTrackEditor::BuildOutlinerEditWidget(const FGuid & ObjectBinding,UMovieSceneTrack * Track,const FBuildEditWidgetParams & Params)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064076)

<a id="sym-1064090"></a>

## FCameraShakeTrackEditor::AddKeyInternal

Source/Editor/MovieSceneTools/Private/TrackEditors/CameraShakeTrackEditor.h, строка 64 · prototype

```
FKeyPropertyResult FCameraShakeTrackEditor::AddKeyInternal(FFrameNumber KeyTime,const TArray<TWeakObjectPtr<UObject>> Objects,TSubclassOf<UCameraShakeBase> ShakeClass)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064078)

Комментарий исходника

```
Delegate for AnimatablePropertyChanged in AddKey
```

<a id="sym-1064091"></a>

## FCameraShakeTrackEditor::BuildCameraShakeSubMenu

Source/Editor/MovieSceneTools/Private/TrackEditors/CameraShakeTrackEditor.h, строка 67 · prototype

```
TSharedRef<SWidget> FCameraShakeTrackEditor::BuildCameraShakeSubMenu(FGuid ObjectBinding)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064073)

Комментарий исходника

```
Animation sub menu
```

<a id="sym-1064092"></a>

## FCameraShakeTrackEditor::AddCameraShakeSubMenu

Source/Editor/MovieSceneTools/Private/TrackEditors/CameraShakeTrackEditor.h, строка 68 · prototype

```
void FCameraShakeTrackEditor::AddCameraShakeSubMenu(FMenuBuilder & MenuBuilder,TArray<FGuid> ObjectBindings)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064074)

<a id="sym-1064093"></a>

## FCameraShakeTrackEditor::OnCameraShakeAssetSelected

Source/Editor/MovieSceneTools/Private/TrackEditors/CameraShakeTrackEditor.h, строка 71 · prototype

```
void FCameraShakeTrackEditor::OnCameraShakeAssetSelected(const FAssetData & AssetData,TArray<FGuid> ObjectBindings)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064077)

Комментарий исходника

```
Animation asset selected
```

<a id="sym-1064094"></a>

## FCameraShakeTrackEditor::OnCameraShakeAssetEnterPressed

Source/Editor/MovieSceneTools/Private/TrackEditors/CameraShakeTrackEditor.h, строка 74 · prototype

```
void FCameraShakeTrackEditor::OnCameraShakeAssetEnterPressed(const TArray<FAssetData> & AssetData,TArray<FGuid> ObjectBindings)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064079)

Комментарий исходника

```
Animation asset enter pressed
```

<a id="sym-1064095"></a>

## FCameraShakeTrackEditor::AcquireCameraComponentFromObjectGuid

Source/Editor/MovieSceneTools/Private/TrackEditors/CameraShakeTrackEditor.h, строка 76 · prototype

```
class:UCameraComponent * FCameraShakeTrackEditor::AcquireCameraComponentFromObjectGuid(const FGuid & Guid)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064080)

<a id="sym-1064096"></a>

## FCameraShakeSectionBase::FCameraShakeSectionBase

Source/Editor/MovieSceneTools/Private/TrackEditors/CameraShakeTrackEditorBase.cpp, строка 32 · function

```
FCameraShakeSectionBase::FCameraShakeSectionBase(const TSharedPtr<ISequencer> InSequencer,UMovieSceneSection & InSection,const FGuid & InObjectBindingId)
```

AST · строки 32–37

```
33 Инициализирует — : SequencerPtr(InSequencer) , SectionPtr(&InSection) , ObjectBindingId(InObjectBindingId)
36 Пустое тело функции.
```

<a id="sym-1064097"></a>

## FCameraShakeSectionBase::GetSectionTitle

Source/Editor/MovieSceneTools/Private/TrackEditors/CameraShakeTrackEditorBase.cpp, строка 39 · function

```
FText FCameraShakeSectionBase::GetSectionTitle() const
```

AST · строки 39–81

```
41 Объявляет — const TSubclassOf<UCameraShakeBase> ShakeClass = GetCameraShakeClass();
42 Если (const UClass* ShakeClassPtr = ShakeClass.Get())
44   Объявляет — FCameraShakeDuration ShakeDuration;
45   Объявляет — const bool bHasDuration = UCameraShakeBase::GetCameraShakeDuration(ShakeClass, ShakeDuration);
46   Если (bHasDuration)
48     Если (ShakeDuration.IsFixed())
50       Если (ShakeDuration.Get() > SMALL_NUMBER)
52         Возвращает FText::FromString(ShakeClassPtr->GetName())
54       Иначе
56         Возвращает FText::Format(LOCTEXT("ShakeHasNoDurationWarning", "{0} (warning: shake has no duration)"), FText::FromString(ShakeClassPtr->GetName()))
59     Иначе
59       Если (ShakeDuration.IsCustom())
61         Если (ShakeDuration.Get() > SMALL_NUMBER)
63           Возвращает FText::FromString(ShakeClassPtr->GetName())
65         Иначе
67           Возвращает FText::Format(LOCTEXT("ShakeHasCustomDurationWarning", "{0} (warning: shake has undefined custom duration)"), FText::FromString(ShakeClassPtr->GetName()))
70       Иначе
70         Если (ShakeDuration.IsInfinite())
72           Возвращает FText::FromString(ShakeClassPtr->GetName())
75   Иначе
77     Возвращает FText::Format(LOCTEXT("ShakeIsInvalidWarning", "{0} (warning: shake is invalid)"), FText::FromString(ShakeClassPtr->GetName()))
80 Возвращает LOCTEXT("NoCameraShake", "No Camera Shake")
```

<a id="sym-1064098"></a>

## FCameraShakeSectionBase::GetSectionObject

Source/Editor/MovieSceneTools/Private/TrackEditors/CameraShakeTrackEditorBase.cpp, строка 83 · function

```
UMovieSceneSection * FCameraShakeSectionBase::GetSectionObject()
```

Возвращает результат SectionPtr.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 83–86

```
85 Возвращает SectionPtr.Get()
```

<a id="sym-1064099"></a>

## FCameraShakeSectionBase::GetSequencer

Source/Editor/MovieSceneTools/Private/TrackEditors/CameraShakeTrackEditorBase.cpp, строка 88 · function

```
TSharedPtr<ISequencer> FCameraShakeSectionBase::GetSequencer() const
```

Возвращает результат SequencerPtr.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 88–91

```
90 Возвращает SequencerPtr.Pin()
```

<a id="sym-1064100"></a>

## FCameraShakeSectionBase::GetObjectBinding

Source/Editor/MovieSceneTools/Private/TrackEditors/CameraShakeTrackEditorBase.cpp, строка 93 · function

```
FGuid FCameraShakeSectionBase::GetObjectBinding() const
```

AST · строки 93–96

```
95 Возвращает ObjectBindingId
```

<a id="sym-1064101"></a>

## FCameraShakeSectionBase::IsReadOnly

Source/Editor/MovieSceneTools/Private/TrackEditors/CameraShakeTrackEditorBase.cpp, строка 98 · function

```
bool FCameraShakeSectionBase::IsReadOnly() const
```

AST · строки 98–101

```
100 Возвращает SectionPtr.IsValid() ? SectionPtr.Get()->IsReadOnly() : false
```

<a id="sym-1064102"></a>

## FCameraShakeSectionBase::OnPaintSection

Source/Editor/MovieSceneTools/Private/TrackEditors/CameraShakeTrackEditorBase.cpp, строка 103 · function

```
int32 FCameraShakeSectionBase::OnPaintSection(FSequencerSectionPainter & Painter) const
```

AST · строки 103–265

```
105 Объявляет — static const FSlateBrush* GenericDivider = FAppStyle::GetBrush("Sequencer.GenericDivider");
107 Записывает в Painter.LayerId значение Painter.PaintSectionBackground()
109 Объявляет — const UMovieSceneSection* SectionObject = SectionPtr.Get();
110 Объявляет — const TSharedPtr<ISequencer> Sequencer = SequencerPtr.Pin();
111 Если (SectionObject == nullptr || !Sequencer.IsValid())
113   Возвращает Painter.LayerId
116 Объявляет — const UMovieSceneSequence* FocusedSequence = Sequencer->GetFocusedMovieSceneSequence();
117 Если (FocusedSequence == nullptr)
119   Возвращает Painter.LayerId
122 Объявляет — const FTimeToPixel& TimeConverter = Painter.GetTimeConverter();
123 Объявляет — const FFrameRate TickResolution = FocusedSequence->GetMovieScene()->GetTickResolution();
125 Объявляет — const ESlateDrawEffect DrawEffects = Painter.bParentEnabled ? ESlateDrawEffect::None : ESlateDrawEffect::DisabledEffect;
126 Объявляет — const TRange<FFrameNumber> SectionRange = SectionObject->GetRange();
127 Объявляет — const int32 SectionSize = UE::MovieScene::DiscreteSize(SectionRange);
128 Объявляет — const float SectionDuration = FFrameNumber(SectionSize) / TickResolution;
130 Объявляет — const float SectionStartTime = SectionObject->GetInclusiveStartFrame() / TickResolution;
131 Объявляет — const float SectionStartTimeInPixels = TimeConverter.SecondsToPixel(SectionStartTime);
132 Объявляет — const float SectionEndTime = SectionObject->GetExclusiveEndFrame() / TickResolution;
133 Объявляет — const float SectionEndTimeInPixels = TimeConverter.SecondsToPixel(SectionEndTime);
135 Объявляет — const TSubclassOf<UCameraShakeBase> CameraShakeClass = GetCameraShakeClass();
136 Объявляет — const bool bHasValidCameraShake = (CameraShakeClass.Get() != nullptr);
137 Если (bHasValidCameraShake)
139   Объявляет — FCameraShakeDuration ShakeDuration;
140   Вызывает UCameraShakeBase::GetCameraShakeDuration(CameraShakeClass, ShakeDuration)
142   Объявляет — const float ShakeEndInPixels = (ShakeDuration.IsFixed() || ShakeDuration.IsCustomWithHint()) ? TimeConverter.SecondsToPixel(FMath::Min(SectionStartTime + ShakeDuration.Get(), SectionEndTime)) : SectionEndTimeInPixels;
145   Объявляет — const bool bSectionContainsEntireShake = ((ShakeDuration.IsFixed() || ShakeDuration.IsCustomWithHint()) && SectionDuration > ShakeDuration.Get());
147   Если (ShakeDuration.IsFixed() || ShakeDuration.IsCustomWithHint())
149     Если (bSectionContainsEntireShake && SectionRange.HasLowerBound())
152       Объявляет — float OffsetPixel = ShakeEndInPixels - SectionStartTimeInPixels;
154       Вызывает FSlateDrawElement::MakeBox( Painter.DrawElements, Painter.LayerId++, Painter.SectionGeometry.MakeChild( FVector2D(2.f, Painter.SectionGeometry.Size.Y - 2.f), FSlateLayoutTransform(FVector2D(OffsetPixel, 1.f)) ).ToPaintGeometry(), GenericDivider, DrawEffects )
166       Объявляет — const float OverflowSizeInPixels = SectionEndTimeInPixels - ShakeEndInPixels;
168       Вызывает FSlateDrawElement::MakeBox( Painter.DrawElements, Painter.LayerId++, Painter.SectionGeometry.MakeChild( FVector2D(OverflowSizeInPixels, Painter.SectionGeometry.Size.Y), FSlateLayoutTransform(FVector2D(OffsetPixel, 0)) ).ToPaintGeometry(), FAppStyle::GetBrush("WhiteBrush"), ESlateDrawEffect::None, FLinearColor::Black.CopyWithNewOpacity(0.5f) )
181     Объявляет — float ShakeBlendIn = 0.f, ShakeBlendOut = 0.f;
182     Вызывает UCameraShakeBase::GetCameraShakeBlendTimes(CameraShakeClass, ShakeBlendIn, ShakeBlendOut)
186     Объявляет — const FLinearColor LineColor(0.25f, 0.25f, 1.f, 0.75f);
188     Объявляет — const bool bHasBlendIn = (ShakeBlendIn > SMALL_NUMBER);
189     Объявляет — const bool bHasBlendOut = (ShakeBlendOut > SMALL_NUMBER);
191     Объявляет — float ShakeBlendInEndInPixels = TimeConverter.SecondsToPixel(SectionStartTime + ShakeBlendIn);
192     Объявляет — float ShakeBlendOutStartInPixels = ShakeEndInPixels - TimeConverter.SecondsDeltaToPixel(ShakeBlendOut);
193     Если (ShakeBlendInEndInPixels > ShakeBlendOutStartInPixels)
197       Записывает в ShakeBlendInEndInPixels значение ShakeBlendOutStartInPixels = (ShakeBlendInEndInPixels + ShakeBlendOutStartInPixels) / 2.f
200     Объявляет — TArray<FVector2D> LinePoints;
202     Если (bHasBlendIn)
204       Вызывает LinePoints.Add(FVector2D(SectionStartTimeInPixels, Painter.SectionGeometry.Size.Y - 2.f))
205       Вызывает LinePoints.Add(FVector2D(ShakeBlendInEndInPixels, 2.f))
207     Иначе
209       Вызывает LinePoints.Add(FVector2D(SectionStartTimeInPixels, 2.f))
212     Если (bHasBlendOut)
214       Вызывает LinePoints.Add(FVector2D(ShakeBlendOutStartInPixels, 2.f))
215       Вызывает LinePoints.Add(FVector2D(ShakeEndInPixels, Painter.SectionGeometry.Size.Y - 2.f))
217     Иначе
219       Вызывает LinePoints.Add(FVector2D(ShakeEndInPixels, 2.f))
222     Вызывает FSlateDrawElement::MakeLines( Painter.DrawElements, Painter.LayerId++, Painter.SectionGeometry.ToPaintGeometry(), LinePoints, DrawEffects, LineColor)
231   Иначе
234     Объявляет — const float SectionDurationInPixels = TimeConverter.SecondsDeltaToPixel(SectionDuration);
235     Вызывает FSlateDrawElement::MakeBox( Painter.DrawElements, Painter.LayerId++, Painter.SectionGeometry.MakeChild( FVector2D(SectionDurationInPixels, Painter.SectionGeometry.Size.Y), FSlateLayoutTransform(FVector2D(SectionStartTimeInPixels, 0)) ).ToPaintGeometry(), FAppStyle::GetBrush("WhiteBrush"), ESlateDrawEffect::None, FLinearColor(1.f, 0.5f, 0.f, 0.5f) )
248 Иначе
250   Объявляет — const float SectionDurationInPixels = TimeConverter.SecondsDeltaToPixel(SectionDuration);
251   Вызывает FSlateDrawElement::MakeBox( Painter.DrawElements, Painter.LayerId++, Painter.SectionGeometry.MakeChild( FVector2D(SectionDurationInPixels, Painter.SectionGeometry.Size.Y), FSlateLayoutTransform(FVector2D(SectionStartTimeInPixels, 0)) ).ToPaintGeometry(), FAppStyle::GetBrush("WhiteBrush"), ESlateDrawEffect::None, FLinearColor::Red.CopyWithNewOpacity(0.5f) )
264 Возвращает Painter.LayerId
```

<a id="sym-1064103"></a>

## FCameraShakeSectionBase::GetCameraShakeDefaultObject

Source/Editor/MovieSceneTools/Private/TrackEditors/CameraShakeTrackEditorBase.cpp, строка 267 · function

```
const UCameraShakeBase * FCameraShakeSectionBase::GetCameraShakeDefaultObject() const
```

AST · строки 267–275

```
269 Объявляет — const TSubclassOf<UCameraShakeBase> ShakeClass = GetCameraShakeClass();
270 Если (const UClass* ShakeClassPtr = ShakeClass.Get())
272   Возвращает ShakeClassPtr->GetDefaultObject<UCameraShakeBase>()
274 Возвращает nullptr
```

<a id="sym-1064104"></a>

## FCameraShakeSectionBase::FCameraShakeSectionBase

Source/Editor/MovieSceneTools/Private/TrackEditors/CameraShakeTrackEditorBase.h, строка 26 · prototype

```
FCameraShakeSectionBase::FCameraShakeSectionBase(const TSharedPtr<ISequencer> InSequencer,UMovieSceneSection & InSection,const FGuid & InObjectBindingId)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064096)

<a id="sym-1064105"></a>

## FCameraShakeSectionBase::GetSectionTitle

Source/Editor/MovieSceneTools/Private/TrackEditors/CameraShakeTrackEditorBase.h, строка 28 · prototype

```
FText FCameraShakeSectionBase::GetSectionTitle() const
```

[Разбор связанной реализации](symbols-1065.md#sym-1064097)

<a id="sym-1064106"></a>

## FCameraShakeSectionBase::GetSectionObject

Source/Editor/MovieSceneTools/Private/TrackEditors/CameraShakeTrackEditorBase.h, строка 29 · prototype

```
UMovieSceneSection * FCameraShakeSectionBase::GetSectionObject()
```

[Разбор связанной реализации](symbols-1065.md#sym-1064098)

<a id="sym-1064107"></a>

## FCameraShakeSectionBase::IsReadOnly

Source/Editor/MovieSceneTools/Private/TrackEditors/CameraShakeTrackEditorBase.h, строка 30 · prototype

```
bool FCameraShakeSectionBase::IsReadOnly() const
```

[Разбор связанной реализации](symbols-1065.md#sym-1064101)

<a id="sym-1064108"></a>

## FCameraShakeSectionBase::OnPaintSection

Source/Editor/MovieSceneTools/Private/TrackEditors/CameraShakeTrackEditorBase.h, строка 31 · prototype

```
int32 FCameraShakeSectionBase::OnPaintSection(FSequencerSectionPainter & Painter) const
```

[Разбор связанной реализации](symbols-1065.md#sym-1064102)

<a id="sym-1064109"></a>

## FCameraShakeSectionBase::GetCameraShakeClass

Source/Editor/MovieSceneTools/Private/TrackEditors/CameraShakeTrackEditorBase.h, строка 34 · prototype

```
TSubclassOf<UCameraShakeBase> FCameraShakeSectionBase::GetCameraShakeClass() const
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1064110"></a>

## FCameraShakeSectionBase::GetSequencer

Source/Editor/MovieSceneTools/Private/TrackEditors/CameraShakeTrackEditorBase.h, строка 36 · prototype

```
TSharedPtr<ISequencer> FCameraShakeSectionBase::GetSequencer() const
```

[Разбор связанной реализации](symbols-1065.md#sym-1064099)

<a id="sym-1064111"></a>

## FCameraShakeSectionBase::GetObjectBinding

Source/Editor/MovieSceneTools/Private/TrackEditors/CameraShakeTrackEditorBase.h, строка 37 · prototype

```
FGuid FCameraShakeSectionBase::GetObjectBinding() const
```

[Разбор связанной реализации](symbols-1065.md#sym-1064100)

<a id="sym-1064112"></a>

## FCameraShakeSectionBase::GetSectionObjectAs

Source/Editor/MovieSceneTools/Private/TrackEditors/CameraShakeTrackEditorBase.h, строка 40 · function

```
SectionClass * FCameraShakeSectionBase::GetSectionObjectAs() const
```

AST · строки 40–43

```
42 Возвращает Cast<SectionClass>(SectionPtr.Get())
```

<a id="sym-1064113"></a>

## FCameraShakeSectionBase::GetCameraShakeDefaultObject

Source/Editor/MovieSceneTools/Private/TrackEditors/CameraShakeTrackEditorBase.h, строка 46 · prototype

```
const UCameraShakeBase * FCameraShakeSectionBase::GetCameraShakeDefaultObject() const
```

[Разбор связанной реализации](symbols-1065.md#sym-1064103)

<a id="sym-1064114"></a>

## FCinematicShotTrackEditor::FCinematicShotTrackEditor

Source/Editor/MovieSceneTools/Private/TrackEditors/CinematicShotTrackEditor.cpp, строка 47 · function

```
FCinematicShotTrackEditor::FCinematicShotTrackEditor(TSharedRef<ISequencer> InSequencer)
```

AST · строки 47–51

```
48 Инициализирует — : FSubTrackEditor(InSequencer)
50 Записывает в ThumbnailPool значение MakeShareable(new FTrackEditorThumbnailPool(InSequencer))
```

<a id="sym-1064115"></a>

## FCinematicShotTrackEditor::CreateTrackEditor

Source/Editor/MovieSceneTools/Private/TrackEditors/CinematicShotTrackEditor.cpp, строка 54 · function

```
TSharedRef<ISequencerTrackEditor> FCinematicShotTrackEditor::CreateTrackEditor(TSharedRef<ISequencer> InSequencer)
```

AST · строки 54–57

```
56 Возвращает MakeShareable(new FCinematicShotTrackEditor(InSequencer))
```

<a id="sym-1064116"></a>

## FCinematicShotTrackEditor::GetCinematicShotCamera

Source/Editor/MovieSceneTools/Private/TrackEditors/CinematicShotTrackEditor.cpp, строка 59 · function

```
TWeakObjectPtr<AActor> FCinematicShotTrackEditor::GetCinematicShotCamera() const
```

AST · строки 59–63

```
61 Объявляет — const UCameraComponent* Camera = GetSequencer()->GetLastEvaluatedCameraCut().Get();
62 Возвращает Camera ? Camera->GetOwner() : nullptr
```

<a id="sym-1064117"></a>

## FCinematicShotTrackEditor::GetDisplayName

Source/Editor/MovieSceneTools/Private/TrackEditors/CinematicShotTrackEditor.cpp, строка 69 · function

```
FText FCinematicShotTrackEditor::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "ShotTrackEditor_DisplayName", "Shot". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 69–72

```
71 Возвращает LOCTEXT("ShotTrackEditor_DisplayName", "Shot")
```

<a id="sym-1064118"></a>

## FCinematicShotTrackEditor::BuildOutlinerColumnWidget

Source/Editor/MovieSceneTools/Private/TrackEditors/CinematicShotTrackEditor.cpp, строка 74 · function

```
TSharedPtr<SWidget> FCinematicShotTrackEditor::BuildOutlinerColumnWidget(const FBuildColumnWidgetParams & Params,const FName & ColumnName)
```

AST · строки 74–139

```
76 Объявляет — using namespace UE::Sequencer;
78 Если (ColumnName == FCommonOutlinerNames::Add)
80   Возвращает UE::Sequencer::MakeAddButton( LOCTEXT("CinematicShotText", "Shot"), FOnGetContent::CreateSP(this, &FCinematicShotTrackEditor::HandleAddSubSequenceComboButtonGetMenuContent, Params.ViewModel.AsWeak()), Params.ViewModel)
87 Объявляет — ITrackRowExtension* TrackRowExt = Params.ViewModel->CastThis<ITrackRowExtension>();
88 Если (!TrackRowExt)
90   Объявляет — bool bAddCameraLock = false;
91   Если (ColumnName == FCommonOutlinerNames::Nav)
93     Записывает в bAddCameraLock значение true
95   Иначе
95     Если (ColumnName == FCommonOutlinerNames::KeyFrame)
98       Записывает в bAddCameraLock значение Params.TreeViewRow->IsColumnVisible(FCommonOutlinerNames::Nav) == false
100     Иначе
100       Если (ColumnName == FCommonOutlinerNames::Edit)
103         Записывает в bAddCameraLock значение Params.TreeViewRow->IsColumnVisible(FCommonOutlinerNames::Nav) == false && Params.TreeViewRow->IsColumnVisible(FCommonOutlinerNames::KeyFrame) == false
107   Если (bAddCameraLock)
109     Объявляет — TSharedRef<SWidget> Button = SNew(SCheckBox) .Style(FAppStyle::Get(), "Sequencer.Outliner.ToggleButton") .Type(ESlateCheckBoxType::ToggleButton) .IsFocusable(false) .IsChecked(this, &FCinematicShotTrackEditor::AreShotsLocked) .OnCheckStateChanged(this, &FCinematicShotTrackEditor::OnLockShotsClicked) .ToolTipText(this, &FCinematicShotTrackEditor::GetLockShotsToolTip) [ SNew(SImage) .Image(FAppStyle::GetBrush("Sequencer.Outliner.CameraLock")) ];
121     Если (ColumnName == FCommonOutlinerNames::Edit)
124       Возвращает SNew(SBox) .HAlign(HAlign_Left) .Padding(4.f, 0.f) [ Button ]
131     Иначе
133       Возвращает Button
138 Возвращает FMovieSceneTrackEditor::BuildOutlinerColumnWidget(Params, ColumnName)
```

<a id="sym-1064119"></a>

## FCinematicShotTrackEditor::MakeSectionInterface

Source/Editor/MovieSceneTools/Private/TrackEditors/CinematicShotTrackEditor.cpp, строка 141 · function

```
TSharedRef<ISequencerSection> FCinematicShotTrackEditor::MakeSectionInterface(UMovieSceneSection & SectionObject,UMovieSceneTrack & Track,FGuid ObjectBinding)
```

AST · строки 141–147

```
143 Вызывает check(SupportsType(SectionObject.GetOuter()->GetClass()))
145 Объявляет — UMovieSceneCinematicShotSection& SectionObjectImpl = *CastChecked<UMovieSceneCinematicShotSection>(&SectionObject);
146 Возвращает MakeShareable(new FCinematicShotSection(GetSequencer(), SectionObjectImpl, SharedThis(this), ThumbnailPool))
```

<a id="sym-1064120"></a>

## FCinematicShotTrackEditor::SupportsSequence

Source/Editor/MovieSceneTools/Private/TrackEditors/CinematicShotTrackEditor.cpp, строка 149 · function

```
bool FCinematicShotTrackEditor::SupportsSequence(UMovieSceneSequence * InSequence) const
```

AST · строки 149–153

```
151 Объявляет — ETrackSupport TrackSupported = InSequence ? InSequence->IsTrackSupported(UMovieSceneCinematicShotTrack::StaticClass()) : ETrackSupport::NotSupported;
152 Возвращает TrackSupported == ETrackSupport::Supported
```

<a id="sym-1064121"></a>

## FCinematicShotTrackEditor::Tick

Source/Editor/MovieSceneTools/Private/TrackEditors/CinematicShotTrackEditor.cpp, строка 155 · function

```
void FCinematicShotTrackEditor::Tick(float DeltaTime)
```

AST · строки 155–187

```
157 Объявляет — TSharedPtr<ISequencer> SequencerPin = GetSequencer();
158 Если (!SequencerPin.IsValid())
160   Завершает вызов без значения
163 Объявляет — EMovieScenePlayerStatus::Type PlaybackState = SequencerPin->GetPlaybackStatus();
165 Объявляет — UObject* PlaybackContext = SequencerPin->GetSharedPlaybackState()->GetPlaybackContext();
166 Объявляет — UWorld* World = PlaybackContext ? PlaybackContext->GetWorld() : nullptr;
168 Объявляет — const bool bIsInPIEOrSimulate = GEditor->PlayWorld != NULL || GEditor->bIsSimulatingInEditor;
171 Если (FSlateThrottleManager::Get().IsAllowingExpensiveTasks() && PlaybackState != EMovieScenePlayerStatus::Playing && PlaybackState != EMovieScenePlayerStatus::Scrubbing && (!bIsInPIEOrSimulate || (bIsInPIEOrSimulate && GEditor->PlayWorld == World)) )
176   Вызывает SequencerPin->EnterSilentMode()
178   Объявляет — FFrameTime SavedTime = SequencerPin->GetGlobalTime().Time;
180   Если (DeltaTime > 0.f && ThumbnailPool->DrawThumbnails())
182     Вызывает SequencerPin->SetGlobalTime(SavedTime)
185   Вызывает SequencerPin->ExitSilentMode()
```

<a id="sym-1064122"></a>

## FCinematicShotTrackEditor::BuildTrackContextMenu

Source/Editor/MovieSceneTools/Private/TrackEditors/CinematicShotTrackEditor.cpp, строка 189 · function

```
void FCinematicShotTrackEditor::BuildTrackContextMenu(FMenuBuilder & MenuBuilder,UMovieSceneTrack * Track)
```

AST · строки 189–222

```
191 Вызывает MenuBuilder.BeginSection("Import/Export", NSLOCTEXT("Sequencer", "ImportExportMenuSectionName", "Import/Export"))
193 Вызывает MenuBuilder.AddMenuEntry( NSLOCTEXT( "Sequencer", "ImportEDL", "Import EDL..." ), NSLOCTEXT( "Sequencer", "ImportEDLTooltip", "Import Edit Decision List (EDL) for non-linear editors." ), FSlateIcon(), FUIAction( FExecuteAction::CreateRaw(this, &FCinematicShotTrackEditor::ImportEDL )))
200 Вызывает MenuBuilder.AddMenuEntry( NSLOCTEXT( "Sequencer", "ExportEDL", "Export EDL..." ), NSLOCTEXT( "Sequencer", "ExportEDLTooltip", "Export Edit Decision List (EDL) for non-linear editors." ), FSlateIcon(), FUIAction( FExecuteAction::CreateRaw(this, &FCinematicShotTrackEditor::ExportEDL )))
207 Вызывает MenuBuilder.AddMenuEntry( NSLOCTEXT("Sequencer", "ImportFCPXML", "Import Final Cut Pro 7 XML..."), NSLOCTEXT("Sequencer", "ImportFCPXMLTooltip", "Import Final Cut Pro 7 XML file for non-linear editors."), FSlateIcon(), FUIAction( FExecuteAction::CreateRaw(this, &FCinematicShotTrackEditor::ImportFCPXML )))
214 Вызывает MenuBuilder.AddMenuEntry( NSLOCTEXT("Sequencer", "ExportFCPXML", "Export Final Cut Pro 7 XML..."), NSLOCTEXT("Sequencer", "ExportFCPXMLTooltip", "Export Final Cut Pro 7 XML file for non-linear editors."), FSlateIcon(), FUIAction( FExecuteAction::CreateRaw(this, &FCinematicShotTrackEditor::ExportFCPXML )))
221 Вызывает MenuBuilder.EndSection()
```

<a id="sym-1064123"></a>

## FCinematicShotTrackEditor::RenderShots

Source/Editor/MovieSceneTools/Private/TrackEditors/CinematicShotTrackEditor.cpp, строка 224 · function

```
void FCinematicShotTrackEditor::RenderShots(const TArray<UMovieSceneCinematicShotSection * > & Sections)
```

AST · строки 224–227

```
226 Вызывает GetSequencer()->RenderMovie(Sections)
```

<a id="sym-1064124"></a>

## FCinematicShotTrackEditor::GetSubTrackName

Source/Editor/MovieSceneTools/Private/TrackEditors/CinematicShotTrackEditor.cpp, строка 232 · function

```
FText FCinematicShotTrackEditor::GetSubTrackName() const
```

Возвращает результат LOCTEXT с аргументами "ShotTrackName", "Shot Track". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 232–235

```
234 Возвращает LOCTEXT("ShotTrackName", "Shot Track")
```

<a id="sym-1064125"></a>

## FCinematicShotTrackEditor::GetSubTrackToolTip

Source/Editor/MovieSceneTools/Private/TrackEditors/CinematicShotTrackEditor.cpp, строка 237 · function

```
FText FCinematicShotTrackEditor::GetSubTrackToolTip() const
```

Возвращает результат LOCTEXT с аргументами "ShotTrackToolTip", "A cinematic shot track.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 237–240

```
239 Возвращает LOCTEXT("ShotTrackToolTip", "A cinematic shot track.")
```

<a id="sym-1064126"></a>

## FCinematicShotTrackEditor::GetSubTrackBrushName

Source/Editor/MovieSceneTools/Private/TrackEditors/CinematicShotTrackEditor.cpp, строка 242 · function

```
FName FCinematicShotTrackEditor::GetSubTrackBrushName() const
```

Возвращает результат TEXT с аргументами "Sequencer.Tracks.CinematicShot". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 242–245

```
244 Возвращает TEXT("Sequencer.Tracks.CinematicShot")
```

<a id="sym-1064127"></a>

## FCinematicShotTrackEditor::GetSubSectionDisplayName

Source/Editor/MovieSceneTools/Private/TrackEditors/CinematicShotTrackEditor.cpp, строка 247 · function

```
FString FCinematicShotTrackEditor::GetSubSectionDisplayName(const UMovieSceneSubSection * Section) const
```

AST · строки 247–250

```
249 Возвращает Cast<UMovieSceneCinematicShotSection>(Section)->GetShotDisplayName()
```

<a id="sym-1064128"></a>

## FCinematicShotTrackEditor::GetDefaultSubsequenceName

Source/Editor/MovieSceneTools/Private/TrackEditors/CinematicShotTrackEditor.cpp, строка 252 · function

```
FString FCinematicShotTrackEditor::GetDefaultSubsequenceName() const
```

AST · строки 252–256

```
254 Объявляет — const UMovieSceneToolsProjectSettings* ProjectSettings = GetDefault<UMovieSceneToolsProjectSettings>();
255 Возвращает ProjectSettings->ShotPrefix
```

<a id="sym-1064129"></a>

## FCinematicShotTrackEditor::GetDefaultSubsequenceDirectory

Source/Editor/MovieSceneTools/Private/TrackEditors/CinematicShotTrackEditor.cpp, строка 258 · function

```
FString FCinematicShotTrackEditor::GetDefaultSubsequenceDirectory() const
```

AST · строки 258–262

```
260 Объявляет — const UMovieSceneToolsProjectSettings* ProjectSettings = GetDefault<UMovieSceneToolsProjectSettings>();
261 Возвращает ProjectSettings->ShotDirectory
```

<a id="sym-1064130"></a>

## FCinematicShotTrackEditor::GetSubTrackClass

Source/Editor/MovieSceneTools/Private/TrackEditors/CinematicShotTrackEditor.cpp, строка 264 · function

```
TSubclassOf<UMovieSceneSubTrack> FCinematicShotTrackEditor::GetSubTrackClass() const
```

Возвращает результат UMovieSceneCinematicShotTrack::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 264–267

```
266 Возвращает UMovieSceneCinematicShotTrack::StaticClass()
```

<a id="sym-1064131"></a>

## FCinematicShotTrackEditor::HandleAddSubTrackMenuEntryCanExecute

Source/Editor/MovieSceneTools/Private/TrackEditors/CinematicShotTrackEditor.cpp, строка 269 · function

```
bool FCinematicShotTrackEditor::HandleAddSubTrackMenuEntryCanExecute() const
```

AST · строки 269–274

```
271 Объявляет — UMovieScene* FocusedMovieScene = GetFocusedMovieScene();
273 Возвращает ((FocusedMovieScene != nullptr) && (FocusedMovieScene->FindTrack<UMovieSceneCinematicShotTrack>() == nullptr))
```

<a id="sym-1064132"></a>

## FCinematicShotTrackEditor::CanHandleAssetAdded

Source/Editor/MovieSceneTools/Private/TrackEditors/CinematicShotTrackEditor.cpp, строка 276 · function

```
bool FCinematicShotTrackEditor::CanHandleAssetAdded(UMovieSceneSequence * Sequence) const
```

AST · строки 276–280

```
279 Возвращает Sequence->GetMovieScene()->GetCameraCutTrack() != nullptr
```

<a id="sym-1064133"></a>

## FCinematicShotTrackEditor::AreShotsLocked

Source/Editor/MovieSceneTools/Private/TrackEditors/CinematicShotTrackEditor.cpp, строка 282 · function

```
ECheckBoxState FCinematicShotTrackEditor::AreShotsLocked() const
```

AST · строки 282–292

```
284 Если (GetSequencer()->IsPerspectiveViewportCameraCutEnabled())
286   Возвращает ECheckBoxState::Checked
288 Иначе
290   Возвращает ECheckBoxState::Unchecked
```

<a id="sym-1064134"></a>

## FCinematicShotTrackEditor::OnLockShotsClicked

Source/Editor/MovieSceneTools/Private/TrackEditors/CinematicShotTrackEditor.cpp, строка 295 · function

```
void FCinematicShotTrackEditor::OnLockShotsClicked(ECheckBoxState CheckBoxState)
```

AST · строки 295–312

```
297 Объявляет — TSharedPtr<ISequencer> SequencerPtr = GetSequencer();
299 Объявляет — const bool bEnableCameraCuts = (CheckBoxState == ECheckBoxState::Checked);
300 Вызывает SequencerPtr->SetPerspectiveViewportCameraCutEnabled(bEnableCameraCuts)
302 Объявляет — bool bNeedsRestoreViewport = true;
303 Если (const USequencerSettings* SequencerSettings = SequencerPtr->GetSequencerSettings())
305   Записывает в bNeedsRestoreViewport значение SequencerSettings->GetRestoreOriginalViewportOnCameraCutUnlock()
308 Объявляет — UMovieSceneEntitySystemLinker* Linker = SequencerPtr->GetEvaluationTemplate().GetEntitySystemLinker();
309 Вызывает UMovieSceneCameraCutTrackInstance::ToggleCameraCutLock(Linker, bEnableCameraCuts, bNeedsRestoreViewport)
311 Вызывает SequencerPtr->ForceEvaluate()
```

<a id="sym-1064135"></a>

## FCinematicShotTrackEditor::GetLockShotsToolTip

Source/Editor/MovieSceneTools/Private/TrackEditors/CinematicShotTrackEditor.cpp, строка 314 · function

```
FText FCinematicShotTrackEditor::GetLockShotsToolTip() const
```

AST · строки 314–319

```
316 Возвращает AreShotsLocked() == ECheckBoxState::Checked ? LOCTEXT("UnlockShots", "Unlock Viewport from Shots") : LOCTEXT("LockShots", "Lock Viewport to Shots")
```

<a id="sym-1064136"></a>

## GetMovieSceneCapture

Source/Editor/MovieSceneTools/Private/TrackEditors/CinematicShotTrackEditor.cpp, строка 321 · function

```
UAutomatedLevelSequenceCapture * GetMovieSceneCapture()
```

AST · строки 321–336

```
323 Объявляет — UAutomatedLevelSequenceCapture* MovieSceneCapture = Cast<UAutomatedLevelSequenceCapture>(IMovieSceneCaptureModule::Get().GetFirstActiveMovieSceneCapture());
324 Если (!MovieSceneCapture)
326   Записывает в MovieSceneCapture значение FindObject<UAutomatedLevelSequenceCapture>(GetTransientPackage(), *UAutomatedLevelSequenceCapture::AutomatedLevelSequenceCaptureUIName.ToString())
329 Если (!MovieSceneCapture)
331   Записывает в MovieSceneCapture значение NewObject<UAutomatedLevelSequenceCapture>(GetTransientPackage(), UAutomatedLevelSequenceCapture::StaticClass(), UMovieSceneCapture::MovieSceneCaptureUIName, RF_Transient)
332   Вызывает MovieSceneCapture->LoadFromConfig()
335 Возвращает MovieSceneCapture
```

<a id="sym-1064137"></a>

## FCinematicShotTrackEditor::ImportEDL

Source/Editor/MovieSceneTools/Private/TrackEditors/CinematicShotTrackEditor.cpp, строка 338 · function

```
void FCinematicShotTrackEditor::ImportEDL()
```

AST · строки 338–365

```
340 Объявляет — UMovieSceneSequence* FocusedSequence = GetSequencer()->GetFocusedMovieSceneSequence();
341 Если (!FocusedSequence)
343   Завершает вызов без значения
346 Объявляет — UMovieScene* MovieScene = FocusedSequence->GetMovieScene();
347 Если (!MovieScene)
349   Завершает вызов без значения
352 Объявляет — UAutomatedLevelSequenceCapture* MovieSceneCapture = GetMovieSceneCapture();
353 Если (!MovieSceneCapture)
355   Завершает вызов без значения
358 Объявляет — const FMovieSceneCaptureSettings& Settings = MovieSceneCapture->GetSettings();
359 Объявляет — FString SaveDirectory = FPaths::ConvertRelativePathToFull(Settings.OutputDirectory.Path);
361 Если (MovieSceneToolHelpers::ShowImportEDLDialog(MovieScene, MovieScene->GetDisplayRate(), SaveDirectory))
363   Вызывает GetSequencer()->NotifyMovieSceneDataChanged( EMovieSceneDataChangeType::MovieSceneStructureItemsChanged )
```

<a id="sym-1064138"></a>

## FCinematicShotTrackEditor::ExportEDL

Source/Editor/MovieSceneTools/Private/TrackEditors/CinematicShotTrackEditor.cpp, строка 368 · function

```
void FCinematicShotTrackEditor::ExportEDL()
```

AST · строки 368–394

```
370 Объявляет — UMovieSceneSequence* FocusedSequence = GetSequencer()->GetFocusedMovieSceneSequence();
371 Если (!FocusedSequence)
373   Завершает вызов без значения
376 Объявляет — UMovieScene* MovieScene = FocusedSequence->GetMovieScene();
377 Если (!MovieScene)
379   Завершает вызов без значения
382 Объявляет — UAutomatedLevelSequenceCapture* MovieSceneCapture = GetMovieSceneCapture();
383 Если (!MovieSceneCapture)
385   Завершает вызов без значения
388 Объявляет — const FMovieSceneCaptureSettings& Settings = MovieSceneCapture->GetSettings();
389 Объявляет — FString SaveDirectory = FPaths::ConvertRelativePathToFull(Settings.OutputDirectory.Path);
390 Объявляет — int32 HandleFrames = Settings.HandleFrames;
391 Объявляет — FString MovieExtension = Settings.MovieExtension;
393 Вызывает MovieSceneToolHelpers::ShowExportEDLDialog(MovieScene, MovieScene->GetDisplayRate(), SaveDirectory, HandleFrames, MovieExtension)
```

<a id="sym-1064139"></a>

## FCinematicShotTrackEditor::ImportFCPXML

Source/Editor/MovieSceneTools/Private/TrackEditors/CinematicShotTrackEditor.cpp, строка 397 · function

```
void FCinematicShotTrackEditor::ImportFCPXML()
```

AST · строки 397–428

```
399 Объявляет — UMovieSceneSequence* FocusedSequence = GetSequencer()->GetFocusedMovieSceneSequence();
400 Если (!FocusedSequence)
402   Завершает вызов без значения
405 Объявляет — UMovieScene* MovieScene = FocusedSequence->GetMovieScene();
406 Если (!MovieScene)
408   Завершает вызов без значения
411 Объявляет — UAutomatedLevelSequenceCapture* MovieSceneCapture = GetMovieSceneCapture();
412 Если (!MovieSceneCapture)
414   Завершает вызов без значения
417 Объявляет — const FMovieSceneCaptureSettings& Settings = MovieSceneCapture->GetSettings();
418 Объявляет — FString SaveDirectory = FPaths::ConvertRelativePathToFull(Settings.OutputDirectory.Path);
420 Объявляет — FFCPXMLImporter *Importer = new FFCPXMLImporter;
422 Если (MovieSceneToolHelpers::MovieSceneTranslatorImport(Importer, MovieScene, MovieScene->GetDisplayRate(), SaveDirectory))
424   Вызывает GetSequencer()->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::MovieSceneStructureItemsChanged)
427 Операция — delete Importer
```

<a id="sym-1064140"></a>

## FCinematicShotTrackEditor::ExportFCPXML

Source/Editor/MovieSceneTools/Private/TrackEditors/CinematicShotTrackEditor.cpp, строка 431 · function

```
void FCinematicShotTrackEditor::ExportFCPXML()
```

AST · строки 431–458

```
433 Объявляет — UMovieSceneSequence* FocusedSequence = GetSequencer()->GetFocusedMovieSceneSequence();
434 Если (!FocusedSequence)
436   Завершает вызов без значения
439 Объявляет — const UMovieScene* MovieScene = FocusedSequence->GetMovieScene();
440 Если (!MovieScene)
442   Завершает вызов без значения
445 Объявляет — UAutomatedLevelSequenceCapture* MovieSceneCapture = GetMovieSceneCapture();
446 Если (!MovieSceneCapture)
448   Завершает вызов без значения
451 Объявляет — const FMovieSceneCaptureSettings& Settings = MovieSceneCapture->GetSettings();
453 Объявляет — FFCPXMLExporter *Exporter = new FFCPXMLExporter;
455 Вызывает MovieSceneToolHelpers::MovieSceneTranslatorExport(Exporter, MovieScene, Settings)
457 Операция — delete Exporter
```

<a id="sym-1064141"></a>

## UE::Sequencer::SAnimSequenceOptionsWindow::SLATE_BEGIN_ARGS

Source/Editor/MovieSceneTools/Private/TrackEditors/CommonAnimationTrackEditor.cpp, строка 136 · function

```
UE::Sequencer::SAnimSequenceOptionsWindow::SLATE_BEGIN_ARGS(SAnimSequenceOptionsWindow)
```

AST · строки 136–140

```
137 Инициализирует — : _ExportOptions(nullptr) , _WidgetWindow() , _FullPath()
140 Пустое тело функции.
```

<a id="sym-1064142"></a>

## UE::Sequencer::SAnimSequenceOptionsWindow::Construct

Source/Editor/MovieSceneTools/Private/TrackEditors/CommonAnimationTrackEditor.cpp, строка 148 · prototype

```
void UE::Sequencer::SAnimSequenceOptionsWindow::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064150)

<a id="sym-1064143"></a>

## UE::Sequencer::SAnimSequenceOptionsWindow::SupportsKeyboardFocus

Source/Editor/MovieSceneTools/Private/TrackEditors/CommonAnimationTrackEditor.cpp, строка 149 · function

```
bool UE::Sequencer::SAnimSequenceOptionsWindow::SupportsKeyboardFocus() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 149–149

```
149 Возвращает true
```

<a id="sym-1064144"></a>

## UE::Sequencer::SAnimSequenceOptionsWindow::OnExport

Source/Editor/MovieSceneTools/Private/TrackEditors/CommonAnimationTrackEditor.cpp, строка 151 · function

```
FReply UE::Sequencer::SAnimSequenceOptionsWindow::OnExport()
```

AST · строки 151–159

```
153 Записывает в bShouldExport значение true
154 Если (WidgetWindow.IsValid())
156   Вызывает WidgetWindow.Pin()->RequestDestroyWindow()
158 Возвращает FReply::Handled()
```

<a id="sym-1064145"></a>

## UE::Sequencer::SAnimSequenceOptionsWindow::OnCancel

Source/Editor/MovieSceneTools/Private/TrackEditors/CommonAnimationTrackEditor.cpp, строка 162 · function

```
FReply UE::Sequencer::SAnimSequenceOptionsWindow::OnCancel()
```

AST · строки 162–170

```
164 Записывает в bShouldExport значение false
165 Если (WidgetWindow.IsValid())
167   Вызывает WidgetWindow.Pin()->RequestDestroyWindow()
169 Возвращает FReply::Handled()
```

<a id="sym-1064146"></a>

## UE::Sequencer::SAnimSequenceOptionsWindow::OnKeyDown

Source/Editor/MovieSceneTools/Private/TrackEditors/CommonAnimationTrackEditor.cpp, строка 172 · function

```
FReply UE::Sequencer::SAnimSequenceOptionsWindow::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 172–180

```
174 Если (InKeyEvent.GetKey() == EKeys::Escape)
176   Возвращает OnCancel()
179 Возвращает FReply::Unhandled()
```

<a id="sym-1064147"></a>

## UE::Sequencer::SAnimSequenceOptionsWindow::ShouldExport

Source/Editor/MovieSceneTools/Private/TrackEditors/CommonAnimationTrackEditor.cpp, строка 182 · function

```
bool UE::Sequencer::SAnimSequenceOptionsWindow::ShouldExport() const
```

AST · строки 182–185

```
184 Возвращает bShouldExport
```

<a id="sym-1064148"></a>

## UE::Sequencer::SAnimSequenceOptionsWindow::SAnimSequenceOptionsWindow

Source/Editor/MovieSceneTools/Private/TrackEditors/CommonAnimationTrackEditor.cpp, строка 188 · function

```
UE::Sequencer::SAnimSequenceOptionsWindow::SAnimSequenceOptionsWindow()
```

AST · строки 188–191

```
189 Инициализирует — : ExportOptions(nullptr) , bShouldExport(false)
191 Пустое тело функции.
```

<a id="sym-1064149"></a>

## UE::Sequencer::SAnimSequenceOptionsWindow::OnResetToDefaultClick

Source/Editor/MovieSceneTools/Private/TrackEditors/CommonAnimationTrackEditor.cpp, строка 195 · prototype

```
FReply UE::Sequencer::SAnimSequenceOptionsWindow::OnResetToDefaultClick() const
```

[Разбор связанной реализации](symbols-1065.md#sym-1064151)

<a id="sym-1064150"></a>

## UE::Sequencer::SAnimSequenceOptionsWindow::Construct

Source/Editor/MovieSceneTools/Private/TrackEditors/CommonAnimationTrackEditor.cpp, строка 205 · function

```
void UE::Sequencer::SAnimSequenceOptionsWindow::Construct(const FArguments & InArgs)
```

AST · строки 205–322

```
207 Записывает в ExportOptions значение InArgs._ExportOptions
208 Записывает в WidgetWindow значение InArgs._WidgetWindow
210 Вызывает check(ExportOptions)
212 Объявляет — FText CancelText = LOCTEXT("AnimSequenceOptions_Cancel", "Cancel");
213 Объявляет — FText CancelTooltipText = LOCTEXT("AnimSequenceOptions_Cancel_ToolTip", "Cancel the current Anim Sequence Creation.");
215 Объявляет — TSharedPtr<SBox> HeaderToolBox;
216 Объявляет — TSharedPtr<SHorizontalBox> AnimHeaderButtons;
217 Объявляет — TSharedPtr<SBox> InspectorBox;
218 Операция — this->ChildSlot [ SNew(SBox) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(2) [ SAssignNew(HeaderToolBox, SBox) ] + SVerticalBox::Slot() .AutoHeight() .Padding(2) [ SNew(SBorder) .Padding(FMargin(3)) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(STextBlock) .Font(FAppStyle::GetFontStyle("CurveEd.LabelFont")) .Text(LOCTEXT("Export_CurrentFileTitle", "Current File: ")) ] + SHorizontalBox::Slot() .Padding(5, 0, 0, 0) .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .Font(FAppStyle::GetFontStyle("CurveEd.InfoFont")) .Text(InArgs._FullPath) ] ] ] + SVerticalBox::Slot() .FillHeight(1.0f) .Padding(2) [ SAssignNew(InspectorBox, SBox) ] + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Right) .Padding(2) [ SNew(SUniformGridPanel) .SlotPadding(2) + SUniformGridPanel::Slot(1, 0) [ SNew(SButton) .HAlign(HAlign_Center) .Text(LOCTEXT("AnimExportOptionsWindow_Export", "Export")) .OnClicked(this, &SAnimSequenceOptionsWindow::OnExport) ] + SUniformGridPanel::Slot(2, 0) [ SNew(SButton) .HAlign(HAlign_Center) .Text(CancelText) .ToolTipText(CancelTooltipText) .OnClicked(this, &SAnimSequenceOptionsWindow::OnCancel) ] ] ] ]
288 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
289 Объявляет — FDetailsViewArgs DetailsViewArgs;
290 Записывает в DetailsViewArgs.bAllowSearch значение false
291 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
292 Записывает в DetailsView значение PropertyEditorModule.CreateDetailView(DetailsViewArgs)
294 Вызывает InspectorBox->SetContent(DetailsView->AsShared())
296 Вызывает HeaderToolBox->SetContent( SNew(SBorder) .Padding(FMargin(3)) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() [ SNew(SBox) .HAlign(HAlign_Right) [ SAssignNew(AnimHeaderButtons, SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(FMargin(2.0f, 0.0f)) [ SNew(SButton) .Text(LOCTEXT("AnimSequenceOptions_ResetOptions", "Reset to Default")) .OnClicked(this, &SAnimSequenceOptionsWindow::OnResetToDefaultClick) ] ] ] ] )
321 Вызывает DetailsView->SetObject(ExportOptions)
```

<a id="sym-1064151"></a>

## UE::Sequencer::SAnimSequenceOptionsWindow::OnResetToDefaultClick

Source/Editor/MovieSceneTools/Private/TrackEditors/CommonAnimationTrackEditor.cpp, строка 324 · function

```
FReply UE::Sequencer::SAnimSequenceOptionsWindow::OnResetToDefaultClick() const
```

AST · строки 324–330

```
326 Вызывает ExportOptions->ResetToDefault()
328 Вызывает DetailsView->SetObject(ExportOptions, true)
329 Возвращает FReply::Handled()
```

<a id="sym-1064152"></a>

## UE::Sequencer::GetSkeletonFromComponent

Source/Editor/MovieSceneTools/Private/TrackEditors/CommonAnimationTrackEditor.cpp, строка 335 · function

```
USkeleton * UE::Sequencer::GetSkeletonFromComponent(UActorComponent * InComponent)
```

AST · строки 335–345

```
337 Объявляет — USkeletalMeshComponent* SkeletalMeshComp = Cast<USkeletalMeshComponent>(InComponent);
338 Если (SkeletalMeshComp && SkeletalMeshComp->GetSkeletalMeshAsset() && SkeletalMeshComp->GetSkeletalMeshAsset()->GetSkeleton())
341   Возвращает SkeletalMeshComp->GetSkeletalMeshAsset()->GetSkeleton()
344 Возвращает nullptr
```

<a id="sym-1064153"></a>

## UE::Sequencer::AcquireSkeletalMeshComponentsFromObjectGuid

Source/Editor/MovieSceneTools/Private/TrackEditors/CommonAnimationTrackEditor.cpp, строка 351 · function

```
TArray<USkeletalMeshComponent * > UE::Sequencer::AcquireSkeletalMeshComponentsFromObjectGuid(const FGuid & Guid,TSharedPtr<ISequencer> SequencerPtr,const bool bGetSingleRootComponent=true)
```

AST · строки 351–432

```
353 Объявляет — TArray<USkeletalMeshComponent*> SkeletalMeshComponents;
355 Объявляет — UObject* BoundObject = SequencerPtr.IsValid() ? SequencerPtr->FindSpawnedObjectOrTemplate(Guid) : nullptr;
357 Объявляет — AActor* Actor = Cast<AActor>(BoundObject);
359 Если (!Actor)
361   Если (UChildActorComponent* ChildActorComponent = Cast<UChildActorComponent>(BoundObject))
363     Записывает в Actor значение ChildActorComponent->GetChildActor()
367 Если (Actor)
369   Если (bGetSingleRootComponent)
371     Если (USkeletalMeshComponent* SkeletalMeshComponent = Cast<USkeletalMeshComponent>(Actor->GetRootComponent()))
373       Вызывает SkeletalMeshComponents.Add(SkeletalMeshComponent)
374       Возвращает SkeletalMeshComponents
378   Вызывает Actor->GetComponents(SkeletalMeshComponents)
379   Если (SkeletalMeshComponents.Num())
381     Возвращает SkeletalMeshComponents
384   Объявляет — AActor* ActorCDO = Cast<AActor>(Actor->GetClass()->GetDefaultObject());
385   Если (ActorCDO)
387     Если (bGetSingleRootComponent)
389       Если (USkeletalMeshComponent* SkeletalMeshComponent = Cast<USkeletalMeshComponent>(ActorCDO->GetRootComponent()))
391         Вызывает SkeletalMeshComponents.Add(SkeletalMeshComponent)
392         Возвращает SkeletalMeshComponents
396     Вызывает ActorCDO->GetComponents(SkeletalMeshComponents)
397     Если (SkeletalMeshComponents.Num())
399       Возвращает SkeletalMeshComponents
403   Объявляет — UBlueprintGeneratedClass* ActorBlueprintGeneratedClass = Cast<UBlueprintGeneratedClass>(Actor->GetClass());
404   Если (ActorBlueprintGeneratedClass && ActorBlueprintGeneratedClass->SimpleConstructionScript)
406     Объявляет — const TArray<USCS_Node*>& ActorBlueprintNodes = ActorBlueprintGeneratedClass->SimpleConstructionScript->GetAllNodes();
408     Перебор — for (USCS_Node* Node : ActorBlueprintNodes)
410       Если (Node->ComponentClass->IsChildOf(USkeletalMeshComponent::StaticClass()))
412         Если (USkeletalMeshComponent* SkeletalMeshComponent = Cast<USkeletalMeshComponent>(Node->GetActualComponentTemplate(ActorBlueprintGeneratedClass)))
414           Вызывает SkeletalMeshComponents.Add(SkeletalMeshComponent)
419     Если (SkeletalMeshComponents.Num())
421       Возвращает SkeletalMeshComponents
425 Иначе
425   Если (USkeletalMeshComponent* SkeletalMeshComponent = Cast<USkeletalMeshComponent>(BoundObject))
427     Вызывает SkeletalMeshComponents.Add(SkeletalMeshComponent)
428     Возвращает SkeletalMeshComponents
431 Возвращает SkeletalMeshComponents
```

<a id="sym-1064154"></a>

## UE::Sequencer::FMovieSceneSkeletalAnimationParamsDetailCustomization::FMovieSceneSkeletalAnimationParamsDetailCustomization

Source/Editor/MovieSceneTools/Private/TrackEditors/CommonAnimationTrackEditor.cpp, строка 438 · function

```
UE::Sequencer::FMovieSceneSkeletalAnimationParamsDetailCustomization::FMovieSceneSkeletalAnimationParamsDetailCustomization(const FSequencerSectionPropertyDetailsViewCustomizationParams & InParams)
```

AST · строки 438–454

```
439 Инициализирует — : Params(InParams)
441 Если (Params.ParentObjectBindingGuid.IsValid())
443   Если (USkeletalMeshComponent* SkelMeshComp = UE::Sequencer::FCommonAnimationTrackEditor::AcquireSkeletalMeshFromObjectGuid(Params.ParentObjectBindingGuid, Params.SequencerWeak.Pin()))
445     Объявляет — TScriptInterface<ISequencerAnimationOverride> SequencerAnimOverride = ISequencerAnimationOverride::GetSequencerAnimOverride(SkelMeshComp);
446     Если (SequencerAnimOverride.GetObject())
448       Записывает в bAllowsCinematicOverride значение ISequencerAnimationOverride::Execute_AllowsCinematicOverride(SequencerAnimOverride.GetObject())
449       Записывает в SlotNameOptions значение ISequencerAnimationOverride::Execute_GetSequencerAnimSlotNames(SequencerAnimOverride.GetObject())
450       Записывает в bShowSlotNameOptions значение SlotNameOptions.Num() > 0 && !bAllowsCinematicOverride
```

<a id="sym-1064155"></a>

## UE::Sequencer::FMovieSceneSkeletalAnimationParamsDetailCustomization::CustomizeHeader

Source/Editor/MovieSceneTools/Private/TrackEditors/CommonAnimationTrackEditor.cpp, строка 457 · function

```
void UE::Sequencer::FMovieSceneSkeletalAnimationParamsDetailCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 457–460

```
459 Записывает в SlotNameProperty значение PropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FMovieSceneSkeletalAnimationParams, SlotName))
```

<a id="sym-1064156"></a>

## UE::Sequencer::FMovieSceneSkeletalAnimationParamsDetailCustomization::AddPropertyRow

Source/Editor/MovieSceneTools/Private/TrackEditors/CommonAnimationTrackEditor.cpp, строка 462 · function

```
IDetailPropertyRow & UE::Sequencer::FMovieSceneSkeletalAnimationParamsDetailCustomization::AddPropertyRow(IDetailChildrenBuilder & ChildBuilder,const FString & GroupName,TMap<FString,IDetailGroup * > & NameToGroupMap,const TSharedPtr<IPropertyHandle> & ChildPropertyHandle)
```

Границы Ctags · строки 462–477

```
464 Если (GroupName.IsEmpty())
466   Возвращает ChildBuilder.AddProperty(ChildPropertyHandle.ToSharedRef())
469 Объявляет — IDetailGroup* const* DetailGroup = NameToGroupMap.Find(GroupName);
470 Если (!DetailGroup)
472   Объявляет — IDetailGroup& NewGroup = ChildBuilder.AddGroup(*GroupName, FText::FromString(GroupName));
473   Записывает в DetailGroup значение &NameToGroupMap.Add(GroupName, &NewGroup)
475 Возвращает (*DetailGroup)->AddPropertyRow(ChildPropertyHandle.ToSharedRef())
```

<a id="sym-1064157"></a>

## UE::Sequencer::FMovieSceneSkeletalAnimationParamsDetailCustomization::CustomizeChildren

Source/Editor/MovieSceneTools/Private/TrackEditors/CommonAnimationTrackEditor.cpp, строка 479 · function

```
void UE::Sequencer::FMovieSceneSkeletalAnimationParamsDetailCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 479–561

```
481 Объявляет — const FName AnimationPropertyName = GET_MEMBER_NAME_CHECKED(FMovieSceneSkeletalAnimationParams, Animation);
482 Объявляет — const FName MirrorDataTableName = GET_MEMBER_NAME_CHECKED(FMovieSceneSkeletalAnimationParams, MirrorDataTable);
483 Объявляет — const FName SlotNamePropertyName = GET_MEMBER_NAME_CHECKED(FMovieSceneSkeletalAnimationParams, SlotName);
485 Объявляет — TMap<FString, IDetailGroup*> NameToGroupMap;
487 Объявляет — uint32 NumChildren;
488 Вызывает PropertyHandle->GetNumChildren(NumChildren)
489 Цикл — for (uint32 i = 0; i < NumChildren; ++i)
491   Объявляет — TSharedPtr<IPropertyHandle> ChildPropertyHandle = PropertyHandle->GetChildHandle(i);
492   Объявляет — FName ChildPropertyName = ChildPropertyHandle->GetProperty()->GetFName();
494   Объявляет — FString GroupName;
495   Объявляет — FString CategoryName;
496   Вызывает ChildPropertyHandle->GetDefaultCategoryName().ToString().Split("|", &CategoryName, &GroupName)
498   Объявляет — IDetailPropertyRow& ChildPropertyRow = AddPropertyRow(ChildBuilder, GroupName, NameToGroupMap, ChildPropertyHandle);
502   Если (ChildPropertyName == AnimationPropertyName || ChildPropertyName == MirrorDataTableName)
504     Объявляет — FDetailWidgetRow& Row = ChildPropertyRow.CustomWidget();
506     Если (Params.ParentObjectBindingGuid.IsValid())
510       Записывает в Skeleton значение UE::Sequencer::FCommonAnimationTrackEditor::AcquireSkeletonFromObjectGuid(Params.ParentObjectBindingGuid, Params.SequencerWeak.Pin())
511       Записывает в SkeletonName значение FAssetData(Skeleton).GetExportTextName()
513       Объявляет — TSharedPtr<IPropertyUtilities> PropertyUtilities = CustomizationUtils.GetPropertyUtilities();
514       Объявляет — UClass* AllowedStaticClass = ChildPropertyName == AnimationPropertyName ? UAnimSequenceBase::StaticClass() : UMirrorDataTable::StaticClass();
516       Объявляет — TSharedRef<SObjectPropertyEntryBox> ContentWidget = SNew(SObjectPropertyEntryBox) .PropertyHandle(ChildPropertyHandle) .AllowedClass(AllowedStaticClass) .DisplayThumbnail(true) .ThumbnailPool(PropertyUtilities.IsValid() ? PropertyUtilities->GetThumbnailPool() : nullptr) .OnShouldFilterAsset(FOnShouldFilterAsset::CreateRaw(this, &FMovieSceneSkeletalAnimationParamsDetailCustomization::ShouldFilterAsset));
523       Операция — Row.NameContent()[ChildPropertyHandle->CreatePropertyNameWidget()]
524       Операция — Row.ValueContent()[ContentWidget]
526       Объявляет — float MinDesiredWidth, MaxDesiredWidth;
527       Вызывает ContentWidget->GetDesiredWidth(MinDesiredWidth, MaxDesiredWidth)
528       Записывает в Row.ValueContent().MinWidth значение MinDesiredWidth
529       Записывает в Row.ValueContent().MaxWidth значение MaxDesiredWidth
533       Вызывает ChildPropertyHandle->SetInstanceMetaData(TEXT("NoResetToDefault"), TEXT("true"))
536   Иначе
536     Если (ChildPropertyName == SlotNamePropertyName)
540       Если (bShowSlotNameOptions)
542         Вызывает ChildPropertyRow.IsEnabled(TAttribute<bool>::CreateSP(this, &FMovieSceneSkeletalAnimationParamsDetailCustomization::GetCanEditSlotName))
543         Объявляет — FDetailWidgetRow& Row = ChildPropertyRow.CustomWidget();
544         Операция — Row.NameContent()[ChildPropertyHandle->CreatePropertyNameWidget()]
546         Операция — Row.ValueContent() [ SNew(SComboBox<FName>) .OptionsSource(&SlotNameOptions) .OnSelectionChanged(this, &FMovieSceneSkeletalAnimationParamsDetailCustomization::OnSlotNameChanged) .OnGenerateWidget_Lambda([](FName InSlotName) { return SNew(STextBlock).Text(FText::FromName(InSlotName)); }) [ SNew(STextBlock) .Font(IPropertyTypeCustomizationUtils::GetRegularFont()) .Text(this, &FMovieSceneSkeletalAnimationParamsDetailCustomization::GetSlotNameDesc) ] ]
```

<a id="sym-1064158"></a>

## UE::Sequencer::FMovieSceneSkeletalAnimationParamsDetailCustomization::CustomizeChildren::__anon59a154270102

Source/Editor/MovieSceneTools/Private/TrackEditors/CommonAnimationTrackEditor.cpp, строка 551 · function

```
UE::Sequencer::FMovieSceneSkeletalAnimationParamsDetailCustomization::CustomizeChildren::__anon59a154270102(FName InSlotName)
```

Лямбда AST · строки 551–551

```
551 Захват лямбды — []
551 Возвращает SNew(STextBlock).Text(FText::FromName(InSlotName))
```

<a id="sym-1064159"></a>

## UE::Sequencer::FMovieSceneSkeletalAnimationParamsDetailCustomization::ShouldFilterAsset

Source/Editor/MovieSceneTools/Private/TrackEditors/CommonAnimationTrackEditor.cpp, строка 563 · function

```
bool UE::Sequencer::FMovieSceneSkeletalAnimationParamsDetailCustomization::ShouldFilterAsset(const FAssetData & AssetData)
```

AST · строки 563–575

```
568 Объявляет — FCommonAnimationTrackEditor& TrackEditor = static_cast<FCommonAnimationTrackEditor&>(Params.TrackEditor);
569 Если (TrackEditor.ShouldFilterAsset(AssetData))
571   Возвращает true
574 Возвращает !(Skeleton && Skeleton->IsCompatibleForEditor(AssetData))
```

<a id="sym-1064160"></a>

## UE::Sequencer::FMovieSceneSkeletalAnimationParamsDetailCustomization::GetSlotNameDesc

Source/Editor/MovieSceneTools/Private/TrackEditors/CommonAnimationTrackEditor.cpp, строка 578 · function

```
FText UE::Sequencer::FMovieSceneSkeletalAnimationParamsDetailCustomization::GetSlotNameDesc() const
```

AST · строки 578–584

```
580 Объявляет — FName NameValue;
581 Вызывает SlotNameProperty->GetValue(NameValue)
583 Возвращает FText::FromString(NameValue.ToString())
```

<a id="sym-1064161"></a>

## UE::Sequencer::FMovieSceneSkeletalAnimationParamsDetailCustomization::GetCanEditSlotName

Source/Editor/MovieSceneTools/Private/TrackEditors/CommonAnimationTrackEditor.cpp, строка 586 · function

```
bool UE::Sequencer::FMovieSceneSkeletalAnimationParamsDetailCustomization::GetCanEditSlotName() const
```

AST · строки 586–601

```
588 Если (bShowSlotNameOptions)
590   Объявляет — FName NameValue;
591   Вызывает SlotNameProperty->GetValue(NameValue)
595   Если (bAllowsCinematicOverride || (SlotNameOptions.Num() < 2 && SlotNameOptions.Contains(NameValue)))
597     Возвращает false
600 Возвращает true
```

<a id="sym-1064162"></a>

## UE::Sequencer::FMovieSceneSkeletalAnimationParamsDetailCustomization::OnSlotNameChanged

Source/Editor/MovieSceneTools/Private/TrackEditors/CommonAnimationTrackEditor.cpp, строка 603 · function

```
void UE::Sequencer::FMovieSceneSkeletalAnimationParamsDetailCustomization::OnSlotNameChanged(FName InSlotName,ESelectInfo::Type InInfo)
```

Передаёт управление SlotNameProperty->SetValue с аргументами InSlotName. Сам вызов записан как отдельная инструкция.

AST · строки 603–606

```
605 Вызывает SlotNameProperty->SetValue(InSlotName)
```

<a id="sym-1064163"></a>

## UE::Sequencer::FCommonAnimationSection::FCommonAnimationSection

Source/Editor/MovieSceneTools/Private/TrackEditors/CommonAnimationTrackEditor.cpp, строка 620 · function

```
UE::Sequencer::FCommonAnimationSection::FCommonAnimationSection(UMovieSceneSection & InSection,TWeakPtr<ISequencer> InSequencer)
```

AST · строки 620–625

```
621 Инициализирует — : WeakSection(CastChecked<UMovieSceneSkeletalAnimationSection>(&InSection)) , Sequencer(InSequencer) , PreDilatePlayRate(1.0)
624 Пустое тело функции.
```

<a id="sym-1064164"></a>

## UE::Sequencer::FCommonAnimationSection::~FCommonAnimationSection

Source/Editor/MovieSceneTools/Private/TrackEditors/CommonAnimationTrackEditor.cpp, строка 627 · function

```
UE::Sequencer::FCommonAnimationSection::~FCommonAnimationSection()
```

AST · строки 627–629

```
628 Пустое тело функции.
```

<a id="sym-1064165"></a>

## UE::Sequencer::FCommonAnimationSection::BeginDilateSection

Source/Editor/MovieSceneTools/Private/TrackEditors/CommonAnimationTrackEditor.cpp, строка 631 · function

```
void UE::Sequencer::FCommonAnimationSection::BeginDilateSection()
```

AST · строки 631–652

```
633 Объявляет — UMovieSceneSkeletalAnimationSection* Section = WeakSection.Get();
634 Если (!Section)
636   Завершает вызов без значения
639 Если (Section->Params.PlayRate.GetType() == EMovieSceneTimeWarpType::FixedPlayRate)
641   Записывает в PreDilatePlayRate значение Section->Params.PlayRate.AsFixedPlayRate()
643 Иначе
643   Если (Section->Params.PlayRate.GetType() == EMovieSceneTimeWarpType::Custom)
645     Объявляет — FMovieSceneTimeWarpChannel* Channel = Section->GetChannelProxy().GetChannel<FMovieSceneTimeWarpChannel>(0);
646     Если (Channel)
648       Вызывает Section->Params.PlayRate.AsCustom()->Modify()
649       Записывает в PreDilateChannel значение MakeUnique<FMovieSceneTimeWarpChannel>(*Channel)
```

<a id="sym-1064166"></a>

## UE::Sequencer::FCommonAnimationSection::DilateSection

Source/Editor/MovieSceneTools/Private/TrackEditors/CommonAnimationTrackEditor.cpp, строка 654 · function

```
void UE::Sequencer::FCommonAnimationSection::DilateSection(const TRange<FFrameNumber> & NewRange,float DilationFactor)
```

AST · строки 654–680

```
656 Объявляет — UMovieSceneSkeletalAnimationSection* Section = WeakSection.Get();
657 Если (!Section)
659   Завершает вызов без значения
662 Если (Section->Params.PlayRate.GetType() == EMovieSceneTimeWarpType::FixedPlayRate)
664   Вызывает Section->Params.PlayRate.Set(PreDilatePlayRate / DilationFactor)
666 Иначе
666   Если (Section->Params.PlayRate.GetType() == EMovieSceneTimeWarpType::Custom)
668     Объявляет — FMovieSceneTimeWarpChannel* Channel = Section->GetChannelProxy().GetChannel<FMovieSceneTimeWarpChannel>(0);
669     Если (Channel)
671       Записывает в *Channel значение *PreDilateChannel
674       Вызывает Dilate(Channel, FFrameNumber(0), DilationFactor)
676       Вызывает Section->Params.PlayRate.AsCustom()->MarkAsChanged()
679 Вызывает Section->SetRange(NewRange)
```

<a id="sym-1064167"></a>

## UE::Sequencer::FCommonAnimationSection::GetSectionObject

Source/Editor/MovieSceneTools/Private/TrackEditors/CommonAnimationTrackEditor.cpp, строка 682 · function

```
UMovieSceneSection * UE::Sequencer::FCommonAnimationSection::GetSectionObject()
```

Возвращает результат WeakSection.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 682–685

```
684 Возвращает WeakSection.Get()
```

<a id="sym-1064168"></a>

## UE::Sequencer::FCommonAnimationSection::GetSectionTitle

Source/Editor/MovieSceneTools/Private/TrackEditors/CommonAnimationTrackEditor.cpp, строка 687 · function

```
FText UE::Sequencer::FCommonAnimationSection::GetSectionTitle() const
```

AST · строки 687–707

```
689 Объявляет — UMovieSceneSkeletalAnimationSection* Section = WeakSection.Get();
690 Если (!Section)
692   Возвращает FText()
695 Если (Section->Params.Animation != nullptr)
697   Если (!Section->Params.MirrorDataTable)
699     Возвращает FText::FromString( Section->Params.Animation->GetName() )
701   Иначе
703     Возвращает FText::Format(LOCTEXT("SectionTitleContentFormat", "{0} mirrored with {1}"), FText::FromString(Section->Params.Animation->GetName()), FText::FromString(Section->Params.MirrorDataTable->GetName()))
706 Возвращает LOCTEXT("NoAnimationSection", "No Animation")
```

<a id="sym-1064169"></a>

## UE::Sequencer::FCommonAnimationSection::GetSectionToolTip

Source/Editor/MovieSceneTools/Private/TrackEditors/CommonAnimationTrackEditor.cpp, строка 709 · function

```
FText UE::Sequencer::FCommonAnimationSection::GetSectionToolTip() const
```

AST · строки 709–733

```
711 Объявляет — UMovieSceneSkeletalAnimationSection* Section = WeakSection.Get();
712 Если (Section && Section->Params.Animation != nullptr && Section->HasStartFrame() && Section->HasEndFrame())
714   Объявляет — UMovieScene* MovieScene = Section->GetTypedOuter<UMovieScene>();
715   Объявляет — FFrameRate TickResolution = MovieScene->GetTickResolution();
717   Объявляет — FMovieSceneSequenceTransform Transform = Section->Params.MakeTransform(TickResolution, Section->GetRange());
719   Объявляет — const double StartTime = Transform.TransformTime(0).AsDecimal();
720   Объявляет — const float SectionLength = Section->GetRange().Size<FFrameTime>() / TickResolution;
722   Если (Section->Params.PlayRate.GetType() == EMovieSceneTimeWarpType::FixedPlayRate)
724     Объявляет — const double PlayRate = Section->Params.PlayRate.AsFixedPlayRate();
725     Возвращает FText::Format(LOCTEXT("ToolTipContentFormat_FixedPlayRate", "Start: {0}s\nDuration: {1}s\nPlay Rate: {2}x"), StartTime, SectionLength, PlayRate)
727   Иначе
727     Если (Section->Params.PlayRate.GetType() == EMovieSceneTimeWarpType::Custom)
729       Возвращает FText::Format(LOCTEXT("ToolTipContentFormat_TimwWarp", "Start: {0}s\nDuration: {1}s\nPlay Rate: Variable"), StartTime, SectionLength)
732 Возвращает FText::GetEmpty()
```

<a id="sym-1064170"></a>

## UE::Sequencer::FCommonAnimationSection::GetSectionTime

Source/Editor/MovieSceneTools/Private/TrackEditors/CommonAnimationTrackEditor.cpp, строка 735 · function

```
TOptional<FFrameTime> UE::Sequencer::FCommonAnimationSection::GetSectionTime(FSequencerSectionPainter & InPainter) const
```

AST · строки 735–798

```
737 Объявляет — UMovieSceneSkeletalAnimationSection* Section = WeakSection.Get();
739 Если (!Section || !InPainter.bIsSelected || !Sequencer.Pin() || Section->Params.Animation == nullptr)
741   Возвращает TOptional<FFrameTime>()
744 Объявляет — FFrameTime CurrentTime = Sequencer.Pin()->GetLocalTime().Time;
745 Если (!Section->GetRange().Contains(CurrentTime.FrameNumber))
747   Возвращает TOptional<FFrameTime>()
750 Объявляет — const FTimeToPixel& TimeToPixelConverter = InPainter.GetTimeConverter();
751 Объявляет — FFrameRate TickResolution = TimeToPixelConverter.GetTickResolution();
754 Объявляет — const double AnimTime = Section->MapTimeToAnimation(CurrentTime, TickResolution);
755 Объявляет — const FFrameRate SamplingFrameRate = Section->Params.Animation->GetSamplingFrameRate();
757 Объявляет — FQualifiedFrameTime HintFrameTime;
758 Если (!UAnimationBlueprintLibrary::EvaluateRootBoneTimecodeAttributesAtTime(Section->Params.Animation, static_cast<float>(AnimTime), HintFrameTime))
760   Объявляет — const FFrameTime FrameTime = SamplingFrameRate.AsFrameTime(AnimTime);
761   Записывает в HintFrameTime значение FQualifiedFrameTime(FrameTime, SamplingFrameRate)
765 Записывает в HintFrameTime значение FQualifiedFrameTime(ConvertFrameTime(HintFrameTime.Time, HintFrameTime.Rate, TickResolution), TickResolution)
769 Объявляет — TAttribute<EFrameNumberDisplayFormats> DisplayFormatAttr(EFrameNumberDisplayFormats::Frames);
770 Объявляет — TAttribute<uint8> ZeroPadFrameNumbersAttr(0u);
771 Если (const USequencerSettings* SequencerSettings = Sequencer.Pin()->GetSequencerSettings())
773   Вызывает DisplayFormatAttr.Set(SequencerSettings->GetTimeDisplayFormat())
774   Вызывает ZeroPadFrameNumbersAttr.Set(SequencerSettings->GetZeroPadFrames())
779 Объявляет — const TAttribute<FFrameRate> TickResolutionAttr(HintFrameTime.Rate);
780 Объявляет — const TAttribute<FFrameRate> DisplayRateAttr(HintFrameTime.Rate);
782 Объявляет — FFrameNumberInterface FrameNumberInterface(DisplayFormatAttr, ZeroPadFrameNumbersAttr, TickResolutionAttr, DisplayRateAttr);
784 Объявляет — float Subframe = 0.0f;
785 Если (UAnimationBlueprintLibrary::EvaluateRootBoneTimecodeSubframeAttributeAtTime(Section->Params.Animation, static_cast<float>(AnimTime), Subframe))
787   Если (FMath::IsNearlyEqual(Subframe, FMath::RoundToFloat(Subframe)))
789     Вызывает FrameNumberInterface.SetSubframeIndicator(FString::Printf(TEXT(" (%d)"), FMath::RoundToInt(Subframe)))
791   Иначе
793     Вызывает FrameNumberInterface.SetSubframeIndicator(FString::Printf(TEXT(" (%s)"), *LexToSanitizedString(Subframe)))
797 Возвращает HintFrameTime.Time
```

<a id="sym-1064171"></a>

## UE::Sequencer::FCommonAnimationSection::GetSectionHeight

Source/Editor/MovieSceneTools/Private/TrackEditors/CommonAnimationTrackEditor.cpp, строка 801 · function

```
float UE::Sequencer::FCommonAnimationSection::GetSectionHeight(const UE::Sequencer::FViewDensityInfo & ViewDensity) const
```

Возвращает результат ViewDensity.UniformHeight.Get с аргументами CommonAnimationEditorConstants::AnimationTrackHeight. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 801–804

```
803 Возвращает ViewDensity.UniformHeight.Get(CommonAnimationEditorConstants::AnimationTrackHeight)
```

<a id="sym-1064172"></a>

## UE::Sequencer::FCommonAnimationSection::GetContentPadding

Source/Editor/MovieSceneTools/Private/TrackEditors/CommonAnimationTrackEditor.cpp, строка 807 · function

```
FMargin UE::Sequencer::FCommonAnimationSection::GetContentPadding() const
```

Возвращает результат FMargin с аргументами 8.0f, 8.0f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 807–810

```
809 Возвращает FMargin(8.0f, 8.0f)
```

<a id="sym-1064173"></a>

## UE::Sequencer::FCommonAnimationSection::OnPaintSection

Source/Editor/MovieSceneTools/Private/TrackEditors/CommonAnimationTrackEditor.cpp, строка 813 · function

```
int32 UE::Sequencer::FCommonAnimationSection::OnPaintSection(FSequencerSectionPainter & Painter) const
```

AST · строки 813–883

```
815 Объявляет — using namespace UE::MovieScene;
817 Объявляет — UMovieSceneSkeletalAnimationSection* Section = WeakSection.Get();
818 Если (!Section)
820   Возвращает Painter.LayerId
823 Объявляет — const ESlateDrawEffect DrawEffects = Painter.bParentEnabled ? ESlateDrawEffect::None : ESlateDrawEffect::DisabledEffect;
825 Объявляет — const FTimeToPixel& TimeToPixelConverter = Painter.GetTimeConverter();
827 Объявляет — int32 LayerId = Painter.PaintSectionBackground();
829 Если (!Section->HasStartFrame() || !Section->HasEndFrame())
831   Возвращает LayerId
834 Объявляет — FFrameRate TickResolution = TimeToPixelConverter.GetTickResolution();
836 Объявляет — const FFrameNumber StartFrame = Section->GetInclusiveStartFrame();
837 Объявляет — const FFrameNumber EndFrame = Section->GetExclusiveEndFrame();
839 Если (UMovieScene* MovieScene = Section->GetTypedOuter<UMovieScene>())
841   Объявляет — FFrameRate FrameRate = MovieScene->GetTickResolution();
842   Объявляет — FMovieSceneSequenceTransform OuterToInnerTransform = Section->Params.MakeTransform(FrameRate, Section->GetRange());
845   Объявляет — FFrameTime LoopStart = FFrameTime::FromDecimal(Section->Params.StartFrameOffset / FrameRate);
847   Объявляет — FLinearColor SectionTint = Painter.GetSectionColor().LinearRGBToHSV();
848   Обновляет SectionTint.B операцией *= с 0.1f
849   Записывает в SectionTint значение SectionTint.HSVToLinearRGB()
851   Объявляет — auto PaintTime = [&](FFrameTime Time) { float OffsetPixel = TimeToPixelConverter.FrameToPixel(Time); TArray<FVector2f> NewVector; NewVector.Reserve(2); NewVector.Add(FVector2f(OffsetPixel, 1.f)); NewVector.Add(FVector2f(OffsetPixel, Painter.SectionGeometry.Size.Y-2.f)); constexpr float Thickness = 1.f; constexpr float DashLengthPx = 3.f; FSlateDrawElement::MakeDashedLines( Painter.DrawElements, Painter.LayerId++, Painter.SectionGeometry.ToPaintGeometry(), MoveTemp(NewVector), DrawEffects, SectionTint, Thickness, DashLengthPx ); return true; };
876   Вызывает OuterToInnerTransform.ExtractBoundariesWithinRange(StartFrame, EndFrame, [&PaintTime](FFrameTime StartTime){ PaintTime(StartTime); return true; })
882 Возвращает LayerId
```

<a id="sym-1064174"></a>

## UE::Sequencer::FCommonAnimationSection::OnPaintSection::__anon59a154270202

Source/Editor/MovieSceneTools/Private/TrackEditors/CommonAnimationTrackEditor.cpp, строка 852 · function

```
UE::Sequencer::FCommonAnimationSection::OnPaintSection::__anon59a154270202(FFrameTime Time)
```

Лямбда AST · строки 852–874

```
851 Захват лямбды — [&]
853 Объявляет — float OffsetPixel = TimeToPixelConverter.FrameToPixel(Time);
855 Объявляет — TArray<FVector2f> NewVector;
856 Вызывает NewVector.Reserve(2)
858 Вызывает NewVector.Add(FVector2f(OffsetPixel, 1.f))
859 Вызывает NewVector.Add(FVector2f(OffsetPixel, Painter.SectionGeometry.Size.Y-2.f))
861 Объявляет — constexpr float Thickness = 1.f;
862 Объявляет — constexpr float DashLengthPx = 3.f;
863 Вызывает FSlateDrawElement::MakeDashedLines( Painter.DrawElements, Painter.LayerId++, Painter.SectionGeometry.ToPaintGeometry(), MoveTemp(NewVector), DrawEffects, SectionTint, Thickness, DashLengthPx )
873 Возвращает true
```

<a id="sym-1064175"></a>

## UE::Sequencer::FCommonAnimationSection::OnPaintSection::__anon59a154270302

Source/Editor/MovieSceneTools/Private/TrackEditors/CommonAnimationTrackEditor.cpp, строка 876 · function

```
UE::Sequencer::FCommonAnimationSection::OnPaintSection::__anon59a154270302(FFrameTime StartTime)
```

Лямбда AST · строки 876–879

```
876 Захват лямбды — [&PaintTime]
877 Вызывает PaintTime(StartTime)
878 Возвращает true
```

<a id="sym-1064176"></a>

## UE::Sequencer::FCommonAnimationSection::BeginResizeSection

Source/Editor/MovieSceneTools/Private/TrackEditors/CommonAnimationTrackEditor.cpp, строка 885 · function

```
void UE::Sequencer::FCommonAnimationSection::BeginResizeSection()
```

AST · строки 885–897

```
887 Объявляет — UMovieSceneSkeletalAnimationSection* Section = WeakSection.Get();
888 Если (!Section)
890   Завершает вызов без значения
893 Объявляет — const bool bClampToOuterRange = false;
894 Объявляет — const bool bForceLoop = true;
895 Объявляет — const FFrameRate FrameRate = Section->GetTypedOuter<UMovieScene>()->GetTickResolution();
896 Записывает в InitialDragTransform значение MakeUnique<FMovieSceneSequenceTransform>(Section->Params.MakeTransform(FrameRate, Section->GetRange(), nullptr, bClampToOuterRange, bForceLoop))
```

<a id="sym-1064177"></a>

## UE::Sequencer::FCommonAnimationSection::ResizeSection

Source/Editor/MovieSceneTools/Private/TrackEditors/CommonAnimationTrackEditor.cpp, строка 899 · function

```
void UE::Sequencer::FCommonAnimationSection::ResizeSection(ESequencerSectionResizeMode ResizeMode,FFrameNumber ResizeTime)
```

AST · строки 899–910

```
901 Объявляет — UMovieSceneSkeletalAnimationSection* Section = WeakSection.Get();
903 Если (Section && ResizeMode == SSRM_LeadingEdge && Section->Params.PlayRate.GetType() != EMovieSceneTimeWarpType::Custom)
905   Объявляет — const FFrameRate FrameRate = Section->GetTypedOuter<UMovieScene>()->GetTickResolution();
906   Записывает в Section->Params.FirstLoopStartFrameOffset значение (InitialDragTransform->TransformTime(ResizeTime).AsDecimal() * FrameRate).RoundToFrame()
909 Вызывает ISequencerSection::ResizeSection(ResizeMode, ResizeTime)
```

<a id="sym-1064178"></a>

## UE::Sequencer::FCommonAnimationSection::BeginSlipSection

Source/Editor/MovieSceneTools/Private/TrackEditors/CommonAnimationTrackEditor.cpp, строка 912 · function

```
void UE::Sequencer::FCommonAnimationSection::BeginSlipSection()
```

Передаёт управление BeginResizeSection без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 912–915

```
914 Вызывает BeginResizeSection()
```

<a id="sym-1064179"></a>

## UE::Sequencer::FCommonAnimationSection::SlipSection

Source/Editor/MovieSceneTools/Private/TrackEditors/CommonAnimationTrackEditor.cpp, строка 917 · function

```
void UE::Sequencer::FCommonAnimationSection::SlipSection(FFrameNumber SlipTime)
```

AST · строки 917–926

```
919 Объявляет — UMovieSceneSkeletalAnimationSection* Section = WeakSection.Get();
920 Если (Section)
922   Объявляет — const FFrameRate FrameRate = Section->GetTypedOuter<UMovieScene>()->GetTickResolution();
923   Записывает в Section->Params.FirstLoopStartFrameOffset значение (InitialDragTransform->TransformTime(SlipTime).AsDecimal() * FrameRate).RoundToFrame()
925 Вызывает ISequencerSection::SlipSection(SlipTime)
```

<a id="sym-1064180"></a>

## UE::Sequencer::FCommonAnimationSection::RequestDeleteKeyArea

Source/Editor/MovieSceneTools/Private/TrackEditors/CommonAnimationTrackEditor.cpp, строка 928 · function

```
bool UE::Sequencer::FCommonAnimationSection::RequestDeleteKeyArea(const TArray<FName> & KeyAreaNamePath)
```

AST · строки 928–937

```
930 Объявляет — UMovieSceneSkeletalAnimationSection* Section = WeakSection.Get();
931 Если (Section)
933   Вызывает Section->Modify()
934   Вызывает Section->DeleteChannels(KeyAreaNamePath)
936 Возвращает true
```

<a id="sym-1064181"></a>

## UE::Sequencer::FCommonAnimationSection::CustomizePropertiesDetailsView

Source/Editor/MovieSceneTools/Private/TrackEditors/CommonAnimationTrackEditor.cpp, строка 939 · function

```
void UE::Sequencer::FCommonAnimationSection::CustomizePropertiesDetailsView(TSharedRef<IDetailsView> DetailsView,const FSequencerSectionPropertyDetailsViewCustomizationParams & InParams) const
```

AST · строки 939–944

```
941 Вызывает DetailsView->RegisterInstancedCustomPropertyTypeLayout( TEXT("MovieSceneSkeletalAnimationParams"), FOnGetPropertyTypeCustomizationInstance::CreateLambda([=]() { return MakeShared<FMovieSceneSkeletalAnimationParamsDetailCustomization>(InParams); }))
```

<a id="sym-1064182"></a>

## UE::Sequencer::FCommonAnimationSection::CustomizePropertiesDetailsView::__anon59a154270402

Source/Editor/MovieSceneTools/Private/TrackEditors/CommonAnimationTrackEditor.cpp, строка 943 · function

```
UE::Sequencer::FCommonAnimationSection::CustomizePropertiesDetailsView::__anon59a154270402()
```

Лямбда AST · строки 943–943

```
943 Захват лямбды — [=]
943 Возвращает MakeShared<FMovieSceneSkeletalAnimationParamsDetailCustomization>(InParams)
```

<a id="sym-1064183"></a>

## UE::Sequencer::FCommonAnimationSection::BuildSectionContextMenu

Source/Editor/MovieSceneTools/Private/TrackEditors/CommonAnimationTrackEditor.cpp, строка 946 · function

```
void UE::Sequencer::FCommonAnimationSection::BuildSectionContextMenu(FMenuBuilder & MenuBuilder,const FGuid & ObjectBinding)
```

AST · строки 946–1288

```
948 Объявляет — const TSharedPtr<ISequencer> SequencerPtr = Sequencer.Pin();
949 Если (!SequencerPtr.IsValid())
951   Завершает вызов без значения
954 Объявляет — UMovieSceneSkeletalAnimationSection* Section = WeakSection.Get();
955 Если (!Section)
957   Завершает вызов без значения
960 Объявляет — UMovieSceneCommonAnimationTrack* const Track = Section->GetTypedOuter<UMovieSceneCommonAnimationTrack>();
961 Если (!IsValid(Track))
963   Завершает вызов без значения
967 Объявляет — USkeleton* const Skeleton = UE::Sequencer::FCommonAnimationTrackEditor::AcquireSkeletonFromObjectGuid(ObjectBinding, SequencerPtr);
968 Если (!IsValid(Skeleton))
970   Завершает вызов без значения
973 Объявляет — const int32 NumBones = Skeleton->GetReferenceSkeleton().GetNum();
974 Объявляет — TArray<FName> BoneNames;
975 Цикл — for (int32 BoneIndex = 0; BoneIndex < NumBones; ++BoneIndex)
977   Вызывает BoneNames.Add(Skeleton->GetReferenceSkeleton().GetBoneName(BoneIndex))
980 Объявляет — auto MatchToBone = [this, ObjectBinding, Skeleton, Section](bool bMatchPrevious, int32 Index) { return FUIAction( FExecuteAction::CreateLambda([this, ObjectBinding, Skeleton, bMatchPrevious, Index, Section] { const TSharedPtr<ISequencer> SequencerPtr = Sequencer.Pin(); if (!SequencerPtr.IsValid()) { return; } UMovieSceneCommonAnimationTrack* const Track = Section->GetTypedOuter<UMovieSceneCommonAnimationTrack>(); if (!IsValid(Track)) { return; } FScopedTransaction MatchSection(LOCTEXT("MatchSectionByBone_Transaction", "Match Section By Bone")); Section->Modify(); Section->bMatchWithPrevious = bMatchPrevious; if (Index >= 0) { USkeletalMeshComponent* const SkelMeshComp = UE::Sequencer::FCommonAnimationTrackEditor::AcquireSkeletalMeshFromObjectGuid(ObjectBinding, SequencerPtr); FName Name = Skeleton->GetReferenceSkeleton().GetBoneName(Index); Section->MatchSectionByBoneTransform(SkelMeshComp, SequencerPtr->GetLocalTime().Time, SequencerPtr->GetLocalTime().Rate, Name); } else { Section->ClearMatchedOffsetTransforms(); } SequencerPtr->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::TrackValueChanged); } ), FCanExecuteAction::CreateLambda([this]() -> bool { return Sequencer.IsValid(); }), FIsActionChecked::CreateLambda([this, ObjectBinding, Index, Section]() -> bool { const TSharedPtr<ISequencer> SequencerPtr = Sequencer.Pin(); if (!SequencerPtr.IsValid()) { return false; } USkeleton* const Skeleton = UE::Sequencer::FCommonAnimationTrackEditor::AcquireSkeletonFromObjectGuid(ObjectBinding, SequencerPtr); if (!IsValid(Skeleton)) { return false; } if (Index >= 0) { FName Name = Skeleton->GetReferenceSkeleton().GetBoneName(Index); return (Section->MatchedBoneName == Name); } return (Section->MatchedBoneName == NAME_None); }) ); };
1044 Если (!ShouldShowLegacyBoneMatching())
1046   Завершает вызов без значения
1049 Вызывает MenuBuilder.BeginSection(NAME_None, LOCTEXT("MotionBlendingOptions", "Motion Blending Options"))
1051 Вызывает MenuBuilder.AddSubMenu( LOCTEXT("MatchWithThisBoneInPreviousClip", "Match With This Bone In Previous Clip"), LOCTEXT("MatchWithThisBoneInPreviousClip_Tooltip", "Match This Bone With Previous Clip At Current Frame"), FNewMenuDelegate::CreateLambda([MatchToBone, BoneNames](FMenuBuilder& SubMenuBuilder) { int32 Index = -1; FText NoNameText = LOCTEXT("TurnOffBoneMatching", "Turn Off Matching"); FText NoNameTooltipText = LOCTEXT("TurnOffMatchingTooltip", "Turn Off Any Bone Matching"); SubMenuBuilder.AddMenuEntry( NoNameText, NoNameTooltipText, FSlateIcon(), MatchToBone(true, Index++), NAME_None, EUserInterfaceActionType::RadioButton); for (const FName& BoneName : BoneNames) { FText Name = FText::FromName(BoneName); FText Text = FText::Format(LOCTEXT("BoneNameSelect", "{0}"), Name); FText TooltipText = FText::Format(LOCTEXT("BoneNameSelectTooltip", "Match To This Bone {0}"), Name); SubMenuBuilder.AddMenuEntry( Text, TooltipText, FSlateIcon(), MatchToBone(true, Index++), NAME_None, EUserInterfaceActionType::RadioButton); } }))
1073 Вызывает MenuBuilder.AddSubMenu( LOCTEXT("MatchWithThisBoneInNextClip", "Match With This Bone In Next Clip"), LOCTEXT("MatchWithThisBoneInNextClip_Tooltip", "Match This Bone With Next Clip At Current Frame"), FNewMenuDelegate::CreateLambda([MatchToBone, BoneNames](FMenuBuilder& SubMenuBuilder) { int32 Index = -1; FText NoNameText = LOCTEXT("TurnOffBoneMatching", "Turn Off Matching"); FText NoNameTooltipText = LOCTEXT("TurnOffMatchingTooltip", "Turn Off Any Bone Matching"); SubMenuBuilder.AddMenuEntry( NoNameText, NoNameTooltipText, FSlateIcon(), MatchToBone(false, Index++), NAME_None, EUserInterfaceActionType::RadioButton); for (const FName& BoneName : BoneNames) { FText Name = FText::FromName(BoneName); FText Text = FText::Format(LOCTEXT("BoneNameSelect", "{0}"), Name); FText TooltipText = FText::Format(LOCTEXT("BoneNameSelectTooltip", "Match To This Bone {0}"), Name); SubMenuBuilder.AddMenuEntry( Text, TooltipText, FSlateIcon(), MatchToBone(false, Index++), NAME_None, EUserInterfaceActionType::RadioButton); } }))
1096 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("MatchTranslation", "Match X and Y Translation"), LOCTEXT("MatchTranslationTooltip", "Match the Translation to the Specified Bone"), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this, ObjectBinding, Section]() { const TSharedPtr<ISequencer> SequencerPtr = Sequencer.Pin(); if (!SequencerPtr.IsValid()) { return; } USkeletalMeshComponent* const SkelMeshComp = UE::Sequencer::FCommonAnimationTrackEditor::AcquireSkeletalMeshFromObjectGuid(ObjectBinding, SequencerPtr); FScopedTransaction MatchTransaction(LOCTEXT("MatchTranslation_Transaction", "Match Translation")); Section->Modify(); Section->ToggleMatchTranslation(); Section->MatchSectionByBoneTransform(SkelMeshComp, SequencerPtr->GetLocalTime().Time, SequencerPtr->GetLocalTime().Rate, Section->MatchedBoneName); SequencerPtr->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::TrackValueChanged); }), FCanExecuteAction::CreateLambda([]() -> bool { return true; }), FIsActionChecked::CreateLambda([Section]() -> bool { return Section->bMatchTranslation; })), NAME_None, EUserInterfaceActionType::ToggleButton)
1128 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("MatchZHeight", "Match Z Height"), LOCTEXT("MatchZHeightTooltip", "Match the Z Height, may want this off for better matching"), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this, ObjectBinding, Section]() { const TSharedPtr<ISequencer> SequencerPtr = Sequencer.Pin(); if (!SequencerPtr.IsValid()) { return; } USkeletalMeshComponent* const SkelMeshComp = UE::Sequencer::FCommonAnimationTrackEditor::AcquireSkeletalMeshFromObjectGuid(ObjectBinding, SequencerPtr); FScopedTransaction MatchTransaction(LOCTEXT("MatchZHeight_Transaction", "Match Z Height")); Section->Modify(); Section->ToggleMatchIncludeZHeight(); Section->MatchSectionByBoneTransform(SkelMeshComp, SequencerPtr->GetLocalTime().Time, SequencerPtr->GetLocalTime().Rate, Section->MatchedBoneName); SequencerPtr->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::TrackValueChanged); }), FCanExecuteAction::CreateLambda([]() -> bool { return true; }), FIsActionChecked::CreateLambda([Section]() -> bool { return Section->bMatchIncludeZHeight; })), NAME_None, EUserInterfaceActionType::ToggleButton )
1161 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("MatchYawRotation", "Match Yaw Rotation"), LOCTEXT("MatchYawRotationTooltip", "Match the Yaw Rotation, may want this off for better matching"), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this, ObjectBinding, Section]() { const TSharedPtr<ISequencer> SequencerPtr = Sequencer.Pin(); if (!SequencerPtr.IsValid()) { return; } USkeletalMeshComponent* const SkelMeshComp = UE::Sequencer::FCommonAnimationTrackEditor::AcquireSkeletalMeshFromObjectGuid(ObjectBinding, SequencerPtr); FScopedTransaction MatchTransaction(LOCTEXT("MatchYawRotation_Transaction", "Match Yaw Rotation")); Section->Modify(); Section->ToggleMatchIncludeYawRotation(); Section->MatchSectionByBoneTransform(SkelMeshComp, SequencerPtr->GetLocalTime().Time, SequencerPtr->GetLocalTime().Rate, Section->MatchedBoneName); SequencerPtr->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::TrackValueChanged); }), FCanExecuteAction::CreateLambda([]() -> bool { return true; }), FIsActionChecked::CreateLambda([Section]() -> bool { return Section->bMatchRotationYaw; })), NAME_None, EUserInterfaceActionType::ToggleButton)
1192 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("MatchPitchRotation", "Match Pitch Rotation"), LOCTEXT("MatchPitchRotationTooltip", "Match the Pitch Rotation, may want this off for better matching"), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this, ObjectBinding, Section]() { const TSharedPtr<ISequencer> SequencerPtr = Sequencer.Pin(); if (!SequencerPtr.IsValid()) { return; } USkeletalMeshComponent* const SkelMeshComp = UE::Sequencer::FCommonAnimationTrackEditor::AcquireSkeletalMeshFromObjectGuid(ObjectBinding, SequencerPtr); FScopedTransaction MatchTransaction(LOCTEXT("MatchPitchRotation_Transaction", "Match Pitch Rotation")); Section->Modify(); Section->ToggleMatchIncludePitchRotation(); Section->MatchSectionByBoneTransform(SkelMeshComp, SequencerPtr->GetLocalTime().Time, SequencerPtr->GetLocalTime().Rate, Section->MatchedBoneName); SequencerPtr->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::TrackValueChanged); }), FCanExecuteAction::CreateLambda([]() -> bool { return true; }), FIsActionChecked::CreateLambda([Section]() -> bool { return Section->bMatchRotationPitch; })), NAME_None, EUserInterfaceActionType::ToggleButton)
1224 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("MatchRollRotation", "Match Roll Rotation"), LOCTEXT("MatchRollRotationTooltip", "Match the Roll Rotation, may want this off for better matching"), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this, ObjectBinding, Section]() { const TSharedPtr<ISequencer> SequencerPtr = Sequencer.Pin(); if (!SequencerPtr.IsValid()) { return; } USkeletalMeshComponent* const SkelMeshComp = UE::Sequencer::FCommonAnimationTrackEditor::AcquireSkeletalMeshFromObjectGuid(ObjectBinding, SequencerPtr); FScopedTransaction MatchTransaction(LOCTEXT("MatchRollRotation_Transaction", "Match Roll Rotation")); Section->Modify(); Section->ToggleMatchIncludeRollRotation(); Section->MatchSectionByBoneTransform(SkelMeshComp, SequencerPtr->GetLocalTime().Time, SequencerPtr->GetLocalTime().Rate, Section->MatchedBoneName); SequencerPtr->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::TrackValueChanged); }), FCanExecuteAction::CreateLambda([]() -> bool { return true; }), FIsActionChecked::CreateLambda([Section]() -> bool { return Section->bMatchRotationRoll; })), NAME_None, EUserInterfaceActionType::ToggleButton)
1256 Вызывает MenuBuilder.EndSection()
1258 Вызывает MenuBuilder.BeginSection(NAME_None, LOCTEXT("SkelAnimSectionDisplay", "Display"))
1260 Вызывает MenuBuilder.AddMenuEntry( NSLOCTEXT("Sequencer", "ShowSkeletons", "Show Skeleton"), NSLOCTEXT("Sequencer", "ShowSkeletonsTooltip", "Show A Skeleton for this Section."), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this, Section]() { const TSharedPtr<ISequencer> SequencerPtr = Sequencer.Pin(); if (!SequencerPtr.IsValid()) { return; } Section->ToggleShowSkeleton(); SequencerPtr->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::TrackValueChanged); }), FCanExecuteAction::CreateLambda([this]() -> bool { return Sequencer.IsValid(); }), FIsActionChecked::CreateLambda([Section]() -> bool { return Section->bShowSkeleton; })), NAME_None, EUserInterfaceActionType::ToggleButton)
1287 Вызывает MenuBuilder.EndSection()
```

<a id="sym-1064184"></a>

## UE::Sequencer::FCommonAnimationSection::BuildSectionContextMenu::__anon59a154270502

Source/Editor/MovieSceneTools/Private/TrackEditors/CommonAnimationTrackEditor.cpp, строка 981 · function

```
UE::Sequencer::FCommonAnimationSection::BuildSectionContextMenu::__anon59a154270502(bool bMatchPrevious, int32 Index)
```

Лямбда AST · строки 981–1042

```
980 Захват лямбды — [this, ObjectBinding, Skeleton, Section]
982 Возвращает FUIAction( FExecuteAction::CreateLambda([this, ObjectBinding, Skeleton, bMatchPrevious, Index, Section] { const TSharedPtr<ISequencer> SequencerPtr = Sequencer.Pin(); if (!SequencerPtr.IsValid()) { return; } UMovieSceneCommonAnimationTrack* const Track = Section->GetTypedOuter<UMovieSceneCommonAnimationTrack>(); if (!IsValid(Track)) { return; } FScopedTransaction MatchSection(LOCTEXT("MatchSectionByBone_Transaction", "Match Section By Bone")); Section->Modify(); Section->bMatchWithPrevious = bMatchPrevious; if (Index >= 0) { USkeletalMeshComponent* const SkelMeshComp = UE::Sequencer::FCommonAnimationTrackEditor::AcquireSkeletalMeshFromObjectGuid(ObjectBinding, SequencerPtr); FName Name = Skeleton->GetReferenceSkeleton().GetBoneName(Index); Section->MatchSectionByBoneTransform(SkelMeshComp, SequencerPtr->GetLocalTime().Time, SequencerPtr->GetLocalTime().Rate, Name); } else { Section->ClearMatchedOffsetTransforms(); } SequencerPtr->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::TrackValueChanged); } ), FCanExecuteAction::CreateLambda([this]() -> bool { return Sequencer.IsValid(); }), FIsActionChecked::CreateLambda([this, ObjectBinding, Index, Section]() -> bool { const TSharedPtr<ISequencer> SequencerPtr = Sequencer.Pin(); if (!SequencerPtr.IsValid()) { return false; } USkeleton* const Skeleton = UE::Sequencer::FCommonAnimationTrackEditor::AcquireSkeletonFromObjectGuid(ObjectBinding, SequencerPtr); if (!IsValid(Skeleton)) { return false; } if (Index >= 0) { FName Name = Skeleton->GetReferenceSkeleton().GetBoneName(Index); return (Section->MatchedBoneName == Name); } return (Section->MatchedBoneName == NAME_None); }) )
```

<a id="sym-1064185"></a>

## UE::Sequencer::FCommonAnimationSection::BuildSectionContextMenu::__anon59a154270502::__anon59a154270602

Source/Editor/MovieSceneTools/Private/TrackEditors/CommonAnimationTrackEditor.cpp, строка 984 · function

```
UE::Sequencer::FCommonAnimationSection::BuildSectionContextMenu::__anon59a154270502::__anon59a154270602
```

Лямбда AST · строки 984–1013

```
983 Захват лямбды — [this, ObjectBinding, Skeleton, bMatchPrevious, Index, Section]
985 Объявляет — const TSharedPtr<ISequencer> SequencerPtr = Sequencer.Pin();
986 Если (!SequencerPtr.IsValid())
988   Завершает вызов без значения
991 Объявляет — UMovieSceneCommonAnimationTrack* const Track = Section->GetTypedOuter<UMovieSceneCommonAnimationTrack>();
992 Если (!IsValid(Track))
994   Завершает вызов без значения
997 Объявляет — FScopedTransaction MatchSection(LOCTEXT("MatchSectionByBone_Transaction", "Match Section By Bone"));
998 Вызывает Section->Modify()
999 Записывает в Section->bMatchWithPrevious значение bMatchPrevious
1000 Если (Index >= 0)
1002   Объявляет — USkeletalMeshComponent* const SkelMeshComp = UE::Sequencer::FCommonAnimationTrackEditor::AcquireSkeletalMeshFromObjectGuid(ObjectBinding, SequencerPtr);
1004   Объявляет — FName Name = Skeleton->GetReferenceSkeleton().GetBoneName(Index);
1005   Вызывает Section->MatchSectionByBoneTransform(SkelMeshComp, SequencerPtr->GetLocalTime().Time, SequencerPtr->GetLocalTime().Rate, Name)
1007 Иначе
1009   Вызывает Section->ClearMatchedOffsetTransforms()
1011 Вызывает SequencerPtr->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::TrackValueChanged)
```

<a id="sym-1064186"></a>

## UE::Sequencer::FCommonAnimationSection::BuildSectionContextMenu::__anon59a154270502::__anon59a154270702

Source/Editor/MovieSceneTools/Private/TrackEditors/CommonAnimationTrackEditor.cpp, строка 1016 · function

```
bool UE::Sequencer::FCommonAnimationSection::BuildSectionContextMenu::__anon59a154270502::__anon59a154270702()
```

Лямбда AST · строки 1016–1018

```
1015 Захват лямбды — [this]
1017 Возвращает Sequencer.IsValid()
```

<a id="sym-1064187"></a>

## UE::Sequencer::FCommonAnimationSection::BuildSectionContextMenu::__anon59a154270502::__anon59a154270802

Source/Editor/MovieSceneTools/Private/TrackEditors/CommonAnimationTrackEditor.cpp, строка 1020 · function

```
bool UE::Sequencer::FCommonAnimationSection::BuildSectionContextMenu::__anon59a154270502::__anon59a154270802()
```

Лямбда AST · строки 1020–1040

```
1019 Захват лямбды — [this, ObjectBinding, Index, Section]
1021 Объявляет — const TSharedPtr<ISequencer> SequencerPtr = Sequencer.Pin();
1022 Если (!SequencerPtr.IsValid())
1024   Возвращает false
1027 Объявляет — USkeleton* const Skeleton = UE::Sequencer::FCommonAnimationTrackEditor::AcquireSkeletonFromObjectGuid(ObjectBinding, SequencerPtr);
1028 Если (!IsValid(Skeleton))
1030   Возвращает false
1033 Если (Index >= 0)
1035   Объявляет — FName Name = Skeleton->GetReferenceSkeleton().GetBoneName(Index);
1036   Возвращает (Section->MatchedBoneName == Name)
1039 Возвращает (Section->MatchedBoneName == NAME_None)
```

<a id="sym-1064188"></a>

## UE::Sequencer::FCommonAnimationSection::BuildSectionContextMenu::__anon59a154270902

Source/Editor/MovieSceneTools/Private/TrackEditors/CommonAnimationTrackEditor.cpp, строка 1054 · function

```
UE::Sequencer::FCommonAnimationSection::BuildSectionContextMenu::__anon59a154270902(FMenuBuilder& SubMenuBuilder)
```

Лямбда AST · строки 1054–1071

```
1053 Захват лямбды — [MatchToBone, BoneNames]
1055 Объявляет — int32 Index = -1;
1056 Объявляет — FText NoNameText = LOCTEXT("TurnOffBoneMatching", "Turn Off Matching");
1057 Объявляет — FText NoNameTooltipText = LOCTEXT("TurnOffMatchingTooltip", "Turn Off Any Bone Matching");
1058 Вызывает SubMenuBuilder.AddMenuEntry( NoNameText, NoNameTooltipText, FSlateIcon(), MatchToBone(true, Index++), NAME_None, EUserInterfaceActionType::RadioButton)
1062 Перебор — for (const FName& BoneName : BoneNames)
1064   Объявляет — FText Name = FText::FromName(BoneName);
1065   Объявляет — FText Text = FText::Format(LOCTEXT("BoneNameSelect", "{0}"), Name);
1066   Объявляет — FText TooltipText = FText::Format(LOCTEXT("BoneNameSelectTooltip", "Match To This Bone {0}"), Name);
1067   Вызывает SubMenuBuilder.AddMenuEntry( Text, TooltipText, FSlateIcon(), MatchToBone(true, Index++), NAME_None, EUserInterfaceActionType::RadioButton)
```

<a id="sym-1064189"></a>

## UE::Sequencer::FCommonAnimationSection::BuildSectionContextMenu::__anon59a154270a02

Source/Editor/MovieSceneTools/Private/TrackEditors/CommonAnimationTrackEditor.cpp, строка 1076 · function

```
UE::Sequencer::FCommonAnimationSection::BuildSectionContextMenu::__anon59a154270a02(FMenuBuilder& SubMenuBuilder)
```

Лямбда AST · строки 1076–1094

```
1075 Захват лямбды — [MatchToBone, BoneNames]
1077 Объявляет — int32 Index = -1;
1079 Объявляет — FText NoNameText = LOCTEXT("TurnOffBoneMatching", "Turn Off Matching");
1080 Объявляет — FText NoNameTooltipText = LOCTEXT("TurnOffMatchingTooltip", "Turn Off Any Bone Matching");
1081 Вызывает SubMenuBuilder.AddMenuEntry( NoNameText, NoNameTooltipText, FSlateIcon(), MatchToBone(false, Index++), NAME_None, EUserInterfaceActionType::RadioButton)
1085 Перебор — for (const FName& BoneName : BoneNames)
1087   Объявляет — FText Name = FText::FromName(BoneName);
1088   Объявляет — FText Text = FText::Format(LOCTEXT("BoneNameSelect", "{0}"), Name);
1089   Объявляет — FText TooltipText = FText::Format(LOCTEXT("BoneNameSelectTooltip", "Match To This Bone {0}"), Name);
1090   Вызывает SubMenuBuilder.AddMenuEntry( Text, TooltipText, FSlateIcon(), MatchToBone(false, Index++), NAME_None, EUserInterfaceActionType::RadioButton)
```

<a id="sym-1064190"></a>

## UE::Sequencer::FCommonAnimationSection::BuildSectionContextMenu::__anon59a154270b02

Source/Editor/MovieSceneTools/Private/TrackEditors/CommonAnimationTrackEditor.cpp, строка 1102 · function

```
UE::Sequencer::FCommonAnimationSection::BuildSectionContextMenu::__anon59a154270b02()
```

Лямбда AST · строки 1102–1116

```
1101 Захват лямбды — [this, ObjectBinding, Section]
1103 Объявляет — const TSharedPtr<ISequencer> SequencerPtr = Sequencer.Pin();
1104 Если (!SequencerPtr.IsValid())
1106   Завершает вызов без значения
1109 Объявляет — USkeletalMeshComponent* const SkelMeshComp = UE::Sequencer::FCommonAnimationTrackEditor::AcquireSkeletalMeshFromObjectGuid(ObjectBinding, SequencerPtr);
1111 Объявляет — FScopedTransaction MatchTransaction(LOCTEXT("MatchTranslation_Transaction", "Match Translation"));
1112 Вызывает Section->Modify()
1113 Вызывает Section->ToggleMatchTranslation()
1114 Вызывает Section->MatchSectionByBoneTransform(SkelMeshComp, SequencerPtr->GetLocalTime().Time, SequencerPtr->GetLocalTime().Rate, Section->MatchedBoneName)
1115 Вызывает SequencerPtr->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::TrackValueChanged)
```

<a id="sym-1064191"></a>

## UE::Sequencer::FCommonAnimationSection::BuildSectionContextMenu::__anon59a154270c02

Source/Editor/MovieSceneTools/Private/TrackEditors/CommonAnimationTrackEditor.cpp, строка 1118 · function

```
bool UE::Sequencer::FCommonAnimationSection::BuildSectionContextMenu::__anon59a154270c02()
```

Лямбда AST · строки 1118–1120

```
1117 Захват лямбды — []
1119 Возвращает true
```

<a id="sym-1064192"></a>

## UE::Sequencer::FCommonAnimationSection::BuildSectionContextMenu::__anon59a154270d02

Source/Editor/MovieSceneTools/Private/TrackEditors/CommonAnimationTrackEditor.cpp, строка 1122 · function

```
bool UE::Sequencer::FCommonAnimationSection::BuildSectionContextMenu::__anon59a154270d02()
```

Лямбда AST · строки 1122–1124

```
1121 Захват лямбды — [Section]
1123 Возвращает Section->bMatchTranslation
```

<a id="sym-1064193"></a>

## UE::Sequencer::FCommonAnimationSection::BuildSectionContextMenu::__anon59a154270e02

Source/Editor/MovieSceneTools/Private/TrackEditors/CommonAnimationTrackEditor.cpp, строка 1134 · function

```
UE::Sequencer::FCommonAnimationSection::BuildSectionContextMenu::__anon59a154270e02()
```

Лямбда AST · строки 1134–1148

```
1133 Захват лямбды — [this, ObjectBinding, Section]
1135 Объявляет — const TSharedPtr<ISequencer> SequencerPtr = Sequencer.Pin();
1136 Если (!SequencerPtr.IsValid())
1138   Завершает вызов без значения
1141 Объявляет — USkeletalMeshComponent* const SkelMeshComp = UE::Sequencer::FCommonAnimationTrackEditor::AcquireSkeletalMeshFromObjectGuid(ObjectBinding, SequencerPtr);
1143 Объявляет — FScopedTransaction MatchTransaction(LOCTEXT("MatchZHeight_Transaction", "Match Z Height"));
1144 Вызывает Section->Modify()
1145 Вызывает Section->ToggleMatchIncludeZHeight()
1146 Вызывает Section->MatchSectionByBoneTransform(SkelMeshComp, SequencerPtr->GetLocalTime().Time, SequencerPtr->GetLocalTime().Rate, Section->MatchedBoneName)
1147 Вызывает SequencerPtr->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::TrackValueChanged)
```

<a id="sym-1064194"></a>

## UE::Sequencer::FCommonAnimationSection::BuildSectionContextMenu::__anon59a154270f02

Source/Editor/MovieSceneTools/Private/TrackEditors/CommonAnimationTrackEditor.cpp, строка 1150 · function

```
bool UE::Sequencer::FCommonAnimationSection::BuildSectionContextMenu::__anon59a154270f02()
```

Лямбда AST · строки 1150–1152

```
1149 Захват лямбды — []
1151 Возвращает true
```

<a id="sym-1064195"></a>

## UE::Sequencer::FCommonAnimationSection::BuildSectionContextMenu::__anon59a154271002

Source/Editor/MovieSceneTools/Private/TrackEditors/CommonAnimationTrackEditor.cpp, строка 1154 · function

```
bool UE::Sequencer::FCommonAnimationSection::BuildSectionContextMenu::__anon59a154271002()
```

Лямбда AST · строки 1154–1156

```
1153 Захват лямбды — [Section]
1155 Возвращает Section->bMatchIncludeZHeight
```

<a id="sym-1064196"></a>

## UE::Sequencer::FCommonAnimationSection::BuildSectionContextMenu::__anon59a154271102

Source/Editor/MovieSceneTools/Private/TrackEditors/CommonAnimationTrackEditor.cpp, строка 1167 · function

```
UE::Sequencer::FCommonAnimationSection::BuildSectionContextMenu::__anon59a154271102()
```

Лямбда AST · строки 1167–1180

```
1166 Захват лямбды — [this, ObjectBinding, Section]
1168 Объявляет — const TSharedPtr<ISequencer> SequencerPtr = Sequencer.Pin();
1169 Если (!SequencerPtr.IsValid())
1171   Завершает вызов без значения
1174 Объявляет — USkeletalMeshComponent* const SkelMeshComp = UE::Sequencer::FCommonAnimationTrackEditor::AcquireSkeletalMeshFromObjectGuid(ObjectBinding, SequencerPtr);
1176 Объявляет — FScopedTransaction MatchTransaction(LOCTEXT("MatchYawRotation_Transaction", "Match Yaw Rotation"));
1177 Вызывает Section->Modify()
1178 Вызывает Section->ToggleMatchIncludeYawRotation()
1179 Вызывает Section->MatchSectionByBoneTransform(SkelMeshComp, SequencerPtr->GetLocalTime().Time, SequencerPtr->GetLocalTime().Rate, Section->MatchedBoneName)
1180 Вызывает SequencerPtr->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::TrackValueChanged)
```

<a id="sym-1064197"></a>

## UE::Sequencer::FCommonAnimationSection::BuildSectionContextMenu::__anon59a154271202

Source/Editor/MovieSceneTools/Private/TrackEditors/CommonAnimationTrackEditor.cpp, строка 1182 · function

```
bool UE::Sequencer::FCommonAnimationSection::BuildSectionContextMenu::__anon59a154271202()
```

Лямбда AST · строки 1182–1184

```
1181 Захват лямбды — []
1183 Возвращает true
```

<a id="sym-1064198"></a>

## UE::Sequencer::FCommonAnimationSection::BuildSectionContextMenu::__anon59a154271302

Source/Editor/MovieSceneTools/Private/TrackEditors/CommonAnimationTrackEditor.cpp, строка 1186 · function

```
bool UE::Sequencer::FCommonAnimationSection::BuildSectionContextMenu::__anon59a154271302()
```

Лямбда AST · строки 1186–1188

```
1185 Захват лямбды — [Section]
1187 Возвращает Section->bMatchRotationYaw
```

<a id="sym-1064199"></a>

## UE::Sequencer::FCommonAnimationSection::BuildSectionContextMenu::__anon59a154271402

Source/Editor/MovieSceneTools/Private/TrackEditors/CommonAnimationTrackEditor.cpp, строка 1198 · function

```
UE::Sequencer::FCommonAnimationSection::BuildSectionContextMenu::__anon59a154271402()
```

Лямбда AST · строки 1198–1212

```
1197 Захват лямбды — [this, ObjectBinding, Section]
1199 Объявляет — const TSharedPtr<ISequencer> SequencerPtr = Sequencer.Pin();
1200 Если (!SequencerPtr.IsValid())
1202   Завершает вызов без значения
1205 Объявляет — USkeletalMeshComponent* const SkelMeshComp = UE::Sequencer::FCommonAnimationTrackEditor::AcquireSkeletalMeshFromObjectGuid(ObjectBinding, SequencerPtr);
1207 Объявляет — FScopedTransaction MatchTransaction(LOCTEXT("MatchPitchRotation_Transaction", "Match Pitch Rotation"));
1208 Вызывает Section->Modify()
1209 Вызывает Section->ToggleMatchIncludePitchRotation()
1210 Вызывает Section->MatchSectionByBoneTransform(SkelMeshComp, SequencerPtr->GetLocalTime().Time, SequencerPtr->GetLocalTime().Rate, Section->MatchedBoneName)
1211 Вызывает SequencerPtr->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::TrackValueChanged)
```

<a id="sym-1064200"></a>

## UE::Sequencer::FCommonAnimationSection::BuildSectionContextMenu::__anon59a154271502

Source/Editor/MovieSceneTools/Private/TrackEditors/CommonAnimationTrackEditor.cpp, строка 1214 · function

```
bool UE::Sequencer::FCommonAnimationSection::BuildSectionContextMenu::__anon59a154271502()
```

Лямбда AST · строки 1214–1216

```
1213 Захват лямбды — []
1215 Возвращает true
```

<a id="sym-1064201"></a>

## UE::Sequencer::FCommonAnimationSection::BuildSectionContextMenu::__anon59a154271602

Source/Editor/MovieSceneTools/Private/TrackEditors/CommonAnimationTrackEditor.cpp, строка 1218 · function

```
bool UE::Sequencer::FCommonAnimationSection::BuildSectionContextMenu::__anon59a154271602()
```

Лямбда AST · строки 1218–1220

```
1217 Захват лямбды — [Section]
1219 Возвращает Section->bMatchRotationPitch
```

<a id="sym-1064202"></a>

## UE::Sequencer::FCommonAnimationSection::BuildSectionContextMenu::__anon59a154271702

Source/Editor/MovieSceneTools/Private/TrackEditors/CommonAnimationTrackEditor.cpp, строка 1230 · function

```
UE::Sequencer::FCommonAnimationSection::BuildSectionContextMenu::__anon59a154271702()
```

Лямбда AST · строки 1230–1244

```
1229 Захват лямбды — [this, ObjectBinding, Section]
1231 Объявляет — const TSharedPtr<ISequencer> SequencerPtr = Sequencer.Pin();
1232 Если (!SequencerPtr.IsValid())
1234   Завершает вызов без значения
1237 Объявляет — USkeletalMeshComponent* const SkelMeshComp = UE::Sequencer::FCommonAnimationTrackEditor::AcquireSkeletalMeshFromObjectGuid(ObjectBinding, SequencerPtr);
1239 Объявляет — FScopedTransaction MatchTransaction(LOCTEXT("MatchRollRotation_Transaction", "Match Roll Rotation"));
1240 Вызывает Section->Modify()
1241 Вызывает Section->ToggleMatchIncludeRollRotation()
1242 Вызывает Section->MatchSectionByBoneTransform(SkelMeshComp, SequencerPtr->GetLocalTime().Time, SequencerPtr->GetLocalTime().Rate, Section->MatchedBoneName)
1243 Вызывает SequencerPtr->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::TrackValueChanged)
```

<a id="sym-1064203"></a>

## UE::Sequencer::FCommonAnimationSection::BuildSectionContextMenu::__anon59a154271802

Source/Editor/MovieSceneTools/Private/TrackEditors/CommonAnimationTrackEditor.cpp, строка 1246 · function

```
bool UE::Sequencer::FCommonAnimationSection::BuildSectionContextMenu::__anon59a154271802()
```

Лямбда AST · строки 1246–1248

```
1245 Захват лямбды — []
1247 Возвращает true
```

<a id="sym-1064204"></a>

## UE::Sequencer::FCommonAnimationSection::BuildSectionContextMenu::__anon59a154271902

Source/Editor/MovieSceneTools/Private/TrackEditors/CommonAnimationTrackEditor.cpp, строка 1250 · function

```
bool UE::Sequencer::FCommonAnimationSection::BuildSectionContextMenu::__anon59a154271902()
```

Лямбда AST · строки 1250–1252

```
1249 Захват лямбды — [Section]
1251 Возвращает Section->bMatchRotationRoll
```

<a id="sym-1064205"></a>

## UE::Sequencer::FCommonAnimationSection::BuildSectionContextMenu::__anon59a154271a02

Source/Editor/MovieSceneTools/Private/TrackEditors/CommonAnimationTrackEditor.cpp, строка 1266 · function

```
UE::Sequencer::FCommonAnimationSection::BuildSectionContextMenu::__anon59a154271a02()
```

Лямбда AST · строки 1266–1275

```
1265 Захват лямбды — [this, Section]
1267 Объявляет — const TSharedPtr<ISequencer> SequencerPtr = Sequencer.Pin();
1268 Если (!SequencerPtr.IsValid())
1270   Завершает вызов без значения
1273 Вызывает Section->ToggleShowSkeleton()
1274 Вызывает SequencerPtr->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::TrackValueChanged)
```

<a id="sym-1064206"></a>

## UE::Sequencer::FCommonAnimationSection::BuildSectionContextMenu::__anon59a154271b02

Source/Editor/MovieSceneTools/Private/TrackEditors/CommonAnimationTrackEditor.cpp, строка 1277 · function

```
bool UE::Sequencer::FCommonAnimationSection::BuildSectionContextMenu::__anon59a154271b02()
```

Лямбда AST · строки 1277–1279

```
1276 Захват лямбды — [this]
1278 Возвращает Sequencer.IsValid()
```

<a id="sym-1064207"></a>

## UE::Sequencer::FCommonAnimationSection::BuildSectionContextMenu::__anon59a154271c02

Source/Editor/MovieSceneTools/Private/TrackEditors/CommonAnimationTrackEditor.cpp, строка 1281 · function

```
bool UE::Sequencer::FCommonAnimationSection::BuildSectionContextMenu::__anon59a154271c02()
```

Лямбда AST · строки 1281–1283

```
1280 Захват лямбды — [Section]
1282 Возвращает Section->bShowSkeleton
```

<a id="sym-1064208"></a>

## UE::Sequencer::FCommonAnimationTrackEditor::AcquireAllBoundSkeletalMeshObjectsFromObjectGuid

Source/Editor/MovieSceneTools/Private/TrackEditors/CommonAnimationTrackEditor.cpp, строка 1290 · function

```
bool UE::Sequencer::FCommonAnimationTrackEditor::AcquireAllBoundSkeletalMeshObjectsFromObjectGuid(const FGuid & Guid,TSharedPtr<ISequencer> SequencerPtr,TArray<USkeletalMeshComponent * > & OutSkelMeshComponents,TArray<FGuid> & OutBindingIds)
```

AST · строки 1290–1330

```
1293 Объявляет — UObject* BoundObject = SequencerPtr.IsValid() ? SequencerPtr->FindSpawnedObjectOrTemplate(Guid) : nullptr;
1294 Если (AActor* Actor = Cast<AActor>(BoundObject))
1296   Объявляет — TArray<USkeletalMeshComponent*> ActorSkelMeshComps;
1297   Вызывает Actor->GetComponents(ActorSkelMeshComps)
1299   Если (ActorSkelMeshComps.Num() == 1)
1301     Вызывает OutSkelMeshComponents.Add(ActorSkelMeshComps[0])
1302     Вызывает OutBindingIds.Add(Guid)
1304   Иначе
1306     Объявляет — constexpr bool bCreateHandleIfMissing = false;
1307     Перебор — for (USkeletalMeshComponent* Component : ActorSkelMeshComps)
1309       Если (Component)
1311         Объявляет — FGuid ObjectHandle = SequencerPtr->GetHandleToObject(Component, bCreateHandleIfMissing);
1312         Если (ObjectHandle.IsValid())
1314           Вызывает OutSkelMeshComponents.Add(Component)
1315           Вызывает OutBindingIds.Add(ObjectHandle)
1321 Иначе
1321   Если (USkeletalMeshComponent* SkeletalMeshComponent = Cast<USkeletalMeshComponent>(BoundObject))
1323     Если (SkeletalMeshComponent->GetSkeletalMeshAsset())
1325       Вызывает OutSkelMeshComponents.Add(SkeletalMeshComponent)
1326       Вызывает OutBindingIds.Add(Guid)
1329 Возвращает OutSkelMeshComponents.Num() > 0
```

<a id="sym-1064209"></a>

## UE::Sequencer::FCommonAnimationTrackEditor::AcquireSkeletalMeshFromObjectGuid

Source/Editor/MovieSceneTools/Private/TrackEditors/CommonAnimationTrackEditor.cpp, строка 1332 · function

```
USkeletalMeshComponent * UE::Sequencer::FCommonAnimationTrackEditor::AcquireSkeletalMeshFromObjectGuid(const FGuid & Guid,TSharedPtr<ISequencer> SequencerPtr)
```

AST · строки 1332–1360

```
1334 Объявляет — UObject* BoundObject = SequencerPtr.IsValid() ? SequencerPtr->FindSpawnedObjectOrTemplate(Guid) : nullptr;
1336 Если (AActor* Actor = Cast<AActor>(BoundObject))
1338   Если (USkeletalMeshComponent* SkeletalMeshComponent = Cast<USkeletalMeshComponent>(Actor->GetRootComponent()))
1340     Возвращает SkeletalMeshComponent
1343   Объявляет — TArray<USkeletalMeshComponent*> SkeletalMeshComponents;
1344   Вызывает Actor->GetComponents(SkeletalMeshComponents)
1346   Если (SkeletalMeshComponents.Num() == 1)
1348     Возвращает SkeletalMeshComponents[0]
1351 Иначе
1351   Если (USkeletalMeshComponent* SkeletalMeshComponent = Cast<USkeletalMeshComponent>(BoundObject))
1353     Если (SkeletalMeshComponent->GetSkeletalMeshAsset())
1355       Возвращает SkeletalMeshComponent
1359 Возвращает nullptr
```

<a id="sym-1064210"></a>

## UE::Sequencer::FCommonAnimationTrackEditor::AcquireSkeletonFromObjectGuid

Source/Editor/MovieSceneTools/Private/TrackEditors/CommonAnimationTrackEditor.cpp, строка 1362 · function

```
USkeleton * UE::Sequencer::FCommonAnimationTrackEditor::AcquireSkeletonFromObjectGuid(const FGuid & Guid,TSharedPtr<ISequencer> SequencerPtr)
```

AST · строки 1362–1372

```
1364 Объявляет — TArray<USkeletalMeshComponent*> SkeletalMeshComponents = AcquireSkeletalMeshComponentsFromObjectGuid(Guid, SequencerPtr);
1366 Если (SkeletalMeshComponents.Num() == 1)
1368   Возвращает GetSkeletonFromComponent(SkeletalMeshComponents[0])
1371 Возвращает nullptr
```

<a id="sym-1064211"></a>

## UE::Sequencer::FCommonAnimationTrackEditor::CreatePoseAsset

Source/Editor/MovieSceneTools/Private/TrackEditors/CommonAnimationTrackEditor.cpp, строка 1374 · function

```
bool UE::Sequencer::FCommonAnimationTrackEditor::CreatePoseAsset(const TArray<UObject * > NewAssets,FGuid InObjectBinding)
```

AST · строки 1374–1425

```
1376 Объявляет — USkeletalMeshComponent* SkeletalMeshComponent = UE::Sequencer::FCommonAnimationTrackEditor::AcquireSkeletalMeshFromObjectGuid(InObjectBinding, GetSequencer());
1378 Объявляет — bool bResult = false;
1379 Если (NewAssets.Num() > 0)
1381   Перебор — for (auto NewAsset : NewAssets)
1383     Объявляет — UPoseAsset* NewPoseAsset = Cast<UPoseAsset>(NewAsset);
1384     Если (NewPoseAsset)
1386       Вызывает NewPoseAsset->AddPoseWithUniqueName(SkeletalMeshComponent)
1387       Записывает в bResult значение true
1392   Если (bResult)
1394     Объявляет — FText NotificationText;
1395     Если (NewAssets.Num() == 1)
1397       Записывает в NotificationText значение FText::Format(LOCTEXT("NumPoseAssetsCreated", "{0} Pose assets created."), NewAssets.Num())
1399     Иначе
1401       Записывает в NotificationText значение FText::Format(LOCTEXT("PoseAssetsCreated", "Pose asset created: '{0}'."), FText::FromString(NewAssets[0]->GetName()))
1404     Объявляет — FNotificationInfo Info(NotificationText);
1405     Записывает в Info.ExpireDuration значение 8.0f
1406     Записывает в Info.bUseLargeFont значение false
1407     Записывает в Info.Hyperlink значение FSimpleDelegate::CreateLambda([NewAssets]() { GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAssets(NewAssets); })
1411     Записывает в Info.HyperlinkText значение FText::Format(LOCTEXT("OpenNewPoseAssetHyperlink", "Open {0}"), FText::FromString(NewAssets[0]->GetName()))
1413     Объявляет — TSharedPtr<SNotificationItem> Notification = FSlateNotificationManager::Get().AddNotification(Info);
1414     Если ( Notification.IsValid() )
1416       Вызывает Notification->SetCompletionState( SNotificationItem::CS_Success )
1419   Иначе
1421     Вызывает FMessageDialog::Open(EAppMsgType::Ok, LOCTEXT("FailedToCreateAsset", "Failed to create asset"))
1424 Возвращает bResult
```

<a id="sym-1064212"></a>

## UE::Sequencer::FCommonAnimationTrackEditor::CreatePoseAsset::__anon59a154271d02

Source/Editor/MovieSceneTools/Private/TrackEditors/CommonAnimationTrackEditor.cpp, строка 1408 · function

```
UE::Sequencer::FCommonAnimationTrackEditor::CreatePoseAsset::__anon59a154271d02()
```

Лямбда AST · строки 1408–1410

```
1407 Захват лямбды — [NewAssets]
1409 Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAssets(NewAssets)
```

<a id="sym-1064213"></a>

## UE::Sequencer::FCommonAnimationTrackEditor::HandleCreatePoseAsset

Source/Editor/MovieSceneTools/Private/TrackEditors/CommonAnimationTrackEditor.cpp, строка 1428 · function

```
void UE::Sequencer::FCommonAnimationTrackEditor::HandleCreatePoseAsset(FGuid InObjectBinding)
```

AST · строки 1428–1437

```
1430 Объявляет — USkeleton* Skeleton = AcquireSkeletonFromObjectGuid(InObjectBinding, GetSequencer());
1431 Если (Skeleton)
1433   Объявляет — TArray<TSoftObjectPtr<UObject>> Skeletons;
1434   Вызывает Skeletons.Add(Skeleton)
1435   Вызывает AnimationEditorUtils::ExecuteNewAnimAsset<UPoseAssetFactory, UPoseAsset>(Skeletons, FString("_PoseAsset"), FAnimAssetCreated::CreateSP(this, &FCommonAnimationTrackEditor::CreatePoseAsset, InObjectBinding), false, false)
```

<a id="sym-1064214"></a>

## UE::Sequencer::FCommonAnimationTrackEditor::CanCreatePoseAsset

Source/Editor/MovieSceneTools/Private/TrackEditors/CommonAnimationTrackEditor.cpp, строка 1439 · function

```
bool UE::Sequencer::FCommonAnimationTrackEditor::CanCreatePoseAsset(FGuid InObjectBinding) const
```

AST · строки 1439–1452

```
1441 Объявляет — FClassViewerModule& ClassViewerModule = FModuleManager::LoadModuleChecked<FClassViewerModule>("ClassViewer");
1442 Объявляет — const TSharedPtr<IClassViewerFilter>& GlobalClassFilter = ClassViewerModule.GetGlobalClassViewerFilter();
1443 Объявляет — TSharedRef<FClassViewerFilterFuncs> ClassFilterFuncs = ClassViewerModule.CreateFilterFuncs();
1444 Объявляет — FClassViewerInitializationOptions ClassViewerOptions = {};
1446 Если (GlobalClassFilter.IsValid())
1448   Возвращает GlobalClassFilter->IsClassAllowed(ClassViewerOptions, UPoseAsset::StaticClass(), ClassFilterFuncs)
1451 Возвращает true
```

<a id="sym-1064215"></a>

## UE::Sequencer::FCommonAnimationTrackEditor::FCommonAnimationTrackEditor

Source/Editor/MovieSceneTools/Private/TrackEditors/CommonAnimationTrackEditor.cpp, строка 1454 · function

```
UE::Sequencer::FCommonAnimationTrackEditor::FCommonAnimationTrackEditor(TSharedRef<ISequencer> InSequencer)
```

AST · строки 1454–1461

```
1455 Инициализирует — : FMovieSceneTrackEditor( InSequencer )
1459 Записывает в AnimSeqExportOption значение NewObject<UAnimSeqExportOption>()
```

<a id="sym-1064216"></a>

## UE::Sequencer::FCommonAnimationTrackEditor::OnInitialize

Source/Editor/MovieSceneTools/Private/TrackEditors/CommonAnimationTrackEditor.cpp, строка 1463 · function

```
void UE::Sequencer::FCommonAnimationTrackEditor::OnInitialize()
```

AST · строки 1463–1489

```
1465 Записывает в SequencerSavedHandle значение GetSequencer()->OnPostSave().AddRaw(this, &FCommonAnimationTrackEditor::OnSequencerSaved)
1466 Записывает в SequencerChangedHandle значение GetSequencer()->OnMovieSceneDataChanged().AddRaw(this, &FCommonAnimationTrackEditor::OnSequencerDataChanged)
1468 Операция — ++FCommonAnimationTrackEditor::NumberActive
1470 Если (FCommonAnimationTrackEditor::NumberActive == 1)
1472   Вызывает IModularFeatures::Get().RegisterModularFeature( IMovieSceneLinkedAnimTrackProvider::GetModularFeatureName(), &GDefaultLinkedAnimTrackProvider)
1476 Если (ShouldActivateSkeletalAnimEditMode())
1480   Вызывает GLevelEditorModeTools().ActivateDefaultMode()
1482   Вызывает GLevelEditorModeTools().ActivateMode(FSkeletalAnimationTrackEditMode::ModeName)
1483   Объявляет — FSkeletalAnimationTrackEditMode* EditMode = static_cast<FSkeletalAnimationTrackEditMode*>(GLevelEditorModeTools().GetActiveMode(FSkeletalAnimationTrackEditMode::ModeName));
1484   Если (EditMode)
1486     Вызывает EditMode->SetSequencer(GetSequencer())
```

<a id="sym-1064217"></a>

## UE::Sequencer::FCommonAnimationTrackEditor::OnRelease

Source/Editor/MovieSceneTools/Private/TrackEditors/CommonAnimationTrackEditor.cpp, строка 1491 · function

```
void UE::Sequencer::FCommonAnimationTrackEditor::OnRelease()
```

AST · строки 1491–1515

```
1493 Операция — --FCommonAnimationTrackEditor::NumberActive
1495 Если (GetSequencer().IsValid())
1497   Если (SequencerSavedHandle.IsValid())
1499     Вызывает GetSequencer()->OnPostSave().Remove(SequencerSavedHandle)
1500     Вызывает SequencerSavedHandle.Reset()
1502   Если (SequencerChangedHandle.IsValid())
1504     Вызывает GetSequencer()->OnMovieSceneDataChanged().Remove(SequencerChangedHandle)
1505     Вызывает SequencerChangedHandle.Reset()
1508 Если (FCommonAnimationTrackEditor::NumberActive == 0)
1510   Вызывает IModularFeatures::Get().UnregisterModularFeature( IMovieSceneLinkedAnimTrackProvider::GetModularFeatureName(), &GDefaultLinkedAnimTrackProvider)
1513   Вызывает GLevelEditorModeTools().DeactivateMode(FSkeletalAnimationTrackEditMode::ModeName)
```

<a id="sym-1064218"></a>

## UE::Sequencer::FCommonAnimationTrackEditor::AddReferencedObjects

Source/Editor/MovieSceneTools/Private/TrackEditors/CommonAnimationTrackEditor.cpp, строка 1517 · function

```
void UE::Sequencer::FCommonAnimationTrackEditor::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 1517–1523

```
1519 Если (AnimSeqExportOption != nullptr)
1521   Вызывает Collector.AddReferencedObject(AnimSeqExportOption)
```

<a id="sym-1064219"></a>

## UE::Sequencer::FCommonAnimationTrackEditor::MakeSectionInterface

Source/Editor/MovieSceneTools/Private/TrackEditors/CommonAnimationTrackEditor.cpp, строка 1526 · function

```
TSharedRef<ISequencerSection> UE::Sequencer::FCommonAnimationTrackEditor::MakeSectionInterface(UMovieSceneSection & SectionObject,UMovieSceneTrack & Track,FGuid ObjectBinding)
```

AST · строки 1526–1531

```
1528 Вызывает check( SupportsType( SectionObject.GetOuter()->GetClass() ) )
1530 Возвращает MakeShareable( new FCommonAnimationSection(SectionObject, GetSequencer()) )
```

<a id="sym-1064220"></a>

## UE::Sequencer::FCommonAnimationTrackEditor::HandleAssetAdded

Source/Editor/MovieSceneTools/Private/TrackEditors/CommonAnimationTrackEditor.cpp, строка 1534 · function

```
bool UE::Sequencer::FCommonAnimationTrackEditor::HandleAssetAdded(UObject * Asset,const FGuid & TargetObjectGuid)
```

AST · строки 1534–1572

```
1540 Если (GetTrackClass() == UMovieSceneSkeletalAnimationTrack::StaticClass() && FModuleManager::Get().IsModuleLoaded("MovieSceneAnimMixerEditor"))
1543   Возвращает false
1546 Объявляет — TSharedPtr<ISequencer> SequencerPtr = GetSequencer();
1548 Если (Asset->IsA<UAnimSequenceBase>() && SequencerPtr.IsValid())
1550   Объявляет — UAnimSequenceBase* AnimSequence = Cast<UAnimSequenceBase>(Asset);
1552   Если (TargetObjectGuid.IsValid() && AnimSequence->CanBeUsedInComposition())
1554     Объявляет — USkeleton* Skeleton = AcquireSkeletonFromObjectGuid(TargetObjectGuid, GetSequencer());
1556     Если (Skeleton && Skeleton->IsCompatibleForEditor(AnimSequence->GetSkeleton()))
1558       Объявляет — UObject* Object = SequencerPtr->FindSpawnedObjectOrTemplate(TargetObjectGuid);
1560       Объявляет — UMovieSceneTrack* Track = nullptr;
1562       Объявляет — const FScopedTransaction Transaction(LOCTEXT("AddAnimation_Transaction", "Add Animation"));
1564       Объявляет — int32 RowIndex = INDEX_NONE;
1565       Вызывает AnimatablePropertyChanged(FOnKeyProperty::CreateRaw(this, &FCommonAnimationTrackEditor::AddKeyInternal, Object, AnimSequence, Track, RowIndex))
1567       Возвращает true
1571 Возвращает false
```

<a id="sym-1064221"></a>

## UE::Sequencer::FCommonAnimationTrackEditor::GetDisplayName

Source/Editor/MovieSceneTools/Private/TrackEditors/CommonAnimationTrackEditor.cpp, строка 1574 · function

```
FText UE::Sequencer::FCommonAnimationTrackEditor::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "CommonAnimationTrackEditor_DisplayName", "Skeletal Animation". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1574–1577

```
1576 Возвращает LOCTEXT("CommonAnimationTrackEditor_DisplayName", "Skeletal Animation")
```

<a id="sym-1064222"></a>

## UE::Sequencer::FCommonAnimationTrackEditor::BuildObjectBindingContextMenu

Source/Editor/MovieSceneTools/Private/TrackEditors/CommonAnimationTrackEditor.cpp, строка 1579 · function

```
void UE::Sequencer::FCommonAnimationTrackEditor::BuildObjectBindingContextMenu(FMenuBuilder & MenuBuilder,const TArray<FGuid> & ObjectBindings,const UClass * ObjectClass)
```

AST · строки 1579–1585

```
1581 Если (ObjectClass->IsChildOf(USkeletalMeshComponent::StaticClass()) || ObjectClass->IsChildOf(AActor::StaticClass()) || ObjectClass->IsChildOf(UChildActorComponent::StaticClass()))
1583   Вызывает ConstructObjectBindingTrackMenu(MenuBuilder, ObjectBindings)
```

<a id="sym-1064223"></a>

## UE::Sequencer::FCommonAnimationTrackEditor::SaveAnimSequenceLink

Source/Editor/MovieSceneTools/Private/TrackEditors/CommonAnimationTrackEditor.cpp, строка 1587 · function

```
void UE::Sequencer::FCommonAnimationTrackEditor::SaveAnimSequenceLink(FLevelSequenceAnimSequenceLinkItem & Item)
```

AST с фрагментами · строки 1587–1733

```
1589 Объявляет — TSharedPtr<ISequencer> SequencerPtr = GetSequencer();
1590 Если (!SequencerPtr.IsValid())
1592   Завершает вызов без значения
1594 Объявляет — UAnimSequence* AnimSequence = Item.ResolveAnimSequence();
1595 Если (AnimSequence == nullptr)
1597   Завершает вызов без значения
1599 Объявляет — ULevelSequence* LevelSequence = Cast<ULevelSequence>(SequencerPtr->GetFocusedMovieSceneSequence());
1600 Объявляет — UMovieSceneSequence* MovieSceneSequence = SequencerPtr->GetFocusedMovieSceneSequence();
1601 Объявляет — UMovieSceneSequence* RootMovieSceneSequence = SequencerPtr->GetRootMovieSceneSequence();
1602 Объявляет — FMovieSceneSequenceIDRef Template = SequencerPtr->GetFocusedTemplateID();
1603 Объявляет — FMovieSceneSequenceTransform RootToLocalTransform = SequencerPtr->GetFocusedMovieSceneSequenceTransformUnwarped();
1605 Если (IInterface_AssetUserData* AnimAssetUserData = Cast< IInterface_AssetUserData >(AnimSequence))
1607   Объявляет — UAnimSequenceLevelSequenceLink* AnimLevelLink = AnimAssetUserData->GetAssetUserData< UAnimSequenceLevelSequenceLink >();
1608   Если (!AnimLevelLink)
1610     Записывает в AnimLevelLink значение NewObject<UAnimSequenceLevelSequenceLink>(AnimSequence, NAME_None, RF_Public | RF_Transactional)
1611     Вызывает AnimAssetUserData->AddAssetUserData(AnimLevelLink)
1613   Вызывает AnimLevelLink->SetLevelSequence(LevelSequence)
1614   Записывает в AnimLevelLink->SkelTrackGuid значение Item.SkelTrackGuid
1616 Объявляет — USkeletalMeshComponent* SkelMeshComp = UE::Sequencer::FCommonAnimationTrackEditor::AcquireSkeletalMeshFromObjectGuid(Item.SkelTrackGuid, GetSequencer());
1617 Если (AnimSequence && SkelMeshComp && AnimSeqExportOption)
1619   Объявляет — const bool bSavedSetRetargetSourceAsset = AnimSeqExportOption->bSetRetargetSourceAsset;
1620   Объявляет — const bool bSavedExportMorphTargets = AnimSeqExportOption->bExportMorphTargets;
1621   Объявляет — const bool bSavedExportAttributeCurves = AnimSeqExportOption->bExportAttributeCurves;
1622   Объявляет — const bool bSavedExportMaterialCurves = AnimSeqExportOption->bExportMaterialCurves;
1623   Объявляет — const bool bSavedSkipCurvesWithZeroValue = AnimSeqExportOption->bSkipCurvesWithZeroValue;
1624   Объявляет — const bool bSavedExportTransforms = AnimSeqExportOption->bExportTransforms;
1625   Объявляет — const bool bSavedIncludeComponentTransform = AnimSeqExportOption->bRecordInWorldSpace;
1626   Объявляет — const bool bSavedEvaluateAllSkeletalMeshComponents = AnimSeqExportOption->bEvaluateAllSkeletalMeshComponents;
1627   Объявляет — const EAnimInterpolationType SavedInterpolationType = AnimSeqExportOption->Interpolation;
1628   Объявляет — const ERichCurveInterpMode SavedCurveInterpolationType = AnimSeqExportOption->CurveInterpolation;
1629   Объявляет — const TArray<FString> SavedIncludeAnimationNames = AnimSeqExportOption->IncludeAnimationNames;
1630   Объявляет — const TArray<FString> SavedExcludeAnimationNames = AnimSeqExportOption->ExcludeAnimationNames;
1631   Объявляет — const bool bSavedRemoveExcludedCurves = AnimSeqExportOption->bRemoveExcludedCurves;
1632   Объявляет — const FFrameNumber SavedWarmUpFrames = AnimSeqExportOption->WarmUpFrames;
1633   Объявляет — const FFrameNumber SavedDelayBeforeStart = AnimSeqExportOption->DelayBeforeStart;
1634   Объявляет — const bool bSavedUseCustomTimeRange = AnimSeqExportOption->bUseCustomTimeRange;
1635   Объявляет — const FFrameNumber SavedCustomStartFrame = AnimSeqExportOption->CustomStartFrame;
1636   Объявляет — const FFrameNumber SavedCustomEndFrame = AnimSeqExportOption->CustomEndFrame;
1637   Объявляет — const FFrameRate SavedCustomDisplayRate = AnimSeqExportOption->CustomDisplayRate;
1638   Объявляет — const bool bSavedUseCustomFrameRate = AnimSeqExportOption->bUseCustomFrameRate;
1639   Объявляет — const FFrameRate SavedCustomFrameRate = AnimSeqExportOption->CustomFrameRate;
1642   Если (Item.bSetRetargetSourceAsset)
1644     Если (AnimSequence->GetRetargetSourceAsset().IsNull() == true)
1646       Записывает в AnimSeqExportOption->bSetRetargetSourceAsset значение false
1648     Иначе
1650       Записывает в AnimSeqExportOption->bSetRetargetSourceAsset значение true
1653   Иначе
1655     Записывает в AnimSeqExportOption->bSetRetargetSourceAsset значение false
1657   Записывает в AnimSeqExportOption->bExportMorphTargets значение Item.bExportMorphTargets
1658   Записывает в AnimSeqExportOption->bExportAttributeCurves значение Item.bExportAttributeCurves
1659   Записывает в AnimSeqExportOption->bExportMaterialCurves значение Item.bExportMaterialCurves
1660   Записывает в AnimSeqExportOption->bSkipCurvesWithZeroValue значение Item.bSkipCurvesWithZeroValue
1662   Записывает в AnimSeqExportOption->bExportTransforms значение Item.bExportTransforms
1663   Записывает в AnimSeqExportOption->bRecordInWorldSpace значение Item.bRecordInWorldSpace
1664   Записывает в AnimSeqExportOption->bEvaluateAllSkeletalMeshComponents значение Item.bEvaluateAllSkeletalMeshComponents
1665   Записывает в AnimSeqExportOption->Interpolation значение Item.Interpolation
1666   Записывает в AnimSeqExportOption->CurveInterpolation значение Item.CurveInterpolation
1668   Записывает в AnimSeqExportOption->IncludeAnimationNames значение Item.IncludeAnimationNames
1669   Записывает в AnimSeqExportOption->ExcludeAnimationNames значение Item.ExcludeAnimationNames
1670   Записывает в AnimSeqExportOption->bRemoveExcludedCurves значение Item.bRemoveExcludedCurves
1671   Записывает в AnimSeqExportOption->WarmUpFrames значение Item.WarmUpFrames
1672   Записывает в AnimSeqExportOption->DelayBeforeStart значение Item.DelayBeforeStart
1673   Записывает в AnimSeqExportOption->bUseCustomTimeRange значение Item.bUseCustomTimeRange
1674   Записывает в AnimSeqExportOption->CustomStartFrame значение Item.CustomStartFrame
1675   Записывает в AnimSeqExportOption->CustomEndFrame значение Item.CustomEndFrame
1676   Записывает в AnimSeqExportOption->CustomDisplayRate значение Item.CustomDisplayRate
1677   Записывает в AnimSeqExportOption->bUseCustomFrameRate значение Item.bUseCustomFrameRate
1678   Записывает в AnimSeqExportOption->CustomFrameRate значение Item.CustomFrameRate
1680   Объявляет — TGuardValue<bool> TransactionOptionGuard(AnimSeqExportOption->bTransactRecording, false);
1681   Объявляет — FAnimExportSequenceParameters AESP;
1682   Записывает в AESP.Player значение SequencerPtr.Get()
1683   Записывает в AESP.RootToLocalTransform значение RootToLocalTransform
1684   Записывает в AESP.MovieSceneSequence значение MovieSceneSequence
1685   Записывает в AESP.RootMovieSceneSequence значение RootMovieSceneSequence
1686   Записывает в AESP.bForceUseOfMovieScenePlaybackRange значение SequencerPtr.Get()->GetSequencerSettings()->ShouldEvaluateSubSequencesInIsolation()
1688   Вызывает SequencerPtr->ForceEvaluate()
1693   Объявляет — TArray<IMovieSceneAnimSequenceBakeScope*> BakeScopes = IModularFeatures::Get().GetModularFeatureImplementations<IMovieSceneAnimSequenceBakeScope>( IMovieSceneAnimSequenceBakeScope::GetModularFeatureName());
1696   Перебор — for (IMovieSceneAnimSequenceBakeScope* Scope : BakeScopes)
1696     Если (Scope)
1696       Вызывает Scope->BeginBakeScope()
1697   Операция — ON_SCOPE_EXIT { for (IMovieSceneAnimSequenceBakeScope* Scope : BakeScopes) { if (Scope) { Scope->EndBakeScope(); } } }
1699   Объявляет — bool bResult = MovieSceneToolHelpers::ExportToAnimSequence(AnimSequence, AnimSeqExportOption, AESP, SkelMeshComp);
1701   Записывает в AnimSeqExportOption->bSetRetargetSourceAsset значение bSavedSetRetargetSourceAsset
1702   Записывает в AnimSeqExportOption->bExportMorphTargets значение bSavedExportMorphTargets
1703   Записывает в AnimSeqExportOption->bExportAttributeCurves значение bSavedExportAttributeCurves
1704   Записывает в AnimSeqExportOption->bExportMaterialCurves значение bSavedExportMaterialCurves
1705   Записывает в AnimSeqExportOption->bSkipCurvesWithZeroValue значение bSavedSkipCurvesWithZeroValue
1706   Записывает в AnimSeqExportOption->bExportTransforms значение bSavedExportTransforms
1707   Записывает в AnimSeqExportOption->bRecordInWorldSpace значение bSavedIncludeComponentTransform
1708   Записывает в AnimSeqExportOption->bEvaluateAllSkeletalMeshComponents значение bSavedEvaluateAllSkeletalMeshComponents
1709   Записывает в AnimSeqExportOption->Interpolation значение SavedInterpolationType
1710   Записывает в AnimSeqExportOption->CurveInterpolation значение SavedCurveInterpolationType
1712   Записывает в AnimSeqExportOption->IncludeAnimationNames значение SavedIncludeAnimationNames
1713   Записывает в AnimSeqExportOption->ExcludeAnimationNames значение SavedExcludeAnimationNames
1714   Записывает в AnimSeqExportOption->bRemoveExcludedCurves значение bSavedRemoveExcludedCurves
1715   Записывает в AnimSeqExportOption->WarmUpFrames значение SavedWarmUpFrames
1716   Записывает в AnimSeqExportOption->DelayBeforeStart значение SavedDelayBeforeStart
1717   Записывает в AnimSeqExportOption->bUseCustomTimeRange значение bSavedUseCustomTimeRange
1718   Записывает в AnimSeqExportOption->CustomStartFrame значение SavedCustomStartFrame
1719   Записывает в AnimSeqExportOption->CustomEndFrame значение SavedCustomEndFrame
1720   Записывает в AnimSeqExportOption->CustomDisplayRate значение SavedCustomDisplayRate
1721   Записывает в AnimSeqExportOption->bUseCustomFrameRate значение bSavedUseCustomFrameRate
1722   Записывает в AnimSeqExportOption->CustomFrameRate значение SavedCustomFrameRate
1724   Объявляет — UPackage* const Package = AnimSequence->GetOutermost();
1725   Объявляет — FString const PackageName = Package->GetName();
1726   Объявляет — FString const PackageFileName = FPackageName::LongPackageNameToFilename(PackageName, FPackageName::GetAssetPackageExtension());
1728   Объявляет — FSavePackageArgs SaveArgs;
1729   Записывает в SaveArgs.TopLevelFlags значение RF_Standalone
1730   Записывает в SaveArgs.SaveFlags значение SAVE_NoError
1731   Вызывает UPackage::SavePackage(Package, NULL, *PackageFileName, SaveArgs)
```

<a id="sym-1064224"></a>

## UE::Sequencer::FCommonAnimationTrackEditor::UpdateLinkedAnimSectionRange

Source/Editor/MovieSceneTools/Private/TrackEditors/CommonAnimationTrackEditor.cpp, строка 1735 · function

```
void UE::Sequencer::FCommonAnimationTrackEditor::UpdateLinkedAnimSectionRange(const TWeakPtr<ISequencer> & InSequencer,FGuid BindingID)
```

AST · строки 1735–1741

```
1737 Если (IMovieSceneLinkedAnimTrackProvider* Provider = FindProviderForBinding(InSequencer, BindingID))
1739   Вызывает Provider->UpdateLinkedAnimSectionRange(InSequencer, BindingID)
```

<a id="sym-1064225"></a>

## UE::Sequencer::FCommonAnimationTrackEditor::OnSequencerSaved

Source/Editor/MovieSceneTools/Private/TrackEditors/CommonAnimationTrackEditor.cpp, строка 1745 · function

```
void UE::Sequencer::FCommonAnimationTrackEditor::OnSequencerSaved(ISequencer &)
```

AST · строки 1745–1869

```
1748 Объявляет — TSharedPtr<ISequencer> SequencerPtr = GetSequencer();
1749 Если (!SequencerPtr.IsValid())
1751   Завершает вызов без значения
1753 Если (CVarUseOldSaveLinkedAnims->GetBool())
1756   Объявляет — ULevelSequence* LevelSequence = Cast<ULevelSequence>(SequencerPtr->GetFocusedMovieSceneSequence());
1757   Если (LevelSequence && LevelSequence->GetClass()->ImplementsInterface(UInterface_AssetUserData::StaticClass()))
1759     Если (IInterface_AssetUserData* AssetUserDataInterface = Cast< IInterface_AssetUserData >(LevelSequence))
1761       Объявляет — ULevelSequenceAnimSequenceLink* LevelAnimLink = AssetUserDataInterface->GetAssetUserData< ULevelSequenceAnimSequenceLink >();
1762       Если (LevelAnimLink && LevelAnimLink->AnimSequenceLinks.Num() > 0)
1767         Объявляет — UE::Sequencer::FSequencerBakingSetupRestore RestoreBaking(SequencerPtr);
1768         Цикл — for (int32 Index = LevelAnimLink->AnimSequenceLinks.Num() - 1; Index >= 0; --Index)
1770           Объявляет — FLevelSequenceAnimSequenceLinkItem& Item = LevelAnimLink->AnimSequenceLinks[Index];
1771           Объявляет — UAnimSequence* AnimSequence = Item.ResolveAnimSequence();
1772           Если (AnimSequence == nullptr)
1774             Вызывает LevelAnimLink->AnimSequenceLinks.RemoveAt(Index)
1775             Переходит к следующей итерации — continue;
1777           Вызывает SaveAnimSequenceLink(Item)
1782         Вызывает SequencerPtr->ForceEvaluate()
1787 Иначе
1790   Объявляет — ULevelSequence* LevelSequence = Cast<ULevelSequence>(SequencerPtr->GetFocusedMovieSceneSequence());
1791   Если (LevelSequence && LevelSequence->GetClass()->ImplementsInterface(UInterface_AssetUserData::StaticClass()))
1793     Объявляет — USequencerBakeSubsystem* SequencerBakeSubsystem = GEditor->GetEditorSubsystem<USequencerBakeSubsystem>();
1794     Объявляет — TSharedPtr<UE::Sequencer::FSequencerBaker> SequencerBaker = SequencerBakeSubsystem ? SequencerBakeSubsystem->GetSequencerBaker(SequencerPtr) : nullptr;
1796     Объявляет — TArray<TPair<UAnimSequence*, FGuid>> TempsToSave;
1797     Объявляет — UE::Sequencer::FSequencerBakingSetupRestore RestoreBaking(SequencerPtr);
1799     Если (IInterface_AssetUserData* AssetUserDataInterface = Cast< IInterface_AssetUserData >(LevelSequence))
1801       Объявляет — ULevelSequenceAnimSequenceLink* LevelAnimLink = AssetUserDataInterface->GetAssetUserData< ULevelSequenceAnimSequenceLink >();
1802       Если (LevelAnimLink && LevelAnimLink->AnimSequenceLinks.Num() > 0)
1804         Цикл — for (int32 Index = LevelAnimLink->AnimSequenceLinks.Num() - 1; Index >= 0; --Index)
1806           Объявляет — FLevelSequenceAnimSequenceLinkItem& Item = LevelAnimLink->AnimSequenceLinks[Index];
1807           Объявляет — UAnimSequence* AnimSequence = Item.ResolveAnimSequence();
1808           Если (AnimSequence == nullptr)
1810             Вызывает LevelAnimLink->AnimSequenceLinks.RemoveAt(Index)
1811             Переходит к следующей итерации — continue;
1813           Если (Item.bAutoBake && SequencerBaker.IsValid())
1815             Если (SequencerBaker->FindRecorder(Item.SkelTrackGuid, AnimSequence) == nullptr)
1817               Объявляет — TPair<UAnimSequence*, FGuid> Pair;
1818               Записывает в Pair.Key значение AnimSequence
1819               Записывает в Pair.Value значение Item.SkelTrackGuid
1820               Вызывает TempsToSave.Add(Pair)
1823           Иначе
1828             Вызывает SaveAnimSequenceLink(Item)
1831         Если (SequencerBaker)
1834           Вызывает SequencerBaker->AddAllRecordersToBake()
1835           Вызывает SequencerBaker->BakeFullRange()
1838           Перебор — for (TPair<UAnimSequence*, FGuid>& Pair : TempsToSave)
1840             Объявляет — UAnimSequence* AnimSequence = Pair.Key;
1842             Если (IInterface_AssetUserData* AnimAssetUserData = Cast< IInterface_AssetUserData >(AnimSequence))
1844               Объявляет — UAnimSequenceLevelSequenceLink* AnimLevelLink = AnimAssetUserData->GetAssetUserData< UAnimSequenceLevelSequenceLink >();
1845               Если (!AnimLevelLink)
1847                 Записывает в AnimLevelLink значение NewObject<UAnimSequenceLevelSequenceLink>(AnimSequence, NAME_None, RF_Public | RF_Transactional)
1848                 Вызывает AnimAssetUserData->AddAssetUserData(AnimLevelLink)
1850               Вызывает AnimLevelLink->SetLevelSequence(LevelSequence)
1851               Записывает в AnimLevelLink->SkelTrackGuid значение Pair.Value
1855             Объявляет — UPackage* const Package = AnimSequence->GetOutermost();
1856             Объявляет — FString const PackageName = Package->GetName();
1857             Объявляет — FString const PackageFileName = FPackageName::LongPackageNameToFilename(PackageName, FPackageName::GetAssetPackageExtension());
1859             Объявляет — FSavePackageArgs SaveArgs;
1860             Записывает в SaveArgs.TopLevelFlags значение RF_Standalone
1861             Записывает в SaveArgs.SaveFlags значение SAVE_NoError
1862             Вызывает UPackage::SavePackage(Package, NULL, *PackageFileName, SaveArgs)
```

<a id="sym-1064226"></a>

## UE::Sequencer::FCommonAnimationTrackEditor::OnSequencerDataChanged

Source/Editor/MovieSceneTools/Private/TrackEditors/CommonAnimationTrackEditor.cpp, строка 1872 · function

```
void UE::Sequencer::FCommonAnimationTrackEditor::OnSequencerDataChanged(EMovieSceneDataChangeType DataChangeType)
```

AST · строки 1872–1906

```
1875 Если (DataChangeType == EMovieSceneDataChangeType::RefreshTree || DataChangeType == EMovieSceneDataChangeType::ActiveMovieSceneChanged || DataChangeType == EMovieSceneDataChangeType::RefreshAllImmediately)
1879   Завершает вызов без значения
1881 Объявляет — TSharedPtr<ISequencer> SequencerPtr = GetSequencer();
1882 Если (!SequencerPtr.IsValid())
1884   Завершает вызов без значения
1886 Объявляет — ULevelSequence* LevelSequence = Cast<ULevelSequence>(SequencerPtr->GetFocusedMovieSceneSequence());
1887 Если (LevelSequence && LevelSequence->GetClass()->ImplementsInterface(UInterface_AssetUserData::StaticClass()))
1889   Если (IInterface_AssetUserData* AssetUserDataInterface = Cast< IInterface_AssetUserData >(LevelSequence))
1891     Объявляет — ULevelSequenceAnimSequenceLink* LevelAnimLink = AssetUserDataInterface->GetAssetUserData< ULevelSequenceAnimSequenceLink >();
1892     Если (LevelAnimLink)
1894       Цикл — for (int32 Index = LevelAnimLink->AnimSequenceLinks.Num() - 1; Index >= 0; --Index)
1896         Объявляет — FLevelSequenceAnimSequenceLinkItem& Item = LevelAnimLink->AnimSequenceLinks[Index];
1897         Объявляет — UAnimSequence* AnimSequence = Item.ResolveAnimSequence();
1898         Если (AnimSequence)
1900           Вызывает AnimSequence->Modify()
```

<a id="sym-1064227"></a>

## UE::Sequencer::FCommonAnimationTrackEditor::CreateAnimationSequence

Source/Editor/MovieSceneTools/Private/TrackEditors/CommonAnimationTrackEditor.cpp, строка 1908 · function

```
bool UE::Sequencer::FCommonAnimationTrackEditor::CreateAnimationSequence(const TArray<UObject * > NewAssets,USkeletalMeshComponent * SkelMeshComp,FGuid Binding,bool bCreateSoftLink)
```

AST с фрагментами · строки 1908–2145

```
1910 Объявляет — bool bResult = false;
1911 Если (NewAssets.Num() > 0)
1913   Объявляет — UAnimSequence* AnimSequence = Cast<UAnimSequence>(NewAssets[0]);
1914   Если (AnimSequence && GetSequencer().IsValid())
1916     Объявляет — UObject* NewAsset = NewAssets[0];
1917     Объявляет — TSharedPtr<SWindow> ParentWindow;
1918     Если (FModuleManager::Get().IsModuleLoaded("MainFrame"))
1920       Объявляет — IMainFrameModule& MainFrame = FModuleManager::LoadModuleChecked<IMainFrameModule>("MainFrame");
1921       Записывает в ParentWindow значение MainFrame.GetParentWindow()
1924     Объявляет — TSharedRef<SWindow> Window = SNew(SWindow) .Title(NSLOCTEXT("UnrealEd", "AnimSeqOpionsTitle", "Animation Sequence Options")) .SizingRule(ESizingRule::UserSized) .AutoCenter(EAutoCenter::PrimaryWorkArea) .ClientSize(FVector2D(500, 445));
1930     Объявляет — TSharedPtr<SAnimSequenceOptionsWindow> OptionWindow;
1931     Вызывает Window->SetContent ( SAssignNew(OptionWindow, SAnimSequenceOptionsWindow) .ExportOptions(AnimSeqExportOption) .WidgetWindow(Window) .FullPath(FText::FromString(NewAssets[0]->GetName())) )
1939     Вызывает FSlateApplication::Get().AddModalWindow(Window, ParentWindow, false)
1941     Если (OptionWindow->ShouldExport())
1943       Объявляет — TSharedPtr<ISequencer> ParentSequencer = GetSequencer();
1944       Объявляет — UMovieSceneSequence* MovieSceneSequence = ParentSequencer->GetFocusedMovieSceneSequence();
1945       Объявляет — UMovieSceneSequence* RootMovieSceneSequence = ParentSequencer->GetRootMovieSceneSequence();
1946       Объявляет — FMovieSceneSequenceTransform RootToLocalTransform = ParentSequencer->GetFocusedMovieSceneSequenceTransformUnwarped();
1949       Объявляет — UE::Sequencer::FSequencerBakingSetupRestore RestoreBaking(ParentSequencer);
1951       Записывает в SkelMeshComp значение UE::Sequencer::FCommonAnimationTrackEditor::AcquireSkeletalMeshFromObjectGuid(Binding,ParentSequencer)
1953       Объявляет — FAnimExportSequenceParameters AESP;
1954       Записывает в AESP.Player значение ParentSequencer.Get()
1955       Записывает в AESP.RootToLocalTransform значение RootToLocalTransform
1956       Записывает в AESP.MovieSceneSequence значение MovieSceneSequence
1957       Записывает в AESP.RootMovieSceneSequence значение RootMovieSceneSequence
1958       Записывает в AESP.bForceUseOfMovieScenePlaybackRange значение ParentSequencer->GetSequencerSettings()->ShouldEvaluateSubSequencesInIsolation()
1959       Записывает в AnimSeqExportOption->CustomDisplayRate значение ParentSequencer->GetFocusedDisplayRate()
1962       Объявляет — TArray<IMovieSceneAnimSequenceBakeScope*> BakeScopes = IModularFeatures::Get().GetModularFeatureImplementations<IMovieSceneAnimSequenceBakeScope>( IMovieSceneAnimSequenceBakeScope::GetModularFeatureName());
1965       Перебор — for (IMovieSceneAnimSequenceBakeScope* Scope : BakeScopes)
1965         Если (Scope)
1965           Вызывает Scope->BeginBakeScope()
1966       Операция — ON_SCOPE_EXIT { for (IMovieSceneAnimSequenceBakeScope* Scope : BakeScopes) { if (Scope) { Scope->EndBakeScope(); } } }
1968       Записывает в bResult значение MovieSceneToolHelpers::ExportToAnimSequence(AnimSequence, AnimSeqExportOption, AESP, SkelMeshComp)
1971       Вызывает ParentSequencer->ForceEvaluate()
1975   Если (bResult && bCreateSoftLink)
1977     Объявляет — FScopedTransaction Transaction(LOCTEXT("SaveLinkedAnimation_Transaction", "Save Link Animation"));
1978     Объявляет — TSharedPtr<ISequencer> SequencerPtr = GetSequencer();
1979     Объявляет — ULevelSequence* LevelSequence = Cast<ULevelSequence>(SequencerPtr->GetFocusedMovieSceneSequence());
1980     Если (LevelSequence && LevelSequence->GetClass()->ImplementsInterface(UInterface_AssetUserData::StaticClass()) && AnimSequence->GetClass()->ImplementsInterface(UInterface_AssetUserData::StaticClass()))
1983       Вызывает LevelSequence->Modify()
1984       Если (IInterface_AssetUserData* AnimAssetUserData = Cast< IInterface_AssetUserData >(AnimSequence))
1986         Объявляет — UAnimSequenceLevelSequenceLink* AnimLevelLink = AnimAssetUserData->GetAssetUserData< UAnimSequenceLevelSequenceLink >();
1987         Если (!AnimLevelLink)
1989           Записывает в AnimLevelLink значение NewObject<UAnimSequenceLevelSequenceLink>(AnimSequence, NAME_None, RF_Public | RF_Transactional)
1990           Вызывает AnimAssetUserData->AddAssetUserData(AnimLevelLink)
1993         Вызывает AnimLevelLink->SetLevelSequence(LevelSequence)
1994         Записывает в AnimLevelLink->SkelTrackGuid значение Binding
1996       Если (IInterface_AssetUserData* AssetUserDataInterface = Cast< IInterface_AssetUserData >(LevelSequence))
1998         Объявляет — bool bAddItem = true;
1999         Объявляет — ULevelSequenceAnimSequenceLink* LevelAnimLink = AssetUserDataInterface->GetAssetUserData< ULevelSequenceAnimSequenceLink >();
2000         Если (LevelAnimLink)
2002           Перебор — for (FLevelSequenceAnimSequenceLinkItem& LevelAnimLinkItem : LevelAnimLink->AnimSequenceLinks)
2004             Если (LevelAnimLinkItem.IsEqual(Binding, AnimSeqExportOption->bUseCustomTimeRange, AnimSeqExportOption->CustomStartFrame, AnimSeqExportOption->CustomEndFrame, AnimSeqExportOption->CustomDisplayRate, AnimSeqExportOption->bUseCustomFrameRate, AnimSeqExportOption->CustomFrameRate ))
2009               Записывает в bAddItem значение false
2010               Объявляет — UAnimSequence* OtherAnimSequence = LevelAnimLinkItem.ResolveAnimSequence();
2012               Если (OtherAnimSequence != AnimSequence)
2014                 Если (IInterface_AssetUserData* OtherAnimAssetUserData = Cast< IInterface_AssetUserData >(OtherAnimSequence))
2016                   Объявляет — UAnimSequenceLevelSequenceLink* OtherAnimLevelLink = OtherAnimAssetUserData->GetAssetUserData< UAnimSequenceLevelSequenceLink >();
2017                   Если (OtherAnimLevelLink)
2019                     Вызывает OtherAnimAssetUserData->RemoveUserDataOfClass(UAnimSequenceLevelSequenceLink::StaticClass())
2023               Записывает в LevelAnimLinkItem.PathToAnimSequence значение FSoftObjectPath(AnimSequence)
2024               Записывает в LevelAnimLinkItem.bSetRetargetSourceAsset значение AnimSeqExportOption->bSetRetargetSourceAsset
2025               Записывает в LevelAnimLinkItem.bExportMorphTargets значение AnimSeqExportOption->bExportMorphTargets
2026               Записывает в LevelAnimLinkItem.bExportAttributeCurves значение AnimSeqExportOption->bExportAttributeCurves
2027               Записывает в LevelAnimLinkItem.bExportMaterialCurves значение AnimSeqExportOption->bExportMaterialCurves
2028               Записывает в LevelAnimLinkItem.bSkipCurvesWithZeroValue значение AnimSeqExportOption->bSkipCurvesWithZeroValue
2029               Записывает в LevelAnimLinkItem.bExportTransforms значение AnimSeqExportOption->bExportTransforms
2030               Записывает в LevelAnimLinkItem.bRecordInWorldSpace значение AnimSeqExportOption->bRecordInWorldSpace
2031               Записывает в LevelAnimLinkItem.bEvaluateAllSkeletalMeshComponents значение AnimSeqExportOption->bEvaluateAllSkeletalMeshComponents
2032               Записывает в LevelAnimLinkItem.Interpolation значение AnimSeqExportOption->Interpolation
2033               Записывает в LevelAnimLinkItem.CurveInterpolation значение AnimSeqExportOption->CurveInterpolation
2034               Записывает в LevelAnimLinkItem.IncludeAnimationNames значение AnimSeqExportOption->IncludeAnimationNames
2035               Записывает в LevelAnimLinkItem.ExcludeAnimationNames значение AnimSeqExportOption->ExcludeAnimationNames
2036               Записывает в LevelAnimLinkItem.bRemoveExcludedCurves значение AnimSeqExportOption->bRemoveExcludedCurves
2037               Записывает в LevelAnimLinkItem.WarmUpFrames значение AnimSeqExportOption->WarmUpFrames
2038               Записывает в LevelAnimLinkItem.DelayBeforeStart значение AnimSeqExportOption->DelayBeforeStart
2039               Записывает в LevelAnimLinkItem.bUseCustomTimeRange значение AnimSeqExportOption->bUseCustomTimeRange
2040               Записывает в LevelAnimLinkItem.CustomStartFrame значение AnimSeqExportOption->CustomStartFrame
2041               Записывает в LevelAnimLinkItem.CustomEndFrame значение AnimSeqExportOption->CustomEndFrame
2042               Записывает в LevelAnimLinkItem.CustomDisplayRate значение AnimSeqExportOption->CustomDisplayRate
2043               Записывает в LevelAnimLinkItem.bUseCustomFrameRate значение AnimSeqExportOption->bUseCustomFrameRate
2044               Записывает в LevelAnimLinkItem.CustomFrameRate значение AnimSeqExportOption->CustomFrameRate
2045               Выходит из ближайшего цикла или switch — break;
2049         Иначе
2051           Записывает в LevelAnimLink значение NewObject<ULevelSequenceAnimSequenceLink>(LevelSequence, NAME_None, RF_Public | RF_Transactional)
2054         Если (bAddItem == true)
2056           Объявляет — FLevelSequenceAnimSequenceLinkItem LevelAnimLinkItem;
2057           Записывает в LevelAnimLinkItem.SkelTrackGuid значение Binding
2058           Записывает в LevelAnimLinkItem.PathToAnimSequence значение FSoftObjectPath(AnimSequence)
2059           Записывает в LevelAnimLinkItem.bSetRetargetSourceAsset значение AnimSeqExportOption->bSetRetargetSourceAsset
2060           Записывает в LevelAnimLinkItem.bExportMorphTargets значение AnimSeqExportOption->bExportMorphTargets
2061           Записывает в LevelAnimLinkItem.bExportAttributeCurves значение AnimSeqExportOption->bExportAttributeCurves
2062           Записывает в LevelAnimLinkItem.bExportMaterialCurves значение AnimSeqExportOption->bExportMaterialCurves
2063           Записывает в LevelAnimLinkItem.bSkipCurvesWithZeroValue значение AnimSeqExportOption->bSkipCurvesWithZeroValue
2064           Записывает в LevelAnimLinkItem.bExportTransforms значение AnimSeqExportOption->bExportTransforms
2065           Записывает в LevelAnimLinkItem.bRecordInWorldSpace значение AnimSeqExportOption->bRecordInWorldSpace
2066           Записывает в LevelAnimLinkItem.bEvaluateAllSkeletalMeshComponents значение AnimSeqExportOption->bEvaluateAllSkeletalMeshComponents
2067           Записывает в LevelAnimLinkItem.Interpolation значение AnimSeqExportOption->Interpolation
2068           Записывает в LevelAnimLinkItem.CurveInterpolation значение AnimSeqExportOption->CurveInterpolation
2069           Записывает в LevelAnimLinkItem.IncludeAnimationNames значение AnimSeqExportOption->IncludeAnimationNames
2070           Записывает в LevelAnimLinkItem.ExcludeAnimationNames значение AnimSeqExportOption->ExcludeAnimationNames
2071           Записывает в LevelAnimLinkItem.bRemoveExcludedCurves значение AnimSeqExportOption->bRemoveExcludedCurves
2072           Записывает в LevelAnimLinkItem.WarmUpFrames значение AnimSeqExportOption->WarmUpFrames
2073           Записывает в LevelAnimLinkItem.DelayBeforeStart значение AnimSeqExportOption->DelayBeforeStart
2074           Записывает в LevelAnimLinkItem.bUseCustomTimeRange значение AnimSeqExportOption->bUseCustomTimeRange
2075           Записывает в LevelAnimLinkItem.CustomStartFrame значение AnimSeqExportOption->CustomStartFrame
2076           Записывает в LevelAnimLinkItem.CustomEndFrame значение AnimSeqExportOption->CustomEndFrame
2077           Записывает в LevelAnimLinkItem.CustomDisplayRate значение AnimSeqExportOption->CustomDisplayRate
2078           Записывает в LevelAnimLinkItem.bUseCustomFrameRate значение AnimSeqExportOption->bUseCustomFrameRate
2079           Записывает в LevelAnimLinkItem.CustomFrameRate значение AnimSeqExportOption->CustomFrameRate
2081           Вызывает LevelAnimLink->AnimSequenceLinks.Add(LevelAnimLinkItem)
2082           Вызывает AssetUserDataInterface->AddAssetUserData(LevelAnimLink)
2108   Если (bResult)
2110     Объявляет — FText NotificationText;
2111     Если (NewAssets.Num() == 1)
2113       Записывает в NotificationText значение FText::Format(LOCTEXT("NumAnimSequenceAssetsCreated", "{0} Anim Sequence  assets created."), NewAssets.Num())
2115     Иначе
2117       Записывает в NotificationText значение FText::Format(LOCTEXT("AnimSequenceAssetsCreated", "Anim Sequence asset created: '{0}'."), FText::FromString(NewAssets[0]->GetName()))
2120     Объявляет — FNotificationInfo Info(NotificationText);
2121     Записывает в Info.ExpireDuration значение 8.0f
2122     Записывает в Info.bUseLargeFont значение false
2123     Записывает в Info.Hyperlink значение FSimpleDelegate::CreateLambda([NewAssets]() { GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAssets(NewAssets); })
2127     Записывает в Info.HyperlinkText значение FText::Format(LOCTEXT("OpenNewPoseAssetHyperlink", "Open {0}"), FText::FromString(NewAssets[0]->GetName()))
2129     Объявляет — TSharedPtr<SNotificationItem> Notification = FSlateNotificationManager::Get().AddNotification(Info);
2130     Если (Notification.IsValid())
2132       Вызывает Notification->SetCompletionState(SNotificationItem::CS_Success)
2134     Если (const TSharedPtr<ISequencer> ParentSequencer = GetSequencer())
2136       Вызывает ParentSequencer->RequestEvaluate()
2139   Иначе
2141     Вызывает FMessageDialog::Open(EAppMsgType::Ok, LOCTEXT("FailedToCreateAsset", "Failed to create asset"))
2144 Возвращает bResult
```

<a id="sym-1064228"></a>

## UE::Sequencer::FCommonAnimationTrackEditor::CreateAnimationSequence::__anon59a154271e02

Source/Editor/MovieSceneTools/Private/TrackEditors/CommonAnimationTrackEditor.cpp, строка 2124 · function

```
UE::Sequencer::FCommonAnimationTrackEditor::CreateAnimationSequence::__anon59a154271e02()
```

Лямбда AST · строки 2124–2126

```
2123 Захват лямбды — [NewAssets]
2125 Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAssets(NewAssets)
```

<a id="sym-1064229"></a>

## UE::Sequencer::FCommonAnimationTrackEditor::HandleCreateAnimationSequence

Source/Editor/MovieSceneTools/Private/TrackEditors/CommonAnimationTrackEditor.cpp, строка 2147 · function

```
void UE::Sequencer::FCommonAnimationTrackEditor::HandleCreateAnimationSequence(USkeletalMeshComponent * SkelMeshComp,USkeleton * Skeleton,FGuid Binding,bool bCreateSoftLink)
```

AST · строки 2147–2165

```
2149 Если (SkelMeshComp)
2151   Объявляет — TArray<TSoftObjectPtr<UObject>> Skels;
2152   Если (SkelMeshComp->GetSkeletalMeshAsset())
2154     Вызывает Skels.Add(SkelMeshComp->GetSkeletalMeshAsset())
2156   Иначе
2158     Вызывает Skels.Add(Skeleton)
2161   Объявляет — const bool bDoNotShowNameDialog = false;
2162   Объявляет — const bool bAllowReplaceExisting = true;
2163   Вызывает AnimationEditorUtils::ExecuteNewAnimAsset<UAnimSequenceFactory, UAnimSequence>(Skels, FString("_Sequence"), FAnimAssetCreated::CreateSP(this, &FCommonAnimationTrackEditor::CreateAnimationSequence, SkelMeshComp, Binding, bCreateSoftLink), bDoNotShowNameDialog, bAllowReplaceExisting)
```

<a id="sym-1064230"></a>

## UE::Sequencer::FCommonAnimationTrackEditor::OpenLinkedAnimSequence

Source/Editor/MovieSceneTools/Private/TrackEditors/CommonAnimationTrackEditor.cpp, строка 2167 · function

```
void UE::Sequencer::FCommonAnimationTrackEditor::OpenLinkedAnimSequence(FGuid Binding)
```

AST · строки 2167–2197

```
2169 Объявляет — TSharedPtr<ISequencer> SequencerPtr = GetSequencer();
2170 Если (!SequencerPtr.IsValid())
2172   Завершает вызов без значения
2174 Объявляет — ULevelSequence* LevelSequence = Cast<ULevelSequence>(SequencerPtr->GetFocusedMovieSceneSequence());
2175 Если (LevelSequence && LevelSequence->GetClass()->ImplementsInterface(UInterface_AssetUserData::StaticClass()))
2177   Если (IInterface_AssetUserData* AssetUserDataInterface = Cast< IInterface_AssetUserData >(LevelSequence))
2179     Объявляет — ULevelSequenceAnimSequenceLink* LevelAnimLink = AssetUserDataInterface->GetAssetUserData< ULevelSequenceAnimSequenceLink >();
2180     Если (LevelAnimLink)
2183       Перебор — for (FLevelSequenceAnimSequenceLinkItem& Item : LevelAnimLink->AnimSequenceLinks)
2185         Если (Item.SkelTrackGuid == Binding)
2187           Объявляет — UAnimSequence* AnimSequence = Item.ResolveAnimSequence();
2188           Если (AnimSequence)
2190             Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(AnimSequence)
```

<a id="sym-1064231"></a>

## UE::Sequencer::FCommonAnimationTrackEditor::FindProviderForBinding

Source/Editor/MovieSceneTools/Private/TrackEditors/CommonAnimationTrackEditor.cpp, строка 2199 · function

```
IMovieSceneLinkedAnimTrackProvider * UE::Sequencer::FCommonAnimationTrackEditor::FindProviderForBinding(const TWeakPtr<ISequencer> & InSequencer,FGuid BindingID)
```

AST · строки 2199–2218

```
2201 Объявляет — TArray<IMovieSceneLinkedAnimTrackProvider*> Providers = IModularFeatures::Get().GetModularFeatureImplementations<IMovieSceneLinkedAnimTrackProvider>( IMovieSceneLinkedAnimTrackProvider::GetModularFeatureName());
2205 Вызывает Providers.Sort([](const IMovieSceneLinkedAnimTrackProvider& A, const IMovieSceneLinkedAnimTrackProvider& B) { return A.GetLinkedAnimTrackPriority() < B.GetLinkedAnimTrackPriority(); })
2210 Перебор — for (IMovieSceneLinkedAnimTrackProvider* Provider : Providers)
2212   Если (Provider->CanHandleBinding(InSequencer, BindingID))
2214     Возвращает Provider
2217 Возвращает nullptr
```

<a id="sym-1064232"></a>

## UE::Sequencer::FCommonAnimationTrackEditor::FindProviderForBinding::__anon59a154271f02

Source/Editor/MovieSceneTools/Private/TrackEditors/CommonAnimationTrackEditor.cpp, строка 2206 · function

```
UE::Sequencer::FCommonAnimationTrackEditor::FindProviderForBinding::__anon59a154271f02(const IMovieSceneLinkedAnimTrackProvider& A, const IMovieSceneLinkedAnimTrackProvider& B)
```

Лямбда AST · строки 2206–2208

```
2205 Захват лямбды — []
2207 Возвращает A.GetLinkedAnimTrackPriority() < B.GetLinkedAnimTrackPriority()
```

<a id="sym-1064233"></a>

## UE::Sequencer::FCommonAnimationTrackEditor::FindEmptyAnimationTrack

Source/Editor/MovieSceneTools/Private/TrackEditors/CommonAnimationTrackEditor.cpp, строка 2220 · function

```
UMovieSceneSkeletalAnimationTrack * UE::Sequencer::FCommonAnimationTrackEditor::FindEmptyAnimationTrack(FGuid BindingID)
```

AST · строки 2220–2242

```
2222 Объявляет — TSharedPtr<ISequencer> SequencerPtr = GetSequencer();
2223 Если (!SequencerPtr.IsValid() || SequencerPtr->GetFocusedMovieSceneSequence() == nullptr || SequencerPtr->GetFocusedMovieSceneSequence()->GetMovieScene() == nullptr)
2226   Возвращает nullptr
2228 Объявляет — UMovieScene* MovieScene = SequencerPtr->GetFocusedMovieSceneSequence()->GetMovieScene();
2230 Объявляет — TArray<UMovieSceneTrack*> AllTracks = MovieScene->FindTracks(UMovieSceneSkeletalAnimationTrack::StaticClass(), BindingID, NAME_None);
2231 Перебор — for (UMovieSceneTrack* Track : AllTracks)
2233   Если (UMovieSceneSkeletalAnimationTrack* AnimTrack = Cast<UMovieSceneSkeletalAnimationTrack>(Track))
2235     Если (AnimTrack->GetAllSections().Num() == 0)
2237       Возвращает AnimTrack
2241 Возвращает nullptr
```

<a id="sym-1064234"></a>

## UE::Sequencer::FCommonAnimationTrackEditor::CreateLinkedAnimationSequence

Source/Editor/MovieSceneTools/Private/TrackEditors/CommonAnimationTrackEditor.cpp, строка 2244 · function

```
void UE::Sequencer::FCommonAnimationTrackEditor::CreateLinkedAnimationSequence(USkeletalMeshComponent * SkelMeshComp,USkeleton * Skeleton,FGuid Binding,bool bCreateSoftLink)
```

Передаёт управление HandleCreateAnimationSequence с аргументами SkelMeshComp, Skeleton, Binding, bCreateSoftLink. Сам вызов записан как отдельная инструкция.

AST · строки 2244–2247

```
2246 Вызывает HandleCreateAnimationSequence(SkelMeshComp, Skeleton, Binding, bCreateSoftLink)
```

<a id="sym-1064235"></a>

## UE::Sequencer::FCommonAnimationTrackEditor::GetLinkedAnimSequences

Source/Editor/MovieSceneTools/Private/TrackEditors/CommonAnimationTrackEditor.cpp, строка 2249 · function

```
TArray<FLevelSequenceAnimSequenceLinkItem * > UE::Sequencer::FCommonAnimationTrackEditor::GetLinkedAnimSequences(const TWeakPtr<ISequencer> & InSequencer,FGuid Binding)
```

AST · строки 2249–2280

```
2251 Объявляет — TArray<FLevelSequenceAnimSequenceLinkItem*> LinkedItems;
2252 Объявляет — TSharedPtr<ISequencer> SequencerPtr = InSequencer.Pin();
2253 Если (!SequencerPtr.IsValid())
2255   Возвращает LinkedItems
2257 Объявляет — ULevelSequence* LevelSequence = Cast<ULevelSequence>(SequencerPtr->GetFocusedMovieSceneSequence());
2258 Если (LevelSequence && LevelSequence->GetClass()->ImplementsInterface(UInterface_AssetUserData::StaticClass()))
2260   Если (IInterface_AssetUserData* AssetUserDataInterface = Cast< IInterface_AssetUserData >(LevelSequence))
2262     Объявляет — ULevelSequenceAnimSequenceLink* LevelAnimLink = AssetUserDataInterface->GetAssetUserData< ULevelSequenceAnimSequenceLink >();
2263     Если (LevelAnimLink)
2265       Перебор — for (FLevelSequenceAnimSequenceLinkItem& Item : LevelAnimLink->AnimSequenceLinks)
2267         Если (Item.SkelTrackGuid == Binding)
2269           Если (UAnimSequence* AnimSequence = Item.ResolveAnimSequence())
2271             Вызывает LinkedItems.Add(&Item)
2278 Возвращает LinkedItems
```

<a id="sym-1064236"></a>

## UE::Sequencer::IsObjectEnabled

Source/Editor/MovieSceneTools/Private/TrackEditors/CommonAnimationTrackEditor.cpp, строка 2283 · function

```
bool UE::Sequencer::IsObjectEnabled(UMovieSceneSignedObject * Object)
```

AST · строки 2283–2322

```
2285 Если (UMovieSceneTrack* Track = Cast<UMovieSceneTrack>(Object))
2287   Если (Track->GetMaxRowIndex() == 0)
2289     Возвращает !Track->IsEvalDisabled()
2291   Цикл — for (int32 RowIndex = 0; RowIndex <= Track->GetMaxRowIndex(); ++RowIndex)
2293     Если (!Track->IsRowEvalDisabled(RowIndex))
2295       Возвращает true
2300 Иначе
2300   Если (UMovieSceneSection* Section = Cast<UMovieSceneSection>(Object))
2302     Если (UMovieSceneTrack* ParentTrack = Section->GetTypedOuter<UMovieSceneTrack>())
2304       Если (ParentTrack->GetMaxRowIndex() == 0)
2306         Возвращает !ParentTrack->IsEvalDisabled()
2308       Иначе
2310         Объявляет — const int32 SectionRowIndex = Section->GetRowIndex();
2311         Цикл — for (int32 RowIndex = 0; RowIndex <= ParentTrack->GetMaxRowIndex(); ++RowIndex)
2313           Если (SectionRowIndex == RowIndex && !ParentTrack->IsRowEvalDisabled(RowIndex))
2315             Возвращает true
2321 Возвращает false
```

<a id="sym-1064237"></a>

## UE::Sequencer::__anon59a154272011::FindSharedCommonAnimationTrackEditor

Source/Editor/MovieSceneTools/Private/TrackEditors/CommonAnimationTrackEditor.cpp, строка 2329 · function

```
TSharedPtr<FCommonAnimationTrackEditor> UE::Sequencer::__anon59a154272011::FindSharedCommonAnimationTrackEditor(const TSharedRef<ISequencer> & InSequencer)
```

AST · строки 2329–2334

```
2331 Объявляет — UMovieSceneSkeletalAnimationTrack* LookupTrack = NewObject<UMovieSceneSkeletalAnimationTrack>(GetTransientPackage());
2332 Объявляет — TSharedPtr<ISequencerTrackEditor> AbstractEditor = InSequencer->GetTrackEditor(LookupTrack);
2333 Возвращает StaticCastSharedPtr<FCommonAnimationTrackEditor>(AbstractEditor)
```

<a id="sym-1064238"></a>

## UE::Sequencer::FCommonAnimationTrackEditor::GetOrCreateLinkedAnimTrack

Source/Editor/MovieSceneTools/Private/TrackEditors/CommonAnimationTrackEditor.cpp, строка 2337 · function

```
UMovieSceneTrack * UE::Sequencer::FCommonAnimationTrackEditor::GetOrCreateLinkedAnimTrack(const TWeakPtr<ISequencer> & InSequencer,FGuid BindingID)
```

AST · строки 2337–2356

```
2340 Объявляет — TSharedPtr<ISequencer> SequencerPtr = InSequencer.Pin();
2341 Если (!SequencerPtr.IsValid())
2343   Возвращает nullptr
2345 Объявляет — IMovieSceneLinkedAnimTrackProvider* Provider = FindProviderForBinding(InSequencer, BindingID);
2346 Если (!Provider)
2348   Возвращает nullptr
2350 Объявляет — TSharedPtr<FCommonAnimationTrackEditor> RealTrackEditor = FindSharedCommonAnimationTrackEditor(SequencerPtr.ToSharedRef());
2351 Если (!RealTrackEditor.IsValid())
2353   Возвращает nullptr
2355 Возвращает Provider->GetOrCreateLinkedAnimTrack(InSequencer, BindingID, *RealTrackEditor)
```

<a id="sym-1064239"></a>

## UE::Sequencer::FCommonAnimationTrackEditor::IsolateLinkedAnimTrack

Source/Editor/MovieSceneTools/Private/TrackEditors/CommonAnimationTrackEditor.cpp, строка 2358 · function

```
bool UE::Sequencer::FCommonAnimationTrackEditor::IsolateLinkedAnimTrack(const TWeakPtr<ISequencer> & InSequencer,FGuid BindingID,bool bIsolate)
```

AST · строки 2358–2369

```
2360 Если (IMovieSceneLinkedAnimTrackProvider* Provider = FindProviderForBinding(InSequencer, BindingID))
2362   Если (UMovieSceneTrack* Track = Provider->GetLinkedAnimTrack(InSequencer, BindingID))
2364     Вызывает Track->MarkAsChanged()
2366   Возвращает Provider->IsolateLinkedAnimTrack(InSequencer, BindingID, bIsolate)
2368 Возвращает false
```

<a id="sym-1064240"></a>

## UE::Sequencer::FCommonAnimationTrackEditor::GetLinkedAnimTrack

Source/Editor/MovieSceneTools/Private/TrackEditors/CommonAnimationTrackEditor.cpp, строка 2371 · function

```
UMovieSceneTrack * UE::Sequencer::FCommonAnimationTrackEditor::GetLinkedAnimTrack(FGuid Binding,bool bCreateIfMissing)
```

AST · строки 2371–2390

```
2373 Объявляет — TSharedPtr<ISequencer> SequencerPtr = GetSequencer();
2374 Если (!SequencerPtr.IsValid())
2376   Возвращает nullptr
2378 Если (IMovieSceneLinkedAnimTrackProvider* Provider = FindProviderForBinding(SequencerPtr, Binding))
2380   Если (bCreateIfMissing == false)
2382     Возвращает Provider->GetLinkedAnimTrack(SequencerPtr,Binding)
2384   Иначе
2386     Возвращает Provider->GetOrCreateLinkedAnimTrack(SequencerPtr, Binding, *this)
2389 Возвращает nullptr
```

<a id="sym-1064241"></a>

## UE::Sequencer::FCommonAnimationTrackEditor::ConfigureAutoBake

Source/Editor/MovieSceneTools/Private/TrackEditors/CommonAnimationTrackEditor.cpp, строка 2392 · function

```
void UE::Sequencer::FCommonAnimationTrackEditor::ConfigureAutoBake(const TWeakPtr<ISequencer> & InSequencer,TArray<FGuid> Bindings)
```

AST · строки 2392–2440

```
2394 Объявляет — TSharedPtr<ISequencer> SequencerPtr = InSequencer.Pin();
2395 Если (!SequencerPtr.IsValid())
2397   Завершает вызов без значения
2399 Объявляет — FScopedTransaction MatchSection(LOCTEXT("StartAutoBake_Transaction", "Set Up LinkedAutoBakes"));
2400 Перебор — for (FGuid& Binding : Bindings)
2402   Вызывает FCommonAnimationTrackEditor::GetOrCreateLinkedAnimTrack(SequencerPtr, Binding)
2403   Объявляет — ULevelSequence* LevelSequence = Cast<ULevelSequence>(SequencerPtr->GetFocusedMovieSceneSequence());
2404   Если (LevelSequence && LevelSequence->GetMovieScene() && LevelSequence->GetClass()->ImplementsInterface(UInterface_AssetUserData::StaticClass()))
2406     Объявляет — UMovieScene* MovieScene = SequencerPtr->GetFocusedMovieSceneSequence()->GetMovieScene();
2407     Если (IInterface_AssetUserData* AssetUserDataInterface = Cast< IInterface_AssetUserData >(LevelSequence))
2409       Объявляет — ULevelSequenceAnimSequenceLink* LevelAnimLink = AssetUserDataInterface->GetAssetUserData< ULevelSequenceAnimSequenceLink >();
2410       Если (LevelAnimLink)
2412         Перебор — for (FLevelSequenceAnimSequenceLinkItem& Item : LevelAnimLink->AnimSequenceLinks)
2414           Если (Item.SkelTrackGuid == Binding && Item.bAutoBake == true)
2416             Объявляет — UAnimSequence* AnimSequence = Item.ResolveAnimSequence();
2418             Объявляет — USkeletalMeshComponent* SkelMeshComp = AcquireSkeletalMeshFromObjectGuid(Binding, SequencerPtr);
2419             Если (AnimSequence && SkelMeshComp)
2421               Если (USequencerBakeSubsystem* SequencerBakeSubsystem = GEditor->GetEditorSubsystem<USequencerBakeSubsystem>())
2423                 Если (TSharedPtr<UE::Sequencer::FSequencerBaker> SequencerBaker = SequencerBakeSubsystem->GetSequencerBaker(SequencerPtr))
2425                   Если (SequencerBaker->FindRecorder(Binding, AnimSequence) == nullptr)
2427                     Вызывает LevelSequence->Modify()
2428                     Объявляет — TSharedPtr<ISequencerBakeRecorder> Recorder = FAnimSequenceBakeRecorder::CreateRecorderAndAddToBaker(SequencerBaker, Binding, AnimSequence, Item);
2429                     Вызывает SequencerBaker->AddRecorderToBake(Recorder)
```

<a id="sym-1064242"></a>

## UE::Sequencer::FCommonAnimationTrackEditor::IsolateLinkedAnimTracks

Source/Editor/MovieSceneTools/Private/TrackEditors/CommonAnimationTrackEditor.cpp, строка 2442 · function

```
bool UE::Sequencer::FCommonAnimationTrackEditor::IsolateLinkedAnimTracks(const TWeakPtr<ISequencer> & InSequencer,TArray<FGuid> Bindings,bool bIsolate)
```

AST · строки 2442–2476

```
2444 Объявляет — TSharedPtr<ISequencer> SequencerPtr = InSequencer.Pin();
2445 Если (!SequencerPtr.IsValid())
2447   Возвращает false
2449 Если (bIsolate)
2451   Если (USequencerBakeSubsystem* SequencerBakeSubsystem = GEditor->GetEditorSubsystem<USequencerBakeSubsystem>())
2453     Если (TSharedPtr<UE::Sequencer::FSequencerBaker> SequencerBaker = SequencerBakeSubsystem->GetSequencerBaker(SequencerPtr))
2455       Вызывает SequencerBaker->BakeFullRange()
2459 Объявляет — FScopedTransaction MatchSection(LOCTEXT("IsolateLinkedAnimTracks", "Isolate Linked Anim Tracks"));
2461 Объявляет — bool bAnyChanged = false;
2462 Перебор — for (FGuid& Binding : Bindings)
2464   Если (FCommonAnimationTrackEditor::IsolateLinkedAnimTrack(SequencerPtr, Binding, bIsolate))
2466     Записывает в bAnyChanged значение true
2470 Если (bAnyChanged)
2472   Вызывает SequencerPtr->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::TrackValueChanged)
2475 Возвращает bAnyChanged
```

<a id="sym-1064243"></a>

## UE::Sequencer::FCommonAnimationTrackEditor::HasNoLinkedTracks

Source/Editor/MovieSceneTools/Private/TrackEditors/CommonAnimationTrackEditor.cpp, строка 2478 · function

```
bool UE::Sequencer::FCommonAnimationTrackEditor::HasNoLinkedTracks(TArray<FGuid> Bindings)
```

AST · строки 2478–2494

```
2480 Объявляет — TSharedPtr<ISequencer> SequencerPtr = GetSequencer();
2481 Если (!SequencerPtr.IsValid())
2483   Возвращает true
2486 Перебор — for (FGuid& Binding : Bindings)
2488   Если (GetLinkedAnimTrack(Binding, false))
2490     Возвращает false
2493 Возвращает true
```

<a id="sym-1064244"></a>

## UE::Sequencer::FCommonAnimationTrackEditor::HasAutoBakedLinkedTracks

Source/Editor/MovieSceneTools/Private/TrackEditors/CommonAnimationTrackEditor.cpp, строка 2496 · function

```
bool UE::Sequencer::FCommonAnimationTrackEditor::HasAutoBakedLinkedTracks(TArray<FGuid> Bindings)
```

AST · строки 2496–2499

```
2498 Возвращает !HasNoLinkedTracks(Bindings)
```

<a id="sym-1064245"></a>

## UE::Sequencer::FCommonAnimationTrackEditor::IsLinkedAnimTrackIsolated

Source/Editor/MovieSceneTools/Private/TrackEditors/CommonAnimationTrackEditor.cpp, строка 2501 · function

```
ECheckBoxState UE::Sequencer::FCommonAnimationTrackEditor::IsLinkedAnimTrackIsolated(FGuid ObjectGuid) const
```

AST · строки 2501–2517

```
2503 Объявляет — TSharedPtr<ISequencer> SequencerPtr = GetSequencer();
2504 Если (!SequencerPtr.IsValid())
2506   Возвращает ECheckBoxState::Unchecked
2508 Если (IMovieSceneLinkedAnimTrackProvider* Provider = FindProviderForBinding(SequencerPtr, ObjectGuid))
2510   Если (UMovieSceneTrack* Track = Provider->GetLinkedAnimTrack(SequencerPtr, ObjectGuid))
2512     Возвращает IsObjectEnabled(Track) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
2516 Возвращает ECheckBoxState::Unchecked
```

<a id="sym-1064246"></a>

## UE::Sequencer::FCommonAnimationTrackEditor::OnIsolateAnimTrackClicked

Source/Editor/MovieSceneTools/Private/TrackEditors/CommonAnimationTrackEditor.cpp, строка 2519 · function

```
void UE::Sequencer::FCommonAnimationTrackEditor::OnIsolateAnimTrackClicked(ECheckBoxState NewState,FGuid ObjectGuid)
```

AST · строки 2519–2539

```
2521 Объявляет — TSharedPtr<ISequencer> SequencerPtr = GetSequencer();
2522 Если (!SequencerPtr.IsValid())
2524   Завершает вызов без значения
2526 Объявляет — const bool bIsolate = (NewState == ECheckBoxState::Checked);
2527 Объявляет — TArray<FGuid> SelectedObjects;
2529 Перебор — for (TViewModelPtr<FObjectBindingModel> ObjectBindingNode : SequencerPtr->GetViewModel()->GetSelection()->Outliner.Filter<FObjectBindingModel>())
2531   Объявляет — FGuid Guid = ObjectBindingNode->GetObjectGuid();
2532   Вызывает SelectedObjects.Add(Guid)
2534 Если (SelectedObjects.Contains(ObjectGuid) == false)
2536   Вызывает SelectedObjects.Add(ObjectGuid)
2538 Вызывает IsolateLinkedAnimTracks(SequencerPtr,SelectedObjects, bIsolate)
```

<a id="sym-1064247"></a>

## UE::Sequencer::FCommonAnimationTrackEditor::BuildObjectBindingColumnWidgets

Source/Editor/MovieSceneTools/Private/TrackEditors/CommonAnimationTrackEditor.cpp, строка 2541 · function

```
void UE::Sequencer::FCommonAnimationTrackEditor::BuildObjectBindingColumnWidgets(TFunctionRef<TSharedRef<SHorizontalBox> ()> GetEditBox,const UE::Sequencer::TViewModelPtr<UE::Sequencer::FObjectBindingModel> & ObjectBinding,const UE::Sequencer::FCreateOutlinerViewParams & InParams,const FName & InColumnName)
```

AST · строки 2541–2592

```
2547 Объявляет — using namespace UE::Sequencer;
2549 Объявляет — FGuid ObjectGuid = ObjectBinding->GetObjectGuid();
2550 Если (HasNoLinkedTracks({ObjectGuid}))
2552   Завершает вызов без значения
2555 Объявляет — bool bIsolateAnim = false;
2556 Если (InColumnName == FCommonOutlinerNames::Nav)
2558   Записывает в bIsolateAnim значение true
2560 Иначе
2560   Если (InColumnName == FCommonOutlinerNames::KeyFrame)
2562     Записывает в bIsolateAnim значение InParams.TreeViewRow->IsColumnVisible(FCommonOutlinerNames::Nav) == false
2564   Иначе
2564     Если (InColumnName == FCommonOutlinerNames::Edit)
2566       Записывает в bIsolateAnim значение InParams.TreeViewRow->IsColumnVisible(FCommonOutlinerNames::Nav) == false && InParams.TreeViewRow->IsColumnVisible(FCommonOutlinerNames::KeyFrame) == false
2570 Если (bIsolateAnim)
2572   Объявляет — const bool bEditColumn = InColumnName == FCommonOutlinerNames::Edit;
2573   Операция — GetEditBox()->AddSlot() .VAlign(VAlign_Center) .HAlign(bEditColumn ? HAlign_Left : HAlign_Center) .Padding(bEditColumn ? FMargin(4.f, 0.f) : FMargin(0.f)) .AutoWidth() [ SNew(SCheckBox) .Style(FAppStyle::Get(), "Sequencer.Outliner.ToggleButton") .Type(ESlateCheckBoxType::ToggleButton) .IsFocusable(false) .IsChecked(this, &FCommonAnimationTrackEditor::IsLinkedAnimTrackIsolated, ObjectGuid) .OnCheckStateChanged(this, &FCommonAnimationTrackEditor::OnIsolateAnimTrackClicked, ObjectGuid) .ToolTipText(LOCTEXT("IsolateAnimTrack", "Isolate the Baked Anim Track or not")) [ SNew(SImage) .Image(FAppStyle::GetBrush("Sequencer.Bake")) ] ]
```

<a id="sym-1064248"></a>

## UE::Sequencer::FCommonAnimationTrackEditor::CanOpenLinkedAnimSequences

Source/Editor/MovieSceneTools/Private/TrackEditors/CommonAnimationTrackEditor.cpp, строка 2594 · function

```
bool UE::Sequencer::FCommonAnimationTrackEditor::CanOpenLinkedAnimSequences(TArray<FGuid> Bindings)
```

AST · строки 2594–2604

```
2596 Перебор — for (FGuid& Binding : Bindings)
2598   Если (CanOpenLinkedAnimSequence(Binding))
2600     Возвращает true
2603 Возвращает false
```

<a id="sym-1064249"></a>

## UE::Sequencer::FCommonAnimationTrackEditor::CanOpenLinkedAnimSequence

Source/Editor/MovieSceneTools/Private/TrackEditors/CommonAnimationTrackEditor.cpp, строка 2606 · function

```
bool UE::Sequencer::FCommonAnimationTrackEditor::CanOpenLinkedAnimSequence(FGuid Binding)
```

AST · строки 2606–2638

```
2609 Объявляет — TSharedPtr<ISequencer> SequencerPtr = GetSequencer();
2610 Если (!SequencerPtr.IsValid())
2612   Возвращает false
2614 Объявляет — ULevelSequence* LevelSequence = Cast<ULevelSequence>(SequencerPtr->GetFocusedMovieSceneSequence());
2615 Если (LevelSequence && LevelSequence->GetClass()->ImplementsInterface(UInterface_AssetUserData::StaticClass()))
2617   Если (IInterface_AssetUserData* AssetUserDataInterface = Cast< IInterface_AssetUserData >(LevelSequence))
2619     Объявляет — ULevelSequenceAnimSequenceLink* LevelAnimLink = AssetUserDataInterface->GetAssetUserData< ULevelSequenceAnimSequenceLink >();
2620     Если (LevelAnimLink)
2623       Перебор — for (FLevelSequenceAnimSequenceLinkItem& Item : LevelAnimLink->AnimSequenceLinks)
2625         Если (Item.SkelTrackGuid == Binding)
2627           Объявляет — UAnimSequence* AnimSequence = Item.ResolveAnimSequence();
2628           Если (AnimSequence)
2630             Возвращает true
2637 Возвращает false
```

<a id="sym-1064250"></a>

## UE::Sequencer::FCommonAnimationTrackEditor::CanDeleteLinkedAnimSequence

Source/Editor/MovieSceneTools/Private/TrackEditors/CommonAnimationTrackEditor.cpp, строка 2640 · function

```
bool UE::Sequencer::FCommonAnimationTrackEditor::CanDeleteLinkedAnimSequence(FGuid Binding)
```

Возвращает результат CanOpenLinkedAnimSequence с аргументами Binding. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2640–2643

```
2642 Возвращает CanOpenLinkedAnimSequence(Binding)
```

<a id="sym-1064251"></a>

## UE::Sequencer::FCommonAnimationTrackEditor::HandleDeleteLinkedAnimSequence

Source/Editor/MovieSceneTools/Private/TrackEditors/CommonAnimationTrackEditor.cpp, строка 2645 · function

```
void UE::Sequencer::FCommonAnimationTrackEditor::HandleDeleteLinkedAnimSequence(FGuid Binding)
```

AST · строки 2645–2674

```
2647 Объявляет — TSharedPtr<ISequencer> SequencerPtr = GetSequencer();
2648 Если (!SequencerPtr.IsValid())
2650   Завершает вызов без значения
2652 Объявляет — ULevelSequence* LevelSequence = Cast<ULevelSequence>(SequencerPtr->GetFocusedMovieSceneSequence());
2653 Если (LevelSequence && LevelSequence->GetClass()->ImplementsInterface(UInterface_AssetUserData::StaticClass()))
2655   Если (IInterface_AssetUserData* AssetUserDataInterface = Cast<IInterface_AssetUserData>(LevelSequence))
2657     Объявляет — ULevelSequenceAnimSequenceLink* LevelAnimLink = AssetUserDataInterface->GetAssetUserData<ULevelSequenceAnimSequenceLink>();
2658     Если (LevelAnimLink)
2660       Перебор — for (FLevelSequenceAnimSequenceLinkItem& Item : LevelAnimLink->AnimSequenceLinks)
2662         Если (Item.SkelTrackGuid == Binding)
2664           Если (UAnimSequence* AnimSequence = Item.ResolveAnimSequence())
2666             Вызывает UnlinkLinkedAnimSequence(AnimSequence)
2668           Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1064252"></a>

## UE::Sequencer::FCommonAnimationTrackEditor::UnlinkLinkedAnimSequence

Source/Editor/MovieSceneTools/Private/TrackEditors/CommonAnimationTrackEditor.cpp, строка 2676 · function

```
bool UE::Sequencer::FCommonAnimationTrackEditor::UnlinkLinkedAnimSequence(UAnimSequence * AnimSequence)
```

AST · строки 2676–2709

```
2678 Объявляет — bool bDidUnlink = false;
2679 Если (IInterface_AssetUserData* AnimAssetUserData = Cast<IInterface_AssetUserData>(AnimSequence))
2681   Объявляет — UAnimSequenceLevelSequenceLink* AnimLevelLink = AnimAssetUserData->GetAssetUserData<UAnimSequenceLevelSequenceLink>();
2682   Если (AnimLevelLink)
2684     Объявляет — ULevelSequence* LevelSequence = AnimLevelLink->ResolveLevelSequence();
2685     Если (LevelSequence)
2687       Если (IInterface_AssetUserData* LevelSequenceUserData = Cast<IInterface_AssetUserData>(LevelSequence))
2689         Объявляет — ULevelSequenceAnimSequenceLink* LevelAnimLink = LevelSequenceUserData->GetAssetUserData<ULevelSequenceAnimSequenceLink>();
2690         Если (LevelAnimLink)
2692           Вызывает LevelAnimLink->Modify()
2693           Цикл — for (int32 Index = 0; Index < LevelAnimLink->AnimSequenceLinks.Num(); ++Index)
2695             Если (LevelAnimLink->AnimSequenceLinks[Index].ResolveAnimSequence() == AnimSequence)
2697               Вызывает LevelAnimLink->AnimSequenceLinks.RemoveAtSwap(Index)
2698               Записывает в bDidUnlink значение true
2699               Выходит из ближайшего цикла или switch — break;
2705     Вызывает AnimAssetUserData->RemoveUserDataOfClass(UAnimSequenceLevelSequenceLink::StaticClass())
2708 Возвращает bDidUnlink
```

<a id="sym-1064253"></a>

## UE::Sequencer::FCommonAnimationTrackEditor::HandleRemoveAutoBake

Source/Editor/MovieSceneTools/Private/TrackEditors/CommonAnimationTrackEditor.cpp, строка 2711 · function

```
void UE::Sequencer::FCommonAnimationTrackEditor::HandleRemoveAutoBake(TArray<FGuid> Bindings)
```

AST · строки 2711–2727

```
2713 Объявляет — TSharedPtr<ISequencer> SequencerPtr = GetSequencer();
2714 Если (!SequencerPtr.IsValid())
2716   Завершает вызов без значения
2718 Если (ULevelSequence* LevelSequence = Cast<ULevelSequence>(SequencerPtr->GetFocusedMovieSceneSequence()))
2720   Объявляет — FScopedTransaction Transaction(LOCTEXT("RemoveAutoBake_Transaction", "Remove AutoBake"));
2721   Вызывает LevelSequence->Modify()
2722   Перебор — for (const FGuid& Binding : Bindings)
2724     Вызывает DeleteLinkedAnimTrackForBinding(SequencerPtr, Binding, /*bOnlyAutoBaked=*/true)
```

<a id="sym-1064254"></a>

## UE::Sequencer::FCommonAnimationTrackEditor::DeleteLinkedAnimTrackForBinding

Source/Editor/MovieSceneTools/Private/TrackEditors/CommonAnimationTrackEditor.cpp, строка 2729 · function

```
bool UE::Sequencer::FCommonAnimationTrackEditor::DeleteLinkedAnimTrackForBinding(const TWeakPtr<ISequencer> & InSequencer,FGuid BindingID,bool bOnlyAutoBaked)
```

AST · строки 2729–2788

```
2732 Объявляет — TSharedPtr<ISequencer> SequencerPtr = InSequencer.Pin();
2733 Если (!SequencerPtr.IsValid())
2735   Возвращает false
2737 Объявляет — ULevelSequence* LevelSequence = Cast<ULevelSequence>(SequencerPtr->GetFocusedMovieSceneSequence());
2738 Если (!LevelSequence)
2740   Возвращает false
2742 Объявляет — USequencerBakeSubsystem* SequencerBakeSubsystem = GEditor->GetEditorSubsystem<USequencerBakeSubsystem>();
2743 Объявляет — TSharedPtr<UE::Sequencer::FSequencerBaker> SequencerBaker = SequencerBakeSubsystem ? SequencerBakeSubsystem->GetSequencerBaker(SequencerPtr) : nullptr;
2746 Объявляет — TArray<UAnimSequence*> SequencesToUnlink;
2747 Если (IInterface_AssetUserData* AssetUserDataInterface = Cast<IInterface_AssetUserData>(LevelSequence))
2749   Объявляет — ULevelSequenceAnimSequenceLink* LevelAnimLink = AssetUserDataInterface->GetAssetUserData<ULevelSequenceAnimSequenceLink>();
2750   Если (LevelAnimLink)
2752     Перебор — for (FLevelSequenceAnimSequenceLinkItem& Item : LevelAnimLink->AnimSequenceLinks)
2754       Если (Item.SkelTrackGuid == BindingID && (!bOnlyAutoBaked || Item.bAutoBake))
2756         Если (UAnimSequence* AnimSequence = Item.ResolveAnimSequence())
2758           Вызывает SequencesToUnlink.Add(AnimSequence)
2760           Если (SequencerBaker.IsValid())
2762             Если (TSharedPtr<ISequencerBakeRecorder>* Recorder = SequencerBaker->FindRecorder(BindingID, AnimSequence))
2764               Вызывает SequencerBaker->RemoveRecorder(*Recorder)
2773 Объявляет — bool bRemovedTrack = false;
2774 Если (IMovieSceneLinkedAnimTrackProvider* Provider = FindProviderForBinding(InSequencer, BindingID))
2776   Записывает в bRemovedTrack значение Provider->DeleteLinkedAnimTrack(InSequencer, BindingID)
2779 Если (SequencesToUnlink.Num() >0)
2781   Перебор — for (UAnimSequence* AnimSequence : SequencesToUnlink)
2783     Вызывает UnlinkLinkedAnimSequence(AnimSequence)
2787 Возвращает bRemovedTrack
```

<a id="sym-1064255"></a>

## UE::Sequencer::FCommonAnimationTrackEditor::ConstructObjectBindingTrackMenu

Source/Editor/MovieSceneTools/Private/TrackEditors/CommonAnimationTrackEditor.cpp, строка 2790 · function

```
void UE::Sequencer::FCommonAnimationTrackEditor::ConstructObjectBindingTrackMenu(FMenuBuilder & MenuBuilder,TArray<FGuid> ObjectBindings)
```

AST · строки 2790–2900

```
2793 Объявляет — auto AddAutoBakedMenus = [&MenuBuilder,this](const TArray<FGuid>& InObjectBindings) { MenuBuilder.AddSeparator(); MenuBuilder.AddMenuEntry( LOCTEXT("StartAutoBake", "Add AutoBake"), LOCTEXT("StartAutoBakeTooltip", "Setup linked and automatic baked Anim Sequences"), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([WeakSequencer = TWeakPtr<ISequencer>(GetSequencer()), InObjectBindings]() { FCommonAnimationTrackEditor::ConfigureAutoBake(WeakSequencer, InObjectBindings); }), FCanExecuteAction::CreateRaw(this, &FCommonAnimationTrackEditor::HasNoLinkedTracks, InObjectBindings) ), NAME_None, EUserInterfaceActionType::Button); MenuBuilder.AddMenuEntry( LOCTEXT("RemoveAutoBake", "Remove AutoBake"), LOCTEXT("RemoveAutoBakeTooltip", "Remove the auto-baked Animation Sequence link and delete the linked animation track for this binding."), FSlateIcon(), FUIAction( FExecuteAction::CreateRaw(this, &FCommonAnimationTrackEditor::HandleRemoveAutoBake, InObjectBindings), FCanExecuteAction::CreateRaw(this, &FCommonAnimationTrackEditor::HasAutoBakedLinkedTracks, InObjectBindings) ), NAME_None, EUserInterfaceActionType::Button); };
2822 Если (ObjectBindings.Num() > 0)
2824   Объявляет — USkeletalMeshComponent* SkelMeshComp = AcquireSkeletalMeshFromObjectGuid(ObjectBindings[0], GetSequencer());
2826   Если (SkelMeshComp)
2829     Вызывает MenuBuilder.BeginSection("Create Animation Assets", LOCTEXT("CreateAnimationAssetsName", "Create Animation Assets"))
2830     Объявляет — USkeleton* Skeleton = GetSkeletonFromComponent(SkelMeshComp);
2833     Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("CreateLinkAnimSequence", "Create Linked Animation Sequence"), LOCTEXT("CreateLinkAnimSequenceTooltip", "Create Animation Sequence for this Skeletal Mesh and have this Track Own that Anim Sequence. Note it will create it based upon the Sequencer Display Range and Display Frame Rate"), FSlateIcon(), FUIAction(FExecuteAction::CreateRaw(this, &FCommonAnimationTrackEditor::HandleCreateAnimationSequence, SkelMeshComp, Skeleton, ObjectBindings[0], true)), NAME_None, EUserInterfaceActionType::Button)
2841     Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("DeleteLinkAnimSequence", "Delete Linked Animation Sequence"), LOCTEXT("DeleteLinkAnimSequenceTooltip", "Remove the link between this track and its owned Animation Sequence."), FSlateIcon(), FUIAction( FExecuteAction::CreateRaw(this, &FCommonAnimationTrackEditor::HandleDeleteLinkedAnimSequence, ObjectBindings[0]), FCanExecuteAction::CreateRaw(this, &FCommonAnimationTrackEditor::CanDeleteLinkedAnimSequence, ObjectBindings[0]) ), NAME_None, EUserInterfaceActionType::Button)
2852     Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("OpenAnimSequence", "Open Linked Animation Sequence"), LOCTEXT("OpenAnimSequenceTooltip", "Open Animation Sequence that this Animation Track is Driving."), FSlateIcon(), FUIAction( FExecuteAction::CreateRaw(this, &FCommonAnimationTrackEditor::OpenLinkedAnimSequence, ObjectBindings[0]), FCanExecuteAction::CreateRaw(this, &FCommonAnimationTrackEditor::CanOpenLinkedAnimSequence, ObjectBindings[0]) ), NAME_None, EUserInterfaceActionType::Button)
2863     Вызывает MenuBuilder.AddSeparator()
2865     Вызывает AddAutoBakedMenus(ObjectBindings)
2867     Вызывает MenuBuilder.AddSeparator()
2868     Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("CreateAnimSequence", "Bake Animation Sequence"), LOCTEXT("PasteCreateAnimSequenceTooltip", "Bake an Animation Sequence for this Skeletal Mesh. Note it will create it based upon the Sequencer Display Range and Display Frame Rate"), FSlateIcon(), FUIAction(FExecuteAction::CreateRaw(this, &FCommonAnimationTrackEditor::HandleCreateAnimationSequence, SkelMeshComp,Skeleton, ObjectBindings[0], false)), NAME_None, EUserInterfaceActionType::Button)
2876     Если (CanCreatePoseAsset(ObjectBindings[0]))
2878       Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("CreatePoseAsset", "Bake Pose Asset"), LOCTEXT("CreatePoseAsset_ToolTip", "Bake Animation from current Pose"), FSlateIcon(), FUIAction(FExecuteAction::CreateRaw(this, &FCommonAnimationTrackEditor::HandleCreatePoseAsset, ObjectBindings[0])), NAME_None, EUserInterfaceActionType::Button)
2887     Вызывает MenuBuilder.EndSection()
2889   Иначе
2892     Объявляет — TArray<USkeletalMeshComponent*> SkelMeshComponents;
2893     Объявляет — TArray<FGuid> BindingIds;
2894     Если (AcquireAllBoundSkeletalMeshObjectsFromObjectGuid(ObjectBindings[0], GetSequencer(),SkelMeshComponents, BindingIds))
2896       Вызывает AddAutoBakedMenus(BindingIds)
```

<a id="sym-1064256"></a>

## UE::Sequencer::FCommonAnimationTrackEditor::ConstructObjectBindingTrackMenu::__anon59a154272102

Source/Editor/MovieSceneTools/Private/TrackEditors/CommonAnimationTrackEditor.cpp, строка 2794 · function

```
UE::Sequencer::FCommonAnimationTrackEditor::ConstructObjectBindingTrackMenu::__anon59a154272102(const TArray<FGuid>& InObjectBindings)
```

Лямбда AST · строки 2794–2820

```
2793 Захват лямбды — [&MenuBuilder,this]
2795 Вызывает MenuBuilder.AddSeparator()
2796 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("StartAutoBake", "Add AutoBake"), LOCTEXT("StartAutoBakeTooltip", "Setup linked and automatic baked Anim Sequences"), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([WeakSequencer = TWeakPtr<ISequencer>(GetSequencer()), InObjectBindings]() { FCommonAnimationTrackEditor::ConfigureAutoBake(WeakSequencer, InObjectBindings); }), FCanExecuteAction::CreateRaw(this, &FCommonAnimationTrackEditor::HasNoLinkedTracks, InObjectBindings) ), NAME_None, EUserInterfaceActionType::Button)
2810 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("RemoveAutoBake", "Remove AutoBake"), LOCTEXT("RemoveAutoBakeTooltip", "Remove the auto-baked Animation Sequence link and delete the linked animation track for this binding."), FSlateIcon(), FUIAction( FExecuteAction::CreateRaw(this, &FCommonAnimationTrackEditor::HandleRemoveAutoBake, InObjectBindings), FCanExecuteAction::CreateRaw(this, &FCommonAnimationTrackEditor::HasAutoBakedLinkedTracks, InObjectBindings) ), NAME_None, EUserInterfaceActionType::Button)
```

<a id="sym-1064257"></a>

## UE::Sequencer::FCommonAnimationTrackEditor::ConstructObjectBindingTrackMenu::__anon59a154272102::__anon59a154272202

Source/Editor/MovieSceneTools/Private/TrackEditors/CommonAnimationTrackEditor.cpp, строка 2802 · function

```
UE::Sequencer::FCommonAnimationTrackEditor::ConstructObjectBindingTrackMenu::__anon59a154272102::__anon59a154272202()
```

Лямбда AST · строки 2802–2804

```
2801 Захват лямбды — [WeakSequencer = TWeakPtr<ISequencer>(GetSequencer()), InObjectBindings]
2803 Вызывает FCommonAnimationTrackEditor::ConfigureAutoBake(WeakSequencer, InObjectBindings)
```

<a id="sym-1064258"></a>

## UE::Sequencer::FCommonAnimationTrackEditor::BuildObjectBindingTrackMenu

Source/Editor/MovieSceneTools/Private/TrackEditors/CommonAnimationTrackEditor.cpp, строка 2902 · function

```
void UE::Sequencer::FCommonAnimationTrackEditor::BuildObjectBindingTrackMenu(FMenuBuilder & MenuBuilder,const TArray<FGuid> & ObjectBindings,const UClass * ObjectClass)
```

AST · строки 2902–2942

```
2904 Если (!ObjectClass || (!ObjectClass->IsChildOf(USkeletalMeshComponent::StaticClass()) && !ObjectClass->IsChildOf(AActor::StaticClass()) && !ObjectClass->IsChildOf(UChildActorComponent::StaticClass())))
2906   Завершает вызов без значения
2910 Объявляет — TArray<IMovieSceneAnimMixerItemMenuProvider*> Providers = IModularFeatures::Get().GetModularFeatureImplementations<IMovieSceneAnimMixerItemMenuProvider>(IMovieSceneAnimMixerItemMenuProvider::GetModularFeatureName());
2911 Вызывает Providers.Sort([](IMovieSceneAnimMixerItemMenuProvider& A, IMovieSceneAnimMixerItemMenuProvider& B) { return A.GetObjectBindingAnimationMenuPriority() < B.GetObjectBindingAnimationMenuPriority(); })
2917 Объявляет — const bool bAnimationMixerEnabled = FModuleManager::Get().IsModuleLoaded(TEXT("MovieSceneAnimMixerEditor"));
2919 Если (bAnimationMixerEnabled)
2922   Вызывает MenuBuilder.AddSubMenu( LOCTEXT("AddAnimationSubmenu", "Animation"), NSLOCTEXT("Sequencer", "AddAnimationSubmenuTooltip", "Add animation-related tracks."), FNewMenuDelegate::CreateLambda([Providers, ObjectBindings, ObjectClass](FMenuBuilder& SubMenuBuilder) { for (IMovieSceneAnimMixerItemMenuProvider* Provider : Providers) { Provider->PopulateObjectBindingAnimationMenu(SubMenuBuilder, ObjectBindings, ObjectClass, /*bIsInsideSubmenu=*/ true); } }) )
2934 Иначе
2937   Перебор — for (IMovieSceneAnimMixerItemMenuProvider* Provider : Providers)
2939     Вызывает Provider->PopulateObjectBindingAnimationMenu(MenuBuilder, ObjectBindings, ObjectClass, /*bIsInsideSubmenu=*/ false)
```

<a id="sym-1064259"></a>

## UE::Sequencer::FCommonAnimationTrackEditor::BuildObjectBindingTrackMenu::__anon59a154272302

Source/Editor/MovieSceneTools/Private/TrackEditors/CommonAnimationTrackEditor.cpp, строка 2912 · function

```
UE::Sequencer::FCommonAnimationTrackEditor::BuildObjectBindingTrackMenu::__anon59a154272302(IMovieSceneAnimMixerItemMenuProvider& A, IMovieSceneAnimMixerItemMenuProvider& B)
```

Лямбда AST · строки 2912–2914

```
2911 Захват лямбды — []
2913 Возвращает A.GetObjectBindingAnimationMenuPriority() < B.GetObjectBindingAnimationMenuPriority()
```

<a id="sym-1064260"></a>

## UE::Sequencer::FCommonAnimationTrackEditor::BuildObjectBindingTrackMenu::__anon59a154272402

Source/Editor/MovieSceneTools/Private/TrackEditors/CommonAnimationTrackEditor.cpp, строка 2926 · function

```
UE::Sequencer::FCommonAnimationTrackEditor::BuildObjectBindingTrackMenu::__anon59a154272402(FMenuBuilder& SubMenuBuilder)
```

Лямбда AST · строки 2926–2931

```
2925 Захват лямбды — [Providers, ObjectBindings, ObjectClass]
2927 Перебор — for (IMovieSceneAnimMixerItemMenuProvider* Provider : Providers)
2929   Вызывает Provider->PopulateObjectBindingAnimationMenu(SubMenuBuilder, ObjectBindings, ObjectClass, /*bIsInsideSubmenu=*/ true)
```

<a id="sym-1064261"></a>

## UE::Sequencer::FCommonAnimationTrackEditor::BuildAddAnimationSubMenu

Source/Editor/MovieSceneTools/Private/TrackEditors/CommonAnimationTrackEditor.cpp, строка 2944 · function

```
TSharedRef<SWidget> UE::Sequencer::FCommonAnimationTrackEditor::BuildAddAnimationSubMenu(FGuid ObjectBinding,USkeleton * Skeleton,UE::Sequencer::TWeakViewModelPtr<UE::Sequencer::FViewModel> WeakViewModel)
```

AST · строки 2944–2981

```
2946 Объявляет — TViewModelPtr<FViewModel> ViewModel = WeakViewModel.Pin();
2947 Если (!ViewModel)
2949   Возвращает SNullWidget::NullWidget
2952 Объявляет — TViewModelPtr<ITrackExtension> TrackModel = ViewModel->FindAncestorOfType<ITrackExtension>(true);
2954 Если (!TrackModel)
2956   Возвращает SNullWidget::NullWidget
2959 Объявляет — UMovieSceneTrack* Track = TrackModel->GetTrack();
2961 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
2963 Объявляет — TArray<FGuid> ObjectBindings;
2964 Вызывает ObjectBindings.Add(ObjectBinding)
2967 Вызывает MenuBuilder.BeginSection(NAME_None, LOCTEXT("TimeWarp_Label", "Time Warp"))
2969 Вызывает FSequencerUtilities::MakeTimeWarpMenuEntry(MenuBuilder, WeakViewModel)
2971 Вызывает MenuBuilder.EndSection()
2974 Вызывает MenuBuilder.BeginSection(NAME_None, LOCTEXT("AddAnimation_Label", "Add Animation"))
2976 Вызывает AddAnimationSubMenu(MenuBuilder, ObjectBindings, Skeleton, Track)
2978 Вызывает MenuBuilder.EndSection()
2980 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-1064262"></a>

## UE::Sequencer::FCommonAnimationTrackEditor::BuildAnimationSubMenu

Source/Editor/MovieSceneTools/Private/TrackEditors/CommonAnimationTrackEditor.cpp, строка 2983 · function

```
TSharedRef<SWidget> UE::Sequencer::FCommonAnimationTrackEditor::BuildAnimationSubMenu(FGuid ObjectBinding,USkeleton * Skeleton,UMovieSceneTrack * Track)
```

AST · строки 2983–2993

```
2985 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
2987 Объявляет — TArray<FGuid> ObjectBindings;
2988 Вызывает ObjectBindings.Add(ObjectBinding)
2990 Вызывает AddAnimationSubMenu(MenuBuilder, ObjectBindings, Skeleton, Track)
2992 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-1064263"></a>

## UE::Sequencer::FCommonAnimationTrackEditor::ShouldFilterAsset

Source/Editor/MovieSceneTools/Private/TrackEditors/CommonAnimationTrackEditor.cpp, строка 2995 · function

```
bool UE::Sequencer::FCommonAnimationTrackEditor::ShouldFilterAsset(const FAssetData & AssetData)
```

AST · строки 2995–3011

```
2998 Если (AssetData.AssetClassPath == UAnimMontage::StaticClass()->GetClassPathName())
3000   Возвращает true
3003 Объявляет — const FString EnumString = AssetData.GetTagValueRef<FString>(GET_MEMBER_NAME_CHECKED(UAnimSequence, AdditiveAnimType));
3004 Если (EnumString.IsEmpty())
3006   Возвращает false
3009 Объявляет — UEnum* AdditiveTypeEnum = StaticEnum<EAdditiveAnimationType>();
3010 Возвращает ((EAdditiveAnimationType)AdditiveTypeEnum->GetValueByName(*EnumString) == AAT_RotationOffsetMeshSpace)
```

<a id="sym-1064264"></a>

## UE::Sequencer::FCommonAnimationTrackEditor::AddAnimationSubMenu

Source/Editor/MovieSceneTools/Private/TrackEditors/CommonAnimationTrackEditor.cpp, строка 3013 · function

```
void UE::Sequencer::FCommonAnimationTrackEditor::AddAnimationSubMenu(FMenuBuilder & MenuBuilder,TArray<FGuid> ObjectBindings,USkeleton * Skeleton,UMovieSceneTrack * Track,int32 RowIndex)
```

AST · строки 3013–3046

```
3015 Объявляет — TSharedPtr<ISequencer> SequencerPtr = GetSequencer();
3016 Объявляет — UMovieSceneSequence* Sequence = SequencerPtr.IsValid() ? SequencerPtr->GetFocusedMovieSceneSequence() : nullptr;
3018 Объявляет — FAssetPickerConfig AssetPickerConfig;
3020 Записывает в AssetPickerConfig.OnAssetSelected значение FOnAssetSelected::CreateRaw(this, &FCommonAnimationTrackEditor::OnAnimationAssetSelected, ObjectBindings, Track, RowIndex)
3021 Записывает в AssetPickerConfig.OnAssetEnterPressed значение FOnAssetEnterPressed::CreateRaw(this, &FCommonAnimationTrackEditor::OnAnimationAssetEnterPressed, ObjectBindings, Track, RowIndex)
3022 Записывает в AssetPickerConfig.bAllowNullSelection значение false
3023 Записывает в AssetPickerConfig.bAddFilterUI значение true
3024 Записывает в AssetPickerConfig.bShowTypeInColumnView значение false
3025 Записывает в AssetPickerConfig.InitialAssetViewType значение EAssetViewType::List
3026 Записывает в AssetPickerConfig.Filter.bRecursiveClasses значение true
3027 Вызывает AssetPickerConfig.Filter.ClassPaths.Add(UAnimSequenceBase::StaticClass()->GetClassPathName())
3028 Вызывает AssetPickerConfig.OnShouldFilterAsset.BindRaw(this, &FCommonAnimationTrackEditor::FilterAnimSequences, Skeleton)
3029 Записывает в AssetPickerConfig.SaveSettingsName значение TEXT("SequencerAssetPicker")
3030 Вызывает AssetPickerConfig.AdditionalReferencingAssets.Add(FAssetData(Sequence))
3033 Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::Get().LoadModuleChecked<FContentBrowserModule>(TEXT("ContentBrowser"));
3035 Объявляет — const float WidthOverride = SequencerPtr.IsValid() ? SequencerPtr->GetSequencerSettings()->GetAssetBrowserWidth() : 500.f;
3036 Объявляет — const float HeightOverride = SequencerPtr.IsValid() ? SequencerPtr->GetSequencerSettings()->GetAssetBrowserHeight() : 400.f;
3038 Объявляет — TSharedPtr<SBox> MenuEntry = SNew(SBox) .WidthOverride(WidthOverride) .HeightOverride(HeightOverride) [ ContentBrowserModule.Get().CreateAssetPicker(AssetPickerConfig) ];
3045 Вызывает MenuBuilder.AddWidget(MenuEntry.ToSharedRef(), FText::GetEmpty(), true)
```

<a id="sym-1064265"></a>

## UE::Sequencer::FCommonAnimationTrackEditor::FilterAnimSequences

Source/Editor/MovieSceneTools/Private/TrackEditors/CommonAnimationTrackEditor.cpp, строка 3048 · function

```
bool UE::Sequencer::FCommonAnimationTrackEditor::FilterAnimSequences(const FAssetData & AssetData,USkeleton * Skeleton)
```

AST · строки 3048–3061

```
3050 Если (ShouldFilterAsset(AssetData))
3052   Возвращает true
3055 Если (Skeleton && Skeleton->IsCompatibleForEditor(AssetData) == false)
3057   Возвращает true
3060 Возвращает false
```

<a id="sym-1064266"></a>

## UE::Sequencer::FCommonAnimationTrackEditor::OnAnimationAssetSelected

Source/Editor/MovieSceneTools/Private/TrackEditors/CommonAnimationTrackEditor.cpp, строка 3063 · function

```
void UE::Sequencer::FCommonAnimationTrackEditor::OnAnimationAssetSelected(const FAssetData & AssetData,TArray<FGuid> ObjectBindings,UMovieSceneTrack * Track,int32 RowIndex)
```

AST · строки 3063–3082

```
3065 Вызывает FSlateApplication::Get().DismissAllMenus()
3067 Объявляет — UObject* SelectedObject = AssetData.GetAsset();
3068 Объявляет — TSharedPtr<ISequencer> SequencerPtr = GetSequencer();
3070 Если (SelectedObject && SelectedObject->IsA(UAnimSequenceBase::StaticClass()) && SequencerPtr.IsValid())
3072   Объявляет — UAnimSequenceBase* AnimSequence = CastChecked<UAnimSequenceBase>(AssetData.GetAsset());
3074   Объявляет — const FScopedTransaction Transaction(LOCTEXT("AddAnimation_Transaction", "Add Animation"));
3076   Перебор — for (FGuid ObjectBinding : ObjectBindings)
3078     Объявляет — UObject* Object = SequencerPtr->FindSpawnedObjectOrTemplate(ObjectBinding);
3079     Вызывает AnimatablePropertyChanged(FOnKeyProperty::CreateRaw(this, &FCommonAnimationTrackEditor::AddKeyInternal, Object, AnimSequence, Track, RowIndex))
```

<a id="sym-1064267"></a>

## UE::Sequencer::FCommonAnimationTrackEditor::OnAnimationAssetEnterPressed

Source/Editor/MovieSceneTools/Private/TrackEditors/CommonAnimationTrackEditor.cpp, строка 3084 · function

```
void UE::Sequencer::FCommonAnimationTrackEditor::OnAnimationAssetEnterPressed(const TArray<FAssetData> & AssetData,TArray<FGuid> ObjectBindings,UMovieSceneTrack * Track,int32 RowIndex)
```

AST · строки 3084–3090

```
3086 Если (AssetData.Num() > 0)
3088   Вызывает OnAnimationAssetSelected(AssetData[0].GetAsset(), ObjectBindings, Track, RowIndex)
```

<a id="sym-1064268"></a>

## UE::Sequencer::FCommonAnimationTrackEditor::AddKeyInternal

Source/Editor/MovieSceneTools/Private/TrackEditors/CommonAnimationTrackEditor.cpp, строка 3093 · function

```
FKeyPropertyResult UE::Sequencer::FCommonAnimationTrackEditor::AddKeyInternal(FFrameNumber KeyTime,UObject * Object,class UAnimSequenceBase * AnimSequence,UMovieSceneTrack * Track,int32 RowIndex)
```

AST · строки 3093–3151

```
3095 Объявляет — FKeyPropertyResult KeyPropertyResult;
3097 Объявляет — FFindOrCreateHandleResult HandleResult = FindOrCreateHandleToObject( Object );
3098 Объявляет — FGuid ObjectHandle = HandleResult.Handle;
3099 Обновляет KeyPropertyResult.bHandleCreated операцией |= с HandleResult.bWasCreated
3100 Если (ObjectHandle.IsValid())
3102   Объявляет — UMovieScene* MovieScene = GetSequencer()->GetFocusedMovieSceneSequence()->GetMovieScene();
3103   Объявляет — UMovieSceneCommonAnimationTrack* SkelAnimTrack = Cast<UMovieSceneCommonAnimationTrack>(Track);
3104   Объявляет — FMovieSceneBinding* Binding = MovieScene->FindBinding(ObjectHandle);
3107   Если (!SkelAnimTrack || (Binding && !Binding->GetTracks().Contains(SkelAnimTrack)))
3109     Записывает в SkelAnimTrack значение CastChecked<UMovieSceneCommonAnimationTrack>(AddTrack(MovieScene, ObjectHandle, GetTrackClass().Get(), NAME_None), ECastCheckedType::NullAllowed)
3110     Записывает в KeyPropertyResult.bTrackCreated значение true
3113   Если (ensure(SkelAnimTrack))
3115     Вызывает SkelAnimTrack->Modify()
3117     Объявляет — UMovieSceneSkeletalAnimationSection* NewSection = Cast<UMovieSceneSkeletalAnimationSection>(SkelAnimTrack->AddNewAnimationOnRow(KeyTime, AnimSequence, RowIndex));
3118     Записывает в KeyPropertyResult.bTrackModified значение true
3119     Вызывает KeyPropertyResult.SectionsCreated.Add(NewSection)
3122     Если (USkeletalMeshComponent* SkeletalMeshComponent = AcquireSkeletalMeshFromObjectGuid(ObjectHandle, GetSequencer()))
3124       Если (TSubclassOf<UAnimInstance> AnimInstanceClass = SkeletalMeshComponent->GetAnimClass())
3126         Если (UAnimInstance* AnimInstance = AnimInstanceClass->GetDefaultObject<UAnimInstance>())
3128           Если (AnimInstance->Implements<USequencerAnimationOverride>())
3130             Объявляет — TScriptInterface<ISequencerAnimationOverride> SequencerAnimOverride = AnimInstance;
3131             Если (SequencerAnimOverride.GetObject())
3133               Объявляет — TArray<FName> SlotNameOptions = ISequencerAnimationOverride::Execute_GetSequencerAnimSlotNames(SequencerAnimOverride.GetObject());
3134               Если (SlotNameOptions.Num() > 0)
3136                 Записывает в NewSection->Params.SlotName значение SlotNameOptions[0]
3144     Вызывает GetSequencer()->EmptySelection()
3145     Вызывает GetSequencer()->SelectSection(NewSection)
3146     Вызывает GetSequencer()->ThrobSectionSelection()
3150 Возвращает KeyPropertyResult
```

<a id="sym-1064269"></a>

## UE::Sequencer::FCommonAnimationTrackEditor::BuildOutlinerEditWidget

Source/Editor/MovieSceneTools/Private/TrackEditors/CommonAnimationTrackEditor.cpp, строка 3153 · function

```
TSharedPtr<SWidget> UE::Sequencer::FCommonAnimationTrackEditor::BuildOutlinerEditWidget(const FGuid & ObjectBinding,UMovieSceneTrack * Track,const FBuildEditWidgetParams & Params)
```

AST · строки 3153–3166

```
3155 Объявляет — USkeleton* Skeleton = AcquireSkeletonFromObjectGuid(ObjectBinding, GetSequencer());
3157 Если (Skeleton)
3159   Объявляет — FOnGetContent HandleGetAddButtonContent = FOnGetContent::CreateSP(this, &FCommonAnimationTrackEditor::BuildAddAnimationSubMenu, ObjectBinding, Skeleton, Params.ViewModel.AsWeak());
3160   Возвращает UE::Sequencer::MakeAddButton(LOCTEXT("AnimationText", "Animation"), HandleGetAddButtonContent, Params.ViewModel)
3162 Иначе
3164   Возвращает TSharedPtr<SWidget>()
```

<a id="sym-1064270"></a>

## UE::Sequencer::FCommonAnimationTrackEditor::OnAllowDrop

Source/Editor/MovieSceneTools/Private/TrackEditors/CommonAnimationTrackEditor.cpp, строка 3168 · function

```
bool UE::Sequencer::FCommonAnimationTrackEditor::OnAllowDrop(const FDragDropEvent & DragDropEvent,FSequencerDragDropParams & DragDropParams)
```

AST · строки 3168–3223

```
3170 Объявляет — TSharedPtr<FDragDropOperation> Operation = DragDropEvent.GetOperation();
3172 Если (!Operation.IsValid() || !Operation->IsOfType<FAssetDragDropOp>() )
3174   Возвращает false
3177 Если (!DragDropParams.TargetObjectGuid.IsValid())
3179   Возвращает false
3182 Объявляет — TSharedPtr<ISequencer> SequencerPtr = GetSequencer();
3183 Если (!SequencerPtr)
3185   Возвращает false
3188 Объявляет — UMovieSceneSequence* FocusedSequence = SequencerPtr->GetFocusedMovieSceneSequence();
3189 Если (!FocusedSequence)
3191   Возвращает false
3194 Объявляет — TArray<USkeletalMeshComponent*> SkeletalMeshComponents = AcquireSkeletalMeshComponentsFromObjectGuid(DragDropParams.TargetObjectGuid, SequencerPtr, false);
3196 Объявляет — TSharedPtr<FAssetDragDropOp> DragDropOp = StaticCastSharedPtr<FAssetDragDropOp>( Operation );
3198 Перебор — for (const FAssetData& AssetData : DragDropOp->GetAssets())
3200   Если (!MovieSceneToolHelpers::IsValidAsset(FocusedSequence, AssetData))
3202     Переходит к следующей итерации — continue;
3205   Объявляет — UAnimSequenceBase* AnimSequence = Cast<UAnimSequenceBase>(AssetData.GetAsset());
3207   Объявляет — const bool bValidAnimSequence = AnimSequence && AnimSequence->CanBeUsedInComposition();
3209   Перебор — for (USkeletalMeshComponent* SkeletalMeshComponent : SkeletalMeshComponents)
3211     Объявляет — USkeleton* Skeleton = GetSkeletonFromComponent(SkeletalMeshComponent);
3212     Если (bValidAnimSequence && Skeleton && Skeleton->IsCompatibleForEditor(AnimSequence->GetSkeleton()))
3214       Объявляет — FFrameRate TickResolution = SequencerPtr->GetFocusedTickResolution();
3215       Объявляет — FFrameNumber LengthInFrames = TickResolution.AsFrameNumber(AnimSequence->GetPlayLength());
3216       Записывает в DragDropParams.FrameRange значение TRange<FFrameNumber>(DragDropParams.FrameNumber, DragDropParams.FrameNumber + LengthInFrames)
3217       Возвращает true
3222 Возвращает false
```

<a id="sym-1064271"></a>

## UE::Sequencer::FCommonAnimationTrackEditor::OnDrop

Source/Editor/MovieSceneTools/Private/TrackEditors/CommonAnimationTrackEditor.cpp, строка 3226 · function

```
FReply UE::Sequencer::FCommonAnimationTrackEditor::OnDrop(const FDragDropEvent & DragDropEvent,const FSequencerDragDropParams & DragDropParams)
```

AST · строки 3226–3289

```
3228 Объявляет — TSharedPtr<FDragDropOperation> Operation = DragDropEvent.GetOperation();
3230 Если (!Operation.IsValid() || !Operation->IsOfType<FAssetDragDropOp>() )
3232   Возвращает FReply::Unhandled()
3235 Если (!DragDropParams.TargetObjectGuid.IsValid())
3237   Возвращает FReply::Unhandled()
3240 Объявляет — TSharedPtr<ISequencer> SequencerPtr = GetSequencer();
3241 Если (!SequencerPtr)
3243   Возвращает FReply::Unhandled()
3246 Объявляет — UMovieSceneSequence* FocusedSequence = SequencerPtr->GetFocusedMovieSceneSequence();
3247 Если (!FocusedSequence)
3249   Возвращает FReply::Unhandled()
3252 Объявляет — TArray<USkeletalMeshComponent*> SkeletalMeshComponents = AcquireSkeletalMeshComponentsFromObjectGuid(DragDropParams.TargetObjectGuid, SequencerPtr, false);
3254 Объявляет — const FScopedTransaction Transaction(LOCTEXT("DropAssets", "Drop Assets"));
3256 Объявляет — TSharedPtr<FAssetDragDropOp> DragDropOp = StaticCastSharedPtr<FAssetDragDropOp>( Operation );
3258 Вызывает FMovieSceneTrackEditor::BeginKeying(DragDropParams.FrameNumber)
3260 Объявляет — bool bAnyDropped = false;
3261 Перебор — for (const FAssetData& AssetData : DragDropOp->GetAssets())
3263   Если (!MovieSceneToolHelpers::IsValidAsset(FocusedSequence, AssetData))
3265     Переходит к следующей итерации — continue;
3268   Объявляет — UAnimSequenceBase* AnimSequence = Cast<UAnimSequenceBase>(AssetData.GetAsset());
3269   Объявляет — const bool bValidAnimSequence = AnimSequence && AnimSequence->CanBeUsedInComposition();
3271   Перебор — for (USkeletalMeshComponent* SkeletalMeshComponent : SkeletalMeshComponents)
3273     Объявляет — USkeleton* Skeleton = GetSkeletonFromComponent(SkeletalMeshComponent);
3275     Если (bValidAnimSequence && Skeleton && Skeleton->IsCompatibleForEditor(AnimSequence->GetSkeleton()))
3277       Объявляет — UObject* BoundObject = SequencerPtr.IsValid() ? SequencerPtr->FindSpawnedObjectOrTemplate(DragDropParams.TargetObjectGuid) : nullptr;
3279       Вызывает AnimatablePropertyChanged( FOnKeyProperty::CreateRaw(this, &FCommonAnimationTrackEditor::AddKeyInternal, BoundObject, AnimSequence, DragDropParams.Track.Get(), DragDropParams.RowIndex))
3281       Записывает в bAnyDropped значение true
3286 Вызывает FMovieSceneTrackEditor::EndKeying()
3288 Возвращает bAnyDropped ? FReply::Handled() : FReply::Unhandled()
```

<a id="sym-1064272"></a>

## FCustomPrimitiveDataTrackEditor::FCustomPrimitiveDataTrackEditor

Source/Editor/MovieSceneTools/Private/TrackEditors/CustomPrimitiveDataTrackEditor.cpp, строка 27 · function

```
FCustomPrimitiveDataTrackEditor::FCustomPrimitiveDataTrackEditor(TSharedRef<ISequencer> InSequencer)
```

AST · строки 27–30

```
28 Инициализирует — : FMovieSceneTrackEditor(InSequencer)
29 Пустое тело функции.
```

<a id="sym-1064273"></a>

## FCustomPrimitiveDataTrackEditor::MakeSectionInterface

Source/Editor/MovieSceneTools/Private/TrackEditors/CustomPrimitiveDataTrackEditor.cpp, строка 32 · function

```
TSharedRef<ISequencerSection> FCustomPrimitiveDataTrackEditor::MakeSectionInterface(UMovieSceneSection & SectionObject,UMovieSceneTrack & Track,FGuid ObjectBinding)
```

AST · строки 32–38

```
34 Объявляет — UMovieSceneCustomPrimitiveDataSection* CustomPrimitiveDataSection = Cast<UMovieSceneCustomPrimitiveDataSection>(&SectionObject);
35 Вызывает checkf(CustomPrimitiveDataSection != nullptr, TEXT("Unsupported section type."))
37 Возвращает MakeShareable(new FParameterSection(*CustomPrimitiveDataSection, GetSequencer()))
```

<a id="sym-1064274"></a>

## FCustomPrimitiveDataTrackEditor::GetDisplayName

Source/Editor/MovieSceneTools/Private/TrackEditors/CustomPrimitiveDataTrackEditor.cpp, строка 40 · function

```
FText FCustomPrimitiveDataTrackEditor::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "CustomPrimitiveDataTrackEditor_DisplayName", "Custom Primitive Data". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–43

```
42 Возвращает LOCTEXT("CustomPrimitiveDataTrackEditor_DisplayName", "Custom Primitive Data")
```

<a id="sym-1064275"></a>

## FCustomPrimitiveDataTrackEditor::BuildOutlinerEditWidget

Source/Editor/MovieSceneTools/Private/TrackEditors/CustomPrimitiveDataTrackEditor.cpp, строка 45 · function

```
TSharedPtr<SWidget> FCustomPrimitiveDataTrackEditor::BuildOutlinerEditWidget(const FGuid & ObjectBinding,UMovieSceneTrack * Track,const FBuildEditWidgetParams & Params)
```

AST · строки 45–51

```
47 Объявляет — UMovieSceneCustomPrimitiveDataTrack* CPDTrack = Cast<UMovieSceneCustomPrimitiveDataTrack>(Track);
48 Объявляет — FOnGetContent MenuContent = FOnGetContent::CreateSP(this, &FCustomPrimitiveDataTrackEditor::OnGetAddMenuContent, ObjectBinding, CPDTrack, Params.TrackInsertRowIndex);
50 Возвращает UE::Sequencer::MakeAddButton(LOCTEXT("AddParameterButton", "Parameter"), MenuContent, Params.ViewModel)
```

<a id="sym-1064276"></a>

## FCustomPrimitiveDataTrackEditor::OnGetAddMenuContent

Source/Editor/MovieSceneTools/Private/TrackEditors/CustomPrimitiveDataTrackEditor.cpp, строка 54 · function

```
TSharedRef<SWidget> FCustomPrimitiveDataTrackEditor::OnGetAddMenuContent(FGuid ObjectBinding,UMovieSceneCustomPrimitiveDataTrack * CPDTrack,int32 TrackInsertRowIndex)
```

AST · строки 54–77

```
58 Объявляет — const FMovieSceneBlendTypeField SupportedBlendTypes = CPDTrack->GetSupportedBlendTypes();
60 Если (SupportedBlendTypes.Num() > 1)
62   Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
64   Объявляет — TWeakPtr<ISequencer> WeakSequencer = GetSequencer();
65   Вызывает FSequencerUtilities::PopulateMenu_CreateNewSection(MenuBuilder, TrackInsertRowIndex, CPDTrack, WeakSequencer)
67   Вызывает MenuBuilder.AddSeparator()
69   Вызывает OnBuildAddParameterMenu(MenuBuilder, ObjectBinding, CPDTrack)
71   Возвращает MenuBuilder.MakeWidget()
73 Иначе
75   Возвращает OnGetAddParameterMenuContent(ObjectBinding, CPDTrack)
```

<a id="sym-1064277"></a>

## FCustomPrimitiveDataTrackEditor::OnGetAddParameterMenuContent

Source/Editor/MovieSceneTools/Private/TrackEditors/CustomPrimitiveDataTrackEditor.cpp, строка 79 · function

```
TSharedRef<SWidget> FCustomPrimitiveDataTrackEditor::OnGetAddParameterMenuContent(FGuid ObjectBinding,UMovieSceneCustomPrimitiveDataTrack * CPDTrack)
```

AST · строки 79–85

```
81 Объявляет — FMenuBuilder AddParameterMenuBuilder(true, nullptr);
83 Вызывает OnBuildAddParameterMenu(AddParameterMenuBuilder, ObjectBinding, CPDTrack)
84 Возвращает AddParameterMenuBuilder.MakeWidget()
```

<a id="sym-1064278"></a>

## FCustomPrimitiveDataTrackEditor::OnBuildAddParameterMenu

Source/Editor/MovieSceneTools/Private/TrackEditors/CustomPrimitiveDataTrackEditor.cpp, строка 87 · function

```
void FCustomPrimitiveDataTrackEditor::OnBuildAddParameterMenu(FMenuBuilder & MenuBuilder,FGuid ObjectBinding,UMovieSceneCustomPrimitiveDataTrack * CPDTrack)
```

AST · строки 87–321

```
89 Вызывает check(CPDTrack)
91 Объявляет — UObject* Object = GetSequencer()->FindSpawnedObjectOrTemplate(ObjectBinding);
92 Если (!Object)
94   Завершает вызов без значения
97 Объявляет — UPrimitiveComponent* Component = Cast<UPrimitiveComponent>(Object);
98 Если (!Component)
100   Завершает вызов без значения
103 Объявляет — auto OnStartIndexChanged = [this](int32 NewValue) { StartIndex = NewValue; };
107 Объявляет — FGetStartIndexDelegate GetStartIndex = [this]() { return StartIndex; };
109 Объявляет — TSortedMap<uint8, TArray<FCustomPrimitiveDataMaterialParametersData>> CPDData;
110 Вызывает CPDTrack->GetCPDMaterialData(*GetSequencer(), ObjectBinding, GetSequencer()->GetFocusedTemplateID(), CPDData)
111 Если (!CPDData.IsEmpty())
113   Объявляет — auto GetMaterialParameterLayerName = [](const FMaterialLayersFunctions& Layers, const FMaterialParameterInfo& InParameterInfo) { FString LayerName; if (Layers.EditorOnly.LayerNames.IsValidIndex(InParameterInfo.Index)) { LayerName = Layers.GetLayerName(InParameterInfo.Index).ToString(); } return LayerName; };
122   Объявляет — auto GetMaterialParameterAssetName = [](const FMaterialLayersFunctions& Layers, const FMaterialParameterInfo& InParameterInfo) { FString AssetName; if (InParameterInfo.Association == EMaterialParameterAssociation::LayerParameter && Layers.Layers.IsValidIndex(InParameterInfo.Index)) { AssetName = Layers.Layers[InParameterInfo.Index]->GetName(); } else if (InParameterInfo.Association == EMaterialParameterAssociation::BlendParameter && Layers.Blends.IsValidIndex(InParameterInfo.Index)) { AssetName = Layers.Blends[InParameterInfo.Index]->GetName(); } return AssetName; };
136   Объявляет — auto GetMaterialParameterDisplayName = [](const FMaterialParameterInfo& InParameterInfo, const FString& InMaterialName, const FString& InLayerName, const FString& InAssetName, uint8 CPDIndex) { FText DisplayName = FText::Format(LOCTEXT("MaterialAndParameterDisplayName", "{0} (Index: {1}, Asset: {2})"), FText::FromName(InParameterInfo.Name), FText::AsNumber(CPDIndex), FText::FromString(InMaterialName)); if (!InLayerName.IsEmpty() && !InAssetName.IsEmpty()) { DisplayName = FText::Format(LOCTEXT("MaterialParameterDisplayName", "{0} (Index: {1}, Asset: {2}.{3}.{4})"), FText::FromName(InParameterInfo.Name), FText::AsNumber(CPDIndex), FText::FromString(InMaterialName), FText::FromString(InLayerName), FText::FromString(InAssetName)); } return DisplayName; };
151   Вызывает MenuBuilder.BeginSection("UsedInMaterials", LOCTEXT("CustomPrimitiveDataFromMaterialParameters", "Used In Material Parameters"))
153   Перебор — for (const auto& CPDDataMapEntry : CPDData)
155     Объявляет — uint8 CPDIndex = CPDDataMapEntry.Key;
157     Объявляет — FGetStartIndexDelegate GetCPDIndex = [CPDIndex] { return CPDIndex; };
158     Перебор — for (const FCustomPrimitiveDataMaterialParametersData& Data : CPDDataMapEntry.Value)
160       Объявляет — FString MaterialName = Data.MaterialAsset.IsValid() ? Data.MaterialAsset->GetName() : FString();
161       Объявляет — FMaterialLayersFunctions Layers;
162       Если (Data.MaterialAsset.IsValid())
164         Вызывает Data.MaterialAsset->GetMaterialLayers(Layers)
166       Объявляет — FString LayerName = GetMaterialParameterLayerName(Layers, Data.ParameterInfo);
167       Объявляет — FString AssetName = GetMaterialParameterAssetName(Layers, Data.ParameterInfo);
168       Объявляет — FText DisplayName = GetMaterialParameterDisplayName(Data.ParameterInfo, MaterialName, LayerName, AssetName, CPDIndex);
170       Если (Data.MaterialParameterType == EMaterialParameterType::Vector)
172         Вызывает MenuBuilder.AddMenuEntry( DisplayName, TAttribute<FText>::CreateLambda([this, CPDTrack, GetCPDIndex]() { if (CanAddParameter(CPDTrack, GetCPDIndex, 4)) { return FText::Format(LOCTEXT("CustomPrimitiveDataMaterialTooltipVector", "Add a track for this vector/color parameter starting at index {0}"), FText::AsNumber(GetCPDIndex())); } else { return FText::Format(LOCTEXT("CustomPrimitiveDataMaterialTooltipVectorInvalid", "Can't add a vector/color parameter starting at index {0} as it overlaps with other parameters using that index."), FText::AsNumber(GetCPDIndex())); } }), FSlateIcon(), FUIAction( FExecuteAction::CreateRaw(this, &FCustomPrimitiveDataTrackEditor::AddColorParameter, Component, CPDTrack, GetCPDIndex), FCanExecuteAction::CreateRaw(this, &FCustomPrimitiveDataTrackEditor::CanAddParameter, CPDTrack, GetCPDIndex, 4)) )
191       Иначе
193         Вызывает MenuBuilder.AddMenuEntry( DisplayName, TAttribute<FText>::CreateLambda([this, CPDTrack, GetCPDIndex]() { if (CanAddParameter(CPDTrack, GetCPDIndex, 1)) { return FText::Format(LOCTEXT("CustomPrimitiveDataMaterialTooltipScalar", "Add a track for this scalar parameter starting at index {0}"), FText::AsNumber(GetCPDIndex())); } else { return FText::Format(LOCTEXT("CustomPrimitiveDataMaterialTooltipScalarInvalid", "Can't add a scalar starting at index {0} as it overlaps with other parameters using that index."), FText::AsNumber(GetCPDIndex())); } }), FSlateIcon(), FUIAction( FExecuteAction::CreateRaw(this, &FCustomPrimitiveDataTrackEditor::AddScalarParameter, Component, CPDTrack, GetCPDIndex), FCanExecuteAction::CreateRaw(this, &FCustomPrimitiveDataTrackEditor::CanAddParameter, CPDTrack, GetCPDIndex, 1)) )
215   Вызывает MenuBuilder.EndSection()
217 Вызывает MenuBuilder.BeginSection("FromStartIndex", LOCTEXT("CustomPrimitiveDataFromStartIndex", "From Start Index"))
219 Вызывает MenuBuilder.AddWidget( SNew(SHorizontalBox) + SHorizontalBox::Slot() [ SNew(SSpacer) ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(SBox) .WidthOverride(50.f) [ SNew(SSpinBox<int32>) .Style(&FAppStyle::GetWidgetStyle<FSpinBoxStyle>("Sequencer.HyperlinkSpinBox")) .OnValueCommitted_Lambda([=](int32 Value, ETextCommit::Type CommitType) { OnStartIndexChanged(Value); }) .OnValueChanged_Lambda(OnStartIndexChanged) .MinValue(0) .MaxValue(35) .Value_Lambda([=]() -> int32 { return GetStartIndex(); }) ] ], LOCTEXT("StartIndexText", "Custom Primitive Data Start Index") )
244 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("CustomPrimitiveDataScalar", "Scalar Parameter"), TAttribute<FText>::CreateLambda([this, CPDTrack, GetStartIndex]() { if (CanAddParameter(CPDTrack, GetStartIndex, 1)) { return FText::Format(LOCTEXT("CustomPrimitiveDataNewMaterialTooltipScalar", "Add a track for a new scalar parameter starting at index {0}"), FText::AsNumber(StartIndex)); } else { return FText::Format(LOCTEXT("CustomPrimitiveDataNewMaterialTooltipScalarInvalid", "Can't add a scalar parameter starting at index {0} as it overlaps with other parameters using that index."), FText::AsNumber(StartIndex)); } }), FSlateIcon(), FUIAction( FExecuteAction::CreateRaw(this, &FCustomPrimitiveDataTrackEditor::AddScalarParameter, Component, CPDTrack, GetStartIndex), FCanExecuteAction::CreateRaw(this, &FCustomPrimitiveDataTrackEditor::CanAddParameter, CPDTrack, GetStartIndex, 1)) )
263 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("CustomPrimitiveDataVector2D", "Vector2D Parameter"), TAttribute<FText>::CreateLambda([this, CPDTrack, GetStartIndex]() { if (CanAddParameter(CPDTrack, GetStartIndex, 2)) { return FText::Format(LOCTEXT("CustomPrimitiveDataNewMaterialTooltipVector2D", "Add a track for a new Vector2D parameter starting at index {0}"), FText::AsNumber(StartIndex)); } else { return FText::Format(LOCTEXT("CustomPrimitiveDataNewMaterialTooltipVector2DInvalid", "Can't add a Vector2D parameter starting at index {0} as it overlaps with other parameters using that index."), FText::AsNumber(StartIndex)); } }), FSlateIcon(), FUIAction( FExecuteAction::CreateRaw(this, &FCustomPrimitiveDataTrackEditor::AddVector2DParameter, Component, CPDTrack, GetStartIndex), FCanExecuteAction::CreateRaw(this, &FCustomPrimitiveDataTrackEditor::CanAddParameter, CPDTrack, GetStartIndex, 2)) )
282 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("CustomPrimitiveDataVector", "Vector Parameter"), TAttribute<FText>::CreateLambda([this, CPDTrack, GetStartIndex]() { if (CanAddParameter(CPDTrack, GetStartIndex, 3)) { return FText::Format(LOCTEXT("CustomPrimitiveDataNewMaterialTooltipVector", "Add a track for a new Vector parameter starting at index {0}"), FText::AsNumber(StartIndex)); } else { return FText::Format(LOCTEXT("CustomPrimitiveDataNewMaterialTooltipVectorInvalid", "Can't add a Vector parameter starting at index {0} as it overlaps with other parameters using that index."), FText::AsNumber(StartIndex)); } }), FSlateIcon(), FUIAction( FExecuteAction::CreateRaw(this, &FCustomPrimitiveDataTrackEditor::AddVectorParameter, Component, CPDTrack, GetStartIndex), FCanExecuteAction::CreateRaw(this, &FCustomPrimitiveDataTrackEditor::CanAddParameter, CPDTrack, GetStartIndex, 3)) )
301 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("CustomPrimitiveDataColor", "Color Parameter"), TAttribute<FText>::CreateLambda([this, CPDTrack, GetStartIndex]() { if (CanAddParameter(CPDTrack, GetStartIndex, 4)) { return FText::Format(LOCTEXT("CustomPrimitiveDataNewMaterialTooltipColor", "Add a track for a new color parameter starting at index {0}"), FText::AsNumber(StartIndex)); } else { return FText::Format(LOCTEXT("CustomPrimitiveDataNewMaterialTooltipVectorColorInvalid", "Can't add a color parameter starting at index {0} as it overlaps with other parameters using that index."), FText::AsNumber(StartIndex)); } }), FSlateIcon(), FUIAction( FExecuteAction::CreateRaw(this, &FCustomPrimitiveDataTrackEditor::AddColorParameter, Component, CPDTrack, GetStartIndex), FCanExecuteAction::CreateRaw(this, &FCustomPrimitiveDataTrackEditor::CanAddParameter, CPDTrack, GetStartIndex, 4)) )
320 Вызывает MenuBuilder.EndSection()
```

<a id="sym-1064279"></a>

## FCustomPrimitiveDataTrackEditor::OnBuildAddParameterMenu::__anona6a0d88c0102

Source/Editor/MovieSceneTools/Private/TrackEditors/CustomPrimitiveDataTrackEditor.cpp, строка 104 · function

```
FCustomPrimitiveDataTrackEditor::OnBuildAddParameterMenu::__anona6a0d88c0102(int32 NewValue)
```

Лямбда AST · строки 104–106

```
103 Захват лямбды — [this]
105 Записывает в StartIndex значение NewValue
```

<a id="sym-1064280"></a>

## FCustomPrimitiveDataTrackEditor::OnBuildAddParameterMenu::__anona6a0d88c0202

Source/Editor/MovieSceneTools/Private/TrackEditors/CustomPrimitiveDataTrackEditor.cpp, строка 107 · function

```
FCustomPrimitiveDataTrackEditor::OnBuildAddParameterMenu::__anona6a0d88c0202()
```

Лямбда AST · строки 107–107

```
107 Захват лямбды — [this]
107 Возвращает StartIndex
```

<a id="sym-1064281"></a>

## FCustomPrimitiveDataTrackEditor::OnBuildAddParameterMenu::__anona6a0d88c0302

Source/Editor/MovieSceneTools/Private/TrackEditors/CustomPrimitiveDataTrackEditor.cpp, строка 114 · function

```
FCustomPrimitiveDataTrackEditor::OnBuildAddParameterMenu::__anona6a0d88c0302(const FMaterialLayersFunctions& Layers, const FMaterialParameterInfo& InParameterInfo)
```

Лямбда AST · строки 114–121

```
113 Захват лямбды — []
115 Объявляет — FString LayerName;
116 Если (Layers.EditorOnly.LayerNames.IsValidIndex(InParameterInfo.Index))
118   Записывает в LayerName значение Layers.GetLayerName(InParameterInfo.Index).ToString()
120 Возвращает LayerName
```

<a id="sym-1064282"></a>

## FCustomPrimitiveDataTrackEditor::OnBuildAddParameterMenu::__anona6a0d88c0402

Source/Editor/MovieSceneTools/Private/TrackEditors/CustomPrimitiveDataTrackEditor.cpp, строка 123 · function

```
FCustomPrimitiveDataTrackEditor::OnBuildAddParameterMenu::__anona6a0d88c0402(const FMaterialLayersFunctions& Layers, const FMaterialParameterInfo& InParameterInfo)
```

Лямбда AST · строки 123–134

```
122 Захват лямбды — []
124 Объявляет — FString AssetName;
125 Если (InParameterInfo.Association == EMaterialParameterAssociation::LayerParameter && Layers.Layers.IsValidIndex(InParameterInfo.Index))
127   Записывает в AssetName значение Layers.Layers[InParameterInfo.Index]->GetName()
129 Иначе
129   Если (InParameterInfo.Association == EMaterialParameterAssociation::BlendParameter && Layers.Blends.IsValidIndex(InParameterInfo.Index))
131     Записывает в AssetName значение Layers.Blends[InParameterInfo.Index]->GetName()
133 Возвращает AssetName
```

<a id="sym-1064283"></a>

## FCustomPrimitiveDataTrackEditor::OnBuildAddParameterMenu::__anona6a0d88c0502

Source/Editor/MovieSceneTools/Private/TrackEditors/CustomPrimitiveDataTrackEditor.cpp, строка 137 · function

```
FCustomPrimitiveDataTrackEditor::OnBuildAddParameterMenu::__anona6a0d88c0502(const FMaterialParameterInfo& InParameterInfo, const FString& InMaterialName, const FString& InLayerName, const FString& InAssetName, uint8 CPDIndex)
```

Лямбда AST · строки 137–149

```
136 Захват лямбды — []
138 Объявляет — FText DisplayName = FText::Format(LOCTEXT("MaterialAndParameterDisplayName", "{0} (Index: {1}, Asset: {2})"), FText::FromName(InParameterInfo.Name), FText::AsNumber(CPDIndex), FText::FromString(InMaterialName));
139 Если (!InLayerName.IsEmpty() && !InAssetName.IsEmpty())
141   Записывает в DisplayName значение FText::Format(LOCTEXT("MaterialParameterDisplayName", "{0} (Index: {1}, Asset: {2}.{3}.{4})"), FText::FromName(InParameterInfo.Name), FText::AsNumber(CPDIndex), FText::FromString(InMaterialName), FText::FromString(InLayerName), FText::FromString(InAssetName))
148 Возвращает DisplayName
```

<a id="sym-1064284"></a>

## FCustomPrimitiveDataTrackEditor::OnBuildAddParameterMenu::__anona6a0d88c0602

Source/Editor/MovieSceneTools/Private/TrackEditors/CustomPrimitiveDataTrackEditor.cpp, строка 157 · function

```
FCustomPrimitiveDataTrackEditor::OnBuildAddParameterMenu::__anona6a0d88c0602
```

Лямбда AST · строки 157–157

```
157 Захват лямбды — [CPDIndex]
157 Возвращает CPDIndex
```

<a id="sym-1064285"></a>

## FCustomPrimitiveDataTrackEditor::OnBuildAddParameterMenu::__anona6a0d88c0702

Source/Editor/MovieSceneTools/Private/TrackEditors/CustomPrimitiveDataTrackEditor.cpp, строка 175 · function

```
FCustomPrimitiveDataTrackEditor::OnBuildAddParameterMenu::__anona6a0d88c0702()
```

Лямбда AST · строки 175–184

```
174 Захват лямбды — [this, CPDTrack, GetCPDIndex]
176 Если (CanAddParameter(CPDTrack, GetCPDIndex, 4))
178   Возвращает FText::Format(LOCTEXT("CustomPrimitiveDataMaterialTooltipVector", "Add a track for this vector/color parameter starting at index {0}"), FText::AsNumber(GetCPDIndex()))
180 Иначе
182   Возвращает FText::Format(LOCTEXT("CustomPrimitiveDataMaterialTooltipVectorInvalid", "Can't add a vector/color parameter starting at index {0} as it overlaps with other parameters using that index."), FText::AsNumber(GetCPDIndex()))
```

<a id="sym-1064286"></a>

## FCustomPrimitiveDataTrackEditor::OnBuildAddParameterMenu::__anona6a0d88c0802

Source/Editor/MovieSceneTools/Private/TrackEditors/CustomPrimitiveDataTrackEditor.cpp, строка 196 · function

```
FCustomPrimitiveDataTrackEditor::OnBuildAddParameterMenu::__anona6a0d88c0802()
```

Лямбда AST · строки 196–205

```
195 Захват лямбды — [this, CPDTrack, GetCPDIndex]
197 Если (CanAddParameter(CPDTrack, GetCPDIndex, 1))
199   Возвращает FText::Format(LOCTEXT("CustomPrimitiveDataMaterialTooltipScalar", "Add a track for this scalar parameter starting at index {0}"), FText::AsNumber(GetCPDIndex()))
201 Иначе
203   Возвращает FText::Format(LOCTEXT("CustomPrimitiveDataMaterialTooltipScalarInvalid", "Can't add a scalar starting at index {0} as it overlaps with other parameters using that index."), FText::AsNumber(GetCPDIndex()))
```

<a id="sym-1064287"></a>

## FCustomPrimitiveDataTrackEditor::OnBuildAddParameterMenu::__anona6a0d88c0902

Source/Editor/MovieSceneTools/Private/TrackEditors/CustomPrimitiveDataTrackEditor.cpp, строка 233 · function

```
FCustomPrimitiveDataTrackEditor::OnBuildAddParameterMenu::__anona6a0d88c0902(int32 Value, ETextCommit::Type CommitType)
```

Лямбда AST · строки 233–233

```
233 Захват лямбды — [=]
233 Вызывает OnStartIndexChanged(Value)
```

<a id="sym-1064288"></a>

## FCustomPrimitiveDataTrackEditor::OnBuildAddParameterMenu::__anona6a0d88c0a02

Source/Editor/MovieSceneTools/Private/TrackEditors/CustomPrimitiveDataTrackEditor.cpp, строка 237 · function

```
int32 FCustomPrimitiveDataTrackEditor::OnBuildAddParameterMenu::__anona6a0d88c0a02()
```

Лямбда AST · строки 237–237

```
237 Захват лямбды — [=]
237 Возвращает GetStartIndex()
```

<a id="sym-1064289"></a>

## FCustomPrimitiveDataTrackEditor::OnBuildAddParameterMenu::__anona6a0d88c0b02

Source/Editor/MovieSceneTools/Private/TrackEditors/CustomPrimitiveDataTrackEditor.cpp, строка 247 · function

```
FCustomPrimitiveDataTrackEditor::OnBuildAddParameterMenu::__anona6a0d88c0b02()
```

Лямбда AST · строки 247–256

```
246 Захват лямбды — [this, CPDTrack, GetStartIndex]
248 Если (CanAddParameter(CPDTrack, GetStartIndex, 1))
250   Возвращает FText::Format(LOCTEXT("CustomPrimitiveDataNewMaterialTooltipScalar", "Add a track for a new scalar parameter starting at index {0}"), FText::AsNumber(StartIndex))
252 Иначе
254   Возвращает FText::Format(LOCTEXT("CustomPrimitiveDataNewMaterialTooltipScalarInvalid", "Can't add a scalar parameter starting at index {0} as it overlaps with other parameters using that index."), FText::AsNumber(StartIndex))
```

<a id="sym-1064290"></a>

## FCustomPrimitiveDataTrackEditor::OnBuildAddParameterMenu::__anona6a0d88c0c02

Source/Editor/MovieSceneTools/Private/TrackEditors/CustomPrimitiveDataTrackEditor.cpp, строка 266 · function

```
FCustomPrimitiveDataTrackEditor::OnBuildAddParameterMenu::__anona6a0d88c0c02()
```

Лямбда AST · строки 266–275

```
265 Захват лямбды — [this, CPDTrack, GetStartIndex]
267 Если (CanAddParameter(CPDTrack, GetStartIndex, 2))
269   Возвращает FText::Format(LOCTEXT("CustomPrimitiveDataNewMaterialTooltipVector2D", "Add a track for a new Vector2D parameter starting at index {0}"), FText::AsNumber(StartIndex))
271 Иначе
273   Возвращает FText::Format(LOCTEXT("CustomPrimitiveDataNewMaterialTooltipVector2DInvalid", "Can't add a Vector2D parameter starting at index {0} as it overlaps with other parameters using that index."), FText::AsNumber(StartIndex))
```

<a id="sym-1064291"></a>

## FCustomPrimitiveDataTrackEditor::OnBuildAddParameterMenu::__anona6a0d88c0d02

Source/Editor/MovieSceneTools/Private/TrackEditors/CustomPrimitiveDataTrackEditor.cpp, строка 285 · function

```
FCustomPrimitiveDataTrackEditor::OnBuildAddParameterMenu::__anona6a0d88c0d02()
```

Лямбда AST · строки 285–294

```
284 Захват лямбды — [this, CPDTrack, GetStartIndex]
286 Если (CanAddParameter(CPDTrack, GetStartIndex, 3))
288   Возвращает FText::Format(LOCTEXT("CustomPrimitiveDataNewMaterialTooltipVector", "Add a track for a new Vector parameter starting at index {0}"), FText::AsNumber(StartIndex))
290 Иначе
292   Возвращает FText::Format(LOCTEXT("CustomPrimitiveDataNewMaterialTooltipVectorInvalid", "Can't add a Vector parameter starting at index {0} as it overlaps with other parameters using that index."), FText::AsNumber(StartIndex))
```

<a id="sym-1064292"></a>

## FCustomPrimitiveDataTrackEditor::OnBuildAddParameterMenu::__anona6a0d88c0e02

Source/Editor/MovieSceneTools/Private/TrackEditors/CustomPrimitiveDataTrackEditor.cpp, строка 304 · function

```
FCustomPrimitiveDataTrackEditor::OnBuildAddParameterMenu::__anona6a0d88c0e02()
```

Лямбда AST · строки 304–313

```
303 Захват лямбды — [this, CPDTrack, GetStartIndex]
305 Если (CanAddParameter(CPDTrack, GetStartIndex, 4))
307   Возвращает FText::Format(LOCTEXT("CustomPrimitiveDataNewMaterialTooltipColor", "Add a track for a new color parameter starting at index {0}"), FText::AsNumber(StartIndex))
309 Иначе
311   Возвращает FText::Format(LOCTEXT("CustomPrimitiveDataNewMaterialTooltipVectorColorInvalid", "Can't add a color parameter starting at index {0} as it overlaps with other parameters using that index."), FText::AsNumber(StartIndex))
```

<a id="sym-1064293"></a>

## FCustomPrimitiveDataTrackEditor::AddScalarParameter

Source/Editor/MovieSceneTools/Private/TrackEditors/CustomPrimitiveDataTrackEditor.cpp, строка 324 · function

```
void FCustomPrimitiveDataTrackEditor::AddScalarParameter(UPrimitiveComponent * Component,UMovieSceneCustomPrimitiveDataTrack * CPDTrack,FGetStartIndexDelegate GetStartIndexDelegate)
```

AST · строки 324–340

```
326 Объявляет — FFrameNumber KeyTime = GetTimeForKey();
328 Объявляет — const FScopedTransaction Transaction(LOCTEXT("AddScalarParameter", "Add scalar parameter"));
329 Объявляет — float ParameterValue = 0.0f;
330 Объявляет — const TArray<float>& CustomPrimitiveData = Component->GetCustomPrimitiveData().Data;
331 Объявляет — uint8 PrimitiveDataIndex = GetStartIndexDelegate();
332 Если (CustomPrimitiveData.IsValidIndex(PrimitiveDataIndex))
334   Записывает в ParameterValue значение CustomPrimitiveData[PrimitiveDataIndex]
336 Вызывает CPDTrack->Modify()
337 Вызывает CPDTrack->AddScalarParameterKey(PrimitiveDataIndex, KeyTime, ParameterValue, GetSequencer()->GetKeyInterpolation())
339 Вызывает GetSequencer()->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::MovieSceneStructureItemAdded)
```

<a id="sym-1064294"></a>

## FCustomPrimitiveDataTrackEditor::AddVector2DParameter

Source/Editor/MovieSceneTools/Private/TrackEditors/CustomPrimitiveDataTrackEditor.cpp, строка 342 · function

```
void FCustomPrimitiveDataTrackEditor::AddVector2DParameter(UPrimitiveComponent * Component,UMovieSceneCustomPrimitiveDataTrack * CPDTrack,FGetStartIndexDelegate GetStartIndexDelegate)
```

AST · строки 342–359

```
344 Объявляет — FFrameNumber KeyTime = GetTimeForKey();
346 Объявляет — const FScopedTransaction Transaction(LOCTEXT("AddVector2DParameter", "Add Vector2D parameter"));
347 Объявляет — FVector2D ParameterValue = FVector2D(0.0f, 0.0f);
348 Объявляет — const TArray<float>& CustomPrimitiveData = Component->GetCustomPrimitiveData().Data;
349 Объявляет — uint8 PrimitiveDataStartIndex = GetStartIndexDelegate();
350 Если (CustomPrimitiveData.IsValidIndex(PrimitiveDataStartIndex) && CustomPrimitiveData.IsValidIndex(PrimitiveDataStartIndex + 1))
352   Записывает в ParameterValue.X значение CustomPrimitiveData[PrimitiveDataStartIndex]
353   Записывает в ParameterValue.Y значение CustomPrimitiveData[PrimitiveDataStartIndex + 1]
355 Вызывает CPDTrack->Modify()
356 Вызывает CPDTrack->AddVector2DParameterKey(PrimitiveDataStartIndex, KeyTime, ParameterValue, GetSequencer()->GetKeyInterpolation())
358 Вызывает GetSequencer()->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::MovieSceneStructureItemAdded)
```

<a id="sym-1064295"></a>

## FCustomPrimitiveDataTrackEditor::AddVectorParameter

Source/Editor/MovieSceneTools/Private/TrackEditors/CustomPrimitiveDataTrackEditor.cpp, строка 361 · function

```
void FCustomPrimitiveDataTrackEditor::AddVectorParameter(UPrimitiveComponent * Component,UMovieSceneCustomPrimitiveDataTrack * CPDTrack,FGetStartIndexDelegate GetStartIndexDelegate)
```

AST · строки 361–379

```
363 Объявляет — FFrameNumber KeyTime = GetTimeForKey();
365 Объявляет — const FScopedTransaction Transaction(LOCTEXT("AddVectorParameter", "Add Vector parameter"));
366 Объявляет — FVector ParameterValue = FVector(0.0f, 0.0f, 0.0f);
367 Объявляет — const TArray<float>& CustomPrimitiveData = Component->GetCustomPrimitiveData().Data;
368 Объявляет — uint8 PrimitiveDataStartIndex = GetStartIndexDelegate();
369 Если (CustomPrimitiveData.IsValidIndex(PrimitiveDataStartIndex) && CustomPrimitiveData.IsValidIndex(PrimitiveDataStartIndex + 2))
371   Записывает в ParameterValue.X значение CustomPrimitiveData[PrimitiveDataStartIndex]
372   Записывает в ParameterValue.Y значение CustomPrimitiveData[PrimitiveDataStartIndex + 1]
373   Записывает в ParameterValue.Z значение CustomPrimitiveData[PrimitiveDataStartIndex + 2]
375 Вызывает CPDTrack->Modify()
376 Вызывает CPDTrack->AddVectorParameterKey(PrimitiveDataStartIndex, KeyTime, ParameterValue, GetSequencer()->GetKeyInterpolation())
378 Вызывает GetSequencer()->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::MovieSceneStructureItemAdded)
```

<a id="sym-1064296"></a>

## FCustomPrimitiveDataTrackEditor::AddColorParameter

Source/Editor/MovieSceneTools/Private/TrackEditors/CustomPrimitiveDataTrackEditor.cpp, строка 381 · function

```
void FCustomPrimitiveDataTrackEditor::AddColorParameter(UPrimitiveComponent * Component,UMovieSceneCustomPrimitiveDataTrack * CPDTrack,FGetStartIndexDelegate GetStartIndexDelegate)
```

AST · строки 381–400

```
383 Объявляет — FFrameNumber KeyTime = GetTimeForKey();
385 Объявляет — const FScopedTransaction Transaction(LOCTEXT("AddColorParameter", "Add Color parameter"));
386 Объявляет — FLinearColor ParameterValue = FLinearColor(1.0f, 1.0f, 1.0f, 1.0f);
387 Объявляет — const TArray<float>& CustomPrimitiveData = Component->GetCustomPrimitiveData().Data;
388 Объявляет — uint8 PrimitiveDataStartIndex = GetStartIndexDelegate();
389 Если (CustomPrimitiveData.IsValidIndex(PrimitiveDataStartIndex) && CustomPrimitiveData.IsValidIndex(PrimitiveDataStartIndex + 3))
391   Записывает в ParameterValue.R значение CustomPrimitiveData[PrimitiveDataStartIndex]
392   Записывает в ParameterValue.G значение CustomPrimitiveData[PrimitiveDataStartIndex + 1]
393   Записывает в ParameterValue.B значение CustomPrimitiveData[PrimitiveDataStartIndex + 2]
394   Записывает в ParameterValue.A значение CustomPrimitiveData[PrimitiveDataStartIndex + 3]
396 Вызывает CPDTrack->Modify()
397 Вызывает CPDTrack->AddColorParameterKey(PrimitiveDataStartIndex, KeyTime, ParameterValue, GetSequencer()->GetKeyInterpolation())
399 Вызывает GetSequencer()->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::MovieSceneStructureItemAdded)
```

<a id="sym-1064297"></a>

## FCustomPrimitiveDataTrackEditor::CanAddParameter

Source/Editor/MovieSceneTools/Private/TrackEditors/CustomPrimitiveDataTrackEditor.cpp, строка 402 · function

```
bool FCustomPrimitiveDataTrackEditor::CanAddParameter(UMovieSceneCustomPrimitiveDataTrack * CPDTrack,FGetStartIndexDelegate GetStartIndexDelegate,int ParameterSize)
```

AST · строки 402–424

```
404 Вызывает check(CPDTrack)
405 Вызывает check(ParameterSize >= 1 && ParameterSize <= 4)
406 Объявляет — UMovieSceneCustomPrimitiveDataSection* NearestSection = Cast< UMovieSceneCustomPrimitiveDataSection>(CPDTrack->GetSectionToKey());
407 Если (NearestSection == nullptr)
409   Записывает в NearestSection значение Cast<UMovieSceneCustomPrimitiveDataSection>(MovieSceneHelpers::FindNearestSectionAtTime(CPDTrack->GetAllSections(), GetTimeForKey(), INDEX_NONE))
411 Если (NearestSection)
413   Объявляет — uint8 CPDStartIndex = GetStartIndexDelegate();
414   Объявляет — uint64 ChannelsUsedBitmap = NearestSection->GetChannelsUsed();
415   Объявляет — uint8 TestBit = 0;
416   Цикл — for (int i = CPDStartIndex; i < ParameterSize + CPDStartIndex; ++i)
418     Обновляет TestBit операцией |= с ((uint64)1 << i)
420   Возвращает (CPDStartIndex >= 0 && CPDStartIndex < FCustomPrimitiveData::NumCustomPrimitiveDataFloats - ParameterSize + 1) && ((ChannelsUsedBitmap & TestBit) == 0)
423 Возвращает true
```

<a id="sym-1064298"></a>

## FCustomPrimitiveDataTrackEditor::CreateTrackEditor

Source/Editor/MovieSceneTools/Private/TrackEditors/CustomPrimitiveDataTrackEditor.cpp, строка 426 · function

```
TSharedRef<ISequencerTrackEditor> FCustomPrimitiveDataTrackEditor::CreateTrackEditor(TSharedRef<ISequencer> OwningSequencer)
```

AST · строки 426–429

```
428 Возвращает MakeShareable(new FCustomPrimitiveDataTrackEditor(OwningSequencer))
```

<a id="sym-1064299"></a>

## FCustomPrimitiveDataTrackEditor::SupportsType

Source/Editor/MovieSceneTools/Private/TrackEditors/CustomPrimitiveDataTrackEditor.cpp, строка 431 · function

```
bool FCustomPrimitiveDataTrackEditor::SupportsType(TSubclassOf<UMovieSceneTrack> Type) const
```

AST · строки 431–434

```
433 Возвращает Type == UMovieSceneCustomPrimitiveDataTrack::StaticClass()
```

<a id="sym-1064300"></a>

## FCustomPrimitiveDataTrackEditor::GetDefaultExpansionState

Source/Editor/MovieSceneTools/Private/TrackEditors/CustomPrimitiveDataTrackEditor.cpp, строка 436 · function

```
bool FCustomPrimitiveDataTrackEditor::GetDefaultExpansionState(UMovieSceneTrack * InTrack) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 436–439

```
438 Возвращает true
```

<a id="sym-1064301"></a>

## FCustomPrimitiveDataTrackEditor::ExtendObjectBindingTrackMenu

Source/Editor/MovieSceneTools/Private/TrackEditors/CustomPrimitiveDataTrackEditor.cpp, строка 441 · function

```
void FCustomPrimitiveDataTrackEditor::ExtendObjectBindingTrackMenu(TSharedRef<FExtender> Extender,const TArray<FGuid> & ObjectBindings,const UClass * ObjectClass)
```

AST · строки 441–447

```
443 Если (ObjectClass->IsChildOf(UPrimitiveComponent::StaticClass()))
445   Вызывает Extender->AddMenuExtension(SequencerMenuExtensionPoints::AddTrackMenu_PropertiesSection, EExtensionHook::Before, nullptr, FMenuExtensionDelegate::CreateSP(this, &FCustomPrimitiveDataTrackEditor::ConstructObjectBindingTrackMenu, ObjectBindings))
```

<a id="sym-1064302"></a>

## FCustomPrimitiveDataTrackEditor::ConstructObjectBindingTrackMenu

Source/Editor/MovieSceneTools/Private/TrackEditors/CustomPrimitiveDataTrackEditor.cpp, строка 449 · function

```
void FCustomPrimitiveDataTrackEditor::ConstructObjectBindingTrackMenu(FMenuBuilder & MenuBuilder,TArray<FGuid> ObjectBindings)
```

AST · строки 449–482

```
451 Объявляет — UObject* Object = GetSequencer()->FindSpawnedObjectOrTemplate(ObjectBindings[0]);
452 Если (!Object)
454   Завершает вызов без значения
457 Объявляет — UPrimitiveComponent* PrimitiveComponent = Cast<UPrimitiveComponent>(Object);
458 Если (!PrimitiveComponent)
460   Завершает вызов без значения
463 Объявляет — TSharedPtr<ISequencer> SequencerPtr = GetSequencer();
464 Объявляет — UMovieScene* MovieScene = SequencerPtr->GetFocusedMovieSceneSequence()->GetMovieScene();
466 Объявляет — const bool bAlreadyExists = MovieScene->FindTrack<UMovieSceneCustomPrimitiveDataTrack>(ObjectBindings[0]) != nullptr;
467 Если (!bAlreadyExists)
469   Вызывает MenuBuilder.BeginSection("CustomPrimitiveData", LOCTEXT("CustomPrimitiveDataSection", "Custom Primitive Data"))
471   Вызывает MenuBuilder.AddMenuEntry( NSLOCTEXT("Sequencer", "AddCustomPrimitiveDataTrack", "Custom Primitive Data"), NSLOCTEXT("Sequencer", "AddCustomPrimitiveDataTrackTooltip", "Adds a track to animate custom primitive data"), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &FCustomPrimitiveDataTrackEditor::HandleAddCustomPrimitiveDataTrackExecute, PrimitiveComponent) ) )
480   Вызывает MenuBuilder.EndSection()
```

<a id="sym-1064303"></a>

## FCustomPrimitiveDataTrackEditor::HandleAddCustomPrimitiveDataTrackExecute

Source/Editor/MovieSceneTools/Private/TrackEditors/CustomPrimitiveDataTrackEditor.cpp, строка 484 · function

```
void FCustomPrimitiveDataTrackEditor::HandleAddCustomPrimitiveDataTrackExecute(UPrimitiveComponent * Component)
```

AST · строки 484–534

```
486 Объявляет — TSharedPtr<ISequencer> SequencerPtr = GetSequencer();
487 Объявляет — UMovieScene* MovieScene = SequencerPtr->GetFocusedMovieSceneSequence()->GetMovieScene();
488 Если (MovieScene->IsReadOnly())
490   Завершает вызов без значения
493 Объявляет — const FScopedTransaction Transaction(LOCTEXT("AddCPDTrack", "Add custom primitive data track"));
495 Вызывает MovieScene->Modify()
497 Объявляет — FString ComponentName = Component->GetName();
499 Объявляет — TArray<UActorComponent*> ActorComponents;
500 Вызывает ActorComponents.Add(Component)
502 Объявляет — USelection* SelectedActors = GEditor->GetSelectedActors();
503 Если (SelectedActors && SelectedActors->Num() > 0)
505   Цикл — for (FSelectionIterator Iter(*SelectedActors); Iter; ++Iter)
507     Объявляет — AActor* Actor = CastChecked<AActor>(*Iter);
509     Объявляет — TArray<UActorComponent*> OutActorComponents;
510     Вызывает Actor->GetComponents(OutActorComponents)
511     Перебор — for (UActorComponent* ActorComponent : OutActorComponents)
513       Если (ActorComponent->GetName() == ComponentName)
515         Вызывает ActorComponents.AddUnique(ActorComponent)
521 Перебор — for (UActorComponent* ActorComponent : ActorComponents)
523   Объявляет — FGuid ObjectHandle = SequencerPtr->GetHandleToObject(ActorComponent);
524   Объявляет — const FMovieSceneBinding* Binding = MovieScene->FindBinding(ObjectHandle);
526   Объявляет — const bool bAlreadyExists = MovieScene->FindTrack<UMovieSceneCustomPrimitiveDataTrack>(ObjectHandle) != nullptr;
527   Если (!bAlreadyExists)
529     Вызывает MovieScene->AddTrack<UMovieSceneCustomPrimitiveDataTrack>(ObjectHandle)
533 Вызывает SequencerPtr->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::MovieSceneStructureItemAdded)
```

<a id="sym-1064304"></a>

## FDataLayerSection::FDataLayerSection

Source/Editor/MovieSceneTools/Private/TrackEditors/DataLayerTrackEditor.cpp, строка 36 · function

```
FDataLayerSection::FDataLayerSection(TSharedPtr<ISequencer> InSequencer,UMovieSceneDataLayerSection * InSection)
```

AST · строки 36–39

```
37 Инициализирует — : SequencerPtr(InSequencer) , WeakSection(InSection)
39 Пустое тело функции.
```

<a id="sym-1064305"></a>

## FDataLayerSection::GetSectionObject

Source/Editor/MovieSceneTools/Private/TrackEditors/DataLayerTrackEditor.cpp, строка 42 · function

```
UMovieSceneSection * FDataLayerSection::GetSectionObject()
```

Возвращает результат WeakSection.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–45

```
44 Возвращает WeakSection.Get()
```

<a id="sym-1064306"></a>

## FDataLayerSection::OnPaintSection

Source/Editor/MovieSceneTools/Private/TrackEditors/DataLayerTrackEditor.cpp, строка 46 · function

```
int32 FDataLayerSection::OnPaintSection(FSequencerSectionPainter & InPainter) const
```

Возвращает результат InPainter.PaintSectionBackground без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 46–49

```
48 Возвращает InPainter.PaintSectionBackground()
```

<a id="sym-1064307"></a>

## FDataLayerSection::GetSectionHeight

Source/Editor/MovieSceneTools/Private/TrackEditors/DataLayerTrackEditor.cpp, строка 50 · function

```
float FDataLayerSection::GetSectionHeight() const
```

AST · строки 50–53

```
52 Возвращает 30.f
```

<a id="sym-1064308"></a>

## FDataLayerSection::GenerateSectionWidget

Source/Editor/MovieSceneTools/Private/TrackEditors/DataLayerTrackEditor.cpp, строка 54 · function

```
TSharedRef<SWidget> FDataLayerSection::GenerateSectionWidget()
```

AST · строки 54–90

```
56 Возвращает SNew(SDropTarget) .OnAllowDrop(this, &FDataLayerSection::OnAllowDrop) .OnDropped(this, &FDataLayerSection::OnDrop) .Content() [ SNew(SBox) .Padding(FMargin(4.f)) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(STextBlock) .Text(this, &FDataLayerSection::GetVisibilityText) .ColorAndOpacity(this, &FDataLayerSection::GetTextColor) .TextStyle(FAppStyle::Get(), "NormalText.Important") ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(STextBlock) .Text(this, &FDataLayerSection::GetPrerollText) ] ] ] ]
```

<a id="sym-1064309"></a>

## FDataLayerSection::GetSectionToolTip

Source/Editor/MovieSceneTools/Private/TrackEditors/DataLayerTrackEditor.cpp, строка 92 · function

```
FText FDataLayerSection::GetSectionToolTip() const
```

AST · строки 92–124

```
94 Объявляет — UMovieSceneDataLayerSection* Section = WeakSection.Get();
95 Объявляет — UDataLayerEditorSubsystem* SubSystem = UDataLayerEditorSubsystem::Get();
97 Если (SubSystem && Section)
99   Объявляет — FString LayerName;
101   Объявляет — const TArray<UDataLayerAsset*>& DataLayerAssets = Section->GetDataLayerAssets();
102   Цикл — for (int32 Index = 0; Index < DataLayerAssets.Num(); ++Index)
104     Объявляет — UDataLayerInstance* DataLayerInstance = SubSystem->GetDataLayerInstance(DataLayerAssets[Index]);
105     Если (DataLayerInstance)
107       Обновляет LayerName операцией += с DataLayerInstance->GetDataLayerFullName()
109     Иначе
111       Обновляет LayerName операцией += с FText::Format(LOCTEXT("UnknownDataLayer", "**invalid: {0}**"), FText::FromString(DataLayerAssets[Index]->GetFullName())).ToString()
114     Если (Index < DataLayerAssets.Num() - 1)
116       Обновляет LayerName операцией += с TEXT("\n")
120   Возвращает FText::FromString(LayerName)
123 Возвращает FText()
```

<a id="sym-1064310"></a>

## FDataLayerSection::GetVisibilityText

Source/Editor/MovieSceneTools/Private/TrackEditors/DataLayerTrackEditor.cpp, строка 126 · function

```
FText FDataLayerSection::GetVisibilityText() const
```

AST · строки 126–140

```
128 Объявляет — UMovieSceneDataLayerSection* Section = WeakSection.Get();
129 Если (Section)
131   Выбор ветви — switch (Section->GetDesiredState())
133     Ветка EDataLayerRuntimeState::Unloaded
133       Возвращает LOCTEXT("VisibilityText_Unloaded", "Unload")
134     Ветка EDataLayerRuntimeState::Loaded
134       Возвращает LOCTEXT("VisibilityText_Loaded", "Load")
135     Ветка default
135       Выходит из ближайшего цикла или switch — break;
139 Возвращает LOCTEXT("VisibilityText_Activated", "Activate")
```

<a id="sym-1064311"></a>

## FDataLayerSection::GetPrerollText

Source/Editor/MovieSceneTools/Private/TrackEditors/DataLayerTrackEditor.cpp, строка 142 · function

```
FText FDataLayerSection::GetPrerollText() const
```

AST · строки 142–156

```
144 Объявляет — UMovieSceneDataLayerSection* Section = WeakSection.Get();
145 Если (Section && Section->GetPreRollFrames() > 0)
147   Выбор ветви — switch (Section->GetPrerollState())
149     Ветка EDataLayerRuntimeState::Unloaded
149       Возвращает LOCTEXT("PrerollText_Unloaded", "(Unloaded over time in pre/post roll)")
150     Ветка EDataLayerRuntimeState::Loaded
150       Возвращает LOCTEXT("PrerollText_Loaded", "(Loaded over time in preroll)")
151     Ветка EDataLayerRuntimeState::Activated
151       Возвращает LOCTEXT("PrerollText_Activated", "(Activated over time in preroll)")
155 Возвращает FText()
```

<a id="sym-1064312"></a>

## FDataLayerSection::GetTextColor

Source/Editor/MovieSceneTools/Private/TrackEditors/DataLayerTrackEditor.cpp, строка 158 · function

```
FSlateColor FDataLayerSection::GetTextColor() const
```

AST · строки 158–171

```
160 Объявляет — UMovieSceneDataLayerSection* Section = WeakSection.Get();
161 Если (Section)
163   Выбор ветви — switch (Section->GetDesiredState())
165     Ветка EDataLayerRuntimeState::Unloaded
165       Возвращает FStyleColors::AccentRed
166     Ветка EDataLayerRuntimeState::Loaded
166       Возвращает FStyleColors::AccentBlue
167     Ветка EDataLayerRuntimeState::Activated
167       Возвращает FStyleColors::AccentGreen
170 Возвращает FStyleColors::Foreground
```

<a id="sym-1064313"></a>

## FDataLayerSection::OnAllowDrop

Source/Editor/MovieSceneTools/Private/TrackEditors/DataLayerTrackEditor.cpp, строка 173 · function

```
bool FDataLayerSection::OnAllowDrop(TSharedPtr<FDragDropOperation> DragDropOperation)
```

AST · строки 173–184

```
175 Если (DragDropOperation->IsOfType<FDataLayerDragDropOp>() && StaticCastSharedPtr<FDataLayerDragDropOp>(DragDropOperation)->DataLayerInstances.Num() > 0)
177   Возвращает true
179 Иначе
179   Если (DragDropOperation->IsOfType<FAssetDragDropOp>())
181     Возвращает true
183 Возвращает false
```

<a id="sym-1064314"></a>

## FDataLayerSection::OnDrop

Source/Editor/MovieSceneTools/Private/TrackEditors/DataLayerTrackEditor.cpp, строка 186 · function

```
FReply FDataLayerSection::OnDrop(const FGeometry & InGeometry,const FDragDropEvent & InDragDropEvent)
```

AST · строки 186–245

```
188 Объявляет — UMovieSceneDataLayerSection* Section = WeakSection.Get();
189 Если (!Section)
191   Возвращает FReply::Handled()
194 Объявляет — UDataLayerEditorSubsystem* SubSystem = UDataLayerEditorSubsystem::Get();
195 Если (!SubSystem)
197   Возвращает FReply::Handled()
200 Объявляет — TArray<UDataLayerAsset*> DataLayerAssets = Section->GetDataLayerAssets();
201 Если (TSharedPtr<FDataLayerDragDropOp> DataLayerDragDropOp = InDragDropEvent.GetOperationAs<FDataLayerDragDropOp>())
203   Если (DataLayerDragDropOp->DataLayerInstances.Num() > 0)
205     Перебор — for (const TWeakObjectPtr<UDataLayerInstance>& DataLayerInstance : DataLayerDragDropOp->DataLayerInstances)
207       Если (DataLayerInstance.IsValid())
209         Объявляет — UDataLayerInstanceWithAsset* DataLayerWithAsset = Cast<UDataLayerInstanceWithAsset>(DataLayerInstance.Get());
210         Объявляет — UDataLayerAsset* DataLayerAsset = DataLayerWithAsset ? const_cast<UDataLayerAsset*>(DataLayerWithAsset->GetAsset()) : nullptr;
212         Если (DataLayerAsset)
214           Вызывает DataLayerAssets.AddUnique(DataLayerAsset)
220 Иначе
220   Если (TSharedPtr<FAssetDragDropOp> AssetDragDropOp = InDragDropEvent.GetOperationAs<FAssetDragDropOp>())
222     Объявляет — UMovieSceneSequence* FocusedSequence = SequencerPtr.IsValid() ? SequencerPtr.Pin()->GetFocusedMovieSceneSequence() : nullptr;
224     Перебор — for (const FAssetData& AssetData : AssetDragDropOp->GetAssets())
226       Если (UDataLayerAsset* DataLayerAsset = Cast<UDataLayerAsset>(AssetData.GetAsset()))
228         Если (MovieSceneToolHelpers::IsValidAsset(FocusedSequence, AssetData))
230           Вызывает DataLayerAssets.AddUnique(DataLayerAsset)
235   Иначе
237     Возвращает FReply::Handled()
240 Объявляет — FScopedTransaction Transaction(LOCTEXT("TransactionText", "Add Data Layer(s) to Data Layer Section"));
241 Вызывает Section->Modify()
242 Вызывает Section->SetDataLayerAssets(DataLayerAssets)
244 Возвращает FReply::Handled()
```

<a id="sym-1064315"></a>

## FDataLayerTrackEditor::FDataLayerTrackEditor

Source/Editor/MovieSceneTools/Private/TrackEditors/DataLayerTrackEditor.cpp, строка 253 · function

```
FDataLayerTrackEditor::FDataLayerTrackEditor(TSharedRef<ISequencer> InSequencer)
```

AST · строки 253–255

```
254 Инициализирует — : FMovieSceneTrackEditor(InSequencer)
255 Пустое тело функции.
```

<a id="sym-1064316"></a>

## FDataLayerTrackEditor::CreateTrackEditor

Source/Editor/MovieSceneTools/Private/TrackEditors/DataLayerTrackEditor.cpp, строка 257 · function

```
TSharedRef<ISequencerTrackEditor> FDataLayerTrackEditor::CreateTrackEditor(TSharedRef<ISequencer> InSequencer)
```

AST · строки 257–260

```
259 Возвращает MakeShared<FDataLayerTrackEditor>(InSequencer)
```

<a id="sym-1064317"></a>

## FDataLayerTrackEditor::SupportsSequence

Source/Editor/MovieSceneTools/Private/TrackEditors/DataLayerTrackEditor.cpp, строка 262 · function

```
bool FDataLayerTrackEditor::SupportsSequence(UMovieSceneSequence * InSequence) const
```

AST · строки 262–266

```
264 Объявляет — ETrackSupport TrackSupported = InSequence ? InSequence->IsTrackSupported(UMovieSceneDataLayerTrack::StaticClass()) : ETrackSupport::NotSupported;
265 Возвращает TrackSupported == ETrackSupport::Supported
```

<a id="sym-1064318"></a>

## FDataLayerTrackEditor::SupportsType

Source/Editor/MovieSceneTools/Private/TrackEditors/DataLayerTrackEditor.cpp, строка 268 · function

```
bool FDataLayerTrackEditor::SupportsType(TSubclassOf<UMovieSceneTrack> Type) const
```

AST · строки 268–271

```
270 Возвращает Type == UMovieSceneDataLayerTrack::StaticClass()
```

<a id="sym-1064319"></a>

## FDataLayerTrackEditor::GetIconBrush

Source/Editor/MovieSceneTools/Private/TrackEditors/DataLayerTrackEditor.cpp, строка 273 · function

```
const FSlateBrush * FDataLayerTrackEditor::GetIconBrush() const
```

AST · строки 273–276

```
275 Возвращает FAppStyle::Get().GetBrush("Sequencer.Tracks.DataLayer")
```

<a id="sym-1064320"></a>

## FDataLayerTrackEditor::GetDisplayName

Source/Editor/MovieSceneTools/Private/TrackEditors/DataLayerTrackEditor.cpp, строка 278 · function

```
FText FDataLayerTrackEditor::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "DataLayerTrackEditor_DisplayName", "Data Layer". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 278–281

```
280 Возвращает LOCTEXT("DataLayerTrackEditor_DisplayName", "Data Layer")
```

<a id="sym-1064321"></a>

## FDataLayerTrackEditor::MakeSectionInterface

Source/Editor/MovieSceneTools/Private/TrackEditors/DataLayerTrackEditor.cpp, строка 283 · function

```
TSharedRef<ISequencerSection> FDataLayerTrackEditor::MakeSectionInterface(UMovieSceneSection & SectionObject,UMovieSceneTrack & Track,FGuid ObjectBinding)
```

AST · строки 283–289

```
285 Объявляет — UMovieSceneDataLayerSection* DataLayerSection = Cast<UMovieSceneDataLayerSection>(&SectionObject);
286 Вызывает check(SupportsType(SectionObject.GetOuter()->GetClass()) && DataLayerSection != nullptr)
288 Возвращает MakeShared<FDataLayerSection>(GetSequencer(), DataLayerSection)
```

<a id="sym-1064322"></a>

## FDataLayerTrackEditor::BuildAddTrackMenu

Source/Editor/MovieSceneTools/Private/TrackEditors/DataLayerTrackEditor.cpp, строка 291 · function

```
void FDataLayerTrackEditor::BuildAddTrackMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 291–298

```
293 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("AddTrack", "Data Layer Track"), LOCTEXT("AddTrackToolTip", "Adds a new track that can load, activate or unload Data Layers in a World Partition world."), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Sequencer.Tracks.DataLayer"), FUIAction(FExecuteAction::CreateRaw(this, &FDataLayerTrackEditor::HandleAddTrack)))
```

<a id="sym-1064323"></a>

## FDataLayerTrackEditor::BuildOutlinerEditWidget

Source/Editor/MovieSceneTools/Private/TrackEditors/DataLayerTrackEditor.cpp, строка 300 · function

```
TSharedPtr<SWidget> FDataLayerTrackEditor::BuildOutlinerEditWidget(const FGuid & ObjectBinding,UMovieSceneTrack * Track,const FBuildEditWidgetParams & Params)
```

AST · строки 300–306

```
302 Возвращает UE::Sequencer::MakeAddButton( LOCTEXT("AddDataLayer_ButtonLabel", "Data Layer"), FOnGetContent::CreateSP(this, &FDataLayerTrackEditor::BuildAddDataLayerMenu, Track), Params.ViewModel)
```

<a id="sym-1064324"></a>

## FDataLayerTrackEditor::AddNewSection

Source/Editor/MovieSceneTools/Private/TrackEditors/DataLayerTrackEditor.cpp, строка 308 · function

```
UMovieSceneDataLayerSection * FDataLayerTrackEditor::AddNewSection(UMovieScene * MovieScene,UMovieSceneTrack * DataLayerTrack,EDataLayerRuntimeState DesiredState)
```

AST · строки 308–339

```
310 Объявляет — using namespace UE::MovieScene;
312 Объявляет — const FScopedTransaction Transaction(LOCTEXT("AddDataLayerSection_Transaction", "Add Data Layer"));
313 Вызывает DataLayerTrack->Modify()
315 Объявляет — UMovieSceneDataLayerSection* DataLayerSection = CastChecked<UMovieSceneDataLayerSection>(DataLayerTrack->CreateNewSection());
316 Вызывает DataLayerSection->SetDesiredState(DesiredState)
319 Если (DesiredState == EDataLayerRuntimeState::Activated)
321   Вызывает DataLayerSection->SetPrerollState(EDataLayerRuntimeState::Loaded)
323 Иначе
325   Вызывает DataLayerSection->SetPrerollState(DesiredState)
328 Объявляет — TRange<FFrameNumber> SectionRange = MovieScene->GetPlaybackRange();
329 Вызывает DataLayerSection->InitialPlacement(DataLayerTrack->GetAllSections(), MovieScene->GetPlaybackRange().GetLowerBoundValue(), DiscreteSize(MovieScene->GetPlaybackRange()), true)
330 Вызывает DataLayerTrack->AddSection(*DataLayerSection)
333 Если (DesiredState != EDataLayerRuntimeState::Unloaded)
335   Вызывает DataLayerSection->SetPreRollFrames((2.f * MovieScene->GetTickResolution()).RoundToFrame().Value)
338 Возвращает DataLayerSection
```

<a id="sym-1064325"></a>

## FDataLayerTrackEditor::HandleAddTrack

Source/Editor/MovieSceneTools/Private/TrackEditors/DataLayerTrackEditor.cpp, строка 341 · function

```
void FDataLayerTrackEditor::HandleAddTrack()
```

AST · строки 341–360

```
343 Объявляет — UMovieScene* FocusedMovieScene = GetFocusedMovieScene();
344 Если (FocusedMovieScene == nullptr || FocusedMovieScene->IsReadOnly())
346   Завершает вызов без значения
349 Объявляет — const FScopedTransaction Transaction(LOCTEXT("AddDataLayerTrack_Transaction", "Add Data Layer Track"));
350 Вызывает FocusedMovieScene->Modify()
352 Объявляет — UMovieSceneDataLayerTrack* NewTrack = FocusedMovieScene->AddTrack<UMovieSceneDataLayerTrack>();
353 Вызывает checkf(NewTrack, TEXT("Failed to create new data layer track."))
355 Объявляет — UMovieSceneDataLayerSection* NewSection = AddNewSection(FocusedMovieScene, NewTrack, EDataLayerRuntimeState::Activated);
356 Если (GetSequencer().IsValid())
358   Вызывает GetSequencer()->OnAddTrack(NewTrack, FGuid())
```

<a id="sym-1064326"></a>

## FDataLayerTrackEditor::BuildAddDataLayerMenu

Source/Editor/MovieSceneTools/Private/TrackEditors/DataLayerTrackEditor.cpp, строка 362 · function

```
TSharedRef<SWidget> FDataLayerTrackEditor::BuildAddDataLayerMenu(UMovieSceneTrack * DataLayerTrack)
```

AST · строки 362–388

```
364 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
366 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("AddActivatedDataLayer", "Activated"), LOCTEXT("AddActivatedDataLayer_Tip", "Instruct a data layer to be loaded and active."), FSlateIcon(), FUIAction(FExecuteAction::CreateSP( this, &FDataLayerTrackEditor::HandleAddNewSection, DataLayerTrack, EDataLayerRuntimeState::Activated)))
373 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("AddLoadedDataLayer", "Loaded"), LOCTEXT("AddLoadedDataLayer_Tip", "Instruct a data layer to be loaded (but not active)."), FSlateIcon(), FUIAction(FExecuteAction::CreateSP( this, &FDataLayerTrackEditor::HandleAddNewSection, DataLayerTrack, EDataLayerRuntimeState::Loaded)))
380 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("AddUnloadedDataLayer", "Unloaded"), LOCTEXT("AddUnloadedDataLayer_Tip", "Instruct a data layer to be unloaded for a duration."), FSlateIcon(), FUIAction(FExecuteAction::CreateSP( this, &FDataLayerTrackEditor::HandleAddNewSection, DataLayerTrack, EDataLayerRuntimeState::Unloaded)))
387 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-1064327"></a>

## FDataLayerTrackEditor::HandleAddNewSection

Source/Editor/MovieSceneTools/Private/TrackEditors/DataLayerTrackEditor.cpp, строка 391 · function

```
void FDataLayerTrackEditor::HandleAddNewSection(UMovieSceneTrack * DataLayerTrack,EDataLayerRuntimeState DesiredState)
```

AST · строки 391–403

```
393 Объявляет — UMovieScene* FocusedMovieScene = GetFocusedMovieScene();
394 Если (FocusedMovieScene)
396   Объявляет — UMovieSceneDataLayerSection* NewSection = AddNewSection(FocusedMovieScene, DataLayerTrack, DesiredState);
398   Вызывает GetSequencer()->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::MovieSceneStructureItemAdded)
399   Вызывает GetSequencer()->EmptySelection()
400   Вызывает GetSequencer()->SelectSection(NewSection)
401   Вызывает GetSequencer()->ThrobSectionSelection()
```

<a id="sym-1064328"></a>

## FDataLayerTrackEditor::FDataLayerTrackEditor

Source/Editor/MovieSceneTools/Private/TrackEditors/DataLayerTrackEditor.h, строка 21 · prototype

```
FDataLayerTrackEditor::FDataLayerTrackEditor(TSharedRef<ISequencer> InSequencer)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064315)

<a id="sym-1064329"></a>

## FDataLayerTrackEditor::CreateTrackEditor

Source/Editor/MovieSceneTools/Private/TrackEditors/DataLayerTrackEditor.h, строка 23 · prototype

```
TSharedRef<ISequencerTrackEditor> FDataLayerTrackEditor::CreateTrackEditor(TSharedRef<ISequencer> OwningSequencer)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064316)

<a id="sym-1064330"></a>

## FDataLayerTrackEditor::GetDisplayName

Source/Editor/MovieSceneTools/Private/TrackEditors/DataLayerTrackEditor.h, строка 28 · prototype

```
FText FDataLayerTrackEditor::GetDisplayName() const
```

[Разбор связанной реализации](symbols-1065.md#sym-1064320)

Комментарий исходника

```
ISequencerTrackEditor interface
```

<a id="sym-1064331"></a>

## FDataLayerTrackEditor::MakeSectionInterface

Source/Editor/MovieSceneTools/Private/TrackEditors/DataLayerTrackEditor.h, строка 29 · prototype

```
TSharedRef<ISequencerSection> FDataLayerTrackEditor::MakeSectionInterface(UMovieSceneSection & SectionObject,UMovieSceneTrack & Track,FGuid ObjectBinding)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064321)

<a id="sym-1064332"></a>

## FDataLayerTrackEditor::SupportsSequence

Source/Editor/MovieSceneTools/Private/TrackEditors/DataLayerTrackEditor.h, строка 30 · prototype

```
bool FDataLayerTrackEditor::SupportsSequence(UMovieSceneSequence * InSequence) const
```

[Разбор связанной реализации](symbols-1065.md#sym-1064317)

<a id="sym-1064333"></a>

## FDataLayerTrackEditor::SupportsType

Source/Editor/MovieSceneTools/Private/TrackEditors/DataLayerTrackEditor.h, строка 31 · prototype

```
bool FDataLayerTrackEditor::SupportsType(TSubclassOf<UMovieSceneTrack> Type) const
```

[Разбор связанной реализации](symbols-1065.md#sym-1064318)

<a id="sym-1064334"></a>

## FDataLayerTrackEditor::GetIconBrush

Source/Editor/MovieSceneTools/Private/TrackEditors/DataLayerTrackEditor.h, строка 32 · prototype

```
const FSlateBrush * FDataLayerTrackEditor::GetIconBrush() const
```

[Разбор связанной реализации](symbols-1065.md#sym-1064319)

<a id="sym-1064335"></a>

## FDataLayerTrackEditor::BuildAddTrackMenu

Source/Editor/MovieSceneTools/Private/TrackEditors/DataLayerTrackEditor.h, строка 33 · prototype

```
void FDataLayerTrackEditor::BuildAddTrackMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064322)

<a id="sym-1064336"></a>

## FDataLayerTrackEditor::BuildOutlinerEditWidget

Source/Editor/MovieSceneTools/Private/TrackEditors/DataLayerTrackEditor.h, строка 34 · prototype

```
TSharedPtr<SWidget> FDataLayerTrackEditor::BuildOutlinerEditWidget(const FGuid & ObjectBinding,UMovieSceneTrack * Track,const FBuildEditWidgetParams & Params)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064323)

<a id="sym-1064337"></a>

## FDataLayerTrackEditor::AddNewSection

Source/Editor/MovieSceneTools/Private/TrackEditors/DataLayerTrackEditor.h, строка 39 · prototype

```
UMovieSceneDataLayerSection * FDataLayerTrackEditor::AddNewSection(UMovieScene * MovieScene,UMovieSceneTrack * DataLayerTrack,EDataLayerRuntimeState DesiredState)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064324)

Комментарий исходника

```
Adds a new section which spans the length of the owning movie scene with the specified desired state.
```

<a id="sym-1064338"></a>

## FDataLayerTrackEditor::HandleAddTrack

Source/Editor/MovieSceneTools/Private/TrackEditors/DataLayerTrackEditor.h, строка 42 · prototype

```
void FDataLayerTrackEditor::HandleAddTrack()
```

[Разбор связанной реализации](symbols-1065.md#sym-1064325)

Комментарий исходника

```
Handles when the add track menu item is activated.
```

<a id="sym-1064339"></a>

## FDataLayerTrackEditor::BuildAddDataLayerMenu

Source/Editor/MovieSceneTools/Private/TrackEditors/DataLayerTrackEditor.h, строка 45 · prototype

```
TSharedRef<SWidget> FDataLayerTrackEditor::BuildAddDataLayerMenu(UMovieSceneTrack * DataLayerTrack)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064326)

Комментарий исходника

```
Builds the add data layer menu which is displayed on the track.
```

<a id="sym-1064340"></a>

## FDataLayerTrackEditor::HandleAddNewSection

Source/Editor/MovieSceneTools/Private/TrackEditors/DataLayerTrackEditor.h, строка 48 · prototype

```
void FDataLayerTrackEditor::HandleAddNewSection(UMovieSceneTrack * DataLayerTrack,EDataLayerRuntimeState DesiredState)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064327)

Комментарий исходника

```
Called to add a new section with a desired state.
```

<a id="sym-1064341"></a>

## DisableTrackHelper

Source/Editor/MovieSceneTools/Private/TrackEditors/DefaultLinkedAnimTrackProvider.cpp, строка 20 · function

```
bool DisableTrackHelper(UMovieSceneTrack * Track,bool bInEvalDisabled)
```

AST · строки 20–45

```
22 Объявляет — bool bWasChanged = false;
23 Если (Track->GetMaxRowIndex() == 0)
25   Если (Track->IsEvalDisabled() != bInEvalDisabled)
27     Записывает в bWasChanged значение true
28     Вызывает Track->Modify()
29     Вызывает Track->SetEvalDisabled(bInEvalDisabled)
32 Иначе
34   Цикл — for (int32 RowIndex = 0; RowIndex <= Track->GetMaxRowIndex(); ++RowIndex)
36     Если (Track->IsRowEvalDisabled(RowIndex) != bInEvalDisabled)
38       Записывает в bWasChanged значение true
39       Вызывает Track->Modify()
40       Вызывает Track->SetRowEvalDisabled(bInEvalDisabled, RowIndex)
44 Возвращает bWasChanged
```

<a id="sym-1064342"></a>

## FDefaultLinkedAnimTrackProvider::CanHandleBinding

Source/Editor/MovieSceneTools/Private/TrackEditors/DefaultLinkedAnimTrackProvider.cpp, строка 47 · function

```
bool FDefaultLinkedAnimTrackProvider::CanHandleBinding(const TWeakPtr<ISequencer> & InSequencer,FGuid BindingID) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 47–51

```
50 Возвращает true
```

<a id="sym-1064343"></a>

## FDefaultLinkedAnimTrackProvider::GetLinkedAnimTrack

Source/Editor/MovieSceneTools/Private/TrackEditors/DefaultLinkedAnimTrackProvider.cpp, строка 53 · function

```
UMovieSceneTrack * FDefaultLinkedAnimTrackProvider::GetLinkedAnimTrack(const TWeakPtr<ISequencer> & InSequencer,FGuid BindingID) const
```

AST · строки 53–99

```
55 Объявляет — TSharedPtr<ISequencer> SequencerPtr = InSequencer.Pin();
56 Если (!SequencerPtr.IsValid() || SequencerPtr->GetFocusedMovieSceneSequence() == nullptr || SequencerPtr->GetFocusedMovieSceneSequence()->GetMovieScene() == nullptr)
59   Возвращает nullptr
61 Объявляет — TArray<FLevelSequenceAnimSequenceLinkItem*> LinkedItems = FCommonAnimationTrackEditor::GetLinkedAnimSequences(InSequencer, BindingID);
62 Если (LinkedItems.Num() > 0)
64   Объявляет — UMovieScene* MovieScene = SequencerPtr->GetFocusedMovieSceneSequence()->GetMovieScene();
65   Объявляет — TArray<UMovieSceneTrack*> AllTracks = MovieScene->FindTracks(UMovieSceneSkeletalAnimationTrack::StaticClass(), BindingID, NAME_None);
66   Перебор — for (UMovieSceneTrack* Track : AllTracks)
68     Если (UMovieSceneSkeletalAnimationTrack* AnimTrack = Cast<UMovieSceneSkeletalAnimationTrack>(Track))
70       Объявляет — bool bItMatches = false;
71       Объявляет — const TArray<UMovieSceneSection*>& Sections = AnimTrack->GetAllSections();
72       Цикл — for (int32 Index = 0; Index < LinkedItems.Num(); ++Index)
74         Объявляет — FLevelSequenceAnimSequenceLinkItem* Item = LinkedItems[Index];
75         Если (Item && Item->bAutoBake == true)
77           Объявляет — UAnimSequence* LinkedAnimSequence = Item->ResolveAnimSequence();
78           Цикл — for (int32 SectionIndex = 0; SectionIndex < Sections.Num(); ++SectionIndex)
80             Если (UMovieSceneSkeletalAnimationSection* AnimSection = Cast<UMovieSceneSkeletalAnimationSection>(Sections[SectionIndex]))
82               Если (LinkedAnimSequence && LinkedAnimSequence == AnimSection->Params.Animation)
84                 Записывает в bItMatches значение true
85                 Выходит из ближайшего цикла или switch — break;
91       Если (bItMatches)
93         Возвращает AnimTrack
98 Возвращает nullptr
```

<a id="sym-1064344"></a>

## FDefaultLinkedAnimTrackProvider::GetOrCreateLinkedAnimTrack

Source/Editor/MovieSceneTools/Private/TrackEditors/DefaultLinkedAnimTrackProvider.cpp, строка 101 · function

```
UMovieSceneTrack * FDefaultLinkedAnimTrackProvider::GetOrCreateLinkedAnimTrack(const TWeakPtr<ISequencer> & InSequencer,FGuid BindingID,FCommonAnimationTrackEditor & TrackEditor)
```

AST · строки 101–188

```
107 Если (UMovieSceneTrack* Track = GetLinkedAnimTrack(InSequencer, BindingID))
109   Возвращает Track
112 Объявляет — TSharedPtr<ISequencer> SequencerPtr = InSequencer.Pin();
113 Если (!SequencerPtr.IsValid() || SequencerPtr->GetFocusedMovieSceneSequence() == nullptr || SequencerPtr->GetFocusedMovieSceneSequence()->GetMovieScene() == nullptr)
116   Возвращает nullptr
119 Объявляет — UMovieScene* MovieScene = SequencerPtr->GetFocusedMovieSceneSequence()->GetMovieScene();
120 Объявляет — FScopedTransaction MatchSection(LOCTEXT("CreateLinkedAnimTrack_Transaction", "Create Linked Anim Track"));
121 Вызывает MovieScene->Modify()
122 Объявляет — FMovieSceneBinding* Binding = MovieScene->FindBinding(BindingID);
123 Если (!Binding)
125   Возвращает nullptr
128 Объявляет — UMovieSceneSkeletalAnimationTrack* AnimTrack = TrackEditor.FindEmptyAnimationTrack(BindingID);
129 Если (AnimTrack == nullptr)
131   Записывает в AnimTrack значение Cast<UMovieSceneSkeletalAnimationTrack>(TrackEditor.AddTrack(MovieScene, BindingID, UMovieSceneSkeletalAnimationTrack::StaticClass(), NAME_None))
134 Если (!AnimTrack)
136   Возвращает nullptr
139 Объявляет — const FString TrackName = TEXT("Animation (Linked}");
140 Вызывает AnimTrack->SetDisplayName(FText::FromString(TrackName))
141 Вызывает AnimTrack->SetColorTint(UMovieSceneSkeletalAnimationTrack::LinkedAnimSeqTrackColor)
143 Вызывает AnimTrack->Modify()
144 Объявляет — USkeletalMeshComponent* SkelMeshComp = FCommonAnimationTrackEditor::AcquireSkeletalMeshFromObjectGuid(BindingID, SequencerPtr);
145 Объявляет — USkeleton* Skeleton = FCommonAnimationTrackEditor::AcquireSkeletonFromObjectGuid(BindingID, SequencerPtr);
146 Объявляет — bool bNeedToCreateLinkedAnim = true;
147 Объявляет — int32 LinkedItemNum = INDEX_NONE;
148 Объявляет — TArray<FLevelSequenceAnimSequenceLinkItem*> LinkedItems = FCommonAnimationTrackEditor::GetLinkedAnimSequences(SequencerPtr, BindingID);
149 Если (LinkedItems.Num() > 0)
151   Цикл — for (int32 LinkedIndex = 0; LinkedIndex < LinkedItems.Num(); ++LinkedIndex)
153     Объявляет — FLevelSequenceAnimSequenceLinkItem* LinkedItem = LinkedItems[LinkedIndex];
154     Если (LinkedItem && LinkedItem->bUseCustomTimeRange == false)
156       Записывает в bNeedToCreateLinkedAnim значение false
157       Записывает в LinkedItemNum значение LinkedIndex
161 Если (bNeedToCreateLinkedAnim)
163   Вызывает TrackEditor.CreateLinkedAnimationSequence(SkelMeshComp, Skeleton, BindingID, bNeedToCreateLinkedAnim)
164   Записывает в LinkedItems значение FCommonAnimationTrackEditor::GetLinkedAnimSequences(SequencerPtr, BindingID)
165   Записывает в LinkedItemNum значение LinkedItems.Num() - 1
167 Если (LinkedItems.Num() > 0 && LinkedItemNum != INDEX_NONE)
169   Если (FLevelSequenceAnimSequenceLinkItem* LinkedItem = LinkedItems[LinkedItemNum])
171     Объявляет — UAnimSequence* AnimSequence = LinkedItem->ResolveAnimSequence();
172     Объявляет — TOptional<TRange<FFrameNumber>> OptionalRange = SequencerPtr->GetSubSequenceRange();
173     Объявляет — TRange<FFrameNumber> Range = OptionalRange.IsSet() ? OptionalRange.GetValue() : SequencerPtr->GetFocusedMovieSceneSequence()->GetMovieScene()->GetPlaybackRange();
174     Объявляет — FFrameNumber Frame = Range.GetLowerBoundValue();
175     Объявляет — UMovieSceneSkeletalAnimationSection* NewSection = Cast<UMovieSceneSkeletalAnimationSection>(AnimTrack->AddNewAnimationOnRow(Frame, AnimSequence, LinkedItems.Num() - 1));
176     Если (NewSection)
178       Записывает в LinkedItem->bUseCustomTimeRange значение false
179       Записывает в LinkedItem->bAutoBake значение true
180       Вызывает NewSection->SetRange(Range)
181       Вызывает AnimTrack->SetEvalDisabled(true)
183     Возвращает AnimTrack
187 Возвращает nullptr
```

<a id="sym-1064345"></a>

## FDefaultLinkedAnimTrackProvider::IsolateLinkedAnimTrack

Source/Editor/MovieSceneTools/Private/TrackEditors/DefaultLinkedAnimTrackProvider.cpp, строка 190 · function

```
bool FDefaultLinkedAnimTrackProvider::IsolateLinkedAnimTrack(const TWeakPtr<ISequencer> & InSequencer,FGuid BindingID,bool bIsolate)
```

AST · строки 190–266

```
192 Объявляет — bool bWasChanged = false;
194 Объявляет — TSharedPtr<ISequencer> SequencerPtr = InSequencer.Pin();
195 Если (!SequencerPtr.IsValid() || SequencerPtr->GetFocusedMovieSceneSequence() == nullptr || SequencerPtr->GetFocusedMovieSceneSequence()->GetMovieScene() == nullptr)
198   Возвращает bWasChanged
200 Объявляет — TArray<FLevelSequenceAnimSequenceLinkItem*> LinkedItems = FCommonAnimationTrackEditor::GetLinkedAnimSequences(InSequencer, BindingID);
201 Если (LinkedItems.Num() > 0)
203   Объявляет — UMovieScene* MovieScene = SequencerPtr->GetFocusedMovieSceneSequence()->GetMovieScene();
204   Объявляет — TArray<UMovieSceneTrack*> AllTracks = MovieScene->FindTracks(UMovieSceneTrack::StaticClass(), BindingID, NAME_None);
205   Перебор — for (UMovieSceneTrack* Track : AllTracks)
207     Если (UMovieSceneSkeletalAnimationTrack* AnimTrack = Cast<UMovieSceneSkeletalAnimationTrack>(Track))
209       Объявляет — const TArray<UMovieSceneSection*>& Sections = AnimTrack->GetAllSections();
210       Объявляет — bool bItMatches = false;
211       Цикл — for (int32 Index = 0; Index < LinkedItems.Num(); ++Index)
213         Объявляет — FLevelSequenceAnimSequenceLinkItem* Item = LinkedItems[Index];
214         Если (Item && Item->bAutoBake == true)
216           Цикл — for (int32 SectionIndex = 0; SectionIndex < Sections.Num(); ++SectionIndex)
218             Если (UMovieSceneSkeletalAnimationSection* AnimSection = Cast<UMovieSceneSkeletalAnimationSection>(Sections[SectionIndex]))
220               Объявляет — UAnimSequence* LinkedAnimSequence = Item->ResolveAnimSequence();
221               Если (LinkedAnimSequence && LinkedAnimSequence == AnimSection->Params.Animation)
223                 Записывает в bItMatches значение true
224                 Выходит из ближайшего цикла или switch — break;
230       Если (bItMatches)
232         Если (DisableTrackHelper(AnimTrack, !bIsolate))
234           Записывает в bWasChanged значение true
237       Иначе
239         Если (DisableTrackHelper(AnimTrack, bIsolate))
241           Записывает в bWasChanged значение true
245     Иначе
247       Объявляет — FString TrackName = Track->GetClass()->GetName();
248       Если (TrackName == FString("MovieSceneControlRigParameterTrack"))
250         Если (DisableTrackHelper(Track, bIsolate))
252           Записывает в bWasChanged значение true
257   Если (USequencerBakeSubsystem* SequencerBakeSubsystem = GEditor->GetEditorSubsystem<USequencerBakeSubsystem>())
259     Если (TSharedPtr<UE::Sequencer::FSequencerBaker> SequencerBaker = SequencerBakeSubsystem->GetSequencerBaker(SequencerPtr))
261       Вызывает SequencerBaker->IgnoreLastChange()
265 Возвращает bWasChanged
```

<a id="sym-1064346"></a>

## FDefaultLinkedAnimTrackProvider::UpdateLinkedAnimSectionRange

Source/Editor/MovieSceneTools/Private/TrackEditors/DefaultLinkedAnimTrackProvider.cpp, строка 268 · function

```
void FDefaultLinkedAnimTrackProvider::UpdateLinkedAnimSectionRange(const TWeakPtr<ISequencer> & InSequencer,FGuid BindingID)
```

AST · строки 268–329

```
270 Объявляет — TSharedPtr<ISequencer> SequencerPtr = InSequencer.Pin();
271 Если (!SequencerPtr.IsValid())
273   Завершает вызов без значения
275 Объявляет — ULevelSequence* LevelSequence = Cast<ULevelSequence>(SequencerPtr->GetFocusedMovieSceneSequence());
276 Если (LevelSequence && LevelSequence->GetClass()->ImplementsInterface(UInterface_AssetUserData::StaticClass()))
278   Объявляет — USequencerBakeSubsystem* SequencerBakeSubsystem = GEditor->GetEditorSubsystem<USequencerBakeSubsystem>();
279   Объявляет — TSharedPtr<UE::Sequencer::FSequencerBaker> SequencerBaker = SequencerBakeSubsystem ? SequencerBakeSubsystem->GetSequencerBaker(SequencerPtr) : nullptr;
280   Если (SequencerBaker.IsValid() == false)
282     Завершает вызов без значения
285   Если (IInterface_AssetUserData* AssetUserDataInterface = Cast< IInterface_AssetUserData >(LevelSequence))
287     Объявляет — ULevelSequenceAnimSequenceLink* LevelAnimLink = AssetUserDataInterface->GetAssetUserData< ULevelSequenceAnimSequenceLink >();
289     Объявляет — UMovieScene* MovieScene = SequencerPtr->GetFocusedMovieSceneSequence()->GetMovieScene();
290     Объявляет — TOptional<TRange<FFrameNumber>> OptionalRange = SequencerPtr->GetSubSequenceRange();
291     Объявляет — TRange<FFrameNumber> Range = OptionalRange.IsSet() ? OptionalRange.GetValue() : SequencerPtr->GetFocusedMovieSceneSequence()->GetMovieScene()->GetPlaybackRange();
293     Объявляет — TArray<FLevelSequenceAnimSequenceLinkItem*> LinkedItems = FCommonAnimationTrackEditor::GetLinkedAnimSequences(InSequencer, BindingID);
294     Если (LinkedItems.Num() > 0)
296       Объявляет — TArray<UMovieSceneTrack*> AllTracks = MovieScene->FindTracks(UMovieSceneTrack::StaticClass(), BindingID, NAME_None);
297       Перебор — for (UMovieSceneTrack* Track : AllTracks)
299         Если (UMovieSceneSkeletalAnimationTrack* AnimTrack = Cast<UMovieSceneSkeletalAnimationTrack>(Track))
301           Объявляет — const TArray<UMovieSceneSection*>& Sections = AnimTrack->GetAllSections();
302           Цикл — for (int32 Index = 0; Index < LinkedItems.Num(); ++Index)
304             Объявляет — FLevelSequenceAnimSequenceLinkItem* Item = LinkedItems[Index];
305             Если (Item && Item->bAutoBake == true && Item->bUseCustomTimeRange == false)
307               Цикл — for (int32 SectionIndex = 0; SectionIndex < Sections.Num(); ++SectionIndex)
309                 Если (UMovieSceneSkeletalAnimationSection* AnimSection = Cast<UMovieSceneSkeletalAnimationSection>(Sections[SectionIndex]))
311                   Объявляет — UAnimSequence* LinkedAnimSequence = Item->ResolveAnimSequence();
312                   Если (LinkedAnimSequence && LinkedAnimSequence == AnimSection->Params.Animation)
314                     Если (AnimSection->GetRange() != Range)
316                       Вызывает AnimSection->Modify()
317                       Вызывает AnimSection->SetRange(Range)
```

<a id="sym-1064347"></a>

## FDefaultLinkedAnimTrackProvider::DeleteLinkedAnimTrack

Source/Editor/MovieSceneTools/Private/TrackEditors/DefaultLinkedAnimTrackProvider.cpp, строка 331 · function

```
bool FDefaultLinkedAnimTrackProvider::DeleteLinkedAnimTrack(const TWeakPtr<ISequencer> & InSequencer,FGuid BindingID)
```

AST · строки 331–348

```
333 Объявляет — TSharedPtr<ISequencer> SequencerPtr = InSequencer.Pin();
334 Если (!SequencerPtr.IsValid())
336   Возвращает false
338 Если (UMovieSceneTrack* Track = GetLinkedAnimTrack(InSequencer, BindingID))
340   Если (UMovieScene* MovieScene = SequencerPtr->GetFocusedMovieSceneSequence()->GetMovieScene())
342     Вызывает MovieScene->Modify()
343     Вызывает MovieScene->RemoveTrack(*Track)
344     Возвращает true
347 Возвращает false
```

<a id="sym-1064348"></a>

## FDefaultLinkedAnimTrackProvider::GetLinkedAnimTrackPriority

Source/Editor/MovieSceneTools/Private/TrackEditors/DefaultLinkedAnimTrackProvider.h, строка 17 · function

```
int32 FDefaultLinkedAnimTrackProvider::GetLinkedAnimTrackPriority() const
```

AST · строки 17–17

```
17 Возвращает 100
```

<a id="sym-1064349"></a>

## FDefaultLinkedAnimTrackProvider::CanHandleBinding

Source/Editor/MovieSceneTools/Private/TrackEditors/DefaultLinkedAnimTrackProvider.h, строка 18 · prototype

```
bool FDefaultLinkedAnimTrackProvider::CanHandleBinding(const TWeakPtr<ISequencer> & InSequencer,FGuid BindingID) const
```

[Разбор связанной реализации](symbols-1065.md#sym-1064342)

<a id="sym-1064350"></a>

## FDefaultLinkedAnimTrackProvider::GetLinkedAnimTrack

Source/Editor/MovieSceneTools/Private/TrackEditors/DefaultLinkedAnimTrackProvider.h, строка 19 · prototype

```
UMovieSceneTrack * FDefaultLinkedAnimTrackProvider::GetLinkedAnimTrack(const TWeakPtr<ISequencer> & InSequencer,FGuid BindingID) const
```

[Разбор связанной реализации](symbols-1065.md#sym-1064343)

<a id="sym-1064351"></a>

## FDefaultLinkedAnimTrackProvider::GetOrCreateLinkedAnimTrack

Source/Editor/MovieSceneTools/Private/TrackEditors/DefaultLinkedAnimTrackProvider.h, строка 20 · prototype

```
UMovieSceneTrack * FDefaultLinkedAnimTrackProvider::GetOrCreateLinkedAnimTrack(const TWeakPtr<ISequencer> & InSequencer,FGuid BindingID,UE::Sequencer::FCommonAnimationTrackEditor & TrackEditor)
```

Реализация для этой записи пока не установлена.

<a id="sym-1064352"></a>

## FDefaultLinkedAnimTrackProvider::IsolateLinkedAnimTrack

Source/Editor/MovieSceneTools/Private/TrackEditors/DefaultLinkedAnimTrackProvider.h, строка 21 · prototype

```
bool FDefaultLinkedAnimTrackProvider::IsolateLinkedAnimTrack(const TWeakPtr<ISequencer> & InSequencer,FGuid BindingID,bool bIsolate)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064345)

<a id="sym-1064353"></a>

## FDefaultLinkedAnimTrackProvider::UpdateLinkedAnimSectionRange

Source/Editor/MovieSceneTools/Private/TrackEditors/DefaultLinkedAnimTrackProvider.h, строка 22 · prototype

```
void FDefaultLinkedAnimTrackProvider::UpdateLinkedAnimSectionRange(const TWeakPtr<ISequencer> & InSequencer,FGuid BindingID)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064346)

<a id="sym-1064354"></a>

## FDefaultLinkedAnimTrackProvider::DeleteLinkedAnimTrack

Source/Editor/MovieSceneTools/Private/TrackEditors/DefaultLinkedAnimTrackProvider.h, строка 23 · prototype

```
bool FDefaultLinkedAnimTrackProvider::DeleteLinkedAnimTrack(const TWeakPtr<ISequencer> & InSequencer,FGuid BindingID)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064347)

<a id="sym-1064355"></a>

## FEventTrackEditor::CreateTrackEditor

Source/Editor/MovieSceneTools/Private/TrackEditors/EventTrackEditor.cpp, строка 34 · function

```
TSharedRef<ISequencerTrackEditor> FEventTrackEditor::CreateTrackEditor(TSharedRef<ISequencer> InSequencer)
```

AST · строки 34–37

```
36 Возвращает MakeShareable(new FEventTrackEditor(InSequencer))
```

<a id="sym-1064356"></a>

## FEventTrackEditor::MakeSectionInterface

Source/Editor/MovieSceneTools/Private/TrackEditors/EventTrackEditor.cpp, строка 40 · function

```
TSharedRef<ISequencerSection> FEventTrackEditor::MakeSectionInterface(UMovieSceneSection & SectionObject,UMovieSceneTrack & Track,FGuid ObjectBinding)
```

AST · строки 40–56

```
42 Если (SectionObject.IsA<UMovieSceneEventSection>())
44   Возвращает MakeShared<FEventSection>(SectionObject, GetSequencer())
46 Иначе
46   Если (SectionObject.IsA<UMovieSceneEventTriggerSection>())
48     Возвращает MakeShared<FEventTriggerSection>(SectionObject, GetSequencer())
50   Иначе
50     Если (SectionObject.IsA<UMovieSceneEventRepeaterSection>())
52       Возвращает MakeShared<FEventRepeaterSection>(SectionObject, GetSequencer())
55 Возвращает MakeShared<FSequencerSection>(SectionObject)
```

<a id="sym-1064357"></a>

## FEventTrackEditor::FEventTrackEditor

Source/Editor/MovieSceneTools/Private/TrackEditors/EventTrackEditor.cpp, строка 62 · function

```
FEventTrackEditor::FEventTrackEditor(TSharedRef<ISequencer> InSequencer)
```

AST · строки 62–64

```
63 Инициализирует — : FMovieSceneTrackEditor(InSequencer)
64 Пустое тело функции.
```

<a id="sym-1064358"></a>

## FEventTrackEditor::AddEventSubMenu

Source/Editor/MovieSceneTools/Private/TrackEditors/EventTrackEditor.cpp, строка 70 · function

```
void FEventTrackEditor::AddEventSubMenu(FMenuBuilder & MenuBuilder,TArray<FGuid> ObjectBindings)
```

AST · строки 70–89

```
72 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("AddNewTriggerSection", "Trigger"), LOCTEXT("AddNewTriggerSectionTooltip", "Adds a new section that can trigger a specific event at a specific time"), FSlateIcon(), FUIAction( FExecuteAction::CreateRaw(this, &FEventTrackEditor::HandleAddEventTrackMenuEntryExecute, ObjectBindings, UMovieSceneEventTriggerSection::StaticClass()) ) )
81 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("AddNewRepeaterSection", "Repeater"), LOCTEXT("AddNewRepeaterSectionTooltip", "Adds a new section that triggers an event every time it's evaluated"), FSlateIcon(), FUIAction( FExecuteAction::CreateRaw(this, &FEventTrackEditor::HandleAddEventTrackMenuEntryExecute, ObjectBindings, UMovieSceneEventRepeaterSection::StaticClass()) ) )
```

<a id="sym-1064359"></a>

## FEventTrackEditor::GetDisplayName

Source/Editor/MovieSceneTools/Private/TrackEditors/EventTrackEditor.cpp, строка 91 · function

```
FText FEventTrackEditor::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "EventTrackEditor_DisplayName", "Event". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 91–94

```
93 Возвращает LOCTEXT("EventTrackEditor_DisplayName", "Event")
```

<a id="sym-1064360"></a>

## FEventTrackEditor::BuildAddTrackMenu

Source/Editor/MovieSceneTools/Private/TrackEditors/EventTrackEditor.cpp, строка 96 · function

```
void FEventTrackEditor::BuildAddTrackMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 96–111

```
98 Объявляет — UMovieSceneSequence* RootMovieSceneSequence = GetSequencer()->GetRootMovieSceneSequence();
99 Объявляет — FMovieSceneSequenceEditor* SequenceEditor = FMovieSceneSequenceEditor::Find(RootMovieSceneSequence);
101 Если (SequenceEditor && SequenceEditor->SupportsEvents(RootMovieSceneSequence))
103   Вызывает MenuBuilder.AddSubMenu( LOCTEXT("AddEventTrack", "Event Track"), LOCTEXT("AddEventTooltip", "Adds a new event track that can trigger events on the timeline."), FNewMenuDelegate::CreateRaw(this, &FEventTrackEditor::AddEventSubMenu, TArray<FGuid>()), false, FSlateIcon(FAppStyle::GetAppStyleSetName(), "Sequencer.Tracks.Event") )
```

<a id="sym-1064361"></a>

## FEventTrackEditor::BuildObjectBindingTrackMenu

Source/Editor/MovieSceneTools/Private/TrackEditors/EventTrackEditor.cpp, строка 113 · function

```
void FEventTrackEditor::BuildObjectBindingTrackMenu(FMenuBuilder & MenuBuilder,const TArray<FGuid> & ObjectBindings,const UClass * ObjectClass)
```

AST · строки 113–126

```
115 Объявляет — UMovieSceneSequence* RootMovieSceneSequence = GetSequencer()->GetRootMovieSceneSequence();
116 Объявляет — FMovieSceneSequenceEditor* SequenceEditor = FMovieSceneSequenceEditor::Find(RootMovieSceneSequence);
118 Если (SequenceEditor && SequenceEditor->SupportsEvents(RootMovieSceneSequence))
120   Вызывает MenuBuilder.AddSubMenu( LOCTEXT("AddEventTrack_ObjectBinding", "Event"), LOCTEXT("AddEventTooltip_ObjectBinding", "Adds a new event track that will trigger events on this object binding."), FNewMenuDelegate::CreateRaw(this, &FEventTrackEditor::AddEventSubMenu, ObjectBindings) )
```

<a id="sym-1064362"></a>

## FEventTrackEditor::BuildOutlinerEditWidget

Source/Editor/MovieSceneTools/Private/TrackEditors/EventTrackEditor.cpp, строка 128 · function

```
TSharedPtr<SWidget> FEventTrackEditor::BuildOutlinerEditWidget(const FGuid & ObjectBinding,UMovieSceneTrack * Track,const FBuildEditWidgetParams & Params)
```

AST · строки 128–170

```
130 Вызывает check(Track)
132 Объявляет — TSharedPtr<ISequencer> SequencerPtr = GetSequencer();
133 Если (!SequencerPtr.IsValid())
135   Возвращает SNullWidget::NullWidget
138 Объявляет — TWeakObjectPtr<UMovieSceneTrack> WeakTrack = Track;
139 Объявляет — const int32 RowIndex = Params.TrackInsertRowIndex;
140 Объявляет — auto SubMenuCallback = [this, WeakTrack, RowIndex] { FMenuBuilder MenuBuilder(true, nullptr); UMovieSceneTrack* TrackPtr = WeakTrack.Get(); if (TrackPtr) { MenuBuilder.AddMenuEntry( LOCTEXT("AddNewTriggerSection", "Trigger"), LOCTEXT("AddNewTriggerSectionTooltip", "Adds a new section that can trigger a specific event at a specific time"), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(this, &FEventTrackEditor::CreateNewSection, TrackPtr, RowIndex + 1, UMovieSceneEventTriggerSection::StaticClass(), true)) ); MenuBuilder.AddMenuEntry( LOCTEXT("AddNewRepeaterSection", "Repeater"), LOCTEXT("AddNewRepeaterSectionTooltip", "Adds a new section that triggers an event every time it's evaluated"), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(this, &FEventTrackEditor::CreateNewSection, TrackPtr, RowIndex + 1, UMovieSceneEventRepeaterSection::StaticClass(), true)) ); } else { MenuBuilder.AddWidget(SNew(STextBlock).Text(LOCTEXT("InvalidTrack", "Track is no longer valid")), FText(), true); } return MenuBuilder.MakeWidget(); };
169 Возвращает UE::Sequencer::MakeAddButton(LOCTEXT("AddSection", "Section"), FOnGetContent::CreateLambda(SubMenuCallback), Params.ViewModel)
```

<a id="sym-1064363"></a>

## FEventTrackEditor::BuildOutlinerEditWidget::__anon1849e9c00102

Source/Editor/MovieSceneTools/Private/TrackEditors/EventTrackEditor.cpp, строка 141 · function

```
FEventTrackEditor::BuildOutlinerEditWidget::__anon1849e9c00102
```

Лямбда AST · строки 141–167

```
140 Захват лямбды — [this, WeakTrack, RowIndex]
142 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
144 Объявляет — UMovieSceneTrack* TrackPtr = WeakTrack.Get();
145 Если (TrackPtr)
147   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("AddNewTriggerSection", "Trigger"), LOCTEXT("AddNewTriggerSectionTooltip", "Adds a new section that can trigger a specific event at a specific time"), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(this, &FEventTrackEditor::CreateNewSection, TrackPtr, RowIndex + 1, UMovieSceneEventTriggerSection::StaticClass(), true)) )
154   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("AddNewRepeaterSection", "Repeater"), LOCTEXT("AddNewRepeaterSectionTooltip", "Adds a new section that triggers an event every time it's evaluated"), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(this, &FEventTrackEditor::CreateNewSection, TrackPtr, RowIndex + 1, UMovieSceneEventRepeaterSection::StaticClass(), true)) )
161 Иначе
163   Вызывает MenuBuilder.AddWidget(SNew(STextBlock).Text(LOCTEXT("InvalidTrack", "Track is no longer valid")), FText(), true)
166 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-1064364"></a>

## FEventTrackEditor::BuildTrackContextMenu

Source/Editor/MovieSceneTools/Private/TrackEditors/EventTrackEditor.cpp, строка 172 · function

```
void FEventTrackEditor::BuildTrackContextMenu(FMenuBuilder & MenuBuilder,UMovieSceneTrack * Track)
```

AST · строки 172–242

```
174 Объявляет — UMovieSceneEventTrack* EventTrack = CastChecked<UMovieSceneEventTrack>(Track);
175 Объявляет — FProperty* EventPositionProperty = FindFProperty<FProperty>(Track->GetClass(), GET_MEMBER_NAME_STRING_CHECKED(UMovieSceneEventTrack, EventPosition));
177 Объявляет — FGuid ObjectBinding;
178 Вызывает EventTrack->GetTypedOuter<UMovieScene>()->FindTrackBinding(*EventTrack, ObjectBinding)
181 Операция — class FEventTrackCustomization : public IDetailCustomization { public: FGuid ObjectBindingID; FEventTrackCustomization(const FGuid& InObjectBindingID) : ObjectBindingID(InObjectBindingID) {} virtual void CustomizeDetails(IDetailLayoutBuilder& DetailBuilder) override { DetailBuilder.HideCategory("Track"); DetailBuilder.HideCategory("General"); } }
197 Объявляет — auto PopulateSubMenu = [this, EventTrack, ObjectBinding](FMenuBuilder& SubMenuBuilder) { TSharedPtr<ISequencer> Sequencer = GetSequencer(); FPropertyEditorModule& PropertyEditor = FModuleManager::Get().LoadModuleChecked<FPropertyEditorModule>("PropertyEditor"); // Create a details view for the track FDetailsViewArgs DetailsViewArgs; DetailsViewArgs.bAllowSearch = false; DetailsViewArgs.NameAreaSettings = FDetailsViewArgs::HideNameArea; DetailsViewArgs.bHideSelectionTip = true; DetailsViewArgs.DefaultsOnlyVisibility = EEditDefaultsOnlyNodeVisibility::Automatic; DetailsViewArgs.bShowOptions = false; DetailsViewArgs.ColumnWidth = 0.55f; TSharedRef<IDetailsView> DetailsView = PropertyEditor.CreateDetailView(DetailsViewArgs); // Register the custom type layout for the class FOnGetDetailCustomizationInstance CreateInstance = FOnGetDetailCustomizationInstance::CreateLambda([ObjectBinding]{ return MakeShared<FEventTrackCustomization>(ObjectBinding); }); DetailsView->RegisterInstancedCustomPropertyLayout(UMovieSceneEventTrack::StaticClass(), CreateInstance); if (Sequencer.IsValid()) { Sequencer->OnInitializeDetailsPanel().Broadcast(DetailsView, Sequencer.ToSharedRef()); } // Assign the object DetailsView->SetObject(EventTrack, true); const float WidthOverride = Sequencer.IsValid() ? Sequencer->GetSequencerSettings()->GetAssetBrowserWidth() : 500.f; const float HeightOverride = Sequencer.IsValid() ? Sequencer->GetSequencerSettings()->GetAssetBrowserHeight() : 400.f; // Add it to the menu TSharedRef< SWidget > DetailsViewWidget = SNew(SBox) .WidthOverride(WidthOverride) .HeightOverride(HeightOverride) [ DetailsView ]; SubMenuBuilder.AddWidget(DetailsViewWidget, FText(), true, false); };
241 Вызывает MenuBuilder.AddSubMenu(LOCTEXT("Properties_MenuText", "Properties"), FText(), FNewMenuDelegate::CreateLambda(PopulateSubMenu))
```

<a id="sym-1064365"></a>

## FEventTrackEditor::BuildTrackContextMenu::FEventTrackCustomization::FEventTrackCustomization

Source/Editor/MovieSceneTools/Private/TrackEditors/EventTrackEditor.cpp, строка 186 · function

```
FEventTrackEditor::BuildTrackContextMenu::FEventTrackCustomization::FEventTrackCustomization(const FGuid & InObjectBindingID)
```

AST · строки 186–188

```
187 Инициализирует — : ObjectBindingID(InObjectBindingID)
188 Пустое тело функции.
```

<a id="sym-1064366"></a>

## FEventTrackEditor::BuildTrackContextMenu::FEventTrackCustomization::CustomizeDetails

Source/Editor/MovieSceneTools/Private/TrackEditors/EventTrackEditor.cpp, строка 190 · function

```
void FEventTrackEditor::BuildTrackContextMenu::FEventTrackCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 190–194

```
192 Вызывает DetailBuilder.HideCategory("Track")
193 Вызывает DetailBuilder.HideCategory("General")
```

<a id="sym-1064367"></a>

## FEventTrackEditor::BuildTrackContextMenu::__anon1849e9c00202

Source/Editor/MovieSceneTools/Private/TrackEditors/EventTrackEditor.cpp, строка 198 · function

```
FEventTrackEditor::BuildTrackContextMenu::__anon1849e9c00202(FMenuBuilder& SubMenuBuilder)
```

Лямбда AST · строки 198–239

```
197 Захват лямбды — [this, EventTrack, ObjectBinding]
199 Объявляет — TSharedPtr<ISequencer> Sequencer = GetSequencer();
201 Объявляет — FPropertyEditorModule& PropertyEditor = FModuleManager::Get().LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
204 Объявляет — FDetailsViewArgs DetailsViewArgs;
205 Записывает в DetailsViewArgs.bAllowSearch значение false
206 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
207 Записывает в DetailsViewArgs.bHideSelectionTip значение true
208 Записывает в DetailsViewArgs.DefaultsOnlyVisibility значение EEditDefaultsOnlyNodeVisibility::Automatic
209 Записывает в DetailsViewArgs.bShowOptions значение false
210 Записывает в DetailsViewArgs.ColumnWidth значение 0.55f
212 Объявляет — TSharedRef<IDetailsView> DetailsView = PropertyEditor.CreateDetailView(DetailsViewArgs);
215 Объявляет — FOnGetDetailCustomizationInstance CreateInstance = FOnGetDetailCustomizationInstance::CreateLambda([ObjectBinding]{ return MakeShared<FEventTrackCustomization>(ObjectBinding); });
216 Вызывает DetailsView->RegisterInstancedCustomPropertyLayout(UMovieSceneEventTrack::StaticClass(), CreateInstance)
218 Если (Sequencer.IsValid())
220   Вызывает Sequencer->OnInitializeDetailsPanel().Broadcast(DetailsView, Sequencer.ToSharedRef())
224 Вызывает DetailsView->SetObject(EventTrack, true)
226 Объявляет — const float WidthOverride = Sequencer.IsValid() ? Sequencer->GetSequencerSettings()->GetAssetBrowserWidth() : 500.f;
227 Объявляет — const float HeightOverride = Sequencer.IsValid() ? Sequencer->GetSequencerSettings()->GetAssetBrowserHeight() : 400.f;
230 Объявляет — TSharedRef< SWidget > DetailsViewWidget = SNew(SBox) .WidthOverride(WidthOverride) .HeightOverride(HeightOverride) [ DetailsView ];
238 Вызывает SubMenuBuilder.AddWidget(DetailsViewWidget, FText(), true, false)
```

<a id="sym-1064368"></a>

## FEventTrackEditor::BuildTrackContextMenu::__anon1849e9c00202::__anon1849e9c00302

Source/Editor/MovieSceneTools/Private/TrackEditors/EventTrackEditor.cpp, строка 215 · function

```
FEventTrackEditor::BuildTrackContextMenu::__anon1849e9c00202::__anon1849e9c00302
```

Лямбда AST · строки 215–215

```
215 Захват лямбды — [ObjectBinding]
215 Возвращает MakeShared<FEventTrackCustomization>(ObjectBinding)
```

<a id="sym-1064369"></a>

## FEventTrackEditor::SupportsType

Source/Editor/MovieSceneTools/Private/TrackEditors/EventTrackEditor.cpp, строка 245 · function

```
bool FEventTrackEditor::SupportsType(TSubclassOf<UMovieSceneTrack> Type) const
```

AST · строки 245–248

```
247 Возвращает (Type == UMovieSceneEventTrack::StaticClass())
```

<a id="sym-1064370"></a>

## FEventTrackEditor::SupportsSequence

Source/Editor/MovieSceneTools/Private/TrackEditors/EventTrackEditor.cpp, строка 250 · function

```
bool FEventTrackEditor::SupportsSequence(UMovieSceneSequence * InSequence) const
```

AST · строки 250–254

```
252 Объявляет — ETrackSupport TrackSupported = InSequence ? InSequence->IsTrackSupported(UMovieSceneEventTrack::StaticClass()) : ETrackSupport::NotSupported;
253 Возвращает TrackSupported == ETrackSupport::Supported
```

<a id="sym-1064371"></a>

## FEventTrackEditor::GetIconBrush

Source/Editor/MovieSceneTools/Private/TrackEditors/EventTrackEditor.cpp, строка 256 · function

```
const FSlateBrush * FEventTrackEditor::GetIconBrush() const
```

Возвращает результат FAppStyle::GetBrush с аргументами "Sequencer.Tracks.Event". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 256–259

```
258 Возвращает FAppStyle::GetBrush("Sequencer.Tracks.Event")
```

<a id="sym-1064372"></a>

## FEventTrackEditor::HandleAddEventTrackMenuEntryExecute

Source/Editor/MovieSceneTools/Private/TrackEditors/EventTrackEditor.cpp, строка 264 · function

```
void FEventTrackEditor::HandleAddEventTrackMenuEntryExecute(TArray<FGuid> InObjectBindingIDs,UClass * SectionType)
```

AST · строки 264–317

```
266 Объявляет — UMovieScene* FocusedMovieScene = GetFocusedMovieScene();
268 Если (FocusedMovieScene == nullptr)
270   Завершает вызов без значения
273 Если (FocusedMovieScene->IsReadOnly())
275   Завершает вызов без значения
278 Объявляет — const FScopedTransaction Transaction(NSLOCTEXT("Sequencer", "AddEventTrack_Transaction", "Add Event Track"));
279 Вызывает FocusedMovieScene->Modify()
281 Объявляет — TArray<UMovieSceneEventTrack*> NewTracks;
283 Перебор — for (FGuid InObjectBindingID : InObjectBindingIDs)
285   Если (InObjectBindingID.IsValid())
287     Объявляет — UMovieSceneEventTrack* NewObjectTrack = FocusedMovieScene->AddTrack<UMovieSceneEventTrack>(InObjectBindingID);
288     Вызывает NewTracks.Add(NewObjectTrack)
290     Если (GetSequencer().IsValid())
292       Вызывает GetSequencer()->OnAddTrack(NewObjectTrack, InObjectBindingID)
297 Если (!NewTracks.Num())
299   Объявляет — UMovieSceneEventTrack* NewTrack = FocusedMovieScene->AddTrack<UMovieSceneEventTrack>();
300   Вызывает NewTracks.Add(NewTrack)
301   Если (GetSequencer().IsValid())
303     Вызывает GetSequencer()->OnAddTrack(NewTrack, FGuid())
307 Вызывает check(NewTracks.Num() != 0)
309 Перебор — for (UMovieSceneEventTrack* NewTrack : NewTracks)
311   Вызывает CreateNewSection(NewTrack, 0, SectionType, false)
313   Вызывает NewTrack->SetDisplayName(LOCTEXT("TrackName", "Events"))
```

<a id="sym-1064373"></a>

## FEventTrackEditor::CreateNewSection

Source/Editor/MovieSceneTools/Private/TrackEditors/EventTrackEditor.cpp, строка 319 · function

```
void FEventTrackEditor::CreateNewSection(UMovieSceneTrack * Track,int32 RowIndex,UClass * SectionType,bool bSelect)
```

AST · строки 319–381

```
321 Объявляет — TSharedPtr<ISequencer> SequencerPtr = GetSequencer();
322 Если (SequencerPtr.IsValid())
324   Объявляет — UMovieScene* FocusedMovieScene = GetFocusedMovieScene();
325   Объявляет — FQualifiedFrameTime CurrentTime = SequencerPtr->GetLocalTime();
327   Объявляет — FScopedTransaction Transaction(LOCTEXT("CreateNewSectionTransactionText", "Add Section"));
329   Объявляет — UMovieSceneSection* NewSection = NewObject<UMovieSceneSection>(Track, SectionType, NAME_None, RF_Transactional);
330   Вызывает check(NewSection)
332   Объявляет — int32 OverlapPriority = 0;
333   Перебор — for (UMovieSceneSection* Section : Track->GetAllSections())
335     Если (Section->GetRowIndex() >= RowIndex)
337       Вызывает Section->SetRowIndex(Section->GetRowIndex() + 1)
339     Записывает в OverlapPriority значение FMath::Max(Section->GetOverlapPriority() + 1, OverlapPriority)
342   Вызывает Track->Modify()
344   Если (SectionType == UMovieSceneEventTriggerSection::StaticClass())
346     Вызывает NewSection->SetRange(TRange<FFrameNumber>::All())
348   Иначе
351     Объявляет — TRange<FFrameNumber> NewSectionRange;
353     Если (CurrentTime.Time.FrameNumber < FocusedMovieScene->GetPlaybackRange().GetUpperBoundValue())
355       Записывает в NewSectionRange значение TRange<FFrameNumber>(CurrentTime.Time.FrameNumber, FocusedMovieScene->GetPlaybackRange().GetUpperBoundValue())
357     Иначе
359       Объявляет — const float DefaultLengthInSeconds = 5.f;
360       Записывает в NewSectionRange значение TRange<FFrameNumber>(CurrentTime.Time.FrameNumber, CurrentTime.Time.FrameNumber + (DefaultLengthInSeconds * SequencerPtr->GetFocusedTickResolution()).FloorToFrame())
363     Вызывает NewSection->SetRange(NewSectionRange)
366   Вызывает NewSection->SetOverlapPriority(OverlapPriority)
367   Вызывает NewSection->SetRowIndex(RowIndex)
369   Вызывает Track->AddSection(*NewSection)
370   Вызывает Track->UpdateEasing()
372   Если (bSelect)
374     Вызывает SequencerPtr->EmptySelection()
375     Вызывает SequencerPtr->SelectSection(NewSection)
376     Вызывает SequencerPtr->ThrobSectionSelection()
379   Вызывает SequencerPtr->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::MovieSceneStructureItemAdded)
```

<a id="sym-1064374"></a>

## FEventTrackEditor::CreateTrackEditor

Source/Editor/MovieSceneTools/Private/TrackEditors/EventTrackEditor.h, строка 30 · prototype

```
TSharedRef<ISequencerTrackEditor> FEventTrackEditor::CreateTrackEditor(TSharedRef<ISequencer> InSequencer)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064355)

Комментарий исходника

```
Factory function to create an instance of this class (called by a sequencer).

@param InSequencer The sequencer instance to be used by this tool.
@return The new instance of this class.
```

<a id="sym-1064375"></a>

## FEventTrackEditor::FEventTrackEditor

Source/Editor/MovieSceneTools/Private/TrackEditors/EventTrackEditor.h, строка 39 · prototype

```
FEventTrackEditor::FEventTrackEditor(TSharedRef<ISequencer> InSequencer)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064357)

Комментарий исходника

```
Creates and initializes a new instance.

@param InSequencer The sequencer instance to be used by this tool.
```

<a id="sym-1064376"></a>

## FEventTrackEditor::GetDisplayName

Source/Editor/MovieSceneTools/Private/TrackEditors/EventTrackEditor.h, строка 45 · prototype

```
FText FEventTrackEditor::GetDisplayName() const
```

[Разбор связанной реализации](symbols-1065.md#sym-1064359)

<a id="sym-1064377"></a>

## FEventTrackEditor::BuildAddTrackMenu

Source/Editor/MovieSceneTools/Private/TrackEditors/EventTrackEditor.h, строка 46 · prototype

```
void FEventTrackEditor::BuildAddTrackMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064360)

<a id="sym-1064378"></a>

## FEventTrackEditor::BuildObjectBindingTrackMenu

Source/Editor/MovieSceneTools/Private/TrackEditors/EventTrackEditor.h, строка 47 · prototype

```
void FEventTrackEditor::BuildObjectBindingTrackMenu(FMenuBuilder & MenuBuilder,const TArray<FGuid> & ObjectBindings,const UClass * ObjectClass)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064361)

<a id="sym-1064379"></a>

## FEventTrackEditor::SupportsType

Source/Editor/MovieSceneTools/Private/TrackEditors/EventTrackEditor.h, строка 48 · prototype

```
bool FEventTrackEditor::SupportsType(TSubclassOf<UMovieSceneTrack> Type) const
```

[Разбор связанной реализации](symbols-1065.md#sym-1064369)

<a id="sym-1064380"></a>

## FEventTrackEditor::SupportsSequence

Source/Editor/MovieSceneTools/Private/TrackEditors/EventTrackEditor.h, строка 49 · prototype

```
bool FEventTrackEditor::SupportsSequence(UMovieSceneSequence * InSequence) const
```

[Разбор связанной реализации](symbols-1065.md#sym-1064370)

<a id="sym-1064381"></a>

## FEventTrackEditor::GetIconBrush

Source/Editor/MovieSceneTools/Private/TrackEditors/EventTrackEditor.h, строка 50 · prototype

```
const FSlateBrush * FEventTrackEditor::GetIconBrush() const
```

[Разбор связанной реализации](symbols-1065.md#sym-1064371)

<a id="sym-1064382"></a>

## FEventTrackEditor::BuildTrackContextMenu

Source/Editor/MovieSceneTools/Private/TrackEditors/EventTrackEditor.h, строка 51 · prototype

```
void FEventTrackEditor::BuildTrackContextMenu(FMenuBuilder & MenuBuilder,UMovieSceneTrack * Track)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064364)

<a id="sym-1064383"></a>

## FEventTrackEditor::BuildOutlinerEditWidget

Source/Editor/MovieSceneTools/Private/TrackEditors/EventTrackEditor.h, строка 52 · prototype

```
TSharedPtr<SWidget> FEventTrackEditor::BuildOutlinerEditWidget(const FGuid & ObjectBinding,UMovieSceneTrack * Track,const FBuildEditWidgetParams & Params)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064362)

<a id="sym-1064384"></a>

## FEventTrackEditor::MakeSectionInterface

Source/Editor/MovieSceneTools/Private/TrackEditors/EventTrackEditor.h, строка 55 · prototype

```
TSharedRef<ISequencerSection> FEventTrackEditor::MakeSectionInterface(UMovieSceneSection & SectionObject,UMovieSceneTrack & Track,FGuid ObjectBinding)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064356)

Комментарий исходника

```
~ FPropertyTrackEditor interface
```

<a id="sym-1064385"></a>

## FEventTrackEditor::AddEventSubMenu

Source/Editor/MovieSceneTools/Private/TrackEditors/EventTrackEditor.h, строка 59 · prototype

```
void FEventTrackEditor::AddEventSubMenu(FMenuBuilder & MenuBuilder,TArray<FGuid>)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064358)

<a id="sym-1064386"></a>

## FEventTrackEditor::HandleAddEventTrackMenuEntryExecute

Source/Editor/MovieSceneTools/Private/TrackEditors/EventTrackEditor.h, строка 62 · prototype

```
void FEventTrackEditor::HandleAddEventTrackMenuEntryExecute(TArray<FGuid> InObjectBindingIDs,UClass * SectionType)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064372)

Комментарий исходника

```
Callback for executing the "Add Event Track" menu entry.
```

<a id="sym-1064387"></a>

## FEventTrackEditor::CreateNewSection

Source/Editor/MovieSceneTools/Private/TrackEditors/EventTrackEditor.h, строка 64 · prototype

```
void FEventTrackEditor::CreateNewSection(UMovieSceneTrack * Track,int32 RowIndex,UClass * SectionType,bool bSelect)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064373)

<a id="sym-1064388"></a>

## FFadeSection::FFadeSection

Source/Editor/MovieSceneTools/Private/TrackEditors/FadeTrackEditor.cpp, строка 57 · function

```
FFadeSection::FFadeSection(UMovieSceneSection & InSectionObject)
```

AST · строки 57–57

```
57 Инициализирует — : FSequencerSection(InSectionObject)
57 Пустое тело функции.
```

<a id="sym-1064389"></a>

## FFadeSection::OnPaintSection

Source/Editor/MovieSceneTools/Private/TrackEditors/FadeTrackEditor.cpp, строка 61 · function

```
int32 FFadeSection::OnPaintSection(FSequencerSectionPainter & Painter) const
```

AST · строки 61–105

```
63 Объявляет — int32 LayerId = Painter.PaintSectionBackground();
65 Объявляет — const ESlateDrawEffect DrawEffects = Painter.bParentEnabled ? ESlateDrawEffect::None : ESlateDrawEffect::DisabledEffect;
67 Объявляет — FVector2D GradientSize = FVector2D( Painter.SectionGeometry.Size.X - 2.f, Painter.SectionGeometry.Size.Y - 3.0f );
68 Объявляет — FPaintGeometry PaintGeometry = Painter.SectionGeometry.ToPaintGeometry( GradientSize, FSlateLayoutTransform(FVector2f( 1.f, 3.f )) );
70 Объявляет — const UMovieSceneFadeSection* FadeSection = Cast<const UMovieSceneFadeSection>( WeakSection.Get() );
72 Объявляет — FTimeToPixel TimeConverter = Painter.GetTimeConverter();
73 Объявляет — FFrameRate TickResolution = TimeConverter.GetTickResolution();
75 Объявляет — const double StartTimeSeconds = TimeConverter.PixelToSeconds(1.f);
76 Объявляет — const double EndTimeSeconds = TimeConverter.PixelToSeconds(Painter.SectionGeometry.GetLocalSize().X-2.f);
77 Объявляет — const double TimeThreshold = FMath::Max(0.0001, TimeConverter.PixelToSeconds(5) - TimeConverter.PixelToSeconds(0));
78 Объявляет — const double DurationSeconds = EndTimeSeconds - StartTimeSeconds;
80 Объявляет — TArray<TTuple<double, double>> CurvePoints;
81 Вызывает FadeSection->FloatCurve.PopulateCurvePoints(StartTimeSeconds, EndTimeSeconds, TimeThreshold, 0.1f, TickResolution, CurvePoints)
83 Объявляет — TArray<FSlateGradientStop> GradientStops;
84 Перебор — for (TTuple<double, double> Vector : CurvePoints)
86   Вызывает GradientStops.Add( FSlateGradientStop( FVector2D( (Vector.Get<0>() - StartTimeSeconds) / DurationSeconds * Painter.SectionGeometry.Size.X, 0 ), FadeSection->FadeColor.CopyWithNewOpacity(Vector.Get<1>()) ) )
92 Если ( GradientStops.Num() > 0 )
94   Вызывает FSlateDrawElement::MakeGradient( Painter.DrawElements, Painter.LayerId + 1, PaintGeometry, GradientStops, Orient_Vertical, DrawEffects )
104 Возвращает LayerId + 1
```

<a id="sym-1064390"></a>

## FFadeTrackEditor::CreateTrackEditor

Source/Editor/MovieSceneTools/Private/TrackEditors/FadeTrackEditor.cpp, строка 112 · function

```
TSharedRef<ISequencerTrackEditor> FFadeTrackEditor::CreateTrackEditor(TSharedRef<ISequencer> InSequencer)
```

AST · строки 112–115

```
114 Возвращает MakeShareable(new FFadeTrackEditor(InSequencer))
```

<a id="sym-1064391"></a>

## FFadeTrackEditor::FFadeTrackEditor

Source/Editor/MovieSceneTools/Private/TrackEditors/FadeTrackEditor.cpp, строка 121 · function

```
FFadeTrackEditor::FFadeTrackEditor(TSharedRef<ISequencer> InSequencer)
```

AST · строки 121–123

```
122 Инициализирует — : FKeyframeTrackEditor(InSequencer)
123 Пустое тело функции.
```

<a id="sym-1064392"></a>

## FFadeTrackEditor::GetDisplayName

Source/Editor/MovieSceneTools/Private/TrackEditors/FadeTrackEditor.cpp, строка 128 · function

```
FText FFadeTrackEditor::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "FadeTrackEditor_DisplayName", "Fade". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 128–131

```
130 Возвращает LOCTEXT("FadeTrackEditor_DisplayName", "Fade")
```

<a id="sym-1064393"></a>

## FFadeTrackEditor::MakeSectionInterface

Source/Editor/MovieSceneTools/Private/TrackEditors/FadeTrackEditor.cpp, строка 133 · function

```
TSharedRef<ISequencerSection> FFadeTrackEditor::MakeSectionInterface(UMovieSceneSection & SectionObject,UMovieSceneTrack & Track,FGuid ObjectBinding)
```

AST · строки 133–136

```
135 Возвращает MakeShareable(new FFadeSection(SectionObject))
```

<a id="sym-1064394"></a>

## FFadeTrackEditor::BuildAddTrackMenu

Source/Editor/MovieSceneTools/Private/TrackEditors/FadeTrackEditor.cpp, строка 138 · function

```
void FFadeTrackEditor::BuildAddTrackMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 138–149

```
140 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("AddFadeTrack", "Fade Track"), LOCTEXT("AddFadeTrackTooltip", "Adds a new track that controls the fade of the sequence."), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Sequencer.Tracks.Fade"), FUIAction( FExecuteAction::CreateRaw(this, &FFadeTrackEditor::HandleAddFadeTrackMenuEntryExecute), FCanExecuteAction::CreateRaw(this, &FFadeTrackEditor::HandleAddFadeTrackMenuEntryCanExecute) ) )
```

<a id="sym-1064395"></a>

## FFadeTrackEditor::SupportsSequence

Source/Editor/MovieSceneTools/Private/TrackEditors/FadeTrackEditor.cpp, строка 151 · function

```
bool FFadeTrackEditor::SupportsSequence(UMovieSceneSequence * InSequence) const
```

AST · строки 151–155

```
153 Объявляет — ETrackSupport TrackSupported = InSequence ? InSequence->IsTrackSupported(UMovieSceneFadeTrack::StaticClass()) : ETrackSupport::NotSupported;
154 Возвращает TrackSupported == ETrackSupport::Supported
```

<a id="sym-1064396"></a>

## FFadeTrackEditor::SupportsType

Source/Editor/MovieSceneTools/Private/TrackEditors/FadeTrackEditor.cpp, строка 157 · function

```
bool FFadeTrackEditor::SupportsType(TSubclassOf<UMovieSceneTrack> Type) const
```

AST · строки 157–160

```
159 Возвращает (Type == UMovieSceneFadeTrack::StaticClass())
```

<a id="sym-1064397"></a>

## FFadeTrackEditor::GetIconBrush

Source/Editor/MovieSceneTools/Private/TrackEditors/FadeTrackEditor.cpp, строка 162 · function

```
const FSlateBrush * FFadeTrackEditor::GetIconBrush() const
```

Возвращает результат FAppStyle::GetBrush с аргументами "Sequencer.Tracks.Fade". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 162–165

```
164 Возвращает FAppStyle::GetBrush("Sequencer.Tracks.Fade")
```

<a id="sym-1064398"></a>

## FFadeTrackEditor::HandleAddFadeTrackMenuEntryExecute

Source/Editor/MovieSceneTools/Private/TrackEditors/FadeTrackEditor.cpp, строка 171 · function

```
void FFadeTrackEditor::HandleAddFadeTrackMenuEntryExecute()
```

AST · строки 171–209

```
173 Объявляет — UMovieScene* MovieScene = GetFocusedMovieScene();
175 Если (MovieScene == nullptr)
177   Завершает вызов без значения
180 Если (MovieScene->IsReadOnly())
182   Завершает вызов без значения
185 Объявляет — UMovieSceneTrack* FadeTrack = MovieScene->FindTrack<UMovieSceneFadeTrack>();
187 Если (FadeTrack != nullptr)
189   Завершает вызов без значения
192 Объявляет — const FScopedTransaction Transaction(LOCTEXT("AddFadeTrack_Transaction", "Add Fade Track"));
194 Вызывает MovieScene->Modify()
196 Записывает в FadeTrack значение FindOrCreateRootTrack<UMovieSceneFadeTrack>().Track
197 Вызывает check(FadeTrack)
199 Объявляет — UMovieSceneSection* NewSection = FadeTrack->CreateNewSection();
200 Вызывает check(NewSection)
202 Вызывает FadeTrack->Modify()
203 Вызывает FadeTrack->AddSection(*NewSection)
205 Если (GetSequencer().IsValid())
207   Вызывает GetSequencer()->OnAddTrack(FadeTrack, FGuid())
```

<a id="sym-1064399"></a>

## FFadeTrackEditor::HandleAddFadeTrackMenuEntryCanExecute

Source/Editor/MovieSceneTools/Private/TrackEditors/FadeTrackEditor.cpp, строка 211 · function

```
bool FFadeTrackEditor::HandleAddFadeTrackMenuEntryCanExecute() const
```

AST · строки 211–216

```
213 Объявляет — UMovieScene* FocusedMovieScene = GetFocusedMovieScene();
215 Возвращает ((FocusedMovieScene != nullptr) && (FocusedMovieScene->FindTrack<UMovieSceneFadeTrack>() == nullptr))
```

<a id="sym-1064400"></a>

## FFadeTrackEditor::CreateTrackEditor

Source/Editor/MovieSceneTools/Private/TrackEditors/FadeTrackEditor.h, строка 34 · prototype

```
TSharedRef<ISequencerTrackEditor> FFadeTrackEditor::CreateTrackEditor(TSharedRef<ISequencer> InSequencer)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064390)

Комментарий исходника

```
Factory function to create an instance of this class (called by a sequencer).

@param InSequencer The sequencer instance to be used by this tool.
@return The new instance of this class.
```

<a id="sym-1064401"></a>

## FFadeTrackEditor::FFadeTrackEditor

Source/Editor/MovieSceneTools/Private/TrackEditors/FadeTrackEditor.h, строка 43 · prototype

```
FFadeTrackEditor::FFadeTrackEditor(TSharedRef<ISequencer> InSequencer)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064391)

Комментарий исходника

```
Creates and initializes a new instance.

@param InSequencer The sequencer instance to be used by this tool.
```

<a id="sym-1064402"></a>

## FFadeTrackEditor::GetDisplayName

Source/Editor/MovieSceneTools/Private/TrackEditors/FadeTrackEditor.h, строка 49 · prototype

```
FText FFadeTrackEditor::GetDisplayName() const
```

[Разбор связанной реализации](symbols-1065.md#sym-1064392)

<a id="sym-1064403"></a>

## FFadeTrackEditor::MakeSectionInterface

Source/Editor/MovieSceneTools/Private/TrackEditors/FadeTrackEditor.h, строка 50 · prototype

```
TSharedRef<ISequencerSection> FFadeTrackEditor::MakeSectionInterface(UMovieSceneSection & SectionObject,UMovieSceneTrack & Track,FGuid ObjectBinding)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064393)

<a id="sym-1064404"></a>

## FFadeTrackEditor::BuildAddTrackMenu

Source/Editor/MovieSceneTools/Private/TrackEditors/FadeTrackEditor.h, строка 51 · prototype

```
void FFadeTrackEditor::BuildAddTrackMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064394)

<a id="sym-1064405"></a>

## FFadeTrackEditor::SupportsSequence

Source/Editor/MovieSceneTools/Private/TrackEditors/FadeTrackEditor.h, строка 52 · prototype

```
bool FFadeTrackEditor::SupportsSequence(UMovieSceneSequence * InSequence) const
```

[Разбор связанной реализации](symbols-1065.md#sym-1064395)

<a id="sym-1064406"></a>

## FFadeTrackEditor::SupportsType

Source/Editor/MovieSceneTools/Private/TrackEditors/FadeTrackEditor.h, строка 53 · prototype

```
bool FFadeTrackEditor::SupportsType(TSubclassOf<UMovieSceneTrack> Type) const
```

[Разбор связанной реализации](symbols-1065.md#sym-1064396)

<a id="sym-1064407"></a>

## FFadeTrackEditor::GetIconBrush

Source/Editor/MovieSceneTools/Private/TrackEditors/FadeTrackEditor.h, строка 54 · prototype

```
const FSlateBrush * FFadeTrackEditor::GetIconBrush() const
```

[Разбор связанной реализации](symbols-1065.md#sym-1064397)

<a id="sym-1064408"></a>

## FFadeTrackEditor::HandleAddFadeTrackMenuEntryExecute

Source/Editor/MovieSceneTools/Private/TrackEditors/FadeTrackEditor.h, строка 59 · prototype

```
void FFadeTrackEditor::HandleAddFadeTrackMenuEntryExecute()
```

[Разбор связанной реализации](symbols-1065.md#sym-1064398)

Комментарий исходника

```
Callback for executing the "Add Fade Track" menu entry.
```

<a id="sym-1064409"></a>

## FFadeTrackEditor::HandleAddFadeTrackMenuEntryCanExecute

Source/Editor/MovieSceneTools/Private/TrackEditors/FadeTrackEditor.h, строка 60 · prototype

```
bool FFadeTrackEditor::HandleAddFadeTrackMenuEntryCanExecute() const
```

[Разбор связанной реализации](symbols-1065.md#sym-1064399)

<a id="sym-1064410"></a>

## FLevelVisibilityTrackEditor::FLevelVisibilityTrackEditor

Source/Editor/MovieSceneTools/Private/TrackEditors/LevelVisibilityTrackEditor.cpp, строка 17 · function

```
FLevelVisibilityTrackEditor::FLevelVisibilityTrackEditor(TSharedRef<ISequencer> InSequencer)
```

AST · строки 17–19

```
18 Инициализирует — : FMovieSceneTrackEditor( InSequencer )
19 Пустое тело функции.
```

<a id="sym-1064411"></a>

## FLevelVisibilityTrackEditor::CreateTrackEditor

Source/Editor/MovieSceneTools/Private/TrackEditors/LevelVisibilityTrackEditor.cpp, строка 22 · function

```
TSharedRef<ISequencerTrackEditor> FLevelVisibilityTrackEditor::CreateTrackEditor(TSharedRef<ISequencer> InSequencer)
```

AST · строки 22–25

```
24 Возвращает MakeShareable( new FLevelVisibilityTrackEditor( InSequencer ) )
```

<a id="sym-1064412"></a>

## FLevelVisibilityTrackEditor::SupportsSequence

Source/Editor/MovieSceneTools/Private/TrackEditors/LevelVisibilityTrackEditor.cpp, строка 27 · function

```
bool FLevelVisibilityTrackEditor::SupportsSequence(UMovieSceneSequence * InSequence) const
```

AST · строки 27–31

```
29 Объявляет — ETrackSupport TrackSupported = InSequence ? InSequence->IsTrackSupported(UMovieSceneLevelVisibilityTrack::StaticClass()) : ETrackSupport::NotSupported;
30 Возвращает TrackSupported == ETrackSupport::Supported
```

<a id="sym-1064413"></a>

## FLevelVisibilityTrackEditor::SupportsType

Source/Editor/MovieSceneTools/Private/TrackEditors/LevelVisibilityTrackEditor.cpp, строка 33 · function

```
bool FLevelVisibilityTrackEditor::SupportsType(TSubclassOf<UMovieSceneTrack> Type) const
```

AST · строки 33–36

```
35 Возвращает Type == UMovieSceneLevelVisibilityTrack::StaticClass()
```

<a id="sym-1064414"></a>

## FLevelVisibilityTrackEditor::GetIconBrush

Source/Editor/MovieSceneTools/Private/TrackEditors/LevelVisibilityTrackEditor.cpp, строка 38 · function

```
const FSlateBrush * FLevelVisibilityTrackEditor::GetIconBrush() const
```

Возвращает результат FAppStyle::GetBrush с аргументами "Sequencer.Tracks.LevelVisibility". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–41

```
40 Возвращает FAppStyle::GetBrush("Sequencer.Tracks.LevelVisibility")
```

<a id="sym-1064415"></a>

## FLevelVisibilityTrackEditor::GetDisplayName

Source/Editor/MovieSceneTools/Private/TrackEditors/LevelVisibilityTrackEditor.cpp, строка 43 · function

```
FText FLevelVisibilityTrackEditor::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "LevelVisibilityTrackEditor_DisplayName", "Level Visibility". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–46

```
45 Возвращает LOCTEXT("LevelVisibilityTrackEditor_DisplayName", "Level Visibility")
```

<a id="sym-1064416"></a>

## FLevelVisibilityTrackEditor::MakeSectionInterface

Source/Editor/MovieSceneTools/Private/TrackEditors/LevelVisibilityTrackEditor.cpp, строка 48 · function

```
TSharedRef<ISequencerSection> FLevelVisibilityTrackEditor::MakeSectionInterface(UMovieSceneSection & SectionObject,UMovieSceneTrack & Track,FGuid ObjectBinding)
```

AST · строки 48–54

```
50 Объявляет — UMovieSceneLevelVisibilitySection* LevelVisibilitySection = Cast<UMovieSceneLevelVisibilitySection>(&SectionObject);
51 Вызывает check( SupportsType( SectionObject.GetOuter()->GetClass() ) && LevelVisibilitySection != nullptr )
53 Возвращает MakeShareable( new FLevelVisibilitySection( *LevelVisibilitySection ) )
```

<a id="sym-1064417"></a>

## FLevelVisibilityTrackEditor::BuildAddTrackMenu

Source/Editor/MovieSceneTools/Private/TrackEditors/LevelVisibilityTrackEditor.cpp, строка 56 · function

```
void FLevelVisibilityTrackEditor::BuildAddTrackMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 56–63

```
58 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("AddTrack", "Level Visibility Track" ), LOCTEXT("AddAdTrackToolTip", "Adds a new track which can control level visibility." ), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Sequencer.Tracks.LevelVisibility"), FUIAction( FExecuteAction::CreateRaw( this, &FLevelVisibilityTrackEditor::OnAddTrack ) ) )
```

<a id="sym-1064418"></a>

## FLevelVisibilityTrackEditor::BuildOutlinerEditWidget

Source/Editor/MovieSceneTools/Private/TrackEditors/LevelVisibilityTrackEditor.cpp, строка 66 · function

```
TSharedPtr<SWidget> FLevelVisibilityTrackEditor::BuildOutlinerEditWidget(const FGuid & ObjectBinding,UMovieSceneTrack * Track,const FBuildEditWidgetParams & Params)
```

AST · строки 66–72

```
68 Возвращает UE::Sequencer::MakeAddButton( LOCTEXT( "AddVisibilityTrigger", "Visibility Trigger" ), FOnGetContent::CreateSP( this, &FLevelVisibilityTrackEditor::BuildAddVisibilityTriggerMenu, Track ), Params.ViewModel)
```

<a id="sym-1064419"></a>

## FLevelVisibilityTrackEditor::BuildTrackContextMenu

Source/Editor/MovieSceneTools/Private/TrackEditors/LevelVisibilityTrackEditor.cpp, строка 74 · function

```
void FLevelVisibilityTrackEditor::BuildTrackContextMenu(FMenuBuilder & MenuBuilder,UMovieSceneTrack * Track)
```

AST · строки 74–100

```
76 Вызывает MenuBuilder.BeginSection("Level Visibility", LOCTEXT("LevelVisibilitySection", "Level Visibility"))
78 Объявляет — FFrameNumber CurrentTime = GetSequencer()->GetLocalTime().Time.FrameNumber;
80 Если (MovieSceneHelpers::FindSectionAtTime(Track->GetAllSections(), CurrentTime))
82   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT( "ReplaceCurentLevelVisibility", "Replace with Current Level Visibility" ), LOCTEXT( "ReplaceCurentLevelVisibilityTooltip", "Replace the existing sections with the current level visibility state" ), FSlateIcon(), FUIAction( FExecuteAction::CreateRaw(this, &FLevelVisibilityTrackEditor::OnSetCurrentLevelVisibility, Track )))
89 Иначе
91   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT( "AddCurentLevelVisibility", "Add from Current Level Visibility" ), LOCTEXT( "AddCurentLevelVisibilityTooltip", "Add new sections from the current level visibility state" ), FSlateIcon(), FUIAction( FExecuteAction::CreateRaw(this, &FLevelVisibilityTrackEditor::OnSetCurrentLevelVisibility, Track )))
99 Вызывает MenuBuilder.EndSection()
```

<a id="sym-1064420"></a>

## FLevelVisibilityTrackEditor::AddNewSection

Source/Editor/MovieSceneTools/Private/TrackEditors/LevelVisibilityTrackEditor.cpp, строка 103 · function

```
UMovieSceneLevelVisibilitySection * FLevelVisibilityTrackEditor::AddNewSection(UMovieScene * MovieScene,UMovieSceneTrack * LevelVisibilityTrack,ELevelVisibility Visibility)
```

AST · строки 103–125

```
105 Объявляет — const FScopedTransaction Transaction( LOCTEXT( "AddLevelVisibilitySection_Transaction", "Add Level Visibility Trigger" ) );
107 Вызывает LevelVisibilityTrack->Modify()
109 Объявляет — UMovieSceneLevelVisibilitySection* LevelVisibilitySection = CastChecked<UMovieSceneLevelVisibilitySection>( LevelVisibilityTrack->CreateNewSection() );
110 Вызывает LevelVisibilitySection->SetVisibility( Visibility )
112 Объявляет — TRange<FFrameNumber> SectionRange = MovieScene->GetPlaybackRange();
113 Вызывает LevelVisibilitySection->SetRange(SectionRange)
115 Объявляет — int32 RowIndex = -1;
116 Перебор — for ( const UMovieSceneSection* Section : LevelVisibilityTrack->GetAllSections() )
118   Записывает в RowIndex значение FMath::Max( RowIndex, Section->GetRowIndex() )
120 Вызывает LevelVisibilitySection->SetRowIndex(RowIndex + 1)
122 Вызывает LevelVisibilityTrack->AddSection( *LevelVisibilitySection )
124 Возвращает LevelVisibilitySection
```

<a id="sym-1064421"></a>

## FLevelVisibilityTrackEditor::OnAddTrack

Source/Editor/MovieSceneTools/Private/TrackEditors/LevelVisibilityTrackEditor.cpp, строка 128 · function

```
void FLevelVisibilityTrackEditor::OnAddTrack()
```

AST · строки 128–153

```
130 Объявляет — UMovieScene* FocusedMovieScene = GetFocusedMovieScene();
132 Если ( FocusedMovieScene == nullptr )
134   Завершает вызов без значения
137 Если (FocusedMovieScene->IsReadOnly())
139   Завершает вызов без значения
142 Объявляет — const FScopedTransaction Transaction( LOCTEXT( "AddLevelVisibilityTrack_Transaction", "Add Level Visibility Track" ) );
143 Вызывает FocusedMovieScene->Modify()
145 Объявляет — UMovieSceneLevelVisibilityTrack* NewTrack = FocusedMovieScene->AddTrack<UMovieSceneLevelVisibilityTrack>();
146 Вызывает checkf( NewTrack != nullptr, TEXT("Failed to create new level visibility track.") )
148 Объявляет — UMovieSceneLevelVisibilitySection* NewSection = AddNewSection( FocusedMovieScene, NewTrack, ELevelVisibility::Visible );
149 Если (GetSequencer().IsValid())
151   Вызывает GetSequencer()->OnAddTrack(NewTrack, FGuid())
```

<a id="sym-1064422"></a>

## FLevelVisibilityTrackEditor::BuildAddVisibilityTriggerMenu

Source/Editor/MovieSceneTools/Private/TrackEditors/LevelVisibilityTrackEditor.cpp, строка 156 · function

```
TSharedRef<SWidget> FLevelVisibilityTrackEditor::BuildAddVisibilityTriggerMenu(UMovieSceneTrack * LevelVisibilityTrack)
```

AST · строки 156–175

```
158 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
160 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT( "AddVisibleTrigger", "Visible" ), LOCTEXT( "AddVisibleTriggerToolTip", "Add a trigger for visible levels." ), FSlateIcon(), FUIAction( FExecuteAction::CreateSP( this, &FLevelVisibilityTrackEditor::OnAddNewSection, LevelVisibilityTrack, ELevelVisibility::Visible ) ) )
167 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT( "AddHiddenTrigger", "Hidden" ), LOCTEXT( "AddHiddenTriggerToolTip", "Add a trigger for hidden levels." ), FSlateIcon(), FUIAction( FExecuteAction::CreateSP( this, &FLevelVisibilityTrackEditor::OnAddNewSection, LevelVisibilityTrack, ELevelVisibility::Hidden ) ) )
174 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-1064423"></a>

## FLevelVisibilityTrackEditor::OnAddNewSection

Source/Editor/MovieSceneTools/Private/TrackEditors/LevelVisibilityTrackEditor.cpp, строка 178 · function

```
void FLevelVisibilityTrackEditor::OnAddNewSection(UMovieSceneTrack * LevelVisibilityTrack,ELevelVisibility Visibility)
```

AST · строки 178–193

```
180 Объявляет — UMovieScene* FocusedMovieScene = GetFocusedMovieScene();
182 Если ( FocusedMovieScene == nullptr )
184   Завершает вызов без значения
187 Объявляет — UMovieSceneLevelVisibilitySection* NewSection = AddNewSection( FocusedMovieScene, LevelVisibilityTrack, Visibility );
189 Вызывает GetSequencer()->NotifyMovieSceneDataChanged( EMovieSceneDataChangeType::MovieSceneStructureItemAdded )
190 Вызывает GetSequencer()->EmptySelection()
191 Вызывает GetSequencer()->SelectSection(NewSection)
192 Вызывает GetSequencer()->ThrobSectionSelection()
```

<a id="sym-1064424"></a>

## FLevelVisibilityTrackEditor::GetCurrentLevelVisibility

Source/Editor/MovieSceneTools/Private/TrackEditors/LevelVisibilityTrackEditor.cpp, строка 195 · function

```
void FLevelVisibilityTrackEditor::GetCurrentLevelVisibility(TArray<FName> & OutVisibleLevelNames,TArray<FName> & OutHiddenLevelNames)
```

AST · строки 195–225

```
197 Объявляет — UObject* PlaybackContext = GetSequencer()->GetPlaybackContext();
198 Если (!PlaybackContext)
200   Завершает вызов без значения
203 Объявляет — UWorld* World = PlaybackContext->GetWorld();
204 Если (!World)
206   Завершает вызов без значения
209 Перебор — for (ULevelStreaming* LevelStreaming : World->GetStreamingLevels())
211   Если (LevelStreaming)
213     Объявляет — FName LevelName = FPackageName::GetShortFName( LevelStreaming->GetWorldAssetPackageFName() );
215     Если (FLevelUtils::IsStreamingLevelVisibleInEditor(LevelStreaming))
217       Вызывает OutVisibleLevelNames.Add(LevelName)
219     Иначе
221       Вызывает OutHiddenLevelNames.Add(LevelName)
```

<a id="sym-1064425"></a>

## FLevelVisibilityTrackEditor::OnSetCurrentLevelVisibility

Source/Editor/MovieSceneTools/Private/TrackEditors/LevelVisibilityTrackEditor.cpp, строка 227 · function

```
void FLevelVisibilityTrackEditor::OnSetCurrentLevelVisibility(UMovieSceneTrack * LevelVisibilityTrack)
```

AST · строки 227–315

```
229 Объявляет — UMovieScene* FocusedMovieScene = GetFocusedMovieScene();
231 Если ( FocusedMovieScene == nullptr )
233   Завершает вызов без значения
236 Объявляет — TArray<FName> VisibleLevelNames, HiddenLevelNames;
237 Вызывает GetCurrentLevelVisibility(VisibleLevelNames, HiddenLevelNames)
239 Если (VisibleLevelNames.Num() + HiddenLevelNames.Num() == 0)
241   Завершает вызов без значения
244 Объявляет — const FScopedTransaction Transaction( LOCTEXT( "SetCurrentLevelVisibility_Transaction", "Set Current Level Visibility" ) );
246 Объявляет — UMovieSceneLevelVisibilitySection* VisibleSection = nullptr;
247 Объявляет — UMovieSceneLevelVisibilitySection* HiddenSection = nullptr;
249 Объявляет — FFrameNumber CurrentTime = GetSequencer()->GetLocalTime().Time.FrameNumber;
251 Перебор — for (UMovieSceneSection* Section : LevelVisibilityTrack->GetAllSections())
253   Если (Section->IsTimeWithinSection(CurrentTime))
255     Объявляет — UMovieSceneLevelVisibilitySection* LevelVisibilitySection = Cast<UMovieSceneLevelVisibilitySection>(Section);
257     Вызывает LevelVisibilitySection->Modify()
259     Если (LevelVisibilitySection->GetVisibility() == ELevelVisibility::Visible)
261       Если (!VisibleSection)
263         Записывает в VisibleSection значение LevelVisibilitySection
264         Вызывает LevelVisibilitySection->SetLevelNames(VisibleLevelNames)
266       Иначе
268         Вызывает LevelVisibilitySection->SetLevelNames(TArray<FName>())
271     Иначе
273       Если (!HiddenSection)
275         Записывает в HiddenSection значение LevelVisibilitySection
276         Вызывает LevelVisibilitySection->SetLevelNames(HiddenLevelNames)
278       Иначе
280         Вызывает LevelVisibilitySection->SetLevelNames(TArray<FName>())
286 Если (!VisibleSection && VisibleLevelNames.Num() > 0)
288   Записывает в VisibleSection значение AddNewSection( FocusedMovieScene, LevelVisibilityTrack, ELevelVisibility::Visible )
289   Вызывает VisibleSection->SetLevelNames(VisibleLevelNames)
292 Если (!HiddenSection && HiddenLevelNames.Num() > 0)
294   Записывает в HiddenSection значение AddNewSection( FocusedMovieScene, LevelVisibilityTrack, ELevelVisibility::Hidden )
295   Вызывает HiddenSection->SetLevelNames(HiddenLevelNames)
298 Если (!VisibleSection && !HiddenSection)
300   Завершает вызов без значения
303 Вызывает GetSequencer()->NotifyMovieSceneDataChanged( EMovieSceneDataChangeType::MovieSceneStructureItemAdded )
304 Вызывает GetSequencer()->EmptySelection()
305 Если (VisibleSection != nullptr)
307   Вызывает GetSequencer()->SelectSection(VisibleSection)
310 Если (HiddenSection != nullptr)
312   Вызывает GetSequencer()->SelectSection(HiddenSection)
314 Вызывает GetSequencer()->ThrobSectionSelection()
```

<a id="sym-1064426"></a>

## FLevelVisibilityTrackEditor::FLevelVisibilityTrackEditor

Source/Editor/MovieSceneTools/Private/TrackEditors/LevelVisibilityTrackEditor.h, строка 32 · prototype

```
FLevelVisibilityTrackEditor::FLevelVisibilityTrackEditor(TSharedRef<ISequencer> InSequencer)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064410)

Комментарий исходника

```
Constructor.

@param InSequencer The sequencer instance to be used by this tool.
```

<a id="sym-1064427"></a>

## FLevelVisibilityTrackEditor::~FLevelVisibilityTrackEditor

Source/Editor/MovieSceneTools/Private/TrackEditors/LevelVisibilityTrackEditor.h, строка 35 · prototype

```
FLevelVisibilityTrackEditor::~FLevelVisibilityTrackEditor()
```

Явное объявление · строки 35–35

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1064428"></a>

## FLevelVisibilityTrackEditor::CreateTrackEditor

Source/Editor/MovieSceneTools/Private/TrackEditors/LevelVisibilityTrackEditor.h, строка 43 · prototype

```
TSharedRef<ISequencerTrackEditor> FLevelVisibilityTrackEditor::CreateTrackEditor(TSharedRef<ISequencer> OwningSequencer)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064411)

Комментарий исходника

```
Creates an instance of this class.  Called by a sequencer.

@param OwningSequencer The sequencer instance to be used by this tool.
@return The new instance of this class.
```

<a id="sym-1064429"></a>

## FLevelVisibilityTrackEditor::GetDisplayName

Source/Editor/MovieSceneTools/Private/TrackEditors/LevelVisibilityTrackEditor.h, строка 49 · prototype

```
FText FLevelVisibilityTrackEditor::GetDisplayName() const
```

[Разбор связанной реализации](symbols-1065.md#sym-1064415)

<a id="sym-1064430"></a>

## FLevelVisibilityTrackEditor::MakeSectionInterface

Source/Editor/MovieSceneTools/Private/TrackEditors/LevelVisibilityTrackEditor.h, строка 50 · prototype

```
TSharedRef<ISequencerSection> FLevelVisibilityTrackEditor::MakeSectionInterface(UMovieSceneSection & SectionObject,UMovieSceneTrack & Track,FGuid ObjectBinding)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064416)

<a id="sym-1064431"></a>

## FLevelVisibilityTrackEditor::SupportsSequence

Source/Editor/MovieSceneTools/Private/TrackEditors/LevelVisibilityTrackEditor.h, строка 51 · prototype

```
bool FLevelVisibilityTrackEditor::SupportsSequence(UMovieSceneSequence * InSequence) const
```

[Разбор связанной реализации](symbols-1065.md#sym-1064412)

<a id="sym-1064432"></a>

## FLevelVisibilityTrackEditor::SupportsType

Source/Editor/MovieSceneTools/Private/TrackEditors/LevelVisibilityTrackEditor.h, строка 52 · prototype

```
bool FLevelVisibilityTrackEditor::SupportsType(TSubclassOf<UMovieSceneTrack> Type) const
```

[Разбор связанной реализации](symbols-1065.md#sym-1064413)

<a id="sym-1064433"></a>

## FLevelVisibilityTrackEditor::GetIconBrush

Source/Editor/MovieSceneTools/Private/TrackEditors/LevelVisibilityTrackEditor.h, строка 53 · prototype

```
const FSlateBrush * FLevelVisibilityTrackEditor::GetIconBrush() const
```

[Разбор связанной реализации](symbols-1065.md#sym-1064414)

<a id="sym-1064434"></a>

## FLevelVisibilityTrackEditor::BuildAddTrackMenu

Source/Editor/MovieSceneTools/Private/TrackEditors/LevelVisibilityTrackEditor.h, строка 54 · prototype

```
void FLevelVisibilityTrackEditor::BuildAddTrackMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064417)

<a id="sym-1064435"></a>

## FLevelVisibilityTrackEditor::BuildOutlinerEditWidget

Source/Editor/MovieSceneTools/Private/TrackEditors/LevelVisibilityTrackEditor.h, строка 55 · prototype

```
TSharedPtr<SWidget> FLevelVisibilityTrackEditor::BuildOutlinerEditWidget(const FGuid & ObjectBinding,UMovieSceneTrack * Track,const FBuildEditWidgetParams & Params)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064418)

<a id="sym-1064436"></a>

## FLevelVisibilityTrackEditor::BuildTrackContextMenu

Source/Editor/MovieSceneTools/Private/TrackEditors/LevelVisibilityTrackEditor.h, строка 56 · prototype

```
void FLevelVisibilityTrackEditor::BuildTrackContextMenu(FMenuBuilder & MenuBuilder,UMovieSceneTrack * Track)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064419)

<a id="sym-1064437"></a>

## FLevelVisibilityTrackEditor::AddNewSection

Source/Editor/MovieSceneTools/Private/TrackEditors/LevelVisibilityTrackEditor.h, строка 60 · prototype

```
UMovieSceneLevelVisibilitySection * FLevelVisibilityTrackEditor::AddNewSection(UMovieScene * MovieScene,UMovieSceneTrack * LevelVisibilityTrack,ELevelVisibility Visibility)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064420)

Комментарий исходника

```
Adds a new section which spans the length of the owning movie scene with the specified visibility.
```

<a id="sym-1064438"></a>

## FLevelVisibilityTrackEditor::OnAddTrack

Source/Editor/MovieSceneTools/Private/TrackEditors/LevelVisibilityTrackEditor.h, строка 63 · prototype

```
void FLevelVisibilityTrackEditor::OnAddTrack()
```

[Разбор связанной реализации](symbols-1065.md#sym-1064421)

Комментарий исходника

```
Handles when the add track menu item is activated.
```

<a id="sym-1064439"></a>

## FLevelVisibilityTrackEditor::BuildAddVisibilityTriggerMenu

Source/Editor/MovieSceneTools/Private/TrackEditors/LevelVisibilityTrackEditor.h, строка 66 · prototype

```
TSharedRef<SWidget> FLevelVisibilityTrackEditor::BuildAddVisibilityTriggerMenu(UMovieSceneTrack * LevelVisibilityTrack)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064422)

Комментарий исходника

```
Builds the add visibility trigger menu which is displayed on the track.
```

<a id="sym-1064440"></a>

## FLevelVisibilityTrackEditor::OnAddNewSection

Source/Editor/MovieSceneTools/Private/TrackEditors/LevelVisibilityTrackEditor.h, строка 69 · prototype

```
void FLevelVisibilityTrackEditor::OnAddNewSection(UMovieSceneTrack * LevelVisibilityTrack,ELevelVisibility Visibility)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064423)

Комментарий исходника

```
Handles when the add visibility trigger menu item is activated.
```

<a id="sym-1064441"></a>

## FLevelVisibilityTrackEditor::OnAddCurrentLevelVisibility

Source/Editor/MovieSceneTools/Private/TrackEditors/LevelVisibilityTrackEditor.h, строка 72 · prototype

```
void FLevelVisibilityTrackEditor::OnAddCurrentLevelVisibility(UMovieSceneTrack * LevelVisibilityTrack)
```

Комментарий исходника

```
Handles when the add current level visibility menu item is activated.
```

<a id="sym-1064442"></a>

## FLevelVisibilityTrackEditor::OnSetCurrentLevelVisibility

Source/Editor/MovieSceneTools/Private/TrackEditors/LevelVisibilityTrackEditor.h, строка 75 · prototype

```
void FLevelVisibilityTrackEditor::OnSetCurrentLevelVisibility(UMovieSceneTrack * LevelVisibilityTrack)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064425)

Комментарий исходника

```
Handles when the replace current level visibility menu item is activated.
```

<a id="sym-1064443"></a>

## FLevelVisibilityTrackEditor::GetCurrentLevelVisibility

Source/Editor/MovieSceneTools/Private/TrackEditors/LevelVisibilityTrackEditor.h, строка 77 · prototype

```
void FLevelVisibilityTrackEditor::GetCurrentLevelVisibility(TArray<FName> & OutVisibleLevelNames,TArray<FName> & OutHiddenLevelNames)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064424)

<a id="sym-1064444"></a>

## FMaterialParameterCollectionTrackEditor::FMaterialParameterCollectionTrackEditor

Source/Editor/MovieSceneTools/Private/TrackEditors/MaterialParameterCollectionTrackEditor.cpp, строка 65 · function

```
FMaterialParameterCollectionTrackEditor::FMaterialParameterCollectionTrackEditor(TSharedRef<ISequencer> InSequencer)
```

AST · строки 65–68

```
66 Инициализирует — : FMovieSceneTrackEditor(InSequencer)
67 Пустое тело функции.
```

<a id="sym-1064445"></a>

## FMaterialParameterCollectionTrackEditor::CreateTrackEditor

Source/Editor/MovieSceneTools/Private/TrackEditors/MaterialParameterCollectionTrackEditor.cpp, строка 70 · function

```
TSharedRef<ISequencerTrackEditor> FMaterialParameterCollectionTrackEditor::CreateTrackEditor(TSharedRef<ISequencer> OwningSequencer)
```

AST · строки 70–73

```
72 Возвращает MakeShared<FMaterialParameterCollectionTrackEditor>(OwningSequencer)
```

<a id="sym-1064446"></a>

## FMaterialParameterCollectionTrackEditor::MakeSectionInterface

Source/Editor/MovieSceneTools/Private/TrackEditors/MaterialParameterCollectionTrackEditor.cpp, строка 75 · function

```
TSharedRef<ISequencerSection> FMaterialParameterCollectionTrackEditor::MakeSectionInterface(UMovieSceneSection & SectionObject,UMovieSceneTrack & Track,FGuid ObjectBinding)
```

AST · строки 75–81

```
77 Объявляет — UMovieSceneParameterSection* ParameterSection = Cast<UMovieSceneParameterSection>(&SectionObject);
78 Вызывает checkf(ParameterSection != nullptr, TEXT("Unsupported section type."))
80 Возвращает MakeShareable(new FParameterSection(*ParameterSection, GetSequencer()))
```

<a id="sym-1064447"></a>

## CreateAssetPicker

Source/Editor/MovieSceneTools/Private/TrackEditors/MaterialParameterCollectionTrackEditor.cpp, строка 83 · function

```
TSharedRef<SWidget> CreateAssetPicker(FOnAssetSelected OnAssetSelected,FOnAssetEnterPressed OnAssetEnterPressed,TWeakPtr<ISequencer> InSequencer)
```

AST · строки 83–112

```
85 Объявляет — TSharedPtr<ISequencer> Sequencer = InSequencer.Pin();
86 Объявляет — UMovieSceneSequence* Sequence = Sequencer.IsValid() ? Sequencer->GetFocusedMovieSceneSequence() : nullptr;
88 Объявляет — FAssetPickerConfig AssetPickerConfig;
90 Записывает в AssetPickerConfig.OnAssetSelected значение OnAssetSelected
91 Записывает в AssetPickerConfig.OnAssetEnterPressed значение OnAssetEnterPressed
92 Записывает в AssetPickerConfig.bAllowNullSelection значение false
93 Записывает в AssetPickerConfig.bAddFilterUI значение true
94 Записывает в AssetPickerConfig.InitialAssetViewType значение EAssetViewType::List
95 Записывает в AssetPickerConfig.Filter.bRecursiveClasses значение true
96 Вызывает AssetPickerConfig.Filter.ClassPaths.Add(UMaterialParameterCollection::StaticClass()->GetClassPathName())
97 Записывает в AssetPickerConfig.SaveSettingsName значение TEXT("SequencerAssetPicker")
98 Вызывает AssetPickerConfig.AdditionalReferencingAssets.Add(FAssetData(Sequence))
101 Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::Get().LoadModuleChecked<FContentBrowserModule>(TEXT("ContentBrowser"));
103 Объявляет — const float WidthOverride = Sequencer.IsValid() ? Sequencer->GetSequencerSettings()->GetAssetBrowserWidth() : 500.f;
104 Объявляет — const float HeightOverride = Sequencer.IsValid() ? Sequencer->GetSequencerSettings()->GetAssetBrowserHeight() : 400.f;
106 Возвращает SNew(SBox) .WidthOverride(WidthOverride) .HeightOverride(HeightOverride) [ ContentBrowserModule.Get().CreateAssetPicker(AssetPickerConfig) ]
```

<a id="sym-1064448"></a>

## FMaterialParameterCollectionTrackEditor::BuildAddTrackMenu

Source/Editor/MovieSceneTools/Private/TrackEditors/MaterialParameterCollectionTrackEditor.cpp, строка 114 · function

```
void FMaterialParameterCollectionTrackEditor::BuildAddTrackMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 114–128

```
116 Объявляет — auto SubMenuCallback = [this](FMenuBuilder& SubMenuBuilder) { SubMenuBuilder.AddWidget(CreateAssetPicker(FOnAssetSelected::CreateRaw(this, &FMaterialParameterCollectionTrackEditor::AddTrackToSequence), FOnAssetEnterPressed::CreateRaw(this, &FMaterialParameterCollectionTrackEditor::AddTrackToSequenceEnterPressed), GetSequencer()), FText::GetEmpty(), true); };
121 Вызывает MenuBuilder.AddSubMenu( LOCTEXT("AddMPCTrack", "Material Parameter Collection Track"), LOCTEXT("AddMPCTrackToolTip", "Adds a new track that controls parameters within a Material Parameter Collection."), FNewMenuDelegate::CreateLambda(SubMenuCallback), false, FSlateIconFinder::FindIconForClass(UMaterialParameterCollection::StaticClass()) )
```

<a id="sym-1064449"></a>

## FMaterialParameterCollectionTrackEditor::BuildAddTrackMenu::__anon7278b89a0102

Source/Editor/MovieSceneTools/Private/TrackEditors/MaterialParameterCollectionTrackEditor.cpp, строка 117 · function

```
FMaterialParameterCollectionTrackEditor::BuildAddTrackMenu::__anon7278b89a0102(FMenuBuilder& SubMenuBuilder)
```

Лямбда AST · строки 117–119

```
116 Захват лямбды — [this]
118 Вызывает SubMenuBuilder.AddWidget(CreateAssetPicker(FOnAssetSelected::CreateRaw(this, &FMaterialParameterCollectionTrackEditor::AddTrackToSequence), FOnAssetEnterPressed::CreateRaw(this, &FMaterialParameterCollectionTrackEditor::AddTrackToSequenceEnterPressed), GetSequencer()), FText::GetEmpty(), true)
```

<a id="sym-1064450"></a>

## FMaterialParameterCollectionTrackEditor::AddTrackToSequence

Source/Editor/MovieSceneTools/Private/TrackEditors/MaterialParameterCollectionTrackEditor.cpp, строка 130 · function

```
void FMaterialParameterCollectionTrackEditor::AddTrackToSequence(const FAssetData & InAssetData)
```

AST · строки 130–174

```
132 Вызывает FSlateApplication::Get().DismissAllMenus()
134 Объявляет — UMaterialParameterCollection* MPC = Cast<UMaterialParameterCollection>(InAssetData.GetAsset());
135 Объявляет — UMovieScene* MovieScene = GetFocusedMovieScene();
136 Если (!MPC || !MovieScene)
138   Завершает вызов без значения
141 Если (MovieScene->IsReadOnly())
143   Завершает вызов без значения
147 Перебор — for (UMovieSceneTrack* Track : MovieScene->GetTracks())
149   Если (auto* MPCTrack = Cast<UMovieSceneMaterialParameterCollectionTrack>(Track))
151     Если (MPCTrack->MPC == MPC)
153       Завершает вызов без значения
158 Объявляет — const FScopedTransaction Transaction(LOCTEXT("AddTrackDescription", "Add Material Parameter Collection Track"));
160 Вызывает MovieScene->Modify()
161 Объявляет — UMovieSceneMaterialParameterCollectionTrack* Track = MovieScene->AddTrack<UMovieSceneMaterialParameterCollectionTrack>();
162 Вызывает check(Track)
164 Объявляет — UMovieSceneSection* NewSection = Track->CreateNewSection();
165 Вызывает check(NewSection)
167 Вызывает Track->AddSection(*NewSection)
168 Записывает в Track->MPC значение MPC
170 Если (GetSequencer().IsValid())
172   Вызывает GetSequencer()->OnAddTrack(Track, FGuid())
```

<a id="sym-1064451"></a>

## FMaterialParameterCollectionTrackEditor::AddTrackToSequenceEnterPressed

Source/Editor/MovieSceneTools/Private/TrackEditors/MaterialParameterCollectionTrackEditor.cpp, строка 176 · function

```
void FMaterialParameterCollectionTrackEditor::AddTrackToSequenceEnterPressed(const TArray<FAssetData> & InAssetData)
```

AST · строки 176–182

```
178 Если (InAssetData.Num() > 0)
180   Вызывает AddTrackToSequence(InAssetData[0].GetAsset())
```

<a id="sym-1064452"></a>

## FMaterialParameterCollectionTrackEditor::SupportsType

Source/Editor/MovieSceneTools/Private/TrackEditors/MaterialParameterCollectionTrackEditor.cpp, строка 184 · function

```
bool FMaterialParameterCollectionTrackEditor::SupportsType(TSubclassOf<UMovieSceneTrack> Type) const
```

AST · строки 184–187

```
186 Возвращает Type == UMovieSceneMaterialParameterCollectionTrack::StaticClass()
```

<a id="sym-1064453"></a>

## FMaterialParameterCollectionTrackEditor::SupportsSequence

Source/Editor/MovieSceneTools/Private/TrackEditors/MaterialParameterCollectionTrackEditor.cpp, строка 189 · function

```
bool FMaterialParameterCollectionTrackEditor::SupportsSequence(UMovieSceneSequence * InSequence) const
```

AST · строки 189–193

```
191 Объявляет — ETrackSupport TrackSupported = InSequence ? InSequence->IsTrackSupported(UMovieSceneMaterialParameterCollectionTrack::StaticClass()) : ETrackSupport::NotSupported;
192 Возвращает TrackSupported == ETrackSupport::Supported
```

<a id="sym-1064454"></a>

## FMaterialParameterCollectionTrackEditor::GetIconBrush

Source/Editor/MovieSceneTools/Private/TrackEditors/MaterialParameterCollectionTrackEditor.cpp, строка 195 · function

```
const FSlateBrush * FMaterialParameterCollectionTrackEditor::GetIconBrush() const
```

AST · строки 195–198

```
197 Возвращает FSlateIconFinder::FindIconForClass(UMaterialParameterCollection::StaticClass()).GetIcon()
```

<a id="sym-1064455"></a>

## FMaterialParameterCollectionTrackEditor::GetDisplayName

Source/Editor/MovieSceneTools/Private/TrackEditors/MaterialParameterCollectionTrackEditor.cpp, строка 200 · function

```
FText FMaterialParameterCollectionTrackEditor::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "MaterialParameterCollectionTrackEditor_DisplayName", "Material Parameter Collection". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 200–203

```
202 Возвращает LOCTEXT("MaterialParameterCollectionTrackEditor_DisplayName", "Material Parameter Collection")
```

<a id="sym-1064456"></a>

## FMaterialParameterCollectionTrackEditor::BuildOutlinerEditWidget

Source/Editor/MovieSceneTools/Private/TrackEditors/MaterialParameterCollectionTrackEditor.cpp, строка 205 · function

```
TSharedPtr<SWidget> FMaterialParameterCollectionTrackEditor::BuildOutlinerEditWidget(const FGuid & ObjectBinding,UMovieSceneTrack * Track,const FBuildEditWidgetParams & Params)
```

AST · строки 205–211

```
207 Объявляет — UMovieSceneMaterialParameterCollectionTrack* MPCTrack = Cast<UMovieSceneMaterialParameterCollectionTrack>(Track);
208 Объявляет — FOnGetContent MenuContent = FOnGetContent::CreateSP(this, &FMaterialParameterCollectionTrackEditor::OnGetAddParameterMenuContent, MPCTrack, Params.RowIndex, Params.TrackInsertRowIndex);
210 Возвращает UE::Sequencer::MakeAddButton(LOCTEXT("AddParameterButton", "Parameter"), MenuContent, Params.ViewModel)
```

<a id="sym-1064457"></a>

## FMaterialParameterCollectionTrackEditor::BuildOutlinerEditColumnWidget

Source/Editor/MovieSceneTools/Private/TrackEditors/MaterialParameterCollectionTrackEditor.cpp, строка 213 · function

```
TSharedPtr<SWidget> FMaterialParameterCollectionTrackEditor::BuildOutlinerEditColumnWidget(const FGuid & ObjectBinding,UMovieSceneTrack * Track,const FBuildEditWidgetParams & Params)
```

AST · строки 213–255

```
215 Объявляет — UMovieSceneMaterialParameterCollectionTrack* MPCTrack = Cast<UMovieSceneMaterialParameterCollectionTrack>(Track);
216 Объявляет — FOnGetContent MenuContent = FOnGetContent::CreateSP(this, &FMaterialParameterCollectionTrackEditor::OnGetAddParameterMenuContent, MPCTrack, Params.RowIndex, Params.TrackInsertRowIndex);
218 Объявляет — auto OnSetObjectLambda = [MPCTrack](const FAssetData& Asset) mutable { UMaterialParameterCollection* MPC = Cast<UMaterialParameterCollection>(Asset.GetAsset()); FScopedTransaction Transaction(LOCTEXT("SetAssetTransaction", "Assign Material Parameter Collection")); MPCTrack->Modify(); MPCTrack->MPC = MPC; };
227 Объявляет — auto GetObjectPathLambda = [MPCTrack]() -> FString { UMaterialParameterCollection* MPC = MPCTrack->MPC; return MPC ? MPC->GetPathName() : FString(); };
233 Объявляет — TArray<FAssetData> AssetDataArray;
235 Объявляет — UMovieSceneSequence* Sequence = GetSequencer()->GetFocusedMovieSceneSequence();
236 Вызывает AssetDataArray.Add((FAssetData)Sequence)
238 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(SBox) .WidthOverride(100.f) [ SNew(SObjectPropertyEntryBox) .DisplayBrowse(true) .DisplayUseSelected(false) .ObjectPath_Lambda(GetObjectPathLambda) .AllowedClass(UMaterialParameterCollection::StaticClass()) .OnObjectChanged_Lambda(OnSetObjectLambda) .OwnerAssetDataArray(AssetDataArray) ] ]
```

<a id="sym-1064458"></a>

## FMaterialParameterCollectionTrackEditor::BuildOutlinerEditColumnWidget::__anon7278b89a0202

Source/Editor/MovieSceneTools/Private/TrackEditors/MaterialParameterCollectionTrackEditor.cpp, строка 219 · function

```
FMaterialParameterCollectionTrackEditor::BuildOutlinerEditColumnWidget::__anon7278b89a0202(const FAssetData& Asset)
```

Лямбда AST · строки 219–225

```
218 Захват лямбды — [MPCTrack]
220 Объявляет — UMaterialParameterCollection* MPC = Cast<UMaterialParameterCollection>(Asset.GetAsset());
222 Объявляет — FScopedTransaction Transaction(LOCTEXT("SetAssetTransaction", "Assign Material Parameter Collection"));
223 Вызывает MPCTrack->Modify()
224 Записывает в MPCTrack->MPC значение MPC
```

<a id="sym-1064459"></a>

## FMaterialParameterCollectionTrackEditor::BuildOutlinerEditColumnWidget::__anon7278b89a0302

Source/Editor/MovieSceneTools/Private/TrackEditors/MaterialParameterCollectionTrackEditor.cpp, строка 228 · function

```
FString FMaterialParameterCollectionTrackEditor::BuildOutlinerEditColumnWidget::__anon7278b89a0302()
```

Лямбда AST · строки 228–231

```
227 Захват лямбды — [MPCTrack]
229 Объявляет — UMaterialParameterCollection* MPC = MPCTrack->MPC;
230 Возвращает MPC ? MPC->GetPathName() : FString()
```

<a id="sym-1064460"></a>

## FMaterialParameterCollectionTrackEditor::OnGetAddParameterMenuContent

Source/Editor/MovieSceneTools/Private/TrackEditors/MaterialParameterCollectionTrackEditor.cpp, строка 257 · function

```
TSharedRef<SWidget> FMaterialParameterCollectionTrackEditor::OnGetAddParameterMenuContent(UMovieSceneMaterialParameterCollectionTrack * MPCTrack,int32 RowIndex,int32 TrackInsertRowIndex)
```

AST · строки 257–307

```
259 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
263 Объявляет — const FMovieSceneBlendTypeField SupportedBlendTypes = MPCTrack->GetSupportedBlendTypes();
264 Если (SupportedBlendTypes.Num() > 1)
266   Объявляет — TWeakPtr<ISequencer> WeakSequencer = GetSequencer();
267   Вызывает FSequencerUtilities::PopulateMenu_CreateNewSection(MenuBuilder, TrackInsertRowIndex, MPCTrack, WeakSequencer)
269   Вызывает MenuBuilder.AddSeparator()
272 Вызывает MenuBuilder.BeginSection(NAME_None, LOCTEXT("ScalarParametersHeading", "Scalar"))
274 Объявляет — TArray<FCollectionScalarParameter> ScalarParameters = MPCTrack->MPC->ScalarParameters;
275 Вызывает Algo::SortBy(ScalarParameters, &FCollectionParameterBase::ParameterName, FNameLexicalLess())
277 Перебор — for (const FCollectionScalarParameter& Scalar : ScalarParameters)
279   Вызывает MenuBuilder.AddMenuEntry( FText::FromName(Scalar.ParameterName), FText(), FSlateIcon(), FExecuteAction::CreateSP(this, &FMaterialParameterCollectionTrackEditor::AddScalarParameter, MPCTrack, RowIndex, Scalar) )
287 Вызывает MenuBuilder.EndSection()
289 Вызывает MenuBuilder.BeginSection(NAME_None, LOCTEXT("VectorParametersHeading", "Vector"))
291 Объявляет — TArray<FCollectionVectorParameter> VectorParameters = MPCTrack->MPC->VectorParameters;
292 Вызывает Algo::SortBy(VectorParameters, &FCollectionParameterBase::ParameterName, FNameLexicalLess())
294 Перебор — for (const FCollectionVectorParameter& Vector : VectorParameters)
296   Вызывает MenuBuilder.AddMenuEntry( FText::FromName(Vector.ParameterName), FText(), FSlateIcon(), FExecuteAction::CreateSP(this, &FMaterialParameterCollectionTrackEditor::AddVectorParameter, MPCTrack, RowIndex, Vector) )
304 Вызывает MenuBuilder.EndSection()
306 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-1064461"></a>

## FMaterialParameterCollectionTrackEditor::AddScalarParameter

Source/Editor/MovieSceneTools/Private/TrackEditors/MaterialParameterCollectionTrackEditor.cpp, строка 310 · function

```
void FMaterialParameterCollectionTrackEditor::AddScalarParameter(UMovieSceneMaterialParameterCollectionTrack * Track,int32 RowIndex,FCollectionScalarParameter Parameter)
```

AST · строки 310–336

```
312 Если (!Track->MPC)
314   Завершает вызов без значения
317 Объявляет — float Value = Parameter.DefaultValue;
319 Объявляет — UObject* PlaybackContext = GetSequencer()->GetPlaybackContext();
320 Объявляет — UWorld* World = PlaybackContext ? PlaybackContext->GetWorld() : nullptr;
322 Если (World)
324   Если (UMaterialParameterCollectionInstance* Instance = World->GetParameterCollectionInstance(Track->MPC))
326     Вызывает Instance->GetScalarParameterValue(Parameter.ParameterName, Value)
330 Объявляет — FFrameNumber KeyTime = GetTimeForKey();
332 Объявляет — const FScopedTransaction Transaction(LOCTEXT("AddScalarParameter", "Add scalar parameter"));
333 Вызывает Track->Modify()
334 Вызывает Track->AddScalarParameterKey(Parameter.ParameterName, KeyTime, RowIndex, Value, GetSequencer()->GetKeyInterpolation())
335 Вызывает GetSequencer()->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::MovieSceneStructureItemAdded)
```

<a id="sym-1064462"></a>

## FMaterialParameterCollectionTrackEditor::AddVectorParameter

Source/Editor/MovieSceneTools/Private/TrackEditors/MaterialParameterCollectionTrackEditor.cpp, строка 339 · function

```
void FMaterialParameterCollectionTrackEditor::AddVectorParameter(UMovieSceneMaterialParameterCollectionTrack * Track,int32 RowIndex,FCollectionVectorParameter Parameter)
```

AST · строки 339–365

```
341 Если (!Track->MPC)
343   Завершает вызов без значения
346 Объявляет — FLinearColor Value = Parameter.DefaultValue;
348 Объявляет — UObject* PlaybackContext = GetSequencer()->GetPlaybackContext();
349 Объявляет — UWorld* World = PlaybackContext ? PlaybackContext->GetWorld() : nullptr;
351 Если (World)
353   Если (UMaterialParameterCollectionInstance* Instance = World->GetParameterCollectionInstance(Track->MPC))
355     Вызывает Instance->GetVectorParameterValue(Parameter.ParameterName, Value)
359 Объявляет — FFrameNumber KeyTime = GetTimeForKey();
361 Объявляет — const FScopedTransaction Transaction(LOCTEXT("AddVectorParameter", "Add vector parameter"));
362 Вызывает Track->Modify()
363 Вызывает Track->AddColorParameterKey(Parameter.ParameterName, KeyTime, RowIndex, Value, GetSequencer()->GetKeyInterpolation())
364 Вызывает GetSequencer()->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::MovieSceneStructureItemAdded)
```

<a id="sym-1064463"></a>

## FMaterialParameterCollectionTrackEditor::HandleAssetAdded

Source/Editor/MovieSceneTools/Private/TrackEditors/MaterialParameterCollectionTrackEditor.cpp, строка 367 · function

```
bool FMaterialParameterCollectionTrackEditor::HandleAssetAdded(UObject * Asset,const FGuid & TargetObjectGuid)
```

AST · строки 367–376

```
369 Объявляет — UMaterialParameterCollection* MPC = Cast<UMaterialParameterCollection>(Asset);
370 Если (MPC)
372   Вызывает AddTrackToSequence(FAssetData(MPC))
375 Возвращает MPC != nullptr
```

<a id="sym-1064464"></a>

## FMaterialParameterCollectionTrackEditor::FMaterialParameterCollectionTrackEditor

Source/Editor/MovieSceneTools/Private/TrackEditors/MaterialParameterCollectionTrackEditor.h, строка 39 · prototype

```
UE_API FMaterialParameterCollectionTrackEditor::FMaterialParameterCollectionTrackEditor(TSharedRef<ISequencer> InSequencer)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064444)

Комментарий исходника

```
Constructor.
```

<a id="sym-1064465"></a>

## FMaterialParameterCollectionTrackEditor::CreateTrackEditor

Source/Editor/MovieSceneTools/Private/TrackEditors/MaterialParameterCollectionTrackEditor.h, строка 42 · prototype

```
UE_API TSharedRef<ISequencerTrackEditor> FMaterialParameterCollectionTrackEditor::CreateTrackEditor(TSharedRef<ISequencer> OwningSequencer)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064445)

Комментарий исходника

```
Factory function
```

<a id="sym-1064466"></a>

## FMaterialParameterCollectionTrackEditor::GetDisplayName

Source/Editor/MovieSceneTools/Private/TrackEditors/MaterialParameterCollectionTrackEditor.h, строка 47 · prototype

```
UE_API FText FMaterialParameterCollectionTrackEditor::GetDisplayName() const
```

[Разбор связанной реализации](symbols-1065.md#sym-1064455)

Комментарий исходника

```
~ ISequencerTrackEditor interface
```

<a id="sym-1064467"></a>

## FMaterialParameterCollectionTrackEditor::BuildOutlinerEditWidget

Source/Editor/MovieSceneTools/Private/TrackEditors/MaterialParameterCollectionTrackEditor.h, строка 48 · prototype

```
UE_API TSharedPtr<SWidget> FMaterialParameterCollectionTrackEditor::BuildOutlinerEditWidget(const FGuid & ObjectBinding,UMovieSceneTrack * Track,const FBuildEditWidgetParams & Params)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064456)

<a id="sym-1064468"></a>

## FMaterialParameterCollectionTrackEditor::BuildOutlinerEditColumnWidget

Source/Editor/MovieSceneTools/Private/TrackEditors/MaterialParameterCollectionTrackEditor.h, строка 49 · prototype

```
UE_API TSharedPtr<SWidget> FMaterialParameterCollectionTrackEditor::BuildOutlinerEditColumnWidget(const FGuid & ObjectBinding,UMovieSceneTrack * Track,const FBuildEditWidgetParams & Params)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064457)

<a id="sym-1064469"></a>

## FMaterialParameterCollectionTrackEditor::MakeSectionInterface

Source/Editor/MovieSceneTools/Private/TrackEditors/MaterialParameterCollectionTrackEditor.h, строка 50 · prototype

```
UE_API TSharedRef<ISequencerSection> FMaterialParameterCollectionTrackEditor::MakeSectionInterface(UMovieSceneSection & SectionObject,UMovieSceneTrack & Track,FGuid ObjectBinding)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064446)

<a id="sym-1064470"></a>

## FMaterialParameterCollectionTrackEditor::SupportsType

Source/Editor/MovieSceneTools/Private/TrackEditors/MaterialParameterCollectionTrackEditor.h, строка 51 · prototype

```
UE_API bool FMaterialParameterCollectionTrackEditor::SupportsType(TSubclassOf<UMovieSceneTrack> Type) const
```

[Разбор связанной реализации](symbols-1065.md#sym-1064452)

<a id="sym-1064471"></a>

## FMaterialParameterCollectionTrackEditor::SupportsSequence

Source/Editor/MovieSceneTools/Private/TrackEditors/MaterialParameterCollectionTrackEditor.h, строка 52 · prototype

```
UE_API bool FMaterialParameterCollectionTrackEditor::SupportsSequence(UMovieSceneSequence * InSequence) const
```

[Разбор связанной реализации](symbols-1065.md#sym-1064453)

<a id="sym-1064472"></a>

## FMaterialParameterCollectionTrackEditor::BuildAddTrackMenu

Source/Editor/MovieSceneTools/Private/TrackEditors/MaterialParameterCollectionTrackEditor.h, строка 53 · prototype

```
UE_API void FMaterialParameterCollectionTrackEditor::BuildAddTrackMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064448)

<a id="sym-1064473"></a>

## FMaterialParameterCollectionTrackEditor::GetIconBrush

Source/Editor/MovieSceneTools/Private/TrackEditors/MaterialParameterCollectionTrackEditor.h, строка 54 · prototype

```
UE_API const FSlateBrush * FMaterialParameterCollectionTrackEditor::GetIconBrush() const
```

[Разбор связанной реализации](symbols-1065.md#sym-1064454)

<a id="sym-1064474"></a>

## FMaterialParameterCollectionTrackEditor::HandleAssetAdded

Source/Editor/MovieSceneTools/Private/TrackEditors/MaterialParameterCollectionTrackEditor.h, строка 55 · prototype

```
UE_API bool FMaterialParameterCollectionTrackEditor::HandleAssetAdded(UObject * Asset,const FGuid & TargetObjectGuid)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064463)

<a id="sym-1064475"></a>

## FMaterialParameterCollectionTrackEditor::OnGetAddParameterMenuContent

Source/Editor/MovieSceneTools/Private/TrackEditors/MaterialParameterCollectionTrackEditor.h, строка 60 · prototype

```
UE_API TSharedRef<SWidget> FMaterialParameterCollectionTrackEditor::OnGetAddParameterMenuContent(UMovieSceneMaterialParameterCollectionTrack * MaterialTrack,int32 RowIndex,int32 TrackInsertRowIndex)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064460)

Комментарий исходника

```
Provides the contents of the add parameter menu.
```

<a id="sym-1064476"></a>

## FMaterialParameterCollectionTrackEditor::AddScalarParameter

Source/Editor/MovieSceneTools/Private/TrackEditors/MaterialParameterCollectionTrackEditor.h, строка 62 · prototype

```
UE_API void FMaterialParameterCollectionTrackEditor::AddScalarParameter(UMovieSceneMaterialParameterCollectionTrack * Track,int32 RowIndex,FCollectionScalarParameter Parameter)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064461)

<a id="sym-1064477"></a>

## FMaterialParameterCollectionTrackEditor::AddVectorParameter

Source/Editor/MovieSceneTools/Private/TrackEditors/MaterialParameterCollectionTrackEditor.h, строка 63 · prototype

```
UE_API void FMaterialParameterCollectionTrackEditor::AddVectorParameter(UMovieSceneMaterialParameterCollectionTrack * Track,int32 RowIndex,FCollectionVectorParameter Parameter)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064462)

<a id="sym-1064478"></a>

## FMaterialParameterCollectionTrackEditor::AddTrackToSequence

Source/Editor/MovieSceneTools/Private/TrackEditors/MaterialParameterCollectionTrackEditor.h, строка 65 · prototype

```
UE_API void FMaterialParameterCollectionTrackEditor::AddTrackToSequence(const FAssetData & InAssetData)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064450)

<a id="sym-1064479"></a>

## FMaterialParameterCollectionTrackEditor::AddTrackToSequenceEnterPressed

Source/Editor/MovieSceneTools/Private/TrackEditors/MaterialParameterCollectionTrackEditor.h, строка 66 · prototype

```
UE_API void FMaterialParameterCollectionTrackEditor::AddTrackToSequenceEnterPressed(const TArray<FAssetData> & InAssetData)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064451)

<a id="sym-1064480"></a>

## FMaterialTrackEditor::FMaterialTrackEditor

Source/Editor/MovieSceneTools/Private/TrackEditors/MaterialTrackEditor.cpp, строка 26 · function

```
FMaterialTrackEditor::FMaterialTrackEditor(TSharedRef<ISequencer> InSequencer)
```

AST · строки 26–29

```
27 Инициализирует — : FMovieSceneTrackEditor( InSequencer )
28 Пустое тело функции.
```

<a id="sym-1064481"></a>

## FMaterialTrackEditor::MakeSectionInterface

Source/Editor/MovieSceneTools/Private/TrackEditors/MaterialTrackEditor.cpp, строка 32 · function

```
TSharedRef<ISequencerSection> FMaterialTrackEditor::MakeSectionInterface(UMovieSceneSection & SectionObject,UMovieSceneTrack & Track,FGuid ObjectBinding)
```

AST · строки 32–46

```
34 Объявляет — UMovieSceneComponentMaterialParameterSection* ComponentMaterialParameterSection = Cast<UMovieSceneComponentMaterialParameterSection>(&SectionObject);
35 Объявляет — UMovieSceneParameterSection* ParameterSection = Cast<UMovieSceneParameterSection>(&SectionObject);
36 Вызывает checkf( ComponentMaterialParameterSection != nullptr || ParameterSection != nullptr, TEXT("Unsupported section type.") )
38 Если (ComponentMaterialParameterSection)
40   Возвращает MakeShareable(new FComponentMaterialParameterSection(*ComponentMaterialParameterSection, GetSequencer()))
42 Иначе
44   Возвращает MakeShareable(new FParameterSection(*ParameterSection, GetSequencer()))
```

<a id="sym-1064482"></a>

## FMaterialTrackEditor::GetDisplayName

Source/Editor/MovieSceneTools/Private/TrackEditors/MaterialTrackEditor.cpp, строка 48 · function

```
FText FMaterialTrackEditor::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "MaterialTrackEditor_DisplayName", "Material". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–51

```
50 Возвращает LOCTEXT("MaterialTrackEditor_DisplayName", "Material")
```

<a id="sym-1064483"></a>

## FMaterialTrackEditor::BuildOutlinerEditWidget

Source/Editor/MovieSceneTools/Private/TrackEditors/MaterialTrackEditor.cpp, строка 53 · function

```
TSharedPtr<SWidget> FMaterialTrackEditor::BuildOutlinerEditWidget(const FGuid & ObjectBinding,UMovieSceneTrack * Track,const FBuildEditWidgetParams & Params)
```

AST · строки 53–59

```
55 Объявляет — UMovieSceneMaterialTrack* MaterialTrack = Cast<UMovieSceneMaterialTrack>(Track);
56 Объявляет — FOnGetContent MenuContent = FOnGetContent::CreateSP(this, &FMaterialTrackEditor::OnGetAddMenuContent, ObjectBinding, MaterialTrack, Params.TrackInsertRowIndex);
58 Возвращает UE::Sequencer::MakeAddButton(LOCTEXT( "AddParameterButton", "Parameter" ), MenuContent, Params.ViewModel)
```

<a id="sym-1064484"></a>

## FMaterialTrackEditor::OnGetAddMenuContent

Source/Editor/MovieSceneTools/Private/TrackEditors/MaterialTrackEditor.cpp, строка 62 · function

```
TSharedRef<SWidget> FMaterialTrackEditor::OnGetAddMenuContent(FGuid ObjectBinding,UMovieSceneMaterialTrack * MaterialTrack,int32 TrackInsertRowIndex)
```

AST · строки 62–84

```
66 Объявляет — const FMovieSceneBlendTypeField SupportedBlendTypes = MaterialTrack->GetSupportedBlendTypes();
67 Если (SupportedBlendTypes.Num() > 1)
69   Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
71   Объявляет — TWeakPtr<ISequencer> WeakSequencer = GetSequencer();
72   Вызывает FSequencerUtilities::PopulateMenu_CreateNewSection(MenuBuilder, TrackInsertRowIndex, MaterialTrack, WeakSequencer)
74   Вызывает MenuBuilder.AddSeparator()
76   Вызывает OnBuildAddParameterMenu(MenuBuilder, ObjectBinding, MaterialTrack)
78   Возвращает MenuBuilder.MakeWidget()
80 Иначе
82   Возвращает OnGetAddParameterMenuContent(ObjectBinding, MaterialTrack)
```

<a id="sym-1064485"></a>

## FParameterInfoAndAction::FParameterInfoAndAction

Source/Editor/MovieSceneTools/Private/TrackEditors/MaterialTrackEditor.cpp, строка 93 · function

```
FParameterInfoAndAction::FParameterInfoAndAction(const FMaterialParameterInfo & InParameterInfo,FText InParameterDisplayName,FUIAction InAction)
```

AST · строки 93–98

```
95 Записывает в ParameterInfo значение InParameterInfo
96 Записывает в ParameterDisplayName значение InParameterDisplayName
97 Записывает в Action значение InAction
```

<a id="sym-1064486"></a>

## FParameterInfoAndAction::operator <

Source/Editor/MovieSceneTools/Private/TrackEditors/MaterialTrackEditor.cpp, строка 100 · function

```
bool FParameterInfoAndAction::operator <(FParameterInfoAndAction const & Other) const
```

AST · строки 100–111

```
102 Если (ParameterInfo.Index == Other.ParameterInfo.Index)
104   Если (ParameterInfo.Association == Other.ParameterInfo.Association)
106     Возвращает ParameterInfo.Name.LexicalLess(Other.ParameterInfo.Name)
108   Возвращает ParameterInfo.Association < Other.ParameterInfo.Association
110 Возвращает ParameterInfo.Index < Other.ParameterInfo.Index
```

<a id="sym-1064487"></a>

## FMaterialTrackEditor::OnGetAddParameterMenuContent

Source/Editor/MovieSceneTools/Private/TrackEditors/MaterialTrackEditor.cpp, строка 115 · function

```
TSharedRef<SWidget> FMaterialTrackEditor::OnGetAddParameterMenuContent(FGuid ObjectBinding,UMovieSceneMaterialTrack * MaterialTrack)
```

AST · строки 115–120

```
117 Объявляет — FMenuBuilder AddParameterMenuBuilder( true, nullptr );
118 Вызывает OnBuildAddParameterMenu(AddParameterMenuBuilder, ObjectBinding, MaterialTrack)
119 Возвращает AddParameterMenuBuilder.MakeWidget()
```

<a id="sym-1064488"></a>

## FMaterialTrackEditor::OnBuildAddParameterMenu

Source/Editor/MovieSceneTools/Private/TrackEditors/MaterialTrackEditor.cpp, строка 123 · function

```
void FMaterialTrackEditor::OnBuildAddParameterMenu(FMenuBuilder & MenuBuilder,FGuid ObjectBinding,UMovieSceneMaterialTrack * MaterialTrack)
```

AST · строки 123–224

```
125 Объявляет — UMaterial* Material = GetMaterialForTrack( ObjectBinding, MaterialTrack );
126 Если ( Material != nullptr )
128   Объявляет — UMaterialInterface* MaterialInterface = GetMaterialInterfaceForTrack(ObjectBinding, MaterialTrack);
130   Объявляет — UMaterialInstance* MaterialInstance = Cast<UMaterialInstance>( MaterialInterface );
131   Объявляет — TArray<FMaterialParameterInfo> VisibleExpressions;
133   Объявляет — IMaterialEditorModule* MaterialEditorModule = &FModuleManager::LoadModuleChecked<IMaterialEditorModule>( "MaterialEditor" );
134   Объявляет — bool bCollectedVisibleParameters = false;
135   Если (MaterialEditorModule && MaterialInstance)
137     Вызывает MaterialEditorModule->GetVisibleMaterialParameters(Material, MaterialInstance, VisibleExpressions)
138     Записывает в bCollectedVisibleParameters значение true
141   Объявляет — TArray<FParameterInfoAndAction> ParameterInfosAndActions;
144   Объявляет — TArray<FMaterialParameterInfo> ScalarParameterInfos;
145   Объявляет — TArray<FGuid> ScalarParameterGuids;
146   Вызывает MaterialInterface->GetAllScalarParameterInfo(ScalarParameterInfos, ScalarParameterGuids )
148   Объявляет — FMaterialLayersFunctions Layers;
149   Вызывает MaterialInterface->GetMaterialLayers(Layers)
151   Объявляет — auto GetMaterialParameterLayerName = [&Layers](const FMaterialParameterInfo& InParameterInfo) { FString LayerName; if (Layers.EditorOnly.LayerNames.IsValidIndex(InParameterInfo.Index)) { LayerName = Layers.GetLayerName(InParameterInfo.Index).ToString(); } return LayerName; };
160   Объявляет — auto GetMaterialParameterAssetName = [&Layers](const FMaterialParameterInfo& InParameterInfo) { FString AssetName; if (InParameterInfo.Association == EMaterialParameterAssociation::LayerParameter && Layers.Layers.IsValidIndex(InParameterInfo.Index)) { AssetName = Layers.Layers[InParameterInfo.Index]->GetName(); } else if (InParameterInfo.Association == EMaterialParameterAssociation::BlendParameter && Layers.Blends.IsValidIndex(InParameterInfo.Index)) { AssetName = Layers.Blends[InParameterInfo.Index]->GetName(); } return AssetName; };
174   Объявляет — auto GetMaterialParameterDisplayName = [](const FMaterialParameterInfo& InParameterInfo, const FString& InLayerName, const FString& InAssetName) { FText DisplayName = FText::FromName(InParameterInfo.Name); if (!InLayerName.IsEmpty() && !InAssetName.IsEmpty()) { DisplayName = FText::Format(LOCTEXT("MaterialParameterDisplayName", "{0} ({1}.{2})"), DisplayName, FText::FromString(InLayerName), FText::FromString(InAssetName)); } return DisplayName; };
184   Цикл — for (int32 ScalarParameterIndex = 0; ScalarParameterIndex < ScalarParameterInfos.Num(); ++ScalarParameterIndex)
186     Объявляет — FMaterialParameterInfo ScalarParameterInfo = ScalarParameterInfos[ScalarParameterIndex];
187     Если (!bCollectedVisibleParameters || VisibleExpressions.Contains(ScalarParameterInfo))
189       Объявляет — FString LayerName = GetMaterialParameterLayerName(ScalarParameterInfo);
190       Объявляет — FString AssetName = GetMaterialParameterAssetName(ScalarParameterInfo);
191       Объявляет — FText ParameterDisplayName = GetMaterialParameterDisplayName(ScalarParameterInfo, LayerName, AssetName);
192       Объявляет — FUIAction AddParameterMenuAction( FExecuteAction::CreateSP( this, &FMaterialTrackEditor::AddScalarParameter, ObjectBinding, MaterialTrack, ScalarParameterInfo, LayerName, AssetName) );
193       Объявляет — FParameterInfoAndAction InfoAndAction(ScalarParameterInfo, ParameterDisplayName, AddParameterMenuAction );
194       Вызывает ParameterInfosAndActions.Add(InfoAndAction)
199   Объявляет — TArray<FMaterialParameterInfo> ColorParameterInfos;
200   Объявляет — TArray<FGuid> ColorParameterGuids;
201   Вызывает MaterialInterface->GetAllVectorParameterInfo(ColorParameterInfos, ColorParameterGuids )
202   Цикл — for (int32 ColorParameterIndex = 0; ColorParameterIndex < ColorParameterInfos.Num(); ++ColorParameterIndex)
204     Объявляет — FMaterialParameterInfo ColorParameterInfo = ColorParameterInfos[ColorParameterIndex];
205     Если (!bCollectedVisibleParameters || VisibleExpressions.Contains(ColorParameterInfo))
207       Объявляет — FString LayerName = GetMaterialParameterLayerName(ColorParameterInfo);
208       Объявляет — FString AssetName = GetMaterialParameterAssetName(ColorParameterInfo);
209       Объявляет — FText ParameterDisplayName = GetMaterialParameterDisplayName(ColorParameterInfo, LayerName, AssetName);
210       Объявляет — FUIAction AddParameterMenuAction( FExecuteAction::CreateSP( this, &FMaterialTrackEditor::AddColorParameter, ObjectBinding, MaterialTrack, ColorParameterInfo, LayerName, AssetName ) );
211       Объявляет — FParameterInfoAndAction InfoAndAction(ColorParameterInfo, ParameterDisplayName, AddParameterMenuAction );
212       Вызывает ParameterInfosAndActions.Add(InfoAndAction)
217   Вызывает ParameterInfosAndActions.Sort()
219   Перебор — for (FParameterInfoAndAction InfoAndAction : ParameterInfosAndActions)
221     Вызывает MenuBuilder.AddMenuEntry(InfoAndAction.ParameterDisplayName, FText(), FSlateIcon(), InfoAndAction.Action )
```

<a id="sym-1064489"></a>

## FMaterialTrackEditor::OnBuildAddParameterMenu::__anona83f8c2d0102

Source/Editor/MovieSceneTools/Private/TrackEditors/MaterialTrackEditor.cpp, строка 152 · function

```
FMaterialTrackEditor::OnBuildAddParameterMenu::__anona83f8c2d0102(const FMaterialParameterInfo& InParameterInfo)
```

Лямбда AST · строки 152–159

```
151 Захват лямбды — [&Layers]
153 Объявляет — FString LayerName;
154 Если (Layers.EditorOnly.LayerNames.IsValidIndex(InParameterInfo.Index))
156   Записывает в LayerName значение Layers.GetLayerName(InParameterInfo.Index).ToString()
158 Возвращает LayerName
```

<a id="sym-1064490"></a>

## FMaterialTrackEditor::OnBuildAddParameterMenu::__anona83f8c2d0202

Source/Editor/MovieSceneTools/Private/TrackEditors/MaterialTrackEditor.cpp, строка 161 · function

```
FMaterialTrackEditor::OnBuildAddParameterMenu::__anona83f8c2d0202(const FMaterialParameterInfo& InParameterInfo)
```

Лямбда AST · строки 161–172

```
160 Захват лямбды — [&Layers]
162 Объявляет — FString AssetName;
163 Если (InParameterInfo.Association == EMaterialParameterAssociation::LayerParameter && Layers.Layers.IsValidIndex(InParameterInfo.Index))
165   Записывает в AssetName значение Layers.Layers[InParameterInfo.Index]->GetName()
167 Иначе
167   Если (InParameterInfo.Association == EMaterialParameterAssociation::BlendParameter && Layers.Blends.IsValidIndex(InParameterInfo.Index))
169     Записывает в AssetName значение Layers.Blends[InParameterInfo.Index]->GetName()
171 Возвращает AssetName
```

<a id="sym-1064491"></a>

## FMaterialTrackEditor::OnBuildAddParameterMenu::__anona83f8c2d0302

Source/Editor/MovieSceneTools/Private/TrackEditors/MaterialTrackEditor.cpp, строка 175 · function

```
FMaterialTrackEditor::OnBuildAddParameterMenu::__anona83f8c2d0302(const FMaterialParameterInfo& InParameterInfo, const FString& InLayerName, const FString& InAssetName)
```

Лямбда AST · строки 175–182

```
174 Захват лямбды — []
176 Объявляет — FText DisplayName = FText::FromName(InParameterInfo.Name);
177 Если (!InLayerName.IsEmpty() && !InAssetName.IsEmpty())
179   Записывает в DisplayName значение FText::Format(LOCTEXT("MaterialParameterDisplayName", "{0} ({1}.{2})"), DisplayName, FText::FromString(InLayerName), FText::FromString(InAssetName))
181 Возвращает DisplayName
```

<a id="sym-1064492"></a>

## FMaterialTrackEditor::GetMaterialForTrack

Source/Editor/MovieSceneTools/Private/TrackEditors/MaterialTrackEditor.cpp, строка 227 · function

```
UMaterial * FMaterialTrackEditor::GetMaterialForTrack(FGuid ObjectBinding,UMovieSceneMaterialTrack * MaterialTrack)
```

AST · строки 227–247

```
229 Объявляет — UMaterialInterface* MaterialInterface = GetMaterialInterfaceForTrack( ObjectBinding, MaterialTrack );
230 Если ( MaterialInterface != nullptr )
232   Объявляет — UMaterial* Material = Cast<UMaterial>( MaterialInterface );
233   Если ( Material != nullptr )
235     Возвращает Material
237   Иначе
239     Объявляет — UMaterialInstance* MaterialInstance = Cast<UMaterialInstance>( MaterialInterface );
240     Если ( MaterialInstance != nullptr )
242       Возвращает MaterialInstance->GetMaterial()
246 Возвращает nullptr
```

<a id="sym-1064493"></a>

## FMaterialTrackEditor::AddScalarParameter

Source/Editor/MovieSceneTools/Private/TrackEditors/MaterialTrackEditor.cpp, строка 250 · function

```
void FMaterialTrackEditor::AddScalarParameter(FGuid ObjectBinding,UMovieSceneMaterialTrack * MaterialTrack,FMaterialParameterInfo ParameterInfo,FString InLayerName,FString InAssetName)
```

AST · строки 250–264

```
252 Объявляет — FFrameNumber KeyTime = GetTimeForKey();
254 Объявляет — UMaterialInterface* Material = GetMaterialInterfaceForTrack(ObjectBinding, MaterialTrack);
255 Если (Material != nullptr)
257   Объявляет — const FScopedTransaction Transaction( LOCTEXT( "AddScalarParameter", "Add scalar parameter" ) );
258   Объявляет — float ParameterValue;
259   Вызывает Material->GetScalarParameterValue(ParameterInfo, ParameterValue)
260   Вызывает MaterialTrack->Modify()
261   Вызывает MaterialTrack->AddScalarParameterKey(ParameterInfo, KeyTime, ParameterValue, InLayerName, InAssetName, GetSequencer()->GetKeyInterpolation())
263 Вызывает GetSequencer()->NotifyMovieSceneDataChanged( EMovieSceneDataChangeType::MovieSceneStructureItemAdded )
```

<a id="sym-1064494"></a>

## FMaterialTrackEditor::AddColorParameter

Source/Editor/MovieSceneTools/Private/TrackEditors/MaterialTrackEditor.cpp, строка 267 · function

```
void FMaterialTrackEditor::AddColorParameter(FGuid ObjectBinding,UMovieSceneMaterialTrack * MaterialTrack,FMaterialParameterInfo ParameterInfo,FString InLayerName,FString InAssetName)
```

AST · строки 267–283

```
269 Объявляет — FFrameNumber KeyTime = GetTimeForKey();
271 Объявляет — UMaterialInterface* Material = GetMaterialInterfaceForTrack( ObjectBinding, MaterialTrack );
272 Если ( Material != nullptr )
274   Объявляет — const FScopedTransaction Transaction( LOCTEXT( "AddVectorParameter", "Add vector parameter" ) );
275   Объявляет — FLinearColor ParameterValue;
276   Вызывает Material->GetVectorParameterValue(ParameterInfo, ParameterValue )
277   Вызывает MaterialTrack->Modify()
278   Объявляет — FParameterChannelNames ChannelNames;
279   Вызывает Material->GetVectorParameterChannelNames(ParameterInfo, ChannelNames)
280   Вызывает MaterialTrack->AddColorParameterKey(ParameterInfo, KeyTime, INDEX_NONE, ParameterValue, InLayerName, InAssetName, ChannelNames, GetSequencer()->GetKeyInterpolation())
282 Вызывает GetSequencer()->NotifyMovieSceneDataChanged( EMovieSceneDataChangeType::MovieSceneStructureItemAdded )
```

<a id="sym-1064495"></a>

## FComponentMaterialTrackEditor::FComponentMaterialTrackEditor

Source/Editor/MovieSceneTools/Private/TrackEditors/MaterialTrackEditor.cpp, строка 286 · function

```
FComponentMaterialTrackEditor::FComponentMaterialTrackEditor(TSharedRef<ISequencer> InSequencer)
```

AST · строки 286–289

```
287 Инициализирует — : FMaterialTrackEditor( InSequencer )
288 Пустое тело функции.
```

<a id="sym-1064496"></a>

## FComponentMaterialTrackEditor::CreateTrackEditor

Source/Editor/MovieSceneTools/Private/TrackEditors/MaterialTrackEditor.cpp, строка 292 · function

```
TSharedRef<ISequencerTrackEditor> FComponentMaterialTrackEditor::CreateTrackEditor(TSharedRef<ISequencer> OwningSequencer)
```

AST · строки 292–295

```
294 Возвращает MakeShareable( new FComponentMaterialTrackEditor( OwningSequencer ) )
```

<a id="sym-1064497"></a>

## FComponentMaterialTrackEditor::BuildTrackContextMenu

Source/Editor/MovieSceneTools/Private/TrackEditors/MaterialTrackEditor.cpp, строка 298 · function

```
void FComponentMaterialTrackEditor::BuildTrackContextMenu(FMenuBuilder & MenuBuilder,UMovieSceneTrack * Track)
```

AST · строки 298–383

```
300 Если (UMovieSceneComponentMaterialTrack* MaterialTrack = Cast<UMovieSceneComponentMaterialTrack>(Track))
302   Объявляет — FGuid ObjectBinding = MaterialTrack->FindObjectBindingGuid();
303   Объявляет — UObject* BoundObject = GetSequencer()->FindSpawnedObjectOrTemplate(ObjectBinding);
304   Объявляет — const FComponentMaterialInfo& MaterialInfo = MaterialTrack->GetMaterialInfo();
305   Если (MaterialInfo.MaterialType == EComponentMaterialType::Empty || MaterialInfo.MaterialType == EComponentMaterialType::IndexedMaterial)
307     Если (UPrimitiveComponent* Component = Cast<UPrimitiveComponent>(BoundObject))
309       Объявляет — int32 FoundMaterialIndex = INDEX_NONE;
310       Объявляет — FName FoundSlotName;
311       Объявляет — UMaterialInterface* Material = nullptr;
312       Объявляет — FText AutoRebindTooltip;
313       Объявляет — bool bNeedsRebindFix = false;
315       Если (!MaterialInfo.MaterialSlotName.IsNone())
317         Записывает в Material значение Component->GetMaterialByName(MaterialInfo.MaterialSlotName)
318         Если (Material)
320           Записывает в FoundSlotName значение MaterialInfo.MaterialSlotName
322         Записывает в FoundMaterialIndex значение Component->GetMaterialIndex(MaterialInfo.MaterialSlotName)
323         Если (FoundMaterialIndex != INDEX_NONE && FoundMaterialIndex != MaterialInfo.MaterialSlotIndex)
325           Записывает в bNeedsRebindFix значение true
327           Записывает в AutoRebindTooltip значение FText::Format(LOCTEXT("AutoRebindToNewSlotIndex", "Rebind track to index {0}, keeping same slot {1}"), FText::AsNumber(FoundMaterialIndex), FText::FromName(MaterialInfo.MaterialSlotName))
330       Если (!Material)
332         Записывает в bNeedsRebindFix значение true
334         Записывает в Material значение Component->GetMaterial(MaterialInfo.MaterialSlotIndex)
335         Если (Material)
338           Объявляет — TArray<FName> SlotNames = Component->GetMaterialSlotNames();
339           Если (SlotNames.IsValidIndex(MaterialInfo.MaterialSlotIndex))
341             Записывает в FoundMaterialIndex значение MaterialInfo.MaterialSlotIndex
342             Записывает в FoundSlotName значение SlotNames[MaterialInfo.MaterialSlotIndex]
343             Записывает в AutoRebindTooltip значение FText::Format(LOCTEXT("AutoRebindToNewSlotName", "Rebind track to slot {0}, keeping same index {1}"), FText::FromName(FoundSlotName), FText::AsNumber(MaterialInfo.MaterialSlotIndex))
350       Если (bNeedsRebindFix)
352         Вызывает MenuBuilder.BeginSection("Fix Material Binding", LOCTEXT("FixMaterialBindingSectionName", "Fix Material Binding"))
355         Если (!AutoRebindTooltip.IsEmpty())
357           Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("AutoFixMaterialBinding", "Auto-Fix Material Binding"), AutoRebindTooltip, FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([MaterialTrack, FoundMaterialIndex, FoundSlotName]() { FScopedTransaction Transaction(LOCTEXT("FixupMaterialBinding", "Fixup material binding")); MaterialTrack->Modify(); MaterialTrack->SetMaterialInfo(FComponentMaterialInfo{ FoundSlotName, FoundMaterialIndex, EComponentMaterialType::IndexedMaterial }); MaterialTrack->SetDisplayName(FText::Format(LOCTEXT("SlotMaterialTrackName", "Material Slot: {0}"), FText::FromName(FoundSlotName))); })))
371         Вызывает MenuBuilder.AddSubMenu( LOCTEXT("RebindMaterial", "Re-Bind Material Track..."), LOCTEXT("RebindMaterialTooltip", "Re-Bind this material track to a different material slot"), FNewMenuDelegate::CreateSP(this, &FComponentMaterialTrackEditor::FillRebindMaterialTrackMenu, MaterialTrack, Component, ObjectBinding) )
377         Вызывает MenuBuilder.EndSection()
378         Вызывает MenuBuilder.AddMenuSeparator()
```

<a id="sym-1064498"></a>

## FComponentMaterialTrackEditor::BuildTrackContextMenu::__anona83f8c2d0402

Source/Editor/MovieSceneTools/Private/TrackEditors/MaterialTrackEditor.cpp, строка 363 · function

```
FComponentMaterialTrackEditor::BuildTrackContextMenu::__anona83f8c2d0402()
```

Лямбда AST · строки 363–368

```
362 Захват лямбды — [MaterialTrack, FoundMaterialIndex, FoundSlotName]
364 Объявляет — FScopedTransaction Transaction(LOCTEXT("FixupMaterialBinding", "Fixup material binding"));
365 Вызывает MaterialTrack->Modify()
366 Вызывает MaterialTrack->SetMaterialInfo(FComponentMaterialInfo{ FoundSlotName, FoundMaterialIndex, EComponentMaterialType::IndexedMaterial })
367 Вызывает MaterialTrack->SetDisplayName(FText::Format(LOCTEXT("SlotMaterialTrackName", "Material Slot: {0}"), FText::FromName(FoundSlotName)))
```

<a id="sym-1064499"></a>

## FComponentMaterialTrackEditor::FillRebindMaterialTrackMenu

Source/Editor/MovieSceneTools/Private/TrackEditors/MaterialTrackEditor.cpp, строка 385 · function

```
void FComponentMaterialTrackEditor::FillRebindMaterialTrackMenu(FMenuBuilder & MenuBuilder,UMovieSceneComponentMaterialTrack * MaterialTrack,UPrimitiveComponent * PrimitiveComponent,FGuid ObjectBinding)
```

AST · строки 385–423

```
387 Объявляет — auto GetMaterialInfoForTrack = [](UMovieSceneTrack* InTrack) { UMovieSceneComponentMaterialTrack* MaterialTrack = Cast<UMovieSceneComponentMaterialTrack>(InTrack); return MaterialTrack ? MaterialTrack->GetMaterialInfo() : FComponentMaterialInfo(); };
392 Объявляет — int32 NumMaterials = PrimitiveComponent->GetNumMaterials();
393 Объявляет — TArray<FName> MaterialSlotNames = PrimitiveComponent->GetMaterialSlotNames();
394 Объявляет — const UMovieScene* MovieScene = GetFocusedMovieScene();
395 Объявляет — const FMovieSceneBinding* Binding = Algo::FindBy(MovieScene->GetBindings(), ObjectBinding, &FMovieSceneBinding::GetObjectGuid);
396 Если (Binding && NumMaterials > 0)
398   Вызывает MenuBuilder.BeginSection("RebindMaterialSlots", LOCTEXT("RebindMaterialSlots", "Material Slots"))
400   Цикл — for (int32 MaterialIndex = 0; MaterialIndex < NumMaterials; MaterialIndex++)
402     Объявляет — FName MaterialSlotName = MaterialSlotNames.IsValidIndex(MaterialIndex) ? MaterialSlotNames[MaterialIndex] : FName();
403     Объявляет — FComponentMaterialInfo MaterialInfo{ MaterialSlotName, MaterialIndex, EComponentMaterialType::IndexedMaterial };
404     Объявляет — const bool bAlreadyExists = Algo::FindBy(Binding->GetTracks(), MaterialInfo, GetMaterialInfoForTrack) != nullptr;
405     Если (bAlreadyExists)
407       Переходит к следующей итерации — continue;
409     Объявляет — FUIAction RebindToMaterialAction(FExecuteAction::CreateLambda([MaterialTrack, MaterialInfo]() { FScopedTransaction Transaction(LOCTEXT("FixupMaterialBinding", "Fixup material binding")); MaterialTrack->Modify(); MaterialTrack->SetMaterialInfo(MaterialInfo); MaterialTrack->SetDisplayName(FText::Format(LOCTEXT("SlotMaterialTrackName", "Material Slot: {0}"), FText::FromName(MaterialInfo.MaterialSlotName))); }));
416     Объявляет — FText RebindToMaterialLabel = FText::Format(LOCTEXT("RebindToMaterialSlot", "Slot: {0}, Index: {1}"), FText::FromName(MaterialSlotName), FText::AsNumber(MaterialIndex));
417     Объявляет — FText RebindToMaterialToolTip = FText::Format(LOCTEXT("RebindToMaterialSlotToolTip", "Rebind this track to material slot {0}, index {1}"), FText::FromName(MaterialSlotName), FText::AsNumber(MaterialIndex));
418     Вызывает MenuBuilder.AddMenuEntry(RebindToMaterialLabel, RebindToMaterialToolTip, FSlateIcon(), RebindToMaterialAction)
421   Вызывает MenuBuilder.EndSection()
```

<a id="sym-1064500"></a>

## FComponentMaterialTrackEditor::FillRebindMaterialTrackMenu::__anona83f8c2d0502

Source/Editor/MovieSceneTools/Private/TrackEditors/MaterialTrackEditor.cpp, строка 388 · function

```
FComponentMaterialTrackEditor::FillRebindMaterialTrackMenu::__anona83f8c2d0502(UMovieSceneTrack* InTrack)
```

Лямбда AST · строки 388–391

```
387 Захват лямбды — []
389 Объявляет — UMovieSceneComponentMaterialTrack* MaterialTrack = Cast<UMovieSceneComponentMaterialTrack>(InTrack);
390 Возвращает MaterialTrack ? MaterialTrack->GetMaterialInfo() : FComponentMaterialInfo()
```

<a id="sym-1064501"></a>

## FComponentMaterialTrackEditor::FillRebindMaterialTrackMenu::__anona83f8c2d0602

Source/Editor/MovieSceneTools/Private/TrackEditors/MaterialTrackEditor.cpp, строка 410 · function

```
FComponentMaterialTrackEditor::FillRebindMaterialTrackMenu::__anona83f8c2d0602()
```

Лямбда AST · строки 410–415

```
409 Захват лямбды — [MaterialTrack, MaterialInfo]
411 Объявляет — FScopedTransaction Transaction(LOCTEXT("FixupMaterialBinding", "Fixup material binding"));
412 Вызывает MaterialTrack->Modify()
413 Вызывает MaterialTrack->SetMaterialInfo(MaterialInfo)
414 Вызывает MaterialTrack->SetDisplayName(FText::Format(LOCTEXT("SlotMaterialTrackName", "Material Slot: {0}"), FText::FromName(MaterialInfo.MaterialSlotName)))
```

<a id="sym-1064502"></a>

## FComponentMaterialTrackEditor::SupportsType

Source/Editor/MovieSceneTools/Private/TrackEditors/MaterialTrackEditor.cpp, строка 425 · function

```
bool FComponentMaterialTrackEditor::SupportsType(TSubclassOf<UMovieSceneTrack> Type) const
```

AST · строки 425–428

```
427 Возвращает Type == UMovieSceneComponentMaterialTrack::StaticClass()
```

<a id="sym-1064503"></a>

## FComponentMaterialTrackEditor::GetDefaultExpansionState

Source/Editor/MovieSceneTools/Private/TrackEditors/MaterialTrackEditor.cpp, строка 430 · function

```
bool FComponentMaterialTrackEditor::GetDefaultExpansionState(UMovieSceneTrack * InTrack) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 430–433

```
432 Возвращает true
```

<a id="sym-1064504"></a>

## FComponentMaterialTrackEditor::GetMaterialInterfaceForTrack

Source/Editor/MovieSceneTools/Private/TrackEditors/MaterialTrackEditor.cpp, строка 436 · function

```
UMaterialInterface * FComponentMaterialTrackEditor::GetMaterialInterfaceForTrack(FGuid ObjectBinding,UMovieSceneMaterialTrack * MaterialTrack)
```

AST · строки 436–504

```
438 Объявляет — TSharedPtr<ISequencer> SequencerPtr = GetSequencer();
439 Если (!SequencerPtr.IsValid())
441   Возвращает nullptr
444 Объявляет — UMovieSceneComponentMaterialTrack* ComponentMaterialTrack = Cast<UMovieSceneComponentMaterialTrack>( MaterialTrack );
445 Если (!ComponentMaterialTrack)
447   Возвращает nullptr
450 Объявляет — UObject* Object = GetSequencer()->FindSpawnedObjectOrTemplate(ObjectBinding);
451 Если (!Object)
453   Возвращает nullptr
456 Объявляет — const FComponentMaterialInfo& MaterialInfo = ComponentMaterialTrack->GetMaterialInfo();
457 Выбор ветви — switch (MaterialInfo.MaterialType)
459   Ветка EComponentMaterialType::Empty
460     Выходит из ближайшего цикла или switch — break;
461   Ветка EComponentMaterialType::IndexedMaterial
462     Если (UPrimitiveComponent* Component = Cast<UPrimitiveComponent>(Object))
464       Объявляет — UMaterialInterface* Material = nullptr;
465       Если (!MaterialInfo.MaterialSlotName.IsNone())
467         Записывает в Material значение Component->GetMaterialByName(MaterialInfo.MaterialSlotName)
469       Если (!Material)
471         Записывает в Material значение Component->GetMaterial(MaterialInfo.MaterialSlotIndex)
473       Возвращает Material
475     Выходит из ближайшего цикла или switch — break;
476   Ветка EComponentMaterialType::OverlayMaterial
477     Если (UMeshComponent* Component = Cast<UMeshComponent>(Object))
479       Возвращает Component->GetOverlayMaterial()
481     Выходит из ближайшего цикла или switch — break;
482   Ветка EComponentMaterialType::DecalMaterial
483     Если (UDecalComponent* DecalComponent = Cast<UDecalComponent>(Object))
485       Возвращает DecalComponent->GetDecalMaterial()
487     Выходит из ближайшего цикла или switch — break;
488   Ветка EComponentMaterialType::VolumetricCloudMaterial
489     Если (UVolumetricCloudComponent* CloudComponent = Cast<UVolumetricCloudComponent>(Object))
491       Возвращает CloudComponent->GetMaterial()
493     Выходит из ближайшего цикла или switch — break;
494   Ветка EComponentMaterialType::SlotOverlayMaterial
495     Если (UMeshComponent* Component = Cast<UMeshComponent>(Object))
497       Возвращает Component->GetOverlayMaterial(true, MaterialInfo.MaterialSlotIndex)
499     Выходит из ближайшего цикла или switch — break;
500   Ветка default
501     Выходит из ближайшего цикла или switch — break;
503 Возвращает nullptr
```

<a id="sym-1064505"></a>

## FComponentMaterialTrackEditor::ExtendObjectBindingTrackMenu

Source/Editor/MovieSceneTools/Private/TrackEditors/MaterialTrackEditor.cpp, строка 506 · function

```
void FComponentMaterialTrackEditor::ExtendObjectBindingTrackMenu(TSharedRef<FExtender> Extender,const TArray<FGuid> & ObjectBindings,const UClass * ObjectClass)
```

AST · строки 506–512

```
508 Если (ObjectClass->IsChildOf(UPrimitiveComponent::StaticClass()) || ObjectClass->IsChildOf(UDecalComponent::StaticClass()) || ObjectClass->IsChildOf(UVolumetricCloudComponent::StaticClass()))
510   Вызывает Extender->AddMenuExtension(SequencerMenuExtensionPoints::AddTrackMenu_PropertiesSection, EExtensionHook::Before, nullptr, FMenuExtensionDelegate::CreateSP(this, &FComponentMaterialTrackEditor::ConstructObjectBindingTrackMenu, ObjectBindings))
```

<a id="sym-1064506"></a>

## FComponentMaterialTrackEditor::ConstructObjectBindingTrackMenu

Source/Editor/MovieSceneTools/Private/TrackEditors/MaterialTrackEditor.cpp, строка 514 · function

```
void FComponentMaterialTrackEditor::ConstructObjectBindingTrackMenu(FMenuBuilder & MenuBuilder,TArray<FGuid> ObjectBindings)
```

AST · строки 514–645

```
516 Объявляет — auto GetMaterialInfoForTrack = [](UMovieSceneTrack* InTrack) { UMovieSceneComponentMaterialTrack* MaterialTrack = Cast<UMovieSceneComponentMaterialTrack>(InTrack); return MaterialTrack ? MaterialTrack->GetMaterialInfo() : FComponentMaterialInfo(); };
521 Объявляет — UObject* Object = GetSequencer()->FindSpawnedObjectOrTemplate(ObjectBindings[0]);
522 Если (!Object)
524   Завершает вызов без значения
527 Объявляет — USceneComponent* SceneComponent = Cast<USceneComponent>(Object);
528 Если (!SceneComponent)
530   Завершает вызов без значения
533 Объявляет — const UMovieScene* MovieScene = GetFocusedMovieScene();
534 Объявляет — const FMovieSceneBinding* Binding = MovieScene->FindBinding(ObjectBindings[0]);
536 Если (UPrimitiveComponent* PrimitiveComponent = Cast<UPrimitiveComponent>(SceneComponent))
538   Объявляет — int32 NumMaterials = PrimitiveComponent->GetNumMaterials();
539   Объявляет — TArray<FName> MaterialSlotNames = PrimitiveComponent->GetMaterialSlotNames();
540   Объявляет — UMeshComponent* MeshComponent = Cast<UMeshComponent>(SceneComponent);
541   Если (NumMaterials > 0 || MeshComponent)
543     Вызывает MenuBuilder.BeginSection("Materials", LOCTEXT("MaterialSection", "Material Parameters"))
545     Цикл — for (int32 MaterialIndex = 0; MaterialIndex < NumMaterials; MaterialIndex++)
547       Объявляет — FName MaterialSlotName = MaterialSlotNames.IsValidIndex(MaterialIndex) ? MaterialSlotNames[MaterialIndex] : FName();
548       Объявляет — FComponentMaterialInfo MaterialInfo{ MaterialSlotName, MaterialIndex, EComponentMaterialType::IndexedMaterial };
549       Объявляет — const bool bAlreadyExists = Algo::FindBy(Binding->GetTracks(), MaterialInfo, GetMaterialInfoForTrack) != nullptr;
550       Если (bAlreadyExists)
552         Переходит к следующей итерации — continue;
554       Объявляет — FUIAction AddComponentMaterialAction(FExecuteAction::CreateRaw(this, &FComponentMaterialTrackEditor::HandleAddComponentMaterialActionExecute, SceneComponent, MaterialInfo));
555       Объявляет — FText AddComponentMaterialLabel = !MaterialSlotName.IsNone() ? FText::Format(LOCTEXT("ComponentMaterialSlotNameLabelFormat", "Slot: {0}"), FText::FromName(MaterialSlotName)) : FText::Format(LOCTEXT("ComponentMaterialIndexLabelFormat", "Element {0}"), FText::AsNumber(MaterialIndex));
558       Объявляет — FText AddComponentMaterialToolTip = !MaterialSlotName.IsNone() ? FText::Format(LOCTEXT("ComponentMaterialSlotNameToolTipFormat", "Add material slot {0}, index {1}"), FText::FromName(MaterialSlotName), FText::AsNumber(MaterialIndex)) : FText::Format(LOCTEXT("ComponentMaterialIndexToolTipFormat", "Add material element {0}"), FText::AsNumber(MaterialIndex));
561       Вызывает MenuBuilder.AddMenuEntry(AddComponentMaterialLabel, AddComponentMaterialToolTip, FSlateIcon(), AddComponentMaterialAction)
563     Если (MeshComponent)
565       Если (UMaterialInterface* OverlayMaterial = MeshComponent->GetOverlayMaterial())
567         Объявляет — FComponentMaterialInfo MaterialInfo{ FName(), 0, EComponentMaterialType::OverlayMaterial };
568         Объявляет — const bool bAlreadyExists = Algo::FindBy(Binding->GetTracks(), MaterialInfo, GetMaterialInfoForTrack) != nullptr;
569         Если (!bAlreadyExists)
571           Объявляет — FUIAction AddComponentMaterialAction(FExecuteAction::CreateRaw(this, &FComponentMaterialTrackEditor::HandleAddComponentMaterialActionExecute, SceneComponent, MaterialInfo));
572           Объявляет — FText AddOverlayMaterialLabel = FText::Format(LOCTEXT("AddOverlayMaterialLabelFormat", "Overlay: {0}"), FText::FromString(OverlayMaterial->GetName()));
573           Объявляет — FText AddOverlayMaterialToolTip = FText::Format(LOCTEXT("AddOverlayMaterialToolTipFormat", "Add overlay material {0}"), FText::FromString(OverlayMaterial->GetName()));
574           Вызывает MenuBuilder.AddMenuEntry(AddOverlayMaterialLabel, AddOverlayMaterialToolTip, FSlateIcon(), AddComponentMaterialAction)
578       Объявляет — const TArray<TObjectPtr<UMaterialInterface>>& SlotOverlayMaterials = MeshComponent->GetComponentMaterialSlotsOverlayMaterial();
579       Цикл — for (int32 SlotIndex = 0; SlotIndex < SlotOverlayMaterials.Num(); ++SlotIndex)
581         Объявляет — UMaterialInterface* SlotOverlayMaterial = SlotOverlayMaterials[SlotIndex];
582         Если (!SlotOverlayMaterial)
584           Переходит к следующей итерации — continue;
586         Объявляет — FName SlotName = MaterialSlotNames.IsValidIndex(SlotIndex) ? MaterialSlotNames[SlotIndex] : FName();
587         Объявляет — FComponentMaterialInfo MaterialInfo{ SlotName, SlotIndex, EComponentMaterialType::SlotOverlayMaterial };
588         Объявляет — const bool bAlreadyExists = Algo::FindBy(Binding->GetTracks(), MaterialInfo, GetMaterialInfoForTrack) != nullptr;
589         Если (bAlreadyExists)
591           Переходит к следующей итерации — continue;
593         Объявляет — FUIAction AddComponentMaterialAction(FExecuteAction::CreateRaw(this, &FComponentMaterialTrackEditor::HandleAddComponentMaterialActionExecute, SceneComponent, MaterialInfo));
594         Объявляет — FText AddSlotOverlayLabel = !SlotName.IsNone() ? FText::Format(LOCTEXT("AddSlotOverlayMaterialLabelFormat", "Overlay Slot: {0}"), FText::FromName(SlotName)) : FText::Format(LOCTEXT("AddSlotOverlayMaterialIndexLabelFormat", "Overlay Element {0}"), FText::AsNumber(SlotIndex));
597         Объявляет — FText AddSlotOverlayToolTip = !SlotName.IsNone() ? FText::Format(LOCTEXT("AddSlotOverlayMaterialToolTipFormat", "Add per-slot overlay material for slot {0}, index {1}"), FText::FromName(SlotName), FText::AsNumber(SlotIndex)) : FText::Format(LOCTEXT("AddSlotOverlayMaterialIndexToolTipFormat", "Add per-slot overlay material for element {0}"), FText::AsNumber(SlotIndex));
600         Вызывает MenuBuilder.AddMenuEntry(AddSlotOverlayLabel, AddSlotOverlayToolTip, FSlateIcon(), AddComponentMaterialAction)
604     Вызывает MenuBuilder.EndSection()
607 Иначе
607   Если (UDecalComponent* DecalComponent = Cast<UDecalComponent>(SceneComponent))
609     Если (UMaterialInterface* DecalMaterial = DecalComponent->GetDecalMaterial())
611       Вызывает MenuBuilder.BeginSection("Materials", LOCTEXT("MaterialSection", "Material Parameters"))
613       Объявляет — FComponentMaterialInfo MaterialInfo{ FName(), 0, EComponentMaterialType::DecalMaterial};
614       Объявляет — const bool bAlreadyExists = Algo::FindBy(Binding->GetTracks(), MaterialInfo, GetMaterialInfoForTrack) != nullptr;
615       Если (!bAlreadyExists)
617         Объявляет — FUIAction AddComponentMaterialAction(FExecuteAction::CreateRaw(this, &FComponentMaterialTrackEditor::HandleAddComponentMaterialActionExecute, SceneComponent, MaterialInfo));
618         Объявляет — FText AddDecalMaterialLabel = FText::Format(LOCTEXT("AddDecalMaterialLabelFormat", "Decal: {0}"), FText::FromString(DecalMaterial->GetName()));
619         Объявляет — FText AddDecalMaterialToolTip = FText::Format(LOCTEXT("AddDecalMaterialToolTipFormat", "Add decal material {0}"), FText::FromString(DecalMaterial->GetName()));
620         Вызывает MenuBuilder.AddMenuEntry(AddDecalMaterialLabel, AddDecalMaterialToolTip, FSlateIcon(), AddComponentMaterialAction)
623       Вызывает MenuBuilder.EndSection()
626   Иначе
626     Если (UVolumetricCloudComponent* CloudComponent = Cast<UVolumetricCloudComponent>(SceneComponent))
628       Если (UMaterialInterface* CloudMaterial = CloudComponent->GetMaterial())
630         Вызывает MenuBuilder.BeginSection("Materials", LOCTEXT("MaterialSection", "Material Parameters"))
632         Объявляет — FComponentMaterialInfo MaterialInfo{ FName(), 0, EComponentMaterialType::VolumetricCloudMaterial };
633         Объявляет — const bool bAlreadyExists = Algo::FindBy(Binding->GetTracks(), MaterialInfo, GetMaterialInfoForTrack) != nullptr;
634         Если (!bAlreadyExists)
636           Объявляет — FUIAction AddComponentMaterialAction(FExecuteAction::CreateRaw(this, &FComponentMaterialTrackEditor::HandleAddComponentMaterialActionExecute, SceneComponent, MaterialInfo));
637           Объявляет — FText AddCloudMaterialLabel = FText::Format(LOCTEXT("AddCloudMaterialLabelFormat", "Volumetric Cloud: {0}"), FText::FromString(CloudMaterial->GetName()));
638           Объявляет — FText AddCloudMaterialToolTip = FText::Format(LOCTEXT("AddCloudMaterialToolTipFormat", "Add volumetric cloud material {0}"), FText::FromString(CloudMaterial->GetName()));
639           Вызывает MenuBuilder.AddMenuEntry(AddCloudMaterialLabel, AddCloudMaterialToolTip, FSlateIcon(), AddComponentMaterialAction)
642         Вызывает MenuBuilder.EndSection()
```

<a id="sym-1064507"></a>

## FComponentMaterialTrackEditor::ConstructObjectBindingTrackMenu::__anona83f8c2d0702

Source/Editor/MovieSceneTools/Private/TrackEditors/MaterialTrackEditor.cpp, строка 517 · function

```
FComponentMaterialTrackEditor::ConstructObjectBindingTrackMenu::__anona83f8c2d0702(UMovieSceneTrack* InTrack)
```

Лямбда AST · строки 517–520

```
516 Захват лямбды — []
518 Объявляет — UMovieSceneComponentMaterialTrack* MaterialTrack = Cast<UMovieSceneComponentMaterialTrack>(InTrack);
519 Возвращает MaterialTrack ? MaterialTrack->GetMaterialInfo() : FComponentMaterialInfo()
```

<a id="sym-1064508"></a>

## FComponentMaterialTrackEditor::HandleAddComponentMaterialActionExecute

Source/Editor/MovieSceneTools/Private/TrackEditors/MaterialTrackEditor.cpp, строка 647 · function

```
void FComponentMaterialTrackEditor::HandleAddComponentMaterialActionExecute(USceneComponent * Component,FComponentMaterialInfo MaterialInfo)
```

AST · строки 647–737

```
649 Объявляет — auto GetMaterialInfoForTrack = [](UMovieSceneTrack* InTrack) { UMovieSceneComponentMaterialTrack* MaterialTrack = Cast<UMovieSceneComponentMaterialTrack>(InTrack); return MaterialTrack ? MaterialTrack->GetMaterialInfo() : FComponentMaterialInfo(); };
654 Объявляет — TSharedPtr<ISequencer> SequencerPtr = GetSequencer();
655 Объявляет — UMovieScene* MovieScene = SequencerPtr->GetFocusedMovieSceneSequence()->GetMovieScene();
656 Если (MovieScene->IsReadOnly())
658   Завершает вызов без значения
661 Объявляет — const FScopedTransaction Transaction(LOCTEXT("AddComponentMaterialTrack", "Add component material track"));
663 Вызывает MovieScene->Modify()
665 Объявляет — FString ComponentName = Component->GetName();
667 Объявляет — TArray<UActorComponent*> ActorComponents;
668 Вызывает ActorComponents.Add(Component)
670 Объявляет — USelection* SelectedActors = GEditor->GetSelectedActors();
671 Если (SelectedActors && SelectedActors->Num() > 0)
673   Цикл — for (FSelectionIterator Iter(*SelectedActors); Iter; ++Iter)
675     Объявляет — AActor* Actor = CastChecked<AActor>(*Iter);
677     Объявляет — TArray<UActorComponent*> OutActorComponents;
678     Вызывает Actor->GetComponents(OutActorComponents)
679     Перебор — for (UActorComponent* ActorComponent : OutActorComponents)
681       Если (ActorComponent->GetName() == ComponentName)
683         Вызывает ActorComponents.AddUnique(ActorComponent)
689 Перебор — for (UActorComponent* ActorComponent : ActorComponents)
691   Объявляет — FGuid ObjectHandle = SequencerPtr->GetHandleToObject(ActorComponent);
692   Объявляет — const FMovieSceneBinding* Binding = MovieScene->FindBinding(ObjectHandle);
694   Объявляет — const bool bAlreadyExists = Algo::FindBy(Binding->GetTracks(), MaterialInfo, GetMaterialInfoForTrack) != nullptr;
695   Если (!bAlreadyExists)
697     Объявляет — UMovieSceneComponentMaterialTrack* MaterialTrack = MovieScene->AddTrack<UMovieSceneComponentMaterialTrack>(ObjectHandle);
698     Вызывает MaterialTrack->Modify()
699     Вызывает MaterialTrack->SetMaterialInfo(MaterialInfo)
701     Объявляет — UMaterialInterface* MaterialInterface = GetMaterialInterfaceForTrack(ObjectHandle, MaterialTrack);
702     Объявляет — FText TrackDisplayName;
703     Выбор ветви — switch (MaterialInfo.MaterialType)
705       Ветка EComponentMaterialType::Empty
706         Выходит из ближайшего цикла или switch — break;
707       Ветка EComponentMaterialType::IndexedMaterial
708         Записывает в TrackDisplayName значение !MaterialInfo.MaterialSlotName.IsNone() ? FText::Format(LOCTEXT("SlotMaterialTrackName", "Material Slot: {0}"), FText::FromName(MaterialInfo.MaterialSlotName)) : FText::Format(LOCTEXT("IndexedMaterialTrackName", "Material Element {0}"), FText::AsNumber(MaterialInfo.MaterialSlotIndex))
710         Выходит из ближайшего цикла или switch — break;
711       Ветка EComponentMaterialType::OverlayMaterial
712         Записывает в TrackDisplayName значение FText::Format(LOCTEXT("OverlayMaterialTrackName", "Overlay Material {0}"), MaterialInterface ? FText::FromString(MaterialInterface->GetName()) : FText())
713         Выходит из ближайшего цикла или switch — break;
714       Ветка EComponentMaterialType::DecalMaterial
715         Записывает в TrackDisplayName значение FText::Format(LOCTEXT("DecalMaterialTrackName", "Decal Material {0}"), MaterialInterface ? FText::FromString(MaterialInterface->GetName()) : FText())
716         Выходит из ближайшего цикла или switch — break;
717       Ветка EComponentMaterialType::VolumetricCloudMaterial
718         Записывает в TrackDisplayName значение FText::Format(LOCTEXT("CloudMaterialTrackName", "Volumetric Cloud Material {0}"), MaterialInterface ? FText::FromString(MaterialInterface->GetName()) : FText())
719         Выходит из ближайшего цикла или switch — break;
720       Ветка EComponentMaterialType::SlotOverlayMaterial
721         Записывает в TrackDisplayName значение !MaterialInfo.MaterialSlotName.IsNone() ? FText::Format(LOCTEXT("SlotOverlayMaterialTrackName", "Overlay Slot: {0}"), FText::FromName(MaterialInfo.MaterialSlotName)) : FText::Format(LOCTEXT("IndexedSlotOverlayMaterialTrackName", "Overlay Element {0}"), FText::AsNumber(MaterialInfo.MaterialSlotIndex))
724         Выходит из ближайшего цикла или switch — break;
725       Ветка default
726         Выходит из ближайшего цикла или switch — break;
729     Если (!TrackDisplayName.IsEmpty())
731       Вызывает MaterialTrack->SetDisplayName(TrackDisplayName)
736 Вызывает SequencerPtr->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::MovieSceneStructureItemAdded)
```

<a id="sym-1064509"></a>

## FComponentMaterialTrackEditor::HandleAddComponentMaterialActionExecute::__anona83f8c2d0802

Source/Editor/MovieSceneTools/Private/TrackEditors/MaterialTrackEditor.cpp, строка 650 · function

```
FComponentMaterialTrackEditor::HandleAddComponentMaterialActionExecute::__anona83f8c2d0802(UMovieSceneTrack* InTrack)
```

Лямбда AST · строки 650–653

```
649 Захват лямбды — []
651 Объявляет — UMovieSceneComponentMaterialTrack* MaterialTrack = Cast<UMovieSceneComponentMaterialTrack>(InTrack);
652 Возвращает MaterialTrack ? MaterialTrack->GetMaterialInfo() : FComponentMaterialInfo()
```

<a id="sym-1064510"></a>

## FObjectPropertyTrackEditor::FObjectPropertyTrackEditor

Source/Editor/MovieSceneTools/Private/TrackEditors/ObjectPropertyTrackEditor.cpp, строка 30 · function

```
FObjectPropertyTrackEditor::FObjectPropertyTrackEditor(TSharedRef<ISequencer> InSequencer)
```

AST · строки 30–32

```
31 Инициализирует — : FPropertyTrackEditor(InSequencer, GetAnimatedPropertyTypes())
32 Пустое тело функции.
```

<a id="sym-1064511"></a>

## FObjectPropertyTrackEditor::CreateTrackEditor

Source/Editor/MovieSceneTools/Private/TrackEditors/ObjectPropertyTrackEditor.cpp, строка 34 · function

```
TSharedRef<ISequencerTrackEditor> FObjectPropertyTrackEditor::CreateTrackEditor(TSharedRef<ISequencer> OwningSequencer)
```

AST · строки 34–37

```
36 Возвращает MakeShared<FObjectPropertyTrackEditor>(OwningSequencer)
```

<a id="sym-1064512"></a>

## FObjectPropertyTrackEditor::GetDisplayName

Source/Editor/MovieSceneTools/Private/TrackEditors/ObjectPropertyTrackEditor.cpp, строка 39 · function

```
FText FObjectPropertyTrackEditor::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "ObjectPropertyTrackEditor_DisplayName", "Object Property". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–42

```
41 Возвращает LOCTEXT("ObjectPropertyTrackEditor_DisplayName", "Object Property")
```

<a id="sym-1064513"></a>

## FObjectPropertyTrackEditor::GenerateKeysFromPropertyChanged

Source/Editor/MovieSceneTools/Private/TrackEditors/ObjectPropertyTrackEditor.cpp, строка 44 · function

```
void FObjectPropertyTrackEditor::GenerateKeysFromPropertyChanged(const FPropertyChangedParams & PropertyChangedParams,UMovieSceneSection * SectionToKey,FGeneratedTrackKeys & OutGeneratedKeys)
```

AST · строки 44–58

```
49 Объявляет — const FObjectPropertyBase* ObjectProperty = CastField<FObjectPropertyBase>(PropertyChangedParams.PropertyPath.GetLeafMostProperty().Property.Get());
50 Если (!ObjectProperty)
52   Вызывает UE_LOGF(LogMovieScene, Warning, "FObjectPropertyTrackEditor::GenerateKeysFromPropertyChanged called with non-object property type")
53   Завершает вызов без значения
56 Объявляет — UObject* Existing = PropertyChangedParams.GetPropertyValue<UObject*>();
57 Вызывает OutGeneratedKeys.Add(FMovieSceneChannelValueSetter::Create<FMovieSceneObjectPathChannel>(0, Existing, true))
```

<a id="sym-1064514"></a>

## FObjectPropertyTrackEditor::InitializeNewTrack

Source/Editor/MovieSceneTools/Private/TrackEditors/ObjectPropertyTrackEditor.cpp, строка 60 · function

```
void FObjectPropertyTrackEditor::InitializeNewTrack(UMovieSceneObjectPropertyTrack * NewTrack,FPropertyChangedParams PropertyChangedParams)
```

AST · строки 60–118

```
62 Вызывает FPropertyTrackEditor::InitializeNewTrack(NewTrack, PropertyChangedParams)
64 Объявляет — const FObjectPropertyBase* KeyedProperty = CastField<FObjectPropertyBase>(PropertyChangedParams.PropertyPath.GetLeafMostProperty().Property.Get());
65 Если (KeyedProperty)
67   Записывает в NewTrack->PropertyClass значение KeyedProperty->PropertyClass
69   Если (KeyedProperty->HasAllPropertyFlags(CPF_UObjectWrapper))
71     Объявляет — const FClassProperty* ClassProperty = CastField<FClassProperty>(KeyedProperty);
72     Если (ClassProperty)
74       Записывает в NewTrack->PropertyClass значение ClassProperty->MetaClass
75       Записывает в NewTrack->bClassProperty значение true
79   Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::LoadModuleChecked<FAssetToolsModule>("AssetTools");
80   Объявляет — TArray< TWeakPtr<IAssetTypeActions> > AssetTypeActions;
81   Вызывает AssetToolsModule.Get().GetAssetTypeActionsList(AssetTypeActions)
83   Объявляет — TSharedPtr<IAssetTypeActions> ClosestActions;
86   Перебор — for (TWeakPtr<IAssetTypeActions> WeakActions : AssetTypeActions)
88     Объявляет — TSharedPtr<IAssetTypeActions> Actions = WeakActions.Pin();
89     Если (Actions.IsValid())
91       Объявляет — UClass* SupportedClass = Actions->GetSupportedClass();
92       Если (SupportedClass)
95         Если (NewTrack->PropertyClass == SupportedClass)
97           Записывает в ClosestActions значение Actions
98           Выходит из ближайшего цикла или switch — break;
101         Если (NewTrack->PropertyClass->IsChildOf(SupportedClass))
104           Если (!ClosestActions.IsValid() || SupportedClass->IsChildOf(ClosestActions->GetSupportedClass()))
106             Записывает в ClosestActions значение Actions
113   Если (ClosestActions.IsValid())
115     Вызывает NewTrack->SetColorTint(ClosestActions->GetTypeColor().WithAlpha(75))
```

<a id="sym-1064515"></a>

## FObjectPropertyTrackEditor::FObjectPropertyTrackEditor

Source/Editor/MovieSceneTools/Private/TrackEditors/ObjectPropertyTrackEditor.h, строка 27 · prototype

```
FObjectPropertyTrackEditor::FObjectPropertyTrackEditor(TSharedRef<ISequencer> InSequencer)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064510)

Комментарий исходника

```
Constructor.
```

<a id="sym-1064516"></a>

## FObjectPropertyTrackEditor::GetAnimatedPropertyTypes

Source/Editor/MovieSceneTools/Private/TrackEditors/ObjectPropertyTrackEditor.h, строка 32 · function

```
TArray<FAnimatedPropertyKey,TInlineAllocator<1>> FObjectPropertyTrackEditor::GetAnimatedPropertyTypes()
```

AST · строки 32–35

```
34 Возвращает TArray<FAnimatedPropertyKey, TInlineAllocator<1>>({ FAnimatedPropertyKey::FromPropertyType(FObjectPropertyBase::StaticClass()) })
```

<a id="sym-1064517"></a>

## FObjectPropertyTrackEditor::CreateTrackEditor

Source/Editor/MovieSceneTools/Private/TrackEditors/ObjectPropertyTrackEditor.h, строка 38 · prototype

```
TSharedRef<ISequencerTrackEditor> FObjectPropertyTrackEditor::CreateTrackEditor(TSharedRef<ISequencer> OwningSequencer)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064511)

Комментарий исходника

```
Factory function
```

<a id="sym-1064518"></a>

## FObjectPropertyTrackEditor::GetDisplayName

Source/Editor/MovieSceneTools/Private/TrackEditors/ObjectPropertyTrackEditor.h, строка 43 · prototype

```
FText FObjectPropertyTrackEditor::GetDisplayName() const
```

[Разбор связанной реализации](symbols-1065.md#sym-1064512)

Комментарий исходника

```
~ ISequencerTrackEditor interface
```

<a id="sym-1064519"></a>

## FObjectPropertyTrackEditor::GenerateKeysFromPropertyChanged

Source/Editor/MovieSceneTools/Private/TrackEditors/ObjectPropertyTrackEditor.h, строка 44 · prototype

```
void FObjectPropertyTrackEditor::GenerateKeysFromPropertyChanged(const FPropertyChangedParams & PropertyChangedParams,UMovieSceneSection * SectionToKey,FGeneratedTrackKeys & OutGeneratedKeys)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064513)

<a id="sym-1064520"></a>

## FObjectPropertyTrackEditor::InitializeNewTrack

Source/Editor/MovieSceneTools/Private/TrackEditors/ObjectPropertyTrackEditor.h, строка 45 · prototype

```
void FObjectPropertyTrackEditor::InitializeNewTrack(UMovieSceneObjectPropertyTrack * NewTrack,FPropertyChangedParams PropertyChangedParams)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064514)

<a id="sym-1064521"></a>

## FParticleParameterTrackEditor::FParticleParameterTrackEditor

Source/Editor/MovieSceneTools/Private/TrackEditors/ParticleParameterTrackEditor.cpp, строка 17 · function

```
FParticleParameterTrackEditor::FParticleParameterTrackEditor(TSharedRef<ISequencer> InSequencer)
```

AST · строки 17–20

```
18 Инициализирует — : FMovieSceneTrackEditor( InSequencer )
19 Пустое тело функции.
```

<a id="sym-1064522"></a>

## FParticleParameterTrackEditor::CreateTrackEditor

Source/Editor/MovieSceneTools/Private/TrackEditors/ParticleParameterTrackEditor.cpp, строка 23 · function

```
TSharedRef<ISequencerTrackEditor> FParticleParameterTrackEditor::CreateTrackEditor(TSharedRef<ISequencer> OwningSequencer)
```

AST · строки 23–26

```
25 Возвращает MakeShareable( new FParticleParameterTrackEditor( OwningSequencer ) )
```

<a id="sym-1064523"></a>

## FParticleParameterTrackEditor::MakeSectionInterface

Source/Editor/MovieSceneTools/Private/TrackEditors/ParticleParameterTrackEditor.cpp, строка 29 · function

```
TSharedRef<ISequencerSection> FParticleParameterTrackEditor::MakeSectionInterface(UMovieSceneSection & SectionObject,UMovieSceneTrack & Track,FGuid ObjectBinding)
```

AST · строки 29–35

```
31 Объявляет — UMovieSceneParameterSection* ParameterSection = Cast<UMovieSceneParameterSection>(&SectionObject);
32 Вызывает checkf( ParameterSection != nullptr, TEXT("Unsupported section type.") )
34 Возвращает MakeShareable(new FParameterSection( *ParameterSection, GetSequencer() ))
```

<a id="sym-1064524"></a>

## FParticleParameterTrackEditor::GetDisplayName

Source/Editor/MovieSceneTools/Private/TrackEditors/ParticleParameterTrackEditor.cpp, строка 37 · function

```
FText FParticleParameterTrackEditor::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "ParticleParameterTrackEditor_DisplayName", "Particle Parameter". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–40

```
39 Возвращает LOCTEXT("ParticleParameterTrackEditor_DisplayName", "Particle Parameter")
```

<a id="sym-1064525"></a>

## FParticleParameterTrackEditor::BuildOutlinerEditWidget

Source/Editor/MovieSceneTools/Private/TrackEditors/ParticleParameterTrackEditor.cpp, строка 42 · function

```
TSharedPtr<SWidget> FParticleParameterTrackEditor::BuildOutlinerEditWidget(const FGuid & ObjectBinding,UMovieSceneTrack * Track,const FBuildEditWidgetParams & Params)
```

AST · строки 42–49

```
44 Объявляет — UMovieSceneParticleParameterTrack* ParticleParameterTrack = Cast<UMovieSceneParticleParameterTrack>(Track);
46 Возвращает UE::Sequencer::MakeAddButton(LOCTEXT("ParameterText", "Parameter"), FOnGetContent::CreateSP(this, &FParticleParameterTrackEditor::OnGetAddParameterMenuContent, ObjectBinding, ParticleParameterTrack), Params.ViewModel)
```

<a id="sym-1064526"></a>

## FParticleParameterTrackEditor::BuildObjectBindingTrackMenu

Source/Editor/MovieSceneTools/Private/TrackEditors/ParticleParameterTrackEditor.cpp, строка 52 · function

```
void FParticleParameterTrackEditor::BuildObjectBindingTrackMenu(FMenuBuilder & MenuBuilder,const TArray<FGuid> & ObjectBindings,const UClass * ObjectClass)
```

AST · строки 52–68

```
54 Если ( ObjectClass->IsChildOf( AEmitter::StaticClass() ) || ObjectClass->IsChildOf( UParticleSystemComponent::StaticClass() ) )
56   Объявляет — const TSharedPtr<ISequencer> ParentSequencer = GetSequencer();
58   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT( "AddParticleParameterTrackLabel", "Particle Parameter Track" ), LOCTEXT( "AddParticleParameterTrackTooltip", "Adds a track for controlling particle parameter values." ), FSlateIcon(), FUIAction ( FExecuteAction::CreateSP( this, &FParticleParameterTrackEditor::AddParticleParameterTrack, ObjectBindings ), FCanExecuteAction::CreateSP( this, &FParticleParameterTrackEditor::CanAddParticleParameterTrack, ObjectBindings[0] ) ))
```

<a id="sym-1064527"></a>

## FParticleParameterTrackEditor::SupportsType

Source/Editor/MovieSceneTools/Private/TrackEditors/ParticleParameterTrackEditor.cpp, строка 71 · function

```
bool FParticleParameterTrackEditor::SupportsType(TSubclassOf<UMovieSceneTrack> Type) const
```

AST · строки 71–74

```
73 Возвращает Type == UMovieSceneParticleParameterTrack::StaticClass()
```

<a id="sym-1064528"></a>

## FParticleParameterTrackEditor::OnGetAddParameterMenuContent

Source/Editor/MovieSceneTools/Private/TrackEditors/ParticleParameterTrackEditor.cpp, строка 77 · function

```
TSharedRef<SWidget> FParticleParameterTrackEditor::OnGetAddParameterMenuContent(FGuid ObjectBinding,UMovieSceneParticleParameterTrack * ParticleParameterTrack)
```

AST · строки 77–125

```
79 Объявляет — FMenuBuilder AddParameterMenuBuilder(true, nullptr);
81 Объявляет — TSharedPtr<ISequencer> SequencerPtr = GetSequencer();
82 Объявляет — UParticleSystemComponent* ParticleSystemComponent = GetParticleSystemComponentForBinding(ObjectBinding);
84 Если ( ParticleSystemComponent != nullptr )
86   Объявляет — TArray<FParameterNameAndAction> ParameterNamesAndActions;
87   Объявляет — const TArray<FParticleSysParam> InstanceParameters = ParticleSystemComponent->GetAsyncInstanceParameters();
88   Перебор — for ( const FParticleSysParam& ParticleSystemParameter : InstanceParameters )
90     Выбор ветви — switch ( ParticleSystemParameter.ParamType )
92       Ветка PSPT_Scalar
94         Объявляет — FUIAction AddParameterMenuAction( FExecuteAction::CreateSP( this, &FParticleParameterTrackEditor::AddScalarParameter, ObjectBinding, ParticleParameterTrack, ParticleSystemParameter.Name ) );
95         Объявляет — FParameterNameAndAction NameAndAction( ParticleSystemParameter.Name, AddParameterMenuAction );
96         Вызывает ParameterNamesAndActions.Add( NameAndAction )
97         Выходит из ближайшего цикла или switch — break;
99       Ветка PSPT_Vector
101         Объявляет — FUIAction AddParameterMenuAction( FExecuteAction::CreateSP( this, &FParticleParameterTrackEditor::AddVectorParameter, ObjectBinding, ParticleParameterTrack, ParticleSystemParameter.Name ) );
102         Объявляет — FParameterNameAndAction NameAndAction( ParticleSystemParameter.Name, AddParameterMenuAction );
103         Вызывает ParameterNamesAndActions.Add( NameAndAction )
104         Выходит из ближайшего цикла или switch — break;
106       Ветка PSPT_Color
108         Объявляет — FUIAction AddParameterMenuAction( FExecuteAction::CreateSP( this, &FParticleParameterTrackEditor::AddColorParameter, ObjectBinding, ParticleParameterTrack, ParticleSystemParameter.Name ) );
109         Объявляет — FParameterNameAndAction NameAndAction( ParticleSystemParameter.Name, AddParameterMenuAction );
110         Вызывает ParameterNamesAndActions.Add( NameAndAction )
111         Выходит из ближайшего цикла или switch — break;
117   Вызывает ParameterNamesAndActions.Sort()
118   Перебор — for ( FParameterNameAndAction NameAndAction : ParameterNamesAndActions )
120     Вызывает AddParameterMenuBuilder.AddMenuEntry( FText::FromName( NameAndAction.ParameterName ), FText(), FSlateIcon(), NameAndAction.Action )
124 Возвращает AddParameterMenuBuilder.MakeWidget()
```

<a id="sym-1064529"></a>

## FParticleParameterTrackEditor::CanAddParticleParameterTrack

Source/Editor/MovieSceneTools/Private/TrackEditors/ParticleParameterTrackEditor.cpp, строка 128 · function

```
bool FParticleParameterTrackEditor::CanAddParticleParameterTrack(FGuid ObjectBinding)
```

AST · строки 128–131

```
130 Возвращает GetSequencer()->GetFocusedMovieSceneSequence()->GetMovieScene()->FindTrack( UMovieSceneParticleParameterTrack::StaticClass(), ObjectBinding, TrackName ) == nullptr
```

<a id="sym-1064530"></a>

## FParticleParameterTrackEditor::AddParticleParameterTrack

Source/Editor/MovieSceneTools/Private/TrackEditors/ParticleParameterTrackEditor.cpp, строка 134 · function

```
void FParticleParameterTrackEditor::AddParticleParameterTrack(TArray<FGuid> ObjectBindings)
```

AST · строки 134–144

```
136 Объявляет — const FScopedTransaction Transaction(LOCTEXT("AddParticleParameterTrack", "Add particle parameter track"));
138 Перебор — for (FGuid ObjectBinding : ObjectBindings)
140   Вызывает FindOrCreateTrackForObject(ObjectBinding, UMovieSceneParticleParameterTrack::StaticClass(), TrackName, true)
143 Вызывает GetSequencer()->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::MovieSceneStructureItemAdded)
```

<a id="sym-1064531"></a>

## FParticleParameterTrackEditor::AddScalarParameter

Source/Editor/MovieSceneTools/Private/TrackEditors/ParticleParameterTrackEditor.cpp, строка 147 · function

```
void FParticleParameterTrackEditor::AddScalarParameter(FGuid ObjectBinding,UMovieSceneParticleParameterTrack * ParticleParameterTrack,FName ParameterName)
```

AST · строки 147–163

```
149 Объявляет — UParticleSystemComponent* ParticleSystemComponent = GetParticleSystemComponentForBinding(ObjectBinding);
150 Если (ParticleSystemComponent != nullptr)
152   Объявляет — const FScopedTransaction Transaction(LOCTEXT("AddScalarParameter", "Add scalar parameter"));
154   Объявляет — FFrameNumber KeyTime = GetTimeForKey();
155   Объявляет — float Value;
156   Вызывает ParticleSystemComponent->GetFloatParameter(ParameterName, Value)
158   Вызывает ParticleParameterTrack->Modify()
159   Вызывает ParticleParameterTrack->AddScalarParameterKey(ParameterName, KeyTime, Value, GetSequencer()->GetKeyInterpolation())
161   Вызывает GetSequencer()->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::MovieSceneStructureItemAdded)
```

<a id="sym-1064532"></a>

## FParticleParameterTrackEditor::AddVectorParameter

Source/Editor/MovieSceneTools/Private/TrackEditors/ParticleParameterTrackEditor.cpp, строка 166 · function

```
void FParticleParameterTrackEditor::AddVectorParameter(FGuid ObjectBinding,UMovieSceneParticleParameterTrack * ParticleParameterTrack,FName ParameterName)
```

AST · строки 166–182

```
168 Объявляет — UParticleSystemComponent* ParticleSystemComponent = GetParticleSystemComponentForBinding(ObjectBinding);
169 Если (ParticleSystemComponent != nullptr)
171   Объявляет — const FScopedTransaction Transaction(LOCTEXT("AddVectorParameter", "Add vector parameter"));
173   Объявляет — FFrameNumber KeyTime = GetTimeForKey();
174   Объявляет — FVector Value;
175   Вызывает ParticleSystemComponent->GetVectorParameter(ParameterName, Value)
177   Вызывает ParticleParameterTrack->Modify()
178   Вызывает ParticleParameterTrack->AddVectorParameterKey(ParameterName, KeyTime, Value, GetSequencer()->GetKeyInterpolation())
180   Вызывает GetSequencer()->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::MovieSceneStructureItemAdded)
```

<a id="sym-1064533"></a>

## FParticleParameterTrackEditor::AddColorParameter

Source/Editor/MovieSceneTools/Private/TrackEditors/ParticleParameterTrackEditor.cpp, строка 185 · function

```
void FParticleParameterTrackEditor::AddColorParameter(FGuid ObjectBinding,UMovieSceneParticleParameterTrack * ParticleParameterTrack,FName ParameterName)
```

AST · строки 185–201

```
187 Объявляет — UParticleSystemComponent* ParticleSystemComponent = GetParticleSystemComponentForBinding(ObjectBinding);
188 Если (ParticleSystemComponent != nullptr)
190   Объявляет — const FScopedTransaction Transaction(LOCTEXT("AddColorParameter", "Add color parameter"));
192   Объявляет — FFrameNumber KeyTime = GetTimeForKey();
193   Объявляет — FLinearColor Value;
194   Вызывает ParticleSystemComponent->GetColorParameter(ParameterName, Value)
196   Вызывает ParticleParameterTrack->Modify()
197   Вызывает ParticleParameterTrack->AddColorParameterKey(ParameterName, KeyTime, Value, GetSequencer()->GetKeyInterpolation())
199   Вызывает GetSequencer()->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::MovieSceneStructureItemAdded)
```

<a id="sym-1064534"></a>

## FParticleParameterTrackEditor::GetParticleSystemComponentForBinding

Source/Editor/MovieSceneTools/Private/TrackEditors/ParticleParameterTrackEditor.cpp, строка 204 · function

```
UParticleSystemComponent * FParticleParameterTrackEditor::GetParticleSystemComponentForBinding(FGuid ObjectBinding)
```

AST · строки 204–223

```
206 Объявляет — TSharedPtr<ISequencer> SequencerPtr = GetSequencer();
207 Объявляет — UParticleSystemComponent* ParticleSystemComponent = nullptr;
209 Если (SequencerPtr.IsValid())
211   Объявляет — UObject* BoundObject = SequencerPtr->FindSpawnedObjectOrTemplate(ObjectBinding);
212   Записывает в ParticleSystemComponent значение Cast<UParticleSystemComponent>(BoundObject)
213   Если (ParticleSystemComponent == nullptr)
215     Объявляет — AEmitter* Emitter = Cast<AEmitter>(BoundObject);
216     Записывает в ParticleSystemComponent значение Emitter != nullptr ? Emitter->GetParticleSystemComponent() : nullptr
222 Возвращает ParticleSystemComponent
```

<a id="sym-1064535"></a>

## FParticleParameterTrackEditor::FParticleParameterTrackEditor

Source/Editor/MovieSceneTools/Private/TrackEditors/ParticleParameterTrackEditor.h, строка 30 · prototype

```
FParticleParameterTrackEditor::FParticleParameterTrackEditor(TSharedRef<ISequencer> InSequencer)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064521)

Комментарий исходника

```
Constructor.
```

<a id="sym-1064536"></a>

## FParticleParameterTrackEditor::~FParticleParameterTrackEditor

Source/Editor/MovieSceneTools/Private/TrackEditors/ParticleParameterTrackEditor.h, строка 33 · prototype

```
FParticleParameterTrackEditor::~FParticleParameterTrackEditor()
```

Явное объявление · строки 33–33

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1064537"></a>

## FParticleParameterTrackEditor::CreateTrackEditor

Source/Editor/MovieSceneTools/Private/TrackEditors/ParticleParameterTrackEditor.h, строка 41 · prototype

```
TSharedRef<ISequencerTrackEditor> FParticleParameterTrackEditor::CreateTrackEditor(TSharedRef<ISequencer> OwningSequencer)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064522)

Комментарий исходника

```
Creates an instance of this class.  Called by a sequencer.

@param OwningSequencer The sequencer instance to be used by this tool.
@return The new instance of this class.
```

<a id="sym-1064538"></a>

## FParticleParameterTrackEditor::GetDisplayName

Source/Editor/MovieSceneTools/Private/TrackEditors/ParticleParameterTrackEditor.h, строка 45 · prototype

```
FText FParticleParameterTrackEditor::GetDisplayName() const
```

[Разбор связанной реализации](symbols-1065.md#sym-1064524)

<a id="sym-1064539"></a>

## FParticleParameterTrackEditor::BuildOutlinerEditWidget

Source/Editor/MovieSceneTools/Private/TrackEditors/ParticleParameterTrackEditor.h, строка 46 · prototype

```
TSharedPtr<SWidget> FParticleParameterTrackEditor::BuildOutlinerEditWidget(const FGuid & ObjectBinding,UMovieSceneTrack * Track,const FBuildEditWidgetParams & Params)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064525)

<a id="sym-1064540"></a>

## FParticleParameterTrackEditor::MakeSectionInterface

Source/Editor/MovieSceneTools/Private/TrackEditors/ParticleParameterTrackEditor.h, строка 47 · prototype

```
TSharedRef<ISequencerSection> FParticleParameterTrackEditor::MakeSectionInterface(UMovieSceneSection & SectionObject,UMovieSceneTrack & Track,FGuid ObjectBinding)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064523)

<a id="sym-1064541"></a>

## FParticleParameterTrackEditor::SupportsType

Source/Editor/MovieSceneTools/Private/TrackEditors/ParticleParameterTrackEditor.h, строка 48 · prototype

```
bool FParticleParameterTrackEditor::SupportsType(TSubclassOf<UMovieSceneTrack> Type) const
```

[Разбор связанной реализации](symbols-1065.md#sym-1064527)

<a id="sym-1064542"></a>

## FParticleParameterTrackEditor::FParameterNameAndAction::FParameterNameAndAction

Source/Editor/MovieSceneTools/Private/TrackEditors/ParticleParameterTrackEditor.h, строка 60 · function

```
FParticleParameterTrackEditor::FParameterNameAndAction::FParameterNameAndAction(FName InParameterName,FUIAction InAction)
```

AST · строки 60–64

```
62 Записывает в ParameterName значение InParameterName
63 Записывает в Action значение InAction
```

<a id="sym-1064543"></a>

## FParticleParameterTrackEditor::FParameterNameAndAction::operator <

Source/Editor/MovieSceneTools/Private/TrackEditors/ParticleParameterTrackEditor.h, строка 66 · function

```
bool FParticleParameterTrackEditor::FParameterNameAndAction::operator <(FParameterNameAndAction const & Other) const
```

Возвращает результат ParameterName.LexicalLess с аргументами Other.ParameterName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 66–69

```
68 Возвращает ParameterName.LexicalLess(Other.ParameterName)
```

<a id="sym-1064544"></a>

## FParticleParameterTrackEditor::BuildObjectBindingTrackMenu

Source/Editor/MovieSceneTools/Private/TrackEditors/ParticleParameterTrackEditor.h, строка 72 · prototype

```
void FParticleParameterTrackEditor::BuildObjectBindingTrackMenu(FMenuBuilder & MenuBuilder,const TArray<FGuid> & ObjectBindings,const UClass * ObjectClass)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064526)

<a id="sym-1064545"></a>

## FParticleParameterTrackEditor::OnGetAddParameterMenuContent

Source/Editor/MovieSceneTools/Private/TrackEditors/ParticleParameterTrackEditor.h, строка 75 · prototype

```
TSharedRef<SWidget> FParticleParameterTrackEditor::OnGetAddParameterMenuContent(FGuid ObjectBinding,UMovieSceneParticleParameterTrack * ParticleParameterTrack)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064528)

Комментарий исходника

```
Provides the contents of the add parameter menu.
```

<a id="sym-1064546"></a>

## FParticleParameterTrackEditor::CanAddParticleParameterTrack

Source/Editor/MovieSceneTools/Private/TrackEditors/ParticleParameterTrackEditor.h, строка 77 · prototype

```
bool FParticleParameterTrackEditor::CanAddParticleParameterTrack(FGuid ObjectBinding)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064529)

<a id="sym-1064547"></a>

## FParticleParameterTrackEditor::AddParticleParameterTrack

Source/Editor/MovieSceneTools/Private/TrackEditors/ParticleParameterTrackEditor.h, строка 79 · prototype

```
void FParticleParameterTrackEditor::AddParticleParameterTrack(TArray<FGuid> ObjectBindings)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064530)

<a id="sym-1064548"></a>

## FParticleParameterTrackEditor::AddScalarParameter

Source/Editor/MovieSceneTools/Private/TrackEditors/ParticleParameterTrackEditor.h, строка 86 · prototype

```
void FParticleParameterTrackEditor::AddScalarParameter(FGuid ObjectBinding,UMovieSceneParticleParameterTrack * ParticleParameterTrack,FName ParameterName)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064531)

Комментарий исходника

```
Adds a scalar parameter and initial key to a material track.
@param ObjectBinding The object binding which owns the material track.
@param ParticleParameterTrack The track to Add the section to.
@param ParameterName The name of the parameter to add an initial key for.
```

<a id="sym-1064549"></a>

## FParticleParameterTrackEditor::AddVectorParameter

Source/Editor/MovieSceneTools/Private/TrackEditors/ParticleParameterTrackEditor.h, строка 93 · prototype

```
void FParticleParameterTrackEditor::AddVectorParameter(FGuid ObjectBinding,UMovieSceneParticleParameterTrack * ParticleParameterTrack,FName ParameterName)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064532)

Комментарий исходника

```
Adds a vector parameter and initial key to a material track.
@param ObjectBinding The object binding which owns the material track.
@param ParticleParameterTrack The track to Add the section to.
@param ParameterName The name of the parameter to add an initial key for.
```

<a id="sym-1064550"></a>

## FParticleParameterTrackEditor::AddColorParameter

Source/Editor/MovieSceneTools/Private/TrackEditors/ParticleParameterTrackEditor.h, строка 100 · prototype

```
void FParticleParameterTrackEditor::AddColorParameter(FGuid ObjectBinding,UMovieSceneParticleParameterTrack * ParticleParameterTrack,FName ParameterName)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064533)

Комментарий исходника

```
Adds a Color parameter and initial key to a material track.
@param ObjectBinding The object binding which owns the material track.
@param ParticleParameterTrack The track to Add the section to.
@param ParameterName The name of the parameter to add an initial key for.
```

<a id="sym-1064551"></a>

## FParticleParameterTrackEditor::GetParticleSystemComponentForBinding

Source/Editor/MovieSceneTools/Private/TrackEditors/ParticleParameterTrackEditor.h, строка 104 · prototype

```
UParticleSystemComponent * FParticleParameterTrackEditor::GetParticleSystemComponentForBinding(FGuid ObjectBinding)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064534)

Комментарий исходника

```
Gets the particle system component for the supplied object binding.  This works for emitter actors and
directly bound particle components.
```

<a id="sym-1064552"></a>

## FParticleSection::FParticleSection

Source/Editor/MovieSceneTools/Private/TrackEditors/ParticleTrackEditor.cpp, строка 32 · function

```
FParticleSection::FParticleSection(UMovieSceneSection & InSection,TSharedRef<ISequencer> InOwningSequencer)
```

AST · строки 32–36

```
33 Инициализирует — : Section( InSection ) , OwningSequencerPtr( InOwningSequencer )
35 Пустое тело функции.
```

<a id="sym-1064553"></a>

## FParticleSection::~FParticleSection

Source/Editor/MovieSceneTools/Private/TrackEditors/ParticleTrackEditor.cpp, строка 39 · function

```
FParticleSection::~FParticleSection()
```

AST · строки 39–41

```
40 Пустое тело функции.
```

<a id="sym-1064554"></a>

## FParticleSection::GetSectionObject

Source/Editor/MovieSceneTools/Private/TrackEditors/ParticleTrackEditor.cpp, строка 44 · function

```
UMovieSceneSection * FParticleSection::GetSectionObject()
```

Применяет унарный оператор & к Section и возвращает результат.

AST · строки 44–47

```
46 Возвращает &Section
```

<a id="sym-1064555"></a>

## FParticleSection::GetSectionHeight

Source/Editor/MovieSceneTools/Private/TrackEditors/ParticleTrackEditor.cpp, строка 49 · function

```
float FParticleSection::GetSectionHeight(const UE::Sequencer::FViewDensityInfo & ViewDensity) const
```

Возвращает результат ViewDensity.UniformHeight.Get с аргументами AnimatableParticleEditorConstants::ParticleTrackHeight. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 49–52

```
51 Возвращает ViewDensity.UniformHeight.Get(AnimatableParticleEditorConstants::ParticleTrackHeight)
```

<a id="sym-1064556"></a>

## FParticleSection::OnPaintSection

Source/Editor/MovieSceneTools/Private/TrackEditors/ParticleTrackEditor.cpp, строка 54 · function

```
int32 FParticleSection::OnPaintSection(FSequencerSectionPainter & InPainter) const
```

AST · строки 54–210

```
56 Объявляет — TSharedPtr<ISequencer> OwningSequencer = OwningSequencerPtr.Pin();
58 Если (!OwningSequencer.IsValid())
60   Возвращает InPainter.LayerId + 1
63 Объявляет — const ESlateDrawEffect DrawEffects = InPainter.bParentEnabled ? ESlateDrawEffect::None : ESlateDrawEffect::DisabledEffect;
64 Объявляет — UMovieSceneParticleSection* AnimSection = Cast<UMovieSceneParticleSection>( &Section );
65 Объявляет — const FTimeToPixel& TimeToPixelConverter = InPainter.GetTimeConverter();
67 Объявляет — FLinearColor TrackColor;
70 Объявляет — bool bIsLooping = false;
71 Объявляет — double LastEmitterEndTime = 0;
72 Объявляет — UMovieSceneParticleSection* ParticleSection = Cast<UMovieSceneParticleSection>( &Section );
73 Если ( ParticleSection != nullptr )
75   Объявляет — UMovieSceneParticleTrack* ParentTrack = Cast<UMovieSceneParticleTrack>( ParticleSection->GetOuter() );
76   Если ( ParentTrack != nullptr )
78     Записывает в TrackColor значение ParentTrack->GetColorTint()
80     Объявляет — FGuid ObjectHandle;
81     Перебор — for ( const FMovieSceneBinding& Binding : ((const UMovieScene*)OwningSequencer->GetFocusedMovieSceneSequence()->GetMovieScene())->GetBindings() )
83       Если ( Binding.GetTracks().Contains( ParentTrack ) )
85         Записывает в ObjectHandle значение Binding.GetObjectGuid()
86         Выходит из ближайшего цикла или switch — break;
90     Если ( ObjectHandle.IsValid() )
92       Перебор — for (TWeakObjectPtr<> Object : OwningSequencer->FindObjectsInCurrentSequence(ObjectHandle))
94         Объявляет — UParticleSystemComponent* ParticleSystemComponent = Cast<UParticleSystemComponent>(Object.Get());
95         Если (AEmitter* ParticleSystemActor = Cast<AEmitter>(Object.Get()))
97           Записывает в ParticleSystemComponent значение ParticleSystemActor->GetParticleSystemComponent()
100         Если ( ParticleSystemComponent != nullptr && ParticleSystemComponent->Template != nullptr )
102           Перебор — for ( UParticleEmitter* Emitter : ParticleSystemComponent->Template->Emitters )
104             Объявляет — UParticleModuleRequired* RequiredModule = Emitter->GetLODLevel( 0 )->RequiredModule;
105             Обновляет bIsLooping операцией |= с RequiredModule->EmitterLoops == 0
106             Записывает в LastEmitterEndTime значение FMath::Max( LastEmitterEndTime, double(RequiredModule->EmitterDelay) + RequiredModule->EmitterDuration )
115 Объявляет — TArray<TRange<float>> DrawRanges;
116 Объявляет — TOptional<double> CurrentRangeStart;
118 Если (ParticleSection != nullptr)
120   Объявляет — TMovieSceneChannelData<const uint8> ChannelData = ParticleSection->ParticleKeys.GetData();
122   Объявляет — TArrayView<const FFrameNumber> Times = ChannelData.GetTimes();
123   Объявляет — TArrayView<const uint8> Values = ChannelData.GetValues();
125   Цикл — for (int32 Index = 0; Index < Times.Num(); ++Index)
127     Объявляет — const double Time = Times[Index] / TimeToPixelConverter.GetTickResolution();
128     Объявляет — const EParticleKey Value = (EParticleKey)Values[Index];
130     Если ( Value == EParticleKey::Activate )
132       Если ( CurrentRangeStart.IsSet() == false )
134         Записывает в CurrentRangeStart значение Time
136       Иначе
138         Если ( bIsLooping == false )
140           Если ( Time > CurrentRangeStart.GetValue() + LastEmitterEndTime )
142             Вызывает DrawRanges.Add( TRange<float>( CurrentRangeStart.GetValue(), CurrentRangeStart.GetValue() + LastEmitterEndTime ) )
144           Иначе
146             Вызывает DrawRanges.Add( TRange<float>( CurrentRangeStart.GetValue(), Time ) )
148           Записывает в CurrentRangeStart значение Time
152     Если ( Value == EParticleKey::Deactivate )
154       Если ( CurrentRangeStart.IsSet() )
156         Если (bIsLooping)
158           Вызывает DrawRanges.Add( TRange<float>( CurrentRangeStart.GetValue(), Time ) )
160         Иначе
162           Если ( Time > CurrentRangeStart.GetValue() + LastEmitterEndTime )
164             Вызывает DrawRanges.Add( TRange<float>( CurrentRangeStart.GetValue(), CurrentRangeStart.GetValue() + LastEmitterEndTime ) )
166           Иначе
168             Вызывает DrawRanges.Add( TRange<float>( CurrentRangeStart.GetValue(), Time ) )
171         Вызывает CurrentRangeStart.Reset()
176 Если ( CurrentRangeStart.IsSet() )
178   Если ( bIsLooping )
180     Вызывает DrawRanges.Add( TRange<float>( CurrentRangeStart.GetValue(), OwningSequencer->GetViewRange().GetUpperBoundValue() ) )
182   Иначе
184     Вызывает DrawRanges.Add( TRange<float>( CurrentRangeStart.GetValue(), CurrentRangeStart.GetValue() + LastEmitterEndTime ) )
188 Перебор — for ( const TRange<float>& DrawRange : DrawRanges )
190   Объявляет — float XOffset = TimeToPixelConverter.SecondsToPixel(DrawRange.GetLowerBoundValue());
191   Объявляет — float XSize = TimeToPixelConverter.SecondsToPixel(DrawRange.GetUpperBoundValue()) - XOffset;
192   Вызывает FSlateDrawElement::MakeBox( InPainter.DrawElements, InPainter.LayerId, InPainter.SectionGeometry.ToPaintGeometry( FVector2f( XSize, SequencerSectionConstants::KeySize.Y ), FSlateLayoutTransform(FVector2f( XOffset, (InPainter.SectionGeometry.GetLocalSize().Y - SequencerSectionConstants::KeySize.Y) / 2.f )) ), FAppStyle::GetBrush( "Sequencer.Section.Background" ), DrawEffects )
199   Вызывает FSlateDrawElement::MakeBox( InPainter.DrawElements, InPainter.LayerId, InPainter.SectionGeometry.ToPaintGeometry( FVector2f( XSize, SequencerSectionConstants::KeySize.Y ), FSlateLayoutTransform(FVector2f( XOffset, (InPainter.SectionGeometry.GetLocalSize().Y - SequencerSectionConstants::KeySize.Y) / 2.f )) ), FAppStyle::GetBrush( "Sequencer.Section.BackgroundTint" ), DrawEffects, TrackColor )
209 Возвращает InPainter.LayerId+1
```

<a id="sym-1064557"></a>

## FParticleTrackEditor::FParticleTrackEditor

Source/Editor/MovieSceneTools/Private/TrackEditors/ParticleTrackEditor.cpp, строка 213 · function

```
FParticleTrackEditor::FParticleTrackEditor(TSharedRef<ISequencer> InSequencer)
```

AST · строки 213–215

```
214 Инициализирует — : FMovieSceneTrackEditor( InSequencer )
215 Пустое тело функции.
```

<a id="sym-1064558"></a>

## FParticleTrackEditor::CreateTrackEditor

Source/Editor/MovieSceneTools/Private/TrackEditors/ParticleTrackEditor.cpp, строка 218 · function

```
TSharedRef<ISequencerTrackEditor> FParticleTrackEditor::CreateTrackEditor(TSharedRef<ISequencer> InSequencer)
```

AST · строки 218–221

```
220 Возвращает MakeShareable( new FParticleTrackEditor( InSequencer ) )
```

<a id="sym-1064559"></a>

## FParticleTrackEditor::SupportsType

Source/Editor/MovieSceneTools/Private/TrackEditors/ParticleTrackEditor.cpp, строка 224 · function

```
bool FParticleTrackEditor::SupportsType(TSubclassOf<UMovieSceneTrack> Type) const
```

AST · строки 224–227

```
226 Возвращает Type == UMovieSceneParticleTrack::StaticClass()
```

<a id="sym-1064560"></a>

## FParticleTrackEditor::MakeSectionInterface

Source/Editor/MovieSceneTools/Private/TrackEditors/ParticleTrackEditor.cpp, строка 230 · function

```
TSharedRef<ISequencerSection> FParticleTrackEditor::MakeSectionInterface(UMovieSceneSection & SectionObject,UMovieSceneTrack & Track,FGuid ObjectBinding)
```

AST · строки 230–236

```
232 Вызывает check( SupportsType( SectionObject.GetOuter()->GetClass() ) )
234 Объявляет — const TSharedPtr<ISequencer> OwningSequencer = GetSequencer();
235 Возвращает MakeShareable( new FParticleSection( SectionObject, OwningSequencer.ToSharedRef() ) )
```

<a id="sym-1064561"></a>

## FParticleTrackEditor::GetDisplayName

Source/Editor/MovieSceneTools/Private/TrackEditors/ParticleTrackEditor.cpp, строка 238 · function

```
FText FParticleTrackEditor::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "ParticleTrackEditor_DisplayName", "Particle". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 238–241

```
240 Возвращает LOCTEXT("ParticleTrackEditor_DisplayName", "Particle")
```

<a id="sym-1064562"></a>

## FParticleTrackEditor::BuildObjectBindingTrackMenu

Source/Editor/MovieSceneTools/Private/TrackEditors/ParticleTrackEditor.cpp, строка 243 · function

```
void FParticleTrackEditor::BuildObjectBindingTrackMenu(FMenuBuilder & MenuBuilder,const TArray<FGuid> & ObjectBindings,const UClass * ObjectClass)
```

AST · строки 243–256

```
245 Если (ObjectClass->IsChildOf(AEmitter::StaticClass()) || ObjectClass->IsChildOf(UFXSystemComponent::StaticClass()))
247   Объявляет — const TSharedPtr<ISequencer> ParentSequencer = GetSequencer();
249   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("AddParticleTrack", "FX System Toggle Track"), LOCTEXT("TriggerParticlesTooltip", "Adds a track for controlling FX system state."), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(this, &FParticleTrackEditor::AddParticleKey, ObjectBindings)) )
```

<a id="sym-1064563"></a>

## FParticleTrackEditor::AddParticleKey

Source/Editor/MovieSceneTools/Private/TrackEditors/ParticleTrackEditor.cpp, строка 259 · function

```
void FParticleTrackEditor::AddParticleKey(TArray<FGuid> ObjectGuids)
```

AST · строки 259–273

```
261 Объявляет — const FScopedTransaction Transaction(NSLOCTEXT("Sequencer", "AddParticleKey", "Add Particle Key"));
263 Объявляет — TSharedPtr<ISequencer> SequencerPtr = GetSequencer();
264 Перебор — for (FGuid ObjectGuid : ObjectGuids)
266   Объявляет — UObject* Object = SequencerPtr.IsValid() ? SequencerPtr->FindSpawnedObjectOrTemplate(ObjectGuid) : nullptr;
268   Если (Object)
270     Вызывает AnimatablePropertyChanged(FOnKeyProperty::CreateRaw(this, &FParticleTrackEditor::AddKeyInternal, Object))
```

<a id="sym-1064564"></a>

## FParticleTrackEditor::AddKeyInternal

Source/Editor/MovieSceneTools/Private/TrackEditors/ParticleTrackEditor.cpp, строка 276 · function

```
FKeyPropertyResult FParticleTrackEditor::AddKeyInternal(FFrameNumber KeyTime,UObject * Object)
```

AST · строки 276–300

```
278 Объявляет — FKeyPropertyResult KeyPropertyResult;
280 Объявляет — FFindOrCreateHandleResult HandleResult = FindOrCreateHandleToObject( Object );
281 Объявляет — FGuid ObjectHandle = HandleResult.Handle;
282 Обновляет KeyPropertyResult.bHandleCreated операцией |= с HandleResult.bWasCreated
284 Если (ObjectHandle.IsValid())
286   Объявляет — FFindOrCreateTrackResult TrackResult = FindOrCreateTrackForObject(ObjectHandle, UMovieSceneParticleTrack::StaticClass());
287   Объявляет — UMovieSceneTrack* Track = TrackResult.Track;
288   Обновляет KeyPropertyResult.bTrackCreated операцией |= с TrackResult.bWasCreated
290   Если (KeyPropertyResult.bTrackCreated && ensure(Track))
292     Объявляет — UMovieSceneParticleTrack* ParticleTrack = Cast<UMovieSceneParticleTrack>(Track);
293     Вызывает ParticleTrack->AddNewSection(KeyTime)
294     Вызывает ParticleTrack->SetDisplayName(LOCTEXT("TrackName", "FX System"))
295     Записывает в KeyPropertyResult.bTrackModified значение true
299 Возвращает KeyPropertyResult
```

<a id="sym-1064565"></a>

## FParticleTrackEditor::FParticleTrackEditor

Source/Editor/MovieSceneTools/Private/TrackEditors/ParticleTrackEditor.h, строка 31 · prototype

```
FParticleTrackEditor::FParticleTrackEditor(TSharedRef<ISequencer> InSequencer)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064557)

Комментарий исходника

```
Constructor.

@param InSequencer The sequencer instance to be used by this tool.
```

<a id="sym-1064566"></a>

## FParticleTrackEditor::~FParticleTrackEditor

Source/Editor/MovieSceneTools/Private/TrackEditors/ParticleTrackEditor.h, строка 34 · prototype

```
FParticleTrackEditor::~FParticleTrackEditor()
```

Явное объявление · строки 34–34

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1064567"></a>

## FParticleTrackEditor::CreateTrackEditor

Source/Editor/MovieSceneTools/Private/TrackEditors/ParticleTrackEditor.h, строка 42 · prototype

```
TSharedRef<ISequencerTrackEditor> FParticleTrackEditor::CreateTrackEditor(TSharedRef<ISequencer> OwningSequencer)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064558)

Комментарий исходника

```
Creates an instance of this class.  Called by a sequencer.

@param OwningSequencer The sequencer instance to be used by this tool.
@return The new instance of this class.
```

<a id="sym-1064568"></a>

## FParticleTrackEditor::AddParticleKey

Source/Editor/MovieSceneTools/Private/TrackEditors/ParticleTrackEditor.h, строка 46 · prototype

```
void FParticleTrackEditor::AddParticleKey(const FGuid ObjectGuid,bool bTrigger)
```

Реализация для этой записи пока не установлена.

<a id="sym-1064569"></a>

## FParticleTrackEditor::GetDisplayName

Source/Editor/MovieSceneTools/Private/TrackEditors/ParticleTrackEditor.h, строка 52 · prototype

```
FText FParticleTrackEditor::GetDisplayName() const
```

[Разбор связанной реализации](symbols-1065.md#sym-1064561)

<a id="sym-1064570"></a>

## FParticleTrackEditor::BuildObjectBindingTrackMenu

Source/Editor/MovieSceneTools/Private/TrackEditors/ParticleTrackEditor.h, строка 53 · prototype

```
void FParticleTrackEditor::BuildObjectBindingTrackMenu(FMenuBuilder & MenuBuilder,const TArray<FGuid> & ObjectBindings,const UClass * ObjectClass)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064562)

<a id="sym-1064571"></a>

## FParticleTrackEditor::MakeSectionInterface

Source/Editor/MovieSceneTools/Private/TrackEditors/ParticleTrackEditor.h, строка 54 · prototype

```
TSharedRef<ISequencerSection> FParticleTrackEditor::MakeSectionInterface(UMovieSceneSection & SectionObject,UMovieSceneTrack & Track,FGuid ObjectBinding)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064560)

<a id="sym-1064572"></a>

## FParticleTrackEditor::SupportsType

Source/Editor/MovieSceneTools/Private/TrackEditors/ParticleTrackEditor.h, строка 55 · prototype

```
bool FParticleTrackEditor::SupportsType(TSubclassOf<UMovieSceneTrack> Type) const
```

[Разбор связанной реализации](symbols-1065.md#sym-1064559)

<a id="sym-1064573"></a>

## FParticleTrackEditor::AddParticleKey

Source/Editor/MovieSceneTools/Private/TrackEditors/ParticleTrackEditor.h, строка 57 · prototype

```
void FParticleTrackEditor::AddParticleKey(TArray<FGuid> ObjectGuids)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064563)

<a id="sym-1064574"></a>

## FParticleTrackEditor::AddKeyInternal

Source/Editor/MovieSceneTools/Private/TrackEditors/ParticleTrackEditor.h, строка 61 · prototype

```
FKeyPropertyResult FParticleTrackEditor::AddKeyInternal(FFrameNumber KeyTime,UObject * Object)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064564)

Комментарий исходника

```
Delegate for AnimatablePropertyChanged in AddKey.
```

<a id="sym-1064575"></a>

## FParticleSection::FParticleSection

Source/Editor/MovieSceneTools/Private/TrackEditors/ParticleTrackEditor.h, строка 74 · prototype

```
FParticleSection::FParticleSection(UMovieSceneSection & InSection,TSharedRef<ISequencer> InOwningSequencer)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064552)

<a id="sym-1064576"></a>

## FParticleSection::~FParticleSection

Source/Editor/MovieSceneTools/Private/TrackEditors/ParticleTrackEditor.h, строка 75 · prototype

```
FParticleSection::~FParticleSection()
```

[Разбор связанной реализации](symbols-1065.md#sym-1064553)

<a id="sym-1064577"></a>

## FParticleSection::GetSectionObject

Source/Editor/MovieSceneTools/Private/TrackEditors/ParticleTrackEditor.h, строка 80 · prototype

```
UMovieSceneSection * FParticleSection::GetSectionObject()
```

[Разбор связанной реализации](symbols-1065.md#sym-1064554)

Комментарий исходника

```
ISequencerSection interface
```

<a id="sym-1064578"></a>

## FParticleSection::GetSectionHeight

Source/Editor/MovieSceneTools/Private/TrackEditors/ParticleTrackEditor.h, строка 81 · prototype

```
float FParticleSection::GetSectionHeight(const UE::Sequencer::FViewDensityInfo & ViewDensity) const
```

[Разбор связанной реализации](symbols-1065.md#sym-1064555)

<a id="sym-1064579"></a>

## FParticleSection::OnPaintSection

Source/Editor/MovieSceneTools/Private/TrackEditors/ParticleTrackEditor.h, строка 82 · prototype

```
int32 FParticleSection::OnPaintSection(FSequencerSectionPainter & InPainter) const
```

[Разбор связанной реализации](symbols-1065.md#sym-1064556)

<a id="sym-1064580"></a>

## FParticleSection::SectionIsResizable

Source/Editor/MovieSceneTools/Private/TrackEditors/ParticleTrackEditor.h, строка 83 · function

```
bool FParticleSection::SectionIsResizable() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 83–83

```
83 Возвращает false
```

<a id="sym-1064581"></a>

## F3DPathSection::F3DPathSection

Source/Editor/MovieSceneTools/Private/TrackEditors/PathTrackEditor.cpp, строка 27 · function

```
F3DPathSection::F3DPathSection(UMovieSceneSection & InSection,F3DPathTrackEditor * InPathTrackEditor)
```

AST · строки 27–30

```
28 Инициализирует — : Section( InSection ) , PathTrackEditor(InPathTrackEditor)
30 Пустое тело функции.
```

<a id="sym-1064582"></a>

## F3DPathSection::GetSectionObject

Source/Editor/MovieSceneTools/Private/TrackEditors/PathTrackEditor.cpp, строка 33 · function

```
UMovieSceneSection * F3DPathSection::GetSectionObject()
```

Применяет унарный оператор & к Section и возвращает результат.

AST · строки 33–36

```
35 Возвращает &Section
```

<a id="sym-1064583"></a>

## F3DPathSection::GetSectionTitle

Source/Editor/MovieSceneTools/Private/TrackEditors/PathTrackEditor.cpp, строка 38 · function

```
FText F3DPathSection::GetSectionTitle() const
```

AST · строки 38–58

```
40 Объявляет — UMovieScene3DPathSection* PathSection = Cast<UMovieScene3DPathSection>(&Section);
41 Если (PathSection)
43   Объявляет — TSharedPtr<ISequencer> Sequencer = PathTrackEditor->GetSequencer();
44   Если (Sequencer.IsValid())
46     Объявляет — TArrayView<TWeakObjectPtr<UObject>> RuntimeObjects = PathSection->GetConstraintBindingID().ResolveBoundObjects(Sequencer->GetFocusedTemplateID(), *Sequencer);
47     Если (RuntimeObjects.Num() == 1 && RuntimeObjects[0].IsValid())
49       Если (AActor* Actor = Cast<AActor>(RuntimeObjects[0].Get()))
51         Возвращает FText::FromString(Actor->GetActorLabel())
57 Возвращает FText::GetEmpty()
```

<a id="sym-1064584"></a>

## F3DPathSection::OnPaintSection

Source/Editor/MovieSceneTools/Private/TrackEditors/PathTrackEditor.cpp, строка 60 · function

```
int32 F3DPathSection::OnPaintSection(FSequencerSectionPainter & InPainter) const
```

Возвращает результат InPainter.PaintSectionBackground без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 60–63

```
62 Возвращает InPainter.PaintSectionBackground()
```

<a id="sym-1064585"></a>

## F3DPathSection::BuildSectionContextMenu

Source/Editor/MovieSceneTools/Private/TrackEditors/PathTrackEditor.cpp, строка 65 · function

```
void F3DPathSection::BuildSectionContextMenu(FMenuBuilder & MenuBuilder,const FGuid & ObjectBinding)
```

AST · строки 65–73

```
67 Объявляет — TArray<FGuid> ObjectBindings;
68 Вызывает ObjectBindings.Add(ObjectBinding)
70 Вызывает MenuBuilder.AddSubMenu( LOCTEXT("SetPath", "Path"), LOCTEXT("SetPathTooltip", "Set path"), FNewMenuDelegate::CreateRaw(PathTrackEditor, &FActorPickerTrackEditor::ShowActorSubMenu, ObjectBindings, &Section))
```

<a id="sym-1064586"></a>

## F3DPathTrackEditor::F3DPathTrackEditor

Source/Editor/MovieSceneTools/Private/TrackEditors/PathTrackEditor.cpp, строка 85 · function

```
F3DPathTrackEditor::F3DPathTrackEditor(TSharedRef<ISequencer> InSequencer)
```

AST · строки 85–88

```
86 Инициализирует — : FActorPickerTrackEditor( InSequencer )
87 Пустое тело функции.
```

<a id="sym-1064587"></a>

## F3DPathTrackEditor::CreateTrackEditor

Source/Editor/MovieSceneTools/Private/TrackEditors/PathTrackEditor.cpp, строка 91 · function

```
TSharedRef<ISequencerTrackEditor> F3DPathTrackEditor::CreateTrackEditor(TSharedRef<ISequencer> InSequencer)
```

AST · строки 91–94

```
93 Возвращает MakeShareable( new F3DPathTrackEditor( InSequencer ) )
```

<a id="sym-1064588"></a>

## F3DPathTrackEditor::SupportsType

Source/Editor/MovieSceneTools/Private/TrackEditors/PathTrackEditor.cpp, строка 97 · function

```
bool F3DPathTrackEditor::SupportsType(TSubclassOf<UMovieSceneTrack> Type) const
```

AST · строки 97–101

```
100 Возвращает Type == UMovieScene3DPathTrack::StaticClass()
```

<a id="sym-1064589"></a>

## F3DPathTrackEditor::SupportsSequence

Source/Editor/MovieSceneTools/Private/TrackEditors/PathTrackEditor.cpp, строка 103 · function

```
bool F3DPathTrackEditor::SupportsSequence(UMovieSceneSequence * InSequence) const
```

AST · строки 103–107

```
105 Объявляет — ETrackSupport TrackSupported = InSequence ? InSequence->IsTrackSupported(UMovieScene3DPathTrack::StaticClass()) : ETrackSupport::NotSupported;
106 Возвращает TrackSupported == ETrackSupport::Supported
```

<a id="sym-1064590"></a>

## F3DPathTrackEditor::MakeSectionInterface

Source/Editor/MovieSceneTools/Private/TrackEditors/PathTrackEditor.cpp, строка 109 · function

```
TSharedRef<ISequencerSection> F3DPathTrackEditor::MakeSectionInterface(UMovieSceneSection & SectionObject,UMovieSceneTrack & Track,FGuid ObjectBinding)
```

AST · строки 109–114

```
111 Вызывает check( SupportsType( SectionObject.GetOuter()->GetClass() ) )
113 Возвращает MakeShareable( new F3DPathSection( SectionObject, this ) )
```

<a id="sym-1064591"></a>

## F3DPathTrackEditor::BuildObjectBindingTrackMenu

Source/Editor/MovieSceneTools/Private/TrackEditors/PathTrackEditor.cpp, строка 117 · function

```
void F3DPathTrackEditor::BuildObjectBindingTrackMenu(FMenuBuilder & MenuBuilder,const TArray<FGuid> & ObjectBindings,const UClass * ObjectClass)
```

AST · строки 117–127

```
119 Если (ObjectClass != nullptr && (ObjectClass->IsChildOf(AActor::StaticClass()) || ObjectClass->IsChildOf(USceneComponent::StaticClass())))
121   Объявляет — UMovieSceneSection* DummySection = nullptr;
123   Вызывает MenuBuilder.AddSubMenu( LOCTEXT("AddPath", "Path"), LOCTEXT("AddPathTooltip", "Adds a path track."), FNewMenuDelegate::CreateRaw(this, &FActorPickerTrackEditor::ShowActorSubMenu, ObjectBindings, DummySection))
```

<a id="sym-1064592"></a>

## F3DPathTrackEditor::IsActorPickable

Source/Editor/MovieSceneTools/Private/TrackEditors/PathTrackEditor.cpp, строка 129 · function

```
bool F3DPathTrackEditor::IsActorPickable(const AActor * const ParentActor,FGuid ObjectBinding,UMovieSceneSection * InSection)
```

AST · строки 129–163

```
132 Если (GetSequencer()->FindObjectsInCurrentSequence(ObjectBinding).Contains(ParentActor))
134   Возвращает false
138 Объявляет — UMovieScene3DPathSection* PathSection = Cast<UMovieScene3DPathSection>(InSection);
139 Если (PathSection != nullptr)
141   Объявляет — TSharedPtr<ISequencer> SequencerPtr = GetSequencer();
142   Объявляет — TArrayView<TWeakObjectPtr<UObject>> RuntimeObjects = PathSection->GetConstraintBindingID().ResolveBoundObjects(SequencerPtr->GetFocusedTemplateID(), *SequencerPtr);
143   Если (RuntimeObjects.Contains(ParentActor))
145     Возвращает false
149 Если (ParentActor->IsListedInSceneOutliner() && !FActorEditorUtils::IsABuilderBrush(ParentActor) && !ParentActor->IsA( AWorldSettings::StaticClass() ) && IsValid(ParentActor))
154   Перебор — for (UActorComponent* Component : ParentActor->GetComponents())
156     Если (Cast<USplineComponent>(Component))
158       Возвращает true
162 Возвращает false
```

<a id="sym-1064593"></a>

## F3DPathTrackEditor::ActorSocketPicked

Source/Editor/MovieSceneTools/Private/TrackEditors/PathTrackEditor.cpp, строка 166 · function

```
void F3DPathTrackEditor::ActorSocketPicked(const FName SocketName,USceneComponent * Component,FActorPickerID ActorPickerID,TArray<FGuid> ObjectGuids,UMovieSceneSection * Section)
```

AST · строки 166–216

```
168 Если (Section != nullptr)
170   Объявляет — const FScopedTransaction Transaction(LOCTEXT("UndoSetPath", "Set Path"));
172   Объявляет — UMovieScene3DPathSection* PathSection = (UMovieScene3DPathSection*)(Section);
174   Объявляет — FMovieSceneObjectBindingID ConstraintBindingID;
176   Если (ActorPickerID.ExistingBindingID.IsValid())
178     Записывает в ConstraintBindingID значение ActorPickerID.ExistingBindingID
180   Иначе
180     Если (AActor* Actor = ActorPickerID.ActorPicked.Get())
182       Объявляет — TSharedPtr<ISequencer> SequencerPtr = GetSequencer();
184       Объявляет — TOptional<FMovieSceneSpawnableAnnotation> Spawnable = FMovieSceneSpawnableAnnotation::Find(Actor);
185       Если (Spawnable.IsSet())
188         Записывает в ConstraintBindingID значение UE::MovieScene::FRelativeObjectBindingID(SequencerPtr->GetFocusedTemplateID(), Spawnable->SequenceID, Spawnable->ObjectBindingID, *SequencerPtr)
190       Иначе
192         Объявляет — FGuid ParentActorId = FindOrCreateHandleToObject(Actor).Handle;
193         Записывает в ConstraintBindingID значение UE::MovieScene::FRelativeObjectBindingID(ParentActorId)
197   Если (ConstraintBindingID.IsValid())
199     Вызывает PathSection->SetConstraintBindingID(ConstraintBindingID)
202 Иначе
204   Объявляет — TArray<TWeakObjectPtr<>> OutObjects;
206   Перебор — for (FGuid ObjectGuid : ObjectGuids)
208     Перебор — for (TWeakObjectPtr<> Object : GetSequencer()->FindObjectsInCurrentSequence(ObjectGuid))
210       Вызывает OutObjects.Add(Object)
214   Вызывает AnimatablePropertyChanged( FOnKeyProperty::CreateRaw( this, &F3DPathTrackEditor::AddKeyInternal, OutObjects, ActorPickerID) )
```

<a id="sym-1064594"></a>

## F3DPathTrackEditor::AddKeyInternal

Source/Editor/MovieSceneTools/Private/TrackEditors/PathTrackEditor.cpp, строка 218 · function

```
FKeyPropertyResult F3DPathTrackEditor::AddKeyInternal(FFrameNumber KeyTime,const TArray<TWeakObjectPtr<UObject>> Objects,FActorPickerID ActorPickerID)
```

AST · строки 218–294

```
220 Объявляет — FKeyPropertyResult KeyPropertyResult;
222 Объявляет — FMovieSceneObjectBindingID ConstraintBindingID;
224 Если (ActorPickerID.ExistingBindingID.IsValid())
226   Записывает в ConstraintBindingID значение ActorPickerID.ExistingBindingID
228 Иначе
228   Если (AActor* Actor = ActorPickerID.ActorPicked.Get())
230     Объявляет — TSharedPtr<ISequencer> SequencerPtr = GetSequencer();
232     Объявляет — TOptional<FMovieSceneSpawnableAnnotation> Spawnable = FMovieSceneSpawnableAnnotation::Find(Actor);
233     Если (Spawnable.IsSet())
236       Записывает в ConstraintBindingID значение UE::MovieScene::FRelativeObjectBindingID(SequencerPtr->GetFocusedTemplateID(), Spawnable->SequenceID, Spawnable->ObjectBindingID, *SequencerPtr)
238     Иначе
240       Объявляет — FFindOrCreateHandleResult HandleResult = FindOrCreateHandleToObject(Actor);
241       Объявляет — FGuid ParentActorId = HandleResult.Handle;
242       Обновляет KeyPropertyResult.bHandleCreated операцией |= с HandleResult.bWasCreated
244       Записывает в ConstraintBindingID значение UE::MovieScene::FRelativeObjectBindingID(ParentActorId)
248 Если (!ConstraintBindingID.IsValid())
250   Возвращает KeyPropertyResult
253 Объявляет — UMovieScene* MovieScene = GetSequencer()->GetFocusedMovieSceneSequence()->GetMovieScene();
255 Цикл — for( int32 ObjectIndex = 0; ObjectIndex < Objects.Num(); ++ObjectIndex )
257   Объявляет — UObject* Object = Objects[ObjectIndex].Get();
259   Объявляет — FFindOrCreateHandleResult HandleResult = FindOrCreateHandleToObject( Object );
260   Объявляет — FGuid ObjectHandle = HandleResult.Handle;
261   Обновляет KeyPropertyResult.bHandleCreated операцией |= с HandleResult.bWasCreated
262   Если (ObjectHandle.IsValid())
264     Объявляет — FFindOrCreateTrackResult TrackResult = FindOrCreateTrackForObject(ObjectHandle, UMovieScene3DPathTrack::StaticClass());
265     Объявляет — UMovieSceneTrack* Track = TrackResult.Track;
266     Обновляет KeyPropertyResult.bTrackCreated операцией |= с TrackResult.bWasCreated
268     Если (ensure(Track))
271       Объявляет — FFrameNumber PathEndTime = MovieScene->GetPlaybackRange().GetUpperBoundValue();
273       Перебор — for (UMovieSceneSection* Section : Track->GetAllSections())
275         Объявляет — FFrameNumber StartTime = Section->HasStartFrame() ? Section->GetInclusiveStartFrame() : TNumericLimits<int32>::Lowest();
276         Если (KeyTime < StartTime)
278           Если (PathEndTime > StartTime)
280             Записывает в PathEndTime значение StartTime
285       Объявляет — int32 Duration = FMath::Max(0, (PathEndTime - KeyTime).Value);
286       Объявляет — UMovieSceneSection* NewSection = Cast<UMovieScene3DPathTrack>(Track)->AddConstraint( KeyTime, Duration, NAME_None, NAME_None, ConstraintBindingID );
287       Записывает в KeyPropertyResult.bTrackModified значение true
288       Вызывает KeyPropertyResult.SectionsCreated.Add(NewSection)
293 Возвращает KeyPropertyResult
```

<a id="sym-1064595"></a>

## F3DPathTrackEditor::F3DPathTrackEditor

Source/Editor/MovieSceneTools/Private/TrackEditors/PathTrackEditor.h, строка 31 · prototype

```
F3DPathTrackEditor::F3DPathTrackEditor(TSharedRef<ISequencer> InSequencer)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064586)

Комментарий исходника

```
Constructor

@param InSequencer The sequencer instance to be used by this tool
```

<a id="sym-1064596"></a>

## F3DPathTrackEditor::~F3DPathTrackEditor

Source/Editor/MovieSceneTools/Private/TrackEditors/PathTrackEditor.h, строка 34 · prototype

```
F3DPathTrackEditor::~F3DPathTrackEditor()
```

Явное объявление · строки 34–34

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1064597"></a>

## F3DPathTrackEditor::CreateTrackEditor

Source/Editor/MovieSceneTools/Private/TrackEditors/PathTrackEditor.h, строка 42 · prototype

```
TSharedRef<ISequencerTrackEditor> F3DPathTrackEditor::CreateTrackEditor(TSharedRef<ISequencer> OwningSequencer)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064587)

Комментарий исходника

```
Creates an instance of this class.  Called by a sequencer 

@param OwningSequencer The sequencer instance to be used by this tool
@return The new instance of this class
```

<a id="sym-1064598"></a>

## F3DPathTrackEditor::BuildObjectBindingTrackMenu

Source/Editor/MovieSceneTools/Private/TrackEditors/PathTrackEditor.h, строка 48 · prototype

```
void F3DPathTrackEditor::BuildObjectBindingTrackMenu(FMenuBuilder & MenuBuilder,const TArray<FGuid> & ObjectBindings,const UClass * ObjectClass)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064591)

<a id="sym-1064599"></a>

## F3DPathTrackEditor::MakeSectionInterface

Source/Editor/MovieSceneTools/Private/TrackEditors/PathTrackEditor.h, строка 49 · prototype

```
TSharedRef<ISequencerSection> F3DPathTrackEditor::MakeSectionInterface(UMovieSceneSection & SectionObject,UMovieSceneTrack & Track,FGuid ObjectBinding)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064590)

<a id="sym-1064600"></a>

## F3DPathTrackEditor::SupportsType

Source/Editor/MovieSceneTools/Private/TrackEditors/PathTrackEditor.h, строка 50 · prototype

```
bool F3DPathTrackEditor::SupportsType(TSubclassOf<UMovieSceneTrack> Type) const
```

[Разбор связанной реализации](symbols-1065.md#sym-1064588)

<a id="sym-1064601"></a>

## F3DPathTrackEditor::SupportsSequence

Source/Editor/MovieSceneTools/Private/TrackEditors/PathTrackEditor.h, строка 51 · prototype

```
bool F3DPathTrackEditor::SupportsSequence(UMovieSceneSequence * InSequence) const
```

[Разбор связанной реализации](symbols-1065.md#sym-1064589)

<a id="sym-1064602"></a>

## F3DPathTrackEditor::IsActorPickable

Source/Editor/MovieSceneTools/Private/TrackEditors/PathTrackEditor.h, строка 54 · prototype

```
bool F3DPathTrackEditor::IsActorPickable(const AActor * const ParentActor,FGuid ObjectBinding,UMovieSceneSection * InSection)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064592)

Комментарий исходника

```
FTrackEditorActorPicker
```

<a id="sym-1064603"></a>

## F3DPathTrackEditor::ActorSocketPicked

Source/Editor/MovieSceneTools/Private/TrackEditors/PathTrackEditor.h, строка 55 · prototype

```
void F3DPathTrackEditor::ActorSocketPicked(const FName SocketName,USceneComponent * Component,FActorPickerID ActorPickerID,TArray<FGuid> ObjectBindings,UMovieSceneSection * Section)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064593)

<a id="sym-1064604"></a>

## F3DPathTrackEditor::AddKeyInternal

Source/Editor/MovieSceneTools/Private/TrackEditors/PathTrackEditor.h, строка 60 · prototype

```
FKeyPropertyResult F3DPathTrackEditor::AddKeyInternal(FFrameNumber KeyTime,const TArray<TWeakObjectPtr<UObject>> Objects,FActorPickerID ActorPickerID)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064594)

Комментарий исходника

```
Delegate for AnimatablePropertyChanged in AddKey
```

<a id="sym-1064605"></a>

## FPrimitiveMaterialTrackEditor::FPrimitiveMaterialTrackEditor

Source/Editor/MovieSceneTools/Private/TrackEditors/PrimitiveMaterialTrackEditor.cpp, строка 18 · function

```
FPrimitiveMaterialTrackEditor::FPrimitiveMaterialTrackEditor(TSharedRef<ISequencer> InSequencer)
```

AST · строки 18–20

```
19 Инициализирует — : FKeyframeTrackEditor(InSequencer)
20 Пустое тело функции.
```

<a id="sym-1064606"></a>

## FPrimitiveMaterialTrackEditor::CreateTrackEditor

Source/Editor/MovieSceneTools/Private/TrackEditors/PrimitiveMaterialTrackEditor.cpp, строка 22 · function

```
TSharedRef<ISequencerTrackEditor> FPrimitiveMaterialTrackEditor::CreateTrackEditor(TSharedRef<ISequencer> OwningSequencer)
```

AST · строки 22–25

```
24 Возвращает MakeShared<FPrimitiveMaterialTrackEditor>(OwningSequencer)
```

<a id="sym-1064607"></a>

## FPrimitiveMaterialTrackEditor::GetDisplayName

Source/Editor/MovieSceneTools/Private/TrackEditors/PrimitiveMaterialTrackEditor.cpp, строка 27 · function

```
FText FPrimitiveMaterialTrackEditor::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "PrimitiveMaterialTrackEditor_DisplayName", "Primitive Material". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–30

```
29 Возвращает LOCTEXT("PrimitiveMaterialTrackEditor_DisplayName", "Primitive Material")
```

<a id="sym-1064608"></a>

## FPrimitiveMaterialTrackEditor::ExtendObjectBindingTrackMenu

Source/Editor/MovieSceneTools/Private/TrackEditors/PrimitiveMaterialTrackEditor.cpp, строка 32 · function

```
void FPrimitiveMaterialTrackEditor::ExtendObjectBindingTrackMenu(TSharedRef<FExtender> Extender,const TArray<FGuid> & ObjectBindings,const UClass * ObjectClass)
```

AST · строки 32–38

```
34 Если (ObjectClass->IsChildOf(UPrimitiveComponent::StaticClass()))
36   Вызывает Extender->AddMenuExtension(SequencerMenuExtensionPoints::AddTrackMenu_PropertiesSection, EExtensionHook::Before, nullptr, FMenuExtensionDelegate::CreateSP(this, &FPrimitiveMaterialTrackEditor::ConstructObjectBindingTrackMenu, ObjectBindings))
```

<a id="sym-1064609"></a>

## FPrimitiveMaterialTrackEditor::ConstructObjectBindingTrackMenu

Source/Editor/MovieSceneTools/Private/TrackEditors/PrimitiveMaterialTrackEditor.cpp, строка 40 · function

```
void FPrimitiveMaterialTrackEditor::ConstructObjectBindingTrackMenu(FMenuBuilder & MenuBuilder,TArray<FGuid> ObjectBindings)
```

AST · строки 40–164

```
42 Объявляет — auto GetMaterialInfoForTrack = [](UMovieSceneTrack* InTrack) { UMovieScenePrimitiveMaterialTrack* MaterialTrack = Cast<UMovieScenePrimitiveMaterialTrack>(InTrack); return MaterialTrack ? MaterialTrack->GetMaterialInfo() : FComponentMaterialInfo(); };
48 Объявляет — UObject* Object = GetSequencer()->FindSpawnedObjectOrTemplate(ObjectBindings[0]);
49 Если (!Object)
51   Завершает вызов без значения
54 Объявляет — USceneComponent* SceneComponent = Cast<USceneComponent>(Object);
55 Если (!SceneComponent)
57   Завершает вызов без значения
60 Объявляет — const UMovieScene* MovieScene = GetFocusedMovieScene();
61 Объявляет — const FMovieSceneBinding* Binding = MovieScene->FindBinding(ObjectBindings[0]);
63 Если (UPrimitiveComponent* PrimitiveComponent = Cast<UPrimitiveComponent>(SceneComponent))
65   Объявляет — int32 NumMaterials = PrimitiveComponent->GetNumMaterials();
66   Объявляет — TArray<FName> MaterialSlotNames = PrimitiveComponent->GetMaterialSlotNames();
67   Объявляет — UMeshComponent* MeshComponent = Cast<UMeshComponent>(SceneComponent);
68   Если (NumMaterials > 0 || MeshComponent)
70     Вызывает MenuBuilder.BeginSection(NAME_None, LOCTEXT("MaterialSwitcherTitle", "Material Switchers"))
72     Цикл — for (int32 MaterialIndex = 0; MaterialIndex < NumMaterials; MaterialIndex++)
74       Объявляет — FName MaterialSlotName = MaterialSlotNames.IsValidIndex(MaterialIndex) ? MaterialSlotNames[MaterialIndex] : FName();
75       Объявляет — FComponentMaterialInfo MaterialInfo{ MaterialSlotName, MaterialIndex, EComponentMaterialType::IndexedMaterial };
77       Объявляет — const bool bAlreadyExists = Algo::FindBy(Binding->GetTracks(), MaterialInfo, GetMaterialInfoForTrack) != nullptr;
78       Если (bAlreadyExists)
80         Переходит к следующей итерации — continue;
82       Объявляет — FUIAction AddMaterialSwitcherAction(FExecuteAction::CreateSP(this, &FPrimitiveMaterialTrackEditor::CreateTrackForElement, ObjectBindings, MaterialInfo));
83       Объявляет — FText MaterialSwitcherLabel = !MaterialSlotName.IsNone() ? FText::Format(LOCTEXT("MaterialSlot_Format", "Material Slot {0} Switcher"), FText::FromName(MaterialSlotName)) : FText::Format(LOCTEXT("MaterialID_Format", "Material Element {0} Switcher"), FText::AsNumber(MaterialIndex));
86       Объявляет — FText MaterialSwitcherTooltip = !MaterialSlotName.IsNone() ? FText::Format(LOCTEXT("MaterialSlotTooltip_Format", "Add material switcher for slot {0}, index {1}"), FText::FromName(MaterialSlotName), FText::AsNumber(MaterialIndex)) : FText::Format(LOCTEXT("MaterialIDTooltip_Format", "Add material switcher for element {0}"), FText::AsNumber(MaterialIndex));
89       Вызывает MenuBuilder.AddMenuEntry(MaterialSwitcherLabel, MaterialSwitcherTooltip, FSlateIcon(), AddMaterialSwitcherAction)
91     Если (MeshComponent)
93       Объявляет — FComponentMaterialInfo MaterialInfo{ FName(), 0, EComponentMaterialType::OverlayMaterial };
94       Объявляет — const bool bAlreadyExists = Algo::FindBy(Binding->GetTracks(), MaterialInfo, GetMaterialInfoForTrack) != nullptr;
95       Если (!bAlreadyExists)
97         Объявляет — FUIAction AddMaterialSwitcherAction(FExecuteAction::CreateSP(this, &FPrimitiveMaterialTrackEditor::CreateTrackForElement, ObjectBindings, MaterialInfo));
98         Объявляет — FText OverlayMaterialSwitcherLabel = LOCTEXT("OverlayMaterialSwitcher_Format", "Overlay Material Switcher");
99         Объявляет — FText OverlayMaterialSwitcherTooltip = LOCTEXT("OverlayMaterialSwitcherTooltip_Format", "Add overlay material switcher");
100         Вызывает MenuBuilder.AddMenuEntry(OverlayMaterialSwitcherLabel, OverlayMaterialSwitcherTooltip, FSlateIcon(), AddMaterialSwitcherAction)
103       Объявляет — const TArray<TObjectPtr<UMaterialInterface>>& SlotOverlayMaterials = MeshComponent->GetComponentMaterialSlotsOverlayMaterial();
104       Цикл — for (int32 SlotIndex = 0; SlotIndex < SlotOverlayMaterials.Num(); ++SlotIndex)
106         Объявляет — UMaterialInterface* SlotOverlayMaterial = SlotOverlayMaterials[SlotIndex];
107         Если (!SlotOverlayMaterial)
109           Переходит к следующей итерации — continue;
111         Объявляет — FName SlotName = MaterialSlotNames.IsValidIndex(SlotIndex) ? MaterialSlotNames[SlotIndex] : FName();
112         Объявляет — FComponentMaterialInfo SlotMaterialInfo{ SlotName, SlotIndex, EComponentMaterialType::SlotOverlayMaterial };
113         Объявляет — const bool bSlotAlreadyExists = Algo::FindBy(Binding->GetTracks(), SlotMaterialInfo, GetMaterialInfoForTrack) != nullptr;
114         Если (bSlotAlreadyExists)
116           Переходит к следующей итерации — continue;
118         Объявляет — FUIAction AddSlotOverlaySwitcherAction(FExecuteAction::CreateSP(this, &FPrimitiveMaterialTrackEditor::CreateTrackForElement, ObjectBindings, SlotMaterialInfo));
119         Объявляет — FText SlotOverlaySwitcherLabel = !SlotName.IsNone() ? FText::Format(LOCTEXT("SlotOverlayMaterialSwitcher_Format", "Overlay Slot {0} Switcher"), FText::FromName(SlotName)) : FText::Format(LOCTEXT("IndexedSlotOverlayMaterialSwitcher_Format", "Overlay Element {0} Switcher"), FText::AsNumber(SlotIndex));
122         Объявляет — FText SlotOverlaySwitcherTooltip = !SlotName.IsNone() ? FText::Format(LOCTEXT("SlotOverlayMaterialSwitcherTooltip_Format", "Add per-slot overlay material switcher for slot {0}, index {1}"), FText::FromName(SlotName), FText::AsNumber(SlotIndex)) : FText::Format(LOCTEXT("IndexedSlotOverlayMaterialSwitcherTooltip_Format", "Add per-slot overlay material switcher for element {0}"), FText::AsNumber(SlotIndex));
125         Вызывает MenuBuilder.AddMenuEntry(SlotOverlaySwitcherLabel, SlotOverlaySwitcherTooltip, FSlateIcon(), AddSlotOverlaySwitcherAction)
129     Вызывает MenuBuilder.EndSection()
132 Иначе
132   Если (UDecalComponent* DecalComponent = Cast<UDecalComponent>(SceneComponent))
134     Вызывает MenuBuilder.BeginSection("Materials", LOCTEXT("MaterialSection", "Material Parameters"))
136     Объявляет — FComponentMaterialInfo MaterialInfo{ FName(), 0, EComponentMaterialType::DecalMaterial };
137     Объявляет — const bool bAlreadyExists = Algo::FindBy(Binding->GetTracks(), MaterialInfo, GetMaterialInfoForTrack) != nullptr;
138     Если (!bAlreadyExists)
140       Объявляет — FUIAction AddMaterialSwitcherAction(FExecuteAction::CreateSP(this, &FPrimitiveMaterialTrackEditor::CreateTrackForElement, ObjectBindings, MaterialInfo));
141       Объявляет — FText DecalMaterialSwitcherLabel = LOCTEXT("DecalMaterialSwitcher_Format", "Decal Material Switcher");
142       Объявляет — FText DecalMaterialSwitcherTooltip = LOCTEXT("DecalMaterialSwitcherTooltip_Format", "Add decal material switcher");
143       Вызывает MenuBuilder.AddMenuEntry(DecalMaterialSwitcherLabel, DecalMaterialSwitcherTooltip, FSlateIcon(), AddMaterialSwitcherAction)
146     Вызывает MenuBuilder.EndSection()
148   Иначе
148     Если (UVolumetricCloudComponent* CloudComponent = Cast<UVolumetricCloudComponent>(SceneComponent))
150       Вызывает MenuBuilder.BeginSection("Materials", LOCTEXT("MaterialSection", "Material Parameters"))
152       Объявляет — FComponentMaterialInfo MaterialInfo{ FName(), 0, EComponentMaterialType::VolumetricCloudMaterial };
153       Объявляет — const bool bAlreadyExists = Algo::FindBy(Binding->GetTracks(), MaterialInfo, GetMaterialInfoForTrack) != nullptr;
154       Если (!bAlreadyExists)
156         Объявляет — FUIAction AddMaterialSwitcherAction(FExecuteAction::CreateSP(this, &FPrimitiveMaterialTrackEditor::CreateTrackForElement, ObjectBindings, MaterialInfo));
157         Объявляет — FText CloudMaterialSwitcherLabel = LOCTEXT("CloudMaterialSwitcher_Format", "Volumetric Cloud Material Switcher");
158         Объявляет — FText CloudMaterialSwitcherTooltip = LOCTEXT("CloudMaterialSwitcherTooltip_Format", "Add volumetric cloud material switcher");
159         Вызывает MenuBuilder.AddMenuEntry(CloudMaterialSwitcherLabel, CloudMaterialSwitcherTooltip, FSlateIcon(), AddMaterialSwitcherAction)
162       Вызывает MenuBuilder.EndSection()
```

<a id="sym-1064610"></a>

## FPrimitiveMaterialTrackEditor::ConstructObjectBindingTrackMenu::__anonfb83b6860102

Source/Editor/MovieSceneTools/Private/TrackEditors/PrimitiveMaterialTrackEditor.cpp, строка 43 · function

```
FPrimitiveMaterialTrackEditor::ConstructObjectBindingTrackMenu::__anonfb83b6860102(UMovieSceneTrack* InTrack)
```

Лямбда AST · строки 43–46

```
42 Захват лямбды — []
44 Объявляет — UMovieScenePrimitiveMaterialTrack* MaterialTrack = Cast<UMovieScenePrimitiveMaterialTrack>(InTrack);
45 Возвращает MaterialTrack ? MaterialTrack->GetMaterialInfo() : FComponentMaterialInfo()
```

<a id="sym-1064611"></a>

## FPrimitiveMaterialTrackEditor::CreateTrackForElement

Source/Editor/MovieSceneTools/Private/TrackEditors/PrimitiveMaterialTrackEditor.cpp, строка 166 · function

```
void FPrimitiveMaterialTrackEditor::CreateTrackForElement(TArray<FGuid> ObjectBindingIDs,FComponentMaterialInfo MaterialInfo)
```

AST · строки 166–215

```
168 Объявляет — UMovieScene* MovieScene = GetFocusedMovieScene();
170 Объявляет — FScopedTransaction Transaction(LOCTEXT("CreateTrack", "Create Material Track"));
171 Вызывает MovieScene->Modify()
173 Перебор — for (FGuid ObjectBindingID : ObjectBindingIDs)
175   Объявляет — UMovieScenePrimitiveMaterialTrack* NewTrack = MovieScene->AddTrack<UMovieScenePrimitiveMaterialTrack>(ObjectBindingID);
176   Вызывает NewTrack->SetMaterialInfo(MaterialInfo)
178   Объявляет — FText TrackDisplayName;
179   Выбор ветви — switch (MaterialInfo.MaterialType)
181     Ветка EComponentMaterialType::Empty
182       Выходит из ближайшего цикла или switch — break;
183     Ветка EComponentMaterialType::IndexedMaterial
184       Записывает в TrackDisplayName значение !MaterialInfo.MaterialSlotName.IsNone() ? FText::Format(LOCTEXT("SlotMaterialSwitcherTrackName", "Material Slot: {0}"), FText::FromName(MaterialInfo.MaterialSlotName)) : FText::Format(LOCTEXT("IndexedMaterialSwitcherTrackName", "Material Element {0}"), FText::AsNumber(MaterialInfo.MaterialSlotIndex))
187       Выходит из ближайшего цикла или switch — break;
188     Ветка EComponentMaterialType::OverlayMaterial
189       Записывает в TrackDisplayName значение LOCTEXT("OverlayMaterialSwitcherTrackName", "Overlay Material")
190       Выходит из ближайшего цикла или switch — break;
191     Ветка EComponentMaterialType::DecalMaterial
192       Записывает в TrackDisplayName значение LOCTEXT("DecalMaterialSwitcherTrackName", "Decal Material")
193       Выходит из ближайшего цикла или switch — break;
194     Ветка EComponentMaterialType::VolumetricCloudMaterial
195       Записывает в TrackDisplayName значение LOCTEXT("CloudMaterialSwitcherTrackName", "Volumetric Cloud Material")
196       Выходит из ближайшего цикла или switch — break;
197     Ветка EComponentMaterialType::SlotOverlayMaterial
198       Записывает в TrackDisplayName значение !MaterialInfo.MaterialSlotName.IsNone() ? FText::Format(LOCTEXT("SlotOverlayMaterialSwitcherTrackName", "Overlay Slot: {0}"), FText::FromName(MaterialInfo.MaterialSlotName)) : FText::Format(LOCTEXT("IndexedSlotOverlayMaterialSwitcherTrackName", "Overlay Element {0}"), FText::AsNumber(MaterialInfo.MaterialSlotIndex))
201       Выходит из ближайшего цикла или switch — break;
202     Ветка default
203       Выходит из ближайшего цикла или switch — break;
206   Если (!TrackDisplayName.IsEmpty())
208     Вызывает NewTrack->SetDisplayName(TrackDisplayName)
211   Вызывает NewTrack->AddSection(*NewTrack->CreateNewSection())
214 Вызывает GetSequencer()->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::MovieSceneStructureItemAdded)
```

<a id="sym-1064612"></a>

## FPrimitiveMaterialTrackEditor::BuildTrackContextMenu

Source/Editor/MovieSceneTools/Private/TrackEditors/PrimitiveMaterialTrackEditor.cpp, строка 217 · function

```
void FPrimitiveMaterialTrackEditor::BuildTrackContextMenu(FMenuBuilder & MenuBuilder,UMovieSceneTrack * Track)
```

AST · строки 217–302

```
219 Если (UMovieScenePrimitiveMaterialTrack* MaterialTrack = Cast<UMovieScenePrimitiveMaterialTrack>(Track))
221   Объявляет — FGuid ObjectBinding = MaterialTrack->FindObjectBindingGuid();
222   Объявляет — UObject* BoundObject = GetSequencer()->FindSpawnedObjectOrTemplate(ObjectBinding);
223   Объявляет — const FComponentMaterialInfo& MaterialInfo = MaterialTrack->GetMaterialInfo();
224   Если (MaterialInfo.MaterialType == EComponentMaterialType::Empty || MaterialInfo.MaterialType == EComponentMaterialType::IndexedMaterial)
226     Если (UPrimitiveComponent* Component = Cast<UPrimitiveComponent>(BoundObject))
228       Объявляет — int32 FoundMaterialIndex = INDEX_NONE;
229       Объявляет — FName FoundSlotName;
230       Объявляет — UMaterialInterface* Material = nullptr;
231       Объявляет — FText AutoRebindTooltip;
232       Объявляет — bool bNeedsRebindFix = false;
234       Если (!MaterialInfo.MaterialSlotName.IsNone())
236         Записывает в Material значение Component->GetMaterialByName(MaterialInfo.MaterialSlotName)
237         Если (Material)
239           Записывает в FoundSlotName значение MaterialInfo.MaterialSlotName
241         Записывает в FoundMaterialIndex значение Component->GetMaterialIndex(MaterialInfo.MaterialSlotName)
242         Если (FoundMaterialIndex != INDEX_NONE && FoundMaterialIndex != MaterialInfo.MaterialSlotIndex)
244           Записывает в bNeedsRebindFix значение true
246           Записывает в AutoRebindTooltip значение FText::Format(LOCTEXT("AutoRebindToNewSlotSwitcherIndex", "Rebind track to index {0}, keeping same slot {1}"), FText::AsNumber(FoundMaterialIndex), FText::FromName(MaterialInfo.MaterialSlotName))
249       Если (!Material)
251         Записывает в bNeedsRebindFix значение true
253         Записывает в Material значение Component->GetMaterial(MaterialInfo.MaterialSlotIndex)
254         Если (Material)
257           Записывает в FoundMaterialIndex значение MaterialInfo.MaterialSlotIndex
258           Объявляет — TArray<FName> SlotNames = Component->GetMaterialSlotNames();
259           Если (SlotNames.IsValidIndex(MaterialInfo.MaterialSlotIndex))
261             Записывает в FoundSlotName значение SlotNames[MaterialInfo.MaterialSlotIndex]
262             Записывает в AutoRebindTooltip значение FText::Format(LOCTEXT("AutoRebindToNewSlotSwitcherName", "Rebind track to slot {0}, keeping same index {1}"), FText::FromName(FoundSlotName), FText::AsNumber(MaterialInfo.MaterialSlotIndex))
269       Если (bNeedsRebindFix)
271         Вызывает MenuBuilder.BeginSection("Fix Material Switcher Binding", LOCTEXT("FixMaterialBindingSwitcherSectionName", "Fix Material Switcher Binding"))
274         Если (!AutoRebindTooltip.IsEmpty())
276           Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("AutoFixMaterialSwitcherBinding", "Auto-Fix Material Switcher Binding"), AutoRebindTooltip, FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([MaterialTrack, FoundMaterialIndex, FoundSlotName]() { FScopedTransaction Transaction(LOCTEXT("FixupMaterialSwitcherBinding", "Fixup material switcher binding")); MaterialTrack->Modify(); MaterialTrack->SetMaterialInfo(FComponentMaterialInfo{ FoundSlotName, FoundMaterialIndex, EComponentMaterialType::IndexedMaterial }); MaterialTrack->SetDisplayName(FText::Format(LOCTEXT("SlotMaterialSwitcherTrackName", "Material Slot: {0}"), FText::FromName(FoundSlotName))); })))
290         Вызывает MenuBuilder.AddSubMenu( LOCTEXT("RebindMaterialSwitcher", "Re-Bind Material Switcher Track..."), LOCTEXT("RebindMaterialSwitcherTooltip", "Re-Bind this material switcher track to a different material slot"), FNewMenuDelegate::CreateSP(this, &FPrimitiveMaterialTrackEditor::FillRebindMaterialTrackMenu, MaterialTrack, Component, ObjectBinding) )
296         Вызывает MenuBuilder.EndSection()
297         Вызывает MenuBuilder.AddMenuSeparator()
```

<a id="sym-1064613"></a>

## FPrimitiveMaterialTrackEditor::BuildTrackContextMenu::__anonfb83b6860202

Source/Editor/MovieSceneTools/Private/TrackEditors/PrimitiveMaterialTrackEditor.cpp, строка 282 · function

```
FPrimitiveMaterialTrackEditor::BuildTrackContextMenu::__anonfb83b6860202()
```

Лямбда AST · строки 282–287

```
281 Захват лямбды — [MaterialTrack, FoundMaterialIndex, FoundSlotName]
283 Объявляет — FScopedTransaction Transaction(LOCTEXT("FixupMaterialSwitcherBinding", "Fixup material switcher binding"));
284 Вызывает MaterialTrack->Modify()
285 Вызывает MaterialTrack->SetMaterialInfo(FComponentMaterialInfo{ FoundSlotName, FoundMaterialIndex, EComponentMaterialType::IndexedMaterial })
286 Вызывает MaterialTrack->SetDisplayName(FText::Format(LOCTEXT("SlotMaterialSwitcherTrackName", "Material Slot: {0}"), FText::FromName(FoundSlotName)))
```

<a id="sym-1064614"></a>

## FPrimitiveMaterialTrackEditor::FillRebindMaterialTrackMenu

Source/Editor/MovieSceneTools/Private/TrackEditors/PrimitiveMaterialTrackEditor.cpp, строка 304 · function

```
void FPrimitiveMaterialTrackEditor::FillRebindMaterialTrackMenu(FMenuBuilder & MenuBuilder,UMovieScenePrimitiveMaterialTrack * MaterialTrack,UPrimitiveComponent * PrimitiveComponent,FGuid ObjectBinding)
```

AST · строки 304–342

```
306 Объявляет — auto GetMaterialInfoForTrack = [](UMovieSceneTrack* InTrack) { UMovieScenePrimitiveMaterialTrack* MaterialTrack = Cast<UMovieScenePrimitiveMaterialTrack>(InTrack); return MaterialTrack ? MaterialTrack->GetMaterialInfo() : FComponentMaterialInfo(); };
311 Объявляет — int32 NumMaterials = PrimitiveComponent->GetNumMaterials();
312 Объявляет — TArray<FName> MaterialSlotNames = PrimitiveComponent->GetMaterialSlotNames();
313 Объявляет — const UMovieScene* MovieScene = GetFocusedMovieScene();
314 Объявляет — const FMovieSceneBinding* Binding = Algo::FindBy(MovieScene->GetBindings(), ObjectBinding, &FMovieSceneBinding::GetObjectGuid);
315 Если (Binding && NumMaterials > 0)
317   Вызывает MenuBuilder.BeginSection("RebindMaterialSlots", LOCTEXT("RebindMaterialSlots", "Material Slots"))
319   Цикл — for (int32 MaterialIndex = 0; MaterialIndex < NumMaterials; MaterialIndex++)
321     Объявляет — FName MaterialSlotName = MaterialSlotNames.IsValidIndex(MaterialIndex) ? MaterialSlotNames[MaterialIndex] : FName();
322     Объявляет — FComponentMaterialInfo MaterialInfo{ MaterialSlotName, MaterialIndex, EComponentMaterialType::IndexedMaterial };
323     Объявляет — const bool bAlreadyExists = Algo::FindBy(Binding->GetTracks(), MaterialInfo, GetMaterialInfoForTrack) != nullptr;
324     Если (bAlreadyExists)
326       Переходит к следующей итерации — continue;
328     Объявляет — FUIAction RebindToMaterialAction(FExecuteAction::CreateLambda([MaterialTrack, MaterialInfo]() { FScopedTransaction Transaction(LOCTEXT("FixupMaterialSwitcherBinding", "Fixup material switcher binding")); MaterialTrack->Modify(); MaterialTrack->SetMaterialInfo(MaterialInfo); MaterialTrack->SetDisplayName(FText::Format(LOCTEXT("SlotMaterialSwitcherTrackName", "Material Slot: {0}"), FText::FromName(MaterialInfo.MaterialSlotName))); }));
335     Объявляет — FText RebindToMaterialLabel = FText::Format(LOCTEXT("RebindToMaterialSwitcherSlot", "Slot: {0}, Index: {1}"), FText::FromName(MaterialSlotName), FText::AsNumber(MaterialIndex));
336     Объявляет — FText RebindToMaterialToolTip = FText::Format(LOCTEXT("RebindToMaterialSwitcherSlotToolTip", "Rebind this track to material slot {0}, index {1}"), FText::FromName(MaterialSlotName), FText::AsNumber(MaterialIndex));
337     Вызывает MenuBuilder.AddMenuEntry(RebindToMaterialLabel, RebindToMaterialToolTip, FSlateIcon(), RebindToMaterialAction)
340   Вызывает MenuBuilder.EndSection()
```

<a id="sym-1064615"></a>

## FPrimitiveMaterialTrackEditor::FillRebindMaterialTrackMenu::__anonfb83b6860302

Source/Editor/MovieSceneTools/Private/TrackEditors/PrimitiveMaterialTrackEditor.cpp, строка 307 · function

```
FPrimitiveMaterialTrackEditor::FillRebindMaterialTrackMenu::__anonfb83b6860302(UMovieSceneTrack* InTrack)
```

Лямбда AST · строки 307–310

```
306 Захват лямбды — []
308 Объявляет — UMovieScenePrimitiveMaterialTrack* MaterialTrack = Cast<UMovieScenePrimitiveMaterialTrack>(InTrack);
309 Возвращает MaterialTrack ? MaterialTrack->GetMaterialInfo() : FComponentMaterialInfo()
```

<a id="sym-1064616"></a>

## FPrimitiveMaterialTrackEditor::FillRebindMaterialTrackMenu::__anonfb83b6860402

Source/Editor/MovieSceneTools/Private/TrackEditors/PrimitiveMaterialTrackEditor.cpp, строка 329 · function

```
FPrimitiveMaterialTrackEditor::FillRebindMaterialTrackMenu::__anonfb83b6860402()
```

Лямбда AST · строки 329–334

```
328 Захват лямбды — [MaterialTrack, MaterialInfo]
330 Объявляет — FScopedTransaction Transaction(LOCTEXT("FixupMaterialSwitcherBinding", "Fixup material switcher binding"));
331 Вызывает MaterialTrack->Modify()
332 Вызывает MaterialTrack->SetMaterialInfo(MaterialInfo)
333 Вызывает MaterialTrack->SetDisplayName(FText::Format(LOCTEXT("SlotMaterialSwitcherTrackName", "Material Slot: {0}"), FText::FromName(MaterialInfo.MaterialSlotName)))
```

<a id="sym-1064617"></a>

## FPrimitiveMaterialTrackEditor::FPrimitiveMaterialTrackEditor

Source/Editor/MovieSceneTools/Private/TrackEditors/PrimitiveMaterialTrackEditor.h, строка 15 · prototype

```
FPrimitiveMaterialTrackEditor::FPrimitiveMaterialTrackEditor(TSharedRef<ISequencer> InSequencer)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064605)

Комментарий исходника

```
Constructor.
```

<a id="sym-1064618"></a>

## FPrimitiveMaterialTrackEditor::CreateTrackEditor

Source/Editor/MovieSceneTools/Private/TrackEditors/PrimitiveMaterialTrackEditor.h, строка 18 · prototype

```
TSharedRef<ISequencerTrackEditor> FPrimitiveMaterialTrackEditor::CreateTrackEditor(TSharedRef<ISequencer> OwningSequencer)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064606)

Комментарий исходника

```
Factory function
```

<a id="sym-1064619"></a>

## FPrimitiveMaterialTrackEditor::GetDisplayName

Source/Editor/MovieSceneTools/Private/TrackEditors/PrimitiveMaterialTrackEditor.h, строка 23 · prototype

```
FText FPrimitiveMaterialTrackEditor::GetDisplayName() const
```

[Разбор связанной реализации](symbols-1065.md#sym-1064607)

Комментарий исходника

```
~ ISequencerTrackEditor interface
```

<a id="sym-1064620"></a>

## FPrimitiveMaterialTrackEditor::ExtendObjectBindingTrackMenu

Source/Editor/MovieSceneTools/Private/TrackEditors/PrimitiveMaterialTrackEditor.h, строка 25 · prototype

```
void FPrimitiveMaterialTrackEditor::ExtendObjectBindingTrackMenu(TSharedRef<FExtender> Extender,const TArray<FGuid> & ObjectBindings,const UClass * ObjectClass)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064608)

<a id="sym-1064621"></a>

## FPrimitiveMaterialTrackEditor::BuildTrackContextMenu

Source/Editor/MovieSceneTools/Private/TrackEditors/PrimitiveMaterialTrackEditor.h, строка 26 · prototype

```
void FPrimitiveMaterialTrackEditor::BuildTrackContextMenu(FMenuBuilder & MenuBuilder,UMovieSceneTrack * Track)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064612)

<a id="sym-1064622"></a>

## FPrimitiveMaterialTrackEditor::ConstructObjectBindingTrackMenu

Source/Editor/MovieSceneTools/Private/TrackEditors/PrimitiveMaterialTrackEditor.h, строка 28 · prototype

```
void FPrimitiveMaterialTrackEditor::ConstructObjectBindingTrackMenu(FMenuBuilder & MenuBuilder,TArray<FGuid> ObjectBindings)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064609)

<a id="sym-1064623"></a>

## FPrimitiveMaterialTrackEditor::CreateTrackForElement

Source/Editor/MovieSceneTools/Private/TrackEditors/PrimitiveMaterialTrackEditor.h, строка 29 · prototype

```
void FPrimitiveMaterialTrackEditor::CreateTrackForElement(TArray<FGuid> ObjectBindingIDs,FComponentMaterialInfo MaterialInfo)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064611)

<a id="sym-1064624"></a>

## FPrimitiveMaterialTrackEditor::FillRebindMaterialTrackMenu

Source/Editor/MovieSceneTools/Private/TrackEditors/PrimitiveMaterialTrackEditor.h, строка 31 · prototype

```
void FPrimitiveMaterialTrackEditor::FillRebindMaterialTrackMenu(FMenuBuilder & MenuBuilder,class UMovieScenePrimitiveMaterialTrack * MaterialTrack,class UPrimitiveComponent * Component,FGuid ObjectBinding)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064614)

Комментарий исходника

```
Callback for rebinding a component material track to a different material slot
```

<a id="sym-1064625"></a>

## FActorReferencePropertyTrackEditor::CreateTrackEditor

Source/Editor/MovieSceneTools/Private/TrackEditors/PropertyTrackEditors/ActorReferencePropertyTrackEditor.cpp, строка 22 · function

```
TSharedRef<ISequencerTrackEditor> FActorReferencePropertyTrackEditor::CreateTrackEditor(TSharedRef<ISequencer> OwningSequencer)
```

AST · строки 22–25

```
24 Возвращает MakeShareable(new FActorReferencePropertyTrackEditor(OwningSequencer))
```

<a id="sym-1064626"></a>

## FActorReferencePropertyTrackEditor::GetDisplayName

Source/Editor/MovieSceneTools/Private/TrackEditors/PropertyTrackEditors/ActorReferencePropertyTrackEditor.cpp, строка 27 · function

```
FText FActorReferencePropertyTrackEditor::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "ActorReferencePropertyTrackEditor_DisplayName", "Actor Reference Property". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–30

```
29 Возвращает LOCTEXT("ActorReferencePropertyTrackEditor_DisplayName", "Actor Reference Property")
```

<a id="sym-1064627"></a>

## FActorReferencePropertyTrackEditor::ProcessKeyOperation

Source/Editor/MovieSceneTools/Private/TrackEditors/PropertyTrackEditors/ActorReferencePropertyTrackEditor.cpp, строка 32 · function

```
void FActorReferencePropertyTrackEditor::ProcessKeyOperation(FFrameNumber InKeyTime,const UE::Sequencer::FKeyOperation & Operation,ISequencer & InSequencer,TArray<UE::Sequencer::FAddKeyResult> * OutResults)
```

Передаёт управление Operation.ApplyDefault с аргументами InKeyTime, InSequencer, OutResults. Сам вызов записан как отдельная инструкция.

AST · строки 32–35

```
34 Вызывает Operation.ApplyDefault(InKeyTime, InSequencer, OutResults)
```

<a id="sym-1064628"></a>

## FActorReferencePropertyTrackEditor::GenerateKeysFromPropertyChanged

Source/Editor/MovieSceneTools/Private/TrackEditors/PropertyTrackEditors/ActorReferencePropertyTrackEditor.cpp, строка 37 · function

```
void FActorReferencePropertyTrackEditor::GenerateKeysFromPropertyChanged(const FPropertyChangedParams & PropertyChangedParams,UMovieSceneSection * SectionToKey,FGeneratedTrackKeys & OutGeneratedKeys)
```

AST · строки 37–66

```
40 Объявляет — AActor* NewReferencedActor = Cast<AActor>(PropertyChangedParams.GetPropertyValue<UObject*>());
41 Если (NewReferencedActor != nullptr)
43   Объявляет — TSharedPtr<ISequencer> SequencerPtr = GetSequencer();
45   Объявляет — FMovieSceneObjectBindingID Binding;
47   Объявляет — TOptional<FMovieSceneSpawnableAnnotation> Spawnable = FMovieSceneSpawnableAnnotation::Find(NewReferencedActor);
48   Если (Spawnable.IsSet())
51     Записывает в Binding значение UE::MovieScene::FRelativeObjectBindingID(SequencerPtr->GetFocusedTemplateID(), Spawnable->SequenceID, Spawnable->ObjectBindingID, *SequencerPtr)
53   Иначе
55     Объявляет — FGuid ParentActorId = FindOrCreateHandleToObject(NewReferencedActor).Handle;
56     Записывает в Binding значение UE::MovieScene::FRelativeObjectBindingID(ParentActorId)
59   Если (Binding.IsValid())
61     Объявляет — FMovieSceneActorReferenceKey NewKey;
62     Записывает в NewKey.Object значение Binding
63     Вызывает OutGeneratedKeys.Add(FMovieSceneChannelValueSetter::Create<FMovieSceneActorReferenceChannel>(0, NewKey, true))
```

<a id="sym-1064629"></a>

## FActorReferencePropertyTrackEditor::OnAnimatedPropertyChanged

Source/Editor/MovieSceneTools/Private/TrackEditors/PropertyTrackEditors/ActorReferencePropertyTrackEditor.cpp, строка 68 · function

```
void FActorReferencePropertyTrackEditor::OnAnimatedPropertyChanged(const FPropertyChangedParams & PropertyChangedParams)
```

AST · строки 68–87

```
72 Объявляет — FPropertyChangedParams NewPropertyChangedParams(PropertyChangedParams);
74 Объявляет — AActor* NewReferencedActor = Cast<AActor>(PropertyChangedParams.GetPropertyValue<UObject*>());
75 Если (NewReferencedActor != nullptr)
77   Объявляет — TSharedPtr<ISequencer> SequencerPtr = GetSequencer();
79   Объявляет — TOptional<FMovieSceneSpawnableAnnotation> Spawnable = FMovieSceneSpawnableAnnotation::Find(NewReferencedActor);
80   Если (Spawnable.IsSet())
82     Записывает в NewPropertyChangedParams.KeyMode значение ESequencerKeyMode::ManualKey
86 Вызывает FPropertyTrackEditor::OnAnimatedPropertyChanged(NewPropertyChangedParams)
```

<a id="sym-1064630"></a>

## FActorReferencePropertyTrackEditor::FActorReferencePropertyTrackEditor

Source/Editor/MovieSceneTools/Private/TrackEditors/PropertyTrackEditors/ActorReferencePropertyTrackEditor.h, строка 39 · function

```
FActorReferencePropertyTrackEditor::FActorReferencePropertyTrackEditor(TSharedRef<ISequencer> InSequencer)
```

AST · строки 39–42

```
40 Инициализирует — : FPropertyTrackEditor(InSequencer, GetAnimatedPropertyTypes())
41 Пустое тело функции.
```

<a id="sym-1064631"></a>

## FActorReferencePropertyTrackEditor::GetAnimatedPropertyTypes

Source/Editor/MovieSceneTools/Private/TrackEditors/PropertyTrackEditors/ActorReferencePropertyTrackEditor.h, строка 47 · function

```
TArray<FAnimatedPropertyKey,TInlineAllocator<1>> FActorReferencePropertyTrackEditor::GetAnimatedPropertyTypes()
```

AST · строки 47–53

```
49 Объявляет — FAnimatedPropertyKey Key = FAnimatedPropertyKey::FromPropertyType(FSoftObjectProperty::StaticClass());
50 Записывает в Key.ObjectTypeName значение AActor::StaticClass()->GetFName()
52 Возвращает TArray<FAnimatedPropertyKey, TInlineAllocator<1>>({ Key, FAnimatedPropertyKey::FromObjectType(AActor::StaticClass()) })
```

<a id="sym-1064632"></a>

## FActorReferencePropertyTrackEditor::CreateTrackEditor

Source/Editor/MovieSceneTools/Private/TrackEditors/PropertyTrackEditors/ActorReferencePropertyTrackEditor.h, строка 61 · prototype

```
TSharedRef<ISequencerTrackEditor> FActorReferencePropertyTrackEditor::CreateTrackEditor(TSharedRef<ISequencer> OwningSequencer)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064625)

Комментарий исходника

```
Creates an instance of this class (called by a sequencer).

@param OwningSequencer The sequencer instance to be used by this tool.
@return The new instance of this class.
```

<a id="sym-1064633"></a>

## FActorReferencePropertyTrackEditor::GetDisplayName

Source/Editor/MovieSceneTools/Private/TrackEditors/PropertyTrackEditors/ActorReferencePropertyTrackEditor.h, строка 66 · prototype

```
FText FActorReferencePropertyTrackEditor::GetDisplayName() const
```

[Разбор связанной реализации](symbols-1065.md#sym-1064626)

Комментарий исходника

```
~ FPropertyTrackEditor interface
```

<a id="sym-1064634"></a>

## FActorReferencePropertyTrackEditor::ProcessKeyOperation

Source/Editor/MovieSceneTools/Private/TrackEditors/PropertyTrackEditors/ActorReferencePropertyTrackEditor.h, строка 67 · prototype

```
void FActorReferencePropertyTrackEditor::ProcessKeyOperation(FFrameNumber InKeyTime,const UE::Sequencer::FKeyOperation & Operation,ISequencer & InSequencer,TArray<UE::Sequencer::FAddKeyResult> * OutResults=nullptr)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064627)

<a id="sym-1064635"></a>

## FActorReferencePropertyTrackEditor::GenerateKeysFromPropertyChanged

Source/Editor/MovieSceneTools/Private/TrackEditors/PropertyTrackEditors/ActorReferencePropertyTrackEditor.h, строка 68 · prototype

```
void FActorReferencePropertyTrackEditor::GenerateKeysFromPropertyChanged(const FPropertyChangedParams & PropertyChangedParams,UMovieSceneSection * SectionToKey,FGeneratedTrackKeys & OutGeneratedKeys)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064628)

<a id="sym-1064636"></a>

## FActorReferencePropertyTrackEditor::OnAnimatedPropertyChanged

Source/Editor/MovieSceneTools/Private/TrackEditors/PropertyTrackEditors/ActorReferencePropertyTrackEditor.h, строка 69 · prototype

```
void FActorReferencePropertyTrackEditor::OnAnimatedPropertyChanged(const FPropertyChangedParams & PropertyChangedParams)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064629)

<a id="sym-1064637"></a>

## FBytePropertyTrackEditor::CreateTrackEditor

Source/Editor/MovieSceneTools/Private/TrackEditors/PropertyTrackEditors/BytePropertyTrackEditor.cpp, строка 27 · function

```
TSharedRef<ISequencerTrackEditor> FBytePropertyTrackEditor::CreateTrackEditor(TSharedRef<ISequencer> OwningSequencer)
```

AST · строки 27–30

```
29 Возвращает MakeShareable(new FBytePropertyTrackEditor(OwningSequencer))
```

<a id="sym-1064638"></a>

## GetEnumForByteTrack

Source/Editor/MovieSceneTools/Private/TrackEditors/PropertyTrackEditors/BytePropertyTrackEditor.cpp, строка 32 · function

```
UEnum * GetEnumForByteTrack(TSharedPtr<ISequencer> Sequencer,const FGuid & OwnerObjectHandle,const FPropertyChangedParams & PropertyChangedParams,UMovieSceneByteTrack * ByteTrack)
```

AST · строки 32–77

```
34 Объявляет — TSet<UEnum*> PropertyEnums;
36 Перебор — for (TWeakObjectPtr<> WeakObject : Sequencer->FindObjectsInCurrentSequence(OwnerObjectHandle))
38   Объявляет — UObject* RuntimeObject = WeakObject.Get();
39   Если (!RuntimeObject)
41     Переходит к следующей итерации — continue;
44   Объявляет — const FProperty* Property = PropertyChangedParams.PropertyPath.GetLeafMostProperty().Property.Get();
45   Если (Property != nullptr)
47     Объявляет — UEnum* Enum = nullptr;
49     Если (const FEnumProperty* EnumProperty = CastField<FEnumProperty>(Property))
51       Записывает в Enum значение EnumProperty->GetEnum()
53     Иначе
53       Если (const FByteProperty* ByteProperty = CastField<FByteProperty>(Property))
55         Записывает в Enum значение ByteProperty->Enum
58     Если (Enum != nullptr)
60       Вызывает PropertyEnums.Add(Enum)
65 Объявляет — UEnum* TrackEnum;
67 Если (PropertyEnums.Num() == 1)
69   Записывает в TrackEnum значение PropertyEnums.Array()[0]
71 Иначе
73   Записывает в TrackEnum значение nullptr
76 Возвращает TrackEnum
```

<a id="sym-1064639"></a>

## FBytePropertyTrackEditor::GetDisplayName

Source/Editor/MovieSceneTools/Private/TrackEditors/PropertyTrackEditors/BytePropertyTrackEditor.cpp, строка 79 · function

```
FText FBytePropertyTrackEditor::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "BytePropertyTrackEditor_DisplayName", "Byte Property". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 79–82

```
81 Возвращает LOCTEXT("BytePropertyTrackEditor_DisplayName", "Byte Property")
```

<a id="sym-1064640"></a>

## FBytePropertyTrackEditor::GenerateKeysFromPropertyChanged

Source/Editor/MovieSceneTools/Private/TrackEditors/PropertyTrackEditors/BytePropertyTrackEditor.cpp, строка 84 · function

```
void FBytePropertyTrackEditor::GenerateKeysFromPropertyChanged(const FPropertyChangedParams & PropertyChangedParams,UMovieSceneSection * SectionToKey,FGeneratedTrackKeys & OutGeneratedKeys)
```

AST · строки 84–88

```
86 Объявляет — uint8 KeyedValue = PropertyChangedParams.GetPropertyValue<uint8>();
87 Вызывает OutGeneratedKeys.Add(FMovieSceneChannelValueSetter::Create<FMovieSceneByteChannel>(0, KeyedValue, true))
```

<a id="sym-1064641"></a>

## FBytePropertyTrackEditor::InitializeNewTrack

Source/Editor/MovieSceneTools/Private/TrackEditors/PropertyTrackEditors/BytePropertyTrackEditor.cpp, строка 90 · function

```
void FBytePropertyTrackEditor::InitializeNewTrack(UMovieSceneByteTrack * NewTrack,FPropertyChangedParams PropertyChangedParams)
```

AST · строки 90–103

```
92 Вызывает FPropertyTrackEditor<UMovieSceneByteTrack>::InitializeNewTrack(NewTrack, PropertyChangedParams)
93 Если (NewTrack)
95   Объявляет — UEnum* TrackEnum = GetEnumForByteTrack(GetSequencer(), NewTrack->FindObjectBindingGuid(), PropertyChangedParams, NewTrack);
97   Если (TrackEnum != nullptr)
99     Вызывает NewTrack->SetEnum(TrackEnum)
```

<a id="sym-1064642"></a>

## FBytePropertyTrackEditor::FBytePropertyTrackEditor

Source/Editor/MovieSceneTools/Private/TrackEditors/PropertyTrackEditors/BytePropertyTrackEditor.h, строка 41 · function

```
FBytePropertyTrackEditor::FBytePropertyTrackEditor(TSharedRef<ISequencer> InSequencer)
```

AST · строки 41–43

```
42 Инициализирует — : FPropertyTrackEditor(InSequencer, GetAnimatedPropertyTypes())
43 Пустое тело функции.
```

<a id="sym-1064643"></a>

## FBytePropertyTrackEditor::GetAnimatedPropertyTypes

Source/Editor/MovieSceneTools/Private/TrackEditors/PropertyTrackEditors/BytePropertyTrackEditor.h, строка 48 · function

```
TArray<FAnimatedPropertyKey,TInlineAllocator<2>> FBytePropertyTrackEditor::GetAnimatedPropertyTypes()
```

AST · строки 48–54

```
50 Возвращает TArray<FAnimatedPropertyKey, TInlineAllocator<2>>({ FAnimatedPropertyKey::FromPropertyTypeName(NAME_ByteProperty), FAnimatedPropertyKey::FromPropertyTypeName(NAME_EnumProperty) })
```

<a id="sym-1064644"></a>

## FBytePropertyTrackEditor::CreateTrackEditor

Source/Editor/MovieSceneTools/Private/TrackEditors/PropertyTrackEditors/BytePropertyTrackEditor.h, строка 62 · prototype

```
TSharedRef<ISequencerTrackEditor> FBytePropertyTrackEditor::CreateTrackEditor(TSharedRef<ISequencer> OwningSequencer)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064637)

Комментарий исходника

```
Creates an instance of this class (called by a sequencer).

@param OwningSequencer The sequencer instance to be used by this tool.
@return The new instance of this class.
```

<a id="sym-1064645"></a>

## FBytePropertyTrackEditor::GetDisplayName

Source/Editor/MovieSceneTools/Private/TrackEditors/PropertyTrackEditors/BytePropertyTrackEditor.h, строка 68 · prototype

```
FText FBytePropertyTrackEditor::GetDisplayName() const
```

[Разбор связанной реализации](symbols-1065.md#sym-1064639)

<a id="sym-1064646"></a>

## FBytePropertyTrackEditor::GenerateKeysFromPropertyChanged

Source/Editor/MovieSceneTools/Private/TrackEditors/PropertyTrackEditors/BytePropertyTrackEditor.h, строка 69 · prototype

```
void FBytePropertyTrackEditor::GenerateKeysFromPropertyChanged(const FPropertyChangedParams & PropertyChangedParams,UMovieSceneSection * SectionToKey,FGeneratedTrackKeys & OutGeneratedKeys)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064640)

<a id="sym-1064647"></a>

## FBytePropertyTrackEditor::InitializeNewTrack

Source/Editor/MovieSceneTools/Private/TrackEditors/PropertyTrackEditors/BytePropertyTrackEditor.h, строка 70 · prototype

```
void FBytePropertyTrackEditor::InitializeNewTrack(UMovieSceneByteTrack * NewTrack,FPropertyChangedParams PropertyChangedParams)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064641)

<a id="sym-1064648"></a>

## UE::Sequencer::FRegisteredPropertyRegistry::Get

Source/Editor/MovieSceneTools/Private/TrackEditors/PropertyTrackEditors/RegisteredPropertyTrackEditor.cpp, строка 18 · function

```
FRegisteredPropertyRegistry & UE::Sequencer::FRegisteredPropertyRegistry::Get()
```

Границы Ctags · строки 18–22

```
20 Объявляет — static FRegisteredPropertyRegistry Registry;
21 Возвращает Registry
```

<a id="sym-1064649"></a>

## UE::Sequencer::RegisterPropertyType

Source/Editor/MovieSceneTools/Private/TrackEditors/PropertyTrackEditors/RegisteredPropertyTrackEditor.cpp, строка 27 · function

```
void UE::Sequencer::RegisterPropertyType(TSharedPtr<IRegisteredProperty> RegisteredProperty)
```

AST · строки 27–30

```
29 Вызывает FRegisteredPropertyRegistry::Get().RegisteredPropertyTypes.Add(RegisteredProperty)
```

<a id="sym-1064650"></a>

## UE::Sequencer::FRegisteredPropertyTrackEditor::CreateTrackEditor

Source/Editor/MovieSceneTools/Private/TrackEditors/PropertyTrackEditors/RegisteredPropertyTrackEditor.cpp, строка 34 · function

```
TSharedRef<ISequencerTrackEditor> UE::Sequencer::FRegisteredPropertyTrackEditor::CreateTrackEditor(TSharedRef<ISequencer> OwningSequencer)
```

AST · строки 34–37

```
36 Возвращает MakeShared<FRegisteredPropertyTrackEditor>(OwningSequencer)
```

<a id="sym-1064651"></a>

## UE::Sequencer::FRegisteredPropertyTrackEditor::FRegisteredPropertyTrackEditor

Source/Editor/MovieSceneTools/Private/TrackEditors/PropertyTrackEditors/RegisteredPropertyTrackEditor.cpp, строка 39 · function

```
UE::Sequencer::FRegisteredPropertyTrackEditor::FRegisteredPropertyTrackEditor(TSharedRef<ISequencer> InSequencer)
```

AST · строки 39–50

```
40 Инициализирует — : FPropertyTrackEditor<UMovieScenePropertyTrack>(InSequencer)
42 Объявляет — using namespace UE::Sequencer;
44 Объявляет — FRegisteredPropertyRegistry& PropertyRegistry = FRegisteredPropertyRegistry::Get();
45 Объявляет — ISequencerObjectChangeListener& ObjectChangeListener = InSequencer->GetObjectChangeListener();
47 Вызывает ObjectChangeListener.AddFindPropertyChangedHandler( FFindAnimatablePropertyChangedHandler::CreateRaw(this, &FRegisteredPropertyTrackEditor::FindPropertyChangedHandler) )
```

<a id="sym-1064652"></a>

## UE::Sequencer::FRegisteredPropertyTrackEditor::SupportsType

Source/Editor/MovieSceneTools/Private/TrackEditors/PropertyTrackEditors/RegisteredPropertyTrackEditor.cpp, строка 52 · function

```
bool UE::Sequencer::FRegisteredPropertyTrackEditor::SupportsType(TSubclassOf<UMovieSceneTrack> TrackClass) const
```

AST · строки 52–67

```
54 Объявляет — using namespace UE::MovieScene;
56 Объявляет — const FPropertyRegistry& PropertyRegistry = FBuiltInComponentTypes::Get()->PropertyRegistry;
58 Перебор — for (const FPropertyDefinition& PropertyDefinition : PropertyRegistry.GetProperties())
60   Объявляет — UClass* DefaultTrackType = PropertyDefinition.DefaultTrackType.Get();
61   Если (DefaultTrackType && TrackClass->IsChildOf(DefaultTrackType))
63     Возвращает true
66 Возвращает false
```

<a id="sym-1064653"></a>

## UE::Sequencer::FRegisteredPropertyTrackEditor::MakeSectionInterface

Source/Editor/MovieSceneTools/Private/TrackEditors/PropertyTrackEditors/RegisteredPropertyTrackEditor.cpp, строка 69 · function

```
TSharedRef<ISequencerSection> UE::Sequencer::FRegisteredPropertyTrackEditor::MakeSectionInterface(UMovieSceneSection & SectionObject,UMovieSceneTrack & Track,FGuid ObjectBinding)
```

AST · строки 69–83

```
71 Перебор — for (TSharedPtr<IRegisteredProperty> Property : FRegisteredPropertyRegistry::Get().RegisteredPropertyTypes)
73   Объявляет — TSharedPtr<ISequencerSection> SectionInterface = Property->AppliesToTrack(&Track) && Property->AppliesToSection(&SectionObject) ? Property->TryMakeSectionInterface(&SectionObject, &Track, ObjectBinding, GetSequencer()) : nullptr;
77   Если (SectionInterface)
79     Возвращает SectionInterface.ToSharedRef()
82 Возвращает MakeShared<FSequencerSection>(SectionObject)
```

<a id="sym-1064654"></a>

## UE::Sequencer::FRegisteredPropertyTrackEditor::FindMatchingPropertyDefinition

Source/Editor/MovieSceneTools/Private/TrackEditors/PropertyTrackEditors/RegisteredPropertyTrackEditor.cpp, строка 85 · function

```
const UE::MovieScene::FPropertyDefinition * UE::Sequencer::FRegisteredPropertyTrackEditor::FindMatchingPropertyDefinition(const FProperty * InProperty)
```

AST · строки 85–101

```
87 Объявляет — using namespace UE::MovieScene;
89 Объявляет — const FPropertyRegistry& PropertyRegistry = FBuiltInComponentTypes::Get()->PropertyRegistry;
92 Перебор — for (const FPropertyDefinition& PropertyDefinition : PropertyRegistry.GetProperties())
94   Если (PropertyDefinition.DefaultTrackType && PropertyDefinition.Handler->SupportsProperty(PropertyDefinition, *InProperty))
96     Возвращает &PropertyDefinition
100 Возвращает nullptr
```

<a id="sym-1064655"></a>

## UE::Sequencer::FRegisteredPropertyTrackEditor::FindPropertyChangedHandler

Source/Editor/MovieSceneTools/Private/TrackEditors/PropertyTrackEditors/RegisteredPropertyTrackEditor.cpp, строка 103 · function

```
FOnAnimatablePropertyChanged UE::Sequencer::FRegisteredPropertyTrackEditor::FindPropertyChangedHandler(const FProperty * InProperty) const
```

AST · строки 103–116

```
105 Объявляет — const UE::MovieScene::FPropertyDefinition* PropertyDefinition = FindMatchingPropertyDefinition(InProperty);
106 Если (PropertyDefinition)
108   Объявляет — FRegisteredPropertyTrackEditor* This = const_cast<FRegisteredPropertyTrackEditor*>(this);
110   Объявляет — FOnAnimatablePropertyChanged Delegate;
111   Вызывает Delegate.AddRaw(This, &FRegisteredPropertyTrackEditor::HandlePropertyChanged, PropertyDefinition)
112   Возвращает Delegate
115 Возвращает FOnAnimatablePropertyChanged()
```

<a id="sym-1064656"></a>

## UE::Sequencer::FRegisteredPropertyTrackEditor::HandlePropertyChanged

Source/Editor/MovieSceneTools/Private/TrackEditors/PropertyTrackEditors/RegisteredPropertyTrackEditor.cpp, строка 118 · function

```
void UE::Sequencer::FRegisteredPropertyTrackEditor::HandlePropertyChanged(const FPropertyChangedParams & PropertyChangedParams,const UE::MovieScene::FPropertyDefinition * Property)
```

AST · строки 118–124

```
120 Объявляет — using namespace UE::Sequencer;
121 Объявляет — using namespace UE::MovieScene;
123 Вызывает AnimatablePropertyChanged(FOnKeyProperty::CreateRaw(this, &FRegisteredPropertyTrackEditor::KeyProperty, PropertyChangedParams, Property))
```

<a id="sym-1064657"></a>

## UE::Sequencer::FRegisteredPropertyTrackEditor::GetCustomizedTrackClass

Source/Editor/MovieSceneTools/Private/TrackEditors/PropertyTrackEditors/RegisteredPropertyTrackEditor.cpp, строка 127 · function

```
TSubclassOf<UMovieSceneTrack> UE::Sequencer::FRegisteredPropertyTrackEditor::GetCustomizedTrackClass(const FProperty * Property) const
```

AST · строки 127–147

```
130 Объявляет — const FString& MetaSequencerTrackClass = Property->GetMetaData(TEXT("SequencerTrackClass"));
131 Если (!MetaSequencerTrackClass.IsEmpty())
133   Объявляет — UClass* MetaClass = UClass::TryFindTypeSlow<UClass>(MetaSequencerTrackClass);
134   Если (!MetaClass)
136     Записывает в MetaClass значение LoadObject<UClass>(nullptr, *MetaSequencerTrackClass)
138   Возвращает MetaClass
141 Объявляет — const UE::MovieScene::FPropertyDefinition* PropertyDefinition = FindMatchingPropertyDefinition(Property);
142 Если (PropertyDefinition && PropertyDefinition->TraitsInstance)
144   Возвращает PropertyDefinition->TraitsInstance->GetTrackClass(Property).Get()
146 Возвращает nullptr
```

<a id="sym-1064658"></a>

## UE::Sequencer::FRegisteredPropertyTrackEditor::GenerateKeysFromPropertyChanged

Source/Editor/MovieSceneTools/Private/TrackEditors/PropertyTrackEditors/RegisteredPropertyTrackEditor.cpp, строка 149 · function

```
void UE::Sequencer::FRegisteredPropertyTrackEditor::GenerateKeysFromPropertyChanged(const FPropertyChangedParams & PropertyChangedParams,UMovieSceneSection * SectionToKey,FGeneratedTrackKeys & OutGeneratedKeys)
```

AST · строки 149–162

```
151 Объявляет — const FProperty* Property = PropertyChangedParams.GetPropertyAndValue().Key;
152 Если (!Property)
154   Завершает вызов без значения
157 Объявляет — const UE::MovieScene::FPropertyDefinition* PropertyDefinition = FindMatchingPropertyDefinition(Property);
158 Если (PropertyDefinition)
160   Вызывает GenerateKeysFromPropertyChanged(*PropertyDefinition, *GetSequencer(), PropertyChangedParams, SectionToKey, OutGeneratedKeys)
```

<a id="sym-1064659"></a>

## UE::Sequencer::FRegisteredPropertyTrackEditor::GenerateKeysFromPropertyChanged

Source/Editor/MovieSceneTools/Private/TrackEditors/PropertyTrackEditors/RegisteredPropertyTrackEditor.cpp, строка 164 · function

```
void UE::Sequencer::FRegisteredPropertyTrackEditor::GenerateKeysFromPropertyChanged(const UE::MovieScene::FPropertyDefinition & PropertyDefinition,ISequencer & Sequencer,const FPropertyChangedParams & PropertyChangedParams,UMovieSceneSection * SectionToKey,FGeneratedTrackKeys & OutGeneratedKeys)
```

AST · строки 164–230

```
166 Объявляет — using namespace UE::MovieScene;
168 Объявляет — TPair<const FProperty*, FSourcePropertyValue> PropertyAndValue = PropertyChangedParams.GetPropertyAndValue();
169 Если (!PropertyAndValue.Key)
171   Завершает вызов без значения
175 Если (UMovieScenePropertyTrack* PropertyTrack = SectionToKey ? SectionToKey->GetTypedOuter<UMovieScenePropertyTrack>() : nullptr)
177   Вызывает PropertyTrack->ProcessSourceValueForKeying(PropertyAndValue.Key, PropertyAndValue.Value)
180 Если (PropertyDefinition.Handler->SupportsProperty(PropertyDefinition, *PropertyAndValue.Key))
183   Объявляет — FIntermediatePropertyValue CoercedValue = PropertyDefinition.Handler->CoercePropertyValue(PropertyDefinition, *PropertyAndValue.Key, PropertyAndValue.Value);
186   Объявляет — FIntermediatePropertyValue RecomposedValue = RecomposeValue(PropertyDefinition, Sequencer, CoercedValue, PropertyChangedParams.ObjectsThatChanged[0], SectionToKey);
189   Объявляет — FUnpackedChannelValues UnpackedChannelValues;
190   Вызывает PropertyDefinition.Handler->UnpackChannels(PropertyDefinition, *PropertyAndValue.Key, RecomposedValue, UnpackedChannelValues)
192   Объявляет — FString LeafPath;
193   Объявляет — FString QualifiedLeafPath;
196   Объявляет — int32 NumKeyedProperties = PropertyChangedParams.StructPathToKey.GetNumProperties();
197   Если (NumKeyedProperties >= 1)
199     Записывает в LeafPath значение PropertyChangedParams.StructPathToKey.GetPropertyInfo(NumKeyedProperties-1).Property->GetName()
203   Если (NumKeyedProperties >= 2)
205     Записывает в QualifiedLeafPath значение PropertyChangedParams.StructPathToKey.GetPropertyInfo(NumKeyedProperties-2).Property->GetName()
206     Вызывает QualifiedLeafPath.AppendChar('.')
207     Обновляет QualifiedLeafPath операцией += с LeafPath
211   Перебор — for (FUnpackedChannelValue& UnpackedValue : UnpackedChannelValues.GetValues())
213     Объявляет — bool bAddKey = true;
215     Если (LeafPath.Len() > 0 && UnpackedValue.GetPropertyPath() != NAME_None)
217       Объявляет — const FString PropertyPath = UnpackedValue.GetPropertyPath().ToString();
218       Объявляет — const bool bMatchesQualifiedPath = FPlatformString::Stricmp(*QualifiedLeafPath, *PropertyPath) == 0;
222       Объявляет — const bool bMatchesLeafPath = FCString::Strnicmp(*PropertyPath, *LeafPath, LeafPath.Len()) == 0;
224       Записывает в bAddKey значение bMatchesQualifiedPath || bMatchesLeafPath
227     Вызывает OutGeneratedKeys.Add(FMovieSceneChannelValueSetter::Create(MoveTemp(UnpackedValue), bAddKey))
```

<a id="sym-1064660"></a>

## UE::Sequencer::FRegisteredPropertyTrackEditor::KeyProperty

Source/Editor/MovieSceneTools/Private/TrackEditors/PropertyTrackEditors/RegisteredPropertyTrackEditor.cpp, строка 232 · function

```
FKeyPropertyResult UE::Sequencer::FRegisteredPropertyTrackEditor::KeyProperty(FFrameNumber KeyTime,FPropertyChangedParams PropertyChangedParams,const UE::MovieScene::FPropertyDefinition * PropertyDefinition)
```

AST · строки 232–268

```
234 Объявляет — const FProperty* Property = PropertyChangedParams.PropertyPath.GetLeafMostProperty().Property.Get();
236 Объявляет — TSubclassOf<UMovieSceneTrack> TrackType = Property ? GetCustomizedTrackClass(Property) : nullptr;
237 Если (TrackType == nullptr)
239   Записывает в TrackType значение PropertyDefinition->DefaultTrackType
242 Если (!ensure(TrackType))
244   Возвращает FKeyPropertyResult()
247 Объявляет — FName UniqueName(*PropertyChangedParams.PropertyPath.ToString(TEXT(".")));
249 Объявляет — auto GenerateKeysCallback = [this, PropertyDefinition, &PropertyChangedParams](UMovieSceneSection* Section, FGeneratedTrackKeys& OutGeneratedKeys) { this->GenerateKeysFromPropertyChanged(*PropertyDefinition, *this->GetSequencer(), PropertyChangedParams, Section, OutGeneratedKeys); };
254 Объявляет — auto InitializeTrackCallback = [this, &PropertyChangedParams, PropertyDefinition](UMovieScenePropertyTrack* NewTrack) { this->InitializeNewTrack(NewTrack, PropertyChangedParams, PropertyDefinition); };
259 Возвращает AddKeysToObjects( PropertyChangedParams.ObjectsThatChanged, KeyTime, PropertyChangedParams.KeyMode, TrackType, UniqueName, InitializeTrackCallback, GenerateKeysCallback )
```

<a id="sym-1064661"></a>

## UE::Sequencer::FRegisteredPropertyTrackEditor::KeyProperty::__anonf947d0d40102

Source/Editor/MovieSceneTools/Private/TrackEditors/PropertyTrackEditors/RegisteredPropertyTrackEditor.cpp, строка 250 · function

```
UE::Sequencer::FRegisteredPropertyTrackEditor::KeyProperty::__anonf947d0d40102(UMovieSceneSection* Section, FGeneratedTrackKeys& OutGeneratedKeys)
```

Лямбда AST · строки 250–252

```
249 Захват лямбды — [this, PropertyDefinition, &PropertyChangedParams]
251 Вызывает this->GenerateKeysFromPropertyChanged(*PropertyDefinition, *this->GetSequencer(), PropertyChangedParams, Section, OutGeneratedKeys)
```

<a id="sym-1064662"></a>

## UE::Sequencer::FRegisteredPropertyTrackEditor::KeyProperty::__anonf947d0d40202

Source/Editor/MovieSceneTools/Private/TrackEditors/PropertyTrackEditors/RegisteredPropertyTrackEditor.cpp, строка 255 · function

```
UE::Sequencer::FRegisteredPropertyTrackEditor::KeyProperty::__anonf947d0d40202(UMovieScenePropertyTrack* NewTrack)
```

Лямбда AST · строки 255–257

```
254 Захват лямбды — [this, &PropertyChangedParams, PropertyDefinition]
256 Вызывает this->InitializeNewTrack(NewTrack, PropertyChangedParams, PropertyDefinition)
```

<a id="sym-1064663"></a>

## UE::Sequencer::FRegisteredPropertyTrackEditor::InitializeNewTrack

Source/Editor/MovieSceneTools/Private/TrackEditors/PropertyTrackEditors/RegisteredPropertyTrackEditor.cpp, строка 270 · function

```
void UE::Sequencer::FRegisteredPropertyTrackEditor::InitializeNewTrack(UMovieScenePropertyTrack * NewTrack,FPropertyChangedParams PropertyChangedParams,const UE::MovieScene::FPropertyDefinition * PropertyDefinition)
```

AST · строки 270–280

```
272 Объявляет — const FProperty* Property = PropertyChangedParams.PropertyPath.GetLeafMostProperty().Property.Get();
274 Если (!PropertyDefinition->TraitsInstance || !PropertyDefinition->TraitsInstance->InitializeTrackFromProperty(NewTrack, Property))
276   Вызывает NewTrack->InitializeFromProperty(Property, PropertyDefinition)
279 Вызывает FPropertyTrackEditor<UMovieScenePropertyTrack>::InitializeNewTrack(NewTrack, PropertyChangedParams)
```

<a id="sym-1064664"></a>

## UE::Sequencer::FRegisteredPropertyTrackEditor::InitializeNewTrack

Source/Editor/MovieSceneTools/Private/TrackEditors/PropertyTrackEditors/RegisteredPropertyTrackEditor.cpp, строка 282 · function

```
void UE::Sequencer::FRegisteredPropertyTrackEditor::InitializeNewTrack(UMovieScenePropertyTrack * NewTrack,FPropertyChangedParams PropertyChangedParams)
```

AST · строки 282–286

```
284 Вызывает ensureMsgf(false, TEXT("This function should not be called. Please use the overload that takes a property definition"))
285 Вызывает FPropertyTrackEditor<UMovieScenePropertyTrack>::InitializeNewTrack(NewTrack, PropertyChangedParams)
```

<a id="sym-1064665"></a>

## UE::Sequencer::FRegisteredPropertyTrackEditor::ProcessKeyOperation

Source/Editor/MovieSceneTools/Private/TrackEditors/PropertyTrackEditors/RegisteredPropertyTrackEditor.cpp, строка 288 · function

```
void UE::Sequencer::FRegisteredPropertyTrackEditor::ProcessKeyOperation(FFrameNumber InKeyTime,const UE::Sequencer::FKeyOperation & Operation,ISequencer & InSequencer,TArray<UE::Sequencer::FAddKeyResult> * OutResults)
```

AST · строки 288–312

```
290 Объявляет — using namespace UE::Sequencer;
292 Объявляет — auto Iterator = [this, InKeyTime, &Operation, &InSequencer, &OutResults](UMovieSceneTrack* Track, TArrayView<const UE::Sequencer::FKeySectionOperation> Operations) { FGuid ObjectBinding = Track->FindObjectBindingGuid(); if (ObjectBinding.IsValid()) { for (TWeakObjectPtr<> WeakObject : InSequencer.FindBoundObjects(ObjectBinding, InSequencer.GetFocusedTemplateID())) { if (UObject* Object = WeakObject.Get()) { this->ProcessKeyOperation(Object, Operations, InSequencer, InKeyTime, OutResults); return; } } } // Default behavior FKeyOperation::ApplyOperations(InKeyTime, Operations, ObjectBinding, InSequencer, OutResults); };
311 Вызывает Operation.IterateOperations(Iterator)
```

<a id="sym-1064666"></a>

## UE::Sequencer::FRegisteredPropertyTrackEditor::ProcessKeyOperation::__anonf947d0d40302

Source/Editor/MovieSceneTools/Private/TrackEditors/PropertyTrackEditors/RegisteredPropertyTrackEditor.cpp, строка 293 · function

```
UE::Sequencer::FRegisteredPropertyTrackEditor::ProcessKeyOperation::__anonf947d0d40302(UMovieSceneTrack* Track, TArrayView<const UE::Sequencer::FKeySectionOperation> Operations)
```

Лямбда AST · строки 293–309

```
292 Захват лямбды — [this, InKeyTime, &Operation, &InSequencer, &OutResults]
294 Объявляет — FGuid ObjectBinding = Track->FindObjectBindingGuid();
295 Если (ObjectBinding.IsValid())
297   Перебор — for (TWeakObjectPtr<> WeakObject : InSequencer.FindBoundObjects(ObjectBinding, InSequencer.GetFocusedTemplateID()))
299     Если (UObject* Object = WeakObject.Get())
301       Вызывает this->ProcessKeyOperation(Object, Operations, InSequencer, InKeyTime, OutResults)
302       Завершает вызов без значения
308 Вызывает FKeyOperation::ApplyOperations(InKeyTime, Operations, ObjectBinding, InSequencer, OutResults)
```

<a id="sym-1064667"></a>

## UE::Sequencer::FRegisteredPropertyTrackEditor::ProcessKeyOperation

Source/Editor/MovieSceneTools/Private/TrackEditors/PropertyTrackEditors/RegisteredPropertyTrackEditor.cpp, строка 315 · function

```
void UE::Sequencer::FRegisteredPropertyTrackEditor::ProcessKeyOperation(UObject * Object,TArrayView<const UE::Sequencer::FKeySectionOperation> SectionsToKey,ISequencer & InSequencer,FFrameNumber KeyTime,TArray<UE::Sequencer::FAddKeyResult> * OutResults)
```

AST · строки 315–455

```
317 Объявляет — using namespace UE::MovieScene;
319 Объявляет — UMovieScenePropertyTrack* Track = nullptr;
321 Объявляет — FBuiltInComponentTypes* BuiltInComponents = FBuiltInComponentTypes::Get();
322 Объявляет — FMovieSceneSequenceID SequenceID = GetSequencer()->GetFocusedTemplateID();
323 Объявляет — const FMovieSceneRootEvaluationTemplateInstance& EvaluationTemplate = GetSequencer()->GetEvaluationTemplate();
324 Объявляет — UMovieSceneEntitySystemLinker* Linker = EvaluationTemplate.GetEntitySystemLinker();
326 Объявляет — TArray<FMovieSceneEntityID> Entities;
327 Перебор — for (const FKeySectionOperation& Operation : SectionsToKey)
329   Если (!Track)
331     Записывает в Track значение CastChecked<UMovieScenePropertyTrack>(Operation.Section->GetSectionObject()->GetOuter())
334   Объявляет — FMovieSceneEntityID EntityID = EvaluationTemplate.FindEntityFromOwner(Operation.Section->GetSectionObject(), 0, SequenceID);
335   Если (!EntityID)
337     Переходит к следующей итерации — continue;
341   Вызывает Linker->EntityManager.IterateImmediateChildren(EntityID, [Object, Linker, BuiltInComponents, &Entities](FMovieSceneEntityID ChildEntityID) { TOptionalComponentReader<UObject*> BoundObject = Linker->EntityManager.ReadComponent(ChildEntityID, BuiltInComponents->BoundObject); if (BoundObject && *BoundObject == Object) { Entities.Add(ChildEntityID); } } )
353 Если (!ensure(Track))
355   Завершает вызов без значения
358 Объявляет — TOptional<TPair<const FProperty*, UE::MovieScene::FSourcePropertyValue>> PropertyAndValue = FTrackInstancePropertyBindings::StaticPropertyAndValue(Object, Track->GetPropertyPath().ToString());
359 Если (!PropertyAndValue.IsSet())
361   Завершает вызов без значения
365 Вызывает Track->ProcessSourceValueForKeying(PropertyAndValue->Key, PropertyAndValue->Value)
367 Объявляет — const UE::MovieScene::FPropertyDefinition* PropertyDefinition = FindMatchingPropertyDefinition(PropertyAndValue->Key);
368 Если (!PropertyDefinition)
370   Завершает вызов без значения
373 Объявляет — UMovieSceneEntitySystemLinker* EntityLinker = EvaluationTemplate.GetEntitySystemLinker();
374 Объявляет — UMovieScenePropertyInstantiatorSystem* System = EntityLinker ? EntityLinker->FindSystem<UMovieScenePropertyInstantiatorSystem>() : nullptr;
377 Объявляет — FIntermediatePropertyValue CoercedValue = PropertyDefinition->Handler->CoercePropertyValue(*PropertyDefinition, *PropertyAndValue->Key, PropertyAndValue->Value);
380 Если (System && Entities.Num() != 0)
382   Объявляет — FDecompositionQuery Query;
383   Записывает в Query.Entities значение Entities
384   Записывает в Query.Object значение Object
385   Записывает в Query.bConvertFromSourceEntityIDs значение false
387   Объявляет — TGuardValue<FEntityManager*> DebugVizGuard(GEntityManagerForDebuggingVisualizers, &EntityLinker->EntityManager);
390   Объявляет — FPropertyRecomposerImpl Recomposer;
391   Записывает в Recomposer.OnGetPropertyInfo значение FOnGetPropertyRecomposerPropertyInfo::CreateUObject( System, &UMovieScenePropertyInstantiatorSystem::FindPropertyFromSource)
394   Записывает в CoercedValue значение MoveTemp(Recomposer.RecomposeBlendOperational(*PropertyDefinition, Query, CoercedValue).Values[0])
398 Объявляет — FUnpackedChannelValues UnpackedChannelValues;
399 Вызывает PropertyDefinition->Handler->UnpackChannels(*PropertyDefinition, *PropertyAndValue->Key, CoercedValue, UnpackedChannelValues)
401 Если (UnpackedChannelValues.GetValues().Num() == 0)
403   Завершает вызов без значения
406 Перебор — for (const FKeySectionOperation& Operation : SectionsToKey)
408   Объявляет — UMovieSceneSection* SectionObject = Operation.Section->GetSectionObject();
409   Если (!SectionObject)
411     Переходит к следующей итерации — continue;
414   Объявляет — FMovieSceneChannelProxy& ChannelProxy = SectionObject->GetChannelProxy();
417   Объявляет — TMap<FMovieSceneChannel*, int32> ChannelToIndex;
418   Цикл — for (int32 Index = 0; Index < UnpackedChannelValues.Num(); ++Index)
420     Если (FMovieSceneChannel* Channel = UnpackedChannelValues[Index]->RetrieveChannel(ChannelProxy))
422       Вызывает ChannelToIndex.Add(Channel, Index)
426   Цикл — for (int32 Index = 0; Index < Operation.KeyAreas.Num(); ++Index)
428     Объявляет — TSharedPtr<IKeyArea> KeyArea = Operation.KeyAreas[Index];
429     Объявляет — FMovieSceneChannel* Channel = KeyArea->ResolveChannel();
430     Если (!Channel)
432       Переходит к следующей итерации — continue;
435     Объявляет — const int32* UnpackedIndex = ChannelToIndex.Find(Channel);
436     Если (UnpackedIndex == nullptr || !SectionObject->TryModify())
438       Переходит к следующей итерации — continue;
441     Объявляет — EMovieSceneKeyInterpolation InterpolationMode = KeyArea->GetInterpolationMode(KeyTime, GetSequencer()->GetKeyInterpolation());
442     Вызывает UnpackedChannelValues[*UnpackedIndex]->AddKey(Channel, KeyTime, InterpolationMode)
444     Если (OutResults)
446       Объявляет — TArray<FKeyHandle> Handles;
447       Вызывает KeyArea->GetKeyHandles(Handles, TRange<FFrameNumber>(KeyTime))
448       Перебор — for (FKeyHandle Handle : Handles)
450         Вызывает OutResults->Add({ KeyArea, Handle })
```

<a id="sym-1064668"></a>

## UE::Sequencer::FRegisteredPropertyTrackEditor::ProcessKeyOperation::__anonf947d0d40402

Source/Editor/MovieSceneTools/Private/TrackEditors/PropertyTrackEditors/RegisteredPropertyTrackEditor.cpp, строка 343 · function

```
UE::Sequencer::FRegisteredPropertyTrackEditor::ProcessKeyOperation::__anonf947d0d40402(FMovieSceneEntityID ChildEntityID)
```

Лямбда AST · строки 343–349

```
342 Захват лямбды — [Object, Linker, BuiltInComponents, &Entities]
344 Объявляет — TOptionalComponentReader<UObject*> BoundObject = Linker->EntityManager.ReadComponent(ChildEntityID, BuiltInComponents->BoundObject);
345 Если (BoundObject && *BoundObject == Object)
347   Вызывает Entities.Add(ChildEntityID)
```

<a id="sym-1064669"></a>

## UE::Sequencer::FRegisteredPropertyTrackEditor::RecomposeValue

Source/Editor/MovieSceneTools/Private/TrackEditors/PropertyTrackEditors/RegisteredPropertyTrackEditor.cpp, строка 457 · function

```
UE::MovieScene::FIntermediatePropertyValue UE::Sequencer::FRegisteredPropertyTrackEditor::RecomposeValue(const UE::MovieScene::FPropertyDefinition & PropertyDefinition,ISequencer & Sequencer,const UE::MovieScene::FIntermediatePropertyValue & InCurrentValue,UObject * AnimatedObject,UMovieSceneSection * Section)
```

AST · строки 457–487

```
459 Объявляет — using namespace UE::MovieScene;
461 Объявляет — const FMovieSceneRootEvaluationTemplateInstance& EvaluationTemplate = Sequencer.GetEvaluationTemplate();
463 Объявляет — UMovieSceneEntitySystemLinker* EntityLinker = EvaluationTemplate.GetEntitySystemLinker();
464 Объявляет — TGuardValue<FEntityManager*> DebugVizGuard(GEntityManagerForDebuggingVisualizers, EntityLinker ? &EntityLinker->EntityManager : nullptr);
466 Объявляет — FMovieSceneEntityID EntityID = EvaluationTemplate.FindEntityFromOwner(Section, 0, Sequencer.GetFocusedTemplateID());
468 Если (EntityLinker && EntityID)
470   Объявляет — UMovieScenePropertyInstantiatorSystem* System = EntityLinker->FindSystem<UMovieScenePropertyInstantiatorSystem>();
471   Если (System)
473     Объявляет — FDecompositionQuery Query;
474     Записывает в Query.Entities значение MakeArrayView(&EntityID, 1)
475     Записывает в Query.Object значение AnimatedObject
477     Объявляет — FPropertyRecomposerImpl Recomposer;
479     Записывает в Recomposer.OnGetPropertyInfo значение FOnGetPropertyRecomposerPropertyInfo::CreateUObject( System, &UMovieScenePropertyInstantiatorSystem::FindPropertyFromSource)
482     Возвращает MoveTemp(Recomposer.RecomposeBlendOperational(PropertyDefinition, Query, InCurrentValue).Values[0])
486 Возвращает InCurrentValue.Copy()
```

<a id="sym-1064670"></a>

## FRotatorPropertyTrackEditor::CreateTrackEditor

Source/Editor/MovieSceneTools/Private/TrackEditors/PropertyTrackEditors/RotatorPropertyTrackEditor.cpp, строка 9 · function

```
TSharedRef<ISequencerTrackEditor> FRotatorPropertyTrackEditor::CreateTrackEditor(TSharedRef<ISequencer> InOwningSequencer)
```

AST · строки 9–12

```
11 Возвращает MakeShared<FRotatorPropertyTrackEditor>(InOwningSequencer)
```

<a id="sym-1064671"></a>

## FRotatorPropertyTrackEditor::GetDisplayName

Source/Editor/MovieSceneTools/Private/TrackEditors/PropertyTrackEditors/RotatorPropertyTrackEditor.cpp, строка 14 · function

```
FText FRotatorPropertyTrackEditor::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "RotatorPropertyTrackEditor_DisplayName", "Rotator Property". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14–17

```
16 Возвращает LOCTEXT("RotatorPropertyTrackEditor_DisplayName", "Rotator Property")
```

<a id="sym-1064672"></a>

## FRotatorPropertyTrackEditor::GenerateKeysFromPropertyChanged

Source/Editor/MovieSceneTools/Private/TrackEditors/PropertyTrackEditors/RotatorPropertyTrackEditor.cpp, строка 19 · function

```
void FRotatorPropertyTrackEditor::GenerateKeysFromPropertyChanged(const FPropertyChangedParams & InPropertyChangedParams,UMovieSceneSection * InSectionToKey,FGeneratedTrackKeys & OutGeneratedKeys)
```

AST · строки 19–48

```
21 Объявляет — using namespace UE::MovieScene;
23 Объявляет — const FPropertyPath& StructPath = InPropertyChangedParams.StructPathToKey;
25 Объявляет — const FName ChannelName = StructPath.GetNumProperties() != 0 ? StructPath.GetLeafMostProperty().Property->GetFName() : NAME_None;
29 Объявляет — const FRotator CurrentRotator = InPropertyChangedParams.GetPropertyValue<FRotator>();
31 Объявляет — const bool bKeyRoll = ChannelName == GET_MEMBER_NAME_CHECKED(FRotator, Roll) || ChannelName == NAME_None;
32 Объявляет — const bool bKeyPitch = ChannelName == GET_MEMBER_NAME_CHECKED(FRotator, Pitch) || ChannelName == NAME_None;
33 Объявляет — const bool bKeyYaw = ChannelName == GET_MEMBER_NAME_CHECKED(FRotator, Yaw) || ChannelName == NAME_None;
35 Объявляет — int32 ChannelIndex = 0;
37 Вызывает OutGeneratedKeys.Add(FMovieSceneChannelValueSetter::Create<FMovieSceneDoubleChannel>(ChannelIndex++ , CurrentRotator.Pitch , bKeyPitch))
41 Вызывает OutGeneratedKeys.Add(FMovieSceneChannelValueSetter::Create<FMovieSceneDoubleChannel>(ChannelIndex++ , CurrentRotator.Yaw , bKeyYaw))
45 Вызывает OutGeneratedKeys.Add(FMovieSceneChannelValueSetter::Create<FMovieSceneDoubleChannel>(ChannelIndex , CurrentRotator.Roll , bKeyRoll))
```

<a id="sym-1064673"></a>

## FRotatorPropertyTrackEditor::FRotatorPropertyTrackEditor

Source/Editor/MovieSceneTools/Private/TrackEditors/PropertyTrackEditors/RotatorPropertyTrackEditor.h, строка 17 · function

```
FRotatorPropertyTrackEditor::FRotatorPropertyTrackEditor(TSharedRef<ISequencer> InSequencer)
```

AST · строки 17–19

```
18 Инициализирует — : FPropertyTrackEditor(InSequencer, GetAnimatedPropertyTypes())
19 Пустое тело функции.
```

<a id="sym-1064674"></a>

## FRotatorPropertyTrackEditor::GetAnimatedPropertyTypes

Source/Editor/MovieSceneTools/Private/TrackEditors/PropertyTrackEditors/RotatorPropertyTrackEditor.h, строка 21 · function

```
TArray<FAnimatedPropertyKey,TInlineAllocator<1>> FRotatorPropertyTrackEditor::GetAnimatedPropertyTypes()
```

AST · строки 21–28

```
23 Возвращает TArray<FAnimatedPropertyKey, TInlineAllocator<1>>( { FAnimatedPropertyKey::FromStructType(NAME_Rotator) } )
```

<a id="sym-1064675"></a>

## FRotatorPropertyTrackEditor::CreateTrackEditor

Source/Editor/MovieSceneTools/Private/TrackEditors/PropertyTrackEditors/RotatorPropertyTrackEditor.h, строка 30 · prototype

```
TSharedRef<ISequencerTrackEditor> FRotatorPropertyTrackEditor::CreateTrackEditor(TSharedRef<ISequencer> InOwningSequencer)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064670)

<a id="sym-1064676"></a>

## FRotatorPropertyTrackEditor::GetDisplayName

Source/Editor/MovieSceneTools/Private/TrackEditors/PropertyTrackEditors/RotatorPropertyTrackEditor.h, строка 34 · prototype

```
FText FRotatorPropertyTrackEditor::GetDisplayName() const
```

[Разбор связанной реализации](symbols-1065.md#sym-1064671)

Комментарий исходника

```
~ Begin FPropertyTrackEditor
```

<a id="sym-1064677"></a>

## FRotatorPropertyTrackEditor::GenerateKeysFromPropertyChanged

Source/Editor/MovieSceneTools/Private/TrackEditors/PropertyTrackEditors/RotatorPropertyTrackEditor.h, строка 35 · prototype

```
void FRotatorPropertyTrackEditor::GenerateKeysFromPropertyChanged(const FPropertyChangedParams & InPropertyChangedParams,UMovieSceneSection * InSectionToKey,FGeneratedTrackKeys & OutGeneratedKeys)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064672)

<a id="sym-1064678"></a>

## FStringPropertyTrackEditor::CreateTrackEditor

Source/Editor/MovieSceneTools/Private/TrackEditors/PropertyTrackEditors/StringPropertyTrackEditor.cpp, строка 21 · function

```
TSharedRef<ISequencerTrackEditor> FStringPropertyTrackEditor::CreateTrackEditor(TSharedRef<ISequencer> OwningSequencer)
```

AST · строки 21–24

```
23 Возвращает MakeShareable(new FStringPropertyTrackEditor(OwningSequencer))
```

<a id="sym-1064679"></a>

## FStringPropertyTrackEditor::GetDisplayName

Source/Editor/MovieSceneTools/Private/TrackEditors/PropertyTrackEditors/StringPropertyTrackEditor.cpp, строка 26 · function

```
FText FStringPropertyTrackEditor::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "StringPropertyTrackEditor_DisplayName", "String Property". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–29

```
28 Возвращает LOCTEXT("StringPropertyTrackEditor_DisplayName", "String Property")
```

<a id="sym-1064680"></a>

## FStringPropertyTrackEditor::GenerateKeysFromPropertyChanged

Source/Editor/MovieSceneTools/Private/TrackEditors/PropertyTrackEditors/StringPropertyTrackEditor.cpp, строка 31 · function

```
void FStringPropertyTrackEditor::GenerateKeysFromPropertyChanged(const FPropertyChangedParams & PropertyChangedParams,UMovieSceneSection * SectionToKey,FGeneratedTrackKeys & OutGeneratedKeys)
```

AST · строки 31–35

```
33 Объявляет — FString KeyedValue = PropertyChangedParams.GetPropertyValue<FString>();
34 Вызывает OutGeneratedKeys.Add(FMovieSceneChannelValueSetter::Create<FMovieSceneStringChannel>(0, MoveTemp(KeyedValue), true))
```

<a id="sym-1064681"></a>

## FStringPropertyTrackEditor::FStringPropertyTrackEditor

Source/Editor/MovieSceneTools/Private/TrackEditors/PropertyTrackEditors/StringPropertyTrackEditor.h, строка 36 · function

```
FStringPropertyTrackEditor::FStringPropertyTrackEditor(TSharedRef<ISequencer> InSequencer)
```

AST · строки 36–38

```
37 Инициализирует — : FPropertyTrackEditor(InSequencer, GetAnimatedPropertyTypes())
38 Пустое тело функции.
```

<a id="sym-1064682"></a>

## FStringPropertyTrackEditor::GetAnimatedPropertyTypes

Source/Editor/MovieSceneTools/Private/TrackEditors/PropertyTrackEditors/StringPropertyTrackEditor.h, строка 43 · function

```
TArray<FAnimatedPropertyKey,TInlineAllocator<1>> FStringPropertyTrackEditor::GetAnimatedPropertyTypes()
```

AST · строки 43–46

```
45 Возвращает TArray<FAnimatedPropertyKey, TInlineAllocator<1>>({ FAnimatedPropertyKey::FromPropertyTypeName(NAME_StrProperty) })
```

<a id="sym-1064683"></a>

## FStringPropertyTrackEditor::CreateTrackEditor

Source/Editor/MovieSceneTools/Private/TrackEditors/PropertyTrackEditors/StringPropertyTrackEditor.h, строка 54 · prototype

```
TSharedRef<ISequencerTrackEditor> FStringPropertyTrackEditor::CreateTrackEditor(TSharedRef<ISequencer> OwningSequencer)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064678)

Комментарий исходника

```
Creates an instance of this class (called by a sequencer).

@param OwningSequencer The sequencer instance to be used by this tool
@return The new instance of this class
```

<a id="sym-1064684"></a>

## FStringPropertyTrackEditor::GetDisplayName

Source/Editor/MovieSceneTools/Private/TrackEditors/PropertyTrackEditors/StringPropertyTrackEditor.h, строка 59 · prototype

```
FText FStringPropertyTrackEditor::GetDisplayName() const
```

[Разбор связанной реализации](symbols-1065.md#sym-1064679)

Комментарий исходника

```
~ FPropertyTrackEditor interface
```

<a id="sym-1064685"></a>

## FStringPropertyTrackEditor::GenerateKeysFromPropertyChanged

Source/Editor/MovieSceneTools/Private/TrackEditors/PropertyTrackEditors/StringPropertyTrackEditor.h, строка 60 · prototype

```
void FStringPropertyTrackEditor::GenerateKeysFromPropertyChanged(const FPropertyChangedParams & PropertyChangedParams,UMovieSceneSection * SectionToKey,FGeneratedTrackKeys & OutGeneratedKeys)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064680)

<a id="sym-1064686"></a>

## FTextPropertyTrackEditor::CreateTrackEditor

Source/Editor/MovieSceneTools/Private/TrackEditors/PropertyTrackEditors/TextPropertyTrackEditor.cpp, строка 9 · function

```
TSharedRef<ISequencerTrackEditor> FTextPropertyTrackEditor::CreateTrackEditor(TSharedRef<ISequencer> OwningSequencer)
```

AST · строки 9–12

```
11 Возвращает MakeShared<FTextPropertyTrackEditor>(OwningSequencer)
```

<a id="sym-1064687"></a>

## FTextPropertyTrackEditor::GenerateKeysFromPropertyChanged

Source/Editor/MovieSceneTools/Private/TrackEditors/PropertyTrackEditors/TextPropertyTrackEditor.cpp, строка 14 · function

```
void FTextPropertyTrackEditor::GenerateKeysFromPropertyChanged(const FPropertyChangedParams & PropertyChangedParams,UMovieSceneSection * SectionToKey,FGeneratedTrackKeys & OutGeneratedKeys)
```

AST · строки 14–26

```
18 Объявляет — const FTextProperty* TextProperty = CastField<const FTextProperty>(PropertyChangedParams.PropertyPath.GetLeafMostProperty().Property.Get());
19 Если (!TextProperty)
21   Завершает вызов без значения
24 Объявляет — FText TextPropertyValue = PropertyChangedParams.GetPropertyValue<FText>();
25 Вызывает OutGeneratedKeys.Add(FMovieSceneChannelValueSetter::Create<FMovieSceneTextChannel>(0, MoveTemp(TextPropertyValue), true))
```

<a id="sym-1064688"></a>

## FTextPropertyTrackEditor::FTextPropertyTrackEditor

Source/Editor/MovieSceneTools/Private/TrackEditors/PropertyTrackEditors/TextPropertyTrackEditor.h, строка 16 · function

```
FTextPropertyTrackEditor::FTextPropertyTrackEditor(TSharedRef<ISequencer> InSequencer)
```

AST · строки 16–19

```
17 Инициализирует — : FPropertyTrackEditor(InSequencer, GetAnimatedPropertyTypes())
18 Пустое тело функции.
```

<a id="sym-1064689"></a>

## FTextPropertyTrackEditor::GetAnimatedPropertyTypes

Source/Editor/MovieSceneTools/Private/TrackEditors/PropertyTrackEditors/TextPropertyTrackEditor.h, строка 22 · function

```
TArray<FAnimatedPropertyKey,TInlineAllocator<1>> FTextPropertyTrackEditor::GetAnimatedPropertyTypes()
```

AST · строки 22–25

```
24 Возвращает TArray<FAnimatedPropertyKey, TInlineAllocator<1>>({ FAnimatedPropertyKey::FromPropertyTypeName(NAME_TextProperty) })
```

<a id="sym-1064690"></a>

## FTextPropertyTrackEditor::CreateTrackEditor

Source/Editor/MovieSceneTools/Private/TrackEditors/PropertyTrackEditors/TextPropertyTrackEditor.h, строка 32 · prototype

```
TSharedRef<ISequencerTrackEditor> FTextPropertyTrackEditor::CreateTrackEditor(TSharedRef<ISequencer> OwningSequencer)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064686)

Комментарий исходника

```
Creates an instance of this class (called by a sequencer).
@param OwningSequencer The sequencer instance to be used by this tool
@return The new instance of this class
```

<a id="sym-1064691"></a>

## FTextPropertyTrackEditor::GenerateKeysFromPropertyChanged

Source/Editor/MovieSceneTools/Private/TrackEditors/PropertyTrackEditors/TextPropertyTrackEditor.h, строка 36 · prototype

```
void FTextPropertyTrackEditor::GenerateKeysFromPropertyChanged(const FPropertyChangedParams & PropertyChangedParams,UMovieSceneSection * SectionToKey,FGeneratedTrackKeys & OutGeneratedKeys)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064687)

Комментарий исходника

```
~ Begin FPropertyTrackEditor
```

<a id="sym-1064692"></a>

## FVisibilityPropertyTrackEditor::CreateTrackEditor

Source/Editor/MovieSceneTools/Private/TrackEditors/PropertyTrackEditors/VisibilityPropertyTrackEditor.cpp, строка 19 · function

```
TSharedRef<ISequencerTrackEditor> FVisibilityPropertyTrackEditor::CreateTrackEditor(TSharedRef<ISequencer> OwningSequencer)
```

AST · строки 19–22

```
21 Возвращает MakeShareable(new FVisibilityPropertyTrackEditor(OwningSequencer))
```

<a id="sym-1064693"></a>

## FVisibilityPropertyTrackEditor::GetDisplayName

Source/Editor/MovieSceneTools/Private/TrackEditors/PropertyTrackEditors/VisibilityPropertyTrackEditor.cpp, строка 24 · function

```
FText FVisibilityPropertyTrackEditor::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "VisibilityPropertyTrackEditor_DisplayName", "Visibility Property". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–27

```
26 Возвращает LOCTEXT("VisibilityPropertyTrackEditor_DisplayName", "Visibility Property")
```

<a id="sym-1064694"></a>

## FVisibilityPropertyTrackEditor::MakeSectionInterface

Source/Editor/MovieSceneTools/Private/TrackEditors/PropertyTrackEditors/VisibilityPropertyTrackEditor.cpp, строка 29 · function

```
TSharedRef<ISequencerSection> FVisibilityPropertyTrackEditor::MakeSectionInterface(UMovieSceneSection & SectionObject,UMovieSceneTrack & Track,FGuid ObjectBinding)
```

AST · строки 29–32

```
31 Возвращает MakeShared<FBoolPropertySection>(SectionObject)
```

<a id="sym-1064695"></a>

## FVisibilityPropertyTrackEditor::GenerateKeysFromPropertyChanged

Source/Editor/MovieSceneTools/Private/TrackEditors/PropertyTrackEditors/VisibilityPropertyTrackEditor.cpp, строка 35 · function

```
void FVisibilityPropertyTrackEditor::GenerateKeysFromPropertyChanged(const FPropertyChangedParams & PropertyChangedParams,UMovieSceneSection * SectionToKey,FGeneratedTrackKeys & OutGeneratedKeys)
```

AST · строки 35–40

```
38 Объявляет — bool KeyedValue = !PropertyChangedParams.GetPropertyValue<bool>();
39 Вызывает OutGeneratedKeys.Add(FMovieSceneChannelValueSetter::Create<FMovieSceneBoolChannel>(0, KeyedValue, true))
```

<a id="sym-1064696"></a>

## FVisibilityPropertyTrackEditor::FVisibilityPropertyTrackEditor

Source/Editor/MovieSceneTools/Private/TrackEditors/PropertyTrackEditors/VisibilityPropertyTrackEditor.h, строка 37 · function

```
FVisibilityPropertyTrackEditor::FVisibilityPropertyTrackEditor(TSharedRef<ISequencer> InSequencer)
```

AST · строки 37–39

```
38 Инициализирует — : FPropertyTrackEditor(InSequencer)
39 Пустое тело функции.
```

<a id="sym-1064697"></a>

## FVisibilityPropertyTrackEditor::CreateTrackEditor

Source/Editor/MovieSceneTools/Private/TrackEditors/PropertyTrackEditors/VisibilityPropertyTrackEditor.h, строка 47 · prototype

```
TSharedRef<ISequencerTrackEditor> FVisibilityPropertyTrackEditor::CreateTrackEditor(TSharedRef<ISequencer> OwningSequencer)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064692)

Комментарий исходника

```
Creates an instance of this class.  Called by a sequencer 

@param OwningSequencer The sequencer instance to be used by this tool
@return The new instance of this class
```

<a id="sym-1064698"></a>

## FVisibilityPropertyTrackEditor::GetDisplayName

Source/Editor/MovieSceneTools/Private/TrackEditors/PropertyTrackEditors/VisibilityPropertyTrackEditor.h, строка 53 · prototype

```
FText FVisibilityPropertyTrackEditor::GetDisplayName() const
```

[Разбор связанной реализации](symbols-1065.md#sym-1064693)

<a id="sym-1064699"></a>

## FVisibilityPropertyTrackEditor::MakeSectionInterface

Source/Editor/MovieSceneTools/Private/TrackEditors/PropertyTrackEditors/VisibilityPropertyTrackEditor.h, строка 54 · prototype

```
TSharedRef<ISequencerSection> FVisibilityPropertyTrackEditor::MakeSectionInterface(UMovieSceneSection & SectionObject,UMovieSceneTrack & Track,FGuid ObjectBinding)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064694)

<a id="sym-1064700"></a>

## FVisibilityPropertyTrackEditor::GenerateKeysFromPropertyChanged

Source/Editor/MovieSceneTools/Private/TrackEditors/PropertyTrackEditors/VisibilityPropertyTrackEditor.h, строка 55 · prototype

```
void FVisibilityPropertyTrackEditor::GenerateKeysFromPropertyChanged(const FPropertyChangedParams & PropertyChangedParams,UMovieSceneSection * SectionToKey,FGeneratedTrackKeys & OutGeneratedKeys)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064695)

<a id="sym-1064701"></a>

## FVisibilityPropertyTrackEditor::ForCustomizedUseOnly

Source/Editor/MovieSceneTools/Private/TrackEditors/PropertyTrackEditors/VisibilityPropertyTrackEditor.h, строка 56 · function

```
bool FVisibilityPropertyTrackEditor::ForCustomizedUseOnly()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 56–56

```
56 Возвращает true
```

<a id="sym-1064702"></a>

## FSkeletalAnimationTrackEditor::FSkeletalAnimationTrackEditor

Source/Editor/MovieSceneTools/Private/TrackEditors/SkeletalAnimationTrackEditor.cpp, строка 28 · function

```
FSkeletalAnimationTrackEditor::FSkeletalAnimationTrackEditor(TSharedRef<ISequencer> InSequencer)
```

AST · строки 28–31

```
29 Инициализирует — : UE::Sequencer::FCommonAnimationTrackEditor(InSequencer)
30 Пустое тело функции.
```

<a id="sym-1064703"></a>

## FSkeletalAnimationTrackEditor::CreateTrackEditor

Source/Editor/MovieSceneTools/Private/TrackEditors/SkeletalAnimationTrackEditor.cpp, строка 33 · function

```
TSharedRef<ISequencerTrackEditor> FSkeletalAnimationTrackEditor::CreateTrackEditor(TSharedRef<ISequencer> InSequencer)
```

AST · строки 33–36

```
35 Возвращает MakeShared<FSkeletalAnimationTrackEditor>(InSequencer)
```

<a id="sym-1064704"></a>

## FSkeletalAnimationTrackEditor::OnInitialize

Source/Editor/MovieSceneTools/Private/TrackEditors/SkeletalAnimationTrackEditor.cpp, строка 38 · function

```
void FSkeletalAnimationTrackEditor::OnInitialize()
```

AST · строки 38–45

```
40 Вызывает FCoreUObjectDelegates::OnObjectPropertyChanged.AddRaw(this, &FSkeletalAnimationTrackEditor::OnPostPropertyChanged)
41 Вызывает FCommonAnimationTrackEditor::OnInitialize()
44 Вызывает IModularFeatures::Get().RegisterModularFeature(IMovieSceneAnimMixerItemMenuProvider::GetModularFeatureName(), this)
```

<a id="sym-1064705"></a>

## FSkeletalAnimationTrackEditor::OnRelease

Source/Editor/MovieSceneTools/Private/TrackEditors/SkeletalAnimationTrackEditor.cpp, строка 47 · function

```
void FSkeletalAnimationTrackEditor::OnRelease()
```

AST · строки 47–54

```
50 Вызывает IModularFeatures::Get().UnregisterModularFeature(IMovieSceneAnimMixerItemMenuProvider::GetModularFeatureName(), this)
52 Вызывает FCoreUObjectDelegates::OnObjectPropertyChanged.RemoveAll(this)
53 Вызывает FCommonAnimationTrackEditor::OnRelease()
```

<a id="sym-1064706"></a>

## FSkeletalAnimationTrackEditor::GetHandledMixerItemClass

Source/Editor/MovieSceneTools/Private/TrackEditors/SkeletalAnimationTrackEditor.cpp, строка 56 · function

```
const UClass * FSkeletalAnimationTrackEditor::GetHandledMixerItemClass() const
```

Возвращает результат UMovieSceneSkeletalAnimationSection::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 56–59

```
58 Возвращает UMovieSceneSkeletalAnimationSection::StaticClass()
```

<a id="sym-1064707"></a>

## FSkeletalAnimationTrackEditor::PopulateAddMixerItemMenu

Source/Editor/MovieSceneTools/Private/TrackEditors/SkeletalAnimationTrackEditor.cpp, строка 61 · function

```
void FSkeletalAnimationTrackEditor::PopulateAddMixerItemMenu(FMenuBuilder & MenuBuilder,TArray<FGuid> ObjectBindings,UMovieSceneTrack * Track,TSharedPtr<ISequencer> Sequencer,int32 RowIndex)
```

AST · строки 61–71

```
63 Если (ObjectBindings.Num() > 0 && Sequencer.IsValid())
65   Объявляет — USkeleton* Skeleton = AcquireSkeletonFromObjectGuid(ObjectBindings[0], Sequencer);
66   Если (Skeleton)
68     Вызывает AddAnimationSubMenu(MenuBuilder, ObjectBindings, Skeleton, Track, RowIndex)
```

<a id="sym-1064708"></a>

## FSkeletalAnimationTrackEditor::BuildObjectBindingContextMenu

Source/Editor/MovieSceneTools/Private/TrackEditors/SkeletalAnimationTrackEditor.cpp, строка 73 · function

```
void FSkeletalAnimationTrackEditor::BuildObjectBindingContextMenu(FMenuBuilder & MenuBuilder,const TArray<FGuid> & ObjectBindings,const UClass * ObjectClass)
```

AST · строки 73–82

```
76 Объявляет — const bool bAnimationMixerEnabled = FModuleManager::Get().IsModuleLoaded(TEXT("MovieSceneAnimMixerEditor"));
78 Если (bAnimationMixerEnabled == false)
80   Вызывает FCommonAnimationTrackEditor::BuildObjectBindingContextMenu(MenuBuilder, ObjectBindings, ObjectClass)
```

<a id="sym-1064709"></a>

## FSkeletalAnimationTrackEditor::BuildObjectBindingColumnWidgets

Source/Editor/MovieSceneTools/Private/TrackEditors/SkeletalAnimationTrackEditor.cpp, строка 85 · function

```
void FSkeletalAnimationTrackEditor::BuildObjectBindingColumnWidgets(TFunctionRef<TSharedRef<SHorizontalBox> ()> GetEditBox,const UE::Sequencer::TViewModelPtr<UE::Sequencer::FObjectBindingModel> & ObjectBinding,const UE::Sequencer::FCreateOutlinerViewParams & InParams,const FName & InColumnName)
```

AST · строки 85–98

```
92 Объявляет — const bool bAnimationMixerEnabled = FModuleManager::Get().IsModuleLoaded(TEXT("MovieSceneAnimMixerEditor"));
94 Если (bAnimationMixerEnabled == false)
96   Вызывает FCommonAnimationTrackEditor::BuildObjectBindingColumnWidgets(GetEditBox, ObjectBinding, InParams, InColumnName)
```

<a id="sym-1064710"></a>

## FSkeletalAnimationTrackEditor::PopulateObjectBindingAnimationMenu

Source/Editor/MovieSceneTools/Private/TrackEditors/SkeletalAnimationTrackEditor.cpp, строка 100 · function

```
void FSkeletalAnimationTrackEditor::PopulateObjectBindingAnimationMenu(FMenuBuilder & MenuBuilder,const TArray<FGuid> & ObjectBindings,const UClass * ObjectClass,bool bIsInsideSubmenu)
```

AST · строки 100–145

```
102 Если (!ObjectClass || (!ObjectClass->IsChildOf(USkeletalMeshComponent::StaticClass()) && !ObjectClass->IsChildOf(AActor::StaticClass()) && !ObjectClass->IsChildOf(UChildActorComponent::StaticClass())))
104   Завершает вызов без значения
107 Объявляет — USkeleton* Skeleton = AcquireSkeletonFromObjectGuid(ObjectBindings[0], GetSequencer());
109 Если (Skeleton)
112   Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
115   Объявляет — TArray<FAssetData> AssetDataList;
116   Вызывает AssetRegistryModule.Get().GetAssetsByClass(UAnimSequenceBase::StaticClass()->GetClassPathName(), AssetDataList, true)
118   Если (AssetDataList.Num())
120     Объявляет — UMovieSceneTrack* Track = nullptr;
122     Если (bIsInsideSubmenu)
125       Вызывает MenuBuilder.BeginSection(NAME_None, LOCTEXT("AnimationSectionHeader", "Animation"))
127       Вызывает AddAnimationSubMenu(MenuBuilder, ObjectBindings, Skeleton, Track, INDEX_NONE)
129       Вызывает MenuBuilder.EndSection()
131     Иначе
134       Вызывает MenuBuilder.AddSubMenu( LOCTEXT("AddAnimationSubMenu", "Animation"), LOCTEXT("AddAnimationSubMenuTooltip", "Adds an animation track."), FNewMenuDelegate::CreateLambda([this, ObjectBindings, Skeleton, Track](FMenuBuilder& SubMenuBuilder) { AddAnimationSubMenu(SubMenuBuilder, ObjectBindings, Skeleton, Track, INDEX_NONE); }) )
```

<a id="sym-1064711"></a>

## FSkeletalAnimationTrackEditor::PopulateObjectBindingAnimationMenu::__anon7ecd26d30102

Source/Editor/MovieSceneTools/Private/TrackEditors/SkeletalAnimationTrackEditor.cpp, строка 138 · function

```
FSkeletalAnimationTrackEditor::PopulateObjectBindingAnimationMenu::__anon7ecd26d30102(FMenuBuilder& SubMenuBuilder)
```

Лямбда AST · строки 138–140

```
137 Захват лямбды — [this, ObjectBindings, Skeleton, Track]
139 Вызывает AddAnimationSubMenu(SubMenuBuilder, ObjectBindings, Skeleton, Track, INDEX_NONE)
```

<a id="sym-1064712"></a>

## FSkeletalAnimationTrackEditor::SupportsSequence

Source/Editor/MovieSceneTools/Private/TrackEditors/SkeletalAnimationTrackEditor.cpp, строка 147 · function

```
bool FSkeletalAnimationTrackEditor::SupportsSequence(UMovieSceneSequence * InSequence) const
```

AST · строки 147–151

```
149 Объявляет — ETrackSupport TrackSupported = InSequence ? InSequence->IsTrackSupported(UMovieSceneSkeletalAnimationTrack::StaticClass()) : ETrackSupport::NotSupported;
150 Возвращает TrackSupported == ETrackSupport::Supported
```

<a id="sym-1064713"></a>

## FSkeletalAnimationTrackEditor::SupportsType

Source/Editor/MovieSceneTools/Private/TrackEditors/SkeletalAnimationTrackEditor.cpp, строка 153 · function

```
bool FSkeletalAnimationTrackEditor::SupportsType(TSubclassOf<UMovieSceneTrack> Type) const
```

AST · строки 153–156

```
155 Возвращает Type == UMovieSceneSkeletalAnimationTrack::StaticClass()
```

<a id="sym-1064714"></a>

## FSkeletalAnimationTrackEditor::OnPostPropertyChanged

Source/Editor/MovieSceneTools/Private/TrackEditors/SkeletalAnimationTrackEditor.cpp, строка 158 · function

```
void FSkeletalAnimationTrackEditor::OnPostPropertyChanged(UObject * InObject,FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 158–198

```
160 Если (UE::Sequencer::SkeletalAnimationEditorConstants::CVarEvaluateSkeletalMeshOnPropertyChange->GetBool())
162   Объявляет — FProperty* MemberPropertyThatChanged = InPropertyChangedEvent.MemberProperty;
163   Объявляет — const FName MemberPropertyName = MemberPropertyThatChanged != NULL ? MemberPropertyThatChanged->GetFName() : NAME_None;
164   Если (MemberPropertyName == USceneComponent::GetRelativeLocationPropertyName() || MemberPropertyName == USceneComponent::GetRelativeRotationPropertyName() || MemberPropertyName == USceneComponent::GetRelativeScale3DPropertyName())
168     Завершает вызов без значения
171   Объявляет — const TSharedPtr<ISequencer> SequencerPtr = GetSequencer();
172   Если (!SequencerPtr)
174     Завершает вызов без значения
178   Объявляет — const bool bCreateIfMissing = false;
179   Объявляет — FFindOrCreateHandleResult ObjectHandleResult = FindOrCreateHandleToObject(InObject, bCreateIfMissing);
180   Объявляет — FGuid ObjectHandle = ObjectHandleResult.Handle;
182   Объявляет — bool bTrackFound = ObjectHandle.IsValid() ? FindOrCreateTrackForObject(ObjectHandle, UMovieSceneSkeletalAnimationTrack::StaticClass(), NAME_None, bCreateIfMissing).Track != nullptr : false;
185   Если (!bTrackFound && !InObject->IsA<AActor>())
187     Записывает в ObjectHandleResult значение FindOrCreateHandleToObject(InObject->GetTypedOuter<AActor>(), bCreateIfMissing)
188     Записывает в ObjectHandle значение ObjectHandleResult.Handle
190     Записывает в bTrackFound значение ObjectHandle.IsValid() ? FindOrCreateTrackForObject(ObjectHandle, UMovieSceneSkeletalAnimationTrack::StaticClass(), NAME_None, bCreateIfMissing).Track != nullptr : false
193   Если (bTrackFound)
195     Вызывает SequencerPtr->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::TrackValueChanged)
```

<a id="sym-1064715"></a>

## FSkeletalAnimationTrackEditor::GetTrackClass

Source/Editor/MovieSceneTools/Private/TrackEditors/SkeletalAnimationTrackEditor.cpp, строка 200 · function

```
TSubclassOf<UMovieSceneCommonAnimationTrack> FSkeletalAnimationTrackEditor::GetTrackClass() const
```

Возвращает результат UMovieSceneSkeletalAnimationTrack::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 200–203

```
202 Возвращает UMovieSceneSkeletalAnimationTrack::StaticClass()
```

<a id="sym-1064716"></a>

## FSkeletalAnimationTrackEditor::BuildTrackContextMenu_Internal

Source/Editor/MovieSceneTools/Private/TrackEditors/SkeletalAnimationTrackEditor.cpp, строка 205 · function

```
void FSkeletalAnimationTrackEditor::BuildTrackContextMenu_Internal(FMenuBuilder & MenuBuilder,UMovieSceneTrack * Track,const bool bAddSeparatorAtEnd)
```

AST · строки 205–338

```
208 Объявляет — UMovieSceneSkeletalAnimationTrack* SkeletalAnimationTrack = Cast<UMovieSceneSkeletalAnimationTrack>(Track);
232 Вызывает MenuBuilder.BeginSection(NAME_None, LOCTEXT("SkelAnimRootMOtion", "Root Motion"))
234 Вызывает MenuBuilder.AddMenuEntry( NSLOCTEXT("Sequencer", "BlendFirstChildOfRoot", "Blend First Child Of Root"), NSLOCTEXT("Sequencer", "BlendFirstChildOfRootTooltip", "If True, do not blend and match the root bones but instead the first child bone of the root. Toggle this on when the matched sequences in the track have no motion on the root."), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this, SkeletalAnimationTrack]() -> void { SkeletalAnimationTrack->bBlendFirstChildOfRoot = SkeletalAnimationTrack->bBlendFirstChildOfRoot ? false : true; SkeletalAnimationTrack->SetRootMotionsDirty(); if (const TSharedPtr<ISequencer> SequencerPtr = GetSequencer()) { SequencerPtr->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::TrackValueChanged); } }), FCanExecuteAction::CreateLambda([this, SkeletalAnimationTrack]() -> bool { return SkeletalAnimationTrack != nullptr; }), FIsActionChecked::CreateLambda([this, SkeletalAnimationTrack]() -> bool { return SkeletalAnimationTrack != nullptr && SkeletalAnimationTrack->bBlendFirstChildOfRoot; })), NAME_None, EUserInterfaceActionType::ToggleButton )
261 Вызывает MenuBuilder.AddMenuEntry( NSLOCTEXT("Sequencer", "ShowRootMotionTrails", "Show Root Motion Trail"), NSLOCTEXT("Sequencer", "ShowRootMotionTrailsTooltip", "Show the Root Motion Trail for all Animation Clips."), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this, SkeletalAnimationTrack]() -> void { SkeletalAnimationTrack->ToggleShowRootMotionTrail(); if (const TSharedPtr<ISequencer> SequencerPtr = GetSequencer()) { SequencerPtr->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::TrackValueChanged); } }), FCanExecuteAction::CreateLambda([this, SkeletalAnimationTrack]()->bool { if (const TSharedPtr<ISequencer> SequencerPtr = GetSequencer()) { return SkeletalAnimationTrack != nullptr; } return false; }), FIsActionChecked::CreateLambda([this, SkeletalAnimationTrack]()->bool { return SkeletalAnimationTrack != nullptr && SkeletalAnimationTrack->bShowRootMotionTrail; })), NAME_None, EUserInterfaceActionType::ToggleButton )
291 Вызывает MenuBuilder.AddMenuEntry( NSLOCTEXT("Sequencer", "SwapRootBoneNone", "Swap Root Bone None"), NSLOCTEXT("Sequencer", "SwapRootBoneNoneTooltip", "Do not swap root bone for all sections."), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([SkeletalAnimationTrack]()->void { SkeletalAnimationTrack->SetSwapRootBone(ESwapRootBone::SwapRootBone_None); }), FCanExecuteAction::CreateLambda([SkeletalAnimationTrack]()->bool { return SkeletalAnimationTrack != nullptr; }), FIsActionChecked::CreateLambda([SkeletalAnimationTrack]()->bool { return SkeletalAnimationTrack != nullptr && SkeletalAnimationTrack->SwapRootBone == ESwapRootBone::SwapRootBone_None; })), NAME_None, EUserInterfaceActionType::RadioButton )
305 Вызывает MenuBuilder.AddMenuEntry( NSLOCTEXT("Sequencer", "SwapRootBoneActor", "Swap Root Bone Actor"), NSLOCTEXT("Sequencer", "SwapRootBoneActorTooltip", "Swap root bone on root actor component for all sections."), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([SkeletalAnimationTrack]()->void { SkeletalAnimationTrack->SetSwapRootBone(ESwapRootBone::SwapRootBone_Actor); }), FCanExecuteAction::CreateLambda([SkeletalAnimationTrack]()->bool { return SkeletalAnimationTrack != nullptr; }), FIsActionChecked::CreateLambda([SkeletalAnimationTrack]()->bool { return SkeletalAnimationTrack != nullptr && SkeletalAnimationTrack->SwapRootBone == ESwapRootBone::SwapRootBone_Actor; })), NAME_None, EUserInterfaceActionType::RadioButton )
318 Вызывает MenuBuilder.AddMenuEntry( NSLOCTEXT("Sequencer", "SwapRootBoneComponent", "Swap Root Bone Component"), NSLOCTEXT("Sequencer", "SwapRootBoneComponentTooltip", "Swap root bone on current component for all sections."), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([SkeletalAnimationTrack]()->void { SkeletalAnimationTrack->SetSwapRootBone(ESwapRootBone::SwapRootBone_Component); }), FCanExecuteAction::CreateLambda([SkeletalAnimationTrack]()->bool { return SkeletalAnimationTrack != nullptr; }), FIsActionChecked::CreateLambda([SkeletalAnimationTrack]()->bool { return SkeletalAnimationTrack != nullptr && SkeletalAnimationTrack->SwapRootBone == ESwapRootBone::SwapRootBone_Component; })), NAME_None, EUserInterfaceActionType::RadioButton )
332 Вызывает MenuBuilder.EndSection()
334 Если (bAddSeparatorAtEnd)
336   Вызывает MenuBuilder.AddSeparator()
```

<a id="sym-1064717"></a>

## FSkeletalAnimationTrackEditor::BuildTrackContextMenu_Internal::__anon7ecd26d30202

Source/Editor/MovieSceneTools/Private/TrackEditors/SkeletalAnimationTrackEditor.cpp, строка 240 · function

```
void FSkeletalAnimationTrackEditor::BuildTrackContextMenu_Internal::__anon7ecd26d30202()
```

Лямбда AST · строки 240–248

```
239 Захват лямбды — [this, SkeletalAnimationTrack]
241 Записывает в SkeletalAnimationTrack->bBlendFirstChildOfRoot значение SkeletalAnimationTrack->bBlendFirstChildOfRoot ? false : true
242 Вызывает SkeletalAnimationTrack->SetRootMotionsDirty()
244 Если (const TSharedPtr<ISequencer> SequencerPtr = GetSequencer())
246   Вызывает SequencerPtr->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::TrackValueChanged)
```

<a id="sym-1064718"></a>

## FSkeletalAnimationTrackEditor::BuildTrackContextMenu_Internal::__anon7ecd26d30302

Source/Editor/MovieSceneTools/Private/TrackEditors/SkeletalAnimationTrackEditor.cpp, строка 250 · function

```
bool FSkeletalAnimationTrackEditor::BuildTrackContextMenu_Internal::__anon7ecd26d30302()
```

Лямбда AST · строки 250–252

```
249 Захват лямбды — [this, SkeletalAnimationTrack]
251 Возвращает SkeletalAnimationTrack != nullptr
```

<a id="sym-1064719"></a>

## FSkeletalAnimationTrackEditor::BuildTrackContextMenu_Internal::__anon7ecd26d30402

Source/Editor/MovieSceneTools/Private/TrackEditors/SkeletalAnimationTrackEditor.cpp, строка 254 · function

```
bool FSkeletalAnimationTrackEditor::BuildTrackContextMenu_Internal::__anon7ecd26d30402()
```

Лямбда AST · строки 254–256

```
253 Захват лямбды — [this, SkeletalAnimationTrack]
255 Возвращает SkeletalAnimationTrack != nullptr && SkeletalAnimationTrack->bBlendFirstChildOfRoot
```

<a id="sym-1064720"></a>

## FSkeletalAnimationTrackEditor::BuildTrackContextMenu_Internal::__anon7ecd26d30502

Source/Editor/MovieSceneTools/Private/TrackEditors/SkeletalAnimationTrackEditor.cpp, строка 267 · function

```
void FSkeletalAnimationTrackEditor::BuildTrackContextMenu_Internal::__anon7ecd26d30502()
```

Лямбда AST · строки 267–274

```
266 Захват лямбды — [this, SkeletalAnimationTrack]
268 Вызывает SkeletalAnimationTrack->ToggleShowRootMotionTrail()
270 Если (const TSharedPtr<ISequencer> SequencerPtr = GetSequencer())
272   Вызывает SequencerPtr->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::TrackValueChanged)
```

<a id="sym-1064721"></a>

## FSkeletalAnimationTrackEditor::BuildTrackContextMenu_Internal::__anon7ecd26d30602

Source/Editor/MovieSceneTools/Private/TrackEditors/SkeletalAnimationTrackEditor.cpp, строка 276 · function

```
bool FSkeletalAnimationTrackEditor::BuildTrackContextMenu_Internal::__anon7ecd26d30602()
```

Лямбда AST · строки 276–282

```
275 Захват лямбды — [this, SkeletalAnimationTrack]
277 Если (const TSharedPtr<ISequencer> SequencerPtr = GetSequencer())
279   Возвращает SkeletalAnimationTrack != nullptr
281 Возвращает false
```

<a id="sym-1064722"></a>

## FSkeletalAnimationTrackEditor::BuildTrackContextMenu_Internal::__anon7ecd26d30702

Source/Editor/MovieSceneTools/Private/TrackEditors/SkeletalAnimationTrackEditor.cpp, строка 284 · function

```
bool FSkeletalAnimationTrackEditor::BuildTrackContextMenu_Internal::__anon7ecd26d30702()
```

Лямбда AST · строки 284–286

```
283 Захват лямбды — [this, SkeletalAnimationTrack]
285 Возвращает SkeletalAnimationTrack != nullptr && SkeletalAnimationTrack->bShowRootMotionTrail
```

<a id="sym-1064723"></a>

## FSkeletalAnimationTrackEditor::BuildTrackContextMenu_Internal::__anon7ecd26d30802

Source/Editor/MovieSceneTools/Private/TrackEditors/SkeletalAnimationTrackEditor.cpp, строка 296 · function

```
void FSkeletalAnimationTrackEditor::BuildTrackContextMenu_Internal::__anon7ecd26d30802()
```

Лямбда AST · строки 296–298

```
296 Захват лямбды — [SkeletalAnimationTrack]
297 Вызывает SkeletalAnimationTrack->SetSwapRootBone(ESwapRootBone::SwapRootBone_None)
```

<a id="sym-1064724"></a>

## FSkeletalAnimationTrackEditor::BuildTrackContextMenu_Internal::__anon7ecd26d30902

Source/Editor/MovieSceneTools/Private/TrackEditors/SkeletalAnimationTrackEditor.cpp, строка 299 · function

```
bool FSkeletalAnimationTrackEditor::BuildTrackContextMenu_Internal::__anon7ecd26d30902()
```

Лямбда AST · строки 299–299

```
299 Захват лямбды — [SkeletalAnimationTrack]
299 Возвращает SkeletalAnimationTrack != nullptr
```

<a id="sym-1064725"></a>

## FSkeletalAnimationTrackEditor::BuildTrackContextMenu_Internal::__anon7ecd26d30a02

Source/Editor/MovieSceneTools/Private/TrackEditors/SkeletalAnimationTrackEditor.cpp, строка 300 · function

```
bool FSkeletalAnimationTrackEditor::BuildTrackContextMenu_Internal::__anon7ecd26d30a02()
```

Лямбда AST · строки 300–300

```
300 Захват лямбды — [SkeletalAnimationTrack]
300 Возвращает SkeletalAnimationTrack != nullptr && SkeletalAnimationTrack->SwapRootBone == ESwapRootBone::SwapRootBone_None
```

<a id="sym-1064726"></a>

## FSkeletalAnimationTrackEditor::BuildTrackContextMenu_Internal::__anon7ecd26d30b02

Source/Editor/MovieSceneTools/Private/TrackEditors/SkeletalAnimationTrackEditor.cpp, строка 310 · function

```
void FSkeletalAnimationTrackEditor::BuildTrackContextMenu_Internal::__anon7ecd26d30b02()
```

Лямбда AST · строки 310–312

```
310 Захват лямбды — [SkeletalAnimationTrack]
311 Вызывает SkeletalAnimationTrack->SetSwapRootBone(ESwapRootBone::SwapRootBone_Actor)
```

<a id="sym-1064727"></a>

## FSkeletalAnimationTrackEditor::BuildTrackContextMenu_Internal::__anon7ecd26d30c02

Source/Editor/MovieSceneTools/Private/TrackEditors/SkeletalAnimationTrackEditor.cpp, строка 313 · function

```
bool FSkeletalAnimationTrackEditor::BuildTrackContextMenu_Internal::__anon7ecd26d30c02()
```

Лямбда AST · строки 313–313

```
313 Захват лямбды — [SkeletalAnimationTrack]
313 Возвращает SkeletalAnimationTrack != nullptr
```

<a id="sym-1064728"></a>

## FSkeletalAnimationTrackEditor::BuildTrackContextMenu_Internal::__anon7ecd26d30d02

Source/Editor/MovieSceneTools/Private/TrackEditors/SkeletalAnimationTrackEditor.cpp, строка 314 · function

```
bool FSkeletalAnimationTrackEditor::BuildTrackContextMenu_Internal::__anon7ecd26d30d02()
```

Лямбда AST · строки 314–314

```
314 Захват лямбды — [SkeletalAnimationTrack]
314 Возвращает SkeletalAnimationTrack != nullptr && SkeletalAnimationTrack->SwapRootBone == ESwapRootBone::SwapRootBone_Actor
```

<a id="sym-1064729"></a>

## FSkeletalAnimationTrackEditor::BuildTrackContextMenu_Internal::__anon7ecd26d30e02

Source/Editor/MovieSceneTools/Private/TrackEditors/SkeletalAnimationTrackEditor.cpp, строка 323 · function

```
void FSkeletalAnimationTrackEditor::BuildTrackContextMenu_Internal::__anon7ecd26d30e02()
```

Лямбда AST · строки 323–325

```
323 Захват лямбды — [SkeletalAnimationTrack]
324 Вызывает SkeletalAnimationTrack->SetSwapRootBone(ESwapRootBone::SwapRootBone_Component)
```

<a id="sym-1064730"></a>

## FSkeletalAnimationTrackEditor::BuildTrackContextMenu_Internal::__anon7ecd26d30f02

Source/Editor/MovieSceneTools/Private/TrackEditors/SkeletalAnimationTrackEditor.cpp, строка 326 · function

```
bool FSkeletalAnimationTrackEditor::BuildTrackContextMenu_Internal::__anon7ecd26d30f02()
```

Лямбда AST · строки 326–326

```
326 Захват лямбды — [SkeletalAnimationTrack]
326 Возвращает SkeletalAnimationTrack != nullptr
```

<a id="sym-1064731"></a>

## FSkeletalAnimationTrackEditor::BuildTrackContextMenu_Internal::__anon7ecd26d31002

Source/Editor/MovieSceneTools/Private/TrackEditors/SkeletalAnimationTrackEditor.cpp, строка 327 · function

```
bool FSkeletalAnimationTrackEditor::BuildTrackContextMenu_Internal::__anon7ecd26d31002()
```

Лямбда AST · строки 327–327

```
327 Захват лямбды — [SkeletalAnimationTrack]
327 Возвращает SkeletalAnimationTrack != nullptr && SkeletalAnimationTrack->SwapRootBone == ESwapRootBone::SwapRootBone_Component
```

<a id="sym-1064732"></a>

## FSkeletalAnimationTrackEditor::MakeSectionInterface

Source/Editor/MovieSceneTools/Private/TrackEditors/SkeletalAnimationTrackEditor.cpp, строка 340 · function

```
TSharedRef<ISequencerSection> FSkeletalAnimationTrackEditor::MakeSectionInterface(UMovieSceneSection & SectionObject,UMovieSceneTrack & Track,FGuid ObjectBinding)
```

AST · строки 340–344

```
342 Вызывает check( SupportsType( SectionObject.GetOuter()->GetClass() ) )
343 Возвращает MakeShared<FSkeletalAnimationSection>(SectionObject, GetSequencer())
```

<a id="sym-1064733"></a>

## FSkeletalAnimationSection::FSkeletalAnimationSection

Source/Editor/MovieSceneTools/Private/TrackEditors/SkeletalAnimationTrackEditor.cpp, строка 346 · function

```
FSkeletalAnimationSection::FSkeletalAnimationSection(UMovieSceneSection & InSection,TWeakPtr<ISequencer> InSequencer)
```

AST · строки 346–349

```
347 Инициализирует — : UE::Sequencer::FCommonAnimationSection( InSection, InSequencer)
348 Пустое тело функции.
```

<a id="sym-1064734"></a>

## FSkeletalAnimationTrackEditor::BuildTrackContextMenu

Source/Editor/MovieSceneTools/Private/TrackEditors/SkeletalAnimationTrackEditor.cpp, строка 351 · function

```
void FSkeletalAnimationTrackEditor::BuildTrackContextMenu(FMenuBuilder & MenuBuilder,UMovieSceneTrack * Track)
```

Передаёт управление BuildTrackContextMenu_Internal с аргументами MenuBuilder, Track, true. Сам вызов записан как отдельная инструкция.

AST · строки 351–354

```
353 Вызывает BuildTrackContextMenu_Internal(MenuBuilder, Track, true)
```

<a id="sym-1064735"></a>

## FSkeletalAnimationTrackEditor::BuildTrackSidebarMenu

Source/Editor/MovieSceneTools/Private/TrackEditors/SkeletalAnimationTrackEditor.cpp, строка 356 · function

```
void FSkeletalAnimationTrackEditor::BuildTrackSidebarMenu(FMenuBuilder & MenuBuilder,UMovieSceneTrack * Track)
```

Передаёт управление BuildTrackContextMenu_Internal с аргументами MenuBuilder, Track, false. Сам вызов записан как отдельная инструкция.

AST · строки 356–359

```
358 Вызывает BuildTrackContextMenu_Internal(MenuBuilder, Track, false)
```

<a id="sym-1064736"></a>

## FSkeletalAnimationTrackEditor::FSkeletalAnimationTrackEditor

Source/Editor/MovieSceneTools/Private/TrackEditors/SkeletalAnimationTrackEditor.h, строка 22 · prototype

```
FSkeletalAnimationTrackEditor::FSkeletalAnimationTrackEditor(TSharedRef<ISequencer> InSequencer)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064702)

Комментарий исходника

```
Constructor

@param InSequencer The sequencer instance to be used by this tool
```

<a id="sym-1064737"></a>

## FSkeletalAnimationTrackEditor::CreateTrackEditor

Source/Editor/MovieSceneTools/Private/TrackEditors/SkeletalAnimationTrackEditor.h, строка 24 · prototype

```
TSharedRef<ISequencerTrackEditor> FSkeletalAnimationTrackEditor::CreateTrackEditor(TSharedRef<ISequencer> InSequencer)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064703)

<a id="sym-1064738"></a>

## FSkeletalAnimationTrackEditor::OnInitialize

Source/Editor/MovieSceneTools/Private/TrackEditors/SkeletalAnimationTrackEditor.h, строка 26 · prototype

```
void FSkeletalAnimationTrackEditor::OnInitialize()
```

[Разбор связанной реализации](symbols-1065.md#sym-1064704)

<a id="sym-1064739"></a>

## FSkeletalAnimationTrackEditor::OnRelease

Source/Editor/MovieSceneTools/Private/TrackEditors/SkeletalAnimationTrackEditor.h, строка 27 · prototype

```
void FSkeletalAnimationTrackEditor::OnRelease()
```

[Разбор связанной реализации](symbols-1065.md#sym-1064705)

<a id="sym-1064740"></a>

## FSkeletalAnimationTrackEditor::BuildTrackContextMenu

Source/Editor/MovieSceneTools/Private/TrackEditors/SkeletalAnimationTrackEditor.h, строка 29 · prototype

```
void FSkeletalAnimationTrackEditor::BuildTrackContextMenu(FMenuBuilder & MenuBuilder,UMovieSceneTrack * Track)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064734)

<a id="sym-1064741"></a>

## FSkeletalAnimationTrackEditor::BuildTrackSidebarMenu

Source/Editor/MovieSceneTools/Private/TrackEditors/SkeletalAnimationTrackEditor.h, строка 30 · prototype

```
void FSkeletalAnimationTrackEditor::BuildTrackSidebarMenu(FMenuBuilder & MenuBuilder,UMovieSceneTrack * Track)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064735)

<a id="sym-1064742"></a>

## FSkeletalAnimationTrackEditor::SupportsSequence

Source/Editor/MovieSceneTools/Private/TrackEditors/SkeletalAnimationTrackEditor.h, строка 31 · prototype

```
bool FSkeletalAnimationTrackEditor::SupportsSequence(UMovieSceneSequence * InSequence) const
```

[Разбор связанной реализации](symbols-1065.md#sym-1064712)

<a id="sym-1064743"></a>

## FSkeletalAnimationTrackEditor::SupportsType

Source/Editor/MovieSceneTools/Private/TrackEditors/SkeletalAnimationTrackEditor.h, строка 32 · prototype

```
bool FSkeletalAnimationTrackEditor::SupportsType(TSubclassOf<UMovieSceneTrack> Type) const
```

[Разбор связанной реализации](symbols-1065.md#sym-1064713)

<a id="sym-1064744"></a>

## FSkeletalAnimationTrackEditor::MakeSectionInterface

Source/Editor/MovieSceneTools/Private/TrackEditors/SkeletalAnimationTrackEditor.h, строка 33 · prototype

```
TSharedRef<ISequencerSection> FSkeletalAnimationTrackEditor::MakeSectionInterface(UMovieSceneSection & SectionObject,UMovieSceneTrack & Track,FGuid ObjectBinding)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064732)

<a id="sym-1064745"></a>

## FSkeletalAnimationTrackEditor::GetTrackClass

Source/Editor/MovieSceneTools/Private/TrackEditors/SkeletalAnimationTrackEditor.h, строка 34 · prototype

```
TSubclassOf<UMovieSceneCommonAnimationTrack> FSkeletalAnimationTrackEditor::GetTrackClass() const
```

[Разбор связанной реализации](symbols-1065.md#sym-1064715)

<a id="sym-1064746"></a>

## FSkeletalAnimationTrackEditor::GetHandledMixerItemClass

Source/Editor/MovieSceneTools/Private/TrackEditors/SkeletalAnimationTrackEditor.h, строка 37 · prototype

```
const UClass * FSkeletalAnimationTrackEditor::GetHandledMixerItemClass() const
```

[Разбор связанной реализации](symbols-1065.md#sym-1064706)

Комментарий исходника

```
IMovieSceneAnimMixerItemMenuProvider interface
```

<a id="sym-1064747"></a>

## FSkeletalAnimationTrackEditor::PopulateAddMixerItemMenu

Source/Editor/MovieSceneTools/Private/TrackEditors/SkeletalAnimationTrackEditor.h, строка 38 · prototype

```
void FSkeletalAnimationTrackEditor::PopulateAddMixerItemMenu(FMenuBuilder & MenuBuilder,TArray<FGuid> ObjectBindings,UMovieSceneTrack * Track,TSharedPtr<ISequencer> Sequencer,int32 RowIndex)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064707)

<a id="sym-1064748"></a>

## FSkeletalAnimationTrackEditor::PopulateObjectBindingAnimationMenu

Source/Editor/MovieSceneTools/Private/TrackEditors/SkeletalAnimationTrackEditor.h, строка 39 · prototype

```
void FSkeletalAnimationTrackEditor::PopulateObjectBindingAnimationMenu(FMenuBuilder & MenuBuilder,const TArray<FGuid> & ObjectBindings,const UClass * ObjectClass,bool bIsInsideSubmenu)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064710)

<a id="sym-1064749"></a>

## FSkeletalAnimationTrackEditor::GetMixerItemMenuPriority

Source/Editor/MovieSceneTools/Private/TrackEditors/SkeletalAnimationTrackEditor.h, строка 42 · function

```
int32 FSkeletalAnimationTrackEditor::GetMixerItemMenuPriority() const
```

AST · строки 42–42

```
42 Возвращает 250
```

<a id="sym-1064750"></a>

## FSkeletalAnimationTrackEditor::GetObjectBindingAnimationMenuPriority

Source/Editor/MovieSceneTools/Private/TrackEditors/SkeletalAnimationTrackEditor.h, строка 43 · function

```
int32 FSkeletalAnimationTrackEditor::GetObjectBindingAnimationMenuPriority() const
```

AST · строки 43–43

```
43 Возвращает 250
```

<a id="sym-1064751"></a>

## FSkeletalAnimationTrackEditor::BuildObjectBindingContextMenu

Source/Editor/MovieSceneTools/Private/TrackEditors/SkeletalAnimationTrackEditor.h, строка 44 · prototype

```
void FSkeletalAnimationTrackEditor::BuildObjectBindingContextMenu(FMenuBuilder & MenuBuilder,const TArray<FGuid> & ObjectBindings,const UClass * ObjectClass)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064708)

<a id="sym-1064752"></a>

## FSkeletalAnimationTrackEditor::BuildObjectBindingColumnWidgets

Source/Editor/MovieSceneTools/Private/TrackEditors/SkeletalAnimationTrackEditor.h, строка 45 · prototype

```
void FSkeletalAnimationTrackEditor::BuildObjectBindingColumnWidgets(TFunctionRef<TSharedRef<SHorizontalBox> ()> GetEditBox,const UE::Sequencer::TViewModelPtr<UE::Sequencer::FObjectBindingModel> & ObjectBinding,const UE::Sequencer::FCreateOutlinerViewParams & InParams,const FName & InColumnName)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064709)

<a id="sym-1064753"></a>

## FSkeletalAnimationTrackEditor::OnPostPropertyChanged

Source/Editor/MovieSceneTools/Private/TrackEditors/SkeletalAnimationTrackEditor.h, строка 52 · prototype

```
void FSkeletalAnimationTrackEditor::OnPostPropertyChanged(UObject * InObject,struct FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064714)

<a id="sym-1064754"></a>

## FSkeletalAnimationTrackEditor::BuildTrackContextMenu_Internal

Source/Editor/MovieSceneTools/Private/TrackEditors/SkeletalAnimationTrackEditor.h, строка 55 · prototype

```
void FSkeletalAnimationTrackEditor::BuildTrackContextMenu_Internal(FMenuBuilder & MenuBuilder,UMovieSceneTrack * const InTrack,const bool bAddSeparatorAtEnd)
```

Комментарий исходника

```
Common function used to build context and sidebar menus
```

<a id="sym-1064755"></a>

## FSkeletalAnimationSection::FSkeletalAnimationSection

Source/Editor/MovieSceneTools/Private/TrackEditors/SkeletalAnimationTrackEditor.h, строка 66 · prototype

```
FSkeletalAnimationSection::FSkeletalAnimationSection(UMovieSceneSection & InSection,TWeakPtr<ISequencer> InSequencer)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064733)

Комментарий исходника

```
Constructor.
```

<a id="sym-1064756"></a>

## FSlomoTrackEditor::CreateTrackEditor

Source/Editor/MovieSceneTools/Private/TrackEditors/SlomoTrackEditor.cpp, строка 34 · function

```
TSharedRef<ISequencerTrackEditor> FSlomoTrackEditor::CreateTrackEditor(TSharedRef<ISequencer> InSequencer)
```

AST · строки 34–37

```
36 Возвращает MakeShareable(new FSlomoTrackEditor(InSequencer))
```

<a id="sym-1064757"></a>

## FSlomoTrackEditor::FSlomoTrackEditor

Source/Editor/MovieSceneTools/Private/TrackEditors/SlomoTrackEditor.cpp, строка 43 · function

```
FSlomoTrackEditor::FSlomoTrackEditor(TSharedRef<ISequencer> InSequencer)
```

AST · строки 43–45

```
44 Инициализирует — : FKeyframeTrackEditor(InSequencer)
45 Пустое тело функции.
```

<a id="sym-1064758"></a>

## FSlomoTrackEditor::GetDisplayName

Source/Editor/MovieSceneTools/Private/TrackEditors/SlomoTrackEditor.cpp, строка 51 · function

```
FText FSlomoTrackEditor::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "TimeDilationTrackEditor_DisplayName", "Time Dilation". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 51–54

```
53 Возвращает LOCTEXT("TimeDilationTrackEditor_DisplayName", "Time Dilation")
```

<a id="sym-1064759"></a>

## FSlomoTrackEditor::BuildAddTrackMenu

Source/Editor/MovieSceneTools/Private/TrackEditors/SlomoTrackEditor.cpp, строка 56 · function

```
void FSlomoTrackEditor::BuildAddTrackMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 56–67

```
58 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("AddTimeDilationTrack", "Time Dilation Track"), LOCTEXT("AddTimeDilationTrackTooltip", "Adds a new track that controls the world's time dilation."), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Sequencer.Tracks.Slomo"), FUIAction( FExecuteAction::CreateRaw(this, &FSlomoTrackEditor::HandleAddSlomoTrackMenuEntryExecute), FCanExecuteAction::CreateRaw(this, &FSlomoTrackEditor::HandleAddSlomoTrackMenuEntryCanExecute) ) )
```

<a id="sym-1064760"></a>

## FSlomoTrackEditor::SupportsSequence

Source/Editor/MovieSceneTools/Private/TrackEditors/SlomoTrackEditor.cpp, строка 69 · function

```
bool FSlomoTrackEditor::SupportsSequence(UMovieSceneSequence * InSequence) const
```

AST · строки 69–73

```
71 Объявляет — ETrackSupport TrackSupported = InSequence ? InSequence->IsTrackSupported(UMovieSceneSlomoTrack::StaticClass()) : ETrackSupport::NotSupported;
72 Возвращает TrackSupported == ETrackSupport::Supported
```

<a id="sym-1064761"></a>

## FSlomoTrackEditor::SupportsType

Source/Editor/MovieSceneTools/Private/TrackEditors/SlomoTrackEditor.cpp, строка 75 · function

```
bool FSlomoTrackEditor::SupportsType(TSubclassOf<UMovieSceneTrack> Type) const
```

AST · строки 75–78

```
77 Возвращает (Type == UMovieSceneSlomoTrack::StaticClass())
```

<a id="sym-1064762"></a>

## FSlomoTrackEditor::GetIconBrush

Source/Editor/MovieSceneTools/Private/TrackEditors/SlomoTrackEditor.cpp, строка 80 · function

```
const FSlateBrush * FSlomoTrackEditor::GetIconBrush() const
```

Возвращает результат FAppStyle::GetBrush с аргументами "Sequencer.Tracks.Slomo". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 80–83

```
82 Возвращает FAppStyle::GetBrush("Sequencer.Tracks.Slomo")
```

<a id="sym-1064763"></a>

## FSlomoTrackEditor::HandleAddSlomoTrackMenuEntryExecute

Source/Editor/MovieSceneTools/Private/TrackEditors/SlomoTrackEditor.cpp, строка 89 · function

```
void FSlomoTrackEditor::HandleAddSlomoTrackMenuEntryExecute()
```

AST · строки 89–127

```
91 Объявляет — UMovieScene* MovieScene = GetFocusedMovieScene();
93 Если (MovieScene == nullptr)
95   Завершает вызов без значения
98 Если (MovieScene->IsReadOnly())
100   Завершает вызов без значения
103 Объявляет — UMovieSceneTrack* SlomoTrack = MovieScene->FindTrack<UMovieSceneSlomoTrack>();
105 Если (SlomoTrack != nullptr)
107   Завершает вызов без значения
110 Объявляет — const FScopedTransaction Transaction(NSLOCTEXT("Sequencer", "AddSlomoTrack_Transaction", "Add Time Dilation Track"));
112 Вызывает MovieScene->Modify()
114 Записывает в SlomoTrack значение FindOrCreateRootTrack<UMovieSceneSlomoTrack>().Track
115 Вызывает check(SlomoTrack)
117 Объявляет — UMovieSceneSection* NewSection = SlomoTrack->CreateNewSection();
118 Вызывает check(NewSection)
120 Вызывает SlomoTrack->Modify()
121 Вызывает SlomoTrack->AddSection(*NewSection)
123 Если (GetSequencer().IsValid())
125   Вызывает GetSequencer()->OnAddTrack(SlomoTrack, FGuid())
```

<a id="sym-1064764"></a>

## FSlomoTrackEditor::HandleAddSlomoTrackMenuEntryCanExecute

Source/Editor/MovieSceneTools/Private/TrackEditors/SlomoTrackEditor.cpp, строка 129 · function

```
bool FSlomoTrackEditor::HandleAddSlomoTrackMenuEntryCanExecute() const
```

AST · строки 129–134

```
131 Объявляет — UMovieScene* FocusedMovieScene = GetFocusedMovieScene();
133 Возвращает ((FocusedMovieScene != nullptr) && (FocusedMovieScene->FindTrack<UMovieSceneSlomoTrack>() == nullptr))
```

<a id="sym-1064765"></a>

## FSlomoTrackEditor::CreateTrackEditor

Source/Editor/MovieSceneTools/Private/TrackEditors/SlomoTrackEditor.h, строка 31 · prototype

```
TSharedRef<ISequencerTrackEditor> FSlomoTrackEditor::CreateTrackEditor(TSharedRef<ISequencer> InSequencer)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064756)

Комментарий исходника

```
Factory function to create an instance of this class (called by a sequencer).

@param InSequencer The sequencer instance to be used by this tool.
@return The new instance of this class.
```

<a id="sym-1064766"></a>

## FSlomoTrackEditor::FSlomoTrackEditor

Source/Editor/MovieSceneTools/Private/TrackEditors/SlomoTrackEditor.h, строка 40 · prototype

```
FSlomoTrackEditor::FSlomoTrackEditor(TSharedRef<ISequencer> InSequencer)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064757)

Комментарий исходника

```
Creates and initializes a new instance.

@param InSequencer The sequencer instance to be used by this tool.
```

<a id="sym-1064767"></a>

## FSlomoTrackEditor::GetDisplayName

Source/Editor/MovieSceneTools/Private/TrackEditors/SlomoTrackEditor.h, строка 46 · prototype

```
FText FSlomoTrackEditor::GetDisplayName() const
```

[Разбор связанной реализации](symbols-1065.md#sym-1064758)

<a id="sym-1064768"></a>

## FSlomoTrackEditor::BuildAddTrackMenu

Source/Editor/MovieSceneTools/Private/TrackEditors/SlomoTrackEditor.h, строка 47 · prototype

```
void FSlomoTrackEditor::BuildAddTrackMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064759)

<a id="sym-1064769"></a>

## FSlomoTrackEditor::SupportsSequence

Source/Editor/MovieSceneTools/Private/TrackEditors/SlomoTrackEditor.h, строка 48 · prototype

```
bool FSlomoTrackEditor::SupportsSequence(UMovieSceneSequence * InSequence) const
```

[Разбор связанной реализации](symbols-1065.md#sym-1064760)

<a id="sym-1064770"></a>

## FSlomoTrackEditor::SupportsType

Source/Editor/MovieSceneTools/Private/TrackEditors/SlomoTrackEditor.h, строка 49 · prototype

```
bool FSlomoTrackEditor::SupportsType(TSubclassOf<UMovieSceneTrack> Type) const
```

[Разбор связанной реализации](symbols-1065.md#sym-1064761)

<a id="sym-1064771"></a>

## FSlomoTrackEditor::GetIconBrush

Source/Editor/MovieSceneTools/Private/TrackEditors/SlomoTrackEditor.h, строка 50 · prototype

```
const FSlateBrush * FSlomoTrackEditor::GetIconBrush() const
```

[Разбор связанной реализации](symbols-1065.md#sym-1064762)

<a id="sym-1064772"></a>

## FSlomoTrackEditor::HandleAddSlomoTrackMenuEntryExecute

Source/Editor/MovieSceneTools/Private/TrackEditors/SlomoTrackEditor.h, строка 55 · prototype

```
void FSlomoTrackEditor::HandleAddSlomoTrackMenuEntryExecute()
```

[Разбор связанной реализации](symbols-1065.md#sym-1064763)

Комментарий исходника

```
Callback for executing the "Add Slomo Track" menu entry.
```

<a id="sym-1064773"></a>

## FSlomoTrackEditor::HandleAddSlomoTrackMenuEntryCanExecute

Source/Editor/MovieSceneTools/Private/TrackEditors/SlomoTrackEditor.h, строка 56 · prototype

```
bool FSlomoTrackEditor::HandleAddSlomoTrackMenuEntryCanExecute() const
```

[Разбор связанной реализации](symbols-1065.md#sym-1064764)

<a id="sym-1064774"></a>

## FSpawnTrackEditor::CreateTrackEditor

Source/Editor/MovieSceneTools/Private/TrackEditors/SpawnTrackEditor.cpp, строка 32 · function

```
TSharedRef<ISequencerTrackEditor> FSpawnTrackEditor::CreateTrackEditor(TSharedRef<ISequencer> InSequencer)
```

AST · строки 32–35

```
34 Возвращает MakeShareable(new FSpawnTrackEditor(InSequencer))
```

<a id="sym-1064775"></a>

## FSpawnTrackEditor::FSpawnTrackEditor

Source/Editor/MovieSceneTools/Private/TrackEditors/SpawnTrackEditor.cpp, строка 38 · function

```
FSpawnTrackEditor::FSpawnTrackEditor(TSharedRef<ISequencer> InSequencer)
```

AST · строки 38–40

```
39 Инициализирует — : FKeyframeTrackEditor(InSequencer)
40 Пустое тело функции.
```

<a id="sym-1064776"></a>

## FSpawnTrackEditor::MakeSectionInterface

Source/Editor/MovieSceneTools/Private/TrackEditors/SpawnTrackEditor.cpp, строка 42 · function

```
TSharedRef<ISequencerSection> FSpawnTrackEditor::MakeSectionInterface(UMovieSceneSection & SectionObject,UMovieSceneTrack & Track,FGuid ObjectBinding)
```

AST · строки 42–45

```
44 Возвращает MakeShared<FBoolPropertySection>(SectionObject)
```

<a id="sym-1064777"></a>

## FSpawnTrackEditor::AddTrack

Source/Editor/MovieSceneTools/Private/TrackEditors/SpawnTrackEditor.cpp, строка 48 · function

```
UMovieSceneTrack * FSpawnTrackEditor::AddTrack(UMovieScene * FocusedMovieScene,const FGuid & ObjectHandle,TSubclassOf<UMovieSceneTrack> TrackClass,FName UniqueTypeName)
```

AST · строки 48–60

```
50 Объявляет — UMovieSceneTrack* NewTrack = FKeyframeTrackEditor::AddTrack(FocusedMovieScene, ObjectHandle, TrackClass, UniqueTypeName);
52 Если (UMovieSceneSpawnTrack* SpawnTrack = Cast<UMovieSceneSpawnTrack>(NewTrack))
54   Вызывает SpawnTrack->Modify()
55   Вызывает SpawnTrack->SetObjectId(ObjectHandle)
56   Вызывает SpawnTrack->AddSection(*SpawnTrack->CreateNewSection())
59 Возвращает NewTrack
```

<a id="sym-1064778"></a>

## FSpawnTrackEditor::BuildObjectBindingTrackMenu

Source/Editor/MovieSceneTools/Private/TrackEditors/SpawnTrackEditor.cpp, строка 63 · function

```
void FSpawnTrackEditor::BuildObjectBindingTrackMenu(FMenuBuilder & MenuBuilder,const TArray<FGuid> & ObjectBindings,const UClass * ObjectClass)
```

AST · строки 63–101

```
65 Объявляет — UMovieSceneSequence* MovieSequence = GetSequencer()->GetFocusedMovieSceneSequence();
67 Если (!MovieSequence || MovieSequence->GetClass()->GetName() != TEXT("LevelSequence"))
69   Завершает вызов без значения
71 Иначе
73   Объявляет — bool bSpawnable = false;
74   Если (MovieSequence->GetMovieScene()->FindSpawnable(ObjectBindings[0]))
76     Записывает в bSpawnable значение true
78   Иначе
78     Если (const FMovieSceneBindingReferences* BindingReferences = MovieSequence->GetBindingReferences())
80       Если (Algo::AnyOf(BindingReferences->GetReferences(ObjectBindings[0]), [](const FMovieSceneBindingReference& BindingReference) { return BindingReference.CustomBinding && BindingReference.CustomBinding->IsA<UMovieSceneSpawnableBindingBase>(); }))
82         Записывает в bSpawnable значение true
86   Если (!bSpawnable)
88     Завершает вызов без значения
92 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("AddSpawnTrack", "Spawn Track"), LOCTEXT("AddSpawnTrackTooltip", "Adds a new track that controls the lifetime of the track's spawnable object."), FSlateIcon(), FUIAction( FExecuteAction::CreateRaw(this, &FSpawnTrackEditor::HandleAddSpawnTrackMenuEntryExecute, ObjectBindings), FCanExecuteAction::CreateSP(this, &FSpawnTrackEditor::CanAddSpawnTrack, ObjectBindings[0]) ) )
```

<a id="sym-1064779"></a>

## FSpawnTrackEditor::BuildObjectBindingTrackMenu::__anon456193c70102

Source/Editor/MovieSceneTools/Private/TrackEditors/SpawnTrackEditor.cpp, строка 80 · function

```
FSpawnTrackEditor::BuildObjectBindingTrackMenu::__anon456193c70102(const FMovieSceneBindingReference& BindingReference)
```

Лямбда AST · строки 80–80

```
80 Захват лямбды — []
80 Возвращает BindingReference.CustomBinding && BindingReference.CustomBinding->IsA<UMovieSceneSpawnableBindingBase>()
```

<a id="sym-1064780"></a>

## FSpawnTrackEditor::SupportsType

Source/Editor/MovieSceneTools/Private/TrackEditors/SpawnTrackEditor.cpp, строка 104 · function

```
bool FSpawnTrackEditor::SupportsType(TSubclassOf<UMovieSceneTrack> Type) const
```

AST · строки 104–107

```
106 Возвращает (Type == UMovieSceneSpawnTrack::StaticClass())
```

<a id="sym-1064781"></a>

## FSpawnTrackEditor::SupportsSequence

Source/Editor/MovieSceneTools/Private/TrackEditors/SpawnTrackEditor.cpp, строка 110 · function

```
bool FSpawnTrackEditor::SupportsSequence(UMovieSceneSequence * InSequence) const
```

AST · строки 110–114

```
112 Объявляет — ETrackSupport TrackSupported = InSequence ? InSequence->IsTrackSupported(UMovieSceneSpawnTrack::StaticClass()) : ETrackSupport::NotSupported;
113 Возвращает TrackSupported == ETrackSupport::Supported
```

<a id="sym-1064782"></a>

## FSpawnTrackEditor::HandleAddSpawnTrackMenuEntryExecute

Source/Editor/MovieSceneTools/Private/TrackEditors/SpawnTrackEditor.cpp, строка 117 · function

```
void FSpawnTrackEditor::HandleAddSpawnTrackMenuEntryExecute(TArray<FGuid> ObjectBindings)
```

AST · строки 117–126

```
119 Объявляет — FScopedTransaction AddSpawnTrackTransaction(LOCTEXT("AddSpawnTrack_Transaction", "Add Spawn Track"));
121 Перебор — for (FGuid ObjectBinding : ObjectBindings)
123   Вызывает AddTrack(GetSequencer()->GetFocusedMovieSceneSequence()->GetMovieScene(), ObjectBinding, UMovieSceneSpawnTrack::StaticClass(), NAME_None)
125 Вызывает GetSequencer()->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::MovieSceneStructureItemAdded)
```

<a id="sym-1064783"></a>

## FSpawnTrackEditor::CanAddSpawnTrack

Source/Editor/MovieSceneTools/Private/TrackEditors/SpawnTrackEditor.cpp, строка 129 · function

```
bool FSpawnTrackEditor::CanAddSpawnTrack(FGuid ObjectBinding) const
```

AST · строки 129–132

```
131 Возвращает !GetSequencer()->GetFocusedMovieSceneSequence()->GetMovieScene()->FindTrack<UMovieSceneSpawnTrack>(ObjectBinding)
```

<a id="sym-1064784"></a>

## FSubSection::FSubSection

Source/Editor/MovieSceneTools/Private/TrackEditors/SubTrackEditor.cpp, строка 67 · function

```
FSubSection::FSubSection(TSharedPtr<ISequencer> InSequencer,UMovieSceneSection & InSection,TSharedPtr<FSubTrackEditor> InSubTrackEditor)
```

AST · строки 67–71

```
68 Инициализирует — : TSubSectionMixin(InSequencer, *CastChecked<UMovieSceneSubSection>(&InSection)) , SubTrackEditor(InSubTrackEditor)
70 Пустое тело функции.
```

<a id="sym-1064785"></a>

## FSubSection::BuildSectionContextMenu

Source/Editor/MovieSceneTools/Private/TrackEditors/SubTrackEditor.cpp, строка 77 · function

```
void FSubSection::BuildSectionContextMenu(FMenuBuilder & MenuBuilder,const FGuid & ObjectBinding)
```

AST · строки 77–238

```
79 Вызывает ISequencerSection::BuildSectionContextMenu(MenuBuilder, ObjectBinding)
81 Объявляет — UMovieSceneSubSection* Section = &GetSubSectionObject();
83 Объявляет — FString DisplayName = SubTrackEditor.Pin()->GetSubSectionDisplayName(Section);
85 Вызывает MenuBuilder.BeginSection(NAME_None, LOCTEXT("SequenceMenuText", "Sequence"))
87 Вызывает MenuBuilder.AddSubMenu( LOCTEXT("TakesMenu", "Takes"), LOCTEXT("TakesMenuTooltip", "Subsequence takes"), FNewMenuDelegate::CreateLambda([this, Section](FMenuBuilder& InMenuBuilder) { SubTrackEditor.Pin()->AddTakesMenu(Section, InMenuBuilder); }))
92 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("NewTake", "New Take"), FText::Format(LOCTEXT("NewTakeTooltip", "Create a new take for {0}"), FText::FromString(DisplayName)), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(SubTrackEditor.Pin().ToSharedRef(), &FSubTrackEditor::CreateNewTake, Section)) )
99 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("InsertNewSequence", "Insert Sequence"), LOCTEXT("InsertNewSequenceTooltip", "Insert a new sequence at the current time"), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(SubTrackEditor.Pin().ToSharedRef(), &FSubTrackEditor::InsertSection, Cast<UMovieSceneTrack>(Section->GetOuter()))) )
106 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("DuplicateSequence", "Duplicate Sequence"), FText::Format(LOCTEXT("DuplicateSequenceTooltip", "Duplicate {0} to create a new sequence"), FText::FromString(DisplayName)), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(SubTrackEditor.Pin().ToSharedRef(), &FSubTrackEditor::DuplicateSection, Section)) )
113 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("EditMetaData", "Edit Meta Data"), LOCTEXT("EditMetaDataTooltip", "Edit meta data"), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(SubTrackEditor.Pin().ToSharedRef(), &FSubTrackEditor::EditMetaData, Section)) )
120 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("PlayableDirectly_Label", "Playable Directly"), LOCTEXT("PlayableDirectly_Tip", "When enabled, this sequence will also support being played directly outside of the root sequence. Disable this to save some memory on complex hierarchies of sequences."), FSlateIcon(), FUIAction( FExecuteAction::CreateRaw(this, &FSubSection::TogglePlayableDirectly), FCanExecuteAction::CreateLambda([]{ return true; }), FGetActionCheckState::CreateRaw(this, &FSubSection::IsPlayableDirectly) ), NAME_None, EUserInterfaceActionType::ToggleButton )
133 Вызывает MenuBuilder.EndSection()
135 Объявляет — auto MakeUIAction = [Section](EMovieSceneTransformChannel ChannelsToToggle, const TSharedPtr<ISequencer>& Sequencer) { return FUIAction( FExecuteAction::CreateLambda([Section, ChannelsToToggle, Sequencer] { FScopedTransaction Transaction(LOCTEXT("SetActiveChannelsTransaction", "Set Active Channels")); Section->Modify(); EMovieSceneTransformChannel Channels = Section->GetMask().GetChannels(); if (EnumHasAllFlags(Channels, ChannelsToToggle) || (Channels & ChannelsToToggle) == EMovieSceneTransformChannel::None) { Section->SetMask(Section->GetMask().GetChannels() ^ ChannelsToToggle); } else { Section->SetMask(Section->GetMask().GetChannels() | ChannelsToToggle); } Sequencer->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::MovieSceneStructureItemsChanged); } ), FCanExecuteAction(), FGetActionCheckState::CreateLambda([Section, ChannelsToToggle] { EMovieSceneTransformChannel Channels = Section->GetMask().GetChannels(); if (EnumHasAllFlags(Channels, ChannelsToToggle)) { return ECheckBoxState::Checked; } if (EnumHasAnyFlags(Channels, ChannelsToToggle)) { return ECheckBoxState::Undetermined; } return ECheckBoxState::Unchecked; }) ); };
173 Объявляет — TSharedPtr<ISequencer> Sequencer = GetSequencer();
175 Вызывает MenuBuilder.BeginSection(NAME_None, LOCTEXT("OriginChannelsText", "Active Channels"))
176 Вызывает MenuBuilder.AddSubMenu( LOCTEXT("AllTranslation", "Translation"), LOCTEXT("AllTranslation_ToolTip", "Causes this section to affect the translation of the transform"), FNewMenuDelegate::CreateLambda([Sequencer, MakeUIAction](FMenuBuilder& SubMenuBuilder){ const EAxisList::Type XAxis = EAxisList::Forward; const EAxisList::Type YAxis = EAxisList::Left; const EAxisList::Type ZAxis = EAxisList::Up; const int32 NumMenuItems = 3; TStaticArray<TFunction<void()>, NumMenuItems> MenuConstructors = { [&SubMenuBuilder, MakeUIAction, Sequencer, XAxis]() { SubMenuBuilder.AddMenuEntry( AxisDisplayInfo::GetAxisDisplayName(XAxis), FText::Format(LOCTEXT("ActivateTranslationChannel_Tooltip", "Causes this section to affect the {0} channel of the transform's translation"), AxisDisplayInfo::GetAxisDisplayName(XAxis)), FSlateIcon(), MakeUIAction(EMovieSceneTransformChannel::TranslationX, Sequencer), NAME_None, EUserInterfaceActionType::ToggleButton); }, [&SubMenuBuilder, MakeUIAction, Sequencer, YAxis]() { SubMenuBuilder.AddMenuEntry( AxisDisplayInfo::GetAxisDisplayName(YAxis), FText::Format(LOCTEXT("ActivateTranslationChannel_Tooltip", "Causes this section to affect the {0} channel of the transform's translation"), AxisDisplayInfo::GetAxisDisplayName(YAxis)), FSlateIcon(), MakeUIAction(EMovieSceneTransformChannel::TranslationY, Sequencer), NAME_None, EUserInterfaceActionType::ToggleButton); }, [&SubMenuBuilder, MakeUIAction, Sequencer, ZAxis]() { SubMenuBuilder.AddMenuEntry( AxisDisplayInfo::GetAxisDisplayName(ZAxis), FText::Format(LOCTEXT("ActivateTranslationChannel_Tooltip", "Causes this section to affect the {0} channel of the transform's translation"), AxisDisplayInfo::GetAxisDisplayName(ZAxis)), FSlateIcon(), MakeUIAction(EMovieSceneTransformChannel::TranslationZ, Sequencer), NAME_None, EUserInterfaceActionType::ToggleButton); } }; const FIntVector4 Swizzle = AxisDisplayInfo::GetTransformAxisSwizzle(); for (int32 MenuItemIndex = 0; MenuItemIndex < NumMenuItems; MenuItemIndex++) { const int32 SwizzledComponentIndex = Swizzle[MenuItemIndex]; MenuConstructors[SwizzledComponentIndex](); } }), MakeUIAction(EMovieSceneTransformChannel::Translation, Sequencer), NAME_None, EUserInterfaceActionType::ToggleButton)
221 Вызывает MenuBuilder.AddSubMenu( LOCTEXT("AllRotation", "Rotation"), LOCTEXT("AllRotation_ToolTip", "Causes this section to affect the rotation of the transform"), FNewMenuDelegate::CreateLambda([Sequencer, MakeUIAction](FMenuBuilder& SubMenuBuilder){ SubMenuBuilder.AddMenuEntry( LOCTEXT("RotationX", "Roll"), LOCTEXT("RotationX_ToolTip", "Causes this section to affect the roll channel the transform's rotation"), FSlateIcon(), MakeUIAction(EMovieSceneTransformChannel::RotationX, Sequencer), NAME_None, EUserInterfaceActionType::ToggleButton); SubMenuBuilder.AddMenuEntry( LOCTEXT("RotationY", "Pitch"), LOCTEXT("RotationY_ToolTip", "Causes this section to affect the pitch channel the transform's rotation"), FSlateIcon(), MakeUIAction(EMovieSceneTransformChannel::RotationY, Sequencer), NAME_None, EUserInterfaceActionType::ToggleButton); SubMenuBuilder.AddMenuEntry( LOCTEXT("RotationZ", "Yaw"), LOCTEXT("RotationZ_ToolTip", "Causes this section to affect the yaw channel the transform's rotation"), FSlateIcon(), MakeUIAction(EMovieSceneTransformChannel::RotationZ, Sequencer), NAME_None, EUserInterfaceActionType::ToggleButton); }), MakeUIAction(EMovieSceneTransformChannel::Rotation, Sequencer), NAME_None, EUserInterfaceActionType::ToggleButton)
237 Вызывает MenuBuilder.EndSection()
```

<a id="sym-1064786"></a>

## FSubSection::BuildSectionContextMenu::__anonbb7935480102

Source/Editor/MovieSceneTools/Private/TrackEditors/SubTrackEditor.cpp, строка 90 · function

```
FSubSection::BuildSectionContextMenu::__anonbb7935480102(FMenuBuilder& InMenuBuilder)
```

Лямбда AST · строки 90–90

```
90 Захват лямбды — [this, Section]
90 Вызывает SubTrackEditor.Pin()->AddTakesMenu(Section, InMenuBuilder)
```

<a id="sym-1064787"></a>

## FSubSection::BuildSectionContextMenu::__anonbb7935480202

Source/Editor/MovieSceneTools/Private/TrackEditors/SubTrackEditor.cpp, строка 126 · function

```
FSubSection::BuildSectionContextMenu::__anonbb7935480202
```

Лямбда AST · строки 126–126

```
126 Захват лямбды — []
126 Возвращает true
```

<a id="sym-1064788"></a>

## FSubSection::BuildSectionContextMenu::__anonbb7935480302

Source/Editor/MovieSceneTools/Private/TrackEditors/SubTrackEditor.cpp, строка 136 · function

```
FSubSection::BuildSectionContextMenu::__anonbb7935480302(EMovieSceneTransformChannel ChannelsToToggle, const TSharedPtr<ISequencer>& Sequencer)
```

Лямбда AST · строки 136–171

```
135 Захват лямбды — [Section]
137 Возвращает FUIAction( FExecuteAction::CreateLambda([Section, ChannelsToToggle, Sequencer] { FScopedTransaction Transaction(LOCTEXT("SetActiveChannelsTransaction", "Set Active Channels")); Section->Modify(); EMovieSceneTransformChannel Channels = Section->GetMask().GetChannels(); if (EnumHasAllFlags(Channels, ChannelsToToggle) || (Channels & ChannelsToToggle) == EMovieSceneTransformChannel::None) { Section->SetMask(Section->GetMask().GetChannels() ^ ChannelsToToggle); } else { Section->SetMask(Section->GetMask().GetChannels() | ChannelsToToggle); } Sequencer->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::MovieSceneStructureItemsChanged); } ), FCanExecuteAction(), FGetActionCheckState::CreateLambda([Section, ChannelsToToggle] { EMovieSceneTransformChannel Channels = Section->GetMask().GetChannels(); if (EnumHasAllFlags(Channels, ChannelsToToggle)) { return ECheckBoxState::Checked; } if (EnumHasAnyFlags(Channels, ChannelsToToggle)) { return ECheckBoxState::Undetermined; } return ECheckBoxState::Unchecked; }) )
```

<a id="sym-1064789"></a>

## FSubSection::BuildSectionContextMenu::__anonbb7935480302::__anonbb7935480402

Source/Editor/MovieSceneTools/Private/TrackEditors/SubTrackEditor.cpp, строка 139 · function

```
FSubSection::BuildSectionContextMenu::__anonbb7935480302::__anonbb7935480402
```

Лямбда AST · строки 139–154

```
138 Захват лямбды — [Section, ChannelsToToggle, Sequencer]
140 Объявляет — FScopedTransaction Transaction(LOCTEXT("SetActiveChannelsTransaction", "Set Active Channels"));
141 Вызывает Section->Modify()
142 Объявляет — EMovieSceneTransformChannel Channels = Section->GetMask().GetChannels();
144 Если (EnumHasAllFlags(Channels, ChannelsToToggle) || (Channels & ChannelsToToggle) == EMovieSceneTransformChannel::None)
146   Вызывает Section->SetMask(Section->GetMask().GetChannels() ^ ChannelsToToggle)
148 Иначе
150   Вызывает Section->SetMask(Section->GetMask().GetChannels() | ChannelsToToggle)
153 Вызывает Sequencer->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::MovieSceneStructureItemsChanged)
```

<a id="sym-1064790"></a>

## FSubSection::BuildSectionContextMenu::__anonbb7935480302::__anonbb7935480502

Source/Editor/MovieSceneTools/Private/TrackEditors/SubTrackEditor.cpp, строка 158 · function

```
FSubSection::BuildSectionContextMenu::__anonbb7935480302::__anonbb7935480502
```

Лямбда AST · строки 158–169

```
157 Захват лямбды — [Section, ChannelsToToggle]
159 Объявляет — EMovieSceneTransformChannel Channels = Section->GetMask().GetChannels();
160 Если (EnumHasAllFlags(Channels, ChannelsToToggle))
162   Возвращает ECheckBoxState::Checked
164 Если (EnumHasAnyFlags(Channels, ChannelsToToggle))
166   Возвращает ECheckBoxState::Undetermined
168 Возвращает ECheckBoxState::Unchecked
```

<a id="sym-1064791"></a>

## FSubSection::BuildSectionContextMenu::__anonbb7935480602

Source/Editor/MovieSceneTools/Private/TrackEditors/SubTrackEditor.cpp, строка 178 · function

```
FSubSection::BuildSectionContextMenu::__anonbb7935480602(FMenuBuilder& SubMenuBuilder)
```

Лямбда AST · строки 178–216

```
178 Захват лямбды — [Sequencer, MakeUIAction]
180 Объявляет — const EAxisList::Type XAxis = EAxisList::Forward;
181 Объявляет — const EAxisList::Type YAxis = EAxisList::Left;
182 Объявляет — const EAxisList::Type ZAxis = EAxisList::Up;
184 Объявляет — const int32 NumMenuItems = 3;
185 Объявляет — TStaticArray<TFunction<void()>, NumMenuItems> MenuConstructors = { [&SubMenuBuilder, MakeUIAction, Sequencer, XAxis]() { SubMenuBuilder.AddMenuEntry( AxisDisplayInfo::GetAxisDisplayName(XAxis), FText::Format(LOCTEXT("ActivateTranslationChannel_Tooltip", "Causes this section to affect the {0} channel of the transform's translation"), AxisDisplayInfo::GetAxisDisplayName(XAxis)), FSlateIcon(), MakeUIAction(EMovieSceneTransformChannel::TranslationX, Sequencer), NAME_None, EUserInterfaceActionType::ToggleButton); }, [&SubMenuBuilder, MakeUIAction, Sequencer, YAxis]() { SubMenuBuilder.AddMenuEntry( AxisDisplayInfo::GetAxisDisplayName(YAxis), FText::Format(LOCTEXT("ActivateTranslationChannel_Tooltip", "Causes this section to affect the {0} channel of the transform's translation"), AxisDisplayInfo::GetAxisDisplayName(YAxis)), FSlateIcon(), MakeUIAction(EMovieSceneTransformChannel::TranslationY, Sequencer), NAME_None, EUserInterfaceActionType::ToggleButton); }, [&SubMenuBuilder, MakeUIAction, Sequencer, ZAxis]() { SubMenuBuilder.AddMenuEntry( AxisDisplayInfo::GetAxisDisplayName(ZAxis), FText::Format(LOCTEXT("ActivateTranslationChannel_Tooltip", "Causes this section to affect the {0} channel of the transform's translation"), AxisDisplayInfo::GetAxisDisplayName(ZAxis)), FSlateIcon(), MakeUIAction(EMovieSceneTransformChannel::TranslationZ, Sequencer), NAME_None, EUserInterfaceActionType::ToggleButton); } };
210 Объявляет — const FIntVector4 Swizzle = AxisDisplayInfo::GetTransformAxisSwizzle();
211 Цикл — for (int32 MenuItemIndex = 0; MenuItemIndex < NumMenuItems; MenuItemIndex++)
213   Объявляет — const int32 SwizzledComponentIndex = Swizzle[MenuItemIndex];
214   Вызывает MenuConstructors[SwizzledComponentIndex]()
```

<a id="sym-1064792"></a>

## FSubSection::BuildSectionContextMenu::__anonbb7935480602::__anonbb7935480702

Source/Editor/MovieSceneTools/Private/TrackEditors/SubTrackEditor.cpp, строка 187 · function

```
FSubSection::BuildSectionContextMenu::__anonbb7935480602::__anonbb7935480702()
```

Лямбда AST · строки 187–193

```
186 Захват лямбды — [&SubMenuBuilder, MakeUIAction, Sequencer, XAxis]
188 Вызывает SubMenuBuilder.AddMenuEntry( AxisDisplayInfo::GetAxisDisplayName(XAxis), FText::Format(LOCTEXT("ActivateTranslationChannel_Tooltip", "Causes this section to affect the {0} channel of the transform's translation"), AxisDisplayInfo::GetAxisDisplayName(XAxis)), FSlateIcon(), MakeUIAction(EMovieSceneTransformChannel::TranslationX, Sequencer), NAME_None, EUserInterfaceActionType::ToggleButton)
```

<a id="sym-1064793"></a>

## FSubSection::BuildSectionContextMenu::__anonbb7935480602::__anonbb7935480802

Source/Editor/MovieSceneTools/Private/TrackEditors/SubTrackEditor.cpp, строка 195 · function

```
FSubSection::BuildSectionContextMenu::__anonbb7935480602::__anonbb7935480802()
```

Лямбда AST · строки 195–200

```
194 Захват лямбды — [&SubMenuBuilder, MakeUIAction, Sequencer, YAxis]
196 Вызывает SubMenuBuilder.AddMenuEntry( AxisDisplayInfo::GetAxisDisplayName(YAxis), FText::Format(LOCTEXT("ActivateTranslationChannel_Tooltip", "Causes this section to affect the {0} channel of the transform's translation"), AxisDisplayInfo::GetAxisDisplayName(YAxis)), FSlateIcon(), MakeUIAction(EMovieSceneTransformChannel::TranslationY, Sequencer), NAME_None, EUserInterfaceActionType::ToggleButton)
```

<a id="sym-1064794"></a>

## FSubSection::BuildSectionContextMenu::__anonbb7935480602::__anonbb7935480902

Source/Editor/MovieSceneTools/Private/TrackEditors/SubTrackEditor.cpp, строка 202 · function

```
FSubSection::BuildSectionContextMenu::__anonbb7935480602::__anonbb7935480902()
```

Лямбда AST · строки 202–207

```
201 Захват лямбды — [&SubMenuBuilder, MakeUIAction, Sequencer, ZAxis]
203 Вызывает SubMenuBuilder.AddMenuEntry( AxisDisplayInfo::GetAxisDisplayName(ZAxis), FText::Format(LOCTEXT("ActivateTranslationChannel_Tooltip", "Causes this section to affect the {0} channel of the transform's translation"), AxisDisplayInfo::GetAxisDisplayName(ZAxis)), FSlateIcon(), MakeUIAction(EMovieSceneTransformChannel::TranslationZ, Sequencer), NAME_None, EUserInterfaceActionType::ToggleButton)
```

<a id="sym-1064795"></a>

## FSubSection::BuildSectionContextMenu::__anonbb7935480a02

Source/Editor/MovieSceneTools/Private/TrackEditors/SubTrackEditor.cpp, строка 223 · function

```
FSubSection::BuildSectionContextMenu::__anonbb7935480a02(FMenuBuilder& SubMenuBuilder)
```

Лямбда AST · строки 223–233

```
223 Захват лямбды — [Sequencer, MakeUIAction]
224 Вызывает SubMenuBuilder.AddMenuEntry( LOCTEXT("RotationX", "Roll"), LOCTEXT("RotationX_ToolTip", "Causes this section to affect the roll channel the transform's rotation"), FSlateIcon(), MakeUIAction(EMovieSceneTransformChannel::RotationX, Sequencer), NAME_None, EUserInterfaceActionType::ToggleButton)
227 Вызывает SubMenuBuilder.AddMenuEntry( LOCTEXT("RotationY", "Pitch"), LOCTEXT("RotationY_ToolTip", "Causes this section to affect the pitch channel the transform's rotation"), FSlateIcon(), MakeUIAction(EMovieSceneTransformChannel::RotationY, Sequencer), NAME_None, EUserInterfaceActionType::ToggleButton)
230 Вызывает SubMenuBuilder.AddMenuEntry( LOCTEXT("RotationZ", "Yaw"), LOCTEXT("RotationZ_ToolTip", "Causes this section to affect the yaw channel the transform's rotation"), FSlateIcon(), MakeUIAction(EMovieSceneTransformChannel::RotationZ, Sequencer), NAME_None, EUserInterfaceActionType::ToggleButton)
```

<a id="sym-1064796"></a>

## FSubSection::TogglePlayableDirectly

Source/Editor/MovieSceneTools/Private/TrackEditors/SubTrackEditor.cpp, строка 240 · function

```
void FSubSection::TogglePlayableDirectly()
```

AST · строки 240–264

```
242 Объявляет — TSharedPtr<ISequencer> Sequencer = GetSequencer();
243 Если (Sequencer)
245   Объявляет — FScopedTransaction Transaction(LOCTEXT("SetPlayableDirectly_Transaction", "Set Playable Directly"));
247   Объявляет — TArray<UMovieSceneSection*> SelectedSections;
248   Вызывает Sequencer->GetSelectedSections(SelectedSections)
250   Объявляет — const bool bNewPlayableDirectly = IsPlayableDirectly() != ECheckBoxState::Checked;
252   Перебор — for (UMovieSceneSection* Section : SelectedSections)
254     Если (UMovieSceneSubSection* SubSection = Cast<UMovieSceneSubSection>(Section))
256       Объявляет — UMovieSceneSequence* Sequence = SubSection->GetSequence();
257       Если (Sequence->IsPlayableDirectly() != bNewPlayableDirectly)
259         Вызывает Sequence->SetPlayableDirectly(bNewPlayableDirectly)
```

<a id="sym-1064797"></a>

## FSubSection::IsPlayableDirectly

Source/Editor/MovieSceneTools/Private/TrackEditors/SubTrackEditor.cpp, строка 266 · function

```
ECheckBoxState FSubSection::IsPlayableDirectly() const
```

AST · строки 266–297

```
268 Объявляет — ECheckBoxState CheckboxState = ECheckBoxState::Undetermined;
270 Объявляет — TSharedPtr<ISequencer> Sequencer = GetSequencer();
271 Если (Sequencer)
273   Объявляет — TArray<UMovieSceneSection*> SelectedSections;
274   Вызывает Sequencer->GetSelectedSections(SelectedSections)
276   Перебор — for (UMovieSceneSection* Section : SelectedSections)
278     Если (UMovieSceneSubSection* SubSection = Cast<UMovieSceneSubSection>(Section))
280       Объявляет — UMovieSceneSequence* Sequence = SubSection->GetSequence();
281       Если (Sequence)
283         Если (CheckboxState == ECheckBoxState::Undetermined)
285           Записывает в CheckboxState значение Sequence->IsPlayableDirectly() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
287         Иначе
287           Если (CheckboxState == ECheckBoxState::Checked != Sequence->IsPlayableDirectly())
289             Возвращает ECheckBoxState::Undetermined
296 Возвращает CheckboxState
```

<a id="sym-1064798"></a>

## FSubSection::IsReadOnly

Source/Editor/MovieSceneTools/Private/TrackEditors/SubTrackEditor.cpp, строка 299 · function

```
bool FSubSection::IsReadOnly() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 299–303

```
302 Возвращает false
```

<a id="sym-1064799"></a>

## FSubTrackEditor::FSubTrackEditor

Source/Editor/MovieSceneTools/Private/TrackEditors/SubTrackEditor.cpp, строка 315 · function

```
FSubTrackEditor::FSubTrackEditor(TSharedRef<ISequencer> InSequencer)
```

AST · строки 315–317

```
316 Инициализирует — : FKeyframeTrackEditor<UMovieSceneSubTrack>(InSequencer)
317 Пустое тело функции.
```

<a id="sym-1064800"></a>

## FSubTrackEditor::BuildAddTrackMenu

Source/Editor/MovieSceneTools/Private/TrackEditors/SubTrackEditor.cpp, строка 323 · function

```
void FSubTrackEditor::BuildAddTrackMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 323–334

```
325 Вызывает MenuBuilder.AddMenuEntry( GetSubTrackName(), GetSubTrackToolTip(), FSlateIcon(FAppStyle::GetAppStyleSetName(), GetSubTrackBrushName()), FUIAction( FExecuteAction::CreateRaw(this, &FSubTrackEditor::HandleAddSubTrackMenuEntryExecute), FCanExecuteAction::CreateRaw(this, &FSubTrackEditor::HandleAddSubTrackMenuEntryCanExecute) ) )
```

<a id="sym-1064801"></a>

## FSubTrackEditor::BuildOutlinerEditWidget

Source/Editor/MovieSceneTools/Private/TrackEditors/SubTrackEditor.cpp, строка 336 · function

```
TSharedPtr<SWidget> FSubTrackEditor::BuildOutlinerEditWidget(const FGuid & ObjectBinding,UMovieSceneTrack * Track,const FBuildEditWidgetParams & Params)
```

AST · строки 336–339

```
338 Возвращает UE::Sequencer::MakeAddButton(GetSubTrackName(), FOnGetContent::CreateSP(this, &FSubTrackEditor::HandleAddSubSequenceComboButtonGetMenuContent, Params.ViewModel.AsWeak()), Params.ViewModel)
```

<a id="sym-1064802"></a>

## FSubTrackEditor::GetOriginKeys

Source/Editor/MovieSceneTools/Private/TrackEditors/SubTrackEditor.cpp, строка 342 · function

```
void FSubTrackEditor::GetOriginKeys(const FVector & CurrentPosition,const FRotator & CurrentRotation,const EMovieSceneTransformChannel ChannelsToKey,UMovieSceneSection * Section,FGeneratedTrackKeys & OutGeneratedKeys)
```

AST · строки 342–360

```
344 Объявляет — FMovieSceneChannelProxy& SectionChannelProxy = Section->GetChannelProxy();
345 Объявляет — TMovieSceneChannelHandle<FMovieSceneDoubleChannel> ChannelHandles[] = { SectionChannelProxy.GetChannelByName<FMovieSceneDoubleChannel>("Override.Location.X"), SectionChannelProxy.GetChannelByName<FMovieSceneDoubleChannel>("Override.Location.Y"), SectionChannelProxy.GetChannelByName<FMovieSceneDoubleChannel>("Override.Location.Z"), SectionChannelProxy.GetChannelByName<FMovieSceneDoubleChannel>("Override.Rotation.X"), SectionChannelProxy.GetChannelByName<FMovieSceneDoubleChannel>("Override.Rotation.Y"), SectionChannelProxy.GetChannelByName<FMovieSceneDoubleChannel>("Override.Rotation.Z") };
354 Вызывает OutGeneratedKeys.Add(FMovieSceneChannelValueSetter::Create<FMovieSceneDoubleChannel>(ChannelHandles[0].GetChannelIndex(), CurrentPosition.X, EnumHasAnyFlags(ChannelsToKey, EMovieSceneTransformChannel::TranslationX)))
355 Вызывает OutGeneratedKeys.Add(FMovieSceneChannelValueSetter::Create<FMovieSceneDoubleChannel>(ChannelHandles[1].GetChannelIndex(), CurrentPosition.Y, EnumHasAnyFlags(ChannelsToKey, EMovieSceneTransformChannel::TranslationY)))
356 Вызывает OutGeneratedKeys.Add(FMovieSceneChannelValueSetter::Create<FMovieSceneDoubleChannel>(ChannelHandles[2].GetChannelIndex(), CurrentPosition.Z, EnumHasAnyFlags(ChannelsToKey, EMovieSceneTransformChannel::TranslationZ)))
357 Вызывает OutGeneratedKeys.Add(FMovieSceneChannelValueSetter::Create<FMovieSceneDoubleChannel>(ChannelHandles[3].GetChannelIndex(), CurrentRotation.Roll, EnumHasAnyFlags(ChannelsToKey, EMovieSceneTransformChannel::RotationX)))
358 Вызывает OutGeneratedKeys.Add(FMovieSceneChannelValueSetter::Create<FMovieSceneDoubleChannel>(ChannelHandles[4].GetChannelIndex(), CurrentRotation.Pitch, EnumHasAnyFlags(ChannelsToKey, EMovieSceneTransformChannel::RotationY)))
359 Вызывает OutGeneratedKeys.Add(FMovieSceneChannelValueSetter::Create<FMovieSceneDoubleChannel>(ChannelHandles[5].GetChannelIndex(), CurrentRotation.Yaw, EnumHasAnyFlags(ChannelsToKey, EMovieSceneTransformChannel::RotationZ)))
```

<a id="sym-1064803"></a>

## FSubTrackEditor::CreateTrackEditor

Source/Editor/MovieSceneTools/Private/TrackEditors/SubTrackEditor.cpp, строка 362 · function

```
TSharedRef<ISequencerTrackEditor> FSubTrackEditor::CreateTrackEditor(TSharedRef<ISequencer> InSequencer)
```

AST · строки 362–365

```
364 Возвращает MakeShareable(new FSubTrackEditor(InSequencer))
```

<a id="sym-1064804"></a>

## FSubTrackEditor::GetPreviousKey

Source/Editor/MovieSceneTools/Private/TrackEditors/SubTrackEditor.cpp, строка 367 · function

```
int32 FSubTrackEditor::GetPreviousKey(FMovieSceneDoubleChannel & Channel,FFrameNumber Time)
```

AST · строки 367–384

```
369 Объявляет — TArray<FFrameNumber> KeyTimes;
370 Объявляет — TArray<FKeyHandle> KeyHandles;
372 Объявляет — TRange<FFrameNumber> Range;
373 Вызывает Range.SetLowerBound(TRangeBound<FFrameNumber>::Open())
374 Вызывает Range.SetUpperBound(TRangeBound<FFrameNumber>::Exclusive(Time))
375 Вызывает Channel.GetData().GetKeys(Range, &KeyTimes, &KeyHandles)
377 Если (KeyHandles.Num() <= 0)
379   Возвращает INDEX_NONE
382 Объявляет — int32 Index = Channel.GetData().GetIndex(KeyHandles[KeyHandles.Num() - 1]);
383 Возвращает Index
```

<a id="sym-1064805"></a>

## FSubTrackEditor::UnwindChannel

Source/Editor/MovieSceneTools/Private/TrackEditors/SubTrackEditor.cpp, строка 386 · function

```
double FSubTrackEditor::UnwindChannel(const double & OldValue,double NewValue)
```

AST · строки 386–397

```
388 Цикл с условием — while( NewValue - OldValue > 180.0f )
390   Обновляет NewValue операцией -= с 360.0f
392 Цикл с условием — while( NewValue - OldValue < -180.0f )
394   Обновляет NewValue операцией += с 360.0f
396 Возвращает NewValue
```

<a id="sym-1064806"></a>

## FSubTrackEditor::GetDisplayName

Source/Editor/MovieSceneTools/Private/TrackEditors/SubTrackEditor.cpp, строка 399 · function

```
FText FSubTrackEditor::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "SubsequenceTrackEditor_DisplayName", "Subsequence". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 399–402

```
401 Возвращает LOCTEXT("SubsequenceTrackEditor_DisplayName", "Subsequence")
```

<a id="sym-1064807"></a>

## FSubTrackEditor::ProcessKeyOperation

Source/Editor/MovieSceneTools/Private/TrackEditors/SubTrackEditor.cpp, строка 404 · function

```
void FSubTrackEditor::ProcessKeyOperation(FFrameNumber InKeyTime,const UE::Sequencer::FKeyOperation & Operation,ISequencer & InSequencer,TArray<UE::Sequencer::FAddKeyResult> * OutResults)
```

AST · строки 404–414

```
406 Объявляет — using namespace UE::Sequencer;
408 Объявляет — auto Iterator = [this, InKeyTime, &InSequencer, OutResults](UMovieSceneTrack* Track, TArrayView<const UE::Sequencer::FKeySectionOperation> Operations) { this->ProcessKeyOperationInternal(Operations, InSequencer, InKeyTime, OutResults); };
413 Вызывает Operation.IterateOperations(Iterator)
```

<a id="sym-1064808"></a>

## FSubTrackEditor::ProcessKeyOperation::__anonbb7935480b02

Source/Editor/MovieSceneTools/Private/TrackEditors/SubTrackEditor.cpp, строка 409 · function

```
FSubTrackEditor::ProcessKeyOperation::__anonbb7935480b02(UMovieSceneTrack* Track, TArrayView<const UE::Sequencer::FKeySectionOperation> Operations)
```

Лямбда AST · строки 409–411

```
408 Захват лямбды — [this, InKeyTime, &InSequencer, OutResults]
410 Вызывает this->ProcessKeyOperationInternal(Operations, InSequencer, InKeyTime, OutResults)
```

<a id="sym-1064809"></a>

## FSubTrackEditor::ProcessKeyOperationInternal

Source/Editor/MovieSceneTools/Private/TrackEditors/SubTrackEditor.cpp, строка 416 · function

```
void FSubTrackEditor::ProcessKeyOperationInternal(TArrayView<const UE::Sequencer::FKeySectionOperation> SectionsToKey,ISequencer & InSequencer,FFrameNumber KeyTime,TArray<UE::Sequencer::FAddKeyResult> * OutResults)
```

AST · строки 416–500

```
418 Объявляет — using namespace UE::Sequencer;
420 Цикл — for (int32 Index = 0; Index < SectionsToKey.Num(); ++Index)
422   Перебор — for (TSharedPtr<IKeyArea> KeyArea : SectionsToKey[Index].KeyAreas)
424     Объявляет — UMovieSceneSubSection* SubSection = Cast<UMovieSceneSubSection>(SectionsToKey[Index].Section->GetSectionObject());
425     Объявляет — FMovieSceneChannelHandle Handle = KeyArea->GetChannel();
426     Если (Handle.GetChannelTypeName() == FMovieSceneDoubleChannel::StaticStruct()->GetFName() && SubSection)
428       Объявляет — FMovieSceneDoubleChannel* Channel = static_cast<FMovieSceneDoubleChannel*>(Handle.Get());
430       Если (ensureAlwaysMsgf(Channel, TEXT("Channel: %s for Key Area %s does not exist. Keying may not function properly"), *Handle.GetChannelTypeName().ToString(), *KeyArea->GetName().ToString()))
432         Объявляет — double Value = 0.0;
434         Объявляет — FTransform RawTransformOrigin = GetTransformOriginDataForSubSection(SubSection);
435         Объявляет — TOptional<FVector> KeyPosition = SubSection->GetKeyPreviewPosition();
436         Объявляет — TOptional<FRotator> KeyRotation = SubSection->GetKeyPreviewRotation();
437         Операция — ;
438         Выбор ветви — switch (Handle.GetChannelIndex())
440           Ветка 0
441             Записывает в Value значение KeyPosition.IsSet() ? KeyPosition.GetValue().X : RawTransformOrigin.GetLocation().X
442             Выходит из ближайшего цикла или switch — break;
443           Ветка 1
444             Записывает в Value значение KeyPosition.IsSet() ? KeyPosition.GetValue().Y : RawTransformOrigin.GetLocation().Y
445             Выходит из ближайшего цикла или switch — break;
446           Ветка 2
447             Записывает в Value значение KeyPosition.IsSet() ? KeyPosition.GetValue().Z : RawTransformOrigin.GetLocation().Z
448             Выходит из ближайшего цикла или switch — break;
449           Ветка 3
450             Записывает в Value значение KeyRotation.IsSet() ? KeyRotation.GetValue().Roll : RawTransformOrigin.Rotator().Roll
451             Выходит из ближайшего цикла или switch — break;
452           Ветка 4
453             Записывает в Value значение KeyRotation.IsSet() ? KeyRotation.GetValue().Pitch : RawTransformOrigin.Rotator().Pitch
454             Выходит из ближайшего цикла или switch — break;
455           Ветка 5
456             Записывает в Value значение KeyRotation.IsSet() ? KeyRotation.GetValue().Yaw : RawTransformOrigin.Rotator().Yaw
457             Выходит из ближайшего цикла или switch — break;
458           Ветка default
459             Записывает в Value значение 0.0
462         Если (KeyArea->GetName() == "Rotation.X" || KeyArea->GetName() == "Rotation.Y" || KeyArea->GetName() == "Rotation.Z")
466           Объявляет — int32 PreviousKey = GetPreviousKey(*Channel, KeyTime);
467           Если (PreviousKey != INDEX_NONE && PreviousKey < Channel->GetData().GetValues().Num())
469             Объявляет — double OldValue = Channel->GetData().GetValues()[PreviousKey].Value;
470             Записывает в Value значение UnwindChannel(OldValue, Value)
474         Объявляет — EMovieSceneKeyInterpolation Interpolation = GetInterpolationMode(Channel, KeyTime, InSequencer.GetKeyInterpolation());
475         Объявляет — FKeyHandle KeyHandle = AddKeyToChannel(Channel, KeyTime, Value, Interpolation);
477         Если (OutResults)
479           Объявляет — FAddKeyResult Result;
480           Записывает в Result.KeyArea значение KeyArea
481           Записывает в Result.KeyHandle значение KeyHandle
482           Вызывает OutResults->Add(Result)
486     Иначе
488       Объявляет — FKeyHandle KeyHandle = KeyArea->AddOrUpdateKey(KeyTime, FGuid(), InSequencer);
490       Если (OutResults)
492         Объявляет — FAddKeyResult Result;
493         Записывает в Result.KeyArea значение KeyArea
494         Записывает в Result.KeyHandle значение KeyHandle
495         Вызывает OutResults->Add(Result)
```

<a id="sym-1064810"></a>

## FSubTrackEditor::MakeSectionInterface

Source/Editor/MovieSceneTools/Private/TrackEditors/SubTrackEditor.cpp, строка 503 · function

```
TSharedRef<ISequencerSection> FSubTrackEditor::MakeSectionInterface(UMovieSceneSection & SectionObject,UMovieSceneTrack & Track,FGuid ObjectBinding)
```

AST · строки 503–506

```
505 Возвращает MakeShareable(new FSubSection(GetSequencer(), SectionObject, SharedThis(this)))
```

<a id="sym-1064811"></a>

## FSubTrackEditor::CanHandleAssetAdded

Source/Editor/MovieSceneTools/Private/TrackEditors/SubTrackEditor.cpp, строка 509 · function

```
bool FSubTrackEditor::CanHandleAssetAdded(UMovieSceneSequence * Sequence) const
```

AST · строки 509–513

```
512 Возвращает Sequence->GetMovieScene()->GetCameraCutTrack() == nullptr
```

<a id="sym-1064812"></a>

## FSubTrackEditor::HandleAssetAdded

Source/Editor/MovieSceneTools/Private/TrackEditors/SubTrackEditor.cpp, строка 515 · function

```
bool FSubTrackEditor::HandleAssetAdded(UObject * Asset,const FGuid & TargetObjectGuid)
```

AST · строки 515–558

```
517 Объявляет — UMovieSceneSequence* Sequence = Cast<UMovieSceneSequence>(Asset);
519 Если (Sequence == nullptr)
521   Возвращает false
524 Если (!SupportsSequence(Sequence))
526   Возвращает false
529 Если (!CanHandleAssetAdded(Sequence))
531   Возвращает false
534 Если (Sequence->GetMovieScene()->GetPlaybackRange().IsEmpty())
536   Объявляет — FNotificationInfo Info(FText::Format(LOCTEXT("InvalidSequenceDuration", "Invalid level sequence {0}. The sequence has no duration."), Sequence->GetDisplayName()));
537   Записывает в Info.bUseLargeFont значение false
538   Вызывает FSlateNotificationManager::Get().AddNotification(Info)
539   Возвращает false
542 Если (CanAddSubSequence(*Sequence))
544   Объявляет — const FScopedTransaction Transaction(FText::Join(FText::FromString(" "), LOCTEXT("AddText", "Add"), GetSubTrackName()));
546   Объявляет — int32 RowIndex = INDEX_NONE;
547   Объявляет — UMovieSceneTrack* Track = nullptr;
548   Вызывает AnimatablePropertyChanged(FOnKeyProperty::CreateRaw(this, &FSubTrackEditor::HandleSequenceAdded, Sequence, Track, RowIndex))
550   Возвращает true
553 Объявляет — FNotificationInfo Info(FText::Format( LOCTEXT("InvalidSequence", "Invalid level sequence {0}. There could be a circular dependency or the sequences are not compatible."), Sequence->GetDisplayName()));
554 Записывает в Info.bUseLargeFont значение false
555 Вызывает FSlateNotificationManager::Get().AddNotification(Info)
557 Возвращает false
```

<a id="sym-1064813"></a>

## FSubTrackEditor::SupportsSequence

Source/Editor/MovieSceneTools/Private/TrackEditors/SubTrackEditor.cpp, строка 560 · function

```
bool FSubTrackEditor::SupportsSequence(UMovieSceneSequence * InSequence) const
```

AST · строки 560–564

```
562 Объявляет — ETrackSupport TrackSupported = InSequence ? InSequence->IsTrackSupported(UMovieSceneSubTrack::StaticClass()) : ETrackSupport::NotSupported;
563 Возвращает TrackSupported == ETrackSupport::Supported
```

<a id="sym-1064814"></a>

## FSubTrackEditor::SupportsType

Source/Editor/MovieSceneTools/Private/TrackEditors/SubTrackEditor.cpp, строка 566 · function

```
bool FSubTrackEditor::SupportsType(TSubclassOf<UMovieSceneTrack> Type) const
```

AST · строки 566–569

```
568 Возвращает Type == GetSubTrackClass()
```

<a id="sym-1064815"></a>

## FSubTrackEditor::GetIconBrush

Source/Editor/MovieSceneTools/Private/TrackEditors/SubTrackEditor.cpp, строка 571 · function

```
const FSlateBrush * FSubTrackEditor::GetIconBrush() const
```

AST · строки 571–574

```
573 Возвращает FAppStyle::GetBrush(GetSubTrackBrushName())
```

<a id="sym-1064816"></a>

## FSubTrackEditor::OnAllowDrop

Source/Editor/MovieSceneTools/Private/TrackEditors/SubTrackEditor.cpp, строка 576 · function

```
bool FSubTrackEditor::OnAllowDrop(const FDragDropEvent & DragDropEvent,FSequencerDragDropParams & DragDropParams)
```

AST · строки 576–640

```
578 Если (!DragDropParams.Track.IsValid())
580   Возвращает false
583 Если (!DragDropParams.Track.Get()->IsA(GetSubTrackClass()))
585   Возвращает false
588 Объявляет — TSharedPtr<FDragDropOperation> Operation = DragDropEvent.GetOperation();
590 Если (!Operation.IsValid() || !Operation->IsOfType<FAssetDragDropOp>() )
592   Возвращает false
595 Объявляет — TSharedPtr<ISequencer> SequencerPtr = GetSequencer();
596 Если (!SequencerPtr)
598   Возвращает false
601 Объявляет — UMovieSceneSequence* FocusedSequence = SequencerPtr->GetFocusedMovieSceneSequence();
602 Если (!FocusedSequence)
604   Возвращает false
607 Объявляет — TSharedPtr<FAssetDragDropOp> DragDropOp = StaticCastSharedPtr<FAssetDragDropOp>( Operation );
609 Объявляет — TOptional<FFrameNumber> LongestLengthInFrames;
610 Перебор — for (const FAssetData& AssetData : DragDropOp->GetAssets())
612   Если (!MovieSceneToolHelpers::IsValidAsset(FocusedSequence, AssetData))
614     Переходит к следующей итерации — continue;
617   Объявляет — UMovieSceneSequence* Sequence = Cast<UMovieSceneSequence>(AssetData.GetAsset());
618   Если (Sequence && CanAddSubSequence(*Sequence))
620     Объявляет — FFrameRate TickResolution = SequencerPtr->GetFocusedTickResolution();
622     Объявляет — const FQualifiedFrameTime InnerDuration = FQualifiedFrameTime( UE::MovieScene::DiscreteSize(Sequence->GetMovieScene()->GetPlaybackRange()), Sequence->GetMovieScene()->GetTickResolution());
626     Объявляет — FFrameNumber LengthInFrames = InnerDuration.ConvertTo(TickResolution).FrameNumber;
629     Записывает в LongestLengthInFrames значение FMath::Max(LongestLengthInFrames.Get(FFrameNumber(0)), LengthInFrames)
633 Если (LongestLengthInFrames.IsSet())
635   Записывает в DragDropParams.FrameRange значение TRange<FFrameNumber>(DragDropParams.FrameNumber, DragDropParams.FrameNumber + LongestLengthInFrames.GetValue())
636   Возвращает true
639 Возвращает false
```

<a id="sym-1064817"></a>

## FSubTrackEditor::OnDrop

Source/Editor/MovieSceneTools/Private/TrackEditors/SubTrackEditor.cpp, строка 642 · function

```
FReply FSubTrackEditor::OnDrop(const FDragDropEvent & DragDropEvent,const FSequencerDragDropParams & DragDropParams)
```

AST · строки 642–699

```
644 Если (!DragDropParams.Track.IsValid())
646   Возвращает FReply::Unhandled()
649 Если (!DragDropParams.Track.Get()->IsA(GetSubTrackClass()))
651   Возвращает FReply::Unhandled()
654 Объявляет — TSharedPtr<FDragDropOperation> Operation = DragDropEvent.GetOperation();
656 Если (!Operation.IsValid() || !Operation->IsOfType<FAssetDragDropOp>() )
658   Возвращает FReply::Unhandled()
661 Объявляет — TSharedPtr<ISequencer> SequencerPtr = GetSequencer();
662 Если (!SequencerPtr)
664   Возвращает FReply::Unhandled()
667 Объявляет — UMovieSceneSequence* FocusedSequence = SequencerPtr->GetFocusedMovieSceneSequence();
668 Если (!FocusedSequence)
670   Возвращает FReply::Unhandled()
673 Объявляет — const FScopedTransaction Transaction(LOCTEXT("DropAssets", "Drop Assets"));
675 Объявляет — TSharedPtr<FAssetDragDropOp> DragDropOp = StaticCastSharedPtr<FAssetDragDropOp>( Operation );
677 Вызывает FMovieSceneTrackEditor::BeginKeying(DragDropParams.FrameNumber)
679 Объявляет — bool bAnyDropped = false;
680 Перебор — for (const FAssetData& AssetData : DragDropOp->GetAssets())
682   Если (!MovieSceneToolHelpers::IsValidAsset(FocusedSequence, AssetData))
684     Переходит к следующей итерации — continue;
687   Объявляет — UMovieSceneSequence* Sequence = Cast<UMovieSceneSequence>(AssetData.GetAsset());
688   Если (CanAddSubSequence(*Sequence))
690     Вызывает AnimatablePropertyChanged(FOnKeyProperty::CreateRaw(this, &FSubTrackEditor::HandleSequenceAdded, Sequence, DragDropParams.Track.Get(), DragDropParams.RowIndex))
692     Записывает в bAnyDropped значение true
696 Вызывает FMovieSceneTrackEditor::EndKeying()
698 Возвращает bAnyDropped ? FReply::Handled() : FReply::Unhandled()
```

<a id="sym-1064818"></a>

## FSubTrackEditor::IsResizable

Source/Editor/MovieSceneTools/Private/TrackEditors/SubTrackEditor.cpp, строка 701 · function

```
bool FSubTrackEditor::IsResizable(UMovieSceneTrack * InTrack) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 701–704

```
703 Возвращает true
```

<a id="sym-1064819"></a>

## FSubTrackEditor::OnInitialize

Source/Editor/MovieSceneTools/Private/TrackEditors/SubTrackEditor.cpp, строка 706 · function

```
void FSubTrackEditor::OnInitialize()
```

AST · строки 706–725

```
708 Вызывает GLevelEditorModeTools().ActivateDefaultMode()
710 Вызывает GLevelEditorModeTools().ActivateMode(FSubTrackEditorMode::ModeName)
711 Объявляет — FSubTrackEditorMode* EditorMode = static_cast<FSubTrackEditorMode*>(GLevelEditorModeTools().GetActiveMode(FSubTrackEditorMode::ModeName));
712 Если (EditorMode)
714   Вызывает EditorMode->SetSequencer(GetSequencer())
715   Вызывает EditorMode->GetOnOriginValueChanged().RemoveAll(this)
716   Вызывает EditorMode->GetOnOriginValueChanged().AddSP(this, &FSubTrackEditor::UpdateOrigin)
718 Вызывает GetSequencer()->GetViewModel()->GetSelection()->TrackArea.OnChanged.AddSP(this, &FSubTrackEditor::UpdateActiveMode)
720 Вызывает SectionsWithPreviews.Empty()
721 Вызывает GetSequencer()->OnPlayEvent().AddSP(this, &FSubTrackEditor::ResetSectionPreviews)
722 Вызывает GetSequencer()->OnBeginScrubbingEvent().AddSP(this, &FSubTrackEditor::ResetSectionPreviews)
723 Вызывает GetSequencer()->OnActivateSequence().AddSP(this, &FSubTrackEditor::ResetSectionPreviews)
724 Вызывает GetSequencer()->OnChannelChangedWithTime().AddSP(this, &FSubTrackEditor::ResetSectionPreviews)
```

<a id="sym-1064820"></a>

## FSubTrackEditor::OnRelease

Source/Editor/MovieSceneTools/Private/TrackEditors/SubTrackEditor.cpp, строка 727 · function

```
void FSubTrackEditor::OnRelease()
```

AST · строки 727–746

```
729 Если (GLevelEditorModeTools().IsModeActive(FSubTrackEditorMode::ModeName))
731   Вызывает GLevelEditorModeTools().DeactivateMode(FSubTrackEditorMode::ModeName)
734 Если (!GetSequencer())
736   Завершает вызов без значения
739 Вызывает GetSequencer()->GetViewModel()->GetSelection()->TrackArea.OnChanged.RemoveAll(this)
741 Вызывает SectionsWithPreviews.Empty()
742 Вызывает GetSequencer()->OnPlayEvent().RemoveAll(this)
743 Вызывает GetSequencer()->OnBeginScrubbingEvent().RemoveAll(this)
744 Вызывает GetSequencer()->OnActivateSequence().RemoveAll(this)
745 Вызывает GetSequencer()->OnChannelChangedWithTime().RemoveAll(this)
```

<a id="sym-1064821"></a>

## FSubTrackEditor::Resize

Source/Editor/MovieSceneTools/Private/TrackEditors/SubTrackEditor.cpp, строка 748 · function

```
void FSubTrackEditor::Resize(float NewSize,UMovieSceneTrack * InTrack)
```

AST · строки 748–759

```
750 Объявляет — UMovieSceneSubTrack* SubTrack = Cast<UMovieSceneSubTrack>(InTrack);
751 Если (SubTrack)
753   Вызывает SubTrack->Modify()
755   Объявляет — const int32 MaxNumRows = SubTrack->GetMaxRowIndex() + 1;
756   Вызывает SubTrack->SetRowHeight(FMath::RoundToInt(NewSize) / MaxNumRows)
757   Вызывает SubTrack->SetRowHeight(NewSize)
```

<a id="sym-1064822"></a>

## FSubTrackEditor::GetDefaultExpansionState

Source/Editor/MovieSceneTools/Private/TrackEditors/SubTrackEditor.cpp, строка 761 · function

```
bool FSubTrackEditor::GetDefaultExpansionState(UMovieSceneTrack * InTrack) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 761–764

```
763 Возвращает true
```

<a id="sym-1064823"></a>

## FSubTrackEditor::CanAddTransformKeysForSelectedObjects

Source/Editor/MovieSceneTools/Private/TrackEditors/SubTrackEditor.cpp, строка 767 · function

```
bool FSubTrackEditor::CanAddTransformKeysForSelectedObjects() const
```

AST · строки 767–846

```
771 Перебор — for (FLevelEditorViewportClient* LevelVC : GEditor->GetLevelViewportClients())
773   Если (LevelVC && LevelVC->IsMovingCamera())
775     Возвращает false
779 Если (USelection* SelectedActors = GEditor->GetSelectedActors())
781   Если (SelectedActors->Num() > 0)
783     Возвращает false
787 Объявляет — const TSharedPtr<ISequencer> PinnedSequencer = GetSequencer();
789 Если (!PinnedSequencer.IsValid())
791   Возвращает false
794 Объявляет — TArray<UMovieSceneSection*> OutSections;
795 Вызывает PinnedSequencer->GetSelectedSections(OutSections)
797 Перебор — for (UMovieSceneSection* Section : OutSections)
799   Если (const UMovieSceneSubSection* SubSection = Cast<UMovieSceneSubSection>(Section))
801     Объявляет — UMovieSceneTrack* OuterTrack = Cast<UMovieSceneTrack>(SubSection->GetOuter());
802     Если (OuterTrack && OuterTrack->GetSectionToKey())
804       Если (OuterTrack->GetSectionToKey() == SubSection && SubSection->IsTransformOriginEditable())
806         Возвращает true
809     Иначе
809       Если (SubSection->IsTransformOriginEditable())
811         Возвращает true
816 Объявляет — TArray<UMovieSceneTrack*> OutTracks;
817 Вызывает PinnedSequencer->GetSelectedTracks(OutTracks)
819 Перебор — for (UMovieSceneTrack* Track : OutTracks)
821   Если (const UMovieSceneSubTrack* SubTrack = Cast<UMovieSceneSubTrack>(Track))
823     Если (const UMovieSceneSection* SectionToKey = SubTrack->GetSectionToKey())
825       Объявляет — const UMovieSceneSubSection* SubSectionToKey = Cast<UMovieSceneSubSection>(SectionToKey);
826       Если (SubSectionToKey && SubSectionToKey->IsTransformOriginEditable())
828         Возвращает true
831     Иначе
831       Если (SubTrack->GetAllSections().Num())
833         Перебор — for (UMovieSceneSection* Section : SubTrack->FindAllSections(PinnedSequencer.Get()->GetLocalTime().Time.FrameNumber))
835           Объявляет — UMovieSceneSubSection* SubSection = Cast<UMovieSceneSubSection>(Section);
836           Если (SubSection && SubSection->IsTransformOriginEditable())
838             Возвращает true
845 Возвращает false
```

<a id="sym-1064824"></a>

## FSubTrackEditor::GetSectionsToKey

Source/Editor/MovieSceneTools/Private/TrackEditors/SubTrackEditor.cpp, строка 848 · function

```
void FSubTrackEditor::GetSectionsToKey(TArray<UMovieSceneSubSection * > & OutSectionsToKey) const
```

AST · строки 848–905

```
850 Объявляет — const TSharedPtr<ISequencer> PinnedSequencer = GetSequencer();
852 Если (!PinnedSequencer.IsValid())
854   Завершает вызов без значения
857 Объявляет — TArray<UMovieSceneSection*> OutSections;
858 Вызывает PinnedSequencer->GetSelectedSections(OutSections)
860 Перебор — for (UMovieSceneSection* Section : OutSections)
862   Если (UMovieSceneSubSection* SubSection = Cast<UMovieSceneSubSection>(Section))
864     Объявляет — const UMovieSceneTrack* OwningTrack = Cast<UMovieSceneTrack>(SubSection->GetOuter());
866     Если (OwningTrack && OwningTrack->GetSectionToKey())
868       Если (SubSection == OwningTrack->GetSectionToKey() && SubSection->IsTransformOriginEditable())
870         Вызывает OutSectionsToKey.Add(SubSection)
873     Иначе
873       Если (SubSection->IsTransformOriginEditable())
875         Вызывает OutSectionsToKey.Add(SubSection)
880 Объявляет — TArray<UMovieSceneTrack*> OutTracks;
881 Вызывает PinnedSequencer->GetSelectedTracks(OutTracks)
883 Перебор — for (const UMovieSceneTrack* Track : OutTracks)
885   Если (const UMovieSceneSubTrack* SubTrack = Cast<UMovieSceneSubTrack>(Track))
887     Объявляет — UMovieSceneSubSection* SubSectionToKey = Cast<UMovieSceneSubSection>(SubTrack->GetSectionToKey());
888     Если (SubSectionToKey && SubSectionToKey->IsTransformOriginEditable())
890       Вызывает OutSectionsToKey.AddUnique(SubSectionToKey)
892     Иначе
892       Если (SubTrack->GetAllSections().Num())
894         Перебор — for (UMovieSceneSection* Section : SubTrack->FindAllSections(PinnedSequencer.Get()->GetLocalTime().Time.FrameNumber))
896           Объявляет — UMovieSceneSubSection* SubSection = Cast<UMovieSceneSubSection>(Section);
897           Если (SubSection && SubSection->IsTransformOriginEditable())
899             Вызывает OutSectionsToKey.AddUnique(SubSection)
```

<a id="sym-1064825"></a>

## FSubTrackEditor::OnAddTransformKeysForSelectedObjects

Source/Editor/MovieSceneTools/Private/TrackEditors/SubTrackEditor.cpp, строка 907 · function

```
void FSubTrackEditor::OnAddTransformKeysForSelectedObjects(EMovieSceneTransformChannel Channel)
```

AST · строки 907–949

```
911 Перебор — for (FLevelEditorViewportClient* LevelVC : GEditor->GetLevelViewportClients())
913   Если (LevelVC && LevelVC->IsMovingCamera())
915     Завершает вызов без значения
919 Если (USelection* SelectedActors = GEditor->GetSelectedActors())
921   Если (SelectedActors->Num() > 0)
923     Завершает вызов без значения
927 Объявляет — const TSharedPtr<ISequencer> PinnedSequencer = GetSequencer();
930 Объявляет — const bool bShouldActuallyTransact = !GIsTransacting;
931 Объявляет — FScopedTransaction AutoKeyTransaction( NSLOCTEXT("AnimatablePropertyTool", "PropertyChanged", "Animatable Property Changed"), bShouldActuallyTransact);
933 Объявляет — TArray<UMovieSceneSubSection*> SectionsToKey;
935 Вызывает GetSectionsToKey(SectionsToKey)
937 Перебор — for(UMovieSceneSubSection* SubSection : SectionsToKey)
939   Объявляет — FTransform CurrentTransform = GetTransformOriginDataForSubSection(SubSection);
941   Объявляет — FGeneratedTrackKeys GeneratedKeys;
943   Вызывает GetOriginKeys(CurrentTransform.GetLocation(), CurrentTransform.Rotator(), Channel, SubSection, GeneratedKeys)
945   Объявляет — FKeyPropertyResult KeyResults = AddKeysToSection(SubSection, GetTimeForKey(), GeneratedKeys, ESequencerKeyMode::ManualKeyForced);
947   Вызывает SubSection->Modify(true)
```

<a id="sym-1064826"></a>

## FSubTrackEditor::OnDeleteTransformKeysForSelectedObjects

Source/Editor/MovieSceneTools/Private/TrackEditors/SubTrackEditor.cpp, строка 951 · function

```
void FSubTrackEditor::OnDeleteTransformKeysForSelectedObjects(EMovieSceneTransformChannel Channel)
```

AST · строки 951–1032

```
955 Перебор — for (FLevelEditorViewportClient* LevelVC : GEditor->GetLevelViewportClients())
957   Если (LevelVC && LevelVC->IsMovingCamera())
959     Завершает вызов без значения
963 Если (USelection* SelectedActors = GEditor->GetSelectedActors())
965   Если (SelectedActors->Num() > 0)
967     Завершает вызов без значения
971 Объявляет — const TSharedPtr<ISequencer> PinnedSequencer = GetSequencer();
972 Если (!PinnedSequencer.IsValid())
974   Завершает вызов без значения
977 Объявляет — const FFrameNumber CurrentFrame = PinnedSequencer->GetLocalTime().Time.FrameNumber;
978 Объявляет — const TRange<FFrameNumber> FrameRange( TRangeBound<FFrameNumber>::Inclusive(CurrentFrame), TRangeBound<FFrameNumber>::Inclusive(CurrentFrame));
982 Объявляет — const bool bShouldActuallyTransact = !GIsTransacting;
983 Объявляет — FScopedTransaction DeleteKeyTransaction(NSLOCTEXT("AnimatablePropertyTool", "PropertyChanged", "Animatable Property Changed"), bShouldActuallyTransact);
985 Объявляет — TArray<UMovieSceneSubSection*> SectionsToKey;
986 Вызывает GetSectionsToKey(SectionsToKey)
989 Операция — struct FOriginChannelInfo { const TCHAR* Name; EMovieSceneTransformChannel MaskBit; }
990 Объявляет — const FOriginChannelInfo OriginChannels[] = { { TEXT("Override.Location.X"), EMovieSceneTransformChannel::TranslationX }, { TEXT("Override.Location.Y"), EMovieSceneTransformChannel::TranslationY }, { TEXT("Override.Location.Z"), EMovieSceneTransformChannel::TranslationZ }, { TEXT("Override.Rotation.X"), EMovieSceneTransformChannel::RotationX }, { TEXT("Override.Rotation.Y"), EMovieSceneTransformChannel::RotationY }, { TEXT("Override.Rotation.Z"), EMovieSceneTransformChannel::RotationZ }, };
1000 Перебор — for (UMovieSceneSubSection* SubSection : SectionsToKey)
1002   Объявляет — FMovieSceneChannelProxy& SectionChannelProxy = SubSection->GetChannelProxy();
1003   Объявляет — bool bModified = false;
1005   Перебор — for (const FOriginChannelInfo& Info : OriginChannels)
1007     Если (!EnumHasAnyFlags(Channel, Info.MaskBit))
1009       Переходит к следующей итерации — continue;
1012     Объявляет — FMovieSceneDoubleChannel* DoubleChannel = SectionChannelProxy.GetChannelByName<FMovieSceneDoubleChannel>(Info.Name).Get();
1013     Если (!DoubleChannel)
1015       Переходит к следующей итерации — continue;
1018     Объявляет — TArray<FFrameNumber> KeyTimes;
1019     Объявляет — TArray<FKeyHandle> KeyHandles;
1020     Вызывает DoubleChannel->GetData().GetKeys(FrameRange, &KeyTimes, &KeyHandles)
1021     Если (KeyHandles.Num() > 0)
1023       Если (!bModified)
1025         Вызывает SubSection->Modify()
1026         Записывает в bModified значение true
1028       Вызывает DoubleChannel->DeleteKeys(MakeArrayView(KeyHandles))
```

<a id="sym-1064827"></a>

## FSubTrackEditor::InsertSection

Source/Editor/MovieSceneTools/Private/TrackEditors/SubTrackEditor.cpp, строка 1034 · function

```
void FSubTrackEditor::InsertSection(UMovieSceneTrack * Track)
```

AST · строки 1034–1074

```
1036 Объявляет — FFrameTime NewSectionStartTime = GetSequencer()->GetLocalTime().Time;
1038 Объявляет — UMovieScene* MovieScene = GetFocusedMovieScene();
1039 Если (!MovieScene)
1041   Завершает вызов без значения
1044 Объявляет — UMovieSceneSubTrack* SubTrack = FindOrCreateSubTrack(MovieScene, Track);
1046 Объявляет — TSubclassOf<UMovieSceneSequence> OwningSequenceClass = nullptr;
1047 Если (UMovieSceneSequence* OwningSequence = SubTrack->GetTypedOuter<UMovieSceneSequence>())
1049   Записывает в OwningSequenceClass значение OwningSequence->GetClass()
1052 Объявляет — FString NewSequenceName = MovieSceneToolHelpers::GenerateNewSubsequenceName(SubTrack->GetAllSections(), GetDefaultSubsequenceName(), NewSectionStartTime.FrameNumber);
1053 Объявляет — FString NewSequencePath = MovieSceneToolHelpers::GenerateNewSubsequencePath(GetSequencer()->GetFocusedMovieSceneSequence()->GetMovieScene(), GetDefaultSubsequenceDirectory(), NewSequenceName);
1055 Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::GetModuleChecked<FAssetToolsModule>("AssetTools");
1056 Вызывает AssetToolsModule.Get().CreateUniqueAssetName(NewSequencePath + TEXT("/") + NewSequenceName, TEXT(""), NewSequencePath, NewSequenceName)
1058 Если (UMovieSceneSequence* NewSequence = MovieSceneToolHelpers::CreateSequence(NewSequenceName, NewSequencePath))
1060   Объявляет — const FScopedTransaction Transaction(FText::Join(FText::FromString(" "), LOCTEXT("InsertText", "Insert"), GetSubTrackName()));
1062   Объявляет — int32 Duration = UE::MovieScene::DiscreteSize(NewSequence->GetMovieScene()->GetPlaybackRange());
1064   Если (UMovieSceneSubSection* NewSection = SubTrack->AddSequence(NewSequence, NewSectionStartTime.FrameNumber, Duration))
1066     Вызывает NewSection->SetRowIndex(MovieSceneToolHelpers::FindAvailableRowIndex(Track, NewSection))
1068     Вызывает GetSequencer()->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::MovieSceneStructureItemAdded)
1069     Вызывает GetSequencer()->EmptySelection()
1070     Вызывает GetSequencer()->SelectSection(NewSection)
1071     Вызывает GetSequencer()->ThrobSectionSelection()
```

<a id="sym-1064828"></a>

## FSubTrackEditor::DuplicateSection

Source/Editor/MovieSceneTools/Private/TrackEditors/SubTrackEditor.cpp, строка 1076 · function

```
void FSubTrackEditor::DuplicateSection(UMovieSceneSubSection * Section)
```

AST · строки 1076–1107

```
1078 Объявляет — UMovieSceneSubTrack* SubTrack = CastChecked<UMovieSceneSubTrack>(Section->GetOuter());
1080 Объявляет — FFrameNumber StartTime = Section->HasStartFrame() ? Section->GetInclusiveStartFrame() : 0;
1081 Объявляет — FString NewSectionName = MovieSceneToolHelpers::GenerateNewSubsequenceName(SubTrack->GetAllSections(), GetDefaultSubsequenceName(), StartTime);
1082 Объявляет — FString NewSequencePath = FPaths::GetPath(Section->GetSequence()->GetPathName());
1085 Объявляет — UMovieSceneSequence* NewSequence = MovieSceneToolHelpers::CreateSequence(NewSectionName, NewSequencePath, Section);
1086 Если (NewSequence)
1088   Объявляет — const FScopedTransaction Transaction(FText::Join(FText::FromString(" "), LOCTEXT("DuplicateText", "Duplicate"), GetSubTrackName()));
1090   Объявляет — int32 Duration = UE::MovieScene::DiscreteSize(Section->GetRange());
1092   Если (UMovieSceneSubSection* NewSection = SubTrack->AddSequence(NewSequence, StartTime, Duration))
1094     Вызывает NewSection->SetRange(Section->GetRange())
1095     Вызывает NewSection->SetRowIndex(MovieSceneToolHelpers::FindAvailableRowIndex(SubTrack, NewSection))
1096     Записывает в NewSection->Parameters.StartFrameOffset значение Section->Parameters.StartFrameOffset
1097     Записывает в NewSection->Parameters.TimeScale значение Section->Parameters.TimeScale
1098     Вызывает NewSection->SetPreRollFrames(Section->GetPreRollFrames())
1099     Вызывает NewSection->SetColorTint(Section->GetColorTint())
1101     Вызывает GetSequencer()->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::MovieSceneStructureItemAdded)
1102     Вызывает GetSequencer()->EmptySelection()
1103     Вызывает GetSequencer()->SelectSection(NewSection)
1104     Вызывает GetSequencer()->ThrobSectionSelection()
```

<a id="sym-1064829"></a>

## FSubTrackEditor::CreateNewTake

Source/Editor/MovieSceneTools/Private/TrackEditors/SubTrackEditor.cpp, строка 1109 · function

```
void FSubTrackEditor::CreateNewTake(UMovieSceneSubSection * Section)
```

AST · строки 1109–1182

```
1111 Объявляет — FString ShotPrefix;
1112 Объявляет — uint32 ShotNumber = INDEX_NONE;
1113 Объявляет — uint32 TakeNumber = INDEX_NONE;
1114 Объявляет — uint32 ShotNumberDigits = 0;
1115 Объявляет — uint32 TakeNumberDigits = 0;
1117 Объявляет — FString SequenceName = Section->GetSequence() ? Section->GetSequence()->GetName() : FString();
1119 Если (MovieSceneToolHelpers::ParseShotName(SequenceName, ShotPrefix, ShotNumber, TakeNumber, ShotNumberDigits, TakeNumberDigits))
1121   Объявляет — TArray<FAssetData> AssetData;
1122   Объявляет — uint32 CurrentTakeNumber = INDEX_NONE;
1123   Вызывает MovieSceneToolHelpers::GatherTakes(Section, AssetData, CurrentTakeNumber)
1124   Объявляет — uint32 NewTakeNumber = CurrentTakeNumber;
1126   Перебор — for (auto ThisAssetData : AssetData)
1128     Объявляет — uint32 ThisTakeNumber = INDEX_NONE;
1129     Если (MovieSceneToolHelpers::GetTakeNumber(Section, ThisAssetData, ThisTakeNumber))
1131       Если (ThisTakeNumber >= NewTakeNumber)
1133         Записывает в NewTakeNumber значение ThisTakeNumber + 1
1138   Объявляет — FString NewSectionName = MovieSceneToolHelpers::ComposeShotName(ShotPrefix, ShotNumber, NewTakeNumber, ShotNumberDigits, TakeNumberDigits);
1140   Объявляет — TRange<FFrameNumber> NewSectionRange = Section->GetRange();
1141   Объявляет — FFrameNumber NewSectionStartOffset = Section->Parameters.StartFrameOffset;
1142   Объявляет — int32 NewSectionPrerollFrames = Section->GetPreRollFrames();
1143   Объявляет — int32 NewRowIndex = Section->GetRowIndex();
1144   Объявляет — FFrameNumber NewSectionStartTime = NewSectionRange.GetLowerBound().IsClosed() ? UE::MovieScene::DiscreteInclusiveLower(NewSectionRange) : 0;
1145   Объявляет — FColor NewSectionColorTint = Section->GetColorTint();
1146   Объявляет — UMovieSceneSubTrack* SubTrack = CastChecked<UMovieSceneSubTrack>(Section->GetOuter());
1147   Объявляет — FString NewSequencePath = FPaths::GetPath(Section->GetSequence()->GetPathName());
1149   Если (UMovieSceneSequence* NewSequence = MovieSceneToolHelpers::CreateSequence(NewSectionName, NewSequencePath, Section))
1151     Объявляет — const FScopedTransaction Transaction(LOCTEXT("NewTake_Transaction", "New Take"));
1153     Объявляет — int32 Duration = UE::MovieScene::DiscreteSize(Section->GetRange());
1155     Объявляет — UMovieSceneSubSection* NewSection = SubTrack->AddSequence(NewSequence, NewSectionStartTime, Duration);
1156     Вызывает SubTrack->RemoveSection(*Section)
1158     Вызывает NewSection->SetRange(NewSectionRange)
1159     Записывает в NewSection->Parameters.StartFrameOffset значение NewSectionStartOffset
1160     Записывает в NewSection->Parameters.TimeScale значение Section->Parameters.TimeScale.DeepCopy(NewSection)
1161     Вызывает NewSection->SetPreRollFrames(NewSectionPrerollFrames)
1162     Вызывает NewSection->SetRowIndex(NewRowIndex)
1163     Вызывает NewSection->SetColorTint(NewSectionColorTint)
1165     Объявляет — UMovieSceneCinematicShotSection* ShotSection = Cast<UMovieSceneCinematicShotSection>(Section);
1166     Объявляет — UMovieSceneCinematicShotSection* NewShotSection = Cast<UMovieSceneCinematicShotSection>(NewSection);
1169     Если (ShotSection && NewShotSection && ShotSection->GetSequence() && ShotSection->GetShotDisplayName() != ShotSection->GetSequence()->GetName())
1171       Вызывает NewShotSection->SetShotDisplayName(ShotSection->GetShotDisplayName())
1174     Вызывает MovieSceneToolHelpers::SetTakeNumber(NewSection, NewTakeNumber)
1176     Вызывает GetSequencer()->NotifyMovieSceneDataChanged( EMovieSceneDataChangeType::MovieSceneStructureItemsChanged )
1177     Вызывает GetSequencer()->EmptySelection()
1178     Вызывает GetSequencer()->SelectSection(NewSection)
1179     Вызывает GetSequencer()->ThrobSectionSelection()
```

<a id="sym-1064830"></a>

## FSubTrackEditor::ChangeTake

Source/Editor/MovieSceneTools/Private/TrackEditors/SubTrackEditor.cpp, строка 1184 · function

```
void FSubTrackEditor::ChangeTake(UMovieSceneSequence * Sequence)
```

AST · строки 1184–1242

```
1186 Объявляет — bool bChangedTake = false;
1188 Объявляет — const FScopedTransaction Transaction(LOCTEXT("ChangeTake_Transaction", "Change Take"));
1190 Объявляет — TArray<UMovieSceneSection*> Sections;
1191 Вызывает GetSequencer()->GetSelectedSections(Sections)
1193 Цикл — for (int32 SectionIndex = 0; SectionIndex < Sections.Num(); ++SectionIndex)
1195   Если (!Sections[SectionIndex]->IsA<UMovieSceneSubSection>())
1197     Переходит к следующей итерации — continue;
1200   Объявляет — UMovieSceneSubSection* Section = Cast<UMovieSceneSubSection>(Sections[SectionIndex]);
1201   Объявляет — UMovieSceneSubTrack* SubTrack = CastChecked<UMovieSceneSubTrack>(Section->GetOuter());
1203   Объявляет — TRange<FFrameNumber> NewSectionRange = Section->GetRange();
1204   Объявляет — FFrameNumber NewSectionStartOffset = Section->Parameters.StartFrameOffset;
1205   Объявляет — int32 NewSectionPrerollFrames = Section->GetPreRollFrames();
1206   Объявляет — int32 NewRowIndex = Section->GetRowIndex();
1207   Объявляет — FFrameNumber NewSectionStartTime = NewSectionRange.GetLowerBound().IsClosed() ? UE::MovieScene::DiscreteInclusiveLower(NewSectionRange) : 0;
1208   Объявляет — int32 NewSectionRowIndex = Section->GetRowIndex();
1209   Объявляет — FColor NewSectionColorTint = Section->GetColorTint();
1211   Объявляет — const int32 Duration = (NewSectionRange.GetLowerBound().IsClosed() && NewSectionRange.GetUpperBound().IsClosed()) ? UE::MovieScene::DiscreteSize(NewSectionRange) : 1;
1212   Объявляет — UMovieSceneSubSection* NewSection = SubTrack->AddSequence(Sequence, NewSectionStartTime, Duration);
1214   Если (NewSection != nullptr)
1216     Вызывает SubTrack->RemoveSection(*Section)
1218     Вызывает NewSection->SetRange(NewSectionRange)
1219     Записывает в NewSection->Parameters.StartFrameOffset значение NewSectionStartOffset
1220     Записывает в NewSection->Parameters.TimeScale значение Section->Parameters.TimeScale.DeepCopy(NewSection)
1221     Вызывает NewSection->SetPreRollFrames(NewSectionPrerollFrames)
1222     Вызывает NewSection->SetRowIndex(NewSectionRowIndex)
1223     Вызывает NewSection->SetColorTint(NewSectionColorTint)
1225     Объявляет — UMovieSceneCinematicShotSection* ShotSection = Cast<UMovieSceneCinematicShotSection>(Section);
1226     Объявляет — UMovieSceneCinematicShotSection* NewShotSection = Cast<UMovieSceneCinematicShotSection>(NewSection);
1229     Если (ShotSection && NewShotSection && ShotSection->GetSequence() && ShotSection->GetShotDisplayName() != ShotSection->GetSequence()->GetName())
1231       Вызывает NewShotSection->SetShotDisplayName(ShotSection->GetShotDisplayName())
1234     Записывает в bChangedTake значение true
1238 Если (bChangedTake)
1240   Вызывает GetSequencer()->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::MovieSceneStructureItemsChanged)
```

<a id="sym-1064831"></a>

## FSubTrackEditor::AddTakesMenu

Source/Editor/MovieSceneTools/Private/TrackEditors/SubTrackEditor.cpp, строка 1244 · function

```
void FSubTrackEditor::AddTakesMenu(UMovieSceneSubSection * Section,FMenuBuilder & MenuBuilder)
```

AST · строки 1244–1280

```
1246 Объявляет — TArray<FAssetData> AssetData;
1247 Объявляет — uint32 CurrentTakeNumber = INDEX_NONE;
1248 Вызывает MovieSceneToolHelpers::GatherTakes(Section, AssetData, CurrentTakeNumber)
1250 Вызывает AssetData.Sort([Section](const FAssetData& A, const FAssetData& B) { uint32 TakeNumberA = INDEX_NONE; uint32 TakeNumberB = INDEX_NONE; if (MovieSceneToolHelpers::GetTakeNumber(Section, A, TakeNumberA) && MovieSceneToolHelpers::GetTakeNumber(Section, B, TakeNumberB)) { return TakeNumberA < TakeNumberB; } return true; })
1260 Перебор — for (auto ThisAssetData : AssetData)
1262   Объявляет — uint32 TakeNumber = INDEX_NONE;
1263   Если (MovieSceneToolHelpers::GetTakeNumber(Section, ThisAssetData, TakeNumber))
1265     Объявляет — UMovieSceneSequence* Sequence = Cast<UMovieSceneSequence>(ThisAssetData.GetAsset());
1266     Если (Sequence)
1268       Объявляет — FText MetaDataText = FSubTrackEditorUtil::GetMetaDataText(Sequence);
1269       Вызывает MenuBuilder.AddMenuEntry( FText::Format(LOCTEXT("TakeNumber", "Take {0}"), FText::AsNumber(TakeNumber)), MetaDataText.IsEmpty() ? FText::Format(LOCTEXT("TakeNumberTooltip", "Change to {0}"), FText::FromString(Sequence->GetPathName())) : FText::Format(LOCTEXT("TakeNumberWithMetaDataTooltip", "Change to {0}\n\n{1}"), FText::FromString(Sequence->GetPathName()), MetaDataText), TakeNumber == CurrentTakeNumber ? FSlateIcon(FAppStyle::GetAppStyleSetName(), "Sequencer.Star") : FSlateIcon(FAppStyle::GetAppStyleSetName(), "Sequencer.Empty"), FUIAction(FExecuteAction::CreateSP(this, &FSubTrackEditor::ChangeTake, Sequence)) )
```

<a id="sym-1064832"></a>

## FSubTrackEditor::AddTakesMenu::__anonbb7935480c02

Source/Editor/MovieSceneTools/Private/TrackEditors/SubTrackEditor.cpp, строка 1250 · function

```
FSubTrackEditor::AddTakesMenu::__anonbb7935480c02(const FAssetData& A, const FAssetData& B)
```

Лямбда AST · строки 1250–1258

```
1250 Захват лямбды — [Section]
1251 Объявляет — uint32 TakeNumberA = INDEX_NONE;
1252 Объявляет — uint32 TakeNumberB = INDEX_NONE;
1253 Если (MovieSceneToolHelpers::GetTakeNumber(Section, A, TakeNumberA) && MovieSceneToolHelpers::GetTakeNumber(Section, B, TakeNumberB))
1255   Возвращает TakeNumberA < TakeNumberB
1257 Возвращает true
```

<a id="sym-1064833"></a>

## FSubTrackEditor::EditMetaData

Source/Editor/MovieSceneTools/Private/TrackEditors/SubTrackEditor.cpp, строка 1284 · function

```
void FSubTrackEditor::EditMetaData(UMovieSceneSubSection * Section)
```

AST · строки 1284–1346

```
1286 Объявляет — UMovieSceneSequence* Sequence = Section->GetSequence();
1287 Если (!Sequence)
1289   Завершает вызов без значения
1292 Объявляет — UMovieSceneMetaData* MetaData = FSubTrackEditorUtil::FindOrAddMetaData(Sequence);
1293 Если (!MetaData)
1295   Завершает вызов без значения
1298 Объявляет — TSharedPtr<SWindow> ExistingWindow = MetaDataWindow.Pin();
1299 Если (ExistingWindow.IsValid())
1301   Вызывает ExistingWindow->BringToFront()
1303 Иначе
1305   Записывает в ExistingWindow значение SNew(SWindow) .Title(FText::Format(LOCTEXT("MetaDataTitle", "Edit {0}"), FText::FromString(GetSubSectionDisplayName(Section)))) .HasCloseButton(true) .SupportsMaximize(false) .SupportsMinimize(false) .ClientSize(FVector2D(400, 200))
1312   Объявляет — TSharedPtr<SWindow> ParentWindow;
1313   Если (FModuleManager::Get().IsModuleLoaded("MainFrame"))
1315     Объявляет — IMainFrameModule& MainFrame = FModuleManager::LoadModuleChecked<IMainFrameModule>("MainFrame");
1316     Записывает в ParentWindow значение MainFrame.GetParentWindow()
1319   Если (ParentWindow.IsValid())
1321     Вызывает FSlateApplication::Get().AddWindowAsNativeChild(ExistingWindow.ToSharedRef(), ParentWindow.ToSharedRef())
1323   Иначе
1325     Вызывает FSlateApplication::Get().AddWindow(ExistingWindow.ToSharedRef())
1329 Объявляет — FPropertyEditorModule& EditModule = FModuleManager::Get().GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
1331 Объявляет — FDetailsViewArgs DetailsViewArgs;
1332 Записывает в DetailsViewArgs.bAllowSearch значение false
1333 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
1334 Записывает в DetailsViewArgs.bHideSelectionTip значение true
1335 Записывает в DetailsViewArgs.bShowOptions значение false
1336 Записывает в DetailsViewArgs.bShowScrollBar значение false
1338 Объявляет — TSharedRef<IDetailsView> DetailsView = EditModule.CreateDetailView(DetailsViewArgs);
1339 Объявляет — TArray<UObject*> Objects;
1340 Вызывает Objects.Add(MetaData)
1341 Вызывает DetailsView->SetObjects(Objects, true)
1343 Вызывает ExistingWindow->SetContent(DetailsView)
1345 Записывает в MetaDataWindow значение ExistingWindow
```

<a id="sym-1064834"></a>

## FSubTrackEditor::UpdateActiveMode

Source/Editor/MovieSceneTools/Private/TrackEditors/SubTrackEditor.cpp, строка 1348 · function

```
void FSubTrackEditor::UpdateActiveMode()
```

AST · строки 1348–1387

```
1350 Объявляет — TArray<UMovieSceneSection*> Sections;
1351 Вызывает GetSequencer()->GetSelectedSections(Sections)
1353 Перебор — for(UMovieSceneSection* Section : Sections)
1355   Если (UMovieSceneSubSection* SubSection = Cast<UMovieSceneSubSection>(Section))
1357     Если (SubSection->IsTransformOriginEditable())
1359       Вызывает GLevelEditorModeTools().ActivateDefaultMode()
1360       Вызывает GLevelEditorModeTools().ActivateMode(FSubTrackEditorMode::ModeName)
1361       Завершает вызов без значения
1366 Объявляет — TArray<UMovieSceneTrack*> Tracks;
1367 Вызывает GetSequencer()->GetSelectedTracks(Tracks)
1369 Перебор — for(UMovieSceneTrack* Track : Tracks)
1371   Если (UMovieSceneSubTrack* SubTrack = Cast<UMovieSceneSubTrack>(Track))
1373     Перебор — for (UMovieSceneSection* Section : Track->GetAllSections())
1375       Если (UMovieSceneSubSection* SubSection = Cast<UMovieSceneSubSection>(Section))
1377         Если (SubSection->IsTransformOriginEditable())
1379           Вызывает GLevelEditorModeTools().ActivateDefaultMode()
1380           Вызывает GLevelEditorModeTools().ActivateMode(FSubTrackEditorMode::ModeName)
1381           Завершает вызов без значения
```

<a id="sym-1064835"></a>

## FSubTrackEditor::CanAddSubSequence

Source/Editor/MovieSceneTools/Private/TrackEditors/SubTrackEditor.cpp, строка 1389 · function

```
bool FSubTrackEditor::CanAddSubSequence(const UMovieSceneSequence & Sequence) const
```

AST · строки 1389–1393

```
1391 Объявляет — UMovieSceneSequence* FocusedSequence = GetSequencer()->GetFocusedMovieSceneSequence();
1392 Возвращает FSubTrackEditorUtil::CanAddSubSequence(FocusedSequence, Sequence)
```

<a id="sym-1064836"></a>

## FSubTrackEditor::GetSubTrackName

Source/Editor/MovieSceneTools/Private/TrackEditors/SubTrackEditor.cpp, строка 1395 · function

```
FText FSubTrackEditor::GetSubTrackName() const
```

Возвращает результат LOCTEXT с аргументами "SubTrackName", "Subsequence Track". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1395–1398

```
1397 Возвращает LOCTEXT("SubTrackName", "Subsequence Track")
```

<a id="sym-1064837"></a>

## FSubTrackEditor::GetSubTrackToolTip

Source/Editor/MovieSceneTools/Private/TrackEditors/SubTrackEditor.cpp, строка 1400 · function

```
FText FSubTrackEditor::GetSubTrackToolTip() const
```

Возвращает результат LOCTEXT с аргументами "SubTrackToolTip", "A track that can contain other sequences.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1400–1403

```
1402 Возвращает LOCTEXT("SubTrackToolTip", "A track that can contain other sequences.")
```

<a id="sym-1064838"></a>

## FSubTrackEditor::GetSubTrackBrushName

Source/Editor/MovieSceneTools/Private/TrackEditors/SubTrackEditor.cpp, строка 1405 · function

```
FName FSubTrackEditor::GetSubTrackBrushName() const
```

Возвращает результат TEXT с аргументами "Sequencer.Tracks.Sub". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1405–1408

```
1407 Возвращает TEXT("Sequencer.Tracks.Sub")
```

<a id="sym-1064839"></a>

## FSubTrackEditor::GetSubSectionDisplayName

Source/Editor/MovieSceneTools/Private/TrackEditors/SubTrackEditor.cpp, строка 1410 · function

```
FString FSubTrackEditor::GetSubSectionDisplayName(const UMovieSceneSubSection * Section) const
```

AST · строки 1410–1413

```
1412 Возвращает Section && Section->GetSequence() ? Section->GetSequence()->GetName() : FString()
```

<a id="sym-1064840"></a>

## FSubTrackEditor::GetDefaultSubsequenceName

Source/Editor/MovieSceneTools/Private/TrackEditors/SubTrackEditor.cpp, строка 1415 · function

```
FString FSubTrackEditor::GetDefaultSubsequenceName() const
```

AST · строки 1415–1419

```
1417 Объявляет — const UMovieSceneToolsProjectSettings* ProjectSettings = GetDefault<UMovieSceneToolsProjectSettings>();
1418 Возвращает ProjectSettings->SubsequencePrefix
```

<a id="sym-1064841"></a>

## FSubTrackEditor::GetDefaultSubsequenceDirectory

Source/Editor/MovieSceneTools/Private/TrackEditors/SubTrackEditor.cpp, строка 1421 · function

```
FString FSubTrackEditor::GetDefaultSubsequenceDirectory() const
```

AST · строки 1421–1425

```
1423 Объявляет — const UMovieSceneToolsProjectSettings* ProjectSettings = GetDefault<UMovieSceneToolsProjectSettings>();
1424 Возвращает ProjectSettings->SubsequenceDirectory
```

<a id="sym-1064842"></a>

## FSubTrackEditor::GetSubTrackClass

Source/Editor/MovieSceneTools/Private/TrackEditors/SubTrackEditor.cpp, строка 1427 · function

```
TSubclassOf<UMovieSceneSubTrack> FSubTrackEditor::GetSubTrackClass() const
```

Возвращает результат UMovieSceneSubTrack::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1427–1430

```
1429 Возвращает UMovieSceneSubTrack::StaticClass()
```

<a id="sym-1064843"></a>

## FSubTrackEditor::UpdateOrigin

Source/Editor/MovieSceneTools/Private/TrackEditors/SubTrackEditor.cpp, строка 1432 · function

```
void FSubTrackEditor::UpdateOrigin(FVector InPosition,FRotator InRotation)
```

AST · строки 1432–1489

```
1434 Если (!GetSequencer())
1436   Завершает вызов без значения
1439 Если (!GetSequencer()->IsAllowedToChange())
1441   Завершает вызов без значения
1444 Объявляет — UMovieSceneSequence* MovieSceneSequence = GetMovieSceneSequence();
1445 Если (!MovieSceneSequence)
1447   Завершает вызов без значения
1451 Вызывает MovieSceneSequence->SetFlags(RF_Transactional)
1453 Объявляет — TArray<UMovieSceneSubSection*> SectionsToKey;
1455 Вызывает GetSectionsToKey(SectionsToKey)
1457 Перебор — for(UMovieSceneSubSection* SubSection : SectionsToKey)
1459   Объявляет — FTransform PreviousTransform = GetTransformOriginDataForSubSection(SubSection);
1462   Объявляет — bool bShouldMarkDirty = true;
1464   Объявляет — FGeneratedTrackKeys GeneratedKeys;
1466   Вызывает GetOriginKeys(PreviousTransform.GetLocation() + InPosition, (PreviousTransform * FTransform(InRotation)).Rotator(), EMovieSceneTransformChannel::Translation | EMovieSceneTransformChannel::Rotation, SubSection, GeneratedKeys)
1468   Объявляет — FKeyPropertyResult KeyResults = AddKeysToSection(SubSection, GetTimeForKey(), GeneratedKeys, ESequencerKeyMode::AutoKey);
1471   Если (!KeyResults.bKeyCreated && SubSection->HasAnyChannelData())
1474     Записывает в bShouldMarkDirty значение false
1475     Вызывает SubSection->SetKeyPreviewPosition(PreviousTransform.GetLocation() + InPosition)
1476     Вызывает SubSection->SetKeyPreviewRotation((PreviousTransform * FTransform(InRotation)).Rotator())
1480     Вызывает SectionsWithPreviews.AddUnique(SubSection)
1483     Вызывает SubSection->MarkAsChanged()
1485   Вызывает SubSection->Modify(bShouldMarkDirty)
1486   Вызывает GetSequencer()->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::TrackValueChanged)
```

<a id="sym-1064844"></a>

## FSubTrackEditor::ResetSectionPreviews

Source/Editor/MovieSceneTools/Private/TrackEditors/SubTrackEditor.cpp, строка 1491 · function

```
void FSubTrackEditor::ResetSectionPreviews()
```

AST · строки 1491–1520

```
1493 Объявляет — bool bSectionReverted = false;
1495 Перебор — for (UMovieSceneSubSection* SubSection : SectionsWithPreviews)
1497   Если (SubSection && (SubSection->GetKeyPreviewPosition().IsSet() || SubSection->GetKeyPreviewRotation().IsSet()))
1499     Вызывает SubSection->ResetKeyPreviewRotationAndLocation()
1500     Вызывает SubSection->Modify(false)
1501     Вызывает SubSection->MarkAsChanged()
1502     Записывает в bSectionReverted значение true
1506 Вызывает SectionsWithPreviews.Empty()
1508 Объявляет — FSubTrackEditorMode* EditorMode = static_cast<FSubTrackEditorMode*>(GLevelEditorModeTools().GetActiveMode(FSubTrackEditorMode::ModeName));
1510 Если (EditorMode)
1512   Вызывает EditorMode->ClearCachedCoordinates()
1515 Если (bSectionReverted)
1517   Вызывает GetSequencer()->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::TrackValueChanged)
```

<a id="sym-1064845"></a>

## FSubTrackEditor::GetTransformOriginDataForSubSection

Source/Editor/MovieSceneTools/Private/TrackEditors/SubTrackEditor.cpp, строка 1522 · function

```
FTransform FSubTrackEditor::GetTransformOriginDataForSubSection(const UMovieSceneSubSection * SubSection) const
```

AST · строки 1522–1605

```
1524 Объявляет — FTransform TransformOrigin;
1526 Если (!GetSequencer())
1528   Возвращает TransformOrigin
1530 Объявляет — const FMovieSceneRootEvaluationTemplateInstance& EvaluationTemplate = GetSequencer()->GetEvaluationTemplate();
1532 Объявляет — UMovieSceneEntitySystemLinker* EntityLinker = EvaluationTemplate.GetEntitySystemLinker();
1533 Если (!EntityLinker)
1535   Возвращает TransformOrigin
1538 Объявляет — const UMovieSceneTransformOriginSystem* TransformOriginSystem = EntityLinker->FindSystem<UMovieSceneTransformOriginSystem>();
1540 Если (TransformOriginSystem)
1542   Объявляет — UE::MovieScene::FBuiltInComponentTypes* BuiltInComponentTypes = UE::MovieScene::FBuiltInComponentTypes::Get();
1544   Объявляет — UMovieSceneCompiledDataManager* CompiledDataManager = EvaluationTemplate.GetCompiledDataManager();
1545   Объявляет — UMovieSceneSequence* RootSequence = EvaluationTemplate.GetSequence(GetSequencer()->GetRootTemplateID());
1546   Объявляет — const FMovieSceneCompiledDataID DataID = CompiledDataManager->Compile(RootSequence);
1548   Объявляет — const FMovieSceneSequenceHierarchy& Hierarchy = CompiledDataManager->GetHierarchyChecked(DataID);
1550   Объявляет — TArray<FMovieSceneSequenceID> SubSequenceHierarchy = GetSequencer()->GetSubSequenceHierarchy();
1552   Объявляет — UE::MovieScene::FSubSequencePath Path;
1553   Объявляет — const FMovieSceneSequenceID ParentSequenceID = SubSequenceHierarchy.Last();
1555   Вызывает Path.Reset(ParentSequenceID, &Hierarchy)
1557   Объявляет — FMovieSceneSequenceID SequenceID = Path.ResolveChildSequenceID(SubSection->GetSequenceID());
1559   Объявляет — FVector OutLocation = FVector(0, 0, 0);
1560   Объявляет — FRotator OutRotation = FRotator(0, 0, 0);
1563   Объявляет — auto ReadSectionTransformOrigin = [&OutLocation, &OutRotation, SequenceID](const UE::MovieScene::FEntityAllocation* Allocation, UE::MovieScene::TRead<UE::MovieScene::FRootInstanceHandle> RootInstances, UE::MovieScene::TRead<FMovieSceneSequenceID> SequenceIDs, UE::MovieScene::TReadOptional<double> LocationX, UE::MovieScene::TReadOptional<double> LocationY, UE::MovieScene::TReadOptional<double> LocationZ, UE::MovieScene::TReadOptional<double> RotationX, UE::MovieScene::TReadOptional<double> RotationY, UE::MovieScene::TReadOptional<double> RotationZ) { const int32 Num = Allocation->Num(); for(int32 Index = 0; Index < Num; ++Index) { if(SequenceID == SequenceIDs[Index]) { OutLocation = FVector(LocationX ? LocationX[Index] : 0.0f, LocationY ? LocationY[Index] : 0.f, LocationZ ? LocationZ[Index] : 0.f); OutRotation = FRotator(RotationY ? RotationY[Index] : 0.f, RotationZ ? RotationZ[Index] : 0.f, RotationX ? RotationX[Index] : 0.f); } } };
1579   Вызывает UE::MovieScene::FEntityTaskBuilder() .Read(BuiltInComponentTypes->RootInstanceHandle) .Read(BuiltInComponentTypes->SequenceID) .ReadOptional(BuiltInComponentTypes->DoubleResult[0]) .ReadOptional(BuiltInComponentTypes->DoubleResult[1]) .ReadOptional(BuiltInComponentTypes->DoubleResult[2]) .ReadOptional(BuiltInComponentTypes->DoubleResult[3]) .ReadOptional(BuiltInComponentTypes->DoubleResult[4]) .ReadOptional(BuiltInComponentTypes->DoubleResult[5]) .FilterAll({BuiltInComponentTypes->Tags.SubInstance}) .FilterNone({BuiltInComponentTypes->Tags.ImportedEntity}) .FilterAny( { BuiltInComponentTypes->DoubleResult[0], BuiltInComponentTypes->DoubleResult[1], BuiltInComponentTypes->DoubleResult[2], BuiltInComponentTypes->DoubleResult[3], BuiltInComponentTypes->DoubleResult[4], BuiltInComponentTypes->DoubleResult[5] }) .Iterate_PerAllocation(&EntityLinker->EntityManager, ReadSectionTransformOrigin)
1601   Записывает в TransformOrigin значение FTransform(OutRotation, OutLocation)
1604 Возвращает TransformOrigin
```

<a id="sym-1064846"></a>

## FSubTrackEditor::GetTransformOriginDataForSubSection::__anonbb7935480d02

Source/Editor/MovieSceneTools/Private/TrackEditors/SubTrackEditor.cpp, строка 1566 · function

```
FSubTrackEditor::GetTransformOriginDataForSubSection::__anonbb7935480d02(const UE::MovieScene::FEntityAllocation* Allocation, UE::MovieScene::TRead<UE::MovieScene::FRootInstanceHandle> RootInstances, UE::MovieScene::TRead<FMovieSceneSequenceID> SequenceIDs, UE::MovieScene::TReadOptional<double> LocationX, UE::MovieScene::TReadOptional<double> LocationY, UE::MovieScene::TReadOptional<double> LocationZ, UE::MovieScene::TReadOptional<double> RotationX, UE::MovieScene::TReadOptional<double> RotationY, UE::MovieScene::TReadOptional<double> RotationZ)
```

Лямбда AST · строки 1566–1577

```
1563 Захват лямбды — [&OutLocation, &OutRotation, SequenceID]
1567 Объявляет — const int32 Num = Allocation->Num();
1569 Цикл — for(int32 Index = 0; Index < Num; ++Index)
1571   Если (SequenceID == SequenceIDs[Index])
1573     Записывает в OutLocation значение FVector(LocationX ? LocationX[Index] : 0.0f, LocationY ? LocationY[Index] : 0.f, LocationZ ? LocationZ[Index] : 0.f)
1574     Записывает в OutRotation значение FRotator(RotationY ? RotationY[Index] : 0.f, RotationZ ? RotationZ[Index] : 0.f, RotationX ? RotationX[Index] : 0.f)
```

<a id="sym-1064847"></a>

## FSubTrackEditor::GetSupportedSequenceClassPaths

Source/Editor/MovieSceneTools/Private/TrackEditors/SubTrackEditor.cpp, строка 1607 · function

```
void FSubTrackEditor::GetSupportedSequenceClassPaths(TArray<FTopLevelAssetPath> & ClassPaths) const
```

AST · строки 1607–1610

```
1609 Вызывает ClassPaths.Add(FTopLevelAssetPath(TEXT("/Script/LevelSequence"), TEXT("LevelSequence")))
```

<a id="sym-1064848"></a>

## FSubTrackEditor::CreateNewTrack

Source/Editor/MovieSceneTools/Private/TrackEditors/SubTrackEditor.cpp, строка 1612 · function

```
UMovieSceneSubTrack * FSubTrackEditor::CreateNewTrack(UMovieScene * MovieScene) const
```

AST · строки 1612–1615

```
1614 Возвращает Cast<UMovieSceneSubTrack>(MovieScene->AddTrack(GetSubTrackClass()))
```

<a id="sym-1064849"></a>

## FSubTrackEditor::HandleAddSubTrackMenuEntryExecute

Source/Editor/MovieSceneTools/Private/TrackEditors/SubTrackEditor.cpp, строка 1620 · function

```
void FSubTrackEditor::HandleAddSubTrackMenuEntryExecute()
```

AST · строки 1620–1644

```
1622 Объявляет — UMovieScene* FocusedMovieScene = GetFocusedMovieScene();
1624 Если (FocusedMovieScene == nullptr)
1626   Завершает вызов без значения
1629 Если (FocusedMovieScene->IsReadOnly())
1631   Завершает вызов без значения
1634 Объявляет — const FScopedTransaction Transaction(FText::Join(FText::FromString(" "), LOCTEXT("AddText", "Add"), GetSubTrackName()));
1635 Вызывает FocusedMovieScene->Modify()
1637 Объявляет — UMovieSceneSubTrack* NewTrack = FindOrCreateSubTrack(FocusedMovieScene, nullptr);
1638 Вызывает ensure(NewTrack)
1640 Если (GetSequencer().IsValid())
1642   Вызывает GetSequencer()->OnAddTrack(NewTrack, FGuid())
```

<a id="sym-1064850"></a>

## FSubTrackEditor::FindOrCreateSubTrack

Source/Editor/MovieSceneTools/Private/TrackEditors/SubTrackEditor.cpp, строка 1646 · function

```
UMovieSceneSubTrack * FSubTrackEditor::FindOrCreateSubTrack(UMovieScene * MovieScene,UMovieSceneTrack * Track) const
```

AST · строки 1646–1654

```
1648 Объявляет — UMovieSceneSubTrack* SubTrack = Cast<UMovieSceneSubTrack>(Track);
1649 Если (!SubTrack)
1651   Записывает в SubTrack значение Cast<UMovieSceneSubTrack>(MovieScene->AddTrack(GetSubTrackClass()))
1653 Возвращает SubTrack
```

<a id="sym-1064851"></a>

## FSubTrackEditor::HandleAddSubSequenceComboButtonGetMenuContent

Source/Editor/MovieSceneTools/Private/TrackEditors/SubTrackEditor.cpp, строка 1656 · function

```
TSharedRef<SWidget> FSubTrackEditor::HandleAddSubSequenceComboButtonGetMenuContent(UE::Sequencer::TWeakViewModelPtr<UE::Sequencer::FViewModel> WeakViewModel)
```

AST · строки 1656–1724

```
1658 Объявляет — using namespace UE::Sequencer;
1660 Объявляет — TViewModelPtr<FViewModel> ViewModel = WeakViewModel.Pin();
1661 Если (!ViewModel)
1663   Возвращает SNullWidget::NullWidget
1666 Объявляет — TViewModelPtr<ITrackExtension> TrackModel = ViewModel->FindAncestorOfType<ITrackExtension>(true);
1668 Если (!TrackModel)
1670   Возвращает SNullWidget::NullWidget
1673 Объявляет — UMovieSceneTrack* Track = TrackModel->GetTrack();
1675 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
1677 Вызывает MenuBuilder.BeginSection(NAME_None, LOCTEXT("TimeWarpCategory", "Time Warp"))
1679 Вызывает FSequencerUtilities::MakeTimeWarpMenuEntry(MenuBuilder, WeakViewModel)
1682 Вызывает MenuBuilder.BeginSection(TEXT("ChooseSequence"), LOCTEXT("InsertSequence", "Insert Sequence"))
1684 Вызывает MenuBuilder.AddMenuEntry( FText::Format(LOCTEXT("CreateNewText", "Create New {0} Asset"), GetSubTrackName()), FText::Format(LOCTEXT("CreateNewSectionTooltip", "Create new {0} asset and insert it at current time"), GetSubTrackName()), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(this, &FSubTrackEditor::InsertSection, Track)) )
1691 Объявляет — TSharedPtr<ISequencer> SequencerPtr = GetSequencer();
1692 Объявляет — UMovieSceneSequence* Sequence = SequencerPtr.IsValid() ? SequencerPtr->GetFocusedMovieSceneSequence() : nullptr;
1693 Объявляет — FAssetPickerConfig AssetPickerConfig;
1695 Записывает в AssetPickerConfig.OnAssetSelected значение FOnAssetSelected::CreateRaw( this, &FSubTrackEditor::HandleAddSubSequenceComboButtonMenuEntryExecute, Track)
1696 Записывает в AssetPickerConfig.OnAssetEnterPressed значение FOnAssetEnterPressed::CreateRaw( this, &FSubTrackEditor::HandleAddSubSequenceComboButtonMenuEntryEnterPressed, Track)
1697 Записывает в AssetPickerConfig.bAllowNullSelection значение false
1698 Записывает в AssetPickerConfig.bAddFilterUI значение true
1699 Записывает в AssetPickerConfig.bShowTypeInColumnView значение false
1700 Записывает в AssetPickerConfig.InitialAssetViewType значение EAssetViewType::List
1701 Записывает в AssetPickerConfig.Filter.bRecursiveClasses значение true
1702 Вызывает GetSupportedSequenceClassPaths(AssetPickerConfig.Filter.ClassPaths)
1703 Записывает в AssetPickerConfig.SaveSettingsName значение TEXT("SequencerAssetPicker")
1704 Вызывает AssetPickerConfig.AdditionalReferencingAssets.Add(FAssetData(Sequence))
1707 Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::Get().LoadModuleChecked<FContentBrowserModule>(TEXT("ContentBrowser"));
1709 Объявляет — const float WidthOverride = SequencerPtr.IsValid() ? SequencerPtr->GetSequencerSettings()->GetAssetBrowserWidth() : 500.f;
1710 Объявляет — const float HeightOverride = SequencerPtr.IsValid() ? SequencerPtr->GetSequencerSettings()->GetAssetBrowserHeight() : 400.f;
1712 Объявляет — TSharedPtr<SBox> MenuEntry = SNew(SBox) .WidthOverride(WidthOverride) .HeightOverride(HeightOverride) [ ContentBrowserModule.Get().CreateAssetPicker(AssetPickerConfig) ];
1719 Вызывает MenuBuilder.AddWidget(MenuEntry.ToSharedRef(), FText::GetEmpty(), true)
1721 Вызывает MenuBuilder.EndSection()
1723 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-1064852"></a>

## FSubTrackEditor::HandleAddSubSequenceComboButtonMenuEntryExecute

Source/Editor/MovieSceneTools/Private/TrackEditors/SubTrackEditor.cpp, строка 1726 · function

```
void FSubTrackEditor::HandleAddSubSequenceComboButtonMenuEntryExecute(const FAssetData & AssetData,UMovieSceneTrack * InTrack)
```

AST · строки 1726–1739

```
1728 Вызывает FSlateApplication::Get().DismissAllMenus()
1730 Объявляет — UObject* SelectedObject = AssetData.GetAsset();
1732 Если (SelectedObject && SelectedObject->IsA(UMovieSceneSequence::StaticClass()))
1734   Объявляет — UMovieSceneSequence* MovieSceneSequence = CastChecked<UMovieSceneSequence>(AssetData.GetAsset());
1736   Объявляет — int32 RowIndex = INDEX_NONE;
1737   Вызывает AnimatablePropertyChanged( FOnKeyProperty::CreateRaw( this, &FSubTrackEditor::AddKeyInternal, MovieSceneSequence, InTrack, RowIndex) )
```

<a id="sym-1064853"></a>

## FSubTrackEditor::HandleAddSubSequenceComboButtonMenuEntryEnterPressed

Source/Editor/MovieSceneTools/Private/TrackEditors/SubTrackEditor.cpp, строка 1741 · function

```
void FSubTrackEditor::HandleAddSubSequenceComboButtonMenuEntryEnterPressed(const TArray<FAssetData> & AssetData,UMovieSceneTrack * InTrack)
```

AST · строки 1741–1747

```
1743 Если (AssetData.Num() > 0)
1745   Вызывает HandleAddSubSequenceComboButtonMenuEntryExecute(AssetData[0].GetAsset(), InTrack)
```

<a id="sym-1064854"></a>

## FSubTrackEditor::AddSequenceToTrack

Source/Editor/MovieSceneTools/Private/TrackEditors/SubTrackEditor.cpp, строка 1749 · function

```
void FSubTrackEditor::AddSequenceToTrack(UMovieSceneSequence * InMovieSceneSequence,UMovieSceneTrack * InTrack)
```

AST · строки 1749–1753

```
1751 Объявляет — int32 RowIndex = INDEX_NONE;
1752 Вызывает AnimatablePropertyChanged(FOnKeyProperty::CreateRaw(this, &FSubTrackEditor::AddKeyInternal, InMovieSceneSequence, InTrack, RowIndex))
```

<a id="sym-1064855"></a>

## FSubTrackEditor::AddKeyInternal

Source/Editor/MovieSceneTools/Private/TrackEditors/SubTrackEditor.cpp, строка 1755 · function

```
FKeyPropertyResult FSubTrackEditor::AddKeyInternal(FFrameNumber KeyTime,UMovieSceneSequence * InMovieSceneSequence,UMovieSceneTrack * InTrack,int32 RowIndex)
```

AST · строки 1755–1804

```
1757 Объявляет — FKeyPropertyResult KeyPropertyResult;
1759 Если (InMovieSceneSequence->GetMovieScene()->GetPlaybackRange().IsEmpty())
1761   Объявляет — FNotificationInfo Info(FText::Format(LOCTEXT("InvalidSequenceDuration", "Invalid level sequence {0}. The sequence has no duration."), InMovieSceneSequence->GetDisplayName()));
1762   Записывает в Info.bUseLargeFont значение false
1763   Вызывает FSlateNotificationManager::Get().AddNotification(Info)
1764   Возвращает KeyPropertyResult
1767 Если (CanAddSubSequence(*InMovieSceneSequence))
1769   Объявляет — UMovieScene* MovieScene = GetFocusedMovieScene();
1771   Объявляет — UMovieSceneSubTrack* SubTrack = FindOrCreateSubTrack(MovieScene, InTrack);
1773   Объявляет — const FFrameRate TickResolution = InMovieSceneSequence->GetMovieScene()->GetTickResolution();
1774   Объявляет — const FQualifiedFrameTime InnerDuration = FQualifiedFrameTime( UE::MovieScene::DiscreteSize(InMovieSceneSequence->GetMovieScene()->GetPlaybackRange()), TickResolution);
1778   Объявляет — const FFrameRate OuterFrameRate = SubTrack->GetTypedOuter<UMovieScene>()->GetTickResolution();
1779   Объявляет — const int32 OuterDuration = InnerDuration.ConvertTo(OuterFrameRate).FrameNumber.Value;
1781   Объявляет — UMovieSceneSubSection* NewSection = SubTrack->AddSequenceOnRow(InMovieSceneSequence, KeyTime, OuterDuration, RowIndex);
1782   Записывает в KeyPropertyResult.bTrackModified значение true
1783   Вызывает KeyPropertyResult.SectionsCreated.Add(NewSection)
1785   Вызывает GetSequencer()->EmptySelection()
1786   Вызывает GetSequencer()->SelectSection(NewSection)
1787   Вызывает GetSequencer()->ThrobSectionSelection()
1789   Если (TickResolution != OuterFrameRate)
1791     Объявляет — FNotificationInfo Info(FText::Format(LOCTEXT("TickResolutionMismatch", "The parent sequence has a different tick resolution {0} than the newly added sequence {1}"), OuterFrameRate.ToPrettyText(), TickResolution.ToPrettyText()));
1792     Записывает в Info.bUseLargeFont значение false
1793     Вызывает FSlateNotificationManager::Get().AddNotification(Info)
1796   Возвращает KeyPropertyResult
1799 Объявляет — FNotificationInfo Info(FText::Format( LOCTEXT("InvalidSequence", "Invalid level sequence {0}. There could be a circular dependency or the sequences are not compatible."), InMovieSceneSequence->GetDisplayName()));
1800 Записывает в Info.bUseLargeFont значение false
1801 Вызывает FSlateNotificationManager::Get().AddNotification(Info)
1803 Возвращает KeyPropertyResult
```

<a id="sym-1064856"></a>

## FSubTrackEditor::HandleSequenceAdded

Source/Editor/MovieSceneTools/Private/TrackEditors/SubTrackEditor.cpp, строка 1806 · function

```
FKeyPropertyResult FSubTrackEditor::HandleSequenceAdded(FFrameNumber KeyTime,UMovieSceneSequence * Sequence,UMovieSceneTrack * Track,int32 RowIndex)
```

AST · строки 1806–1838

```
1808 Объявляет — FKeyPropertyResult KeyPropertyResult;
1810 Объявляет — UMovieScene* MovieScene = GetFocusedMovieScene();
1812 Объявляет — UMovieSceneSubTrack* SubTrack = FindOrCreateSubTrack(MovieScene, Track);
1814 Объявляет — const FFrameRate TickResolution = Sequence->GetMovieScene()->GetTickResolution();
1815 Объявляет — const FQualifiedFrameTime InnerDuration = FQualifiedFrameTime( UE::MovieScene::DiscreteSize(Sequence->GetMovieScene()->GetPlaybackRange()), TickResolution);
1819 Объявляет — const FFrameRate OuterFrameRate = SubTrack->GetTypedOuter<UMovieScene>()->GetTickResolution();
1820 Объявляет — const int32 OuterDuration = InnerDuration.ConvertTo(OuterFrameRate).FrameNumber.Value;
1822 Объявляет — UMovieSceneSubSection* NewSection = SubTrack->AddSequenceOnRow(Sequence, KeyTime, OuterDuration, RowIndex);
1823 Записывает в KeyPropertyResult.bTrackModified значение true
1824 Вызывает KeyPropertyResult.SectionsCreated.Add(NewSection)
1826 Вызывает GetSequencer()->EmptySelection()
1827 Вызывает GetSequencer()->SelectSection(NewSection)
1828 Вызывает GetSequencer()->ThrobSectionSelection()
1830 Если (TickResolution != OuterFrameRate)
1832   Объявляет — FNotificationInfo Info(FText::Format(LOCTEXT("TickResolutionMismatch", "The parent sequence has a different tick resolution {0} than the newly added sequence {1}"), OuterFrameRate.ToPrettyText(), TickResolution.ToPrettyText()));
1833   Записывает в Info.bUseLargeFont значение false
1834   Вызывает FSlateNotificationManager::Get().AddNotification(Info)
1837 Возвращает KeyPropertyResult
```

<a id="sym-1064857"></a>

## FSubSectionPainterUtil::PaintSection

Source/Editor/MovieSceneTools/Private/TrackEditors/SubTrackEditorBase.cpp, строка 20 · function

```
FSubSectionPainterResult FSubSectionPainterUtil::PaintSection(TSharedPtr<const ISequencer> Sequencer,const UMovieSceneSubSection & SectionObject,FSequencerSectionPainter & InPainter,FSubSectionPainterParams Params)
```

AST · строки 20–123

```
22 Объявляет — using namespace UE::MovieScene;
24 Объявляет — const TRange<FFrameNumber> SectionRange = SectionObject.GetRange();
25 Если (SectionRange.GetLowerBound().IsOpen() || SectionRange.GetUpperBound().IsOpen())
27   Возвращает FSSPR_InvalidSection
30 Объявляет — const int32 SectionSize = UE::MovieScene::DiscreteSize(SectionRange);
31 Если (SectionSize <= 0)
33   Возвращает FSSPR_InvalidSection
36 Объявляет — UMovieSceneSequence* InnerSequence = SectionObject.GetSequence();
37 Если (InnerSequence == nullptr || InnerSequence->GetMovieScene() == nullptr)
39   Возвращает FSSPR_NoInnerSequence
42 Объявляет — const ESlateDrawEffect DrawEffects = InPainter.bParentEnabled ? ESlateDrawEffect::None : ESlateDrawEffect::DisabledEffect;
44 Вызывает PaintSectionBounds(Sequencer, SectionObject, *InnerSequence, InPainter, DrawEffects)
46 Объявляет — UMovieScene* MovieScene = InnerSequence->GetMovieScene();
47 Объявляет — const int32 NumTracks = MovieScene->GetPossessableCount() + MovieScene->GetSpawnableCount() + MovieScene->GetTracks().Num();
49 Объявляет — FVector2D TopLeft = InPainter.SectionGeometry.AbsoluteToLocal(InPainter.SectionClippingRect.GetTopLeft()) + FVector2D(1.f, -1.f);
51 Объявляет — FSlateFontInfo FontInfo = FAppStyle::GetFontStyle("NormalFont");
53 Объявляет — TSharedRef<FSlateFontCache> FontCache = FSlateApplication::Get().GetRenderer()->GetFontCache();
55 Объявляет — auto GetFontHeight = [&] { return FontCache->GetMaxCharacterHeight(FontInfo, 1.f) + FontCache->GetBaseline(FontInfo, 1.f); };
59 Цикл с условием — while (GetFontHeight() > InPainter.SectionGeometry.Size.Y && FontInfo.Size > 11)
61   Записывает в FontInfo.Size значение FMath::Max(FMath::FloorToInt(FontInfo.Size - 6.f), 11)
64 Объявляет — uint32 LayerId = InPainter.LayerId;
65 Объявляет — FMargin ContentPadding = Params.ContentPadding;
67 Объявляет — FText TrackNumText, NetworkText;
68 Если (Params.bShowTrackNum)
70   Записывает в TrackNumText значение FText::Format(LOCTEXT("NumTracksFormat", "{0} track(s)"), FText::AsNumber(NumTracks))
73 Объявляет — EMovieSceneServerClientMask NetworkMask = SectionObject.GetNetworkMask();
74 Если (NetworkMask == EMovieSceneServerClientMask::Client)
76   Записывает в NetworkText значение LOCTEXT("SubSectionClientOnlyText", "(client only)")
78 Иначе
78   Если (NetworkMask == EMovieSceneServerClientMask::Server)
80     Записывает в NetworkText значение LOCTEXT("SubSectionServerOnlyText", "(server only)")
83 Объявляет — FText SectionText;
84 Если (!TrackNumText.IsEmpty() || !NetworkText.IsEmpty())
86   Записывает в SectionText значение FText::Format(LOCTEXT("SectionTextFormat", "{0} {1}"), TrackNumText, NetworkText)
88 Иначе
88   Если (!TrackNumText.IsEmpty())
90     Записывает в SectionText значение TrackNumText
92   Иначе
94     Записывает в SectionText значение NetworkText
98 Если (!SectionText.IsEmpty())
100   Объявляет — FSlateClippingZone ClippingZone(InPainter.SectionClippingRect.InsetBy(FMargin(1.0f)));
102   Вызывает InPainter.DrawElements.PushClip(ClippingZone)
104   Вызывает FSlateDrawElement::MakeText( InPainter.DrawElements, ++LayerId, InPainter.SectionGeometry.ToPaintGeometry( FVector2D(InPainter.SectionGeometry.Size.X, GetFontHeight()), FSlateLayoutTransform(TopLeft + FVector2D(ContentPadding.Left, ContentPadding.Top) + FVector2D(11.f, GetFontHeight()*2.f)) ), SectionText, FontInfo, DrawEffects, FColor(200, 200, 200, static_cast<uint8>(255 * InPainter.GhostAlpha)) )
117   Вызывает InPainter.DrawElements.PopClip()
120 Записывает в InPainter.LayerId значение LayerId
122 Возвращает FSSPR_Success
```

<a id="sym-1064858"></a>

## FSubSectionPainterUtil::PaintSection::__anon75a61b230102

Source/Editor/MovieSceneTools/Private/TrackEditors/SubTrackEditorBase.cpp, строка 56 · function

```
FSubSectionPainterUtil::PaintSection::__anon75a61b230102
```

Лямбда AST · строки 56–58

```
55 Захват лямбды — [&]
57 Возвращает FontCache->GetMaxCharacterHeight(FontInfo, 1.f) + FontCache->GetBaseline(FontInfo, 1.f)
```

<a id="sym-1064859"></a>

## FSubSectionPainterUtil::PaintSectionBounds

Source/Editor/MovieSceneTools/Private/TrackEditors/SubTrackEditorBase.cpp, строка 125 · function

```
void FSubSectionPainterUtil::PaintSectionBounds(TSharedPtr<const ISequencer> Sequencer,const UMovieSceneSubSection & SectionObject,const UMovieSceneSequence & InnerSequence,FSequencerSectionPainter & InPainter,ESlateDrawEffect DrawEffects)
```

AST · строки 125–298

```
127 Объявляет — const uint8 GhostAlpha = static_cast<uint8>(255 * InPainter.GhostAlpha);
128 Объявляет — const FFrameNumber SectionStartFrame = SectionObject.GetInclusiveStartFrame();
129 Объявляет — const UMovieScene* MovieScene = InnerSequence.GetMovieScene();
131 Объявляет — const FMovieSceneSequenceTransform OuterToInnerTransform = SectionObject.OuterToInnerTransform();
132 Объявляет — const FMovieSceneInverseSequenceTransform InnerToOuterTransform = OuterToInnerTransform.Inverse();
134 Объявляет — const TRange<FFrameTime> SectionTimeRange = UE::MovieScene::ConvertToFrameTimeRange(SectionObject.GetRange());
135 Объявляет — const int32 SectionSize = UE::MovieScene::DiscreteSize(SectionObject.GetRange());
137 Объявляет — int32 LayerId = InPainter.LayerId;
138 Объявляет — const int32 LineLayerIdOffset = 10;
139 Объявляет — const int32 BoxLayerIdOffset = 5;
140 Записывает в InPainter.LayerId значение LayerId + LineLayerIdOffset + BoxLayerIdOffset + 1
142 Объявляет — TOptional<FFrameTime> FirstTime, LastTime;
143 Объявляет — auto PaintDashedLine = [&](FFrameTime InTime, FColor Tint, float LineNudge) { float Offset = InPainter.GetTimeConverter().FrameToPixel(InTime) + LineNudge; if (!FirstTime) { FirstTime = InTime; } LastTime = InTime; // Don't actually draw it if it is out of bounds if (Offset < 0 || Offset >= InPainter.SectionGeometry.Size.X) { return; } TArray<FVector2f> NewVector; NewVector.Reserve(2); NewVector.Add(FVector2f(Offset, 0.f)); NewVector.Add(FVector2f(Offset, InPainter.SectionGeometry.Size.Y)); constexpr float Thickness = 1.f; constexpr float DashLengthPx = 3.f; FSlateDrawElement::MakeDashedLines( InPainter.DrawElements, LayerId + LineLayerIdOffset, InPainter.SectionGeometry.ToPaintGeometry(), MoveTemp(NewVector), DrawEffects, Tint, Thickness, DashLengthPx ); };
179 Объявляет — auto PaintLine = [&](FFrameTime InTime, FColor Tint, float LineNudge) { float Offset = InPainter.GetTimeConverter().FrameToPixel(InTime) + LineNudge; if (!FirstTime) { FirstTime = InTime; } LastTime = InTime; // Don't actually draw it if it is out of bounds if (Offset < 0 || Offset >= InPainter.SectionGeometry.Size.X) { return; } // add green line for playback start FSlateDrawElement::MakeBox( InPainter.DrawElements, LayerId + LineLayerIdOffset, InPainter.SectionGeometry.ToPaintGeometry( FVector2f(1.0f, InPainter.SectionGeometry.Size.Y), FSlateLayoutTransform(FVector2f(Offset, 0.f)) ), FAppStyle::GetBrush("WhiteBrush"), DrawEffects, Tint ); };
210 Объявляет — FLinearColor PlaybackRangeStartColor = Sequencer->GetSequencerSettings()->GetPlaybackRangeStartColor();
211 Объявляет — FLinearColor PlaybackRangeEndColor = Sequencer->GetSequencerSettings()->GetPlaybackRangeEndColor();
213 Объявляет — FColor RedTint(192, 48, 48, GhostAlpha);
214 Объявляет — FLinearColor SectionTint = InPainter.GetSectionColor().LinearRGBToHSV();
215 Обновляет SectionTint.B операцией *= с 0.1f
216 Записывает в SectionTint значение SectionTint.HSVToLinearRGB()
218 Объявляет — auto PaintBoundary = [PaintDashedLine, SectionTint, LayerId](FFrameTime Time) { PaintDashedLine(Time, SectionTint.ToFColor(true), 0.f); return true; };
224 Если (!OuterToInnerTransform.ExtractBoundariesWithinRange(SectionStartFrame, SectionStartFrame + SectionSize, PaintBoundary))
227   Объявляет — TOptional<FFrameTime> StartBound = InnerToOuterTransform.TryTransformTime(MovieScene->GetPlaybackRange().GetLowerBoundValue());
228   Объявляет — TOptional<FFrameTime> EndBound = InnerToOuterTransform.TryTransformTime(MovieScene->GetPlaybackRange().GetUpperBoundValue());
230   Если (StartBound)
232     Вызывает PaintLine(StartBound.GetValue(), PlaybackRangeStartColor.CopyWithNewOpacity(GhostAlpha).ToFColor(true), 0.f)
234   Если (EndBound)
236     Вызывает PaintLine(EndBound.GetValue(), PlaybackRangeEndColor.CopyWithNewOpacity(GhostAlpha).ToFColor(true), 1.f)
241 Если (FirstTime && FirstTime.GetValue() > SectionTimeRange.GetLowerBoundValue())
243   Объявляет — TOptional<FFrameTime> PreceedingInvalidTime;
244   Объявляет — auto SetPreceedingInvalidTime = [&PreceedingInvalidTime](FFrameTime InTime) { PreceedingInvalidTime = InTime; return false; };
250   Вызывает OuterToInnerTransform.ExtractBoundariesWithinRange(MIN_int32, SectionTimeRange.GetLowerBoundValue(), SetPreceedingInvalidTime)
251   Если (!PreceedingInvalidTime)
253     Объявляет — const float WidthFactor = FMath::Min(1.f, static_cast<float>((FirstTime.GetValue().AsDecimal() - SectionTimeRange.GetLowerBoundValue().AsDecimal()) / SectionTimeRange.Size<FFrameTime>().AsDecimal()));
255     Вызывает FSlateDrawElement::MakeBox( InPainter.DrawElements, LayerId + BoxLayerIdOffset, InPainter.SectionGeometry.ToPaintGeometry( FVector2f(InPainter.SectionGeometry.Size.X * WidthFactor-1, InPainter.SectionGeometry.Size.Y), FSlateLayoutTransform() ), FAppStyle::GetBrush("WhiteBrush"), DrawEffects, FLinearColor::Black.CopyWithNewOpacity(0.5f) )
270 Если (LastTime && LastTime.GetValue() < SectionTimeRange.GetUpperBoundValue())
272   Объявляет — TOptional<FFrameTime> ProceedingInvalidTime;
273   Объявляет — auto SetProceedingInvalidTime = [&ProceedingInvalidTime](FFrameTime InTime) { ProceedingInvalidTime = InTime; return false; };
279   Вызывает OuterToInnerTransform.ExtractBoundariesWithinRange(SectionTimeRange.GetUpperBoundValue(), MAX_int32, SetProceedingInvalidTime)
280   Если (!ProceedingInvalidTime)
282     Объявляет — const float Offset = FMath::Max(0.f, InPainter.GetTimeConverter().FrameToPixel(LastTime.GetValue()) + 1);
283     Объявляет — const float WidthFactor = FMath::Min(1.f, 1.f - static_cast<float>((LastTime.GetValue().AsDecimal() - SectionTimeRange.GetLowerBoundValue().AsDecimal()) / SectionTimeRange.Size<FFrameTime>().AsDecimal()));
285     Вызывает FSlateDrawElement::MakeBox( InPainter.DrawElements, LayerId + BoxLayerIdOffset, InPainter.SectionGeometry.ToPaintGeometry( FVector2f(InPainter.SectionGeometry.Size.X * WidthFactor-1, InPainter.SectionGeometry.Size.Y), FSlateLayoutTransform(FVector2f(Offset, 0.f)) ), FAppStyle::GetBrush("WhiteBrush"), DrawEffects, FLinearColor::Black.CopyWithNewOpacity(0.5f) )
```

<a id="sym-1064860"></a>

## FSubSectionPainterUtil::PaintSectionBounds::__anon75a61b230202

Source/Editor/MovieSceneTools/Private/TrackEditors/SubTrackEditorBase.cpp, строка 144 · function

```
FSubSectionPainterUtil::PaintSectionBounds::__anon75a61b230202(FFrameTime InTime, FColor Tint, float LineNudge)
```

Лямбда AST · строки 144–177

```
143 Захват лямбды — [&]
145 Объявляет — float Offset = InPainter.GetTimeConverter().FrameToPixel(InTime) + LineNudge;
147 Если (!FirstTime)
149   Записывает в FirstTime значение InTime
151 Записывает в LastTime значение InTime
154 Если (Offset < 0 || Offset >= InPainter.SectionGeometry.Size.X)
156   Завершает вызов без значения
159 Объявляет — TArray<FVector2f> NewVector;
160 Вызывает NewVector.Reserve(2)
162 Вызывает NewVector.Add(FVector2f(Offset, 0.f))
163 Вызывает NewVector.Add(FVector2f(Offset, InPainter.SectionGeometry.Size.Y))
165 Объявляет — constexpr float Thickness = 1.f;
166 Объявляет — constexpr float DashLengthPx = 3.f;
167 Вызывает FSlateDrawElement::MakeDashedLines( InPainter.DrawElements, LayerId + LineLayerIdOffset, InPainter.SectionGeometry.ToPaintGeometry(), MoveTemp(NewVector), DrawEffects, Tint, Thickness, DashLengthPx )
```

<a id="sym-1064861"></a>

## FSubSectionPainterUtil::PaintSectionBounds::__anon75a61b230302

Source/Editor/MovieSceneTools/Private/TrackEditors/SubTrackEditorBase.cpp, строка 180 · function

```
FSubSectionPainterUtil::PaintSectionBounds::__anon75a61b230302(FFrameTime InTime, FColor Tint, float LineNudge)
```

Лямбда AST · строки 180–207

```
179 Захват лямбды — [&]
181 Объявляет — float Offset = InPainter.GetTimeConverter().FrameToPixel(InTime) + LineNudge;
183 Если (!FirstTime)
185   Записывает в FirstTime значение InTime
187 Записывает в LastTime значение InTime
190 Если (Offset < 0 || Offset >= InPainter.SectionGeometry.Size.X)
192   Завершает вызов без значения
196 Вызывает FSlateDrawElement::MakeBox( InPainter.DrawElements, LayerId + LineLayerIdOffset, InPainter.SectionGeometry.ToPaintGeometry( FVector2f(1.0f, InPainter.SectionGeometry.Size.Y), FSlateLayoutTransform(FVector2f(Offset, 0.f)) ), FAppStyle::GetBrush("WhiteBrush"), DrawEffects, Tint )
```

<a id="sym-1064862"></a>

## FSubSectionPainterUtil::PaintSectionBounds::__anon75a61b230402

Source/Editor/MovieSceneTools/Private/TrackEditors/SubTrackEditorBase.cpp, строка 219 · function

```
FSubSectionPainterUtil::PaintSectionBounds::__anon75a61b230402(FFrameTime Time)
```

Лямбда AST · строки 219–222

```
218 Захват лямбды — [PaintDashedLine, SectionTint, LayerId]
220 Вызывает PaintDashedLine(Time, SectionTint.ToFColor(true), 0.f)
221 Возвращает true
```

<a id="sym-1064863"></a>

## FSubSectionPainterUtil::PaintSectionBounds::__anon75a61b230502

Source/Editor/MovieSceneTools/Private/TrackEditors/SubTrackEditorBase.cpp, строка 245 · function

```
FSubSectionPainterUtil::PaintSectionBounds::__anon75a61b230502(FFrameTime InTime)
```

Лямбда AST · строки 245–248

```
244 Захват лямбды — [&PreceedingInvalidTime]
246 Записывает в PreceedingInvalidTime значение InTime
247 Возвращает false
```

<a id="sym-1064864"></a>

## FSubSectionPainterUtil::PaintSectionBounds::__anon75a61b230602

Source/Editor/MovieSceneTools/Private/TrackEditors/SubTrackEditorBase.cpp, строка 274 · function

```
FSubSectionPainterUtil::PaintSectionBounds::__anon75a61b230602(FFrameTime InTime)
```

Лямбда AST · строки 274–277

```
273 Захват лямбды — [&ProceedingInvalidTime]
275 Записывает в ProceedingInvalidTime значение InTime
276 Возвращает false
```

<a id="sym-1064865"></a>

## FSubSectionEditorUtil::FSubSectionEditorUtil

Source/Editor/MovieSceneTools/Private/TrackEditors/SubTrackEditorBase.cpp, строка 301 · function

```
FSubSectionEditorUtil::FSubSectionEditorUtil(UMovieSceneSubSection & InSection)
```

AST · строки 301–305

```
302 Инициализирует — : SectionObject(InSection) , PreDilateTimeScale(1.f)
304 Пустое тело функции.
```

<a id="sym-1064866"></a>

## FSubSectionEditorUtil::~FSubSectionEditorUtil

Source/Editor/MovieSceneTools/Private/TrackEditors/SubTrackEditorBase.cpp, строка 307 · function

```
FSubSectionEditorUtil::~FSubSectionEditorUtil()
```

AST · строки 307–308

```
308 Пустое тело функции.
```

<a id="sym-1064867"></a>

## FSubSectionEditorUtil::BeginResizeSection

Source/Editor/MovieSceneTools/Private/TrackEditors/SubTrackEditorBase.cpp, строка 310 · function

```
void FSubSectionEditorUtil::BeginResizeSection()
```

AST · строки 310–313

```
312 Записывает в InitialDragTransform значение MakeUnique<FMovieSceneSequenceTransform>(SectionObject.OuterToInnerTransform())
```

<a id="sym-1064868"></a>

## FSubSectionEditorUtil::ResizeSection

Source/Editor/MovieSceneTools/Private/TrackEditors/SubTrackEditorBase.cpp, строка 315 · function

```
FFrameNumber FSubSectionEditorUtil::ResizeSection(ESequencerSectionResizeMode ResizeMode,FFrameNumber ResizeTime)
```

AST · строки 315–346

```
317 Объявляет — UMovieSceneSequence* InnerSequence = SectionObject.GetSequence();
318 Объявляет — UMovieScene* InnerMovieScene = InnerSequence ? InnerSequence->GetMovieScene() : nullptr;
320 Если (SectionObject.Parameters.TimeScale.GetType() == EMovieSceneTimeWarpType::Custom)
322   Возвращает ResizeTime
325 Если (ResizeMode == SSRM_LeadingEdge && InnerMovieScene != nullptr)
327   Объявляет — TRange<FFrameNumber> Range = InnerMovieScene->GetPlaybackRange();
330   Объявляет — FFrameNumber NewStartTime = InitialDragTransform->TransformTime(ResizeTime).RoundToFrame();
333   Записывает в NewStartTime значение NewStartTime - Range.GetLowerBoundValue()
335   Если (SectionObject.Parameters.bCanLoop)
337     Записывает в SectionObject.Parameters.FirstLoopStartFrameOffset значение NewStartTime
339   Иначе
341     Записывает в SectionObject.Parameters.StartFrameOffset значение NewStartTime
345 Возвращает ResizeTime
```

<a id="sym-1064869"></a>

## FSubSectionEditorUtil::BeginSlipSection

Source/Editor/MovieSceneTools/Private/TrackEditors/SubTrackEditorBase.cpp, строка 348 · function

```
void FSubSectionEditorUtil::BeginSlipSection()
```

Передаёт управление BeginResizeSection без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 348–352

```
351 Вызывает BeginResizeSection()
```

<a id="sym-1064870"></a>

## FSubSectionEditorUtil::SlipSection

Source/Editor/MovieSceneTools/Private/TrackEditors/SubTrackEditorBase.cpp, строка 354 · function

```
FFrameNumber FSubSectionEditorUtil::SlipSection(FFrameNumber SlipTime)
```

AST · строки 354–380

```
356 Объявляет — UMovieSceneSequence* InnerSequence = SectionObject.GetSequence();
357 Объявляет — UMovieScene* InnerMovieScene = InnerSequence ? InnerSequence->GetMovieScene() : nullptr;
359 Если (InnerMovieScene != nullptr)
361   Объявляет — TRange<FFrameNumber> Range = InnerMovieScene->GetPlaybackRange();
364   Объявляет — FFrameNumber NewStartTime = InitialDragTransform->TransformTime(SlipTime).RoundToFrame();
367   Записывает в NewStartTime значение NewStartTime - Range.GetLowerBoundValue()
369   Если (SectionObject.Parameters.bCanLoop)
371     Записывает в SectionObject.Parameters.FirstLoopStartFrameOffset значение NewStartTime
373   Иначе
375     Записывает в SectionObject.Parameters.StartFrameOffset значение NewStartTime
379 Возвращает SlipTime
```

<a id="sym-1064871"></a>

## FSubSectionEditorUtil::BeginDilateSection

Source/Editor/MovieSceneTools/Private/TrackEditors/SubTrackEditorBase.cpp, строка 382 · function

```
void FSubSectionEditorUtil::BeginDilateSection()
```

AST · строки 382–397

```
384 Если (SectionObject.Parameters.TimeScale.GetType() == EMovieSceneTimeWarpType::FixedPlayRate)
386   Записывает в PreDilateTimeScale значение SectionObject.Parameters.TimeScale.AsFixedPlayRate()
388 Иначе
388   Если (SectionObject.Parameters.TimeScale.GetType() == EMovieSceneTimeWarpType::Custom)
390     Объявляет — FMovieSceneTimeWarpChannel* Channel = SectionObject.GetChannelProxy().GetChannel<FMovieSceneTimeWarpChannel>(0);
391     Если (Channel)
393       Вызывает SectionObject.Parameters.TimeScale.AsCustom()->Modify()
394       Записывает в PreDilateChannel значение MakeUnique<FMovieSceneTimeWarpChannel>(*Channel)
```

<a id="sym-1064872"></a>

## FSubSectionEditorUtil::DilateSection

Source/Editor/MovieSceneTools/Private/TrackEditors/SubTrackEditorBase.cpp, строка 399 · function

```
void FSubSectionEditorUtil::DilateSection(const TRange<FFrameNumber> & NewRange,float DilationFactor)
```

AST · строки 399–422

```
401 Если (SectionObject.Parameters.TimeScale.GetType() == EMovieSceneTimeWarpType::FixedPlayRate)
404   Объявляет — double NewDilation = FMath::Clamp(PreDilateTimeScale / DilationFactor, -1000000.0, 1000000);
405   Вызывает SectionObject.Parameters.TimeScale.Set(NewDilation)
407 Иначе
407   Если (SectionObject.Parameters.TimeScale.GetType() == EMovieSceneTimeWarpType::Custom)
409     Объявляет — FMovieSceneTimeWarpChannel* Channel = SectionObject.GetChannelProxy().GetChannel<FMovieSceneTimeWarpChannel>(0);
410     Если (Channel)
412       Записывает в *Channel значение *PreDilateChannel
415       Вызывает Dilate(Channel, FFrameNumber(0), DilationFactor)
417       Вызывает SectionObject.Parameters.TimeScale.AsCustom()->MarkAsChanged()
421 Вызывает SectionObject.SetRange(NewRange)
```

<a id="sym-1064873"></a>

## FSubTrackEditorUtil::CanAddSubSequence

Source/Editor/MovieSceneTools/Private/TrackEditors/SubTrackEditorBase.cpp, строка 425 · function

```
bool FSubTrackEditorUtil::CanAddSubSequence(const UMovieSceneSequence * CurrentSequence,const UMovieSceneSequence & SubSequence)
```

AST · строки 425–461

```
428 Если ((CurrentSequence == nullptr) || (CurrentSequence == &SubSequence) || (CurrentSequence->GetMovieScene() == nullptr))
430   Возвращает false
433 Если (!CurrentSequence->IsSubSequenceCompatible(SubSequence))
435   Возвращает false
439 Объявляет — UMovieScene* SequenceMovieScene = SubSequence.GetMovieScene();
441 Если (SequenceMovieScene == nullptr)
443   Возвращает false
448 Объявляет — UMovieSceneSubTrack* SequenceSubTrack = SequenceMovieScene->FindTrack<UMovieSceneSubTrack>();
449 Если (SequenceSubTrack && SequenceSubTrack->ContainsSequence(*CurrentSequence, true))
451   Возвращает false
454 Объявляет — UMovieSceneCinematicShotTrack* SequenceCinematicTrack = SequenceMovieScene->FindTrack<UMovieSceneCinematicShotTrack>();
455 Если (SequenceCinematicTrack && SequenceCinematicTrack->ContainsSequence(*CurrentSequence, true))
457   Возвращает false
460 Возвращает true
```

<a id="sym-1064874"></a>

## FSubTrackEditorUtil::FindOrAddMetaData

Source/Editor/MovieSceneTools/Private/TrackEditors/SubTrackEditorBase.cpp, строка 463 · function

```
UMovieSceneMetaData * FSubTrackEditorUtil::FindOrAddMetaData(UMovieSceneSequence * Sequence)
```

AST · строки 463–472

```
465 Если (!Sequence)
467   Возвращает nullptr
470 Объявляет — ULevelSequence* LevelSequence = Cast<ULevelSequence>(Sequence);
471 Возвращает LevelSequence ? LevelSequence->FindOrAddMetaData<UMovieSceneMetaData>() : nullptr
```

<a id="sym-1064875"></a>

## FSubTrackEditorUtil::GetMetaDataText

Source/Editor/MovieSceneTools/Private/TrackEditors/SubTrackEditorBase.cpp, строка 474 · function

```
FText FSubTrackEditorUtil::GetMetaDataText(const UMovieSceneSequence * Sequence)
```

AST · строки 474–498

```
476 Объявляет — const ULevelSequence* LevelSequence = Cast<const ULevelSequence>(Sequence);
477 Если (!LevelSequence)
479   Возвращает FText::GetEmpty()
482 Объявляет — const UMovieSceneMetaData* MetaData = LevelSequence->FindMetaData<const UMovieSceneMetaData>();
483 Если (!MetaData)
485   Возвращает FText::GetEmpty()
488 Если (MetaData->IsEmpty())
490   Возвращает FText::GetEmpty()
493 Возвращает FText::Format(LOCTEXT("MetaDataContentFormat", "Author: {0}\nCreated: {1}\nNotes: {2}"), FText::FromString(MetaData->GetAuthor()), FText::AsDateTime(MetaData->GetCreated()), FText::FromString(MetaData->GetNotes()) )
```

<a id="sym-1064876"></a>

## UE::Sequencer::FScrubberHotspot::FScrubberHotspot

Source/Editor/MovieSceneTools/Private/TrackEditors/TimeWarpTrackEditor.cpp, строка 38 · function

```
UE::Sequencer::FScrubberHotspot::FScrubberHotspot(TWeakPtr<ISequencer> InWeakSequencer)
```

AST · строки 38–40

```
39 Инициализирует — : WeakSequencer(InWeakSequencer)
40 Пустое тело функции.
```

<a id="sym-1064877"></a>

## UE::Sequencer::FScrubberHotspot::UpdateOnHover

Source/Editor/MovieSceneTools/Private/TrackEditors/TimeWarpTrackEditor.cpp, строка 42 · function

```
void UE::Sequencer::FScrubberHotspot::UpdateOnHover(FTrackAreaViewModel & InTrackArea) const
```

Передаёт управление InTrackArea.AttemptToActivateTool с аргументами "Movement". Сам вызов записан как отдельная инструкция.

AST · строки 42–45

```
44 Вызывает InTrackArea.AttemptToActivateTool("Movement")
```

<a id="sym-1064878"></a>

## UE::Sequencer::FScrubberHotspot::GetTime

Source/Editor/MovieSceneTools/Private/TrackEditors/TimeWarpTrackEditor.cpp, строка 47 · function

```
TOptional<FFrameNumber> UE::Sequencer::FScrubberHotspot::GetTime() const
```

AST · строки 47–55

```
49 Объявляет — TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin();
50 Если (Sequencer)
52   Возвращает Sequencer->GetLocalTime().Time.FrameNumber
54 Возвращает TOptional<FFrameNumber>()
```

<a id="sym-1064879"></a>

## UE::Sequencer::FScrubberHotspot::InitiateDrag

Source/Editor/MovieSceneTools/Private/TrackEditors/TimeWarpTrackEditor.cpp, строка 57 · function

```
TSharedPtr<ISequencerEditToolDragOperation> UE::Sequencer::FScrubberHotspot::InitiateDrag(const FPointerEvent & MouseEvent)
```

AST · строки 57–145

```
59 Операция — struct FScrubLocalTime : ISequencerEditToolDragOperation { TWeakPtr<ISequencer> WeakSequencer; FScrubLocalTime(TWeakPtr<ISequencer> InWeakSequencer) : WeakSequencer(InWeakSequencer) {} void OnBeginDrag(const FPointerEvent& MouseEvent, FVector2D LocalMousePos, const FVirtualTrackArea& VirtualTrackArea) override { if (TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin()) { Sequencer->OnBeginScrubbing(); } } void OnDrag(const FPointerEvent& MouseEvent, FVector2D LocalMousePos, const FVirtualTrackArea& VirtualTrackArea) override { FFrameTime ScrubTime = VirtualTrackArea.PixelToFrame(LocalMousePos.X); if (TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin()) { USequencerSettings* Settings = Sequencer->GetSequencerSettings(); if (Settings->GetForceWholeFrames()) { ScrubTime = FFrameRate::Snap(ScrubTime, Sequencer->GetFocusedTickResolution(), Sequencer->GetFocusedDisplayRate()); } ENearestKeyOption NearestKeyOption = MouseEvent.IsShiftDown() ? ENearestKeyOption::NKO_SearchKeys | ENearestKeyOption::NKO_SearchSections | ENearestKeyOption::NKO_SearchMarkers : ENearestKeyOption::NKO_None; if (Settings->GetIsSnapEnabled() || MouseEvent.IsShiftDown()) { if (Settings->GetSnapPlayTimeToKeys()) { EnumAddFlags(NearestKeyOption, ENearestKeyOption::NKO_SearchKeys); } if (Settings->GetSnapPlayTimeToSections()) { EnumAddFlags(NearestKeyOption, ENearestKeyOption::NKO_SearchSections); } if (Settings->GetSnapPlayTimeToMarkers()) { EnumAddFlags(NearestKeyOption, ENearestKeyOption::NKO_SearchMarkers); } FFrameNumber NearestKey = Sequencer->OnGetNearestKey(ScrubTime, NearestKeyOption); static float MouseTolerance = 20.f; if (FMath::IsNearlyEqual(VirtualTrackArea.FrameToPixel(NearestKey), LocalMousePos.X, MouseTolerance)) { ScrubTime = NearestKey; } } // @todo: Autoscroll goes wild when scrubbing warped time. // That is an intricate system that needs updating to handle warped times, but for now // we just hack it off when scrubbing. if (Settings->GetAutoScrollEnabled()) { Settings->SetAutoScrollEnabled(false); Sequencer->OnScrubPositionChanged(ScrubTime, true, true); Settings->SetAutoScrollEnabled(true); } else { Sequencer->OnScrubPositionChanged(ScrubTime, true, true); } } } void OnEndDrag( const FPointerEvent& MouseEvent, FVector2D LocalMousePos, const FVirtualTrackArea& VirtualTrackArea) override { if (TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin()) { Sequencer->OnEndScrubbing(); } } FCursorReply GetCursor() const override { return FCursorReply::Cursor(EMouseCursor::Default); } int32 OnPaint(const FGeometry& AllottedGeometry, const FSlateRect& MyCullingRect, FSlateWindowElementList& OutDrawElements, int32 LayerId) const override { return LayerId; } }
144 Возвращает MakeShared<FScrubLocalTime>(WeakSequencer)
```

<a id="sym-1064880"></a>

## UE::Sequencer::FScrubberHotspot::InitiateDrag::FScrubLocalTime::FScrubLocalTime

Source/Editor/MovieSceneTools/Private/TrackEditors/TimeWarpTrackEditor.cpp, строка 62 · function

```
UE::Sequencer::FScrubberHotspot::InitiateDrag::FScrubLocalTime::FScrubLocalTime(TWeakPtr<ISequencer> InWeakSequencer)
```

AST · строки 62–64

```
63 Инициализирует — : WeakSequencer(InWeakSequencer)
64 Пустое тело функции.
```

<a id="sym-1064881"></a>

## UE::Sequencer::FScrubberHotspot::InitiateDrag::FScrubLocalTime::OnBeginDrag

Source/Editor/MovieSceneTools/Private/TrackEditors/TimeWarpTrackEditor.cpp, строка 66 · function

```
void UE::Sequencer::FScrubberHotspot::InitiateDrag::FScrubLocalTime::OnBeginDrag(const FPointerEvent & MouseEvent,FVector2D LocalMousePos,const FVirtualTrackArea & VirtualTrackArea)
```

AST · строки 66–72

```
68 Если (TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin())
70   Вызывает Sequencer->OnBeginScrubbing()
```

<a id="sym-1064882"></a>

## UE::Sequencer::FScrubberHotspot::InitiateDrag::FScrubLocalTime::OnDrag

Source/Editor/MovieSceneTools/Private/TrackEditors/TimeWarpTrackEditor.cpp, строка 73 · function

```
void UE::Sequencer::FScrubberHotspot::InitiateDrag::FScrubLocalTime::OnDrag(const FPointerEvent & MouseEvent,FVector2D LocalMousePos,const FVirtualTrackArea & VirtualTrackArea)
```

AST · строки 73–126

```
75 Объявляет — FFrameTime ScrubTime = VirtualTrackArea.PixelToFrame(LocalMousePos.X);
76 Если (TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin())
78   Объявляет — USequencerSettings* Settings = Sequencer->GetSequencerSettings();
79   Если (Settings->GetForceWholeFrames())
81     Записывает в ScrubTime значение FFrameRate::Snap(ScrubTime, Sequencer->GetFocusedTickResolution(), Sequencer->GetFocusedDisplayRate())
84   Объявляет — ENearestKeyOption NearestKeyOption = MouseEvent.IsShiftDown() ? ENearestKeyOption::NKO_SearchKeys | ENearestKeyOption::NKO_SearchSections | ENearestKeyOption::NKO_SearchMarkers : ENearestKeyOption::NKO_None;
88   Если (Settings->GetIsSnapEnabled() || MouseEvent.IsShiftDown())
90     Если (Settings->GetSnapPlayTimeToKeys())
92       Вызывает EnumAddFlags(NearestKeyOption, ENearestKeyOption::NKO_SearchKeys)
94     Если (Settings->GetSnapPlayTimeToSections())
96       Вызывает EnumAddFlags(NearestKeyOption, ENearestKeyOption::NKO_SearchSections)
98     Если (Settings->GetSnapPlayTimeToMarkers())
100       Вызывает EnumAddFlags(NearestKeyOption, ENearestKeyOption::NKO_SearchMarkers)
103     Объявляет — FFrameNumber NearestKey = Sequencer->OnGetNearestKey(ScrubTime, NearestKeyOption);
105     Объявляет — static float MouseTolerance = 20.f;
106     Если (FMath::IsNearlyEqual(VirtualTrackArea.FrameToPixel(NearestKey), LocalMousePos.X, MouseTolerance))
108       Записывает в ScrubTime значение NearestKey
115   Если (Settings->GetAutoScrollEnabled())
117     Вызывает Settings->SetAutoScrollEnabled(false)
118     Вызывает Sequencer->OnScrubPositionChanged(ScrubTime, true, true)
119     Вызывает Settings->SetAutoScrollEnabled(true)
121   Иначе
123     Вызывает Sequencer->OnScrubPositionChanged(ScrubTime, true, true)
```

<a id="sym-1064883"></a>

## UE::Sequencer::FScrubberHotspot::InitiateDrag::FScrubLocalTime::OnEndDrag

Source/Editor/MovieSceneTools/Private/TrackEditors/TimeWarpTrackEditor.cpp, строка 127 · function

```
void UE::Sequencer::FScrubberHotspot::InitiateDrag::FScrubLocalTime::OnEndDrag(const FPointerEvent & MouseEvent,FVector2D LocalMousePos,const FVirtualTrackArea & VirtualTrackArea)
```

AST · строки 127–133

```
129 Если (TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin())
131   Вызывает Sequencer->OnEndScrubbing()
```

<a id="sym-1064884"></a>

## UE::Sequencer::FScrubberHotspot::InitiateDrag::FScrubLocalTime::GetCursor

Source/Editor/MovieSceneTools/Private/TrackEditors/TimeWarpTrackEditor.cpp, строка 134 · function

```
FCursorReply UE::Sequencer::FScrubberHotspot::InitiateDrag::FScrubLocalTime::GetCursor() const
```

Возвращает результат FCursorReply::Cursor с аргументами EMouseCursor::Default. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 134–137

```
136 Возвращает FCursorReply::Cursor(EMouseCursor::Default)
```

<a id="sym-1064885"></a>

## UE::Sequencer::FScrubberHotspot::InitiateDrag::FScrubLocalTime::OnPaint

Source/Editor/MovieSceneTools/Private/TrackEditors/TimeWarpTrackEditor.cpp, строка 138 · function

```
int32 UE::Sequencer::FScrubberHotspot::InitiateDrag::FScrubLocalTime::OnPaint(const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId) const
```

AST · строки 138–141

```
140 Возвращает LayerId
```

<a id="sym-1064886"></a>

## UE::Sequencer::FScrubberHotspot::GetCursor

Source/Editor/MovieSceneTools/Private/TrackEditors/TimeWarpTrackEditor.cpp, строка 147 · function

```
FCursorReply UE::Sequencer::FScrubberHotspot::GetCursor() const
```

Возвращает результат FCursorReply::Cursor с аргументами EMouseCursor::Default. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 147–150

```
149 Возвращает FCursorReply::Cursor(EMouseCursor::Default)
```

<a id="sym-1064887"></a>

## UE::Sequencer::FScrubberHotspot::Priority

Source/Editor/MovieSceneTools/Private/TrackEditors/TimeWarpTrackEditor.cpp, строка 152 · function

```
int32 UE::Sequencer::FScrubberHotspot::Priority() const
```

AST · строки 152–155

```
154 Возвращает 10000
```

<a id="sym-1064888"></a>

## UE::Sequencer::STimeWarpScrubber::SLATE_BEGIN_ARGS

Source/Editor/MovieSceneTools/Private/TrackEditors/TimeWarpTrackEditor.cpp, строка 160 · function

```
UE::Sequencer::STimeWarpScrubber::SLATE_BEGIN_ARGS(STimeWarpScrubber)
```

AST · строки 160–160

```
160 Пустое тело функции.
```

<a id="sym-1064889"></a>

## UE::Sequencer::STimeWarpScrubber::SLATE_END_ARGS

Source/Editor/MovieSceneTools/Private/TrackEditors/TimeWarpTrackEditor.cpp, строка 161 · prototype

```
UE::Sequencer::STimeWarpScrubber::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1064890"></a>

## UE::Sequencer::STimeWarpScrubber::Construct

Source/Editor/MovieSceneTools/Private/TrackEditors/TimeWarpTrackEditor.cpp, строка 166 · function

```
void UE::Sequencer::STimeWarpScrubber::Construct(const FArguments & InArgs,UMovieSceneTimeWarpSection * Section,TSharedPtr<FTimeToPixel> InTimeToPixel,TWeakPtr<STrackAreaView> InWeakTrackAreaView,TWeakPtr<ISequencer> InWeakSequencer)
```

AST · строки 166–174

```
168 Записывает в WeakSection значение Section
169 Записывает в TimeToPixel значение InTimeToPixel
170 Записывает в WeakSequencer значение InWeakSequencer
171 Записывает в WeakTrackAreaView значение InWeakTrackAreaView
173 Вызывает SetVisibility(MakeAttributeSP(this, &STimeWarpScrubber::GetVisibility))
```

<a id="sym-1064891"></a>

## UE::Sequencer::STimeWarpScrubber::OnPaint

Source/Editor/MovieSceneTools/Private/TrackEditors/TimeWarpTrackEditor.cpp, строка 176 · function

```
int32 UE::Sequencer::STimeWarpScrubber::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 176–208

```
178 Объявляет — using namespace UE::MovieScene;
180 Объявляет — UMovieSceneTimeWarpSection* TimeWarpSection = WeakSection.Get();
181 Объявляет — UMovieSceneTimeWarpTrack* TimeWarpTrack = TimeWarpSection ? TimeWarpSection->GetTypedOuter<UMovieSceneTimeWarpTrack>() : nullptr;
183 Объявляет — TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin();
185 Если (Sequencer && TimeWarpTrack && TimeWarpTrack->IsTimeWarpActive())
187   Объявляет — FLinearColor TimeWarpColor = FStyleColors::AccentOrange.GetSpecifiedColor();
188   Если (IsDirectlyHovered())
190     Объявляет — FLinearColor HSV = TimeWarpColor.LinearRGBToHSV();
191     Записывает в HSV.B значение .6f
192     Записывает в HSV.G значение .6f
193     Записывает в TimeWarpColor значение HSV.HSVToLinearRGB()
196   Объявляет — const FSlateBrush* Brush = FAppStyle::GetBrush("Sequencer.Timeline.ScrubHandle");
197   Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId++, AllottedGeometry.ToPaintGeometry(AllottedGeometry.Size - FVector2f(0.f, 1.f), FSlateLayoutTransform(FVector2f(0.f, 1.f))), Brush, ESlateDrawEffect::None, TimeWarpColor )
207 Возвращает LayerId
```

<a id="sym-1064892"></a>

## UE::Sequencer::STimeWarpScrubber::OnMouseEnter

Source/Editor/MovieSceneTools/Private/TrackEditors/TimeWarpTrackEditor.cpp, строка 210 · function

```
void UE::Sequencer::STimeWarpScrubber::OnMouseEnter(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 210–217

```
212 Объявляет — TSharedPtr<STrackAreaView> TrackAreaView = WeakTrackAreaView.Pin();
213 Если (TrackAreaView)
215   Вызывает TrackAreaView->GetViewModel()->SetHotspot(MakeShared<FScrubberHotspot>(WeakSequencer))
```

<a id="sym-1064893"></a>

## UE::Sequencer::STimeWarpScrubber::OnMouseLeave

Source/Editor/MovieSceneTools/Private/TrackEditors/TimeWarpTrackEditor.cpp, строка 219 · function

```
void UE::Sequencer::STimeWarpScrubber::OnMouseLeave(const FPointerEvent & MouseEvent)
```

AST · строки 219–226

```
221 Объявляет — TSharedPtr<STrackAreaView> TrackAreaView = WeakTrackAreaView.Pin();
222 Если (TrackAreaView)
224   Вызывает TrackAreaView->GetViewModel()->SetHotspot(nullptr)
```

<a id="sym-1064894"></a>

## UE::Sequencer::STimeWarpScrubber::OnMouseMove

Source/Editor/MovieSceneTools/Private/TrackEditors/TimeWarpTrackEditor.cpp, строка 228 · function

```
FReply UE::Sequencer::STimeWarpScrubber::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

Возвращает результат FReply::Handled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 228–232

```
231 Возвращает FReply::Handled()
```

<a id="sym-1064895"></a>

## UE::Sequencer::STimeWarpScrubber::ComputeDesiredSize

Source/Editor/MovieSceneTools/Private/TrackEditors/TimeWarpTrackEditor.cpp, строка 234 · function

```
FVector2D UE::Sequencer::STimeWarpScrubber::ComputeDesiredSize(float) const
```

Возвращает результат FVector2D с аргументами ScrubberWidthPx, 100.f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 234–237

```
236 Возвращает FVector2D(ScrubberWidthPx, 100.f)
```

<a id="sym-1064896"></a>

## UE::Sequencer::STimeWarpScrubber::GetVisibility

Source/Editor/MovieSceneTools/Private/TrackEditors/TimeWarpTrackEditor.cpp, строка 239 · function

```
EVisibility UE::Sequencer::STimeWarpScrubber::GetVisibility() const
```

AST · строки 239–249

```
241 Объявляет — TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin();
242 Объявляет — UMovieSceneTimeWarpSection* TimeWarpSection = WeakSection.Get();
243 Объявляет — UMovieSceneTimeWarpTrack* TimeWarpTrack = TimeWarpSection ? TimeWarpSection->GetTypedOuter<UMovieSceneTimeWarpTrack>() : nullptr;
245 Объявляет — const bool bIsVisible = (Sequencer && Sequencer->GetSequencerSettings()->GetTimeWarpDisplayMode() == ESequencerTimeWarpDisplay::Both) && TimeWarpTrack && TimeWarpTrack->IsTimeWarpActive();
248 Возвращает bIsVisible ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1064897"></a>

## UE::Sequencer::FTimeWarpSection::FTimeWarpSection

Source/Editor/MovieSceneTools/Private/TrackEditors/TimeWarpTrackEditor.cpp, строка 263 · function

```
UE::Sequencer::FTimeWarpSection::FTimeWarpSection(UMovieSceneSection & InSection,TSharedPtr<ISequencer> InSequencer)
```

AST · строки 263–267

```
264 Инициализирует — : FSequencerSection(InSection) , WeakSequencer(InSequencer)
266 Пустое тело функции.
```

<a id="sym-1064898"></a>

## UE::Sequencer::FTimeWarpSection::CreateViewWidgets

Source/Editor/MovieSceneTools/Private/TrackEditors/TimeWarpTrackEditor.cpp, строка 269 · function

```
void UE::Sequencer::FTimeWarpSection::CreateViewWidgets(const FCreateSectionViewWidgetParams & Params)
```

AST · строки 269–291

```
271 Если (UMovieSceneTimeWarpSection* TimeWarpSection = Cast<UMovieSceneTimeWarpSection>(GetSectionObject()))
273   Объявляет — auto ScrubPosition = [WeakSequencer = this->WeakSequencer, TimeToPixel = Params.SectionView->GetTimeToPixel()] { FMargin Margin; if (TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin()) { Margin.Left = TimeToPixel->SecondsToPixel(Sequencer->GetLocalTime().AsSeconds()) - STimeWarpScrubber::HalfScrubberWidthPx; } return Margin; };
284   Операция — Params.Overlay->AddSlot(FCreateSectionViewWidgetParams::ChannelViewOrder + 10) .HAlign(HAlign_Left) .Padding(MakeAttributeLambda(ScrubPosition)) [ SNew(STimeWarpScrubber, TimeWarpSection, Params.SectionView->GetTimeToPixel(), Params.TrackAreaView, WeakSequencer) ]
```

<a id="sym-1064899"></a>

## UE::Sequencer::FTimeWarpSection::CreateViewWidgets::__anon59511ea70102

Source/Editor/MovieSceneTools/Private/TrackEditors/TimeWarpTrackEditor.cpp, строка 274 · function

```
UE::Sequencer::FTimeWarpSection::CreateViewWidgets::__anon59511ea70102
```

Лямбда AST · строки 274–281

```
273 Захват лямбды — [WeakSequencer = this->WeakSequencer, TimeToPixel = Params.SectionView->GetTimeToPixel()]
275 Объявляет — FMargin Margin;
276 Если (TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin())
278   Записывает в Margin.Left значение TimeToPixel->SecondsToPixel(Sequencer->GetLocalTime().AsSeconds()) - STimeWarpScrubber::HalfScrubberWidthPx
280 Возвращает Margin
```

<a id="sym-1064900"></a>

## UE::Sequencer::UE_SEQUENCER_DEFINE_VIEW_MODEL_TYPE_ID

Source/Editor/MovieSceneTools/Private/TrackEditors/TimeWarpTrackEditor.cpp, строка 296 · function

```
FTimeWarpTrackModel UE::Sequencer::UE_SEQUENCER_DEFINE_VIEW_MODEL_TYPE_ID(FTimeWarpTrackExtension)
```

Границы Ctags · строки 296–303

```
301 Объявляет — UMovieSceneTimeWarpTrack* Track = Cast<UMovieSceneTimeWarpTrack>(GetTrack());
302 Возвращает Track && Track->IsTimeWarpActive()
```

<a id="sym-1064901"></a>

## UE::Sequencer::FTimeWarpTrackModel::OnConstruct

Source/Editor/MovieSceneTools/Private/TrackEditors/TimeWarpTrackEditor.cpp, строка 305 · function

```
void UE::Sequencer::FTimeWarpTrackModel::OnConstruct()
```

AST · строки 305–315

```
307 Вызывает FTrackModel::OnConstruct()
309 Объявляет — TViewModelPtr<FEditorSharedViewModelData> Shared = GetSharedData()->CastThisShared<FEditorSharedViewModelData>();
310 Если (Shared)
312   Объявляет — FTimeWarpTrackExtension& TrackExtension = Shared->AddDynamicExtension<FTimeWarpTrackExtension>();
313   Вызывает TrackExtension.WeakTimeWarpModels.Add(SharedThis(this))
```

<a id="sym-1064902"></a>

## UE::Sequencer::FTimeWarpTrackExtension::GetActiveTimeWarpTrack

Source/Editor/MovieSceneTools/Private/TrackEditors/TimeWarpTrackEditor.cpp, строка 317 · function

```
const FTimeWarpTrackModel * UE::Sequencer::FTimeWarpTrackExtension::GetActiveTimeWarpTrack() const
```

AST · строки 317–328

```
319 Перебор — for (TWeakViewModelPtr<FTimeWarpTrackModel> WeakTimeWarpTrack : WeakTimeWarpModels)
321   Объявляет — TViewModelPtr<FTimeWarpTrackModel> TimeWarpTrack = WeakTimeWarpTrack.Pin();
322   Если (TimeWarpTrack && TimeWarpTrack->IsActiveTimeWarp())
324     Возвращает TimeWarpTrack.Get()
327 Возвращает nullptr
```

<a id="sym-1064903"></a>

## FTimeWarpTrackEditor::CreateTrackModel

Source/Editor/MovieSceneTools/Private/TrackEditors/TimeWarpTrackEditor.cpp, строка 333 · function

```
TSharedPtr<UE::Sequencer::FTrackModel> FTimeWarpTrackEditor::CreateTrackModel(UMovieSceneTrack * Track)
```

AST · строки 333–342

```
335 Объявляет — using namespace UE::Sequencer;
337 Если (UMovieSceneTimeWarpTrack* TimeWarpTrack = Cast<UMovieSceneTimeWarpTrack>(Track))
339   Возвращает MakeShared<FTimeWarpTrackModel>(TimeWarpTrack)
341 Возвращает nullptr
```

<a id="sym-1064904"></a>

## FTimeWarpTrackEditor::ProcessKeyOperation

Source/Editor/MovieSceneTools/Private/TrackEditors/TimeWarpTrackEditor.cpp, строка 344 · function

```
void FTimeWarpTrackEditor::ProcessKeyOperation(FFrameNumber InKeyTime,const UE::Sequencer::FKeyOperation & Operation,ISequencer & InSequencer,TArray<UE::Sequencer::FAddKeyResult> * OutResults)
```

Передаёт управление Operation.ApplyDefault с аргументами InKeyTime, InSequencer, OutResults. Сам вызов записан как отдельная инструкция.

AST · строки 344–347

```
346 Вызывает Operation.ApplyDefault(InKeyTime, InSequencer, OutResults)
```

<a id="sym-1064905"></a>

## FTimeWarpTrackEditor::GetDisplayName

Source/Editor/MovieSceneTools/Private/TrackEditors/TimeWarpTrackEditor.cpp, строка 349 · function

```
FText FTimeWarpTrackEditor::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "TimeWarpTrackEditor_DisplayName", "Time Warp". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 349–352

```
351 Возвращает LOCTEXT("TimeWarpTrackEditor_DisplayName", "Time Warp")
```

<a id="sym-1064906"></a>

## FTimeWarpTrackEditor::BuildPinnedAddTrackMenu

Source/Editor/MovieSceneTools/Private/TrackEditors/TimeWarpTrackEditor.cpp, строка 354 · function

```
void FTimeWarpTrackEditor::BuildPinnedAddTrackMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 354–380

```
356 Объявляет — UMovieScene* FocusedMovieScene = GetFocusedMovieScene();
357 Если (FocusedMovieScene == nullptr)
359   Завершает вызов без значения
362 Если (FocusedMovieScene->IsReadOnly() || FocusedMovieScene->FindTrack<UMovieSceneTimeWarpTrack>() != nullptr)
364   Завершает вызов без значения
368 Объявляет — auto HandleAddTimeWarp = [this](TSubclassOf<UMovieSceneTimeWarpGetter> InClass) { this->HandleAddTimeWarpTrack(InClass); };
373 Вызывает MenuBuilder.AddSubMenu( LOCTEXT("AddTimeWarpTrack", "Time Warp"), LOCTEXT("AddTimeWarpTrackTooltip", "Adds a new track that manipulates the time of the current sequence."), FNewMenuDelegate::CreateStatic(FSequencerUtilities::PopulateTimeWarpSubMenu, TFunction<void(TSubclassOf<UMovieSceneTimeWarpGetter>)>(HandleAddTimeWarp)), false, FSlateIcon(FAppStyle::GetAppStyleSetName(), "Sequencer.Tracks.TimeWarp") )
```

<a id="sym-1064907"></a>

## FTimeWarpTrackEditor::BuildPinnedAddTrackMenu::__anon59511ea70202

Source/Editor/MovieSceneTools/Private/TrackEditors/TimeWarpTrackEditor.cpp, строка 369 · function

```
FTimeWarpTrackEditor::BuildPinnedAddTrackMenu::__anon59511ea70202(TSubclassOf<UMovieSceneTimeWarpGetter> InClass)
```

Лямбда AST · строки 369–371

```
368 Захват лямбды — [this]
370 Вызывает this->HandleAddTimeWarpTrack(InClass)
```

<a id="sym-1064908"></a>

## FTimeWarpTrackEditor::MakeSectionInterface

Source/Editor/MovieSceneTools/Private/TrackEditors/TimeWarpTrackEditor.cpp, строка 382 · function

```
TSharedRef<ISequencerSection> FTimeWarpTrackEditor::MakeSectionInterface(UMovieSceneSection & SectionObject,UMovieSceneTrack & Track,FGuid ObjectBinding)
```

AST · строки 382–385

```
384 Возвращает MakeShared<UE::Sequencer::FTimeWarpSection>(SectionObject, GetSequencer())
```

<a id="sym-1064909"></a>

## FTimeWarpTrackEditor::SupportsSequence

Source/Editor/MovieSceneTools/Private/TrackEditors/TimeWarpTrackEditor.cpp, строка 387 · function

```
bool FTimeWarpTrackEditor::SupportsSequence(UMovieSceneSequence * InSequence) const
```

AST · строки 387–391

```
389 Объявляет — ETrackSupport TrackSupported = InSequence ? InSequence->IsTrackSupported(UMovieSceneTimeWarpTrack::StaticClass()) : ETrackSupport::NotSupported;
390 Возвращает TrackSupported == ETrackSupport::Supported
```

<a id="sym-1064910"></a>

## FTimeWarpTrackEditor::HandleAddTimeWarpTrack

Source/Editor/MovieSceneTools/Private/TrackEditors/TimeWarpTrackEditor.cpp, строка 393 · function

```
void FTimeWarpTrackEditor::HandleAddTimeWarpTrack(TSubclassOf<UMovieSceneTimeWarpGetter> ClassType)
```

AST · строки 393–431

```
395 Объявляет — UMovieScene* FocusedMovieScene = GetFocusedMovieScene();
396 Если (FocusedMovieScene == nullptr)
398   Завершает вызов без значения
401 Если (FocusedMovieScene->IsReadOnly() || FocusedMovieScene->FindTrack<UMovieSceneTimeWarpTrack>() != nullptr)
403   Завершает вызов без значения
406 Объявляет — TSharedPtr<ISequencer> SequencerPtr = GetSequencer();
407 Если (!SequencerPtr)
409   Завершает вызов без значения
412 Объявляет — const FScopedTransaction Transaction(LOCTEXT("AddTimeWarpTrack_Transaction", "Add Time Warp Track"));
414 Вызывает FocusedMovieScene->Modify()
416 Объявляет — UMovieSceneTimeWarpTrack* NewTrack = NewObject<UMovieSceneTimeWarpTrack>(FocusedMovieScene, NAME_None, RF_Transactional);
417 Объявляет — UMovieSceneSection* NewSection = NewTrack->CreateNewSection();
418 Объявляет — FMovieSceneTimeWarpVariant* TimeWarp = NewSection->GetTimeWarp();
420 Вызывает check(TimeWarp)
422 Объявляет — UObject* GetterOuter = FocusedMovieScene->GetTypedOuter<UMovieSceneSequence>();
423 Объявляет — UMovieSceneTimeWarpGetter* NewGetter = NewObject<UMovieSceneTimeWarpGetter>(GetterOuter ? GetterOuter : NewSection, ClassType.Get(), NAME_None, RF_Transactional);
424 Вызывает NewGetter->InitializeDefaults(NewSection)
425 Вызывает TimeWarp->Set(NewGetter)
427 Вызывает NewTrack->AddSection(*NewSection)
429 Вызывает FocusedMovieScene->AddGivenTrack(NewTrack)
430 Вызывает SequencerPtr->OnAddTrack(NewTrack, FGuid())
```

<a id="sym-1064911"></a>

## GetActorAndSceneComponentFromObject

Source/Editor/MovieSceneTools/Private/TrackEditors/TransformTrackEditor.cpp, строка 61 · function

```
void GetActorAndSceneComponentFromObject(UObject * Object,AActor * & OutActor,USceneComponent * & OutSceneComponent)
```

AST · строки 61–77

```
63 Записывает в OutActor значение Cast<AActor>( Object )
64 Если ( OutActor != nullptr && OutActor->GetRootComponent() )
66   Записывает в OutSceneComponent значение OutActor->GetRootComponent()
68 Иначе
71   Записывает в OutSceneComponent значение Cast<USceneComponent>( Object )
72   Если ( OutSceneComponent != nullptr )
74     Записывает в OutActor значение Cast<AActor>( OutSceneComponent->GetOuter() )
```

<a id="sym-1064912"></a>

## F3DTransformTrackEditor::F3DTransformTrackEditor

Source/Editor/MovieSceneTools/Private/TrackEditors/TransformTrackEditor.cpp, строка 82 · function

```
F3DTransformTrackEditor::F3DTransformTrackEditor(TSharedRef<ISequencer> InSequencer)
```

AST · строки 82–121

```
83 Инициализирует — : FKeyframeTrackEditor<UMovieScene3DTransformTrack>( InSequencer )
86 Вызывает FCoreUObjectDelegates::OnPreObjectPropertyChanged.AddRaw(this, &F3DTransformTrackEditor::OnPrePropertyChanged)
87 Вызывает FCoreUObjectDelegates::OnObjectPropertyChanged.AddRaw(this, &F3DTransformTrackEditor::OnPostPropertyChanged)
88 Если (GEditor != nullptr)
90   Вызывает GEditor->RegisterForUndo(this)
93 Если (TSharedPtr<ISequencer> SequencerPtr = FMovieSceneTrackEditor::GetSequencer())
95   Объявляет — const FProperty* LocationProperty = FindFProperty<FProperty>(USceneComponent::StaticClass(), USceneComponent::GetRelativeLocationPropertyName());
96   Объявляет — const FProperty* RotationProperty = FindFProperty<FProperty>(USceneComponent::StaticClass(), USceneComponent::GetRelativeRotationPropertyName());
97   Объявляет — const FProperty* Scale3DProperty = FindFProperty<FProperty>(USceneComponent::StaticClass(), USceneComponent::GetRelativeScale3DPropertyName());
99   Объявляет — ISequencerObjectChangeListener& ObjectChangeListener = SequencerPtr->GetObjectChangeListener();
100   Объявляет — ISequencerPropertyKeyedStatusHandler& PropertyKeyedStatusHandler = SequencerPtr->GetPropertyKeyedStatusHandler();
102   Объявляет — auto AddTransformProperty = [this, &ObjectChangeListener, &PropertyKeyedStatusHandler](const FProperty* Property, EMovieSceneTransformChannel TransformChannel) { if (Property) { TransformProperties.Add({ Property, TransformChannel }); ObjectChangeListener.GetOnAnimatablePropertyChanged(Property) .AddRaw(this, &F3DTransformTrackEditor::OnTransformPropertyChanged, TransformChannel); PropertyKeyedStatusHandler.GetExternalHandler(Property) .BindRaw(this, &F3DTransformTrackEditor::GetPropertyKeyedStatus, TransformChannel); } };
115   Вызывает AddTransformProperty(LocationProperty, EMovieSceneTransformChannel::Translation)
116   Вызывает AddTransformProperty(RotationProperty, EMovieSceneTransformChannel::Rotation)
117   Вызывает AddTransformProperty(Scale3DProperty, EMovieSceneTransformChannel::Scale)
119 Записывает в F3DTransformTrackEditor::CurrentEditor значение this
```

<a id="sym-1064913"></a>

## F3DTransformTrackEditor::F3DTransformTrackEditor::__anon6241ddfa0102

Source/Editor/MovieSceneTools/Private/TrackEditors/TransformTrackEditor.cpp, строка 103 · function

```
F3DTransformTrackEditor::F3DTransformTrackEditor::__anon6241ddfa0102(const FProperty* Property, EMovieSceneTransformChannel TransformChannel)
```

Лямбда AST · строки 103–113

```
102 Захват лямбды — [this, &ObjectChangeListener, &PropertyKeyedStatusHandler]
104 Если (Property)
106   Вызывает TransformProperties.Add({ Property, TransformChannel })
107   Вызывает ObjectChangeListener.GetOnAnimatablePropertyChanged(Property) .AddRaw(this, &F3DTransformTrackEditor::OnTransformPropertyChanged, TransformChannel)
110   Вызывает PropertyKeyedStatusHandler.GetExternalHandler(Property) .BindRaw(this, &F3DTransformTrackEditor::GetPropertyKeyedStatus, TransformChannel)
```

<a id="sym-1064914"></a>

## F3DTransformTrackEditor::~F3DTransformTrackEditor

Source/Editor/MovieSceneTools/Private/TrackEditors/TransformTrackEditor.cpp, строка 123 · function

```
F3DTransformTrackEditor::~F3DTransformTrackEditor()
```

AST · строки 123–142

```
125 Записывает в F3DTransformTrackEditor::CurrentEditor значение nullptr
127 Если (GEditor != nullptr)
129   Вызывает GEditor->UnregisterForUndo(this)
132 Если (TSharedPtr<ISequencer> SequencerPtr = FMovieSceneTrackEditor::GetSequencer())
134   Объявляет — ISequencerObjectChangeListener& ObjectChangeListener = SequencerPtr->GetObjectChangeListener();
135   Объявляет — ISequencerPropertyKeyedStatusHandler& PropertyKeyedStatusHandler = SequencerPtr->GetPropertyKeyedStatusHandler();
136   Перебор — for (const FTransformPropertyInfo& TransformProperty : TransformProperties)
138     Вызывает ObjectChangeListener.GetOnAnimatablePropertyChanged(TransformProperty.Property).RemoveAll(this)
139     Вызывает PropertyKeyedStatusHandler.GetExternalHandler(TransformProperty.Property).Unbind()
```

<a id="sym-1064915"></a>

## F3DTransformTrackEditor::OnRelease

Source/Editor/MovieSceneTools/Private/TrackEditors/TransformTrackEditor.cpp, строка 146 · function

```
void F3DTransformTrackEditor::OnRelease()
```

AST · строки 146–167

```
148 Вызывает ClearOutConstraintDelegates()
149 Вызывает FCoreUObjectDelegates::OnPreObjectPropertyChanged.RemoveAll(this)
150 Вызывает FCoreUObjectDelegates::OnObjectPropertyChanged.RemoveAll(this)
152 Если (OnSceneComponentConstrainedHandle.IsValid())
154   Вызывает FConstraintsManagerController::OnSceneComponentConstrained().Remove(OnSceneComponentConstrainedHandle)
155   Вызывает OnSceneComponentConstrainedHandle.Reset()
158 Перебор — for(FLevelEditorViewportClient* LevelVC : GEditor->GetLevelViewportClients())
160   Если (LevelVC && LevelVC->IsPerspective() && LevelVC->GetViewMode() != VMI_Unknown)
162     Записывает в LevelVC->ViewFOV значение LevelVC->FOVAngle
165 Записывает в F3DTransformTrackEditor::CurrentEditor значение nullptr
```

<a id="sym-1064916"></a>

## F3DTransformTrackEditor::CreateTrackEditor

Source/Editor/MovieSceneTools/Private/TrackEditors/TransformTrackEditor.cpp, строка 169 · function

```
TSharedRef<ISequencerTrackEditor> F3DTransformTrackEditor::CreateTrackEditor(TSharedRef<ISequencer> InSequencer)
```

AST · строки 169–172

```
171 Возвращает MakeShareable( new F3DTransformTrackEditor( InSequencer ) )
```

<a id="sym-1064917"></a>

## F3DTransformTrackEditor::SupportsType

Source/Editor/MovieSceneTools/Private/TrackEditors/TransformTrackEditor.cpp, строка 175 · function

```
bool F3DTransformTrackEditor::SupportsType(TSubclassOf<UMovieSceneTrack> Type) const
```

AST · строки 175–179

```
178 Возвращает Type == UMovieScene3DTransformTrack::StaticClass()
```

<a id="sym-1064918"></a>

## F3DTransformTrackEditor::BuildTrackContextMenu

Source/Editor/MovieSceneTools/Private/TrackEditors/TransformTrackEditor.cpp, строка 182 · function

```
void F3DTransformTrackEditor::BuildTrackContextMenu(FMenuBuilder & MenuBuilder,UMovieSceneTrack * Track)
```

AST · строки 182–195

```
184 Объявляет — UMovieScene3DTransformTrack* TransformTrack = Cast<UMovieScene3DTransformTrack>( Track );
186 Вызывает MenuBuilder.AddSubMenu( NSLOCTEXT( "Sequencer", "ImportTransforms", "Import From Animation Root" ), NSLOCTEXT( "Sequencer", "ImportTransformsTooltip", "Import transform keys from an animation sequence's root motion." ), FNewMenuDelegate::CreateSP(this, &F3DTransformTrackEditor::BuildAssetPickerSubMenu, TransformTrack) )
192 Вызывает MenuBuilder.AddMenuSeparator()
194 Вызывает FKeyframeTrackEditor::BuildTrackContextMenu(MenuBuilder, Track)
```

<a id="sym-1064919"></a>

## F3DTransformTrackEditor::BuildAssetPickerSubMenu

Source/Editor/MovieSceneTools/Private/TrackEditors/TransformTrackEditor.cpp, строка 197 · function

```
void F3DTransformTrackEditor::BuildAssetPickerSubMenu(FMenuBuilder & InMenuBuilder,UMovieScene3DTransformTrack * InTransformTrack)
```

AST · строки 197–245

```
199 Объявляет — const TSharedPtr<ISequencer> SequencerPtr = GetSequencer();
200 Если (!SequencerPtr.IsValid())
202   Завершает вызов без значения
205 Объявляет — TWeakObjectPtr<UMovieScene3DTransformTrack> TransformTrackWeak = InTransformTrack;
207 Объявляет — UMovieSceneSequence* Sequence = SequencerPtr->GetFocusedMovieSceneSequence();
209 Объявляет — FAssetPickerConfig AssetPickerConfig;
210 Записывает в AssetPickerConfig.bAddFilterUI значение true
211 Записывает в AssetPickerConfig.SelectionMode значение ESelectionMode::Single
212 Вызывает AssetPickerConfig.Filter.ClassPaths.Add(UAnimSequence::StaticClass()->GetClassPathName())
213 Записывает в AssetPickerConfig.OnAssetSelected значение FOnAssetSelected::CreateLambda( [this, TransformTrackWeak](const FAssetData& InAssetData) { if (const TSharedPtr<ISequencer> SequencerPtr = GetSequencer()) { MovieSceneToolHelpers::ImportAnimSequenceTransforms(SequencerPtr.ToSharedRef(), InAssetData, TransformTrackWeak.Get()); } })
221 Записывает в AssetPickerConfig.OnAssetEnterPressed значение FOnAssetEnterPressed::CreateLambda( [this, TransformTrackWeak](const TArray<FAssetData>& InSelectedAssets) { if (const TSharedPtr<ISequencer> SequencerPtr = GetSequencer()) { MovieSceneToolHelpers::ImportAnimSequenceTransformsEnterPressed(SequencerPtr.ToSharedRef(), InSelectedAssets, TransformTrackWeak.Get()); } })
229 Записывает в AssetPickerConfig.SaveSettingsName значение TEXT("SequencerAssetPicker")
230 Вызывает AssetPickerConfig.AdditionalReferencingAssets.Add(FAssetData(Sequence))
232 Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::LoadModuleChecked<FContentBrowserModule>(TEXT("ContentBrowser"));
234 Объявляет — const float WidthOverride = SequencerPtr.IsValid() ? SequencerPtr->GetSequencerSettings()->GetAssetBrowserWidth() : 500.f;
235 Объявляет — const float HeightOverride = SequencerPtr.IsValid() ? SequencerPtr->GetSequencerSettings()->GetAssetBrowserHeight() : 400.f;
237 Вызывает InMenuBuilder.AddWidget( SNew(SBox) .WidthOverride(WidthOverride) .HeightOverride(HeightOverride) [ ContentBrowserModule.Get().CreateAssetPicker(AssetPickerConfig) ], FText(), true, false)
```

<a id="sym-1064920"></a>

## F3DTransformTrackEditor::BuildAssetPickerSubMenu::__anon6241ddfa0202

Source/Editor/MovieSceneTools/Private/TrackEditors/TransformTrackEditor.cpp, строка 215 · function

```
F3DTransformTrackEditor::BuildAssetPickerSubMenu::__anon6241ddfa0202(const FAssetData& InAssetData)
```

Лямбда AST · строки 215–220

```
214 Захват лямбды — [this, TransformTrackWeak]
216 Если (const TSharedPtr<ISequencer> SequencerPtr = GetSequencer())
218   Вызывает MovieSceneToolHelpers::ImportAnimSequenceTransforms(SequencerPtr.ToSharedRef(), InAssetData, TransformTrackWeak.Get())
```

<a id="sym-1064921"></a>

## F3DTransformTrackEditor::BuildAssetPickerSubMenu::__anon6241ddfa0302

Source/Editor/MovieSceneTools/Private/TrackEditors/TransformTrackEditor.cpp, строка 223 · function

```
F3DTransformTrackEditor::BuildAssetPickerSubMenu::__anon6241ddfa0302(const TArray<FAssetData>& InSelectedAssets)
```

Лямбда AST · строки 223–228

```
222 Захват лямбды — [this, TransformTrackWeak]
224 Если (const TSharedPtr<ISequencer> SequencerPtr = GetSequencer())
226   Вызывает MovieSceneToolHelpers::ImportAnimSequenceTransformsEnterPressed(SequencerPtr.ToSharedRef(), InSelectedAssets, TransformTrackWeak.Get())
```

<a id="sym-1064922"></a>

## F3DTransformTrackEditor::MakeSectionInterface

Source/Editor/MovieSceneTools/Private/TrackEditors/TransformTrackEditor.cpp, строка 248 · function

```
TSharedRef<ISequencerSection> F3DTransformTrackEditor::MakeSectionInterface(UMovieSceneSection & SectionObject,UMovieSceneTrack & Track,FGuid ObjectBinding)
```

AST · строки 248–266

```
250 Вызывает check(SupportsType(SectionObject.GetOuter()->GetClass()))
251 Объявляет — UMovieScene3DTransformSection* Section = Cast<UMovieScene3DTransformSection>(&SectionObject);
252 Если (Section)
254   Если (!Section->ConstraintChannelAdded().IsBoundToObject(this))
256     Вызывает Section->ConstraintChannelAdded().AddRaw(this, &F3DTransformTrackEditor::HandleOnConstraintAdded)
260 Объявляет — TArray<FConstraintAndActiveChannel>& Channels = Section->GetConstraintsChannels();
261 Перебор — for (FConstraintAndActiveChannel& Channel : Channels)
263   Вызывает HandleOnConstraintAdded(Section, &Channel.ActiveChannel)
265 Возвращает MakeShared<FTransformSection>(SectionObject, GetSequencer())
```

<a id="sym-1064923"></a>

## F3DTransformTrackEditor::HasTransformTrack

Source/Editor/MovieSceneTools/Private/TrackEditors/TransformTrackEditor.cpp, строка 268 · function

```
bool F3DTransformTrackEditor::HasTransformTrack(UObject & InObject) const
```

AST · строки 268–280

```
270 Объявляет — FGuid Binding = GetSequencer()->FindObjectId(InObject, GetSequencer()->GetFocusedTemplateID());
271 Если (Binding.IsValid())
273   Если (GetSequencer()->GetFocusedMovieSceneSequence()->GetMovieScene()->FindTrack<UMovieScene3DTransformTrack>(Binding, TransformPropertyName))
275     Возвращает true
279 Возвращает false
```

<a id="sym-1064924"></a>

## F3DTransformTrackEditor::OnPreTransformChanged

Source/Editor/MovieSceneTools/Private/TrackEditors/TransformTrackEditor.cpp, строка 283 · function

```
void F3DTransformTrackEditor::OnPreTransformChanged(UObject & InObject)
```

AST · строки 283–348

```
285 Если (!GetSequencer()->IsAllowedToChange())
287   Завершает вызов без значения
290 Объявляет — AActor* Actor = Cast<AActor>(&InObject);
292 Если (Actor && !Actor->IsEditorOnly())
294   Объявляет — AActor* ActorThatChanged = nullptr;
295   Объявляет — USceneComponent* SceneComponentThatChanged = nullptr;
296   Вызывает GetActorAndSceneComponentFromObject(&InObject, ActorThatChanged, SceneComponentThatChanged)
298   Если ( SceneComponentThatChanged )
302     Объявляет — FTransformData Transform( SceneComponentThatChanged );
307     Объявляет — const FTransform Relative(Transform.Rotation, Transform.Translation, Transform.Scale);
308     Объявляет — FTransform ConstraintRelative(Relative);
309     Вызывает UE::TransformConstraintUtil::UpdateTransformBasedOnConstraint(ConstraintRelative, SceneComponentThatChanged)
310     Если (!ConstraintRelative.Equals(Relative, UE_SMALL_NUMBER))
312       Записывает в Transform.Translation значение ConstraintRelative.GetTranslation()
313       Записывает в Transform.Rotation значение ConstraintRelative.Rotator()
314       Записывает в Transform.Scale значение ConstraintRelative.GetScale3D()
318     Вызывает ObjectToExistingTransform.Add(&InObject, Transform)
320     Объявляет — bool bObjectHasTransformTrack = HasTransformTrack(InObject);
321     Объявляет — bool bComponentHasTransformTrack = HasTransformTrack(*SceneComponentThatChanged);
325     Если (!bObjectHasTransformTrack && !bComponentHasTransformTrack)
327       Объявляет — TOptional<FTransformData> LastTransform;
329       Объявляет — UObject* ObjectToKey = nullptr;
330       Если (bComponentHasTransformTrack)
332         Записывает в ObjectToKey значение SceneComponentThatChanged
335       Иначе
335         Если (ActorThatChanged && ActorThatChanged->GetRootComponent() == &InObject)
337           Записывает в ObjectToKey значение ActorThatChanged
339         Иначе
341           Записывает в ObjectToKey значение &InObject
344       Вызывает AddTransformKeys(ObjectToKey, LastTransform, Transform, EMovieSceneTransformChannel::All, ESequencerKeyMode::AutoKey)
```

<a id="sym-1064925"></a>

## F3DTransformTrackEditor::OnTransformChanged

Source/Editor/MovieSceneTools/Private/TrackEditors/TransformTrackEditor.cpp, строка 351 · function

```
void F3DTransformTrackEditor::OnTransformChanged(UObject & InObject)
```

AST · строки 351–398

```
353 Если (!GetSequencer()->IsAllowedToChange())
355   Завершает вызов без значения
358 Объявляет — AActor* Actor = nullptr;
359 Объявляет — USceneComponent* SceneComponentThatChanged = nullptr;
360 Вызывает GetActorAndSceneComponentFromObject(&InObject, Actor, SceneComponentThatChanged)
363 Если ( SceneComponentThatChanged != nullptr && (Actor && !Actor->IsEditorOnly()))
366   Объявляет — TOptional<FTransformData> ExistingTransform;
367   Если (const FTransformData* Found = ObjectToExistingTransform.Find( &InObject ))
369     Записывает в ExistingTransform значение *Found
374   Вызывает ObjectToExistingTransform.Remove( &InObject )
377   Объявляет — FTransformData NewTransformData( SceneComponentThatChanged );
379   Объявляет — bool bComponentHasTransformTrack = HasTransformTrack(*SceneComponentThatChanged);
381   Объявляет — UObject* ObjectToKey = nullptr;
382   Если (bComponentHasTransformTrack)
384     Записывает в ObjectToKey значение SceneComponentThatChanged
387   Иначе
387     Если (Actor && Actor->GetRootComponent() == &InObject)
389       Записывает в ObjectToKey значение Actor
391     Иначе
393       Записывает в ObjectToKey значение &InObject
396   Вызывает AddTransformKeys(ObjectToKey, ExistingTransform, NewTransformData, EMovieSceneTransformChannel::All, ESequencerKeyMode::AutoKey)
```

<a id="sym-1064926"></a>

## F3DTransformTrackEditor::OnPrePropertyChanged

Source/Editor/MovieSceneTools/Private/TrackEditors/TransformTrackEditor.cpp, строка 400 · function

```
void F3DTransformTrackEditor::OnPrePropertyChanged(UObject * InObject,const FEditPropertyChain & InPropertyChain)
```

AST · строки 400–414

```
402 Объявляет — FProperty* PropertyAboutToChange = InPropertyChain.GetActiveMemberNode() ? InPropertyChain.GetActiveMemberNode()->GetValue() : nullptr;
403 Объявляет — const FName MemberPropertyName = PropertyAboutToChange != nullptr ? PropertyAboutToChange->GetFName() : NAME_None;
404 Объявляет — const bool bTransformationToChange = (MemberPropertyName == USceneComponent::GetRelativeLocationPropertyName() || MemberPropertyName == USceneComponent::GetRelativeRotationPropertyName() || MemberPropertyName == USceneComponent::GetRelativeScale3DPropertyName());
409 Если (InObject && bTransformationToChange)
411   Объявляет — UE::MovieScene::FScopedSignedObjectModifyDefer ForceFlush(true);
412   Вызывает OnPreTransformChanged(*InObject)
```

<a id="sym-1064927"></a>

## F3DTransformTrackEditor::OnPostPropertyChanged

Source/Editor/MovieSceneTools/Private/TrackEditors/TransformTrackEditor.cpp, строка 416 · function

```
void F3DTransformTrackEditor::OnPostPropertyChanged(UObject * InObject,FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 416–429

```
418 Объявляет — const FName MemberPropertyName = InPropertyChangedEvent.MemberProperty != nullptr ? InPropertyChangedEvent.MemberProperty->GetFName() : NAME_None;
419 Объявляет — const bool bTransformationChanged = (MemberPropertyName == USceneComponent::GetRelativeLocationPropertyName() || MemberPropertyName == USceneComponent::GetRelativeRotationPropertyName() || MemberPropertyName == USceneComponent::GetRelativeScale3DPropertyName());
424 Если (InObject && bTransformationChanged)
426   Объявляет — UE::MovieScene::FScopedSignedObjectModifyDefer ForceFlush(true);
427   Вызывает OnTransformChanged(*InObject)
```

<a id="sym-1064928"></a>

## F3DTransformTrackEditor::OnPreSaveWorld

Source/Editor/MovieSceneTools/Private/TrackEditors/TransformTrackEditor.cpp, строка 431 · function

```
void F3DTransformTrackEditor::OnPreSaveWorld(UWorld * World)
```

AST · строки 431–477

```
433 Вызывает LockedCameraBindings.Reset()
435 Объявляет — TSharedPtr<ISequencer> SequencerPtr = GetSequencer();
438 Объявляет — TArray<FGuid> CameraBindingIDs;
439 Вызывает SequencerPtr->GetCameraObjectBindings(CameraBindingIDs)
442 Объявляет — TArray<AActor*> CameraBindingActors;
443 Перебор — for (const FGuid& CameraBindingID : CameraBindingIDs)
445   Объявляет — AActor* BoundActor = nullptr;
446   Перебор — for (auto Object : SequencerPtr->FindObjectsInCurrentSequence(CameraBindingID))
448     Объявляет — AActor* Actor = Cast<AActor>(Object.Get());
449     Если (Actor != nullptr)
451       Записывает в BoundActor значение Actor
452       Выходит из ближайшего цикла или switch — break;
455   Вызывает CameraBindingActors.Add(BoundActor)
460 Перебор — for (FLevelEditorViewportClient* LevelVC : GEditor->GetLevelViewportClients())
462   Если (LevelVC && LevelVC->GetViewMode() != VMI_Unknown && LevelVC->AllowsCinematicControl())
464     Объявляет — AActor* ActorLock = LevelVC->GetActiveActorLock().Get();
465     Если (!ActorLock)
467       Переходит к следующей итерации — continue;
470     Объявляет — int32 Index = CameraBindingActors.Find(ActorLock);
471     Если (Index != INDEX_NONE)
473       Вызывает LockedCameraBindings.Add(LevelVC, CameraBindingIDs[Index])
```

<a id="sym-1064929"></a>

## F3DTransformTrackEditor::OnPostSaveWorld

Source/Editor/MovieSceneTools/Private/TrackEditors/TransformTrackEditor.cpp, строка 479 · function

```
void F3DTransformTrackEditor::OnPostSaveWorld(UWorld * World)
```

AST · строки 479–487

```
481 Перебор — for (const TPair<FLevelEditorViewportClient*, FGuid> Pair : LockedCameraBindings)
483   Вызывает LockCameraBinding(true, Pair.Value, Pair.Key, false)
486 Вызывает LockedCameraBindings.Reset()
```

<a id="sym-1064930"></a>

## F3DTransformTrackEditor::CanAddTransformKeysForSelectedObjects

Source/Editor/MovieSceneTools/Private/TrackEditors/TransformTrackEditor.cpp, строка 489 · function

```
bool F3DTransformTrackEditor::CanAddTransformKeysForSelectedObjects() const
```

AST · строки 489–516

```
493 Перебор — for (FLevelEditorViewportClient* LevelVC : GEditor->GetLevelViewportClients())
495   Если (LevelVC && LevelVC->IsMovingCamera())
497     Возвращает false
500 Объявляет — TArray<UObject*> SelectedObjects;
501 Цикл — for (FSelectedEditableComponentIterator It(GEditor->GetSelectedEditableComponentIterator()); It; ++It)
503   Объявляет — USceneComponent* SceneComponent = Cast<USceneComponent>(*It);
504   Если (SceneComponent)
506     Возвращает true
510 Если (SelectedObjects.Num() == 0)
512   Объявляет — USelection* CurrentSelection = GEditor->GetSelectedActors();
513   Вызывает CurrentSelection->GetSelectedObjects(AActor::StaticClass(), SelectedObjects)
515 Возвращает SelectedObjects.Num() > 0
```

<a id="sym-1064931"></a>

## F3DTransformTrackEditor::OnAddTransformKeysForSelectedObjects

Source/Editor/MovieSceneTools/Private/TrackEditors/TransformTrackEditor.cpp, строка 518 · function

```
void F3DTransformTrackEditor::OnAddTransformKeysForSelectedObjects(EMovieSceneTransformChannel Channel)
```

AST · строки 518–550

```
522 Перебор — for(FLevelEditorViewportClient* LevelVC : GEditor->GetLevelViewportClients())
524   Если (LevelVC && LevelVC->IsMovingCamera())
526     Завершает вызов без значения
530 Объявляет — TArray<UObject*> SelectedObjects;
531 Цикл — for (FSelectedEditableComponentIterator It(GEditor->GetSelectedEditableComponentIterator()); It; ++It)
533   Объявляет — USceneComponent* SceneComponent = Cast<USceneComponent>(*It);
534   Если (SceneComponent)
536     Вызывает SelectedObjects.Add(SceneComponent)
540 Если (SelectedObjects.Num() == 0)
542   Объявляет — USelection* CurrentSelection = GEditor->GetSelectedActors();
543   Вызывает CurrentSelection->GetSelectedObjects( AActor::StaticClass(), SelectedObjects )
546 Цикл — for (TArray<UObject*>::TIterator It(SelectedObjects); It; ++It)
548   Вызывает AddTransformKeysForObject(*It, Channel, ESequencerKeyMode::ManualKeyForced)
```

<a id="sym-1064932"></a>

## F3DTransformTrackEditor::OnDeleteTransformKeysForSelectedObjects

Source/Editor/MovieSceneTools/Private/TrackEditors/TransformTrackEditor.cpp, строка 552 · function

```
void F3DTransformTrackEditor::OnDeleteTransformKeysForSelectedObjects(EMovieSceneTransformChannel Channel)
```

AST · строки 552–672

```
556 Перебор — for (FLevelEditorViewportClient* LevelVC : GEditor->GetLevelViewportClients())
558   Если (LevelVC && LevelVC->IsMovingCamera())
560     Завершает вызов без значения
564 Объявляет — TSharedPtr<ISequencer> SequencerPtr = GetSequencer();
565 Если (!SequencerPtr.IsValid())
567   Завершает вызов без значения
570 Объявляет — FFrameNumber CurrentFrame = SequencerPtr->GetLocalTime().Time.FrameNumber;
571 Объявляет — UMovieScene* MovieScene = GetFocusedMovieScene();
572 Если (!MovieScene)
574   Завершает вызов без значения
577 Объявляет — TArray<UObject*> SelectedObjects;
578 Цикл — for (FSelectedEditableComponentIterator It(GEditor->GetSelectedEditableComponentIterator()); It; ++It)
580   Объявляет — USceneComponent* SceneComponent = Cast<USceneComponent>(*It);
581   Если (SceneComponent)
583     Вызывает SelectedObjects.Add(SceneComponent)
586 Если (SelectedObjects.Num() == 0)
588   Объявляет — USelection* CurrentSelection = GEditor->GetSelectedActors();
589   Вызывает CurrentSelection->GetSelectedObjects(AActor::StaticClass(), SelectedObjects)
593 Объявляет — const TTuple<EMovieSceneTransformChannel, int32> ChannelMap[] = { MakeTuple(EMovieSceneTransformChannel::TranslationX, 0), MakeTuple(EMovieSceneTransformChannel::TranslationY, 1), MakeTuple(EMovieSceneTransformChannel::TranslationZ, 2), MakeTuple(EMovieSceneTransformChannel::RotationX, 3), MakeTuple(EMovieSceneTransformChannel::RotationY, 4), MakeTuple(EMovieSceneTransformChannel::RotationZ, 5), MakeTuple(EMovieSceneTransformChannel::ScaleX, 6), MakeTuple(EMovieSceneTransformChannel::ScaleY, 7), MakeTuple(EMovieSceneTransformChannel::ScaleZ, 8), };
606 Объявляет — TRange<FFrameNumber> FrameRange( TRangeBound<FFrameNumber>::Inclusive(CurrentFrame), TRangeBound<FFrameNumber>::Inclusive(CurrentFrame));
610 Перебор — for (UObject* SelectedObject : SelectedObjects)
612   Объявляет — FGuid ObjectGuid = SequencerPtr->GetHandleToObject(SelectedObject, false);
613   Если (!ObjectGuid.IsValid())
615     Если (USceneComponent* SceneComp = Cast<USceneComponent>(SelectedObject))
617       Записывает в ObjectGuid значение SequencerPtr->GetHandleToObject(SceneComp->GetOwner(), false)
620   Если (!ObjectGuid.IsValid())
622     Переходит к следующей итерации — continue;
625   Объявляет — UMovieScene3DTransformTrack* TransformTrack = MovieScene->FindTrack<UMovieScene3DTransformTrack>(ObjectGuid, TransformPropertyName);
626   Если (!TransformTrack)
628     Переходит к следующей итерации — continue;
631   Перебор — for (UMovieSceneSection* Section : TransformTrack->GetAllSections())
633     Объявляет — UMovieScene3DTransformSection* TransformSection = Cast<UMovieScene3DTransformSection>(Section);
634     Если (!TransformSection)
636       Переходит к следующей итерации — continue;
639     Объявляет — EMovieSceneTransformChannel SectionMask = TransformSection->GetMask().GetChannels();
640     Объявляет — EMovieSceneTransformChannel ChannelsToDelete = Channel & SectionMask;
642     Объявляет — TArrayView<FMovieSceneDoubleChannel*> Channels = TransformSection->GetChannelProxy().GetChannels<FMovieSceneDoubleChannel>();
644     Объявляет — bool bModified = false;
645     Перебор — for (const TTuple<EMovieSceneTransformChannel, int32>& ChannelPair : ChannelMap)
647       Если (!EnumHasAnyFlags(ChannelsToDelete, ChannelPair.Key))
649         Переходит к следующей итерации — continue;
651       Если (ChannelPair.Value >= Channels.Num())
653         Переходит к следующей итерации — continue;
656       Объявляет — FMovieSceneDoubleChannel* DoubleChannel = Channels[ChannelPair.Value];
657       Объявляет — TArray<FFrameNumber> KeyTimes;
658       Объявляет — TArray<FKeyHandle> KeyHandles;
659       Вызывает DoubleChannel->GetData().GetKeys(FrameRange, &KeyTimes, &KeyHandles)
660       Если (KeyHandles.Num() > 0)
662         Если (!bModified)
664           Вызывает TransformSection->Modify()
665           Записывает в bModified значение true
667         Вызывает DoubleChannel->DeleteKeys(MakeArrayView(KeyHandles))
```

<a id="sym-1064933"></a>

## F3DTransformTrackEditor::BuildObjectBindingColumnWidgets

Source/Editor/MovieSceneTools/Private/TrackEditors/TransformTrackEditor.cpp, строка 674 · function

```
void F3DTransformTrackEditor::BuildObjectBindingColumnWidgets(TFunctionRef<TSharedRef<SHorizontalBox> ()> GetEditBox,const UE::Sequencer::TViewModelPtr<UE::Sequencer::FObjectBindingModel> & ObjectBinding,const UE::Sequencer::FCreateOutlinerViewParams & InParams,const FName & InColumnName)
```

AST · строки 674–719

```
676 Объявляет — using namespace UE::Sequencer;
678 Объявляет — bool bAddCameraLock = false;
679 Если (InColumnName == FCommonOutlinerNames::Nav)
681   Записывает в bAddCameraLock значение true
683 Иначе
683   Если (InColumnName == FCommonOutlinerNames::KeyFrame)
686     Записывает в bAddCameraLock значение InParams.TreeViewRow->IsColumnVisible(FCommonOutlinerNames::Nav) == false
688   Иначе
688     Если (InColumnName == FCommonOutlinerNames::Edit)
691       Записывает в bAddCameraLock значение InParams.TreeViewRow->IsColumnVisible(FCommonOutlinerNames::Nav) == false && InParams.TreeViewRow->IsColumnVisible(FCommonOutlinerNames::KeyFrame) == false
695 Если (bAddCameraLock)
697   Объявляет — const bool bEditColumn = InColumnName == FCommonOutlinerNames::Edit;
698   Объявляет — FGuid ObjectGuid = ObjectBinding->GetObjectGuid();
699   Операция — GetEditBox()->AddSlot() .VAlign(VAlign_Center) .HAlign(bEditColumn ? HAlign_Left : HAlign_Center) .Padding(bEditColumn ? FMargin(4.f, 0.f) : FMargin(0.f)) .AutoWidth() [ SNew(SCheckBox) .Style(FAppStyle::Get(), "Sequencer.Outliner.ToggleButton") .Type(ESlateCheckBoxType::ToggleButton) .IsFocusable(false) .Visibility(this, &F3DTransformTrackEditor::IsCameraVisible, ObjectGuid) .IsChecked(this, &F3DTransformTrackEditor::IsCameraLocked, ObjectGuid) .OnCheckStateChanged(this, &F3DTransformTrackEditor::OnLockCameraClicked, ObjectGuid) .ToolTipText(this, &F3DTransformTrackEditor::GetLockCameraToolTip, ObjectGuid) [ SNew(SImage) .Image(FAppStyle::GetBrush("Sequencer.Outliner.CameraLock")) ] ]
```

<a id="sym-1064934"></a>

## F3DTransformTrackEditor::BuildObjectBindingTrackMenu

Source/Editor/MovieSceneTools/Private/TrackEditors/TransformTrackEditor.cpp, строка 720 · function

```
void F3DTransformTrackEditor::BuildObjectBindingTrackMenu(FMenuBuilder & MenuBuilder,const TArray<FGuid> & ObjectBindings,const UClass * ObjectClass)
```

AST · строки 720–733

```
722 Если (ObjectClass != nullptr && (ObjectClass->IsChildOf(AActor::StaticClass()) || ObjectClass->IsChildOf(USceneComponent::StaticClass())))
724   Вызывает MenuBuilder.AddMenuEntry( NSLOCTEXT("Sequencer", "AddTransform", "Transform"), NSLOCTEXT("Sequencer", "AddTransformTooltip", "Adds a transform track."), FSlateIcon(), FUIAction( FExecuteAction::CreateSP( this, &F3DTransformTrackEditor::AddTransformKeysForHandle, ObjectBindings, EMovieSceneTransformChannel::All, ESequencerKeyMode::ManualKey ) ) )
```

<a id="sym-1064935"></a>

## F3DTransformTrackEditor::IsCameraVisible

Source/Editor/MovieSceneTools/Private/TrackEditors/TransformTrackEditor.cpp, строка 735 · function

```
EVisibility F3DTransformTrackEditor::IsCameraVisible(FGuid ObjectGuid) const
```

AST · строки 735–752

```
737 Перебор — for (auto Object : GetSequencer()->FindObjectsInCurrentSequence(ObjectGuid))
739   Объявляет — AActor* Actor = Cast<AActor>(Object.Get());
741   Если (Actor != nullptr)
743     Объявляет — UCameraComponent* CameraComponent = MovieSceneHelpers::CameraComponentFromActor(Actor);
744     Если (CameraComponent)
746       Возвращает EVisibility::Visible
751 Возвращает EVisibility::Hidden
```

<a id="sym-1064936"></a>

## F3DTransformTrackEditor::IsCameraLocked

Source/Editor/MovieSceneTools/Private/TrackEditors/TransformTrackEditor.cpp, строка 754 · function

```
ECheckBoxState F3DTransformTrackEditor::IsCameraLocked(FGuid ObjectGuid) const
```

AST · строки 754–757

```
756 Возвращает IsCameraBindingLocked(ObjectGuid) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1064937"></a>

## F3DTransformTrackEditor::IsCameraBindingLocked

Source/Editor/MovieSceneTools/Private/TrackEditors/TransformTrackEditor.cpp, строка 759 · function

```
bool F3DTransformTrackEditor::IsCameraBindingLocked(FGuid ObjectGuid) const
```

AST · строки 759–801

```
761 Объявляет — TWeakObjectPtr<AActor> CameraActor;
763 Перебор — for (auto Object : GetSequencer()->FindObjectsInCurrentSequence(ObjectGuid))
765   Объявляет — AActor* Actor = Cast<AActor>(Object.Get());
767   Если (Actor != nullptr)
769     Записывает в CameraActor значение Actor
770     Выходит из ближайшего цикла или switch — break;
774 Если (CameraActor.IsValid())
777   Объявляет — FViewport* ActiveViewport = GEditor->GetActiveViewport();
779   Перебор — for(FLevelEditorViewportClient* LevelVC : GEditor->GetLevelViewportClients())
781     Если (LevelVC && LevelVC->GetViewMode() != VMI_Unknown)
783       Если (LevelVC->Viewport == ActiveViewport)
785         Возвращает (CameraActor.IsValid() && LevelVC->IsActorLocked(CameraActor.Get()))
791   Перебор — for(FLevelEditorViewportClient* LevelVC : GEditor->GetLevelViewportClients())
793     Если (LevelVC && LevelVC->GetViewMode() != VMI_Unknown && CameraActor.IsValid() && LevelVC->IsActorLocked(CameraActor.Get()))
795       Возвращает true
800 Возвращает false
```

<a id="sym-1064938"></a>

## F3DTransformTrackEditor::OnLockCameraClicked

Source/Editor/MovieSceneTools/Private/TrackEditors/TransformTrackEditor.cpp, строка 803 · function

```
void F3DTransformTrackEditor::OnLockCameraClicked(ECheckBoxState CheckBoxState,FGuid ObjectGuid)
```

AST · строки 803–806

```
805 Вызывает LockCameraBinding((CheckBoxState == ECheckBoxState::Checked), ObjectGuid)
```

<a id="sym-1064939"></a>

## F3DTransformTrackEditor::LockCameraBinding

Source/Editor/MovieSceneTools/Private/TrackEditors/TransformTrackEditor.cpp, строка 808 · function

```
void F3DTransformTrackEditor::LockCameraBinding(bool bLock,FGuid ObjectGuid,FLevelEditorViewportClient * ViewportClient,bool bRemoveCinematicLock)
```

AST · строки 808–896

```
810 Объявляет — TSharedPtr<ISequencer> SequencerPtr = GetSequencer();
813 Объявляет — AActor* CameraActor = nullptr;
814 Перебор — for (auto Object : SequencerPtr->FindObjectsInCurrentSequence(ObjectGuid))
816   Объявляет — AActor* Actor = Cast<AActor>(Object.Get());
818   Если (Actor != nullptr)
820     Записывает в CameraActor значение Actor
821     Выходит из ближайшего цикла или switch — break;
826 Если (!CameraActor)
828   Завершает вызов без значения
833 Если (ViewportClient == nullptr)
835   Объявляет — FViewport* ActiveViewport = GEditor->GetActiveViewport();
837   Перебор — for (FLevelEditorViewportClient* LevelVC : GEditor->GetLevelViewportClients())
839     Если (LevelVC && LevelVC->GetViewMode() != VMI_Unknown && (LevelVC->Viewport == ActiveViewport || ActiveViewport == nullptr))
843       Записывает в ViewportClient значение LevelVC
844       Выходит из ближайшего цикла или switch — break;
850 Если (!ViewportClient)
852   Завершает вызов без значения
855 Если (bLock)
858   Объявляет — UCameraComponent* CameraComponent = MovieSceneHelpers::CameraComponentFromActor(CameraActor);
859   Если (CameraComponent && CameraComponent->ProjectionMode == ECameraProjectionMode::Type::Perspective)
861     Если (ViewportClient->GetViewportType() != LVT_Perspective)
863       Вызывает ViewportClient->SetViewportType(LVT_Perspective)
867   Если (bRemoveCinematicLock)
869     Вызывает GetSequencer()->SetPerspectiveViewportCameraCutEnabled(false)
870     Вызывает ViewportClient->SetCinematicActorLock(nullptr)
873   Вызывает ViewportClient->SetActorLock(CameraActor)
874   Записывает в ViewportClient->bLockedCameraView значение true
875   Вызывает ViewportClient->UpdateViewForLockedActor()
876   Вызывает ViewportClient->Invalidate()
878 Иначе
881   Если (ViewportClient->IsActorLocked(CameraActor))
883     Если (bRemoveCinematicLock)
885       Вызывает ViewportClient->SetCinematicActorLock(nullptr)
888     Вызывает ViewportClient->SetActorLock(nullptr)
889     Записывает в ViewportClient->bLockedCameraView значение false
890     Записывает в ViewportClient->ViewFOV значение ViewportClient->FOVAngle
891     Вызывает ViewportClient->RemoveCameraRoll()
892     Вызывает ViewportClient->UpdateViewForLockedActor()
893     Вызывает ViewportClient->Invalidate()
```

<a id="sym-1064940"></a>

## F3DTransformTrackEditor::GetLockCameraToolTip

Source/Editor/MovieSceneTools/Private/TrackEditors/TransformTrackEditor.cpp, строка 899 · function

```
FText F3DTransformTrackEditor::GetLockCameraToolTip(FGuid ObjectGuid) const
```

AST · строки 899–921

```
901 Объявляет — TWeakObjectPtr<AActor> CameraActor;
903 Перебор — for (auto Object : GetSequencer()->FindObjectsInCurrentSequence(ObjectGuid))
905   Объявляет — AActor* Actor = Cast<AActor>(Object.Get());
907   Если (Actor != nullptr)
909     Записывает в CameraActor значение Actor
910     Выходит из ближайшего цикла или switch — break;
914 Если (CameraActor.IsValid())
916   Возвращает IsCameraLocked(ObjectGuid) == ECheckBoxState::Checked ? FText::Format(LOCTEXT("UnlockCamera", "Unlock {0} from Viewport"), FText::FromString(CameraActor.Get()->GetActorLabel())) : FText::Format(LOCTEXT("LockCamera", "Lock {0} to Selected Viewport"), FText::FromString(CameraActor.Get()->GetActorLabel()))
920 Возвращает FText()
```

<a id="sym-1064941"></a>

## UnwindChannel

Source/Editor/MovieSceneTools/Private/TrackEditors/TransformTrackEditor.cpp, строка 923 · function

```
double UnwindChannel(const double & OldValue,double NewValue)
```

AST · строки 923–934

```
925 Цикл с условием — while( NewValue - OldValue > 180.0f )
927   Обновляет NewValue операцией -= с 360.0f
929 Цикл с условием — while( NewValue - OldValue < -180.0f )
931   Обновляет NewValue операцией += с 360.0f
933 Возвращает NewValue
```

<a id="sym-1064942"></a>

## UnwindRotator

Source/Editor/MovieSceneTools/Private/TrackEditors/TransformTrackEditor.cpp, строка 935 · function

```
FRotator UnwindRotator(const FRotator & InOld,const FRotator & InNew)
```

AST · строки 935–942

```
937 Объявляет — FRotator Result;
938 Записывает в Result.Pitch значение UnwindChannel(InOld.Pitch, InNew.Pitch)
939 Записывает в Result.Yaw значение UnwindChannel(InOld.Yaw, InNew.Yaw)
940 Записывает в Result.Roll значение UnwindChannel(InOld.Roll, InNew.Roll)
941 Возвращает Result
```

<a id="sym-1064943"></a>

## F3DTransformTrackEditor::GetTransformKeys

Source/Editor/MovieSceneTools/Private/TrackEditors/TransformTrackEditor.cpp, строка 945 · function

```
void F3DTransformTrackEditor::GetTransformKeys(const TOptional<FTransformData> & LastTransform,const FTransformData & CurrentTransform,EMovieSceneTransformChannel ChannelsToKey,UObject * Object,UMovieSceneSection * Section,FGeneratedTrackKeys & OutGeneratedKeys)
```

AST · строки 945–1107

```
947 Объявляет — UMovieScene3DTransformSection* TransformSection = Cast<UMovieScene3DTransformSection>(Section);
948 Объявляет — EMovieSceneTransformChannel TransformMask = TransformSection->GetMask().GetChannels();
950 Объявляет — using namespace UE::MovieScene;
952 Объявляет — TSharedPtr<ISequencer> SequencerPtr = GetSequencer();
955 Объявляет — bool bLastVectorIsValid = LastTransform.IsSet();
956 Если (SequencerPtr->GetKeyGroupMode() == EKeyGroupMode::KeyAll)
958   Записывает в bLastVectorIsValid значение false
959   Записывает в ChannelsToKey значение EMovieSceneTransformChannel::All
962 Объявляет — FBuiltInComponentTypes* BuiltInComponents = FBuiltInComponentTypes::Get();
964 Объявляет — FTransformData RecomposedTransform = RecomposeTransform(CurrentTransform, Object, Section);
971 Объявляет — FMovieSceneChannelProxy& SectionChannelProxy = Section->GetChannelProxy();
972 Объявляет — TMovieSceneChannelHandle<FMovieSceneDoubleChannel> ChannelHandles[] = { SectionChannelProxy.GetChannelByName<FMovieSceneDoubleChannel>("Location.X"), SectionChannelProxy.GetChannelByName<FMovieSceneDoubleChannel>("Location.Y"), SectionChannelProxy.GetChannelByName<FMovieSceneDoubleChannel>("Location.Z"), SectionChannelProxy.GetChannelByName<FMovieSceneDoubleChannel>("Rotation.X"), SectionChannelProxy.GetChannelByName<FMovieSceneDoubleChannel>("Rotation.Y"), SectionChannelProxy.GetChannelByName<FMovieSceneDoubleChannel>("Rotation.Z"), SectionChannelProxy.GetChannelByName<FMovieSceneDoubleChannel>("Scale.X"), SectionChannelProxy.GetChannelByName<FMovieSceneDoubleChannel>("Scale.Y"), SectionChannelProxy.GetChannelByName<FMovieSceneDoubleChannel>("Scale.Z") };
984 Объявляет — USceneComponent* SceneComponent = MovieSceneHelpers::SceneComponentFromRuntimeObject(Object);
985 Объявляет — USceneComponent* AttachParent = SceneComponent ? SceneComponent->GetAttachParent() : nullptr;
986 Объявляет — bool bHasNeutralRotationSpace = IsValid(AttachParent) || (GetTransformOrigin().GetRotation() == FQuat::Identity && GetRootMotionOffset(Object).Equals(FTransform::Identity));
990 Объявляет — bool bKeyX = EnumHasAnyFlags(ChannelsToKey, EMovieSceneTransformChannel::TranslationX);
991 Объявляет — bool bKeyY = EnumHasAnyFlags(ChannelsToKey, EMovieSceneTransformChannel::TranslationY);
992 Объявляет — bool bKeyZ = EnumHasAnyFlags(ChannelsToKey, EMovieSceneTransformChannel::TranslationZ);
994 Если (bLastVectorIsValid && bHasNeutralRotationSpace)
996   Обновляет bKeyX операцией &= с !FMath::IsNearlyEqual(LastTransform->Translation.X, CurrentTransform.Translation.X)
997   Обновляет bKeyY операцией &= с !FMath::IsNearlyEqual(LastTransform->Translation.Y, CurrentTransform.Translation.Y)
998   Обновляет bKeyZ операцией &= с !FMath::IsNearlyEqual(LastTransform->Translation.Z, CurrentTransform.Translation.Z)
1001 Если (GetSequencer()->GetKeyGroupMode() == EKeyGroupMode::KeyGroup && (bKeyX || bKeyY || bKeyZ))
1003   Записывает в bKeyX значение bKeyY = bKeyZ = true
1006 Если (!EnumHasAnyFlags(TransformMask, EMovieSceneTransformChannel::TranslationX))
1008   Записывает в bKeyX значение false
1010 Если (!EnumHasAnyFlags(TransformMask, EMovieSceneTransformChannel::TranslationY))
1012   Записывает в bKeyY значение false
1014 Если (!EnumHasAnyFlags(TransformMask, EMovieSceneTransformChannel::TranslationZ))
1016   Записывает в bKeyZ значение false
1019 Объявляет — FVector KeyVector = RecomposedTransform.Translation;
1021 Вызывает OutGeneratedKeys.Add(FMovieSceneChannelValueSetter::Create<FMovieSceneDoubleChannel>(ChannelHandles[0].GetChannelIndex(), (double)KeyVector.X, bKeyX))
1022 Вызывает OutGeneratedKeys.Add(FMovieSceneChannelValueSetter::Create<FMovieSceneDoubleChannel>(ChannelHandles[1].GetChannelIndex(), (double)KeyVector.Y, bKeyY))
1023 Вызывает OutGeneratedKeys.Add(FMovieSceneChannelValueSetter::Create<FMovieSceneDoubleChannel>(ChannelHandles[2].GetChannelIndex(), (double)KeyVector.Z, bKeyZ))
1028 Объявляет — bool bKeyX = EnumHasAnyFlags(ChannelsToKey, EMovieSceneTransformChannel::RotationX);
1029 Объявляет — bool bKeyY = EnumHasAnyFlags(ChannelsToKey, EMovieSceneTransformChannel::RotationY);
1030 Объявляет — bool bKeyZ = EnumHasAnyFlags(ChannelsToKey, EMovieSceneTransformChannel::RotationZ);
1032 Объявляет — FRotator KeyRotator = CurrentTransform.Rotation;
1033 Если (bLastVectorIsValid)
1035   Записывает в KeyRotator значение UnwindRotator(LastTransform->Rotation, CurrentTransform.Rotation)
1037   Если (bHasNeutralRotationSpace)
1039     Обновляет bKeyX операцией &= с !FMath::IsNearlyEqual(LastTransform->Rotation.Roll, KeyRotator.Roll)
1040     Обновляет bKeyY операцией &= с !FMath::IsNearlyEqual(LastTransform->Rotation.Pitch, KeyRotator.Pitch)
1041     Обновляет bKeyZ операцией &= с !FMath::IsNearlyEqual(LastTransform->Rotation.Yaw, KeyRotator.Yaw)
1045 Если (GetSequencer()->GetKeyGroupMode() == EKeyGroupMode::KeyGroup && ( bKeyX || bKeyY || bKeyZ) )
1047   Записывает в bKeyX значение bKeyY = bKeyZ = true
1050 Если (!EnumHasAnyFlags(TransformMask, EMovieSceneTransformChannel::RotationX))
1052   Записывает в bKeyX значение false
1054 Если (!EnumHasAnyFlags(TransformMask, EMovieSceneTransformChannel::RotationY))
1056   Записывает в bKeyY значение false
1058 Если (!EnumHasAnyFlags(TransformMask, EMovieSceneTransformChannel::RotationZ))
1060   Записывает в bKeyZ значение false
1064 Записывает в KeyRotator значение (Section->GetBlendType() != EMovieSceneBlendType::Additive && Section->GetBlendType() != EMovieSceneBlendType::AdditiveFromBase) ? UnwindRotator(CurrentTransform.Rotation, RecomposedTransform.Rotation) : RecomposedTransform.Rotation
1066 Вызывает OutGeneratedKeys.Add(FMovieSceneChannelValueSetter::Create<FMovieSceneDoubleChannel>(ChannelHandles[3].GetChannelIndex(), (double)KeyRotator.Roll, bKeyX))
1067 Вызывает OutGeneratedKeys.Add(FMovieSceneChannelValueSetter::Create<FMovieSceneDoubleChannel>(ChannelHandles[4].GetChannelIndex(), (double)KeyRotator.Pitch, bKeyY))
1068 Вызывает OutGeneratedKeys.Add(FMovieSceneChannelValueSetter::Create<FMovieSceneDoubleChannel>(ChannelHandles[5].GetChannelIndex(), (double)KeyRotator.Yaw, bKeyZ))
1073 Объявляет — bool bKeyX = EnumHasAnyFlags(ChannelsToKey, EMovieSceneTransformChannel::ScaleX);
1074 Объявляет — bool bKeyY = EnumHasAnyFlags(ChannelsToKey, EMovieSceneTransformChannel::ScaleY);
1075 Объявляет — bool bKeyZ = EnumHasAnyFlags(ChannelsToKey, EMovieSceneTransformChannel::ScaleZ);
1077 Если (bLastVectorIsValid)
1079   Обновляет bKeyX операцией &= с !FMath::IsNearlyEqual(LastTransform->Scale.X, CurrentTransform.Scale.X)
1080   Обновляет bKeyY операцией &= с !FMath::IsNearlyEqual(LastTransform->Scale.Y, CurrentTransform.Scale.Y)
1081   Обновляет bKeyZ операцией &= с !FMath::IsNearlyEqual(LastTransform->Scale.Z, CurrentTransform.Scale.Z)
1084 Если (GetSequencer()->GetKeyGroupMode() == EKeyGroupMode::KeyGroup && (bKeyX || bKeyY || bKeyZ))
1086   Записывает в bKeyX значение bKeyY = bKeyZ = true
1089 Если (!EnumHasAnyFlags(TransformMask, EMovieSceneTransformChannel::ScaleX))
1091   Записывает в bKeyX значение false
1093 Если (!EnumHasAnyFlags(TransformMask, EMovieSceneTransformChannel::ScaleY))
1095   Записывает в bKeyY значение false
1097 Если (!EnumHasAnyFlags(TransformMask, EMovieSceneTransformChannel::ScaleZ))
1099   Записывает в bKeyZ значение false
1102 Объявляет — FVector KeyVector = RecomposedTransform.Scale;
1103 Вызывает OutGeneratedKeys.Add(FMovieSceneChannelValueSetter::Create<FMovieSceneDoubleChannel>(ChannelHandles[6].GetChannelIndex(), (double)KeyVector.X, bKeyX))
1104 Вызывает OutGeneratedKeys.Add(FMovieSceneChannelValueSetter::Create<FMovieSceneDoubleChannel>(ChannelHandles[7].GetChannelIndex(), (double)KeyVector.Y, bKeyY))
1105 Вызывает OutGeneratedKeys.Add(FMovieSceneChannelValueSetter::Create<FMovieSceneDoubleChannel>(ChannelHandles[8].GetChannelIndex(), (double)KeyVector.Z, bKeyZ))
```

<a id="sym-1064944"></a>

## F3DTransformTrackEditor::GetTransformOrigin

Source/Editor/MovieSceneTools/Private/TrackEditors/TransformTrackEditor.cpp, строка 1109 · function

```
FTransform F3DTransformTrackEditor::GetTransformOrigin() const
```

AST · строки 1109–1112

```
1111 Возвращает MovieSceneToolHelpers::GetTransformOriginForFocusedSequence(GetSequencer())
```

<a id="sym-1064945"></a>

## F3DTransformTrackEditor::GetRootMotionOffset

Source/Editor/MovieSceneTools/Private/TrackEditors/TransformTrackEditor.cpp, строка 1114 · function

```
FTransform F3DTransformTrackEditor::GetRootMotionOffset(UObject * AnimatedObject) const
```

AST · строки 1114–1138

```
1116 Объявляет — const FMovieSceneRootEvaluationTemplateInstance& EvaluationTemplate = GetSequencer()->GetEvaluationTemplate();
1117 Объявляет — const UMovieSceneEntitySystemLinker* EntityLinker = EvaluationTemplate.GetEntitySystemLinker();
1118 Если (!EntityLinker)
1120   Возвращает FTransform::Identity
1125 Объявляет — TArray<IMovieSceneRootMotionOffsetProvider*> Providers = IModularFeatures::Get().GetModularFeatureImplementations<IMovieSceneRootMotionOffsetProvider>( IMovieSceneRootMotionOffsetProvider::GetModularFeatureName());
1128 Перебор — for (IMovieSceneRootMotionOffsetProvider* Provider : Providers)
1130   Объявляет — FTransform Offset = Provider->GetRootMotionOffset(EntityLinker, AnimatedObject);
1131   Если (!Offset.Equals(FTransform::Identity))
1133     Возвращает Offset
1137 Возвращает FTransform::Identity
```

<a id="sym-1064946"></a>

## F3DTransformTrackEditor::UpdateRootMotionOffset

Source/Editor/MovieSceneTools/Private/TrackEditors/TransformTrackEditor.cpp, строка 1140 · function

```
void F3DTransformTrackEditor::UpdateRootMotionOffset(UObject * AnimatedObject)
```

AST · строки 1140–1156

```
1142 Объявляет — const FMovieSceneRootEvaluationTemplateInstance& EvaluationTemplate = GetSequencer()->GetEvaluationTemplate();
1143 Объявляет — UMovieSceneEntitySystemLinker* EntityLinker = EvaluationTemplate.GetEntitySystemLinker();
1144 Если (!EntityLinker)
1146   Завершает вызов без значения
1149 Объявляет — TArray<IMovieSceneRootMotionOffsetProvider*> Providers = IModularFeatures::Get().GetModularFeatureImplementations<IMovieSceneRootMotionOffsetProvider>( IMovieSceneRootMotionOffsetProvider::GetModularFeatureName());
1152 Перебор — for (IMovieSceneRootMotionOffsetProvider* Provider : Providers)
1154   Вызывает Provider->UpdateRootMotionOffset(EntityLinker, AnimatedObject)
```

<a id="sym-1064947"></a>

## F3DTransformTrackEditor::AddTransformKeysForHandle

Source/Editor/MovieSceneTools/Private/TrackEditors/TransformTrackEditor.cpp, строка 1158 · function

```
void F3DTransformTrackEditor::AddTransformKeysForHandle(TArray<FGuid> ObjectHandles,EMovieSceneTransformChannel ChannelToKey,ESequencerKeyMode KeyMode)
```

AST · строки 1158–1169

```
1160 Объявляет — const FScopedTransaction Transaction(NSLOCTEXT("Sequencer", "AddTransformTrack", "Add Transform Track"));
1162 Перебор — for (FGuid ObjectHandle : ObjectHandles)
1164   Перебор — for (TWeakObjectPtr<UObject> Object : GetSequencer()->FindObjectsInCurrentSequence(ObjectHandle))
1166     Вызывает AddTransformKeysForObject(Object.Get(), ChannelToKey, KeyMode)
```

<a id="sym-1064948"></a>

## F3DTransformTrackEditor::AddTransformKeysForObject

Source/Editor/MovieSceneTools/Private/TrackEditors/TransformTrackEditor.cpp, строка 1172 · function

```
void F3DTransformTrackEditor::AddTransformKeysForObject(UObject * Object,EMovieSceneTransformChannel ChannelToKey,ESequencerKeyMode KeyMode)
```

AST · строки 1172–1180

```
1174 Объявляет — USceneComponent* SceneComponent = MovieSceneHelpers::SceneComponentFromRuntimeObject(Object);
1175 Если ( SceneComponent != nullptr )
1177   Объявляет — FTransformData CurrentTransform( SceneComponent );
1178   Вызывает AddTransformKeys( Object, TOptional<FTransformData>(), CurrentTransform, ChannelToKey, KeyMode )
```

<a id="sym-1064949"></a>

## F3DTransformTrackEditor::AddTransformKeys

Source/Editor/MovieSceneTools/Private/TrackEditors/TransformTrackEditor.cpp, строка 1182 · function

```
void F3DTransformTrackEditor::AddTransformKeys(UObject * ObjectToKey,const TOptional<FTransformData> & LastTransform,const FTransformData & CurrentTransform,EMovieSceneTransformChannel ChannelsToKey,ESequencerKeyMode KeyMode)
```

AST · строки 1182–1228

```
1184 Если (!GetSequencer()->IsAllowedToChange())
1186   Завершает вызов без значения
1189 Объявляет — auto InitializeNewTrack = [](UMovieScene3DTransformTrack* NewTrack) { NewTrack->SetPropertyNameAndPath(TransformPropertyName, TransformPropertyName.ToString()); };
1193 Объявляет — auto GenerateKeys = [=, this](UMovieSceneSection* Section, FGeneratedTrackKeys& GeneratedKeys) { UMovieScene3DTransformSection* TransformSection = CastChecked<UMovieScene3DTransformSection>(Section); // Ensure that the Transform Channel is masked in EMovieSceneTransformChannel ExistingChannels = TransformSection->GetMask().GetChannels(); if (!EnumHasAnyFlags(ExistingChannels, ChannelsToKey)) { TransformSection->Modify(); TransformSection->SetMask(TransformSection->GetMask().GetChannels() | ChannelsToKey); } this->GetTransformKeys(LastTransform, CurrentTransform, ChannelsToKey, ObjectToKey, Section, GeneratedKeys); };
1207 Объявляет — auto OnKeyProperty = [=, this](FFrameNumber Time) -> FKeyPropertyResult { FKeyPropertyResult KeyPropertyResult = this->AddKeysToObjects(MakeArrayView(&ObjectToKey, 1), Time, KeyMode, UMovieScene3DTransformTrack::StaticClass(), TransformPropertyName, InitializeNewTrack, GenerateKeys); if (KeyPropertyResult.SectionsKeyed.Num() > 0) { for (TWeakObjectPtr<UMovieSceneSection>& WeakSection : KeyPropertyResult.SectionsKeyed) { if (UMovieScene3DTransformSection* Section = Cast< UMovieScene3DTransformSection>(WeakSection.Get())) { FMovieSceneConstraintChannelHelper::CompensateIfNeeded(GetSequencer(), Section, Time, true /*bCompPreviousTick*/); } } } // Update root motion if necessary so it doesn't double-compensate in the case we don't force update the sequencer frame UpdateRootMotionOffset(ObjectToKey); return KeyPropertyResult; };
1227 Вызывает AnimatablePropertyChanged( FOnKeyProperty::CreateLambda(OnKeyProperty) )
```

<a id="sym-1064950"></a>

## F3DTransformTrackEditor::AddTransformKeys::__anon6241ddfa0402

Source/Editor/MovieSceneTools/Private/TrackEditors/TransformTrackEditor.cpp, строка 1190 · function

```
F3DTransformTrackEditor::AddTransformKeys::__anon6241ddfa0402(UMovieScene3DTransformTrack* NewTrack)
```

Лямбда AST · строки 1190–1192

```
1189 Захват лямбды — []
1191 Вызывает NewTrack->SetPropertyNameAndPath(TransformPropertyName, TransformPropertyName.ToString())
```

<a id="sym-1064951"></a>

## F3DTransformTrackEditor::AddTransformKeys::__anon6241ddfa0502

Source/Editor/MovieSceneTools/Private/TrackEditors/TransformTrackEditor.cpp, строка 1194 · function

```
F3DTransformTrackEditor::AddTransformKeys::__anon6241ddfa0502(UMovieSceneSection* Section, FGeneratedTrackKeys& GeneratedKeys)
```

Лямбда AST · строки 1194–1206

```
1193 Захват лямбды — [=, this]
1195 Объявляет — UMovieScene3DTransformSection* TransformSection = CastChecked<UMovieScene3DTransformSection>(Section);
1198 Объявляет — EMovieSceneTransformChannel ExistingChannels = TransformSection->GetMask().GetChannels();
1199 Если (!EnumHasAnyFlags(ExistingChannels, ChannelsToKey))
1201   Вызывает TransformSection->Modify()
1202   Вызывает TransformSection->SetMask(TransformSection->GetMask().GetChannels() | ChannelsToKey)
1205 Вызывает this->GetTransformKeys(LastTransform, CurrentTransform, ChannelsToKey, ObjectToKey, Section, GeneratedKeys)
```

<a id="sym-1064952"></a>

## F3DTransformTrackEditor::AddTransformKeys::__anon6241ddfa0602

Source/Editor/MovieSceneTools/Private/TrackEditors/TransformTrackEditor.cpp, строка 1208 · function

```
FKeyPropertyResult F3DTransformTrackEditor::AddTransformKeys::__anon6241ddfa0602(FFrameNumber Time)
```

Лямбда AST · строки 1208–1225

```
1207 Захват лямбды — [=, this]
1209 Объявляет — FKeyPropertyResult KeyPropertyResult = this->AddKeysToObjects(MakeArrayView(&ObjectToKey, 1), Time, KeyMode, UMovieScene3DTransformTrack::StaticClass(), TransformPropertyName, InitializeNewTrack, GenerateKeys);
1210 Если (KeyPropertyResult.SectionsKeyed.Num() > 0)
1212   Перебор — for (TWeakObjectPtr<UMovieSceneSection>& WeakSection : KeyPropertyResult.SectionsKeyed)
1214     Если (UMovieScene3DTransformSection* Section = Cast< UMovieScene3DTransformSection>(WeakSection.Get()))
1216       Вызывает FMovieSceneConstraintChannelHelper::CompensateIfNeeded(GetSequencer(), Section, Time, true /*bCompPreviousTick*/)
1222 Вызывает UpdateRootMotionOffset(ObjectToKey)
1224 Возвращает KeyPropertyResult
```

<a id="sym-1064953"></a>

## F3DTransformTrackEditor::RecomposeTransform

Source/Editor/MovieSceneTools/Private/TrackEditors/TransformTrackEditor.cpp, строка 1230 · function

```
FTransformData F3DTransformTrackEditor::RecomposeTransform(const FTransformData & InTransformData,UObject * AnimatedObject,UMovieSceneSection * Section)
```

AST · строки 1230–1350

```
1232 Объявляет — using namespace UE::MovieScene;
1234 Объявляет — const FMovieSceneRootEvaluationTemplateInstance& EvaluationTemplate = GetSequencer()->GetEvaluationTemplate();
1236 Объявляет — UMovieSceneEntitySystemLinker* EntityLinker = EvaluationTemplate.GetEntitySystemLinker();
1237 Если (!EntityLinker)
1239   Возвращает InTransformData
1242 Объявляет — USceneComponent* SceneComponent = MovieSceneHelpers::SceneComponentFromRuntimeObject(AnimatedObject);
1244 Объявляет — TGuardValue<FEntityManager*> DebugVizGuard(GEntityManagerForDebuggingVisualizers, &EntityLinker->EntityManager);
1254 Объявляет — TArray<FMovieSceneEntityID> ImportedEntityIDs;
1255 Вызывает EvaluationTemplate.FindEntitiesFromOwner(Section, GetSequencer()->GetFocusedTemplateID(), ImportedEntityIDs)
1257 Объявляет — FTransform CurrentTransform = FTransform(InTransformData.Rotation, InTransformData.Translation, InTransformData.Scale);
1260 Если (!SceneComponent->GetAttachParent() && Section->GetBlendType() == EMovieSceneBlendType::Absolute)
1262   Записывает в CurrentTransform значение GetRootMotionOffset(AnimatedObject).Inverse() * CurrentTransform
1265 Если (ImportedEntityIDs.Num())
1267   Объявляет — UMovieScenePropertyInstantiatorSystem* System = EntityLinker->FindSystem<UMovieScenePropertyInstantiatorSystem>();
1268   Если (System)
1270     Объявляет — FBuiltInComponentTypes* BuiltInComponents = FBuiltInComponentTypes::Get();
1271     Объявляет — FMovieSceneTracksComponentTypes* TrackComponents = FMovieSceneTracksComponentTypes::Get();
1273     Объявляет — TArray<FMovieSceneEntityID> EntityIDs;
1277     Вызывает FEntityTaskBuilder() .ReadEntityIDs() .Read(BuiltInComponents->ParentEntity) .Read(BuiltInComponents->BoundObject) .FilterAll({ TrackComponents->ComponentTransform.PropertyTag }) .Iterate_PerEntity( &EntityLinker->EntityManager, [SceneComponent, ImportedEntityIDs, &EntityIDs](FMovieSceneEntityID EntityID, FMovieSceneEntityID ParentEntityID, UObject* BoundObject) { if (SceneComponent == BoundObject && ImportedEntityIDs.Contains(ParentEntityID)) { EntityIDs.Add(EntityID); } })
1293     Объявляет — FDecompositionQuery Query;
1294     Записывает в Query.Entities значение MakeArrayView(EntityIDs)
1295     Записывает в Query.Object значение SceneComponent
1296     Записывает в Query.bConvertFromSourceEntityIDs значение false
1298     Объявляет — FIntermediate3DTransform CurrentValue(CurrentTransform.GetTranslation(), CurrentTransform.GetRotation().Rotator(), CurrentTransform.GetScale3D());
1300     Объявляет — TRecompositionResult<FIntermediate3DTransform> TransformData = System->RecomposeBlendOperational(TrackComponents->ComponentTransform, Query, CurrentValue);
1302     Объявляет — double CurrentTransformChannels[9] = { 0, 0, 0, 0, 0, 0, 0, 0, 0 };
1303     Записывает в CurrentTransformChannels[0] значение CurrentValue.GetTranslation()[0]
1304     Записывает в CurrentTransformChannels[1] значение CurrentValue.GetTranslation()[1]
1305     Записывает в CurrentTransformChannels[2] значение CurrentValue.GetTranslation()[2]
1306     Записывает в CurrentTransformChannels[3] значение CurrentValue.GetRotation().Roll
1307     Записывает в CurrentTransformChannels[4] значение CurrentValue.GetRotation().Pitch
1308     Записывает в CurrentTransformChannels[5] значение CurrentValue.GetRotation().Yaw
1309     Записывает в CurrentTransformChannels[6] значение CurrentValue.GetScale()[0]
1310     Записывает в CurrentTransformChannels[7] значение CurrentValue.GetScale()[1]
1311     Записывает в CurrentTransformChannels[8] значение CurrentValue.GetScale()[2]
1313     Объявляет — EMovieSceneTransformChannel ChannelsObtained(EMovieSceneTransformChannel::None);
1314     Вызывает check(EntityIDs.Num() == TransformData.Values.Num())
1315     Цикл — for (int32 EntityIndex = 0; EntityIndex < TransformData.Values.Num(); ++EntityIndex)
1320       Объявляет — FMovieSceneEntityID EntityID = EntityIDs[EntityIndex];
1321       Объявляет — FIntermediate3DTransform EntityTransformData = TransformData.Values[EntityIndex];
1322       Объявляет — FComponentMask EntityType = EntityLinker->EntityManager.GetEntityType(EntityID);
1323       Цикл — for (int32 CompositeIndex = 0; CompositeIndex < 9; ++CompositeIndex)
1325         Объявляет — EMovieSceneTransformChannel ChannelMask = (EMovieSceneTransformChannel)(1 << CompositeIndex);
1326         Если (!EnumHasAnyFlags(ChannelsObtained, ChannelMask) && EntityType.Contains(BuiltInComponents->DoubleResult[CompositeIndex]))
1328           Вызывает EnumAddFlags(ChannelsObtained, (EMovieSceneTransformChannel)(1 << CompositeIndex))
1329           Записывает в CurrentTransformChannels[CompositeIndex] значение EntityTransformData[CompositeIndex]
1334     Записывает в CurrentTransform значение FTransform( FRotator(CurrentTransformChannels[4], CurrentTransformChannels[5], CurrentTransformChannels[3]), // pitch yaw roll FVector(CurrentTransformChannels[0], CurrentTransformChannels[1], CurrentTransformChannels[2]), FVector(CurrentTransformChannels[6], CurrentTransformChannels[7], CurrentTransformChannels[8]))
1342 Если (!SceneComponent->GetAttachParent() && Section->GetBlendType() == EMovieSceneBlendType::Absolute)
1344   Обновляет CurrentTransform операцией *= с GetTransformOrigin().Inverse()
1347 Вызывает UE::TransformConstraintUtil::UpdateTransformBasedOnConstraint(CurrentTransform, SceneComponent)
1349 Возвращает FTransformData(CurrentTransform.GetLocation(), CurrentTransform.GetRotation().Rotator(), CurrentTransform.GetScale3D())
```

<a id="sym-1064954"></a>

## F3DTransformTrackEditor::RecomposeTransform::__anon6241ddfa0702

Source/Editor/MovieSceneTools/Private/TrackEditors/TransformTrackEditor.cpp, строка 1285 · function

```
F3DTransformTrackEditor::RecomposeTransform::__anon6241ddfa0702(FMovieSceneEntityID EntityID, FMovieSceneEntityID ParentEntityID, UObject* BoundObject)
```

Лямбда AST · строки 1285–1290

```
1284 Захват лямбды — [SceneComponent, ImportedEntityIDs, &EntityIDs]
1286 Если (SceneComponent == BoundObject && ImportedEntityIDs.Contains(ParentEntityID))
1288   Вызывает EntityIDs.Add(EntityID)
```

<a id="sym-1064955"></a>

## F3DTransformTrackEditor::GetDisplayName

Source/Editor/MovieSceneTools/Private/TrackEditors/TransformTrackEditor.cpp, строка 1352 · function

```
FText F3DTransformTrackEditor::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "3DTransformTrackEditor_DisplayName", "3D Transform". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1352–1355

```
1354 Возвращает LOCTEXT("3DTransformTrackEditor_DisplayName", "3D Transform")
```

<a id="sym-1064956"></a>

## F3DTransformTrackEditor::ProcessKeyOperation

Source/Editor/MovieSceneTools/Private/TrackEditors/TransformTrackEditor.cpp, строка 1357 · function

```
void F3DTransformTrackEditor::ProcessKeyOperation(FFrameNumber InKeyTime,const UE::Sequencer::FKeyOperation & Operation,ISequencer & InSequencer,TArray<UE::Sequencer::FAddKeyResult> * OutResults)
```

AST · строки 1357–1381

```
1359 Объявляет — using namespace UE::Sequencer;
1361 Объявляет — auto Iterator = [this, InKeyTime, &Operation, &InSequencer, OutResults](UMovieSceneTrack* Track, TArrayView<const UE::Sequencer::FKeySectionOperation> Operations) { FGuid ObjectBinding = Track->FindObjectBindingGuid(); if (ObjectBinding.IsValid()) { for (TWeakObjectPtr<> WeakObject : InSequencer.FindBoundObjects(ObjectBinding, InSequencer.GetFocusedTemplateID())) { if (UObject* Object = WeakObject.Get()) { this->ProcessKeyOperation(Object, Operations, InSequencer, InKeyTime, OutResults); return; } } } // Default behavior FKeyOperation::ApplyOperations(InKeyTime, Operations, ObjectBinding, InSequencer, OutResults); };
1380 Вызывает Operation.IterateOperations(Iterator)
```

<a id="sym-1064957"></a>

## F3DTransformTrackEditor::ProcessKeyOperation::__anon6241ddfa0802

Source/Editor/MovieSceneTools/Private/TrackEditors/TransformTrackEditor.cpp, строка 1362 · function

```
F3DTransformTrackEditor::ProcessKeyOperation::__anon6241ddfa0802(UMovieSceneTrack* Track, TArrayView<const UE::Sequencer::FKeySectionOperation> Operations)
```

Лямбда AST · строки 1362–1378

```
1361 Захват лямбды — [this, InKeyTime, &Operation, &InSequencer, OutResults]
1363 Объявляет — FGuid ObjectBinding = Track->FindObjectBindingGuid();
1364 Если (ObjectBinding.IsValid())
1366   Перебор — for (TWeakObjectPtr<> WeakObject : InSequencer.FindBoundObjects(ObjectBinding, InSequencer.GetFocusedTemplateID()))
1368     Если (UObject* Object = WeakObject.Get())
1370       Вызывает this->ProcessKeyOperation(Object, Operations, InSequencer, InKeyTime, OutResults)
1371       Завершает вызов без значения
1377 Вызывает FKeyOperation::ApplyOperations(InKeyTime, Operations, ObjectBinding, InSequencer, OutResults)
```

<a id="sym-1064958"></a>

## GetPreviousKey

Source/Editor/MovieSceneTools/Private/TrackEditors/TransformTrackEditor.cpp, строка 1383 · function

```
int32 GetPreviousKey(FMovieSceneDoubleChannel & Channel,FFrameNumber Time)
```

AST · строки 1383–1400

```
1385 Объявляет — TArray<FFrameNumber> KeyTimes;
1386 Объявляет — TArray<FKeyHandle> KeyHandles;
1388 Объявляет — TRange<FFrameNumber> Range;
1389 Вызывает Range.SetLowerBound(TRangeBound<FFrameNumber>::Open())
1390 Вызывает Range.SetUpperBound(TRangeBound<FFrameNumber>::Exclusive(Time))
1391 Вызывает Channel.GetData().GetKeys(Range, &KeyTimes, &KeyHandles)
1393 Если (KeyHandles.Num() <= 0)
1395   Возвращает INDEX_NONE
1398 Объявляет — int32 Index = Channel.GetData().GetIndex(KeyHandles[KeyHandles.Num() - 1]);
1399 Возвращает Index
```

<a id="sym-1064959"></a>

## F3DTransformTrackEditor::GetKeyedStatusInSection

Source/Editor/MovieSceneTools/Private/TrackEditors/TransformTrackEditor.cpp, строка 1402 · function

```
EPropertyKeyedStatus F3DTransformTrackEditor::GetKeyedStatusInSection(const UMovieScene3DTransformSection & Section,const TRange<FFrameNumber> & Range,EMovieSceneTransformChannel TransformChannel,TConstArrayView<int32> ChannelIndices) const
```

AST · строки 1402–1448

```
1404 Объявляет — EPropertyKeyedStatus SectionKeyedStatus = EPropertyKeyedStatus::NotKeyed;
1407 Если (!EnumHasAnyFlags(Section.GetMask().GetChannels(), TransformChannel))
1409   Возвращает SectionKeyedStatus
1412 Объявляет — int32 EmptyChannelCount = 0;
1414 Объявляет — FMovieSceneChannelProxy& ChannelProxy = Section.GetChannelProxy();
1415 Перебор — for (int32 ChannelIndex : ChannelIndices)
1417   Объявляет — FMovieSceneDoubleChannel* Channel = ChannelProxy.GetChannel<FMovieSceneDoubleChannel>(ChannelIndex);
1418   Если (!Channel)
1420     Переходит к следующей итерации — continue;
1423   Если (Channel->GetNumKeys() == 0)
1425     Операция — ++EmptyChannelCount
1426     Переходит к следующей итерации — continue;
1429   Записывает в SectionKeyedStatus значение FMath::Max(SectionKeyedStatus, EPropertyKeyedStatus::KeyedInOtherFrame)
1431   Объявляет — TArray<FFrameNumber> KeyTimes;
1432   Вызывает Channel->GetKeys(Range, &KeyTimes, nullptr)
1433   Если (KeyTimes.IsEmpty())
1435     Операция — ++EmptyChannelCount
1437   Иначе
1439     Записывает в SectionKeyedStatus значение FMath::Max(SectionKeyedStatus, EPropertyKeyedStatus::PartiallyKeyed)
1443 Если (EmptyChannelCount == 0 && SectionKeyedStatus == EPropertyKeyedStatus::PartiallyKeyed)
1445   Записывает в SectionKeyedStatus значение EPropertyKeyedStatus::KeyedInFrame
1447 Возвращает SectionKeyedStatus
```

<a id="sym-1064960"></a>

## F3DTransformTrackEditor::GetPropertyKeyedStatus

Source/Editor/MovieSceneTools/Private/TrackEditors/TransformTrackEditor.cpp, строка 1450 · function

```
EPropertyKeyedStatus F3DTransformTrackEditor::GetPropertyKeyedStatus(const IPropertyHandle & PropertyHandle,EMovieSceneTransformChannel TransformChannel) const
```

AST · строки 1450–1600

```
1452 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(F3DTransformTrackEditor::GetPropertyKeyedStatus)
1454 Объявляет — TSharedPtr<ISequencer> SequencerPtr = FMovieSceneTrackEditor::GetSequencer();
1455 Если (!SequencerPtr.IsValid())
1457   Возвращает EPropertyKeyedStatus::NotKeyed
1460 Объявляет — UMovieSceneSequence* Sequence = SequencerPtr->GetFocusedMovieSceneSequence();
1462 Объявляет — UMovieScene* MovieScene = Sequence ? Sequence->GetMovieScene() : nullptr;
1463 Если (!MovieScene)
1465   Возвращает EPropertyKeyedStatus::NotKeyed
1468 Объявляет — TArray<UObject*> OuterObjects;
1469 Вызывает PropertyHandle.GetOuterObjects(OuterObjects)
1470 Если (OuterObjects.IsEmpty())
1472   Возвращает EPropertyKeyedStatus::NotKeyed
1475 Объявляет — TSet<const UMovieScene3DTransformSection*> ProcessedSections;
1476 Вызывает ProcessedSections.Reserve(OuterObjects.Num())
1478 Объявляет — TArray<int32, TFixedAllocator<3>> ChannelIndices;
1479 Выбор ветви — switch (TransformChannel)
1481   Ветка EMovieSceneTransformChannel::Translation
1482     Записывает в ChannelIndices значение { 0, 1, 2 }
1483     Выходит из ближайшего цикла или switch — break;
1485   Ветка EMovieSceneTransformChannel::Rotation
1486     Записывает в ChannelIndices значение { 3, 4, 5 }
1487     Выходит из ближайшего цикла или switch — break;
1489   Ветка EMovieSceneTransformChannel::Scale
1490     Записывает в ChannelIndices значение { 6, 7, 8 }
1491     Выходит из ближайшего цикла или switch — break;
1494 Объявляет — const TRange<FFrameNumber> FrameRange = TRange<FFrameNumber>(SequencerPtr->GetLocalTime().Time.FrameNumber);
1496 Объявляет — EPropertyKeyedStatus KeyedStatus = EPropertyKeyedStatus::NotKeyed;
1500 Объявляет — TArray<const UMovieScene3DTransformTrack*> TransformTracksToCheck;
1501 Вызывает TransformTracksToCheck.Reserve(OuterObjects.Num())
1503 Перебор — for (UObject* Object : OuterObjects)
1505   Объявляет — USceneComponent* SceneComponent = Cast<USceneComponent>(Object);
1506   Если (!SceneComponent)
1508     Переходит к следующей итерации — continue;
1511   Объявляет — TArray<UMovieScene3DTransformTrack*> TransformTracks;
1513   Объявляет — constexpr bool bCreateHandleIfMissing = false;
1516   Объявляет — AActor* OwningActor = SceneComponent->GetOwner();
1517   Если (OwningActor && OwningActor->GetRootComponent() == SceneComponent)
1519     Объявляет — FGuid OwningActorHandle = SequencerPtr->GetHandleToObject(OwningActor, bCreateHandleIfMissing);
1520     Если (OwningActorHandle.IsValid())
1522       Вызывает TransformTracks.Add(MovieScene->FindTrack<UMovieScene3DTransformTrack>(OwningActorHandle, TransformPropertyName))
1526   Объявляет — FGuid SceneComponentHandle = SequencerPtr->GetHandleToObject(SceneComponent, bCreateHandleIfMissing);
1527   Если (SceneComponentHandle.IsValid())
1529     Вызывает TransformTracks.Add(MovieScene->FindTrack<UMovieScene3DTransformTrack>(SceneComponentHandle, TransformPropertyName))
1533   Перебор — for (UMovieScene3DTransformTrack* TransformTrack : TransformTracks)
1535     Если (!TransformTrack || TransformTrack->IsEmpty())
1537       Переходит к следующей итерации — continue;
1540     Объявляет — TArray<UMovieSceneSection*, TInlineAllocator<4>> Sections = TransformTrack->FindAllSections(FrameRange.GetLowerBoundValue());
1541     Перебор — for (const UMovieSceneSection* Section : Sections)
1543       Объявляет — const UMovieScene3DTransformSection* TransformSection = Cast<UMovieScene3DTransformSection>(Section);
1544       Если (!TransformSection)
1546         Переходит к следующей итерации — continue;
1549       Вызывает ProcessedSections.Add(TransformSection)
1551       Объявляет — EPropertyKeyedStatus NewKeyedStatus = GetKeyedStatusInSection(*TransformSection, FrameRange, TransformChannel, ChannelIndices);
1552       Записывает в KeyedStatus значение FMath::Max(KeyedStatus, NewKeyedStatus)
1555       Если (KeyedStatus == EPropertyKeyedStatus::KeyedInFrame)
1557         Возвращает KeyedStatus
1561     Если (KeyedStatus == EPropertyKeyedStatus::NotKeyed)
1563       Вызывает TransformTracksToCheck.Add(TransformTrack)
1570 Если (KeyedStatus == EPropertyKeyedStatus::NotKeyed)
1572   Перебор — for (const UMovieScene3DTransformTrack* TransformTrack : TransformTracksToCheck)
1574     Если (!TransformTrack)
1576       Переходит к следующей итерации — continue;
1579     Перебор — for (const UMovieSceneSection* Section : TransformTrack->GetAllSections())
1581       Объявляет — const UMovieScene3DTransformSection* TransformSection = Cast<UMovieScene3DTransformSection>(Section);
1584       Если (TransformSection && !ProcessedSections.Contains(TransformSection))
1586         Объявляет — EPropertyKeyedStatus NewKeyedStatus = GetKeyedStatusInSection(*TransformSection, FrameRange, TransformChannel, ChannelIndices);
1587         Записывает в KeyedStatus значение FMath::Max(KeyedStatus, NewKeyedStatus)
1590         Если (KeyedStatus >= EPropertyKeyedStatus::KeyedInOtherFrame)
1592           Возвращает KeyedStatus
1599 Возвращает KeyedStatus
```

<a id="sym-1064961"></a>

## F3DTransformTrackEditor::OnTransformPropertyChanged

Source/Editor/MovieSceneTools/Private/TrackEditors/TransformTrackEditor.cpp, строка 1602 · function

```
void F3DTransformTrackEditor::OnTransformPropertyChanged(const FPropertyChangedParams & PropertyChangedParams,EMovieSceneTransformChannel TransformChannel)
```

AST · строки 1602–1671

```
1605 Объявляет — USceneComponent* SceneComponent = MovieSceneHelpers::SceneComponentFromRuntimeObject(PropertyChangedParams.ObjectsThatChanged[0]);
1606 Если (!SceneComponent)
1608   Завершает вызов без значения
1611 Объявляет — UObject* ObjectToKey = SceneComponent;
1614 Объявляет — AActor* OwningActor = SceneComponent->GetOwner();
1615 Если (OwningActor && SceneComponent == OwningActor->GetRootComponent())
1617   Записывает в ObjectToKey значение OwningActor
1620 Объявляет — auto InitializeNewTrack = [](UMovieScene3DTransformTrack* NewTrack) { NewTrack->SetPropertyNameAndPath(TransformPropertyName, TransformPropertyName.ToString()); };
1625 Объявляет — auto GenerateKeys = [this, SceneComponent, TransformChannel](UMovieSceneSection* Section, FGeneratedTrackKeys& OutGeneratedKeys) { UMovieScene3DTransformSection* TransformSection = CastChecked<UMovieScene3DTransformSection>(Section); // Ensure that the Transform Channel is masked in EMovieSceneTransformChannel ExistingChannels = TransformSection->GetMask().GetChannels(); if (!EnumHasAnyFlags(ExistingChannels, TransformChannel)) { TransformSection->Modify(); TransformSection->SetMask(TransformSection->GetMask().GetChannels() | TransformChannel); } GetTransformKeys(TOptional<FTransformData>(), FTransformData(SceneComponent), TransformChannel, SceneComponent, Section, OutGeneratedKeys); };
1640 Объявляет — auto KeyProperty = [this, ObjectToKey, PropertyChangedParams, InitializeNewTrack, GenerateKeys, TransformChannel](FFrameNumber KeyTime) { FKeyPropertyResult KeyPropertyResult = this->AddKeysToObjects({ ObjectToKey }, KeyTime, PropertyChangedParams.KeyMode, UMovieScene3DTransformTrack::StaticClass(), TransformPropertyName, InitializeNewTrack, GenerateKeys); for (TWeakObjectPtr<UMovieSceneSection>& WeakSection : KeyPropertyResult.SectionsKeyed) { if (UMovieScene3DTransformSection* Section = Cast<UMovieScene3DTransformSection>(WeakSection.Get())) { FMovieSceneConstraintChannelHelper::CompensateIfNeeded(GetSequencer(), Section, KeyTime, true /*bCompPreviousTick*/); } } // For new sections created, mask so only the relevant transform channel appears for (TWeakObjectPtr<UMovieSceneSection>& WeakSection : KeyPropertyResult.SectionsCreated) { if (UMovieScene3DTransformSection* Section = Cast<UMovieScene3DTransformSection>(WeakSection.Get())) { Section->SetMask(TransformChannel); } } return KeyPropertyResult; };
1670 Вызывает AnimatablePropertyChanged(FOnKeyProperty::CreateLambda(KeyProperty))
```

<a id="sym-1064962"></a>

## F3DTransformTrackEditor::OnTransformPropertyChanged::__anon6241ddfa0902

Source/Editor/MovieSceneTools/Private/TrackEditors/TransformTrackEditor.cpp, строка 1621 · function

```
F3DTransformTrackEditor::OnTransformPropertyChanged::__anon6241ddfa0902(UMovieScene3DTransformTrack* NewTrack)
```

Лямбда AST · строки 1621–1623

```
1620 Захват лямбды — []
1622 Вызывает NewTrack->SetPropertyNameAndPath(TransformPropertyName, TransformPropertyName.ToString())
```

<a id="sym-1064963"></a>

## F3DTransformTrackEditor::OnTransformPropertyChanged::__anon6241ddfa0a02

Source/Editor/MovieSceneTools/Private/TrackEditors/TransformTrackEditor.cpp, строка 1626 · function

```
F3DTransformTrackEditor::OnTransformPropertyChanged::__anon6241ddfa0a02(UMovieSceneSection* Section, FGeneratedTrackKeys& OutGeneratedKeys)
```

Лямбда AST · строки 1626–1638

```
1625 Захват лямбды — [this, SceneComponent, TransformChannel]
1627 Объявляет — UMovieScene3DTransformSection* TransformSection = CastChecked<UMovieScene3DTransformSection>(Section);
1630 Объявляет — EMovieSceneTransformChannel ExistingChannels = TransformSection->GetMask().GetChannels();
1631 Если (!EnumHasAnyFlags(ExistingChannels, TransformChannel))
1633   Вызывает TransformSection->Modify()
1634   Вызывает TransformSection->SetMask(TransformSection->GetMask().GetChannels() | TransformChannel)
1637 Вызывает GetTransformKeys(TOptional<FTransformData>(), FTransformData(SceneComponent), TransformChannel, SceneComponent, Section, OutGeneratedKeys)
```

<a id="sym-1064964"></a>

## F3DTransformTrackEditor::OnTransformPropertyChanged::__anon6241ddfa0b02

Source/Editor/MovieSceneTools/Private/TrackEditors/TransformTrackEditor.cpp, строка 1641 · function

```
F3DTransformTrackEditor::OnTransformPropertyChanged::__anon6241ddfa0b02(FFrameNumber KeyTime)
```

Лямбда AST · строки 1641–1668

```
1640 Захват лямбды — [this, ObjectToKey, PropertyChangedParams, InitializeNewTrack, GenerateKeys, TransformChannel]
1642 Объявляет — FKeyPropertyResult KeyPropertyResult = this->AddKeysToObjects({ ObjectToKey }, KeyTime, PropertyChangedParams.KeyMode, UMovieScene3DTransformTrack::StaticClass(), TransformPropertyName, InitializeNewTrack, GenerateKeys);
1650 Перебор — for (TWeakObjectPtr<UMovieSceneSection>& WeakSection : KeyPropertyResult.SectionsKeyed)
1652   Если (UMovieScene3DTransformSection* Section = Cast<UMovieScene3DTransformSection>(WeakSection.Get()))
1654     Вызывает FMovieSceneConstraintChannelHelper::CompensateIfNeeded(GetSequencer(), Section, KeyTime, true /*bCompPreviousTick*/)
1659 Перебор — for (TWeakObjectPtr<UMovieSceneSection>& WeakSection : KeyPropertyResult.SectionsCreated)
1661   Если (UMovieScene3DTransformSection* Section = Cast<UMovieScene3DTransformSection>(WeakSection.Get()))
1663     Вызывает Section->SetMask(TransformChannel)
1667 Возвращает KeyPropertyResult
```

<a id="sym-1064965"></a>

## F3DTransformTrackEditor::ProcessKeyOperation

Source/Editor/MovieSceneTools/Private/TrackEditors/TransformTrackEditor.cpp, строка 1673 · function

```
void F3DTransformTrackEditor::ProcessKeyOperation(UObject * ObjectToKey,TArrayView<const UE::Sequencer::FKeySectionOperation> SectionsToKey,ISequencer & InSequencer,FFrameNumber KeyTime,TArray<UE::Sequencer::FAddKeyResult> * OutResults)
```

AST · строки 1673–1748

```
1675 Объявляет — using namespace UE::MovieScene;
1676 Объявляет — using namespace UE::Sequencer;
1678 Объявляет — USceneComponent* Component = MovieSceneHelpers::SceneComponentFromRuntimeObject(ObjectToKey);
1679 Если (!Component)
1681   Завершает вызов без значения
1684 Объявляет — FTransform CurrentTransform(Component->GetRelativeRotation(), Component->GetRelativeLocation(), Component->GetRelativeScale3D());
1686 Цикл — for (int32 Index = 0; Index < SectionsToKey.Num(); ++Index)
1688   Объявляет — FTransformData RecomposedTransform = RecomposeTransform(CurrentTransform, ObjectToKey, SectionsToKey[Index].Section->GetSectionObject());
1690   Перебор — for (TSharedPtr<IKeyArea> KeyArea : SectionsToKey[Index].KeyAreas)
1692     Объявляет — FMovieSceneChannelHandle Handle = KeyArea->GetChannel();
1693     Если (Handle.GetChannelTypeName() == FMovieSceneDoubleChannel::StaticStruct()->GetFName())
1695       Объявляет — FMovieSceneDoubleChannel* Channel = static_cast<FMovieSceneDoubleChannel*>(Handle.Get());
1697       Если (ensureAlwaysMsgf(Channel, TEXT("Channel: %s for Key Area %s does not exist. Keying may not function properly"), *Handle.GetChannelTypeName().ToString(), *KeyArea->GetName().ToString()))
1699         Объявляет — double Value = Handle.GetChannelIndex() == 0 ? RecomposedTransform.Translation[0] : Handle.GetChannelIndex() == 1 ? RecomposedTransform.Translation[1] : Handle.GetChannelIndex() == 2 ? RecomposedTransform.Translation[2] : Handle.GetChannelIndex() == 3 ? RecomposedTransform.Rotation.Roll : Handle.GetChannelIndex() == 4 ? RecomposedTransform.Rotation.Pitch : Handle.GetChannelIndex() == 5 ? RecomposedTransform.Rotation.Yaw : Handle.GetChannelIndex() == 6 ? RecomposedTransform.Scale[0] : Handle.GetChannelIndex() == 7 ? RecomposedTransform.Scale[1] : Handle.GetChannelIndex() == 8 ? RecomposedTransform.Scale[2] : 0.f;
1710         Если (KeyArea->GetName() == "Rotation.X" || KeyArea->GetName() == "Rotation.Y" || KeyArea->GetName() == "Rotation.Z")
1714           Объявляет — int32 PreviousKey = GetPreviousKey(*Channel, KeyTime);
1715           Если (PreviousKey != INDEX_NONE && PreviousKey < Channel->GetData().GetValues().Num())
1717             Объявляет — double OldValue = Channel->GetData().GetValues()[PreviousKey].Value;
1718             Записывает в Value значение UnwindChannel(OldValue, Value)
1722         Объявляет — EMovieSceneKeyInterpolation Interpolation = GetInterpolationMode(Channel, KeyTime, InSequencer.GetKeyInterpolation());
1723         Объявляет — FKeyHandle KeyHandle = AddKeyToChannel(Channel, KeyTime, Value, Interpolation);
1725         Если (OutResults)
1727           Объявляет — FAddKeyResult Result;
1728           Записывает в Result.KeyArea значение KeyArea
1729           Записывает в Result.KeyHandle значение KeyHandle
1730           Вызывает OutResults->Add(Result)
1734     Иначе
1736       Объявляет — FKeyHandle KeyHandle = KeyArea->AddOrUpdateKey(KeyTime, FGuid(), InSequencer);
1738       Если (OutResults)
1740         Объявляет — FAddKeyResult Result;
1741         Записывает в Result.KeyArea значение KeyArea
1742         Записывает в Result.KeyHandle значение KeyHandle
1743         Вызывает OutResults->Add(Result)
```

<a id="sym-1064966"></a>

## F3DTransformTrackEditor::MatchesContext

Source/Editor/MovieSceneTools/Private/TrackEditors/TransformTrackEditor.cpp, строка 1750 · function

```
bool F3DTransformTrackEditor::MatchesContext(const FTransactionContext & InContext,const TArray<TPair<UObject *,FTransactionObjectEvent>> & TransactionObjects) const
```

AST · строки 1750–1777

```
1752 Вызывает SectionsGettingUndone.SetNum(0)
1754 Объявляет — bool bGettingUndone = false;
1755 Перебор — for (const TPair<UObject*, FTransactionObjectEvent>& TransactionObjectPair : TransactionObjects)
1758   Объявляет — UObject* Object = TransactionObjectPair.Key;
1759   Цикл с условием — while (Object != nullptr)
1761     Объявляет — const UClass* ObjectClass = Object->GetClass();
1762     Если (ObjectClass && ObjectClass->IsChildOf(UMovieScene3DTransformSection::StaticClass()))
1764       Объявляет — UMovieScene3DTransformSection* Section = Cast< UMovieScene3DTransformSection>(Object);
1765       Если (Section)
1767         Вызывает SectionsGettingUndone.Add(Section)
1769       Записывает в bGettingUndone значение true
1770       Выходит из ближайшего цикла или switch — break;
1772     Записывает в Object значение Object->GetOuter()
1776 Возвращает bGettingUndone
```

<a id="sym-1064967"></a>

## F3DTransformTrackEditor::PostUndo

Source/Editor/MovieSceneTools/Private/TrackEditors/TransformTrackEditor.cpp, строка 1779 · function

```
void F3DTransformTrackEditor::PostUndo(bool bSuccess)
```

AST · строки 1779–1792

```
1781 Перебор — for (TWeakObjectPtr<UMovieScene3DTransformSection> &Section : SectionsGettingUndone)
1783   Если (Section.IsValid())
1785     Объявляет — TArray<FConstraintAndActiveChannel>& ConstraintChannels = Section->GetConstraintsChannels();
1786     Перебор — for (FConstraintAndActiveChannel& Channel : ConstraintChannels)
1788       Вызывает HandleOnConstraintAdded(Section.Get(), &(Channel.ActiveChannel))
```

<a id="sym-1064968"></a>

## F3DTransformTrackEditor::HandleOnConstraintAdded

Source/Editor/MovieSceneTools/Private/TrackEditors/TransformTrackEditor.cpp, строка 1794 · function

```
void F3DTransformTrackEditor::HandleOnConstraintAdded(IMovieSceneConstrainedSection * InSection,FMovieSceneConstraintChannel * InConstraintChannel)
```

AST · строки 1794–1863

```
1796 Если (!InConstraintChannel)
1798   Завершает вызов без значения
1801 Если (!FConstraintsManagerController::OnSceneComponentConstrained().IsBound())
1803   Записывает в OnSceneComponentConstrainedHandle значение FConstraintsManagerController::OnSceneComponentConstrained().AddLambda([](USceneComponent* InSceneComponent) { //only update gizmo if it or it's actor is seleced, otherwise can be wasteful GUnrealEd->UpdatePivotLocationForSelection(); AActor* Actor = InSceneComponent->GetTypedOuter<AActor>(); if (USelection* SelectedActors = GEditor->GetSelectedActors()) { if (SelectedActors->IsSelected(Actor)) { GUnrealEd->UpdatePivotLocationForSelection(); return; } } else if (USelection* SelectedComponents = GEditor->GetSelectedComponents()) { if (SelectedComponents->IsSelected(InSceneComponent)) { GUnrealEd->UpdatePivotLocationForSelection(); } } })
1828 Объявляет — UMovieScene3DTransformSection* Section = Cast<UMovieScene3DTransformSection>(InSection);
1829 Вызывает SectionsToClear.Add(Section)
1832 Если (!InConstraintChannel->OnKeyMovedEvent().IsBound())
1834   Вызывает InConstraintChannel->OnKeyMovedEvent().AddLambda([this, InSection]( FMovieSceneChannel* InChannel, const TArray<FKeyMoveEventItem>& InMovedItems) { const FMovieSceneConstraintChannel* ConstraintChannel = static_cast<FMovieSceneConstraintChannel*>(InChannel); HandleConstraintKeyMoved(InSection, ConstraintChannel, InMovedItems); })
1843 Если (!InConstraintChannel->OnKeyDeletedEvent().IsBound())
1845   Вызывает InConstraintChannel->OnKeyDeletedEvent().AddLambda([this, InSection]( FMovieSceneChannel* InChannel, const TArray<FKeyAddOrDeleteEventItem>& InDeletedItems) { const FMovieSceneConstraintChannel* ConstraintChannel = static_cast<FMovieSceneConstraintChannel*>(InChannel); HandleConstraintKeyDeleted(InSection, ConstraintChannel, InDeletedItems); })
1854 Если (InSection)
1856   Вызывает HandleConstraintRemoved(InSection)
1859 Если (!UTickableTransformConstraint::GetOnConstraintChanged().IsBoundToObject(this))
1861   Вызывает UTickableTransformConstraint::GetOnConstraintChanged().AddRaw(this, &F3DTransformTrackEditor::HandleConstraintPropertyChanged)
```

<a id="sym-1064969"></a>

## F3DTransformTrackEditor::HandleOnConstraintAdded::__anon6241ddfa0c02

Source/Editor/MovieSceneTools/Private/TrackEditors/TransformTrackEditor.cpp, строка 1805 · function

```
F3DTransformTrackEditor::HandleOnConstraintAdded::__anon6241ddfa0c02(USceneComponent* InSceneComponent)
```

Лямбда AST · строки 1805–1824

```
1804 Захват лямбды — []
1807 Вызывает GUnrealEd->UpdatePivotLocationForSelection()
1808 Объявляет — AActor* Actor = InSceneComponent->GetTypedOuter<AActor>();
1809 Если (USelection* SelectedActors = GEditor->GetSelectedActors())
1811   Если (SelectedActors->IsSelected(Actor))
1813     Вызывает GUnrealEd->UpdatePivotLocationForSelection()
1814     Завершает вызов без значения
1817 Иначе
1817   Если (USelection* SelectedComponents = GEditor->GetSelectedComponents())
1819     Если (SelectedComponents->IsSelected(InSceneComponent))
1821       Вызывает GUnrealEd->UpdatePivotLocationForSelection()
```

<a id="sym-1064970"></a>

## F3DTransformTrackEditor::HandleOnConstraintAdded::__anon6241ddfa0d02

Source/Editor/MovieSceneTools/Private/TrackEditors/TransformTrackEditor.cpp, строка 1836 · function

```
F3DTransformTrackEditor::HandleOnConstraintAdded::__anon6241ddfa0d02( FMovieSceneChannel* InChannel, const TArray<FKeyMoveEventItem>& InMovedItems)
```

Лямбда AST · строки 1836–1839

```
1834 Захват лямбды — [this, InSection]
1837 Объявляет — const FMovieSceneConstraintChannel* ConstraintChannel = static_cast<FMovieSceneConstraintChannel*>(InChannel);
1838 Вызывает HandleConstraintKeyMoved(InSection, ConstraintChannel, InMovedItems)
```

<a id="sym-1064971"></a>

## F3DTransformTrackEditor::HandleOnConstraintAdded::__anon6241ddfa0e02

Source/Editor/MovieSceneTools/Private/TrackEditors/TransformTrackEditor.cpp, строка 1847 · function

```
F3DTransformTrackEditor::HandleOnConstraintAdded::__anon6241ddfa0e02( FMovieSceneChannel* InChannel, const TArray<FKeyAddOrDeleteEventItem>& InDeletedItems)
```

Лямбда AST · строки 1847–1850

```
1845 Захват лямбды — [this, InSection]
1848 Объявляет — const FMovieSceneConstraintChannel* ConstraintChannel = static_cast<FMovieSceneConstraintChannel*>(InChannel);
1849 Вызывает HandleConstraintKeyDeleted(InSection, ConstraintChannel, InDeletedItems)
```

<a id="sym-1064972"></a>

## GetTickableTransformConstraint

Source/Editor/MovieSceneTools/Private/TrackEditors/TransformTrackEditor.cpp, строка 1865 · function

```
UTickableTransformConstraint * GetTickableTransformConstraint(IMovieSceneConstrainedSection * InSection,const FMovieSceneConstraintChannel * InConstraintChannel)
```

AST · строки 1865–1880

```
1867 Объявляет — UTickableTransformConstraint* Constraint = nullptr;
1869 Объявляет — TArray<FConstraintAndActiveChannel>& ConstraintChannels = InSection->GetConstraintsChannels();
1870 Объявляет — const int32 Index = ConstraintChannels.IndexOfByPredicate([InConstraintChannel](const FConstraintAndActiveChannel& InChannel) { return &(InChannel.ActiveChannel) == InConstraintChannel; });
1875 Если (Index != INDEX_NONE)
1877   Записывает в Constraint значение Cast<UTickableTransformConstraint>(ConstraintChannels[Index].GetConstraint().Get())
1879 Возвращает Constraint
```

<a id="sym-1064973"></a>

## GetTickableTransformConstraint::__anon6241ddfa0f02

Source/Editor/MovieSceneTools/Private/TrackEditors/TransformTrackEditor.cpp, строка 1871 · function

```
GetTickableTransformConstraint::__anon6241ddfa0f02(const FConstraintAndActiveChannel& InChannel)
```

Лямбда AST · строки 1871–1873

```
1870 Захват лямбды — [InConstraintChannel]
1872 Возвращает &(InChannel.ActiveChannel) == InConstraintChannel
```

<a id="sym-1064974"></a>

## F3DTransformTrackEditor::HandleConstraintKeyDeleted

Source/Editor/MovieSceneTools/Private/TrackEditors/TransformTrackEditor.cpp, строка 1882 · function

```
void F3DTransformTrackEditor::HandleConstraintKeyDeleted(IMovieSceneConstrainedSection * InSection,const FMovieSceneConstraintChannel * InConstraintChannel,const TArray<FKeyAddOrDeleteEventItem> & InDeletedItems) const
```

AST · строки 1882–1912

```
1885 Если (FMovieSceneConstraintChannelHelper::bDoNotCompensate)
1887   Завершает вызов без значения
1890 Если (!InConstraintChannel)
1892   Завершает вызов без значения
1894 Объявляет — UTickableTransformConstraint* Constraint = GetTickableTransformConstraint(InSection, InConstraintChannel);
1895 Если (!Constraint)
1897   Завершает вызов без значения
1900 Если (UTickableTransformConstraint* Constrain = GetTickableTransformConstraint(InSection,InConstraintChannel))
1902   Перебор — for (const FKeyAddOrDeleteEventItem& EventItem : InDeletedItems)
1904     Объявляет — UMovieSceneSection* Section = Cast<UMovieSceneSection>(InSection);
1905     Вызывает FMovieSceneConstraintChannelHelper::HandleConstraintKeyDeleted( Constraint, InConstraintChannel, GetSequencer(), Section, EventItem.Frame)
```

<a id="sym-1064975"></a>

## F3DTransformTrackEditor::HandleConstraintKeyMoved

Source/Editor/MovieSceneTools/Private/TrackEditors/TransformTrackEditor.cpp, строка 1914 · function

```
void F3DTransformTrackEditor::HandleConstraintKeyMoved(IMovieSceneConstrainedSection * InSection,const FMovieSceneConstraintChannel * InConstraintChannel,const TArray<FKeyMoveEventItem> & InMovedItems)
```

AST · строки 1914–1934

```
1917 Если (!InConstraintChannel)
1919   Завершает вызов без значения
1921 Объявляет — UTickableTransformConstraint* Constraint = GetTickableTransformConstraint(InSection, InConstraintChannel);
1922 Если (!Constraint)
1924   Завершает вызов без значения
1926 Объявляет — UMovieSceneSection* Section = Cast<UMovieSceneSection>(InSection);
1928 Перебор — for (const FKeyMoveEventItem& MoveEventItem : InMovedItems)
1930   Вызывает FMovieSceneConstraintChannelHelper::HandleConstraintKeyMoved( Constraint, InConstraintChannel, Section, MoveEventItem.Frame, MoveEventItem.NewFrame)
```

<a id="sym-1064976"></a>

## F3DTransformTrackEditor::HandleConstraintRemoved

Source/Editor/MovieSceneTools/Private/TrackEditors/TransformTrackEditor.cpp, строка 1936 · function

```
void F3DTransformTrackEditor::HandleConstraintRemoved(IMovieSceneConstrainedSection * InSection)
```

AST · строки 1936–2002

```
1938 Объявляет — UMovieScene3DTransformSection* Section = Cast<UMovieScene3DTransformSection>(InSection);
1939 Если (!Section)
1941   Завершает вызов без значения
1944 Если (!Section->OnConstraintRemovedHandle.IsValid())
1946   Записывает в Section->OnConstraintRemovedHandle значение FConstraintsManagerController::GetNotifyDelegate().AddLambda([WeakSection = MakeWeakObjectPtr(Section), this](EConstraintsManagerNotifyType InNotifyType, UObject *InObject) { switch (InNotifyType) { case EConstraintsManagerNotifyType::ConstraintAdded: break; case EConstraintsManagerNotifyType::ConstraintRemoved: case EConstraintsManagerNotifyType::ConstraintRemovedWithCompensation: { const UTickableConstraint* Constraint = Cast<UTickableConstraint>(InObject); UMovieScene3DTransformSection* Section = WeakSection.IsValid() ? WeakSection.Get() : nullptr; if (!IsValid(Constraint) || !Section) { return; } const FConstraintAndActiveChannel* ConstraintChannel = Section->GetConstraintChannel(Constraint->ConstraintID); if (!ConstraintChannel || ConstraintChannel->GetConstraint().Get() != Constraint) { return; } TSharedPtr<ISequencer> Sequencer = GetSequencer(); const bool bCompensate = (InNotifyType == EConstraintsManagerNotifyType::ConstraintRemovedWithCompensation); if (bCompensate && ConstraintChannel->GetConstraint().Get()) { FMovieSceneConstraintChannelHelper::HandleConstraintRemoved( ConstraintChannel->GetConstraint().Get(), &ConstraintChannel->ActiveChannel, Sequencer, Section); } Section->RemoveConstraintChannel(Constraint); if (Sequencer) { Sequencer->RecreateCurveEditor(); } } break; case EConstraintsManagerNotifyType::ManagerUpdated: if (UMovieScene3DTransformSection* Section = WeakSection.IsValid() ? WeakSection.Get() : nullptr) { Section->OnConstraintsChanged(); } break; case EConstraintsManagerNotifyType::GraphUpdated: break; } })
2000   Вызывает ConstraintHandlesToClear.Add(Section->OnConstraintRemovedHandle)
```

<a id="sym-1064977"></a>

## F3DTransformTrackEditor::HandleConstraintRemoved::__anon6241ddfa1002

Source/Editor/MovieSceneTools/Private/TrackEditors/TransformTrackEditor.cpp, строка 1948 · function

```
F3DTransformTrackEditor::HandleConstraintRemoved::__anon6241ddfa1002(EConstraintsManagerNotifyType InNotifyType, UObject *InObject)
```

Лямбда AST · строки 1948–1998

```
1947 Захват лямбды — [WeakSection = MakeWeakObjectPtr(Section), this]
1949 Выбор ветви — switch (InNotifyType)
1951   Ветка EConstraintsManagerNotifyType::ConstraintAdded
1952     Выходит из ближайшего цикла или switch — break;
1953   Ветка EConstraintsManagerNotifyType::ConstraintRemoved
1954   Ветка EConstraintsManagerNotifyType::ConstraintRemovedWithCompensation
1956     Объявляет — const UTickableConstraint* Constraint = Cast<UTickableConstraint>(InObject);
1957     Объявляет — UMovieScene3DTransformSection* Section = WeakSection.IsValid() ? WeakSection.Get() : nullptr;
1958     Если (!IsValid(Constraint) || !Section)
1960       Завершает вызов без значения
1963     Объявляет — const FConstraintAndActiveChannel* ConstraintChannel = Section->GetConstraintChannel(Constraint->ConstraintID);
1964     Если (!ConstraintChannel || ConstraintChannel->GetConstraint().Get() != Constraint)
1966       Завершает вызов без значения
1969     Объявляет — TSharedPtr<ISequencer> Sequencer = GetSequencer();
1971     Объявляет — const bool bCompensate = (InNotifyType == EConstraintsManagerNotifyType::ConstraintRemovedWithCompensation);
1972     Если (bCompensate && ConstraintChannel->GetConstraint().Get())
1974       Вызывает FMovieSceneConstraintChannelHelper::HandleConstraintRemoved( ConstraintChannel->GetConstraint().Get(), &ConstraintChannel->ActiveChannel, Sequencer, Section)
1981     Вызывает Section->RemoveConstraintChannel(Constraint)
1983     Если (Sequencer)
1985       Вызывает Sequencer->RecreateCurveEditor()
1988     Выходит из ближайшего цикла или switch — break;
1989   Ветка EConstraintsManagerNotifyType::ManagerUpdated
1990     Если (UMovieScene3DTransformSection* Section = WeakSection.IsValid() ? WeakSection.Get() : nullptr)
1992       Вызывает Section->OnConstraintsChanged()
1994     Выходит из ближайшего цикла или switch — break;
1995   Ветка EConstraintsManagerNotifyType::GraphUpdated
1996     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1064978"></a>

## F3DTransformTrackEditor::HandleConstraintPropertyChanged

Source/Editor/MovieSceneTools/Private/TrackEditors/TransformTrackEditor.cpp, строка 2004 · function

```
void F3DTransformTrackEditor::HandleConstraintPropertyChanged(UTickableTransformConstraint * InConstraint,const FPropertyChangedEvent & InPropertyChangedEvent) const
```

AST · строки 2004–2046

```
2006 Если (!IsValid(InConstraint))
2008   Завершает вызов без значения
2012 Объявляет — const UTransformableComponentHandle* Handle = Cast<UTransformableComponentHandle>(InConstraint->ChildTRSHandle);
2013 Если (!IsValid(Handle) || !Handle->IsValid())
2015   Завершает вызов без значения
2018 Объявляет — const FConstraintChannelInterfaceRegistry& InterfaceRegistry = FConstraintChannelInterfaceRegistry::Get();
2019 Объявляет — ITransformConstraintChannelInterface* Interface = InterfaceRegistry.FindConstraintChannelInterface(Handle->GetClass());
2020 Если (!Interface)
2022   Завершает вызов без значения
2025 Объявляет — UMovieSceneSection* Section = Interface->GetHandleConstraintSection(Handle, GetSequencer());
2026 Объявляет — IMovieSceneConstrainedSection* ConstraintSection = Cast<IMovieSceneConstrainedSection>(Section);
2027 Если (!ConstraintSection)
2029   Завершает вызов без значения
2033 Объявляет — const TArray<FConstraintAndActiveChannel>& ConstraintChannels = ConstraintSection->GetConstraintsChannels();
2034 Объявляет — const FConstraintAndActiveChannel* Channel = ConstraintChannels.FindByPredicate([InConstraint](const FConstraintAndActiveChannel& Channel) { return Channel.GetConstraint() == InConstraint; });
2039 Если (!Channel)
2041   Завершает вызов без значения
2044 Вызывает FMovieSceneConstraintChannelHelper::HandleConstraintPropertyChanged( InConstraint, Channel->ActiveChannel, InPropertyChangedEvent, GetSequencer(), Section)
```

<a id="sym-1064979"></a>

## F3DTransformTrackEditor::HandleConstraintPropertyChanged::__anon6241ddfa1102

Source/Editor/MovieSceneTools/Private/TrackEditors/TransformTrackEditor.cpp, строка 2035 · function

```
F3DTransformTrackEditor::HandleConstraintPropertyChanged::__anon6241ddfa1102(const FConstraintAndActiveChannel& Channel)
```

Лямбда AST · строки 2035–2037

```
2034 Захват лямбды — [InConstraint]
2036 Возвращает Channel.GetConstraint() == InConstraint
```

<a id="sym-1064980"></a>

## F3DTransformTrackEditor::ClearOutConstraintDelegates

Source/Editor/MovieSceneTools/Private/TrackEditors/TransformTrackEditor.cpp, строка 2048 · function

```
void F3DTransformTrackEditor::ClearOutConstraintDelegates()
```

AST · строки 2048–2082

```
2050 Перебор — for (FDelegateHandle& Handle : ConstraintHandlesToClear)
2052   Если (Handle.IsValid())
2054     Вызывает FConstraintsManagerController::GetNotifyDelegate().Remove(Handle)
2057 Вызывает ConstraintHandlesToClear.Reset()
2059 Перебор — for (TWeakObjectPtr<UMovieScene3DTransformSection>& Section : SectionsToClear)
2061   Если (IMovieSceneConstrainedSection* CRSection = Section.Get())
2064     Объявляет — TArray<FConstraintAndActiveChannel>& ConstraintChannels = CRSection->GetConstraintsChannels();
2065     Перебор — for (FConstraintAndActiveChannel& Channel : ConstraintChannels)
2067       Вызывает Channel.ActiveChannel.OnKeyMovedEvent().Clear()
2068       Вызывает Channel.ActiveChannel.OnKeyDeletedEvent().Clear()
2071     Если (CRSection->OnConstraintRemovedHandle.IsValid())
2073       Вызывает CRSection->OnConstraintRemovedHandle.Reset()
2076     Вызывает CRSection->ConstraintChannelAdded().RemoveAll(this)
2079 Вызывает SectionsToClear.Reset()
2081 Вызывает UTickableTransformConstraint::GetOnConstraintChanged().RemoveAll(this)
```

<a id="sym-1064981"></a>

## F3DTransformTrackEditor::F3DTransformTrackEditor

Source/Editor/MovieSceneTools/Private/TrackEditors/TransformTrackEditor.h, строка 41 · prototype

```
F3DTransformTrackEditor::F3DTransformTrackEditor(TSharedRef<ISequencer> InSequencer)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064912)

Комментарий исходника

```
Constructor

@param InSequencer	The sequencer instance to be used by this tool
```

<a id="sym-1064982"></a>

## F3DTransformTrackEditor::~F3DTransformTrackEditor

Source/Editor/MovieSceneTools/Private/TrackEditors/TransformTrackEditor.h, строка 44 · prototype

```
F3DTransformTrackEditor::~F3DTransformTrackEditor()
```

[Разбор связанной реализации](symbols-1065.md#sym-1064914)

Комментарий исходника

```
Virtual destructor.
```

<a id="sym-1064983"></a>

## F3DTransformTrackEditor::CreateTrackEditor

Source/Editor/MovieSceneTools/Private/TrackEditors/TransformTrackEditor.h, строка 52 · prototype

```
TSharedRef<ISequencerTrackEditor> F3DTransformTrackEditor::CreateTrackEditor(TSharedRef<ISequencer> OwningSequencer)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064916)

Комментарий исходника

```
Creates an instance of this class.  Called by a sequencer 

@param OwningSequencer The sequencer instance to be used by this tool
@return The new instance of this class
```

<a id="sym-1064984"></a>

## F3DTransformTrackEditor::GetDisplayName

Source/Editor/MovieSceneTools/Private/TrackEditors/TransformTrackEditor.h, строка 66 · prototype

```
FText F3DTransformTrackEditor::GetDisplayName() const
```

[Разбор связанной реализации](symbols-1065.md#sym-1064955)

Комментарий исходника

```
ISequencerTrackEditor interface
```

<a id="sym-1064985"></a>

## F3DTransformTrackEditor::ProcessKeyOperation

Source/Editor/MovieSceneTools/Private/TrackEditors/TransformTrackEditor.h, строка 67 · prototype

```
void F3DTransformTrackEditor::ProcessKeyOperation(FFrameNumber InKeyTime,const UE::Sequencer::FKeyOperation & Operation,ISequencer & InSequencer,TArray<UE::Sequencer::FAddKeyResult> * OutResults=nullptr)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064956)

<a id="sym-1064986"></a>

## F3DTransformTrackEditor::BuildObjectBindingColumnWidgets

Source/Editor/MovieSceneTools/Private/TrackEditors/TransformTrackEditor.h, строка 68 · prototype

```
void F3DTransformTrackEditor::BuildObjectBindingColumnWidgets(TFunctionRef<TSharedRef<SHorizontalBox> ()> GetEditBox,const UE::Sequencer::TViewModelPtr<UE::Sequencer::FObjectBindingModel> & ObjectBinding,const UE::Sequencer::FCreateOutlinerViewParams & InParams,const FName & InColumnName)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064933)

<a id="sym-1064987"></a>

## F3DTransformTrackEditor::BuildObjectBindingTrackMenu

Source/Editor/MovieSceneTools/Private/TrackEditors/TransformTrackEditor.h, строка 69 · prototype

```
void F3DTransformTrackEditor::BuildObjectBindingTrackMenu(FMenuBuilder & MenuBuilder,const TArray<FGuid> & ObjectBindinsg,const UClass * ObjectClass)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064934)

<a id="sym-1064988"></a>

## F3DTransformTrackEditor::MakeSectionInterface

Source/Editor/MovieSceneTools/Private/TrackEditors/TransformTrackEditor.h, строка 70 · prototype

```
TSharedRef<ISequencerSection> F3DTransformTrackEditor::MakeSectionInterface(UMovieSceneSection & SectionObject,UMovieSceneTrack & Track,FGuid ObjectBinding)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064922)

<a id="sym-1064989"></a>

## F3DTransformTrackEditor::OnRelease

Source/Editor/MovieSceneTools/Private/TrackEditors/TransformTrackEditor.h, строка 71 · prototype

```
void F3DTransformTrackEditor::OnRelease()
```

[Разбор связанной реализации](symbols-1065.md#sym-1064915)

<a id="sym-1064990"></a>

## F3DTransformTrackEditor::SupportsType

Source/Editor/MovieSceneTools/Private/TrackEditors/TransformTrackEditor.h, строка 72 · prototype

```
bool F3DTransformTrackEditor::SupportsType(TSubclassOf<UMovieSceneTrack> Type) const
```

[Разбор связанной реализации](symbols-1065.md#sym-1064917)

<a id="sym-1064991"></a>

## F3DTransformTrackEditor::BuildTrackContextMenu

Source/Editor/MovieSceneTools/Private/TrackEditors/TransformTrackEditor.h, строка 73 · prototype

```
void F3DTransformTrackEditor::BuildTrackContextMenu(FMenuBuilder & MenuBuilder,UMovieSceneTrack * Track)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064918)

<a id="sym-1064992"></a>

## F3DTransformTrackEditor::HasTransformKeyBindings

Source/Editor/MovieSceneTools/Private/TrackEditors/TransformTrackEditor.h, строка 74 · function

```
bool F3DTransformTrackEditor::HasTransformKeyBindings() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 74–74

```
74 Возвращает true
```

<a id="sym-1064993"></a>

## F3DTransformTrackEditor::CanAddTransformKeysForSelectedObjects

Source/Editor/MovieSceneTools/Private/TrackEditors/TransformTrackEditor.h, строка 75 · prototype

```
bool F3DTransformTrackEditor::CanAddTransformKeysForSelectedObjects() const
```

[Разбор связанной реализации](symbols-1065.md#sym-1064930)

<a id="sym-1064994"></a>

## F3DTransformTrackEditor::OnAddTransformKeysForSelectedObjects

Source/Editor/MovieSceneTools/Private/TrackEditors/TransformTrackEditor.h, строка 76 · prototype

```
void F3DTransformTrackEditor::OnAddTransformKeysForSelectedObjects(EMovieSceneTransformChannel Channel)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064931)

<a id="sym-1064995"></a>

## F3DTransformTrackEditor::OnDeleteTransformKeysForSelectedObjects

Source/Editor/MovieSceneTools/Private/TrackEditors/TransformTrackEditor.h, строка 77 · prototype

```
void F3DTransformTrackEditor::OnDeleteTransformKeysForSelectedObjects(EMovieSceneTransformChannel Channel)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064932)

<a id="sym-1064996"></a>

## F3DTransformTrackEditor::OnPreSaveWorld

Source/Editor/MovieSceneTools/Private/TrackEditors/TransformTrackEditor.h, строка 78 · prototype

```
void F3DTransformTrackEditor::OnPreSaveWorld(UWorld * World)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064928)

<a id="sym-1064997"></a>

## F3DTransformTrackEditor::OnPostSaveWorld

Source/Editor/MovieSceneTools/Private/TrackEditors/TransformTrackEditor.h, строка 79 · prototype

```
void F3DTransformTrackEditor::OnPostSaveWorld(UWorld * World)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064929)

<a id="sym-1064998"></a>

## F3DTransformTrackEditor::MatchesContext

Source/Editor/MovieSceneTools/Private/TrackEditors/TransformTrackEditor.h, строка 82 · prototype

```
bool F3DTransformTrackEditor::MatchesContext(const FTransactionContext & InContext,const TArray<TPair<UObject *,FTransactionObjectEvent>> & TransactionObjects) const
```

[Разбор связанной реализации](symbols-1065.md#sym-1064966)

Комментарий исходника

```
FEditorUndoClient Interface
```

<a id="sym-1064999"></a>

## F3DTransformTrackEditor::PostUndo

Source/Editor/MovieSceneTools/Private/TrackEditors/TransformTrackEditor.h, строка 83 · prototype

```
void F3DTransformTrackEditor::PostUndo(bool bSuccess)
```

[Разбор связанной реализации](symbols-1065.md#sym-1064967)

<a id="sym-1065000"></a>

## F3DTransformTrackEditor::PostRedo

Source/Editor/MovieSceneTools/Private/TrackEditors/TransformTrackEditor.h, строка 84 · function

```
void F3DTransformTrackEditor::PostRedo(bool bSuccess)
```

Передаёт управление PostUndo с аргументами bSuccess. Сам вызов записан как отдельная инструкция.

AST · строки 84–84

```
84 Вызывает PostUndo(bSuccess)
```

