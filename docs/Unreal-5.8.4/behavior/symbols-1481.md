# Записи 1480001–1481000

[По модулям](README.md) · [Предыдущий том](symbols-1480.md) · [Следующий том](symbols-1482.md)

<a id="sym-1480001"></a>

## UMovieScene3DTransformSection::GetConstraintsChannels

Source/Runtime/MovieSceneTracks/Public/Sections/MovieScene3DTransformSection.h, строка 359 · prototype

```
TArray<FConstraintAndActiveChannel> & UMovieScene3DTransformSection::GetConstraintsChannels()
```

[Разбор связанной реализации](symbols-1478.md#sym-1477686)

Комментарий исходника

```
Get a reference to the channels
```

<a id="sym-1480002"></a>

## UMovieScene3DTransformSection::GetConstraintsChannels

Source/Runtime/MovieSceneTracks/Public/Sections/MovieScene3DTransformSection.h, строка 364 · prototype

```
const TArray<FConstraintAndActiveChannel> & UMovieScene3DTransformSection::GetConstraintsChannels() const
```

[Разбор связанной реализации](symbols-1478.md#sym-1477687)

Комментарий исходника

```
Get a const reference to the channels
```

<a id="sym-1480003"></a>

## UMovieScene3DTransformSection::ReplaceConstraint

Source/Runtime/MovieSceneTracks/Public/Sections/MovieScene3DTransformSection.h, строка 369 · prototype

```
void UMovieScene3DTransformSection::ReplaceConstraint(const FName InConstraintName,UTickableConstraint * InConstraint)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477692)

Комментарий исходника

```
Replace the constraint with the specified name with the new one
```

<a id="sym-1480004"></a>

## UMovieScene3DTransformSection::OnConstraintsChanged

Source/Runtime/MovieSceneTracks/Public/Sections/MovieScene3DTransformSection.h, строка 374 · prototype

```
void UMovieScene3DTransformSection::OnConstraintsChanged()
```

[Разбор связанной реализации](symbols-1478.md#sym-1477701)

Комментарий исходника

```
Clear proxy if changed
```

<a id="sym-1480005"></a>

## UMovieScene3DTransformSection::GetShow3DTrajectory

Source/Runtime/MovieSceneTracks/Public/Sections/MovieScene3DTransformSection.h, строка 385 · function

```
EShow3DTrajectory UMovieScene3DTransformSection::GetShow3DTrajectory() const
```

AST · строки 385–385

```
385 Возвращает Show3DTrajectory
```

<a id="sym-1480006"></a>

## UMovieScene3DTransformSection::SetShow3DTrajectory

Source/Runtime/MovieSceneTracks/Public/Sections/MovieScene3DTransformSection.h, строка 390 · function

```
void UMovieScene3DTransformSection::SetShow3DTrajectory(EShow3DTrajectory InShow3DTrajectory)
```

Выполняет присваивание Show3DTrajectory из InShow3DTrajectory. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 390–390

```
390 Записывает в Show3DTrajectory значение InShow3DTrajectory
```

<a id="sym-1480007"></a>

## UMovieSceneActorReferenceSection::PostLoad

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneActorReferenceSection.h, строка 27 · prototype

```
void UMovieSceneActorReferenceSection::PostLoad()
```

[Разбор связанной реализации](symbols-1478.md#sym-1477706)

Комментарий исходника

```
~ UObject interface
```

<a id="sym-1480008"></a>

## UMovieSceneActorReferenceSection::OnBindingIDsUpdated

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneActorReferenceSection.h, строка 30 · prototype

```
void UMovieSceneActorReferenceSection::OnBindingIDsUpdated(const TMap<UE::MovieScene::FFixedObjectBindingID,UE::MovieScene::FFixedObjectBindingID> & OldFixedToNewFixedMap,FMovieSceneSequenceID LocalSequenceID,TSharedRef<UE::MovieScene::FSharedPlaybackState> SharedPlaybackState)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477707)

Комментарий исходника

```
~ UMovieSceneSection interface
```

<a id="sym-1480009"></a>

## UMovieSceneActorReferenceSection::GetActorReferenceData

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneActorReferenceSection.h, строка 32 · function

```
const FMovieSceneActorReferenceChannel & UMovieSceneActorReferenceSection::GetActorReferenceData() const
```

Границы Ctags · строки 32–32

```
32 Возвращает ActorReferenceData
```

<a id="sym-1480010"></a>

## UMovieSceneActorReferenceSection::ImportEntityImpl

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneActorReferenceSection.h, строка 37 · prototype

```
void UMovieSceneActorReferenceSection::ImportEntityImpl(UMovieSceneEntitySystemLinker * EntityLinker,const FEntityImportParams & Params,FImportedEntity * OutImportedEntity)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477708)

Комментарий исходника

```
IMovieSceneEntityProvider interface
```

<a id="sym-1480011"></a>

## UMovieSceneAudioSection::SetSound

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneAudioSection.h, строка 38 · prototype

```
void UMovieSceneAudioSection::SetSound(class USoundBase * InSound)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477750)

Комментарий исходника

```
Sets this section's sound
```

<a id="sym-1480012"></a>

## UMovieSceneAudioSection::GetSound

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneAudioSection.h, строка 42 · function

```
class:USoundBase * UMovieSceneAudioSection::GetSound() const
```

AST · строки 42–42

```
42 Возвращает Sound
```

<a id="sym-1480013"></a>

## UMovieSceneAudioSection::GetPlaybackSound

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneAudioSection.h, строка 46 · prototype

```
USoundBase * UMovieSceneAudioSection::GetPlaybackSound() const
```

[Разбор связанной реализации](symbols-1478.md#sym-1477723)

Комментарий исходника

```
Gets the sound that this section should use for playback, taking into account localization concerns
```

<a id="sym-1480014"></a>

## UMovieSceneAudioSection::SetStartOffset

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneAudioSection.h, строка 50 · function

```
void UMovieSceneAudioSection::SetStartOffset(FFrameNumber InStartOffset)
```

Выполняет присваивание StartFrameOffset из InStartOffset. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 50–50

```
50 Записывает в StartFrameOffset значение InStartOffset
```

<a id="sym-1480015"></a>

## UMovieSceneAudioSection::GetStartOffset

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneAudioSection.h, строка 54 · function

```
FFrameNumber UMovieSceneAudioSection::GetStartOffset() const
```

AST · строки 54–54

```
54 Возвращает StartFrameOffset
```

<a id="sym-1480016"></a>

## UMovieSceneAudioSection::GetSoundVolumeChannel

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneAudioSection.h, строка 61 · function

```
const FMovieSceneFloatChannel & UMovieSceneAudioSection::GetSoundVolumeChannel() const
```

Границы Ctags · строки 61–61

```
61 Возвращает SoundVolume
```

<a id="sym-1480017"></a>

## UMovieSceneAudioSection::GetPitchMultiplierChannel

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneAudioSection.h, строка 68 · function

```
const FMovieSceneFloatChannel & UMovieSceneAudioSection::GetPitchMultiplierChannel() const
```

Границы Ctags · строки 68–68

```
68 Возвращает PitchMultiplier
```

<a id="sym-1480018"></a>

## UMovieSceneAudioSection::GetSoundVolume

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneAudioSection.h, строка 76 · function

```
float UMovieSceneAudioSection::GetSoundVolume(FFrameTime InTime) const
```

AST · строки 76–81

```
78 Объявляет — float OutValue = 0.f;
79 Вызывает SoundVolume.Evaluate(InTime, OutValue)
80 Возвращает OutValue
```

<a id="sym-1480019"></a>

## UMovieSceneAudioSection::GetPitchMultiplier

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneAudioSection.h, строка 89 · function

```
float UMovieSceneAudioSection::GetPitchMultiplier(FFrameTime InTime) const
```

AST · строки 89–94

```
91 Объявляет — float OutValue = 0.f;
92 Вызывает PitchMultiplier.Evaluate(InTime, OutValue)
93 Возвращает OutValue
```

<a id="sym-1480020"></a>

## UMovieSceneAudioSection::GetLooping

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneAudioSection.h, строка 102 · function

```
bool UMovieSceneAudioSection::GetLooping() const
```

AST · строки 102–102

```
102 Возвращает bLooping
```

<a id="sym-1480021"></a>

## UMovieSceneAudioSection::SetLooping

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneAudioSection.h, строка 108 · prototype

```
void UMovieSceneAudioSection::SetLooping(bool bInLooping)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477728)

Комментарий исходника

```
Set whether the sound should be looped.
Note: Prefer SetRepeating(). Will be deprecated once the Sequencer.Audio.UseRepeating CVar is removed.
```

<a id="sym-1480022"></a>

## UMovieSceneAudioSection::SetRepeating

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneAudioSection.h, строка 112 · prototype

```
void UMovieSceneAudioSection::SetRepeating(bool bInRepeating)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477729)

Комментарий исходника

```
Set whether the sound should repeat
```

<a id="sym-1480023"></a>

## UMovieSceneAudioSection::IsRepeating

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneAudioSection.h, строка 115 · prototype

```
bool UMovieSceneAudioSection::IsRepeating() const
```

[Разбор связанной реализации](symbols-1478.md#sym-1477730)

Комментарий исходника

```
Returns true if this section should repeat: reads bRepeating when CVAR is on, bLooping when off
```

<a id="sym-1480024"></a>

## UMovieSceneAudioSection::IsSoundLoopingAsset

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneAudioSection.h, строка 118 · prototype

```
bool UMovieSceneAudioSection::IsSoundLoopingAsset() const
```

[Разбор связанной реализации](symbols-1478.md#sym-1477731)

Комментарий исходника

```
True if current sound is a natively looping asset (not one-shot)
```

<a id="sym-1480025"></a>

## UMovieSceneAudioSection::IsLoopingOrRepeating

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneAudioSection.h, строка 122 · prototype

```
bool UMovieSceneAudioSection::IsLoopingOrRepeating() const
```

[Разбор связанной реализации](symbols-1478.md#sym-1477732)

Комментарий исходника

```
True if playback should continue past the sound's natural duration (repeating one-shot or natively looping asset).
Handles CVar legacy fallback: returns bLooping when Sequencer.Audio.UseRepeating is off.
```

<a id="sym-1480026"></a>

## UMovieSceneAudioSection::GetPlayUntilFinished

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneAudioSection.h, строка 126 · function

```
bool UMovieSceneAudioSection::GetPlayUntilFinished() const
```

AST · строки 126–126

```
126 Возвращает bPlayUntilFinished
```

<a id="sym-1480027"></a>

## UMovieSceneAudioSection::IsPlayUntilFinishedActive

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneAudioSection.h, строка 129 · prototype

```
bool UMovieSceneAudioSection::IsPlayUntilFinishedActive() const
```

[Разбор связанной реализации](symbols-1478.md#sym-1477735)

Комментарий исходника

```
True only when PlayUntilFinished is both set on the section and globally enabled by the Sequencer.Audio.UsePlayUntilFinished CVar.
```

<a id="sym-1480028"></a>

## UMovieSceneAudioSection::SetPlayUntilFinished

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneAudioSection.h, строка 133 · prototype

```
void UMovieSceneAudioSection::SetPlayUntilFinished(bool bInPlayUntilFinished)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477736)

Комментарий исходника

```
Sets whether the section should play through the sound's full duration past its visual end.
```

<a id="sym-1480029"></a>

## UMovieSceneAudioSection::ComputeDeterministicSoundEndFrame

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneAudioSection.h, строка 140 · prototype

```
TOptional<FFrameNumber> UMovieSceneAudioSection::ComputeDeterministicSoundEndFrame() const
```

[Разбор связанной реализации](symbols-1478.md#sym-1477737)

Комментарий исходника

```
Returns the section frame at which a deterministic-duration one-shot sound naturally finishes,
accounting for StartFrameOffset. Returns unset for procedural, looping, or duration-unknown sounds,
or when the section has no start frame / no outer MovieScene.
```

<a id="sym-1480030"></a>

## UMovieSceneAudioSection::GetSuppressSubtitles

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneAudioSection.h, строка 146 · function

```
bool UMovieSceneAudioSection::GetSuppressSubtitles() const
```

AST · строки 146–146

```
146 Возвращает bSuppressSubtitles
```

<a id="sym-1480031"></a>

## UMovieSceneAudioSection::SetSuppressSubtitles

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneAudioSection.h, строка 150 · function

```
void UMovieSceneAudioSection::SetSuppressSubtitles(bool bInSuppressSubtitles)
```

Выполняет присваивание bSuppressSubtitles из bInSuppressSubtitles. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 150–150

```
150 Записывает в bSuppressSubtitles значение bInSuppressSubtitles
```

<a id="sym-1480032"></a>

## UMovieSceneAudioSection::GetOverrideAttenuation

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneAudioSection.h, строка 156 · function

```
bool UMovieSceneAudioSection::GetOverrideAttenuation() const
```

AST · строки 156–156

```
156 Возвращает bOverrideAttenuation
```

<a id="sym-1480033"></a>

## UMovieSceneAudioSection::SetOverrideAttenuation

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneAudioSection.h, строка 160 · function

```
void UMovieSceneAudioSection::SetOverrideAttenuation(bool bInOverrideAttenuation)
```

Выполняет присваивание bOverrideAttenuation из bInOverrideAttenuation. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 160–160

```
160 Записывает в bOverrideAttenuation значение bInOverrideAttenuation
```

<a id="sym-1480034"></a>

## UMovieSceneAudioSection::GetAttenuationSettings

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneAudioSection.h, строка 166 · function

```
USoundAttenuation * UMovieSceneAudioSection::GetAttenuationSettings() const
```

AST · строки 166–166

```
166 Возвращает AttenuationSettings
```

<a id="sym-1480035"></a>

## UMovieSceneAudioSection::SetAttenuationSettings

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneAudioSection.h, строка 170 · function

```
void UMovieSceneAudioSection::SetAttenuationSettings(USoundAttenuation * InAttenuationSettings)
```

Выполняет присваивание AttenuationSettings из InAttenuationSettings. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 170–170

```
170 Записывает в AttenuationSettings значение InAttenuationSettings
```

<a id="sym-1480036"></a>

## UMovieSceneAudioSection::GetAttachActorData

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneAudioSection.h, строка 175 · function

```
const FMovieSceneActorReferenceChannel & UMovieSceneAudioSection::GetAttachActorData() const
```

Границы Ctags · строки 175–175

```
175 Возвращает AttachActorData
```

<a id="sym-1480037"></a>

## UMovieSceneAudioSection::SetDefaultActorKey

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneAudioSection.h, строка 177 · prototype

```
void UMovieSceneAudioSection::SetDefaultActorKey(const FMovieSceneObjectBindingID & NewBinding)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477752)

<a id="sym-1480038"></a>

## UMovieSceneAudioSection::GetAttachComponent

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneAudioSection.h, строка 182 · prototype

```
USceneComponent * UMovieSceneAudioSection::GetAttachComponent(const AActor * InParentActor,const FMovieSceneActorReferenceKey & Key) const
```

[Разбор связанной реализации](symbols-1478.md#sym-1477753)

Комментарий исходника

```
@return The attach component given the bound actor and the actor attach key with the component and socket names
```

<a id="sym-1480039"></a>

## UMovieSceneAudioSection::Serialize

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneAudioSection.h, строка 185 · prototype

```
void UMovieSceneAudioSection::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477743)

Комментарий исходника

```
~UObject interface
```

<a id="sym-1480040"></a>

## UMovieSceneAudioSection::PostLoad

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneAudioSection.h, строка 186 · prototype

```
void UMovieSceneAudioSection::PostLoad()
```

[Разбор связанной реализации](symbols-1478.md#sym-1477744)

<a id="sym-1480041"></a>

## UMovieSceneAudioSection::PostEditChangeProperty

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneAudioSection.h, строка 188 · prototype

```
void UMovieSceneAudioSection::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477746)

<a id="sym-1480042"></a>

## UMovieSceneAudioSection::SetOnQueueSubtitles

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneAudioSection.h, строка 192 · function

```
void UMovieSceneAudioSection::SetOnQueueSubtitles(const FOnQueueSubtitles & InOnQueueSubtitles)
```

Выполняет присваивание OnQueueSubtitles из InOnQueueSubtitles. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 192–195

```
194 Записывает в OnQueueSubtitles значение InOnQueueSubtitles
```

<a id="sym-1480043"></a>

## UMovieSceneAudioSection::GetOnQueueSubtitles

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneAudioSection.h, строка 198 · function

```
const FOnQueueSubtitles & UMovieSceneAudioSection::GetOnQueueSubtitles() const
```

Границы Ctags · строки 198–201

```
200 Возвращает OnQueueSubtitles
```

<a id="sym-1480044"></a>

## UMovieSceneAudioSection::SetOnAudioFinished

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneAudioSection.h, строка 204 · function

```
void UMovieSceneAudioSection::SetOnAudioFinished(const FOnAudioFinished & InOnAudioFinished)
```

Выполняет присваивание OnAudioFinished из InOnAudioFinished. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 204–207

```
206 Записывает в OnAudioFinished значение InOnAudioFinished
```

<a id="sym-1480045"></a>

## UMovieSceneAudioSection::GetOnAudioFinished

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneAudioSection.h, строка 210 · function

```
const FOnAudioFinished & UMovieSceneAudioSection::GetOnAudioFinished() const
```

Границы Ctags · строки 210–213

```
212 Возвращает OnAudioFinished
```

<a id="sym-1480046"></a>

## UMovieSceneAudioSection::SetOnAudioPlaybackPercent

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneAudioSection.h, строка 215 · function

```
void UMovieSceneAudioSection::SetOnAudioPlaybackPercent(const FOnAudioPlaybackPercent & InOnAudioPlaybackPercent)
```

Выполняет присваивание OnAudioPlaybackPercent из InOnAudioPlaybackPercent. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 215–218

```
217 Записывает в OnAudioPlaybackPercent значение InOnAudioPlaybackPercent
```

<a id="sym-1480047"></a>

## UMovieSceneAudioSection::GetOnAudioPlaybackPercent

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneAudioSection.h, строка 220 · function

```
const FOnAudioPlaybackPercent & UMovieSceneAudioSection::GetOnAudioPlaybackPercent() const
```

Границы Ctags · строки 220–223

```
222 Возвращает OnAudioPlaybackPercent
```

<a id="sym-1480048"></a>

## UMovieSceneAudioSection::ForEachInput

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneAudioSection.h, строка 226 · function

```
void UMovieSceneAudioSection::ForEachInput(TFunction<void (FName,const FMovieSceneBoolChannel &)> InFunction) const
```

Передаёт управление ForEachInternal с аргументами InFunction, Inputs_Bool. Сам вызов записан как отдельная инструкция.

AST · строки 226–226

```
226 Вызывает ForEachInternal(InFunction, Inputs_Bool)
```

<a id="sym-1480049"></a>

## UMovieSceneAudioSection::ForEachInput

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneAudioSection.h, строка 227 · function

```
void UMovieSceneAudioSection::ForEachInput(TFunction<void (FName,const FMovieSceneStringChannel &)> InFunction) const
```

Передаёт управление ForEachInternal с аргументами InFunction, Inputs_String. Сам вызов записан как отдельная инструкция.

AST · строки 227–227

```
227 Вызывает ForEachInternal(InFunction, Inputs_String)
```

<a id="sym-1480050"></a>

## UMovieSceneAudioSection::ForEachInput

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneAudioSection.h, строка 228 · function

```
void UMovieSceneAudioSection::ForEachInput(TFunction<void (FName,const FMovieSceneIntegerChannel &)> InFunction) const
```

Передаёт управление ForEachInternal с аргументами InFunction, Inputs_Int. Сам вызов записан как отдельная инструкция.

AST · строки 228–228

```
228 Вызывает ForEachInternal(InFunction, Inputs_Int)
```

<a id="sym-1480051"></a>

## UMovieSceneAudioSection::ForEachInput

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneAudioSection.h, строка 229 · function

```
void UMovieSceneAudioSection::ForEachInput(TFunction<void (FName,const FMovieSceneFloatChannel &)> InFunction) const
```

Передаёт управление ForEachInternal с аргументами InFunction, Inputs_Float. Сам вызов записан как отдельная инструкция.

AST · строки 229–229

```
229 Вызывает ForEachInternal(InFunction, Inputs_Float)
```

<a id="sym-1480052"></a>

## UMovieSceneAudioSection::ForEachInput

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneAudioSection.h, строка 230 · function

```
void UMovieSceneAudioSection::ForEachInput(TFunction<void (FName,const FMovieSceneAudioTriggerChannel &)> InFunction) const
```

Передаёт управление ForEachInternal с аргументами InFunction, Inputs_Trigger. Сам вызов записан как отдельная инструкция.

AST · строки 230–230

```
230 Вызывает ForEachInternal(InFunction, Inputs_Trigger)
```

<a id="sym-1480053"></a>

## UMovieSceneAudioSection::GetAutoSizeRange

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneAudioSection.h, строка 235 · prototype

```
TOptional<TRange<FFrameNumber>> UMovieSceneAudioSection::GetAutoSizeRange() const
```

[Разбор связанной реализации](symbols-1478.md#sym-1477747)

Комментарий исходника

```
~ UMovieSceneSection interface
```

<a id="sym-1480054"></a>

## UMovieSceneAudioSection::TrimSection

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneAudioSection.h, строка 236 · prototype

```
void UMovieSceneAudioSection::TrimSection(FQualifiedFrameTime TrimTime,bool bTrimLeft,bool bDeleteKeys)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477748)

<a id="sym-1480055"></a>

## UMovieSceneAudioSection::SplitSection

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneAudioSection.h, строка 237 · prototype

```
UMovieSceneSection * UMovieSceneAudioSection::SplitSection(FQualifiedFrameTime SplitTime,bool bDeleteKeys)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477749)

<a id="sym-1480056"></a>

## UMovieSceneAudioSection::GetOffsetTime

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneAudioSection.h, строка 238 · prototype

```
TOptional<FFrameTime> UMovieSceneAudioSection::GetOffsetTime() const
```

[Разбор связанной реализации](symbols-1478.md#sym-1477741)

<a id="sym-1480057"></a>

## UMovieSceneAudioSection::MigrateFrameTimes

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneAudioSection.h, строка 239 · prototype

```
void UMovieSceneAudioSection::MigrateFrameTimes(FFrameRate SourceRate,FFrameRate DestinationRate)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477742)

<a id="sym-1480058"></a>

## UMovieSceneAudioSection::CacheChannelProxy

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneAudioSection.h, строка 240 · prototype

```
EMovieSceneChannelProxyType UMovieSceneAudioSection::CacheChannelProxy()
```

[Разбор связанной реализации](symbols-1478.md#sym-1477722)

<a id="sym-1480059"></a>

## UMovieSceneAudioSection::GetSourceObject

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneAudioSection.h, строка 241 · prototype

```
UObject * UMovieSceneAudioSection::GetSourceObject() const
```

[Разбор связанной реализации](symbols-1478.md#sym-1477726)

<a id="sym-1480060"></a>

## UMovieSceneAudioSection::PopulateEvaluationFieldImpl

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneAudioSection.h, строка 244 · prototype

```
bool UMovieSceneAudioSection::PopulateEvaluationFieldImpl(const TRange<FFrameNumber> & EffectiveRange,const FMovieSceneEvaluationFieldEntityMetaData & InMetaData,FMovieSceneEntityComponentFieldBuilder * OutFieldBuilder)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477754)

Комментарий исходника

```
~ IMovieSceneEntityProvider interface
```

<a id="sym-1480061"></a>

## UMovieSceneAudioSection::ImportEntityImpl

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneAudioSection.h, строка 245 · prototype

```
void UMovieSceneAudioSection::ImportEntityImpl(UMovieSceneEntitySystemLinker * EntityLinker,const FEntityImportParams & Params,FImportedEntity * OutImportedEntity)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477755)

<a id="sym-1480062"></a>

## UMovieSceneAudioSection::PopulateInitialAnchors

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneAudioSection.h, строка 248 · prototype

```
void UMovieSceneAudioSection::PopulateInitialAnchors(TMap<FGuid,FMovieSceneScalingAnchor> & OutAnchors)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477724)

Комментарий исходника

```
~ IMovieSceneScalingDriver interface
```

<a id="sym-1480063"></a>

## UMovieSceneAudioSection::PopulateAnchors

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneAudioSection.h, строка 249 · prototype

```
void UMovieSceneAudioSection::PopulateAnchors(TMap<FGuid,FMovieSceneScalingAnchor> & OutAnchors)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477725)

<a id="sym-1480064"></a>

## UMovieSceneAudioSection::OnUseRepeatingCVarChanged

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneAudioSection.h, строка 252 · prototype

```
void UMovieSceneAudioSection::OnUseRepeatingCVarChanged(IConsoleVariable * Variable)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477709)

Комментарий исходника

```
CVar change callback -- updates all existing audio sections when Sequencer.Audio.UseRepeating changes.
```

<a id="sym-1480065"></a>

## UMovieSceneAudioSection::OnUsePlayUntilFinishedCVarChanged

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneAudioSection.h, строка 255 · prototype

```
void UMovieSceneAudioSection::OnUsePlayUntilFinishedCVarChanged(IConsoleVariable * Variable)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477711)

Комментарий исходника

```
CVar change callback -- hides/shows the When Finished UI on existing sections when Sequencer.Audio.UsePlayUntilFinished flips.
```

<a id="sym-1480066"></a>

## UMovieSceneAudioSection::ForEachInternal

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneAudioSection.h, строка 260 · function

```
void UMovieSceneAudioSection::ForEachInternal(ForEachFunction InFunction,const TMap<FName,ChannelType> & InMapToIterate)
```

AST · строки 260–266

```
262 Перебор — for (auto& Item : InMapToIterate)
264   Вызывает InFunction(Item.Key, Item.Value)
```

<a id="sym-1480067"></a>

## UMovieSceneAudioSection::SetupSoundInputParameters

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneAudioSection.h, строка 268 · prototype

```
void UMovieSceneAudioSection::SetupSoundInputParameters(USoundBase * InSoundBase)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477727)

<a id="sym-1480068"></a>

## UMovieSceneAudioSection::IsRepeatingCVarEnabled

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneAudioSection.h, строка 272 · prototype

```
bool UMovieSceneAudioSection::IsRepeatingCVarEnabled()
```

[Разбор связанной реализации](symbols-1478.md#sym-1477733)

Комментарий исходника

```
Reflects Sequencer.Audio.UseRepeating for EditCondition visibility of bLooping/bRepeating.
```

<a id="sym-1480069"></a>

## UMovieSceneAudioSection::IsPlayUntilFinishedEditable

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneAudioSection.h, строка 279 · prototype

```
bool UMovieSceneAudioSection::IsPlayUntilFinishedEditable() const
```

[Разбор связанной реализации](symbols-1478.md#sym-1477734)

Комментарий исходника

```
Reflects Sequencer.Audio.UsePlayUntilFinished AND the sound being one-shot (and not a branching SoundCue).
Used as the EditCondition for the bPlayUntilFinished UPROPERTY so the checkbox greys out when PUF can't apply.
```

<a id="sym-1480070"></a>

## UMovieSceneAudioSection::UpdateCompletionMode

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneAudioSection.h, строка 282 · prototype

```
void UMovieSceneAudioSection::UpdateCompletionMode()
```

[Разбор связанной реализации](symbols-1478.md#sym-1477738)

Комментарий исходника

```
Updates completion mode in response to looping state changes.
```

<a id="sym-1480071"></a>

## UMovieSceneAudioSection::RefreshPlayUntilFinishedCompatibilityAndMigrate

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneAudioSection.h, строка 285 · prototype

```
void UMovieSceneAudioSection::RefreshPlayUntilFinishedCompatibilityAndMigrate()
```

[Разбор связанной реализации](symbols-1478.md#sym-1477739)

Комментарий исходника

```
Refreshes the cached Play Until Finished compatibility flag and migrates legacy KeepState sections to bPlayUntilFinished on first load.
```

<a id="sym-1480072"></a>

## UMovieSceneAudioSection::ComputePlayUntilFinishedRange

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneAudioSection.h, строка 288 · prototype

```
TRange<FFrameNumber> UMovieSceneAudioSection::ComputePlayUntilFinishedRange() const
```

[Разбор связанной реализации](symbols-1478.md#sym-1477740)

Комментарий исходника

```
Computes the (potentially extended) evaluation range for Play Until Finished.
```

<a id="sym-1480073"></a>

## UMovieSceneAudioSection::SetSoundInternal

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneAudioSection.h, строка 290 · prototype

```
void UMovieSceneAudioSection::SetSoundInternal(class USoundBase * InSound,const bool bInvalidateChannelProxy,const bool bSoundChanged)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477751)

<a id="sym-1480074"></a>

## FMovieSceneBaseCacheParams::FMovieSceneBaseCacheParams

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneBaseCacheSection.h, строка 17 · prototype

```
FMovieSceneBaseCacheParams::FMovieSceneBaseCacheParams()
```

[Разбор связанной реализации](symbols-1478.md#sym-1477756)

Комментарий исходника

```
Constructor/Destructor
```

<a id="sym-1480075"></a>

## FMovieSceneBaseCacheParams::~FMovieSceneBaseCacheParams

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneBaseCacheSection.h, строка 18 · prototype

```
FMovieSceneBaseCacheParams::~FMovieSceneBaseCacheParams()
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1480076"></a>

## FMovieSceneBaseCacheParams::GetSequenceLength

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneBaseCacheSection.h, строка 21 · function

```
float FMovieSceneBaseCacheParams::GetSequenceLength() const
```

AST · строки 21–21

```
21 Возвращает 0.0f
```

<a id="sym-1480077"></a>

## UMovieSceneBaseCacheSection::MapTimeToAnimation

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneBaseCacheSection.h, строка 58 · prototype

```
float UMovieSceneBaseCacheSection::MapTimeToAnimation(float ComponentDuration,FFrameTime InPosition,FFrameRate InTickResolution) const
```

[Разбор связанной реализации](symbols-1478.md#sym-1477763)

Комментарий исходника

```
Get Frame Time as Animation Time
```

<a id="sym-1480078"></a>

## UMovieSceneBaseCacheSection::GetAutoSizeRange

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneBaseCacheSection.h, строка 59 · prototype

```
TOptional<TRange<FFrameNumber>> UMovieSceneBaseCacheSection::GetAutoSizeRange() const
```

[Разбор связанной реализации](symbols-1478.md#sym-1477759)

<a id="sym-1480079"></a>

## UMovieSceneBaseCacheSection::TrimSection

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneBaseCacheSection.h, строка 63 · prototype

```
void UMovieSceneBaseCacheSection::TrimSection(FQualifiedFrameTime TrimTime,bool bTrimLeft,bool bDeleteKeys)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477760)

Комментарий исходника

```
~ UMovieSceneSection interface
```

<a id="sym-1480080"></a>

## UMovieSceneBaseCacheSection::SplitSection

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneBaseCacheSection.h, строка 64 · prototype

```
UMovieSceneSection * UMovieSceneBaseCacheSection::SplitSection(FQualifiedFrameTime SplitTime,bool bDeleteKeys)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477761)

<a id="sym-1480081"></a>

## UMovieSceneBaseCacheSection::GetSnapTimes

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneBaseCacheSection.h, строка 65 · prototype

```
void UMovieSceneBaseCacheSection::GetSnapTimes(TArray<FFrameNumber> & OutSnapTimes,bool bGetSectionBorders) const
```

[Разбор связанной реализации](symbols-1478.md#sym-1477762)

<a id="sym-1480082"></a>

## UMovieSceneBaseCacheSection::GetOffsetTime

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneBaseCacheSection.h, строка 66 · prototype

```
TOptional<FFrameTime> UMovieSceneBaseCacheSection::GetOffsetTime() const
```

[Разбор связанной реализации](symbols-1478.md#sym-1477758)

<a id="sym-1480083"></a>

## UMovieSceneBaseCacheSection::InitializePlayRate

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneBaseCacheSection.h, строка 69 · prototype

```
void UMovieSceneBaseCacheSection::InitializePlayRate()
```

[Разбор связанной реализации](symbols-1478.md#sym-1477766)

<a id="sym-1480084"></a>

## UMovieSceneBaseCacheSection::PreEditChange

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneBaseCacheSection.h, строка 72 · prototype

```
void UMovieSceneBaseCacheSection::PreEditChange(FProperty * PropertyAboutToChange)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477764)

<a id="sym-1480085"></a>

## UMovieSceneBaseCacheSection::PostEditChangeProperty

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneBaseCacheSection.h, строка 73 · prototype

```
void UMovieSceneBaseCacheSection::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477765)

<a id="sym-1480086"></a>

## UMovieSceneByteSection::ImportEntityImpl

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneByteSection.h, строка 31 · prototype

```
void UMovieSceneByteSection::ImportEntityImpl(UMovieSceneEntitySystemLinker * EntityLinker,const FEntityImportParams & Params,FImportedEntity * OutImportedEntity)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477769)

Комментарий исходника

```
~ IMovieSceneEntityProvider interface
```

<a id="sym-1480087"></a>

## UMovieSceneByteSection::PopulateEvaluationFieldImpl

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneByteSection.h, строка 32 · prototype

```
bool UMovieSceneByteSection::PopulateEvaluationFieldImpl(const TRange<FFrameNumber> & EffectiveRange,const FMovieSceneEvaluationFieldEntityMetaData & InMetaData,FMovieSceneEntityComponentFieldBuilder * OutFieldBuilder)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477768)

<a id="sym-1480088"></a>

## FMovieSceneCVarOverrides::SetFromString

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneCVarSection.h, строка 42 · prototype

```
void FMovieSceneCVarOverrides::SetFromString(const FString & InString)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477770)

<a id="sym-1480089"></a>

## FMovieSceneCVarOverrides::GetString

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneCVarSection.h, строка 44 · prototype

```
void FMovieSceneCVarOverrides::GetString(TStringBuilder<256> & OutBuilder) const
```

[Разбор связанной реализации](symbols-1478.md#sym-1477771)

<a id="sym-1480090"></a>

## FMovieSceneCVarOverrides::GetString

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneCVarSection.h, строка 45 · prototype

```
FString FMovieSceneCVarOverrides::GetString() const
```

[Разбор связанной реализации](symbols-1478.md#sym-1477772)

<a id="sym-1480091"></a>

## UMovieSceneCVarSection::UMovieSceneCVarSection

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneCVarSection.h, строка 64 · prototype

```
UMovieSceneCVarSection::UMovieSceneCVarSection(const FObjectInitializer & Init)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477773)

Комментарий исходника

```
Constructs a new console variable section
```

<a id="sym-1480092"></a>

## UMovieSceneCVarSection::SetFromString

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneCVarSection.h, строка 67 · prototype

```
void UMovieSceneCVarSection::SetFromString(const FString & InString)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477775)

<a id="sym-1480093"></a>

## UMovieSceneCVarSection::GetString

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneCVarSection.h, строка 70 · prototype

```
FString UMovieSceneCVarSection::GetString() const
```

[Разбор связанной реализации](symbols-1478.md#sym-1477776)

<a id="sym-1480094"></a>

## UMovieSceneCVarSection::ImportEntityImpl

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneCVarSection.h, строка 74 · prototype

```
void UMovieSceneCVarSection::ImportEntityImpl(UMovieSceneEntitySystemLinker * EntityLinker,const FEntityImportParams & Params,FImportedEntity * OutImportedEntity)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477774)

<a id="sym-1480095"></a>

## UMovieSceneCameraCutSection::UMovieSceneCameraCutSection

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneCameraCutSection.h, строка 32 · prototype

```
UMovieSceneCameraCutSection::UMovieSceneCameraCutSection(const FObjectInitializer & Init)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477777)

Комментарий исходника

```
Constructs a new camera cut section
```

<a id="sym-1480096"></a>

## UMovieSceneCameraCutSection::SetCameraGuid

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneCameraCutSection.h, строка 35 · function

```
void UMovieSceneCameraCutSection::SetCameraGuid(const FGuid & InGuid)
```

AST · строки 35–38

```
37 Вызывает SetCameraBindingID(UE::MovieScene::FRelativeObjectBindingID(InGuid))
```

<a id="sym-1480097"></a>

## UMovieSceneCameraCutSection::GetCameraBindingID

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneCameraCutSection.h, строка 42 · function

```
const FMovieSceneObjectBindingID & UMovieSceneCameraCutSection::GetCameraBindingID() const
```

Границы Ctags · строки 42–45

```
44 Возвращает CameraBindingID
```

<a id="sym-1480098"></a>

## UMovieSceneCameraCutSection::SetCameraBindingID

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneCameraCutSection.h, строка 49 · function

```
void UMovieSceneCameraCutSection::SetCameraBindingID(const FMovieSceneObjectBindingID & InCameraBindingID)
```

Выполняет присваивание CameraBindingID из InCameraBindingID. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 49–52

```
51 Записывает в CameraBindingID значение InCameraBindingID
```

<a id="sym-1480099"></a>

## UMovieSceneCameraCutSection::OnBindingIDsUpdated

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneCameraCutSection.h, строка 55 · prototype

```
void UMovieSceneCameraCutSection::OnBindingIDsUpdated(const TMap<UE::MovieScene::FFixedObjectBindingID,UE::MovieScene::FFixedObjectBindingID> & OldFixedToNewFixedMap,FMovieSceneSequenceID LocalSequenceID,TSharedRef<UE::MovieScene::FSharedPlaybackState> SharedPlaybackState)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477778)

Комментарий исходника

```
~ UMovieSceneSection interface
```

<a id="sym-1480100"></a>

## UMovieSceneCameraCutSection::GetReferencedBindings

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneCameraCutSection.h, строка 56 · prototype

```
void UMovieSceneCameraCutSection::GetReferencedBindings(TArray<FGuid> & OutBindings)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477779)

<a id="sym-1480101"></a>

## UMovieSceneCameraCutSection::PostLoad

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneCameraCutSection.h, строка 59 · prototype

```
void UMovieSceneCameraCutSection::PostLoad()
```

[Разбор связанной реализации](symbols-1478.md#sym-1477780)

Комментарий исходника

```
~UObject interface
```

<a id="sym-1480102"></a>

## UMovieSceneCameraCutSection::GetFirstCamera

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneCameraCutSection.h, строка 69 · prototype

```
UCameraComponent * UMovieSceneCameraCutSection::GetFirstCamera(IMovieScenePlayer & Player,FMovieSceneSequenceID SequenceID) const
```

[Разбор связанной реализации](symbols-1478.md#sym-1477781)

Комментарий исходника

```
Resolve a camera component for this cut section from the specified player and sequence ID

@param Player     The sequence player to use to resolve the object binding for this camera
@param SequenceID The sequence ID for the specific instance that this section exists within

@return A camera component to be used for this cut section, or nullptr if one was not found.
```

<a id="sym-1480103"></a>

## UMovieSceneCameraCutSection::PostEditChangeProperty

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneCameraCutSection.h, строка 72 · prototype

```
void UMovieSceneCameraCutSection::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477782)

<a id="sym-1480104"></a>

## UMovieSceneCameraCutSection::ComputeInitialCameraCutTransform

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneCameraCutSection.h, строка 79 · prototype

```
void UMovieSceneCameraCutSection::ComputeInitialCameraCutTransform()
```

[Разбор связанной реализации](symbols-1478.md#sym-1477784)

Комментарий исходника

```
Computes the transform of the bound camera at the section's start time.
This is for internal use by UMovieSceneCameraCutTrack during pre-compilation.
```

<a id="sym-1480105"></a>

## UMovieSceneCameraCutSection::ImportEntityImpl

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneCameraCutSection.h, строка 82 · prototype

```
void UMovieSceneCameraCutSection::ImportEntityImpl(UMovieSceneEntitySystemLinker * EntityLinker,const FEntityImportParams & Params,FImportedEntity * OutImportedEntity)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477783)

<a id="sym-1480106"></a>

## UMovieSceneCameraCutSection::GetThumbnailReferenceOffset

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneCameraCutSection.h, строка 107 · function

```
float UMovieSceneCameraCutSection::GetThumbnailReferenceOffset() const
```

AST · строки 107–110

```
109 Возвращает ThumbnailReferenceOffset
```

<a id="sym-1480107"></a>

## UMovieSceneCameraCutSection::SetThumbnailReferenceOffset

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneCameraCutSection.h, строка 113 · function

```
void UMovieSceneCameraCutSection::SetThumbnailReferenceOffset(float InNewOffset)
```

AST · строки 113–117

```
115 Вызывает Modify()
116 Записывает в ThumbnailReferenceOffset значение InNewOffset
```

<a id="sym-1480108"></a>

## FMovieSceneCameraShakeSectionData::FMovieSceneCameraShakeSectionData

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneCameraShakeSection.h, строка 26 · function

```
FMovieSceneCameraShakeSectionData::FMovieSceneCameraShakeSectionData()
```

AST · строки 26–32

```
27 Инициализирует — : ShakeClass(nullptr) , PlayScale(1.f) , PlaySpace(ECameraShakePlaySpace::CameraLocal) , UserDefinedPlaySpace(ForceInitToZero)
31 Пустое тело функции.
```

<a id="sym-1480109"></a>

## UMovieSceneCameraShakeSection::UMovieSceneCameraShakeSection

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneCameraShakeSection.h, строка 58 · prototype

```
UMovieSceneCameraShakeSection::UMovieSceneCameraShakeSection(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477785)

<a id="sym-1480110"></a>

## UMovieSceneCameraShakeSection::PostLoad

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneCameraShakeSection.h, строка 60 · prototype

```
void UMovieSceneCameraShakeSection::PostLoad()
```

[Разбор связанной реализации](symbols-1478.md#sym-1477786)

<a id="sym-1480111"></a>

## UMovieSceneCameraShakeSection::GetSourceObject

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneCameraShakeSection.h, строка 61 · prototype

```
UObject * UMovieSceneCameraShakeSection::GetSourceObject() const
```

[Разбор связанной реализации](symbols-1478.md#sym-1477787)

<a id="sym-1480112"></a>

## UMovieSceneCameraShakeSection::ImportEntityImpl

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneCameraShakeSection.h, строка 64 · prototype

```
void UMovieSceneCameraShakeSection::ImportEntityImpl(UMovieSceneEntitySystemLinker * EntityLinker,const FEntityImportParams & Params,FImportedEntity * OutImportedEntity)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477788)

Комментарий исходника

```
IMovieSceneEntityProvider interface
```

<a id="sym-1480113"></a>

## UMovieSceneCameraShakeSourceShakeSection::UMovieSceneCameraShakeSourceShakeSection

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneCameraShakeSourceShakeSection.h, строка 24 · prototype

```
UMovieSceneCameraShakeSourceShakeSection::UMovieSceneCameraShakeSourceShakeSection(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477789)

<a id="sym-1480114"></a>

## UMovieSceneCameraShakeSourceShakeSection::GetSourceObject

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneCameraShakeSourceShakeSection.h, строка 26 · prototype

```
UObject * UMovieSceneCameraShakeSourceShakeSection::GetSourceObject() const
```

[Разбор связанной реализации](symbols-1478.md#sym-1477790)

<a id="sym-1480115"></a>

## UMovieSceneCameraShakeSourceShakeSection::ImportEntityImpl

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneCameraShakeSourceShakeSection.h, строка 29 · prototype

```
void UMovieSceneCameraShakeSourceShakeSection::ImportEntityImpl(UMovieSceneEntitySystemLinker * EntityLinker,const FEntityImportParams & Params,FImportedEntity * OutImportedEntity)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477791)

Комментарий исходника

```
IMovieSceneEntityProvider interface
```

<a id="sym-1480116"></a>

## UMovieSceneCameraShakeSourceTriggerSection::UMovieSceneCameraShakeSourceTriggerSection

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneCameraShakeSourceTriggerSection.h, строка 25 · prototype

```
UMovieSceneCameraShakeSourceTriggerSection::UMovieSceneCameraShakeSourceTriggerSection(const FObjectInitializer & Init)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477792)

<a id="sym-1480117"></a>

## UMovieSceneCameraShakeSourceTriggerSection::GetChannel

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneCameraShakeSourceTriggerSection.h, строка 27 · function

```
const FMovieSceneCameraShakeSourceTriggerChannel & UMovieSceneCameraShakeSourceTriggerSection::GetChannel() const
```

Границы Ctags · строки 27–27

```
27 Возвращает Channel
```

<a id="sym-1480118"></a>

## UMovieSceneCameraShakeSourceTriggerSection::PopulateEvaluationFieldImpl

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneCameraShakeSourceTriggerSection.h, строка 30 · prototype

```
bool UMovieSceneCameraShakeSourceTriggerSection::PopulateEvaluationFieldImpl(const TRange<FFrameNumber> & EffectiveRange,const FMovieSceneEvaluationFieldEntityMetaData & InMetaData,FMovieSceneEntityComponentFieldBuilder * OutFieldBuilder)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477793)

Комментарий исходника

```
IMovieSceneEntityProvider interface
```

<a id="sym-1480119"></a>

## UMovieSceneCameraShakeSourceTriggerSection::ImportEntityImpl

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneCameraShakeSourceTriggerSection.h, строка 31 · prototype

```
void UMovieSceneCameraShakeSourceTriggerSection::ImportEntityImpl(UMovieSceneEntitySystemLinker * EntityLinker,const FEntityImportParams & Params,FImportedEntity * OutImportedEntity)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477794)

<a id="sym-1480120"></a>

## UMovieSceneCinematicShotSection::UMovieSceneCinematicShotSection

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneCinematicShotSection.h, строка 30 · prototype

```
UMovieSceneCinematicShotSection::UMovieSceneCinematicShotSection(const FObjectInitializer & ObjInitializer)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477795)

Комментарий исходника

```
Object constructor.
```

<a id="sym-1480121"></a>

## UMovieSceneCinematicShotSection::PostLoad

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneCinematicShotSection.h, строка 35 · prototype

```
void UMovieSceneCinematicShotSection::PostLoad()
```

[Разбор связанной реализации](symbols-1478.md#sym-1477797)

Комментарий исходника

```
~UObject interface
```

<a id="sym-1480122"></a>

## UMovieSceneCinematicShotSection::GetShotDisplayName

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneCinematicShotSection.h, строка 41 · prototype

```
FString UMovieSceneCinematicShotSection::GetShotDisplayName() const
```

[Разбор связанной реализации](symbols-1478.md#sym-1477796)

Комментарий исходника

```
@return The shot display name. if empty, returns the sequence's name
```

<a id="sym-1480123"></a>

## UMovieSceneCinematicShotSection::SetShotDisplayName

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneCinematicShotSection.h, строка 45 · function

```
void UMovieSceneCinematicShotSection::SetShotDisplayName(const FString & InShotDisplayName)
```

AST · строки 45–51

```
47 Если (TryModify())
49   Записывает в ShotDisplayName значение InShotDisplayName
```

<a id="sym-1480124"></a>

## UMovieSceneCinematicShotSection::GetThumbnailReferenceOffset

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneCinematicShotSection.h, строка 66 · function

```
float UMovieSceneCinematicShotSection::GetThumbnailReferenceOffset() const
```

AST · строки 66–69

```
68 Возвращает ThumbnailReferenceOffset
```

<a id="sym-1480125"></a>

## UMovieSceneCinematicShotSection::SetThumbnailReferenceOffset

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneCinematicShotSection.h, строка 72 · function

```
void UMovieSceneCinematicShotSection::SetThumbnailReferenceOffset(float InNewOffset)
```

AST · строки 72–76

```
74 Вызывает Modify()
75 Записывает в ThumbnailReferenceOffset значение InNewOffset
```

<a id="sym-1480126"></a>

## FMovieSceneColorKeyStruct::PropagateChanges

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneColorSection.h, строка 36 · prototype

```
void FMovieSceneColorKeyStruct::PropagateChanges(const FPropertyChangedEvent & ChangeEvent)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477804)

<a id="sym-1480127"></a>

## UMovieSceneColorSection::GetRedChannel

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneColorSection.h, строка 54 · function

```
FMovieSceneFloatChannel & UMovieSceneColorSection::GetRedChannel()
```

Границы Ctags · строки 54–54

```
54 Возвращает RedCurve
```

<a id="sym-1480128"></a>

## UMovieSceneColorSection::GetRedChannel

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneColorSection.h, строка 55 · function

```
const FMovieSceneFloatChannel & UMovieSceneColorSection::GetRedChannel() const
```

Границы Ctags · строки 55–55

```
55 Возвращает RedCurve
```

<a id="sym-1480129"></a>

## UMovieSceneColorSection::GetGreenChannel

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneColorSection.h, строка 58 · function

```
FMovieSceneFloatChannel & UMovieSceneColorSection::GetGreenChannel()
```

Границы Ctags · строки 58–58

```
58 Возвращает GreenCurve
```

<a id="sym-1480130"></a>

## UMovieSceneColorSection::GetGreenChannel

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneColorSection.h, строка 59 · function

```
const FMovieSceneFloatChannel & UMovieSceneColorSection::GetGreenChannel() const
```

Границы Ctags · строки 59–59

```
59 Возвращает GreenCurve
```

<a id="sym-1480131"></a>

## UMovieSceneColorSection::GetBlueChannel

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneColorSection.h, строка 62 · function

```
FMovieSceneFloatChannel & UMovieSceneColorSection::GetBlueChannel()
```

Границы Ctags · строки 62–62

```
62 Возвращает BlueCurve
```

<a id="sym-1480132"></a>

## UMovieSceneColorSection::GetBlueChannel

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneColorSection.h, строка 63 · function

```
const FMovieSceneFloatChannel & UMovieSceneColorSection::GetBlueChannel() const
```

Границы Ctags · строки 63–63

```
63 Возвращает BlueCurve
```

<a id="sym-1480133"></a>

## UMovieSceneColorSection::GetAlphaChannel

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneColorSection.h, строка 66 · function

```
FMovieSceneFloatChannel & UMovieSceneColorSection::GetAlphaChannel()
```

Границы Ctags · строки 66–66

```
66 Возвращает AlphaCurve
```

<a id="sym-1480134"></a>

## UMovieSceneColorSection::GetAlphaChannel

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneColorSection.h, строка 67 · function

```
const FMovieSceneFloatChannel & UMovieSceneColorSection::GetAlphaChannel() const
```

Границы Ctags · строки 67–67

```
67 Возвращает AlphaCurve
```

<a id="sym-1480135"></a>

## UMovieSceneColorSection::GetKeyStruct

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneColorSection.h, строка 72 · prototype

```
TSharedPtr<FStructOnScope> UMovieSceneColorSection::GetKeyStruct(TArrayView<const FKeyHandle> KeyHandles)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477806)

Комментарий исходника

```
~ UMovieSceneSection interface
```

<a id="sym-1480136"></a>

## UMovieSceneColorSection::ImportEntityImpl

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneColorSection.h, строка 77 · prototype

```
void UMovieSceneColorSection::ImportEntityImpl(UMovieSceneEntitySystemLinker * EntityLinker,const FEntityImportParams & Params,FImportedEntity * OutImportedEntity)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477808)

Комментарий исходника

```
~ IMovieSceneEntityProvider interface
```

<a id="sym-1480137"></a>

## UMovieSceneColorSection::PopulateEvaluationFieldImpl

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneColorSection.h, строка 78 · prototype

```
bool UMovieSceneColorSection::PopulateEvaluationFieldImpl(const TRange<FFrameNumber> & EffectiveRange,const FMovieSceneEvaluationFieldEntityMetaData & InMetaData,FMovieSceneEntityComponentFieldBuilder * OutFieldBuilder)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477807)

<a id="sym-1480138"></a>

## FScalarMaterialParameterInfoAndCurve::FScalarMaterialParameterInfoAndCurve

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneComponentMaterialParameterSection.h, строка 23 · function

```
GENERATED_USTRUCT_BODY () FScalarMaterialParameterInfoAndCurve::FScalarMaterialParameterInfoAndCurve()
```

AST · строки 23–24

```
24 Пустое тело функции.
```

<a id="sym-1480139"></a>

## FScalarMaterialParameterInfoAndCurve::FScalarMaterialParameterInfoAndCurve

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneComponentMaterialParameterSection.h, строка 27 · prototype

```
FScalarMaterialParameterInfoAndCurve::FScalarMaterialParameterInfoAndCurve(const FMaterialParameterInfo & InParameterInfo)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477811)

Комментарий исходника

```
Creates a new FScalarMaterialParameterInfoAndCurve for a specific scalar parameter.
```

<a id="sym-1480140"></a>

## FColorMaterialParameterInfoAndCurves::FColorMaterialParameterInfoAndCurves

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneComponentMaterialParameterSection.h, строка 56 · function

```
GENERATED_USTRUCT_BODY () FColorMaterialParameterInfoAndCurves::FColorMaterialParameterInfoAndCurves()
```

AST · строки 56–57

```
57 Пустое тело функции.
```

<a id="sym-1480141"></a>

## FColorMaterialParameterInfoAndCurves::FColorMaterialParameterInfoAndCurves

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneComponentMaterialParameterSection.h, строка 60 · prototype

```
FColorMaterialParameterInfoAndCurves::FColorMaterialParameterInfoAndCurves(const FMaterialParameterInfo & InParameterInfo)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477812)

Комментарий исходника

```
Creates a new FVectorParameterNameAndCurve for a specific color parameter.
```

<a id="sym-1480142"></a>

## UMovieSceneComponentMaterialParameterSection::AddScalarParameterKey

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneComponentMaterialParameterSection.h, строка 110 · prototype

```
void UMovieSceneComponentMaterialParameterSection::AddScalarParameterKey(const FMaterialParameterInfo & InParameterInfo,FFrameNumber InTime,float InValue,const FString & InLayerName,const FString & InAssetName,EMovieSceneKeyInterpolation DefaultInterpolation=EMovieSceneKeyInterpolation::Auto)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477820)

Комментарий исходника

```
Adds a a key for a specific scalar parameter at the specified time with the specified value.
```

<a id="sym-1480143"></a>

## UMovieSceneComponentMaterialParameterSection::AddColorParameterKey

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneComponentMaterialParameterSection.h, строка 114 · prototype

```
void UMovieSceneComponentMaterialParameterSection::AddColorParameterKey(const FMaterialParameterInfo & InParameterInfo,FFrameNumber InTime,FLinearColor InValue,const FString & InLayerName,const FString & InAssetName,const FParameterChannelNames & InChannelNames=FParameterChannelNames (),EMovieSceneKeyInterpolation DefaultInterpolation=EMovieSceneKeyInterpolation::Auto)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477821)

Комментарий исходника

```
Adds a a key for a specific color parameter at the specified time with the specified value.
```

<a id="sym-1480144"></a>

## UMovieSceneComponentMaterialParameterSection::RemoveScalarParameter

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneComponentMaterialParameterSection.h, строка 123 · prototype

```
bool UMovieSceneComponentMaterialParameterSection::RemoveScalarParameter(const FMaterialParameterInfo & InParameterInfo)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477822)

Комментарий исходника

```
Removes a scalar parameter from this section. 

@param InParameterInfo The material parameter info of the scalar parameter to remove.
@returns True if a parameter with that name was found and removed, otherwise false.
```

<a id="sym-1480145"></a>

## UMovieSceneComponentMaterialParameterSection::RemoveColorParameter

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneComponentMaterialParameterSection.h, строка 132 · prototype

```
bool UMovieSceneComponentMaterialParameterSection::RemoveColorParameter(const FMaterialParameterInfo & InParameterInfo)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477823)

Комментарий исходника

```
Removes a color parameter from this section.

@param InParameterInfo The material parameter info of the color parameter to remove.
@returns True if a parameter with that name was found and removed, otherwise false.
```

<a id="sym-1480146"></a>

## UMovieSceneComponentMaterialParameterSection::RemoveScalarParameter

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneComponentMaterialParameterSection.h, строка 142 · prototype

```
bool UMovieSceneComponentMaterialParameterSection::RemoveScalarParameter(FName InParameterPath)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477824)

Комментарий исходника

```
Removes a scalar parameter from this section.

@param InParameterPath The full path name of the scalar parameter to remove.
@returns True if a parameter with that name was found and removed, otherwise false.
```

<a id="sym-1480147"></a>

## UMovieSceneComponentMaterialParameterSection::RemoveColorParameter

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneComponentMaterialParameterSection.h, строка 150 · prototype

```
bool UMovieSceneComponentMaterialParameterSection::RemoveColorParameter(FName InParameterPath)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477825)

Комментарий исходника

```
Removes a color parameter from this section.

@param InParameterPath The full path name of the color parameter to remove.
@returns True if a parameter with that name was found and removed, otherwise false.
```

<a id="sym-1480148"></a>

## UMovieSceneComponentMaterialParameterSection::ImportEntityImpl

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneComponentMaterialParameterSection.h, строка 153 · prototype

```
void UMovieSceneComponentMaterialParameterSection::ImportEntityImpl(UMovieSceneEntitySystemLinker * EntityLinker,const FEntityImportParams & Params,FImportedEntity * OutImportedEntity)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477826)

<a id="sym-1480149"></a>

## UMovieSceneComponentMaterialParameterSection::PopulateEvaluationFieldImpl

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneComponentMaterialParameterSection.h, строка 154 · prototype

```
bool UMovieSceneComponentMaterialParameterSection::PopulateEvaluationFieldImpl(const TRange<FFrameNumber> & EffectiveRange,const FMovieSceneEvaluationFieldEntityMetaData & InMetaData,FMovieSceneEntityComponentFieldBuilder * OutFieldBuilder)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477827)

<a id="sym-1480150"></a>

## UMovieSceneComponentMaterialParameterSection::ExternalPopulateEvaluationField

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneComponentMaterialParameterSection.h, строка 156 · prototype

```
void UMovieSceneComponentMaterialParameterSection::ExternalPopulateEvaluationField(const TRange<FFrameNumber> & EffectiveRange,const FMovieSceneEvaluationFieldEntityMetaData & InMetaData,FMovieSceneEntityComponentFieldBuilder * OutFieldBuilder)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477828)

<a id="sym-1480151"></a>

## UMovieSceneComponentMaterialParameterSection::CacheChannelProxy

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneComponentMaterialParameterSection.h, строка 172 · prototype

```
EMovieSceneChannelProxyType UMovieSceneComponentMaterialParameterSection::CacheChannelProxy()
```

[Разбор связанной реализации](symbols-1478.md#sym-1477814)

Комментарий исходника

```
~ UMovieSceneSection interface
```

<a id="sym-1480152"></a>

## UMovieSceneComponentMaterialParameterSection::PostEditImport

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneComponentMaterialParameterSection.h, строка 173 · prototype

```
void UMovieSceneComponentMaterialParameterSection::PostEditImport()
```

[Разбор связанной реализации](symbols-1478.md#sym-1477818)

<a id="sym-1480153"></a>

## UMovieSceneComponentMaterialParameterSection::PostEditUndo

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneComponentMaterialParameterSection.h, строка 175 · prototype

```
void UMovieSceneComponentMaterialParameterSection::PostEditUndo()
```

[Разбор связанной реализации](symbols-1478.md#sym-1477819)

<a id="sym-1480154"></a>

## IMovieSceneConsoleVariableTrackInterface::GetConsoleVariablesForTrack

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneConsoleVariableTrackInterface.h, строка 24 · prototype

```
void IMovieSceneConsoleVariableTrackInterface::GetConsoleVariablesForTrack(bool bOnlyIncludeChecked,TArray<TTuple<FString,FString>> & OutVariables)
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1480155"></a>

## IMovieSceneConsoleVariableTrackInterface::IsConsoleVariableEnabled

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneConsoleVariableTrackInterface.h, строка 25 · prototype

```
bool IMovieSceneConsoleVariableTrackInterface::IsConsoleVariableEnabled(const FString & ConsoleVariableName)
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1480156"></a>

## IMovieSceneConstrainedSection::IMovieSceneConstrainedSection

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneConstrainedSection.h, строка 36 · prototype

```
IMovieSceneConstrainedSection::IMovieSceneConstrainedSection()
```

[Разбор связанной реализации](symbols-1478.md#sym-1477829)

<a id="sym-1480157"></a>

## IMovieSceneConstrainedSection::DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneConstrainedSection.h, строка 38 · prototype

```
IMovieSceneConstrainedSection::DECLARE_MULTICAST_DELEGATE_TwoParams(FConstraintChannelAddedEvent,IMovieSceneConstrainedSection *,FMovieSceneConstraintChannel *)
```

Явное объявление · строки 38–38

```
Объявляет многоадресный делегат. Аргументы объявления — (FConstraintChannelAddedEvent,IMovieSceneConstrainedSection *,FMovieSceneConstraintChannel *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1480158"></a>

## IMovieSceneConstrainedSection::HasConstraintChannel

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneConstrainedSection.h, строка 44 · prototype

```
bool IMovieSceneConstrainedSection::HasConstraintChannel(const FGuid & InGuid) const
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1480159"></a>

## IMovieSceneConstrainedSection::GetConstraintChannel

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneConstrainedSection.h, строка 49 · prototype

```
FConstraintAndActiveChannel * IMovieSceneConstrainedSection::GetConstraintChannel(const FGuid & InConstraintGuid)
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1480160"></a>

## IMovieSceneConstrainedSection::AddConstraintChannel

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneConstrainedSection.h, строка 54 · prototype

```
void IMovieSceneConstrainedSection::AddConstraintChannel(UTickableConstraint * InConstraint)
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1480161"></a>

## IMovieSceneConstrainedSection::RemoveConstraintChannel

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneConstrainedSection.h, строка 59 · prototype

```
void IMovieSceneConstrainedSection::RemoveConstraintChannel(const UTickableConstraint * InConstraint)
```

Явное объявление · строки 59–59

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1480162"></a>

## IMovieSceneConstrainedSection::GetConstraintsChannels

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneConstrainedSection.h, строка 64 · prototype

```
TArray<FConstraintAndActiveChannel> & IMovieSceneConstrainedSection::GetConstraintsChannels()
```

Явное объявление · строки 64–64

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1480163"></a>

## IMovieSceneConstrainedSection::GetConstraintsChannels

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneConstrainedSection.h, строка 69 · prototype

```
const TArray<FConstraintAndActiveChannel> & IMovieSceneConstrainedSection::GetConstraintsChannels() const
```

Явное объявление · строки 69–69

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1480164"></a>

## IMovieSceneConstrainedSection::ReplaceConstraint

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneConstrainedSection.h, строка 74 · prototype

```
void IMovieSceneConstrainedSection::ReplaceConstraint(const FName InConstraintName,UTickableConstraint * InConstraint)
```

Явное объявление · строки 74–74

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1480165"></a>

## IMovieSceneConstrainedSection::ConstraintChannelAdded

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneConstrainedSection.h, строка 79 · function

```
FConstraintChannelAddedEvent & IMovieSceneConstrainedSection::ConstraintChannelAdded()
```

Границы Ctags · строки 79–79

```
79 Возвращает OnConstraintChannelAdded
```

<a id="sym-1480166"></a>

## IMovieSceneConstrainedSection::OnConstraintsChanged

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneConstrainedSection.h, строка 84 · function

```
void IMovieSceneConstrainedSection::OnConstraintsChanged()
```

Границы Ctags · строки 84–84

```
84 Пустое тело функции.
```

<a id="sym-1480167"></a>

## IMovieSceneConstrainedSection::SetDoNoRemoveChannel

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneConstrainedSection.h, строка 89 · prototype

```
void IMovieSceneConstrainedSection::SetDoNoRemoveChannel(bool bInDoNotRemoveChannel)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477830)

Комментарий исходника

```
SetToNotRemoveChannel when we are told a constraint is removed, we need this sometimes sincet his will be destructive
```

<a id="sym-1480168"></a>

## IMovieSceneConstrainedSection::FindConstraint

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneConstrainedSection.h, строка 99 · prototype

```
UTickableConstraint * IMovieSceneConstrainedSection::FindConstraint(const FName InConstraintName) const
```

[Разбор связанной реализации](symbols-1478.md#sym-1477831)

Комментарий исходника

```
Find the constraint named ConstraintName
```

<a id="sym-1480169"></a>

## IMovieSceneConstrainedSection::FindConstraint

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneConstrainedSection.h, строка 104 · prototype

```
UTickableConstraint * IMovieSceneConstrainedSection::FindConstraint(FMovieSceneChannel * InChannel) const
```

[Разбор связанной реализации](symbols-1478.md#sym-1477833)

Комментарий исходника

```
Find the constraint from the channel
```

<a id="sym-1480170"></a>

## IMovieSceneConstrainedSection::RemoveConstraint

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneConstrainedSection.h, строка 109 · prototype

```
bool IMovieSceneConstrainedSection::RemoveConstraint(UWorld * InWorld,const FName InConstraintName,const bool bDoNotCompensate) const
```

[Разбор связанной реализации](symbols-1478.md#sym-1477835)

Комментарий исходника

```
Removes the constraint named ConstraintName
```

<a id="sym-1480171"></a>

## IMovieSceneConstrainedSection::RemoveAllConstraints

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneConstrainedSection.h, строка 114 · prototype

```
bool IMovieSceneConstrainedSection::RemoveAllConstraints(UWorld * InWorld,const bool bDoNotCompensate) const
```

[Разбор связанной реализации](symbols-1478.md#sym-1477836)

Комментарий исходника

```
Removes all the constraints stored in this section
```

<a id="sym-1480172"></a>

## UMovieSceneCustomPrimitiveDataSection::ImportEntityImpl

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneCustomPrimitiveDataSection.h, строка 21 · prototype

```
void UMovieSceneCustomPrimitiveDataSection::ImportEntityImpl(UMovieSceneEntitySystemLinker * EntityLinker,const FEntityImportParams & Params,FImportedEntity * OutImportedEntity)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477844)

<a id="sym-1480173"></a>

## UMovieSceneCustomPrimitiveDataSection::ExternalPopulateEvaluationField

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneCustomPrimitiveDataSection.h, строка 23 · prototype

```
void UMovieSceneCustomPrimitiveDataSection::ExternalPopulateEvaluationField(const TRange<FFrameNumber> & EffectiveRange,const FMovieSceneEvaluationFieldEntityMetaData & InMetaData,FMovieSceneEntityComponentFieldBuilder * OutFieldBuilder)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477846)

<a id="sym-1480174"></a>

## UMovieSceneCustomPrimitiveDataSection::ReconstructChannelProxy

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneCustomPrimitiveDataSection.h, строка 26 · prototype

```
void UMovieSceneCustomPrimitiveDataSection::ReconstructChannelProxy()
```

[Разбор связанной реализации](symbols-1478.md#sym-1477839)

<a id="sym-1480175"></a>

## UMovieSceneCustomPrimitiveDataSection::GetChannelsUsed

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneCustomPrimitiveDataSection.h, строка 33 · function

```
uint64 UMovieSceneCustomPrimitiveDataSection::GetChannelsUsed() const
```

AST · строки 33–33

```
33 Возвращает ChannelsUsedBitmap
```

<a id="sym-1480176"></a>

## UMovieSceneDataLayerSection::UMovieSceneDataLayerSection

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneDataLayerSection.h, строка 21 · prototype

```
UMovieSceneDataLayerSection::UMovieSceneDataLayerSection(const FObjectInitializer & ObjInit)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477847)

<a id="sym-1480177"></a>

## UMovieSceneDataLayerSection::GetDesiredState

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneDataLayerSection.h, строка 24 · prototype

```
EDataLayerRuntimeState UMovieSceneDataLayerSection::GetDesiredState() const
```

[Разбор связанной реализации](symbols-1478.md#sym-1477848)

<a id="sym-1480178"></a>

## UMovieSceneDataLayerSection::SetDesiredState

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneDataLayerSection.h, строка 27 · prototype

```
void UMovieSceneDataLayerSection::SetDesiredState(EDataLayerRuntimeState InDesiredState)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477849)

<a id="sym-1480179"></a>

## UMovieSceneDataLayerSection::GetPrerollState

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneDataLayerSection.h, строка 30 · prototype

```
EDataLayerRuntimeState UMovieSceneDataLayerSection::GetPrerollState() const
```

[Разбор связанной реализации](symbols-1478.md#sym-1477850)

<a id="sym-1480180"></a>

## UMovieSceneDataLayerSection::SetPrerollState

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneDataLayerSection.h, строка 33 · prototype

```
void UMovieSceneDataLayerSection::SetPrerollState(EDataLayerRuntimeState InPrerollState)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477851)

<a id="sym-1480181"></a>

## UMovieSceneDataLayerSection::GetFlushOnActivated

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneDataLayerSection.h, строка 36 · prototype

```
bool UMovieSceneDataLayerSection::GetFlushOnActivated() const
```

[Разбор связанной реализации](symbols-1478.md#sym-1477852)

<a id="sym-1480182"></a>

## UMovieSceneDataLayerSection::SetFlushOnActivated

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneDataLayerSection.h, строка 39 · prototype

```
void UMovieSceneDataLayerSection::SetFlushOnActivated(bool bFlushOnActivated)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477853)

<a id="sym-1480183"></a>

## UMovieSceneDataLayerSection::GetFlushOnUnload

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneDataLayerSection.h, строка 42 · prototype

```
bool UMovieSceneDataLayerSection::GetFlushOnUnload() const
```

[Разбор связанной реализации](symbols-1478.md#sym-1477854)

<a id="sym-1480184"></a>

## UMovieSceneDataLayerSection::SetFlushOnUnload

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneDataLayerSection.h, строка 45 · prototype

```
void UMovieSceneDataLayerSection::SetFlushOnUnload(bool bFlushOnUnload)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477855)

<a id="sym-1480185"></a>

## UMovieSceneDataLayerSection::GetDataLayerAssets

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneDataLayerSection.h, строка 48 · function

```
const TArray<UDataLayerAsset * > & UMovieSceneDataLayerSection::GetDataLayerAssets() const
```

Границы Ctags · строки 48–48

```
48 Возвращает DataLayerAssets
```

<a id="sym-1480186"></a>

## UMovieSceneDataLayerSection::SetDataLayerAssets

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneDataLayerSection.h, строка 51 · function

```
void UMovieSceneDataLayerSection::SetDataLayerAssets(const TArray<UDataLayerAsset * > & InDataLayerAssets)
```

Выполняет присваивание DataLayerAssets из InDataLayerAssets. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 51–51

```
51 Записывает в DataLayerAssets значение InDataLayerAssets
```

<a id="sym-1480187"></a>

## UMovieSceneDataLayerSection::ImportEntityImpl

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneDataLayerSection.h, строка 55 · prototype

```
void UMovieSceneDataLayerSection::ImportEntityImpl(UMovieSceneEntitySystemLinker * EntityLinker,const FEntityImportParams & Params,FImportedEntity * OutImportedEntity)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477856)

<a id="sym-1480188"></a>

## UMovieSceneDataLayerSection::HasPreRoll

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneDataLayerSection.h, строка 79 · function

```
bool UMovieSceneDataLayerSection::HasPreRoll() const
```

AST · строки 79–79

```
79 Возвращает GetPreRollFrames() > 0.0f
```

<a id="sym-1480189"></a>

## UMovieSceneDoubleSection::UMovieSceneDoubleSection

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneDoubleSection.h, строка 25 · prototype

```
UMovieSceneDoubleSection::UMovieSceneDoubleSection(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477857)

<a id="sym-1480190"></a>

## UMovieSceneDoubleSection::GetChannel

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneDoubleSection.h, строка 32 · function

```
FMovieSceneDoubleChannel & UMovieSceneDoubleSection::GetChannel()
```

Границы Ctags · строки 32–32

```
32 Возвращает DoubleCurve
```

<a id="sym-1480191"></a>

## UMovieSceneDoubleSection::GetChannel

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneDoubleSection.h, строка 33 · function

```
const FMovieSceneDoubleChannel & UMovieSceneDoubleSection::GetChannel() const
```

Границы Ctags · строки 33–33

```
33 Возвращает DoubleCurve
```

<a id="sym-1480192"></a>

## UMovieSceneDoubleSection::ImportEntityImpl

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneDoubleSection.h, строка 43 · prototype

```
void UMovieSceneDoubleSection::ImportEntityImpl(UMovieSceneEntitySystemLinker * EntityLinker,const FEntityImportParams & Params,FImportedEntity * OutImportedEntity)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477860)

<a id="sym-1480193"></a>

## UMovieSceneDoubleSection::PopulateEvaluationFieldImpl

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneDoubleSection.h, строка 44 · prototype

```
bool UMovieSceneDoubleSection::PopulateEvaluationFieldImpl(const TRange<FFrameNumber> & EffectiveRange,const FMovieSceneEvaluationFieldEntityMetaData & InMetaData,FMovieSceneEntityComponentFieldBuilder * OutFieldBuilder)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477859)

<a id="sym-1480194"></a>

## UMovieSceneDoubleSection::CacheChannelProxy

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneDoubleSection.h, строка 46 · prototype

```
EMovieSceneChannelProxyType UMovieSceneDoubleSection::CacheChannelProxy()
```

[Разбор связанной реализации](symbols-1478.md#sym-1477858)

<a id="sym-1480195"></a>

## UMovieSceneEnumSection::ImportEntityImpl

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneEnumSection.h, строка 31 · prototype

```
void UMovieSceneEnumSection::ImportEntityImpl(UMovieSceneEntitySystemLinker * EntityLinker,const FEntityImportParams & Params,FImportedEntity * OutImportedEntity)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477863)

Комментарий исходника

```
~ IMovieSceneEntityProvider interface
```

<a id="sym-1480196"></a>

## UMovieSceneEnumSection::PopulateEvaluationFieldImpl

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneEnumSection.h, строка 32 · prototype

```
bool UMovieSceneEnumSection::PopulateEvaluationFieldImpl(const TRange<FFrameNumber> & EffectiveRange,const FMovieSceneEvaluationFieldEntityMetaData & InMetaData,FMovieSceneEntityComponentFieldBuilder * OutFieldBuilder)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477862)

<a id="sym-1480197"></a>

## UMovieSceneEventRepeaterSection::PopulateEvaluationFieldImpl

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneEventRepeaterSection.h, строка 22 · prototype

```
bool UMovieSceneEventRepeaterSection::PopulateEvaluationFieldImpl(const TRange<FFrameNumber> & EffectiveRange,const FMovieSceneEvaluationFieldEntityMetaData & InMetaData,FMovieSceneEntityComponentFieldBuilder * OutFieldBuilder)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477865)

<a id="sym-1480198"></a>

## UMovieSceneEventRepeaterSection::ImportEntityImpl

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneEventRepeaterSection.h, строка 23 · prototype

```
void UMovieSceneEventRepeaterSection::ImportEntityImpl(UMovieSceneEntitySystemLinker * EntityLinker,const FEntityImportParams & Params,FImportedEntity * OutImportedEntity)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477864)

<a id="sym-1480199"></a>

## UMovieSceneEventRepeaterSection::GetAllEntryPoints

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneEventRepeaterSection.h, строка 26 · function

```
TArrayView<FMovieSceneEvent> UMovieSceneEventRepeaterSection::GetAllEntryPoints()
```

Возвращает результат MakeArrayView с аргументами &Event, 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–26

```
26 Возвращает MakeArrayView(&Event, 1)
```

<a id="sym-1480200"></a>

## FMovieSceneEventParameters::FMovieSceneEventParameters

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneEventSection.h, строка 26 · function

```
FMovieSceneEventParameters::FMovieSceneEventParameters()
```

AST · строки 26–29

```
27 Инициализирует — : PackageFileVersion(GPackageFileUEVersion) , LicenseePackageFileVersion(GPackageFileLicenseeUEVersion )
29 Пустое тело функции.
```

<a id="sym-1480201"></a>

## FMovieSceneEventParameters::FMovieSceneEventParameters

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneEventSection.h, строка 32 · function

```
FMovieSceneEventParameters::FMovieSceneEventParameters(UScriptStruct & InStruct)
```

AST · строки 32–37

```
33 Инициализирует — : StructType(&InStruct) , PackageFileVersion(GPackageFileUEVersion) , LicenseePackageFileVersion(GPackageFileLicenseeUEVersion )
36 Пустое тело функции.
```

<a id="sym-1480202"></a>

## FMovieSceneEventParameters::GetStructType

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneEventSection.h, строка 47 · function

```
UScriptStruct * FMovieSceneEventParameters::GetStructType() const
```

AST · строки 47–50

```
49 Возвращает Cast<UScriptStruct>(StructType.TryLoad())
```

<a id="sym-1480203"></a>

## FMovieSceneEventParameters::Reassign

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneEventSection.h, строка 55 · function

```
void FMovieSceneEventParameters::Reassign(UScriptStruct * NewStruct)
```

AST · строки 55–63

```
57 Записывает в StructType значение NewStruct
59 Если (!NewStruct)
61   Вызывает StructBytes.Reset()
```

<a id="sym-1480204"></a>

## FMovieSceneEventParameters::GetInstance

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneEventSection.h, строка 70 · prototype

```
void FMovieSceneEventParameters::GetInstance(FStructOnScope & OutStruct) const
```

[Разбор связанной реализации](symbols-1478.md#sym-1477882)

Комментарий исходника

```
Retrieve an instance of this payload

@param OutStruct Structure to receive the instance
```

<a id="sym-1480205"></a>

## FMovieSceneEventParameters::OverwriteWith

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneEventSection.h, строка 77 · prototype

```
void FMovieSceneEventParameters::OverwriteWith(uint8 * InstancePtr)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477881)

Комментарий исходника

```
Overwrite this payload with another instance of the same type.

@param InstancePtr A valid pointer to an instance of the type represented by GetStructType
```

<a id="sym-1480206"></a>

## FMovieSceneEventParameters::Serialize

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneEventSection.h, строка 82 · prototype

```
bool FMovieSceneEventParameters::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477883)

Комментарий исходника

```
Serialization implementation
```

<a id="sym-1480207"></a>

## operator <<

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneEventSection.h, строка 84 · function

```
FArchive & operator <<(FArchive & Ar,FMovieSceneEventParameters & Payload)
```

Границы Ctags · строки 84–88

```
86 Вызывает Payload.Serialize(Ar)
87 Возвращает Ar
```

<a id="sym-1480208"></a>

## FEventPayload::FEventPayload

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneEventSection.h, строка 118 · function

```
FEventPayload::FEventPayload()
```

AST · строки 118–118

```
118 Пустое тело функции.
```

<a id="sym-1480209"></a>

## FEventPayload::FEventPayload

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneEventSection.h, строка 119 · function

```
FEventPayload::FEventPayload(FName InEventName)
```

AST · строки 119–119

```
119 Инициализирует — : EventName(InEventName)
119 Пустое тело функции.
```

<a id="sym-1480210"></a>

## operator ==

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneEventSection.h, строка 121 · function

```
bool operator ==(const FEventPayload & A,const FEventPayload & B)
```

AST · строки 121–124

```
123 Возвращает A.EventName == B.EventName && A.Parameters == B.Parameters
```

<a id="sym-1480211"></a>

## operator !=

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneEventSection.h, строка 126 · function

```
bool operator !=(const FEventPayload & A,const FEventPayload & B)
```

AST · строки 126–129

```
128 Возвращает A.EventName != B.EventName || A.Parameters != B.Parameters
```

<a id="sym-1480212"></a>

## FMovieSceneEventSectionData::PostSerialize

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneEventSection.h, строка 149 · prototype

```
void FMovieSceneEventSectionData::PostSerialize(const FArchive & Ar)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477884)

Комментарий исходника

```
Called after this section data has been serialized to upgrade old data
```

<a id="sym-1480213"></a>

## FMovieSceneEventSectionData::GetData

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneEventSection.h, строка 157 · function

```
TMovieSceneChannelData<FEventPayload> FMovieSceneEventSectionData::GetData()
```

AST · строки 157–160

```
159 Возвращает TMovieSceneChannelData<FEventPayload>(&Times, &KeyValues, this, &KeyHandles)
```

<a id="sym-1480214"></a>

## FMovieSceneEventSectionData::GetData

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneEventSection.h, строка 167 · function

```
TMovieSceneChannelData<const FEventPayload> FMovieSceneEventSectionData::GetData() const
```

AST · строки 167–170

```
169 Возвращает TMovieSceneChannelData<const FEventPayload>(&Times, &KeyValues)
```

<a id="sym-1480215"></a>

## FMovieSceneEventSectionData::GetKeyTimes

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneEventSection.h, строка 172 · function

```
TArrayView<const FFrameNumber> FMovieSceneEventSectionData::GetKeyTimes() const
```

AST · строки 172–175

```
174 Возвращает Times
```

<a id="sym-1480216"></a>

## FMovieSceneEventSectionData::GetKeyValues

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneEventSection.h, строка 177 · function

```
TArrayView<const FEventPayload> FMovieSceneEventSectionData::GetKeyValues() const
```

AST · строки 177–180

```
179 Возвращает KeyValues
```

<a id="sym-1480217"></a>

## FMovieSceneEventSectionData::GetKeys

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneEventSection.h, строка 185 · prototype

```
void FMovieSceneEventSectionData::GetKeys(const TRange<FFrameNumber> & WithinRange,TArray<FFrameNumber> * OutKeyTimes,TArray<FKeyHandle> * OutKeyHandles)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477885)

Комментарий исходника

```
~ FMovieSceneChannel Interface
```

<a id="sym-1480218"></a>

## FMovieSceneEventSectionData::GetKeyTimes

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneEventSection.h, строка 186 · prototype

```
void FMovieSceneEventSectionData::GetKeyTimes(TArrayView<const FKeyHandle> InHandles,TArrayView<FFrameNumber> OutKeyTimes)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477886)

<a id="sym-1480219"></a>

## FMovieSceneEventSectionData::SetKeyTimes

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneEventSection.h, строка 187 · prototype

```
void FMovieSceneEventSectionData::SetKeyTimes(TArrayView<const FKeyHandle> InHandles,TArrayView<const FFrameNumber> InKeyTimes)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477887)

<a id="sym-1480220"></a>

## FMovieSceneEventSectionData::DuplicateKeys

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneEventSection.h, строка 188 · prototype

```
void FMovieSceneEventSectionData::DuplicateKeys(TArrayView<const FKeyHandle> InHandles,TArrayView<FKeyHandle> OutNewHandles)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477888)

<a id="sym-1480221"></a>

## FMovieSceneEventSectionData::DeleteKeys

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneEventSection.h, строка 189 · prototype

```
void FMovieSceneEventSectionData::DeleteKeys(TArrayView<const FKeyHandle> InHandles)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477889)

<a id="sym-1480222"></a>

## FMovieSceneEventSectionData::DeleteKeysFrom

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneEventSection.h, строка 190 · prototype

```
void FMovieSceneEventSectionData::DeleteKeysFrom(FFrameNumber InTime,bool bDeleteKeysBefore)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477890)

<a id="sym-1480223"></a>

## FMovieSceneEventSectionData::RemapTimes

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneEventSection.h, строка 191 · prototype

```
void FMovieSceneEventSectionData::RemapTimes(const UE::MovieScene::IRetimingInterface & Retimer)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477891)

<a id="sym-1480224"></a>

## FMovieSceneEventSectionData::ComputeEffectiveRange

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneEventSection.h, строка 192 · prototype

```
TRange<FFrameNumber> FMovieSceneEventSectionData::ComputeEffectiveRange() const
```

[Разбор связанной реализации](symbols-1478.md#sym-1477892)

<a id="sym-1480225"></a>

## FMovieSceneEventSectionData::GetNumKeys

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneEventSection.h, строка 193 · prototype

```
int32 FMovieSceneEventSectionData::GetNumKeys() const
```

[Разбор связанной реализации](symbols-1478.md#sym-1477893)

<a id="sym-1480226"></a>

## FMovieSceneEventSectionData::Reset

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneEventSection.h, строка 194 · prototype

```
void FMovieSceneEventSectionData::Reset()
```

[Разбор связанной реализации](symbols-1478.md#sym-1477894)

<a id="sym-1480227"></a>

## FMovieSceneEventSectionData::Offset

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneEventSection.h, строка 195 · prototype

```
void FMovieSceneEventSectionData::Offset(FFrameNumber DeltaPosition)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477895)

<a id="sym-1480228"></a>

## FMovieSceneEventSectionData::GetHandle

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneEventSection.h, строка 196 · prototype

```
FKeyHandle FMovieSceneEventSectionData::GetHandle(int32 Index)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477896)

<a id="sym-1480229"></a>

## FMovieSceneEventSectionData::GetIndex

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneEventSection.h, строка 197 · prototype

```
int32 FMovieSceneEventSectionData::GetIndex(FKeyHandle Handle)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477897)

<a id="sym-1480230"></a>

## FMovieSceneEventSectionData::Optimize

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneEventSection.h, строка 198 · function

```
void FMovieSceneEventSectionData::Optimize(const FKeyDataOptimizationParams & InParameters)
```

AST · строки 198–198

```
198 Пустое тело функции.
```

<a id="sym-1480231"></a>

## FMovieSceneEventSectionData::ClearDefault

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneEventSection.h, строка 199 · function

```
void FMovieSceneEventSectionData::ClearDefault()
```

AST · строки 199–199

```
199 Пустое тело функции.
```

<a id="sym-1480232"></a>

## UMovieSceneEventSection::UMovieSceneEventSection

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneEventSection.h, строка 241 · prototype

```
UMovieSceneEventSection::UMovieSceneEventSection()
```

[Разбор связанной реализации](symbols-1478.md#sym-1477898)

Комментарий исходника

```
Default constructor.
```

<a id="sym-1480233"></a>

## UMovieSceneEventSection::PostLoad

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneEventSection.h, строка 246 · prototype

```
void UMovieSceneEventSection::PostLoad()
```

[Разбор связанной реализации](symbols-1478.md#sym-1477899)

Комментарий исходника

```
~UObject interface
```

<a id="sym-1480234"></a>

## UMovieSceneEventSection::GetEventData

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneEventSection.h, строка 253 · function

```
const FMovieSceneEventSectionData & UMovieSceneEventSection::GetEventData() const
```

Границы Ctags · строки 253–253

```
253 Возвращает EventData
```

<a id="sym-1480235"></a>

## EvaluateChannel

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneEventSection.h, строка 273 · function

```
bool EvaluateChannel(const FMovieSceneEventSectionData * InChannel,FFrameTime InTime,FEventPayload & OutValue)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 273–277

```
276 Возвращает false
```

<a id="sym-1480236"></a>

## ValueExistsAtTime

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneEventSection.h, строка 279 · function

```
bool ValueExistsAtTime(const FMovieSceneEventSectionData * InChannel,FFrameNumber Time,const FEventPayload & Value)
```

AST · строки 279–283

```
282 Возвращает InChannel->GetData().FindKey(Time) != INDEX_NONE
```

<a id="sym-1480237"></a>

## UMovieSceneEventSectionBase::UMovieSceneEventSectionBase

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneEventSectionBase.h, строка 21 · prototype

```
UMovieSceneEventSectionBase::UMovieSceneEventSectionBase(const FObjectInitializer & ObjInit)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477905)

<a id="sym-1480238"></a>

## UMovieSceneEventSectionBase::GetAllEntryPoints

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneEventSectionBase.h, строка 23 · function

```
TArrayView<FMovieSceneEvent> UMovieSceneEventSectionBase::GetAllEntryPoints()
```

AST · строки 23–23

```
23 Возвращает TArrayView<FMovieSceneEvent>()
```

<a id="sym-1480239"></a>

## UMovieSceneEventSectionBase::Serialize

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneEventSectionBase.h, строка 25 · prototype

```
void UMovieSceneEventSectionBase::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477906)

<a id="sym-1480240"></a>

## UMovieSceneEventSectionBase::PostRename

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneEventSectionBase.h, строка 29 · prototype

```
void UMovieSceneEventSectionBase::PostRename(UObject * OldOuter,const FName OldName)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477902)

<a id="sym-1480241"></a>

## UMovieSceneEventSectionBase::PostDuplicate

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneEventSectionBase.h, строка 30 · prototype

```
void UMovieSceneEventSectionBase::PostDuplicate(bool bDuplicateForPIE)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477901)

<a id="sym-1480242"></a>

## UMovieSceneEventSectionBase::RemoveForCook

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneEventSectionBase.h, строка 31 · prototype

```
void UMovieSceneEventSectionBase::RemoveForCook()
```

[Разбор связанной реализации](symbols-1478.md#sym-1477903)

<a id="sym-1480243"></a>

## UMovieSceneEventSectionBase::AttemptUpgrade

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneEventSectionBase.h, строка 33 · prototype

```
void UMovieSceneEventSectionBase::AttemptUpgrade()
```

[Разбор связанной реализации](symbols-1478.md#sym-1477904)

<a id="sym-1480244"></a>

## UMovieSceneEventSectionBase::DECLARE_MULTICAST_DELEGATE_FourParams

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneEventSectionBase.h, строка 35 · prototype

```
UMovieSceneEventSectionBase::DECLARE_MULTICAST_DELEGATE_FourParams(FFixupPayloadParameterNameEvent,UMovieSceneEventSectionBase *,UK2Node *,FName,FName)
```

Явное объявление · строки 35–35

```
Объявляет многоадресный делегат. Аргументы объявления — (FFixupPayloadParameterNameEvent,UMovieSceneEventSectionBase *,UK2Node *,FName,FName). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:76  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type, Param4Type))
```

<a id="sym-1480245"></a>

## UMovieSceneEventSectionBase::DECLARE_DELEGATE_RetVal_OneParam

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneEventSectionBase.h, строка 36 · prototype

```
UMovieSceneEventSectionBase::DECLARE_DELEGATE_RetVal_OneParam(bool,FUpgradeLegacyEventEndpoint,UMovieSceneEventSectionBase *)
```

Явное объявление · строки 36–36

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FUpgradeLegacyEventEndpoint,UMovieSceneEventSectionBase *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1480246"></a>

## UMovieSceneEventSectionBase::DECLARE_DELEGATE_RetVal_OneParam

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneEventSectionBase.h, строка 37 · prototype

```
UMovieSceneEventSectionBase::DECLARE_DELEGATE_RetVal_OneParam(void,FPostDuplicateEvent,UMovieSceneEventSectionBase *)
```

Явное объявление · строки 37–37

```
Объявляет одноадресный делегат. Аргументы объявления — (void,FPostDuplicateEvent,UMovieSceneEventSectionBase *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1480247"></a>

## UMovieSceneEventSectionBase::DECLARE_DELEGATE_RetVal_OneParam

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneEventSectionBase.h, строка 38 · prototype

```
UMovieSceneEventSectionBase::DECLARE_DELEGATE_RetVal_OneParam(void,FRemoveForCookEvent,UMovieSceneEventSectionBase *)
```

Явное объявление · строки 38–38

```
Объявляет одноадресный делегат. Аргументы объявления — (void,FRemoveForCookEvent,UMovieSceneEventSectionBase *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1480248"></a>

## UMovieSceneEventSectionBase::OnUserDefinedPinRenamed

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneEventSectionBase.h, строка 43 · function

```
void UMovieSceneEventSectionBase::OnUserDefinedPinRenamed(UK2Node * InNode,FName OldPinName,FName NewPinName)
```

Передаёт управление FixupPayloadParameterNameEvent.Broadcast с аргументами this, InNode, OldPinName, NewPinName. Сам вызов записан как отдельная инструкция.

AST · строки 43–46

```
45 Вызывает FixupPayloadParameterNameEvent.Broadcast(this, InNode, OldPinName, NewPinName)
```

<a id="sym-1480249"></a>

## UMovieSceneEventSectionBase::OnPostCompile

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneEventSectionBase.h, строка 51 · prototype

```
void UMovieSceneEventSectionBase::OnPostCompile(UBlueprint * Blueprint)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477900)

Комментарий исходника

```
Post compilation handler that is invoked once generated function graphs have been compiled. Fixes up UFunction pointers for each event.
```

<a id="sym-1480250"></a>

## UMovieSceneEventTriggerSection::UMovieSceneEventTriggerSection

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneEventTriggerSection.h, строка 22 · prototype

```
UMovieSceneEventTriggerSection::UMovieSceneEventTriggerSection(const FObjectInitializer & ObjInit)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477907)

<a id="sym-1480251"></a>

## UMovieSceneEventTriggerSection::PopulateEvaluationFieldImpl

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneEventTriggerSection.h, строка 24 · prototype

```
bool UMovieSceneEventTriggerSection::PopulateEvaluationFieldImpl(const TRange<FFrameNumber> & EffectiveRange,const FMovieSceneEvaluationFieldEntityMetaData & InMetaData,FMovieSceneEntityComponentFieldBuilder * OutFieldBuilder)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477909)

<a id="sym-1480252"></a>

## UMovieSceneEventTriggerSection::ImportEntityImpl

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneEventTriggerSection.h, строка 25 · prototype

```
void UMovieSceneEventTriggerSection::ImportEntityImpl(UMovieSceneEntitySystemLinker * EntityLinker,const FEntityImportParams & Params,FImportedEntity * OutImportedEntity)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477908)

<a id="sym-1480253"></a>

## UMovieSceneEventTriggerSection::GetAllEntryPoints

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneEventTriggerSection.h, строка 28 · function

```
TArrayView<FMovieSceneEvent> UMovieSceneEventTriggerSection::GetAllEntryPoints()
```

AST · строки 28–28

```
28 Возвращает EventChannel.GetData().GetValues()
```

<a id="sym-1480254"></a>

## UMovieSceneFadeSection::UMovieSceneFadeSection

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneFadeSection.h, строка 30 · prototype

```
UMovieSceneFadeSection::UMovieSceneFadeSection()
```

[Разбор связанной реализации](symbols-1478.md#sym-1477910)

Комментарий исходника

```
Default constructor.
```

<a id="sym-1480255"></a>

## UMovieSceneFadeSection::ImportEntityImpl

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneFadeSection.h, строка 33 · prototype

```
void UMovieSceneFadeSection::ImportEntityImpl(UMovieSceneEntitySystemLinker * EntityLinker,const FEntityImportParams & Params,FImportedEntity * OutImportedEntity)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477911)

Комментарий исходника

```
IMovieSceneEntityProvider interface
```

<a id="sym-1480256"></a>

## UMovieSceneFloatSection::UMovieSceneFloatSection

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneFloatSection.h, строка 27 · prototype

```
UMovieSceneFloatSection::UMovieSceneFloatSection(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477912)

<a id="sym-1480257"></a>

## UMovieSceneFloatSection::GetChannel

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneFloatSection.h, строка 34 · function

```
FMovieSceneFloatChannel & UMovieSceneFloatSection::GetChannel()
```

Границы Ctags · строки 34–34

```
34 Возвращает FloatCurve
```

<a id="sym-1480258"></a>

## UMovieSceneFloatSection::GetChannel

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneFloatSection.h, строка 35 · function

```
const FMovieSceneFloatChannel & UMovieSceneFloatSection::GetChannel() const
```

Границы Ctags · строки 35–35

```
35 Возвращает FloatCurve
```

<a id="sym-1480259"></a>

## UMovieSceneFloatSection::GetChannelOverrideRegistry

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneFloatSection.h, строка 39 · prototype

```
UMovieSceneSectionChannelOverrideRegistry * UMovieSceneFloatSection::GetChannelOverrideRegistry(bool bCreateIfMissing)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477916)

<a id="sym-1480260"></a>

## UMovieSceneFloatSection::GetChannelOverrideProviderTraits

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneFloatSection.h, строка 40 · prototype

```
UE::MovieScene::FChannelOverrideProviderTraitsHandle UMovieSceneFloatSection::GetChannelOverrideProviderTraits() const
```

[Разбор связанной реализации](symbols-1478.md#sym-1477917)

<a id="sym-1480261"></a>

## UMovieSceneFloatSection::OnChannelOverridesChanged

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneFloatSection.h, строка 41 · prototype

```
void UMovieSceneFloatSection::OnChannelOverridesChanged()
```

[Разбор связанной реализации](symbols-1478.md#sym-1477918)

<a id="sym-1480262"></a>

## UMovieSceneFloatSection::ImportEntityImpl

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneFloatSection.h, строка 55 · prototype

```
void UMovieSceneFloatSection::ImportEntityImpl(UMovieSceneEntitySystemLinker * EntityLinker,const FEntityImportParams & Params,FImportedEntity * OutImportedEntity)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477915)

<a id="sym-1480263"></a>

## UMovieSceneFloatSection::PopulateEvaluationFieldImpl

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneFloatSection.h, строка 56 · prototype

```
bool UMovieSceneFloatSection::PopulateEvaluationFieldImpl(const TRange<FFrameNumber> & EffectiveRange,const FMovieSceneEvaluationFieldEntityMetaData & InMetaData,FMovieSceneEntityComponentFieldBuilder * OutFieldBuilder)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477914)

<a id="sym-1480264"></a>

## UMovieSceneFloatSection::CacheChannelProxy

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneFloatSection.h, строка 58 · prototype

```
EMovieSceneChannelProxyType UMovieSceneFloatSection::CacheChannelProxy()
```

[Разбор связанной реализации](symbols-1478.md#sym-1477913)

<a id="sym-1480265"></a>

## UMovieSceneFloatSection::PostPaste

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneFloatSection.h, строка 61 · prototype

```
void UMovieSceneFloatSection::PostPaste()
```

[Разбор связанной реализации](symbols-1478.md#sym-1477919)

<a id="sym-1480266"></a>

## UMovieSceneIntegerSection::GetChannel

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneIntegerSection.h, строка 29 · function

```
const FMovieSceneIntegerChannel & UMovieSceneIntegerSection::GetChannel() const
```

Границы Ctags · строки 29–29

```
29 Возвращает IntegerCurve
```

<a id="sym-1480267"></a>

## UMovieSceneIntegerSection::ImportEntityImpl

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneIntegerSection.h, строка 34 · prototype

```
void UMovieSceneIntegerSection::ImportEntityImpl(UMovieSceneEntitySystemLinker * EntityLinker,const FEntityImportParams & Params,FImportedEntity * OutImportedEntity)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477922)

Комментарий исходника

```
~ IMovieSceneEntityProvider interface
```

<a id="sym-1480268"></a>

## UMovieSceneIntegerSection::PopulateEvaluationFieldImpl

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneIntegerSection.h, строка 35 · prototype

```
bool UMovieSceneIntegerSection::PopulateEvaluationFieldImpl(const TRange<FFrameNumber> & EffectiveRange,const FMovieSceneEvaluationFieldEntityMetaData & InMetaData,FMovieSceneEntityComponentFieldBuilder * OutFieldBuilder)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477921)

<a id="sym-1480269"></a>

## UMovieSceneLevelVisibilitySection::GetVisibility

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneLevelVisibilitySection.h, строка 40 · prototype

```
ELevelVisibility UMovieSceneLevelVisibilitySection::GetVisibility() const
```

[Разбор связанной реализации](symbols-1478.md#sym-1477924)

<a id="sym-1480270"></a>

## UMovieSceneLevelVisibilitySection::SetVisibility

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneLevelVisibilitySection.h, строка 43 · prototype

```
void UMovieSceneLevelVisibilitySection::SetVisibility(ELevelVisibility InVisibility)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477925)

<a id="sym-1480271"></a>

## UMovieSceneLevelVisibilitySection::GetLevelNames

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneLevelVisibilitySection.h, строка 46 · function

```
const TArray<FName> & UMovieSceneLevelVisibilitySection::GetLevelNames() const
```

Границы Ctags · строки 46–46

```
46 Возвращает LevelNames
```

<a id="sym-1480272"></a>

## UMovieSceneLevelVisibilitySection::SetLevelNames

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneLevelVisibilitySection.h, строка 49 · function

```
void UMovieSceneLevelVisibilitySection::SetLevelNames(const TArray<FName> & InLevelNames)
```

Выполняет присваивание LevelNames из InLevelNames. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 49–49

```
49 Записывает в LevelNames значение InLevelNames
```

<a id="sym-1480273"></a>

## UMovieSceneLevelVisibilitySection::ImportEntityImpl

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneLevelVisibilitySection.h, строка 53 · prototype

```
void UMovieSceneLevelVisibilitySection::ImportEntityImpl(UMovieSceneEntitySystemLinker * EntityLinker,const FEntityImportParams & Params,FImportedEntity * OutImportedEntity)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477926)

<a id="sym-1480274"></a>

## UMovieSceneObjectPropertySection::UMovieSceneObjectPropertySection

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneObjectPropertySection.h, строка 24 · prototype

```
UMovieSceneObjectPropertySection::UMovieSceneObjectPropertySection(const FObjectInitializer & ObjInit)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477927)

<a id="sym-1480275"></a>

## UMovieSceneObjectPropertySection::PostLoad

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneObjectPropertySection.h, строка 27 · prototype

```
void UMovieSceneObjectPropertySection::PostLoad()
```

[Разбор связанной реализации](symbols-1478.md#sym-1477928)

Комментарий исходника

```
~UObject interface
```

<a id="sym-1480276"></a>

## UMovieSceneObjectPropertySection::ImportEntityImpl

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneObjectPropertySection.h, строка 35 · prototype

```
void UMovieSceneObjectPropertySection::ImportEntityImpl(UMovieSceneEntitySystemLinker * EntityLinker,const FEntityImportParams & Params,FImportedEntity * OutImportedEntity)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477930)

<a id="sym-1480277"></a>

## UMovieSceneObjectPropertySection::PopulateEvaluationFieldImpl

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneObjectPropertySection.h, строка 36 · prototype

```
bool UMovieSceneObjectPropertySection::PopulateEvaluationFieldImpl(const TRange<FFrameNumber> & EffectiveRange,const FMovieSceneEvaluationFieldEntityMetaData & InMetaData,FMovieSceneEntityComponentFieldBuilder * OutFieldBuilder)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477929)

<a id="sym-1480278"></a>

## IMovieSceneParameterSectionExtender::ExtendEntity

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneParameterSection.h, строка 33 · prototype

```
void IMovieSceneParameterSectionExtender::ExtendEntity(UMovieSceneParameterSection * Section,UMovieSceneEntitySystemLinker * EntityLinker,const UE::MovieScene::FEntityImportParams & Params,UE::MovieScene::FImportedEntity * OutImportedEntity)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477933)

<a id="sym-1480279"></a>

## IMovieSceneParameterSectionExtender::ExtendEntityImpl

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneParameterSection.h, строка 37 · prototype

```
void IMovieSceneParameterSectionExtender::ExtendEntityImpl(UMovieSceneParameterSection * Section,UMovieSceneEntitySystemLinker * EntityLinker,const UE::MovieScene::FEntityImportParams & Params,UE::MovieScene::FImportedEntity * OutImportedEntity)
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1480280"></a>

## FScalarParameterNameAndValue::FScalarParameterNameAndValue

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneParameterSection.h, строка 48 · function

```
FScalarParameterNameAndValue::FScalarParameterNameAndValue(FName InParameterName,float InValue)
```

AST · строки 48–52

```
50 Записывает в ParameterName значение InParameterName
51 Записывает в Value значение InValue
```

<a id="sym-1480281"></a>

## FBoolParameterNameAndValue::FBoolParameterNameAndValue

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneParameterSection.h, строка 67 · function

```
FBoolParameterNameAndValue::FBoolParameterNameAndValue(FName InParameterName,bool InValue)
```

AST · строки 67–71

```
69 Записывает в ParameterName значение InParameterName
70 Записывает в Value значение InValue
```

<a id="sym-1480282"></a>

## FVector2DParameterNameAndValue::FVector2DParameterNameAndValue

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneParameterSection.h, строка 86 · function

```
FVector2DParameterNameAndValue::FVector2DParameterNameAndValue(FName InParameterName,FVector2D InValue)
```

AST · строки 86–90

```
88 Записывает в ParameterName значение InParameterName
89 Записывает в Value значение InValue
```

<a id="sym-1480283"></a>

## FVectorParameterNameAndValue::FVectorParameterNameAndValue

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneParameterSection.h, строка 105 · function

```
FVectorParameterNameAndValue::FVectorParameterNameAndValue(FName InParameterName,FVector InValue)
```

AST · строки 105–109

```
107 Записывает в ParameterName значение InParameterName
108 Записывает в Value значение InValue
```

<a id="sym-1480284"></a>

## FColorParameterNameAndValue::FColorParameterNameAndValue

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneParameterSection.h, строка 124 · function

```
FColorParameterNameAndValue::FColorParameterNameAndValue(FName InParameterName,FLinearColor InValue)
```

AST · строки 124–128

```
126 Записывает в ParameterName значение InParameterName
127 Записывает в Value значение InValue
```

<a id="sym-1480285"></a>

## FTransformParameterNameAndValue::FTransformParameterNameAndValue

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneParameterSection.h, строка 149 · function

```
FTransformParameterNameAndValue::FTransformParameterNameAndValue(FName InParameterName,const FVector & InTranslation,const FRotator & InRotation,const FVector & InScale)
```

AST · строки 149–154

```
150 Инициализирует — : Translation(InTranslation), Rotation(InRotation), Scale(InScale)
153 Записывает в ParameterName значение InParameterName
```

<a id="sym-1480286"></a>

## FBaseParameterNameAndValue::FBaseParameterNameAndValue

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneParameterSection.h, строка 165 · function

```
GENERATED_USTRUCT_BODY () FBaseParameterNameAndValue::FBaseParameterNameAndValue()
```

AST · строки 165–167

```
166 Инициализирует — : ParameterName(NAME_None)
167 Пустое тело функции.
```

<a id="sym-1480287"></a>

## FBaseParameterNameAndValue::FBaseParameterNameAndValue

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneParameterSection.h, строка 170 · function

```
FBaseParameterNameAndValue::FBaseParameterNameAndValue(FName InParameterName)
```

AST · строки 170–172

```
171 Инициализирует — : ParameterName(InParameterName)
172 Пустое тело функции.
```

<a id="sym-1480288"></a>

## FBoolParameterNameAndCurve::FBoolParameterNameAndCurve

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneParameterSection.h, строка 187 · function

```
GENERATED_USTRUCT_BODY () FBoolParameterNameAndCurve::FBoolParameterNameAndCurve()
```

AST · строки 187–188

```
188 Пустое тело функции.
```

<a id="sym-1480289"></a>

## FBoolParameterNameAndCurve::FBoolParameterNameAndCurve

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneParameterSection.h, строка 190 · function

```
FBoolParameterNameAndCurve::FBoolParameterNameAndCurve(FName InParameterName)
```

AST · строки 190–192

```
191 Инициализирует — : FBaseParameterNameAndValue(InParameterName)
192 Пустое тело функции.
```

<a id="sym-1480290"></a>

## FScalarParameterNameAndCurve::FScalarParameterNameAndCurve

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneParameterSection.h, строка 207 · function

```
GENERATED_USTRUCT_BODY () FScalarParameterNameAndCurve::FScalarParameterNameAndCurve()
```

AST · строки 207–208

```
208 Пустое тело функции.
```

<a id="sym-1480291"></a>

## FScalarParameterNameAndCurve::FScalarParameterNameAndCurve

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneParameterSection.h, строка 210 · function

```
FScalarParameterNameAndCurve::FScalarParameterNameAndCurve(FName InParameterName)
```

AST · строки 210–212

```
211 Инициализирует — : FBaseParameterNameAndValue(InParameterName)
212 Пустое тело функции.
```

<a id="sym-1480292"></a>

## FVector2DParameterNameAndCurves::FVector2DParameterNameAndCurves

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneParameterSection.h, строка 227 · function

```
GENERATED_USTRUCT_BODY () FVector2DParameterNameAndCurves::FVector2DParameterNameAndCurves()
```

AST · строки 227–228

```
228 Пустое тело функции.
```

<a id="sym-1480293"></a>

## FVector2DParameterNameAndCurves::FVector2DParameterNameAndCurves

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneParameterSection.h, строка 230 · function

```
FVector2DParameterNameAndCurves::FVector2DParameterNameAndCurves(FName InParameterName)
```

AST · строки 230–232

```
231 Инициализирует — : FBaseParameterNameAndValue(InParameterName)
232 Пустое тело функции.
```

<a id="sym-1480294"></a>

## FVectorParameterNameAndCurves::FVectorParameterNameAndCurves

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneParameterSection.h, строка 253 · function

```
GENERATED_USTRUCT_BODY () FVectorParameterNameAndCurves::FVectorParameterNameAndCurves()
```

AST · строки 253–254

```
254 Пустое тело функции.
```

<a id="sym-1480295"></a>

## FVectorParameterNameAndCurves::FVectorParameterNameAndCurves

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneParameterSection.h, строка 256 · function

```
FVectorParameterNameAndCurves::FVectorParameterNameAndCurves(FName InParameterName)
```

AST · строки 256–258

```
257 Инициализирует — : FBaseParameterNameAndValue(InParameterName)
258 Пустое тело функции.
```

<a id="sym-1480296"></a>

## FColorParameterNameAndCurves::FColorParameterNameAndCurves

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneParameterSection.h, строка 282 · function

```
GENERATED_USTRUCT_BODY () FColorParameterNameAndCurves::FColorParameterNameAndCurves()
```

AST · строки 282–283

```
283 Пустое тело функции.
```

<a id="sym-1480297"></a>

## FColorParameterNameAndCurves::FColorParameterNameAndCurves

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneParameterSection.h, строка 285 · function

```
FColorParameterNameAndCurves::FColorParameterNameAndCurves(FName InParameterName)
```

AST · строки 285–287

```
286 Инициализирует — : FBaseParameterNameAndValue(InParameterName)
287 Пустое тело функции.
```

<a id="sym-1480298"></a>

## FTransformParameterNameAndCurves::FTransformParameterNameAndCurves

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneParameterSection.h, строка 314 · function

```
GENERATED_USTRUCT_BODY () FTransformParameterNameAndCurves::FTransformParameterNameAndCurves()
```

AST · строки 314–315

```
315 Пустое тело функции.
```

<a id="sym-1480299"></a>

## FTransformParameterNameAndCurves::FTransformParameterNameAndCurves

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneParameterSection.h, строка 317 · function

```
FTransformParameterNameAndCurves::FTransformParameterNameAndCurves(FName InParameterName)
```

AST · строки 317–319

```
318 Инициализирует — : FBaseParameterNameAndValue(InParameterName)
319 Пустое тело функции.
```

<a id="sym-1480300"></a>

## UMovieSceneParameterSection::AddScalarParameterKey

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneParameterSection.h, строка 346 · prototype

```
void UMovieSceneParameterSection::AddScalarParameterKey(FName InParameterName,FFrameNumber InTime,float InValue,EMovieSceneKeyInterpolation DefaultInterpolation=EMovieSceneKeyInterpolation::Auto)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477938)

Комментарий исходника

```
Adds a a key for a specific scalar parameter at the specified time with the specified value.
```

<a id="sym-1480301"></a>

## UMovieSceneParameterSection::AddBoolParameterKey

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneParameterSection.h, строка 350 · prototype

```
void UMovieSceneParameterSection::AddBoolParameterKey(FName InParameterName,FFrameNumber InTime,bool InValue)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477939)

Комментарий исходника

```
Adds a a key for a specific bool parameter at the specified time with the specified value.
```

<a id="sym-1480302"></a>

## UMovieSceneParameterSection::AddVector2DParameterKey

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneParameterSection.h, строка 354 · prototype

```
void UMovieSceneParameterSection::AddVector2DParameterKey(FName InParameterName,FFrameNumber InTime,FVector2D InValue,EMovieSceneKeyInterpolation DefaultInterpolation=EMovieSceneKeyInterpolation::Auto)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477940)

Комментарий исходника

```
Adds a a key for a specific vector2D parameter at the specified time with the specified value.
```

<a id="sym-1480303"></a>

## UMovieSceneParameterSection::AddVectorParameterKey

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneParameterSection.h, строка 358 · prototype

```
void UMovieSceneParameterSection::AddVectorParameterKey(FName InParameterName,FFrameNumber InTime,FVector InValue,EMovieSceneKeyInterpolation DefaultInterpolation=EMovieSceneKeyInterpolation::Auto)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477941)

Комментарий исходника

```
Adds a a key for a specific vector parameter at the specified time with the specified value.
```

<a id="sym-1480304"></a>

## UMovieSceneParameterSection::AddColorParameterKey

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneParameterSection.h, строка 362 · prototype

```
void UMovieSceneParameterSection::AddColorParameterKey(FName InParameterName,FFrameNumber InTime,FLinearColor InValue,EMovieSceneKeyInterpolation DefaultInterpolation=EMovieSceneKeyInterpolation::Auto)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477942)

Комментарий исходника

```
Adds a a key for a specific color parameter at the specified time with the specified value.
```

<a id="sym-1480305"></a>

## UMovieSceneParameterSection::AddTransformParameterKey

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneParameterSection.h, строка 366 · prototype

```
void UMovieSceneParameterSection::AddTransformParameterKey(FName InParameterName,FFrameNumber InTime,const FTransform & InValue,EMovieSceneKeyInterpolation DefaultInterpolation=EMovieSceneKeyInterpolation::Auto)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477943)

Комментарий исходника

```
Adds a a key for a specific color parameter at the specified time with the specified value.
```

<a id="sym-1480306"></a>

## UMovieSceneParameterSection::RemoveScalarParameter

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneParameterSection.h, строка 375 · prototype

```
bool UMovieSceneParameterSection::RemoveScalarParameter(FName InParameterName)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477944)

Комментарий исходника

```
Removes a scalar parameter from this section. 

@param InParameterName The name of the scalar parameter to remove.
@returns True if a parameter with that name was found and removed, otherwise false.
```

<a id="sym-1480307"></a>

## UMovieSceneParameterSection::RemoveBoolParameter

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneParameterSection.h, строка 384 · prototype

```
bool UMovieSceneParameterSection::RemoveBoolParameter(FName InParameterName)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477945)

Комментарий исходника

```
Removes a bool parameter from this section.

@param InParameterName The name of the bool parameter to remove.
@returns True if a parameter with that name was found and removed, otherwise false.
```

<a id="sym-1480308"></a>

## UMovieSceneParameterSection::RemoveVector2DParameter

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneParameterSection.h, строка 393 · prototype

```
bool UMovieSceneParameterSection::RemoveVector2DParameter(FName InParameterName)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477946)

Комментарий исходника

```
Removes a vector2D parameter from this section.

@param InParameterName The name of the vector2D parameter to remove.
@returns True if a parameter with that name was found and removed, otherwise false.
```

<a id="sym-1480309"></a>

## UMovieSceneParameterSection::RemoveVectorParameter

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneParameterSection.h, строка 402 · prototype

```
bool UMovieSceneParameterSection::RemoveVectorParameter(FName InParameterName)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477947)

Комментарий исходника

```
Removes a vector parameter from this section.

@param InParameterName The name of the vector parameter to remove.
@returns True if a parameter with that name was found and removed, otherwise false.
```

<a id="sym-1480310"></a>

## UMovieSceneParameterSection::RemoveColorParameter

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneParameterSection.h, строка 411 · prototype

```
bool UMovieSceneParameterSection::RemoveColorParameter(FName InParameterName)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477948)

Комментарий исходника

```
Removes a color parameter from this section.

@param InParameterName The name of the color parameter to remove.
@returns True if a parameter with that name was found and removed, otherwise false.
```

<a id="sym-1480311"></a>

## UMovieSceneParameterSection::RemoveTransformParameter

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneParameterSection.h, строка 420 · prototype

```
bool UMovieSceneParameterSection::RemoveTransformParameter(FName InParameterName)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477949)

Комментарий исходника

```
Removes a transform parameter from this section.

@param InParameterName The name of the transform parameter to remove.
@returns True if a parameter with that name was found and removed, otherwise false.
```

<a id="sym-1480312"></a>

## UMovieSceneParameterSection::GetScalarParameterNamesAndCurves

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneParameterSection.h, строка 423 · prototype

```
TArray<FScalarParameterNameAndCurve> & UMovieSceneParameterSection::GetScalarParameterNamesAndCurves()
```

[Разбор связанной реализации](symbols-1478.md#sym-1477950)

Комментарий исходника

```
Gets the animated scalar parameters and their associated curves.
```

<a id="sym-1480313"></a>

## UMovieSceneParameterSection::GetScalarParameterNamesAndCurves

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneParameterSection.h, строка 424 · prototype

```
const TArray<FScalarParameterNameAndCurve> & UMovieSceneParameterSection::GetScalarParameterNamesAndCurves() const
```

[Разбор связанной реализации](symbols-1478.md#sym-1477951)

<a id="sym-1480314"></a>

## UMovieSceneParameterSection::GetBoolParameterNamesAndCurves

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneParameterSection.h, строка 427 · prototype

```
TArray<FBoolParameterNameAndCurve> & UMovieSceneParameterSection::GetBoolParameterNamesAndCurves()
```

[Разбор связанной реализации](symbols-1478.md#sym-1477952)

Комментарий исходника

```
Gets the animated bool parameters and their associated curves.
```

<a id="sym-1480315"></a>

## UMovieSceneParameterSection::GetBoolParameterNamesAndCurves

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneParameterSection.h, строка 428 · prototype

```
const TArray<FBoolParameterNameAndCurve> & UMovieSceneParameterSection::GetBoolParameterNamesAndCurves() const
```

[Разбор связанной реализации](symbols-1478.md#sym-1477953)

<a id="sym-1480316"></a>

## UMovieSceneParameterSection::GetVector2DParameterNamesAndCurves

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneParameterSection.h, строка 431 · prototype

```
TArray<FVector2DParameterNameAndCurves> & UMovieSceneParameterSection::GetVector2DParameterNamesAndCurves()
```

[Разбор связанной реализации](symbols-1478.md#sym-1477954)

Комментарий исходника

```
Gets the animated vector2D parameters and their associated curves.
```

<a id="sym-1480317"></a>

## UMovieSceneParameterSection::GetVector2DParameterNamesAndCurves

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneParameterSection.h, строка 432 · prototype

```
const TArray<FVector2DParameterNameAndCurves> & UMovieSceneParameterSection::GetVector2DParameterNamesAndCurves() const
```

[Разбор связанной реализации](symbols-1478.md#sym-1477955)

<a id="sym-1480318"></a>

## UMovieSceneParameterSection::GetVectorParameterNamesAndCurves

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneParameterSection.h, строка 435 · prototype

```
TArray<FVectorParameterNameAndCurves> & UMovieSceneParameterSection::GetVectorParameterNamesAndCurves()
```

[Разбор связанной реализации](symbols-1478.md#sym-1477956)

Комментарий исходника

```
Gets the animated vector parameters and their associated curves.
```

<a id="sym-1480319"></a>

## UMovieSceneParameterSection::GetVectorParameterNamesAndCurves

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneParameterSection.h, строка 436 · prototype

```
const TArray<FVectorParameterNameAndCurves> & UMovieSceneParameterSection::GetVectorParameterNamesAndCurves() const
```

[Разбор связанной реализации](symbols-1478.md#sym-1477957)

<a id="sym-1480320"></a>

## UMovieSceneParameterSection::GetColorParameterNamesAndCurves

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneParameterSection.h, строка 439 · prototype

```
TArray<FColorParameterNameAndCurves> & UMovieSceneParameterSection::GetColorParameterNamesAndCurves()
```

[Разбор связанной реализации](symbols-1478.md#sym-1477958)

Комментарий исходника

```
Gets the animated color parameters and their associated curves.
```

<a id="sym-1480321"></a>

## UMovieSceneParameterSection::GetColorParameterNamesAndCurves

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneParameterSection.h, строка 440 · prototype

```
const TArray<FColorParameterNameAndCurves> & UMovieSceneParameterSection::GetColorParameterNamesAndCurves() const
```

[Разбор связанной реализации](symbols-1478.md#sym-1477959)

<a id="sym-1480322"></a>

## UMovieSceneParameterSection::GetTransformParameterNamesAndCurves

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneParameterSection.h, строка 443 · prototype

```
TArray<FTransformParameterNameAndCurves> & UMovieSceneParameterSection::GetTransformParameterNamesAndCurves()
```

[Разбор связанной реализации](symbols-1478.md#sym-1477960)

Комментарий исходника

```
Gets the animated transform parameters and their associated curves.
```

<a id="sym-1480323"></a>

## UMovieSceneParameterSection::GetTransformParameterNamesAndCurves

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneParameterSection.h, строка 444 · prototype

```
const TArray<FTransformParameterNameAndCurves> & UMovieSceneParameterSection::GetTransformParameterNamesAndCurves() const
```

[Разбор связанной реализации](symbols-1478.md#sym-1477961)

<a id="sym-1480324"></a>

## UMovieSceneParameterSection::GetParameterNames

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneParameterSection.h, строка 448 · prototype

```
void UMovieSceneParameterSection::GetParameterNames(TSet<FName> & ParameterNames) const
```

[Разбор связанной реализации](symbols-1478.md#sym-1477962)

Комментарий исходника

```
Gets the set of all parameter names used by this section.
```

<a id="sym-1480325"></a>

## UMovieSceneParameterSection::ImportEntityImpl

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneParameterSection.h, строка 450 · prototype

```
void UMovieSceneParameterSection::ImportEntityImpl(UMovieSceneEntitySystemLinker * EntityLinker,const FEntityImportParams & Params,FImportedEntity * OutImportedEntity)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477963)

<a id="sym-1480326"></a>

## UMovieSceneParameterSection::PopulateEvaluationFieldImpl

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneParameterSection.h, строка 451 · prototype

```
bool UMovieSceneParameterSection::PopulateEvaluationFieldImpl(const TRange<FFrameNumber> & EffectiveRange,const FMovieSceneEvaluationFieldEntityMetaData & InMetaData,FMovieSceneEntityComponentFieldBuilder * OutFieldBuilder)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477964)

<a id="sym-1480327"></a>

## UMovieSceneParameterSection::ExternalPopulateEvaluationField

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneParameterSection.h, строка 453 · prototype

```
void UMovieSceneParameterSection::ExternalPopulateEvaluationField(const TRange<FFrameNumber> & EffectiveRange,const FMovieSceneEvaluationFieldEntityMetaData & InMetaData,FMovieSceneEntityComponentFieldBuilder * OutFieldBuilder)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477965)

<a id="sym-1480328"></a>

## UMovieSceneParameterSection::Serialize

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneParameterSection.h, строка 458 · prototype

```
void UMovieSceneParameterSection::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477935)

Комментарий исходника

```
~ UMovieSceneSection interface
```

<a id="sym-1480329"></a>

## UMovieSceneParameterSection::PostEditImport

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneParameterSection.h, строка 459 · prototype

```
void UMovieSceneParameterSection::PostEditImport()
```

[Разбор связанной реализации](symbols-1478.md#sym-1477936)

<a id="sym-1480330"></a>

## UMovieSceneParameterSection::ReconstructChannelProxy

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneParameterSection.h, строка 460 · prototype

```
void UMovieSceneParameterSection::ReconstructChannelProxy()
```

[Разбор связанной реализации](symbols-1478.md#sym-1477937)

<a id="sym-1480331"></a>

## FMovieSceneParticleChannel::FMovieSceneParticleChannel

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneParticleSection.h, строка 40 · prototype

```
FMovieSceneParticleChannel::FMovieSceneParticleChannel()
```

[Разбор связанной реализации](symbols-1478.md#sym-1477966)

<a id="sym-1480332"></a>

## AssignValue

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneParticleSection.h, строка 80 · function

```
void AssignValue(FMovieSceneParticleChannel * InChannel,FKeyHandle InKeyHandle,EParticleKey InValue)
```

AST · строки 80–89

```
82 Объявляет — TMovieSceneChannelData<uint8> ChannelData = InChannel->GetData();
83 Объявляет — int32 ValueIndex = ChannelData.GetIndex(InKeyHandle);
85 Если (ValueIndex != INDEX_NONE)
87   Записывает в ChannelData.GetValues()[ValueIndex] значение (uint8)InValue
```

<a id="sym-1480333"></a>

## EvaluateChannel

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneParticleSection.h, строка 91 · function

```
bool EvaluateChannel(const FMovieSceneParticleChannel * InChannel,FFrameTime InTime,EParticleKey & OutValue)
```

AST · строки 91–100

```
93 Объявляет — uint8 RawValue = 0;
94 Если (InChannel->Evaluate(InTime, RawValue))
96   Записывает в OutValue значение (EParticleKey)RawValue
97   Возвращает true
99 Возвращает false
```

<a id="sym-1480334"></a>

## UMovieScenePrimitiveMaterialSection::UMovieScenePrimitiveMaterialSection

Source/Runtime/MovieSceneTracks/Public/Sections/MovieScenePrimitiveMaterialSection.h, строка 19 · prototype

```
UMovieScenePrimitiveMaterialSection::UMovieScenePrimitiveMaterialSection(const FObjectInitializer & ObjInit)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477968)

<a id="sym-1480335"></a>

## UMovieScenePrimitiveMaterialSection::PopulateEvaluationFieldImpl

Source/Runtime/MovieSceneTracks/Public/Sections/MovieScenePrimitiveMaterialSection.h, строка 21 · prototype

```
bool UMovieScenePrimitiveMaterialSection::PopulateEvaluationFieldImpl(const TRange<FFrameNumber> & EffectiveRange,const FMovieSceneEvaluationFieldEntityMetaData & InMetaData,FMovieSceneEntityComponentFieldBuilder * OutFieldBuilder)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477969)

<a id="sym-1480336"></a>

## UMovieScenePrimitiveMaterialSection::ImportEntityImpl

Source/Runtime/MovieSceneTracks/Public/Sections/MovieScenePrimitiveMaterialSection.h, строка 22 · prototype

```
void UMovieScenePrimitiveMaterialSection::ImportEntityImpl(UMovieSceneEntitySystemLinker * Linker,const FEntityImportParams & ImportParams,FImportedEntity * OutImportedEntity)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477970)

<a id="sym-1480337"></a>

## UMovieSceneRotatorSection::UMovieSceneRotatorSection

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneRotatorSection.h, строка 23 · prototype

```
UMovieSceneRotatorSection::UMovieSceneRotatorSection(const FObjectInitializer & InObjectInitializer)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477976)

<a id="sym-1480338"></a>

## UMovieSceneRotatorSection::GetChannelX

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneRotatorSection.h, строка 26 · function

```
const FMovieSceneDoubleChannel & UMovieSceneRotatorSection::GetChannelX() const
```

Возвращает результат индексирования Rotation значением RollChannelIndex. Проверка допустимости индекса внутри оператора [] зависит от типа Rotation.

Границы Ctags · строки 26–29

```
28 Возвращает Rotation[RollChannelIndex]
```

<a id="sym-1480339"></a>

## UMovieSceneRotatorSection::GetChannelY

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneRotatorSection.h, строка 32 · function

```
const FMovieSceneDoubleChannel & UMovieSceneRotatorSection::GetChannelY() const
```

Возвращает результат индексирования Rotation значением PitchChannelIndex. Проверка допустимости индекса внутри оператора [] зависит от типа Rotation.

Границы Ctags · строки 32–35

```
34 Возвращает Rotation[PitchChannelIndex]
```

<a id="sym-1480340"></a>

## UMovieSceneRotatorSection::GetChannelZ

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneRotatorSection.h, строка 38 · function

```
const FMovieSceneDoubleChannel & UMovieSceneRotatorSection::GetChannelZ() const
```

Возвращает результат индексирования Rotation значением YawChannelIndex. Проверка допустимости индекса внутри оператора [] зависит от типа Rotation.

Границы Ctags · строки 38–41

```
40 Возвращает Rotation[YawChannelIndex]
```

<a id="sym-1480341"></a>

## UMovieSceneRotatorSection::GetChannel

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneRotatorSection.h, строка 43 · function

```
const FMovieSceneDoubleChannel & UMovieSceneRotatorSection::GetChannel(int32 InIndex) const
```

Границы Ctags с фрагментами · строки 43–48

```
45 Объявляет — constexpr int32 Size = UE_ARRAY_COUNT(Rotation);
46 Вызывает check(InIndex >= 0 && InIndex < Size)
47 Возвращает Rotation[InIndex]
```

<a id="sym-1480342"></a>

## UMovieSceneRotatorSection::PopulateEvaluationFieldImpl

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneRotatorSection.h, строка 51 · prototype

```
bool UMovieSceneRotatorSection::PopulateEvaluationFieldImpl(const TRange<FFrameNumber> & InEffectiveRange,const FMovieSceneEvaluationFieldEntityMetaData & InMetaData,FMovieSceneEntityComponentFieldBuilder * OutFieldBuilder)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477977)

Комментарий исходника

```
~ Begin IMovieSceneEntityProvider
```

<a id="sym-1480343"></a>

## UMovieSceneRotatorSection::ImportEntityImpl

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneRotatorSection.h, строка 52 · prototype

```
void UMovieSceneRotatorSection::ImportEntityImpl(UMovieSceneEntitySystemLinker * InEntityLinker,const FEntityImportParams & InParams,FImportedEntity * OutImportedEntity)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477978)

<a id="sym-1480344"></a>

## FMovieSceneSkeletalAnimationParams::FMovieSceneSkeletalAnimationParams

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneSkeletalAnimationSection.h, строка 24 · prototype

```
FMovieSceneSkeletalAnimationParams::FMovieSceneSkeletalAnimationParams()
```

[Разбор связанной реализации](symbols-1478.md#sym-1477979)

<a id="sym-1480345"></a>

## FMovieSceneSkeletalAnimationParams::GetDuration

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneSkeletalAnimationSection.h, строка 28 · function

```
float FMovieSceneSkeletalAnimationParams::GetDuration() const
```

AST · строки 28–28

```
28 Возвращает 0.f
```

<a id="sym-1480346"></a>

## FMovieSceneSkeletalAnimationParams::GetSequenceLength

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneSkeletalAnimationSection.h, строка 31 · function

```
float FMovieSceneSkeletalAnimationParams::GetSequenceLength() const
```

AST · строки 31–31

```
31 Возвращает Animation != nullptr ? Animation->GetPlayLength() : 0.f
```

<a id="sym-1480347"></a>

## FMovieSceneSkeletalAnimationParams::MapTimeToAnimation

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneSkeletalAnimationSection.h, строка 37 · prototype

```
double FMovieSceneSkeletalAnimationParams::MapTimeToAnimation(const UMovieSceneSection * InSection,FFrameTime InPosition,FFrameRate InTickResolution,UAnimSequenceBase * OverrideSequence=nullptr) const
```

[Разбор связанной реализации](symbols-1478.md#sym-1477981)

Комментарий исходника

```
Convert a sequence frame to a time in seconds inside the animation clip, taking into account start/end offsets,
looping, etc.
```

<a id="sym-1480348"></a>

## FMovieSceneSkeletalAnimationParams::MapTimeToAnimation

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneSkeletalAnimationSection.h, строка 42 · prototype

```
double FMovieSceneSkeletalAnimationParams::MapTimeToAnimation(FFrameNumber InSectionStartTime,FFrameNumber InSectionEndTime,FFrameTime InPosition,FFrameRate InTickResolution,UAnimSequenceBase * OverrideSequence=nullptr) const
```

[Разбор связанной реализации](symbols-1478.md#sym-1477982)

Комментарий исходника

```
As above, but with already computed section bounds.
```

<a id="sym-1480349"></a>

## FMovieSceneSkeletalAnimationParams::MakeTransform

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneSkeletalAnimationSection.h, строка 47 · prototype

```
FMovieSceneSequenceTransform FMovieSceneSkeletalAnimationParams::MakeTransform(const FFrameRate & OuterFrameRate,const TRange<FFrameNumber> & OuterRange,UAnimSequenceBase * OverrideSequence=nullptr,bool bClampToOuterRange=true,bool bForceLoop=false) const
```

[Разбор связанной реализации](symbols-1478.md#sym-1477980)

Комментарий исходника

```
Make a transform structure from these animation parameters
```

<a id="sym-1480350"></a>

## UMovieSceneSkeletalAnimationSection::MapTimeToAnimation

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneSkeletalAnimationSection.h, строка 123 · prototype

```
double UMovieSceneSkeletalAnimationSection::MapTimeToAnimation(FFrameTime InPosition,FFrameRate InTickResolution) const
```

[Разбор связанной реализации](symbols-1478.md#sym-1477997)

Комментарий исходника

```
Get Frame Time as Animation Time
```

<a id="sym-1480351"></a>

## UMovieSceneSkeletalAnimationSection::GetAnimation

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneSkeletalAnimationSection.h, строка 125 · prototype

```
UAnimSequenceBase * UMovieSceneSkeletalAnimationSection::GetAnimation() const
```

[Разбор связанной реализации](symbols-1478.md#sym-1477984)

<a id="sym-1480352"></a>

## UMovieSceneSkeletalAnimationSection::GetPlaybackAnimation

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneSkeletalAnimationSection.h, строка 126 · prototype

```
UAnimSequenceBase * UMovieSceneSkeletalAnimationSection::GetPlaybackAnimation() const
```

[Разбор связанной реализации](symbols-1478.md#sym-1477985)

<a id="sym-1480353"></a>

## UMovieSceneSkeletalAnimationSection::CacheChannelProxy

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneSkeletalAnimationSection.h, строка 129 · prototype

```
EMovieSceneChannelProxyType UMovieSceneSkeletalAnimationSection::CacheChannelProxy()
```

[Разбор связанной реализации](symbols-1478.md#sym-1477986)

Комментарий исходника

```
~ UMovieSceneSection interface
```

<a id="sym-1480354"></a>

## UMovieSceneSkeletalAnimationSection::SetRange

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneSkeletalAnimationSection.h, строка 130 · prototype

```
void UMovieSceneSkeletalAnimationSection::SetRange(const TRange<FFrameNumber> & NewRange)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477999)

<a id="sym-1480355"></a>

## UMovieSceneSkeletalAnimationSection::SetStartFrame

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneSkeletalAnimationSection.h, строка 131 · prototype

```
void UMovieSceneSkeletalAnimationSection::SetStartFrame(TRangeBound<FFrameNumber> NewStartFrame)
```

[Разбор связанной реализации](symbols-1478.md#sym-1478000)

<a id="sym-1480356"></a>

## UMovieSceneSkeletalAnimationSection::SetEndFrame

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneSkeletalAnimationSection.h, строка 132 · prototype

```
void UMovieSceneSkeletalAnimationSection::SetEndFrame(TRangeBound<FFrameNumber> NewEndFrame)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478001)

<a id="sym-1480357"></a>

## UMovieSceneSkeletalAnimationSection::GetTimeWarp

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneSkeletalAnimationSection.h, строка 133 · prototype

```
FMovieSceneTimeWarpVariant * UMovieSceneSkeletalAnimationSection::GetTimeWarp()
```

[Разбор связанной реализации](symbols-1479.md#sym-1478002)

<a id="sym-1480358"></a>

## UMovieSceneSkeletalAnimationSection::GetSourceObject

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneSkeletalAnimationSection.h, строка 134 · prototype

```
UObject * UMovieSceneSkeletalAnimationSection::GetSourceObject() const
```

[Разбор связанной реализации](symbols-1479.md#sym-1478003)

<a id="sym-1480359"></a>

## UMovieSceneSkeletalAnimationSection::DeleteChannels

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneSkeletalAnimationSection.h, строка 136 · prototype

```
void UMovieSceneSkeletalAnimationSection::DeleteChannels(TArrayView<const FName> ChannelNames)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477987)

<a id="sym-1480360"></a>

## UMovieSceneSkeletalAnimationSection::GetAutoSizeRange

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneSkeletalAnimationSection.h, строка 147 · prototype

```
TOptional<TRange<FFrameNumber>> UMovieSceneSkeletalAnimationSection::GetAutoSizeRange() const
```

[Разбор связанной реализации](symbols-1478.md#sym-1477992)

<a id="sym-1480361"></a>

## UMovieSceneSkeletalAnimationSection::TrimSection

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneSkeletalAnimationSection.h, строка 148 · prototype

```
void UMovieSceneSkeletalAnimationSection::TrimSection(FQualifiedFrameTime TrimTime,bool bTrimLeft,bool bDeleteKeys)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477993)

<a id="sym-1480362"></a>

## UMovieSceneSkeletalAnimationSection::SplitSection

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneSkeletalAnimationSection.h, строка 149 · prototype

```
UMovieSceneSection * UMovieSceneSkeletalAnimationSection::SplitSection(FQualifiedFrameTime SplitTime,bool bDeleteKeys)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477994)

<a id="sym-1480363"></a>

## UMovieSceneSkeletalAnimationSection::GetSnapTimes

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneSkeletalAnimationSection.h, строка 150 · prototype

```
void UMovieSceneSkeletalAnimationSection::GetSnapTimes(TArray<FFrameNumber> & OutSnapTimes,bool bGetSectionBorders) const
```

[Разбор связанной реализации](symbols-1478.md#sym-1477995)

<a id="sym-1480364"></a>

## UMovieSceneSkeletalAnimationSection::GetOffsetTime

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneSkeletalAnimationSection.h, строка 151 · prototype

```
TOptional<FFrameTime> UMovieSceneSkeletalAnimationSection::GetOffsetTime() const
```

[Разбор связанной реализации](symbols-1478.md#sym-1477988)

<a id="sym-1480365"></a>

## UMovieSceneSkeletalAnimationSection::MigrateFrameTimes

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneSkeletalAnimationSection.h, строка 152 · prototype

```
void UMovieSceneSkeletalAnimationSection::MigrateFrameTimes(FFrameRate SourceRate,FFrameRate DestinationRate)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477989)

<a id="sym-1480366"></a>

## UMovieSceneSkeletalAnimationSection::GetTotalWeightValue

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneSkeletalAnimationSection.h, строка 153 · prototype

```
float UMovieSceneSkeletalAnimationSection::GetTotalWeightValue(FFrameTime InTime) const
```

[Разбор связанной реализации](symbols-1478.md#sym-1477998)

<a id="sym-1480367"></a>

## UMovieSceneSkeletalAnimationSection::PostLoad

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneSkeletalAnimationSection.h, строка 156 · prototype

```
void UMovieSceneSkeletalAnimationSection::PostLoad()
```

[Разбор связанной реализации](symbols-1478.md#sym-1477991)

Комментарий исходника

```
~UObject interface
```

<a id="sym-1480368"></a>

## UMovieSceneSkeletalAnimationSection::Serialize

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneSkeletalAnimationSection.h, строка 157 · prototype

```
void UMovieSceneSkeletalAnimationSection::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1478.md#sym-1477990)

<a id="sym-1480369"></a>

## UMovieSceneSkeletalAnimationSection::ImportEntityImpl

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneSkeletalAnimationSection.h, строка 160 · prototype

```
void UMovieSceneSkeletalAnimationSection::ImportEntityImpl(UMovieSceneEntitySystemLinker * EntityLinker,const FEntityImportParams & InParams,FImportedEntity * OutImportedEntity)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478004)

Комментарий исходника

```
~IMovieSceneEntityProvider interface
```

<a id="sym-1480370"></a>

## UMovieSceneSkeletalAnimationSection::PopulateEvaluationFieldImpl

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneSkeletalAnimationSection.h, строка 161 · prototype

```
bool UMovieSceneSkeletalAnimationSection::PopulateEvaluationFieldImpl(const TRange<FFrameNumber> & EffectiveRange,const FMovieSceneEvaluationFieldEntityMetaData & InMetaData,FMovieSceneEntityComponentFieldBuilder * OutFieldBuilder)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478005)

<a id="sym-1480371"></a>

## UMovieSceneSkeletalAnimationSection::PreEditChange

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneSkeletalAnimationSection.h, строка 168 · prototype

```
void UMovieSceneSkeletalAnimationSection::PreEditChange(FProperty * PropertyAboutToChange)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478007)

<a id="sym-1480372"></a>

## UMovieSceneSkeletalAnimationSection::PostEditChangeProperty

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneSkeletalAnimationSection.h, строка 169 · prototype

```
void UMovieSceneSkeletalAnimationSection::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478008)

<a id="sym-1480373"></a>

## UMovieSceneSkeletalAnimationSection::Modify

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneSkeletalAnimationSection.h, строка 172 · prototype

```
bool UMovieSceneSkeletalAnimationSection::Modify(bool bAlwaysMarkDirty=true)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478006)

<a id="sym-1480374"></a>

## UMovieSceneSkeletalAnimationSection::PostEditImport

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneSkeletalAnimationSection.h, строка 175 · prototype

```
void UMovieSceneSkeletalAnimationSection::PostEditImport()
```

[Разбор связанной реализации](symbols-1479.md#sym-1478009)

<a id="sym-1480375"></a>

## UMovieSceneSkeletalAnimationSection::PostEditUndo

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneSkeletalAnimationSection.h, строка 176 · prototype

```
void UMovieSceneSkeletalAnimationSection::PostEditUndo()
```

[Разбор связанной реализации](symbols-1479.md#sym-1478010)

<a id="sym-1480376"></a>

## UMovieSceneSkeletalAnimationSection::GetRootMotionParams

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneSkeletalAnimationSection.h, строка 271 · prototype

```
FMovieSceneSkeletalAnimRootMotionTrackParams * UMovieSceneSkeletalAnimationSection::GetRootMotionParams() const
```

[Разбор связанной реализации](symbols-1479.md#sym-1478013)

Комментарий исходника

```
Functions/params related to root motion calcuations.
```

<a id="sym-1480377"></a>

## UMovieSceneSkeletalAnimationSection::GetRootMotionVelocity

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneSkeletalAnimationSection.h, строка 273 · prototype

```
bool UMovieSceneSkeletalAnimationSection::GetRootMotionVelocity(FFrameTime PreviousTime,FFrameTime CurrentTime,FFrameRate InTickResolution,FTransform & OutVelocity,float & OutWeight) const
```

[Разбор связанной реализации](symbols-1479.md#sym-1478012)

<a id="sym-1480378"></a>

## UMovieSceneSkeletalAnimationSection::SetBoneIndexForRootMotionCalculations

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneSkeletalAnimationSection.h, строка 274 · prototype

```
int32 UMovieSceneSkeletalAnimationSection::SetBoneIndexForRootMotionCalculations(bool bBlendFirstChildOfRoot)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478014)

<a id="sym-1480379"></a>

## UMovieSceneSkeletalAnimationSection::GetRootMotionTransform

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneSkeletalAnimationSection.h, строка 275 · prototype

```
bool UMovieSceneSkeletalAnimationSection::GetRootMotionTransform(FAnimationPoseData & PoseData,FRootMotionTransformParam & InOutParams) const
```

[Разбор связанной реализации](symbols-1479.md#sym-1478016)

<a id="sym-1480380"></a>

## UMovieSceneSkeletalAnimationSection::MatchSectionByBoneTransform

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneSkeletalAnimationSection.h, строка 276 · prototype

```
void UMovieSceneSkeletalAnimationSection::MatchSectionByBoneTransform(USkeletalMeshComponent * SkelMeshComp,FFrameTime CurrentFrame,FFrameRate InTickResolution,const FName & BoneName)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478019)

<a id="sym-1480381"></a>

## UMovieSceneSkeletalAnimationSection::ClearMatchedOffsetTransforms

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneSkeletalAnimationSection.h, строка 279 · prototype

```
void UMovieSceneSkeletalAnimationSection::ClearMatchedOffsetTransforms()
```

[Разбор связанной реализации](symbols-1479.md#sym-1478018)

<a id="sym-1480382"></a>

## UMovieSceneSkeletalAnimationSection::GetRootMotion

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneSkeletalAnimationSection.h, строка 281 · prototype

```
void UMovieSceneSkeletalAnimationSection::GetRootMotion(FFrameTime CurrentTime,FRootMotionParams & OutRootMotionParams) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1480383"></a>

## UMovieSceneSkeletalAnimationSection::ToggleMatchTranslation

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneSkeletalAnimationSection.h, строка 283 · prototype

```
void UMovieSceneSkeletalAnimationSection::ToggleMatchTranslation()
```

[Разбор связанной реализации](symbols-1479.md#sym-1478020)

<a id="sym-1480384"></a>

## UMovieSceneSkeletalAnimationSection::ToggleMatchIncludeZHeight

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneSkeletalAnimationSection.h, строка 285 · prototype

```
void UMovieSceneSkeletalAnimationSection::ToggleMatchIncludeZHeight()
```

[Разбор связанной реализации](symbols-1479.md#sym-1478021)

<a id="sym-1480385"></a>

## UMovieSceneSkeletalAnimationSection::ToggleMatchIncludeYawRotation

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneSkeletalAnimationSection.h, строка 287 · prototype

```
void UMovieSceneSkeletalAnimationSection::ToggleMatchIncludeYawRotation()
```

[Разбор связанной реализации](symbols-1479.md#sym-1478022)

<a id="sym-1480386"></a>

## UMovieSceneSkeletalAnimationSection::ToggleMatchIncludePitchRotation

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneSkeletalAnimationSection.h, строка 289 · prototype

```
void UMovieSceneSkeletalAnimationSection::ToggleMatchIncludePitchRotation()
```

[Разбор связанной реализации](symbols-1479.md#sym-1478023)

<a id="sym-1480387"></a>

## UMovieSceneSkeletalAnimationSection::ToggleMatchIncludeRollRotation

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneSkeletalAnimationSection.h, строка 291 · prototype

```
void UMovieSceneSkeletalAnimationSection::ToggleMatchIncludeRollRotation()
```

[Разбор связанной реализации](symbols-1479.md#sym-1478024)

<a id="sym-1480388"></a>

## UMovieSceneSkeletalAnimationSection::ToggleShowSkeleton

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneSkeletalAnimationSection.h, строка 294 · prototype

```
void UMovieSceneSkeletalAnimationSection::ToggleShowSkeleton()
```

[Разбор связанной реализации](symbols-1479.md#sym-1478025)

<a id="sym-1480389"></a>

## UMovieSceneSkeletalAnimationSection::GetRootMotionStartOffset

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneSkeletalAnimationSection.h, строка 297 · prototype

```
FTransform UMovieSceneSkeletalAnimationSection::GetRootMotionStartOffset() const
```

[Разбор связанной реализации](symbols-1479.md#sym-1478015)

<a id="sym-1480390"></a>

## UMovieSceneSkeletalAnimationSection::MultiplyOutInverseOnNextClips

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneSkeletalAnimationSection.h, строка 300 · prototype

```
void UMovieSceneSkeletalAnimationSection::MultiplyOutInverseOnNextClips(FVector PreviousMatchedLocationOffset,FRotator PreviousMatchedRotationOffset)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478017)

<a id="sym-1480391"></a>

## UMovieSceneSlomoSection::UMovieSceneSlomoSection

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneSlomoSection.h, строка 29 · prototype

```
UMovieSceneSlomoSection::UMovieSceneSlomoSection()
```

[Разбор связанной реализации](symbols-1479.md#sym-1478026)

Комментарий исходника

```
Default constructor.
```

<a id="sym-1480392"></a>

## UMovieSceneSlomoSection::ImportEntityImpl

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneSlomoSection.h, строка 32 · prototype

```
void UMovieSceneSlomoSection::ImportEntityImpl(UMovieSceneEntitySystemLinker * EntityLinker,const FEntityImportParams & Params,FImportedEntity * OutImportedEntity)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478027)

Комментарий исходника

```
IMovieSceneEntityProvider interface
```

<a id="sym-1480393"></a>

## UMovieSceneStringSection::GetChannel

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneStringSection.h, строка 31 · function

```
const FMovieSceneStringChannel & UMovieSceneStringSection::GetChannel() const
```

Границы Ctags · строки 31–31

```
31 Возвращает StringCurve
```

<a id="sym-1480394"></a>

## UMovieSceneStringSection::PopulateEvaluationFieldImpl

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneStringSection.h, строка 34 · prototype

```
bool UMovieSceneStringSection::PopulateEvaluationFieldImpl(const TRange<FFrameNumber> & EffectiveRange,const FMovieSceneEvaluationFieldEntityMetaData & InMetaData,FMovieSceneEntityComponentFieldBuilder * OutFieldBuilder)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478029)

Комментарий исходника

```
~ IMovieSceneEntityProvider interface
```

<a id="sym-1480395"></a>

## UMovieSceneStringSection::ImportEntityImpl

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneStringSection.h, строка 35 · prototype

```
void UMovieSceneStringSection::ImportEntityImpl(UMovieSceneEntitySystemLinker * EntityLinker,const FEntityImportParams & Params,FImportedEntity * OutImportedEntity)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478030)

<a id="sym-1480396"></a>

## UMovieSceneTextSection::UMovieSceneTextSection

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneTextSection.h, строка 18 · prototype

```
UMovieSceneTextSection::UMovieSceneTextSection(const FObjectInitializer & InObjectInitializer)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478031)

<a id="sym-1480397"></a>

## UMovieSceneTextSection::GetChannel

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneTextSection.h, строка 21 · function

```
const FMovieSceneTextChannel & UMovieSceneTextSection::GetChannel() const
```

Границы Ctags · строки 21–24

```
23 Возвращает TextChannel
```

<a id="sym-1480398"></a>

## UMovieSceneTextSection::PopulateEvaluationFieldImpl

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneTextSection.h, строка 27 · prototype

```
bool UMovieSceneTextSection::PopulateEvaluationFieldImpl(const TRange<FFrameNumber> & EffectiveRange,const FMovieSceneEvaluationFieldEntityMetaData & InMetaData,FMovieSceneEntityComponentFieldBuilder * OutFieldBuilder)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478032)

Комментарий исходника

```
~ Begin IMovieSceneEntityProvider
```

<a id="sym-1480399"></a>

## UMovieSceneTextSection::ImportEntityImpl

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneTextSection.h, строка 28 · prototype

```
void UMovieSceneTextSection::ImportEntityImpl(UMovieSceneEntitySystemLinker * EntityLinker,const FEntityImportParams & Params,FImportedEntity * OutImportedEntity)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478033)

<a id="sym-1480400"></a>

## FMovieSceneFloatVectorKeyStructBase::PropagateChanges

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneVectorSection.h, строка 34 · prototype

```
void FMovieSceneFloatVectorKeyStructBase::PropagateChanges(const FPropertyChangedEvent & ChangeEvent)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478047)

<a id="sym-1480401"></a>

## FMovieSceneFloatVectorKeyStructBase::GetPropertyChannelByIndex

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneVectorSection.h, строка 37 · prototype

```
float * FMovieSceneFloatVectorKeyStructBase::GetPropertyChannelByIndex(int32 Index)
```

Явное объявление · строки 37–37

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1480402"></a>

## FMovieSceneVector2fKeyStruct::GetPropertyChannelByIndex

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneVectorSection.h, строка 56 · function

```
float * FMovieSceneVector2fKeyStruct::GetPropertyChannelByIndex(int32 Index)
```

AST · строки 56–56

```
56 Возвращает &Vector[Index]
```

<a id="sym-1480403"></a>

## FMovieSceneVector3fKeyStruct::GetPropertyChannelByIndex

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneVectorSection.h, строка 74 · function

```
float * FMovieSceneVector3fKeyStruct::GetPropertyChannelByIndex(int32 Index)
```

AST · строки 74–74

```
74 Возвращает &Vector[Index]
```

<a id="sym-1480404"></a>

## FMovieSceneVector4fKeyStruct::GetPropertyChannelByIndex

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneVectorSection.h, строка 92 · function

```
float * FMovieSceneVector4fKeyStruct::GetPropertyChannelByIndex(int32 Index)
```

AST · строки 92–92

```
92 Возвращает &Vector[Index]
```

<a id="sym-1480405"></a>

## FMovieSceneDoubleVectorKeyStructBase::PropagateChanges

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneVectorSection.h, строка 112 · prototype

```
void FMovieSceneDoubleVectorKeyStructBase::PropagateChanges(const FPropertyChangedEvent & ChangeEvent)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478048)

<a id="sym-1480406"></a>

## FMovieSceneDoubleVectorKeyStructBase::GetPropertyChannelByIndex

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneVectorSection.h, строка 115 · prototype

```
double * FMovieSceneDoubleVectorKeyStructBase::GetPropertyChannelByIndex(int32 Index)
```

Явное объявление · строки 115–115

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1480407"></a>

## FMovieSceneVector2DKeyStruct::GetPropertyChannelByIndex

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneVectorSection.h, строка 133 · function

```
double * FMovieSceneVector2DKeyStruct::GetPropertyChannelByIndex(int32 Index)
```

AST · строки 133–133

```
133 Возвращает (double*)&Vector[Index]
```

<a id="sym-1480408"></a>

## FMovieSceneVector3dKeyStruct::GetPropertyChannelByIndex

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneVectorSection.h, строка 151 · function

```
double * FMovieSceneVector3dKeyStruct::GetPropertyChannelByIndex(int32 Index)
```

AST · строки 151–151

```
151 Возвращает &Vector[Index]
```

<a id="sym-1480409"></a>

## FMovieSceneVector4dKeyStruct::GetPropertyChannelByIndex

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneVectorSection.h, строка 170 · function

```
double * FMovieSceneVector4dKeyStruct::GetPropertyChannelByIndex(int32 Index)
```

AST · строки 170–170

```
170 Возвращает &Vector[Index]
```

<a id="sym-1480410"></a>

## UMovieSceneFloatVectorSection::SetChannelsUsed

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneVectorSection.h, строка 188 · function

```
void UMovieSceneFloatVectorSection::SetChannelsUsed(int32 InChannelsUsed)
```

AST · строки 188–193

```
190 Вызывает checkf(InChannelsUsed >= 2 && InChannelsUsed <= 4, TEXT("Only 2-4 channels are supported."))
191 Записывает в ChannelsUsed значение InChannelsUsed
192 Вызывает RecreateChannelProxy()
```

<a id="sym-1480411"></a>

## UMovieSceneFloatVectorSection::GetChannelsUsed

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneVectorSection.h, строка 196 · function

```
int32 UMovieSceneFloatVectorSection::GetChannelsUsed() const
```

AST · строки 196–196

```
196 Возвращает ChannelsUsed
```

<a id="sym-1480412"></a>

## UMovieSceneFloatVectorSection::GetChannel

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneVectorSection.h, строка 201 · function

```
const FMovieSceneFloatChannel & UMovieSceneFloatVectorSection::GetChannel(int32 Index) const
```

Границы Ctags · строки 201–205

```
203 Вызывает check(Index >= 0 && Index < GetChannelsUsed())
204 Возвращает Curves[Index]
```

<a id="sym-1480413"></a>

## UMovieSceneFloatVectorSection::Serialize

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneVectorSection.h, строка 210 · prototype

```
void UMovieSceneFloatVectorSection::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478050)

Комментарий исходника

```
~ UMovieSceneSection interface
```

<a id="sym-1480414"></a>

## UMovieSceneFloatVectorSection::PostEditImport

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneVectorSection.h, строка 211 · prototype

```
void UMovieSceneFloatVectorSection::PostEditImport()
```

[Разбор связанной реализации](symbols-1479.md#sym-1478051)

<a id="sym-1480415"></a>

## UMovieSceneFloatVectorSection::GetKeyStruct

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneVectorSection.h, строка 212 · prototype

```
TSharedPtr<FStructOnScope> UMovieSceneFloatVectorSection::GetKeyStruct(TArrayView<const FKeyHandle> KeyHandles)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478053)

<a id="sym-1480416"></a>

## UMovieSceneFloatVectorSection::RecreateChannelProxy

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneVectorSection.h, строка 214 · prototype

```
void UMovieSceneFloatVectorSection::RecreateChannelProxy()
```

[Разбор связанной реализации](symbols-1479.md#sym-1478052)

<a id="sym-1480417"></a>

## UMovieSceneFloatVectorSection::ImportEntityImpl

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneVectorSection.h, строка 219 · prototype

```
void UMovieSceneFloatVectorSection::ImportEntityImpl(UMovieSceneEntitySystemLinker * EntityLinker,const FEntityImportParams & Params,FImportedEntity * OutImportedEntity)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478055)

Комментарий исходника

```
~ IMovieSceneEntityProvider interface
```

<a id="sym-1480418"></a>

## UMovieSceneFloatVectorSection::PopulateEvaluationFieldImpl

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneVectorSection.h, строка 220 · prototype

```
bool UMovieSceneFloatVectorSection::PopulateEvaluationFieldImpl(const TRange<FFrameNumber> & EffectiveRange,const FMovieSceneEvaluationFieldEntityMetaData & InMetaData,FMovieSceneEntityComponentFieldBuilder * OutFieldBuilder)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478054)

<a id="sym-1480419"></a>

## UMovieSceneDoubleVectorSection::SetChannelsUsed

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneVectorSection.h, строка 247 · function

```
void UMovieSceneDoubleVectorSection::SetChannelsUsed(int32 InChannelsUsed)
```

AST · строки 247–252

```
249 Вызывает checkf(InChannelsUsed >= 2 && InChannelsUsed <= 4, TEXT("Only 2-4 channels are supported."))
250 Записывает в ChannelsUsed значение InChannelsUsed
251 Вызывает RecreateChannelProxy()
```

<a id="sym-1480420"></a>

## UMovieSceneDoubleVectorSection::GetChannelsUsed

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneVectorSection.h, строка 255 · function

```
int32 UMovieSceneDoubleVectorSection::GetChannelsUsed() const
```

AST · строки 255–255

```
255 Возвращает ChannelsUsed
```

<a id="sym-1480421"></a>

## UMovieSceneDoubleVectorSection::GetChannel

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneVectorSection.h, строка 260 · function

```
const FMovieSceneDoubleChannel & UMovieSceneDoubleVectorSection::GetChannel(int32 Index) const
```

Границы Ctags · строки 260–264

```
262 Вызывает check(Index >= 0 && Index < GetChannelsUsed())
263 Возвращает Curves[Index]
```

<a id="sym-1480422"></a>

## UMovieSceneDoubleVectorSection::Serialize

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneVectorSection.h, строка 269 · prototype

```
void UMovieSceneDoubleVectorSection::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478057)

Комментарий исходника

```
~ UMovieSceneSection interface
```

<a id="sym-1480423"></a>

## UMovieSceneDoubleVectorSection::PostEditImport

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneVectorSection.h, строка 270 · prototype

```
void UMovieSceneDoubleVectorSection::PostEditImport()
```

[Разбор связанной реализации](symbols-1479.md#sym-1478058)

<a id="sym-1480424"></a>

## UMovieSceneDoubleVectorSection::GetKeyStruct

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneVectorSection.h, строка 271 · prototype

```
TSharedPtr<FStructOnScope> UMovieSceneDoubleVectorSection::GetKeyStruct(TArrayView<const FKeyHandle> KeyHandles)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478060)

<a id="sym-1480425"></a>

## UMovieSceneDoubleVectorSection::RecreateChannelProxy

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneVectorSection.h, строка 273 · prototype

```
void UMovieSceneDoubleVectorSection::RecreateChannelProxy()
```

[Разбор связанной реализации](symbols-1479.md#sym-1478059)

<a id="sym-1480426"></a>

## UMovieSceneDoubleVectorSection::ImportEntityImpl

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneVectorSection.h, строка 278 · prototype

```
void UMovieSceneDoubleVectorSection::ImportEntityImpl(UMovieSceneEntitySystemLinker * EntityLinker,const FEntityImportParams & Params,FImportedEntity * OutImportedEntity)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478062)

Комментарий исходника

```
~ IMovieSceneEntityProvider interface
```

<a id="sym-1480427"></a>

## UMovieSceneDoubleVectorSection::PopulateEvaluationFieldImpl

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneVectorSection.h, строка 279 · prototype

```
bool UMovieSceneDoubleVectorSection::PopulateEvaluationFieldImpl(const TRange<FFrameNumber> & EffectiveRange,const FMovieSceneEvaluationFieldEntityMetaData & InMetaData,FMovieSceneEntityComponentFieldBuilder * OutFieldBuilder)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478061)

<a id="sym-1480428"></a>

## UMovieSceneVisibilitySection::UMovieSceneVisibilitySection

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneVisibilitySection.h, строка 25 · prototype

```
UMovieSceneVisibilitySection::UMovieSceneVisibilitySection(const FObjectInitializer & Init)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478065)

<a id="sym-1480429"></a>

## UMovieSceneVisibilitySection::ImportEntityImpl

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneVisibilitySection.h, строка 30 · prototype

```
void UMovieSceneVisibilitySection::ImportEntityImpl(UMovieSceneEntitySystemLinker * EntityLinker,const FEntityImportParams & Params,FImportedEntity * OutImportedEntity)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478066)

Комментарий исходника

```
IMovieSceneEntityProvider interface
```

<a id="sym-1480430"></a>

## UMovieSceneVisibilitySection::PopulateEvaluationFieldImpl

Source/Runtime/MovieSceneTracks/Public/Sections/MovieSceneVisibilitySection.h, строка 31 · prototype

```
bool UMovieSceneVisibilitySection::PopulateEvaluationFieldImpl(const TRange<FFrameNumber> & EffectiveRange,const FMovieSceneEvaluationFieldEntityMetaData & InMetaData,FMovieSceneEntityComponentFieldBuilder * OutFieldBuilder)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478067)

<a id="sym-1480431"></a>

## UActorReferenceChannelEvaluatorSystem::UActorReferenceChannelEvaluatorSystem

Source/Runtime/MovieSceneTracks/Public/Systems/ActorReferenceChannelEvaluatorSystem.h, строка 19 · prototype

```
UActorReferenceChannelEvaluatorSystem::UActorReferenceChannelEvaluatorSystem(const FObjectInitializer & ObjInit)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478071)

<a id="sym-1480432"></a>

## UActorReferenceChannelEvaluatorSystem::OnSchedulePersistentTasks

Source/Runtime/MovieSceneTracks/Public/Systems/ActorReferenceChannelEvaluatorSystem.h, строка 21 · prototype

```
void UActorReferenceChannelEvaluatorSystem::OnSchedulePersistentTasks(UE::MovieScene::IEntitySystemScheduler * TaskScheduler)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478072)

<a id="sym-1480433"></a>

## UActorReferenceChannelEvaluatorSystem::OnRun

Source/Runtime/MovieSceneTracks/Public/Systems/ActorReferenceChannelEvaluatorSystem.h, строка 22 · prototype

```
void UActorReferenceChannelEvaluatorSystem::OnRun(FSystemTaskPrerequisites & InPrerequisites,FSystemSubsequentTasks & Subsequents)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478073)

<a id="sym-1480434"></a>

## UBoolChannelEvaluatorSystem::UBoolChannelEvaluatorSystem

Source/Runtime/MovieSceneTracks/Public/Systems/BoolChannelEvaluatorSystem.h, строка 23 · prototype

```
UBoolChannelEvaluatorSystem::UBoolChannelEvaluatorSystem(const FObjectInitializer & ObjInit)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478075)

<a id="sym-1480435"></a>

## UBoolChannelEvaluatorSystem::OnSchedulePersistentTasks

Source/Runtime/MovieSceneTracks/Public/Systems/BoolChannelEvaluatorSystem.h, строка 25 · prototype

```
void UBoolChannelEvaluatorSystem::OnSchedulePersistentTasks(UE::MovieScene::IEntitySystemScheduler * TaskScheduler)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478076)

<a id="sym-1480436"></a>

## UBoolChannelEvaluatorSystem::OnRun

Source/Runtime/MovieSceneTracks/Public/Systems/BoolChannelEvaluatorSystem.h, строка 26 · prototype

```
void UBoolChannelEvaluatorSystem::OnRun(FSystemTaskPrerequisites & InPrerequisites,FSystemSubsequentTasks & Subsequents)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478077)

<a id="sym-1480437"></a>

## UByteChannelEvaluatorSystem::UByteChannelEvaluatorSystem

Source/Runtime/MovieSceneTracks/Public/Systems/ByteChannelEvaluatorSystem.h, строка 23 · prototype

```
UByteChannelEvaluatorSystem::UByteChannelEvaluatorSystem(const FObjectInitializer & ObjInit)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478079)

<a id="sym-1480438"></a>

## UByteChannelEvaluatorSystem::OnSchedulePersistentTasks

Source/Runtime/MovieSceneTracks/Public/Systems/ByteChannelEvaluatorSystem.h, строка 25 · prototype

```
void UByteChannelEvaluatorSystem::OnSchedulePersistentTasks(UE::MovieScene::IEntitySystemScheduler * TaskScheduler)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478080)

<a id="sym-1480439"></a>

## UByteChannelEvaluatorSystem::OnRun

Source/Runtime/MovieSceneTracks/Public/Systems/ByteChannelEvaluatorSystem.h, строка 26 · prototype

```
void UByteChannelEvaluatorSystem::OnRun(FSystemTaskPrerequisites & InPrerequisites,FSystemSubsequentTasks & Subsequents)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478081)

<a id="sym-1480440"></a>

## UDoubleChannelEvaluatorSystem::UDoubleChannelEvaluatorSystem

Source/Runtime/MovieSceneTracks/Public/Systems/DoubleChannelEvaluatorSystem.h, строка 40 · prototype

```
UDoubleChannelEvaluatorSystem::UDoubleChannelEvaluatorSystem(const FObjectInitializer & ObjInit)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478087)

<a id="sym-1480441"></a>

## UDoubleChannelEvaluatorSystem::OnSchedulePersistentTasks

Source/Runtime/MovieSceneTracks/Public/Systems/DoubleChannelEvaluatorSystem.h, строка 42 · prototype

```
void UDoubleChannelEvaluatorSystem::OnSchedulePersistentTasks(UE::MovieScene::IEntitySystemScheduler * TaskScheduler)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478090)

<a id="sym-1480442"></a>

## UDoubleChannelEvaluatorSystem::OnRun

Source/Runtime/MovieSceneTracks/Public/Systems/DoubleChannelEvaluatorSystem.h, строка 43 · prototype

```
void UDoubleChannelEvaluatorSystem::OnRun(FSystemTaskPrerequisites & InPrerequisites,FSystemSubsequentTasks & Subsequents)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478091)

<a id="sym-1480443"></a>

## UDoubleChannelEvaluatorSystem::IsRelevantImpl

Source/Runtime/MovieSceneTracks/Public/Systems/DoubleChannelEvaluatorSystem.h, строка 44 · prototype

```
bool UDoubleChannelEvaluatorSystem::IsRelevantImpl(UMovieSceneEntitySystemLinker * InLinker) const
```

[Разбор связанной реализации](symbols-1479.md#sym-1478089)

<a id="sym-1480444"></a>

## UDoubleChannelEvaluatorSystem::RegisterChannelType

Source/Runtime/MovieSceneTracks/Public/Systems/DoubleChannelEvaluatorSystem.h, строка 46 · prototype

```
void UDoubleChannelEvaluatorSystem::RegisterChannelType(TComponentTypeID<UE::MovieScene::FSourceDoubleChannel> SourceChannelType,TComponentTypeID<UE::MovieScene::Interpolation::FCachedInterpolation> CachedInterpolationType,TComponentTypeID<double> ResultType)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478088)

<a id="sym-1480445"></a>

## UDoublePerlinNoiseChannelEvaluatorSystem::UDoublePerlinNoiseChannelEvaluatorSystem

Source/Runtime/MovieSceneTracks/Public/Systems/DoublePerlinNoiseChannelEvaluatorSystem.h, строка 17 · prototype

```
UDoublePerlinNoiseChannelEvaluatorSystem::UDoublePerlinNoiseChannelEvaluatorSystem(const FObjectInitializer & ObjInit)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478093)

<a id="sym-1480446"></a>

## UDoublePerlinNoiseChannelEvaluatorSystem::OnSchedulePersistentTasks

Source/Runtime/MovieSceneTracks/Public/Systems/DoublePerlinNoiseChannelEvaluatorSystem.h, строка 18 · prototype

```
void UDoublePerlinNoiseChannelEvaluatorSystem::OnSchedulePersistentTasks(UE::MovieScene::IEntitySystemScheduler * TaskScheduler)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478094)

<a id="sym-1480447"></a>

## UDoublePerlinNoiseChannelEvaluatorSystem::OnRun

Source/Runtime/MovieSceneTracks/Public/Systems/DoublePerlinNoiseChannelEvaluatorSystem.h, строка 19 · prototype

```
void UDoublePerlinNoiseChannelEvaluatorSystem::OnRun(FSystemTaskPrerequisites & InPrerequisites,FSystemSubsequentTasks & Subsequents)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478095)

<a id="sym-1480448"></a>

## UFloatChannelEvaluatorSystem::UFloatChannelEvaluatorSystem

Source/Runtime/MovieSceneTracks/Public/Systems/FloatChannelEvaluatorSystem.h, строка 36 · prototype

```
UFloatChannelEvaluatorSystem::UFloatChannelEvaluatorSystem(const FObjectInitializer & ObjInit)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478101)

<a id="sym-1480449"></a>

## UFloatChannelEvaluatorSystem::OnSchedulePersistentTasks

Source/Runtime/MovieSceneTracks/Public/Systems/FloatChannelEvaluatorSystem.h, строка 38 · prototype

```
void UFloatChannelEvaluatorSystem::OnSchedulePersistentTasks(UE::MovieScene::IEntitySystemScheduler * TaskScheduler)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478104)

<a id="sym-1480450"></a>

## UFloatChannelEvaluatorSystem::OnRun

Source/Runtime/MovieSceneTracks/Public/Systems/FloatChannelEvaluatorSystem.h, строка 39 · prototype

```
void UFloatChannelEvaluatorSystem::OnRun(FSystemTaskPrerequisites & InPrerequisites,FSystemSubsequentTasks & Subsequents)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478105)

<a id="sym-1480451"></a>

## UFloatChannelEvaluatorSystem::IsRelevantImpl

Source/Runtime/MovieSceneTracks/Public/Systems/FloatChannelEvaluatorSystem.h, строка 40 · prototype

```
bool UFloatChannelEvaluatorSystem::IsRelevantImpl(UMovieSceneEntitySystemLinker * InLinker) const
```

[Разбор связанной реализации](symbols-1479.md#sym-1478103)

<a id="sym-1480452"></a>

## UFloatChannelEvaluatorSystem::RegisterChannelType

Source/Runtime/MovieSceneTracks/Public/Systems/FloatChannelEvaluatorSystem.h, строка 42 · prototype

```
void UFloatChannelEvaluatorSystem::RegisterChannelType(TComponentTypeID<UE::MovieScene::FSourceFloatChannel> SourceChannelType,TComponentTypeID<UE::MovieScene::Interpolation::FCachedInterpolation> CachedInterpolationType,TComponentTypeID<double> ResultType)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478102)

<a id="sym-1480453"></a>

## UFloatPerlinNoiseChannelEvaluatorSystem::UFloatPerlinNoiseChannelEvaluatorSystem

Source/Runtime/MovieSceneTracks/Public/Systems/FloatPerlinNoiseChannelEvaluatorSystem.h, строка 17 · prototype

```
UFloatPerlinNoiseChannelEvaluatorSystem::UFloatPerlinNoiseChannelEvaluatorSystem(const FObjectInitializer & ObjInit)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478107)

<a id="sym-1480454"></a>

## UFloatPerlinNoiseChannelEvaluatorSystem::OnSchedulePersistentTasks

Source/Runtime/MovieSceneTracks/Public/Systems/FloatPerlinNoiseChannelEvaluatorSystem.h, строка 19 · prototype

```
void UFloatPerlinNoiseChannelEvaluatorSystem::OnSchedulePersistentTasks(UE::MovieScene::IEntitySystemScheduler * TaskScheduler)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478108)

<a id="sym-1480455"></a>

## UFloatPerlinNoiseChannelEvaluatorSystem::OnRun

Source/Runtime/MovieSceneTracks/Public/Systems/FloatPerlinNoiseChannelEvaluatorSystem.h, строка 20 · prototype

```
void UFloatPerlinNoiseChannelEvaluatorSystem::OnRun(FSystemTaskPrerequisites & InPrerequisites,FSystemSubsequentTasks & Subsequents)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478109)

<a id="sym-1480456"></a>

## UIntegerChannelEvaluatorSystem::UIntegerChannelEvaluatorSystem

Source/Runtime/MovieSceneTracks/Public/Systems/IntegerChannelEvaluatorSystem.h, строка 21 · prototype

```
UIntegerChannelEvaluatorSystem::UIntegerChannelEvaluatorSystem(const FObjectInitializer & ObjInit)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478111)

<a id="sym-1480457"></a>

## UIntegerChannelEvaluatorSystem::OnSchedulePersistentTasks

Source/Runtime/MovieSceneTracks/Public/Systems/IntegerChannelEvaluatorSystem.h, строка 23 · prototype

```
void UIntegerChannelEvaluatorSystem::OnSchedulePersistentTasks(UE::MovieScene::IEntitySystemScheduler * TaskScheduler)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478112)

<a id="sym-1480458"></a>

## UIntegerChannelEvaluatorSystem::OnRun

Source/Runtime/MovieSceneTracks/Public/Systems/IntegerChannelEvaluatorSystem.h, строка 24 · prototype

```
void UIntegerChannelEvaluatorSystem::OnRun(FSystemTaskPrerequisites & InPrerequisites,FSystemSubsequentTasks & Subsequents)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478113)

<a id="sym-1480459"></a>

## UMovieScene3DTransformPropertySystem::UMovieScene3DTransformPropertySystem

Source/Runtime/MovieSceneTracks/Public/Systems/MovieScene3DTransformPropertySystem.h, строка 16 · prototype

```
UMovieScene3DTransformPropertySystem::UMovieScene3DTransformPropertySystem(const FObjectInitializer & ObjInit)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478114)

<a id="sym-1480460"></a>

## UMovieScene3DTransformPropertySystem::OnRun

Source/Runtime/MovieSceneTracks/Public/Systems/MovieScene3DTransformPropertySystem.h, строка 18 · prototype

```
void UMovieScene3DTransformPropertySystem::OnRun(FSystemTaskPrerequisites & InPrerequisites,FSystemSubsequentTasks & Subsequents)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478115)

<a id="sym-1480461"></a>

## UMovieSceneActorReferencePropertySystem::UMovieSceneActorReferencePropertySystem

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneActorReferencePropertySystem.h, строка 14 · prototype

```
UMovieSceneActorReferencePropertySystem::UMovieSceneActorReferencePropertySystem(const FObjectInitializer & ObjInit)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478116)

<a id="sym-1480462"></a>

## UMovieSceneActorReferencePropertySystem::OnRun

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneActorReferencePropertySystem.h, строка 16 · prototype

```
void UMovieSceneActorReferencePropertySystem::OnRun(FSystemTaskPrerequisites & InPrerequisites,FSystemSubsequentTasks & Subsequents)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478117)

<a id="sym-1480463"></a>

## UMovieSceneBaseValueEvaluatorSystem::UMovieSceneBaseValueEvaluatorSystem

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneBaseValueEvaluatorSystem.h, строка 23 · prototype

```
UMovieSceneBaseValueEvaluatorSystem::UMovieSceneBaseValueEvaluatorSystem(const FObjectInitializer & ObjInit)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478167)

<a id="sym-1480464"></a>

## UMovieSceneBaseValueEvaluatorSystem::OnRun

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneBaseValueEvaluatorSystem.h, строка 25 · prototype

```
void UMovieSceneBaseValueEvaluatorSystem::OnRun(FSystemTaskPrerequisites & InPrerequisites,FSystemSubsequentTasks & Subsequents)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478168)

<a id="sym-1480465"></a>

## UE::MovieScene::TSimpleBlendResultTraits::ZeroAccumulationBuffer

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneBlenderSystemHelper.h, строка 36 · function

```
void UE::MovieScene::TSimpleBlendResultTraits::ZeroAccumulationBuffer(TArrayView<TSimpleBlendResult<PropertyType>> Buffer)
```

AST · строки 36–42

```
38 Если (Buffer.Num() > 0)
40   Вызывает FMemory::Memzero(Buffer.GetData(), sizeof(TSimpleBlendResult<PropertyType>) * Buffer.Num())
```

<a id="sym-1480466"></a>

## UE::MovieScene::TSimpleBlendResultTraits::AccumulateResult

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneBlenderSystemHelper.h, строка 45 · function

```
void UE::MovieScene::TSimpleBlendResultTraits::AccumulateResult(TSimpleBlendResult<PropertyType> & InOutValue,typename TCallTraits<PropertyType>::ParamType Contributor)
```

AST · строки 45–49

```
47 Обновляет InOutValue.Value операцией += с Contributor
48 Операция — ++InOutValue.NumContributors
```

<a id="sym-1480467"></a>

## UE::MovieScene::TSimpleBlendResultTraits::BlendResult

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneBlenderSystemHelper.h, строка 52 · function

```
PropertyType UE::MovieScene::TSimpleBlendResultTraits::BlendResult(const TSimpleBlendResult<PropertyType> & InResult)
```

AST · строки 52–55

```
54 Возвращает InResult.Value / InResult.NumContributors
```

<a id="sym-1480468"></a>

## UE::MovieScene::TSimpleBlenderGatherResults::TSimpleBlenderGatherResults

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneBlenderSystemHelper.h, строка 64 · function

```
UE::MovieScene::TSimpleBlenderGatherResults::TSimpleBlenderGatherResults(FMovieSceneBlenderSystemID InSystemID,TArray<TSimpleBlendResult<PropertyType>> & InBlendChannelResults)
```

AST · строки 64–67

```
65 Инициализирует — : SystemID(InSystemID) , BlendChannelResults(InBlendChannelResults)
67 Пустое тело функции.
```

<a id="sym-1480469"></a>

## UE::MovieScene::TSimpleBlenderGatherResults::ForEachEntity

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneBlenderSystemHelper.h, строка 69 · function

```
void UE::MovieScene::TSimpleBlenderGatherResults::ForEachEntity(FMovieSceneBlendChannelID BlendChannelInput,PropertyType Value) const
```

AST · строки 69–76

```
71 Вызывает ensureMsgf(BlendChannelInput.SystemID == SystemID, TEXT("Overriding the standard blender system of standard types isn't supported."))
72 Если (ensure(BlendChannelResults.IsValidIndex(BlendChannelInput.ChannelID)))
74   Вызывает ResultTraits::AccumulateResult(BlendChannelResults[BlendChannelInput.ChannelID], Value)
```

<a id="sym-1480470"></a>

## UE::MovieScene::TSimpleBlenderCombineResults::TSimpleBlenderCombineResults

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneBlenderSystemHelper.h, строка 85 · function

```
UE::MovieScene::TSimpleBlenderCombineResults::TSimpleBlenderCombineResults(FMovieSceneBlenderSystemID InSystemID,TArray<TSimpleBlendResult<PropertyType>> & InBlendChannelResults)
```

AST · строки 85–88

```
86 Инициализирует — : SystemID(InSystemID) , BlendChannelResults(InBlendChannelResults)
88 Пустое тело функции.
```

<a id="sym-1480471"></a>

## UE::MovieScene::TSimpleBlenderCombineResults::ForEachEntity

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneBlenderSystemHelper.h, строка 90 · function

```
void UE::MovieScene::TSimpleBlenderCombineResults::ForEachEntity(FMovieSceneBlendChannelID BlendChannelOutput,PropertyType & OutValue) const
```

AST · строки 90–97

```
92 Вызывает ensureMsgf(BlendChannelOutput.SystemID == SystemID, TEXT("Overriding the standard blender system of standard types isn't supported."))
93 Если (ensure(BlendChannelResults.IsValidIndex(BlendChannelOutput.ChannelID)))
95   Записывает в OutValue значение ResultTraits::BlendResult(BlendChannelResults[BlendChannelOutput.ChannelID])
```

<a id="sym-1480472"></a>

## UE::MovieScene::TSimpleBlenderSystemImpl::TSimpleBlenderSystemImpl

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneBlenderSystemHelper.h, строка 114 · function

```
UE::MovieScene::TSimpleBlenderSystemImpl::TSimpleBlenderSystemImpl()
```

AST · строки 114–116

```
115 Инициализирует — : BlenderSystem(nullptr)
116 Пустое тело функции.
```

<a id="sym-1480473"></a>

## UE::MovieScene::TSimpleBlenderSystemImpl::Setup

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneBlenderSystemHelper.h, строка 125 · function

```
void UE::MovieScene::TSimpleBlenderSystemImpl::Setup(UMovieSceneBlenderSystem * InBlenderSystem,TComponentTypeID<PropertyType> InResultComponentID,UClass * ChannelEvaluatorSystem=nullptr)
```

AST · строки 125–134

```
127 Записывает в BlenderSystem значение InBlenderSystem
128 Записывает в ResultComponentID значение InResultComponentID
130 Если (ChannelEvaluatorSystem && BlenderSystem->HasAnyFlags(RF_ClassDefaultObject))
132   Вызывает BlenderSystem->DefineImplicitPrerequisite(ChannelEvaluatorSystem, BlenderSystem->GetClass())
```

<a id="sym-1480474"></a>

## UE::MovieScene::TSimpleBlenderSystemImpl::Schedule

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneBlenderSystemHelper.h, строка 136 · function

```
void UE::MovieScene::TSimpleBlenderSystemImpl::Schedule(UMovieSceneEntitySystemLinker * Linker,TBitArray<> & AllocatedBlendChannels,IEntitySystemScheduler * TaskScheduler)
```

AST · строки 136–186

```
138 Объявляет — using namespace UE::MovieScene;
141 Объявляет — const int32 MaximumNumBlends = AllocatedBlendChannels.Num();
142 Если (MaximumNumBlends == 0)
144   Завершает вызов без значения
147 Объявляет — const FBuiltInComponentTypes* BuiltInComponents = FBuiltInComponentTypes::Get();
149 Вызывает BlendChannelResults.Reset()
151 Объявляет — const bool bHasChannels = Linker->EntityManager.Contains(FEntityComponentFilter().All({ ResultComponentID, BlenderSystem->GetBlenderTypeTag(), BuiltInComponents->BlendChannelInput }));
155 Если (bHasChannels)
157   Вызывает BlendChannelResults.SetNum(MaximumNumBlends)
161 Объявляет — FTaskID ResetWeightsTask = TaskScheduler->AddMemberFunctionTask( FTaskParams(TEXT("Reset Simple Blender Weights")), this, &TSimpleBlenderSystemImpl::ZeroAccumulationBuffers);
166 Объявляет — FTaskID AccumulateTask = FEntityTaskBuilder() .Read(BuiltInComponents->BlendChannelInput) .Read(ResultComponentID) .FilterAll({ BlenderSystem->GetBlenderTypeTag() }) .FilterNone({ BuiltInComponents->Tags.Ignored }) .template Schedule_PerEntity<FGatherResults>( &Linker->EntityManager, TaskScheduler, BlenderSystem->GetBlenderSystemID(), BlendChannelResults);
174 Вызывает TaskScheduler->AddPrerequisite(ResetWeightsTask, AccumulateTask)
177 Объявляет — FTaskID CombineTask = FEntityTaskBuilder() .Read(BuiltInComponents->BlendChannelOutput) .Write(ResultComponentID) .FilterAll({ BlenderSystem->GetBlenderTypeTag() }) .FilterNone({ BuiltInComponents->Tags.Ignored }) .template Fork_PerEntity<FCombineResults>( &Linker->EntityManager, TaskScheduler, BlenderSystem->GetBlenderSystemID(), BlendChannelResults);
185 Вызывает TaskScheduler->AddPrerequisite(AccumulateTask, CombineTask)
```

<a id="sym-1480475"></a>

## UE::MovieScene::TSimpleBlenderSystemImpl::Run

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneBlenderSystemHelper.h, строка 191 · function

```
void UE::MovieScene::TSimpleBlenderSystemImpl::Run(UMovieSceneEntitySystemLinker * Linker,TBitArray<> & AllocatedBlendChannels,FSystemTaskPrerequisites & InPrerequisites,FSystemSubsequentTasks & Subsequents)
```

AST · строки 191–247

```
193 Объявляет — using namespace UE::MovieScene;
196 Объявляет — const int32 MaximumNumBlends = AllocatedBlendChannels.Num();
197 Если (MaximumNumBlends == 0)
199   Завершает вызов без значения
202 Объявляет — const FBuiltInComponentTypes* BuiltInComponents = FBuiltInComponentTypes::Get();
205 Если (ChannelRelevancyCache.Update(Linker->EntityManager) == ECachedEntityManagerState::Stale)
207   Вызывает BlendChannelResults.Reset()
209   Объявляет — const bool bHasChannels = Linker->EntityManager.Contains(FEntityComponentFilter().All({ ResultComponentID, BlenderSystem->GetBlenderTypeTag(), BuiltInComponents->BlendChannelInput }));
213   Если (bHasChannels)
215     Вызывает BlendChannelResults.SetNum(MaximumNumBlends)
219 Операция — using FResultTraits = TSimpleBlendResultTraits<PropertyType>;
222 Вызывает FResultTraits::ZeroAccumulationBuffer(MakeArrayView(BlendChannelResults))
225 Объявляет — FSystemTaskPrerequisites Prereqs;
227 Объявляет — FGraphEventRef Task = FEntityTaskBuilder() .Read(BuiltInComponents->BlendChannelInput) .Read(ResultComponentID) .FilterAll({ BlenderSystem->GetBlenderTypeTag() }) .FilterNone({ BuiltInComponents->Tags.Ignored }) .template Dispatch_PerEntity<FGatherResults>( &Linker->EntityManager, InPrerequisites, nullptr, BlenderSystem->GetBlenderSystemID(), BlendChannelResults);
234 Если (Task)
236   Вызывает Prereqs.AddRootTask(Task)
240 Вызывает FEntityTaskBuilder() .Read(BuiltInComponents->BlendChannelOutput) .Write(ResultComponentID) .FilterAll({ BlenderSystem->GetBlenderTypeTag() }) .FilterNone({ BuiltInComponents->Tags.Ignored }) .template Dispatch_PerEntity<FCombineResults>( &Linker->EntityManager, Prereqs, &Subsequents, BlenderSystem->GetBlenderSystemID(), BlendChannelResults)
```

<a id="sym-1480476"></a>

## UE::MovieScene::TSimpleBlenderSystemImpl::ZeroAccumulationBuffers

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneBlenderSystemHelper.h, строка 249 · function

```
void UE::MovieScene::TSimpleBlenderSystemImpl::ZeroAccumulationBuffers()
```

AST · строки 249–253

```
251 Операция — using FResultTraits = TSimpleBlendResultTraits<PropertyType>;
252 Вызывает FResultTraits::ZeroAccumulationBuffer(MakeArrayView(BlendChannelResults))
```

<a id="sym-1480477"></a>

## UMovieSceneBoolPropertySystem::UMovieSceneBoolPropertySystem

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneBoolPropertySystem.h, строка 15 · prototype

```
UMovieSceneBoolPropertySystem::UMovieSceneBoolPropertySystem(const FObjectInitializer & ObjInit)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478169)

<a id="sym-1480478"></a>

## UMovieSceneBoolPropertySystem::OnRun

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneBoolPropertySystem.h, строка 17 · prototype

```
void UMovieSceneBoolPropertySystem::OnRun(FSystemTaskPrerequisites & InPrerequisites,FSystemSubsequentTasks & Subsequents)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478170)

<a id="sym-1480479"></a>

## UMovieSceneBytePropertySystem::UMovieSceneBytePropertySystem

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneBytePropertySystem.h, строка 13 · prototype

```
UMovieSceneBytePropertySystem::UMovieSceneBytePropertySystem(const FObjectInitializer & ObjInit)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478171)

<a id="sym-1480480"></a>

## UMovieSceneBytePropertySystem::OnRun

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneBytePropertySystem.h, строка 15 · prototype

```
void UMovieSceneBytePropertySystem::OnRun(FSystemTaskPrerequisites & InPrerequisites,FSystemSubsequentTasks & Subsequents)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478172)

<a id="sym-1480481"></a>

## UE::MovieScene::FCameraShakePreviewerLinkerExtension::GetExtensionID

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneCameraShakeSystem.h, строка 29 · prototype

```
TEntitySystemLinkerExtensionID<FCameraShakePreviewerLinkerExtension> UE::MovieScene::FCameraShakePreviewerLinkerExtension::GetExtensionID()
```

[Разбор связанной реализации](symbols-1479.md#sym-1478183)

Комментарий исходника

```
The ID of this extension
```

<a id="sym-1480482"></a>

## UE::MovieScene::FCameraShakePreviewerLinkerExtension::GetOrCreateExtension

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneCameraShakeSystem.h, строка 32 · prototype

```
TSharedPtr<FCameraShakePreviewerLinkerExtension> UE::MovieScene::FCameraShakePreviewerLinkerExtension::GetOrCreateExtension(UMovieSceneEntitySystemLinker * Linker)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478184)

Комментарий исходника

```
Get the extension from the given linker, or create a new one
```

<a id="sym-1480483"></a>

## UE::MovieScene::FCameraShakePreviewerLinkerExtension::FCameraShakePreviewerLinkerExtension

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneCameraShakeSystem.h, строка 35 · prototype

```
UE::MovieScene::FCameraShakePreviewerLinkerExtension::FCameraShakePreviewerLinkerExtension(UMovieSceneEntitySystemLinker * Linker)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478185)

Комментарий исходника

```
Constructor
```

<a id="sym-1480484"></a>

## UE::MovieScene::FCameraShakePreviewerLinkerExtension::~FCameraShakePreviewerLinkerExtension

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneCameraShakeSystem.h, строка 37 · prototype

```
UE::MovieScene::FCameraShakePreviewerLinkerExtension::~FCameraShakePreviewerLinkerExtension()
```

[Разбор связанной реализации](symbols-1479.md#sym-1478186)

Комментарий исходника

```
Destructor
```

<a id="sym-1480485"></a>

## UE::MovieScene::FCameraShakePreviewerLinkerExtension::FindPreviewer

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneCameraShakeSystem.h, строка 40 · prototype

```
TSharedPtr<FCameraShakePreviewer> UE::MovieScene::FCameraShakePreviewerLinkerExtension::FindPreviewer(FInstanceHandle InstanceHandle)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478187)

Комментарий исходника

```
Find the previewer for the given sequence instance, if it has already been created
```

<a id="sym-1480486"></a>

## UE::MovieScene::FCameraShakePreviewerLinkerExtension::GetPreviewer

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneCameraShakeSystem.h, строка 42 · prototype

```
TSharedRef<FCameraShakePreviewer> UE::MovieScene::FCameraShakePreviewerLinkerExtension::GetPreviewer(FInstanceHandle InstanceHandle)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478188)

Комментарий исходника

```
Get or create the previewer for the given sequence instance
```

<a id="sym-1480487"></a>

## UE::MovieScene::FCameraShakePreviewerLinkerExtension::UpdateAllPreviewers

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneCameraShakeSystem.h, строка 44 · prototype

```
void UE::MovieScene::FCameraShakePreviewerLinkerExtension::UpdateAllPreviewers()
```

[Разбор связанной реализации](symbols-1479.md#sym-1478190)

Комментарий исходника

```
Update all previewers by using the update context of each matching sequence instance
```

<a id="sym-1480488"></a>

## UE::MovieScene::FCameraShakePreviewerLinkerExtension::HasAnyShake

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneCameraShakeSystem.h, строка 46 · prototype

```
bool UE::MovieScene::FCameraShakePreviewerLinkerExtension::HasAnyShake() const
```

[Разбор связанной реализации](symbols-1479.md#sym-1478191)

Комментарий исходника

```
Whether there is any previewer with any shake
```

<a id="sym-1480489"></a>

## UE::MovieScene::FCameraShakePreviewerLinkerExtension::OnLevelViewportClientListChanged

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneCameraShakeSystem.h, строка 49 · prototype

```
void UE::MovieScene::FCameraShakePreviewerLinkerExtension::OnLevelViewportClientListChanged()
```

[Разбор связанной реализации](symbols-1479.md#sym-1478192)

<a id="sym-1480490"></a>

## UMovieSceneCameraShakeInstantiatorSystem::UMovieSceneCameraShakeInstantiatorSystem

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneCameraShakeSystem.h, строка 68 · prototype

```
UMovieSceneCameraShakeInstantiatorSystem::UMovieSceneCameraShakeInstantiatorSystem(const FObjectInitializer & ObjInit)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478194)

<a id="sym-1480491"></a>

## UMovieSceneCameraShakeInstantiatorSystem::IsRelevantImpl

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneCameraShakeSystem.h, строка 70 · prototype

```
bool UMovieSceneCameraShakeInstantiatorSystem::IsRelevantImpl(UMovieSceneEntitySystemLinker * InLinker) const
```

[Разбор связанной реализации](symbols-1479.md#sym-1478195)

<a id="sym-1480492"></a>

## UMovieSceneCameraShakeInstantiatorSystem::OnLink

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneCameraShakeSystem.h, строка 71 · prototype

```
void UMovieSceneCameraShakeInstantiatorSystem::OnLink()
```

[Разбор связанной реализации](symbols-1479.md#sym-1478196)

<a id="sym-1480493"></a>

## UMovieSceneCameraShakeInstantiatorSystem::OnUnlink

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneCameraShakeSystem.h, строка 72 · prototype

```
void UMovieSceneCameraShakeInstantiatorSystem::OnUnlink()
```

[Разбор связанной реализации](symbols-1479.md#sym-1478197)

<a id="sym-1480494"></a>

## UMovieSceneCameraShakeInstantiatorSystem::OnRun

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneCameraShakeSystem.h, строка 74 · prototype

```
void UMovieSceneCameraShakeInstantiatorSystem::OnRun(FSystemTaskPrerequisites & InPrerequisites,FSystemSubsequentTasks & Subsequents)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478198)

<a id="sym-1480495"></a>

## UMovieSceneCameraShakeInstantiatorSystem::AddShakeTrigger

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneCameraShakeSystem.h, строка 77 · prototype

```
void UMovieSceneCameraShakeInstantiatorSystem::AddShakeTrigger(UE::MovieScene::FInstanceHandle InInstance,const FGuid & ObjectBindingID,const FFrameTime & InTime,const FMovieSceneCameraShakeSourceTrigger & InTrigger)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478200)

Комментарий исходника

```
Add a fire-and-forget shake trigger
```

<a id="sym-1480496"></a>

## UMovieSceneCameraShakeInstantiatorSystem::TriggerOneShotShakes

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneCameraShakeSystem.h, строка 80 · prototype

```
void UMovieSceneCameraShakeInstantiatorSystem::TriggerOneShotShakes()
```

[Разбор связанной реализации](symbols-1479.md#sym-1478201)

<a id="sym-1480497"></a>

## UMovieSceneCameraShakeInstantiatorSystem::OnObjectsReplaced

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneCameraShakeSystem.h, строка 83 · prototype

```
void UMovieSceneCameraShakeInstantiatorSystem::OnObjectsReplaced(const TMap<UObject *,UObject * > & ReplacementMap)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478202)

<a id="sym-1480498"></a>

## UMovieSceneCameraShakeEvaluatorSystem::UMovieSceneCameraShakeEvaluatorSystem

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneCameraShakeSystem.h, строка 116 · prototype

```
UMovieSceneCameraShakeEvaluatorSystem::UMovieSceneCameraShakeEvaluatorSystem(const FObjectInitializer & ObjInit)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478211)

<a id="sym-1480499"></a>

## UMovieSceneCameraShakeEvaluatorSystem::OnLink

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneCameraShakeSystem.h, строка 118 · prototype

```
void UMovieSceneCameraShakeEvaluatorSystem::OnLink()
```

[Разбор связанной реализации](symbols-1479.md#sym-1478213)

<a id="sym-1480500"></a>

## UMovieSceneCameraShakeEvaluatorSystem::OnUnlink

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneCameraShakeSystem.h, строка 119 · prototype

```
void UMovieSceneCameraShakeEvaluatorSystem::OnUnlink()
```

[Разбор связанной реализации](symbols-1479.md#sym-1478214)

<a id="sym-1480501"></a>

## UMovieSceneCameraShakeEvaluatorSystem::IsRelevantImpl

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneCameraShakeSystem.h, строка 120 · prototype

```
bool UMovieSceneCameraShakeEvaluatorSystem::IsRelevantImpl(UMovieSceneEntitySystemLinker * InLinker) const
```

[Разбор связанной реализации](symbols-1479.md#sym-1478212)

<a id="sym-1480502"></a>

## UMovieSceneCameraShakeEvaluatorSystem::OnRun

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneCameraShakeSystem.h, строка 121 · prototype

```
void UMovieSceneCameraShakeEvaluatorSystem::OnRun(FSystemTaskPrerequisites & InPrerequisites,FSystemSubsequentTasks & Subsequents)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478215)

<a id="sym-1480503"></a>

## UMovieSceneColorPropertySystem::UMovieSceneColorPropertySystem

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneColorPropertySystem.h, строка 15 · prototype

```
UMovieSceneColorPropertySystem::UMovieSceneColorPropertySystem(const FObjectInitializer & ObjInit)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478216)

<a id="sym-1480504"></a>

## UMovieSceneColorPropertySystem::OnRun

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneColorPropertySystem.h, строка 17 · prototype

```
void UMovieSceneColorPropertySystem::OnRun(FSystemTaskPrerequisites & InPrerequisites,FSystemSubsequentTasks & Subsequents)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478217)

<a id="sym-1480505"></a>

## UMovieSceneComponentAttachmentInvalidatorSystem::UMovieSceneComponentAttachmentInvalidatorSystem

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneComponentAttachmentSystem.h, строка 43 · prototype

```
UMovieSceneComponentAttachmentInvalidatorSystem::UMovieSceneComponentAttachmentInvalidatorSystem(const FObjectInitializer & ObjInit)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478227)

<a id="sym-1480506"></a>

## UMovieSceneComponentAttachmentInvalidatorSystem::OnRun

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneComponentAttachmentSystem.h, строка 47 · prototype

```
void UMovieSceneComponentAttachmentInvalidatorSystem::OnRun(FSystemTaskPrerequisites & InPrerequisites,FSystemSubsequentTasks & Subsequents)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478228)

<a id="sym-1480507"></a>

## UMovieSceneComponentAttachmentSystem::UMovieSceneComponentAttachmentSystem

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneComponentAttachmentSystem.h, строка 59 · prototype

```
UMovieSceneComponentAttachmentSystem::UMovieSceneComponentAttachmentSystem(const FObjectInitializer & ObjInit)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478229)

<a id="sym-1480508"></a>

## UMovieSceneComponentAttachmentSystem::AddPendingDetach

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneComponentAttachmentSystem.h, строка 61 · prototype

```
void UMovieSceneComponentAttachmentSystem::AddPendingDetach(USceneComponent * SceneComponent,const UE::MovieScene::FPreAnimAttachment & Attachment)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478233)

<a id="sym-1480509"></a>

## UMovieSceneComponentAttachmentSystem::OnLink

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneComponentAttachmentSystem.h, строка 65 · prototype

```
void UMovieSceneComponentAttachmentSystem::OnLink()
```

[Разбор связанной реализации](symbols-1479.md#sym-1478230)

<a id="sym-1480510"></a>

## UMovieSceneComponentAttachmentSystem::OnUnlink

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneComponentAttachmentSystem.h, строка 66 · prototype

```
void UMovieSceneComponentAttachmentSystem::OnUnlink()
```

[Разбор связанной реализации](symbols-1479.md#sym-1478231)

<a id="sym-1480511"></a>

## UMovieSceneComponentAttachmentSystem::OnRun

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneComponentAttachmentSystem.h, строка 67 · prototype

```
void UMovieSceneComponentAttachmentSystem::OnRun(FSystemTaskPrerequisites & InPrerequisites,FSystemSubsequentTasks & Subsequents)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478232)

<a id="sym-1480512"></a>

## UMovieSceneComponentAttachmentSystem::SavePreAnimatedState

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneComponentAttachmentSystem.h, строка 70 · prototype

```
void UMovieSceneComponentAttachmentSystem::SavePreAnimatedState(const FPreAnimationParameters & InParameters)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478234)

Комментарий исходника

```
~ IMovieScenePreAnimatedStateSystemInterface interface
```

<a id="sym-1480513"></a>

## UMovieSceneComponentAttachmentSystem::RestorePreAnimatedState

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneComponentAttachmentSystem.h, строка 71 · prototype

```
void UMovieSceneComponentAttachmentSystem::RestorePreAnimatedState(const FPreAnimationParameters & InParameters)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478237)

<a id="sym-1480514"></a>

## UE::MovieScene::GetTypeHash

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneComponentMaterialSystem.h, строка 24 · function

```
uint32 UE::MovieScene::GetTypeHash(const FComponentMaterialKey & In)
```

AST · строки 24–27

```
26 Возвращает HashCombine(GetTypeHash(In.Object), GetTypeHash(In.MaterialInfo))
```

<a id="sym-1480515"></a>

## UE::MovieScene::operator ==

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneComponentMaterialSystem.h, строка 28 · function

```
bool UE::MovieScene::operator ==(const FComponentMaterialKey & A,const FComponentMaterialKey & B)
```

AST · строки 28–31

```
30 Возвращает A.Object == B.Object && A.MaterialInfo == B.MaterialInfo
```

<a id="sym-1480516"></a>

## UE::MovieScene::FComponentMaterialAccessor::FComponentMaterialAccessor

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneComponentMaterialSystem.h, строка 41 · prototype

```
UE::MovieScene::FComponentMaterialAccessor::FComponentMaterialAccessor(const FComponentMaterialKey & InKey)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478239)

<a id="sym-1480517"></a>

## UE::MovieScene::FComponentMaterialAccessor::FComponentMaterialAccessor

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneComponentMaterialSystem.h, строка 42 · prototype

```
UE::MovieScene::FComponentMaterialAccessor::FComponentMaterialAccessor(UObject * InObject,const FComponentMaterialInfo & InMaterialInfo)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478240)

<a id="sym-1480518"></a>

## UE::MovieScene::FComponentMaterialAccessor::operator bool

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneComponentMaterialSystem.h, строка 44 · prototype

```
UE::MovieScene::FComponentMaterialAccessor::operator bool() const
```

[Разбор связанной реализации](symbols-1479.md#sym-1478241)

<a id="sym-1480519"></a>

## UE::MovieScene::FComponentMaterialAccessor::GetMaterial

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneComponentMaterialSystem.h, строка 46 · prototype

```
UMaterialInterface * UE::MovieScene::FComponentMaterialAccessor::GetMaterial() const
```

[Разбор связанной реализации](symbols-1479.md#sym-1478243)

<a id="sym-1480520"></a>

## UE::MovieScene::FComponentMaterialAccessor::SetMaterial

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneComponentMaterialSystem.h, строка 47 · prototype

```
void UE::MovieScene::FComponentMaterialAccessor::SetMaterial(UMaterialInterface * InMaterial) const
```

[Разбор связанной реализации](symbols-1479.md#sym-1478244)

<a id="sym-1480521"></a>

## UE::MovieScene::FComponentMaterialAccessor::CreateDynamicMaterial

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneComponentMaterialSystem.h, строка 48 · prototype

```
UMaterialInstanceDynamic * UE::MovieScene::FComponentMaterialAccessor::CreateDynamicMaterial(UMaterialInterface * InMaterial)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478245)

<a id="sym-1480522"></a>

## UE::MovieScene::FComponentMaterialAccessor::ToString

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneComponentMaterialSystem.h, строка 49 · prototype

```
FString UE::MovieScene::FComponentMaterialAccessor::ToString() const
```

[Разбор связанной реализации](symbols-1479.md#sym-1478242)

<a id="sym-1480523"></a>

## UMovieSceneComponentMaterialSystem::UMovieSceneComponentMaterialSystem

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneComponentMaterialSystem.h, строка 79 · prototype

```
UMovieSceneComponentMaterialSystem::UMovieSceneComponentMaterialSystem(const FObjectInitializer & ObjInit)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478247)

<a id="sym-1480524"></a>

## UMovieSceneComponentMaterialSystem::OnLink

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneComponentMaterialSystem.h, строка 83 · prototype

```
void UMovieSceneComponentMaterialSystem::OnLink()
```

[Разбор связанной реализации](symbols-1479.md#sym-1478248)

<a id="sym-1480525"></a>

## UMovieSceneComponentMaterialSystem::OnUnlink

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneComponentMaterialSystem.h, строка 84 · prototype

```
void UMovieSceneComponentMaterialSystem::OnUnlink()
```

[Разбор связанной реализации](symbols-1479.md#sym-1478249)

<a id="sym-1480526"></a>

## UMovieSceneComponentMaterialSystem::OnRun

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneComponentMaterialSystem.h, строка 85 · prototype

```
void UMovieSceneComponentMaterialSystem::OnRun(FSystemTaskPrerequisites & InPrerequisites,FSystemSubsequentTasks & Subsequents)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478250)

<a id="sym-1480527"></a>

## UMovieSceneComponentMaterialSystem::SavePreAnimatedState

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneComponentMaterialSystem.h, строка 87 · prototype

```
void UMovieSceneComponentMaterialSystem::SavePreAnimatedState(const FPreAnimationParameters & InParameters)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478251)

<a id="sym-1480528"></a>

## UMovieSceneComponentMobilitySystem::UMovieSceneComponentMobilitySystem

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneComponentMobilitySystem.h, строка 24 · prototype

```
UMovieSceneComponentMobilitySystem::UMovieSceneComponentMobilitySystem(const FObjectInitializer & ObjInit)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478261)

<a id="sym-1480529"></a>

## UMovieSceneComponentMobilitySystem::IsRelevantImpl

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneComponentMobilitySystem.h, строка 28 · prototype

```
bool UMovieSceneComponentMobilitySystem::IsRelevantImpl(UMovieSceneEntitySystemLinker * InLinker) const
```

[Разбор связанной реализации](symbols-1479.md#sym-1478262)

<a id="sym-1480530"></a>

## UMovieSceneComponentMobilitySystem::OnLink

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneComponentMobilitySystem.h, строка 29 · prototype

```
void UMovieSceneComponentMobilitySystem::OnLink()
```

[Разбор связанной реализации](symbols-1479.md#sym-1478263)

<a id="sym-1480531"></a>

## UMovieSceneComponentMobilitySystem::OnUnlink

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneComponentMobilitySystem.h, строка 30 · prototype

```
void UMovieSceneComponentMobilitySystem::OnUnlink()
```

[Разбор связанной реализации](symbols-1479.md#sym-1478264)

<a id="sym-1480532"></a>

## UMovieSceneComponentMobilitySystem::OnRun

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneComponentMobilitySystem.h, строка 31 · prototype

```
void UMovieSceneComponentMobilitySystem::OnRun(FSystemTaskPrerequisites & InPrerequisites,FSystemSubsequentTasks & Subsequents)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478265)

<a id="sym-1480533"></a>

## UMovieSceneComponentMobilitySystem::SavePreAnimatedState

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneComponentMobilitySystem.h, строка 34 · prototype

```
void UMovieSceneComponentMobilitySystem::SavePreAnimatedState(const FPreAnimationParameters & InParameters)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478266)

Комментарий исходника

```
~ IMovieScenePreAnimatedStateSystemInterface interface
```

<a id="sym-1480534"></a>

## UMovieSceneComponentMobilitySystem::RestorePreAnimatedState

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneComponentMobilitySystem.h, строка 35 · prototype

```
void UMovieSceneComponentMobilitySystem::RestorePreAnimatedState(const FPreAnimationParameters & InParameters)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478268)

<a id="sym-1480535"></a>

## UE::MovieScene::FPreAnimatedMobilityTraits::RestorePreAnimatedValue

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneComponentMobilitySystem.h, строка 57 · prototype

```
void UE::MovieScene::FPreAnimatedMobilityTraits::RestorePreAnimatedValue(const FObjectKey & InKey,EComponentMobility::Type Mobility,const FRestoreStateParams & Params)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478259)

<a id="sym-1480536"></a>

## UE::MovieScene::FPreAnimatedMobilityTraits::CachePreAnimatedValue

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneComponentMobilitySystem.h, строка 58 · prototype

```
EComponentMobility::Type UE::MovieScene::FPreAnimatedMobilityTraits::CachePreAnimatedValue(UObject * InObject)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478260)

<a id="sym-1480537"></a>

## UE::MovieScene::FPreAnimatedComponentMobilityStorage::FindEntry

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneComponentMobilitySystem.h, строка 65 · prototype

```
FPreAnimatedStateEntry UE::MovieScene::FPreAnimatedComponentMobilityStorage::FindEntry(USceneComponent * InSceneComponent)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478257)

<a id="sym-1480538"></a>

## UE::MovieScene::FPreAnimatedComponentMobilityStorage::MakeEntry

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneComponentMobilitySystem.h, строка 66 · prototype

```
FPreAnimatedStateEntry UE::MovieScene::FPreAnimatedComponentMobilityStorage::MakeEntry(USceneComponent * InSceneComponent)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478258)

<a id="sym-1480539"></a>

## UMovieSceneComponentTransformSystem::UMovieSceneComponentTransformSystem

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneComponentTransformSystem.h, строка 21 · prototype

```
UMovieSceneComponentTransformSystem::UMovieSceneComponentTransformSystem(const FObjectInitializer & ObjInit)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478269)

<a id="sym-1480540"></a>

## UMovieSceneComponentTransformSystem::OnRun

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneComponentTransformSystem.h, строка 25 · prototype

```
void UMovieSceneComponentTransformSystem::OnRun(FSystemTaskPrerequisites & InPrerequisites,FSystemSubsequentTasks & Subsequents)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478270)

<a id="sym-1480541"></a>

## UMovieSceneConstraintSystem::UMovieSceneConstraintSystem

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneConstraintSystem.h, строка 32 · prototype

```
UMovieSceneConstraintSystem::UMovieSceneConstraintSystem(const FObjectInitializer & ObjInit)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478280)

<a id="sym-1480542"></a>

## UMovieSceneConstraintSystem::OnSchedulePersistentTasks

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneConstraintSystem.h, строка 33 · prototype

```
void UMovieSceneConstraintSystem::OnSchedulePersistentTasks(UE::MovieScene::IEntitySystemScheduler * TaskScheduler)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478281)

<a id="sym-1480543"></a>

## UMovieSceneConstraintSystem::OnRun

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneConstraintSystem.h, строка 34 · prototype

```
void UMovieSceneConstraintSystem::OnRun(FSystemTaskPrerequisites & InPrerequisites,FSystemSubsequentTasks & Subsequents)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478282)

<a id="sym-1480544"></a>

## UE::MovieScene::FAnimatedCustomPrimitiveDataInfo::~FAnimatedCustomPrimitiveDataInfo

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneCustomPrimitiveDataSystem.h, строка 30 · prototype

```
UE::MovieScene::FAnimatedCustomPrimitiveDataInfo::~FAnimatedCustomPrimitiveDataInfo()
```

[Разбор связанной реализации](symbols-1479.md#sym-1478286)

<a id="sym-1480545"></a>

## UE::MovieScene::CollectGarbageForOutput

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneCustomPrimitiveDataSystem.h, строка 33 · prototype

```
void UE::MovieScene::CollectGarbageForOutput(FAnimatedCustomPrimitiveDataInfo * Output)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478285)

<a id="sym-1480546"></a>

## UMovieSceneCustomPrimitiveDataSystem::UMovieSceneCustomPrimitiveDataSystem

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneCustomPrimitiveDataSystem.h, строка 56 · prototype

```
UMovieSceneCustomPrimitiveDataSystem::UMovieSceneCustomPrimitiveDataSystem(const FObjectInitializer & ObjInit)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478299)

<a id="sym-1480547"></a>

## UMovieSceneCustomPrimitiveDataSystem::OnLink

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneCustomPrimitiveDataSystem.h, строка 60 · prototype

```
void UMovieSceneCustomPrimitiveDataSystem::OnLink()
```

[Разбор связанной реализации](symbols-1479.md#sym-1478300)

<a id="sym-1480548"></a>

## UMovieSceneCustomPrimitiveDataSystem::OnUnlink

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneCustomPrimitiveDataSystem.h, строка 61 · prototype

```
void UMovieSceneCustomPrimitiveDataSystem::OnUnlink()
```

[Разбор связанной реализации](symbols-1479.md#sym-1478301)

<a id="sym-1480549"></a>

## UMovieSceneCustomPrimitiveDataSystem::OnSchedulePersistentTasks

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneCustomPrimitiveDataSystem.h, строка 62 · prototype

```
void UMovieSceneCustomPrimitiveDataSystem::OnSchedulePersistentTasks(UE::MovieScene::IEntitySystemScheduler * TaskScheduler)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478306)

<a id="sym-1480550"></a>

## UMovieSceneCustomPrimitiveDataSystem::OnRun

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneCustomPrimitiveDataSystem.h, строка 63 · prototype

```
void UMovieSceneCustomPrimitiveDataSystem::OnRun(FSystemTaskPrerequisites & InPrerequisites,FSystemSubsequentTasks & Subsequents)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478302)

<a id="sym-1480551"></a>

## UMovieSceneCustomPrimitiveDataSystem::OnInstantiation

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneCustomPrimitiveDataSystem.h, строка 65 · prototype

```
void UMovieSceneCustomPrimitiveDataSystem::OnInstantiation()
```

[Разбор связанной реализации](symbols-1479.md#sym-1478303)

<a id="sym-1480552"></a>

## UMovieSceneCustomPrimitiveDataSystem::OnEvaluation

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneCustomPrimitiveDataSystem.h, строка 66 · prototype

```
void UMovieSceneCustomPrimitiveDataSystem::OnEvaluation(FSystemTaskPrerequisites & InPrerequisites,FSystemSubsequentTasks & Subsequents)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478307)

<a id="sym-1480553"></a>

## UMovieSceneDeferredComponentMovementSystem::UMovieSceneDeferredComponentMovementSystem

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneDeferredComponentMovementSystem.h, строка 35 · prototype

```
UMovieSceneDeferredComponentMovementSystem::UMovieSceneDeferredComponentMovementSystem(const FObjectInitializer & ObjInit)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478356)

<a id="sym-1480554"></a>

## UMovieSceneDeferredComponentMovementSystem::DeferMovementUpdates

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneDeferredComponentMovementSystem.h, строка 38 · prototype

```
void UMovieSceneDeferredComponentMovementSystem::DeferMovementUpdates(USceneComponent * InComponent)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478360)

Комментарий исходника

```
Request that movement updates for the specified component be deferred until the end of the evaluation
```

<a id="sym-1480555"></a>

## UMovieSceneDeferredComponentMovementSystem::BeginDestroy

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneDeferredComponentMovementSystem.h, строка 42 · prototype

```
void UMovieSceneDeferredComponentMovementSystem::BeginDestroy()
```

[Разбор связанной реализации](symbols-1479.md#sym-1478357)

<a id="sym-1480556"></a>

## UMovieSceneDeferredComponentMovementSystem::IsRelevantImpl

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneDeferredComponentMovementSystem.h, строка 44 · prototype

```
bool UMovieSceneDeferredComponentMovementSystem::IsRelevantImpl(UMovieSceneEntitySystemLinker * InLinker) const
```

[Разбор связанной реализации](symbols-1479.md#sym-1478361)

<a id="sym-1480557"></a>

## UMovieSceneDeferredComponentMovementSystem::OnSchedulePersistentTasks

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneDeferredComponentMovementSystem.h, строка 45 · prototype

```
void UMovieSceneDeferredComponentMovementSystem::OnSchedulePersistentTasks(UE::MovieScene::IEntitySystemScheduler * TaskScheduler)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478362)

<a id="sym-1480558"></a>

## UMovieSceneDeferredComponentMovementSystem::OnRun

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneDeferredComponentMovementSystem.h, строка 46 · prototype

```
void UMovieSceneDeferredComponentMovementSystem::OnRun(FSystemTaskPrerequisites & InPrerequisites,FSystemSubsequentTasks & Subsequents)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478364)

<a id="sym-1480559"></a>

## UMovieSceneDeferredComponentMovementSystem::OnUnlink

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneDeferredComponentMovementSystem.h, строка 47 · prototype

```
void UMovieSceneDeferredComponentMovementSystem::OnUnlink()
```

[Разбор связанной реализации](symbols-1479.md#sym-1478358)

<a id="sym-1480560"></a>

## UMovieSceneDeferredComponentMovementSystem::ApplyMovementUpdates

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneDeferredComponentMovementSystem.h, строка 50 · prototype

```
void UMovieSceneDeferredComponentMovementSystem::ApplyMovementUpdates()
```

[Разбор связанной реализации](symbols-1479.md#sym-1478366)

Комментарий исходника

```
Apply all currently pending movement updates
```

<a id="sym-1480561"></a>

## UMovieSceneDeferredComponentMovementSystem::OutputDeferredMovements

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneDeferredComponentMovementSystem.h, строка 53 · prototype

```
void UMovieSceneDeferredComponentMovementSystem::OutputDeferredMovements()
```

[Разбор связанной реализации](symbols-1479.md#sym-1478367)

Комментарий исходника

```
Output the current movement updates to the log
```

<a id="sym-1480562"></a>

## UMovieSceneDeferredComponentMovementSystem::EnsureMovementsFlushed

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneDeferredComponentMovementSystem.h, строка 56 · prototype

```
void UMovieSceneDeferredComponentMovementSystem::EnsureMovementsFlushed()
```

[Разбор связанной реализации](symbols-1479.md#sym-1478359)

Комментарий исходника

```
Check all movements have been flush
```

<a id="sym-1480563"></a>

## UMovieSceneDeferredComponentMovementSystem::FScopedSequencerMovementUpdate::FScopedSequencerMovementUpdate

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneDeferredComponentMovementSystem.h, строка 67 · function

```
UMovieSceneDeferredComponentMovementSystem::FScopedSequencerMovementUpdate::FScopedSequencerMovementUpdate(USceneComponent * Component)
```

AST · строки 67–67

```
67 Инициализирует — : FScopedMovementUpdate(Component)
67 Пустое тело функции.
```

<a id="sym-1480564"></a>

## UMovieSceneDeferredComponentMovementSystem::FScopedSequencerMovementUpdate::operator =

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneDeferredComponentMovementSystem.h, строка 69 · prototype

```
void UMovieSceneDeferredComponentMovementSystem::FScopedSequencerMovementUpdate::operator =(const FScopedSequencerMovementUpdate &)
```

Явное объявление · строки 69–69

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1480565"></a>

## UMovieSceneDeferredComponentMovementSystem::FScopedSequencerMovementUpdate::FScopedSequencerMovementUpdate

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneDeferredComponentMovementSystem.h, строка 70 · prototype

```
UMovieSceneDeferredComponentMovementSystem::FScopedSequencerMovementUpdate::FScopedSequencerMovementUpdate(const FScopedSequencerMovementUpdate &)
```

Явное объявление · строки 70–70

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1480566"></a>

## UMovieSceneDeferredComponentMovementSystem::FScopedSequencerMovementUpdate::operator =

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneDeferredComponentMovementSystem.h, строка 72 · prototype

```
void UMovieSceneDeferredComponentMovementSystem::FScopedSequencerMovementUpdate::operator =(FScopedSequencerMovementUpdate &&)
```

Явное объявление · строки 72–72

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1480567"></a>

## UMovieSceneDeferredComponentMovementSystem::FScopedSequencerMovementUpdate::FScopedSequencerMovementUpdate

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneDeferredComponentMovementSystem.h, строка 73 · prototype

```
UMovieSceneDeferredComponentMovementSystem::FScopedSequencerMovementUpdate::FScopedSequencerMovementUpdate(FScopedSequencerMovementUpdate &&)
```

Явное объявление · строки 73–73

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1480568"></a>

## UMovieSceneDeferredComponentMovementSystem::FScopedSequencerMovementUpdate::GetComponent

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneDeferredComponentMovementSystem.h, строка 75 · prototype

```
USceneComponent * UMovieSceneDeferredComponentMovementSystem::FScopedSequencerMovementUpdate::GetComponent() const
```

[Разбор связанной реализации](symbols-1479.md#sym-1478355)

<a id="sym-1480569"></a>

## UMovieSceneDeferredComponentMovementSystem::FScopedMovementUpdateContainer::FScopedMovementUpdateContainer

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneDeferredComponentMovementSystem.h, строка 81 · function

```
UMovieSceneDeferredComponentMovementSystem::FScopedMovementUpdateContainer::FScopedMovementUpdateContainer(USceneComponent * Component)
```

AST · строки 81–81

```
81 Инициализирует — : Value(Component)
81 Пустое тело функции.
```

<a id="sym-1480570"></a>

## UMovieSceneDoublePropertySystem::UMovieSceneDoublePropertySystem

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneDoublePropertySystem.h, строка 15 · prototype

```
UMovieSceneDoublePropertySystem::UMovieSceneDoublePropertySystem(const FObjectInitializer & ObjInit)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478368)

<a id="sym-1480571"></a>

## UMovieSceneDoublePropertySystem::OnRun

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneDoublePropertySystem.h, строка 17 · prototype

```
void UMovieSceneDoublePropertySystem::OnRun(FSystemTaskPrerequisites & InPrerequisites,FSystemSubsequentTasks & Subsequents)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478369)

<a id="sym-1480572"></a>

## UMovieSceneEnumPropertySystem::UMovieSceneEnumPropertySystem

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneEnumPropertySystem.h, строка 13 · prototype

```
UMovieSceneEnumPropertySystem::UMovieSceneEnumPropertySystem(const FObjectInitializer & ObjInit)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478370)

<a id="sym-1480573"></a>

## UMovieSceneEnumPropertySystem::OnRun

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneEnumPropertySystem.h, строка 15 · prototype

```
void UMovieSceneEnumPropertySystem::OnRun(FSystemTaskPrerequisites & InPrerequisites,FSystemSubsequentTasks & Subsequents)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478371)

<a id="sym-1480574"></a>

## UMovieSceneEulerTransformPropertySystem::UMovieSceneEulerTransformPropertySystem

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneEulerTransformPropertySystem.h, строка 16 · prototype

```
UMovieSceneEulerTransformPropertySystem::UMovieSceneEulerTransformPropertySystem(const FObjectInitializer & ObjInit)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478372)

<a id="sym-1480575"></a>

## UMovieSceneEulerTransformPropertySystem::OnRun

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneEulerTransformPropertySystem.h, строка 18 · prototype

```
void UMovieSceneEulerTransformPropertySystem::OnRun(FSystemTaskPrerequisites & InPrerequisites,FSystemSubsequentTasks & Subsequents)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478373)

<a id="sym-1480576"></a>

## UMovieSceneEventSystem::UMovieSceneEventSystem

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneEventSystems.h, строка 45 · prototype

```
UMovieSceneEventSystem::UMovieSceneEventSystem(const FObjectInitializer & ObjInit)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478374)

<a id="sym-1480577"></a>

## UMovieSceneEventSystem::AddEvent

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneEventSystems.h, строка 47 · prototype

```
void UMovieSceneEventSystem::AddEvent(UE::MovieScene::FInstanceHandle RootInstance,const FMovieSceneEventTriggerData & TriggerData)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478375)

<a id="sym-1480578"></a>

## UMovieSceneEventSystem::HasEvents

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneEventSystems.h, строка 51 · prototype

```
bool UMovieSceneEventSystem::HasEvents() const
```

[Разбор связанной реализации](symbols-1479.md#sym-1478376)

<a id="sym-1480579"></a>

## UMovieSceneEventSystem::TriggerAllEvents

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneEventSystems.h, строка 52 · prototype

```
void UMovieSceneEventSystem::TriggerAllEvents()
```

[Разбор связанной реализации](symbols-1479.md#sym-1478380)

<a id="sym-1480580"></a>

## UMovieSceneEventSystem::OnRun

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneEventSystems.h, строка 58 · prototype

```
void UMovieSceneEventSystem::OnRun(FSystemTaskPrerequisites & InPrerequisites,FSystemSubsequentTasks & Subsequents)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478378)

<a id="sym-1480581"></a>

## UMovieSceneEventSystem::IsRelevantImpl

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneEventSystems.h, строка 59 · prototype

```
bool UMovieSceneEventSystem::IsRelevantImpl(UMovieSceneEntitySystemLinker * InLinker) const
```

[Разбор связанной реализации](symbols-1479.md#sym-1478377)

<a id="sym-1480582"></a>

## UMovieSceneEventSystem::OnUnlink

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneEventSystems.h, строка 60 · prototype

```
void UMovieSceneEventSystem::OnUnlink()
```

[Разбор связанной реализации](symbols-1479.md#sym-1478379)

<a id="sym-1480583"></a>

## UMovieSceneEventSystem::TriggerEvents

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneEventSystems.h, строка 62 · prototype

```
void UMovieSceneEventSystem::TriggerEvents(TArrayView<const FMovieSceneEventTriggerData> Events,TSharedRef<const FSharedPlaybackState> SharedPlaybackState)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478384)

<a id="sym-1480584"></a>

## UMovieSceneEventSystem::TriggerEventWithParameters

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneEventSystems.h, строка 63 · prototype

```
void UMovieSceneEventSystem::TriggerEventWithParameters(UObject * DirectorInstance,const FMovieSceneEventTriggerData & Event,TArrayView<UObject * const> GlobalContexts,TSharedRef<const FSharedPlaybackState> SharedPlaybackState)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478385)

<a id="sym-1480585"></a>

## UMovieSceneEventSystem::PatchBoundObject

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneEventSystems.h, строка 64 · prototype

```
bool UMovieSceneEventSystem::PatchBoundObject(uint8 * Parameters,UObject * BoundObject,FProperty * BoundObjectProperty,TSharedRef<const FSharedPlaybackState> SharedPlaybackState,FMovieSceneSequenceID SequenceID)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478386)

<a id="sym-1480586"></a>

## UMovieScenePreSpawnEventSystem::UMovieScenePreSpawnEventSystem

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneEventSystems.h, строка 77 · prototype

```
UMovieScenePreSpawnEventSystem::UMovieScenePreSpawnEventSystem(const FObjectInitializer & ObjInit)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478387)

<a id="sym-1480587"></a>

## UMovieScenePostSpawnEventSystem::UMovieScenePostSpawnEventSystem

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneEventSystems.h, строка 88 · prototype

```
UMovieScenePostSpawnEventSystem::UMovieScenePostSpawnEventSystem(const FObjectInitializer & ObjInit)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478388)

<a id="sym-1480588"></a>

## UMovieScenePostEvalEventSystem::UMovieScenePostEvalEventSystem

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneEventSystems.h, строка 98 · prototype

```
UMovieScenePostEvalEventSystem::UMovieScenePostEvalEventSystem(const FObjectInitializer & ObjInit)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478389)

<a id="sym-1480589"></a>

## UMovieScenePostEvalEventSystem::OnRun

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneEventSystems.h, строка 100 · prototype

```
void UMovieScenePostEvalEventSystem::OnRun(FSystemTaskPrerequisites & InPrerequisites,FSystemSubsequentTasks & Subsequents)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478390)

<a id="sym-1480590"></a>

## UMovieSceneFloatPropertySystem::UMovieSceneFloatPropertySystem

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneFloatPropertySystem.h, строка 15 · prototype

```
UMovieSceneFloatPropertySystem::UMovieSceneFloatPropertySystem(const FObjectInitializer & ObjInit)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478409)

<a id="sym-1480591"></a>

## UMovieSceneFloatPropertySystem::OnRun

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneFloatPropertySystem.h, строка 17 · prototype

```
void UMovieSceneFloatPropertySystem::OnRun(FSystemTaskPrerequisites & InPrerequisites,FSystemSubsequentTasks & Subsequents)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478410)

<a id="sym-1480592"></a>

## UMovieSceneHierarchicalBiasSystem::UMovieSceneHierarchicalBiasSystem

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneHierarchicalBiasSystem.h, строка 23 · prototype

```
UMovieSceneHierarchicalBiasSystem::UMovieSceneHierarchicalBiasSystem(const FObjectInitializer & ObjInit)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478419)

<a id="sym-1480593"></a>

## UMovieSceneHierarchicalBiasSystem::IsRelevantImpl

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneHierarchicalBiasSystem.h, строка 27 · prototype

```
bool UMovieSceneHierarchicalBiasSystem::IsRelevantImpl(UMovieSceneEntitySystemLinker * InLinker) const
```

[Разбор связанной реализации](symbols-1479.md#sym-1478420)

<a id="sym-1480594"></a>

## UMovieSceneHierarchicalBiasSystem::OnLink

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneHierarchicalBiasSystem.h, строка 28 · prototype

```
void UMovieSceneHierarchicalBiasSystem::OnLink()
```

[Разбор связанной реализации](symbols-1479.md#sym-1478421)

<a id="sym-1480595"></a>

## UMovieSceneHierarchicalBiasSystem::OnRun

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneHierarchicalBiasSystem.h, строка 29 · prototype

```
void UMovieSceneHierarchicalBiasSystem::OnRun(FSystemTaskPrerequisites & InPrerequisites,FSystemSubsequentTasks & Subsequents)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478422)

<a id="sym-1480596"></a>

## UMovieSceneIntegerPropertySystem::UMovieSceneIntegerPropertySystem

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneIntegerPropertySystem.h, строка 13 · prototype

```
UMovieSceneIntegerPropertySystem::UMovieSceneIntegerPropertySystem(const FObjectInitializer & ObjInit)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478424)

<a id="sym-1480597"></a>

## UMovieSceneIntegerPropertySystem::OnRun

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneIntegerPropertySystem.h, строка 15 · prototype

```
void UMovieSceneIntegerPropertySystem::OnRun(FSystemTaskPrerequisites & InPrerequisites,FSystemSubsequentTasks & Subsequents)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478425)

<a id="sym-1480598"></a>

## UMovieSceneMaterialParameterCollectionSystem::UMovieSceneMaterialParameterCollectionSystem

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneMaterialParameterCollectionSystem.h, строка 34 · prototype

```
UMovieSceneMaterialParameterCollectionSystem::UMovieSceneMaterialParameterCollectionSystem(const FObjectInitializer & ObjInit)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478469)

<a id="sym-1480599"></a>

## UMovieSceneMaterialParameterCollectionSystem::OnLink

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneMaterialParameterCollectionSystem.h, строка 38 · prototype

```
void UMovieSceneMaterialParameterCollectionSystem::OnLink()
```

[Разбор связанной реализации](symbols-1479.md#sym-1478470)

<a id="sym-1480600"></a>

## UMovieSceneMaterialParameterCollectionSystem::OnUnlink

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneMaterialParameterCollectionSystem.h, строка 39 · prototype

```
void UMovieSceneMaterialParameterCollectionSystem::OnUnlink()
```

[Разбор связанной реализации](symbols-1479.md#sym-1478471)

<a id="sym-1480601"></a>

## UMovieSceneMaterialParameterCollectionSystem::OnRun

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneMaterialParameterCollectionSystem.h, строка 40 · prototype

```
void UMovieSceneMaterialParameterCollectionSystem::OnRun(FSystemTaskPrerequisites & InPrerequisites,FSystemSubsequentTasks & Subsequents)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478472)

<a id="sym-1480602"></a>

## UE::MovieScene::FAnimatedMaterialParameterInfo::~FAnimatedMaterialParameterInfo

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneMaterialParameterSystem.h, строка 32 · prototype

```
UE::MovieScene::FAnimatedMaterialParameterInfo::~FAnimatedMaterialParameterInfo()
```

[Разбор связанной реализации](symbols-1479.md#sym-1478478)

<a id="sym-1480603"></a>

## UE::MovieScene::CollectGarbageForOutput

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneMaterialParameterSystem.h, строка 35 · prototype

```
void UE::MovieScene::CollectGarbageForOutput(FAnimatedMaterialParameterInfo * Output)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478477)

<a id="sym-1480604"></a>

## UMovieSceneMaterialParameterInstantiatorSystem::UMovieSceneMaterialParameterInstantiatorSystem

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneMaterialParameterSystem.h, строка 56 · prototype

```
UMovieSceneMaterialParameterInstantiatorSystem::UMovieSceneMaterialParameterInstantiatorSystem(const FObjectInitializer & ObjInit)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478489)

<a id="sym-1480605"></a>

## UMovieSceneMaterialParameterInstantiatorSystem::OnLink

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneMaterialParameterSystem.h, строка 60 · prototype

```
void UMovieSceneMaterialParameterInstantiatorSystem::OnLink()
```

[Разбор связанной реализации](symbols-1479.md#sym-1478490)

<a id="sym-1480606"></a>

## UMovieSceneMaterialParameterInstantiatorSystem::OnUnlink

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneMaterialParameterSystem.h, строка 61 · prototype

```
void UMovieSceneMaterialParameterInstantiatorSystem::OnUnlink()
```

[Разбор связанной реализации](symbols-1479.md#sym-1478491)

<a id="sym-1480607"></a>

## UMovieSceneMaterialParameterInstantiatorSystem::OnRun

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneMaterialParameterSystem.h, строка 62 · prototype

```
void UMovieSceneMaterialParameterInstantiatorSystem::OnRun(FSystemTaskPrerequisites & InPrerequisites,FSystemSubsequentTasks & Subsequents)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478492)

<a id="sym-1480608"></a>

## UMovieSceneMaterialParameterEvaluationSystem::UMovieSceneMaterialParameterEvaluationSystem

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneMaterialParameterSystem.h, строка 95 · prototype

```
UMovieSceneMaterialParameterEvaluationSystem::UMovieSceneMaterialParameterEvaluationSystem(const FObjectInitializer & ObjInit)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478495)

<a id="sym-1480609"></a>

## UMovieSceneMaterialParameterEvaluationSystem::OnSchedulePersistentTasks

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneMaterialParameterSystem.h, строка 99 · prototype

```
void UMovieSceneMaterialParameterEvaluationSystem::OnSchedulePersistentTasks(UE::MovieScene::IEntitySystemScheduler * TaskScheduler)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478496)

<a id="sym-1480610"></a>

## UMovieSceneMaterialParameterEvaluationSystem::OnRun

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneMaterialParameterSystem.h, строка 100 · prototype

```
void UMovieSceneMaterialParameterEvaluationSystem::OnRun(FSystemTaskPrerequisites & InPrerequisites,FSystemSubsequentTasks & Subsequents)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478497)

<a id="sym-1480611"></a>

## FMovieScenePreAnimatedMaterialParameters::GetMaterial

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneMaterialSystem.h, строка 31 · prototype

```
UMaterialInterface * FMovieScenePreAnimatedMaterialParameters::GetMaterial() const
```

[Разбор связанной реализации](symbols-1479.md#sym-1478498)

<a id="sym-1480612"></a>

## FMovieScenePreAnimatedMaterialParameters::SetMaterial

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneMaterialSystem.h, строка 33 · prototype

```
void FMovieScenePreAnimatedMaterialParameters::SetMaterial(UMaterialInterface * InMaterial)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478499)

<a id="sym-1480613"></a>

## UE::MovieScene::TPreAnimatedMaterialTraits::CachePreAnimatedValue

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneMaterialSystem.h, строка 57 · function

```
FMovieScenePreAnimatedMaterialParameters UE::MovieScene::TPreAnimatedMaterialTraits::CachePreAnimatedValue(typename TCallTraits<RequiredComponents>::ParamType...InRequiredComponents)
```

AST · строки 57–69

```
59 Объявляет — AccessorType Accessor{ InRequiredComponents... };
61 Объявляет — FMovieScenePreAnimatedMaterialParameters Parameters;
63 Если (Accessor)
65   Вызывает Parameters.SetMaterial(Accessor.GetMaterial())
68 Возвращает Parameters
```

<a id="sym-1480614"></a>

## UE::MovieScene::TPreAnimatedMaterialTraits::RestorePreAnimatedValue

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneMaterialSystem.h, строка 71 · function

```
void UE::MovieScene::TPreAnimatedMaterialTraits::RestorePreAnimatedValue(const KeyType & InKey,const FMovieScenePreAnimatedMaterialParameters & PreAnimatedValue,const FRestoreStateParams & Params)
```

AST · строки 71–81

```
73 Объявляет — AccessorType Accessor{ InKey };
74 Если (Accessor)
76   Если (UMaterialInterface* PreviousMaterial = PreAnimatedValue.GetMaterial())
78     Вызывает Accessor.SetMaterial(PreAnimatedValue.GetMaterial())
```

<a id="sym-1480615"></a>

## UE::MovieScene::TMovieSceneMaterialSystem::OnLink

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneMaterialSystem.h, строка 98 · prototype

```
void UE::MovieScene::TMovieSceneMaterialSystem::OnLink(UMovieSceneEntitySystemLinker * Linker,TComponentTypeID<RequiredComponents>...InRequiredComponents)
```

[Разбор связанной реализации](symbols-1481.md#sym-1480633)

<a id="sym-1480616"></a>

## UE::MovieScene::TMovieSceneMaterialSystem::OnUnlink

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneMaterialSystem.h, строка 99 · prototype

```
void UE::MovieScene::TMovieSceneMaterialSystem::OnUnlink(UMovieSceneEntitySystemLinker * Linker)
```

[Разбор связанной реализации](symbols-1481.md#sym-1480634)

<a id="sym-1480617"></a>

## UE::MovieScene::TMovieSceneMaterialSystem::OnRun

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneMaterialSystem.h, строка 100 · prototype

```
void UE::MovieScene::TMovieSceneMaterialSystem::OnRun(UMovieSceneEntitySystemLinker * Linker,TComponentTypeID<RequiredComponents>...InRequiredComponents,FSystemTaskPrerequisites & InPrerequisites,FSystemSubsequentTasks & Subsequents)
```

[Разбор связанной реализации](symbols-1481.md#sym-1480636)

<a id="sym-1480618"></a>

## UE::MovieScene::TMovieSceneMaterialSystem::SavePreAnimatedState

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneMaterialSystem.h, строка 102 · prototype

```
void UE::MovieScene::TMovieSceneMaterialSystem::SavePreAnimatedState(UMovieSceneEntitySystemLinker * Linker,TComponentTypeID<RequiredComponents>...InRequiredComponents,const IMovieScenePreAnimatedStateSystemInterface::FPreAnimationParameters & InParameters)
```

[Разбор связанной реализации](symbols-1481.md#sym-1480637)

<a id="sym-1480619"></a>

## UE::MovieScene::TMovieSceneMaterialSystem::OnPostSpawn

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneMaterialSystem.h, строка 104 · prototype

```
void UE::MovieScene::TMovieSceneMaterialSystem::OnPostSpawn(UMovieSceneEntitySystemLinker * InLinker,TComponentTypeID<RequiredComponents>...InRequiredComponents)
```

[Разбор связанной реализации](symbols-1481.md#sym-1480635)

<a id="sym-1480620"></a>

## UE::MovieScene::TMovieSceneMaterialSystem::FMaterialGroupingPolicy::InitializeGroupKeys

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneMaterialSystem.h, строка 112 · function

```
void UE::MovieScene::TMovieSceneMaterialSystem::FMaterialGroupingPolicy::InitializeGroupKeys(TEntityGroupingHandlerBase<FMaterialGroupingPolicy> & Handler,FEntityGroupBuilder * Builder,FEntityAllocationIteratorItem Item,FReadEntityIDs EntityIDs,TWrite<FEntityGroupID> GroupIDs,TRead<RequiredComponents>...Components)
```

AST · строки 112–174

```
120 Объявляет — const FComponentMask& AllocationType = Item.GetAllocationType();
122 Объявляет — FMovieSceneTracksComponentTypes* TracksComponents = FMovieSceneTracksComponentTypes::Get();
124 Объявляет — TComponentTypeID<FName> ParameterName;
125 Если (AllocationType.Contains(TracksComponents->ScalarParameterName))
127   Записывает в ParameterName значение TracksComponents->ScalarParameterName
129 Иначе
129   Если (AllocationType.Contains(TracksComponents->VectorParameterName))
131     Записывает в ParameterName значение TracksComponents->VectorParameterName
133   Иначе
133     Если (AllocationType.Contains(TracksComponents->ColorParameterName))
135       Записывает в ParameterName значение TracksComponents->ColorParameterName
138 Объявляет — TComponentTypeID<FMaterialParameterInfo> ParameterInfo;
139 Если (AllocationType.Contains(TracksComponents->ScalarMaterialParameterInfo))
141   Записывает в ParameterInfo значение TracksComponents->ScalarMaterialParameterInfo
143 Иначе
143   Если (AllocationType.Contains(TracksComponents->VectorMaterialParameterInfo))
145     Записывает в ParameterInfo значение TracksComponents->VectorMaterialParameterInfo
147   Иначе
147     Если (AllocationType.Contains(TracksComponents->ColorMaterialParameterInfo))
149       Записывает в ParameterInfo значение TracksComponents->ColorMaterialParameterInfo
153 Объявляет — const FEntityAllocation* Allocation = Item.GetAllocation();
154 Объявляет — const int32 Num = Allocation->Num();
156 Объявляет — TReadOptional<FName> ParameterNames = ParameterName ? Allocation->TryReadComponents(ParameterName) : TReadOptional<FName>();
157 Объявляет — TReadOptional<FMaterialParameterInfo> ParameterInfos = ParameterInfo ? Allocation->TryReadComponents(ParameterInfo) : TReadOptional<FMaterialParameterInfo>();
159 Цикл — for (int32 Index = 0; Index < Num; ++Index)
161   Объявляет — GroupKeyType Key = ParameterInfos ? MakeTuple(Components[Index]..., ParameterInfos[Index]) : ParameterNames ? MakeTuple(Components[Index]..., FMaterialParameterInfo(ParameterNames[Index])) : MakeTuple(Components[Index]..., FMaterialParameterInfo());
167   Объявляет — const int32 NewGroupIndex = Handler.GetOrAllocateGroupIndex(Key, Builder);
168   Объявляет — FEntityGroupID NewGroupID = Builder->MakeGroupID(NewGroupIndex);
170   Вызывает Builder->AddEntityToGroup(EntityIDs[Index], NewGroupID)
172   Записывает в GroupIDs[Index] значение NewGroupID
```

<a id="sym-1480621"></a>

## UE::MovieScene::TMovieSceneMaterialSystem::FMaterialGroupingPolicy::OnObjectsReplaced

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneMaterialSystem.h, строка 177 · function

```
bool UE::MovieScene::TMovieSceneMaterialSystem::FMaterialGroupingPolicy::OnObjectsReplaced(GroupKeyType & InOutKey,const TMap<UObject *,UObject * > & ReplacementMap)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 177–180

```
179 Возвращает false
```

<a id="sym-1480622"></a>

## UE::MovieScene::TApplyMaterialSwitchers::ForEachEntity

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneMaterialSystem.h, строка 195 · function

```
void UE::MovieScene::TApplyMaterialSwitchers::ForEachEntity(typename TCallTraits<RequiredComponents>::ParamType...Inputs,const FObjectComponent & ObjectResult)
```

AST · строки 195–217

```
198 Объявляет — UMaterialInterface* NewMaterial = Cast<UMaterialInterface>(ObjectResult.GetObject());
200 Объявляет — AccessorType Accessor(Inputs...);
201 Если (!Accessor)
203   Завершает вызов без значения
206 Объявляет — UMaterialInterface* ExistingMaterial = Accessor.GetMaterial();
207 Объявляет — UMaterialInstanceDynamic* ExistingMID = Cast<UMaterialInstanceDynamic>(ExistingMaterial);
209 Если (ExistingMID && ExistingMID->Parent && ExistingMID->Parent == NewMaterial)
213   Завершает вызов без значения
216 Вызывает Accessor.SetMaterial(NewMaterial)
```

<a id="sym-1480623"></a>

## UE::MovieScene::TInitializeBoundMaterials::InitializeBoundMaterial

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneMaterialSystem.h, строка 223 · function

```
bool UE::MovieScene::TInitializeBoundMaterials::InitializeBoundMaterial(typename TCallTraits<RequiredComponents>::ParamType...Inputs,FObjectComponent & OutDynamicMaterial)
```

AST · строки 223–266

```
225 Объявляет — AccessorType Accessor(Inputs...);
226 Если (!Accessor)
228   Записывает в OutDynamicMaterial значение FObjectComponent::Null()
229   Возвращает false
232 Объявляет — UMaterialInterface* ExistingMaterial = Accessor.GetMaterial();
234 Если (!ExistingMaterial)
237   Если (OutDynamicMaterial != FObjectComponent::Null())
239     Записывает в OutDynamicMaterial значение FObjectComponent::Null()
240     Возвращает true
242   Возвращает false
245 Если (UMaterialInstanceDynamic* MID = Cast<UMaterialInstanceDynamic>(ExistingMaterial))
247   Если (OutDynamicMaterial != MID)
249     Записывает в OutDynamicMaterial значение FObjectComponent::Weak(MID)
250     Возвращает true
252   Возвращает false
255 Объявляет — UMaterialInstanceDynamic* CurrentMID = Cast<UMaterialInstanceDynamic>(OutDynamicMaterial.GetObject());
256 Если (CurrentMID && CurrentMID->Parent == ExistingMaterial)
258   Вызывает Accessor.SetMaterial(CurrentMID)
259   Возвращает false
262 Объявляет — UMaterialInstanceDynamic* NewMaterial = Accessor.CreateDynamicMaterial(ExistingMaterial);
263 Записывает в OutDynamicMaterial значение FObjectComponent::Weak(NewMaterial)
264 Вызывает Accessor.SetMaterial(NewMaterial)
265 Возвращает true
```

<a id="sym-1480624"></a>

## UE::MovieScene::TInitializeBoundMaterials::ForEachEntity

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneMaterialSystem.h, строка 268 · function

```
void UE::MovieScene::TInitializeBoundMaterials::ForEachEntity(typename TCallTraits<RequiredComponents>::ParamType...Inputs,FObjectComponent & OutDynamicMaterial)
```

Передаёт управление InitializeBoundMaterial с аргументами Inputs..., OutDynamicMaterial. Сам вызов записан как отдельная инструкция.

AST · строки 268–271

```
270 Вызывает InitializeBoundMaterial(Inputs..., OutDynamicMaterial)
```

<a id="sym-1480625"></a>

## UE::MovieScene::TReinitializeBoundMaterials::TReinitializeBoundMaterials

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneMaterialSystem.h, строка 281 · function

```
UE::MovieScene::TReinitializeBoundMaterials::TReinitializeBoundMaterials(UMovieSceneEntitySystemLinker * InLinker)
```

AST · строки 281–283

```
282 Инициализирует — : Linker(InLinker)
283 Пустое тело функции.
```

<a id="sym-1480626"></a>

## UE::MovieScene::TReinitializeBoundMaterials::ForEachAllocation

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneMaterialSystem.h, строка 285 · function

```
void UE::MovieScene::TReinitializeBoundMaterials::ForEachAllocation(int32 Num,const FMovieSceneEntityID * EntityIDs,const RequiredComponents * ...Inputs,FObjectComponent * Objects)
```

AST · строки 285–291

```
287 Цикл — for (int32 Index = 0; Index < Num; ++Index)
289   Вызывает ForEachEntity(EntityIDs[Index], Inputs[Index]..., Objects[Index])
```

<a id="sym-1480627"></a>

## UE::MovieScene::TReinitializeBoundMaterials::ForEachEntity

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneMaterialSystem.h, строка 293 · function

```
void UE::MovieScene::TReinitializeBoundMaterials::ForEachEntity(FMovieSceneEntityID EntityID,typename TCallTraits<RequiredComponents>::ParamType...Inputs,FObjectComponent & OutDynamicMaterial)
```

AST · строки 293–299

```
295 Если (TInitializeBoundMaterials<AccessorType, RequiredComponents...>::InitializeBoundMaterial(Inputs..., OutDynamicMaterial))
297   Вызывает ReboundMaterials.Add(EntityID)
```

<a id="sym-1480628"></a>

## UE::MovieScene::TReinitializeBoundMaterials::PostTask

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneMaterialSystem.h, строка 301 · function

```
void UE::MovieScene::TReinitializeBoundMaterials::PostTask()
```

AST · строки 301–308

```
303 Объявляет — FMovieSceneTracksComponentTypes* TracksComponents = FMovieSceneTracksComponentTypes::Get();
304 Перебор — for (FMovieSceneEntityID EntityID : ReboundMaterials)
306   Вызывает Linker->EntityManager.AddComponent(EntityID, TracksComponents->Tags.BoundMaterialChanged)
```

<a id="sym-1480629"></a>

## UE::MovieScene::TAddBoundMaterialMutationImpl::TAddBoundMaterialMutationImpl

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneMaterialSystem.h, строка 317 · function

```
UE::MovieScene::TAddBoundMaterialMutationImpl::TAddBoundMaterialMutationImpl(TComponentTypeID<RequiredComponents>...InRequiredComponents)
```

AST · строки 317–322

```
318 Инициализирует — : ComponentTypes(InRequiredComponents...)
320 Записывает в BuiltInComponents значение FBuiltInComponentTypes::Get()
321 Записывает в TracksComponents значение FMovieSceneTracksComponentTypes::Get()
```

<a id="sym-1480630"></a>

## UE::MovieScene::TAddBoundMaterialMutationImpl::CreateMutation

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneMaterialSystem.h, строка 323 · function

```
void UE::MovieScene::TAddBoundMaterialMutationImpl::CreateMutation(FEntityManager * EntityManager,FComponentMask * InOutEntityComponentTypes) const
```

Передаёт управление InOutEntityComponentTypes->Set с аргументами TracksComponents->BoundMaterial. Сам вызов записан как отдельная инструкция.

AST · строки 323–326

```
325 Вызывает InOutEntityComponentTypes->Set(TracksComponents->BoundMaterial)
```

<a id="sym-1480631"></a>

## UE::MovieScene::TAddBoundMaterialMutationImpl::InitializeAllocation

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneMaterialSystem.h, строка 327 · function

```
void UE::MovieScene::TAddBoundMaterialMutationImpl::InitializeAllocation(FEntityAllocation * Allocation,const FComponentMask & AllocationType) const
```

AST · строки 327–331

```
329 Объявляет — TComponentWriter<FObjectComponent> BoundMaterials = Allocation->WriteComponents(TracksComponents->BoundMaterial, FEntityAllocationWriteContext::NewAllocation());
330 Вызывает InitializeAllocation(Allocation, BoundMaterials, Allocation->ReadComponents(ComponentTypes.template Get<Indices>())...)
```

<a id="sym-1480632"></a>

## UE::MovieScene::TAddBoundMaterialMutationImpl::InitializeAllocation

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneMaterialSystem.h, строка 333 · function

```
void UE::MovieScene::TAddBoundMaterialMutationImpl::InitializeAllocation(FEntityAllocation * Allocation,FObjectComponent * OutBoundMaterials,const RequiredComponents * ...InRequiredComponents) const
```

AST · строки 333–340

```
335 Объявляет — const int32 Num = Allocation->Num();
336 Цикл — for (int32 Index = 0; Index < Num; ++Index)
338   Записывает в OutBoundMaterials[Index] значение FObjectComponent::Null()
```

<a id="sym-1480633"></a>

## UE::MovieScene::TMovieSceneMaterialSystem::OnLink

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneMaterialSystem.h, строка 351 · function

```
void UE::MovieScene::TMovieSceneMaterialSystem::OnLink(UMovieSceneEntitySystemLinker * Linker,TComponentTypeID<RequiredComponents>...InRequiredComponents)
```

AST · строки 351–376

```
353 Объявляет — using namespace UE::MovieScene;
355 Объявляет — FBuiltInComponentTypes* BuiltInComponents = FBuiltInComponentTypes::Get();
356 Объявляет — FMovieSceneTracksComponentTypes* TracksComponents = FMovieSceneTracksComponentTypes::Get();
359 Объявляет — UMovieSceneEntityGroupingSystem* GroupingSystem = Linker->LinkSystem<UMovieSceneEntityGroupingSystem>();
360 Записывает в GroupingKey значение GroupingSystem->AddGrouping(FMaterialGroupingPolicy(), InRequiredComponents...)
362 Вызывает MaterialSwitcherFilter.Reset()
363 Вызывает MaterialSwitcherFilter.All({ InRequiredComponents..., BuiltInComponents->ObjectResult })
367 Вызывает MaterialParameterFilter.Reset()
368 Вызывает MaterialParameterFilter.All({ InRequiredComponents... })
369 Вызывает MaterialParameterFilter.Any({ TracksComponents->ScalarParameterName, TracksComponents->ColorParameterName, TracksComponents->VectorParameterName, // Old style parameter types for deprecated UMovieSceneParameterSections TracksComponents->ScalarMaterialParameterInfo, TracksComponents->ColorMaterialParameterInfo, TracksComponents->VectorMaterialParameterInfo })
372 Вызывает Linker->Events.PostSpawnEvent.AddRaw(this, &TMovieSceneMaterialSystem<AccessorType, RequiredComponents...>::OnPostSpawn, InRequiredComponents...)
374 Вызывает ReinitializeBoundMaterials.Filter.All({ TracksComponents->BoundMaterial, InRequiredComponents... })
375 Вызывает ReinitializeBoundMaterials.Filter.None({ BuiltInComponents->Tags.NeedsUnlink })
```

<a id="sym-1480634"></a>

## UE::MovieScene::TMovieSceneMaterialSystem::OnUnlink

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneMaterialSystem.h, строка 379 · function

```
void UE::MovieScene::TMovieSceneMaterialSystem::OnUnlink(UMovieSceneEntitySystemLinker * Linker)
```

AST · строки 379–389

```
381 Объявляет — UMovieSceneEntityGroupingSystem* GroupingSystem = Linker->FindSystem<UMovieSceneEntityGroupingSystem>();
382 Если (ensure(GroupingSystem))
384   Вызывает GroupingSystem->RemoveGrouping(GroupingKey)
386 Записывает в GroupingKey значение FEntityGroupingPolicyKey()
388 Вызывает Linker->Events.PostSpawnEvent.RemoveAll(this)
```

<a id="sym-1480635"></a>

## UE::MovieScene::TMovieSceneMaterialSystem::OnPostSpawn

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneMaterialSystem.h, строка 392 · function

```
void UE::MovieScene::TMovieSceneMaterialSystem::OnPostSpawn(UMovieSceneEntitySystemLinker * InLinker,TComponentTypeID<RequiredComponents>...InRequiredComponents)
```

AST с фрагментами · строки 392–414

```
394 Объявляет — using namespace UE::MovieScene;
396 Вызывает SCOPE_CYCLE_COUNTER(MovieSceneEval_ReinitializeBoundMaterials)
398 Объявляет — FMovieSceneTracksComponentTypes* TracksComponents = FMovieSceneTracksComponentTypes::Get();
400 Объявляет — FEntityAllocationWriteContext WriteContext(InLinker->EntityManager);
401 Объявляет — TReinitializeBoundMaterials<AccessorType, RequiredComponents...> ReinitializeBoundMaterialsTask(InLinker);
405 Перебор — for (FEntityAllocation* Allocation : ReinitializeBoundMaterials.GetMatchingAllocations(InLinker->EntityManager))
407   Объявляет — FEntityAllocationMutexGuard LockGuard(Allocation, EComponentHeaderLockMode::LockFree);
409   Объявляет — const int32 Num = Allocation->Num();
410   Вызывает ReinitializeBoundMaterialsTask.ForEachAllocation(Num, Allocation->GetRawEntityIDs(), Allocation->ReadComponents(InRequiredComponents)..., Allocation->WriteComponents(TracksComponents->BoundMaterial, WriteContext))
413 Вызывает ReinitializeBoundMaterialsTask.PostTask()
```

<a id="sym-1480636"></a>

## UE::MovieScene::TMovieSceneMaterialSystem::OnRun

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneMaterialSystem.h, строка 417 · function

```
void UE::MovieScene::TMovieSceneMaterialSystem::OnRun(UMovieSceneEntitySystemLinker * Linker,TComponentTypeID<RequiredComponents>...InRequiredComponents,FSystemTaskPrerequisites & InPrerequisites,FSystemSubsequentTasks & Subsequents)
```

AST · строки 417–461

```
419 Объявляет — using namespace UE::MovieScene;
421 Объявляет — FBuiltInComponentTypes* BuiltInComponents = FBuiltInComponentTypes::Get();
422 Объявляет — FMovieSceneTracksComponentTypes* TracksComponents = FMovieSceneTracksComponentTypes::Get();
424 Объявляет — TSharedRef<FMovieSceneEntitySystemRunner> Runner = Linker->GetRunner();
426 Объявляет — ESystemPhase CurrentPhase = Runner->GetCurrentPhase();
427 Если (CurrentPhase == ESystemPhase::Instantiation)
431   Объявляет — TApplyMaterialSwitchers<AccessorType, RequiredComponents...> ApplyMaterialSwitchers;
433   Вызывает FEntityTaskBuilder() .ReadAllOf(InRequiredComponents...) .Read(BuiltInComponents->ObjectResult) .FilterAll({ BuiltInComponents->Tags.NeedsLink }) .FilterNone({ BuiltInComponents->Tags.Ignored }) .RunInline_PerEntity(&Linker->EntityManager, ApplyMaterialSwitchers)
442   Объявляет — FEntityComponentFilter Filter(MaterialParameterFilter);
443   Вызывает Filter.All({ BuiltInComponents->Tags.NeedsLink })
444   Вызывает Filter.None({ BuiltInComponents->Tags.ImportedEntity })
446   Операция — using MutationType = TAddBoundMaterialMutationImpl<AccessorType, TMakeIntegerSequence<int, sizeof...(RequiredComponents)>, RequiredComponents...>;
447   Вызывает Linker->EntityManager.MutateAll(Filter, MutationType(InRequiredComponents...))
451   Объявляет — TReinitializeBoundMaterials<AccessorType, RequiredComponents...> ReinitializeBoundMaterialsTask(Linker);
453   Вызывает FEntityTaskBuilder() .ReadEntityIDs() .ReadAllOf(InRequiredComponents...) .Write(TracksComponents->BoundMaterial) .FilterAll({ BuiltInComponents->Tags.NeedsLink }) .FilterNone({ BuiltInComponents->Tags.Ignored, BuiltInComponents->Tags.NeedsUnlink }) .RunInline_PerEntity(&Linker->EntityManager, ReinitializeBoundMaterialsTask)
```

<a id="sym-1480637"></a>

## UE::MovieScene::TMovieSceneMaterialSystem::SavePreAnimatedState

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneMaterialSystem.h, строка 464 · function

```
void UE::MovieScene::TMovieSceneMaterialSystem::SavePreAnimatedState(UMovieSceneEntitySystemLinker * Linker,TComponentTypeID<RequiredComponents>...InRequiredComponents,const IMovieScenePreAnimatedStateSystemInterface::FPreAnimationParameters & InParameters)
```

AST · строки 464–485

```
466 Объявляет — using namespace UE::MovieScene;
469 Если (Linker->EntityManager.Contains(MaterialSwitcherFilter))
471   Объявляет — TPreAnimatedStateTaskParams<RequiredComponents...> Params;
472   Записывает в Params.AdditionalFilter значение MaterialSwitcherFilter
474   Вызывает MaterialSwitcherStorage->BeginTrackingAndCachePreAnimatedValuesTask(Linker, Params, InRequiredComponents...)
478 Если (Linker->EntityManager.Contains(MaterialParameterFilter))
480   Объявляет — TPreAnimatedStateTaskParams<RequiredComponents...> Params;
481   Записывает в Params.AdditionalFilter значение MaterialParameterFilter
483   Вызывает MaterialParameterStorage->BeginTrackingAndCachePreAnimatedValuesTask(Linker, Params, InRequiredComponents...)
```

<a id="sym-1480638"></a>

## UE::MovieScene::GetSimulatedMotionVectorTime

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneMotionVectorSimulationSystem.h, строка 21 · prototype

```
FFrameTime UE::MovieScene::GetSimulatedMotionVectorTime(const FMovieSceneContext & Context)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478500)

<a id="sym-1480639"></a>

## UMovieSceneMotionVectorSimulationSystem::UMovieSceneMotionVectorSimulationSystem

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneMotionVectorSimulationSystem.h, строка 34 · prototype

```
UMovieSceneMotionVectorSimulationSystem::UMovieSceneMotionVectorSimulationSystem(const FObjectInitializer & ObjInit)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478501)

<a id="sym-1480640"></a>

## UMovieSceneMotionVectorSimulationSystem::EnableThisFrame

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneMotionVectorSimulationSystem.h, строка 36 · prototype

```
void UMovieSceneMotionVectorSimulationSystem::EnableThisFrame()
```

[Разбор связанной реализации](symbols-1479.md#sym-1478509)

<a id="sym-1480641"></a>

## UMovieSceneMotionVectorSimulationSystem::SimulateAllTransforms

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneMotionVectorSimulationSystem.h, строка 37 · prototype

```
void UMovieSceneMotionVectorSimulationSystem::SimulateAllTransforms()
```

[Разбор связанной реализации](symbols-1479.md#sym-1478510)

<a id="sym-1480642"></a>

## UMovieSceneMotionVectorSimulationSystem::IsSimulationEnabled

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneMotionVectorSimulationSystem.h, строка 38 · function

```
bool UMovieSceneMotionVectorSimulationSystem::IsSimulationEnabled() const
```

AST · строки 38–41

```
40 Возвращает bSimulationEnabled
```

<a id="sym-1480643"></a>

## UMovieSceneMotionVectorSimulationSystem::PreserveSimulatedMotion

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneMotionVectorSimulationSystem.h, строка 43 · prototype

```
void UMovieSceneMotionVectorSimulationSystem::PreserveSimulatedMotion(bool bShouldPreserveTransforms)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478511)

<a id="sym-1480644"></a>

## UMovieSceneMotionVectorSimulationSystem::AddSimulatedTransform

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneMotionVectorSimulationSystem.h, строка 45 · prototype

```
void UMovieSceneMotionVectorSimulationSystem::AddSimulatedTransform(USceneComponent * Component,const FTransform & SimulatedTransform,FName SocketName)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478512)

<a id="sym-1480645"></a>

## UMovieSceneMotionVectorSimulationSystem::IsRelevantImpl

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneMotionVectorSimulationSystem.h, строка 49 · prototype

```
bool UMovieSceneMotionVectorSimulationSystem::IsRelevantImpl(UMovieSceneEntitySystemLinker * InLinker) const
```

[Разбор связанной реализации](symbols-1479.md#sym-1478502)

<a id="sym-1480646"></a>

## UMovieSceneMotionVectorSimulationSystem::OnRun

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneMotionVectorSimulationSystem.h, строка 50 · prototype

```
void UMovieSceneMotionVectorSimulationSystem::OnRun(FSystemTaskPrerequisites & InPrerequisites,FSystemSubsequentTasks & Subsequents)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478503)

<a id="sym-1480647"></a>

## UMovieSceneMotionVectorSimulationSystem::OnPostEvaluation

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneMotionVectorSimulationSystem.h, строка 52 · prototype

```
void UMovieSceneMotionVectorSimulationSystem::OnPostEvaluation()
```

[Разбор связанной реализации](symbols-1479.md#sym-1478505)

<a id="sym-1480648"></a>

## UMovieSceneMotionVectorSimulationSystem::ComputeSimulatedMotion

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneMotionVectorSimulationSystem.h, строка 54 · prototype

```
void UMovieSceneMotionVectorSimulationSystem::ComputeSimulatedMotion()
```

[Разбор связанной реализации](symbols-1479.md#sym-1478506)

<a id="sym-1480649"></a>

## UMovieSceneMotionVectorSimulationSystem::PropagateMotionToComponents

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneMotionVectorSimulationSystem.h, строка 58 · prototype

```
void UMovieSceneMotionVectorSimulationSystem::PropagateMotionToComponents()
```

[Разбор связанной реализации](symbols-1479.md#sym-1478513)

<a id="sym-1480650"></a>

## UMovieSceneMotionVectorSimulationSystem::GetTransform

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneMotionVectorSimulationSystem.h, строка 60 · prototype

```
FTransform UMovieSceneMotionVectorSimulationSystem::GetTransform(USceneComponent * Component)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478514)

<a id="sym-1480651"></a>

## UMovieSceneMotionVectorSimulationSystem::GetSocketTransform

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneMotionVectorSimulationSystem.h, строка 62 · prototype

```
FTransform UMovieSceneMotionVectorSimulationSystem::GetSocketTransform(USceneComponent * Component,FName SocketName)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478515)

<a id="sym-1480652"></a>

## UMovieSceneMotionVectorSimulationSystem::HavePreviousTransformForParent

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneMotionVectorSimulationSystem.h, строка 64 · prototype

```
bool UMovieSceneMotionVectorSimulationSystem::HavePreviousTransformForParent(USceneComponent * InComponent) const
```

[Разбор связанной реализации](symbols-1479.md#sym-1478516)

<a id="sym-1480653"></a>

## UMovieSceneMotionVectorSimulationSystem::ApplySimulatedTransforms

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneMotionVectorSimulationSystem.h, строка 66 · prototype

```
void UMovieSceneMotionVectorSimulationSystem::ApplySimulatedTransforms(USceneComponent * InComponent,const FTransform & InPreviousTransform)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478517)

<a id="sym-1480654"></a>

## UMovieSceneMotionVectorSimulationSystem::FSimulatedTransform::FSimulatedTransform

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneMotionVectorSimulationSystem.h, строка 73 · function

```
UMovieSceneMotionVectorSimulationSystem::FSimulatedTransform::FSimulatedTransform(const FTransform & InTransform,FName InSocketName=NAME_None)
```

AST · строки 73–75

```
74 Инициализирует — : Transform(InTransform), SocketName(InSocketName)
75 Пустое тело функции.
```

<a id="sym-1480655"></a>

## UMovieSceneObjectPropertySystem::UMovieSceneObjectPropertySystem

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneObjectPropertySystem.h, строка 13 · prototype

```
UMovieSceneObjectPropertySystem::UMovieSceneObjectPropertySystem(const FObjectInitializer & ObjInit)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478518)

<a id="sym-1480656"></a>

## UMovieSceneObjectPropertySystem::OnRun

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneObjectPropertySystem.h, строка 15 · prototype

```
void UMovieSceneObjectPropertySystem::OnRun(FSystemTaskPrerequisites & InPrerequisites,FSystemSubsequentTasks & Subsequents)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478519)

<a id="sym-1480657"></a>

## UMovieScenePiecewiseBoolBlenderSystem::UMovieScenePiecewiseBoolBlenderSystem

Source/Runtime/MovieSceneTracks/Public/Systems/MovieScenePiecewiseBoolBlenderSystem.h, строка 24 · prototype

```
UMovieScenePiecewiseBoolBlenderSystem::UMovieScenePiecewiseBoolBlenderSystem(const FObjectInitializer & ObjInit)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478523)

<a id="sym-1480658"></a>

## UMovieScenePiecewiseBoolBlenderSystem::OnSchedulePersistentTasks

Source/Runtime/MovieSceneTracks/Public/Systems/MovieScenePiecewiseBoolBlenderSystem.h, строка 26 · prototype

```
void UMovieScenePiecewiseBoolBlenderSystem::OnSchedulePersistentTasks(UE::MovieScene::IEntitySystemScheduler * TaskScheduler)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478524)

<a id="sym-1480659"></a>

## UMovieScenePiecewiseBoolBlenderSystem::OnRun

Source/Runtime/MovieSceneTracks/Public/Systems/MovieScenePiecewiseBoolBlenderSystem.h, строка 27 · prototype

```
void UMovieScenePiecewiseBoolBlenderSystem::OnRun(FSystemTaskPrerequisites & InPrerequisites,FSystemSubsequentTasks & Subsequents)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478525)

<a id="sym-1480660"></a>

## UMovieScenePiecewiseByteBlenderSystem::UMovieScenePiecewiseByteBlenderSystem

Source/Runtime/MovieSceneTracks/Public/Systems/MovieScenePiecewiseByteBlenderSystem.h, строка 25 · prototype

```
UMovieScenePiecewiseByteBlenderSystem::UMovieScenePiecewiseByteBlenderSystem(const FObjectInitializer & ObjInit)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478526)

<a id="sym-1480661"></a>

## UMovieScenePiecewiseByteBlenderSystem::OnRun

Source/Runtime/MovieSceneTracks/Public/Systems/MovieScenePiecewiseByteBlenderSystem.h, строка 27 · prototype

```
void UMovieScenePiecewiseByteBlenderSystem::OnRun(FSystemTaskPrerequisites & InPrerequisites,FSystemSubsequentTasks & Subsequents)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478527)

<a id="sym-1480662"></a>

## UE::MovieScene::FAdditveAndOverrideData::operator <

Source/Runtime/MovieSceneTracks/Public/Systems/MovieScenePiecewiseDoubleBlenderSystem.h, строка 38 · function

```
bool UE::MovieScene::FAdditveAndOverrideData::operator <(const FAdditveAndOverrideData & RHS) const
```

Результат определяет оператор < для левого операнда BlendingOrder и правого операнда RHS.BlendingOrder.

AST · строки 38–41

```
40 Возвращает BlendingOrder < RHS.BlendingOrder
```

<a id="sym-1480663"></a>

## UE::MovieScene::FAccumulationResult::IsValid

Source/Runtime/MovieSceneTracks/Public/Systems/MovieScenePiecewiseDoubleBlenderSystem.h, строка 57 · function

```
bool UE::MovieScene::FAccumulationResult::IsValid() const
```

AST · строки 57–61

```
59 Возвращает Absolutes || Relatives || Additives || AdditivesFromBase || Overrides
```

<a id="sym-1480664"></a>

## UE::MovieScene::FAccumulationResult::GetAbsoluteResult

Source/Runtime/MovieSceneTracks/Public/Systems/MovieScenePiecewiseDoubleBlenderSystem.h, строка 63 · function

```
FBlendResult UE::MovieScene::FAccumulationResult::GetAbsoluteResult(uint16 BlendID) const
```

AST · строки 63–66

```
65 Возвращает Absolutes ? Absolutes[BlendID] : FBlendResult{}
```

<a id="sym-1480665"></a>

## UE::MovieScene::FAccumulationResult::GetRelativeResult

Source/Runtime/MovieSceneTracks/Public/Systems/MovieScenePiecewiseDoubleBlenderSystem.h, строка 67 · function

```
FBlendResult UE::MovieScene::FAccumulationResult::GetRelativeResult(uint16 BlendID) const
```

AST · строки 67–70

```
69 Возвращает Relatives ? Relatives[BlendID] : FBlendResult{}
```

<a id="sym-1480666"></a>

## UE::MovieScene::FAccumulationResult::GetAdditiveResult

Source/Runtime/MovieSceneTracks/Public/Systems/MovieScenePiecewiseDoubleBlenderSystem.h, строка 71 · function

```
FBlendResult UE::MovieScene::FAccumulationResult::GetAdditiveResult(uint16 BlendID) const
```

AST · строки 71–74

```
73 Возвращает Additives ? Additives[BlendID] : FBlendResult{}
```

<a id="sym-1480667"></a>

## UE::MovieScene::FAccumulationResult::GetAdditiveFromBaseResult

Source/Runtime/MovieSceneTracks/Public/Systems/MovieScenePiecewiseDoubleBlenderSystem.h, строка 75 · function

```
FBlendResult UE::MovieScene::FAccumulationResult::GetAdditiveFromBaseResult(uint16 BlendID) const
```

AST · строки 75–78

```
77 Возвращает AdditivesFromBase ? AdditivesFromBase[BlendID] : FBlendResult{}
```

<a id="sym-1480668"></a>

## UE::MovieScene::FAccumulationResult::GetAdditiveAndOverrideResult

Source/Runtime/MovieSceneTracks/Public/Systems/MovieScenePiecewiseDoubleBlenderSystem.h, строка 79 · function

```
FAdditiveAndOverrides UE::MovieScene::FAccumulationResult::GetAdditiveAndOverrideResult(uint16 BlendID) const
```

AST · строки 79–82

```
81 Возвращает Overrides? Overrides[BlendID] : FAdditiveAndOverrides{}
```

<a id="sym-1480669"></a>

## UE::MovieScene::FAccumulationBuffers::IsEmpty

Source/Runtime/MovieSceneTracks/Public/Systems/MovieScenePiecewiseDoubleBlenderSystem.h, строка 101 · prototype

```
bool UE::MovieScene::FAccumulationBuffers::IsEmpty() const
```

[Разбор связанной реализации](symbols-1479.md#sym-1478549)

<a id="sym-1480670"></a>

## UE::MovieScene::FAccumulationBuffers::Reset

Source/Runtime/MovieSceneTracks/Public/Systems/MovieScenePiecewiseDoubleBlenderSystem.h, строка 103 · prototype

```
void UE::MovieScene::FAccumulationBuffers::Reset()
```

[Разбор связанной реализации](symbols-1479.md#sym-1478550)

<a id="sym-1480671"></a>

## UE::MovieScene::FAccumulationBuffers::FindResults

Source/Runtime/MovieSceneTracks/Public/Systems/MovieScenePiecewiseDoubleBlenderSystem.h, строка 105 · prototype

```
FAccumulationResult UE::MovieScene::FAccumulationBuffers::FindResults(FComponentTypeID InComponentType) const
```

[Разбор связанной реализации](symbols-1479.md#sym-1478551)

<a id="sym-1480672"></a>

## UMovieScenePiecewiseDoubleBlenderSystem::UMovieScenePiecewiseDoubleBlenderSystem

Source/Runtime/MovieSceneTracks/Public/Systems/MovieScenePiecewiseDoubleBlenderSystem.h, строка 129 · prototype

```
UMovieScenePiecewiseDoubleBlenderSystem::UMovieScenePiecewiseDoubleBlenderSystem(const FObjectInitializer & ObjInit)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478552)

<a id="sym-1480673"></a>

## UMovieScenePiecewiseDoubleBlenderSystem::OnSchedulePersistentTasks

Source/Runtime/MovieSceneTracks/Public/Systems/MovieScenePiecewiseDoubleBlenderSystem.h, строка 134 · prototype

```
void UMovieScenePiecewiseDoubleBlenderSystem::OnSchedulePersistentTasks(UE::MovieScene::IEntitySystemScheduler * TaskScheduler)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478553)

<a id="sym-1480674"></a>

## UMovieScenePiecewiseDoubleBlenderSystem::OnRun

Source/Runtime/MovieSceneTracks/Public/Systems/MovieScenePiecewiseDoubleBlenderSystem.h, строка 135 · prototype

```
void UMovieScenePiecewiseDoubleBlenderSystem::OnRun(FSystemTaskPrerequisites & InPrerequisites,FSystemSubsequentTasks & Subsequents)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478554)

<a id="sym-1480675"></a>

## UMovieScenePiecewiseDoubleBlenderSystem::DispatchDecomposeTask

Source/Runtime/MovieSceneTracks/Public/Systems/MovieScenePiecewiseDoubleBlenderSystem.h, строка 137 · prototype

```
FGraphEventRef UMovieScenePiecewiseDoubleBlenderSystem::DispatchDecomposeTask(const UE::MovieScene::FValueDecompositionParams & Params,UE::MovieScene::FAlignedDecomposedValue * Output)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478557)

<a id="sym-1480676"></a>

## UMovieScenePiecewiseDoubleBlenderSystem::ReinitializeAccumulationBuffers

Source/Runtime/MovieSceneTracks/Public/Systems/MovieScenePiecewiseDoubleBlenderSystem.h, строка 141 · prototype

```
void UMovieScenePiecewiseDoubleBlenderSystem::ReinitializeAccumulationBuffers()
```

[Разбор связанной реализации](symbols-1479.md#sym-1478555)

<a id="sym-1480677"></a>

## UMovieScenePiecewiseDoubleBlenderSystem::ZeroAccumulationBuffers

Source/Runtime/MovieSceneTracks/Public/Systems/MovieScenePiecewiseDoubleBlenderSystem.h, строка 142 · prototype

```
void UMovieScenePiecewiseDoubleBlenderSystem::ZeroAccumulationBuffers()
```

[Разбор связанной реализации](symbols-1479.md#sym-1478556)

<a id="sym-1480678"></a>

## UE::MovieScene::FSimpleBlenderEnumResultTraits::ZeroAccumulationBuffer

Source/Runtime/MovieSceneTracks/Public/Systems/MovieScenePiecewiseEnumBlenderSystem.h, строка 31 · function

```
void UE::MovieScene::FSimpleBlenderEnumResultTraits::ZeroAccumulationBuffer(TArrayView<TSimpleBlendResult<uint8>> Buffer)
```

AST · строки 31–34

```
33 Вызывает FMemory::Memzero(Buffer.GetData(), sizeof(TSimpleBlendResult<uint8>) * Buffer.Num())
```

<a id="sym-1480679"></a>

## UE::MovieScene::FSimpleBlenderEnumResultTraits::AccumulateResult

Source/Runtime/MovieSceneTracks/Public/Systems/MovieScenePiecewiseEnumBlenderSystem.h, строка 36 · function

```
void UE::MovieScene::FSimpleBlenderEnumResultTraits::AccumulateResult(TSimpleBlendResult<uint8> & InOutValue,uint8 Contributor)
```

AST · строки 36–40

```
38 Записывает в InOutValue.Value значение Contributor
39 Операция — ++InOutValue.NumContributors
```

<a id="sym-1480680"></a>

## UE::MovieScene::FSimpleBlenderEnumResultTraits::BlendResult

Source/Runtime/MovieSceneTracks/Public/Systems/MovieScenePiecewiseEnumBlenderSystem.h, строка 42 · function

```
uint8 UE::MovieScene::FSimpleBlenderEnumResultTraits::BlendResult(const TSimpleBlendResult<uint8> & InResult)
```

AST · строки 42–45

```
44 Возвращает InResult.Value
```

<a id="sym-1480681"></a>

## UMovieScenePiecewiseEnumBlenderSystem::UMovieScenePiecewiseEnumBlenderSystem

Source/Runtime/MovieSceneTracks/Public/Systems/MovieScenePiecewiseEnumBlenderSystem.h, строка 58 · prototype

```
UMovieScenePiecewiseEnumBlenderSystem::UMovieScenePiecewiseEnumBlenderSystem(const FObjectInitializer & ObjInit)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478560)

<a id="sym-1480682"></a>

## UMovieScenePiecewiseEnumBlenderSystem::OnRun

Source/Runtime/MovieSceneTracks/Public/Systems/MovieScenePiecewiseEnumBlenderSystem.h, строка 60 · prototype

```
void UMovieScenePiecewiseEnumBlenderSystem::OnRun(FSystemTaskPrerequisites & InPrerequisites,FSystemSubsequentTasks & Subsequents)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478561)

<a id="sym-1480683"></a>

## UE::MovieScene::FIntegerAccumulationBuffers::IsEmpty

Source/Runtime/MovieSceneTracks/Public/Systems/MovieScenePiecewiseIntegerBlenderSystem.h, строка 28 · prototype

```
bool UE::MovieScene::FIntegerAccumulationBuffers::IsEmpty() const
```

[Разбор связанной реализации](symbols-1479.md#sym-1478571)

<a id="sym-1480684"></a>

## UE::MovieScene::FIntegerAccumulationBuffers::Reset

Source/Runtime/MovieSceneTracks/Public/Systems/MovieScenePiecewiseIntegerBlenderSystem.h, строка 30 · prototype

```
void UE::MovieScene::FIntegerAccumulationBuffers::Reset()
```

[Разбор связанной реализации](symbols-1479.md#sym-1478572)

<a id="sym-1480685"></a>

## UMovieScenePiecewiseIntegerBlenderSystem::UMovieScenePiecewiseIntegerBlenderSystem

Source/Runtime/MovieSceneTracks/Public/Systems/MovieScenePiecewiseIntegerBlenderSystem.h, строка 48 · prototype

```
UMovieScenePiecewiseIntegerBlenderSystem::UMovieScenePiecewiseIntegerBlenderSystem(const FObjectInitializer & ObjInit)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478573)

<a id="sym-1480686"></a>

## UMovieScenePiecewiseIntegerBlenderSystem::OnLink

Source/Runtime/MovieSceneTracks/Public/Systems/MovieScenePiecewiseIntegerBlenderSystem.h, строка 53 · prototype

```
void UMovieScenePiecewiseIntegerBlenderSystem::OnLink()
```

[Разбор связанной реализации](symbols-1479.md#sym-1478574)

<a id="sym-1480687"></a>

## UMovieScenePiecewiseIntegerBlenderSystem::OnSchedulePersistentTasks

Source/Runtime/MovieSceneTracks/Public/Systems/MovieScenePiecewiseIntegerBlenderSystem.h, строка 54 · prototype

```
void UMovieScenePiecewiseIntegerBlenderSystem::OnSchedulePersistentTasks(UE::MovieScene::IEntitySystemScheduler * TaskScheduler)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478575)

<a id="sym-1480688"></a>

## UMovieScenePiecewiseIntegerBlenderSystem::OnRun

Source/Runtime/MovieSceneTracks/Public/Systems/MovieScenePiecewiseIntegerBlenderSystem.h, строка 55 · prototype

```
void UMovieScenePiecewiseIntegerBlenderSystem::OnRun(FSystemTaskPrerequisites & InPrerequisites,FSystemSubsequentTasks & Subsequents)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478576)

<a id="sym-1480689"></a>

## UMovieScenePiecewiseIntegerBlenderSystem::ReinitializeAccumulationBuffers

Source/Runtime/MovieSceneTracks/Public/Systems/MovieScenePiecewiseIntegerBlenderSystem.h, строка 59 · prototype

```
void UMovieScenePiecewiseIntegerBlenderSystem::ReinitializeAccumulationBuffers()
```

[Разбор связанной реализации](symbols-1479.md#sym-1478577)

<a id="sym-1480690"></a>

## UMovieScenePiecewiseIntegerBlenderSystem::ZeroAccumulationBuffers

Source/Runtime/MovieSceneTracks/Public/Systems/MovieScenePiecewiseIntegerBlenderSystem.h, строка 60 · prototype

```
void UMovieScenePiecewiseIntegerBlenderSystem::ZeroAccumulationBuffers()
```

[Разбор связанной реализации](symbols-1479.md#sym-1478578)

<a id="sym-1480691"></a>

## UE::MovieScene::FMaterialParameterKey::FMaterialParameterKey

Source/Runtime/MovieSceneTracks/Public/Systems/MovieScenePreAnimatedMaterialParameters.h, строка 19 · prototype

```
UE::MovieScene::FMaterialParameterKey::FMaterialParameterKey(const FObjectComponent & InBoundMaterial,const FName & InParameterName)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478579)

<a id="sym-1480692"></a>

## UE::MovieScene::FMaterialParameterKey::FMaterialParameterKey

Source/Runtime/MovieSceneTracks/Public/Systems/MovieScenePreAnimatedMaterialParameters.h, строка 20 · prototype

```
UE::MovieScene::FMaterialParameterKey::FMaterialParameterKey(const FObjectComponent & InBoundMaterial,const FMaterialParameterInfo & InParameterInfo)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478580)

<a id="sym-1480693"></a>

## UE::MovieScene::FMaterialParameterCollectionScalarTraits::ReplaceObject

Source/Runtime/MovieSceneTracks/Public/Systems/MovieScenePreAnimatedMaterialParameters.h, строка 32 · prototype

```
void UE::MovieScene::FMaterialParameterCollectionScalarTraits::ReplaceObject(FMaterialParameterKey & InOutKey,const FObjectKey & NewObject)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478583)

<a id="sym-1480694"></a>

## UE::MovieScene::FMaterialParameterCollectionScalarTraits::CachePreAnimatedValue

Source/Runtime/MovieSceneTracks/Public/Systems/MovieScenePreAnimatedMaterialParameters.h, строка 34 · prototype

```
float UE::MovieScene::FMaterialParameterCollectionScalarTraits::CachePreAnimatedValue(const FObjectComponent & InBoundMaterial,const FName & ParameterName)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478584)

<a id="sym-1480695"></a>

## UE::MovieScene::FMaterialParameterCollectionScalarTraits::CachePreAnimatedValue

Source/Runtime/MovieSceneTracks/Public/Systems/MovieScenePreAnimatedMaterialParameters.h, строка 35 · prototype

```
float UE::MovieScene::FMaterialParameterCollectionScalarTraits::CachePreAnimatedValue(const FObjectComponent & InBoundMaterial,const FMaterialParameterInfo & ParameterInfo)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478585)

<a id="sym-1480696"></a>

## UE::MovieScene::FMaterialParameterCollectionScalarTraits::RestorePreAnimatedValue

Source/Runtime/MovieSceneTracks/Public/Systems/MovieScenePreAnimatedMaterialParameters.h, строка 37 · prototype

```
void UE::MovieScene::FMaterialParameterCollectionScalarTraits::RestorePreAnimatedValue(const FMaterialParameterKey & InKey,float OldValue,const FRestoreStateParams & Params)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478586)

<a id="sym-1480697"></a>

## UE::MovieScene::FMaterialParameterCollectionVectorTraits::ReplaceObject

Source/Runtime/MovieSceneTracks/Public/Systems/MovieScenePreAnimatedMaterialParameters.h, строка 45 · prototype

```
void UE::MovieScene::FMaterialParameterCollectionVectorTraits::ReplaceObject(FMaterialParameterKey & InOutKey,const FObjectKey & NewObject)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478587)

<a id="sym-1480698"></a>

## UE::MovieScene::FMaterialParameterCollectionVectorTraits::CachePreAnimatedValue

Source/Runtime/MovieSceneTracks/Public/Systems/MovieScenePreAnimatedMaterialParameters.h, строка 47 · prototype

```
FLinearColor UE::MovieScene::FMaterialParameterCollectionVectorTraits::CachePreAnimatedValue(const FObjectComponent & InBoundMaterial,const FName & ParameterName)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478588)

<a id="sym-1480699"></a>

## UE::MovieScene::FMaterialParameterCollectionVectorTraits::CachePreAnimatedValue

Source/Runtime/MovieSceneTracks/Public/Systems/MovieScenePreAnimatedMaterialParameters.h, строка 48 · prototype

```
FLinearColor UE::MovieScene::FMaterialParameterCollectionVectorTraits::CachePreAnimatedValue(const FObjectComponent & InBoundMaterial,const FMaterialParameterInfo & ParameterInfo)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478589)

<a id="sym-1480700"></a>

## UE::MovieScene::FMaterialParameterCollectionVectorTraits::RestorePreAnimatedValue

Source/Runtime/MovieSceneTracks/Public/Systems/MovieScenePreAnimatedMaterialParameters.h, строка 50 · prototype

```
void UE::MovieScene::FMaterialParameterCollectionVectorTraits::RestorePreAnimatedValue(const FMaterialParameterKey & InKey,const FLinearColor & OldValue,const FRestoreStateParams & Params)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478590)

<a id="sym-1480701"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Source/Runtime/MovieSceneTracks/Public/Systems/MovieScenePredictionSystem.h, строка 35 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FMovieSceneActorPredictionResult,FTransform,PredictedTransform)
```

Явное объявление · строки 35–35

```
Объявляет многоадресный делегат. Аргументы объявления — (FMovieSceneActorPredictionResult,FTransform,PredictedTransform). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-1480702"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE

Source/Runtime/MovieSceneTracks/Public/Systems/MovieScenePredictionSystem.h, строка 36 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE(FMovieSceneActorPredictionFailure)
```

Явное объявление · строки 36–36

```
Объявляет многоадресный делегат. Аргументы объявления — (FMovieSceneActorPredictionFailure). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:38  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-1480703"></a>

## UMovieSceneAsyncAction_SequencePrediction::PredictWorldTransformAtTime

Source/Runtime/MovieSceneTracks/Public/Systems/MovieScenePredictionSystem.h, строка 59 · prototype

```
UMovieSceneAsyncAction_SequencePrediction * UMovieSceneAsyncAction_SequencePrediction::PredictWorldTransformAtTime(UMovieSceneSequencePlayer * Player,USceneComponent * TargetComponent,float TimeInSeconds)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478591)

Комментарий исходника

```
Initiate an asynchronous prediction for the specified component's world transform at a specific time in a sequence
Changes in attachment between the sequence's current time, and the predicted time are not accounted for
Calling this function on a stopped sequence player is undefined.

@param Player          An active, currently playing sequence player to use for predicting the transform
@param TargetComponent The component to predict a world transform for
@param TimeInSeconds   The time within the sequence to predict the transform at
@return An asynchronous prediction object that contains Result and Failure delegates
```

<a id="sym-1480704"></a>

## UMovieSceneAsyncAction_SequencePrediction::PredictWorldTransformAtFrame

Source/Runtime/MovieSceneTracks/Public/Systems/MovieScenePredictionSystem.h, строка 73 · prototype

```
UMovieSceneAsyncAction_SequencePrediction * UMovieSceneAsyncAction_SequencePrediction::PredictWorldTransformAtFrame(UMovieSceneSequencePlayer * Player,USceneComponent * TargetComponent,FFrameTime FrameTime)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478593)

Комментарий исходника

```
Initiate an asynchronous prediction for the specified component's world transform at a specific time in a sequence
Changes in attachment between the sequence's current time, and the predicted time are not accounted for
Calling this function on a stopped sequence player is undefined.

@param Player          An active, currently playing sequence player to use for predicting the transform
@param TargetComponent The component to predict a world transform for
@param FrameTime       The frame time to predict at in the sequence's display rate
@return An asynchronous prediction object that contains Result and Failure delegates
```

<a id="sym-1480705"></a>

## UMovieSceneAsyncAction_SequencePrediction::PredictLocalTransformAtTime

Source/Runtime/MovieSceneTracks/Public/Systems/MovieScenePredictionSystem.h, строка 87 · prototype

```
UMovieSceneAsyncAction_SequencePrediction * UMovieSceneAsyncAction_SequencePrediction::PredictLocalTransformAtTime(UMovieSceneSequencePlayer * Player,USceneComponent * TargetComponent,float TimeInSeconds)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478592)

Комментарий исходника

```
Initiate an asynchronous prediction for the specified component's local transform at a specific time in a sequence
Changes in attachment between the sequence's current time, and the predicted time are not accounted for
Calling this function on a stopped sequence player is undefined.

@param Player          An active, currently playing sequence player to use for predicting the transform
@param TargetComponent The component to predict a world transform for
@param TimeInSeconds   The time within the sequence to predict the transform at
@return An asynchronous prediction object that contains Result and Failure delegates
```

<a id="sym-1480706"></a>

## UMovieSceneAsyncAction_SequencePrediction::PredictLocalTransformAtFrame

Source/Runtime/MovieSceneTracks/Public/Systems/MovieScenePredictionSystem.h, строка 101 · prototype

```
UMovieSceneAsyncAction_SequencePrediction * UMovieSceneAsyncAction_SequencePrediction::PredictLocalTransformAtFrame(UMovieSceneSequencePlayer * Player,USceneComponent * TargetComponent,FFrameTime FrameTime)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478594)

Комментарий исходника

```
Initiate an asynchronous prediction for the specified component's local transform at a specific time in a sequence
Changes in attachment between the sequence's current time, and the predicted time are not accounted for
Calling this function on a stopped sequence player is undefined.

@param Player          An active, currently playing sequence player to use for predicting the transform
@param TargetComponent The component to predict a world transform for
@param FrameTime       The frame time to predict at in the sequence's display rate
@return An asynchronous prediction object that contains Result and Failure delegates
```

<a id="sym-1480707"></a>

## UMovieSceneAsyncAction_SequencePrediction::ImportEntities

Source/Runtime/MovieSceneTracks/Public/Systems/MovieScenePredictionSystem.h, строка 109 · prototype

```
void UMovieSceneAsyncAction_SequencePrediction::ImportEntities(UE::MovieScene::FInterrogationChannels * Channels)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478600)

Комментарий исходника

```
Called during the instantiation phase to query the sequence for any transform track entities in the field
and import the necessary entities into the Entity Manager.

@param Channels Interrogation channel map for tracking channels for objects
```

<a id="sym-1480708"></a>

## UMovieSceneAsyncAction_SequencePrediction::Reset

Source/Runtime/MovieSceneTracks/Public/Systems/MovieScenePredictionSystem.h, строка 115 · prototype

```
void UMovieSceneAsyncAction_SequencePrediction::Reset(UMovieSceneEntitySystemLinker * Linker)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478599)

Комментарий исходника

```
Reset this prediction by marking all its entities for unlink
```

<a id="sym-1480709"></a>

## UMovieSceneAsyncAction_SequencePrediction::ReportResult

Source/Runtime/MovieSceneTracks/Public/Systems/MovieScenePredictionSystem.h, строка 124 · prototype

```
void UMovieSceneAsyncAction_SequencePrediction::ReportResult(UE::MovieScene::FInterrogationChannels * Channels,const TSparseArray<TArray<FTransform>> & AllResults)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478597)

Комментарий исходника

```
Report the result for this prediction to any observers

@param Channels    Interrogation channel map for retrieving channels for objects
@param AllResults  The interrogation results for all predictions, in the space requested by this prediction
```

<a id="sym-1480710"></a>

## UMovieSceneAsyncAction_SequencePrediction::ReportResult

Source/Runtime/MovieSceneTracks/Public/Systems/MovieScenePredictionSystem.h, строка 125 · prototype

```
void UMovieSceneAsyncAction_SequencePrediction::ReportResult(UE::MovieScene::FInterrogationChannels * Channels,const TSparseArray<TArray<UE::MovieScene::FIntermediate3DTransform>> & AllResults)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478598)

<a id="sym-1480711"></a>

## UMovieSceneAsyncAction_SequencePrediction::MakePredictionImpl

Source/Runtime/MovieSceneTracks/Public/Systems/MovieScenePredictionSystem.h, строка 129 · prototype

```
UMovieSceneAsyncAction_SequencePrediction * UMovieSceneAsyncAction_SequencePrediction::MakePredictionImpl(UMovieSceneSequencePlayer * Player,USceneComponent * TargetComponent,float TimeInSeconds,bool bInWorldSpace)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478595)

<a id="sym-1480712"></a>

## UMovieSceneAsyncAction_SequencePrediction::MakePredictionImpl

Source/Runtime/MovieSceneTracks/Public/Systems/MovieScenePredictionSystem.h, строка 130 · prototype

```
UMovieSceneAsyncAction_SequencePrediction * UMovieSceneAsyncAction_SequencePrediction::MakePredictionImpl(UMovieSceneSequencePlayer * Player,USceneComponent * TargetComponent,FFrameTime TickResolutionTime,bool bInWorldSpace)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478596)

<a id="sym-1480713"></a>

## UMovieSceneAsyncAction_SequencePrediction::ImportTransformEntities

Source/Runtime/MovieSceneTracks/Public/Systems/MovieScenePredictionSystem.h, строка 132 · prototype

```
int32 UMovieSceneAsyncAction_SequencePrediction::ImportTransformEntities(UMovieSceneEntitySystemLinker * Linker,const UE::MovieScene::FEntityImportSequenceParams & ImportParams,const FGuid & ObjectGuid,FFrameTime PredictedTime,const FMovieSceneEntityComponentField * ComponentField,const UE::MovieScene::FInterrogationKey & InterrogationKey)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478601)

<a id="sym-1480714"></a>

## UMovieSceneAsyncAction_SequencePrediction::ImportTransformEntities

Source/Runtime/MovieSceneTracks/Public/Systems/MovieScenePredictionSystem.h, строка 133 · prototype

```
int32 UMovieSceneAsyncAction_SequencePrediction::ImportTransformEntities(UObject * PredicateObject,UObject * ObjectContext,const UE::MovieScene::FInterrogationKey & InterrogationKey)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478603)

<a id="sym-1480715"></a>

## UMovieSceneAsyncAction_SequencePrediction::ImportLocalTransforms

Source/Runtime/MovieSceneTracks/Public/Systems/MovieScenePredictionSystem.h, строка 135 · prototype

```
void UMovieSceneAsyncAction_SequencePrediction::ImportLocalTransforms(UE::MovieScene::FInterrogationChannels * Channels,USceneComponent * InSceneComponent)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478604)

<a id="sym-1480716"></a>

## UMovieSceneAsyncAction_SequencePrediction::ImportTransformHierarchy

Source/Runtime/MovieSceneTracks/Public/Systems/MovieScenePredictionSystem.h, строка 136 · prototype

```
void UMovieSceneAsyncAction_SequencePrediction::ImportTransformHierarchy(UE::MovieScene::FInterrogationChannels * Channels,USceneComponent * InSceneComponent)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478605)

<a id="sym-1480717"></a>

## UMovieScenePredictionSystem::UMovieScenePredictionSystem

Source/Runtime/MovieSceneTracks/Public/Systems/MovieScenePredictionSystem.h, строка 184 · prototype

```
UMovieScenePredictionSystem::UMovieScenePredictionSystem(const FObjectInitializer & ObjInit)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478606)

<a id="sym-1480718"></a>

## UMovieScenePredictionSystem::AddPendingPrediction

Source/Runtime/MovieSceneTracks/Public/Systems/MovieScenePredictionSystem.h, строка 186 · prototype

```
void UMovieScenePredictionSystem::AddPendingPrediction(UMovieSceneAsyncAction_SequencePrediction * Prediction)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478612)

<a id="sym-1480719"></a>

## UMovieScenePredictionSystem::MakeNewInterrogation

Source/Runtime/MovieSceneTracks/Public/Systems/MovieScenePredictionSystem.h, строка 188 · prototype

```
int32 UMovieScenePredictionSystem::MakeNewInterrogation(FFrameTime InTime)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478613)

<a id="sym-1480720"></a>

## UMovieScenePredictionSystem::IsRelevantImpl

Source/Runtime/MovieSceneTracks/Public/Systems/MovieScenePredictionSystem.h, строка 192 · prototype

```
bool UMovieScenePredictionSystem::IsRelevantImpl(UMovieSceneEntitySystemLinker * InLinker) const
```

[Разбор связанной реализации](symbols-1479.md#sym-1478607)

<a id="sym-1480721"></a>

## UMovieScenePredictionSystem::OnRun

Source/Runtime/MovieSceneTracks/Public/Systems/MovieScenePredictionSystem.h, строка 193 · prototype

```
void UMovieScenePredictionSystem::OnRun(FSystemTaskPrerequisites & InPrerequisites,FSystemSubsequentTasks & Subsequents)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478608)

<a id="sym-1480722"></a>

## UMovieScenePropertyInstantiatorSystem::UMovieScenePropertyInstantiatorSystem

Source/Runtime/MovieSceneTracks/Public/Systems/MovieScenePropertyInstantiator.h, строка 47 · prototype

```
UMovieScenePropertyInstantiatorSystem::UMovieScenePropertyInstantiatorSystem(const FObjectInitializer & ObjInit)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478617)

<a id="sym-1480723"></a>

## UMovieScenePropertyInstantiatorSystem::GetStatsForProperty

Source/Runtime/MovieSceneTracks/Public/Systems/MovieScenePropertyInstantiator.h, строка 52 · prototype

```
UE::MovieScene::FPropertyStats UMovieScenePropertyInstantiatorSystem::GetStatsForProperty(UE::MovieScene::FCompositePropertyTypeID PropertyID) const
```

[Разбор связанной реализации](symbols-1479.md#sym-1478618)

Комментарий исходника

```
Retrieve the stats for a specific property
```

<a id="sym-1480724"></a>

## UMovieScenePropertyInstantiatorSystem::RecomposeBlend

Source/Runtime/MovieSceneTracks/Public/Systems/MovieScenePropertyInstantiator.h, строка 65 · function

```
UE::MovieScene::TRecompositionResult<ValueType> UMovieScenePropertyInstantiatorSystem::RecomposeBlend(const UE::MovieScene::TPropertyComponents<PropertyTraits> & InComponents,const UE::MovieScene::FDecompositionQuery & InQuery,const ValueType & InCurrentValue)
```

AST · строки 65–82

```
67 Объявляет — using namespace UE::MovieScene;
69 Операция — using StorageType = typename PropertyTraits::StorageType;
71 Объявляет — StorageType TmpStorage{};
72 Вызывает ConvertOperationalProperty(InCurrentValue, TmpStorage)
74 Объявляет — UE::MovieScene::TRecompositionResult<StorageType> Result = RecomposeBlendOperational(InComponents, InQuery, TmpStorage);
76 Объявляет — UE::MovieScene::TRecompositionResult<ValueType> ConversionResult(InCurrentValue, Result.Values.Num());
77 Цикл — for (int32 Index = 0; Index < Result.Values.Num(); ++Index)
79   Вызывает ConvertOperationalProperty(Result.Values[Index], ConversionResult.Values[Index])
81 Возвращает ConversionResult
```

<a id="sym-1480725"></a>

## UMovieScenePropertyInstantiatorSystem::RecomposeBlendOperational

Source/Runtime/MovieSceneTracks/Public/Systems/MovieScenePropertyInstantiator.h, строка 95 · prototype

```
UE::MovieScene::TRecompositionResult<typename PropertyTraits::StorageType> UMovieScenePropertyInstantiatorSystem::RecomposeBlendOperational(const UE::MovieScene::TPropertyComponents<PropertyTraits> & InComponents,const UE::MovieScene::FDecompositionQuery & InQuery,const typename PropertyTraits::StorageType & InCurrentValue)
```

[Разбор связанной реализации](symbols-1481.md#sym-1480751)

Комментарий исходника

```
Recompose a value from the constituent parts specified in InQuery, taking into account the weightings of each channel.
For instance, if a property comprises 3 additive values (a:1, b:2, c:3), and we recompose 'a' with an InCurrentValue of 10, the result for a would be 5.

@param InComponents   The components that define the property to decompose
@param InQuery        The query defining the entities and object to recompose
@param InCurrentValue The value of the property to recompose
@return A result matching the storage type of the components, containing recomposed values for each of the entities specified in InQuery
```

<a id="sym-1480726"></a>

## UMovieScenePropertyInstantiatorSystem::FindPropertyFromSource

Source/Runtime/MovieSceneTracks/Public/Systems/MovieScenePropertyInstantiator.h, строка 97 · prototype

```
UE::MovieScene::FPropertyRecomposerPropertyInfo UMovieScenePropertyInstantiatorSystem::FindPropertyFromSource(FMovieSceneEntityID EntityID,UObject * Object) const
```

[Разбор связанной реализации](symbols-1479.md#sym-1478642)

<a id="sym-1480727"></a>

## UMovieScenePropertyInstantiatorSystem::OnRun

Source/Runtime/MovieSceneTracks/Public/Systems/MovieScenePropertyInstantiator.h, строка 101 · prototype

```
void UMovieScenePropertyInstantiatorSystem::OnRun(FSystemTaskPrerequisites & InPrerequisites,FSystemSubsequentTasks & Subsequents)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478624)

<a id="sym-1480728"></a>

## UMovieScenePropertyInstantiatorSystem::OnLink

Source/Runtime/MovieSceneTracks/Public/Systems/MovieScenePropertyInstantiator.h, строка 102 · prototype

```
void UMovieScenePropertyInstantiatorSystem::OnLink()
```

[Разбор связанной реализации](symbols-1479.md#sym-1478619)

<a id="sym-1480729"></a>

## UMovieScenePropertyInstantiatorSystem::OnUnlink

Source/Runtime/MovieSceneTracks/Public/Systems/MovieScenePropertyInstantiator.h, строка 103 · prototype

```
void UMovieScenePropertyInstantiatorSystem::OnUnlink()
```

[Разбор связанной реализации](symbols-1479.md#sym-1478620)

<a id="sym-1480730"></a>

## UMovieScenePropertyInstantiatorSystem::OnCleanTaggedGarbage

Source/Runtime/MovieSceneTracks/Public/Systems/MovieScenePropertyInstantiator.h, строка 104 · prototype

```
void UMovieScenePropertyInstantiatorSystem::OnCleanTaggedGarbage()
```

[Разбор связанной реализации](symbols-1479.md#sym-1478622)

<a id="sym-1480731"></a>

## UMovieScenePropertyInstantiatorSystem::OnObjectsReplaced

Source/Runtime/MovieSceneTracks/Public/Systems/MovieScenePropertyInstantiator.h, строка 108 · prototype

```
void UMovieScenePropertyInstantiatorSystem::OnObjectsReplaced(const TMap<UObject *,UObject * > & ReplacementMap)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478623)

<a id="sym-1480732"></a>

## UMovieScenePropertyInstantiatorSystem::FContributorKey::FContributorKey

Source/Runtime/MovieSceneTracks/Public/Systems/MovieScenePropertyInstantiator.h, строка 117 · function

```
UMovieScenePropertyInstantiatorSystem::FContributorKey::FContributorKey(int32 InPropertyIndex)
```

AST · строки 117–119

```
118 Инициализирует — : PropertyIndex(InPropertyIndex)
119 Пустое тело функции.
```

<a id="sym-1480733"></a>

## UMovieScenePropertyInstantiatorSystem::GetTypeHash

Source/Runtime/MovieSceneTracks/Public/Systems/MovieScenePropertyInstantiator.h, строка 123 · function

```
uint32 UMovieScenePropertyInstantiatorSystem::GetTypeHash(FContributorKey In)
```

Возвращает результат GetTypeHash с аргументами In.PropertyIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 123–126

```
125 Возвращает GetTypeHash(In.PropertyIndex)
```

<a id="sym-1480734"></a>

## UMovieScenePropertyInstantiatorSystem::operator ==

Source/Runtime/MovieSceneTracks/Public/Systems/MovieScenePropertyInstantiator.h, строка 128 · function

```
bool UMovieScenePropertyInstantiatorSystem::operator ==(FContributorKey A,FContributorKey B)
```

Результат определяет оператор == для левого операнда A.PropertyIndex и правого операнда B.PropertyIndex.

AST · строки 128–131

```
130 Возвращает A.PropertyIndex == B.PropertyIndex
```

<a id="sym-1480735"></a>

## UMovieScenePropertyInstantiatorSystem::FObjectPropertyInfo::FObjectPropertyInfo

Source/Runtime/MovieSceneTracks/Public/Systems/MovieScenePropertyInstantiator.h, строка 136 · function

```
UMovieScenePropertyInstantiatorSystem::FObjectPropertyInfo::FObjectPropertyInfo(UE::MovieScene::FResolvedProperty && InProperty)
```

AST · строки 136–145

```
137 Инициализирует — : Property(MoveTemp(InProperty)) , BoundObject(nullptr) , BlendChannel(FMovieSceneBlendChannelID::INVALID_BLEND_CHANNEL) , bWantsRestoreState( false) , bSupportsFastPath( true) , bNeedsInitialValue( false) , bMaxHBiasHasChanged(false) , bIsPartiallyAnimated(false)
145 Пустое тело функции.
```

<a id="sym-1480736"></a>

## UMovieScenePropertyInstantiatorSystem::FPropertyParameters::MakeContributorKey

Source/Runtime/MovieSceneTracks/Public/Systems/MovieScenePropertyInstantiator.h, строка 198 · prototype

```
FContributorKey UMovieScenePropertyInstantiatorSystem::FPropertyParameters::MakeContributorKey() const
```

[Разбор связанной реализации](symbols-1479.md#sym-1478616)

<a id="sym-1480737"></a>

## UMovieScenePropertyInstantiatorSystem::FPropertyParameters::MakeOutputComponentType

Source/Runtime/MovieSceneTracks/Public/Systems/MovieScenePropertyInstantiator.h, строка 200 · prototype

```
void UMovieScenePropertyInstantiatorSystem::FPropertyParameters::MakeOutputComponentType(const UE::MovieScene::FEntityManager & EntityManager,TArrayView<const UE::MovieScene::FPropertyCompositeDefinition> Composites,UE::MovieScene::FComponentMask & OutComponentType) const
```

[Разбор связанной реализации](symbols-1479.md#sym-1478645)

<a id="sym-1480738"></a>

## UMovieScenePropertyInstantiatorSystem::DiscoverInvalidatedProperties

Source/Runtime/MovieSceneTracks/Public/Systems/MovieScenePropertyInstantiator.h, строка 206 · prototype

```
void UMovieScenePropertyInstantiatorSystem::DiscoverInvalidatedProperties(TBitArray<> & OutInvalidatedProperties)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478625)

<a id="sym-1480739"></a>

## UMovieScenePropertyInstantiatorSystem::DiscoverExpiredProperties

Source/Runtime/MovieSceneTracks/Public/Systems/MovieScenePropertyInstantiator.h, строка 207 · prototype

```
void UMovieScenePropertyInstantiatorSystem::DiscoverExpiredProperties(TBitArray<> & OutInvalidatedProperties)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478629)

<a id="sym-1480740"></a>

## UMovieScenePropertyInstantiatorSystem::DiscoverNewProperties

Source/Runtime/MovieSceneTracks/Public/Systems/MovieScenePropertyInstantiator.h, строка 208 · prototype

```
void UMovieScenePropertyInstantiatorSystem::DiscoverNewProperties(TBitArray<> & OutInvalidatedProperties)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478626)

<a id="sym-1480741"></a>

## UMovieScenePropertyInstantiatorSystem::UpgradeFloatToDoubleProperties

Source/Runtime/MovieSceneTracks/Public/Systems/MovieScenePropertyInstantiator.h, строка 209 · prototype

```
void UMovieScenePropertyInstantiatorSystem::UpgradeFloatToDoubleProperties(const TBitArray<> & InvalidatedProperties)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478631)

<a id="sym-1480742"></a>

## UMovieScenePropertyInstantiatorSystem::ProcessInvalidatedProperties

Source/Runtime/MovieSceneTracks/Public/Systems/MovieScenePropertyInstantiator.h, строка 210 · prototype

```
void UMovieScenePropertyInstantiatorSystem::ProcessInvalidatedProperties(const TBitArray<> & InvalidatedProperties)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478634)

<a id="sym-1480743"></a>

## UMovieScenePropertyInstantiatorSystem::UpdatePropertyInfo

Source/Runtime/MovieSceneTracks/Public/Systems/MovieScenePropertyInstantiator.h, строка 211 · prototype

```
void UMovieScenePropertyInstantiatorSystem::UpdatePropertyInfo(const FPropertyParameters & Params)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478637)

<a id="sym-1480744"></a>

## UMovieScenePropertyInstantiatorSystem::InitializeFastPath

Source/Runtime/MovieSceneTracks/Public/Systems/MovieScenePropertyInstantiator.h, строка 212 · prototype

```
void UMovieScenePropertyInstantiatorSystem::InitializeFastPath(const FPropertyParameters & Params)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478638)

<a id="sym-1480745"></a>

## UMovieScenePropertyInstantiatorSystem::InitializeBlendPath

Source/Runtime/MovieSceneTracks/Public/Systems/MovieScenePropertyInstantiator.h, строка 213 · prototype

```
void UMovieScenePropertyInstantiatorSystem::InitializeBlendPath(const FPropertyParameters & Params)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478640)

<a id="sym-1480746"></a>

## UMovieScenePropertyInstantiatorSystem::DestroyStaleProperty

Source/Runtime/MovieSceneTracks/Public/Systems/MovieScenePropertyInstantiator.h, строка 215 · prototype

```
void UMovieScenePropertyInstantiatorSystem::DestroyStaleProperty(int32 PropertyIndex)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478635)

<a id="sym-1480747"></a>

## UMovieScenePropertyInstantiatorSystem::PostDestroyStaleProperties

Source/Runtime/MovieSceneTracks/Public/Systems/MovieScenePropertyInstantiator.h, строка 216 · prototype

```
void UMovieScenePropertyInstantiatorSystem::PostDestroyStaleProperties()
```

[Разбор связанной реализации](symbols-1479.md#sym-1478636)

<a id="sym-1480748"></a>

## UMovieScenePropertyInstantiatorSystem::SetupBlenderSystem

Source/Runtime/MovieSceneTracks/Public/Systems/MovieScenePropertyInstantiator.h, строка 218 · prototype

```
FSetupBlenderSystemResult UMovieScenePropertyInstantiatorSystem::SetupBlenderSystem(const FPropertyParameters & Params)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478639)

<a id="sym-1480749"></a>

## UMovieScenePropertyInstantiatorSystem::ResolveProperty

Source/Runtime/MovieSceneTracks/Public/Systems/MovieScenePropertyInstantiator.h, строка 220 · prototype

```
bool UMovieScenePropertyInstantiatorSystem::ResolveProperty(UE::MovieScene::FCustomAccessorView CustomAccessors,UObject * Object,const FMovieScenePropertyBinding & PropertyBinding,const UE::MovieScene::FEntityGroupID & GroupID,int32 PropertyDefinitionIndex)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478641)

<a id="sym-1480750"></a>

## UMovieScenePropertyInstantiatorSystem::InitializePropertyMetaData

Source/Runtime/MovieSceneTracks/Public/Systems/MovieScenePropertyInstantiator.h, строка 222 · prototype

```
void UMovieScenePropertyInstantiatorSystem::InitializePropertyMetaData(FSystemTaskPrerequisites & InPrerequisites,FSystemSubsequentTasks & Subsequents)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478644)

<a id="sym-1480751"></a>

## UMovieScenePropertyInstantiatorSystem::RecomposeBlendOperational

Source/Runtime/MovieSceneTracks/Public/Systems/MovieScenePropertyInstantiator.h, строка 249 · function

```
UE::MovieScene::TRecompositionResult<typename PropertyTraits::StorageType> UMovieScenePropertyInstantiatorSystem::RecomposeBlendOperational(const UE::MovieScene::TPropertyComponents<PropertyTraits> & Components,const UE::MovieScene::FDecompositionQuery & InQuery,const typename PropertyTraits::StorageType & InCurrentValue)
```

AST · строки 249–252

```
251 Возвращает RecomposerImpl.RecomposeBlendOperational<PropertyTraits>(Components, InQuery, InCurrentValue)
```

<a id="sym-1480752"></a>

## UMovieScenePropertyNotificationSystem::UMovieScenePropertyNotificationSystem

Source/Runtime/MovieSceneTracks/Public/Systems/MovieScenePropertyNotificationSystem.h, строка 19 · prototype

```
UMovieScenePropertyNotificationSystem::UMovieScenePropertyNotificationSystem(const FObjectInitializer & ObjInit)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478648)

<a id="sym-1480753"></a>

## UMovieScenePropertyNotificationSystem::OnRun

Source/Runtime/MovieSceneTracks/Public/Systems/MovieScenePropertyNotificationSystem.h, строка 23 · prototype

```
void UMovieScenePropertyNotificationSystem::OnRun(FSystemTaskPrerequisites & InPrerequisites,FSystemSubsequentTasks & Subsequents)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478649)

<a id="sym-1480754"></a>

## UMovieScenePropertySystem::UMovieScenePropertySystem

Source/Runtime/MovieSceneTracks/Public/Systems/MovieScenePropertySystem.h, строка 23 · prototype

```
UMovieScenePropertySystem::UMovieScenePropertySystem(const FObjectInitializer & ObjInit)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478650)

<a id="sym-1480755"></a>

## UMovieScenePropertySystem::BindToProperty

Source/Runtime/MovieSceneTracks/Public/Systems/MovieScenePropertySystem.h, строка 29 · function

```
void UMovieScenePropertySystem::BindToProperty(const UE::MovieScene::TPropertyComponents<PropertyTraits> & InComponents)
```

AST · строки 29–35

```
31 Вызывает check(!RelevantComponent && !CompositePropertyID)
33 Записывает в RelevantComponent значение InComponents.PropertyTag
34 Записывает в CompositePropertyID значение InComponents.CompositeID
```

<a id="sym-1480756"></a>

## UMovieScenePropertySystem::OnLink

Source/Runtime/MovieSceneTracks/Public/Systems/MovieScenePropertySystem.h, строка 39 · prototype

```
void UMovieScenePropertySystem::OnLink()
```

[Разбор связанной реализации](symbols-1479.md#sym-1478651)

<a id="sym-1480757"></a>

## UMovieScenePropertySystem::OnSchedulePersistentTasks

Source/Runtime/MovieSceneTracks/Public/Systems/MovieScenePropertySystem.h, строка 40 · prototype

```
void UMovieScenePropertySystem::OnSchedulePersistentTasks(UE::MovieScene::IEntitySystemScheduler * TaskScheduler)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478652)

<a id="sym-1480758"></a>

## UMovieScenePropertySystem::OnRun

Source/Runtime/MovieSceneTracks/Public/Systems/MovieScenePropertySystem.h, строка 41 · prototype

```
void UMovieScenePropertySystem::OnRun(FSystemTaskPrerequisites & InPrerequisites,FSystemSubsequentTasks & Subsequents)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478653)

<a id="sym-1480759"></a>

## UMovieScenePropertySystem::SavePreAnimatedState

Source/Runtime/MovieSceneTracks/Public/Systems/MovieScenePropertySystem.h, строка 43 · prototype

```
void UMovieScenePropertySystem::SavePreAnimatedState(const FPreAnimationParameters & InParameters)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478654)

<a id="sym-1480760"></a>

## UMovieScenePropertySystem::RestorePreAnimatedState

Source/Runtime/MovieSceneTracks/Public/Systems/MovieScenePropertySystem.h, строка 44 · prototype

```
void UMovieScenePropertySystem::RestorePreAnimatedState(const FPreAnimationParameters & InParameters)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478659)

<a id="sym-1480761"></a>

## UMovieSceneQuaternionBlenderSystem::UMovieSceneQuaternionBlenderSystem

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneQuaternionBlenderSystem.h, строка 36 · prototype

```
UMovieSceneQuaternionBlenderSystem::UMovieSceneQuaternionBlenderSystem(const FObjectInitializer & ObjInit)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478669)

<a id="sym-1480762"></a>

## UMovieSceneQuaternionBlenderSystem::OnSchedulePersistentTasks

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneQuaternionBlenderSystem.h, строка 38 · prototype

```
void UMovieSceneQuaternionBlenderSystem::OnSchedulePersistentTasks(UE::MovieScene::IEntitySystemScheduler * TaskScheduler)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478670)

<a id="sym-1480763"></a>

## UMovieSceneQuaternionBlenderSystem::OnRun

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneQuaternionBlenderSystem.h, строка 39 · prototype

```
void UMovieSceneQuaternionBlenderSystem::OnRun(FSystemTaskPrerequisites & InPrerequisites,FSystemSubsequentTasks & Subsequents)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478671)

<a id="sym-1480764"></a>

## UMovieSceneQuaternionBlenderSystem::DispatchDecomposeTask

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneQuaternionBlenderSystem.h, строка 41 · prototype

```
FGraphEventRef UMovieSceneQuaternionBlenderSystem::DispatchDecomposeTask(const UE::MovieScene::FValueDecompositionParams & Params,UE::MovieScene::FAlignedDecomposedValue * Output)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478672)

<a id="sym-1480765"></a>

## UMovieSceneQuaternionInterpolationRotationSystem::UMovieSceneQuaternionInterpolationRotationSystem

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneQuaternionInterpolationRotationSystem.h, строка 16 · prototype

```
UMovieSceneQuaternionInterpolationRotationSystem::UMovieSceneQuaternionInterpolationRotationSystem(const FObjectInitializer & ObjInit)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478675)

<a id="sym-1480766"></a>

## UMovieSceneQuaternionInterpolationRotationSystem::IsRelevantImpl

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneQuaternionInterpolationRotationSystem.h, строка 19 · prototype

```
bool UMovieSceneQuaternionInterpolationRotationSystem::IsRelevantImpl(UMovieSceneEntitySystemLinker * InLinker) const
```

[Разбор связанной реализации](symbols-1479.md#sym-1478676)

<a id="sym-1480767"></a>

## UMovieSceneQuaternionInterpolationRotationSystem::OnSchedulePersistentTasks

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneQuaternionInterpolationRotationSystem.h, строка 20 · prototype

```
void UMovieSceneQuaternionInterpolationRotationSystem::OnSchedulePersistentTasks(UE::MovieScene::IEntitySystemScheduler * TaskScheduler)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478677)

<a id="sym-1480768"></a>

## UMovieSceneQuaternionInterpolationRotationSystem::OnRun

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneQuaternionInterpolationRotationSystem.h, строка 21 · prototype

```
void UMovieSceneQuaternionInterpolationRotationSystem::OnRun(FSystemTaskPrerequisites & InPrerequisites,FSystemSubsequentTasks & Subsequents)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478678)

<a id="sym-1480769"></a>

## UMovieSceneRotatorPropertySystem::UMovieSceneRotatorPropertySystem

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneRotatorPropertySystem.h, строка 15 · prototype

```
UMovieSceneRotatorPropertySystem::UMovieSceneRotatorPropertySystem(const FObjectInitializer & InObjectInitializer)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478679)

<a id="sym-1480770"></a>

## UMovieSceneRotatorPropertySystem::OnRun

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneRotatorPropertySystem.h, строка 18 · prototype

```
void UMovieSceneRotatorPropertySystem::OnRun(FSystemTaskPrerequisites & InPrerequisites,FSystemSubsequentTasks & InSubsequents)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478680)

Комментарий исходника

```
~ Begin UMovieSceneEntitySystem
```

<a id="sym-1480771"></a>

## UE::MovieScene::FBoneTransformFinalizeData::FBoneTransformFinalizeData

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneSkeletalAnimationSystem.h, строка 43 · prototype

```
UE::MovieScene::FBoneTransformFinalizeData::FBoneTransformFinalizeData()
```

[Разбор связанной реализации](symbols-1479.md#sym-1478689)

<a id="sym-1480772"></a>

## UE::MovieScene::FBoneTransformFinalizeData::Register

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneSkeletalAnimationSystem.h, строка 58 · prototype

```
void UE::MovieScene::FBoneTransformFinalizeData::Register(USkeletalMeshComponent * InSkeleletalMeshCompononent,ESwapRootBone InSwapRootBone,FTransform & InMeshRelativeRootMotionTransform,TOptional<FTransform> InInitialActorTransform)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478690)

<a id="sym-1480773"></a>

## UE::MovieScene::FBoneTransformFinalizeData::Unregister

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneSkeletalAnimationSystem.h, строка 59 · prototype

```
void UE::MovieScene::FBoneTransformFinalizeData::Unregister()
```

[Разбор связанной реализации](symbols-1479.md#sym-1478694)

<a id="sym-1480774"></a>

## UE::MovieScene::FBoneTransformFinalizeData::BoneTransformFinalized

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneSkeletalAnimationSystem.h, строка 60 · prototype

```
void UE::MovieScene::FBoneTransformFinalizeData::BoneTransformFinalized()
```

[Разбор связанной реализации](symbols-1479.md#sym-1478695)

<a id="sym-1480775"></a>

## UE::MovieScene::FSkeletalAnimationSystemData::ResetSkeletalAnimations

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneSkeletalAnimationSystem.h, строка 86 · prototype

```
void UE::MovieScene::FSkeletalAnimationSystemData::ResetSkeletalAnimations()
```

[Разбор связанной реализации](symbols-1479.md#sym-1478696)

<a id="sym-1480776"></a>

## UMovieSceneSkeletalAnimationSystem::UMovieSceneSkeletalAnimationSystem

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneSkeletalAnimationSystem.h, строка 105 · prototype

```
UMovieSceneSkeletalAnimationSystem::UMovieSceneSkeletalAnimationSystem(const FObjectInitializer & ObjInit)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478717)

<a id="sym-1480777"></a>

## UMovieSceneSkeletalAnimationSystem::ResolveSkeletalMeshComponentBinding

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneSkeletalAnimationSystem.h, строка 107 · prototype

```
UObject * UMovieSceneSkeletalAnimationSystem::ResolveSkeletalMeshComponentBinding(UObject * InObject)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478718)

<a id="sym-1480778"></a>

## UMovieSceneSkeletalAnimationSystem::GetRootMotionOffset

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneSkeletalAnimationSystem.h, строка 109 · prototype

```
FTransform UMovieSceneSkeletalAnimationSystem::GetRootMotionOffset(UObject * InObject) const
```

[Разбор связанной реализации](symbols-1479.md#sym-1478719)

<a id="sym-1480779"></a>

## UMovieSceneSkeletalAnimationSystem::UpdateRootMotionOffset

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneSkeletalAnimationSystem.h, строка 110 · prototype

```
void UMovieSceneSkeletalAnimationSystem::UpdateRootMotionOffset(UObject * InObject)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478720)

<a id="sym-1480780"></a>

## UMovieSceneSkeletalAnimationSystem::GetInitialActorTransform

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneSkeletalAnimationSystem.h, строка 112 · prototype

```
TOptional<FTransform> UMovieSceneSkeletalAnimationSystem::GetInitialActorTransform(UObject * InObject) const
```

[Разбор связанной реализации](symbols-1479.md#sym-1478721)

<a id="sym-1480781"></a>

## UMovieSceneSkeletalAnimationSystem::GetInverseMeshToActorRotation

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneSkeletalAnimationSystem.h, строка 113 · prototype

```
TOptional<FQuat> UMovieSceneSkeletalAnimationSystem::GetInverseMeshToActorRotation(UObject * InObject) const
```

[Разбор связанной реализации](symbols-1479.md#sym-1478722)

<a id="sym-1480782"></a>

## UMovieSceneSkeletalAnimationSystem::FAnimationGroupingPolicy::GetGroupKey

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneSkeletalAnimationSystem.h, строка 121 · function

```
bool UMovieSceneSkeletalAnimationSystem::FAnimationGroupingPolicy::GetGroupKey(UObject * Object,FMovieSceneSkeletalAnimationComponentData ComponentData,GroupKeyType & OutGroupKey)
```

AST · строки 121–127

```
125 Записывает в OutGroupKey значение FObjectKey(Object)
126 Возвращает true
```

<a id="sym-1480783"></a>

## UMovieSceneSkeletalAnimationSystem::FAnimationGroupingPolicy::OnObjectsReplaced

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneSkeletalAnimationSystem.h, строка 130 · function

```
bool UMovieSceneSkeletalAnimationSystem::FAnimationGroupingPolicy::OnObjectsReplaced(GroupKeyType & InOutKey,const TMap<UObject *,UObject * > & ReplacementMap)
```

AST · строки 130–138

```
132 Если (UObject* const * NewObject = ReplacementMap.Find(InOutKey.ResolveObjectPtr()))
134   Записывает в InOutKey значение *NewObject
135   Возвращает true
137 Возвращает false
```

<a id="sym-1480784"></a>

## UMovieSceneSkeletalAnimationSystem::OnSchedulePersistentTasks

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneSkeletalAnimationSystem.h, строка 145 · prototype

```
void UMovieSceneSkeletalAnimationSystem::OnSchedulePersistentTasks(UE::MovieScene::IEntitySystemScheduler * TaskScheduler)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478723)

<a id="sym-1480785"></a>

## UMovieSceneSkeletalAnimationSystem::OnRun

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneSkeletalAnimationSystem.h, строка 146 · prototype

```
void UMovieSceneSkeletalAnimationSystem::OnRun(FSystemTaskPrerequisites & InPrerequisites,FSystemSubsequentTasks & Subsequents)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478726)

<a id="sym-1480786"></a>

## UMovieSceneSkeletalAnimationSystem::OnLink

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneSkeletalAnimationSystem.h, строка 147 · prototype

```
void UMovieSceneSkeletalAnimationSystem::OnLink()
```

[Разбор связанной реализации](symbols-1479.md#sym-1478727)

<a id="sym-1480787"></a>

## UMovieSceneSkeletalAnimationSystem::OnUnlink

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneSkeletalAnimationSystem.h, строка 148 · prototype

```
void UMovieSceneSkeletalAnimationSystem::OnUnlink()
```

[Разбор связанной реализации](symbols-1479.md#sym-1478728)

<a id="sym-1480788"></a>

## UMovieSceneSkeletalAnimationSystem::IsRelevantImpl

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneSkeletalAnimationSystem.h, строка 150 · prototype

```
bool UMovieSceneSkeletalAnimationSystem::IsRelevantImpl(UMovieSceneEntitySystemLinker * InLinker) const
```

[Разбор связанной реализации](symbols-1479.md#sym-1478729)

<a id="sym-1480789"></a>

## UMovieSceneSkeletalAnimationSystem::CleanSystemData

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneSkeletalAnimationSystem.h, строка 152 · prototype

```
void UMovieSceneSkeletalAnimationSystem::CleanSystemData()
```

[Разбор связанной реализации](symbols-1479.md#sym-1478730)

<a id="sym-1480790"></a>

## UMovieSceneStringPropertySystem::UMovieSceneStringPropertySystem

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneStringPropertySystem.h, строка 15 · prototype

```
UMovieSceneStringPropertySystem::UMovieSceneStringPropertySystem(const FObjectInitializer & ObjInit)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478749)

<a id="sym-1480791"></a>

## UMovieSceneStringPropertySystem::OnRun

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneStringPropertySystem.h, строка 17 · prototype

```
void UMovieSceneStringPropertySystem::OnRun(FSystemTaskPrerequisites & InPrerequisites,FSystemSubsequentTasks & Subsequents)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478750)

<a id="sym-1480792"></a>

## UMovieSceneTextPropertySystem::UMovieSceneTextPropertySystem

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneTextPropertySystem.h, строка 14 · prototype

```
UMovieSceneTextPropertySystem::UMovieSceneTextPropertySystem(const FObjectInitializer & InObjectInitializer)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478751)

<a id="sym-1480793"></a>

## UMovieSceneTextPropertySystem::OnRun

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneTextPropertySystem.h, строка 17 · prototype

```
void UMovieSceneTextPropertySystem::OnRun(FSystemTaskPrerequisites & InPrerequisites,FSystemSubsequentTasks & Subsequents)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478752)

Комментарий исходника

```
~ Begin UMovieSceneEntitySystem
```

<a id="sym-1480794"></a>

## FInstanceToParentPair::FInstanceToParentPair

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneTransformOriginSystem.h, строка 21 · function

```
FInstanceToParentPair::FInstanceToParentPair(const UE::MovieScene::FInstanceHandle Child,const UE::MovieScene::FInstanceHandle Parent,const int32 Depth)
```

AST · строки 21–26

```
23 Записывает в this->Child значение Child
24 Записывает в this->Parent значение Parent
25 Записывает в this->Depth значение Depth
```

<a id="sym-1480795"></a>

## FInstanceToParentPair::operator <

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneTransformOriginSystem.h, строка 28 · function

```
bool FInstanceToParentPair::operator <(const FInstanceToParentPair & Other) const
```

Результат определяет оператор < для левого операнда Depth и правого операнда Other.Depth.

AST · строки 28–31

```
30 Возвращает Depth < Other.Depth
```

<a id="sym-1480796"></a>

## FInstanceToParentPair::operator ==

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneTransformOriginSystem.h, строка 33 · function

```
bool FInstanceToParentPair::operator ==(const FInstanceToParentPair & Other) const
```

AST · строки 33–36

```
35 Возвращает Child == Other.Child && Parent == Other.Parent
```

<a id="sym-1480797"></a>

## UMovieSceneTransformOriginInstantiatorSystem::UMovieSceneTransformOriginInstantiatorSystem

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneTransformOriginSystem.h, строка 46 · prototype

```
UMovieSceneTransformOriginInstantiatorSystem::UMovieSceneTransformOriginInstantiatorSystem(const FObjectInitializer & ObjInit)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478758)

<a id="sym-1480798"></a>

## UMovieSceneTransformOriginInstantiatorSystem::OnRun

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneTransformOriginSystem.h, строка 50 · prototype

```
void UMovieSceneTransformOriginInstantiatorSystem::OnRun(FSystemTaskPrerequisites & InPrerequisites,FSystemSubsequentTasks & Subsequents)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478759)

<a id="sym-1480799"></a>

## UMovieSceneTransformOriginSystem::UMovieSceneTransformOriginSystem

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneTransformOriginSystem.h, строка 61 · prototype

```
UMovieSceneTransformOriginSystem::UMovieSceneTransformOriginSystem(const FObjectInitializer & ObjInit)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478760)

<a id="sym-1480800"></a>

## UMovieSceneTransformOriginSystem::GetTransformOrigin

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneTransformOriginSystem.h, строка 66 · prototype

```
bool UMovieSceneTransformOriginSystem::GetTransformOrigin(UE::MovieScene::FInstanceHandle InstanceHandle,FTransform & OutTransform) const
```

[Разбор связанной реализации](symbols-1479.md#sym-1478762)

<a id="sym-1480801"></a>

## UMovieSceneTransformOriginSystem::GetTransformOriginsByInstanceID

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneTransformOriginSystem.h, строка 68 · function

```
const TSparseArray<FTransform> & UMovieSceneTransformOriginSystem::GetTransformOriginsByInstanceID() const
```

Границы Ctags · строки 68–68

```
68 Возвращает TransformOriginsByInstanceID
```

<a id="sym-1480802"></a>

## UMovieSceneTransformOriginSystem::GetSequenceIDToInstanceHandle

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneTransformOriginSystem.h, строка 71 · function

```
const TMap<FMovieSceneSequenceID,UE::MovieScene::FInstanceHandle> & UMovieSceneTransformOriginSystem::GetSequenceIDToInstanceHandle() const
```

Границы Ctags · строки 71–71

```
71 Возвращает SequenceIDToInstanceHandle
```

<a id="sym-1480803"></a>

## UMovieSceneTransformOriginSystem::OnLink

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneTransformOriginSystem.h, строка 75 · prototype

```
void UMovieSceneTransformOriginSystem::OnLink()
```

[Разбор связанной реализации](symbols-1479.md#sym-1478763)

<a id="sym-1480804"></a>

## UMovieSceneTransformOriginSystem::IsRelevantImpl

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneTransformOriginSystem.h, строка 76 · prototype

```
bool UMovieSceneTransformOriginSystem::IsRelevantImpl(UMovieSceneEntitySystemLinker * InLinker) const
```

[Разбор связанной реализации](symbols-1479.md#sym-1478761)

<a id="sym-1480805"></a>

## UMovieSceneTransformOriginSystem::OnSchedulePersistentTasks

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneTransformOriginSystem.h, строка 77 · prototype

```
void UMovieSceneTransformOriginSystem::OnSchedulePersistentTasks(UE::MovieScene::IEntitySystemScheduler * TaskScheduler)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478764)

<a id="sym-1480806"></a>

## UMovieSceneTransformOriginSystem::OnRun

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneTransformOriginSystem.h, строка 78 · prototype

```
void UMovieSceneTransformOriginSystem::OnRun(FSystemTaskPrerequisites & InPrerequisites,FSystemSubsequentTasks & Subsequents)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478766)

<a id="sym-1480807"></a>

## UMovieSceneFloatVectorPropertySystem::UMovieSceneFloatVectorPropertySystem

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneVectorPropertySystem.h, строка 15 · prototype

```
UMovieSceneFloatVectorPropertySystem::UMovieSceneFloatVectorPropertySystem(const FObjectInitializer & ObjInit)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478767)

<a id="sym-1480808"></a>

## UMovieSceneFloatVectorPropertySystem::OnRun

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneVectorPropertySystem.h, строка 17 · prototype

```
void UMovieSceneFloatVectorPropertySystem::OnRun(FSystemTaskPrerequisites & InPrerequisites,FSystemSubsequentTasks & Subsequents)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478768)

<a id="sym-1480809"></a>

## UMovieSceneDoubleVectorPropertySystem::UMovieSceneDoubleVectorPropertySystem

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneVectorPropertySystem.h, строка 26 · prototype

```
UMovieSceneDoubleVectorPropertySystem::UMovieSceneDoubleVectorPropertySystem(const FObjectInitializer & ObjInit)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478769)

<a id="sym-1480810"></a>

## UMovieSceneDoubleVectorPropertySystem::OnRun

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneVectorPropertySystem.h, строка 28 · prototype

```
void UMovieSceneDoubleVectorPropertySystem::OnRun(FSystemTaskPrerequisites & InPrerequisites,FSystemSubsequentTasks & Subsequents)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478770)

<a id="sym-1480811"></a>

## UMovieSceneVisibilitySystem::UMovieSceneVisibilitySystem

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneVisibilitySystem.h, строка 27 · prototype

```
UMovieSceneVisibilitySystem::UMovieSceneVisibilitySystem(const FObjectInitializer & ObjInit)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478776)

<a id="sym-1480812"></a>

## UMovieSceneVisibilitySystem::OnLink

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneVisibilitySystem.h, строка 31 · prototype

```
void UMovieSceneVisibilitySystem::OnLink()
```

[Разбор связанной реализации](symbols-1479.md#sym-1478777)

<a id="sym-1480813"></a>

## UMovieSceneVisibilitySystem::OnUnlink

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneVisibilitySystem.h, строка 32 · prototype

```
void UMovieSceneVisibilitySystem::OnUnlink()
```

[Разбор связанной реализации](symbols-1479.md#sym-1478778)

<a id="sym-1480814"></a>

## UMovieSceneVisibilitySystem::OnRun

Source/Runtime/MovieSceneTracks/Public/Systems/MovieSceneVisibilitySystem.h, строка 33 · prototype

```
void UMovieSceneVisibilitySystem::OnRun(FSystemTaskPrerequisites & InPrerequisites,FSystemSubsequentTasks & Subsequents)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478779)

<a id="sym-1480815"></a>

## UObjectPathChannelEvaluatorSystem::UObjectPathChannelEvaluatorSystem

Source/Runtime/MovieSceneTracks/Public/Systems/ObjectPathChannelEvaluatorSystem.h, строка 23 · prototype

```
UObjectPathChannelEvaluatorSystem::UObjectPathChannelEvaluatorSystem(const FObjectInitializer & ObjInit)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478781)

<a id="sym-1480816"></a>

## UObjectPathChannelEvaluatorSystem::OnSchedulePersistentTasks

Source/Runtime/MovieSceneTracks/Public/Systems/ObjectPathChannelEvaluatorSystem.h, строка 25 · prototype

```
void UObjectPathChannelEvaluatorSystem::OnSchedulePersistentTasks(UE::MovieScene::IEntitySystemScheduler * TaskScheduler)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478782)

<a id="sym-1480817"></a>

## UObjectPathChannelEvaluatorSystem::OnRun

Source/Runtime/MovieSceneTracks/Public/Systems/ObjectPathChannelEvaluatorSystem.h, строка 26 · prototype

```
void UObjectPathChannelEvaluatorSystem::OnRun(FSystemTaskPrerequisites & InPrerequisites,FSystemSubsequentTasks & Subsequents)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478783)

<a id="sym-1480818"></a>

## UStringChannelEvaluatorSystem::UStringChannelEvaluatorSystem

Source/Runtime/MovieSceneTracks/Public/Systems/StringChannelEvaluatorSystem.h, строка 23 · prototype

```
UStringChannelEvaluatorSystem::UStringChannelEvaluatorSystem(const FObjectInitializer & ObjInit)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478785)

<a id="sym-1480819"></a>

## UStringChannelEvaluatorSystem::OnSchedulePersistentTasks

Source/Runtime/MovieSceneTracks/Public/Systems/StringChannelEvaluatorSystem.h, строка 25 · prototype

```
void UStringChannelEvaluatorSystem::OnSchedulePersistentTasks(UE::MovieScene::IEntitySystemScheduler * TaskScheduler)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478786)

<a id="sym-1480820"></a>

## UStringChannelEvaluatorSystem::OnRun

Source/Runtime/MovieSceneTracks/Public/Systems/StringChannelEvaluatorSystem.h, строка 26 · prototype

```
void UStringChannelEvaluatorSystem::OnRun(FSystemTaskPrerequisites & InPrerequisites,FSystemSubsequentTasks & Subsequents)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478787)

<a id="sym-1480821"></a>

## UTextChannelEvaluatorSystem::UTextChannelEvaluatorSystem

Source/Runtime/MovieSceneTracks/Public/Systems/TextChannelEvaluatorSystem.h, строка 15 · prototype

```
UTextChannelEvaluatorSystem::UTextChannelEvaluatorSystem(const FObjectInitializer & InObjectInitializer)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478789)

<a id="sym-1480822"></a>

## UTextChannelEvaluatorSystem::OnSchedulePersistentTasks

Source/Runtime/MovieSceneTracks/Public/Systems/TextChannelEvaluatorSystem.h, строка 18 · prototype

```
void UTextChannelEvaluatorSystem::OnSchedulePersistentTasks(UE::MovieScene::IEntitySystemScheduler * TaskScheduler)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478790)

Комментарий исходника

```
~ Begin UMovieSceneEntitySystem
```

<a id="sym-1480823"></a>

## UTextChannelEvaluatorSystem::OnRun

Source/Runtime/MovieSceneTracks/Public/Systems/TextChannelEvaluatorSystem.h, строка 19 · prototype

```
void UTextChannelEvaluatorSystem::OnRun(FSystemTaskPrerequisites & InPrerequisites,FSystemSubsequentTasks & Subsequents)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478791)

<a id="sym-1480824"></a>

## UE::MovieScene::FHierarchicalEasingChannelBuffer::IsEmpty

Source/Runtime/MovieSceneTracks/Public/Systems/WeightAndEasingEvaluatorSystem.h, строка 90 · prototype

```
bool UE::MovieScene::FHierarchicalEasingChannelBuffer::IsEmpty() const
```

[Разбор связанной реализации](symbols-1479.md#sym-1478794)

<a id="sym-1480825"></a>

## UE::MovieScene::FHierarchicalEasingChannelBuffer::Reset

Source/Runtime/MovieSceneTracks/Public/Systems/WeightAndEasingEvaluatorSystem.h, строка 92 · prototype

```
void UE::MovieScene::FHierarchicalEasingChannelBuffer::Reset()
```

[Разбор связанной реализации](symbols-1479.md#sym-1478797)

<a id="sym-1480826"></a>

## UE::MovieScene::FHierarchicalEasingChannelBuffer::ResetBlendTargets

Source/Runtime/MovieSceneTracks/Public/Systems/WeightAndEasingEvaluatorSystem.h, строка 93 · prototype

```
void UE::MovieScene::FHierarchicalEasingChannelBuffer::ResetBlendTargets()
```

[Разбор связанной реализации](symbols-1479.md#sym-1478798)

<a id="sym-1480827"></a>

## UE::MovieScene::FHierarchicalEasingChannelBuffer::AddBaseChannel

Source/Runtime/MovieSceneTracks/Public/Systems/WeightAndEasingEvaluatorSystem.h, строка 95 · prototype

```
uint16 UE::MovieScene::FHierarchicalEasingChannelBuffer::AddBaseChannel(const FHierarchicalEasingChannelData & InChannelData)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478795)

<a id="sym-1480828"></a>

## UE::MovieScene::FHierarchicalEasingChannelBuffer::AddBlendTargetChannel

Source/Runtime/MovieSceneTracks/Public/Systems/WeightAndEasingEvaluatorSystem.h, строка 96 · prototype

```
uint16 UE::MovieScene::FHierarchicalEasingChannelBuffer::AddBlendTargetChannel(const FHierarchicalEasingChannelData & InChannelData)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478796)

<a id="sym-1480829"></a>

## UMovieSceneHierarchicalEasingInstantiatorSystem::UMovieSceneHierarchicalEasingInstantiatorSystem

Source/Runtime/MovieSceneTracks/Public/Systems/WeightAndEasingEvaluatorSystem.h, строка 121 · prototype

```
UMovieSceneHierarchicalEasingInstantiatorSystem::UMovieSceneHierarchicalEasingInstantiatorSystem(const FObjectInitializer & ObjInit)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478825)

<a id="sym-1480830"></a>

## UMovieSceneHierarchicalEasingInstantiatorSystem::FinalizeBlendTargets

Source/Runtime/MovieSceneTracks/Public/Systems/WeightAndEasingEvaluatorSystem.h, строка 123 · prototype

```
void UMovieSceneHierarchicalEasingInstantiatorSystem::FinalizeBlendTargets()
```

[Разбор связанной реализации](symbols-1479.md#sym-1478832)

<a id="sym-1480831"></a>

## UMovieSceneHierarchicalEasingInstantiatorSystem::IsRelevantImpl

Source/Runtime/MovieSceneTracks/Public/Systems/WeightAndEasingEvaluatorSystem.h, строка 127 · prototype

```
bool UMovieSceneHierarchicalEasingInstantiatorSystem::IsRelevantImpl(UMovieSceneEntitySystemLinker * InLinker) const
```

[Разбор связанной реализации](symbols-1479.md#sym-1478826)

<a id="sym-1480832"></a>

## UMovieSceneHierarchicalEasingInstantiatorSystem::OnLink

Source/Runtime/MovieSceneTracks/Public/Systems/WeightAndEasingEvaluatorSystem.h, строка 128 · prototype

```
void UMovieSceneHierarchicalEasingInstantiatorSystem::OnLink()
```

[Разбор связанной реализации](symbols-1479.md#sym-1478827)

<a id="sym-1480833"></a>

## UMovieSceneHierarchicalEasingInstantiatorSystem::OnUnlink

Source/Runtime/MovieSceneTracks/Public/Systems/WeightAndEasingEvaluatorSystem.h, строка 129 · prototype

```
void UMovieSceneHierarchicalEasingInstantiatorSystem::OnUnlink()
```

[Разбор связанной реализации](symbols-1479.md#sym-1478828)

<a id="sym-1480834"></a>

## UMovieSceneHierarchicalEasingInstantiatorSystem::OnRun

Source/Runtime/MovieSceneTracks/Public/Systems/WeightAndEasingEvaluatorSystem.h, строка 130 · prototype

```
void UMovieSceneHierarchicalEasingInstantiatorSystem::OnRun(FSystemTaskPrerequisites & InPrerequisites,FSystemSubsequentTasks & Subsequents)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478829)

<a id="sym-1480835"></a>

## UMovieSceneHierarchicalEasingFinalizationSystem::UMovieSceneHierarchicalEasingFinalizationSystem

Source/Runtime/MovieSceneTracks/Public/Systems/WeightAndEasingEvaluatorSystem.h, строка 159 · prototype

```
UMovieSceneHierarchicalEasingFinalizationSystem::UMovieSceneHierarchicalEasingFinalizationSystem(const FObjectInitializer & ObjInit)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478835)

<a id="sym-1480836"></a>

## UWeightAndEasingEvaluatorSystem::UWeightAndEasingEvaluatorSystem

Source/Runtime/MovieSceneTracks/Public/Systems/WeightAndEasingEvaluatorSystem.h, строка 172 · prototype

```
UWeightAndEasingEvaluatorSystem::UWeightAndEasingEvaluatorSystem(const FObjectInitializer & ObjInit)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478836)

<a id="sym-1480837"></a>

## UWeightAndEasingEvaluatorSystem::GetComputationBuffer

Source/Runtime/MovieSceneTracks/Public/Systems/WeightAndEasingEvaluatorSystem.h, строка 177 · prototype

```
UE::MovieScene::FHierarchicalEasingChannelBuffer & UWeightAndEasingEvaluatorSystem::GetComputationBuffer()
```

[Разбор связанной реализации](symbols-1479.md#sym-1478840)

Комментарий исходника

```
Called from the instantiator system once channel IDs have been calculated
```

<a id="sym-1480838"></a>

## UWeightAndEasingEvaluatorSystem::OnSchedulePersistentTasks

Source/Runtime/MovieSceneTracks/Public/Systems/WeightAndEasingEvaluatorSystem.h, строка 181 · prototype

```
void UWeightAndEasingEvaluatorSystem::OnSchedulePersistentTasks(UE::MovieScene::IEntitySystemScheduler * TaskScheduler)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478841)

<a id="sym-1480839"></a>

## UWeightAndEasingEvaluatorSystem::OnRun

Source/Runtime/MovieSceneTracks/Public/Systems/WeightAndEasingEvaluatorSystem.h, строка 182 · prototype

```
void UWeightAndEasingEvaluatorSystem::OnRun(FSystemTaskPrerequisites & InPrerequisites,FSystemSubsequentTasks & Subsequents)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478842)

<a id="sym-1480840"></a>

## UWeightAndEasingEvaluatorSystem::IsRelevantImpl

Source/Runtime/MovieSceneTracks/Public/Systems/WeightAndEasingEvaluatorSystem.h, строка 183 · prototype

```
bool UWeightAndEasingEvaluatorSystem::IsRelevantImpl(UMovieSceneEntitySystemLinker * InLinker) const
```

[Разбор связанной реализации](symbols-1479.md#sym-1478837)

<a id="sym-1480841"></a>

## UWeightAndEasingEvaluatorSystem::OnLink

Source/Runtime/MovieSceneTracks/Public/Systems/WeightAndEasingEvaluatorSystem.h, строка 184 · prototype

```
void UWeightAndEasingEvaluatorSystem::OnLink()
```

[Разбор связанной реализации](symbols-1479.md#sym-1478838)

<a id="sym-1480842"></a>

## UWeightAndEasingEvaluatorSystem::OnUnlink

Source/Runtime/MovieSceneTracks/Public/Systems/WeightAndEasingEvaluatorSystem.h, строка 185 · prototype

```
void UWeightAndEasingEvaluatorSystem::OnUnlink()
```

[Разбор связанной реализации](symbols-1479.md#sym-1478839)

<a id="sym-1480843"></a>

## UMovieSceneFadeTrackTestLibrary::GetManualFadeAmount

Source/Runtime/MovieSceneTracks/Public/Tests/MovieSceneFadeTrackTests.h, строка 20 · prototype

```
float UMovieSceneFadeTrackTestLibrary::GetManualFadeAmount(APlayerCameraManager * PlayerCameraManager)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478856)

<a id="sym-1480844"></a>

## UMovieSceneTestSequence::Initialize

Source/Runtime/MovieSceneTracks/Public/Tests/MovieSceneTestDataBuilders.h, строка 39 · prototype

```
void UMovieSceneTestSequence::Initialize()
```

[Разбор связанной реализации](symbols-1479.md#sym-1478873)

Комментарий исходника

```
Initialize this test sequence
```

<a id="sym-1480845"></a>

## UMovieSceneTestSequence::AddObjectBinding

Source/Runtime/MovieSceneTracks/Public/Tests/MovieSceneTestDataBuilders.h, строка 47 · prototype

```
FGuid UMovieSceneTestSequence::AddObjectBinding(TObjectPtr<UObject> InObject)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478874)

Комментарий исходника

```
Add an object binding to the sequnce

@param InObject The object that will be returned when the binding is resolved
@return The ID of the new object binding
```

<a id="sym-1480846"></a>

## UMovieSceneTestSequence::BindPossessableObject

Source/Runtime/MovieSceneTracks/Public/Tests/MovieSceneTestDataBuilders.h, строка 51 · function

```
void UMovieSceneTestSequence::BindPossessableObject(const FGuid & ObjectId,UObject & PossessedObject,UObject * Context)
```

AST · строки 51–51

```
51 Пустое тело функции.
```

<a id="sym-1480847"></a>

## UMovieSceneTestSequence::CanPossessObject

Source/Runtime/MovieSceneTracks/Public/Tests/MovieSceneTestDataBuilders.h, строка 52 · function

```
bool UMovieSceneTestSequence::CanPossessObject(UObject & Object,UObject * InPlaybackContext) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 52–52

```
52 Возвращает true
```

<a id="sym-1480848"></a>

## UMovieSceneTestSequence::LocateBoundObjects

Source/Runtime/MovieSceneTracks/Public/Tests/MovieSceneTestDataBuilders.h, строка 53 · prototype

```
void UMovieSceneTestSequence::LocateBoundObjects(const FGuid & ObjectId,UObject * Context,TArray<UObject *,TInlineAllocator<1>> & OutObjects) const
```

[Разбор связанной реализации](symbols-1479.md#sym-1478875)

<a id="sym-1480849"></a>

## UMovieSceneTestSequence::GetMovieScene

Source/Runtime/MovieSceneTracks/Public/Tests/MovieSceneTestDataBuilders.h, строка 54 · function

```
UMovieScene * UMovieSceneTestSequence::GetMovieScene() const
```

AST · строки 54–54

```
54 Возвращает MovieScene
```

<a id="sym-1480850"></a>

## UMovieSceneTestSequence::GetParentObject

Source/Runtime/MovieSceneTracks/Public/Tests/MovieSceneTestDataBuilders.h, строка 55 · function

```
UObject * UMovieSceneTestSequence::GetParentObject(UObject * Object) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 55–55

```
55 Возвращает nullptr
```

<a id="sym-1480851"></a>

## UMovieSceneTestSequence::UnbindPossessableObjects

Source/Runtime/MovieSceneTracks/Public/Tests/MovieSceneTestDataBuilders.h, строка 56 · function

```
void UMovieSceneTestSequence::UnbindPossessableObjects(const FGuid & ObjectId)
```

AST · строки 56–56

```
56 Пустое тело функции.
```

<a id="sym-1480852"></a>

## UMovieSceneTestSequence::UnbindObjects

Source/Runtime/MovieSceneTracks/Public/Tests/MovieSceneTestDataBuilders.h, строка 57 · function

```
void UMovieSceneTestSequence::UnbindObjects(const FGuid & ObjectId,const TArray<UObject * > & InObjects,UObject * Context)
```

AST · строки 57–57

```
57 Пустое тело функции.
```

<a id="sym-1480853"></a>

## UMovieSceneTestSequence::UnbindInvalidObjects

Source/Runtime/MovieSceneTracks/Public/Tests/MovieSceneTestDataBuilders.h, строка 58 · function

```
void UMovieSceneTestSequence::UnbindInvalidObjects(const FGuid & ObjectId,UObject * Context)
```

AST · строки 58–58

```
58 Пустое тело функции.
```

<a id="sym-1480854"></a>

## UE::MovieScene::Test::FSequenceBuilder::FSequenceBuilder

Source/Runtime/MovieSceneTracks/Public/Tests/MovieSceneTestDataBuilders.h, строка 82 · function

```
UE::MovieScene::Test::FSequenceBuilder::FSequenceBuilder()
```

AST · строки 82–86

```
84 Записывает в Sequence значение NewObject<UMovieSceneTestSequence>()
85 Вызывает Sequence->Initialize()
```

<a id="sym-1480855"></a>

## UE::MovieScene::Test::FSequenceBuilder::AddObjectBinding

Source/Runtime/MovieSceneTracks/Public/Tests/MovieSceneTestDataBuilders.h, строка 88 · function

```
FSequenceBuilder & UE::MovieScene::Test::FSequenceBuilder::AddObjectBinding(TObjectPtr<UObject> InObject)
```

Границы Ctags · строки 88–92

```
90 Записывает в CurrentBinding значение Sequence->AddObjectBinding(InObject)
91 Возвращает *this
```

<a id="sym-1480856"></a>

## UE::MovieScene::Test::FSequenceBuilder::AddObjectBinding

Source/Runtime/MovieSceneTracks/Public/Tests/MovieSceneTestDataBuilders.h, строка 94 · function

```
FSequenceBuilder & UE::MovieScene::Test::FSequenceBuilder::AddObjectBinding(TObjectPtr<UObject> InObject,FGuid & OutBindingID)
```

Границы Ctags · строки 94–99

```
96 Вызывает AddObjectBinding(InObject)
97 Записывает в OutBindingID значение CurrentBinding
98 Возвращает *this
```

<a id="sym-1480857"></a>

## UE::MovieScene::Test::FSequenceBuilder::AddRootTrack

Source/Runtime/MovieSceneTracks/Public/Tests/MovieSceneTestDataBuilders.h, строка 102 · function

```
FSequenceTrackBuilder<TrackClass> UE::MovieScene::Test::FSequenceBuilder::AddRootTrack()
```

AST · строки 102–107

```
104 Объявляет — UMovieScene* MovieScene = Sequence->GetMovieScene();
105 Объявляет — TrackClass* Track = MovieScene->AddTrack<TrackClass>();
106 Возвращает FSequenceTrackBuilder<TrackClass>(*this, Track)
```

<a id="sym-1480858"></a>

## UE::MovieScene::Test::FSequenceBuilder::AddTrack

Source/Runtime/MovieSceneTracks/Public/Tests/MovieSceneTestDataBuilders.h, строка 110 · function

```
FSequenceTrackBuilder<TrackClass> UE::MovieScene::Test::FSequenceBuilder::AddTrack()
```

AST · строки 110–116

```
112 Вызывает checkf(CurrentBinding.IsValid(), TEXT("Specify an object binding first with AddObjectBinding"))
113 Объявляет — UMovieScene* MovieScene = Sequence->GetMovieScene();
114 Объявляет — TrackClass* Track = MovieScene->AddTrack<TrackClass>(CurrentBinding);
115 Возвращает FSequenceTrackBuilder<TrackClass>(*this, Track)
```

<a id="sym-1480859"></a>

## UE::MovieScene::Test::FSequenceBuilder::AddPropertyTrack

Source/Runtime/MovieSceneTracks/Public/Tests/MovieSceneTestDataBuilders.h, строка 119 · function

```
FSequenceTrackBuilder<TrackClass> UE::MovieScene::Test::FSequenceBuilder::AddPropertyTrack(FName InPropertyName)
```

AST · строки 119–126

```
121 Вызывает checkf(CurrentBinding.IsValid(), TEXT("Specify an object binding first with AddObjectBinding"))
122 Объявляет — UMovieScene* MovieScene = Sequence->GetMovieScene();
123 Объявляет — TrackClass* Track = MovieScene->AddTrack<TrackClass>(CurrentBinding);
124 Вызывает Track->SetPropertyNameAndPath(InPropertyName, InPropertyName.ToString())
125 Возвращает FSequenceTrackBuilder<TrackClass>(*this, Track)
```

<a id="sym-1480860"></a>

## UE::MovieScene::Test::FSequenceTrackBuilder::FSequenceTrackBuilder

Source/Runtime/MovieSceneTracks/Public/Tests/MovieSceneTestDataBuilders.h, строка 138 · function

```
UE::MovieScene::Test::FSequenceTrackBuilder::FSequenceTrackBuilder(FSequenceBuilder & InParent,TrackClass * InTrack)
```

AST · строки 138–140

```
139 Инициализирует — : Parent(InParent), Track(InTrack)
140 Пустое тело функции.
```

<a id="sym-1480861"></a>

## UE::MovieScene::Test::FSequenceTrackBuilder::Assign

Source/Runtime/MovieSceneTracks/Public/Tests/MovieSceneTestDataBuilders.h, строка 142 · function

```
FSequenceTrackBuilder & UE::MovieScene::Test::FSequenceTrackBuilder::Assign(TrackClass * & OutTrack)
```

Границы Ctags · строки 142–146

```
144 Записывает в OutTrack значение Track
145 Возвращает *this
```

<a id="sym-1480862"></a>

## UE::MovieScene::Test::FSequenceTrackBuilder::Do

Source/Runtime/MovieSceneTracks/Public/Tests/MovieSceneTestDataBuilders.h, строка 149 · function

```
FSequenceBuilder & UE::MovieScene::Test::FSequenceTrackBuilder::Do(Func && Callback)
```

Границы Ctags · строки 149–153

```
151 Вызывает Callback(Track)
152 Возвращает *this
```

<a id="sym-1480863"></a>

## UE::MovieScene::Test::FSequenceTrackBuilder::AddSection

Source/Runtime/MovieSceneTracks/Public/Tests/MovieSceneTestDataBuilders.h, строка 155 · function

```
FSequenceSectionBuilder<TrackClass> UE::MovieScene::Test::FSequenceTrackBuilder::AddSection(FFrameNumber InStart,FFrameNumber InEnd,int32 InRowIndex=INDEX_NONE)
```

AST · строки 155–165

```
157 Объявляет — UMovieSceneSection* NewSection = Track->CreateNewSection();
158 Вызывает NewSection->SetRange(TRange<FFrameNumber>(InStart, InEnd))
159 Если (InRowIndex != INDEX_NONE)
161   Вызывает NewSection->SetRowIndex(InRowIndex)
163 Вызывает Track->AddSection(*NewSection)
164 Возвращает FSequenceSectionBuilder<TrackClass>(*this, NewSection)
```

<a id="sym-1480864"></a>

## UE::MovieScene::Test::FSequenceTrackBuilder::Pop

Source/Runtime/MovieSceneTracks/Public/Tests/MovieSceneTestDataBuilders.h, строка 167 · function

```
FSequenceBuilder & UE::MovieScene::Test::FSequenceTrackBuilder::Pop()
```

Границы Ctags · строки 167–167

```
167 Возвращает Parent
```

<a id="sym-1480865"></a>

## UE::MovieScene::Test::FSequenceSectionBuilder::FSequenceSectionBuilder

Source/Runtime/MovieSceneTracks/Public/Tests/MovieSceneTestDataBuilders.h, строка 179 · function

```
UE::MovieScene::Test::FSequenceSectionBuilder::FSequenceSectionBuilder(FSequenceTrackBuilder<ParentTrackClass> & InParent,UMovieSceneSection * InSection)
```

AST · строки 179–181

```
180 Инициализирует — : Parent(InParent), Section(InSection)
181 Пустое тело функции.
```

<a id="sym-1480866"></a>

## UE::MovieScene::Test::FSequenceSectionBuilder::Assign

Source/Runtime/MovieSceneTracks/Public/Tests/MovieSceneTestDataBuilders.h, строка 183 · function

```
FSequenceSectionBuilder & UE::MovieScene::Test::FSequenceSectionBuilder::Assign(UMovieSceneSection * & OutSection)
```

Границы Ctags · строки 183–187

```
185 Записывает в OutSection значение Section
186 Возвращает *this
```

<a id="sym-1480867"></a>

## UE::MovieScene::Test::FSequenceSectionBuilder::Assign

Source/Runtime/MovieSceneTracks/Public/Tests/MovieSceneTestDataBuilders.h, строка 190 · function

```
FSequenceSectionBuilder & UE::MovieScene::Test::FSequenceSectionBuilder::Assign(SectionClass * & OutSection)
```

Границы Ctags · строки 190–194

```
192 Записывает в OutSection значение Cast<SectionClass>(Section)
193 Возвращает *this
```

<a id="sym-1480868"></a>

## UE::MovieScene::Test::FSequenceSectionBuilder::SetBlendType

Source/Runtime/MovieSceneTracks/Public/Tests/MovieSceneTestDataBuilders.h, строка 196 · function

```
FSequenceSectionBuilder & UE::MovieScene::Test::FSequenceSectionBuilder::SetBlendType(EMovieSceneBlendType InBlendType)
```

Границы Ctags · строки 196–200

```
198 Вызывает Section->SetBlendType(InBlendType)
199 Возвращает *this
```

<a id="sym-1480869"></a>

## UE::MovieScene::Test::FSequenceSectionBuilder::SetEaseIn

Source/Runtime/MovieSceneTracks/Public/Tests/MovieSceneTestDataBuilders.h, строка 202 · function

```
FSequenceSectionBuilder & UE::MovieScene::Test::FSequenceSectionBuilder::SetEaseIn(int32 InDurationTicks,EMovieSceneBuiltInEasing InEasingType=EMovieSceneBuiltInEasing::Linear)
```

Границы Ctags · строки 202–212

```
204 Объявляет — FMovieSceneEasingSettings& Easing = Section->Easing;
205 Записывает в Easing.bManualEaseIn значение true
206 Записывает в Easing.ManualEaseInDuration значение InDurationTicks
207 Если (UMovieSceneBuiltInEasingFunction* Function = Cast<UMovieSceneBuiltInEasingFunction>(Easing.EaseIn.GetObject()))
209   Записывает в Function->Type значение InEasingType
211 Возвращает *this
```

<a id="sym-1480870"></a>

## UE::MovieScene::Test::FSequenceSectionBuilder::SetEaseOut

Source/Runtime/MovieSceneTracks/Public/Tests/MovieSceneTestDataBuilders.h, строка 214 · function

```
FSequenceSectionBuilder & UE::MovieScene::Test::FSequenceSectionBuilder::SetEaseOut(int32 InDurationTicks,EMovieSceneBuiltInEasing InEasingType=EMovieSceneBuiltInEasing::Linear)
```

Границы Ctags · строки 214–224

```
216 Объявляет — FMovieSceneEasingSettings& Easing = Section->Easing;
217 Записывает в Easing.bManualEaseOut значение true
218 Записывает в Easing.ManualEaseOutDuration значение InDurationTicks
219 Если (UMovieSceneBuiltInEasingFunction* Function = Cast<UMovieSceneBuiltInEasingFunction>(Easing.EaseOut.GetObject()))
221   Записывает в Function->Type значение InEasingType
223 Возвращает *this
```

<a id="sym-1480871"></a>

## UE::MovieScene::Test::FSequenceSectionBuilder::AddKey

Source/Runtime/MovieSceneTracks/Public/Tests/MovieSceneTestDataBuilders.h, строка 227 · function

```
FSequenceSectionBuilder & UE::MovieScene::Test::FSequenceSectionBuilder::AddKey(int32 InChannelIndex,FFrameNumber InTime,ValueType InValue,EMovieSceneKeyInterpolation Interpolation=EMovieSceneKeyInterpolation::Auto)
```

Границы Ctags · строки 227–236

```
233 Объявляет — FMovieSceneChannelProxy& ChannelProxy = Section->GetChannelProxy();
234 Объявляет — ChannelType* Channel = ChannelProxy.GetChannel<ChannelType>(InChannelIndex);
235 Возвращает AddKeys(Channel, TArray<FFrameNumber>({ InTime }), TArray<ValueType>({ InValue }), Interpolation)
```

<a id="sym-1480872"></a>

## UE::MovieScene::Test::FSequenceSectionBuilder::AddKeys

Source/Runtime/MovieSceneTracks/Public/Tests/MovieSceneTestDataBuilders.h, строка 239 · function

```
FSequenceSectionBuilder & UE::MovieScene::Test::FSequenceSectionBuilder::AddKeys(int32 InChannelIndex,const TArray<FFrameNumber> & InTimes,const TArray<ValueType> & InValues,EMovieSceneKeyInterpolation Interpolation=EMovieSceneKeyInterpolation::Auto)
```

Границы Ctags · строки 239–248

```
245 Объявляет — FMovieSceneChannelProxy& ChannelProxy = Section->GetChannelProxy();
246 Объявляет — ChannelType* Channel = ChannelProxy.GetChannel<ChannelType>(InChannelIndex);
247 Возвращает AddKeys(Channel, InTimes, InValues, Interpolation)
```

<a id="sym-1480873"></a>

## UE::MovieScene::Test::FSequenceSectionBuilder::AddKeys

Source/Runtime/MovieSceneTracks/Public/Tests/MovieSceneTestDataBuilders.h, строка 252 · function

```
FSequenceSectionBuilder & UE::MovieScene::Test::FSequenceSectionBuilder::AddKeys(FName InChannelName,const TArray<FFrameNumber> & InTimes,const TArray<ValueType> & InValues,EMovieSceneKeyInterpolation Interpolation=EMovieSceneKeyInterpolation::Auto)
```

Границы Ctags · строки 252–261

```
258 Объявляет — FMovieSceneChannelProxy& ChannelProxy = Section->GetChannelProxy();
259 Объявляет — TMovieSceneChannelHandle<ChannelType> ChannelHandle = ChannelProxy.GetChannelByName<ChannelType>(InChannelName);
260 Возвращает AddKeys(ChannelHandle.Get(), InTimes, InValues, Interpolation)
```

<a id="sym-1480874"></a>

## UE::MovieScene::Test::FSequenceSectionBuilder::AddKeys

Source/Runtime/MovieSceneTracks/Public/Tests/MovieSceneTestDataBuilders.h, строка 265 · function

```
FSequenceSectionBuilder & UE::MovieScene::Test::FSequenceSectionBuilder::AddKeys(ChannelType * InChannel,const TArray<FFrameNumber> & InTimes,const TArray<ValueType> & InValues,EMovieSceneKeyInterpolation Interpolation=EMovieSceneKeyInterpolation::Auto)
```

Границы Ctags · строки 265–278

```
271 Вызывает ensure(InTimes.Num() == InValues.Num())
272 Объявляет — int32 Num = FMath::Min(InTimes.Num(), InValues.Num());
273 Цикл — for (int32 Index = 0; Index < Num; ++Index)
275   Вызывает AddKeyToChannel(InChannel, InTimes[Index], InValues[Index], Interpolation)
277 Возвращает *this
```

<a id="sym-1480875"></a>

## UE::MovieScene::Test::FSequenceSectionBuilder::Do

Source/Runtime/MovieSceneTracks/Public/Tests/MovieSceneTestDataBuilders.h, строка 281 · function

```
FSequenceSectionBuilder & UE::MovieScene::Test::FSequenceSectionBuilder::Do(Func && Callback)
```

Границы Ctags · строки 281–285

```
283 Вызывает Callback(Section)
284 Возвращает *this
```

<a id="sym-1480876"></a>

## UE::MovieScene::Test::FSequenceSectionBuilder::Do

Source/Runtime/MovieSceneTracks/Public/Tests/MovieSceneTestDataBuilders.h, строка 288 · function

```
FSequenceSectionBuilder & UE::MovieScene::Test::FSequenceSectionBuilder::Do(Func && Callback)
```

Границы Ctags · строки 288–292

```
290 Вызывает Callback(Cast<SectionClass>(Section))
291 Возвращает *this
```

<a id="sym-1480877"></a>

## UE::MovieScene::Test::FSequenceSectionBuilder::Pop

Source/Runtime/MovieSceneTracks/Public/Tests/MovieSceneTestDataBuilders.h, строка 294 · function

```
FSequenceTrackBuilder<ParentTrackClass> & UE::MovieScene::Test::FSequenceSectionBuilder::Pop()
```

Границы Ctags · строки 294–294

```
294 Возвращает Parent
```

<a id="sym-1480878"></a>

## UE::MovieScene::FCameraCutPlaybackCapabilityCompatibilityWrapper::FCameraCutPlaybackCapabilityCompatibilityWrapper

Source/Runtime/MovieSceneTracks/Public/TrackInstances/MovieSceneCameraCutTrackInstance.h, строка 28 · prototype

```
UE::MovieScene::FCameraCutPlaybackCapabilityCompatibilityWrapper::FCameraCutPlaybackCapabilityCompatibilityWrapper(const FSequenceInstance & SequenceInstance)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478941)

<a id="sym-1480879"></a>

## UE::MovieScene::FCameraCutPlaybackCapabilityCompatibilityWrapper::ShouldUpdateCameraCut

Source/Runtime/MovieSceneTracks/Public/TrackInstances/MovieSceneCameraCutTrackInstance.h, строка 30 · prototype

```
bool UE::MovieScene::FCameraCutPlaybackCapabilityCompatibilityWrapper::ShouldUpdateCameraCut()
```

[Разбор связанной реализации](symbols-1479.md#sym-1478942)

<a id="sym-1480880"></a>

## UE::MovieScene::FCameraCutPlaybackCapabilityCompatibilityWrapper::OnCameraCutUpdated

Source/Runtime/MovieSceneTracks/Public/TrackInstances/MovieSceneCameraCutTrackInstance.h, строка 31 · prototype

```
void UE::MovieScene::FCameraCutPlaybackCapabilityCompatibilityWrapper::OnCameraCutUpdated(const FOnCameraCutUpdatedParams & Params)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478944)

<a id="sym-1480881"></a>

## UE::MovieScene::FCameraCutPlaybackCapabilityCompatibilityWrapper::ShouldRestoreEditorViewports

Source/Runtime/MovieSceneTracks/Public/TrackInstances/MovieSceneCameraCutTrackInstance.h, строка 33 · prototype

```
bool UE::MovieScene::FCameraCutPlaybackCapabilityCompatibilityWrapper::ShouldRestoreEditorViewports()
```

[Разбор связанной реализации](symbols-1479.md#sym-1478943)

<a id="sym-1480882"></a>

## UMovieSceneCameraCutTrackInstance::ToggleCameraCutLock

Source/Runtime/MovieSceneTracks/Public/TrackInstances/MovieSceneCameraCutTrackInstance.h, строка 56 · prototype

```
UE_API void UMovieSceneCameraCutTrackInstance::ToggleCameraCutLock(UMovieSceneEntitySystemLinker * Linker,bool bEnableCameraCuts,bool bRestoreViewports)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478957)

Комментарий исходника

```
Toggle camera cut lock on cinematic editor viewports while also correctly managing
remember/restoring/discarding pre-animated viewport positions based on sequencer
settings.
```

<a id="sym-1480883"></a>

## UMovieSceneCameraCutTrackInstance::OnInitialize

Source/Runtime/MovieSceneTracks/Public/TrackInstances/MovieSceneCameraCutTrackInstance.h, строка 60 · prototype

```
UE_API void UMovieSceneCameraCutTrackInstance::OnInitialize()
```

[Разбор связанной реализации](symbols-1479.md#sym-1478960)

<a id="sym-1480884"></a>

## UMovieSceneCameraCutTrackInstance::OnAnimate

Source/Runtime/MovieSceneTracks/Public/TrackInstances/MovieSceneCameraCutTrackInstance.h, строка 61 · prototype

```
UE_API void UMovieSceneCameraCutTrackInstance::OnAnimate()
```

[Разбор связанной реализации](symbols-1479.md#sym-1478961)

<a id="sym-1480885"></a>

## UMovieSceneCameraCutTrackInstance::OnEndUpdateInputs

Source/Runtime/MovieSceneTracks/Public/TrackInstances/MovieSceneCameraCutTrackInstance.h, строка 62 · prototype

```
UE_API void UMovieSceneCameraCutTrackInstance::OnEndUpdateInputs()
```

[Разбор связанной реализации](symbols-1479.md#sym-1478962)

<a id="sym-1480886"></a>

## UMovieSceneCameraCutTrackInstance::OnDestroyed

Source/Runtime/MovieSceneTracks/Public/TrackInstances/MovieSceneCameraCutTrackInstance.h, строка 63 · prototype

```
UE_API void UMovieSceneCameraCutTrackInstance::OnDestroyed()
```

[Разбор связанной реализации](symbols-1479.md#sym-1478964)

<a id="sym-1480887"></a>

## IMovieSceneSectionsToKey::IMovieSceneSectionsToKey

Source/Runtime/MovieSceneTracks/Public/Tracks/IMovieSceneSectionsToKey.h, строка 32 · prototype

```
IMovieSceneSectionsToKey::IMovieSceneSectionsToKey()
```

[Разбор связанной реализации](symbols-1479.md#sym-1478982)

<a id="sym-1480888"></a>

## IMovieSceneSectionsToKey::GetSectionsToKey

Source/Runtime/MovieSceneTracks/Public/Tracks/IMovieSceneSectionsToKey.h, строка 35 · prototype

```
TArray<TWeakObjectPtr<UMovieSceneSection>> IMovieSceneSectionsToKey::GetSectionsToKey() const
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1480889"></a>

## IMovieSceneTransformOrigin::GetTransformOrigin

Source/Runtime/MovieSceneTracks/Public/Tracks/IMovieSceneTransformOrigin.h, строка 25 · function

```
FTransform IMovieSceneTransformOrigin::GetTransformOrigin() const
```

Возвращает результат NativeGetTransformOrigin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–28

```
27 Возвращает NativeGetTransformOrigin()
```

<a id="sym-1480890"></a>

## IMovieSceneTransformOrigin::BP_GetTransformOrigin

Source/Runtime/MovieSceneTracks/Public/Tracks/IMovieSceneTransformOrigin.h, строка 34 · prototype

```
FTransform IMovieSceneTransformOrigin::BP_GetTransformOrigin() const
```

Явное объявление · строки 34–34

```
34 Объявляет событие IMovieSceneTransformOrigin::BP_GetTransformOrigin для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1480891"></a>

## IMovieSceneTransformOrigin::NativeGetTransformOrigin

Source/Runtime/MovieSceneTracks/Public/Tracks/IMovieSceneTransformOrigin.h, строка 35 · function

```
FTransform IMovieSceneTransformOrigin::NativeGetTransformOrigin() const
```

Возвращает результат BP_GetTransformOrigin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–35

```
35 Возвращает BP_GetTransformOrigin()
```

<a id="sym-1480892"></a>

## UMovieScene3DAttachTrack::AddConstraint

Source/Runtime/MovieSceneTracks/Public/Tracks/MovieScene3DAttachTrack.h, строка 34 · prototype

```
UMovieSceneSection * UMovieScene3DAttachTrack::AddConstraint(FFrameNumber Time,int32 Duration,const FName SocketName,const FName ComponentName,const FMovieSceneObjectBindingID & ConstraintBindingID)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478984)

<a id="sym-1480893"></a>

## UMovieScene3DAttachTrack::SupportsType

Source/Runtime/MovieSceneTracks/Public/Tracks/MovieScene3DAttachTrack.h, строка 35 · prototype

```
bool UMovieScene3DAttachTrack::SupportsType(TSubclassOf<UMovieSceneSection> SectionClass) const
```

[Разбор связанной реализации](symbols-1479.md#sym-1478985)

<a id="sym-1480894"></a>

## UMovieScene3DAttachTrack::CreateNewSection

Source/Runtime/MovieSceneTracks/Public/Tracks/MovieScene3DAttachTrack.h, строка 36 · prototype

```
class:UMovieSceneSection * UMovieScene3DAttachTrack::CreateNewSection()
```

[Разбор связанной реализации](symbols-1479.md#sym-1478986)

<a id="sym-1480895"></a>

## UMovieScene3DAttachTrack::GetDisplayName

Source/Runtime/MovieSceneTracks/Public/Tracks/MovieScene3DAttachTrack.h, строка 41 · prototype

```
FText UMovieScene3DAttachTrack::GetDisplayName() const
```

[Разбор связанной реализации](symbols-1479.md#sym-1478987)

<a id="sym-1480896"></a>

## UMovieScene3DConstraintTrack::AddConstraint

Source/Runtime/MovieSceneTracks/Public/Tracks/MovieScene3DConstraintTrack.h, строка 44 · function

```
UMovieSceneSection * UMovieScene3DConstraintTrack::AddConstraint(FFrameNumber Time,int32 Duration,const FName SocketName,const FName ComponentName,const FMovieSceneObjectBindingID & ConstraintBindingID)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 44–44

```
44 Возвращает nullptr
```

<a id="sym-1480897"></a>

## UMovieScene3DConstraintTrack::SupportsType

Source/Runtime/MovieSceneTracks/Public/Tracks/MovieScene3DConstraintTrack.h, строка 50 · prototype

```
bool UMovieScene3DConstraintTrack::SupportsType(TSubclassOf<UMovieSceneSection> SectionClass) const
```

[Разбор связанной реализации](symbols-1479.md#sym-1478989)

<a id="sym-1480898"></a>

## UMovieScene3DConstraintTrack::CreateNewSection

Source/Runtime/MovieSceneTracks/Public/Tracks/MovieScene3DConstraintTrack.h, строка 51 · prototype

```
class:UMovieSceneSection * UMovieScene3DConstraintTrack::CreateNewSection()
```

[Разбор связанной реализации](symbols-1479.md#sym-1478990)

<a id="sym-1480899"></a>

## UMovieScene3DConstraintTrack::RemoveAllAnimationData

Source/Runtime/MovieSceneTracks/Public/Tracks/MovieScene3DConstraintTrack.h, строка 52 · prototype

```
void UMovieScene3DConstraintTrack::RemoveAllAnimationData()
```

[Разбор связанной реализации](symbols-1479.md#sym-1478992)

<a id="sym-1480900"></a>

## UMovieScene3DConstraintTrack::HasSection

Source/Runtime/MovieSceneTracks/Public/Tracks/MovieScene3DConstraintTrack.h, строка 53 · prototype

```
bool UMovieScene3DConstraintTrack::HasSection(const UMovieSceneSection & Section) const
```

[Разбор связанной реализации](symbols-1479.md#sym-1478993)

<a id="sym-1480901"></a>

## UMovieScene3DConstraintTrack::AddSection

Source/Runtime/MovieSceneTracks/Public/Tracks/MovieScene3DConstraintTrack.h, строка 54 · prototype

```
void UMovieScene3DConstraintTrack::AddSection(UMovieSceneSection & Section)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478994)

<a id="sym-1480902"></a>

## UMovieScene3DConstraintTrack::RemoveSection

Source/Runtime/MovieSceneTracks/Public/Tracks/MovieScene3DConstraintTrack.h, строка 55 · prototype

```
void UMovieScene3DConstraintTrack::RemoveSection(UMovieSceneSection & Section)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478995)

<a id="sym-1480903"></a>

## UMovieScene3DConstraintTrack::RemoveSectionAt

Source/Runtime/MovieSceneTracks/Public/Tracks/MovieScene3DConstraintTrack.h, строка 56 · prototype

```
void UMovieScene3DConstraintTrack::RemoveSectionAt(int32 SectionIndex)
```

[Разбор связанной реализации](symbols-1479.md#sym-1478996)

<a id="sym-1480904"></a>

## UMovieScene3DConstraintTrack::IsEmpty

Source/Runtime/MovieSceneTracks/Public/Tracks/MovieScene3DConstraintTrack.h, строка 57 · prototype

```
bool UMovieScene3DConstraintTrack::IsEmpty() const
```

[Разбор связанной реализации](symbols-1479.md#sym-1478997)

<a id="sym-1480905"></a>

## UMovieScene3DConstraintTrack::GetAllSections

Source/Runtime/MovieSceneTracks/Public/Tracks/MovieScene3DConstraintTrack.h, строка 58 · prototype

```
const TArray<UMovieSceneSection * > & UMovieScene3DConstraintTrack::GetAllSections() const
```

[Разбор связанной реализации](symbols-1479.md#sym-1478991)

<a id="sym-1480906"></a>

## UMovieScene3DConstraintTrack::GetDisplayName

Source/Runtime/MovieSceneTracks/Public/Tracks/MovieScene3DConstraintTrack.h, строка 61 · prototype

```
FText UMovieScene3DConstraintTrack::GetDisplayName() const
```

[Разбор связанной реализации](symbols-1479.md#sym-1478998)

<a id="sym-1480907"></a>

## UMovieScene3DPathTrack::AddConstraint

Source/Runtime/MovieSceneTracks/Public/Tracks/MovieScene3DPathTrack.h, строка 37 · prototype

```
UMovieSceneSection * UMovieScene3DPathTrack::AddConstraint(FFrameNumber Time,int32 Duration,const FName SocketName,const FName ComponentName,const FMovieSceneObjectBindingID & ConstraintBindingID)
```

[Разбор связанной реализации](symbols-1480.md#sym-1479003)

<a id="sym-1480908"></a>

## UMovieScene3DPathTrack::SupportsType

Source/Runtime/MovieSceneTracks/Public/Tracks/MovieScene3DPathTrack.h, строка 43 · prototype

```
bool UMovieScene3DPathTrack::SupportsType(TSubclassOf<UMovieSceneSection> SectionClass) const
```

[Разбор связанной реализации](symbols-1479.md#sym-1479000)

<a id="sym-1480909"></a>

## UMovieScene3DPathTrack::CreateNewSection

Source/Runtime/MovieSceneTracks/Public/Tracks/MovieScene3DPathTrack.h, строка 44 · prototype

```
class:UMovieSceneSection * UMovieScene3DPathTrack::CreateNewSection()
```

[Разбор связанной реализации](symbols-1480.md#sym-1479001)

<a id="sym-1480910"></a>

## UMovieScene3DPathTrack::CreateTemplateForSection

Source/Runtime/MovieSceneTracks/Public/Tracks/MovieScene3DPathTrack.h, строка 45 · prototype

```
FMovieSceneEvalTemplatePtr UMovieScene3DPathTrack::CreateTemplateForSection(const UMovieSceneSection & InSection) const
```

[Разбор связанной реализации](symbols-1480.md#sym-1479002)

<a id="sym-1480911"></a>

## UMovieScene3DPathTrack::GetDisplayName

Source/Runtime/MovieSceneTracks/Public/Tracks/MovieScene3DPathTrack.h, строка 48 · prototype

```
FText UMovieScene3DPathTrack::GetDisplayName() const
```

[Разбор связанной реализации](symbols-1480.md#sym-1479004)

<a id="sym-1480912"></a>

## FTrajectoryKey::FData::FData

Source/Runtime/MovieSceneTracks/Public/Tracks/MovieScene3DTransformTrack.h, строка 20 · function

```
FTrajectoryKey::FData::FData(UMovieScene3DTransformSection * InSection,TOptional<FKeyHandle> InKeyHandle,ERichCurveInterpMode InInterpMode,FName InChannelName)
```

AST · строки 20–22

```
21 Инициализирует — : Section(InSection), KeyHandle(InKeyHandle), ChannelName(InChannelName), InterpMode(InInterpMode)
22 Пустое тело функции.
```

<a id="sym-1480913"></a>

## FTrajectoryKey::FTrajectoryKey

Source/Runtime/MovieSceneTracks/Public/Tracks/MovieScene3DTransformTrack.h, строка 30 · function

```
FTrajectoryKey::FTrajectoryKey(FFrameNumber InTime)
```

AST · строки 30–30

```
30 Инициализирует — : Time(InTime)
30 Пустое тело функции.
```

<a id="sym-1480914"></a>

## FTrajectoryKey::Is

Source/Runtime/MovieSceneTracks/Public/Tracks/MovieScene3DTransformTrack.h, строка 32 · function

```
bool FTrajectoryKey::Is(ERichCurveInterpMode InInterpMode) const
```

AST · строки 32–46

```
34 Если (KeyData.Num())
36   Перебор — for (const FData& Value : KeyData)
38     Если (Value.InterpMode != InInterpMode)
40       Возвращает false
43   Возвращает true
45 Возвращает false
```

<a id="sym-1480915"></a>

## UMovieScene3DTransformTrack::SupportsType

Source/Runtime/MovieSceneTracks/Public/Tracks/MovieScene3DTransformTrack.h, строка 67 · prototype

```
bool UMovieScene3DTransformTrack::SupportsType(TSubclassOf<UMovieSceneSection> SectionClass) const
```

[Разбор связанной реализации](symbols-1480.md#sym-1479006)

<a id="sym-1480916"></a>

## UMovieScene3DTransformTrack::CreateNewSection

Source/Runtime/MovieSceneTracks/Public/Tracks/MovieScene3DTransformTrack.h, строка 68 · prototype

```
UMovieSceneSection * UMovieScene3DTransformTrack::CreateNewSection()
```

[Разбор связанной реализации](symbols-1480.md#sym-1479007)

<a id="sym-1480917"></a>

## UMovieScene3DTransformTrack::CanRename

Source/Runtime/MovieSceneTracks/Public/Tracks/MovieScene3DTransformTrack.h, строка 71 · function

```
bool UMovieScene3DTransformTrack::CanRename() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 71–71

```
71 Возвращает true
```

<a id="sym-1480918"></a>

## UMovieScene3DTransformTrack::GetDisplayName

Source/Runtime/MovieSceneTracks/Public/Tracks/MovieScene3DTransformTrack.h, строка 72 · prototype

```
FText UMovieScene3DTransformTrack::GetDisplayName() const
```

[Разбор связанной реализации](symbols-1480.md#sym-1479008)

<a id="sym-1480919"></a>

## UMovieScene3DTransformTrack::GetBlenderSystem

Source/Runtime/MovieSceneTracks/Public/Tracks/MovieScene3DTransformTrack.h, строка 76 · prototype

```
TSubclassOf<UMovieSceneBlenderSystem> UMovieScene3DTransformTrack::GetBlenderSystem() const
```

[Разбор связанной реализации](symbols-1480.md#sym-1479009)

Комментарий исходника

```
IMovieSceneBlenderSystemSupport
```

<a id="sym-1480920"></a>

## UMovieScene3DTransformTrack::SetBlenderSystem

Source/Runtime/MovieSceneTracks/Public/Tracks/MovieScene3DTransformTrack.h, строка 77 · prototype

```
void UMovieScene3DTransformTrack::SetBlenderSystem(TSubclassOf<UMovieSceneBlenderSystem> BlenderSystemClass)
```

[Разбор связанной реализации](symbols-1480.md#sym-1479010)

<a id="sym-1480921"></a>

## UMovieScene3DTransformTrack::GetSupportedBlenderSystems

Source/Runtime/MovieSceneTracks/Public/Tracks/MovieScene3DTransformTrack.h, строка 78 · prototype

```
void UMovieScene3DTransformTrack::GetSupportedBlenderSystems(TArray<TSubclassOf<UMovieSceneBlenderSystem>> & OutSystemClasses) const
```

[Разбор связанной реализации](symbols-1480.md#sym-1479011)

<a id="sym-1480922"></a>

## UMovieScene3DTransformTrack::GetTrajectoryData

Source/Runtime/MovieSceneTracks/Public/Tracks/MovieScene3DTransformTrack.h, строка 82 · prototype

```
TArray<FTrajectoryKey> UMovieScene3DTransformTrack::GetTrajectoryData(FFrameNumber Time,int32 MaxNumDataPoints,TRange<FFrameNumber>) const
```

[Разбор связанной реализации](symbols-1480.md#sym-1479013)

<a id="sym-1480923"></a>

## UMovieScene3DTransformTrack::GetLabelColor

Source/Runtime/MovieSceneTracks/Public/Tracks/MovieScene3DTransformTrack.h, строка 83 · prototype

```
FSlateColor UMovieScene3DTransformTrack::GetLabelColor(const FMovieSceneLabelParams & LabelParams) const
```

[Разбор связанной реализации](symbols-1480.md#sym-1479027)

<a id="sym-1480924"></a>

## UMovieSceneActorReferenceTrack::SupportsType

Source/Runtime/MovieSceneTracks/Public/Tracks/MovieSceneActorReferenceTrack.h, строка 20 · prototype

```
bool UMovieSceneActorReferenceTrack::SupportsType(TSubclassOf<UMovieSceneSection> SectionClass) const
```

[Разбор связанной реализации](symbols-1480.md#sym-1479029)

Комментарий исходника

```
UMovieSceneTrack interface
```

<a id="sym-1480925"></a>

## UMovieSceneActorReferenceTrack::CreateNewSection

Source/Runtime/MovieSceneTracks/Public/Tracks/MovieSceneActorReferenceTrack.h, строка 21 · prototype

```
UMovieSceneSection * UMovieSceneActorReferenceTrack::CreateNewSection()
```

[Разбор связанной реализации](symbols-1480.md#sym-1479030)

<a id="sym-1480926"></a>

## UMovieSceneAudioTrack::AddNewSoundOnRow

Source/Runtime/MovieSceneTracks/Public/Tracks/MovieSceneAudioTrack.h, строка 30 · prototype

```
UMovieSceneSection * UMovieSceneAudioTrack::AddNewSoundOnRow(USoundBase * Sound,FFrameNumber Time,int32 RowIndex)
```

[Разбор связанной реализации](symbols-1480.md#sym-1479042)

Комментарий исходника

```
Adds a new sound cue to the audio
```

<a id="sym-1480927"></a>

## UMovieSceneAudioTrack::AddNewSound

Source/Runtime/MovieSceneTracks/Public/Tracks/MovieSceneAudioTrack.h, строка 33 · function

```
UMovieSceneSection * UMovieSceneAudioTrack::AddNewSound(USoundBase * Sound,FFrameNumber Time)
```

Возвращает результат AddNewSoundOnRow с аргументами Sound, Time, INDEX_NONE. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–33

```
33 Возвращает AddNewSoundOnRow(Sound, Time, INDEX_NONE)
```

<a id="sym-1480928"></a>

## UMovieSceneAudioTrack::GetAudioSections

Source/Runtime/MovieSceneTracks/Public/Tracks/MovieSceneAudioTrack.h, строка 36 · function

```
const TArray<UMovieSceneSection * > & UMovieSceneAudioTrack::GetAudioSections() const
```

Границы Ctags · строки 36–39

```
38 Возвращает AudioSections
```

<a id="sym-1480929"></a>

## UMovieSceneAudioTrack::SupportsType

Source/Runtime/MovieSceneTracks/Public/Tracks/MovieSceneAudioTrack.h, строка 45 · prototype

```
bool UMovieSceneAudioTrack::SupportsType(TSubclassOf<UMovieSceneSection> SectionClass) const
```

[Разбор связанной реализации](symbols-1480.md#sym-1479034)

<a id="sym-1480930"></a>

## UMovieSceneAudioTrack::RemoveAllAnimationData

Source/Runtime/MovieSceneTracks/Public/Tracks/MovieSceneAudioTrack.h, строка 46 · prototype

```
void UMovieSceneAudioTrack::RemoveAllAnimationData()
```

[Разбор связанной реализации](symbols-1480.md#sym-1479035)

<a id="sym-1480931"></a>

## UMovieSceneAudioTrack::HasSection

Source/Runtime/MovieSceneTracks/Public/Tracks/MovieSceneAudioTrack.h, строка 47 · prototype

```
bool UMovieSceneAudioTrack::HasSection(const UMovieSceneSection & Section) const
```

[Разбор связанной реализации](symbols-1480.md#sym-1479036)

<a id="sym-1480932"></a>

## UMovieSceneAudioTrack::AddSection

Source/Runtime/MovieSceneTracks/Public/Tracks/MovieSceneAudioTrack.h, строка 48 · prototype

```
void UMovieSceneAudioTrack::AddSection(UMovieSceneSection & Section)
```

[Разбор связанной реализации](symbols-1480.md#sym-1479037)

<a id="sym-1480933"></a>

## UMovieSceneAudioTrack::RemoveSection

Source/Runtime/MovieSceneTracks/Public/Tracks/MovieSceneAudioTrack.h, строка 49 · prototype

```
void UMovieSceneAudioTrack::RemoveSection(UMovieSceneSection & Section)
```

[Разбор связанной реализации](symbols-1480.md#sym-1479038)

<a id="sym-1480934"></a>

## UMovieSceneAudioTrack::RemoveSectionAt

Source/Runtime/MovieSceneTracks/Public/Tracks/MovieSceneAudioTrack.h, строка 50 · prototype

```
void UMovieSceneAudioTrack::RemoveSectionAt(int32 SectionIndex)
```

[Разбор связанной реализации](symbols-1480.md#sym-1479039)

<a id="sym-1480935"></a>

## UMovieSceneAudioTrack::IsEmpty

Source/Runtime/MovieSceneTracks/Public/Tracks/MovieSceneAudioTrack.h, строка 51 · prototype

```
bool UMovieSceneAudioTrack::IsEmpty() const
```

[Разбор связанной реализации](symbols-1480.md#sym-1479040)

<a id="sym-1480936"></a>

## UMovieSceneAudioTrack::GetAllSections

Source/Runtime/MovieSceneTracks/Public/Tracks/MovieSceneAudioTrack.h, строка 52 · prototype

```
const TArray<UMovieSceneSection * > & UMovieSceneAudioTrack::GetAllSections() const
```

[Разбор связанной реализации](symbols-1480.md#sym-1479032)

<a id="sym-1480937"></a>

## UMovieSceneAudioTrack::SupportsMultipleRows

Source/Runtime/MovieSceneTracks/Public/Tracks/MovieSceneAudioTrack.h, строка 53 · prototype

```
bool UMovieSceneAudioTrack::SupportsMultipleRows() const
```

[Разбор связанной реализации](symbols-1480.md#sym-1479033)

<a id="sym-1480938"></a>

## UMovieSceneAudioTrack::CreateNewSection

Source/Runtime/MovieSceneTracks/Public/Tracks/MovieSceneAudioTrack.h, строка 54 · prototype

```
UMovieSceneSection * UMovieSceneAudioTrack::CreateNewSection()
```

[Разбор связанной реализации](symbols-1480.md#sym-1479043)

<a id="sym-1480939"></a>

## UMovieSceneAudioTrack::GetCompatibleUserDecorationsImpl

Source/Runtime/MovieSceneTracks/Public/Tracks/MovieSceneAudioTrack.h, строка 56 · prototype

```
void UMovieSceneAudioTrack::GetCompatibleUserDecorationsImpl(TSet<UClass * > & OutClasses) const
```

[Разбор связанной реализации](symbols-1480.md#sym-1479041)

<a id="sym-1480940"></a>

## UMovieSceneAudioTrack::PostRename

Source/Runtime/MovieSceneTracks/Public/Tracks/MovieSceneAudioTrack.h, строка 59 · prototype

```
void UMovieSceneAudioTrack::PostRename(UObject * OldOuter,const FName OldName)
```

[Разбор связанной реализации](symbols-1480.md#sym-1479044)

Комментарий исходника

```
~UObject interface
```

<a id="sym-1480941"></a>

## UMovieSceneAudioTrack::GetRowHeight

Source/Runtime/MovieSceneTracks/Public/Tracks/MovieSceneAudioTrack.h, строка 74 · function

```
int32 UMovieSceneAudioTrack::GetRowHeight() const
```

AST · строки 74–77

```
76 Возвращает RowHeight
```

<a id="sym-1480942"></a>

## UMovieSceneAudioTrack::SetRowHeight

Source/Runtime/MovieSceneTracks/Public/Tracks/MovieSceneAudioTrack.h, строка 82 · function

```
void UMovieSceneAudioTrack::SetRowHeight(int32 NewRowHeight)
```

AST · строки 82–85

```
84 Записывает в RowHeight значение FMath::Max(16, NewRowHeight)
```

<a id="sym-1480943"></a>

## UMovieSceneBoolTrack::SupportsType

Source/Runtime/MovieSceneTracks/Public/Tracks/MovieSceneBoolTrack.h, строка 27 · prototype

```
bool UMovieSceneBoolTrack::SupportsType(TSubclassOf<UMovieSceneSection> SectionClass) const
```

[Разбор связанной реализации](symbols-1480.md#sym-1479045)

<a id="sym-1480944"></a>

## UMovieSceneBoolTrack::CreateNewSection

Source/Runtime/MovieSceneTracks/Public/Tracks/MovieSceneBoolTrack.h, строка 28 · prototype

```
UMovieSceneSection * UMovieSceneBoolTrack::CreateNewSection()
```

[Разбор связанной реализации](symbols-1480.md#sym-1479046)

<a id="sym-1480945"></a>

## UMovieSceneBoolTrack::CreateTemplateForSection

Source/Runtime/MovieSceneTracks/Public/Tracks/MovieSceneBoolTrack.h, строка 29 · prototype

```
FMovieSceneEvalTemplatePtr UMovieSceneBoolTrack::CreateTemplateForSection(const UMovieSceneSection & InSection) const
```

[Разбор связанной реализации](symbols-1480.md#sym-1479047)

<a id="sym-1480946"></a>

## UMovieSceneBoolTrack::ImportEntityImpl

Source/Runtime/MovieSceneTracks/Public/Tracks/MovieSceneBoolTrack.h, строка 32 · prototype

```
void UMovieSceneBoolTrack::ImportEntityImpl(UMovieSceneEntitySystemLinker * EntityLinker,const FEntityImportParams & Params,FImportedEntity * OutImportedEntity)
```

[Разбор связанной реализации](symbols-1480.md#sym-1479048)

Комментарий исходника

```
~ IMovieSceneEntityProvider interface
```

<a id="sym-1480947"></a>

## UMovieSceneBoolTrack::PopulateEvaluationFieldImpl

Source/Runtime/MovieSceneTracks/Public/Tracks/MovieSceneBoolTrack.h, строка 33 · prototype

```
bool UMovieSceneBoolTrack::PopulateEvaluationFieldImpl(const TRange<FFrameNumber> & EffectiveRange,const FMovieSceneEvaluationFieldEntityMetaData & InMetaData,FMovieSceneEntityComponentFieldBuilder * OutFieldBuilder)
```

[Разбор связанной реализации](symbols-1480.md#sym-1479049)

<a id="sym-1480948"></a>

## UMovieSceneByteTrack::PostLoad

Source/Runtime/MovieSceneTracks/Public/Tracks/MovieSceneByteTrack.h, строка 22 · prototype

```
void UMovieSceneByteTrack::PostLoad()
```

[Разбор связанной реализации](symbols-1480.md#sym-1479051)

Комментарий исходника

```
UMovieSceneTrack interface
```

<a id="sym-1480949"></a>

## UMovieSceneByteTrack::SupportsType

Source/Runtime/MovieSceneTracks/Public/Tracks/MovieSceneByteTrack.h, строка 23 · prototype

```
bool UMovieSceneByteTrack::SupportsType(TSubclassOf<UMovieSceneSection> SectionClass) const
```

[Разбор связанной реализации](symbols-1480.md#sym-1479052)

<a id="sym-1480950"></a>

## UMovieSceneByteTrack::CreateNewSection

Source/Runtime/MovieSceneTracks/Public/Tracks/MovieSceneByteTrack.h, строка 24 · prototype

```
UMovieSceneSection * UMovieSceneByteTrack::CreateNewSection()
```

[Разбор связанной реализации](symbols-1480.md#sym-1479053)

<a id="sym-1480951"></a>

## UMovieSceneByteTrack::SetEnum

Source/Runtime/MovieSceneTracks/Public/Tracks/MovieSceneByteTrack.h, строка 26 · prototype

```
void UMovieSceneByteTrack::SetEnum(UEnum * Enum)
```

[Разбор связанной реализации](symbols-1480.md#sym-1479054)

<a id="sym-1480952"></a>

## UMovieSceneByteTrack::GetEnum

Source/Runtime/MovieSceneTracks/Public/Tracks/MovieSceneByteTrack.h, строка 28 · prototype

```
class:UEnum * UMovieSceneByteTrack::GetEnum() const
```

[Разбор связанной реализации](symbols-1480.md#sym-1479055)

<a id="sym-1480953"></a>

## UMovieSceneCVarTrack::UMovieSceneCVarTrack

Source/Runtime/MovieSceneTracks/Public/Tracks/MovieSceneCVarTrack.h, строка 29 · prototype

```
UMovieSceneCVarTrack::UMovieSceneCVarTrack(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-1480.md#sym-1479056)

<a id="sym-1480954"></a>

## UMovieSceneCVarTrack::AddSection

Source/Runtime/MovieSceneTracks/Public/Tracks/MovieSceneCVarTrack.h, строка 34 · prototype

```
void UMovieSceneCVarTrack::AddSection(UMovieSceneSection & Section)
```

[Разбор связанной реализации](symbols-1480.md#sym-1479057)

Комментарий исходника

```
UMovieSceneTrack interface
```

<a id="sym-1480955"></a>

## UMovieSceneCVarTrack::SupportsType

Source/Runtime/MovieSceneTracks/Public/Tracks/MovieSceneCVarTrack.h, строка 35 · prototype

```
bool UMovieSceneCVarTrack::SupportsType(TSubclassOf<UMovieSceneSection> SectionClass) const
```

[Разбор связанной реализации](symbols-1480.md#sym-1479058)

<a id="sym-1480956"></a>

## UMovieSceneCVarTrack::CreateNewSection

Source/Runtime/MovieSceneTracks/Public/Tracks/MovieSceneCVarTrack.h, строка 36 · prototype

```
UMovieSceneSection * UMovieSceneCVarTrack::CreateNewSection()
```

[Разбор связанной реализации](symbols-1480.md#sym-1479059)

<a id="sym-1480957"></a>

## UMovieSceneCVarTrack::SupportsMultipleRows

Source/Runtime/MovieSceneTracks/Public/Tracks/MovieSceneCVarTrack.h, строка 37 · prototype

```
bool UMovieSceneCVarTrack::SupportsMultipleRows() const
```

[Разбор связанной реализации](symbols-1480.md#sym-1479060)

<a id="sym-1480958"></a>

## UMovieSceneCVarTrack::SupportsEasing

Source/Runtime/MovieSceneTracks/Public/Tracks/MovieSceneCVarTrack.h, строка 38 · prototype

```
EMovieSceneTrackEasingSupportFlags UMovieSceneCVarTrack::SupportsEasing(FMovieSceneSupportsEasingParams & Params) const
```

[Разбор связанной реализации](symbols-1480.md#sym-1479061)

<a id="sym-1480959"></a>

## UMovieSceneCVarTrack::GetAllSections

Source/Runtime/MovieSceneTracks/Public/Tracks/MovieSceneCVarTrack.h, строка 39 · prototype

```
const TArray<UMovieSceneSection * > & UMovieSceneCVarTrack::GetAllSections() const
```

[Разбор связанной реализации](symbols-1480.md#sym-1479062)

<a id="sym-1480960"></a>

## UMovieSceneCVarTrack::HasSection

Source/Runtime/MovieSceneTracks/Public/Tracks/MovieSceneCVarTrack.h, строка 40 · prototype

```
bool UMovieSceneCVarTrack::HasSection(const UMovieSceneSection & Section) const
```

[Разбор связанной реализации](symbols-1480.md#sym-1479063)

<a id="sym-1480961"></a>

## UMovieSceneCVarTrack::IsEmpty

Source/Runtime/MovieSceneTracks/Public/Tracks/MovieSceneCVarTrack.h, строка 41 · prototype

```
bool UMovieSceneCVarTrack::IsEmpty() const
```

[Разбор связанной реализации](symbols-1480.md#sym-1479064)

<a id="sym-1480962"></a>

## UMovieSceneCVarTrack::RemoveSection

Source/Runtime/MovieSceneTracks/Public/Tracks/MovieSceneCVarTrack.h, строка 42 · prototype

```
void UMovieSceneCVarTrack::RemoveSection(UMovieSceneSection & Section)
```

[Разбор связанной реализации](symbols-1480.md#sym-1479065)

<a id="sym-1480963"></a>

## UMovieSceneCVarTrack::RemoveSectionAt

Source/Runtime/MovieSceneTracks/Public/Tracks/MovieSceneCVarTrack.h, строка 43 · prototype

```
void UMovieSceneCVarTrack::RemoveSectionAt(int32 SectionIndex)
```

[Разбор связанной реализации](symbols-1480.md#sym-1479066)

<a id="sym-1480964"></a>

## UMovieSceneCVarTrack::RemoveAllAnimationData

Source/Runtime/MovieSceneTracks/Public/Tracks/MovieSceneCVarTrack.h, строка 44 · prototype

```
void UMovieSceneCVarTrack::RemoveAllAnimationData()
```

[Разбор связанной реализации](symbols-1480.md#sym-1479067)

<a id="sym-1480965"></a>

## UMovieSceneCVarTrack::GetDefaultDisplayName

Source/Runtime/MovieSceneTracks/Public/Tracks/MovieSceneCVarTrack.h, строка 47 · prototype

```
FText UMovieSceneCVarTrack::GetDefaultDisplayName() const
```

[Разбор связанной реализации](symbols-1480.md#sym-1479068)

<a id="sym-1480966"></a>

## UMovieSceneCameraCutTrack::UMovieSceneCameraCutTrack

Source/Runtime/MovieSceneTracks/Public/Tracks/MovieSceneCameraCutTrack.h, строка 33 · prototype

```
UMovieSceneCameraCutTrack::UMovieSceneCameraCutTrack(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-1480.md#sym-1479069)

<a id="sym-1480967"></a>

## UMovieSceneCameraCutTrack::AddNewCameraCut

Source/Runtime/MovieSceneTracks/Public/Tracks/MovieSceneCameraCutTrack.h, строка 44 · prototype

```
UMovieSceneCameraCutSection * UMovieSceneCameraCutTrack::AddNewCameraCut(const FMovieSceneObjectBindingID & CameraBindingID,FFrameNumber Time)
```

[Разбор связанной реализации](symbols-1480.md#sym-1479070)

Комментарий исходника

```
Adds a new CameraCut at the specified time.

@param CameraBindingID Handle to the camera that the CameraCut switches to when active.
@param Time The within this track's movie scene where the CameraCut is initially placed.
@return The newly created camera cut section
```

<a id="sym-1480968"></a>

## UMovieSceneCameraCutTrack::AddSection

Source/Runtime/MovieSceneTracks/Public/Tracks/MovieSceneCameraCutTrack.h, строка 49 · prototype

```
void UMovieSceneCameraCutTrack::AddSection(UMovieSceneSection & Section)
```

[Разбор связанной реализации](symbols-1480.md#sym-1479071)

Комментарий исходника

```
UMovieSceneTrack interface
```

<a id="sym-1480969"></a>

## UMovieSceneCameraCutTrack::SupportsType

Source/Runtime/MovieSceneTracks/Public/Tracks/MovieSceneCameraCutTrack.h, строка 50 · prototype

```
bool UMovieSceneCameraCutTrack::SupportsType(TSubclassOf<UMovieSceneSection> SectionClass) const
```

[Разбор связанной реализации](symbols-1480.md#sym-1479072)

<a id="sym-1480970"></a>

## UMovieSceneCameraCutTrack::CreateNewSection

Source/Runtime/MovieSceneTracks/Public/Tracks/MovieSceneCameraCutTrack.h, строка 51 · prototype

```
UMovieSceneSection * UMovieSceneCameraCutTrack::CreateNewSection()
```

[Разбор связанной реализации](symbols-1480.md#sym-1479073)

<a id="sym-1480971"></a>

## UMovieSceneCameraCutTrack::SupportsMultipleRows

Source/Runtime/MovieSceneTracks/Public/Tracks/MovieSceneCameraCutTrack.h, строка 52 · prototype

```
bool UMovieSceneCameraCutTrack::SupportsMultipleRows() const
```

[Разбор связанной реализации](symbols-1480.md#sym-1479074)

<a id="sym-1480972"></a>

## UMovieSceneCameraCutTrack::SupportsEasing

Source/Runtime/MovieSceneTracks/Public/Tracks/MovieSceneCameraCutTrack.h, строка 53 · prototype

```
EMovieSceneTrackEasingSupportFlags UMovieSceneCameraCutTrack::SupportsEasing(FMovieSceneSupportsEasingParams & Params) const
```

[Разбор связанной реализации](symbols-1480.md#sym-1479075)

<a id="sym-1480973"></a>

## UMovieSceneCameraCutTrack::GetAllSections

Source/Runtime/MovieSceneTracks/Public/Tracks/MovieSceneCameraCutTrack.h, строка 54 · prototype

```
const TArray<UMovieSceneSection * > & UMovieSceneCameraCutTrack::GetAllSections() const
```

[Разбор связанной реализации](symbols-1480.md#sym-1479076)

<a id="sym-1480974"></a>

## UMovieSceneCameraCutTrack::HasSection

Source/Runtime/MovieSceneTracks/Public/Tracks/MovieSceneCameraCutTrack.h, строка 55 · prototype

```
bool UMovieSceneCameraCutTrack::HasSection(const UMovieSceneSection & Section) const
```

[Разбор связанной реализации](symbols-1480.md#sym-1479077)

<a id="sym-1480975"></a>

## UMovieSceneCameraCutTrack::IsEmpty

Source/Runtime/MovieSceneTracks/Public/Tracks/MovieSceneCameraCutTrack.h, строка 56 · prototype

```
bool UMovieSceneCameraCutTrack::IsEmpty() const
```

[Разбор связанной реализации](symbols-1480.md#sym-1479078)

<a id="sym-1480976"></a>

## UMovieSceneCameraCutTrack::RemoveSection

Source/Runtime/MovieSceneTracks/Public/Tracks/MovieSceneCameraCutTrack.h, строка 57 · prototype

```
void UMovieSceneCameraCutTrack::RemoveSection(UMovieSceneSection & Section)
```

[Разбор связанной реализации](symbols-1480.md#sym-1479079)

<a id="sym-1480977"></a>

## UMovieSceneCameraCutTrack::RemoveSectionAt

Source/Runtime/MovieSceneTracks/Public/Tracks/MovieSceneCameraCutTrack.h, строка 58 · prototype

```
void UMovieSceneCameraCutTrack::RemoveSectionAt(int32 SectionIndex)
```

[Разбор связанной реализации](symbols-1480.md#sym-1479080)

<a id="sym-1480978"></a>

## UMovieSceneCameraCutTrack::RemoveAllAnimationData

Source/Runtime/MovieSceneTracks/Public/Tracks/MovieSceneCameraCutTrack.h, строка 59 · prototype

```
void UMovieSceneCameraCutTrack::RemoveAllAnimationData()
```

[Разбор связанной реализации](symbols-1480.md#sym-1479081)

<a id="sym-1480979"></a>

## UMovieSceneCameraCutTrack::GetDefaultDisplayName

Source/Runtime/MovieSceneTracks/Public/Tracks/MovieSceneCameraCutTrack.h, строка 62 · prototype

```
FText UMovieSceneCameraCutTrack::GetDefaultDisplayName() const
```

[Разбор связанной реализации](symbols-1480.md#sym-1479082)

<a id="sym-1480980"></a>

## UMovieSceneCameraCutTrack::IsAutoManagingSections

Source/Runtime/MovieSceneTracks/Public/Tracks/MovieSceneCameraCutTrack.h, строка 66 · prototype

```
bool UMovieSceneCameraCutTrack::IsAutoManagingSections() const
```

[Разбор связанной реализации](symbols-1480.md#sym-1479086)

Комментарий исходника

```
@return Whether camera cut sections should automatically resize to fill gaps
```

<a id="sym-1480981"></a>

## UMovieSceneCameraCutTrack::SetIsAutoManagingSections

Source/Runtime/MovieSceneTracks/Public/Tracks/MovieSceneCameraCutTrack.h, строка 69 · prototype

```
void UMovieSceneCameraCutTrack::SetIsAutoManagingSections(bool bInAutoArrangeSections)
```

[Разбор связанной реализации](symbols-1480.md#sym-1479087)

Комментарий исходника

```
Sets whether camera cut sections should automatically resize to fill gaps
```

<a id="sym-1480982"></a>

## UMovieSceneCameraCutTrack::OnSectionMoved

Source/Runtime/MovieSceneTracks/Public/Tracks/MovieSceneCameraCutTrack.h, строка 72 · prototype

```
EMovieSceneSectionMovedResult UMovieSceneCameraCutTrack::OnSectionMoved(UMovieSceneSection & Section,const FMovieSceneSectionMovedParams & Params)
```

[Разбор связанной реализации](symbols-1480.md#sym-1479083)

<a id="sym-1480983"></a>

## UMovieSceneCameraCutTrack::RearrangeAllSections

Source/Runtime/MovieSceneTracks/Public/Tracks/MovieSceneCameraCutTrack.h, строка 75 · prototype

```
void UMovieSceneCameraCutTrack::RearrangeAllSections()
```

[Разбор связанной реализации](symbols-1480.md#sym-1479089)

<a id="sym-1480984"></a>

## UMovieSceneCameraCutTrack::FindEndTimeForCameraCut

Source/Runtime/MovieSceneTracks/Public/Tracks/MovieSceneCameraCutTrack.h, строка 76 · prototype

```
FFrameNumber UMovieSceneCameraCutTrack::FindEndTimeForCameraCut(FFrameNumber StartTime)
```

[Разбор связанной реализации](symbols-1480.md#sym-1479084)

<a id="sym-1480985"></a>

## UMovieSceneCameraCutTrack::PreCompileImpl

Source/Runtime/MovieSceneTracks/Public/Tracks/MovieSceneCameraCutTrack.h, строка 80 · prototype

```
void UMovieSceneCameraCutTrack::PreCompileImpl(FMovieSceneTrackPreCompileResult & OutPreCompileResult)
```

[Разбор связанной реализации](symbols-1480.md#sym-1479085)

<a id="sym-1480986"></a>

## UMovieSceneCameraCutTrack::AutoArrangeSectionsIfNeeded

Source/Runtime/MovieSceneTracks/Public/Tracks/MovieSceneCameraCutTrack.h, строка 82 · prototype

```
bool UMovieSceneCameraCutTrack::AutoArrangeSectionsIfNeeded(UMovieSceneSection & ChangedSection,bool bWasDeletion,bool bCleanUp=false)
```

[Разбор связанной реализации](symbols-1480.md#sym-1479088)

<a id="sym-1480987"></a>

## UMovieSceneCameraShakeSourceShakeTrack::AddNewCameraShake

Source/Runtime/MovieSceneTracks/Public/Tracks/MovieSceneCameraShakeSourceShakeTrack.h, строка 37 · prototype

```
UMovieSceneSection * UMovieSceneCameraShakeSourceShakeTrack::AddNewCameraShake(const FFrameNumber KeyTime,const UCameraShakeSourceComponent & ShakeSourceComponent)
```

[Разбор связанной реализации](symbols-1480.md#sym-1479090)

<a id="sym-1480988"></a>

## UMovieSceneCameraShakeSourceShakeTrack::AddNewCameraShake

Source/Runtime/MovieSceneTracks/Public/Tracks/MovieSceneCameraShakeSourceShakeTrack.h, строка 38 · prototype

```
UMovieSceneSection * UMovieSceneCameraShakeSourceShakeTrack::AddNewCameraShake(const FFrameNumber KeyTime,const TSubclassOf<UCameraShakeBase> ShakeClass,bool bIsAutomaticShake)
```

[Разбор связанной реализации](symbols-1480.md#sym-1479091)

<a id="sym-1480989"></a>

## UMovieSceneCameraShakeSourceShakeTrack::HasSection

Source/Runtime/MovieSceneTracks/Public/Tracks/MovieSceneCameraShakeSourceShakeTrack.h, строка 42 · prototype

```
bool UMovieSceneCameraShakeSourceShakeTrack::HasSection(const UMovieSceneSection & Section) const
```

[Разбор связанной реализации](symbols-1480.md#sym-1479097)

Комментарий исходника

```
UMovieSceneTrack interface
```

<a id="sym-1480990"></a>

## UMovieSceneCameraShakeSourceShakeTrack::AddSection

Source/Runtime/MovieSceneTracks/Public/Tracks/MovieSceneCameraShakeSourceShakeTrack.h, строка 43 · prototype

```
void UMovieSceneCameraShakeSourceShakeTrack::AddSection(UMovieSceneSection & Section)
```

[Разбор связанной реализации](symbols-1480.md#sym-1479098)

<a id="sym-1480991"></a>

## UMovieSceneCameraShakeSourceShakeTrack::RemoveSection

Source/Runtime/MovieSceneTracks/Public/Tracks/MovieSceneCameraShakeSourceShakeTrack.h, строка 44 · prototype

```
void UMovieSceneCameraShakeSourceShakeTrack::RemoveSection(UMovieSceneSection & Section)
```

[Разбор связанной реализации](symbols-1480.md#sym-1479099)

<a id="sym-1480992"></a>

## UMovieSceneCameraShakeSourceShakeTrack::RemoveSectionAt

Source/Runtime/MovieSceneTracks/Public/Tracks/MovieSceneCameraShakeSourceShakeTrack.h, строка 45 · prototype

```
void UMovieSceneCameraShakeSourceShakeTrack::RemoveSectionAt(int32 SectionIndex)
```

[Разбор связанной реализации](symbols-1480.md#sym-1479100)

<a id="sym-1480993"></a>

## UMovieSceneCameraShakeSourceShakeTrack::IsEmpty

Source/Runtime/MovieSceneTracks/Public/Tracks/MovieSceneCameraShakeSourceShakeTrack.h, строка 46 · prototype

```
bool UMovieSceneCameraShakeSourceShakeTrack::IsEmpty() const
```

[Разбор связанной реализации](symbols-1480.md#sym-1479101)

<a id="sym-1480994"></a>

## UMovieSceneCameraShakeSourceShakeTrack::SupportsMultipleRows

Source/Runtime/MovieSceneTracks/Public/Tracks/MovieSceneCameraShakeSourceShakeTrack.h, строка 47 · function

```
bool UMovieSceneCameraShakeSourceShakeTrack::SupportsMultipleRows() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 47–47

```
47 Возвращает true
```

<a id="sym-1480995"></a>

## UMovieSceneCameraShakeSourceShakeTrack::GetAllSections

Source/Runtime/MovieSceneTracks/Public/Tracks/MovieSceneCameraShakeSourceShakeTrack.h, строка 48 · prototype

```
const TArray<UMovieSceneSection * > & UMovieSceneCameraShakeSourceShakeTrack::GetAllSections() const
```

[Разбор связанной реализации](symbols-1480.md#sym-1479093)

<a id="sym-1480996"></a>

## UMovieSceneCameraShakeSourceShakeTrack::SupportsType

Source/Runtime/MovieSceneTracks/Public/Tracks/MovieSceneCameraShakeSourceShakeTrack.h, строка 49 · prototype

```
bool UMovieSceneCameraShakeSourceShakeTrack::SupportsType(TSubclassOf<UMovieSceneSection> SectionClass) const
```

[Разбор связанной реализации](symbols-1480.md#sym-1479094)

<a id="sym-1480997"></a>

## UMovieSceneCameraShakeSourceShakeTrack::CreateNewSection

Source/Runtime/MovieSceneTracks/Public/Tracks/MovieSceneCameraShakeSourceShakeTrack.h, строка 50 · prototype

```
UMovieSceneSection * UMovieSceneCameraShakeSourceShakeTrack::CreateNewSection()
```

[Разбор связанной реализации](symbols-1480.md#sym-1479095)

<a id="sym-1480998"></a>

## UMovieSceneCameraShakeSourceShakeTrack::RemoveAllAnimationData

Source/Runtime/MovieSceneTracks/Public/Tracks/MovieSceneCameraShakeSourceShakeTrack.h, строка 51 · prototype

```
void UMovieSceneCameraShakeSourceShakeTrack::RemoveAllAnimationData()
```

[Разбор связанной реализации](symbols-1480.md#sym-1479096)

<a id="sym-1480999"></a>

## UMovieSceneCameraShakeSourceShakeTrack::GetDisplayName

Source/Runtime/MovieSceneTracks/Public/Tracks/MovieSceneCameraShakeSourceShakeTrack.h, строка 54 · prototype

```
FText UMovieSceneCameraShakeSourceShakeTrack::GetDisplayName() const
```

[Разбор связанной реализации](symbols-1480.md#sym-1479092)

<a id="sym-1481000"></a>

## UMovieSceneCameraShakeSourceTriggerTrack::UMovieSceneCameraShakeSourceTriggerTrack

Source/Runtime/MovieSceneTracks/Public/Tracks/MovieSceneCameraShakeSourceTriggerTrack.h, строка 29 · prototype

```
UMovieSceneCameraShakeSourceTriggerTrack::UMovieSceneCameraShakeSourceTriggerTrack(const FObjectInitializer & Obj)
```

[Разбор связанной реализации](symbols-1480.md#sym-1479102)

